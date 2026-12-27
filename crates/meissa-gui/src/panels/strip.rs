//! LightCraft-style 44pt right-edge tool rail switching Preprocess, Info, and Queue panels.

use egui::{Stroke, Ui, vec2};

use crate::state::{AppState, RightTab};
use crate::theme::Tokens;
use crate::widgets::lc_icon_button;

pub fn show(ui: &mut Ui, state: &mut AppState, t: &Tokens) {
    egui::Panel::right("meissa_tool_strip")
        .exact_size(t.strip_w)
        .show_separator_line(false)
        .frame(
            egui::Frame::NONE
                .fill(t.chrome)
                .stroke(Stroke::new(1.0, t.divider))
                .inner_margin(egui::Margin::symmetric(4, 10)),
        )
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 8.0;

                let items = [
                    (RightTab::Preprocess, "FX", "Preprocess Controls"),
                    (RightTab::Info, "i", "RAW Metadata & Diagnostics"),
                    (RightTab::Queue, "Q", "Export Queue & History"),
                ];
                for (tab, label, tip) in items {
                    let active = state.show_right_panel && state.right_tab == tab;
                    if lc_icon_button(ui, t, label, tip, active, vec2(32.0, 32.0)).clicked() {
                        if active {
                            state.show_right_panel = false;
                        } else {
                            state.right_tab = tab;
                            state.show_right_panel = true;
                        }
                    }
                }
            });
        });
}
