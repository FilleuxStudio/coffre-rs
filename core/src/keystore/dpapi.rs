//! DPAPI : fonction integree a Windows (aucune DLL a installer). La cle est chiffree
//! avec les secrets de VOTRE session Windows : le fichier obtenu est inutilisable
//! sur un autre PC ou un autre compte.

use super::{KeyStore, StoreKind};
use crate::{keyfile::KeyFile, Error, Result};
use std::{fs, io, path::PathBuf, ptr};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB},
};
use zeroize::Zeroizing;

pub struct DpapiStore;

fn file_for(id: &str) -> Result<PathBuf> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(Error::KeyStore("identifiant de coffre invalide".into()));
    }
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| Error::KeyStore("LOCALAPPDATA introuvable".into()))?;
    let dir = base.join("Coffre");
    fs::create_dir_all(&dir)?;
    Ok(dir.join(format!("{id}.dat")))
}

fn blob(d: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: d.len() as u32,
        pbData: d.as_ptr() as *mut u8,
    }
}

fn protect(data: &[u8], entropy: &[u8]) -> io::Result<Vec<u8>> {
    // SAFETY : les blobs pointent vers des tranches valides pendant l'appel ;
    // la memoire de sortie est allouee par Windows et liberee avec LocalFree.
    unsafe {
        let (input, ent) = (blob(data), blob(entropy));
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: ptr::null_mut(),
        };
        if CryptProtectData(&input, ptr::null(), &ent, ptr::null(), ptr::null(), 0, &mut out) == 0 {
            return Err(io::Error::last_os_error());
        }
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        Ok(v)
    }
}

fn unprotect(data: &[u8], entropy: &[u8]) -> io::Result<Zeroizing<Vec<u8>>> {
    // SAFETY : voir `protect`. Le tampon de sortie est efface avant d'etre libere.
    unsafe {
        let (input, ent) = (blob(data), blob(entropy));
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: ptr::null_mut(),
        };
        if CryptUnprotectData(&input, ptr::null_mut(), &ent, ptr::null(), ptr::null(), 0, &mut out) == 0 {
            return Err(io::Error::last_os_error());
        }
        let n = out.cbData as usize;
        let v = Zeroizing::new(std::slice::from_raw_parts(out.pbData, n).to_vec());
        ptr::write_bytes(out.pbData, 0, n);
        LocalFree(out.pbData as _);
        Ok(v)
    }
}

impl KeyStore for DpapiStore {
    fn kind(&self) -> StoreKind {
        StoreKind::WindowsDpapi
    }

    fn load(&self, id: &str) -> Result<Option<KeyFile>> {
        let data = match fs::read(file_for(id)?) {
            Ok(d) => d,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        // Fichier illisible (autre compte, autre PC...) : on redemandera le fichier cle.
        Ok(unprotect(&data, id.as_bytes())
            .ok()
            .and_then(|k| KeyFile::from_bytes(&k).ok()))
    }

    fn save(&self, id: &str, key: &KeyFile) -> Result<()> {
        let enc = protect(key.as_bytes(), id.as_bytes())?;
        fs::write(file_for(id)?, enc)?;
        Ok(())
    }

    fn forget(&self, id: &str) -> Result<()> {
        match fs::remove_file(file_for(id)?) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}
