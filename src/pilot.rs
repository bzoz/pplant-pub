//! Program gracza za sterami: co sekunde modelu dostaje wskazniki i ustawia moc zadana, tak jak suwak.
//! Dziala po regulach automatyki, wiec SCRAM i zawory sa od niego wazniejsze.

use crate::plant::Plant;
use crate::script::{Code, Fault, Field, Memory, Slip, Value};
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
}
macro_rules! text {
    ($f:literal) => { [include_str!(concat!("../assets/programy/", $f, ".py")), include_str!(concat!("../assets/programy/", $f, "_en.py"))] };
}
pub const READY: [Ready; 3] = [
    Ready { name: "Za miastem", about: "Jedna linia: moc taka, jakiej chce miasto. Poza dyżurem miasto chce pełnej mocy.", text: text!("miasto") },
    Ready { name: "Z poprawką", about: "Co minutę mierzy, ile prądu brakuje, i dodaje połowę tej różnicy. Radzi sobie też wtedy, gdy turbina słabnie.", text: text!("poprawka") },
    Ready { name: "Szuka usterki", about: "Prowadzi moc i porównuje wskaźniki. Gdy coś się nie zgadza, pisze, dokąd wysłać ekipę.", text: text!("usterka") },
];

/// Ktory to gotowy program, w dowolnym jezyku.
pub fn known(text: &str) -> Option<usize> {
    READY.iter().position(|r| r.text.contains(&text))
}

/// Nastawa, ktora program moze ruszac.
const TARGET: usize = 0;
/// Wskazniki programu, w tej samej kolejnosci co w `read`. Opisy i jednostki sa w docs/program.md.
pub const FIELDS: &[Field] = &[
    Field { names: ["moc_zadana", "target"], set: Some([0.05, 1.0]) },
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
];

/// Te same liczby co na pulpicie: klamiacy czujnik klamie takze programowi.
fn read(p: &Plant) -> Vec<Value> {
    let v = [
        p.target, output(p), p.wanted.unwrap_or(p.full), p.full, p.power(), (p.time * 100.0).round() / 100.0, p.gauge(), p.pressure(), p.back() * 100.0,
        p.dry.max(p.fuel), p.rods, p.steam, p.feed, p.bypass_shown(),
    ];
    v.into_iter().map(Value::Float).chain([p.grid, p.scram.is_some()].map(Value::Bool)).collect()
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
}

impl Pilot {
    /// Czyta program od poczatku i wykonuje linie poza funkcjami. Zmienne sa nowe.
    pub fn new(text: &str) -> Self {
        let mut p = Pilot { code: None, memory: Memory::default(), step: 0, fault: None, told: false };
        p.fault = p.load(text).err();
        p
    }
    fn load(&mut self, text: &str) -> Result<(), Fault> {
        let code = Code::new(text, FIELDS)?;
        self.memory = code.memory();
        code.run(&mut self.memory)?;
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
    /// Ostatnie linie z `print`.
    pub fn lines(&self) -> &[String] {
        &self.memory.out
    }
    pub fn said(&self) -> u64 {
        self.memory.said
    }
}

/// Sadza program za sterami, gdy model jest juz rozgrzany i widac pelna moc. Magicznego zrodla nie prowadzi.
pub fn board(p: &mut Plant, program: Option<&Program>) {
    p.pilot = program.filter(|q| q.on && !p.spec.magic).map(|q| Box::new(Pilot::new(&q.text)));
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

const STOPPED: &str = "Program się zatrzymał, stery przejmuje gracz";

/// Jedno wywolanie programu, co sekunde modelu. Krok, ktory skonczyl sie bledem, niczego nie zmienia.
pub fn fly(p: &mut Plant) {
    let Some(mut q) = p.pilot.take() else { return };
    if let Some(code) = q.code.clone().filter(|_| q.flies()) {
        let mut seen = read(p);
        match code.call(&mut q.memory, q.step, &mut seen) {
            Ok(()) => p.target = seen[TARGET].real().unwrap_or(p.target),
            Err(f) => {
                q.fault = Some(f);
                p.log(STOPPED);
            }
        }
    }
    p.pilot = Some(q);
}
