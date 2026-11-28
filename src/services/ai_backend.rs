use smithay_client_toolkit::reexports::calloop::channel::Sender;
use std::env;
use std::path::PathBuf;
use std::sync::{Arc, atomic::AtomicU32};

use crate::paths;
use crate::services::process::{CommandSpec, ProviderEnv, kill_pid, spawn_streaming_command};
use crate::services::qmk_service;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub is_user: bool,
    pub content: String,
}

#[derive(Debug, Clone)]
pub enum AiEvent {
    ChatChunk { gen_id: u64, text: String },
    ChatDone { gen_id: u64, ok: bool, err: Option<String> },
    TranslateChunk { gen_id: u64, text: String },
    TranslateDone { gen_id: u64, ok: bool, err: Option<String> },
    CursorOcrDone { text: Option<String>, err: Option<String> },
}

/// Strategy trait for pluggable AI chat CLI/service backends.
pub trait AiBackend: Send + Sync {
    fn id(&self) -> &'static str;
    fn build_command(&self, full_prompt: &str, env: &ProviderEnv) -> Result<CommandSpec, String>;
}

pub struct GeminiBackend;

impl AiBackend for GeminiBackend {
    fn id(&self) -> &'static str {
        "gemini"
    }

    fn build_command(&self, full_prompt: &str, _env: &ProviderEnv) -> Result<CommandSpec, String> {
        Ok(CommandSpec {
            program: PathBuf::from("stdbuf"),
            args: vec![
                "-oL".into(),
                "-eL".into(),
                "gemini".into(),
                "-p".into(),
                full_prompt.to_string(),
            ],
            cwd: None,
            env: Vec::new(),
        })
    }
}

pub struct AgyBackend;

impl AiBackend for AgyBackend {
    fn id(&self) -> &'static str {
        "agy"
    }

    fn build_command(&self, full_prompt: &str, env: &ProviderEnv) -> Result<CommandSpec, String> {
        Ok(CommandSpec {
            program: PathBuf::from("stdbuf"),
            args: vec![
                "-oL".into(),
                "-eL".into(),
                "agy".into(),
                "--model".into(),
                env.agy_model.clone(),
                "-p".into(),
                full_prompt.to_string(),
            ],
            cwd: None,
            env: vec![("HOME".into(), env.agy_home.to_string_lossy().into_owned())],
        })
    }
}

pub struct AiBackendRegistry {
    backends: Vec<Box<dyn AiBackend>>,
}

impl AiBackendRegistry {
    pub fn default_registry() -> Self {
        Self {
            backends: vec![Box::new(GeminiBackend), Box::new(AgyBackend)],
        }
    }

    pub fn resolve(&self, id: &str) -> &dyn AiBackend {
        self.backends
            .iter()
            .find(|b| b.id() == id)
            .unwrap_or(&self.backends[0])
            .as_ref()
    }
}

pub fn build_env_agent_context() -> String {
    let xdg_cfg = paths::config_home().to_string_lossy().into_owned();
    let xdg_data = paths::data_home().to_string_lossy().into_owned();
    let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "mango".to_string());
    let wayland = env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".to_string());

    let mut ctx = String::from(
        "[전담 역할 지침]\n\
        너는 오직 사용자의 키보드 키매핑(Corne v4 QMK) 및 현재 데스크톱 환경(41dev · MangoWM Wayland · Waybar · Kitty · Fuzzel · rice-shell)만을 전담 주관하는 AI 에이전트다.\n\
        이 범위(키매핑, 단축키, 창 관리자 설정, 셸/위젯 환경)를 벗어나는 일반 코딩·잡담·무관한 작업 요청에는 정중히 전담 범위를 벗어나 안내할 수 없음을 알리고 키매핑/데스크톱 환경 관련 질문만 처리한다.\n\
        답변은 한국어로 간결하게 작성하고, 단축키/CLI 명령을 설명할 때는 약어의 어원과 설계 의도를 함께 설명한다.\n\n",
    );

    ctx.push_str(&format!(
        "[현재 실행 세션]\n\
        - XDG_CURRENT_DESKTOP={desktop}, WAYLAND_DISPLAY={wayland}\n\
        - XDG_CONFIG_HOME={xdg_cfg}\n\
        - XDG_DATA_HOME={xdg_data}\n\
        - 주요 설정: {xdg_cfg}/mango/config.conf, {xdg_cfg}/mango/bind.conf, {xdg_cfg}/mango/keymodes.toml, ~/.rice-dev/src/qmk_firmware/keyboards/crkbd/rev4_1/standard/keymaps/han/keymap.c\n\n"
    ));

    let kbd = qmk_service::load_kbd_keymap();
    if !kbd.layers.is_empty() {
        ctx.push_str(&format!("[키보드 키맵 ({})]\n", kbd.source));
        for layer in &kbd.layers {
            let summary = layer
                .keys
                .iter()
                .enumerate()
                .filter(|(_, k)| k.as_str() != "·" && k.as_str() != "▽")
                .map(|(i, k)| format!("{i}:{k}"))
                .collect::<Vec<_>>()
                .join(" ");
            ctx.push_str(&format!("- L{} ({}): {}\n", layer.index, layer.name, summary));
        }
        ctx.push('\n');
    }

    let sections = crate::cheatsheet::load_mango_keybinds();
    if !sections.is_empty() {
        ctx.push_str("[설정된 MangoWC 및 드로어 단축키]\n");
        for sec in &sections {
            ctx.push_str(&format!("## {}\n", sec.title));
            for item in &sec.items {
                ctx.push_str(&format!("- {} : {}\n", item.combo, item.desc));
            }
        }
        ctx.push('\n');
    }

    ctx
}

pub fn build_chat_prompt(prompt: &str, history: &[ChatMessage], env_context: Option<&str>) -> String {
    let mut full_prompt = String::new();
    if let Some(ctx) = env_context {
        full_prompt.push_str(ctx);
    }
    let recent: Vec<&ChatMessage> = history
        .iter()
        .rev()
        .take(6)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if !recent.is_empty() {
        full_prompt.push_str("[이전 대화 맥락]\n");
        for m in recent {
            let role = if m.is_user { "User" } else { "Assistant" };
            full_prompt.push_str(&format!("{role}: {}\n", m.content));
        }
        full_prompt.push_str("\n[질문 / 지시사항]\n");
    }
    full_prompt.push_str(prompt);
    full_prompt
}

pub fn spawn_ai_chat(
    gen_id: u64,
    prompt: String,
    history: Vec<ChatMessage>,
    backend_id: String,
    env_agent: bool,
    pid_slot: Arc<AtomicU32>,
    tx: Sender<AiEvent>,
) {
    kill_pid(&pid_slot);

    let env_ctx = if env_agent {
        Some(build_env_agent_context())
    } else {
        None
    };
    let full_prompt = build_chat_prompt(&prompt, &history, env_ctx.as_deref());
    let env = ProviderEnv::from_system();
    let registry = AiBackendRegistry::default_registry();
    let backend = registry.resolve(&backend_id);

    let spec = match backend.build_command(&full_prompt, &env) {
        Ok(s) => s,
        Err(e) => {
            let _ = tx.send(AiEvent::ChatDone {
                gen_id,
                ok: false,
                err: Some(e),
            });
            return;
        }
    };

    let tx_chunk = tx.clone();
    spawn_streaming_command(
        spec,
        env.secrets_path,
        "CLI",
        pid_slot,
        move |text| {
            let _ = tx_chunk.send(AiEvent::ChatChunk { gen_id, text });
        },
        move |ok, err| {
            let _ = tx.send(AiEvent::ChatDone { gen_id, ok, err });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_env() -> ProviderEnv {
        ProviderEnv {
            secrets_path: None,
            agy_home: PathBuf::from("/tmp/agy-home"),
            agy_model: "test-model".into(),
            papago_dir: PathBuf::from("/tmp/papago"),
            node_bin: Some(PathBuf::from("/usr/bin/node")),
            has_trans: true,
        }
    }

    #[test]
    fn backend_registry_resolves_and_builds_commands() {
        let reg = AiBackendRegistry::default_registry();
        let env = test_env();

        let gem = reg.resolve("gemini");
        assert_eq!(gem.id(), "gemini");
        let g_spec = gem.build_command("hi", &env).unwrap();
        assert_eq!(g_spec.program, PathBuf::from("stdbuf"));
        assert_eq!(g_spec.args, vec!["-oL", "-eL", "gemini", "-p", "hi"]);

        let agy = reg.resolve("agy");
        assert_eq!(agy.id(), "agy");
        let a_spec = agy.build_command("hi", &env).unwrap();
        assert_eq!(
            a_spec.args,
            vec!["-oL", "-eL", "agy", "--model", "test-model", "-p", "hi"]
        );
        assert_eq!(a_spec.env, vec![("HOME".into(), "/tmp/agy-home".into())]);

        // Unknown falls back to default (gemini)
        assert_eq!(reg.resolve("unknown").id(), "gemini");
    }

    #[test]
    fn chat_prompt_keeps_last_six_messages_in_order() {
        let history: Vec<ChatMessage> = (0..8)
            .map(|i| ChatMessage {
                is_user: i % 2 == 0,
                content: format!("msg-{i}"),
            })
            .collect();
        let built = build_chat_prompt("now", &history, Some("[CTX]\n"));
        assert!(built.starts_with("[CTX]\n[이전 대화 맥락]\n"));
        assert!(!built.contains("msg-0"));
        assert!(!built.contains("msg-1"));
        assert!(built.contains("User: msg-2"));
        assert!(built.contains("Assistant: msg-7"));
        assert!(built.ends_with("[질문 / 지시사항]\nnow"));
    }
}
