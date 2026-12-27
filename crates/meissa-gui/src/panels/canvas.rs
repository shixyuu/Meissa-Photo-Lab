//! Central darkroom canvas: Empty dropzone, responsive Grid View, Loupe, and Before/After Split Curtain.

use std::collections::HashMap;

use egui::{
    Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, TextureHandle, Ui, pos2,
    vec2,
};

use crate::state::{AppState, ViewMode, ZoomMode};
use crate::theme::Tokens;
use crate::widgets::lc_pill_badge;

pub enum CanvasAction {
    OpenFiles,
    OpenFolder,
    LoadDemo,
    SelectPhoto { id: u64, open_loupe: bool },
}

pub fn show(
    ui: &mut Ui,
    state: &mut AppState,
    thumbs: &HashMap<u64, TextureHandle>,
    before_tex: Option<&TextureHandle>,
    after_tex: Option<&TextureHandle>,
    t: &Tokens,
) -> Option<CanvasAction> {
    let mut action = None;
    let bg = if state.view_mode == ViewMode::Grid && !state.photos.is_empty() {
        t.grid_bg
    } else {
        t.canvas
    };

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(bg))
        .show(ui, |ui| {
            if state.photos.is_empty() {
                action = show_empty_state(ui, t);
            } else if state.view_mode == ViewMode::Grid {
                action = show_grid(ui, state, thumbs, t);
            } else {
                show_loupe_or_split(ui, state, before_tex, after_tex, t);
            }
        });

    action
}

fn show_empty_state(ui: &mut Ui, t: &Tokens) -> Option<CanvasAction> {
    let mut action = None;
    let avail = ui.available_size();
    let card_size = vec2(380.0_f32.min(avail.x - 40.0), 156.0);
    let card_rect = Rect::from_center_size(ui.max_rect().center(), card_size);

    ui.painter()
        .rect_filled(card_rect, CornerRadius::same(10), t.chrome);
    ui.painter().rect_stroke(
        card_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, t.divider),
        egui::StrokeKind::Inside,
    );

    ui.interact(
        card_rect,
        ui.make_persistent_id("meissa_empty_dropzone"),
        Sense::hover(),
    )
    .on_hover_text("Drag and drop RAW files here (DNG, CR2, CR3, NEF, ARW, RAF, ORF, RW2, PEF)");

    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(card_rect.shrink(24.0)));
    child.vertical_centered(|ui| {
        ui.add_space(16.0);
        ui.label(
            RichText::new("Meissa Photo Lab")
                .size(21.0)
                .strong()
                .color(t.text),
        )
        .on_hover_text("RAW preprocessing lab: Super Pixel, RAW Denoise, Lensfun Optics, and Magic Lantern Dual ISO (Dual ISO and Super Pixel are mutually exclusive).");
        ui.add_space(26.0);
        ui.horizontal(|ui| {
            let total_w = 92.0 + 96.0 + 102.0 + 16.0;
            ui.add_space(((ui.available_width() - total_w) * 0.5).max(0.0));
            if ui
                .add_sized(vec2(92.0, 32.0), egui::Button::new("Open RAW"))
                .on_hover_text("Select RAW files (DNG, CR2, CR3, NEF, ARW, RAF, ORF, RW2, PEF)")
                .clicked()
            {
                action = Some(CanvasAction::OpenFiles);
            }
            if ui
                .add_sized(vec2(96.0, 32.0), egui::Button::new("Open Folder"))
                .on_hover_text("Scan a directory for RAW files")
                .clicked()
            {
                action = Some(CanvasAction::OpenFolder);
            }
            let demo_btn = egui::Button::new(
                RichText::new("Demo RAWs")
                    .strong()
                    .color(t.on_accent),
            )
            .fill(t.accent)
            .corner_radius(CornerRadius::same(5));
            if ui
                .add_sized(vec2(102.0, 32.0), demo_btn)
                .on_hover_text("Load 3 built-in synthetic 14-bit RAWs (ColorChart, 3EV Dual ISO, High-ISO Night)")
                .clicked()
            {
                action = Some(CanvasAction::LoadDemo);
            }
        });
    });

    action
}

fn show_grid(
    ui: &mut Ui,
    state: &AppState,
    thumbs: &HashMap<u64, TextureHandle>,
    t: &Tokens,
) -> Option<CanvasAction> {
    let mut action = None;
    let indices = state.filtered_photo_indices();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let pad = 16.0;
            let gap = 14.0;
            let cell_w = 216.0_f32;
            let cell_h = 178.0_f32;
            let avail_w = (ui.available_width() - pad * 2.0).max(cell_w);
            let cols = ((avail_w + gap) / (cell_w + gap)).floor().max(1.0) as usize;

            egui::Frame::NONE
                .inner_margin(egui::Margin::same(pad as i8))
                .show(ui, |ui| {
                    if indices.is_empty() {
                        ui.label(
                            RichText::new("No photos match current filter.")
                                .size(12.0)
                                .color(t.text_dim),
                        );
                        return;
                    }
                    for row_chunk in indices.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for &idx in row_chunk {
                                let photo = &state.photos[idx];
                                let selected = state.selected_id == Some(photo.id);
                                let (rect, resp) =
                                    ui.allocate_exact_size(vec2(cell_w, cell_h), Sense::click());

                                ui.painter().rect_filled(
                                    rect,
                                    CornerRadius::same(6),
                                    if selected { t.cell_selected } else { t.cell },
                                );
                                if selected {
                                    ui.painter().rect_stroke(
                                        rect,
                                        CornerRadius::same(6),
                                        Stroke::new(2.0, t.ring_active),
                                        egui::StrokeKind::Inside,
                                    );
                                } else if resp.hovered() {
                                    ui.painter().rect_stroke(
                                        rect,
                                        CornerRadius::same(6),
                                        Stroke::new(1.0, t.focus),
                                        egui::StrokeKind::Inside,
                                    );
                                }

                                let img_area = Rect::from_min_max(
                                    rect.min + vec2(8.0, 8.0),
                                    pos2(rect.right() - 8.0, rect.bottom() - 40.0),
                                );
                                ui.painter().rect_filled(img_area, CornerRadius::same(3), t.canvas);
                                if let Some(tex) = thumbs.get(&photo.id) {
                                    let fit = fit_rect(img_area, tex.resolution_vec2());
                                    ui.painter().image(
                                        tex.id(),
                                        fit,
                                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                        Color32::WHITE,
                                    );
                                }

                                // Corner badges
                                if photo.is_dual_iso_detected() {
                                    let b = Rect::from_min_size(
                                        pos2(img_area.left() + 5.0, img_area.top() + 5.0),
                                        vec2(52.0, 15.0),
                                    );
                                    ui.painter().rect_filled(
                                        b,
                                        CornerRadius::same(3),
                                        t.caution,
                                    );
                                    ui.painter().text(
                                        b.center(),
                                        Align2::CENTER_CENTER,
                                        "DUAL ISO",
                                        FontId::proportional(8.5),
                                        Color32::BLACK,
                                    );
                                }
                                if photo.is_exported() {
                                    let b = Rect::from_min_size(
                                        pos2(img_area.right() - 34.0, img_area.top() + 5.0),
                                        vec2(29.0, 15.0),
                                    );
                                    ui.painter().rect_filled(b, CornerRadius::same(3), t.ok);
                                    ui.painter().text(
                                        b.center(),
                                        Align2::CENTER_CENTER,
                                        "DNG",
                                        FontId::proportional(8.5),
                                        Color32::BLACK,
                                    );
                                }

                                ui.painter().text(
                                    pos2(rect.left() + 10.0, rect.bottom() - 24.0),
                                    Align2::LEFT_CENTER,
                                    truncate_middle(&photo.filename, 26),
                                    FontId::proportional(11.0),
                                    t.text,
                                );
                                let sub = format!(
                                    "{}×{} · {}",
                                    photo.inspect.width,
                                    photo.inspect.height,
                                    photo.inspect.bayer_pattern
                                );
                                ui.painter().text(
                                    pos2(rect.left() + 10.0, rect.bottom() - 11.0),
                                    Align2::LEFT_CENTER,
                                    sub,
                                    FontId::monospace(9.5),
                                    t.text_dim,
                                );

                                if resp.double_clicked() {
                                    action = Some(CanvasAction::SelectPhoto {
                                        id: photo.id,
                                        open_loupe: true,
                                    });
                                } else if resp.clicked() {
                                    action = Some(CanvasAction::SelectPhoto {
                                        id: photo.id,
                                        open_loupe: false,
                                    });
                                }
                            }
                        });
                        ui.add_space(gap);
                    }
                });
        });

    action
}

fn show_loupe_or_split(
    ui: &mut Ui,
    state: &mut AppState,
    before_tex: Option<&TextureHandle>,
    after_tex: Option<&TextureHandle>,
    t: &Tokens,
) {
    let viewport = ui.max_rect();
    let resp = ui.allocate_rect(viewport, Sense::click_and_drag());

    let (hud_filename, hud_dual_ev, hud_input_dims, hud_last_result) = {
        let Some(photo) = state.selected_photo() else {
            ui.painter().text(
                viewport.center(),
                Align2::CENTER_CENTER,
                "Select a photo from the library or filmstrip",
                FontId::proportional(13.0),
                t.text_dim,
            );
            return;
        };
        (
            photo.filename.clone(),
            photo
                .is_dual_iso_detected()
                .then_some(photo.inspect.dual_iso.estimated_ev),
            (photo.inspect.width, photo.inspect.height),
            photo.last_result.as_ref().map(|r| {
                (
                    format!("{:?}", r.effective_mode),
                    r.output_width,
                    r.output_height,
                    r.elapsed_ms,
                )
            }),
        )
    };

    let active_tex = if state.show_before_only {
        before_tex.or(after_tex)
    } else {
        after_tex.or(before_tex)
    };
    let Some(main_tex) = active_tex else {
        return;
    };

    let tex_size = main_tex.resolution_vec2();
    let pad_rect = viewport.shrink(18.0);
    let draw_rect = compute_zoomed_rect(pad_rect, tex_size, state.zoom, state.pan);

    // Handle drag-to-pan (unless user is dragging split divider)
    let split_active = state.view_mode == ViewMode::Split && !state.show_before_only;
    let split_x = (draw_rect.left() + draw_rect.width() * state.split_fraction)
        .clamp(draw_rect.left() + 8.0, draw_rect.right() - 8.0);
    let mut dragging_split = false;

    if split_active {
        let handle_rect = Rect::from_center_size(
            pos2(split_x, draw_rect.center().y),
            vec2(22.0, draw_rect.height()),
        );
        let handle_resp = ui.interact(
            handle_rect,
            ui.make_persistent_id("meissa_split_handle"),
            Sense::drag(),
        );
        if handle_resp.hovered() || handle_resp.dragged() {
            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
        }
        if handle_resp.dragged() {
            if let Some(pos) = handle_resp.interact_pointer_pos() {
                dragging_split = true;
                state.split_fraction =
                    ((pos.x - draw_rect.left()) / draw_rect.width().max(1.0)).clamp(0.05, 0.95);
            }
        }
    }

    if !dragging_split && resp.dragged() && !matches!(state.zoom, ZoomMode::Fit) {
        state.pan += resp.drag_delta();
    }
    if resp.double_clicked() {
        state.zoom = match state.zoom {
            ZoomMode::Fit => ZoomMode::Percent(100.0),
            _ => ZoomMode::Fit,
        };
        state.pan = egui::Vec2::ZERO;
    }

    // Mouse-wheel zoom around cursor when hovering canvas
    if resp.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.5 {
            let cur_pct = match state.zoom {
                ZoomMode::Fit | ZoomMode::Fill => (draw_rect.width() / tex_size.x.max(1.0)) * 100.0,
                ZoomMode::Percent(p) => p,
            };
            let factor = if scroll > 0.0 { 1.12 } else { 1.0 / 1.12 };
            let next_pct = (cur_pct * factor).clamp(15.0, 800.0);
            state.zoom = ZoomMode::Percent(next_pct);
        }
    }

    let uv_full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let clip_painter = ui.painter().with_clip_rect(viewport);

    if split_active {
        if let (Some(b_tex), Some(a_tex)) = (before_tex, after_tex) {
            let frac = state.split_fraction.clamp(0.05, 0.95);
            let cur_x = draw_rect.left() + draw_rect.width() * frac;

            let left_rect = Rect::from_min_max(draw_rect.min, pos2(cur_x, draw_rect.bottom()));
            let right_rect = Rect::from_min_max(pos2(cur_x, draw_rect.top()), draw_rect.max);

            clip_painter.image(
                b_tex.id(),
                left_rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(frac, 1.0)),
                Color32::WHITE,
            );
            clip_painter.image(
                a_tex.id(),
                right_rect,
                Rect::from_min_max(pos2(frac, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );

            // Curtain line & handle pill
            clip_painter.line_segment(
                [pos2(cur_x, draw_rect.top()), pos2(cur_x, draw_rect.bottom())],
                Stroke::new(1.5, Color32::WHITE),
            );
            let knob_c = pos2(cur_x, draw_rect.center().y);
            clip_painter.circle_filled(knob_c, 13.0, t.photo_plate);
            clip_painter.circle_stroke(knob_c, 13.0, Stroke::new(1.5, Color32::WHITE));
            clip_painter.text(
                knob_c,
                Align2::CENTER_CENTER,
                "◄►",
                FontId::proportional(9.5),
                t.photo_text,
            );

            // BEFORE / AFTER translucent corner plates
            draw_photo_tag(
                &clip_painter,
                pos2(draw_rect.left() + 10.0, draw_rect.bottom() - 26.0),
                "BEFORE",
                t,
            );
            draw_photo_tag(
                &clip_painter,
                pos2(draw_rect.right() - 62.0, draw_rect.bottom() - 26.0),
                "AFTER",
                t,
            );
        } else {
            clip_painter.image(main_tex.id(), draw_rect, uv_full, Color32::WHITE);
        }
    } else {
        clip_painter.image(main_tex.id(), draw_rect, uv_full, Color32::WHITE);
        if state.show_before_only {
            draw_photo_tag(
                &clip_painter,
                pos2(draw_rect.left() + 10.0, draw_rect.bottom() - 26.0),
                "BEFORE",
                t,
            );
        }
    }

    // Subtle top-left diagnostic HUD pill
    let hud_pos = pos2(viewport.left() + 14.0, viewport.top() + 12.0);
    let mut hud_child =
        ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(hud_pos, vec2(520.0, 28.0))));
    egui::Frame::NONE
        .fill(t.photo_plate)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(&mut hud_child, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(
                    RichText::new(&hud_filename)
                        .size(11.0)
                        .strong()
                        .color(t.photo_text),
                );
                if let Some(ev) = hud_dual_ev {
                    lc_pill_badge(
                        ui,
                        t.caution,
                        Color32::BLACK,
                        &format!("DUAL ISO +{ev:.1} EV"),
                    );
                }
                if let Some((mode_str, ow, oh, ms)) = hud_last_result {
                    lc_pill_badge(ui, t.accent, Color32::WHITE, &mode_str);
                    ui.label(
                        RichText::new(format!("{ow}×{oh} · {ms} ms"))
                            .size(10.0)
                            .color(Color32::from_gray(200)),
                    );
                } else {
                    ui.label(
                        RichText::new(format!("{}×{}", hud_input_dims.0, hud_input_dims.1))
                            .size(10.0)
                            .color(Color32::from_gray(200)),
                    );
                }
            });
        });
}

fn draw_photo_tag(painter: &egui::Painter, min: egui::Pos2, text: &str, t: &Tokens) {
    let font = FontId::proportional(9.5);
    let galley = painter.layout_no_wrap(text.to_string(), font, t.photo_text);
    let rect = Rect::from_min_size(min, galley.size() + vec2(12.0, 6.0));
    painter.rect_filled(rect, CornerRadius::same(4), t.photo_plate);
    painter.galley(rect.center() - galley.size() * 0.5, galley, t.photo_text);
}

fn fit_rect(bounds: Rect, img_size: egui::Vec2) -> Rect {
    if img_size.x <= 0.0 || img_size.y <= 0.0 {
        return bounds;
    }
    let scale = (bounds.width() / img_size.x).min(bounds.height() / img_size.y);
    let size = img_size * scale;
    Rect::from_center_size(bounds.center(), size)
}

fn compute_zoomed_rect(bounds: Rect, tex_size: egui::Vec2, zoom: ZoomMode, pan: egui::Vec2) -> Rect {
    if tex_size.x <= 0.0 || tex_size.y <= 0.0 {
        return bounds;
    }
    let scale = match zoom {
        ZoomMode::Fit => (bounds.width() / tex_size.x).min(bounds.height() / tex_size.y),
        ZoomMode::Fill => (bounds.width() / tex_size.x).max(bounds.height() / tex_size.y),
        ZoomMode::Percent(pct) => (pct / 100.0).max(0.05),
    };
    let size = tex_size * scale;
    let center = bounds.center() + if matches!(zoom, ZoomMode::Fit) { egui::Vec2::ZERO } else { pan };
    Rect::from_center_size(center, size)
}

fn truncate_middle(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars || max_chars < 6 {
        return s.to_string();
    }
    let keep = (max_chars - 1) / 2;
    let head: String = chars[..keep].iter().collect();
    let tail: String = chars[chars.len() - (max_chars - 1 - keep)..].iter().collect();
    format!("{head}…{tail}")
}
