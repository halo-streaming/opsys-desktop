use eframe::egui::{self, Color32, Margin, Rounding, Shadow, Stroke, Vec2};

// Palette HALO (Noir orbital + Ambre / Orange incandescent + Cuivre)
pub const BG_APP: Color32 = Color32::from_rgb(8, 8, 10);             // Noir profond #08080A
pub const BG_SURFACE: Color32 = Color32::from_rgb(18, 16, 15);       // Charbon chaud #12100F
pub const BG_ELEVATED: Color32 = Color32::from_rgb(29, 24, 20);      // Brun/charbon élevé #1D1814
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(66, 46, 30);    // Bordure cuivrée discrète #422E1E

pub const HALO_ORANGE: Color32 = Color32::from_rgb(249, 115, 22);    // Orange vif #F97316
pub const HALO_AMBER: Color32 = Color32::from_rgb(245, 158, 11);     // Ambre / Or #F59E0B
pub const HALO_GLOW: Color32 = Color32::from_rgb(254, 215, 170);     // Reflet chaud #FED7AA
pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);          // Rouge alerte #EF4444

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(250, 247, 245);  // Blanc chaud #FAF7F5
pub const TEXT_MUTED: Color32 = Color32::from_rgb(168, 156, 145);    // Gris sable #A89C91

/// Applique le thème HALO au démarrage dans main.rs
pub fn apply_opsys_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();

    visuals.panel_fill = BG_APP;
    visuals.window_fill = BG_SURFACE;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.window_rounding = Rounding::same(14.0);
    visuals.window_shadow = Shadow {
        offset: Vec2::new(0.0, 10.0),
        blur: 28.0,
        spread: 0.0,
        color: Color32::from_black_alpha(150),
    };

    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.rounding = Rounding::same(10.0);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.rounding = Rounding::same(10.0);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(48, 34, 22);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, HALO_GLOW);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, HALO_ORANGE);
    visuals.widgets.hovered.rounding = Rounding::same(10.0);

    visuals.widgets.active.bg_fill = HALO_ORANGE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::from_rgb(15, 10, 6));
    visuals.widgets.active.rounding = Rounding::same(10.0);

    visuals.selection.bg_fill = HALO_ORANGE.linear_multiply(0.32);
    visuals.selection.stroke = Stroke::new(1.0_f32, HALO_AMBER);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(16.0, 10.0);
    style.spacing.text_edit_width = 360.0;
    ctx.set_style(style);
}

/// Carte sombre avec liseré cuivré/ambré
pub fn card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(BG_SURFACE)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(16.0))
        .inner_margin(Margin::same(26.0))
        .shadow(Shadow {
            offset: Vec2::new(0.0, 6.0),
            blur: 20.0,
            spread: 0.0,
            color: Color32::from_black_alpha(120),
        })
}

/// Bouton principal aux couleurs HALO (texte sombre lisible sur orange/ambre)
pub fn primary_button(label: &str, accent: Color32, size: Vec2) -> egui::Button<'_> {
    let text_color = if accent == DANGER {
        Color32::WHITE
    } else {
        Color32::from_rgb(15, 10, 6)
    };

    egui::Button::new(
        egui::RichText::new(label)
            .strong()
            .size(15.0)
            .color(text_color),
    )
    .fill(accent)
    .rounding(Rounding::same(10.0))
    .min_size(size)
}

/// Badge pillule sémantique
pub fn status_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::none()
        .fill(color.linear_multiply(0.18))
        .stroke(Stroke::new(1.0_f32, color))
        .rounding(Rounding::same(20.0))
        .inner_margin(Margin::symmetric(10.0, 4.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).strong().size(12.0).color(color));
        });
}