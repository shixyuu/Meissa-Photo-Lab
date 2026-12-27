use std::path::PathBuf;

use meissa_gui::MeissaApp;

fn main() -> eframe::Result<()> {
    env_logger::init();

    let mut load_demo = false;
    let mut screenshot_path: Option<PathBuf> = None;
    let mut initial_paths: Vec<PathBuf> = Vec::new();

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => load_demo = true,
            "--screenshot" => {
                if let Some(p) = args.next() {
                    screenshot_path = Some(PathBuf::from(p));
                }
            }
            "--help" | "-h" => {
                println!("Usage: meissa-gui [--demo] [--screenshot <out.png>] [RAW files or folders...]");
                return Ok(());
            }
            other => initial_paths.push(PathBuf::from(other)),
        }
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Meissa Photo Lab")
            .with_inner_size([1340.0, 820.0])
            .with_min_inner_size([920.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Meissa Photo Lab",
        options,
        Box::new(move |cc| {
            Ok(Box::new(MeissaApp::new(
                cc,
                initial_paths,
                load_demo,
                screenshot_path,
            )))
        }),
    )
}
