use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use meissa_core::{
    BitDepth, ChromaSmoothMode, DemosaicAlgorithm, DenoiseBackend, DenoiseConfig,
    DngCompression, DngOutputConfig, DualIsoConfig, DualIsoFuseConfig, InterpolationMethod,
    LensfunConfig, ProcessConfig, ProcessReport, ProcessingMode, Processor, ResampleKernel,
    SuperPixelAlignment, SuperPixelConfig,
};
#[cfg(feature = "onnx")]
use meissa_core::{OnnxModelConfig, OnnxModelLayout, OnnxTransfer};
use rayon::prelude::*;
use walkdir::WalkDir;

const RAW_EXTENSIONS: &[&str] = &[
    "cr2", "cr3", "dng", "nef", "arw", "raf", "orf", "rw2", "pef", "srw", "iiq", "3fr",
];

#[derive(Parser, Debug)]
#[command(
    name = "meissa",
    version,
    about = "Meissa Photo Lab — RAW Super Pixel, RAW Denoise, Lensfun & Magic Lantern Dual ISO preprocessor"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Inspect RAW image metadata, Bayer pattern, and Dual ISO detection metrics.
    Inspect {
        /// Path to input RAW file.
        input: PathBuf,
        /// Output machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Process a single RAW file into an Adobe Linear DNG.
    Process {
        /// Path to input RAW file.
        input: PathBuf,
        /// Output Linear DNG path (defaults to `<input>_linear.dng`).
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[command(flatten)]
        opts: ProcessArgs,
        /// Output machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Batch-process a directory of RAW files into Linear DNGs.
    Batch {
        /// Directory containing input RAW files.
        input_dir: PathBuf,
        /// Output directory for generated Linear DNG files.
        #[arg(short, long)]
        output_dir: PathBuf,
        /// Recurse into subdirectories.
        #[arg(long)]
        recursive: bool,
        /// Number of parallel worker threads.
        #[arg(short, long)]
        jobs: Option<usize>,
        #[command(flatten)]
        opts: ProcessArgs,
        /// Output machine-readable JSON summary.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args, Debug, Clone)]
struct ProcessArgs {
    /// Processing pipeline mode (Dual ISO and Super Pixel are mutually exclusive).
    #[arg(long, value_enum, default_value_t = ModeArg::Auto)]
    mode: ModeArg,
    /// Bayer demosaicing algorithm for full-resolution modes.
    #[arg(long, value_enum, default_value_t = DemosaicArg::Rcd)]
    demosaic: DemosaicArg,
    /// Output Linear DNG sample bit depth.
    #[arg(long, value_enum, default_value_t = BitDepthArg::U16)]
    bit_depth: BitDepthArg,
    /// Output Linear DNG strip compression.
    #[arg(long, value_enum, default_value_t = CompressionArg::None)]
    compression: CompressionArg,
    /// Super Pixel sub-pixel phase alignment mode.
    #[arg(long, value_enum, default_value_t = SpAlignArg::Exact)]
    sp_align: SpAlignArg,
    /// Enable robust G1/G2 green channel balancing.
    #[arg(long)]
    green_balance: bool,
    /// Enable isolated single-pixel hot-pixel suppression.
    #[arg(long)]
    hot_pixel_filter: bool,
    /// Super Pixel opponent-chroma Gaussian lowpass sigma in output pixels
    /// (0 disables; suppresses false color from half-rate R/B sampling).
    #[arg(long, default_value_t = 1.0)]
    sp_chroma_lowpass: f32,
    /// Missing-row interpolation algorithm for Dual ISO.
    #[arg(long, value_enum, default_value_t = InterpArg::Edge)]
    interp: InterpArg,
    /// Opponent-space chroma median smoothing strength.
    #[arg(long, value_enum, default_value_t = ChromaSmoothArg::Off)]
    chroma_smooth: ChromaSmoothArg,
    /// Force Dual ISO decoding even if detector confidence is below threshold.
    #[arg(long)]
    force_dual_iso: bool,
    /// Override Dual ISO bright-row phase (`0..=3`).
    #[arg(long, value_parser = clap::value_parser!(u8).range(0..=3))]
    dual_iso_phase: Option<u8>,
    /// Override Dual ISO EV gap (e.g. `3.0`).
    #[arg(long)]
    dual_iso_ev: Option<f32>,
    /// RAW Denoise luminance denoising strength (`0.0..=1.0`).
    #[arg(long, default_value_t = 0.55)]
    luma_denoise: f32,
    /// RAW Denoise chrominance denoising strength (`0.0..=1.0`).
    #[arg(long, default_value_t = 0.80)]
    chroma_denoise: f32,
    /// Disable Inpaint-Opposed highlight reconstruction in RAW Denoise modes.
    #[arg(long)]
    no_highlight_recon: bool,
    /// Path to an open-source ONNX RAW model (requires `onnx` Cargo feature).
    #[cfg(feature = "onnx")]
    #[arg(long)]
    onnx_model: Option<PathBuf>,
    /// Tensor layout for `--onnx-model` (overrides `<model>.json` sidecar if specified).
    #[cfg(feature = "onnx")]
    #[arg(long, value_enum)]
    onnx_layout: Option<OnnxLayoutArg>,
    /// Append a constant sigma noise-map channel for `--onnx-model`.
    #[cfg(feature = "onnx")]
    #[arg(long)]
    onnx_noise_map: bool,
    /// Tonal conditioning applied around `--onnx-model`.
    #[cfg(feature = "onnx")]
    #[arg(long, value_enum)]
    onnx_transfer: Option<OnnxTransferArg>,
    /// Input-tensor tile size for `--onnx-model`.
    #[cfg(feature = "onnx")]
    #[arg(long)]
    onnx_tile_size: Option<usize>,
    /// Overlap margin between adjacent ONNX tiles.
    #[cfg(feature = "onnx")]
    #[arg(long)]
    onnx_overlap: Option<usize>,
    /// Enable pure-Rust Lensfun optical lens correction.
    #[arg(long)]
    lensfun: bool,
    /// Path to a Lensfun XML file or directory (auto-discovers system DB if omitted).
    #[arg(long)]
    lensfun_db: Option<PathBuf>,
    /// Disable Lensfun vignetting correction.
    #[arg(long)]
    no_vignetting: bool,
    /// Disable Lensfun geometric distortion correction.
    #[arg(long)]
    no_distortion: bool,
    /// Disable Lensfun transverse chromatic aberration (TCA) correction.
    #[arg(long)]
    no_tca: bool,
    /// Disable automatic crop/zoom scaling after distortion correction.
    #[arg(long)]
    no_auto_scale: bool,
    /// Resampling kernel for Lensfun distortion/TCA warp.
    #[arg(long, value_enum, default_value_t = LensKernelArg::Lanczos3)]
    lens_kernel: LensKernelArg,
    /// Override EXIF lens model string for Lensfun lookup.
    #[arg(long)]
    lens_model: Option<String>,
    /// Override EXIF focal length (mm) for Lensfun lookup.
    #[arg(long)]
    focal_length: Option<f32>,
    /// Override EXIF aperture (f-number) for Lensfun lookup.
    #[arg(long)]
    aperture: Option<f32>,
    /// Override camera crop factor for Lensfun scaling.
    #[arg(long)]
    crop_factor: Option<f32>,
    /// Override DNG `BaselineExposure` in EV stops.
    #[arg(long)]
    baseline_exposure: Option<f32>,
    /// Disable TPDF dithering when quantizing to 16-bit integer.
    #[arg(long)]
    no_dither: bool,
    /// Omit the embedded 8-bit sRGB preview thumbnail from IFD0.
    #[arg(long)]
    no_preview: bool,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
enum ModeArg {
    Auto,
    Superpixel,
    RawDenoise,
    DualIso,
    DualIsoDenoise,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
enum DemosaicArg {
    Rcd,
    Malvar,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
enum BitDepthArg {
    U16,
    F32,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
enum CompressionArg {
    Deflate,
    None,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
enum SpAlignArg {
    Exact,
    Centroid,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
enum InterpArg {
    Edge,
    Mean23,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
enum ChromaSmoothArg {
    Off,
    #[value(name = "3x3")]
    R3x3,
    #[value(name = "5x5")]
    R5x5,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
enum LensKernelArg {
    Lanczos3,
    Bicubic,
}

#[cfg(feature = "onnx")]
#[derive(ValueEnum, Debug, Clone, Copy)]
enum OnnxLayoutArg {
    BayerJoint,
    BayerDenoise,
    RgbDenoise,
}

#[cfg(feature = "onnx")]
#[derive(ValueEnum, Debug, Clone, Copy)]
enum OnnxTransferArg {
    Linear,
    Gamma22,
    Sqrt,
}

impl ProcessArgs {
    fn into_config(self) -> ProcessConfig {
        let mode = match self.mode {
            ModeArg::Auto => ProcessingMode::Auto,
            ModeArg::Superpixel => ProcessingMode::SuperPixel,
            ModeArg::RawDenoise => ProcessingMode::RawDenoise,
            ModeArg::DualIso => ProcessingMode::DualIsoFullRes,
            ModeArg::DualIsoDenoise => ProcessingMode::DualIsoDenoise,
        };
        let demosaic = match self.demosaic {
            DemosaicArg::Rcd => DemosaicAlgorithm::Rcd,
            DemosaicArg::Malvar => DemosaicAlgorithm::Malvar,
        };
        let bit_depth = match self.bit_depth {
            BitDepthArg::U16 => BitDepth::U16,
            BitDepthArg::F32 => BitDepth::F32,
        };
        let compression = match self.compression {
            CompressionArg::Deflate => DngCompression::Deflate,
            CompressionArg::None => DngCompression::Uncompressed,
        };
        let alignment = match self.sp_align {
            SpAlignArg::Exact => SuperPixelAlignment::Exact,
            SpAlignArg::Centroid => SuperPixelAlignment::CentroidAligned,
        };
        let interpolation = match self.interp {
            InterpArg::Edge => InterpolationMethod::EdgeDirected,
            InterpArg::Mean23 => InterpolationMethod::Mean23,
        };
        let chroma_smooth = match self.chroma_smooth {
            ChromaSmoothArg::Off => ChromaSmoothMode::Off,
            ChromaSmoothArg::R3x3 => ChromaSmoothMode::Radius1,
            ChromaSmoothArg::R5x5 => ChromaSmoothMode::Radius2,
        };
        let kernel = match self.lens_kernel {
            LensKernelArg::Lanczos3 => ResampleKernel::Lanczos3,
            LensKernelArg::Bicubic => ResampleKernel::Bicubic,
        };

        #[cfg(feature = "onnx")]
        let backend = if let Some(model_path) = self.onnx_model {
            let mut oc = OnnxModelConfig::from_path_with_sidecar(model_path);
            if let Some(layout) = self.onnx_layout {
                oc.layout = match layout {
                    OnnxLayoutArg::BayerJoint => OnnxModelLayout::Bayer4ChJointDemosaic,
                    OnnxLayoutArg::BayerDenoise => OnnxModelLayout::Bayer4ChDenoise,
                    OnnxLayoutArg::RgbDenoise => OnnxModelLayout::LinearRgbDenoise,
                };
            }
            if self.onnx_noise_map {
                oc.has_noise_map = true;
            }
            if let Some(transfer) = self.onnx_transfer {
                oc.transfer = match transfer {
                    OnnxTransferArg::Linear => OnnxTransfer::Linear,
                    OnnxTransferArg::Gamma22 => OnnxTransfer::Gamma22,
                    OnnxTransferArg::Sqrt => OnnxTransfer::Sqrt,
                };
            }
            if let Some(ts) = self.onnx_tile_size {
                oc.tile_size = ts;
            }
            if let Some(ov) = self.onnx_overlap {
                oc.tile_overlap = ov;
            }
            DenoiseBackend::Onnx(oc)
        } else {
            DenoiseBackend::Classical
        };
        #[cfg(not(feature = "onnx"))]
        let backend = DenoiseBackend::Classical;

        ProcessConfig {
            mode,
            demosaic,
            superpixel: SuperPixelConfig {
                alignment,
                green_balance: self.green_balance,
                hot_pixel_filter: self.hot_pixel_filter,
                chroma_lowpass: self.sp_chroma_lowpass,
            },
            dual_iso: DualIsoConfig {
                interpolation,
                chroma_smooth,
                fuse: DualIsoFuseConfig::default(),
                force: self.force_dual_iso,
                phase_override: self.dual_iso_phase,
                ev_override: self.dual_iso_ev,
            },
            denoise: DenoiseConfig {
                backend,
                demosaic,
                luma_strength: self.luma_denoise,
                chroma_strength: self.chroma_denoise,
                highlight_reconstruction: !self.no_highlight_recon,
                ..DenoiseConfig::default()
            },
            lensfun: LensfunConfig {
                enabled: self.lensfun,
                db_path: self.lensfun_db,
                correct_vignetting: !self.no_vignetting,
                correct_distortion: !self.no_distortion,
                correct_tca: !self.no_tca,
                auto_scale: !self.no_auto_scale,
                kernel,
                lens_model_override: self.lens_model,
                focal_length_override: self.focal_length,
                aperture_override: self.aperture,
                crop_factor_override: self.crop_factor,
                ..LensfunConfig::default()
            },
            dng: DngOutputConfig {
                bit_depth,
                compression,
                dither: !self.no_dither,
                embed_preview: !self.no_preview,
                ..DngOutputConfig::default()
            },
            baseline_exposure: self.baseline_exposure,
        }
    }
}

fn default_output_path(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let filename = format!("{stem}_linear.dng");
    match input.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(filename),
        _ => PathBuf::from(filename),
    }
}

fn is_raw_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| RAW_EXTENSIONS.iter().any(|&e| ext.eq_ignore_ascii_case(e)))
}

#[derive(serde::Serialize)]
struct BatchItemResult {
    input_path: PathBuf,
    output_path: PathBuf,
    ok: bool,
    report: Option<ProcessReport>,
    error: Option<String>,
}

#[derive(serde::Serialize)]
struct BatchSummary {
    total: usize,
    succeeded: usize,
    failed: usize,
    results: Vec<BatchItemResult>,
}

fn main() -> ExitCode {
    env_logger::init();
    let cli = Cli::parse();
    let processor = Processor::new();

    match cli.command {
        Commands::Inspect { input, json } => match processor.inspect_file(&input) {
            Ok(report) => {
                if json {
                    println!("{}", serde_json::to_string_pretty(&report).unwrap());
                } else {
                    println!("File:        {}", report.input_path.display());
                    println!("Dimensions:  {}x{}", report.width, report.height);
                    println!("Bayer:       {} ({}-bit)", report.bayer_pattern, report.sensor_bps);
                    println!("Camera:      {} {}", report.metadata.make, report.metadata.model);
                    println!("WB coeffs:   {:?}", report.metadata.wb_coeffs);
                    println!("Black level: {:?}", report.black_level);
                    println!("White level: {:?}", report.white_level);
                    println!(
                        "Dual ISO:    {} (phase={}, est_ev={:.2}, conf={:.3}, samples={})",
                        report.dual_iso.is_dual_iso,
                        report.dual_iso.phase,
                        report.dual_iso.estimated_ev,
                        report.dual_iso.confidence,
                        report.dual_iso.valid_sample_count
                    );
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("Error: {err}");
                ExitCode::FAILURE
            }
        },
        Commands::Process {
            input,
            output,
            opts,
            json,
        } => {
            let out_path = output.unwrap_or_else(|| default_output_path(&input));
            let cfg = opts.into_config();
            if let Err(err) = cfg.validate() {
                eprintln!("Error: {err}");
                return ExitCode::FAILURE;
            }
            match processor.process_file(&input, &out_path, &cfg) {
                Ok(report) => {
                    if json {
                        println!("{}", serde_json::to_string_pretty(&report).unwrap());
                    } else {
                        println!(
                            "Processed {} -> {} ({:?}, {}x{} -> {}x{}, {} ms)",
                            report.input_path.display(),
                            report.output_path.display(),
                            report.effective_mode,
                            report.input_width,
                            report.input_height,
                            report.output_width,
                            report.output_height,
                            report.elapsed_ms
                        );
                    }
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("Error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        Commands::Batch {
            input_dir,
            output_dir,
            recursive,
            jobs,
            opts,
            json,
        } => {
            let cfg = opts.into_config();
            if let Err(err) = cfg.validate() {
                eprintln!("Error: {err}");
                return ExitCode::FAILURE;
            }
            let max_depth = if recursive { usize::MAX } else { 1 };
            let files: Vec<PathBuf> = WalkDir::new(&input_dir)
                .max_depth(max_depth)
                .into_iter()
                .filter_map(|e| e.ok())
                .map(|e| e.into_path())
                .filter(|p| is_raw_file(p))
                .collect();

            let work = || {
                files
                    .par_iter()
                    .map(|input| {
                        let rel = input.strip_prefix(&input_dir).unwrap_or(input);
                        let stem = rel
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("output");
                        let rel_parent = rel.parent().unwrap_or_else(|| Path::new(""));
                        let out_path = output_dir.join(rel_parent).join(format!("{stem}.dng"));

                        match processor.process_file(input, &out_path, &cfg) {
                            Ok(report) => BatchItemResult {
                                input_path: input.clone(),
                                output_path: out_path,
                                ok: true,
                                report: Some(report),
                                error: None,
                            },
                            Err(err) => BatchItemResult {
                                input_path: input.clone(),
                                output_path: out_path,
                                ok: false,
                                report: None,
                                error: Some(err.to_string()),
                            },
                        }
                    })
                    .collect::<Vec<_>>()
            };

            let results = if let Some(n) = jobs {
                match rayon::ThreadPoolBuilder::new().num_threads(n.max(1)).build() {
                    Ok(pool) => pool.install(work),
                    Err(err) => {
                        eprintln!("Failed to build thread pool: {err}");
                        return ExitCode::FAILURE;
                    }
                }
            } else {
                work()
            };

            let succeeded = results.iter().filter(|r| r.ok).count();
            let failed = results.len() - succeeded;
            let summary = BatchSummary {
                total: results.len(),
                succeeded,
                failed,
                results,
            };

            if json {
                println!("{}", serde_json::to_string_pretty(&summary).unwrap());
            } else {
                for r in &summary.results {
                    if let Some(ref rep) = r.report {
                        println!(
                            "[OK] {} -> {} ({:?}, {} ms)",
                            r.input_path.display(),
                            r.output_path.display(),
                            rep.effective_mode,
                            rep.elapsed_ms
                        );
                    } else if let Some(ref err) = r.error {
                        eprintln!("[ERR] {}: {err}", r.input_path.display());
                    }
                }
                println!(
                    "Batch finished: {} succeeded, {} failed (total {})",
                    summary.succeeded, summary.failed, summary.total
                );
            }

            if summary.failed == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
    }
}
