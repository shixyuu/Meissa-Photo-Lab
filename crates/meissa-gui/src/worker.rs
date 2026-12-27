//! Background worker thread for RAW decoding, preview rendering, and Linear DNG export.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

use egui::Context;
use meissa_core::{
    compute_histogram, detect_dual_iso, load_raw_file, quick_bayer_preview, render_srgb_preview,
    BayerFrame, InspectReport, ProcessConfig, Processor, RgbHistogram, SrgbPreview,
};
use walkdir::WalkDir;

use crate::demo::generate_demo_raws;
use crate::state::{PhotoEntry, ProcessSummary};

const RAW_EXTENSIONS: &[&str] = &[
    "cr2", "cr3", "dng", "nef", "arw", "raf", "orf", "rw2", "pef", "srw", "iiq", "3fr",
];

pub const PREVIEW_MAX_DIM: usize = 1600;
const BEFORE_MAX_DIM: usize = 1280;

pub enum WorkerCmd {
    ImportFiles(Vec<PathBuf>),
    ImportFolder(PathBuf),
    LoadDemo,
    RenderPreview {
        seq: u64,
        photo_id: u64,
        frame: Arc<BayerFrame>,
        config: ProcessConfig,
        preview_ev: f32,
    },
    ExportSingle {
        photo_id: u64,
        input_path: PathBuf,
        output_path: PathBuf,
        config: ProcessConfig,
    },
    ExportBatch {
        items: Vec<(u64, PathBuf, PathBuf)>,
        config: ProcessConfig,
    },
}

pub enum WorkerEvent {
    Imported(Box<PhotoEntry>),
    ImportDone { added: usize, errors: usize },
    PreviewReady {
        seq: u64,
        photo_id: u64,
        preview: SrgbPreview,
        histogram: Box<RgbHistogram>,
        summary: Box<ProcessSummary>,
    },
    PreviewFailed {
        seq: u64,
        photo_id: u64,
        error: String,
    },
    ExportStarted {
        photo_id: u64,
        done: usize,
        total: usize,
    },
    ExportFinished {
        photo_id: u64,
        filename: String,
        output_path: PathBuf,
        ok: bool,
        message: String,
        done: usize,
        total: usize,
    },
    Toast { message: String, is_error: bool },
}

pub struct WorkerHandle {
    pub tx: Sender<WorkerCmd>,
    pub rx: Receiver<WorkerEvent>,
}

impl WorkerHandle {
    pub fn spawn(ctx: Context) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<WorkerCmd>();
        let (ev_tx, ev_rx) = mpsc::channel::<WorkerEvent>();

        thread::Builder::new()
            .name("meissa-worker".to_string())
            .spawn(move || {
                let mut next_id = 1u64;
                let processor = Processor::new();

                while let Ok(cmd) = cmd_rx.recv() {
                    match cmd {
                        WorkerCmd::ImportFiles(paths) => {
                            handle_import(&paths, &mut next_id, &ev_tx, &ctx);
                        }
                        WorkerCmd::ImportFolder(dir) => {
                            let mut paths: Vec<PathBuf> = WalkDir::new(&dir)
                                .max_depth(2)
                                .into_iter()
                                .filter_map(|e| e.ok())
                                .map(|e| e.into_path())
                                .filter(|p| is_raw_file(p))
                                .collect();
                            paths.sort();
                            handle_import(&paths, &mut next_id, &ev_tx, &ctx);
                        }
                        WorkerCmd::LoadDemo => match generate_demo_raws() {
                            Ok(paths) => handle_import(&paths, &mut next_id, &ev_tx, &ctx),
                            Err(err) => {
                                let _ = ev_tx.send(WorkerEvent::Toast {
                                    message: format!("生成示例 RAW 失败: {err}"),
                                    is_error: true,
                                });
                                let _ = ev_tx.send(WorkerEvent::ImportDone {
                                    added: 0,
                                    errors: 1,
                                });
                                ctx.request_repaint();
                            }
                        },
                        WorkerCmd::RenderPreview {
                            seq,
                            photo_id,
                            frame,
                            config,
                            preview_ev,
                        } => {
                            let start = std::time::Instant::now();
                            match processor.process_frame_detailed(&frame, &config) {
                                Ok(res) => {
                                    let preview =
                                        render_srgb_preview(&res.image, Some(PREVIEW_MAX_DIM), preview_ev);
                                    let histogram = compute_histogram(&preview);
                                    let summary = ProcessSummary {
                                        effective_mode: res.effective_mode,
                                        output_width: res.image.width,
                                        output_height: res.image.height,
                                        dual_iso_detection: res.dual_iso_detection,
                                        dual_iso_calibration: res.dual_iso_calibration,
                                        denoise: res.denoise,
                                        lensfun: res.lensfun,
                                        elapsed_ms: start.elapsed().as_millis() as u64,
                                    };
                                    let _ = ev_tx.send(WorkerEvent::PreviewReady {
                                        seq,
                                        photo_id,
                                        preview,
                                        histogram: Box::new(histogram),
                                        summary: Box::new(summary),
                                    });
                                }
                                Err(err) => {
                                    let _ = ev_tx.send(WorkerEvent::PreviewFailed {
                                        seq,
                                        photo_id,
                                        error: err.to_string(),
                                    });
                                }
                            }
                            ctx.request_repaint();
                        }
                        WorkerCmd::ExportSingle {
                            photo_id,
                            input_path,
                            output_path,
                            config,
                        } => {
                            run_export_list(
                                &processor,
                                &[(photo_id, input_path, output_path)],
                                &config,
                                &ev_tx,
                                &ctx,
                            );
                        }
                        WorkerCmd::ExportBatch { items, config } => {
                            run_export_list(&processor, &items, &config, &ev_tx, &ctx);
                        }
                    }
                }
            })
            .expect("failed to spawn worker thread");

        Self {
            tx: cmd_tx,
            rx: ev_rx,
        }
    }
}

fn is_raw_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| RAW_EXTENSIONS.iter().any(|&r| e.eq_ignore_ascii_case(r)))
}

fn handle_import(paths: &[PathBuf], next_id: &mut u64, ev_tx: &Sender<WorkerEvent>, ctx: &Context) {
    let mut added = 0usize;
    let mut errors = 0usize;
    for path in paths {
        match load_photo_entry(*next_id, path) {
            Ok(entry) => {
                *next_id += 1;
                added += 1;
                let _ = ev_tx.send(WorkerEvent::Imported(Box::new(entry)));
                ctx.request_repaint();
            }
            Err(err) => {
                errors += 1;
                let _ = ev_tx.send(WorkerEvent::Toast {
                    message: format!("无法打开 {}: {err}", path.display()),
                    is_error: true,
                });
                ctx.request_repaint();
            }
        }
    }
    let _ = ev_tx.send(WorkerEvent::ImportDone { added, errors });
    ctx.request_repaint();
}

pub fn load_photo_entry(id: u64, path: &Path) -> meissa_core::Result<PhotoEntry> {
    let frame = load_raw_file(path)?;
    let dual_iso = detect_dual_iso(&frame);
    let inspect = InspectReport {
        input_path: path.to_path_buf(),
        width: frame.width,
        height: frame.height,
        bayer_pattern: frame.pattern.as_str().to_string(),
        sensor_bps: frame.sensor_bps,
        black_level: frame.black_level,
        white_level: frame.white_level,
        has_optical_black_by_phase: frame.optical_black_by_phase.is_some(),
        metadata: frame.metadata.clone(),
        dual_iso,
    };
    let before_preview = quick_bayer_preview(&frame, BEFORE_MAX_DIM, 0.0);
    let histogram = compute_histogram(&before_preview);
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown.raw")
        .to_string();

    Ok(PhotoEntry {
        id,
        path: path.to_path_buf(),
        filename,
        inspect,
        frame: Arc::new(frame),
        before_preview,
        after_preview: None,
        histogram,
        last_result: None,
        export_status: crate::state::ExportStatus::Idle,
    })
}

fn run_export_list(
    processor: &Processor,
    items: &[(u64, PathBuf, PathBuf)],
    config: &ProcessConfig,
    ev_tx: &Sender<WorkerEvent>,
    ctx: &Context,
) {
    let total = items.len();
    for (idx, (photo_id, input_path, output_path)) in items.iter().enumerate() {
        let filename = input_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("raw")
            .to_string();
        let _ = ev_tx.send(WorkerEvent::ExportStarted {
            photo_id: *photo_id,
            done: idx,
            total,
        });
        ctx.request_repaint();

        match processor.process_file(input_path, output_path, config) {
            Ok(rep) => {
                let _ = ev_tx.send(WorkerEvent::ExportFinished {
                    photo_id: *photo_id,
                    filename,
                    output_path: output_path.clone(),
                    ok: true,
                    message: format!(
                        "{:?} · {}×{} · {} ms",
                        rep.effective_mode, rep.output_width, rep.output_height, rep.elapsed_ms
                    ),
                    done: idx + 1,
                    total,
                });
            }
            Err(err) => {
                let _ = ev_tx.send(WorkerEvent::ExportFinished {
                    photo_id: *photo_id,
                    filename,
                    output_path: output_path.clone(),
                    ok: false,
                    message: err.to_string(),
                    done: idx + 1,
                    total,
                });
            }
        }
        ctx.request_repaint();
    }
}
