//! Trousseau Linux via le protocole freedesktop "Secret Service" (D-Bus).
//! Client 100 % Rust : rien a installer en plus. Compatible GNOME Keyring,
//! KDE Wallet, KeePassXC... : on teste simplement si un service repond.

use super::{KeyStore, StoreKind};
use crate::{keyfile::KeyFile, Error, Result};
use secret_service::{blocking::SecretService, EncryptionType};
use std::collections::HashMap;

pub struct SecretServiceStore;

fn ks<E: std::fmt::Display>(e: E) -> Error {
    Error::KeyStore(e.to_string())
}

fn attrs(id: &str) -> HashMap<&str, &str> {
    HashMap::from([("application", "coffre"), ("vault", id)])
}

impl SecretServiceStore {
    /// `Some` seulement si un service de trousseau repond reellement.
    pub fn probe() -> Option<Self> {
        let ss = SecretService::connect(EncryptionType::Dh).ok()?;
        ss.get_default_collection().ok()?;
        Some(SecretServiceStore)
    }
}

impl KeyStore for SecretServiceStore {
    fn kind(&self) -> StoreKind {
        StoreKind::SecretService
    }

    fn load(&self, id: &str) -> Result<Option<KeyFile>> {
        let ss = SecretService::connect(EncryptionType::Dh).map_err(ks)?;
        let found = ss.search_items(attrs(id)).map_err(ks)?;
        let Some(item) = found.unlocked.first().or(found.locked.first()) else {
            return Ok(None);
        };
        item.unlock().map_err(ks)?;
        let secret = item.get_secret().map_err(ks)?;
        Ok(KeyFile::from_bytes(&secret).ok())
    }

    fn save(&self, id: &str, key: &KeyFile) -> Result<()> {
        let ss = SecretService::connect(EncryptionType::Dh).map_err(ks)?;
        let col = ss.get_default_collection().map_err(ks)?;
        col.unlock().map_err(ks)?;
        col.create_item(
            "Coffre - clé du coffre",
            attrs(id),
            key.as_bytes(),
            true,
            "application/octet-stream",
        )
        .map_err(ks)?;
        Ok(())
    }

    fn forget(&self, id: &str) -> Result<()> {
        let ss = SecretService::connect(EncryptionType::Dh).map_err(ks)?;
        let found = ss.search_items(attrs(id)).map_err(ks)?;
        for item in found.unlocked.iter().chain(found.locked.iter()) {
            item.delete().map_err(ks)?;
        }
        Ok(())
    }
}
