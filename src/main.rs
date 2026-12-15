#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod font;
mod localize;
mod utils;

use app::MangaReader;

fn main() -> eframe::Result<()> {
    let icon_data = include_bytes!("assets/icon256.ico");

    let icon = image::load_from_memory(icon_data)
        .expect("Failed to load embedded icon")
        .to_rgba8();
    let (width, height) = icon.dimensions();

    // args[1] is the file path.
    let args: Vec<String> = std::env::args().collect();
    let initial_path = args.get(1).map(std::path::PathBuf::from);

    let config = MangaReader::load_settings();
    let mut viewport =
        egui::ViewportBuilder::default().with_maximized(config.window_maximized.unwrap_or(true));
    if let Some(size) = config.window_size {
        viewport = viewport.with_inner_size(size);
    }
    if let Some(position) = config.window_position {
        viewport = viewport.with_position(position);
    }
    let native_options = eframe::NativeOptions {
        viewport: viewport
            .with_decorations(true)
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: icon.into_raw(),
                width,
                height,
            })),
        ..Default::default()
    };

    eframe::run_native(
        "Rust Manga Reader for Windows - Productivity",
        native_options,
        Box::new(|cc| Ok(Box::new(MangaReader::new(cc, config, initial_path)))),
    )
}
