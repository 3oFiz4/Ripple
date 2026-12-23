#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod code_themes;
mod components;
mod config;
mod state;
mod theme;

use app::RippleApp;
use eframe::egui;
use theme::ResponsiveMetrics;

fn main() -> eframe::Result<()> {
    let viewport = egui::ViewportBuilder::default()
        .with_title("Ripple v1.1")
        .with_inner_size([ResponsiveMetrics::BASE_WIDTH, ResponsiveMetrics::BASE_HEIGHT])
        .with_min_inner_size([480.0, 320.0])
        .with_decorations(false)
        .with_resizable(true);

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Ripple v1.1",
        options,
        Box::new(|cc| Ok(Box::new(RippleApp::new(cc)))),
    )
}
