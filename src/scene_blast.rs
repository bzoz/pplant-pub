//! Wybuch silnika statku: rdzen, bebny i rufa rozlatuja sie w prozni po liniach prostych, a na statku zostaje wrak.
//! Rysunek zalezy tylko od czasu od wybuchu, wiec wyglada tak samo po wczytaniu zapisu i przy kazdej predkosci gry.

use super::rocket::{bell, BERYL, ROTOR};
use super::*;
use crate::plant::rocket::DRUMS;

/// Kawalek i chmura gazu z iskrami (engine.wgsl).
const SHARD: f32 = 49.0;
const CLOUD: f32 = 50.0;
const PLUME: f32 = 55.0;
/// Rodzaje kawalkow, te same co w engine.wgsl.
const FUEL_ROD: f32 = 0.0;
const CASK: f32 = 1.0;
const SKIN: f32 = 2.0;
const FIN: f32 = 3.0;
const DUCT: f32 = 4.0;
const RIBS: f32 = 5.0;
const BRICK: f32 = 6.0;
const SLAG: f32 = 7.0;
const HOLE: f32 = 8.0;
/// Prostokat z wyrwa (shape.wgsl).
const BITTEN: f32 = 11.0;
/// Tyle sekund widac iskry.
const SPARKS: f32 = 45.0;

/// Staly szum 0..1: `n` to numer kawalka, a `k` to jego cecha.
fn dice(n: usize, k: u32) -> f32 {
    let h = (n as u32).wrapping_mul(2_654_435_761) ^ k.wrapping_mul(1_640_531_527);
    let h = (h ^ h >> 15).wrapping_mul(2_246_822_519);
    ((h ^ h >> 13) >> 8 & 0xFFFF) as f32 / 65535.0
}
/// To samo od -1 do 1.
fn sway(n: usize, k: u32) -> f32 {
    2.0 * dice(n, k) - 1.0
}
/// Temperatura po `t` sekundach swiecenia w prozni; male kawalki stygna szybciej [K].
fn cool(from: f32, t: f32, small: f32) -> f32 {
    (from.powi(-3) + 1.1e-10 * small * t).powf(-1.0 / 3.0)
}

/// Miejsce wybuchu: srodek wyrwy w kadlubie, jej polosie i strona rufy, a do tego sekundy od wybuchu i jego sila.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub hole: V2,
    pub r: V2,
    core: [f32; 4],
    aft: f32,
    pub t: f32,
    force: f32,
}

impl Blast {
    /// Gdzie punkt lezy w wyrwie: ponizej 1 nic nie zostalo.
    fn deep(&self, p: V2) -> f32 {
        ((p[0] - self.hole[0]) / self.r[0]).hypot((p[1] - self.hole[1]) / self.r[1])
    }
    pub fn gone(&self, p: V2) -> bool {
        self.deep(p) < 1.0
    }
    fn mid(&self) -> V2 {
        [(self.core[0] + self.core[2]) / 2.0, (self.core[1] + self.core[3]) / 2.0]
    }
}

/// Odlatujacy kawalek: skad leci, predkosc [jednostki rysunku na sekunde], `depth` w strone patrzacego, kat i obroty
/// na plaszczyznie rysunku, `flip` koziolkowanie, dlugosc i grubosc, rodzaj, temperatura na poczatku [K] i ziarno.
#[derive(Clone, Copy, Default)]
struct Bit {
    at: V2,
    go: V2,
    depth: f32,
    turn: f32,
    spin: f32,
    flip: f32,
    size: V2,
    kind: f32,
    hot: f32,
    seed: f32,
}

impl Scene<'_> {
    /// Wybuch silnika, jesli juz sie zdarzyl.
    pub(crate) fn blown(&self) -> Option<Blast> {
        let (p, _) = self.run?;
        let t = (p.time - p.rocket.burst?) as f32;
        let core = self.plan.first(Core)?;
        let h = Craft::of(self.plan)?.bay;
        let aft = if self.plan.first(Nozzle).is_some_and(|n| n.flip) { -1.0 } else { 1.0 };
        let c = core.bounds();
        // Tarcza chroni przod statku, wiec wyrwa zaczyna sie za nia, a siega az za tylna sciane.
        let front = self.plan.first(Reflector).map_or(c, |i| i.bounds());
        let (near, far) = if aft > 0.0 { (front[0] + 18.0, h[2] + 0.38 * (h[3] - h[1])) } else { (front[2] - 18.0, h[0] - 0.38 * (h[3] - h[1])) };
        let tall = 0.62 * (h[3] - h[1]);
        // Zimny rdzen zbiera wiecej energii, zanim sie rozleci, wiec kawalki sa szybsze.
        let force = (1.0 + 0.33 * (p.peak / 1.0e5).max(0.1).log10() as f32).clamp(0.8, 1.7);
        Some(Blast { hole: [(near + far) / 2.0, (c[1] + c[3]) / 2.0], r: [(far - near).abs() / 2.0, tall], core: c, aft, t: t.max(0.0), force })
    }

    /// Wygryza dziure we wszystkim, co narysowano od `first`, i zostawia nadtopiony brzeg.
    pub(crate) fn bite(&mut self, first: usize, b: &Blast) {
        let (c, r) = (self.at(b.hole), b.r[1] * self.zoom);
        let rim = cool(1650.0, b.t, 1.0);
        for s in &mut self.p.shapes[first..] {
            if s.geo[0] != 0.0 || s.geo[3] != 0.0 { continue }
            (s.geo[0], s.geo[3]) = (BITTEN, b.r[0] / b.r[1]);
            (s.alt, s.mat[3]) = ([c[0], c[1], r, 0.3], rim);
        }
    }

    /// Kawalek na swoim miejscu. `k` to powiekszenie: co leci ku nam, rosnie, a co ucieka, maleje.
    fn shard(&mut self, at: V2, way: f32, size: V2, k: f32, mat: [f32; 3], roll: f32, lean: f32) {
        let d = [way.cos() * size[0] * k / 2.0, way.sin() * size[0] * k / 2.0];
        self.bar([at[0] - d[0], at[1] - d[1]], [at[0] + d[0], at[1] + d[1]], size[1] * k, [1.0; 4], [SHARD, mat[0], mat[1], mat[2]]);
        self.p.shapes.last_mut().unwrap().alt = [roll, k, 1.0, lean];
    }
    /// Miejsce i powiekszenie czegos, co od wybuchu leci po linii prostej. Brak: minelo juz patrzacego albo wylecialo z kadru.
    fn flight(&self, b: &Blast, at: V2, go: V2, depth: f32) -> Option<(V2, f32)> {
        const EYE: f32 = 1500.0;
        let near = 1.0 - depth * b.force * b.t / EYE;
        if near < 0.22 { return None }
        let (k, c) = (1.0 / near, b.mid());
        let t = b.t * b.force;
        let p = [c[0] + (at[0] + go[0] * t - c[0]) * k, c[1] + (at[1] + go[1] * t - c[1]) * k];
        ((p[0] - c[0]).abs() < 3200.0 && (p[1] - c[1]).abs() < 2200.0 && k > 0.05).then_some((p, k))
    }
    fn fly(&mut self, b: &Blast, q: &Bit) {
        let Some((at, k)) = self.flight(b, q.at, q.go, q.depth) else { return };
        // Plyta, ktora koziolkuje, raz jest szeroka, a raz widac tylko jej krawedz.
        let lean = if q.flip == 0.0 { 0.0 } else { (q.flip * b.t).sin() };
        let thin = if q.flip == 0.0 { 1.0 } else { (1.0 - lean * lean).sqrt().max(0.16) };
        let small = 38.0 / q.size[0].min(3.0 * q.size[1]).max(8.0);
        self.shard(at, q.turn + q.spin * b.t, [q.size[0], q.size[1] * thin], k, [q.kind, if q.hot > 0.0 { cool(q.hot, b.t, small) } else { 0.0 }, q.seed], q.spin * b.t * 57.3 * 2.0, lean);
    }

    /// Wszystko, co odlecialo. `near` to kawalki przed statkiem, a reszta jest za nim.
    pub(crate) fn scatter(&mut self, b: &Blast, near: bool) {
        let mut all: Vec<Bit> = vec![];
        let (c, core, aft) = (b.mid(), b.core, b.aft);
        let (cw, ch) = (core[2] - core[0], core[3] - core[1]);
        let h = Craft::of(self.plan).map_or(core, |q| q.bay);
        // Od srodka na zewnatrz, z rozrzutem; tarcza zaslania przod, wiec prawie wszystko leci ku rufie i na boki.
        let out = |p: V2, n: usize, v: f32| {
            let a = (p[1] - c[1]).atan2((p[0] - c[0]) * aft) + 0.7 * sway(n, 90);
            [aft * v * (a.cos() * 0.85 + 0.30), v * a.sin()]
        };
        for n in 0..64 {
            let at = [core[0] + cw * dice(n, 1), core[1] + ch * dice(n, 2)];
            // Kilka kawalkow ledwo sie rusza i jeszcze po pol minuty wisi przy wraku.
            let v = if n % 7 == 0 { 7.0 + 30.0 * dice(n, 3) } else { 70.0 + 780.0 * dice(n, 3).powf(1.8) };
            let long = 12.0 + 62.0 * dice(n, 4).powi(2);
            all.push(Bit { at, go: out(at, n, v), depth: 0.55 * v * sway(n, 5), turn: 0.3 * sway(n, 6), spin: (0.4 + 0.012 * v.min(500.0)) * sway(n, 7), size: [long, 9.0 + 7.0 * dice(n, 8)], kind: FUEL_ROD, hot: 2700.0 + 700.0 * dice(n, 9), seed: dice(n, 10), ..Default::default() });
        }
        let refl = self.plan.first(Reflector).map_or(core, |i| i.bounds());
        for n in 100..130 {
            let at = [refl[0] + (refl[2] - refl[0]) * dice(n, 1), if n % 2 == 0 { refl[1] + 0.8 * (core[1] - refl[1]) * dice(n, 2) } else { refl[3] - 0.8 * (refl[3] - core[3]) * dice(n, 2) }];
            let v = if n % 9 == 0 { 9.0 + 14.0 * dice(n, 3) } else { 60.0 + 420.0 * dice(n, 3) };
            let size = 20.0 + 44.0 * dice(n, 4);
            all.push(Bit { at, go: out(at, n, v), depth: 0.5 * v * sway(n, 5), turn: 3.0 * dice(n, 6), spin: 2.6 * sway(n, 7), size: [size, size * (0.5 + 0.4 * dice(n, 8))], kind: BRICK, hot: 900.0 + 700.0 * dice(n, 9), seed: dice(n, 10), ..Default::default() });
        }
        // Dwanascie bebnow stoi w pierscieniu, wiec kazdy leci w inna strone, takze ku nam i od nas.
        let ring = (c[1] - refl[1] + core[1] - refl[1]).abs() / 2.0 + 0.25 * ch;
        for n in 0..DRUMS {
            let a = std::f32::consts::TAU * n as f32 / DRUMS as f32;
            let v = if n == 7 { 16.0 } else { 150.0 + 260.0 * dice(n, 203) };
            let at = [c[0] + 6.0 * sway(n, 201), c[1] - ring * a.cos()];
            all.push(Bit { at, go: [aft * v * (0.15 + 0.6 * dice(n, 204)), -v * a.cos() + 0.35 * v * sway(n, 205)], depth: 0.75 * v * a.sin(), turn: 0.05 * sway(n, 206), spin: if n == 7 { 0.16 } else { 0.5 + 1.6 * dice(n, 207) } * if n % 2 == 0 { 1.0 } else { -1.0 }, size: [cw * 0.94, 42.0], kind: CASK, hot: 760.0 + 260.0 * dice(n, 208), seed: dice(n, 209), ..Default::default() });
        }
        // Poszycie: gorna i dolna sciana pekaja na pasy, a tylna leci do tylu w calosci na kawalki.
        let step = 58.0;
        for (s, y) in [(0usize, h[1] - 7.0), (1, h[3] + 7.0)] {
            let mut x = h[0];
            while x < h[2] {
                let (n, at) = (300 + s * 60 + ((x - h[0]) / step) as usize, [x + step / 2.0, y]);
                if b.gone(at) {
                    let v = 60.0 + 230.0 * dice(n, 1);
                    all.push(Bit { at, go: out(at, n, v), depth: v * (0.25 + 0.9 * sway(n, 5)), turn: 0.12 * sway(n, 6), spin: 2.4 * sway(n, 7), flip: 1.0 + 2.6 * dice(n, 8), size: [step * (0.9 + 0.5 * dice(n, 4)), 30.0], kind: SKIN, hot: 900.0, seed: dice(n, 10), ..Default::default() });
                }
                x += step;
            }
        }
        let wall = if aft > 0.0 { h[2] + 7.0 } else { h[0] - 7.0 };
        let mut y = h[1];
        while y < h[3] {
            let (n, at) = (440 + ((y - h[1]) / step) as usize, [wall, y + step / 2.0]);
            if b.gone(at) {
                let v = 110.0 + 360.0 * dice(n, 1);
                all.push(Bit { at, go: [aft * v, 0.9 * v * (at[1] - c[1]) / (h[3] - h[1]) * 2.0 + 0.2 * v * sway(n, 2)], depth: 0.8 * v * sway(n, 5), turn: std::f32::consts::FRAC_PI_2 + 0.1 * sway(n, 6), spin: 2.2 * sway(n, 7), flip: 1.2 + 2.0 * dice(n, 8), size: [step * (1.0 + 0.4 * dice(n, 4)), 28.0], kind: SKIN, hot: 1000.0, seed: dice(n, 10), ..Default::default() });
            }
            y += step;
        }
        // Tylna sciana przedzialu odlatuje od nas.
        for n in 500..522 {
            let at = [b.hole[0] + 0.8 * b.r[0] * sway(n, 1), b.hole[1] + 0.75 * b.r[1] * sway(n, 2)];
            if at[0] < h[0] || at[0] > h[2] || at[1] < h[1] || at[1] > h[3] { continue }
            let v = 40.0 + 200.0 * dice(n, 3);
            let size = 50.0 + 80.0 * dice(n, 4);
            all.push(Bit { at, go: out(at, n, v), depth: -(80.0 + 420.0 * dice(n, 5)), turn: 3.0 * dice(n, 6), spin: 1.4 * sway(n, 7), flip: 0.6 + 1.8 * dice(n, 8), size: [size, size * (0.55 + 0.4 * dice(n, 9))], kind: RIBS, hot: 800.0, seed: dice(n, 10) });
        }
        // Rury, ktore biegly wokol rdzenia.
        for n in 600..611 {
            let a = std::f32::consts::TAU * dice(n, 1);
            let at = [c[0] + 0.7 * cw * a.cos(), c[1] + 1.4 * ch * a.sin()];
            let v = if n == 604 { 21.0 } else { 80.0 + 330.0 * dice(n, 3) };
            all.push(Bit { at, go: out(at, n, v), depth: 0.6 * v * sway(n, 5), turn: 3.1 * dice(n, 6), spin: 2.0 * sway(n, 7), size: [36.0 + 90.0 * dice(n, 4), 15.0 + 9.0 * dice(n, 8)], kind: DUCT, hot: 600.0, seed: dice(n, 10), ..Default::default() });
        }
        // Dalsze sa z tylu.
        all.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        for q in all.iter().filter(|q| (q.depth > 0.0) == near) { self.fly(b, q) }
        if near {
            self.nozzle_halves(b);
            self.rotor_loose(b);
        } else {
            self.cage_loose(b, h);
        }
    }

    /// Dysza peka wzdluz: polowki dzwonu odlatuja za rufe i powoli sie obracaja.
    fn nozzle_halves(&mut self, b: &Blast) {
        let Some(i) = self.plan.first(Nozzle).cloned() else { return };
        let (q, half) = (i.bounds(), 0.5 * i.size[1]);
        let x = |u: f32| if i.flip { q[2] - u * i.size[0] } else { q[0] + u * i.size[0] };
        for (n, (s, u0, u1, v, spin, depth)) in [(-1.0f32, 0.16f32, 1.0f32, [150.0f32, -118.0f32], -0.55f32, 60.0f32), (1.0, 0.20, 0.62, [120.0, 150.0], 1.1, -40.0), (1.0, 0.64, 1.0, [235.0, 92.0], 0.8, 110.0)].into_iter().enumerate() {
            let hub = [x((u0 + u1) / 2.0), i.center()[1] + s * 0.5 * half];
            let Some((at, k)) = self.flight(b, hub, [b.aft * v[0], v[1]], depth) else { continue };
            let (sin, cos) = (spin * b.t).sin_cos();
            let put = |p: V2| { let d = [p[0] - hub[0], p[1] - hub[1]]; [at[0] + k * (d[0] * cos - d[1] * sin), at[1] + k * (d[0] * sin + d[1] * cos)] };
            let steps = ((u1 - u0) * 34.0) as usize;
            let heat = cool(1500.0, b.t, 1.6);
            let live = ((heat - 760.0) / 700.0).clamp(0.0, 1.0);
            let (quiet, wide) = (if self.real() { BEHIND } else { [0.0; 4] }, i.size[0] / 34.0 * 1.12 * k);
            for m in 0..steps {
                let u = u0 + (u1 - u0) * (m as f32 + 0.5) / steps as f32;
                let w = bell(u) * half * s;
                // Wnetrze polowki: ku osi robi sie ciemniejsze, a brzeg jest postrzepiony.
                let cut = 0.05 + 0.42 * dice(m / 2 + 40 * n, 700);
                let tube = if m % 2 == 0 { 0.16 } else { 0.22 };
                for (a, z, dark) in [(cut, 0.62, 0.55), (0.62, 1.0, 1.0)] {
                    if z <= a { continue }
                    let g = tube * dark;
                    let col = blend([g * 0.92, g, g * 1.15, 1.0], hex(0xE8602A), 0.55 * live * dark);
                    self.bar(put([x(u), i.center()[1] + w * a]), put([x(u), i.center()[1] + w * z]), wide, col, quiet);
                }
            }
            for m in 0..steps {
                let at = |m: usize| { let u = u0 + (u1 - u0) * m as f32 / steps as f32; put([x(u), i.center()[1] + bell(u) * half * s]) };
                let skirt = u0 + (u1 - u0) * m as f32 / steps as f32 > 0.56;
                let (col, w) = if skirt { (hex(0x3B3A3E), 5.0) } else { (hex(0x8E9AA6), 9.0) };
                self.bar(at(m), at(m + 1), w * k, col, if self.real() { [STEEL, 1.0, 1.0, 0.0] } else { [0.0; 4] });
                if live > 0.0 { self.ember(at(m), at(m + 1), 2.6 * k, live) }
            }
        }
    }
    /// Zarzaca sie krawedz.
    fn ember(&mut self, a: V2, z: V2, w: f32, k: f32) {
        let mat = if self.real() { [LAMP, 1.6 * k, 0.0, 0.0] } else { [0.0; 4] };
        self.bar(a, z, w, alpha(blend(hex(0x5A1A10), hex(0xFFA04A), k), k.sqrt()), mat);
    }

    /// Turbopompa wyrwana z rur: wirnik kreci sie dalej, bo w prozni nic go nie hamuje.
    fn rotor_loose(&mut self, b: &Blast) {
        let Some(i) = self.plan.first(Turbopump).cloned() else { return };
        let c = i.center();
        let Some((at, k)) = self.flight(b, c, [b.aft * 34.0, if c[1] > b.hole[1] { 27.0 } else { -27.0 }], 12.0) else { return };
        let way = 0.31 * b.t;
        let put = |a: f32, n: f32| [at[0] + k * (a * way.cos() - n * way.sin()), at[1] + k * (a * way.sin() + n * way.cos())];
        let (r, steel) = (0.36 * i.size[1], if self.real() { [STEEL, 1.0, 1.0, 0.0] } else { [0.0; 4] });
        let gap = 0.235 * i.size[0];
        self.bar(put(-gap, 0.0), put(gap, 0.0), 24.0 * k, self.steel(), steel);
        self.shard(put(-gap - 0.9 * r, 0.4 * r), way + 1.9, [46.0, 20.0], k, [DUCT, 0.0, 0.31], 0.0, 0.0);
        self.shard(put(gap + 0.8 * r, -0.5 * r), way - 0.9, [38.0, 22.0], k, [DUCT, 0.0, 0.77], 0.0, 0.0);
        for (a, gas) in [(-gap, 0.0), (gap, 1.0)] {
            let q = self.at(put(a, 0.0));
            let disc = |s: &mut Self, r: f32, col: Col, mat: [f32; 4]| s.p.push(Shape { ab: [q[0], q[1], q[0], q[1]], geo: [7.0, r * k * s.zoom, 0.0, 0.0], col, alt: [0.0; 4], mat });
            disc(self, r + 6.0, if gas > 0.0 { hex(0x8A7C6C) } else { hex(0x8C98A5) }, steel);
            disc(self, r, [1.0; 4], [ROTOR, (way * 0.9 + 1.7 * b.t).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU, gas, 0.0]);
        }
    }

    /// Kratownica, ktora trzymala dysze, i gorny radiator przy rufie.
    fn cage_loose(&mut self, b: &Blast, h: [f32; 4]) {
        let k0 = ((h[3] - h[1]) / 560.0).clamp(0.5, 1.6);
        let wall = if b.aft > 0.0 { h[2] } else { h[0] };
        let mat = if self.real() { [STEEL, 1.0, 1.0, 0.0] } else { [0.0; 4] };
        for n in 800..816 {
            let at = [wall + b.aft * (30.0 + 170.0 * dice(n, 1)), h[1] + (h[3] - h[1]) * dice(n, 2)];
            let v = if n == 805 { 14.0 } else { 90.0 + 380.0 * dice(n, 3) };
            let go = [b.aft * v, 1.3 * v * (at[1] - b.hole[1]) / (h[3] - h[1])];
            let Some((q, k)) = self.flight(b, at, go, -0.4 * v * dice(n, 4)) else { continue };
            let (sin, cos) = (3.1 * dice(n, 5) + 2.2 * sway(n, 6) * b.t).sin_cos();
            let l = k * (40.0 + 70.0 * dice(n, 7));
            self.bar([q[0] - l * cos, q[1] - l * sin], [q[0] + l * cos, q[1] + l * sin], 7.0 * k, if self.real() { hex(0x6E675F) } else { hex(0x8FA3C4) }, mat);
        }
        // Radiator, ktory stracil sciane, zostal tylko pchniety, wiec odplywa powoli i w calosci. W pozostalych sa dziury po odlamkach.
        for (s, y) in [(-1.0f32, h[1] - 128.0 * k0), (1.0, h[3] + 128.0 * k0)] {
            for (n, t0) in [0.17f32, 0.50].into_iter().enumerate() {
                let (x0, x1) = (h[0] + t0 * (h[2] - h[0]), h[0] + (t0 + 0.25) * (h[2] - h[0]));
                let at = [(x0 + x1) / 2.0, y];
                if !b.gone([at[0], if s < 0.0 { h[1] } else { h[3] }]) { continue }
                if let Some((q, k)) = self.flight(b, at, [b.aft * 9.0, s * 24.0], -18.0) {
                    self.shard(q, 0.052 * s * b.t * b.aft + if s > 0.0 { std::f32::consts::PI } else { 0.0 }, [x1 - x0, 140.0 * k0], k, [FIN, 0.0, 0.4 + 0.1 * n as f32], 0.0, 0.25 * (0.1 * b.t).sin());
                }
            }
        }
    }
    /// Dziury, ktore odlamki wybily w radiatorach, zanim polecialy dalej.
    pub(crate) fn riddled(&mut self, b: &Blast) {
        let Some(h) = Craft::of(self.plan).map(|c| c.bay) else { return };
        let (k, long) = (((h[3] - h[1]) / 560.0).clamp(0.5, 1.6), h[2] - h[0]);
        for n in 0..13 {
            let (s, close) = (if n % 3 == 0 { 1.0 } else { -1.0 }, n % 5 != 0);
            let t0 = if close == (b.aft > 0.0) { 0.50 } else { 0.17 };
            let x = h[0] + long * (t0 + 0.02 + 0.21 * dice(n, 951));
            let y = if s < 0.0 { h[1] - k * (72.0 + 112.0 * dice(n, 952)) } else { h[3] + k * (72.0 + 112.0 * dice(n, 952)) };
            let far = (x - b.mid()[0]).hypot(y - b.mid()[1]);
            // Dziura powstaje, gdy doleci do niej odlamek.
            if far > 1500.0 * b.t || b.gone([x, if s < 0.0 { h[1] } else { h[3] }]) { continue }
            let size = 6.0 + 20.0 * dice(n, 953).powi(2);
            self.shard([x, y], (y - b.mid()[1]).atan2(x - b.mid()[0]), [1.7 * size, size], 1.0, [HOLE, 0.0, dice(n, 954)], 0.0, 0.0);
        }
    }

    /// Wodor uciekajacy z dziury w rurze albo z jej urwanego konca.
    pub(crate) fn spray(&mut self) {
        let Some((p, m)) = self.run.filter(|r| r.0.spec.engine.is_some()) else { return };
        let push = (p.rocket.valve * (p.rocket.tank / 100.0).min(1.0)) as f32;
        let (at, dir, k) = if self.blown().is_some() {
            let Some((q, d)) = self.plan.snap() else { return };
            ([q[0] + 8.0 * d[0], q[1] + 8.0 * d[1]], d, 1.0)
        } else {
            let Some((q, d, role)) = m.hole else { return };
            let off = pipe_width(role) / 2.0 + 4.0;
            ([q[0] + off * d[0], q[1] + off * d[1]], d, 0.8)
        };
        if push < 0.02 { return }
        let far = 620.0 * k;
        let c = self.at(at);
        self.block([at[0] - far, at[1] - far, at[0] + far, at[1] + far], 0.0, 0.0, 0.0, [1.0; 4], [PLUME, dir[1].atan2(dir[0]), push * k, far], c);
    }

    /// Rozgrzany gaz i iskry. W prozni nic ich nie hamuje: kazda drobina leci prosto, wiec chmura tylko rosnie i rzednie.
    pub(crate) fn fireball(&mut self, b: &Blast) {
        if b.t > SPARKS { return }
        let c = self.at(b.mid());
        let r = (240.0 + 3300.0 * b.t).min(2600.0) * b.force.max(1.0);
        let m = b.mid();
        self.block([m[0] - r, m[1] - r, m[0] + r, m[1] + r], 0.0, 0.0, 0.0, [1.0; 4], [CLOUD, b.t, b.aft * b.force, 0.0], c);
    }

    /// To, co zostaje na statku: zbiornik, tarcza z rozchlapanym paliwem, przod reflektora i urwane rury.
    pub(super) fn wreckage(&mut self, b: &Blast) {
        let Some((p, _)) = self.run else { return };
        let r = p.rocket.clone();
        let items = self.plan.items.clone();
        for i in items.iter().filter(|i| i.kind == Tank) { self.hydrogen(i) }
        for i in items.iter().filter(|i| i.kind == Shield) { self.shield(i) }
        if let Some(i) = items.iter().find(|i| i.kind == Reflector) { self.stump(i, b, &r) }
        if let Some(i) = items.iter().find(|i| i.kind == Shield) { self.splash(i, b, &r) }
        self.torn_pipes(b);
        for i in items.iter().filter(|i| i.kind.inline()) { self.gear(i, None) }
        self.cables(b);
        self.spray();
        self.scatter(b, true);
        self.fireball(b);
    }

    /// Przednia scianka reflektora: tyle zostalo na kadlubie, a z niej stercza ulamane prety.
    fn stump(&mut self, i: &Item, b: &Blast, r: &crate::plant::rocket::Rocket) {
        let (q, w) = (i.bounds(), 8.0);
        let first = self.p.shapes.len();
        self.block([q[0] + w, q[1] + w, q[2] - w, q[3] - w], 8.0, 0.0, 0.0, [1.0; 4], [BERYL, r.mirror as f32, 0.0, 0.0], [0.0; 2]);
        self.wall(q, 16.0, w, false);
        self.bite(first, b);
        let x = if b.aft > 0.0 { b.core[0] } else { b.core[2] };
        self.bar([x, b.core[1] + 4.0], [x, b.core[3] - 22.0], 5.0, self.steel(), if self.real() { [STEEL, 1.0, 1.0, 0.0] } else { [0.0; 4] });
        for n in 0..6 {
            let long = 12.0 + 46.0 * dice(n, 901);
            let y = b.core[1] + (b.core[3] - b.core[1]) * (n as f32 + 0.5) / 7.0;
            self.shard([x + b.aft * (long / 2.0 - 3.0), y], 0.16 * sway(n, 902), [long, 16.0], 1.0, [FUEL_ROD, r.fuel[n % 3] as f32 * (0.86 + 0.12 * dice(n, 903)), dice(n, 904)], 0.0, 0.0);
        }
        // Silniki bebnow zostaly z przodu, z walkami bez bebnow.
        let face = if b.aft > 0.0 { q[0] } else { q[2] };
        for y in [(q[1] + b.core[1]) / 2.0, (q[3] + b.core[3]) / 2.0] {
            self.bar([face - b.aft * 7.0, y], [face + b.aft * 26.0, y + 5.0], 6.0, self.steel(), if self.real() { [STEEL, 1.0, 1.0, 0.0] } else { [0.0; 4] });
            let m = [face - b.aft * 19.0, y];
            self.slab([m[0] - 12.0, m[1] - 11.0, m[0] + 12.0, m[1] + 11.0], 3.0, hex(0x33505E), if self.real() { PAINTED } else { [0.0; 4] });
        }
    }

    /// Paliwo rozchlapane na tarczy: najpierw swieci, a po kilku minutach to juz ciemne bryly.
    fn splash(&mut self, i: &Item, b: &Blast, r: &crate::plant::rocket::Rocket) {
        let q = i.bounds();
        let (face, tall) = (if b.aft > 0.0 { q[2] } else { q[0] }, q[3] - q[1]);
        // Osmalona strona tarczy.
        for n in 0..5 {
            let w = i.size[0] * (0.16 + 0.10 * n as f32);
            let (x0, x1) = if b.aft > 0.0 { (face - w, face) } else { (face, face + w) };
            self.slab([x0, q[1] + 7.0 * n as f32, x1, q[3] - 7.0 * n as f32], 0.0, [0.02, 0.018, 0.02, 0.24], [0.0; 4]);
        }
        for n in 0..17 {
            // Najwiecej na wprost rdzenia, a dalej juz tylko krople.
            let v = 0.5 * (sway(n, 912) + sway(n, 917));
            let long = (10.0 + 52.0 * dice(n, 913).powi(2)) * (1.0 - 0.55 * v.abs());
            let at = [face + b.aft * (0.10 * long - 2.0), q[1] + tall * (0.5 + 0.47 * v)];
            self.shard(at, std::f32::consts::FRAC_PI_2 + 0.22 * sway(n, 914), [long, 7.0 + 0.30 * long], 1.0, [SLAG, r.fuel[n % 3] as f32 * (0.88 + 0.14 * dice(n, 915)), dice(n, 916)], 0.0, 0.0);
        }
    }

    /// Rury konczace sie tam, gdzie zaczyna sie wyrwa.
    fn torn_pipes(&mut self, b: &Blast) {
        let pump = self.plan.first(Turbopump).map(|i| i.id);
        let h = Craft::of(self.plan).map_or([f32::MIN, f32::MIN, f32::MAX, f32::MAX], |c| c.bay);
        for (id, w) in stack(self.plan, self.check) {
            let Some(q) = self.plan.pipes.iter().find(|p| p.id == id).cloned() else { continue };
            let (role, fwd) = self.check.role(id);
            let mut path = self.plan.path(&q);
            if !fwd { path.reverse() }
            let feed = role == Role::Suction && pump.is_some_and(|n| [q.from.0, q.to.0].contains(&n));
            let own = self.lane((id, 2), |l| l.head);
            if feed {
                if let Some((end, _)) = self.plan.snap() { if let Some(z) = path.last_mut() { *z = end } }
                self.stub(&path, w, own.unwrap_or_default());
                continue;
            }
            // Pozostale: zostaja kawalki, ktore leza poza wyrwa i w kadlubie.
            let stays = |p: V2| b.deep(p) > 1.03 && p[0] > h[0] && p[0] < h[2] && p[1] > h[1] && p[1] < h[3];
            let mut run: Vec<V2> = vec![];
            let mut parts: Vec<Vec<V2>> = vec![];
            for s in path.windows(2) {
                let l = (s[1][0] - s[0][0]).hypot(s[1][1] - s[0][1]);
                let steps = (l / 6.0).ceil().max(1.0) as usize;
                for m in 0..=steps {
                    let p = [s[0][0] + (s[1][0] - s[0][0]) * m as f32 / steps as f32, s[0][1] + (s[1][1] - s[0][1]) * m as f32 / steps as f32];
                    if stays(p) {
                        // Na prostej wystarcza oba konce.
                        if m > 1 && run.len() > 1 { *run.last_mut().unwrap() = p } else { run.push(p) }
                    } else if !run.is_empty() { parts.push(std::mem::take(&mut run)) }
                }
            }
            parts.push(run);
            for mut q in parts {
                q.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1.0);
                let l: f32 = q.windows(2).map(|s| (s[1][0] - s[0][0]).hypot(s[1][1] - s[0][1])).sum();
                if q.len() > 1 && l > 45.0 { self.stub(&q, w, if role == Role::Suction { own.unwrap_or_default() } else { [0.0; 4] }) }
            }
        }
    }
    /// Kawalek rury z tym, co w nim jest, i poszarpanym koncem.
    fn stub(&mut self, pts: &[V2], w: f32, mat: [f32; 4]) {
        if pts.len() < 2 { return }
        let first = self.p.shapes.len();
        self.tube(pts, w, [0.0; 4], 1.0);
        self.contents(pts, w, mat, 1.0);
        if self.real() { self.aside(first) }
        let (a, z) = (pts[pts.len() - 2], pts[pts.len() - 1]);
        let l = (z[0] - a[0]).hypot(z[1] - a[1]).max(0.1);
        let (d, n) = ([(z[0] - a[0]) / l, (z[1] - a[1]) / l], [-(z[1] - a[1]) / l, (z[0] - a[0]) / l]);
        let pt = |x: f32, y: f32| [z[0] + d[0] * x + n[0] * y, z[1] + d[1] * x + n[1] * y];
        let mat = if self.real() { BEHIND } else { [0.0; 4] };
        for (s, bend, long) in [(-1.0, 8.0, 15.0), (1.0, 4.0, 21.0), (-0.45, -2.0, 9.0), (0.5, 1.0, 7.0)] {
            self.bar(pt(-4.0, s * (w / 2.0 + 1.0)), pt(long, s * (w / 2.0 + 1.0) + s * bend), 3.4, hex(0xA9B4BE), mat);
        }
    }

    /// Kable wystajace z brzegu wyrwy: najpierw faluja, potem zastygaja, i odgiete blachy poszycia.
    fn cables(&mut self, b: &Blast) {
        let Some(h) = Craft::of(self.plan).map(|c| c.bay) else { return };
        let calm = (-b.t / 14.0).exp();
        for n in 0..9 {
            // Tylko na tym brzegu, ktory zostal w kadlubie.
            let a = std::f32::consts::PI * (0.66 + 0.60 * n as f32 / 8.0);
            let from = [b.hole[0] + b.aft * 1.02 * b.r[0] * a.cos(), b.hole[1] + 1.02 * b.r[1] * a.sin()];
            if from[0] < h[0] || from[0] > h[2] || from[1] < h[1] || from[1] > h[3] { continue }
            let col = [hex(0xB8642C), hex(0x7A828A), hex(0x2B2F36), hex(0xC7A24A)][n % 4];
            let long = 40.0 + 80.0 * dice(n, 922);
            let mut way = if b.aft > 0.0 { 0.0 } else { std::f32::consts::PI } + 0.8 * sway(n, 923);
            let mut at = from;
            for m in 0..9 {
                way += 0.34 * sway(n, 924) + 0.20 * (m as f32 * 0.9 + dice(n, 925) * 6.0).sin() + 0.09 * calm * (b.t * (1.4 + dice(n, 926)) + m as f32 * 0.7).sin();
                let to = [at[0] + long / 9.0 * way.cos(), at[1] + long / 9.0 * way.sin()];
                self.bar(at, to, 3.2, col, if self.real() { BEHIND } else { [0.0; 4] });
                at = to;
            }
        }
        let k = ((h[3] - h[1]) / 560.0).clamp(0.5, 1.6);
        // Gdzie wyrwa przecina gorna i dolna sciane, blacha zawija sie na zewnatrz.
        for (y, s) in [(h[1] - 7.0 * k, -1.0f32), (h[3] + 7.0 * k, 1.0)] {
            let v = ((y - b.hole[1]) / b.r[1]).clamp(-1.0, 1.0);
            let reach = b.r[0] * (1.0 - v * v).sqrt();
            let x = b.hole[0] - b.aft * reach;
            if x < h[0] || x > h[2] { continue }
            let way = s * b.aft * 0.75 + if b.aft > 0.0 { 0.0 } else { std::f32::consts::PI };
            self.shard([x + 21.0 * way.cos() - 6.0 * b.aft, y + 21.0 * way.sin()], way, [62.0 * k, 15.0 * k], 1.0, [SKIN, cool(1300.0, b.t, 1.0), 0.37 + 0.2 * s], 0.0, 0.3);
            self.shard([x + 12.0 * way.cos(), y - s * 14.0 + 12.0 * way.sin()], way + 0.5 * s * b.aft, [40.0 * k, 9.0 * k], 1.0, [SKIN, cool(1200.0, b.t, 1.0), 0.71 + 0.2 * s], 0.0, -0.3);
        }
    }
}
