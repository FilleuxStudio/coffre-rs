//! Memorisation du fichier cle **sur cet ordinateur**, du plus sur au plus simple :
//!
//! 1. Windows : DPAPI (lie a votre compte Windows, integre au systeme)
//! 2. Linux   : trousseau du bureau via le protocole Secret Service
//!    (GNOME Keyring, KWallet, KeePassXC...) si un trousseau repond
//! 3. Sinon   : fichier prive (droits 0600) dans le dossier de configuration
//!
//! On teste ce qui est reellement disponible (et non la distribution ou le
//! bureau) : cela couvre toutes les distributions, meme inconnues.
//! L'interface affiche toujours le mode retenu : aucun repli silencieux.

use crate::{keyfile::KeyFile, Result};

#[cfg(windows)]
mod dpapi;
#[cfg(unix)]
mod file;
#[cfg(target_os = "linux")]
mod secret_service;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreKind {
    WindowsDpapi,
    SecretService,
    ProtectedFile,
    Disabled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protection {
    /// Lie au compte / au trousseau du systeme.
    Strong,
    /// Simple fichier prive : un disque chiffre est recommande.
    Basic,
    None,
}

impl StoreKind {
    pub fn label(self) -> &'static str {
        match self {
            StoreKind::WindowsDpapi => "Protégée par Windows",
            StoreKind::SecretService => "Trousseau du système",
            StoreKind::ProtectedFile => "Fichier privé",
            StoreKind::Disabled => "Mémorisation désactivée",
        }
    }

    pub fn protection(self) -> Protection {
        match self {
            StoreKind::WindowsDpapi | StoreKind::SecretService => Protection::Strong,
            StoreKind::ProtectedFile => Protection::Basic,
            StoreKind::Disabled => Protection::None,
        }
    }

    pub fn can_remember(self) -> bool {
        self != StoreKind::Disabled
    }
}

pub trait KeyStore: Send + Sync {
    fn kind(&self) -> StoreKind;
    fn load(&self, vault_id: &str) -> Result<Option<KeyFile>>;
    fn save(&self, vault_id: &str, key: &KeyFile) -> Result<()>;
    fn forget(&self, vault_id: &str) -> Result<()>;
}

/// Stockage inactif : le fichier cle est redemande a chaque ouverture.
pub struct DisabledStore;

impl KeyStore for DisabledStore {
    fn kind(&self) -> StoreKind {
        StoreKind::Disabled
    }
    fn load(&self, _: &str) -> Result<Option<KeyFile>> {
        Ok(None)
    }
    fn save(&self, _: &str, _: &KeyFile) -> Result<()> {
        Ok(())
    }
    fn forget(&self, _: &str) -> Result<()> {
        Ok(())
    }
}

/// Choisit le meilleur stockage disponible.
/// `COFFRE_KEYSTORE=none|file` permet de forcer un mode (tests, utilisateurs avances).
pub fn detect() -> Box<dyn KeyStore> {
    match std::env::var("COFFRE_KEYSTORE").as_deref() {
        Ok("none") => return Box::new(DisabledStore),
        #[cfg(unix)]
        Ok("file") => {
            if let Some(s) = file::FileStore::new() {
                return Box::new(s);
            }
        }
        _ => {}
    }

    #[cfg(windows)]
    {
        return Box::new(dpapi::DpapiStore);
    }

    #[cfg(not(windows))]
    {
        #[cfg(target_os = "linux")]
        if let Some(s) = secret_service::SecretServiceStore::probe() {
            return Box::new(s);
        }
        #[cfg(unix)]
        if let Some(s) = file::FileStore::new() {
            return Box::new(s);
        }
        Box::new(DisabledStore)
    }
}
