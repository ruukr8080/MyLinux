use crate::renderer::{CapsuleInstance, IconItem, TextAlign, TextItem};
use crate::state::DomainState;
use crate::theme;
use crate::ui::{ClickAction, HitBox, UiFrame};

fn mask_rect_overlap(
    texts: &mut Vec<TextItem>,
    icons: &mut Vec<IconItem>,
    rx: f32,
    ry: f32,
    rw: f32,
    rh: f32,
) {
    texts.retain(|t| {
        t.left + t.width <= rx
            || t.left >= rx + rw
            || t.top + t.height <= ry
            || t.top >= ry + rh
    });
    icons.retain(|ic| {
        ic.left + ic.size <= rx
            || ic.left >= rx + rw
            || ic.top + ic.size <= ry
            || ic.top >= ry + rh
    });
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_modals_and_menu(
    domain: &DomainState,
    s: f32,
    ui: f32,
    panel_x: f32,
    panel_w: f32,
    inner_pad: f32,
    header_y: f32,
    header_h: f32,
    body_y: f32,
    capsules: &mut Vec<CapsuleInstance>,
    icons: &mut Vec<IconItem>,
    texts: &mut Vec<TextItem>,
    hitboxes: &mut Vec<HitBox>,
) {
    let th = &domain.theme.theme;
    let mut frame = UiFrame::new(s, th, domain.drawer.hovered_action)
        .with_hover_t(domain.drawer.anim_hover_t);
    let label_fs = 12.5 * s * ui;
    let btn_fs = 12.0 * s * ui;

    if domain.drawer.info_modal_open {
            let modal_w = (panel_w - (48.0 * s)).max(240.0 * s);
            let row_step = 26.0 * s * ui;
            let modal_h = 36.0 * s + 7.0 * row_step;
            let modal_x = panel_x + (panel_w - modal_w) * 0.5;
            let modal_y = body_y;
            mask_rect_overlap(texts, icons, modal_x, modal_y, modal_w, modal_h);
            let mut modal_bg = th.bg_surface_high;
            modal_bg[3] = modal_bg[3].max(0.96);
            frame.surface(
                modal_x,
                modal_y,
                modal_w,
                modal_h,
                frame.radius_lg,
                1.5 * s,
                modal_bg,
                th.accent,
                0.0,
                0.0,
            );
            frame.hitboxes.push(HitBox {
                x: modal_x / s,
                y: modal_y / s,
                w: modal_w / s,
                h: modal_h / s,
                action: ClickAction::ModalCard,
            });
            let m_close_w = 26.0 * s * ui;
            let m_close_x = modal_x + modal_w - (12.0 * s) - m_close_w;
            let m_close_y = modal_y + (10.0 * s);
            frame.pill_button(
                m_close_x,
                m_close_y,
                m_close_w,
                m_close_w,
                "×",
                m_close_w * 0.54,
                th.text_primary,
                false,
                false,
                true,
                ClickAction::CloseInfoModal,
            );

            let info_lines = [
                ("rice-shell", true, th.text_primary),
                (
                    &format!("Version: {}", env!("CARGO_PKG_VERSION")),
                    false,
                    th.text_secondary,
                ),
                (&format!("Theme: {:?}", th.mode), false, th.text_secondary),
                (
                    &format!("Font Size: {:.0} px", domain.drawer.font_size),
                    false,
                    th.text_secondary,
                ),
                (
                    &format!(
                        "Width Preset: {} ({} px)",
                        domain.drawer.width_preset,
                        domain.drawer.effective_width()
                    ),
                    false,
                    th.text_secondary,
                ),
                (
                    &format!("AI Backend: {}", domain.ai.cli_backend),
                    false,
                    th.text_secondary,
                ),
                (
                    &format!("Icon Theme: {} ({:.0} px)", th.icon_theme, th.icon_size),
                    false,
                    th.text_secondary,
                ),
            ];
            for (idx, (line, bold, color)) in info_lines.iter().enumerate() {
                frame.texts.push(TextItem {
                    spans: Vec::new(),
                    text: (*line).to_string(),
                    left: modal_x + (16.0 * s),
                    top: modal_y + (14.0 * s) + (idx as f32) * row_step,
                    width: modal_w - (48.0 * s),
                    height: 22.0 * s * ui,
                    font_size: if idx == 0 { 15.0 * s * ui } else { 13.0 * s * ui },
                    color: *color,
                    bold: *bold,
                    align: TextAlign::Left,
                    clip_y: None,
                });
            }
        }

        if domain.drawer.settings_modal_open {
            let modal_w = (panel_w - (36.0 * s)).max(280.0 * s);
            let row_step = 36.0 * s * ui;
            let btn_h = 26.0 * s * ui;
            let word_count = domain.theme.ui_config.ai_hero_words.len().min(6);
            let words_sec_h = 34.0 * s * ui + row_step + (word_count as f32) * (30.0 * s * ui) + 12.0 * s;
            let max_modal_h = ((domain.drawer.height as f32) * s - body_y - 16.0 * s).max(260.0 * s);
            let modal_h = (64.0 * s * ui + 6.0 * row_step + words_sec_h).min(max_modal_h);
            let modal_x = panel_x + (panel_w - modal_w) * 0.5;
            let modal_y = body_y;
            mask_rect_overlap(texts, icons, modal_x, modal_y, modal_w, modal_h);
            let mut modal_bg = th.bg_surface_high;
            modal_bg[3] = modal_bg[3].max(0.96);
            frame.surface(
                modal_x,
                modal_y,
                modal_w,
                modal_h,
                frame.radius_lg,
                1.5 * s,
                modal_bg,
                th.accent,
                0.0,
                0.0,
            );
            frame.hitboxes.push(HitBox {
                x: modal_x / s,
                y: modal_y / s,
                w: modal_w / s,
                h: modal_h / s,
                action: ClickAction::ModalCard,
            });
            frame.texts.push(TextItem {
                spans: Vec::new(),
                text: "Settings (Theme & System)".to_string(),
                left: modal_x + (16.0 * s),
                top: modal_y + (12.0 * s),
                width: modal_w - (52.0 * s),
                height: 24.0 * s * ui,
                font_size: 14.5 * s * ui,
                color: th.text_primary,
                bold: true,
                align: TextAlign::Left,
                clip_y: None,
            });
            let s_close_w = 26.0 * s * ui;
            let s_close_x = modal_x + modal_w - (12.0 * s) - s_close_w;
            let s_close_y = modal_y + (10.0 * s);
            frame.pill_button(
                s_close_x,
                s_close_y,
                s_close_w,
                s_close_w,
                "×",
                s_close_w * 0.54,
                th.text_primary,
                false,
                false,
                true,
                ClickAction::CloseSettingsModal,
            );

            let row_x = modal_x + (16.0 * s);
            let row_w = modal_w - (32.0 * s);
            let mut ry = modal_y + (46.0 * s * ui);

            let push_btn = |frame: &mut UiFrame,
                            bx: f32,
                            by: f32,
                            bw: f32,
                            label: &str,
                            action: ClickAction,
                            accent_fill: Option<[f32; 4]>,
                            is_active: bool| {
                let hover_f = frame.hover_factor(action, false);
                let default_fill = if frame.theme.is_light > 0.5 {
                    frame.theme.bg_base
                } else {
                    crate::theme::srgb_hex_to_linear(0x3C, 0x3C, 0x3C, 0.72)
                };
                frame.surface(
                    bx,
                    by,
                    bw,
                    btn_h,
                    frame.radius_sm,
                    if is_active { 1.5 * s } else { 1.0 * s },
                    accent_fill.unwrap_or(default_fill),
                    frame.theme.hairline_border,
                    if is_active { 1.0 } else { 0.0 },
                    hover_f,
                );
                if !label.is_empty() {
                    frame.texts.push(TextItem {
                        spans: Vec::new(),
                        text: label.to_string(),
                        left: bx + (10.0 * s),
                        top: by + (btn_h - btn_fs * 1.25) * 0.5,
                        width: bw - (16.0 * s),
                        height: btn_h,
                        font_size: btn_fs,
                        color: frame.theme.text_primary,
                        bold: is_active,
                        align: TextAlign::Left,
                        clip_y: None,
                    });
                }
                frame.hitbox_px(bx, by, bw, btn_h, action);
            };

            // Row 1: System Color Scheme
            frame.texts.push(TextItem {
                spans: Vec::new(),
                text: "System Mode".to_string(),
                left: row_x,
                top: ry + (btn_h - label_fs * 1.25) * 0.5,
                width: 120.0 * s * ui,
                height: btn_h,
                font_size: label_fs,
                color: th.text_secondary,
                bold: false,
                align: TextAlign::Left,
                clip_y: None,
            });
            let scheme_label = if domain.theme.system_color_scheme_dark {
                "Dark"
            } else {
                "Light"
            };
            push_btn(
                &mut frame,
                row_x + row_w - (96.0 * s),
                ry,
                96.0 * s,
                scheme_label,
                ClickAction::SettingsToggleColorScheme,
                None,
                false,
            );
            ry += row_step;

            // Row 2: Accent Color Presets + Matugen Sync
            frame.texts.push(TextItem {
                spans: Vec::new(),
                text: "Accent".to_string(),
                left: row_x,
                top: ry + (btn_h - label_fs * 1.25) * 0.5,
                width: 72.0 * s * ui,
                height: btn_h,
                font_size: label_fs,
                color: th.text_secondary,
                bold: false,
                align: TextAlign::Left,
                clip_y: None,
            });
            let presets = theme::ACCENT_PRESETS;
            let chip_w = 24.0 * s;
            let sync_w = 96.0 * s;
            push_btn(
                &mut frame,
                row_x + row_w - sync_w,
                ry,
                sync_w,
                "Sync Wall",
                ClickAction::SettingsSyncMatugen,
                None,
                false,
            );
            for (i, &(_, r, g, b)) in presets.iter().enumerate() {
                let cx = row_x
                    + row_w
                    - sync_w
                    - (8.0 * s)
                    - ((presets.len() - i) as f32) * (chip_w + (6.0 * s));
                let chip_col = theme::srgb_hex_to_linear(r, g, b, 1.0);
                let is_cur = (th.accent[0] - chip_col[0]).abs() < 0.02
                    && (th.accent[1] - chip_col[1]).abs() < 0.02
                    && (th.accent[2] - chip_col[2]).abs() < 0.02;
                push_btn(
                    &mut frame,
                    cx,
                    ry,
                    chip_w,
                    "",
                    ClickAction::SettingsAccent(i),
                    Some(chip_col),
                    is_cur,
                );
            }
            ry += row_step;

            // Row 3: Font Size
            frame.texts.push(TextItem {
                spans: Vec::new(),
                text: format!("Font Size: {:.0} px", domain.drawer.font_size),
                left: row_x,
                top: ry + (btn_h - label_fs * 1.25) * 0.5,
                width: 150.0 * s * ui,
                height: btn_h,
                font_size: label_fs,
                color: th.text_secondary,
                bold: false,
                align: TextAlign::Left,
                clip_y: None,
            });
            push_btn(
                &mut frame,
                row_x + row_w - (72.0 * s),
                ry,
                32.0 * s,
                "-",
                ClickAction::SettingsFontDec,
                None,
                false,
            );
            push_btn(
                &mut frame,
                row_x + row_w - (34.0 * s),
                ry,
                34.0 * s,
                "+",
                ClickAction::SettingsFontInc,
                None,
                false,
            );
            ry += row_step;

            // Row 4: Icon Theme
            frame.texts.push(TextItem {
                spans: Vec::new(),
                text: "Icon Theme".to_string(),
                left: row_x,
                top: ry + (btn_h - label_fs * 1.25) * 0.5,
                width: 110.0 * s * ui,
                height: btn_h,
                font_size: label_fs,
                color: th.text_secondary,
                bold: false,
                align: TextAlign::Left,
                clip_y: None,
            });
            push_btn(
                &mut frame,
                row_x + row_w - (124.0 * s),
                ry,
                124.0 * s,
                &th.icon_theme,
                ClickAction::SettingsCycleIconTheme,
                None,
                false,
            );
            ry += row_step;

            // Row 5: Icon Size
            frame.texts.push(TextItem {
                spans: Vec::new(),
                text: format!("Icon Size: {:.0} px", th.icon_size),
                left: row_x,
                top: ry + (btn_h - label_fs * 1.25) * 0.5,
                width: 150.0 * s * ui,
                height: btn_h,
                font_size: label_fs,
                color: th.text_secondary,
                bold: false,
                align: TextAlign::Left,
                clip_y: None,
            });
            push_btn(
                &mut frame,
                row_x + row_w - (72.0 * s),
                ry,
                32.0 * s,
                "-",
                ClickAction::SettingsIconSizeDec,
                None,
                false,
            );
            push_btn(
                &mut frame,
                row_x + row_w - (34.0 * s),
                ry,
                34.0 * s,
                "+",
                ClickAction::SettingsIconSizeInc,
                None,
                false,
            );
            ry += row_step;

            // Row 6: Open mango/config.conf
            push_btn(
                &mut frame,
                row_x,
                ry + (4.0 * s),
                row_w,
                "Edit mango/config.conf",
                ClickAction::SettingsOpenConfig,
                None,
                false,
            );
            ry += row_step + 10.0 * s;

            // Row 7: AI Hero Words (ScrambleText CRUD)
            frame.surface(
                row_x,
                ry - 4.0 * s,
                row_w,
                1.0 * s,
                0.0,
                0.0,
                th.hairline_border,
                [0.0; 4],
                0.0,
                0.0,
            );
            let words = &domain.theme.ui_config.ai_hero_words;
            let loop_on = domain.theme.ui_config.ai_hero_loop_refresh;
            let loop_w = 82.0 * s * ui;
            let loop_h = 20.0 * s * ui;
            frame.texts.push(TextItem {
                spans: Vec::new(),
                text: format!("AI Hero Words ({})", words.len()),
                left: row_x,
                top: ry + 2.0 * s,
                width: (row_w - loop_w - 8.0 * s).max(80.0 * s),
                height: loop_h,
                font_size: label_fs,
                color: th.text_accent,
                bold: true,
                align: TextAlign::Left,
                clip_y: None,
            });
            frame.pill_button(
                row_x + row_w - loop_w,
                ry,
                loop_w,
                loop_h,
                if loop_on { "Loop: ON" } else { "Loop: OFF" },
                10.5 * s * ui,
                if loop_on { th.text_accent } else { th.text_secondary },
                loop_on,
                false,
                loop_on,
                ClickAction::SettingsToggleHeroLoop,
            );
            ry += 26.0 * s * ui;

            // Input + Add/Update button
            let save_w = 56.0 * s * ui;
            let inp_w = (row_w - save_w - 6.0 * s).max(100.0 * s);
            let focused_inp = domain.drawer.settings_word_focused;
            let editing_idx = domain.drawer.settings_word_editing;
            let inp_fill = if th.is_light > 0.5 {
                th.bg_base
            } else {
                crate::theme::srgb_hex_to_linear(0x28, 0x28, 0x2C, 0.85)
            };
            frame.surface(
                row_x,
                ry,
                inp_w,
                btn_h,
                frame.radius_sm,
                if focused_inp { 1.5 * s } else { 1.0 * s },
                inp_fill,
                if focused_inp { th.accent } else { th.hairline_border },
                if focused_inp { 0.4 } else { 0.0 },
                0.0,
            );
            let (inp_disp, inp_col) = if domain.drawer.settings_word_input.is_empty() {
                (
                    if focused_inp {
                        "| 문구 입력 후 Enter...".to_string()
                    } else {
                        "새 히어로 문구 입력...".to_string()
                    },
                    th.text_secondary,
                )
            } else if focused_inp {
                (format!("{}|", domain.drawer.settings_word_input), th.text_primary)
            } else {
                (domain.drawer.settings_word_input.clone(), th.text_primary)
            };
            frame.texts.push(TextItem {
                spans: Vec::new(),
                text: inp_disp,
                left: row_x + 8.0 * s,
                top: ry + (btn_h - btn_fs * 1.25) * 0.5,
                width: inp_w - 16.0 * s,
                height: btn_h,
                font_size: btn_fs,
                color: inp_col,
                bold: false,
                align: TextAlign::Left,
                clip_y: Some([ry, ry + btn_h]),
            });
            frame.hitbox_px(row_x, ry, inp_w, btn_h, ClickAction::SettingsWordFocusInput);

            let save_lbl = if editing_idx.is_some() { "수정" } else { "추가" };
            push_btn(
                &mut frame,
                row_x + inp_w + 6.0 * s,
                ry,
                save_w,
                save_lbl,
                ClickAction::SettingsWordSave,
                Some([th.accent[0], th.accent[1], th.accent[2], 0.28]),
                editing_idx.is_some(),
            );
            ry += row_step;

            // Registered words list (with Edit & Delete buttons)
            let w_row_h = 26.0 * s * ui;
            let w_row_step = 30.0 * s * ui;
            let act_w = 26.0 * s * ui;
            for (widx, word) in words.iter().take(6).enumerate() {
                if ry + w_row_h > modal_y + modal_h - 8.0 * s {
                    break;
                }
                let is_ed = editing_idx == Some(widx);
                let text_w = (row_w - act_w * 2.0 - 12.0 * s).max(60.0 * s);
                frame.surface(
                    row_x,
                    ry,
                    text_w,
                    w_row_h,
                    frame.radius_sm,
                    if is_ed { 1.2 * s } else { 0.0 },
                    th.bg_elevated,
                    if is_ed { th.accent } else { th.hairline_border },
                    if is_ed { 0.3 } else { 0.0 },
                    0.0,
                );
                frame.texts.push(TextItem {
                    spans: Vec::new(),
                    text: word.clone(),
                    left: row_x + 8.0 * s,
                    top: ry + (w_row_h - btn_fs * 1.25) * 0.5,
                    width: text_w - 14.0 * s,
                    height: w_row_h,
                    font_size: btn_fs,
                    color: if is_ed { th.text_accent } else { th.text_primary },
                    bold: is_ed,
                    align: TextAlign::Left,
                    clip_y: Some([ry, ry + w_row_h]),
                });
                frame.hitbox_px(row_x, ry, text_w, w_row_h, ClickAction::SettingsWordEdit(widx));

                let ed_x = row_x + text_w + 4.0 * s;
                frame.pill_button(
                    ed_x,
                    ry,
                    act_w,
                    w_row_h,
                    "✎",
                    btn_fs,
                    if is_ed { th.text_accent } else { th.text_secondary },
                    is_ed,
                    false,
                    false,
                    ClickAction::SettingsWordEdit(widx),
                );
                let del_x = ed_x + act_w + 4.0 * s;
                frame.pill_button(
                    del_x,
                    ry,
                    act_w,
                    w_row_h,
                    "×",
                    btn_fs,
                    th.text_danger,
                    false,
                    false,
                    false,
                    ClickAction::SettingsWordDelete(widx),
                );
                ry += w_row_step;
            }
        }

        let menu_t = domain.drawer.anim_menu_t.clamp(0.0, 1.0);
        if domain.drawer.menu_open || menu_t > 0.01 {
            // 21st.dev Animated Dropdown (Shatlyk1011 / Emerald UI):
            // 부드러운 expand/collapse + 항목별 스태거드 진입 + 1px 헤어라인 구분선
            let ease_t = 1.0 - (1.0 - menu_t).powi(3);
            let theme_item = format!("Theme: {}", th.mode.label());
            let menu_items: [(&str, ClickAction); 5] = [
                (&theme_item, ClickAction::ToggleTheme),
                ("Keybinds", ClickAction::MenuKeybinds),
                ("Settings", ClickAction::MenuSettings),
                ("Info", ClickAction::MenuInfo),
                ("Quit", ClickAction::MenuQuit),
            ];
            let menu_w = 176.0 * s * ui.min(1.3);
            let menu_pad = 4.0 * s;
            let item_h = 34.0 * s * ui;
            let full_h = menu_pad * 2.0 + (menu_items.len() as f32) * item_h;
            let cur_h = (full_h * (0.28 + 0.72 * ease_t)).max(20.0 * s);
            let slide_y = (1.0 - ease_t) * (-8.0 * s);
            let menu_x = panel_x + inner_pad;
            let menu_y = header_y + header_h + (6.0 * s) + slide_y;

            texts.retain_mut(|t| {
                if t.top < header_y + header_h {
                    return true;
                }
                let t_right = t.left + t.width;
                let t_bottom = t.top + t.height;
                let overlaps_y = t_bottom > menu_y && t.top < menu_y + cur_h;
                let menu_right = menu_x + menu_w;
                if !overlaps_y || t_right <= menu_x || t.left >= menu_right {
                    return true;
                }
                if t.align == crate::renderer::TextAlign::Center {
                    let center_x = t.left + t.width * 0.5;
                    return center_x < menu_x || center_x > menu_right;
                }
                if t_right > menu_right {
                    t.left = menu_right;
                    t.width = (t_right - menu_right).max(0.0);
                    t.width > 4.0 * s
                } else {
                    false
                }
            });

            let mut menu_bg = th.bg_surface_high;
            menu_bg[3] = menu_bg[3].max(0.95) * ease_t;
            let mut menu_border = if th.is_light > 0.5 {
                [0.0, 0.0, 0.0, 0.14]
            } else {
                [1.0, 1.0, 1.0, 0.16]
            };
            menu_border[3] *= ease_t;
            frame.surface(
                menu_x,
                menu_y,
                menu_w,
                cur_h,
                10.0 * s,
                1.4 * s,
                menu_bg,
                menu_border,
                0.0,
                0.0,
            );

            let menu_fs = 12.8 * s * ui;
            let div_col = if th.is_light > 0.5 {
                [0.0, 0.0, 0.0, 0.08 * ease_t]
            } else {
                [1.0, 1.0, 1.0, 0.09 * ease_t]
            };
            let menu_clip = Some([menu_y + 2.0 * s, menu_y + cur_h - 2.0 * s]);
            for (idx, (label, action)) in menu_items.iter().enumerate() {
                // 스태거드 진입: 위 항목부터 순차적으로 부드럽게 슬라이드 & 페이드인
                let stagger_delay = (idx as f32) * 0.075;
                let item_t = ((menu_t - stagger_delay) / (1.0 - stagger_delay).max(0.25))
                    .clamp(0.0, 1.0);
                let item_ease = 1.0 - (1.0 - item_t).powi(2);
                let item_slide = (1.0 - item_ease) * (-6.0 * s);
                let iy = menu_y + menu_pad + (idx as f32) * item_h + item_slide;
                if iy + item_h * 0.3 > menu_y + cur_h {
                    continue;
                }
                let ix = menu_x + menu_pad;
                let iw = menu_w - menu_pad * 2.0;

                // 항목 간 1px 헤어라인 구분선 (Animated Dropdown 시그니처)
                if idx > 0 && iy > menu_y + 4.0 * s && iy < menu_y + cur_h - 4.0 * s {
                    frame.surface(
                        menu_x + 1.0 * s,
                        iy,
                        menu_w - 2.0 * s,
                        1.0 * s,
                        0.0,
                        0.0,
                        div_col,
                        div_col,
                        0.0,
                        0.0,
                    );
                }

                let hover_f = frame.hover_factor(*action, false);
                if hover_f > 0.01 && domain.drawer.menu_open {
                    let mut hov_bg = th.bg_elevated;
                    hov_bg[3] = (hov_bg[3].max(0.65)) * item_ease;
                    frame.surface(
                        ix,
                        iy + 2.0 * s,
                        iw,
                        (item_h - 4.0 * s).min((menu_y + cur_h - iy - 3.0 * s).max(0.0)),
                        6.0 * s,
                        0.0,
                        hov_bg,
                        th.hairline_border,
                        0.0,
                        hover_f,
                    );
                }
                let base_col = if *action == ClickAction::MenuQuit {
                    th.text_danger
                } else {
                    th.text_primary
                };
                let [r, g, b, a] = base_col.as_rgba();
                let faded_col =
                    glyphon::Color::rgba(r, g, b, ((a as f32) * item_ease).round() as u8);
                frame.texts.push(TextItem {
                    spans: Vec::new(),
                    text: (*label).to_string(),
                    left: ix + (10.0 * s),
                    top: iy + (item_h - menu_fs * 1.25) * 0.5,
                    width: iw - (20.0 * s),
                    height: item_h,
                    font_size: menu_fs,
                    color: faded_col,
                    bold: false,
                    align: TextAlign::Left,
                    clip_y: menu_clip,
                });
                if domain.drawer.menu_open {
                    frame.hitbox_px(ix, iy, iw, item_h, *action);
                }
            }
        }

        capsules.extend(frame.capsules);
        texts.extend(frame.texts);
        hitboxes.extend(frame.hitboxes);
}
