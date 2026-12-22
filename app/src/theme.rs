//! Palette graphite + vert, police IBM Plex, style plat (aplats, filets fins, petits arrondis).

use eframe::egui::{self, vec2, Color32, FontFamily, FontId, RichText, Rounding, Shadow, Stroke, TextStyle};

pub const BG_DEEP: Color32 = Color32::from_rgb(0x0b, 0x0d, 0x10);
pub const BG: Color32 = Color32::from_rgb(0x0e, 0x11, 0x14);
pub const PANEL: Color32 = Color32::from_rgb(0x15, 0x19, 0x1d);
pub const PANEL_HI: Color32 = Color32::from_rgb(0x1d, 0x22, 0x27);
pub const BORDER: Color32 = Color32::from_rgb(0x26, 0x2c, 0x32);
pub const BORDER_HI: Color32 = Color32::from_rgb(0x38, 0x40, 0x48);
pub const TEXT: Color32 = Color32::from_rgb(0xe6, 0xe8, 0xea);
pub const DIM: Color32 = Color32::from_rgb(0x9a, 0xa1, 0xa9);
pub const MUTED: Color32 = Color32::from_rgb(0x6b, 0x73, 0x7b);
pub const ACCENT: Color32 = Color32::from_rgb(0x3f, 0xcf, 0x8e);
pub const WARN: Color32 = Color32::from_rgb(0xd9, 0xa4, 0x41);
pub const RED: Color32 = Color32::from_rgb(0xe5, 0x64, 0x5f);

pub fn medium_family() -> FontFamily {
    FontFamily::Name("medium".into())
}

pub fn semibold_family() -> FontFamily {
    FontFamily::Name("semibold".into())
}

/// Texte en semi-gras (egui n'a pas de vrai gras : on utilise la police semi-grasse).
pub fn bold(text: impl Into<String>) -> RichText {
    RichText::new(text).family(semibold_family())
}

pub fn medium(text: impl Into<String>) -> RichText {
    RichText::new(text).family(medium_family())
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let faces: [(&str, &'static [u8]); 4] = [
        ("plex", include_bytes!("../../assets/fonts/IBMPlexSans-Regular.ttf")),
        (
            "plex-medium",
            include_bytes!("../../assets/fonts/IBMPlexSans-Medium.ttf"),
        ),
        (
            "plex-semibold",
            include_bytes!("../../assets/fonts/IBMPlexSans-SemiBold.ttf"),
        ),
        (
            "plex-mono",
            include_bytes!("../../assets/fonts/IBMPlexMono-Regular.ttf"),
        ),
    ];
    for (name, bytes) in faces {
        fonts.font_data.insert(name.into(), egui::FontData::from_static(bytes));
    }
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "plex".into());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "plex-mono".into());
    fonts
        .families
        .insert(medium_family(), vec!["plex-medium".into(), "plex".into()]);
    fonts
        .families
        .insert(semibold_family(), vec!["plex-semibold".into(), "plex".into()]);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx);

    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = BG_DEEP; // fond des champs de saisie
    v.faint_bg_color = Color32::from_rgb(0x11, 0x14, 0x18); // lignes alternées
    v.window_stroke = Stroke::new(1.0_f32, BORDER_HI);
    v.window_rounding = Rounding::same(8.0);
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = ACCENT.gamma_multiply(0.28);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);

    let round = Rounding::same(5.0);
    let w = &mut v.widgets;
    for s in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        s.rounding = round;
        s.expansion = 0.0;
    }
    w.noninteractive.bg_fill = PANEL;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    w.inactive.bg_fill = PANEL_HI;
    w.inactive.weak_bg_fill = PANEL_HI;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    w.hovered.bg_fill = Color32::from_rgb(0x24, 0x2a, 0x30);
    w.hovered.weak_bg_fill = Color32::from_rgb(0x24, 0x2a, 0x30);
    w.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_HI);
    w.active.bg_fill = Color32::from_rgb(0x2b, 0x32, 0x39);
    w.active.weak_bg_fill = Color32::from_rgb(0x2b, 0x32, 0x39);
    w.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.button_padding = vec2(10.0, 4.0);
        s.spacing.interact_size = vec2(36.0, 28.0);
        s.text_styles
            .insert(TextStyle::Heading, FontId::new(21.0, semibold_family()));
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles
            .insert(TextStyle::Button, FontId::new(13.5, medium_family()));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
        s.text_styles.insert(TextStyle::Monospace, FontId::monospace(13.5));
    });
}
