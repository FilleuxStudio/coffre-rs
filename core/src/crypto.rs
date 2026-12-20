//! Primitives cryptographiques et format binaire du coffre.
//!
//! ```text
//! blob = version(1) | m_kib(4) | t(4) | p(4) | sel(16) | nonce(12) | chiffre
//!        └───────────── en-tete (29 octets, authentifie) ─┘
//! cle  = Argon2id( identifiant 0x00 mot_de_passe ; sel ; secret = fichier cle )
//! chiffre = ChaCha20-Poly1305( cle, nonce, donnees, AAD = en-tete )
//! ```
//! Les parametres d'Argon2 sont stockes dans l'en-tete : on pourra les renforcer
//! plus tard sans casser les anciens coffres.

use crate::{keyfile::KeyFile, Error, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    ChaCha20Poly1305, Key, Nonce,
};
use rand::{rngs::OsRng, RngCore};
use zeroize::Zeroizing;

pub const FORMAT_VERSION: u8 = 1;
pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 12;
pub const HEADER_LEN: usize = 1 + 4 + 4 + 4 + SALT_LEN;
const TAG_LEN: usize = 16;

pub type SecretKey = Zeroizing<[u8; 32]>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KdfParams {
    pub m_kib: u32,
    pub t: u32,
    pub p: u32,
}

impl Default for KdfParams {
    /// 64 Mio, 3 passes, 1 voie : ~0,3 a 0,6 s sur un PC courant.
    fn default() -> Self {
        KdfParams {
            m_kib: 64 * 1024,
            t: 3,
            p: 1,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Header {
    pub params: KdfParams,
    pub salt: [u8; SALT_LEN],
}

impl Header {
    pub fn new(params: KdfParams) -> Self {
        let mut salt = [0u8; SALT_LEN];
        OsRng.fill_bytes(&mut salt);
        Header { params, salt }
    }

    pub fn encode(&self) -> [u8; HEADER_LEN] {
        let mut o = [0u8; HEADER_LEN];
        o[0] = FORMAT_VERSION;
        o[1..5].copy_from_slice(&self.params.m_kib.to_le_bytes());
        o[5..9].copy_from_slice(&self.params.t.to_le_bytes());
        o[9..13].copy_from_slice(&self.params.p.to_le_bytes());
        o[13..].copy_from_slice(&self.salt);
        o
    }

    pub fn decode(blob: &[u8]) -> Result<Self> {
        if blob.len() < HEADER_LEN + NONCE_LEN + TAG_LEN {
            return Err(Error::Corrupt("fichier trop court".into()));
        }
        if blob[0] != FORMAT_VERSION {
            return Err(Error::Corrupt(format!(
                "version de format {} non prise en charge (mettez l'application à jour)",
                blob[0]
            )));
        }
        let u32_at = |i: usize| u32::from_le_bytes(blob[i..i + 4].try_into().unwrap());
        let params = KdfParams {
            m_kib: u32_at(1),
            t: u32_at(5),
            p: u32_at(9),
        };
        // Garde-fous : un fichier malveillant ne doit pas pouvoir exiger 100 Go de RAM.
        if !(8..=1 << 20).contains(&params.m_kib) || !(1..=64).contains(&params.t) || !(1..=16).contains(&params.p) {
            return Err(Error::Corrupt("paramètres de dérivation hors limites".into()));
        }
        let mut salt = [0u8; SALT_LEN];
        salt.copy_from_slice(&blob[13..13 + SALT_LEN]);
        Ok(Header { params, salt })
    }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Identifiant public (non secret) d'un coffre : le sel, en hexadecimal.
pub fn vault_id(blob: &[u8]) -> Option<String> {
    Header::decode(blob).ok().map(|h| hex(&h.salt))
}

pub fn derive_key(user: &str, password: &str, keyfile: &KeyFile, header: &Header) -> Result<SecretKey> {
    let p = header.params;
    let params = Params::new(p.m_kib, p.t, p.p, Some(32)).map_err(|e| Error::Crypto(e.to_string()))?;
    let argon = Argon2::new_with_secret(keyfile.as_bytes(), Algorithm::Argon2id, Version::V0x13, params)
        .map_err(|e| Error::Crypto(e.to_string()))?;
    let mut input = Zeroizing::new(Vec::with_capacity(user.len() + password.len() + 1));
    input.extend_from_slice(user.trim().as_bytes());
    input.push(0);
    input.extend_from_slice(password.as_bytes());
    let mut key = Zeroizing::new([0u8; 32]);
    argon
        .hash_password_into(&input, &header.salt, &mut key[..])
        .map_err(|e| Error::Crypto(e.to_string()))?;
    Ok(key)
}

pub fn encrypt(key: &SecretKey, header: &Header, plaintext: &[u8]) -> Result<Vec<u8>> {
    let head = header.encode();
    let mut nonce = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key[..]));
    let ct = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: plaintext,
                aad: &head,
            },
        )
        .map_err(|_| Error::Crypto("chiffrement impossible".into()))?;
    let mut blob = Vec::with_capacity(HEADER_LEN + NONCE_LEN + ct.len());
    blob.extend_from_slice(&head);
    blob.extend_from_slice(&nonce);
    blob.extend_from_slice(&ct);
    Ok(blob)
}

pub fn decrypt(key: &SecretKey, blob: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    Header::decode(blob)?;
    let (head, rest) = blob.split_at(HEADER_LEN);
    let (nonce, ct) = rest.split_at(NONCE_LEN);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(&key[..]));
    cipher
        .decrypt(Nonce::from_slice(nonce), Payload { msg: ct, aad: head })
        .map(Zeroizing::new)
        .map_err(|_| Error::InvalidCredentials)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Parametres legers pour que les tests restent rapides.
    pub fn fast() -> KdfParams {
        KdfParams { m_kib: 16, t: 1, p: 1 }
    }

    #[test]
    fn header_roundtrip() {
        let h = Header::new(fast());
        let mut blob = h.encode().to_vec();
        blob.extend_from_slice(&[0u8; NONCE_LEN + TAG_LEN]);
        let d = Header::decode(&blob).unwrap();
        assert_eq!(d.params, h.params);
        assert_eq!(d.salt, h.salt);
    }

    #[test]
    fn encrypt_decrypt() {
        let kf = KeyFile::generate();
        let h = Header::new(fast());
        let key = derive_key("alice", "motdepasse-solide", &kf, &h).unwrap();
        let blob = encrypt(&key, &h, b"secret").unwrap();
        assert_eq!(&decrypt(&key, &blob).unwrap()[..], b"secret");
    }

    #[test]
    fn nonce_is_fresh_each_time() {
        let kf = KeyFile::generate();
        let h = Header::new(fast());
        let key = derive_key("a", "b", &kf, &h).unwrap();
        assert_ne!(encrypt(&key, &h, b"x").unwrap(), encrypt(&key, &h, b"x").unwrap());
    }

    #[test]
    fn tampering_is_detected_everywhere() {
        let kf = KeyFile::generate();
        let h = Header::new(fast());
        let key = derive_key("a", "b", &kf, &h).unwrap();
        let blob = encrypt(&key, &h, b"donnees importantes").unwrap();
        // On inverse un bit a chaque position (en-tete, nonce, chiffre, tag).
        for i in 0..blob.len() {
            let mut bad = blob.clone();
            bad[i] ^= 1;
            assert!(decrypt(&key, &bad).is_err(), "modification non détectée à l'octet {i}");
        }
    }

    #[test]
    fn identifier_and_keyfile_both_matter() {
        let kf = KeyFile::generate();
        let h = Header::new(fast());
        let a = derive_key("alice", "pw", &kf, &h).unwrap();
        assert_ne!(&a[..], &derive_key("bob", "pw", &kf, &h).unwrap()[..]);
        assert_ne!(&a[..], &derive_key("alice", "pw2", &kf, &h).unwrap()[..]);
        assert_ne!(
            &a[..],
            &derive_key("alice", "pw", &KeyFile::generate(), &h).unwrap()[..]
        );
        // Les espaces autour de l'identifiant sont ignores.
        assert_eq!(&a[..], &derive_key("  alice ", "pw", &kf, &h).unwrap()[..]);
    }

    #[test]
    fn rejects_hostile_parameters() {
        let mut h = Header::new(fast());
        h.params.m_kib = u32::MAX;
        let mut blob = h.encode().to_vec();
        blob.extend_from_slice(&[0u8; NONCE_LEN + TAG_LEN]);
        assert!(Header::decode(&blob).is_err());
    }
}
