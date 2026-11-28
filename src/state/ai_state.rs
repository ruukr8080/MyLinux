use std::sync::{Arc, atomic::AtomicU32};
use std::time::Instant;

use crate::services::ai_backend::ChatMessage;
use crate::ui::markdown::{MdBlock, parse_markdown};

/// diffs.com/words 스타일 토큰 페이드인 지속 시간 (ms)
pub const STREAM_FADE_MS: f32 = 180.0;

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

pub const AI_SLASH_COMMANDS: [(&str, &str, &str, &str); 4] = [
    ("󰍉", "Summary", "/summary", "현재 화면과 작업 상태를 요약해줘."),
    ("󰆍", "Review", "/review", "현재 작업 중인 코드의 구조와 개선점을 리뷰해줘."),
    ("󰌌", "Keymap", "/keymap", "Corne v4 키맵과 MangoWM 단축키·설정 팁을 알려줘."),
    ("✦", "Improve", "/improve", "현재 UI/UX나 코드의 개선 방안을 제안해줘."),
];

pub struct AiState {
    pub cli_backend: String,
    pub env_agent: bool,
    pub messages: Vec<ChatMessage>,
    pub md_cache: Vec<Option<Vec<MdBlock>>>,
    pub streaming: String,
    pub stream_marks: Vec<StreamChunkMark>,
    pub last_msg_marks: Vec<StreamChunkMark>,
    pub error: String,
    pub generating: bool,
    pub gen_id: u64,
    pub pid: Arc<AtomicU32>,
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
            env_agent: false,
            messages: Vec::new(),
            md_cache: Vec::new(),
            streaming: String::new(),
            stream_marks: Vec::new(),
            last_msg_marks: Vec::new(),
            error: String::new(),
            generating: false,
            gen_id: 0,
            pid: Arc::new(AtomicU32::new(0)),
            scroll: 0,
            input_scroll: 0.0,
            input: rice_input::InputBuffer::new(),
            cmd_palette_open: false,
            cmd_palette_selected: 0,
            attachments: Vec::new(),
        }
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

    pub fn add_clipboard_attachment(&mut self, clip: String) {
        let trimmed = clip.trim();
        if trimmed.is_empty() || self.attachments.len() >= 4 {
            return;
        }
        let label = if let Some(fname) = std::path::Path::new(trimmed)
            .file_name()
            .and_then(|n| n.to_str())
            && trimmed.starts_with('/')
            && !trimmed.contains('\n')
        {
            fname.to_string()
        } else {
            format!("clip-{}.txt", self.attachments.len() + 1)
        };
        self.attachments.push(AiAttachment {
            label,
            content: trimmed.to_string(),
        });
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
            let mut ctx = String::new();
            for att in self.attachments.drain(..) {
                ctx.push_str(&format!("\n\n[Attached: {}]\n{}", att.label, att.content));
            }
            out.push_str(&ctx);
        }
        out
    }

    pub fn toggle_backend(&mut self) {
        self.cli_backend = if self.cli_backend == "gemini" {
            "agy".to_string()
        } else {
            "gemini".to_string()
        };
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
        self.scroll = 0;
        self.attachments.clear();
        self.cmd_palette_open = false;
        self.cmd_palette_selected = 0;
    }

    pub fn quick_prompt(&self, idx: usize) -> &'static str {
        AI_SLASH_COMMANDS
            .get(idx)
            .map(|(_, _, prefix, _)| *prefix)
            .unwrap_or("/summary")
    }

    pub fn cancel_streaming(&mut self) {
        self.generating = false;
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

        ai.toggle_backend();
        assert_eq!(ai.cli_backend, "agy");
        ai.clear_conversation();
        assert!(ai.messages.is_empty());
    }
}
