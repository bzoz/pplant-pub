//! Hala paliwa: suwnica, rozbierany reaktor, basen na zuzyte paliwo i pojemniki na placu.
//! Wymiary w metrach, `y` rosnie w dol. Gdzie co stoi, mowi `Site`: na glownym ekranie uklada je `refuel` z rysunku gracza.
//!
//! Kaseta na rysunku to jedna trzecia paliwa z kilku kolumn rdzenia: tyle wymienia sie w czasie postoju.

use crate::plant::{Plant, Spec};

/// Dlugosc kasety.
pub const LONG: f32 = 4.4;
/// Wysokosc pojemnika i kontenera ze swiezym paliwem.
pub const CASK: f32 = 5.8;
/// Tyle wody ma zostac nad napromieniowana kaseta.
const SHIELD: f32 = 2.2;
/// Zwykly stojak, w ktorym liczy sie mnozenie: jego poczatek i miejsce na pojemnik.
const RACK: f32 = 32.6;
const PIT: f32 = 53.0;
/// Rozstaw kaset w gestym stojaku, w stojaku z borem i w pojemniku.
pub const STEP: f32 = 0.95;
pub const WIDE: f32 = 1.5;
const CELL: f32 = 0.72;

/// Ile jest miejsc z plytami boru.
pub const SAFE: usize = 2;
/// Najwiekszy basen i najwiekszy plac, jakie da sie postawic.
pub const MOST: usize = 32;
pub const LOTS: usize = 8;
pub const CELLS: usize = 4;
pub const LOAD: usize = 4;
/// Najwiecej ciepla, z jakim wolno zamknac pojemnik [kW na tone uranu], i granica mnozenia, ktorej pilnuja przepisy.
pub const COOL: f64 = 4.0;
pub const LIMIT: f64 = 0.95;
/// Ponizej tego filtry moga wylapac caly bor i reakcja nie ruszy.
pub const HOLD: f64 = 0.98;

/// Gdzie co stoi. Metr to taka miara, w ktorej kaseta ma 4,4 m, wiec w malym reaktorze metry sa krotsze.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Site {
    /// Jednostek rysunku na metr.
    pub u: f32,
    /// 1, gdy basen jest na prawo od reaktora, -1, gdy na lewo.
    pub side: f32,
    /// Posadzka nad reaktorem, lustro wody, dno kanalu i dno basenu.
    pub rim: f32,
    pub water: f32,
    pub sill: f32,
    pub floor: f32,
    /// Srodek zbiornika, polowa szerokosci, kolnierz i wysokosc pokrywy.
    pub well: f32,
    pub half: f32,
    pub flange: f32,
    pub cap: f32,
    /// Czubek i dno kaset, pierwsza kolumna rdzenia i odstep.
    pub core: [f32; 2],
    pub slot: [f32; 2],
    /// Szyb nad reaktorem, brama albo kanal i basen: od lewej do prawej.
    pub cavity: [f32; 2],
    pub gate: [f32; 2],
    pub pool: [f32; 2],
    /// Kolejne miejsca w stojaku, liczac od reaktora, polowa szerokosci kasety i odstep w gestym stojaku.
    pub racks: Vec<f32>,
    pub rod: f32,
    pub pitch: f32,
    /// Miejsce na pojemnik, polowa jego szerokosci i odstep kaset w srodku. Tak samo w ciezarowce.
    pub pit: f32,
    pub cask: f32,
    pub cell: f32,
    /// Srodek i podloga ciezarowki; srodki miejsc na placu i jego podloga.
    pub truck: V2,
    pub pads: Vec<f32>,
    pub yard: f32,
    /// Srodek miejsca na suche i na mokre czesci.
    pub trays: [f32; 2],
    /// Tor: od, do, i najwyzsze polozenie haka.
    pub rail: [f32; 3],
    /// Sciany i podlogi, nad ktorymi hak musi przejsc: od, do, gorny brzeg.
    pub blocks: Vec<[f32; 3]>,
    /// Maszyna przeladunkowa: chowa kasete w oslonie, wiec nie potrzebuje kanalu z woda.
    pub tube: bool,
}
type V2 = [f32; 2];
impl Site {
    /// Miejsce w poziomie przeliczone na zwykly stojak: od niego zalezy mnozenie, a nie od tego, jak szeroko go narysowano.
    fn logical(&self, x: f32) -> Option<f32> {
        if x < self.pool[0] || x > self.pool[1] { return None }
        let at = |n: usize| self.racks[n];
        let away = |from: f32| (x - from) * self.side;
        if away(self.pit) > -1.06 * self.cask { return Some(PIT + away(self.pit) / self.cell * CELL) }
        let dense = RACK + 0.6 + SAFE as f32 * WIDE + 0.5;
        if away(at(SAFE)) > -0.84 * self.pitch { return Some(dense + away(at(SAFE)) / self.pitch * STEP) }
        Some(RACK + 0.6 + away(at(0)) / ((at(1) - at(0)) * self.side) * WIDE)
    }
}

/// Mnozenie jednej swiezej kasety w wodzie i ile dokladaja sobie dwie stojace obok siebie.
/// Dobrane tak, zeby dwie obok siebie byly jeszcze bezpieczne, a trzy juz nie.
const ALONE: f64 = 0.78;
const PAIR: f64 = 0.16;
/// Plyta boru: tyle neutronow przepuszcza i tyle zostaje w samej kasecie.
const PLATE: f64 = 0.35;
const LINED: f64 = 0.93;
/// Bor wlany do basenu.
const DOSED: f64 = 0.80;

/// Kaseta: wypalenie [MWd/kg], ile dob temu wyszla z rdzenia i czy sie rozszczelnila.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rod {
    pub burn: f64,
    pub age: f64,
    pub broken: bool,
    /// Obejrzana i zmierzona w basenie; prosto z ciezarowki do rdzenia nie wolno.
    pub checked: bool,
}
impl Rod {
    pub const NEW: Rod = Rod { burn: 0.0, age: 0.0, broken: false, checked: false };
    pub fn fresh(&self) -> bool {
        self.burn < 0.5
    }
    /// Cieplo rozpadu [kW na tone uranu]: po roku okolo 10, potem maleje odwrotnie do czasu. Przyblizenie.
    pub fn heat(&self, span: f64) -> f64 {
        let years = (self.age / 365.0).max(1.0e-3);
        10.0 * (self.burn / span) * years.powf(if years < 1.0 { -0.8 } else { -1.0 })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Cask {
    pub rods: [Option<Rod>; CELLS],
}
impl Cask {
    pub fn count(&self) -> usize {
        self.rods.iter().flatten().count()
    }
    /// Srednie cieplo na tone paliwa w srodku.
    pub fn heat(&self, span: f64) -> f64 {
        self.rods.iter().flatten().map(|r| r.heat(span)).sum::<f64>() / CELLS as f64
    }
}

/// Czesc nad paliwem, w kolejnosci zdejmowania.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Part {
    Shield,
    Head,
    Dryer,
    Separator,
    Guides,
    Hatch,
}
use Part::*;
impl Part {
    pub fn name(self) -> &'static str {
        match self {
            Shield => "Płyta osłonowa",
            Head => "Pokrywa reaktora",
            Dryer => "Osuszacz pary",
            Separator => "Separator pary",
            Guides => "Prowadnice prętów",
            Hatch => "Właz w kadłubie",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Shield => "Gruby beton nad reaktorem. Osłania halę przed promieniowaniem w czasie pracy.",
            Head => "Stalowa pokrywa zbiornika. Trzyma ją kilkadziesiąt śrub, a każdą trzeba najpierw naciągnąć i odkręcić.",
            Dryer => "Zbiera z pary ostatnie krople, zanim para pójdzie do turbiny. Świeci promieniowaniem, więc odkłada się go pod wodę.",
            Separator => "Wiruje mieszaninę wody i pary, żeby woda spadła z powrotem. Świeci promieniowaniem, więc odkłada się go pod wodę.",
            Guides => "Prowadzą pręty sterujące prosto do paliwa. Świecą promieniowaniem, więc odkłada się je pod wodę.",
            Hatch => "W okręcie nad reaktorem jest kadłub. Żeby wymienić paliwo, trzeba go otworzyć w suchym doku.",
        }
    }
    /// Czesci, ktore staly przy paliwie, musza zostac pod woda.
    pub fn wet(self) -> bool {
        matches!(self, Dryer | Separator | Guides)
    }
}

/// Co wisi na haku.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Load {
    Part(usize),
    Fuel(Rod),
    Cask(Cask),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Spot {
    /// Reaktor: wierzchnia czesc, ktora jeszcze na nim jest.
    Stack,
    /// Miejsce odkladania czesci o numerze.
    Rest(usize),
    Core(usize),
    Rack(usize),
    Truck(usize),
    Cell(usize),
    Pit,
    Pad(usize),
}

/// Kupka paliwa, w ktorej moze ruszyc reakcja.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Pile {
    /// Mnozenie neutronow: od 1 reakcja sama sie podtrzymuje.
    pub k: f64,
    /// Moc wzgledna: 1 to blysk i wrzenie, a w spokoju zostaja same neutrony z rozpadu.
    pub power: f64,
    pub heat: f64,
}
const REST: f64 = 1.0e-5;
impl Pile {
    fn step(&mut self, dt: f64) {
        for _ in 0..4 {
            let dt = dt / 4.0;
            // Goraca woda i pecherze pary hamuja reakcje, wiec moc skacze i opada, zamiast rosnac bez konca.
            let rho = (self.k - 1.0) / self.k.max(0.1) - 0.02 * (self.heat + 0.8 * self.power);
            self.power = (self.power * (200.0 * rho * dt).clamp(-3.0, 3.0).exp() + REST * dt).clamp(REST, 40.0);
            self.heat += (self.power - 0.25 * self.heat) * dt;
        }
    }
    /// Ile razy wiecej neutronow niz bez sasiadow: tak licznik uprzedza o niebezpieczenstwie.
    pub fn gain(&self) -> f64 {
        1.0 / (1.0 - self.k).max(0.002)
    }
    pub fn live(&self) -> bool {
        self.power > 0.05 || self.k > 0.995 && self.heat > 0.05
    }
}

/// Co sie stalo w tym kroku, do dzwiekow i komunikatow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum News {
    Took,
    Put,
    Flash,
    Calm,
    Broke,
    Flooded,
    Drained,
    Arrived,
    Refused(&'static str),
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Hall {
    /// Widok hali jest otwarty.
    pub inside: bool,
    pub site: Site,
    #[serde(skip)]
    pub parts: &'static [Part],
    /// Ile czesci juz zdjeto; ta na haku tez jest zdjeta.
    pub gone: usize,
    /// Kasety w rdzeniu. Brak to puste miejsce, a `held` pamieta, co z niego wyjeto.
    pub core: Vec<bool>,
    held: Vec<f64>,
    pub racks: [Option<Rod>; MOST],
    pub truck: Option<[bool; LOAD]>,
    pub pit: Option<Cask>,
    pub pads: [Option<Cask>; LOTS],
    /// Pojemniki przestawione do dalszych rzedow.
    pub rows: usize,
    pub load: Option<Load>,
    /// Hak: polozenie i predkosc, a do tego wychylenie lin.
    pub at: [f32; 2],
    pub speed: [f32; 2],
    pub sway: [f32; 2],
    pub goal: Option<(Option<Spot>, [f32; 2])>,
    /// Po dojechaniu chwyc albo pusc.
    pub then: bool,
    /// Praca, na ktora czeka hak: sruby albo zamykanie pojemnika. Postep 0..1.
    #[serde(with = "crate::store::work")]
    pub busy: Option<(&'static str, f32)>,
    /// Zalanie szybu nad reaktorem, 0..1, i dojazd nowego pojemnika albo kontenera.
    pub flood: f32,
    pub roll: [f32; 2],
    pub pool: Pile,
    pub heart: Pile,
    /// Bor w basenie, 0..1. Filtry powoli go wylapuja.
    pub boron: f64,
    /// Ile wypadkow bylo i czy ktorys jeszcze trwa.
    pub accidents: usize,
    pub live: bool,
    /// Ile ciepla dostalo swieze paliwo w tym wypadku.
    harm: f64,
    /// Dawka w hali [uSv/h] i czas postoju [doby].
    pub dose: f64,
    pub days: f64,
    /// Ile kaset wymieniono w tym postoju.
    pub changed: usize,
    span: f64,
    /// Mnozenie swiezej kasety wzgledem paliwa 4,2%.
    rich: f64,
    /// Reaktor pracuje w czasie wymiany, jak RBMK.
    pub online: bool,
    #[serde(skip)]
    pub news: Vec<News>,
}

/// Mnozenie wzgledem paliwa 4,2%. W PWR do rdzenia o srednim wzbogaceniu wklada sie swieze kasety mocniejsze od sredniej.
fn strong(k: &Spec) -> f64 {
    let e = k.enrich * if k.primary.is_some() && !k.ship && !k.heavy { 1.4 } else { 1.0 };
    (e / (e + 0.9) / (4.2 / 5.1)).min(1.06)
}

/// Najwieksza wartosc wlasna macierzy, ktora mowi, ile neutronow z jednej kasety trafia do drugiej.
/// `list`: srodek kasety, ile jej jest na wysokosci pozostalych, mnozenie i czy ma wokol plyty boru.
pub fn multiply(list: &[(f32, f32, f64, bool)]) -> f64 {
    let n = list.len();
    if n == 0 { return 0.0 }
    let mut m = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            let (a, b) = (list[i], list[j]);
            m[i * n + j] = if i == j { ALONE * a.2 * if a.3 { LINED } else { 1.0 } } else {
                // Woda miedzy kasetami zatrzymuje neutrony: jedno puste miejsce tlumi je osmiokrotnie.
                let gap = ((a.0 - b.0).abs() - STEP).max(-0.4) as f64;
                let plate = if a.3 || b.3 { PLATE } else { 1.0 };
                PAIR * plate * (a.2 * b.2).sqrt() * (-gap / 0.45).exp().min(1.6) * (a.1.min(b.1)) as f64
            };
        }
    }
    let mut v = vec![1.0; n];
    let mut top = 0.0;
    for _ in 0..40 {
        let w: Vec<f64> = (0..n).map(|i| (0..n).map(|j| m[i * n + j] * v[j]).sum()).collect();
        top = w.iter().fold(0.0f64, |a, b| a.max(*b));
        for i in 0..n { v[i] = w[i] / top.max(1.0e-9) }
    }
    top
}

impl Hall {
    /// Czy ten reaktor w ogole wymienia kasety suwnica.
    pub fn suits(k: &Spec) -> bool {
        k.refuels() && k.gas.is_none() && !k.heavy
    }
    /// Hala z paliwem z poprzednich postojow. Reaktory z kulami i rurami maja wlasne maszyny, wiec hali nie dostaja.
    pub fn on(p: &Plant, site: Site) -> Option<Hall> {
        let k = p.spec;
        if !Hall::suits(&k) { return None }
        let online = p.online();
        let parts: &[Part] = if online { &[] } else if k.ship { &[Hatch, Head, Guides] } else if k.primary.is_some() { &[Shield, Head, Guides] } else if k.open { &[] } else if k.turbine { &[Shield, Head, Dryer, Separator] } else { &[Head] };
        let mut racks = [None; MOST];
        // Ostatnie trzy postoje: najstarsze kasety sa juz chlodne.
        for (n, years) in [(5, 6.5), (6, 6.5), (8, 5.0), (9, 5.0), (11, 1.4), (13, 1.4)] {
            if n >= site.racks.len() { continue }
            racks[n] = Some(Rod { burn: k.span() * (0.93 + 0.01 * n as f64), age: 365.0 * years, broken: false, checked: true });
        }
        let n = p.groups();
        let at = [(site.pool[0] + site.pool[1]) / 2.0, site.rail[2].max(site.rim - 6.0)];
        let mut h = Hall {
            inside: false,
            site,
            parts,
            gone: 0,
            core: vec![true; n],
            held: vec![0.0; n],
            racks,
            truck: Some([true; LOAD]),
            pit: Some(Cask::default()),
            pads: [None; LOTS],
            rows: 0,
            load: None,
            at,
            speed: [0.0; 2],
            sway: [0.0; 2],
            goal: None,
            then: false,
            busy: None,
            flood: if parts.is_empty() { 1.0 } else { 0.0 },
            roll: [1.0; 2],
            pool: Pile { power: REST, ..Default::default() },
            heart: Pile { power: REST, ..Default::default() },
            boron: 0.0,
            accidents: 0,
            live: false,
            harm: 0.0,
            dose: 2.0,
            days: 0.0,
            changed: 0,
            span: k.span(),
            rich: strong(&k),
            online,
            news: vec![],
        };
        h.pool.k = h.reach();
        Some(h)
    }

    pub fn part(&self) -> Option<Part> {
        self.parts.get(self.gone).copied()
    }
    /// Czy paliwo w rdzeniu jest odsloniete i pod woda.
    pub fn open(&self) -> bool {
        self.gone == self.parts.len() && self.flood > 0.99 && !matches!(self.load, Some(Load::Part(_)))
    }
    /// Czesci, ktora wlasnie wisi, nie ma w szybie ani na jej miejscu.
    fn hung(&self) -> Option<usize> {
        match self.load { Some(Load::Part(n)) => Some(n), _ => None }
    }
    pub fn resting(&self, n: usize) -> bool {
        n < self.gone && self.hung() != Some(n)
    }
    pub fn gaps(&self) -> usize {
        self.core.iter().filter(|c| !**c).count()
    }
    /// Czy zostala jeszcze swieza kaseta do wlozenia.
    pub fn spare(&self) -> bool {
        self.truck.is_some() || self.racks.iter().flatten().any(|r| r.fresh() && !r.broken)
    }
    pub fn stored(&self) -> usize {
        self.racks.iter().flatten().count()
    }
    pub fn casks(&self) -> usize {
        self.pads.iter().flatten().count() + self.rows * self.lots()
    }
    pub fn span(&self) -> f64 {
        self.span
    }

    /// Ile kaset miesci basen i ile pojemnikow plac.
    pub fn room(&self) -> usize {
        self.site.racks.len()
    }
    pub fn lots(&self) -> usize {
        self.site.pads.len()
    }
    /// Wysokosc czesci i polowa szerokosci.
    pub fn tall(&self, n: usize) -> f32 {
        match self.parts[n] { Shield | Hatch => 1.2, Head => self.site.cap, Dryer => 2.4, Separator => 3.0, Guides => 4.6 }
    }
    pub fn half(&self, n: usize) -> f32 {
        self.site.half + match self.parts[n] { Shield => 0.4, Head => -0.2, _ => -1.0 }
    }
    /// Dno, na ktorym czesc stoi w reaktorze, i miejsce, gdzie sie ja odklada: srodek i dno.
    pub fn seat(&self, n: usize) -> f32 {
        let q = &self.site;
        match self.parts[n] {
            Shield | Hatch => q.rim + 0.6,
            Head => q.flange,
            Dryer => q.flange + 2.7,
            _ => q.core[0] - 0.5,
        }
    }
    pub fn tray(&self, n: usize) -> V2 {
        let q = &self.site;
        match self.parts[n] {
            Shield | Hatch => [q.trays[0], q.rim],
            Head => [q.trays[0], q.rim - if n > 0 { self.tall(n - 1) } else { 0.0 }],
            // Separator zdejmuje sie po osuszaczu, wiec staje na nim.
            Separator => [q.trays[1], q.flange - self.tall(n - 1)],
            _ => [q.trays[1], q.flange],
        }
    }
    /// Polozenie haka, gdy to, co tam stoi, dotyka dna.
    pub fn place(&self, s: Spot) -> V2 {
        let q = &self.site;
        match s {
            Spot::Stack => {
                let n = self.hung().unwrap_or(self.gone).min(self.parts.len().saturating_sub(1));
                [q.well, if self.parts.is_empty() { q.flange } else { self.seat(n) - self.tall(n) }]
            }
            Spot::Rest(n) => { let t = self.tray(n); [t[0], t[1] - self.tall(n)] }
            Spot::Core(n) => [q.slot[0] + n as f32 * q.slot[1], q.core[0]],
            Spot::Rack(n) => [q.racks[n], q.floor - LONG],
            Spot::Truck(n) => [q.truck[0] + (n as f32 - 1.5) * q.cell, q.truck[1] - LONG],
            Spot::Cell(n) => [q.pit + (n as f32 - 1.5) * q.cell, q.floor - 0.5 - LONG],
            Spot::Pit => [q.pit, q.floor - CASK],
            Spot::Pad(n) => [q.pads[n], q.yard - CASK],
        }
    }
    /// Wszystkie miejsca, na ktore mozna wskazac z tym, co teraz wisi na haku.
    pub fn spots(&self) -> Vec<Spot> {
        let mut v = vec![];
        match self.load {
            Some(Load::Part(n)) => v.extend([Spot::Stack, Spot::Rest(n)]),
            Some(Load::Cask(_)) => { v.push(Spot::Pit); v.extend((0..self.lots()).filter(|&n| self.pads[n].is_none()).map(Spot::Pad)) }
            Some(Load::Fuel(_)) => {
                if self.open() { v.extend((0..self.core.len()).filter(|&n| !self.core[n]).map(Spot::Core)) }
                v.extend((0..self.room()).filter(|&n| self.racks[n].is_none()).map(Spot::Rack));
                if let Some(c) = &self.pit { v.extend((0..CELLS).filter(|&n| c.rods[n].is_none()).map(Spot::Cell)) }
            }
            None => {
                if self.part().is_some() { v.push(Spot::Stack) }
                if self.gone > 0 { v.push(Spot::Rest(self.gone - 1)) }
                if self.open() { v.extend((0..self.core.len()).filter(|&n| self.core[n]).map(Spot::Core)) }
                v.extend((0..self.room()).filter(|&n| self.racks[n].is_some()).map(Spot::Rack));
                if let Some(t) = self.truck { v.extend((0..LOAD).filter(|&n| t[n]).map(Spot::Truck)) }
                if let Some(c) = &self.pit {
                    v.extend((0..CELLS).filter(|&n| c.rods[n].is_some()).map(Spot::Cell));
                    if c.count() > 0 { v.push(Spot::Pit) }
                }
            }
        }
        v
    }
    /// Obrys miejsca: lewo, gora, prawo, dol.
    pub fn bounds(&self, s: Spot) -> [f32; 4] {
        let [x, y] = self.place(s);
        let q = &self.site;
        let (half, tall) = match s {
            Spot::Stack => { let n = self.hung().unwrap_or(self.gone).min(self.parts.len() - 1); (self.half(n), self.tall(n)) }
            Spot::Rest(n) => (self.half(n), self.tall(n)),
            Spot::Core(_) => (q.slot[1].abs() / 2.0, LONG),
            Spot::Rack(_) => (q.pitch / 2.0, LONG),
            Spot::Truck(_) | Spot::Cell(_) => (q.cell / 2.0, LONG),
            Spot::Pit | Spot::Pad(_) => (q.cask, CASK),
        };
        [x - half, y, x + half, y + tall]
    }

    /// Wysokosc najwyzszej przeszkody w pasie od `a` do `b`.
    fn ground(&self, a: f32, b: f32) -> f32 {
        let q = &self.site;
        let mut top = q.floor;
        let mut block = |x0: f32, x1: f32, y: f32| if b > x0 && a < x1 { top = top.min(y) };
        for w in &q.blocks { block(w[0], w[1], w[2]) }
        block(q.gate[0], q.gate[1], if self.open() { q.sill } else { q.rim });
        // Odlozone czesci stoja w glebi, wiec z ladunkow przeszkadzaja tylko takim samym: suche suchym, a mokre mokrym.
        let same = |n: usize| match self.load { None => true, Some(Load::Part(h)) => self.parts[h].wet() == self.parts[n].wet(), _ => false };
        for n in (0..self.gone).filter(|&n| self.resting(n) && same(n)) { let (t, h) = (self.tray(n), self.half(n)); block(t[0] - h, t[0] + h, t[1] - self.tall(n)) }
        block(q.cavity[0], q.cavity[1], q.flange);
        let left = (self.gone..self.parts.len()).find(|&n| self.hung() != Some(n));
        block(q.well - q.half - 0.6, q.well + q.half + 0.6, left.map_or(q.flange, |n| (self.seat(n) - self.tall(n)).min(q.flange)));
        let (first, last) = (q.racks[0], q.racks[q.racks.len() - 1]);
        block(first.min(last) - q.pitch, first.max(last) + q.pitch, q.floor - LONG - 0.2);
        if self.pit.is_some() { block(q.pit - q.cask - 0.1, q.pit + q.cask + 0.1, q.floor - CASK) }
        if self.truck.is_some() { block(q.truck[0] - q.cask - 0.1, q.truck[0] + q.cask + 0.1, q.truck[1] - LONG - 0.6) }
        for (x, _) in q.pads.iter().zip(&self.pads).filter(|p| p.1.is_some()) { block(x - q.cask, x + q.cask, q.yard - CASK) }
        top
    }
    fn hanging(&self) -> (f32, f32) {
        match self.load {
            None => (0.4, 0.3),
            Some(Load::Fuel(_)) => (self.site.rod, LONG),
            Some(Load::Part(n)) => (self.half(n), self.tall(n)),
            Some(Load::Cask(_)) => (self.site.cask, CASK),
        }
    }
    /// Najwyzej, dokad wolno podniesc hak z tym ladunkiem.
    fn ceiling(&self) -> f32 {
        match self.load {
            Some(Load::Fuel(r)) if !r.fresh() && !self.site.tube => self.site.water + SHIELD,
            Some(Load::Part(n)) if self.parts[n].wet() => self.site.water + 0.5,
            _ => self.site.rail[2],
        }
    }
    /// Dokad siega suwnica: ciezarow nie nosi sie nad paliwem.
    fn range(&self) -> V2 {
        let q = &self.site;
        let span = |a: f32, b: f32| [a.min(b), a.max(b)];
        match self.load {
            Some(Load::Part(_)) => span(q.trays[0], q.well),
            Some(Load::Cask(_)) => span(q.pit, if q.side > 0.0 { q.rail[1] } else { q.rail[0] }),
            _ => [q.rail[0], q.rail[1]],
        }
    }

    /// Wysyla hak w miejsce albo w punkt. Drugi raz to samo miejsce znaczy: chwyc albo pusc.
    pub fn aim(&mut self, spot: Option<Spot>, at: [f32; 2]) {
        if self.busy.is_some() { return }
        if spot.is_some() && self.goal.is_some_and(|g| g.0 == spot) { return self.press() }
        let r = self.range();
        let to = spot.map_or([at[0].clamp(r[0], r[1]), at[1]], |s| self.place(s));
        // Napromieniowana kaseta musi miec droge pod woda.
        let (half, tall) = self.hanging();
        let (a, b) = (to[0].min(self.at[0]) - half, to[0].max(self.at[0]) + half);
        if self.ceiling() > self.site.rail[2] && self.ground(a, b) - 0.2 - tall < self.ceiling() {
            return self.news.push(News::Refused("Droga nad posadzką albo zamkniętą bramą. Napromieniowane paliwo musi zostać głęboko pod wodą."));
        }
        self.goal = Some((spot, to));
        self.then = false;
    }
    pub fn press(&mut self) {
        if self.busy.is_none() && self.goal.is_some_and(|g| g.0.is_some()) { self.then = !self.then || self.there() }
    }
    fn there(&self) -> bool {
        self.goal.is_some_and(|g| (g.1[0] - self.at[0]).abs() < 0.03 && (g.1[1] - self.at[1]).abs() < 0.05)
    }
    /// Czy hak stoi przy miejscu, z ktorym cos mozna zrobic.
    pub fn ready(&self) -> bool {
        self.there() && self.busy.is_none() && self.goal.is_some_and(|g| g.0.is_some())
    }
    /// Sasiednie miejsce w lewo albo w prawo, dla strzalek.
    pub fn hop(&mut self, side: f32) {
        let x = self.goal.map_or(self.at[0], |g| g.1[0]);
        let next = self.spots().into_iter().filter(|&s| (self.place(s)[0] - x) * side > 0.05).min_by(|&a, &b| (self.place(a)[0] - x).abs().total_cmp(&(self.place(b)[0] - x).abs()));
        if let Some(s) = next { self.aim(Some(s), [0.0; 2]) }
    }

    fn drive(&mut self, dt: f32) {
        let was = self.speed;
        let (half, tall) = self.hanging();
        let heavy = matches!(self.load, Some(Load::Part(_) | Load::Cask(_)));
        let most = if heavy { [7.0, 5.0] } else if self.load.is_some() { [10.0, 7.0] } else { [18.0, 13.0] };
        let (mut want, mut stop) = ([0.0f32; 2], [0.0f32; 2]);
        if let Some((spot, to)) = self.goal.filter(|_| self.busy.is_none()) {
            let far = to[0] - self.at[0];
            let near = far.abs() < 0.02;
            // Najpierw w gore ponad wszystko po drodze, potem w bok, na koncu w dol.
            let (a, b) = (to[0].min(self.at[0]) - half, to[0].max(self.at[0]) + half);
            // Maszyna przeladunkowa jezdzi tylko z kaseta wciagnieta do oslony.
            let safe = if self.site.tube { self.site.rail[2] } else { (self.ground(a, b) - 0.25 - tall).max(self.ceiling()) };
            let y = if near && spot.is_some() { to[1] } else if near { to[1].min(safe) } else { self.at[1].min(safe) };
            let y = y.max(if spot.is_some() && near { self.site.rail[2] } else { self.ceiling() });
            stop = [far, y - self.at[1]];
            if self.at[1] > safe + 0.05 && !near { stop[0] = 0.0 }
        }
        for n in 0..2 {
            // Predkosc, z ktorej da sie jeszcze wyhamowac.
            let push = if heavy { 9.0 } else { 26.0 };
            want[n] = stop[n].signum() * (1.6 * push * stop[n].abs()).sqrt().min(most[n]);
            self.speed[n] += (want[n] - self.speed[n]).clamp(-2.0 * push * dt, 2.0 * push * dt);
            let d = self.speed[n] * dt;
            if d.abs() >= stop[n].abs() { (self.at[n], self.speed[n]) = (self.at[n] + stop[n], 0.0) } else { self.at[n] += d }
        }
        // Liny wychylaja sie przy ruszaniu i hamowaniu. To tylko obraz: miejsce liczy sie bez kolysania.
        let pull = -(self.speed[0] - was[0]) / dt.max(1.0e-4) * 0.010;
        self.sway[1] += ((pull - self.sway[0]) * 16.0 - self.sway[1] * 2.6) * dt;
        self.sway[0] = (self.sway[0] + self.sway[1] * dt).clamp(-0.2, 0.2);
    }

    pub fn step(&mut self, dt: f32, p: &mut Plant) {
        let dt = dt.min(0.05);
        self.drive(dt);
        // Kamera hali biegnie szybciej niz zegar: prawdziwa wymiana trwa kilka tygodni.
        if p.outage {
            self.days += dt as f64 / 12.0;
            self.grow(dt as f64 / 12.0);
        }
        for r in &mut self.roll { *r = (*r + dt / 2.5).min(1.0) }
        if let Some((_, k)) = &mut self.busy {
            *k += dt / 2.2;
            if *k >= 1.0 { self.busy = None; self.finish(p) }
        } else if self.then && self.there() {
            self.then = false;
            self.act(p);
        }
        // Szyb zalewa sie, gdy pokrywa stoi z boku, i oprozna, gdy nad paliwem jest juz wszystko oprocz niej.
        if !self.parts.is_empty() {
            let head = self.parts.iter().position(|&q| q == Head).unwrap_or(0);
            let wet = self.resting(head) && !(self.gone == head + 1 && self.goal.is_some_and(|g| g.0 == Some(Spot::Rest(head))));
            let was = self.flood;
            self.flood = (self.flood + if wet { dt } else { -dt } / 2.5).clamp(0.0, 1.0);
            if was < 1.0 && self.flood == 1.0 { self.news.push(News::Flooded) }
            if was > 0.0 && self.flood == 0.0 { self.news.push(News::Drained) }
        }
        self.neutrons(dt as f64, p);
    }
    /// Starzeje paliwo w basenie i w pojemnikach.
    pub fn grow(&mut self, days: f64) {
        let casks = self.pit.iter_mut().chain(self.pads.iter_mut().flatten()).flat_map(|c| c.rods.iter_mut());
        for r in self.racks.iter_mut().chain(casks).flatten().filter(|r| !r.fresh()) { r.age += days }
        match &mut self.load {
            Some(Load::Fuel(r)) if !r.fresh() => r.age += days,
            Some(Load::Cask(c)) => for r in c.rods.iter_mut().flatten() { r.age += days },
            _ => {}
        }
    }

    fn act(&mut self, p: &mut Plant) {
        let Some((Some(s), _)) = self.goal else { return };
        if !self.spots().contains(&s) { return }
        let why = match (s, self.load) {
            (Spot::Core(n), None) if !p.whole() || !(p.outage || self.online) => { let _ = n; Some("Reaktor musi być wyłączony i otwarty") }
            (Spot::Stack, None) if !p.outage => Some("Najpierw wyłącz i otwórz reaktor"),
            (Spot::Core(_), None) if self.online && (self.gaps() > 0 || p.mixing()) => Some("Maszyna otwiera po jednym kanale. Poczekaj, aż reaktor przyzwyczai się do nowego paliwa."),
            (Spot::Truck(_), None) if self.stored() == self.room() => Some("W basenie nie ma wolnego miejsca na tę kasetę. Najpierw przełóż stare do pojemnika."),
            (Spot::Core(_), None) if self.heart.live() => None,
            (Spot::Rest(_), None) if self.gaps() > 0 => Some("W rdzeniu jest puste miejsce. Najpierw włóż tam kasetę."),
            (Spot::Rest(_), None) if p.rho > crate::plant::MARGIN => Some("Rdzeń ma za dużo świeżego paliwa. Pręty nie utrzymałyby go wyłączonego, więc nie wolno go zamknąć."),
            (Spot::Rest(n), None) if self.parts[n] == Head && self.flood > 0.0 => { self.then = true; return }
            (Spot::Core(_), Some(Load::Fuel(r))) if r.broken => Some("Ta kaseta jest rozszczelniona. Do rdzenia już nie wróci."),
            (Spot::Core(_), Some(Load::Fuel(r))) if !r.checked => Some("Nowa kaseta najpierw staje w basenie. Tam się ją ogląda i mierzy, zanim trafi do rdzenia."),
            (Spot::Cell(_), Some(Load::Fuel(r))) if r.fresh() => Some("Świeże paliwo jest do reaktora, a nie do pojemnika"),
            (Spot::Pit, None) if self.pit.is_some_and(|c| c.heat(self.span) > COOL) => Some("Paliwo w pojemniku jest jeszcze za gorące. Powietrze by go nie ochłodziło: odłóż najmłodszą kasetę do basenu albo poczekaj."),
            _ => None,
        };
        if let Some(t) = why { return self.news.push(News::Refused(t)) }
        // Najpierw sruby albo zamykanie pojemnika.
        match (s, self.load) {
            (Spot::Stack, None) if self.part() == Some(Head) => self.busy = Some(("Odkręcanie śrub", 0.0)),
            (Spot::Pit, None) => self.busy = Some(("Osuszanie i zamykanie", 0.0)),
            (Spot::Stack, Some(Load::Part(n))) if self.parts[n] == Head => self.busy = Some(("Dokręcanie śrub", 0.0)),
            _ => self.finish(p),
        }
    }
    fn finish(&mut self, p: &mut Plant) {
        let Some((Some(s), _)) = self.goal else { return };
        let was = self.load;
        match (s, self.load.take()) {
            (Spot::Stack, None) => { self.load = Some(Load::Part(self.gone)); self.gone += 1 }
            (Spot::Rest(n), None) => self.load = Some(Load::Part(n)),
            (Spot::Core(n), None) => {
                let burn = p.oldest(n);
                (self.core[n], self.held[n]) = (false, burn);
                self.load = Some(Load::Fuel(Rod { burn, age: 0.05 + self.days, broken: false, checked: true }));
            }
            (Spot::Rack(n), None) => self.load = self.racks[n].take().map(Load::Fuel),
            (Spot::Cell(n), None) => self.load = self.pit.as_mut().and_then(|c| c.rods[n].take()).map(Load::Fuel),
            (Spot::Truck(n), None) => {
                if let Some(t) = &mut self.truck { t[n] = false }
                self.load = Some(Load::Fuel(Rod::NEW));
                if self.truck == Some([false; LOAD]) { self.truck = None }
            }
            (Spot::Pit, None) => self.load = self.pit.take().map(Load::Cask),
            (Spot::Stack, Some(Load::Part(_))) => self.gone -= 1,
            (Spot::Rest(_), Some(Load::Part(_))) => {}
            (Spot::Core(n), Some(Load::Fuel(r))) => {
                self.core[n] = true;
                if r.burn + 1.0 < self.held[n] { self.changed += 1 }
                p.insert(n, self.held[n], r.burn);
            }
            (Spot::Rack(n), Some(Load::Fuel(r))) => self.racks[n] = Some(Rod { checked: true, ..r }),
            (Spot::Cell(n), Some(Load::Fuel(r))) => if let Some(c) = &mut self.pit { c.rods[n] = Some(r) },
            (Spot::Pit, Some(Load::Cask(c))) => self.pit = Some(c),
            (Spot::Pad(n), Some(Load::Cask(c))) => {
                self.pads[n] = Some(c);
                if self.casks() == (self.rows + 1) * self.lots() { self.pads = [None; LOTS]; self.rows += 1 }
                if self.pit.is_none() { self.pit = Some(Cask::default()); self.roll[0] = 0.0 }
            }
            (_, x) => self.load = x,
        }
        self.goal = None;
        self.news.push(if was.is_none() { News::Took } else { News::Put });
    }

    /// Ciezarowka z kolejnymi swiezymi kasetami.
    pub fn order(&mut self) -> bool {
        if self.truck.is_some() { return false }
        self.truck = Some([true; LOAD]);
        self.roll[1] = 0.0;
        self.news.push(News::Arrived);
        true
    }
    pub fn dose_boron(&mut self) {
        self.boron = 1.0;
    }

    fn reach(&self) -> f64 {
        self.raw() * (1.0 - (1.0 - DOSED) * self.boron)
    }
    /// Mnozenie neutronow w calym basenie razem z kaseta na haku, bez boru wlanego do wody.
    pub fn raw(&self) -> f64 {
        let m = |r: &Rod| self.rich * (1.0 - 0.2 * (r.burn / self.span).min(1.3));
        let mut list: Vec<(f32, f32, f64, bool)> = vec![];
        let q = &self.site;
        for (n, r) in self.racks.iter().enumerate() {
            if let Some((r, x)) = r.as_ref().zip(q.racks.get(n).and_then(|&x| q.logical(x))) { list.push((x, 1.0, m(r), n < SAFE)) }
        }
        if let Some(c) = &self.pit {
            for (n, r) in c.rods.iter().enumerate() {
                if let Some(r) = r { list.push((PIT + (n as f32 - 1.5) * CELL, 1.0, m(r), true)) }
            }
        }
        if let Some(Load::Fuel(r)) = &self.load {
            let part = 1.0 - ((q.floor - LONG - self.at[1]).abs() / LONG).min(1.0);
            if let Some(x) = q.logical(self.at[0]).filter(|_| part > 0.0) {
                let lined = x < RACK + 0.3 + SAFE as f32 * WIDE || x > PIT - 1.8;
                list.push((x, part, m(r), lined));
            }
        }
        multiply(&list)
    }

    fn neutrons(&mut self, dt: f64, p: &Plant) {
        self.boron = (self.boron - if (self.pool.k < LIMIT || self.raw() < HOLD) && !self.live { dt / 40.0 } else { 0.0 }).max(0.0);
        self.pool.k = self.reach();
        self.pool.step(dt);
        // Rdzen pracujacego reaktora liczy model elektrowni; tu wazny jest tylko otwarty.
        self.heart.k = if p.outage { (1.0 / (1.0 - p.rho.min(0.5))) * (1.0 - (1.0 - DOSED) * self.boron) } else { 0.0 };
        self.heart.step(dt);
        let hot = self.pool.live() || self.heart.live();
        if hot && !self.live && self.pool.power.max(self.heart.power) > 0.3 {
            self.live = true;
            self.accidents += 1;
            self.news.push(News::Flash);
        }
        if self.live && !hot {
            (self.live, self.harm) = (false, 0.0);
            self.news.push(News::Calm);
        }
        // Dlugie wrzenie rozszczelnia swieze kasety, bo to w nich idzie reakcja.
        if self.live { self.harm += self.pool.power * dt }
        if self.harm > 6.0 {
            let mut broke = false;
            let fuel = self.load.iter_mut().filter_map(|l| if let Load::Fuel(r) = l { Some(r) } else { None });
            for r in self.racks.iter_mut().flatten().chain(fuel).filter(|r| r.burn < 0.4 * self.span && !r.broken) { r.broken = true; broke = true }
            if broke { self.news.push(News::Broke) }
        }
        let leaks = self.racks.iter().flatten().filter(|r| r.broken).count() as f64;
        let goal = 2.0 + 900.0 * self.pool.power.max(self.heart.power).min(40.0) + 120.0 * leaks;
        self.dose += (goal - self.dose) * (dt * if goal > self.dose { 1.5 } else { 0.25 }).min(1.0);
    }
    /// Najwieksze mnozenie poza zwykla praca reaktora.
    pub fn worst(&self) -> f64 {
        self.pool.k.max(self.heart.k)
    }

    /// Kaseta, ktora maszyna RBMK sama wyjela w czasie pracy. Falsz, gdy w basenie nie ma miejsca.
    pub fn stow(&mut self, burn: f64) -> bool {
        let Some(n) = (SAFE..self.room()).chain(0..SAFE).find(|&n| self.racks[n].is_none()) else { return false };
        self.racks[n] = Some(Rod { burn, age: 0.05, broken: false, checked: true });
        true
    }
    /// Czemu reaktora nie da sie jeszcze zamknac.
    pub fn blocked(&self, p: &Plant) -> Option<&'static str> {
        if self.load.is_some() { return Some("Najpierw odłóż to, co wisi na haku") }
        if self.gaps() > 0 { return Some("W rdzeniu jest puste miejsce. Najpierw włóż tam kasetę.") }
        if self.gone > 0 { return Some("Najpierw odstaw na miejsce wszystkie części reaktora") }
        (p.rho > crate::plant::MARGIN).then_some("Rdzeń ma za dużo świeżego paliwa. Pręty nie utrzymałyby go wyłączonego, więc nie wolno go zamknąć.")
    }
    /// Srodek najgoretszej kupki w basenie: tam, gdzie swieze kasety stoja najblizej siebie.
    pub fn hot(&self) -> f32 {
        let q = &self.site;
        let mut list: Vec<(f32, f64)> = q.racks.iter().zip(&self.racks).filter_map(|(x, r)| Some((*x, r.as_ref()?.burn))).collect();
        if let Some(Load::Fuel(r)) = &self.load { if self.at[1] > q.sill { list.push((self.at[0], r.burn)) } }
        let weight = |b: f64| (1.0 - 0.8 * (b / self.span).min(1.0)) as f32;
        let near = |x: f32| list.iter().map(|q| weight(q.1).powi(2) * (-(q.0 - x).abs() / 1.2).exp()).sum::<f32>();
        list.iter().map(|q| q.0).max_by(|a, b| near(*a).total_cmp(&near(*b))).unwrap_or((q.pool[0] + q.pool[1]) / 2.0)
    }
    pub fn closed(&mut self) {
        (self.days, self.changed) = (0.0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Fuel, Plan};

    /// Hala z gotowego projektu, a dla okretu z suchego doku.
    fn hall(f: Fuel) -> (Hall, Plant) {
        let plan = Plan::ready(f);
        let k = plan.check().spec.unwrap();
        let site = crate::refuel::site(&crate::refuel::dock(&plan).unwrap_or(plan), &k).unwrap();
        let mut p = Plant::new(k);
        p.run(20.0);
        let mut h = Hall::on(&p, site).unwrap();
        if !p.online() {
            p.trip(crate::plant::Trip::Manual);
            p.run(60.0);
            assert!(p.open_up());
        }
        h.inside = true;
        (h, p)
    }
    fn go(h: &mut Hall, p: &mut Plant, s: Spot) {
        h.news.clear();
        h.aim(Some(s), [0.0; 2]);
        h.press();
        for _ in 0..3000 {
            h.step(1.0 / 60.0, p);
            if h.news.iter().any(|n| matches!(n, News::Took | News::Put)) { return }
            assert!(!h.news.iter().any(|n| matches!(n, News::Refused(_))), "{s:?}: {:?}", h.news);
        }
        panic!("{s:?}: hak nie dojechal, {:?} {:?}", h.at, h.goal);
    }
    fn wait(h: &mut Hall, p: &mut Plant, secs: f32) {
        for _ in 0..(secs * 60.0) as usize { h.step(1.0 / 60.0, p) }
    }
    const F: f64 = 1.0;
    const B: f64 = 0.83;
    fn row(m: &[f64]) -> f64 {
        multiply(&m.iter().enumerate().filter(|x| *x.1 > 0.0).map(|(n, m)| (n as f32 * STEP, 1.0, *m, false)).collect::<Vec<_>>())
    }

    #[test]
    fn trzy_swieze_obok_siebie_ruszaja() {
        for (name, r) in [("1", vec![F]), ("2", vec![F, F]), ("3", vec![F; 3]), ("4", vec![F; 4]), ("co drugie", vec![F, 0.0, F, 0.0, F, 0.0, F]), ("szachownica", vec![B, F, B, F, B]), ("stare", vec![B; 14]), ("stare i 1", [vec![B; 6], vec![F], vec![B; 7]].concat()), ("stare i 2", [vec![B; 5], vec![F, B, F], vec![B; 6]].concat())] {
            println!("{name}: {:.3}", row(&r));
        }
        assert!(row(&[F, F]) < LIMIT && row(&[F; 3]) > 1.0);
        assert!(row(&[F, 0.0, F, 0.0, F, 0.0, F]) < LIMIT);
        assert!(row(&[B; 14]) < 0.96);
        // Plyty boru trzymaja nawet pelny rzad swiezych.
        assert!(multiply(&(0..8).map(|n| (n as f32 * WIDE, 1.0, F, true)).collect::<Vec<_>>()) < LIMIT);
    }

    /// Caly postoj: rozebranie, wymiana czterech kaset, zlozenie.
    #[test]
    fn caly_postoj() {
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Sub] {
            let (mut h, mut p) = hall(f);
            let (k, last) = (p.spec, h.room() - 1);
            let old = p.left();
            // Swieze najpierw do basenu, z odstepami.
            for (a, b) in [(0, 0), (1, 1), (2, 3), (3, last)] {
                go(&mut h, &mut p, Spot::Truck(a));
                go(&mut h, &mut p, Spot::Rack(b));
                println!("{} swieza {b}: k {:.3}", k.name, h.pool.k);
            }
            assert!(h.truck.is_none() && h.order());
            for n in 0..h.parts.len() {
                go(&mut h, &mut p, Spot::Stack);
                go(&mut h, &mut p, Spot::Rest(n));
            }
            wait(&mut h, &mut p, 3.0);
            assert!(h.open(), "{} {}", h.gone, h.flood);
            let mut order: Vec<usize> = (0..h.core.len()).collect();
            order.sort_by(|a, b| p.oldest(*b).total_cmp(&p.oldest(*a)));
            for (c, from) in order.into_iter().zip([0, 1, 3, last]) {
                go(&mut h, &mut p, Spot::Core(c));
                let free = [7, 10, 4, 3, 1].into_iter().find(|&n| h.racks[n].is_none()).unwrap();
                go(&mut h, &mut p, Spot::Rack(free));
                go(&mut h, &mut p, Spot::Rack(from));
                go(&mut h, &mut p, Spot::Core(c));
                println!("{} rdzen {c}: rho {:.4}, basen {:.3}", k.name, p.rho, h.pool.k);
            }
            assert!(h.changed == 4 && h.accidents == 0 && p.left() > old - 1.0, "{} {} {old} -> {}", h.changed, h.accidents, p.left());
            for n in (0..h.parts.len()).rev() {
                go(&mut h, &mut p, Spot::Rest(n));
                go(&mut h, &mut p, Spot::Stack);
            }
            assert_eq!(h.blocked(&p), None);
            println!("{}: {:.1} doby, {:.0} -> {:.0} dni", k.name, h.days, old, p.left());
            p.close_up();
            assert!(p.starting && p.rho < 0.0);
        }
    }

    #[test]
    fn wypadek_krytyczny_i_ratunek() {
        for save in [false, true] {
            let (mut h, mut p) = hall(Fuel::Bwr);
            h.racks = [None; MOST];
            for (a, b) in [(0, 6), (1, 7)] {
                go(&mut h, &mut p, Spot::Truck(a));
                go(&mut h, &mut p, Spot::Rack(b));
            }
            wait(&mut h, &mut p, 5.0);
            assert!(h.accidents == 0 && h.pool.k < LIMIT, "{}", h.pool.k);
            go(&mut h, &mut p, Spot::Truck(2));
            h.aim(Some(Spot::Rack(8)), [0.0; 2]);
            let mut t = 0.0;
            while h.accidents == 0 && t < 60.0 { h.step(1.0 / 60.0, &mut p); t += 1.0 / 60.0 }
            println!("blysk po {t:.1} s od ruszenia, k {:.3}", h.pool.k);
            assert!(h.accidents == 1);
            // Nikt nic nie robi: reakcja trwa jako jeden wypadek.
            let mut seen = vec![];
            for _ in 0..8 { wait(&mut h, &mut p, 1.0); seen.push((h.pool.power * 100.0).round() / 100.0) }
            println!("moc co sekunde {seen:?}, cieplo {:.1}", h.pool.heat);
            assert!(h.live && h.accidents == 1);
            let top = h.dose;
            if save { h.dose_boron() } else { { let q = [h.at[0], h.site.rail[2]]; h.aim(None, q) } }
            wait(&mut h, &mut p, 12.0);
            println!("dawka {top:.0} -> {:.0}, moc {:.5}, k {:.3}, {:?}", h.dose, h.pool.power, h.pool.k, h.news);
            assert!(!h.live && h.news.contains(&News::Calm));
        }
    }

    #[test]
    fn pojemnik_tylko_z_chlodnym_paliwem() {
        let (mut h, mut p) = hall(Fuel::Bwr);
        go(&mut h, &mut p, Spot::Rack(11));
        go(&mut h, &mut p, Spot::Cell(0));
        for (n, r) in [5, 6, 8].into_iter().enumerate() {
            go(&mut h, &mut p, Spot::Rack(r));
            go(&mut h, &mut p, Spot::Cell(n + 1));
        }
        println!("z mloda kaseta: {:.1} kW/t", h.pit.unwrap().heat(h.span));
        let hot = Rod { burn: h.span, age: 60.0, broken: false, checked: true };
        h.pit.as_mut().unwrap().rods[0] = Some(hot);
        h.aim(Some(Spot::Pit), [0.0; 2]);
        h.press();
        wait(&mut h, &mut p, 6.0);
        assert!(h.load.is_none() && h.news.iter().any(|n| matches!(n, News::Refused(_))));
        h.pit.as_mut().unwrap().rods[0] = h.racks[9].take();
        go(&mut h, &mut p, Spot::Pit);
        go(&mut h, &mut p, Spot::Pad(0));
        assert!(h.casks() == 1 && h.pit == Some(Cask::default()));
    }

    #[test]
    fn napromieniowane_zostaje_pod_woda() {
        let (mut h, mut p) = hall(Fuel::Bwr);
        go(&mut h, &mut p, Spot::Rack(5));
        let q = h.site.clone();
        h.aim(None, [q.truck[0], q.rail[2]]);
        assert!(matches!(h.news.last(), Some(News::Refused(_))));
        h.aim(None, [q.racks[6], q.rail[2]]);
        wait(&mut h, &mut p, 6.0);
        assert!(h.at[1] >= h.site.water + SHIELD - 0.01, "{:?}", h.at);
    }

    /// RBMK wymienia bez zatrzymania, a moc nie skacze.
    #[test]
    fn rbmk_z_suwnicy() {
        let (mut h, mut p) = hall(Fuel::Rbmk);
        go(&mut h, &mut p, Spot::Truck(0));
        go(&mut h, &mut p, Spot::Rack(3));
        go(&mut h, &mut p, Spot::Core(4));
        go(&mut h, &mut p, Spot::Rack(4));
        go(&mut h, &mut p, Spot::Rack(3));
        go(&mut h, &mut p, Spot::Core(4));
        assert!(p.mixing());
        let mut top = 0.0f64;
        for _ in 0..40 { p.run(50.0); top = top.max(p.power()) }
        println!("najwyzej {top:.0} MW, {:?}", p.events);
        assert!(!p.mixing() && p.scram.is_none() && top < 1.06 * p.spec.rated);
    }
}
