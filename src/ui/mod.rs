pub mod home;
pub mod streamer;
pub mod system_discovery;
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
    render_chat_panel_with_status(ui, chat, chat_draft, cmd_tx, None);
}

pub fn render_chat_panel_with_status(
    ui: &mut egui::Ui,
    chat: &[ChatMessage],
    chat_draft: &mut String,
    cmd_tx: &Sender<UiCommand>,
    unavailable_reason: Option<&str>,
) {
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
    if let Some(reason) = unavailable_reason {
        ui.colored_label(theme::DANGER, format!("Chat indisponible : {reason}"));
        ui.add_space(4.0);
    }
    ui.separator();

    ui.add_enabled_ui(unavailable_reason.is_none(), |ui| {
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
                            .char_limit(512)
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
    });

    egui::ScrollArea::vertical()
        .id_salt("opsys_chat_scroll")
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if chat.is_empty() {
                ui.add_space(16.0);
                ui.vertical_centered(|ui| {
                    if unavailable_reason.is_some() {
                        ui.label(
                            RichText::new("Le chat est désactivé pour cette connexion.")
                                .size(12.5)
                                .color(theme::TEXT_MUTED),
                        );
                    } else {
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
                    }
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
    let state_id = ui.make_persistent_id("opsys_viewer_view_all");
    let mut view_all = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(state_id))
        .unwrap_or(false);

    if selected_track.is_none() {
        *selected_track = tracks.keys().next().cloned();
    }

    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("VUE")
                .size(11.5)
                .strong()
                .color(theme::TEXT_MUTED),
        );

        let all_resp = egui::Frame::none()
            .fill(if view_all {
                theme::HALO_AMBER.linear_multiply(0.24)
            } else {
                theme::BG_ELEVATED
            })
            .stroke(if view_all {
                Stroke::new(1.2_f32, theme::HALO_AMBER)
            } else {
                Stroke::new(1.0_f32, theme::BORDER_SUBTLE)
            })
            .rounding(Rounding::same(99.0))
            .inner_margin(Margin::symmetric(12.0, 5.0))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("Tous les écrans ({})", tracks.len()))
                        .size(12.5)
                        .strong()
                        .color(if view_all {
                            theme::HALO_GLOW
                        } else {
                            theme::TEXT_MUTED
                        }),
                );
            })
            .response
            .interact(egui::Sense::click());

        if all_resp.clicked() {
            view_all = true;
            ui.ctx().data_mut(|d| d.insert_temp(state_id, view_all));
        }

        ui.separator();

        ui.label(
            RichText::new("TRACKS")
                .size(11.5)
                .strong()
                .color(theme::TEXT_MUTED),
        );

        for (id, track) in tracks {
            let is_selected = !view_all && selected_track.as_ref() == Some(id);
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
                    ui.label(
                        RichText::new(&track.label)
                            .size(12.5)
                            .strong()
                            .color(text_col),
                    );
                })
                .response
                .interact(egui::Sense::click());

            if resp.clicked() {
                *selected_track = Some(id.clone());
                view_all = false;
                ui.ctx().data_mut(|d| d.insert_temp(state_id, view_all));
            }
        }
    });

    ui.add_space(8.0);

    egui::Frame::none()
        .fill(Color32::BLACK)
        .stroke(Stroke::new(1.2_f32, theme::BORDER_SUBTLE))
        .rounding(Rounding::same(14.0))
        .inner_margin(Margin::same(10.0))
        .show(ui, |ui| {
            let available = ui.available_size();

            if tracks.is_empty() {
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
                return;
            }

            if view_all {
                render_all_screens_grid(
                    ui,
                    available,
                    selected_track,
                    &mut view_all,
                    state_id,
                    tracks,
                    textures,
                );
            } else {
                let current_id = selected_track
                    .clone()
                    .or_else(|| tracks.keys().next().cloned());

                if let Some(id) = current_id {
                    if let Some(tex) = textures.get(&id) {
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
                            RichText::new("Flux sélectionné indisponible...")
                                .size(14.0)
                                .color(theme::TEXT_MUTED),
                        );
                    },
                );
            }
        });
}

fn render_all_screens_grid(
    ui: &mut egui::Ui,
    available: egui::Vec2,
    selected_track: &mut Option<TrackId>,
    view_all: &mut bool,
    state_id: egui::Id,
    tracks: &HashMap<TrackId, VideoTrack>,
    textures: &HashMap<TrackId, egui::TextureHandle>,
) {
    let count = tracks.len();
    let cols = if count == 1 {
        1
    } else if count <= 4 {
        2
    } else {
        3
    };
    let rows = ((count + cols - 1) / cols).max(1);

    let gap = 8.0;
    // Soustrait une petite sécurité (2px) pour éviter tout arrondi qui ferait rogner un bord
    let usable_w = (available.x - 2.0).max(120.0);
    let usable_h = (available.y - 2.0).max(100.0);

    let cell_w = ((usable_w - gap * (cols as f32 - 1.0)) / cols as f32).max(80.0);
    let cell_h = ((usable_h - gap * (rows as f32 - 1.0)) / rows as f32).max(80.0);

    let mut ordered_tracks: Vec<(&TrackId, &VideoTrack)> = tracks.iter().collect();
    ordered_tracks.sort_by(|a, b| a.1.label.cmp(&b.1.label));

    ui.vertical(|ui| {
        ui.set_width(usable_w);
        ui.set_height(usable_h);

        for r in 0..rows {
            ui.horizontal(|ui| {
                for c in 0..cols {
                    let idx = r * cols + c;
                    if idx >= ordered_tracks.len() {
                        break;
                    }
                    let (id, track) = ordered_tracks[idx];
                    let is_curr = selected_track.as_ref() == Some(id);

                    let frame_stroke = if is_curr {
                        Stroke::new(1.5_f32, theme::HALO_ORANGE)
                    } else {
                        Stroke::new(1.0_f32, theme::BORDER_SUBTLE)
                    };

                    let inner_m = 6.0;
                    let content_w = (cell_w - inner_m * 2.0).max(40.0);
                    let content_h = (cell_h - inner_m * 2.0).max(40.0);

                    let resp = egui::Frame::none()
                        .fill(theme::BG_SURFACE)
                        .stroke(frame_stroke)
                        .rounding(Rounding::same(10.0))
                        .inner_margin(Margin::same(inner_m))
                        .show(ui, |ui| {
                            ui.set_min_size(egui::vec2(content_w, content_h));
                            ui.allocate_ui(egui::vec2(content_w, content_h), |ui| {
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&track.label)
                                                    .size(12.0)
                                                    .strong()
                                                    .color(theme::TEXT_PRIMARY),
                                            )
                                            .truncate(),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new("Plein écran")
                                                        .size(11.0)
                                                        .color(theme::HALO_AMBER),
                                                );
                                            },
                                        );
                                    });
                                    ui.add_space(4.0);

                                    let img_area = ui.available_size();
                                    if let Some(tex) = textures.get(id) {
                                        let aspect =
                                            tex.size()[0] as f32 / tex.size()[1].max(1) as f32;
                                        let w = img_area.x.min(img_area.y * aspect).max(1.0);
                                        let h = (w / aspect).max(1.0);

                                        ui.allocate_ui_with_layout(
                                            img_area,
                                            egui::Layout::centered_and_justified(
                                                egui::Direction::TopDown,
                                            ),
                                            |ui| {
                                                ui.image((tex.id(), egui::vec2(w, h)));
                                            },
                                        );
                                    } else {
                                        ui.allocate_ui_with_layout(
                                            img_area,
                                            egui::Layout::centered_and_justified(
                                                egui::Direction::TopDown,
                                            ),
                                            |ui| {
                                                ui.label(
                                                    RichText::new("Aucune image")
                                                        .size(12.0)
                                                        .color(theme::TEXT_MUTED),
                                                );
                                            },
                                        );
                                    }
                                });
                            });
                        })
                        .response
                        .interact(egui::Sense::click());

                    if resp.clicked() {
                        *selected_track = Some(id.clone());
                        *view_all = false;
                        ui.ctx().data_mut(|d| d.insert_temp(state_id, false));
                    }

                    if c + 1 < cols && idx + 1 < ordered_tracks.len() {
                        ui.add_space(gap);
                    }
                }
            });
            if r + 1 < rows {
                ui.add_space(gap);
            }
        }
    });
}
