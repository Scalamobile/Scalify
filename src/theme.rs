//! Scalify's own palette: deep ink background with a warm "ember" accent.
use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals};

pub const BG: Color32 = Color32::from_rgb(0x0B, 0x0C, 0x11);
pub const SURFACE: Color32 = Color32::from_rgb(0x15, 0x16, 0x1E);
pub const SURFACE_HI: Color32 = Color32::from_rgb(0x20, 0x21, 0x2C);
pub const SURFACE_HOVER: Color32 = Color32::from_rgb(0x2A, 0x2B, 0x38);
pub const TEXT: Color32 = Color32::from_rgb(0xF3, 0xF1, 0xEE);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x9C, 0x9A, 0xA8);
pub const ACCENT: Color32 = Color32::from_rgb(0xFF, 0x6B, 0x4A);
pub const ACCENT_HI: Color32 = Color32::from_rgb(0xFF, 0x8A, 0x6E);

/// Width below which the mobile layout is used.
pub const MOBILE_BREAKPOINT: f32 = 760.0;

pub fn apply(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = SURFACE_HI;
    visuals.extreme_bg_color = SURFACE_HI;
    visuals.faint_bg_color = SURFACE;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = ACCENT.gamma_multiply(0.5);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.hyperlink_color = ACCENT_HI;

    let r = CornerRadius::same(8);
    for w in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        w.corner_radius = r;
    }
    visuals.widgets.inactive.weak_bg_fill = SURFACE_HI;
    visuals.widgets.inactive.bg_fill = SURFACE_HI;
    visuals.widgets.hovered.weak_bg_fill = SURFACE_HOVER;
    visuals.widgets.hovered.bg_fill = SURFACE_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.active.weak_bg_fill = SURFACE_HOVER;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, SURFACE_HI);
    ctx.set_visuals(visuals);

    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.scroll.floating = true;
        style.text_styles = [
            (TextStyle::Heading, FontId::new(26.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(14.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
        ]
        .into();
    });
}
