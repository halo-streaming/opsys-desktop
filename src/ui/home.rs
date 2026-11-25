use crate::app::Screen;
use crate::models::StreamVisibility;
use eframe::egui;

pub fn render(ctx: &egui::Context) -> Option<Screen> {
    let mut next_screen = None;

    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            ui.heading("OPSYS — Streaming P2P");
            ui.add_space(10.0);
            ui.label("Choisissez votre rôle pour démarrer :");
            ui.add_space(30.0);

            if ui
                .add_sized([240.0, 50.0], egui::Button::new("👀 Je suis Viewer"))
                .clicked()
            {
                next_screen = Some(Screen::ViewerSetup {
                    ticket_input: String::new(),
                    viewer_name_hint: String::new(),
                    connecting: false,
                    error_popup: None,
                });
            }

            ui.add_space(15.0);

            if ui
                .add_sized([240.0, 50.0], egui::Button::new("🎥 Je suis Streamer"))
                .clicked()
            {
                next_screen = Some(Screen::StreamerSetup {
                    visibility: StreamVisibility::Private,
                    available_devices: vec![
                        ("Caméra principale".into(), true),
                        ("Partage d'écran".into(), false),
                        ("Fichier vidéo".into(), false),
                    ],
                });
            }
        });
    });

    next_screen
}