//! LightCraft-style pinned RGB/Luma histogram and non-overlapping EXIF strip.

use egui::{Align2, Color32, CornerRadius, FontId, Sense, Stroke, Ui, pos2, vec2};
use meissa_core::{ExifMetadata, RgbHistogram};

use crate::theme::Tokens;

pub fn show(ui: &mut Ui, hist: Option<&RgbHistogram>, exif: Option<&ExifMetadata>, t: &Tokens) {
    egui::Frame::NONE
        .fill(t.chrome)
        .inner_margin(egui::Margin {
            left: 12,
            right: 12,
            top: 10,
            bottom: 8,
        })
        .show(ui, |ui| {
            let width = ui.available_width().max(120.0);
            let height = 92.0;
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());

            let painter = ui.painter();
            painter.rect_filled(rect, CornerRadius::same(4), t.scope_plot);
            painter.rect_stroke(
                rect,
                CornerRadius::same(4),
                Stroke::new(1.0, t.divider),
                egui::StrokeKind::Inside,
            );

            // Vertical tonal zone lines (Blacks, Shadows, Exposure, Highlights, Whites)
            for frac in [0.15_f32, 0.35, 0.65, 0.85] {
                let x = rect.left() + rect.width() * frac;
                painter.line_segment(
                    [pos2(x, rect.top() + 2.0), pos2(x, rect.bottom() - 2.0)],
                    Stroke::new(1.0, t.scope_grid.gamma_multiply(0.22)),
                );
            }

            if let Some(h) = hist {
                let max_c = (h.max_count as f32).max(1.0);
                let draw_channel = |bins: &[u32; 256], col: Color32, fill_alpha: u8| {
                    let mut pts = Vec::with_capacity(256);
                    for (i, &c) in bins.iter().enumerate() {
                        let fx = i as f32 / 255.0;
                        let fy = (c as f32 / max_c).clamp(0.0, 1.0);
                        pts.push(pos2(
                            rect.left() + fx * rect.width(),
                            rect.bottom() - 2.0 - fy * (rect.height() - 10.0),
                        ));
                    }
                    // Subtle filled silhouette
                    let mut mesh = egui::Mesh::default();
                    let fill_col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), fill_alpha);
                    for i in 0..255 {
                        let p0 = pts[i];
                        let p1 = pts[i + 1];
                        let b0 = pos2(p0.x, rect.bottom() - 2.0);
                        let b1 = pos2(p1.x, rect.bottom() - 2.0);
                        let idx = mesh.vertices.len() as u32;
                        mesh.colored_vertex(p0, fill_col);
                        mesh.colored_vertex(p1, fill_col);
                        mesh.colored_vertex(b0, fill_col);
                        mesh.colored_vertex(b1, fill_col);
                        mesh.add_triangle(idx, idx + 1, idx + 2);
                        mesh.add_triangle(idx + 1, idx + 3, idx + 2);
                    }
                    painter.add(egui::Shape::mesh(mesh));
                    painter.add(egui::Shape::line(pts, Stroke::new(1.0, col.gamma_multiply(0.85))));
                };

                draw_channel(&h.r, t.scope_red, 48);
                draw_channel(&h.g, t.scope_green, 48);
                draw_channel(&h.b, t.scope_blue, 52);
                draw_channel(&h.luma, Color32::from_rgb(225, 225, 225), 32);

                // Clipping indicator dots (top corners)
                let shadow_clip = h.r[0] + h.g[0] + h.b[0] > 40;
                let hi_clip = h.r[255] + h.g[255] + h.b[255] > 40;
                painter.rect_filled(
                    egui::Rect::from_min_size(pos2(rect.left() + 5.0, rect.top() + 5.0), vec2(7.0, 7.0)),
                    CornerRadius::same(2),
                    if shadow_clip { t.scope_blue } else { t.scope_grid.gamma_multiply(0.25) },
                );
                painter.rect_filled(
                    egui::Rect::from_min_size(pos2(rect.right() - 12.0, rect.top() + 5.0), vec2(7.0, 7.0)),
                    CornerRadius::same(2),
                    if hi_clip { t.scope_red } else { t.scope_grid.gamma_multiply(0.25) },
                );
            } else {
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    "No histogram",
                    FontId::proportional(10.5),
                    t.scope_grid,
                );
            }

            // Evenly spaced non-overlapping EXIF strip (matching LightCraft #913 fix)
            ui.add_space(6.0);
            let (exif_rect, _) = ui.allocate_exact_size(vec2(width, 16.0), Sense::hover());
            let items = format_exif_items(exif);
            if !items.is_empty() {
                let slot_w = exif_rect.width() / items.len() as f32;
                for (i, text) in items.iter().enumerate() {
                    let cx = exif_rect.left() + slot_w * (i as f32 + 0.5);
                    ui.painter().text(
                        pos2(cx, exif_rect.center().y),
                        Align2::CENTER_CENTER,
                        text,
                        FontId::monospace(10.0),
                        t.text_dim,
                    );
                }
            }
        });
}

fn format_exif_items(exif: Option<&ExifMetadata>) -> Vec<String> {
    let Some(e) = exif else {
        return vec!["—".to_string()];
    };
    let mut out = Vec::with_capacity(4);
    if let Some(iso) = e.iso {
        out.push(format!("ISO {iso}"));
    }
    if let Some((n, d)) = e.focal_length {
        if d > 0 {
            out.push(format!("{:.0}mm", n as f32 / d as f32));
        }
    }
    if let Some((n, d)) = e.f_number {
        if d > 0 {
            out.push(format!("f/{:.1}", n as f32 / d as f32));
        }
    }
    if let Some((n, d)) = e.exposure_time {
        if n > 0 && d > 0 {
            if n < d {
                out.push(format!("1/{:.0}s", d as f32 / n as f32));
            } else {
                out.push(format!("{:.1}s", n as f32 / d as f32));
            }
        }
    }
    if out.is_empty() {
        out.push("No EXIF".to_string());
    }
    out
}
