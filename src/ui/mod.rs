pub mod home;
pub mod streamer;
pub mod theme;
pub mod viewer;

use crate::models::{ChatMessage, TrackId, UiCommand, VideoTrack};
use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use std::collections::HashMap;
use std::sync::mpsc::Sender;

pub fn render_chat_panel(
    ui: &mut egui::Ui,
    chat: &[ChatMessage],
    chat_draft: &mut String,
    cmd_tx: &Sender<UiCommand>,
) {
    // 1. En-tête du tchat
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Tchat")
                .size(16.0)
                .strong()
                .color(theme::TEXT_PRIMARY),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{}", chat.len()))
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
            );
        });
    });
    ui.add_space(4.0);
    ui.separator();

    // 2. Barre d'écriture ancrée en bas du panneau (sans CentralPanel imbriqué)
    egui::TopBottomPanel::bottom("opsys_chat_input_bar")
        .frame(egui::Frame::none().inner_margin(egui::Margin::symmetric(6.0, 6.0)))
        .show_inside(ui, |ui| {
            ui.separator();
            ui.add_space(4.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let send_btn = egui::Button::new(
                    egui::RichText::new("Envoyer")
                        .strong()
                        .size(12.0)
                        .color(egui::Color32::from_rgb(14, 10, 6)),
                )
                .fill(theme::HALO_AMBER)
                .rounding(egui::Rounding::same(8.0))
                .min_size(egui::vec2(58.0, 28.0));

                let send_clicked = ui.add(send_btn).clicked();

                let response = ui.add_sized(
                    [ui.available_width(), 28.0],
                    egui::TextEdit::singleline(chat_draft)
                        .margin(egui::Margin::symmetric(8.0, 5.0))
                        .hint_text("Message..."),
                );

                let enter_pressed =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if (send_clicked || enter_pressed) && !chat_draft.trim().is_empty() {
                    let content = chat_draft.trim().to_string();
                    chat_draft.clear();
                    let _ = cmd_tx.send(UiCommand::SendChat { content });
                    response.request_focus();
                }
            });
        });

    // 3. Zone déroulante dans l'espace restant au-dessus de la barre du bas
    egui::ScrollArea::vertical()
        .id_salt("opsys_chat_scroll")
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if chat.is_empty() {
                ui.add_space(16.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Aucun message pour le moment")
                            .size(13.0)
                            .color(theme::TEXT_MUTED),
                    );
                    ui.label(
                        RichText::new("Démarrez la conversation ci-dessous.")
                            .size(12.0)
                            .color(theme::TEXT_MUTED.linear_multiply(0.75)),
                    );
                });
            }

            for msg in chat {
                let (bubble_bg, bubble_stroke, author_color) = if msg.is_self {
                    (
                        theme::HALO_ORANGE.linear_multiply(0.16),
                        Stroke::new(1.0_f32, theme::HALO_ORANGE.linear_multiply(0.5)),
                        theme::HALO_GLOW,
                    )
                } else {
                    (
                        theme::BG_ELEVATED,
                        Stroke::new(1.0_f32, theme::BORDER_SUBTLE),
                        theme::HALO_AMBER,
                    )
                };

                egui::Frame::none()
                    .fill(bubble_bg)
                    .stroke(bubble_stroke)
                    .rounding(Rounding::same(12.0))
                    .inner_margin(Margin::symmetric(12.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(&msg.author)
                                .size(11.5)
                                .strong()
                                .color(author_color),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(&msg.content)
                                .size(13.5)
                                .color(theme::TEXT_PRIMARY),
                        );
                    });
                ui.add_space(6.0);
            }
        });
}

pub fn render_multi_track_player(
    ui: &mut egui::Ui,
    selected_track: &mut Option<TrackId>,
    tracks: &HashMap<TrackId, VideoTrack>,
    textures: &HashMap<TrackId, egui::TextureHandle>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("TRACKS")
                .size(11.5)
                .strong()
                .color(theme::TEXT_MUTED),
        );
        for (id, track) in tracks {
            let is_selected = selected_track.as_ref() == Some(id);
            let pill_bg = if is_selected {
                theme::HALO_ORANGE.linear_multiply(0.22)
            } else {
                theme::BG_ELEVATED
            };
            let pill_stroke = if is_selected {
                Stroke::new(1.2_f32, theme::HALO_ORANGE)
            } else {
                Stroke::new(1.0_f32, theme::BORDER_SUBTLE)
            };
            let text_col = if is_selected {
                theme::HALO_GLOW
            } else {
                theme::TEXT_MUTED
            };

            let resp = egui::Frame::none()
                .fill(pill_bg)
                .stroke(pill_stroke)
                .rounding(Rounding::same(99.0))
                .inner_margin(Margin::symmetric(12.0, 5.0))
                .show(ui, |ui| {
                    ui.label(RichText::new(&track.label).size(12.5).strong().color(text_col));
                })
                .response
                .interact(egui::Sense::click());

            if resp.clicked() {
                *selected_track = Some(id.clone());
            }
        }
    });

    ui.add_space(8.0);

    egui::Frame::none()
        .fill(Color32::BLACK)
        .stroke(Stroke::new(1.2_f32, theme::BORDER_SUBTLE))
        .rounding(Rounding::same(14.0))
        .show(ui, |ui| {
            let available = ui.available_size();
            if let Some(current_id) = selected_track {
                if let Some(tex) = textures.get(current_id) {
                    let aspect = tex.size()[0] as f32 / tex.size()[1].max(1) as f32;
                    let width = available.x.min(available.y * aspect).max(1.0);
                    let height = (width / aspect).max(1.0);

                    ui.allocate_ui_with_layout(
                        available,
                        egui::Layout::centered_and_justified(egui::Direction::TopDown),
                        |ui| {
                            ui.image((tex.id(), egui::vec2(width, height)));
                        },
                    );
                    return;
                }
            }

            ui.allocate_ui_with_layout(
                available,
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| {
                    ui.label(
                        RichText::new("En attente du flux vidéo HALO...")
                            .size(14.0)
                            .color(theme::TEXT_MUTED),
                    );
                },
            );
        });
}