//! Zbiornik zrzutowy PWR na rysunku: lezacy walec na podlodze obudowy, do ktorego od gory wchodzi rura z zaworu stabilizatora.
//! Nie jest osobnym elementem projektu: stoi tam, gdzie konczy sie ta rura, wiec maja go takze dawne projekty.

use super::*;
use crate::flow::BATH;
use crate::plant::quench::{Quench, ROOM};

/// Grubosc sciany na rysunku i wysokosc nog.
pub const SKIN: f32 = 5.0;
const FEET: f32 = 5.0;

/// Zbiornik w tym projekcie: prostokat, koniec rury zrzutowej i numer obudowy.
#[derive(Clone, Copy, Debug)]
pub struct Tub {
    pub b: [f32; 4],
    pub mouth: V2,
    pub house: u32,
    /// Srodek membrany na wierzchu.
    pub disc: V2,
}

pub fn tub(plan: &Plan, check: &Check) -> Option<Tub> {
    let k = check.spec.filter(|k| k.dry() && check.relief)?;
    let ends = plan.pipes.iter().filter(|q| check.role(q.id).0 == Role::Relief).flat_map(|q| [(q, q.from), (q, q.to)]);
    let (pipe, end, house) = ends.filter_map(|(q, e)| Some((q, e, plan.item(e.0).filter(|i| i.kind == Containment)?))).next()?;
    let (mouth, b) = (plan.end(end)?.at, house.bounds());
    let (left, right, floor) = (b[0] + 22.0, b[2] - 22.0, b[3] - 16.0);
    // Dwa razy dluzszy niz wysoki, a w wielkiej elektrowni dluzszy, bo nad nim biegnie rura. Nie siega pod pompe obiegowa.
    let unit = plan.unit as f64;
    let room = ROOM * k.primary.map_or(1.0, |l| l.scale);
    let tall = ((room / std::f64::consts::FRAC_PI_2).cbrt() * unit).clamp(0.05 * house.size[1] as f64, 0.1 * house.size[1] as f64);
    let long = (room / std::f64::consts::FRAC_PI_4 / (tall / unit).powi(2) * unit).clamp(1.5 * tall, 0.36 * (right - left) as f64) as f32;
    let x = mouth[0].clamp(left + long / 2.0, right - long / 2.0);
    let top = floor - FEET - tall as f32;
    // Membrana jest po tej stronie, nad ktora nie biegnie rura.
    let from = plan.path(pipe).into_iter().map(|q| q[0]).filter(|x| (x - mouth[0]).abs() > 1.0);
    let near = if end == pipe.to { from.last() } else { { from }.next() };
    let side = if near.is_some_and(|q| q > mouth[0]) { -0.36 } else { 0.36 };
    Some(Tub { b: [x - long / 2.0, top, x + long / 2.0, floor - FEET], mouth, house: house.id, disc: [x + side * long, top] })
}

impl Tub {
    pub fn inner(&self) -> [f32; 4] {
        [self.b[0] + SKIN, self.b[1] + SKIN, self.b[2] - SKIN, self.b[3] - SKIN]
    }
    pub fn round(&self) -> f32 {
        0.32 * (self.b[3] - self.b[1])
    }
    /// Lustro wody.
    pub fn brim(&self, q: &Quench) -> f32 {
        let i = self.inner();
        i[3] - q.level().clamp(0.0, 1.0) as f32 * (i[3] - i[1])
    }
    /// Miejsce na podpis i liczbe jest po stronie srodka obudowy: tu po lewej?
    pub fn left(&self, plan: &Plan) -> bool {
        plan.item(self.house).is_none_or(|h| (self.b[0] + self.b[2]) / 2.0 > h.center()[0])
    }
    /// Dziurkowany koniec rury pod woda.
    pub fn sparger(&self) -> [f32; 4] {
        let (i, half) = (self.inner(), 0.3 * (self.b[2] - self.b[0]));
        [(self.mouth[0] - half).max(i[0] + 8.0), self.mouth[1] - 4.0, (self.mouth[0] + half).min(i[2] - 8.0), self.mouth[1] + 4.0]
    }
}

impl Scene<'_> {
    pub(super) fn tub(&mut self) {
        if self.sunk().is_some() { return }
        let Some(c) = tub(self.plan, self.check) else { return };
        let (b, edit, real) = (c.b, self.look == Look::Edit, self.real());
        let iron = if real { BEHIND } else { [0.0; 4] };
        let steel = if edit { hex(0x2A5DB4) } else { self.steel() };
        for u in [0.22, 0.78] {
            let x = b[0] + u * (b[2] - b[0]);
            self.slab([x - 9.0, b[3] - 3.0, x + 9.0, b[3] + FEET], 0.0, if real { hex(0x6E777F) } else { steel }, iron);
        }
        // Krociec z membrana. Po peknieciu zostaje sam kolnierz.
        let d = c.disc;
        let burst = self.run.is_some_and(|r| r.0.quench.burst);
        self.slab([d[0] - 7.0, d[1] - 9.0, d[0] + 7.0, d[1] + 3.0], 0.0, if real { hex(0x8D97A1) } else { steel }, iron);
        if burst {
            for s in [-1.0, 1.0] { self.bar([d[0] + s * 7.0, d[1] - 10.0], [d[0] + s * 12.0, d[1] - 17.0], 3.0, hex(0xE2574C), [0.0; 4]) }
        } else { self.slab([d[0] - 10.0, d[1] - 12.0, d[0] + 10.0, d[1] - 8.0], 1.0, if edit { LINE } else { hex(0xD9B26A) }, [0.0; 4]) }
        self.cavity(b, c.round());
        if let Some((p, _)) = self.run {
            let (inner, r, y) = (c.inner(), c.round() - SKIN, c.brim(&p.quench));
            if let Some((mat, at)) = self.vat(BATH - c.house) { self.block(inner, r, 0.0, 0.0, [1.0; 4], mat, at) }
            else { self.block(inner, r, 0.0, y, [1.0; 4], [WATER, chill(&p.quench), 0.0, 0.0], [0.0; 2]) }
        } else {
            let i = c.inner();
            let y = i[1] + 0.25 * (i[3] - i[1]);
            self.dashed([i[0], y], [i[2], y], LINE);
        }
        self.wall(b, c.round(), SKIN, false);
    }
    /// Koniec rury zrzutowej w zbiorniku: kolnierz na jego scianie, a pod woda rura z dziurkami.
    pub(super) fn dribble(&mut self, c: &Tub, w: f32) {
        let s = c.sparger();
        self.slab(s, 4.0, hex(0x9AA5B0), if self.real() { BEHIND } else { [0.0; 4] });
        let n = ((s[2] - s[0]) / 9.0) as usize;
        for k in 0..n {
            let x = s[0] + 5.0 + 9.0 * k as f32;
            if (x - c.mouth[0]).abs() > w / 2.0 { self.fill([x - 1.4, s[1] + 2.4, x + 1.4, s[3] - 2.4], 1.4, hex(0x2B3A4C)) }
        }
        self.flange([c.mouth[0], c.b[1] - 1.0], [0.0, 1.0], w);
    }
    pub(super) fn tub_label(&mut self) -> Option<Label> {
        let c = tub(self.plan, self.check)?;
        let text = crate::tr::tr("Zbiornik zrzutowy");
        let wide = self.p.width(text, 17.0 * self.ui, Weight::Medium);
        let (body, gap) = (self.frame(c.b), 8.0 * self.ui);
        // Podpis stoi obok, po stronie srodka obudowy, nad liczba.
        let x = if c.left(self.plan) { body[0] - wide - gap } else { body[2] + gap };
        let y = body[3] - if self.run.is_some() { 44.0 } else { 12.0 } * self.ui;
        let col = if self.look == Look::Edit { alpha(LINE, 0.8) } else { hex(0xA9B8D3) };
        Some(Label { kind: None, text, at: [x, y], body, col })
    }
}

/// Cieplo wody w zbiorniku na skali barw.
pub fn chill(q: &Quench) -> f32 {
    ((q.t - 25.0) / 90.0).clamp(0.0, 1.0) as f32
}
