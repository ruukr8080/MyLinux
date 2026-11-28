mod app;
mod apps;
mod cheatsheet;
mod input_edit;
mod ipc;
mod mango_ipc;
mod osd;
mod paths;
mod renderer;
mod services;
mod state;
mod theme;
mod tr_popup;
mod translate_service;
mod ui;
mod wayland;
mod zoom;

use smithay_client_toolkit::{
    compositor::CompositorState,
    output::OutputState,
    reexports::{
        calloop::{EventLoop, LoopHandle, channel},
        calloop_wayland_source::WaylandSource,
        protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::Shape,
    },
    registry::RegistryState,
    seat::{SeatState, pointer::cursor_shape::CursorShapeManager},
    shell::{
        WaylandSurface,
        wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerShell},
    },
};
use std::env;
use std::time::Duration;
use wayland_client::Connection;
use wayland_protocols::wp::text_input::zv3::client::zwp_text_input_manager_v3::ZwpTextInputManagerV3;

use crate::app::AppCommand;
use crate::apps::{launch_app, load_app_frecency, load_desktop_apps, save_app_frecency};
use crate::cheatsheet::load_mango_keybinds;
use crate::ipc::IpcCommand;
use crate::mango_ipc::{MangoEvent, MangoState};
use crate::renderer::GlassRenderer;
use crate::services::{
    ai_backend::AiEvent,
    process::{kill_pid, load_cli_backend, read_clipboard},
    qmk_service::load_kbd_keymap,
};
pub(crate) use crate::state::drawer::{
    CHEATSHEET_HEIGHT, CHEATSHEET_WIDTH, DRAWER_WIDTH, OutputTextBox, SurfaceMode,
};
use crate::state::{
    DomainState, TabId,
    ai_state::AiState,
    apps_state::AppsState,
    drawer::{DrawerWindowState, load_persisted_drawer_state},
    kbd_state::KbdState,
    theme_state::ThemeState,
    translate_state::TranslateState,
};
use crate::translate_service::{
    load_glossary, load_translate_history, save_translate_history,
};
use crate::wayland::WaylandHandles;

pub(crate) const TERM_PRESETS: [(&str, &str, &str); 8] = [
    ("btop", "시스템 모니터", "kitty -e btop"),
    ("nvtop", "GPU 모니터", "kitty -e nvtop"),
    ("41type", "Corne 타이핑 연습", "kitty -e $HOME/.rice-dev/bin/41type"),
    ("41kbd", "QMK 빌드 · 플래싱", "kitty -e $HOME/.rice-dev/bin/41kbd"),
    ("power", "전원 메뉴", "wlogout"),
    ("lazygit", "Git TUI", "kitty -e lazygit"),
    ("41dev", "~/.rice-dev 열기", "kitty --directory ~/.rice-dev"),
    ("41_rice", "~/41_rice 열기", "kitty --directory ~/41_rice"),
];

pub(crate) struct AppState {
    // Drop GPU surfaces/renderers BEFORE WaylandHandles (wl_surface / wl_display)
    pub(crate) renderer: Option<GlassRenderer>,
    pub(crate) osd: osd::VolumeOsd,
    pub(crate) tr_popup: tr_popup::TranslatePopup,
    pub(crate) wl: WaylandHandles,
    pub(crate) domain: DomainState,
    pub(crate) pending_drawer_close: bool,
    pub(crate) drawer_watch_active: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub(crate) ai_tx: channel::Sender<AiEvent>,
    pub(crate) ipc_tx: channel::Sender<IpcCommand>,
}

impl AppState {
    pub(crate) fn sync_drawer_size(&mut self) {
        if self.domain.drawer.surface_mode == SurfaceMode::Drawer
            && let Some(ref layer) = self.wl.layer_surface
        {
            let w = self.domain.drawer.effective_width();
            layer.set_size(w, 0);
            layer.set_exclusive_zone(w as i32);
            layer.commit();
            self.domain.drawer.dirty = true;
        }
    }

    pub(crate) fn maybe_autoload_primary_translate(&mut self) {
        let sel = read_clipboard(true);
        let trimmed = sel.trim().to_string();
        if !trimmed.is_empty() && trimmed != self.domain.translate.input.text {
            self.domain.translate.input.text = trimmed;
            self.domain.translate.input.cursor = self.domain.translate.input.text.len();
            self.domain.translate.input_scroll = 0.0;
            self.clear_selection();
            self.dispatch(AppCommand::TriggerTranslate(None));
        }
    }

    pub(crate) fn open_drawer(&mut self, tab: Option<TabId>) {
        if let Some(t) = tab {
            self.domain.drawer.active_tab = t;
        }

        if self.domain.drawer.active_tab == TabId::Translate {
            self.maybe_autoload_primary_translate();
        }

        if self.domain.drawer.surface_mode == SurfaceMode::Cheatsheet {
            self.close_drawer();
        }
        if self.domain.drawer.surface_mode == SurfaceMode::Drawer {
            self.domain.drawer.dirty = true;
            return;
        }

        if self.domain.apps.all_apps.is_empty() {
            self.domain.apps.all_apps = load_desktop_apps();
        }
        if self.domain.drawer.active_tab == TabId::Apps {
            self.domain.apps.input.text.clear();
            self.domain.apps.input.cursor = 0;
            self.domain.apps.reset_selection();
            self.clear_selection();
        }

        let surface = self.wl.compositor_state.create_surface(&self.wl.qh);
        let layer_surface = self.wl.layer_shell.create_layer_surface(
            &self.wl.qh,
            surface,
            Layer::Top,
            Some("rice-shell-drawer"),
            None,
        );
        let dw = self.domain.drawer.effective_width();
        layer_surface.set_anchor(Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM);
        layer_surface.set_size(dw, 0);
        layer_surface.set_exclusive_zone(dw as i32);
        layer_surface.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        layer_surface.commit();

        self.wl.layer_surface = Some(layer_surface);
        self.domain.drawer.configured = false;
        self.domain.drawer.surface_mode = SurfaceMode::Drawer;
        self.domain.drawer.drawer_focused = true;
        self.domain.drawer.anim_hero_scramble_epoch = std::time::Instant::now();
        self.domain.drawer.dirty = true;
        self.spawn_drawer_outside_click_watcher();
    }

    pub(crate) fn spawn_drawer_outside_click_watcher(&mut self) {
        use std::fs::OpenOptions;
        use std::io::Read;
        use std::os::unix::fs::OpenOptionsExt;
        use std::process::Command;
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };

        self.drawer_watch_active.store(false, Ordering::SeqCst);
        let flag = Arc::new(AtomicBool::new(true));
        self.drawer_watch_active = Arc::clone(&flag);
        let drawer_w = self.domain.drawer.effective_width() as i32;
        let ipc_tx = self.ipc_tx.clone();

        std::thread::spawn(move || {
            #[repr(C)]
            #[derive(Clone, Copy)]
            struct InputEvent {
                tv_sec: isize,
                tv_usec: isize,
                type_: u16,
                code: u16,
                value: i32,
            }

            let mut files = Vec::new();
            if let Ok(entries) = std::fs::read_dir("/dev/input") {
                for ent in entries.flatten() {
                    let name = ent.file_name();
                    if name.to_string_lossy().starts_with("event")
                        && let Ok(f) = OpenOptions::new()
                            .read(true)
                            .custom_flags(0o4000)
                            .open(ent.path())
                    {
                        files.push(f);
                    }
                }
            }
            if files.is_empty() {
                return;
            }
            let mut drain_buf = [0u8; 24 * 16];
            for f in &mut files {
                while let Ok(n) = f.read(&mut drain_buf) {
                    if n == 0 {
                        break;
                    }
                }
            }

            let mut buf = [0u8; 24];
            while flag.load(Ordering::SeqCst) {
                let mut clicked = false;
                for f in &mut files {
                    while let Ok(n) = f.read(&mut buf) {
                        if n < 24 {
                            break;
                        }
                        let ev: InputEvent =
                            unsafe { std::ptr::read_unaligned(buf.as_ptr() as *const InputEvent) };
                        if ev.type_ == 1 && ev.value == 1 && (0x110..=0x112).contains(&ev.code) {
                            clicked = true;
                        }
                    }
                }
                if clicked
                    && let Ok(out) = Command::new("mmsg").args(["get", "cursorpos"]).output()
                    && out.status.success()
                    && let Ok(v) = serde_json::from_slice::<serde_json::Value>(&out.stdout)
                    && let Some(cx) = v.get("x").and_then(|x| x.as_f64()).map(|n| n.round() as i32)
                {
                    let mon_name = v.get("monitor").and_then(|m| m.as_str()).unwrap_or("");
                    let (mut mx, mut mw) = (0i32, 5120i32);
                    if !mon_name.is_empty()
                        && let Ok(mout) = Command::new("mmsg")
                            .args(["get", "monitor", mon_name])
                            .output()
                        && mout.status.success()
                        && let Ok(mv) = serde_json::from_slice::<serde_json::Value>(&mout.stdout)
                    {
                        mx = mv.get("x").and_then(|x| x.as_f64()).unwrap_or(0.0).round() as i32;
                        mw = mv.get("width").and_then(|x| x.as_f64()).unwrap_or(5120.0).round() as i32;
                    }
                    // 드로어는 모니터 우측 끝에 고정 -> 커서 X가 드로어 좌측 경계보다 왼쪽이면 바깥 클릭!
                    if cx < mx + mw - drawer_w {
                        flag.store(false, Ordering::SeqCst);
                        let _ = ipc_tx.send(IpcCommand::DrawerUnfocus);
                        return;
                    }
                }
                std::thread::sleep(Duration::from_millis(15));
            }
        });
    }

    pub(crate) fn set_drawer_focus(&mut self, focused: bool) {
        if self.domain.drawer.surface_mode != SurfaceMode::Drawer {
            return;
        }
        self.domain.drawer.drawer_focused = focused;
        if let Some(ref layer) = self.wl.layer_surface {
            layer.set_keyboard_interactivity(if focused {
                KeyboardInteractivity::Exclusive
            } else {
                KeyboardInteractivity::None
            });
            layer.commit();
        }
        if focused {
            self.spawn_drawer_outside_click_watcher();
        } else {
            self.drawer_watch_active
                .store(false, std::sync::atomic::Ordering::SeqCst);
            if let Some(ref ti) = self.wl.text_input {
                ti.disable();
                ti.commit();
            }
            self.wl.ime_preedit.clear();
        }
        self.domain.drawer.dirty = true;
    }

    pub(crate) fn open_cheatsheet(&mut self) {
        if self.domain.drawer.surface_mode != SurfaceMode::None {
            self.close_drawer();
        }
        self.domain.kbd.cheatsheet_sections = load_mango_keybinds();
        self.domain.kbd.cheatsheet_scroll = 0;

        let surface = self.wl.compositor_state.create_surface(&self.wl.qh);
        let layer_surface = self.wl.layer_shell.create_layer_surface(
            &self.wl.qh,
            surface,
            Layer::Overlay,
            Some("rice-shell-cheatsheet"),
            None,
        );
        layer_surface.set_anchor(Anchor::empty());
        layer_surface.set_size(CHEATSHEET_WIDTH, CHEATSHEET_HEIGHT);
        layer_surface.set_exclusive_zone(-1);
        layer_surface.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
        layer_surface.commit();

        self.wl.layer_surface = Some(layer_surface);
        self.domain.drawer.configured = false;
        self.domain.drawer.surface_mode = SurfaceMode::Cheatsheet;
        self.domain.drawer.dirty = true;
    }

    pub(crate) fn close_drawer(&mut self) {
        self.drawer_watch_active
            .store(false, std::sync::atomic::Ordering::SeqCst);
        if self.domain.drawer.surface_mode == SurfaceMode::None {
            return;
        }
        if let Some(ref ti) = self.wl.text_input {
            ti.disable();
            ti.commit();
        }
        self.wl.ime_preedit.clear();
        self.domain.drawer.surface_mode = SurfaceMode::None;
        self.domain.drawer.configured = false;
        self.domain.drawer.hovered_action = None;
        self.domain.drawer.hitboxes.clear();
        self.domain.drawer.menu_open = false;
        self.domain.drawer.info_modal_open = false;
        self.domain.drawer.settings_modal_open = false;
        self.renderer = None;
        self.wl.layer_surface = None;
        let _ = self.wl.conn.flush();
    }

    pub(crate) fn filtered_apps(&self) -> Vec<(usize, &crate::apps::AppEntry)> {
        let pre = if self.domain.drawer.active_tab == TabId::Apps {
            self.wl.ime_preedit.as_str()
        } else {
            ""
        };
        self.domain.apps.filtered(pre)
    }

    pub(crate) fn launch_selected_app(&mut self) {
        let selected_app = {
            let filtered = self.filtered_apps();
            filtered
                .get(self.domain.apps.selected)
                .map(|(_, app)| (app.name.clone(), app.exec.clone()))
        };
        if let Some((name, cmd)) = selected_app {
            self.domain.apps.record_launch(&name);
            save_app_frecency(&self.domain.apps.frecency);
            self.set_drawer_focus(false);
            launch_app(&cmd);
        }
    }

    pub(crate) fn disarm_submit(&mut self) {
        self.domain.drawer.disarm_submit();
    }

    fn step_animations(&mut self) -> bool {
        let app_sel_vis = self
            .domain
            .apps
            .selected
            .saturating_sub(self.domain.apps.scroll);
        let ai_empty_hero = self.domain.ai.messages.is_empty()
            && self.domain.ai.streaming.trim().is_empty()
            && self.domain.ai.error.trim().is_empty();
        self.domain.drawer.step_animations(
            self.domain.ai.scroll,
            self.domain.theme.ui_config.output_font_size,
            self.domain.translate.history_page,
            app_sel_vis,
            self.domain.ai.generating,
            self.domain.ai.has_active_stream_fade(),
            ai_empty_hero,
            self.domain.theme.ui_config.ai_hero_loop_refresh,
            self.domain.translate.running,
            self.domain.ai.is_cmd_palette_visible(),
            self.domain.apps.view_mode == state::apps_state::AppsViewMode::Grid,
        )
    }

    pub(crate) fn update_layout_and_draw(&mut self) {
        if self.domain.drawer.surface_mode == SurfaceMode::None
            || !self.domain.drawer.configured
            || self.renderer.is_none()
        {
            return;
        }
        if self.domain.drawer.surface_mode == SurfaceMode::Cheatsheet {
            let frame = ui::cheatsheet::build_cheatsheet_frame(&self.domain);
            let capsules = frame.capsules;
            let texts = frame.texts;
            let hitboxes = frame.hitboxes;
            self.domain.drawer.hitboxes = hitboxes;
            if let Some(ref mut renderer) = self.renderer
                && let Err(e) = renderer.render(&self.domain.theme.theme, &capsules, &[], &texts)
            {
                eprintln!("Render error: {e}");
            }
            self.domain.drawer.dirty = false;
            return;
        }

        if self.domain.drawer.active_tab == TabId::Term {
            if self.domain.kbd.keymap.layers.is_empty() {
                self.domain.kbd.keymap = load_kbd_keymap();
            }
            if self.domain.kbd.cheatsheet_sections.is_empty() {
                self.domain.kbd.cheatsheet_sections = load_mango_keybinds();
            }
        }

        let Some(mut renderer) = self.renderer.take() else {
            return;
        };
        let scene =
            ui::layout::build_drawer_scene(&mut self.domain, &self.wl.ime_preedit, &mut renderer);
        if let Some([ix, iy, iw, ih]) = scene.desired_ime_rect {
            self.update_ime_cursor_rect(ix, iy, iw, ih);
        }
        self.domain.drawer.hitboxes = scene.hitboxes;
        if let Err(e) = renderer.render(
            &self.domain.theme.theme,
            &scene.capsules,
            &scene.icons,
            &scene.texts,
        ) {
            eprintln!("Render error: {e}");
        }
        self.renderer = Some(renderer);
        self.domain.drawer.dirty = false;
    }

    fn hot_reload_configs(&mut self) {
        if self.domain.theme.hot_reload() {
            self.domain.drawer.dirty = true;
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.first().map(|s| s.as_str()) == Some("zoom") {
        zoom::run_zoom();
        return;
    }
    if args.first().map(|s| s.as_str()) == Some("ipc") {
        let cmd_args = &args[1..];
        if cmd_args.is_empty() {
            eprintln!("Usage: rice-shell ipc <drawer toggle|tab ai|tab translate|tab apps|tab term|theme toggle|quit>");
            std::process::exit(1);
        }
        if let Err(e) = ipc::send_ipc_command(cmd_args) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }

    let replace = args.iter().any(|a| a == "--replace");
    if ipc::is_daemon_running() {
        if replace {
            let _ = ipc::send_ipc_command(&["quit".to_string()]);
            for _ in 0..20 {
                if !ipc::is_daemon_running() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        } else {
            eprintln!("rice-shell is already running. Use --replace to restart.");
            std::process::exit(0);
        }
    }

    run_daemon();
}

fn run_daemon() {
    let conn = Connection::connect_to_env().expect("Failed to connect to Wayland display");
    let (globals, event_queue) =
        wayland_client::globals::registry_queue_init(&conn).expect("Failed to init Wayland registry");
    let qh = event_queue.handle();

    let compositor_state =
        CompositorState::bind(&globals, &qh).expect("wl_compositor not available");
    let layer_shell = LayerShell::bind(&globals, &qh).expect("wlr_layer_shell not available");
    let cursor_shape_manager = CursorShapeManager::bind(&globals, &qh).ok();
    let text_input_manager: Option<ZwpTextInputManagerV3> = globals.bind(&qh, 1..=1, ()).ok();

    let (ai_tx, ai_rx) = channel::channel::<AiEvent>();
    let (im_tx, im_rx) = channel::channel::<String>();
    let init_im = cheatsheet::current_fcitx_im();

    let (ipc_tx, ipc_rx) = channel::channel::<IpcCommand>();
    let persisted = load_persisted_drawer_state();

    let domain = DomainState {
        drawer: DrawerWindowState::new(
            persisted.font_size,
            persisted.drawer_width,
            persisted.width_preset,
        ),
        theme: ThemeState::load(persisted.theme_mode, persisted.accent_override),
        mango: MangoState::default(),
        ai: AiState::new(load_cli_backend()),
        translate: TranslateState::new(
            load_translate_history(),
            load_glossary(),
            tr_popup::PopupTranslateConfig::load(),
        ),
        apps: AppsState::new(load_desktop_apps()).with_frecency(load_app_frecency()),
        kbd: KbdState::new(load_kbd_keymap(), init_im),
    };

    let wl = WaylandHandles {
        registry_state: RegistryState::new(&globals),
        seat_state: SeatState::new(&globals, &qh),
        output_state: OutputState::new(&globals, &qh),
        compositor_state,
        layer_shell,
        conn: conn.clone(),
        qh,
        layer_surface: None,
        pointer: None,
        cursor_shape_manager,
        cursor_shape_device: None,
        pointer_enter_serial: 0,
        current_cursor_shape: Shape::Default,
        keyboard: None,
        text_input_manager,
        text_input: None,
        shift_down: false,
        ctrl_down: false,
        alt_down: false,
        super_down: false,
        ime_preedit: String::new(),
        ime_pending_preedit: None,
        ime_pending_commit: None,
        ime_cursor_rect: [24, 140, 2, 24],
    };

    let mut state = AppState {
        renderer: None,
        osd: osd::VolumeOsd::new(),
        tr_popup: tr_popup::TranslatePopup::new(),
        wl,
        domain,
        pending_drawer_close: false,
        drawer_watch_active: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        ai_tx,
        ipc_tx,
    };

    let mut event_loop: EventLoop<AppState> =
        EventLoop::try_new().expect("Failed to create calloop EventLoop");
    let loop_handle: LoopHandle<AppState> = event_loop.handle();

    WaylandSource::new(conn, event_queue)
        .insert(loop_handle.clone())
        .expect("Failed to insert WaylandSource");

    let (mango_tx, mango_rx) = channel::channel::<MangoEvent>();
    mango_ipc::spawn_watchers(mango_tx);
    loop_handle
        .insert_source(mango_rx, |event, _, state| {
            if let channel::Event::Msg(ev) = event {
                match ev {
                    MangoEvent::TagsUpdated {
                        active_tag,
                        tag_counts,
                        layout,
                    } => {
                        state.domain.mango.active_tag = active_tag;
                        state.domain.mango.tag_counts = tag_counts;
                        state.domain.mango.layout = layout;
                        if state.domain.drawer.surface_mode != SurfaceMode::None {
                            state.domain.drawer.dirty = true;
                        }
                    }
                    MangoEvent::FocusUpdated { title } => {
                        state.domain.mango.focused_title = title;
                    }
                }
            }
        })
        .expect("Failed to insert mango_rx");

    cheatsheet::spawn_im_watcher(im_tx);
    loop_handle
        .insert_source(im_rx, |event, _, state| {
            if let channel::Event::Msg(im) = event {
                state.domain.kbd.hangul = im == "hangul";
                state.domain.kbd.active_im = im;
                if state.domain.drawer.surface_mode == SurfaceMode::Drawer
                    && state.domain.drawer.active_tab == TabId::Term
                {
                    state.domain.drawer.dirty = true;
                }
            }
        })
        .expect("Failed to insert im_rx");

    loop_handle
        .insert_source(ai_rx, |event, _, state| {
            if let channel::Event::Msg(ev) = event {
                match ev {
                    AiEvent::ChatChunk { gen_id, text } => {
                        if state.domain.ai.push_chunk(gen_id, &text)
                            && state.domain.drawer.surface_mode == SurfaceMode::Drawer
                            && state.domain.drawer.active_tab == TabId::Ai
                        {
                            state.domain.drawer.dirty = true;
                        }
                    }
                    AiEvent::ChatDone { gen_id, ok, err } => {
                        if state.domain.ai.finish_stream(gen_id, ok, err)
                            && state.domain.drawer.surface_mode == SurfaceMode::Drawer
                            && state.domain.drawer.active_tab == TabId::Ai
                        {
                            state.domain.drawer.dirty = true;
                        }
                    }
                    AiEvent::TranslateChunk { gen_id, text }
                        if gen_id == state.tr_popup.gen_id =>
                    {
                        state.tr_popup.result.push_str(&text);
                        state.tr_popup.fit_to_content(&state.wl.conn);
                        state.tr_popup.dirty = true;
                    }
                    AiEvent::TranslateDone { gen_id, ok, err }
                        if gen_id == state.tr_popup.gen_id =>
                    {
                        state.tr_popup.running = false;
                        if ok {
                            if state.domain.translate.record_history(
                                &state.tr_popup.source,
                                &state.tr_popup.result,
                                &state.tr_popup.target_lang,
                            ) {
                                save_translate_history(&state.domain.translate.history);
                            }
                        } else if let Some(e) = err {
                            state.tr_popup.error = e;
                        }
                        state.tr_popup.fit_to_content(&state.wl.conn);
                        state.tr_popup.dirty = true;
                    }
                    AiEvent::TranslateChunk { gen_id, text }
                        if gen_id == state.domain.translate.gen_id =>
                    {
                        state.domain.translate.result.push_str(&text);
                        if state.domain.drawer.surface_mode == SurfaceMode::Drawer
                            && state.domain.drawer.active_tab == TabId::Translate
                        {
                            state.domain.drawer.dirty = true;
                        }
                    }
                    AiEvent::TranslateDone { gen_id, ok, err }
                        if gen_id == state.domain.translate.gen_id =>
                    {
                        state.domain.translate.running = false;
                        if ok {
                            let src = state.domain.translate.input.text.clone();
                            let res = state.domain.translate.result.clone();
                            let lang = state.domain.translate.target_lang.clone();
                            if state.domain.translate.record_history(&src, &res, &lang) {
                                save_translate_history(&state.domain.translate.history);
                            }
                        } else if let Some(e) = err {
                            state.domain.translate.error = e;
                        }
                        if state.domain.drawer.surface_mode == SurfaceMode::Drawer
                            && state.domain.drawer.active_tab == TabId::Translate
                        {
                            state.domain.drawer.dirty = true;
                        }
                    }
                    AiEvent::CursorOcrDone { text, err } => {
                        if let Some(clean) = text.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
                        {
                            state.domain.translate.popup_cfg =
                                tr_popup::PopupTranslateConfig::load();
                            state.run_popup_translate(clean);
                        } else if let Some(e) = err {
                            state.osd.trigger_toast(
                                &e,
                                &state.wl.compositor_state,
                                &state.wl.layer_shell,
                                &state.wl.qh,
                                &state.wl.conn,
                            );
                        } else {
                            state.osd.trigger_toast(
                                "커서 아래 텍스트 없음",
                                &state.wl.compositor_state,
                                &state.wl.layer_shell,
                                &state.wl.qh,
                                &state.wl.conn,
                            );
                        }
                    }
                    _ => {}
                }
            }
        })
        .expect("Failed to insert ai_rx");

    if let Err(e) = ipc::spawn_ipc_server(state.ipc_tx.clone()) {
        eprintln!("{e}");
        std::process::exit(0);
    }
    loop_handle
        .insert_source(ipc_rx, |event, _, state| {
            if let channel::Event::Msg(cmd) = event {
                app::ipc_dispatch::dispatch_ipc(state, cmd);
            }
        })
        .expect("Failed to insert ipc_rx");

    let mut was_animating = false;
    let mut was_osd_animating = false;
    while !state.domain.drawer.should_quit {
        let mut timeout = if was_animating || was_osd_animating {
            Some(Duration::from_millis(8))
        } else if state.domain.drawer.surface_mode != SurfaceMode::None {
            Some(Duration::from_millis(200))
        } else {
            None
        };
        if let Some(osd_t) = state.osd.remaining_timeout() {
            timeout = Some(match timeout {
                Some(t) => t.min(osd_t),
                None => osd_t,
            });
        }
        event_loop
            .dispatch(timeout, &mut state)
            .expect("EventLoop dispatch failed");
        if state.tr_popup.pending_close {
            state.tr_popup.close(&state.wl.conn);
        }
        if state.osd.pending_close {
            state.osd.pending_close = false;
            state.osd.close(&state.wl.conn);
        }
        if state.pending_drawer_close {
            state.pending_drawer_close = false;
            state.close_drawer();
        }
        if state.domain.drawer.surface_mode != SurfaceMode::None {
            state.hot_reload_configs();
            if let Some(until) = state.domain.drawer.copied_feedback_until
                && std::time::Instant::now() >= until
            {
                state.domain.drawer.copied_feedback_until = None;
                state.domain.drawer.copied_msg_idx = None;
                state.domain.drawer.copied_code_block = None;
                state.domain.drawer.dirty = true;
            }
            was_animating = state.step_animations();
            if was_animating {
                state.domain.drawer.dirty = true;
            }
            if state.domain.drawer.surface_mode == SurfaceMode::Drawer
                && state.domain.drawer.drawer_focused
                && matches!(
                    state.domain.drawer.active_tab,
                    TabId::Ai | TabId::Translate | TabId::Apps
                )
            {
                let vis = (state.domain.drawer.cursor_blink_epoch.elapsed().as_millis() / 530) % 2
                    == 0;
                if vis != state.domain.drawer.cursor_visible {
                    state.domain.drawer.cursor_visible = vis;
                    state.domain.drawer.dirty = true;
                }
            } else if !state.domain.drawer.cursor_visible {
                state.domain.drawer.cursor_visible = true;
            }
        } else {
            was_animating = false;
        }
        was_osd_animating = state.osd.step(&state.wl.conn);
        if state.domain.drawer.dirty {
            state.update_layout_and_draw();
        }
        if state.osd.dirty {
            state.osd.draw(&state.domain.theme.theme, state.domain.drawer.scale);
        }
        if state.tr_popup.dirty {
            state.tr_popup.draw(
                &state.domain.theme.theme,
                state.domain.drawer.scale,
                &state.wl.ime_preedit,
            );
        }
    }
    state.close_drawer();
    state.osd.close(&state.wl.conn);
    state.tr_popup.close(&state.wl.conn);
    kill_pid(&state.domain.ai.pid);
    kill_pid(&state.domain.translate.pid);
    kill_pid(&state.tr_popup.pid);
    let _ = std::fs::remove_file(ipc::socket_path());
}
