//! Rysuje silnik jadrowy statku w przekroju: zbiornik wodoru, tarcze, turbopompe, reflektor z bebnami, rdzen, dysze i gaz za nia.
//! Wnetrza maluje karta (engine.wgsl), a tutaj jest ich uklad.

use super::*;
use crate::flow::Sight;
use crate::fluid::{Fill, Flow};
use crate::plant::rocket::{DRUMS, FLOW, HOT};

/// Materialy z engine.wgsl.
const BELL: f32 = 41.0;
const JET: f32 = 42.0;
const RODS: f32 = 43.0;
const DRUM: f32 = 44.0;
const LIQUID: f32 = 45.0;
pub(super) const ROTOR: f32 = 46.0;
const LAYERS: f32 = 47.0;
pub(super) const BERYL: f32 = 48.0;

/// W tym miejscu dlugosci dyszy wodor wchodzi do jej scianki.
const SKIRT: f32 = 0.56;
/// Polowa wysokosci dyszy wzgledem polowy ramki, ta sama co w engine.wgsl.
pub fn bell(u: f32) -> f32 {
    if u < 0.17 {
        let v = ((u - 0.03) / 0.14).clamp(0.0, 1.0);
        return 0.46 - 0.36 * v * v * (3.0 - 2.0 * v);
    }
    let w = ((u - 0.17) / 0.83).min(1.0);
    let v = w * w * 1.07 / (w + 0.07);
    0.10 + 0.83 * (1.75 * v - 0.75 * v * v)
}
/// Miejsce na rysunku elementu: ulamek szerokosci (takze w lustrzanym odbiciu) i wysokosci.
fn inside(i: &Item, u: f32, v: f32) -> V2 {
    let b = i.bounds();
    [if i.flip { b[2] - u * i.size[0] } else { b[0] + u * i.size[0] }, b[1] + v * i.size[1]]
}
/// Od ramki dyszy do kolektora na jej sciance.
pub(super) fn shy(i: &Item) -> f32 {
    (0.5 * i.size[1] * (1.0 - bell(SKIRT)) - 18.0).max(0.0)
}
/// Jak bardzo rosna banki z engine.wgsl (`bubbles`), zeby zajac taka czesc zbiornika: piec warstw, a w kazdej kola roznej wielkosci.
fn swell(part: f32) -> f32 {
    let many = 0.30 + 0.70 * { let v = (part / 0.5).clamp(0.0, 1.0); v * v * (3.0 - 2.0 * v) };
    let took = |g: f32| {
        let disc = (0..8).map(|n| std::f32::consts::PI * (0.46 * g * (0.3 + 0.7 * (n as f32 + 0.5) / 8.0).sqrt()).min(0.47).powi(2)).sum::<f32>() / 8.0;
        1.0 - (1.0 - many * disc).powi(5)
    };
    let (mut lo, mut hi) = (0.0, 1.35);
    for _ in 0..20 { let g = 0.5 * (lo + hi); if took(g) < part { lo = g } else { hi = g } }
    lo
}
/// Zaokraglenie zbiornika wodoru.
pub(super) fn dome(i: &Item) -> f32 {
    0.36 * i.size[0].min(i.size[1])
}

/// Co plynie w rurach silnika. Do zaworu ciecz stoi zawsze, a dalej jest jej tyle, ile naprawde plynie.
impl Sight<'_> {
    pub(crate) fn propellant(&self, role: Role, before: bool) -> Flow {
        let (r, [liquid, gas]) = (&self.p.rocket, self.m.rush);
        // Po wybuchu wodor leci prosto z urwanej rury.
        let some = r.flow > 1.0e-4 || r.burst.is_some() && r.valve > 0.02 && r.tank > 0.0;
        let cold = Flow { v: if some { liquid } else { 0.0 }, fill: Fill::Full, ..Default::default() };
        match role {
            Role::Suction if before => if r.tank > 0.0 { cold } else { Flow::default() },
            Role::Suction if some && r.burst.is_some() => Flow { foam: 0.3, ..cold },
            // W cieplych rurach wodor wrze, a przebita rura gubi go przed pompa.
            Role::Suction | Role::Propellant if some && r.wet() > 0.02 => Flow { foam: (0.9 * (1.0 - r.wet()) as f32 + if r.leak { 0.25 } else { 0.0 }).min(0.9), ..cold },
            Role::Suction | Role::Propellant => Flow { v: liquid, steam: if some { 0.55 } else { 0.0 }, ..Default::default() },
            _ => Flow { v: if some { gas } else { 0.0 }, steam: if some { (0.35 + 0.55 * (r.flow / FLOW / self.p.spec.scale()).sqrt() as f32).min(0.95) } else { 0.0 }, cream: ((r.drive - 60.0) / 400.0).clamp(0.0, 0.6) as f32, ..Default::default() },
        }
    }
}

impl Scene<'_> {
    /// Material silnika z czterema liczbami w `alt`.
    fn paint_in(&mut self, b: [f32; 4], r: f32, mat: [f32; 4], alt: [f32; 4]) {
        self.block(b, r, 0.0, 0.0, [1.0; 4], mat, [alt[0], alt[1]]);
        let s = self.p.shapes.last_mut().unwrap();
        (s.alt[2], s.alt[3]) = (alt[2], alt[3]);
    }
    fn rim(&mut self, b: [f32; 4], r: f32) {
        self.block(b, r, 1.8 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]);
    }
    fn iron(&self) -> [f32; 4] {
        if self.real() { PAINTED } else { [0.0; 4] }
    }

    pub(super) fn hydrogen(&mut self, i: &Item) {
        let (b, r, w) = (i.bounds(), dome(i), 10.0);
        let inner = [b[0] + w, b[1] + w, b[2] - w, b[3] - w];
        self.cavity(b, r);
        let aft = if i.flip { -1.0 } else { 1.0 };
        if let Some((p, m)) = self.run {
            let left = (p.rocket.tank / p.spec.engine.map_or(1.0, |e| e.tank)) as f32;
            self.paint_in(inner, r - w, [LIQUID, left, m.settled, m.liquid], [aft, swell(1.0 - left), swell(left - 0.05), 0.0]);
        } else {
            let x = if i.flip { inner[2] - 0.12 * i.size[0] } else { inner[0] + 0.12 * i.size[0] };
            self.dashed([x, b[1] + 0.2 * i.size[1]], [x, b[3] - 0.2 * i.size[1]], LINE);
        }
        self.wall(b, r, w, false);
        if self.look == Look::Edit { return }
        // Jasna izolacja na zewnatrz i opaski, ktorymi zbiornik trzyma sie kratownicy.
        let (white, mat) = (if self.real() { hex(0xC9CCC8) } else { hex(0xC4D0E4) }, self.iron());
        self.block(b, r, 4.0, 0.0, white, mat, [0.0; 2]);
        for u in [0.32, 0.68] {
            let x = b[0] + u * i.size[0];
            for (y0, y1) in [(b[1] - 4.0, b[1] + w + 1.0), (b[3] - w - 1.0, b[3] + 4.0)] { self.slab([x - 7.0, y0, x + 7.0, y1], 0.0, self.steel(), mat) }
        }
    }

    pub(super) fn shield(&mut self, i: &Item) {
        let b = i.bounds();
        if self.run.is_some() { return self.paint_in(b, 4.0, [LAYERS, 0.0, 0.0, 0.0], [0.0; 4]) }
        self.wall(b, 4.0, 5.0, false);
        for k in 1..5 { let x = b[0] + i.size[0] * k as f32 / 5.0; self.thin([x, b[1]], [x, b[3]], alpha(LINE, 0.5)) }
    }

    /// Beryl, dwa bebny widoczne w przekroju i komory przed rdzeniem oraz za nim.
    pub(super) fn reflector(&mut self, i: &Item) {
        let (b, w) = (i.bounds(), 8.0);
        let edit = self.look == Look::Edit;
        let core = self.plan.first(Core).filter(|c| c.within(i)).map_or([b[0] + 25.0, b[1] + 56.0, b[2] - 25.0, b[3] - 56.0], |c| c.bounds());
        let run = self.run.map(|(p, m)| (p.rocket.clone(), m));
        let inner = [b[0] + w, b[1] + w, b[2] - w, b[3] - w];
        match &run {
            Some((r, m)) => self.paint_in(inner, 8.0, [BERYL, r.mirror as f32, m.gas, 0.0], [0.0; 4]),
            None => self.cavity(b, 16.0),
        }
        // Wodor wpada od strony zbiornika, przechodzi rdzen i zbiera sie przed gardziela dyszy.
        let (fore, aft) = if i.flip { ([core[2], b[2] - w], [b[0], core[0]]) } else { ([b[0] + w, core[0]], [core[2], b[2]]) };
        // Komora przed rdzeniem siega az do rury, ktora do niej wchodzi.
        let foot = (core[3] + 3.0).max(i.socket(1).at[1] + bore(Reflector, 1) / 2.0);
        for (x, y) in [(fore, foot), (aft, core[3] + 3.0)] { if x[1] > x[0] { self.cavity([x[0], core[1] - 3.0, x[1], y], 0.0) } }
        self.wall(b, 16.0, w, false);
        // Sciany nie ma tam, gdzie styka sie z dysza.
        let hole = if i.flip { [b[0] - 1.0, b[0] + w + 1.0] } else { [b[2] - w - 1.0, b[2] + 1.0] };
        self.cavity([hole[0], core[1], hole[1], core[3]], 0.0);
        for (n, top) in [(0, true), (DRUMS / 2, false)] {
            let (y0, y1) = if top { (b[1] + w + 2.0, core[1] - 7.0) } else { (core[3] + 7.0, b[3] - w - 2.0) };
            if y1 - y0 < 8.0 { continue }
            let y = (y0 + y1) / 2.0;
            let tall = (y1 - y0).min(44.0);
            let d = [core[0] - 4.0, y - tall / 2.0, core[2] + 4.0, y + tall / 2.0];
            // Walek wychodzi z reflektora do silnika, ktory obraca beben.
            let (near, out) = if i.flip { (d[2], b[2] + 7.0) } else { (d[0], b[0] - 7.0) };
            let face = if i.flip { 1.0 } else { -1.0 };
            self.bar([near, y], [out, y], 6.0, self.steel(), self.iron());
            let motor = [out.min(out + face * 24.0), y - 11.0, out.max(out + face * 24.0), y + 11.0];
            if edit {
                self.fill(motor, 3.0, FIELD);
                self.rim(motor, 3.0);
                self.rim(d, 3.0);
                // Plyta boru od strony rdzenia.
                let y = if top { d[3] - 0.18 * tall } else { d[1] + 0.18 * tall };
                self.bar([d[0] + 6.0, y], [d[2] - 6.0, y], 0.2 * tall, alpha(ACCENT, 0.8), [0.0; 4]);
                continue;
            }
            let (r, _) = run.as_ref().unwrap();
            let stuck = r.jam == Some(n);
            self.slab(motor, 3.0, hex(0x3F6E86), self.iron());
            let q = [(motor[0] + motor[2]) / 2.0, y];
            let (col, k) = if stuck { (hex(0xFF4A3A), 3.0) } else { (hex(0x5CFF8A), 2.0) };
            if self.real() { self.lamp([q[0] - 2.5, q[1] - 2.5, q[0] + 2.5, q[1] + 2.5], col, k) } else { self.fill([q[0] - 3.5, q[1] - 3.5, q[0] + 3.5, q[1] + 3.5], 3.5, col) }
            self.paint_in(d, 4.0, [DRUM, r.drums[n] as f32, if top { 1.0 } else { -1.0 }, stuck as u8 as f32], [0.0; 4]);
        }
    }

    /// Prety paliwowe z kanalami i blachy, ktore trzymaja je z obu stron.
    pub(super) fn rods(&mut self, i: &Item) {
        let b = i.bounds();
        if self.look == Look::Edit {
            self.fill(b, 2.0, hex(0x2A5DB4));
            let n = (i.size[1] / 21.0).round().max(1.0) as usize;
            for k in 1..n { let y = b[1] + i.size[1] * k as f32 / n as f32; self.thin([b[0], y], [b[2], y], alpha(LINE, 0.55)) }
            return self.rim(b, 2.0);
        }
        let Some((p, m)) = self.run else { return };
        let r = &p.rocket;
        let f = if i.flip { [2, 1, 0] } else { [0, 1, 2] }.map(|n| r.fuel[n] as f32);
        self.paint_in(b, 2.0, [RODS, f[0], f[1], f[2]], [if i.flip { -m.gas } else { m.gas }, (64.0 * m.ooze).floor() + (r.cracks as f32).min(0.5), 0.0, 0.49 * r.slag as f32]);
        // Zimna strona wisi na plycie, a boki trzyma cienki plaszcz.
        let x = if i.flip { b[2] } else { b[0] };
        for (q, w) in [([[x, b[1] - 3.0], [x, b[3] + 3.0]], 5.0), ([[b[0], b[1] - 2.0], [b[2], b[1] - 2.0]], 4.0), ([[b[0], b[3] + 2.0], [b[2], b[3] + 2.0]], 4.0)] {
            self.bar(q[0], q[1], w, self.steel(), if self.real() { [STEEL, 0.0, 1.0, 0.0] } else { [0.0; 4] });
        }
    }

    /// Dysza dzwonowa i strumien. Gaz zaczyna swiecic juz w komorze za rdzeniem.
    pub(super) fn nozzle(&mut self, i: &Item) {
        let b = i.bounds();
        let (c, half) = (i.center()[1], 0.5 * i.size[1]);
        let x = |u: f32| inside(i, u, 0.0)[0];
        if self.look == Look::Edit {
            let at: Vec<f32> = (0..=40).map(|n| n as f32 / 40.0).collect();
            for u in at.windows(2) {
                for s in [-1.0, 1.0] {
                    let q = |u: f32| [x(u), c + s * bell(u) * half];
                    let (a, z) = (q(u[0]), q(u[1]));
                    self.bar(a, z, if u[0] < SKIRT { 9.0 } else { 5.0 }, hex(0x2A5DB4), [0.0; 4]);
                    self.thin(a, z, LINE);
                }
            }
            for s in [-1.0, 1.0] {
                let (q, r) = ([x(SKIRT), c + s * (bell(SKIRT) * half + 11.0)], bore(Nozzle, 0) / 2.0 + 3.0);
                self.fill([q[0] - r, q[1] - r, q[0] + r, q[1] + r], r, FIELD);
                self.rim([q[0] - r, q[1] - r, q[0] + r, q[1] + r], r);
            }
            return;
        }
        let Some((p, m)) = self.run else { return };
        let r = &p.rocket;
        let much = (r.flow / FLOW / p.spec.scale()) as f32;
        let hot = (r.chamber / HOT) as f32 * much.min(1.0).sqrt();
        self.paint_in(b, 0.0, [BELL, i.flip as u8 as f32, hot.clamp(0.0, 1.1), if much > 1.0e-3 { m.liquid + 1.0 } else { 0.0 }], [0.0; 4]);
        if much < 1.0e-3 { return }
        // Smuga siega tym dalej, im wiecej gazu.
        let far = i.size[0] * (0.5 + 2.1 * much.min(1.0).sqrt());
        let from = 25.0;
        let q = if i.flip { [b[0] - far, b[2] + from] } else { [b[0] - from, b[2] + far] };
        let (s, e) = (self.at([x(0.0), 0.0])[0], self.at([x(1.0), 0.0])[0]);
        self.block([q[0], c - 3.3 * half, q[1], c + 3.3 * half], 0.0, 0.0, 0.0, [half * self.zoom, 0.0, 0.0, 1.0], [JET, much, r.chamber as f32, m.jet], [s, e]);
    }

    /// Po lewej wirnik, ktory tloczy ciecz, po prawej turbina na gaz, a miedzy nimi wspolny wal.
    pub(super) fn turbopump(&mut self, i: &Item) {
        let (b, r) = (i.bounds(), 0.36 * i.size[1]);
        let at = |u: f32| inside(i, u, 0.5);
        let (pump, turbine) = (at(0.23), at(0.70));
        let edit = self.look == Look::Edit;
        self.fill([b[0] + 6.0, pump[1] - 9.0, b[2] - 6.0, pump[1] + 9.0], 4.0, if edit { hex(0x2A5DB4) } else { self.steel() });
        self.bar(pump, turbine, 9.0, if edit { LINE } else { hex(0xC9D2DA) }, if self.real() { [STEEL, 0.0, 1.0, 0.0] } else { [0.0; 4] });
        let state = self.run.map(|(p, m)| (p.rocket.clone(), m));
        for (c, gas) in [(pump, false), (turbine, true)] {
            let q = self.at(c);
            let disc = |s: &mut Self, r: f32, col: Col, mat: [f32; 4], stroke: f32| s.p.push(Shape { ab: [q[0], q[1], q[0], q[1]], geo: [7.0, r * s.zoom, stroke * s.zoom, 0.0], col, alt: [0.0; 4], mat });
            match &state {
                None => { disc(self, r + 4.0, FIELD, [0.0; 4], 0.0); disc(self, r + 4.0, LINE, [0.0; 4], 1.8 * self.ui / self.zoom); disc(self, 0.55 * r, LINE, [0.0; 4], 1.2 * self.ui / self.zoom) }
                Some((r0, m)) => {
                    let steel = self.steel();
                    disc(self, r + 6.0, if gas { hex(0x8A7C6C) } else { steel }, if self.real() { [STEEL, 0.0, 1.0, 0.0] } else { [0.0; 4] }, 0.0);
                    disc(self, r, [1.0; 4], [ROTOR, m.rotor, gas as u8 as f32, (r0.flow / FLOW) as f32], 0.0);
                }
            }
        }
        // Krocce od ramki do obudow wirnikow.
        for (n, c) in [(0, pump), (1, pump), (2, turbine), (3, turbine)] {
            let s = i.socket(n);
            let end = if s.dir[0] != 0.0 { [c[0] + s.dir[0] * (r + 1.0), s.at[1]] } else { [s.at[0], c[1] + s.dir[1] * (r * r - (s.at[0] - c[0]).powi(2)).max(0.0).sqrt()] };
            let wide = bore(Turbopump, n);
            let way = if matches!(n, 0 | 2) { [s.at, end] } else { [end, s.at] };
            let first = self.p.shapes.len();
            self.tube(&way, wide, [0.0; 4], 1.0);
            let own = self.plan.pipes.iter().find(|q| q.from == (i.id, n) || q.to == (i.id, n)).and_then(|q| self.lane((q.id, 2), |l| if matches!(n, 0 | 2) { l.head + l.len } else { 0.0 }));
            if let Some(mat) = own { self.contents(&way, wide, mat, 1.0) }
            if self.real() { self.aside(first) }
        }
        if let Some((r0, _)) = &state {
            let (col, k) = if r0.dead { (hex(0xFF4A3A), 3.0) } else if r0.pump > 0.05 { (hex(0x5CFF8A), 3.0) } else { (hex(0xFFB02E), 1.6) };
            let q = at(0.465);
            let b = [q[0] - 3.0, q[1] - 17.0, q[0] + 3.0, q[1] - 11.0];
            if self.real() { self.lamp(b, col, k) } else { self.fill(b, 3.0, col) }
        }
    }
}
