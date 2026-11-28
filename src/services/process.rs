use serde_json::Value;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};
use std::thread;

use crate::paths;

/// Declarative subprocess invocation built by service providers (`AiBackend`, `TranslateProvider`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub env: Vec<(String, String)>,
}

/// Environment & config paths injected into service providers (mockable in unit tests).
#[derive(Debug, Clone)]
pub struct ProviderEnv {
    pub secrets_path: Option<PathBuf>,
    pub agy_home: PathBuf,
    pub agy_model: String,
    pub papago_dir: PathBuf,
    pub node_bin: Option<PathBuf>,
    pub has_trans: bool,
}

impl ProviderEnv {
    pub fn from_system() -> Self {
        let agy_home = paths::data_home().join("rice-shell/agy-home");
        let _ = fs::create_dir_all(&agy_home);
        Self {
            secrets_path: resolve_config_file("secrets.env"),
            agy_home,
            agy_model: load_agy_model(),
            papago_dir: paths::data_home().join("rice-shell/papago"),
            node_bin: find_node_binary(),
            has_trans: command_exists("trans"),
        }
    }
}

/// Resolves a rice-shell config file from `$XDG_CONFIG_HOME/rice-shell` (with `$HOME/.config/rice-shell` fallback).
pub fn resolve_config_file(filename: &str) -> Option<PathBuf> {
    let primary = paths::rice_config_file(filename);
    if primary.is_file() {
        return Some(primary);
    }
    let fallback = paths::home_dir().join(".config/rice-shell").join(filename);
    if fallback != primary && fallback.is_file() {
        return Some(fallback);
    }
    None
}

pub fn load_cli_backend() -> String {
    if let Some(path) = resolve_config_file("config.json")
        && let Ok(raw) = fs::read_to_string(path)
        && let Ok(val) = serde_json::from_str::<Value>(&raw)
        && let Some(b) = val.get("cliBackend").and_then(|v| v.as_str())
        && (b == "gemini" || b == "agy")
    {
        return b.to_string();
    }
    "gemini".to_string()
}

pub fn load_agy_model() -> String {
    if let Some(path) = resolve_config_file("config.json")
        && let Ok(raw) = fs::read_to_string(path)
        && let Ok(val) = serde_json::from_str::<Value>(&raw)
        && let Some(m) = val.get("agyModel").and_then(|v| v.as_str())
        && !m.trim().is_empty()
    {
        return m.trim().to_string();
    }
    "gemini-4-neon-medium".to_string()
}

pub fn command_exists(bin: &str) -> bool {
    let Ok(path_var) = env::var("PATH") else {
        return false;
    };
    env::split_paths(&path_var).any(|dir| dir.join(bin).is_file())
}

pub fn find_node_binary() -> Option<PathBuf> {
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let p = dir.join("node");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    let fnm_dir = paths::data_home().join("fnm");
    if let Ok(entries) = fs::read_dir(&fnm_dir) {
        for entry in entries.flatten() {
            let candidate = entry.path().join("installation/bin/node");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let legacy_fnm = paths::home_dir().join(".local/share/fnm/node-versions");
    if let Ok(entries) = fs::read_dir(legacy_fnm) {
        for entry in entries.flatten() {
            let candidate = entry.path().join("installation/bin/node");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub fn parse_secrets_env(raw: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let body = trimmed.strip_prefix("export ").unwrap_or(trimmed).trim();
        if let Some((k, v)) = body.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            let unquoted = val
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .or_else(|| val.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                .unwrap_or(val);
            if !key.is_empty() {
                pairs.push((key.to_string(), unquoted.to_string()));
            }
        }
    }
    pairs
}

fn apply_secrets_env(cmd: &mut Command, secrets_path: Option<&Path>) {
    let Some(path) = secrets_path else {
        return;
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return;
    };
    for (k, v) in parse_secrets_env(&raw) {
        cmd.env(k, v);
    }
}

pub fn kill_pid(pid_slot: &Arc<AtomicU32>) {
    let pid = pid_slot.swap(0, Ordering::SeqCst);
    if pid > 0 {
        let _ = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

pub fn read_clipboard(primary: bool) -> String {
    let args: &[&str] = if primary {
        &["--primary", "--no-newline"]
    } else {
        &["--no-newline"]
    };
    let Ok(out) = Command::new("wl-paste").args(args).output() else {
        return String::new();
    };
    if out.status.success() {
        String::from_utf8_lossy(&out.stdout).to_string()
    } else {
        String::new()
    }
}

pub fn copy_to_clipboard(text: &str) {
    if let Ok(mut child) = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}

/// Shared background streaming subprocess runner used by both AI chat and translation services.
pub fn spawn_streaming_command<FChunk, FDone>(
    spec: CommandSpec,
    secrets_path: Option<PathBuf>,
    label: &'static str,
    pid_slot: Arc<AtomicU32>,
    mut on_chunk: FChunk,
    on_done: FDone,
) where
    FChunk: FnMut(String) + Send + 'static,
    FDone: FnOnce(bool, Option<String>) + Send + 'static,
{
    thread::spawn(move || {
        let mut cmd = Command::new(&spec.program);
        cmd.args(&spec.args);
        if let Some(ref cwd) = spec.cwd {
            cmd.current_dir(cwd);
        }
        for (k, v) in &spec.env {
            cmd.env(k, v);
        }
        apply_secrets_env(&mut cmd, secrets_path.as_deref());
        cmd.env("NO_COLOR", "1")
            .env("TERM", "dumb")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let Ok(mut child) = cmd.spawn() else {
            on_done(false, Some(format!("Failed to spawn {label} process")));
            return;
        };

        let child_pid = child.id();
        pid_slot.store(child_pid, Ordering::SeqCst);

        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                on_chunk(format!("{line}\n"));
            }
        }

        let status = child.wait();
        let _ = pid_slot.compare_exchange(child_pid, 0, Ordering::SeqCst, Ordering::SeqCst);

        let mut err_msg = None;
        let ok = match status {
            Ok(s) if s.success() => true,
            Ok(s) => {
                if let Some(mut stderr) = child.stderr.take() {
                    let mut buf = String::new();
                    let _ = stderr.read_to_string(&mut buf);
                    if !buf.trim().is_empty() {
                        err_msg = Some(buf.trim().to_string());
                    }
                }
                if err_msg.is_none() {
                    err_msg = Some(format!("{label} exited with status {s}"));
                }
                false
            }
            Err(e) => {
                err_msg = Some(e.to_string());
                false
            }
        };

        on_done(ok, err_msg);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_secrets_env_handles_export_quotes_and_comments() {
        let raw = r#"
            # comment
            export API_KEY="secret-123"
            OTHER='val=with=eq'
            PLAIN=42
            INVALID_LINE
        "#;
        let pairs = parse_secrets_env(raw);
        assert_eq!(
            pairs,
            vec![
                ("API_KEY".into(), "secret-123".into()),
                ("OTHER".into(), "val=with=eq".into()),
                ("PLAIN".into(), "42".into()),
            ]
        );
    }
}
