use crate::app::Screen;
use crate::models::StreamVisibility;
use crate::ui::theme;
use eframe::egui::{self, RichText};

pub fn render(ctx: &egui::Context, _logo_tex: &mut Option<egui::TextureHandle>) -> Option<Screen> {
    let mut next_screen = None;

    egui::CentralPanel::default().show(ctx, |ui| {
        egui::ScrollArea::both().show(ui, |ui| {
            let avail_w = ui.available_width();
            let avail_h = ui.available_height();

            let container_w = (avail_w - 32.0).clamp(260.0, 760.0);
            let is_wide = container_w >= 600.0;

            let header_h = 110.0;
            let cards_h = if is_wide { 245.0 } else { 470.0 };
            let total_block_h = header_h + 28.0 + cards_h;
            let top_space = ((avail_h - total_block_h) * 0.5).max(14.0);

            ui.vertical_centered(|ui| {
                ui.add_space(top_space);

                theme::status_badge(ui, "◉ HALO PROTOCOL", theme::HALO_ORANGE);
                ui.add_space(6.0);

                ui.label(
                    RichText::new("OPSYS")
                        .size(if avail_w < 500.0 { 28.0 } else { 36.0 })
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Streaming P2P propulsé par le protocole HALO")
                        .size(14.0)
                        .color(theme::HALO_AMBER),
                );

                ui.add_space(28.0);

                ui.allocate_ui(egui::vec2(container_w, 0.0), |ui| {
                    if is_wide {
                        ui.columns(2, |cols| {
                            render_viewer_card(&mut cols[0], &mut next_screen, true);
                            render_streamer_card(&mut cols[1], &mut next_screen, true);
                        });
                    } else {
                        render_viewer_card(ui, &mut next_screen, false);
                        ui.add_space(16.0);
                        render_streamer_card(ui, &mut next_screen, false);
                    }
                });

                ui.add_space(20.0);
            });
        });
    });

    next_screen
}

fn render_viewer_card(ui: &mut egui::Ui, next_screen: &mut Option<Screen>, fixed_height: bool) {
    theme::card_frame().show(ui, |ui| {
        if fixed_height {
            ui.set_min_height(210.0);
        }
        ui.label(
            RichText::new("VIEWER")
                .size(12.0)
                .strong()
                .color(theme::HALO_AMBER),
        );
        ui.label(
            RichText::new("Rejoindre un direct")
                .size(20.0)
                .strong()
                .color(theme::TEXT_PRIMARY),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Entrez un ticket d'accès pour visionner un flux privé ou public en temps réel.",
            )
            .size(13.5)
            .color(theme::TEXT_MUTED),
        );
        ui.add_space(20.0);
        if ui
            .add(theme::primary_button(
                "Rejoindre un stream",
                theme::HALO_AMBER,
                egui::vec2(ui.available_width(), 42.0),
            ))
            .clicked()
        {
            *next_screen = Some(Screen::ViewerSetup {
                ticket_input: String::new(),
                viewer_name_hint: String::new(),
                connecting: false,
                error_popup: None,
            });
        }
    });
}

fn render_streamer_card(ui: &mut egui::Ui, next_screen: &mut Option<Screen>, fixed_height: bool) {
    theme::card_frame().show(ui, |ui| {
        if fixed_height {
            ui.set_min_height(210.0);
        }
        ui.label(
            RichText::new("STREAMER")
                .size(12.0)
                .strong()
                .color(theme::HALO_ORANGE),
        );
        ui.label(
            RichText::new("Lancer une diffusion")
                .size(20.0)
                .strong()
                .color(theme::TEXT_PRIMARY),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Choisissez vos sources (1 track par périphérique) et partagez votre ticket OOB.",
            )
            .size(13.5)
            .color(theme::TEXT_MUTED),
        );
        ui.add_space(20.0);
        if ui
            .add(theme::primary_button(
                "Commencer un stream",
                theme::HALO_ORANGE,
                egui::vec2(ui.available_width(), 42.0),
            ))
            .clicked()
        {
            *next_screen = Some(Screen::StreamerSetup {
                visibility: StreamVisibility::Private,
                available_devices: vec![
                    ("Caméra principale".into(), true),
                    ("Partage d'écran".into(), false),
                    ("Fichier vidéo".into(), false),
                ],
            });
        }
    });
}