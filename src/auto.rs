//! Automatyka: czujnik, prog i to, co ma sie stac po jego przekroczeniu. Reguly mozna zmieniac w grze.
//! Progi sa ulamkiem wartosci znamionowej, wiec pasuja takze do przerobionej elektrowni.

use crate::plant::{Break, Circle, Plant, Spec};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Sensor {
    /// Para na turbine; w PWR to cisnienie w wytwornicy.
    Pressure,
    /// Obieg pierwotny PWR.
    Primary,
    Level,
    Flux,
    Fuel,
    /// Za turbina.
    Vacuum,
    /// Ile pary ucieka z rury parowej, jako czesc zwyklego przeplywu.
    Leak,
    /// Na ile zamkniety jest zawor na rurze parowej.
    Shut,
    Containment,
    /// Woda w basenie reaktora albo w basenie chlodni.
    Water,
}

impl Sensor {
    pub const ALL: [Sensor; 10] = [Sensor::Pressure, Sensor::Primary, Sensor::Level, Sensor::Flux, Sensor::Fuel, Sensor::Vacuum, Sensor::Leak, Sensor::Shut, Sensor::Containment, Sensor::Water];

    pub fn name(self, k: &Spec) -> &'static str {
        let pwr = k.primary.is_some();
        match self {
            Sensor::Pressure if pwr => "Ciśnienie w wytwornicy",
            Sensor::Pressure => "Ciśnienie pary",
            Sensor::Primary => "Ciśnienie w reaktorze",
            Sensor::Level if pwr => "Woda w wytwornicy",
            Sensor::Level => "Poziom wody",
            Sensor::Flux => "Moc z rozszczepień",
            Sensor::Fuel => "Najgorętsze paliwo",
            Sensor::Vacuum => "Ciśnienie w skraplaczu",
            Sensor::Leak => "Wyciek pary z rury",
            Sensor::Shut => "Zamknięcie rury parowej",
            Sensor::Containment => "Ciśnienie w obudowie",
            Sensor::Water if k.open => "Temperatura basenu",
            Sensor::Water => "Woda chłodząca",
        }
    }
    /// Krotki znak na rysunku.
    pub fn sign(self) -> &'static str {
        match self {
            Sensor::Pressure | Sensor::Primary | Sensor::Vacuum | Sensor::Containment => "p",
            Sensor::Level => "h",
            Sensor::Flux => "n",
            Sensor::Fuel | Sensor::Water => "T",
            Sensor::Leak => "w",
            Sensor::Shut => "z",
        }
    }
    pub fn fits(self, k: &Spec) -> bool {
        match self {
            Sensor::Primary => k.primary.is_some(),
            Sensor::Pressure | Sensor::Vacuum | Sensor::Leak | Sensor::Shut => !k.open,
            Sensor::Containment => k.contained,
            _ => true,
        }
    }
    /// Wartosc na ekranie = ulamek razy ta skala. Do tego jednostka i liczba miejsc.
    pub fn scale(self, k: &Spec) -> (f64, &'static str, usize) {
        match self {
            Sensor::Pressure => (k.pressure, "bar", 1),
            Sensor::Primary => (k.primary.map_or(150.0, |l| l.pressure), "bar", 1),
            Sensor::Level => (k.level, "m", 1),
            Sensor::Flux | Sensor::Leak | Sensor::Shut => (100.0, "%", 0),
            Sensor::Vacuum => (100.0, "kPa", 1),
            Sensor::Containment => (1.0, "bar", 2),
            Sensor::Fuel | Sensor::Water => (1.0, "°C", 0),
        }
    }
    /// Zakres suwaka.
    pub fn range(self) -> [f32; 2] {
        match self {
            Sensor::Pressure | Sensor::Primary => [0.2, 1.3],
            Sensor::Level => [0.0, 1.2],
            Sensor::Flux => [0.02, 2.0],
            Sensor::Vacuum => [0.02, 0.9],
            Sensor::Leak | Sensor::Shut => [0.02, 1.0],
            Sensor::Containment => [1.02, 5.0],
            Sensor::Water => [15.0, 100.0],
            Sensor::Fuel => [300.0, 2000.0],
        }
    }
    pub fn read(self, p: &Plant) -> f64 {
        let k = &p.spec;
        match self {
            Sensor::Pressure => p.vessel.s.p / k.pressure,
            Sensor::Primary => k.primary.map_or(1.0, |l| p.primary.p / l.pressure),
            Sensor::Level => p.gauge() / k.level,
            Sensor::Flux => p.neutrons,
            Sensor::Fuel => p.dry.max(p.fuel),
            Sensor::Vacuum => p.back(),
            Sensor::Leak => if matches!(p.hole, Some(Break::Steam(_))) { p.leak / k.steam.max(1.0e-6) } else { 0.0 },
            Sensor::Shut => p.closed,
            Sensor::Containment => p.containment,
            Sensor::Water => if k.open { p.vessel.s.t } else { p.basin },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Act {
    Bypass,
    Relief,
    /// Przytrzymuje zawory bezpieczenstwa otwarte, zeby zejsc z cisnieniem.
    Blow,
    Isolate,
    Inject,
    Scram,
    /// CANDU: druga droga wylaczenia, gdy prety nie wpadna.
    Dump,
    StopTurbine,
    Start(Circle),
    Stop(Circle),
}

impl Act {
    pub const ALL: [Act; 16] = [
        Act::Scram, Act::Dump, Act::Bypass, Act::Relief, Act::Blow, Act::Isolate, Act::Inject, Act::StopTurbine,
        Act::Start(Circle::Feed), Act::Stop(Circle::Feed), Act::Start(Circle::Cool), Act::Stop(Circle::Cool),
        Act::Start(Circle::Basin), Act::Stop(Circle::Basin), Act::Start(Circle::Recirc), Act::Stop(Circle::Recirc),
    ];
    pub fn name(self) -> &'static str {
        match self {
            Act::Bypass => "Otwórz obejście turbiny",
            Act::Relief => "Otwórz zawór bezpieczeństwa",
            Act::Blow => "Spuść ciśnienie zaworami",
            Act::Isolate => "Zamknij rurę parową",
            Act::Inject => "Włącz wtrysk awaryjny",
            Act::Scram => "Wsuń pręty (SCRAM)",
            Act::Dump => "Wylej moderator",
            Act::StopTurbine => "Odetnij turbinę",
            Act::Start(Circle::Feed) => "Włącz pompy zasilające",
            Act::Stop(Circle::Feed) => "Zatrzymaj pompy zasilające",
            Act::Start(Circle::Cool) => "Włącz pompy chłodzące",
            Act::Stop(Circle::Cool) => "Zatrzymaj pompy chłodzące",
            Act::Start(Circle::Basin) => "Włącz pompy basenu",
            Act::Stop(Circle::Basin) => "Zatrzymaj pompy basenu",
            Act::Start(Circle::Recirc) => "Włącz pompy obiegowe",
            Act::Stop(Circle::Recirc) => "Zatrzymaj pompy obiegowe",
        }
    }
    /// Zawor, ktory otwiera sie stopniowo.
    pub fn gradual(self) -> bool {
        matches!(self, Act::Bypass | Act::Relief)
    }
    /// Dziala, dopoki trwa przyczyna, wiec ma tez prog powrotu.
    pub fn returns(self) -> bool {
        self.gradual() || matches!(self, Act::Inject | Act::Blow)
    }
    /// Czy w tej elektrowni jest to urzadzenie.
    pub fn fits(self, k: &Spec, c: &crate::plan::Check) -> bool {
        match self {
            Act::Scram => true,
            Act::Bypass => c.bypass && !k.open,
            Act::Relief => (c.relief || k.gas.is_some()) && !k.open,
            Act::Blow => c.relief && !k.open && k.primary.is_none(),
            Act::Isolate => c.valve && !k.open,
            Act::Inject => c.injection && !k.open,
            Act::Dump => k.heavy,
            Act::StopTurbine => k.turbine,
            Act::Start(of) | Act::Stop(of) => c.pumps.iter().any(|p| p.of == of),
        }
    }
}

/// Kiedy regula w ogole czuwa.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum When {
    Always,
    /// Generator oddaje prad do sieci.
    Grid,
    /// Bez sieci, ale przed SCRAM.
    Idle,
    AfterScram,
}
impl When {
    pub const ALL: [When; 4] = [When::Always, When::Grid, When::Idle, When::AfterScram];
    pub fn name(self) -> &'static str {
        match self {
            When::Always => "Zawsze",
            When::Grid => "Połączona z siecią",
            When::Idle => "Odłączona od sieci",
            When::AfterScram => "Po SCRAM",
        }
    }
    fn holds(self, p: &Plant) -> bool {
        match self {
            When::Always => true,
            When::Grid => p.grid,
            When::Idle => !p.grid && p.scram.is_none(),
            When::AfterScram => !p.grid && p.scram.is_some(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Rule {
    pub on: bool,
    pub sensor: Sensor,
    /// Powyzej progu; w przeciwnym razie ponizej.
    pub above: bool,
    pub at: f32,
    /// Przy tej wartosci zawor jest otwarty calkiem.
    pub full: f32,
    /// Przy tej wartosci urzadzenie wraca do spoczynku.
    pub reset: f32,
    pub act: Act,
    pub when: When,
}

impl Rule {
    pub fn new(sensor: Sensor, above: bool, at: f64, act: Act) -> Self {
        let at = at as f32;
        Rule { on: true, sensor, above, at, full: at, reset: at, act, when: When::Always }
    }
    fn to(self, full: f64, reset: f64) -> Self {
        Rule { full: full as f32, reset: reset as f32, ..self }
    }
    fn when(self, when: When) -> Self {
        Rule { when, ..self }
    }
    /// Pelne otwarcie lezy za progiem, a powrot przed nim.
    pub fn tidy(&mut self) {
        let [lo, hi] = self.sensor.range();
        for v in [&mut self.at, &mut self.full, &mut self.reset] {
            if !v.is_finite() { *v = lo }
        }
        self.at = self.at.clamp(lo.min(0.0), hi * 2.0);
        if !self.act.gradual() { self.full = self.at }
        if !self.act.returns() { self.reset = self.at }
        if self.above {
            (self.full, self.reset) = (self.full.max(self.at), self.reset.min(self.at));
        } else {
            (self.full, self.reset) = (self.full.min(self.at), self.reset.max(self.at));
        }
    }
    /// Jak mocno regula dziala teraz (0..1), gdy chwile temu dzialala na `was`.
    fn level(&self, x: f64, was: f64, dt: f64) -> f64 {
        let s = if self.above { 1.0 } else { -1.0 };
        let (x, at, full, reset) = (s * x, s * self.at as f64, s * self.full as f64, s * self.reset as f64);
        let push = if full > at { ((x - at) / (full - at)).clamp(0.0, 1.0) } else { (x > at) as u8 as f64 };
        if x <= reset || reset >= at { return push }
        // Miedzy progami zawor domyka sie powoli, a wlaczone urzadzenie pracuje dalej.
        push.max(if full > at { was - 0.05 * dt } else { was })
    }
}

/// Fabryczne ustawienia.
pub fn defaults(k: &Spec) -> Vec<Rule> {
    use Sensor::*;
    if k.magic && k.open { return vec![] }
    let mut v = if k.magic { vec![] } else { vec![Rule::new(Flux, true, k.flux_trip, Act::Scram)] };
    if k.primary.is_none() {
        v.push(Rule::new(Level, false, 0.815, Act::Scram));
        v.push(Rule::new(Level, true, 1.074, Act::Scram));
    }
    if k.open { return v }
    if let Some(l) = k.primary {
        v.push(Rule::new(Primary, true, l.high / l.pressure, Act::Scram));
        v.push(Rule::new(Primary, false, l.low / l.pressure, Act::Scram));
    } else {
        v.push(Rule::new(Pressure, true, 1.113, Act::Scram));
    }
    v.push(Rule::new(Containment, true, 2.03, Act::Scram));
    v.push(Rule::new(Shut, true, 0.1, Act::Scram));
    let late = if k.primary.is_some() { 1.09 } else { 1.014 };
    for (at, when) in [(1.0325, When::Grid), (1.014, When::Idle), (late, When::AfterScram)] {
        v.push(Rule::new(Pressure, true, at, Act::Bypass).to(at + 0.0212, at).when(when));
    }
    if let Some(l) = k.primary {
        v.push(Rule::new(Primary, true, l.opens / l.pressure, Act::Relief).to(l.opens / l.pressure, l.shuts / l.pressure));
        if k.gas.is_none() {
            v.push(Rule::new(Primary, false, l.inject / l.pressure, Act::Inject));
            v.push(Rule::new(Containment, true, 1.25, Act::Inject));
        } else {
            v.push(Rule::new(Fuel, true, crate::plant::HOTTEST, Act::Scram));
        }
    } else {
        v.push(Rule::new(Pressure, true, 1.139, Act::Relief).to(1.1814, 1.089));
        v.push(Rule::new(Level, false, 0.815, Act::Inject).to(0.815, 0.963));
    }
    v.push(Rule::new(Leak, true, 0.1, Act::Isolate));
    v.push(Rule::new(Vacuum, true, crate::plant::VACUUM, Act::StopTurbine));
    v
}

/// Odczytuje czujniki i zapisuje, ktore reguly dzialaja. Zwraca te, ktore wlasnie sie wlaczyly.
pub fn watch(p: &mut Plant, dt: f64) -> Vec<Rule> {
    if p.acts.len() != p.rules.len() { p.acts = vec![0.0; p.rules.len()] }
    let mut fresh = vec![];
    for n in 0..p.rules.len() {
        let (r, was) = (p.rules[n], p.acts[n]);
        let now = if r.on && r.when.holds(p) { r.level(r.sensor.read(p), was, dt).max(0.0) } else { 0.0 };
        p.acts[n] = now;
        if now > 0.0 && was == 0.0 { fresh.push(r) }
    }
    fresh
}

/// Jak mocno reguly domagaja sie tego dzialania.
pub fn wants(p: &Plant, act: Act) -> f64 {
    p.rules.iter().zip(&p.acts).filter(|(r, _)| r.act == act).fold(0.0, |a, (_, v)| v.max(a))
}
