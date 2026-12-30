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

/// Napisy gry sa stale, wiec wczytany napis zostaje w pamieci na zawsze. Uzywa tego tylko wczytywanie stanu z uwagi.
fn keep(t: String) -> &'static str {
    Box::leak(t.into_boxed_str())
}
/// Ta sama nazwa typu pod innym imieniem: inaczej serde chce pozyczac napis z pliku.
pub type Word = &'static str;
pub mod word {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(t: &&'static str, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(t)
    }
    pub fn deserialize<'a, D: Deserializer<'a>>(d: D) -> Result<&'static str, D::Error> {
        Ok(super::keep(String::deserialize(d)?))
    }
}
/// Czas, ktory nigdy nie nadejdzie: w pliku go nie ma, bo JSON nie zna nieskonczonosci.
pub mod never {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(t: &f64, s: S) -> Result<S::Ok, S::Error> {
        t.is_finite().then_some(*t).serialize(s)
    }
    pub fn deserialize<'a, D: Deserializer<'a>>(d: D) -> Result<f64, D::Error> {
        Ok(Option::deserialize(d)?.unwrap_or(f64::INFINITY))
    }
}
/// Nazwa pracy i jej postep.
pub mod work {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(t: &Option<(&'static str, f32)>, s: S) -> Result<S::Ok, S::Error> {
        t.serialize(s)
    }
    pub fn deserialize<'a, D: Deserializer<'a>>(d: D) -> Result<Option<(&'static str, f32)>, D::Error> {
        Ok(Option::<(String, f32)>::deserialize(d)?.map(|(t, k)| (super::keep(t), k)))
    }
}
pub mod log {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<S: Serializer>(t: &[(f64, &'static str)], s: S) -> Result<S::Ok, S::Error> {
        t.serialize(s)
    }
    pub fn deserialize<'a, D: Deserializer<'a>>(d: D) -> Result<Vec<(f64, &'static str)>, D::Error> {
        Ok(Vec::<(f64, String)>::deserialize(d)?.into_iter().map(|(t, e)| (t, super::keep(e))).collect())
    }
}

/// Zapisuje obraz RGBA jako PNG.
#[cfg(not(target_arch = "wasm32"))]
pub fn picture(to: &Path, w: u32, h: u32, data: &[u8]) -> Result<(), String> {
    let put = || -> Result<(), Box<dyn std::error::Error>> {
        if let Some(d) = to.parent() { std::fs::create_dir_all(d)? }
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(to)?), w, h);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header()?.write_image_data(data)?;
        Ok(())
    };
    put().map_err(|e| e.to_string())
}
