//! Okret z rozerwanym albo przepalonym kadlubem: wyrwa w poszyciu, odgiete blachy, morze w przedziale, dno i glebokosc.

use super::*;
use crate::wreck::{Salvo, Wreck, TUBES};

// Materialy z wreck.wgsl.
const BUBBLE: f32 = 51.0;
const SEA: f32 = 52.0;
const CASCADE: f32 = 53.0;
const FLAME: f32 = 54.0;

/// Staly szum 0..1 dla `n`-tego kawalka.
fn rough(n: usize) -> f32 {
    ((n as u32).wrapping_mul(2_654_435_761).rotate_left(11).wrapping_mul(1_103_515_245) >> 13 & 1023) as f32 / 1023.0
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let s = ((x - a) / (b - a)).clamp(0.0, 1.0);
    s * s * (3.0 - 2.0 * s)
}

impl Scene<'_> {
    pub(super) fn sunk(&self) -> Option<Wreck> {
        self.run.and_then(|(p, m)| Wreck::of(self.plan, p, &m))
    }
    fn salvo(&self) -> Option<Salvo> {
        self.run.and_then(|(p, m)| Salvo::of(self.plan, p, &m))
    }
    /// Czy wybuch rozerwal kadlub okretu razem ze zbiornikiem reaktora.
    pub(super) fn blasted(&self) -> bool {
        self.run.is_some_and(|r| r.0.holed > 0.0 && r.0.shattered)
    }
    /// Wycina wyrwe w ksztaltach narysowanych od `first`; `part` zmniejsza ja w glebszych warstwach.
    pub(super) fn chew(&mut self, first: usize, part: f32) {
        let Some(w) = self.sunk().filter(|w| w.blown || w.burnt) else { return };
        let [x, y] = self.at([w.mid, w.skin()]);
        self.pierce(first, [x, y], w.half * part * self.zoom * if w.blown { 1.0 } else { -1.0 });
    }
    /// To samo dla ksztaltow wzdluz calego okretu: po wybuchu rakiet kazdy dzieli sie na czesc rufowa i dziobowa.
    pub(super) fn rend(&mut self, first: usize) {
        self.chew(first, 1.0);
        if self.salvo().is_none_or(|s| s.half() == 0.0) { return }
        let copy = self.p.shapes[first..].to_vec();
        self.assign(first, 1.0);
        let first = self.p.shapes.len();
        self.p.shapes.extend(copy);
        self.assign(first, 2.0);
    }
    /// Maly rysunek okretu w rogu, a nie glowny widok.
    fn small(&self) -> bool { self.p.mini[..3] == [self.org[0], self.org[1], self.zoom] }
    /// Znacznik czesci rufowej (1) albo dziobowej (2) dla ksztaltow tego rysunku.
    fn part(&self, n: f32) -> f32 {
        4.0e5 * (n + 2.0 * self.small() as u8 as f32)
    }
    /// Przypisuje ksztalty od `first` do jednej z czesci. Te, ktore juz gdzies naleza, zostaja.
    fn assign(&mut self, first: usize, n: f32) {
        let part = self.part(n);
        for s in self.p.shapes[first..].iter_mut().filter(|s| s.alt[3] > -4.0e5) {
            s.alt[3] = if s.alt[3] < -0.5 { s.alt[3] } else { -1.0e5 } - part;
        }
    }
    /// To samo wedlug miejsca: co lezy przed przelomem, plynie dalej razem z dziobem. Z `bow` reszta zostaje, jak byla.
    pub(super) fn share(&mut self, first: usize, bow: bool) {
        let Some(s) = self.salvo().filter(|s| s.half() > 0.0) else { return };
        let (x, part) = (self.at([s.mid(), 0.0])[0], [self.part(1.0), self.part(2.0)]);
        for q in self.p.shapes[first..].iter_mut().filter(|q| q.alt[3] > -4.0e5) {
            let fore = (if q.geo[0] < 2.0 { 0.5 * (q.ab[0] + q.ab[2]) } else { q.ab[0] }) < x;
            if fore || !bow { q.alt[3] = if q.alt[3] < -0.5 { q.alt[3] } else { -1.0e5 } - part[fore as usize] }
        }
    }
    /// Wyrwa o srodku i polowie szerokosci w pikselach; ujemna szerokosc: od dolu.
    fn pierce(&mut self, first: usize, [x, y]: V2, half: f32) {
        for s in self.p.shapes[first..].iter_mut().filter(|s| s.geo[0] == 0.0 || s.geo[0] == 9.0) {
            (s.alt[2], s.alt[3], s.mat[3]) = (half, -(y + 1.0e5), x);
        }
    }
    /// Morze za urzadzeniami, od dna do lustra `y`.
    fn soak(&mut self, b: [f32; 4], r: f32, y: f32) {
        let Some(w) = self.sunk() else { return };
        let col = tint(&w, self.real());
        let y = self.at([0.0, y])[1];
        self.block(b, r, 0.0, 0.0, alpha(col, 0.93), [SEA, 0.0, stir(&w), 0.0], [y, 0.0]);
    }
    /// Zalana czesc kadluba miedzy grodziami.
    pub(super) fn swamp(&mut self) {
        let Some(w) = self.sunk() else { return };
        let first = self.p.shapes.len();
        self.soak(w.hull, 0.0, w.sea());
        self.chew(first, 1.0);
        if let Some((b, y)) = self.salvo().and_then(|s| hold(&s)) {
            let first = self.p.shapes.len();
            self.soak(b, 0.0, y);
            self.rend(first);
        }
    }

    /// Blacha odgieta przez wybuch: poszarpany plat od `root`, ktory zwija sie na zewnatrz. `lean` to kierunek od pionu, `curl` jego zmiana ku koncowi.
    #[allow(clippy::too_many_arguments)]
    fn flap(&mut self, root: V2, wide: f32, long: f32, lean: f32, curl: f32, seed: usize, col: Col) {
        const N: usize = 7;
        let (mut c, mut last) = (root, None::<(V2, V2)>);
        for n in 0..=N {
            let s = n as f32 / N as f32;
            let a = lean + curl * s * s;
            // Brzegi nierowne, a koniec waski.
            let own = |k: usize| wide * 0.5 * (1.0 - 0.55 * s * s) * (0.80 + 0.40 * rough(seed * 31 + n * 7 + k));
            let (dx, dy) = (a.cos(), a.sin());
            let (l, r) = ([c[0] - dx * own(0), c[1] - dy * own(0)], [c[0] + dx * own(3), c[1] + dy * own(3)]);
            if let Some((l0, r0)) = last {
                // Im bardziej blacha sie zwija, tym wiecej widac jej ciemnego spodu.
                let lit = (0.62 + 0.50 * (a * 1.15 - 0.35 * lean.signum()).cos()).clamp(0.30, 1.12);
                let shade = blend(hex(0x0A0F14), col, lit.min(1.0));
                self.wedge(l0, r0, r, shade);
                self.wedge(l0, r, l, shade);
            }
            last = Some((l, r));
            let step = long / N as f32 * (0.85 + 0.3 * rough(seed * 17 + n));
            c = [c[0] + a.sin() * step, c[1] - a.cos() * step];
        }
        // Zeby na koncu.
        if let Some((l, r)) = last {
            let a = lean + curl;
            for n in 0..3 {
                let at = |k: f32| [l[0] + (r[0] - l[0]) * k, l[1] + (r[1] - l[1]) * k];
                let (p, q, m) = (at(n as f32 / 3.0), at((n + 1) as f32 / 3.0), at((n as f32 + 0.3 + 0.4 * rough(seed + n)) / 3.0));
                let tip = long * (0.07 + 0.13 * rough(seed * 5 + n));
                self.wedge(p, q, [m[0] + a.sin() * tip, m[1] - a.cos() * tip], blend(hex(0x0A0F14), col, 0.5));
            }
        }
    }
    /// Przekroj blachy: gruby pasek od `at`, ktory zagina sie i cienieje.
    fn strip(&mut self, at: V2, w: f32, long: f32, lean: f32, curl: f32, col: Col) {
        let mat = if self.real() { [STEEL, 1.0, 0.6, 0.0] } else { [0.0; 4] };
        let mut c = at;
        for n in 0..8 {
            let s = n as f32 / 8.0;
            let a = lean + curl * s.powf(1.4);
            let q = [c[0] + a.sin() * long / 8.0, c[1] - a.cos() * long / 8.0];
            let over = [q[0] + a.sin() * 1.5, q[1] - a.cos() * 1.5];
            self.bar(c, over, w * (1.0 - 0.5 * s * s), blend(col, hex(0x14181C), 0.35 * s), mat);
            c = q;
        }
    }
    /// Odgiete poszycie wokol wyrwy: z tylu platy blachy i polamane zebra, z przodu przeciete brzegi i zwisajace kable.
    pub(super) fn flaps(&mut self, front: bool) {
        if self.look != Look::Edit { self.fracture(front) }
        let Some(w) = self.sunk().filter(|w| self.look != Look::Edit && (w.blown || w.burnt)) else { return };
        let (k, y, real) = ((w.hull[3] - w.hull[1]) / 720.0, w.skin(), self.real());
        let (out, dark) = if real { (hex(0x6E7F8A), hex(0x3A464F)) } else { (hex(0x6A80AE), hex(0x3A4C70)) };
        if !w.blown {
            // Stop wypalil otwor od srodka: brzeg wywija sie w dol i zwisaja z niego sople stali.
            if !front { return }
            for (n, s) in [(0, -1.0), (1, 1.0), (2, -0.72), (3, 0.66)] {
                let at = [w.mid + s * w.half * 0.94, y - 9.0 * k];
                self.strip(at, 13.0 * k, (22.0 + 26.0 * rough(n + 5)) * k, std::f32::consts::PI - 0.35 * s, 0.3 * s, self.steel());
            }
            return;
        }
        // Blachy odginaja sie w ulamku sekundy.
        let s = (w.age / 0.22).min(1.0);
        let open = s * (2.0 - s);
        if !front {
            for (n, u) in [-0.62f32, -0.35, -0.06, 0.24, 0.50, 0.74].into_iter().enumerate() {
                // Zebra kadluba urwane na brzegu wyrwy.
                let rim = y + 0.86 * w.half * (1.0 - u * u).sqrt();
                let at = [w.mid + u * w.half, rim + 26.0 * k];
                self.strip(at, 11.0 * k, (70.0 + 90.0 * rough(n + 60)) * k, 0.25 * u * open, (0.5 + 1.1 * rough(n + 70)) * u.signum() * open, dark);
            }
            for (n, (u, wide, long)) in [(-0.96f32, 150.0, 215.0), (-0.70, 120.0, 150.0), (0.70, 130.0, 175.0), (0.97, 160.0, 240.0)].into_iter().enumerate() {
                let at = [w.mid + u * w.half, y + 34.0 * k];
                self.flap(at, wide * k, long * k * (0.4 + 0.6 * open), (0.55 * u + 0.15 * u.signum()) * open, (0.75 + 0.5 * rough(n + 40)) * u.signum() * open, n + 3, blend(out, dark, 0.45));
            }
            return;
        }
        for (n, u) in [(0, -1.0f32), (1, 1.0)] {
            let at = [w.mid + u * w.half * 0.97, y + 9.0 * k];
            self.flap([at[0] + 26.0 * u * k, at[1] + 4.0 * k], 86.0 * k, 128.0 * k * (0.4 + 0.6 * open), 0.62 * u * open, 1.25 * u * open, n + 11, out);
            self.strip(at, 18.0 * k, 150.0 * k, (std::f32::consts::FRAC_PI_2 * (1.0 - open) + 0.42 * open) * u, 1.35 * u * open, self.steel());
            // Kable i rurki kolysza sie w wodzie.
            for c in 0..3 {
                let m = n * 3 + c;
                let mut q = [at[0] - u * (8.0 + 24.0 * c as f32) * k, at[1] + (16.0 + 20.0 * c as f32) * k];
                let long = (60.0 + 80.0 * rough(m + 90)) * k / 6.0;
                for v in 0..6 {
                    let a = 0.32 * (self.time * (0.7 + 0.3 * rough(m)) + 0.55 * v as f32 + 2.0 * m as f32).sin() * (v as f32 + 1.0) / 6.0 - 0.18 * u * (5 - v) as f32 / 5.0;
                    let next = [q[0] + long * a.sin(), q[1] + long * a.cos()];
                    self.bar(q, next, (if c == 1 { 6.0 } else { 3.4 }) * k, [hex(0x7A3B22), hex(0x59636E), hex(0x2B3138)][c], if real { BEHIND } else { [0.0; 4] });
                    q = next;
                }
            }
        }
    }

    /// Oslona reaktora na okrecie, ktory nabiera wody. Po wybuchu nie ma stropu.
    pub(super) fn torn_shield(&mut self, i: &Item) {
        let Some((w, (p, _))) = self.sunk().zip(self.run) else { return };
        let (b, thick, real) = (i.bounds(), 16.0, self.real());
        let inner = [b[0] + thick, b[1] + thick, b[2] - thick, b[3] - thick];
        let first = self.p.shapes.len();
        let (col, mat) = if real { ([1.0; 4], [HOLLOW, 1.0, 0.0, 0.0]) } else { (hex(0x0E1C39), [0.0; 4]) };
        self.block(inner, 24.0, 0.0, 0.0, col, mat, [0.0; 2]);
        // Wody bylo troche juz przedtem.
        self.soak(inner, 24.0, w.sea().min(crate::flow::pond(i, self.plan, p)));
        self.wall(b, 40.0, thick, true);
        if w.blown {
            self.chew(first, 0.80);
            let s = (w.age / 0.22).min(1.0);
            for u in [-1.0f32, 1.0] {
                let x = (w.mid + u * w.half * 0.74).max(b[0] + 20.0).min(b[2] - 20.0);
                self.strip([x, b[1] + 8.0], thick, 92.0 * s, 0.9 * u, 0.9 * u, if real { hex(0x8A8A84) } else { hex(0x7587A8) });
                self.strip([x - u * 14.0, b[1] + 15.0], 5.0, 60.0 * s, 0.35 * u, 1.3 * u, self.steel());
            }
        } else if w.burnt {
            // Stop przeszedl najpierw przez dno oslony.
            let q = self.at([w.mid, b[3]]);
            self.pierce(first, q, -1.35 * w.half * self.zoom);
        }
    }
    /// Zbiornik bez pokrywy: resztka wody, a potem morze.
    pub(super) fn open_vessel(&mut self, i: &Item, r: f32) {
        self.torn_vessel(i, r);
        let Some((w, (p, _))) = self.sunk().zip(self.run) else { return };
        let b = i.bounds();
        let (inner, top) = ([b[0] + 11.0, b[1] + 11.0, b[2] - 11.0, b[3] - 11.0], self.torn(i));
        let first = self.p.shapes.len();
        self.soak(inner, r - 11.0, surface(self.plan, i, p).max(top + 30.0).min(w.sea()));
        for s in &mut self.p.shapes[first..] { s.geo[3] = self.org[1] + top * self.zoom }
    }
    /// Co zostalo z rdzenia: pogiete kasety i bryly stopu. Zar gasnie, gdy zaleje je morze.
    pub(super) fn scrap(&mut self, i: &Item) {
        let Some((w, (p, _))) = self.sunk().zip(self.run) else { return };
        let Some(o) = self.plan.items.iter().find(|h| h.kind == Vessel && h.holds(i.center())) else { return };
        let (real, time) = (self.real(), self.time);
        let (x0, x1, foot) = (o.bounds()[0] + 24.0, o.bounds()[2] - 24.0, o.bounds()[3] - 15.0);
        let heat = heat(p, &w);
        let n = 9;
        for k in 0..n {
            let (u, q) = ((k as f32 + 0.5) / n as f32, rough(k * 7 + 3));
            let (x, long) = (x0 + (x1 - x0) * u, i.size[1] * (0.45 + 0.75 * q));
            let a = 1.1 * (rough(k * 13 + 1) - 0.5) + 0.5 * (u - 0.5);
            let base = [x, foot - 14.0];
            let tip = [(x + long * a.sin()).clamp(x0 - 4.0, x1 + 4.0), base[1] - long * a.cos()];
            self.bar(base, tip, 7.5, if real { hex(0x7E8A94) } else { hex(0x8EA5CC) }, if real { BEHIND } else { [0.0; 4] });
            // Rozgrzany dolny koniec kasety.
            let mid = [base[0] + 0.55 * (tip[0] - base[0]), base[1] + 0.55 * (tip[1] - base[1])];
            self.ingot(base, mid, 6.0, heat * (0.55 + 0.45 * q));
        }
        let wide = x1 - x0;
        for k in 0..16 {
            let (row, q) = (k / 6, rough(k * 11 + 40));
            let x = x0 + wide * (0.10 + 0.80 * ((k % 6) as f32 + 0.4 + 0.5 * q) / 6.0);
            let c = [x + (0.5 * (x0 + x1) - x) * 0.25 * row as f32, foot - 6.0 - 13.0 * row as f32 - 4.0 * q - 16.0 * ((x - 0.5 * (x0 + x1)) / wide).powi(2)];
            let (half, a) = (7.0 + 5.0 * q, 1.6 * (rough(k * 3 + 80) - 0.5));
            let d = [half * a.cos(), half * a.sin()];
            let pulse = 0.82 + 0.18 * (time * (1.0 + 1.5 * q) + 6.0 * rough(k)).sin();
            self.bar([c[0] - d[0] * 1.15, c[1] - d[1] * 1.15], [c[0] + d[0] * 1.15, c[1] + d[1] * 1.15], 17.0, if real { hex(0x2B2F35) } else { hex(0x46557A) }, if real { BEHIND } else { [0.0; 4] });
            self.ingot([c[0] - d[0], c[1] - d[1]], [c[0] + d[0], c[1] + d[1]], 12.0, heat * pulse * (0.65 + 0.35 * rough(k + 9)));
        }
        if !real && heat > 0.03 { self.glow([0.5 * (x0 + x1), foot - 20.0], wide * 1.3, alpha(hex(0xFF6A1A), 0.6 * heat)) }
    }
    /// Kawalek stopu: swieci tym jasniej, im wieksze `k`, a zimny jest prawie czarny.
    fn ingot(&mut self, a: V2, b: V2, w: f32, k: f32) {
        let k = k.clamp(0.0, 1.0);
        let col = if k < 0.5 { blend(hex(0x30261F), hex(0xE8501C), k / 0.5) } else { blend(hex(0xE8501C), hex(0xFFD98A), (k - 0.5) / 0.5) };
        self.bar(a, b, w, col, if self.real() && k > 0.04 { [LAMP, 3.2 * k * k, 0.0, 0.0] } else if self.real() { BEHIND } else { [0.0; 4] });
    }

    /// Woda przed urzadzeniami, strumienie z wyrwy i banka pary po wybuchu.
    pub fn drowned(&mut self) {
        let Some(w) = self.sunk().filter(|_| self.look != Look::Edit) else { return };
        let salvo = self.salvo();
        let (h, real) = (w.hull, self.real());
        let k = (h[3] - h[1]) / 720.0;
        let sea = w.sea();
        let tint = tint(&w, real);
        let pour = smooth(0.35, 1.0, w.age) * (1.0 - smooth(0.88, 1.0, w.flood));
        let foam = if real { hex(0x4C9DAE) } else { hex(0x5AA6EE) };
        if pour > 0.01 {
            if w.blown {
                for (u, wide, much) in [(-0.74f32, 110.0, 1.0), (0.77, 135.0, 1.0), (-0.42, 60.0, 0.75), (0.40, 78.0, 0.7)] {
                    let x = w.mid + u * w.half;
                    let top = w.skin() + 0.80 * w.half * (1.0 - u * u).sqrt() - 26.0 * k;
                    if sea > top + 8.0 { self.slab([x - wide * k / 2.0, top, x + wide * k / 2.0, sea + 34.0 * k], 0.0, foam, [CASCADE, 1.0, pour * much, 0.0]) }
                }
            } else if !w.burnt {
                // Przez rozbita grodz od strony rakiet.
                for (x, wide, top) in [(70.0, 170.0, 60.0), (190.0, 120.0, 190.0)] {
                    let (x, top) = (h[0] + x * k, h[1] + top * k);
                    if sea > top + 8.0 { self.slab([x - wide * k / 2.0, top, x + wide * k / 2.0, sea + 34.0 * k], 0.0, foam, [CASCADE, 1.0, pour, 0.0]) }
                }
            } else {
                // Od dolu morze tryska pod cisnieniem.
                let top = (sea - 250.0 * k * (1.0 - w.flood)).max(h[1]);
                self.slab([w.mid - 1.2 * w.half, top, w.mid + 1.2 * w.half, h[3] + PLATE], 0.0, foam, [CASCADE, -1.0, 0.95 * pour, 0.0]);
            }
        }
        let first = self.p.shapes.len();
        let y = self.at([0.0, sea])[1];
        let over = |w: &Wreck| alpha(tint, if real { 0.40 } else { 0.46 } + 0.10 * w.dive);
        self.block(h, 0.0, 0.0, 0.0, over(&w), [SEA, 1.0, stir(&w), 0.0], [y, 0.0]);
        self.chew(first, 1.0);
        if let Some((b, y)) = salvo.as_ref().and_then(hold) {
            let (first, y) = (self.p.shapes.len(), self.at([0.0, y])[1]);
            self.block(b, 0.0, 0.0, 0.0, over(&w), [SEA, 1.0, 1.0 - smooth(2.0, 5.0, salvo.map_or(0.0, |s| s.age)), 0.0], [y, 0.0]);
            self.rend(first);
        }
        if let Some((c, r, a)) = w.bubble() {
            let e = 1.24 * r;
            let q = r * self.zoom;
            let low = self.at([0.0, w.skin() + 30.0 * k])[1];
            self.block([c[0] - e, c[1] - e, c[0] + e, c[1] + e], 0.0, 0.0, 0.0, [1.0, 1.0, 1.0, a], [BUBBLE, w.age, q, (-w.age * 4.2).exp()], [low, 1.5 * w.half * self.zoom]);
        }
        if let Some(s) = salvo {
            // Najpierw z kazdej wyrzutni bije wlasny pecherz, a potem zlewaja sie w jedna kule.
            for n in 0..TUBES {
                let t = s.since(n);
                if !(0.0..1.0).contains(&t) { continue }
                let r = 330.0 * k * (1.0 - (1.0 - t / 1.0).powi(3));
                let (c, e) = ([s.tube(n), h[1] - (60.0 + 420.0 * t) * k], 1.24 * r);
                self.slab([c[0] - e, c[1] - e, c[0] + e, c[1] + e], 0.0, [1.0, 1.0, 1.0, 1.0 - smooth(0.6, 1.0, t)], [BUBBLE, t + 0.37 * n as f32, r * self.zoom, (-2.4 * t).exp()]);
            }
            if let Some((c, r, a)) = s.ball() {
                let r = if self.small() { 0.45 * r } else { r };
                let e = 1.24 * r;
                self.slab([c[0] - e, c[1] - e, c[0] + e, c[1] + e], 0.0, [1.0, 1.0, 1.0, a], [BUBBLE, 0.7 * s.age, r * self.zoom, (1.12 * (-1.25 * s.age).exp()).max(0.42 * smooth(1.55, 1.95, s.age) * smooth(2.7, 2.0, s.age))]);
            }
        }
        if real || self.small() { return }
        if w.blown { self.shock([w.mid, w.skin()], w.age, 1.0, k) }
        if let Some(s) = salvo.filter(|s| s.age > 0.0) {
            self.shock([s.tube(1), h[1]], s.age, 2.6, k);
            self.shock([s.mid(), h[1] + 360.0 * k], s.age - 1.9, 2.0, k);
        }
    }
    /// Fala cisnienia na schemacie; w widoku realistycznym ugina sie od niej caly obraz.
    fn shock(&mut self, at: V2, age: f32, size: f32, k: f32) {
        for (from, much) in [(0.0, 0.85), (0.62, 0.45)] {
            let t = age - from;
            if !(0.0..1.8).contains(&t) { continue }
            let c = self.at(at);
            let r = (60.0 + 2300.0 * size * (1.0 - (-1.5 * t).exp())) * k * self.zoom;
            self.p.push(Shape { ab: [c[0], c[1], c[0], c[1]], geo: [7.0, r, (26.0 * size * (1.0 - 0.6 * t)).max(4.0) * k * self.zoom, 0.0], col: alpha(hex(0xD8F4FF), much * (-2.6 * t).exp()), ..Default::default() });
        }
    }

    /// Wyrzutnie, w ktorych cos sie dzieje: pozar w pierwszej, a po wybuchu rozdarte rury i resztki rakiet.
    pub(super) fn silos(&mut self) -> bool {
        let Some(s) = self.salvo().filter(|_| self.look != Look::Edit) else { return false };
        for n in (0..TUBES).rev() {
            let t = s.since(n);
            if t < 0.0 {
                // Uderzenie idzie po kadlubie szybciej niz ogien.
                let hop = if n == 0 { hop(s.fire) } else { 0.0 };
                self.silo(s.hull, s.k, n, 30.0 * hop * s.k);
                if n == 0 { self.kiln(&s, hop) } else if n < 3 {
                    let glare = smooth(1.5, 5.5, s.fire) * [0.0, 0.55, 0.22][n];
                    let (c, k) = (s.tube(n), s.k);
                    self.sear([c + 58.0 * k, s.hull[1] - 90.0 * k, c + 74.0 * k, s.hull[1] + 680.0 * k], glare);
                }
            } else { self.husk(&s, n, t) }
        }
        true
    }
    /// Rozpalona blacha.
    fn sear(&mut self, b: [f32; 4], k: f32) {
        if k < 0.02 { return }
        let col = blend(hex(0xA82408), hex(0xFFB45A), k * k);
        self.slab(b, 0.0, alpha(col, (1.5 * k).min(0.92)), if self.real() { [LAMP, 1.9 * k * k, 0.0, 0.0] } else { [0.0; 4] });
    }
    /// Pozar w wyrzutni: ogien wypelnia rure, sciany sie zarza, a pokrywa podskakuje i wypuszcza blask do morza.
    fn kiln(&mut self, s: &Salvo, hop: f32) {
        let (h, k, c, t) = (s.hull, s.k, s.tube(0), s.fire);
        let y = |d: f32| h[1] + d * k;
        let grow = smooth(0.05, 1.8, t);
        let flick = 0.86 + 0.14 * (self.time * 31.0).sin() * (self.time * 17.3).sin();
        // Rakieta czernieje od dolu.
        self.slab([c - 57.0 * k, y(650.0 - 690.0 * smooth(0.4, 4.5, t)), c + 57.0 * k, y(650.0)], 6.0 * k, alpha(hex(0x120A08), 0.82 * smooth(0.2, 1.5, t)), [0.0; 4]);
        let top = 640.0 - (720.0 * grow + 60.0 * hop).min(690.0);
        self.slab([c - 78.0 * k, y(top), c + 78.0 * k, y(684.0)], 0.0, [1.0; 4], [FLAME, (0.55 + 0.75 * grow) * flick, 3.0, 0.0]);
        let glow = smooth(0.6, 5.6, t);
        for u in [-1.0f32, 1.0] { self.sear([c + u * 70.0 * k - 5.0 * k, y(-96.0), c + u * 70.0 * k + 5.0 * k, y(690.0)], glow * flick) }
        self.sear([h[0] - 12.0, y(0.0), h[0], y(720.0)], 0.62 * smooth(2.0, 5.8, t));
        if hop > 0.05 {
            // Szpara pod pokrywa.
            let v = 118.0 + 30.0 * hop;
            self.slab([c - 80.0 * k, y(-v + 6.0), c + 80.0 * k, y(-96.0)], 0.0, hex(0xFFF0C8), if self.real() { [LAMP, 6.0 * hop, 0.0, 0.0] } else { [0.0; 4] });
        }
        let e = if self.real() { 0.26 } else { 0.40 };
        self.glow([c, y(560.0 - 260.0 * grow)], (340.0 + 260.0 * grow) * k, alpha(hex(0xFF8A2E), e * grow * flick));
        self.glow([c, y(-120.0)], (220.0 + 330.0 * hop) * k, alpha(hex(0xFFC070), e * grow * (0.35 + 0.65 * hop)));
    }
    /// Wyrzutnia po wybuchu: gora urwana, sciany wywiniete na zewnatrz, w srodku wypalony kikut rakiety.
    fn husk(&mut self, s: &Salvo, n: usize, t: f32) {
        let (h, k, c, real) = (s.hull, s.k, s.tube(n), self.real());
        let y = |d: f32| h[1] + d * k;
        let off = (c - s.mid()).abs();
        if off < 0.8 * s.half() { return }
        let first = self.p.shapes.len();
        // Srodkowe rury wybuch zerwal prawie do dna.
        let near = 1.0 - ((n as f32 - 5.5).abs() / 5.5);
        let top = -40.0 + 330.0 * near * near + 70.0 * rough(n * 9 + 2);
        let b = [c - 74.0 * k, y(-90.0), c + 74.0 * k, y(690.0)];
        let steel = if real { hex(0x59646D) } else { hex(0x6F84AA) };
        self.cavity(b, 8.0 * k);
        // Kikut.
        let long = 90.0 + 210.0 * rough(n * 5 + 1);
        let q = [c - 50.0 * k, y(672.0 - long), c + 50.0 * k, y(672.0)];
        self.slab(q, 5.0 * k, if real { hex(0x4A4640) } else { hex(0x5B6A88) }, if real { BEHIND } else { [0.0; 4] });
        self.slab([q[0], y(672.0 - 0.45 * long), q[2], y(679.0 - 0.45 * long)], 0.0, hex(0x20242A), if real { BEHIND } else { [0.0; 4] });
        self.block(b, 8.0 * k, 9.0 * k, 0.0, steel, if real { [STEEL, 0.0, 1.0, 0.0] } else { [0.0; 4] }, [0.0; 2]);
        for q in &mut self.p.shapes[first..] { q.geo[3] = self.org[1] + y(top) * self.zoom }
        for j in 0..5 {
            // Poszarpany wierzch kikuta.
            let x = q[0] + (10.0 + 20.0 * j as f32) * k;
            if 672.0 - long < top { break }
            self.wedge([x - 11.0 * k, q[1] + 2.0 * k], [x + 11.0 * k, q[1] + 2.0 * k], [x + 12.0 * (rough(j + n) - 0.5) * k, q[1] - (12.0 + 34.0 * rough(j * 3 + n * 7)) * k], if real { hex(0x35332F) } else { hex(0x4A5876) });
        }
        // Paliwo dopala sie jeszcze chwile.
        let heat = (1.0 - t / (9.0 + 9.0 * rough(n + 33))).max(0.0) * smooth(0.0, 0.4, t);
        if heat > 0.02 {
            self.slab([c - 48.0 * k, y(672.0 - long - 170.0 * heat), c + 48.0 * k, y(690.0 - long)], 0.0, [1.0; 4], [FLAME, (0.35 + 0.65 * heat) * (0.9 + 0.1 * (self.time * 23.0 + n as f32).sin()), 7.0 + 3.0 * n as f32, 0.0]);
            self.sear([q[0], q[1], q[2], q[1] + 18.0 * k], heat);
            self.glow([c, q[1]], 260.0 * k, alpha(hex(0xFF8A2E), 0.42 * heat));
        }
        let s0 = (t / 0.25).min(1.0);
        for u in [-1.0f32, 1.0] {
            if off + 69.0 * u * (c - s.mid()).signum() * k < s.half() + 40.0 * k { continue }
            let long = (70.0 + 110.0 * rough(n * 3 + (u > 0.0) as usize)) * k * s0;
            self.strip([c + u * 69.0 * k, y(top + 6.0)], 11.0 * k, long, 0.25 * u, (0.8 + 1.1 * rough(n + 12)) * u, steel);
        }
    }
    /// Brzegi przelomu: blachy grzbietu wygiete w gore, dna w dol, a miedzy nimi urwane poklady, rury i kable.
    fn fracture(&mut self, front: bool) {
        let Some(s) = self.salvo().filter(|s| s.half() > 0.0) else { return };
        let (h, k, real) = (s.hull, s.k, self.real());
        let (out, dark) = if real { (hex(0x6E7F8A), hex(0x3A464F)) } else { (hex(0x6A80AE), hex(0x3A4C70)) };
        let open = smooth(0.3, 1.1, s.age);
        for u in [-1.0f32, 1.0] {
            let m = if u > 0.0 { 0 } else { 40 };
            if !front {
                // Zebra, poklady i rury urwane w roznych miejscach.
                for (n, v) in [0.10f32, 0.20, 0.31, 0.43, 0.55, 0.66, 0.78, 0.90].into_iter().enumerate() {
                    let at = [s.edge(u, v) + 34.0 * u * k, h[1] + 720.0 * v * k];
                    let long = (90.0 + 190.0 * rough(n * 3 + m)) * k * open;
                    let droop = (0.35 + 1.0 * rough(n + m + 8)) * if v < 0.35 { -0.6 } else { 1.0 };
                    self.strip(at, (7.0 + 11.0 * rough(n * 7 + m)) * k, long, -u * 1.45, -u * droop, if n % 3 == 1 { hex(if real { 0x7A4A2E } else { 0x8A6A8A }) } else { dark });
                }
                for (n, (v, wide, long, lean, curl)) in [(0.02f32, 190.0, 250.0, 0.30, 0.95), (0.99, 170.0, 190.0, 2.65, -0.75)].into_iter().enumerate() {
                    let at = [s.edge(u, v) + 60.0 * u * k, h[1] + 720.0 * v * k];
                    self.flap(at, wide * k, long * k * open, lean * u, curl * u, n + m + 21, blend(out, dark, 0.4));
                }
            } else {
                for (n, (v, wide, long, lean, curl)) in [(0.0f32, 110.0, 200.0, 0.10, 1.35), (1.0, 100.0, 150.0, 2.9, -1.0)].into_iter().enumerate() {
                    let at = [s.edge(u, v) + 40.0 * u * k, h[1] + (720.0 * v + if n == 0 { -6.0 } else { 6.0 }) * k];
                    self.flap(at, wide * k, long * k * open, lean * u, curl * u, n + m + 31, out);
                    self.strip(at, 18.0 * k, 170.0 * k * open, if n == 0 { -0.5 * u } else { -2.3 * u }, if n == 0 { 1.6 * u } else { -1.3 * u }, self.steel());
                }
                for c in 0..4 {
                    // Kable zwisaja z urwanych pokladow.
                    let v = 0.16 + 0.2 * c as f32;
                    let mut q = [s.edge(u, v) - 10.0 * u * k, h[1] + 720.0 * v * k];
                    let long = (110.0 + 120.0 * rough(c + m)) * k * open / 6.0;
                    for j in 0..6 {
                        let a = 0.30 * (self.time * (0.6 + 0.3 * rough(c + m)) + 0.5 * j as f32 + 2.0 * c as f32).sin() * (j as f32 + 1.0) / 6.0 - 0.7 * u * (5 - j) as f32 / 5.0;
                        let next = [q[0] + long * a.sin(), q[1] + long * a.cos()];
                        self.bar(q, next, 4.5 * k, [hex(0x7A3B22), hex(0x59636E), hex(0x2B3138)][c % 3], if real { BEHIND } else { [0.0; 4] });
                        q = next;
                    }
                }
            }
        }
    }

    /// Dno i drobiny w morzu za okretem na schemacie i na malym rysunku, tylko w prostokacie `f` ekranu.
    pub fn abyss(&mut self, f: [f32; 4]) {
        let Some(w) = self.sunk() else { return };
        let (low, high) = (f[1] + f[3], f[1]);
        let k = (w.hull[3] - w.hull[1]) / 720.0;
        // Male jasne punkty uciekaja w gore, wiec widac, ze okret opada.
        for n in 0..70 {
            let deep = 0.35 + 0.65 * rough(n + 300);
            let (x, y) = (f[0] + f[2] * rough(n * 3 + 1), high + (f[3] * rough(n * 5 + 2) - w.fall * self.zoom * deep).rem_euclid(f[3]));
            let s = (1.5 + 2.5 * deep) * self.ui;
            self.p.rect(x, y, s, s, 0.0, alpha(hex(0x8FC4D8), 0.30 * deep));
        }
        self.sand(&w, f, low, 0.0, hex(0x3C5A62), hex(0x1D3640), k);
    }
    /// Piach w kolumnach od linii dna, przesunietej o `down`, do dolu pola.
    #[allow(clippy::too_many_arguments)]
    fn sand(&mut self, w: &Wreck, f: [f32; 4], low: f32, down: f32, crest: Col, body: Col, k: f32) {
        let sail = self.run.map_or(0.0, |r| r.1.sail);
        let step = (5.0 * self.ui).max(f[2] / 320.0).ceil();
        // Sasiednie kolumny o tej samej wysokosci to jeden prostokat: mniej ksztaltow i brak szwow.
        let mut flat: Option<(f32, f32)> = None;
        for n in 0..=(f[2] / step).ceil() as usize {
            let sx = (f[0].floor() + n as f32 * step).min(f[0] + f[2]);
            let x = (sx - self.org[0]) / self.zoom;
            let q = (x - sail) / k;
            let y = w.bed(x) + k * (down - 9.0 * (q * 0.0063 + down).sin() - 5.0 * (q * 0.019 + 1.7 * down).sin());
            let y = ((self.org[1] + y * self.zoom) / step).round() * step;
            if let Some((from, y)) = flat.filter(|q| q.1 != y || sx >= f[0] + f[2]) {
                let top = y.max(f[1]);
                if top < low { self.p.rect(from, top, sx - from, low - top, 0.0, body) }
                if y > f[1] && y < low { self.p.rect(from, y, sx - from, (0.8 * step).min(low - y), 0.0, crest) }
                flat = None;
            }
            if sx >= f[0] + f[2] { break }
            if flat.is_none() { flat = Some((sx, y)) }
        }
        // Kamienie i zmarszczki piachu; mijaja razem z dnem.
        if down == 0.0 { return }
        for n in 0..150 {
            let q = rough(n * 3 + 500);
            let px = f[0] + (self.org[0] - f[0] + rough(n * 7 + 510) * f[2] + sail * self.zoom).rem_euclid(f[2]);
            let py = self.org[1] + w.bed((px - self.org[0]) / self.zoom) * self.zoom + (0.03 + 0.55 * q * q) * f[3];
            let long = (5.0 + 26.0 * rough(n * 5 + 520) * (0.4 + q)) * self.ui;
            if px + long > f[0] + f[2] || py > low - 4.0 * self.ui || py < f[1] { continue }
            self.p.rect(px, py, long, (2.0 + 2.0 * q) * self.ui, 0.0, if n % 4 == 0 { alpha(crest, 0.55) } else { alpha(hex(0x0C1E28), 0.35) });
        }
    }
    /// Piach przed stepka: wrak lezy w nim, a nie na nim.
    pub fn mire(&mut self, f: [f32; 4]) {
        let Some(w) = self.sunk() else { return };
        let k = (w.hull[3] - w.hull[1]) / 720.0;
        self.sand(&w, f, f[1] + f[3], 20.0, hex(0x4A6A70), hex(0x24414A), k);
    }
    /// Podzialka glebokosci przy prawym brzegu pola.
    pub fn soundings(&mut self, f: [f32; 4]) {
        let Some((w, (p, _))) = self.sunk().zip(self.run) else { return };
        let (now, px) = (p.depth as f32, 16.0 * self.ui);
        let step = if self.zoom * (w.hull[3] - w.hull[1]) > 0.12 * f[3] { 10 } else { 50 };
        let hull = [self.at([0.0, w.hull[1]])[1] - 120.0 * self.zoom - px, self.at([0.0, w.hull[3]])[1] + 50.0 * self.zoom + px];
        let right = f[0] + f[2] - 14.0 * self.ui;
        for d in (0..=300).step_by(step) {
            let y = self.at([0.0, w.mark(now, d as f32)])[1];
            if y < f[1] + 130.0 * self.ui || y > f[1] + f[3] - 110.0 * self.ui || y > hull[0] && y < hull[1] { continue }
            let t = format!("{d} m");
            let wide = self.p.width(&t, px, Weight::Medium);
            self.p.rect(right - 26.0 * self.ui, y - 1.0, 26.0 * self.ui, 2.0 * self.ui, 0.0, alpha(LINE, 0.55));
            self.p.text(right - 34.0 * self.ui - wide, y + 0.35 * px, &t, px, Weight::Medium, alpha(LINE, 0.75));
        }
    }
}

/// Woda w kadlubie: im glebiej lezy okret, tym ciemniejsza.
fn tint(w: &Wreck, real: bool) -> Col {
    if real { blend(hex(0x1F6072), hex(0x0D2C3A), 0.85 * w.dive) } else { blend(hex(0x2C7ACB), hex(0x1C4F8C), w.dive) }
}
/// Zalany przedzial rakiet i lustro wody w nim.
fn hold(s: &Salvo) -> Option<([f32; 4], f32)> {
    let full = smooth(0.7, 3.4, s.age);
    let b = [s.hull[0] - 2790.0 * s.k, s.hull[1], s.hull[0] - 12.0, s.hull[3]];
    (full > 0.0).then_some((b, b[3] - full * (b[3] - b[1] + 40.0 * s.k)))
}
/// Pokrywa wyrzutni podskakuje w przerywanych zrywach, coraz mocniej.
pub fn hop(t: f32) -> f32 {
    let beat = (t * 8.3).sin().max(0.0) * (0.55 + 0.45 * (t * 3.1).sin());
    beat.max(0.0).sqrt() * smooth(0.9, 4.0, t)
}
/// Jak bardzo kotluje sie woda, ktora wpada do przedzialu.
fn stir(w: &Wreck) -> f32 {
    (1.0 - smooth(0.80, 1.0, w.flood)) * smooth(0.1, 0.6, w.age)
}
/// Jak mocno swieci to, co zostalo z rdzenia.
pub fn heat(p: &Plant, w: &Wreck) -> f32 {
    let t = if p.slag > 0.0 { p.slag_t } else { p.core.fuel.iter().copied().fold(p.dry, f64::max) };
    let quench = smooth(0.35, 1.0, w.flood) * smooth(5.0, 24.0, w.age);
    ((t - 550.0) / 1700.0).clamp(0.0, 1.0) as f32 * (1.0 - 0.92 * quench)
}
