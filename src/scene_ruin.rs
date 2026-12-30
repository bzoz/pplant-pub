//! Blok po wybuchu, w ktorym rdzen poszedl w kawalki: otwarty zbiornik, gruzowisko z grafitu i kanalow, dziura w hali.

use super::*;

/// Tyle sekund mija od pierwszego wybuchu, ktory podnosi pokrywe, do drugiego, ktory rozrzuca rdzen.
pub const SECOND: f32 = 1.6;
/// Tyle sekund pokrywa leci po drugim wybuchu, zanim spadnie na zbiornik.
pub(super) const FLIGHT: f32 = 3.4;

/// Staly szum 0..1 dla `n`-tego kawalka.
fn rough(n: usize) -> f32 {
    ((n as u32).wrapping_mul(2_654_435_761).rotate_left(13).wrapping_mul(1_664_525) >> 12 & 1023) as f32 / 1023.0
}

impl Scene<'_> {
    /// Ile sekund temu rdzen poszedl w kawalki.
    pub(super) fn wreck(&self) -> Option<f32> {
        self.run.map(|r| r.1.ruin - SECOND).filter(|t| *t > 0.0)
    }
    /// Dokad siega w dol wyrwa w zbiorniku.
    pub(super) fn torn(&self, i: &Item) -> f32 {
        i.at[1] + 0.17 * i.size[1]
    }
    /// Srodek i polowa szerokosci dziury w hali nad reaktorem.
    pub(super) fn breach(&self) -> Option<[f32; 2]> {
        if let Some(w) = self.sunk() { return w.blown.then_some([w.mid, w.half]) }
        if self.wreck().is_none() {
            // Wodor zrywa dach hali na calej szerokosci obudowy.
            let b = self.plan.first(Containment).filter(|_| self.run.is_some_and(|r| r.0.exploded || r.0.popped))?;
            return Some([b.center()[0], 0.47 * b.size[0]]);
        }
        let v = self.plan.first(Vessel)?;
        Some([v.center()[0], 0.86 * v.size[0]])
    }
    /// O ile pokrywa jest wyzej i o ile jest obrocona po drugim wybuchu. Na koniec opiera sie o rozerwany zbiornik.
    pub(super) fn hurled(&self, i: &Item) -> [f32; 2] {
        let (Some(t), Some(v)) = (self.wreck(), self.plan.first(Vessel)) else { return [0.0; 2] };
        let s = (t / FLIGHT).min(1.0);
        let drop = self.torn(v) - i.at[1] - i.size[1];
        [2300.0 * s * (1.0 - s) - drop * s, std::f32::consts::TAU * s]
    }
    /// Zar: w widoku realistycznym naprawde swieci na otoczenie.
    fn coal(&mut self, a: V2, b: V2, w: f32, k: f32) {
        let mat = if self.real() { [LAMP, 2.2 * k, 0.0, 0.0] } else { [0.0; 4] };
        self.bar(a, b, w, blend(hex(0x5A1A10), hex(0xFF7A2A), k.clamp(0.0, 1.0)), mat);
    }

    /// Rozdarcie w pionowej scianie zbiornika: `edge` to jej zewnetrzny brzeg, a `s` strona, w ktora cisnienie wywinelo blache.
    pub(super) fn rip(&mut self, edge: f32, y: f32, s: f32) {
        let real = self.real();
        let (steel, dark) = (self.steel(), if real { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] });
        let (inside, half) = (edge - s * 12.0, 30.0);
        self.slab([inside.min(edge + s), y - half, inside.max(edge + s), y + half], 0.0, self.hollow(), dark);
        // Brzegi dziury sa poszarpane.
        for (n, up) in [(0usize, -1.0f32), (1, 1.0)] {
            for k in 0..3 {
                let (a, b) = (k as f32 * 4.2 - 0.5, (k + 1) as f32 * 4.2 + 0.5);
                let deep = [15.0, 8.0, 20.0][(k + n) % 3];
                self.wedge([inside + s * a, y + up * (half + 1.0)], [inside + s * b, y + up * (half + 1.0)], [inside + s * (0.5 * (a + b) + 1.5), y + up * (half - deep)], steel);
            }
            // Plat blachy odgiety na zewnatrz zweza sie ku koncowi.
            let (root, knee, tip) = ([edge - s * 4.0, y + up * (half + 5.0)], [edge + s * 11.0, y + up * (half - 5.0)], [edge + s * (27.0 + 5.0 * n as f32), y + up * (half + 5.0 + 5.0 * n as f32)]);
            let mat = if real { [STEEL, 0.0, 0.0, 0.0] } else { [0.0; 4] };
            self.bar(root, knee, 9.0, steel, mat);
            self.wedge([knee[0] - s * 1.0, knee[1] - 4.5], [knee[0] - s * 1.0, knee[1] + 4.5], tip, steel);
        }
        // Pekniecia biegna dalej po scianie.
        for up in [-1.0, 1.0] {
            let mut a = [edge - s * 6.0, y + up * (half - 2.0)];
            for (dx, dy) in [(3.0, 11.0), (-4.0, 9.0), (2.0, 10.0)] {
                let b = [a[0] + dx, a[1] + up * dy];
                self.bar(a, b, 2.2, self.hollow(), dark);
                a = b;
            }
        }
    }
    /// Pusty zbiornik bez gory.
    pub(super) fn torn_vessel(&mut self, i: &Item, r: f32) {
        let (y, col) = (self.torn(i), self.hollow());
        let mat = if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        self.block(i.bounds(), r, 0.0, y, col, mat, [0.0; 2]);
    }
    /// Sciana rozerwana u gory: poszarpane brzegi odgiete na zewnatrz.
    pub(super) fn torn_wall(&mut self, i: &Item, r: f32) {
        let (b, y, col) = (i.bounds(), self.torn(i), self.steel());
        let mat = if self.real() { [STEEL, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        self.block(b, r, 11.0, y, col, mat, [0.0; 2]);
        for (x, s) in [(b[0] + 5.5, -1.0), (b[2] - 5.5, 1.0)] {
            let bend = [x + s * 9.0, y - 20.0];
            self.bar([x, y + 5.0], bend, 11.0, col, mat);
            self.bar([bend[0] - s * 2.0, bend[1] + 4.0], [x + s * 34.0, y - 38.0], 8.0, col, mat);
            self.bar([x - s * 1.0, y + 4.0], [x - s * 10.0, y - 13.0], 5.0, col, mat);
        }
    }
    /// Co zostalo z rdzenia: sterta blokow grafitu, polamane kanaly i zar miedzy nimi. Posrodku lej, bo stad wszystko wylecialo.
    pub(super) fn rubble(&mut self, i: &Item) {
        let (Some(o), Some(t)) = (self.plan.items.iter().find(|h| matches!(h.kind, Vessel | Pool) && h.holds(i.center())), self.wreck()) else { return };
        let (b, real, time) = (o.bounds(), self.real(), self.time);
        // Dolna plyta RBMK zapadla sie o cztery metry, a gruz lezy na niej.
        let (x0, x1, foot) = (b[0] + 12.0, b[2] - 12.0, if o.drum { b[3] + 6.0 } else { b[3] - 12.0 });
        let n = ((x1 - x0) / 17.0).round().max(6.0) as usize;
        let step = (x1 - x0) / n as f32;
        let tall = |k: usize| {
            let u = 2.0 * (k as f32 + 0.5) / n as f32 - 1.0;
            o.size[1] * (0.14 + 0.36 * u * u + 0.11 * rough(k * 7 + 3))
        };
        // Stop i grafit stygna przez wiele dni; na obrazie zar najpierw szybko slabnie, a potem zostaje.
        let heat = 0.45 + 0.55 * (-t / 14.0).exp();
        if !real {
            let c = [i.center()[0], foot - 0.18 * o.size[1]];
            self.glow(c, 0.62 * o.size[0], alpha(hex(0xFF5A1A), 0.55 * heat));
        }
        // Polamane kanaly stercza ze sterty, wiec leza pod blokami.
        for k in 0..n {
            let (q, x) = (rough(k * 13 + 5), x0 + (k as f32 + 0.5) * step);
            let y = foot - 0.8 * tall(k);
            let (long, lean) = (0.12 * o.size[1] + 0.26 * o.size[1] * q, 1.5 * (rough(k * 29 + 11) - 0.5));
            let tip = [(x + long * lean.sin()).clamp(x0 + 3.0, x1 - 3.0), y - long * lean.cos()];
            self.bar([x, y + 14.0], tip, 3.4, if real { hex(0x77818C) } else { hex(0x7E95BA) }, if real { BEHIND } else { [0.0; 4] });
            if k % 3 == 0 { self.coal([tip[0] - 1.6, tip[1] - 1.6], [tip[0] + 1.6, tip[1] + 1.6], 4.0, 0.7 * heat) }
        }
        for k in 0..n {
            let (x, high) = (x0 + (k as f32 + 0.5) * step, tall(k));
            let rows = (high / (0.86 * step)).ceil() as usize;
            for z in 0..rows {
                let m = k * 41 + z * 17;
                let c = [(x + 7.0 * (rough(m) - 0.5)).clamp(x0 + 0.5 * step, x1 - 0.5 * step), foot - (z as f32 + 0.5) * 0.86 * step];
                // Im wyzej, tym bardziej poprzewracane.
                let a = (rough(m + 1) - 0.5) * (0.35 + 2.4 * z as f32 / rows as f32);
                let (long, thick) = (step * (0.42 + 0.22 * rough(m + 2)), step * (0.78 + 0.25 * rough(m + 3)));
                let d = [long * a.cos(), long * a.sin()];
                // Zar przeswituje w szczelinach pod blokiem i pulsuje, kazdy w swoim tempie.
                if rough(m + 4) > 0.42 {
                    let pulse = 0.7 + 0.3 * (time * (0.8 + 1.7 * rough(m + 5)) + 6.0 * rough(m + 6)).sin();
                    self.coal([c[0] - 1.15 * d[0], c[1] - 1.15 * d[1]], [c[0] + 1.15 * d[0], c[1] + 1.15 * d[1]], 1.18 * thick, heat * pulse * rough(m + 4));
                }
                let shade = rough(m + 7);
                let col = if real { blend(hex(0x23272E), hex(0x434A55), shade) } else { blend(hex(0x36415A), hex(0x5A6887), shade) };
                self.bar([c[0] - d[0], c[1] - d[1]], [c[0] + d[0], c[1] + d[1]], 0.88 * thick, col, if real { [GRAPHITE, 0.0, 0.0, 0.0] } else { [0.0; 4] });
            }
        }
    }

    /// Sciana hali `h` z wyrwa nad reaktorem: dach zniknal, a mur jest poszarpany. `wall` rysuje jeden pasek sciany.
    pub(super) fn torn_house(&mut self, h: [f32; 4], wall: impl Fn(&mut Self, [f32; 4])) {
        let Some([mid, half]) = self.breach() else { return wall(self, h) };
        let low = if self.wreck().is_some() { self.plan.first(Vessel).map(|v| self.torn(v) + 0.2 * v.size[1]) } else { self.plan.first(Containment).map(|b| b.at[1] + if self.run.is_some_and(|r| r.0.exploded) { 0.3 * b.size[1] } else { 14.0 }) };
        let deep = low.unwrap_or(h[3]) - h[1];
        let (x0, x1) = ((mid - half).max(h[0]), (mid + half).min(h[2]));
        if x0 > h[0] { wall(self, [h[0], h[1], x0, h[3]]) }
        if x1 < h[2] { wall(self, [x1, h[1], h[2], h[3]]) }
        let n = ((x1 - x0) / 16.0).ceil().max(1.0) as usize;
        for k in 0..n {
            let at = |k: usize| x0 + (x1 - x0) * k as f32 / n as f32;
            let u = ((at(k) + at(k + 1)) / 2.0 - mid) / half;
            let y = h[1] + deep * ((1.0 - u * u).max(0.0).powf(0.35) - 0.22 * rough(k * 19 + 2)).max(0.03);
            wall(self, [at(k), y, at(k + 1), h[3]]);
        }
    }
    /// Dokad siega w dol wyrwa w obudowie PWR.
    pub(super) fn brink(&self, i: &Item) -> f32 {
        i.at[1] + 0.24 * i.size[1]
    }
    /// Obudowa PWR, ktora rozerwal wodor: kopuly nie ma, sciany sa poszarpane, a z betonu stercza prety zbrojenia.
    pub(super) fn torn_dome(&mut self, i: &Item, w: f32) {
        let (b, real) = (i.bounds(), self.real());
        let y = self.brink(i);
        let col = if real { hex(0x9A9A94) } else { hex(0x7587A8) };
        let (mat, iron) = ([STONE, 0.0, 0.0, 0.0], if real { [STEEL, 0.0, 0.0, 0.0] } else { [0.0; 4] });
        self.block(b, 40.0, w, y, col, mat, [0.0; 2]);
        for (x, s, k) in [(b[0], -1.0, 0), (b[2] - w, 1.0, 9)] {
            // Mur kruszy sie schodkami ku gorze.
            for n in 0..4 {
                let (from, wide) = (y - 13.0 * n as f32, w * (1.0 - 0.2 * n as f32));
                let own = 5.0 * (rough(k + n) - 0.5);
                let left = if s < 0.0 { x } else { x + w - wide };
                self.slab([left + own * 0.4, from - 14.0 - own, left + wide, from + 2.0], 0.0, col, mat);
            }
            for n in 0..5 {
                let from = [x + w * (0.15 + 0.17 * n as f32), y - 20.0 - 8.0 * rough(k + n + 20)];
                let mid = [from[0] + s * (5.0 + 9.0 * rough(k + n + 30)), from[1] - 24.0];
                self.bar(from, mid, 2.2, hex(0x6A4A38), iron);
                self.bar(mid, [mid[0] + s * (10.0 + 16.0 * rough(k + n + 40)), mid[1] - 8.0 + 26.0 * rough(k + n + 50)], 2.0, hex(0x6A4A38), iron);
            }
        }
        // Bryly kopuly leza na dnie i na tym, co stalo w srodku.
        for n in 0..11 {
            let x = b[0] + w + 24.0 + (i.size[0] - 2.0 * w - 48.0) * (n as f32 + 0.5 * rough(n + 60)) / 11.0;
            let (half, a) = (10.0 + 15.0 * rough(n + 70), 1.4 * (rough(n + 80) - 0.5));
            let c = [x, b[3] - w - 6.0 - 9.0 * rough(n + 90)];
            let d = [half * a.cos(), half * a.sin()];
            self.bar([c[0] - d[0], c[1] - d[1]], [c[0] + d[0], c[1] + d[1]], 12.0 + 8.0 * rough(n + 100), blend(col, hex(0x3A3A38), 0.35 * rough(n + 110)), mat);
        }
    }

    /// Czy to miejsce hali zabral wybuch.
    pub(super) fn gone(&self, x: f32) -> bool {
        self.breach().is_some_and(|[mid, half]| (x - mid).abs() < half)
    }
    /// Kawalki belki od `a` do `b`, ktore zostaly poza wyrwa.
    pub(super) fn spans(&self, a: f32, b: f32) -> Vec<[f32; 2]> {
        let Some([mid, half]) = self.breach() else { return vec![[a, b]] };
        [[a, b.min(mid - half)], [a.max(mid + half), b]].into_iter().filter(|s| s[1] > s[0]).collect()
    }
    /// Pogiete resztki belki, ktora konczy sie na brzegach wyrwy.
    pub(super) fn snapped(&mut self, y: f32, w: f32, col: Col, mat: [f32; 4]) {
        let Some([mid, half]) = self.breach() else { return };
        for s in [-1.0, 1.0] {
            let a = [mid + s * half, y];
            if self.plan.first(Crane).is_none_or(|c| a[0] < c.at[0] || a[0] > c.at[0] + c.size[0]) { continue }
            let b = [a[0] - s * 34.0, y + 26.0 + 14.0 * s];
            self.bar([a[0] + s * 3.0, a[1]], b, w, col, mat);
            self.bar(b, [b[0] - s * 9.0, b[1] + 42.0], 0.7 * w, col, mat);
        }
    }
}
