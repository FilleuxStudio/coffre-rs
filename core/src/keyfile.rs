//! Le **fichier clé** : 32 octets aleatoires, ecrits en texte hexadecimal.
//! C'est le "second facteur" : sans lui, meme le bon mot de passe ne suffit pas.

use crate::{Error, Result};
use rand::{rngs::OsRng, RngCore};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

const PREFIX: &str = "COFFRE-KEY-1:";
pub const KEY_LEN: usize = 32;

#[derive(Clone)]
pub struct KeyFile(Zeroizing<[u8; KEY_LEN]>);

impl KeyFile {
    pub fn generate() -> Self {
        let mut k = Zeroizing::new([0u8; KEY_LEN]);
        OsRng.fill_bytes(&mut k[..]);
        KeyFile(k)
    }

    pub fn from_bytes(b: &[u8]) -> Result<Self> {
        let arr: [u8; KEY_LEN] = b
            .try_into()
            .map_err(|_| Error::InvalidKeyFile("longueur inattendue".into()))?;
        Ok(KeyFile(Zeroizing::new(arr)))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0[..]
    }

    /// Contenu a ecrire dans le fichier `.key`.
    pub fn to_text(&self) -> Zeroizing<String> {
        Zeroizing::new(format!("{PREFIX}{}\n", crate::crypto::hex(&self.0[..])))
    }

    pub fn parse(text: &str) -> Result<Self> {
        let t = text.trim_start_matches('\u{feff}').trim();
        let h = t
            .strip_prefix(PREFIX)
            .ok_or_else(|| Error::InvalidKeyFile("ce n'est pas un fichier clé Coffre".into()))?
            .trim();
        if h.len() != KEY_LEN * 2 || !h.is_ascii() {
            return Err(Error::InvalidKeyFile("fichier tronqué ou modifié".into()));
        }
        let mut out = Zeroizing::new([0u8; KEY_LEN]);
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&h[2 * i..2 * i + 2], 16)
                .map_err(|_| Error::InvalidKeyFile("caractères non hexadécimaux".into()))?;
        }
        Ok(KeyFile(out))
    }

    /// Empreinte courte et non secrete (ex. `3f9a-c1d2`) pour reconnaitre une cle.
    pub fn fingerprint(&self) -> String {
        let mut h = Sha256::new();
        h.update(b"coffre-fingerprint-v1");
        h.update(&self.0[..]);
        let d = h.finalize();
        format!("{:02x}{:02x}-{:02x}{:02x}", d[0], d[1], d[2], d[3])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_text() {
        let k = KeyFile::generate();
        let parsed = KeyFile::parse(&k.to_text()).unwrap();
        assert_eq!(k.as_bytes(), parsed.as_bytes());
        assert_eq!(k.fingerprint(), parsed.fingerprint());
    }

    #[test]
    fn two_keys_differ() {
        assert_ne!(KeyFile::generate().as_bytes(), KeyFile::generate().as_bytes());
    }

    #[test]
    fn rejects_garbage() {
        assert!(KeyFile::parse("hello").is_err());
        assert!(KeyFile::parse("COFFRE-KEY-1:1234").is_err());
        assert!(KeyFile::parse(&format!("COFFRE-KEY-1:{}", "zz".repeat(32))).is_err());
        assert!(KeyFile::parse(&format!("COFFRE-KEY-1:{}é", "a".repeat(63))).is_err());
    }

    #[test]
    fn tolerates_bom_and_whitespace() {
        let k = KeyFile::generate();
        let text = format!("\u{feff}  {}  \r\n", k.to_text().trim());
        assert_eq!(KeyFile::parse(&text).unwrap().as_bytes(), k.as_bytes());
    }
}
