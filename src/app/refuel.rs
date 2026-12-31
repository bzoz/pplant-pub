//! Wymiana paliwa na glownym ekranie: kamera, klikanie w rysunek i ikony elementow. Obraz jest w `scene/refuel.rs`.

use super::hall::{describe, tag};
use super::*;
use crate::hall::{Hall, Load, Spot};
use crate::refuel::{Lack, KINDS};

/// Przycisk pod uwagami o wymianie paliwa.
pub(super) const FIT: &str = "Dopasuj basen i suwnicę";

/// Tyle sekund kamera wraca od basenu do calej elektrowni.
pub(super) const GLIDE: f32 = 1.4;

/// Kadry w jednostkach rysunku: calosc, reaktor, basen, plac i to, czego trzeba przy samych kasetach.
struct Views {
    all: R4,
    heart: R4,
    pool: R4,
    yard: R4,
    fuel: R4,
}
type R4 = [f32; 4];
fn views(plan: &Plan, h: &Hall) -> Views {
    let (q, u) = (&h.site, h.site.u);
    let top = plan.first(Kind::Crane).map_or(q.rail[2] * u - 60.0, |c| c.at[1] - 34.0);
    let span = |a: f32, b: f32, low: f32| [a.min(b) * u, top, a.max(b) * u, low * u];
    let (core, car) = (q.core[1] + 1.0, q.truck[1] + 24.0 / u);
    let floor = q.floor + 1.0;
    let (truck, near) = (q.truck[0] + q.side * (q.cask + 2.6), q.well - q.side * (q.half + 1.2));
    let gate = if q.side > 0.0 { q.pool[0] } else { q.pool[1] };
    let last = q.pads.last().map_or(truck, |x| x + q.side * (q.cask + 1.0));
    let edge = q.trays.iter().map(|t| t - q.side * (q.half + 1.4)).fold(near, |a, b| if (b - a) * q.side < 0.0 { b } else { a });
    let ground = plan.floor() / u + 0.6;
    Views {
        all: [q.rail[0] * u - 24.0, top, q.rail[1] * u + 24.0, ground * u],
        heart: span(gate + q.side * 1.6 * q.pitch, edge, core.max(q.sill + 0.5)),
        pool: span(truck, gate - q.side * 2.0, car.max(floor)),
        yard: span(q.pit - q.side * (q.cask + 1.5), last, ground),
        fuel: span(truck, near, car.max(floor).max(core)),
    }
}
fn holds(r: &R4, b: &R4) -> bool {
    b[0] >= r[0] && b[1] >= r[1] && b[2] <= r[2] && b[3] <= r[3]
}

impl App {
    /// Rysunek, na ktorym pracuje suwnica: projekt gracza, a dla okretu suchy dok w stoczni.
    pub(super) fn yard(&self) -> (&Plan, &Check) {
        self.dock.as_ref().filter(|_| self.in_hall()).map_or((&self.plan, &self.check), |d| (&d.0, &d.1))
    }
    /// Obrys miejsca na rysunku.
    fn spot_box(h: &Hall, q: Spot) -> R4 {
        h.bounds(q).map(|v| v * h.site.u)
    }
    /// Czesc rysunku, ktora w czasie obslugi paliwa ma byc w kadrze: w 2D i w 3D.
    pub(super) fn crane_part(&self) -> Option<[f32; 4]> {
        let r = self.run.as_ref()?;
        let hall = r.hall.as_ref().filter(|h| h.inside)?;
        let q = &hall.site;
        let v = views(self.yard().0, hall);
        let aim = self.target().map(|q| Self::spot_box(hall, q));
        let fits = |r: &R4| aim.is_none_or(|b| holds(r, &b));
        let gate = if q.side > 0.0 { q.pool[0] } else { q.pool[1] };
        let part = match (self.bay, &hall.load) {
            (1, _) => v.all,
            (2, _) | (0, Some(Load::Part(_))) => v.heart,
            (3, _) => v.pool,
            (4, _) | (0, Some(Load::Cask(_))) => v.yard,
            // Przy rozbieraniu reaktora widac miejsce, gdzie staja czesci, a przy paliwie dostawe i pojemnik.
            _ if hall.load.is_none() && r.plant.outage && (hall.gone < hall.parts.len() && hall.changed == 0 || hall.gone > 0 && hall.changed > 0 && !hall.spare()) && (hall.at[0] - gate) * q.side < 0.0 => v.heart,
            _ => v.fuel,
        };
        // Miejsce z lekcji musi byc w kadrze, takze gdy gracz wybral inny widok.
        Some(if fits(&part) { part } else { [v.heart, v.fuel, v.yard].into_iter().find(fits).unwrap_or(v.all) })
    }
    /// Srodek i skala kadru, do ktorego jedzie kamera w czasie obslugi paliwa.
    pub(super) fn crane_eye(&self, w: f32, h: f32) -> Option<[f32; 3]> {
        let part = self.crane_part()?;
        let hall = self.run.as_ref()?.hall.as_ref()?;
        let (q, u, s) = (&hall.site, hall.site.u, self.scale);
        let aim = self.target().map(|q| Self::spot_box(hall, q));
        let a = self.clean(w, h);
        let (wide, tall) = (part[2] - part[0], part[3] - part[1]);
        let whole = (a[2] / wide).min(a[3] / tall);
        // Waski ekran nie pomiesci calego kadru w dobrej skali, wiec widok jedzie za hakiem.
        let zoom = if self.bay == 1 { whole } else { whole.max((a[3] / tall).min(16.0 * s / (q.pitch * u))) };
        let half = a[2] / zoom / 2.0;
        let x = if 2.0 * half >= wide { (part[0] + part[2]) / 2.0 } else { (hall.at[0] * u).clamp(part[0] + half, part[2] - half) };
        let x = aim.map_or(x, |b| {
            let (lo, hi) = (b[2] + u - half, b[0] - u + half);
            if lo < hi { x.clamp(lo, hi) } else { (b[0] + b[2]) / 2.0 }
        });
        let f = self.field(w, h);
        let off = [0, 1].map(|n| (f[n] + f[n + 2] / 2.0 - a[n] - a[n + 2] / 2.0) / zoom);
        Some([x + off[0], (part[1] + part[3]) / 2.0 + off[1], zoom])
    }
    /// Kamera podjezdza plynnie do kadru `goal`, zamiast przeskoczyc.
    pub(super) fn glided(&mut self, was: [f32; 3], goal: [f32; 3], dt: f32) -> [f32; 3] {
        let hall = self.in_hall();
        if hall { self.glide = GLIDE } else { self.glide = (self.glide - dt).max(0.0) }
        if !self.fit && !hall { self.glide = 0.0 }
        if self.glide == 0.0 || !self.fit { return goal }
        let k = 1.0 - (-7.7 * dt).exp();
        let zoom = was[2] * (goal[2] / was[2]).powf(k);
        // Srodek idzie w tym samym tempie co skala, wiec cel nie ucieka z ekranu.
        let k = if (goal[2] / was[2]).ln().abs() < 1.0e-3 { k } else { ((1.0 / was[2] - 1.0 / zoom) / (1.0 / was[2] - 1.0 / goal[2])).clamp(0.0, 1.0) };
        [was[0] + (goal[0] - was[0]) * k, was[1] + (goal[1] - was[1]) * k, zoom]
    }
    /// Srodek miejsca na ekranie, jesli jest w kadrze.
    pub fn hall_at(&self, q: Spot, w: f32, h: f32) -> Option<V2> {
        let (hall, a) = (self.run.as_ref()?.hall.as_ref().filter(|h| h.inside)?, self.clean(w, h));
        let b = Self::spot_box(hall, q);
        let q = self.screen([(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0], w, h);
        (q[0] > a[0] && q[0] < a[0] + a[2] && q[1] > a[1] && q[1] < a[1] + a[3]).then_some(q)
    }

    /// Klikanie w kasety, czesci i pojemniki na rysunku, a do tego obwodki i podpisy.
    pub(super) fn crane_touch(&mut self, k: &mut Ink, org: V2, free: bool, w: f32, h: f32) {
        let area = self.stage(w, h).0;
        let (target, taught, s, z, time) = (self.target(), self.lesson.is_some(), self.scale, self.grain(), self.time);
        let (lens, below) = (self.lens(), self.beneath(k.i.mouse));
        let free = free && k.over(area) && !self.menu;
        let Some(r) = &mut self.run else { return };
        let (plant, Some(hall)) = (&r.plant, &mut r.hall) else { return };
        let u = hall.site.u;
        let to = |p: V2| lens.map_or([org[0] + p[0] * z, org[1] + p[1] * z], |l| l.at(p).unwrap_or([-1.0e6; 2]));
        let edge = |p: &mut Paint, b: R4, w: f32, c: Col| {
            let (a, q) = (to([b[0], b[1]]), to([b[2], b[3]]));
            p.frame(a[0], a[1], q[0] - a[0], q[1] - a[1], 0.08 * u * z, w, c);
        };
        // --- co jest pod mysza ---
        let m = k.i.mouse;
        let at = below.unwrap_or([(m[0] - org[0]) / z, (m[1] - org[1]) / z]);
        let reach = if k.i.touch { 20.0 } else { 7.0 } * s / z;
        let spots = hall.spots();
        let under = spots.iter().copied().filter(|_| free).filter_map(|q| {
            let b = Self::spot_box(hall, q);
            let d = [(b[0] - at[0]).max(at[0] - b[2]).max(0.0), (b[1] - at[1]).max(at[1] - b[3]).max(0.0)];
            // Caly pojemnik chwyta sie za brzeg, bo srodek zajmuja kasety.
            let whole = if matches!(q, Spot::Pit) && hall.load.is_none() { 0.02 * u } else { 0.0 };
            // Palec jest szerszy od kasety, wiec blisko celu z lekcji wygrywa cel.
            let whole = whole - if k.i.touch && target == Some(q) { 0.4 * reach } else { 0.0 };
            let c = (b[0] + b[2]) / 2.0;
            (d[0].hypot(d[1]) <= reach).then_some((q, d[0].hypot(d[1]) + whole + 0.001 * (c - at[0]).abs()))
        }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0);
        if free && k.i.click() {
            // Klikniecie w ladunek na haku tez go puszcza.
            hall.aim(under, at.map(|v| v / u));
            if taught { r.paused = false }
        }
        // --- wskazania ---
        let carry = hall.load.is_some();
        let pulse = 0.5 + 0.5 * (time * 4.5).sin();
        let aim = target.map(|q| Self::spot_box(hall, q));
        // Dokad mozna to odlozyc.
        if carry { for q in &spots { edge(k.p, Self::spot_box(hall, *q), 1.5 * s, alpha(GREEN, if aim.is_some() { 0.3 } else { 0.4 + 0.4 * pulse })) } }
        if let Some(q) = under { edge(k.p, Self::spot_box(hall, q), 2.5 * s, ACCENT) }
        if let Some((spot, p)) = hall.goal {
            match spot {
                Some(q) => edge(k.p, Self::spot_box(hall, q), 3.0 * s, if hall.then { GREEN } else { ACCENT }),
                None => { let q = to(p.map(|v| v * u)); k.p.ring(q[0], q[1], 9.0 * s, 2.0 * s, ACCENT) }
            }
        }
        // Podpis przy haku: ile zostalo pracy albo co zrobi nastepne klikniecie.
        let q = to([(hall.at[0] - 1.2) * u, (hall.at[1] - 1.2) * u]);
        if let Some((t, much)) = hall.busy {
            tag(k.p, q, &format!("{} {}%", tr(t), num(much as f64 * 100.0, 0)), s, ACCENT, area);
        } else if hall.ready() {
            tag(k.p, q, tr(if carry { "Kliknij jeszcze raz: puść" } else { "Kliknij jeszcze raz: chwyć" }), s, GREEN, area);
        }
        if let Some(t) = under.map(|q| describe(hall, plant, q)).filter(|_| !k.i.touch) { tag(k.p, [m[0] - 16.0 * s, m[1] + 34.0 * s], &t, s, LINE, area) }
        if let Some(b) = aim {
            let (a, c) = (to([b[0], b[1]]), to([b[2], b[3]]));
            // Kaseta na telefonie ma kilka pikseli, wiec obwodka jest cienka, a nad miejscem skacze strzalka.
            let d = (1.0 + 2.0 * pulse) * s;
            k.p.frame(a[0] - d, a[1] - d, c[0] - a[0] + 2.0 * d, c[1] - a[1] + 2.0 * d, 3.0 * s, 3.0 * s, GREEN);
            let (x, y) = ((a[0] + c[0]) / 2.0, a[1] - (8.0 + 7.0 * pulse) * s);
            k.p.tri([x - 12.0 * s, y - 17.0 * s], [x + 12.0 * s, y - 17.0 * s], [x, y], 0.0, GREEN);
            k.spot = Some([a[0], a[1], c[0] - a[0], c[1] - a[1]]);
        }
    }

    /// W projekcie basen i suwnica stoja z boku, poza zwyklym kadrem: ten przycisk pokazuje je razem z elektrownia.
    pub(super) fn far_box(&self, w: f32, h: f32) -> Option<R> {
        if self.run.is_some() || self.menu || self.rules || self.lesson.is_some() || self.plan.hull.is_some() || !self.plan.items.iter().any(|i| KINDS.contains(&i.kind)) { return None }
        let (f, s) = (self.field(w, h), self.scale);
        // W zleceniu na stojacym telefonie u gory stoi powod braku mocy, wiec przycisk schodzi pod elektrownie, obok strzalek.
        if self.small && self.upright && self.order.is_some() { return Some([f[0] + 10.0 * s, self.lower_row(w, h), (w - 148.0 * s).min(250.0 * s), 44.0 * s]) }
        Some([f[0] + 12.0 * s, f[1] + 12.0 * s, 250.0 * s, 42.0 * s])
    }
    /// To samo w czasie pracy na komputerze. Na telefonie widok przesuwa sie palcem, a w lekcji kadr wybiera lekcja.
    pub(super) fn pool_switch(&self) -> bool {
        !self.small && !self.in_hall() && !self.deep() && self.lesson.is_none() && self.rig().is_none() && self.plan.hull.is_none() && self.run.as_ref().is_some_and(|r| !r.plant.outage)
            && self.plan.items.iter().any(|i| KINDS.contains(&i.kind))
    }
    pub(super) fn far_button(&mut self, k: &mut Ink, r: R) {
        if k.button(r, tr(if self.whole { "Pokaż samą elektrownię" } else { "Pokaż basen i suwnicę" }), false) {
            (self.whole, self.fit, self.glide) = (!self.whole, true, GLIDE);
        }
    }

    /// Dokad siega swiat w widoku realistycznym, gdy gracz sam przesuwa widok.
    pub(super) fn scenery(&self) -> R4 {
        let one = |e: R4| { let w = Window::around(e); [w.from[0], w.from[1], w.from[0] + w.size()[0], w.from[1] + w.size()[1]] };
        let (a, b) = (one(self.plan.extent()), one(self.plan.reach()));
        if self.plan.hull.is_some() || a == b { let w = self.plan.whole().map_or_else(|| Window::around(self.plan.extent()), Window::entire); return [w.from[0], w.from[1], w.from[0] + w.size()[0], w.from[1] + w.size()[1]] }
        [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
    }
    /// Wycinek swiata dla widoku realistycznego. `goal` to kadr, do ktorego jedzie kamera: okno obejmuje od razu cala droge,
    /// bo kazda jego zmiana czysci pare.
    pub(super) fn window(&self, f: R, goal: [f32; 3]) -> Window {
        if let Some(c) = Craft::of(&self.plan) { return Window::entire(c.whole()) }
        let sees = |c: [f32; 3]| { let (a, b) = (f[2] / 2.0 / c[2], f[3] / 2.0 / c[2]); [c[0] - a, c[1] - b, c[0] + a, c[1] + b] };
        let (now, hall) = (sees([self.cam[0], self.cam[1], self.zoom]), self.in_hall());
        if let Some(all) = self.plan.whole().filter(|_| !hall) { return Window::along(self.plan.extent(), all, [now[0], now[2]]) }
        let to = sees(goal);
        let b = [now[0].min(to[0]), now[1].min(to[1]), now[2].max(to[2]), now[3].max(to[3])];
        Window::over(self.yard().0.extent(), b, hall)
    }

    /// Co poprawic i o ile: pelnym zdaniem albo w kilku slowach.
    fn say_lack(&self, q: &Lack, brief: bool) -> String {
        let cure: Vec<_> = q.cure.iter().map(|c| format!("{} {}", tr(c.0), length(c.1 / self.plan.unit))).collect();
        let t = tr(if brief { q.brief } else { q.text });
        if cure.is_empty() { t.into() } else { format!("{t} ({})", cure.join(", ")) }
    }
    /// Wszystkie powody w jednym zdaniu.
    fn reasons(&self, all: &[Lack]) -> String {
        format!("{} {}.", tr("Paliwa nie da się wymienić:"), all.iter().map(|q| self.say_lack(q, true)).collect::<Vec<_>>().join(", "))
    }
    /// Sprawdzenie projektu razem z uwagami o wymianie paliwa. Lekcje buduja co innego, wiec tam ich nie ma.
    /// `brief`: brakuje miejsca, wiec uwagi o paliwie sa w jednym zdaniu.
    pub(super) fn remarks(&self, brief: bool) -> Vec<(Level, String)> {
        let mut v = self.check.notes.clone();
        // Miasto takiej obudowy nie przyjmie, wiec w zleceniu to nie jest zwykla rada.
        if let (Some(t), Some(n)) = (Self::roomier(&self.plan, &self.check), v.iter_mut().find(|n| n.1.starts_with("Obudowa za mała"))) {
            *n = (if self.order.is_some() { Level::Bad } else { n.0 }, format!("{}. {t}", tr(&n.1)));
        }
        if let Some(k) = self.check.spec.filter(|_| self.lesson.is_none()) {
            let bad = crate::refuel::notes(&self.plan, &k);
            if bad.is_empty() && crate::refuel::suits(&self.plan) { v.push((Level::Good, "Suwnica sięga nad reaktor, basen i plac, więc paliwo da się wymienić".into())) }
            if brief && bad.iter().any(|q| !q.cure.is_empty()) { v.push((Level::Warn, self.reasons(&bad))) } else { v.extend(bad.iter().map(|q| (Level::Warn, self.say_lack(q, false)))) }
        }
        v
    }
    /// Ten sam projekt z basenem i suwnica dopasowanymi do reaktora, jesli jest co poprawic.
    pub(super) fn fitted(&self) -> Option<Plan> {
        crate::refuel::fit(&self.plan, &self.check.spec.filter(|_| self.lesson.is_none() && self.run.is_none())?)
    }
    /// Gracz nacisnal „Dopasuj”: jedna zmiana, ktora cofa zwykle Cofnij. Widac od razu, co sie przesunelo.
    pub(super) fn refit_pool(&mut self, p: Plan) {
        self.mark();
        self.plan = p;
        self.changed();
        (self.whole, self.fit, self.glide, self.drawer) = (true, true, GLIDE, None);
        self.sounds.push((Snd::Click, 0.4, 1.3));
        self.say(tr("Basen i suwnica pasują już do reaktora. Możesz to cofnąć."));
    }

    /// Czy ten reaktor wymienia paliwo suwnica i czy wolno teraz do niej podejsc.
    pub(super) fn fuel_door(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.calm() && r.motion.ruin == 0.0 && (r.hall.is_some() || crate::refuel::suits(&self.plan))) && self.lesson.as_ref().is_none_or(|l| l.course().crane())
    }
    /// Otwiera obsluge paliwa albo mowi, czego na rysunku brakuje.
    pub(super) fn open_fuel(&mut self) {
        let Some(r) = &self.run else { return };
        if r.hall.is_some() { return self.enter(true) }
        let (bad, k) = (crate::refuel::notes(&self.plan, &r.plant.spec), r.plant.spec);
        let mut t = if let [q] = &bad[..] { format!("{}.", self.say_lack(q, false)) } else { self.reasons(&bad) };
        if crate::refuel::fit(&self.plan, &k).is_some() { t += &format!(" {}", tr("W projekcie poprawi to przycisk „Dopasuj basen i suwnicę”.")) }
        // Kilka powodow czyta sie dluzej.
        self.message = Some((t, 9.0));
    }
    /// Klikniecie w basen, suwnice, dostawe albo plac w czasie pracy otwiera obsluge paliwa.
    pub(super) fn fuel_touch(&mut self, k: &mut Ink, m: V2, click: bool) -> bool {
        let Some(i) = self.plan.items.iter().find(|i| KINDS.contains(&i.kind) && i.holds(m)).filter(|_| self.fuel_door()) else { return false };
        let name = i.kind.name();
        if click { self.open_fuel() } else { self.tip(k, tr(name), tr("Kliknij, aby zająć się paliwem."), false) }
        true
    }
}

pub(super) fn fuel_icon(p: &mut Paint, k: Kind, x: f32, y: f32, s: f32, c: Col) {
    let l = 2.0 * s;
    let mut b = |x0: f32, y0: f32, x1: f32, y1: f32| p.rect(x + x0 * s, y + y0 * s, (x1 - x0) * s, (y1 - y0) * s, 0.0, c);
    match k {
        // Gleboki basen z kasetami na dnie i lustrem wody u gory.
        Kind::Store => {
            b(-13.0, -11.0, -11.0, 11.0);
            b(11.0, -11.0, 13.0, 11.0);
            b(-13.0, 10.0, 13.0, 12.0);
            b(-10.0, -7.0, 10.0, -5.8);
            for n in 0..5 { b(-8.8 + 3.7 * n as f32, 0.0, -6.4 + 3.7 * n as f32, 9.0) }
        }
        Kind::Crane => {
            b(-13.0, -11.0, 13.0, -8.5);
            b(-12.0, -11.0, -10.0, 12.0);
            b(10.0, -11.0, 12.0, 12.0);
            b(-1.0, -8.5, 1.0, 1.0);
            b(-4.0, 1.0, 4.0, 8.0);
        }
        Kind::Supply => {
            b(-13.0, -7.0, 5.0, 6.0);
            b(6.5, -1.0, 13.0, 6.0);
            for q in [-8.0, 0.0, 9.0] { p.disc(x + q * s, y + 8.5 * s, 3.2 * s, c) }
        }
        _ => {
            for n in 0..3 { p.frame(x + (n as f32 * 9.0 - 13.0) * s, y - 8.0 * s, 8.0 * s, 17.0 * s, 1.5 * s, l, c) }
            p.rect(x - 14.0 * s, y + 10.0 * s, 28.0 * s, 2.0 * s, 0.0, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::order::{begin, tests::grown, CAPITAL, CITY};

    /// Po rozbudowie gracz naciska „Dopasuj”, uwagi znikaja, a Cofnij przywraca stary rysunek. Na komputerze i na telefonie w obu ukladach.
    #[test]
    fn dopasuj_jednym_przyciskiem_i_z_cofaniem() {
        let old = grown(&begin(CITY), CAPITAL);
        let bad = |a: &App| crate::refuel::notes(&a.plan, &a.check.spec.unwrap()).len();
        for english in [false, true] {
            set_english(english);
            for (w, h, dpi) in [(1920.0, 1080.0, 1.0), (1280.0, 720.0, 1.0), (1080.0, 2340.0, 3.0), (2340.0, 1080.0, 3.0), (1334.0, 750.0, 2.0)] {
                for order in [false, true] {
                    let mut a = App::new();
                    a.dpi = dpi;
                    let phone = dpi > 1.0;
                    let go = |a: &mut App, i: &Input| { a.frame(i, w, h, 1.0 / 60.0); };
                    let idle = Input { mouse: [-1.0e6; 2], ..Default::default() };
                    let tap = |at: V2| Input { mouse: at, pressed: !phone, tap: phone, touch: phone, ..Default::default() };
                    // Szuka przycisku od gory do dolu, a za kazdym razem zaczyna od tego samego rysunku.
                    let mut found = false;
                    'all: for page in 0..12 {
                        let mut y = 0.13 * h;
                        while y < h - 90.0 * a.scale {
                            a.open(old.clone());
                            if order { a.order = Some(CAPITAL) }
                            for _ in 0..2 { go(&mut a, &idle) }
                            if phone {
                                a.drawer = Some(Side::Right);
                                for _ in 0..2 { go(&mut a, &idle) }
                                a.scroll[1] = page as f32 * 0.4 * h;
                                go(&mut a, &idle);
                            }
                            assert_eq!(bad(&a), 2);
                            let at = [w - 180.0 * a.scale, y];
                            go(&mut a, &tap(at));
                            if a.whole && bad(&a) == 0 { found = true; break 'all }
                            y += 24.0 * a.scale;
                        }
                        if !phone { break }
                    }
                    assert!(found, "{w}x{h} zlecenie {order}: nie ma przycisku");
                    assert!(a.whole && a.fit && a.drawer.is_none() && a.message.is_some());
                    go(&mut a, &idle);
                    let at = [0.3 * w, h - 36.0 * a.scale];
                    if phone { go(&mut a, &tap(at)) } else { go(&mut a, &Input { keys: vec![crate::app::Stroke { key: Some(Key::Z), ctrl: true, ..Default::default() }], ..idle.clone() }) }
                    assert!(a.plan == old && bad(&a) == 2, "{w}x{h}: cofanie");
                }
            }
        }
        set_english(false);
    }
    /// Przycisk w czasie pracy wymienia wszystkie powody naraz i mowi, o ile poprawic.
    #[test]
    fn wymiana_paliwa_mowi_wszystko_naraz() {
        let mut a = App::new();
        a.open(grown(&begin(CITY), CAPITAL));
        a.start();
        a.open_fuel();
        let t = a.message.clone().unwrap().0;
        assert_eq!(t, "Paliwa nie da się wymienić: basen za płytki (pogłęb o 1,5 m), suwnica za nisko (podnieś o 50 cm). W projekcie poprawi to przycisk „Dopasuj basen i suwnicę”.");
        assert!(!a.in_hall());
        a.run = None;
        a.refit_pool(a.fitted().unwrap());
        a.start();
        a.open_fuel();
        assert!(a.in_hall());
    }
}
