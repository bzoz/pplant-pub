//! Dyzur: doba zmiennego zapotrzebowania, jedna ukryta usterka i ocena na koncu.

use crate::plant::{Break, Circle, Plant, Source, Spec};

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

/// Dwa bloki: naprawa trwa tyle [s] i liczy sie tylko wtedy, gdy moc cieplna bloku jest ponizej tej czesci pelnej.
pub const MEND: f64 = 4.0 * 3600.0;
pub const CALM: f64 = 0.15;
/// Blok, ktory ma zejsc, jest dobrze widoczny, wiec niedobor w duzym miescie kosztuje wiecej za kazdy procent.
const DEAR: f64 = 8.0;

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
    /// Tylko po naglej awarii.
    Diesel,
    Injection,
    /// Tylko wtedy, gdy stanela jedna pompa.
    Pump,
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
            Place::Diesel => "Generator diesla",
            Place::Injection => "Pompy wtrysku",
            Place::Pump => "Zepsuta pompa",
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

/// Nagla awaria: od niej miasto dostaje prad skads indziej, a liczy sie tylko rdzen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mishap {
    /// Znika siec, a diesel nie rusza.
    Grid,
    /// Peka rura, a glowny wtrysk nie rusza.
    Rupture,
    /// BWR: staja pompy zasilajace i glowny wtrysk.
    Water,
}

/// Tyle trwa nagla awaria [s]. Potem jest siec i pomoc z zewnatrz.
pub const CRISIS: f64 = 4.0 * 3600.0;
/// Tyle minut rdzen moze byc odsloniety bez straty punktow: po pekniecu rury inaczej sie nie da.
const DRY: f64 = 10.0;
/// Taka czesc lotnych produktow rozpadu poza elektrownia to juz skazenie.
const FOUL: f64 = 1.0e-4;

impl Mishap {
    /// Co moze sie stac w tym reaktorze. W HTR i CANDU nic, bo tam awarie wygladaja calkiem inaczej.
    pub fn list(k: &Spec) -> &'static [Mishap] {
        if k.gas.is_some() || k.heavy || k.ship { &[] } else if k.primary.is_some() { &[Mishap::Grid, Mishap::Rupture] } else { &[Mishap::Grid, Mishap::Rupture, Mishap::Water] }
    }
    /// Co ekipa moze naprawic.
    pub fn cure(self) -> Place {
        if self == Mishap::Grid { Place::Diesel } else { Place::Injection }
    }
    fn strike(self, p: &mut Plant) {
        match self {
            Mishap::Grid => {
                for u in p.backup.units.iter_mut().filter(|u| u.kind == Source::Diesel) { u.left = 0.0 }
                p.blackout();
            }
            Mishap::Rupture => {
                p.hole = Some(if p.spec.primary.is_some() { Break::Loop(0.01) } else { Break::Water(0.05 * p.spec.rated / 3926.0) });
                p.backup.dead[0] = true;
                p.events.push((p.time, "Pęka rura, a wtrysk nie rusza"));
            }
            Mishap::Water => {
                p.backup.dead = [true; 2];
                p.events.push((p.time, "Stają pompy zasilające, a wtrysk nie rusza"));
            }
        }
    }
    fn mend(self, p: &mut Plant) {
        match self {
            Mishap::Grid => for u in p.backup.units.iter_mut().filter(|u| u.kind == Source::Diesel) { u.left = 1.0 },
            _ => (p.backup.dead[0], p.injection_ok) = (false, true),
        }
        p.events.push((p.time, if self == Mishap::Grid { "Ekipa uruchomiła diesla" } else { "Ekipa naprawiła wtrysk" }));
    }
    pub fn truth(self) -> &'static str {
        match self {
            Mishap::Grid => "Zniknęła sieć, a generator diesla nie ruszył. Bez prądu nie działała żadna duża pompa.",
            Mishap::Rupture => "Pękła rura i woda uciekała do obudowy, a pompy głównego wtrysku nie ruszyły.",
            Mishap::Water => "Stanęły pompy zasilające, a pompy głównego wtrysku nie ruszyły. Woda w reaktorze wrzała, a nowej nie było.",
        }
    }
}

/// Przebieg naglej awarii.
#[derive(Clone, Debug)]
pub struct Crisis {
    pub kind: Mishap,
    pub at: f64,
    /// Awaria juz trwa.
    pub on: bool,
    /// Gra jeszcze o niej nie powiedziala.
    pub alarm: bool,
    pub fixed: Option<f64>,
    /// Ile sekund rdzen wystawal z wody.
    pub bare: f64,
    /// Skazenie poza elektrownia.
    out: f64,
    /// Kto dolewal wode: wozy, zbiornik z azotem, drugi wtrysk. I czy gracz otworzyl zawory.
    helped: [bool; 3],
    blown: bool,
}

/// Co gra ma powiedziec o zepsutej pompie.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum News {
    Broke,
    Stopped,
    Mended,
}
/// Tyle punktow kosztuje blok, ktory stanal przez jedna pompe. Tyle sekund potem konczy sie dyzur: rozruch jest dlugi,
/// a miasto i tak kupilo juz prad gdzie indziej.
const HALTED: f64 = 30.0;
pub const AFTER: f64 = 3600.0;

/// Staje jedna pompa. Miasto dalej chce pradu, wiec liczy sie to, na ile starczaja pozostale.
#[derive(Clone, Debug)]
pub struct Stall {
    pub of: Circle,
    /// Los: ktora pompa tego obiegu.
    which: f64,
    pub at: f64,
    /// Numer zepsutej pompy, gdy juz stanela.
    pub number: Option<usize>,
    /// Czego gra jeszcze nie powiedziala.
    pub news: Option<News>,
    pub fixed: Option<f64>,
    /// Kiedy reaktor wylaczyl sie, bo tej pompy brakowalo.
    pub stopped: Option<f64>,
}

/// Za co odjeto punkty: opis, wartosc i ile.
pub type Line = (&'static str, String, f64);

/// Drugi blok tego samego miasta. Bloki maja numery 0 i 1.
#[derive(Clone)]
pub struct Pair {
    /// Blok na ekranie, chory blok i ten, do ktorego pojechala ekipa.
    pub here: usize,
    pub sick: usize,
    pub sent: usize,
    /// Prad bloku, ktorego nie ma na ekranie [MW].
    pub rest: f64,
    /// Kiedy ekipa znalazla usterke i ile sekund naprawy zostalo.
    pub mend: Option<(f64, f64)>,
    /// Blok zszedl z mocy i naprawa trwa.
    pub calm: bool,
}

#[derive(Clone)]
pub struct Shift {
    /// Brak, gdy miasto ma jeden blok.
    pub pair: Option<Pair>,
    /// Jakiej czesci pradu chce miasto o kazdej godzinie.
    pub load: Vec<f64>,
    /// O ile prawdziwe miasto rozni sie od tej prognozy o kazdej godzinie. Puste: wcale.
    pub swerve: Vec<f64>,
    /// Prad przy pelnej mocy [MW].
    pub full: f64,
    pub fault: Place,
    /// Nagla awaria zamiast ukrytej usterki.
    pub crisis: Option<Crisis>,
    /// Awaria jednej pompy zamiast ukrytej usterki.
    pub stall: Option<Stall>,
    /// Dokad mozna wyslac ekipe.
    pub list: [Place; 5],
    luck: f64,
    pub from: f64,
    /// Cwiczenia z samouczka: bez oceny i bez konca. Po naprawie przychodzi druga usterka.
    drill: bool,
    then: Option<(Place, f64)>,
    /// Druga usterka tej samej doby: gdzie, od kiedy i kiedy ja naprawiono. Tylko w Dobie na probe.
    pub also: Option<(Place, f64, Option<f64>)>,
    pub fixed: Option<f64>,
    /// Ekipa w drodze: dokad i kiedy skonczy.
    pub team: Option<(Place, f64)>,
    pub wrong: usize,
    /// Prad w MWh: potrzebny, brakujacy i nadmiarowy.
    pub need: f64,
    pub short: f64,
    pub over: f64,
    pub scrams: usize,
    down: [bool; 2],
    bare: [bool; 2],
    pub trace: Vec<f32>,
    /// Program ruszyl sterami albo wezwal ekipe, wiec to juz jego wynik.
    pub piloted: bool,
    /// Reaktor zniszczony: ile sekund przed ekranem juz na to patrzymy.
    pub wreck: Option<f32>,
    pub done: bool,
}

/// Bez znalezienia usterki nie da sie zaliczyc dyzuru, chocby pradu nie zabraklo.
const MISSED: f64 = 45.0;
/// Prozne wyprawy kosztuja kolejno 10, 35, 60 punktow i tak dalej: jedna pomylke da sie odrobic,
/// a kto jezdzi po kolei wszedzie, traci po dwoch tyle samo co bez znalezienia usterki.
fn waste(n: usize) -> f64 {
    12.5 * (n * n) as f64 - 2.5 * n as f64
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
            pair: None, crisis: None, stall: None, load, swerve: vec![], full, fault: Place::Gauge, list: Place::list(&crate::plant::BWR), luck, from, drill: false, then: None, also: None,
            fixed: None, team: None, wrong: 0,
            need: 0.0, short: 0.0, over: 0.0,
            scrams: 0, down: [false; 2], bare: [false; 2],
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
    /// W co drugim dyzurze zamiast powolnej usterki przychodzi nagla awaria, miedzy pierwsza a szosta godzina.
    pub fn risky(self, seed: u64, k: &Spec) -> Self {
        let s = &mut seed.rotate_left(17);
        let (some, which, when) = (roll(s) < 0.5, roll(s), roll(s));
        let all = Mishap::list(k);
        if !some || all.is_empty() { return self }
        self.struck(all[(which * all.len() as f64) as usize], 3600.0 * (1.0 + 5.0 * when))
    }
    pub fn struck(mut self, kind: Mishap, at: f64) -> Self {
        // Usterki nie bedzie: ekipa wyslana przed awaria niczego nie znajdzie.
        self.from = 2.0 * DAY;
        self.crisis = Some(Crisis { kind, at, on: false, alarm: false, fixed: None, bare: 0.0, out: 0.0, helped: [false; 3], blown: false });
        self
    }
    /// W co drugim dyzurze bez naglej awarii staje jedna pompa. Obieg nie zalezy od tego, ile ma pomp.
    pub fn flaky(self, seed: u64, p: &Plant) -> Self {
        let s = &mut seed.rotate_left(41);
        let (some, of, which, when) = (roll(s) < 0.5, roll(s), roll(s), roll(s));
        let all: Vec<Circle> = [Circle::Feed, Circle::Cool, Circle::Recirc].into_iter().filter(|c| p.pumps.iter().any(|x| x.of == *c && !x.inside)).collect();
        if !some || self.crisis.is_some() || all.is_empty() { return self }
        self.stalled(all[(of * all.len() as f64) as usize], which, 3600.0 * (1.0 + 11.0 * when))
    }
    pub fn stalled(mut self, of: Circle, which: f64, at: f64) -> Self {
        self.from = 2.0 * DAY;
        self.stall = Some(Stall { of, which, at, number: None, news: None, fixed: None, stopped: None });
        self
    }
    /// Miasto ma juz prad skads indziej, wiec braki sie nie licza.
    pub fn excused(&self) -> bool {
        self.raging().is_some() || self.stall.as_ref().is_some_and(|s| s.stopped.is_some())
    }
    /// Pompa, ktora stoi zepsuta.
    pub fn broken(&self) -> Option<&Stall> {
        self.stall.as_ref().filter(|s| s.number.is_some() && s.fixed.is_none())
    }
    fn halt(&mut self, p: &mut Plant) {
        let Some(s) = self.stall.as_mut().filter(|s| s.number.is_none() && p.time >= s.at) else { return };
        let all: Vec<usize> = (0..p.pumps.len()).filter(|&n| p.pumps[n].of == s.of && !p.pumps[n].inside).collect();
        // Psuje sie ta, ktora pracuje. Gdy stoja wszystkie, awaria czeka.
        let busy: Vec<usize> = all.into_iter().filter(|&n| p.running(n)).collect();
        if busy.is_empty() { return }
        let n = busy[(s.which * busy.len() as f64) as usize];
        p.wreck_pump(n);
        (s.number, s.news) = (Some(p.pumps[n].number), Some(News::Broke));
        p.events.push((p.time, "Psuje się pompa"));
    }
    /// Co pokazala awaria pompy.
    pub fn spare(&self) -> Option<&'static str> {
        let s = self.stall.as_ref().filter(|s| s.number.is_some())?;
        Some(if s.stopped.is_some() {
            "Bez tej pompy reaktor się wyłączył. Gdy obok stoi zapasowa, blok pracuje dalej. Czasem wystarcza też szybkie zmniejszenie mocy."
        } else {
            "Reaktor pracował dalej, bo wody nie zabrakło. Pompę dało się naprawić bez wyłączania bloku."
        })
    }
    /// Nagla awaria, ktora juz trwa.
    pub fn raging(&self) -> Option<&Crisis> {
        self.crisis.as_ref().filter(|c| c.on)
    }
    /// Dokad mozna teraz wyslac ekipe.
    pub fn places(&self) -> Vec<Place> {
        if self.raging().is_some() { return vec![Place::Diesel, Place::Injection] }
        self.broken().map(|_| Place::Pump).into_iter().chain(self.list).collect()
    }
    /// Krok naglej awarii.
    fn rage(&mut self, p: &mut Plant, dt: f64) {
        let Some(c) = &mut self.crisis else { return };
        if !c.on {
            if p.time < c.at || self.wreck.is_some() { return }
            (c.on, c.alarm) = (true, true);
            // Kto byl w drodze do zwyklej usterki, wraca.
            self.team = None;
            c.kind.strike(p);
        }
        if p.backup.dead[1] { p.feed_on = false }
        if p.bare() > 0.02 { c.bare += dt }
        c.out = p.dose.out;
        c.blown |= p.blow;
        let spare = p.backup.spare && p.backup.spare_ok && p.injection > 0.0 && c.fixed.is_none();
        for (h, now) in c.helped.iter_mut().zip([p.hosed > 0.0, p.backup.gush > 0.0, spare]) { *h |= now }
        if p.time >= c.at + CRISIS && !self.drill { self.done = true }
    }
    /// Co uratowalo rdzen albo co by pomoglo.
    pub fn lesson(&self) -> Option<&'static str> {
        let c = self.raging()?;
        let grid = c.kind == Mishap::Grid;
        Some(if self.wreck.is_some() {
            match c.kind {
                Mishap::Grid if c.blown && !c.helped[1] => "Otwarte zawory wypuściły wodę, a nie było czym jej szybko zastąpić. Taki ruch pomaga tylko wtedy, gdy masz zbiornik z azotem. Tu trzeba było wysłać ekipę do diesla.",
                Mishap::Grid => "Trzeba było szybko wysłać ekipę do diesla. Przy budowie więcej czasu dają akumulatory albo zbiornik z azotem.",
                _ => "Trzeba było szybko wysłać ekipę do pomp wtrysku. Przy budowie pomaga drugi, niezależny wtrysk.",
            }
        } else if c.helped[2] && !grid {
            "Rdzeń uratował drugi wtrysk, za który zapłacono przy budowie."
        } else if c.helped[0] {
            "Rdzeń uratowała woda z wozów strażackich. Popłynęła, bo w reaktorze było już niskie ciśnienie."
        } else if c.fixed.is_some() && c.helped[1] {
            "Zbiornik z azotem dał czas, a ekipa zdążyła z naprawą."
        } else if c.fixed.is_some() {
            "Rdzeń uratowała szybka naprawa."
        } else {
            "Rdzeń przetrwał, ale zapas już się kończył. Następnym razem wyślij ekipę."
        })
    }
    /// Dyzur w dwoch blokach. Usterka przychodzi wieczorem, zeby bylo co wybierac: miasto chce wtedy duzo, a w nocy malo.
    pub fn twins(seed: u64, full: f64, k: [&Spec; 2]) -> Self {
        let sick = (2.0 * roll(&mut seed.rotate_left(32))) as usize;
        let mut s = Self::new(seed, full).fit(k[sick]);
        s.from = 3600.0 + 0.136 * (s.from - 3.0 * 3600.0);
        s.list = Place::list(k[0]);
        s.pair = Some(Pair { here: 0, sick, sent: 0, rest: 0.0, mend: None, calm: false });
        s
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

    /// Prawdziwe miasto: trzy razy na dobe przez kilka godzin chce wyraznie wiecej albo mniej, niz mowi prognoza.
    pub fn moody(mut self, seed: u64) -> Self {
        let s = &mut seed.rotate_left(29);
        self.swerve = vec![0.0; 25];
        for part in 0..3 {
            // Kazda zmiana ma swoja czesc doby, wiec sie nie znosza. Pierwsze dwie godziny sa zgodne z prognoza.
            let from = 2 + 7 * part + (3.0 * roll(s)) as usize;
            let long = 3 + (2.0 * roll(s)) as usize;
            let size = 0.10 + 0.06 * roll(s);
            let up = roll(s) < 0.5;
            // Wieczorem i po poludniu miasto chce prawie wszystkiego, wiec w gore nie ma juz miejsca.
            let room = (from..from + long).map(|h| 0.98 - self.load[h]).fold(1.0, f64::min);
            let v = if up && room > 0.08 { size.min(room) } else { -size };
            for h in from..from + long { self.swerve[h] = v.max(0.5 - self.load[h]) }
        }
        self
    }
    /// W duzym zleceniu bywaja dwie usterki. Druga przychodzi kilka godzin po pierwszej.
    pub fn doubled(mut self, seed: u64, always: bool, bypass: bool, k: &Spec) -> Self {
        let s = &mut seed.rotate_left(53);
        let (some, which, when) = (roll(s) < 0.5, roll(s), roll(s));
        if self.crisis.is_some() || self.stall.is_some() || !(some || always) { return self }
        let all: Vec<Place> = Place::faults(k).into_iter().filter(|p| *p != self.fault && (bypass || *p != Place::Bypass)).collect();
        if all.is_empty() { return self }
        self.also = Some((all[(which * all.len() as f64) as usize], self.from + 3600.0 * (2.0 + 3.0 * when), None));
        self
    }

    fn along(&self, v: &[f64], t: f64) -> f64 {
        let h = (t / 3600.0).clamp(0.0, 24.0);
        let n = (h as usize).min(23);
        v[n] + (v[n + 1] - v[n]) * (h - n as f64)
    }
    /// Ile pradu miasto mialo chciec po `t` sekundach dyzuru [MW].
    pub fn forecast(&self, t: f64) -> f64 {
        self.full * self.along(&self.load, t)
    }
    /// Ile pradu chce naprawde.
    pub fn demand(&self, t: f64) -> f64 {
        self.forecast(t) + if self.swerve.is_empty() { 0.0 } else { self.full * self.along(&self.swerve, t) }
    }
    /// Godzina na zegarze.
    pub fn clock(t: f64) -> String {
        let m = ((BEGIN + t) / 60.0) as u64 % 1440;
        format!("{:02}:{:02}", m / 60, m % 60)
    }
    /// Ile pradu dostaje miasto, takze z drugiego bloku [MW].
    pub fn given(&self, p: &Plant) -> f64 {
        p.electric + self.pair.as_ref().map_or(0.0, |q| q.rest)
    }
    /// Jakiej czesci pradu teraz brakuje miastu, ponad to, co wyrowna siec.
    pub fn lack(&self, p: &Plant) -> f64 {
        if self.excused() { return 0.0 }
        let d = self.demand(p.time);
        ((d - self.given(p) - SLACK * self.full) / d).clamp(0.0, 1.0)
    }

    pub fn send(&mut self, to: Place, now: f64) {
        // Ekipa, ktora znalazla usterke, czeka z naprawa na postoj bloku.
        if self.team.is_some() || self.done || self.mending().is_some() { return }
        self.team = Some((to, now + CHECK));
        if let Some(q) = &mut self.pair { q.sent = q.here }
    }
    /// Znaleziona, ale jeszcze nienaprawiona usterka: jaka czesc naprawy jest za nami.
    pub fn mending(&self) -> Option<f64> {
        self.pair.as_ref().filter(|_| self.fixed.is_none())?.mend.map(|m| 1.0 - m.1 / MEND)
    }

    /// Krok razem z krokiem modelu.
    pub fn step(&mut self, p: &mut Plant, dt: f64) {
        if self.done { return }
        p.wanted = Some(self.demand(p.time));
        self.asked(p, 0);
        self.rage(p, dt);
        self.halt(p);
        Self::ail(self.fault, p, p.time - self.from, self.fixed.is_some(), dt);
        if let Some((to, from, fixed)) = self.also { Self::ail(to, p, p.time - from, fixed.is_some(), dt) }
        if let Some((to, end)) = self.team {
            if p.time >= end {
                self.team = None;
                if let Some(c) = self.crisis.as_mut().filter(|c| c.on) {
                    if to == c.kind.cure() && c.fixed.is_none() {
                        c.fixed = Some(p.time);
                        c.kind.mend(p);
                    } else { self.miss(p) }
                } else if let Some(s) = self.stall.as_mut().filter(|_| to == Place::Pump) {
                    (s.fixed, s.news) = (Some(p.time), Some(News::Mended));
                    for x in p.pumps.iter_mut().filter(|x| x.dead) { x.dead = false }
                    p.events.push((p.time, "Ekipa naprawiła pompę"));
                } else if to == self.fault && end - CHECK >= self.from && self.fixed.is_none() {
                    self.fixed = Some(p.time);
                    p.events.push((p.time, "Ekipa znalazła usterkę i ją naprawiła"));
                    if let Some((next, wait)) = self.then.take() {
                        (p.drift, p.seep, p.worn) = (0.0, 0.0, 0.0);
                        (self.fault, self.from, self.fixed) = (next, p.time + wait, None);
                    }
                } else if let Some(o) = self.also.as_mut().filter(|o| to == o.0 && end - CHECK >= o.1 && o.2.is_none()) {
                    o.2 = Some(p.time);
                    p.events.push((p.time, "Ekipa znalazła usterkę i ją naprawiła"));
                } else { self.miss(p) }
            }
        }
        self.tell(p, 0);
        self.look(p, 0);
        self.count(p.electric, p.time, dt);
    }
    /// Krok dwoch blokow, raz na jakis czas: bloki w kolejnosci numerow, `dt` od poprzedniego razu.
    pub fn both(&mut self, p: [&mut Plant; 2], dt: f64) {
        if self.done { return }
        let Some(mut q) = self.pair.take() else { return };
        let (now, mw) = (p[0].time, [p[0].electric, p[1].electric]);
        let want = self.demand(now);
        for n in 0..2 {
            // Kazdy blok ma do pokrycia to, czego nie daje drugi.
            p[n].wanted = Some((want - mw[1 - n]).max(0.0));
            self.look(p[n], n);
            if (q.mend.is_none() || self.fixed.is_some()) && self.asked(p[n], n) { q.sent = n }
        }
        // Ekipa pilnuje znalezionej usterki, wiec rosnie ona o polowe wolniej, a w czasie naprawy urzadzenie jest odciete.
        let age = q.mend.map_or(now, |m| (now + m.0) / 2.0) - self.from;
        q.calm = q.mend.is_some() && self.fixed.is_none() && p[q.sick].power() < CALM * p[q.sick].spec.rated;
        Self::ail(self.fault, p[q.sick], age, q.calm || self.fixed.is_some(), dt);
        if let Some((to, end)) = self.team.filter(|t| now >= t.1) {
            self.team = None;
            if q.sent == q.sick && to == self.fault && end - CHECK >= self.from && self.fixed.is_none() {
                q.mend = Some((now, MEND));
                p[q.sick].events.push((now, "Ekipa znalazła usterkę i czeka, aż blok zejdzie z mocy"));
            } else { self.miss(p[q.sent]) }
        }
        if let Some((_, left)) = q.mend.as_mut().filter(|_| q.calm) {
            *left -= dt;
            if *left <= 0.0 {
                self.fixed = Some(now);
                p[q.sick].events.push((now, "Usterka naprawiona, blok może wrócić na pełną moc"));
            }
        }
        q.rest = mw[1 - q.here];
        self.pair = Some(q);
        for n in 0..2 { self.tell(p[n], n) }
        self.count(mw[0] + mw[1], now, dt);
    }
    /// Program w tym bloku wzywa ekipe: czy pojechala.
    fn asked(&mut self, p: &mut Plant, n: usize) -> bool {
        let Some(to) = p.crew.as_mut().and_then(|c| c.ask.take()).filter(|_| self.team.is_none()) else { return false };
        self.send(to, p.time);
        if let Some(q) = &mut self.pair { q.sent = n }
        p.events.push((p.time, "Program wysyła ekipę"));
        true
    }
    /// Co program w tym bloku wie o ekipie. Ekipy, ktora jest w drugim bloku, nie widzi.
    fn tell(&self, p: &mut Plant, n: usize) {
        let here = |at: usize| self.pair.is_none() || at == n;
        let at = match &self.pair {
            Some(q) if self.mending().is_some() => Some(self.fault).filter(|_| here(q.sick)),
            q => self.team.map(|t| t.0).filter(|_| here(q.as_ref().map_or(n, |q| q.sent))),
        };
        p.crew = (!self.quiet()).then(|| crate::pilot::Crew { at, fixed: self.crisis.is_none() && self.stall.is_none() && self.left() == 0, ask: None });
    }
    /// Ile usterek czeka jeszcze na naprawe.
    pub fn left(&self) -> usize {
        if self.crisis.is_some() || self.stall.is_some() { return 0 }
        self.fixed.is_none() as usize + self.also.is_some_and(|o| o.2.is_none()) as usize
    }
    fn miss(&mut self, p: &mut Plant) {
        self.wrong += 1;
        p.events.push((p.time, "Ekipa sprawdziła: tu wszystko działa"));
    }
    /// Usterka w chorym reaktorze: ile sekund juz rosnie i czy jest naprawiona albo wlasnie naprawiana.
    fn ail(fault: Place, p: &mut Plant, age: f64, well: bool, dt: f64) {
        // --- usterka narasta powoli, zeby bylo co zauwazyc ---
        let age = if well { 0.0 } else { age.max(0.0) / 3600.0 };
        match fault {
            // Naprawiony czujnik wraca powoli: na nagly skok automat dolalby zimnej wody i zrobil SCRAM.
            Place::Gauge if well => p.drift = (p.drift - 0.43 * p.spec.level * dt / 900.0).max(0.0),
            // Po przerwanej naprawie wraca tak samo powoli.
            Place::Gauge => p.drift = (p.drift + 0.43 * p.spec.level * dt / 900.0).min(0.43 * p.spec.level * (age / 5.0).min(1.0)),
            Place::Bypass => p.seep = 0.30 * (age / 1.5).min(1.0),
            Place::Tube => p.flaw.tube = 0.4 * (age / 4.0).min(1.0),
            // W CANDU cisnienie moze spasc nizej, zanim automat wylaczy reaktor, wiec przy polowie otwarcia nic by sie nie stalo.
            Place::Spray => p.flaw.spray = (age / if p.spec.heavy { 6.0 } else { 12.0 }).min(1.0),
            Place::Acid => p.flaw.acid = 0.18 * (age / 3.0).min(1.0),
            // Staje calkiem: na sama noc polowa przeplywu wystarcza.
            Place::Blower => p.flaw.blower = (age / 8.0).min(1.0),
            // Po naprawie ekipa dolewa to, co ucieklo.
            Place::Bath if well => p.bath.mass = (p.bath.mass + dt / 3600.0).min(1.0),
            Place::Bath => p.bath.mass = p.bath.mass.min(1.0 - 0.035 * age).max(0.0),
            Place::Helium if well => p.bed.fill = (p.bed.fill + dt / 7200.0).min(1.0),
            Place::Helium => p.bed.fill = p.bed.fill.min(1.0 - 0.04 * age).max(0.0),
            _ => p.worn = 0.75 * (age / 3.0).min(1.0),
        }
    }
    /// Co sie stalo w bloku o tym numerze.
    fn look(&mut self, p: &mut Plant, n: usize) {
        self.piloted |= p.pilot.as_ref().is_some_and(|q| q.moved());
        // Po naglej awarii reaktor ma sie wylaczyc.
        if p.scram.is_some() && !self.down[n] && !self.excused() {
            // Braki sprzed postoju licza sie wobec calej doby, a nie tylko tego, co minelo.
            let rest: f64 = (0..288).map(|k| (k as f64 + 0.5) * EVERY).filter(|t| *t > p.time).map(|t| self.demand(t) * EVERY / 3600.0).sum();
            match self.stall.as_mut().filter(|s| s.number.is_some() && s.fixed.is_none()) {
                Some(s) => {
                    (s.stopped, s.news) = (Some(p.time), Some(News::Stopped));
                    self.need += rest;
                }
                None => self.scrams += 1,
            }
        }
        self.down[n] = p.scram.is_some();
        if p.bare() > 0.02 && !self.bare[n] {
            self.bare[n] = true;
            p.events.push((p.time, "Woda poniżej czubka rdzenia"));
        }
        if self.wreck.is_none() && (p.melted() > 0.0 || p.ruptured || p.exploded || p.shattered) { self.wreck = Some(0.0) }
    }
    /// Rachunek dla miasta: `mw` to prad, ktory teraz dostaje.
    fn count(&mut self, mw: f64, now: f64, dt: f64) {
        let (d, slack, hours) = (self.demand(now), SLACK * self.full, dt / 3600.0);
        if !self.excused() {
            self.need += d * hours;
            self.short += (d - mw - slack).max(0.0) * hours;
            self.over += (mw - d - slack).max(0.0) * hours;
        }
        if now >= self.trace.len() as f64 * EVERY { self.trace.push((mw / self.full) as f32) }
        let end = self.stall.as_ref().and_then(|s| s.stopped).map_or(DAY, |t| t + AFTER);
        if now >= end && !self.drill { self.done = true }
    }
    /// Po zniszczeniu reaktora jest chwila, zeby zobaczyc, co sie stalo.
    pub fn watch(&mut self, dt: f32) {
        if let Some(t) = &mut self.wreck {
            *t += dt;
            if *t > 8.0 && !self.drill { self.done = true }
        }
    }

    /// Ile punktow zabierze nastepna prozna wyprawa. Na cwiczeniach nic nie kosztuje, wiec tam nie ma o czym mowic.
    pub fn stake(&self) -> Option<f64> {
        (self.wrong > 0 && !self.drill && self.fixed.is_none()).then(|| waste(self.wrong + 1) - waste(self.wrong))
    }

    pub fn lines(&self) -> Vec<Line> {
        let part = |v: f64| 100.0 * v / self.need.max(1.0);
        let pct = |v: f64| crate::app::num(part(v), 1) + "%";
        let mut v = vec![
            ("Miastu zabrakło prądu", pct(self.short), (if self.pair.is_some() { DEAR } else { 2.0 } * part(self.short)).min(60.0)),
            ("Prąd, którego nikt nie chciał", pct(self.over), (2.0 * part(self.over)).min(50.0)),
            ("Wyłączenia reaktora (SCRAM)", self.scrams.to_string(), 10.0 * self.scrams as f64),
            ("Ekipa wysłana na próżno", self.wrong.to_string(), waste(self.wrong)),
        ];
        if let Some(c) = self.raging() {
            let min = c.bare / 60.0;
            v.push(("Rdzeń odsłonięty, bez wody", format!("{} min", crate::app::num(min, 0)), (min - DRY).clamp(0.0, 50.0)));
            v.push(("Skażenie poza elektrownią", crate::tr::tr(if c.out > FOUL { "jest" } else { "brak" }).into(), if c.out > FOUL { 30.0 } else { 0.0 }));
            if c.fixed.is_none() { v.push(("Zepsute urządzenie nienaprawione", String::new(), 15.0)) }
        }
        if self.stall.as_ref().is_some_and(|s| s.stopped.is_some()) { v.push(("Blok stanął przez jedną pompę", String::new(), HALTED)) }
        if self.broken().is_some() { v.push(("Zepsute urządzenie nienaprawione", String::new(), 15.0)) }
        if self.left() > 0 { v.push((if self.mending().is_some() { "Usterka nienaprawiona" } else { "Usterka nieznaleziona" }, String::new(), MISSED * self.left() as f64)) }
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
        let after = [0, 1, 2, 3, 4].map(|n| { s.wrong = n; s.score() });
        assert_eq!(after, [100, 90, 55, 0, 0]);
    }
    /// Ekipa jedzie po kolei wszedzie tam, gdzie cos sie psuje, a usterka trwa od poczatku i nie zdazyla zaszkodzic.
    /// Zalicza tylko ten, kto trafi od razu albo za drugim razem.
    #[test]
    fn slepa_runda_nie_zalicza() {
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Pebble] {
            let base = Plan::preset(f).check().plant().unwrap();
            let all = Place::faults(&base.spec);
            for (n, &fault) in all.iter().enumerate() {
                let (mut p, mut s) = (base.clone(), Shift::new(1, base.electric).fit(&base.spec));
                (s.fault, s.from) = (fault, 0.0);
                for &to in &all {
                    assert!(s.stake().is_none_or(|v| v == [35.0, 60.0, 85.0][s.wrong - 1]));
                    s.send(to, p.time);
                    p.time += CHECK;
                    s.step(&mut p, 0.01);
                    if s.fixed.is_some() { break }
                }
                (s.need, s.short, s.over) = (1.0, 0.0, 0.0);
                assert!(s.fixed.is_some() && s.wrong == n);
                assert_eq!(s.score() >= crate::order::PASS, n < 2, "{f:?} {fault:?}: {} pkt", s.score());
            }
        }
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
