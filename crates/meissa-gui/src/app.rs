//! Main `eframe::App` implementation wiring panels, keyboard shortcuts, textures, and worker thread.

use std::collections::HashMap;
use std::path::PathBuf;

use egui::{ColorImage, Context, Key, Modifiers, TextureHandle, TextureOptions, Ui};
use meissa_core::SrgbPreview;

use crate::panels::canvas::CanvasAction;
use crate::panels::left::LeftAction;
use crate::panels::right::RightAction;
use crate::panels::topbar::TopBarAction;
use crate::panels::{bottombar, canvas, filmstrip, left, right, strip, topbar};
use crate::state::{AppState, ExportLogEntry, ExportStatus, PhotoEntry, ViewMode, ZoomMode};
use crate::theme::{apply_theme, ThemeKind, Tokens};
use crate::worker::{WorkerCmd, WorkerEvent, WorkerHandle};

/// Meissa Photo Lab desktop application.
pub struct MeissaApp {
    pub state: AppState,
    worker: Option<WorkerHandle>,
    thumbs: HashMap<u64, TextureHandle>,
    before_tex: Option<(u64, TextureHandle)>,
    after_tex: Option<(u64, TextureHandle)>,
    last_theme: Option<ThemeKind>,
    screenshot_path: Option<PathBuf>,
    screenshot_frames: u32,
    screenshot_requested: bool,
    pending_paths: Vec<PathBuf>,
    pending_demo: bool,
}

impl MeissaApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        initial_paths: Vec<PathBuf>,
        load_demo: bool,
        screenshot_path: Option<PathBuf>,
    ) -> Self {
        apply_theme(&cc.egui_ctx, ThemeKind::Charcoal);
        let worker = WorkerHandle::spawn(cc.egui_ctx.clone());
        Self {
            state: AppState::default(),
            worker: Some(worker),
            thumbs: HashMap::new(),
            before_tex: None,
            after_tex: None,
            last_theme: Some(ThemeKind::Charcoal),
            screenshot_path,
            screenshot_frames: 0,
            screenshot_requested: false,
            pending_paths: initial_paths,
            pending_demo: load_demo,
        }
    }

    /// Creates a headless instance with no background thread (for unit & UI frame tests).
    pub fn new_headless(ctx: &Context) -> Self {
        apply_theme(ctx, ThemeKind::Charcoal);
        Self {
            state: AppState::default(),
            worker: None,
            thumbs: HashMap::new(),
            before_tex: None,
            after_tex: None,
            last_theme: Some(ThemeKind::Charcoal),
            screenshot_path: None,
            screenshot_frames: 0,
            screenshot_requested: false,
            pending_paths: Vec::new(),
            pending_demo: false,
        }
    }

    /// Registers a decoded [`PhotoEntry`] and uploads its thumbnail texture.
    pub fn insert_photo_entry(&mut self, ctx: &Context, entry: PhotoEntry) {
        let id = entry.id;
        if let Some(parent) = entry.path.parent() {
            self.state.folders.insert(parent.to_path_buf());
        }
        let thumb_tex = upload_texture(
            ctx,
            format!("thumb_{id}"),
            &entry.before_preview,
            TextureOptions::LINEAR,
        );
        self.thumbs.insert(id, thumb_tex);
        self.state.photos.push(entry);
        if self.state.selected_id.is_none() {
            self.state.selected_id = Some(id);
            self.sync_active_textures(ctx);
            self.request_preview_render();
        }
    }

    pub fn select_photo(&mut self, ctx: &Context, id: u64) {
        if self.state.selected_id != Some(id) {
            self.state.selected_id = Some(id);
            self.state.pan = egui::Vec2::ZERO;
            self.sync_active_textures(ctx);
            self.request_preview_render();
        }
    }

    pub fn request_preview_render(&mut self) {
        let Some((photo_id, frame)) = self
            .state
            .selected_photo()
            .map(|p| (p.id, p.frame.clone()))
        else {
            return;
        };
        if self.worker.is_none() {
            return;
        }
        self.state.preview_seq += 1;
        let seq = self.state.preview_seq;
        let config = self.state.pipeline.build_process_config();
        if let Err(err) = config.validate() {
            self.state.set_toast(err.to_string(), true);
            return;
        }
        self.state.preview_busy = true;
        if let Some(ref worker) = self.worker {
            let _ = worker.tx.send(WorkerCmd::RenderPreview {
                seq,
                photo_id,
                frame,
                config,
                preview_ev: self.state.preview_ev,
            });
        }
    }

    fn sync_active_textures(&mut self, ctx: &Context) {
        let tex_opts = match self.state.zoom {
            ZoomMode::Percent(p) if p >= 199.0 => TextureOptions::NEAREST,
            _ => TextureOptions::LINEAR,
        };
        let Some(photo) = self.state.selected_photo() else {
            self.before_tex = None;
            self.after_tex = None;
            return;
        };
        let id = photo.id;
        let before = upload_texture(ctx, format!("before_{id}"), &photo.before_preview, tex_opts);
        self.before_tex = Some((id, before));

        if let Some(ref after_img) = photo.after_preview {
            let after = upload_texture(ctx, format!("after_{id}"), after_img, tex_opts);
            self.after_tex = Some((id, after));
        } else {
            self.after_tex = None;
        }
    }

    fn poll_worker(&mut self, ctx: &Context) {
        let mut events = Vec::new();
        if let Some(ref worker) = self.worker {
            while let Ok(ev) = worker.rx.try_recv() {
                events.push(ev);
            }
        }

        for ev in events {
            match ev {
                WorkerEvent::Imported(entry) => {
                    self.insert_photo_entry(ctx, *entry);
                }
                WorkerEvent::ImportDone { added, errors } => {
                    self.state.import_busy = false;
                    if added > 0 {
                        let msg = if errors > 0 {
                            format!("Imported {added} RAWs ({errors} failed)")
                        } else {
                            format!("Imported {added} RAWs")
                        };
                        self.state.set_toast(msg, errors > 0);
                    }
                }
                WorkerEvent::PreviewReady {
                    seq,
                    photo_id,
                    preview,
                    histogram,
                    summary,
                } => {
                    if seq == self.state.preview_seq {
                        self.state.preview_busy = false;
                    }
                    let is_selected = self.state.selected_id == Some(photo_id);
                    let tex_opts = match self.state.zoom {
                        ZoomMode::Percent(p) if p >= 199.0 => TextureOptions::NEAREST,
                        _ => TextureOptions::LINEAR,
                    };
                    if let Some(photo) = self.state.photos.iter_mut().find(|p| p.id == photo_id) {
                        if is_selected {
                            let tex = upload_texture(
                                ctx,
                                format!("after_{photo_id}"),
                                &preview,
                                tex_opts,
                            );
                            self.after_tex = Some((photo_id, tex));
                        }
                        photo.after_preview = Some(preview);
                        photo.histogram = *histogram;
                        photo.last_result = Some(*summary);
                    }
                }
                WorkerEvent::PreviewFailed { seq, photo_id: _, error } => {
                    if seq == self.state.preview_seq {
                        self.state.preview_busy = false;
                    }
                    self.state.set_toast(format!("Preview failed: {error}"), true);
                }
                WorkerEvent::ExportStarted { photo_id, done, total } => {
                    self.state.export_busy = true;
                    self.state.export_progress = (done, total);
                    if let Some(p) = self.state.photos.iter_mut().find(|p| p.id == photo_id) {
                        p.export_status = ExportStatus::Exporting;
                    }
                }
                WorkerEvent::ExportFinished {
                    photo_id,
                    filename,
                    output_path,
                    ok,
                    message,
                    done,
                    total,
                } => {
                    self.state.export_progress = (done, total);
                    if done >= total {
                        self.state.export_busy = false;
                    }
                    if let Some(p) = self.state.photos.iter_mut().find(|p| p.id == photo_id) {
                        p.export_status = if ok {
                            ExportStatus::Done(output_path.clone())
                        } else {
                            ExportStatus::Failed(message.clone())
                        };
                    }
                    self.state.export_log.push(ExportLogEntry {
                        filename: filename.clone(),
                        output_path,
                        ok,
                        message: message.clone(),
                    });
                    if done >= total {
                        self.state.set_toast(
                            format!("Export finished: {done}/{total} ({filename})"),
                            !ok,
                        );
                    }
                }
                WorkerEvent::Toast { message, is_error } => {
                    self.state.set_toast(message, is_error);
                }
            }
        }
    }

    fn dispatch_startup_jobs(&mut self) {
        let Some(ref worker) = self.worker else {
            return;
        };
        if self.pending_demo {
            self.pending_demo = false;
            self.state.import_busy = true;
            let _ = worker.tx.send(WorkerCmd::LoadDemo);
        }
        if !self.pending_paths.is_empty() {
            let paths = std::mem::take(&mut self.pending_paths);
            let mut files = Vec::new();
            for p in paths {
                if p.is_dir() {
                    self.state.import_busy = true;
                    let _ = worker.tx.send(WorkerCmd::ImportFolder(p));
                } else {
                    files.push(p);
                }
            }
            if !files.is_empty() {
                self.state.import_busy = true;
                let _ = worker.tx.send(WorkerCmd::ImportFiles(files));
            }
        }
    }

    fn trigger_open_files(&mut self) {
        if let Some(files) = rfd::FileDialog::new()
            .set_title("Open RAW files")
            .add_filter(
                "RAW Images",
                &["dng", "cr2", "cr3", "nef", "arw", "raf", "orf", "rw2", "pef", "srw", "iiq", "3fr"],
            )
            .pick_files()
        {
            if let Some(ref worker) = self.worker {
                self.state.import_busy = true;
                let _ = worker.tx.send(WorkerCmd::ImportFiles(files));
            }
        }
    }

    fn trigger_open_folder(&mut self) {
        if let Some(dir) = rfd::FileDialog::new()
            .set_title("Open RAW folder")
            .pick_folder()
        {
            if let Some(ref worker) = self.worker {
                self.state.import_busy = true;
                let _ = worker.tx.send(WorkerCmd::ImportFolder(dir));
            }
        }
    }

    fn trigger_load_demo(&mut self) {
        if let Some(ref worker) = self.worker {
            self.state.import_busy = true;
            let _ = worker.tx.send(WorkerCmd::LoadDemo);
        }
    }

    fn trigger_export_current(&mut self) {
        let Some(ref worker) = self.worker else {
            return;
        };
        let Some(photo) = self.state.selected_photo() else {
            return;
        };
        let config = self.state.pipeline.build_process_config();
        if let Err(err) = config.validate() {
            self.state.set_toast(err.to_string(), true);
            return;
        }
        let output_path = self.state.output_path_for(&photo.path);
        let photo_id = photo.id;
        let input_path = photo.path.clone();
        self.state.export_busy = true;
        self.state.export_progress = (0, 1);
        if let Some(p) = self.state.photos.iter_mut().find(|p| p.id == photo_id) {
            p.export_status = ExportStatus::Queued;
        }
        let _ = worker.tx.send(WorkerCmd::ExportSingle {
            photo_id,
            input_path,
            output_path,
            config,
        });
    }

    fn trigger_export_batch(&mut self) {
        let Some(ref worker) = self.worker else {
            return;
        };
        if self.state.photos.is_empty() {
            return;
        }
        let config = self.state.pipeline.build_process_config();
        if let Err(err) = config.validate() {
            self.state.set_toast(err.to_string(), true);
            return;
        }
        let items: Vec<(u64, PathBuf, PathBuf)> = self
            .state
            .photos
            .iter()
            .map(|p| (p.id, p.path.clone(), self.state.output_path_for(&p.path)))
            .collect();
        for p in &mut self.state.photos {
            p.export_status = ExportStatus::Queued;
        }
        self.state.export_busy = true;
        self.state.export_progress = (0, items.len());
        self.state.right_tab = crate::state::RightTab::Queue;
        self.state.show_right_panel = true;
        let _ = worker.tx.send(WorkerCmd::ExportBatch { items, config });
    }

    fn handle_shortcuts_and_drops(&mut self, ctx: &Context) {
        // Drag-and-drop RAW files into the window
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        });
        if !dropped.is_empty() {
            self.pending_paths.extend(dropped);
            self.dispatch_startup_jobs();
        }

        // Ignore single-key shortcuts while typing inside a TextEdit
        if ctx.egui_wants_keyboard_input() {
            return;
        }

        let (g, d, y, bs, f6, f7, f8, ctrl_e, left_k, right_k) = ctx.input(|i| {
            (
                i.key_pressed(Key::G),
                i.key_pressed(Key::D),
                i.key_pressed(Key::Y),
                i.key_pressed(Key::Backslash),
                i.key_pressed(Key::F6),
                i.key_pressed(Key::F7),
                i.key_pressed(Key::F8),
                i.modifiers.matches_logically(Modifiers::COMMAND) && i.key_pressed(Key::E),
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight),
            )
        });

        if g {
            self.state.view_mode = ViewMode::Grid;
        }
        if d {
            self.state.view_mode = ViewMode::Loupe;
            self.state.show_before_only = false;
        }
        if y {
            self.state.view_mode = if self.state.view_mode == ViewMode::Split {
                ViewMode::Loupe
            } else {
                ViewMode::Split
            };
            self.state.show_before_only = false;
        }
        if bs {
            self.state.show_before_only = !self.state.show_before_only;
        }
        if f6 {
            self.state.show_filmstrip = !self.state.show_filmstrip;
        }
        if f7 {
            self.state.show_left_panel = !self.state.show_left_panel;
        }
        if f8 {
            self.state.show_right_panel = !self.state.show_right_panel;
        }
        if ctrl_e && self.state.selected_photo().is_some() && !self.state.export_busy {
            self.trigger_export_current();
        }
        if left_k || right_k {
            let indices = self.state.filtered_photo_indices();
            if !indices.is_empty() {
                let cur_pos = self.state.selected_id.and_then(|id| {
                    indices.iter().position(|&i| self.state.photos[i].id == id)
                });
                let next_pos = match cur_pos {
                    Some(p) if right_k => (p + 1).min(indices.len() - 1),
                    Some(p) if left_k => p.saturating_sub(1),
                    _ => 0,
                };
                let next_id = self.state.photos[indices[next_pos]].id;
                self.select_photo(ctx, next_id);
            }
        }
    }

    fn handle_screenshot_hook(&mut self, ctx: &Context) {
        let Some(ref path) = self.screenshot_path else {
            return;
        };
        let ready = !self.state.import_busy && !self.state.preview_busy;
        if ready && (!self.pending_demo && self.pending_paths.is_empty()) {
            self.screenshot_frames += 1;
            if self.screenshot_frames >= 8 && !self.screenshot_requested {
                self.screenshot_requested = true;
                let out_path = path.clone();
                let ctx_close = ctx.clone();
                ctx.request_screenshot(move |img| {
                    let [w, h] = img.resolution();
                    let mut rgba = Vec::with_capacity(w * h * 4);
                    for p in img.pixels() {
                        rgba.extend_from_slice(&p.to_array());
                    }
                    if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
                        if let Err(err) = buf.save(&out_path) {
                            log::error!("failed to save screenshot to {}: {err}", out_path.display());
                        }
                    }
                    ctx_close.send_viewport_cmd(egui::ViewportCommand::Close);
                });
            }
        }
        ctx.request_repaint();
    }

    /// Renders a single complete UI frame inside `ui` (shared by `eframe::App::ui` and headless tests).
    pub fn render_ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if self.last_theme != Some(self.state.theme) {
            apply_theme(&ctx, self.state.theme);
            self.last_theme = Some(self.state.theme);
        }

        let t = Tokens::for_kind(self.state.theme);
        self.handle_shortcuts_and_drops(&ctx);

        // Panel layout order matches LightCraft: Top -> Bottom -> Filmstrip -> Left -> Right Strip -> Right Panel -> Central Canvas
        if let Some(act) = topbar::show(ui, &mut self.state, &t) {
            match act {
                TopBarAction::OpenFiles => self.trigger_open_files(),
                TopBarAction::OpenFolder => self.trigger_open_folder(),
                TopBarAction::LoadDemo => self.trigger_load_demo(),
                TopBarAction::ExportCurrent => self.trigger_export_current(),
            }
        }

        if bottombar::show(ui, &mut self.state, &t) {
            self.request_preview_render();
        }

        if let Some(id) = filmstrip::show(ui, &mut self.state, &self.thumbs, &t) {
            self.select_photo(&ctx, id);
        }

        if let Some(act) = left::show(ui, &mut self.state, &t) {
            match act {
                LeftAction::PickOutputDir => {
                    if let Some(dir) = rfd::FileDialog::new()
                        .set_title("Choose output directory")
                        .pick_folder()
                    {
                        self.state.output_dir = Some(dir);
                    }
                }
                LeftAction::ClearOutputDir => {
                    self.state.output_dir = None;
                }
            }
        }

        strip::show(ui, &mut self.state, &t);

        for act in right::show(ui, &mut self.state, &t) {
            match act {
                RightAction::PipelineChanged => self.request_preview_render(),
                RightAction::ExportCurrent => self.trigger_export_current(),
                RightAction::ExportBatch => self.trigger_export_batch(),
                RightAction::PickLensfunDb => {
                    if let Some(file) = rfd::FileDialog::new()
                        .set_title("Choose Lensfun XML database")
                        .add_filter("Lensfun XML", &["xml"])
                        .pick_file()
                    {
                        self.state.pipeline.lensfun_db_path = Some(file);
                        self.request_preview_render();
                    }
                }
                #[cfg(feature = "onnx")]
                RightAction::PickOnnxModel => {
                    if let Some(file) = rfd::FileDialog::new()
                        .set_title("Choose ONNX RAW model")
                        .add_filter("ONNX Model", &["onnx"])
                        .pick_file()
                    {
                        self.state.pipeline.onnx_model_path = Some(file);
                        self.request_preview_render();
                    }
                }
            }
        }

        let before_ref = self.before_tex.as_ref().map(|(_, tex)| tex);
        let after_ref = self.after_tex.as_ref().map(|(_, tex)| tex);
        if let Some(act) = canvas::show(ui, &mut self.state, &self.thumbs, before_ref, after_ref, &t) {
            match act {
                CanvasAction::OpenFiles => self.trigger_open_files(),
                CanvasAction::OpenFolder => self.trigger_open_folder(),
                CanvasAction::LoadDemo => self.trigger_load_demo(),
                CanvasAction::SelectPhoto { id, open_loupe } => {
                    self.select_photo(&ctx, id);
                    if open_loupe {
                        self.state.view_mode = ViewMode::Loupe;
                    }
                }
            }
        }

        self.handle_screenshot_hook(&ctx);
    }
}

impl eframe::App for MeissaApp {
    fn logic(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.dispatch_startup_jobs();
        self.poll_worker(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.render_ui(ui);
    }
}

fn upload_texture(
    ctx: &Context,
    name: String,
    preview: &SrgbPreview,
    opts: TextureOptions,
) -> TextureHandle {
    let img = ColorImage::from_rgba_unmultiplied([preview.width, preview.height], &preview.rgba);
    ctx.load_texture(name, img, opts)
}
