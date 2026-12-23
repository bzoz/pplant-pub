//! Zapis projektow i postepow: na komputerze pliki, w przegladarce jej wlasna pamiec.

use std::path::Path;

#[cfg(not(target_arch = "wasm32"))]
mod place {
    use super::Path;

    pub fn read(p: &Path) -> Option<String> {
        std::fs::read_to_string(p).ok()
    }
    pub fn write(p: &Path, text: &str) -> Result<(), String> {
        let dir = p.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir).and_then(|_| std::fs::write(p, text)).map_err(|e| e.to_string())
    }
    /// Tresc wszystkich projektow z katalogu.
    pub fn all(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
            .filter_map(|e| read(&e.path()))
            .collect()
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
    pub fn all(dir: &Path) -> Vec<String> {
        let Some(s) = storage() else { return vec![] };
        let start = name(dir) + "/";
        (0..s.length().unwrap_or(0))
            .filter_map(|n| s.key(n).ok()?)
            .filter(|k| k.starts_with(&start) && k.ends_with(".json"))
            .filter_map(|k| s.get_item(&k).ok()?)
            .collect()
    }
}

pub use place::{all, read, write};
