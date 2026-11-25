use eframe::egui::{self, Color32, Margin, Rounding, Shadow, Stroke, Vec2};

// Palette Opsys (Dark Slate + Indigo/Émeraude + Rouge)
pub const BG_APP: Color32 = Color32::from_rgb(15, 17, 23);
pub const BG_SURFACE: Color32 = Color32::from_rgb(24, 28, 38);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(33, 39, 53);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(48, 56, 74);

pub const ACCENT_PRIMARY: Color32 = Color32::from_rgb(99, 102, 241);
pub const ACCENT_STREAM: Color32 = Color32::from_rgb(16, 185, 129);
pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);

/// Applique le thème global au démarrage dans main.rs
pub fn apply_opsys_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();

    visuals.panel_fill = BG_APP;
    visuals.window_fill = BG_SURFACE;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.window_rounding = Rounding::same(12.0);
    visuals.window_shadow = Shadow {
        offset: Vec2::new(0.0, 8.0),
        blur: 24.0,
        spread: 0.0,
        color: Color32::from_black_alpha(110),
    };

    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.rounding = Rounding::same(8.0);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(44, 52, 70);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_PRIMARY);
    visuals.widgets.hovered.rounding = Rounding::same(8.0);

    visuals.widgets.active.bg_fill = ACCENT_PRIMARY;
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    visuals.widgets.active.rounding = Rounding::same(8.0);

    visuals.selection.bg_fill = ACCENT_PRIMARY.linear_multiply(0.35);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_PRIMARY);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(16.0, 10.0);
    style.spacing.text_edit_width = 360.0;
    ctx.set_style(style);
}

/// Conteneur carte pour encadrer les formulaires et blocs d'action
pub fn card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(BG_SURFACE)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(14.0))
        .inner_margin(Margin::same(28.0))
}

/// Bouton principal coloré
pub fn primary_button(label: &str, color: Color32, size: Vec2) -> egui::Button<'_> {
    egui::Button::new(
        egui::RichText::new(label)
            .strong()
            .size(15.0)
            .color(Color32::WHITE),
    )
    .fill(color)
    .rounding(Rounding::same(10.0))
    .min_size(size)
}

/// Petit badge pillule (ex: "EN DIRECT", "PRIVÉ", "PUBLIC")
pub fn status_badge(ui: &mut egui::Ui, text: &str, bg: Color32) {
    egui::Frame::none()
        .fill(bg.linear_multiply(0.22))
        .stroke(Stroke::new(1.0_f32, bg))
        .rounding(Rounding::same(20.0))
        .inner_margin(Margin::symmetric(10.0, 4.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).strong().size(12.0).color(bg));
        });
}