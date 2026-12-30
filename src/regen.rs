//! Podgrzewacz wody na parze z upustu turbiny.
//!
//! Zwykla turbina w tym modelu ma juz w sobie dwa male podgrzewacze: `Spec::work` odejmuje dokladnie tyle pracy (0,3%), ile wychodzi
//! z tablic pary dla dwoch stopni na turbinie o sprawnosci 90%. Podgrzewacz gracza jest trzecim, ostatnim stopniem. Dwa pierwsze
//! grzeja wtedy do nizszej temperatury, wiec biora pare, ktora zdazyla juz wiecej popracowac.
use super::Spec;
use crate::steam::{at_p, at_t, expand};

/// Sprawnosc turbiny miedzy upustami; przy niej dwa stopnie z tablic daja to samo, co wzor w `work`.
pub const ETA: f64 = 0.90;
/// Upust jest tam, gdzie para ma jeszcze tyle barow, ale nie wiecej niz 0,6 cisnienia przed turbina.
const TAP: f64 = 27.0;
/// O ile stopni chlodniejsza woda wychodzi z wbudowanych podgrzewaczy, gdy ostatni stopien bierze na siebie swoja czesc.
const RELIEF: f64 = 40.0;
/// Powierzchnia rurek podgrzewacza dobranego do rdzenia, w jednostkach przenikania ciepla na przeplyw wody (NTU).
const NTU: f64 = 2.1;
/// Para za wbudowanym podgrzewaczem jest o tyle stopni cieplejsza od wody, a w rurze upustu traci 5% cisnienia.
const PINCH: f64 = 8.0;

/// Praca podgrzewacza w rownowadze.
#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Regen {
    /// Woda przed podgrzewaczem i ta sama woda, gdyby go nie bylo [C].
    pub before: f64,
    pub plain: f64,
    /// Prad, ktorego turbina nie traci, bo wbudowane stopnie biora mniej pary i slabszej [kJ na kg wody].
    pub gain: f64,
    /// Para z upustu [kg na kg wody].
    pub bled: f64,
    /// Temperatura, w ktorej ta para sie skrapla [C].
    pub tap: f64,
}

/// Na ile najwyzej otwieraja sie zawory turbiny.
pub const WIDE: f64 = 1.05;
impl Regen {
    /// Pary z upustu nie dostaje reszta turbiny, wiec cisnienie na upuscie troche spada i przod turbiny przyjmuje jej wiecej (prawo Stodoli).
    pub fn wide(&self) -> f64 {
        WIDE + 0.18 * self.bled
    }
}

/// Para przed turbina, za nia i przegrzanie.
#[derive(Clone, Copy)]
pub struct Expansion {
    pub p: f64,
    pub back: f64,
    pub extra: f64,
}
impl Expansion {
    /// Energia pary na upuscie i praca, ktora zostala jej do wykonania [kJ/kg].
    pub fn at(&self, px: f64) -> [f64; 2] {
        let (hg, start) = (at_p(self.p).hg, 0.96 * self.p);
        let px = px.min(start);
        let part = (px / self.back).ln() / (self.p / self.back).ln();
        let mid = expand(start, px);
        [hg - ETA * (hg - mid) + self.extra * (1.0 - 0.55 * (1.0 - part)), ETA * (mid - expand(start, self.back)) + 0.55 * self.extra * part]
    }
    /// Praca stracona przez pare z upustow na kg wody. Stopnie od najgoretszego: woda na wejsciu i wyjsciu [kJ/kg] oraz cisnienie upustu.
    /// Skropliny ida z woda dalej, wiec przez chlodniejsze stopnie plynie jej tym mniej.
    fn lost(&self, stages: impl Iterator<Item = [f64; 3]>) -> [f64; 2] {
        let (mut flow, mut work, mut first) = (1.0, 0.0, None);
        for [cold, hot, px] in stages {
            let [h, left] = self.at(px);
            let m = flow * (hot - cold).max(0.0) / (h - cold);
            work += m * left;
            flow -= m;
            first.get_or_insert(m);
        }
        [work, first.unwrap_or(0.0)]
    }
    /// Dwa wbudowane podgrzewacze od `t0` do `t1`.
    fn own(&self, t0: f64, t1: f64) -> [[f64; 3]; 2] {
        let mid = 0.5 * (t0 + t1);
        let stage = |a: f64, b: f64| [at_t(a).hf, at_t(b).hf, 1.05 * at_t(b + PINCH).p];
        [stage(mid, t1), stage(t0, mid)]
    }
}

impl Spec {
    /// Woda zasilajaca za podgrzewaczem [C] i reszta jego pracy. `plain`: do ilu stopni dogrzalyby ja same wbudowane podgrzewacze, `t0`: woda ze skraplacza,
    /// `turbine` i `flow`: para na turbine i woda zasilajaca wzgledem przepustowosci turbiny.
    pub fn regen(&self, plain: f64, t0: f64, turbine: f64, flow: f64, line: Expansion) -> (f64, Regen) {
        let none = (plain, Regen { before: plain, plain, ..Default::default() });
        // Im mniej pary plynie przez turbine, tym mniejsze cisnienie na upuscie.
        let px = (0.6 * line.p).min(TAP) * turbine.clamp(0.0, 1.0);
        if self.heater <= 0.0 || px <= 1.5 * line.back || plain <= t0 + 5.0 { return none }
        let tap = at_p(px).t;
        let good = ((tap - plain + RELIEF) / RELIEF).clamp(0.0, 1.0);
        let took = (1.0 - (-NTU * self.heater / flow.max(0.1)).exp()) * good;
        let before = (plain - RELIEF * took * took).max(t0);
        let hot = before + took * (tap - before).max(0.0);
        let own = line.lost(line.own(t0, plain).into_iter())[0];
        let [lost, bled] = line.lost(std::iter::once([at_t(before).hf, at_t(hot).hf, px]).chain(line.own(t0, before)));
        // Mala turbina okretowa oddaje wszedzie mniej, tak jak w `work`.
        let gain = (own - lost) * if self.ship { 0.531 / 0.862 } else { 1.0 };
        (hot, Regen { before, plain, gain, bled, tap })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plant::*;

    /// Moc cieplna, prad i woda zasilajaca, gdy wszystko sie ustoi.
    fn settled(k: Spec) -> (f64, f64, f64) {
        let mut p = Plant::fitted(k, Fit::EVEN);
        p.run(1200.0);
        assert!(p.scram.is_none(), "{} staje: {:?}", &*k.name, p.events);
        (p.power(), p.electric, p.feed_temp)
    }

    #[test]
    fn wbudowane_stopnie_zgadzaja_sie_z_tablicami() {
        // Wzor w `work` odejmuje tyle pracy, ile dwa stopnie na turbinie o sprawnosci 90%.
        let (p, back, t0, t1) = (70.7, 0.1175, 49.0, 215.6);
        let line = Expansion { p, back, extra: 0.0 };
        let gross = at_p(p).hg - expand(0.96 * p, back);
        let rule = ETA * gross - BWR.work(1.0, (at_t(t1).hf - at_t(t0).hf) / 1000.0, p, back, 0.0) * 1000.0;
        let own = line.lost(line.own(t0, t1).into_iter())[0];
        println!("ze wzoru {rule:.0}, z tablic {own:.0} kJ/kg");
        assert!((rule - own).abs() < 0.01 * ETA * gross);
    }

    #[test]
    fn podgrzewacz_daje_wiecej_pradu_z_tego_samego_reaktora() {
        for k in [BWR, PWR, HEAVY, RBMK, PEBBLE] {
            let mut last = settled(k);
            let base = last;
            for heater in [0.4, 1.0, 2.0] {
                let now = settled(Spec { heater, ..k });
                let more = now.1 / now.0 / (base.1 / base.0) - 1.0;
                let b = Spec { heater, ..k }.balance(Fit::EVEN);
                println!("{} x{heater}: {:.0} -> {:.0} MW, moc {:.0} -> {:.0}, woda {:.0} -> {:.0}, sprawnosc {:.2}% -> {:.2}%, +{:.2}%, przewidziane {:.0}", &*k.name, base.1, now.1, base.0, now.0, base.2, now.2, 100.0 * base.1 / base.0, 100.0 * now.1 / now.0, 100.0 * more, b.mw);
                assert!((now.0 / base.0 - 1.0).abs() < 0.01 && now.1 / now.0 > last.1 / last.0 && more < 0.03);
                assert!(heater < 1.0 || more > 0.008);
                assert!((b.mw / now.1 - 1.0).abs() < 0.012, "{}: {:.1} zamiast {:.1}", &*k.name, b.mw, now.1);
                last = now;
            }
        }
    }
}
