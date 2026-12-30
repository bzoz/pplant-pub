//! Upal na dyzurze: gorace powietrze slabiej studzi wode w chlodni, wiec proznia jest gorsza, a pradu mniej.
//! Poza takim dyzurem na dworze jest zawsze `MILD`, dlatego lekcje, proby i odbior licza sie jak dotad.

use crate::plant::{Plant, VACUUM};
use crate::shift::DAY;
use crate::steam::at_t;

/// Najgorecej jest o 15:30, a najchlodniej o 5:00, i to o tyle stopni.
const PEAK: f64 = 15.5;
const DAWN: f64 = 5.0;
const SWING: f64 = 13.0;
/// Gra ostrzega raz: gdy do odciecia turbiny brakuje juz tylko tyle [bar], a przy tej mocy do niego dojdzie.
const CLOSE: f64 = 0.08;
/// O tyle prognoza moze sie mylic [bar].
const MARGIN: f64 = 0.01;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Heat {
    /// Najwyzsza temperatura [°C].
    pub peak: f64,
    /// O tyle stopni skraplacz jest cieplejszy od powietrza przy pelnej mocy.
    #[serde(default)]
    over: f64,
    warned: bool,
    /// Skraplacz jest blisko granicy, a gra jeszcze tego nie powiedziala.
    pub news: bool,
}

impl Heat {
    pub fn new(luck: f64) -> Self {
        Heat { peak: (33.0 + 5.0 * luck).round(), over: 0.0, warned: false, news: false }
    }
    /// Temperatura powietrza `t` sekund po 18:00.
    pub fn air(&self, t: f64) -> f64 {
        let h = (18.0 + t / 3600.0 - DAWN).rem_euclid(24.0);
        let (up, down) = (PEAK - DAWN, 24.0 - PEAK + DAWN);
        let part = if h < up { h / up } else { 1.0 - (h - up) / down };
        self.peak - SWING * 0.5 * (1.0 + (std::f64::consts::PI * part).cos())
    }
    /// Ile zapasu ma chlodnia, wiadomo z projektu. Bez tego gra ostrzega dopiero tuz przed granica.
    pub fn know(&mut self, over: Option<f64>) {
        self.over = over.unwrap_or(0.0);
    }
    /// Czy przy tej mocy cisnienie w skraplaczu dojdzie jeszcze dzis do granicy. Chlodnia oddaje cieplo tym, o ile woda jest cieplejsza
    /// od powietrza, wiec skraplacz jest zawsze o tyle samo stopni cieplejszy od powietrza, a przy mniejszej mocy o mniej.
    pub fn grave(&self, p: &Plant) -> bool {
        let hour = (18.0 + p.time / 3600.0) % 24.0;
        let air = if p.time < DAY && !(PEAK..18.0).contains(&hour) { self.peak } else { self.air(p.time) };
        let hot = air + self.over * p.power() / p.spec.rated;
        p.turbine_on && (self.over > 0.0 && at_t(hot.min(99.0)).p + p.air > VACUUM - MARGIN || p.back() > VACUUM - 0.02)
    }
    pub fn step(&mut self, p: &mut Plant) {
        p.outdoor = self.air(p.time);
        if !self.warned && p.back() > VACUUM - CLOSE && self.grave(p) { (self.warned, self.news) = (true, true) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Fuel, Kind, Plan};
    use crate::shift::Shift;

    /// Dyzur bez usterki w taki upal. `careful`: gracz zmniejsza moc, gdy skraplacz dochodzi do granicy. `tower`: ile razy szersza chlodnia.
    fn day(f: Fuel, peak: Option<f64>, careful: bool, tower: f32) -> (u32, f64, f64, bool) {
        let mut plan = Plan::ready(f);
        for i in plan.items.iter_mut().filter(|i| i.kind == Kind::Tower) { i.size[0] *= tower }
        let mut p = plan.check().plant().unwrap();
        p.run(1.0);
        let full = Plan::ready(f).check().plant().map(|mut q| { q.run(600.0); q.electric }).unwrap();
        let mut s = Shift::new(3, full).fit(&p.spec);
        s.from = 2.0 * DAY;
        s.fixed = Some(0.0);
        s.heat = peak.map(|t| Heat { peak: t, over: 0.0, warned: false, news: false });
        let (mut worst, mut noon, mut cut) = (0.0f64, 0.0, false);
        while !s.done {
            if (p.time * 100.0).round() as u64 % 6000 == 0 && p.scram.is_none() {
                let most = if careful && p.back() > 0.28 { p.target - 0.03 } else { 1.0 };
                p.target = (p.target + 0.5 * (s.demand(p.time) - p.electric) / s.full).clamp(0.05, most.max(0.05));
            }
            p.step();
            s.step(&mut p, 0.01);
            worst = worst.max(p.back());
            cut |= !p.turbine_on;
            if (p.time - 23.0 * 3600.0).abs() < 0.006 { noon = p.electric }
        }
        println!("{f:?} {peak:?} {careful} {tower}: {} pkt, {worst:.3} bar, o 17:00 {noon:.0} MW, odcieta {cut} {:?}", s.score(), s.lines());
        (s.score(), worst, noon, cut)
    }
    #[test]
    fn najgorecej_jest_po_poludniu() {
        let q = Heat { peak: 36.0, over: 0.0, warned: false, news: false };
        let at = |h: f64| q.air(((h - 18.0) * 3600.0).rem_euclid(DAY));
        assert!((at(15.5) - 36.0).abs() < 0.01 && (at(5.0) - 23.0).abs() < 0.01 && at(18.0) > 34.0 && at(23.0) < 30.0);
        for n in 0..1440 { assert!((q.air(60.0 * n as f64) - q.air(60.0 * n as f64 + 60.0)).abs() < 0.05) }
    }
    /// Upal zabiera megawaty, ale kto pilnuje skraplacza, ma dalej dobry dyzur. Szersza chlodnia oddaje czesc pradu,
    /// a przy za malej turbina odpada, jesli gracz nie zmniejszy mocy.
    #[test]
    fn upal_kosztuje_a_wieksza_chlodnia_pomaga() {
        std::thread::scope(|t| {
            let run = |f, peak, careful, tower| t.spawn(move || day(f, peak, careful, tower));
            let bwr = [(None, true, 1.0), (Some(38.0), true, 1.0), (Some(38.0), true, 1.3), (Some(38.0), true, 0.8), (Some(38.0), false, 0.8)].map(|(a, b, c)| run(Fuel::Bwr, a, b, c));
            let rest = [Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy].map(|f| run(f, Some(38.0), false, 1.0));
            let [mild, hot, large, small, lazy] = bwr.map(|r| r.join().unwrap());
            assert!(mild.0 >= 98 && hot.0 >= 90 && !hot.3 && hot.2 < 0.97 * mild.2, "{mild:?} {hot:?}");
            assert!(large.0 >= hot.0 && large.2 > hot.2 + 50.0 && large.1 < hot.1, "{hot:?} {large:?}");
            assert!(!small.3 && lazy.3 && small.0 > lazy.0, "{small:?} {lazy:?}");
            for r in rest { let r = r.join().unwrap(); assert!(!r.3 && r.0 >= 90, "{r:?}") }
        });
    }
    /// Ostrzezenie jest prawdziwe: wieczorem gra wie, czy przy tej mocy turbina odpadnie w najgoretszej chwili, a szersza chlodnia pomaga.
    #[test]
    fn prognoza_upalu_sie_sprawdza() {
        let mine = |t: &str| Plan::load(t).unwrap();
        let mut all = [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy, Fuel::Pebble].map(|f| (Plan::ready(f), 1.0f32)).to_vec();
        all.extend([0.8, 1.3].map(|w| (Plan::ready(Fuel::Bwr), w)));
        all.extend([1.0, 1.3].map(|w| (mine(include_str!("../tests/bwr-515.json")), w)));
        all.push((mine(include_str!("../tests/bwr-1381.json")), 1.0));
        let seen: Vec<_> = std::thread::scope(|t| all.into_iter().map(|(mut plan, wide)| t.spawn(move || {
            for i in plan.items.iter_mut().filter(|i| i.kind == Kind::Tower) { i.size[0] *= wide }
            let c = plan.check();
            let mut p = c.plant().unwrap();
            let mut q = Heat::new(1.0);
            q.know(c.over());
            p.run(1.0);
            // Dyzur wlasnie sie zaczyna.
            let (told, fuel) = (q.grave(&p), p.spec.fuel_c);
            p.outdoor = q.peak;
            let mut cut = false;
            for _ in 0..10 { p.run(600.0); cut |= !p.turbine_on }
            println!("{:.0} MW ({fuel:.0}) x{wide}: zapowiada {told}, odcieta {cut}, {:.3} bar, {:.0} MW", p.spec.rated, p.back(), p.electric);
            (told, cut, p.electric)
        })).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
        assert!(seen.iter().all(|q| q.0 == q.1), "{seen:?}");
        let mine = &seen[seen.len() - 3..];
        assert!(mine[0].1 && !mine[1].1 && mine[1].2 > 460.0 && !mine[2].1, "{mine:?}");
    }
    /// Bez upalu i po starym zapisie na dworze jest tyle, co zawsze.
    #[test]
    fn upal_jest_tylko_na_czesci_dyzurow() {
        let k = &crate::plant::BWR;
        let some = (0..300u64).filter(|n| Shift::new(*n, 1000.0).stormy(*n, true, k).sunny(*n, k).heat.is_some()).count();
        assert!((40..100).contains(&some), "{some}");
        let mut v = serde_json::to_value(Plan::ready(Fuel::Bwr).check().plant().unwrap()).unwrap();
        v.as_object_mut().unwrap().remove("outdoor").unwrap();
        assert_eq!(serde_json::from_value::<Plant>(v).unwrap().outdoor, crate::plant::MILD);
    }
}
