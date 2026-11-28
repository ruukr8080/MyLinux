use std::time::{Duration, Instant, SystemTime};

use crate::theme::{self, Theme, ThemeMode};
use crate::ui::{UiConfig, load_ui_config, ui_config_path};

pub struct ThemeState {
    pub theme: Theme,
    pub accent_override: Option<String>,
    pub system_color_scheme_dark: bool,
    pub ui_config: UiConfig,
    pub ui_config_mtime: Option<SystemTime>,
    pub colors_css_mtime: Option<SystemTime>,
    pub last_hot_reload: Instant,
}

impl ThemeState {
    pub fn load(mode: ThemeMode, accent_override: Option<String>) -> Self {
        let (ui_config, ui_config_mtime) = load_ui_config();
        let colors_css_mtime = std::fs::metadata(theme::colors_css_path())
            .and_then(|m| m.modified())
            .ok();
        let system_color_scheme_dark = theme::current_system_color_scheme().contains("prefer-dark");
        let theme = Theme::from_mode_with_accent(mode, accent_override.as_deref());
        let mut st = Self {
            theme,
            accent_override,
            system_color_scheme_dark,
            ui_config,
            ui_config_mtime,
            colors_css_mtime,
            last_hot_reload: Instant::now() - Duration::from_secs(1),
        };
        st.apply_ui_colors_override();
        st
    }

    pub fn reload(&mut self, mode: ThemeMode) {
        self.theme = Theme::from_mode_with_accent(mode, self.accent_override.as_deref());
        self.apply_ui_colors_override();
    }

    pub fn disable_custom_colors_for_system_theme(&mut self) {
        if !self.ui_config.colors.use_custom_colors {
            return;
        }
        self.ui_config.colors.use_custom_colors = false;
        let path = ui_config_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.ui_config) {
            let _ = std::fs::write(&path, format!("{json}\n"));
            self.ui_config_mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        }
    }

    pub fn apply_ui_colors_override(&mut self) {
        if self.theme.mode != ThemeMode::Default || !self.ui_config.colors.use_custom_colors {
            return;
        }
        let c = &self.ui_config.colors;
        if let Some((r, g, b, a)) = theme::parse_css_color(&c.bg_base) {
            self.theme.bg_base = theme::srgb_hex_to_linear(r, g, b, a);
        }
        if let Some((r, g, b, a)) = theme::parse_css_color(&c.bg_elevated) {
            self.theme.bg_elevated = theme::srgb_hex_to_linear(r, g, b, a);
        }
        if let Some((r, g, b, a)) = theme::parse_css_color(&c.bg_surface_high) {
            self.theme.bg_surface_high = theme::srgb_hex_to_linear(r, g, b, a);
        }
        if let Some((r, g, b, a)) = theme::parse_css_color(&c.bg_chat) {
            self.theme.bg_chat_olive = theme::srgb_hex_to_linear(r, g, b, a);
        }
        if let Some((r, g, b, a)) = theme::parse_css_color(&c.border_color) {
            self.theme.hairline_border = theme::srgb_hex_to_linear(r, g, b, a);
        }
        if let Some((r, g, b, a)) = theme::parse_css_color(&c.accent_color) {
            self.theme.accent = theme::srgb_hex_to_linear(r, g, b, a);
        }
        if let Some((r, g, b, a)) = theme::parse_css_color(&c.success_color) {
            self.theme.success = theme::srgb_hex_to_linear(r, g, b, a);
            self.theme.text_success = glyphon::Color::rgb(r, g, b);
        }
        if let Some((r, g, b, a)) = theme::parse_css_color(&c.warning_color) {
            self.theme.warning = theme::srgb_hex_to_linear(r, g, b, a);
        }
        if let Some((r, g, b, a)) = theme::parse_css_color(&c.danger_color) {
            self.theme.danger = theme::srgb_hex_to_linear(r, g, b, a);
            self.theme.text_danger = glyphon::Color::rgb(r, g, b);
        }
        if let Some((r, g, b, _)) = theme::parse_css_color(&c.text_primary) {
            self.theme.text_primary = glyphon::Color::rgb(r, g, b);
        }
        if let Some((r, g, b, _)) = theme::parse_css_color(&c.text_secondary) {
            self.theme.text_secondary = glyphon::Color::rgb(r, g, b);
        }
        if let Some((r, g, b, _)) = theme::parse_css_color(&c.text_accent) {
            self.theme.text_accent = glyphon::Color::rgb(r, g, b);
        }
    }

    pub fn hot_reload(&mut self) -> bool {
        let now = Instant::now();
        if now.duration_since(self.last_hot_reload) < Duration::from_millis(500) {
            return false;
        }
        self.last_hot_reload = now;
        let mut changed = false;

        let ui_path = ui_config_path();
        if let Ok(meta) = std::fs::metadata(&ui_path)
            && let Ok(mtime) = meta.modified()
            && self.ui_config_mtime != Some(mtime)
        {
            self.ui_config_mtime = Some(mtime);
            if let Ok(raw) = std::fs::read_to_string(&ui_path)
                && let Ok(cfg) = serde_json::from_str::<UiConfig>(&raw)
            {
                let was_custom = self.ui_config.colors.use_custom_colors;
                self.ui_config = cfg;
                if self.ui_config.colors.use_custom_colors {
                    self.apply_ui_colors_override();
                } else if was_custom {
                    self.reload(self.theme.mode);
                }
                changed = true;
            }
        }

        let css_path = theme::colors_css_path();
        if let Ok(meta) = std::fs::metadata(&css_path)
            && let Ok(mtime) = meta.modified()
            && self.colors_css_mtime != Some(mtime)
        {
            self.colors_css_mtime = Some(mtime);
            if self.theme.mode == ThemeMode::Default {
                self.reload(ThemeMode::Default);
                changed = true;
            }
        }

        changed
    }
}
