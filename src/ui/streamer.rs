use crate::app::Screen;
use crate::models::{StreamVisibility, UiCommand};
use crate::ui::{render_chat_panel, render_multi_track_player, theme};
use eframe::egui::{self, Margin, RichText, Rounding, Stroke};
use std::sync::mpsc::Sender;

pub fn render_setup(ctx: &egui::Context, screen: &mut Screen, cmd_tx: &Sender<UiCommand>) {
    let mut go_home = false;

    if let Screen::StreamerSetup {
        visibility,
        available_devices,
    } = screen
    {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::both().show(ui, |ui| {
                if ui.button("← Retour").clicked() {
                    go_home = true;
                }

                let avail_w = ui.available_width();
                let avail_h = ui.available_height();
                let card_w = (avail_w - 32.0).clamp(260.0, 480.0);

                let est_card_h = 380.0;
                let top_space = ((avail_h - est_card_h) * 0.5).max(12.0);

                ui.vertical_centered(|ui| {
                    ui.add_space(top_space);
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
                            ui.add_space(16.0);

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
                            ui.label(
                                RichText::new("Périphériques / sources (1 track par source)")
                                    .strong(),
                            );
                            ui.add_space(6.0);

                            for (name, enabled) in available_devices.iter_mut() {
                                let row_bg = if *enabled {
                                    theme::HALO_ORANGE.linear_multiply(0.14)
                                } else {
                                    theme::BG_ELEVATED
                                };
                                let row_stroke = if *enabled {
                                    Stroke::new(1.0_f32, theme::HALO_ORANGE.linear_multiply(0.6))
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
                                        ui.checkbox(enabled, RichText::new(name.as_str()).size(13.5));
                                    });
                                ui.add_space(4.0);
                            }

                            ui.add_space(18.0);
                            let selected: Vec<String> = available_devices
                                .iter()
                                .filter(|(_, enabled)| *enabled)
                                .map(|(name, _)| name.clone())
                                .collect();

                            if ui
                                .add_enabled(
                                    !selected.is_empty(),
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
                                    selected_devices: selected,
                                });
                            }
                        });
                    });
                    ui.add_space(20.0);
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
                            ui.label(RichText::new("Ticket").size(12.0).color(theme::TEXT_MUTED));
                            ui.monospace(RichText::new(ticket.as_str()).size(12.5).color(theme::HALO_GLOW));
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