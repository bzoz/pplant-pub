//! Pilnuje, zeby gracz nie zostal z czarnym ekranem: probka obrazu z karty i to, co robic, gdy karta sobie nie radzi.
//! Bledy karty zbiera strona (web/index.html), a decyzje zapadaja w `main.rs`.

use crate::tr::tr;
use std::sync::{Arc, Mutex};

/// Ile z widoku realistycznego karta ma liczyc. Kolejne stopnie sa coraz lzejsze.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level {
    /// Gaz i swiatlo licza sie na karcie.
    Full,
    /// Ta sama scena bez liczenia: para stoi, a swiatlo to rozmyty zar.
    Plain,
    /// Sam schemat.
    Flat,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Full, Level::Plain, Level::Flat];
    pub fn lower(self) -> Level {
        Level::ALL[(self as usize + 1).min(Level::ALL.len() - 1)]
    }
    pub fn name(self) -> &'static str {
        tr(match self { Level::Full => "pełny", Level::Plain => "prosty, bez compute", Level::Flat => "schemat" })
    }
}

/// Numer wersji rysowania. Nowa zapomina, co nie udalo sie w starej, wiec poprawka dociera takze do pechowych telefonow.
/// W pierwszej widok realistyczny tracil stopien takze wtedy, gdy karte zabral widok 3D w karcie obok.
const EDITION: u32 = 2;
/// Zapis stopnia: numer wersji rysowania i stopien.
pub fn write(level: Level) -> String {
    format!("{EDITION} {}", level as usize)
}
pub fn read(text: &str) -> Option<Level> {
    let (e, n) = text.trim().split_once(' ')?;
    if e != EDITION.to_string() { return None }
    Level::ALL.get(n.parse::<usize>().ok()?).copied()
}

/// Co widac na jednym obrazie: ile probek, ile z nich nikt nie narysowal, ile nie jest liczba i jaka jest najjasniejsza.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    /// Polska nazwa sluzy tez do szukania; tlumaczy sie dopiero w raporcie.
    pub name: &'static str,
    pub count: usize,
    pub blank: usize,
    pub bad: usize,
    pub most: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Sample {
    pub maps: Vec<Seen>,
    /// Czego karta nie oddala.
    pub failed: bool,
}

/// Liczba z 16 bitow.
fn half(b: u16) -> f32 {
    let (sign, e, m) = (if b >> 15 == 1 { -1.0 } else { 1.0 }, (b >> 10 & 31) as i32, (b & 1023) as f32 / 1024.0);
    sign * match e { 0 => m * 2.0f32.powi(-14), 31 => if m > 0.0 { f32::NAN } else { f32::INFINITY }, _ => (1.0 + m) * 2.0f32.powi(e - 15) }
}

impl Seen {
    fn new(name: &'static str) -> Seen {
        Seen { name, count: 0, blank: 0, bad: 0, most: 0.0 }
    }
    fn add(&mut self, c: [f32; 3], a: f32) {
        self.count += 1;
        if c.iter().any(|v| !v.is_finite()) || !a.is_finite() { self.bad += 1; return }
        self.blank += (a == 0.0) as usize;
        self.most = c.iter().fold(self.most, |m, v| m.max(v.abs()));
    }
    fn share(&self, n: usize) -> f32 {
        n as f32 / self.count.max(1) as f32
    }
    pub fn line(&self) -> String {
        format!("{}: {} {:.0}%, NaN {:.1}%, {} {:.3}", tr(self.name), tr("puste"), 100.0 * self.share(self.blank), 100.0 * self.share(self.bad), tr("maks"), self.most)
    }
}

impl Sample {
    fn map(&self, name: &str) -> Option<&Seen> {
        self.maps.iter().find(|m| m.name == name)
    }
    /// Co jest nie tak z obrazem. Ciemnosc sama w sobie nie jest bledem: noc, kosmos i glebia tez maja co pokazac.
    pub fn fault(&self) -> Option<String> {
        if self.failed { return Some(tr("karta nie oddała próbki obrazu").into()) }
        let (scene, out) = (self.map("scena")?, self.map("ekran")?);
        // Skladanie obrazu zawsze zapisuje krycie 1, wiec 0 znaczy, ze sie nie odbylo.
        if scene.share(scene.blank) > 0.3 { return Some(tr("scena się nie narysowała").into()) }
        for m in &self.maps {
            if m.share(m.bad) > 0.02 { return Some(format!("NaN: {}", tr(m.name))) }
        }
        if out.share(out.blank) > 0.3 { return Some(tr("scena nie trafiła na ekran").into()) }
        // 0,02 swiatla to na ekranie okolo 38 z 255.
        if scene.most < 1.0e-4 || scene.most > 0.02 && out.most < 3.0 / 255.0 { return Some(tr("czarny obraz").into()) }
        None
    }
}

/// Probka w drodze z karty: w przegladarce trzeba na nia chwile poczekac.
pub struct Probe {
    slot: Arc<Mutex<Option<Sample>>>,
}

const ROWS: u32 = 24;

impl Probe {
    /// Kopiuje po kilkanascie wierszy kazdego obrazu, a z `out` tylko pole `part` (lewy gorny i prawy dolny rog).
    pub fn take(d: &wgpu::Device, q: &wgpu::Queue, list: &[(&'static str, &wgpu::Texture)], out: &wgpu::Texture, part: [u32; 4]) -> Probe {
        let whole = |t: &wgpu::Texture| [0, 0, t.width(), t.height()];
        let mut plan: Vec<_> = list.iter().map(|(n, t)| (*n, *t, whole(t), 0u64, 0u32)).collect();
        plan.push(("ekran", out, if part[2] > part[0] && part[3] > part[1] { part } else { whole(out) }, 0, 0));
        let mut size = 0;
        for (_, t, r, at, row) in &mut plan {
            *at = size;
            *row = ((r[2] - r[0]) * t.format().block_copy_size(None).unwrap_or(4)).next_multiple_of(256);
            size += (*row * ROWS) as u64;
        }
        let buf = d.create_buffer(&wgpu::BufferDescriptor { label: Some("probka"), size, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = d.create_command_encoder(&Default::default());
        for (_, t, r, at, row) in &plan {
            for n in 0..ROWS {
                let y = r[1] + (r[3] - r[1]) * (2 * n + 1) / (2 * ROWS);
                e.copy_texture_to_buffer(
                    wgpu::TexelCopyTextureInfo { texture: t, mip_level: 0, origin: wgpu::Origin3d { x: r[0], y, z: 0 }, aspect: wgpu::TextureAspect::All },
                    wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: at + (n * row) as u64, bytes_per_row: Some(*row), rows_per_image: None } },
                    wgpu::Extent3d { width: r[2] - r[0], height: 1, depth_or_array_layers: 1 },
                );
            }
        }
        q.submit([e.finish()]);
        let slot = Arc::new(Mutex::new(None));
        let to = slot.clone();
        let plan: Vec<_> = plan.iter().map(|(name, t, r, at, row)| (*name, t.format() == wgpu::TextureFormat::Rgba16Float, r[2] - r[0], *at as usize, *row as usize)).collect();
        let held = buf.clone();
        buf.slice(..).map_async(wgpu::MapMode::Read, move |ok| {
            let mut s = Sample { failed: ok.is_err(), ..Default::default() };
            if ok.is_ok() {
                let data = held.slice(..).get_mapped_range();
                for (name, float, wide, at, row) in plan {
                    let mut m = Seen::new(name);
                    for line in data[at..at + row * ROWS as usize].chunks(row) {
                        if float {
                            for p in line[..wide as usize * 8].chunks_exact(8) {
                                let c: [f32; 4] = std::array::from_fn(|n| half(u16::from_le_bytes([p[2 * n], p[2 * n + 1]])));
                                m.add([c[0], c[1], c[2]], c[3]);
                            }
                        } else {
                            for p in line[..wide as usize * 4].chunks_exact(4) { m.add(std::array::from_fn(|n| p[n] as f32 / 255.0), p[3] as f32) }
                        }
                    }
                    s.maps.push(m);
                }
            }
            held.destroy();
            *to.lock().unwrap() = Some(s);
        });
        Probe { slot }
    }
    /// Wynik, gdy juz jest.
    pub fn result(&self) -> Option<Sample> {
        self.slot.lock().unwrap().take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(scene: Seen, out: Seen) -> Sample {
        let fine = |name| Seen { name, count: 100, blank: 0, bad: 0, most: 0.5 };
        Sample { maps: vec![scene, fine("poświata"), out], failed: false }
    }
    fn seen(name: &'static str, blank: usize, bad: usize, most: f32) -> Seen {
        Seen { name, count: 100, blank, bad, most }
    }

    #[test]
    fn dark_is_fine_and_nothing_is_not() {
        // Noc i kosmos: prawie wszedzie czarno, ale cos swieci.
        assert_eq!(sample(seen("scena", 0, 0, 0.05), seen("ekran", 0, 0, 0.2)).fault(), None);
        assert_eq!(sample(seen("scena", 0, 0, 0.004), seen("ekran", 0, 0, 0.01)).fault(), None);
        assert!(sample(seen("scena", 100, 0, 0.0), seen("ekran", 0, 0, 0.0)).fault().is_some(), "odrzucone skladanie");
        assert!(sample(seen("scena", 0, 60, 0.5), seen("ekran", 0, 0, 0.5)).fault().is_some(), "NaN");
        assert!(sample(seen("scena", 0, 0, 0.5), seen("ekran", 0, 0, 0.0)).fault().is_some(), "czarny ekran przy jasnej scenie");
        assert!(sample(seen("scena", 0, 0, 0.5), seen("ekran", 100, 0, 0.0)).fault().is_some());
        assert!(Sample { failed: true, ..Default::default() }.fault().is_some());
    }

    #[test]
    fn memory_forgets_old_editions() {
        for l in Level::ALL { assert_eq!(read(&write(l)), Some(l)) }
        assert_eq!(read("0 2"), None);
        assert_eq!(read(""), None);
        assert_eq!(Level::Flat.lower(), Level::Flat);
    }

    #[test]
    fn half_numbers() {
        assert_eq!([half(0), half(0x3C00), half(0xC000)], [0.0, 1.0, -2.0]);
        assert!(half(0x7C00).is_infinite() && half(0x7E00).is_nan());
    }
}
