//! LightCraft-inspired top toolbar (42pt `#1D1D1D`).

use egui::{CornerRadius, RichText, Stroke, Ui, vec2};

use crate::state::AppState;
use crate::theme::Tokens;
use crate::widgets::{lc_accent_button, lc_sidebar_icon_button};

pub enum TopBarAction {
    OpenFiles,
    OpenFolder,
    LoadDemo,
    ExportCurrent,
}

pub fn show(ui: &mut Ui, state: &mut AppState, t: &Tokens) -> Option<TopBarAction> {
    let mut action = None;

    egui::Panel::top("meissa_top_bar")
        .exact_size(t.top_bar_h)
        .show_separator_line(false)
        .frame(
            egui::Frame::NONE
                .fill(t.chrome)
                .stroke(Stroke::new(1.0, t.divider))
                .inner_margin(egui::Margin::symmetric(10, 0)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                if lc_sidebar_icon_button(
                    ui,
                    t,
                    true,
                    "Show/Hide Library Sidebar (F7)",
                    state.show_left_panel,
                    vec2(28.0, 26.0),
                )
                .clicked()
                {
                    state.show_left_panel = !state.show_left_panel;
                }

                ui.label(
                    RichText::new("Meissa")
                        .size(13.5)
                        .strong()
                        .color(t.text),
                );
                ui.label(
                    RichText::new("LAB")
                        .size(9.5)
                        .strong()
                        .color(t.focus),
                );

                ui.add_space(6.0);
                if ui.button("Open RAW").clicked() {
                    action = Some(TopBarAction::OpenFiles);
                }
                if ui.button("Folder").clicked() {
                    action = Some(TopBarAction::OpenFolder);
                }
                if ui
                    .button("Demo RAWs")
                    .on_hover_text("Load 3 built-in synthetic 14-bit RAWs (ColorChart, ML Dual ISO 3EV, High-ISO Night)")
                    .clicked()
                {
                    action = Some(TopBarAction::LoadDemo);
                }

                // Centered LightCraft-style search input
                let avail = ui.available_width();
                let right_reserve = 250.0;
                let search_w = (avail - right_reserve).clamp(110.0, 340.0);
                if avail > right_reserve + 100.0 {
                    let spacer = ((avail - right_reserve - search_w) * 0.5).max(8.0);
                    ui.add_space(spacer);
                    egui::Frame::NONE
                        .fill(t.field)
                        .stroke(Stroke::new(1.0, t.field_border))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(8, 3))
                        .show(ui, |ui| {
                            ui.add_sized(
                                vec2(search_w, 18.0),
                                egui::TextEdit::singleline(&mut state.search_query)
                                    .frame(egui::Frame::NONE)
                                    .hint_text("Search file, camera, lens..."),
                            );
                        });
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let can_export = state.selected_photo().is_some() && !state.export_busy;
                    if lc_accent_button(ui, t, "Export DNG", can_export)
                        .on_hover_text("Export selected photo to Adobe Linear DNG (Ctrl+E)")
                        .clicked()
                    {
                        action = Some(TopBarAction::ExportCurrent);
                    }

                    if ui
                        .button(state.theme.label())
                        .on_hover_text("Cycle theme: Charcoal / Midnight / Silver")
                        .clicked()
                    {
                        state.theme = state.theme.next();
                    }

                    if state.import_busy || state.preview_busy || state.export_busy {
                        ui.spinner();
                    }
                });
            });
        });

    action
}
