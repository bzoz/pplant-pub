//! Rdzen jako siatka: kolumny paliwa podzielone na pietra. Im wiekszy rdzen, tym wiecej komorek.
//! Komorka `x * nz + z` to pietro `z` (0 na dole) w kolumnie `x`.
//!
//! Ksztalt strumienia neutronow to najwolniej gasnaca postac rownania dyfuzji w jednej grupie:
//! w kazdej komorce neutrony mnoza sie wedlug jej reaktywnosci i przechodza do sasiadow.
//! Wartosc wlasna tego rownania jest reaktywnoscia calego rdzenia. Wysokosc mocy liczy osobno kinetyka.

pub type Grid = Vec<f64>;

/// Rozmiar siatki dla rdzenia `ratio` razy wiekszego od wzorcowego. Kolumn jest zawsze wielokrotnosc trzech,
/// bo co trzecia ma pret sterujacy. Gorna granica pilnuje, zeby tempo 600x nadazalo.
pub fn size(model: [usize; 2], ratio: [f64; 2]) -> [usize; 2] {
    let (mut w, mut h) = (model[0] as f64 * ratio[0], model[1] as f64 * ratio[1]);
    let over = (w * h / 480.0).sqrt().max(1.0);
    (w, h) = (w / over, h / over);
    let nx = ((w / 3.0).round() as usize * 3).clamp(6, 30);
    [nx, (h.round() as usize).clamp(8, 24).min(480 / nx)]
}

/// Tyle neutronow, ktore wyszly z rdzenia, odbija woda albo grafit dookola.
const MIRROR: f64 = 0.3;

pub fn mean(g: &[f64]) -> f64 {
    sum(g.len(), |i| g[i]) / g.len() as f64
}
/// Suma liczona czterema torami naraz: procesor nie czeka na kazde dodawanie po kolei.
#[inline(always)]
fn sum(n: usize, f: impl Fn(usize) -> f64) -> f64 {
    let mut a = [0.0; 4];
    let whole = n / 4 * 4;
    for i in (0..whole).step_by(4) {
        for k in 0..4 { a[k] += f(i + k) }
    }
    a[0] + a[1] + a[2] + a[3] + (whole..n).map(f).sum::<f64>()
}
pub fn most(g: &[f64]) -> f64 {
    g.iter().copied().fold(f64::MIN, f64::max)
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Lattice {
    /// Kolumny i pietra.
    pub nx: usize,
    pub nz: usize,
    /// Strumien neutronow wzgledem sredniej, czyli takze rozklad mocy.
    pub flux: Grid,
    /// Gdzie paliwo pracowalo ostatnio: tam powstaje cieplo powylaczeniowe.
    pub past: Grid,
    /// Temperatura paliwa [C], udzial pecherzy, jod i ksenon (1 to rownowaga przy sredniej mocy), utlenienie koszulek.
    pub fuel: Grid,
    pub void: Grid,
    pub iodine: Grid,
    pub xenon: Grid,
    pub oxidized: Grid,
    /// Cieplo oddawane wodzie [MW].
    pub given: Grid,
    /// Przegrzane paliwo: para oddziela je od wody, wiec stygnie powoli. Stopione juz takie zostaje.
    pub scorched: Vec<bool>,
    pub molten: Vec<bool>,
    /// Glebokosc preta w kazdej kolumnie, 0..1.
    pub depth: Vec<f64>,
    /// Poprawka polozenia pojedynczych pretow i udzialy kolumn w mocy, do ktorych daza regulatory.
    pub trim: Vec<f64>,
    pub share: Vec<f64>,
    /// Reaktywnosc dodana w kolumnie, z ktorej wyrwano pret.
    pub local: Vec<f64>,
    pub pulled: Option<usize>,
    /// Rozlozenie swiezego i wypalonego paliwa: wyrownuje moc.
    pub design: Grid,
    /// Wklad pretow do reaktywnosci i polozenie, dla ktorego go policzono.
    pub held: Grid,
    pub seen: (Vec<f64>, Vec<f64>),
    /// Wypalenie kazdej kolumny [MWd/kg] i jej reaktywnosc wzgledem paliwa wzorcowego.
    pub burn: Vec<f64>,
    pub rich: Vec<f64>,
    spread: [f64; 2],
    /// Strumien z ramka dookola, do liczenia przeplywu miedzy komorkami.
    frame: Vec<f64>,
}

impl Lattice {
    /// `spread`: kwadrat drogi neutronu podzielony przez kwadrat szerokosci i wysokosci rdzenia.
    pub fn new(spread: [f64; 2], [nx, nz]: [usize; 2]) -> Self {
        let cells = nx * nz;
        let bump = |n: usize, of: usize| 0.75 + 0.45 * (std::f64::consts::PI * ((n as f64 + 0.5) / of as f64 - 0.5) / 1.15).cos();
        let mut flux: Grid = (0..cells).map(|i| bump(i / nz, nx) * bump(i % nz, nz)).collect();
        let m = mean(&flux);
        flux.iter_mut().for_each(|f| *f /= m);
        Lattice {
            nx,
            nz,
            frame: vec![0.0; (nx + 2) * (nz + 2)],
            past: flux.clone(),
            fuel: vec![0.0; cells],
            void: vec![0.0; cells],
            iodine: flux.clone(),
            xenon: vec![1.0; cells],
            oxidized: vec![0.0; cells],
            given: vec![0.0; cells],
            scorched: vec![false; cells],
            molten: vec![false; cells],
            depth: vec![0.0; nx],
            trim: vec![0.0; nx],
            share: vec![1.0; nx],
            local: vec![0.0; nx],
            burn: vec![0.0; nx],
            rich: vec![0.0; nx],
            pulled: None,
            flux,
            design: vec![0.0; cells],
            held: vec![0.0; cells],
            seen: (vec![], vec![]),
            spread: [spread[0] * (nx * nx) as f64, spread[1] * (nz * nz) as f64],
        }
    }

    /// Inna wielkosc rdzenia przy tej samej siatce.
    pub fn couple(&mut self, spread: [f64; 2]) {
        self.spread = [spread[0] * (self.nx * self.nx) as f64, spread[1] * (self.nz * self.nz) as f64];
    }
    /// Ile neutronow traci kazda komorka na rzecz sasiadow i otoczenia.
    pub fn lost(&self) -> Grid {
        self.clone().leak()
    }

    /// Bilans neutronow przechodzacych miedzy komorkami.
    fn leak(&mut self) -> Grid {
        let [dx, dz] = self.spread;
        let (nx, nz) = (self.nx, self.nz);
        // Ramka z odbitych neutronow dookola, zeby petla nie miala wyjatkow.
        let tall = nz + 2;
        let p = &mut self.frame;
        for x in 0..nx {
            let c = &mut p[(x + 1) * tall..(x + 2) * tall];
            c[1..=nz].copy_from_slice(&self.flux[x * nz..(x + 1) * nz]);
            (c[0], c[nz + 1]) = (c[1] * MIRROR, c[nz] * MIRROR);
        }
        for z in 0..tall {
            p[z] = p[tall + z] * MIRROR;
            p[(nx + 1) * tall + z] = p[nx * tall + z] * MIRROR;
        }
        let mut out = vec![0.0; nx * nz];
        for (x, o) in out.chunks_exact_mut(nz).enumerate() {
            let (a, r) = p[x * tall..].split_at(tall);
            let (c, b) = r.split_at(tall);
            let (a, b, up, down, c) = (&a[1..=nz], &b[1..=nz], &c[2..nz + 2], &c[..nz], &c[1..=nz]);
            for z in 0..nz {
                o[z] = dx * (a[z] + b[z] - 2.0 * c[z]) + dz * (down[z] + up[z] - 2.0 * c[z]);
            }
        }
        out
    }

    /// Dobiera rozlozenie paliwa tak, zeby przy wyjetych pretach i podanych sprzezeniach moc miala obecny ksztalt.
    pub fn plan(&mut self, feedback: &Grid) {
        let l = self.leak();
        self.design = (0..l.len()).map(|i| -l[i] / self.flux[i] - feedback[i]).collect();
    }

    /// Moc kazdej kolumny wzgledem sredniej.
    pub fn shares(&self) -> Vec<f64> {
        self.flux.chunks_exact(self.nz).map(mean).collect()
    }

    /// Jeden krok ksztaltu strumienia. Zwraca reaktywnosc calego rdzenia.
    pub fn sweep(&mut self, rho: &Grid) -> f64 {
        let l = self.leak();
        let n = self.flux.len();
        let (rho, l, f) = (&rho[..n], &l[..n], &mut self.flux[..n]);
        let all = sum(n, |i| f[i] * (l[i] + rho[i] * f[i])) / sum(n, |i| f[i] * f[i]);
        // Najdluzszy krok, przy ktorym strumien na pewno zostaje dodatni.
        let mut low = [f64::MAX; 4];
        for r in rho.chunks(4) {
            for (a, r) in low.iter_mut().zip(r) { if *r < *a { *a = *r } }
        }
        let least = low[0].min(low[1]).min(low[2]).min(low[3]);
        let step = 0.95 / (2.0 * (self.spread[0] + self.spread[1]) + (all - least).max(0.0) + 0.02);
        for i in 0..n {
            let v = f[i] + step * (l[i] + (rho[i] - all) * f[i]);
            f[i] = if v > 1.0e-9 { v } else { 1.0e-9 };
        }
        let k = 1.0 / mean(f);
        for v in f { *v *= k }
        all
    }

    /// Ustalony ksztalt i reaktywnosc dla podanych sprzezen.
    pub fn settle(&mut self, rho: &Grid) -> f64 {
        let mut last = self.sweep(rho);
        for n in 0..4000 {
            let now = self.sweep(rho);
            if n > 40 && (now - last).abs() < 1.0e-10 { return now }
            last = now;
        }
        last
    }

    /// Reaktywnosc, ktora wnosza prety, lokalnie. `tip` to grafit pod pretem, `gap` slup wody pod nim (czesc wysokosci).
    pub fn rods(&self, worth: f64, tip: f64, gap: f64, below: bool) -> Grid {
        let (nx, nz) = (self.nx, self.nz);
        let mut g = vec![0.0; nx * nz];
        // Jaka czesc pietra `z` lezy miedzy wysokosciami a i b.
        let part = |z: usize, a: f64, b: f64| ((b * nz as f64).min(z as f64 + 1.0) - (a * nz as f64).max(z as f64)).clamp(0.0, 1.0);
        for x in 0..nx {
            let d = self.depth[x];
            let (a, b) = if below { (0.0, d) } else { (1.0 - d, 1.0) };
            for z in 0..nz {
                g[x * nz + z] = self.local[x] - worth * part(z, a, b);
                if tip > 0.0 { g[x * nz + z] += tip * part(z, (gap - d).max(0.0), gap.min(1.0 - d)) }
            }
        }
        g
    }

    /// O ile spada reaktywnosc na jednostke ruchu pretow, przy obecnym ksztalcie strumienia.
    pub fn slope(&self, rods: f64, worth: f64, banks: bool, below: bool) -> f64 {
        let all: f64 = self.flux.iter().map(|f| f * f).sum();
        let (nx, nz) = (self.nx, self.nz);
        let mut s = 0.0;
        for x in 0..nx {
            let d = self.depth[x].clamp(0.0, 0.9999);
            let speed = (bank(x, rods + 0.01, banks) - bank(x, rods - 0.01, banks)) / 0.02;
            let z = ((if below { d } else { 1.0 - d }) * nz as f64).clamp(0.0, nz as f64 - 1.0) as usize;
            s += speed * self.flux[x * nz + z].powi(2) * nz as f64;
        }
        worth * s / all
    }
}

/// Glebokosc preta w kolumnie. W duzych rdzeniach co trzecia kolumna to prety sterujace: jada pierwsze, reszta czeka wyciagnieta.
pub fn bank(x: usize, rods: f64, banks: bool) -> f64 {
    let r = rods.clamp(0.0, 1.0);
    if !banks {
        r
    } else if x % 3 == 1 {
        (1.8 * r).min(1.0)
    } else {
        (1.8 * r - 0.8).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NX: usize = 12;
    const NZ: usize = 16;
    const CELLS: usize = NX * NZ;

    /// Jednorodny rdzen: wynik ma sie zgadzac ze wzorem na te sama siatke z brzegiem odbijajacym czesc neutronow.
    #[test]
    fn jednorodny_rdzen_jak_ze_wzoru() {
        let (dx, dz) = (4.0e-3, 9.0e-3);
        let mut l = Lattice::new([dx, dz], [NX, NZ]);
        let got = l.settle(&vec![0.01; CELLS]);
        // Wzdluz jednej osi: cos(k(n - srodek)), k z warunku na brzegu.
        let axis = |n: usize, d: f64| {
            let half = n as f64 / 2.0;
            let edge = |k: f64| (k * (half + 0.5)).cos() - MIRROR * (k * (half - 0.5)).cos();
            let (mut a, mut b) = (0.0, std::f64::consts::PI / (n as f64 + 1.0));
            for _ in 0..80 { let m = 0.5 * (a + b); if edge(m) > 0.0 { a = m } else { b = m } }
            -2.0 * d * (n * n) as f64 * (1.0 - a.cos())
        };
        let want = 0.01 + axis(NX, dx) + axis(NZ, dz);
        assert!((got - want).abs() < 1.0e-7, "{got} zamiast {want}");
    }

    #[test]
    fn wiekszy_rdzen_ma_wiecej_komorek() {
        assert_eq!(size([12, 16], [1.0, 1.0]), [12, 16]);
        assert_eq!(size([12, 16], [1.5, 1.25]), [18, 20]);
        assert_eq!(size([6, 8], [0.3, 0.3]), [6, 8]);
        let [x, z] = size([24, 18], [3.0, 2.0]);
        assert!(x % 3 == 0 && x * z <= 480 && x >= 24, "{x} {z}");
    }

    #[test]
    fn pret_spycha_moc_do_drugiej_polowy() {
        let mut l = Lattice::new([4.0e-4, 7.0e-4], [NX, NZ]);
        l.plan(&vec![0.0; CELLS]);
        let free = l.settle(&l.design.clone());
        assert!(free.abs() < 1.0e-6, "{free}");
        l.depth = vec![0.5; NX];
        let g = l.rods(0.1, 0.0, 0.0, false);
        let rho: Grid = (0..CELLS).map(|i| l.design[i] + g[i]).collect();
        let all = l.settle(&rho);
        let low: f64 = (0..CELLS).filter(|i| i % NZ < NZ / 2).map(|i| l.flux[i]).sum::<f64>() / CELLS as f64;
        assert!(all < 0.0 && all > -0.05 && low > 0.8, "{all} {low}");
        l.depth = vec![1.0; NX];
        let g = l.rods(0.1, 0.0, 0.0, false);
        let rho: Grid = (0..CELLS).map(|i| l.design[i] + g[i]).collect();
        assert!((l.settle(&rho) + 0.1).abs() < 1.0e-6);
    }
}
