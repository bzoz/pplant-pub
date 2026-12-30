//! Woda tam, gdzie powinna byc sama para: pekniete rurki podgrzewacza i zatkany osuszacz.
//!
//! W rurkach podgrzewacza plynie woda zasilajaca pod cisnieniem wiekszym niz w reaktorze, a wokol nich jest para z upustu, kilka razy
//! rzadsza. Z peknietej rurki strumien bije wiec w sasiednie i przecina je. Pompka skroplin nadaza tylko na poczatku. Potem plaszcz sie
//! zalewa, a woda wraca rura upustu do turbiny. Dlatego w prawdziwych elektrowniach stoja na tej rurze zawory.
//! W osuszaczu zatyka sie odplyw: gdy jest pelny, para porywa z niego krople i niesie je na lopatki turbiny niskopreznej.
use super::{dryer, regen, Plant};

/// Co zniszczylo turbine.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Ruin {
    /// Woda z podgrzewacza: zgiety wal i polamane lopatki.
    Water,
    /// Zuzyta lopatka urwala sie i przebila kadlub. Tak zaczal sie pozar w Narorze w 1993 roku.
    Blade,
    /// Rozpedzila sie bez obciazenia, bo zawory szybkie sie nie zamknely. Tak skonczyla turbina w Salem w 1991 roku.
    Speed,
}

/// Strumien z peknietych rurek, gdy usterka jest juz pelna, i ile ponad zwykle skropliny zabierze pompka [czesc pary z reaktora].
const JET: f64 = 0.012;
const SPARE: f64 = 0.003;
/// Tyle wody miesci plaszcz nad zwyklym lustrem [sekundy pelnego przeplywu pary].
const SHELL: f64 = 27.0;
/// Regulator pompki trzyma lustro tym wyzej, im wiecej ma ona do zrobienia: przy pelnym wydatku o tyle.
const DROOP: f64 = 0.3;
/// Tyle sekund najwiekszego strumienia wytrzymuja lopatki.
const HITS: f64 = 3600.0;
/// Ile razy wiecej wody, niz jej zwykle jest, zabiera sprawny odplyw osuszacza. Pelny osuszacz to tyle sekund dodatkowego doplywu.
const DRAIN: f64 = 1.2;
const SUMP: f64 = 240.0;
/// Tyle sekund wytrzymuja lopatki, gdy zadna kropla nie zostaje w osuszaczu.
const WEAR: f64 = 7200.0;
/// Zwykle drgania lozysk i takie, przy ktorych turbina juz sie rozpada [mm/s].
const HUM: f64 = 1.8;
const ROUGH: f64 = 18.0;

#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Wet {
    /// Usterki 0..1: pekniete rurki i zatkany odplyw. Ustawia je dyzur albo przycisk awarii.
    pub tube: f64,
    pub clog: f64,
    /// Woda nad zwyklym lustrem: 0 zwykle, 1 pelno. Podgrzewacz i osuszacz.
    pub shell: f64,
    pub sump: f64,
    /// Woda z podgrzewacza w turbinie [kg/s] i czesc kropel, ktorej osuszacz nie zatrzymal.
    pub back: f64,
    pub slip: f64,
    /// Zniszczenie lopatek 0..1: od uderzen wody i od kropel.
    pub hits: f64,
    pub worn: f64,
    /// Co i kiedy zniszczylo turbine.
    pub ruin: Option<(Ruin, f64)>,
}

impl Wet {
    /// Jaka czesc rurek podgrzewacza jest jeszcze w parze.
    pub(super) fn free(&self) -> f64 {
        1.0 - 0.95 * ((self.shell - 0.1) / 0.8).clamp(0.0, 1.0)
    }
    /// Poziom na wskazniku [%]: zwykle 20, a 100 to pelne naczynie.
    pub fn gauge(level: f64) -> f64 {
        20.0 + 80.0 * level
    }
}

impl Plant {
    /// Krok wody w podgrzewaczu, osuszaczu i turbinie. `turbine` to para na turbine [kg/s]. Oddaje, jaka czesc pracy zostaje.
    /// Woda z rurek wraca do skraplacza pompka albo przez turbine, a to, co stoi w plaszczu, uzupelnia zwykla dolewka.
    pub(super) fn drench(&mut self, turbine: f64, line: regen::Expansion, dt: f64) -> f64 {
        let k = self.spec;
        let steam = k.steam.max(1.0e-6);
        let w = &mut self.wet;
        let spins = self.speed > 0.3;
        if k.heater > 0.0 {
            // Bez pompy zasilajacej w rurkach nie ma cisnienia, wiec nic z nich nie tryska.
            let jet = JET * w.tube * (self.feed / (0.3 * steam)).clamp(0.0, 1.0);
            let calm = DROOP * (jet / SPARE).min(1.0);
            let net = if jet > SPARE { jet - SPARE } else { SPARE * ((calm - w.shell) / 0.1).clamp(-1.0, 1.0) };
            w.shell += net / SHELL * dt;
            // Pelny plaszcz oddaje nadmiar rura upustu, chyba ze jest zamknieta albo urwana.
            let open = self.bleed && self.snapped.is_none() && self.turbine_on;
            let over = if w.shell >= 1.0 && open { net.max(0.0) * steam } else { 0.0 };
            w.shell = w.shell.clamp(0.0, 1.0);
            w.back += (over - w.back) * (dt / 60.0).min(1.0);
            if spins { w.hits += w.back / ((JET - SPARE) * steam) * dt / HITS }
        }
        if k.split && (w.clog > 0.0 || w.sump > 0.0 || w.slip > 1.0e-6) {
            // Zatkany odplyw nie nadaza dopiero wtedy, gdy kropel jest wiecej niz to, co jeszcze przepuszcza.
            let full = dryer::caught(line).max(0.02);
            let (into, out) = (turbine / steam * full, DRAIN * full * (1.0 - w.clog));
            w.sump = (w.sump + ((into - out) / full).clamp(-1.0, 1.0) * dt / SUMP).clamp(0.0, 1.0);
            let slip = if w.sump >= 1.0 && into > 0.0 { ((into - out) / into).clamp(0.0, 1.0) } else { 0.0 };
            w.slip += (slip - w.slip) * (dt / 30.0).min(1.0);
            if spins { w.worn += w.slip * (turbine / steam).min(1.0) * dt / WEAR }
        }
        // Kazdy kilogram wody lopatki musza rozpedzic do swojej predkosci.
        let left = (1.0 - w.back / turbine.max(0.1 * steam)).max(0.0) * if k.split { dryer::spoiled(line, w.slip) } else { 1.0 };
        if w.ruin.is_none() && (w.hits >= 1.0 || w.worn >= 1.0) {
            let how = if w.hits >= 1.0 { Ruin::Water } else { Ruin::Blade };
            self.break_turbine(how);
        }
        left
    }
    /// Koniec turbiny. Rdzen jest caly, ale pradu z tego bloku nie bedzie przez wiele miesiecy.
    pub fn break_turbine(&mut self, how: Ruin) {
        if self.wet.ruin.is_some() { return }
        self.wet.ruin = Some((how, self.time));
        self.turbine_on = false;
        // Wal, ktory ociera o kadlub, staje od razu, a nie po godzinie.
        self.speed = self.speed.min(0.25);
        self.log(match how {
            Ruin::Water => "Woda niszczy turbinę: łamią się łopatki, wał jest zgięty",
            Ruin::Speed => "Turbina rozrywa się: obroty były o połowę za duże, a para nie dała się odciąć",
            Ruin::Blade => "Urwana łopatka przebija kadłub turbiny, płonie wodór z generatora",
        });
        // Przez dziure w kadlubie powietrze wpada do skraplacza.
        if how != Ruin::Water { self.air_leak = true }
        self.adrift = false;
    }
    /// Drgania lozysk turbiny [mm/s].
    pub fn tremor(&self) -> f64 {
        let w = &self.wet;
        if self.speed < 0.02 { return 0.0 }
        let flood = (w.back / (0.004 * self.spec.steam.max(1.0e-6))).min(1.0);
        self.speed * (HUM + 5.0 * flood + (ROUGH - HUM) * w.hits.max(w.worn.powi(2)).min(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plant::{Fit, Spec, BWR, PWR};

    /// Elektrownia z usterka, ktora od pierwszej godziny jest pelna.
    fn sick(k: Spec, tube: f64, clog: f64) -> Plant {
        let mut p = Plant::fitted(Spec { heater: 1.0, split: true, ..k }, Fit::EVEN);
        p.run(600.0);
        (p.wet.tube, p.wet.clog) = (tube, clog);
        p
    }
    fn say(p: &Plant) {
        println!("{:.0} min: {:.0} MW, woda {:.0} C, plaszcz {:.0}%, osuszacz {:.0}%, w turbinie {:.0} kg/s, krople {:.1}%, drgania {:.1}, uderzenia {:.2}, zuzycie {:.2}, {:?}", p.time / 60.0, p.electric, p.feed_temp, Wet::gauge(p.wet.shell), Wet::gauge(p.wet.sump), p.wet.back, 100.0 * p.dampness(), p.tremor(), p.wet.hits, p.wet.worn, p.wet.ruin);
    }

    #[test]
    fn woda_z_rurki_wraca_do_turbiny_a_zawor_ja_zatrzymuje() {
        std::thread::scope(|t| for k in [BWR, PWR] { for shut in [false, true] { t.spawn(move || {
            let mut p = sick(k, 1.0, 0.0);
            let (warm, mw) = (p.feed_temp, p.electric);
            say(&p);
            for n in 0..12 {
                p.run(900.0);
                say(&p);
                if n == 2 { assert!(p.wet.shell > 0.9 && p.feed_temp < warm - 6.0 && p.wet.ruin.is_none()); if shut { p.bleed = false } }
            }
            assert!(p.scram.is_none() || !shut, "{:?}", p.events);
            assert_eq!(p.wet.ruin.map(|r| r.0), (!shut).then_some(Ruin::Water));
            if shut { assert!(p.electric > 0.97 * mw && p.tremor() < 3.0, "{} z {mw}", p.electric) } else { assert!(p.electric == 0.0 && p.melted() == 0.0) }
        }); } });
    }

    #[test]
    fn zatkany_osuszacz_niszczy_lopatki_chyba_ze_pary_jest_malo() {
        std::thread::scope(|t| for (k, low) in [(BWR, false), (BWR, true), (PWR, false)] { t.spawn(move || {
            let mut p = sick(k, 0.0, 0.75);
            let (mw, damp) = (p.electric, p.dampness());
            say(&p);
            p.run(1800.0);
            say(&p);
            assert!(p.wet.sump == 1.0 && p.dampness() > damp + 0.05 && p.electric < 0.99 * mw);
            if low { p.target = 0.25 }
            for _ in 0..12 { p.run(1800.0); say(&p) }
            assert_eq!(p.wet.ruin.map(|r| r.0), (!low).then_some(Ruin::Blade));
            assert_eq!(p.melted(), 0.0);
        }); });
    }
}
