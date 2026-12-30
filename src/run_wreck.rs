//! Kadlub okretu peka pod woda: banka pary, babelki, odlamki, ktore woda hamuje, gasnace kawalki rdzenia i mul z dna.

use super::*;
use crate::paint::{alpha, blend, hex, Paint};
use crate::real::Emit;
use crate::wreck::{Salvo, Wreck, TUBES};

#[derive(Clone, Copy, PartialEq)]
enum What {
    Bubble,
    /// Kawalek poszycia i pokrywa zbiornika reaktora.
    Plate,
    Head,
    /// Pokrywa wyrzutni i pusty czlon rakiety.
    Lid,
    Stage,
    /// Bryla paliwa stalego: ma wlasny tlen, wiec pali sie tez pod woda.
    Fuel,
    /// Rozzarzony kawalek rdzenia.
    Ember,
    /// Krople wody, ktora wpada do suchego jeszcze przedzialu.
    Drop,
    Mud,
}
#[derive(Clone, Copy)]
struct Bit {
    what: What,
    p: V2,
    v: V2,
    r: f32,
    age: f32,
    life: f32,
    /// Wlasny los 0..1: obrot, odcien i kolysanie.
    own: f32,
    /// Za kadlubem, w srodku albo na pokladzie.
    place: Place,
}
#[derive(Clone, Copy, PartialEq)]
enum Place { Out, In, Deck }

/// To, co plywa w wodzie wokol wraku.
#[derive(Default)]
pub struct Wake {
    bits: Vec<Bit>,
    seed: u32,
    /// Jak szybko morze ucieka wzgledem okretu w gore i za rufe [jednostki rysunku na sekunde].
    pub rush: f32,
    pub wash: f32,
    /// Obrys calego kadluba oraz srodek i polowa szerokosci przelomu.
    shade: [f32; 4],
    gap: [f32; 2],
}
const MOST: usize = 2600;
/// Dzwieki po kolei: kiedy, co, jak glosno i jak nisko. Woda tlumi wysokie tony, wiec wszystko brzmi nisko.
const HEARD: [(f32, Snd, f32, f32); 12] = [
    (0.0, Snd::Boom, 1.0, 0.42), (0.0, Snd::Boom, 0.6, 0.24), (0.05, Snd::Crack, 0.7, 0.45), (0.62, Snd::Boom, 0.7, 0.33), (1.1, Snd::Debris, 0.55, 0.42), (2.6, Snd::Groan, 0.8, 0.50),
    (9.0, Snd::Groan, 0.5, 0.40), (20.0, Snd::Groan, 0.6, 0.36), (33.0, Snd::Crack, 0.3, 0.40), (34.0, Snd::Groan, 0.55, 0.52), (50.0, Snd::Groan, 0.6, 0.34), (66.0, Snd::Groan, 0.45, 0.45),
];

impl Wake {
    fn roll(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / 16_777_216.0
    }
    fn side(&mut self) -> f32 {
        2.0 * self.roll() - 1.0
    }
    /// Ile sztuk przypada na te klatke.
    fn some(&mut self, rate: f32, dt: f32) -> usize {
        (rate * dt + self.roll()) as usize
    }
    fn add(&mut self, what: What, p: V2, v: V2, r: f32, life: f32) {
        // Piach i babelki ustepuja miejsca odlamkom.
        if self.bits.len() >= MOST && matches!(what, What::Bubble | What::Mud | What::Drop) { return }
        let own = self.roll();
        self.bits.push(Bit { what, p, v, r, age: 0.0, life, own, place: Place::In });
    }
    fn bubble(&mut self, p: V2, v: V2, k: f32) {
        // Duzo malych i kilka wielkich.
        let q = self.roll();
        self.add(What::Bubble, p, v, k * (2.2 + 17.0 * q * q * q), 9.0);
    }

    fn step(&mut self, w: &Wreck, was: &Wreck, salvo: Option<Salvo>, wash: f32, dt: f32, emits: &mut Vec<Emit>) {
        let (h, k, sea, up) = (w.hull, (w.hull[3] - w.hull[1]) / 720.0, w.sea(), w.rush(was, dt));
        (self.rush, self.wash) = (up, wash);
        self.shade = [h[0] - 6000.0 * k, h[1] - PLATE, h[2] + 2755.0 * k, h[3] + PLATE];
        self.gap = salvo.map_or([0.0, 0.0], |s| [s.mid(), if s.half() > 0.0 { 0.75 * s.half() } else { 0.0 }]);
        // Przez te otwory rzeczy przechodza miedzy wnetrzem a morzem: od, do i czy u gory.
        let hole = |x: f32| w.blown && (x - w.mid).abs() < 0.95 * w.half || salvo.is_some_and(|s| (x - s.mid()).abs() < s.half());
        let room = [h[0] + 14.0 * k, h[2] - 14.0 * k];
        let mut trail = vec![];
        for b in &mut self.bits {
            b.age += dt;
            if b.place == Place::Deck { continue }
            let within = b.p[1] > h[1] - 10.0 * k && b.p[1] < h[3];
            let gap = salvo.is_some_and(|s| s.half() > 0.0 && (b.p[0] - s.mid()).abs() < 0.8 * s.half());
            let inside = within && b.p[0] > room[0] && b.p[0] < room[1];
            if !within || gap { if b.place == Place::In { b.place = Place::Out } } else if b.place == Place::Out && inside && hole(b.p[0]) && b.p[1] < h[1] + 40.0 * k { b.place = Place::In }
            let home = b.place == Place::In && inside;
            // W przedziale woda jedzie razem z okretem, na zewnatrz zostaje w miejscu.
            let wet = !home || b.p[1] > sea;
            let drift = if home { [0.0; 2] } else { [wash, -up] };
            let slow = |b: &mut Bit, drag: f32, goal: f32| {
                let q = (-drag * dt).exp();
                b.v = [drift[0] + (b.v[0] - drift[0]) * q, drift[1] + goal + (b.v[1] - drift[1] - goal) * q];
            };
            let fall = |b: &mut Bit| b.v[1] += 700.0 * k * dt;
            let flat = 0.4 + 0.6 * b.own;
            match b.what {
                What::Bubble => {
                    slow(b, 3.2, -(34.0 + 26.0 * b.r.sqrt()) * k);
                    b.v[0] += 180.0 * k * (b.age * (3.0 + 4.0 * b.own) + 40.0 * b.own).cos() * dt;
                    // Coraz wyzej cisnienie jest mniejsze, wiec babel rosnie.
                    b.r *= 1.0 + 0.05 * dt;
                    // Ponad lustrem w przedziale peka, a pod stropem znika.
                    if home && (!wet || b.p[1] < h[1] + 6.0 * k && !hole(b.p[0])) { b.age = b.life }
                }
                What::Plate | What::Head | What::Lid | What::Stage => if wet { slow(b, 3.4 - 1.4 * b.own, 150.0 * flat * k) } else { fall(b) },
                What::Ember => if wet { slow(b, 3.8, (55.0 + 80.0 * b.own) * k) } else { fall(b) },
                // Ped spalin rzuca plonaca bryla.
                What::Fuel => {
                    slow(b, 2.6, (40.0 + 70.0 * b.own) * k);
                    let push = 420.0 * k * (1.0 - b.age / (4.0 + 5.0 * b.own)).max(0.0);
                    let a = 7.0 * b.age * (0.4 + b.own) + 30.0 * b.own;
                    b.v = [b.v[0] + push * a.cos() * dt, b.v[1] + push * a.sin() * dt];
                }
                What::Drop => { b.v[1] += 760.0 * k * dt; if b.p[1] > sea { b.age = b.life } }
                What::Mud => slow(b, 1.1, -5.0 * k),
            }
            b.p = [b.p[0] + b.v[0] * dt, b.p[1] + b.v[1] * dt];
            if matches!(b.what, What::Bubble | What::Drop | What::Mud) { continue }
            if home {
                // Grodzie i podloga przedzialu.
                if b.p[0] < room[0] || b.p[0] > room[1] { b.p[0] = b.p[0].clamp(room[0] + 1.0, room[1] - 1.0); b.v[0] *= -0.3 }
                if b.p[1] > h[3] - 0.5 * b.r.min(20.0 * k) { (b.p[1], b.v) = (h[3] - 0.5 * b.r.min(20.0 * k), [0.0; 2]) }
            } else {
                let floor = w.bed(b.p[0]) - 2.0 * k;
                if b.p[1] > floor { (b.p[1], b.v) = (floor, [if b.place == Place::Out { wash } else { 0.0 }, 0.0]) }
                // Co trzeci odlamek zostaje na pokladzie, a reszta opada obok kadluba.
                let deck = h[1] - PLATE - 0.3 * b.r;
                if b.place == Place::Out && b.own < 0.33 && b.what != What::Fuel && b.v[1] > 0.0 && b.p[1] > deck && b.p[1] < deck + 60.0 * k && b.p[0] > h[0] + 560.0 * k && b.p[0] < h[2] + 700.0 * k && !hole(b.p[0]) {
                    (b.p[1], b.v, b.place) = (deck, [0.0; 2], Place::Deck);
                }
            }
            let hot = match b.what { What::Ember => (1.0 - b.age / 5.0).max(0.0), What::Fuel => 1.6 * (1.0 - b.age / (4.0 + 5.0 * b.own)).max(0.0), _ => 0.25 * (1.0 - b.age / 1.2).max(0.0) };
            if wet && hot > 0.0 { trail.push((b.p, b.v, hot, b.r)) }
        }
        self.bits.retain(|b| b.age < b.life && b.p[1] > h[1] - 6500.0 * k && b.p[0] < h[2] + 9000.0 * k);
        // Za goracym kawalkiem ciagnie sie para, ktora zaraz zamienia sie w babelki.
        for (n, (p, v, hot, r)) in trail.into_iter().enumerate() {
            if self.roll() < 26.0 * hot * dt { self.bubble(p, [v[0] * 0.3, v[1] * 0.3], (0.25 + 0.035 * r / k).min(2.2) * k) }
            if n < 110 { emits.push(Emit { at: p, r: 0.8 * r, what: [0.55 * hot, 0.0, 0.0, 0.5 * hot * hot], v: [v[0] * 0.4, v[1] * 0.4], hold: 0.2, ..Default::default() }) }
        }
    }

    /// Czy to miejsce lezy na tle kadluba.
    fn hides(&self, p: V2) -> bool {
        let b = self.shade;
        let gap = p[0] - self.gap[0];
        p[1] > b[1] && p[1] < b[3] && p[0] > b[0] + 260.0 && p[0] < b[2] - 500.0 && gap.abs() > self.gap[1]
    }
    /// Rysuje to, co miesci sie w prostokacie `f` obrazu.
    pub fn draw(&self, out: &mut Paint, org: V2, zoom: f32, f: [f32; 4], real: bool) {
        for b in &self.bits {
            let (c, r) = ([org[0] + b.p[0] * zoom, org[1] + b.p[1] * zoom], b.r * zoom);
            if c[0] < f[0] || c[1] < f[1] || c[0] > f[0] + f[2] || c[1] > f[1] + f[3] { continue }
            // Za kadlubem nie widac tego, co opada obok niego.
            if b.place == Place::Out && !matches!(b.what, What::Bubble | What::Mud) && self.hides(b.p) { continue }
            let fade = ((1.0 - b.age / b.life) * 4.0).clamp(0.0, 1.0);
            let line = |out: &mut Paint, a: f32, long: f32, w: f32, col, lit: f32| {
                let d = [a.cos() * long * zoom, a.sin() * long * zoom];
                let n = out.shapes.len();
                out.line([c[0] - d[0], c[1] - d[1]], [c[0] + d[0], c[1] + d[1]], (w * zoom).max(1.0), col);
                if real && lit > 0.0 { out.shapes[n].mat = [crate::scene::LAMP, lit, 0.0, 0.0] }
            };
            match b.what {
                What::Bubble => {
                    let (rim, core) = if real { (hex(0xBFEAF0), hex(0x8CCAD8)) } else { (hex(0xCFEBFF), hex(0x7FC0F0)) };
                    if r < 1.7 { let s = (2.0 * r).max(1.2); out.rect(c[0] - 0.5 * s, c[1] - 0.5 * s, s, s, 0.0, alpha(rim, 0.75 * fade)); continue }
                    out.disc(c[0], c[1], r, alpha(core, 0.20 * fade));
                    out.ring(c[0], c[1], r, (0.16 * r).max(1.0), alpha(rim, 0.80 * fade));
                    let s = (0.32 * r).max(1.2);
                    out.rect(c[0] - 0.55 * r, c[1] - 0.55 * r, s, s, 0.4 * s, alpha(hex(0xFFFFFF), 0.95 * fade));
                }
                What::Plate | What::Head | What::Lid | What::Stage => {
                    let still = b.v[1] == 0.0;
                    let turn = if still { 0.5 * (b.own - 0.5) } else { std::f32::consts::TAU * b.own + (b.own - 0.5) * 9.0 * b.age.min(12.0) / (1.0 + 0.10 * b.age) };
                    // Widac ja raz z boku, raz na plask.
                    let flat = if still { 0.28 } else { 0.22 + 0.50 * (b.age * (0.8 + 1.4 * b.own) + 9.0 * b.own).sin().abs() };
                    let tone = if real { blend(hex(0x4A5761), hex(0x93A1AB), b.own) } else { blend(hex(0x5E74A2), hex(0xA9BCDD), b.own) };
                    let hot = (1.0 - b.age / 1.1).max(0.0);
                    // Os kawalka `u` i kierunek w poprzek `n`.
                    let (u, n) = ([turn.cos(), turn.sin()], [turn.sin(), -turn.cos()]);
                    let at = |x: f32, y: f32| [c[0] + (u[0] * x + n[0] * y) * r, c[1] + (u[1] * x + n[1] * y) * r];
                    match b.what {
                        What::Head => {
                            // Kopula z kolnierzem i kikutami napedow pretow.
                            let dark = hex(if real { 0x3E4A54 } else { 0x5E74A2 });
                            for x in [-0.42, -0.14, 0.14, 0.42] { out.line(at(x, 0.5), at(x, 1.22), (0.11 * r).max(1.0), dark) }
                            for j in 0..13 {
                                let y = 0.10 + 0.72 * j as f32 / 12.0;
                                let x = 0.94 * (1.0 - (y / 0.86).powi(2)).max(0.0).sqrt();
                                out.line(at(-x, y), at(x, y), (0.085 * r).max(1.0), blend(tone, hex(0xFFFFFF), 0.30 * y));
                            }
                            out.line(at(-1.08, 0.0), at(1.08, 0.0), (0.20 * r).max(1.0), blend(tone, hex(0x101418), 0.35));
                        }
                        What::Lid => {
                            let bulge = 0.30 + 0.25 * flat;
                            for (y, x, w) in [(0.0, 1.0, bulge), (0.22, 0.86, 0.8 * bulge), (0.40, 0.60, 0.6 * bulge)] { out.line(at(-x, y * bulge * 2.0), at(x, y * bulge * 2.0), (w * r).max(1.0), blend(tone, hex(0xFFFFFF), 0.4 * y)) }
                            if hot > 0.05 { line(out, turn, 0.8 * b.r, 0.2 * b.r, alpha(hex(0xFFB45A), hot), 3.0 * hot) }
                        }
                        What::Stage => {
                            // Pusty czlon rakiety z nadpalonym koncem i dysza.
                            let shell = if real { hex(0xA9ACA4) } else { hex(0xB6C4DC) };
                            out.line(at(1.0, 0.0), at(1.28, 0.0), (0.36 * r).max(1.0), hex(0x2B3138));
                            out.line(at(-1.0, 0.0), at(1.0, 0.0), (0.66 * r).max(1.0), blend(shell, hex(0x1A1A18), 0.25));
                            out.line(at(-0.95, 0.12), at(0.98, 0.12), (0.22 * r).max(1.0), shell);
                            for x in [-0.1, 0.62] { out.line(at(x, -0.33), at(x, 0.33), (0.07 * r).max(1.0), hex(0x3B434A)) }
                            out.line(at(-1.02, -0.3), at(-0.86, 0.28), (0.24 * r).max(1.0), hex(0x161412));
                            if hot > 0.05 { line(out, turn, 0.9 * b.r, 0.25 * b.r, alpha(hex(0xFF9A3A), 0.8 * hot), 2.5 * hot) }
                        }
                        _ => {
                            line(out, turn, b.r, b.r * flat, tone, 0.0);
                            line(out, turn, 0.94 * b.r, 0.20 * b.r * flat, blend(tone, hex(0xFFFFFF), 0.35), 0.0);
                            if hot > 0.05 { line(out, turn, 0.7 * b.r, 0.7 * b.r * flat, alpha(hex(0xFF7A2A), hot), 2.2 * hot) }
                        }
                    }
                }
                What::Fuel => {
                    let k = (1.0 - b.age / (4.0 + 5.0 * b.own)).max(0.0);
                    line(out, 9.0 * b.own, b.r, 1.2 * b.r, if real { hex(0x24211E) } else { hex(0x3A4866) }, 0.0);
                    if k > 0.02 {
                        let q = k.sqrt() * (0.85 + 0.15 * (b.age * 40.0 + 60.0 * b.own).sin());
                        out.glow(c[0], c[1], 5.0 * r + 4.0, alpha(hex(0xFFB060), 0.55 * q));
                        line(out, 9.0 * b.own, 0.9 * b.r, 1.1 * b.r, alpha(blend(hex(0xFF7A20), hex(0xFFF6DC), q), q.min(1.0)), 6.0 * q);
                    }
                }
                What::Ember => {
                    let turn = std::f32::consts::TAU * b.own + (b.own - 0.5) * 7.0 * b.age.min(6.0);
                    let k = (1.0 - b.age / (4.5 + 4.0 * b.own)).max(0.0);
                    line(out, turn, b.r, 1.1 * b.r, if real { hex(0x2A2C30) } else { hex(0x46557A) }, 0.0);
                    if k > 0.03 {
                        if !real { out.glow(c[0], c[1], 3.6 * r, alpha(hex(0xFF7A2A), 0.5 * k)) }
                        line(out, turn, 0.82 * b.r, 0.8 * b.r, alpha(blend(hex(0xC23A14), hex(0xFFD98A), k * k), (1.6 * k).min(1.0)), 4.2 * k * k);
                    }
                }
                What::Drop => {
                    let tail = [c[0] - b.v[0] * 0.022 * zoom, c[1] - b.v[1] * 0.022 * zoom];
                    out.line(tail, c, (b.r * zoom).max(1.0), alpha(if real { hex(0x9AD3E0) } else { hex(0x9CCBFF) }, 0.85));
                }
                What::Mud => if !real {
                    // Klebek z kilku pikseli; w widoku realistycznym mul to gaz.
                    let t = b.age / b.life;
                    let r = b.r * (0.7 + 1.6 * t) * zoom;
                    for n in 0..7 {
                        let (a, d) = (b.own * 977.0 + n as f32 * 2.4, ((b.own * 531.0 + n as f32 * 0.618).fract()).sqrt() * r);
                        let s = (0.55 * r).max(1.5);
                        out.rect(c[0] + a.cos() * d - 0.5 * s, c[1] + a.sin() * d - 0.5 * s, s, s, 0.0, alpha(blend(hex(0x54706E), hex(0x7C9088), (b.own * 7.0).fract()), 0.42 * (1.0 - t)));
                    }
                }
            }
        }
    }
}

impl Run {
    /// Pozar rakiety, wybuchy i tonacy okret, klatka po klatce. Gdy kadlub jest dziurawy, zastepuje to wybuchy i dymy, ktore naleza do elektrowni na ladzie.
    pub(super) fn perils(&mut self, home: &Item, plan: &Plan, dt: f32) -> bool {
        let holed = self.plant.holed > 0.0;
        if !holed && self.plant.fire == 0.0 { return false }
        let Some(old) = Wreck::any(plan, &self.plant, &self.motion) else { return false };
        let mut wake = std::mem::take(&mut self.wake);
        wake.seed ^= self.plant.time.to_bits() as u32;
        if self.plant.fire > 0.0 { self.salvo(&mut wake, plan, dt) }
        if holed { self.drown(&mut wake, home, plan, dt) }
        if let Some(w) = Wreck::any(plan, &self.plant, &self.motion) {
            let k = (w.hull[3] - w.hull[1]) / 720.0;
            let wash = if self.motion.rest > 0.0 { 0.0 } else { 5.0 * k * self.plant.knots as f32 };
            wake.step(&w, &old, Salvo::of(plan, &self.plant, &self.motion), wash, dt, &mut self.fx.emits);
        }
        self.wake = wake;
        if holed { self.fx.step(dt) }
        holed
    }
    fn drown(&mut self, wake: &mut Wake, home: &Item, plan: &Plan, dt: f32) {
        let was = self.motion.sunk;
        self.motion.sunk += dt;
        if self.plant.depth >= crate::plant::DEPTH[1] { self.motion.rest += dt }
        if self.plant.fallen { self.motion.pour += dt }
        let Some(w) = Wreck::of(plan, &self.plant, &self.motion) else { return };
        let (h, sea) = (w.hull, w.sea());
        let k = (h[3] - h[1]) / 720.0;
        let mouth = [w.mid, w.skin()];
        if was == 0.0 {
            self.news = true;
            self.fx.room = None;
            (self.flew, self.blew, self.popped, self.split, self.fell, self.tera) = (true, true, true, true, true, true);
            if w.blown { self.erupt(wake, &w, home) } else if w.burnt {
                self.fx.shake = 0.7;
                self.sounds.push((Snd::Boom, 0.6, 0.5));
                self.sounds.push((Snd::Crack, 0.8, 0.5));
            }
        }
        for (at, s, v, r) in HEARD {
            if at >= was && at < self.motion.sunk && (w.blown || at > 2.0) && w.rest == 0.0 { self.sounds.push((s, v, r)) }
        }
        let gas = |at: V2, r: f32, what: [f32; 4], v: V2, hold: f32, push: f32| Emit { at, r, what, v, hold, push, ..Default::default() };
        // --- banka: rozpycha wode i na koniec rozpada sie na chmure babelkow ---
        if let Some((c, r, fade)) = w.bubble() {
            let first = w.age < 0.30;
            self.fx.emits.push(gas(c, 0.92 * r, [if first { 0.35 } else { 1.15 }, 0.0, 0.0, 1.4 * (-6.0 * w.age).exp()], [0.0, -160.0 * k], 0.12, if first { 0.05 } else { 0.0 }));
            self.fx.emits.push(gas([w.mid, mouth[1] + 40.0 * k], 0.62 * w.half, [1.1, 0.0, 0.0, 1.6 * (-4.0 * w.age).exp()], [0.0, -900.0 * k * fade], 0.5, 0.0));
            for _ in 0..wake.some(if first { 260.0 } else { 520.0 }, dt) {
                let (a, d) = (std::f32::consts::TAU * wake.roll(), wake.roll().sqrt());
                let s = [a.cos(), a.sin()];
                wake.bubble([c[0] + s[0] * r * d, c[1] + s[1] * r * d], [s[0] * 220.0 * k, s[1] * 220.0 * k - 120.0 * k], 1.25 * k);
            }
            self.fx.shake = self.fx.shake.max(0.9 * (1.0 - w.age / 1.8));
        }
        // --- morze wpada do srodka, a powietrze ucieka ---
        let pour = w.flood < 0.985 && w.age > 0.3;
        if pour {
            let force = 1.0 - 0.6 * w.flood;
            let deep = h[3] - sea;
            for u in if !w.blown && !w.burnt { [0.0; 3] } else if w.blown { [-0.72f32, 0.76, 0.3] } else { [-0.4, 0.1, 0.5] } {
                let x = if w.blown || w.burnt { w.mid + (u + 0.12 * wake.side()) * w.half } else { h[0] + (90.0 + 60.0 * wake.side()) * k };
                if !w.burnt {
                    // Strumien wbija babelki gleboko pod lustro.
                    if deep > 14.0 * k { self.fx.emits.push(gas([x, sea + (0.25 * deep).min(90.0 * k)], 44.0 * k, [1.0, 0.0, 0.0, 0.0], [70.0 * u, 260.0 * k], 0.35, 0.0)) }
                } else { self.fx.emits.push(gas([x, h[3] - 12.0 * k], 30.0 * k, [0.8, 0.0, 0.0, 0.0], [120.0 * u, -330.0 * k], 0.45, 0.0)) }
            }
            for _ in 0..wake.some(150.0 * force, dt) {
                let u = wake.side();
                if !w.blown && !w.burnt {
                    let (y, v) = (h[1] + (70.0 + 200.0 * wake.roll()) * k, [(180.0 + 420.0 * wake.roll()) * k, 60.0 * k * u]);
                    if y < sea { wake.add(What::Drop, [h[0] + 20.0 * k, y], v, 3.4 * k, 2.5) }
                } else if w.blown {
                    let y = mouth[1] + 0.8 * w.half * (1.0 - u * u).sqrt() - 30.0 * k;
                    if y < sea { let v = [-u * 150.0 * k + 90.0 * k * wake.side(), (120.0 + 260.0 * wake.roll()) * k]; wake.add(What::Drop, [w.mid + u * w.half, y], v, 3.4 * k, 2.5) }
                } else {
                    let v = [150.0 * k * wake.side(), -(380.0 + 420.0 * wake.roll()) * k * force];
                    wake.add(What::Drop, [w.mid + u * w.half, sea - 4.0], v, 3.4 * k, 2.5);
                }
            }
            for _ in 0..wake.some(60.0, dt) {
                let p = [h[0] + 40.0 * k + (h[2] - h[0] - 80.0 * k) * wake.roll(), sea + (h[3] - sea) * wake.roll()];
                wake.bubble(p, [0.0; 2], 0.6 * k);
            }
        }
        // Najpierw wali slup babli, potem coraz cienszy sznurek, a na dnie juz tylko pojedyncze.
        let leak = if !w.blown && !w.burnt { 0.0 } else if w.rest > 0.0 { 0.05 + 0.25 * (-w.rest / 6.0).exp() } else if w.age > 0.8 { 0.22 + 1.1 * (-w.age / 12.0).exp() } else { 0.0 };
        if leak > 0.0 {
            let gulp = (0.55 + 0.75 * (w.age * 2.1).sin() * (w.age * 0.73 + 1.0).cos()).max(0.05);
            let x = w.mid + 0.55 * w.half * (w.age * 0.9).sin();
            let y = if w.blown { mouth[1] + 30.0 * k } else { mouth[1] - 40.0 * k };
            if w.blown { self.fx.emits.push(gas([x, y], 0.42 * w.half, [(1.3 * leak * gulp).min(1.3), 0.0, 0.0, 0.0], [0.0, -260.0 * k * leak.min(1.0).sqrt()], 0.35 * leak.min(1.0), 0.0)) }
            for _ in 0..wake.some(110.0 * leak * gulp, dt) {
                let p = [x + 0.5 * w.half * wake.side(), y + 20.0 * k * wake.side()];
                let v = [60.0 * k * wake.side(), -120.0 * k * leak];
                wake.bubble(p, v, k);
            }
            // Resztki powietrza uchodza tez ze szczelin w poszyciu.
            for n in 0..5 {
                if w.rest > 25.0 { break }
                let x = h[0] + (-4600.0 + 1530.0 * n as f32 + 130.0 * wake.side()) * k;
                if wake.roll() < 5.0 * dt * (w.age / 8.0).min(1.0) { wake.bubble([x, h[1] - 20.0 * k], [0.0; 2], 0.8 * k) }
            }
        }
        // --- zar w zbiorniku gotuje wode, dopoki nie zgasnie ---
        let heat = crate::scene::heat(&self.plant, &w);
        let bottom = [home.center()[0], home.at[1] + 0.86 * home.size[1]];
        if self.plant.shattered && heat > 0.03 {
            let wet = sea < bottom[1];
            self.fx.emits.push(gas(bottom, 0.34 * home.size[0], [(1.1 * heat).min(0.9), 0.0, 0.0, if wet { 0.10 * heat } else { 0.35 * heat }], [0.0, -170.0], 0.3, 0.0));
            for _ in 0..wake.some(if wet { 70.0 * heat } else { 0.0 }, dt) { let x = bottom[0] + 0.34 * home.size[0] * wake.side(); wake.bubble([x, bottom[1]], [0.0, -90.0], 0.7) }
        }
        if w.burnt {
            let hot = ((self.plant.slag_t - 300.0) / 1500.0).clamp(0.0, 1.0) as f32;
            // Stop wypada przez dziure do morza i gasnie po drodze.
            for _ in 0..wake.some(if w.age < 9.0 { 7.0 * hot.max(0.4) } else { 0.0 }, dt) {
                let (x, r) = (w.mid + 0.7 * w.half * wake.side(), (5.0 + 9.0 * wake.roll()) * k);
                let v = [60.0 * k * wake.side(), 160.0 * k];
                wake.add(What::Ember, [x, h[3] + 24.0 * k], v, r, 1.0e6);
            }
            if hot > 0.0 {
                self.fx.emits.push(gas([w.mid, h[3] - 60.0 * k], 0.9 * w.half, [0.9 * hot, 0.0, 0.0, 0.2 * hot], [0.0, -190.0 * k], 0.3, 0.0));
                for _ in 0..wake.some(60.0 * hot, dt) { let x = w.mid + w.half * wake.side(); wake.bubble([x, h[3] - 40.0 * k], [0.0, -60.0], 0.8 * k) }
            }
        }
        // --- osiadanie: rufa ryje w mule, a potem kladzie sie caly kadlub ---
        let scrape = h[2] + 2780.0 * k;
        if w.rest == 0.0 && w.bed(scrape) < h[3] + PLATE + 24.0 * k { self.silt(wake, scrape, 120.0 * k, 0.5, k, dt) }
        if self.motion.rest > 0.0 && w.rest <= dt * 1.5 {
            self.fx.shake = 0.75;
            self.news = true;
            self.sounds.extend([(Snd::Boom, 0.85, 0.30), (Snd::Debris, 0.5, 0.34), (Snd::Groan, 0.8, 0.40)]);
        }
        if w.rest > 0.0 && w.rest < 4.5 {
            let much = 1.0 - w.rest / 4.5;
            for n in 0..9 {
                // Srodek obrazu tuz przed oczami, a reszta wzdluz calego kadluba.
                let x = if n < 5 { h[0] - 200.0 * k + (h[2] - h[0] + 400.0 * k) * (n as f32 + wake.roll()) / 5.0 } else { h[0] - 5600.0 * k + 9400.0 * k * wake.roll() };
                self.silt(wake, x, 85.0 * k, much, k, dt);
            }
        }
    }
    /// Klab mulu spod stepki.
    fn silt(&mut self, wake: &mut Wake, x: f32, r: f32, much: f32, k: f32, dt: f32) {
        let y = self.plant_floor(k);
        let s = wake.side();
        self.fx.emits.push(Emit { at: [x, y - 0.5 * r], r, what: [0.0, 0.0, 1.1 * much, 0.0], v: [190.0 * k * s, -(60.0 + 130.0 * wake.roll()) * k * much], hold: 0.35, ..Default::default() });
        for _ in 0..wake.some(26.0 * much, dt) {
            let (p, v) = ([x + r * wake.side(), y - 8.0 * k], [170.0 * k * wake.side(), -(30.0 + 120.0 * wake.roll()) * k * much]);
            let q = (26.0 + 34.0 * wake.roll()) * k;
            wake.add(What::Mud, p, v, q, 7.0);
        }
    }
    fn plant_floor(&self, k: f32) -> f32 {
        self.fx.floor + 2.0 + PLATE - 4.0 * k
    }
    /// Pierwsza chwila wybuchu: blysk, uderzenie, blachy, pokrywa zbiornika i kawalki rdzenia.
    fn erupt(&mut self, wake: &mut Wake, w: &Wreck, home: &Item) {
        let k = (w.hull[3] - w.hull[1]) / 720.0;
        let top = [w.mid, w.skin() + 30.0 * k];
        let core = [home.center()[0], home.at[1] + 0.6 * home.size[1]];
        (self.fx.flash, self.fx.shake) = (1.0, 1.5);
        self.fx.burst(Puff::Steam, core, 0.9 * home.size[0], 800.0, 500.0, 0);
        self.fx.burst(Puff::Fire, core, 0.8 * home.size[0], 900.0, 500.0, 0);
        self.fx.burst(Puff::Fire, top, 0.7 * w.half, 900.0, 700.0, 0);
        self.fx.blast = Some((top, 0.0));
        for n in 0..58 {
            let u = wake.side();
            let (a, s) = (u * 1.15, (700.0 + 1500.0 * wake.roll()) * k);
            let big = wake.roll();
            let r = (9.0 + 38.0 * big * big * big) * k;
            wake.add(What::Plate, [top[0] + 0.9 * w.half * u, top[1] - (n % 3) as f32 * 12.0 * k], [a.sin() * s, -a.cos() * s], r, 1.0e6);
        }
        if !self.plant.shattered { return }
        wake.add(What::Head, [core[0], home.at[1]], [1300.0 * k, -2500.0 * k], 0.56 * home.size[0], 1.0e6);
        // Pokrywa zostaje na pokladzie.
        if let Some(b) = wake.bits.last_mut() { b.own = 0.17 }
        for _ in 0..52 {
            let a = 1.0 * wake.side();
            let s = (500.0 + 1700.0 * wake.roll()) * k;
            let r = (4.0 + 8.0 * wake.roll()) * k;
            let x = core[0] + 0.3 * home.size[0] * wake.side();
            wake.add(What::Ember, [x, core[1] - 60.0 * k], [a.sin() * s, -a.cos() * s], r, 1.0e6);
        }
        for _ in 0..26 {
            // Czesc zostaje w przedziale.
            let (a, s, r) = (std::f32::consts::TAU * wake.roll(), (120.0 + 420.0 * wake.roll()) * k, (4.0 + 7.0 * wake.roll()) * k);
            wake.add(What::Ember, [core[0], home.at[1] + 20.0 * k], [a.cos() * s, a.sin() * s - 160.0 * k], r, 1.0e6);
        }
    }
    /// Pozar paliwa w wyrzutni, a potem rakiety wybuchaja jedna po drugiej.
    fn salvo(&mut self, wake: &mut Wake, plan: &Plan, dt: f32) {
        let was = (self.motion.fire, self.motion.blast);
        self.motion.fire += dt;
        if self.plant.blast > 0.0 { self.motion.blast += dt }
        let Some(s) = Salvo::of(plan, &self.plant, &self.motion) else { return };
        let (h, k, c, t) = (s.hull, s.k, s.tube(0), s.fire);
        let y = |d: f32| h[1] + d * k;
        let gas = |at: V2, r: f32, what: [f32; 4], v: V2, hold: f32, push: f32| Emit { at, r, what, v, hold, push, ..Default::default() };
        let near = crate::plant::FUSE as f32 - 1.3;
        if was.0 == 0.0 {
            self.news = true;
            if self.plant.holed == 0.0 { self.cue = Some(false) }
            self.sounds.extend([(Snd::Boom, 0.45, 0.62), (Snd::Crack, 0.6, 0.5)]);
        }
        if was.0 < near && t >= near || was.1 == 0.0 && s.age > 0.0 && was.0 < near { self.cue = Some(true) }
        if s.age == 0.0 {
            let (hop, before) = (crate::scene::hop(t), crate::scene::hop(was.0));
            let grow = (t / 2.0).min(1.0);
            if hop < 0.12 && before >= 0.12 { self.sounds.push((Snd::Crack, 0.10 + 0.05 * t, 0.62)) }
            self.fx.shake = self.fx.shake.max(0.10 + 0.40 * (t / 6.0).powi(2));
            // Spod pokrywy uciekaja spaliny, a w morzu to od razu bable.
            for u in [-1.0f32, 1.0] {
                self.fx.emits.push(gas([c + 84.0 * u * k, y(-128.0)], 46.0 * k, [1.2 * hop, 0.0, 0.0, 0.7 * hop * hop], [300.0 * u * k * hop, -330.0 * k], 0.4 * hop, 0.0));
            }
            for _ in 0..wake.some(150.0 * hop + 16.0 * grow, dt) {
                let u = wake.side().signum();
                let v = [u * (90.0 + 300.0 * wake.roll()) * k * hop, -(60.0 + 240.0 * wake.roll()) * k];
                wake.bubble([c + 86.0 * u * k, y(-130.0)], v, 1.3 * k);
            }
            // W przedziale zbiera sie dym.
            let x = c - (110.0 + 700.0 * wake.roll() * (t / 6.0)) * k;
            self.fx.emits.push(gas([x, y(60.0)], 70.0 * k, [0.0, 0.55 * grow, 0.0, 0.25 * grow], [-90.0 * k, 20.0 * k], 0.1, 0.0));
            self.fx.emits.push(gas([c, y(620.0)], 40.0 * k, [0.2, 0.1, 0.0, 0.9 * grow], [0.0, -900.0 * k], 0.5, 0.0));
            return;
        }
        if was.1 == 0.0 {
            self.news = true;
            (self.fx.flash, self.fx.shake) = (1.0, 2.0);
            self.fx.room = None;
            self.fx.blast = Some(([s.tube(2), y(100.0)], 0.0));
            self.sounds.extend([(Snd::Boom, 1.0, 0.30), (Snd::Boom, 0.9, 0.19), (Snd::Crack, 0.9, 0.36)]);
        }
        let a = s.age;
        for n in 0..TUBES {
            // Kolejna wyrzutnia: pokrywa leci w gore, a za nia blachy, czlony i plonace paliwo.
            let due = 0.085 * n as f32;
            if !(was.1 <= due && a > due) { continue }
            let c = s.tube(n);
            self.fx.shake = self.fx.shake.max(1.7);
            self.fx.flash = self.fx.flash.max(0.45);
            if n % 2 == 1 { self.sounds.push((Snd::Boom, 0.75, 0.34 + 0.05 * wake.roll() * n as f32 / 4.0)) }
            self.fx.burst(Puff::Fire, [c, y(-60.0)], 170.0 * k, 480.0, 1500.0, 0);
            let v = [220.0 * k * wake.side(), -(2300.0 + 2300.0 * wake.roll()) * k];
            wake.add(What::Lid, [c, y(-140.0)], v, 84.0 * k, 1.0e6);
            for _ in 0..11 {
                let (a, v) = (1.35 * wake.side(), (900.0 + 3400.0 * wake.roll()) * k);
                let (big, p) = (wake.roll(), [c + 100.0 * k * wake.side(), y(-60.0 + 300.0 * wake.roll())]);
                wake.add(What::Plate, p, [a.sin() * v, -a.cos() * v], (18.0 + 95.0 * big * big * big) * k, 1.0e6);
            }
            for _ in 0..8 {
                let (a, v) = (1.5 * wake.side(), (900.0 + 3800.0 * wake.roll()) * k);
                let r = (12.0 + 26.0 * wake.roll()) * k;
                wake.add(What::Fuel, [c, y(40.0)], [a.sin() * v, -a.cos() * v], r, 12.0);
            }
            if n % 2 == 0 {
                let v = [1500.0 * k * wake.side(), -(1500.0 + 1700.0 * wake.roll()) * k];
                let r = (130.0 + 60.0 * wake.roll()) * k;
                wake.add(What::Stage, [c, y(60.0)], v, r, 1.0e6);
            }
        }
        let passed = |at: f32| was.1 < at && a >= at;
        // Kula zapada sie pod naporem morza i odbija drugim uderzeniem.
        if passed(1.95) {
            (self.fx.flash, self.fx.shake) = (self.fx.flash.max(0.55), self.fx.shake.max(1.4));
            self.fx.blast = Some(([s.mid(), y(300.0)], 0.0));
            self.sounds.extend([(Snd::Boom, 0.95, 0.22), (Snd::Debris, 0.6, 0.40)]);
        }
        for (at, snd, v, r) in [(3.1, Snd::Groan, 0.9, 0.42), (4.3, Snd::Crack, 0.7, 0.32), (4.6, Snd::Debris, 0.6, 0.34), (7.5, Snd::Groan, 0.8, 0.36), (12.0, Snd::Groan, 0.6, 0.5), (12.4, Snd::Crack, 0.4, 0.3), (24.0, Snd::Groan, 0.7, 0.33)] {
            if passed(at) && s.rest == 0.0 { self.sounds.push((snd, v, r)) }
        }
        if let Some((q, r, fade)) = s.ball() {
            let hot = (-1.3 * a).exp();
            self.fx.emits.push(gas(q, 0.90 * r, [if a < 1.0 { 0.4 } else { 1.2 * fade }, 0.0, 0.0, 1.5 * hot], [0.0, -220.0 * k], 0.14, if a < 1.0 { 0.04 } else { 0.0 }));
            for _ in 0..wake.some(if a < 0.9 { 420.0 } else { 700.0 * fade }, dt) {
                let (a, d) = (std::f32::consts::TAU * wake.roll(), wake.roll().sqrt());
                let u = [a.cos(), a.sin()];
                wake.bubble([q[0] + u[0] * r * d, q[1] + u[1] * r * d], [u[0] * 420.0 * k, u[1] * 420.0 * k - 260.0 * k], 3.6 * k);
            }
        }
        // Potem przedzial wypuszcza resztki gazu: najpierw wieloma slupami, na dnie juz tylko pojedynczymi bablami.
        let leak = if s.rest > 0.0 { 0.04 + 0.2 * (-s.rest / 7.0).exp() } else if a > 1.6 { 0.12 + 1.2 * (-a / 13.0).exp() } else { 0.0 };
        if leak > 0.0 {
            for n in 0..5 {
                let beat = (0.45 + 0.6 * (a * (1.1 + 0.3 * n as f32) + 2.0 * n as f32).sin()).max(0.0);
                let x = [s.edge(1.0, 0.0) + 120.0 * k, s.edge(-1.0, 0.0) - 120.0 * k, s.tube(0), s.tube(11), s.mid()][n];
                let p = [x, y([-20.0, -20.0, -60.0, -60.0, 420.0][n])];
                self.fx.emits.push(gas(p, [150.0, 150.0, 70.0, 70.0, 260.0][n] * k, [(1.5 * leak * beat).min(1.4), 0.0, 0.0, 0.0], [0.0, -330.0 * k * leak.min(1.0).sqrt()], 0.3 * leak.min(1.0), 0.0));
                for _ in 0..wake.some(60.0 * leak * beat, dt) {
                    let q = [p[0] + 130.0 * k * wake.side(), p[1] + 30.0 * k * wake.side()];
                    let v = [90.0 * k * wake.side(), -200.0 * k * leak];
                    wake.bubble(q, v, 2.4 * k);
                }
            }
        }
    }
    /// Pod woda slychac szum wdzierajacego sie morza i babelki, a nie turbine.
    pub(super) fn hush(&mut self) {
        // Paliwo w wyrzutni huczy coraz glosniej.
        if self.motion.fire > 0.0 && self.motion.blast == 0.0 { self.loops[STEAM] = self.loops[STEAM].max(0.10 + 0.55 * (self.motion.fire / 6.0).min(1.0)) }
        if self.plant.holed == 0.0 || self.motion.sunk == 0.0 { return }
        let (t, m) = (self.motion.sunk, (1.0 - self.plant.flood as f32).max(0.0));
        self.loops[STEAM] = 0.55 * m * (t / 0.8).min(1.0);
        self.loops[BOIL] = (0.5 * (-t / 14.0).exp() + 0.10) * (-self.motion.rest / 20.0).exp() + 0.25 * m;
    }
}
