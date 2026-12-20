//! Etat de l'application et logique metier (aucun dessin ici : voir `login_view` / `vault_view`).

use crate::{theme, vault_view::VaultState};
use coffre_core::{
    container::Container,
    crypto,
    keyfile::KeyFile,
    keystore::{self, KeyStore},
    model::VaultData,
    session::{self, Session},
};
use eframe::egui;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use zeroize::Zeroize;

/// Verrouillage automatique apres cette duree sans activite.
const AUTO_LOCK: Duration = Duration::from_secs(5 * 60);

pub enum KeyOrigin {
    /// Pas de cle chargee.
    None,
    /// Retrouvee dans le stockage de cet ordinateur.
    Remembered,
    /// Chargee depuis un fichier .key (nom affiche).
    File(String),
}

#[derive(Default)]
pub struct LoginForm {
    pub user: String,
    pub pass: String,
    pub confirm: String,
    /// Chemin saisi a la main (secours si le selecteur de fichiers est indisponible).
    pub key_path: String,
    pub error: String,
    pub notice: String,
}

impl LoginForm {
    pub fn wipe_secrets(&mut self) {
        self.user.zeroize();
        self.pass.zeroize();
        self.confirm.zeroize();
    }
}

pub enum Screen {
    Login,
    Vault(Box<VaultState>),
}

pub struct CoffreApp {
    pub container: Container,
    pub store: Box<dyn KeyStore>,
    pub blob: Option<Vec<u8>>,
    pub vault_id: Option<String>,
    pub key: Option<KeyFile>,
    pub key_origin: KeyOrigin,
    pub remember: bool,
    pub form: LoginForm,
    pub screen: Screen,
    pub logo: egui::TextureHandle,
    /// Erreur bloquante (coffre illisible...).
    pub fatal: Option<String>,
}

fn load_logo(ctx: &egui::Context) -> egui::TextureHandle {
    let img = image::load_from_memory(include_bytes!("../../assets/icon.png"))
        .expect("icône intégrée invalide")
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    ctx.load_texture(
        "logo",
        egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()),
        egui::TextureOptions::LINEAR,
    )
}

impl CoffreApp {
    pub fn new(cc: &eframe::CreationContext<'_>, container: Container) -> Self {
        theme::apply(&cc.egui_ctx);
        let store = keystore::detect();

        let (blob, mut fatal) = match container.read() {
            Ok(b) => (b, None),
            Err(e) => (None, Some(e.to_string())),
        };
        let vault_id = blob.as_deref().and_then(crypto::vault_id);
        if blob.is_some() && vault_id.is_none() {
            fatal = Some("Le coffre contenu dans ce fichier est illisible.".into());
        }
        let remembered = vault_id.as_deref().and_then(|id| store.load(id).ok().flatten());
        let (key, key_origin) = match remembered {
            Some(k) => (Some(k), KeyOrigin::Remembered),
            None => (None, KeyOrigin::None),
        };

        CoffreApp {
            container,
            store,
            blob,
            vault_id,
            key,
            key_origin,
            remember: true,
            form: LoginForm::default(),
            screen: Screen::Login,
            logo: load_logo(&cc.egui_ctx),
            fatal,
        }
    }

    /// Aucun coffre dans ce fichier : premiere utilisation.
    pub fn is_setup(&self) -> bool {
        self.blob.is_none() && self.fatal.is_none()
    }

    // ---------- fichier cle ----------

    fn typed_path(&self) -> Option<PathBuf> {
        let t = self.form.key_path.trim().trim_matches('"');
        (!t.is_empty()).then(|| PathBuf::from(t))
    }

    pub fn pick_key_file(&mut self) {
        let path = self.typed_path().or_else(|| {
            rfd::FileDialog::new()
                .set_title("Choisissez votre fichier clé")
                .add_filter("Fichier clé", &["key"])
                .pick_file()
        });
        let Some(path) = path else {
            self.form.error = "Aucun fichier choisi.".into();
            return;
        };
        match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| KeyFile::parse(&t).map_err(|e| e.to_string()))
        {
            Ok(k) => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.key = Some(k);
                self.key_origin = KeyOrigin::File(name);
                self.form.error.clear();
            }
            Err(e) => self.form.error = format!("Lecture du fichier clé impossible : {e}"),
        }
    }

    // ---------- connexion / creation ----------

    pub fn submit(&mut self) {
        self.form.error.clear();
        self.form.notice.clear();
        if self.is_setup() {
            self.create_vault();
        } else {
            self.unlock_vault();
        }
    }

    fn create_vault(&mut self) {
        let f = &self.form;
        if let Err(e) = session::check_new_credentials(&f.user, &f.pass, &f.confirm) {
            self.form.error = e.to_string();
            return;
        }
        // 1) Generer le fichier cle et le faire enregistrer AVANT de creer le coffre.
        let key = KeyFile::generate();
        let path = self.typed_path().or_else(|| {
            rfd::FileDialog::new()
                .set_title("Enregistrez votre fichier clé (idéalement sur une clé USB)")
                .set_file_name("coffre.key")
                .add_filter("Fichier clé", &["key"])
                .save_file()
        });
        let Some(path) = path else {
            self.form.error = "Création annulée : le fichier clé doit être enregistré.".into();
            return;
        };
        if let Err(e) = std::fs::write(&path, key.to_text().as_bytes()) {
            self.form.error = format!("Impossible d'écrire le fichier clé : {e}");
            return;
        }
        let verified = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| KeyFile::parse(&t).ok())
            .is_some_and(|k| k.as_bytes() == key.as_bytes());
        if !verified {
            self.form.error = "Le fichier clé n'a pas pu être relu : choisissez un autre emplacement.".into();
            return;
        }
        // 2) Creer et ecrire le coffre.
        let result = Session::create(&self.form.user, &self.form.pass, &key).and_then(|s| {
            let data = VaultData::default();
            let blob = s.seal(&data)?;
            self.container.write(&blob)?;
            Ok((s, data, blob))
        });
        match result {
            Ok((s, data, blob)) => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.key = Some(key);
                self.key_origin = KeyOrigin::File(name);
                self.blob = Some(blob);
                self.vault_id = Some(s.vault_id());
                self.enter_vault(s, data, "Coffre créé. Gardez deux copies de votre fichier clé !");
            }
            Err(e) => self.form.error = e.to_string(),
        }
    }

    fn unlock_vault(&mut self) {
        let (Some(blob), Some(key)) = (self.blob.clone(), self.key.clone()) else {
            self.form.error = "Le fichier clé est requis.".into();
            return;
        };
        if self.form.user.trim().is_empty() || self.form.pass.is_empty() {
            self.form.error = "Identifiant et mot de passe requis.".into();
            return;
        }
        match Session::open(&self.form.user, &self.form.pass, &key, &blob) {
            Ok((s, data)) => self.enter_vault(s, data, ""),
            Err(e) => {
                self.form.error = e.to_string();
                self.form.pass.zeroize();
            }
        }
    }

    /// Memorise la cle (si souhaite) puis affiche le registre.
    fn enter_vault(&mut self, s: Session, data: VaultData, message: &str) {
        let mut vault = VaultState::new(s, data);
        let id = vault.session.vault_id();
        if !matches!(self.key_origin, KeyOrigin::Remembered) && self.remember && self.store.kind().can_remember() {
            if let Some(key) = &self.key {
                match self.store.save(&id, key) {
                    Ok(()) => self.key_origin = KeyOrigin::Remembered,
                    Err(e) => vault.error(format!("Clé non mémorisée sur cet ordinateur : {e}")),
                }
            }
        }
        if !message.is_empty() {
            vault.ok(message);
        }
        self.form.wipe_secrets();
        self.form.key_path.clear();
        self.form.error.clear();
        self.screen = Screen::Vault(Box::new(vault));
    }

    // ---------- coffre ouvert ----------

    pub fn vault_mut(&mut self) -> Option<&mut VaultState> {
        match &mut self.screen {
            Screen::Vault(v) => Some(v),
            Screen::Login => None,
        }
    }

    /// Chiffre et ecrit le coffre. Retourne `true` en cas de succes.
    pub fn save(&mut self) -> bool {
        let Screen::Vault(v) = &mut self.screen else {
            return true;
        };
        let result = v.session.seal(&v.data).and_then(|blob| {
            self.container.write(&blob)?;
            Ok(blob)
        });
        match result {
            Ok(blob) => {
                v.dirty = false;
                v.ok("Enregistré.");
                self.blob = Some(blob);
                true
            }
            Err(e) => {
                v.error(format!("Échec de l'enregistrement : {e}"));
                false
            }
        }
    }

    /// Verrouille (apres avoir enregistre). Si l'ecriture echoue, on reste ouvert : pas de perte.
    pub fn lock(&mut self) -> bool {
        if !self.save() {
            if let Some(v) = self.vault_mut() {
                v.last_activity = Instant::now();
            }
            return false;
        }
        self.screen = Screen::Login; // efface les lignes en memoire (ZeroizeOnDrop)
        self.form = LoginForm::default();
        true
    }

    pub fn forget_key(&mut self) {
        if let Some(id) = self.vault_id.clone() {
            let msg = match self.store.forget(&id) {
                Ok(()) => {
                    "Clé oubliée sur cet ordinateur : le fichier .key sera redemandé au prochain lancement.".to_string()
                }
                Err(e) => format!("Impossible d'oublier la clé : {e}"),
            };
            self.key_origin = KeyOrigin::File("session en cours".into());
            if let Some(v) = self.vault_mut() {
                v.ok(msg);
            }
        }
    }

    /// Change identifiant + mot de passe en conservant le meme fichier cle.
    pub fn change_credentials(&mut self, user: &str, pass: &str, confirm: &str) -> Result<(), String> {
        session::check_new_credentials(user, pass, confirm).map_err(|e| e.to_string())?;
        let key = self.key.as_ref().ok_or("Fichier clé absent.")?;
        let Screen::Vault(v) = &mut self.screen else {
            return Err("Coffre verrouillé.".into());
        };

        let new = Session::create(user, pass, key).map_err(|e| e.to_string())?;
        let blob = new.seal(&v.data).map_err(|e| e.to_string())?;
        self.container.write(&blob).map_err(|e| e.to_string())?;

        let (old_id, new_id) = (v.session.vault_id(), new.vault_id());
        v.session = new;
        v.dirty = false;
        self.blob = Some(blob);
        self.vault_id = Some(new_id.clone());
        if matches!(self.key_origin, KeyOrigin::Remembered) {
            let _ = self.store.forget(&old_id);
            if let Err(e) = self.store.save(&new_id, key) {
                v.error(format!("Identifiants changés, mais clé non mémorisée : {e}"));
                self.key_origin = KeyOrigin::File("session en cours".into());
                return Ok(());
            }
        }
        v.ok("Identifiants modifiés.");
        Ok(())
    }

    fn check_inactivity(&mut self, ctx: &egui::Context) {
        let active = ctx.input(|i| !i.events.is_empty() || i.pointer.delta() != egui::Vec2::ZERO);
        let expired = match &mut self.screen {
            Screen::Vault(v) => {
                if active {
                    v.last_activity = Instant::now();
                }
                v.last_activity.elapsed() > AUTO_LOCK
            }
            Screen::Login => false,
        };
        if expired && self.lock() {
            self.form.notice = "Coffre verrouillé automatiquement après 5 minutes d'inactivité.".into();
        }
        ctx.request_repaint_after(Duration::from_secs(5));
    }
}

impl eframe::App for CoffreApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if matches!(self.screen, Screen::Vault(_)) {
            self.check_inactivity(ctx);
        }
        match self.screen {
            Screen::Login => self.show_login(ctx),
            Screen::Vault(_) => self.show_vault(ctx),
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if matches!(&self.screen, Screen::Vault(v) if v.dirty) {
            self.save();
        }
    }
}
