use crate::app::{CaptureDevice, Screen};
use crate::models::{StreamSourceKind, StreamVisibility};
use crate::ui::system_discovery::{discover_connected_devices, discover_share_sources};
use crate::ui::theme;
use eframe::egui::{self, Color32, Margin, RichText, Rounding, Shadow, Stroke, Vec2};

const LOGO_BYTES: &[u8] = include_bytes!("../../assets/halo_logo_bien.png");

fn discovery_addr_error(discovery_addr: &str) -> Option<&'static str> {
    let discovery_addr = discovery_addr.trim();
    if discovery_addr.is_empty() || discovery_addr.parse::<std::net::SocketAddr>().is_ok() {
        None
    } else {
        Some("Adresse invalide. Utilisez hôte:port ou [adresse IPv6]:port.")
    }
}

struct CardLayout {
    card_w: f32,
    card_h: f32,
    inner_pad: f32,
    title_size: f32,
    body_size: f32,
    btn_h: f32,
    btn_w: f32,
    btn_text_size: f32,
}

impl CardLayout {
    fn compute(avail_w: f32, avail_h: f32, is_wide: bool) -> Self {
        let s = (avail_w / 1100.0).clamp(0.82, 1.08);
        let h_s = (avail_h / 720.0).clamp(0.85, 1.12);

        let gap = (24.0 * s).clamp(16.0, 32.0);
        let side_margin = (avail_w * 0.08).clamp(20.0, 140.0);

        let card_w = if is_wide {
            ((avail_w - side_margin * 2.0 - gap) * 0.5).clamp(240.0, 390.0)
        } else {
            (avail_w - 36.0).clamp(240.0, 420.0)
        };

        let card_h = if is_wide {
            (235.0 * h_s).clamp(205.0, 275.0)
        } else {
            (205.0 * s).clamp(185.0, 235.0)
        };

        let inner_pad = (24.0 * s).clamp(16.0, 28.0);
        let title_size = (21.0 * s).clamp(18.0, 24.0);
        let body_size = (13.5 * s).clamp(12.5, 14.5);
        let btn_h = (42.0 * s).clamp(38.0, 46.0);
        let btn_w = (card_w - inner_pad * 2.0).max(150.0);
        let btn_text_size = (14.0 * s).clamp(13.0, 15.0);

        Self {
            card_w,
            card_h,
            inner_pad,
            title_size,
            body_size,
            btn_h,
            btn_w,
            btn_text_size,
        }
    }
}

pub fn render(
    ctx: &egui::Context,
    logo_tex: &mut Option<egui::TextureHandle>,
    discovery_addr: &mut String,
) -> Option<Screen> {
    let mut next_screen = None;
    let discovery_error = discovery_addr_error(discovery_addr);
    ctx.request_repaint();

    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(theme::BG_APP))
        .show(ctx, |ui| {
            theme::draw_logo_backdrop(ui, ctx, logo_tex, LOGO_BYTES);

            egui::ScrollArea::both().show(ui, |ui| {
                let avail_w = ui.available_width();
                let avail_h = ui.available_height();
                let is_wide = avail_w >= 640.0;
                let layout = CardLayout::compute(avail_w, avail_h, is_wide);

                ui.add_space(16.0);
                ui.vertical_centered(|ui| {
                    theme::status_badge(ui, "HALO P2P PROTOCOL", theme::HALO_AMBER);
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("OPSYS")
                            .size(if avail_w < 500.0 { 30.0 } else { 40.0 })
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Studio de diffusion et visionnage multi-flux basse latence")
                            .size(14.0)
                            .color(theme::TEXT_MUTED),
                    );
                });

                ui.add_space(12.0);
                ui.vertical_centered(|ui| {
                    let input_width = avail_w.min(420.0);
                    ui.label(
                        RichText::new("Serveur HALO Discovery (facultatif)")
                            .size(13.0)
                            .strong(),
                    );
                    ui.add_sized(
                        [input_width, 34.0],
                        egui::TextEdit::singleline(discovery_addr)
                            .hint_text("[adresse IPv6]:4444 ou adresse IPv4:4444"),
                    );
                    match discovery_error {
                        Some(error) => {
                            ui.colored_label(theme::DANGER, error);
                        }
                        None if discovery_addr.trim().is_empty() => {
                            ui.label(
                                RichText::new("Vide : connexion directe par ticket.")
                                    .size(12.0)
                                    .color(theme::TEXT_MUTED),
                            );
                        }
                        None => {}
                    }
                });

                let gap = (24.0 * (avail_w / 1100.0).clamp(0.82, 1.08)).clamp(16.0, 32.0);
                let top_h = 198.0;
                let cards_block_h = if is_wide {
                    layout.card_h + 24.0
                } else {
                    layout.card_h * 2.0 + 40.0
                };
                let mid_space = ((avail_h - top_h - cards_block_h) * 0.45).max(20.0);
                ui.add_space(mid_space);

                ui.vertical_centered(|ui| {
                    if is_wide {
                        let total_w = layout.card_w * 2.0 + gap;
                        ui.allocate_ui(egui::vec2(total_w, 0.0), |ui| {
                            ui.horizontal_top(|ui| {
                                ui.allocate_ui(egui::vec2(layout.card_w, 0.0), |ui| {
                                    render_viewer_card(
                                        ui,
                                        &mut next_screen,
                                        &layout,
                                        discovery_error.is_none(),
                                    );
                                });
                                ui.add_space(gap);
                                ui.allocate_ui(egui::vec2(layout.card_w, 0.0), |ui| {
                                    render_streamer_card(
                                        ui,
                                        &mut next_screen,
                                        &layout,
                                        discovery_error.is_none(),
                                    );
                                });
                            });
                        });
                    } else {
                        ui.allocate_ui(egui::vec2(layout.card_w, 0.0), |ui| {
                            render_viewer_card(
                                ui,
                                &mut next_screen,
                                &layout,
                                discovery_error.is_none(),
                            );
                            ui.add_space(16.0);
                            render_streamer_card(
                                ui,
                                &mut next_screen,
                                &layout,
                                discovery_error.is_none(),
                            );
                        });
                    }
                });

                ui.add_space(24.0);
            });
        });

    next_screen
}

fn card_frame_sized(layout: &CardLayout) -> egui::Frame {
    egui::Frame::none()
        .fill(theme::BG_SURFACE.linear_multiply(0.94))
        .stroke(Stroke::new(1.0_f32, theme::BORDER_SUBTLE))
        .rounding(Rounding::same(18.0))
        .inner_margin(Margin::same(layout.inner_pad))
        .shadow(Shadow {
            offset: Vec2::new(0.0, 8.0),
            blur: 24.0,
            spread: 0.0,
            color: Color32::from_black_alpha(135),
        })
}

fn action_button<'a>(label: &'a str, accent: Color32, layout: &CardLayout) -> egui::Button<'a> {
    let text_color = if accent == theme::DANGER {
        Color32::WHITE
    } else {
        Color32::from_rgb(14, 10, 6)
    };

    egui::Button::new(
        egui::RichText::new(label)
            .strong()
            .size(layout.btn_text_size)
            .color(text_color),
    )
    .fill(accent)
    .rounding(Rounding::same(11.0))
    .min_size(egui::vec2(layout.btn_w, layout.btn_h))
}

fn render_viewer_card(
    ui: &mut egui::Ui,
    next_screen: &mut Option<Screen>,
    layout: &CardLayout,
    can_continue: bool,
) {
    card_frame_sized(layout).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let inner_h = (layout.card_h - layout.inner_pad * 2.0).max(120.0);

        ui.allocate_ui(egui::vec2(ui.available_width(), inner_h), |ui| {
            ui.vertical_centered(|ui| {
                theme::status_badge(ui, "VIEWER", theme::HALO_AMBER);
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Rejoindre un direct")
                        .size(layout.title_size)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Connectez-vous avec un ticket HALO pour basculer entre les flux et participer au tchat.",
                    )
                    .size(layout.body_size)
                    .color(theme::TEXT_MUTED),
                );

                let remaining = (ui.available_height() - layout.btn_h).max(12.0);
                ui.add_space(remaining);

                if ui
                    .add_enabled(
                        can_continue,
                        action_button("Rejoindre un stream", theme::HALO_AMBER, layout),
                    )
                    .clicked()
                {
                    *next_screen = Some(Screen::ViewerSetup {
                        ticket_input: String::new(),
                        viewer_name_hint: String::new(),
                        connecting: false,
                        connection_status: String::new(),
                        chat_unavailable_reason: None,
                        error_popup: None,
                    });
                }
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::discovery_addr_error;

    #[test]
    fn discovery_address_validation_accepts_empty_ipv4_and_ipv6() {
        assert_eq!(discovery_addr_error(""), None);
        assert_eq!(discovery_addr_error("  "), None);
        assert_eq!(discovery_addr_error("192.0.2.1:4444"), None);
        assert_eq!(discovery_addr_error("[2001:db8::1]:4444"), None);
        assert!(discovery_addr_error("not-an-address").is_some());
    }
}

fn render_streamer_card(
    ui: &mut egui::Ui,
    next_screen: &mut Option<Screen>,
    layout: &CardLayout,
    can_continue: bool,
) {
    card_frame_sized(layout).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let inner_h = (layout.card_h - layout.inner_pad * 2.0).max(120.0);

        ui.allocate_ui(egui::vec2(ui.available_width(), inner_h), |ui| {
            ui.vertical_centered(|ui| {
                theme::status_badge(ui, "STREAMER", theme::HALO_ORANGE);
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Lancer une diffusion")
                        .size(layout.title_size)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Sélectionnez vos périphériques (1 track par source) et générez un ticket privé ou public.",
                    )
                    .size(layout.body_size)
                    .color(theme::TEXT_MUTED),
                );

                let remaining = (ui.available_height() - layout.btn_h).max(12.0);
                ui.add_space(remaining);

                if ui
                    .add_enabled(
                        can_continue,
                        action_button("Commencer un stream", theme::HALO_ORANGE, layout),
                    )
                    .clicked()
                {
                    let devices: Vec<CaptureDevice> = discover_connected_devices();
                    let share_sources = discover_share_sources();

                    *next_screen = Some(Screen::StreamerSetup {
                        visibility: StreamVisibility::Private,
                        devices,
                        share_enabled: false,
                        share_sources,
                        selected_share_idx: 0,
                        imported_video_path: None,
                        source_kind: StreamSourceKind::VideoFile,
                        selected_camera: None,
                        selected_microphone: None,
                        microphone_enabled: false,
                    });
                }
            });
        });
    });
}
