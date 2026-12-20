//! Ecran de connexion / premiere utilisation.

use crate::{
    app::{CoffreApp, KeyOrigin},
    theme,
    widgets::{check, field, link, primary_button, status_dot},
};
use coffre_core::keystore::Protection;
use eframe::egui::{self, vec2, Align, Layout, Margin, RichText};

impl CoffreApp {
    pub fn show_login(&mut self, ctx: &egui::Context) {
        let setup = self.is_setup();
        let logo = self.logo.id();
        let store_kind = self.store.kind();
        let fingerprint = self.key.as_ref().map(|k| k.fingerprint()).unwrap_or_default();
        let key_line = match &self.key_origin {
            KeyOrigin::Remembered => Some(format!("Clé reconnue sur cet ordinateur · {fingerprint}")),
            KeyOrigin::File(name) => Some(format!("Fichier clé chargé : {name} · {fingerprint}")),
            KeyOrigin::None => None,
        };
        let key_remembered = matches!(self.key_origin, KeyOrigin::Remembered);
        let mut pick = false;
        let mut submit = false;

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(((ui.available_height() - 560.0) / 2.0).max(24.0));
                        egui::Frame::none()
                            .fill(theme::PANEL)
                            .stroke(egui::Stroke::new(1.0, theme::BORDER))
                            .rounding(8.0)
                            .inner_margin(Margin::same(28.0))
                            .show(ui, |ui| {
                                ui.set_width(316.0);
                                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                    ui.set_width(316.0);
                                    ui.horizontal(|ui| {
                                        ui.add(egui::Image::new((logo, vec2(40.0, 40.0))));
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 0.0;
                                            ui.label(theme::bold("Coffre").size(20.0));
                                            ui.label(
                                                RichText::new("Gestionnaire de mots de passe")
                                                    .size(12.5)
                                                    .color(theme::DIM),
                                            );
                                        });
                                    });
                                    ui.add_space(10.0);
                                    ui.separator();
                                    ui.add_space(6.0);

                                    if let Some(fatal) = &self.fatal {
                                        ui.colored_label(theme::RED, fatal);
                                        return;
                                    }

                                    if setup {
                                        ui.label(theme::medium("Première utilisation").size(14.0));
                                        ui.label(
                                        RichText::new(
                                            "Choisissez un identifiant et un mot de passe (12 caractères minimum). \
                                             Un fichier clé sera généré : rangez-en deux copies sur des clés USB. \
                                             Sans lui ou sans vos identifiants, les données sont irrécupérables.",
                                        )
                                        .size(12.5)
                                        .color(theme::DIM),
                                    );
                                    } else {
                                        match &key_line {
                                            Some(t) => status_dot(ui, t, theme::ACCENT),
                                            None => {
                                                status_dot(ui, "Fichier clé requis sur cet ordinateur", theme::WARN)
                                            }
                                        }
                                        let label = if key_line.is_some() {
                                            "Utiliser un autre fichier clé"
                                        } else {
                                            "Choisir le fichier clé…"
                                        };
                                        if link(ui, label).clicked() {
                                            pick = true;
                                        }
                                    }
                                    ui.add_space(4.0);

                                    let r_user = field(ui, "Identifiant", &mut self.form.user, false);
                                    let r_pass = field(ui, "Mot de passe", &mut self.form.pass, true);
                                    let enter = |r: &egui::Response| {
                                        r.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter))
                                    };
                                    let mut pressed = enter(&r_user) || enter(&r_pass);
                                    if setup {
                                        let r_conf =
                                            field(ui, "Confirmer le mot de passe", &mut self.form.confirm, true);
                                        pressed |= enter(&r_conf);
                                    }

                                    if store_kind.can_remember() && !key_remembered {
                                        ui.add_space(2.0);
                                        check(ui, &mut self.remember, "Mémoriser la clé sur cet ordinateur");
                                        let color = match store_kind.protection() {
                                            Protection::Strong => theme::ACCENT,
                                            _ => theme::WARN,
                                        };
                                        let hint = if store_kind.protection() == Protection::Strong {
                                            store_kind.label().to_string()
                                        } else {
                                            format!("{} · disque chiffré conseillé", store_kind.label())
                                        };
                                        status_dot(ui, &hint, color);
                                    }

                                    ui.collapsing(
                                        RichText::new("Avancé : chemin saisi à la main")
                                            .size(12.5)
                                            .color(theme::MUTED),
                                        |ui| {
                                            ui.label(
                                        RichText::new(if setup {
                                            "Où enregistrer le fichier clé (sinon, une fenêtre s'ouvre)."
                                        } else {
                                            "Chemin du fichier .key (si le sélecteur de fichiers est indisponible)."
                                        })
                                        .size(12.0)
                                        .color(theme::MUTED),
                                    );
                                            ui.add(
                                                egui::TextEdit::singleline(&mut self.form.key_path)
                                                    .desired_width(f32::INFINITY),
                                            );
                                        },
                                    );

                                    if !self.form.error.is_empty() {
                                        ui.add_space(2.0);
                                        ui.label(RichText::new(&self.form.error).size(13.0).color(theme::RED));
                                    }
                                    if !self.form.notice.is_empty() {
                                        ui.label(RichText::new(&self.form.notice).size(12.5).color(theme::DIM));
                                    }
                                    ui.add_space(6.0);
                                    let label = if setup { "Créer le coffre" } else { "Ouvrir" };
                                    if primary_button(ui, label).clicked() || pressed {
                                        submit = true;
                                    }
                                });
                            });
                    });
                });
            });

        if pick {
            self.pick_key_file();
        }
        if submit {
            self.submit();
        }
    }
}
