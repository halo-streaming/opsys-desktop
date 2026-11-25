use crate::app::Screen;
use crate::models::{StreamVisibility, UiCommand};
use crate::ui::{render_chat_sidebar, render_multi_track_player};
use eframe::egui;
use std::sync::mpsc::Sender;

pub fn render_setup(ctx: &egui::Context, screen: &mut Screen, cmd_tx: &Sender<UiCommand>) {
    let mut go_home = false;

    if let Screen::StreamerSetup {
        visibility,
        available_devices,
    } = screen
    {
        egui::CentralPanel::default().show(ctx, |ui| {
            if ui.button("← Retour").clicked() {
                go_home = true;
            }

            ui.vertical_centered(|ui| {
                ui.add_space(30.0);
                ui.heading("Configurer votre stream");
                ui.add_space(20.0);

                ui.horizontal(|ui| {
                    ui.label("Visibilité :");
                    ui.radio_value(visibility, StreamVisibility::Private, "Privé");
                    ui.radio_value(visibility, StreamVisibility::Public, "Public");
                });

                ui.add_space(15.0);
                ui.label("Périphériques / sources à diffuser (1 track par source) :");
                for (name, enabled) in available_devices.iter_mut() {
                    ui.checkbox(enabled, name.as_str());
                }

                ui.add_space(25.0);
                let selected: Vec<String> = available_devices
                    .iter()
                    .filter(|(_, enabled)| *enabled)
                    .map(|(name, _)| name.clone())
                    .collect();

                if ui
                    .add_enabled(
                        !selected.is_empty(),
                        egui::Button::new("▶ Commencer le stream").min_size(egui::vec2(220.0, 44.0)),
                    )
                    .clicked()
                {
                    let _ = cmd_tx.send(UiCommand::StartStream {
                        visibility: visibility.clone(),
                        selected_devices: selected,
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
    let mut stop = false;

    if let Screen::StreamerLive {
        visibility,
        ticket,
        selected_track,
        tracks,
        textures,
        chat,
        chat_draft,
    } = screen
    {
        egui::TopBottomPanel::top("streamer_top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let badge = match visibility {
                    StreamVisibility::Private => "🔒 Stream Privé",
                    StreamVisibility::Public => "🌍 Stream Public",
                };
                ui.heading(badge);
                ui.separator();
                ui.label("Ticket OOB :");
                ui.monospace(ticket.as_str());
                if ui.button("📋 Copier le ticket").clicked() {
                    ctx.copy_text(ticket.clone());
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("⏹ Arrêter le stream").clicked() {
                        stop = true;
                    }
                });
            });
        });

        egui::SidePanel::right("streamer_chat")
            .min_width(280.0)
            .show(ctx, |ui| {
                render_chat_sidebar(ui, chat, chat_draft, cmd_tx);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            render_multi_track_player(ui, selected_track, tracks, textures);
        });
    }

    if stop {
        let _ = cmd_tx.send(UiCommand::Disconnect);
        *screen = Screen::Home;
    }
}