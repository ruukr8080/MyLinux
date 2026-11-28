use crate::renderer::{TextAlign, TextItem};
use crate::state::DomainState;
use crate::ui::{ClickAction, UiFrame};

/// Builds the MangoWC keybind cheatsheet overlay frame purely from `DomainState`.
pub(crate) fn build_cheatsheet_frame<'a>(domain: &'a DomainState) -> UiFrame<'a> {
    let s = domain.drawer.scale.max(1) as f32;
    let ui = (domain.drawer.font_size / 13.0).clamp(0.8, 1.8);
    let w = (domain.drawer.width as f32) * s;
    let h = (domain.drawer.height as f32) * s;
    let pad = 16.0 * s;
    let th = &domain.theme.theme;

    let mut frame =
        UiFrame::new(s, th, domain.drawer.hovered_action).with_hover_t(domain.drawer.anim_hover_t);

    frame.surface(
        0.0,
        0.0,
        w,
        h,
        frame.radius_lg,
        frame.border_w,
        th.bg_base,
        th.hairline_border,
        0.0,
        0.0,
    );

    let header_h = 32.0 * s * ui;
    frame.texts.push(TextItem {
        spans: Vec::new(),
        text: "MangoWC Keybind Cheatsheet  (Esc to close · Up/Down to scroll)".to_string(),
        left: pad,
        top: pad + (header_h - 14.0 * s * ui * 1.25) * 0.5,
        width: w - (120.0 * s),
        height: header_h,
        font_size: 14.0 * s * ui,
        color: th.text_accent,
        bold: true,
        align: TextAlign::Left,
        clip_y: None,
    });

    let close_w = header_h;
    let close_x = w - pad - close_w;
    frame.pill_button(
        close_x,
        pad,
        close_w,
        header_h,
        "×",
        15.0 * s * ui,
        th.text_primary,
        false,
        false,
        true,
        ClickAction::CloseDrawer,
    );

    let cols = 2usize;
    let col_gap = 14.0 * s;
    let col_w = (w - pad * 2.0 - col_gap * ((cols - 1) as f32)) / (cols as f32);
    let start_y = pad + header_h + (12.0 * s);
    let mut col_y = [start_y; 2];

    let max_sections = domain.kbd.cheatsheet_sections.len();
    let skip = domain
        .kbd
        .cheatsheet_scroll
        .min(max_sections.saturating_sub(1));
    let item_fs = 11.0 * s * ui;
    let title_fs = 12.2 * s * ui;
    let row_step = 22.0 * s * ui;

    for sec in domain.kbd.cheatsheet_sections.iter().skip(skip) {
        let col = col_y
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .map(|(i, _)| i)
            .unwrap_or(0);

        let card_x = pad + (col as f32) * (col_w + col_gap);
        let card_y = col_y[col];
        let shown_items = sec.items.len().min(10);
        let card_h = (40.0 * s * ui) + (shown_items as f32) * row_step + (10.0 * s);

        if card_y + card_h > h - pad {
            continue;
        }

        frame.surface(
            card_x,
            card_y,
            col_w,
            card_h,
            frame.radius_md,
            1.0 * s,
            th.bg_elevated,
            th.hairline_border,
            0.0,
            0.0,
        );
        let title_w = (col_w - (24.0 * s)).max(40.0 * s);
        frame.texts.push(TextItem {
            spans: Vec::new(),
            text: truncate_cs(&sec.title, title_w, title_fs),
            left: card_x + (12.0 * s),
            top: card_y + (10.0 * s),
            width: title_w,
            height: 22.0 * s * ui,
            font_size: title_fs,
            color: th.text_accent,
            bold: true,
            align: TextAlign::Left,
            clip_y: Some([card_y + 8.0 * s, card_y + 34.0 * s * ui]),
        });

        let combo_w = col_w * 0.36;
        let desc_left = card_x + (12.0 * s) + combo_w + (8.0 * s);
        let desc_w = (card_x + col_w - (12.0 * s) - desc_left).max(40.0 * s);
        for (idx, item) in sec.items.iter().take(shown_items).enumerate() {
            let ry = card_y + (38.0 * s * ui) + (idx as f32) * row_step;
            let row_clip = Some([ry - 1.0 * s, ry + row_step - 1.0 * s]);
            frame.texts.push(TextItem {
                spans: Vec::new(),
                text: truncate_cs(&item.combo, combo_w, item_fs),
                left: card_x + (12.0 * s),
                top: ry,
                width: combo_w,
                height: row_step,
                font_size: item_fs,
                color: th.text_primary,
                bold: true,
                align: TextAlign::Left,
                clip_y: row_clip,
            });
            frame.texts.push(TextItem {
                spans: Vec::new(),
                text: truncate_cs(&item.desc, desc_w, item_fs),
                left: desc_left,
                top: ry,
                width: desc_w,
                height: row_step,
                font_size: item_fs,
                color: th.text_secondary,
                bold: false,
                align: TextAlign::Left,
                clip_y: row_clip,
            });
        }

        col_y[col] += card_h + (10.0 * s);
    }

    frame.scroll_indicator(
        w - (4.0 * s),
        pad + header_h + (4.0 * s),
        (h - pad * 2.0 - header_h - (4.0 * s)).max(60.0 * s),
        max_sections,
        max_sections.saturating_sub(skip).min(4).max(1),
        skip,
    );

    frame
}

fn truncate_cs(s: &str, max_px: f32, font_size: f32) -> String {
    let mut width = 0.0_f32;
    let mut end_byte = 0usize;
    let avg_ascii = font_size * 0.58;
    let avg_wide = font_size * 0.98;
    for (idx, ch) in s.char_indices() {
        let cw = if ch.is_ascii() { avg_ascii } else { avg_wide };
        if width + cw > max_px {
            let trimmed = s[..end_byte].trim_end();
            return format!("{trimmed}…");
        }
        width += cw;
        end_byte = idx + ch.len_utf8();
    }
    s.to_string()
}
