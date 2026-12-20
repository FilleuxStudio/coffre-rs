//! # coffre-core
//!
//! Le coeur de **Coffre**, sans aucune interface graphique :
//!
//! | Module        | Role                                                              |
//! |---------------|-------------------------------------------------------------------|
//! | [`keyfile`]   | Le fichier cle (32 octets aleatoires) et son empreinte            |
//! | [`crypto`]    | Argon2id + ChaCha20-Poly1305, format binaire versionne            |
//! | [`session`]   | Creation / ouverture / scellement d'un coffre                     |
//! | [`container`] | Le coffre chiffre est ecrit **a la fin de l'executable**          |
//! | [`keystore`]  | Memorisation de la cle : DPAPI, trousseau Linux ou fichier protege|
//! | [`generator`] | Generateur de mots de passe (aleatoire du systeme)                |
//! | [`model`]     | Les donnees du coffre (lignes du registre)                        |

pub mod container;
pub mod crypto;
pub mod error;
pub mod generator;
pub mod keyfile;
pub mod keystore;
pub mod model;
pub mod session;

pub use error::{Error, Result};
