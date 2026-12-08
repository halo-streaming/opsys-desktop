use crate::app::Screen;
use crate::models::{StreamVisibility, UiCommand};
use crate::ui::system_discovery::pick_video_file_from_computer;
use crate::ui::theme;
use eframe::egui::{self, RichText};
use std::sync::mpsc::Sender;

pub fn render_setup(ctx: &egui::Context, screen: &mut Screen, cmd_tx: &Sender<UiCommand>) {
    let mut go_home = false;

    if let Screen::StreamerSetup {
        imported_video_path,
        ..
    } = screen
    {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG_APP))
            .show(ctx, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    if ui.button("← Retour").clicked() {
                        go_home = true;
                    }

                    let card_width = (ui.available_width() - 36.0).clamp(300.0, 620.0);

                    ui.vertical_centered(|ui| {
                        ui.add_space(24.0);
                        ui.allocate_ui(egui::vec2(card_width, 0.0), |ui| {
                            theme::card_frame().show(ui, |ui| {
                                theme::status_badge(ui, "STREAMER", theme::HALO_ORANGE);
                                ui.add_space(10.0);

                                ui.label(
                                    RichText::new("Diffuser une vidéo")
                                        .size(22.0)
                                        .strong()
                                        .color(theme::TEXT_PRIMARY),
                                );
                                ui.add_space(6.0);

                                ui.label(
                                    RichText::new(
                                        "HALO diffuse actuellement un fichier vidéo. \
                                         Choisissez une vidéo pour démarrer.",
                                    )
                                    .size(13.5)
                                    .color(theme::TEXT_MUTED),
                                );

                                ui.add_space(18.0);
                                ui.separator();
                                ui.add_space(14.0);

                                ui.horizontal_wrapped(|ui| {
                                    if ui.button("Choisir une vidéo…").clicked() {
                                        if let Some(path) = pick_video_file_from_computer() {
                                            *imported_video_path =
                                                Some(path);
                                        }
                                    }

                                    if imported_video_path.is_some()
                                        && ui.button("Retirer").clicked()
                                    {
                                        *imported_video_path = None;
                                    }
                                });

                                if let Some(path) = imported_video_path.as_deref() {
                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new(path)
                                            .monospace()
                                            .size(12.5)
                                            .color(theme::HALO_GLOW),
                                    );
                                } else {
                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new("Aucune vidéo sélectionnée.")
                                            .size(12.5)
                                            .color(theme::TEXT_MUTED),
                                    );
                                }

                                ui.add_space(18.0);
                                ui.label(
                                    RichText::new(
                                        "Le partage d’écran et la caméra ne sont \
                                         pas inclus dans cette première intégration.",
                                    )
                                    .size(12.5)
                                    .color(theme::TEXT_MUTED),
                                );

                                ui.add_space(18.0);

                                                                if ui
                                    .add_enabled(
                                        imported_video_path.is_some(),
                                        theme::primary_button(
                                            "Démarrer la diffusion",
                                            theme::HALO_ORANGE,
                                            egui::vec2(ui.available_width(), 44.0),
                                        ),
                                    )
                                    .clicked()
                                {
                                    if let Some(path) = imported_video_path.as_ref() {
                                        if let Err(error) = cmd_tx.send(UiCommand::StartStream {
                                            video_path: path.into(),
                                        }) {
                                            eprintln!(
                                                "Impossible d'envoyer la commande au backend : \
                                                 {error}"
                                            );
                                        }
                                    }
                                }
                            });
                        });
                    });
                });
            });
    }

    if go_home {
        *screen = Screen::Home;
    }
}

pub fn render_live(ctx: &egui::Context, screen: &mut Screen, cmd_tx: &Sender<UiCommand>) {
    let mut stop = false;
    let screen_rect = ctx.screen_rect();
    let is_wide = screen_rect.width() >= 820.0;

    if let Screen::StreamerLive {
        visibility,
        ticket,
        selected_track,
        tracks,
        textures,
        chat,
        chat_draft,
        ..
    } = screen
    {
        egui::TopBottomPanel::top("streamer_top").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                theme::status_badge(ui, "● DIFFUSION ACTIVE", theme::HALO_ORANGE);

                match visibility {
                    StreamVisibility::Private => {
                        theme::status_badge(ui, "TICKET REQUIS", theme::HALO_AMBER);
                    }
                    StreamVisibility::Public => {
                        theme::status_badge(ui, "TICKET REQUIS", theme::HALO_AMBER);
                    }
                }

                ui.add_space(8.0);
                ui.label(
                    RichText::new("Ticket HALO :")
                        .size(12.5)
                        .color(theme::TEXT_MUTED),
                );
                ui.monospace(
                    RichText::new(ticket.as_str())
                        .size(12.5)
                        .color(theme::HALO_GLOW),
                );

                if ui.small_button("Copier").clicked() {
                    ctx.copy_text(ticket.clone());
                }

                if ui
                    .add(theme::primary_button(
                        "Arrêter",
                        theme::DANGER,
                        egui::vec2(96.0, 32.0),
                    ))
                    .clicked()
                {
                    stop = true;
                }
            });
            ui.add_space(6.0);
        });

        if is_wide {
            let chat_w = (screen_rect.width() * 0.28).clamp(260.0, 340.0);
            egui::SidePanel::right("streamer_chat_side")
                .exact_width(chat_w)
                .show(ctx, |ui| {
                    crate::ui::render_chat_panel(ui, chat, chat_draft, cmd_tx);
                });
        } else {
            let chat_h = (screen_rect.height() * 0.34).clamp(170.0, 260.0);
            egui::TopBottomPanel::bottom("streamer_chat_bottom")
                .exact_height(chat_h)
                .show(ctx, |ui| {
                    crate::ui::render_chat_panel(ui, chat, chat_draft, cmd_tx);
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if tracks.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(32.0);
                    ui.label(
                        RichText::new("Connexion à l’aperçu local…")
                            .size(16.0)
                            .color(theme::TEXT_PRIMARY),
                    );
                });
            } else {
                crate::ui::render_multi_track_player(ui, selected_track, tracks, textures);
            }
        });
    }

    if stop {
        if let Err(error) = cmd_tx.send(UiCommand::Disconnect) {
            eprintln!("Impossible d'envoyer la commande d'arrêt : {error}");
        }
        *screen = Screen::Home;
    }
}
