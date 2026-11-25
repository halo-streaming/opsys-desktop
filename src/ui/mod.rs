pub mod home;
pub mod streamer;
pub mod theme;
pub mod viewer;

use crate::models::{ChatMessage, TrackId, UiCommand, VideoTrack};
use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use std::collections::HashMap;
use std::sync::mpsc::Sender;

/// Panneau de tchat responsive aux couleurs HALO
pub fn render_chat_panel(
    ui: &mut egui::Ui,
    chat: &[ChatMessage],
    chat_draft: &mut String,
    cmd_tx: &Sender<UiCommand>,
) {
    ui.label(
        RichText::new("Tchat en direct")
            .size(16.0)
            .strong()
            .color(theme::TEXT_PRIMARY),
    );
    ui.separator();

    let scroll_height = (ui.available_height() - 48.0).max(90.0);

    egui::ScrollArea::vertical()
        .stick_to_bottom(true)
        .max_height(scroll_height)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if chat.is_empty() {
                ui.label(
                    RichText::new("Aucun message pour le moment.")
                        .size(12.5)
                        .color(theme::TEXT_MUTED),
                );
            }
            for msg in chat {
                let (bubble_bg, bubble_stroke, author_color) = if msg.is_self {
                    (
                        theme::HALO_ORANGE.linear_multiply(0.18),
                        Stroke::new(1.0_f32, theme::HALO_ORANGE.linear_multiply(0.55)),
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
                    .rounding(Rounding::same(10.0))
                    .inner_margin(Margin::symmetric(10.0, 6.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(&msg.author)
                                .size(11.5)
                                .strong()
                                .color(author_color),
                        );
                        ui.label(
                            RichText::new(&msg.content)
                                .size(13.5)
                                .color(theme::TEXT_PRIMARY),
                        );
                    });
                ui.add_space(5.0);
            }
        });

    ui.separator();
    ui.horizontal(|ui| {
        let send_btn_w = 82.0;
        let input_w = (ui.available_width() - send_btn_w - 8.0).max(80.0);

        let response = ui.add_sized(
            [input_w, 32.0],
            egui::TextEdit::singleline(chat_draft).hint_text("Écrire un message..."),
        );

        let enter_pressed =
            response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

        if (ui
            .add_sized([send_btn_w, 32.0], egui::Button::new("Envoyer"))
            .clicked()
            || enter_pressed)
            && !chat_draft.trim().is_empty()
        {
            let content = chat_draft.trim().to_string();
            chat_draft.clear();
            let _ = cmd_tx.send(UiCommand::SendChat { content });
            response.request_focus();
        }
    });
}

/// Lecteur multi-tracks responsive avec retour à la ligne des onglets et ratio vidéo préservé
pub fn render_multi_track_player(
    ui: &mut egui::Ui,
    selected_track: &mut Option<TrackId>,
    tracks: &HashMap<TrackId, VideoTrack>,
    textures: &HashMap<TrackId, egui::TextureHandle>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Flux disponibles :")
                .strong()
                .color(theme::TEXT_MUTED),
        );
        for (id, track) in tracks {
            let is_selected = selected_track.as_ref() == Some(id);
            if ui.selectable_label(is_selected, &track.label).clicked() {
                *selected_track = Some(id.clone());
            }
        }
    });
    ui.separator();

    egui::Frame::none()
        .fill(Color32::BLACK)
        .stroke(Stroke::new(1.0_f32, theme::BORDER_SUBTLE))
        .rounding(Rounding::same(12.0))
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
                        RichText::new("En attente d'un flux vidéo...")
                            .color(theme::TEXT_MUTED),
                    );
                },
            );
        });
}