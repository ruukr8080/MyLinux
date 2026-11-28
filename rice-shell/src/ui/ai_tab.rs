use crate::OutputTextBox;
use crate::renderer::{CapsuleInstance, TextAlign, TextItem};
use crate::state::DomainState;
use crate::state::ai_state::AI_SLASH_COMMANDS;
use crate::ui::markdown::{
    MdBlock, estimate_wrapped_lines, measure_markdown_height, parse_markdown_streaming,
    render_markdown_blocks,
};
use crate::ui::tabs::TabDrawCtx;
use crate::ui::{ButtonStyle, ClickAction, UiFrame, selection_range_for_display};

const SCRAMBLE_CHARS: &str = "!@#$%^&*()_+-=[]{}|;:,.<>?/~`░▒▓█▀▄■□▪▫●○◆◇◈◊※†‡";

/// Motion-style ScrambleText: reveals prefix characters linearly over 600ms while
/// scrambling remaining non-space characters with glyph noise.
fn scramble_text(target: &str, progress: f32, tick: u64) -> String {
    if progress >= 1.0 {
        return target.to_string();
    }
    let palette: Vec<char> = SCRAMBLE_CHARS.chars().collect();
    let chars: Vec<char> = target.chars().collect();
    let reveal = (progress.clamp(0.0, 1.0) * (chars.len() as f32)).floor() as usize;
    let mut out = String::with_capacity(target.len() * 2);
    for (i, &ch) in chars.iter().enumerate() {
        if i < reveal || ch == ' ' {
            out.push(ch);
        } else {
            // Fast deterministic xorshift per character & 33ms tick
            let mut x = tick
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                .wrapping_add((i as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
                ^ 0x94D0_49BB_1331_11EB;
            x ^= x >> 30;
            x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x ^= x >> 27;
            out.push(palette[(x as usize) % palette.len()]);
        }
    }
    out
}

pub(crate) fn draw_ai_tab(domain: &mut DomainState, ctx: &mut TabDrawCtx<'_>) {
    let s = ctx.s;
    let ui = ctx.ui;
    let avail_w = ctx.avail_w;
    let body_x = ctx.body_x;
    let body_y = ctx.body_y;
    let body_h = ctx.body_h;
    let glass_card_bg = ctx.glass_card_bg;
    let focused = ctx.focused;
    let cursor_vis = ctx.cursor_vis;
    let cursor_bar_col = ctx.cursor_bar_col;
    let sel_bg_col = ctx.sel_bg_col;
    let ime_preedit = ctx.ime_preedit;
    let capsules = &mut *ctx.capsules;
    let texts = &mut *ctx.texts;
    let hitboxes = &mut *ctx.hitboxes;
    let measurer = &mut *ctx.measurer;
    let desired_ime_rect_ref = &mut *ctx.desired_ime_rect;
    let mut ui_frame = UiFrame::new(s, &domain.theme.theme, domain.drawer.hovered_action)
        .with_hover_t(domain.drawer.anim_hover_t);

    let ui_cfg = &domain.theme.ui_config;
    let chat_my = ui_cfg.chat_margin_y.clamp(0.0, 48.0) * s;
    let in_pad = ui_cfg.input_padding.clamp(14.0, 24.0) * s;
    let out_pad = ui_cfg.output_padding.clamp(4.0, 48.0) * s;
    let in_rad = 16.0 * s;

    let has_messages = !domain.ai.messages.is_empty()
        || !domain.ai.streaming.trim().is_empty()
        || !domain.ai.error.trim().is_empty();
    let has_attachments = !domain.ai.attachments.is_empty();
    let att_row_h = if has_attachments { 30.0 * s * ui } else { 0.0 };
    let toolbar_h = 34.0 * s * ui;
    let base_input_h = (ui_cfg.input_h * ui).clamp(108.0, 180.0) * s + att_row_h;

    // Empty State: Animated AI Chat처럼 화면 중앙에 히어로 + 유리 입력 카드 + 4개 퀵 커맨드 배치
    let is_wide_chips = avail_w >= 430.0 * s;
    let qc_h = 28.0 * s * ui;
    let qc_gap = 8.0 * s;
    let qc_total_h = if is_wide_chips {
        qc_h
    } else {
        qc_h * 2.0 + qc_gap
    };
    let hero_title_fs = (33.0 * s * ui).clamp(25.5 * s, 48.0 * s);
    let hero_block_h = hero_title_fs * 1.35 + 24.0 * s;

    let (input_x, input_y, input_w, input_h) = if !has_messages {
        let card_w = (avail_w * 0.85).max(620.0 * s).min(avail_w);
        let card_h = ((base_input_h - att_row_h) * 2.0).clamp(210.0 * s, 380.0 * s) + att_row_h;
        let card_x = body_x + (avail_w - card_w) * 0.5;
        let stack_h = hero_block_h + card_h + 16.0 * s + qc_total_h;
        let stack_top = body_y + ((body_h - stack_h) * 0.44).max(18.0 * s);

        let elapsed_s = domain.drawer.anim_hero_scramble_epoch.elapsed().as_secs_f32();
        let loop_on = domain.theme.ui_config.ai_hero_loop_refresh;
        let hero_words = &domain.theme.ui_config.ai_hero_words;
        let active_t = (elapsed_s - 1.5).max(0.0);
        let hero_target: &str = if domain.ai.env_agent {
            "41dev KBD & Env Agent"
        } else if !hero_words.is_empty() {
            let w_idx = if loop_on && elapsed_s >= 1.5 {
                ((active_t / 5.0) as usize) % hero_words.len()
            } else {
                0
            };
            hero_words[w_idx].as_str()
        } else {
            "Welcome to the Matrix, Neo."
        };
        let progress = if elapsed_s < 1.5 {
            1.0
        } else {
            let cycle_s = if loop_on { active_t % 5.0 } else { active_t };
            (cycle_s / 1.0).min(1.0)
        };
        let tick = ((elapsed_s * 30.0) as u64).wrapping_add(1);
        let hero_disp = scramble_text(hero_target, progress, tick);

        texts.push(TextItem {
            spans: vec![crate::renderer::TextSpan {
                text: hero_disp.clone(),
                bold: false,
                italic: false,
                mono: true,
                color: Some(domain.theme.theme.text_primary),
            }],
            text: hero_disp,
            left: card_x,
            top: stack_top,
            width: card_w,
            height: hero_title_fs * 1.35,
            font_size: hero_title_fs,
            color: domain.theme.theme.text_primary,
            bold: false,
            align: TextAlign::Center,
            clip_y: None,
        });
        /*
        let hero_sub_fs = (12.0 * s * ui).clamp(10.5 * s, 16.0 * s);
        texts.push(TextItem {
            spans: Vec::new(),
            text: "Type a command or ask a question".to_string(),
            left: card_x,
            top: stack_top + hero_title_fs * 1.35 + 4.0 * s,
            width: card_w,
            height: hero_sub_fs * 1.35,
            font_size: hero_sub_fs,
            color: domain.theme.theme.text_secondary,
            bold: false,
            align: TextAlign::Center,
            clip_y: None,
        });
        */

        let card_y = stack_top + hero_block_h;
        (card_x, card_y, card_w, card_h)
    } else {
        (body_x, body_y + body_h - base_input_h, avail_w, base_input_h)
    };

    let mut input_bg = domain.theme.theme.bg_chat_olive;
    if domain.theme.theme.is_light < 0.5 || ui_cfg.colors.use_custom_colors {
        input_bg[3] = ui_cfg.input_bg_alpha.clamp(0.55, 0.92);
    }
    let is_light = domain.theme.theme.is_light > 0.5;
    let card_border = if is_light {
        [0.0, 0.0, 0.0, 0.12]
    } else {
        [1.0, 1.0, 1.0, 0.12]
    };

    // 플로팅 유리 프롬프트 카드 (border_w = 1.5 -> liquid_glass.wgsl 소프트 앰비언트 섀도우 활성화)
    ui_frame.surface(
        input_x,
        input_y,
        input_w,
        input_h,
        in_rad,
        1.5 * s,
        input_bg,
        card_border,
        domain.drawer.anim_focus_t * 0.45,
        0.0,
    );

    let input_is_empty = domain.ai.input.text.is_empty() && ime_preedit.is_empty();
    let has_sendable = !input_is_empty || has_attachments;
    let input_fs = (ui_cfg.input_font_size * ui).clamp(11.5, 22.0) * s;
    let toolbar_y = input_y + input_h - in_pad * 0.75 - toolbar_h;
    let div_y = toolbar_y - 8.0 * s;
    let att_y = div_y - att_row_h;
    let input_text_left = input_x + in_pad;
    let input_text_top = input_y + in_pad;
    let input_text_w = (input_w - in_pad * 2.0).max(40.0 * s);
    let input_text_h = (att_y - input_text_top - 4.0 * s).max(24.0 * s);
    domain.drawer.active_input_box = Some((
        input_text_left,
        input_text_top,
        input_text_w,
        input_text_h,
        input_fs,
    ));
    let (input_disp, input_cursor_byte) = if input_is_empty {
        (format!("Ask {} a question...", domain.ai.cli_backend), 0)
    } else {
        rice_input::format_input_text(&domain.ai.input.text, domain.ai.input.cursor, ime_preedit)
    };
    let (cx, cy) = if input_is_empty {
        domain.ai.input_scroll = 0.0;
        (0.0, 0.0)
    } else {
        let pos = measurer.measure_cursor_offset(
            &input_disp,
            input_cursor_byte,
            input_text_w,
            100_000.0,
            input_fs,
        );
        let line_h = input_fs * 1.25;
        if pos.1 < domain.ai.input_scroll {
            domain.ai.input_scroll = pos.1;
        } else if pos.1 + line_h > domain.ai.input_scroll + input_text_h {
            domain.ai.input_scroll = pos.1 + line_h - input_text_h;
        }
        domain.ai.input_scroll = domain.ai.input_scroll.max(0.0);
        pos
    };
    let in_scroll = domain.ai.input_scroll;
    *desired_ime_rect_ref = Some([
        input_text_left + cx.max(0.0),
        (input_text_top + cy - in_scroll).clamp(input_text_top, input_text_top + input_text_h),
        2.0 * s,
        input_fs * 1.25,
    ]);
    if !input_is_empty
        && let Some((sel_s, sel_e)) = selection_range_for_display(&domain.ai.input, ime_preedit)
    {
        let rects = measurer.measure_selection_range_rects(
            &input_disp,
            input_text_w,
            100_000.0,
            input_fs,
            sel_s,
            sel_e,
        );
        for [rx, ry, rw, rh] in rects {
            let top = (input_text_top + ry - in_scroll).max(input_text_top);
            let bot = (input_text_top + ry - in_scroll + rh).min(input_text_top + input_text_h);
            if bot > top {
                ui_frame.surface(
                    input_text_left + rx - 2.0 * s,
                    top,
                    rw + 4.0 * s,
                    bot - top,
                    3.0 * s,
                    0.0,
                    sel_bg_col,
                    sel_bg_col,
                    0.0,
                    0.0,
                );
            }
        }
    }
    if focused && (cursor_vis || !ime_preedit.is_empty()) {
        let cur_y = input_text_top + cy - in_scroll + input_fs * 0.08;
        let cur_h = input_fs * 1.15;
        if cur_y + cur_h >= input_text_top && cur_y <= input_text_top + input_text_h {
            let clipped_y = cur_y.max(input_text_top);
            let clipped_bot = (cur_y + cur_h).min(input_text_top + input_text_h);
            ui_frame.surface(
                input_text_left + cx,
                clipped_y,
                1.5 * s,
                (clipped_bot - clipped_y).max(2.0 * s),
                0.5 * s,
                0.0,
                cursor_bar_col,
                cursor_bar_col,
                0.0,
                0.0,
            );
        }
    }
    texts.push(TextItem {
        spans: Vec::new(),
        text: input_disp,
        left: input_text_left,
        top: input_text_top - in_scroll,
        width: input_text_w,
        height: 100_000.0,
        font_size: input_fs,
        color: if input_is_empty {
            domain.theme.theme.text_secondary
        } else {
            domain.theme.theme.text_primary
        },
        bold: false,
        align: TextAlign::Left,
        clip_y: Some([input_text_top, input_text_top + input_text_h]),
    });

    // 첨부 파일 필 칩 행 (clip-1.txt ×)
    if has_attachments {
        let mut ax = input_text_left;
        let att_h = 22.0 * s * ui;
        let att_fs = 10.5 * s * ui;
        for (aidx, att) in domain.ai.attachments.iter().enumerate() {
            let lbl = format!("{}  ×", att.label);
            let aw = (lbl.chars().count() as f32 * att_fs * 0.62 + 16.0 * s).min(150.0 * s);
            if ax + aw > input_x + input_w - in_pad {
                break;
            }
            ui_frame.button_styled(
                ButtonStyle::Subtle,
                ax,
                att_y + 2.0 * s,
                aw,
                att_h,
                6.0 * s,
                &lbl,
                att_fs,
                domain.theme.theme.text_secondary,
                false,
                false,
                false,
                ClickAction::AiRemoveAttachment(aidx),
            );
            ax += aw + 6.0 * s;
        }
    }

    // 입력 영역과 하단 툴바 사이 1px 헤어라인 구분선
    ui_frame.surface(
        input_x + 1.0 * s,
        div_y,
        input_w - 2.0 * s,
        1.0 * s,
        0.0,
        0.0,
        domain.theme.theme.hairline_border,
        [0.0; 4],
        0.0,
        0.0,
    );

    // 하단 툴바: 좌측 [󰁦] [⌘] [agy] [Agent] (대화 시 [Clear]) / 우측 [➤ Send]
    let icon_btn_sz = (toolbar_h * 0.92).clamp(26.0 * s, 36.0 * s);
    let icon_btn_y = toolbar_y + (toolbar_h - icon_btn_sz) * 0.5;
    let icon_fs = (13.0 * s * ui).clamp(11.0 * s, icon_btn_sz * 0.52);
    let mut tx = input_text_left;

    ui_frame.button_styled(
        ButtonStyle::Subtle,
        tx,
        icon_btn_y,
        icon_btn_sz,
        icon_btn_sz,
        8.0 * s,
        "󰁦",
        icon_fs,
        domain.theme.theme.text_secondary,
        has_attachments,
        false,
        false,
        ClickAction::AiAttachClipboard,
    );
    tx += icon_btn_sz + 6.0 * s;

    let cmd_open = domain.ai.is_cmd_palette_visible();
    ui_frame.button_styled(
        ButtonStyle::Subtle,
        tx,
        icon_btn_y,
        icon_btn_sz,
        icon_btn_sz,
        8.0 * s,
        "⌘",
        icon_fs,
        if cmd_open {
            domain.theme.theme.text_accent
        } else {
            domain.theme.theme.text_secondary
        },
        cmd_open,
        false,
        cmd_open,
        ClickAction::AiToggleCmdPalette,
    );
    tx += icon_btn_sz + 8.0 * s;

    let chip_fs = (11.0 * s * ui).clamp(10.0 * s, icon_btn_sz * 0.46);
    let backend_lbl = format!("{} ∨", domain.ai.cli_backend);
    let backend_w = (backend_lbl.chars().count() as f32 * chip_fs * 0.62 + 16.0 * s).max(56.0 * s);
    ui_frame.button_styled(
        ButtonStyle::Subtle,
        tx,
        icon_btn_y,
        backend_w,
        icon_btn_sz,
        8.0 * s,
        &backend_lbl,
        chip_fs,
        domain.theme.theme.text_secondary,
        false,
        false,
        false,
        ClickAction::AiToggleBackend,
    );
    tx += backend_w + 6.0 * s;

    let agent_lbl = if domain.ai.env_agent {
        "KBD ∨"
    } else {
        "General ∨"
    };
    let agent_w = (agent_lbl.chars().count() as f32 * chip_fs * 0.62 + 16.0 * s).max(66.0 * s);
    ui_frame.button_styled(
        ButtonStyle::Subtle,
        tx,
        icon_btn_y,
        agent_w,
        icon_btn_sz,
        8.0 * s,
        agent_lbl,
        chip_fs,
        if domain.ai.env_agent {
            domain.theme.theme.text_accent
        } else {
            domain.theme.theme.text_secondary
        },
        domain.ai.env_agent,
        false,
        domain.ai.env_agent,
        ClickAction::AiToggleAgentMode,
    );
    tx += agent_w + 4.0 * s;

    if has_messages {
        let clr_w = 46.0 * s;
        ui_frame.button_styled(
            ButtonStyle::Ghost,
            tx,
            icon_btn_y,
            clr_w,
            icon_btn_sz,
            8.0 * s,
            "Clear",
            chip_fs,
            domain.theme.theme.text_secondary,
            false,
            false,
            false,
            ClickAction::AiClear,
        );
    }

    // 우측 [➤ Send] / [⠋ Stop] 고대비 필 버튼 (Animated AI Chat 시그니처)
    let send_w = (86.0 * s * ui).clamp(74.0 * s, 108.0 * s);
    let send_h = icon_btn_sz;
    let send_x = input_x + input_w - in_pad - send_w;
    let send_y = icon_btn_y;
    let s_hover_f = ui_frame.hover_factor(ClickAction::AiSendOrStop, false);
    let accent = domain.theme.theme.accent;
    let (send_bg, send_fg, send_bw, send_active, send_label) = if domain.ai.generating {
        let spinners = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧"];
        let frame_idx = ((domain.drawer.anim_clock * 10.0) as usize) % spinners.len();
        let fill = if is_light {
            [0.10, 0.11, 0.13, 0.96]
        } else {
            [0.96, 0.96, 0.96, 0.96]
        };
        let fg = if is_light {
            glyphon::Color::rgb(0xFF, 0xFF, 0xFF)
        } else {
            glyphon::Color::rgb(0x11, 0x12, 0x15)
        };
        (fill, fg, 0.0, 0.85, format!("{} Stop", spinners[frame_idx]))
    } else if has_sendable {
        let fill = if is_light {
            [0.10, 0.11, 0.13, 0.96]
        } else {
            [0.96, 0.96, 0.96, 0.96]
        };
        let fg = if is_light {
            glyphon::Color::rgb(0xFF, 0xFF, 0xFF)
        } else {
            glyphon::Color::rgb(0x11, 0x12, 0x15)
        };
        (
            fill,
            fg,
            0.0,
            if domain.drawer.submit_armed { 1.0 } else { 0.5 },
            "➤  Send".to_string(),
        )
    } else {
        let fill = if is_light {
            [0.0, 0.0, 0.0, 0.06]
        } else {
            [1.0, 1.0, 1.0, 0.06]
        };
        (
            fill,
            domain.theme.theme.text_secondary,
            1.0 * s,
            0.0,
            "➤  Send".to_string(),
        )
    };
    ui_frame.surface(
        send_x,
        send_y,
        send_w,
        send_h,
        send_h * 0.5,
        send_bw,
        send_bg,
        domain.theme.theme.hairline_border,
        send_active,
        s_hover_f,
    );
    let send_fs = (12.0 * s * ui).clamp(10.5 * s, send_h * 0.46);
    texts.push(TextItem {
        spans: Vec::new(),
        text: send_label,
        left: send_x,
        top: send_y + (send_h - send_fs * 1.25) * 0.5,
        width: send_w,
        height: send_h,
        font_size: send_fs,
        color: send_fg,
        bold: has_sendable || domain.ai.generating,
        align: TextAlign::Center,
        clip_y: None,
    });
    ui_frame.hitbox_px(send_x, send_y, send_w, send_h, ClickAction::AiSendOrStop);

    // Empty State 하단 4개 퀵 커맨드 버튼 행 (컴팩트한 버튼 크기 + 크고 또렷한 내부 아이콘/텍스트)
    if !has_messages {
        let qc_y = input_y + input_h + 14.0 * s;
        let qc_fs = (14.0 * s * ui).clamp(12.5 * s, 18.5 * s);
        if is_wide_chips {
            let max_chip_w = ((input_w - qc_gap * 3.0) / 4.0).max(60.0 * s);
            let chip_widths: Vec<f32> = AI_SLASH_COMMANDS
                .iter()
                .map(|(icon, label, _, _)| {
                    let lbl = format!("{icon} {label}");
                    (lbl.chars().count() as f32 * qc_fs * 0.62 + 22.0 * s)
                        .clamp(76.0 * s, max_chip_w)
                })
                .collect();
            let total_w: f32 =
                chip_widths.iter().sum::<f32>() + qc_gap * ((AI_SLASH_COMMANDS.len() - 1) as f32);
            let mut qx = input_x + ((input_w - total_w) * 0.5).max(0.0);
            for (idx, (icon, label, _, _)) in AI_SLASH_COMMANDS.iter().enumerate() {
                let cw = chip_widths[idx];
                ui_frame.button_styled(
                    ButtonStyle::Subtle,
                    qx,
                    qc_y,
                    cw,
                    qc_h,
                    8.0 * s,
                    &format!("{icon} {label}"),
                    qc_fs,
                    domain.theme.theme.text_primary,
                    false,
                    false,
                    false,
                    ClickAction::AiQuickPrompt(idx),
                );
                qx += cw + qc_gap;
            }
        } else {
            let col_w = ((input_w - qc_gap) * 0.5).min(150.0 * s);
            let row_w = col_w * 2.0 + qc_gap;
            let base_x = input_x + ((input_w - row_w) * 0.5).max(0.0);
            for (idx, (icon, label, _, _)) in AI_SLASH_COMMANDS.iter().enumerate() {
                let col = idx % 2;
                let row = idx / 2;
                let qx = base_x + (col as f32) * (col_w + qc_gap);
                let qy = qc_y + (row as f32) * (qc_h + qc_gap);
                ui_frame.button_styled(
                    ButtonStyle::Subtle,
                    qx,
                    qy,
                    col_w,
                    qc_h,
                    8.0 * s,
                    &format!("{icon} {label}"),
                    qc_fs,
                    domain.theme.theme.text_primary,
                    false,
                    false,
                    false,
                    ClickAction::AiQuickPrompt(idx),
                );
            }
        }
    }

    capsules.extend(ui_frame.capsules.drain(..));
    texts.extend(ui_frame.texts.drain(..));
    hitboxes.extend(ui_frame.hitboxes.drain(..));

    // 하단 플로팅 [agy]  Thinking  • • • 필 (Animated AI Chat Thinking indicator)
    if domain.ai.generating {
        let pill_h = 30.0 * s * ui;
        let pill_fs = 11.5 * s * ui;
        let badge_w = 34.0 * s;
        let badge_h = 18.0 * s;
        let pill_w = 154.0 * s * ui;
        let pill_x = input_x + (input_w - pill_w) * 0.5;
        let pill_y = if !has_messages {
            (input_y + input_h + 16.0 * s + qc_total_h + 18.0 * s)
                .min(body_y + body_h - pill_h - 6.0 * s)
        } else {
            input_y - pill_h - 10.0 * s
        };
        let mut p_ui = UiFrame::new(s, &domain.theme.theme, None);
        let mut pill_bg = domain.theme.theme.bg_surface_high;
        pill_bg[3] = pill_bg[3].max(0.92);
        p_ui.surface(
            pill_x,
            pill_y,
            pill_w,
            pill_h,
            pill_h * 0.5,
            1.4 * s,
            pill_bg,
            card_border,
            0.15,
            0.0,
        );
        let bx = pill_x + 8.0 * s;
        let by = pill_y + (pill_h - badge_h) * 0.5;
        p_ui.surface(
            bx,
            by,
            badge_w,
            badge_h,
            badge_h * 0.5,
            0.0,
            domain.theme.theme.bg_elevated,
            [0.0; 4],
            0.0,
            0.0,
        );
        p_ui.texts.push(TextItem {
            spans: Vec::new(),
            text: domain.ai.cli_backend.clone(),
            left: bx,
            top: by + (badge_h - 9.5 * s * 1.25) * 0.5,
            width: badge_w,
            height: badge_h,
            font_size: 9.5 * s,
            color: domain.theme.theme.text_primary,
            bold: true,
            align: TextAlign::Center,
            clip_y: None,
        });
        p_ui.texts.push(TextItem {
            spans: Vec::new(),
            text: "Thinking".to_string(),
            left: bx + badge_w + 8.0 * s,
            top: pill_y + (pill_h - pill_fs * 1.25) * 0.5,
            width: 62.0 * s * ui,
            height: pill_h,
            font_size: pill_fs,
            color: domain.theme.theme.text_secondary,
            bold: false,
            align: TextAlign::Left,
            clip_y: None,
        });
        let dot_sz = 4.2 * s;
        let dot_gap = 4.0 * s;
        let dx0 = pill_x + pill_w - 14.0 * s - (dot_sz * 3.0 + dot_gap * 2.0);
        let clk = domain.drawer.anim_clock * 6.5;
        for i in 0..3 {
            let phase = (i as f32) * 0.85;
            let wave = (0.5 + 0.5 * (clk - phase).sin()).powi(2);
            let dy = pill_y + (pill_h - dot_sz) * 0.5 - wave * 3.0 * s;
            p_ui.surface(
                dx0 + (i as f32) * (dot_sz + dot_gap),
                dy,
                dot_sz,
                dot_sz,
                dot_sz * 0.5,
                0.0,
                [accent[0], accent[1], accent[2], 0.35 + 0.65 * wave],
                [0.0; 4],
                0.0,
                0.0,
            );
        }
        capsules.extend(p_ui.capsules);
        texts.extend(p_ui.texts);
    }

    let feed_y = body_y;
    let feed_h = (input_y - chat_my - feed_y).max(60.0 * s);
    let out_fs = domain.theme.ui_config.output_font_size * s * ui;
    let line_h = out_fs * 1.25;

    domain.ai.sync_md_cache();

    struct ChatCard {
        msg_idx: Option<usize>,
        is_user: bool,
        is_error: bool,
        is_streaming_card: bool,
        use_last_msg_fade: bool,
        header: String,
        body: String,
        md_blocks: Option<Vec<MdBlock>>,
    }
    let last_msg_idx = domain.ai.messages.len().checked_sub(1);
    let mut cards: Vec<ChatCard> = Vec::new();
    for (idx, m) in domain.ai.messages.iter().enumerate() {
        let md_blocks = if m.is_user {
            None
        } else {
            domain.ai.md_cache.get(idx).and_then(|c| c.clone())
        };
        let use_last_msg_fade = !m.is_user
            && !domain.ai.generating
            && last_msg_idx == Some(idx)
            && !domain.ai.last_msg_marks.is_empty();
        cards.push(ChatCard {
            msg_idx: if m.is_user { None } else { Some(idx) },
            is_user: m.is_user,
            is_error: false,
            is_streaming_card: false,
            use_last_msg_fade,
            header: if m.is_user {
                "You".to_string()
            } else {
                "AI".to_string()
            },
            body: m.content.trim().to_string(),
            md_blocks,
        });
    }
    if domain.ai.generating || !domain.ai.streaming.trim().is_empty() {
        let body = if domain.ai.streaming.trim().is_empty() {
            "응답 생성 중...".to_string()
        } else {
            domain.ai.streaming.trim().to_string()
        };
        let md_blocks = Some(parse_markdown_streaming(&body, true));
        cards.push(ChatCard {
            msg_idx: None,
            is_user: false,
            is_error: false,
            is_streaming_card: true,
            use_last_msg_fade: false,
            header: if domain.ai.generating {
                "AI · 생성 중".to_string()
            } else {
                "AI".to_string()
            },
            body,
            md_blocks,
        });
    }
    if !domain.ai.error.trim().is_empty() {
        cards.push(ChatCard {
            msg_idx: None,
            is_user: false,
            is_error: true,
            is_streaming_card: false,
            use_last_msg_fade: false,
            header: "Error".to_string(),
            body: domain.ai.error.trim().to_string(),
            md_blocks: None,
        });
    }

    let copy_active_now = domain
        .drawer
        .copied_feedback_until
        .is_some_and(|u| std::time::Instant::now() < u);

    if !cards.is_empty() {
        let feed_inner_x = body_x + out_pad;
        let feed_inner_w = (avail_w - out_pad * 2.0).max(60.0 * s);
        let card_pad = 12.0 * s;
        let card_gap = 10.0 * s;
        let header_row_h = (out_fs * 1.35).max(18.0 * s);

        let mut card_heights: Vec<f32> = Vec::with_capacity(cards.len());
        let mut total_content_h = 0.0_f32;
        for (i, c) in cards.iter().enumerate() {
            let indent = if c.is_user { 24.0 * s } else { 0.0 };
            let text_w = (feed_inner_w - indent - card_pad * 2.0).max(40.0 * s);
            let body_h_est = if let Some(blocks) = &c.md_blocks {
                measure_markdown_height(&domain.theme.theme, blocks, text_w, out_fs, s, measurer)
            } else {
                let n = estimate_wrapped_lines(&c.body, text_w, out_fs);
                (n as f32) * line_h
            };
            let ch = card_pad * 1.5 + header_row_h + body_h_est + 4.0 * s;
            card_heights.push(ch);
            total_content_h += ch;
            if i + 1 < cards.len() {
                total_content_h += card_gap;
            }
        }

        let view_h = (feed_h - out_pad * 2.0).max(40.0 * s);
        let max_scroll_px = (total_content_h - view_h).max(0.0);
        let max_scroll_steps = (max_scroll_px / line_h).ceil() as usize;
        let clamped_scroll = domain.ai.scroll.min(max_scroll_steps);
        domain.ai.scroll = clamped_scroll;

        let scroll_px = domain.drawer.anim_ai_scroll_px.min(max_scroll_px);
        let mut cur_y = feed_y + out_pad + (view_h - total_content_h).min(0.0) + scroll_px;
        let clip_top = feed_y + out_pad * 0.5;
        let clip_bottom = feed_y + feed_h - out_pad * 0.5;

        let mut card_ui = UiFrame::new(s, &domain.theme.theme, domain.drawer.hovered_action)
            .with_hover_t(domain.drawer.anim_hover_t);
        for (card_idx, (c, ch)) in cards.into_iter().zip(card_heights.into_iter()).enumerate() {
            let card_top = cur_y;
            let card_bottom = cur_y + ch;
            cur_y += ch + card_gap;

            if card_bottom < clip_top || card_top > clip_bottom {
                continue;
            }
            let draw_top = card_top.max(clip_top);
            let draw_bottom = card_bottom.min(clip_bottom);
            let draw_h = draw_bottom - draw_top;
            if draw_h < header_row_h + card_pad {
                continue;
            }

            let indent = if c.is_user { 24.0 * s } else { 0.0 };
            let cx = feed_inner_x + indent;
            let cw = (feed_inner_w - indent).max(60.0 * s);
            let (card_bg, card_accent, card_active, card_bw) = if c.is_error {
                let d = domain.theme.theme.danger;
                ([d[0], d[1], d[2], 0.14], d, 0.35, ui_frame.border_w)
            } else if c.is_user {
                (
                    glass_card_bg,
                    domain.theme.theme.accent,
                    0.0,
                    ui_frame.border_w,
                )
            } else {
                (
                    domain.theme.theme.bg_elevated,
                    domain.theme.theme.accent,
                    0.0,
                    0.0,
                )
            };
            capsules.push(CapsuleInstance {
                rect: [cx, draw_top, cw, draw_h],
                params: [12.0 * s, card_bw, card_active, 0.0],
                bg_color: card_bg,
                border_color: domain.theme.theme.hairline_border,
                accent_color: card_accent,
            });

            let head_fs = (out_fs * 0.88).max(10.0 * s);
            let head_y = card_top + card_pad * 0.75;
            if head_y + header_row_h > clip_top && head_y < clip_bottom {
                texts.push(TextItem {
                    spans: Vec::new(),
                    text: c.header,
                    left: cx + card_pad,
                    top: head_y,
                    width: (cw - card_pad * 2.0 - 64.0 * s).max(40.0 * s),
                    height: header_row_h,
                    font_size: head_fs,
                    color: if c.is_error {
                        domain.theme.theme.text_danger
                    } else {
                        domain.theme.theme.text_accent
                    },
                    bold: true,
                    align: TextAlign::Left,
                    clip_y: Some([clip_top, clip_bottom]),
                });
            }

            if let Some(m_idx) = c.msg_idx {
                let is_copied = copy_active_now && domain.drawer.copied_msg_idx == Some(m_idx);
                let cp_sz = (header_row_h + 4.0 * s).clamp(22.0 * s, 28.0 * s);
                let cp_x = cx + cw - card_pad - cp_sz;
                let cp_y = card_top + card_pad * 0.55;
                if cp_y >= clip_top && cp_y + cp_sz <= clip_bottom {
                    let cp_t = if is_copied {
                        domain.drawer.anim_copy_t.max(0.01)
                    } else {
                        0.0
                    };
                    card_ui.animated_copy_button(
                        cp_x,
                        cp_y,
                        cp_sz,
                        cp_t,
                        ClickAction::CopyAiMessage(m_idx),
                    );
                }
            }

            let body_top = card_top + card_pad * 0.75 + header_row_h;
            let body_full_h = (card_bottom - body_top - card_pad * 0.6).max(12.0 * s);
            if body_top + body_full_h > clip_top && body_top < clip_bottom {
                let body_left = cx + card_pad;
                let body_w = (cw - card_pad * 2.0).max(40.0 * s);
                if let Some(blocks) = &c.md_blocks {
                    let fade_marks = if c.is_streaming_card {
                        Some(domain.ai.stream_marks.as_slice())
                    } else if c.use_last_msg_fade {
                        Some(domain.ai.last_msg_marks.as_slice())
                    } else {
                        None
                    };
                    let copied_cb = if copy_active_now {
                        domain.drawer.copied_code_block
                    } else {
                        None
                    };
                    render_markdown_blocks(
                        &domain.theme.theme,
                        blocks,
                        body_left,
                        body_top,
                        body_w,
                        out_fs,
                        s,
                        clip_top,
                        clip_bottom,
                        card_idx,
                        c.msg_idx,
                        copied_cb,
                        domain.drawer.anim_copy_t,
                        domain.drawer.hovered_action,
                        domain.drawer.anim_hover_t,
                        domain.drawer.output_sel,
                        fade_marks,
                        measurer,
                        &mut *capsules,
                        &mut *texts,
                        &mut *hitboxes,
                        &mut domain.drawer.output_text_boxes,
                    );
                } else {
                    domain.drawer.output_text_boxes.push(OutputTextBox {
                        card_idx,
                        text: c.body.clone(),
                        left: body_left,
                        top: body_top,
                        width: body_w,
                        bottom: card_bottom - card_pad * 0.6,
                        font_size: out_fs,
                        clip_top,
                        clip_bottom,
                    });
                    if let Some((sel_card, sel_a, sel_b)) = domain.drawer.output_sel
                        && sel_card == card_idx
                        && sel_a != sel_b
                    {
                        let (sel_s, sel_e) = (
                            sel_a.min(sel_b).min(c.body.len()),
                            sel_a.max(sel_b).min(c.body.len()),
                        );
                        let rects = measurer.measure_selection_range_rects(
                            &c.body,
                            body_w,
                            100_000.0,
                            out_fs,
                            sel_s,
                            sel_e,
                        );
                        let sel_col = [
                            domain.theme.theme.accent[0],
                            domain.theme.theme.accent[1],
                            domain.theme.theme.accent[2],
                            0.32,
                        ];
                        for [rx, ry, rw, rh] in rects {
                            let top = (body_top + ry).max(clip_top);
                            let bot = (body_top + ry + rh).min(clip_bottom);
                            if bot > top {
                                capsules.push(CapsuleInstance {
                                    rect: [
                                        body_left + rx - 2.0 * s,
                                        top,
                                        rw + 4.0 * s,
                                        bot - top,
                                    ],
                                    params: [3.0 * s, 0.0, 0.0, 0.0],
                                    bg_color: sel_col,
                                    border_color: [0.0; 4],
                                    accent_color: [0.0; 4],
                                });
                            }
                        }
                    }
                    texts.push(TextItem {
                        spans: Vec::new(),
                        text: c.body,
                        left: body_left,
                        top: body_top,
                        width: body_w,
                        height: body_full_h,
                        font_size: out_fs,
                        color: domain.theme.theme.text_primary,
                        bold: false,
                        align: TextAlign::Left,
                        clip_y: Some([clip_top, clip_bottom]),
                    });
                }
            }
        }

        let total_steps = ((total_content_h / line_h).ceil() as usize).max(1);
        let vis_steps = ((view_h / line_h).floor() as usize).max(1);
        let top_offset = max_scroll_steps.saturating_sub(clamped_scroll);
        card_ui.scroll_indicator(
            body_x + avail_w,
            feed_y,
            feed_h,
            total_steps,
            vis_steps,
            top_offset,
        );
        capsules.extend(card_ui.capsules);
        texts.extend(card_ui.texts);
        hitboxes.extend(card_ui.hitboxes);
    }

    // 슬래시 커맨드 팔레트 팝오버 (입력창 바로 위로 부드럽게 전개 — 필터링 + 키보드 선택 강조)
    let cmd_t = domain.drawer.anim_cmd_palette_t.clamp(0.0, 1.0);
    let filtered_cmds = domain.ai.filtered_slash_commands();
    if (cmd_open || cmd_t > 0.01) && !filtered_cmds.is_empty() {
        let ease = 1.0 - (1.0 - cmd_t).powi(3);
        let row_h = 34.0 * s * ui;
        let pal_pad = 6.0 * s;
        let full_h = pal_pad * 2.0 + (filtered_cmds.len() as f32) * row_h;
        let cur_h = (full_h * (0.30 + 0.70 * ease)).max(24.0 * s);
        let pal_w = input_w;
        let pal_x = input_x;
        let pal_y = (input_y - cur_h - 8.0 * s + (1.0 - ease) * 8.0 * s).max(body_y + 4.0 * s);

        let mut pal_ui = UiFrame::new(s, &domain.theme.theme, domain.drawer.hovered_action)
            .with_hover_t(domain.drawer.anim_hover_t);
        let mut pal_bg = domain.theme.theme.bg_surface_high;
        pal_bg[3] = pal_bg[3].max(0.96) * ease;
        let mut pal_border = card_border;
        pal_border[3] *= ease;
        pal_ui.surface(
            pal_x,
            pal_y,
            pal_w,
            cur_h,
            12.0 * s,
            1.5 * s,
            pal_bg,
            pal_border,
            0.0,
            0.0,
        );

        let pal_fs = 12.2 * s * ui;
        let pal_clip = Some([pal_y + 2.0 * s, pal_y + cur_h - 2.0 * s]);
        let sel_row = domain.ai.cmd_palette_selected.min(filtered_cmds.len() - 1);
        for (row_idx, &cmd_idx) in filtered_cmds.iter().enumerate() {
            let (icon, label, prefix, _) = AI_SLASH_COMMANDS[cmd_idx];
            let iy = pal_y + pal_pad + (row_idx as f32) * row_h;
            if iy + row_h * 0.3 > pal_y + cur_h {
                continue;
            }
            let act = ClickAction::AiQuickPrompt(cmd_idx);
            let hov_f = pal_ui.hover_factor(act, false);
            let is_sel = row_idx == sel_row;
            if (is_sel || hov_f > 0.01) && cmd_open {
                pal_ui.surface(
                    pal_x + pal_pad,
                    iy + 1.0 * s,
                    pal_w - pal_pad * 2.0,
                    row_h - 2.0 * s,
                    7.0 * s,
                    0.0,
                    domain.theme.theme.bg_elevated,
                    [0.0; 4],
                    if is_sel { 0.35 } else { 0.0 },
                    hov_f.max(if is_sel { 0.5 } else { 0.0 }),
                );
            }
            let base_p = if is_sel {
                domain.theme.theme.text_accent
            } else {
                domain.theme.theme.text_primary
            };
            let [r, g, b, a] = base_p.as_rgba();
            let p_col = glyphon::Color::rgba(r, g, b, ((a as f32) * ease).round() as u8);
            let [sr, sg, sb, sa] = domain.theme.theme.text_secondary.as_rgba();
            let s_col = glyphon::Color::rgba(sr, sg, sb, ((sa as f32) * ease).round() as u8);
            pal_ui.texts.push(TextItem {
                spans: Vec::new(),
                text: format!("{icon}   {label}"),
                left: pal_x + pal_pad + 10.0 * s,
                top: iy + (row_h - pal_fs * 1.25) * 0.5,
                width: pal_w * 0.55,
                height: row_h,
                font_size: pal_fs,
                color: p_col,
                bold: is_sel,
                align: TextAlign::Left,
                clip_y: pal_clip,
            });
            pal_ui.texts.push(TextItem {
                spans: Vec::new(),
                text: prefix.to_string(),
                left: pal_x + pal_w * 0.56,
                top: iy + (row_h - pal_fs * 1.25) * 0.5,
                width: pal_w * 0.40,
                height: row_h,
                font_size: pal_fs * 0.92,
                color: s_col,
                bold: false,
                align: TextAlign::Left,
                clip_y: pal_clip,
            });
            if cmd_open {
                pal_ui.hitbox_px(pal_x + pal_pad, iy, pal_w - pal_pad * 2.0, row_h, act);
            }
        }
        capsules.extend(pal_ui.capsules);
        texts.extend(pal_ui.texts);
        hitboxes.extend(pal_ui.hitboxes);
    }
}
