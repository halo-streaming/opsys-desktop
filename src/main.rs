mod app;
mod models;
mod protocol_bridge;
mod ui;

use app::HaloApp;
use eframe::egui;
use std::sync::mpsc;
use tokio::sync::watch;

fn main() -> eframe::Result<()> {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (event_tx, event_rx) = mpsc::channel();
    let (frame_tx, frame_rx) = watch::channel(None);

    protocol_bridge::spawn_backend_worker(cmd_rx, event_tx, frame_tx);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0])
            .with_min_inner_size([420.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Opsys",
        options,
        Box::new(|cc| {
            ui::theme::apply_opsys_theme(&cc.egui_ctx);
            Ok(Box::new(HaloApp::new(cmd_tx, event_rx, frame_rx)))
        }),
    )
}
