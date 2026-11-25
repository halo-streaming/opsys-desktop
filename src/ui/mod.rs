pub mod home;
pub mod streamer;
pub mod viewer;

use crate::models::{ChatMessage, TrackId, UiCommand, VideoTrack};
use eframe::egui;
use std::collections::HashMap;
use std::sync::mpsc::Sender;

/// Panneau latéral de tchat réutilisé entre Viewer et Streamer
pub fn render_chat_sidebar(
    ui: &mut egui::Ui,
    chat: &[ChatMessage],
    chat_draft: &mut String,
    cmd_tx: &Sender<UiCommand>,
) {
    ui.heading("Tchat en direct");
    ui.separator();

    egui::ScrollArea::vertical()
        .stick_to_bottom(true)
        .max_height(ui.available_height() - 40.0)
        .show(ui, |ui| {
            for msg in chat {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("{} :", msg.author));
                    ui.label(&msg.content);
                });
            }
        });

    ui.separator();
    ui.horizontal(|ui| {
        let enter_pressed = ui
            .text_edit_singleline(chat_draft)
            .lost_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter));

        if (ui.button("Envoyer").clicked() || enter_pressed) && !chat_draft.trim().is_empty() {
            let content = chat_draft.trim().to_string();
            chat_draft.clear();
            let _ = cmd_tx.send(UiCommand::SendChat { content });
        }
    });
}

/// Zone vidéo centrale avec sélecteur de tracks (caméra 1, écran, vidéo...)
pub fn render_multi_track_player(
    ui: &mut egui::Ui,
    selected_track: &mut Option<TrackId>,
    tracks: &HashMap<TrackId, VideoTrack>,
    textures: &HashMap<TrackId, egui::TextureHandle>,
) {
    ui.horizontal(|ui| {
        ui.label("Flux disponibles :");
        for (id, track) in tracks {
            let is_selected = selected_track.as_ref() == Some(id);
            if ui.selectable_label(is_selected, &track.label).clicked() {
                *selected_track = Some(id.clone());
            }
        }
    });
    ui.separator();

    if let Some(current_id) = selected_track {
        if let Some(tex) = textures.get(current_id) {
            let available = ui.available_size();
            let aspect = tex.size()[0] as f32 / tex.size()[1].max(1) as f32;
            let width = available.x.min(available.y * aspect);
            let height = width / aspect;
            ui.centered_and_justified(|ui| {
                ui.image((tex.id(), egui::vec2(width, height)));
            });
            return;
        }
    }

    ui.centered_and_justified(|ui| {
        ui.label("En attente d'un flux vidéo...");
    });
}