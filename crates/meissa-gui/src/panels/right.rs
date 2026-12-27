//! LightCraft-inspired right inspector panel: pinned Histogram + Preprocess, Info, and Queue tabs.
//! All explanatory copy lives strictly in hover tooltips, keeping the workspace clean and scannable.

use egui::{CornerRadius, RichText, Stroke, Ui, vec2};
use meissa_core::{
    BitDepth, ChromaSmoothMode, DemosaicAlgorithm, DngCompression, InterpolationMethod,
    ResampleKernel, SuperPixelAlignment,
};
#[cfg(feature = "onnx")]
use meissa_core::{OnnxModelLayout, OnnxTransfer};

use crate::panels::histogram;
use crate::state::{AppState, ExportStatus, RightTab, UiPipelineMode};
use crate::theme::Tokens;
use crate::widgets::{lc_mode_button, lc_pill_badge, lc_section, lc_slider};

pub enum RightAction {
    PipelineChanged,
    ExportCurrent,
    ExportBatch,
    PickLensfunDb,
    #[cfg(feature = "onnx")]
    PickOnnxModel,
}

pub fn show(ui: &mut Ui, state: &mut AppState, t: &Tokens) -> Vec<RightAction> {
    if !state.show_right_panel {
        return Vec::new();
    }

    let mut actions = Vec::new();

    egui::Panel::right("meissa_right_panel")
        .resizable(true)
        .default_size(t.right_w)
        .min_size(265.0)
        .max_size(400.0)
        .show_separator_line(false)
        .frame(
            egui::Frame::NONE
                .fill(t.chrome)
                .stroke(Stroke::new(1.0, t.divider)),
        )
        .show(ui, |ui| match state.right_tab {
            RightTab::Preprocess => show_preprocess_tab(ui, state, t, &mut actions),
            RightTab::Info => show_info_tab(ui, state, t),
            RightTab::Queue => show_queue_tab(ui, state, t),
        });

    actions
}

fn show_preprocess_tab(
    ui: &mut Ui,
    state: &mut AppState,
    t: &Tokens,
    actions: &mut Vec<RightAction>,
) {
    // 1. Pinned RGB Histogram + EXIF strip
    let (hist, exif, dual_detected, dual_ev) = match state.selected_photo() {
        Some(p) => (
            Some(p.histogram.clone()),
            Some(p.inspect.metadata.exif.clone()),
            p.is_dual_iso_detected(),
            p.inspect.dual_iso.estimated_ev,
        ),
        None => (None, None, false, 0.0),
    };
    histogram::show(ui, hist.as_ref(), exif.as_ref(), t);

    // 2. Pinned bottom Export CTA strip
    let photo_count = state.photos.len();
    let has_sel = state.selected_photo().is_some();
    let export_busy = state.export_busy;
    egui::Panel::bottom("meissa_right_export_footer")
        .exact_size(48.0)
        .show_separator_line(false)
        .frame(
            egui::Frame::NONE
                .fill(t.chrome)
                .stroke(Stroke::new(1.0, t.divider))
                .inner_margin(egui::Margin::symmetric(12, 8)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let w = ((ui.available_width() - 6.0) * 0.5).max(80.0);
                if ui
                    .add_sized(
                        vec2(w, 28.0),
                        egui::Button::new(format!("Batch ({photo_count})")),
                    )
                    .on_hover_text("Export all imported RAWs to Linear DNG using current settings")
                    .clicked()
                    && photo_count > 0
                    && !export_busy
                {
                    actions.push(RightAction::ExportBatch);
                }
                let exp_btn = egui::Button::new(
                    RichText::new("Export DNG")
                        .size(12.0)
                        .strong()
                        .color(if has_sel && !export_busy {
                            t.on_accent
                        } else {
                            t.text_disabled
                        }),
                )
                .fill(if has_sel && !export_busy {
                    t.accent
                } else {
                    t.button
                })
                .stroke(Stroke::new(
                    1.0,
                    if has_sel && !export_busy {
                        t.focus.gamma_multiply(0.45)
                    } else {
                        t.divider
                    },
                ))
                .corner_radius(CornerRadius::same(5))
                .min_size(vec2(w, 28.0));
                if ui
                    .add_enabled(has_sel && !export_busy, exp_btn)
                    .on_hover_text("Export selected photo to Adobe Linear DNG (Ctrl+E)")
                    .clicked()
                {
                    actions.push(RightAction::ExportCurrent);
                }
            });
        });

    // 3. Scrollable darkroom sections
    egui::ScrollArea::vertical()
        .id_salt("meissa_preprocess_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut changed = false;

            // --- Pipeline Mode (strictly mutually exclusive; details on hover) ---
            lc_section(
                ui,
                t,
                "pipeline_mode",
                "Pipeline Mode",
                Some("Dual ISO and Super Pixel are strictly mutually exclusive and cannot be enabled together."),
                true,
                None,
                |ui| {
                    let gap = 6.0;
                    let btn_w = ((ui.available_width() - gap) * 0.5).max(80.0);
                    let btn_size = vec2(btn_w, 30.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        if lc_mode_button(
                            ui,
                            t,
                            "Auto",
                            state.pipeline.mode == UiPipelineMode::Auto,
                            btn_size,
                        )
                        .on_hover_text("Routes Dual ISO frames to full-res Dual ISO and single-ISO frames to Super Pixel. Dual ISO and Super Pixel are never enabled together.")
                        .clicked()
                        {
                            if let Some(msg) = state.pipeline.set_mode(UiPipelineMode::Auto) {
                                state.set_toast(msg, false);
                            }
                            changed = true;
                        }
                        if lc_mode_button(
                            ui,
                            t,
                            "Super Pixel",
                            state.pipeline.mode == UiPipelineMode::SuperPixel,
                            btn_size,
                        )
                        .on_hover_text("2×2 Bayer collapse to H/2 × W/2 linear RGB with no demosaicing interpolation. Mutually exclusive with Dual ISO — enabling this automatically disables Dual ISO.")
                        .clicked()
                        {
                            if let Some(msg) = state.pipeline.set_super_pixel_enabled(true) {
                                state.set_toast(msg, false);
                            }
                            changed = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        if lc_mode_button(
                            ui,
                            t,
                            "RAW Denoise",
                            state.pipeline.mode == UiPipelineMode::RawDenoise,
                            btn_size,
                        )
                        .on_hover_text("RAW-domain Poisson-Gaussian GAT + 4-channel NLM denoising (or custom ONNX neural model), RCD demosaicing, and highlight recovery.")
                        .clicked()
                        {
                            if let Some(msg) = state.pipeline.set_mode(UiPipelineMode::RawDenoise) {
                                state.set_toast(msg, false);
                            }
                            changed = true;
                        }
                        if lc_mode_button(
                            ui,
                            t,
                            "Dual ISO",
                            state.pipeline.mode == UiPipelineMode::DualIso,
                            btn_size,
                        )
                        .on_hover_text("Magic Lantern Dual ISO HDR fusion at full resolution. Mutually exclusive with Super Pixel — enabling this automatically disables Super Pixel.")
                        .clicked()
                        {
                            if let Some(msg) = state.pipeline.set_dual_iso_enabled(true) {
                                state.set_toast(msg, false);
                            }
                            changed = true;
                        }
                    });

                    // Compact action button only — explanation appears strictly on hover
                    if dual_detected && state.pipeline.mode == UiPipelineMode::SuperPixel {
                        let sw_btn = egui::Button::new(
                            RichText::new("Switch to Dual ISO")
                                .size(11.0)
                                .color(t.caution),
                        )
                        .fill(t.caution.gamma_multiply(0.14))
                        .stroke(Stroke::new(1.0, t.caution.gamma_multiply(0.55)))
                        .corner_radius(CornerRadius::same(5));
                        if ui
                            .add_sized(vec2(ui.available_width(), 24.0), sw_btn)
                            .on_hover_text(format!(
                                "Magic Lantern Dual ISO (+{dual_ev:.1} EV) was detected, but Super Pixel is active so Dual ISO decoding is disabled. Click to switch."
                            ))
                            .clicked()
                        {
                            if let Some(msg) = state.pipeline.set_dual_iso_enabled(true) {
                                state.set_toast(msg, false);
                            }
                            changed = true;
                        }
                    }
                },
            );

            // --- Super Pixel Section (only shown when Dual ISO is NOT active) ---
            let show_sp = state.pipeline.mode == UiPipelineMode::SuperPixel
                || (state.pipeline.mode == UiPipelineMode::Auto && !dual_detected);
            if show_sp {
                lc_section(
                    ui,
                    t,
                    "super_pixel",
                    "Super Pixel",
                    Some("2×2 Bayer collapse into half-resolution linear RGB with zero cross-block demosaicing."),
                    true,
                    None,
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Alignment").size(11.0).color(t.text_label))
                                .on_hover_text("Sub-pixel centroid alignment mode for R and B channels within each 2×2 Bayer cell.");
                            egui::ComboBox::from_id_salt("sp_align_cb")
                                .width(126.0)
                                .selected_text(match state.pipeline.sp_align {
                                    SuperPixelAlignment::Exact => "Exact",
                                    SuperPixelAlignment::CentroidAligned => "Centroid",
                                })
                                .show_ui(ui, |ui| {
                                    changed |= ui
                                        .selectable_value(
                                            &mut state.pipeline.sp_align,
                                            SuperPixelAlignment::Exact,
                                            "Exact",
                                        )
                                        .on_hover_text("Direct readout [R, (G1+G2)/2, B] with zero interpolation")
                                        .changed();
                                    changed |= ui
                                        .selectable_value(
                                            &mut state.pipeline.sp_align,
                                            SuperPixelAlignment::CentroidAligned,
                                            "Centroid",
                                        )
                                        .on_hover_text("9/16-3/16-3/16-1/16 bilinear shift aligning R and B to the green centroid")
                                        .changed();
                                });
                        });
                        changed |= ui
                            .checkbox(&mut state.pipeline.sp_green_balance, "Green balance")
                            .on_hover_text("Matches G2 (Gb) sensitivity to G1 (Gr) using the robust midtone median ratio")
                            .changed();
                        changed |= ui
                            .checkbox(&mut state.pipeline.sp_hot_pixel_filter, "Hot pixel filter")
                            .on_hover_text("Suppresses isolated single-pixel spikes using 4 same-color neighbors")
                            .changed();
                        changed |= ui
                            .add(
                                egui::Slider::new(
                                    &mut state.pipeline.sp_chroma_lowpass,
                                    0.0..=3.0,
                                )
                                .text("Chroma lowpass"),
                            )
                            .on_hover_text("Gaussian sigma for opponent-chroma lowpass; suppresses false color from half-rate R/B sampling (0 = off)")
                            .changed();
                    },
                );
            }

            // --- Dual ISO Section (only shown when Super Pixel is NOT active) ---
            let show_dual = state.pipeline.mode == UiPipelineMode::DualIso
                || (state.pipeline.mode == UiPipelineMode::Auto && dual_detected);
            if show_dual {
                lc_section(
                    ui,
                    t,
                    "dual_iso",
                    "Dual ISO",
                    Some("Magic Lantern alternating dual-ISO row fusion into full-resolution HDR linear data."),
                    true,
                    None,
                    |ui| {
                        if state.pipeline.mode == UiPipelineMode::DualIso {
                            changed |= ui
                                .checkbox(&mut state.pipeline.dual_iso_denoise, "RAW Denoise")
                                .on_hover_text("Apply RAW-domain GAT+NLM (or ONNX) denoising after Dual ISO HDR fusion")
                                .changed();
                        }
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Demosaic").size(11.0).color(t.text_label))
                                .on_hover_text("Bayer demosaicing algorithm for full-resolution output.");
                            changed |= demosaic_combo(ui, &mut state.pipeline.demosaic, "dual_dm_cb");
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Interp").size(11.0).color(t.text_label))
                                .on_hover_text("Missing-row interpolation method between high- and low-ISO row pairs.");
                            egui::ComboBox::from_id_salt("dual_interp_cb")
                                .width(126.0)
                                .selected_text(match state.pipeline.dual_interp {
                                    InterpolationMethod::EdgeDirected => "Edge-Directed",
                                    InterpolationMethod::Mean23 => "Mean23",
                                })
                                .show_ui(ui, |ui| {
                                    changed |= ui
                                        .selectable_value(
                                            &mut state.pipeline.dual_interp,
                                            InterpolationMethod::EdgeDirected,
                                            "Edge-Directed",
                                        )
                                        .on_hover_text("Adapts along diagonal edges to reduce aliasing")
                                        .changed();
                                    changed |= ui
                                        .selectable_value(
                                            &mut state.pipeline.dual_interp,
                                            InterpolationMethod::Mean23,
                                            "Mean23",
                                        )
                                        .on_hover_text("Classic 2/3-weighted vertical Catmull-Rom interpolation")
                                        .changed();
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Chroma NR").size(11.0).color(t.text_label))
                                .on_hover_text("Opponent-space chroma median smoothing after Dual ISO fusion.");
                            egui::ComboBox::from_id_salt("dual_chroma_cb")
                                .width(126.0)
                                .selected_text(match state.pipeline.dual_chroma_smooth {
                                    ChromaSmoothMode::Off => "Off",
                                    ChromaSmoothMode::Radius1 => "3×3",
                                    ChromaSmoothMode::Radius2 => "5×5",
                                })
                                .show_ui(ui, |ui| {
                                    changed |= ui
                                        .selectable_value(
                                            &mut state.pipeline.dual_chroma_smooth,
                                            ChromaSmoothMode::Off,
                                            "Off",
                                        )
                                        .changed();
                                    changed |= ui
                                        .selectable_value(
                                            &mut state.pipeline.dual_chroma_smooth,
                                            ChromaSmoothMode::Radius1,
                                            "3×3",
                                        )
                                        .on_hover_text("3×3 chroma median filter")
                                        .changed();
                                    changed |= ui
                                        .selectable_value(
                                            &mut state.pipeline.dual_chroma_smooth,
                                            ChromaSmoothMode::Radius2,
                                            "5×5",
                                        )
                                        .on_hover_text("5×5 chroma median filter")
                                        .changed();
                                });
                        });
                        if state.pipeline.mode == UiPipelineMode::DualIso {
                            changed |= ui
                                .checkbox(&mut state.pipeline.dual_force, "Force Dual ISO")
                                .on_hover_text("Run Dual ISO decoding even if automatic detector confidence is low")
                                .changed();
                        }
                    },
                );
            }

            // --- RAW Denoise Section ---
            let show_dn = state.pipeline.mode == UiPipelineMode::RawDenoise
                || (state.pipeline.mode == UiPipelineMode::DualIso
                    && state.pipeline.dual_iso_denoise);
            if show_dn {
                lc_section(
                    ui,
                    t,
                    "raw_denoise",
                    "RAW Denoise",
                    Some("RAW-domain Poisson-Gaussian GAT + 4-channel NLM patch denoiser, or optional ONNX neural inference."),
                    true,
                    None,
                    |ui| {
                        if state.pipeline.mode == UiPipelineMode::RawDenoise {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Demosaic").size(11.0).color(t.text_label))
                                    .on_hover_text("Bayer demosaicing algorithm used after RAW denoising.");
                                changed |= demosaic_combo(ui, &mut state.pipeline.demosaic, "dn_dm_cb");
                            });
                        }
                        changed |= lc_slider(
                            ui,
                            t,
                            "Luminance",
                            &mut state.pipeline.dp_luma_strength,
                            0.0..=1.0,
                            0.55,
                            "",
                            "Luminance denoising blend strength (double-click to reset).",
                        );
                        changed |= lc_slider(
                            ui,
                            t,
                            "Chrominance",
                            &mut state.pipeline.dp_chroma_strength,
                            0.0..=1.0,
                            0.80,
                            "",
                            "Chrominance denoising blend strength (double-click to reset).",
                        );
                        changed |= ui
                            .checkbox(&mut state.pipeline.dp_highlight_recon, "Highlight recovery")
                            .on_hover_text("Inpaint-Opposed highlight reconstruction in white-balanced linear space")
                            .changed();

                        #[cfg(feature = "onnx")]
                        {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .button("ONNX Model…")
                                    .on_hover_text("Load an optional open-source ONNX RAW denoising/demosaicing model via pure-Rust tract-onnx")
                                    .clicked()
                                {
                                    actions.push(RightAction::PickOnnxModel);
                                }
                                if state.pipeline.onnx_model_path.is_some()
                                    && ui
                                        .button("Clear")
                                        .on_hover_text("Switch back to the built-in classical GAT+NLM denoiser")
                                        .clicked()
                                {
                                    state.pipeline.onnx_model_path = None;
                                    changed = true;
                                }
                            });
                            if let Some(ref p) = state.pipeline.onnx_model_path {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(p.display().to_string())
                                            .size(10.0)
                                            .color(t.focus),
                                    )
                                    .truncate(),
                                )
                                .on_hover_text(p.display().to_string());
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Layout").size(10.5).color(t.text_label))
                                        .on_hover_text("Expected ONNX tensor layout (overridden by <model>.json sidecar if present).");
                                    egui::ComboBox::from_id_salt("onnx_layout_cb")
                                        .width(142.0)
                                        .selected_text(format!("{:?}", state.pipeline.onnx_layout))
                                        .show_ui(ui, |ui| {
                                            for l in [
                                                OnnxModelLayout::Bayer4ChJointDemosaic,
                                                OnnxModelLayout::Bayer4ChDenoise,
                                                OnnxModelLayout::LinearRgbDenoise,
                                            ] {
                                                changed |= ui
                                                    .selectable_value(
                                                        &mut state.pipeline.onnx_layout,
                                                        l,
                                                        format!("{l:?}"),
                                                    )
                                                    .changed();
                                            }
                                        });
                                });
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Transfer").size(10.5).color(t.text_label))
                                        .on_hover_text("Tonal conditioning transform applied around ONNX inference.");
                                    egui::ComboBox::from_id_salt("onnx_transfer_cb")
                                        .width(110.0)
                                        .selected_text(format!("{:?}", state.pipeline.onnx_transfer))
                                        .show_ui(ui, |ui| {
                                            for tr in [
                                                OnnxTransfer::Linear,
                                                OnnxTransfer::Gamma22,
                                                OnnxTransfer::Sqrt,
                                            ] {
                                                changed |= ui
                                                    .selectable_value(
                                                        &mut state.pipeline.onnx_transfer,
                                                        tr,
                                                        format!("{tr:?}"),
                                                    )
                                                    .changed();
                                            }
                                        });
                                });
                                changed |= ui
                                    .checkbox(&mut state.pipeline.onnx_noise_map, "Noise map")
                                    .on_hover_text("Append constant estimated sigma channel to ONNX input tensor")
                                    .changed();
                            }
                        }
                    },
                );
            }

            // --- Lensfun Optics Section ---
            let mut lf_enabled = state.pipeline.lensfun_enabled;
            lc_section(
                ui,
                t,
                "lensfun_optics",
                "Lensfun Optics",
                Some("Pure-Rust Lensfun XML optical correction: linear vignetting followed by single-pass Lanczos-3 distortion + TCA warp."),
                false,
                Some(&mut lf_enabled),
                |ui| {
                    ui.horizontal(|ui| {
                        if ui
                            .button("DB / XML…")
                            .on_hover_text("Pick a Lensfun XML file or database directory")
                            .clicked()
                        {
                            actions.push(RightAction::PickLensfunDb);
                        }
                        if state.pipeline.lensfun_db_path.is_some()
                            && ui
                                .button("Auto")
                                .on_hover_text("Auto-discover system Lensfun database")
                                .clicked()
                        {
                            state.pipeline.lensfun_db_path = None;
                            changed = true;
                        }
                    });
                    let db_lbl = state
                        .pipeline
                        .lensfun_db_path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "System DB".to_string());
                    ui.add(
                        egui::Label::new(RichText::new(&db_lbl).size(10.0).color(t.text_dim))
                            .truncate(),
                    )
                    .on_hover_text(&db_lbl);
                    changed |= ui
                        .checkbox(&mut state.pipeline.lensfun_vignetting, "Vignetting")
                        .on_hover_text("Lensfun pa radial vignetting correction applied in linear space before warping")
                        .changed();
                    changed |= ui
                        .checkbox(&mut state.pipeline.lensfun_distortion, "Distortion")
                        .on_hover_text("Lensfun poly3 / poly5 / ptlens geometric distortion correction")
                        .changed();
                    changed |= ui
                        .checkbox(&mut state.pipeline.lensfun_tca, "Chromatic aberration")
                        .on_hover_text("Lensfun linear / poly3 transverse chromatic aberration (TCA) correction")
                        .changed();
                    changed |= ui
                        .checkbox(&mut state.pipeline.lensfun_auto_scale, "Auto crop")
                        .on_hover_text("Binary-searches optimal zoom scale to eliminate black edges after distortion warp")
                        .changed();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Kernel").size(11.0).color(t.text_label))
                            .on_hover_text("Resampling kernel for the single-pass Distortion + TCA warp.");
                        egui::ComboBox::from_id_salt("lf_kernel_cb")
                            .width(108.0)
                            .selected_text(format!("{:?}", state.pipeline.lensfun_kernel))
                            .show_ui(ui, |ui| {
                                changed |= ui
                                    .selectable_value(
                                        &mut state.pipeline.lensfun_kernel,
                                        ResampleKernel::Lanczos3,
                                        "Lanczos3",
                                    )
                                    .on_hover_text("Sharp 6×6 Lanczos-3 resampling kernel")
                                    .changed();
                                changed |= ui
                                    .selectable_value(
                                        &mut state.pipeline.lensfun_kernel,
                                        ResampleKernel::Bicubic,
                                        "Bicubic",
                                    )
                                    .on_hover_text("Smooth 4×4 bicubic resampling kernel")
                                    .changed();
                            });
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Lens").size(10.5).color(t.text_label))
                            .on_hover_text("Optional manual override for EXIF lens model name");
                        changed |= ui
                            .text_edit_singleline(&mut state.pipeline.lensfun_lens_override)
                            .on_hover_text("Leave blank to use EXIF LensModel")
                            .changed();
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Focal").size(10.5).color(t.text_label))
                            .on_hover_text("Optional focal length override (mm)");
                        changed |= ui
                            .add_sized(
                                vec2(52.0, 20.0),
                                egui::TextEdit::singleline(&mut state.pipeline.lensfun_focal_override)
                                    .hint_text("mm"),
                            )
                            .on_hover_text("Override EXIF focal length in mm")
                            .changed();
                        ui.label(RichText::new("f/").size(10.5).color(t.text_label))
                            .on_hover_text("Optional aperture override (f-number)");
                        changed |= ui
                            .add_sized(
                                vec2(44.0, 20.0),
                                egui::TextEdit::singleline(&mut state.pipeline.lensfun_aperture_override),
                            )
                            .on_hover_text("Override EXIF f-number")
                            .changed();
                        ui.label(RichText::new("CF").size(10.5).color(t.text_label))
                            .on_hover_text("Optional sensor crop factor override");
                        changed |= ui
                            .add_sized(
                                vec2(40.0, 20.0),
                                egui::TextEdit::singleline(&mut state.pipeline.lensfun_crop_override),
                            )
                            .on_hover_text("Override camera crop factor (e.g. 1.0, 1.5, 1.6)")
                            .changed();
                    });
                },
            );
            if lf_enabled != state.pipeline.lensfun_enabled {
                state.pipeline.lensfun_enabled = lf_enabled;
                changed = true;
            }

            // --- Linear DNG Output Section ---
            lc_section(
                ui,
                t,
                "dng_output",
                "Linear DNG",
                Some("Adobe DNG 1.4 LinearRaw (PhotometricInterpretation = 34892) output encoding settings."),
                true,
                None,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Bit Depth").size(11.0).color(t.text_label))
                            .on_hover_text("Sample precision stored in the output Linear DNG.");
                        ui.selectable_value(&mut state.pipeline.bit_depth, BitDepth::U16, "16-bit")
                            .on_hover_text("16-bit unsigned integer Linear DNG (widest compatibility)");
                        ui.selectable_value(&mut state.pipeline.bit_depth, BitDepth::F32, "32-bit")
                            .on_hover_text("32-bit IEEE float Linear DNG (preserves full HDR dynamic range)");
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Compress").size(11.0).color(t.text_label))
                            .on_hover_text("TIFF strip compression.");
                        ui.selectable_value(
                            &mut state.pipeline.compression,
                            DngCompression::Uncompressed,
                            "None",
                        )
                        .on_hover_text("Uncompressed strips (fastest & widest decoder support)");
                        ui.selectable_value(
                            &mut state.pipeline.compression,
                            DngCompression::Deflate,
                            "Deflate",
                        )
                        .on_hover_text("RFC 1950 zlib Deflate lossless compression");
                    });
                    ui.checkbox(&mut state.pipeline.dither, "TPDF dither")
                        .on_hover_text("Triangular PDF dithering when quantizing to 16-bit integer");
                    ui.checkbox(&mut state.pipeline.embed_preview, "Embed preview")
                        .on_hover_text("Embed an 8-bit sRGB preview thumbnail in IFD0");
                    changed |= lc_slider(
                        ui,
                        t,
                        "Baseline EV",
                        &mut state.pipeline.baseline_exposure,
                        -2.0..=2.0,
                        0.0,
                        " EV",
                        "DNG BaselineExposure tag offset in EV stops (double-click to reset).",
                    );
                },
            );

            if changed {
                actions.push(RightAction::PipelineChanged);
            }
        });
}

fn demosaic_combo(ui: &mut Ui, algo: &mut DemosaicAlgorithm, salt: &str) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(salt)
        .width(126.0)
        .selected_text(match algo {
            DemosaicAlgorithm::Rcd => "RCD",
            DemosaicAlgorithm::Malvar => "Malvar",
        })
        .show_ui(ui, |ui| {
            changed |= ui
                .selectable_value(algo, DemosaicAlgorithm::Rcd, "RCD")
                .on_hover_text("Ratio Corrected Demosaicing (high quality, lower zipper/color artifacts)")
                .changed();
            changed |= ui
                .selectable_value(algo, DemosaicAlgorithm::Malvar, "Malvar")
                .on_hover_text("Malvar-He-Cutler gradient-corrected linear demosaicing (faster)")
                .changed();
        });
    changed
}

fn show_info_tab(ui: &mut Ui, state: &AppState, t: &Tokens) {
    egui::ScrollArea::vertical()
        .id_salt("meissa_info_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::NONE
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.label(RichText::new("RAW INFO").size(11.0).strong().color(t.text_dim));
                    ui.add_space(6.0);

                    let Some(p) = state.selected_photo() else {
                        ui.label(
                            RichText::new("No photo selected")
                                .size(11.5)
                                .color(t.text_dim),
                        );
                        return;
                    };

                    let ins = &p.inspect;
                    info_row(ui, t, "File", &p.filename);
                    info_row(ui, t, "Camera", &format!("{} {}", ins.metadata.make, ins.metadata.model));
                    info_row(
                        ui,
                        t,
                        "Lens",
                        ins.metadata.exif.lens_model.as_deref().unwrap_or("—"),
                    );
                    info_row(
                        ui,
                        t,
                        "Sensor",
                        &format!("{}×{} · {} ({}-bit)", ins.width, ins.height, ins.bayer_pattern, ins.sensor_bps),
                    );
                    info_row(
                        ui,
                        t,
                        "Black",
                        &format!("{:.0} / {:.0} / {:.0} / {:.0}", ins.black_level[0], ins.black_level[1], ins.black_level[2], ins.black_level[3]),
                    );
                    info_row(
                        ui,
                        t,
                        "White",
                        &format!("{:.0} / {:.0} / {:.0} / {:.0}", ins.white_level[0], ins.white_level[1], ins.white_level[2], ins.white_level[3]),
                    );
                    info_row(
                        ui,
                        t,
                        "WB Coeffs",
                        &format!("{:.3}, {:.3}, {:.3}", ins.metadata.wb_coeffs[0], ins.metadata.wb_coeffs[1], ins.metadata.wb_coeffs[2]),
                    );

                    ui.add_space(10.0);
                    ui.label(RichText::new("DUAL ISO").size(11.0).strong().color(t.text_dim));
                    ui.add_space(4.0);
                    info_row(ui, t, "Detected", if ins.dual_iso.is_dual_iso { "YES" } else { "NO" });
                    info_row(ui, t, "Phase", &ins.dual_iso.phase.to_string());
                    info_row(ui, t, "Est. EV", &format!("{:.2} EV", ins.dual_iso.estimated_ev));
                    info_row(ui, t, "Confidence", &format!("{:.3}", ins.dual_iso.confidence));

                    if let Some(ref res) = p.last_result {
                        ui.add_space(10.0);
                        ui.label(RichText::new("PIPELINE").size(11.0).strong().color(t.text_dim));
                        ui.add_space(4.0);
                        info_row(ui, t, "Mode", &format!("{:?}", res.effective_mode));
                        info_row(ui, t, "Output", &format!("{}×{}", res.output_width, res.output_height));
                        info_row(ui, t, "Time", &format!("{} ms", res.elapsed_ms));
                        if let Some(ref dn) = res.denoise {
                            info_row(ui, t, "Backend", &dn.backend);
                            info_row(ui, t, "Read σ", &format!("{:.5}", dn.noise.read_sigma));
                            info_row(ui, t, "Shot Gain", &format!("{:.5}", dn.noise.shot_gain));
                        }
                        if let Some(ref lf) = res.lensfun {
                            info_row(ui, t, "Matched", &lf.matched_lens);
                            info_row(ui, t, "Crop Scale", &format!("{:.3}", lf.crop_scale));
                        }
                    }
                });
        });
}

fn info_row(ui: &mut Ui, t: &Tokens, key: &str, val: &str) {
    ui.horizontal(|ui| {
        ui.add_sized(
            vec2(76.0, 16.0),
            egui::Label::new(RichText::new(key).size(10.5).color(t.text_dim)),
        );
        ui.add(
            egui::Label::new(RichText::new(val).size(10.5).color(t.text))
                .wrap(),
        );
    });
}

fn show_queue_tab(ui: &mut Ui, state: &AppState, t: &Tokens) {
    egui::ScrollArea::vertical()
        .id_salt("meissa_queue_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::NONE
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.label(RichText::new("EXPORT QUEUE").size(11.0).strong().color(t.text_dim));
                    ui.add_space(6.0);

                    if state.export_busy {
                        let (done, total) = state.export_progress;
                        let frac = if total > 0 { done as f32 / total as f32 } else { 0.0 };
                        ui.add(egui::ProgressBar::new(frac).text(format!("{done} / {total}")));
                        ui.add_space(8.0);
                    }

                    let active_items: Vec<_> = state
                        .photos
                        .iter()
                        .filter(|p| matches!(p.export_status, ExportStatus::Queued | ExportStatus::Exporting))
                        .collect();
                    if !active_items.is_empty() {
                        for p in active_items {
                            let status = match p.export_status {
                                ExportStatus::Exporting => "Exporting…",
                                _ => "Queued",
                            };
                            info_row(ui, t, status, &p.filename);
                        }
                        ui.add_space(10.0);
                    }

                    ui.label(RichText::new("HISTORY").size(11.0).strong().color(t.text_dim));
                    ui.add_space(4.0);
                    if state.export_log.is_empty() {
                        ui.label(
                            RichText::new("No exports")
                                .size(11.0)
                                .color(t.text_dim),
                        );
                    } else {
                        for entry in state.export_log.iter().rev() {
                            egui::Frame::NONE
                                .fill(t.inset)
                                .corner_radius(CornerRadius::same(5))
                                .inner_margin(egui::Margin::same(7))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        lc_pill_badge(
                                            ui,
                                            if entry.ok { t.ok } else { t.error },
                                            egui::Color32::BLACK,
                                            if entry.ok { "OK" } else { "ERR" },
                                        );
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&entry.filename).size(10.5).color(t.text),
                                            )
                                            .truncate(),
                                        );
                                    });
                                    ui.label(
                                        RichText::new(&entry.message)
                                            .size(9.5)
                                            .color(t.text_dim),
                                    );
                                });
                            ui.add_space(4.0);
                        }
                    }
                });
        });
}
