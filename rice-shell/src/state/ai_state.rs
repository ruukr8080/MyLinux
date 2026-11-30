use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, atomic::AtomicU32};
use std::time::Instant;

use crate::services::ai_backend::{AiEffort, AiModel, ChatMessage, resolve_agy_model_id};
use crate::ui::markdown::{MdBlock, parse_markdown};

/// diffs.com/words 스타일 토큰 페이드인 지속 시간 (ms)
pub const STREAM_FADE_MS: f32 = 180.0;

/// UTF-8 텍스트/코드 첨부 파일 본문 최대 읽기 바이트 (64KB)
pub const MAX_TEXT_ATTACHMENT_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Copy)]
pub struct StreamChunkMark {
    pub bytes: usize,
    pub arrived_at: Instant,
}

#[derive(Debug, Clone)]
pub struct AiAttachment {
    pub label: String,
    pub content: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthPromptStatus {
    WaitingCode,
    CodeSent,
    ProcessExited,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiAuthPrompt {
    pub url: Option<String>,
    pub hint: String,
    pub status: AuthPromptStatus,
}

fn strip_ansi_escapes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(ch);
    }
    out
}

fn extract_oauth_url(clean: &str) -> Option<String> {
    for raw_tok in clean.split_whitespace() {
        let trimmed = raw_tok.trim_matches(|c: char| {
            matches!(c, '(' | ')' | '[' | ']' | '<' | '>' | '"' | '\'' | ',' | '.' | ';' | ':')
        });
        let start = trimmed
            .find("https://")
            .or_else(|| trimmed.find("http://localhost"))
            .or_else(|| trimmed.find("http://127.0.0.1"));
        let Some(idx) = start else {
            continue;
        };
        let url = trimmed[idx..].trim_end_matches(|c: char| {
            matches!(c, ')' | ']' | '>' | '"' | '\'' | ',' | '.' | ';')
        });
        let lower = url.to_ascii_lowercase();
        if lower.contains("accounts.google.com")
            || lower.contains("oauth")
            || lower.contains("/auth")
            || lower.contains("auth.")
            || lower.contains("authorize")
            || lower.contains("login")
            || lower.contains("signin")
            || lower.contains("device")
            || lower.contains("consent")
            || lower.contains("sso")
        {
            return Some(url.to_string());
        }
    }
    None
}

/// Detects OAuth URLs or interactive authentication code prompts from CLI stdout/stderr.
pub fn detect_auth_prompt(raw: &str) -> Option<(Option<String>, String)> {
    let clean = strip_ansi_escapes(raw);
    let url = extract_oauth_url(&clean);
    let lower = clean.to_ascii_lowercase();
    let has_keyword = [
        "authorization code",
        "verification code",
        "enter code",
        "enter the code",
        "paste the code",
        "paste code",
        "paste the authorization",
        "auth client",
        "oauth",
        "please visit",
        "open the following url",
        "open this url",
        "visit the following",
        "authenticate",
        "authentication required",
        "not authenticated",
        "login required",
        "please log in",
        "please login",
        "sign in",
    ]
    .iter()
    .any(|kw| lower.contains(kw));

    if url.is_none() && !has_keyword {
        return None;
    }

    let hint = if url.is_some() {
        "로그인 후 인증 코드를 복사해 주입하거나 입력창에 붙여넣으세요".to_string()
    } else {
        "인증 코드를 복사해 주입하거나 입력창에 붙여넣고 Enter를 누르세요".to_string()
    };
    Some((url, hint))
}

pub const AI_SLASH_COMMANDS: [(&str, &str, &str, &str); 4] = [
    ("󰍉", "Summary", "/summary", "현재 화면과 작업 상태를 요약해줘."),
    ("󰆍", "Review", "/review", "현재 작업 중인 코드의 구조와 개선점을 리뷰해줘."),
    ("󰌌", "Keymap", "/keymap", "Corne v4 키맵과 MangoWM 단축키·설정 팁을 알려줘."),
    ("✦", "Improve", "/improve", "현재 UI/UX나 코드의 개선 방안을 제안해줘."),
];

/// Reads a selected file for AI prompt attachment:
/// - UTF-8 text/code files <= 64KB: stores full file text as attachment content.
/// - UTF-8 text/code files > 64KB: stores 64KB UTF-8-safe excerpt + full file path note.
/// - Binary / non-UTF-8 / image files: stores `[Attached file path: /path/to/file]`.
pub fn load_file_attachment(path: &Path) -> Result<AiAttachment, String> {
    let label = path
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("file")
        .to_string();

    let file = File::open(path).map_err(|e| format!("파일 열기 실패 ({label}): {e}"))?;
    let mut buf = Vec::new();
    file.take((MAX_TEXT_ATTACHMENT_BYTES + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|e| format!("파일 읽기 실패 ({label}): {e}"))?;

    let truncated = buf.len() > MAX_TEXT_ATTACHMENT_BYTES;
    let slice = if truncated {
        &buf[..MAX_TEXT_ATTACHMENT_BYTES]
    } else {
        &buf[..]
    };

    let has_nul = slice.contains(&0);
    let utf8_text: Option<&str> = if has_nul {
        None
    } else {
        match std::str::from_utf8(slice) {
            Ok(s) => Some(s),
            Err(e) if truncated && e.error_len().is_none() => {
                std::str::from_utf8(&slice[..e.valid_up_to()]).ok()
            }
            Err(_) => None,
        }
    };

    let content = match utf8_text {
        Some(text) if !truncated => text.to_string(),
        Some(excerpt) => format!(
            "{excerpt}\n\n... [Truncated at 64KB — full file path: {}]",
            path.display()
        ),
        None => format!("[Attached file path: {}]", path.display()),
    };

    Ok(AiAttachment { label, content })
}

pub struct AiState {
    pub cli_backend: String,
    pub model: AiModel,
    pub effort: AiEffort,
    pub model_menu_open: bool,
    pub effort_menu_open: bool,
    pub messages: Vec<ChatMessage>,
    pub md_cache: Vec<Option<Vec<MdBlock>>>,
    pub streaming: String,
    pub stream_marks: Vec<StreamChunkMark>,
    pub last_msg_marks: Vec<StreamChunkMark>,
    pub error: String,
    pub generating: bool,
    pub gen_id: u64,
    pub pid: Arc<AtomicU32>,
    pub auth_prompt: Option<AiAuthPrompt>,
    pub scroll: usize,
    pub input_scroll: f32,
    pub input: rice_input::InputBuffer,
    pub cmd_palette_open: bool,
    pub cmd_palette_selected: usize,
    pub attachments: Vec<AiAttachment>,
}

impl AiState {
    pub fn new(cli_backend: String) -> Self {
        Self {
            cli_backend,
            model: AiModel::Neon40,
            effort: AiEffort::Medium,
            model_menu_open: false,
            effort_menu_open: false,
            messages: Vec::new(),
            md_cache: Vec::new(),
            streaming: String::new(),
            stream_marks: Vec::new(),
            last_msg_marks: Vec::new(),
            error: String::new(),
            generating: false,
            gen_id: 0,
            pid: Arc::new(AtomicU32::new(0)),
            auth_prompt: None,
            scroll: 0,
            input_scroll: 0.0,
            input: rice_input::InputBuffer::new(),
            cmd_palette_open: false,
            cmd_palette_selected: 0,
            attachments: Vec::new(),
        }
    }

    pub fn resolved_model_id(&self) -> String {
        resolve_agy_model_id(self.model, self.effort)
    }

    pub fn close_popups(&mut self) {
        self.model_menu_open = false;
        self.effort_menu_open = false;
        self.cmd_palette_open = false;
        self.cmd_palette_selected = 0;
    }

    pub fn is_waiting_auth_code(&self) -> bool {
        self.generating
            && matches!(
                self.auth_prompt.as_ref().map(|p| p.status),
                Some(AuthPromptStatus::WaitingCode)
            )
    }

    pub fn inspect_auth_output(&mut self, text: &str) -> bool {
        let Some((detected_url, hint)) = detect_auth_prompt(text) else {
            return false;
        };
        if let Some(ref mut existing) = self.auth_prompt {
            if let Some(u) = detected_url {
                existing.url = Some(u);
                existing.hint = hint;
            }
            if existing.status == AuthPromptStatus::CodeSent {
                existing.status = AuthPromptStatus::WaitingCode;
            }
        } else {
            self.auth_prompt = Some(AiAuthPrompt {
                url: detected_url,
                hint,
                status: if self.generating {
                    AuthPromptStatus::WaitingCode
                } else {
                    AuthPromptStatus::ProcessExited
                },
            });
        }
        true
    }

    pub fn mark_auth_code_sent(&mut self) {
        if let Some(ref mut prompt) = self.auth_prompt {
            prompt.status = AuthPromptStatus::CodeSent;
            prompt.hint = "인증 코드 전송됨 · 응답 대기 중...".to_string();
        }
    }

    pub fn mark_auth_process_exited(&mut self) {
        if let Some(ref mut prompt) = self.auth_prompt {
            prompt.status = AuthPromptStatus::ProcessExited;
            prompt.hint = "프로세스가 종료됨 · 터미널에서 로그인을 완료하세요".to_string();
        }
    }

    pub fn dismiss_auth_prompt(&mut self) {
        self.auth_prompt = None;
    }

    pub fn push_stderr(&mut self, gen_id: u64, text: &str) -> bool {
        if gen_id != self.gen_id {
            return false;
        }
        self.inspect_auth_output(text)
    }

    pub fn sync_md_cache(&mut self) {
        if self.md_cache.len() > self.messages.len() {
            self.md_cache.truncate(self.messages.len());
        }
        while self.md_cache.len() < self.messages.len() {
            let idx = self.md_cache.len();
            let parsed = if self.messages[idx].is_user {
                None
            } else {
                Some(parse_markdown(&self.messages[idx].content))
            };
            self.md_cache.push(parsed);
        }
    }

    pub fn has_active_stream_fade(&self) -> bool {
        let now = Instant::now();
        let active = |marks: &[StreamChunkMark]| {
            marks
                .last()
                .is_some_and(|m| now.duration_since(m.arrived_at).as_secs_f32() * 1000.0 < STREAM_FADE_MS + 20.0)
        };
        active(&self.stream_marks) || active(&self.last_msg_marks)
    }

    fn prune_expired_marks(marks: &mut Vec<StreamChunkMark>, now: Instant) {
        // 만료된 오래된 마크는 정리해 메모리 유지
        marks.retain(|m| now.duration_since(m.arrived_at).as_secs_f32() * 1000.0 < STREAM_FADE_MS + 60.0);
    }

    pub fn is_cmd_palette_visible(&self) -> bool {
        self.cmd_palette_open
            || (self.input.text.starts_with('/')
                && !self.input.text.contains(' ')
                && !self.filtered_slash_commands().is_empty())
    }

    pub fn filtered_slash_commands(&self) -> Vec<usize> {
        let q = if self.input.text.starts_with('/') && !self.input.text.contains(' ') {
            self.input.text.to_lowercase()
        } else {
            String::new()
        };
        AI_SLASH_COMMANDS
            .iter()
            .enumerate()
            .filter(|(_, (_, label, prefix, _))| {
                q.is_empty()
                    || q == "/"
                    || prefix.to_lowercase().starts_with(&q)
                    || label.to_lowercase().contains(q.trim_start_matches('/'))
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn add_file_attachment(&mut self, path: &Path) -> Result<bool, String> {
        if self.attachments.len() >= 4 {
            return Ok(false);
        }
        let att = load_file_attachment(path)?;
        self.attachments.push(att);
        Ok(true)
    }

    pub fn expand_prompt(&mut self, raw: &str) -> String {
        let mut out = raw.to_string();
        for (_, _, prefix, expanded) in AI_SLASH_COMMANDS {
            if raw == prefix {
                out = expanded.to_string();
                break;
            } else if let Some(rest) = raw.strip_prefix(&format!("{prefix} ")) {
                let rest = rest.trim();
                out = if rest.is_empty() {
                    expanded.to_string()
                } else {
                    format!("{expanded}\n{rest}")
                };
                break;
            }
        }
        if !self.attachments.is_empty() {
            for att in self.attachments.drain(..) {
                if !out.is_empty() {
                    out.push_str("\n\n");
                }
                out.push_str(&format!("[Attached: {}]\n{}", att.label, att.content));
            }
        }
        out
    }

    pub fn clear_conversation(&mut self) {
        self.generating = false;
        self.gen_id = self.gen_id.wrapping_add(1);
        self.messages.clear();
        self.md_cache.clear();
        self.streaming.clear();
        self.stream_marks.clear();
        self.last_msg_marks.clear();
        self.error.clear();
        self.auth_prompt = None;
        self.scroll = 0;
        self.attachments.clear();
        self.close_popups();
    }

    pub fn quick_prompt(&self, idx: usize) -> &'static str {
        AI_SLASH_COMMANDS
            .get(idx)
            .map(|(_, _, prefix, _)| *prefix)
            .unwrap_or("/summary")
    }

    pub fn cancel_streaming(&mut self) {
        self.generating = false;
        self.auth_prompt = None;
        let partial = self.streaming.trim().to_string();
        if !partial.is_empty() {
            self.messages.push(ChatMessage {
                is_user: false,
                content: format!("{partial}\n[중단됨]"),
            });
            self.sync_md_cache();
        }
        self.streaming.clear();
        self.stream_marks.clear();
        self.last_msg_marks.clear();
    }

    pub fn push_chunk(&mut self, gen_id: u64, text: &str) -> bool {
        if gen_id != self.gen_id {
            return false;
        }
        let detected_auth = self.inspect_auth_output(text);
        if !detected_auth
            && !text.trim().is_empty()
            && matches!(
                self.auth_prompt.as_ref().map(|p| p.status),
                Some(AuthPromptStatus::CodeSent)
            )
        {
            self.auth_prompt = None;
        }
        self.streaming.push_str(text);
        if !text.is_empty() {
            let now = Instant::now();
            Self::prune_expired_marks(&mut self.stream_marks, now);
            self.stream_marks.push(StreamChunkMark {
                bytes: text.len(),
                arrived_at: now,
            });
        }
        true
    }

    pub fn finish_stream(&mut self, gen_id: u64, ok: bool, err: Option<String>) -> bool {
        if gen_id != self.gen_id {
            return false;
        }
        self.generating = false;
        let out = self.streaming.trim().to_string();
        self.streaming.clear();
        self.last_msg_marks = std::mem::take(&mut self.stream_marks);
        if ok {
            self.auth_prompt = None;
        } else {
            if let Some(ref e) = err {
                self.inspect_auth_output(e);
            }
            self.mark_auth_process_exited();
        }
        if !out.is_empty() {
            self.messages.push(ChatMessage {
                is_user: false,
                content: out,
            });
            self.sync_md_cache();
        } else if !ok
            && let Some(e) = err
        {
            self.error = e;
            self.last_msg_marks.clear();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ai_stream_lifecycle_and_stale_gen_ignored() {
        let mut ai = AiState::new("gemini".to_string());
        ai.gen_id = 2;
        ai.generating = true;

        assert!(!ai.push_chunk(1, "stale"));
        assert!(ai.push_chunk(2, "hello "));
        assert!(ai.push_chunk(2, "world"));
        assert!(ai.finish_stream(2, true, None));
        assert!(!ai.generating);
        assert_eq!(ai.messages.len(), 1);
        assert_eq!(ai.messages[0].content, "hello world");

        ai.model = ai.model.next();
        assert_eq!(ai.model, AiModel::Carbon40);
        ai.effort = ai.effort.next();
        assert_eq!(ai.effort, AiEffort::High);
        assert_eq!(ai.resolved_model_id(), "gemini-4-carbon-high");
        ai.clear_conversation();
        assert!(ai.messages.is_empty());
    }

    #[test]
    fn load_file_attachment_handles_small_text_large_utf8_and_binary() {
        let dir = std::env::temp_dir().join(format!(
            "rice-shell-att-test-{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir);

        // 1) UTF-8 text file <= 64KB
        let small_path = dir.join("hello.rs");
        std::fs::write(&small_path, "fn main() {\n    println!(\"안녕\");\n}\n").unwrap();
        let small = load_file_attachment(&small_path).unwrap();
        assert_eq!(small.label, "hello.rs");
        assert!(small.content.contains("println!(\"안녕\")"));
        assert!(!small.content.contains("Truncated"));

        // 2) UTF-8 text file > 64KB with multibyte Korean boundary
        let large_path = dir.join("large_korean.txt");
        let large_text = "가나다라마바사\n".repeat(4000); // > 80KB
        assert!(large_text.len() > MAX_TEXT_ATTACHMENT_BYTES);
        std::fs::write(&large_path, &large_text).unwrap();
        let large = load_file_attachment(&large_path).unwrap();
        assert_eq!(large.label, "large_korean.txt");
        assert!(large.content.starts_with("가나다라마바사"));
        assert!(large.content.contains("Truncated at 64KB"));
        assert!(large.content.contains(&large_path.display().to_string()));

        // 3) Binary / image file
        let bin_path = dir.join("shot.png");
        std::fs::write(&bin_path, [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0xFF])
            .unwrap();
        let bin = load_file_attachment(&bin_path).unwrap();
        assert_eq!(bin.label, "shot.png");
        assert_eq!(
            bin.content,
            format!("[Attached file path: {}]", bin_path.display())
        );

        // 4) Prompt expansion includes attached content cleanly
        let mut ai = AiState::new("agy".into());
        assert!(ai.add_file_attachment(&small_path).unwrap());
        let expanded = ai.expand_prompt("코드 리뷰해줘");
        assert!(expanded.starts_with("코드 리뷰해줘\n\n[Attached: hello.rs]\n"));
        assert!(expanded.contains("fn main()"));
        assert!(ai.attachments.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn detects_oauth_url_and_code_prompt_with_ansi_escapes() {
        let raw = "\x1b[33mPlease visit:\x1b[0m https://accounts.google.com/o/oauth2/v2/auth?client_id=abc&scope=openid\nEnter authorization code: ";
        let detected = detect_auth_prompt(raw).expect("should detect oauth prompt");
        assert_eq!(
            detected.0.as_deref(),
            Some("https://accounts.google.com/o/oauth2/v2/auth?client_id=abc&scope=openid")
        );

        let code_only = "Paste the verification code here:";
        let detected2 = detect_auth_prompt(code_only).expect("should detect keyword");
        assert_eq!(detected2.0, None);

        assert!(detect_auth_prompt("Normal assistant response about Rust ownership.").is_none());
    }

    #[test]
    fn auth_prompt_lifecycle_across_stderr_stdin_and_completion() {
        let mut ai = AiState::new("agy".to_string());
        ai.gen_id = 5;
        ai.generating = true;

        assert!(ai.push_stderr(
            5,
            "Open this URL: https://accounts.google.com/o/oauth2/auth?code=1\nEnter code: "
        ));
        assert!(ai.is_waiting_auth_code());
        assert_eq!(
            ai.auth_prompt.as_ref().and_then(|p| p.url.as_deref()),
            Some("https://accounts.google.com/o/oauth2/auth?code=1")
        );

        ai.mark_auth_code_sent();
        assert!(!ai.is_waiting_auth_code());
        assert_eq!(
            ai.auth_prompt.as_ref().map(|p| p.status),
            Some(AuthPromptStatus::CodeSent)
        );

        // Real assistant output dismisses the CodeSent banner
        assert!(ai.push_chunk(5, "안녕하세요! 인증이 완료되었습니다."));
        assert!(ai.auth_prompt.is_none());

        // Non-ok finish with auth error keeps fallback banner in ProcessExited state
        ai.gen_id = 6;
        ai.generating = true;
        assert!(ai.finish_stream(
            6,
            false,
            Some("Authentication required: https://auth.example.com/oauth/login".into())
        ));
        let prompt = ai.auth_prompt.as_ref().expect("fallback auth prompt expected");
        assert_eq!(prompt.status, AuthPromptStatus::ProcessExited);
        assert_eq!(
            prompt.url.as_deref(),
            Some("https://auth.example.com/oauth/login")
        );
    }
}
