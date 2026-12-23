use crate::app::Screen;
use crate::models::UiCommand;
use crate::ui::{render_multi_track_player, theme};
use eframe::egui::{self, RichText};
use std::sync::mpsc::Sender;

pub fn render_setup(
    ctx: &egui::Context,
    screen: &mut Screen,
    cmd_tx: &Sender<UiCommand>,
    discovery_addr: &str,
) {
    let mut go_home = false;

    if let Screen::ViewerSetup {
        ticket_input,
        viewer_name_hint,
        connecting,
        connection_status,
        chat_unavailable_reason,
        error_popup,
    } = screen
    {
        if let Some(err_msg) = error_popup.clone() {
            let max_modal_w = (ctx.screen_rect().width() - 40.0).clamp(240.0, 420.0);
            egui::Window::new("Échec de la connexion")
                .collapsible(false)
                .resizable(false)
                .default_width(max_modal_w)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(&err_msg);
                    ui.add_space(12.0);
                    if ui
                        .add(theme::primary_button(
                            "Fermer",
                            theme::DANGER,
                            egui::vec2(ui.available_width(), 36.0),
                        ))
                        .clicked()
                    {
                        *error_popup = None;
                    }
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG_APP))
            .show(ctx, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    if ui.button("← Retour").clicked() {
                        go_home = true;
                    }

                    let avail_w = ui.available_width();
                    let avail_h = ui.available_height();
                    let card_w = (avail_w - 32.0).clamp(260.0, 460.0);

                    let est_card_h = 390.0;
                    let top_space = ((avail_h - est_card_h) * 0.5).max(12.0);

                    ui.vertical_centered(|ui| {
                        ui.add_space(top_space);
                        ui.allocate_ui(egui::vec2(card_w, 0.0), |ui| {
                            theme::card_frame().show(ui, |ui| {
                                theme::status_badge(ui, "VIEWER", theme::HALO_AMBER);
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new("Rejoindre un stream")
                                        .size(22.0)
                                        .strong()
                                        .color(theme::TEXT_PRIMARY),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new("Collez le ticket HALO fourni par le streamer.")
                                        .size(13.5)
                                        .color(theme::TEXT_MUTED),
                                );
                                ui.add_space(18.0);

                                ui.label(RichText::new("Ticket d'accès").strong());
                                ui.add_sized(
                                    [ui.available_width(), 36.0],
                                    egui::TextEdit::singleline(ticket_input)
                                        .font(egui::TextStyle::Monospace)
                                        .hint_text("halo_v1_..."),
                                );

                                ui.add_space(14.0);
                                ui.label(
                                    RichText::new("Identifiant / Pseudo (indicatif)").strong(),
                                );
                                ui.add_sized(
                                    [ui.available_width(), 36.0],
                                    egui::TextEdit::singleline(viewer_name_hint)
                                        .hint_text("Ex: Jean"),
                                );

                                if let Some(reason) = chat_unavailable_reason {
                                    ui.add_space(10.0);
                                    ui.colored_label(
                                        theme::DANGER,
                                        format!("Chat indisponible : {reason}"),
                                    );
                                }

                                ui.add_space(22.0);
                                let btn_label = if *connecting {
                                    "Connexion au pair..."
                                } else {
                                    "Rejoindre le stream"
                                };

                                if ui
                                    .add_enabled(
                                        !*connecting,
                                        theme::primary_button(
                                            btn_label,
                                            theme::HALO_AMBER,
                                            egui::vec2(ui.available_width(), 44.0),
                                        ),
                                    )
                                    .clicked()
                                {
                                    *connecting = true;
                                    *connection_status = "Préparation de la connexion…".to_owned();
                                    let _ = cmd_tx.send(UiCommand::ConnectWithTicket {
                                        ticket: ticket_input.trim().to_string(),
                                        viewer_name_hint: viewer_name_hint.trim().to_string(),
                                        discovery_addr: discovery_addr.trim().to_string(),
                                    });
                                }

                                if *connecting {
                                    ui.add_space(10.0);
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.label(
                                            RichText::new(connection_status.as_str())
                                                .size(12.5)
                                                .color(theme::TEXT_MUTED),
                                        );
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
    let mut leave = false;
    let screen_rect = ctx.screen_rect();
    let is_wide = screen_rect.width() >= 820.0;

    if let Screen::ViewerLive {
        selected_track,
        tracks,
        textures,
        chat,
        chat_draft,
        chat_unavailable_reason,
    } = screen
    {
        egui::TopBottomPanel::top("viewer_top").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::status_badge(ui, "● LIVE", theme::HALO_ORANGE);
                ui.label(
                    RichText::new("Session Viewer")
                        .size(13.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Quitter").clicked() {
                        leave = true;
                    }
                });
            });
            ui.add_space(4.0);
        });

        if is_wide {
            let chat_w = (screen_rect.width() * 0.28).clamp(260.0, 340.0);
            egui::SidePanel::right("viewer_chat_side")
                .exact_width(chat_w)
                .show(ctx, |ui| {
                    crate::ui::render_chat_panel_with_status(
                        ui,
                        chat,
                        chat_draft,
                        cmd_tx,
                        chat_unavailable_reason.as_deref(),
                    );
                });
        } else {
            let chat_h = (screen_rect.height() * 0.34).clamp(170.0, 260.0);
            egui::TopBottomPanel::bottom("viewer_chat_bottom")
                .exact_height(chat_h)
                .show(ctx, |ui| {
                    crate::ui::render_chat_panel_with_status(
                        ui,
                        chat,
                        chat_draft,
                        cmd_tx,
                        chat_unavailable_reason.as_deref(),
                    );
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            render_multi_track_player(ui, selected_track, tracks, textures);
        });
    }

    if leave {
        let _ = cmd_tx.send(UiCommand::Disconnect);
        *screen = Screen::Home;
    }
}
