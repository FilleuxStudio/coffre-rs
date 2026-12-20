//! Ecran du registre : tableau editable, generateur, gestion du compte.

use crate::{
    app::{CoffreApp, KeyOrigin},
    icons::Icon,
    theme,
    widgets::{check, field, icon_button, link, status_dot, toolbar_button, Style},
};
use coffre_core::{
    generator::{self, GenOptions},
    keystore::Protection,
    model::{Entry, VaultData},
    session::Session,
};
use eframe::egui::{self, vec2, Align, Align2, Layout, Margin, RichText};
use egui_extras::{Column, TableBuilder};
use std::{collections::HashSet, time::Instant};
use zeroize::Zeroize;

pub struct Status {
    pub text: String,
    pub is_error: bool,
}

pub struct VaultState {
    pub session: Session,
    pub data: VaultData,
    pub revealed: HashSet<usize>,
    pub filter: String,
    pub dirty: bool,
    pub status: Option<Status>,
    pub last_activity: Instant,
    pub gen_opts: GenOptions,
    pub gen_preview: String,
    pub show_gen: bool,
    pub show_account: bool,
    pub acc_user: String,
    pub acc_pass: String,
    pub acc_confirm: String,
    pub acc_error: String,
    pub confirm_delete: Option<usize>,
}

impl VaultState {
    pub fn new(session: Session, data: VaultData) -> Self {
        let gen_opts = GenOptions::default();
        VaultState {
            session,
            data,
            revealed: HashSet::new(),
            filter: String::new(),
            dirty: false,
            status: None,
            last_activity: Instant::now(),
            gen_preview: generator::generate(&gen_opts),
            gen_opts,
            show_gen: false,
            show_account: false,
            acc_user: String::new(),
            acc_pass: String::new(),
            acc_confirm: String::new(),
            acc_error: String::new(),
            confirm_delete: None,
        }
    }

    pub fn ok(&mut self, text: impl Into<String>) {
        self.status = Some(Status {
            text: text.into(),
            is_error: false,
        });
    }

    pub fn error(&mut self, text: impl Into<String>) {
        self.status = Some(Status {
            text: text.into(),
            is_error: true,
        });
    }
}

enum Action {
    Add,
    Save,
    Lock,
    ForgetKey,
    Toggle(usize),
    Copy(usize),
    Generate(usize),
    AskDelete(usize),
    ConfirmDelete(usize),
    CopyGenerated,
    ChangeCredentials,
}

fn bar_frame(top: bool) -> egui::Frame {
    let _ = top;
    egui::Frame::none()
        .fill(theme::PANEL)
        .stroke(egui::Stroke::new(1.0, theme::BORDER))
        .inner_margin(Margin::symmetric(14.0, 7.0))
}

fn header_label(ui: &mut egui::Ui, text: &str) {
    ui.label(theme::medium(text.to_uppercase()).size(11.0).color(theme::MUTED));
}

impl CoffreApp {
    pub fn show_vault(&mut self, ctx: &egui::Context) {
        let logo = self.logo.id();
        let kind = self.store.kind();
        let fingerprint = self.key.as_ref().map(|k| k.fingerprint()).unwrap_or_default();
        let remembered = matches!(self.key_origin, KeyOrigin::Remembered);
        let Some(v) = self.vault_mut() else { return };
        let mut actions: Vec<Action> = Vec::new();

        // ---- barre du haut ----
        egui::TopBottomPanel::top("bar").frame(bar_frame(true)).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Image::new((logo, vec2(22.0, 22.0))));
                ui.label(theme::bold("Coffre").size(15.0));
                ui.add_space(10.0);
                ui.add(
                    egui::TextEdit::singleline(&mut v.filter)
                        .hint_text(RichText::new("Rechercher").color(theme::MUTED))
                        .desired_width(240.0)
                        .margin(vec2(9.0, 5.0)),
                );
                ui.add_space(4.0);
                if toolbar_button(ui, Icon::Plus, "Ajouter", Style::Normal, true).clicked() {
                    actions.push(Action::Add);
                }
                if toolbar_button(ui, Icon::Dice, "Générateur", Style::Normal, true).clicked() {
                    v.show_gen = !v.show_gen;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if toolbar_button(ui, Icon::Lock, "Verrouiller", Style::Normal, true).clicked() {
                        actions.push(Action::Lock);
                    }
                    if icon_button(ui, Icon::Key, "Identifiant et mot de passe", false).clicked() {
                        v.show_account = true;
                    }
                    if toolbar_button(ui, Icon::Save, "Enregistrer", Style::Accent, v.dirty).clicked() {
                        actions.push(Action::Save);
                    }
                });
            });
        });

        // ---- barre du bas ----
        egui::TopBottomPanel::bottom("status")
            .frame(bar_frame(false))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let n = v.data.entries.len();
                    ui.label(
                        RichText::new(format!("{n} entrée{}", if n > 1 { "s" } else { "" }))
                            .color(theme::MUTED)
                            .size(12.0),
                    );
                    ui.add_space(8.0);
                    if v.dirty {
                        status_dot(ui, "Modifications non enregistrées", theme::WARN);
                    } else if let Some(s) = &v.status {
                        status_dot(ui, &s.text, if s.is_error { theme::RED } else { theme::ACCENT });
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if remembered {
                            if link(ui, "Oublier la clé ici").clicked() {
                                actions.push(Action::ForgetKey);
                            }
                            let col = if kind.protection() == Protection::Strong {
                                theme::ACCENT
                            } else {
                                theme::WARN
                            };
                            status_dot(ui, &format!("Clé {fingerprint} · {}", kind.label()), col);
                        } else {
                            status_dot(ui, &format!("Clé {fingerprint} · non mémorisée"), theme::MUTED);
                        }
                    });
                });
            });

        // ---- registre ----
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(Margin::symmetric(14.0, 10.0)),
            )
            .show(ctx, |ui| {
                if v.data.entries.is_empty() {
                    ui.add_space(ui.available_height() / 3.0);
                    ui.vertical_centered(|ui| {
                        ui.label(theme::bold("Aucune entrée").size(17.0));
                        ui.label(
                            RichText::new("Ajoutez un site, un identifiant et un mot de passe.").color(theme::DIM),
                        );
                        ui.add_space(6.0);
                        if toolbar_button(ui, Icon::Plus, "Ajouter une entrée", Style::Accent, true).clicked() {
                            actions.push(Action::Add);
                        }
                    });
                    return;
                }

                let needle = v.filter.to_lowercase();
                let visible: Vec<usize> = v
                    .data
                    .entries
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.matches(&needle))
                    .map(|(i, _)| i)
                    .collect();
                let mut changed = false;
                let entries = &mut v.data.entries;
                let revealed = &v.revealed;

                TableBuilder::new(ui)
                    .striped(true)
                    .resizable(false)
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .column(Column::remainder().at_least(90.0).clip(true))
                    .column(Column::remainder().at_least(90.0).clip(true))
                    .column(Column::remainder().at_least(90.0).clip(true))
                    .column(Column::remainder().at_least(90.0).clip(true))
                    .column(Column::exact(124.0))
                    .header(26.0, |mut h| {
                        for t in ["Site", "Identifiant", "Mot de passe", "Notes", ""] {
                            h.col(|ui| header_label(ui, t));
                        }
                    })
                    .body(|body| {
                        body.rows(34.0, visible.len(), |mut row| {
                            let i = visible[row.index()];
                            let shown = revealed.contains(&i);
                            let e: &mut Entry = &mut entries[i];
                            let edit = |ui: &mut egui::Ui, s: &mut String, pw: bool, mono: bool| {
                                let mut t = egui::TextEdit::singleline(s)
                                    .password(pw)
                                    .desired_width(f32::INFINITY)
                                    .margin(vec2(8.0, 5.0));
                                if mono {
                                    t = t.font(egui::TextStyle::Monospace);
                                }
                                ui.add(t).changed()
                            };
                            row.col(|ui| changed |= edit(ui, &mut e.site, false, false));
                            row.col(|ui| changed |= edit(ui, &mut e.login, false, false));
                            row.col(|ui| changed |= edit(ui, &mut e.password, !shown, shown));
                            row.col(|ui| changed |= edit(ui, &mut e.notes, false, false));
                            row.col(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                let (icon, tip) = if shown {
                                    (Icon::EyeOff, "Masquer")
                                } else {
                                    (Icon::Eye, "Afficher")
                                };
                                if icon_button(ui, icon, tip, false).clicked() {
                                    actions.push(Action::Toggle(i));
                                }
                                if icon_button(ui, Icon::Copy, "Copier le mot de passe", false).clicked() {
                                    actions.push(Action::Copy(i));
                                }
                                if icon_button(ui, Icon::Dice, "Générer un nouveau mot de passe", false).clicked() {
                                    actions.push(Action::Generate(i));
                                }
                                if icon_button(ui, Icon::Trash, "Supprimer la ligne", true).clicked() {
                                    actions.push(Action::AskDelete(i));
                                }
                            });
                        });
                    });
                if changed {
                    v.dirty = true;
                }
            });

        // ---- fenetre : generateur ----
        let mut open = v.show_gen;
        egui::Window::new(theme::bold("Générateur").size(14.0))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::RIGHT_TOP, vec2(-14.0, 58.0))
            .show(ctx, |ui| {
                ui.set_width(300.0);
                ui.spacing_mut().slider_width = 170.0;
                let mut regen = false;
                regen |= ui
                    .add(
                        egui::Slider::new(&mut v.gen_opts.length, generator::MIN_LEN..=generator::MAX_LEN)
                            .text("Longueur"),
                    )
                    .changed();
                regen |= check(ui, &mut v.gen_opts.lower, "Minuscules").changed();
                regen |= check(ui, &mut v.gen_opts.upper, "Majuscules").changed();
                regen |= check(ui, &mut v.gen_opts.digits, "Chiffres").changed();
                regen |= check(ui, &mut v.gen_opts.symbols, "Symboles").changed();
                regen |= check(ui, &mut v.gen_opts.avoid_ambiguous, "Éviter les caractères ambigus").changed();
                if regen {
                    v.gen_preview = generator::generate(&v.gen_opts);
                }
                egui::Frame::none()
                    .fill(theme::BG_DEEP)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER))
                    .rounding(5.0)
                    .inner_margin(Margin::same(9.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::Label::new(RichText::new(&v.gen_preview).monospace().color(theme::ACCENT))
                                .wrap()
                                .selectable(true),
                        );
                    });
                ui.label(
                    RichText::new(format!(
                        "Environ {:.0} bits d'entropie",
                        generator::entropy_bits(&v.gen_opts)
                    ))
                    .color(theme::MUTED)
                    .size(12.0),
                );
                ui.horizontal(|ui| {
                    if toolbar_button(ui, Icon::Dice, "Régénérer", Style::Normal, true).clicked() {
                        v.gen_preview = generator::generate(&v.gen_opts);
                    }
                    if toolbar_button(ui, Icon::Copy, "Copier", Style::Accent, true).clicked() {
                        actions.push(Action::CopyGenerated);
                    }
                });
            });
        v.show_gen = open;

        // ---- fenetre : compte ----
        let mut open = v.show_account;
        let mut close_account = false;
        egui::Window::new(theme::bold("Identifiant et mot de passe").size(14.0))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.label(
                    RichText::new(
                        "Le fichier clé reste le même. Les données sont rechiffrées avec les nouveaux identifiants.",
                    )
                    .color(theme::DIM)
                    .size(12.5),
                );
                field(ui, "Nouvel identifiant", &mut v.acc_user, false);
                field(ui, "Nouveau mot de passe", &mut v.acc_pass, true);
                field(ui, "Confirmer le mot de passe", &mut v.acc_confirm, true);
                if !v.acc_error.is_empty() {
                    ui.label(RichText::new(&v.acc_error).color(theme::RED).size(13.0));
                }
                ui.horizontal(|ui| {
                    if toolbar_button(ui, Icon::Key, "Appliquer", Style::Accent, true).clicked() {
                        actions.push(Action::ChangeCredentials);
                    }
                    if toolbar_button(ui, Icon::Lock, "Annuler", Style::Normal, true).clicked() {
                        close_account = true;
                    }
                });
            });
        v.show_account = open && !close_account;
        if !v.show_account && !actions.iter().any(|a| matches!(a, Action::ChangeCredentials)) {
            v.acc_user.zeroize();
            v.acc_pass.zeroize();
            v.acc_confirm.zeroize();
            v.acc_error.clear();
        }

        // ---- fenetre : confirmation de suppression ----
        if let Some(i) = v.confirm_delete {
            let name = v.data.entries.get(i).map(|e| e.site.clone()).unwrap_or_default();
            egui::Window::new(theme::bold("Supprimer cette ligne ?").size(14.0))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    let shown = if name.trim().is_empty() {
                        "(sans nom)"
                    } else {
                        name.as_str()
                    };
                    ui.label(format!("« {shown} » sera supprimée définitivement."));
                    ui.horizontal(|ui| {
                        let del = egui::Button::new(theme::medium("Supprimer").color(theme::BG_DEEP))
                            .fill(theme::RED)
                            .stroke(egui::Stroke::NONE);
                        if ui.add(del).clicked() {
                            actions.push(Action::ConfirmDelete(i));
                        }
                        if ui.button("Annuler").clicked() {
                            v.confirm_delete = None;
                        }
                    });
                });
        }

        self.apply(ctx, actions);
    }

    fn apply(&mut self, ctx: &egui::Context, actions: Vec<Action>) {
        for action in actions {
            match action {
                Action::Save => {
                    self.save();
                }
                Action::Lock => {
                    self.lock();
                }
                Action::ForgetKey => self.forget_key(),
                Action::ChangeCredentials => {
                    let Some(v) = self.vault_mut() else { continue };
                    let (u, p, c) = (v.acc_user.clone(), v.acc_pass.clone(), v.acc_confirm.clone());
                    let r = self.change_credentials(&u, &p, &c);
                    if let Some(v) = self.vault_mut() {
                        match r {
                            Ok(()) => {
                                v.show_account = false;
                                v.acc_user.zeroize();
                                v.acc_pass.zeroize();
                                v.acc_confirm.zeroize();
                                v.acc_error.clear();
                            }
                            Err(e) => v.acc_error = e,
                        }
                    }
                }
                other => {
                    let Some(v) = self.vault_mut() else { continue };
                    match other {
                        Action::Add => {
                            v.filter.clear();
                            v.data.entries.push(Entry::default());
                            v.dirty = true;
                        }
                        Action::Toggle(i) => {
                            if !v.revealed.remove(&i) {
                                v.revealed.insert(i);
                            }
                        }
                        Action::Copy(i) => {
                            if let Some(e) = v.data.entries.get(i) {
                                ctx.copy_text(e.password.clone());
                                v.ok("Mot de passe copié. Pensez à vider le presse-papiers ensuite.");
                            }
                        }
                        Action::Generate(i) => {
                            let pw = generator::generate(&v.gen_opts);
                            if let Some(e) = v.data.entries.get_mut(i) {
                                e.password = pw;
                                v.revealed.insert(i);
                                v.dirty = true;
                            }
                        }
                        Action::AskDelete(i) => v.confirm_delete = Some(i),
                        Action::ConfirmDelete(i) => {
                            if i < v.data.entries.len() {
                                v.data.entries.remove(i);
                                v.revealed.clear();
                                v.dirty = true;
                            }
                            v.confirm_delete = None;
                        }
                        Action::CopyGenerated => {
                            ctx.copy_text(v.gen_preview.clone());
                            v.ok("Mot de passe généré copié.");
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
