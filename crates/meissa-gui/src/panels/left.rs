//! LightCraft-inspired left sidebar: Library filters, imported folders, and output directory.

use std::path::PathBuf;

use egui::{Align2, CornerRadius, FontId, RichText, Sense, Stroke, Ui, pos2, vec2};

use crate::state::{AppState, LibraryFilter};
use crate::theme::Tokens;

pub enum LeftAction {
    PickOutputDir,
    ClearOutputDir,
}

pub fn show(ui: &mut Ui, state: &mut AppState, t: &Tokens) -> Option<LeftAction> {
    if !state.show_left_panel {
        return None;
    }

    let mut action = None;
    let (total, dual, single, exported) = state.counts();

    egui::Panel::left("meissa_left_panel")
        .resizable(true)
        .default_size(t.left_w)
        .min_size(185.0)
        .max_size(320.0)
        .show_separator_line(false)
        .frame(
            egui::Frame::NONE
                .fill(t.chrome)
                .stroke(Stroke::new(1.0, t.divider)),
        )
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(10.0);
                    section_title(ui, t, "LIBRARY");

                    let rows = [
                        (LibraryFilter::All, "All Photos", total),
                        (LibraryFilter::DualIso, "Dual ISO HDR", dual),
                        (LibraryFilter::SingleIso, "Single ISO", single),
                        (LibraryFilter::Exported, "Exported DNG", exported),
                    ];
                    for (filter, label, count) in rows {
                        let selected = state.library_filter == filter && state.selected_folder.is_none();
                        let tip = match filter {
                            LibraryFilter::All => "Show all imported RAW photos",
                            LibraryFilter::DualIso => "Filter photos detected as Magic Lantern Dual ISO",
                            LibraryFilter::SingleIso => "Filter standard single-ISO RAW photos",
                            LibraryFilter::Exported => "Filter photos already exported as Linear DNG",
                        };
                        if sidebar_row(ui, t, label, count, selected)
                            .on_hover_text(tip)
                            .clicked()
                        {
                            state.library_filter = filter;
                            state.selected_folder = None;
                        }
                    }

                    ui.add_space(14.0);
                    section_title(ui, t, "FOLDERS");
                    if state.folders.is_empty() {
                        ui.horizontal(|ui| {
                            ui.add_space(12.0);
                            ui.label(
                                RichText::new("None")
                                    .size(11.0)
                                    .color(t.text_dim),
                            );
                        });
                    } else {
                        let mut dirs: Vec<PathBuf> = state.folders.iter().cloned().collect();
                        dirs.sort();
                        for dir in dirs {
                            let name = dir
                                .file_name()
                                .and_then(|s| s.to_str())
                                .unwrap_or("folder")
                                .to_string();
                            let count = state
                                .photos
                                .iter()
                                .filter(|p| p.path.parent() == Some(dir.as_path()))
                                .count();
                            let selected = state.selected_folder.as_ref() == Some(&dir);
                            if sidebar_row(ui, t, &name, count, selected)
                                .on_hover_text(dir.display().to_string())
                                .clicked()
                            {
                                state.selected_folder = if selected { None } else { Some(dir) };
                            }
                        }
                    }

                    ui.add_space(16.0);
                    let (div, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().rect_filled(div, 0.0, t.divider);
                    ui.add_space(10.0);

                    section_title(ui, t, "OUTPUT FOLDER");
                    egui::Frame::NONE
                        .inner_margin(egui::Margin::symmetric(12, 2))
                        .show(ui, |ui| {
                            let label = match &state.output_dir {
                                Some(d) => d.display().to_string(),
                                None => "<source>/meissa_out".to_string(),
                            };
                            ui.add(
                                egui::Label::new(
                                    RichText::new(label)
                                        .size(10.5)
                                        .color(t.text_dim),
                                )
                                .truncate(),
                            )
                            .on_hover_text("Destination directory for exported Linear DNG files");
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .button("Browse…")
                                    .on_hover_text("Choose output folder for exported Linear DNGs")
                                    .clicked()
                                {
                                    action = Some(LeftAction::PickOutputDir);
                                }
                                if state.output_dir.is_some()
                                    && ui
                                        .button("Reset")
                                        .on_hover_text("Default to <source>/meissa_out")
                                        .clicked()
                                {
                                    action = Some(LeftAction::ClearOutputDir);
                                }
                            });
                        });
                });
        });

    action
}

fn section_title(ui: &mut Ui, t: &Tokens, title: &str) {
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        ui.label(
            RichText::new(title)
                .size(10.0)
                .strong()
                .color(t.text_dim),
        );
    });
    ui.add_space(3.0);
}

fn sidebar_row(ui: &mut Ui, t: &Tokens, label: &str, count: usize, selected: bool) -> egui::Response {
    let width = (ui.available_width() - 12.0).max(40.0);
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 25.0), Sense::click());
        let bg = if selected {
            t.tool_active
        } else if resp.hovered() {
            t.hover.gamma_multiply(0.7)
        } else {
            egui::Color32::TRANSPARENT
        };
        if bg != egui::Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, CornerRadius::same(5), bg);
        }
        ui.painter().text(
            pos2(rect.left() + 8.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(11.5),
            if selected { t.text } else { t.text_label },
        );
        ui.painter().text(
            pos2(rect.right() - 8.0, rect.center().y),
            Align2::RIGHT_CENTER,
            count.to_string(),
            FontId::monospace(10.5),
            if selected { t.focus } else { t.text_dim },
        );
        resp
    })
    .inner
}
