//! Zapis projektow i postepow: na komputerze pliki, w przegladarce jej wlasna pamiec.

use std::path::Path;

#[cfg(not(target_arch = "wasm32"))]
mod place {
    use super::Path;
    use std::io::Write;

    pub fn read(p: &Path) -> Option<String> {
        std::fs::read_to_string(p).ok()
    }
    /// Nowa tresc trafia najpierw do pliku obok, wiec przerwany albo nieudany zapis nie rusza starej.
    pub fn write(p: &Path, text: &str) -> Result<(), String> {
        let dir = p.parent().filter(|d| !d.as_os_str().is_empty()).ok_or("brak katalogu")?;
        let part = p.with_extension(format!("{}.tmp", std::process::id()));
        let put = || {
            std::fs::create_dir_all(dir)?;
            let mut f = std::fs::File::create(&part)?;
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
            drop(f);
            std::fs::rename(&part, p)
        };
        put().map_err(|e| {
            let _ = std::fs::remove_file(&part);
            e.to_string()
        })
    }
    pub fn taken(p: &Path) -> bool {
        p.exists()
    }
    pub fn remove(p: &Path) {
        let _ = std::fs::remove_file(p);
    }
    /// Nazwy wszystkich plikow z katalogu.
    pub fn all(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).collect()
    }
}

#[cfg(target_arch = "wasm32")]
mod place {
    use super::Path;

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }
    fn name(p: &Path) -> String {
        p.to_string_lossy().replace('\\', "/")
    }
    pub fn read(p: &Path) -> Option<String> {
        storage()?.get_item(&name(p)).ok()?
    }
    pub fn write(p: &Path, text: &str) -> Result<(), String> {
        let s = storage().ok_or("localStorage")?;
        s.set_item(&name(p), text).map_err(|_| "localStorage".to_string())
    }
    pub fn taken(p: &Path) -> bool {
        read(p).is_some()
    }
    pub fn remove(p: &Path) {
        if let Some(s) = storage() { let _ = s.remove_item(&name(p)); }
    }
    pub fn all(dir: &Path) -> Vec<String> {
        let Some(s) = storage() else { return vec![] };
        let start = name(dir) + "/";
        (0..s.length().unwrap_or(0))
            .filter_map(|n| s.key(n).ok()?)
            .filter_map(|k| k.strip_prefix(&start).map(String::from))
            .collect()
    }
}

pub use place::{all, read, remove, taken, write};
