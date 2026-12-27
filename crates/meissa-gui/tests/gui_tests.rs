use egui::{Context, RawInput, Rect, pos2, vec2};
use meissa_core::{ProcessingMode, Processor, compute_histogram, render_srgb_preview};
use meissa_gui::demo::generate_demo_raws;
use meissa_gui::worker::load_photo_entry;
use meissa_gui::{MeissaApp, PipelineSelection, RightTab, ThemeKind, UiPipelineMode, ViewMode};

#[test]
fn pipeline_selection_strictly_enforces_dual_iso_superpixel_exclusion() {
    let mut sel = PipelineSelection::default();
    assert_eq!(sel.mode, UiPipelineMode::Auto);
    assert!(sel.build_process_config().validate().is_ok());

    // Turn on Dual ISO with overrides, then switch to Super Pixel -> Dual ISO must be cleared.
    assert!(sel.set_dual_iso_enabled(true).is_none());
    sel.dual_force = true;
    sel.dual_phase_override = Some(2);
    sel.dual_ev_override = Some(3.0);
    assert!(sel.is_dual_iso_active());
    assert!(!sel.is_super_pixel_active());
    let dual_cfg = sel.build_process_config();
    assert_eq!(dual_cfg.mode, ProcessingMode::DualIsoFullRes);
    assert!(dual_cfg.validate().is_ok());

    // Enabling Super Pixel automatically disables Dual ISO and emits user notice.
    let notice = sel.set_super_pixel_enabled(true);
    assert!(notice.is_some());
    assert!(sel.is_super_pixel_active());
    assert!(!sel.is_dual_iso_active());
    assert!(!sel.dual_force);
    assert!(sel.dual_phase_override.is_none());
    assert!(sel.dual_ev_override.is_none());
    let sp_cfg = sel.build_process_config();
    assert_eq!(sp_cfg.mode, ProcessingMode::SuperPixel);
    assert!(sp_cfg.validate().is_ok());

    // Enabling Dual ISO from Super Pixel automatically disables Super Pixel.
    let notice2 = sel.set_dual_iso_enabled(true);
    assert!(notice2.is_some());
    assert!(sel.is_dual_iso_active());
    assert!(!sel.is_super_pixel_active());
    sel.dual_iso_denoise = true;
    let dn_dual_cfg = sel.build_process_config();
    assert_eq!(dn_dual_cfg.mode, ProcessingMode::DualIsoDenoise);
    assert!(dn_dual_cfg.validate().is_ok());

    // Even if someone manually mutates dual_force while in SuperPixel, build_process_config sanitizes it.
    sel.mode = UiPipelineMode::SuperPixel;
    sel.dual_force = true;
    let sanitized = sel.build_process_config();
    assert!(!sanitized.dual_iso.force);
    assert!(sanitized.validate().is_ok());
}

#[test]
fn demo_raws_decode_preview_and_histogram_work() {
    let paths = generate_demo_raws().expect("demo RAW generation failed");
    assert_eq!(paths.len(), 3);

    let entry_dual = load_photo_entry(2, &paths[1]).expect("load dual iso demo failed");
    assert!(entry_dual.is_dual_iso_detected());
    assert!(entry_dual.before_preview.width > 0);
    assert!(entry_dual.histogram.max_count > 1);

    let processor = Processor::new();
    let cfg = PipelineSelection::default().build_process_config();
    let res = processor
        .process_frame_detailed(&entry_dual.frame, &cfg)
        .expect("auto dual iso process failed");
    assert_eq!(res.effective_mode, ProcessingMode::DualIsoFullRes);
    let preview = render_srgb_preview(&res.image, Some(400), 0.0);
    let hist = compute_histogram(&preview);
    assert!(hist.max_count > 1);
}

#[test]
fn headless_egui_renders_all_views_tabs_and_themes() {
    let ctx = Context::default();
    let mut app = MeissaApp::new_headless(&ctx);
    let screen = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        ..Default::default()
    };

    // 1. Empty state renders cleanly.
    let mut out_empty = ctx.run_ui(screen.clone(), |ui| app.render_ui(ui));
    assert!(!out_empty.shapes.is_empty());
    out_empty.textures_delta.clear();

    // 2. Load demo entries and sweep all view modes, right tabs, and themes.
    let paths = generate_demo_raws().unwrap();
    for (i, p) in paths.iter().enumerate() {
        let entry = load_photo_entry((i + 1) as u64, p).unwrap();
        app.insert_photo_entry(&ctx, entry);
    }

    for theme in ThemeKind::ALL {
        app.state.theme = theme;
        for view in [ViewMode::Grid, ViewMode::Loupe, ViewMode::Split] {
            app.state.view_mode = view;
            for tab in [RightTab::Preprocess, RightTab::Info, RightTab::Queue] {
                app.state.right_tab = tab;
                let mut out = ctx.run_ui(screen.clone(), |ui| app.render_ui(ui));
                assert!(!out.shapes.is_empty());
                out.textures_delta.clear();
            }
        }
    }
}
