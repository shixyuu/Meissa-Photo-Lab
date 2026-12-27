//! LightCraft-style bottom bar with view mode switches, zoom presets, preview EV, and panel toggles.

use egui::{RichText, Stroke, Ui, vec2};

use crate::state::{AppState, ViewMode, ZoomMode};
use crate::theme::Tokens;
use crate::widgets::{lc_icon_button, lc_sidebar_icon_button};

pub fn show(ui: &mut Ui, state: &mut AppState, t: &Tokens) -> bool {
    let mut ev_changed = false;

    egui::Panel::bottom("meissa_bottom_bar")
        .exact_size(t.bottom_bar_h)
        .show_separator_line(false)
        .frame(
            egui::Frame::NONE
                .fill(t.chrome)
                .stroke(Stroke::new(1.0, t.divider))
                .inner_margin(egui::Margin::symmetric(10, 0)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;

                if lc_icon_button(
                    ui,
                    t,
                    "Grid",
                    "Grid View (G)",
                    state.view_mode == ViewMode::Grid,
                    vec2(44.0, 26.0),
                )
                .clicked()
                {
                    state.view_mode = ViewMode::Grid;
                }
                if lc_icon_button(
                    ui,
                    t,
                    "Loupe",
                    "Loupe View (D)",
                    state.view_mode == ViewMode::Loupe && !state.show_before_only,
                    vec2(50.0, 26.0),
                )
                .clicked()
                {
                    state.view_mode = ViewMode::Loupe;
                    state.show_before_only = false;
                }
                if lc_icon_button(
                    ui,
                    t,
                    "Split",
                    "Before / After Split Curtain (Y)",
                    state.view_mode == ViewMode::Split,
                    vec2(44.0, 26.0),
                )
                .clicked()
                {
                    state.view_mode = ViewMode::Split;
                    state.show_before_only = false;
                }
                if lc_icon_button(
                    ui,
                    t,
                    "Before",
                    "Toggle Original Raw Preview (\\)",
                    state.show_before_only,
                    vec2(52.0, 26.0),
                )
                .clicked()
                {
                    state.show_before_only = !state.show_before_only;
                }

                ui.add_space(6.0);
                if lc_icon_button(
                    ui,
                    t,
                    "Strip",
                    "Show/Hide Filmstrip (F6)",
                    state.show_filmstrip,
                    vec2(44.0, 26.0),
                )
                .clicked()
                {
                    state.show_filmstrip = !state.show_filmstrip;
                }

                // Inline status toast
                if let Some((ref msg, is_err)) = state.status_toast {
                    ui.add_space(10.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(msg)
                                .size(11.0)
                                .color(if is_err { t.error } else { t.caution }),
                        )
                        .truncate(),
                    );
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;

                    if lc_sidebar_icon_button(
                        ui,
                        t,
                        false,
                        "Show/Hide Right Inspector (F8)",
                        state.show_right_panel,
                        vec2(28.0, 26.0),
                    )
                    .clicked()
                    {
                        state.show_right_panel = !state.show_right_panel;
                    }

                    egui::ComboBox::from_id_salt("meissa_zoom_combo")
                        .width(68.0)
                        .selected_text(state.zoom.label())
                        .show_ui(ui, |ui| {
                            for (lbl, z) in [
                                ("Fit", ZoomMode::Fit),
                                ("Fill", ZoomMode::Fill),
                                ("50%", ZoomMode::Percent(50.0)),
                                ("100%", ZoomMode::Percent(100.0)),
                                ("200%", ZoomMode::Percent(200.0)),
                                ("400%", ZoomMode::Percent(400.0)),
                            ] {
                                if ui.selectable_value(&mut state.zoom, z, lbl).clicked() {
                                    state.pan = egui::Vec2::ZERO;
                                }
                            }
                        });

                    ui.label(
                        RichText::new("Zoom")
                            .size(10.5)
                            .color(t.text_dim),
                    );

                    ui.add_space(8.0);
                    if ui
                        .add(
                            egui::Slider::new(&mut state.preview_ev, -2.0..=2.0)
                                .fixed_decimals(1)
                                .suffix(" EV"),
                        )
                        .on_hover_text("Display-only preview exposure offset (does not modify linear DNG)")
                        .changed()
                    {
                        ev_changed = true;
                    }
                    ui.label(
                        RichText::new("Preview")
                            .size(10.5)
                            .color(t.text_dim),
                    );
                });
            });
        });

    ev_changed
}
