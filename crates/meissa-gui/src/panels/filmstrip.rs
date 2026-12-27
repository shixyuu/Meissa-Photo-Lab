//! LightCraft-style collapsible horizontal thumbnail filmstrip.

use std::collections::HashMap;

use egui::{CornerRadius, Rect, Sense, Stroke, TextureHandle, Ui, pos2, vec2};

use crate::state::AppState;
use crate::theme::Tokens;

pub fn show(
    ui: &mut Ui,
    state: &mut AppState,
    thumbs: &HashMap<u64, TextureHandle>,
    t: &Tokens,
) -> Option<u64> {
    if !state.show_filmstrip || state.photos.is_empty() {
        return None;
    }

    let mut select_id = None;
    let indices = state.filtered_photo_indices();

    egui::Panel::bottom("meissa_filmstrip")
        .exact_size(t.filmstrip_h)
        .show_separator_line(false)
        .frame(
            egui::Frame::NONE
                .fill(t.canvas)
                .stroke(Stroke::new(1.0, t.divider))
                .inner_margin(egui::Margin::symmetric(10, 8)),
        )
        .show(ui, |ui| {
            egui::ScrollArea::horizontal()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for idx in indices {
                            let photo = &state.photos[idx];
                            let is_active = state.selected_id == Some(photo.id);
                            let box_size = vec2(98.0, 68.0);
                            let (rect, resp) = ui.allocate_exact_size(box_size, Sense::click());

                            ui.painter().rect_filled(rect, CornerRadius::same(3), t.cell);
                            if let Some(tex) = thumbs.get(&photo.id) {
                                let img_rect = fit_rect(rect.shrink(3.0), tex.resolution_vec2());
                                ui.painter().image(
                                    tex.id(),
                                    img_rect,
                                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                    egui::Color32::WHITE,
                                );
                            }

                            if is_active {
                                ui.painter().rect_stroke(
                                    rect,
                                    CornerRadius::same(3),
                                    Stroke::new(2.0, t.ring_active),
                                    egui::StrokeKind::Outside,
                                );
                            } else if resp.hovered() {
                                ui.painter().rect_stroke(
                                    rect,
                                    CornerRadius::same(3),
                                    Stroke::new(1.0, t.focus),
                                    egui::StrokeKind::Outside,
                                );
                            }

                            // Status dots: amber = Dual ISO detected, green = exported
                            if photo.is_dual_iso_detected() {
                                ui.painter().circle_filled(
                                    pos2(rect.left() + 9.0, rect.top() + 9.0),
                                    4.0,
                                    t.caution,
                                );
                            }
                            if photo.is_exported() {
                                ui.painter().circle_filled(
                                    pos2(rect.right() - 9.0, rect.top() + 9.0),
                                    4.0,
                                    t.ok,
                                );
                            }

                            if resp.on_hover_text(&photo.filename).clicked() {
                                select_id = Some(photo.id);
                            }
                        }
                    });
                });
        });

    select_id
}

fn fit_rect(bounds: Rect, img_size: egui::Vec2) -> Rect {
    if img_size.x <= 0.0 || img_size.y <= 0.0 {
        return bounds;
    }
    let scale = (bounds.width() / img_size.x).min(bounds.height() / img_size.y);
    let size = img_size * scale;
    Rect::from_center_size(bounds.center(), size)
}
