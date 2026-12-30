//! Silnik jadrowy statku kosmicznego, wzorowany na malym silniku z Los Alamos (SNRE, 1972): ciekly wodor chlodzi dysze i reflektor,
//! napedza turbopompe, przeplywa przez rozzarzony rdzen i ucieka dysza. Moca rzadza obrotowe bebny z borem.
//! Temperatury sa tu w kelwinach, a `Plant::fuel` i `Plant::dry` dostaja stopnie C jak w innych reaktorach.
//!
//! Skad liczby. Zrodla: entalpia wodoru z tablic NIST i JANAF, neutrony opoznione i cieplo powylaczeniowe z tablic,
//! punkt pracy SNRE (AIAA-2015-4524: 367 MW, 8,5 kg/s, 73 kN, 875 s, 2695 K, 450 psia, rozszerzenie dyszy 100). Przyjete: pojemnosci i wymiana ciepla,
//! sily sprzezen i bebnow, progi pekania i topnienia, przeplyw pod samym cisnieniem zbiornika, masa statku i zapas wodoru.

use super::*;

/// To, co wynika z rysunku silnika.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Engine {
    /// Pelny zbiornik wodoru i statek bez wodoru [kg].
    pub tank: f64,
    pub ship: f64,
    /// Ile wodoru tloczy turbopompa wzgledem tego, czego potrzebuje rdzen, z zapasem gotowca.
    pub pump: f64,
    /// Ile razy pole wylotu dyszy jest wieksze od pola gardzieli.
    pub bell: f64,
}

/// Moc, przeplyw [kg/s], cisnienie w komorze [bar] i temperatura gazu [K] silnika wzorcowego.
pub const POWER: f64 = 365.0;
pub const FLOW: f64 = 8.5;
const PRESS: f64 = 31.0;
pub const HOT: f64 = 2700.0;
/// Przyspieszenie, ktorym mierzy sie impuls wlasciwy [m/s2].
pub const G0: f64 = 9.80665;

pub const ROCKET: Spec = Spec {
    name: "Silnik",
    rated: POWER,
    volume: 1.0,
    area: 1.0,
    core: [0.2, 0.8],
    level: 0.9,
    pressure: PRESS,
    fuel_c: 2.5,
    melt: MELT - 273.15,
    zirc: 0.0,
    core_flow: FLOW,
    turbine: false,
    contained: false,
    primary: None,
    xenon: [4.3 * BETA_SUM, 3.0e-4],
    grid: [6, 8],
    banks: false,
    engine: Some(Engine { tank: 20_000.0, ship: 18_000.0, pump: 1.1, bell: 100.0 }),
    ..PWR
};

pub const DRUMS: usize = 12;
/// Tak daleko obraca sie beben: 0 to bor przy rdzeniu, 180 to beryl przy rdzeniu [stopnie].
pub const HALF: f64 = 180.0;
/// Suma neutronow opoznionych: jeden dolar reaktywnosci.
pub const BETA_SUM: f64 = 0.006502;
const LIFE: f64 = 2.5e-5;
/// Neutrony ze zrodla rozruchowego [1/s].
const SEED: f64 = 1.0e-6;
/// Cieplo z produktow rozpadu: siedem grup o stalych 1, 0,1, 0,01... [1/s].
const AFTER: [f64; 7] = [0.0312, 0.0197, 0.0124, 0.0078, 0.0049, 0.0031, 0.0020];

/// Reaktywnosc [dolary]: zimny rdzen bez wodoru, wszystkie bebny razem, wodor przy pelnej mocy.
const REST: f64 = -5.0;
const DRUM: f64 = 10.0;
const HYDROGEN: f64 = 1.5;
/// Paliwo na kelwin [bez jednostki]. Przyjete.
const DOPPLER: f64 = -1.5e-5;
const THIN: f64 = 8.3e-4;

/// Rdzen w trzech kawalkach wzdluz przeplywu: ile robia ciepla, ile maja pojemnosci [MJ/K] i jak oddaja cieplo wodorowi [MW/K].
const SHARE: [f64; 3] = [0.36, 0.40, 0.24];
const FUEL_C: f64 = 2.5 / 3.0;
const FUEL_UA: f64 = 0.25;
/// Reflektor: jaka czesc mocy grzeje go promieniowaniem, pojemnosc i wymiana ciepla.
const MIRROR: f64 = 0.05;
const MIRROR_C: f64 = 1.9;
const MIRROR_UA: f64 = 0.092;
/// Cieplo, ktore scianka dyszy zabiera gazowi przy pelnej mocy [MW].
const JACKET: f64 = 12.3;

/// Zbiornik ma lekkie cisnienie, wiec bez pompy plynie jeszcze taka czesc pelnego przeplywu.
pub const TRICKLE: f64 = 0.05;
/// Dziura w rurze miedzy zaworem a pompa gubi tyle [kg/s].
pub const LEAK: f64 = 3.0;
/// Bebny obraca silnik krokowy, a SCRAM sprezyny [stopnie/s].
const TURN: f64 = 5.0;
const SNAP: f64 = 120.0;
/// Zepsute napedy obracaja wszystkie bebny naraz tak szybko jak w probie Kiwi-TNT [stopnie/s].
const FLING: f64 = 4000.0;
/// Stopione paliwo rozrywa rdzen, gdy ogrzalo sie o tyle [K] szybciej, niz cieplo zdazylo uciec do wodoru [s]. Przyjete.
const JOLT: f64 = 400.0;
const ESCAPE: f64 = 0.1;
/// Kawalki odlatuja od siebie w tyle [s] i zabieraja tyle reaktywnosci [dolary].
const APART: f64 = 1.5e-3;
const LOOSE: f64 = 30.0;
/// Tyle paliwa zostaje na tarczy po wybuchu [czesc rdzenia] i tyle ma powierzchni, ktora swieci w kosmos [m2].
const REMNANT: f64 = 0.05;
const SPLASH: f64 = 6.0;
/// Z urwanej rury leci tyle wodoru [kg/s].
const TORN: f64 = 6.0;
/// Paliwo peka, gdy grzeje sie szybciej [K/s], wodor wyzera je powyzej tej temperatury, a potem ono sie topi [K].
pub const SHOCK: f64 = 80.0;
pub const EDGE: f64 = 2950.0;
pub const MELT: f64 = 3100.0;
/// Tyle wodoru automat zostawia na dochladzanie: jaka czesc zbiornika.
pub const SPARE: f64 = 0.05;
/// Pompa nie wciagnie wodoru, ktory zawrzal w cieplych rurach [K].
const DAMP: f64 = 45.0;
/// Rdzen czeka na pompe rozgrzany do tylu [K].
const IDLE: f64 = 900.0;
/// Turbina ciagnie pelna moca, gdy gaz przed nia ma tyle [K].
const WARM: f64 = 255.0;

/// Entalpia wodoru przy ok. 40 barach [kJ/kg]: co 20 K do 400 K, wyzej co 100 K.
const COLD_H: [f64; 20] = [46.6, 303.8, 695.9, 994.4, 1283.4, 1591.3, 1917.5, 2253.0, 2589.0, 2920.1, 3244.2, 3561.0, 3871.3, 4176.4, 4477.6, 4775.7, 5071.7, 5366.1, 5659.5, 5952.1];
/// To samo od 400 K: przyrost nad 298 K [kJ/mol].
const HOT_H: [f64; 27] = [2.96, 5.88, 8.81, 11.75, 14.70, 17.68, 20.68, 23.72, 26.80, 29.92, 33.08, 36.29, 39.54, 42.83, 46.17, 49.54, 52.95, 56.40, 59.88, 63.39, 66.93, 70.50, 74.10, 77.72, 81.37, 85.04, 88.74];
const MOLE: f64 = 2.01588;
const NODES: usize = 46;
/// Na tyle czesci dzieli sie krok, gdy moc rosnie blyskawicznie.
const SHARP: usize = 200;

fn node(n: usize) -> (f64, f64) {
    if n < 20 { (20.0 * (n + 1) as f64, COLD_H[n]) } else { (400.0 + 100.0 * (n - 19) as f64, 5952.1 + (HOT_H[n - 19] - HOT_H[0]) * 1000.0 / MOLE) }
}
/// Entalpia czasteczkowego wodoru [kJ/kg].
pub fn enthalpy(t: f64) -> f64 {
    let n = if t < 400.0 { (t / 20.0 - 1.0).max(0.0) as usize } else { 19 + ((t - 400.0) / 100.0) as usize }.min(NODES - 2);
    let ((a, x), (b, y)) = (node(n), node(n + 1));
    x + (y - x) * (t - a) / (b - a)
}
/// Temperatura, przy ktorej wodor ma taka entalpie, i cieplo wlasciwe w tym miejscu.
fn heat(h: f64) -> (f64, f64) {
    let (mut lo, mut hi) = (0, NODES - 1);
    while hi - lo > 1 {
        let m = (lo + hi) / 2;
        if node(m).1 > h { hi = m } else { lo = m }
    }
    let ((a, x), (b, y)) = (node(lo), node(hi));
    ((a + (h - x) * (b - a) / (y - x)).max(14.0), (y - x) / (b - a))
}
/// Ile ciepla pochlonely czasteczki, ktore rozpadly sie na atomy [kJ/kg]: stala rownowagi z energii swobodnej atomu wodoru.
fn split(t: f64, bar: f64) -> f64 {
    if t < 1500.0 { return 0.0 }
    let k = (-2.0 * (227.9 - 0.0606 * t) / (8.314e-3 * t)).exp();
    (k / (4.0 * bar.max(0.2) + k)).sqrt() * 452.0e3 / MOLE
}
/// Entalpia goracego gazu razem z rozpadem czasteczek i odwrotnosc tej funkcji.
fn full(t: f64, bar: f64) -> f64 {
    enthalpy(t) + split(t, bar)
}
fn hot(h: f64, bar: f64) -> f64 {
    let mut t = heat(h).0;
    if t < 1500.0 { return t }
    for _ in 0..5 {
        let slope = (full(t + 1.0, bar) - full(t - 1.0, bar)) / 2.0;
        t -= (full(t, bar) - h) / slope;
    }
    t
}
/// Entalpia gazu w komorze przy pelnym cisnieniu [kJ/kg].
fn full_heat(t: f64) -> f64 {
    full(t, PRESS)
}
/// Predkosc gazu z dyszy to ta liczba razy pierwiastek z temperatury w komorze [m/s]. Wzor na rozprezanie w prozni:
/// wykladnik 1,3, a 7% zabiera tarcie, rozchylenie strumienia i niepelne laczenie sie atomow.
fn cone(bell: f64) -> f64 {
    let g = 1.3f64;
    let r = 8314.5 / MOLE;
    let area = |m: f64| (2.0 / (g + 1.0) * (1.0 + (g - 1.0) / 2.0 * m * m)).powf((g + 1.0) / (2.0 * (g - 1.0))) / m;
    let (mut lo, mut hi) = (1.0, 40.0);
    for _ in 0..50 {
        let m = 0.5 * (lo + hi);
        if area(m) < bell { lo = m } else { hi = m }
    }
    let cool = 1.0 / (1.0 + (g - 1.0) / 2.0 * lo * lo);
    let gas = (2.0 * g / (g - 1.0) * r * (1.0 - cool)).sqrt();
    // Resztka cisnienia na wylocie tez pcha.
    let rest = cool.powf(g / (g - 1.0)) * bell * r.sqrt() / (g.sqrt() * (2.0 / (g + 1.0)).powf((g + 1.0) / (2.0 * (g - 1.0))));
    0.934 * (gas + rest)
}

/// Kinetyka punktowa: dokladne rozwiazanie rownania liniowego w kroku, wiec duzy krok niczego nie rozbuja.
fn kinetics(n: &mut f64, groups: &mut [f64; 6], rho: f64, dt: f64) {
    let steps = if rho > BETA_SUM { ((rho - BETA_SUM) / LIFE * dt / 0.5).ceil().clamp(1.0, 60.0) } else { 1.0 };
    let dt = dt / steps;
    let w = (rho - BETA_SUM) / LIFE;
    for _ in 0..steps as usize {
        let source = SEED + (0..6).map(|i| LAMBDA[i] * groups[i]).sum::<f64>();
        let g = (w * dt).min(60.0).exp();
        *n = (*n * g + if w.abs() > 1.0e-9 { source * (g - 1.0) / w } else { source * dt }).clamp(0.0, 1.0e6);
        for i in 0..6 {
            let e = (-LAMBDA[i] * dt).exp();
            groups[i] = groups[i] * e + BETA[i] / LIFE * *n * (1.0 - e) / LAMBDA[i];
        }
    }
}
fn settled(n: f64) -> [f64; 6] {
    std::array::from_fn(|i| BETA[i] * n / (LAMBDA[i] * LIFE))
}
/// Ile obrot bebna odslania rdzen: 0 bor przy rdzeniu, 1 beryl.
pub fn bare(angle: f64) -> f64 {
    (1.0 - angle.to_radians().cos()) / 2.0
}

/// Stan silnika.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Rocket {
    groups: [f64; 6],
    decay: [f64; 7],
    /// Obrot kazdego bebna i ten, do ktorego maja dojsc.
    pub drums: [f64; DRUMS],
    pub want: f64,
    /// Beben, ktory obrocil sie do konca i tak zostal.
    pub jam: Option<usize>,
    /// Paliwo od wlotu do wylotu, reflektor i rury z pompa [K].
    pub fuel: [f64; 3],
    pub mirror: f64,
    pub pipe: f64,
    /// Wodor za scianka dyszy, za reflektorem (tym gazem kreci sie turbina) i w komorze przed dysza [K].
    pub jacket: f64,
    pub drive: f64,
    pub chamber: f64,
    /// Cisnienie w komorze [bar].
    pub press: f64,
    /// Przeplyw przez rdzen [kg/s], obroty pompy (1 to pelne) i na ile otwarta jest jej turbina.
    pub flow: f64,
    pub pump: f64,
    pub throttle: f64,
    /// Zawor glowny: rozkaz i polozenie. Pompa: rozkaz.
    pub open: bool,
    pub valve: f64,
    pub spin: bool,
    /// Awarie: pompa stoi, zawor sie zacial zamkniety, przecieka rura, a rozruch idzie bez ograniczen.
    pub dead: bool,
    pub shut: bool,
    pub leak: bool,
    pub hasty: bool,
    /// Wodor w zbiorniku i ten, ktory uciekl dziura [kg].
    pub tank: f64,
    pub spilled: f64,
    /// Ciag [kN], impuls wlasciwy [s], uzyskana zmiana predkosci [m/s] i czas pracy z ciagiem [s].
    pub thrust: f64,
    pub isp: f64,
    pub gained: f64,
    pub burn: f64,
    /// Jaka czesc paliwa popekala, a jaka sie stopila.
    pub cracks: f64,
    pub slag: f64,
    /// Jak szybko grzeje sie paliwo [K/s].
    pub haste: f64,
    /// Najgoretsze miejsce rdzenia teraz i od poczatku [K].
    pub peak: f64,
    pub top: f64,
    cone: f64,
    /// O ile goretsza jest teraz strona przy zacietym bebnie [K].
    skew: f64,
    /// Temperatura gazu, do ktorej automat teraz dazy [K], i jego plan przeplywu [kg/s].
    ramp: f64,
    plan: f64,
    /// Trwa dochladzanie; od kiedy brakuje wodoru wzgledem mocy.
    cooling: bool,
    short: f64,
    /// Napedy oszalaly i obracaja wszystkie bebny naraz do konca.
    pub wild: bool,
    /// O ile ogrzalo sie paliwo, zanim cieplo zdazylo uciec [K].
    jolt: f64,
    /// Jak daleko rozlecial sie rdzen: 0 caly, 1 wybuchl, i kiedy to sie stalo [s].
    torn: f64,
    pub burst: Option<f64>,
}

impl Rocket {
    /// Sredni obrot bebnow i to, ile odslaniaja: 0 rdzen zgaszony, 1 najwiecej neutronow wraca.
    pub fn angle(&self) -> f64 {
        self.drums.iter().sum::<f64>() / DRUMS as f64
    }
    pub fn bright(&self) -> f64 {
        self.drums.iter().map(|a| bare(*a)).sum::<f64>() / DRUMS as f64
    }
    /// Najgoretszy kawalek rdzenia [K].
    fn most(&self) -> f64 {
        self.fuel.iter().copied().fold(0.0, f64::max)
    }
    /// O ile mocniej grzeje strona przy zacietym bebnie.
    pub fn tilt(&self) -> f64 {
        self.jam.map_or(0.0, |n| 0.15 * (bare(self.drums[n]) - self.bright()).max(0.0))
    }
    /// Czy pompa ma co tloczyc: 0 sama para, 1 ciecz.
    pub fn wet(&self) -> f64 {
        ((DAMP + 15.0 - self.pipe) / 15.0).clamp(0.0, 1.0)
    }
    /// Entalpia goracego gazu w komorze [kJ/kg].
    pub fn gulp(&self) -> f64 {
        full(self.chamber, self.press)
    }
    /// Czy automat akurat przepuszcza wodor, zeby odebrac cieplo wylaczonemu rdzeniowi.
    pub fn cooling(&self) -> bool {
        self.cooling
    }
    /// Zawor glowny jedzie tam, gdzie mu kazano.
    fn slide(&mut self, dt: f64) {
        let goal = (self.open && !self.shut) as u8 as f64;
        self.valve += (goal - self.valve).clamp(-dt / 0.8, dt / 0.8);
    }
}

impl Spec {
    /// Wielkosc silnika wzgledem SNRE.
    pub fn scale(&self) -> f64 {
        self.rated / POWER
    }
    /// Czy w tym reaktorze wymienia sie paliwo. Silnik leci z jednym zapasem uranu: nie ma hali, basenu ani suwnicy, a wczesniej konczy sie wodor.
    pub fn refuels(&self) -> bool {
        !self.magic && self.engine.is_none()
    }
}

impl Plant {
    /// Silnik, ktory od kilku minut pracuje z pelnym ciagiem, albo zimny i wylaczony.
    pub(super) fn ignite(&mut self, cold: bool) {
        let Some(e) = self.spec.engine else { return };
        let mut r = Rocket { fuel: [280.0; 3], mirror: 260.0, pipe: 200.0, jacket: 200.0, drive: 250.0, chamber: 280.0, tank: e.tank, cone: cone(e.bell), ramp: 280.0, ..Default::default() };
        (self.neutrons, self.iodine, self.xenon) = (if cold { 1.0e-9 } else { 1.0 }, 0.0, 0.0);
        if !cold {
            r.fuel = [1380.0, 2390.0, 2860.0];
            (r.mirror, r.pipe, r.drive, r.chamber, r.press) = (430.0, 21.0, WARM, HOT, PRESS);
            (r.open, r.spin, r.valve, r.pump, r.throttle, r.flow) = (true, true, 1.0, (1.0 / e.pump).min(1.0), 0.8, FLOW * self.spec.scale());
            (r.ramp, r.plan) = (HOT, r.flow);
            // Krotko zyjace produkty rozpadu juz sa, dlugo zyjacych jeszcze nie ma.
            r.decay = std::array::from_fn(|i| AFTER[i] * (1.0 - (-300.0 * 0.1f64.powi(i as i32)).exp()));
        }
        r.groups = settled(self.neutrons);
        r.peak = r.most();
        self.rocket = r;
        (self.starting, self.shattered) = (cold, false);
        if !cold {
            // Bebny stoja tam, gdzie moc sie nie zmienia.
            for _ in 0..40 {
                let goal = (self.rocket.bright() - self.balance_of() / (DRUM * BETA_SUM)).clamp(0.0, 1.0);
                self.rocket.drums = [(1.0 - 2.0 * goal).acos().to_degrees(); DRUMS];
            }
            self.rocket.want = self.rocket.angle();
        }
        self.show();
    }

    /// Moc cieplna silnika [MW] i cieplo z samych produktow rozpadu.
    pub(super) fn blaze(&self) -> f64 {
        self.kept() * (self.neutrons * (1.0 - AFTER.iter().sum::<f64>()) + self.rocket.decay.iter().sum::<f64>())
    }
    pub(super) fn embers(&self) -> f64 {
        self.kept() * self.rocket.decay.iter().sum::<f64>()
    }
    /// Pelna moc tej czesci rdzenia, ktora jest jeszcze na statku [MW].
    fn kept(&self) -> f64 {
        self.spec.rated * if self.rocket.burst.is_some() { REMNANT } else { 1.0 }
    }

    /// Reaktywnosc: bebny, paliwo, wodor, ksenon i uszkodzenia.
    fn balance_of(&self) -> f64 {
        let r = &self.rocket;
        let mean = r.fuel.iter().sum::<f64>() / 3.0;
        DOPPLER * (mean - 300.0) - self.poisoning() + BETA_SUM * (REST + DRUM * r.bright() + HYDROGEN * self.gas_worth() - 4.0 * r.cracks - 14.0 * r.slag - LOOSE * r.torn)
    }
    /// Ile wodoru jest w kanalach wzgledem pelnej mocy: tym wiecej, im wieksze cisnienie i nizsza temperatura.
    fn gas_worth(&self) -> f64 {
        let r = &self.rocket;
        let mid = [0.5 * (r.drive + r.fuel[0].min(1200.0)), 0.75 * r.fuel[1], 0.85 * r.fuel[2]];
        (r.press / PRESS * mid.iter().map(|t| 1.0 / t.max(30.0)).sum::<f64>() / 3.0 / THIN).min(2.0)
    }

    /// Czemu blokada nie pozwala teraz dalej odslaniac rdzenia.
    pub(super) fn drum_block(&self) -> Option<&'static str> {
        if self.racing > 0.22 && self.neutrons > 1.0e-7 { return Some("Blokada zatrzymuje bębny: moc rośnie za szybko") }
        if self.rocket.haste > 0.8 * SHOCK { return Some("Blokada zatrzymuje bębny: rdzeń nagrzewa się za szybko") }
        (self.neutrons > 1.08).then_some("Blokada zatrzymuje bębny: moc jest już za duża")
    }
    /// Operator obraca bebny suwakiem: 1 to bor przy rdzeniu, tak jak prety wsuniete do konca.
    pub(super) fn twist(&mut self, goal: f64) {
        let goal = HALF * (1.0 - goal);
        if goal > self.rocket.want + 1.0e-6 {
            if let Some(why) = self.block() { return self.murmur(why) }
        }
        let pace = if self.guard { 0.4 * TURN } else { TURN } * DT;
        self.rocket.want += (goal - self.rocket.want).clamp(-TURN * DT, pace);
    }

    /// Zawor glowny, turbopompa i awarie z przyciskow.
    pub fn open_tank(&mut self, open: bool) {
        if self.rocket.open == open { return }
        self.rocket.open = open;
        self.log(if open { "Otwiera się zawór wodoru" } else { "Zamyka się zawór wodoru" });
    }
    pub fn spin_up(&mut self, on: bool) {
        if self.rocket.spin == on || self.shattered { return }
        self.rocket.spin = on;
        if !self.auto { self.rocket.throttle = if on { 0.2 } else { 0.0 } }
        self.log(if on { "Rusza turbopompa" } else { "Turbopompa zwalnia" });
    }
    pub fn fail_pump(&mut self) {
        if self.shattered { return }
        self.rocket.dead = !self.rocket.dead;
        self.log(if self.rocket.dead { "Staje turbopompa" } else { "Turbopompa naprawiona" });
    }
    pub fn fail_valve(&mut self) {
        if self.shattered { return }
        self.rocket.shut = !self.rocket.shut;
        self.log(if self.rocket.shut { "Zawór wodoru zacina się zamknięty" } else { "Zawór wodoru znów działa" });
    }
    pub fn fail_drum(&mut self) {
        if self.shattered { return }
        self.rocket.jam = if self.rocket.jam.is_some() { None } else { Some(0) };
        self.log(if self.rocket.jam.is_some() { "Bęben obraca się sam do końca i zacina" } else { "Zacięty bęben znów się obraca" });
    }
    pub fn fail_pipe(&mut self) {
        if self.shattered { return }
        self.rocket.leak = !self.rocket.leak;
        self.log(if self.rocket.leak { "Wodór ucieka z pękniętej rury" } else { "Dziura w rurze zatkana" });
    }
    pub fn fail_drums(&mut self) {
        if self.shattered { return }
        self.rocket.wild = !self.rocket.wild;
        self.log(if self.rocket.wild { "Wszystkie bębny obracają się naraz do końca" } else { "Bębny znów słuchają poleceń" });
    }

    /// Ile wodoru potrzeba, zeby dochlodzic rdzen [kg].
    pub fn spare(&self) -> f64 {
        self.spec.engine.map_or(0.0, |e| SPARE * e.tank)
    }
    /// Czy silnik da sie uruchomic od nowa.
    pub(crate) fn relight(&self) -> bool {
        let r = &self.rocket;
        r.tank > 1.2 * self.spare() && r.slag == 0.0 && !r.wild && r.drums.iter().enumerate().all(|(n, a)| *a < 4.0 || r.jam == Some(n))
    }

    /// Automat: temperatura gazu rosnie w bezpiecznym tempie, przeplyw idzie za ciagiem, a moc za przeplywem.
    fn fly_by_wire(&mut self, dt: f64) {
        let e = self.spec.engine.unwrap();
        let full = FLOW * self.spec.scale();
        let power = self.blaze();
        let r = &mut self.rocket;
        // Turbina potrzebuje kwadratu przeplywu, a goretszy gaz ciagnie mocniej.
        let drive = r.drive;
        let gate = |flow: f64| ((flow / (full * e.pump)).powi(2) * WARM / drive.max(40.0)).clamp(0.0, 1.0);
        if self.scram.is_some() {
            r.want = 0.0;
            // Dochladzanie: najpierw pompa, potem samo cisnienie zbiornika, krotkimi porcjami.
            if r.peak > 1000.0 { r.cooling = true } else if r.peak < 600.0 { r.cooling = false }
            r.open = r.cooling;
            r.spin = r.cooling && r.peak > 1500.0;
            r.throttle = if r.spin { gate((0.25 * full).max(1.6 * power / (full_heat(1900.0) / 1000.0))) } else { 0.0 };
            (r.ramp, r.plan) = (r.chamber, 0.0);
            return;
        }
        r.cooling = false;
        let ready = r.open && r.valve > 0.5;
        // Bez wodoru rdzenia nie wolno grzac, a bez pompy tylko troche.
        let pumped = r.spin && r.wet() > 0.5;
        // Zapas do granicy paliwa; przy dlawieniu wiekszy, bo moc spada wolniej niz przeplyw.
        let limit = (2.0 * (EDGE - 35.0 - r.peak)).min(0.0) - if r.plan > (self.target + 0.01) * full { 70.0 } else { 0.0 };
        let goal = if !ready { 0.0 } else if pumped { HOT + limit } else { IDLE };
        let pace = if r.hasty { 400.0 } else { 45.0 };
        // Plan nie ucieka daleko przed prawdziwa temperatura.
        r.ramp = (r.ramp + (goal - r.ramp).clamp(-60.0 * dt, pace * dt)).clamp((r.chamber - 400.0).max(0.0), r.chamber + if r.hasty { 900.0 } else { 150.0 });
        let ask = if r.spin { self.target.clamp(0.0, 1.0) * full * (r.chamber / HOT).clamp(0.1, 1.0) } else { 0.0 };
        r.plan += (ask - r.plan).clamp(-0.04 * full * dt, 0.10 * full * dt);
        r.throttle = if r.spin { gate(r.plan) } else { 0.0 };
        // Moc: tyle, ile trzeba na ogrzanie plynacego wodoru, i troche na sam rdzen.
        let rise = if r.ramp < goal - 1.0 { pace * 2.5 * self.spec.scale() } else { 0.0 };
        let lag = (r.ramp - r.chamber).clamp(-100.0, 100.0) / 25.0 * r.flow;
        let need = if ready { r.flow * (full_heat(r.ramp) - enthalpy(20.0)) / 1000.0 + rise + lag } else { 0.0 };
        let want = ((need / self.spec.rated - r.decay.iter().sum::<f64>()) / (1.0 - AFTER.iter().sum::<f64>())).clamp(1.0e-9, 1.12);
        let wish = BETA_SUM * (2.5 * (want / self.neutrons.max(1.0e-9)).ln()).clamp(-2.0, if r.hasty { 0.8 } else if self.neutrons < 1.0e-3 { 0.58 } else { 0.45 });
        let slope = DRUM * BETA_SUM / 2.0 * r.want.to_radians().sin().max(0.15) * std::f64::consts::PI / HALF;
        let d = if ready { ((wish - self.rho) / slope / 0.4).clamp(-TURN, TURN) } else { -TURN };
        r.want = (r.want + d * dt).clamp(0.0, HALF);
    }

    /// Jeden krok silnika.
    pub(super) fn fly(&mut self, dt: f64) {
        let r = &self.rocket;
        if r.burst.is_some() { return self.wreck(dt) }
        // Gdy neutronow przybywa bez czekania na te opoznione, licza sie dziesiatki mikrosekund.
        let sharp = r.wild && (r.drums.iter().any(|a| *a < HALF - 0.01) || self.rho > 0.8 * BETA_SUM || self.neutrons > 2.0 || r.jolt > 20.0);
        let parts = if sharp { SHARP } else { 1 };
        for _ in 0..parts {
            self.fly_on(dt / parts as f64);
            if self.rocket.torn >= 1.0 { return self.blow_up() }
        }
    }
    fn fly_on(&mut self, dt: f64) {
        let e = self.spec.engine.unwrap();
        let s = self.spec.scale();
        let full = FLOW * s;
        self.time += dt;
        if self.auto { self.fly_by_wire(dt) } else if self.scram.is_some() { self.rocket.want = 0.0 }

        // Bebny.
        let r = &mut self.rocket;
        let pace = if self.scram.is_some() { SNAP } else { TURN } * dt;
        for (n, a) in r.drums.iter_mut().enumerate() {
            let stray = r.wild || r.jam == Some(n);
            *a += (if stray { HALF } else { r.want } - *a).clamp(-pace, if r.wild { FLING * dt } else if stray { 4.0 * TURN * dt } else { pace });
        }
        // Zawor i przeplyw.
        r.slide(dt);
        let left = (r.tank / (0.004 * e.tank)).min(1.0);
        let wet = r.wet() * left;
        let spin = if r.dead { 0.0 } else { (r.throttle * r.drive / WARM).max(0.0).sqrt().min(1.15) * wet.max(0.1) };
        r.pump += (spin - r.pump) * dt / if spin > r.pump { 1.5 } else { 2.5 };
        r.flow = full * r.valve * (r.pump * e.pump * wet).max(TRICKLE * left);
        let lost = if r.leak { LEAK * s * r.valve * left } else { 0.0 };
        r.tank = (r.tank - (r.flow + lost) * dt).max(0.0);
        // Ostatnie krople zostaja na sciankach.
        if r.tank < 5.0e-4 * e.tank { r.tank = 0.0 }
        r.spilled += lost * dt;
        // Rury stygna od plynacego wodoru, a bez niego powoli wracaja do temperatury statku.
        let part = r.flow / full;
        r.pipe += (20.0 - r.pipe) * (1.0 - (-dt * part / 0.4).exp()) + (260.0 - r.pipe) * dt / 900.0;
        let dry = r.spin && !r.dead && r.valve > 0.5 && r.throttle > 0.0 && r.wet() < 0.3 && left > 0.5;
        let empty = r.tank <= 0.0;

        // Neutrony.
        self.rho = self.balance_of() + self.extra;
        let was = self.neutrons;
        kinetics(&mut self.neutrons, &mut self.rocket.groups, self.rho, dt);
        self.racing += (((self.neutrons / was.max(1.0e-12)).ln() / dt).clamp(-20.0, 20.0) - self.racing) * dt / 0.3;
        for i in 0..7 { self.rocket.decay[i] += (AFTER[i] * self.neutrons - self.rocket.decay[i]) * (1.0 - (-dt * 0.1f64.powi(i as i32)).exp()) }
        self.xenon += (IODINE * self.iodine - (XENON + self.spec.xenon[1] * self.neutrons) * self.xenon) * dt;
        self.iodine += (self.neutrons / 1800.0 - IODINE * self.iodine) * dt;

        // Cieplo: wodor omywa najpierw dysze, potem reflektor, a na koncu rdzen.
        let power = self.blaze();
        self.peak = self.peak.max(power);
        let r = &mut self.rocket;
        let flows = r.flow > 1.0e-6;
        let grip = |ua: f64, cp: f64| {
            if !flows { return 0.0 }
            let c = part * full * cp / 1000.0;
            c * (1.0 - (-ua * s * part.powf(0.8) / c).exp())
        };
        let mut h = enthalpy(20.0);
        if flows { h += JACKET * s * part.powf(0.8) * (r.chamber - 20.0).max(0.0) / HOT / r.flow * 1000.0 }
        let (t, cp) = heat(h);
        r.jacket = t;
        let glow = |a: f64, b: f64| 5.67e-14 * (a.powi(4) - b.powi(4));
        // Rdzen swieci na reflektor, a reflektor w kosmos.
        let shine: [f64; 3] = std::array::from_fn(|i| 0.1 * s * glow(r.fuel[i], r.mirror));
        let g = grip(MIRROR_UA, cp);
        r.mirror += (MIRROR * power + shine.iter().sum::<f64>() - 2.8 * s * glow(r.mirror, 200.0) - g * (r.mirror - t)) * dt / (MIRROR_C * s);
        if flows { h += g * (r.mirror - t) / r.flow * 1000.0 }
        r.drive = if flows { heat(h).0 } else { r.drive + (r.mirror - r.drive) * dt / 5.0 };
        let mut fast = f64::MIN;
        for i in 0..3 {
            let (t, cp) = heat(h);
            let taken = grip(FUEL_UA, cp) * (r.fuel[i] - t);
            let d = (SHARE[i] * (1.0 - MIRROR) * power - taken - shine[i]) / (FUEL_C * s);
            // Topniejace paliwo splywa, wiec juz prawie sie nie grzeje, chyba ze moc skoczyla szybciej, niz ono plynie.
            r.fuel[i] = (r.fuel[i] + d * dt).max(20.0);
            r.fuel[i] -= (r.fuel[i] - MELT - 250.0).max(0.0) * (1.0 - (-dt / ESCAPE).exp());
            if flows { h += taken / r.flow * 1000.0 }
            fast = fast.max(d);
        }
        r.haste += (fast - r.haste) * dt / 0.4;
        r.jolt += fast.max(0.0) * dt - r.jolt * dt / ESCAPE;
        // Pary paliwa i rozgrzany nagle wodor rozrywaja rdzen, a rozlatujace sie kawalki gasza reakcje.
        if r.torn > 0.0 || r.jolt > JOLT && r.most() > MELT { r.torn = (r.torn + dt / APART).min(1.0) }
        r.press = PRESS * part * (r.chamber.max(20.0) / HOT).sqrt();
        r.chamber = if flows { hot(h, r.press) } else { r.chamber + (r.most() - r.chamber) * dt / 5.0 };
        // Strona przy zacietym bebnie grzeje sie i stygnie tak wolno jak reszta paliwa, a po zgaszeniu reakcji nie ma jej juz co grzac.
        let load = (power / self.spec.rated / part.max(0.02)).min(1.0);
        r.skew += (r.tilt() * load * (r.most() - r.drive) - r.skew) * dt / 3.0;
        r.peak = r.most() + r.skew;
        r.top = r.top.max(r.peak);

        // Ciag i predkosc.
        let speed = r.cone * r.chamber.sqrt();
        r.isp = if part > 1.0e-3 { speed / G0 } else { 0.0 };
        r.thrust = r.flow * speed / 1000.0;
        r.gained += r.thrust * 1000.0 / (e.ship + r.tank) * dt;
        if part > 0.2 { r.burn += dt }

        // Co sie psuje. W ciagu milisekund nic nie zdazy odpasc ani splynac.
        let (cracks, slag, calm) = (r.cracks, r.slag, r.jolt < 0.25 * JOLT);
        let shock = calm && r.haste > SHOCK;
        if shock { r.cracks += 1.5e-4 * (r.haste - SHOCK) * dt }
        if r.peak > EDGE && part > 0.01 { r.cracks += 1.0e-4 * (r.peak - EDGE).min(400.0) * dt }
        if calm && r.peak > MELT { r.slag += 2.0e-4 * (r.peak - MELT) * dt }
        (r.cracks, r.slag) = (r.cracks.min(1.0), r.slag.min(1.0));
        let (now, melt) = (r.cracks, r.slag);
        if cracks < 0.01 && now >= 0.01 { self.log(if shock { "Paliwo pęka od zbyt szybkiego grzania" } else { "Gorący wodór wyżera paliwo" }) }
        if slag == 0.0 && melt > 0.0 { self.log("Paliwo silnika się topi") }
        if slag < 0.3 && melt >= 0.3 { self.log("Stopiony rdzeń wypływa przez dyszę") }
        if dry && self.time > 1.0 { self.murmur("Turbopompa zasysa parę: rury są jeszcze ciepłe") }
        if empty { self.log("Koniec wodoru") }

        self.watch_over(dt, power / self.spec.rated, part);
        if self.starting && self.rocket.chamber > 0.97 * HOT && part > 0.25 {
            self.starting = false;
            self.log("Silnik rozgrzany do pełnej temperatury");
        }
        self.show();
    }

    /// Koniec silnika: rdzen, bebny, reflektor, pompa i dysza rozlatuja sie w kosmos, a na tarczy zostaje rozchlapane paliwo.
    fn blow_up(&mut self) {
        self.shattered = true;
        let r = &mut self.rocket;
        r.burst = Some(self.time);
        (r.slag, r.cracks, r.haste, r.jolt, r.skew) = (1.0, 1.0, 0.0, 0.0, 0.0);
        (r.wild, r.jam, r.leak, r.dead, r.spin, r.cooling) = (false, None, false, true, false, false);
        (r.pump, r.throttle, r.flow, r.press, r.thrust, r.isp) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        r.want = HALF;
        self.log("Rdzeń paruje i rozrywa silnik");
        self.show();
    }
    /// Wrak: reakcja juz nie wroci, resztki paliwa stygna promieniowaniem, a przez otwarty zawor ucieka wodor.
    fn wreck(&mut self, dt: f64) {
        let e = self.spec.engine.unwrap();
        let s = self.spec.scale();
        self.time += dt;
        self.rho = self.balance_of();
        kinetics(&mut self.neutrons, &mut self.rocket.groups, self.rho, dt);
        self.racing = 0.0;
        for i in 0..7 { self.rocket.decay[i] += (AFTER[i] * self.neutrons - self.rocket.decay[i]) * (1.0 - (-dt * 0.1f64.powi(i as i32)).exp()) }
        let power = self.blaze();
        let r = &mut self.rocket;
        r.slide(dt);
        let lost = (TORN * s * r.valve * (r.tank / (0.004 * e.tank)).min(1.0) * dt).min(r.tank);
        (r.tank, r.spilled) = (r.tank - lost, r.spilled + lost);
        let empty = r.tank < 5.0e-4 * e.tank;
        if empty { r.tank = 0.0 }
        let c = FUEL_C * s * REMNANT;
        for t in &mut r.fuel { *t += (power - SPLASH * s * 5.67e-14 * (t.powi(4) - 200.0f64.powi(4))) / 3.0 / c * dt }
        for t in [&mut r.mirror, &mut r.pipe, &mut r.jacket, &mut r.drive, &mut r.chamber] { *t += (200.0 - *t) * dt / 300.0 }
        r.peak = r.most();
        if empty { self.log("Koniec wodoru") }
        self.show();
    }

    /// Zabezpieczenia: dzialaja z automatem albo same.
    fn watch_over(&mut self, dt: f64, power: f64, part: f64) {
        let r = &mut self.rocket;
        r.short = if power > 0.08 && part < 0.5 * power && r.peak > 1500.0 { r.short + dt } else { 0.0 };
        if !self.guarded() || self.scram.is_some() { return }
        let (r, spare) = (&self.rocket, self.spare());
        let live = self.neutrons > 1.0e-6;
        let why = if r.short > 0.4 { Trip::Flow } else if r.peak > EDGE + 60.0 { Trip::Heat } else if self.neutrons > 1.25 { Trip::Flux } else if self.racing > 0.6 && live && !r.hasty { Trip::Period } else if r.tank < spare && live { Trip::Empty } else { return };
        self.trip(why);
    }

    /// Wspolne pola, z ktorych korzysta reszta gry.
    fn show(&mut self) {
        let r = &self.rocket;
        self.rods = 1.0 - r.drums.iter().enumerate().find(|(n, _)| r.jam != Some(*n)).map_or(0.0, |d| *d.1) / HALF;
        self.fuel = r.fuel.iter().sum::<f64>() / 3.0 - 273.15;
        self.dry = r.peak - 273.15;
        self.thrust = r.thrust;
    }
}

/// Co zrobic przy awarii silnika: jeden nastepny ruch.
pub fn advice(p: &Plant) -> Option<(crate::remedy::Move, &'static str)> {
    use crate::remedy::Move::*;
    let r = &p.rocket;
    if r.burst.is_some() {
        return Some(if r.open && !r.shut && r.tank > 0.0 { (Watch, "Zamknij Zawór wodoru, bo zapas ucieka urwaną rurą. Automat już nim nie steruje.") } else { (Lost, "Tak szybkiego skoku mocy nikt nie zdąży zatrzymać. Naciśnij Od nowa, a dostaniesz cały silnik.") });
    }
    if r.wild && r.slag == 0.0 { return Some((Watch, "Kliknij Bębny obracają się naraz jeszcze raz: załoga odzyska nad nimi kontrolę.")) }
    if r.slag >= 0.3 { return Some((Lost, "Tego rdzenia nie da się już uratować. Naciśnij Od nowa i spróbuj zareagować wcześniej.")) }
    let on = p.scram.is_none() && p.neutrons > 1.0e-4;
    let hot = r.peak > 1000.0;
    if !on && r.slag > 0.0 && !hot {
        return Some(if r.open && !r.shut && r.tank > 0.0 && !p.auto { (Watch, "Rdzeń jest już zimny. Zamknij Zawór wodoru, żeby reszta nie uciekła.") } else { (Lost, "Tego rdzenia nie da się już uratować. Naciśnij Od nowa i spróbuj zareagować wcześniej.") });
    }
    if on && (r.dead || r.slag > 0.0 || r.shut) { return Some((Scram, "Naciśnij SCRAM. Reaktor musi zgasnąć, zanim zabraknie wodoru, który odbiera z niego ciepło.")) }
    if on && r.haste > SHOCK { return Some((Scram, "Naciśnij SCRAM, zanim popęka więcej paliwa. Następnym razem grzej rdzeń wolniej niż 80 °C na sekundę.")) }
    if on && r.peak > EDGE { return Some((Scram, "Zmniejsz moc albo naciśnij SCRAM. Paliwo jest za gorące i wodór je wyżera.")) }
    if on && r.leak { return Some((Scram, "Naciśnij SCRAM. Dziury nie zatkasz w czasie pracy, a uciekający wodór jest potrzebny do ochłodzenia rdzenia.")) }
    if r.shut && hot { return Some((Watch, "Bez wodoru rdzeń stygnie tylko promieniowaniem. Kliknij Zacięty zawór jeszcze raz: załoga odblokuje go ręcznie.")) }
    if !on && r.leak && r.open && !hot && !p.auto { return Some((Watch, "Rdzeń jest już chłodny. Zamknij Zawór wodoru, żeby reszta nie uciekła.")) }
    if !on && r.tank > 0.0 && hot && !p.auto && !r.open { return Some((Watch, "Otwórz Zawór wodoru. Wyłączony rdzeń dalej się grzeje i trzeba go chłodzić choćby słabym przepływem.")) }
    if !on && hot && (r.dead || r.leak) { return Some((Watch, "Nic więcej nie musisz robić. Wodór płynie pod ciśnieniem zbiornika i chłodzi rdzeń. Przyspiesz czas i patrz na paliwo.")) }
    if on && r.jam.is_some() { return Some((Watch, "Można lecieć dalej z trochę chłodniejszym gazem. Reszta bębnów wystarczy, żeby zgasić reaktor.")) }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> Plant {
        Plant::new(ROCKET)
    }
    /// Zimny silnik, zawor i pompa wlaczone, gdy przyjdzie na nie pora.
    fn start(hasty: bool) -> Plant {
        let mut p = engine();
        p.cool_down();
        p.rocket.hasty = hasty;
        p.open_tank(true);
        p.run(20.0);
        p.spin_up(true);
        p
    }

    fn info(p: &Plant) -> String {
        let r = &p.rocket;
        format!("t {:.1} n {:.4} P {:.1} MW, F {:.1} kN, {:.2} kg/s, {:.0} s, gaz {:.0} K, paliwo {:.0?}, bebny {:.1}, rho {:.3} $, {:.0} K/s, rury {:.0} K, zostalo {:.0} kg, dv {:.0}, pekniecia {:.3}, stop {:.2}, {:?}", p.time, p.neutrons, p.power(), r.thrust, r.flow, r.isp, r.chamber, r.fuel, r.angle(), p.rho / BETA_SUM, r.haste, r.pipe, r.tank, r.gained, r.cracks, r.slag, p.events)
    }
    fn near(a: f64, b: f64, part: f64) -> bool {
        (a - b).abs() <= part * b.abs()
    }

    /// Punkt pracy SNRE z notatek: 365 MW, 73 kN, 8,5 kg/s, ok. 875 s.
    #[test]
    fn liczby_kontrolne() {
        let mut p = engine();
        p.run(300.0);
        let r = &p.rocket;
        assert!(near(p.power(), 365.0, 0.02) && near(r.thrust, 73.0, 0.02) && near(r.flow, 8.5, 0.02) && near(r.isp, 875.0, 0.02), "{}", info(&p));
        assert!(near(r.chamber, 2700.0, 0.02) && near(r.press, 31.0, 0.05) && r.peak < EDGE && r.cracks == 0.0, "{}", info(&p));
        // Strumien nie moze niesc wiecej energii, niz daje rdzen.
        let jet = r.flow * (r.isp * G0).powi(2) / 2.0e6;
        assert!((0.8..0.92).contains(&(jet / p.power())), "{jet}");
        // Impuls 900 s to 8826 m/s: 40 kN wymaga 4,53 kg/s i 177 MW w strumieniu.
        let v = 900.0 * G0;
        assert!(near(v, 8826.0, 0.001) && near(40_000.0 / v, 4.53, 0.002) && near(40_000.0 * v / 2.0e6, 177.0, 0.003));
    }
    /// Czas, w ktorym moc rosnie e razy po skoku reaktywnosci bez sprzezen.
    #[test]
    fn okres_reaktora() {
        for (dollars, period) in [(0.1, 98.6), (0.2, 36.9), (0.5, 5.74)] {
            let (mut n, mut g) = (1.0, settled(1.0));
            let mut run = |t: f64| { for _ in 0..(t / 0.01) as usize { kinetics(&mut n, &mut g, dollars * BETA_SUM, 0.01) } n };
            run(4.0 * period);
            let a = run(period);
            let b = run(period);
            assert!(near(period / (b / a).ln(), period, 0.02), "{dollars}: {}", period / (b / a).ln());
        }
    }
    #[test]
    fn spadek_mocy_po_wylaczeniu() {
        let (mut n, mut g) = (1.0, settled(1.0));
        let mut at = 0.0;
        for (t, left) in [(0.1, 0.16), (1.0, 0.13), (10.0, 0.054), (60.0, 0.011)] {
            while at < t - 1.0e-6 { kinetics(&mut n, &mut g, -5.0 * BETA_SUM, 0.01); at += 0.01 }
            assert!(near(n, left, 0.06), "{t} s: {n}");
        }
    }
    /// Krok dziesiec razy krotszy daje to samo.
    #[test]
    fn dlugosc_kroku() {
        let go = |dt: f64| {
            let (mut n, mut g, mut top, mut sum) = (1.0f64, settled(1.0), 0.0f64, 0.0);
            // Skok powyzej jednego dolara, ktory gasi wlasne cieplo.
            for _ in 0..(20.0 / dt) as usize {
                kinetics(&mut n, &mut g, 1.2 * BETA_SUM - 2.0e-4 * sum, dt);
                sum += n * dt;
                top = top.max(n);
            }
            (top, sum)
        };
        let (a, b) = (go(0.01), go(0.001));
        assert!(near(a.0, b.0, 0.05) && near(a.1, b.1, 0.01), "{a:?} {b:?}");
    }
    #[test]
    fn cieplo_powylaczeniowe() {
        let mut d = [0.0; 7];
        let mut go = |n: f64, t: f64| {
            for i in 0..7 { d[i] += (AFTER[i] * n - d[i]) * (1.0 - (-t * 0.1f64.powi(i as i32)).exp()) }
            d.iter().sum::<f64>()
        };
        go(1.0, 1800.0);
        let mut at = 0.0;
        for (t, left) in [(1.0, 0.0490), (60.0, 0.0139), (600.0, 0.00445), (3600.0, 0.00080)] {
            let now = go(0.0, t - at);
            at = t;
            assert!(near(now, left, 0.03), "{t} s: {now}");
        }
    }
    /// Wodor hamuje neutrony, wiec przy stalych bebnach moc sama idzie za przeplywem i sie nie rozbuja.
    #[test]
    fn moc_idzie_za_przeplywem() {
        let mut p = engine();
        p.run(60.0);
        (p.auto, p.guard) = (false, false);
        p.rocket.want = p.rocket.angle();
        p.run(60.0);
        let (was, flow) = (p.power(), p.rocket.flow);
        p.rocket.throttle *= 1.2;
        p.run(60.0);
        let mid = p.power();
        let mut swing = 0.0f64;
        for _ in 0..60 { p.run(1.0); swing = swing.max((p.power() - mid).abs() / mid) }
        assert!(p.rocket.flow > 1.05 * flow && mid > 1.03 * was && swing < 0.02, "{was} {mid} {swing} {}", info(&p));
    }

    #[test]
    fn rozruch_lot_i_dochladzanie() {
        let mut p = start(false);
        p.run(230.0);
        assert!(!p.starting && p.scram.is_none() && p.rocket.thrust > 70.0 && p.rocket.cracks == 0.0, "{}", info(&p));
        // Polowa ciagu, prawie ten sam impuls wlasciwy.
        p.target = 0.4;
        p.run(60.0);
        assert!(p.scram.is_none() && near(p.rocket.thrust, 29.2, 0.05) && p.rocket.isp > 850.0 && p.rocket.cracks < 0.01, "{}", info(&p));
        p.target = 1.0;
        p.run(60.0);
        assert!(p.scram.is_none() && p.rocket.thrust > 71.0, "{}", info(&p));
        p.trip(Trip::Manual);
        p.run(30.0);
        assert!(p.rocket.cooling() && (0.1..25.0).contains(&p.rocket.thrust), "{}", info(&p));
        let before = p.rocket.tank;
        p.run(3600.0);
        assert!(p.rocket.peak < 1100.0 && before - p.rocket.tank < p.spare() && p.rocket.cracks < 0.01, "{}", info(&p));
        // Drugi rozruch.
        assert!(p.reset(), "{}", info(&p));
        p.open_tank(true);
        p.run(20.0);
        p.spin_up(true);
        p.run(230.0);
        assert!(p.scram.is_none() && p.rocket.thrust > 70.0, "{}", info(&p));
    }
    /// Zimny rdzen pelen wodoru i z zacietym bebnem dalej jest zgaszony.
    #[test]
    fn zimny_silnik_jest_zgaszony() {
        let mut p = engine();
        p.cool_down();
        p.auto = false;
        p.fail_drum();
        (p.rocket.press, p.rocket.fuel, p.rocket.drive) = (PRESS, [40.0; 3], 40.0);
        p.rocket.drums[0] = HALF;
        assert!(p.balance_of() < -0.5 * BETA_SUM, "{}", p.balance_of() / BETA_SUM);
    }
    #[test]
    fn koniec_wodoru() {
        let mut p = engine();
        p.run(3000.0);
        let r = &p.rocket;
        assert!(matches!(p.scram, Some((Trip::Empty, _))) && r.tank > 0.4 * p.spare() && r.peak < 1100.0 && r.cracks == 0.0, "{}", info(&p));
        // Wzor Ciolkowskiego.
        let v = 875.0 * G0 * (38.0f64 / (18.0 + r.tank / 1000.0)).ln();
        assert!(near(r.gained, v, 0.03), "{v} {}", info(&p));
        // Bez automatu nikt nie zostawi zapasu.
        let mut p = engine();
        p.run(60.0);
        (p.auto, p.guard) = (false, false);
        p.run(4000.0);
        assert!(p.rocket.tank == 0.0 && p.rocket.slag > 0.3 && p.neutrons < 0.01, "{}", info(&p));
    }
    #[test]
    fn staje_turbopompa() {
        let mut p = engine();
        p.run(600.0);
        p.fail_pump();
        p.run(10.0);
        assert!(matches!(p.scram, Some((Trip::Flow | Trip::Heat, _))), "{}", info(&p));
        p.run(1200.0);
        assert!(p.rocket.slag == 0.0 && p.rocket.peak < 1100.0 && p.rocket.cracks < 0.2, "{}", info(&p));
        // Bez zabezpieczen moc spada za wolno i rdzen sie topi.
        let mut p = engine();
        p.run(60.0);
        (p.auto, p.guard) = (false, false);
        p.fail_pump();
        p.run(60.0);
        assert!(p.rocket.slag > 0.05, "{}", info(&p));
    }
    #[test]
    fn beben_przeciek_i_zawor() {
        let mut p = engine();
        p.run(60.0);
        p.fail_drum();
        p.run(300.0);
        assert!(p.scram.is_none() && p.rocket.tilt() > 0.01 && p.rocket.isp < 875.0 && p.rocket.cracks < 0.06, "{}", info(&p));
        let top = p.rocket.peak;
        p.trip(Trip::Manual);
        // Reakcja gasnie, wiec paliwo przy zacietym bebnie nie moze sie jeszcze rozgrzac.
        for _ in 0..60 { p.run(1.0); assert!(p.rocket.peak < top + 5.0 && p.rocket.slag == 0.0, "{}", info(&p)) }
        assert!(p.neutrons < 0.02 && p.rho < -0.02, "{}", info(&p));
        let mut p = engine();
        p.run(60.0);
        let was = p.rocket.tank;
        p.fail_pipe();
        p.run(100.0);
        assert!(near(was - p.rocket.tank, 1150.0, 0.03) && near(p.rocket.spilled, 300.0, 0.02), "{}", info(&p));
        // Zawor zaciety po dlugim locie: samo cieplo powylaczeniowe topi rdzen.
        let mut p = engine();
        p.run(1800.0);
        p.fail_valve();
        p.run(3600.0);
        assert!(p.scram.is_some() && p.rocket.slag > 0.0 && p.neutrons < 1.0e-3, "{}", info(&p));
    }
    #[test]
    fn za_szybki_rozruch_kruszy_paliwo() {
        let mut p = start(true);
        p.run(150.0);
        assert!(p.rocket.cracks > 0.03 && p.events.iter().any(|e| e.1.starts_with("Paliwo pęka")), "{}", info(&p));
        assert!(p.neutrons < 2.0, "{}", info(&p));
    }
    /// Pompa wlaczona, zanim rury ostygna, zasysa pare i nic nie tloczy.
    #[test]
    fn pompa_nie_tloczy_pary() {
        let mut p = engine();
        p.cool_down();
        p.open_tank(true);
        p.spin_up(true);
        p.run(3.0);
        assert!(p.rocket.pump < 0.2 && p.events.iter().any(|e| e.1.starts_with("Turbopompa zasysa")), "{}", info(&p));
    }
    /// Bebny obrocone naraz: moc rosnie bez czekania na opoznione neutrony i rozrywa silnik, i pracujacy, i zimny.
    #[test]
    fn bebny_naraz_rozrywaja_silnik() {
        let mut tops = [0.0; 2];
        for (n, auto) in [(0, true), (0, false), (1, true)] {
            let mut p = engine();
            if n == 0 { p.run(60.0) } else { p.cool_down() }
            (p.auto, p.guard) = (auto, auto);
            let at = p.time;
            p.fail_drums();
            p.run(0.3);
            tops[n] = p.peak;
            assert!(p.shattered && p.rocket.burst.is_some_and(|b| b - at < 0.2) && p.scram.is_some() == auto, "{}", info(&p));
            // Przyciski awarii juz nic nie zmieniaja, a reakcja gasnie na zawsze.
            (p.fail_drums(), p.fail_drum(), p.fail_pump(), p.fail_pipe(), p.fail_valve(), p.spin_up(true));
            p.open_tank(true);
            let was = p.rocket.tank;
            p.run(60.0);
            let r = &p.rocket;
            assert!(!r.wild && !r.shut && r.jam.is_none() && r.flow == 0.0 && r.thrust == 0.0 && r.pump == 0.0 && was - r.tank > 300.0, "{}", info(&p));
            assert!(p.power() < 1.0 && p.rho < -30.0 * BETA_SUM && !p.reset(), "{}", info(&p));
            // Zamkniety zawor zatrzymuje wodor, a resztka paliwa stygnie.
            p.open_tank(false);
            p.run(2.0);
            let was = p.rocket.tank;
            p.run(600.0);
            assert!(p.rocket.tank == was && p.rocket.peak < 800.0, "{}", info(&p));
            assert_eq!(p.events.iter().filter(|e| e.1.starts_with("Rdzeń paruje")).count(), 1);
        }
        // Zimne paliwo ma dalej do topnienia, wiec zbiera wiecej energii.
        assert!(tops[0] > 50.0 * POWER && tops[1] > 5.0 * tops[0], "{tops:?}");
    }
    /// Wybuch bierze sie z kinetyki: ten sam obrot, ale powolny, tylko topi paliwo, a z zepsutego rdzenia nic juz nie bedzie.
    #[test]
    fn wolny_obrot_nie_rozrywa() {
        let mut p = engine();
        p.run(60.0);
        (p.auto, p.guard) = (false, false);
        p.rocket.want = HALF;
        p.run(60.0);
        assert!(p.rocket.angle() > 179.0 && p.rocket.slag > 0.0 && !p.shattered, "{}", info(&p));
        let mut p = engine();
        p.run(1800.0);
        p.fail_valve();
        p.run(600.0);
        p.fail_drums();
        p.run(5.0);
        assert!(p.rocket.wild && !p.shattered && p.neutrons < 1.0e-3, "{}", info(&p));
        // Naprawione napedy znow obracaja bebny borem do rdzenia.
        p.fail_drums();
        p.run(5.0);
        assert!(p.rocket.angle() < 1.0, "{}", info(&p));
    }
    /// Wylaczony silnik tez wybucha, chocby jeszcze nie ostygl.
    #[test]
    fn bebny_naraz_po_wylaczeniu() {
        for wait in [2.0, 20.0, 200.0, 2000.0] {
            let mut p = engine();
            p.run(300.0);
            p.trip(Trip::Manual);
            p.run(wait);
            p.fail_drums();
            p.run(1.0);
            assert!(p.shattered, "{wait} s: {}", info(&p));
        }
    }
    /// Dwa razy krotszy krok daje ten sam wybuch, a zapis w polowie skoku mocy niczego nie gubi.
    #[test]
    fn wybuch_nie_zalezy_od_kroku() {
        let mut a = engine();
        a.run(60.0);
        a.fail_drums();
        let mut b = a.clone();
        while b.rocket.torn < 1.0 { b.fly_on(DT / 400.0) }
        a.run(0.02);
        let mut a: Plant = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
        a.run(0.1);
        assert!(near(a.peak, b.peak, 0.03) && (a.rocket.burst.unwrap() - b.time).abs() < 1.0e-3, "{} {}", info(&a), info(&b));
        let mut c: Plant = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
        (a.run(30.0), c.run(30.0));
        assert!(a.rocket.peak == c.rocket.peak && a.rocket.tank == c.rocket.tank, "{} {}", info(&a), info(&c));
    }
}
