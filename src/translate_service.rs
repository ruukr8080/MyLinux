use std::sync::Arc;

use crate::services::translate_provider::{TranslateRequest, spawn_translate};
use crate::state::translate_state::{TargetLang, TranslateMode, TranslatePolicy, TranslateTone};
use crate::{AppState, paths};

pub(crate) fn translate_history_path() -> std::path::PathBuf {
    paths::rice_data_file("translate_history.json")
}

pub(crate) fn load_translate_history() -> Vec<(String, String, String)> {
    let path = translate_history_path();
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    let mut items: Vec<(String, String, String)> = serde_json::from_str(&raw).unwrap_or_default();
    items.truncate(50);
    items
}

pub(crate) fn save_translate_history(history: &[(String, String, String)]) {
    paths::atomic_write_json(&translate_history_path(), history);
}

pub(crate) fn glossary_path() -> std::path::PathBuf {
    paths::rice_data_file("glossary.json")
}

pub(crate) fn load_glossary() -> Vec<(String, String)> {
    let path = glossary_path();
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub(crate) fn save_glossary(items: &[(String, String)]) {
    paths::atomic_write_json(&glossary_path(), items);
}

impl AppState {
    pub(crate) fn run_popup_translate(&mut self, clean: String) {
        let cfg = &self.domain.translate.popup_cfg;
        let target = TranslatePolicy::resolve_target(TargetLang::from_str(&cfg.target), &clean);
        let use_glossary = cfg.use_glossary && !self.domain.translate.glossary.is_empty();
        let mode = TranslatePolicy::resolve_mode(
            TranslateMode::from_str(&cfg.mode),
            cfg.alt_mode,
            use_glossary,
            TranslateTone::from_str(&cfg.tone),
            &target,
            &clean,
        );
        let glossary = if cfg.use_glossary {
            self.domain.translate.glossary.clone()
        } else {
            Vec::new()
        };
        let tone = cfg.tone.clone();
        let alt_mode = cfg.alt_mode;

        self.runtime.tr_popup.gen_id = self.runtime.tr_popup.gen_id.wrapping_add(1).max(1_000_000);
        let gen_id = self.runtime.tr_popup.gen_id;
        crate::services::process::kill_pid(&self.runtime.tr_popup.pid);
        let wiki_context = self.runtime.tr_popup.composed_wiki_context();
        self.runtime.tr_popup.open(
            &self.runtime.wl.compositor_state,
            &self.runtime.wl.layer_shell,
            &self.runtime.wl.qh,
            &self.runtime.wl.conn,
            self.runtime.ipc_tx.clone(),
            clean.clone(),
            mode.clone(),
            target.clone(),
            &self.domain.translate.popup_cfg,
            gen_id,
        );
        spawn_translate(
            gen_id,
            TranslateRequest {
                source_text: clean,
                mode,
                target_lang: target,
                tone,
                alt_mode,
                wiki_mode: true,
                wiki_context,
                glossary,
                cli_backend: self.domain.ai.cli_backend.clone(),
            },
            Arc::clone(&self.runtime.tr_popup.pid),
            self.runtime.ai_tx.clone(),
        );
    }
}
