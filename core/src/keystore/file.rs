//! Repli universel Unix : un fichier prive, comme une cle SSH dans `~/.ssh`.
//! Protection = droits Unix uniquement (la cle y est en clair) : on l'affiche clairement.

use super::{KeyStore, StoreKind};
use crate::{keyfile::KeyFile, Error, Result};
use std::{
    fs,
    io::Write,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::PathBuf,
};

pub struct FileStore {
    dir: PathBuf,
}

impl FileStore {
    pub fn new() -> Option<Self> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(FileStore {
            dir: base.join("coffre"),
        })
    }

    #[cfg(test)]
    pub fn in_dir(dir: PathBuf) -> Self {
        FileStore { dir }
    }

    fn file(&self, id: &str) -> Result<PathBuf> {
        // Le nom vient du sel (hexadecimal) : on refuse tout autre caractere.
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(Error::KeyStore("identifiant de coffre invalide".into()));
        }
        Ok(self.dir.join(format!("{id}.key")))
    }
}

impl KeyStore for FileStore {
    fn kind(&self) -> StoreKind {
        StoreKind::ProtectedFile
    }

    fn load(&self, id: &str) -> Result<Option<KeyFile>> {
        let p = self.file(id)?;
        let text = match fs::read_to_string(&p) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        // Si les droits ont ete elargis, on les resserre.
        if let Ok(meta) = fs::metadata(&p) {
            if meta.permissions().mode() & 0o077 != 0 {
                let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o600));
            }
        }
        Ok(KeyFile::parse(&text).ok())
    }

    fn save(&self, id: &str, key: &KeyFile) -> Result<()> {
        let p = self.file(id)?;
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&self.dir)?;
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&p)?;
        f.write_all(key.to_text().as_bytes())?;
        f.sync_all()?;
        Ok(())
    }

    fn forget(&self, id: &str) -> Result<()> {
        match fs::remove_file(self.file(id)?) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_load_forget_with_private_permissions() {
        let tmp = tempfile::tempdir().unwrap();
        let s = FileStore::in_dir(tmp.path().join("coffre"));
        let key = KeyFile::generate();
        assert!(s.load("abcdef01").unwrap().is_none());
        s.save("abcdef01", &key).unwrap();
        let mode = fs::metadata(tmp.path().join("coffre/abcdef01.key"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(
            mode & 0o077,
            0,
            "le fichier ne doit être accessible qu'à son propriétaire"
        );
        assert_eq!(s.load("abcdef01").unwrap().unwrap().as_bytes(), key.as_bytes());
        s.forget("abcdef01").unwrap();
        assert!(s.load("abcdef01").unwrap().is_none());
        s.forget("abcdef01").unwrap(); // idempotent
    }

    #[test]
    fn refuses_path_traversal() {
        let tmp = tempfile::tempdir().unwrap();
        let s = FileStore::in_dir(tmp.path().to_path_buf());
        assert!(s.save("../evil", &KeyFile::generate()).is_err());
        assert!(s.load("a/b").is_err());
    }

    #[test]
    fn loose_permissions_are_tightened() {
        let tmp = tempfile::tempdir().unwrap();
        let s = FileStore::in_dir(tmp.path().to_path_buf());
        s.save("aa", &KeyFile::generate()).unwrap();
        let p = tmp.path().join("aa.key");
        fs::set_permissions(&p, fs::Permissions::from_mode(0o644)).unwrap();
        s.load("aa").unwrap();
        assert_eq!(fs::metadata(&p).unwrap().permissions().mode() & 0o077, 0);
    }
}
