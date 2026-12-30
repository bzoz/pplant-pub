//! Wymiana paliwa na rysunku: hala z suwnica, basen, dostawa i plac, a nad reaktorem gracza szyb, kanal i zdjete czesci.
//! Miejsca pochodza z `refuel`, ruch z `hall`. Wszystkie wymiary sa tu w jednostkach rysunku.
//! Kazda rzecz, ktora moze kiedys dostac obrazek, ma osobna funkcje: `cassette`, `cask`, `dome`, `piece`, `bared`, `bared_wall`.

use super::*;
use crate::hall::{Cask, Load, Part, Rod, Site, Spot, CASK, CELLS, LONG, LOTS, SAFE};
use crate::refuel::{berths, Berths, SLAB, WALL as THICK, WHEELS};

const INKY: Col = hex(0x0B1222);
const YELLOW: Col = hex(0xE8AE2C);
/// Plyty boru w stojaku.
const BORON: Col = hex(0x4FAF8A);
const BLUEPRINT: Col = hex(0x2A5DB4);
/// Beton w glebi, za przekrojem.
const DEEP: Col = hex(0x6E6E68);

/// Zielone jest swieze, brazowe zuzyte: tak samo jak na mapie rdzenia.
pub fn tint(burn: f64, span: f64) -> Col {
    let t = (burn / span).clamp(0.0, 1.0) as f32;
    if t < 0.5 { blend(hex(0x7BE08A), hex(0xC98A2E), t * 2.0) } else { blend(hex(0xC98A2E), hex(0x6B3A2A), t * 2.0 - 1.0) }
}

/// Miary jednej kasety na rysunku.
#[derive(Clone, Copy)]
struct Bundle {
    half: f32,
    long: f32,
    /// Ile kolumn rdzenia to jedna kaseta w hali.
    subs: usize,
    span: f64,
}

impl<'a> Scene<'a> {
    /// Hala, gdy reaktor jest otwarty do wymiany paliwa.
    pub(super) fn opened(&self) -> Option<&'a Hall> {
        self.hall.filter(|_| self.run.is_some_and(|r| r.0.outage))
    }
    /// Material tylko w widoku realistycznym.
    fn skin(&self, mat: [f32; 4]) -> [f32; 4] {
        if self.real() { mat } else { [0.0; 4] }
    }
    /// Element z obrysem w edycji, a w pracy z materialem.
    fn coat(&mut self, b: [f32; 4], r: f32, col: Col, mat: [f32; 4]) {
        if self.look == Look::Edit {
            self.fill(b, r, BLUEPRINT);
            return self.block(b, r, 1.6 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]);
        }
        let mat = self.skin(mat);
        self.slab(b, r, col, mat);
    }
    fn stone(&self) -> Col {
        if self.real() { hex(0x9A9A94) } else { hex(0x7587A8) }
    }
    /// Betonowe wnetrze w glebi.
    fn niche(&mut self, b: [f32; 4]) {
        if self.real() { self.slab(b, 0.0, [1.0; 4], [HOLLOW, 1.0, 0.0, 0.0]) } else { self.fill(b, 0.0, hex(0x0C1834)) }
    }
    /// Woda od `y` w dol.
    fn water(&mut self, b: [f32; 4], y: f32) {
        if y >= b[3] || self.look == Look::Edit { return }
        self.block(b, 0.0, 0.0, y.max(b[1]), [1.0; 4], [WATER, 0.02, 0.0, 0.0], [0.0; 2]);
        if !self.real() { self.fill([b[0], y, b[2], y + 2.5], 0.0, alpha(hex(0xA9D3FF), 0.7)) }
    }
    /// Cwiartka pierscienia o srodku `c`: zaczyna sie w kierunku `d` i skreca w prawo.
    fn arc(&mut self, c: V2, d: V2, r: f32, w: f32, col: Col, mat: [f32; 4]) {
        let (q, z) = (self.at(c), self.zoom);
        self.p.push(Shape { ab: [q[0], q[1], d[0], d[1]], geo: [8.0, w * z, 0.0, r * z], col, alt: [0.0; 4], mat });
    }
    fn dot(&mut self, c: V2, r: f32, col: Col) {
        let q = self.at(c);
        self.p.disc(q[0], q[1], r * self.zoom, col);
    }
    /// Blekit wokol paliwa `core` w wodzie, ktora wypelnia `b`.
    fn cherenkov(&mut self, b: [f32; 4], core: [f32; 4], much: f32) {
        let (p, q, e, f) = (self.at([b[0], b[1]]), self.at([b[2], b[3]]), self.at([core[0], core[1]]), self.at([core[2], core[3]]));
        self.p.push(Shape { ab: [p[0], p[1], q[0], q[1]], geo: [0.0; 4], col: [1.0; 4], alt: [e[0], e[1], f[0], f[1]], mat: [BLUE, much, self.zoom, 0.0] });
    }

    // ---------------------------------------------------------------- hala i suwnica

    /// Od ktorej do ktorej sciany siega hala. Plac zostaje na dworze.
    fn house(&self) -> Option<[f32; 4]> {
        let c = self.plan.first(Crane)?.bounds();
        self.plan.first(Store)?;
        let inside = |i: &&Item| matches!(i.kind, Store | Supply | Containment | Vessel | Pool) && i.bounds()[2] > c[0] && i.bounds()[0] < c[2];
        let (a, b) = self.plan.items.iter().filter(inside).map(|i| i.bounds()).fold((f32::MAX, f32::MIN), |e, b| (e.0.min(b[0]), e.1.max(b[2])));
        let b = self.berth().map_or(b, |h| h[2]);
        Some([a - 26.0, c[1] - 46.0, b + 26.0, self.plan.floor()])
    }
    /// Obrys przedzialu reaktora okretu, ktory stoi w suchym doku.
    fn berth(&self) -> Option<[f32; 4]> {
        let (h, v) = (self.hall.filter(|_| self.plan.dock)?, self.plan.first(Vessel)?.bounds());
        Some([h.site.cavity[0] * h.site.u - 46.0, h.site.rim * h.site.u - 6.0, v[2] + 460.0, v[3] + 44.0])
    }
    /// Kadlub okretu w przekroju, na stepkach. Poszycie nad reaktorem jest wyciete, a otwor zamyka wlaz.
    pub(super) fn dockside(&mut self) {
        let (Some(b), Some(h)) = (self.berth(), self.hall) else { return };
        let (q, ground, real) = (&h.site, self.plan.floor(), self.real());
        let (skin, rib) = (if real { hex(0x5E6E79) } else { hex(0x4E6289) }, if real { hex(0x46545F) } else { hex(0x2B3B60) });
        // Drewniane stepki na betonie.
        let n = ((b[2] - b[0]) / 95.0) as usize;
        for k in 0..=n {
            let x = b[0] + 26.0 + (b[2] - b[0] - 52.0) * k as f32 / n as f32;
            let mat = self.skin(PILLAR);
            self.slab([x - 17.0, b[3], x + 17.0, ground - 26.0], 1.0, if real { hex(0x8A6A45) } else { hex(0x7A6A5C) }, mat);
            self.slab([x - 23.0, ground - 26.0, x + 23.0, ground], 0.0, self.stone(), mat);
        }
        self.niche(b);
        let dull = self.skin(BEHIND);
        for k in 1..=2 * n {
            let x = b[0] + (b[2] - b[0]) * k as f32 / (2 * n + 1) as f32;
            self.slab([x - 2.5, b[1] + 8.0, x + 2.5, b[3] - 8.0], 0.0, rib, dull);
        }
        self.slab([b[0], b[1] + 0.62 * (b[3] - b[1]), b[2], b[1] + 0.62 * (b[3] - b[1]) + 5.0], 0.0, rib, dull);
        let gap = [q.well - q.half - 0.4, q.well + q.half + 0.4].map(|x| x * q.u);
        let near = if q.side > 0.0 { 1 } else { 0 };
        // Od strony basenu poszycie zaczyna sie pod kanalem.
        let side = [b[1], q.sill * q.u + 9.0];
        for w in [[b[0], b[3] - 18.0, b[2], b[3]], [b[0], side[1 - near], b[0] + 18.0, b[3]], [b[2] - 18.0, side[near], b[2], b[3]], [b[0], b[1], gap[0], b[1] + 14.0], [gap[1], b[1], b[2], b[1] + 14.0]] { self.plate(w, 1.0, skin) }
        // Pas farby przy linii wodnej.
        self.plate([b[0], b[3] - 6.0, b[2], b[3]], 0.0, hex(0x8C3A30));
    }
    /// Tylna sciana hali z lampami i slupy, na ktorych lezy tor.
    pub(super) fn fuel_house(&mut self) {
        let Some(c) = self.plan.first(Crane).map(|i| i.bounds()) else { return };
        let (ground, real) = (self.plan.floor(), self.real());
        if self.look == Look::Edit {
            for x in [c[0] + 12.0, c[2] - 12.0] { self.dashed([x, c[3]], [x, ground], alpha(LINE, 0.45)) }
            return;
        }
        let h = self.house();
        if let Some(h) = h {
            self.torn_house(h, |s, b| if real { s.slab(b, 0.0, [1.0; 4], [HALL, 1.0 - s.lit(), 0.0, 0.0]) } else { s.fill(b, 0.0, hex(0x101E40)) });
        }
        let (post, dull) = (if real { hex(0x5A646E) } else { hex(0x34456B) }, self.skin(BEHIND));
        let n = ((c[2] - c[0]) / 210.0).ceil().max(1.0);
        for k in 0..=n as usize {
            let x = c[0] + 12.0 + (c[2] - c[0] - 24.0) * k as f32 / n;
            if self.gone(x) { continue }
            self.slab([x - 6.0, c[3], x + 6.0, ground], 0.0, post, dull);
            if h.is_none_or(|h| x < h[0] || x > h[2]) { self.slab([x - 13.0, ground - 7.0, x + 13.0, ground], 0.0, post, dull) }
        }
        let Some(h) = h else { return };
        let n = ((h[2] - h[0]) / 130.0).max(2.0) as usize;
        for k in 0..n {
            let x = h[0] + (k as f32 + 0.5) * (h[2] - h[0]) / n as f32;
            if self.gone(x) { continue }
            if real { self.lamp([x - 15.0, h[1] + 9.0, x + 15.0, h[1] + 13.0], hex(0xFFE6B4), 4.5) } else { self.fill([x - 13.0, h[1] + 8.0, x + 13.0, h[1] + 12.0], 2.0, hex(0xFFE9B8)) }
        }
        // Dach i nadproza, pod ktorymi tor wychodzi na dwor.
        let (roof, iron) = (if real { hex(0x5C6670) } else { hex(0x4A5C86) }, self.skin([STEEL, 0.0, 0.0, 0.0]));
        for [a, b] in self.spans(h[0] - 9.0, h[2] + 9.0) { self.slab([a, h[1] - 10.0, b, h[1]], 0.0, roof, iron) }
        self.snapped(h[1] - 5.0, 9.0, roof, iron);
        self.canopy(c, h);
        for x in [h[0], h[2]].into_iter().filter(|x| !self.gone(*x)).collect::<Vec<_>>() { self.slab([x - 5.0, h[1], x + 5.0, c[1] - 6.0], 0.0, roof, iron) }
    }

    /// Tor suwnicy: dwa pasy i kratownica.
    pub(super) fn crane(&mut self, i: &Item) {
        let b = i.bounds();
        let edit = self.look == Look::Edit;
        let (col, mat) = (if edit { LINE } else { blend(YELLOW, INKY, 0.2) }, self.skin([STEEL, 1.0, 1.0, 0.0]));
        let (y0, y1) = (b[1] + (0.16 * i.size[1]).max(4.0), b[3] - (0.2 * i.size[1]).max(5.0));
        let n = (i.size[0] / (0.9 * i.size[1]).max(20.0)).round().max(1.0);
        let bay = i.size[0] / n;
        let thin = if edit { 1.4 * self.ui / self.zoom } else { 2.6 };
        for k in 0..n as usize {
            let x = b[0] + k as f32 * bay;
            if self.gone(x + bay / 2.0) { continue }
            self.bar([x, y1], [x + bay / 2.0, y0], thin, col, mat);
            self.bar([x + bay / 2.0, y0], [x + bay, y1], thin, col, mat);
        }
        for [x0, x1] in self.spans(b[0], b[2]) {
            self.coat([x0, b[1], x1, y0], 1.0, YELLOW, mat);
            self.coat([x0, y1, x1, b[3]], 1.0, YELLOW, mat);
        }
        self.snapped(b[3] - 4.0, 7.0, YELLOW, mat);
        // Zderzaki na koncach.
        for x in [b[0], b[2] - 8.0] { if !self.gone(x) { self.coat([x, y1 - 12.0, x + 8.0, y1], 1.0, hex(0x59636E), BEHIND) } }
    }

    /// Wozek, liny, hak i to, co na nim wisi. Na samym wierzchu, bo suwnica jezdzi przed elektrownia.
    pub(super) fn hoist(&mut self) {
        let (Some(i), Some(h)) = (self.plan.first(Crane), self.hall.filter(|_| self.wreck().is_none())) else { return };
        let (b, q) = (i.bounds(), &h.site);
        let u = q.u;
        let k = (u / 18.0).clamp(0.7, 1.5);
        let ([hx, hy], held) = self.busy_hook(h).unwrap_or(([h.at[0] * u, h.at[1] * u], h.load));
        let (iron, paint, glass) = (self.skin(BEHIND), self.skin([STEEL, 1.0, 1.0, 0.0]), self.skin([LAMP, 0.35 * self.lit(), 0.0, 0.0]));
        let (dark, rope) = (hex(0x4A545E), hex(0xC9D3DE));
        let sway = h.sway[0] * (h.at[1] - b[3] / u).clamp(0.0, 14.0) * 0.35 * u;
        let at = [hx + sway, hy];
        // Wozek na gornym pasie, beben i kabina pod spodem.
        let y = b[1];
        for d in [-19.0, 19.0] { self.dot([hx + d * k, y - 1.0], 4.5 * k, dark) }
        self.slab([hx - 27.0 * k, y - 17.0 * k, hx + 27.0 * k, y - 4.0 * k], 2.0, YELLOW, paint);
        self.slab([hx - 20.0 * k, y - 25.0 * k, hx - 2.0 * k, y - 17.0 * k], 2.0, dark, iron);
        let (drum, mid) = (8.0 * k, [hx, (b[1] + b[3]) / 2.0]);
        self.dot(mid, drum, dark);
        for n in 0..3 {
            let (s, c) = (hy / drum * 0.9 + n as f32 * 2.1).sin_cos();
            self.bar(mid, [mid[0] + 0.85 * drum * c, mid[1] + 0.85 * drum * s], 1.6 * k, rope, [0.0; 4]);
        }
        let (y, cab) = (b[3], -q.side * 34.0 * k);
        self.slab([hx + cab - 11.0 * k, y, hx + cab + 11.0 * k, y + 22.0 * k], 2.0, YELLOW, paint);
        self.slab([hx + cab - 8.0 * k, y + 4.0 * k, hx + cab + 8.0 * k, y + 13.0 * k], 1.0, hex(0xBFE6FF), glass);
        let one = self.measure(h);
        if q.tube {
            // Maszyna przeladunkowa: gruba oslona, w ktorej kaseta jedzie nad hala.
            let (w, foot) = (one.half + 0.32 * u, (q.rail[2] + LONG + 0.12) * u);
            self.slab([hx - w, y, hx + w, foot], 4.0, hex(0xC9CFD6), paint);
            self.slab([hx - w - 4.0, foot - 0.35 * u, hx + w + 4.0, foot], 2.0, YELLOW, paint);
            self.slab([hx - w - 2.0, y + 0.3 * u, hx + w + 2.0, y + 0.5 * u], 0.0, hex(0xB5483B), paint);
            self.fill([hx - one.half - 2.0, y + 0.8 * u, hx + one.half + 2.0, foot - 0.5 * u], 1.0, hex(0x141C26));
            self.bar([hx, y], [hx, hy], 2.0 * k, rope, [0.0; 4]);
            if let Some(Load::Fuel(r)) = &held { self.cassette([hx, hy], one, r) }
            self.fill([hx - 0.12 * u, hy - 0.12 * u, hx + 0.12 * u, hy], 1.0, YELLOW);
            return;
        }
        for d in [-4.0 * k, 4.0 * k] { self.bar([hx + d, mid[1]], [at[0] + 0.7 * d, hy - 0.62 * u], 1.3 * k, rope, [0.0; 4]) }
        match &held {
            Some(Load::Part(n)) => {
                let wide = h.half(*n) * u;
                for d in [-0.7, 0.7] { self.bar([at[0], hy - 0.62 * u], [at[0] + d * wide, hy + 0.25 * u], 1.6 * k, rope, [0.0; 4]) }
                self.piece(h, *n, at);
            }
            Some(Load::Cask(c)) => {
                let wide = 0.8 * q.cask * u;
                for d in [-wide, wide] { self.bar([at[0], hy - 0.62 * u], [at[0] + d, hy + 0.3 * u], 2.0 * k, rope, [0.0; 4]) }
                self.cask(h, at, c, true);
            }
            Some(Load::Fuel(r)) => {
                if !r.fresh() { self.bathed(h, [at[0] - one.half, hy, at[0] + one.half, hy + one.long], 0.8 * fierce(r, one.span)) }
                self.cassette(at, one, r);
            }
            None => {}
        }
        let w = (0.3 * u).clamp(3.0, 9.0);
        self.slab([at[0] - w, hy - 0.85 * u, at[0] + w, hy - 0.4 * u], 1.5, YELLOW, paint);
        let grip = if held.is_some() { 0.5 } else { 1.0 };
        for d in [-w, w] { self.bar([at[0] + 0.6 * d, hy - 0.45 * u], [at[0] + grip * d, hy + 0.05 * u], 1.6 * k, hex(0xB9C2CC), [0.0; 4]) }
    }
    /// Gdzie jest hak, gdy maszyna sama wymienia kasete na zlecenie z mapy rdzenia.
    fn busy_hook(&self, h: &Hall) -> Option<(V2, Option<Load>)> {
        serving(self.run?.0, h)
    }

    // ---------------------------------------------------------------- kasety, pojemniki i czesci

    fn measure(&self, h: &Hall) -> Bundle {
        let q = &h.site;
        let nx = self.check.spec.map_or(h.core.len(), |k| k.grid[0]);
        Bundle { half: q.rod * q.u, long: LONG * q.u, subs: (nx as f32 / h.core.len() as f32).round().max(1.0) as usize, span: h.span() }
    }
    /// Kaseta widziana z boku: prety, kratki dystansowe, glowica z uchwytem i stopka. `at` to srodek gornej krawedzi.
    fn cassette(&mut self, at: V2, k: Bundle, r: &Rod) {
        let ([x, y], w, c) = (at, k.half, tint(r.burn, k.span));
        let steel = if self.real() { hex(0xAEB8C2) } else { hex(0x9FB0CC) };
        let cap = 0.05 * k.long;
        self.fill([x - w, y + cap, x + w, y + k.long], 0.0, blend(c, DARK, 0.55));
        let n = 2 * k.subs + 1;
        let step = 2.0 * w / n as f32;
        for j in 0..n {
            let q = x - w + (j as f32 + 0.5) * step;
            self.fill([q - 0.3 * step, y + 1.4 * cap, q + 0.3 * step, y + k.long - cap], 0.0, c);
        }
        let fine = (0.018 * k.long).max(1.0);
        for j in 1..5 { let q = y + k.long * j as f32 / 5.0; self.fill([x - w - 0.3, q, x + w + 0.3, q + fine], 0.0, steel) }
        self.fill([x - w, y + 0.6 * cap, x + w, y + 1.5 * cap], 0.0, steel);
        self.fill([x - 0.45 * w, y, x + 0.45 * w, y + 0.8 * cap], 0.0, steel);
        self.fill([x - 0.7 * w, y + k.long - cap, x + 0.7 * w, y + k.long], 0.0, steel);
        if r.broken { for j in 0..3 { let q = y + k.long * (0.25 + 0.22 * j as f32); self.bar([x - w, q], [x + w, q + 0.1 * k.long], 1.6, hex(0xF0524A), [0.0; 4]) } }
    }
    /// Znak promieniowania.
    fn trefoil(&mut self, c: V2, r: f32) {
        self.dot(c, r, hex(0xFFD23F));
        for n in 0..3 {
            let a = std::f32::consts::FRAC_PI_2 + n as f32 * std::f32::consts::TAU / 3.0;
            let f = |d: f32| [c[0] + 0.85 * r * (a + d).cos(), c[1] - 0.85 * r * (a + d).sin()];
            let (o, p, q) = (self.at(c), self.at(f(0.5)), self.at(f(-0.5)));
            self.p.tri(o, p, q, 0.0, INKY);
        }
        self.dot(c, 0.26 * r, hex(0xFFD23F));
        self.dot(c, 0.16 * r, INKY);
    }
    /// Pojemnik: otwarty stoi w basenie i widac w nim kasety, zamkniety ma pokrywe i zebra. `at` to srodek gornej krawedzi.
    fn cask(&mut self, h: &Hall, at: V2, c: &Cask, shut: bool) {
        let (u, half, tall) = (h.site.u, h.site.cask * h.site.u, CASK * h.site.u);
        let [x, y] = at;
        let paint = self.skin(PAINTED);
        self.slab([x - half, y, x + half, y + tall], 0.12 * u, if self.real() { hex(0xC4CAD0) } else { hex(0xB9C3D3) }, paint);
        if shut {
            let n = 9;
            for j in 0..n { let q = x + half * 0.84 * (2.0 * j as f32 / (n - 1) as f32 - 1.0); self.fill([q - 0.025 * half, y + 0.7 * u, q + 0.025 * half, y + tall - 0.5 * u], 0.0, hex(0x8D9BB3)) }
            self.slab([x - half - 0.06 * u, y - 0.1 * u, x + half + 0.06 * u, y + 0.36 * u], 0.05 * u, hex(0x8C98A5), paint);
            return self.trefoil([x, y + 2.7 * u], (0.38 * half).min(0.7 * u));
        }
        let (cell, one) = (h.site.cell * u, Bundle { half: 0.36 * h.site.cell * u, ..self.measure(h) });
        let room = [x - 0.86 * half, y, x + 0.86 * half, y + tall - 0.35 * u];
        self.niche(room);
        if y > h.site.water * u { self.water(room, y) }
        for j in 0..=CELLS { let q = x + (j as f32 - CELLS as f32 / 2.0) * cell; self.fill([q - 0.035 * u, y + 0.6 * u, q + 0.035 * u, room[3]], 0.0, BORON) }
        for (j, r) in c.rods.iter().enumerate() {
            if let Some(r) = r { self.cassette([x + (j as f32 - 1.5) * cell, y + tall - (0.5 + LONG) * u], one, r) }
        }
    }

    /// Czesc reaktora z gorna krawedzia w `at`.
    fn piece(&mut self, h: &Hall, n: usize, at: V2) {
        let (u, w, t) = (h.site.u, h.half(n) * h.site.u, h.tall(n) * h.site.u);
        let [x, y] = at;
        let (steel, gray) = (self.steel(), if self.real() { hex(0x6D7984) } else { hex(0x66789B) });
        let (metal, rock, stone) = (self.skin(BEHIND), self.skin(PILLAR), self.stone());
        match h.parts[n] {
            Part::Shield | Part::Hatch => {
                let one = 2.0 * w / 3.0;
                for j in 0..3 {
                    let q = x - w + j as f32 * one;
                    self.slab([q + 0.7, y, q + one - 0.7, y + t], 1.5, stone, rock);
                    for d in [0.25, 0.75] { self.fill([q + d * one - 3.0, y - 3.0, q + d * one + 3.0, y + 1.0], 1.0, hex(0x59636E)) }
                }
            }
            Part::Head => self.dome(h, [x - h.site.well * u, y - (h.site.flange - h.site.cap) * u]),
            Part::Dryer => self.dryer([x, y], w, t, u, gray, false),
            Part::Separator => self.cyclones([x, y], w, t, u, gray, 0.5, false),
            Part::Guides => {
                let n = (2.0 * w / 11.0).round().max(3.0);
                let pitch = 2.0 * w / n;
                for j in 0..n as usize {
                    let q = x - w + (j as f32 + 0.5) * pitch;
                    self.slab([q - 0.24 * pitch, y + 0.1 * t, q + 0.24 * pitch, y + 0.9 * t], 0.0, gray, metal);
                    self.fill([q - 0.07 * pitch, y + 0.16 * t, q + 0.07 * pitch, y + 0.84 * t], 0.0, blend(gray, DARK, 0.5));
                }
                for (a, b) in [(0.0, 0.11), (0.48, 0.55), (0.9, 1.0)] { self.slab([x - w, y + a * t, x + w, y + b * t], 0.0, steel, metal) }
            }
        }
    }
    /// Gora zbiornika gracza, przesunieta o `d`: kopula, kolnierz ze srubami, a w PWR takze napedy pretow.
    fn dome(&mut self, h: &Hall, d: V2) {
        let Some(home) = self.plan.items.iter().find(|i| i.kind == Vessel && self.plan.hot(i)) else { return };
        let (b, r, w) = (home.bounds(), curve(self.plan, home), 11.0);
        let (steel, mat, void) = (self.steel(), self.skin(BEHIND), self.skin([HOLLOW, 0.0, 0.0, 0.0]));
        let (x0, x1, top, low) = (b[0] + d[0], b[2] + d[0], b[1] + d[1], h.site.flange * h.site.u + d[1]);
        let lid = self.plan.first(Lid).map(|i| i.bounds());
        if lid.is_none() && !self.check.spec.is_some_and(|k| k.below) {
            // Obudowy napedow wystaja z glowicy.
            for j in 0..5 {
                let off = (j as f32 - 2.0) * (x1 - x0) * 0.13;
                let (q, rise) = ((x0 + x1) / 2.0 + off, top + r - (r * r - off * off).max(0.0).sqrt());
                self.slab([q - 2.5, top - 22.0, q + 2.5, rise + w], 1.0, hex(0x59636E), mat);
                self.fill([q - 4.0, top - 24.0, q + 4.0, top - 17.0], 1.0, blend(steel, DARK, 0.2));
            }
        }
        let tall = (low - top).min(r);
        let deep = tall - w;
        // Wnetrze i sciana: dwie cwiartki, a miedzy nimi prosty kawalek.
        for (c, d) in [([x0 + r, low], [0.0, -1.0]), ([x1 - r, low], [1.0, 0.0])] {
            self.arc(c, d, deep / 2.0, deep, self.hollow(), void);
            self.arc(c, d, tall - w / 2.0, w, steel, mat);
        }
        if x1 - x0 > 2.0 * r {
            self.slab([x0 + r - 0.5, low - deep, x1 - r + 0.5, low], 0.0, self.hollow(), void);
            self.slab([x0 + r - 0.5, low - tall, x1 - r + 0.5, low - deep], 0.0, steel, mat);
        }
        if let Some(q) = lid { self.slab([q[0] + d[0], q[1] + d[1], q[2] + d[0], q[3] + d[1]], 2.0, blend(steel, hex(0xC9A36B), 0.35), mat) }
        self.slab([x0 - 5.0, low - 6.0, x1 + 5.0, low], 0.0, steel, mat);
        for j in 0..9 { let q = x0 - 1.0 + (x1 - x0 + 2.0) * j as f32 / 8.0; self.fill([q - 1.6, low - 11.0, q + 1.6, low - 6.0], 0.5, hex(0xC9D3DE)) }
    }

    // ---------------------------------------------------------------- szyb nad reaktorem

    /// Szyb z woda nad reaktorem i kanal do basenu. Leza w glebi, za rurami i zbiornikami.
    pub(super) fn shafts(&mut self) {
        let edit = self.look == Look::Edit;
        let own;
        let q: &Site = match self.hall {
            Some(h) => &h.site,
            None if edit && self.plan.first(Store).is_some() => match self.check.spec.map(|k| crate::refuel::site(self.plan, &k)) { Some(Ok(q)) => { own = q; &own } _ => return },
            None => return,
        };
        if q.tube { return }
        let m = |v: f32| v * q.u;
        let (c, g) = (q.cavity.map(m), q.gate.map(m));
        let (rim, water, sill, flange) = (m(q.rim), m(q.water), m(q.sill), m(q.flange));
        // Reaktor szkolny stoi w otwartym basenie, wiec ma sam kanal.
        let open = q.cap < 0.01;
        let lane = if q.side > 0.0 { [if open { m(q.well + q.half) } else { c[1] }, g[1]] } else { [g[0], if open { m(q.well - q.half) } else { c[0] }] };
        if edit {
            let l = alpha(LINE, 0.45);
            if !open { for (a, b) in [([c[0], rim], [c[0], flange]), ([c[1], rim], [c[1], flange]), ([c[0], flange], [c[1], flange])] { self.dashed(a, b, l) } }
            for y in [water, sill] { self.dashed([lane[0], y], [lane[1], y], l) }
            return;
        }
        let (gray, rock, dull) = (if self.real() { DEEP } else { hex(0x3B4B72) }, self.skin(PILLAR), self.skin(BEHIND));
        let wet = self.opened();
        let flood = wet.map_or(0.0, |h| h.flood);
        let y = flange + (water - flange) * flood;
        if !open {
            self.slab([c[0] - 9.0, rim, c[1] + 9.0, flange + 9.0], 0.0, gray, rock);
            self.niche([c[0], rim - 1.0, c[1], flange]);
        }
        self.slab([lane[0], rim, lane[1], sill + 9.0], 0.0, gray, rock);
        self.niche([lane[0] - 0.5, rim - 1.0, lane[1] + 0.5, sill]);
        if open { self.water([lane[0] - 0.5, rim - 1.0, lane[1] + 0.5, sill], water) } else if wet.is_some() {
            if flood > 0.0 { self.water([c[0], rim, c[1], flange], y) }
            self.water([lane[0] - 0.5, rim, lane[1] + 0.5, sill], y);
        } else if let Some(b) = self.plan.first(Containment).map(|i| i.bounds()) {
            // W czasie pracy obudowa jest szczelna: kanal zamyka gruby wlaz.
            for x in [b[0], b[2] - 16.0] {
                if x + 16.0 < lane[0] || x > lane[1] { continue }
                self.slab([x, rim - 6.0, x + 16.0, sill + 9.0], 0.0, self.stone(), self.skin([STONE, 0.0, 0.0, 0.0]));
                let e = if q.side > 0.0 { x + 14.0 } else { x - 5.0 };
                self.slab([e, water, e + 7.0, sill - 6.0], 2.0, YELLOW, self.skin(PAINTED));
            }
        }
        // Szyb i kanal leza w obudowie, wiec wypelnia je ta sama para.
        if let Some(i) = self.plan.first(Containment).filter(|_| wet.is_none()).cloned() {
            let b = i.bounds();
            let inner = [b[0] + 16.0, b[1] + 16.0, b[2] - 16.0];
            let mut list = vec![[lane[0] - 0.5, rim - 1.0, lane[1] + 0.5, sill]];
            if !open { list.push([c[0], rim - 1.0, c[1], flange]) }
            for r in list {
                let r = [r[0].max(inner[0]), r[1].max(inner[1]), r[2].min(inner[2]), r[3]];
                if r[2] > r[0] && r[3] > r[1] { self.haze(&i, r, 0.0) }
            }
        }
        // Posadzka za szybem: na niej staja suche czesci.
        let (a, b) = if open { (lane[0], lane[1]) } else { (c[0].min(lane[0]), c[1].max(lane[1]) + 9.0) };
        self.slab([a, rim - 3.0, b, rim + 1.5], 0.0, if self.real() { hex(0x8A9299) } else { hex(0x5A6C96) }, dull);
        let Some(h) = wet else { return };
        self.roof(h);
        for n in (0..h.gone).filter(|&n| h.resting(n)) { let t = h.tray(n); self.piece(h, n, [m(t[0]), m(t[1] - h.tall(n))]) }
        // Woda przyslania mokre czesci.
        if !open && flood > 0.5 { self.fill([c[0], y.max(water), c[1], flange], 0.0, alpha(hex(0x1C6FB8), 0.22)) }
    }
    /// Dach obudowy rozsuwa sie nad reaktorem, zeby siegnal tam hak.
    fn roof(&mut self, h: &Hall) {
        let Some(b) = self.plan.first(Containment).map(|i| i.bounds()) else { return };
        let (q, u) = (&h.site, h.site.u);
        let wide = q.half + 0.8;
        let a = ((q.well.min(q.trays[0]) - wide) * u).max(b[0] + 26.0);
        let c = ((q.well.max(q.trays[0]) + wide) * u).min(b[2] - 26.0);
        let gap = [a, b[1] - 1.0, c, b[1] + 17.0];
        if self.real() { self.slab(gap, 0.0, [1.0; 4], [HALL, 1.0 - self.lit(), 0.0, 0.0]) } else { self.fill(gap, 0.0, hex(0x101E40)) }
        for x in [a - 4.0, c] { self.slab([x, b[1] - 3.0, x + 4.0, b[1] + 18.0], 0.0, YELLOW, self.skin(PAINTED)) }
        // Odsuniete plyty leza na dachu po obu stronach.
        let half = (c - a) / 2.0;
        for (x0, x1) in [((a - half).max(b[0] + 4.0), a - 4.0), (c + 4.0, (c + half).min(b[2] - 4.0))] {
            if x1 - x0 > 6.0 { self.slab([x0, b[1] - 11.0, x1, b[1] - 1.0], 1.0, self.stone(), self.skin(PILLAR)) }
        }
    }

    /// Hala, jesli to jest zbiornik otwarty do wymiany.
    pub(super) fn stripped(&self, i: &Item) -> Option<&'a Hall> {
        self.opened().filter(|h| !h.parts.is_empty() && self.plan.hot(i))
    }
    /// Otwarty zbiornik: od kolnierza w dol pelen wody. Kopule rysuje osobno `dome`, bo da sie ja zdjac.
    pub(super) fn bared(&mut self, i: &Item) -> bool {
        let Some(h) = self.stripped(i) else { return false };
        let (b, r, w, u) = (i.bounds(), curve(self.plan, i), 11.0, h.site.u);
        let flange = h.site.flange * u;
        let void = self.skin([HOLLOW, 0.0, 0.0, 0.0]);
        self.block(b, r, 0.0, flange, self.hollow(), void, [0.0; 2]);
        self.block([b[0] + w, b[1] + w, b[2] - w, b[3] - w], r - w, 0.0, flange, [1.0; 4], [WATER, 0.02, 0.0, 0.0], [0.0; 2]);
        for n in (h.gone..h.parts.len()).rev().filter(|&n| h.parts[n].wet()) {
            self.piece(h, n, [h.site.well * u, (h.seat(n) - h.tall(n)) * u]);
        }
        true
    }
    /// Sciana otwartego zbiornika bez kopuly.
    pub(super) fn bared_wall(&mut self, i: &Item) -> bool {
        let Some(h) = self.stripped(i) else { return false };
        let (b, r, y) = (i.bounds(), curve(self.plan, i), h.site.flange * h.site.u);
        let mat = self.skin([STEEL, 0.0, 0.0, 0.0]);
        self.block(b, r, 11.0, y, self.steel(), mat, [0.0; 2]);
        for (x0, x1) in [(b[0] - 5.0, b[0] + 11.0), (b[2] - 11.0, b[2] + 5.0)] { self.slab([x0, y, x1, y + 7.0], 0.0, self.steel(), mat) }
        true
    }
    /// Pokrywa i plyta oslonowa, ktore jeszcze stoja na reaktorze.
    pub(super) fn capped(&mut self) {
        let Some(h) = self.hall else { return };
        let up = self.opened().is_some();
        for n in (h.gone..h.parts.len()).rev() {
            if h.parts[n] == Part::Shield || h.parts[n] == Part::Head && up { self.piece(h, n, [h.site.well * h.site.u, (h.seat(n) - h.tall(n)) * h.site.u]) }
        }
    }
    /// Czy glowicy juz nie ma, a z nia napedow pretow.
    pub(super) fn beheaded(&self) -> bool {
        self.opened().is_some_and(|h| h.parts.iter().position(|&p| p == Part::Head).is_some_and(|n| h.gone > n))
    }
    /// Pokrywe z rysunku zdejmuje razem z kopula hak.
    pub(super) fn lifted(&self) -> bool {
        self.opened().is_some_and(|h| h.parts.contains(&Part::Head))
    }
    /// Kolumna rdzenia pusta, bo jej kaseta wisi na haku albo stoi w basenie.
    pub(super) fn vacant(&self, col: usize, nx: usize) -> bool {
        self.hall.is_some_and(|h| { let n = h.core.len(); h.core.iter().enumerate().any(|(g, on)| !on && (g * nx / n..(g + 1) * nx / n).contains(&col)) })
    }
    /// Kasety otwartego reaktora: te same, tylko widac po barwie, ile juz pracowaly.
    pub(super) fn bared_core(&mut self, i: &Item, nx: usize) -> bool {
        let (Some(h), Some((p, _))) = (self.opened(), self.run) else { return false };
        let (b, n, step) = (i.bounds(), h.core.len(), i.size[0] / nx as f32);
        let one = Bundle { half: 0.3 * step, subs: 1, ..self.measure(h) };
        for g in 0..n {
            let r = Rod { burn: p.oldest(g), ..Rod::NEW };
            for k in g * nx / n..(g + 1) * nx / n {
                let x = b[0] + (k as f32 + 0.5) * step;
                if h.core[g] { self.cassette([x, b[1]], one, &r) }
                else { self.block([x - 0.3 * step, b[1], x + 0.3 * step, b[3]], 0.0, 1.2 * self.ui / self.zoom, 0.0, alpha(LINE, 0.35), [0.0; 4], [0.0; 2]) }
            }
        }
        true
    }
    /// Blekit nie wychodzi poza wode: osobno w basenie, kanale, szybie i zbiorniku.
    fn bathed(&mut self, h: &Hall, core: [f32; 4], much: f32) {
        if !self.real() { return self.glow([(core[0] + core[2]) / 2.0, (core[1] + core[3]) / 2.0], 0.8 * (core[2] - core[0]).max(core[3] - core[1]), alpha(hex(0x5CC8FF), 0.45 * much.min(1.5))) }
        let q = &h.site;
        let m = |v: f32| v * q.u;
        let (water, sill, flange) = (m(q.water), m(q.sill), m(q.flange));
        let mut list = vec![[m(q.pool[0]), water, m(q.pool[1]), m(q.floor)]];
        if h.open() && !q.tube {
            list.push([m(q.gate[0]), water, m(q.gate[1]), sill]);
            if q.cap > 0.01 { list.push([m(q.cavity[0]), water, m(q.cavity[1]), flange]) }
        }
        if let Some(b) = self.plan.items.iter().find(|i| matches!(i.kind, Vessel | Pool) && self.plan.hot(i)).map(|i| i.bounds()) { list.push([b[0] + 11.0, flange.max(water), b[2] - 11.0, m(q.core[1]) + 12.0]) }
        for b in list {
            // Dalej niz tyle blekitu i tak nie widac.
            let d = 130.0;
            let b = [b[0].max(core[0] - d), b[1].max(core[1] - d), b[2].min(core[2] + d), b[3].min(core[3] + d)];
            if b[2] > b[0] && b[3] > b[1] { self.cherenkov(b, core, much) }
        }
    }

    // ---------------------------------------------------------------- basen, dostawa i plac

    fn berths(&self, store: [f32; 4]) -> Berths {
        berths(self.plan, self.check.spec.as_ref(), store, self.plan.first(Yard).map(|i| i.bounds()))
    }
    pub(super) fn store(&mut self, i: &Item) {
        let b = i.bounds();
        let Berths { q, side, water, racks, pit, .. } = self.berths(b);
        let (u, real, edit) = (q.u, self.real(), self.look == Look::Edit);
        let inner = [b[0] + THICK, b[1], b[2] - THICK, b[3] - THICK];
        let rack = inner[3] - 0.94 * LONG * u;
        if edit {
            self.fill(b, 0.0, BLUEPRINT);
            self.fill(inner, 0.0, FIELD);
            self.dashed([inner[0], water], [inner[2], water], LINE);
        } else {
            self.niche(inner);
            self.water(inner, water);
            // Lampy pod woda.
            for x in [inner[0] + 1.0, inner[2] - 5.0] {
                let y = water + 0.32 * (rack - water);
                if real { self.lamp([x, y, x + 4.0, y + 12.0], hex(0xBFE9FF), 3.2) } else { self.fill([x, y, x + 4.0, y + 12.0], 1.0, hex(0xD8F1FF)) }
            }
        }
        let hall = self.hall;
        if let Some(h) = hall {
            // Kasety, ktore stoja obok siebie, swieca razem.
            let one = self.measure(h);
            let mut list: Vec<([f32; 4], f32, usize)> = vec![];
            for (n, (x, r)) in racks.iter().zip(&h.racks).enumerate() {
                let Some(r) = r.filter(|r| !r.fresh()) else { continue };
                let much = fierce(&r, one.span);
                match list.last_mut() {
                    Some((c, k, last)) if *last + 1 == n && (much - *k).abs() < 0.15 => { c[0] = c[0].min(x - one.half); c[2] = c[2].max(x + one.half); *last = n }
                    _ => list.push(([x - one.half, inner[3] - one.long, x + one.half, inner[3]], much, n)),
                }
            }
            for (c, k, _) in list { self.bathed(h, c, 0.55 * k) }
            self.spark(h);
        }
        // Stojaki: dwa miejsca z plytami boru, dalej geste.
        let bare = if real { hex(0x59636E) } else { hex(0x4A5878) };
        let thin = 1.2 * self.ui / self.zoom;
        let base = |s: &mut Self, c: [f32; 4], col: Col| if edit { s.block(c, 0.0, thin, 0.0, alpha(LINE, 0.7), [0.0; 4], [0.0; 2]) } else { let mat = s.skin(BEHIND); s.slab(c, 0.0, col, mat) };
        for (n, &x) in racks.iter().enumerate() {
            let (half, thick, col) = if n < SAFE { (0.46 * q.wide, 1.6, BORON) } else { (0.5 * q.pitch, 0.8, bare) };
            for e in [x - half, x + half] { base(self, [e - thick, rack, e + thick, inner[3]], col) }
            if !edit { base(self, [x - half, inner[3] - 2.5, x + half, inner[3]], col) }
            if let Some((h, r)) = hall.and_then(|h| Some((h, h.racks.get(n)?.as_ref()?))) { self.cassette([x, inner[3] - LONG * u], self.measure(h), r) }
        }
        // Miejsce na pojemnik.
        base(self, [pit - q.cask - 3.0, inner[3] - 3.0, pit + q.cask + 3.0, inner[3]], bare);
        if edit { base(self, [pit - q.cask, inner[3] - CASK * u, pit + q.cask, inner[3]], bare) }
        if let Some((h, c)) = hall.and_then(|h| Some((h, h.pit.as_ref()?))) {
            // Pusty pojemnik zjezdza spod dachu.
            self.cask(h, [pit, inner[3] - CASK * u - (1.0 - h.roll[0]) * 15.0 * u], c, false);
        }
        if edit {
            let s = 1.8 * self.ui / self.zoom;
            self.block(b, 0.0, s, 0.0, LINE, [0.0; 4], [0.0; 2]);
            return self.block([inner[0], b[1] - 9.0, inner[2], inner[3]], 0.0, 0.6 * s, b[1], LINE, [0.0; 4], [0.0; 2]);
        }
        // Woda przyslania to, co stoi glebiej.
        self.fill([inner[0], water, inner[2], inner[3]], 0.0, alpha(hex(0x1C6FB8), if real { 0.16 } else { 0.2 }));

        // Sciany. Od strony reaktora jest brama do kanalu.
        let (rock, c, dull) = (self.skin([STONE, 0.0, 0.0, 0.0]), self.stone(), self.skin(BEHIND));
        let (left, right) = ([b[0], b[0] + THICK], [b[2] - THICK, b[2]]);
        let (near, far) = if side > 0.0 { (left, right) } else { (right, left) };
        let gate = hall.filter(|h| !h.site.tube).map(|h| (h.site.sill * u, h.open()));
        for w in [[far[0], b[1], far[1], b[3]], [near[0], gate.map_or(b[1], |g| g.0), near[1], b[3]], [b[0], b[3] - THICK, b[2], b[3]]] { self.slab(w, 0.0, c, rock) }
        if let Some((sill, open)) = gate {
            if open { self.water([near[0] - 1.0, b[1], near[1] + 1.0, sill], water) } else { self.fill([near[0], b[1], near[1], sill], 0.0, hex(0x0E141B)) }
            let lift = if open { 0.92 * (sill - b[1]) } else { 0.0 };
            let mid = (near[0] + near[1]) / 2.0;
            self.slab([mid - 4.0, b[1] - 4.0 - lift, mid + 4.0, sill - lift], 1.0, YELLOW, self.skin([STEEL, 1.0, 1.0, 0.0]));
        }
        // Porecze na brzegu.
        for w in [left, right] {
            if w == near && gate.is_some() { continue }
            self.slab([w[0] - 2.0, b[1] - 3.0, w[1] + 2.0, b[1]], 0.0, hex(0x8C98A5), dull);
            for x in [w[0] + 1.0, w[1] - 1.0] { self.bar([x, b[1] - 20.0], [x, b[1] - 3.0], 1.4, YELLOW, [0.0; 4]) }
            for y in [20.0, 12.0] { self.bar([w[0], b[1] - y], [w[1], b[1] - y], 1.4, YELLOW, [0.0; 4]) }
        }
    }
    /// Reakcja, ktora ruszyla poza praca reaktora: blysk, blekit i wrzenie.
    fn spark(&mut self, h: &Hall) {
        let q = &h.site;
        let u = q.u;
        let core = |x: f32, y: f32, w: f32| [(x - w) * u, y * u, (x + w) * u, (y + LONG) * u];
        let n = h.core.len() as f32;
        for (pile, c) in [(h.pool, core(h.hot(), q.floor - LONG, 1.4 * q.pitch)), (h.heart, core(q.slot[0] + (n - 1.0) * q.slot[1] / 2.0, q.core[0], 0.3 * n * q.slot[1]))] {
            if pile.power < 4.0e-4 { continue }
            let much = ((pile.power / 1.0e-5).ln() / 13.0).clamp(0.0, 1.15) as f32;
            let beat = 1.0 + 0.06 * (self.time * 23.0).sin();
            let mid = [(c[0] + c[2]) / 2.0, (c[1] + c[3]) / 2.0];
            self.bathed(h, c, 5.0 * much * much * beat);
            self.glow(mid, (3.0 + 9.0 * much) * u * beat, alpha(hex(0x4DB8FF), 0.8 * much));
            self.glow(mid, (1.5 + 4.5 * much) * u * beat, alpha(hex(0xE4F6FF), 0.9 * much * much));
            if pile.heat <= 0.4 { continue }
            // Pecherze pary ida w gore i rozchodza sie na boki.
            let top = q.water * u;
            for n in 0..44 {
                let a = (n as f32 * 0.618 + self.time * (0.35 + 0.02 * (n % 7) as f32)).fract();
                let x = mid[0] + ((n * 37 % 23) as f32 / 23.0 - 0.5) * (c[2] - c[0]) * (1.0 + 1.1 * a);
                self.dot([x, mid[1] - a * (mid[1] - top)], (0.07 + 0.11 * a) * u, alpha(hex(0xE6F4FF), 0.55));
            }
            if self.real() { self.slab([c[0] - u, top, c[2] + u, c[3]], 0.0, [1.0; 4], [BUBBLES, 0.35, -2.2, 0.0]) }
        }
    }

    /// Ciezarowka z kontenerem, w ktorym stoja cztery swieze kasety.
    pub(super) fn supply(&mut self, i: &Item) {
        let b = i.bounds();
        let edit = self.look == Look::Edit;
        let q = self.berths(self.plan.first(Store).map_or(b, |s| s.bounds())).q;
        self.deck(b);
        let hall = self.hall;
        // Odjechala pusta: zostaje samo miejsce.
        if hall.is_some_and(|h| h.truck.is_none()) { return self.fill([b[0] + 6.0, b[3] - 2.0, b[2] - 6.0, b[3]], 0.0, alpha(ACCENT, 0.7)) }
        let far = hall.map_or(0.0, |h| h.site.side * (1.0 - h.roll[1]).powi(2) * 11.0 * q.u);
        let (cx, floor) = ((b[0] + b[2]) / 2.0 + far, b[3] - WHEELS);
        let half = (2.0 * q.cell + 7.0).min(0.5 * i.size[0]);
        let (tall, frame) = ((LONG + 0.62) * q.u, hex(0x3F8A62));
        // Kabina od strony placu.
        let cab = [b[0] + 2.0 + far, floor - (0.42 * tall).min(46.0), cx - half - 4.0, floor + 5.0];
        let w = cab[2] - cab[0];
        if w > 10.0 {
            self.coat(cab, 3.0, hex(0xC9CFD6), PAINTED);
            self.coat([cab[0] + 0.12 * w, cab[1] + 4.0, cab[0] + 0.7 * w, cab[1] + 0.45 * (cab[3] - cab[1])], 1.0, hex(0x9CCBE0), [0.0; 4]);
        }
        self.coat([b[0] + 2.0 + far, floor, b[2] - 2.0 + far, floor + 6.0], 1.0, hex(0x59636E), [STEEL, 1.0, 1.0, 0.0]);
        for x in [b[0] + 13.0, b[2] - 34.0, b[2] - 13.0] {
            self.dot([x + far, b[3] - 9.0], 9.0, if edit { LINE } else { hex(0x17191C) });
            self.dot([x + far, b[3] - 9.0], if edit { 7.6 } else { 4.0 }, if edit { FIELD } else { hex(0x8C98A5) });
        }
        self.coat([cx - half, floor - tall, cx + half, floor], 2.0, frame, PAINTED);
        self.fill([cx - half + 3.5, floor - tall + 4.0, cx + half - 3.5, floor - 1.5], 0.0, if edit { FIELD } else { hex(0x0E1613) });
        for n in 0..4 {
            let x = cx + (n as f32 - 1.5) * q.cell;
            if edit { self.thin([x, floor - LONG * q.u], [x, floor - 4.0], LINE) }
            if let Some(h) = hall.filter(|h| h.truck.is_some_and(|t| t[n])) { self.cassette([x, floor - LONG * q.u], Bundle { half: 0.36 * q.cell, ..self.measure(h) }, &Rod::NEW) }
        }
    }
    /// Podstawa pod elementem, ktory gracz zawiesil nad ziemia.
    fn deck(&mut self, b: [f32; 4]) {
        let ground = self.plan.floor();
        if ground - b[3] > 1.0 && self.look != Look::Edit { self.slab([b[0], b[3], b[2], ground], 0.0, if self.real() { hex(0x77756E) } else { hex(0x34456B) }, self.skin(PILLAR)) }
    }
    pub(super) fn yard(&mut self, i: &Item) {
        let b = i.bounds();
        let edit = self.look == Look::Edit;
        let store = self.plan.first(Store).map_or([b[2] + 9.0e3, b[1], b[2] + 9.2e3, b[3]], |s| s.bounds());
        let Berths { q, pads, .. } = self.berths(store);
        self.deck(b);
        let (y, tall, hall) = (b[3] - SLAB, CASK * q.u, self.hall);
        if let Some(h) = hall {
            // Dalsze rzedy, ktore juz sa pelne.
            for n in (0..h.rows.min(3)).rev() {
                let up = 5.0 * (n + 1) as f32;
                for x in &pads { self.slab([x - 0.9 * q.cask + up, y - tall - up, x + 0.9 * q.cask + up, y], 2.0, blend(hex(0x8D99A8), DARK, 0.18 * (n + 1) as f32), self.skin([STEEL, 1.0, 1.0, 0.0])) }
            }
        }
        self.coat([b[0], y, b[2], b[3]], 0.0, self.stone(), [STONE, 0.0, 0.0, 0.0]);
        for (n, &x) in pads.iter().enumerate().take(LOTS) {
            if edit { self.block([x - q.cask, y - tall, x + q.cask, y], 3.0, 1.2 * self.ui / self.zoom, 0.0, alpha(LINE, 0.7), [0.0; 4], [0.0; 2]) } else { self.fill([x - q.cask - 1.0, y - 1.5, x + q.cask + 1.0, y + 2.0], 0.0, hex(0xC2C8CE)) }
            if let Some((h, c)) = hall.and_then(|h| Some((h, h.pads[n].as_ref()?))) { self.cask(h, [x, y - tall], c, true) }
        }
        if edit { return }
        // Plot.
        let (n, high) = ((i.size[0] / 46.0).round().max(1.0), q.u.min(20.0));
        for k in 0..=n as usize { let x = b[0] + i.size[0] * k as f32 / n; self.bar([x, y - 0.95 * high], [x, y], 1.4, hex(0x8C98A5), [0.0; 4]) }
        for d in [0.85, 0.45] { self.bar([b[0], y - d * high], [b[2], y - d * high], 0.9, hex(0x8C98A5), [0.0; 4]) }
    }
}

/// Hak maszyny, ktora sama wymienia kasete: polozenie w jednostkach rysunku i to, co niesie.
pub(crate) fn serving(p: &Plant, h: &Hall) -> Option<(V2, Option<Load>)> {
    let (x, old, done) = p.changing?;
    let (q, u, n, nx) = (&h.site, h.site.u, h.core.len(), p.core.nx);
    let g = (0..n).find(|g| (g * nx / n..(g + 1) * nx / n).contains(&x))?;
    let (from, to) = (h.place(Spot::Core(g)), h.place(Spot::Rack(SAFE + 1)));
    let (t, fresh) = ((done as f32 * 2.0).fract(), done >= 0.5);
    // Najpierw wyjmuje zuzyta kasete, odwozi ja do basenu i wraca ze swieza.
    let (side, down) = if t < 0.4 { (if fresh { 1.0 - t / 0.4 } else { 0.0 }, 0.0) } else { (if fresh { 0.0 } else { ((t - 0.7) / 0.3).max(0.0) }, 1.0 - ((t - 0.55).abs() / 0.15).min(1.0)) };
    let held = if fresh { t < 0.55 } else { t >= 0.55 };
    let rod = Rod { burn: if fresh { 0.0 } else { old }, age: 0.05, broken: false, checked: true };
    Some(([(from[0] + (to[0] - from[0]) * side) * u, (q.rail[2] + (from[1] - q.rail[2]) * down) * u], held.then_some(Load::Fuel(rod))))
}

/// Jak mocno kaseta swieci w wodzie: okolo 1 prosto z rdzenia, po latach ledwo.
pub(crate) fn fierce(r: &Rod, span: f64) -> f32 {
    (r.heat(span) / 400.0).powf(0.35).min(1.3) as f32
}
