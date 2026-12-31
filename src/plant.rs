//! Model elektrowni na wzorach: bilanse masy i ciepla zamiast czasteczek.
//! Jednostki: MW, kg/s, bar, stopnie C, kJ/kg, sekundy.
//!
//! Dane BWR z podrecznika IAEA TCS-23 (2. wyd.), s. 20-27 i 62, 88-90.

#[path = "fuel.rs"]
mod fuel;
pub use fuel::{Feed, MARGIN};
#[path = "backup.rs"]
mod backup;
#[path = "shelter.rs"]
mod shelter;
#[path = "quench.rs"]
pub mod quench;
#[path = "pebble.rs"]
mod pebble;
#[path = "heavy.rs"]
mod heavy;
#[path = "rocket.rs"]
pub mod rocket;
#[path = "bench.rs"]
pub mod bench;
#[path = "regen.rs"]
mod regen;
#[path = "dryer.rs"]
mod dryer;
#[path = "wet.rs"]
mod wet;
#[path = "island.rs"]
mod island;
pub use island::{Wires, APART, RUSH, STREETS};
use island::GROSS;
pub use regen::Regen;
pub use wet::{Ruin, Wet};
use regen::WIDE;
pub use pebble::{Bed, Gas, HOTTEST, LIMIT as TRISO};
pub use rocket::{Engine, Rocket, ROCKET};
pub use shelter::{Extra, Kit, Shelter, WASH};
pub use quench::Quench;
pub use backup::{bulk, Backup, Line, Source, Unit, HOT, HOURS, STOCK};

use crate::clad::Clad;
use crate::auto::{defaults, wants, watch, Act, Rule, Sensor};
use crate::lattice::{bank, mean, most, Grid, Lattice};
use crate::steam::{at_p, at_t, expand, solve, Sat, State};

fn yes() -> bool {
    true
}
/// Temperatura wody o danej entalpii.
fn t_of(h: f64) -> f64 {
    let (mut lo, mut hi) = (7.0, 370.0);
    for _ in 0..30 {
        let m = 0.5 * (lo + hi);
        if at_t(m).hf > h { hi = m } else { lo = m }
    }
    lo
}

const CP: f64 = 4.18;
const DT: f64 = 0.01;
const G: f64 = 9.81;

/// Wszystko, co wynika z projektu. Pola licza sie z rysunku albo pochodza z gotowca.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Spec {
    #[serde(with = "crate::store::word")]
    pub name: crate::store::Word,
    /// Moc znamionowa [MW].
    pub rated: f64,
    // zbiornik: objetosc, przekroj, objetosc kanalow na pecherze, rdzen od dna, normalny poziom
    pub volume: f64,
    pub area: f64,
    pub riser: f64,
    pub core: [f64; 2],
    pub level: f64,
    /// Otwarty basen: zawsze cisnienie atmosferyczne.
    pub open: bool,
    /// Cisnienie pracy i cisnienie rozerwania zbiornika [bar].
    pub pressure: f64,
    pub burst: f64,
    // rdzen
    pub core_flow: f64,
    /// Jaka czesc przeplywu zostaje bez pomp (obieg naturalny).
    pub natural: f64,
    pub void0: f64,
    pub fuel_ua: f64,
    /// Pojemnosc cieplna paliwa [MJ/K] i temperatura topnienia.
    pub fuel_c: f64,
    pub melt: f64,
    pub zirc: f64,
    // reaktywnosc
    pub worth: f64,
    pub rods: f64,
    pub doppler: f64,
    pub void_coef: f64,
    pub water_coef: f64,
    /// Droga neutronu do kwadratu przez szerokosc i wysokosc rdzenia do kwadratu: im mniej, tym luzniej zwiazane sa jego czesci.
    pub spread: [f64; 2],
    /// Kolumny i pietra siatki rdzenia.
    pub grid: [usize; 2],
    /// Prety w dwoch grupach (sterujace i awaryjne) oraz czy wchodza od dolu.
    pub banks: bool,
    pub below: bool,
    /// Grafitowe koncowki pretow: tyle reaktywnosci dostaje miejsce, z ktorego grafit wypchnie wode.
    pub tips: f64,
    /// Ile traci rdzen bez wody (moderator): RBMK ma grafit, wiec nic.
    pub dry_loss: f64,
    pub life: f64,
    /// Czas SCRAM [s].
    pub scram: f64,
    // maszyny
    pub turbine: bool,
    pub steam: f64,
    /// Woda chlodzaca [kg/s]; w basenie idzie przez wymiennik wprost do niego.
    pub coolant: f64,
    pub film: f64,
    pub basin: f64,
    // pokrywa: masa [t], pole [m2], ile barow trzymaja sruby
    pub lid: Option<Lid>,
    /// Szczelna obudowa wokol reaktora.
    pub contained: bool,
    /// Wolna przestrzen w obudowie na megawat mocy wzgledem gotowca: im mniej, tym szybciej rosnie cisnienie.
    pub house: f64,
    /// Woda na dnie obudowy [kg]. PWR ma podloge sucha, a tyle samo ciepla przyjmuja w nim beton i stal (`dry`).
    pub sump: f64,
    /// Najwyzsza dozwolona moc wzgledna przed SCRAM.
    pub flux_trip: f64,
    /// Ksenon: ile reaktywnosci zabiera przy pelnej mocy i jak szybko wypalaja go wtedy neutrony [1/s].
    pub xenon: [f64; 2],
    /// Obieg pierwotny PWR. Wtedy `volume`, `area`, `level` i `pressure` opisuja wytwornice pary.
    pub primary: Option<Circuit>,
    /// Paliwo wzorcowe i wybrane wzbogacenie [%].
    pub feed: Feed,
    pub enrich: f64,
    /// Zamiast rdzenia stoi zrodlo ciepla z samouczka: gracz nastawia jego temperature albo moc.
    pub magic: bool,
    /// Skraplacz chlodzi woda z morza: zawsze tak samo zimna.
    pub sea: bool,
    /// Okret: glowna turbina kreci sruba przez przekladnie, a mala robi prad.
    pub ship: bool,
    /// Kule grafitowe i hel zamiast wody. `primary` opisuje wtedy obieg helu.
    pub gas: Option<Gas>,
    pub clad: Clad,
    /// Ciezka woda: moderator stoi w osobnym zbiorniku, a nie plynie z chlodziwem.
    pub heavy: bool,
    /// Ile moderatora przypada na megawat wzgledem gotowca: mniejszy zbiornik szybciej sie zagotuje.
    pub pond: f64,
    /// Ile razy na krok liczy sie ksztalt strumienia. W szerokim rdzeniu jeden raz nie nadaza za para i moc sama sie kolysze.
    pub sweeps: usize,
    /// Jaka czesc ciepla ponad temperature powietrza zabiera wodzie chlodnia.
    pub draft: f64,
    /// Ile wody tlocza razem wszystkie pompy chlodzace wzgledem tego, czego potrzebuje rdzen. Z zapasowa pompa wiecej niz 1.
    pub swift: f64,
    /// Silnik jadrowy statku: wodor zamiast wody, a zamiast pradu ciag.
    pub engine: Option<Engine>,
    /// Podgrzewacz wody z rysunku wzgledem takiego, jakiego potrzebuje rdzen. Zero: grzeja tylko te wbudowane w turbine.
    #[serde(default)]
    pub heater: f64,
    /// Za turbina stoi osuszacz i turbina niskoprezna.
    #[serde(default)]
    pub split: bool,
}

/// Chlodnia gotowego projektu przy jego pompie.
pub const DRAFT: f64 = 0.636;
/// Moc cieplna wieksza niz w kazdym prawdziwym reaktorze [MW]; RBMK-1500 mial 4800. Wieksze tez dzialaja, model sprawdzony do ok. 13 000.
pub const LARGEST: f64 = 5000.0;

/// Jak rdzen ma sie do reszty elektrowni; w gotowcu wszystko do siebie pasuje.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fit {
    /// Turbina, skraplacz, pompa chlodzaca i chlodnia wzgledem rdzenia, tak jak w `Check::room`.
    pub room: [f64; 4],
    /// Jaka czesc potrzebnej wody tlocza pompy obiegowe, zasilajace i chlodzace.
    pub recirc: f64,
    pub feed: f64,
    pub cooling: f64,
    /// Czy dziala obejscie turbiny.
    pub bypass: bool,
}
impl Fit {
    pub const EVEN: Self = Self { room: [1.0; 4], recirc: 1.0, feed: 1.0, cooling: 1.0, bypass: true };
    /// Turbina i chlodzenie takie jak w gotowcu.
    fn even(&self) -> bool {
        self.room.iter().chain([&self.cooling]).all(|v| (v - 1.0).abs() < 1.0e-6)
    }
}

/// Stan, w ktorym rdzen na pelnej mocy oddaje tyle ciepla, ile robi.
#[derive(Clone, Copy, Debug)]
pub struct Balance {
    /// Para i woda zasilajaca, jako czesc przepustowosci turbiny.
    pub flow: f64,
    pub feed_temp: f64,
    /// Podgrzewacz z rysunku.
    pub regen: Option<Regen>,
    /// Cisnienie pary na turbine. Brak: pary jest wiecej, niz ma dokad pojsc.
    pub p: Option<f64>,
    /// Czy pompa zasilajaca nadazy dolewac.
    pub fed: bool,
    /// Skraplacz: cisnienie [bar], temperatura wody w rurkach i w basenie chlodni. Brak: zniknie proznia i automat odetnie turbine.
    pub cold: Option<[f64; 3]>,
    /// Temperatura wody w obiegu pierwotnym. Brak: zanim wytwornica odbierze cale cieplo, woda zawrze. Hel liczy `Plant::lasting`.
    pub water: Option<f64>,
    /// Prad [MW], gdy wszystko sie juz nagrzeje.
    pub mw: f64,
}

/// Obieg pierwotny: woda, ktora chlodzi rdzen i nie wrze.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Circuit {
    pub pressure: f64,
    /// Objetosc petli z reaktorem i stabilizatora [m3].
    pub volume: f64,
    pub cushion: f64,
    /// Wymiana ciepla w wytwornicy [MW/K].
    pub ua: f64,
    /// Zawor na stabilizatorze otwiera sie i zamyka przy tych cisnieniach; pole [m2].
    pub opens: f64,
    pub shuts: f64,
    pub hole: f64,
    /// SCRAM od wysokiego i niskiego cisnienia, wtrysk od niskiego.
    pub high: f64,
    pub low: f64,
    pub inject: f64,
    /// Przy tylu m3 wody odslania sie czubek rdzenia, a przy tylu caly rdzen.
    pub bare: [f64; 2],
    /// Bor w wodzie przy pelnej mocy i ustalonym ksenonie [ppm]. Zero: reaktor bez boru, moca rzadza same prety.
    pub boron: f64,
    /// Wielkosc obiegu wzgledem duzego PWR: tyle razy mniejsze sa dziury, zawory i obudowa.
    pub scale: f64,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Lid {
    pub mass: f64,
    pub area: f64,
    pub bolts: f64,
    /// Przestrzen pod pokrywa [m3].
    pub space: f64,
}

/// O ile barow podnosi cisnienie kilogram pary w obudowie gotowego PWR: sto ton, czyli polowa wody z obiegu, daje 2,7 bar.
const FOG: f64 = 2.7e-5;
pub const BWR: Spec = Spec {
    name: "BWR",
    rated: 3926.0,
    volume: 700.0,
    area: 36.0,
    riser: 90.0,
    core: [4.8, 8.5],
    level: 13.5,
    open: false,
    pressure: 70.7,
    burst: 180.0,
    core_flow: 14502.0,
    natural: 0.28,
    void0: 0.42,
    fuel_ua: 8.7,
    fuel_c: 46.0,
    melt: 2800.0,
    zirc: 80_000.0,
    worth: 0.15,
    rods: 0.25,
    doppler: 2.2e-5,
    void_coef: -0.10,
    water_coef: -5.0e-5,
    spread: [4.0e-04, 7.0e-04],
    grid: [12, 16],
    banks: true,
    below: true,
    tips: 0.0,
    dry_loss: 0.2,
    life: 5.0e-5,
    scram: 3.0,
    turbine: true,
    steam: 2122.0,
    coolant: 34680.0,
    film: 207.4,
    basin: 1.2e7,
    lid: None,
    contained: true,
    house: 1.0,
    sump: 5.0e6,
    flux_trip: 1.13,
    xenon: [0.025, 7.0e-5],
    primary: None,
    feed: Feed { normal: 4.2, tons: 150.0, span: 45.0, wear: 0.00013, hold: 0.0008, most: 0.01 },
    enrich: 4.2,
    magic: false,
    sea: false,
    ship: false,
    gas: None,
    clad: Clad::Zircon,
    heavy: false,
    pond: 1.0,
    sweeps: 1,
    draft: DRAFT,
    swift: 1.0,
    engine: None,
    heater: 0.0,
    split: false,
};

/// Reaktor basenowy do nauki: 1 MW, rdzen 5 m pod woda, paliwo samo hamuje reakcje (jak TRIGA).
pub const POOL: Spec = Spec {
    name: "Reaktor basenowy",
    rated: 1.0,
    volume: 24.0,
    area: 3.1,
    riser: 0.012,
    core: [0.8, 1.2],
    level: 6.8,
    open: true,
    pressure: 1.013,
    burst: 1.0e9,
    core_flow: 20.0,
    natural: 1.0,
    void0: 0.0,
    fuel_ua: 0.0033,
    fuel_c: 0.080,
    melt: 1150.0,
    zirc: 30.0,
    worth: 0.080,
    rods: 0.36,
    doppler: 1.0e-4,
    void_coef: -0.02,
    water_coef: -3.0e-5,
    spread: [2.0e-02, 2.0e-02],
    grid: [6, 8],
    banks: false,
    below: false,
    tips: 0.0,
    dry_loss: 0.2,
    life: 4.0e-5,
    scram: 1.0,
    turbine: false,
    steam: 0.0,
    coolant: 24.0,
    film: 0.09,
    basin: 4.0e4,
    lid: None,
    contained: false,
    house: 1.0,
    sump: 5.0e6,
    flux_trip: 1.2,
    xenon: [0.010, 2.5e-5],
    primary: None,
    feed: Feed { normal: 20.0, tons: 0.017, span: 150.0, wear: 0.0004, hold: 0.0235, most: 0.02 },
    enrich: 20.0,
    magic: false,
    sea: false,
    ship: false,
    gas: None,
    clad: Clad::Zircon,
    heavy: false,
    pond: 1.0,
    sweeps: 1,
    draft: DRAFT,
    swift: 1.0,
    engine: None,
    heater: 0.0,
    split: false,
};

/// Maly reaktor pod pokrywa, wzorowany na SL-1 (1961): jeden pret o ogromnej wadze,
/// paliwo plytowe bez hamulca Dopplera, zbiornik zamkniety. Szczyt mocy w wypadku: ok. 20 GW.
pub const LIDDED: Spec = Spec {
    name: "Mała elektrownia wojskowa (SL-1)",
    rated: 3.0,
    volume: 8.5,
    area: 1.6,
    riser: 0.12,
    core: [0.9, 1.6],
    level: 2.7,
    open: false,
    pressure: 21.0,
    burst: 400.0,
    core_flow: 90.0,
    natural: 1.0,
    void0: 0.03,
    fuel_ua: 0.06,
    fuel_c: 0.13,
    melt: 660.0,
    zirc: 60.0,
    worth: 0.09,
    rods: 0.40,
    doppler: 1.5e-6,
    void_coef: -0.10,
    water_coef: -1.0e-4,
    spread: [7.0e-03, 7.0e-03],
    grid: [6, 8],
    banks: false,
    below: false,
    tips: 0.0,
    dry_loss: 0.2,
    life: 6.0e-5,
    scram: 2.0,
    turbine: true,
    steam: 1.431,
    // Slaba turbina zostawia w parze wiecej ciepla, wiec skraplacz jest wiekszy, niz wynikaloby z samej mocy.
    coolant: 85.0,
    film: 0.196,
    basin: 3.0e4,
    lid: Some(Lid { mass: 12.0, area: 1.6, bolts: 24.0, space: 4.0 }),
    contained: false,
    house: 1.0,
    sump: 5.0e6,
    flux_trip: 1.2,
    xenon: [0.015, 3.0e-5],
    primary: None,
    feed: Feed { normal: 93.0, tons: 0.015, span: 500.0, wear: 0.0002, hold: 0.023, most: 0.02 },
    enrich: 93.0,
    magic: false,
    sea: false,
    ship: false,
    gas: None,
    clad: Clad::Zircon,
    heavy: false,
    pond: 1.0,
    sweeps: 1,
    draft: DRAFT,
    swift: 1.0,
    engine: None,
    heater: 0.0,
    split: false,
};

/// RBMK-1000: grafit zamiast wody jako moderator, dlatego para dodaje mocy.
/// Pokrywa ("Elena") wazy ok. 2000 t i lezy na rdzeniu wlasnym ciezarem.
pub const RBMK: Spec = Spec {
    name: "RBMK",
    rated: 3200.0,
    volume: 900.0,
    area: 60.0,
    riser: 60.0,
    core: [0.5, 7.5],
    level: 11.0,
    open: false,
    pressure: 68.6,
    burst: 200.0,
    core_flow: 10400.0,
    natural: 0.25,
    void0: 0.45,
    fuel_ua: 6.2,
    fuel_c: 60.0,
    melt: 2800.0,
    zirc: 120_000.0,
    worth: 0.07,
    rods: 0.45,
    doppler: 1.2e-5,
    void_coef: 0.030,
    water_coef: 0.0,
    spread: [2.9e-04, 8.0e-04],
    grid: [24, 18],
    banks: true,
    below: false,
    tips: 0.030,
    dry_loss: 0.0,
    life: 7.0e-4,
    scram: 18.0,
    turbine: true,
    steam: 1610.0,
    coolant: 28500.0,
    film: 170.0,
    basin: 1.2e7,
    lid: Some(Lid { mass: 2000.0, area: 230.0, bolts: 0.0, space: 900.0 }),
    contained: false,
    house: 1.0,
    sump: 5.0e6,
    flux_trip: 1.1,
    xenon: [0.030, 9.0e-5],
    primary: None,
    feed: Feed { normal: 2.0, tons: 190.0, span: 20.0, wear: 0.01, hold: 0.0105, most: 0.05 },
    enrich: 2.0,
    magic: false,
    sea: false,
    ship: false,
    gas: None,
    clad: Clad::Zircon,
    heavy: false,
    pond: 1.0,
    sweeps: 1,
    draft: DRAFT,
    swift: 1.0,
    engine: None,
    heater: 0.0,
    split: false,
};

/// PWR wzorowany na TMI-2: woda pod cisnieniem 150 bar nie wrze, a pare robi wytwornica.
pub const PWR: Spec = Spec {
    name: "PWR",
    rated: 2772.0,
    volume: 200.0,
    area: 5.0,
    riser: 0.0,
    core: [2.0, 5.6],
    level: 9.0,
    open: false,
    pressure: 64.0,
    burst: 220.0,
    core_flow: 17400.0,
    natural: 0.12,
    void0: 0.0,
    fuel_ua: 4.66,
    fuel_c: 30.0,
    melt: 2800.0,
    zirc: 23_000.0,
    worth: 0.10,
    rods: 0.15,
    doppler: 2.5e-5,
    // Bez boru; razem z nim (800 ppm) wychodzi -0.15 i -1.2e-4.
    void_coef: -0.23,
    water_coef: -3.2e-4,
    spread: [5.5e-04, 4.5e-04],
    grid: [9, 16],
    banks: true,
    below: false,
    tips: 0.0,
    dry_loss: 0.2,
    life: 2.0e-5,
    scram: 2.5,
    turbine: true,
    steam: 1510.0,
    coolant: 25000.0,
    film: 149.0,
    basin: 8.6e6,
    lid: None,
    contained: true,
    house: 1.0,
    sump: 5.0e6,
    flux_trip: 1.1,
    xenon: [0.027, 8.0e-5],
    primary: Some(Circuit { pressure: 150.0, volume: 290.0, cushion: 42.0, ua: 109.0, opens: 155.5, shuts: 152.0, hole: 6.5e-4, high: 162.4, low: 131.0, inject: 110.0, bare: [145.0, 80.0], boron: 800.0, scale: 1.0 }),
    feed: Feed { normal: 3.0, tons: 82.0, span: 35.0, wear: 0.008, hold: 0.083, most: 0.05 },
    enrich: 3.0,
    magic: false,
    sea: false,
    ship: false,
    gas: None,
    clad: Clad::Zircon,
    heavy: false,
    pond: 1.0,
    sweeps: 1,
    draft: DRAFT,
    swift: 1.0,
    engine: None,
    heater: 0.0,
    split: false,
};

/// Ile razy reaktor okretowy jest mniejszy od wielkiego PWR.
const S: f64 = 220.0 / 2772.0;
/// Reaktor okretu podwodnego: maly PWR na silnie wzbogacone paliwo, bez boru.
/// Prawdziwe dane sa tajne, wiec to PWR w pomniejszeniu, z krotszym rdzeniem i mocniejszymi pretami.
pub const SUB: Spec = Spec {
    name: "SUB",
    rated: 220.0,
    volume: 200.0 * S,
    area: 15.0 * S,
    core: [0.7, 1.9],
    level: 3.0,
    core_flow: 17400.0 * S,
    natural: 0.25,
    fuel_ua: 9.0 * S,
    fuel_c: 20.0 * S,
    zirc: 23_000.0 * S,
    worth: 0.30,
    rods: 0.5,
    // Prawie nie ma uranu-238, ktory po rozgrzaniu lapalby neutrony.
    doppler: 2.0e-6,
    // Maly rdzen: wszystkie jego czesci czuja sie nawzajem.
    spread: [4.4e-3, 4.4e-3],
    steam: 1510.0 * S,
    coolant: 25000.0 * S,
    film: 149.0 * S,
    basin: 8.6e6 * S,
    sump: 5.0e6 * S,
    primary: Some(Circuit { pressure: 150.0, volume: 290.0 * S, cushion: 80.0 * S, ua: 109.0 * S, opens: 155.5, shuts: 152.0, hole: 6.5e-4 * S, high: 162.4, low: 118.0, inject: 110.0, bare: [145.0 * S, 80.0 * S], boron: 0.0, scale: S }),
    feed: Feed { normal: 93.0, tons: 1.3, span: 900.0, wear: 1.6e-4, hold: 0.08, most: 0.0 },
    enrich: 93.0,
    sea: true,
    ship: true,
    ..PWR
};

/// Ile razy HTR-PM jest mniejszy od wielkiego PWR.
const H: f64 = 250.0 / 2772.0;
/// Reaktor z kulami, wzorowany na HTR-PM (Shidao Bay): 250 MW ciepla, hel 70 bar, 250 i 750 C, para 132,5 bar.
pub const PEBBLE: Spec = Spec {
    name: "HTR",
    rated: 250.0,
    volume: 200.0 * H,
    area: 15.0 * H,
    core: [4.0, 15.0],
    level: 3.0,
    pressure: 132.5,
    burst: 260.0,
    core_flow: 96.0,
    natural: 0.0,
    fuel_ua: 4.0,
    // Ok. 90 t grafitu w kulach.
    fuel_c: 155.0,
    // Grafit sie nie topi, tylko powyzej 3600 C paruje.
    melt: 3600.0,
    zirc: 0.0,
    worth: 0.20,
    rods: 0.25,
    // Paliwo i grafit w kuli grzeja sie razem, wiec to hamulec obu naraz.
    doppler: 4.5e-5,
    void_coef: 0.0,
    water_coef: 0.0,
    // Wzdluz osi mocniej, niz wynika z samej drogi neutronow, zeby moc nie kolysala sie miedzy gora a dolem.
    spread: [6.7e-3, 5.0e-3],
    grid: [12, 16],
    banks: false,
    dry_loss: 0.0,
    life: 1.5e-3,
    scram: 20.0,
    steam: 97.5,
    coolant: 25000.0 * H,
    film: 149.0 * H,
    basin: 8.6e6 * H,
    sump: 2.0e7,
    contained: false,
    flux_trip: 1.15,
    xenon: [0.030, 6.0e-5],
    primary: Some(Circuit { pressure: 70.0, volume: 0.0, cushion: 0.0, ua: 1.36, opens: 84.0, shuts: 80.0, hole: 5.0e-4, high: 79.0, low: 55.0, inject: 1.0, bare: [1.0, 0.0], boron: 0.0, scale: 4.0 }),
    feed: Feed { normal: 8.5, tons: 2.94, span: 90.0, wear: 0.002, hold: 0.015, most: 0.02 },
    enrich: 8.5,
    gas: Some(Gas { wide: 1.0, tall: 1.0 }),
    ..PWR
};

/// Ile razy CANDU 6 jest mniejszy od wielkiego PWR.
const D: f64 = 2064.0 / 2772.0;
/// Reaktor na ciezka wode i naturalny uran, wzorowany na CANDU 6: 380 rur cisnieniowych, 100 bar, 310 C, para 47 bar.
pub const HEAVY: Spec = Spec {
    name: "CANDU",
    rated: 2064.0,
    volume: 200.0 * D,
    area: 5.0 * D,
    pressure: 47.0,
    burst: 180.0,
    core_flow: 8600.0,
    fuel_ua: 4.0,
    fuel_c: 28.0,
    zirc: 40_000.0,
    worth: 0.09,
    rods: 0.25,
    // Uran-238 hamuje reakcje tak samo, ale pluton w zuzytym paliwie prawie to znosi.
    doppler: 5.0e-6,
    // Chlodziwo prawie nie spowalnia neutronow, bo robi to moderator. Pusty rdzen zyskuje ok. 0,012.
    void_coef: 0.012,
    water_coef: 0.0,
    grid: [12, 12],
    dry_loss: 0.0,
    life: 9.0e-4,
    scram: 1.5,
    steam: 1085.0,
    coolant: 25000.0 * D,
    film: 149.0 * D,
    basin: 8.6e6 * D,
    sump: 5.0e6 * D,
    flux_trip: 1.12,
    xenon: [0.028, 8.0e-5],
    primary: Some(Circuit { pressure: 100.0, volume: 290.0 * D, cushion: 42.0 * D, ua: 74.0, opens: 104.0, shuts: 101.5, hole: 6.5e-4 * D, high: 109.0, low: 86.0, inject: 75.0, bare: [145.0 * D, 80.0 * D], boron: 0.0, scale: D }),
    feed: Feed { normal: 0.7, tons: 85.0, span: 7.0, wear: 0.016, hold: 0.015, most: 0.03 },
    enrich: 0.7,
    heavy: true,
    ..PWR
};

/// Predkosc pod woda przy pelnej mocy [wezly], jaka czesc ciepla reaktora staje sie moca na wale sruby
/// i ile pradu bierze sam okret. Jak na okretach typu Ohio: 220 MW ciepla, 60 000 KM (45 MW) na wale. Prad jest przyjety.
pub const KNOTS: f64 = 25.0;
pub const DRIVE: f64 = 45.0 / 220.0;
pub const HOUSE: f64 = 4.0 / 220.0;
/// Woda morska na glebokosci [C].
pub const SEA: f64 = 10.0;
/// Do tylu pelnego przeplywu automat BWR zwalnia pompy obiegowe. Nizej moc prowadza juz prety.
pub const SLOWEST: f64 = 0.45;
/// Tyle mocy reaktora biora pompy obiegowe BWR przy pelnym przeplywie; przy mniejszym z szescianem obrotow.
const SPIN: f64 = 0.0025;
fn full() -> f64 {
    1.0
}
/// Zwykla pogoda [°C]: przy niej liczy sie projekt, a zmienia ja tylko upal na dyzurze.
pub const MILD: f64 = 18.0;
fn mild() -> f64 {
    MILD
}
/// Jak gleboko plynie okret i gdzie jest dno, na ktore opada z peknietym kadlubem [m].
pub const DEPTH: [f64; 2] = [100.0, 300.0];
/// Tak gleboko jest stepka, gdy maszt wystaje nad wode i diesel ma czym oddychac [m].
pub const SNORKEL: f64 = 20.0;
/// Grubosc kadluba okretu [m], przez ktora musi sie przetopic stop. Przyjeta: prawdziwa jest tajna.
pub const SHELL: f64 = 0.05;
/// Po ilu sekundach pozar paliwa w wyrzutni przechodzi w wybuch.
pub const FUSE: f64 = 6.0;

/// Czajnik z samouczka: poltora litra wody i zrodlo 2 kW.
pub const KETTLE: Spec = Spec {
    name: "Czajnik",
    rated: 0.002,
    volume: 0.0025,
    area: 0.0177,
    riser: 0.0,
    core: [0.010, 0.025],
    level: 0.085,
    core_flow: 0.05,
    fuel_ua: 1.33e-4,
    fuel_c: 4.0e-4,
    melt: 1.0e9,
    zirc: 0.0,
    coolant: 1.0e-3,
    film: 0.0,
    basin: 1.0,
    magic: true,
    ..POOL
};

/// To samo zrodlo w szczelnym zbiorniku z turbina: BWR bez uranu.
pub const MAGIC: Spec = Spec {
    name: "Magiczne źródło",
    natural: 1.0,
    fuel_ua: 78.0,
    melt: 1.0e9,
    zirc: 0.0,
    contained: false,
    magic: true,
    ..BWR
};

/// Tyle reaktywnosci zabiera 1 ppm boru w wodzie o gestosci z pelnej mocy.
const BORON: f64 = 1.0e-4;
/// Bor w wodzie z wtrysku awaryjnego i w dolewanym stezonym roztworze [ppm].
const INJECTED: f64 = 2500.0;
const ACID: f64 = 7000.0;
/// Pod wyciagnietym pretem RBMK stoi 1,25 m wody: taka czesc rdzenia.
const GAP: f64 = 0.18;
/// Szesc grup neutronow opoznionych (U-235).
const BETA: [f64; 6] = [0.000215, 0.001424, 0.001274, 0.002568, 0.000748, 0.000273];
const LAMBDA: [f64; 6] = [0.0124, 0.0305, 0.111, 0.301, 1.14, 3.01];
const B: f64 = 0.006502;
/// Rozpad jodu-135 i ksenonu-135 [1/s] oraz jaka czesc ksenonu bierze sie z jodu.
const IODINE: f64 = 2.93e-5;
const XENON: f64 = 2.11e-5;
const FROM_IODINE: f64 = 0.964;
/// Najszybsze grzanie zbiornika przy rozruchu [C/h].
pub const WARMING: f64 = 55.0;
/// Cieplo powylaczeniowe: udzial i stala zaniku. Ostatni skladnik to dlugi ogon: po dobie reaktor oddaje jeszcze 0,46% mocy, po trzech dobach 0,26%.
const DECAY: [[f64; 2]; 5] = [[0.020, 0.08], [0.015, 0.0085], [0.013, 6.0e-4], [0.007, 3.0e-5], [0.005, 2.5e-6]];

/// Zbiornik reaktora i skraplacz: masa [kg], energia [kJ], objetosc [m3].
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Node {
    pub m: f64,
    pub u: f64,
    pub v: f64,
    pub s: State,
}

impl Node {
    fn wet(p: f64, water: f64, v: f64) -> Self {
        let s = at_p(p);
        let (a, b) = (water / s.vf, (v - water) / s.vg);
        let mut n = Node { m: a + b, u: a * s.uf() + b * s.ug(), v, s: State::default() };
        n.settle();
        n
    }
    fn settle(&mut self) {
        self.s = solve(self.m, self.u, self.v);
    }
    fn add(&mut self, w: f64, h: f64, dt: f64) {
        self.m += w * dt;
        self.u += w * h * dt;
    }
    /// Otwarty basen: cisnienie atmosferyczne, nadmiar ciepla odparowuje.
    fn pool(t: f64, water: f64) -> Self {
        let s = at_t(t);
        let m = water / s.vf;
        let mut n = Node { m, u: m * s.hf, v: 0.0, s: State::default() };
        n.settle_open();
        n
    }
    fn settle_open(&mut self) -> f64 {
        let b = at_p(1.013);
        self.m = self.m.max(0.0);
        let h = if self.m > 1.0e-6 { self.u / self.m } else { b.hf };
        let steam = (self.m * (h - b.hf) / (b.hg - b.hf)).clamp(0.0, self.m);
        self.m -= steam;
        // Gdy woda znika, nadmiar ciepla ucieka razem z para.
        self.u = (self.u - steam * b.hg).min(self.m * b.hf);
        let t = if steam > 0.0 { b.t } else { t_of(h) };
        self.s = State { p: 1.013, t, x: 0.0, sat: Sat { vf: at_t(t).vf, ..b } };
        steam
    }
    /// Objetosc samej wody [m3].
    pub fn water(&self) -> f64 {
        self.m * (1.0 - self.s.x) * self.s.sat.vf
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Trip {
    Pressure,
    PressureLow,
    LevelLow,
    LevelHigh,
    Flux,
    Containment,
    Isolation,
    Quake,
    /// Moc rosnie za szybko.
    Period,
    /// Zniknela siec.
    Grid,
    /// Regula dopisana przez gracza.
    Rule,
    /// Silnik statku: za malo plynacego wodoru, przegrzane paliwo, wodor tylko na dochlodzenie.
    Flow,
    Heat,
    Empty,
    Manual,
}

/// Gdzie jest dziura.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Break {
    /// Rura parowa albo zasilajaca; pole w m2.
    Steam(f64),
    Water(f64),
    /// Dziura w basenie: pole i wysokosc nad dnem [m]. Nizej woda nie zejdzie.
    Drain(f64, f64),
    /// Rura obiegu pierwotnego PWR.
    Loop(f64),
}

/// Stan obiegu pierwotnego PWR.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Primary {
    /// Woda w petli: masa i energia. Gdy w petli jest para, `all` obejmuje caly obieg.
    loop_: Node,
    /// Stabilizator: woda i poduszka pary.
    cushion: Node,
    all: Node,
    pub boiling: bool,
    pub p: f64,
    pub t: f64,
    /// Udzial pary w petli i wskazanie poziomu w stabilizatorze (0..1).
    pub void: f64,
    pub level: f64,
    /// Woda w calym obiegu [m3].
    pub water: f64,
    /// Ogrzewanie wody w wytwornicy [MW].
    pub given: f64,
    /// Woda i para uciekajace zaworem stabilizatora i pekniecia [kg/s], razem uciekla [kg].
    pub lost: f64,
    /// Czy wrzenie jest juz na osi czasu i od ilu sekund w petli nie ma pary.
    told: bool,
    calm: f64,
}

/// Ukryte usterki PWR i jego krewnych, 0..1. Panel o nich nie mowi.
#[derive(Clone, Copy, Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Flaw {
    /// Rurka wytwornicy: jaka czesc przecieku przy calkiem peknietej.
    pub tube: f64,
    /// Prysznic stabilizatora: na ile sie nie domyka.
    pub spray: f64,
    /// Zawor, ktorym wplywa stezony roztwor boru.
    pub acid: f64,
    /// Jaka czesc przeplywu stracila pompa obiegowa albo dmuchawa.
    pub blower: f64,
}

/// Stabilizator: automat sam trzyma cisnienie i poziom, a bez niego robi to operator czterema przyciskami.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Keeper {
    pub auto: bool,
    pub heat: bool,
    pub spray: bool,
    /// Zawor dopuszcza do obiegu zimna wode, a drugi ja upuszcza.
    pub fill: bool,
    pub drain: bool,
    /// Co naprawde pracuje, 0..1; do rysunku. `flow` to doplyw albo upust.
    pub heating: f64,
    pub spraying: f64,
    pub flow: f64,
}
impl Keeper {
    pub const AUTO: Self = Self { auto: true, heat: false, spray: false, fill: false, drain: false, heating: 0.0, spraying: 0.0, flow: 0.0 };
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Plant {
    pub spec: Spec,
    pub time: f64,
    pub vessel: Node,
    pub condenser: Node,
    // rdzen
    pub neutrons: f64,
    groups: [f64; 6],
    decay: [f64; 5],
    /// Srednia temperatura paliwa i sredni udzial pecherzy. Dokladnie: `core`.
    pub fuel: f64,
    pub void: f64,
    pub core: Lattice,
    /// 0 wyciagniete, 1 wsuniete.
    pub rods: f64,
    critical: f64,
    /// Najgoretsze odsloniete miejsce rdzenia i utleniony udzial koszulek.
    pub dry: f64,
    pub oxidized: f64,
    pub hydrogen: f64,
    pub recirc: f64,
    /// Jak szybko rosnie moc: odwrotnosc czasu, w ktorym rosnie e razy [1/s].
    pub racing: f64,
    // nastawy i urzadzenia
    pub auto: bool,
    /// Bez automatu: czy zabezpieczenia dalej same wylaczaja reaktor i blokuja prety.
    pub guard: bool,
    pub target: f64,
    pub recirc_on: bool,
    pub feed_on: bool,
    pub feed: f64,
    pub feed_temp: f64,
    /// Podgrzewacz z rysunku; `bleed`: czy zawor na upuscie jest otwarty.
    #[serde(default)]
    pub regen: Regen,
    #[serde(default = "yes")]
    pub bleed: bool,
    /// Czy na rurze upustu jest zawor, ktorym da sie ja zamknac.
    #[serde(default)]
    pub gate: bool,
    /// Woda w podgrzewaczu, osuszaczu i turbinie.
    #[serde(default)]
    pub wet: Wet,
    /// Rura upustu pekla: pary do podgrzewacza juz nie ma. Czy wyciek da sie zamknac zaworem na niej.
    #[serde(default)]
    pub snapped: Option<bool>,
    /// Pompa chlodzaca: 0..1.
    pub cooling: f64,
    pub cooling_set: f64,
    /// Przeplyw miedzy basenem reaktora a wymiennikiem: 0..1. To osobny obieg z wlasna pompa.
    pub circling: f64,
    pub valve: f64,
    pub bypass: f64,
    pub bypass_stuck: bool,
    /// Czy obejsciem steruje automat, a jezeli nie, to jak ma byc otwarte.
    pub bypass_auto: bool,
    pub bypass_set: f64,
    bypass_seen: f64,
    /// Para, ktora idzie obejsciem [kg/s].
    pub around: f64,
    /// Pompy z rysunku; gdy lista jest pusta, kazdy obieg ma pelna wydajnosc.
    pub pumps: Vec<Pump>,
    pub basin_on: bool,
    /// Ktoras wlaczona pompa nie siega wody.
    /// Reguly automatu i to, jak mocno kazda teraz dziala (0..1).
    pub rules: Vec<Rule>,
    pub acts: Vec<f64>,
    /// Program gracza, pelna moc tej elektrowni [MW] i ile teraz chce miasto; brak: pelnej mocy.
    #[serde(skip)]
    pub pilot: Option<Box<crate::pilot::Pilot>>,
    pub full: f64,
    pub wanted: Option<f64>,
    /// Ekipa, gdy trwa dyzur: laczy program z `Shift`.
    pub crew: Option<crate::pilot::Crew>,
    /// Czy stezeniem boru steruje automat.
    pub boron_auto: bool,
    pub turbine_on: bool,
    pub relief: f64,
    pub relief_ok: bool,
    pub injection_ok: bool,
    pub generator: bool,
    /// Rura chlodzaca cala; powietrze w skraplaczu [bar].
    pub cooling_ok: bool,
    pub air_leak: bool,
    pub air: f64,
    /// Dziura jest poza obudowa.
    pub outside: bool,
    /// Zawor na rurze parowej: jest, ma sie zamknac, na ile jest zamkniety, czy lezy przed dziura.
    pub main_valve: bool,
    /// Zawor na rurze parowej odcina tez obejscie turbiny i zawor bezpieczenstwa, bo stoi przed rozgalezieniem.
    pub cut: [bool; 2],
    pub isolate: bool,
    pub closed: f64,
    pub guards: bool,
    /// Wodor, ktory uciekl z obudowy [kg], i czy juz wybuchl.
    pub loose: f64,
    pub exploded: bool,
    // obieg chlodzenia i obudowa
    pub coil: f64,
    pub basin: f64,
    pub pool: f64,
    pub pool_mass: f64,
    /// Predkosc okretu [wezly].
    pub knots: f64,
    /// Okret: moc na wale sruby [MW].
    pub thrust: f64,
    pub containment: f64,
    /// Para w powietrzu obudowy PWR [kg].
    pub fog: f64,
    pub hole: Option<Break>,
    // wyniki
    pub steam: f64,
    pub leak: f64,
    pub injection: f64,
    pub electric: f64,
    pub rejected: f64,
    pub scram: Option<(Trip, f64)>,
    #[serde(with = "crate::store::log")]
    pub events: Vec<(f64, &'static str)>,
    /// Kiedy ostatnio trwalo to, co potrafi migac: [`Plant::murmur`].
    #[serde(with = "crate::store::log")]
    murmurs: Vec<(f64, &'static str)>,
    hf: f64,
    bias: f64,
    fbias: f64,
    /// Bor w obiegu pierwotnym: ile go jest [kg], stezenie i stezenie zadane [ppm].
    boric: f64,
    pub boron: f64,
    pub boron_set: f64,
    /// Sredni ksenon w siatce przy pelnej mocy.
    settled: f64,
    /// Czy ktoras komorka jest jeszcze przegrzana po odslonieciu.
    hot_spots: bool,
    ticks: u32,
    fuel0: f64,
    water0: f64,
    /// Reaktywnosc razem [bez jednostki] i ta dodana z zewnatrz (np. wyrwany pret).
    pub rho: f64,
    pub extra: f64,
    /// Woda, ktora wyparowala z otwartego basenu [kg].
    pub boiled: f64,
    /// Paliwo rozpadlo sie na pyl w wodzie.
    pub shattered: bool,
    /// Najwieksza moc [MW].
    pub peak: f64,
    /// Pokrywa: wysokosc [m], predkosc [m/s] i cisnienie pod nia [bar].
    pub lid: [f64; 3],
    under: f64,
    pub ruptured: bool,
    /// Stopiony rdzen (corium): jaka czesc rdzenia splynela, jaka ma temperature i ile w niej nieutlenionego metalu.
    pub slag: f64,
    pub slag_t: f64,
    slag_metal: f64,
    /// Jaka czesc stopu juz raz zalala woda i ile sekund minelo od rozprysniecia paliwa.
    slag_wet: f64,
    since: f64,
    /// Ile zostalo z dna zbiornika (1 to cale) i czy stop juz przez nie wypadl.
    pub wall: f64,
    pub fallen: bool,
    /// Jak gleboko stop wgryzl sie w beton [m].
    pub eaten: f64,
    /// Woda rozlana poza obudowa [kg].
    pub puddle: f64,
    /// Jod i ksenon; 1 to rownowaga przy pelnej mocy.
    pub iodine: f64,
    pub xenon: f64,
    /// Obroty turbiny (1 to znamionowe) i czy generator jest polaczony z siecia.
    pub speed: f64,
    pub grid: bool,
    /// Generator nagle stracil odbiorcow: para nie robi pradu, tylko rozpedza wal. Moc, z jaka teraz go pcha [MW].
    #[serde(default)]
    pub adrift: bool,
    #[serde(default)]
    push: f64,
    /// Zawory szybkie turbiny sie zaciely. Widac to dopiero wtedy, gdy maja odciac pare.
    #[serde(default)]
    pub hung: bool,
    /// Praca na wlasne potrzeby: czy blok ma sprobowac, gdy zniknie siec, i od kiedy zasila sam siebie.
    #[serde(default)]
    pub house: bool,
    /// Mocy BWR pilnuje przeplyw wody przez rdzen zamiast pretow, i jaki ma on teraz byc.
    #[serde(default)]
    pub by_flow: bool,
    #[serde(default = "full")]
    pub stream: f64,
    #[serde(default)]
    pub alone: Option<f64>,
    /// Powietrze na dworze [°C]: do tylu najwyzej moze ostygnac woda w chlodni.
    #[serde(default = "mild")]
    pub outdoor: f64,
    /// Siec za brama i ile bierze z niej to, co blok sam obudzil [MW].
    #[serde(default)]
    pub wires: Wires,
    #[serde(default)]
    pub towns: f64,
    /// Kiedy blok przylaczyl kolejne dzielnice i ile pradu chce zwykle jedna [MW].
    #[serde(default)]
    pub streets: Vec<f64>,
    #[serde(default)]
    pub street: f64,
    /// Trwa rozruch: od wylaczonego reaktora do polaczenia z siecia.
    pub starting: bool,
    /// Moc, do ktorej automat akurat dazy, i czy zabraklo mu pretow.
    demand: f64,
    pub starved: bool,
    /// Jak szybko grzeje sie zbiornik [C/h].
    pub warming: f64,
    /// PWR: obieg pierwotny, zawor zaciety w otwarciu, pekniete rurki wytwornicy, para z jej zaworow bezpieczenstwa.
    pub primary: Primary,
    pub stuck: bool,
    pub tube: bool,
    pub vent: f64,
    /// Wodor splonal wewnatrz obudowy.
    pub burned: bool,
    /// Wodor wypuszczony przez filtr PWR, ktory zebral sie w lekkiej hali nad obudowa [kg], i czy juz tam wybuchl. Obudowa stoi dalej.
    pub stray: f64,
    pub popped: bool,
    /// Okret: ile sekund temu pekl kadlub (0 = caly), jaka czesc przedzialu reaktora zalalo morze i jak gleboko jest okret [m].
    pub holed: f64,
    pub flood: f64,
    pub depth: f64,
    /// Okret plynie pod sama powierzchnie i od ilu sekund diesel ma tam powietrze.
    #[serde(default)]
    pub rise: bool,
    #[serde(default)]
    pub breath: f64,
    /// Okret: ile sekund pali sie paliwo rakiety w wyrzutni i ile sekund temu rakiety wybuchly (0 = nic takiego).
    pub fire: f64,
    pub blast: f64,
    pub backup: Backup,
    /// Natrysk, rekombinatory, misa pod rdzen i zbiornik na dachu.
    #[serde(default)]
    pub shelter: Shelter,
    /// Zbiornik zrzutowy PWR.
    #[serde(default)]
    pub quench: Quench,
    /// Reaktor z kulami: grafit, stal i hel.
    pub bed: Bed,
    /// Ani siec, ani diesle nie daja pradu, wiec pompy nie rusza.
    pub dark: bool,
    /// Moderator reaktora na ciezka wode.
    pub bath: heavy::Bath,
    /// Silnik statku.
    pub rocket: Rocket,
    /// Nie ma sieci: diesle zasilaja tylko wtrysk awaryjny.
    pub lost: bool,
    /// Ratunek bez pradu: zawory otwarte z akumulatorow, wozy strazackie, upust gazu z obudowy.
    pub blow: bool,
    /// Kran nad czajnikiem i zawory stabilizatora.
    pub tap: bool,
    pub keeper: Keeper,
    pub trucks: bool,
    pub hatch: bool,
    /// Woda z wozow [kg/s].
    pub hosed: f64,
    /// Magiczne zrodlo: czy nastawia sie moc (`target`), a jezeli nie, to jaka ma miec temperature.
    pub by_power: bool,
    pub heat_set: f64,
    /// Para z otwartego naczynia [kg/s].
    pub vapour: f64,
    /// Ukryte usterki: o ile czujnik poziomu zawyza [m], na ile obejscie sie nie domyka, ile wydajnosci stracila pompa chlodzaca.
    pub drift: f64,
    pub seep: f64,
    pub worn: f64,
    pub flaw: Flaw,
    /// Doby pracy na pelnej mocy; kolumna, w ktorej maszyna wymienia paliwo: numer, dawne wypalenie i postep.
    pub days: f64,
    pub changing: Option<(usize, f64, f64)>,
    /// Kasety z suwnicy w pracujacym reaktorze: kolumna, zmiana wypalenia i ile jej zostalo.
    mix: Vec<(usize, f64, f64)>,
    /// Reaktor otwarty do wymiany paliwa; paliwo za slabe na pelna moc.
    pub outage: bool,
    pub weak: bool,
    /// Promieniotworczosc poza paliwem i mierniki.
    pub dose: crate::dose::Dose,
    /// Lista alarmow wspolna dla obu widokow.
    #[serde(default)]
    pub alarms: crate::alarm::Alarms,
}

/// Obieg, w ktorym stoi pompa.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Circle {
    Feed,
    Cool,
    Basin,
    Recirc,
}

/// Pompa z rysunku. Kazda ma wlasny wlacznik i numer, ten sam na rysunku i w panelu.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Pump {
    pub id: u32,
    pub number: usize,
    pub of: Circle,
    /// Wydajnosc; ujemna, gdy pompa tloczy pod prad.
    pub power: f64,
    pub on: bool,
    /// Wbudowana w reaktor: na rysunku jest tylko jej numer na zbiorniku.
    pub inside: bool,
    /// Ile wody musi byc w naczyniu, z ktorego ciagnie, zeby lustro siegalo pompy: w basenie metry, a w skraplaczu
    /// czesc zwyklego zapasu. Nieskonczonosc: pompa zawsze stoi nad woda.
    #[serde(with = "crate::store::never")]
    pub need: f64,
    /// Zepsuta: nie ruszy, dopoki ekipa jej nie naprawi.
    pub dead: bool,
}

/// Zalane rozpalone koszulki utleniaja sie wolniej niz suche, bo jednoczesnie stygna.
const QUENCH: f64 = 0.12;

/// Wozy strazackie: ile tlocza bez oporu [kg/s] i przy jakim cisnieniu [bar] juz nic nie wtlocza.
pub const HOSE: [f64; 2] = [70.0, 9.0];

/// Zmierzone: o tyle stopni woda w obiegu pierwotnym musi byc chlodniejsza od wrzacej, zeby reaktor mogl tak pracowac.
const BRINK: f64 = 0.5;
/// Moc rosnaca e razy szybciej niz w 30 s zatrzymuje wyciaganie pretow, a szybciej niz w 5 s wylacza reaktor.
const HASTE: f64 = 1.0 / 30.0;
const RACING: f64 = 1.0 / 5.0;
/// Przy takim cisnieniu w skraplaczu [bar] automat odcina turbine.
pub const VACUUM: f64 = 0.339;

/// Zawory szybkie turbiny zamykaja sie w jedna piata sekundy [1/s].
const SNAP: f64 = 5.0;
/// Obejscie po utracie obciazenia otwiera sie prawie tak samo szybko: w duzych BWR w ok. 0,3 s.
const JUMP: f64 = 3.0;

/// Zawory bezpieczenstwa wytwornicy: otwarte stopniowo powyzej 114% cisnienia pracy.
fn r_free(p: f64, normal: f64) -> f64 {
    ((p - 1.139 * normal) / (0.0424 * normal)).clamp(0.0, 1.0)
}

/// Jaka czesc komorki wystaje z wody, gdy odsloniete jest `bare` rdzenia od gory.
fn dryness(i: usize, nz: usize, bare: f64) -> f64 {
    (bare * nz as f64 - (nz - 1 - i % nz) as f64).clamp(0.0, 1.0)
}

impl Primary {
    fn ready(l: &Circuit, p: f64, t: f64, level: f64) -> Self {
        let s = at_t(t);
        let m = l.volume / s.vf;
        let mut c = Primary { loop_: Node { m, u: m * s.hf, v: l.volume, s: State::default() }, cushion: Node::wet(p, level * l.cushion, l.cushion), p, t, level, ..Default::default() };
        c.water = l.volume + c.cushion.water();
        c
    }
}

impl Spec {
    fn after(&self) -> &'static [[f64; 2]; 5] {
        &DECAY
    }
    /// Rurki skraplacza [MW/K] i chlodnia, gdy plynie `part` tego, co tlocza razem wszystkie pompy, a wlaczone daja z tego `on`.
    /// Jedna pompa z dwoch daje tyle, ile taka sama postawiona samotnie. Kazda, ktora sie zuzywa, tloczy mniej i chlodzi gorzej.
    fn washed(&self, part: f64, on: f64) -> [f64; 2] {
        let on = if on > 0.0 { on } else { 1.0 };
        // Rurki sa dobrane do wody, ktora plynie zwykle, a wiecej, niz potrzeba, nie omywa ich lepiej.
        let film = self.film * (0.35 + 0.65 * (part * self.swift / (on * self.swift).min(1.0)).clamp(0.0, 1.0).powf(0.6));
        [film, if on == 1.0 { self.draft } else { 1.0 - (1.0 - self.draft).powf(1.0 / on) }]
    }
    /// Zawory turbiny trzymaja cisnienie: pelny skok na 2 bary.
    fn throttle(&self, p: f64) -> f64 {
        1.0 + (p - self.pressure) / (0.0283 * self.pressure)
    }
    /// Na ile automat otwiera obejscie, gdy turbina pracuje.
    fn aside(&self, p: f64, works: bool) -> f64 {
        if works { ((p / self.pressure - 1.0325) / 0.0212).clamp(0.0, 1.0) } else { 0.0 }
    }
    /// Temperatura wody w gotowym projekcie.
    pub fn usual(&self) -> f64 {
        if self.heavy { 288.0 } else { 305.0 }
    }
    /// Mala elektrownia wojskowa. W SL-1 z 3 MW ciepla bylo 300 kW pradu brutto, bo turbina byla mala i prosta, a czesc pary grzala budynki.
    pub fn army(&self) -> bool {
        self.name == LIDDED.name
    }
    /// Praca turbiny [MW]: `duty` to cieplo oddane wodzie zasilajacej, `extra` przegrzanie pary.
    fn work(&self, turbine: f64, duty: f64, p: f64, back: f64, extra: f64) -> f64 {
        let drop = at_p(p).hg - expand(p * 0.96, back) + 0.55 * extra;
        let bled = duty / (turbine * 1.9).max(1e-3);
        // Mala turbina okretowa oddaje mniej: ma sie zmiescic i szybko zmieniac moc, a czesc pary idzie na potrzeby okretu.
        let dry = if self.split { dryer::gain(regen::Expansion { p, back, extra }) } else { 0.0 };
        turbine * drop / 1000.0 * if self.ship { 0.531 } else if self.army() { 0.255 } else { 0.862 } * (1.0 - 0.45 * bled.min(1.0)) * (1.0 + dry)
    }
    /// Cisnienie, przy ktorym turbina, obejscie i zawory wytwornicy wypuszczaja `flow` pary, i czy w ogole tyle wypuszcza.
    fn steady(&self, flow: f64, back: f64, bypass: bool, wide: f64) -> (f64, bool) {
        let normal = self.pressure;
        let takes = |p: f64| {
            let vent = if self.primary.is_some() { 1.1 * r_free(p, normal) * p / (1.146 * normal) } else { 0.0 };
            (self.throttle(p).clamp(0.0, wide) + 0.75 * self.aside(p, bypass)) * (p - back) / (normal - 0.117) + vent
        };
        // Reaktor, w ktorym wrze woda, staje przy cisnieniu o 11% za duzym.
        let (mut a, mut b) = (0.95 * normal, if self.primary.is_some() { 1.2 } else { 1.11 } * normal);
        let enough = takes(b) > flow;
        for _ in 0..30 {
            let m = 0.5 * (a + b);
            if takes(m) < flow { a = m } else { b = m }
        }
        (b, enough)
    }
    /// Rownowaga przy pelnej mocy. Te same wzory co w `control`, `flows` i `circuit`, tylko rozwiazane od razu.
    pub fn balance(&self, fit: Fit) -> Balance {
        let normal = self.pressure;
        let stream = self.steam.max(1.0e-6);
        // Skraplacz o cisnieniu `back`: para, woda zasilajaca, cisnienie na turbine i cieplo dla chlodni.
        let at = |mut flow: f64, back: f64, was: Option<Regen>| {
            let wide = was.map_or(WIDE, |g: Regen| g.wide());
            let (on, enough) = self.steady(flow, back, fit.bypass, wide);
            let turbine = self.throttle(on).clamp(0.0, wide) * (on - back) / (normal - 0.117);
            let cool = at_p(back);
            // Turbina, ktora dostaje malo pary, slabiej podgrzewa wode zasilajaca.
            let plain = (cool.t + 166.6 * turbine.sqrt() / flow.max(1.0)).min(225.0);
            let line = |extra: f64| regen::Expansion { p: on, back, extra };
            let mut extra = self.dried(fit.recirc, at_p(on).t, plain, flow);
            let (mut feed_temp, mut more) = (plain, None);
            if self.heater > 0.0 {
                let (t, g) = self.regen(plain, cool.t, turbine, flow, line(extra));
                (feed_temp, more) = (t, Some(g));
                extra = self.dried(fit.recirc, at_p(on).t, feed_temp, flow);
            }
            let warm = at_t(feed_temp).hf;
            flow = self.rated * 1000.0 / stream / (at_p(on).hg + extra - warm);
            let duty = flow * stream * (at_t(plain).hf - cool.hf).max(0.0) / 1000.0;
            let gain = more.map_or(0.0, |g| g.gain * flow.min(turbine) * stream / 1000.0);
            (flow, feed_temp, enough.then_some(on), self.rated - self.work(turbine * stream, duty.min(turbine * stream * 1.1), on, back, extra) - gain, more)
        };
        let round = self.coolant * fit.cooling.max(0.01) * CP / 1000.0;
        let [film, draft] = self.washed(fit.cooling, fit.cooling);
        let (mut back, mut water) = (0.1175, [0.0; 2]);
        let mut s = (1.0, 215.6, None, 0.0, None);
        for _ in 0..60 {
            s = at(s.0, back, s.4);
            // Woda za skraplaczem jest tak ciepla, zeby chlodnia oddala cale cieplo; w rurkach jest srednio o polowe chlodniejsza.
            // Cieplejsza od pary nie bedzie, chocby plynela wolno.
            let out = if self.sea { SEA + s.3 / round } else { MILD + s.3 / (round * draft) };
            let hot = (out - 0.5 * s.3 / round + s.3 / film).max(out).min(99.0);
            water = [hot - s.3 / film, out - s.3 / round];
            back += 0.5 * (at_t(hot).p - back);
        }
        let holds = back < VACUUM;
        // Bez rownowagi w skraplaczu liczy sie jego stan na poczatku.
        if !holds { for _ in 0..20 { s = at(s.0, 0.1175, s.4) } }
        let (flow, feed_temp, p, waste, regen) = s;
        let cold = holds.then_some([back, water[0], water[1]]);
        let water = self.primary.zip(p).map(|(l, p)| {
            let drive = fit.recirc + (1.0 - fit.recirc) * self.natural;
            at_p(p).t + self.rated / (l.ua * drive.powf(0.8))
        });
        let water = water.filter(|t| self.gas.is_none() && self.primary.is_some_and(|l| *t < at_p(l.pressure).t - BRINK));
        Balance { flow, feed_temp, regen, p, fed: flow < 1.3 * fit.feed.min(1.0), cold, water, mw: (self.rated - waste - self.blower(self.core_flow * fit.recirc, self.primary.map_or(70.0, |l| l.pressure), pebble::COLD, pebble::HOT)).max(0.0) }
    }
    /// Po jakim czasie pecherze ida za moca [s]: w malym rdzeniu od razu.
    fn lag(&self) -> f64 {
        if self.rated > 100.0 { 0.8 } else { 0.012 }
    }
}

impl Plant {
    /// Temperatura wody w rdzeniu i cisnienie w reaktorze.
    pub fn water_t(&self) -> f64 {
        if self.spec.primary.is_some() { self.primary.t } else { self.vessel.s.t }
    }
    /// O ile barow, najwyzej o jeden, cisnienie w obudowie przekracza to, na co ja zbudowano. Od tej chwili przepuszcza.
    pub fn strain(&self) -> f64 {
        (self.containment - self.spec.limit()).clamp(0.0, 1.0)
    }
    /// Para w powietrzu obudowy PWR [kg].
    pub fn fog(&self) -> f64 {
        self.fog
    }
    pub fn pressure(&self) -> f64 {
        // Po przetopieniu dna w zbiorniku jest to samo, co w obudowie.
        if self.fallen { self.containment } else if self.spec.primary.is_some() { self.primary.p } else { self.vessel.s.p }
    }

    /// Ile wody przecieka rurkami wytwornicy do pary [kg/s].
    pub fn seeping(&self) -> f64 {
        let part = if self.tube { 1.0 } else { self.flaw.tube };
        self.spec.primary.map_or(0.0, |l| part * 3.0 * l.scale * (self.primary.p - self.vessel.s.p).max(0.0).sqrt())
    }

    /// Obieg pierwotny. `heat` to cieplo z paliwa [MW]. Zwraca, co wpadlo do obudowy: pare i wode [kg/s] oraz ich energie [kW].
    fn circuit(&mut self, heat: f64, inject: f64, dt: f64) -> [f64; 2] {
        let k = self.spec;
        let l = k.primary.unwrap();
        let sg = self.vessel.s;
        let mut c = self.primary;
        // Bez pomp woda krazy sama, bo goraca jest lzejsza. Para w petli to przerywa.
        let push = self.ring();
        let drive = push + (1.0 - push) * k.natural * if c.void > 0.25 { 0.3 } else { 1.0 };
        let wet = (self.level() / (0.5 * k.level)).clamp(0.0, 1.0);
        let q = l.ua * drive.powf(0.8) * wet * (c.t - sg.t);
        c.given = q;
        self.vessel.u += q * 1000.0 * dt;
        let sat = at_p(c.p);
        let liquid = at_t(c.t).hf;

        (self.keeper.heating, self.keeper.spraying) = (0.0, 0.0);
        // --- zawory i dziury ---
        let out = (c.p - self.containment).max(0.0) / c.p.max(1.0);
        let full = c.level > 0.96;
        let dense = if full { 1.0 + 2.2 * (1.0 - c.void) } else { 1.0 };
        let gas = if full { c.void } else { 1.0 };
        // Drugi, wiekszy zawor bezpieczenstwa jest zawsze i nie ma go na rysunku.
        let safety = 0.004 * l.scale * ((c.p - 172.0) / 3.0).clamp(0.0, 1.0);
        let relief = (l.hole * self.relief + safety) * 145.0 * c.p * dense * out;
        // Bez wody para jest przegrzana i wynosi wiecej ciepla. Inaczej reszta grzalaby sie od samego wypuszczania.
        let steam = if c.boiling && c.all.s.x >= 1.0 { ((c.all.u + 100.0 * c.p * c.all.v) / c.all.m).max(sat.hg) } else { sat.hg };
        let hr = sat.hf + gas * (steam - sat.hf);
        let hole = match self.hole {
            Some(Break::Loop(a)) => a * l.scale * 145.0 * c.p * out * if c.void < 0.6 { 1.0 + 2.2 * (1.0 - c.void) } else { 1.0 },
            _ => 0.0,
        };
        let hh = if c.void < 0.6 { liquid } else { steam };
        let tube = self.seeping();
        self.vessel.add(tube, liquid, dt);
        // Uklad uzupelniania trzyma poziom w stabilizatorze; po uruchomieniu wtrysku stoi.
        // Bez automatu tyle, ile daja zawory otwarte przez operatora; pompa doplywu potrzebuje pradu.
        let mut hand = self.keeper;
        let trim = if !hand.auto { 12.0 * l.scale * ((hand.fill && !self.dark) as u8 as f64 - (hand.drain && c.p > 2.0) as u8 as f64) } else if self.injection > 0.0 || c.boiling || c.p < 20.0 { 0.0 } else { ((0.6 - c.level) * 100.0).clamp(-12.0, 5.0) * l.scale };
        // Woda wynosi bor, para go zostawia, a wtrysk przynosi swoj.
        let wet = tube + trim.min(0.0).abs() + relief * (1.0 - gas) + if c.void < 0.6 { hole } else { 0.0 };
        self.boric = (self.boric + (inject * INJECTED + (trim.max(0.0) - wet) * self.boron) * 1.0e-6 * dt).max(0.0);
        self.leak += hole;
        c.lost += (relief + hole + tube) * dt;
        let cold = CP * self.backup.cold;
        let feed = (inject * cold + trim.max(0.0) * 1000.0 + trim.min(0.0) * liquid - hole * hh - tube * liquid) * dt;
        let mass = (inject + trim - hole - tube) * dt;
        let net = (heat - q) * 1000.0 * dt;

        // Obieg wypelniony po brzegi: woda jest niescisliwa, wiec jej nadmiar wypycha zawor bezpieczenstwa.
        let n = if c.boiling { &mut c.all } else { &mut c.cushion };
        let tight = (n.water() + 0.004 * l.cushion - n.v).max(0.0) / sat.vf;
        let spill = tight / 0.1;
        n.add(-spill, sat.hf, dt);
        c.lost += spill * dt;
        self.boric -= spill * self.boron * 1.0e-6 * dt;
        if !c.boiling {
            c.loop_.m += mass;
            c.loop_.u += net + feed;
            c.t = t_of(c.loop_.u / c.loop_.m);
            // Nadmiar puchnacej wody wciska sie do stabilizatora, brak z niego wyplywa.
            let surge = (c.loop_.m - l.volume / at_t(c.t).vf) * (dt / 0.3);
            c.loop_.m -= surge;
            c.loop_.u -= surge * sat.hf;
            c.cushion.m += surge - relief * dt;
            c.cushion.u += surge * sat.hf - relief * hr * dt;
            // Grzalki podnosza cisnienie, prysznic z zimnej nitki je obniza. W wychlodzonym obiegu grzalki sa odlaczone, tak jak uzupelnianie wody.
            let heats = c.level > 0.1 && (self.starting || c.p > 20.0);
            hand.heating = if hand.auto { ((l.pressure - c.p) / 1.0).clamp(0.0, 1.0) * heats as u8 as f64 } else { (hand.heat && c.level > 0.1 && !self.dark) as u8 as f64 };
            hand.spraying = if hand.auto { ((c.p - l.pressure - 1.0) / 3.0).clamp(0.0, 1.0) } else { hand.spray as u8 as f64 } * self.recirc;
            let heater = 1.8 * l.scale * hand.heating;
            // Operator otwiera prysznic do konca, automat tylko uchyla.
            let spray = (if hand.auto { 12.0 } else { 30.0 } * hand.spraying).max(30.0 * self.flaw.spray * self.recirc) * l.scale;
            hand.spraying = hand.spraying.max(self.flaw.spray * self.recirc);
            c.cushion.u += (heater * 1000.0 - spray * (sat.hf - liquid)) * dt;
            c.loop_.u += spray * (sat.hf - liquid) * dt;
            c.cushion.settle();
            c.p = c.cushion.s.p;
            let water = c.cushion.water();
            c.level = (water / l.cushion).clamp(0.0, 1.0);
            c.water = l.volume + water;
            c.void = 0.0;
            if c.t > at_p(c.p).t - 0.05 || water < 0.02 * l.cushion {
                c.boiling = true;
                let flat = |n: &Node, p: f64, t: f64| n.u - n.m * 100.0 * p * at_t(t).vf;
                c.all = Node { m: c.loop_.m + c.cushion.m, u: flat(&c.loop_, c.p, c.t) + c.cushion.u, v: l.volume + l.cushion, s: c.cushion.s };
                c.all.settle();
            }
        } else {
            c.all.m += mass - relief * dt;
            c.all.u += net + feed - relief * hr * dt;
            // Resztka pary nie nagrzeje sie bardziej niz rury wokol niej.
            c.all.m = c.all.m.max(100.0 * l.scale);
            c.all.u = c.all.u.clamp(c.all.m * 100.0, c.all.m * 3300.0);
            c.all.settle();
            (c.p, c.t) = (c.all.s.p, c.all.s.t);
            c.water = c.all.water();
            let steam = (c.all.v - c.water).max(0.0);
            // Otwarty zawor ciagnie wode do stabilizatora, chocby w petli byla juz para.
            let show = if self.relief > 0.02 { 1.0 } else { ((c.water - 0.6 * l.volume) / (0.4 * l.volume)).clamp(0.0, 1.0) };
            c.level += (show - c.level) * dt / 90.0;
            c.void = ((steam - (1.0 - c.level) * l.cushion) / l.volume).clamp(0.0, 1.0);
            if steam < 0.8 * l.cushion && net + feed < mass * at_p(c.p).hf {
                c.boiling = false;
                let s = at_p(c.p);
                c.cushion = Node::wet(c.p, l.cushion - steam, l.cushion);
                let m = (c.all.m - c.cushion.m).max(1.0);
                c.loop_ = Node { m, u: m * (s.hf - 1.0), v: l.volume, s: c.cushion.s };
                c.level = 1.0 - steam / l.cushion;
            }
        }
        // Chwilowe znikniecie pary to jeszcze nie koniec wrzenia: licza sie dopiero dwie minuty.
        c.calm = if c.boiling { 0.0 } else { c.calm + dt };
        if c.boiling && !c.told {
            c.told = true;
            self.events.push((self.time, "Woda w obiegu pierwotnym zaczyna wrzeć"));
        } else if c.told && c.calm > 120.0 {
            c.told = false;
            self.events.push((self.time, "Obieg pierwotny znów jest pełen wody"));
        }
        hand.flow = trim / (12.0 * l.scale);
        if c.boiling { (hand.heating, hand.spraying) = (0.0, 0.0) }
        self.keeper = hand;
        self.primary = c;
        // Zawor stabilizatora zrzuca do zbiornika z woda, a z peknietej rury leci prosto na podloge.
        let [out, energy] = self.quench(relief + spill, relief * hr + spill * sat.hf, dt);
        [out + hole, energy + hole * hh]
    }

    fn splash(&mut self, mj: f64) {
        match (self.spec.primary.is_some(), self.primary.boiling) {
            (false, _) => self.vessel.u += mj * 1000.0,
            (_, false) => self.primary.loop_.u += mj * 1000.0,
            _ => self.primary.all.u += mj * 1000.0,
        }
    }

    /// Stezenie wodoru w obudowie PWR; 1 to tyle, ile zapalila iskra w Three Mile Island.
    pub fn rich(&self) -> f64 {
        if self.spec.zirc > 0.0 { self.hydrogen / (0.012 * self.spec.zirc * self.spec.house) } else { 0.0 }
    }
    /// Przy pradzie iskra z byle silnika zapala wodor wczesnie, wiec pali sie go niewiele. W ciemnej elektrowni iskry nie ma:
    /// gaz zbiera sie dalej, az zapali go stop, ktory wypadl ze zbiornika, albo bardzo duze stezenie.
    fn ignites(&self) -> bool {
        let spark = !self.dark || self.fallen && self.eaten > 0.0008;
        // W ciasnym przedziale okretu stop lezy tuz pod gazem i zapala go od razu, gdy ten w ogole moze sie palic (ok. 4%).
        if self.spec.ship && self.fallen { return self.rich() > 0.5 }
        self.rich() > if spark { 1.0 } else { 2.2 }
    }

    /// Wybuch rozrywa kadlub okretu.
    fn rip(&mut self, why: &'static str) {
        if self.holed > 0.0 { return }
        self.exploded = true;
        self.log(why);
        self.founder();
        // Wyrzutnie sa tuz za grodzia, wiec wybuch reaktora podpala paliwo rakiet.
        self.kindle();
    }
    /// Paliwo stale jednej rakiety zapala sie w wyrzutni.
    pub fn kindle(&mut self) {
        if !self.spec.ship || self.fire > 0.0 { return }
        self.fire = 1.0e-3;
        self.log("W wyrzutni zapala się paliwo rakiety");
    }
    /// Pozar w wyrzutni przechodzi w wybuch, a ten zabiera sasiednie rakiety i lamie okret.
    fn magazine(&mut self, dt: f64) {
        if self.blast > 0.0 { self.blast += dt }
        if self.fire == 0.0 { return }
        self.fire += dt;
        if self.fire < FUSE || self.blast > 0.0 { return }
        self.blast = 1.0e-3;
        self.log("Rakiety wybuchają i łamią okręt");
        self.exploded = true;
        if self.holed == 0.0 { self.founder() }
    }
    /// Do przedzialu reaktora wlewa sie morze: gasnie prad, a okret opada na dno.
    fn founder(&mut self) {
        self.holed = 1.0e-3;
        self.log("Morze wdziera się do przedziału reaktora");
        self.blackout();
        self.backup.flooded = true;
        for u in &mut self.backup.units { u.wet = true }
        self.dark = !self.ac();
        self.grid = false;
    }
    fn sink(&mut self, dt: f64) {
        if self.holed == 0.0 { return }
        self.holed += dt;
        // Rozerwany kadlub nabiera wody w kilkanascie sekund, a przetopiony wolniej.
        self.flood = (self.flood + dt / if self.blast > 0.0 { 6.0 } else if self.exploded { 15.0 } else { 45.0 }).min(1.0);
        if self.depth < DEPTH[1] {
            self.depth += 3.0 * self.flood * (self.holed / 30.0).min(1.0) * dt;
            if self.depth >= DEPTH[1] {
                self.depth = DEPTH[1];
                self.log("Okręt osiada na dnie");
            }
        } else {
            // Dno hamuje wrak od razu, a nie w minute jak woda.
            self.knots *= 1.0 - (dt / 1.5).min(1.0);
        }
        // Morze miesza sie z woda w przedziale i zabiera cieplo bez konca.
        self.pool += (SEA - self.pool) * self.flood * dt / 60.0;
    }

    /// Rozpad paliwa, rozerwanie zbiornika i lot pokrywy.
    fn fate(&mut self, dt: f64) {
        let k = self.spec;
        self.peak = self.peak.max(self.power());
        // Paliwo roztopione w ulamku sekundy rozpryskuje sie w wodzie i oddaje cieplo naraz.
        if k.gas.is_none() && !self.shattered && self.power() > 3.0 * k.rated && most(&self.core.fuel) > k.melt {
            self.shattered = true;
            self.log("Paliwo rozpryskuje się w wodzie");
            // W ciasnym przedziale okretu para nie ma dokad uciec. Tak skonczyl K-431 w 1985 roku.
            if k.ship { self.rip("Wybuch pary rozrywa kadłub") }
        }
        if self.shattered {
            // Rozrzucony rdzen przestaje byc krytyczny.
            self.extra -= 0.4 * dt;
            self.since += dt;
        }
        if self.shattered && self.slag == 0.0 {
            let (tw, wet) = (self.water_t(), 1.0 - self.bare());
            let (mut give, mut burnt) = (0.0, 0.0);
            let cell = 1.0 / self.core.fuel.len() as f64;
            for i in 0..self.core.flux.len() {
                let t = &mut self.core.fuel[i];
                if *t > k.melt { self.core.molten[i] = true }
                if self.core.molten[i] {
                    let d = (*t - tw).max(0.0) * (dt / 0.06).min(1.0) * wet;
                    // Rozpylony metal powyzej 1500 C utlenia sie w wodzie w mgnieniu oka.
                    if *t > 1500.0 && self.core.oxidized[i] < 1.0 {
                        let more = (d / 4000.0 * k.clad.rate()).min(1.0 - self.core.oxidized[i]);
                        self.core.oxidized[i] += more;
                        burnt += more * cell;
                    }
                    *t -= d;
                    give += d * k.fuel_c * cell;
                }
            }
            self.hydrogen += burnt * k.zirc * 0.0439;
            self.oxidized += burnt;
            if self.since > 3.0 && self.core.molten.contains(&true) {
                // Po wyskoku to, co sie rozprysnelo, opada na dno i dalej grzeje sie samo.
                let c = &self.core;
                let fell = || (0..c.fuel.len()).filter(|i| c.molten[*i]);
                self.slag = fell().count() as f64 * cell;
                self.slag_t = fell().map(|i| c.fuel[i]).sum::<f64>() * cell / self.slag;
                self.slag_metal = fell().map(|i| (1.0 - c.oxidized[i]).max(0.0)).sum::<f64>() * cell;
            }
            self.fuel = mean(&self.core.fuel);
            self.splash(give);
        }
        // Wodor ucieka z peknietej obudowy do budynku i tam znajduje iskre.
        let out = if k.contained { self.hydrogen * 2.0e-3 * self.strain() } else { (self.hydrogen - self.loose) * 0.02 };
        self.loose += out * dt;
        if k.primary.is_some() {
            // Bez obudowy wodor zbiera sie w budynku, tak samo jak w BWR.
            if k.contained { self.loose = 0.0 }
            if k.contained && !self.burned && self.holed == 0.0 && self.ignites() {
                // Cisnienie rosnie tym bardziej, im wiecej wodoru pali sie naraz: w Three Mile Island o 1,9 bar.
                self.burned = true;
                self.containment += 1.9 * self.rich();
                if self.strain() > 0.0 {
                    if k.ship { self.rip("Wodór wybucha i rozrywa kadłub") } else {
                        self.exploded = true;
                        self.log("Wodór wybucha i rozrywa obudowę");
                    }
                } else { self.log("Wodór spala się w obudowie, ściany wytrzymują") }
            }
        }
        if !self.exploded && self.holed == 0.0 && self.loose > 0.0035 * k.zirc && k.zirc > 0.0 {
            self.exploded = true;
            self.log("Wybucha wodór");
        }
        if !k.open && !self.ruptured && self.pressure() > k.burst {
            self.ruptured = true;
            self.hole = Some(if k.primary.is_some() { Break::Loop(0.3) } else { Break::Water(0.02 * k.area) });
            self.log("Zbiornik pęka");
            self.turbine_on = false;
        }
        let Some(lid) = k.lid else { return };
        // RBMK: pokrywa lezy nad kanalami i czuje cisnienie dopiero, gdy pekna.
        let free = lid.bolts == 0.0;
        let p = if free {
            if self.shattered || self.ruptured {
                if self.hole.is_none() {
                    self.log("Pękają kanały paliwowe");
                    self.hole = Some(Break::Water(0.6));
                }
                self.under += self.leak * dt * 1.2;
            }
            // Para uchodzi szczelina wokol uniesionej pokrywy.
            let gap = (self.lid[0] * 54.0).min(230.0);
            self.under -= (self.under * (gap * 180.0 / lid.space) * dt).min(self.under);
            1.013 + self.under * 1.75 / lid.space
        } else {
            self.vessel.s.p
        };
        self.lid[2] = p;
        let weight = lid.mass * G / 100.0 / lid.area; // bar
        let flying = self.lid[0] > 0.0;
        if !flying && p - 1.013 < weight + lid.bolts {
            return;
        }
        if !flying {
            self.log("Pokrywa reaktora odrywa się");
            self.turbine_on = false;
        }
        // Para pcha, poki szczelina jest waska w stosunku do srednicy.
        let stroke = 0.12 * lid.area.sqrt();
        let push = if self.lid[0] < stroke { (p - 1.013).max(0.0) * 100.0 * lid.area / lid.mass * (1.0 - self.lid[0] / stroke) } else { 0.0 };
        self.lid[1] += (push - G) * dt;
        self.lid[0] = (self.lid[0] + self.lid[1] * dt).max(0.001);
        if self.lid[0] <= 0.001 { self.lid[1] = 0.0 }
        if !free && self.hole.is_none() {
            self.hole = Some(Break::Steam(0.5 * lid.area));
        }
    }

    /// BWR przy pelnej mocy, w rownowadze.
    pub fn bwr() -> Self {
        Self::new(BWR)
    }

    /// Gotowy projekt: wszystkie czesci pasuja do siebie.
    pub fn new(k: Spec) -> Self {
        Self::fitted(k, Fit::EVEN)
    }

    /// Elektrownia w rownowadze przy pelnej mocy. Gdy rownowagi nie ma, zaczyna od stanu z gotowego projektu i widac, co zawodzi.
    pub fn fitted(k: Spec, fit: Fit) -> Self {
        // Dane gotowcow sa zaokraglone: ich stan nastrojono osobno i tak ma zostac.
        let own = Balance { flow: 1.0, feed_temp: 215.6, regen: None, p: Some(k.pressure), fed: true, cold: None, water: Some(k.usual()), mw: 0.0 };
        let real = k.turbine && !k.magic && k.gas.is_none();
        let b = Some(k).filter(|_| real).map_or(own, |k| k.balance(fit));
        let odd = !fit.even() || k.heater > 0.0;
        let whole = b.fed && odd;
        let (load, feed_temp, steam) = b.p.filter(|_| whole).map_or((1.0, 215.6, k.pressure), |p| (b.flow, b.feed_temp, p));
        // Co ma byc cieplejsze niz w gotowcu, nagrzewa sie dopiero w czasie pracy: widac, jak slabnie proznia.
        let usual = if k.sea { [0.1175, 20.0, SEA] } else { [0.1175, 36.75, 28.0] };
        let [back, coil, basin] = b.cold.filter(|_| whole).map_or(usual, |c| std::array::from_fn(|i| c[i].min(usual[i])));
        let water = b.water.filter(|t| (t - k.usual()).abs() > 0.5).unwrap_or(k.usual());
        let mut p = Plant {
            time: 0.0,
            vessel: if k.open { Node::pool(if k.magic { 20.0 } else { 32.0 }, k.level * k.area) } else { Node::wet(steam, k.level * k.area - k.void0 * k.riser, k.volume) },
            condenser: Node::wet(back, 0.19 * k.steam.max(1.0), 4.24 * k.steam.max(1.0)),
            neutrons: 1.0,
            groups: std::array::from_fn(|i| BETA[i] / (LAMBDA[i] * k.life)),
            decay: k.after().map(|d| d[0]),
            fuel: 0.0,
            void: k.void0,
            core: Lattice::new(k.spread, k.grid),
            spec: k,
            rods: k.rods,
            critical: 0.0,
            dry: 0.0,
            oxidized: 0.0,
            hydrogen: 0.0,
            recirc: if k.gas.is_some() { 1.0 } else { fit.recirc },
            stray: 0.0,
            popped: false,
            holed: 0.0,
            flood: 0.0,
            depth: DEPTH[0],
            rise: false,
            breath: 0.0,
            fire: 0.0,
            blast: 0.0,
            backup: Backup::default(),
            shelter: Shelter::default(),
            quench: if k.dry() { Quench::new(k.primary.map_or(0.0, |l| l.scale)) } else { Quench::default() },
            bed: Bed::default(),
            dark: false,
            lost: false,
            blow: false,
            tap: false,
            keeper: Keeper::AUTO,
            trucks: false,
            hatch: false,
            hosed: 0.0,
            racing: 0.0,
            auto: true,
            guard: false,
            target: 1.0,
            recirc_on: true,
            feed_on: true,
            feed: load * k.steam,
            feed_temp,
            regen: b.regen.unwrap_or(Regen { before: feed_temp, plain: feed_temp, ..Default::default() }),
            bleed: true,
            gate: false,
            wet: Wet::default(),
            snapped: None,
            cooling: 1.0,
            cooling_set: 1.0,
            circling: 1.0,
            valve: if load == 1.0 { 1.0 } else { k.throttle(steam).clamp(0.0, b.regen.map_or(WIDE, |g| g.wide())) },
            bypass: if load == 1.0 { 0.0 } else { k.aside(steam, fit.bypass) },
            bypass_stuck: false,
            bypass_auto: true,
            bypass_set: 0.0,
            bypass_seen: f64::MIN,
            around: 0.0,
            pumps: vec![],
            basin_on: true,
            rules: defaults(&k),
            acts: vec![],
            pilot: None,
            full: k.rated,
            wanted: None,
            crew: None,
            boron_auto: true,
            turbine_on: true,
            relief: 0.0,
            relief_ok: true,
            injection_ok: true,
            generator: true,
            cooling_ok: true,
            air_leak: false,
            air: 0.0,
            outside: false,
            main_valve: true,
            cut: [false; 2],
            isolate: false,
            closed: 0.0,
            guards: false,
            loose: 0.0,
            exploded: false,
            coil,
            basin,
            pool: 32.0,
            pool_mass: if k.dry() { 0.0 } else { k.sump },
            knots: if k.ship { KNOTS } else { 0.0 },
            thrust: 0.0,
            containment: 1.013,
            fog: 0.0,
            hole: None,
            steam: load * k.steam,
            leak: 0.0,
            injection: 0.0,
            electric: 0.0,
            rejected: 0.0,
            scram: None,
            events: vec![],
            murmurs: vec![],
            hf: 0.0,
            bias: 0.0,
            fbias: 0.0,
            boric: 0.0,
            boron: 0.0,
            boron_set: 0.0,
            settled: 1.0,
            hot_spots: false,
            ticks: 0,
            fuel0: 0.0,
            water0: 0.0,
            rho: 0.0,
            extra: 0.0,
            boiled: 0.0,
            shattered: false,
            peak: 0.0,
            lid: [0.0, 0.0, 1.013],
            under: 0.0,
            ruptured: false,
            slag: 0.0,
            slag_t: 0.0,
            slag_metal: 0.0,
            slag_wet: 0.0,
            since: 0.0,
            wall: 1.0,
            fallen: false,
            eaten: 0.0,
            puddle: 0.0,
            iodine: 1.0,
            xenon: 1.0,
            speed: if k.turbine { 1.0 } else { 0.0 },
            grid: k.turbine,
            adrift: false,
            push: 0.0,
            hung: false,
            house: false,
            by_flow: false,
            stream: 1.0,
            alone: None,
            wires: Wires::Live,
            towns: 0.0,
            outdoor: MILD,
            streets: vec![],
            street: GROSS * k.rated / STREETS as f64,
            starting: false,
            demand: 1.0,
            starved: false,
            warming: 0.0,
            primary: Primary::default(),
            stuck: false,
            tube: false,
            vent: 0.0,
            burned: false,
            by_power: !k.open,
            heat_set: 20.0,
            vapour: 0.0,
            drift: 0.0,
            seep: 0.0,
            worn: 0.0,
            flaw: Flaw::default(),
            days: 0.0,
            changing: None,
            mix: vec![],
            outage: false,
            weak: false,
            dose: Default::default(),
            alarms: Default::default(),
            bath: Default::default(),
            rocket: Default::default(),
        };
        if k.gas.is_some() {
            p.lay();
        } else if let Some(l) = k.primary {
            p.primary = Primary::ready(&l, l.pressure, water, 0.6);
            p.dissolve(l.boron);
        }
        p.fuel = p.water_t() + k.rated / k.fuel_ua;
        p.fuel0 = p.fuel;
        p.water0 = p.water_t();
        p.dry = p.water_t();
        p.hf = p.vessel.s.sat.hf;
        if k.magic {
            // Zrodlo nie ma pretow ani produktow rozpadu: po wylaczeniu nie grzeje.
            p.decay = [0.0; 5];
            if k.open { (p.fuel, p.neutrons) = (20.0, 0.0) }
        } else {
            p.assemble();
            if k.primary.is_none() && !k.open && odd {
                // Przy innej wodzie zasilajacej pary w rdzeniu jest inaczej, a poziom ma byc zwykly.
                p.void = mean(&p.core.void);
                p.vessel = Node::wet(steam, k.level * k.area - p.void * k.riser, k.volume);
            }
            p.load();
        }
        if !k.turbine {
            p.turbine_on = false;
            p.valve = 0.0;
            p.steam = 0.0;
            p.feed = 0.0;
            p.coil = 30.0;
        }
        if k.engine.is_some() { p.ignite(false) }
        p
    }

    /// Moc cieplna [MW] razem z cieplem powylaczeniowym.
    pub fn power(&self) -> f64 {
        let k = self.spec;
        if k.magic { return k.rated * self.neutrons }
        if k.engine.is_some() { return self.blaze() }
        let all: f64 = k.after().iter().map(|d| d[0]).sum();
        k.rated * (self.neutrons * (1.0 - all) + self.decay.iter().sum::<f64>())
    }

    /// Predkosc, do ktorej okret rozpedzi sie przy obecnej mocy na wale [wezly]. Opor rosnie z kwadratem predkosci, wiec moc z szescianem.
    pub fn pace(&self) -> f64 {
        KNOTS * (self.thrust / (self.spec.rated * DRIVE).max(1.0e-6)).max(0.0).cbrt()
    }

    /// Cieplo z produktow rozpadu [MW].
    pub fn residual(&self) -> f64 {
        if self.spec.engine.is_some() { return self.embers() }
        self.spec.rated * self.decay.iter().sum::<f64>()
    }

    /// Ile pary leci z chlodni, 1 przy pelnej mocy.
    /// Woda chlodzaca za wymiennikiem [C]. `coil` to srednia z rurek; bez przeplywu cala woda ma te temperature,
    /// a nigdy nie jest cieplejsza od tego, co ja grzeje.
    pub fn outlet(&self) -> f64 {
        let hot = if self.spec.turbine { self.condenser.s.t } else { self.vessel.s.t };
        let rise = (self.coil - self.basin) * (self.cooling / 0.1).min(1.0);
        (self.coil + rise).min(hot.max(self.coil)).max(self.basin)
    }
    pub fn plume(&self) -> f64 {
        if self.spec.sea { return 0.0 }
        (self.rejected / (self.spec.rated * 0.65)).clamp(0.0, 1.5) * ((self.basin - 12.0) / 16.0).clamp(0.2, 1.6)
    }
    pub fn level(&self) -> f64 {
        let k = self.spec;
        (self.vessel.water() + self.void * k.riser * (self.vessel.water() / (0.7 * k.level * k.area)).min(1.0)) / k.area
    }

    /// Poziom, jaki pokazuje czujnik. Zna go regulator i SCRAM; zawory, ktore spuszczaja cisnienie, maja wlasne czujniki (`backup.rs`).
    pub fn gauge(&self) -> f64 {
        self.level() + self.drift
    }
    /// Ile z mocy generatora zuzywaja pompy i reszta elektrowni [MW]: ok. 5% pelnej mocy, jak w ABWR (1380 MW brutto, 1315 MW netto).
    /// Tylko do pokazania: zlecenia i dyzury licza moc generatora. Wyjatkiem jest dmuchawa helu, ktora jest od niej odjeta w `flows`.
    pub fn own_use(&self) -> f64 {
        if self.spec.magic || self.spec.ship || self.spec.open { 0.0 } else { 0.0172 * self.spec.rated + self.blowing() - SPIN * self.spec.rated * (1.0 - self.stream.powi(3)) }
    }
    /// Czy zamkniety zawor na rurze parowej odcina tez obejscie turbiny.
    pub fn severed(&self) -> bool {
        self.cut[0] && self.main_valve && (self.isolate || self.closed > 0.5)
    }
    /// Otwarcie obejscia, jakie widac w panelu: nieszczelny zawor udaje, ze stoi tam, gdzie kazano.
    pub fn bypass_shown(&self) -> f64 {
        if self.seep == 0.0 { self.bypass } else if self.bypass_auto { wants(self, Act::Bypass) } else { self.bypass_set }
    }

    /// Jaka czesc rdzenia wystaje nad wode.
    pub fn bare(&self) -> f64 {
        let k = self.spec;
        // W helu nie ma lustra wody, spod ktorego rdzen moglby wystawac.
        if k.gas.is_some() || k.engine.is_some() { return 0.0 }
        if let Some(l) = k.primary {
            // Pracujace pompy pedza mieszanine wody i pary przez rdzen, wiec jeszcze go chlodza.
            let dry = ((l.bare[0] - self.primary.water) / (l.bare[0] - l.bare[1])).clamp(0.0, 1.0);
            // Wystarcza do tego jedna piata wydatku, wiec dziala, dopoki pary nie zrobi sie cztery piate.
            let carried = self.recirc * (5.0 * self.suction()).min(1.0);
            return dry * (1.0 - carried);
        }
        ((k.core[1] - self.level()) / (k.core[1] - k.core[0])).clamp(0.0, 1.0)
    }

    pub fn trip(&mut self, why: Trip) {
        if self.scram.is_none() {
            self.scram = Some((why, self.time));
            self.log(match why {
                Trip::Manual if self.spec.magic => "Źródło wyłączone",
                Trip::Pressure if self.spec.magic => "Automat wyłącza źródło: za wysokie ciśnienie",
                _ if self.spec.magic => "Automat wyłącza źródło",
                Trip::Pressure => "SCRAM: za wysokie ciśnienie",
                Trip::PressureLow => "SCRAM: za niskie ciśnienie",
                Trip::LevelLow => "SCRAM: za mało wody w reaktorze",
                Trip::LevelHigh => "SCRAM: za dużo wody w reaktorze",
                Trip::Flux => "SCRAM: za duża moc",
                Trip::Containment => "SCRAM: wyciek do obudowy",
                Trip::Isolation => "SCRAM: rura parowa odcięta",
                Trip::Quake => "SCRAM: trzęsienie ziemi",
                Trip::Period => "SCRAM: moc rośnie za szybko",
                Trip::Grid => "SCRAM: brak prądu",
                Trip::Rule => "SCRAM: zadziałała reguła automatu",
                Trip::Flow => "SCRAM: za mało wodoru płynie przez rdzeń",
                Trip::Heat => "SCRAM: przegrzane paliwo",
                Trip::Empty => "SCRAM: wodoru zostało tylko na dochłodzenie",
                Trip::Manual => "SCRAM ręczny",
            });
        }
    }

    /// Ustala elektrownie na podanej czesci mocy z pretami w zadanym miejscu. Reszte reaktywnosci
    /// bierze na siebie ksenon i wypalenie, tak jak po godzinach pracy na tej mocy.
    pub fn hold(&mut self, part: f64, rods: f64, secs: f64) {
        let (auto, pilot) = (std::mem::replace(&mut self.auto, false), self.pilot.take());
        self.rods = rods;
        self.align();
        for _ in 0..(secs / DT) as usize {
            let n = self.neutrons + (part - self.neutrons) * DT / 5.0;
            self.step();
            self.critical -= self.rho;
            self.neutrons = n;
            for i in 0..6 {
                self.groups[i] = BETA[i] / (LAMBDA[i] * self.spec.life) * n;
            }
        }
        (self.auto, self.pilot) = (auto, pilot);
        self.target = part;
        self.events.clear();
        self.murmurs.clear();
        self.peak = 0.0;
    }

    /// Wylaczony, zimny reaktor po dlugim postoju: bez ksenonu i bez ciepla powylaczeniowego.
    /// Rdzen zostaje ten sam, wiec zimny ma wiecej reaktywnosci niz goracy.
    pub fn cool_down(&mut self) {
        let k = self.spec;
        self.alarms = Default::default();
        self.swab();
        if k.engine.is_some() {
            self.ignite(true);
            (self.scram, self.time, self.peak, self.racing) = (None, 0.0, 0.0, 0.0);
            self.events.clear();
            return self.murmurs.clear();
        }
        let t = if k.open { 25.0 } else { 60.0 };
        let s = at_t(t);
        self.vessel = if k.open { Node::pool(t, k.level * k.area) } else { Node::wet(s.p, k.level * k.area, k.volume) };
        self.hf = self.vessel.s.sat.hf;
        if let Some(l) = k.primary.filter(|_| k.gas.is_none()) { self.primary = Primary::ready(&l, 25.0, t, 0.6) }
        self.neutrons = 1.0e-9;
        self.groups = std::array::from_fn(|i| BETA[i] / (LAMBDA[i] * k.life) * self.neutrons);
        self.decay = [0.0; 5];
        (self.iodine, self.xenon) = (0.0, 0.0);
        (self.fuel, self.dry, self.void) = (t, t, 0.0);
        let c = &mut self.core;
        let n = c.flux.len();
        (c.iodine, c.xenon, c.void, c.given, c.fuel) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![t; n]);
        if k.gas.is_some() { self.chill(t) }
        if k.primary.is_some() {
            // Boru jest tyle, zeby reaktor ruszyl dopiero przy pretach wyciagnietych do jednej trzeciej.
            self.rods = 0.35;
            self.align();
            self.dissolve(0.0);
            let over = self.solve() + self.critical + self.extra + self.common();
            if k.primary.is_some_and(|l| l.boron > 0.0) { self.dissolve((over / (BORON * self.dense())).max(0.0)) }
            self.boron_set = self.boron;
        }
        self.rods = 1.0;
        self.core.trim.fill(0.0);
        self.align();
        self.rho = self.solve() + self.critical + self.extra + self.common();
        self.feed = 0.0;
        self.feed_temp = 30.0;
        self.regen = Regen { before: 30.0, plain: 30.0, ..Default::default() };
        self.wet = Wet::default();
        (self.coil, self.basin) = if k.sea { (SEA + 2.0, SEA) } else { (22.0, 20.0) };
        (self.steam, self.electric, self.rejected) = (0.0, 0.0, 0.0);
        (self.valve, self.bypass, self.fbias) = (0.0, 0.0, 0.0);
        if k.turbine {
            self.condenser = Node::wet(at_t(30.0).p, 0.19 * k.steam, 4.24 * k.steam);
            self.air = 0.9;
        }
        (self.turbine_on, self.grid, self.speed) = (false, false, 0.0);
        self.starting = true;
        (self.knots, self.thrust) = (0.0, 0.0);
        self.demand = 0.0;
        self.warming = 0.0;
        self.scram = None;
        self.events.clear();
        self.murmurs.clear();
        self.time = 0.0;
        self.peak = 0.0;
    }

    /// Jod i ksenon po podanej historii: czesc mocy i godziny.
    pub fn history(&mut self, parts: &[(f64, f64)]) {
        for &(n, hours) in parts {
            for _ in 0..(hours * 360.0) as usize {
                self.poison(n, 10.0);
            }
        }
    }
    fn poison(&mut self, n: f64, dt: f64) {
        let burn = self.spec.xenon[1];
        let c = &mut self.core;
        for i in 0..c.flux.len() {
            let n = n * c.flux[i];
            c.xenon[i] += ((XENON + burn) * (FROM_IODINE * c.iodine[i] + (1.0 - FROM_IODINE) * n) - (XENON + burn * n) * c.xenon[i]) * dt;
            c.iodine[i] += IODINE * (n - c.iodine[i]) * dt;
        }
        self.iodine = mean(&c.iodine);
        self.xenon = mean(&c.xenon) / self.settled;
    }
    /// Reaktywnosc zabrana przez ksenon.
    pub fn poisoning(&self) -> f64 {
        self.spec.xenon[0] * self.xenon
    }

    /// Kasuje SCRAM, gdy prety sa juz na dole.
    pub fn reset(&mut self) -> bool {
        if self.spec.magic {
            if self.scram.is_none() || self.ruptured { return false }
            self.scram = None;
            // Bez turbiny cala moc naraz znow podbilaby cisnienie.
            if !self.spec.open { self.target = self.target.min(0.1) }
            self.log("Źródło włączone");
            return true;
        }
        if self.spec.engine.is_some() && !self.relight() { return false }
        if self.outage || self.lost || self.scram.is_none() || self.rods < 0.98 || self.shattered || self.ruptured {
            return false;
        }
        self.scram = None;
        self.starting = true;
        self.starved = false;
        self.demand = 0.0;
        self.log("SCRAM skasowany");
        true
    }

    /// Wpuszcza pare na stojaca turbine.
    pub fn roll(&mut self) {
        if self.turbine_on || !self.spec.turbine {
            return;
        }
        if self.wet.ruin.is_some() {
            self.log("Turbina jest zniszczona i nie ruszy");
        } else if self.back() > 0.3 {
            self.log("Turbina nie ruszy bez próżni");
        } else if self.vessel.s.p < 0.8 * self.spec.pressure {
            self.log("Za małe ciśnienie pary na turbinę");
        } else {
            self.turbine_on = true;
            self.log("Turbina nabiera obrotów");
        }
    }

    /// Czy obroty pasuja do sieci.
    pub fn in_step(&self) -> bool {
        self.turbine_on && !self.grid && (0.995..1.01).contains(&self.speed)
    }

    /// Laczy generator z siecia. Przy zlych obrotach szarpnelaby nim siec, wiec zabezpieczenie odcina turbine.
    pub fn sync(&mut self) {
        if self.grid || !self.turbine_on || !self.generator {
            return;
        }
        if self.alone.is_some() { return self.rejoin() }
        if self.in_step() {
            self.grid = true;
            self.starting = false;
            self.log(if self.spec.ship { "Wał śruby połączony z turbiną" } else { "Generator połączony z siecią" });
        } else {
            self.stop_turbine("Złe obroty przy łączeniu z siecią: turbina odcięta");
        }
    }

    /// Peka rura z upustu turbiny: para ucieka zza zaworu glownego (`guarded`) i nie dochodzi juz do podgrzewacza.
    pub fn snap(&mut self, area: f64, valve: bool, guarded: bool) {
        (self.hole, self.guards, self.snapped) = (Some(Break::Steam(area)), guarded, Some(valve));
    }

    /// Jaka czesc pary jest juz woda za ostatnimi lopatkami.
    pub fn dampness(&self) -> f64 {
        let line = regen::Expansion { p: self.vessel.s.p, back: self.back(), extra: self.superheat() };
        dryer::left(line, self.spec.split) + if self.spec.split { self.wet.slip * dryer::caught(line) } else { 0.0 }
    }
    /// Cisnienie za turbina: para i powietrze [bar].
    pub fn back(&self) -> f64 {
        self.condenser.s.p + self.air
    }

    pub(crate) fn log(&mut self, s: &'static str) {
        // To samo zdarzenie powtarzane w kolko zasypaloby os czasu.
        if !self.events.iter().rev().take(8).any(|e| e.1 == s && self.time - e.0 < 900.0) {
            self.events.push((self.time, s));
        }
    }

    /// Zapisuje cos, co moze ustawac i wracac w kolko. Drugi wpis powstaje dopiero po kwadransie zupelnego spokoju.
    fn murmur(&mut self, s: &'static str) {
        let now = self.time;
        match self.murmurs.iter_mut().find(|e| e.1 == s) {
            Some(e) => {
                let calm = now - e.0 >= 900.0;
                e.0 = now;
                if calm { self.events.push((now, s)) }
            }
            None => {
                self.murmurs.push((now, s));
                self.events.push((now, s));
            }
        }
    }

    /// Trzesienie ziemi: SCRAM, siec znika, zawor na rurze parowej sie zamyka. Diesle zasilaja tylko wtrysk.
    pub fn quake(&mut self) {
        self.trip(Trip::Quake);
        self.stop_turbine(if self.backup.ready(Source::Diesel) { "Znika sieć, ruszają generatory diesla" } else { "Znika sieć, a generatorów awaryjnych nie ma" });
        (self.lost, self.isolate, self.bypass_stuck) = (true, true, true);
    }
    /// Fala zalewa to, co stoi nisko.
    pub fn drown(&mut self) {
        self.backup.flooded = true;
        for u in self.backup.units.iter_mut().filter(|u| matches!(u.kind, Source::Diesel | Source::Battery)) { u.wet |= !u.high }
        self.dark = !self.ac();
        self.log(if !self.dark { "Fala zalewa dół elektrowni, ale generatory stoją wyżej" } else if self.dc() { "Tsunami zalewa generatory, zostają akumulatory" } else { "Tsunami zalewa generatory, gaśnie wszystko" });
    }

    /// Glowny wlacznik obiegu: gasi go awaria, brak pradu albo wylaczenie ostatniej pompy.
    fn live(&self, c: Circle) -> bool {
        match c {
            Circle::Feed => self.feed_on,
            Circle::Cool => self.cooling_set > 0.0,
            Circle::Basin => self.basin_on,
            Circle::Recirc => self.recirc_on,
        }
    }
    /// Woda w skraplaczu wzgledem zwyklego zapasu.
    pub fn hotwell(&self) -> f64 {
        self.condenser.water() / (0.19 * self.spec.steam)
    }
    /// Czy pompa siega wody. Stojaca wyzej niz lustro zasysa tylko powietrze.
    pub fn primed(&self, n: usize) -> bool {
        let p = &self.pumps[n];
        p.need <= match p.of { Circle::Feed => self.hotwell(), Circle::Basin => self.level(), _ => 0.0 }
    }
    /// Jaka czesc wydatku zostaje pompom obiegowym, gdy woda wrze. Do 20% pary radza sobie, a przy 95% wirnik miele sama pare.
    pub fn suction(&self) -> f64 {
        if self.spec.primary.is_none() || self.spec.gas.is_some() { return 1.0 }
        ((0.95 - self.primary.void) / 0.75).clamp(0.0, 1.0)
    }
    /// Przeplyw, ktory pompy obiegowe naprawde daja.
    pub fn ring(&self) -> f64 {
        self.recirc * self.suction()
    }
    /// Jaka czesc wydatku zostaje tej pompie; reszta to para albo powietrze na ssaniu.
    pub fn pull(&self, n: usize) -> f64 {
        let p = &self.pumps[n];
        match p.of {
            Circle::Recirc => self.suction(),
            // Skraplacz pusty: przy lustrze pompa wciaga razem z woda pare, ktora nad nia stoi.
            Circle::Feed if self.spec.turbine => ((self.hotwell() - p.need.max(0.1)) / 0.02).clamp(0.0, 1.0),
            _ => self.primed(n) as u8 as f64,
        }
    }
    /// Pompa pracuje, ale zamiast samej wody lapie gaz: halasuje, drzy i tloczy mniej. Zwraca, jak bardzo, 0..1.
    pub fn gasping(&self, n: usize) -> f64 {
        if self.running(n) { 1.0 - self.pull(n) } else { 0.0 }
    }
    /// To samo dla pompy z rysunku, takze dla pompy wtrysku.
    pub fn choking(&self, id: u32) -> f64 {
        if let Some(n) = self.pumps.iter().position(|x| x.id == id) { return self.gasping(n) }
        let b = &self.backup;
        b.line(id).filter(|&n| b.lines[n].on).map_or(0.0, |_| 1.0 - b.pull)
    }
    pub fn running(&self, n: usize) -> bool {
        self.pumps[n].on && !self.pumps[n].dead && self.live(self.pumps[n].of)
    }
    /// Wlacza albo wylacza jedna pompe. Pozostale zostaja, jak byly.
    pub fn press(&mut self, n: usize) {
        let c = self.pumps[n].of;
        if self.pumps[n].dead { return }
        if self.running(n) {
            self.pumps[n].on = false;
        } else {
            if !self.live(c) { self.pumps.iter_mut().filter(|p| p.of == c).for_each(|p| p.on = false) }
            self.pumps[n].on = true;
        }
        let on = self.pumps.iter().any(|p| p.of == c && p.on);
        match c {
            Circle::Feed => self.feed_on = on,
            Circle::Cool => self.cooling_set = on as u8 as f64,
            Circle::Basin => self.basin_on = on,
            Circle::Recirc => self.recirc_on = on,
        }
    }
    /// Psuje sie jedna pompa. Gdy byla ostatnia, staje caly obieg.
    pub fn wreck_pump(&mut self, n: usize) {
        if self.running(n) { self.press(n) }
        (self.pumps[n].on, self.pumps[n].dead) = (false, true);
    }
    /// Automat wlacza albo zatrzymuje caly obieg.
    fn throw(&mut self, c: Circle, on: bool) {
        if self.turn(c, on) { self.log(if on { "Automat włącza pompę" } else { "Automat zatrzymuje pompę" }) }
    }
    /// To samo z programu gracza. Regula, ktora wlasnie dziala, jest wazniejsza.
    pub fn order(&mut self, c: Circle, on: bool) {
        if wants(self, if on { Act::Stop(c) } else { Act::Start(c) }) > 0.0 || !self.turn(c, on) { return }
        self.murmur(if on { "Program włącza pompę" } else { "Program zatrzymuje pompę" });
    }
    /// Czy obieg ma wlaczona pompe. Brak: nie ma w nim pomp.
    pub fn spins(&self, c: Circle) -> Option<bool> {
        self.pumps.iter().any(|p| p.of == c).then(|| (0..self.pumps.len()).any(|n| self.pumps[n].of == c && self.running(n)))
    }
    fn turn(&mut self, c: Circle, on: bool) -> bool {
        if on && (self.lost || self.pumps.iter().all(|p| p.of != c || p.dead)) || self.spins(c) != Some(!on) { return false }
        match c {
            Circle::Feed => self.feed_on = on,
            Circle::Cool => self.cooling_set = on as u8 as f64,
            Circle::Basin => self.basin_on = on,
            Circle::Recirc => self.recirc_on = on,
        }
        if on && !self.pumps.iter().any(|p| p.of == c && p.on) { self.pumps.iter_mut().filter(|p| p.of == c && !p.dead).for_each(|p| p.on = true) }
        true
    }
    /// Jaka czesc potrzebnego przeplywu daja wlaczone pompy obiegu.
    fn share(&self, c: Circle) -> f64 {
        let of = || self.pumps.iter().filter(|p| p.of == c);
        if of().next().is_none() { return 1.0 }
        let on: f64 = self.pumps.iter().enumerate().filter(|(_, p)| p.of == c && p.on).map(|(n, p)| p.power * if c == Circle::Recirc { 1.0 } else { self.pull(n) }).sum();
        // Przeplyw chlodzenia przy wszystkich pompach jest juz w danych elektrowni.
        let all = if c == Circle::Cool { of().map(|p| p.power).sum() } else { 1.0 };
        if all > 0.0 { (on / all).clamp(0.0, 1.0) } else { 0.0 }
    }

    pub fn stop_turbine(&mut self, why: &'static str) {
        if self.turbine_on {
            self.turbine_on = false;
            self.log(why);
        }
    }

    pub fn run(&mut self, secs: f64) {
        for _ in 0..(secs / DT).round() as usize {
            self.step();
        }
    }

    pub fn step(&mut self) {
        let dt = DT;
        if self.spec.engine.is_some() {
            self.fly(dt);
            return crate::alarm::watch(self);
        }
        self.time += dt;
        let before = self.vessel.s.t;
        self.control(dt);
        // Po regulach, wiec zabezpieczenia zawsze maja pierwszenstwo. Pierwsze wskazania bywaja zerami, wiec czeka sekunde.
        if self.pilot.is_some() && self.ticks % 100 == 0 && self.time > 0.5 { crate::pilot::fly(self) }
        self.rotor(dt);
        if !self.spec.magic { self.neutronics(dt) }
        // Ksenon zmienia sie godzinami, wiec wystarczy liczyc go co pol sekundy.
        self.ticks += 1;
        if self.ticks % 50 == 0 && !self.spec.magic {
            self.poison(self.neutrons.min(10.0), 50.0 * dt);
            let part = self.neutrons.min(3.0) * 50.0 * dt / 3600.0;
            let c = &mut self.core;
            for (p, f) in c.past.iter_mut().zip(&c.flux) { *p += (f - *p) * part }
            self.consume(50.0 * dt);
        }
        self.flows(dt);
        if self.slag > 0.0 && !self.spec.open {
            // Resztka pary w pustym zbiorniku nie nagrzeje sie bez konca.
            let n = &mut self.vessel;
            n.m = n.m.max(0.3 * n.v);
            n.u = n.u.clamp(n.m * 80.0, n.m * 3300.0);
        }
        if self.tap { self.pour(dt) }
        if self.spec.open {
            let steam = self.vessel.settle_open();
            self.boiled += steam;
            self.vapour += (steam / dt - self.vapour) * dt / 0.5;
        } else { self.vessel.settle(); }
        if self.spec.turbine { self.condenser.settle(); }
        self.warming += ((self.vessel.s.t - before) / dt * 3600.0 - self.warming) * dt / 60.0;
        self.fate(dt);
        self.magazine(dt);
        self.sink(dt);
        if self.ticks % 10 == 0 && !self.spec.magic { crate::dose::spread(self, 10.0 * dt) }
        if self.ticks % 10 == 0 { crate::alarm::watch(self) }
    }

    fn rotor(&mut self, dt: f64) {
        if !self.turbine_on { self.grid = false }
        if self.grid {
            (self.speed, self.adrift) = (1.0, false);
        } else if self.adrift {
            self.whirl(dt);
        } else if self.turbine_on && self.steam > 0.01 * self.spec.steam {
            // Dziesiec minut do pelnych obrotow, zeby wal grzal sie rowno.
            self.speed = (self.speed + dt / 600.0).min(1.0);
        } else {
            self.speed = (self.speed - dt * (self.speed / 400.0 + 1.0e-4)).max(0.0);
        }
    }

    /// Moc, przy ktorej zbiornik grzeje sie w dozwolonym tempie.
    fn gentle(&self) -> f64 {
        let t = self.vessel.s.t;
        let cp = (at_t(t + 5.0).uf() - at_t(t).uf()) / 5.0;
        // Kule maja pojemnosc setek ton wody, a mur nagrzewa sie za wolno, zeby na niego liczyc.
        // Hel niesie cieplo z opoznieniem, wiec przy zbyt szybkim grzaniu moc spada.
        if self.spec.gas.is_some() {
            let calm = (3.5 - 2.5 * self.warming / WARMING).clamp(0.1, 1.0);
            return (((self.spec.fuel_c + self.vessel.m * cp / 1000.0) * WARMING / 3600.0 * calm - self.residual()) / self.spec.rated).max(1.0e-4);
        }
        let mass = self.vessel.m + if self.spec.primary.is_some() { self.primary.loop_.m } else { 0.0 };
        ((mass * cp * WARMING / 3.6e6 - self.residual()) / self.spec.rated).max(1.0e-4)
    }

    /// Najdalej wysuniete prety, na jakie pozwala automat. W RBMK glebiej zaczynaja szkodzic koncowki.
    /// W BWR prety stoja od dolu. Wysuniete dalej spychaja moc na dol, woda wrze nizej, a para zabiera wiecej reaktywnosci, niz dodaly prety.
    fn reserve(&self) -> f64 {
        if self.spec.tips > 0.0 { 0.2 } else if self.spec.below { 0.22 } else { 0.0 }
    }

    fn control(&mut self, dt: f64) {
        let k = self.spec;
        let p = self.vessel.s.p;
        if self.lost { (self.feed_on, self.recirc_on, self.basin_on, self.cooling_set) = (false, false, false, 0.0) }
        self.hold_out();
        self.supply(dt);
        for r in watch(self, dt) {
            match r.act {
                Act::Start(c) => self.throw(c, true),
                Act::Stop(c) => self.throw(c, false),
                Act::Blow if self.relief_ok => self.murmur("Automat spuszcza ciśnienie zaworami"),
                _ => {}
            }
        }
        let gasps = |feed: bool| (0..self.pumps.len()).find(|&n| (self.pumps[n].of == Circle::Feed) == feed && self.pumps[n].of != Circle::Recirc && self.gasping(n) > 0.05);
        let (air, steam) = (gasps(false).is_some(), gasps(true).map(|n| self.pumps[n].need > 0.1));
        if air { self.murmur("Pompa stoi nad wodą i zasysa powietrze") }
        if let Some(high) = steam { self.murmur(if high { "Pompa stoi nad wodą i zasysa parę" } else { "Skraplacz jest prawie pusty: pompa zasilająca zasysa parę" }) }
        if self.recirc_on && self.recirc > 0.3 && self.suction() < 0.95 { self.murmur("Pompy obiegowe zasysają parę i tłoczą coraz mniej wody") }
        let (cool, recirc, feed) = (self.share(Circle::Cool), self.share(Circle::Recirc), self.share(Circle::Feed));
        let toward = |x: &mut f64, goal: f64, rate: f64| *x += (goal - *x).clamp(-rate * dt, rate * dt);
        toward(&mut self.cooling, if self.cooling_ok { self.cooling_set * cool * (1.0 - self.worn) } else { 0.0 }, 0.12);
        let round = if self.basin_on { self.share(Circle::Basin) } else { 0.0 };
        toward(&mut self.circling, round, 0.12);
        toward(&mut self.air, if self.air_leak { 0.9 } else { 0.0 }, 0.02);
        // Dmuchawa helu zwalnia razem z moca, zeby hel za rdzeniem byl zawsze tak samo goracy.
        if !self.by_stream() { toward(&mut self.stream, 1.0, 1.0 / 120.0) }
        let pace = if k.gas.is_none() { self.stream } else if !self.auto { 1.0 } else if self.scram.is_some() { 0.3 } else { self.demand.clamp(0.3, 1.0) };
        toward(&mut self.recirc, if self.recirc_on { recirc * pace * (1.0 - self.flaw.blower) } else { 0.0 }, 0.12);
        let want = if self.grid {
            k.throttle(p)
        } else if self.alone.is_some() {
            self.govern()
        } else if self.turbine_on {
            // Bez obciazenia wystarczy tyle pary, ile zjada tarcie.
            0.02 * k.pressure / p.max(0.1 * k.pressure)
        } else {
            0.0
        };
        let want = want.clamp(0.0, if k.heater > 0.0 { self.regen.wide() } else { WIDE });
        let pace = if self.adrift { self.snappy(want) } else if self.turbine_on { 0.5 } else { 0.25 };
        toward(&mut self.valve, want, pace);
        // Obejscie: do tego samego skraplacza, wiec bez prozni jest zablokowane. Za zamknietym zaworem nie ma pary, wiec automat go nie otwiera.
        // Blokada przymyka je stopniowo, bo inaczej na granicy prozni klapaloby w kolko.
        let vacuum = ((0.6 - self.back()) / 0.02).clamp(0.0, 1.0);
        let open = if self.bypass_stuck { 0.0 } else if !self.bypass_auto { self.bypass_set } else if self.severed() { 0.0 } else { wants(self, Act::Bypass) };
        // Na wyspie regulator cisnienia nie czeka, az ono urosnie: obejscie bierze od razu tyle pary, ile oddaly zawory turbiny.
        let quick = self.alone.is_some() && self.vents();
        let open = if quick { open.max(self.relieve()) } else { open }.min(vacuum);
        toward(&mut self.bypass, open.max(self.seep), if quick { JUMP } else { 1.0 });
        if open > 0.02 {
            if self.bypass_auto && !self.starting && self.time - self.bypass_seen > 300.0 { self.log("Automat otwiera obejście turbiny") }
            self.bypass_seen = self.time;
        }
        let ask = wants(self, Act::Relief);
        let r = if self.relief_ok { ask } else { 0.0 };
        // Zawory przytrzymane recznie wypuszczaja pare, az w zbiorniku zostanie niewiele wiecej niz w obudowie.
        let blow = self.blow || self.backup.drop || wants(self, Act::Blow) > 0.0;
        // W RBMK obsluga ma wlasne zawory do basenu pod reaktorem, choc nie widac ich na rysunku.
        let r = if blow && (self.relief_ok || self.blow && k.tips > 0.0) { r.max(0.3 * ((p - self.containment - 0.5) / 2.0).clamp(0.0, 1.0)) } else { r };
        if k.primary.is_none() && !blow && r > 0.02 && self.relief <= 0.02 {
            self.log("Otwiera się zawór bezpieczeństwa");
        }
        if k.primary.is_some() {
            // PWR: na rysunku jest zawor stabilizatora, a wytwornica ma wlasne zawory do atmosfery.
            self.vent = 1.1 * k.steam * r_free(p, k.pressure) * p / (1.146 * k.pressure);
            let open = self.relief_ok && (ask > 0.0 || self.relief > 0.02 && self.stuck);
            if open && self.relief <= 0.02 { self.log(if k.gas.is_some() { "Zawór bezpieczeństwa wypuszcza hel" } else { "Otwiera się zawór stabilizatora" }) }
            toward(&mut self.relief, open as u8 as f64, 3.0);
        } else {
            toward(&mut self.relief, r, 3.0);
        }
        if self.turbine_on && !self.generator && self.time > 3.0 && self.speed > 0.95 {
            self.stop_turbine("Turbina bez generatora rozpędza się: odcięta");
        }
        if self.turbine_on && self.scram.is_some() && k.primary.is_some() {
            self.stop_turbine("SCRAM odcina turbinę");
        }
        if self.grid && self.scram.is_some() && self.electric < 0.01 * k.rated {
            self.stop_turbine("Brakuje pary: turbina odcięta");
        }
        if self.turbine_on && wants(self, Act::StopTurbine) > 0.0 {
            let vacuum = self.rules.iter().zip(&self.acts).any(|(r, a)| *a > 0.0 && r.act == Act::StopTurbine && r.sensor == Sensor::Vacuum && r.above);
            self.stop_turbine(if vacuum { "Utrata próżni: turbina odcięta" } else { "Reguła automatu odcina turbinę" });
        }
        // Zasilanie w wode z trzech wielkosci: para, woda, poziom.
        let level = self.gauge();
        let e = (k.level - level) * 13.5 / k.level;
        // Regulator poziomu nastraja sie do reaktora: przy o wiele za duzej turbinie nie moze lac wody wiele razy za ostro.
        let gain = k.steam.min(0.8 * k.rated);
        self.fbias = (self.fbias + e * 0.0028 * gain * dt).clamp(-0.19 * gain, 0.19 * gain);
        let goal = if self.feed_on && k.turbine { (self.steam + 0.424 * gain * e + self.fbias).clamp(0.0, 1.3 * k.steam * feed) } else { 0.0 };
        let goal = if level > 1.067 * k.level { 0.0 } else { goal };
        self.feed += (goal - self.feed) * dt / if self.feed_on { 2.5 } else { 18.0 };
        if self.scram.is_some() && !self.bath.jammed {
            // Kazdy pret leci od miejsca, w ktorym stal.
            for d in &mut self.core.depth { toward(d, 1.0, 1.0 / k.scram) }
            self.rods = self.rods.max(self.core.depth.iter().sum::<f64>() / self.core.nx as f64);
            if self.rods > 0.9999 { self.rods = 1.0 }
        }
        self.chemistry(dt);
        self.steep(dt);
        toward(&mut self.closed, if self.isolate && self.main_valve { 1.0 } else { 0.0 }, 0.25);
        if !self.guarded() {
            return;
        }
        // Za duzy przeplyw pary: automat zamyka zawor na rurze parowej.
        if self.main_valve && !self.isolate && wants(self, Act::Isolate) > 0.0 {
            self.isolate = true;
            self.log("Automat zamyka zawór na rurze parowej");
        }
        // Najpierw prety: maja kilka sekund, zeby wpasc.
        if k.heavy && !self.bath.open && wants(self, Act::Dump) > 0.0 && self.scram.is_none_or(|s| self.time - s.1 > heavy::WAIT) { self.dump() }
        let cold = self.starting;
        for n in 0..self.rules.len() {
            let r = self.rules[n];
            if r.act != Act::Scram || self.acts[n] == 0.0 { continue }
            // Zimny reaktor ma niskie cisnienie, wiec w czasie rozruchu ta blokada jest zdjeta.
            if cold && r.sensor == Sensor::Primary && !r.above { continue }
            self.trip(match (r.sensor, r.above) {
                (Sensor::Pressure | Sensor::Primary, true) => Trip::Pressure,
                (Sensor::Pressure | Sensor::Primary, false) => Trip::PressureLow,
                (Sensor::Level, false) if k.primary.is_none() => Trip::LevelLow,
                (Sensor::Level, true) if k.primary.is_none() => Trip::LevelHigh,
                (Sensor::Flux, true) => Trip::Flux,
                (Sensor::Containment, true) => Trip::Containment,
                (Sensor::Shut, true) => Trip::Isolation,
                _ => Trip::Rule,
            });
        }
        // Automat sam pilnuje tempa, a operator moze je przegapic.
        if !self.auto && self.racing > RACING && self.neutrons > 1.0e-7 { self.trip(Trip::Period) }
        if !self.auto || self.scram.is_some() || k.magic || self.bath.jammed {
            return;
        }
        let mut goal = self.target;
        if k.turbine && !self.grid {
            if self.streets.is_empty() { goal = goal.min(0.6) }
            if self.starting { goal = goal.min(if p < 0.97 * k.pressure && !self.turbine_on { self.gentle() } else if self.bypass_stuck || !self.bypass_auto && self.bypass_set < 0.05 {
                // Bez obejscia nadmiar pary nie ma dokad isc, wiec moc pilnuje cisnienia.
                (0.05 * (1.0 + (0.985 * k.pressure - p) / (0.05 * k.pressure))).clamp(1.0e-4, 0.05)
            } else {
                0.12
            }) }
        }
        // Bez helu albo bez moderatora nie ma co podnosic mocy.
        if k.gas.is_some() && (!self.recirc_on || self.bed.fill < 0.5) || self.drained() {
            if self.drained() && self.rods < 1.0 && self.scram.is_none() { self.murmur("Mało moderatora: automat wsuwa pręty") }
            self.bed.back |= k.gas.is_some() && !self.starting;
            self.demand = 0.0;
            toward(&mut self.rods, 1.0, 1.0 / 200.0);
            return;
        }
        if k.banks { self.even(dt) }
        // Woda w PWR kurczy sie przy stygnieciu, wiec moc schodzi najwyzej o 6% na minute.
        let floor = if k.primary.is_some() && self.grid { self.demand - dt / if k.ship { 300.0 } else { 1000.0 } } else { 0.0 };
        if self.bed.back && !self.bed.quiet() && self.demand >= goal && self.power() > 0.9 * goal * k.rated { self.bed.back = false }
        // Po postoju dmuchawy: od razu do 20%, a potem o 10% na 10 minut.
        let slow = self.bed.back && self.demand >= 0.2;
        self.demand = goal.max(floor).min(self.demand + dt / if slow { 6000.0 } else if k.ship { 400.0 } else if k.primary.is_some() { 900.0 } else { 200.0 });
        let goal = self.demand;
        let part = self.power() / k.rated;
        let least = self.reserve();
        let out = if self.rods > least { least } else { self.rods };
        // Tyle reaktywnosci oznacza podwajanie mocy mniej wiecej co minute; wiecej automat nie dopuszcza.
        let cap = 0.0010;
        if part.max(goal) < 0.15 {
            // Mala moc: liczy sie wzgledna roznica, bo do celu moze brakowac kilku rzedow wielkosci.
            let wish = ((goal / part.max(1.0e-12)).ln() * 0.0010).clamp(-0.002, cap);
            let slope = self.core.slope(self.rods, k.worth, k.banks, k.below).max(0.05 * k.worth);
            let d = self.rho - wish;
            if d.abs() > 2.0e-5 {
                toward(&mut self.rods, if d > 0.0 { 1.0 } else { out }, (d.abs() / slope * 0.5).min(if d > 0.0 { 1.0 / 60.0 } else { 1.0 / 300.0 }));
            }
        } else {
            // Prety jada za moca, najwyzej 1/60 skoku na sekunde. Przeplyw robi to za nie, poki ma zapas.
            let e = part - goal;
            let mut idle = false;
            if self.by_stream() {
                toward(&mut self.stream, if e > 0.0 { SLOWEST } else { 1.0 }, (e.abs() * 0.1).min(1.0 / 120.0));
                idle = if e > 0.0 { self.stream > SLOWEST } else { self.stream < 1.0 };
            }
            if idle {
            } else if e > 0.004 || (e < -0.004 && self.rho < cap) {
                toward(&mut self.rods, if e > 0.0 { 1.0 } else { out }, (e.abs() * 0.12).min(if k.primary.is_some() { 1.0 / 400.0 } else { 1.0 / 60.0 }));
            }
        }
        if !self.starved && self.rods <= least + 1.0e-3 && self.boron < 20.0 && self.xenon > 1.05 && self.rho < 0.0 && part < 0.8 * goal {
            self.starved = true;
            self.log("Zabrakło prętów do wyciągnięcia: ksenon dusi reaktor");
        } else if self.starved && (self.rods > least + 0.03 || part > 0.85 * goal) {
            self.starved = false;
        }
    }

    /// Tylko BWR ma pecherze pary, ktore szybsza woda wyplukuje z rdzenia, i prety od dolu.
    pub fn streams(&self) -> bool {
        self.spec.below && self.spec.primary.is_none()
    }
    /// Czy przeplyw prowadzi teraz moc.
    pub fn by_stream(&self) -> bool {
        self.by_flow && self.streams() && self.auto && self.grid && self.recirc_on && self.scram.is_none() && !self.starting
    }
    /// Czy zabezpieczenia dzialaja: razem z automatem albo same.
    pub fn guarded(&self) -> bool {
        self.auto || self.guard
    }
    /// Czemu zabezpieczenia nie pozwalaja teraz wyciagac pretow. Taka blokade maja prawdziwe BWR: dziala, zanim potrzebny bedzie SCRAM.
    pub fn block(&self) -> Option<&'static str> {
        if !self.guarded() || self.scram.is_some() { return None }
        if self.spec.engine.is_some() { return self.drum_block() }
        if self.racing > HASTE && self.neutrons > 1.0e-8 { return Some("Blokada zatrzymuje pręty: moc rośnie za szybko") }
        (self.neutrons > 1.08).then_some("Blokada zatrzymuje pręty: moc jest już za duża")
    }
    /// Operator przesuwa prety w strone `goal`. Wyciaga sie je grupami, wiec przy malej mocy tempo zalezy od tego, ile kazdy
    /// kawalek dodaje reaktywnosci: w zimnym BWR dwa procent drogi wystarczy, zeby reakcja ruszyla.
    pub fn haul(&mut self, goal: f64) {
        if self.spec.engine.is_some() { return self.twist(goal) }
        let k = self.spec;
        let d = goal - self.rods;
        if d >= 0.0 { return self.rods += d.min(0.05 * DT) }
        if let Some(why) = self.block() { return self.murmur(why) }
        // W malym reaktorze basenowym pretow jest kilka, wiec idzie to szybciej.
        let most = if k.open { 0.002 } else { 0.0004 };
        let pace = if self.neutrons < 0.15 { (most / self.core.slope(self.rods, k.worth, k.banks, k.below).max(0.05 * k.worth)).min(1.0 / 60.0) } else { 1.0 / 60.0 };
        self.rods += d.max(-pace * DT);
    }

    /// Lokalne regulatory: prety sterujace pilnuja, zeby moc nie uciekla na jedna strone rdzenia.
    fn even(&mut self, dt: f64) {
        if self.neutrons < 0.05 { return }
        let c = &mut self.core;
        let nx = c.nx;
        let now = c.shares();
        let mut sum = 0.0;
        for x in (1..nx).step_by(3) {
            let e = (now[x - 1] + now[x] + now[x + 1]) / (c.share[x - 1] + c.share[x] + c.share[x + 1]) - 1.0;
            c.trim[x] = (c.trim[x] + (e * 0.004).clamp(-0.001, 0.001) * dt).clamp(-0.3, 0.3);
            sum += c.trim[x];
        }
        // Razem maja tylko przesuwac moc na boki.
        for x in (1..nx).step_by(3) { c.trim[x] -= sum * 3.0 / nx as f64 }
    }

    /// Prety na glebokosci wynikajacej z ich wspolnego polozenia. W czasie SCRAM kazdy leci sam.
    fn align(&mut self) {
        for x in 0..self.core.nx { self.core.depth[x] = (bank(x, self.rods, self.spec.banks) + self.core.trim[x]).clamp(0.0, 1.0) }
        self.hold_rods();
    }
    /// Przelicza wklad pretow, jezeli cos sie ruszylo.
    fn hold_rods(&mut self) {
        let k = self.spec;
        if self.core.seen.0 != self.core.depth || self.core.seen.1 != self.core.local {
            self.core.held = self.core.rods(k.worth, k.tips, GAP, k.below);
            self.core.seen = (self.core.depth.clone(), self.core.local.clone());
        }
    }

    /// Reaktywnosc kazdej komorki: prety, temperatura paliwa, pecherze, ksenon i brak wody.
    fn local(&self) -> Grid {
        let k = self.spec;
        let c = &self.core;
        let (nx, nz) = (c.nx, c.nz);
        let mut g = c.held.clone();
        let bare = self.bare();
        let n = g.len();
        let (design, fuel, void, xenon) = (&c.design[..n], &c.fuel[..n], &c.void[..n], &c.xenon[..n]);
        for i in 0..n {
            g[i] += design[i] + c.rich[i / nz] - k.doppler * (fuel[i] - self.fuel0) + k.void_coef * (void[i] - k.void0) - k.xenon[0] * (xenon[i] - 1.0);
        }
        if bare > 0.0 {
            // Bez wody nie ma moderatora, a tam, gdzie paliwo splynelo, nie ma co sie rozszczepiac.
            for i in 0..self.core.flux.len() { g[i] -= k.dry_loss * dryness(i, nz, bare) }
        }
        if k.heavy && self.bath.level < 0.9 {
            for i in 0..n { g[i] -= self.bath.missing(i, nz) }
        }
        if self.slag > 0.0 {
            for i in 0..n { if c.molten[i] { g[i] -= 0.3 } }
        }
        if k.primary.is_some() && k.gas.is_none() {
            // Woda grzeje sie po drodze w gore, wiec u gory hamuje reakcje bardziej.
            let flow = self.flow();
            let per = 1000.0 * nx as f64 / (flow * 5.5);
            for x in 0..nx {
                let all: f64 = c.given[x * nz..(x + 1) * nz].iter().sum();
                let mut sum = -0.5 * all;
                for z in 0..nz {
                    let q = c.given[x * nz + z];
                    g[x * nz + z] += k.water_coef * ((sum + 0.5 * q) * per).clamp(-30.0, 30.0);
                    sum += q;
                }
            }
        }
        g
    }

    /// To, co dziala na caly rdzen tak samo: temperatura wody i bor.
    fn common(&self) -> f64 {
        let k = self.spec;
        let mut r = k.water_coef * (self.water_t() - self.water0);
        if let Some(l) = k.primary { r -= BORON * (self.boron * self.dense() - l.boron) }
        r
    }
    /// Gestosc wody w rdzeniu wzgledem pelnej mocy: rzadsza woda niesie mniej boru.
    fn dense(&self) -> f64 {
        at_t(self.water0).vf / at_t(self.water_t()).vf * (1.0 - self.void)
    }
    fn flow(&self) -> f64 {
        self.spec.core_flow * (self.spec.natural + (1.0 - self.spec.natural) * self.recirc)
    }
    /// Ustalony ksztalt mocy dla obecnego stanu rdzenia.
    fn solve(&mut self) -> f64 {
        let g = self.local();
        self.core.settle(&g)
    }

    /// Sklada rdzen na pelna moc: rozklada paliwo, a potem szuka rownowagi mocy, temperatur, pary i ksenonu.
    fn assemble(&mut self) {
        let k = self.spec;
        let burn = k.xenon[1];
        let tw = self.water_t();
        // Woda zasilajaca z gotowca: na niej nastrojono, jak szybko para ucieka wodzie.
        let usual = if self.feed == k.steam { k.steam } else { k.rated * 1000.0 / (self.vessel.s.sat.hg - at_t(215.6).hf) };
        // Para i ksenon odpychaja moc, wiec do rownowagi idzie sie malymi krokami, inaczej ksztalt skacze tam i z powrotem.
        for n in 0..600 {
            let f = self.core.flux.clone();
            let each = |go: &dyn Fn(f64) -> f64| f.iter().map(|f| go(*f)).collect::<Grid>();
            let part = if n == 0 { 1.0 } else { 0.08 };
            let near = |old: &mut Grid, new: Grid| old.iter_mut().zip(new).for_each(|(o, n)| *o += (n - *o) * part);
            near(&mut self.core.past, f.clone());
            near(&mut self.core.iodine, f.clone());
            near(&mut self.core.xenon, each(&|f| (XENON + burn) * f / (XENON + burn * f)));
            let warm = if k.gas.is_some() { self.rest(&f, k.rated) } else { each(&|f| tw + f * k.rated / k.fuel_ua) };
            near(&mut self.core.fuel, warm);
            near(&mut self.core.given, each(&|f| f * k.rated / f64::from(k.grid[0] as u32 * k.grid[1] as u32)));
            if k.primary.is_none() {
                let mut v = self.bubbles(0.0, usual, 215.6);
                let m = mean(&v);
                self.bias = if m > 1.0e-4 && k.void0 > 0.0 { k.void0 / m } else { 1.0 };
                if self.feed != usual { v = self.bubbles(0.0, self.feed, self.feed_temp) }
                near(&mut self.core.void, v.iter().map(|v| (v * self.bias).min(0.95)).collect());
            }
            if n == 0 {
                // Przy wyjetych pretach moc ma byc rozlozona rowno.
                self.core.depth.fill(0.0);
                self.hold_rods();
                let g = self.local();
                self.core.plan(&g);
                self.align();
            }
            let g = self.local();
            for _ in 0..8 { self.core.sweep(&g); }
        }
        self.core.share = self.core.shares();
        self.settled = mean(&self.core.xenon);
        self.critical = -self.solve();
    }

    /// Udzial pary na kazdym pietrze. Woda plynie z dolu i po drodze zbiera cieplo.
    fn bubbles(&self, squeeze: f64, feed: f64, feed_temp: f64) -> Grid {
        let k = self.spec;
        let v = self.vessel.s;
        let core = self.flow();
        let hin = ((core - feed).max(0.0) * v.sat.hf + feed * at_t(feed_temp).hf) / core.max(feed);
        let hin = if k.open { at_t(v.t).hf } else { hin };
        // Slup wody nad rdzeniem podnosi temperature wrzenia; liczy sie to tylko przy niskim cisnieniu.
        let deep = at_p(v.p + 0.098 * (k.level - 0.5 * (k.core[0] + k.core[1]))).hf - v.sat.hf;
        let less = v.sat.hf - hin + deep;
        let (nx, nz) = (self.core.nx, self.core.nz);
        let (per, turn) = (1000.0 * nx as f64 / core, v.sat.vf / v.sat.vg * 2.2);
        let latent = v.sat.hg - v.sat.hf;
        let mut out = vec![0.0; nx * nz];
        for x in 0..nx {
            let mut h = -less;
            for z in 0..nz {
                let q = self.core.given[x * nz + z] * per;
                let part = (z as f64 + 0.5) / nz as f64;
                let s = ((h + 0.5 * q - 4.0 * squeeze * part) / latent).clamp(0.0, 0.9);
                h += q;
                // Para plynie 2,2 raza szybciej od wody.
                out[x * nz + z] = s / (s + (1.0 - s) * turn);
            }
        }
        out
    }

    /// Wszystkie prety wylatuja naraz, tak jak przy podnoszeniu pokrywy reaktora na K-431.
    pub fn eject_all(&mut self) {
        for _ in 0..4 { self.eject(0.005) }
    }
    /// Wyrywa pret z jednej kolumny. Ta kolumna dostaje tyle reaktywnosci, zeby caly rdzen zyskal `more`.
    pub fn eject(&mut self, more: f64) {
        // Najblizej srodka, a gdy tam preta juz nie ma, to dalej.
        let (nx, nz) = (self.core.nx, self.core.nz);
        let away = |x: usize| (x as f64 - 0.5 * nx as f64).abs();
        let x = (1..nx).step_by(3).min_by(|&a, &b| (self.core.local[a] > 0.0, away(a)).partial_cmp(&(self.core.local[b] > 0.0, away(b))).unwrap()).unwrap();
        let g = self.local();
        let try_ = |up: f64| {
            let mut c = self.core.clone();
            let mut g = g.clone();
            for z in 0..nz { g[x * nz + z] += up }
            c.settle(&g)
        };
        let from = try_(0.0);
        let (mut a, mut b) = (0.0, 20.0 * more);
        for _ in 0..16 {
            let m = 0.5 * (a + b);
            if try_(m) - from < more { a = m } else { b = m }
        }
        self.core.local[x] += b;
        self.core.pulled = Some(x);
        self.hold_rods();
        self.log("Pręt wyrwany z rdzenia");
    }

    pub(crate) fn water_mass(&self) -> f64 {
        if self.spec.gas.is_some() { return self.helium().max(1.0) }
        let c = &self.primary;
        if c.boiling { c.all.m * (1.0 - c.all.s.x) } else { c.loop_.m + c.cushion.m }.max(1000.0 * self.spec.primary.map_or(1.0, |l| l.scale))
    }
    fn dissolve(&mut self, ppm: f64) {
        self.boron = ppm;
        self.boron_set = ppm;
        self.boric = ppm * 1.0e-6 * self.water_mass();
    }

    /// Bor w obiegu pierwotnym: automat poprawia nim to, czego nie powinny robic prety.
    fn chemistry(&mut self, dt: f64) {
        let Some(l) = self.spec.primary else { return };
        if self.spec.gas.is_some() { return }
        self.boron = self.boric / self.water_mass() * 1.0e6;
        // Wiecej sie nie rozpusci.
        self.boron = self.boron.min(40_000.0);
        if self.auto && self.boron_auto {
            let c = self.boron;
            self.boron_set = if l.boron == 0.0 {
                // Bez boru: po wtrysku awaryjnym automat go wyplukuje, gdy reaktor znow pracuje.
                if self.scram.is_some() { c } else { 0.0 }
            } else if self.scram.is_some() {
                // Po wylaczeniu ksenon kiedys zniknie, wiec potrzebny jest zapas.
                if self.rho > -0.02 { c + 50.0 } else { c }
            } else if self.rods < 0.10 && self.rho < 0.0005 && self.demand > 0.0 {
                (c - 30.0).max(0.0)
            } else if self.rods > 0.22 && self.rho > -0.002 {
                c + 30.0
            } else {
                c
            };
        }
        self.boric += 12.0 * l.volume / 290.0 * self.flaw.acid * ACID * 1.0e-6 * dt;
        if self.primary.boiling { return }
        // Wymiana wody jest powolna: 12 kg/s na caly obieg.
        let w = 12.0 * l.volume / 290.0;
        let e = self.boron_set - self.boron;
        let rate = w * (e / 3.0).clamp(-1.0, 1.0);
        self.boric += if e > 0.0 { rate * (ACID - self.boron) } else { rate * self.boron } * 1.0e-6 * dt;
    }

    fn neutronics(&mut self, dt: f64) {
        let k = self.spec;
        if self.scram.is_none() { self.align() } else { self.hold_rods() }
        let g = self.local();
        for _ in 1..k.sweeps { self.core.sweep(&g); }
        self.rho = self.core.sweep(&g) + self.critical + self.extra + self.common();
        let w = (self.rho - B) / k.life;
        let src: f64 = (0..6).map(|i| LAMBDA[i] * self.groups[i]).sum::<f64>() + 1.0e-6;
        let g = (w * dt).min(60.0).exp();
        let was = self.neutrons;
        self.neutrons = (self.neutrons * g + if w.abs() > 1e-9 { src * (g - 1.0) / w } else { src * dt }).min(1.0e6);
        self.racing += ((self.neutrons / was).ln() / dt - self.racing) * dt / 0.5;
        for i in 0..6 {
            self.groups[i] += (BETA[i] / k.life * self.neutrons - LAMBDA[i] * self.groups[i]) * dt;
        }
        for (d, c) in self.decay.iter_mut().zip(k.after()) {
            *d += (c[0] * self.neutrons.min(3.0) - *d) * c[1] * dt;
        }
    }

    /// Magiczne zrodlo ciepla. Zwraca, ile dostala woda [MW].
    fn heater(&mut self, dt: f64) -> f64 {
        let k = self.spec;
        // Suche zrodlo oddaje cieplo tylko powietrzu i parze.
        let q = (k.fuel_ua * (1.0 - 0.98 * self.bare()) * (self.fuel - self.water_t())).max(0.0);
        if self.by_power || self.scram.is_some() {
            let own = if self.scram.is_some() { 0.0 } else { self.target * k.rated };
            self.fuel = (self.fuel + (own - q) * dt / k.fuel_c).min(3000.0);
        } else {
            self.fuel += (self.heat_set - self.fuel) * dt / 2.0;
        }
        self.neutrons = q / k.rated;
        self.dry = self.fuel;
        q
    }

    /// Przelacza zrodlo miedzy nastawianiem mocy i temperatury, bez skoku.
    pub fn dial(&mut self, by_power: bool) {
        if by_power == self.by_power { return }
        self.by_power = by_power;
        if by_power { self.target = (self.neutrons * 20.0).round().clamp(0.0, 30.0) / 20.0 } else { self.heat_set = self.fuel.round() }
    }

    /// Kran: pelny czajnik w kilkanascie sekund. Nadmiar przelewa sie przez brzeg.
    fn pour(&mut self, dt: f64) {
        let full = self.spec.level * self.spec.area * 998.0;
        self.vessel.add(full / 15.0, CP * 15.0, dt);
        let over = self.vessel.m - 1.12 * full;
        if over > 0.0 { self.vessel.add(-over, self.vessel.u / self.vessel.m, 1.0) }
    }

    /// Paliwo oddaje cieplo wodzie; odsloniete tylko troche, parze. Zwraca, ile dostala woda [MW].
    fn fuel_heat(&mut self, dt: f64) -> f64 {
        let k = self.spec;
        if k.gas.is_some() { return self.pebbles(dt) }
        let tw = self.water_t();
        let bare = self.bare();
        let nz = self.core.nz;
        let n = 1.0 / self.core.flux.len() as f64;
        let fresh = self.neutrons * (1.0 - k.after().iter().map(|d| d[0]).sum::<f64>());
        let decay = self.decay.iter().sum::<f64>();
        // Maly rdzen okretu ma mniej koszulek, wiec i para zabiera mu mniej ciepla.
        let (ua, cap, steam) = (k.fuel_ua * n, k.fuel_c * n, 0.02 * n * if k.ship { S } else { 1.0 });
        let size = self.bulk();
        let sea = if self.fallen || self.ruptured || self.shattered { self.flood } else { 0.0 };
        self.bath.heat = 0.0;
        let c = &mut self.core;
        if bare == 0.0 && !self.hot_spots && self.slag == 0.0 {
            // Zwykla praca: caly rdzen pod woda i nic nie jest przegrzane.
            let m = c.flux.len();
            let (flux, past, fuel, given) = (&c.flux[..m], &c.past[..m], &mut c.fuel[..m], &mut c.given[..m]);
            let (a, b, per) = (k.rated * n * fresh, k.rated * n * decay, dt / cap);
            for i in 0..m {
                given[i] = ua * (fuel[i] - tw);
                fuel[i] += (a * flux[i] + b * past[i] - given[i]) * per;
            }
            self.fuel = mean(&c.fuel);
            self.dry += (tw - self.dry) * dt * 0.05;
            return mean(&c.given) * m as f64;
        }
        let (mut heat, mut hot, mut burnt) = (0.0, f64::MIN, 0.0);
        // Paliwo rozpryskane wyskokiem mocy liczy `fate`; tu topi sie powoli i splywa na dno.
        let slow = !self.shattered || self.slag > 0.0;
        let (mut fell, mut fell_t, mut fell_metal) = (0.0, 0.0, 0.0);
        for i in 0..c.flux.len() {
            if slow && c.molten[i] {
                (c.given[i], c.fuel[i], c.scorched[i]) = (0.0, self.slag_t, false);
                continue;
            }
            let q = k.rated * n * (fresh * c.flux[i] + decay * c.past[i]);
            let dry = dryness(i, nz, bare);
            let over = c.fuel[i] - tw;
            c.given[i] = ua * (1.0 - dry) * if c.scorched[i] { 0.03 } else { 1.0 } * over;
            let mut cool = steam * dry * over;
            heat += c.given[i] + cool;
            // We wraku morze dochodzi do odslonietych pretow przez dziure w zbiorniku i zabiera cieplo na zewnatrz.
            if sea > 0.0 { cool += 0.03 * ua * dry * sea * (c.fuel[i] - SEA) }
            if k.heavy && dry > 0.0 {
                let q = n * dry * self.bath.sink(size, c.fuel[i], i, nz);
                self.bath.heat += q;
                cool += q;
            }
            let mut own = 0.0;
            if dry > 0.5 {
                hot = hot.max(c.fuel[i]);
                if c.fuel[i] > 900.0 {
                    c.scorched[i] = true;
                    if c.oxidized[i] < 1.0 && k.zirc > 0.0 {
                        let rate = (6600.0 * (-27000.0 / (c.fuel[i] + 273.15)).exp()).min(0.004) * dt * k.clad.rate();
                        c.oxidized[i] += rate;
                        burnt += rate * n;
                        own = rate * n * k.zirc * k.clad.heat();
                    }
                }
            }
            // Woda na rozpalonych koszulkach: pekaja, odslaniaja swiezy metal i dostaja mnostwo pary.
            if dry <= 0.5 && c.scorched[i] && c.fuel[i] > 1000.0 && c.oxidized[i] < 1.0 && k.zirc > 0.0 {
                let rate = QUENCH * (6600.0 * (-27000.0 / (c.fuel[i] + 273.15)).exp()).min(0.004) * dt * k.clad.rate();
                c.oxidized[i] += rate;
                burnt += rate * n;
                own += rate * n * k.zirc * k.clad.heat();
            }
            if c.scorched[i] {
                hot = hot.max(c.fuel[i]);
                if c.fuel[i] > k.melt {
                    c.molten[i] = true;
                    if slow {
                        fell += n;
                        fell_t += n * c.fuel[i];
                        fell_metal += n * (1.0 - c.oxidized[i]).max(0.0);
                    }
                }
                if c.fuel[i] < 600.0 { c.scorched[i] = false }
            }
            c.fuel[i] += ((q - c.given[i] - cool) * dt + own) / cap;
            if dry > 0.0 { c.fuel[i] = c.fuel[i].min(3000.0) }
        }
        if fell > 0.0 {
            self.slag_t = (self.slag * self.slag_t + fell_t) / (self.slag + fell);
            self.slag += fell;
            self.slag_metal += fell_metal;
        }
        self.hot_spots = c.scorched.contains(&true);
        self.hydrogen += burnt * k.zirc * 0.0439;
        self.oxidized += burnt;
        self.fuel = mean(&c.fuel);
        heat += self.corium(tw, dt);
        if self.slag > 0.0 && self.slag_t > 600.0 { hot = hot.max(self.slag_t) }
        if hot > 0.0 { self.dry = hot } else { self.dry += (tw - self.dry) * dt * 0.05 }
        heat
    }

    /// Stopiony rdzen na dnie: grzeje sie cieplem powylaczeniowym, gotuje wode, przetapia stal, a potem wgryza sie w beton.
    /// Zwraca cieplo oddane wodzie w reaktorze [MW].
    fn corium(&mut self, tw: f64, dt: f64) -> f64 {
        if self.slag == 0.0 { return 0.0 }
        let k = self.spec;
        let decay = self.decay.iter().sum::<f64>() * k.rated * self.slag;
        let size = (self.slag / 0.15).min(1.0);
        let inside = !self.fallen;
        // Na ile stop jest pod woda.
        let wet = if !inside {
            if k.contained { self.pit() } else { (self.puddle / (2.0 * k.area * 1000.0)).min(1.0) }
        } else if let Some(l) = k.primary {
            ((self.primary.water - 0.1 * l.bare[1]) / (0.3 * l.bare[1])).clamp(0.0, 1.0).max(if k.heavy { (self.bath.level / 0.1).min(1.0) } else { 0.0 })
        } else {
            (self.level() / (0.25 * k.core[0])).clamp(0.0, 1.0)
        };
        // Peknietym zbiornikiem morze dochodzi takze do srodka.
        let wet = if self.ruptured || self.fallen { wet.max(self.flood) } else { wet };
        let sink = if inside { tw } else { self.pool };
        // Skorupa na wierzchu slabo przewodzi, wiec nawet pod woda stygnie godzinami.
        let thin = if inside { 1.0 } else { self.catch(dt) };
        let mut q = k.fuel_ua * self.slag * (self.slag_t - sink) * (0.0004 + 0.008 * wet * thin);
        let mut own = 0.0;
        if wet > self.slag_wet {
            // Pierwsze zetkniecie z woda: czesc stopu rozpryskuje sie na krople, oddaje cieplo naraz i sie utlenia.
            let new = wet - self.slag_wet;
            self.slag_wet = wet;
            if self.slag_t > 1200.0 {
                q += 0.15 * new * k.fuel_c * self.slag * (self.slag_t - sink) / dt;
                let burnt = 0.2 * new * self.slag_metal;
                self.slag_metal -= burnt;
                self.oxidized += burnt;
                self.hydrogen += burnt * k.zirc * 0.0439;
            }
        }
        let steam = if inside { wet.max(0.3 * (1.0 - self.bare())) } else { wet };
        if steam > 0.0 && self.slag_t > 1200.0 && self.slag_metal > 0.0 && k.zirc > 0.0 {
            let burnt = (self.slag_metal * steam * dt / 900.0).min(self.slag_metal);
            self.slag_metal -= burnt;
            self.oxidized += burnt;
            self.hydrogen += burnt * k.zirc * 0.0439;
            own = burnt * k.zirc * k.clad.heat();
        }
        self.slag_t = (self.slag_t + ((decay - q) * dt + own) / (k.fuel_c * self.slag)).clamp(20.0, 3000.0);
        if inside {
            // Dopoki na dnie jest woda, stal sie trzyma, tak jak w Three Mile Island.
            self.wall -= ((self.slag_t - 1500.0) / 1300.0).max(0.0) * (1.0 - 0.98 * wet) * size * dt / 1500.0;
            if self.wall <= 0.0 {
                self.wall = 0.0;
                self.fallen = true;
                self.hole = Some(Break::Drain(0.0015 * k.area, 0.0));
                self.outside = false;
                self.turbine_on = false;
                self.slag_wet = 0.0;
                self.log("Stopiony rdzeń przetapia dno zbiornika");
                // Stop wpada do wody pod reaktorem: gwaltowna para.
                if k.contained {
                    let wet = self.pit();
                    self.containment += 1.2 * size * wet / k.house;
                    self.log(if wet > 0.2 { "Stopione paliwo wpada do wody: wybuch pary" } else { "Stopione paliwo spada na suchy beton" });
                }
            }
            return q;
        }
        if k.contained { self.pool += q * 1000.0 / (self.heft() * CP) * dt }
        // Beton topi sie od ok. 1300 C i oddaje wode, z ktorej metal robi wodor.
        let bite = ((self.slag_t - 1300.0) / 1200.0).max(0.0) * size * 0.6 / 3600.0 * dt;
        if k.ship {
            // Pod reaktorem okretu nie ma betonu, tylko stal, a za nia zimne morze. Stop przepala ja i gasnie w wodzie.
            if bite > 0.0 && self.eaten == 0.0 && self.holed == 0.0 { self.log("Stopiony rdzeń przetapia kadłub") }
            // Stal przewodzi cieplo i topi sie szybciej, niz kruszy sie beton.
            if self.holed == 0.0 { self.eaten += 4.0 * bite }
            if self.eaten >= SHELL && self.holed == 0.0 { self.founder() }
            return 0.0;
        }
        if self.kitted(Extra::Dish) { return 0.0 }
        if bite > 0.0 && self.eaten == 0.0 { self.log("Stopiony rdzeń wgryza się w beton") }
        if self.eaten < 3.0 && self.eaten + bite >= 3.0 { self.log("Stopiony rdzeń przebija fundament") }
        self.eaten += bite;
        self.hydrogen += bite * self.slag * 0.004 * k.zirc;
        0.0
    }

    /// Jak bardzo moc odeszla od zwyklego rozkladu miedzy kolumnami.
    pub fn tilt(&self) -> f64 {
        let now = self.core.shares();
        (0..now.len()).map(|x| (now[x] / self.core.share[x] - 1.0).abs()).fold(0.0, f64::max)
    }
    /// Reaktywnosc zabrana przez bor.
    pub fn absorbed(&self) -> f64 {
        BORON * self.boron * self.dense()
    }

    /// Stopiona czesc rdzenia.
    pub fn melted(&self) -> f64 {
        if self.spec.engine.is_some() { return self.rocket.slag }
        self.core.molten.iter().filter(|m| **m).count() as f64 / self.core.molten.len() as f64
    }

    fn flows(&mut self, dt: f64) {
        let k = self.spec;
        let (v, c) = (self.vessel.s, self.condenser.s);
        let heat = if k.magic { self.heater(dt) } else { self.fuel_heat(dt) };
        if k.magic {
            self.vessel.u += heat * 1000.0 * dt;
            let boils = v.p > 1.02 || v.t > 99.0;
            let goal = if k.open { 0.5 } else { k.void0 } * if boils { (heat / k.rated).clamp(0.0, 1.6) } else { 0.0 };
            self.void += (goal - self.void) * dt / k.lag().max(0.5);
        } else if k.primary.is_none() {
            self.vessel.u += heat * 1000.0 * dt;
            // --- udzial pecherzy w rdzeniu ---
            let squeeze = (v.sat.hf - self.hf) / dt;
            self.hf = v.sat.hf;
            let a = self.bubbles(squeeze, self.feed, self.feed_temp);
            let (bias, part) = (self.bias, dt / k.lag());
            for (v, a) in self.core.void.iter_mut().zip(&a) { *v += ((a * bias).min(0.95) - *v) * part }
            self.void = mean(&self.core.void);
        } else {
            self.void = self.primary.void;
            self.core.void.fill(self.void);
        }

        // --- para: turbina, obejscie, zawory bezpieczenstwa, dziura ---
        let drive = (v.p - c.p).max(0.0) / (k.pressure - 0.117);
        let pass = 1.0 - self.closed;
        let turbine = k.steam * self.valve * drive * pass;
        let past = self.cut.map(|c| if c { pass } else { 1.0 });
        let bypass = 0.75 * k.steam * self.bypass * drive * past[0];
        let relief = if k.primary.is_some() { 0.0 } else { 1.1 * k.steam * self.relief * v.p / (1.146 * k.pressure) * past[1] };
        self.steam = turbine + bypass;
        let hs = v.sat.hg + self.superheat();
        self.around = bypass;
        let held = if self.guards { pass } else { 1.0 } * match self.snapped { Some(true) if !self.bleed => 0.0, _ => 1.0 };
        // Rura parowa urywa sie za izolacja dopiero, gdy ktos ja zamknie: dziura bierze pare z gory zbiornika.
        let mut drain = 0.0;
        let (steam_hole, water_hole) = match self.hole {
            Some(Break::Steam(a)) => (a * 145.0 * v.p * held, 0.0),
            Some(Break::Water(a)) if self.level() > if k.below { 0.70 } else { 0.45 } * k.level => (0.0, a * 470.0 * v.p),
            Some(Break::Water(a)) => (a * 145.0 * v.p, 0.0),
            // Dziura w dnie: wode wypycha jej ciezar i cisnienie, a potem ucieka para.
            Some(Break::Drain(a, h)) => {
                let (high, push) = ((self.level() - h).max(0.0), if k.open { 0.0 } else { (v.p - self.containment).max(0.0) });
                let water = a * 1000.0 * (2.0 * (G * high + if high > 0.0 { 100.0 * push } else { 0.0 })).sqrt() * (high / 0.2).min(1.0);
                drain = water;
                (if k.open { 0.0 } else { a * 145.0 * v.p * (1.0 - high / 0.2).max(0.0) }, 0.0)
            }
            Some(Break::Loop(_)) | None => (0.0, 0.0),
        };
        let out = if k.open { 1.0 } else { (v.p - self.containment).max(0.0) / v.p.max(1.0) };
        let (steam_hole, water_hole) = (steam_hole * out, water_hole * out + drain);
        self.leak = steam_hole + water_hole;
        self.vessel.add(-(turbine + bypass + relief + self.vent + steam_hole), hs, dt);
        self.vessel.add(-water_hole, if k.open { at_t(v.t).hf } else { v.sat.hf }, dt);

        // --- turbina i podgrzewanie wody ---
        let load = turbine / k.steam;
        let hc = c.sat.hf;
        // Podgrzewacze biora pare z upustow: bez pary stygna.
        let rise = 166.6 * load.max(0.0).sqrt() * (k.steam / self.feed.max(0.5 * k.steam)).min(1.0);
        // Podgrzewacze grzeja do temperatury pary z upustow, wiec w upal, gdy skropliny sa cieplejsze, dokladaja mniej.
        let plain = (c.t - (self.outdoor - MILD).max(0.0) + rise).min(225.0);
        let (mut duty, mut gain) = (0.0, 0.0);
        let line = regen::Expansion { p: v.p, back: self.back(), extra: hs - v.sat.hg };
        if k.heater > 0.0 {
            // Zalane rurki grzeja juz tylko od wody, wiec prawie nic nie daja.
            let (hot, goal) = Spec { heater: k.heater * self.wet.free(), ..k }.regen(plain, c.t, if self.bleed && self.snapped.is_none() { load } else { 0.0 }, self.feed / k.steam, line);
            let (r, part) = (&mut self.regen, dt / 25.0);
            for (a, b) in [(&mut r.before, goal.before), (&mut r.plain, goal.plain), (&mut r.gain, goal.gain), (&mut r.bled, goal.bled)] { *a += (b - *a) * part }
            r.tap = goal.tap;
            self.feed_temp += (hot - self.feed_temp) * part;
            gain = r.gain * self.feed.min(turbine) / 1000.0;
            duty = (self.feed * (at_t(r.plain).hf - hc).max(0.0) / 1000.0).min(turbine * 1.1);
        } else {
            self.feed_temp += (plain - self.feed_temp) * dt / 25.0;
        }
        let whole = (self.feed * (at_t(self.feed_temp).hf - hc).max(0.0) / 1000.0).min(turbine * 1.1);
        if k.heater <= 0.0 { duty = whole }
        let work = (k.work(turbine, duty, v.p, self.back(), hs - v.sat.hg) + gain) * self.drench(turbine, line, dt);
        // Para, ktora jest juz za zaworami, pcha wal jeszcze przez chwile.
        self.push += (work - self.push) * dt / 0.4;
        let duty = whole;
        // Dmuchawa helu bierze prad z tego samego generatora, a w wysokim zlozu to juz duza czesc.
        self.electric = if self.grid && self.generator { (work - self.blowing()).max(0.0) } else { self.burden() };
        if k.ship {
            // Para dzieli sie miedzy dwie turbiny: mala bierze tyle, ile trzeba na prad, a reszta kreci sruba.
            self.electric = self.electric.min(HOUSE * k.rated);
            self.thrust = if self.grid { (work - self.electric).max(0.0) } else { 0.0 };
        }
        let hout = if turbine > 1.0 { hs - (work + duty) * 1000.0 / turbine } else { hc };
        self.condenser.add(turbine, hout, dt);
        self.condenser.add(bypass, hs, dt);
        self.condenser.add(-self.feed, hc, dt);
        self.vessel.add(self.feed, hc + duty * 1000.0 / self.feed.max(1.0), dt);

        // --- grzejaca sie woda puchnie: nadmiar idzie upustem do skraplacza ---
        let high = self.level() / k.level - 1.005;
        if k.turbine && self.starting && high > 0.0 {
            let w = 0.05 * k.steam * (high / 0.02).min(1.0);
            self.vessel.add(-w, v.sat.hf, dt);
            self.condenser.add(w, v.sat.hf, dt);
        }

        // --- skraplacz, rurki, chlodnia ---
        let flow = k.coolant * self.cooling.max(0.01);
        // Bez pompy w obiegu basenu goraca woda nie dochodzi do wymiennika.
        let near = if k.open { 0.01 + 0.99 * self.circling.powf(0.6) } else { 1.0 };
        let [film, draft] = k.washed(self.cooling, self.share(Circle::Cool));
        let film = film * near;
        let hot = if k.turbine { c.t } else { v.t };
        let q = film * (hot - self.coil);
        if k.turbine { self.condenser.u -= q * 1000.0 * dt } else { self.vessel.u -= q * 1000.0 * dt }
        let inlet = self.basin;
        let outlet = self.outlet();
        let carried = flow * CP * (outlet - inlet) / 1000.0;
        self.coil += (q - carried) * 1000.0 / (10.1 * k.coolant * CP) * dt;
        self.rejected = flow * CP * draft * (outlet - self.outdoor).max(0.0) / 1000.0;
        self.basin += (carried - self.rejected) * 1000.0 / (k.basin * CP) * dt;
        // Morze jest tak wielkie, ze sie nie nagrzeje.
        if k.sea { (self.rejected, self.basin) = (carried, SEA) }
        // Tysiace ton rozpedzaja sie i hamuja okolo minuty.
        if k.ship { self.knots += (self.pace() - self.knots) * dt / 45.0 }
        // Przelamany kadlub stawia wodzie plaska sciane, wiec opor (rosnie z kwadratem predkosci) hamuje go kilka razy mocniej.
        if k.ship && self.holed > 0.0 {
            if self.blast > 0.0 || self.exploded { self.knots /= 1.0 + self.knots / KNOTS * dt / 12.0 }
            if self.knots < 0.1 { self.knots = 0.0 }
        }

        // --- obudowa i basen ---
        if self.outside || !k.contained { self.puddle += (water_hole + if k.primary.is_some() && k.gas.is_none() { self.leak - steam_hole - water_hole } else { 0.0 }).max(0.0) * dt }
        let (steam_hole, water_hole) = if self.outside { (0.0, 0.0) } else { (steam_hole, water_hole) };
        let mut caught = relief + steam_hole + water_hole;
        let mut into = relief * v.sat.hg + steam_hole * v.sat.hg + water_hole * v.sat.hf;
        let mut vapour = steam_hole + water_hole * ((v.sat.hf - 440.0) / 2250.0).max(0.0);
        if k.gas.is_some() {
            // Hel nie skrapla sie, tylko miesza z powietrzem w budynku.
            self.helium_loop(dt);
        } else if k.primary.is_some() {
            let [mass, energy] = self.circuit(heat, self.injection, dt);
            caught += mass;
            into += energy;
            vapour += ((energy - mass * 440.0) / 2250.0).max(0.0);
        }
        self.pool += (into - caught * CP * self.pool) / (self.heft() * CP) * dt;
        self.pool_mass += caught * dt;
        // Ta sama para i ten sam wodor w dwa razy mniejszej obudowie podnosza cisnienie dwa razy bardziej.
        let [veil, drops] = self.protect(dt);
        let gas = self.hydrogen * 1.4e-3 * 80_000.0 / k.zirc.max(1.0) * if k.primary.is_some() { 0.05 } else { 1.0 };
        let wet = at_t(self.pool).p - 0.048;
        let goal = if k.primary.is_some() {
            // PWR nie ma basenu, ktory skrapla pare od razu: zbiera sie ona w powietrzu i osiada na scianach, dopoki sa chlodniejsze.
            // Przedzial reaktora na okrecie jest na megawat dwa i pol raza ciasniejszy.
            let per = FOG * 2772.0 / (k.rated * k.house) * if k.ship { 2.5 } else { 1.0 };
            self.fog = (self.fog + (vapour - (self.fog - wet / per) / 900.0 - drops) * dt).max(0.0);
            1.013 + self.fog * per + gas / k.house
        } else {
            let mist = if vapour > 1.0 { 0.25 + ((vapour / (0.64 * k.rated.max(1.0))).powi(2) * 0.8).min(1.5) } else { 0.0 };
            1.013 + wet * (0.4 + 0.6 * veil) + (mist * veil + gas) / k.house
        };
        // Upust: gaz idzie kominem w powietrze, razem z wodorem.
        let goal = if self.hatch { goal.min(1.6) } else { goal };
        if self.hatch {
            // Filtr PWR ma szeroka rure: musi nadazyc za wodorem, bo ten jest tu grozniejszy od cisnienia.
            let fast = if k.primary.is_some() && self.backup.ready(Source::Filter) { 2.5e-3 } else { 1.0e-3 };
            let gone = (self.hydrogen - self.loose).max(0.0) * fast * dt;
            self.hydrogen -= gone;
            // Filtr stoi na obudowie, a bez pradu nic nie przewietrza hali nad nia. Tak wodor z bloku 3 wysadzil w Fukushimie blok 4.
            if k.primary.is_some() && k.contained && !k.ship && self.lost && !self.popped && self.backup.ready(Source::Filter) {
                self.stray += gone - self.stray / 3600.0 * dt;
                if self.stray > 0.0035 * k.zirc {
                    (self.popped, self.stray) = (true, 0.0);
                    self.log("Wodór wybucha nad obudową, a ona wytrzymuje");
                }
            }
        }
        let goal = if self.holed > 0.0 { 1.013 + self.depth / 10.0 * self.flood } else if k.contained && !self.exploded { goal } else { 1.013 };
        self.containment += (goal - self.containment) * dt / if k.primary.is_some() && goal < self.containment { 60.0 } else { 2.0 };

        // --- wtrysk awaryjny ze zbiornika albo z dna obudowy ---
        let level = self.level();
        let mut inject = 0.0;
        self.upkeep(dt);
        let (turbo, motor) = self.trains();
        if k.gas.is_some() {
            // Nie ma wtrysku: woda na rozgrzany grafit tylko by zaszkodzila.
        } else if k.primary.is_some() {
            // Rusza od niskiego cisnienia w obiegu albo wysokiego w obudowie. Pompy wysokiego cisnienia, a ponizej 40 bar takze zbiorniki pod azotem i pompy niskiego cisnienia.
            let now = self.primary.p;
            let cool = !self.primary.boiling && self.primary.level > 0.6 && self.primary.t < at_p(now).t - 25.0;
            let need = wants(self, Act::Inject) > 0.0 && !cool || (self.injection > 0.0 && !cool);
            if motor && need && !self.starting {
                let want = self.might() * k.rated / 2772.0 * (70.0 * (1.0 - (now / 200.0).powi(2)).max(0.0) + 400.0 * (1.0 - now / 40.0).clamp(0.0, 1.0));
                inject = self.draw(want, dt);
                if inject > 0.0 { self.murmur("Rusza wtrysk awaryjny") }
            } else { self.draw(0.0, dt); }
            inject += self.gush(now, !cool && !self.starting && (self.primary.boiling || self.primary.level < 0.3), dt);
        } else if (motor || turbo && v.p > 8.0) && (wants(self, Act::Inject) > 0.0 || self.backup.drop) {
            // Ten sam sygnal, ktory otwiera zawory (`supply`), uruchamia wtrysk, chocby czujnik automatu klamal.
            // Male cisnienie: dochodza mocne pompy na prad. Bez pradu zostaje pompa, ktora napedza para.
            let want = k.rated / 3926.0 * if v.p > 12.0 || !motor { 36.3 } else { 36.3 + 253.8 * 3.0 * self.might() };
            inject = self.draw(want, dt);
            if inject > 0.0 { self.murmur("Rusza wtrysk awaryjny") }
        } else { self.draw(0.0, dt); }
        if k.primary.is_none() {
            self.vessel.add(inject, CP * self.backup.cold, dt);
            let need = !k.open && !self.starting && level < 0.9 * k.level;
            let extra = self.gush(v.p, need, dt);
            self.vessel.add(extra, CP * 30.0, dt);
            inject += extra;
        }
        // --- wozy strazackie: slabe pompy, woda z zewnatrz ---
        let dry = level < 0.963 * k.level;
        self.hosed = if self.trucks && k.primary.is_none() && !k.open && dry { k.rated / 3926.0 * HOSE[0] * (1.0 - v.p / HOSE[1]).max(0.0) } else { 0.0 };
        self.vessel.add(self.hosed, CP * 15.0, dt);
        self.injection = inject + self.hosed;
        if k.zirc > 0.0 && k.clad != Clad::Carbide && self.dry > 1200.0 && !self.events.iter().any(|e| e.1.starts_with("Koszulki")) {
            self.log(if k.clad == Clad::Steel { "Koszulki ze stali utleniają się w parze: powstaje wodór" } else { "Koszulki paliwa płoną w parze: powstaje wodór" });
        }
        if k.gas.is_none() && self.dry > k.melt && !self.events.iter().any(|e| e.1.starts_with("Paliwo się topi")) {
            self.log("Paliwo się topi");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warm() -> Plant {
        let mut p = Plant::bwr();
        p.run(60.0);
        p
    }
    fn near(a: f64, b: f64, rel: f64) {
        assert!((a / b - 1.0).abs() < rel, "{a} zamiast {b}");
    }

    /// Stan, ktory miga bez przerwy, daje jeden wpis. Po kwadransie spokoju daje nastepny.
    #[test]
    fn migajacy_stan_zapisuje_sie_raz() {
        let mut p = Plant::new(BWR);
        p.events.clear();
        for n in 0..100 {
            p.time = n as f64 * 60.0;
            p.murmur("miga");
        }
        assert_eq!(p.events.len(), 1, "{:?}", p.events);
        p.time += 900.0;
        p.murmur("miga");
        assert_eq!(p.events.len(), 2, "{:?}", p.events);
    }

    /// Stan pelnej mocy z TCS-23, s. 88-90.
    #[test]
    fn pelna_moc_zgadza_sie_z_podrecznikiem() {
        let mut p = warm();
        p.run(300.0);
        near(p.power(), 3926.0, 0.01);
        near(p.electric, 1385.0, 0.02);
        near(p.steam, 2122.0, 0.01);
        near(p.vessel.s.p, 70.7, 0.01);
        near(p.condenser.s.p, 0.1175, 0.03);
        near(p.level(), 13.5, 0.01);
        near(p.rejected, 3926.0 - 1385.0, 0.03);
        assert!(p.events.is_empty(), "{:?}", p.events);
    }

    /// TCS-23 s. 42-43: SCRAM po ok. 13 s, szczyt ok. 80,5 bar po ok. 18 s.
    #[test]
    fn czajnik_gotuje_i_wysycha() {
        let mut p = Plant::new(KETTLE);
        // Zrodlo 90 C dogrzeje wode do 90 C i nigdy jej nie zagotuje.
        p.heat_set = 90.0;
        p.run(400.0);
        assert!((85.0..90.1).contains(&p.vessel.s.t) && p.boiled == 0.0 && p.power() < 0.1 * KETTLE.rated, "{} {}", p.vessel.s.t, p.power());
        p.heat_set = 120.0;
        p.run(200.0);
        assert!((p.vessel.s.t - 100.0).abs() < 0.5 && p.boiled > 0.02, "{} {}", p.vessel.s.t, p.boiled);
        // Przy stalej mocy: 2 kW to ok. 0,9 g pary na sekunde.
        p.dial(true);
        p.target = 1.0;
        p.run(60.0);
        near(p.vapour, 0.002 / 2257.0 * 1000.0, 0.03);
        assert!(p.fuel < 120.0);
        p.run(1800.0);
        assert!(p.level() < 0.002 && p.fuel > 600.0, "{} {}", p.level(), p.fuel);
        p.tap = true;
        p.run(20.0);
        assert!(p.level() > 0.08 && p.fuel < 200.0, "{} {}", p.level(), p.fuel);
        // Otwarty kran przelewa, ale nie podnosi wody bez konca.
        p.run(300.0);
        assert!(p.level() < 0.1 && p.vessel.s.t < 60.0, "{} {}", p.level(), p.vessel.s.t);
    }

    /// Reczny stabilizator: grzalki podnosza cisnienie, prysznic je obniza, a zawory zmieniaja poziom.
    #[test]
    fn stabilizator_recznie() {
        let go = |f: fn(&mut Keeper), t: f64| {
            let mut p = Plant::new(PWR);
            p.run(60.0);
            p.keeper.auto = false;
            f(&mut p.keeper);
            p.run(t);
            println!("{:.0} s: {:.1} bar, poziom {:.2}, {:?} {:?}", t, p.primary.p, p.primary.level, p.scram, p.events);
            p
        };
        let still = go(|_| (), 300.0);
        assert!((still.primary.p - 150.0).abs() < 4.0 && still.scram.is_none());
        let hot = go(|k| k.heat = true, 300.0);
        assert!(hot.primary.p > still.primary.p + 3.0);
        let wet = go(|k| k.spray = true, 60.0);
        assert!(wet.primary.p < 145.0);
        assert!(go(|k| k.fill = true, 300.0).primary.level > still.primary.level + 0.05);
        assert!(go(|k| k.drain = true, 300.0).primary.level < still.primary.level - 0.05);
        // Zostawiony prysznic zdejmuje cisnienie tak dlugo, az automat wylaczy reaktor.
        assert!(go(|k| k.spray = true, 1200.0).scram.is_some());
    }

    #[test]
    fn turbina_stop_bez_obejscia() {
        let mut p = warm();
        p.bypass_stuck = true;
        p.stop_turbine("proba");
        let (t0, mut peak) = (p.time, 0.0f64);
        for _ in 0..400 {
            p.run(0.1);
            peak = peak.max(p.vessel.s.p);
        }
        let (why, at) = p.scram.expect("SCRAM");
        assert_eq!(why, Trip::Pressure);
        assert!((4.0..18.0).contains(&(at - t0)), "SCRAM po {}", at - t0);
        near(peak, 80.5, 0.03);
    }

    /// TCS-23 s. 11 i 20: z obejsciem wylaczenie turbiny nie wymaga SCRAM, moc schodzi do 60%.
    #[test]
    fn turbina_stop_z_obejsciem() {
        let mut p = warm();
        p.stop_turbine("proba");
        p.run(200.0);
        assert!(p.scram.is_none());
        near(p.power(), 0.6 * BWR.rated, 0.03);
    }

    /// Dwie pompy basenu to dwa osobne obiegi, a woda chlodzaca nie robi sie goretsza od basenu.
    #[test]
    fn obiegi_basenu_sa_osobne() {
        for off in [[true, false], [false, true], [true, true]] {
            let mut p = Plant::new(POOL);
            p.run(20.0);
            if off[0] { p.basin_on = false }
            if off[1] { p.cooling_set = 0.0 }
            p.run(30.0);
            assert_eq!([p.circling < 0.01, p.cooling < 0.01], off);
            for _ in 0..40 {
                p.run(600.0);
                assert!(p.outlet() <= p.vessel.s.t + 0.5, "{off:?} woda za wymiennikiem {} C, basen {} C", p.outlet(), p.vessel.s.t);
            }
            assert!(p.vessel.s.t > 60.0, "{off:?} {}", p.vessel.s.t);
        }
    }

    #[test]
    fn pompa_chlodzaca_decyduje_o_prozni() {
        let mut p = warm();
        p.cooling_set = 0.0;
        p.run(120.0);
        assert!(!p.turbine_on && p.scram.is_some());
    }

    #[test]
    fn suchy_rdzen_topi_sie_i_daje_wodor() {
        let mut p = warm();
        p.hole = Some(Break::Water(0.03));
        p.feed_on = false;
        p.injection_ok = false;
        p.run(7200.0);
        assert!(p.exploded, "obudowa {} bar", p.containment);
        assert!(p.fallen && p.slag > 0.8 && p.hydrogen > 300.0, "{} C, {} kg", p.dry, p.hydrogen);
        assert!(p.power() < 60.0);
    }

    /// Pekniecie rury to wyciek, a nie wybuch.
    #[test]
    fn peknieta_rura_nie_wybucha() {
        for hole in [Break::Steam(0.1), Break::Water(0.1)] {
            let mut p = warm();
            p.hole = Some(hole);
            p.run(600.0);
            assert!(!p.exploded && !p.ruptured && !p.shattered && p.scram.is_some());
            assert!(p.dry < 1200.0, "{hole:?} {}", p.dry);
        }
    }

    /// Zawor przed dziura zatrzymuje wyciek, a para idzie zaworem bezpieczenstwa do basenu.
    #[test]
    fn zawor_odcina_pekniety_parociag() {
        let mut p = warm();
        p.hole = Some(Break::Steam(0.1));
        p.outside = true;
        p.guards = true;
        p.run(60.0);
        assert!(p.leak < 1.0 && p.scram.is_some() && p.containment < 1.2, "{} kg/s", p.leak);
    }

    #[test]
    fn powietrze_psuje_proznie() {
        let mut p = warm();
        p.air_leak = true;
        p.run(60.0);
        assert!(!p.turbine_on);
    }

    /// Z wtryskiem ta sama dziura nie przetapia dna: stop zostaje w zbiorniku i stygnie pod woda.
    #[test]
    fn wtrysk_ratuje_rdzen() {
        let mut p = warm();
        p.hole = Some(Break::Water(0.03));
        p.feed_on = false;
        p.run(7200.0);
        assert!(p.dry < 1200.0 && !p.fallen && p.wall > 0.9, "{} {}", p.dry, p.wall);
    }

    /// Energia nie bierze sie znikad: w stanie ustalonym moc = prad + chlodnia.
    #[test]
    fn bilans_energii_przy_polowie_mocy() {
        let mut p = warm();
        p.target = 0.5;
        p.run(2400.0);
        near(p.power(), p.electric + p.rejected, 0.03);
    }

    #[test]
    fn reaktor_basenowy_sam_gasi_wyskok_mocy() {
        let mut p = Plant::new(POOL);
        p.run(60.0);
        p.auto = false;
        p.extra = 0.013; // dwa dolary
        p.run(20.0);
        assert!(p.peak > 100.0 && p.peak < 2000.0, "szczyt {}", p.peak);
        assert!(p.power() < 3.0 && !p.shattered, "{} MW", p.power());
    }

    /// SL-1: wyrwany pret, ok. 20 GW, pokrywa w powietrzu.
    #[test]
    fn wyrwany_pret_podrywa_pokrywe() {
        let mut p = Plant::new(LIDDED);
        p.run(60.0);
        assert!(p.lid[0] == 0.0 && p.events.is_empty(), "{:?}", p.events);
        p.auto = false;
        p.extra = 0.020;
        let mut high = 0.0f64;
        for _ in 0..500 {
            p.step();
            high = high.max(p.lid[0]);
        }
        assert!((5.0e3..8.0e4).contains(&p.peak), "szczyt {}", p.peak);
        assert!((0.5..60.0).contains(&high), "pokrywa {high} m");
    }

    fn chernobyl() -> Plant {
        let mut p = Plant::new(RBMK);
        p.auto = false;
        p.hold(0.0625, 0.0, 900.0);
        p.recirc_on = false;
        p.run(8.0);
        p
    }

    /// Ten sam przycisk: na malej mocy z wyciagnietymi pretami wybuch, na pelnej spokojne wylaczenie.
    #[test]
    fn rbmk_wybucha_od_scram_na_malej_mocy() {
        let mut p = chernobyl();
        p.trip(Trip::Manual);
        let mut high = 0.0f64;
        for _ in 0..3000 {
            p.step();
            high = high.max(p.lid[0]);
        }
        assert!(p.peak > 30_000.0 && p.shattered, "{} MW", p.peak);
        assert!(high > 1.0, "pokrywa {high} m");

        let mut p = Plant::new(RBMK);
        p.run(60.0);
        p.trip(Trip::Manual);
        p.run(60.0);
        assert!(p.peak < 3300.0 && !p.shattered && p.power() < 200.0);
    }

    /// Po katastrofie zmieniono trzy rzeczy naraz: koncowki, efekt parowy (wyzsze wzbogacenie) i szybkosc pretow.
    /// Same koncowki nie wystarcza: slabnace pompy i para tez daja wyskok mocy.
    #[test]
    fn rbmk_po_poprawkach_wytrzymuje() {
        let mut p = Plant::new(Spec { tips: 0.0, void_coef: 0.005, scram: 12.0, ..RBMK });
        p.auto = false;
        p.hold(0.0625, 0.0, 900.0);
        p.recirc_on = false;
        p.run(8.0);
        p.trip(Trip::Manual);
        p.run(30.0);
        assert!(!p.shattered && p.peak < 3200.0, "{} MW", p.peak);
    }

    /// Po wylaczeniu ksenon rosnie przez 7-11 godzin, a po dwoch dobach jest go mniej niz na poczatku.
    #[test]
    fn ksenon_ma_szczyt_po_wylaczeniu() {
        for k in [BWR, RBMK] {
            let mut p = Plant::new(k);
            p.history(&[(1.0, 50.0)]);
            assert!((p.xenon - 1.0).abs() < 0.01, "rownowaga {}", p.xenon);
            let (mut top, mut at) = (0.0, 0.0);
            for n in 1..=96 {
                p.history(&[(0.0, 0.5)]);
                if p.xenon > top { (top, at) = (p.xenon, n as f64 * 0.5) }
            }
            assert!((7.0..11.0).contains(&at) && (1.5..2.3).contains(&top), "{}: {top} po {at} h", k.name);
            assert!(p.xenon < 0.5);
        }
    }

    /// Jama jodowa: RBMK po osmiu godzinach nie rusza, po dwoch dobach tak. BWR ma zapas i rusza od razu.
    #[test]
    fn ksenon_blokuje_rbmk() {
        let go = |k: Spec, hours: f64| {
            let mut p = Plant::new(k);
            p.run(60.0);
            p.trip(Trip::Manual);
            p.run(1800.0);
            p.history(&[(0.0, hours)]);
            assert!(p.reset(), "{:?}", p.events);
            p.run(3600.0);
            assert!(p.scram.is_none(), "{:?}", p.events);
            (p.power() / k.rated, p.starved)
        };
        let (part, starved) = go(RBMK, 8.0);
        assert!(part < 0.05 && starved, "{part} {starved}");
        assert!(go(RBMK, 48.0).0 > 0.1);
        assert!(go(BWR, 8.0).0 > 0.1);
    }

    /// Po zwyklej nocy BWR oddaje prawie cala moc, wiec to nie jest jama jodowa.
    #[test]
    fn noc_nie_jest_jama_dla_bwr() {
        std::thread::scope(|t| for low in [0.3, 0.6] {
            t.spawn(move || {
                let mut p = Plant::bwr();
                p.target = low;
                p.run(6.0 * 3600.0);
                p.target = 1.0;
                for _ in 0..240 {
                    p.run(60.0);
                    assert!(!p.starved, "{low}: {} po {}", p.power() / p.spec.rated, p.time);
                }
            });
        });
    }

    /// Automat wyciagal prety BWR do konca, a tam dawaly mniej mocy, wiec po nocy reaktor stal na 86-90%.
    /// Miedzy 80 a 100% mocy przeplyw wyrecza prety: rdzen jest rowniejszy, a pompy biora mniej pradu. Nizej wchodza prety.
    #[test]
    fn przeplyw_prowadzi_moc_bwr() {
        let night = |by: bool, low: f64| {
            let mut p = Plant::bwr();
            p.by_flow = by;
            p.run(600.0);
            let rods = p.rods;
            p.target = low;
            p.run(600.0);
            let (away, flow, own) = ((p.rods - rods).abs(), p.recirc, p.own_use());
            let top = p.core.flux.iter().fold(0.0f64, |a, b| a.max(*b));
            assert!((p.power() / BWR.rated - low).abs() < 0.03 && p.scram.is_none(), "{by} {low} {}", p.power());
            p.target = 1.0;
            p.run(300.0);
            assert!(p.power() > 0.93 * BWR.rated && p.scram.is_none(), "{by} {low} {} {:?}", p.power(), p.events);
            (away, flow, top, own)
        };
        let (rods, flow, deep) = (night(false, 0.8), night(true, 0.8), night(true, 0.5));
        println!("{rods:?} {flow:?} {deep:?}");
        assert!(rods.1 > 0.99 && flow.1 < 0.8 && flow.0 < 0.3 * rods.0 && flow.2 < rods.2 && flow.3 < rods.3 - 3.0e-4 * BWR.rated, "{rods:?} {flow:?}");
        assert!(deep.1 >= SLOWEST - 0.01 && deep.0 > flow.0, "{deep:?}");
        // Powrot do pretow, SCRAM i zanik sieci oddaja pelny przeplyw. PWR nie ma czym sterowac.
        let mut p = Plant::bwr();
        (p.by_flow, p.target) = (true, 0.8);
        p.run(600.0);
        p.by_flow = false;
        p.run(300.0);
        assert!(p.recirc > 0.99 && (p.power() / BWR.rated - 0.8).abs() < 0.03, "{} {}", p.recirc, p.power());
        assert!(!Plant::new(PWR.clone()).streams() && !Plant::new(RBMK.clone()).streams());
    }
    #[test]
    fn bwr_wraca_po_nocy_do_pelnej_mocy() {
        let mut p = Plant::bwr();
        p.target = 0.3;
        p.run(6.0 * 3600.0);
        assert!(p.xenon > 1.4, "{}", p.xenon);
        p.target = 1.0;
        p.run(1800.0);
        let mut out = p.clone();
        assert!(p.power() > 0.9 * BWR.rated && p.scram.is_none(), "{} {:?}", p.power(), p.events);
        std::thread::scope(|t| {
            t.spawn(|| {
                p.run(4.5 * 3600.0);
                assert!(p.power() > 0.99 * BWR.rated, "{} prety {}", p.power(), p.rods);
            });
            // Ten sam rdzen z pretami wyciagnietymi do konca: moc zjezdza na dol i jest jej mniej.
            t.spawn(|| {
                (out.auto, out.rods) = (false, 0.0);
                out.run(4.5 * 3600.0);
                assert!(out.power() < 0.9 * BWR.rated, "{}", out.power());
            });
        });
    }

    /// SCRAM wylacza kazdy reaktor na dobre, takze gdy paliwo ostygnie.
    #[test]
    fn scram_trzyma() {
        for k in [BWR, POOL, LIDDED, RBMK, PWR] {
            let mut p = Plant::new(k);
            p.run(60.0);
            p.trip(Trip::Manual);
            p.run(3600.0);
            assert!(p.neutrons < 1.0e-4, "{}: {}", k.name, p.neutrons);
            // Najgorszy przypadek: zimno i bez ksenonu.
            let mut p = Plant::new(k);
            p.cool_down();
            p.auto = false;
            p.run(600.0);
            assert!(p.rho < -0.005, "{}: {}", k.name, p.rho);
        }
    }

    #[test]
    fn zla_synchronizacja_odcina_turbine() {
        let mut p = warm();
        p.stop_turbine("proba");
        p.run(120.0);
        p.roll();
        p.run(5.0);
        assert!(p.turbine_on && !p.in_step(), "{}", p.speed);
        p.sync();
        assert!(!p.turbine_on && !p.grid);
        p.roll();
        p.run(400.0);
        p.sync();
        assert!(p.grid, "{} {:?}", p.speed, p.events);
        p.run(300.0);
        near(p.electric, 1385.0, 0.03);
    }

    fn hot_pwr() -> Plant {
        let mut p = Plant::new(PWR);
        p.run(300.0);
        p
    }

    #[test]
    fn pwr_pracuje_i_wylacza_sie_spokojnie() {
        let mut p = hot_pwr();
        near(p.power(), 2772.0, 0.01);
        near(p.primary.p, 150.0, 0.01);
        near(p.primary.t, 305.0, 0.01);
        assert!((850.0..1000.0).contains(&p.electric) && p.events.is_empty(), "{} {:?}", p.electric, p.events);
        p.trip(Trip::Manual);
        for _ in 0..120 {
            p.run(60.0);
            assert!(!p.primary.boiling && p.primary.level > 0.05 && p.injection == 0.0 && p.relief < 0.02, "{:?}", p.events);
        }
        near(p.primary.p, 150.0, 0.02);
    }

    /// Fukushima: 51 minut po trzesieniu ziemi fala zalewa diesle. `act` to reka operatora.
    fn fukushima(hours: f64, act: fn(&mut Plant)) -> Plant {
        let mut p = warm();
        p.time = 0.0;
        p.quake();
        while p.time < hours * 3600.0 {
            if p.time > 3060.0 && !p.dark { p.drown() }
            act(&mut p);
            p.run(10.0);
        }
        p
    }
    #[test]
    fn fukushima_bez_ratunku_wybucha() {
        let p = fukushima(4.0, |_| {});
        assert!(p.exploded && p.melted() > 0.5 && p.injection == 0.0, "{} {:?}", p.melted(), p.events);
    }
    #[test]
    fn fukushima_same_wozy_nic_nie_daja() {
        let p = fukushima(3.0, |p| p.trucks = p.dark);
        assert!(p.hosed == 0.0 && p.melted() > 0.3, "{} {}", p.hosed, p.melted());
    }
    #[test]
    fn fukushima_zawory_przed_fala_ratuja_rdzen() {
        let p = fukushima(8.0, |p| { p.blow = p.time > 1800.0; p.trucks = p.dark });
        assert!(p.melted() == 0.0 && p.bare() == 0.0 && p.hydrogen < 1.0 && !p.exploded, "{} {:?}", p.level(), p.events);
    }
    #[test]
    fn fukushima_upust_zapobiega_wybuchowi() {
        let p = fukushima(6.0, |p| (p.blow, p.trucks, p.hatch) = (p.time > 9000.0, p.time > 9000.0, p.time > 9000.0));
        assert!(!p.exploded && p.bare() == 0.0 && p.melted() < 0.9, "{:?}", p.events);
    }

    /// Three Mile Island. Zapis zdarzen: SCRAM po 8 s, rdzen odslania sie po ok. 2 h, ucieklo do tej pory ok. 120 m3 wody.
    fn three_mile() -> Plant {
        let mut p = hot_pwr();
        p.time = 0.0;
        (p.stuck, p.feed_on, p.feed, p.injection_ok) = (true, false, 0.0, false);
        p.stop_turbine("proba");
        p.run(60.0);
        let (why, at) = p.scram.expect("SCRAM");
        assert!(why == Trip::Pressure && at < 40.0, "{why:?} po {at}");
        p.run(420.0);
        p.feed_on = true;
        p.run(5520.0);
        // Pompy jeszcze chlodza rdzen, choc w petli jest glownie para, a wskaznik klamie.
        assert!(p.primary.void > 0.4 && p.primary.level > 0.95 && p.dry < 400.0);
        p.recirc_on = false;
        p
    }
    #[test]
    fn tmi_konczy_sie_stopionym_rdzeniem() {
        let mut p = three_mile();
        let mut bare = 0.0;
        while p.time < 12000.0 {
            p.run(10.0);
            if bare == 0.0 && p.bare() > 0.02 { bare = p.time }
        }
        assert!((6000.0..8400.0).contains(&bare), "odsloniecie po {bare} s");
        assert!((90.0e3..160.0e3).contains(&p.primary.lost), "{}", p.primary.lost);
        assert!(p.dry > 2000.0 && p.hydrogen > 300.0 && p.burned && !p.exploded && !p.fallen && p.containment < 4.0, "{} C {} kg stop {} {} C sciana {} {:?}", p.dry, p.hydrogen, p.slag, p.slag_t, p.wall, p.events);
    }
    /// Fukushima w gotowym PWR: bez pradu nie ma iskry, wodor zbiera sie do konca i rozrywa nawet duza obudowe.
    fn dark_pwr(filter: bool, hatch: bool) -> Plant {
        let mut plan = crate::plan::Plan::ready(crate::plan::Fuel::Pwr);
        if filter { plan.equip(crate::plan::Kind::Filter, 0.0); }
        let mut p = plan.check().plant().unwrap();
        p.run(20.0);
        p.time = 0.0;
        p.quake();
        p.run(51.0 * 60.0);
        p.drown();
        while p.time < 8.0 * 3600.0 && !p.exploded {
            p.run(20.0);
            if hatch && p.dry > 1200.0 { p.hatch = true }
        }
        p
    }
    #[test]
    fn fukushima_w_pwr_rozrywa_obudowe() {
        let p = dark_pwr(false, false);
        assert!(p.exploded && p.burned && p.fallen && (3.0..5.5).contains(&(p.time / 3600.0)), "{} h, {} kg {:?}", p.time / 3600.0, p.hydrogen, p.events);
    }
    #[test]
    fn filtr_albo_upust_ratuja_obudowe_pwr() {
        for (filter, hatch) in [(true, false), (false, true)] {
            let p = dark_pwr(filter, hatch);
            assert!(!p.exploded && p.popped == filter && p.hatch && p.fallen && p.containment < 4.5, "{filter} {} bar {} kg {:?}", p.containment, p.hydrogen, p.events);
        }
    }
    /// Mala elektrownia wojskowa daje tyle pradu, co SL-1, a nie tyle, co dobra turbina.
    #[test]
    fn elektrownia_wojskowa_ma_moc_sl1() {
        let mut p = crate::plan::Plan::preset(crate::plan::Fuel::Test).check().plant().unwrap();
        for t in [120.0, 3600.0, 8.0 * 3600.0] {
            p.run(t);
            println!("{:.0} kW z {:.2} MW", 1000.0 * p.electric, p.power());
            assert!((0.2..0.3).contains(&p.electric) && p.scram.is_none(), "{}", p.electric);
        }
    }
    /// Okret: wyrwane prety rozrywaja kadlub, morze zalewa przedzial i gasi rdzen, a wrak osiada na dnie.
    #[test]
    fn okret_wybucha_i_tonie() {
        let mut p = crate::plan::Plan::preset(crate::plan::Fuel::Sub).check().plant().unwrap();
        p.run(60.0);
        p.eject_all();
        p.run(5.0);
        assert!(p.shattered && p.exploded && p.holed > 4.0 && p.flood > 0.2 && p.thrust < 1.0, "{:?}", p.events);
        p.run(300.0);
        assert!(p.flood == 1.0 && p.depth == DEPTH[1] && p.knots < 2.0 && p.power() < 10.0, "{} m {:?}", p.depth, p.events);
        p.run(1800.0);
        assert!((300.0..1000.0).contains(&p.slag_t), "{} C {:?}", p.slag_t, p.events);
    }
    /// Bez pradu i bez wtrysku rdzen okretu wygotowuje wode i topi sie, tak jak kazdy inny.
    #[test]
    fn okret_bez_pradu_topi_rdzen() {
        // Rura i brak pradu, sam brak pradu, rura i wylaczony wtrysk.
        for (leak, dark, until) in [(true, true, 1.0), (false, true, 3.5), (true, false, 1.0)] {
            let mut p = crate::plan::Plan::preset(crate::plan::Fuel::Sub).check().plant().unwrap();
            p.run(60.0);
            p.time = 0.0;
            if leak { p.hole = Some(Break::Loop(1.0)); }
            if dark {
                p.quake();
                for u in &mut p.backup.units { u.wet = true }
            } else { p.injection_ok = false }
            let mut hot: f64 = 0.0;
            while p.time < until * 3600.0 && p.holed == 0.0 { p.run(5.0); hot = hot.max(p.dry) }
            assert!(hot > 2500.0 && p.slag > 0.5 && p.burned && p.exploded && p.blast == 0.0, "{leak} {dark} {hot} {:?}", p.events);
            let at = p.time;
            for t in [600.0, 3000.0, 14400.0] {
                p.run(t);
                println!("{leak} {dark} pekl {at:.0} s, teraz {:.0} s: paliwo {:.0} C, stop {:.2} {:.0} C, cieplo {:.1} MW", p.time, p.dry, p.slag, p.slag_t, p.residual());
            }
            assert!(p.blast > 0.0 && p.depth == DEPTH[1] && (60.0..500.0).contains(&p.slag_t) && p.dry < 500.0, "{} {:?}", p.slag_t, p.events);
            println!("{:?}", p.events);
        }
    }
    /// Wybuch rakiet topi okret takze wtedy, gdy reaktor byl zdrowy.
    #[test]
    fn rakiety_lamia_okret() {
        let mut p = crate::plan::Plan::preset(crate::plan::Fuel::Sub).check().plant().unwrap();
        p.run(60.0);
        p.kindle();
        p.run(FUSE - 1.0);
        assert!(p.blast == 0.0 && p.holed == 0.0 && p.thrust > 1.0);
        p.run(3.0);
        assert!(p.blast > 0.0 && p.exploded && p.holed > 0.0 && !p.shattered, "{:?}", p.events);
        // Przelamany okret nie ma napedu: zwalnia coraz wolniej i staje.
        let mut last = p.knots;
        for (t, most) in [(5.0, 18.0), (15.0, 11.0), (40.0, 4.0)] {
            p.run(t);
            assert!(p.knots < last && p.knots < most && p.knots > 0.0, "{} po {t} s", p.knots);
            last = p.knots;
        }
        p.run(240.0);
        assert!(p.knots == 0.0, "{}", p.knots);
        assert!(p.depth == DEPTH[1] && p.power() < 10.0 && p.slag == 0.0, "{} m {:?}", p.depth, p.events);
        let mut q = crate::plan::Plan::preset(crate::plan::Fuel::Sub).check().plant().unwrap();
        q.run(60.0);
        q.eject_all();
        q.run(12.0);
        assert!(q.shattered && q.blast > 0.0, "{:?}", q.events);
    }
    /// Stop przepala stalowy kadlub i stygnie w morzu, zamiast godzinami gotowac wode.
    #[test]
    fn stop_przepala_kadlub_i_gasnie() {
        let mut p = crate::plan::Plan::preset(crate::plan::Fuel::Sub).check().plant().unwrap();
        p.run(60.0);
        (p.slag, p.slag_t, p.slag_metal, p.wall, p.fallen) = (0.8, 2600.0, 0.3, 0.0, true);
        p.burned = true;
        p.trip(Trip::Manual);
        let mut t = 0.0;
        while p.holed == 0.0 && t < 7200.0 { p.run(5.0); t += 5.0 }
        println!("kadlub po {t} s, {} C", p.slag_t);
        assert!(p.holed > 0.0 && !p.exploded, "{} {} C {:?}", p.eaten, p.slag_t, p.events);
        p.run(1200.0);
        assert!(p.slag_t < 1000.0 && p.depth > 290.0, "{} C {} m {:?}", p.slag_t, p.depth, p.events);
    }
    /// Zamkniety zawor i wlaczony wtrysk ratuja rdzen jeszcze po stu minutach.
    #[test]
    fn tmi_da_sie_uratowac() {
        let mut p = three_mile();
        p.relief_ok = false;
        p.injection_ok = true;
        p.run(7200.0);
        assert!(p.dry < 700.0 && p.bare() < 0.01 && p.hydrogen < 1.0 && !p.primary.boiling, "{} {:?}", p.dry, p.events);
    }

    /// Automat trzyma prety na miejscu, a zmiany ksenonu wyrownuje borem.
    #[test]
    fn bor_zastepuje_prety() {
        let mut p = hot_pwr();
        let c0 = p.boron;
        near(c0, 800.0, 0.02);
        // Dlugi postoj na polowie mocy: ksenon najpierw narasta, potem opada, a bor idzie za nim.
        p.target = 0.5;
        let mut seen = vec![];
        p.run(1200.0);
        for _ in 0..19 {
            p.run(3600.0);
            seen.push(p.boron);
            assert!((0.02..0.35).contains(&p.rods) && (p.power() / PWR.rated - 0.5).abs() < 0.03, "{} {}", p.rods, p.power());
        }
        let low = seen.iter().copied().fold(f64::MAX, f64::min);
        assert!(low < seen[0] - 15.0 && seen[18] > low + 15.0, "{seen:?}");
        // Bez automatu gracz moze borem zgasic reaktor bez ruszania pretow.
        let mut p = hot_pwr();
        p.auto = false;
        p.boron_set = 2000.0;
        let rods = p.rods;
        p.run(3600.0 * 2.0);
        assert!(p.boron > 1500.0 && p.rods == rods && p.power() < 0.3 * PWR.rated, "{} ppm {} MW", p.boron, p.power());
    }

    /// Wtrysk niesie bor, wiec po peknieciu rdzen nie wroci do pracy.
    #[test]
    fn wtrysk_przynosi_bor() {
        let mut p = hot_pwr();
        p.hole = Some(Break::Loop(0.01));
        p.run(7200.0);
        assert!(p.boron > 1200.0 && p.rho < -0.05, "{} ppm {}", p.boron, p.rho);
    }

    /// Wyrwany pret grzeje glownie sasiedztwo, a caly rdzen zyskuje tyle, ile zamowiono.
    #[test]
    fn wyrwany_pret_przechyla_moc() {
        let mut p = Plant::new(PWR);
        p.run(60.0);
        p.auto = false;
        let before = p.solve();
        p.eject(0.004);
        assert!((p.solve() - before - 0.004).abs() < 1.0e-4);
        p.run(120.0);
        let s = p.core.shares();
        assert!(s[4] / p.core.share[4] > 1.2 && s[0] / p.core.share[0] < 1.0, "{s:?}");
        assert!(p.power() < 1.6 * PWR.rated && !p.shattered, "{}", p.power());
    }

    /// Duzy rdzen RBMK bez regulatorow przechyla sie sam, z nimi stoi prosto.
    #[test]
    fn regulatory_trzymaja_rbmk_prosto() {
        let go = |free: bool| {
            let mut p = Plant::new(RBMK);
            p.run(60.0);
            // Z lewej troche mniej ksenonu, z prawej troche wiecej.
            let n = p.core.flux.len();
            for i in 0..n { p.core.xenon[i] *= if i < n / 2 { 0.98 } else { 1.02 } }
            for _ in 0..36_000 {
                p.run(1.0);
                if free { p.core.trim.fill(0.0) }
            }
            assert!(p.scram.is_none(), "{:?}", p.events);
            p.tilt()
        };
        let (free, held) = (go(true), go(false));
        assert!(free > 0.3 && held < 0.1, "bez {free}, z {held}");
    }

    /// Bez reguly nic sie samo nie otwiera, a wlasna regula wlacza pompe.
    #[test]
    fn reguly_steruja_urzadzeniami() {
        let mut p = warm();
        p.rules.retain(|r| r.act != Act::Bypass);
        p.stop_turbine("proba");
        p.run(20.0);
        assert!(p.bypass == 0.0 && p.scram.is_some() && p.relief > 0.0, "{:?}", p.events);

        let mut p = Plant::new(POOL);
        p.pumps = vec![Pump { id: 1, number: 1, of: Circle::Cool, power: 1.0, on: true, inside: false, need: 0.0, dead: false }];
        p.cooling_set = 0.0;
        p.rules.push(Rule::new(Sensor::Water, true, 45.0, Act::Start(Circle::Cool)));
        p.run(60.0);
        assert!(p.vessel.s.t < 45.0 && !p.running(0));
        while p.vessel.s.t < 45.1 && p.time < 40_000.0 { p.run(60.0) }
        p.run(5.0);
        assert!(p.running(0) && p.cooling > 0.0, "{} C {:?}", p.vessel.s.t, p.events);
    }

    /// Rdzen topi sie od gory i nie caly naraz.
    #[test]
    fn rdzen_topi_sie_od_gory() {
        let mut p = three_mile();
        while p.melted() < 0.1 && p.time < 12000.0 { p.run(10.0) }
        let nz = p.core.nz;
        let half = |r: std::ops::Range<usize>| (0..p.core.flux.len()).filter(|i| r.contains(&(i % nz)) && p.core.molten[*i]).count();
        assert!(p.melted() >= 0.1 && half(0..nz / 2) == 0 && half(nz / 2..nz) > 10, "{}", p.melted());
    }

    #[test]
    fn pwr_pekniecia() {
        for hole in [Break::Loop(0.01), Break::Steam(0.05), Break::Water(0.04)] {
            let mut p = hot_pwr();
            p.hole = Some(hole);
            p.run(7200.0);
            assert!(p.scram.is_some() && p.dry < 1200.0 && !p.shattered && !p.ruptured, "{hole:?} {} {:?}", p.dry, p.events);
        }
        // Rurka wytwornicy: woda z reaktora przechodzi do pary, a obudowa zostaje sucha.
        let mut p = hot_pwr();
        p.tube = true;
        p.run(3600.0);
        assert!(p.scram.is_some() && p.primary.lost > 5.0e3 && p.containment < 1.05 && p.dry < 400.0);
    }

    /// Rdzen stoi bez wody `dry` sekund, potem wraca woda. Zwraca stan przed zalaniem i po nim.
    fn flooded(spec: Spec, dry: f64, after: f64) -> (Plant, Plant) {
        let mut p = Plant::new(spec);
        p.run(20.0);
        p.trip(Trip::Manual);
        (p.feed_on, p.injection_ok) = (false, false);
        p.hole = Some(Break::Drain(0.02 * spec.area / 36.0, 0.5 * spec.core[0]));
        while p.bare() < 1.0 && p.time < 7200.0 { p.run(5.0) }
        p.run(dry);
        let before = p.clone();
        p.hole = None;
        for _ in 0..600 {
            let w = 0.1 * spec.area * 1000.0 / 60.0;
            if p.level() < spec.level { p.vessel.add(w * DT * 100.0, CP * 30.0, 1.0) }
            p.run(1.0);
        }
        p.run(after);
        (before, p)
    }

    /// Woda na rozpalony rdzen nie chlodzi go od razu: najpierw jest para, wodor i stop.
    #[test]
    fn woda_na_rozpalony_rdzen_robi_wodor() {
        let (a, b) = flooded(BWR, 300.0, 0.0);
        assert!(a.slag < 0.05 && a.hydrogen < 100.0, "{} {}", a.slag, a.hydrogen);
        assert!(b.hydrogen > a.hydrogen + 500.0 && b.slag > 0.3 && b.slag_t > 2000.0, "{} {} {}", b.hydrogen, b.slag, b.slag_t);
        assert!(b.vessel.s.p > a.vessel.s.p + 10.0 && !b.fallen, "{} {}", a.vessel.s.p, b.vessel.s.p);
    }
    #[test]
    fn suchy_stop_przetapia_dno() {
        for spec in [BWR, RBMK] {
            let mut p = Plant::new(spec);
            p.run(20.0);
            p.trip(Trip::Manual);
            (p.feed_on, p.injection_ok, p.recirc_on) = (false, false, false);
            p.hole = Some(Break::Drain(0.02 * spec.area / 36.0, 0.0));
            p.run(3600.0);
            assert!(p.fallen && p.wall == 0.0 && p.eaten > 0.1 && p.slag > 0.8 && p.pressure() < 5.0, "{} {:?}", p.eaten, p.events);
        }
    }
}
