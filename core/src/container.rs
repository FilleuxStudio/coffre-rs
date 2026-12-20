//! Le coffre vit **dans l'executable** : [programme][blob][MAGIC][longueur u64].
//!
//! * Ecriture atomique : fichier temporaire + `fsync` + renommage.
//! * Windows interdit d'ecraser un exe en cours d'execution mais autorise a le
//!   renommer : l'ancien est ecarte puis supprime au lancement suivant.
//! * Linux : un simple `rename` remplace le binaire, meme en cours d'execution.

use crate::{Error, Result};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const MAGIC: &[u8; 8] = b"COFFREV1";
const TRAILER: usize = 16;
const MAX_BLOB: u64 = 256 * 1024 * 1024;

pub struct Container {
    path: PathBuf,
}

/// Retourne (fin du programme, blob eventuel).
fn split(data: &[u8]) -> Result<(usize, Option<&[u8]>)> {
    let n = data.len();
    if n < TRAILER || &data[n - TRAILER..n - 8] != MAGIC {
        return Ok((n, None));
    }
    let len = u64::from_le_bytes(data[n - 8..].try_into().unwrap());
    if len == 0 || len > MAX_BLOB || len > (n - TRAILER) as u64 {
        return Err(Error::Corrupt("fin de fichier invalide".into()));
    }
    let end = n - TRAILER - len as usize;
    Ok((end, Some(&data[end..n - TRAILER])))
}

impl Container {
    /// Le conteneur de l'executable en cours (a creer UNE fois au demarrage :
    /// apres un renommage, `current_exe()` pourrait pointer vers l'ancien nom).
    pub fn current_exe() -> Result<Self> {
        Ok(Container {
            path: std::env::current_exe()?,
        })
    }

    pub fn at(path: impl Into<PathBuf>) -> Self {
        Container { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn read(&self) -> Result<Option<Vec<u8>>> {
        let data = fs::read(&self.path)?;
        Ok(split(&data)?.1.map(<[u8]>::to_vec))
    }

    pub fn write(&self, blob: &[u8]) -> Result<()> {
        let data = fs::read(&self.path)?;
        let (end, _) = split(&data)?;
        let mut out = Vec::with_capacity(end + blob.len() + TRAILER);
        out.extend_from_slice(&data[..end]);
        out.extend_from_slice(blob);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(blob.len() as u64).to_le_bytes());

        let tmp = self.sibling("vault.new");
        {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(&out)?;
            f.sync_all()?;
        }
        // Meme mode (notamment le bit "executable" sous Linux).
        fs::set_permissions(&tmp, fs::metadata(&self.path)?.permissions())?;

        let swapped = self.swap_in(&tmp);
        if swapped.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        swapped
    }

    #[cfg(windows)]
    fn swap_in(&self, tmp: &Path) -> Result<()> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let old = self.sibling(&format!("{nanos}.old"));
        fs::rename(&self.path, &old)?;
        if let Err(e) = fs::rename(tmp, &self.path) {
            let _ = fs::rename(&old, &self.path); // retour arriere
            return Err(e.into());
        }
        Ok(())
    }

    #[cfg(not(windows))]
    fn swap_in(&self, tmp: &Path) -> Result<()> {
        fs::rename(tmp, &self.path)?;
        Ok(())
    }

    /// Supprime les anciennes versions (`*.old`) et les restes (`*.vault.new`).
    pub fn cleanup(&self) {
        let (Some(dir), Some(stem)) = (self.path.parent(), self.path.file_stem().and_then(|s| s.to_str())) else {
            return;
        };
        let prefix = format!("{stem}.");
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with(&prefix) && (name.ends_with(".old") || name.ends_with(".vault.new")) {
                    let _ = fs::remove_file(e.path());
                }
            }
        }
    }

    fn sibling(&self, suffix: &str) -> PathBuf {
        let stem = self.path.file_stem().and_then(|s| s.to_str()).unwrap_or("coffre");
        self.path.with_file_name(format!("{stem}.{suffix}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_exe(dir: &Path) -> (Container, Vec<u8>) {
        let program: Vec<u8> = (0..5000u32).map(|i| (i % 251) as u8).collect();
        let p = dir.join("coffre.exe");
        fs::write(&p, &program).unwrap();
        (Container::at(p), program)
    }

    #[test]
    fn empty_then_write_then_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let (c, program) = fake_exe(dir.path());
        assert!(c.read().unwrap().is_none());

        c.write(b"premier").unwrap();
        assert_eq!(c.read().unwrap().unwrap(), b"premier");

        c.write(b"second blob plus long").unwrap();
        assert_eq!(c.read().unwrap().unwrap(), b"second blob plus long");

        // Le programme lui-meme n'est jamais altere.
        let all = fs::read(c.path()).unwrap();
        assert_eq!(&all[..program.len()], &program[..]);
    }

    #[test]
    fn cleanup_removes_leftovers_only() {
        let dir = tempfile::tempdir().unwrap();
        let (c, _) = fake_exe(dir.path());
        c.write(b"a").unwrap();
        c.write(b"b").unwrap();
        fs::write(dir.path().join("coffre.123.old"), b"x").unwrap();
        fs::write(dir.path().join("autre.txt"), b"x").unwrap();
        c.cleanup();
        assert!(c.path().exists());
        assert!(dir.path().join("autre.txt").exists());
        assert!(!dir.path().join("coffre.123.old").exists());
        assert_eq!(c.read().unwrap().unwrap(), b"b");
    }

    #[test]
    fn corrupt_trailer_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.exe");
        let mut data = vec![1u8; 100];
        data.extend_from_slice(MAGIC);
        data.extend_from_slice(&u64::MAX.to_le_bytes());
        fs::write(&p, data).unwrap();
        assert!(Container::at(&p).read().is_err());
    }

    #[cfg(unix)]
    #[test]
    fn keeps_executable_bit() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let (c, _) = fake_exe(dir.path());
        fs::set_permissions(c.path(), fs::Permissions::from_mode(0o755)).unwrap();
        c.write(b"x").unwrap();
        assert_eq!(fs::metadata(c.path()).unwrap().permissions().mode() & 0o777, 0o755);
    }
}
