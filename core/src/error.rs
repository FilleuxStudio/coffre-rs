use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    /// Mauvais identifiant, mauvais mot de passe ou mauvais fichier cle
    /// (volontairement indistinguables).
    #[error("Identifiants ou fichier clé incorrects.")]
    InvalidCredentials,

    #[error("Fichier clé invalide : {0}")]
    InvalidKeyFile(String),

    #[error("Coffre corrompu ou illisible : {0}")]
    Corrupt(String),

    #[error("{0}")]
    Weak(String),

    #[error("Erreur de chiffrement : {0}")]
    Crypto(String),

    #[error("Stockage de la clé : {0}")]
    KeyStore(String),

    #[error("Erreur disque : {0}")]
    Io(#[from] std::io::Error),
}
