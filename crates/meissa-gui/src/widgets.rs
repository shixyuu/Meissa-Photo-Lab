//! Reusable LightCraft-style darkroom UI widgets.

use std::ops::RangeInclusive;

use egui::{
    Align2, Color32, CornerRadius, FontId, Rect, Response, RichText, Sense, Stroke, Ui, pos2,
    vec2,
};

use crate::theme::Tokens;

/// Renders a compact rounded status badge pill (`DUAL ISO`, `SP`, `DP`, `ONNX`, `OK`, etc.).
pub fn lc_pill_badge(ui: &mut Ui, bg: Color32, fg: Color32, text: &str) {
    let font = FontId::proportional(9.5);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let size = galley.size() + vec2(10.0, 4.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(4), bg);
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, fg);
}

/// Flat toolbar / tool-rail button matching LightCraft's chrome style.
pub fn lc_icon_button(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    tooltip: &str,
    active: bool,
    size: egui::Vec2,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if active {
        t.tool_active
    } else if resp.is_pointer_button_down_on() {
        t.pressed
    } else if resp.hovered() {
        t.hover
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active {
        t.focus
    } else if resp.hovered() {
        t.text
    } else {
        t.text_label
    };
    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, CornerRadius::same(5), bg);
    }
    if active {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(5),
            Stroke::new(1.0, t.accent.gamma_multiply(0.75)),
            egui::StrokeKind::Inside,
        );
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.5),
        fg,
    );
    resp.on_hover_text(tooltip)
}

/// Vector-drawn sidebar toggle icon button (avoids missing Unicode glyphs on Linux/headless fonts).
pub fn lc_sidebar_icon_button(
    ui: &mut Ui,
    t: &Tokens,
    is_left: bool,
    tooltip: &str,
    active: bool,
    size: egui::Vec2,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if active {
        t.tool_active
    } else if resp.is_pointer_button_down_on() {
        t.pressed
    } else if resp.hovered() {
        t.hover
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active {
        t.focus
    } else if resp.hovered() {
        t.text
    } else {
        t.text_label
    };
    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, CornerRadius::same(5), bg);
    }
    if active {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(5),
            Stroke::new(1.0, t.accent.gamma_multiply(0.75)),
            egui::StrokeKind::Inside,
        );
    }
    let icon = Rect::from_center_size(rect.center(), vec2(14.0, 11.0));
    ui.painter().rect_stroke(
        icon,
        CornerRadius::same(2),
        Stroke::new(1.2, fg),
        egui::StrokeKind::Inside,
    );
    let split_x = if is_left {
        icon.left() + 4.5
    } else {
        icon.right() - 4.5
    };
    ui.painter().line_segment(
        [pos2(split_x, icon.top() + 1.0), pos2(split_x, icon.bottom() - 1.0)],
        Stroke::new(1.2, fg),
    );
    if active {
        let fill = if is_left {
            Rect::from_min_max(icon.min + vec2(1.0, 1.0), pos2(split_x, icon.bottom() - 1.0))
        } else {
            Rect::from_min_max(pos2(split_x, icon.top() + 1.0), icon.max - vec2(1.0, 1.0))
        };
        ui.painter().rect_filled(fill, 0.0, fg.gamma_multiply(0.55));
    }
    resp.on_hover_text(tooltip)
}

/// Primary accent action button (`Export DNG`).
pub fn lc_accent_button(ui: &mut Ui, t: &Tokens, label: &str, enabled: bool) -> Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .size(12.0)
            .strong()
            .color(if enabled { t.on_accent } else { t.text_disabled }),
    )
    .fill(if enabled { t.accent } else { t.button })
    .stroke(Stroke::new(
        1.0,
        if enabled {
            t.focus.gamma_multiply(0.45)
        } else {
            t.divider
        },
    ))
    .corner_radius(CornerRadius::same(5))
    .min_size(vec2(0.0, 26.0));
    ui.add_enabled(enabled, btn)
}

/// Collapsible darkroom section with hairline divider, chevron, optional hover tooltip, and optional toggle.
#[allow(clippy::too_many_arguments)]
pub fn lc_section(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: &str,
    title: &str,
    tooltip: Option<&str>,
    default_open: bool,
    mut enabled_toggle: Option<&mut bool>,
    add_body: impl FnOnce(&mut Ui),
) {
    let id = ui.make_persistent_id(("lc_section", id_salt));
    let mut open = ui
        .data_mut(|d| d.get_temp::<bool>(id))
        .unwrap_or(default_open);

    // Hairline top divider
    let (div_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(div_rect, 0.0, t.divider);

    let header_h = 30.0;
    let width = ui.available_width();
    let (header_rect, _) = ui.allocate_exact_size(vec2(width, header_h), Sense::hover());

    let toggle_w = if enabled_toggle.is_some() { 38.0 } else { 0.0 };
    let click_rect = Rect::from_min_max(
        header_rect.min,
        pos2(header_rect.right() - toggle_w, header_rect.bottom()),
    );
    let mut hdr_resp = ui.interact(click_rect, id.with("hdr"), Sense::click());
    if hdr_resp.hovered() {
        ui.painter()
            .rect_filled(click_rect, 0.0, t.hover.gamma_multiply(0.4));
    }
    if hdr_resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    if let Some(tip) = tooltip {
        hdr_resp = hdr_resp.on_hover_text(tip);
    }
    let _ = hdr_resp;

    let chev = if open { "▾" } else { "▸" };
    ui.painter().text(
        pos2(header_rect.left() + 10.0, header_rect.center().y),
        Align2::LEFT_CENTER,
        chev,
        FontId::proportional(11.0),
        t.text_dim,
    );
    ui.painter().text(
        pos2(header_rect.left() + 24.0, header_rect.center().y),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(12.0),
        t.text,
    );

    if let Some(ref mut enabled) = enabled_toggle {
        let sw_rect = Rect::from_center_size(
            pos2(header_rect.right() - 20.0, header_rect.center().y),
            vec2(28.0, 15.0),
        );
        let sw_resp = ui.interact(sw_rect, id.with("toggle"), Sense::click());
        if sw_resp.clicked() {
            **enabled = !**enabled;
        }
        let track_col = if **enabled { t.accent } else { t.track };
        ui.painter()
            .rect_filled(sw_rect, CornerRadius::same(8), track_col);
        let knob_x = if **enabled {
            sw_rect.right() - 7.5
        } else {
            sw_rect.left() + 7.5
        };
        ui.painter()
            .circle_filled(pos2(knob_x, sw_rect.center().y), 5.5, Color32::WHITE);
    }

    if open {
        egui::Frame::NONE
            .inner_margin(egui::Margin {
                left: 12,
                right: 12,
                top: 4,
                bottom: 10,
            })
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                add_body(ui);
            });
    }
}

/// Full-width slider row with label left, tabular value right, double-click reset, and hover tooltip.
#[allow(clippy::too_many_arguments)]
pub fn lc_slider(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
    default_val: f32,
    suffix: &str,
    tooltip: &str,
) -> bool {
    let mut changed = false;
    let id = ui.make_persistent_id(("lc_slider", label));
    let width = ui.available_width();
    let row_h = 34.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, row_h), Sense::hover());

    let label_rect = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 16.0));
    let mut lbl_resp = ui.interact(label_rect, id.with("lbl"), Sense::click());
    if lbl_resp.double_clicked() && (*value - default_val).abs() > 1e-6 {
        *value = default_val;
        changed = true;
    }
    if !tooltip.is_empty() {
        lbl_resp = lbl_resp.on_hover_text(tooltip);
    }
    let _ = lbl_resp;

    ui.painter().text(
        pos2(rect.left(), rect.top() + 8.0),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(11.0),
        t.text_label,
    );
    let val_text = if suffix.is_empty() {
        format!("{:.2}", *value)
    } else {
        format!("{:.2}{suffix}", *value)
    };
    ui.painter().text(
        pos2(rect.right(), rect.top() + 8.0),
        Align2::RIGHT_CENTER,
        val_text,
        FontId::monospace(10.5),
        t.text,
    );

    let track_y = rect.top() + 24.0;
    let pad_x = 5.0;
    let track_left = rect.left() + pad_x;
    let track_right = (rect.right() - pad_x).max(track_left + 10.0);
    let hit_rect = Rect::from_min_max(
        pos2(rect.left(), track_y - 8.0),
        pos2(rect.right(), track_y + 9.0),
    );
    let mut resp = ui.interact(hit_rect, id.with("track"), Sense::click_and_drag());
    if resp.double_clicked() {
        *value = default_val;
        changed = true;
    } else if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let frac = ((pos.x - track_left) / (track_right - track_left)).clamp(0.0, 1.0);
            let lo = *range.start();
            let hi = *range.end();
            let next = lo + frac * (hi - lo);
            if (next - *value).abs() > 1e-5 {
                *value = next;
                changed = true;
            }
        }
    }
    if !tooltip.is_empty() {
        resp = resp.on_hover_text(tooltip);
    }

    let lo = *range.start();
    let hi = *range.end();
    let denom = (hi - lo).max(1e-6);
    let frac = ((*value - lo) / denom).clamp(0.0, 1.0);
    let knob_x = track_left + frac * (track_right - track_left);

    let track_rect = Rect::from_min_max(
        pos2(track_left, track_y - 1.5),
        pos2(track_right, track_y + 1.5),
    );
    ui.painter()
        .rect_filled(track_rect, CornerRadius::same(2), t.track);

    let origin_frac = if lo < 0.0 && hi > 0.0 {
        (-lo / denom).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let origin_x = track_left + origin_frac * (track_right - track_left);
    let fill_rect = Rect::from_min_max(
        pos2(origin_x.min(knob_x), track_y - 1.5),
        pos2(origin_x.max(knob_x), track_y + 1.5),
    );
    ui.painter()
        .rect_filled(fill_rect, CornerRadius::same(2), t.accent);

    let knob_r = if resp.hovered() || resp.dragged() {
        6.0
    } else {
        5.0
    };
    ui.painter()
        .circle_filled(pos2(knob_x, track_y), knob_r, t.thumb);
    ui.painter().circle_stroke(
        pos2(knob_x, track_y),
        knob_r,
        Stroke::new(1.0, t.canvas),
    );

    changed
}

/// Clean single-line segmented button for mutually exclusive pipeline selection (details live on hover).
pub fn lc_mode_button(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    selected: bool,
    size: egui::Vec2,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if selected {
        t.tool_active
    } else if resp.hovered() {
        t.hover
    } else {
        t.inset
    };
    let border = if selected {
        t.accent
    } else if resp.hovered() {
        t.button_border
    } else {
        t.divider
    };
    ui.painter().rect_filled(rect, CornerRadius::same(5), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(if selected { 1.5 } else { 1.0 }, border),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.5),
        if selected { t.text } else { t.text_label },
    );
    resp
}
