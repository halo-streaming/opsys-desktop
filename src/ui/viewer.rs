use crate::app::Screen;
use crate::models::UiCommand;
use crate::ui::{render_chat_sidebar, render_multi_track_player};
use eframe::egui;
use std::sync::mpsc::Sender;

pub fn render_setup(ctx: &egui::Context, screen: &mut Screen, cmd_tx: &Sender<UiCommand>) {
    let mut go_home = false;

    if let Screen::ViewerSetup {
        ticket_input,
        viewer_name_hint,
        connecting,
        error_popup,
    } = screen
    {
        // Fenêtre modale si le ticket est invalide ou que la connexion IP:port échoue
        if let Some(err_msg) = error_popup.clone() {
            egui::Window::new("Échec de la connexion")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(&err_msg);
                    ui.add_space(10.0);
                    if ui.button("Fermer").clicked() {
                        *error_popup = None;
                    }
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if ui.button("← Retour").clicked() {
                go_home = true;
            }

            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.heading("Rejoindre un stream");
                ui.add_space(20.0);

                ui.label("Ticket d'accès :");
                ui.add_sized(
                    [360.0, 30.0],
                    egui::TextEdit::singleline(ticket_input).hint_text("Collez votre ticket ici..."),
                );

                ui.add_space(12.0);
                ui.label("Identifiant / Pseudo (indicatif pour le moment) :");
                ui.add_sized(
                    [360.0, 30.0],
                    egui::TextEdit::singleline(viewer_name_hint)
                        .hint_text("Ex: Jean (vérification cryptographique à venir)"),
                );

                ui.add_space(20.0);
                let btn_label = if *connecting {
                    "Connexion en cours..."
                } else {
                    "Rejoindre le stream"
                };

                if ui
                    .add_enabled(
                        !*connecting,
                        egui::Button::new(btn_label).min_size(egui::vec2(220.0, 42.0)),
                    )
                    .clicked()
                {
                    *connecting = true;
                    let _ = cmd_tx.send(UiCommand::ConnectWithTicket {
                        ticket: ticket_input.trim().to_string(),
                        viewer_name_hint: viewer_name_hint.trim().to_string(),
                    });
                }
            });
        });
    }

    if go_home {
        *screen = Screen::Home;
    }
}

pub fn render_live(ctx: &egui::Context, screen: &mut Screen, cmd_tx: &Sender<UiCommand>) {
    let mut leave = false;

    if let Screen::ViewerLive {
        selected_track,
        tracks,
        textures,
        chat,
        chat_draft,
    } = screen
    {
        egui::TopBottomPanel::top("viewer_top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔴 En direct");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Quitter le stream").clicked() {
                        leave = true;
                    }
                });
            });
        });

        egui::SidePanel::right("viewer_chat")
            .min_width(280.0)
            .show(ctx, |ui| {
                render_chat_sidebar(ui, chat, chat_draft, cmd_tx);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            render_multi_track_player(ui, selected_track, tracks, textures);
        });
    }

    if leave {
        let _ = cmd_tx.send(UiCommand::Disconnect);
        *screen = Screen::Home;
    }
}