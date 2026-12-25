//! Dyzur: doba zmiennego zapotrzebowania, jedna ukryta usterka i ocena na koncu.

use crate::plant::{Plant, Spec};

pub const DAY: f64 = 24.0 * 3600.0;
/// Dyzur zaczyna sie o 18:00, na wieczornym szczycie.
const BEGIN: f64 = 18.0 * 3600.0;
/// Ile miasto chce co godzine od 18:00, jako czesc pelnej mocy.
const LOAD: [f64; 25] = [
    1.0, 0.98, 0.97, 0.93, 0.86, 0.77, 0.69, 0.64, 0.62, 0.61, 0.62, 0.66, 0.74, 0.83, 0.89, 0.90, 0.89, 0.87, 0.86, 0.84, 0.83, 0.85, 0.90, 0.96, 0.98,
];
/// Taka roznice (czesc pelnej mocy) siec wyrownuje sama.
pub const SLACK: f64 = 0.03;
/// Tyle trwa sprawdzenie jednego urzadzenia [s].
pub const CHECK: f64 = 20.0 * 60.0;
/// Co ile sekund zapamietujemy moc do wykresu.
const EVERY: f64 = 300.0;

/// Urzadzenie, do ktorego mozna wyslac ekipe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Gauge,
    Bypass,
    Cooling,
    Feed,
    Relief,
    /// PWR i CANDU: rurki wytwornicy i prysznic stabilizatora. Bor jest tylko w PWR, a moderator w CANDU.
    Tube,
    Spray,
    Acid,
    Bath,
    /// HTR.
    Helium,
    Blower,
}

impl Place {
    /// Piec miejsc, do ktorych mozna wyslac ekipe w tym reaktorze.
    pub fn list(k: &Spec) -> [Place; 5] {
        use Place::*;
        if k.gas.is_some() { return [Gauge, Feed, Cooling, Helium, Blower] }
        if k.heavy { return [Gauge, Cooling, Tube, Spray, Bath] }
        if k.primary.is_some_and(|l| l.boron > 0.0) { return [Gauge, Cooling, Tube, Spray, Acid] }
        [Gauge, Bypass, Cooling, Feed, Relief]
    }
    /// Te naprawde sie psuja; pozostale sa po to, zeby nie zgadywac.
    pub fn faults(k: &Spec) -> Vec<Place> {
        // W wytwornicy klamiacy czujnik niczego nie psuje, wiec tam zawsze jest zdrowy.
        let idle = |p: Place| matches!(p, Place::Feed | Place::Relief) || p == Place::Gauge && k.primary.is_some();
        Place::list(k).into_iter().filter(|p| !idle(*p)).collect()
    }

    pub fn name(self) -> &'static str {
        match self {
            Place::Gauge => "Czujnik poziomu wody",
            Place::Bypass => "Zawór obejścia turbiny",
            Place::Cooling => "Pompa chłodząca",
            Place::Feed => "Pompa zasilająca",
            Place::Relief => "Zawór bezpieczeństwa",
            Place::Tube => "Rurki wytwornicy pary",
            Place::Spray => "Prysznic stabilizatora",
            Place::Acid => "Zawór z roztworem boru",
            Place::Bath => "Zbiornik moderatora",
            Place::Helium => "Rury z helem",
            Place::Blower => "Dmuchawa helu",
        }
    }
    /// Co sie stalo i po czym dalo sie to poznac.
    pub fn truth(self) -> &'static str {
        match self {
            Place::Gauge => "Czujnik poziomu pokazywał coraz więcej wody, niż było naprawdę. Automat mu wierzył i dolewał za mało. Na rysunku woda opadała, a wskaźnik stał w miejscu.",
            Place::Bypass => "Zawór obejścia nie domykał się, choć panel pokazywał 0%. Część pary omijała turbinę: reaktor grzał jak zwykle, a prądu było mniej. Na rysunku w rurze obejścia płynęła para.",
            Place::Cooling => "Pompa chłodząca słabła, choć panel pokazywał, że pracuje. Skraplacz się grzał, próżnia była coraz gorsza i turbina dawała mniej prądu.",
            Place::Tube => "Pękła rurka w wytwornicy. Woda z reaktora przeciekała do pary i była promieniotwórcza. Wody w stabilizatorze ubywało, a obudowa była sucha.",
            Place::Spray => "Prysznic w stabilizatorze się nie domykał i skraplał parę. Ciśnienie w reaktorze spadało, choć grzałki pracowały cały czas.",
            Place::Acid => "Zawór przepuszczał do reaktora roztwór boru. Boru przybywało, choć automat go rozcieńczał. Bor pochłania neutrony, więc automat wyciągał pręty. Gdy nie ma już czego wyciągać, moc spada.",
            Place::Bath => "Ze zbiornika uciekała ciężka woda. Dopóki zakrywała rdzeń, nic się nie działo. Gdy jej poziom spada do 90%, automat wsuwa pręty.",
            Place::Helium => "Hel uciekał przez nieszczelną rurę, więc jego ciśnienie powoli spadało. Rzadki hel słabo chłodzi, dlatego poniżej 55 barów automat wyłącza reaktor.",
            Place::Blower => "Dmuchawa pchała coraz mniej helu. Kule robiły się coraz gorętsze, choć reaktor nie dawał więcej mocy. Gdy są za gorące, automat go wyłącza.",
            _ => "",
        }
    }
}

/// Za co odjeto punkty: opis, wartosc i ile.
pub type Line = (&'static str, String, f64);

pub struct Shift {
    /// Jakiej czesci pradu chce miasto o kazdej godzinie.
    pub load: Vec<f64>,
    /// Prad przy pelnej mocy [MW].
    pub full: f64,
    pub fault: Place,
    /// Dokad mozna wyslac ekipe.
    pub list: [Place; 5],
    luck: f64,
    pub from: f64,
    /// Cwiczenia z samouczka: bez oceny i bez konca. Po naprawie przychodzi druga usterka.
    drill: bool,
    then: Option<(Place, f64)>,
    pub fixed: Option<f64>,
    /// Ekipa w drodze: dokad i kiedy skonczy.
    pub team: Option<(Place, f64)>,
    pub wrong: usize,
    /// Prad w MWh: potrzebny, brakujacy i nadmiarowy.
    pub need: f64,
    pub short: f64,
    pub over: f64,
    pub scrams: usize,
    down: bool,
    bare: bool,
    pub trace: Vec<f32>,
    /// Przez jakis czas steruje program.
    pub piloted: bool,
    /// Reaktor zniszczony: ile sekund przed ekranem juz na to patrzymy.
    pub wreck: Option<f32>,
    pub done: bool,
}

/// Bez znalezienia usterki nie da sie zaliczyc dyzuru, chocby pradu nie zabraklo.
const MISSED: f64 = 45.0;
/// Kazda nastepna prozna wyprawa kosztuje o 5 punktow wiecej, zeby nie oplacalo sie jezdzic po kolei wszedzie.
fn waste(n: usize) -> f64 {
    2.5 * (n * (n + 1)) as f64
}

/// Mieszanie bitow: losy z jednego ziarna.
fn roll(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

impl Shift {
    pub fn new(mut seed: u64, full: f64) -> Self {
        let s = &mut seed;
        // Poczatek zostaje bez zmian, bo elektrownia rusza z pelnej mocy.
        let load = LOAD.iter().enumerate().map(|(n, l)| if n == 0 { *l } else { (l + 0.05 * (roll(s) - 0.5)).min(0.98) }).collect();
        let luck = roll(s);
        let from = 3600.0 * (3.0 + 11.0 * roll(s));
        Shift {
            load, full, fault: Place::Gauge, list: Place::list(&crate::plant::BWR), luck, from, drill: false, then: None,
            fixed: None, team: None, wrong: 0,
            need: 0.0, short: 0.0, over: 0.0,
            scrams: 0, down: false, bare: false,
            trace: vec![], piloted: false, wreck: None, done: false,
        }.fit(&crate::plant::BWR)
    }
    /// Dyzur w tym reaktorze: ten sam los, ale jego wlasne usterki.
    pub fn fit(mut self, k: &Spec) -> Self {
        let all = Place::faults(k);
        self.list = Place::list(k);
        self.fault = all[(self.luck * all.len() as f64) as usize];
        self
    }

    /// Dyzur na niby: stale zapotrzebowanie, najpierw nieszczelne obejscie, potem klamiacy czujnik.
    /// Pompa chlodzaca slabnie bardzo powoli, wiec w cwiczeniu psuje sie juz od poltorej godziny.
    pub fn drill(full: f64, fault: Place) -> Self {
        let (from, then) = if fault == Place::Cooling { (-5400.0, None) } else { (300.0, Some((Place::Gauge, 300.0))) };
        Shift { load: vec![0.8; 25], fault, from, drill: true, then, ..Self::new(0, full) }
    }

    /// Noc bez usterki: jest 22:00, od 23:00 do 4:00 miasto chce 30% pradu, a o 5:00 znowu calosci.
    pub fn night(p: &mut Plant) -> Self {
        p.time = 4.0 * 3600.0;
        let load = (0..25).map(|h| if (5..=10).contains(&h) { 0.3 } else { 1.0 }).collect();
        Shift { load, from: f64::INFINITY, ..Self::drill(p.electric, Place::Gauge) }
    }
    /// Wieczor bez usterki: jest po 21:30, a o 22:00 miasto zasypia i chce juz tylko 55% pradu.
    pub fn evening(p: &mut Plant) -> Self {
        p.time = 3.6 * 3600.0;
        Shift { load: (0..25).map(|h| if h < 4 { 1.0 } else { 0.55 }).collect(), from: f64::INFINITY, ..Self::drill(p.electric, Place::Gauge) }
    }
    /// Czy nic sie nie zepsuje, wiec ekipa jest niepotrzebna.
    pub fn quiet(&self) -> bool {
        self.from.is_infinite()
    }

    /// Ile pradu chce miasto po `t` sekundach dyzuru [MW].
    pub fn demand(&self, t: f64) -> f64 {
        let h = (t / 3600.0).clamp(0.0, 24.0);
        let n = (h as usize).min(23);
        self.full * (self.load[n] + (self.load[n + 1] - self.load[n]) * (h - n as f64))
    }
    /// Godzina na zegarze.
    pub fn clock(t: f64) -> String {
        let m = ((BEGIN + t) / 60.0) as u64 % 1440;
        format!("{:02}:{:02}", m / 60, m % 60)
    }
    /// Jakiej czesci pradu teraz brakuje miastu, ponad to, co wyrowna siec.
    pub fn lack(&self, p: &Plant) -> f64 {
        let d = self.demand(p.time);
        ((d - p.electric - SLACK * self.full) / d).clamp(0.0, 1.0)
    }

    pub fn send(&mut self, to: Place, now: f64) {
        if self.team.is_none() && !self.done { self.team = Some((to, now + CHECK)) }
    }

    /// Krok razem z krokiem modelu.
    pub fn step(&mut self, p: &mut Plant, dt: f64) {
        if self.done { return }
        p.wanted = Some(self.demand(p.time));
        self.piloted |= p.pilot.as_ref().is_some_and(|q| q.flies());
        if let Some(to) = p.crew.and_then(|c| c.ask).filter(|_| self.team.is_none()) {
            self.send(to, p.time);
            p.events.push((p.time, "Program wysyła ekipę"));
        }
        // --- usterka narasta powoli, zeby bylo co zauwazyc ---
        let age = if self.fixed.is_some() { 0.0 } else { (p.time - self.from).max(0.0) / 3600.0 };
        match self.fault {
            // Naprawiony czujnik wraca powoli: na nagly skok automat dolalby zimnej wody i zrobil SCRAM.
            Place::Gauge if self.fixed.is_some() => p.drift = (p.drift - 0.43 * p.spec.level * dt / 900.0).max(0.0),
            Place::Gauge => p.drift = 0.43 * p.spec.level * (age / 5.0).min(1.0),
            Place::Bypass => p.seep = 0.30 * (age / 1.5).min(1.0),
            Place::Tube => p.flaw.tube = 0.4 * (age / 4.0).min(1.0),
            Place::Spray => p.flaw.spray = 0.5 * (age / 6.0).min(1.0),
            Place::Acid => p.flaw.acid = 0.18 * (age / 3.0).min(1.0),
            Place::Blower => p.flaw.blower = 0.5 * (age / 4.0).min(1.0),
            // Po naprawie ekipa dolewa to, co ucieklo.
            Place::Bath if self.fixed.is_some() => p.bath.mass = (p.bath.mass + dt / 3600.0).min(1.0),
            Place::Bath => p.bath.mass = p.bath.mass.min(1.0 - 0.035 * age).max(0.0),
            Place::Helium if self.fixed.is_some() => p.bed.fill = (p.bed.fill + dt / 7200.0).min(1.0),
            Place::Helium => p.bed.fill = p.bed.fill.min(1.0 - 0.04 * age).max(0.0),
            _ => p.worn = 0.75 * (age / 3.0).min(1.0),
        }
        if let Some((to, end)) = self.team {
            if p.time >= end {
                self.team = None;
                if to == self.fault && end - CHECK >= self.from && self.fixed.is_none() {
                    self.fixed = Some(p.time);
                    p.events.push((p.time, "Ekipa znalazła usterkę i ją naprawiła"));
                    if let Some((next, wait)) = self.then.take() {
                        (p.drift, p.seep, p.worn) = (0.0, 0.0, 0.0);
                        (self.fault, self.from, self.fixed) = (next, p.time + wait, None);
                    }
                } else {
                    self.wrong += 1;
                    p.events.push((p.time, "Ekipa sprawdziła: tu wszystko działa"));
                }
            }
        }
        p.crew = (!self.quiet()).then(|| crate::pilot::Crew { at: self.team.map(|t| t.0), fixed: self.fixed.is_some(), ask: None });
        // --- rachunek ---
        let (d, slack, hours) = (self.demand(p.time), SLACK * self.full, dt / 3600.0);
        self.need += d * hours;
        self.short += (d - p.electric - slack).max(0.0) * hours;
        self.over += (p.electric - d - slack).max(0.0) * hours;
        if p.scram.is_some() && !self.down { self.scrams += 1 }
        self.down = p.scram.is_some();
        if p.bare() > 0.02 && !self.bare {
            self.bare = true;
            p.events.push((p.time, "Woda poniżej czubka rdzenia"));
        }
        if p.time >= self.trace.len() as f64 * EVERY { self.trace.push((p.electric / self.full) as f32) }
        if self.wreck.is_none() && (p.melted() > 0.0 || p.ruptured || p.exploded || p.shattered) { self.wreck = Some(0.0) }
        if p.time >= DAY && !self.drill { self.done = true }
    }
    /// Po zniszczeniu reaktora jest chwila, zeby zobaczyc, co sie stalo.
    pub fn watch(&mut self, dt: f32) {
        if let Some(t) = &mut self.wreck {
            *t += dt;
            if *t > 8.0 && !self.drill { self.done = true }
        }
    }

    pub fn lines(&self) -> Vec<Line> {
        let part = |v: f64| 100.0 * v / self.need.max(1.0);
        let pct = |v: f64| crate::app::num(part(v), 1) + "%";
        let mut v = vec![
            ("Miastu zabrakło prądu", pct(self.short), (2.0 * part(self.short)).min(60.0)),
            ("Prąd, którego nikt nie chciał", pct(self.over), (2.0 * part(self.over)).min(50.0)),
            ("Wyłączenia reaktora (SCRAM)", self.scrams.to_string(), 10.0 * self.scrams as f64),
            ("Ekipa wysłana na próżno", self.wrong.to_string(), waste(self.wrong)),
        ];
        if self.fixed.is_none() { v.push(("Usterka nieznaleziona", String::new(), MISSED)) }
        v
    }
    pub fn score(&self) -> u32 {
        if self.wreck.is_some() { return 0 }
        (100.0 - self.lines().iter().map(|l| l.2.round()).sum::<f64>()).max(0.0) as u32
    }
    pub fn verdict(&self) -> &'static str {
        match self.score() {
            _ if self.wreck.is_some() => "Reaktor zniszczony",
            90.. => "Wzorowy dyżur",
            75.. => "Dobry dyżur",
            60.. => "Dyżur zaliczony",
            _ => "Ciężki dyżur",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Fuel, Plan};
    use crate::run::Run;

    /// Gracz, ktory prowadzi suwak za zapotrzebowaniem; `find` po ilu godzinach od usterki wysyla ekipe.
    fn play(fault: Place, find: Option<f64>) -> Run {
        let plan = Plan::preset(Fuel::Bwr);
        let check = plan.check();
        let mut r = Run::new(&check, &plan).unwrap();
        let mut s = Shift::new(7, r.plant.electric);
        (s.fault, s.from) = (fault, 4.0 * 3600.0);
        while !s.done && s.wreck.is_none() {
            let p = &mut r.plant;
            if p.scram.is_none() && (p.time * 100.0).round() as u64 % 6000 == 0 {
                p.target = (p.target + 0.5 * (s.demand(p.time) - p.electric) / s.full).clamp(0.05, 1.0);
            }
            if find.is_some_and(|h| p.time > s.from + h * 3600.0) && s.fixed.is_none() { s.send(fault, p.time) }
            p.step();
            s.step(p, 0.01);
        }
        println!("{fault:?} {find:?}: {} pkt {:?} {:?} {:?}", s.score(), s.lines(), s.wreck, r.plant.events);
        r.shift = Some(s);
        r
    }

    #[test]
    fn uwazny_gracz_dostaje_duzo_a_slepy_malo() {
        std::thread::scope(|t| {
            for f in Place::faults(&crate::plant::BWR) {
                t.spawn(move || {
                    // Doba modelu trwa kilkanascie sekund, wiec oba dyzury licza sie naraz.
                    let (good, bad) = std::thread::scope(|t| {
                        let good = t.spawn(|| play(f, Some(1.0)).shift.unwrap());
                        let bad = play(f, None).shift.unwrap();
                        (good.join().unwrap(), bad)
                    });
                    assert!(good.score() >= 90 && good.scrams == 0 && good.fixed.is_some(), "{f:?} {}", good.score());
                    assert!(bad.score() < crate::order::PASS && bad.score() + 14 < good.score(), "{f:?} {} {}", bad.score(), good.score());
                });
            }
        });
    }

    /// Naprawa czujnika w wiekszym rdzeniu wywolywala SCRAM, bo wskazanie wracalo jednym skokiem.
    #[test]
    fn naprawa_czujnika_nie_wylacza_reaktora() {
        std::thread::scope(|t| {
            for from in [4.0, 7.0] {
                t.spawn(move || {
                    let plan = Plan::preset(Fuel::Bwr);
                    let mut p = plan.check().plant().unwrap();
                    let mut s = Shift::new(7, 1350.0);
                    (s.fault, s.from) = (Place::Gauge, from * 3600.0);
                    p.target = 1350.0 / 1385.0;
                    while p.time < s.from + 3.0 * 3600.0 {
                        if (p.time * 100.0).round() as u64 % 6000 == 0 { p.target = (p.target + 0.5 * (s.demand(p.time) - p.electric) / s.full).clamp(0.05, 1.0) }
                        if p.time > s.from + 3600.0 && s.fixed.is_none() { s.send(Place::Gauge, p.time) }
                        p.step();
                        s.step(&mut p, 0.01);
                    }
                    assert!(s.fixed.is_some() && p.drift == 0.0 && s.scrams == 0, "{from}: {} {:?}", p.drift, p.events);
                });
            }
        });
    }

    #[test]
    fn ekipa_w_zlym_miejscu_nic_nie_naprawia() {
        let plan = Plan::preset(Fuel::Bwr);
        let mut p = plan.check().plant().unwrap();
        let mut s = Shift::new(1, 1385.0);
        s.send(Place::Feed, 0.0);
        s.send(s.fault, 0.0);
        assert_eq!(s.team.unwrap().0, Place::Feed, "ekipa jest jedna");
        p.time = CHECK;
        s.step(&mut p, 0.01);
        assert!(s.team.is_none() && s.fixed.is_none() && s.wrong == 1);
    }

    /// Bez skutkow usterki i bez braku pradu tez trzeba ja znalezc. Jedna pomylka kosztuje malo, a jezdzenie po kolei duzo.
    #[test]
    fn zgadywanie_sie_nie_oplaca() {
        let mut s = Shift::new(1, 1385.0);
        s.need = 1.0;
        assert_eq!(s.score(), 55);
        assert!(s.score() < crate::order::PASS);
        s.fixed = Some(1.0);
        let after = [0, 1, 2, 3, 4, 5].map(|n| { s.wrong = n; s.score() });
        assert_eq!(after, [100, 95, 85, 70, 50, 25]);
    }

    /// Ten sam los w kazdym reaktorze trafia w jego wlasna usterke, a w BWR w te sama co zawsze.
    #[test]
    fn usterki_pasuja_do_reaktora() {
        use crate::plant::{BWR, HEAVY, PEBBLE, PWR};
        for (k, count) in [(BWR, 3), (PWR, 4), (HEAVY, 4), (PEBBLE, 3)] {
            let all = Place::faults(&k);
            assert!(all.len() == count && all.iter().all(|f| Place::list(&k).contains(f) && !f.truth().is_empty()), "{}", k.name);
            let seen: std::collections::HashSet<_> = (0..200).map(|n| Shift::new(n, 1.0).fit(&k).fault.name()).collect();
            assert_eq!(seen.len(), count, "{}", k.name);
        }
        // Liczby z opisow.
        assert!(Place::Helium.truth().contains(&format!("{:.0} barów", PEBBLE.primary.unwrap().low)));
    }

    #[test]
    fn kazdy_los_daje_sensowny_dyzur() {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..60 {
            let s = Shift::new(seed, 1385.0);
            assert!(s.load.iter().all(|l| (0.55..=1.0).contains(l)) && s.from < 14.1 * 3600.0);
            seen.insert(s.fault.name());
        }
        assert_eq!(seen.len(), 3);
        assert_eq!((Shift::clock(0.0), Shift::clock(6.5 * 3600.0)), ("18:00".into(), "00:30".into()));
    }
}
