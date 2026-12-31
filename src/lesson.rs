//! Samouczek: lekcje krok po kroku. Tu jest tresc i warunki zaliczenia, a rysuje to `app`.

use crate::app::{num, sievert, watts, App, FUEL, LEAVE};
use crate::paint::V2;
use crate::hall::Hall;
use crate::plan::{Check, End, Fuel, Item, Kind, Plan, Role};
use crate::plant::bench::{Bench, Rig, BOIL, COLD, FLOW, HOT, PRESS, PUMP, RODS, SIZE, VOID, WATER, WIDE};
use crate::plant::Plant;
use crate::run::Run;
use crate::shift::{Shift, SLACK};
use crate::pilot::{rehearse, Program};
use crate::tr::{english, tr};
use crate::trial::Case;
use Goal::*;

// Nowe lekcje, po jednym pliku na rozdzial. Kazda jest stala typu `Course`, wpisana na koniec `COURSES` i do `CHAPTERS`.
#[path = "lesson_parts.rs"]
mod parts;
#[path = "lesson_types.rs"]
mod types;
#[path = "lesson_accidents.rs"]
mod accidents;
#[path = "lesson_rescue.rs"]
mod rescue;
#[path = "lesson_fuel.rs"]
mod uranium;
#[path = "lesson_hall.rs"]
mod crane;
#[path = "lesson_tanks.rs"]
mod tanks;
#[path = "lesson_units.rs"]
mod units;
#[path = "lesson_build.rs"]
mod build;
#[path = "lesson_faults.rs"]
mod faults;
#[path = "lesson_leaks.rs"]
mod leaks;
#[path = "lesson_more.rs"]
mod more;
#[path = "lesson_orders.rs"]
mod orders;
#[path = "lesson_bigger.rs"]
mod bigger;
#[path = "lesson_code.rs"]
mod code;
#[path = "lesson_memory.rs"]
mod memory;
#[path = "lesson_rods.rs"]
mod rods;
#[path = "lesson_shifts.rs"]
mod shifts;
#[path = "lesson_blocks.rs"]
mod blocks;
#[path = "lesson_spares.rs"]
mod spares;
pub use blocks::settle;
#[path = "lesson_same.rs"]
mod same;
#[path = "lesson_inject.rs"]
mod inject;
#[path = "lesson_rocket.rs"]
mod rocket;
#[path = "lesson_engine.rs"]
mod engine;
#[path = "lesson_vacuum.rs"]
mod vacuum;
#[path = "lesson_dark.rs"]
mod dark;
#[path = "lesson_deep.rs"]
mod deep;
#[path = "lesson_boron.rs"]
mod boron;
#[path = "lesson_fork.rs"]
mod fork;
#[path = "lesson_heater.rs"]
mod heater;
#[path = "lesson_stage.rs"]
mod stage;
#[path = "lesson_wet.rs"]
mod wet;
#[path = "lesson_solo.rs"]
mod solo;
#[path = "lesson_small.rs"]
mod small;
#[path = "lesson_flow.rs"]
mod stream;

/// Przylacze w projekcie: rodzaj elementu i numer przylacza.
pub type Spot = (Kind, usize);
/// Zamiast zalaman rury: ma isc tak jak we wzorze.
const TRACK: &[V2] = &[[f32::INFINITY; 2]];

pub enum Goal {
    /// Postaw element.
    Place(Kind),
    /// Narysuj sciane naczynia: 0 dno, 1 lewa, 2 prawa.
    Wall(usize),
    /// Poprowadz rure i ewentualne zalamania po drodze. Konce sa podane tak, jak plynie woda.
    Join(Role, Spot, Spot, &'static [V2]),
    /// Poprowadz odnoge: czym jest, od jakiej rury i w ktorym miejscu odchodzi, dokad dochodzi i ktoredy. Tylko w tym kroku lekcji
    /// rura moze zaczac sie albo skonczyc na innej rurze.
    Fork(Role, Role, V2, Spot, &'static [V2]),
    /// Wstaw armature w rure.
    Gear(Kind, Role),
    Start,
    /// Cos do zrobienia w czasie pracy: podswietlony przycisk i warunek. Gdy przyciskiem jest tempo, zostaje czekac.
    Do(&'static str, fn(&App) -> bool),
    /// Suwak do ustawienia: ktory, co teraz pokazuje i jaki zakres wystarczy. Srodkowa liczba to cel, do ktorego suwak doskakuje.
    Set(&'static str, fn(&Run) -> f64, [f64; 3]),
    /// Do przeczytania: idzie dalej po kliknieciu.
    Read,
    /// Zadanie w warsztacie albo w projekcie: dowolna droga do celu.
    Try(fn(&App) -> bool),
    /// Przesun element w zaznaczone miejsce, nad fale.
    Lift(Kind),
    /// Przesun pompe w tej rurze o tyle w pionie od wzoru: ujemna liczba to w gore, poza zasieg wody, a zero z powrotem do niej.
    /// Jak przy `Pick`, nastepny taki krok moze to zmienic.
    Move(Role, f32),
    /// Zmien wymiar elementu suwakiem: element, suwak i zakres [m]. Srodkowa liczba to cel, do ktorego suwak doskakuje.
    Tune(Kind, &'static str, [f32; 3]),
    /// Zmien wydajnosc pompy w tej rurze: zakres [czesc wzorcowej] i w srodku cel, do ktorego suwak doskakuje.
    Boost(Role, [f32; 3]),
    /// Ustaw cos w panelu elementu: element, kontrolka i warunek. W przeciwienstwie do budowy nastepny taki krok moze to zmienic.
    Pick(Kind, &'static str, fn(&Item) -> bool),
    /// Usun element. Jak przy `Pick`, nastepny krok moze to zmienic.
    Drop(Kind),
    /// Dostaw element gdziekolwiek. Tez nie jest pilnowany do konca lekcji.
    Add(Kind),
    /// Praca w hali paliwa: warunek i to, co z tego stanu hali trzeba zrobic dalej.
    Crane(fn(&App) -> bool, fn(&Hall, &Plant) -> To),
    /// Zmien program w edytorze: polecenie pod strona i warunek.
    Write(&'static str, fn(&App) -> bool),
    /// Zmien program i uruchom go. Warunek mowi, co ma wyjsc z proby na sucho, wiec dziala kazdy program, ktory to robi.
    Fly(&'static str, fn(&Dry) -> bool),
}

/// Jak program wypadl na sucho.
#[derive(Default)]
pub struct Dry {
    pub text: String,
    /// Ile pradu daje miastu, ktore chce 50% i 80%, i temu, ktore chce 55%, gdy turbina oddaje za malo. Po bledzie zera.
    pub gives: [f64; 3],
    /// Czy moc dalej skacze, choc miasto chce caly czas tyle samo.
    pub sways: bool,
    /// Czy `print` wypisuje zapotrzebowanie i czy wypisuje to, ile brakuje [MW].
    pub asks: bool,
    pub lacks: bool,
    /// Co robi z ukladem chlodzenia skraplacza i kiedy wzywa ekipe: do lekcji o `if`.
    pub eyes: code::Eyes,
    /// Czy umie pamietac i czy sam poprowadzi noc: do lekcji o pamieci.
    pub memory: memory::Memory,
}
impl Dry {
    pub fn new(text: &str, p: &Plant) -> Self {
        let [a, b, c] = [(0.5, 1.0), (0.8, 1.0), (0.55, WEAK)].map(|(want, yields)| rehearse(text, p, want, yields).unwrap_or_default());
        let says = |lines: &[String], mw: f64| lines.iter().flat_map(|t| t.split_whitespace()).filter_map(|w| w.parse::<f64>().ok()).any(|v| (v - mw * p.full).abs() < 0.01 * p.full);
        Dry { text: text.into(), gives: [a.0, b.0, c.0], sways: a.1.max(b.1).max(c.1) > SLACK, asks: says(&a.2, 0.5) && says(&b.2, 0.8), lacks: says(&c.2, 0.55 - c.0), eyes: code::Eyes::new(text, p), memory: memory::Memory::new(p) }
    }
}
/// Tyle pradu zostaje, gdy zawor obejscia sie nie domyka, tak jak w lekcji.
const WEAK: f64 = 0.78;

/// Nastepny ruch w hali paliwa.
pub enum To {
    Spot(crate::hall::Spot),
    Press(&'static str),
    /// Hak pracuje albo cos sie dzieje samo.
    Wait,
    /// Cos poszlo inaczej: wyjasnienie i przycisk, ktory to naprawi (pusty, gdy wystarczy poczekac).
    Slip(&'static str, &'static str),
}

/// Co musi dzialac w tym kroku: kiedy jest zle, co o tym napisac i ktora kontrolka to naprawi.
type Need = (fn(&Plant) -> bool, &'static str, &'static str);
/// Nastepny ruch w zadaniu z kilkoma ruchami: kontrolka i tekst.
type Guide = fn(&Run) -> (&'static str, &'static str);

/// Wskazniki na karcie lekcji: na telefonie panel z pomiarami jest schowany.
type Show = fn(&Run) -> Vec<(&'static str, String)>;

pub struct Step {
    pub title: &'static str,
    pub text: &'static str,
    pub goal: Goal,
    /// Ile poprzednich krokow musi byc dalej spelnionych. Gdy gracz ktorys cofnie, lekcja do niego wraca.
    hold: usize,
    /// Wylaczenie reaktora psuje ten krok.
    calm: bool,
    pub show: Option<Show>,
    /// Krok zaczyna sie z zatrzymanym czasem.
    pub halt: bool,
    /// Krok pokazuje pierwsze sekundy po uruchomieniu, ktore zwykle mijaja przed pierwszym obrazem.
    pub raw: bool,
    /// Krok uruchamia elektrownie od nowa i do niego wraca lekcja, gdy dalej cos sie zepsuje.
    fresh: bool,
    /// Podpowiedz do zadania: kontrolka do podswietlenia i tekst.
    pub hint: Option<(&'static str, &'static str)>,
    /// Co na poczatku kroku zrobila za gracza zaloga.
    pub crew: Option<fn(&mut Run)>,
    /// Podpowiedz, ktora zmienia sie z kazdym ruchem.
    guide: Option<Guide>,
    needs: &'static [Need],
    /// To samo w projekcie: co poszlo nie tak i ktora kontrolka to naprawi.
    advice: Option<fn(&App) -> Option<(&'static str, &'static str)>>,
    /// Program, od ktorego zaczyna sie krok, po polsku i po angielsku.
    pub code: Option<&'static [&'static str; 2]>,
    /// Elektrownia, w ktorej dzieje sie lekcja od tego kroku: kazde uruchomienie stawia ja od nowa.
    site: Option<fn() -> Plan>,
}

pub struct Course {
    pub name: &'static str,
    pub about: &'static str,
    pub fuel: Fuel,
    /// Co jest na kartce na poczatku.
    given: Given,
    /// Wylaczenie reaktora psuje te lekcje.
    calm: bool,
    /// Zniszczenie reaktora jest czescia tej lekcji.
    pub rough: bool,
    pub steps: &'static [Step],
    pub end: &'static str,
}

impl Course {
    /// Czy lekcja uczy zabezpieczen: wtedy sa na liscie elementow, a obok sprawdzenia projektu jest przycisk prob.
    pub fn guards(&self) -> bool {
        self.steps.iter().any(|s| matches!(s.goal, Place(Kind::Diesel | Kind::Battery | Kind::Accumulator | Kind::Filter) | Do("Próby awarii" | "Odbiór", _)))
    }
    /// Czy lekcja prosi gdzies o ten przycisk.
    pub fn uses(&self, name: &str) -> bool {
        self.steps.iter().any(|s| s.goal.asks(name))
    }
    /// Czy zadania tej lekcji rozwiazuje sie w projekcie, a nie w pracujacej elektrowni.
    pub fn design(&self) -> bool {
        self.guards() || self.uses("Projekt")
    }
    /// Lekcja w hali paliwa: tylko w niej jest wejscie do hali.
    pub fn crane(&self) -> bool {
        self.steps.iter().any(|s| matches!(s.goal, Crane(..)))
    }
    /// Niby-dyzur, jezeli to lekcja o dyzurze.
    pub fn duty(&self, p: &mut Plant) -> Option<Shift> {
        match self.given { Given::Shift(fault) if shifts::ours(fault) => Some(shifts::post(p, fault)), Given::Shift(fault) => Some(Shift::drill(p.electric, fault)), Given::Night => Some(Shift::night(p)), Given::Evening => Some(Shift::evening(p)), Given::Twins => Some(blocks::post()), Given::Purse(..) => Some(spares::post(p)), Given::Crisis(_) => Some(same::post(p)), Given::Stuck(_) => Some(inject::post(p)), Given::Post(begin) | Given::Watch(_, begin) => Some(begin(p)), _ => None }
    }
    /// Lekcja o dwoch blokach: obok rysunku czeka drugi taki sam.
    pub fn twins(&self) -> bool {
        matches!(self.given, Given::Twins)
    }
    /// Lekcja dodatkowa, tak jak zlecenie, do ktorego przygotowuje: nie liczy sie do rozdzialu, a gra sama do niej nie prowadzi.
    pub fn extra(&self) -> bool {
        self.twins()
    }
    /// Lekcja programowania: tylko w niej jest strona programu.
    pub fn codes(&self) -> bool {
        self.steps.iter().any(|s| s.goal.codes())
    }
    /// Zlecenie na niby: ta sama cena i ten sam odbior, ale nic sie nie zapisuje.
    pub fn order(&self) -> Option<usize> {
        match self.given { Given::Order(n) => Some(n), _ => None }
    }
}

/// Przycisk, ktory wypuszcza gaz z obudowy.
const VENT: &str = "Upust gazu z obudowy";

/// Rury obiegu pierwotnego, ktore gracz prowadzi sam.
const LOOP: [Role; 3] = [Role::HotLeg, Role::ColdLeg, Role::Surge];

enum Given {
    Nothing,
    /// Pusta kartka w skali czajnika.
    Kettle,
    /// Sama turbina z generatorem.
    Turbine,
    /// Maszynownia i obudowa, bez reaktora.
    Machines,
    /// Reaktor i maszynownia, bez obiegu miedzy nimi.
    Loop,
    All,
    /// Gotowa elektrownia, a w czasie pracy cwiczebny dyzur z ta usterka.
    Shift(crate::shift::Place),
    /// Gotowa elektrownia i noc, w ktorej miasto chce malo pradu.
    Night,
    /// Gotowa elektrownia i wieczor, w ktorym miasto zasypia.
    Evening,
    /// Gotowa elektrownia i dyzur, ktory uklada sama lekcja.
    Post(fn(&mut Plant) -> Shift),
    /// To samo w tej elektrowni.
    Watch(fn() -> Plan, fn(&mut Plant) -> Shift),
    /// Dwie gotowe elektrownie dla jednego miasta i wspolny dyzur.
    Twins,
    /// Ta elektrownia i dyzur, na ktorym kroki lekcji wywoluja nagla awarie.
    Crisis(fn() -> Plan),
    /// To samo, ale kroki lekcji rozrywaja rure i psuja wtrysk.
    Stuck(fn() -> Plan),
    /// Ta gotowa elektrownia, inna niz `fuel`, bo lekcja potem z niej wychodzi.
    Ready(fn() -> Plan),
    /// Gotowiec z tego zlecenia.
    Order(usize),
    /// Gotowa elektrownia bez tych elementow i ich rur, a takze bez rur, ktore gracz ma polozyc sam; wzorem jest cala.
    Less(fn() -> Plan, &'static [Kind]),
    /// Gotowa elektrownia do poprawienia; wzorem jest poprawiona.
    Fix(fn() -> Plan),
    /// Ta elektrownia i tyle mln zl na nowe pompy.
    Purse(fn() -> Plan, f64),
    /// Warsztat: jeden element, a reszta magiczna.
    Bench(Rig),
}

const fn s(title: &'static str, text: &'static str, goal: Goal) -> Step {
    Step { title, text, goal, hold: 0, calm: false, show: None, halt: false, raw: false, fresh: false, hint: None, crew: None, guide: None, needs: &[], advice: None, code: None, site: None }
}
impl Step {
    const fn hold(self, hold: usize) -> Step {
        Step { hold, ..self }
    }
    const fn calm(self) -> Step {
        Step { calm: true, ..self }
    }
    const fn show(self, f: Show) -> Step {
        Step { show: Some(f), ..self }
    }
    const fn halt(self) -> Step {
        Step { halt: true, ..self }
    }
    const fn raw(self) -> Step {
        Step { raw: true, ..self }
    }
    const fn fresh(self) -> Step {
        Step { fresh: true, ..self }
    }
    const fn hint(self, name: &'static str, text: &'static str) -> Step {
        Step { hint: Some((name, text)), ..self }
    }
    const fn guide(self, f: Guide) -> Step {
        Step { guide: Some(f), ..self }
    }
    const fn needs(self, needs: &'static [Need]) -> Step {
        Step { needs, ..self }
    }
    const fn advice(self, f: fn(&App) -> Option<(&'static str, &'static str)>) -> Step {
        Step { advice: Some(f), ..self }
    }
    const fn code(self, code: &'static [&'static str; 2]) -> Step {
        Step { code: Some(code), ..self }
    }
    const fn site(self, make: fn() -> Plan) -> Step {
        Step { site: Some(make), ..self }
    }
    /// Czy to zadanie z podpowiedzia.
    pub fn quiz(&self) -> bool {
        self.hint.is_some() || self.guide.is_some()
    }
    /// Podpowiedz na teraz.
    pub fn tip(&self, a: &App) -> Option<(&'static str, &'static str)> {
        self.hint.or_else(|| Some(self.guide?(a.run.as_ref()?)))
    }
}

fn plant(a: &App, f: impl Fn(&Plant) -> bool) -> bool {
    a.run.as_ref().is_some_and(|r| f(&r.plant))
}
fn stage(a: &App, n: usize) -> bool {
    a.run.as_ref().and_then(|r| r.steps).is_some_and(|s| s[n])
}
fn mw(v: f64) -> String {
    let (v, u) = watts(v);
    format!("{v} {u}")
}
fn deg(v: f64) -> String {
    format!("{} °C", num(v, 0))
}
fn percent(v: f64) -> String {
    format!("{}%", num(100.0 * v, 0))
}
/// Woda i to, ile brakuje jej do odsloniecia rdzenia.
fn depth(r: &Run) -> Vec<(&'static str, String)> {
    let m = |v: f64| format!("{} m", num(v, 1));
    vec![("Poziom wody", m(r.plant.level())), ("Czubek rdzenia", m(r.plant.spec.core[1]))]
}
fn heats(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Temperatura źródła", deg(r.plant.fuel)), ("Temperatura wody", deg(r.plant.vessel.s.t))]
}
fn reactor(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power()))]
}
/// Nastawiona temperatura zrodla; przy nastawianiu mocy tego suwaka nie ma, wiec zaden zakres nie pasuje.
fn warmth(r: &Run) -> f64 {
    if r.plant.by_power { f64::NAN } else { r.plant.heat_set }
}

fn xenon(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ksenon w paliwie", format!("{} pcm", num(r.plant.poisoning() * 1.0e5, 0)))]
}
fn fuel(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Pręty wsunięte", percent(r.plant.rods)), ("Paliwa zostało na ok.", format!("{} {}", num(r.plant.left(), 0), tr("dni")))]
}
fn ball(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Najgorętsza kula", deg(r.plant.dry))]
}
/// Warunek w warsztacie.
fn bench(a: &App, f: impl Fn(&Bench, &Plant) -> bool) -> bool {
    a.run.as_ref().is_some_and(|r| r.bench.as_ref().is_some_and(|b| f(b, &r.plant)))
}
fn dial<const N: usize>(r: &Run) -> f64 {
    r.bench.as_ref().map_or(f64::NAN, |b| b.dial(N))
}

/// Rozdzialy na liscie i ich lekcje po kolei. Na komputerze miesci sie dziewiec lekcji w rozdziale.
/// Numery lekcji sa zapisane u graczy, wiec nowe dochodza na koncu tablicy.
pub const CHAPTERS: [(&str, &[usize]); 14] = [
    ("Od czajnika do prądu", &[6, 7, 9, 10, 0, 8, 1, 2, 3]),
    ("Części elektrowni", &[39, 24, 40, 25, 52, 26, 27, 92, 70]),
    ("Rodzaje reaktorów", &[14, 5, 15, 16, 13, 17]),
    ("Budowa reaktorów", &[87, 37, 38, 43, 41, 42, 44]),
    ("Większa elektrownia", &[28, 57, 93, 88, 89]),
    ("Paliwo", &[11, 12, 30, 31, 32, 33, 81]),
    ("Wycieki", &[49, 18, 45, 50, 19, 34, 35, 36, 53]),
    ("Awarie", &[4, 46, 78, 47, 51, 54, 90, 91]),
    ("Pręty", &[48, 69, 61, 62, 80]),
    ("Wtrysk i pompy", &[82, 84, 83]),
    ("Praca dla miasta", &[55, 58, 56, 94, 23, 63, 64, 68, 67]),
    ("Programowanie", &[59, 60, 65, 66, 85, 86]),
    ("Wielkie wypadki", &[20, 21, 71, 29, 22, 79]),
    ("Kosmos", &[72, 73, 74, 75, 77, 76]),
];
/// Wszystkie lekcje w kolejnosci z listy.
pub fn order() -> impl Iterator<Item = usize> {
    CHAPTERS.iter().flat_map(|c| c.1.iter().copied())
}

pub static COURSES: [Course; 95] = [
    Course {
        name: "Zbuduj pierwszy reaktor",
        about: "Od pustej kartki do działającego reaktora w basenie.",
        fuel: Fuel::Pool,
        given: Given::Nothing,
        calm: true,
        rough: false,
        steps: &[
            s("Postaw basen", "Zaczynamy od najbezpieczniejszego reaktora: rdzenia pod wodą. Najpierw sam basen.", Place(Kind::Pool)),
            s("Wstaw rdzeń", "W rdzeniu pękają atomy uranu i powstaje ciepło. Kilka metrów wody nad nim zatrzyma promieniowanie.", Place(Kind::Core)),
            s("Postaw wymiennik ciepła", "Woda z basenu dotyka paliwa, więc nie wolno jej wypuścić na zewnątrz. W wymienniku odda ciepło drugiej wodzie, ale się z nią nie zmiesza.", Place(Kind::Exchanger)),
            s("Postaw chłodnię", "Tu ciepło ucieka do powietrza.", Place(Kind::Tower)),
            s("Poprowadź rurę z basenu", "Ciepła woda zbiera się u góry basenu, dlatego stąd płynie do wymiennika.", Join(Role::PoolOut, (Kind::Pool, 0), (Kind::Exchanger, 0), &[])),
            s("Wstaw pompę w rurę", "Sama rura nie wystarczy, coś musi pchać wodę. Strzałka na pompie pokazuje, dokąd woda płynie.", Gear(Kind::Pump, Role::PoolOut)),
            s("Poprowadź rurę powrotną", "Ochłodzona woda wchodzi do basenu wysoko nad rdzeniem i dopiero w nim schodzi rurą na dno. Gdyby coś pękło, rdzeń zostanie pod wodą.", Join(Role::PoolIn, (Kind::Exchanger, 1), (Kind::Pool, 1), &[])),
            s("Połącz wymiennik z chłodnią", "To już drugi obieg, z czystą wodą. Zabierze ciepło z wymiennika do chłodni.", Join(Role::Hot, (Kind::Exchanger, 2), (Kind::Tower, 0), &[])),
            s("Zamknij drugi obieg", "Zimna woda wraca z dołu chłodni do wymiennika.", Join(Role::Cold, (Kind::Tower, 1), (Kind::Exchanger, 3), &[[740.0, 420.0]])),
            s("Wstaw drugą pompę", "Każdy obieg potrzebuje własnej pompy.", Gear(Kind::Pump, Role::Cold)),
            s("Uruchom reaktor", "Oba obiegi są zamknięte i każdy ma pompę. Można ruszać.", Start),
            s("Zatrzymaj chłodzenie", "Działa! Zobaczmy, po co były te wszystkie rury. Zatrzymaj pompę, która tłoczy wodę z chłodni.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))),
            s("Poczekaj, aż woda się nagrzeje", "Rdzeń dalej grzeje, a nikt nie zabiera ciepła. Wody jest dużo, więc robi się cieplejsza powoli i masz dużo czasu na reakcję.", Do("60×", |a| plant(a, |p| p.vessel.s.t > 40.0)))
                .hold(1).show(|r| vec![("Temperatura wody", format!("{} / 40 °C", num(r.plant.vessel.s.t, 0)))]),
            s("Włącz chłodzenie", "Woda ma już ponad 40 °C. Włącz pompę z powrotem, a basen znów zacznie stygnąć.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set > 0.0))),
        ],
        end: "To cała zasada: rdzeń grzeje wodę, a obiegi zabierają ciepło. Każda elektrownia atomowa robi to samo, tylko goręcej.",
    },
    Course {
        name: "Naucz się sterować",
        about: "Pręty, SCRAM i ciepło, którego nie da się wyłączyć.",
        fuel: Fuel::Pool,
        given: Given::All,
        calm: false,
        rough: false,
        steps: &[
            s("Uruchom reaktor", "To ten sam reaktor w basenie, już gotowy.", Start),
            s("Sprawdź, skąd są liczby", "Każdy wskaźnik umie pokazać, jak go policzono. Zacznij od poziomu wody.", Do("Poziom wody", |a| a.topic == 3)),
            s("Przeczytaj wzór", "Pod wskaźnikami jest teraz wzór, a niżej ten sam wzór z liczbami z tej chwili. Tak działa każdy wskaźnik.", Read),
            s("Wyłącz reaktor", "Neutrony rozbijają atomy uranu, a z każdego wylatują następne neutrony. SCRAM wrzuca do rdzenia wszystkie pręty. One łapią neutrony i reakcja gaśnie.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))),
            s("Spójrz na moc", "Reakcja ustała, a moc nie spadła do zera. Resztki rozbitych atomów dalej się rozpadają i grzeją. Dlatego wyłączony reaktor też trzeba chłodzić.", Read).show(reactor),
            s("Skasuj SCRAM", "Pręty są na dole, więc można zaczynać od nowa. Ten sam przycisk zdejmuje blokadę.", Do("Skasuj SCRAM", |a| plant(a, |p| p.scram.is_none()))),
            s("Wyłącz automat", "Dotąd prętami ruszał automat. Teraz twoja kolej.", Do("Automat", |a| plant(a, |p| !p.auto))).hold(1),
            s("Wysuń pręty", "Im głębiej siedzą pręty, tym więcej neutronów łapią. Ustaw mniej więcej 36%.", Set("Pręty wsunięte", |r| r.rods_goal, [0.27, 0.36, 0.45])).hold(1),
            s("Poczekaj na moc", "Pręty jadą powoli, a moc rośnie z opóźnieniem.", Do("1×", |a| plant(a, |p| p.scram.is_none() && p.power() > 0.85 * p.spec.rated)))
                .hold(2).show(|r| vec![("Pręty wsunięte", percent(r.plant.rods)), ("Moc reaktora", mw(r.plant.power()))]),
            s("Zauważ, że moc staje sama", "Moc podskoczyła, ale zaraz sama opadnie. Gorące paliwo łapie więcej neutronów i hamuje reakcję. To najważniejszy bezpiecznik tego reaktora.", Read).show(reactor),
            s("Wyrwij pręt", "Sprawdźmy ten hamulec w najgorszym wypadku: pręt nagle wylatuje z rdzenia.", Do("Wyrwany pręt", |a| plant(a, |p| p.core.pulled.is_some() && p.peak > 20.0 * p.spec.rated))),
            s("Zobacz, jak wysoko skoczyła moc", "Moc skoczyła ponad sto razy i zgasła w ułamku sekundy. Zatrzymało ją rozgrzane paliwo, a nie pręty.", Read)
                .show(|r| vec![("Najwyższa moc", mw(r.plant.peak)), ("Moc reaktora", mw(r.plant.power()))]),
        ],
        end: "Umiesz już wyłączyć reaktor i ruszyć go od nowa. Nie każdy ma taki hamulec w paliwie: porównaj małą elektrownię wojskową (SL-1).",
    },
    Course {
        name: "Zbuduj elektrownię",
        about: "Dokładasz reaktor do turbiny i podłączasz zabezpieczenia.",
        fuel: Fuel::Bwr,
        given: Given::Machines,
        calm: false,
        rough: false,
        steps: &[
            s("Postaw zbiornik ciśnieniowy", "Turbina, skraplacz i chłodnia już stoją. Brakuje reaktora. Zbiornik musi stać w obudowie bezpieczeństwa, która zatrzyma wyciek.", Place(Kind::Vessel)),
            s("Wstaw rdzeń", "Rdzeń musi być głęboko pod wodą. W tym reaktorze woda ma wrzeć: para zbierze się nad nią.", Place(Kind::Core)),
            s("Poprowadź parę do turbiny", "Para wychodzi wierzchem zbiornika. Ma 70 barów, czyli 70 razy wyższe ciśnienie niż powietrze wokół nas. Zakręci wałem i generatorem.", Join(Role::Main, (Kind::Vessel, 0), (Kind::Turbine, 0), &[[210.0, 70.0]])),
            s("Wstaw zawór na rurze parowej", "Gdy rura pęknie za zaworem, zamkniesz go i para przestanie uciekać.", Gear(Kind::Valve, Role::Main)),
            s("Zawróć wodę do reaktora", "W skraplaczu para znów staje się wodą. Z jego dna wraca do zbiornika, żeby krążyć w kółko.", Join(Role::Feed, (Kind::Condenser, 1), (Kind::Vessel, 2), &[])),
            s("Wstaw pompę zasilającą", "W skraplaczu jest prawie próżnia, a w reaktorze 70 barów. Bez pompy woda nie wróci.", Gear(Kind::Pump, Role::Feed)),
            s("Dodaj drogę ucieczki pary", "Elektrownia by już ruszyła, ale bez zabezpieczeń. Gdy ciśnienie będzie za duże, para ucieknie tędy do wody na dnie obudowy.", Join(Role::Relief, (Kind::Vessel, 1), (Kind::Containment, 0), &[])),
            s("Wstaw zawór bezpieczeństwa", "Otworzy się sam, gdy ciśnienie będzie za duże. Bez niego mógłby pęknąć zbiornik.", Gear(Kind::Relief, Role::Relief)),
            s("Dodaj obejście turbiny", "Gdy turbina nagle stanie, para musi mieć dokąd pójść. Ta odnoga od rury parowej prowadzi ją prosto do skraplacza. Odchodzi za zaworem, więc zamknięty zawór odetnie też ją.", Fork(Role::Bypass, Role::Main, fork::SPOT, fork::DOOR, fork::TURNS)),
            s("Wstaw zawór na obejściu", "Zwykle jest zamknięty. Gdy turbina stanie, automat go otworzy i para pójdzie bokiem.", Gear(Kind::Valve, Role::Bypass)),
            s("Postaw zbiornik wtrysku", "To zapas zimnej wody na wypadek, gdy w reaktorze zacznie jej brakować. Stoi na zewnątrz obudowy.", Place(Kind::Injection)),
            s("Podłącz wtrysk", "Zapas musi mieć własną drogę do reaktora, z lewej strony zbiornika.", Join(Role::Injection, (Kind::Injection, 0), (Kind::Vessel, 3), TRACK)),
            s("Wstaw pompę wtrysku", "W reaktorze jest 70 barów, więc woda sama tam nie wejdzie. Pompa stoi nisko, żeby woda ze zbiornika spływała do niej sama. Rusza dopiero w awarii.", Gear(Kind::Pump, Role::Injection)),
            s("Wstaw zawór wtrysku", "Na co dzień jest zamknięty i nie wpuszcza gorącej wody z reaktora do zbiornika. Otwiera się razem z pompą.", Gear(Kind::Valve, Role::Injection)),
            s("Uruchom elektrownię", "Wszystkie zabezpieczenia są na miejscu.", Start),
            // Bez WebGPU nie ma widoku realistycznego.
            s("Obejrzyj swoje dzieło", "Prąd już płynie do sieci. Zobacz, jak ta elektrownia wygląda naprawdę.", Do("Realistyczny", |a| a.real || a.flat || a.deep())).show(|r| vec![("Moc generatora", mw(r.plant.electric))]),
        ],
        end: "Prądu jest około trzech razy mniej niż ciepła z rdzenia. Reszta ucieka chłodnią i żadna elektrownia cieplna tego nie uniknie.",
    },
    Course {
        name: "Rozruch od zera",
        about: "Od zimnego reaktora do prądu w sieci.",
        fuel: Fuel::Bwr,
        given: Given::All,
        calm: true,
        rough: false,
        steps: &[
            s("Uruchom elektrownię", "Gra zaczyna od razu od pełnej mocy. Za chwilę cofniemy się do prawdziwego początku.", Start),
            s("Zacznij od zimnego reaktora", "Teraz wszystkie pręty będą wsunięte, a woda chłodna.", Do("Rozruch", |a| a.run.as_ref().is_some_and(|r| r.steps.is_some()))),
            s("Poczekaj na reakcję łańcuchową", "Automat wyciąga pręty po kawałku. Póki bilans neutronów jest na minusie, reakcja gaśnie. Gdy wyjdzie nad zero, zacznie podtrzymywać się sama.", Do("60×", |a| stage(a, 0))).hold(1)
                .show(|r| vec![("Pręty wsunięte", percent(r.plant.rods)), ("Bilans na 100 000 neutronów", num(r.plant.rho * 1.0e5, 0))]),
            s("Rozgrzej reaktor", "Gruba stal musi grzać się równo, najwyżej 55 °C na godzinę. Dlatego potrwa to kilka godzin.", Do("600×", |a| stage(a, 1)))
                .hold(2).show(|r| vec![("Temperatura wody", deg(r.plant.vessel.s.t)), ("Ciśnienie", format!("{} / {} bar", num(r.plant.pressure(), 0), num(r.plant.spec.pressure, 0)))]),
            s("Włącz turbinę", "Ciśnienie jest gotowe. Wpuść parę na łopatki.", Do("Turbina", |a| plant(a, |p| p.turbine_on))).hold(3),
            s("Poczekaj na pełne obroty", "Wał rozpędza się dziesięć minut. Generator musi kręcić się dokładnie w rytmie sieci.", Do("60×", |a| stage(a, 2)))
                .hold(4).show(|r| vec![("Obroty turbiny", percent(r.plant.speed))]),
            s("Połącz się z siecią", "Obroty się zgadzają. W grze wystarczy jeden przycisk. W prawdziwej elektrowni generator trzeba najpierw rozpędzić tak, żeby pracował dokładnie w takt z siecią, i dopiero wtedy go podłączyć. Podłączony nie w takt mógłby się poważnie uszkodzić, dlatego automat odciąłby wtedy turbinę.", Do("Sieć", |a| plant(a, |p| p.grid))).hold(5),
            s("Dojdź do pełnej mocy", "Automat podnosi moc reaktora, a za nią rośnie prąd.", Do("60×", |a| stage(a, 4)))
                .hold(6).show(|r| vec![("Moc reaktora", mw(r.plant.power())), ("Moc generatora", mw(r.plant.electric))]),
        ],
        end: "Elektrownia pracuje pełną mocą. Prawdziwy rozruch wygląda podobnie i zajmuje od jednego do kilku dni.",
    },
    Course {
        name: "Uratuj rdzeń",
        about: "Reaktor traci wodę, a ty masz kilka minut.",
        fuel: Fuel::Bwr,
        given: Given::All,
        calm: false,
        rough: false,
        steps: &[
            s("Uruchom elektrownię", "Zepsujemy ją celowo, żeby zobaczyć, co naprawdę grozi reaktorowi.", Start),
            s("Wyłącz wtrysk awaryjny", "Sam dolałby wody i uratował reaktor za ciebie.", Do("Wtrysk awaryjny", |a| plant(a, |p| !p.injection_ok))),
            s("Zatrzymaj pompę zasilającą", "Para dalej będzie odpływać do turbiny, a woda przestanie wracać.", Do("Pompa zasilająca", |a| plant(a, |p| !p.feed_on))).hold(1).show(depth),
            s("Obserwuj poziom wody", "Przy niskim poziomie reaktor sam zrobi SCRAM. Reakcja ustanie, ale paliwo dalej będzie gotować wodę.", Do("10×", |a| plant(a, |p| p.scram.is_some() && p.level() < 0.665 * p.spec.level))).hold(2).show(depth),
            s("Dolej wody!", "Zatrzymaliśmy czas. Gdyby płynął, za niecałe trzy minuty rdzeń zacząłby wystawać z wody.", Do("Pompa zasilająca", |a| plant(a, |p| p.feed_on))).halt().show(depth),
            s("Włącz też wtrysk", "Zabezpieczenia mają być zawsze gotowe.", Do("Wtrysk awaryjny", |a| plant(a, |p| p.injection_ok))).hold(1).show(depth),
            s("Poczekaj, aż woda wróci", "Puść czas i zobacz, jak zimna woda znów przykrywa rdzeń z zapasem.", Do("10×", |a| plant(a, |p| p.level() > 0.8 * p.spec.level))).hold(2).show(depth),
        ],
        end: "Rdzeń jest cały. W Three Mile Island i w Fukushimie zabrakło właśnie wody po wyłączeniu reaktora. Oba wypadki mają tu własne lekcje.",
    },
    Course {
        name: "Bor, hamulec w wodzie",
        about: "Po co w wodzie reaktora PWR jest bor.",
        fuel: Fuel::Pwr,
        given: Given::All,
        calm: true,
        rough: false,
        steps: &[
            s("Uruchom elektrownię", "To PWR, najczęstszy typ reaktora. Moc hamują w nim dwie rzeczy: pręty i bor rozpuszczony w wodzie.", Start),
            s("Sprawdź, ile jest boru", "Bor to pierwiastek, który łapie neutrony, tak jak pręty.", Do("Bor w wodzie", |a| a.topic == 8)),
            s("Zobacz, czym bor różni się od prętów", "Pręt działa tam, gdzie siedzi, a bor jest w całej wodzie naraz. Jednostka ppm to gram boru na tonę wody.", Read).show(|r| vec![("Bor w wodzie", format!("{} ppm", num(r.plant.boron, 0)))]),
            s("Przejmij bor", "Dotąd stężenia pilnował automat. Teraz twoja kolej.", Do("Automat boru", |a| plant(a, |p| !p.boron_auto))),
            // Powyzej 870 ppm prety wychodza do konca i moc spada, dlatego suwak doskakuje do 850.
            s("Dodaj boru", "Ustaw mniej więcej 850 ppm. Pompy zaczną wtłaczać roztwór kwasu borowego.", Set("Zadany bor", |r| r.plant.boron_set, [820.0, 850.0, 950.0])).hold(1),
            s("Poczekaj, aż się rozpuści", "Więcej boru to mniej neutronów, więc automat musi wysunąć pręty, żeby utrzymać moc.", Do("10×", |a| plant(a, |p| p.boron > p.boron_set - 5.0)))
                .hold(2).show(|r| vec![("Bor w wodzie", format!("{} / {} ppm", num(r.plant.boron, 0), num(r.plant.boron_set, 0))), ("Pręty wsunięte", percent(r.plant.rods)), ("Moc reaktora", mw(r.plant.power()))]),
            s("Zauważ zamianę", "Bor i pręty robią to samo, więc jedno zastępuje drugie. Pręty działają w sekundy, ale zniekształcają rozkład mocy. Bor działa powoli i równo, dlatego wyrównuje się nim zmiany z godzin i miesięcy.", Read)
                .show(|r| vec![("Pręty wsunięte", percent(r.plant.rods))]),
            s("Oddaj bor automatowi", "Automat doda albo rozcieńczy bor, gdy pręty odjadą za daleko od swojego miejsca.", Do("Automat boru", |a| plant(a, |p| p.boron_auto))),
        ],
        end: "Świeże paliwo ma zapas reaktywności, więc na początku boru jest dużo. Z miesiąca na miesiąc rozcieńcza się go czystą wodą, a gdy dojdzie prawie do zera, pora wymienić paliwo.",
    },
    Course {
        name: "Zacznij od czajnika",
        about: "Magiczne źródło ciepła, trochę wody i pytanie, skąd się bierze para.",
        fuel: Fuel::Magic,
        given: Given::Kettle,
        calm: false,
        rough: false,
        steps: &[
            s("Narysuj dno czajnika", "Każda elektrownia cieplna to wielki czajnik. Zbudujmy mały, ze ścian.", Wall(0)),
            s("Dorysuj lewy bok", "Woda rozlałaby się po samym dnie.", Wall(1)),
            s("Dorysuj prawy bok", "Gdy ostatnia ściana zetknie się z dnem, naczynie będzie szczelne i utrzyma wodę. Góra zostaje otwarta.", Wall(2)),
            s("Wstaw źródło ciepła", "To źródło jest magiczne: grzeje, a my na razie nie pytamy dlaczego. Stanie na dnie, pod wodą.", Place(Kind::Core)),
            s("Uruchom czajnik", "W środku jest półtora litra wody o temperaturze 20 °C.", Start),
            s("Nastaw 90 °C", "Najpierw sterujemy temperaturą źródła. Wystarczy mniej więcej 90 °C.", Set("Temperatura źródła", warmth, [78.0, 90.0, 99.0])),
            s("Poczekaj, aż woda się nagrzeje", "Ciepło płynie tylko od gorącego do zimnego. Im mniejsza różnica temperatur, tym słabiej grzeje źródło. Patrz, jak spada jego moc.", Do("10×", |a| plant(a, |p| p.vessel.s.t > p.heat_set - 4.0)))
                .hold(1).show(|r| vec![("Moc źródła", mw(r.plant.power())), ("Temperatura wody", deg(r.plant.vessel.s.t))]),
            s("Zauważ, że moc spadła", "Woda dogoniła źródło i prawie przestała brać ciepło. Może tak stać cały dzień i nigdy się nie zagotuje.", Read).show(|r| vec![("Moc źródła", mw(r.plant.power()))]),
            s("Nastaw 120 °C", "Woda wrze w 100 °C, więc źródło musi być gorętsze. Wystarczy mniej więcej 120 °C.", Set("Temperatura źródła", warmth, [106.0, 120.0, 140.0])),
            s("Zagotuj wodę", "Jeszcze chwila. Zwróć uwagę, na ilu stopniach woda się zatrzyma.", Do("10×", |a| plant(a, |p| p.vapour > 2.0e-4))).hold(1).show(heats),
            s("Sprawdź temperaturę wody", "Źródło jest gorętsze, a woda stoi na 100 °C. Całe ciepło idzie teraz na zamianę wody w parę. Żeby odparować litr wody, trzeba ponad pięć razy więcej ciepła, niż żeby ogrzać go od 0 do 100 °C.", Read).show(heats),
            s("Nastawiaj moc zamiast temperatury", "Prawdziwe źródła nie mają nastawionej temperatury. Grzałka, węgiel i uran dają pewną moc, a temperatura wychodzi sama.", Do("Moc", |a| plant(a, |p| p.by_power))),
            s("Nastaw 2 kW", "Tyle ma zwykły czajnik elektryczny.", Set("Moc źródła", |r| r.plant.target, [0.75, 1.0, 1.25])).hold(1),
            s("Patrz, jak ubywa wody", "Para ucieka, a nikt nie dolewa. Źródło jest tylko trochę cieplejsze od wody, bo wrząca woda świetnie odbiera ciepło.", Do("60×", |a| plant(a, |p| p.bare() > 0.5)))
                .hold(2).show(|r| vec![("Ilość wody", format!("{} l", num(r.plant.vessel.water() * 1000.0, 2))), ("Temperatura źródła", deg(r.plant.fuel))]),
            s("Zobacz, co robi suche źródło", "Nastawiona moc jest ta sama, ale prawie nie ma już wody, która zabierała ciepło. Źródło nagrzewa samo siebie, aż zacznie świecić.", Do("10×", |a| plant(a, |p| p.fuel > 550.0)))
                .hold(3).show(|r| vec![("Temperatura źródła", deg(r.plant.fuel))]),
            s("Dolej wody", "Dokładnie tak topi się reaktor, w którym zabraknie wody. Tu wystarczy otworzyć kran.", Do("Kran", |a| plant(a, |p| p.level() > 0.9 * p.spec.level))).show(|r| vec![("Temperatura źródła", deg(r.plant.fuel))]),
            s("Zakręć kran", "Woda przykryła źródło i od razu je ostudziła. Gdy kran zostanie otwarty, zimna woda przeleje się przez brzeg i zabierze ciepło ze sobą.", Do("Kran", |a| plant(a, |p| !p.tap))),
        ],
        end: "Zapamiętaj trzy rzeczy. Źródło daje moc, a temperatura zależy od tego, jak dobrze ktoś odbiera ciepło. Wrząca woda odbiera je świetnie. Bez wody robi się bardzo gorąco.",
    },
    Course {
        name: "Z czajnika elektrownia",
        about: "To samo źródło w szczelnym zbiorniku. Para kręci turbiną, a chłodnia zabiera resztę.",
        fuel: Fuel::Magic,
        given: Given::Turbine,
        calm: false,
        rough: false,
        steps: &[
            s("Postaw szczelny zbiornik", "Z czajnika para ucieka. W zamkniętym zbiorniku zostaje i ciśnienie rośnie do 70 barów, czyli 70 razy więcej niż wokół nas. Woda wrze wtedy dopiero w 286 °C.", Place(Kind::Vessel)),
            s("Wstaw źródło ciepła", "To samo magiczne źródło, tylko dwa miliony razy mocniejsze. Musi być głęboko pod wodą.", Place(Kind::Core)),
            s("Wypuść parę na turbinę", "Para zbiera się u góry zbiornika i chce się rozprężyć. Niech po drodze popchnie łopatki turbiny.", Join(Role::Main, (Kind::Vessel, 0), (Kind::Turbine, 0), &[[80.0, 70.0]])),
            s("Postaw skraplacz", "Za turbiną para jest już słaba, ale to nadal nasza woda. Szkoda ją wypuścić. W skraplaczu dotknie zimnych rurek i znów będzie wodą.", Place(Kind::Condenser)),
            s("Połącz turbinę ze skraplaczem", "Znikająca para zostawia po sobie próżnię, która ciągnie następną parę przez turbinę.", Join(Role::Exhaust, (Kind::Turbine, 1), (Kind::Condenser, 0), &[])),
            s("Zawróć wodę do zbiornika", "Czajnik wysechł, bo woda uciekała. Tutaj wraca z dna skraplacza do zbiornika.", Join(Role::Feed, (Kind::Condenser, 1), (Kind::Vessel, 2), &[])),
            s("Wstaw pompę zasilającą", "W zbiorniku jest wysokie ciśnienie, więc wodę trzeba tam wepchnąć. Strzałka na pompie pokazuje, dokąd woda płynie.", Gear(Kind::Pump, Role::Feed)),
            s("Postaw chłodnię", "Rurki w skraplaczu muszą być stale zimne. Ciepło, które od nich odbierzemy, wypuści do powietrza chłodnia.", Place(Kind::Tower)),
            s("Odprowadź ciepłą wodę", "To osobny obieg: jego woda nie miesza się z wodą ze zbiornika. Ze skraplacza zabiera ciepło do chłodni.", Join(Role::Hot, (Kind::Condenser, 2), (Kind::Tower, 0), &[])),
            s("Zamknij obieg chłodzenia", "Ochłodzona woda wraca z dołu chłodni do skraplacza.", Join(Role::Cold, (Kind::Tower, 1), (Kind::Condenser, 3), &[[710.0, 410.0]])),
            s("Wstaw pompę chłodzącą", "Bez niej woda w rurkach stałaby w miejscu.", Gear(Kind::Pump, Role::Cold)),
            s("Uruchom elektrownię", "Woda krąży w kółko, a ciepło idzie w jedną stronę: ze źródła do powietrza.", Start),
            s("Policz, dokąd idzie ciepło", "Z trzech części ciepła jedna staje się prądem, a dwie trzeba wyrzucić.", Read)
                .show(|r| vec![("Moc źródła", mw(r.plant.power())), ("Moc generatora", mw(r.plant.electric)), ("Ciepło do chłodni", mw(r.plant.rejected))]),
            s("Wyłącz pompę chłodzącą", "Skoro to ciepło i tak przepada, może da się bez chłodzenia? Sprawdź.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))),
            s("Patrz, co się stanie", "Skraplacz się nagrzewa i próżnia znika. Turbina stanie, para nie będzie miała dokąd pójść, a źródło dalej grzeje.", Do("10×", |a| plant(a, |p| p.scram.is_some())))
                .hold(1).show(|r| vec![("Moc generatora", mw(r.plant.electric)), ("Ciśnienie", format!("{} bar", num(r.plant.pressure(), 1)))]),
            s("Zobacz, kto wyłączył źródło", "Ciśnienie rosło, więc automat wyłączył źródło. Magiczne gaśnie od razu. Prawdziwy uran po wyłączeniu grzeje jeszcze przez wiele dni i dlatego potrzebuje tylu zabezpieczeń.", Read),
            s("Włącz chłodzenie", "Elektrownia bez chłodzenia nie pracuje, choćby miała najlepsze źródło ciepła.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set > 0.0))),
        ],
        end: "Zamień magiczne źródło na rdzeń z uranem i masz reaktor wodny wrzący, czyli BWR. Reszta zostaje taka sama. Najpierw jednak dwa warsztaty: w każdym zajmiesz się jedną częścią, a resztę zrobi magia.",
    },
    Course {
        name: "Warsztat: rdzeń",
        about: "Sam rdzeń w magicznej wodzie. Sprawdź, co dodaje mu mocy, a co ją zabiera.",
        fuel: Fuel::Bwr,
        given: Given::Bench(Rig::Core),
        calm: false,
        rough: false,
        steps: &[
            s("Wstaw rdzeń", "Budujemy tylko rdzeń. Chłodzenie jest magiczne: woda ma zawsze taką temperaturę i tyle pary, ile nastawisz, choćby rdzeń grzał bez umiaru.", Place(Kind::Core)),
            s("Uruchom warsztat", "Zobaczysz jedną liczbę, od której zależy wszystko: ile neutronów przybywa, a ile ubywa.", Start),
            s("Przeczytaj bilans", "Neutron rozbija atom uranu, a z niego wylatują dwa albo trzy nowe. Część ucieka, część coś złapie. Gdy przybywa tyle, co ubywa, moc stoi w miejscu.", Read),
            s("Wysuń pręty", "Pręty łapią neutrony. Wysuń je mniej więcej do 15% i patrz, jak zmienia się bilans.", Set("Pręty wsunięte", dial::<RODS>, [8.0, 15.0, 20.0])),
            s("Poczekaj, aż moc stanie", "Bilans wyszedł na plus, więc moc rośnie. Nic już nie ruszaj. Zatrzyma się sama.", Do("10×", |a| bench(a, |_, p| p.power() > 1.3 * p.spec.rated && p.rho < 1.0e-4))).hold(1),
            s("Znajdź hamulec", "Bilans wrócił do zera. Pręty łapią mniej, ale paliwo zrobiło się gorętsze i łapie więcej. Im goręcej, tym mocniej hamuje samo siebie.", Read),
            s("Dodaj pary", "Uran najlepiej łapie wolne neutrony, a zwalnia je woda. W bąblach pary prawie nie ma wody. Ustaw mniej więcej 60% pary.", Set("Para w wodzie", dial::<VOID>, [54.0, 60.0, 66.0])),
            s("Patrz, jak moc spada", "Więcej pary to mniej wolnych neutronów. W prawdziwym BWR to drugi hamulec: im mocniej wrze woda, tym słabiej grzeje rdzeń.", Do("10×", |a| bench(a, |b, p| b.settled(VOID) && p.power() < 1.1 * p.spec.rated))).hold(1),
            s("Zmniejsz rdzeń", "Neutron, który doleci do brzegu, przepada. W małym rdzeniu do brzegu jest blisko. Ustaw mniej więcej 60% wielkości.", Set("Wielkość rdzenia", dial::<SIZE>, [55.0, 60.0, 65.0])),
            s("Patrz, jak rdzeń gaśnie", "Ucieka znacznie więcej neutronów niż przedtem. Bilans jest na minusie, więc moc spada prawie do zera.", Do("10×", |a| bench(a, |b, p| b.settled(SIZE) && p.power() < 0.3 * p.spec.rated))).hold(1),
            s("Wlej zimną wodę", "Woda ma teraz 285 °C. Zimna jest gęstsza, więc lepiej zwalnia neutrony. Ustaw mniej więcej 100 °C.", Set("Temperatura wody", dial::<WATER>, [60.0, 100.0, 140.0])),
            s("Zobacz, co robi zimna woda", "Rdzeń rozpalił się znowu, chociaż nikt nie ruszył prętów. Dlatego z nagłym zastrzykiem zimnej wody w prawdziwym reaktorze trzeba uważać.", Do("10×", |a| bench(a, |b, p| b.settled(WATER) && p.power() > 0.3 * p.spec.rated && p.rho.abs() < 2.0e-4))).hold(1),
            s("Rozpal mały rdzeń", "Zadanie: niech rdzeń nie większy niż 65% da co najmniej 1000 MW. Pomoże wszystko, co już znasz, a także mocniejsze paliwo. Uważaj na jego temperaturę.", Try(|a| bench(a, |b, p| b.now[SIZE] <= 65.0 && p.power() > 1000.0))),
            s("Zamień rdzeń na RBMK", "Świetnie. Teraz rdzeń z Czarnobyla. Neutrony zwalnia w nim grafit, a nie woda. Zobacz, gdzie w bilansie jest para.", Do("RBMK", |a| a.plan.first(Kind::Core).is_some_and(|c| c.fuel == Fuel::Rbmk))),
            s("Dodaj pary w RBMK", "Tu woda głównie łapie neutrony, a zwalnianiem zajmuje się grafit. Gdy wodę zastąpi para, neutronów przybywa. Ustaw mniej więcej 65%.", Set("Para w wodzie", dial::<VOID>, [60.0, 65.0, 75.0])).hold(1),
            s("Zobacz różnicę", "Moc rośnie, zamiast spadać. W prawdziwym reaktorze większa moc robi jeszcze więcej pary, a ta znów dodaje mocy. Tak rozpędził się reaktor w Czarnobylu.", Do("10×", |a| bench(a, |b, p| b.settled(VOID) && p.power() > 1.2 * p.spec.rated))).hold(2),
            s("Porównaj oba rdzenie", "Przyciski BWR i RBMK zmieniają rdzeń, a Od nowa przywraca suwaki. Pobaw się, ile chcesz, i naciśnij Dalej.", Read),
        ],
        end: "Moc stoi, gdy neutronów przybywa tyle, co ubywa. Inżynierowie nazywają ten bilans reaktywnością i liczą go w pcm: jeden pcm to jeden neutron na 100 000.",
    },
    Course {
        name: "Warsztat: wytwornica pary",
        about: "Magiczna gorąca woda i jeden wymiennik. Sprawdź, ile ciepła przez niego przejdzie.",
        fuel: Fuel::Pwr,
        given: Given::Bench(Rig::Steam),
        calm: false,
        rough: false,
        steps: &[
            s("Postaw wytwornicę pary", "Po lewej magiczne źródło grzeje wodę. Ta woda nie może trafić do turbiny, bo w prawdziwym reaktorze dotyka paliwa. Wytwornica weźmie od niej samo ciepło.", Place(Kind::Boiler)),
            s("Doprowadź gorącą wodę", "Gorąca woda wejdzie w cienkie rurki. Dookoła nich będzie druga, czysta woda i to ona zamieni się w parę.", Join(Role::HotLeg, (Kind::Vessel, 1), (Kind::Boiler, 3), &[])),
            s("Zawróć ochłodzoną wodę", "Oddała ciepło, więc wraca po nowe.", Join(Role::ColdLeg, (Kind::Boiler, 4), (Kind::Vessel, 2), &[[170.0, 500.0]])),
            s("Wstaw pompę obiegową", "Bez pompy woda ledwo by krążyła.", Gear(Kind::Pump, Role::ColdLeg)),
            s("Uruchom warsztat", "Magia pilnuje temperatury źródła i zabiera gotową parę. Ty zajmujesz się tylko wytwornicą.", Start),
            s("Porównaj temperatury", "Gorąca woda wchodzi, oddaje ciepło i wychodzi chłodniejsza. Czysta woda wrze w stałej temperaturze. Ciepło pcha różnica między nimi.", Read),
            s("Zwolnij wodę", "Ustaw przepływ na mniej więcej 30%.", Set("Przepływ gorącej wody", dial::<FLOW>, [20.0, 30.0, 40.0])),
            s("Zobacz, ile ciepła zostało", "Każdy litr oddał więcej, bo miał na to czas, i wyszedł chłodniejszy. Ale litrów jest o wiele mniej, więc razem przechodzi mniej ciepła.", Read).hold(1),
            s("Przywróć przepływ", "Wróć do 100%.", Set("Przepływ gorącej wody", dial::<FLOW>, [90.0, 100.0, 120.0])),
            s("Powiększ wytwornicę", "Więcej rurek to więcej miejsca, przez które przechodzi ciepło. Ustaw największą, 180%.", Set("Wielkość wytwornicy", dial::<WIDE>, [170.0, 180.0, 180.0])).hold(1),
            s("Sprawdź, czy się opłacało", "Wytwornica urosła o 80%, a ciepła przybyło o wiele mniej. Woda stygnie po drodze, więc ostatnie rurki prawie nie mają już czego zabrać.", Read).hold(2),
            s("Zabierz różnicę temperatur", "Ustaw gorącą wodę na 280 °C, czyli tyle, w ilu wrze woda obok.", Set("Gorąca woda", dial::<HOT>, [276.0, 280.0, 282.0])),
            s("Zapamiętaj zero", "Wielka wytwornica, pompa na pełnym biegu, a ciepło nie płynie. Bez różnicy temperatur nic nie pomoże.", Read).hold(1),
            s("Obniż ciśnienie pary", "Woda pod mniejszym ciśnieniem wrze w niższej temperaturze. Ustaw mniej więcej 30 barów.", Set("Ciśnienie pary", dial::<BOIL>, [25.0, 30.0, 35.0])).hold(2),
            s("Zauważ cenę", "Różnica wróciła i ciepło znów płynie. Za to para jest chłodniejsza i słabsza. Ile przez to traci turbina, sprawdzisz w następnym warsztacie.", Read).hold(1),
            s("Oszczędź na wytwornicy", "Zadanie: przepuść co najmniej 2800 MW przez wytwornicę nie większą niż 60%, a ciśnienie pary utrzymaj powyżej 50 barów.", Try(|a| bench(a, |b, p| b.now[WIDE] <= 60.0 && b.now[BOIL] >= 50.0 && p.primary.given > 2800.0))),
        ],
        end: "Ciepła przechodzi tym więcej, im większa jest wytwornica, im szybciej płynie woda i im większa jest różnica temperatur. Tak samo działa skraplacz, chłodnia i kaloryfer w pokoju.",
    },
    Course {
        name: "Warsztat: sprawność",
        about: "Turbina i skraplacz, a ciśnienie i pogodę robi magia. Wyciśnij z ciepła jak najwięcej prądu.",
        fuel: Fuel::Magic,
        given: Given::Bench(Rig::Power),
        calm: false,
        rough: false,
        steps: &[
            s("Uruchom warsztat", "Magiczne źródło daje cały czas tyle samo ciepła. Od ciebie zależy, ile z niego będzie prądu.", Start),
            s("Przeczytaj sprawność", "To część ciepła, która stała się prądem. Granica fizyki to najwięcej, ile dałaby idealna maszyna. Zależy tylko od temperatury pary przed turbiną i za nią.", Read),
            s("Zrób zimę", "Pogoda też jest magiczna. Ustaw wodę z chłodni na mniej więcej 5 °C.", Set("Woda z chłodni", dial::<COLD>, [5.0, 5.0, 10.0])),
            s("Policz zysk", "Para skrapla się teraz w niższej temperaturze i zostawia lepszą próżnię. Turbina ma większy spadek ciśnienia. Przybyło prądu, a źródło grzeje tak samo.", Do("10×", |a| bench(a, |b, p| b.settled(COLD) && p.condenser.s.t < 33.0))).hold(1),
            s("Zrób upalne lato", "A teraz odwrotnie: ustaw wodę z chłodni na mniej więcej 40 °C.", Set("Woda z chłodni", dial::<COLD>, [37.0, 40.0, 45.0])),
            s("Policz stratę", "Skraplacz jest cieplejszy, próżnia gorsza, a prądu mniej. Prawdziwe elektrownie też tracą w upały.", Do("10×", |a| bench(a, |b, p| b.settled(COLD) && p.condenser.s.t > 55.0))).hold(1),
            s("Przydław wodę chłodzącą", "Lato trwa, a do tego pompa pracuje słabiej. Ustaw przepływ chłodzenia na mniej więcej 50%.", Set("Przepływ chłodzenia", dial::<PUMP>, [40.0, 50.0, 60.0])).hold(2),
            s("Patrz na próżnię", "Mniej wody zabiera ciepło, więc sama robi się gorętsza, a skraplacz razem z nią. Ciśnienie w skraplaczu rośnie, czyli próżnia słabnie.", Do("10×", |a| bench(a, |b, p| b.settled(PUMP) && p.condenser.s.t > 70.0))).hold(3),
            s("Obniż ciśnienie pary", "Teraz druga strona turbiny. Ustaw mniej więcej 20 barów.", Set("Ciśnienie pary", dial::<PRESS>, [15.0, 20.0, 28.0])),
            s("Zobacz słabą parę", "Para pod małym ciśnieniem jest chłodniejsza, więc turbina ma z czego zabrać mniej. Dlatego reaktory trzymają wysokie ciśnienie.", Do("10×", |a| bench(a, |b, _| b.settled(PRESS)))).hold(1),
            s("Pobij rekord", "Zadanie: osiągnij sprawność co najmniej 39%. Zimny skraplacz i gorąca para to wszystko, czego potrzebujesz.", Try(|a| bench(a, |b, p| b.share(p)[0] >= 0.39))),
        ],
        end: "Najlepsza jest gorąca para i zimny skraplacz. Mimo to większość ciepła trzeba wyrzucić. Prawdziwe elektrownie jądrowe mają około 33–37% sprawności.",
    },
    Course {
        name: "Ksenon, niewidzialny hamulec",
        about: "Dlaczego reaktora nie da się czasem włączyć zaraz po wyłączeniu.",
        fuel: Fuel::Rbmk,
        given: Given::All,
        calm: false,
        rough: false,
        steps: &[
            s("Uruchom elektrownię", "To RBMK, taki jak w Czarnobylu. Najłatwiej w nim zobaczyć ksenon.", Start),
            s("Znajdź ksenon", "Z rozbitych atomów uranu powstaje między innymi ksenon. Łapie neutrony tak chętnie jak pręt, tylko nie da się go wyciągnąć.", Do("Ksenon w paliwie", |a| a.topic == 6)),
            s("Zrozum równowagę", "Ksenonu ciągle przybywa, ale neutrony od razu go niszczą. Przy stałej mocy jest go więc tyle samo. Jednostkę znasz z warsztatu: jeden pcm to jeden neutron na 100 000.", Read).show(xenon),
            s("Wyłącz reaktor", "Reakcja zgaśnie i nie będzie neutronów, które niszczyły ksenon.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))),
            s("Poczekaj kilka godzin", "Ksenon powstaje z jodu, a jodu zostało w paliwie dużo. Rozpada się godzinami, więc ksenonu przybywa, chociaż reaktor stoi.", Do("600×", |a| plant(a, |p| p.scram.is_some() && p.xenon > 1.6))).hold(1).show(xenon),
            s("Spróbuj włączyć reaktor", "Ksenonu jest już dużo więcej niż w czasie pracy. Zdejmij blokadę, a automat zacznie wyciągać pręty.", Do("Skasuj SCRAM", |a| plant(a, |p| p.scram.is_none()))).show(xenon),
            s("Patrz na pręty", "Automat szuka mocy i wyciąga pręty coraz wyżej.", Do("60×", |a| plant(a, |p| p.starved))).hold(1).show(|r| vec![("Pręty wsunięte", percent(r.plant.rods)), ("Moc reaktora", mw(r.plant.power()))]),
            s("Zobacz, kto wygrał", "Pręty są wyciągnięte tak daleko, jak wolno, a moc nie rośnie. Reaktor jest zatruty. Zostaje czekać mniej więcej dobę, aż ksenon sam się rozpadnie.", Read)
                .show(|r| vec![("Pręty wsunięte", percent(r.plant.rods)), ("Moc reaktora", mw(r.plant.power()))]),
        ],
        end: "W Czarnobylu załoga nie chciała czekać i wyciągnęła prawie wszystkie pręty, żeby pokonać ksenon. Przycisk Noc w Czarnobylu pokazuje, czym to się skończyło.",
    },
    Course {
        name: "Paliwo się zużywa",
        about: "Mapa rdzenia, miesiące pracy i wymiana paliwa bez wyłączania reaktora.",
        fuel: Fuel::Rbmk,
        given: Given::All,
        calm: true,
        rough: false,
        steps: &[
            s("Uruchom elektrownię", "RBMK potrafi coś, czego nie umie większość reaktorów: wymienia paliwo w czasie pracy.", Start),
            s("Otwórz mapę rdzenia", "To przekrój rdzenia. Każdy kwadrat pokazuje kawałek paliwa, a pionowe kreski to pręty.", Do("Rdzeń", |a| a.map)),
            s("Obejrzyj mapę", "Teraz widać moc: im jaśniej, tym mocniej grzeje to miejsce. Obok są inne mapy, na przykład temperatura paliwa.", Read).hold(1),
            s("Pokaż zużycie", "Uranu, który da się rozbić, z czasem ubywa.", Do("Zużycie", |a| a.map && a.layer == 4)).hold(2),
            s("Odczytaj kolory", "Zielone paliwo jest świeże, ciemne prawie zużyte. Leżą na przemian, żeby moc rozkładała się równo.", Read).hold(3),
            s("Przeskocz miesiąc", "Paliwo zużywa się powoli, więc przeskoczymy cały miesiąc. Zapamiętaj, jak głęboko są pręty.", Do("Miesiąc pracy", |a| plant(a, |p| p.days > 20.0))).hold(4).show(fuel),
            s("Zobacz, co zrobiły pręty", "Słabsze paliwo daje mniej neutronów, więc automat musiał wysunąć pręty. Gdy nie będzie już czego wysuwać, moc zacznie spadać.", Read).hold(5).show(fuel),
            s("Wymień najstarsze paliwo", "Kliknij na mapie zaznaczoną, najciemniejszą kolumnę. Maszyna wyjmie z niej najstarsze paliwo i włoży świeże.", Do("Najciemniejsza kolumna", |a| plant(a, |p| p.changing.is_some() || p.events.iter().any(|e| e.1.starts_with("Maszyna wymieniła"))))).hold(6).show(fuel),
            s("Poczekaj na maszynę", "Reaktor cały czas pracuje. Maszyna otwiera po jednym kanale, bo każdy ma własny korek.", Do("60×", |a| plant(a, |p| p.changing.is_none()))).hold(1).show(fuel),
            s("Porównaj pręty", "Świeże paliwo dodało neutronów, więc automat wsunął pręty z powrotem. Jest znów zapas na dalszą pracę.", Read).show(fuel),
        ],
        end: "BWR i PWR trzeba w tym celu wyłączyć i otworzyć, dlatego robi się to raz na rok albo dwa. W zwykłej grze zrobisz to na tej samej mapie.",
    },
    Course {
        name: "Reaktor, który sam stygnie",
        about: "Paliwo w kulach. Wyłącz wszystko i sprawdź, czy coś się stopi.",
        fuel: Fuel::Pebble,
        given: Given::All,
        calm: false,
        rough: false,
        steps: &[
            s("Uruchom elektrownię", "To HTR. Zamiast prętów z uranem ma setki tysięcy grafitowych kul z paliwem w środku. Ciepło zabiera z nich hel, a nie woda.", Start),
            s("Znajdź najgorętszą kulę", "Od niej zależy, czy reaktor jest bezpieczny.", Do("Najgorętsza kula", |a| a.topic == 15)),
            s("Zapamiętaj granicę", "Każde ziarenko paliwa ma twardą otoczkę. Do 1620 °C zatrzymuje ona całą promieniotwórczość.", Read).show(ball),
            s("Wyłącz wszystko", "W BWR to byłaby katastrofa. Stanie dmuchawa, pompy i automat, a prętów nikt nie wsunie.", Do("Wyłącz wszystko", |a| plant(a, |p| p.lost && !p.auto))).show(ball),
            s("Poczekaj, aż reakcja zgaśnie", "Hel już nie płynie, więc kule się rozgrzewają. Z warsztatu pamiętasz, co robi gorące paliwo: łapie więcej neutronów.", Do("60×", |a| plant(a, |p| p.lost && p.neutrons < 1.0e-3))).hold(1).show(ball),
            s("Poczekaj na najgorętszą chwilę", "Reakcja zgasła sama. Zostało ciepło rozpadu, które ucieka przez ścianę zbiornika. Potrwa to kilkanaście godzin, na ekranie półtorej minuty.", Do("600×", |a| plant(a, |p| p.lost && p.time > 6.0 * 3600.0 && p.dry < p.bed.top - 0.5))).hold(2)
                .show(|r| vec![("Czas bez chłodzenia", format!("{} h", num(r.plant.time / 3600.0, 1))), ("Najgorętsza kula", deg(r.plant.dry))]),
            s("Sprawdź wynik", "Kule już stygną i nic się nie stopiło. Nikt niczego nie zrobił.", Read).show(|r| vec![("Najgorętsza kula do tej pory", deg(r.plant.bed.top)), ("Granica", deg(1620.0))]),
        ],
        end: "Udało się, bo reaktor jest mały i wąski: ciepło ma blisko do ściany. Dlatego daje kilkanaście razy mniej mocy niż BWR. Gdy trzeba więcej prądu, stawia się obok drugi taki sam.",
    },
    types::TWO_LOOPS,
    types::SUBMARINE,
    types::HEAVY_WATER,
    types::NO_BRAKE,
    accidents::PIPE,
    accidents::TUBE,
    accidents::TMI,
    accidents::WAVE,
    accidents::BUTTON,
    accidents::DRILL,
    parts::VALVES,
    parts::POWER,
    parts::TRIALS,
    parts::RULES,
    parts::GROW,
    uranium::HYDROGEN,
    uranium::CLADDING,
    uranium::ENRICHMENT,
    crane::REFUEL,
    crane::CRITICAL,
    rescue::HEAVY_TUBE,
    rescue::BIG_LEAK,
    rescue::DRY_PIPES,
    tanks::KEEPER,
    tanks::TANKS,
    units::HOUSE,
    units::GRID,
    build::SHIP,
    build::PEBBLES,
    build::CANDU,
    build::GRAPHITE,
    faults::FEED,
    faults::PUMP,
    faults::DARK,
    faults::ROD,
    leaks::POOL,
    leaks::STEAM,
    leaks::MELT,
    more::HIGH_PUMP,
    more::OPEN_AIR,
    more::SHIP_LEAK,
    orders::ORDER,
    orders::NIGHT,
    bigger::PWR,
    orders::STRICT,
    code::FIRST,
    code::CITY,
    rods::HEAVY_ROD,
    rods::BALL_ROD,
    shifts::HOT_BALLS,
    shifts::TWO_VALVES,
    code::WATCH,
    code::CREW,
    blocks::TWO,
    shifts::TWO_WATERS,
    rods::FOAM_ROD,
    spares::SPARE,
    same::SAME,
    rocket::ROCKET,
    engine::ENGINE,
    engine::PUMP,
    engine::STUCK,
    engine::LEAKING,
    engine::RUSH,
    vacuum::VACUUM,
    dark::DARK,
    deep::DEEP,
    boron::BORON,
    inject::DEAD_PUMP,
    inject::LAST_WATER,
    inject::STEAM_PUMP,
    memory::RECALL,
    memory::ALONE,
    fork::FORK,
    heater::HEATER,
    stage::STAGE,
    wet::FLOODED,
    wet::SOAKED,
    solo::HAND,
    small::SMALL,
    stream::FLOW,
];

pub struct Lesson {
    pub n: usize,
    pub at: usize,
    /// Numer rozruchu, ktory lekcja juz widziala.
    pub launched: u32,
    /// Wzor, z ktorego biora sie zaznaczone miejsca.
    pub model: Plan,
    /// Karta na ekranie: klikniecie w nia nie trafia w rysunek.
    pub card: [f32; 4],
    /// O ile krokow gracz cofnal sie w czytaniu.
    pub back: usize,
    /// Krok, do ktorego lekcja wroci, gdy gracz odda rysunkowi cofniete zmiany.
    pub far: usize,
    /// Gracz poprosil o podpowiedz do zadania.
    pub asked: bool,
    /// Ile sekund przed ekranem trwa juz czekanie w tym kroku, liczone we wlasciwym tempie.
    pub waited: f32,
    /// Ostatni odbior: rysunek, wyniki i krok, w ktorym byl. Po zamknieciu wynikow rada zostaje na karcie.
    pub graded: Option<(Plan, Vec<(Case, bool)>, usize)>,
    /// Proby na sucho: tekst z edytora i program, ktory teraz steruje.
    pub dry: [Dry; 2],
    /// Ile razy gracz uruchomil program i czy zrobil to juz w tym kroku.
    pub flights: u32,
    pub flew: bool,
    /// Karta prosi o naprawienie czegos, co przeszkadza w tym kroku.
    pub stuck: bool,
}
/// Zaden krok nie kaze czekac nawet tyle, wiec cos poszlo inaczej niz w lekcji [s].
const LONG: f32 = 90.0;

impl Lesson {
    pub fn new(n: usize) -> Self {
        let model = match COURSES[n].given {
            Given::Kettle => Plan::kettle(),
            Given::Bench(rig) => Plan::workshop(rig),
            Given::Fix(make) | Given::Less(make, _) | Given::Purse(make, _) | Given::Crisis(make) | Given::Stuck(make) | Given::Ready(make) | Given::Watch(make, _) => make(),
            // Inna nazwa, zeby Zapisz nie nadpisalo prawdziwego zlecenia gracza.
            Given::Order(n) => { let p = crate::order::drill(n); Plan { name: format!("{} (lekcja)", p.name), ..p } }
            _ => Plan::preset(COURSES[n].fuel),
        };
        let mut model = model.bare();
        if COURSES[n].crane() { crate::refuel::furnish(&mut model); }
        let mut l = Lesson { n, at: 0, launched: 0, model, card: [0.0; 4], back: 0, far: 0, asked: false, waited: 0.0, graded: None, dry: Default::default(), flights: 0, flew: false, stuck: false };
        if let Some(code) = l.sample() {
            l.model.program = Some(Program { on: true, text: code[english() as usize].into(), own: None });
            // Inna nazwa, zeby zapisany program z lekcji nie nadpisal projektu gracza.
            l.model.name += " (lekcja)";
        }
        l
    }
    /// Program, od ktorego zaczal sie ten kawalek lekcji.
    pub fn sample(&self) -> Option<&'static [&'static str; 2]> {
        self.course().steps.iter().take(self.at + 1).rev().find_map(|s| s.code)
    }
    pub fn course(&self) -> &'static Course {
        &COURSES[self.n]
    }
    /// Srodek armatury we wzorze: tam lezy tez rura w rysunku.
    pub fn gear(&self, k: Kind, r: Role) -> Option<V2> {
        let c = self.model.check();
        let id = c.chains.iter().filter(|c| c.role == r).flat_map(|c| &c.gear).find(|g| c.gear(g.0).0 == r && self.model.item(g.0).is_some_and(|i| i.kind == k))?.0;
        self.model.item(id).map(|i| i.center())
    }
    /// Pompa ze wzoru przesunieta w pionie.
    pub fn moved(&self, r: Role, up: f32) -> Option<Item> {
        pump(&self.model, &self.model.check(), r).map(|i| Item { at: [i.at[0], i.at[1] + up], ..i.clone() })
    }
    /// Sciana naczynia we wzorze.
    pub fn wall(&self, n: usize) -> Option<Item> {
        self.model.first(Kind::Pool).map(|p| Plan::walls(p.bounds())[n].clone())
    }
    /// Wyniki odbioru, jezeli od tamtej pory nic sie na rysunku nie zmienilo.
    pub fn marks(&self, plan: &Plan) -> Option<(&[(Case, bool)], usize)> {
        self.graded.as_ref().filter(|g| g.0 == *plan).map(|g| (&g.1[..], g.2))
    }
    /// Elektrownia, ktora ma teraz stanac po uruchomieniu; nic, gdy zostaje rysunek gracza.
    pub fn site(&self) -> Option<Plan> {
        self.step()?;
        self.course().steps[..=self.at].iter().rev().find_map(|s| s.site).map(|make| make())
    }
    /// Biezacy krok albo nic, gdy lekcja jest skonczona.
    pub fn step(&self) -> Option<&'static Step> {
        COURSES[self.n].steps.get(self.at)
    }
    /// Czy gracz sam prowadzi te rure.
    fn taught(&self, r: Role) -> bool {
        self.course().steps.iter().any(|s| matches!(s.goal, Join(q, ..) | Fork(q, ..) if q == r))
    }
    /// Zalamania rury z kroku lekcji albo ze wzoru.
    pub fn bends(&self, role: Role, given: &[V2]) -> Vec<V2> {
        if !given.first().is_some_and(|p| p[0].is_infinite()) { return given.to_vec() }
        let c = self.model.check();
        c.chains.iter().filter(|c| c.role == role).flat_map(|c| &c.pipes).flat_map(|&(id, fwd)| {
            let mut v = self.model.pipes.iter().find(|p| p.id == id).map_or(vec![], |p| p.via.clone());
            if !fwd { v.reverse() }
            v
        }).collect()
    }
    /// Odnoga z tego kroku: miejsce na rurze, przylacze i zalamania. Nic, gdy za zaworem nie ma dla niej miejsca.
    pub fn fork(&self, plan: &Plan, check: &Check) -> Option<(V2, End, Vec<V2>)> {
        let Fork(_, host, at, to, bends) = self.step()?.goal else { return None };
        let far = |p: &V2| (p[0] - at[0]).hypot(p[1] - at[1]);
        let (p, flat) = plan.pipes.iter().filter(|q| check.role(q.id).0 == host && (check.behind(plan, q.id, Kind::Valve) || !bolted(plan, check, host)))
            .flat_map(|q| plan.path(q).windows(2).map(|g| ([0, 1].map(|n| at[n].clamp(g[0][n].min(g[1][n]), g[0][n].max(g[1][n]))), (g[0][1] - g[1][1]).abs() < 0.5)).collect::<Vec<_>>())
            .filter_map(|(p, flat)| Some((plan.branch_at(p, 2.0)?, flat)))
            .min_by(|a, b| far(&a.0).total_cmp(&far(&b.0)))?;
        // Gracz mogl przesunac rure, a odnoga ma dalej odchodzic od niej prosto.
        let mut via = bends.to_vec();
        if let Some(v) = via.first_mut() { if flat { v[0] = p[0] } else { v[1] = p[1] } }
        Some((p, find(plan, to)?, via))
    }
    /// Po postawieniu elementu, ktorego brakowalo, wracaja jego rury, ktorych ta lekcja nie uczy.
    pub fn wire(&self, plan: &mut Plan) {
        let gone: &[Kind] = match self.course().given { Given::Loop => &[], Given::Less(_, gone) => gone, _ => return };
        let c = self.model.check();
        let end = |plan: &Plan, e: End| -> Option<End> {
            let kind = self.model.item(e.0)?.kind;
            plan.item(e.0).filter(|i| i.kind == kind).or_else(|| plan.first(kind).filter(|_| gone.contains(&kind) || matches!(kind, Kind::Boiler | Kind::Pressurizer))).map(|i| (i.id, e.1))
        };
        // Rozgalezienie bez jednej z rur zniknelo, a dwie pozostale sa teraz jedna rura.
        for j in self.model.items.iter().filter(|i| i.kind == Kind::Joint) {
            let arms: Vec<_> = self.model.pipes.iter().filter(|p| p.from.0 == j.id || p.to.0 == j.id).collect();
            if plan.item(j.id).is_some() || arms.iter().any(|p| self.taught(c.role(p.id).0)) { continue }
            let Some(far) = arms.iter().map(|p| end(plan, if p.from.0 == j.id { p.to } else { p.from })).collect::<Option<Vec<_>>>() else { continue };
            plan.pipes.retain(|p| !(far.contains(&p.from) && far.contains(&p.to)));
            plan.items.push(j.clone());
        }
        for p in self.model.pipes.iter().filter(|p| !self.taught(c.role(p.id).0)) {
            let (Some(a), Some(b)) = (end(plan, p.from), end(plan, p.to)) else { continue };
            if !plan.pipes.iter().any(|q| q.from == a && q.to == b) { plan.join(a, b, &p.via); }
        }
    }
    /// Uruchomienie, na ktorym stoi krok `at`. Nic, gdy lekcja jest jeszcze albo znowu w projekcie.
    pub fn base(&self, at: usize) -> Option<usize> {
        let steps = &self.course().steps[..at];
        steps.iter().rposition(|s| matches!(s.goal, Start | Do("Projekt", _))).filter(|&k| matches!(steps[k].goal, Start))
    }
    /// Krok, od ktorego lekcja idzie dalej po ponownym uruchomieniu elektrowni.
    pub fn working(&self) -> Option<usize> {
        let steps = self.course().steps;
        let first = self.base(self.at)? + 1;
        Some((first..steps.len().min(self.at + 1)).rev().find(|&k| steps[k].fresh).unwrap_or(first))
    }
    /// Czy lekcja doszla juz do kroku z tym przyciskiem: wtedy jego skutek niczego nie psuje.
    fn reached(&self, name: &str) -> bool {
        self.course().steps.iter().take(self.at + 1).any(|s| s.goal.asks(name))
    }
    /// Krok, do ktorego trzeba wrocic, bo gracz cofnal to, na czym stoi biezacy.
    pub fn undone(&self, a: &App) -> Option<usize> {
        let hold = self.step()?.hold;
        (self.at - hold..self.at).find(|&k| !matches!(self.course().steps[k].goal, Read) && !self.course().steps[k].goal.met(a))
    }
    /// Rysunek na poczatek lekcji.
    pub fn sheet(&self) -> Plan {
        let mut p = self.model.clone();
        match self.course().given {
            Given::All | Given::Shift(_) | Given::Night | Given::Evening | Given::Twins | Given::Order(_) | Given::Purse(..) | Given::Crisis(_) | Given::Stuck(_) | Given::Ready(_) | Given::Post(_) | Given::Watch(..) | Given::Bench(Rig::Power) => return p,
            Given::Fix(_) => return Plan::preset(self.course().fuel),
            Given::Bench(rig) => {
                p.items.retain(|i| i.kind == Kind::Vessel || rig == Rig::Steam && i.kind == Kind::Core);
                p.pipes.clear();
                return p;
            }
            Given::Nothing | Given::Kettle => (p.items, p.pipes) = (vec![], vec![]),
            Given::Turbine => {
                p.items.retain(|i| matches!(i.kind, Kind::Turbine | Kind::Generator));
                p.pipes.clear();
            }
            Given::Loop => {
                let c = p.check();
                let gear = |id: u32| c.chains.iter().any(|x| LOOP.contains(&x.role) && x.gear.iter().any(|g| g.0 == id));
                p.items.retain(|i| !matches!(i.kind, Kind::Boiler | Kind::Pressurizer) && !gear(i.id));
                let stays = |e: End| p.items.iter().any(|i| i.id == e.0);
                p.pipes.retain(|q| stays(q.from) && stays(q.to) && !LOOP.contains(&c.role(q.id).0));
                p.tidy();
            }
            Given::Less(_, gone) => {
                // Rura, od ktorej odchodzi odnoga, zostaje.
                let c = p.check();
                p.pipes.retain(|q| !self.taught(c.role(q.id).0));
                p.items.retain(|i| !self.taught(c.gear(i.id).0));
                // Bez podgrzewacza rura z woda jest znowu cala, a bez turbiny niskopreznej generator i wylot wracaja do pierwszej.
                for k in [Kind::Heater, Kind::LowTurbine] { if let Some(h) = p.first(k).map(|h| h.id).filter(|_| gone.contains(&k)) { p.remove(h) } }
                p.items.retain(|i| !gone.contains(&i.kind));
                let stays = |e: End| p.items.iter().any(|i| i.id == e.0);
                p.pipes.retain(|q| stays(q.from) && stays(q.to));
                p.tidy();
            }
            Given::Machines => {
                let keep = [Role::Exhaust, Role::Hot, Role::Cold];
                for c in p.check().chains.iter().filter(|c| !keep.contains(&c.role)) {
                    p.pipes.retain(|q| c.pipes.iter().all(|x| x.0 != q.id));
                    p.items.retain(|i| c.gear.iter().all(|x| x.0 != i.id));
                }
                p.items.retain(|i| !matches!(i.kind, Kind::Vessel | Kind::Core | Kind::Injection));
            }
        }
        p.name = match self.course().given {
            Given::Kettle => "Mój czajnik",
            Given::Nothing => "Mój pierwszy reaktor",
            _ => "Moja elektrownia",
        }.into();
        p
    }
}

/// Czy sciana lezy mniej wiecej tam, gdzie wzor.
pub fn like(a: &Item, b: &Item) -> bool {
    let (p, q) = (a.bounds(), b.bounds());
    (0..4).all(|n| (p[n] - q[n]).abs() < 60.0)
}

/// Czy na rurze o tej roli jest zawor.
fn bolted(plan: &Plan, check: &Check, r: Role) -> bool {
    plan.items.iter().any(|i| i.kind == Kind::Valve && check.gear(i.id).0 == r)
}
pub fn find(plan: &Plan, s: Spot) -> Option<End> {
    plan.first(s.0).map(|i| (i.id, s.1))
}

/// Czy tego przebiegu nie da sie juz doprowadzic do konca lekcji.
fn spoiled(a: &App) -> bool {
    if a.run.as_ref().is_some_and(|r| r.bench.is_some()) { return false }
    let Some(l) = a.lesson.as_ref() else { return false };
    let c = l.course();
    let calm = c.calm || l.step().is_some_and(|s| s.calm);
    // Proba przechodzona recznie psuje sie sama, wiec liczy sie tylko jej wynik.
    if let Some(e) = a.run.as_ref().and_then(|r| r.exam.as_ref()) { return e.done.is_some_and(|d| !d.good) }
    // Wielka awaria wlaczona w lekcji o czyms innym.
    if a.run.as_ref().is_some_and(|r| r.fuku && !c.uses("Fukushima")) || plant(a, |p| p.stuck) && !c.uses("Three Mile Island") { return true }
    let dark = c.uses("Fukushima") || l.reached("Brak prądu");
    plant(a, |p| {
        let wreck = p.ruptured || p.shattered || p.exploded || !p.spec.magic && p.melted() > 0.01;
        calm && p.scram.is_some() || !c.rough && (wreck || p.hole.is_some() && !l.reached("Pęknięcie rury") || p.lost && p.spec.gas.is_none() && !dark)
    })
}
/// Czy elektrownia stoi i sama juz pradu nie da.
fn dead(a: &App) -> bool {
    a.run.as_ref().is_some_and(|r| r.bench.is_none() && (r.plant.scram.is_some() || !r.plant.turbine_on))
}

impl Goal {
    /// Czy to budowanie: takie kroki sprawdzamy stale, bo element mozna usunac.
    pub fn build(&self) -> bool {
        matches!(self, Place(_) | Wall(_) | Join(..) | Fork(..) | Gear(..) | Lift(_) | Tune(..) | Boost(..))
    }
    /// Czy ten krok robi sie na rysunku.
    pub fn draws(&self) -> bool {
        self.build() || matches!(self, Pick(..) | Move(..) | Drop(_) | Add(_))
    }
    pub fn codes(&self) -> bool {
        matches!(self, Write(..) | Fly(..))
    }
    pub fn asks(&self, name: &str) -> bool {
        matches!(self, Do(n, _) if *n == name)
    }
    /// Tempo, przy ktorym krok wystarczy przeczekac.
    pub fn pace(&self) -> Option<f32> {
        match self {
            Do(b, _) => b.strip_suffix('×')?.parse().ok(),
            _ => None,
        }
    }
    pub fn met(&self, a: &App) -> bool {
        match self {
            Start => a.run.is_some(),
            Do(_, done) | Try(done) | Crane(done, _) => done(a),
            Set(_, now, [lo, _, hi]) => a.run.as_ref().is_some_and(|r| (*lo..=*hi).contains(&now(r))),
            Read => false,
            Write(_, done) => a.run.is_some() && done(a),
            Fly(_, good) => a.run.is_some() && a.lesson.as_ref().is_some_and(|l| good(&l.dry[1])),
            Drop(k) => a.plan.first(*k).is_none(),
            Add(k) => a.plan.first(*k).is_some(),
            Pick(k, _, good) => a.plan.first(*k).is_some_and(good),
            Move(r, up) => sucks(&a.plan, &a.check, *r).is_some_and(|need| if *up < 0.0 { need > 1.4 } else { need <= 1.0 }),
            Wall(n) => a.plan.first(Kind::Pool).is_some() || a.lesson.as_ref().and_then(|l| l.wall(*n)).is_some_and(|w| a.plan.items.iter().any(|i| i.kind == Kind::Wall && like(i, &w))),
            _ => self.built(&a.plan, &a.check),
        }
    }
    fn built(&self, plan: &Plan, check: &Check) -> bool {
        match self {
            Place(Kind::Core) => check.spec.is_some() && !check.notes.iter().any(|n| n.1 == "Rdzeń wystaje nad wodę"),
            Place(Kind::Vessel) => plan.first(Kind::Vessel).is_some_and(|v| plan.first(Kind::Containment).is_none_or(|b| b.holds(v.center()))),
            Place(k) => plan.first(*k).is_some(),
            Join(r, ..) => check.chains.iter().any(|c| c.role == *r),
            // Zawor na rurze ma odcinac takze odnoge: ta odchodzi wiec za nim.
            Fork(r, host, ..) => check.chains.iter().any(|c| c.role == *r && (!bolted(plan, check, *host) || c.gear.iter().any(|g| check.gear(g.0).0 == *host && plan.item(g.0).is_some_and(|i| i.kind == Kind::Valve)))),
            Gear(k, r) => gears(plan, check, *k, *r).any(|good| good),
            Lift(k) => plan.first(*k).is_some_and(|i| plan.dry(i)),
            Tune(k, name, [lo, _, hi]) => plan.first(*k).is_some_and(|i| (*lo..=*hi).contains(&(i.size[(*name == "Wysokość") as usize] / plan.unit))),
            Boost(r, [lo, _, hi]) => pump(plan, check, *r).is_some_and(|i| (*lo..=*hi).contains(&i.power)),
            _ => true,
        }
    }
    /// Suwak z lekcji doskakuje do celu, bo na telefonie trudno trafic w liczbe.
    pub fn snug(&self, name: &str, v: f64) -> f64 {
        match self {
            Set(n, _, [lo, aim, hi]) if *n == name && (*lo..=*hi).contains(&v) => *aim,
            Tune(_, n, [lo, aim, hi]) if *n == name && (*lo as f64..=*hi as f64).contains(&v) => *aim as f64,
            Boost(_, [lo, aim, hi]) if name == "Wydajność" && (*lo as f64..=*hi as f64).contains(&v) => *aim as f64,
            _ => v,
        }
    }
    /// Co przeszkadza w tym kroku i ktora kontrolka to naprawi (pusta, gdy zadna).
    pub fn trouble(&self, a: &App) -> Option<(&'static str, &'static str)> {
        let paused = a.run.as_ref().is_some_and(|r| r.paused);
        let off = plant(a, |p| p.scram.is_some());
        let again = if a.run.as_ref().is_some_and(|r| r.exam.is_some()) { "Jeszcze raz" } else if a.run.as_ref().is_some_and(|r| r.steps.is_some()) { "Rozruch" } else { "Od nowa" };
        let design = !bench(a, |_, _| true) && a.lesson.as_ref().is_some_and(|l| l.course().design());
        Some(match self {
            _ if (self.draws() || self.asks(PRICES)) && a.run.is_some() => ("Budowa nie jest jeszcze skończona.", "Projekt"),
            Move(r, _) if sucks(&a.plan, &a.check, *r).is_none() => ("Tego elementu już nie ma. Cofnij ostatnią zmianę.", if a.small() { "Cofnij" } else { "" }),
            Boost(r, _) if pump(&a.plan, &a.check, *r).is_none() => ("Tej pompy już nie ma w rurze. Cofnij ostatnią zmianę.", if a.small() { "Cofnij" } else { "" }),
            Pick(k, ..) | Tune(k, ..) if a.plan.first(*k).is_none() => ("Tego elementu już nie ma. Cofnij ostatnią zmianę.", if a.small() { "Cofnij" } else { "" }),
            Pick(k, ..) if a.lesson.as_ref().is_some_and(|l| a.plan.first(*k).is_some_and(|i| i.fuel != l.course().fuel)) => ("W rdzeniu jest teraz inny rodzaj paliwa.", a.lesson.as_ref().map_or("", |l| l.course().fuel.name())),
            Place(k) if a.plan.first(*k).is_some() => ("Element stoi w złym miejscu. Przeciągnij go w zaznaczone.", ""),
            Gear(k, r) if gears(&a.plan, &a.check, *k, *r).next().is_some() => (if a.small() { "Pompa tłoczy w złą stronę. Stuknij ją, otwórz Właściwości i zmień stronę tłoczenia." } else { "Pompa tłoczy w złą stronę. Kliknij ją i naciśnij F." }, ""),
            Fork(r, ..) if a.check.chains.iter().any(|c| c.role == *r) => ("Odnoga odchodzi przed zaworem, więc zamknięty zawór nie zatrzyma w niej pary. Cofnij ostatnią zmianę.", if a.small() { "Cofnij" } else { "" }),
            Fork(..) if a.lesson.as_ref().is_some_and(|l| l.fork(&a.plan, &a.check).is_none()) => ("Na tej rurze nie ma teraz miejsca na odnogę. Cofnij ostatnią zmianę.", if a.small() { "Cofnij" } else { "" }),
            Start if !a.check.ready() => ("Rysunek jest niepełny. Czego brakuje, mówi Sprawdzenie projektu.", ""),
            Read if a.in_hall() && a.run.as_ref().is_some_and(|r| r.hall.as_ref().is_some_and(|h| h.live)) => ("Świeże kasety stanęły za blisko siebie i ruszyła reakcja. Wlej bor.", "Wlej bor do basenu"),
            // Przyciski "Od nowa" i "Wymiana paliwa" sa w panelu elektrowni.
            Crane(..) if spoiled(a) => ("Coś się zepsuło i tak tej lekcji nie skończysz. Spróbuj jeszcze raz.", outside(a, "Od nowa")),
            Crane(..) if matches!(a.next(), To::Slip(_, "Od nowa")) => match a.next() { To::Slip(t, b) => (t, outside(a, b)), _ => return None },
            Crane(..) if !a.in_hall() => ("Ten krok robi się suwnicą.", FUEL),
            // Mapa i panel elektrowni nie sa widoczne z hali.
            Do(b, _) if a.in_hall() && *b != FUEL && self.pace().is_none() => ("Do tego kroku potrzebne są przyciski elektrowni.", LEAVE),
            Crane(..) if paused && matches!(a.next(), To::Wait | To::Slip(_, "")) => ("Czas stoi.", "1×"),
            Crane(..) if matches!(a.next(), To::Slip(..)) => match a.next() { To::Slip(t, b) => (t, b), _ => return None },
            // Reaktor testowy wylaczony albo zniszczony inaczej, niz prosi krok: za wczesnie albo z ruszonymi pretami.
            Do("Wyrwany pręt" | "Automat", _) if plant(a, |p| p.spec.lid.is_some_and(|l| l.bolts > 0.0) && (p.slag > 0.0 || p.lid[0] > 0.0 || p.scram.is_some_and(|s| p.time - s.1 > 1.0))) => ("Ta próba poszła inaczej, niż trzeba. Zacznij od nowa i ruszaj tylko to, co podświetlone.", "Od nowa"),
            Do("Zacięte pręty", _) if plant(a, |p| p.rods > 0.9 && !p.bath.jammed) => ("Pręty zdążyły już wjechać do rdzenia. Zacznij od nowa.", "Od nowa"),
            Set("Moc zadana", ..) | Do("10×", _) if plant(a, |p| p.spec.ship && !p.grid) && !a.lesson.as_ref().is_some_and(|l| l.course().uses("Wał śruby") || l.reached("SCRAM")) => ("Reaktor nie kręci już śrubą. Zacznij ten kawałek od nowa.", "Od nowa"),
            Set("Moc zadana", ..) | Do("10×", _) if plant(a, |p| p.spec.ship && !p.auto) => ("Mocy pilnuje automat, a teraz jest wyłączony.", "Automat"),
            // Proba przechodzona recznie: zamknieta lista, zwykle uruchomienie albo podejscie od nowa.
            Do(SOLO, _) if a.run.is_some() => ("Próby robi się w projekcie.", "Projekt"),
            Do(SOLO, _) if a.trials.is_none() => ("Otwórz jeszcze raz listę prób.", "Próby awarii"),
            Do("Tempo auto", _) if paused => ("Czas stoi.", "Pauza"),
            Do("Tempo auto", _) if a.run.as_ref().and_then(|r| r.exam.as_ref()).is_some_and(|e| e.graded) => ("Tym razem się nie udało. Spróbuj jeszcze raz.", "Jeszcze raz"),
            Do("Wróć do prób", _) if a.run.as_ref().and_then(|r| r.exam.as_ref()).is_some_and(|e| !e.graded) => ("Próba zaczęła się od nowa, a jest już zdana. Wróć do projektu.", "Projekt"),
            // Wodor: upust i zawory otwarte za wczesnie zmieniaja przebieg, a wybuch konczy probe, w ktorej mialo go nie byc.
            Do("60×" | "600×", _) if plant(a, |p| p.hatch) && early(a, VENT) => ("Upust jest otwarty. Najpierw zobaczmy, co się stanie bez niego, więc go zamknij.", VENT),
            Do("600×", _) if plant(a, |p| p.blow && p.dry < 1200.0) && a.lesson.as_ref().is_some_and(|l| l.course().uses(VENT)) => ("Zawory są otwarte i wody ubywa inaczej, niż trzeba. Zacznij ten dzień od nowa.", "Od nowa"),
            Do(b, _) if !matches!(*b, "Projekt" | "Fukushima") && a.lesson.as_ref().is_some_and(|l| l.course().rough && l.course().fuel == Fuel::Bwr && (l.reached(VENT) || !l.course().uses(VENT))) && plant(a, |p| p.exploded) => ("Wodór już wybuchł. Zacznij ten kawałek od nowa.", "Od nowa"),
            // Reaktor wybuchl, zanim gracz zdazyl zrobic swoje. W testowym i przy wodorze pilnuja tego galezie wyzej.
            Do(b, _) if a.lesson.as_ref().is_some_and(|l| l.course().rough && l.course().fuel != Fuel::Bwr) && plant(a, |p| p.spec.lid.is_none_or(|l| l.bolts == 0.0) && (p.shattered || p.exploded)) && last(a) != *b => ("Reaktor już wybuchł. Zacznij jeszcze raz od tej samej chwili.", last(a)),
            // Zadanie w projekcie: gdy elektrownia stanela albo nie wystarcza, trzeba ja poprawic, a nie uruchomic od nowa.
            Try(_) if design && dead(a) => ("Elektrownia stanęła. Wróć do projektu i popraw ją.", "Projekt"),
            Try(_) if design && need(a).is_some() => return need(a),
            Try(_) if design && plant(a, |p| p.time > 600.0) && !self.met(a) => ("To jeszcze nie wystarcza. Wróć do projektu i popraw go.", "Projekt"),
            Try(_) | Do("Odbiór", _) if design && a.lesson.as_ref().is_some_and(|l| l.course().guards()) && a.run.is_some() => ("Próby robi się w projekcie.", "Projekt"),
            Do("Odbiór", _) | Try(_) if a.order.is_some() && a.refusal().is_some() => (
                if !a.check.ready() { "Rysunek jest niepełny. Cofnij ostatnią zmianę albo zacznij od gotowca." }
                else if a.check.spec.is_some_and(|s| s.cramped()) { "Obudowa jest za mała na ten rdzeń. Powiększ ją albo zacznij od gotowca." }
                else if a.check.spec.is_some_and(|s| s.contained) { "Miasto zamówiło inny rodzaj reaktora. Cofnij ostatnią zmianę albo zacznij od gotowca." }
                else { "Obudowa nie obejmuje całego zbiornika, a miasto tego wymaga. Cofnij ostatnią zmianę albo zacznij od gotowca." }, "Zacznij od gotowca"),
            Do("Odbiór", _) if a.order.is_some() && !stock(a) && early(a, "Odbiór") => ("Ten projekt jest już zmieniony, a miasto ma najpierw sprawdzić gotowca. Zacznij od niego.", if a.trials.is_some() { "Zamknij" } else { "Zacznij od gotowca" }),
            Try(_) if a.order.is_some() && a.bill().0 > a.bill().1 => ("Elektrownia kosztuje jeszcze za dużo.", if a.trials.is_some() { "Zamknij" } else { "" }),
            Do("Odbiór", _) | Try(_) if design && advice(a).is_some() => return advice(a),
            Try(_) if design && a.order.is_none() && a.lesson.as_ref().is_some_and(|l| l.course().guards()) && a.bill().0 > a.bill().1 => ("Zabezpieczenia kosztują za dużo. Da się taniej.", ""),
            Try(_) if design && paused => ("Czas stoi.", "60×"),
            // Dwa bloki: powod moze byc w tym, ktorego nie widac.
            Do(..) | Try(_) if a.twin.is_some() && advice(a).is_some() => return advice(a),
            // Zapasowe pompy: liczy sie to, co kupil gracz.
            Do(..) | Try(_) if a.lesson.as_ref().is_some_and(|l| l.purse(&a.plan).is_some()) && advice(a).is_some() => return advice(a),
            Do(..) | Set(..) | Try(_) | Write(..) | Fly(..) if spoiled(a) => ("Coś się zepsuło i tak tej lekcji nie skończysz. Spróbuj jeszcze raz.", again),
            _ if need(a).is_some() => return need(a),
            // Dyzur: ekipa pojechala nie tam, a lekcja umie powiedziec, dlaczego to nie to miejsce.
            Try(_) if a.run.as_ref().is_some_and(|r| r.shift.is_some()) && advice(a).is_some() => return advice(a),
            Set("Moc zadana", ..) | Do("1×" | "10×" | "60×" | "600×", _) if !bench(a, |_, _| true) && a.lesson.as_ref().is_some_and(|l| !l.course().uses("Automat")) && plant(a, |p| !p.auto && !p.spec.magic && p.spec.gas.is_none()) => ("Mocy pilnuje automat, a teraz jest wyłączony.", "Automat"),
            Do(..) | Set(..) if off && plant(a, |p| p.spec.magic && p.spec.open) => ("Źródło jest wyłączone.", "Włącz źródło"),
            Set("Pręty wsunięte", ..) | Do("1×" | "Wyrwany pręt", _) if off && a.lesson.as_ref().is_some_and(|l| l.course().steps.iter().any(|s| matches!(s.goal, Set("Pręty wsunięte", ..)))) => ("Reaktor jest wyłączony, więc pręty się nie ruszą.", "Skasuj SCRAM"),
            Set("Temperatura źródła", ..) if plant(a, |p| p.by_power) => ("Teraz nastawiasz moc, a potrzebna jest temperatura.", "Temperatura"),
            Do(b, _) if self.pace().is_some() && paused => ("Czas stoi.", b),
            // Fukushima: zawory otwarte, zanim lekcja o nie poprosi, albo zamkniete, gdy wozy juz pompuja.
            Do("60×" | "600×", _) if plant(a, |p| p.blow) && early(a, "Otwórz zawory") => ("Zawory są już otwarte. Tym razem miało być widać, co się stanie bez nich. Zacznij jeszcze raz.", "Od nowa"),
            Do("600×", _) if plant(a, |p| p.trucks && !p.blow && p.pressure() > 9.0) => ("Ciśnienie znów jest za wysokie i wozy nie wtłoczą wody.", "Otwórz zawory"),
            Try(_) if a.run.as_ref().and_then(|r| r.shift.as_ref()).is_some_and(|d| d.team.is_some()) => ("Ekipa sprawdza inne miejsce. Przyspiesz czas, a gdy wróci, wyślij ją gdzie indziej.", if a.run.as_ref().is_some_and(|r| r.speed < 60.0 || r.paused) { "60×" } else { "" }),
            // Moc stoi nie tam, gdzie trzeba, bo gracz ruszyl tez cos innego.
            Do("10×", _) if bench(a, |b, p| b.still(p)) => ("Moc już stoi, bo trzymają ją inne suwaki. Zacznij od nowa i ustaw tylko ten z polecenia.", "Od nowa"),
            Do("Skasuj SCRAM" | "Wyrwany pręt", _) if paused => ("Czas stoi.", "1×"),
            // Program dziala, ale robi cos innego.
            Fly(..) if a.lesson.as_ref().is_some_and(|l| l.flew && l.dry[0].text == l.dry[1].text) => return advice(a).or(Some(("Program działa, ale jeszcze nie robi tego, o co prosi krok.", "Kod"))),
            Do(..) if a.lesson.as_ref().is_some_and(|l| l.course().codes()) && advice(a).is_some() => return advice(a),
            _ if a.lesson.as_ref().is_some_and(|l| l.waited > LONG) => ("To trwa za długo, więc coś poszło inaczej niż w lekcji. Zacznij ten kawałek od nowa.", again),
            _ => return None,
        })
    }
    /// Podpowiedz, gdy cos zrobiono, ale nie tak.
    pub fn slip(&self, a: &App) -> Option<&'static str> {
        self.trouble(a).map(|t| t.0)
    }
}

/// Przycisk, ktory rozwija cennik zlecenia.
pub const PRICES: &str = "Cały cennik";
/// Przycisk przy probie awarii: gracz przechodzi ja sam.
pub const SOLO: &str = "Przejdź sam";
/// Czy na kartce jest dalej gotowiec z lekcji: poznac po cenie.
fn stock(a: &App) -> bool {
    a.lesson.as_ref().is_some_and(|l| (crate::order::cost(&l.model) - crate::order::cost(&a.plan)).abs() < 1.0)
}

/// Przycisk z panelu elektrowni; z hali trzeba najpierw wyjsc.
fn outside(a: &App, name: &'static str) -> &'static str {
    if a.in_hall() { LEAVE } else { name }
}

fn advice(a: &App) -> Option<(&'static str, &'static str)> {
    a.lesson.as_ref()?.step()?.advice?(a)
}
/// Czego brakuje temu krokowi.
fn need(a: &App) -> Option<(&'static str, &'static str)> {
    let needs = a.lesson.as_ref()?.step()?.needs;
    needs.iter().find(|n| plant(a, n.0)).map(|n| (n.1, n.2))
}
/// Przycisk, od ktorego zaczyna sie ten kawalek lekcji.
fn last(a: &App) -> &'static str {
    a.lesson.as_ref().map_or("", |l| match l.working().map(|k| &l.course().steps[k].goal) { Some(Do(b, _)) => b, _ => "Od nowa" })
}
/// Czy lekcja poprosi o ten przycisk dopiero pozniej.
fn early(a: &App, name: &str) -> bool {
    a.lesson.as_ref().is_some_and(|l| l.course().uses(name) && !l.course().steps[..l.at].iter().any(|s| s.goal.asks(name)))
}

/// Armatura danego rodzaju w ciagu rur i czy dziala we wlasciwa strone.
/// Armatura na samej tej rurze: odnoga ma w swoim ciagu takze to, co stoi przed rozgalezieniem.
fn gears<'a>(plan: &'a Plan, check: &'a Check, k: Kind, r: Role) -> impl Iterator<Item = bool> + 'a {
    check.chains.iter().filter(move |c| c.role == r).flat_map(|c| &c.gear).filter(move |g| check.gear(g.0).0 == r).filter_map(move |&(id, fwd)| plan.item(id).filter(|i| i.kind == k).map(|i| k != Kind::Pump || fwd != i.flip))
}

/// Pierwsza pompa w tej rurze.
pub fn pump<'a>(plan: &'a Plan, check: &Check, r: Role) -> Option<&'a Item> {
    plan.items.iter().find(|i| i.kind == Kind::Pump && check.gear(i.id).0 == r)
}
/// Ile wody trzeba tej pompie. Woda w skraplaczu podnosi sie troche ponad 1, gdy pompa stoi, dlatego sucha jest dopiero od 1,4.
fn sucks(plan: &Plan, check: &Check, r: Role) -> Option<f64> {
    let id = pump(plan, check, r)?.id;
    check.pumps.iter().find(|p| p.id == id).map(|p| p.need)
}

/// Rura parowa za zaworem, juz poza obudowa, albo przed nim: jej srodek i numer. Tu lekcja kaze ja rozerwac.
pub fn tail(plan: &Plan, check: &Check, behind: bool) -> Option<(V2, u32)> {
    middle(plan, |id| check.role(id).0 == Role::Main && check.behind(plan, id, Kind::Valve) == behind)
}
/// Rura, ktora lekcja kaze rozerwac, po nazwie z karty.
pub fn crack(plan: &Plan, check: &Check, name: &str) -> Option<(V2, u32)> {
    let pool = |role| mouth(plan, |id| check.role(id).0 == role);
    let feed = |behind| middle(plan, |id| check.role(id).0 == Role::Feed && check.behind(plan, id, Kind::Pump) == behind);
    match name {
        "Rura za zaworem" => tail(plan, check, true),
        "Rura przed zaworem" => tail(plan, check, false),
        "Rura przed pompą" => feed(false),
        "Rura za pompą" => feed(true),
        "Rura z basenu" => pool(Role::PoolOut),
        "Rura do basenu" => pool(Role::PoolIn),
        "Rura chłodząca" => longest(plan, |id| check.role(id).0 == Role::Cold),
        "Rura za turbiną" => middle(plan, |id| check.role(id).0 == Role::Exhaust),
        _ => None,
    }
}
/// Rura, ktora lekcja kaze rozerwac, gdy nie mowi, ktora: powrotna w obiegu pierwotnym albo parowa za zaworem, a w basenie gorna.
pub fn weak(plan: &Plan, check: &Check) -> Option<(V2, u32)> {
    middle(plan, |id| check.role(id).0 == Role::ColdLeg).or_else(|| tail(plan, check, true)).or_else(|| crack(plan, check, "Rura z basenu"))
}
/// Miejsce w rurze tuz przy basenie: tam wysokosc dziury i przylacza jest ta sama.
fn mouth(plan: &Plan, good: impl Fn(u32) -> bool) -> Option<(V2, u32)> {
    let id = plan.first(Kind::Pool)?.id;
    let pipe = plan.pipes.iter().find(|p| good(p.id) && (p.from.0 == id || p.to.0 == id))?;
    let mut g = plan.path(pipe);
    if pipe.from.0 != id { g.reverse() }
    let far = (g[1][0] - g[0][0]).hypot(g[1][1] - g[0][1]);
    let k = (30.0 / far).min(0.5);
    Some(([g[0][0] + k * (g[1][0] - g[0][0]), g[0][1] + k * (g[1][1] - g[0][1])], pipe.id))
}
/// Srodek najdluzszej z tych rur: przy pompie bywa krotki kawalek, w ktory trudno trafic.
fn longest(plan: &Plan, good: impl Fn(u32) -> bool) -> Option<(V2, u32)> {
    let size = |id: u32| plan.pipes.iter().find(|p| p.id == id).map_or(0.0, |p| plan.path(p).windows(2).map(|g| (g[1][0] - g[0][0]).hypot(g[1][1] - g[0][1])).sum::<f32>());
    let id = plan.pipes.iter().map(|p| p.id).filter(|&id| good(id)).max_by(|&a, &b| size(a).total_cmp(&size(b)))?;
    middle(plan, |q| q == id)
}
/// Srodek najdluzszego odcinka rury.
fn middle(plan: &Plan, good: impl Fn(u32) -> bool) -> Option<(V2, u32)> {
    let pipe = plan.pipes.iter().find(|p| good(p.id))?;
    let far = |g: &[V2]| (g[1][0] - g[0][0]).hypot(g[1][1] - g[0][1]);
    let g = plan.path(pipe);
    let g = g.windows(2).max_by(|a, b| far(a).total_cmp(&far(b)))?;
    Some(([(g[0][0] + g[1][0]) / 2.0, (g[0][1] + g[1][1]) / 2.0], pipe.id))
}
