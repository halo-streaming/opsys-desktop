use eframe::egui::{self, Color32, Margin, Rounding, Shadow, Stroke, Vec2};

pub const BG_APP: Color32 = Color32::from_rgb(9, 9, 11);
pub const BG_SURFACE: Color32 = Color32::from_rgb(19, 17, 16);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(28, 23, 20);
pub const BG_HOVER: Color32 = Color32::from_rgb(42, 31, 22);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(56, 41, 29);
pub const BORDER_ACCENT: Color32 = Color32::from_rgb(249, 115, 22);

pub const HALO_ORANGE: Color32 = Color32::from_rgb(249, 115, 22);
pub const HALO_AMBER: Color32 = Color32::from_rgb(245, 158, 11);
pub const HALO_GLOW: Color32 = Color32::from_rgb(255, 224, 178);
pub const DANGER: Color32 = Color32::from_rgb(239, 68, 68);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(250, 250, 250);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(161, 152, 144);

pub fn apply_opsys_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();

    visuals.panel_fill = BG_APP;
    visuals.window_fill = BG_SURFACE;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.window_rounding = Rounding::same(16.0);
    visuals.window_shadow = Shadow {
        offset: Vec2::new(0.0, 12.0),
        blur: 32.0,
        spread: 0.0,
        color: Color32::from_black_alpha(170),
    };

    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.rounding = Rounding::same(10.0);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.rounding = Rounding::same(10.0);

    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, HALO_GLOW);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, HALO_ORANGE);
    visuals.widgets.hovered.rounding = Rounding::same(10.0);

    visuals.widgets.active.bg_fill = HALO_ORANGE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::from_rgb(14, 10, 6));
    visuals.widgets.active.rounding = Rounding::same(10.0);

    visuals.selection.bg_fill = HALO_ORANGE.linear_multiply(0.28);
    visuals.selection.stroke = Stroke::new(1.0_f32, HALO_AMBER);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.window_margin = Margin::same(16.0);
    style.spacing.text_edit_width = 360.0;
    ctx.set_style(style);
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(BG_SURFACE.linear_multiply(0.94))
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(18.0))
        .inner_margin(Margin::same(28.0))
        .shadow(Shadow {
            offset: Vec2::new(0.0, 8.0),
            blur: 24.0,
            spread: 0.0,
            color: Color32::from_black_alpha(135),
        })
}

pub fn primary_button(label: &str, accent: Color32, size: Vec2) -> egui::Button<'_> {
    let text_color = if accent == DANGER {
        Color32::WHITE
    } else {
        Color32::from_rgb(14, 10, 6)
    };

    egui::Button::new(
        egui::RichText::new(label)
            .strong()
            .size(14.5)
            .color(text_color),
    )
    .fill(accent)
    .rounding(Rounding::same(11.0))
    .min_size(size)
}

pub fn status_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::none()
        .fill(color.linear_multiply(0.16))
        .stroke(Stroke::new(1.0_f32, color.linear_multiply(0.85)))
        .rounding(Rounding::same(99.0))
        .inner_margin(Margin::symmetric(12.0, 4.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).strong().size(11.5).color(color));
        });
}

/// Affiche le logo tel quel en arrière-plan à taille équilibrée avec une transparence douce
pub fn draw_logo_backdrop(
    ui: &egui::Ui,
    ctx: &egui::Context,
    logo_tex: &mut Option<egui::TextureHandle>,
    image_bytes: &[u8],
) {
    let tex = logo_tex.get_or_insert_with(|| {
        let img = image::load_from_memory(image_bytes)
            .expect("Impossible de décoder le logo")
            .to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        ctx.load_texture(
            "halo_bg_logo_raw",
            color_image,
            egui::TextureOptions::LINEAR,
        )
    });

    let rect = ui.max_rect();
    let painter = ui.painter_at(rect);
    let center_base = rect.center();

    let pointer_offset = ctx
        .input(|i| i.pointer.hover_pos())
        .map(|pos| {
            let nx = (pos.x - center_base.x) / rect.width().max(1.0);
            let ny = (pos.y - center_base.y) / rect.height().max(1.0);
            Vec2::new(-nx * 18.0, -ny * 12.0)
        })
        .unwrap_or(Vec2::ZERO);

    let [tex_w, tex_h] = tex.size();
    let aspect = tex_w as f32 / tex_h.max(1) as f32;

    let max_dim = (rect.width().min(rect.height()) * 0.56).max(170.0);
    let (draw_w, draw_h) = if aspect >= 1.0 {
        (max_dim, max_dim / aspect)
    } else {
        (max_dim * aspect, max_dim)
    };

    let logo_rect =
        egui::Rect::from_center_size(center_base + pointer_offset, Vec2::new(draw_w, draw_h));

    painter.image(
        tex.id(),
        logo_rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        Color32::from_white_alpha(52),
    );
}
