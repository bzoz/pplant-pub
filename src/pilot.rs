//! Program gracza za sterami: co sekunde modelu dostaje wskazniki i rusza tym, czym gracz: moca, borem, pompami i ekipa.
//! Dziala po regulach automatyki, wiec SCRAM i zawory sa od niego wazniejsze.

use crate::plant::{Circle, Plant, Spec};
use crate::script::{Code, Fault, Field, Memory, Set, Slip, Value};
use crate::shift::Place;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Program zapisany w projekcie.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Program {
    pub on: bool,
    /// Ta wersja steruje.
    pub text: String,
    /// Tekst gracza, gdy jest inny: jeszcze nie uruchomiony albo odlozony na czas gotowego programu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<String>,
}

impl Program {
    /// Program gracza, jezeli jakis napisal.
    pub fn mine(&self) -> Option<&str> {
        self.own.as_deref().or(Some(&*self.text).filter(|t| !t.is_empty() && known(t).is_none()))
    }
}

/// Gotowe programy: nazwa, opis i tekst po polsku i po angielsku.
pub struct Ready {
    pub name: &'static str,
    pub about: &'static str,
    pub text: [&'static str; 2],
    /// Teksty do PWR, CANDU i HTR, a za nimi dawne, ktore moga byc w projektach graczy. Bez nich kazdy reaktor ma ten sam.
    pub more: &'static [[&'static str; 2]],
}
impl Ready {
    /// Tekst do tego reaktora.
    pub fn fit(&self, k: &Spec) -> [&'static str; 2] {
        let n = if k.gas.is_some() { 3 } else if k.heavy { 2 } else { k.primary.is_some_and(|l| l.boron > 0.0) as usize };
        if n == 0 { self.text } else { self.more.get(n - 1).copied().unwrap_or(self.text) }
    }
}
macro_rules! text {
    ($f:literal) => { [include_str!(concat!("../assets/programy/", $f, ".py")), include_str!(concat!("../assets/programy/", $f, "_en.py"))] };
}
pub const READY: [Ready; 3] = [
    Ready { name: "Za miastem", about: "Jedna linia: moc taka, jakiej chce miasto. Poza dyżurem miasto chce pełnej mocy.", text: text!("miasto"), more: &[] },
    Ready { name: "Z poprawką", about: "Co minutę mierzy, ile prądu brakuje, i dodaje połowę tej różnicy. Radzi sobie też wtedy, gdy turbina słabnie.", text: text!("poprawka"), more: &[] },
    Ready { name: "Szuka usterki", about: "Prowadzi moc i porównuje wskaźniki. Gdy coś się nie zgadza, pisze, dokąd wysłać ekipę.",
        text: text!("usterka_bwr"), more: &[text!("usterka_pwr"), text!("usterka_candu"), text!("usterka_htr"), text!("dawna_bwr"), text!("dawna_pwr"), text!("dawna_candu"), text!("dawna_htr"), text!("usterka")] },
];

/// Ktory to gotowy program, w dowolnym jezyku i do dowolnego reaktora.
pub fn known(text: &str) -> Option<usize> {
    READY.iter().position(|r| r.more.iter().chain([&r.text]).any(|t| t.contains(&text)))
}
/// To, co naprawde usiadzie za sterami: gotowy program w wersji do tego reaktora i w tym samym jezyku, a kazdy inny bez zmian.
fn fit<'a>(text: &'a str, k: &Spec) -> &'a str {
    let Some(r) = known(text).map(|n| &READY[n]) else { return text };
    r.fit(k)[r.more.iter().chain([&r.text]).any(|t| t[1] == text) as usize]
}

/// Nastawy, ktore program moze ruszac: moc, bor, ekipa i pompy.
const TARGET: usize = 0;
pub const ACID: usize = 24;
const TEAM: usize = 28;
const PUMPS: [(usize, Circle); 3] = [(30, Circle::Recirc), (31, Circle::Feed), (32, Circle::Cool)];
pub const BLEED: usize = 37;
/// Wskazniki programu, w tej samej kolejnosci co w `read`. Opisy i jednostki sa w docs/program.md.
pub const FIELDS: &[Field] = &[
    Field { names: ["moc_zadana", "target"], set: Some(Set::Real(0.05, 1.0)) },
    Field { names: ["moc", "power"], set: None },
    Field { names: ["zapotrzebowanie", "demand"], set: None },
    Field { names: ["pelna_moc", "full_power"], set: None },
    Field { names: ["moc_reaktora", "reactor_power"], set: None },
    Field { names: ["czas", "time"], set: None },
    Field { names: ["poziom", "level"], set: None },
    Field { names: ["cisnienie", "pressure"], set: None },
    Field { names: ["proznia", "vacuum"], set: None },
    Field { names: ["temperatura_paliwa", "fuel_temperature"], set: None },
    Field { names: ["prety", "rods"], set: None },
    Field { names: ["para", "steam"], set: None },
    Field { names: ["woda", "feedwater"], set: None },
    Field { names: ["obejscie", "bypass"], set: None },
    Field { names: ["siec", "grid"], set: None },
    Field { names: ["scram", "scram"], set: None },
    Field { names: ["obieg", "circulation"], set: None },
    Field { names: ["dawka", "dose"], set: None },
    Field { names: ["dawka_w_obudowie", "dose_inside"], set: None },
    Field { names: ["skazona_para", "contaminated_steam"], set: None },
    Field { names: ["stabilizator", "pressurizer"], set: None },
    Field { names: ["grzalki", "heaters"], set: None },
    Field { names: ["prysznic", "spray"], set: None },
    Field { names: ["bor", "boron"], set: None },
    Field { names: ["bor_zadany", "boron_target"], set: Some(Set::Real(0.0, 2500.0)) },
    Field { names: ["moderator", "moderator"], set: None },
    Field { names: ["temperatura_moderatora", "moderator_temperature"], set: None },
    Field { names: ["hel", "helium"], set: None },
    Field { names: ["ekipa", "crew"], set: Some(Set::Place) },
    Field { names: ["naprawione", "repaired"], set: None },
    Field { names: ["pompa_obiegowa", "main_pump"], set: Some(Set::Flag) },
    Field { names: ["pompa_zasilajaca", "feed_pump"], set: Some(Set::Flag) },
    Field { names: ["pompa_chlodzaca", "cooling_pump"], set: Some(Set::Flag) },
    Field { names: ["temperatura_wody", "feedwater_temperature"], set: None },
    Field { names: ["woda_w_podgrzewaczu", "heater_level"], set: None },
    Field { names: ["woda_w_parze", "steam_moisture"], set: None },
    Field { names: ["drgania", "vibration"], set: None },
    Field { names: ["upust", "bleed_valve"], set: Some(Set::Flag) },
];

/// Ekipa na dyzurze: gdzie teraz jest, czy usterka jest juz naprawiona i dokad wysyla ja program.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Crew {
    pub at: Option<Place>,
    pub fixed: bool,
    pub ask: Option<Place>,
}
/// Nazwa miejsca w jezyku programu, a nie gry.
fn title(to: Place, english: bool) -> &'static str {
    let t = to.name();
    if english { crate::tr::table().get(t).map_or(t, |e| e.as_str()) } else { t }
}

/// Te same liczby co na pulpicie: klamiacy czujnik klamie takze programowi.
fn read(p: &Plant, english: bool) -> Vec<Value> {
    let v = [
        p.target, output(p), p.wanted.unwrap_or(p.full), p.full, p.power(), (p.time * 100.0).round() / 100.0, p.gauge(), p.pressure(), p.back() * 100.0,
        p.dry.max(p.fuel), p.rods, p.steam, p.feed, p.bypass_shown(),
    ];
    let (k, hand) = (&p.spec, &p.keeper);
    // Wskaznik, ktorego nie ma w tym reaktorze, to None.
    let real = |on: bool, x: f64| if on { Value::Float(x) } else { Value::None };
    let lamp = |on: bool, x: bool| if on { Value::Bool(x) } else { Value::None };
    let (loops, acid) = (k.primary.is_some() && k.gas.is_none(), k.primary.is_some_and(|l| l.boron > 0.0));
    v.into_iter().map(Value::Float).chain([p.grid, p.scram.is_some()].map(Value::Bool)).chain([
        real(p.pumps.iter().any(|x| x.of == Circle::Recirc), p.recirc), real(!k.magic, p.dose.outside), real(k.contained, p.dose.inside),
        lamp(k.primary.is_some(), p.dose.alarm[2]), real(loops, p.primary.level),
        // Tak samo swieca sie przyciski na karcie stabilizatora.
        lamp(loops, if hand.auto { hand.heating > 0.05 } else { hand.heat }), lamp(loops, if hand.auto { hand.spraying > 0.05 } else { hand.spray }),
        real(acid, p.boron), real(acid, p.boron_set), real(k.heavy, p.bath.level), real(k.heavy, p.bath.t), real(k.gas.is_some(), p.bed.fill),
        // Poza dyzurem ekipy nie ma, wiec jest wolna i nikt nie slucha.
        Value::Text(p.crew.and_then(|c| c.at).map_or("", |to| title(to, english)).into()), lamp(p.crew.is_some(), p.crew.is_some_and(|c| c.fixed)),
    ]).chain(PUMPS.map(|(_, c)| p.spins(c).map_or(Value::None, Value::Bool))).chain([
        // Podgrzewacz, osuszacz i zawor na upuscie: tylko w elektrowniach, ktore je maja.
        real(k.heater > 0.0, p.feed_temp), real(k.heater > 0.0, crate::plant::Wet::gauge(p.wet.shell)), real(k.split, 100.0 * p.dampness()), real(k.heater > 0.0 || k.split, p.tremor()),
        lamp(p.gate, p.bleed),
    ]).collect()
}
/// Czy ten reaktor ma taki wskaznik.
pub fn has(p: &Plant, field: usize) -> bool {
    !matches!(read(p, false)[field], Value::None)
}

/// To, co pokazuje duza liczba na pulpicie [MW]: prad, moc sruby okretu albo cieplo w basenie.
fn output(p: &Plant) -> f64 {
    if p.spec.open { p.power() } else if p.spec.ship { p.thrust } else { p.electric }
}

#[derive(Clone, Debug)]
pub struct Pilot {
    code: Option<Arc<Code>>,
    memory: Memory,
    /// Numer funkcji `krok` albo `step`.
    step: usize,
    /// Blad, na ktorym program stanal.
    pub fault: Option<Fault>,
    /// Gracz juz o nim wie.
    pub told: bool,
    /// Funkcja nazywa sie `step`, wiec miejsca dla ekipy tez sa po angielsku.
    english: bool,
    /// Czym program juz ruszyl.
    held: [bool; FIELDS.len()],
}

impl Pilot {
    /// Czyta program od poczatku i wykonuje linie poza funkcjami. Zmienne sa nowe.
    pub fn new(text: &str) -> Self {
        let mut p = Pilot { code: None, memory: Memory::default(), step: 0, fault: None, told: false, english: false, held: [false; FIELDS.len()] };
        p.fault = p.load(text).err();
        p
    }
    fn load(&mut self, text: &str) -> Result<(), Fault> {
        let code = Code::new(text, FIELDS)?;
        self.memory = code.memory();
        code.run(&mut self.memory)?;
        self.english = code.find(&self.memory, &["krok"]).is_none();
        self.step = match code.find(&self.memory, &["krok", "step"]) {
            Some((f, 1, _)) => f,
            Some((.., line)) => return Err(Fault::new(line, Slip::OneArg)),
            None => return Err(Fault::new(1, Slip::NoStep)),
        };
        self.code = Some(Arc::new(code));
        Ok(())
    }
    /// Czy program teraz steruje.
    pub fn flies(&self) -> bool {
        self.fault.is_none()
    }
    /// Czy program sam rusza ta nastawa. Gdy rusza nia gracz, stery sa jego.
    pub fn holds(&self, field: usize) -> bool {
        self.flies() && self.held[field]
    }
    /// Czy ruszyl juz czymkolwiek albo wezwal ekipe. Program, ktory tylko patrzy, nie odbiera graczowi wyniku.
    pub fn moved(&self) -> bool {
        self.held.contains(&true)
    }
    /// Czy umie cos ruszyc, choc moze jeszcze tego nie zrobil.
    pub fn steers(&self) -> bool {
        self.code.as_ref().is_some_and(|c| c.steers())
    }
    /// To samo o pompach tego obiegu.
    pub fn spins(&self, c: Circle) -> bool {
        PUMPS.iter().any(|q| q.1 == c && self.holds(q.0))
    }
    /// Ostatnie linie z `print`.
    pub fn lines(&self) -> &[String] {
        &self.memory.out
    }
    pub fn said(&self) -> u64 {
        self.memory.said
    }
}

/// Program wzorcowy do porownania w Dobie na probe: ten sam jezyk i te same wskazniki, co ma gracz.
pub const MODEL: &str = include_str!("../assets/programy/wzor.py");

/// Sadza program za sterami, gdy model jest juz rozgrzany i widac pelna moc. Magicznego zrodla nie prowadzi.
pub fn board(p: &mut Plant, program: Option<&Program>) {
    p.pilot = program.filter(|q| q.on && !p.spec.magic && p.spec.engine.is_none()).map(|q| Box::new(Pilot::new(fit(&q.text, &p.spec))));
    if p.pilot.as_ref().is_some_and(|q| !q.flies()) { p.log(STOPPED) }
}
/// Zapamietuje pelna moc tej elektrowni.
pub fn measure(p: &mut Plant) {
    let mw = output(p);
    p.full = if mw > 0.0 { mw } else { p.spec.rated };
}
/// Proba na sucho: przez dwadziescia minut program prowadzi elektrownie, ktora tylko nadaza za nastawa: reaktor, a za nim turbina.
/// `want` to zapotrzebowanie, a `yields` to prad przy nastawie 1, oba jako czesc pelnej mocy.
/// Oddaje, ile pradu z tego wyszlo, tak samo liczone, jak bardzo wahal sie w ostatnich dwoch minutach, i linie z `print`.
/// Brak, gdy program stanal na bledzie.
pub fn rehearse(text: &str, p: &Plant, want: f64, yields: f64) -> Option<(f64, f64, Vec<String>)> {
    let mut p = p.clone();
    (p.target, p.electric, p.wanted) = (1.0, yields * p.full, Some(want * p.full));
    p.pilot = Some(Box::new(Pilot::new(text)));
    let (mut heat, mut low, mut high) = (1.0, f64::MAX, f64::MIN);
    for n in 0..1200 {
        p.time += 1.0;
        fly(&mut p);
        heat += (p.target - heat) / 15.0;
        p.electric += (heat * yields * p.full - p.electric) / 15.0;
        if p.pilot.as_ref().is_none_or(|q| !q.flies()) { return None }
        if n >= 1080 { (low, high) = (low.min(p.electric), high.max(p.electric)) }
    }
    Some((p.electric / p.full, (high - low) / p.full, p.pilot.take()?.lines().to_vec()))
}

/// Druga proba na sucho: co sekunde `each` ustawia wskazniki i patrzy, co program zrobil przed chwila. Falsz, gdy stanal na bledzie.
pub fn show(text: &str, p: &Plant, seconds: usize, mut each: impl FnMut(&mut Plant, usize)) -> bool {
    let mut p = p.clone();
    p.pilot = Some(Box::new(Pilot::new(text)));
    for n in 0..seconds {
        p.time += 1.0;
        each(&mut p, n);
        fly(&mut p);
        if p.pilot.as_ref().is_none_or(|q| !q.flies()) { return false }
    }
    true
}

const STOPPED: &str = "Program się zatrzymał, stery przejmuje gracz";

/// Jedno wywolanie programu, co sekunde modelu. Krok, ktory skonczyl sie bledem, niczego nie zmienia.
pub fn fly(p: &mut Plant) {
    let Some(mut q) = p.pilot.take() else { return };
    if let Some(code) = q.code.clone().filter(|_| q.flies()) {
        let was = read(p, q.english);
        let mut seen = was.clone();
        let all = Place::list(&p.spec);
        if q.memory.places.is_empty() { q.memory.places = all.iter().map(|to| title(*to, q.english)).collect() }
        match code.call(&mut q.memory, q.step, &mut seen) {
            Ok(()) => {
                // Tylko to, co program zmienil: reszta zostaje przy automacie i graczu.
                let mut moved = |n: usize| {
                    let on = !was[n].same(&seen[n]);
                    q.held[n] |= on;
                    on
                };
                if moved(TARGET) { p.target = seen[TARGET].real().unwrap_or(p.target) }
                if moved(ACID) { (p.boron_auto, p.boron_set) = (false, seen[ACID].real().unwrap_or(p.boron_set)) }
                for (n, c) in PUMPS { if moved(n) { p.order(c, matches!(seen[n], Value::Bool(true))) } }
                if moved(BLEED) { p.bleed = matches!(seen[BLEED], Value::Bool(true)) }
                if let (true, Value::Text(t), Some(crew)) = (moved(TEAM), &seen[TEAM], &mut p.crew) {
                    if crew.at.is_none() { crew.ask = all.into_iter().find(|to| title(*to, q.english) == &**t) }
                }
            }
            Err(f) => {
                q.fault = Some(f);
                p.log(STOPPED);
            }
        }
    }
    p.pilot = Some(q);
}
