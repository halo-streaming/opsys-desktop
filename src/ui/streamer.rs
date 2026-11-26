use crate::app::Screen;
use crate::models::{StreamVisibility, UiCommand};
use crate::ui::system_discovery::{
    discover_connected_devices, discover_share_sources, pick_video_file_from_computer,
    ShareSourceOption,
};
use crate::ui::{render_chat_panel, render_multi_track_player, theme};
use eframe::egui::{self, Margin, RichText, Rounding, Stroke};
use std::sync::mpsc::Sender;

pub fn render_setup(ctx: &egui::Context, screen: &mut Screen, cmd_tx: &Sender<UiCommand>) {
    let mut go_home = false;

    if let Screen::StreamerSetup {
        visibility,
        devices,
        share_enabled,
        share_sources,
        selected_share_idx,
        imported_video_path,
    } = screen
    {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG_APP))
            .show(ctx, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    if ui.button("← Retour").clicked() {
                        go_home = true;
                    }

                    let avail_w = ui.available_width();
                    let card_w = (avail_w - 36.0).clamp(320.0, 680.0);

                    ui.vertical_centered(|ui| {
                        ui.add_space(12.0);
                        ui.allocate_ui(egui::vec2(card_w, 0.0), |ui| {
                            theme::card_frame().show(ui, |ui| {
                                theme::status_badge(ui, "STREAMER", theme::HALO_ORANGE);
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new("Configurer votre stream")
                                        .size(22.0)
                                        .strong()
                                        .color(theme::TEXT_PRIMARY),
                                );
                                ui.add_space(14.0);

                                // Visibilité
                                ui.label(RichText::new("Visibilité").strong());
                                ui.add_space(4.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.radio_value(
                                        visibility,
                                        StreamVisibility::Private,
                                        "Privé (ticket requis)",
                                    );
                                    ui.radio_value(
                                        visibility,
                                        StreamVisibility::Public,
                                        "Public",
                                    );
                                });

                                ui.add_space(16.0);
                                ui.separator();
                                ui.add_space(12.0);

                                // 1. Périphériques détectés dynamiquement
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Périphériques détectés")
                                            .size(15.0)
                                            .strong()
                                            .color(theme::TEXT_PRIMARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("Actualiser").clicked() {
                                                *devices = discover_connected_devices();
                                            }
                                        },
                                    );
                                });
                                ui.add_space(6.0);

                                if devices.is_empty() {
                                    ui.label(
                                        RichText::new(
                                            "Aucune caméra ou microphone détecté sur le système.",
                                        )
                                        .size(12.5)
                                        .color(theme::TEXT_MUTED),
                                    );
                                } else {
                                    for dev in devices.iter_mut() {
                                        let row_bg = if dev.enabled && dev.connected {
                                            theme::HALO_ORANGE.linear_multiply(0.14)
                                        } else {
                                            theme::BG_ELEVATED
                                        };
                                        let row_stroke = if dev.enabled && dev.connected {
                                            Stroke::new(
                                                1.0_f32,
                                                theme::HALO_ORANGE.linear_multiply(0.6),
                                            )
                                        } else {
                                            Stroke::new(1.0_f32, theme::BORDER_SUBTLE)
                                        };

                                        egui::Frame::none()
                                            .fill(row_bg)
                                            .stroke(row_stroke)
                                            .rounding(Rounding::same(10.0))
                                            .inner_margin(Margin::symmetric(12.0, 8.0))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width());
                                                ui.horizontal(|ui| {
                                                    ui.add_enabled(
                                                        dev.connected,
                                                        egui::Checkbox::new(
                                                            &mut dev.enabled,
                                                            RichText::new(&dev.name).size(13.5),
                                                        ),
                                                    );
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            ui.label(
                                                                RichText::new(format!(
                                                                    "[{}]",
                                                                    dev.kind
                                                                ))
                                                                .size(11.5)
                                                                .color(theme::HALO_AMBER),
                                                            );
                                                        },
                                                    );
                                                });
                                            });
                                        ui.add_space(4.0);
                                    }
                                }

                                ui.add_space(16.0);
                                ui.separator();
                                ui.add_space(12.0);

                                // 2. Partage style Teams (écrans + fenêtres/apps ouvertes)
                                ui.horizontal(|ui| {
                                    ui.checkbox(
                                        share_enabled,
                                        RichText::new("Partage d'écran / application / fenêtre")
                                            .size(15.0)
                                            .strong()
                                            .color(theme::TEXT_PRIMARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("Actualiser fenêtres").clicked() {
                                                *share_sources = discover_share_sources();
                                                *selected_share_idx = 0;
                                            }
                                        },
                                    );
                                });
                                ui.add_space(6.0);

                                if share_sources.is_empty() {
                                    ui.label(
                                        RichText::new(
                                            "Aucun écran ou fenêtre détecté (vérifiez la session graphique / permissions).",
                                        )
                                        .size(12.5)
                                        .color(theme::TEXT_MUTED),
                                    );
                                } else {
                                    if *selected_share_idx >= share_sources.len() {
                                        *selected_share_idx = 0;
                                    }
                                    let current_label = share_sources[*selected_share_idx]
                                        .display_label();

                                    ui.add_enabled_ui(*share_enabled, |ui| {
                                        egui::ComboBox::from_label("Choisir l'écran ou l'app")
                                            .selected_text(current_label)
                                            .width((ui.available_width() * 0.65).max(180.0))
                                            .show_ui(ui, |ui| {
                                                for (idx, src) in share_sources.iter().enumerate() {
                                                    ui.selectable_value(
                                                        selected_share_idx,
                                                        idx,
                                                        src.display_label(),
                                                    );
                                                }
                                            });
                                    });
                                }

                                ui.add_space(16.0);
                                ui.separator();
                                ui.add_space(12.0);

                                // 3. Import direct depuis les fichiers de l'ordinateur
                                ui.label(
                                    RichText::new("Importer un fichier vidéo")
                                        .size(15.0)
                                        .strong()
                                        .color(theme::TEXT_PRIMARY),
                                );
                                ui.add_space(6.0);

                                ui.horizontal(|ui| {
                                    if ui.button("Parcourir mes fichiers...").clicked() {
                                        if let Some(chosen) = pick_video_file_from_computer() {
                                            *imported_video_path = Some(chosen);
                                        }
                                    }

                                    if imported_video_path.is_some() {
                                        if ui.small_button("Retirer").clicked() {
                                            *imported_video_path = None;
                                        }
                                    }
                                });

                                if let Some(path_str) = imported_video_path.as_ref() {
                                    ui.add_space(6.0);
                                    ui.monospace(
                                        RichText::new(path_str)
                                            .size(12.5)
                                            .color(theme::HALO_GLOW),
                                    );
                                }

                                ui.add_space(22.0);

                                // Construction des sources sélectionnées (1 track par source)
                                let mut selected_sources: Vec<String> = devices
                                    .iter()
                                    .filter(|d| d.connected && d.enabled)
                                    .map(|d| format!("{} ({})", d.name, d.id))
                                    .collect();

                                if *share_enabled {
                                    if let Some(src) = share_sources.get(*selected_share_idx) {
                                        match src {
                                            ShareSourceOption::Screen { id, label } => {
                                                selected_sources
                                                    .push(format!("Écran [{id}]: {label}"));
                                            }
                                            ShareSourceOption::WindowOrApp { id, app_or_title } => {
                                                selected_sources.push(format!(
                                                    "Fenêtre [{id}]: {app_or_title}"
                                                ));
                                            }
                                        }
                                    }
                                }

                                if let Some(ref p) = imported_video_path {
                                    if !p.trim().is_empty() {
                                        selected_sources.push(format!("Fichier: {}", p.trim()));
                                    }
                                }

                                if ui
                                    .add_enabled(
                                        !selected_sources.is_empty(),
                                        theme::primary_button(
                                            "Commencer le stream",
                                            theme::HALO_ORANGE,
                                            egui::vec2(ui.available_width(), 44.0),
                                        ),
                                    )
                                    .clicked()
                                {
                                    let _ = cmd_tx.send(UiCommand::StartStream {
                                        visibility: visibility.clone(),
                                        selected_devices: selected_sources,
                                    });
                                }
                            });
                        });
                        ui.add_space(24.0);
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
    } = screen
    {
        egui::TopBottomPanel::top("streamer_top").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::status_badge(ui, "● LIVE", theme::HALO_ORANGE);
                match visibility {
                    StreamVisibility::Private => {
                        theme::status_badge(ui, "PRIVÉ", theme::HALO_AMBER)
                    }
                    StreamVisibility::Public => {
                        theme::status_badge(ui, "PUBLIC", theme::HALO_ORANGE)
                    }
                }

                egui::Frame::none()
                    .fill(theme::BG_ELEVATED)
                    .stroke(Stroke::new(1.0_f32, theme::BORDER_SUBTLE))
                    .rounding(Rounding::same(8.0))
                    .inner_margin(Margin::symmetric(10.0, 4.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Ticket")
                                    .size(12.0)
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
                        });
                    });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
            });
            ui.add_space(4.0);
        });

        if is_wide {
            let chat_w = (screen_rect.width() * 0.28).clamp(260.0, 340.0);
            egui::SidePanel::right("streamer_chat_side")
                .exact_width(chat_w)
                .show(ctx, |ui| {
                    render_chat_panel(ui, chat, chat_draft, cmd_tx);
                });
        } else {
            let chat_h = (screen_rect.height() * 0.34).clamp(170.0, 260.0);
            egui::TopBottomPanel::bottom("streamer_chat_bottom")
                .exact_height(chat_h)
                .show(ctx, |ui| {
                    render_chat_panel(ui, chat, chat_draft, cmd_tx);
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            render_multi_track_player(ui, selected_track, tracks, textures);
        });
    }

    if stop {
        let _ = cmd_tx.send(UiCommand::Disconnect);
        *screen = Screen::Home;
    }
}