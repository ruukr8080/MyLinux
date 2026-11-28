use std::sync::Arc;

use crate::AppState;
use crate::app::{AppCommand, SideEffect, SystemThemeOp, reducer};
use crate::apps::{launch_app, save_app_frecency};
use crate::cheatsheet::load_mango_keybinds;
use crate::ipc;
use crate::mango_ipc;
use crate::paths;
use crate::services::{
    ai_backend::spawn_ai_chat,
    process::{copy_to_clipboard, kill_pid, read_clipboard},
    qmk_service::{load_kbd_keymap, resolve_qmk_keymap_path},
    translate_provider::spawn_translate,
};
use crate::state::drawer::detect_system_font_size;
use crate::theme;
use crate::tr_popup::PopupTranslateConfig;
use crate::translate_service::save_glossary;
use crate::ui::ClickAction;

impl AppState {
    pub(crate) fn dispatch(&mut self, cmd: AppCommand) {
        if matches!(
            cmd,
            AppCommand::SubmitActiveInput
                | AppCommand::TriggerTranslate(_)
                | AppCommand::Click(
                    ClickAction::AiSendOrStop
                        | ClickAction::TranslateRun
                        | ClickAction::TranslateRetryDeep
                )
        ) {
            self.commit_ime_preedit();
        }
        let effects = reducer::reduce(&mut self.domain, cmd);
        self.execute_effects(effects);
    }

    pub(crate) fn execute_effects(&mut self, effects: Vec<SideEffect>) {
        for effect in effects {
            match effect {
                SideEffect::OpenDrawer(tab) => self.open_drawer(tab),
                SideEffect::CloseDrawer => self.close_drawer(),
                SideEffect::SetDrawerFocus(focused) => self.set_drawer_focus(focused),
                SideEffect::SyncDrawerSize => self.sync_drawer_size(),
                SideEffect::OpenCheatsheet => self.open_cheatsheet(),
                SideEffect::ResetImeInput => self.reset_ime_input(),
                SideEffect::MaybeAutoloadPrimaryTranslate => {
                    self.maybe_autoload_primary_translate();
                }
                SideEffect::SaveDrawerPersistence => self.domain.save_drawer_persistence(),
                SideEffect::SaveUiConfig => {
                    self.domain.theme.ui_config_mtime =
                        crate::ui::save_ui_config(&self.domain.theme.ui_config);
                }
                SideEffect::ResetZoomToSystem => {
                    self.domain.drawer.font_size = detect_system_font_size();
                    self.domain.save_drawer_persistence();
                    self.domain.drawer.dirty = true;
                }
                SideEffect::SaveGlossary => save_glossary(&self.domain.translate.glossary),
                SideEffect::SavePopupConfig => self.domain.translate.popup_cfg.save(),
                SideEffect::ReloadTheme(mode) => self.domain.theme.reload(mode),
                SideEffect::DisableCustomColors => {
                    self.domain.theme.disable_custom_colors_for_system_theme();
                }
                SideEffect::RefreshSystemColorScheme => {
                    self.domain.theme.system_color_scheme_dark =
                        theme::current_system_color_scheme().contains("prefer-dark");
                }
                SideEffect::SystemTheme(op) => match op {
                    SystemThemeOp::ToggleColorScheme => theme::toggle_system_color_scheme(),
                    SystemThemeOp::SyncMatugen => theme::sync_matugen_theme(),
                    SystemThemeOp::SetAccentHex(hex) => theme::set_system_accent_hex(hex),
                    SystemThemeOp::CycleIconTheme(cur) => theme::cycle_system_icon_theme(&cur),
                    SystemThemeOp::SetIconSize(sz) => theme::set_system_icon_size(sz),
                },
                SideEffect::SpawnAiChat {
                    gen_id,
                    prompt,
                    history,
                    backend,
                    env_agent,
                } => {
                    spawn_ai_chat(
                        gen_id,
                        prompt,
                        history,
                        backend,
                        env_agent,
                        Arc::clone(&self.domain.ai.pid),
                        self.ai_tx.clone(),
                    );
                }
                SideEffect::KillAiProcess => kill_pid(&self.domain.ai.pid),
                SideEffect::SpawnTranslate { gen_id, req } => {
                    spawn_translate(
                        gen_id,
                        req,
                        Arc::clone(&self.domain.translate.pid),
                        self.ai_tx.clone(),
                    );
                }
                SideEffect::KillTranslateProcess => kill_pid(&self.domain.translate.pid),
                SideEffect::TriggerPopupTranslateFromClipboard => {
                    // 1. Primary selection (dragged text) first; clipboard fallback removed.
                    let clean = read_clipboard(true).trim().to_string();
                    if !clean.is_empty() {
                        self.domain.translate.popup_cfg = PopupTranslateConfig::load();
                        self.run_popup_translate(clean);
                    } else {
                        // 2. Extract text under cursor asynchronously via grim + oar-ocr.
                        let tx = self.ai_tx.clone();
                        std::thread::spawn(move || {
                            match crate::services::cursor_ocr::extract_text_at_cursor() {
                                Ok(text) => {
                                    let _ = tx.send(crate::services::ai_backend::AiEvent::CursorOcrDone {
                                        text,
                                        err: None,
                                    });
                                }
                                Err(e) => {
                                    let _ = tx.send(crate::services::ai_backend::AiEvent::CursorOcrDone {
                                        text: None,
                                        err: Some(e),
                                    });
                                }
                            }
                        });
                    }
                }
                SideEffect::RetranslateOpenPopup => {
                    let src = self.tr_popup.source.clone();
                    if !src.is_empty() {
                        self.run_popup_translate(src);
                    }
                }
                SideEffect::CloseTranslatePopup => self.tr_popup.close(&self.wl.conn),
                SideEffect::CopyToClipboard(text) => copy_to_clipboard(&text),
                SideEffect::AttachClipboardToAi => {
                    let clip = read_clipboard(false);
                    if !clip.trim().is_empty() {
                        self.domain.ai.add_clipboard_attachment(clip);
                    } else if self.domain.ai.attachments.len() < 4 {
                        self.domain.ai.add_clipboard_attachment(format!(
                            "context-{}.txt",
                            self.domain.ai.attachments.len() + 1
                        ));
                    }
                    self.domain.drawer.dirty = true;
                }
                SideEffect::PasteClipboardAndTranslate => {
                    let clip = read_clipboard(false);
                    if !clip.trim().is_empty() {
                        self.domain.translate.input.text = clip.trim().to_string();
                        self.domain.translate.input.cursor = self.domain.translate.input.text.len();
                        self.domain.translate.input_scroll = 0.0;
                        self.clear_selection();
                        self.reset_ime_input();
                        self.dispatch(AppCommand::TriggerTranslate(None));
                    }
                }
                SideEffect::LaunchApp(cmd) => launch_app(&cmd),
                SideEffect::SaveAppFrecency => save_app_frecency(&self.domain.apps.frecency),
                SideEffect::MangoSwitchTag(tag) => mango_ipc::switch_tag(tag),
                SideEffect::MangoCycleLayout => mango_ipc::cycle_layout(),
                SideEffect::RefreshKbdAndKeybinds => {
                    self.domain.kbd.keymap = load_kbd_keymap();
                    self.domain.kbd.cheatsheet_sections = load_mango_keybinds();
                    self.domain.drawer.dirty = true;
                }
                SideEffect::OpenKbdKeymapEditor => {
                    let keymap_path = resolve_qmk_keymap_path()
                        .unwrap_or_else(|| paths::kbd_config_dir().join("crkbd/keymap.c"));
                    let p = keymap_path.to_string_lossy();
                    launch_app(&format!(
                        "sh -c 'command -v zed >/dev/null && exec zed \"{p}\" || exec kitty -e ${{EDITOR:-nvim}} \"{p}\"'"
                    ));
                }
                SideEffect::OpenMangoConfigEditor => {
                    let cfg_path = paths::mango_config_dir().join("config.conf");
                    let p = cfg_path.to_string_lossy();
                    launch_app(&format!(
                        "sh -c 'command -v zed >/dev/null && exec zed \"{p}\" || exec kitty -e ${{EDITOR:-nano}} \"{p}\"'"
                    ));
                }
                SideEffect::TriggerOsdVolume(act) => self.osd.trigger(
                    act,
                    &self.wl.compositor_state,
                    &self.wl.layer_shell,
                    &self.wl.qh,
                    &self.wl.conn,
                ),
                SideEffect::TriggerOsdToast(msg) => self.osd.trigger_toast(
                    &msg,
                    &self.wl.compositor_state,
                    &self.wl.layer_shell,
                    &self.wl.qh,
                    &self.wl.conn,
                ),
                SideEffect::RestartShell => {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::fs::remove_file(ipc::socket_path());
                        use std::os::unix::process::CommandExt;
                        let _ = std::process::Command::new(exe).exec();
                    }
                }
            }
        }
    }
}
