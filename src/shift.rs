//! Dyzur: doba zmiennego zapotrzebowania, jedna ukryta usterka i ocena na koncu.

use crate::plant::{Break, Circle, Plant, Source, Spec, Trip, HOT, STREETS};
use crate::heat::Heat;
use crate::storm::Storm;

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
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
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
    /// Tylko tam, gdzie gracz postawil podgrzewacz albo turbine niskoprezna.
    Coil,
    Dryer,
    /// Tylko po naglej awarii.
    Diesel,
    Injection,
    /// Tylko wtedy, gdy stanela jedna pompa.
    Pump,
    /// Tylko w naglej awarii na dyzurze: zawor, ktory odcina peknieta rure, i rozdzielnia, gdy elektrownia nie ma diesla.
    Stop,
    Yard,
    /// Tylko przed burza: zawory, ktore odcinaja pare, gdy turbina straci obciazenie.
    Stopper,
}

impl Place {
    /// Dokad mozna wyslac ekipe w tym reaktorze: piec miejsc, a z nowymi czesciami wiecej.
    pub fn list(k: &Spec) -> Vec<Place> {
        use Place::*;
        let old = if k.gas.is_some() { [Gauge, Feed, Cooling, Helium, Blower] }
            else if k.heavy { [Gauge, Cooling, Tube, Spray, Bath] }
            else if k.primary.is_some_and(|l| l.boron > 0.0) { [Gauge, Cooling, Tube, Spray, Acid] }
            else { [Gauge, Bypass, Cooling, Feed, Relief] };
        old.into_iter().chain(Place::added(k)).collect()
    }
    /// Miejsca przy czesciach, ktorych nie ma w gotowcu.
    pub fn added(k: &Spec) -> impl Iterator<Item = Place> {
        [(k.heater > 0.0, Place::Coil), (k.split, Place::Dryer)].into_iter().filter(|x| x.0).map(|x| x.1)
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
            Place::Coil => "Rurki podgrzewacza",
            Place::Dryer => "Osuszacz turbiny",
            Place::Diesel => "Generator diesla",
            Place::Injection => "Pompy wtrysku",
            Place::Pump => "Zepsuta pompa",
            Place::Stop => "Zawór odcinający rurę",
            Place::Yard => "Rozdzielnia sieci",
            Place::Stopper => "Zawory szybkie turbiny",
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
            Place::Coil => "W podgrzewaczu pękła rurka, a strumień wody przecinał następne. Woda w płaszczu się podnosiła, a ta do reaktora robiła się chłodniejsza. Z pełnego podgrzewacza woda wraca rurą upustu do turbiny i łamie łopatki. Zatrzymuje ją zawór na tej rurze.",
            Place::Dryer => "Zatkał się odpływ osuszacza. Gdy był już pełny, para porywała z niego krople na łopatki turbiny niskoprężnej. Wody w parze było coraz więcej, a prądu mniej. Krople ścierają łopatki, aż któraś się urwie.",
            _ => "",
        }
    }
}

/// Nagla awaria: od niej miasto dostaje prad skads indziej, a liczy sie tylko rdzen.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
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
/// Dziury w naglej awarii na dyzurze: w obiegu PWR i w rurze zasilajacej BWR, na 3926 MW [m2].
const LOOP: f64 = 0.003;
const LINE: f64 = 0.018;
/// Tyle ekipa idzie na miejsce [s].
pub const WALK: f64 = 3.0 * 60.0;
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
    /// Co psuje sie na dyzurze naraz i ile minut moze potrwac naprawa. Kazda z tych napraw z osobna daje wode albo prad.
    /// W BWR bez pradu nic nie kupi czasu komus, kto nie ma zbiornika z azotem, wiec diesla da sie tam naprawic szybko.
    fn pair(self, pwr: bool) -> [(Place, [f64; 2]); 2] {
        match self {
            Mishap::Grid => [(Place::Diesel, if pwr { [25.0, 50.0] } else { [15.0, 30.0] }), (Place::Injection, [40.0, 90.0])],
            Mishap::Rupture => [(Place::Injection, [30.0, 110.0]), (Place::Stop, [70.0, 90.0])],
            Mishap::Water => [(Place::Injection, [30.0, 110.0]), (Place::Feed, [70.0, 90.0])],
        }
    }
    /// To samo na prawdziwym dyzurze: psuja sie dwa urzadzenia i komputer zabezpieczen.
    fn strike_twice(self, p: &mut Plant) {
        p.backup.mute = true;
        p.backup.dead[0] = true;
        match self {
            Mishap::Grid => {
                for u in p.backup.units.iter_mut().filter(|u| u.kind == Source::Diesel) { u.left = 0.0 }
                p.blackout();
            }
            Mishap::Rupture => {
                let pwr = p.spec.primary.is_some();
                p.hole = Some(if pwr { Break::Loop(LOOP) } else { Break::Water(LINE * p.spec.rated / 3926.0) });
                // Rura peka tuz przy pompie obiegowej, wiec automat ja zatrzymuje. Gracz moze ja wlaczyc.
                if pwr { p.recirc_on = false }
                p.events.push((p.time, "Pęka rura, a wtrysk nie rusza"));
            }
            Mishap::Water => {
                p.backup.dead[1] = true;
                p.events.push((p.time, "Stają pompy zasilające, a wtrysk nie rusza"));
                // Automat nie czeka, az woda opadnie. Bez tego ucieklaby z para polowa wody.
                p.trip(Trip::LevelLow);
            }
        }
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
    /// Od czego zaczela sie trudna awaria. Dalej gra wymienia zepsute urzadzenia.
    pub fn start(self) -> &'static str {
        match self {
            Mishap::Grid => "Zniknęła sieć. Zepsute były:",
            Mishap::Rupture => "Pękła rura i woda uciekała z reaktora. Zepsute były:",
            Mishap::Water => "Do reaktora przestała płynąć woda. Zepsute były:",
        }
    }
    pub fn truth(self) -> &'static str {
        match self {
            Mishap::Grid => "Zniknęła sieć, a generator diesla nie ruszył. Bez prądu nie działała żadna duża pompa.",
            Mishap::Rupture => "Pękła rura i woda uciekała z reaktora, a pompy głównego wtrysku nie ruszyły.",
            Mishap::Water => "Stanęły pompy zasilające, a pompy głównego wtrysku nie ruszyły. Woda w reaktorze wrzała, a nowej nie było.",
        }
    }
}

/// Jedno z dwoch urzadzen zepsutych w naglej awarii.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Job {
    pub place: Place,
    /// Od ilu do ilu sekund moze potrwac naprawa: tyle widzi gracz.
    pub span: [f64; 2],
    /// Ile potrwa naprawde i ile juz zrobiono. Przerwana praca nie przepada.
    need: f64,
    done: f64,
    pub fixed: Option<f64>,
}
impl Job {
    fn mend(&mut self, p: &mut Plant) {
        self.fixed = Some(p.time);
        let t = match self.place {
            Place::Diesel => {
                for u in p.backup.units.iter_mut().filter(|u| u.kind == Source::Diesel) { u.left = 1.0 }
                "Ekipa uruchomiła diesla"
            }
            Place::Yard => {
                p.restore();
                "Ekipa naprawiła rozdzielnię"
            }
            Place::Stop => {
                p.hole = None;
                "Ekipa zamknęła zawór: z rury już nic nie ucieka"
            }
            Place::Feed => {
                (p.backup.dead[1], p.feed_on) = (false, true);
                "Ekipa naprawiła pompy zasilające"
            }
            _ => {
                (p.backup.dead[0], p.injection_ok) = (false, true);
                "Ekipa naprawiła wtrysk"
            }
        };
        p.events.push((p.time, t));
    }
}
/// Kto dolal wode do reaktora w naglej awarii.
pub const GIVERS: [&str; 5] = ["wtrysk awaryjny", "drugi wtrysk", "zbiornik pod azotem", "wozy strażackie", "pompy zasilające"];

/// Przebieg naglej awarii.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Crisis {
    /// Dwa zepsute urzadzenia na dyzurze. Pusto w lekcji: tam psuje sie jedno, a naprawa trwa zawsze tyle samo.
    pub jobs: Vec<Job>,
    /// Kiedy ekipa wyszla.
    sent: f64,
    /// Co gra ma powiedziec: ekipa cos naprawila albo niczego nie znalazla, woda dochodzi do rdzenia.
    pub news: Option<Turn>,
    low: bool,
    /// O przegrzanym drugim wtrysku gra mowi raz, gdy robi sie goracy, i raz, gdy sie spali.
    hot: [bool; 2],
    /// Ile wody dal kto [kg], w kolejnosci `GIVERS`.
    pub gave: [f64; 5],
    /// Kiedy gracz pierwszy raz otworzyl zawory (w PWR obejscie turbiny).
    pub opened: Option<f64>,
    /// Zawory byly otwarte, gdy zadna pompa nie miala pradu, a zbiornika z azotem nie ma.
    pub wasted: bool,
    /// Co gracz dostal od swojego projektu: zbiornik z azotem, drugi wtrysk, akumulatory.
    pub kit: [bool; 3],
    pub pwr: bool,
    pub kind: Mishap,
    #[serde(with = "crate::store::never")]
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

impl Crisis {
    /// Cztery urzadzenia, na ktore patrzy gracz. Zepsute sa dwa.
    fn board(&self) -> Vec<Place> {
        let power = if self.jobs.iter().any(|j| j.place == Place::Yard) { Place::Yard } else { Place::Diesel };
        vec![power, Place::Injection, Place::Feed, Place::Stop]
    }
    pub fn job(&self, at: Place) -> Option<&Job> {
        self.jobs.iter().find(|j| j.place == at && j.fixed.is_none())
    }
    /// Ekipa schodzi z miejsca: jej praca zostaje.
    fn leave(&mut self, team: Option<(Place, f64)>, now: f64) {
        let worked = (now - self.sent - WALK).max(0.0);
        if let Some(j) = team.and_then(|t| self.jobs.iter_mut().find(|j| j.place == t.0)) { j.done += worked }
    }
    /// Ile minut ekipa jest juz w drodze albo przy pracy.
    pub fn away(&self, now: f64) -> f64 {
        (now - self.sent) / 60.0
    }
    /// Za ile minut ekipa skonczy w tym miejscu, najwczesniej i najpozniej. `busy`: juz tam jest.
    /// Sprawne urzadzenie ma taki sam przedzial jak zepsute, bo ekipa dowie sie dopiero na miejscu.
    pub fn span(&self, at: Place, busy: bool, now: f64) -> [f64; 2] {
        let gone = if busy { now - self.sent } else { 0.0 };
        let [lo, hi, done] = match self.jobs.iter().find(|j| j.place == at) {
            Some(j) => [j.span[0] + WALK, j.span[1] + WALK, j.done],
            None => {
                let [lo, hi] = match at { Place::Diesel | Place::Yard => Mishap::Grid.pair(self.pwr)[0].1, _ => Mishap::Water.pair(self.pwr)[1].1 };
                [60.0 * lo + WALK, 60.0 * hi + WALK, 0.0]
            }
        };
        [lo, hi].map(|v| ((v - done - gone) / 60.0).max(0.0))
    }
    /// Co widac przy urzadzeniu: objaw, a nie przyczyna.
    pub fn sign(&self, at: Place, p: &Plant) -> String {
        use crate::tr::tr;
        let flow = |v: f64| format!("{} {} kg/s", tr("przepływ"), crate::app::num(v, 0));
        let bad = self.job(at).is_some();
        match at {
            Place::Diesel if bad => tr("dostał sygnał startu, ale obroty 0 i napięcie 0 V").into(),
            Place::Diesel => tr(if !p.lost { "stoi, bo jest sieć; próba w tym tygodniu udana" } else if !p.backup.on[Source::Diesel as usize] { "wyłączony na pulpicie" } else if p.ac() { "obroty 1500, daje prąd wtryskowi" } else { "rozpędza się" }).into(),
            Place::Yard => tr(if bad { "linie całe, a na szynach 0 V" } else { "napięcie jest" }).into(),
            Place::Injection if bad => tr(if p.ac() { "napięcie jest, przepływ 0 kg/s" } else { "napięcie 0 V, a wału nie da się obrócić" }).into(),
            Place::Injection => {
                let l = &p.backup.lines[0];
                if l.on { flow(l.flow) } else { tr(if !p.injection_ok { "wyłączony na pulpicie" } else if p.ac() { "napięcie jest, czeka na sygnał" } else { "napięcie 0 V, wał obraca się lekko" }).into() }
            }
            Place::Feed if bad => tr("napięcie jest, przepływ 0 kg/s").into(),
            Place::Feed => if p.lost { tr("napięcie 0 V: zasila je tylko sieć").into() } else if p.feed > 1.0 { flow(p.feed) } else { tr("napięcie jest, czekają na wodę ze skraplacza").into() },
            _ if bad => tr("dostał sygnał „zamknij”, a stoi otwarty").into(),
            _ if self.jobs.iter().any(|j| j.place == Place::Stop) => tr("zamknięty, z rury nic nie ucieka").into(),
            _ => tr("otwarty, rury są całe").into(),
        }
    }
}

/// Co na pewno by pomoglo. Test gra kazda z tych rad i sprawdza, ze ratuje rdzen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tip {
    /// Zawory otwarto bez pradu i bez zbiornika z azotem.
    Wait,
    Open,
    Hose,
    /// Gracz zrobil, co mogl, ale zbudowal za malo. Taki projekt nie przechodzi odbioru.
    Build,
    Bypass,
    Power,
    /// Rury byly cale, a otwarte obejscie wychlodzilo obieg i woda sie skurczyla.
    Cold,
    /// Rdzen caly, ale jedno urzadzenie zostalo zepsute.
    Rest,
}
impl Tip {
    pub fn text(self) -> &'static str {
        match self {
            Tip::Wait => "Otwarte zawory wypuściły wodę, a nie było czym jej zastąpić: żadna pompa nie miała prądu, a zbiornika z azotem tu nie ma. Najpierw trzeba było naprawić zasilanie, a zawory zostawić zamknięte.",
            Tip::Open => "Ciśnienie w reaktorze było za wysokie, żeby dolać dość wody. Trzeba było w pierwszych minutach otworzyć zawory i podłączyć wozy strażackie.",
            Tip::Hose => "Zawory obniżyły ciśnienie, ale zabrakło kogoś, kto dolewa wodę. Trzeba było od razu podłączyć wozy strażackie.",
            Tip::Build => "Zawory i wozy strażackie nie nadążyły: przy tak dużym ubytku potrzeba jeszcze drugiego wtrysku albo zbiornika z azotem. Dodaj je przy budowie.",
            Tip::Bypass => "Trzeba było w pierwszych minutach otworzyć obejście turbiny na 100%. Para z wytwornicy zabrałaby wtedy ciepło, ciśnienie w obiegu by spadło i z dziury uciekłoby mniej wody.",
            Tip::Power => "Bez prądu nie ruszyła żadna pompa. Trzeba było najpierw wysłać ekipę do zasilania.",
            Tip::Cold => "Otwarte obejście turbiny tak ostudziło obieg, że woda się skurczyła i odsłoniła rdzeń, a wtrysk nie mógł jej dolać. Gdy rury są całe, obejście trzeba zostawić automatowi.",
            Tip::Rest => "Po pierwszej naprawie trzeba było wysłać ekipę do drugiego urządzenia: 4 godziny wystarczają na oba.",
        }
    }
}

/// Zwrot w naglej awarii.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Turn {
    Mended(Place),
    Empty(Place),
    Low,
    /// Silnik drugiego wtrysku jest juz goracy: starczy na 20 minut pracy. Potem sie pali.
    Hot,
    Burnt,
}

/// Co gra ma powiedziec o zepsutej pompie.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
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
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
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
    /// Stanela dmuchawa w HTR.
    gas: bool,
}

/// Za co odjeto punkty: opis, wartosc i ile.
pub type Line = (&'static str, String, f64);

/// Drugi blok tego samego miasta. Bloki maja numery 0 i 1.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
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

#[derive(Clone, serde::Serialize, serde::Deserialize)]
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
    /// Burza zamiast ukrytej usterki.
    #[serde(default)]
    pub storm: Option<Storm>,
    /// Upal przychodzi obok zwyklej usterki.
    #[serde(default)]
    pub heat: Option<Heat>,
    /// Czy gracz moze oddac moc BWR przeplywowi. Na pierwszych dyzurach nie ma o tym mowy.
    #[serde(default)]
    pub loose: bool,
    /// Dokad mozna wyslac ekipe.
    pub list: Vec<Place>,
    luck: f64,
    #[serde(with = "crate::store::never")]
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
    /// HTR traci hel: za tyle minut cisnienie bedzie za niskie. Gra mowi o tym raz.
    pub thin: Option<f64>,
    warned: bool,
    /// Kiedy woda zniszczyla turbine.
    pub ruined: Option<f64>,
    fell: bool,
    /// Czego gra jeszcze nie powiedziala o turbinie.
    pub shock: Option<Shock>,
    shook: bool,
}

/// Turbina drzy coraz mocniej albo wlasnie sie rozpadla.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Shock {
    Rough,
    Ruin,
}
/// Przy takich drganiach [mm/s] gra ostrzega.
const ROUGH: f64 = 6.0;

/// Bez znalezienia usterki nie da sie zaliczyc dyzuru, chocby pradu nie zabraklo.
const MISSED: f64 = 45.0;
/// Tyle samo kosztuje zniszczona turbina, chocby usterka byla potem naprawiona.
const BROKEN: f64 = 45.0;
/// Tyle losow dostaja nowe czesci, gdy sa w elektrowni.
const FRESH: f64 = 0.6;
/// Taka czesc helu ucieka przez szczeline w godzine.
const LEAK: f64 = 0.04;
/// Tyle minut przed SCRAM z braku helu gra ostrzega.
const NOTICE: f64 = 45.0;
/// O tyle barow cisnienie moze w tym czasie spasc samo, gdy wieczorem miasto chce mniej i hel stygnie.
const CHILL: f64 = 1.5;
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
            pair: None, crisis: None, stall: None, storm: None, heat: None, loose: false, load, swerve: vec![], full, fault: Place::Gauge, list: Place::list(&crate::plant::BWR), luck, from, drill: false, then: None, also: None,
            fixed: None, team: None, wrong: 0,
            need: 0.0, short: 0.0, over: 0.0,
            scrams: 0, down: [false; 2], bare: [false; 2],
            trace: vec![], piloted: false, wreck: None, done: false, thin: None, warned: false, ruined: None, fell: false, shock: None, shook: false,
        }.fit(&crate::plant::BWR)
    }
    /// Dyzur w tym reaktorze: ten sam los, ale jego wlasne usterki.
    pub fn fit(mut self, k: &Spec) -> Self {
        let new: Vec<Place> = Place::added(k).collect();
        let old: Vec<Place> = Place::faults(k).into_iter().filter(|p| !new.contains(p)).collect();
        self.list = Place::list(k);
        let pick = |all: &[Place], luck: f64| all[((luck * all.len() as f64) as usize).min(all.len() - 1)];
        self.fault = if new.is_empty() { pick(&old, self.luck) } else if self.luck < FRESH { pick(&new, self.luck / FRESH) } else { pick(&old, (self.luck - FRESH) / (1.0 - FRESH)) };
        self
    }
    /// Czy ta usterka jest w podgrzewaczu albo osuszaczu.
    pub fn soggy(&self) -> bool {
        matches!(self.fault, Place::Coil | Place::Dryer) && self.crisis.is_none() && self.stall.is_none()
    }
    /// W co drugim dyzurze zamiast powolnej usterki przychodzi nagla awaria, miedzy pierwsza a szosta godzina.
    pub fn risky(self, seed: u64, k: &Spec) -> Self {
        let s = &mut seed.rotate_left(17);
        let (some, which, when) = (roll(s) < 0.5, roll(s), roll(s));
        let all = Mishap::list(k);
        if !some || all.is_empty() { return self }
        self.struck(all[(which * all.len() as f64) as usize], 3600.0 * (1.0 + 5.0 * when)).twice([roll(s), roll(s)], k.primary.is_some())
    }
    /// Psuja sie dwa urzadzenia naraz, a losy mowia, ile potrwa kazda naprawa.
    pub fn twice(mut self, luck: [f64; 2], pwr: bool) -> Self {
        if let Some(c) = &mut self.crisis {
            c.jobs = c.kind.pair(pwr).into_iter().zip(luck).map(|((place, span), l)| Job { place, span: span.map(|m| 60.0 * m), need: 60.0 * (span[0] + (span[1] - span[0]) * l), done: 0.0, fixed: None }).collect();
        }
        self
    }
    pub fn struck(mut self, kind: Mishap, at: f64) -> Self {
        // Usterki nie bedzie: ekipa wyslana przed awaria niczego nie znajdzie.
        self.from = 2.0 * DAY;
        self.crisis = Some(Crisis { jobs: vec![], sent: 0.0, news: None, low: false, hot: [false; 2], gave: [0.0; 5], opened: None, wasted: false, kit: [false; 3], pwr: false, kind, at, on: false, alarm: false, fixed: None, bare: 0.0, out: 0.0, helped: [false; 3], blown: false });
        self
    }
    /// W co drugim dyzurze bez naglej awarii staje jedna pompa. Obieg nie zalezy od tego, ile ma pomp.
    pub fn flaky(self, seed: u64, p: &Plant) -> Self {
        let s = &mut seed.rotate_left(41);
        let (some, of, which, when) = (roll(s) < 0.5, roll(s), roll(s), roll(s));
        let all: Vec<Circle> = [Circle::Feed, Circle::Cool, Circle::Recirc].into_iter().filter(|c| p.pumps.iter().any(|x| x.of == *c && !x.inside)).collect();
        // Usterka nowej czesci zostaje: inaczej rzadko by sie trafiala.
        if !some || self.crisis.is_some() || all.is_empty() || self.soggy() { return self }
        self.stalled(all[(of * all.len() as f64) as usize], which, 3600.0 * (1.0 + 11.0 * when))
    }
    pub fn stalled(mut self, of: Circle, which: f64, at: f64) -> Self {
        self.from = 2.0 * DAY;
        self.stall = Some(Stall { of, which, at, number: None, news: None, fixed: None, stopped: None, gas: false });
        self
    }
    /// W co trzecim dyzurze, w ktorym mialaby byc zwykla usterka, zamiast niej przychodzi burza i znika siec.
    pub fn stormy(self, seed: u64, bypass: bool, k: &Spec) -> Self {
        let s = &mut seed.rotate_left(48);
        let some = roll(s) < 1.0 / 3.0;
        if !some || self.crisis.is_some() || self.stall.is_some() || self.soggy() || k.gas.is_some() || k.ship { return self }
        self.blown([roll(s), roll(s), roll(s), roll(s)], bypass)
    }
    pub fn blown(mut self, luck: [f64; 4], bypass: bool) -> Self {
        self.from = 2.0 * DAY;
        self.storm = Some(Storm::new(luck, bypass));
        self
    }
    /// Co trzeci z pozostalych dyzurow wypada w upal. Program nie zna pogody, wiec jej nie ma, gdy to on steruje.
    pub fn sunny(mut self, seed: u64, k: &Spec) -> Self {
        let s = &mut seed.rotate_left(24);
        let some = roll(s) < 1.0 / 3.0;
        if some && self.crisis.is_none() && self.stall.is_none() && self.storm.is_none() && self.pair.is_none() && !k.sea { self.heat = Some(Heat::new(roll(s))) }
        self
    }
    /// Na dyzurze z trudniejsza pogoda operator BWR ma tez przeplyw.
    pub fn freed(mut self, p: &Plant) -> Self {
        self.loose = p.streams();
        self
    }
    /// Miasto ma juz prad skads indziej, wiec braki sie nie licza.
    pub fn excused(&self) -> bool {
        self.raging().is_some() || self.stall.as_ref().is_some_and(|s| s.stopped.is_some()) || self.ruined.is_some() || self.storm.as_ref().is_some_and(|s| s.excused())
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
        (s.number, s.news, s.gas) = (Some(p.pumps[n].number), Some(News::Broke), s.of == Circle::Recirc && p.spec.gas.is_some());
        p.events.push((p.time, "Psuje się pompa"));
    }
    /// Co pokazala awaria pompy.
    pub fn spare(&self) -> Option<&'static str> {
        let s = self.stall.as_ref().filter(|s| s.number.is_some())?;
        Some(if s.stopped.is_some() && s.gas {
            "Bez dmuchawy kule się rozgrzały i reakcja zgasła. Gdy obok stoi druga dmuchawa, blok pracuje dalej."
        } else if s.stopped.is_some() {
            "Bez tej pompy reaktor się wyłączył. Gdy obok stoi zapasowa, blok pracuje dalej. Czasem wystarcza też szybkie zmniejszenie mocy."
        } else {
            "Reaktor pracował dalej, bo wody nie zabrakło. Pompę dało się naprawić bez wyłączania bloku."
        })
    }
    /// Nagla awaria, ktora juz trwa.
    pub fn raging(&self) -> Option<&Crisis> {
        self.crisis.as_ref().filter(|c| c.on)
    }
    /// Trwa trudna awaria: gracz wybiera z tablicy z objawami.
    pub fn board(&self) -> bool {
        !self.done && self.raging().is_some_and(|c| !c.jobs.is_empty())
    }
    /// Dokad mozna teraz wyslac ekipe.
    pub fn places(&self) -> Vec<Place> {
        if let Some(c) = self.raging() { return if c.jobs.is_empty() { vec![Place::Diesel, Place::Injection] } else { c.board() } }
        let tests = self.storm.as_ref().map_or(&[][..], |s| s.places());
        self.broken().map(|_| Place::Pump).into_iter().chain(tests.iter().copied()).chain(self.list.iter().copied().filter(|p| !tests.contains(p))).collect()
    }
    /// Krok naglej awarii.
    fn rage(&mut self, p: &mut Plant, dt: f64) {
        let Some(c) = &mut self.crisis else { return };
        if !c.on {
            if p.time < c.at || self.wreck.is_some() { return }
            (c.on, c.alarm) = (true, true);
            // Kto byl w drodze do zwyklej usterki, wraca.
            self.team = None;
            if c.jobs.is_empty() { c.kind.strike(p) } else {
                c.kind.strike_twice(p);
                (c.kit, c.pwr) = ([p.backup.has(Source::Tank), p.backup.spare, p.backup.has(Source::Battery)], p.spec.primary.is_some());
                if !p.backup.has(Source::Diesel) { for j in c.jobs.iter_mut().filter(|j| j.place == Place::Diesel) { j.place = Place::Yard } }
            }
        }
        if p.backup.dead[1] { p.feed_on = false }
        if p.bare() > 0.02 { c.bare += dt }
        c.out = p.dose.out;
        c.blown |= p.blow;
        let spare = p.backup.spare && p.backup.spare_ok && p.injection > 0.0 && c.fixed.is_none();
        for (h, now) in c.helped.iter_mut().zip([p.hosed > 0.0, p.backup.gush > 0.0, spare]) { *h |= now }
        if !c.jobs.is_empty() {
            let b = &p.backup;
            let line = |n: usize| b.lines.get(n).map_or(0.0, |l| l.flow);
            for (sum, v) in c.gave.iter_mut().zip([line(0), line(1), b.gush, p.hosed, p.feed]) { *sum += v * dt }
            let open = if p.spec.primary.is_some() { !p.bypass_auto && p.bypass_set > 0.4 } else { p.blow };
            if open && c.opened.is_none() { c.opened = Some(p.time) }
            c.wasted |= p.blow && !p.ac() && b.left(Source::Tank) == 0.0 && c.gave[2] == 0.0;
            if !c.hot[0] && b.motor > HOT && b.stuffy() { (c.hot[0], c.news) = (true, Some(Turn::Hot)) }
            if !c.hot[1] && b.burnt { (c.hot[1], c.news) = (true, Some(Turn::Burnt)) }
            if !c.low && p.scram.is_some() && p.bare() > 0.005 { (c.low, c.news) = (true, Some(Turn::Low)) }
        }
        if p.time >= c.at + CRISIS && !self.drill { self.done = true }
    }
    /// Co by pomoglo w trudnej awarii. Nic, gdy gracz zrobil wszystko, co trzeba.
    pub fn tip(&self) -> Option<Tip> {
        let c = self.raging().filter(|c| !c.jobs.is_empty())?;
        let early = c.opened.is_some_and(|t| t < c.at + 12.0 * 60.0);
        if self.wreck.is_none() && c.bare < 60.0 * DRY { return c.fixed.is_none().then_some(Tip::Rest) }
        Some(match c.kind {
            Mishap::Grid if c.pwr => if c.opened.is_some() && self.wreck.is_none() { Tip::Cold } else { Tip::Power },
            Mishap::Rupture if c.pwr => Tip::Bypass,
            Mishap::Grid if !c.kit[0] => if c.wasted { Tip::Wait } else { Tip::Power },
            _ if early && !c.helped[0] && c.gave[1] < 1.0e4 => Tip::Hose,
            _ if early && !c.kit[0] && !c.kit[1] => Tip::Build,
            _ => Tip::Open,
        })
    }
    /// Trudna awaria w kilku zdaniach: co uratowalo rdzen, co by pomoglo i co dodac przy budowie.
    pub fn debrief(&self) -> Vec<String> {
        use crate::tr::tr;
        let Some(c) = self.raging().filter(|c| !c.jobs.is_empty()) else { return vec![] };
        let mut v = vec![];
        let tip = self.tip();
        if self.wreck.is_none() {
            // Przy peknietej rurze pompy zasilajace leja glownie w dziure, wiec to nie one ratuja rdzen.
            let many = if c.kind == Mishap::Water { 5 } else { 4 };
            let (n, most) = c.gave[..many].iter().copied().enumerate().fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
            let feeble = c.pwr && c.kind == Mishap::Grid;
            if most > 1.0e4 && !feeble {
                let low = if !c.pwr && c.opened.is_some() && (1..4).contains(&n) { tr(" Popłynęła, bo otwarte zawory obniżyły ciśnienie.") } else { "" };
                v.push(format!("{} {}, {} t.{low}", tr("Najwięcej wody do reaktora:"), tr(GIVERS[n]), crate::app::num(most / 1000.0, 0)));
            }
            if c.pwr && c.kind == Mishap::Rupture && c.opened.is_some() { v.push(tr("Obejście turbiny studziło obieg, więc ciśnienie spadło i z dziury uciekało mniej wody.").into()) }
            if feeble {
                let on = c.jobs.iter().find(|j| matches!(j.place, Place::Diesel | Place::Yard)).is_some_and(|j| j.fixed.is_some());
                v.push(tr(if on { "Rdzeń uratował powrót prądu: mała pompa znów dolewała wodę do wytwornicy pary." } else { "Rdzeń przetrwał na akumulatorach: dzięki nim para sama napędzała małą pompę, która dolewa wodę do wytwornicy." }).into());
            }
        }
        if c.hot[1] { v.push(tr("Drugi wtrysk dał tylko trochę czasu. Bez głównego wtrysku nic nie chłodziło jego silnika, więc po ok. 40 minutach pracy się spalił.").into()) }
        if let Some(t) = tip { v.push(tr(t.text()).into()) }
        if tip.is_some_and(|t| !matches!(t, Tip::Rest | Tip::Cold | Tip::Build)) {
            let more = if c.pwr && c.kind == Mishap::Grid { (!c.kit[2]).then_some("Przy budowie pomagają akumulatory: mała pompa pracuje dzięki nim kilka godzin bez prądu.") }
                else if !c.kit[1] { Some("Przy budowie pomaga drugi, niezależny wtrysk: gdy jest prąd, tłoczy wodę zamiast zepsutego, ale tylko ok. 40 minut.") }
                else if !c.kit[0] && !c.pwr { Some("Przy budowie pomaga zbiornik z azotem: oddaje wodę bez prądu, gdy otworzysz zawory.") }
                else { None };
            v.extend(more.map(|t| tr(t).to_string()));
        }
        v
    }
    /// Co uratowalo rdzen albo co by pomoglo w prostej awarii.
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
        if self.crisis.is_some() || self.stall.is_some() || self.storm.is_some() || !(some || always) { return self }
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
        // Blok na wyspie robi prad glownie dla siebie, a miasto dostaje tylko to, co wziely obudzone dzielnice.
        (if p.alone.is_some() { p.towns } else { p.electric }) + self.pair.as_ref().map_or(0.0, |q| q.rest)
    }
    /// Jakiej czesci pradu teraz brakuje miastu, ponad to, co wyrowna siec.
    pub fn lack(&self, p: &Plant) -> f64 {
        if self.excused() { return 0.0 }
        let d = self.demand(p.time);
        ((d - self.given(p) - SLACK * self.full) / d).clamp(0.0, 1.0)
    }
    /// Jaka czesc okien w miescie zgasla: z braku pradu albo dlatego, ze burza zerwala linie.
    pub fn gloom(&self, p: &Plant) -> f64 {
        (3.0 * self.lack(p)).max(self.storm.as_ref().map_or(0.0, |s| 1.0 - s.lit(p))).min(1.0)
    }

    /// Ile z szesciu dzielnic swieci na rysunku miasta: ta sama liczba co okna w widoku 3D.
    pub fn awake(&self, p: &Plant) -> usize {
        ((1.0 - self.gloom(p)) * crate::plant::STREETS as f64).round() as usize
    }
    pub fn send(&mut self, to: Place, now: f64) {
        // Ekipa, ktora znalazla usterke, czeka z naprawa na postoj bloku.
        if self.done || self.mending().is_some() { return }
        if let Some(c) = self.crisis.as_mut().filter(|c| c.on && !c.jobs.is_empty()) {
            // W naglej awarii ekipe mozna przerzucic. To, co zrobila, zostaje.
            if self.team.is_some_and(|t| t.0 == to) { return }
            c.leave(self.team.take(), now);
            c.sent = now;
            self.team = Some((to, now + c.job(to).map_or(CHECK, |j| WALK + j.need - j.done)));
            return;
        }
        if self.team.is_some() { return }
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
        // Nocne fabryki ruszaja dopiero rano, wiec obudzone miasto chce mniej niz zwykle.
        let street = 0.75 * self.demand(p.time) / STREETS as f64;
        if let Some(s) = &mut self.storm { s.step(p, street) }
        if let Some(h) = &mut self.heat { h.step(p) }
        Self::ail(self.fault, p, p.time - self.from, self.fixed.is_some(), dt);
        if let Some((to, from, fixed)) = self.also { Self::ail(to, p, p.time - from, fixed.is_some(), dt) }
        self.warn(p);
        if let Some((to, end)) = self.team {
            if p.time >= end {
                self.team = None;
                if let Some(c) = self.crisis.as_mut().filter(|c| c.on && !c.jobs.is_empty()) {
                    if let Some(j) = c.jobs.iter_mut().find(|j| j.place == to && j.fixed.is_none()) {
                        j.mend(p);
                        c.news = Some(Turn::Mended(to));
                        if c.jobs.iter().all(|j| j.fixed.is_some()) { c.fixed = Some(p.time) }
                    } else {
                        c.news = Some(Turn::Empty(to));
                        self.miss(p);
                    }
                } else if let Some(c) = self.crisis.as_mut().filter(|c| c.on) {
                    if to == c.kind.cure() && c.fixed.is_none() {
                        c.fixed = Some(p.time);
                        c.kind.mend(p);
                    } else { self.miss(p) }
                } else if let Some(s) = self.stall.as_mut().filter(|_| to == Place::Pump) {
                    (s.fixed, s.news) = (Some(p.time), Some(News::Mended));
                    for x in p.pumps.iter_mut().filter(|x| x.dead) { x.dead = false }
                    p.events.push((p.time, "Ekipa naprawiła pompę"));
                } else if self.storm.as_mut().is_some_and(|s| s.check(to, p)) {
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
        self.count(self.given(p), p.time, dt);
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
        // Hel ekipa uzupelnia z butli szybciej, niz ucieka. Inaczej wieczorem, gdy spada moc i hel stygnie, blok sam by stanal i nie byloby czego wybierac.
        let topped = self.fault == Place::Helium && q.mend.is_some();
        Self::ail(self.fault, p[q.sick], age, q.calm || topped || self.fixed.is_some(), dt);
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
        if q.mend.is_none() { self.warn(p[q.sick]) }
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
        p.crew = (!self.quiet()).then(|| crate::pilot::Crew { at, fixed: self.crisis.is_none() && self.stall.is_none() && self.storm.is_none() && self.left() == 0, ask: None });
    }
    /// Ile usterek czeka jeszcze na naprawe.
    pub fn left(&self) -> usize {
        if self.crisis.is_some() || self.stall.is_some() || self.storm.is_some() { return 0 }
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
            Place::Helium => p.bed.fill = p.bed.fill.min(1.0 - LEAK * age).max(0.0),
            // Strumien z peknietej rurki przecina sasiednie, wiec wody przybywa coraz szybciej.
            Place::Coil => p.wet.tube = (age / 3.0).min(1.0),
            Place::Dryer => p.wet.clog = 0.75 * (age / 3.0).min(1.0),
            _ => p.worn = 0.75 * (age / 3.0).min(1.0),
        }
    }
    /// Ostrzega przed SCRAM z braku helu, poki ekipa jeszcze zdazy.
    fn warn(&mut self, p: &mut Plant) {
        let leaks = self.fault == Place::Helium && self.fixed.is_none() || self.also.is_some_and(|o| o.0 == Place::Helium && o.2.is_none());
        if self.warned || !leaks || p.spec.gas.is_none() || p.scram.is_some() || p.bed.fill > 0.99 { return }
        let left = 60.0 * (p.primary.p - CHILL - p.spec.primary.map_or(0.0, |l| l.low)) / (LEAK * p.primary.p);
        if left > NOTICE { return }
        (self.warned, self.thin) = (true, Some(left.max(0.0)));
        p.events.push((p.time, "Mało helu: niedługo ciśnienie będzie za niskie"));
    }
    /// Co sie stalo w bloku o tym numerze.
    fn look(&mut self, p: &mut Plant, n: usize) {
        self.piloted |= p.pilot.as_ref().is_some_and(|q| q.moved());
        if p.tremor() > ROUGH && !self.shook { (self.shook, self.shock) = (true, Some(Shock::Rough)) }
        // Nowej turbiny nie bedzie przez wiele miesiecy, wiec braku pradu przez reszte doby nie trzeba ogladac. Drugi blok gra dalej.
        if p.wet.ruin.is_some() && !self.fell {
            (self.fell, self.shock) = (true, Some(Shock::Ruin));
            if self.pair.is_none() && !self.drill && !self.excused() {
                let rest = self.rest(p.time);
                (self.need, self.short) = (self.need + rest, self.short + rest);
                self.ruined = Some(p.time);
            }
        }
        // Po naglej awarii reaktor ma sie wylaczyc.
        // W HTR bez dmuchawy reakcja gasnie sama. To taki sam postoj jak po SCRAM.
        let died = p.spec.gas.is_some() && p.bed.quiet() && self.broken().is_some_and(|s| s.of == Circle::Recirc);
        if (p.scram.is_some() || died) && !self.down[n] && !self.excused() {
            // Braki sprzed postoju licza sie wobec calej doby, a nie tylko tego, co minelo.
            let rest = self.rest(p.time);
            match self.stall.as_mut().filter(|s| s.number.is_some() && s.fixed.is_none()) {
                Some(s) => {
                    (s.stopped, s.news) = (Some(p.time), Some(News::Stopped));
                    self.need += rest;
                }
                None => self.scrams += 1,
            }
        }
        self.down[n] = p.scram.is_some() || died;
        // Blok, ktory zgasl w burzy, nie da juz pradu do konca doby: braki sprzed niej licza sie wobec calej doby.
        if let Some(s) = self.storm.as_mut().filter(|s| s.phase == crate::storm::Phase::Lost && !s.billed) {
            s.billed = true;
            self.need += self.rest(p.time);
        }
        if p.bare() > 0.02 && !self.bare[n] {
            self.bare[n] = true;
            p.events.push((p.time, "Woda poniżej czubka rdzenia"));
        }
        if self.wreck.is_none() && (p.melted() > 0.0 || p.ruptured || p.exploded || p.shattered) { self.wreck = Some(0.0) }
    }
    /// Ile pradu miasto bedzie jeszcze chcialo do konca doby [MWh].
    fn rest(&self, now: f64) -> f64 {
        (0..288).map(|k| (k as f64 + 0.5) * EVERY).filter(|t| *t > now).map(|t| self.demand(t) * EVERY / 3600.0).sum()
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
        let end = self.stall.as_ref().and_then(|s| s.stopped).or(self.ruined).map(|t| t + AFTER).or(self.storm.as_ref().and_then(|s| s.stops())).map_or(DAY, |t| t.min(DAY));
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
        // Braki w burzy sie nie licza, ale miasto bylo ciemne i podsumowanie ma to powiedziec.
        let dark = self.storm.as_ref().and_then(|s| s.dark());
        let mut v = vec![
            (if dark.is_some() { "Zabrakło prądu poza burzą" } else { "Miastu zabrakło prądu" }, pct(self.short), (if self.pair.is_some() { DEAR } else { 2.0 } * part(self.short)).min(60.0)),
            ("Prąd, którego nikt nie chciał", pct(self.over), (2.0 * part(self.over)).min(50.0)),
            ("Wyłączenia reaktora (SCRAM)", self.scrams.to_string(), 10.0 * self.scrams as f64),
            ("Ekipa wysłana na próżno", self.wrong.to_string(), waste(self.wrong)),
        ];
        if let Some(c) = self.raging() {
            let min = c.bare / 60.0;
            v.push(("Rdzeń odsłonięty, bez wody", format!("{} min", crate::app::num(min, 0)), (min - DRY).clamp(0.0, 50.0)));
            for j in c.jobs.iter().filter(|j| j.fixed.is_none()) { v.push(("Nienaprawione", crate::tr::tr(j.place.name()).into(), 15.0)) }
            v.push(("Skażenie poza elektrownią", crate::tr::tr(if c.out > FOUL { "jest" } else { "brak" }).into(), if c.out > FOUL { 30.0 } else { 0.0 }));
            if c.fixed.is_none() && c.jobs.is_empty() { v.push(("Zepsute urządzenie nienaprawione", String::new(), 15.0)) }
        }
        if self.stall.as_ref().is_some_and(|s| s.stopped.is_some()) { v.push(("Blok stanął przez jedną pompę", String::new(), HALTED)) }
        if let Some(t) = dark { v.insert(1, ("Miasto ciemne po burzy", format!("{} min", crate::app::num(t / 60.0, 0)), 0.0)) }
        v.extend(self.storm.as_ref().and_then(|s| s.line()));
        if self.fell { v.push(("Turbina zniszczona", String::new(), BROKEN)) }
        if self.broken().is_some() { v.push(("Zepsute urządzenie nienaprawione", String::new(), 15.0)) }
        if self.left() > 0 { v.push((if self.mending().is_some() { "Usterka nienaprawiona" } else { "Usterka nieznaleziona" }, String::new(), MISSED * self.left() as f64)) }
        v
    }
    pub fn score(&self) -> u32 {
        if self.wreck.is_some() { return 0 }
        (100.0 - self.lines().iter().map(|l| l.2.round()).sum::<f64>()).clamp(0.0, 100.0) as u32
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
    /// Nieznaleziony czujnik kosztuje dyzur, ale nie reaktor: zawory maja wlasne czujniki i razem z nimi staje reaktor.
    #[test]
    fn klamiacy_czujnik_nie_topi_rdzenia() {
        let r = play(Place::Gauge, None);
        assert!(r.shift.as_ref().unwrap().wreck.is_none() && r.plant.melted() == 0.0 && r.plant.dry < 1200.0, "{:?} {} {}", r.shift.as_ref().unwrap().wreck, r.plant.melted(), r.plant.dry);
        assert!(r.shift.unwrap().score() < crate::order::PASS);
    }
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

    /// Co gracz robi w trudnej awarii: kiedy otwiera zawory (w PWR obejscie turbiny), czy podlacza wozy, czy z zaworami
    /// czeka na prad, kiedy pierwszy raz wysyla ekipe i dokad. Miedzy naprawa a nastepnym rozkazem mija 5 minut.
    #[derive(Clone, Copy)]
    struct Moves { open: Option<f64>, hose: bool, wait: bool, crew: Option<f64> }
    fn rescue(n: usize, base: &Plant, kind: Mishap, luck: f64, m: Moves) -> Shift {
        let (mut p, pwr) = (base.clone(), base.spec.primary.is_some());
        let mut s = Shift::new(7, crate::order::ORDERS[n].mw).fit(&p.spec).struck(kind, 60.0).twice([luck; 2], pwr);
        s.full = p.electric;
        let mut order = match kind { Mishap::Grid => [Place::Diesel, Place::Injection], Mishap::Rupture => [Place::Stop, Place::Injection], Mishap::Water => [Place::Feed, Place::Injection] }.into_iter();
        let mut free = 0.0;
        while !s.done && s.wreck.is_none() {
            let t = (p.time - 60.0) / 60.0;
            if t > 0.0 && (p.time * 100.0).round() as u64 % 1000 == 0 {
                if m.open.is_some_and(|at| t >= at) && (!m.wait || p.ac()) {
                    if pwr { (p.bypass_auto, p.bypass_set) = (false, 1.0) } else { (p.blow, p.trucks) = (true, m.hose) }
                }
                if s.team.is_some() { free = t + 5.0 } else if t >= free && m.crew.is_some_and(|at| t >= at) { if let Some(to) = order.next() { s.send(to, p.time) } }
            }
            p.step();
            s.step(&mut p, 0.01);
        }
        s
    }
    /// Uklady z docs/archiwum/recenzja-5.md (1.3): sama szybka ekipa nie wystarcza w co najmniej polowie, a czlowiek, ktory namysla sie
    /// 10 minut i ma pecha z czasem naprawy, konczy kazdy na co najmniej 85 punktow. Rada po przegranej naprawde ratuje rdzen.
    #[test]
    fn trudna_awaria_wymaga_wiecej_niz_ekipy() {
        use crate::plan::Kind;
        let base = |n: usize, extra: Option<Kind>| {
            let mut p = crate::order::tests::solved(n);
            let old: Vec<u32> = p.items.iter().filter(|i| i.kind == Kind::Accumulator).chain(p.items.iter().filter(|i| i.kind == Kind::Injection).skip(1)).map(|i| i.id).collect();
            for id in old { p.remove(id) }
            if let Some(k) = extra { p.equip(k, 0.0); }
            let mut p = p.check().plant().unwrap();
            p.run(10.0);
            p.time = 0.0;
            p
        };
        let mut jobs = vec![];
        for (n, all) in [(3, &[None, Some(Kind::Injection), Some(Kind::Accumulator)][..]), (4, &[Some(Kind::Injection)]), (5, &[Some(Kind::Injection), Some(Kind::Accumulator)]), (6, &[Some(Kind::Injection)]), (7, &[Some(Kind::Injection), Some(Kind::Accumulator)]), (8, &[Some(Kind::Injection), Some(Kind::Accumulator)])] {
            for &extra in all {
                let p = std::sync::Arc::new(base(n, extra));
                for &kind in Mishap::list(&p.spec) { jobs.push((n, extra, kind, p.clone())) }
            }
        }
        let (next, out) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(vec![]));
        std::thread::scope(|t| for _ in 0..5 { t.spawn(|| while let Some((n, extra, kind, p)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let (n, kind, pwr) = (*n, *kind, p.spec.primary.is_some());
            let name = format!("{n} {extra:?} {kind:?}");
            let idle = Moves { open: None, hose: true, wait: false, crew: None };
            // Bez zbiornika z azotem zawory otwarte bez pradu tylko wypuszczaja wode.
            let wait = kind == Mishap::Grid && *extra != Some(Kind::Accumulator);
            let quick = rescue(n, p, kind, 0.5, Moves { crew: Some(1.0), ..idle });
            // W PWR z calymi rurami obejscie nic nie daje.
            let calm = pwr && kind == Mishap::Grid;
            let human = rescue(n, p, kind, 1.0, Moves { open: (!calm).then_some(10.0), crew: Some(10.0), wait, ..idle });
            let rash = (n < 6).then(|| rescue(n, p, kind, 0.5, Moves { open: Some(5.0), hose: false, ..idle }));
            println!("{name}: sama ekipa {}, czlowiek {}, same zawory {:?} | {:?} | {:?} | {:?}", quick.score(), human.score(), rash.as_ref().map(|s| s.score()), quick.debrief(), human.debrief(), rash.as_ref().map(|s| s.debrief()));
            assert!(human.score() >= 85 && human.wreck.is_none() && !human.debrief().is_empty(), "{name}: {} {:?}", human.score(), human.lines());
            let mut told: Vec<Tip> = vec![];
            // Zbedne obejscie moze wychlodzic obieg i odslonic rdzen.
            let cold = (calm && extra.is_none()).then(|| rescue(n, p, kind, 1.0, Moves { open: Some(10.0), crew: Some(10.0), ..idle }));
            assert!(cold.as_ref().is_none_or(|s| s.tip() == Some(Tip::Cold)), "{name}");
            for s in [&quick].into_iter().chain(&rash).chain(&cold) {
                let tip = s.tip();
                assert_eq!(tip.is_none(), s.score() >= 85, "{name}: {tip:?} {:?}", s.lines());
                let Some(tip) = tip.filter(|t| !told.contains(t) && (*t != Tip::Rest || n == 3)) else { continue };
                told.push(tip);
                let act = Moves { crew: Some(5.0), ..idle };
                let s = rescue(n, p, kind, 0.5, match tip { Tip::Open | Tip::Hose | Tip::Bypass => Moves { open: Some(5.0), ..act }, Tip::Wait | Tip::Power | Tip::Cold => act, Tip::Build => unreachable!("projekt po odbiorze"), Tip::Rest => Moves { open: Some(5.0), wait, ..act } });
                println!("{name}: rada {tip:?} daje {}", s.score());
                assert!(s.score() >= 85, "{name}: rada {tip:?} daje {}", s.score());
                assert!(pwr || tip != Tip::Bypass);
            }
            // Zlecenia na RBMK chca drugiego wtrysku, wiec tamten uklad liczylby sie dwa razy.
            if p.spec.tips == 0.0 { out.lock().unwrap().push(quick.score()) }
        }); });
        let out = out.into_inner().unwrap();
        assert_eq!(out.len(), jobs.iter().filter(|j| j.3.spec.tips == 0.0).count());
        assert!(2 * out.iter().filter(|s| **s < 100).count() >= out.len(), "sama ekipa wystarcza zbyt czesto: {out:?}");
    }
    /// Dyzur z nagla awaria od poczatku: suwak idzie za miastem, a po awarii gracz wysyla ekipe i otwiera zawory po tylu minutach.
    fn stormy(base: &Plant, mut s: Shift, act: Option<[f64; 2]>) -> Shift {
        let (mut p, pwr) = (base.clone(), base.spec.primary.is_some());
        let (kind, at) = { let c = s.crisis.as_ref().unwrap(); (c.kind, c.at) };
        let mut order = match kind { Mishap::Grid => [Place::Diesel, Place::Injection], Mishap::Rupture => [Place::Stop, Place::Injection], Mishap::Water => [Place::Feed, Place::Injection] }.into_iter();
        let mut free = 0.0;
        while !s.done && s.wreck.is_none() {
            let k = (p.time * 100.0).round() as u64;
            let t = (p.time - at) / 60.0;
            if p.scram.is_none() && k % 6000 == 0 { p.target = (p.target + 0.5 * (s.demand(p.time) - p.electric) / s.full).clamp(0.05, 1.0) }
            if let Some([crew, open]) = act.filter(|_| t > 0.0 && k % 1000 == 0) {
                // Bez pradu i bez zbiornika z azotem zawory czekaja na diesla, a w PWR z calymi rurami obejscie nic nie daje.
                let ready = kind != Mishap::Grid || !pwr && (p.ac() || p.backup.has(Source::Tank));
                if t >= open && ready { if pwr { (p.bypass_auto, p.bypass_set) = (false, 1.0) } else { (p.blow, p.trucks) = (true, true) } }
                if s.team.is_some() { free = t + 5.0 } else if t >= free.max(crew) { if let Some(to) = order.next() { s.send(to, p.time) } }
            }
            p.step();
            s.step(&mut p, 0.01);
        }
        s
    }
    /// Tabela z docs/archiwum/recenzja-6.md (1.4): drugi wtrysk daje czas, ale nie wygrywa za gracza. Kto nie zrobi nic, nie zalicza zadnej naglej awarii,
    /// a kto wysle ekipe po 5 minutach i otworzy zawory po 8, ma w kazdej co najmniej 85 punktow.
    #[test]
    fn brak_reakcji_nie_ratuje_dobrego_projektu() {
        let mut jobs = vec![];
        for n in [crate::order::CITY, 7, crate::order::CAPITAL] {
            let mut p = crate::order::tests::solved(n).check().plant().unwrap();
            p.run(10.0);
            p.time = 0.0;
            assert!(p.backup.spare, "{n}");
            let (p, mw) = (std::sync::Arc::new(p), crate::order::ORDERS[n].mw);
            let new = |seed: u64| Shift::new(seed, mw).fit(&p.spec);
            if n != crate::order::CITY { for seed in 0..24 { let s = new(seed).risky(seed, &p.spec); if s.crisis.is_some() { jobs.push((format!("{n} los {seed}"), p.clone(), s)) } } }
            // Najtrudniejszy przypadek dla tego testu: noca reaktor ma mniejsza moc, wiec po wylaczeniu grzeje slabiej.
            for &kind in Mishap::list(&p.spec) { jobs.push((format!("{n} noca"), p.clone(), new(7).struck(kind, 6.0 * 3600.0).twice([1.0; 2], p.spec.primary.is_some()))) }
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let bad = std::sync::Mutex::new(vec![]);
        std::thread::scope(|t| for _ in 0..5 { t.spawn(|| while let Some((name, p, s)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let c = s.crisis.as_ref().unwrap();
            let name = format!("{name} {:?} o {}", c.kind, Shift::clock(c.at));
            let [idle, good] = [None, Some([5.0, 8.0])].map(|act| stormy(p, s.clone(), act));
            let left = |s: &Shift| (s.crisis.as_ref().unwrap().bare / 60.0).round();
            println!("{name}: bez reakcji {} (odsloniety {} min, wrak {}, {:?}), uwazny {} (odsloniety {} min)", idle.score(), left(&idle), idle.wreck.is_some(), idle.tip(), good.score(), left(&good));
            if idle.score() >= crate::order::PASS || good.score() < 85 { bad.lock().unwrap().push(name) }
        }); });
        let bad = bad.into_inner().unwrap();
        assert!(bad.is_empty() && jobs.len() > 20, "{bad:#?}");
    }
    /// Doba w jednym bloku Wyspy, od ktorego miasto chce polowy z jej 150 MW. Gracz prowadzi suwak za zapotrzebowaniem i slucha tylko tego, co mowi gra: wysyla ekipe
    /// do zepsutej pompy, wlacza ja po naprawie, a po ostrzezeniu o helu wysyla ekipe po `wait` minutach. `trip`: sam robi SCRAM.
    fn island(p: &mut Plant, mut s: Shift, wait: f64, trip: bool) -> Shift {
        let (mut go, mut back) = (f64::MAX, false);
        while !s.done && s.wreck.is_none() {
            if (p.time * 100.0).round() as u64 % 6000 == 0 {
                p.target = (p.target + 0.5 * (s.demand(p.time) - p.electric) / s.full).clamp(0.05, 1.0);
                match s.stall.as_mut().and_then(|q| q.news.take()) {
                    Some(News::Broke) => {
                        if trip { p.trip(Trip::Manual) }
                        s.send(Place::Pump, p.time);
                    }
                    // Reaktor potrafi stanac, zanim minie minuta miedzy spojrzeniami.
                    Some(News::Stopped) => s.send(Place::Pump, p.time),
                    Some(News::Mended) => back = true,
                    _ => {}
                }
                if back && !p.recirc_on {
                    let n = p.pumps.iter().position(|x| x.of == Circle::Recirc).unwrap();
                    p.press(n);
                }
                if s.thin.take().is_some() { go = p.time + 60.0 * wait }
                if p.time >= go { (go, _) = (f64::MAX, s.send(Place::Helium, p.time)) }
            }
            p.step();
            s.step(p, 0.01);
        }
        println!("{} pkt {:?} {:?}", s.score(), s.lines(), p.events.iter().map(|e| format!("{:.2} {}", e.0 / 3600.0, e.1)).collect::<Vec<_>>());
        s
    }
    fn htr() -> Plant {
        let mut p = crate::order::tests::solved(0).check().plant().unwrap();
        p.run(10.0);
        p.time = 0.0;
        p
    }
    /// Postoj przez dmuchawe liczy sie tak samo bez SCRAM i ze SCRAM, a po naprawie automat wraca do pelnej mocy bez wylaczenia.
    #[test]
    fn dmuchawa_w_htr() {
        let base = &htr();
        std::thread::scope(|t| for (at, trip) in [(1.5, false), (1.5, true), (9.0, false)] { t.spawn(move || {
            let mut p = base.clone();
            let s = Shift::new(7, 75.0).fit(&p.spec).stalled(Circle::Recirc, 0.0, 3600.0 * at);
            let s = island(&mut p, s, 0.0, trip);
            let q = s.stall.as_ref().unwrap();
            assert!(s.score() == 70 && s.scrams == 0 && q.fixed.is_some() && s.spare().unwrap().starts_with("Bez dmuchawy"), "{at} {trip}: {} {:?}", s.score(), s.lines());
            if trip { return }
            // Gracz zostawia moc zadana na 100%.
            p.target = 1.0;
            for h in 1..=4 {
                p.run(3600.0);
                println!("{at} po {h} h: {:.0}% mocy, {:.0} MW, kule {:.0}", 100.0 * p.power() / p.spec.rated, p.electric, p.dry);
            }
            assert!(p.scram.is_none() && p.power() > 0.95 * p.spec.rated, "{at}: {:?}", p.events);
        }); });
    }
    /// Kto wysle ekipe kwadrans po ostrzezeniu o helu, zdazy przed SCRAM. W zdrowym reaktorze ostrzezenia nie ma.
    #[test]
    fn ostrzezenie_o_helu_przychodzi_na_czas() {
        let base = &htr();
        std::thread::scope(|t| for (fault, from) in [(Place::Helium, 2.0), (Place::Helium, 3.0), (Place::Helium, 4.5), (Place::Helium, 11.0), (Place::Blower, 3.0)] { t.spawn(move || {
            let mut p = base.clone();
            let mut s = Shift::new(7, 75.0).fit(&p.spec);
            (s.fault, s.from) = (fault, 3600.0 * from);
            let s = island(&mut p, s, 15.0, false);
            assert_eq!(s.warned, fault == Place::Helium);
            if s.warned { assert!(s.score() >= 90 && s.scrams == 0 && s.fixed.is_some(), "{from}: {}", s.score()) }
        }); });
    }
    /// Objaw nie nazywa winnego, ale zepsute urzadzenie da sie po nim poznac, a przerzucona ekipa nie traci tego, co zrobila.
    #[test]
    fn tablica_awarii_pokazuje_objawy() {
        for (f, kind) in [(Fuel::Bwr, Mishap::Grid), (Fuel::Bwr, Mishap::Rupture), (Fuel::Bwr, Mishap::Water), (Fuel::Pwr, Mishap::Grid), (Fuel::Pwr, Mishap::Rupture)] {
            let mut p = Plan::preset(f).check().plant().unwrap();
            let mut s = Shift::new(1, p.electric).fit(&p.spec).struck(kind, 1.0).twice([0.5; 2], f == Fuel::Pwr);
            while p.time < 60.0 { p.step(); s.step(&mut p, 0.01) }
            let c = s.raging().unwrap();
            let all = s.places();
            assert!(all.len() == 4 && s.board() && c.jobs.iter().all(|j| all.contains(&j.place)));
            let signs: Vec<String> = all.iter().map(|&at| c.sign(at, &p)).collect();
            println!("{f:?} {kind:?} {signs:?}");
            for (at, t) in all.iter().zip(&signs) { assert!(!t.contains("zepsu") && c.span(*at, false, p.time)[0] < c.span(*at, false, p.time)[1], "{at:?} {t}") }
            let (a, b) = (c.jobs[0].place, c.jobs[1].place);
            let full = c.span(a, false, p.time)[1];
            let now = p.time;
            s.send(a, now);
            p.time = now + 13.0 * 60.0;
            s.send(b, p.time);
            let c = s.raging().unwrap();
            assert!(s.team.unwrap().0 == b && (full - c.span(a, false, p.time)[1] - 10.0).abs() < 0.1, "10 minut pracy i 3 minuty drogi");
        }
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
