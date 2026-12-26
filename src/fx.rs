//! Czastki tylko do ogladania: para, woda z dziury, ogien, odlamki. Fizyki elektrowni nie zmieniaja.

use crate::fluid::CELL;
use crate::paint::{alpha, hex, Col, Paint, V2};
use crate::real::Emit;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Puff {
    Steam,
    Water,
    Fire,
    Smoke,
    Debris,
    Spark,
}

#[derive(Clone, Copy)]
struct Bit {
    p: V2,
    v: V2,
    age: f32,
    life: f32,
    size: f32,
    kind: Puff,
    caged: bool,
}

#[derive(Default)]
pub struct Fx {
    bits: Vec<Bit>,
    seed: u32,
    /// Blysk i wstrzas, 0..1.
    pub flash: f32,
    pub shake: f32,
    pub floor: f32,
    /// W kosmosie nic nie spada i nic sie nie unosi.
    pub adrift: bool,
    /// Szczelne pomieszczenie: co w nim powstanie, nie wyleci.
    pub room: Option<[f32; 4]>,
    /// Zrodla gazu w tej klatce, dla widoku realistycznego.
    pub emits: Vec<Emit>,
    /// Wyrzuty trwajace ulamek sekundy: zrodlo i ile jeszcze.
    pulses: Vec<(Emit, f32)>,
    /// Ostatni wybuch: miejsce i ile sekund temu.
    pub blast: Option<(V2, f32)>,
}

/// Ile pary, dymu, kurzu i zaru niesie zrodlo.
fn stuff(kind: Puff, d: f32) -> Option<[f32; 4]> {
    match kind {
        Puff::Steam => Some([d, 0.0, 0.0, 0.0]),
        Puff::Fire => Some([0.0, 0.35 * d, 0.0, 1.7 * d]),
        Puff::Smoke => Some([0.0, 0.8 * d, 0.15 * d, 0.0]),
        _ => None,
    }
}

const MOST: usize = 14_000;

impl Fx {
    pub fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / 16_777_216.0
    }
    fn spread(&mut self) -> f32 {
        self.rnd() + self.rnd() - 1.0
    }
    pub fn count(&self) -> usize {
        self.bits.len()
    }

    /// Strumien: `rate` czastek na sekunde.
    #[allow(clippy::too_many_arguments)]
    pub fn jet(&mut self, kind: Puff, p: V2, wide: f32, v: V2, fan: f32, rate: f32, dt: f32) {
        if let Some(what) = stuff(kind, (rate / 110.0).min(1.3)) {
            let (a, b) = (self.spread(), self.spread());
            self.emits.push(Emit { at: [p[0] + a * wide * 0.3, p[1]], r: wide + 6.0, what, v: [v[0] + a * fan, v[1] + b * fan], hold: 0.7, ..Default::default() });
        }
        self.spray(kind, p, wide, v, fan, rate, dt);
    }
    /// Same czastki, bez gazu.
    #[allow(clippy::too_many_arguments)]
    pub fn spray(&mut self, kind: Puff, p: V2, wide: f32, v: V2, fan: f32, rate: f32, dt: f32) {
        let n = (rate * dt + self.rnd()) as usize;
        for _ in 0..n {
            let k = 0.6 + 0.6 * self.rnd();
            let (a, b, o) = (self.spread(), self.spread(), self.spread());
            self.add(kind, [p[0] + o * wide, p[1]], [v[0] * k + a * fan, v[1] * k + b * fan]);
        }
    }
    /// Wyrzut na wszystkie strony; `up` przesuwa go ku gorze.
    pub fn burst(&mut self, kind: Puff, p: V2, r: f32, speed: f32, up: f32, n: usize) {
        if let Some(what) = stuff(kind, 1.3) {
            // Gaz puchnie od srodka, wiec nie trzeba mu nadawac predkosci osobno w kazda strone.
            let push = (speed / 5000.0).min(0.16);
            self.pulses.push((Emit { at: p, r: r * 1.1, push, what, v: [0.0, -up * 0.4], hold: 0.25, ..Default::default() }, 0.16));
            if kind == Puff::Fire && speed > 500.0 { self.blast = Some((p, 0.0)) }
        }
        for _ in 0..n {
            let a = self.rnd() * std::f32::consts::TAU;
            let k = self.rnd().sqrt();
            let s = speed * (0.15 + 0.85 * self.rnd());
            self.add(kind, [p[0] + a.cos() * r * k, p[1] + a.sin() * r * k], [a.cos() * s, a.sin() * s - up * self.rnd2()]);
        }
    }
    fn rnd2(&self) -> f32 {
        (self.seed >> 9 & 1023) as f32 / 1023.0
    }
    fn add(&mut self, kind: Puff, p: V2, v: V2) {
        if self.bits.len() >= MOST {
            return;
        }
        let (life, size) = match kind {
            Puff::Steam => (2.6, 9.0),
            Puff::Water => (2.2, 5.0),
            Puff::Fire => (1.1, 12.0),
            Puff::Smoke => (5.5, 14.0),
            Puff::Debris => (7.0, 8.0),
            Puff::Spark => (1.6, 3.0),
        };
        let (a, b) = (self.rnd(), self.rnd());
        let caged = self.room.is_some_and(|r| p[0] > r[0] && p[1] > r[1] && p[0] < r[2] && p[1] < r[3]);
        self.bits.push(Bit { p, v, age: 0.0, life: life * (0.6 + 0.8 * a), size: size * (0.6 + 0.8 * b), kind, caged });
    }

    /// Poczatek klatki: zrodla liczymy od nowa.
    pub fn begin(&mut self, dt: f32) {
        self.emits.clear();
        for p in &mut self.pulses {
            p.1 -= dt;
        }
        self.pulses.retain(|p| p.1 > 0.0);
        self.emits.extend(self.pulses.iter().map(|p| p.0));
        if let Some(b) = &mut self.blast { b.1 += dt }
    }

    pub fn step(&mut self, dt: f32) {
        let floor = if self.adrift { f32::MAX } else { self.floor };
        let weight = if self.adrift { 0.0 } else { 1.0 };
        let room = self.room;
        self.flash = (self.flash - dt * 1.6).max(0.0);
        self.shake = (self.shake - dt * 0.8).max(0.0);
        let mut smoke = vec![];
        for b in &mut self.bits {
            b.age += dt;
            let (drag, pull) = match b.kind {
                Puff::Steam => (1.8, -60.0),
                Puff::Fire => (2.4, -160.0),
                Puff::Smoke => (1.2, -45.0),
                Puff::Water => (0.2, 420.0),
                Puff::Debris => (0.08, 330.0),
                Puff::Spark => (0.4, 300.0),
            };
            let k = (-drag * dt).exp();
            b.v = [b.v[0] * k, b.v[1] * k + weight * pull * dt];
            b.p = [b.p[0] + b.v[0] * dt, b.p[1] + b.v[1] * dt];
            if let (true, Some(r)) = (b.caged, room) {
                for a in 0..2 {
                    if b.p[a] < r[a] || b.p[a] > r[a + 2] {
                        b.p[a] = b.p[a].clamp(r[a], r[a + 2]);
                        b.v = [b.v[0] * 0.6, b.v[1] * 0.6];
                        b.v[a] *= -0.4;
                        // Para rozlewa sie wzdluz sciany.
                        b.v[1 - a] += if (b.life * 1000.0) as u32 % 2 == 0 { 90.0 } else { -90.0 };
                    }
                }
            }
            if b.p[1] > floor && matches!(b.kind, Puff::Water | Puff::Debris | Puff::Spark) {
                b.p[1] = floor;
                b.v = if b.kind == Puff::Debris { [b.v[0] * 0.45, -b.v[1] * 0.25] } else { [b.v[0] * 0.5, 0.0] };
            }
            // Gorace odlamki ciagna za soba dym.
            if b.kind == Puff::Debris && b.age < 1.6 && (b.age * 14.0) as u32 != ((b.age - dt) * 14.0) as u32 {
                smoke.push(b.p);
            }
        }
        self.bits.retain(|b| b.age < b.life);
        // Plonace odlamki ciagna ogon ognia i dymu.
        let tails = self.bits.iter().filter(|b| b.kind == Puff::Debris && b.age < 1.8).take(60).map(|b| {
            let k = 1.0 - b.age / 1.8;
            Emit { at: b.p, r: b.size * 0.7, what: [0.0, 0.5 * k, 0.25 * k, 0.9 * k], v: b.v.map(|v| v * 0.4), hold: 0.3, ..Default::default() }
        });
        self.emits.extend(tails);
        for p in smoke {
            self.add(Puff::Smoke, p, [0.0, 0.0]);
        }
    }

    /// Odlamki, krople i iskry w widoku realistycznym. Pare, dym i ogien rysuje tam gaz.
    pub fn grains(&self, out: &mut Paint, org: V2, zoom: f32) {
        for b in &self.bits {
            let at = |p: V2| [org[0] + p[0] * zoom, org[1] + p[1] * zoom];
            let (q, tail) = (at(b.p), at([b.p[0] - b.v[0] * 0.016, b.p[1] - b.v[1] * 0.016]));
            let fade = ((1.0 - b.age / b.life) * 3.0).min(1.0);
            let lamp = |out: &mut Paint, w: f32, c: Col, k: f32| {
                let n = out.shapes.len();
                out.line(tail, [q[0] + 0.7, q[1] + 0.7], w, c);
                out.shapes[n].mat = [13.0, k, 0.0, 0.0];
            };
            match b.kind {
                Puff::Spark => lamp(out, 1.4, hex(0xFFA040), 5.0 * fade),
                Puff::Water => out.line(tail, [q[0] + 0.7, q[1] + 0.7], (b.size * 0.45 * zoom).max(1.0), hex(0x5FA8C8)),
                Puff::Debris if b.age < 1.4 => {
                    let w = b.size * zoom;
                    let n = out.shapes.len();
                    out.rect(q[0] - w / 2.0, q[1] - w / 2.0, w, w * 0.7, 0.0, hex(0xFF7A30));
                    out.shapes[n].mat = [13.0, 2.5 * (1.4 - b.age), 0.0, 0.0];
                }
                Puff::Debris => out.rect(q[0] - b.size * zoom / 2.0, q[1] - b.size * zoom / 2.0, b.size * zoom, b.size * zoom * 0.7, 0.0, hex(0x5A5F68)),
                _ => {}
            }
        }
    }

    pub fn draw(&self, out: &mut Paint, org: V2, zoom: f32) {
        for b in &self.bits {
            let t = b.age / b.life;
            let fade = (1.0 - t).min(b.age * 8.0).clamp(0.0, 1.0);
            let col: Col = match b.kind {
                Puff::Steam => alpha(hex(0xE6EDF2), 0.75 * fade),
                Puff::Water => alpha(hex(0x3F97EC), 0.95),
                Puff::Fire => alpha(if t < 0.25 { hex(0xFFF3C4) } else if t < 0.55 { hex(0xFFB02E) } else { hex(0xE2481F) }, fade),
                Puff::Smoke => alpha(hex(0x55627A), 0.6 * fade),
                Puff::Debris => if b.age < 1.2 { hex(0xFF9A3C) } else { hex(0x6B7688) },
                Puff::Spark => alpha(hex(0xFFE08A), fade),
            };
            // Kazda czastka to kilka pikseli tej samej wielkosci co piksele wody w rurach; para i dym z czasem rzedna.
            let n = match b.kind { Puff::Steam => 7, Puff::Fire | Puff::Smoke => 6, Puff::Debris => 5, _ => 2 };
            let r = b.size * match b.kind { Puff::Steam | Puff::Smoke => 0.7 + 1.5 * t, Puff::Fire => 0.7, _ => 0.4 };
            for k in 0..if self.bits.len() > 5000 { n / 3 + 1 } else { n } {
                let (a, d) = (b.life * 977.0 + k as f32 * 2.4, ((b.size * 531.0 + k as f32 * 0.618).fract()).sqrt() * r);
                let c = [b.p[0] + a.cos() * d, b.p[1] + a.sin() * d].map(|v| (v / CELL).floor() * CELL);
                out.rect(org[0] + c[0] * zoom, org[1] + c[1] * zoom, CELL * zoom, CELL * zoom, 0.0, col);
            }
        }
    }
}
