//! Wyposazenie obudowy na rysunku: natrysk pod kopula, plytki na scianach, misa pod reaktorem i zbiornik na dachu.

use super::*;
use crate::plant::{Extra, Kit};

/// O tyle zbiornik wystaje nad dach obudowy i tyle zostaje miedzy nim a dachem.
pub const TANK: [f32; 2] = [54.0, 8.0];
const SKY: Col = [0.36, 0.63, 0.94, 1.0];

/// Zbiornik na dachu tej obudowy.
pub fn pond(b: [f32; 4]) -> [f32; 4] {
    let (cx, half) = ((b[0] + b[2]) / 2.0, 0.22 * (b[2] - b[0]));
    [cx - half, b[1] - TANK[0] - TANK[1], cx + half, b[1] - TANK[1]]
}

impl Scene<'_> {
    fn kit(&self, i: &Item) -> Kit {
        let on = |e: Extra| i.extra.has(e) && self.run.is_none_or(|r| r.0.kitted(e));
        Kit { spray: on(Extra::Spray), plates: on(Extra::Plates), dish: on(Extra::Dish), roof: on(Extra::Roof) }
    }
    /// To, co wisi w srodku: rura z dyszami i plytki. Za reaktorem i rurami.
    pub(super) fn fittings(&mut self, i: &Item) {
        let (b, kit, real, edit) = (i.bounds(), self.kit(i), self.real(), self.look == Look::Edit);
        let gone = self.run.is_some_and(|r| r.0.exploded);
        if kit.spray && !gone {
            let (y, x0, x1) = (b[1] + 34.0, b[0] + 58.0, b[2] - 58.0);
            let iron = if real { BEHIND } else { [0.0; 4] };
            // Na planie rura jest blada, bo leza na niej podpisy.
            let steel = if edit { alpha(LINE, 0.5) } else { self.steel() };
            for s in [[[b[0] + 24.0, b[3] - 0.2 * i.size[1]], [b[0] + 24.0, y]], [[b[0] + 24.0, y], [x1, y]]] { self.bar(s[0], s[1], 6.0, steel, iron) }
            let n = ((x1 - x0) / 42.0) as usize;
            for k in 0..=n {
                let x = x0 + (x1 - x0) * k as f32 / n as f32;
                self.bar([x, y], [x, y + 7.0], 4.0, steel, iron);
                self.bar([x - 5.0, y + 9.0], [x + 5.0, y + 9.0], 3.0, steel, iron);
            }
        }
        if kit.plates && !gone {
            // Plytki rozgrzewaja sie od tego, co na nich zachodzi.
            let heat = self.run.map_or(0.0, |r| (r.0.shelter.pace / 150.0).min(1.0)) as f32;
            for (k, part) in [0.27, 0.45, 0.63].into_iter().enumerate() { for side in [0, 1] {
                let y = b[1] + part * i.size[1] + if side == 1 { 26.0 } else { 0.0 };
                let x = if side == 0 { b[0] + 44.0 } else { b[2] - 41.0 };
                let c = [x, y, x + 22.0, y + 34.0];
                if edit {
                    self.slab(c, 3.0, FIELD, [0.0; 4]);
                    self.block(c, 3.0, 1.6 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]);
                } else { self.slab(c, 3.0, if real { hex(0x59636E) } else { hex(0x33445F) }, if real { BEHIND } else { [0.0; 4] }) }
                let col = if edit { LINE } else { blend(hex(0xA9B6C4), ember(700.0 + 500.0 * heat as f64), heat.sqrt()) };
                for n in 0..4 { let x = c[0] + 4.5 + 4.4 * n as f32; self.bar([x, c[1] + 5.0], [x, c[3] - 5.0], 2.0, col, [0.0; 4]) }
                if heat > 0.02 && !real { self.glow([x + 11.0, y + 17.0], 34.0, alpha(hex(0xFF7A1A), 0.45 * heat * (0.8 + 0.2 * (self.time * 3.0 + k as f32).sin()))) }
            } }
        }
        if kit.dish { self.tray(i) }
    }
    /// Deszcz: geste krople, ktore znikaja w wodzie na dnie. Na zbiornikach sie rozpryskuja, wiec w srodku ich nie widac.
    pub(super) fn downpour(&mut self) {
        let Some((p, _)) = self.run.filter(|r| r.0.shelter.rain > 0.0 && !r.0.exploded) else { return };
        let Some(i) = self.plan.first(Containment) else { return };
        let (b, plan) = (i.bounds(), self.plan);
        let r = [b[0] + 32.0, b[1] + 42.0, b[2] - 32.0, crate::flow::pond(i, plan, p)];
        let hard: Vec<[f32; 4]> = plan.items.iter().filter(|q| matches!(q.kind, Vessel | Boiler | Pressurizer) && q.within(i)).map(|q| q.bounds()).collect();
        let dry = |x: f32, y: f32| hard.iter().any(|h| x > h[0] - 2.0 && x < h[2] + 2.0 && y > h[1] - 2.0 && y < h[3]);
        let (wide, tall) = (r[2] - r[0], r[3] - r[1]);
        let many = (wide * tall / 1500.0).clamp(60.0, 340.0) as usize;
        for n in 0..many {
            // Miejsce i predkosc kropli sa stale, a zmienia sie tylko to, jak nisko juz jest.
            let (u, v) = ((n as f32 * 0.618_034).fract(), (n as f32 * 0.754_878).fract());
            let pace = 330.0 + 130.0 * (n as f32 * 0.381).fract();
            let y = r[1] + (v * tall + self.time * pace) % tall;
            let x = r[0] + u * wide;
            let long = (14.0 + 10.0 * v).min(r[3] - y);
            if dry(x, y + long) { continue }
            self.bar([x, y], [x - 1.5, y + long], 2.2, alpha(hex(0xD2ECFF), if self.real() { 0.75 } else { 0.95 }), [0.0; 4]);
        }
        // Rozbryzg na lustrze.
        for n in 0..(wide / 26.0) as usize {
            let t = (self.time * 2.6 + n as f32 * 0.618).fract();
            let x = r[0] + wide * (n as f32 * 0.618_034 + (self.time * 2.6 + n as f32 * 0.618).floor() * 0.37).fract();
            self.bar([x - 9.0 * t, r[3] - 1.0], [x + 9.0 * t, r[3] - 1.0], 1.8, alpha(hex(0xD6ECFF), 0.7 * (1.0 - t)), [0.0; 4]);
        }
    }

    /// Reaktor, pod ktorym stoi misa: srodek, polowa szerokosci misy i podloga.
    fn seat(&self, i: &Item) -> Option<(f32, f32, f32)> {
        let v = self.plan.items.iter().find(|v| v.kind == Vessel && v.within(i))?;
        let half = (0.85 * v.size[0]).min(v.center()[0] - i.at[0] - 30.0).min(i.bounds()[2] - v.center()[0] - 30.0);
        Some((v.center()[0], half, i.bounds()[3] - 16.0))
    }
    fn tray(&mut self, i: &Item) {
        let Some((cx, half, floor)) = self.seat(i) else { return };
        let (real, edit) = (self.real(), self.look == Look::Edit);
        let mat = if real { [STEEL, 1.0, 0.0, 0.0] } else { [0.0; 4] };
        let col = if edit { LINE } else if real { hex(0x7C6A58) } else { hex(0xB79468) };
        // Dno misy i ukosne brzegi.
        let w = if edit { 3.0 } else { 7.0 };
        self.bar([cx - half + 6.0, floor - 3.0], [cx + half - 6.0, floor - 3.0], w, col, mat);
        for s in [-1.0, 1.0] { self.bar([cx + s * (half - 6.0), floor - 3.0], [cx + s * (half + 8.0), floor - 27.0], w, col, mat) }
        let Some((p, _)) = self.run.filter(|r| r.0.shelter.spread > 0.0) else { return };
        // Stop: od waskiej strugi do cienkiej warstwy na calym dnie.
        let wide = (half - 9.0) * (0.25 + 0.75 * p.shelter.spread as f32).min(1.0);
        let deep = 9.0 + 7.0 * (p.slag as f32).min(1.0);
        let hot = p.slag_t as f32;
        let c = if p.slag_t > 600.0 { ember(p.slag_t) } else { hex(0x4A3A36) };
        let fire = if real { [FUEL, if hot > 500.0 { 500.0 + 0.4 * (hot - 500.0) } else { hot }, 0.0, 0.0] } else { [0.0; 4] };
        self.slab([cx - wide, floor - 6.0 - deep, cx + wide, floor - 6.0], 4.0, c, fire);
        let glow = ((p.slag_t - 500.0) / 1500.0).clamp(0.0, 1.0) as f32;
        // Skorupa ciemnieje od gory, a w peknieciach widac zar.
        if glow > 0.05 {
            for n in 0..7 {
                let x = cx + wide * (-0.86 + 0.286 * n as f32 + 0.05 * (n as f32 * 2.4).sin());
                let flick = 0.6 + 0.4 * (self.time * 2.1 + n as f32 * 1.7).sin();
                self.bar([x, floor - 5.0 - deep], [x + 8.0, floor - 9.0], 2.2, alpha(hex(0xFFE1A0), glow * flick), [0.0; 4]);
            }
            if !real { self.glow([cx, floor - 10.0], wide * 1.5, alpha(hex(0xFF6A1A), 0.55 * glow)) }
        }
        // Dopoki stop jest goracy, woda nad nim wrze.
        for n in 0..(26.0 * glow) as usize {
            let t = (self.time * (0.8 + 0.5 * (n as f32 * 0.37).fract()) + n as f32 * 0.618).fract();
            let x = cx + wide * (2.0 * (n as f32 * 0.7549).fract() - 1.0) + 4.0 * (t * 9.0 + n as f32).sin();
            let r = 1.6 + 2.6 * t;
            let y = floor - 8.0 - deep - 34.0 * t;
            self.block([x - r, y - r, x + r, y + r], r, 1.2, 0.0, alpha(hex(0xE4F3FF), 0.8 * (1.0 - t)), [0.0; 4], [0.0; 2]);
        }
    }

    /// Zbiornik na dachu, rura do reaktora i woda, ktora splywa po kopule.
    pub(super) fn cistern(&mut self, i: &Item) {
        if !self.kit(i).roof || self.sunk().is_some() { return }
        let (b, t, real, edit) = (i.bounds(), pond(i.bounds()), self.real(), self.look == Look::Edit);
        let concrete = if real { [STONE, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        for x in [t[0] + 14.0, (t[0] + t[2]) / 2.0, t[2] - 14.0] {
            self.slab([x - 5.0, t[3] - 2.0, x + 5.0, b[1] + 3.0], 0.0, if edit { LINE } else if real { hex(0x8E8E88) } else { hex(0x5F7193) }, concrete);
        }
        let inner = [t[0] + 6.0, t[1] + 6.0, t[2] - 6.0, t[3] - 6.0];
        self.cavity(t, 6.0);
        if let Some((p, _)) = self.run {
            let s = &p.shelter;
            let busy = s.film + s.coil > 1.0;
            let top = inner[3] - (inner[3] - inner[1] - 4.0) * s.left as f32;
            let warm = if busy { 0.55 } else { 0.05 };
            self.block(inner, 2.0, 0.0, top, [1.0; 4], [if busy && s.coil > 1.0 { BOIL } else { WATER }, if busy { 0.45 } else { warm }, warm, 0.0], [top, inner[3]]);
            if s.film > 1.0 { self.sheet(b, t, (s.film / (0.012 * p.spec.rated)).min(1.0) as f32) }
        }
        // Wezownica, w ktorej skrapla sie para reaktora.
        let (y0, y1) = (inner[1] + 14.0, inner[3] - 7.0);
        let n = ((inner[2] - inner[0]) / 24.0) as usize;
        for k in 0..n {
            let x = inner[0] + 14.0 + 24.0 * k as f32;
            if x + 10.0 < inner[2] { self.bar([x, y0], [x + 10.0, y1], 3.0, if edit { alpha(LINE, 0.7) } else { hex(0xC08A52) }, if real { [COPPER, 0.0, 0.0, 0.0] } else { [0.0; 4] }) }
        }
        self.wall(t, 6.0, 6.0, true);
    }
    /// Woda na kopule: cienka warstwa z falami po dachu i scianach; im nizej, tym mniej, bo paruje.
    fn sheet(&mut self, b: [f32; 4], t: [f32; 4], much: f32) {
        let r = 40.0;
        // Droga jednej strugi: od zbiornika po dachu, przez zaokraglony rog i w dol po scianie.
        let far = 0.72 * (b[3] - b[1]);
        let flat = t[0] - b[0] - r;
        let bend = r * std::f32::consts::FRAC_PI_2;
        let at = |d: f32, side: f32, out: f32| -> V2 {
            let (x, y) = if d < flat { (t[0] - d, b[1] - out) }
                else if d < flat + bend { let a = (d - flat) / r; (b[0] + r - (r + out) * a.sin(), b[1] + r - (r + out) * a.cos()) }
                else { (b[0] - out, b[1] + r + d - flat - bend) };
            [if side < 0.0 { x } else { b[0] + b[2] - x }, y]
        };
        let whole = flat + bend + far;
        for side in [-1.0, 1.0] {
            let n = (whole / 9.0) as usize;
            for k in 0..n {
                let (d0, d1) = (whole * k as f32 / n as f32, whole * (k + 1) as f32 / n as f32 + 0.6);
                let thin = 1.0 - 0.85 * d0 / whole;
                let wave = 0.75 + 0.25 * (d0 * 0.11 - self.time * 7.0).sin();
                self.bar(at(d0, side, 3.0), at(d1, side, 3.0), 6.5 * thin.max(0.35) * wave, alpha(SKY, (0.35 + 0.5 * much) * thin.powf(0.4)), [0.0; 4]);
            }
            // Jasne grzbiety fal pokazuja, w ktora strone plynie woda.
            for k in 0..(whole / 46.0) as usize {
                let d = (k as f32 * 46.0 + self.time * 120.0) % whole;
                let fade = 1.0 - d / whole;
                let end = (d + 15.0).min(whole);
                self.bar(at(d, side, 4.5), at(end, side, 4.5), 2.4, alpha(hex(0xE8F5FF), 0.85 * fade.sqrt() * much.sqrt()), [0.0; 4]);
            }
        }
    }
}
