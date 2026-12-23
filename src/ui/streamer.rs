use crate::app::{CaptureDevice, Screen};
use crate::models::{StreamSource, StreamSourceKind, StreamVisibility, UiCommand};
use crate::ui::system_discovery::pick_video_file_from_computer;
use crate::ui::theme;
use eframe::egui::{self, RichText};
use std::sync::mpsc::Sender;

const MICROPHONE_ICON: &[u8] = include_bytes!("../../assets/micro.png");
const MICROPHONE_MUTED_ICON: &[u8] = include_bytes!("../../assets/micro_couper.png");

pub fn render_setup(
    ctx: &egui::Context,
    screen: &mut Screen,
    cmd_tx: &Sender<UiCommand>,
    discovery_addr: &str,
) {
    let mut go_home = false;

    if let Screen::StreamerSetup {
        devices,
        imported_video_path,
        source_kind,
        selected_camera,
        selected_microphone,
        microphone_enabled,
        ..
    } = screen
    {
        let cameras: Vec<&CaptureDevice> = devices
            .iter()
            .filter(|device| device.kind == "Caméra")
            .collect();
        let microphones: Vec<&CaptureDevice> = devices
            .iter()
            .filter(|device| device.kind == "Micro")
            .collect();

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
                                        "Choisissez un fichier vidéo ou une caméra pour \
                                         démarrer la diffusion.",
                                    )
                                    .size(13.5)
                                    .color(theme::TEXT_MUTED),
                                );

                                ui.add_space(18.0);
                                ui.separator();
                                ui.add_space(14.0);

                                ui.horizontal(|ui| {
                                    ui.selectable_value(
                                        source_kind,
                                        StreamSourceKind::VideoFile,
                                        "Fichier vidéo",
                                    );
                                    ui.selectable_value(
                                        source_kind,
                                        StreamSourceKind::Camera,
                                        "Caméra (Linux)",
                                    );
                                });

                                ui.add_space(12.0);
                                match source_kind {
                                    StreamSourceKind::VideoFile => {
                                        ui.horizontal_wrapped(|ui| {
                                            if ui.button("Choisir une vidéo…").clicked() {
                                                if let Some(path) =
                                                    pick_video_file_from_computer()
                                                {
                                                    *imported_video_path = Some(path);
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
                                    }
                                    StreamSourceKind::Camera => {
                                        if cameras.is_empty() {
                                            ui.label(
                                                RichText::new(
                                                    "Aucune caméra Linux détectée \
                                                     (/dev/video*).",
                                                )
                                                .size(12.5)
                                                .color(theme::TEXT_MUTED),
                                            );
                                            *selected_camera = None;
                                        } else {
                                            let selected_label = cameras
                                                .iter()
                                                .find(|camera| {
                                                    selected_camera.as_deref()
                                                        == Some(camera.id.as_str())
                                                })
                                                .map(|camera| camera.name.as_str())
                                                .unwrap_or("Choisir une caméra");

                                            egui::ComboBox::from_id_salt("streamer_camera")
                                                .selected_text(selected_label)
                                                .show_ui(ui, |ui| {
                                                    for camera in &cameras {
                                                        ui.selectable_value(
                                                            selected_camera,
                                                            Some(camera.id.clone()),
                                                            &camera.name,
                                                        );
                                                    }
                                                });
                                            ui.add_space(8.0);
                                            ui.label(
                                                RichText::new(
                                                    "Vous pouvez choisir un microphone ci-dessous \
                                                     et l’activer pendant la diffusion.",
                                                )
                                                .size(12.5)
                                                .color(theme::TEXT_MUTED),
                                            );
                                        }
                                    }
                                }

                                ui.add_space(18.0);
                                ui.separator();
                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new("Microphone")
                                        .size(15.0)
                                        .strong()
                                        .color(theme::TEXT_PRIMARY),
                                );
                                let selected_microphone_label = selected_microphone
                                    .as_deref()
                                    .and_then(|id| microphones.iter().find(|mic| mic.id == id))
                                    .map(|microphone| microphone.name.as_str())
                                    .unwrap_or("Sans microphone");
                                egui::ComboBox::from_id_salt("streamer_microphone")
                                    .selected_text(selected_microphone_label)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            selected_microphone,
                                            None,
                                            "Sans microphone",
                                        );
                                        for microphone in &microphones {
                                            ui.selectable_value(
                                                selected_microphone,
                                                Some(microphone.id.clone()),
                                                &microphone.name,
                                            );
                                        }
                                    });
                                ui.add_enabled_ui(selected_microphone.is_some(), |ui| {
                                    ui.checkbox(microphone_enabled, "Activer au démarrage");
                                });

                                ui.add_space(18.0);
                                let source = match source_kind {
                                    StreamSourceKind::VideoFile => imported_video_path
                                        .as_ref()
                                        .map(|path| StreamSource::VideoFile(path.into())),
                                    StreamSourceKind::Camera => selected_camera
                                        .as_ref()
                                        .map(|path| StreamSource::Camera(path.into())),
                                };

                                if ui
                                    .add_enabled(
                                        source.is_some(),
                                        theme::primary_button(
                                            "Démarrer la diffusion",
                                            theme::HALO_ORANGE,
                                            egui::vec2(ui.available_width(), 44.0),
                                        ),
                                    )
                                    .clicked()
                                {
                                    if let Some(source) = source {
                                        if let Err(error) =
                                            cmd_tx.send(UiCommand::StartStream {
                                                source,
                                                microphone: selected_microphone.clone(),
                                                microphone_enabled: *microphone_enabled,
                                                discovery_addr: discovery_addr.trim().to_string(),
                                            })
                                        {
                                            eprintln!("Impossible d'envoyer la commande au backend : {error}");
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

pub fn render_live(
    ctx: &egui::Context,
    screen: &mut Screen,
    cmd_tx: &Sender<UiCommand>,
    microphone_tex: &mut Option<egui::TextureHandle>,
    microphone_muted_tex: &mut Option<egui::TextureHandle>,
) {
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
        microphone_available,
        microphone_enabled,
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

        if *microphone_available {
            let icon = if *microphone_enabled {
                load_microphone_icon(ctx, microphone_tex, "microphone_enabled", MICROPHONE_ICON)
            } else {
                load_microphone_icon(
                    ctx,
                    microphone_muted_tex,
                    "microphone_disabled",
                    MICROPHONE_MUTED_ICON,
                )
            };
            egui::TopBottomPanel::bottom("streamer_microphone_controls")
                .exact_height(56.0)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        let button = egui::ImageButton::new((icon.id(), egui::vec2(40.0, 40.0)))
                            .frame(false)
                            .rounding(egui::Rounding::same(8.0));
                        if ui
                            .add(button)
                            .on_hover_text(if *microphone_enabled {
                                "Désactiver le microphone"
                            } else {
                                "Activer le microphone"
                            })
                            .clicked()
                        {
                            if let Err(error) =
                                cmd_tx.send(UiCommand::SetMicrophoneEnabled(!*microphone_enabled))
                            {
                                eprintln!("Impossible de modifier l'état du microphone : {error}");
                            }
                        }
                    });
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

fn load_microphone_icon<'a>(
    ctx: &egui::Context,
    texture: &'a mut Option<egui::TextureHandle>,
    name: &str,
    bytes: &[u8],
) -> &'a egui::TextureHandle {
    texture.get_or_insert_with(|| {
        let image = image::load_from_memory(bytes)
            .expect("Impossible de décoder l’icône du microphone")
            .to_rgba8();
        let size = [image.width() as usize, image.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
        ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR)
    })
}
