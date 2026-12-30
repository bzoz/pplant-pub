//! Dwie lekcje programowania o pamieci: porownywanie teraz z przedtem i suma, a potem noc, ktora prowadzi sam program.
//! Kazda wersja programu jedzie na sucho (`Dry`): sztuczne wskazniki sa dopasowane do modelu, pilnuje tego test `suche_noce_sa_jak_prawdziwe`.

use super::code::{city, crew, duty, flown, heeds, CUT};
use super::*;
use crate::pilot::{fly, Crew, Pilot};
use crate::shift::Place as Spot;
use std::cell::OnceCell;

const HOUR: f64 = 3600.0;
/// Lekcje zaczynaja sie o 23:00 [s od 18:00].
const LATE: f64 = 5.0 * HOUR;

macro_rules! text {
    ($f:literal) => { [include_str!(concat!("../assets/programy/", $f, ".py")), include_str!(concat!("../assets/programy/", $f, "_en.py"))] };
}
const FOLLOW: [&str; 2] = ["def krok(e):\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc", "def step(e):\n    e.target = e.demand / e.full_power"];
const TICKS: [&str; 2] = [
    "sekundy = 0\ndef krok(e):\n    global sekundy\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc\n    sekundy += 1\n    print(sekundy)",
    "seconds = 0\ndef step(e):\n    global seconds\n    e.target = e.demand / e.full_power\n    seconds += 1\n    print(seconds)",
];
const CHANGE: [&str; 2] = [
    "sekundy = 0\nprzedtem = 0\ndef krok(e):\n    global sekundy, przedtem\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc\n    sekundy += 1\n    if sekundy % 300 == 0:\n        zmiana = e.proznia - przedtem\n        print(round(zmiana, 2))\n        przedtem = e.proznia",
    "seconds = 0\nbefore = 0\ndef step(e):\n    global seconds, before\n    e.target = e.demand / e.full_power\n    seconds += 1\n    if seconds % 300 == 0:\n        change = e.vacuum - before\n        print(round(change, 2))\n        before = e.vacuum",
];
/// Nazwy miejsc maja polskie litery, wiec te programy sa w plikach obok gotowych.
const RISES: [&str; 2] = text!("lekcja_zmiana");
const SUMS: [&str; 2] = text!("lekcja_bilans");
const VALVE: [&str; 2] = text!("lekcja_noc_zawor");
const VALVE_PUMP: [&str; 2] = text!("lekcja_noc_pompa");

// ---------------------------------------------------------------- proby na sucho

/// Cisnienie w skraplaczu [kPa] po 20 minutach stalej pracy: wiersze to moc 50-100%, a kolumny to zuzycie pompy.
const KPA: [[f64; 7]; 6] = [
    [5.2, 5.6, 6.1, 6.7, 8.3, 12.3, 26.0],
    [6.1, 6.6, 7.3, 8.2, 10.6, 16.8, 38.0],
    [7.3, 8.0, 8.9, 10.2, 13.4, 22.7, 45.0],
    [8.6, 9.6, 10.8, 12.4, 17.0, 30.2, 45.0],
    [10.2, 11.3, 12.8, 15.1, 21.4, 39.3, 45.0],
    [11.7, 13.2, 15.0, 17.6, 25.3, 40.3, 45.0],
];
const WEAR: [f64; 7] = [0.0, 0.1, 0.2, 0.3, 0.45, 0.6, 0.75];
fn kpa(heat: f64, worn: f64) -> f64 {
    let h = ((heat - 0.5) * 10.0).clamp(0.0, 5.0);
    let r = (h as usize).min(4);
    let c = WEAR.iter().rposition(|w| *w <= worn).unwrap_or(0).min(5);
    let (x, y) = (h - r as f64, ((worn - WEAR[c]) / (WEAR[c + 1] - WEAR[c])).min(1.0));
    let row = |r: usize| KPA[r][c] + (KPA[r][c + 1] - KPA[r][c]) * y;
    row(r) + (row(r + 1) - row(r)) * x
}

/// Sztuczna elektrownia: co sekunde dostaje wskazniki, a program nia rusza.
struct Fake {
    p: Plant,
    heard: u64,
    /// Liczby, ktore program wypisal w ostatnim wywolaniu.
    says: Vec<f64>,
}
impl Fake {
    fn new(text: &str, p: &Plant) -> Self {
        let mut p = p.clone();
        p.pilot = Some(Box::new(Pilot::new(text)));
        (p.scram, p.air, p.time, p.target) = (None, 0.0, 25_000.0, 0.6);
        (p.wanted, p.crew) = (Some(0.6 * p.full), Some(Crew { at: None, fixed: false, ask: None }));
        let mut f = Fake { p, heard: 0, says: vec![] };
        f.gauge(0.6, 6.1, 0.0);
        f
    }
    /// Moc i prad jako czesc pelnych, cisnienie w skraplaczu [kPa] i o ile wiecej pary wyplywa, niz wplywa wody [kg/s].
    fn gauge(&mut self, heat: f64, vacuum: f64, loss: f64) {
        let p = &mut self.p;
        p.condenser.s.p = vacuum / 100.0;
        p.steam = 912.0 + 2426.0 * (heat - 0.5);
        p.feed = p.steam - loss;
        p.electric = heat * p.full;
        // Cieplo rozpadu zostaje z prawdziwej elektrowni, a moc ma byc taka, jak trzeba.
        let mut at = |n: f64| { p.neutrons = n; p.power() };
        let (low, high) = (at(0.0), at(1.0));
        p.neutrons = (heat * p.spec.rated - low) / (high - low);
    }
    /// Falsz, gdy program stanal na bledzie.
    fn step(&mut self) -> bool {
        self.p.time += 1.0;
        fly(&mut self.p);
        let Some(q) = self.p.pilot.as_ref().filter(|q| q.flies()) else { return false };
        let new = (q.said() - self.heard) as usize;
        self.heard = q.said();
        let lines = q.lines();
        self.says = lines[lines.len().saturating_sub(new)..].iter().flat_map(|t| numbers(t)).collect();
        true
    }
}
fn numbers(line: &str) -> Vec<f64> {
    line.split_whitespace().filter_map(|w| w.trim_matches(|c: char| !c.is_ascii_digit() && c != '-').parse().ok()).collect()
}

const HALTS: &str = "Program zatrzymuje się na błędzie. Popraw czerwoną linię.";

/// Czego jeszcze brakuje programowi, po kolei. Liczy sie dopiero wtedy, gdy krok o to pyta, i tylko raz na wersje programu.
#[derive(Default)]
pub struct Memory {
    base: Option<Box<Plant>>,
    flaws: [OnceCell<Option<&'static str>>; 9],
}
/// Kolejne proby.
const COUNTS: usize = 0;
const COMPARES: usize = 1;
const RISING: usize = 2;
const TOTALS: usize = 3;
const LYING: usize = 4;
const CALM: usize = 5;
const LEAKY: usize = 6;
const WORN: usize = 7;
const BLIND: usize = 8;

impl Memory {
    pub fn new(p: &Plant) -> Self {
        Memory { base: Some(Box::new(p.clone())), flaws: Default::default() }
    }
}
impl Dry {
    /// Pierwsza z tych prob, ktorej program nie zdal, i rada.
    pub fn flaw(&self, tests: &[usize]) -> Option<&'static str> {
        tests.iter().find_map(|&n| *self.memory.flaws[n].get_or_init(|| {
            let Some(p) = &self.memory.base else { return Some(HALTS) };
            match n {
                COUNTS => counts(&self.text, p),
                COMPARES => compares(&self.text, p),
                TOTALS => totals(&self.text, p),
                RISING if !heeds(self) => Some(STRAY),
                RISING => rising(&self.text, p),
                LYING => lying(&self.text, p),
                CALM => calm(&self.text, p),
                LEAKY => leaky(&self.text, p),
                WORN => weary(&self.text, p),
                _ => blind(&self.text, p),
            }
        }))
    }
    fn passes(&self, tests: &[usize]) -> bool {
        self.flaw(tests).is_none()
    }
}

/// Licznik pokazuje, od ilu sekund dziala program. Zegar elektrowni pokazuje co innego.
fn counts(text: &str, p: &Plant) -> Option<&'static str> {
    let mut f = Fake::new(text, p);
    let mut seen = [vec![], vec![]];
    for n in 1..=120 {
        if !f.step() { return Some(HALTS) }
        if n % 60 == 0 { seen[n / 60 - 1] = f.says.clone() }
    }
    let near = |k: usize, v: f64| seen[k].iter().any(|x| (x - v).abs() <= 1.0);
    if near(0, 60.0) && near(1, 120.0) { return None }
    Some(if seen[1].is_empty() {
        "Program nic nie wypisuje. Na końcu dopisz print(sekundy), z takim samym wcięciem jak linia wyżej."
    } else if near(0, 1.0) && near(1, 1.0) {
        "Licznik stoi w miejscu. Gra co sekundę zaczyna krok od początku, więc linia sekundy = 0 kasuje go za każdym razem. Przenieś ją nad def."
    } else {
        "To nie jest liczba sekund od startu programu. Zacznij od zera i co sekundę dodawaj 1: sekundy += 1."
    })
}

/// Cisnienie stoi, potem rosnie, potem spada, po 25 minut. Wypisana zmiana ma miec za kazdym razem dobry znak.
fn compares(text: &str, p: &Plant) -> Option<&'static str> {
    let mut f = Fake::new(text, p);
    let (mut last, mut many) = ([vec![], vec![], vec![]], 0);
    for n in 0..4500 {
        let t = n as f64 / 300.0;
        f.gauge(0.6, 6.1 + if n < 1500 { 0.0 } else if n < 3000 { 0.5 * (t - 5.0) } else { 2.5 - 0.4 * (t - 10.0) }, 0.0);
        if !f.step() { return Some(HALTS) }
        if !f.says.is_empty() { (last[n / 1500], many) = (std::mem::take(&mut f.says), many + 1) }
    }
    if many > 180 { return Some("Program ciągle coś wypisuje i zmian nie widać. Zostaw jeden print, pod if, a print(sekundy) skasuj.") }
    let at = |k: usize, n: usize| last[k].get(n).copied();
    let fits = |n: usize| at(0, n).is_some_and(|v| v.abs() < 0.03) && at(1, n).is_some_and(|v| v > 0.03) && at(2, n).is_some_and(|v| v < -0.03);
    if (0..last[0].len()).any(fits) { return None }
    let end = |k: usize| last[k].last().copied().unwrap_or(f64::NAN);
    Some(if last.iter().any(|v| v.is_empty()) {
        "Program nie wypisuje zmiany co 5 minut. Sprawdź linię z if i linię z print pod nią."
    } else if last.iter().flatten().all(|v| *v == 0.0) {
        "Zmiana wychodzi zawsze 0, bo liczba porównuje się sama ze sobą. Najpierw policz zmianę, a dopiero potem wpisz przedtem = e.proznia."
    } else if end(1) < 0.0 && end(2) > 0.0 && end(0).abs() < 0.03 {
        "Gdy ciśnienie rośnie, zmiana wychodzi na minusie. Zamień kolejność: od tego, co jest teraz, odejmij to, co było przedtem."
    } else {
        "Gdy ciśnienie stoi w miejscu, zmiana ma wynosić 0. Na końcu, pod if, zapamiętaj nową liczbę: przedtem = e.proznia."
    })
}

/// Co sekunde wyplywa o 8 kg wiecej, niz wplywa.
fn totals(text: &str, p: &Plant) -> Option<&'static str> {
    let mut f = Fake::new(text, p);
    let mut last = (0.0, vec![]);
    for n in 1..=1500 {
        f.gauge(0.6, 6.1, 8.0);
        if !f.step() { return Some(HALTS) }
        if !f.says.is_empty() { last = (0.008 * n as f64, std::mem::take(&mut f.says)) }
    }
    let (sum, says) = last;
    let near = |v: f64| says.iter().any(|x| (x - v).abs() < 0.06 * v.abs());
    if near(sum) { return None }
    Some(if says.is_empty() {
        "Program nie wypisuje bilansu. Dopisz na końcu if sekundy % 300 == 0: a pod nim print(round(bilans, 1))."
    } else if near(-sum) || near(-1000.0 * sum) {
        "Bilans wychodzi na minusie, choć wody ubywa. Zamień kolejność: od pary odejmij wodę."
    } else if near(1000.0 * sum) {
        "To są kilogramy. Podziel różnicę przez 1000, a wyjdą tony."
    } else if near(2.0 * sum) || near(2_000.0 * sum) {
        "Bilans rośnie dwa razy za szybko. Dodawaj różnicę tylko raz na sekundę."
    } else {
        "Bilans się nie sumuje. Nad def wpisz bilans = 0, a w funkcji dodawaj co sekundę: bilans += (e.para - e.woda) / 1000."
    })
}

/// Noc na sucho: co miasto dostalo i gdzie jezdzila ekipa.
#[derive(Default)]
struct Trip {
    /// Program nie stanal na bledzie.
    whole: bool,
    /// Pierwszy wyjazd tam, gdzie nic sie nie zepsulo.
    wrong: Option<Spot>,
    /// Przy jakim cisnieniu [kPa] ekipa pojechala w dobre miejsce.
    found: Option<f64>,
    /// Po naprawie pojechala jeszcze raz.
    again: bool,
    /// Turbina odcieta, zanim ktos naprawil pompe.
    cut: bool,
    /// Jakiej czesci pradu brakowalo albo bylo za duzo.
    off: f64,
    /// Miasto mialo swoj prad mimo nieszczelnego zaworu.
    masked: bool,
}
struct Watch {
    hours: f64,
    /// Moc na poczatku i ile miasto chce po tylu godzinach.
    from: f64,
    want: fn(f64) -> f64,
    /// Co sie psuje i od ktorej godziny.
    fault: Option<(Spot, f64)>,
    /// Skraplacz pokazuje caly czas to samo, choc moc rosnie: chodzi tylko o wode.
    still: bool,
}
/// Tyle sekund po naprawie probka patrzy jeszcze, czy ekipa nie jedzie drugi raz.
const REST: usize = 2100;

fn trip(text: &str, p: &Plant, w: &Watch) -> Trip {
    let mut f = Fake::new(text, p);
    let mut d = Trip::default();
    let (mut heat, mut slow, mut quick, mut lack) = (w.from, kpa(w.from, 0.0), kpa(w.from, 0.0), 0.0);
    let (mut team, mut fixed, mut end) = (None::<(Spot, usize)>, None::<usize>, (w.hours * HOUR) as usize);
    let (mut all, mut off, mut missing) = (0.0, 0.0, 0.0);
    f.p.target = w.from;
    let mut n = 0;
    while n < end {
        let hour = n as f64 / HOUR;
        let age = w.fault.map_or(0.0, |(_, from)| if fixed.is_none() { (hour - from).max(0.0) } else { 0.0 });
        let hit = |s: Spot| age > 0.0 && w.fault.is_some_and(|x| x.0 == s);
        // --- wezwania z poprzedniej sekundy ---
        if let Some(to) = f.p.crew.and_then(|c| c.ask).filter(|_| team.is_none()) {
            if fixed.is_some() { d.again = true; break }
            if !hit(to) { d.wrong = Some(to); break }
            d.found = Some(quick);
            team = Some((to, n + 1200));
            end = n + 1200 + REST;
        }
        if team.is_some_and(|t| n >= t.1) { (team, fixed) = (None, Some(n)) }
        // --- te same tempa, co w `Shift::ail` ---
        let worn = if hit(Spot::Cooling) { (0.25 * age).min(0.75) } else { 0.0 };
        let seep = if hit(Spot::Bypass) { (0.2 * age).min(0.3) } else { 0.0 };
        let was = heat;
        heat += (f.p.target - heat) / 15.0;
        let now = kpa(heat, worn) + 6.0 * seep;
        quick += (now - quick) / 60.0;
        slow += (now - slow) / 600.0;
        // Spokojny skraplacz tez odrobine drga.
        let vacuum = 0.72 * quick + 0.28 * slow + 0.004 * (n as f64 / 97.0).sin();
        if vacuum > 34.0 { d.cut = true; break }
        let mut loss = 25_000.0 * (heat - was);
        if hit(Spot::Gauge) { loss += 8.1; lack += 8.1 }
        // Naprawiony czujnik pokazuje prawde i automat dolewa to, co ubylo.
        if fixed.is_some() && lack > 0.0 { loss -= 90.0; lack -= 90.0 }
        f.gauge(heat, if w.still { kpa(w.from, 0.0) } else { vacuum }, loss);
        let want = (w.want)(hour);
        let give = (heat - 0.005 - 0.0063 * heat * (vacuum - kpa(heat, 0.0)).max(0.0) - seep).max(0.0);
        f.p.electric = give * f.p.full;
        f.p.wanted = Some(want * f.p.full);
        f.p.crew = Some(Crew { at: team.map(|t| t.0), fixed: fixed.is_some(), ask: None });
        if n >= 300 {
            all += want;
            off += ((want - give).abs() - SLACK).max(0.0);
            if seep > 0.1 { missing += (want - give - SLACK).max(0.0) }
        }
        if !f.step() { return Trip::default() }
        n += 1;
    }
    d.whole = true;
    d.off = off / all.max(1.0);
    d.masked = missing == 0.0;
    d
}

const STRAY: &str = "Program nie prowadzi już mocy za miastem. Zostaw w nim e.moc_zadana = e.zapotrzebowanie / e.pelna_moc.";
const TWICE: &str = "Po naprawie program wysyła ekipę jeszcze raz. Dopisz do warunku and not e.naprawione.";

/// Slabnaca pompa ma sie zdradzic tym, ze cisnienie rosnie, a nie sama liczba.
fn rising(text: &str, p: &Plant) -> Option<&'static str> {
    let idle = trip(text, p, &Watch { hours: 0.4, from: 0.6, want: |_| 0.6, fault: None, still: false });
    if !idle.whole { return Some(HALTS) }
    if idle.wrong.is_some() {
        return Some("Program wysyła ekipę do zdrowej pompy. Albo próg jest za mały, albo nabrała go pierwsza zmiana. Wtedy zamiast przedtem = 0 wpisz nad def przedtem = 100.");
    }
    if trip(text, p, &Watch { hours: 0.75, from: 1.0, want: |_| 1.0, fault: None, still: false }).wrong.is_some() {
        return Some("W dzień zdrowy skraplacz ma 12 kPa i ten program wysłałby ekipę na próżno. Pytaj w if o zmianę, a nie o samo ciśnienie.");
    }
    let sick = trip(text, p, &Watch { hours: 2.5, from: 0.6, want: |_| 0.6, fault: Some((Spot::Cooling, 0.0)), still: false });
    match sick.found {
        _ if sick.wrong.is_some() => Some("Słabnie pompa, a ekipa pojechałaby gdzie indziej. Wpisz e.ekipa = \"Pompa chłodząca\"."),
        Some(at) if at > QUICK => Some("Program zauważy to dopiero po długim czasie. Zmniejsz liczbę po znaku >."),
        None => Some("Ciśnienie rośnie, a program nie wzywa ekipy. Pytaj, czy zmiana jest większa od małej liczby, na przykład 0.1."),
        _ if sick.again => Some(TWICE),
        _ => None,
    }
}
/// Najwyzsze cisnienie, przy ktorym program z pamiecia ma juz wezwac ekipe [kPa]. W dzien zdrowy skraplacz ma tyle zawsze.
const QUICK: f64 = 11.5;

/// Klamiacy czujnik: zdradza go tylko suma.
fn lying(text: &str, p: &Plant) -> Option<&'static str> {
    if trip(text, p, &Watch { hours: 1.5, from: 0.6, want: |h| (0.6 + 0.24 * h).min(0.9), fault: None, still: true }).wrong.is_some() {
        return Some("Program wysyła ekipę do zdrowego czujnika. Rano, gdy moc rośnie, bilans też rośnie o kilka ton. Wybierz większą liczbę ton.");
    }
    let sick = trip(text, p, &Watch { hours: 1.5, from: 0.6, want: |_| 0.6, fault: Some((Spot::Gauge, 0.0)), still: false });
    match sick.found {
        _ if !sick.whole => Some(HALTS),
        _ if sick.wrong.is_some() => Some("Kłamie czujnik, a ekipa pojechałaby gdzie indziej. Wpisz e.ekipa = \"Czujnik poziomu wody\"."),
        None => Some("Przez półtorej godziny ubyło ponad 40 ton wody, a program nie wezwał ekipy. Sprawdź warunek i wybierz mniejszą liczbę ton."),
        _ if sick.again => Some("Po naprawie program wysyła ekipę jeszcze raz, bo bilans pamięta starą wodę. Dopisz do warunku and not e.naprawione."),
        _ => None,
    }
}

/// Miasto zasypia, a potem budzi sie szybciej niz w lekcji, zeby proba trwala krocej.
fn dusk(h: f64) -> f64 {
    (0.9 - 0.24 * h).max(0.6)
}
fn dawn(h: f64) -> f64 {
    dusk(h).max(0.6 + 0.24 * (h - 1.75)).min(0.9)
}
const FORMULA: &str = "Moc nie trafia w to, czego chce miasto. Napisz: e.moc_zadana = e.zapotrzebowanie / e.pelna_moc.";

fn calm(text: &str, p: &Plant) -> Option<&'static str> {
    let d = trip(text, p, &Watch { hours: 3.2, from: 1.0, want: dawn, fault: None, still: false });
    match d.wrong {
        _ if !d.whole => Some(HALTS),
        Some(Spot::Cooling) => Some("W zdrowej elektrowni program wzywa ekipę do pompy. Nad ranem moc rośnie, a z nią ciśnienie. Przy pełnej mocy jest 12 kPa, więc zapytaj, czy e.proznia > 14."),
        Some(Spot::Bypass) => Some("W zdrowej elektrowni program wzywa ekipę do zaworu. Trochę prądu brakuje zawsze, a najwięcej, gdy moc rośnie. Wybierz większą liczbę MW."),
        Some(Spot::Gauge) => Some("W zdrowej elektrowni program wzywa ekipę do czujnika. Gdy moc się zmienia, bilans waha się o kilka ton. Wybierz większą liczbę ton."),
        Some(_) => Some("W zdrowej elektrowni program wysyła ekipę na próżno. Niech wzywa ją dopiero wtedy, gdy widzi ślad."),
        None if d.off > 0.02 => Some(FORMULA),
        None => None,
    }
}
fn leaky(text: &str, p: &Plant) -> Option<&'static str> {
    let d = trip(text, p, &Watch { hours: 2.0, from: 1.0, want: dusk, fault: Some((Spot::Bypass, 0.75)), still: false });
    match d.found {
        _ if !d.whole => Some(HALTS),
        _ if d.wrong.is_some() => Some("Przecieka zawór obejścia, a ekipa pojechałaby gdzie indziej. Ślad: brakuje prądu, a ciśnienie jest dobre. Nazwa to \"Zawór obejścia turbiny\"."),
        None if d.masked => Some("Program dokłada mocy, więc prądu nie brakuje i śladu nie widać. Ustawiaj moc wprost: e.moc_zadana = e.zapotrzebowanie / e.pelna_moc."),
        None => Some("Brakuje ponad 200 MW, a program nie wzywa ekipy do zaworu. Policz brak = e.zapotrzebowanie - e.moc i zapytaj: if brak > 80 and not e.naprawione:"),
        _ if d.again => Some(TWICE),
        _ => None,
    }
}
fn weary(text: &str, p: &Plant) -> Option<&'static str> {
    let d = trip(text, p, &Watch { hours: 4.5, from: 1.0, want: dusk, fault: Some((Spot::Cooling, 0.75)), still: false });
    match d.found {
        _ if !d.whole => Some(HALTS),
        _ if d.wrong == Some(Spot::Bypass) => Some("Słaba pompa też zabiera trochę prądu i ekipa pojechałaby do zaworu. Zapytaj najpierw o ciśnienie, a dopiero w elif o brak prądu."),
        _ if d.wrong.is_some() => Some("Słabnie pompa, a ekipa pojechałaby gdzie indziej. Wpisz e.ekipa = \"Pompa chłodząca\"."),
        // Od wezwania do naprawy mija 20 minut i w tym czasie cisnienie dalej rosnie.
        _ if d.cut || d.found.is_none() => Some("Pompa słabnie, a ekipa nie jedzie albo jedzie za późno i turbina się odcina. Zapytaj: if e.proznia > 14 and not e.naprawione:"),
        _ if d.again => Some(TWICE),
        _ => None,
    }
}
fn blind(text: &str, p: &Plant) -> Option<&'static str> {
    let d = trip(text, p, &Watch { hours: 2.75, from: 1.0, want: dusk, fault: Some((Spot::Gauge, 0.75)), still: false });
    match d.found {
        _ if !d.whole => Some(HALTS),
        _ if d.wrong.is_some() => Some("Kłamie czujnik, a ekipa pojechałaby gdzie indziej. Wpisz e.ekipa = \"Czujnik poziomu wody\"."),
        None => Some("Przez dwie godziny ubywa wody, a program nie wzywa ekipy do czujnika. Nad def wpisz bilans = 0, pod def global bilans, dalej bilans += (e.para - e.woda) / 1000 i zapytaj, czy jest większy niż 10."),
        _ if d.again => Some("Po naprawie program wysyła ekipę jeszcze raz, bo bilans pamięta starą wodę. Dopisz do warunku and not e.naprawione."),
        _ => None,
    }
}

// ---------------------------------------------------------------- lekcja o pamieci

/// Od 23:00 miasto spi i chce caly czas 60%, a pompa slabnie juz od ponad godziny.
pub fn asleep(p: &mut Plant) -> Shift {
    p.time = LATE;
    let mut d = Shift::drill(p.electric, Spot::Cooling);
    (d.load, d.from) = (vec![0.6; 25], LATE - 1.3 * HOUR);
    d
}
/// Nastepna noc: pompa jest zdrowa, a klamie czujnik.
fn lie(r: &mut Run) {
    let Some(d) = r.shift.as_mut().filter(|d| d.fault != Spot::Gauge) else { return };
    (d.fault, d.from, d.fixed, d.team) = (Spot::Gauge, r.plant.time, None, None);
    r.plant.worn = 0.0;
}
/// Gdy gracz zmienil program i cisnienie nie rosnie tak, jak trzeba, lekcja po tylu sekundach idzie dalej.
const LOST: f64 = 2400.0;
/// Ostatnia linia z `print`.
fn printed(r: &Run) -> Vec<(&'static str, String)> {
    let line = r.plant.pilot.as_ref().and_then(|q| q.lines().last()).map_or("-".into(), |t| t.chars().take(16).collect());
    vec![("Co wypisał print", line)]
}
fn change(r: &Run) -> Vec<(&'static str, String)> {
    vec![vacuum(r).remove(0), printed(r).remove(0)]
}
fn vacuum(r: &Run) -> Vec<(&'static str, String)> {
    let v = 100.0 * r.plant.back();
    vec![("Ciśnienie w skraplaczu", format!("{} kPa", num(v, 1)))]
}
fn gauges(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = vec![("Poziom wody", format!("{} m", num(r.plant.gauge(), 1))), vacuum(r).remove(0)];
    v.extend(city(r).into_iter().take(2));
    v
}
fn balance(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Poziom wody", format!("{} m", num(r.plant.gauge(), 1))), printed(r).remove(0)]
}
fn repair(r: &Run) -> Vec<(&'static str, String)> {
    vec![crew(r).remove(1), printed(r).remove(0)]
}
/// Druga i kazda nastepna zmiana jest juz prawdziwa.
fn climbs(p: &Plant) -> bool {
    p.pilot.as_ref().is_some_and(|q| q.lines().last().is_some_and(|t| numbers(t).iter().any(|v| (0.05..3.0).contains(v))))
}
fn trick(a: &App, tests: &[usize]) -> Option<(&'static str, &'static str)> {
    Some((flown(a)?.flaw(tests)?, "Kod"))
}

pub const RECALL: Course = Course {
    name: "Zapamiętaj",
    about: "Program z pamięcią widzi, że coś rośnie. Znajdzie nawet usterkę, której nie zdradza żaden wskaźnik.",
    fuel: Fuel::Bwr,
    given: Given::Post(asleep),
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Jest 23:00. Miasto śpi i całą noc chce 60% prądu. Program prowadzi moc i nie robi nic więcej.", Start).code(&FOLLOW),
        s("Patrz na skraplacz", "Zdrowy skraplacz ma przy tej mocy ok. 6 kPa. Moc spadnie, a potem już się nie zmieni. A ciśnienie?", Do("60×", |a| duty(a, |d, p| p.time > LATE + 1000.0 && p.back() > 0.099 || p.time > LATE + LOST || d.fixed.is_some()))).show(vacuum).needs(CUT),
        s("Zobacz, czego program nie wie", "Pompa słabnie, ale przy małej mocy powoli. Próg 14 milczałby ponad dwie godziny, a mniejszy się nie nadaje, bo w dzień 12 kPa to norma. Ty widzisz, że ciśnienie rośnie, bo pamiętasz poprzednią liczbę. Program nie pamięta nic.", Read).show(vacuum),
        s("Zrób licznik", "Najpierw niech program pamięta, ile sekund już działa. Gra co sekundę wykonuje całą funkcję krok od początku. Gdzie więc postawić sekundy = 0: nad def czy pod nim? Zgadnij i sprawdź.", Fly("Wpisz sekundy = 0 nad def albo pod nim, a na końcu programu:\nsekundy += 1\nprint(sekundy)", |d| d.passes(&[COUNTS]) || d.passes(&[COMPARES]) || d.passes(&[RISING]))).fresh().needs(CUT)
            .advice(|a| trick(a, &[COUNTS])),
        s("Zobacz, że program pamięta", "Licznik rośnie. Zmienna znad def powstaje raz, na starcie programu. Linia global mówi funkcji: nie rób nowej, używaj tamtej. Zmienna zrobiona w funkcji znika razem z końcem każdego kroku.", Read).show(printed),
        s("Porównaj teraz z przedtem", "Znak % to reszta z dzielenia. Tu jest zerem co 300 sekund, czyli co 5 minut. Wtedy program ma policzyć, o ile zmieniło się ciśnienie. Gdy rośnie, ma wyjść plus.", Fly("Nad def dopisz przedtem = 0, a w linii global po przecinku przedtem. Zamień print(sekundy), a w miejscu ? wpisz działanie:\nif sekundy % 300 == 0:\n    zmiana = ?\n    print(round(zmiana, 2))\n    przedtem = e.proznia", |d| d.passes(&[COMPARES]) || d.passes(&[RISING]))).fresh().code(&TICKS).needs(CUT)
            .advice(|a| trick(a, &[COMPARES])),
        s("Patrz na zmiany", "Pierwsza liczba kłamie: program nie miał jeszcze czego pamiętać, więc odjął zero. Dopiero druga mówi, ile przybyło w 5 minut.", Do("60×", |a| duty(a, |d, p| climbs(p) || d.fixed.is_some()))).hold(1).show(change).needs(CUT),
        s("Wezwij ekipę, gdy rośnie", "W zdrowym skraplaczu przy stałej mocy zmiana jest bliska zera. Od jakiej wezwać ekipę? Pierwsza liczba nie może oszukać programu.", Fly("Na końcu dopisz, równo z print, ze swoją liczbą zamiast ?:\nif zmiana > ?:\n    e.ekipa = \"Pompa chłodząca\"", |d| d.passes(&[RISING]))).fresh().code(&CHANGE).show(change).needs(CUT)
            .advice(|a| trick(a, &[RISING])),
        s("Poczekaj na ekipę", "Po uruchomieniu zmian program liczy od nowa. Potrzebuje dwóch pomiarów, a potem ekipa sprawdza pompę przez 20 minut.", Do("60×", |a| duty(a, |d, p| d.fixed.is_some_and(|t| p.time > t + 330.0)))).hold(1).show(repair).needs(CUT),
        s("Zobacz minus", "Pompa jest naprawiona i ciśnienie spada, więc zmiana jest ujemna. Taki program sam wie, że drugi raz ekipy nie trzeba.", Read).show(change),
        s("Zacznij następną noc", "Ta sama elektrownia, inna usterka. Najtrudniejsza ze wszystkich.", Do("Od nowa", |a| duty(a, |d, p| d.fault == Spot::Cooling && d.fixed.is_none() && p.time < LATE + 300.0))).fresh(),
        Step { crew: Some(lie), ..s("Szukaj śladu", "Coś się właśnie zepsuło. Który wskaźnik to pokaże? Patrz przez kilkanaście minut.", Do("60×", |a| duty(a, |d, p| d.fault == Spot::Gauge && (p.time > d.from + 1200.0 || d.fixed.is_some())))).show(gauges).needs(CUT) },
        s("Zobacz, kto kłamie", "Wskaźniki są w porządku, a wody w reaktorze ubywa. Jej poziom podaje czujnik i to on kłamie. Dowód jest gdzie indziej: e.para to para, która wypływa z reaktora, a e.woda to woda, która wpływa. Obie w kilogramach na sekundę.", Read).show(gauges),
        s("Licz wodę", "W jednej sekundzie to tylko ok. 8 kilogramów z ponad tysiąca. Dlatego program ma co sekundę dodawać różnicę do sumy. Bilans powie, ile ton wody ubyło.", Fly("Nad def dopisz bilans = 0, a w linii global po przecinku bilans. Na końcu dopisz, równo z sekundy += 1, z nazwami w miejscu ?:\nbilans += (? - ?) / 1000\nif sekundy % 300 == 0:\n    print(round(bilans, 1))", |d| d.passes(&[TOTALS]) || d.passes(&[RISING, LYING]))).code(&RISES).needs(CUT)
            .advice(|a| trick(a, &[TOTALS])),
        s("Patrz, jak suma rośnie", "Co 5 minut ubywa ponad 2 tony. Wskaźnik poziomu dalej stoi w miejscu, bo automat wierzy czujnikowi i dolewa za mało.", Do("60×", |a| duty(a, |d, p| p.time > d.from + 2100.0 || d.fixed.is_some()))).hold(1).show(balance).needs(CUT),
        s("Dopisz trzeci ślad", "Bilans zdrowej elektrowni też się waha, o kilka ton, gdy zmienia się moc. Od ilu ton wezwać ekipę? Pomyśl też, co będzie z sumą po naprawie.", Fly("Na końcu dopisz, równo z linią bilans, a zamiast ? wpisz swój warunek:\nif ?:\n    e.ekipa = \"Czujnik poziomu wody\"", |d| d.passes(&[RISING, LYING]))).code(&SUMS).show(balance).needs(CUT)
            .advice(|a| trick(a, &[RISING, LYING])),
        s("Patrz, kiedy zadzwoni", "Suma zaczyna się od zera, więc program musi najpierw uzbierać twoją liczbę ton.", Do("60×", |a| duty(a, |d, _| d.fault == Spot::Gauge && (d.team.is_some() || d.fixed.is_some())))).hold(1).show(repair).needs(CUT),
        s("Poczekaj na ekipę", "Ekipa wymienia czujnik. Potem automat zobaczy prawdziwy poziom i doleje brakującą wodę.", Do("60×", |a| duty(a, |d, p| d.fault == Spot::Gauge && d.fixed.is_some_and(|t| p.time > t + 60.0)))).hold(2).show(repair).needs(CUT),
        s("Porównaj dwie pamięci", "Zmienna przedtem trzyma ostatnią liczbę i pokazuje, że coś się zmienia. Zmienna bilans trzyma sumę i pokazuje to, co zbiera się po trochu.", Read).show(balance),
    ],
    end: "Znasz już ślady wszystkich trzech usterek BWR: słabej pompy, nieszczelnego obejścia i kłamiącego czujnika. W następnej lekcji twój program zostanie z nimi sam na całą noc.",
};

// ---------------------------------------------------------------- noc bez operatora

/// Miasto od 23:00 do 1:00 zasypia, a od 3:00 do 5:00 budzi sie. Tej nocy przecieka zawor obejscia.
pub fn night(p: &mut Plant) -> Shift {
    p.time = LATE;
    let mut d = Shift::drill(p.electric, Spot::Cooling);
    d.load = (0..25).map(|h| match h { 6 | 10 => 0.7, 7..=9 => 0.6, _ => 0.9 }).collect();
    (d.fault, d.from) = (Spot::Bypass, LATE + 0.5 * HOUR);
    d
}
/// Nastepna noc: od polnocy klamie czujnik.
fn secret(r: &mut Run) {
    let Some(d) = r.shift.as_mut().filter(|d| d.fault != Spot::Gauge) else { return };
    (d.fault, d.from, d.fixed, d.team) = (Spot::Gauge, LATE + HOUR, None, None);
    r.plant.seep = 0.0;
}
/// 3:00 i 5:00.
const THREE: f64 = LATE + 4.0 * HOUR;
const FIVE: f64 = LATE + 6.0 * HOUR;

fn tally(r: &Run) -> Vec<(&'static str, String)> {
    let Some(d) = &r.shift else { return vec![] };
    vec![
        ("Godzina", Shift::clock(r.plant.time)),
        ("Miastu zabrakło prądu", format!("{}%", num(100.0 * d.short / d.need.max(1.0), 1))),
        ("Usterka", tr(if d.fixed.is_some() { "naprawiona" } else { "nieznaleziona" }).into()),
        ("Ekipa wysłana na próżno", d.wrong.to_string()),
    ]
}
/// Noc juz minela, ale nie tak, jak trzeba.
fn morning(a: &App) -> Option<(&'static str, &'static str)> {
    let d = a.run.as_ref()?.shift.as_ref()?;
    if a.run.as_ref()?.plant.time < FIVE { return None }
    Some((if d.fixed.is_none() {
        "Jest 5:00, a usterka została. Zacznij noc od nowa i niczego nie dotykaj."
    } else {
        "Usterka jest naprawiona, ale ekipa pojechała też na próżno. Zacznij noc od nowa i niczego nie dotykaj."
    }, "Od nowa"))
}

pub const ALONE: Course = Course {
    name: "Noc bez operatora",
    about: "Operator idzie do domu, a program zostaje sam z trzema usterkami. Napisz go bez gotowych linii.",
    fuel: Fuel::Bwr,
    given: Given::Post(night),
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Jest 23:00. Operator kończy pracę, a następny przyjdzie o 5:00. Program trzyma na razie cały czas 100% mocy.", Start).code(&super::code::ONE),
        s("Przeczytaj zadanie", "Miasto zaraz zaśnie, a przed 5:00 zacznie się budzić. W nocy coś się zepsuje: pompa chłodząca, zawór obejścia turbiny albo czujnik poziomu wody. Program ma dać miastu prąd, rozpoznać usterkę i wezwać ekipę tylko raz. Znasz już wszystko, czego do tego trzeba.", Read).show(city),
        s("Prowadź moc", "Najpierw prąd. Moc zadana to część pełnej mocy, od 0 do 1, a miasto podaje, ile chce megawatów.", Fly("Zmień ostatnią linię tak, żeby moc szła za miastem", heeds)).fresh().show(city)
            .advice(|_| Some((FORMULA, "Kod"))),
        s("Zobacz, jak noc idzie źle", "Program prowadzi moc, ale na nic więcej nie patrzy. Poczekaj do 3:00.", Do("600×", |a| plant(a, |p| p.time > THREE))).hold(1).show(tally),
        s("Znajdź nieszczelny zawór", "Tej nocy zaczął przeciekać zawór obejścia turbiny. Co wtedy widać? Naucz program rozpoznawać ten ślad i wzywać ekipę.", Fly("Dopisz warunek, który rozpozna nieszczelny zawór obejścia turbiny i wezwie do niego ekipę", |d| d.passes(&[CALM, LEAKY]))).fresh().code(&FOLLOW).show(tally)
            .advice(|a| trick(a, &[CALM, LEAKY])),
        s("Znajdź słabą pompę", "Innej nocy zużyje się pompa chłodząca. Ona też zabiera trochę prądu, więc uważaj, żeby program nie pomylił jej z zaworem.", Fly("Dopisz warunek, który rozpozna słabą pompę chłodzącą i wezwie do niej ekipę", |d| d.passes(&[CALM, LEAKY, WORN]))).code(&VALVE).show(city)
            .advice(|a| trick(a, &[CALM, LEAKY, WORN])),
        s("Znajdź kłamiący czujnik", "Zostaje usterka, której nie pokazuje żaden wskaźnik. Przypomnij sobie, co program liczył w lekcji „Zapamiętaj”.", Fly("Dopisz to, co rozpozna kłamiący czujnik poziomu wody i wezwie do niego ekipę", |d| d.passes(&[CALM, LEAKY, WORN, BLIND]))).code(&VALVE_PUMP).show(city)
            .advice(|a| trick(a, &[CALM, LEAKY, WORN, BLIND])),
        s("Zacznij noc od nowa", "Program zna już trzy ślady. Pora zostawić go samego.", Do("Od nowa", |a| duty(a, |d, p| d.fault == Spot::Gauge || p.time < LATE + 300.0))).fresh(),
        Step { crew: Some(secret), ..s("Idź spać", "Która usterka przyjdzie tym razem? Tego ci nie powiemy. Niczego nie dotykaj aż do 5:00.", Do("600×", |a| duty(a, |d, p| d.fault == Spot::Gauge && p.time > FIVE && d.fixed.is_some() && d.wrong == 0))).hold(2).show(tally).advice(morning) },
        s("Sprawdź, jak minęła noc", "O północy zaczął kłamać czujnik wody. Żadna lampka się nie zaświeciła, a poziom na wskaźniku stał w miejscu. Program policzył brakującą wodę i sam wezwał ekipę.", Read).show(tally),
    ],
    end: "Skopiuj ten program, a potem wklej go na stronie Program w swoim BWR i policz Dobę na próbę. W ostatniej dobie psują się dwie rzeczy jedna po drugiej. Program sobie poradzi, ale raz wyśle ekipę na próżno, bo nie pamięta, gdzie już była. Umiesz to poprawić.",
};
