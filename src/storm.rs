//! Burza na dyzurze: siec znika, a blok gasnie razem z nia albo zostaje na wlasnych potrzebach i sam budzi miasto.
//!
//! Przed burza jest czas na jedna probe. Zaciely sie zawory szybkie turbiny albo zawor obejscia: ktory, mowi data ostatniej proby.

use crate::plant::{Plant, Trip, Wires, STREETS};
use crate::shift::Place;

/// Tyle sekund po zerwaniu linie sa naprawione, a po tylu prad daje miastu inna elektrownia.
const MEND: f64 = 1800.0;
const RESCUE: f64 = 3.0 * 3600.0;
/// Blok, ktory zgasl, nie zalicza dyzuru: inaczej porazka konczylaby go wczesniej i taniej niz sukces. Nieudana proba kosztuje tyle samo co
/// zadna, zeby warto bylo probowac. Miasto obudzone przez kogos innego kosztuje, a przez ten blok daje punkty.
const DOWN: f64 = 45.0;
const LATE: f64 = 10.0;
const WOKEN: f64 = 10.0;
/// Tyle trwa jeszcze dyzur, w ktorym blok zgasl: nie ma tam juz nic do zrobienia.
const STAY: f64 = 600.0;
/// Tyle sekund po utracie sieci sprawdza prognoza: tyle trzeba, zeby zniknela proznia w za slabym skraplaczu.
const TRY: f64 = 150.0;
/// Najwyzej co tyle sekund gra liczy ja od nowa.
const AGAIN: f64 = 20.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Phase {
    /// Jeszcze nikt o burzy nie wie.
    Calm,
    Told,
    /// Siec nie dziala, blok zasila sam siebie.
    Dark,
    /// Blok zgasl: razem z siecia albo dopiero pozniej, gdy probowal zostac sam.
    Lost,
    Woken,
    /// Miasto obudzila inna elektrownia.
    Late,
}

/// Czego gra jeszcze nie powiedziala.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Gust {
    Told,
    Freed(Place),
    Fine(Place),
    Alone,
    Lost,
    Wires,
    Late,
    Woken,
}

/// Dlaczego blok nie zostal sam. Tym samym mowi prognoza przed burza i podsumowanie po niej.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Why {
    /// Reaktor stal juz przed burza.
    Early,
    /// Gracz nie wlaczyl pracy na wlasne potrzeby albo projekt nie ma obejscia.
    Plain,
    Missing,
    Stopper,
    Bypass,
    /// Obejscie ustawione recznie, za zamknietym zaworem albo z wylaczona regula.
    Shut,
    /// Cisnienie scisnelo pecherze i moc skoczyla, albo samo bylo za wysokie.
    Surge,
    Vacuum,
    Steam,
    Water,
    Manual,
    Other,
}
impl Why {
    /// `at`: kiedy zniknela siec.
    fn of(p: &Plant, at: f64) -> Why {
        let said = |t: &str| p.events.iter().any(|e| e.0 >= at && e.1 == t);
        if p.hung { return Why::Stopper }
        if p.bypass_stuck { return Why::Bypass }
        if said("Utrata próżni: turbina odcięta") { return Why::Vacuum }
        if said("Za mało pary: turbina zwalnia i nie ma czym zasilać pomp") { return Why::Steam }
        match p.scram.map(|s| s.0) {
            Some(Trip::Flux | Trip::Period | Trip::Pressure) if !p.vents() => Why::Shut,
            Some(Trip::Flux | Trip::Period | Trip::Pressure) => Why::Surge,
            Some(Trip::LevelLow | Trip::LevelHigh) => Why::Water,
            Some(Trip::Manual) => Why::Manual,
            _ => Why::Other,
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Why::Early => "Reaktor był wyłączony już przed burzą, więc blok nie mógł zostać sam.",
            Why::Plain => "Praca na własne potrzeby była wyłączona, więc blok zgasł razem z siecią. Włączona pozwala mu zostać na małej mocy.",
            Why::Missing => "Ten blok nie ma obejścia turbiny, więc para nie miała dokąd iść. Dobuduj rurę z zaworem od pary do skraplacza.",
            Why::Stopper => "Zawory szybkie się zacięły, więc para rozpędziła turbinę.",
            Why::Bypass => "Zawór obejścia się zaciął, więc para nie miała dokąd iść.",
            Why::Shut => "Obejście nie działało samo, bo jego automat był wyłączony, więc para nie miała dokąd iść.",
            Why::Surge => "Obejście nie zdążyło zabrać całej pary. Ciśnienie skoczyło, ścisnęło pęcherze pary w rdzeniu, a wtedy moc urosła i automat wyłączył reaktor. Pomaga mniejsza moc przed burzą albo większy zbiornik reaktora.",
            Why::Vacuum => "Skraplacz nie skroplił całej pary z obejścia, więc zniknęła próżnia i automat odciął turbinę. Pomaga mniejsza moc przed burzą albo większy skraplacz i chłodnia.",
            Why::Steam => "Turbinie zabrakło pary: zwolniła i pompy straciły prąd. Najpierw podnieś moc, a dzielnice przyłączaj wtedy, gdy zapas pary jest większy niż to, czego chcą.",
            Why::Water => "Poziom wody w reaktorze uciekł poza granice i automat go wyłączył. Pomaga mniejsza moc przed burzą.",
            Why::Manual => "Reaktor został wyłączony ręcznie, więc blok stracił własny prąd.",
            Why::Other => "Automat wyłączył reaktor, więc blok stracił własny prąd.",
        }
    }
    /// Krotko na tablicy: co zrobic, zanim przyjdzie burza.
    pub fn advice(self) -> &'static str {
        match self {
            Why::Vacuum => "za słaby skraplacz: zmniejsz moc",
            Why::Steam => "za mało pary: podnieś moc",
            Why::Shut => "włącz automat obejścia",
            Why::Early | Why::Manual => "reaktor jest wyłączony",
            _ => "przy tej mocy zgaśnie: zmniejsz ją",
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Storm {
    pub phase: Phase,
    /// Kiedy gra o niej mowi i kiedy znika siec.
    pub told: f64,
    pub at: f64,
    /// Co sie zacielo i ile miesiecy temu sprawdzano zawory szybkie i obejscie.
    stuck: Place,
    pub months: [u32; 2],
    /// Co ekipa sprawdzila przed burza.
    pub seen: [bool; 2],
    /// Czy blok mial zostac sam, i kiedy sie to skonczylo.
    pub tried: bool,
    pub end: Option<f64>,
    pub news: Option<Gust>,
    /// Czy blok ma obejscie turbiny. Bez niego nie moze zostac sam.
    pub able: bool,
    /// Reszta doby doliczona juz do zapotrzebowania.
    pub billed: bool,
    /// Dlaczego blok zgasl.
    #[serde(default)]
    pub why: Option<Why>,
    /// Co zawiodloby teraz, choc wszystkie zawory sa sprawne, i przy jakich nastawach to policzono.
    #[serde(default)]
    pub risk: Option<Why>,
    #[serde(default)]
    asked: Option<[f64; 5]>,
}

/// Urzadzenia, ktore da sie sprawdzic przed burza.
pub const TESTS: [Place; 2] = [Place::Stopper, Place::Bypass];

impl Storm {
    /// `luck`: kiedy przyjdzie, ile wczesniej wiadomo, co sie zacielo i kiedy byly proby.
    pub fn new(luck: [f64; 4], able: bool) -> Self {
        let at = 3600.0 * (1.5 + 3.0 * luck[0]);
        // Na dwie proby po 20 minut nie starczy czasu.
        let told = at - 60.0 * (26.0 + 12.0 * luck[1]);
        let stuck = if luck[2] < 0.5 || !able { Place::Stopper } else { Place::Bypass };
        let old = 11 + (8.0 * luck[3]) as u32;
        let new = 1 + (3.0 * luck[3]) as u32;
        Storm { phase: Phase::Calm, told, at, stuck, months: if stuck == Place::Stopper { [old, new] } else { [new, old] }, seen: [false; 2], tried: false, end: None, news: None, able, billed: false, why: None, risk: None, asked: None }
    }
    /// Kiedy linie beda naprawione.
    pub fn mended(&self) -> f64 {
        self.at + MEND
    }
    /// Gracz ma teraz co robic, wiec pod rysunkiem zamiast wykresu stoi tablica.
    pub fn board(&self) -> bool {
        matches!(self.phase, Phase::Told | Phase::Dark)
    }
    /// Siec stoi albo blok zgasl, wiec miasto nie liczy brakow.
    pub fn excused(&self) -> bool {
        matches!(self.phase, Phase::Dark | Phase::Lost)
    }
    pub fn places(&self) -> &'static [Place] {
        match self.phase { Phase::Told if self.able => &TESTS, Phase::Told => &TESTS[..1], _ => &[] }
    }
    /// Jaka czesc miasta ma prad.
    pub fn lit(&self, p: &Plant) -> f64 {
        match self.phase {
            Phase::Dark => p.streets.len() as f64 / STREETS as f64,
            Phase::Lost => self.end.map_or(1.0, |t| ((p.time - t - MEND) / 900.0).clamp(0.0, 1.0)),
            _ => 1.0,
        }
    }
    fn part(&mut self, p: &mut Plant, on: bool) {
        match self.stuck { Place::Stopper => p.hung = on, _ => p.bypass_stuck = on }
    }
    /// Ekipa doszla na miejsce.
    pub fn check(&mut self, to: Place, p: &mut Plant) -> bool {
        let Some(n) = TESTS.iter().position(|t| *t == to).filter(|_| self.phase == Phase::Told) else { return false };
        let bad = self.stuck == to && !self.seen[n];
        self.seen[n] = true;
        p.events.push((p.time, if bad { "Ekipa rozruszała zacięty zawór" } else { "Próba udana: zawór działa" }));
        self.news = Some(if bad { Gust::Freed(to) } else { Gust::Fine(to) });
        true
    }
    /// Gra probuje na kopii elektrowni, co bedzie po utracie sieci. O zacietych zaworach nic nie zdradza: zaklada, ze dzialaja.
    fn foresee(&mut self, p: &Plant) {
        if !self.able { return self.risk = Some(Why::Missing) }
        let now = [p.power() / p.spec.rated, p.bypass_auto as u8 as f64, p.bypass_set, p.isolate as u8 as f64 + 2.0 * p.scram.is_some() as u8 as f64, p.time / AGAIN];
        if self.asked.is_some_and(|q| now[4] < q[4] + 1.0 || q.iter().zip(&now).take(4).all(|(a, b)| (a - b).abs() < 0.03)) { return }
        self.asked = Some(now);
        self.risk = if p.scram.is_some() || !p.grid { Some(Why::Early) } else {
            let mut q = p.clone();
            (q.pilot, q.house, q.hung, q.bypass_stuck) = (None, true, false, false);
            q.sever(Wires::Down);
            while q.alone.is_some() && q.time < p.time + TRY { q.step() }
            q.alone.is_none().then(|| Why::of(&q, p.time))
        };
    }
    /// Krok razem z krokiem modelu. `street`: ile pradu chce zwykle jedna dzielnica [MW].
    pub fn step(&mut self, p: &mut Plant, street: f64) {
        match self.phase {
            Phase::Calm if p.time >= self.told => {
                (self.phase, self.news) = (Phase::Told, Some(Gust::Told));
                self.foresee(p);
            }
            Phase::Told if p.time >= self.at => {
                let n = (self.stuck == Place::Bypass) as usize;
                if !self.seen[n] { self.part(p, true) }
                self.tried = p.house && self.able && p.grid && p.scram.is_none();
                if !self.tried { self.why = Some(if p.scram.is_some() || !p.grid { Why::Early } else if self.able { Why::Plain } else { Why::Missing }) }
                p.sever(Wires::Down);
                (self.phase, self.news) = if p.alone.is_some() { (Phase::Dark, Some(Gust::Alone)) } else { (Phase::Lost, Some(Gust::Lost)) };
                if self.phase == Phase::Lost { self.end = Some(p.time) }
            }
            Phase::Dark if p.grid => {
                (self.phase, self.news, self.end) = (Phase::Woken, Some(Gust::Woken), Some(p.time));
                p.house = false;
            }
            Phase::Told => self.foresee(p),
            Phase::Dark if p.alone.is_none() => {
                self.why = Some(Why::of(p, self.at));
                (self.phase, self.news, self.end) = (Phase::Lost, Some(Gust::Lost), Some(p.time));
            }
            Phase::Dark => {
                p.street = street;
                if p.wires == Wires::Down && p.time >= self.at + MEND { (p.wires, self.news) = (Wires::Dead, Some(Gust::Wires)) }
                if p.time >= self.at + RESCUE && p.streets.len() < STREETS {
                    p.wires = Wires::Live;
                    (self.phase, self.news, self.end) = (Phase::Late, Some(Gust::Late), Some(p.time));
                    p.streets.clear();
                }
            }
            _ => {}
        }
    }
    /// Ile sekund cale miasto albo jego czesc nie mialy pradu, gdy juz wiadomo.
    pub fn dark(&self) -> Option<f64> {
        let end = self.end? + if self.phase == Phase::Lost { MEND } else { 0.0 };
        Some(end - self.at)
    }
    /// Kiedy konczy sie dyzur, w ktorym blok zgasl.
    pub fn stops(&self) -> Option<f64> {
        self.end.filter(|_| self.phase == Phase::Lost).map(|t| t + STAY)
    }
    pub fn line(&self) -> Option<crate::shift::Line> {
        Some(match self.phase {
            Phase::Lost if self.tried => ("Praca na własne potrzeby się nie udała", String::new(), DOWN),
            Phase::Lost => ("Blok zgasł razem z siecią", String::new(), DOWN),
            Phase::Late => ("Miasto obudziła inna elektrownia", String::new(), LATE),
            Phase::Woken => ("Miasto obudził twój blok", String::new(), -WOKEN),
            _ => return None,
        })
    }
    /// Co bylo zepsute i co z tego wynika.
    pub fn truth(&self) -> &'static str {
        let n = (self.stuck == Place::Bypass) as usize;
        match (self.stuck, self.seen[n]) {
            (_, true) => "Zacięty był zawór, którego najdłużej nikt nie sprawdzał. Ekipa rozruszała go przed burzą. Takie urządzenia stoją miesiącami bez ruchu, dlatego w prawdziwych elektrowniach regularnie się je próbuje.",
            (Place::Stopper, _) => "Zawory szybkie turbiny się zacięły, a od ostatniej próby minęło najwięcej czasu. Gdy zniknęło obciążenie, nic nie odcięło pary i turbina się rozpędziła. Trzeba było wysłać do nich ekipę przed burzą.",
            _ => "Zawór obejścia się zaciął, a od ostatniej próby minęło najwięcej czasu. Bez obejścia para nie ma dokąd iść, gdy turbina przestaje ją brać, więc blok nie mógł zostać sam. Trzeba było wysłać tam ekipę przed burzą.",
        }
    }
    /// Co pokazal ten dyzur.
    pub fn lesson(&self) -> Option<&'static str> {
        Some(match self.phase {
            Phase::Woken => "Blok zasilał sam siebie, a potem przyłączył miasto po jednej dzielnicy. Tak odbudowuje się sieć po wielkiej awarii.",
            Phase::Late => "Blok został na własnych potrzebach, ale nie obudził miasta w 3 godziny. Zrobił to ktoś inny.",
            // O zacietym zaworze mowi juz `truth`.
            Phase::Lost => return self.why.filter(|w| !matches!(w, Why::Stopper | Why::Bypass)).map(Why::text),
            _ => return None,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::plan::{Fuel, Plan};
    use crate::shift::Shift;

    /// Co robi gracz: czy wlacza prace na wlasne potrzeby, co kaze sprawdzic i na ile podnosi moc przed budzeniem miasta.
    fn play(f: Fuel, luck: f64, house: bool, test: Option<Place>, wake: Option<f64>) -> (Shift, Plant) {
        guard(&Plan::ready(f), f.spec().name, luck, house, test, wake, false)
    }
    fn guard(plan: &Plan, name: &str, luck: f64, house: bool, test: Option<Place>, wake: Option<f64>, flow: bool) -> (Shift, Plant) {
        let mut p = plan.check().plant().unwrap();
        p.by_flow = flow;
        p.run(1.0);
        let mut s = Shift::new(7, 0.97 * p.electric).fit(&p.spec).blown([0.2, 0.5, luck, 0.5], true);
        let mut last = 0.0;
        while !s.done && s.wreck.is_none() {
            let phase = s.storm.as_ref().unwrap().phase;
            if (p.time * 100.0).round() as u64 % 6000 == 0 {
                match phase {
                    Phase::Told => { p.house = house; if let Some(t) = test.filter(|_| s.team.is_none() && s.storm.as_ref().unwrap().seen == [false; 2]) { s.send(t, p.time) } }
                    Phase::Dark => if let Some(v) = wake.filter(|_| p.wires == Wires::Dead) {
                        p.target = v;
                        if p.time > last + 240.0 { if last > 0.0 { p.sync() } last = p.time }
                    },
                    _ => {}
                }
                if phase != Phase::Dark {
                    if phase == Phase::Late && !p.grid { p.sync() }
                    p.target = (p.target + 0.5 * (s.demand(p.time) - p.electric) / s.full).clamp(0.05, 1.0);
                }
            }
            p.step();
            s.step(&mut p, 0.01);
            s.storm.as_mut().unwrap().news = None;
        }
        println!("{name} {luck} {house} {test:?} {wake:?}: {} {:?} {:?}\n{:?}", s.score(), s.storm.as_ref().unwrap().phase, s.lines(), p.events);
        (s, p)
    }

    /// Elektrownie takie, jakie powstaja w zleceniach: wzorcowe, rozbudowane i ta z oceny gry, w ktorej urosl rdzen, a zbiornik zostal.
    pub(crate) fn built() -> Vec<(String, Plan)> {
        use crate::order::{tests::{grown, solved}, prior, CITY, ORDERS};
        let mut v: Vec<(String, Plan)> = [("mala z oceny", include_str!("../tests/bwr-515.json")), ("z oceny", include_str!("../tests/bwr-1381.json"))].map(|(n, t)| (n.into(), Plan::load(t).unwrap())).into();
        for (n, o) in ORDERS.iter().enumerate() {
            if o.fuel == Fuel::Pebble { continue }
            v.push((format!("wzor {n} {}", o.name), solved(n)));
            if let Some(m) = prior(n).filter(|_| n >= CITY) { v.push((format!("rozbudowa {n} {}", o.name), grown(&solved(m), n))) }
        }
        v
    }
    /// Prognoza i to, co stalo sie naprawde: w tej elektrowni, przy tej mocy, ze sprawnymi zaworami.
    fn drop(p: &Plant) -> (Option<Why>, Option<Why>, f64) {
        let mut q = Storm::new([0.0; 4], true);
        q.foresee(p);
        let mut p = p.clone();
        p.house = true;
        let (at, mut top) = (p.time, 0.0f64);
        p.sever(Wires::Down);
        while p.time < at + 1200.0 && p.alone.is_some() { p.step(); top = top.max(p.neutrons) }
        (q.risk, p.alone.is_none().then(|| Why::of(&p, at)), top)
    }
    fn settled(plan: &Plan, part: f64, flow: bool) -> Plant {
        let mut p = plan.check().plant().unwrap();
        (p.target, p.by_flow) = (part, flow);
        p.run(1800.0);
        p
    }
    /// Przyczyna porazki z oceny: obejscie czekalo, az cisnienie urosnie. W malym zbiorniku duzy rdzen zdazyl przedtem przekroczyc 113% mocy.
    #[test]
    fn elektrownie_ze_zlecen_zostaja_same_przy_kazdej_mocy() {
        std::thread::scope(|t| for (name, plan) in built() { t.spawn(move || for part in [1.0, 0.75, 0.45] {
            for flow in [false, true] {
                let p = settled(&plan, part, flow);
                if flow && !p.streams() { continue }
                let (risk, why, top) = drop(&p);
                println!("{name} {part} {flow}: {top:.2}");
                assert!(risk.is_none() && why.is_none() && top < 1.13, "{name} przy {part}, przeplyw {flow}: {risk:?} {why:?} {top}");
            }
        }); });
    }
    /// Czego brakuje w projekcie, gra mowi przed burza i to samo wychodzi po niej, a jej rada pomaga.
    #[test]
    fn prognoza_zna_prawdziwy_powod() {
        use crate::plan::Kind;
        let base = built().remove(1).1;
        let cut = |kind: Kind, wide: f32| {
            let mut p = base.clone();
            let i = p.items.iter_mut().find(|i| i.kind == kind).unwrap();
            (i.at[0], i.size[0]) = (i.at[0] + (i.size[0] - wide) / 2.0, wide);
            p
        };
        // Zbiornik tak waski jak rdzen, a potem chlodnia o polowe za mala.
        for (plan, bad, good, why) in [(cut(Kind::Vessel, 90.0), 1.0, 0.75, Why::Surge), (cut(Kind::Tower, 120.0), 0.6, 0.35, Why::Vacuum)] {
            let (a, b) = (drop(&settled(&plan, bad, false)), drop(&settled(&plan, good, false)));
            println!("{why:?}: {a:?} {b:?}");
            assert!(a.0 == Some(why) && a.1 == Some(why) && b.0.is_none() && b.1.is_none(), "{why:?}: {a:?} {b:?}");
        }
        let mut p = settled(&base, 0.8, false);
        (p.bypass_auto, p.bypass_set) = (false, 0.0);
        assert_eq!(&drop(&p).0, &Some(Why::Shut));
        // O zacietym zaworze prognoza nic nie zdradza.
        (p.bypass_auto, p.bypass_stuck, p.hung) = (true, true, true);
        assert_eq!(drop(&p).0, None);
        let mut q = Storm::new([0.0; 4], false);
        q.foresee(&p);
        assert_eq!(q.risk, Some(Why::Missing));
    }
    #[test]
    fn budzi_miasto_we_wlasnej_elektrowni() {
        let all = built();
        std::thread::scope(|t| for (name, plan) in &all[..2] { for flow in [false, true] { t.spawn(move || {
            let (s, _) = guard(plan, name, 0.2, true, Some(Place::Stopper), Some(0.95), flow);
            assert!(s.score() >= 95 && s.storm.unwrap().phase == Phase::Woken, "{name} {flow}");
        }); } });
    }
    /// Kto sprawdzil wlasciwy zawor i podniosl moc przed budzeniem miasta, ma prawie komplet. Kto zgasnie, nie zalicza dyzuru, wiec porazka nie jest skrotem.
    #[test]
    fn burza_nagradza_przygotowanie_a_nie_szczescie() {
        let run = |f, luck, house, test, wake| move || { let (s, p) = play(f, luck, house, test, wake); (s.score(), s.storm.unwrap().phase, p.wet.ruin.is_some()) };
        std::thread::scope(|t| {
            let good: Vec<_> = [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy].map(|f| t.spawn(run(f, 0.2, true, Some(Place::Stopper), Some(0.95)))).into_iter().collect();
            let bypass = t.spawn(run(Fuel::Bwr, 0.8, true, Some(Place::Bypass), Some(0.95)));
            let plain = t.spawn(run(Fuel::Bwr, 0.2, false, Some(Place::Stopper), None));
            let burst = t.spawn(run(Fuel::Bwr, 0.2, true, None, None));
            let wrong = t.spawn(run(Fuel::Bwr, 0.8, true, Some(Place::Stopper), None));
            let idle = t.spawn(run(Fuel::Bwr, 0.2, true, Some(Place::Stopper), None));
            let weak = t.spawn(run(Fuel::Bwr, 0.2, true, Some(Place::Stopper), Some(0.35)));
            for g in good { let g = g.join().unwrap(); assert!(g.0 >= 95 && g.1 == Phase::Woken, "{g:?}") }
            let r = bypass.join().unwrap();
            assert!(r.0 >= 95 && r.1 == Phase::Woken, "{r:?}");
            let plain = plain.join().unwrap();
            assert!((45..=55).contains(&plain.0) && plain.1 == Phase::Lost && !plain.2, "{plain:?}");
            let burst = burst.join().unwrap();
            assert!(burst.0 < 15 && burst.2, "{burst:?}");
            for (name, r) in [("zly zawor", wrong.join().unwrap()), ("mala moc", weak.join().unwrap())] { assert!((45..=55).contains(&r.0) && r.1 == Phase::Lost, "{name} {r:?}") }
            let idle = idle.join().unwrap();
            assert!(idle.1 == Phase::Late && (crate::order::PASS + 20..95).contains(&idle.0), "{idle:?}");
        });
    }
    /// Burza zastepuje zwykla usterke mniej wiecej w co trzecim dyzurze, a zawsze starcza czasu na jedna probe i nigdy na dwie.
    #[test]
    fn burza_przychodzi_czasem_i_daje_czas_na_jedna_probe() {
        let k = &crate::plant::BWR;
        let all: Vec<Shift> = (0..300u64).map(|n| Shift::new(n * 7919, 1000.0).stormy(n * 7919, true, k)).collect();
        let some: Vec<&Storm> = all.iter().filter_map(|s| s.storm.as_ref()).collect();
        assert!((70..130).contains(&some.len()), "{}", some.len());
        for q in &some {
            let left = q.at - q.told;
            assert!(left > crate::shift::CHECK + 300.0 && left < 2.0 * crate::shift::CHECK, "{left}");
            let n = (q.stuck == Place::Bypass) as usize;
            assert!(q.months[n] > q.months[1 - n] + 6);
        }
        assert!(some.iter().any(|q| q.stuck == Place::Bypass) && some.iter().any(|q| q.stuck == Place::Stopper));
    }
}
