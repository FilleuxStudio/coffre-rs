//! Composants reutilisables, volontairement discrets : aplats, filets fins, petits arrondis.

use crate::{
    icons::{self, Icon},
    theme,
};
use eframe::egui::{self, pos2, vec2, Color32, FontId, Response, RichText, Rounding, Sense, Stroke, Ui};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Fantome : pas de fond tant qu'on ne le survole pas.
    Normal,
    /// Action principale : aplat vert.
    Accent,
}

/// Bouton carre avec icone seule et info-bulle.
pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, danger: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(rect, 5.0, theme::PANEL_HI);
    }
    let color = match (hovered, danger) {
        (true, true) => theme::RED,
        (true, false) => theme::TEXT,
        _ => theme::MUTED,
    };
    icons::paint(ui.painter(), rect.shrink(7.0), icon, color);
    resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Bouton de barre d'outils : icone + texte.
pub fn toolbar_button(ui: &mut Ui, icon: Icon, label: &str, style: Style, enabled: bool) -> Response {
    let font = FontId::new(13.5, theme::medium_family());
    let measure = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), theme::DIM);
    let (pad, icon_size, gap) = (10.0, 14.0, 7.0);
    let size = vec2(pad * 2.0 + icon_size + gap + measure.size().x, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let hovered = enabled && resp.hovered();

    let off = theme::MUTED.gamma_multiply(0.7);
    let (fill, fg) = match (style, enabled, hovered) {
        (Style::Accent, true, true) => (theme::ACCENT.gamma_multiply(1.1), theme::BG_DEEP),
        (Style::Accent, true, false) => (theme::ACCENT, theme::BG_DEEP),
        (Style::Accent, false, _) => (theme::PANEL_HI, off),
        (Style::Normal, true, true) => (theme::PANEL_HI, theme::TEXT),
        (Style::Normal, true, false) => (Color32::TRANSPARENT, theme::DIM),
        (Style::Normal, false, _) => (Color32::TRANSPARENT, off),
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, fg);
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(5.0), fill);
    let icon_rect = egui::Rect::from_min_size(
        pos2(rect.min.x + pad, rect.center().y - icon_size / 2.0),
        vec2(icon_size, icon_size),
    );
    icons::paint(p, icon_rect, icon, fg);
    p.galley(
        pos2(icon_rect.max.x + gap, rect.center().y - galley.size().y / 2.0),
        galley,
        fg,
    );
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Bouton principal pleine largeur.
pub fn primary_button(ui: &mut Ui, label: &str) -> Response {
    let resp = ui.add_sized(
        [ui.available_width(), 36.0],
        egui::Button::new(theme::bold(label).size(14.5).color(theme::BG_DEEP))
            .fill(theme::ACCENT)
            .stroke(Stroke::NONE)
            .rounding(5.0),
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Petit lien discret (texte cliquable).
pub fn link(ui: &mut Ui, text: &str) -> Response {
    let resp = ui.add(egui::Label::new(RichText::new(text).size(12.5).color(theme::DIM)).sense(Sense::click()));
    if resp.hovered() {
        ui.painter().line_segment(
            [resp.rect.left_bottom(), resp.rect.right_bottom()],
            Stroke::new(1.0, theme::DIM),
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Pastille de couleur + texte : l'etat, sans bruit visuel (dessin direct, independant du sens du layout).
pub fn status_dot(ui: &mut Ui, text: &str, color: Color32) {
    let wrap = (ui.available_width() - 14.0).max(60.0);
    let galley = ui
        .painter()
        .layout(text.to_owned(), FontId::proportional(12.5), theme::DIM, wrap);
    let size = vec2(14.0 + galley.size().x, galley.size().y.max(16.0));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.circle_filled(pos2(rect.min.x + 4.0, rect.center().y), 3.5, color);
    p.galley(
        pos2(rect.min.x + 14.0, rect.center().y - galley.size().y / 2.0),
        galley,
        theme::DIM,
    );
}

/// Champ avec son libelle au-dessus.
pub fn field(ui: &mut Ui, label: &str, text: &mut String, password: bool) -> Response {
    ui.label(RichText::new(label).size(12.5).color(theme::DIM));
    ui.add(
        egui::TextEdit::singleline(text)
            .password(password)
            .desired_width(f32::INFINITY)
            .margin(vec2(9.0, 7.0)),
    )
}

/// Case a cocher au texte regulier (le style "bouton" d'egui est trop gras ici).
pub fn check(ui: &mut Ui, value: &mut bool, label: &str) -> Response {
    ui.checkbox(value, RichText::new(label).text_style(egui::TextStyle::Body).size(13.5))
}
