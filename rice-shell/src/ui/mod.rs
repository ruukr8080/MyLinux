pub mod ai_tab;
pub mod apps_tab;
pub mod cheatsheet;
pub mod layout;
pub mod lucide;
pub mod markdown;
pub mod modals;
pub mod popover;
pub mod tabs;
pub mod term;
pub mod translate_tab;

use std::path::PathBuf;
use std::time::SystemTime;

use crate::renderer::{CapsuleInstance, IconItem, TextAlign, TextItem, TextSpan};
use crate::theme::Theme;

/// Abstraction over GPU/font text measurement so UI layout can be built and tested
/// without an initialized Wayland surface or wgpu `GlassRenderer`.
pub trait TextMeasurer {
    fn measure_cursor_offset(
        &mut self,
        text: &str,
        byte_pos: usize,
        max_w: f32,
        max_h: f32,
        font_size: f32,
    ) -> (f32, f32);

    fn measure_selection_range_rects(
        &mut self,
        text: &str,
        max_w: f32,
        max_h: f32,
        font_size: f32,
        start: usize,
        end: usize,
    ) -> Vec<[f32; 4]>;

    fn measure_wrapped_line_count(&mut self, text: &str, max_w: f32, font_size: f32) -> usize;

    fn measure_rich_text_height(
        &mut self,
        spans: &[TextSpan],
        max_w: f32,
        font_size: f32,
        line_mult: f32,
    ) -> f32;

    fn clear_icon_cache(&mut self);
}

/// Computes the display byte range of an active selection accounting for IME preedit insertion.
pub fn selection_range_for_display(
    buf: &rice_input::InputBuffer,
    preedit: &str,
) -> Option<(usize, usize)> {
    let (s, e) = buf.selection_range()?;
    let pre_len = preedit.len();
    if pre_len == 0 {
        return Some((s, e));
    }
    let c = rice_input::clamp_cursor(&buf.text, buf.cursor);
    let adj = |idx: usize| if idx >= c { idx + pre_len } else { idx };
    Some((adj(s), adj(e)))
}

#[derive(Debug, Clone)]
pub struct HitBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub action: ClickAction,
}

impl HitBox {
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct UiColors {
    pub use_custom_colors: bool,
    pub bg_base: String,
    pub bg_elevated: String,
    pub bg_surface_high: String,
    pub bg_chat: String,
    pub border_color: String,
    pub accent_color: String,
    pub success_color: String,
    pub warning_color: String,
    pub danger_color: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_accent: String,
}

impl Default for UiColors {
    fn default() -> Self {
        Self {
            use_custom_colors: false,
            bg_base: "rgba(20, 19, 28, 0.58)".to_string(),
            bg_elevated: "rgba(232, 226, 248, 0.08)".to_string(),
            bg_surface_high: "rgba(32, 30, 44, 0.90)".to_string(),
            bg_chat: "rgba(22, 21, 30, 0.56)".to_string(),
            border_color: "rgba(232, 226, 248, 0.15)".to_string(),
            accent_color: "#D0BCFF".to_string(),
            success_color: "#81C995".to_string(),
            warning_color: "#FDD663".to_string(),
            danger_color: "#F28B82".to_string(),
            text_primary: "#E6E0E9".to_string(),
            text_secondary: "#CAC4D0".to_string(),
            text_accent: "#D0BCFF".to_string(),
        }
    }
}

pub const UI_CONFIG_SCHEMA: u32 = 1;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct UiConfig {
    pub schema_version: u32,
    pub inner_pad: f32,
    pub header_h: f32,
    pub title_font_size: f32,
    pub pill_font_size: f32,
    pub focus_w: f32,
    pub tabs_gap: f32,
    pub tabs_h: f32,
    pub tab_font_size: f32,
    pub body_gap: f32,
    pub input_h: f32,
    pub input_font_size: f32,
    pub input_padding: f32,
    pub input_gap: f32,
    pub input_radius: f32,
    pub send_w: f32,
    pub send_h: f32,
    pub send_font_size: f32,
    pub send_radius: f32,
    pub output_font_size: f32,
    pub output_padding: f32,
    pub feed_max_width: f32,
    pub feed_align: f32,
    pub user_bubble_ratio: f32,
    pub output_radius: f32,
    pub chat_margin_y: f32,
    pub drawer_bg_alpha: f32,
    pub chat_bg_alpha: f32,
    pub input_bg_alpha: f32,
    pub output_bg_alpha: f32,
    pub ai_hero_words: Vec<String>,
    pub ai_hero_loop_refresh: bool,
    pub colors: UiColors,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            schema_version: UI_CONFIG_SCHEMA,
            inner_pad: 14.0,
            header_h: 30.0,
            title_font_size: 16.0,
            pill_font_size: 14.0,
            focus_w: 72.0,
            tabs_gap: 12.0,
            tabs_h: 36.0,
            tab_font_size: 14.5,
            body_gap: 14.0,
            input_h: 88.0,
            input_font_size: 13.0,
            input_padding: 14.0,
            input_gap: 8.0,
            input_radius: 14.0,
            send_w: 78.0,
            send_h: 52.0,
            send_font_size: 15.0,
            send_radius: 14.0,
            output_font_size: 12.0,
            output_padding: 14.0,
            feed_max_width: 860.0,
            feed_align: 0.99,
            user_bubble_ratio: 0.78,
            output_radius: 14.0,
            chat_margin_y: 10.0,
            drawer_bg_alpha: 0.68,
            chat_bg_alpha: 0.88,
            input_bg_alpha: 0.45,
            output_bg_alpha: 0.42,
            ai_hero_words: vec!["Welcome to the Matrix, Neo.".to_string()],
            ai_hero_loop_refresh: true,
            colors: UiColors::default(),
        }
    }
}

pub fn ui_config_path() -> PathBuf {
    crate::paths::rice_config_file("ui.json")
}

pub fn save_ui_config(cfg: &UiConfig) -> Option<SystemTime> {
    let path = ui_config_path();
    // Never downgrade a file written by a newer build: we only loaded defaults
    // because its schema was too new, so saving would destroy the user's data.
    if let Ok(raw) = std::fs::read_to_string(&path)
        && let Ok(existing) = serde_json::from_str::<UiConfig>(&raw)
        && existing.schema_version > UI_CONFIG_SCHEMA
    {
        eprintln!(
            "refusing to overwrite {} (schema v{} > supported v{})",
            path.display(),
            existing.schema_version,
            UI_CONFIG_SCHEMA
        );
        return std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    }
    crate::paths::atomic_write_json(&path, cfg);
    std::fs::metadata(&path).and_then(|m| m.modified()).ok()
}

pub fn load_ui_config() -> (UiConfig, Option<SystemTime>) {
    use std::sync::OnceLock;

    let path = ui_config_path();
    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let raw = match std::fs::read_to_string(&path) {
        Ok(raw) => raw,
        Err(_) => return (UiConfig::default(), mtime),
    };
    let cfg = match serde_json::from_str::<UiConfig>(&raw) {
        Ok(cfg) if cfg.schema_version <= UI_CONFIG_SCHEMA => cfg,
        Ok(cfg) => {
            // Warn once instead of silently resetting on every hot-reload poll.
            static WARNED: OnceLock<()> = OnceLock::new();
            WARNED.get_or_init(|| {
                eprintln!(
                    "{} has schema v{} (supported v{}); using defaults until it is migrated",
                    path.display(),
                    cfg.schema_version,
                    UI_CONFIG_SCHEMA
                );
            });
            UiConfig::default()
        }
        Err(e) => {
            static WARNED: OnceLock<()> = OnceLock::new();
            WARNED.get_or_init(|| {
                eprintln!(
                    "{} is invalid JSON ({}); using defaults until it is repaired",
                    path.display(),
                    e
                );
            });
            UiConfig::default()
        }
    };
    (cfg, mtime)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClickAction {
    SelectTab(usize),
    ToggleTheme,
    ToggleDrawerSide,
    CycleTag,
    CycleLayout,
    CloseDrawer,
    ToggleMenu,
    MenuKeybinds,
    MenuSettings,
    MenuInfo,
    MenuQuit,
    CloseInfoModal,
    CloseSettingsModal,
    ModalCard,
    SettingsToggleColorScheme,
    SettingsSyncMatugen,
    SettingsAccent(usize),
    SettingsFontDec,
    SettingsFontInc,
    SettingsCycleIconTheme,
    SettingsIconSizeDec,
    SettingsIconSizeInc,
    SettingsOpenConfig,
    SettingsWordFocusInput,
    SettingsWordSave,
    SettingsWordEdit(usize),
    SettingsWordDelete(usize),
    SettingsToggleHeroLoop,
    LaunchApp(usize),
    AppsSetViewMode(bool),
    AiToggleModelMenu,
    AiSelectModel(usize),
    AiToggleEffortMenu,
    AiSelectEffort(usize),
    AiToggleCmdPalette,
    AiAttachFile,
    AiRemoveAttachment(usize),
    AiClear,
    AiSendOrStop,
    AiQuickPrompt(usize),
    AiAuthOpenUrl,
    AiAuthInjectClipboard,
    AiAuthOpenTerminal,
    AiAuthDismiss,
    CopyAiMessage(usize),
    CopyCodeBlock(usize, usize),
    TranslateToggleMode,
    TranslateCycleTarget,
    TranslateCycleTone,
    TranslateToggleAlt,
    TranslateToggleGlossary,
    PopupCycleMode,
    PopupCycleTarget,
    PopupCycleTone,
    PopupToggleAlt,
    PopupToggleGlossary,
    PopupFontDec,
    PopupFontInc,
    PopupSizeCycle,
    TranslateGlossaryAddCurrent,
    TranslateGlossaryRemove(usize),
    TranslateClear,
    TranslateSwap,
    TranslatePaste,
    TranslateRun,
    TranslateRetryDeep,
    TranslateCopy,
    TranslateHistoryPick(usize),
    TranslateHistoryPage(usize),
    LaunchKitty,
    LaunchTermPreset(usize),
    ClearTermSearch,
    SelectKbdLayer(usize),
    RefreshKbdKeymap,
    ToggleKbdHangul,
    OpenKbdKeymapEditor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    /// 반투명 밝은 화이트 채움 + 다크 텍스트 (핵심 CTA)
    Primary,
    /// 투명 글래스 + 1px 헤어라인 보더 (보조 액션)
    Secondary,
    /// 은은한 표면 틴트 (`bg_elevated`, 빈 화면 칩 등)
    Subtle,
    /// 보더 없는 미니멀 텍스트/아이콘 칩 (상태 표시·유틸리티)
    Ghost,
}

/// Immediate-mode UI frame builder that keeps physical draw primitives and
/// logical hitboxes synchronized, with unified design tokens and hover interpolation.
pub struct UiFrame<'a> {
    pub scale: f32,
    pub theme: &'a Theme,
    pub hovered: Option<ClickAction>,
    pub hover_t: f32,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
    pub border_w: f32,
    pub capsules: Vec<CapsuleInstance>,
    pub icons: Vec<IconItem>,
    pub texts: Vec<TextItem>,
    pub hitboxes: Vec<HitBox>,
}

impl<'a> UiFrame<'a> {
    pub fn new(scale: f32, theme: &'a Theme, hovered: Option<ClickAction>) -> Self {
        let s = scale.max(1.0);
        Self {
            scale: s,
            theme,
            hovered,
            hover_t: 1.0,
            radius_sm: 6.0 * s,
            radius_md: 10.0 * s,
            radius_lg: 12.0 * s,
            border_w: 1.0 * s,
            capsules: Vec::new(),
            icons: Vec::new(),
            texts: Vec::new(),
            hitboxes: Vec::new(),
        }
    }

    /// Draws a tinted Lucide SVG icon at physical pixel coordinates.
    pub fn lucide_icon(
        &mut self,
        name: &'static str,
        color: glyphon::Color,
        left: f32,
        top: f32,
        size: f32,
    ) {
        self.icons.push(IconItem::lucide(name, color, left, top, size));
    }

    pub fn with_hover_t(mut self, hover_t: f32) -> Self {
        self.hover_t = hover_t.clamp(0.0, 1.0);
        self
    }

    pub fn is_hovered(&self, action: ClickAction) -> bool {
        self.hovered == Some(action)
    }

    pub fn hover_factor(&self, action: ClickAction, force_hover: bool) -> f32 {
        if force_hover {
            1.0
        } else if self.is_hovered(action) {
            self.hover_t
        } else {
            0.0
        }
    }

    /// Registers a hitbox from physical pixel coordinates.
    pub fn hitbox_px(&mut self, x: f32, y: f32, w: f32, h: f32, action: ClickAction) {
        self.hitboxes.push(HitBox {
            x: x / self.scale,
            y: y / self.scale,
            w: w / self.scale,
            h: h / self.scale,
            action,
        });
    }

    /// Draws a generic surface/card capsule.
    #[allow(clippy::too_many_arguments)]
    pub fn surface(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        border_w: f32,
        bg_color: [f32; 4],
        border_color: [f32; 4],
        active_factor: f32,
        hover_factor: f32,
    ) {
        self.capsules.push(CapsuleInstance {
            rect: [x, y, w, h],
            params: [radius, border_w, active_factor, hover_factor],
            bg_color,
            border_color,
            accent_color: self.theme.accent,
        });
    }

    /// Draws a rounded button with explicit visual hierarchy (`Primary`, `Secondary`, `Ghost`).
    #[allow(clippy::too_many_arguments)]
    pub fn button_styled(
        &mut self,
        style: ButtonStyle,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        label: &str,
        font_size: f32,
        text_color: glyphon::Color,
        active: bool,
        force_hover: bool,
        bold: bool,
        action: ClickAction,
    ) {
        let hover_f = self.hover_factor(action, force_hover);
        let (bg, border_w, fg, active_f) = match style {
            ButtonStyle::Primary => {
                let is_light = self.theme.is_light > 0.5;
                let acc = self.theme.accent;
                let acc_lum = 0.2126 * acc[0] + 0.7152 * acc[1] + 0.0722 * acc[2];
                let (fill, fg) = if is_light {
                    (
                        [0.10, 0.11, 0.13, 0.94],
                        glyphon::Color::rgb(0xFF, 0xFF, 0xFF),
                    )
                } else {
                    let fg = if acc_lum > 0.35 {
                        glyphon::Color::rgb(0x14, 0x16, 0x19)
                    } else {
                        glyphon::Color::rgb(0xFF, 0xFF, 0xFF)
                    };
                    ([acc[0], acc[1], acc[2], 0.94], fg)
                };
                (fill, 0.0, fg, if active { 0.45 } else { 0.0 })
            }
            ButtonStyle::Secondary => {
                let fill = if self.theme.is_light > 0.5 {
                    self.theme.bg_elevated
                } else {
                    // Codely Dark (Blur): subtle element surface (#3C3C3C @ 52%)
                    crate::theme::srgb_hex_to_linear(0x3C, 0x3C, 0x3C, 0.52)
                };
                (
                    fill,
                    0.0,
                    text_color,
                    if active { 0.45 } else { 0.0 },
                )
            }
            ButtonStyle::Subtle => (
                self.theme.bg_elevated,
                1.0 * self.scale,
                text_color,
                if active { 0.45 } else { 0.0 },
            ),
            ButtonStyle::Ghost => {
                let bg = if active {
                    self.theme.bg_surface_high
                } else {
                    [0.0, 0.0, 0.0, 0.0]
                };
                (bg, 0.0, text_color, if active { 0.35 } else { 0.0 })
            }
        };
        self.surface(
            x,
            y,
            w,
            h,
            radius,
            border_w,
            bg,
            self.theme.hairline_border,
            active_f,
            hover_f,
        );
        self.texts.push(TextItem {
            spans: Vec::new(),
            text: label.to_string(),
            left: x,
            top: y + (h - font_size * 1.25) * 0.5,
            width: w,
            height: (font_size * 1.35).min(h),
            font_size,
            color: fg,
            bold,
            align: TextAlign::Center,
            clip_y: None,
        });
        self.hitbox_px(x, y, w, h, action);
    }

    /// Draws a rounded button with centered text and registers its hitbox.
    #[allow(clippy::too_many_arguments)]
    pub fn button(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        label: &str,
        font_size: f32,
        text_color: glyphon::Color,
        active: bool,
        force_hover: bool,
        bold: bool,
        action: ClickAction,
    ) {
        self.button_styled(
            ButtonStyle::Secondary,
            x,
            y,
            w,
            h,
            radius,
            label,
            font_size,
            text_color,
            active,
            force_hover,
            bold,
            action,
        );
    }

    /// Draws a pill-shaped button with centered text and registers its hitbox.
    #[allow(clippy::too_many_arguments)]
    pub fn pill_button(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        label: &str,
        font_size: f32,
        text_color: glyphon::Color,
        active: bool,
        force_hover: bool,
        bold: bool,
        action: ClickAction,
    ) {
        self.button(
            x,
            y,
            w,
            h,
            h * 0.5,
            label,
            font_size,
            text_color,
            active,
            force_hover,
            bold,
            action,
        );
    }

    /// 21st.dev Animated Copy Icon (@abushaidislam7):
    /// 미니멀 복사 아이콘(󰆏)에서 클릭 시 스프링 팝과 함께 에메랄드 그린 원형 체크(✓)로 모핑됩니다.
    pub fn animated_copy_button(
        &mut self,
        x: f32,
        y: f32,
        size: f32,
        copy_t: f32,
        action: ClickAction,
    ) {
        let s = self.scale;
        let t = copy_t.clamp(0.0, 1.0);
        let hov_f = self.hover_factor(action, false);

        // 호버 시 은은한 라운드 배경
        if hov_f > 0.01 && t < 0.5 {
            self.surface(
                x,
                y,
                size,
                size,
                6.0 * s,
                0.0,
                self.theme.bg_elevated,
                self.theme.hairline_border,
                0.0,
                hov_f,
            );
        }

        if t >= 0.45 {
            // 체크 원형 링 스프링 팝 모핑
            let p = ((t - 0.45) / 0.55).clamp(0.0, 1.0);
            let bounce = 1.0 + 0.14 * (p * std::f32::consts::PI).sin();
            let ring_sz = (size * 0.72 * bounce).min(size);
            let rx = x + (size - ring_sz) * 0.5;
            let ry = y + (size - ring_sz) * 0.5;
            let suc = self.theme.success;
            self.surface(
                rx,
                ry,
                ring_sz,
                ring_sz,
                ring_sz * 0.5,
                1.4 * s,
                [suc[0], suc[1], suc[2], 0.12 * p],
                [suc[0], suc[1], suc[2], 0.95 * p],
                0.0,
                0.0,
            );
            let check_sz = (ring_sz * 0.62).clamp(10.0 * s, size * 0.72);
            let [r, g, b, a] = self.theme.text_success.as_rgba();
            let col = glyphon::Color::rgba(r, g, b, ((a as f32) * p).round() as u8);
            self.lucide_icon(
                "check",
                col,
                rx + (ring_sz - check_sz) * 0.5,
                ry + (ring_sz - check_sz) * 0.5,
                check_sz,
            );
        } else {
            // 기본 복사 아이콘 (축소·페이드아웃되며 체크로 전환)
            let p = 1.0 - (t / 0.45).clamp(0.0, 1.0);
            let icon_sz = (size * 0.58 * (0.78 + 0.22 * p)).clamp(10.0 * s, size * 0.72);
            let base = if hov_f > 0.25 {
                self.theme.text_primary
            } else {
                self.theme.text_secondary
            };
            let [r, g, b, a] = base.as_rgba();
            let col = glyphon::Color::rgba(r, g, b, ((a as f32) * p).round() as u8);
            self.lucide_icon(
                "copy",
                col,
                x + (size - icon_sz) * 0.5,
                y + (size - icon_sz) * 0.5,
                icon_sz,
            );
        }
        self.hitbox_px(x, y, size, size, action);
    }

    /// Draws a minimal pill-shaped scroll indicator when content exceeds the viewport.
    pub fn scroll_indicator(
        &mut self,
        x: f32,
        y: f32,
        h: f32,
        total_items: usize,
        visible_items: usize,
        offset: usize,
    ) {
        if total_items <= visible_items || visible_items == 0 || h < 24.0 * self.scale {
            return;
        }
        let bar_w = (4.0 * self.scale).max(3.0);
        let pad = 6.0 * self.scale;
        let track_h = (h - pad * 2.0).max(16.0 * self.scale);
        let ratio = (visible_items as f32 / total_items as f32).clamp(0.12, 1.0);
        let thumb_h = (track_h * ratio).max(18.0 * self.scale);
        let max_scroll = total_items.saturating_sub(visible_items).max(1);
        let progress = (offset.min(max_scroll) as f32) / (max_scroll as f32);
        let thumb_y = y + pad + (track_h - thumb_h) * progress;

        // Subtle track
        self.capsules.push(CapsuleInstance {
            rect: [x - bar_w - pad, y + pad, bar_w, track_h],
            params: [bar_w * 0.5, 0.0, 0.0, 0.0],
            bg_color: [
                self.theme.hairline_border[0],
                self.theme.hairline_border[1],
                self.theme.hairline_border[2],
                0.18,
            ],
            border_color: [0.0, 0.0, 0.0, 0.0],
            accent_color: self.theme.accent,
        });

        // Active thumb
        self.capsules.push(CapsuleInstance {
            rect: [x - bar_w - pad, thumb_y, bar_w, thumb_h],
            params: [bar_w * 0.5, 0.0, 0.5, 0.0],
            bg_color: [
                self.theme.accent[0],
                self.theme.accent[1],
                self.theme.accent[2],
                0.55,
            ],
            border_color: [0.0, 0.0, 0.0, 0.0],
            accent_color: self.theme.accent,
        });
    }
}
