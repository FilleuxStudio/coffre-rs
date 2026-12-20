use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// Une ligne du registre.
#[derive(Serialize, Deserialize, Clone, Default, Zeroize, ZeroizeOnDrop)]
pub struct Entry {
    pub site: String,
    pub login: String,
    pub password: String,
    pub notes: String,
}

impl Entry {
    pub fn matches(&self, needle_lowercase: &str) -> bool {
        needle_lowercase.is_empty()
            || self.site.to_lowercase().contains(needle_lowercase)
            || self.login.to_lowercase().contains(needle_lowercase)
            || self.notes.to_lowercase().contains(needle_lowercase)
    }
}

/// Contenu clair du coffre (n'existe qu'en memoire).
#[derive(Serialize, Deserialize)]
pub struct VaultData {
    pub version: u32,
    pub entries: Vec<Entry>,
}

impl Default for VaultData {
    fn default() -> Self {
        VaultData {
            version: 1,
            entries: Vec::new(),
        }
    }
}
