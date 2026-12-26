//! Projekt elektrowni: elementy, rury miedzy ich przylaczami i sprawdzenie, co z tego wyjdzie.
//! Jednostka rysunku to 5 cm przy duzych blokach; `Plan::unit` mowi, ile jednostek ma metr.

use crate::clad::Clad;
use crate::auto::Rule;
use crate::pilot::Program;
use crate::plant::bench::Rig;
use crate::plant::{Circle, Fit, Line, Plant, Pump as Motor, Source, Spec, Unit, BWR, DRAFT, HEAVY, KETTLE, LIDDED, MAGIC, PEBBLE, POOL, PWR, RBMK, ROCKET, SUB};
use serde::{Deserialize, Serialize};
#[path = "plan_rocket.rs"]
mod rocket;

pub type V2 = [f32; 2];
pub const SNAP: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Vessel,
    Pool,
    Containment,
    Lid,
    Core,
    Pump,
    Valve,
    Relief,
    Injection,
    Turbine,
    Generator,
    Condenser,
    Exchanger,
    Tower,
    /// Czerpnia wody morskiej: zamiast chlodni na okrecie.
    Sea,
    Boiler,
    Pressurizer,
    /// Sciana rysowana recznie; dno i dwa boki lacza sie w naczynie.
    Wall,
    /// Zabezpieczenia: diesel, akumulatory, zbiornik z woda pod azotem i filtr gazu z obudowy.
    Diesel,
    Battery,
    Accumulator,
    Filter,
    /// Statek: zbiornik cieklego wodoru, tarcza, reflektor z bebnami, dysza i pompa napedzana wodorem.
    Tank,
    Shield,
    Reflector,
    Nozzle,
    Turbopump,
}
use Kind::*;

/// Co mozna wlozyc do pustego zbiornika. To, co jest w srodku, decyduje, czym zbiornik sie staje.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fill {
    Coil,
    Heater,
    Gas,
    Pump,
}

impl Fill {
    pub fn name(self) -> &'static str {
        match self {
            Fill::Coil => "Rurki",
            Fill::Heater => "Grzałka",
            Fill::Gas => "Azot",
            Fill::Pump => Pump.name(),
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Fill::Coil => "Włóż je do pustego zbiornika. Stojący stanie się wytwornicą pary, a leżący skraplaczem albo wymiennikiem ciepła.",
            Fill::Heater => "Włóż ją do pustego zbiornika, a powstanie stabilizator ciśnienia: grzałka robi parę, a para trzyma ciśnienie.",
            Fill::Gas => "Wpuść go do pustego zbiornika, a powstanie zapas wody, którą gaz sam wypchnie do reaktora.",
            Fill::Pump => Pump.about(),
        }
    }
}

/// Grubosc sciany na rysunku.
pub const WALL: f32 = 10.0;

/// Rodzaj paliwa i sterowania: decyduje o fizyce rdzenia.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Fuel {
    #[default]
    Bwr,
    Pool,
    Test,
    Rbmk,
    Pwr,
    /// Okret podwodny.
    Sub,
    /// Kule grafitowe chlodzone helem.
    Pebble,
    /// Ciezka woda i naturalny uran.
    Heavy,
    /// Silnik statku kosmicznego.
    Rocket,
    /// Magiczne zrodlo ciepla z samouczka.
    Magic,
}

impl Fuel {
    /// Czy mozna wybrac koszulki: szkolne i testowe paliwo to plyty z aluminium, a kule nie maja ich wcale.
    pub fn clads(self) -> bool {
        matches!(self, Fuel::Bwr | Fuel::Pwr | Fuel::Rbmk | Fuel::Sub | Fuel::Heavy)
    }
    pub const ALL: [Fuel; 9] = [Fuel::Pool, Fuel::Test, Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Sub, Fuel::Pebble, Fuel::Heavy, Fuel::Rocket];
    pub fn spec(self) -> Spec {
        match self {
            Fuel::Bwr => BWR,
            Fuel::Pool => POOL,
            Fuel::Test => LIDDED,
            Fuel::Rbmk => RBMK,
            Fuel::Pwr => PWR,
            Fuel::Sub => SUB,
            Fuel::Pebble => PEBBLE,
            Fuel::Heavy => HEAVY,
            Fuel::Rocket => ROCKET,
            Fuel::Magic => MAGIC,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Fuel::Bwr => "Wodny wrzący",
            Fuel::Pool => "Szkolny",
            Fuel::Test => "Płytowy",
            Fuel::Rbmk => "Grafitowy",
            Fuel::Pwr => "Wodny ciśnieniowy",
            Fuel::Sub => "Okrętowy",
            Fuel::Pebble => "Kule z grafitu",
            Fuel::Heavy => "Ciężkowodny",
            Fuel::Rocket => "Silnik statku",
            Fuel::Magic => "Magiczne źródło",
        }
    }
}

fn one() -> f32 {
    1.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u32,
    pub kind: Kind,
    /// Lewy gorny rog i rozmiar.
    pub at: V2,
    pub size: V2,
    /// Pompy i zawory: 0 w prawo, 1 w dol, 2 w lewo, 3 w gore.
    #[serde(default)]
    pub rot: u8,
    /// Odbicie w poziomie; pompa i zawor wtedy tlocza w druga strone.
    #[serde(default)]
    pub flip: bool,
    /// Wydajnosc pompy albo zaworu wzgledem gotowca.
    #[serde(default = "one")]
    pub power: f32,
    #[serde(default)]
    pub fuel: Fuel,
    /// Wzbogacenie paliwa w rdzeniu [%]; 0 oznacza zwykle dla tego reaktora.
    #[serde(default, skip_serializing_if = "plain")]
    pub enrich: f32,
    /// Material koszulek paliwa.
    #[serde(default, skip_serializing_if = "usual")]
    pub clad: Clad,
    /// RBMK: prety bez grafitowych koncowek.
    #[serde(default, skip_serializing_if = "no")]
    pub blunt: bool,
}

fn usual(c: &Clad) -> bool {
    *c == Clad::default()
}
fn no(b: &bool) -> bool {
    !*b
}
fn plain(e: &f32) -> bool {
    *e == 0.0
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Port {
    Steam,
    Relief,
    Feed,
    In,
    Out,
    Drain,
    Cold,
    Hot,
    Water,
}

pub struct Socket {
    pub port: Port,
    pub at: V2,
    pub dir: V2,
}

impl Kind {
    pub const ALL: [Kind; 27] =
        [Vessel, Pool, Containment, Lid, Core, Pump, Valve, Relief, Injection, Turbine, Generator, Condenser, Exchanger, Tower, Sea, Boiler, Pressurizer, Wall, Diesel, Battery, Accumulator, Filter, Tank, Shield, Reflector, Nozzle, Turbopump];
    pub fn name(self) -> &'static str {
        match self {
            Vessel => "Zbiornik ciśnieniowy",
            Pool => "Basen",
            Containment => "Obudowa bezpieczeństwa",
            Lid => "Pokrywa",
            Core => "Rdzeń z prętami",
            Pump => "Pompa",
            Valve => "Zawór",
            Relief => "Zawór bezpieczeństwa",
            Injection => "Wtrysk awaryjny",
            Turbine => "Turbina",
            Generator => "Generator",
            Condenser => "Skraplacz",
            Exchanger => "Wymiennik ciepła",
            Tower => "Chłodnia",
            Sea => "Czerpnia morska",
            Boiler => "Wytwornica pary",
            Pressurizer => "Stabilizator ciśnienia",
            Wall => "Ściana",
            Diesel => "Generator awaryjny",
            Battery => "Akumulatory",
            Accumulator => "Zbiornik pod azotem",
            Filter => "Filtr upustu",
            Tank => "Zbiornik wodoru",
            Shield => "Tarcza",
            Reflector => "Reflektor z bębnami",
            Nozzle => "Dysza",
            Turbopump => "Turbopompa",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Vessel => "Stalowy zbiornik na rdzeń, wodę i parę. Im większy, tym wolniej wszystko się dzieje.",
            Pool => "Otwarty basen. Ciśnienie jest zawsze atmosferyczne, więc nie ma co wybuchnąć.",
            Containment => "Szczelny budynek z basenem na dnie. Zatrzymuje parę z wycieku. W małym ciśnienie rośnie szybciej.",
            Lid => "Ciężka pokrywa na reaktorze. Trzyma ciśnienie, dopóki ciśnienie jej nie podniesie.",
            Core => "Paliwo i pręty sterujące. Pręty pochłaniają neutrony i hamują reakcję.",
            Pump => "Tłoczy wodę w stronę strzałki.",
            Valve => "Zamyka rurę.",
            Relief => "Otwiera się sam, gdy ciśnienie w reaktorze jest za duże.",
            Injection => "Zapas zimnej wody na awarię. Na rurze do reaktora musi stać pompa i zawór. Rusza sam, gdy w reaktorze brakuje wody.",
            Turbine => "Para rozpręża się na łopatkach i kręci wałem.",
            Generator => "Zamienia obroty wału na prąd. Postaw go na końcu wału turbiny.",
            Condenser => "Skrapla parę po turbinie. Zimna woda płynie w rurkach w środku.",
            Exchanger => "Oddaje ciepło z jednej wody drugiej, bez mieszania.",
            Tower => "Gorąca woda spada kroplami, a powietrze ją chłodzi.",
            Sea => "Bierze zimną wodę z morza i wypuszcza ciepłą za burtę. Morze się od tego nie nagrzeje.",
            Boiler => "Woda z reaktora płynie w rurkach i gotuje drugą wodę wokół nich. Obie się nie mieszają.",
            Pressurizer => "Poduszka pary, która trzyma ciśnienie. Dzięki niej woda w reaktorze nie wrze mimo 300 °C.",
            Wall => "Dno i dwa boki tworzą naczynie na wodę. Czwarta ściana u góry zamyka je w szczelny zbiornik.",
            Diesel => "Silnik diesla, który rusza, gdy zniknie sieć. Zasila wtrysk awaryjny. Postaw go wysoko, a nie zaleje go fala.",
            Battery => "Zasilają zawory i pompę wtrysku, którą napędza para z reaktora. Większe wystarczają na dłużej. Fala im szkodzi.",
            Accumulator => "Ściśnięty gaz sam wypycha wodę do reaktora, bez prądu i bez pomp. Działa dopiero wtedy, gdy ciśnienie w reaktorze spadnie.",
            Filter => "Wypuszcza gaz z obudowy, zanim ta pęknie, i zatrzymuje prawie całą promieniotwórczość. Działa bez prądu.",
            Tank => "Ciekły wodór w temperaturze −253 °C. Na rysunku jest dużo mniejszy niż naprawdę: miałby kilkanaście metrów.",
            Shield => "Blok wolframu i lekkich pierwiastków. Zatrzymuje neutrony i promienie gamma, które leciałyby w stronę zbiornika i statku.",
            Reflector => "Beryl odbija neutrony z powrotem do rdzenia. W środku stoi dwanaście bębnów: z jednej strony mają bor, który neutrony pochłania.",
            Nozzle => "Rozpędza gorący wodór do ponad 8 km/s. Ściankę chłodzi zimny wodór płynący w rurkach.",
            Turbopump => "Tłoczy ciekły wodór. Kręci nią turbina napędzana tym samym wodorem, ogrzanym w dyszy i reflektorze.",
        }
    }
    pub fn size(self) -> V2 {
        match self {
            Vessel => [160.0, 440.0],
            Pool => [260.0, 460.0],
            Containment => [400.0, 640.0],
            Lid => [170.0, 30.0],
            Core => [90.0, 80.0],
            Pump => [50.0, 50.0],
            Valve => [50.0, 30.0],
            Relief => [50.0, 30.0],
            Injection => [90.0, 110.0],
            Turbine => [200.0, 120.0],
            Generator => [120.0, 80.0],
            Condenser => [240.0, 160.0],
            Exchanger => [160.0, 100.0],
            Tower => [220.0, 420.0],
            Sea => [140.0, 70.0],
            Boiler => [120.0, 360.0],
            Pressurizer => [70.0, 170.0],
            Wall => [200.0, WALL],
            Diesel => [100.0, 70.0],
            Battery => [80.0, 60.0],
            Accumulator => [80.0, 100.0],
            Filter => [60.0, 90.0],
            Tank => [460.0, 340.0],
            Shield => [50.0, 230.0],
            Reflector => [270.0, 260.0],
            Nozzle => [320.0, 320.0],
            Turbopump => [130.0, 80.0],
        }
    }
    /// Wstawia sie w rure.
    pub fn inline(self) -> bool {
        matches!(self, Pump | Valve | Relief)
    }
    fn sockets(self) -> &'static [(Port, V2, V2)] {
        match self {
            Vessel => &[
                (Port::Steam, [0.5, 0.0], [0.0, -1.0]),
                (Port::Relief, [1.0, 0.24], [1.0, 0.0]),
                (Port::Feed, [1.0, 0.62], [1.0, 0.0]),
                (Port::Feed, [0.0, 0.62], [-1.0, 0.0]),
                (Port::Relief, [0.0, 0.24], [-1.0, 0.0]),
            ],
            Boiler => &[
                (Port::Steam, [0.5, 0.0], [0.0, -1.0]),
                (Port::Relief, [1.0, 0.2], [1.0, 0.0]),
                (Port::Feed, [1.0, 0.5], [1.0, 0.0]),
                (Port::Hot, [0.0, 0.9], [-1.0, 0.0]),
                (Port::Cold, [0.75, 1.0], [0.0, 1.0]),
            ],
            Pressurizer => &[(Port::Drain, [0.5, 1.0], [0.0, 1.0]), (Port::Relief, [0.0, 0.12], [-1.0, 0.0])],
            Pool => &[
                (Port::Drain, [1.0, 0.30], [1.0, 0.0]),
                (Port::Feed, [1.0, 0.85], [1.0, 0.0]),
            ],
            Containment => &[(Port::Water, [0.86, 0.94], [0.0, -1.0]), (Port::Water, [0.14, 0.94], [0.0, -1.0])],
            Injection | Accumulator => &[(Port::Out, [1.0, 0.8], [1.0, 0.0])],
            Turbine => &[(Port::In, [0.0, 0.5], [-1.0, 0.0]), (Port::Out, [0.8, 0.95], [0.0, 1.0])],
            Condenser => &[
                (Port::In, [0.35, 0.0], [0.0, -1.0]),
                (Port::Drain, [0.25, 1.0], [0.0, 1.0]),
                (Port::Hot, [1.0, 0.25], [1.0, 0.0]),
                (Port::Cold, [1.0, 0.5625], [1.0, 0.0]),
                (Port::In, [0.125, 0.0], [0.0, -1.0]),
            ],
            Exchanger => &[
                (Port::In, [0.0, 0.2], [-1.0, 0.0]),
                (Port::Out, [0.0, 0.8], [-1.0, 0.0]),
                (Port::Hot, [1.0, 0.2], [1.0, 0.0]),
                (Port::Cold, [1.0, 0.8], [1.0, 0.0]),
            ],
            Tower => &[(Port::Hot, [0.18, 0.42], [-1.0, 0.0]), (Port::Cold, [0.0, 0.93], [-1.0, 0.0])],
            Sea => &[(Port::Hot, [0.75, 0.0], [0.0, -1.0]), (Port::Cold, [0.25, 0.0], [0.0, -1.0])],
            Pump | Valve | Relief => &[(Port::In, [0.0, 0.5], [-1.0, 0.0]), (Port::Out, [1.0, 0.5], [1.0, 0.0])],
            Tank => &[(Port::Drain, [0.8, 1.0], [0.0, 1.0])],
            // Rozgrzany wodor wychodzi na turbine, a stamtad wraca przed rdzen.
            Reflector => &[(Port::Hot, [0.5, 1.0], [0.0, 1.0]), (Port::Feed, [0.0, 0.8], [-1.0, 0.0])],
            Nozzle => &[(Port::In, [0.56, 1.0], [0.0, 1.0])],
            Turbopump => &[
                (Port::In, [0.0, 0.5], [-1.0, 0.0]),
                (Port::Out, [0.23, 1.0], [0.0, 1.0]),
                (Port::Hot, [0.8, 0.0], [0.0, -1.0]),
                (Port::Cold, [0.55, 0.0], [0.0, -1.0]),
            ],
            Lid | Core | Generator | Wall | Diesel | Battery | Filter | Shield => &[],
        }
    }
}

impl Item {
    pub fn socket(&self, n: usize) -> Socket {
        let (port, mut r, mut d) = self.kind.sockets()[n];
        if self.flip && !self.kind.inline() {
            r[0] = 1.0 - r[0];
            d[0] = -d[0];
        }
        if self.kind.inline() {
            // Obrot wokol srodka.
            let c = self.center();
            let half = self.size[0] / 2.0;
            let s = if r[0] < 0.5 { -1.0 } else { 1.0 };
            let u = DIRS[self.rot as usize % 4];
            return Socket { port, at: [c[0] + u[0] * half * s, c[1] + u[1] * half * s], dir: [u[0] * s, u[1] * s] };
        }
        // Przylacza trzymaja sie siatki, zeby rury szly prosto.
        let on = |v: f32| (v / SNAP).round() * SNAP;
        let at = [self.at[0] + r[0] * self.size[0], self.at[1] + r[1] * self.size[1]];
        Socket { port, at: if d[0] != 0.0 { [at[0], on(at[1])] } else { [on(at[0]), at[1]] }, dir: d }
    }
    pub fn sockets(&self) -> impl Iterator<Item = Socket> + '_ {
        (0..self.kind.sockets().len()).map(|n| self.socket(n))
    }
    pub fn center(&self) -> V2 {
        [self.at[0] + self.size[0] / 2.0, self.at[1] + self.size[1] / 2.0]
    }
    /// Zajmowany prostokat (obrocona armatura stoi).
    pub fn bounds(&self) -> [f32; 4] {
        let c = self.center();
        let s = if self.kind.inline() && self.rot % 2 == 1 { [self.size[1], self.size[0]] } else { self.size };
        [c[0] - s[0] / 2.0, c[1] - s[1] / 2.0, c[0] + s[0] / 2.0, c[1] + s[1] / 2.0]
    }
    pub fn holds(&self, p: V2) -> bool {
        let b = self.bounds();
        p[0] >= b[0] && p[1] >= b[1] && p[0] <= b[2] && p[1] <= b[3]
    }
    pub fn within(&self, o: &Item) -> bool {
        o.holds(self.center())
    }
    /// Czy miesci sie w calosci.
    fn inside(&self, o: &Item) -> bool {
        let (a, b) = (self.bounds(), o.bounds());
        a[0] >= b[0] && a[1] >= b[1] && a[2] <= b[2] && a[3] <= b[3]
    }
}

pub const DIRS: [V2; 4] = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];

/// Koniec rury: element i numer przylacza.
pub type End = (u32, usize);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pipe {
    pub id: u32,
    pub from: End,
    pub to: End,
    /// Punkty, przez ktore rura ma przejsc.
    #[serde(default)]
    pub via: Vec<V2>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub name: String,
    pub unit: f32,
    pub items: Vec<Item>,
    pub pipes: Vec<Pipe>,
    /// Zmieniona automatyka i paliwo, dla ktorego ja ulozono. Brak oznacza ustawienia fabryczne.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<(Fuel, Vec<Rule>)>,
    /// Program gracza.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<Program>,
    /// Okret: przedzial miedzy grodziami [lewo, gora, prawo, dol], w ktorym ma sie zmiescic elektrownia.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hull: Option<[f32; 4]>,
    /// Warsztat z samouczka: tylko jeden element, reszta jest magiczna.
    #[serde(skip)]
    pub bench: Option<Rig>,
    /// Ktora wersja gry zapisala projekt. Starsze zapisy nie maja tego pola.
    #[serde(default)]
    pub age: u32,
}
/// Od tej wersji na rurze wtrysku stoja pompa i zawor.
const AGE: u32 = 1;
impl Default for Plan {
    fn default() -> Self {
        Plan { name: String::new(), unit: 0.0, items: vec![], pipes: vec![], rules: None, program: None, hull: None, bench: None, age: AGE }
    }
}

/// Ile okretu widac dookola silowni w zwyklym widoku: kawalek wyrzutni, morze nad kadlubem, glowna turbina i dno.
pub const SHIP: [f32; 4] = [120.0, 145.0, 620.0, 60.0];
/// Ile caly okret wystaje poza silownie: dziob, maszty, sruba, dno. Na 720 jednostek wysokosci kadluba.
/// Razem 170 m, tyle co prawdziwy okret typu Ohio.
pub const LONG: [f32; 4] = [6020.0, 440.0, 2870.0, 60.0];
/// Jaka czesc wody obiegu pierwotnego jest w rurkach i komorach wytwornicy; reszta w zbiorniku i rurach. Przyjete.
/// Przy malej mocy woda w skraplaczu BWR opada o ok. 7%. Pompa zasilajaca, ktora potrzebuje wiecej niz tyle zapasu, wtedy zassie powietrze.
const LOW: f64 = 0.92;
const SHARE: f64 = 0.4;
/// Grubosc kadluba.
pub const PLATE: f32 = 18.0;

/// Ile betonowy szyb reaktora z kulami wystaje poza jego zbiornik.
pub const SHAFT: [f32; 4] = [78.0, -30.0, 46.0, 74.0];

/// Do czego sluzy ciag rur.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Main,
    Exhaust,
    Feed,
    Hot,
    Cold,
    Relief,
    Bypass,
    Injection,
    /// Woda ze zbiornika pod azotem.
    Reserve,
    PoolOut,
    PoolIn,
    /// Obieg pierwotny PWR: goraca i zimna nitka oraz rura do stabilizatora.
    HotLeg,
    ColdLeg,
    Surge,
    /// Silnik statku: ciekly wodor przed pompa i za nia, gaz na turbine i z turbiny do rdzenia.
    Suction,
    Propellant,
    Drive,
    Spent,
    None,
}

/// Rury polaczone armatura w jeden ciag, ulozone tak, jak zwykle plynie woda.
#[derive(Clone, Debug)]
pub struct Chain {
    pub role: Role,
    /// Rura i czy narysowano ja zgodnie z kierunkiem ciagu.
    pub pipes: Vec<(u32, bool)>,
    /// Armatura i czy jej strzalka zgadza sie z kierunkiem ciagu.
    pub gear: Vec<(u32, bool)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Good,
    Warn,
    Bad,
}

/// Co nie pozwala na wiecej pradu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Brake {
    Core,
    Fuel,
    Turbine,
    Condenser,
    Cooling,
    Tower,
    Feed,
    /// Pompa obiegowa albo dmuchawa helu.
    Ring,
    Boiler,
    Generator,
}

/// Przewidywana praca pelna moca, gdy wszystko sie juz nagrzeje.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Output {
    /// Prad [MW]. Zero: reaktor sie wylaczy albo nie ma generatora. Przy za slabym paliwie bedzie go mniej.
    pub mw: f64,
    /// Tyle daloby sie miec z tego rdzenia, gdyby reszta za nim nadazala.
    pub best: f64,
    pub brake: Brake,
}

/// Wynik sprawdzenia projektu.
#[derive(Clone, Debug)]
pub struct Check {
    pub chains: Vec<Chain>,
    pub notes: Vec<(Level, String)>,
    pub spec: Option<Spec>,
    pub cooling: f64,
    /// Zimna woda wchodzi od gory.
    pub top: bool,
    pub feed: bool,
    pub relief: bool,
    pub bypass: bool,
    pub injection: bool,
    pub generator: bool,
    /// Zwykly zawor na rurze parowej.
    pub valve: bool,
    /// Jaka czesc ciepla rdzenia odbiora turbina, skraplacz, pompa chlodzaca i chlodnia (1 = cale, tak jak w gotowym projekcie).
    pub room: [f64; 4],
    /// To samo dla obiegu pierwotnego: pompa obiegowa i wytwornica. Nic, gdy obieg nie jest gotowy albo reaktora nie chlodzi woda pod cisnieniem.
    pub ring: Option<[f64; 2]>,
    /// Pompy, ktorymi da sie sterowac.
    pub pumps: Vec<Motor>,
    /// Zasilanie awaryjne, zbiorniki pod azotem i filtry; czy jest drugi wtrysk.
    pub units: Vec<Unit>,
    pub spare: bool,
    /// Zbiorniki wtrysku, z ktorych woda dojdzie do reaktora.
    pub lines: Vec<Line>,
    /// Azot da sie odciac: na jego rurze stoi zawor.
    pub shut: bool,
    /// Automatyka ulozona przez gracza.
    pub rules: Option<Vec<Rule>>,
    pub program: Option<Program>,
    /// Policzone raz, bo pyta o to kazda klatka.
    output: std::sync::OnceLock<Option<Output>>,
}

impl Brake {
    /// Dlaczego przez to brakuje pradu. O rdzeniu mowi ekran, bo zna liczby.
    pub fn why(self, gas: bool) -> &'static str {
        match self {
            Brake::Core => "",
            Brake::Fuel => "Paliwo jest za słabe, żeby utrzymać pełną moc.",
            Brake::Turbine => "Turbina jest za mała: nie przyjmie całej pary z reaktora.",
            Brake::Condenser => "Skraplacz jest za mały: nie nadąża studzić pary, więc słabnie próżnia za turbiną.",
            Brake::Cooling => "Pompa chłodząca nie nadąża: woda w skraplaczu jest za ciepła i słabnie próżnia za turbiną.",
            Brake::Tower => "Chłodnia jest za mała: do skraplacza wraca za ciepła woda i słabnie próżnia za turbiną.",
            Brake::Feed => "Pompa zasilająca nie nadąża: wody ubywa szybciej, niż przybywa.",
            Brake::Ring if gas => "Dmuchawa jest za słaba: hel nie zabierze całego ciepła z kul.",
            Brake::Ring => "Pompa obiegowa jest za słaba: woda nie zabierze całego ciepła z rdzenia.",
            Brake::Boiler => "Wytwornica pary jest za mała: nie odbierze całego ciepła z reaktora.",
            Brake::Generator => "Generator nie stoi na wale turbiny, więc prądu nie będzie.",
        }
    }
}

impl Check {
    pub fn ready(&self) -> bool {
        self.spec.is_some() && self.notes.iter().all(|n| n.0 != Level::Bad)
    }
    pub fn plant(&self) -> Option<Plant> {
        let mut p = Plant::fitted(self.spec.filter(|_| self.ready())?, self.fit());
        p.cooling = self.fit().cooling;
        // Pompa stojaca nad woda tez sie kreci, tyle ze w powietrzu.
        p.cooling_set = if self.pumps.iter().any(|p| p.of == Circle::Cool && p.need > 1.0) { 1.0 } else { self.cooling };
        p.feed_on = self.feed;
        // Zbiornik z helem ma wlasny zawor. Nie widac go na rysunku, wiec nie ma tez przelacznika.
        p.relief_ok = self.relief || p.spec.gas.is_some();
        p.bypass_stuck = !self.bypass;
        p.injection_ok = self.injection;
        p.generator = self.generator;
        p.main_valve = self.valve;
        p.pumps = self.pumps.clone();
        p.backup.units = self.units.clone();
        p.backup.spare = self.spare;
        p.backup.lines = self.lines.clone();
        if let Some(r) = &self.rules { p.rules = r.clone() }
        Some(p)
    }
    /// Co zatrzyma elektrownie na pelnej mocy, choc wszystko jest polaczone.
    fn limits(&self, k: &Spec) -> Vec<(Level, &'static str)> {
        let (fit, mut v) = (self.fit(), vec![]);
        let b = k.balance(fit);
        let weak = !b.fed && fit.feed > 0.0 && b.flow / fit.feed.max(1.0e-3) > 1.3 && b.flow < 1.3;
        if weak { v.push("Pompa zasilająca jest za słaba na pełną moc") }
        if b.p.is_none() || !b.fed && !weak && fit.feed > 0.0 { v.push("Turbina za mała dla tego rdzenia") }
        if b.cold.is_none() && self.cooling > 0.0 { v.push("Skraplacz i chłodnia nie odbiorą tyle ciepła: próżnia będzie za słaba i turbina może stanąć") }
        // Pompa i wytwornica dzialaja razem, wiec winna jest kazda, ktora nie dorosla do rdzenia.
        if let Some([pump, boiler]) = self.ring.filter(|_| b.p.is_some() && b.water.is_none()) {
            if pump < 0.99 { v.push("Pompa obiegowa za słaba dla tego rdzenia: woda w reaktorze będzie za gorąca") }
            if boiler < 0.99 { v.push("Wytwornica pary za mała dla tego rdzenia: woda w reaktorze będzie za gorąca") }
        }
        v.into_iter().map(|s| (Level::Warn, s)).collect()
    }
    /// Ile pradu da ta elektrownia i co ja ogranicza. Te same wzory co w modelu, tylko rozwiazane od razu.
    pub fn output(&self) -> Option<Output> {
        *self.output.get_or_init(|| self.foresee())
    }
    /// Prad, ktory elektrownia utrzyma przez wiele godzin. Zero: automat ja wylaczy.
    fn steady(k: Spec, fit: Fit, bed: Option<&Plant>) -> f64 {
        let b = k.balance(fit);
        if b.p.is_none() || !b.fed || b.cold.is_none() || bed.is_none() && k.primary.is_some() && b.water.is_none() { return 0.0 }
        match bed.map_or(1.0, |p| p.lasting(&k, fit)) {
            0.0 => 0.0,
            1.0 => b.mw,
            n => Spec { rated: n * k.rated, ..k }.balance(fit).mw,
        }
    }
    fn foresee(&self) -> Option<Output> {
        let k = self.spec.filter(|k| self.ready() && k.turbine && !k.magic && !k.ship)?;
        let fit = self.fit();
        // Zloze kul uklada sie tak samo dla kazdej reszty elektrowni, wiec wystarczy raz.
        let bed = k.gas.map(|_| Plant::new(k));
        // Element, ktorego nie brakuje, niczego nie zmienia, a zloze liczy sie dlugo: te same dane licza sie raz.
        let known = std::cell::RefCell::new(Vec::<([f64; 8], f64)>::new());
        // Moc z tym, co jest na rysunku; elementy spoza `poor` dorastaja do rdzenia.
        let go = |poor: &dyn Fn(Brake) -> bool| {
            let (mut k, mut fit) = (k, fit);
            let lack = |b: Brake, v: f64| if poor(b) || v <= 0.0 { 1.0 } else { v.min(1.0) };
            k.steam /= lack(Brake::Turbine, fit.room[0]);
            k.film /= lack(Brake::Condenser, fit.room[1]);
            let pump = lack(Brake::Cooling, fit.room[2]);
            k.coolant /= pump;
            k.swift /= pump;
            // Chlodnia dorasta razem z pompa.
            k.draft = 1.0 - (1.0 - k.draft).powf(pump / lack(Brake::Tower, fit.room[3]));
            if !poor(Brake::Cooling) { fit.cooling = 1.0 }
            if !poor(Brake::Feed) { fit.feed = 1.0 }
            if !poor(Brake::Ring) { fit.recirc = 1.0 }
            if let Some((l, r)) = k.primary.as_mut().zip(self.ring) { l.ua /= lack(Brake::Boiler, r[1]) }
            let key = [k.steam, k.film, k.coolant, k.draft, k.primary.map_or(0.0, |l| l.ua), fit.cooling, fit.feed, fit.recirc];
            if let Some(x) = known.borrow().iter().find(|x| x.0 == key) { return x.1 }
            let mw = Check::steady(k, fit, bed.as_ref());
            known.borrow_mut().push((key, mw));
            mw
        };
        let (mw, best) = (go(&|_| true), go(&|_| false));
        if !self.generator { return Some(Output { mw: 0.0, best, brake: Brake::Generator }) }
        if k.reserve() <= 0.0 { return Some(Output { mw, best, brake: Brake::Fuel }) }
        if mw >= 0.995 * best { return Some(Output { mw, best, brake: Brake::Core }) }
        let all = [Brake::Turbine, Brake::Condenser, Brake::Cooling, Brake::Tower, Brake::Feed, Brake::Ring, Brake::Boiler];
        // Winny jest ten, po ktorego powiekszeniu przybedzie najwiecej pradu.
        let (gain, one) = all.map(|b| (go(&|x| x != b) - mw, b)).into_iter().reduce(|a, b| if b.0 > a.0 { b } else { a }).unwrap();
        if gain > 0.005 * best { return Some(Output { mw, best, brake: one }) }
        // Zaden nie pomoze sam. Dokladamy wiec braki po kolei: pierwszy, z ktorym robi sie zle, trzeba usunac i tak.
        let mut kept = vec![];
        for b in all {
            kept.push(b);
            if go(&|x| kept.contains(&x)) < 0.995 * best { return Some(Output { mw, best, brake: b }) }
        }
        Some(Output { mw, best, brake: Brake::Core })
    }
    /// Jak rdzen ma sie do turbiny, chlodzenia i pomp.
    pub fn fit(&self) -> Fit {
        let share = |of: Circle| {
            let mut all = self.pumps.iter().filter(|p| p.of == of).map(|p| if p.need > 1.0 { 0.0 } else { p.power }).peekable();
            if all.peek().is_some() { all.sum::<f64>().clamp(0.0, 1.0) } else { 1.0 }
        };
        // Przeplyw chlodzenia przy wszystkich pompach jest juz w danych elektrowni.
        let all: f64 = self.pumps.iter().filter(|p| p.of == Circle::Cool).map(|p| p.power).sum();
        let cooling = if all > 0.0 { self.cooling * (self.pumps.iter().filter(|p| p.of == Circle::Cool && p.need <= 1.0).map(|p| p.power).sum::<f64>() / all).clamp(0.0, 1.0) } else { self.cooling };
        Fit { room: self.room, recirc: share(Circle::Recirc), feed: if self.feed { share(Circle::Feed) } else { 0.0 }, cooling, bypass: self.bypass }
    }
    /// Co zostanie, gdy zepsuje sie ta pompa.
    pub fn without(&self, id: u32) -> Option<&'static str> {
        self.spec?;
        let x = self.pumps.iter().find(|p| p.id == id && p.of != Circle::Basin)?;
        let rest: f64 = self.pumps.iter().filter(|p| p.of == x.of && p.id != id && p.need <= 1.0).map(|p| p.power).sum();
        // W chlodzeniu liczy sie to, ile wody trzeba skraplaczowi.
        let all: f64 = self.pumps.iter().filter(|p| p.of == x.of).map(|p| p.power).sum();
        let part = if x.of == Circle::Cool { rest / all.min(1.0).max(0.01) } else { rest };
        Some(if part <= 0.05 {
            "Jest w tym obiegu jedyna. Gdy się zepsuje, reaktor się wyłączy."
        } else if part >= 0.98 {
            "Gdy się zepsuje, pozostałe wystarczą do pełnej mocy."
        } else if x.of == Circle::Cool {
            "Gdy się zepsuje, reaktor popracuje dalej, ale prądu może być trochę mniej."
        } else {
            "Gdy się zepsuje przy dużej mocy, pozostałe mogą nie wystarczyć i reaktor się wyłączy. Czasem ratuje go szybkie zmniejszenie mocy."
        })
    }
    pub fn role(&self, pipe: u32) -> (Role, bool) {
        self.chains.iter().find_map(|c| c.pipes.iter().find(|p| p.0 == pipe).map(|p| (c.role, p.1))).unwrap_or((Role::None, true))
    }
    /// Czy przed ta rura jest w ciagu armatura danego rodzaju.
    pub fn behind(&self, plan: &Plan, pipe: u32, kind: Kind) -> bool {
        self.chains.iter().any(|c| c.pipes.iter().position(|p| p.0 == pipe).is_some_and(|n| c.gear[..n.min(c.gear.len())].iter().any(|g| plan.item(g.0).is_some_and(|i| i.kind == kind))))
    }
    /// Ktora czesc ciagu zajmuje ta rura, 0..1.
    pub fn span(&self, pipe: u32) -> [f32; 2] {
        let at = self.chains.iter().find_map(|c| Some((c.pipes.iter().position(|p| p.0 == pipe)?, c.pipes.len())));
        at.map_or([0.0, 1.0], |(k, n)| [k as f32 / n as f32, (k + 1) as f32 / n as f32])
    }
    pub fn gear(&self, id: u32) -> (Role, bool) {
        self.chains.iter().find_map(|c| c.gear.iter().find(|p| p.0 == id).map(|p| (c.role, p.1))).unwrap_or((Role::None, true))
    }
}

/// Lamana z katow prostych: wychodzi z przylacza prosto i tak samo wchodzi w drugie.
pub fn route(a: &Socket, b: &Socket, via: &[V2]) -> Vec<V2> {
    let stub = 20.0;
    let out = |s: &Socket| [s.at[0] + s.dir[0] * stub, s.at[1] + s.dir[1] * stub];
    let mut pts = vec![a.at];
    let mut p = out(a);
    let mut dir = a.dir;
    pts.push(p);
    let goals: Vec<V2> = via.iter().copied().chain([out(b)]).collect();
    for (i, &q) in goals.iter().enumerate() {
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        if dx.abs() > 0.5 && dy.abs() > 0.5 {
            let along_x = if dir[0] != 0.0 { dx * dir[0] > 0.0 } else { dy * dir[1] < 0.0 };
            // Na koncu lepiej wejsc od strony przylacza niz zawracac na nim.
            let last = i + 1 == goals.len();
            let along_x = if last && b.dir[0] != 0.0 && !(along_x && dx * b.dir[0] < 0.0) { false } else { along_x };
            let c = if along_x { [q[0], p[1]] } else { [p[0], q[1]] };
            pts.push(c);
            p = c;
        }
        dir = if (q[0] - p[0]).abs() > 0.5 { [(q[0] - p[0]).signum(), 0.0] } else if (q[1] - p[1]).abs() > 0.5 { [0.0, (q[1] - p[1]).signum()] } else { dir };
        pts.push(q);
        p = q;
    }
    pts.push(b.at);
    // Bez powtorzen i punktow w srodku prostej.
    let mut i = 1;
    while i + 1 < pts.len() {
        let (u, v, w) = (pts[i - 1], pts[i], pts[i + 1]);
        let straight = (u[0] - v[0]).abs() < 0.5 && (v[0] - w[0]).abs() < 0.5 || (u[1] - v[1]).abs() < 0.5 && (v[1] - w[1]).abs() < 0.5;
        if straight { pts.remove(i); i = i.max(2) - 1 } else { i += 1 }
    }
    // Zakret przy samym przylaczu albo juz za sciana elementu: kolanko odsuwa sie od niego.
    for s in [a, b] {
        let n = pts.len();
        let k = if s.dir[0] != 0.0 { 0 } else { 1 };
        if n > 3 && (pts[1][k] - s.at[k]) * s.dir[k] < stub { let q = out(s)[k]; (pts[1][k], pts[2][k]) = (q, q) }
        pts.reverse();
    }
    pts
}

/// Czy prostokaty na siebie zachodza.
fn touch(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}
/// Jaka czesc zapasu musi byc w zbiorniku wtrysku, zeby siegala pompy na wysokosci `y`. Pelny ma lustro na jednej piatej wysokosci, a pusty przy wylocie.
fn intake(t: &Item, y: f32) -> f64 {
    ((t.at[1] + OUT * t.size[1] - y) / ((OUT - FULL) * t.size[1])).max(0.0) as f64
}
/// Gdzie jest lustro pelnego zbiornika wtrysku i gdzie jego wylot, liczac od gory.
pub const FULL: f32 = 0.2;
pub const OUT: f32 = 0.8;

/// Odleglosc punktu od odcinka.
pub fn dist(p: V2, a: V2, b: V2) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-3)).clamp(0.0, 1.0);
    (a[0] + dx * t - p[0]).hypot(a[1] + dy * t - p[1])
}

impl Plan {
    pub fn item(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }
    pub fn item_mut(&mut self, id: u32) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }
    pub fn first(&self, k: Kind) -> Option<&Item> {
        // Obok reaktora moze stac jeszcze pusty zbiornik, wiec pierwszenstwo ma ten z rdzeniem.
        let home = if k == Vessel { self.items.iter().find(|i| i.kind == k && self.hot(i)) } else { None };
        home.or_else(|| self.items.iter().find(|i| i.kind == k))
    }
    /// Czy w zbiorniku stoi rdzen.
    pub fn hot(&self, v: &Item) -> bool {
        self.items.iter().any(|c| c.kind == Core && c.within(v))
    }
    /// Zbiornik bez rdzenia i bez rur: mozna go czyms wypelnic.
    pub fn hollow(&self, i: &Item) -> bool {
        i.kind == Vessel && !self.hot(i) && self.pipes.iter().all(|p| p.from.0 != i.id && p.to.0 != i.id)
    }
    /// Czym stanie sie pusty zbiornik `i` z taka zawartoscia.
    pub fn turns(&self, i: &Item, f: Fill) -> Kind {
        let fuel = self.first(Core).map(|c| c.fuel);
        match f {
            Fill::Heater => Pressurizer,
            Fill::Gas => Accumulator,
            Fill::Pump => Injection,
            Fill::Coil if fuel == Some(Fuel::Pool) => Exchanger,
            // Bez drugiego obiegu nie ma czego gotowac, wiec zostaje skraplanie.
            Fill::Coil if i.size[1] > i.size[0] && fuel.is_none_or(|f| f.spec().primary.is_some()) => Boiler,
            Fill::Coil => Condenser,
        }
    }
    /// Wklada cos do pustego zbiornika i zamienia go w gotowy element.
    pub fn stuff(&mut self, id: u32, f: Fill) -> Option<Kind> {
        let i = self.item(id).filter(|i| self.hollow(i))?;
        let (kind, c) = (self.turns(i, f), i.center());
        // Przylacza od razu patrza w strone reaktora.
        let side = self.items.iter().find(|i| i.kind == Vessel && self.hot(i)).map_or(0.0, |v| c[0] - v.center()[0]);
        let old = i.clone();
        self.items.retain(|i| i.id != id);
        // Dodany od nowa, zeby trafil na wlasciwa warstwe rysunku.
        let new = self.add(kind, old.at);
        let i = self.item_mut(new)?;
        (i.id, i.size, i.fuel) = (id, old.size, old.fuel);
        i.flip = match kind { Injection | Accumulator => side > 0.0, Boiler => side < 0.0, _ => false };
        if kind == Injection { self.outfit(id) }
        Some(kind)
    }
    /// Pompa i zawor od razu przy wylocie nowego wtrysku. Reaktor laczy gracz.
    fn outfit(&mut self, id: u32) {
        let Some(s) = self.end((id, 0)) else { return };
        // W bok od wylotu, a gdy tam cos stoi, to w dol albo w gore.
        let ways = [[s.dir; 2], [s.dir, [0.0, 1.0]], [s.dir, [0.0, -1.0]]];
        let spots = ways.map(|w| {
            let on = |d: f32, k: Kind| {
                let (a, b) = if w[0] == w[1] { (d, 0.0) } else { (30.0, d - 5.0) };
                let c = [s.at[0] + w[0][0] * a + w[1][0] * b, s.at[1] + w[0][1] * a + w[1][1] * b];
                let rot = DIRS.iter().position(|&x| x == w[1]).unwrap() as u8;
                Item { id: 0, kind: k, at: [c[0] - k.size()[0] / 2.0, c[1] - k.size()[1] / 2.0], size: k.size(), rot, flip: false, power: 1.0, fuel: Fuel::default(), enrich: 0.0, clad: Clad::default(), blunt: false }
            };
            [on(45.0, Pump), on(105.0, Valve)]
        });
        let busy = |g: &[Item; 2]| g.iter().filter(|g| self.items.iter().any(|i| i.kind != Containment && i.id != id && touch(g.bounds(), i.bounds()))).count();
        let [pump, valve] = spots.iter().min_by_key(|g| busy(g)).unwrap().clone().map(|g| {
            let new = self.add(g.kind, g.at);
            self.item_mut(new).unwrap().rot = g.rot;
            new
        });
        self.join((id, 0), (pump, 0), &[]);
        self.join((pump, 1), (valve, 0), &[]);
    }
    /// Zbiornik z woda awaryjna, od ktorego idzie ten ciag rur.
    fn tank(&self, c: &Chain) -> Option<u32> {
        c.pipes.iter().filter_map(|q| self.pipes.iter().find(|p| p.id == q.0)).flat_map(|p| [p.from.0, p.to.0]).find(|&e| self.item(e).is_some_and(|i| matches!(i.kind, Injection | Accumulator)))
    }
    /// Pompy na rurach wody awaryjnej: maja wspolny przelacznik wtrysku, wiec nie dostaja numerow.
    pub fn standby(&self) -> Vec<u32> {
        self.chains().iter().filter(|c| self.tank(c).is_some()).flat_map(|c| &c.gear).map(|g| g.0).filter(|&g| self.item(g).is_some_and(|i| i.kind == Pump)).collect()
    }
    /// Pompa albo zawor na rurze takiego zbiornika: kupuje sie je razem z nim.
    pub fn kit(&self, id: u32) -> bool {
        self.chains().iter().any(|c| c.gear.iter().any(|g| g.0 == id) && self.tank(c).is_some())
    }
    /// Dostawia na rurze zbiornika to, czego brakuje: wtryskowi pompe i zawor, a zbiornikowi pod azotem zawor.
    pub fn arm(&mut self, tank: u32) {
        let Some(t) = self.item(tank).cloned() else { return };
        for k in [Pump, Valve] {
            if k == Pump && t.kind != Injection { continue }
            let find = |p: &Plan| p.chains().into_iter().find(|c| matches!(c.role, Role::Injection | Role::Reserve) && p.tank(c) == Some(tank));
            let Some(c) = find(self) else { return };
            let has = |p: &Plan, c: &Chain| c.gear.iter().any(|g| p.item(g.0).is_some_and(|i| i.kind == k));
            if !has(self, &c) {
                let Some((p, pipe, seg)) = self.spot(&t, &c, k) else { return };
                self.insert(k, p, pipe, seg);
            }
            // Pompa ma tloczyc do reaktora, chocby rura byla narysowana od konca.
            if k == Pump { for (g, f) in find(self).map_or(vec![], |c| c.gear) { if let Some(i) = self.item_mut(g).filter(|i| i.kind == Pump) { i.flip = !f } } }
        }
    }
    /// Najlepsze miejsce na pompe albo zawor na tej rurze: wolne, a pompa nisko i blisko zbiornika.
    fn spot(&self, t: &Item, c: &Chain, k: Kind) -> Option<(V2, u32, usize)> {
        let half = k.size().map(|v| v / 2.0);
        let mut best: Option<(f32, (V2, u32, usize))> = None;
        let (mut gone, mut pumped) = (0.0, false);
        for (n, &(id, fwd)) in c.pipes.iter().enumerate() {
            let pts = self.path(self.pipes.iter().find(|p| p.id == id)?);
            let last = pts.len() - 1;
            for m in 0..last {
                let seg = if fwd { m } else { last - 1 - m };
                let (a, b) = if fwd { (pts[seg], pts[seg + 1]) } else { (pts[seg + 1], pts[seg]) };
                let len = (b[0] - a[0]).hypot(b[1] - a[1]);
                let flat = (a[1] - b[1]).abs() < 0.5;
                let mut d = 0.0;
                while d <= len {
                    let at = [a[0] + (b[0] - a[0]) * d / len.max(1.0), a[1] + (b[1] - a[1]) * d / len.max(1.0)];
                    let h = if flat { half } else { [half[1], half[0]] };
                    let r = [at[0] - h[0], at[1] - h[1], at[0] + h[0], at[1] + h[1]];
                    // Zakret i koniec rury nie moga wypasc pod elementem.
                    let mut cost = 0.05 * (gone + d) + 60.0 * (half[0] - d.min(len - d)).max(0.0);
                    for i in &self.items {
                        let b = i.bounds();
                        if i.kind == Containment {
                            let wall = |x: f32, lo: f32, hi: f32| lo < x + WALL && hi > x - WALL;
                            if touch(r, b) && (wall(b[0], r[0], r[2]) || wall(b[2], r[0], r[2]) || wall(b[1], r[1], r[3]) || wall(b[3], r[1], r[3])) { cost += 400.0 }
                        } else if touch(r, b) { cost += 1000.0 }
                    }
                    cost += 50.0 * self.pipes.iter().filter(|p| p.id != id && self.path(p).windows(2).any(|s| touch(r, [s[0][0].min(s[1][0]), s[0][1].min(s[1][1]), s[0][0].max(s[1][0]), s[0][1].max(s[1][1])]))).count() as f32;
                    if k == Pump { cost += if intake(t, at[1]) >= 1.0 { 3000.0 } else { 200.0 * intake(t, at[1]) as f32 } }
                    if k == Valve && t.kind == Injection && !pumped { cost += 30.0 }
                    if best.as_ref().is_none_or(|x| cost < x.0) { best = Some((cost, (at, id, seg))) }
                    d += SNAP;
                }
                gone += len;
            }
            pumped |= c.gear.get(n).is_some_and(|g| self.item(g.0).is_some_and(|i| i.kind == Pump));
        }
        best.map(|b| b.1)
    }
    pub fn fresh(&self) -> u32 {
        self.items.iter().map(|i| i.id).chain(self.pipes.iter().map(|p| p.id)).max().unwrap_or(0) + 1
    }
    pub fn add(&mut self, kind: Kind, at: V2) -> u32 {
        let id = self.fresh();
        self.items.push(Item { id, kind, at, size: kind.size(), rot: 0, flip: false, power: 1.0, fuel: Fuel::default(), enrich: 0.0, clad: Clad::default(), blunt: false });
        // Wieksze pojemniki leza pod spodem.
        self.items.sort_by_key(|i| match i.kind {
            Containment => 0,
            Vessel | Pool | Boiler | Reflector => 1,
            Lid | Core => 2,
            Pump | Valve | Relief => 4,
            _ => 3,
        });
        id
    }
    /// Sciany naczynia: dno, lewa i prawa.
    pub fn walls(b: [f32; 4]) -> [Item; 3] {
        let (w, h) = (b[2] - b[0], b[3] - b[1]);
        [([b[0], b[3] - WALL], [w, WALL]), ([b[0], b[1]], [WALL, h]), ([b[2] - WALL, b[1]], [WALL, h])]
            .map(|(at, size)| Item { id: 0, kind: Wall, at, size, rot: 0, flip: false, power: 1.0, fuel: Fuel::default(), enrich: 0.0, clad: Clad::default(), blunt: false })
    }
    /// Gdy dno i dwa boki sie stykaja, robi z nich naczynie; z gorna sciana jest szczelne.
    pub fn enclose(&mut self) -> Option<u32> {
        const NEAR: f32 = 25.0;
        let close = |a: f32, b: f32| (a - b).abs() <= NEAR;
        let (flat, tall): (Vec<Item>, Vec<Item>) = self.items.iter().filter(|i| i.kind == Wall).cloned().partition(|i| i.size[0] > i.size[1]);
        // Gorna sciana polozona na gotowym, jeszcze niepodlaczonym naczyniu tez je zamyka.
        for t in &flat {
            let b = t.bounds();
            let open = self.items.iter().find(|p| p.kind == Pool && { let q = p.bounds(); close(b[0], q[0]) && close(b[2], q[2]) && close(t.center()[1], q[1]) });
            let Some(id) = open.map(|p| p.id).filter(|&id| self.pipes.iter().all(|q| q.from.0 != id && q.to.0 != id)) else { continue };
            self.item_mut(id).unwrap().kind = Vessel;
            self.items.retain(|i| i.id != t.id);
            return Some(id);
        }
        for f in &flat {
            let b = f.bounds();
            let side = |x: f32| tall.iter().find(|w| close(w.center()[0], x) && close(w.bounds()[3], b[3])).cloned();
            let (Some(l), Some(r)) = (side(b[0]), side(b[2])) else { continue };
            if l.id == r.id { continue }
            // Woda przelewa sie przez nizszy bok.
            let (x0, y0, x1, y1) = (l.at[0], l.at[1].max(r.at[1]), r.bounds()[2], b[3]);
            if x1 - x0 < 40.0 || y1 - y0 < 40.0 { continue }
            let top = flat.iter().find(|t| { let q = t.bounds(); t.id != f.id && close(q[0], x0) && close(q[2], x1) && close(t.center()[1], y0) }).map(|t| t.id);
            let used = [Some(f.id), Some(l.id), Some(r.id), top];
            self.items.retain(|i| !used.contains(&Some(i.id)));
            let id = self.add(if top.is_some() { Vessel } else { Pool }, [x0, y0]);
            let i = self.item_mut(id).unwrap();
            (i.size, i.fuel) = ([x1 - x0, y1 - y0], f.fuel);
            return Some(id);
        }
        None
    }
    pub fn join(&mut self, from: End, to: End, via: &[V2]) -> u32 {
        let id = self.fresh();
        self.pipes.push(Pipe { id, from, to, via: via.to_vec() });
        id
    }
    pub fn remove(&mut self, id: u32) {
        // Wyjecie pompy z rury zostawia cala rure.
        if self.item(id).is_some_and(|i| i.kind.inline()) {
            let near: Vec<Pipe> = self.pipes.iter().filter(|p| p.from.0 == id || p.to.0 == id).cloned().collect();
            if let [a, b] = &near[..] {
                let (enda, mut va) = if a.to.0 == id { (a.from, a.via.clone()) } else { (a.to, a.via.iter().rev().copied().collect()) };
                let (endb, vb) = if b.from.0 == id { (b.to, b.via.clone()) } else { (b.from, b.via.iter().rev().copied().collect()) };
                va.extend(vb);
                self.join(enda, endb, &va);
            }
        }
        // Zbiornik z woda awaryjna schodzi z rysunku razem ze swoja pompa i zaworem.
        if self.item(id).is_some_and(|i| matches!(i.kind, Injection | Accumulator)) {
            let gone: Vec<u32> = self.chains().iter().filter(|c| self.tank(c) == Some(id)).flat_map(|c| c.gear.iter().map(|g| g.0)).collect();
            self.items.retain(|i| !gone.contains(&i.id));
            self.pipes.retain(|p| !gone.contains(&p.from.0) && !gone.contains(&p.to.0));
        }
        self.items.retain(|i| i.id != id);
        self.pipes.retain(|p| p.id != id && p.from.0 != id && p.to.0 != id);
    }
    /// Czy zimna rura dochodzi do gornego przylacza skraplacza albo wymiennika.
    pub fn enters_top(&self) -> bool {
        self.chains().iter().filter(|c| c.role == Role::Cold).filter_map(|c| c.pipes.last()).any(|&(id, f)| {
            let p = self.pipes.iter().find(|p| p.id == id).unwrap();
            let e = if f { p.to } else { p.from };
            self.end(e).is_some_and(|s| s.port == Port::Hot)
        })
    }
    /// Zamienia dolne i gorne przylacze wody chlodzacej.
    pub fn swap_entry(&mut self, id: u32) {
        let Some(i) = self.item(id) else { return };
        let find = |q: Port| i.sockets().position(|s| s.port == q);
        let (Some(h), Some(c)) = (find(Port::Hot), find(Port::Cold)) else { return };
        for p in &mut self.pipes {
            for e in [&mut p.from, &mut p.to] {
                if e.0 == id && (e.1 == h || e.1 == c) {
                    e.1 = h + c - e.1;
                }
            }
        }
    }
    pub fn end(&self, e: End) -> Option<Socket> {
        let i = self.item(e.0)?;
        (e.1 < i.kind.sockets().len()).then(|| self.plug(i, e.1))
    }
    /// Kroc na rysunku. Zbiornik ciezkiej wody jest okragly, wiec rura musi siegnac glebiej.
    pub fn plug(&self, i: &Item, n: usize) -> Socket {
        let mut s = i.socket(n);
        if i.kind == Vessel && self.first(Core).is_some_and(|c| c.fuel == Fuel::Heavy) {
            let (c, r) = (i.center(), 0.5 * i.size[0].min(i.size[1]));
            let (d, side) = (s.at[1] - c[1], (s.at[0] - c[0]).signum());
            // Tylko tam, gdzie sciana jest zaokraglona; proste boki wydluzonego zbiornika zostaja.
            let round = (d.abs() - (0.5 * i.size[1] - r)).max(0.0).min(r);
            if (s.at[0] - c[0]).abs() > 0.4 * i.size[0] { s.at[0] -= side * (r - (r * r - round * round).sqrt()) }
        }
        s
    }
    /// Kran nad czajnikiem: miejsce zaworu.
    pub fn tap(&self) -> Option<V2> {
        let b = self.first(Pool).filter(|_| self.first(Core).is_some_and(|c| c.fuel == Fuel::Magic))?.bounds();
        Some([b[0] - 0.12 * (b[2] - b[0]), b[1] - 0.16 * (b[3] - b[1])])
    }
    pub fn path(&self, p: &Pipe) -> Vec<V2> {
        match (self.end(p.from), self.end(p.to)) {
            (Some(a), Some(b)) => route(&a, &b, &p.via),
            _ => vec![],
        }
    }
    /// Rura pod punktem i kierunek odcinka.
    pub fn pipe_at(&self, p: V2, reach: f32) -> Option<(u32, usize)> {
        let mut best = (reach, None);
        for q in &self.pipes {
            for (n, s) in self.path(q).windows(2).enumerate() {
                let d = dist(p, s[0], s[1]);
                if d < best.0 {
                    best = (d, Some((q.id, n)));
                }
            }
        }
        best.1
    }
    /// Wstawia pompe albo zawor w rure: rura dzieli sie na dwie.
    pub fn insert(&mut self, kind: Kind, p: V2, pipe: u32, seg: usize) -> u32 {
        let q = self.pipes.iter().find(|q| q.id == pipe).cloned().expect("rura");
        let pts = self.path(&q);
        let (a, b) = (pts[seg], pts[seg + 1]);
        let flat = (a[1] - b[1]).abs() < 0.5;
        let c = if flat { [p[0], a[1]] } else { [a[0], p[1]] };
        let s = kind.size();
        let id = self.add(kind, [c[0] - s[0] / 2.0, c[1] - s[1] / 2.0]);
        self.item_mut(id).unwrap().rot = match (flat, if flat { b[0] > a[0] } else { b[1] > a[1] }) {
            (true, true) => 0,
            (true, false) => 2,
            (false, true) => 1,
            (false, false) => 3,
        };
        self.pipes.retain(|q| q.id != pipe);
        // Zalamania zostaja tam, gdzie byly.
        let last = pts.len() - 1;
        let first: Vec<V2> = pts[1..=seg.min(last)].iter().copied().filter(|_| seg >= 1).collect();
        let second: Vec<V2> = pts[(seg + 1).min(last)..last].to_vec();
        self.join(q.from, (id, 0), &first);
        self.join((id, 1), q.to, &second);
        id
    }

    pub fn chains(&self) -> Vec<Chain> {
        let mut out = vec![];
        let mut seen: Vec<u32> = vec![];
        for p in &self.pipes {
            if seen.contains(&p.id) {
                continue;
            }
            // Idziemy do poczatku ciagu, potem do przodu.
            let gear = |e: End| self.item(e.0).is_some_and(|i| i.kind.inline());
            let next = |e: End, not: u32| self.pipes.iter().find(|q| q.id != not && (q.from == (e.0, 1 - e.1) || q.to == (e.0, 1 - e.1)));
            let (mut cur, mut fwd) = (p, true);
            for _ in 0..self.pipes.len() {
                let start = if fwd { cur.from } else { cur.to };
                if !gear(start) { break }
                let Some(q) = next(start, cur.id) else { break };
                fwd = q.to == (start.0, 1 - start.1);
                cur = q;
            }
            let start = if fwd { cur.from } else { cur.to };
            let mut c = Chain { role: Role::None, pipes: vec![], gear: vec![] };
            let mut end;
            loop {
                if c.pipes.iter().any(|x| x.0 == cur.id) { end = start; break }
                c.pipes.push((cur.id, fwd));
                seen.push(cur.id);
                end = if fwd { cur.to } else { cur.from };
                if !gear(end) { break }
                c.gear.push((end.0, end.1 == 0));
                let Some(q) = next(end, cur.id) else { break };
                fwd = q.from == (end.0, 1 - end.1);
                cur = q;
            }
            let (role, turn) = self.role(start, end);
            c.role = role;
            if turn {
                c.pipes.reverse();
                c.gear.reverse();
                c.pipes.iter_mut().chain(c.gear.iter_mut()).for_each(|x| x.1 = !x.1);
            }
            out.push(c);
        }
        out
    }

    /// Czy polaczenie tych przylaczy ma sens. Armatura pasuje do wszystkiego.
    pub fn fits(&self, a: End, b: End) -> bool {
        let gear = |e: End| self.item(e.0).is_some_and(|i| i.kind.inline());
        a.0 != b.0 && (gear(a) || gear(b) || self.role(a, b).0 != Role::None)
    }

    fn role(&self, a: End, b: End) -> (Role, bool) {
        let side = |e: End| self.item(e.0).filter(|i| !i.kind.inline()).map(|i| (i.kind, i.socket(e.1).port));
        let (Some(a), Some(b)) = (side(a), side(b)) else { return (Role::None, false) };
        let gas = self.pebbles();
        let one = |a: (Kind, Port), b: (Kind, Port)| -> Role {
            match (a, b) {
                // Hel plynie przez kule z gory na dol, wiec goracy wychodzi dolem.
                ((Vessel, _), (Boiler, Port::Hot)) if gas => Role::HotLeg,
                ((Boiler, Port::Cold), (Vessel, _)) if gas => Role::ColdLeg,
                ((Vessel, Port::Steam | Port::Relief), (Boiler, Port::Hot)) => Role::HotLeg,
                ((Boiler, Port::Cold), (Vessel, Port::Feed)) => Role::ColdLeg,
                ((Pressurizer, Port::Drain), (Vessel, Port::Steam | Port::Relief)) => Role::Surge,
                ((Pressurizer, Port::Relief), (Containment, Port::Water)) => Role::Relief,
                ((Vessel | Boiler, Port::Steam | Port::Relief), (Turbine, Port::In)) => Role::Main,
                ((Turbine, Port::Out), (Condenser, Port::In)) => Role::Exhaust,
                ((Condenser, Port::Drain), (Vessel | Boiler, Port::Feed)) => Role::Feed,
                // Dolne i gorne przylacze wolno zamienic: woda wejdzie wtedy od gory.
                ((Condenser | Exchanger, Port::Hot | Port::Cold), (Tower | Sea, Port::Hot)) => Role::Hot,
                ((Tower | Sea, Port::Cold), (Condenser | Exchanger, Port::Hot | Port::Cold)) => Role::Cold,
                ((Vessel, Port::Steam | Port::Relief), (Containment, Port::Water)) => Role::Relief,
                ((Vessel | Boiler, Port::Steam | Port::Relief), (Condenser, Port::In)) => Role::Bypass,
                ((Injection, Port::Out), (Vessel | Pool, Port::Feed)) => Role::Injection,
                ((Accumulator, Port::Out), (Vessel, Port::Feed)) => Role::Reserve,
                ((Tank, _), (Turbopump, Port::In)) => Role::Suction,
                ((Turbopump, Port::Out), (Nozzle, _)) => Role::Propellant,
                ((Reflector, Port::Hot), (Turbopump, Port::Hot)) => Role::Drive,
                ((Turbopump, Port::Cold), (Reflector, Port::Feed)) => Role::Spent,
                ((Pool, Port::Drain), (Exchanger, Port::In)) => Role::PoolOut,
                ((Exchanger, Port::Out), (Pool, Port::Feed)) => Role::PoolIn,
                _ => Role::None,
            }
        };
        match one(a, b) {
            Role::None => (one(b, a), one(b, a) != Role::None),
            r => (r, false),
        }
    }

    /// Czy to reaktor z kulami i helem.
    pub fn pebbles(&self) -> bool {
        self.first(Core).is_some_and(|c| c.fuel == Fuel::Pebble)
    }
    /// Betonowy szyb wokol zbiornika z kulami.
    pub fn shaft(&self) -> Option<[f32; 4]> {
        let b = self.first(Vessel).filter(|_| self.pebbles())?.bounds();
        Some([b[0] - SHAFT[0], b[1] - SHAFT[1], b[2] + SHAFT[2], b[3] + SHAFT[3]])
    }

    /// Sprawdza polaczenia i przelicza wymiary z rysunku na liczby dla modelu.
    pub fn check(&self) -> Check {
        let chains = self.chains();
        let mut c = Check { chains, notes: vec![], spec: None, cooling: 0.0, top: false, feed: false, relief: false, bypass: false, injection: false, generator: false, valve: false, room: [1.0; 4], ring: None, pumps: vec![], units: vec![], spare: false, lines: vec![], shut: false, rules: None, program: self.program.clone(), output: Default::default() };
        let mut say = |l: Level, s: &str| c.notes.push((l, s.to_string()));
        use Level::*;
        if self.first(Wall).is_some() { say(Warn, "Ściany nie trzymają jeszcze wody: potrzebne jest dno i dwa boki, które się stykają") }
        let Some(core) = self.first(Core) else {
            say(Bad, "Brak rdzenia");
            return c;
        };
        c.rules = self.rules.as_ref().filter(|r| r.0 == core.fuel).map(|r| r.1.clone());
        if core.fuel == Fuel::Rocket { return self.engine_check(core, c) }
        let Some(home) = self.items.iter().find(|i| matches!(i.kind, Vessel | Pool) && core.within(i)) else {
            say(Bad, "Rdzeń musi stać w zbiorniku albo w basenie");
            return c;
        };
        if core.size[0] > home.size[0] { say(Bad, "Rdzeń jest szerszy niż zbiornik") }
        if self.items.iter().any(|i| i.kind == Vessel && !self.hot(i)) { say(Warn, "Pusty zbiornik nic nie robi. Włóż do niego rurki, grzałkę, azot albo pompę") }
        if let Some(rig) = self.bench.filter(|r| *r != Rig::Power) { return self.workshop_check(rig, core.fuel, c) }
        let open = home.kind == Pool;
        let magic = core.fuel == Fuel::Magic;
        let mut k = if magic && open { KETTLE } else { core.fuel.spec() };
        if open != k.open {
            say(Bad, if open { "To paliwo potrzebuje zbiornika ciśnieniowego" } else { "Paliwo szkolne pracuje w otwartym basenie" });
            return c;
        }
        // --- wymiary: gotowiec razy stosunek do rozmiaru wzorcowego ---
        let model = if magic && open { Plan::kettle() } else { Plan::preset(core.fuel) };
        let was = |k: Kind| model.first(k).map(|i| i.size);
        let ratio = |i: &Item, axis: usize| (i.size[axis] / was(i.kind).unwrap_or(i.kind.size())[axis]) as f64;
        let rc = ratio(core, 0).powi(2) * ratio(core, 1);
        for x in [&mut k.rated, &mut k.fuel_ua, &mut k.fuel_c, &mut k.zirc, &mut k.core_flow, &mut k.riser, &mut k.feed.tons] {
            *x *= rc;
        }
        // Im szerszy albo wyzszy rdzen, tym luzniej zwiazane sa jego konce.
        k.sweeps = 1 + (10.0 * (ratio(core, 0).max(ratio(core, 1)) - 1.05)).ceil().clamp(0.0, 8.0) as usize;
        if !magic && k.rated > crate::plant::LARGEST { say(Warn, "Większy niż każdy prawdziwy reaktor: największe miały ok. 4800 MW ciepła. W takim rdzeniu trudniej utrzymać równą moc, a po wyłączeniu trzeba odebrać dużo więcej ciepła") }
        if let Some(g) = &mut k.gas { (g.wide, g.tall) = (ratio(core, 0), ratio(core, 1)) }
        // W wiekszym rdzeniu neutrony maja dalej z jednego konca na drugi.
        for a in 0..2 { k.spread[a] /= ratio(core, a).powi(2) }
        k.grid = crate::lattice::size(k.grid, [ratio(core, 0), ratio(core, 1)]);
        if core.fuel.clads() { k.clad = core.clad }
        if core.blunt && k.tips > 0.0 {
            // Zero znaczyloby, ze to nie jest RBMK.
            k.tips = 1.0e-9;
            say(Good, "Pręty bez grafitowych końcówek: SCRAM od razu hamuje reakcję");
        }
        if k.heavy && core.enrich == 0.0 { say(Good, "Ciężka woda prawie nie łapie neutronów, więc wystarcza naturalny uran") }
        if core.enrich == 0.0 && !magic && k.reserve() <= 0.0 { say(Warn, "Koszulki zabierają za dużo neutronów: reaktor nie utrzyma pełnej mocy. Pomoże mocniejsze paliwo") }
        if core.enrich > 0.0 && !magic {
            let e = core.enrich as f64;
            k = k.enriched(e);
            if k.reserve() <= 0.0 { say(Warn, "Za słabe paliwo: reaktor nie utrzyma pełnej mocy") }
            if e > 20.0 && e > k.feed.normal { say(Warn, "Paliwo jak na okręcie podwodnym: prawie nie ma uranu-238, więc rozgrzane słabo hamuje reakcję. Nadaje się też na bombę, dlatego zwykłe elektrownie go nie dostają") }
            if k.tips > 0.0 && e >= 2.4 { say(Good, "Mocniejsze paliwo i dodatkowe pochłaniacze: para dodaje mniej mocy, tak jak w RBMK po 1986 roku") }
        }
        let (rw, rh) = (ratio(home, 0), ratio(home, 1));
        if k.heavy { k.pond = rw * rw * rh / rc }
        if let Some(l) = &mut k.primary {
            // Woda obiegu jest w zbiorniku reaktora i w wytwornicy, a o odslonieciu rdzenia decyduje sam zbiornik.
            let r = rw * rw * rh;
            // Zawory i rury dobiera sie do mocy. Wielkosc dziury na helu ma juz w sobie `scale`.
            l.scale *= rc;
            if k.gas.is_none() { l.hole *= rc }
            let sg = self.first(Boiler).map_or(1.0, |b| ratio(b, 0).powi(2) * ratio(b, 1));
            l.volume *= (1.0 - SHARE) * r + SHARE * sg;
            l.bare = l.bare.map(|b| b * r);
            if let Some(b) = self.first(Boiler) {
                let (w, h) = (ratio(b, 0), ratio(b, 1));
                l.ua *= w * w * h;
                k.area *= w * w;
                k.volume *= w * w * h;
                k.level *= h;
            }
            if let Some(z) = self.first(Pressurizer) { l.cushion *= ratio(z, 0).powi(2) * ratio(z, 1) }
        } else {
            k.area *= rw * rw;
            k.volume *= rw * rw * rh;
            k.level *= rh;
        }
        let was_home = model.first(home.kind).unwrap();
        let was_core = model.first(Core).unwrap();
        let foot = |h: &Item, i: &Item| ((h.at[1] + h.size[1] - i.at[1] - i.size[1]) / h.size[1]).max(0.02) as f64;
        let metre = (k.core[1] - k.core[0]) / was_core.size[1] as f64;
        let shift = (foot(home, core) * home.size[1] as f64 - foot(was_home, was_core) * was_home.size[1] as f64) * metre;
        let base = (k.core[0] + shift).max(if magic && open { 0.002 } else { 0.1 });
        k.core = [base, base + (k.core[1] - k.core[0]) * ratio(core, 1)];
        if k.primary.is_none() && k.core[1] > 0.8 * k.level {
            say(Bad, "Rdzeń wystaje nad wodę");
        }
        if magic && open {
            say(Good, "Źródło stoi pod wodą");
            c.spec = Some(k);
            return c;
        }
        let dir = |role: Role, c: &Check| -> f64 {
            c.chains.iter().filter(|x| x.role == role).flat_map(|x| &x.gear).filter_map(|&(id, f)| {
                self.item(id).filter(|i| i.kind == Pump).map(|i| if f != i.flip { i.power as f64 } else { -i.power as f64 })
            }).sum()
        };
        let has = |role: Role, c: &Check| c.chains.iter().any(|x| x.role == role);
        let (cold, hot) = (has(Role::Cold, &c), has(Role::Hot, &c));
        let push = dir(Role::Cold, &c) + dir(Role::Hot, &c);
        let mut notes: Vec<(Level, &str)> = vec![];
        let cooler = if open { Exchanger } else { Condenser };
        if let Some(t) = self.first(Tower) {
            k.basin *= ratio(t, 0).powi(2);
        }
        if let Some(x) = self.first(cooler) {
            k.film *= ratio(x, 0) * ratio(x, 1);
        }
        // Do ktorej chlodnicy naprawde dochodzi rura.
        k.sea = self.pipes.iter().any(|p| c.role(p.id).0 == Role::Cold && [p.from.0, p.to.0].iter().any(|&e| self.item(e).is_some_and(|i| i.kind == Sea)));
        k.ship = self.hull.is_some();
        if let Some(h) = self.hull {
            if self.items.iter().any(|i| self.sticks(i)) { notes.push((Bad, "Coś wystaje poza kadłub. Zmniejsz to albo przesuń: okręt nie urośnie")) } else { notes.push((Good, "Wszystko mieści się w kadłubie")) }
            if self.first(Tower).is_some() { notes.push((Bad, "Chłodnia potrzebuje powietrza, a okręt płynie pod wodą. Użyj czerpni morskiej")) }
            if self.items.iter().any(|i| i.kind == Sea && { let b = i.bounds(); b[3] <= h[3] || b[1] > h[3] + 30.0 || b[0] < h[0] || b[2] > h[2] }) { notes.push((Bad, "Czerpnia musi wystawać przez dno kadłuba, prosto do morza")) }
        }
        let ring = cold && hot && (self.first(Tower).is_some() || k.sea);
        if ring && push != 0.0 {
            k.coolant *= push.abs();
            k.swift = push.abs() / rc;
            // Duza chlodnia ma wiecej miejsca na krople i mocniejszy ciag, a wiecej wody trudniej ochlodzic.
            if let Some(t) = self.first(Tower) { k.draft = 1.0 - (1.0 - DRAFT).powf(ratio(t, 0).powi(2) * ratio(t, 1).sqrt() / push.abs()) }
            c.top = self.enters_top();
            if push > 0.0 {
                c.cooling = 1.0;
                notes.push((Good, "Obieg chłodzenia jest zamknięty"));
            } else {
                notes.push((Warn, "Pompa chłodząca stoi odwrotnie: zassie powietrze z chłodni"));
            }
            if c.top && open {
                // Obie wody plyna w te sama strone, wiec koncowe temperatury sie nie mijaja.
                k.film *= 0.75;
                notes.push((Warn, "Zimna woda wchodzi od góry: wymiennik odda o jedną czwartą mniej ciepła"));
            } else if c.top {
                notes.push((Good, "Zimna woda wchodzi od góry: przy skraplaniu to prawie bez różnicy"));
            }
        } else if ring {
            notes.push((Bad, "W obiegu chłodzenia brakuje pompy"));
        } else {
            notes.push((if open { Warn } else { Bad }, if open { "Basen nie ma chłodzenia i będzie się grzał" } else if self.hull.is_some() { "Skraplacz nie jest połączony z czerpnią morską" } else { "Skraplacz nie jest połączony z chłodnią" }));
        }
        if open {
            let loop_ok = has(Role::PoolOut, &c) && has(Role::PoolIn, &c) && dir(Role::PoolOut, &c) + dir(Role::PoolIn, &c) > 0.0;
            if !loop_ok {
                notes.push((Warn, "Woda z basenu nie płynie przez wymiennik"));
                c.cooling = 0.0;
            }
            c.lines = self.lines(&c, &mut notes);
            c.injection = !c.lines.is_empty();
        } else {
            if let Some(t) = self.first(Turbine) {
                let r = ratio(t, 0) * ratio(t, 1);
                k.steam *= r;
                let film = self.first(Condenser).map_or(1.0, |x| ratio(x, 0) * ratio(x, 1));
                if !magic { c.room = [r, film, push.abs(), if k.sea { rc } else { self.first(Tower).map_or(rc, |t| ratio(t, 0).powi(2) * ratio(t, 1).sqrt()) }].map(|v| v / rc) }
                // W innych reaktorach mowi o tym rownowaga, liczona na koncu.
                if k.gas.is_some() && rc / r > 1.35 {
                    notes.push((Warn, "Turbina za mała dla tego rdzenia"));
                }
                if !magic && c.room[3] < 0.7 { notes.push((Warn, "Chłodnia za mała dla tego rdzenia: woda wróci do skraplacza za ciepła")) }
            }
            if k.primary.is_some() {
                let pump = dir(Role::ColdLeg, &c) + dir(Role::HotLeg, &c);
                let ring = has(Role::HotLeg, &c) && has(Role::ColdLeg, &c);
                c.ring = self.first(Boiler).filter(|_| ring && pump > 0.0).map(|b| [pump, ratio(b, 0).powi(2) * ratio(b, 1)].map(|v| v / rc));
                if let Some(g) = k.gas {
                    notes.push(match (ring, pump) {
                        (false, _) => (Bad, "Hel z reaktora musi krążyć przez wytwornicę pary: dwie rury"),
                        (_, f) if f > 0.0 => (Good, "Obieg helu jest zamknięty"),
                        (_, f) if f < 0.0 => (Bad, "Dmuchawa helu stoi odwrotnie"),
                        _ => (Bad, "W obiegu helu brakuje dmuchawy: wstaw pompę w jedną z rur"),
                    });
                    // Liczy sie moc na metr wysokosci. Zmierzone w modelu: przy 1,27 wzorca bez helu wychodzi 1640 C.
                    notes.push(if k.rated / crate::plant::PEBBLE.rated / g.tall > 1.2 { (Warn, "Za szerokie albo za mocne złoże: ciepło nie zdąży wyjść przez ścianę, więc bez helu kule mogą przekroczyć 1620 °C") } else { (Good, "Złoże jest wąskie, więc ciepło samo zdąży wyjść przez ścianę") });
                    if let Some([pump, boiler]) = c.ring {
                        if pump < 0.9 { notes.push((Warn, "Dmuchawa za słaba dla tego rdzenia: hel i kule będą za gorące")) }
                        if boiler < 0.9 { notes.push((Warn, "Wytwornica pary za mała dla tego rdzenia: hel wróci do reaktora za gorący")) }
                    }
                    if self.items.iter().any(|i| matches!(i.kind, Pressurizer | Injection | Accumulator | Lid)) { notes.push((Warn, "Ten reaktor nie używa wody awaryjnej, stabilizatora ani pokrywy: te elementy nic tu nie robią")) }
                } else {
                notes.push(match (ring, pump) {
                    (false, _) => (Bad, "Woda z reaktora musi krążyć przez wytwornicę pary: dwie rury"),
                    (_, f) if f > 0.0 => (Good, "Obieg pierwotny jest zamknięty"),
                    (_, f) if f < 0.0 => (Bad, "Pompa obiegowa stoi odwrotnie"),
                    _ => (Bad, "W obiegu pierwotnym brakuje pompy"),
                });
                if k.primary.zip(core.fuel.spec().primary).is_some_and(|(l, was)| l.cushion / was.cushion < 0.85 * l.volume / was.volume) { notes.push((Warn, "Stabilizator za mały na tyle wody w obiegu: po SCRAM może się opróżnić")) }
                if !has(Role::Surge, &c) { notes.push((Bad, "Reaktor nie jest połączony ze stabilizatorem ciśnienia")) }
                if self.first(Lid).is_some() { notes.push((Warn, "Pokrywa nie działa w tym reaktorze")) }
                }
            }
            for (role, bad) in [
                (Role::Main, "Para z reaktora nie trafia do turbiny"),
                (Role::Exhaust, "Turbina nie ma wylotu do skraplacza"),
                (Role::Feed, "Woda ze skraplacza nie wraca do reaktora"),
            ] {
                if !has(role, &c) {
                    notes.push((Bad, bad));
                }
            }
            if has(Role::Main, &c) && has(Role::Exhaust, &c) && has(Role::Feed, &c) {
                let feed = dir(Role::Feed, &c);
                c.feed = feed > 0.0;
                notes.push(match feed {
                    f if f > 0.0 && f < 0.8 && k.gas.is_some() => (Warn, "Pompa zasilająca jest za słaba na pełną moc"),
                    f if f > 0.0 => (Good, "Obieg pary i wody jest zamknięty"),
                    f if f < 0.0 => (Warn, "Pompa zasilająca stoi odwrotnie: woda nie dojdzie do reaktora"),
                    _ => (Bad, "W rurze zasilającej brakuje pompy"),
                });
            }
            c.relief = c.chains.iter().any(|x| x.role == Role::Relief && x.gear.iter().any(|g| self.item(g.0).is_some_and(|i| i.kind == Relief)));
            // Rura bez zaworu wpuszczalaby pare do skraplacza caly czas, wiec sie nie liczy.
            c.bypass = c.chains.iter().any(|x| x.role == Role::Bypass && x.gear.iter().any(|g| self.item(g.0).is_some_and(|i| i.kind == Valve)));
            c.valve = c.chains.iter().any(|x| x.role == Role::Main && x.gear.iter().any(|g| self.item(g.0).is_some_and(|i| i.kind == Valve)));
            if !c.valve && !magic { notes.push((Warn, "Brak zaworu na rurze parowej: pęknięcia nie da się odciąć")) }
            if k.gas.is_none() { c.lines = self.lines(&c, &mut notes) }
            c.injection = !c.lines.is_empty();
            // Zrodlo z samouczka da sie po prostu wylaczyc, wiec obywa sie bez zabezpieczen.
            if k.gas.is_some() { notes.push((Good, "Zbiornik ma w sobie zawór bezpieczeństwa: gdy ciśnienie helu urośnie, otworzy się sam")) } else if !c.relief && !magic { notes.push((Warn, "Brak zaworu bezpieczeństwa")) }
            if !c.bypass && !magic { notes.push((Warn, if has(Role::Bypass, &c) { "Obejście turbiny nie działa bez zaworu" } else { "Brak obejścia turbiny" })) }
            if !has(Role::Injection, &c) && !magic && k.gas.is_none() { notes.push((Warn, "Brak wtrysku awaryjnego")) }
            c.generator = self.first(Generator).is_some_and(|g| self.first(Turbine).is_some_and(|t| {
                let end = t.at[0] + if t.flip { 0.0 } else { t.size[0] };
                let near = if t.flip { g.at[0] + g.size[0] } else { g.at[0] };
                (end - near).abs() <= 80.0 && (g.center()[1] - t.center()[1]).abs() < 25.0
            }));
            if !c.generator { notes.push((Warn, "Generator nie jest na wale turbiny: nie będzie prądu")) }
            k.contained = self.first(Containment).is_some_and(|b| home.inside(b));
            if let Some(b) = self.first(Containment).filter(|_| k.contained) {
                let part = self.spare_room(b, b.size) / model.spare_room(model.first(Containment).unwrap_or(b), was(Containment).unwrap_or(Containment.size()));
                k.house = (part / rc).max(0.02);
                k.sump *= part.max(0.02);
                if k.cramped() { notes.push((Warn, if k.primary.is_some() { "Obudowa za mała dla tego rdzenia: gdy pęknie główna rura albo stopi się rdzeń, ciśnienie może ją rozszczelnić" } else { "Obudowa za mała dla tego rdzenia: gdy urwie się gruba rura, ciśnienie ją rozszczelni" })) }
            }
            if k.gas.is_some() && !k.contained { notes.push((Good, "Promieniotwórczość trzymają same kule, więc szczelna obudowa nie jest konieczna")) }
            if !k.contained && !magic && k.gas.is_none() { notes.push((Warn, if self.first(Containment).is_some() { "Obudowa nie obejmuje całego zbiornika, więc wyciek trafi na zewnątrz" } else { "Brak obudowy: wyciek trafi na zewnątrz" })) }
            match self.first(Lid) {
                Some(l) => {
                    let mut lid = k.lid.unwrap_or(crate::plant::Lid { mass: 90.0, area: 36.0, bolts: 110.0, space: 100.0 });
                    lid.mass *= if k.lid.is_some() { ratio(l, 0) * ratio(l, 1) } else { 1.0 };
                    k.lid = Some(lid);
                }
                None => k.lid = None,
            }
            if k.primary.is_some() { k.lid = None }
        }
        if !open && !magic {
            c.spare = c.lines.len() > 1;
            c.shut = c.chains.iter().any(|x| x.role == Role::Reserve && x.gear.iter().any(|g| self.item(g.0).is_some_and(|i| i.kind == Valve)));
            let joined = |i: &Item| c.chains.iter().any(|x| x.role == Role::Injection && x.pipes.iter().any(|q| self.pipes.iter().any(|p| p.id == q.0 && (p.from.0 == i.id || p.to.0 == i.id))));
            // Gdy zaden nie jest podlaczony, mowi o tym juz inna uwaga.
            if has(Role::Injection, &c) && self.items.iter().any(|i| i.kind == Injection && !joined(i)) { notes.push((Warn, "Wtrysk awaryjny nie jest połączony z reaktorem")) }
            for i in &self.items {
                let source = match i.kind {
                    Diesel => Source::Diesel,
                    Battery => Source::Battery,
                    Accumulator => Source::Tank,
                    Filter => Source::Filter,
                    _ => continue,
                };
                if source == Source::Tank && !c.chains.iter().any(|x| x.role == Role::Reserve && x.pipes.iter().any(|q| self.pipes.iter().any(|p| p.id == q.0 && (p.from.0 == i.id || p.to.0 == i.id)))) {
                    notes.push((Warn, "Zbiornik pod azotem nie jest połączony z reaktorem"));
                    continue;
                }
                if source == Source::Filter && !k.contained {
                    notes.push((Warn, "Filtr upustu działa tylko z obudową"));
                    continue;
                }
                c.units.push(Unit::new(i.id, source, self.bulk(i), self.dry(i)));
            }
            let has = |s: Source| c.units.iter().any(|u| u.kind == s);
            let diesel: f64 = c.units.iter().filter(|u| u.kind == Source::Diesel).map(|u| u.size).sum();
            if c.injection && diesel > 0.0 && diesel < 0.95 * crate::plant::bulk(k.rated) { notes.push((Warn, "Generator awaryjny za mały dla tej mocy: pompy wtrysku będą tłoczyć słabiej")) }
            if c.injection && !has(Source::Diesel) && !has(Source::Battery) {
                notes.push((Warn, "Brak generatora awaryjnego: gdy zniknie sieć, stanie też wtrysk"));
            }
        }
        for (kind, text) in [
            (Core, "Drugi rdzeń nic tu nie daje: pracuje tylko jeden"),
            (Turbine, "Druga turbina nic tu nie daje: pracuje tylko jedna. Powiększ pierwszą"),
            (Generator, "Drugi generator nic tu nie daje: pracuje tylko jeden"),
            (cooler, "Drugi wymiennik albo skraplacz nic tu nie daje: pracuje tylko jeden"),
            (Tower, "Druga chłodnia nic tu nie daje: pracuje tylko jedna. Powiększ pierwszą"),
            (Boiler, "Druga wytwornica pary nic tu nie daje: pracuje tylko jedna. Powiększ pierwszą"),
            (Pressurizer, "Drugi stabilizator nic tu nie daje: pracuje tylko jeden"),
        ] {
            if self.items.iter().filter(|i| i.kind == kind).count() > 1 { notes.push((Warn, text)) }
        }
        let mut dry = vec![];
        // Wody musi siegac pierwsza pompa w obiegu: nastepne dostaja ja juz pod cisnieniem.
        let need = |id: u32, of: Circle| {
            let way: &[Role] = match of { Circle::Feed => &[Role::Feed], Circle::Cool => &[Role::Cold, Role::Hot], Circle::Basin => &[Role::PoolOut, Role::PoolIn], Circle::Recirc => &[] };
            let line: Vec<&Item> = way.iter().flat_map(|r| c.chains.iter().filter(move |x| x.role == *r)).flat_map(|x| &x.gear).filter_map(|g| self.item(g.0)).filter(|i| i.kind == Pump).collect();
            let n = line.iter().position(|i| i.id == id).map_or(0, |n| n + 1);
            line[..n].iter().map(|i| self.suction(i.center()[1], of, &k)).fold(f64::INFINITY, f64::min)
        };
        let needs: Vec<(u32, f64)> = self.items.iter().filter(|i| i.kind == Pump).filter_map(|i| Some((i.id, match c.gear(i.id).0 {
            Role::Feed => need(i.id, Circle::Feed),
            Role::Hot | Role::Cold => need(i.id, Circle::Cool),
            Role::PoolOut | Role::PoolIn => need(i.id, Circle::Basin),
            Role::HotLeg | Role::ColdLeg => 0.0,
            _ => return None,
        }))).collect();
        for i in self.items.iter().filter(|i| i.kind == Pump) {
            let (role, fwd) = c.gear(i.id);
            let of = match role {
                Role::Feed => Circle::Feed,
                Role::Hot | Role::Cold => Circle::Cool,
                Role::PoolOut | Role::PoolIn => Circle::Basin,
                Role::HotLeg | Role::ColdLeg => Circle::Recirc,
                _ => continue,
            };
            let power = if fwd != i.flip { i.power } else { -i.power } as f64;
            // Pompa daje tyle samo wody, a wiekszy rdzen potrzebuje jej wiecej.
            let power = if of == Circle::Recirc { power / rc } else { power };
            let need = needs.iter().find(|n| n.0 == i.id).map_or(0.0, |n| n.1);
            if need > if of == Circle::Basin { k.level } else { 1.0 } {
                dry.push(of);
                notes.push((Warn, match of {
                    Circle::Cool => "Pompa chłodząca stoi wyżej niż lustro wody w chłodni, więc zassie powietrze. Przesuń ją niżej",
                    Circle::Feed => "Pompa zasilająca stoi wyżej niż lustro wody w skraplaczu, więc zassie powietrze. Przesuń ją niżej",
                    _ => "Pompa basenu stoi wyżej niż lustro wody, więc zassie powietrze. Przesuń ją niżej",
                }));
            } else if of == Circle::Feed && need > LOW {
                notes.push((Warn, "Pompa zasilająca stoi tuż pod lustrem wody w skraplaczu. Przy małej mocy woda opada i pompa zassie powietrze. Przesuń ją niżej"));
            }
            c.pumps.push(Motor { id: i.id, number: self.number(i.id), of, power, on: true, inside: false, need, dead: false });
        }
        if c.pumps.iter().any(|p| p.of == Circle::Cool) && c.pumps.iter().filter(|p| p.of == Circle::Cool).all(|p| p.need > 1.0) { c.cooling = 0.0 }
        // Obieg jest zamkniety, ale nic w nim nie poplynie.
        notes.retain(|(l, s)| *l != Good || !(dry.contains(&Circle::Cool) && *s == "Obieg chłodzenia jest zamknięty" || dry.contains(&Circle::Feed) && *s == "Obieg pary i wody jest zamknięty"));
        if k.natural < 0.9 && k.primary.is_none() {
            let number = self.number(u32::MAX) + 1;
            c.pumps.push(Motor { id: home.id, number, of: Circle::Recirc, power: 1.0, on: true, inside: true, need: 0.0, dead: false });
        }
        c.pumps.sort_by_key(|p| p.number);
        if !open && !magic && k.gas.is_none() && !c.notes.iter().any(|n| n.0 == Bad) && !notes.iter().any(|n| n.0 == Bad) { notes.extend(c.limits(&k)) }
        c.notes.extend(notes.into_iter().map(|(l, s)| (l, s.to_string())));
        c.spec = Some(k);
        c
    }

    /// Warsztat: wystarczy ten jeden element i jego rury, o reszte dba magia.
    fn workshop_check(&self, rig: Rig, fuel: Fuel, mut c: Check) -> Check {
        let mut say = |l: Level, s: &str| c.notes.push((l, s.to_string()));
        if rig == Rig::Core {
            say(Level::Good, "Rdzeń jest gotowy, a wodę i chłodzenie zapewnia magia");
            c.spec = Some(fuel.spec());
            return c;
        }
        c.spec = Some(PWR);
        let ring = [Role::HotLeg, Role::ColdLeg].iter().all(|r| c.chains.iter().any(|x| x.role == *r));
        for i in self.items.iter().filter(|i| i.kind == Pump) {
            let (role, fwd) = c.gear(i.id);
            if !matches!(role, Role::HotLeg | Role::ColdLeg) { continue }
            let power = if fwd != i.flip { i.power } else { -i.power } as f64;
            c.pumps.push(Motor { id: i.id, number: self.number(i.id), of: Circle::Recirc, power, on: true, inside: false, need: 0.0, dead: false });
        }
        let push: f64 = c.pumps.iter().map(|p| p.power).sum();
        let (l, s) = if self.first(Boiler).is_none() { (Level::Bad, "Brak wytwornicy pary") }
            else if !ring { (Level::Bad, "Gorąca woda musi krążyć przez wytwornicę pary: dwie rury") }
            else if push > 0.0 { (Level::Good, "Obieg gorącej wody jest zamknięty") }
            else if push < 0.0 { (Level::Bad, "Pompa obiegowa stoi odwrotnie") }
            else { (Level::Bad, "W obiegu pierwotnym brakuje pompy") };
        c.notes.push((l, s.to_string()));
        c
    }

    /// Ile wody trzeba w naczyniu, zeby pompa na wysokosci `y` jej siegala. Miara jak w `Pump::need`.
    fn suction(&self, y: f32, of: Circle, k: &Spec) -> f64 {
        match of {
            Circle::Cool => if !k.sea && self.first(Tower).is_some_and(|t| y < crate::flow::basin(t)) { f64::INFINITY } else { 0.0 },
            Circle::Feed => self.first(Condenser).map_or(0.0, |c| {
                let part = ((c.at[1] + c.size[1] - 9.0 - y) / (c.size[1] - 18.0)) as f64;
                // Wyzej niz do szesciu dziesiatych wysokosci woda w skraplaczu nie siega.
                if part > 0.6 { f64::INFINITY } else { (part / 0.24).max(0.0) }
            }),
            Circle::Basin => self.first(Core).map_or(0.0, |c| {
                let unit = c.size[1] as f64 / (k.core[1] - k.core[0]);
                // Woda musi tez siegac przylacza, z ktorego wychodzi rura.
                let y = self.first(Pool).map_or(y, |b| y.min(b.socket(0).at[1]));
                (((c.at[1] + c.size[1] - y) as f64 + k.core[0] * unit) / unit).max(0.0)
            }),
            Circle::Recirc => 0.0,
        }
    }

    /// Wtryski, ktore naprawde dolewaja wode. O pozostalych mowia uwagi.
    fn lines(&self, c: &Check, notes: &mut Vec<(Level, &str)>) -> Vec<Line> {
        let mut v = vec![];
        for x in c.chains.iter().filter(|x| x.role == Role::Injection) {
            let Some(t) = self.tank(x).and_then(|t| self.item(t)) else { continue };
            let gear = |k: Kind| x.gear.iter().filter_map(move |g| self.item(g.0).filter(|i| i.kind == k).map(|i| (i, g.1 != i.flip)));
            // Wszystkie pompy sa w jednej rurze, wiec jedna odwrocona zatrzymuje wode, a powietrze zassie pierwsza.
            let need = gear(Pump).next().map_or(0.0, |p| intake(t, p.0.center()[1]));
            let wrong = if gear(Pump).next().is_none() { "Na rurze wtrysku awaryjnego nie ma pompy: woda nie popłynie do reaktora" }
                else if gear(Pump).any(|p| !p.1) { "Pompa wtrysku stoi odwrotnie: woda nie popłynie do reaktora" }
                // W reaktorze jest o wiele wyzsze cisnienie niz w zbiorniku, wiec bez zaworu goraca woda cofalaby sie do niego caly czas.
                else if gear(Valve).next().is_none() { "Wtrysk awaryjny nie działa bez zaworu: gorąca woda z reaktora cofałaby się rurą do zbiornika" }
                else if need >= 1.0 { "Pompa wtrysku stoi wyżej niż woda w zbiorniku, więc zassie powietrze. Przesuń ją niżej" }
                else { v.push(Line::new(t.id, x.gear.iter().map(|g| g.0).collect(), self.bulk(t), need)); continue };
            notes.push((Level::Warn, wrong));
        }
        v.sort_by_key(|l: &Line| l.tank);
        v
    }

    /// Numer pompy w kolejnosci stawiania, od 1. Pompy wtrysku nie maja numerow.
    pub fn number(&self, id: u32) -> usize {
        let not = self.standby();
        self.items.iter().filter(|i| i.kind == Pump && i.id <= id && !not.contains(&i.id)).count()
    }
    /// Wolne miejsce w obudowie: bez tego, co w niej stoi.
    fn spare_room(&self, b: &Item, size: [f32; 2]) -> f64 {
        let whole = |s: [f32; 2]| (s[0] * s[0] * s[1]) as f64;
        whole(size) - self.items.iter().filter(|i| matches!(i.kind, Vessel | Boiler | Pressurizer) && i.within(b)).map(|i| whole(i.size)).sum::<f64>()
    }
    /// Pojemnosc wzgledem wzorcowej wielkosci.
    fn bulk(&self, i: &Item) -> f64 {
        let s = i.kind.size();
        ((i.size[0] / s[0]).powi(2) * i.size[1] / s[1]) as f64
    }
    /// Fala siega siedmiu i pol metra nad ziemie.
    pub fn dry(&self, i: &Item) -> bool {
        self.hull.is_some() || self.floor() - i.bounds()[3] >= 7.5 * self.unit
    }
    /// Podloga: ziemia, a na okrecie dno kadluba.
    pub fn floor(&self) -> f32 {
        self.hull.map_or(self.extent()[3] + 20.0, |h| h[3])
    }
    /// Czy element nie miesci sie w kadlubie. Czerpnia ma wystawac.
    pub fn sticks(&self, i: &Item) -> bool {
        let b = i.bounds();
        i.kind != Sea && self.hull.is_some_and(|h| b[0] < h[0] || b[1] < h[1] || b[2] > h[2] || b[3] > h[3])
    }
    /// Cena zabezpieczenia [mln zl], przyjeta dla gry. Reszta elektrowni sie nie liczy.
    pub fn price(&self, i: &Item) -> f64 {
        let size = self.bulk(i);
        let high = if self.dry(i) { 1.5 } else { 1.0 };
        match i.kind {
            Diesel => 80.0 * size * high,
            Battery => 40.0 * size * high,
            // Razem z pompa i zaworem na jego rurze.
            Injection => 70.0,
            Accumulator => 90.0 * size,
            Filter => 60.0,
            Core if i.fuel.clads() => i.clad.price(),
            _ => 0.0,
        }
    }
    pub fn preset(f: Fuel) -> Plan {
        match f {
            Fuel::Pool => pool(),
            Fuel::Test => test(),
            Fuel::Bwr => bwr(),
            Fuel::Rbmk => rbmk(),
            Fuel::Pwr => pwr(),
            Fuel::Sub => submarine(),
            Fuel::Pebble => pebble(),
            Fuel::Heavy => heavy(),
            Fuel::Rocket => rocket::rocket(),
            Fuel::Magic => magic(),
        }
    }
    /// Magiczne zrodlo w czajniku.
    pub fn kettle() -> Plan {
        let mut p = Plan { name: "Czajnik".into(), unit: 1800.0, ..Default::default() };
        p.put(Pool, 0.0, 0.0, 300.0, 250.0);
        p.put(Core, 60.0, 190.0, 180.0, 30.0);
        for i in &mut p.items { i.fuel = Fuel::Magic }
        p
    }
    /// Gotowy rysunek warsztatu.
    pub fn workshop(rig: Rig) -> Plan {
        let mut p = match rig {
            Rig::Power => magic(),
            _ => Plan { unit: 20.0, ..Default::default() },
        };
        (p.name, p.bench) = ("Warsztat".into(), Some(rig));
        match rig {
            Rig::Core => {
                p.put(Vessel, 0.0, 100.0, 160.0, 420.0);
                p.put(Core, 35.0, 350.0, 90.0, 80.0);
            }
            Rig::Steam => {
                let v = p.put(Vessel, 0.0, 210.0, 130.0, 330.0);
                let c = p.put(Core, 20.0, 400.0, 90.0, 80.0);
                p.item_mut(c).unwrap().fuel = Fuel::Magic;
                let g = p.put(Boiler, 230.0, 100.0, 120.0, 350.0);
                p.join((v, 1), (g, 3), &[]);
                let cold = p.join((g, 4), (v, 2), &[[170.0, 500.0]]);
                p.gear(Pump, 240.0, 500.0, cold);
            }
            Rig::Power => {}
        }
        p
    }
    pub fn load(text: &str) -> Result<Plan, String> {
        let mut p: Plan = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if let Some((_, rules)) = &mut p.rules { rules.iter_mut().for_each(Rule::tidy) }
        // Uszkodzony plik nie moze wywrocic rysowania.
        for q in &p.pipes {
            if p.end(q.from).is_none() || p.end(q.to).is_none() {
                return Err(format!("rura {} nie ma do czego dojść", q.id));
            }
        }
        if !(p.unit > 0.0) || p.items.iter().any(|i| !i.at.iter().chain(&i.size).all(|v| v.is_finite()) || i.size[0] < 10.0 || i.size[1] < 10.0) || p.hull.is_some_and(|h| !h.iter().all(|v| v.is_finite()) || h[2] - h[0] < 100.0 || h[3] - h[1] < 100.0) {
            return Err("złe wymiary".into());
        }
        // Stary zapis dostaje to, co dawniej bylo magia. W nowych projektach nie, bo tam brak elementu to wybor gracza.
        if p.age < 1 { p.old_injection() }
        p.age = AGE;
        Ok(p)
    }
    /// Zapis, w ktorym wtrysk dzialal jeszcze bez pompy i zaworu.
    fn old_injection(&mut self) {
        let tanks: Vec<u32> = self.items.iter().filter(|i| matches!(i.kind, Injection | Accumulator)).map(|i| i.id).collect();
        for t in tanks { self.arm(t) }
    }
    pub fn save(&self) -> String {
        serde_json::to_string_pretty(self).expect("json")
    }
    /// Prostokat obejmujacy wszystko.
    pub fn extent(&self) -> [f32; 4] {
        if let Some(e) = self.sight() { return e }
        let mut e = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        let mut eat = |p: V2| {
            e = [e[0].min(p[0]), e[1].min(p[1]), e[2].max(p[0]), e[3].max(p[1])];
        };
        for i in &self.items {
            let b = i.bounds();
            eat([b[0], b[1]]);
            eat([b[2], b[3]]);
        }
        for p in &self.pipes {
            self.path(p).into_iter().for_each(&mut eat);
        }
        if let Some(h) = self.hull {
            eat([h[0] - SHIP[0], h[1] - SHIP[1]]);
            eat([h[2] + SHIP[2], h[3] + SHIP[3]]);
        }
        if let Some(h) = self.shaft() {
            eat([h[0], h[1]]);
            eat([h[2], h[3]]);
        }
        if e[0] > e[2] { [0.0, 0.0, 1200.0, 700.0] } else { e }
    }
    /// Caly okret od dziobu do sruby.
    pub fn whole(&self) -> Option<[f32; 4]> {
        self.hull.map(|h| {
            let k = (h[3] - h[1]) / 720.0;
            [h[0] - LONG[0] * k, h[1] - LONG[1] * k, h[2] + LONG[2] * k, h[3] + LONG[3] * k]
        })
    }
    /// Czy widac tak duzy kawalek okretu, ze podpisy elementow silowni by sie nie zmiescily.
    pub fn remote(&self, seen: f32) -> bool {
        self.whole().is_some_and(|e| seen > 0.42 * (e[2] - e[0]))
    }
    /// Glowna turbina okretu, ktora kreci sruba. Stoi za silownia, wiec nie jest elementem projektu.
    pub fn drive(&self) -> Option<[f32; 4]> {
        self.hull.map(|h| {
            let k = (h[3] - h[1]) / 720.0;
            [h[2] + 70.0 * k, h[1] + 55.0 * k, h[2] + 510.0 * k, h[1] + 245.0 * k]
        })
    }
    fn put(&mut self, k: Kind, x: f32, y: f32, w: f32, h: f32) -> u32 {
        let id = self.add(k, [x, y]);
        self.item_mut(id).unwrap().size = [w, h];
        id
    }
    /// Dostawia zabezpieczenie po lewej stronie, `up` nad poziomem ziemi, i laczy je z reaktorem.
    pub fn equip(&mut self, k: Kind, up: f32) -> u32 {
        let e = self.extent();
        let s = k.size();
        let id = self.put(k, e[0] - s[0] - 40.0, e[3] - up - s[1], s[0], s[1]);
        if let (Accumulator | Injection, Some(v)) = (k, self.first(Vessel).map(|v| v.id)) { self.join((id, 0), (v, 3), &[]); }
        self.arm(id);
        id
    }
    /// Wtrysk gotowca: zbiornik, pod nim pompa, a dalej zawor na rurze na wysokosci `low`.
    fn inject(&mut self, vessel: u32, at: V2, low: f32, valve: f32) {
        let i = self.put(Injection, at[0], at[1], 90.0, 110.0);
        let (x, y) = (at[0] + 120.0, at[1] + 90.0);
        let q = self.join((i, 0), (vessel, 3), &[[x, y], [x, low]]);
        self.gear(Pump, x, (y + low) / 2.0, q);
        let q = self.pipes.last().unwrap().id;
        self.gear(Valve, valve, low, q);
    }
    fn gear(&mut self, k: Kind, x: f32, y: f32, pipe: u32) -> u32 {
        let (_, seg) = self.pipes.iter().find(|p| p.id == pipe).map(|p| {
            let pts = self.path(p);
            pts.windows(2).enumerate().map(|(n, s)| (dist([x, y], s[0], s[1]), n)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
        }).unwrap();
        self.insert(k, [x, y], pipe, seg)
    }
}

/// Czesc wspolna: turbina, generator, skraplacz, chlodnia i ich rury. Zwraca (turbina, skraplacz).
fn machines(p: &mut Plan, x: f32, y: f32) -> (u32, u32) {
    let t = p.put(Turbine, x, y, 180.0, 110.0);
    p.put(Generator, x + 210.0, y + 15.0, 110.0, 80.0);
    let c = p.put(Condenser, x + 60.0, y + 230.0, 240.0, 160.0);
    let w = p.put(Tower, x + 480.0, y + 90.0, 230.0, 440.0);
    p.join((t, 1), (c, 0), &[]);
    p.join((c, 2), (w, 0), &[]);
    let cold = p.join((w, 1), (c, 3), &[[x + 380.0, y + 400.0]]);
    // Nizej niz lustro wody w basenie chlodni.
    p.gear(Pump, x + 425.0, y + 500.0, cold);
    (t, c)
}

fn bwr() -> Plan {
    let mut p = Plan { name: "BWR, wodny wrzący".into(), unit: 20.0, ..Default::default() };
    let b = p.put(Containment, 0.0, 0.0, 420.0, 640.0);
    let v = p.put(Vessel, 130.0, 100.0, 160.0, 420.0);
    p.put(Core, 165.0, 350.0, 90.0, 80.0);
    let (t, c) = machines(&mut p, 520.0, 10.0);
    let main = p.join((v, 0), (t, 0), &[[210.0, 70.0]]);
    p.gear(Valve, 460.0, 70.0, main);
    let relief = p.join((v, 1), (b, 0), &[]);
    p.gear(Relief, 361.0, 320.0, relief);
    let by = p.join((v, 1), (c, 4), &[[340.0, 200.0], [500.0, 200.0]]);
    p.gear(Valve, 540.0, 200.0, by);
    let feed = p.join((c, 1), (v, 2), &[]);
    p.gear(Pump, 540.0, 460.0, feed);
    p.inject(v, [-150.0, 320.0], 530.0, 50.0);
    // W piwnicy hali maszyn, jak w Fukushimie.
    p.put(Diesel, 640.0, 570.0, 100.0, 70.0);
    p
}

/// Najprostsza elektrownia: zbiornik ze zrodlem ciepla, turbina i chlodzenie.
fn magic() -> Plan {
    let mut p = Plan { name: "Magiczne źródło z turbiną".into(), unit: 20.0, ..Default::default() };
    let v = p.put(Vessel, 0.0, 100.0, 160.0, 420.0);
    p.put(Core, 35.0, 350.0, 90.0, 80.0);
    let (t, c) = machines(&mut p, 330.0, 10.0);
    p.join((v, 0), (t, 0), &[[80.0, 70.0]]);
    let feed = p.join((c, 1), (v, 2), &[]);
    p.gear(Pump, 350.0, 420.0, feed);
    for i in &mut p.items { i.fuel = Fuel::Magic }
    p
}

fn pwr() -> Plan {
    let mut p = Plan { name: "PWR, wodny ciśnieniowy".into(), unit: 20.0, ..Default::default() };
    let b = p.put(Containment, 0.0, 0.0, 610.0, 640.0);
    let v = p.put(Vessel, 190.0, 210.0, 130.0, 330.0);
    let core = p.put(Core, 210.0, 400.0, 90.0, 80.0);
    p.item_mut(core).unwrap().fuel = Fuel::Pwr;
    let z = p.put(Pressurizer, 70.0, 60.0, 70.0, 170.0);
    let g = p.put(Boiler, 400.0, 100.0, 120.0, 350.0);
    let (t, c) = machines(&mut p, 730.0, 10.0);
    p.join((v, 1), (g, 3), &[]);
    let cold = p.join((g, 4), (v, 2), &[[350.0, 500.0]]);
    p.gear(Pump, 420.0, 500.0, cold);
    p.join((z, 0), (v, 4), &[]);
    let relief = p.join((z, 1), (b, 1), &[[40.0, 300.0], [40.0, 560.0]]);
    p.gear(Relief, 40.0, 340.0, relief);
    let main = p.join((g, 0), (t, 0), &[[460.0, 70.0]]);
    p.gear(Valve, 670.0, 70.0, main);
    let by = p.join((g, 1), (c, 4), &[[560.0, 200.0], [720.0, 200.0]]);
    p.gear(Valve, 750.0, 200.0, by);
    let feed = p.join((c, 1), (g, 2), &[]);
    p.gear(Pump, 730.0, 460.0, feed);
    p.inject(v, [-150.0, 320.0], 530.0, 80.0);
    p.put(Diesel, 850.0, 570.0, 100.0, 70.0);
    p
}

/// Reaktor na ciezka wode jak CANDU 6: okragly, lezacy zbiornik widziany od czola. Reszta jak w PWR.
fn heavy() -> Plan {
    let mut p = Plan { name: "CANDU, ciężka woda".into(), ..pwr() };
    let (v, c) = (p.first(Vessel).unwrap().id, p.first(Core).unwrap().id);
    let v = p.item_mut(v).unwrap();
    (v.at, v.size) = ([145.0, 325.0], [200.0, 200.0]);
    let c = p.item_mut(c).unwrap();
    (c.at, c.size, c.fuel) = ([179.0, 359.0], [132.0, 132.0], Fuel::Heavy);
    p
}

/// Reaktor z kulami jak w HTR-PM: wysoki i waski, hel wchodzi gora, a goracy wychodzi dolem do wytwornicy obok.
fn pebble() -> Plan {
    let mut p = Plan { name: "HTR, reaktor z kulami".into(), unit: 22.0, ..Default::default() };
    let v = p.put(Vessel, 60.0, 90.0, 170.0, 430.0);
    let core = p.put(Core, 105.0, 125.0, 80.0, 220.0);
    p.item_mut(core).unwrap().fuel = Fuel::Pebble;
    let g = p.put(Boiler, 350.0, 150.0, 120.0, 340.0);
    let (t, c) = machines(&mut p, 680.0, 10.0);
    p.join((v, 2), (g, 3), &[]);
    let cold = p.join((g, 4), (v, 4), &[[440.0, 550.0], [20.0, 550.0]]);
    p.gear(Pump, 340.0, 550.0, cold);
    let main = p.join((g, 0), (t, 0), &[[410.0, 70.0]]);
    p.gear(Valve, 620.0, 70.0, main);
    let by = p.join((g, 1), (c, 4), &[[510.0, 200.0], [670.0, 200.0]]);
    p.gear(Valve, 700.0, 200.0, by);
    let feed = p.join((c, 1), (g, 2), &[]);
    p.gear(Pump, 680.0, 460.0, feed);
    p
}

/// Okret podwodny: ten sam uklad co PWR, ale trzy razy mniejszy, z czerpnia w dnie zamiast chlodni.
fn submarine() -> Plan {
    let mut p = Plan { name: "Okręt podwodny".into(), unit: 60.0, hull: Some([-170.0, -30.0, 1160.0, 690.0]), ..pwr() };
    let w = p.first(Tower).unwrap().id;
    let gone: Vec<u32> = p.chains().iter().filter(|c| c.role == Role::Cold).flat_map(|c| c.gear.iter().map(|g| g.0)).chain([w]).collect();
    // Z rura znikaja pompy, ktore na niej stoja.
    for id in &gone { p.pipes.retain(|q| q.from.0 != *id && q.to.0 != *id) }
    p.items.retain(|i| !gone.contains(&i.id));
    let core = p.first(Core).unwrap().id;
    p.item_mut(core).unwrap().fuel = Fuel::Sub;
    let c = p.first(Condenser).unwrap().id;
    let s = p.put(Sea, 1010.0, 675.0, 140.0, 70.0);
    p.join((c, 2), (s, 0), &[]);
    let cold = p.join((s, 1), (c, 3), &[]);
    p.gear(Pump, 1050.0, 520.0, cold);
    p
}

fn test() -> Plan {
    let mut p = Plan { name: "Reaktor testowy z pokrywą".into(), unit: 60.0, ..Default::default() };
    let v = p.put(Vessel, 120.0, 160.0, 150.0, 320.0);
    p.put(Core, 150.0, 350.0, 90.0, 70.0);
    p.put(Lid, 110.0, 140.0, 170.0, 30.0);
    let (t, c) = machines(&mut p, 440.0, 40.0);
    // Obejscie pod spodem: na wspolnym odcinku widac rure glowna.
    let by = p.join((v, 1), (c, 4), &[[300.0, 300.0], [460.0, 300.0], [460.0, 230.0]]);
    p.gear(Valve, 380.0, 300.0, by);
    let main = p.join((v, 1), (t, 0), &[]);
    p.gear(Valve, 330.0, 237.0, main);
    let feed = p.join((c, 1), (v, 2), &[]);
    p.gear(Pump, 440.0, 480.0, feed);
    for i in &mut p.items {
        if i.kind == Core { i.fuel = Fuel::Test }
    }
    p
}

fn pool() -> Plan {
    let mut p = Plan { name: "Reaktor szkolny w basenie".into(), unit: 60.0, ..Default::default() };
    let b = p.put(Pool, 0.0, 60.0, 260.0, 460.0);
    p.put(Core, 95.0, 410.0, 70.0, 40.0);
    let x = p.put(Exchanger, 480.0, 280.0, 160.0, 100.0);
    let w = p.put(Tower, 860.0, 60.0, 230.0, 440.0);
    let out = p.join((b, 0), (x, 0), &[]);
    p.gear(Pump, 350.0, 198.0, out);
    p.join((x, 1), (b, 1), &[]);
    p.join((x, 2), (w, 0), &[]);
    let cold = p.join((w, 1), (x, 3), &[[740.0, 420.0]]);
    p.gear(Pump, 795.0, 480.0, cold);
    for i in &mut p.items {
        if i.kind == Core { i.fuel = Fuel::Pool }
    }
    p
}

fn rbmk() -> Plan {
    let mut p = Plan { name: "RBMK, reaktor grafitowy".into(), unit: 20.0, ..Default::default() };
    let v = p.put(Vessel, 60.0, 140.0, 280.0, 340.0);
    p.put(Core, 100.0, 270.0, 200.0, 170.0);
    p.put(Lid, 50.0, 120.0, 300.0, 40.0);
    let (t, c) = machines(&mut p, 520.0, 40.0);
    // Obejscie pod spodem: na wspolnym odcinku widac rure glowna.
    let by = p.join((v, 1), (c, 4), &[[370.0, 290.0], [540.0, 290.0], [540.0, 230.0]]);
    p.gear(Valve, 450.0, 290.0, by);
    let main = p.join((v, 1), (t, 0), &[]);
    p.gear(Valve, 420.0, 222.0, main);
    let feed = p.join((c, 1), (v, 2), &[]);
    p.gear(Pump, 500.0, 480.0, feed);
    p.inject(v, [-170.0, 230.0], 440.0, -15.0);
    p.put(Diesel, 640.0, 500.0, 100.0, 70.0);
    for i in &mut p.items {
        if i.kind == Core { i.fuel = Fuel::Rbmk }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rura najpierw odchodzi kawalek od przylacza, a dopiero potem skreca, takze gdy zakret ustawiono za sciana elementu.
    #[test]
    fn kolanko_nie_wchodzi_w_sciane() {
        let clear = |pts: &[V2], s: &Socket| pts.len() < 4 || (pts[1][0] - pts[0][0]) * s.dir[0] + (pts[1][1] - pts[0][1]) * s.dir[1] > 19.0;
        for fuel in Fuel::ALL {
            let plan = Plan::preset(fuel);
            for q in &plan.pipes {
                let (mut pts, a, b) = (plan.path(q), plan.item(q.from.0).unwrap().socket(q.from.1), plan.item(q.to.0).unwrap().socket(q.to.1));
                assert!(clear(&pts, &a), "{fuel:?}: rura {} od {:?}: {pts:?}", q.id, a.at);
                pts.reverse();
                assert!(clear(&pts, &b), "{fuel:?}: rura {} do {:?}: {pts:?}", q.id, b.at);
            }
        }
    }
    #[test]
    fn gotowce_sa_poprawne_i_przezywaja_zapis() {
        for f in Fuel::ALL {
            let p = Plan::preset(f);
            let c = p.check();
            assert!(c.ready(), "{}: {:?}", p.name, c.notes);
            assert!(c.cooling == 1.0, "{}: {:?}", p.name, c.notes);
            assert!(c.chains.iter().all(|c| c.role != Role::None), "{}: {:?}", p.name, c.chains);
            assert_eq!(Plan::load(&p.save()).unwrap(), p);
            let s = c.spec.unwrap();
            assert!((s.rated / f.spec().rated - 1.0).abs() < 1e-6 && (s.core[0] - f.spec().core[0]).abs() < 1e-3, "{s:?}");
        }
    }

    /// Bez wody chlodzacej para nie ma sie gdzie skroplic, wiec cisnienie rosnie i automat wylacza zrodlo.
    #[test]
    fn magiczne_zrodlo_napedza_turbine() {
        assert!(Plan::kettle().check().ready());
        let c = Plan::preset(Fuel::Magic).check();
        assert!(c.ready() && c.notes.iter().all(|n| n.0 == Level::Good), "{:?}", c.notes);
        let mut p = c.plant().unwrap();
        p.run(600.0);
        assert!((0.95..1.05).contains(&(p.power() / p.spec.rated)) && (1300.0..1450.0).contains(&p.electric) && p.events.is_empty(), "{} {} {} {:?}", p.power(), p.electric, p.vessel.s.p, p.events);
        p.cooling_set = 0.0;
        p.run(900.0);
        assert!(p.scram.is_some() && !p.ruptured && p.power() < 1.0, "{} {:?}", p.vessel.s.p, p.events);
        println!("{:?}", p.events);
    }

    #[test]
    fn sciany_lacza_sie_w_naczynie() {
        let mut p = Plan { unit: 20.0, ..Default::default() };
        let wall = |p: &mut Plan, at: V2, size: V2| { let id = p.add(Wall, at); p.item_mut(id).unwrap().size = size; p.enclose() };
        assert!(wall(&mut p, [0.0, 200.0], [300.0, 10.0]).is_none());
        assert!(wall(&mut p, [10.0, 0.0], [10.0, 200.0]).is_none());
        // Za daleko od dna: woda by wyciekla.
        assert!(wall(&mut p, [360.0, 50.0], [10.0, 150.0]).is_none());
        let id = wall(&mut p, [290.0, 50.0], [10.0, 150.0]).unwrap();
        let b = p.item(id).unwrap();
        assert!(b.kind == Pool && b.bounds() == [10.0, 50.0, 300.0, 210.0] && p.items.len() == 2, "{:?}", p.items);
        assert_eq!(wall(&mut p, [10.0, 45.0], [290.0, 10.0]), Some(id));
        assert_eq!(p.item(id).unwrap().kind, Vessel);
        assert_eq!(Plan::load(&p.save()).unwrap(), p);
    }

    /// Elementy zlozone ze scian i zawartosci dzialaja tak samo jak gotowe.
    #[test]
    fn zbiornik_staje_sie_tym_co_w_srodku() {
        for (fuel, kind, f) in [
            (Fuel::Pwr, Pressurizer, Fill::Heater), (Fuel::Pwr, Boiler, Fill::Coil), (Fuel::Heavy, Boiler, Fill::Coil), (Fuel::Pwr, Condenser, Fill::Coil), (Fuel::Bwr, Condenser, Fill::Coil),
            (Fuel::Pool, Exchanger, Fill::Coil), (Fuel::Bwr, Injection, Fill::Pump), (Fuel::Pwr, Injection, Fill::Pump),
        ] {
            let whole = Plan::preset(fuel);
            let old = whole.first(kind).unwrap().clone();
            let mut p = whole.clone();
            p.items.retain(|i| i.id != old.id);
            // Cztery sciany w miejscu gotowego elementu.
            let b = old.bounds();
            let (w, h) = (b[2] - b[0], b[3] - b[1]);
            for (at, size) in [([b[0], b[3] - WALL], [w, WALL]), ([b[0], b[1]], [WALL, h]), ([b[2] - WALL, b[1]], [WALL, h]), ([b[0], b[1]], [w, WALL])] {
                let id = p.add(Wall, at);
                p.item_mut(id).unwrap().size = size;
                p.enclose();
            }
            let v = p.items.iter().find(|i| i.kind == Vessel && !p.hot(i)).unwrap_or_else(|| panic!("{fuel:?} {kind:?}")).clone();
            // Rury starego elementu wisza w powietrzu i czekaja na nowy.
            assert!(p.hollow(&v) && p.first(Vessel).is_none_or(|r| r.id != v.id || fuel == Fuel::Pool));
            assert_eq!(p.stuff(v.id, f), Some(kind), "{fuel:?}");
            for q in &mut p.pipes { for e in [&mut q.from, &mut q.to] { if e.0 == old.id { e.0 = v.id } } }
            let i = p.item(v.id).unwrap();
            assert_eq!((i.bounds(), i.flip), (old.bounds(), old.flip), "{fuel:?} {kind:?}");
            let (a, b) = (whole.check(), p.check());
            assert!(b.ready() && format!("{:?}", a.spec) == format!("{:?}", b.spec), "{fuel:?} {kind:?} {:?}", b.notes);
        }
        // Rdzenia i podlaczonego zbiornika nie da sie niczym wypelnic.
        let mut p = Plan::preset(Fuel::Pwr);
        let v = p.first(Vessel).unwrap().id;
        assert!(p.stuff(v, Fill::Heater).is_none());
        let id = p.put(Vessel, 2000.0, 0.0, 80.0, 100.0);
        assert_eq!(p.first(Vessel).unwrap().id, v);
        assert_eq!(p.stuff(id, Fill::Gas), Some(Accumulator));
    }

    #[test]
    fn odwrocona_pompa_odwraca_przeplyw() {
        let mut p = Plan::preset(Fuel::Bwr);
        let id = p.items.iter().find(|i| i.kind == Pump && p.check().gear(i.id).0 == Role::Cold).unwrap().id;
        p.item_mut(id).unwrap().flip = true;
        let c = p.check();
        assert_eq!(c.cooling, 0.0, "{:?}", c.notes);
        assert!(c.ready());
        let mut p = Plan::preset(Fuel::Bwr);
        p.swap_entry(p.first(Condenser).unwrap().id);
        let c = p.check();
        assert!(c.top && c.cooling == 1.0 && c.ready(), "{:?}", c.notes);
    }

    #[test]
    fn pompe_mozna_wyjac_i_wstawic() {
        let mut p = Plan::preset(Fuel::Bwr);
        let c = p.check();
        let id = p.items.iter().find(|i| i.kind == Pump && c.gear(i.id).0 == Role::Feed).unwrap().id;
        let at = p.item(id).unwrap().center();
        let n = p.pipes.len();
        p.remove(id);
        assert_eq!(p.pipes.len(), n - 1);
        assert!(!p.check().ready());
        let (pipe, seg) = p.pipe_at(at, 20.0).expect("rura zostaje na miejscu");
        p.insert(Pump, at, pipe, seg);
        assert!(p.check().ready(), "{:?}", p.check().notes);
    }

    /// Ile pomp na rysunku (i wbudowanych), tyle wlacznikow, a kazdy rusza tylko swoja pompe.
    #[test]
    fn kazda_pompa_ma_swoj_wlacznik() {
        for f in Fuel::ALL {
            let p = Plan::preset(f);
            let mut m = p.check().plant().unwrap();
            // Pompy wtrysku maja wspolny przelacznik z zaworem.
            let drawn = p.items.iter().filter(|i| i.kind == Pump).count() - p.standby().len();
            assert_eq!(m.pumps.iter().filter(|x| !x.inside).count(), drawn, "{f:?}");
            assert!(m.pumps.iter().enumerate().all(|(n, x)| x.number == n + 1), "{f:?} {:?}", m.pumps);
            for n in 0..m.pumps.len() {
                m.press(n);
                assert!((0..m.pumps.len()).all(|j| m.running(j) == (j != n)), "{f:?} {n}");
                m.press(n);
                assert!((0..m.pumps.len()).all(|j| m.running(j)), "{f:?} {n}");
            }
        }
        // Dwie pompy w jednej rurze: po wylaczeniu jednej druga dalej tloczy polowe.
        let (p, [id, _]) = doubled(Fuel::Bwr, Role::Cold, [1.0; 2]);
        let mut m = p.check().plant().unwrap();
        let n = m.pumps.iter().position(|x| x.id == id).unwrap();
        m.press(n);
        m.run(30.0);
        assert!((m.cooling - 0.5).abs() < 0.01, "{} {:?}", m.cooling, m.pumps);
    }

    /// Gotowiec, w ktorym na rurze o tej roli stoja dwie pompy o podanej wydajnosci: dawna i nowa.
    fn doubled(f: Fuel, role: Role, power: [f32; 2]) -> (Plan, [u32; 2]) {
        let mut p = Plan::preset(f);
        let c = p.check();
        let id = p.items.iter().find(|i| i.kind == Pump && c.gear(i.id).0 == role).unwrap().id;
        // Druga staje w polowie najdluzszego odcinka rury.
        let (at, pipe, seg) = p.pipes.iter().filter(|q| c.role(q.id).0 == role).flat_map(|q| p.path(q).windows(2).enumerate().map(|(n, g)| (dist(g[0], g[1], g[1]), [(g[0][0] + g[1][0]) / 2.0, (g[0][1] + g[1][1]) / 2.0], q.id, n)).collect::<Vec<_>>()).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| (x.1, x.2, x.3)).unwrap();
        let new = p.insert(Pump, at, pipe, seg);
        if p.check().pumps.iter().find(|x| x.id == new).unwrap().power < 0.0 { p.item_mut(new).unwrap().flip ^= true }
        for (id, v) in [id, new].into_iter().zip(power) { p.item_mut(id).unwrap().power = v }
        (p, [id, new])
    }
    /// Liczy sie to, ile wody tlocza wlaczone pompy, a nie ile ich stoi: zapasowa po wylaczeniu drugiej daje tyle pradu, co jedna sama.
    #[test]
    fn zapasowa_pompa_nie_szkodzi() {
        let go = |p: &Plan, off: Option<u32>| {
            let mut m = p.check().plant().unwrap();
            m.run(60.0);
            if let Some(id) = off { let n = m.pumps.iter().position(|x| x.id == id).unwrap(); m.press(n) }
            m.run(3600.0);
            assert!(m.events.is_empty(), "{:?}", m.events);
            // Automat BWR trzyma prety przy granicy i moc rdzenia bywa o 2% mniejsza, a tu chodzi o chlodzenie: prad z tego samego ciepla.
            m.electric * m.spec.rated / m.power()
        };
        let roles = |f: Fuel| if f == Fuel::Bwr { vec![Role::Cold, Role::Feed] } else { vec![Role::Cold, Role::Feed, Role::ColdLeg] };
        let mut all = vec![];
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Pebble] { for r in roles(f) { all.push((f, r, [1.0, 1.0])) } }
        // Slabsza z dwoch roznych tez daje tyle, co postawiona samotnie.
        for f in [Fuel::Bwr, Fuel::Pwr] { all.push((f, Role::Cold, [0.6, 0.5])) }
        std::thread::scope(|t| for (f, role, power) in all { t.spawn(move || {
            let (p, [old, new]) = doubled(f, role, power);
            let mut alone = Plan::preset(f);
            alone.item_mut(old).unwrap().power = power[0];
            let (one, two, spare) = (go(&alone, None), go(&p, None), go(&p, Some(new)));
            println!("{f:?} {role:?} {power:?}: jedna {one:.1}, dwie {two:.1}, z dwoch jedna {spare:.1} MW");
            assert!((spare / one - 1.0).abs() < 0.005 && two > 0.995 * one, "{f:?} {role:?}: {one} {two} {spare}");
        }); });
    }

    /// Pompa nad lustrem wody zasysa powietrze: uwaga w projekcie, a w pracy zero przeplywu.
    #[test]
    fn pompa_nad_woda_nie_ciagnie() {
        for f in Fuel::ALL { assert!(Plan::preset(f).check().notes.iter().all(|n| !n.1.contains("zassie powietrze")), "{f:?}") }
        let lift = |role: Role, up: f32| {
            let mut p = Plan::preset(Fuel::Bwr);
            let c = p.check();
            let id = p.items.iter().find(|i| i.kind == Pump && c.gear(i.id).0 == role).unwrap().id;
            p.item_mut(id).unwrap().at[1] -= up;
            p.check()
        };
        let c = lift(Role::Cold, 60.0);
        assert!(c.ready() && c.notes.iter().any(|n| n.1.starts_with("Pompa chłodząca stoi wyżej")));
        let mut m = c.plant().unwrap();
        m.run(30.0);
        assert!(m.cooling < 1.0e-6 && m.events.iter().any(|e| e.1.starts_with("Pompa stoi nad wodą")), "{} {:?}", m.cooling, m.events);
        // Tuz pod lustrem pompa dziala przy pelnej mocy, ale przy malej juz nie: projekt ma o tym uprzedzic.
        let near = (0..110).map(|up| lift(Role::Feed, up as f32)).find(|c| c.pumps.iter().any(|p| p.of == Circle::Feed && (0.96..1.0).contains(&p.need))).expect("wysokosc tuz pod lustrem");
        assert!(near.notes.iter().any(|n| n.1.starts_with("Pompa zasilająca stoi tuż pod")));
        let mut m = near.plant().unwrap();
        m.run(30.0);
        let gasps = |m: &crate::plant::Plant| m.events.iter().any(|e| e.1.starts_with("Pompa stoi nad wodą"));
        assert!(!gasps(&m), "{:?}", m.events);
        m.target = 0.3;
        m.run(900.0);
        assert!(gasps(&m), "{}", m.hotwell());
        // Bez pompy zasilajacej woda zostaje w skraplaczu i jej lustro sie podnosi.
        let c = lift(Role::Feed, 110.0);
        let mut m = c.plant().unwrap();
        let n = m.pumps.iter().position(|p| p.of == Circle::Feed).unwrap();
        assert!(m.pumps[n].need > 1.0 && m.pumps[n].need.is_finite() && !m.primed(n), "{:?}", m.pumps[n]);
        let was = m.feed;
        let mut low = was;
        let full = m.hotwell();
        for _ in 0..1000 { m.step(); low = low.min(m.feed) }
        assert!(low < 0.5 * was && m.hotwell() > full, "{} {low} {was}", m.hotwell());
    }

    /// Zawor obejscia przejety od automatu robi tylko to, co mu kazano.
    #[test]
    fn obejscie_slucha_gracza() {
        let mut m = Plan::preset(Fuel::Bwr).check().plant().unwrap();
        m.run(20.0);
        m.bypass_auto = false;
        m.stop_turbine("Turbina odcięta ręcznie");
        m.run(5.0);
        assert_eq!(m.bypass, 0.0);
        m.bypass_set = 0.4;
        m.run(10.0);
        assert!((m.bypass - 0.4).abs() < 1e-9);
        let mut p = Plan::preset(Fuel::Bwr);
        let c = p.check();
        let v = p.items.iter().find(|i| i.kind == Valve && c.gear(i.id).0 == Role::Bypass).unwrap().id;
        p.remove(v);
        assert!(!p.check().bypass && p.check().ready());
    }

    #[test]
    fn wiekszy_rdzen_to_wieksza_moc() {
        let mut p = Plan::preset(Fuel::Bwr);
        let id = p.first(Core).unwrap().id;
        p.item_mut(id).unwrap().size[1] *= 0.5;
        let s = p.check().spec.unwrap();
        assert!((s.rated / BWR.rated - 0.5).abs() < 1e-6);
    }

    /// Projekt z rdzeniem `w` na `h` razy gotowiec; wszystko, co odbiera cieplo, rosnie razem z moca.
    fn grown(f: Fuel, w: f32, h: f32) -> Plan {
        let mut p = Plan::preset(f);
        let r = (w * w * h).sqrt();
        for i in &mut p.items {
            let (x, y) = match i.kind { Core => (w, h), Turbine | Condenser => (r, r), Tower | Boiler | Pressurizer => (r, 1.0), Diesel => (r, 1.0), _ => (1.0, 1.0) };
            if i.kind == Core { i.at = [i.at[0] - i.size[0] * (w - 1.0) / 2.0, i.at[1] - i.size[1] * (h - 1.0)] }
            i.size = [i.size[0] * x, i.size[1] * y];
            if i.kind == Pump { i.power *= r * r }
            // Skraplacz rosnie w gore, zeby pompa zostala pod lustrem wody.
            if i.kind == Condenser { i.at[1] -= i.size[1] * (1.0 - 1.0 / y) }
        }
        p
    }
    /// Szeroki i niski rdzen kolysal moca z boku na bok i po kilku minutach robil SCRAM.
    #[test]
    fn szeroki_rdzen_pracuje_spokojnie() {
        std::thread::scope(|t| {
            for (w, h) in [(1.6, 1.3), (1.23, 1.0), (1.45, 0.72), (1.6, 0.59), (1.7, 0.52), (1.0, 1.44)] {
                t.spawn(move || {
                    let mut p = grown(Fuel::Bwr, w, h).check().plant().unwrap();
                    // Wal nie zawsze trafia tu w generator, a chodzi o sam rdzen.
                    p.generator = true;
                    p.run(1800.0);
                    assert!(p.scram.is_none() && p.tilt() < 0.05 && (p.power() / p.spec.rated - 1.0).abs() < 0.02, "{w}x{h}: {} {:?}", p.tilt(), p.events);
                });
            }
        });
        // Wiekszy od kazdego prawdziwego reaktora tez dziala, z sama uwaga.
        let big = grown(Fuel::Bwr, 1.6, 1.3).check();
        assert!(big.ready() && big.spec.unwrap().rated > 12_000.0 && big.notes.iter().any(|n| n.0 == Level::Warn && n.1.starts_with("Większy niż każdy")));
    }
    /// Za mala chlodnia to cieplejsza woda, gorsza proznia i mniej pradu, a duza odwrotnie.
    #[test]
    fn wielkosc_chlodni_ma_znaczenie() {
        let go = |size: f32| {
            let mut p = Plan::preset(Fuel::Bwr);
            let id = p.first(Tower).unwrap().id;
            p.item_mut(id).unwrap().size[0] *= size;
            let c = p.check();
            let mut m = c.plant().unwrap();
            m.run(3600.0);
            println!("chlodnia {size}: basen {:.1} C, {:.1} kPa, {:.0} MWe {:?}", m.basin, m.condenser.s.p * 100.0, m.electric, m.events);
            (m.basin, m.electric, c.notes.iter().any(|n| n.1.starts_with("Chłodnia za mała")))
        };
        let (a, b, c) = std::thread::scope(|t| { let (a, b) = (t.spawn(|| go(0.75)), t.spawn(|| go(1.0))); let c = go(1.4); (a.join().unwrap(), b.join().unwrap(), c) });
        assert!(a.0 > b.0 + 5.0 && b.0 > c.0 + 2.0 && a.1 < b.1 - 15.0 && b.1 < c.1 - 5.0 && a.2 && !b.2 && !c.2, "{a:?} {b:?} {c:?}");
    }
    /// PWR z wiekszym rdzeniem: rdzen szerszy o tyle, ile w lekcji, oraz podana szerokosc wytwornicy i wydajnosc pompy obiegowej.
    fn wider(boiler: f32, power: f32, cushion: f32) -> Plan {
        let mut p = grown(Fuel::Pwr, 4.0 / 3.0, 1.0);
        for (k, w) in [(Boiler, boiler), (Pressurizer, cushion)] { let id = p.first(k).unwrap().id; p.item_mut(id).unwrap().size[0] = w }
        let c = p.check();
        let id = p.items.iter().find(|i| i.kind == Pump && c.gear(i.id).0 == Role::ColdLeg).unwrap().id;
        p.item_mut(id).unwrap().power = power;
        p
    }
    /// Pompa obiegowa gotowego PWR to dla wiekszego rdzenia za malo: woda jest goretsza, a ze stara wytwornica reaktor staje.
    #[test]
    fn wiekszy_pwr_potrzebuje_wiekszej_pompy() {
        let (weak, good) = (wider(160.0, 1.0, 70.0), wider(160.0, 1.8, 70.0));
        assert!(weak.check().ring.unwrap()[0] < 0.6 && good.check().ring.unwrap().iter().all(|r| (0.99..1.02).contains(r)));
        let warned = |p: &Plan| ["Pompa obiegowa za słaba", "Wytwornica pary za mała"].map(|t| p.check().notes.iter().any(|n| n.1.starts_with(t)));
        let poor = wider(120.0, 1.0, 70.0);
        assert!(warned(&weak) == [false; 2] && warned(&good) == [false; 2] && warned(&poor) == [true; 2]);
        let go = |p: &Plan| { let mut m = p.check().plant().unwrap(); m.run(300.0); m };
        let (a, b, c, d) = (go(&weak), go(&good), go(&Plan::preset(Fuel::Pwr)), go(&poor));
        assert!(a.scram.is_none() && a.recirc < 0.6 && a.primary.t > c.primary.t + 11.0, "{} {:?}", a.primary.t, a.events);
        assert!(d.scram.is_some_and(|s| s.0 == crate::plant::Trip::Pressure && s.1 < 10.0), "{:?}", d.events);
        assert!(b.scram.is_none() && b.recirc > 0.99 && (b.primary.t - c.primary.t).abs() < 1.5, "{} {:?}", b.primary.t, b.events);
    }
    /// Wieksza wytwornica to wiecej wody w obiegu, a wiec i wiecej tej, ktora po SCRAM oddaje stabilizator.
    #[test]
    fn wieksza_wytwornica_potrzebuje_wiekszego_stabilizatora() {
        let water = |p: &Plan| p.check().spec.unwrap().primary.unwrap().volume;
        assert!((water(&wider(160.0, 1.8, 70.0)) / water(&Plan::preset(Fuel::Pwr)) - 1.31).abs() < 0.01);
        let go = |cushion: f32| {
            let mut m = wider(160.0, 1.8, cushion).check().plant().unwrap();
            m.run(60.0);
            m.trip(crate::plant::Trip::Manual);
            let mut low = 1.0f64;
            for _ in 0..120 { m.run(1.0); low = low.min(m.primary.level) }
            low
        };
        assert!(go(70.0) < 0.08 && go(100.0) > 0.2, "{} {}", go(70.0), go(100.0));
        let warned = |w: f32| wider(160.0, 1.8, w).check().notes.iter().any(|n| n.1.starts_with("Stabilizator za mały"));
        assert!(warned(70.0) && !warned(100.0));
    }
    /// Zawory i dziury PWR rosna z moca, maly diesel slabiej zasila pompy, a drugi element tylko ostrzega.
    #[test]
    fn duzy_blok_potrzebuje_duzych_zabezpieczen() {
        let (a, b) = (Plan::preset(Fuel::Pwr).check().spec.unwrap().primary.unwrap(), grown(Fuel::Pwr, 1.0, 1.4).check().spec.unwrap().primary.unwrap());
        assert!((b.scale / a.scale - 1.4).abs() < 1.0e-3 && (b.hole / a.hole - 1.4).abs() < 1.0e-3);
        let warned = |p: &Plan, t: &str| p.check().notes.iter().any(|n| n.0 == Level::Warn && n.1.starts_with(t));
        let mut p = grown(Fuel::Bwr, 1.0, 1.4);
        assert!(!warned(&p, "Generator awaryjny za mały"));
        let id = p.first(Diesel).unwrap().id;
        p.item_mut(id).unwrap().size = Diesel.size();
        assert!(warned(&p, "Generator awaryjny za mały"));
        let mut m = p.check().plant().unwrap();
        m.blackout();
        m.run(20.0);
        assert!((m.might() - 1.0 / 1.4).abs() < 0.01, "{}", m.might());
        assert!(!warned(&p, "Druga turbina"));
        p.add(Turbine, [900.0, -400.0]);
        assert!(warned(&p, "Druga turbina"));
    }

    #[test]
    fn gotowce_pracuja_spokojnie() {
        std::thread::scope(|t| {
            for f in Fuel::ALL {
                t.spawn(move || {
                    let mut p = Plan::preset(f).check().plant().unwrap();
                    p.run(400.0);
                    let r = p.power() / p.spec.rated;
                    assert!((0.95..1.05).contains(&r) && p.events.is_empty(), "{f:?} {r} {:?}", p.events);
                    assert!(p.bypass == 0.0, "{f:?}: obejście otwarte bez powodu, {}", p.bypass);
                    assert!(f == Fuel::Pool || p.electric > 0.0 || f == Fuel::Rocket && p.thrust > 70.0);
                });
            }
        });
    }

    /// Zbiornik z helem ma zawor w sobie: dziala, ale nie udaje elementu z rysunku ani miejsca dla ekipy. W innych reaktorach zawor trzeba narysowac.
    #[test]
    fn zawor_na_helu_nie_ma_przelacznika() {
        let c = Plan::preset(Fuel::Pebble).check();
        assert!(!c.relief && c.plant().unwrap().relief_ok && c.notes.iter().all(|n| n.0 == Level::Good), "{:?}", c.notes);
        assert!(!crate::shift::Place::list(&c.spec.unwrap()).contains(&crate::shift::Place::Relief));
        let mut p = Plan::preset(Fuel::Pwr);
        assert!(p.check().relief);
        p.items.retain(|i| i.kind != Relief);
        let c = p.check();
        assert!(!c.relief && !c.plant().unwrap().relief_ok);
    }
    /// Okret: szybkie zmiany mocy, cicha jazda bez pomp, ruszanie mimo ksenonu i brak pradu.
    #[test]
    fn okret_plynie() {
        let start = || { let c = Plan::preset(Fuel::Sub).check(); assert!(c.notes.iter().all(|n| n.0 == Level::Good), "{:?}", c.notes); c.plant().unwrap() };
        let show = |t: &str, p: &Plant| println!("{t}: {:.1} MW, wal {:.1}, prad {:.1}, {:.1} wezla, prety {:.3}, woda {:.0} C, {:.1} bar, stab {:.2}, ksenon {:.0} pcm, {:?}", p.power(), p.thrust, p.electric, p.knots, p.rods, p.primary.t, p.primary.p, p.primary.level, p.poisoning() * 1e5, p.events);
        std::thread::scope(|t| {
            t.spawn(move || {
                let mut p = start();
                p.run(300.0);
                assert!((24.0..26.0).contains(&p.knots) && (43.0..47.0).contains(&p.thrust) && (3.9..4.1).contains(&p.electric) && p.basin == crate::plant::SEA && p.boron == 0.0, "{} {} {}", p.knots, p.thrust, p.electric);
                for goal in [0.3, 1.0, 0.1] {
                    p.target = goal;
                    p.run(700.0);
                    show(&format!("cel {goal}"), &p);
                    assert!(p.scram.is_none() && (p.power() / 220.0 - goal).abs() < 0.04, "{:?}", p.events);
                }
            });
            t.spawn(move || {
                let mut p = start();
                p.target = 0.25;
                p.run(900.0);
                p.recirc_on = false;
                p.run(900.0);
                show("bez pomp", &p);
                assert!(p.scram.is_none() && p.recirc == 0.0 && p.knots > 13.0);
            });
            t.spawn(move || {
                let mut p = start();
                p.run(60.0);
                p.trip(crate::plant::Trip::Manual);
                p.run(3.0 * 3600.0);
                assert!(p.reset(), "{:?}", p.events);
                p.run(1200.0);
                show("trzy godziny po SCRAM", &p);
                assert!(p.power() > 12.0 && p.poisoning() > 0.04);
            });
            t.spawn(move || {
                let mut p = start();
                p.blackout();
                p.run(6.0 * 3600.0);
                show("bez pradu", &p);
                assert!(p.bare() == 0.0 && p.dry < 400.0);
                // Zimny ruszy, wiec prety musza trzymac takze wtedy.
                p.cool_down();
                assert!(p.rho < -0.01, "{}", p.rho);
            });
        });
    }

    /// Kadlub nie urosnie: za duzy element albo czerpnia w srodku zatrzymuja projekt.
    #[test]
    fn kadlub_ma_granice() {
        let bad = |f: &dyn Fn(&mut Plan)| { let mut p = Plan::preset(Fuel::Sub); f(&mut p); !p.check().ready() };
        assert!(!bad(&|_| ()));
        assert!(bad(&|p| p.items.iter_mut().find(|i| i.kind == Containment).unwrap().size[1] += 100.0));
        assert!(bad(&|p| p.items.iter_mut().find(|i| i.kind == Sea).unwrap().at[1] -= 200.0));
        assert!(bad(&|p| { p.add(Tower, [500.0, 100.0]); }));
        // Czerpnia dziala takze na ladzie, a chlodnia tam zostaje chlodnia.
        assert!(!Plan::preset(Fuel::Pwr).check().spec.unwrap().sea);
    }
}
