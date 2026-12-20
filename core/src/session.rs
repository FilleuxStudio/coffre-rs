//! Un coffre ouvert : la cle derivee reste en memoire (et est effacee a la fermeture).

use crate::{
    crypto::{self, Header, KdfParams, SecretKey},
    keyfile::KeyFile,
    model::VaultData,
    Error, Result,
};
use zeroize::Zeroizing;

pub const MIN_PASSWORD_LEN: usize = 12;

/// Verifie un nouvel identifiant / mot de passe (creation ou changement).
pub fn check_new_credentials(user: &str, password: &str, confirm: &str) -> Result<()> {
    if user.trim().is_empty() {
        return Err(Error::Weak("L'identifiant ne peut pas être vide.".into()));
    }
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(Error::Weak(format!(
            "Le mot de passe doit faire au moins {MIN_PASSWORD_LEN} caractères."
        )));
    }
    if password != confirm {
        return Err(Error::Weak("La confirmation ne correspond pas.".into()));
    }
    Ok(())
}

pub struct Session {
    key: SecretKey,
    header: Header,
}

impl Session {
    pub fn create(user: &str, password: &str, keyfile: &KeyFile) -> Result<Self> {
        Self::create_with(user, password, keyfile, KdfParams::default())
    }

    pub fn create_with(user: &str, password: &str, keyfile: &KeyFile, params: KdfParams) -> Result<Self> {
        let header = Header::new(params);
        let key = crypto::derive_key(user, password, keyfile, &header)?;
        Ok(Session { key, header })
    }

    pub fn open(user: &str, password: &str, keyfile: &KeyFile, blob: &[u8]) -> Result<(Self, VaultData)> {
        let header = Header::decode(blob)?;
        let key = crypto::derive_key(user, password, keyfile, &header)?;
        let plain = crypto::decrypt(&key, blob)?;
        let data: VaultData = serde_json::from_slice(&plain).map_err(|e| Error::Corrupt(e.to_string()))?;
        Ok((Session { key, header }, data))
    }

    /// Chiffre les donnees : le resultat est ce qu'on ecrit dans le conteneur.
    pub fn seal(&self, data: &VaultData) -> Result<Vec<u8>> {
        let plain = Zeroizing::new(serde_json::to_vec(data).map_err(|e| Error::Corrupt(e.to_string()))?);
        crypto::encrypt(&self.key, &self.header, &plain)
    }

    pub fn vault_id(&self) -> String {
        crypto::hex(&self.header.salt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{crypto::tests::fast, model::Entry};

    fn sample() -> VaultData {
        VaultData {
            version: 1,
            entries: vec![Entry {
                site: "exemple.fr".into(),
                login: "moi".into(),
                password: "p@ss é€".into(),
                notes: "note".into(),
            }],
        }
    }

    #[test]
    fn full_roundtrip() {
        let kf = KeyFile::generate();
        let s = Session::create_with("alice", "un-mot-de-passe", &kf, fast()).unwrap();
        let blob = s.seal(&sample()).unwrap();
        let (s2, data) = Session::open("alice", "un-mot-de-passe", &kf, &blob).unwrap();
        assert_eq!(data.entries.len(), 1);
        assert_eq!(data.entries[0].password, "p@ss é€");
        assert_eq!(s.vault_id(), s2.vault_id());
        assert_eq!(crypto::vault_id(&blob).unwrap(), s.vault_id());
    }

    #[test]
    fn wrong_credentials_are_rejected_without_detail() {
        let kf = KeyFile::generate();
        let s = Session::create_with("alice", "un-mot-de-passe", &kf, fast()).unwrap();
        let blob = s.seal(&sample()).unwrap();
        for (u, p, k) in [
            ("alice", "autre-mot-de-passe", &kf),
            ("bob", "un-mot-de-passe", &kf),
            ("alice", "un-mot-de-passe", &KeyFile::generate()),
        ] {
            assert!(matches!(Session::open(u, p, k, &blob), Err(Error::InvalidCredentials)));
        }
    }

    #[test]
    fn reseal_keeps_working() {
        let kf = KeyFile::generate();
        let s = Session::create_with("a", "motdepasse-123", &kf, fast()).unwrap();
        let b1 = s.seal(&VaultData::default()).unwrap();
        let (s2, mut d) = Session::open("a", "motdepasse-123", &kf, &b1).unwrap();
        d.entries.push(Entry::default());
        let b2 = s2.seal(&d).unwrap();
        assert_ne!(b1, b2);
        assert_eq!(
            Session::open("a", "motdepasse-123", &kf, &b2).unwrap().1.entries.len(),
            1
        );
    }

    #[test]
    fn credentials_policy() {
        assert!(check_new_credentials("", "motdepasse-123", "motdepasse-123").is_err());
        assert!(check_new_credentials("a", "court", "court").is_err());
        assert!(check_new_credentials("a", "motdepasse-123", "autre").is_err());
        assert!(check_new_credentials("a", "motdepasse-123", "motdepasse-123").is_ok());
    }
}
