//! Application state and strict Dual ISO ⊥ Super Pixel mutual exclusion model.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use meissa_core::{
    BayerFrame, BitDepth, ChromaSmoothMode, DemosaicAlgorithm, DenoiseBackend, DenoiseConfig,
    DenoiseSummary, DngCompression, DngOutputConfig, DualIsoCalibration, DualIsoConfig,
    DualIsoDetection, DualIsoFuseConfig, InspectReport, InterpolationMethod, LensfunConfig,
    LensfunReport, ProcessConfig, ProcessingMode, ResampleKernel, RgbHistogram, SrgbPreview,
    SuperPixelAlignment, SuperPixelConfig,
};
#[cfg(feature = "onnx")]
use meissa_core::{OnnxModelConfig, OnnxModelLayout, OnnxTransfer};

use crate::theme::ThemeKind;

/// Main viewport display mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    Grid,
    #[default]
    Loupe,
    /// Draggable vertical curtain comparing raw Bayer preview vs processed output.
    Split,
}

/// Active tab in the right-hand inspector panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RightTab {
    #[default]
    Preprocess,
    Info,
    Queue,
}

/// Left sidebar library filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryFilter {
    #[default]
    All,
    DualIso,
    SingleIso,
    Exported,
}

/// Loupe zoom setting.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ZoomMode {
    #[default]
    Fit,
    Fill,
    Percent(f32),
}

impl ZoomMode {
    pub fn label(self) -> String {
        match self {
            ZoomMode::Fit => "Fit".to_string(),
            ZoomMode::Fill => "Fill".to_string(),
            ZoomMode::Percent(p) => format!("{p:.0}%"),
        }
    }
}

/// Primary pipeline mode exposed in the GUI.
///
/// Guarantees by construction that Magic Lantern Dual ISO and 2×2 Bayer Super Pixel
/// can never be enabled simultaneously.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiPipelineMode {
    /// Automatically routes Dual ISO frames to full-res Dual ISO and single-ISO frames to Super Pixel.
    #[default]
    Auto,
    /// 2×2 Bayer Super Pixel ONLY (Dual ISO strictly disabled).
    SuperPixel,
    /// Single-ISO RAW-domain denoising + RCD/ONNX demosaicing.
    RawDenoise,
    /// Magic Lantern Dual ISO HDR fusion ONLY (Super Pixel strictly disabled).
    DualIso,
}

/// Export state per photo item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportStatus {
    Idle,
    Queued,
    Exporting,
    Done(PathBuf),
    Failed(String),
}

/// Processed summary returned alongside live preview buffers.
#[derive(Debug, Clone)]
pub struct ProcessSummary {
    pub effective_mode: ProcessingMode,
    pub output_width: usize,
    pub output_height: usize,
    pub dual_iso_detection: Option<DualIsoDetection>,
    pub dual_iso_calibration: Option<DualIsoCalibration>,
    pub denoise: Option<DenoiseSummary>,
    pub lensfun: Option<LensfunReport>,
    pub elapsed_ms: u64,
}

/// Imported RAW image entry held in the GUI library.
pub struct PhotoEntry {
    pub id: u64,
    pub path: PathBuf,
    pub filename: String,
    pub inspect: InspectReport,
    pub frame: Arc<BayerFrame>,
    pub before_preview: SrgbPreview,
    pub after_preview: Option<SrgbPreview>,
    pub histogram: RgbHistogram,
    pub last_result: Option<ProcessSummary>,
    pub export_status: ExportStatus,
}

impl PhotoEntry {
    pub fn is_dual_iso_detected(&self) -> bool {
        self.inspect.dual_iso.is_dual_iso
    }

    pub fn is_exported(&self) -> bool {
        matches!(self.export_status, ExportStatus::Done(_))
    }

    pub fn active_preview(&self, show_before: bool) -> &SrgbPreview {
        if show_before {
            &self.before_preview
        } else {
            self.after_preview.as_ref().unwrap_or(&self.before_preview)
        }
    }

    pub fn matches_filter(&self, filter: LibraryFilter, query: &str) -> bool {
        let cat_ok = match filter {
            LibraryFilter::All => true,
            LibraryFilter::DualIso => self.is_dual_iso_detected(),
            LibraryFilter::SingleIso => !self.is_dual_iso_detected(),
            LibraryFilter::Exported => self.is_exported(),
        };
        if !cat_ok {
            return false;
        }
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        self.filename.to_ascii_lowercase().contains(&q)
            || self.inspect.metadata.make.to_ascii_lowercase().contains(&q)
            || self.inspect.metadata.model.to_ascii_lowercase().contains(&q)
            || self
                .inspect
                .metadata
                .exif
                .lens_model
                .as_deref()
                .unwrap_or("")
                .to_ascii_lowercase()
                .contains(&q)
    }
}

/// Complete preprocessing parameters owned by the GUI with strict Dual ISO ⊥ Super Pixel invariants.
#[derive(Debug, Clone)]
pub struct PipelineSelection {
    pub mode: UiPipelineMode,
    /// When `mode == UiPipelineMode::DualIso`, run RAW denoising after HDR fusion.
    pub dual_iso_denoise: bool,
    pub demosaic: DemosaicAlgorithm,

    // Super Pixel parameters (active only when Dual ISO is NOT enabled).
    pub sp_align: SuperPixelAlignment,
    pub sp_green_balance: bool,
    pub sp_hot_pixel_filter: bool,
    pub sp_chroma_lowpass: f32,

    // Dual ISO parameters (active only when Super Pixel is NOT enabled).
    pub dual_interp: InterpolationMethod,
    pub dual_chroma_smooth: ChromaSmoothMode,
    pub dual_force: bool,
    pub dual_phase_override: Option<u8>,
    pub dual_ev_override: Option<f32>,

    // RAW Denoise parameters.
    pub dp_luma_strength: f32,
    pub dp_chroma_strength: f32,
    pub dp_highlight_recon: bool,
    #[cfg(feature = "onnx")]
    pub onnx_model_path: Option<PathBuf>,
    #[cfg(feature = "onnx")]
    pub onnx_layout: OnnxModelLayout,
    #[cfg(feature = "onnx")]
    pub onnx_noise_map: bool,
    #[cfg(feature = "onnx")]
    pub onnx_transfer: OnnxTransfer,

    // Lensfun optical correction parameters.
    pub lensfun_enabled: bool,
    pub lensfun_db_path: Option<PathBuf>,
    pub lensfun_vignetting: bool,
    pub lensfun_distortion: bool,
    pub lensfun_tca: bool,
    pub lensfun_auto_scale: bool,
    pub lensfun_kernel: ResampleKernel,
    pub lensfun_lens_override: String,
    pub lensfun_focal_override: String,
    pub lensfun_aperture_override: String,
    pub lensfun_crop_override: String,

    // Linear DNG output parameters.
    pub bit_depth: BitDepth,
    pub compression: DngCompression,
    pub dither: bool,
    pub embed_preview: bool,
    pub baseline_exposure: f32,
}

impl Default for PipelineSelection {
    fn default() -> Self {
        Self {
            mode: UiPipelineMode::Auto,
            dual_iso_denoise: false,
            demosaic: DemosaicAlgorithm::Rcd,
            sp_align: SuperPixelAlignment::Exact,
            sp_green_balance: true,
            sp_hot_pixel_filter: false,
            sp_chroma_lowpass: 1.0,
            dual_interp: InterpolationMethod::EdgeDirected,
            dual_chroma_smooth: ChromaSmoothMode::Off,
            dual_force: false,
            dual_phase_override: None,
            dual_ev_override: None,
            dp_luma_strength: 0.55,
            dp_chroma_strength: 0.80,
            dp_highlight_recon: true,
            #[cfg(feature = "onnx")]
            onnx_model_path: None,
            #[cfg(feature = "onnx")]
            onnx_layout: OnnxModelLayout::Bayer4ChJointDemosaic,
            #[cfg(feature = "onnx")]
            onnx_noise_map: false,
            #[cfg(feature = "onnx")]
            onnx_transfer: OnnxTransfer::Linear,
            lensfun_enabled: false,
            lensfun_db_path: None,
            lensfun_vignetting: true,
            lensfun_distortion: true,
            lensfun_tca: true,
            lensfun_auto_scale: true,
            lensfun_kernel: ResampleKernel::Lanczos3,
            lensfun_lens_override: String::new(),
            lensfun_focal_override: String::new(),
            lensfun_aperture_override: String::new(),
            lensfun_crop_override: String::new(),
            bit_depth: BitDepth::U16,
            compression: DngCompression::Uncompressed,
            dither: true,
            embed_preview: true,
            baseline_exposure: 0.0,
        }
    }
}

impl PipelineSelection {
    /// Returns whether Super Pixel is currently enabled.
    pub fn is_super_pixel_active(&self) -> bool {
        self.mode == UiPipelineMode::SuperPixel
    }

    /// Returns whether Dual ISO is currently enabled.
    pub fn is_dual_iso_active(&self) -> bool {
        self.mode == UiPipelineMode::DualIso
    }

    /// Enables or disables Super Pixel; enabling it strictly clears Dual ISO state.
    pub fn set_super_pixel_enabled(&mut self, enabled: bool) -> Option<&'static str> {
        if enabled {
            let was_dual = self.mode == UiPipelineMode::DualIso || self.dual_force;
            self.mode = UiPipelineMode::SuperPixel;
            self.clear_dual_iso_overrides();
            if was_dual {
                return Some("Dual ISO 与 Super Pixel 不能同时开启，已自动关闭 Dual ISO");
            }
        } else if self.mode == UiPipelineMode::SuperPixel {
            self.mode = UiPipelineMode::Auto;
        }
        None
    }

    /// Enables or disables Dual ISO; enabling it strictly leaves Super Pixel mode.
    pub fn set_dual_iso_enabled(&mut self, enabled: bool) -> Option<&'static str> {
        if enabled {
            let was_sp = self.mode == UiPipelineMode::SuperPixel;
            self.mode = UiPipelineMode::DualIso;
            if was_sp {
                return Some("Dual ISO 与 Super Pixel 不能同时开启，已自动关闭 Super Pixel");
            }
        } else if self.mode == UiPipelineMode::DualIso {
            self.mode = UiPipelineMode::Auto;
            self.clear_dual_iso_overrides();
        }
        None
    }

    /// Switches to a top-level mode while preserving the Dual ISO ⊥ Super Pixel invariant.
    pub fn set_mode(&mut self, next: UiPipelineMode) -> Option<&'static str> {
        if next == UiPipelineMode::SuperPixel {
            return self.set_super_pixel_enabled(true);
        }
        if next == UiPipelineMode::DualIso {
            return self.set_dual_iso_enabled(true);
        }
        let prev = self.mode;
        self.mode = next;
        if prev == UiPipelineMode::DualIso {
            self.clear_dual_iso_overrides();
        }
        if next == UiPipelineMode::RawDenoise {
            self.clear_dual_iso_overrides();
        }
        None
    }

    fn clear_dual_iso_overrides(&mut self) {
        self.dual_force = false;
        self.dual_phase_override = None;
        self.dual_ev_override = None;
    }

    /// Constructs a validated, conflict-free [`ProcessConfig`] for `meissa-core`.
    pub fn build_process_config(&self) -> ProcessConfig {
        let mode = match self.mode {
            UiPipelineMode::Auto => ProcessingMode::Auto,
            UiPipelineMode::SuperPixel => ProcessingMode::SuperPixel,
            UiPipelineMode::RawDenoise => ProcessingMode::RawDenoise,
            UiPipelineMode::DualIso => {
                if self.dual_iso_denoise {
                    ProcessingMode::DualIsoDenoise
                } else {
                    ProcessingMode::DualIsoFullRes
                }
            }
        };

        // Strictly zero out Dual ISO overrides when Super Pixel or single-ISO RAW Denoise is selected.
        let allow_dual_iso = matches!(
            mode,
            ProcessingMode::Auto | ProcessingMode::DualIsoFullRes | ProcessingMode::DualIsoDenoise
        );
        let dual_iso = if allow_dual_iso {
            DualIsoConfig {
                interpolation: self.dual_interp,
                chroma_smooth: self.dual_chroma_smooth,
                fuse: DualIsoFuseConfig::default(),
                force: self.dual_force && mode != ProcessingMode::Auto,
                phase_override: self.dual_phase_override,
                ev_override: self.dual_ev_override,
            }
        } else {
            DualIsoConfig::default()
        };

        #[cfg(feature = "onnx")]
        let backend = if let Some(ref p) = self.onnx_model_path {
            let mut oc = OnnxModelConfig::from_path_with_sidecar(p.clone());
            oc.layout = self.onnx_layout;
            oc.has_noise_map = self.onnx_noise_map;
            oc.transfer = self.onnx_transfer;
            DenoiseBackend::Onnx(oc)
        } else {
            DenoiseBackend::Classical
        };
        #[cfg(not(feature = "onnx"))]
        let backend = DenoiseBackend::Classical;

        let parse_opt_f32 = |s: &str| -> Option<f32> {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                trimmed.parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0)
            }
        };
        let lens_override = {
            let t = self.lensfun_lens_override.trim();
            if t.is_empty() { None } else { Some(t.to_string()) }
        };

        ProcessConfig {
            mode,
            demosaic: self.demosaic,
            superpixel: SuperPixelConfig {
                alignment: self.sp_align,
                green_balance: self.sp_green_balance,
                hot_pixel_filter: self.sp_hot_pixel_filter,
                chroma_lowpass: self.sp_chroma_lowpass,
            },
            dual_iso,
            denoise: DenoiseConfig {
                backend,
                demosaic: self.demosaic,
                luma_strength: self.dp_luma_strength,
                chroma_strength: self.dp_chroma_strength,
                highlight_reconstruction: self.dp_highlight_recon,
                ..DenoiseConfig::default()
            },
            lensfun: LensfunConfig {
                enabled: self.lensfun_enabled,
                db_path: self.lensfun_db_path.clone(),
                correct_vignetting: self.lensfun_vignetting,
                correct_distortion: self.lensfun_distortion,
                correct_tca: self.lensfun_tca,
                auto_scale: self.lensfun_auto_scale,
                kernel: self.lensfun_kernel,
                lens_model_override: lens_override,
                focal_length_override: parse_opt_f32(&self.lensfun_focal_override),
                aperture_override: parse_opt_f32(&self.lensfun_aperture_override),
                crop_factor_override: parse_opt_f32(&self.lensfun_crop_override),
                ..LensfunConfig::default()
            },
            dng: DngOutputConfig {
                bit_depth: self.bit_depth,
                compression: self.compression,
                dither: self.dither,
                embed_preview: self.embed_preview,
                ..DngOutputConfig::default()
            },
            baseline_exposure: if self.baseline_exposure.abs() > 1e-4 {
                Some(self.baseline_exposure)
            } else {
                None
            },
        }
    }
}

/// Record shown in the Export Queue history.
#[derive(Debug, Clone)]
pub struct ExportLogEntry {
    pub filename: String,
    pub output_path: PathBuf,
    pub ok: bool,
    pub message: String,
}

/// Core UI state shared across panels (separate from GPU textures and worker channels).
pub struct AppState {
    pub theme: ThemeKind,
    pub view_mode: ViewMode,
    pub right_tab: RightTab,
    pub library_filter: LibraryFilter,
    pub search_query: String,
    pub show_left_panel: bool,
    pub show_right_panel: bool,
    pub show_filmstrip: bool,
    pub show_before_only: bool,
    pub split_fraction: f32,
    pub zoom: ZoomMode,
    pub pan: egui::Vec2,
    pub preview_ev: f32,

    pub photos: Vec<PhotoEntry>,
    pub selected_id: Option<u64>,
    pub folders: HashSet<PathBuf>,
    pub selected_folder: Option<PathBuf>,
    pub output_dir: Option<PathBuf>,

    pub pipeline: PipelineSelection,

    pub preview_seq: u64,
    pub preview_busy: bool,
    pub import_busy: bool,
    pub export_busy: bool,
    pub export_progress: (usize, usize),
    pub export_log: Vec<ExportLogEntry>,
    pub status_toast: Option<(String, bool)>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            theme: ThemeKind::Charcoal,
            view_mode: ViewMode::Loupe,
            right_tab: RightTab::Preprocess,
            library_filter: LibraryFilter::All,
            search_query: String::new(),
            show_left_panel: true,
            show_right_panel: true,
            show_filmstrip: true,
            show_before_only: false,
            split_fraction: 0.5,
            zoom: ZoomMode::Fit,
            pan: egui::Vec2::ZERO,
            preview_ev: 0.0,
            photos: Vec::new(),
            selected_id: None,
            folders: HashSet::new(),
            selected_folder: None,
            output_dir: None,
            pipeline: PipelineSelection::default(),
            preview_seq: 0,
            preview_busy: false,
            import_busy: false,
            export_busy: false,
            export_progress: (0, 0),
            export_log: Vec::new(),
            status_toast: None,
        }
    }
}

impl AppState {
    pub fn selected_photo(&self) -> Option<&PhotoEntry> {
        let id = self.selected_id?;
        self.photos.iter().find(|p| p.id == id)
    }

    pub fn selected_photo_mut(&mut self) -> Option<&mut PhotoEntry> {
        let id = self.selected_id?;
        self.photos.iter_mut().find(|p| p.id == id)
    }

    pub fn filtered_photo_indices(&self) -> Vec<usize> {
        self.photos
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                let folder_ok = match &self.selected_folder {
                    Some(dir) => p.path.parent() == Some(dir.as_path()),
                    None => true,
                };
                folder_ok && p.matches_filter(self.library_filter, &self.search_query)
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn counts(&self) -> (usize, usize, usize, usize) {
        let total = self.photos.len();
        let dual = self.photos.iter().filter(|p| p.is_dual_iso_detected()).count();
        let single = total - dual;
        let exported = self.photos.iter().filter(|p| p.is_exported()).count();
        (total, dual, single, exported)
    }

    pub fn output_path_for(&self, input_path: &Path) -> PathBuf {
        let stem = input_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let dir = self.output_dir.clone().unwrap_or_else(|| {
            input_path
                .parent()
                .map(|p| p.join("meissa_out"))
                .unwrap_or_else(|| PathBuf::from("meissa_out"))
        });
        dir.join(format!("{stem}_linear.dng"))
    }

    pub fn set_toast(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status_toast = Some((msg.into(), is_error));
    }
}
