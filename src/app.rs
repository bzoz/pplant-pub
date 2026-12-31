//! Cala aplikacja bez okna: wejscie, edycja, praca i rysowanie jednej klatki.
//! Uzywa jej i program, i nagrywarka filmow.

use crate::audio::{Snd, LOOPS};
use crate::paint::{alpha, hex, Col, Frame, Paint, Weight, V2};
use crate::paint::blend;
use crate::lesson::{crack, find, like, pump, weak, Goal, Lesson, To, CHAPTERS, COURSES, PRICES, SOLO};
use crate::order::ORDERS;
use crate::day::Day;
use crate::desk::Desk;
use crate::plan::{dist, route, Check, End, Fuel, Item, Kind, Level, Plan, Port, Role, Socket, Tap, DIRS, SNAP, WALL};
use crate::plant::{Circle, Extra, Plant, Source, Spec, Trip};
use crate::run::Run;
use crate::real::{Window, World};
use crate::store;
use crate::scene::{Look, Scene, ACCENT, FIELD, LINE};
use crate::space::Craft;
use crate::tr::{english, set_english, tr};
use crate::wreck::{Salvo, Wreck};
use blocks::Twin;
pub(crate) use hall::{FUEL, LEAVE};
use refuel::{fuel_icon, GLIDE};
use Weight::*;

mod alarms;
mod bench;
mod bookmark;
pub mod blocks;
pub mod deep;
mod duty;
pub mod growth;
mod hall;
mod keep;
mod note;
mod onestep;
mod onward;
mod program;
pub mod reach;
mod refuel;
mod rocket;
mod rules;
mod solo;
mod solid;
mod trials;
mod wet;
mod contest;
mod storm;
mod town;
mod orders;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Space,
    Escape,
    Delete,
    Enter,
    Backspace,
    F,
    R,
    S,
    V,
    Z,
    Y,
    H,
    L,
    One,
    Two,
    Three,
    Four,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Tab,
    A,
    C,
    X,
}

/// Jeden klawisz: po kolei i z tym, co bylo wtedy wcisniete. W edytorze programu przy Ctrl+V tekst jest ze schowka.
#[derive(Clone, Debug, Default)]
pub struct Stroke {
    pub key: Option<Key>,
    pub text: String,
    pub ctrl: bool,
    pub shift: bool,
}

impl From<Key> for Stroke {
    fn from(key: Key) -> Stroke {
        Stroke { key: Some(key), ..Default::default() }
    }
}

/// Co zrobil uzytkownik od ostatniej klatki.
#[derive(Clone, Default)]
pub struct Input {
    pub mouse: V2,
    pub left: bool,
    pub pressed: bool,
    pub released: bool,
    pub right: bool,
    /// Prawy albo srodkowy przycisk: przesuwanie widoku.
    pub pan: bool,
    pub wheel: f32,
    /// Klawisze, ktore steruja gra.
    pub keys: Vec<Stroke>,
    /// Klawisze, ktore pisza w edytorze programu.
    pub strokes: Vec<Stroke>,
    /// Klikniecie z Shiftem.
    pub shift: bool,
    /// Wejscie pochodzi z palcow: przyciski dzialaja dopiero po stuknieciu.
    pub touch: bool,
    /// Palec dotknal i oderwal sie w tym samym miejscu.
    pub tap: bool,
    /// Przycisk nacisniety w nastawni 3D.
    pub reach: reach::Reach,
}

impl Input {
    /// Po klatce znikaja zdarzenia jednorazowe, a oderwany palec niczego juz nie wskazuje.
    pub fn settle(&mut self) {
        self.pressed = false;
        self.released = false;
        self.tap = false;
        self.wheel = 0.0;
        self.shift = false;
        self.keys.clear();
        self.strokes.clear();
        if self.touch && !self.left && !self.pan {
            self.mouse = [-1.0e6; 2];
        }
    }
    /// Miejsce wybrane: klikniecie albo oderwanie palca, ktory do niego doszedl.
    fn drop(&self) -> bool {
        if self.touch { self.released } else { self.pressed }
    }
    /// Klikniecie albo stukniecie.
    fn click(&self) -> bool {
        if self.touch { self.tap } else { self.pressed }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tool {
    Select,
    Pipe,
    Place(Kind),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Drag {
    None,
    /// Suwak o numerze.
    Slider(u32),
    /// Palec lezy na suwaku o tym numerze, ale jeszcze nie wiadomo, czy go ciagnie, czy przewija panel.
    Rest(u32),
    /// Przesuwany element: punkt zaczepienia wzgledem rogu.
    Item(u32, V2),
    Size(u32, usize),
    Bend(u32),
    View(V2),
    /// Rysowanie nowego elementu od tego rogu.
    Draw(V2),
    /// Zaznaczanie tekstu programu.
    Text,
}

/// Wysuwany panel na malym ekranie.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Side {
    Left,
    Right,
}

struct Look2 {
    panel: Col,
    deep: Col,
    edge: Col,
    text: Col,
    sub: Col,
}
const EDIT: Look2 = Look2 { panel: hex(0x17408A), deep: hex(0x123472), edge: hex(0x3D68B4), text: hex(0xF1F5FF), sub: hex(0xA9C0EA) };
const WORK: Look2 = Look2 { panel: hex(0x101F3F), deep: hex(0x0B1730), edge: hex(0x263A63), text: hex(0xEEF3FC), sub: hex(0x93A5C6) };
const RED: Col = hex(0xE5484D);
const GREEN: Col = hex(0x5FD6A0);
const INK: Col = hex(0x0B1730);

/// Pioro interfejsu: skala, mysz i proste kontrolki.
struct Ink<'a> {
    p: &'a mut Paint,
    i: &'a Input,
    s: f32,
    l: &'static Look2,
    /// Samouczek: podpis kontrolki do podswietlenia i gdzie sie znalazla.
    point: &'static str,
    spot: Option<R>,
    time: f32,
    /// Palec odjechal od miejsca dotkniecia: w bok czy w pionie.
    aside: Option<bool>,
}

type R = [f32; 4];

impl Ink<'_> {
    fn over(&self, r: R) -> bool {
        let m = self.i.mouse;
        m[0] >= r[0] && m[1] >= r[1] && m[0] < r[0] + r[2] && m[1] < r[1] + r[3]
    }
    fn hit(&self, r: R) -> bool {
        self.i.click() && self.over(r)
    }
    /// Ten sam przycisk nacisniety w nastawni 3D.
    fn reached(&self, t: &str) -> bool {
        self.i.reach.take(t).is_some()
    }
    /// Pulsujaca obwodka, jezeli to o te kontrolke chodzi w samouczku.
    fn mark(&mut self, r: R, name: &str) {
        if self.point.is_empty() || tr(self.point) != name { return }
        self.pulse(r);
    }
    fn pulse(&mut self, r: R) {
        let s = self.s;
        let k = 0.5 + 0.5 * (self.time * 4.5).sin();
        // Gruba obwodka zaslonilaby waska kolumne mapy albo podpis nad suwakiem.
        let d = (4.0 + 5.0 * k) * s * if r[2].min(r[3]) < 30.0 * s { 0.4 } else { 1.0 };
        self.p.frame(r[0] - d, r[1] - d, r[2] + 2.0 * d, r[3] + 2.0 * d, 10.0 * s, 3.0 * s, alpha(GREEN, 1.0 - 0.5 * k));
        self.spot = Some(r);
    }
    /// Obwodka bez ustawiania podswietlenia samouczka.
    fn pulse_plain(&mut self, r: R) {
        let was = self.spot;
        self.pulse(r);
        self.spot = was;
    }
    /// Rysuje tresc w przesunietym ukladzie. Mysz poza `area` jej nie dotyczy, a gdy `live`
    /// jest wylaczone, zostaje po niej tylko miejsce podswietlonej kontrolki.
    fn shifted<T>(&mut self, area: R, off: V2, live: bool, held: bool, f: impl FnOnce(&mut Ink) -> T) -> (T, Option<R>) {
        let mut i = self.i.clone();
        if !(live && (held || self.over(area))) {
            (i.mouse, i.tap, i.pressed) = ([-1.0e6; 2], false, false);
        }
        i.mouse = [i.mouse[0] - off[0], i.mouse[1] - off[1]];
        let from = self.p.shapes.len();
        let mut k = Ink { p: &mut *self.p, i: &i, s: self.s, l: self.l, point: self.point, spot: None, time: self.time, aside: self.aside };
        let t = f(&mut k);
        let spot = k.spot.map(|r| [r[0] + off[0], r[1] + off[1], r[2], r[3]]);
        if live {
            for q in &mut self.p.shapes[from..] {
                for n in 0..4 { q.ab[n] += off[n % 2] }
                if q.geo[0] == 3.0 { q.alt = [q.alt[0] + off[0], q.alt[1] + off[1], q.alt[2], q.alt[3]] }
            }
        } else {
            self.p.shapes.truncate(from);
        }
        (t, spot)
    }
    fn text(&mut self, x: f32, y: f32, t: &str, px: f32, w: Weight, c: Col) -> f32 {
        self.p.text(x, y, t, px * self.s, w, c)
    }
    /// Podpis obok liczby: za dlugi maleje, zamiast na nia wejsc.
    fn name(&mut self, x: f32, y: f32, t: &str, px: f32, free: f32, c: Col) {
        self.squeezed(x, y, t, px, Medium, free, c);
    }
    fn squeezed(&mut self, x: f32, y: f32, t: &str, px: f32, w: Weight, free: f32, c: Col) {
        let full = px * self.s;
        let long = self.p.width(t, full, w);
        self.p.text(x, y, t, if long > free { (full * free / long).floor().max(8.0) } else { full }, w, c);
    }
    fn button(&mut self, r: R, t: &str, on: bool) -> bool {
        let s = self.s;
        let over = self.over(r);
        if on {
            self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, ACCENT);
        } else {
            self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, if over { self.l.edge } else { self.l.deep });
            self.p.frame(r[0], r[1], r[2], r[3], 7.0 * s, 1.5 * s, self.l.edge);
        }
        // Za dlugi podpis maleje, zamiast wyjsc poza przycisk.
        let px = (19.0 * s * ((r[2] - 12.0 * s) / self.p.width(t, 19.0 * s, Medium)).min(1.0)).floor().max(8.0);
        let px = if px >= (19.0 * s).floor() { 19.0 * s } else { px };
        self.p.center(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 + 0.34 * px, t, px, Medium, if on { INK } else { self.l.text });
        self.mark(r, t);
        self.hit(r) || self.reached(t)
    }
    fn switch(&mut self, r: R, name: &str, state: &str, on: bool) -> bool {
        let s = self.s;
        self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, if self.over(r) { self.l.edge } else { self.l.deep });
        self.p.frame(r[0], r[1], r[2], r[3], 7.0 * s, 1.5 * s, self.l.edge);
        let (w, h) = (42.0 * s, 23.0 * s);
        // Miedzy podpisem a przelacznikiem zostaje odstep.
        let free = r[2] - w - 39.0 * s;
        self.name(r[0] + 15.0 * s, r[1] + 24.0 * s, name, 18.5, free, self.l.text);
        self.squeezed(r[0] + 15.0 * s, r[1] + 44.0 * s, state, 15.5, Regular, free, self.l.sub);
        let (x, y) = (r[0] + r[2] - w - 14.0 * s, r[1] + (r[3] - h) / 2.0);
        self.p.rect(x, y, w, h, h / 2.0, if on { ACCENT } else { self.l.edge });
        self.p.disc(if on { x + w - h / 2.0 } else { x + h / 2.0 }, y + h / 2.0, h * 0.36, if on { INK } else { self.l.text });
        self.mark(r, name);
        self.hit(r)
    }
    /// Suwak; zwraca nowa wartosc 0..1, gdy jest ciagniety. Palec rusza go stuknieciem albo ruchem w bok, bo w pionie przewija panel.
    fn slider(&mut self, id: u32, drag: &mut Drag, x: f32, y: f32, w: f32, name: &str, value: &str, k: f32) -> Option<f32> {
        let s = self.s;
        let free = w - self.p.width(value, 18.5 * s, Bold) - 6.0 * s;
        self.name(x, y, name, 17.5, free, self.l.sub);
        self.p.right(x + w, y, value, 18.5 * s, Bold, self.l.text);
        let ly = y + 24.0 * s;
        let k = k.clamp(0.0, 1.0);
        self.p.rect(x, ly - 1.5 * s, w, 3.0 * s, 1.5 * s, self.l.edge);
        self.p.rect(x, ly - 1.5 * s, w * k, 3.0 * s, 1.5 * s, ACCENT);
        if self.i.pressed && self.over([x - 12.0 * s, ly - 14.0 * s, w + 24.0 * s, 28.0 * s]) {
            *drag = if self.i.touch { Drag::Rest(id) } else { Drag::Slider(id) };
        }
        let rest = *drag == Drag::Rest(id);
        if let Some(way) = self.aside.filter(|_| rest) { *drag = if way { Drag::Slider(id) } else { Drag::None } }
        self.mark([x, ly - 14.0 * s, w, 28.0 * s], name);
        let held = *drag == Drag::Slider(id);
        self.p.disc(x + w * k, ly, if held { 11.0 } else { 9.0 } * s, ACCENT);
        self.i.reach.take(name).or_else(|| (held && self.i.left || rest && self.i.tap).then(|| ((self.i.mouse[0] - x) / w).clamp(0.0, 1.0)))
    }
}

/// Liczba po polsku: przecinek, bez zbednych miejsc.
pub fn num(v: f64, places: usize) -> String {
    let t = format!("{:.*}", places, v);
    let t = if t.trim_start_matches('-').chars().all(|c| c == '0' || c == '.') { t.trim_start_matches('-').to_string() } else { t };
    if english() { t } else { t.replace('.', ",") }
}
/// Najwiekszy bor, ktory warto podac liczba. Wiecej jest dopiero wtedy, gdy woda sie wygotowala, a bor zostal.
const ACID: f64 = 4000.0;
pub(crate) fn ppm(v: f64) -> String {
    if v > ACID { format!("{} {} ppm", tr("ponad"), num(ACID, 0)) } else { format!("{} ppm", num(v, 0)) }
}
/// Nazwa projektu w jezyku gry. Rysunek lekcji ma w niej dopisek.
fn titled(name: &str) -> String {
    match name.strip_suffix(" (lekcja)") {
        Some(n) if !crate::tr::table().contains_key(name) => format!("{} ({})", tr(n), tr("lekcja")),
        _ => tr(name).into(),
    }
}
fn length(m: f32) -> String {
    if m < 1.0 { format!("{} cm", num(m as f64 * 100.0, 0)) } else { format!("{} m", num(m as f64, 1)) }
}
/// Jaka czesc wysokosci miedzy paskami zajmuje elektrownia na stojacym telefonie.
const STAND: f32 = 0.45;
/// Wzbogacenia do wyboru [%]: od slabego paliwa RBMK po okretowe.
const ENRICH: [f32; 14] = [0.7, 1.8, 2.0, 2.4, 3.0, 3.6, 4.2, 5.0, 7.0, 8.5, 10.0, 20.0, 45.0, 93.0];
/// Dlugi czas w dobach, miesiacach albo latach.
fn span(days: f64) -> String {
    match days {
        d if d < 90.0 => format!("{} {}", num(d, 0), tr("dni")),
        d if d < 1825.0 => format!("{} {}", num(d / 30.4, 0), tr("mies.")),
        d => format!("{} {}", num(d / 365.0, 0), tr("lat")),
    }
}
/// Moc w dobranych jednostkach.
pub fn watts(mw: f64) -> (String, &'static str) {
    match mw.abs() {
        v if v >= 1.0e6 => (num(mw / 1.0e6, 2), "TW"),
        v if v >= 1.0e4 => (num(mw / 1.0e3, 1), "GW"),
        v if v >= 10.0 => (num(mw, 0), "MW"),
        v if v >= 1.0 => (num(mw, 2), "MW"),
        v if v >= 0.01 => (num(mw * 1000.0, 0), "kW"),
        _ => (num(mw * 1000.0, 2), "kW"),
    }
}
fn clock(t: f64) -> String {
    let s = t.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
}

/// Jezyk wybrany przez gracza.
const TONGUE: &str = "jezyk.txt";

pub struct App {
    paint: Option<Paint>,
    fluid: crate::flow::Fluid,
    pub plan: Plan,
    pub check: Check,
    pub run: Option<Run>,
    /// Proby awarii projektu; brak, gdy ich nie widac.
    pub trials: Option<Vec<crate::trial::Trial>>,
    /// Ktore z tych prob gracz zdal sam i proba, ktora wlasnie przechodzi.
    pub hands: Vec<bool>,
    pub solo: Option<solo::Solo>,
    /// Lekcja kaze przejsc probe, a jej przycisk moze byc nizej, niz siega ekran telefonu. Rozmiar listy, przy ktorej jest juz przewinieta.
    reach: f32,
    /// Doba na probe: liczy sie albo juz policzona. Od kiedy trwa.
    pub contest: Option<crate::contest::Contest>,
    raced: f32,
    /// Numer zlecenia, nad ktorym gracz pracuje.
    pub order: Option<usize>,
    /// Elektrownia z poprzedniego zlecenia, ktora gracz teraz rozbudowuje: placi za roznice.
    pub roots: Option<Plan>,
    /// Zlecenie, ktorego strona jest otwarta w menu, i obrazki na karty.
    pub offer: Option<usize>,
    album: Option<Vec<Option<growth::Page>>>,
    /// Zlecenie na dwa bloki: ten drugi i numer tego na ekranie, liczac od zera.
    pub twin: Option<Box<Twin>>,
    pub block: usize,
    pub real: bool,
    pub tool: Tool,
    pub chosen: Option<u32>,
    drag: Drag,
    /// Gdzie palec dotknal ekranu i czy potem ruszyl w bok, czy w pionie.
    landed: V2,
    aside: Option<bool>,
    /// Ten ruch suwaka ma juz swoj krok cofania.
    marked: bool,
    /// Zakladka w lekcji: co jest w pliku (lekcja i krok) i co zapisano ostatnio (lekcja, krok i suma rysunku).
    halted: Option<Option<(usize, usize)>>,
    pinned: Option<(usize, usize, u64)>,
    /// Poczatek rysowanej rury i jej zalamania.
    trace: Option<(Tap, Vec<V2>)>,
    undo: Vec<Plan>,
    redo: Vec<Plan>,
    pub cam: V2,
    pub zoom: f32,
    /// Okret: widok dopasowuje sie do calego kadluba zamiast do silowni.
    pub whole: bool,
    pub fit: bool,
    pub menu: bool,
    /// Lista projektow otwarta przyciskiem, na wierzchu projektu.
    over: bool,
    /// Czekamy na klikniecie rury do rozerwania.
    pub breaking: bool,
    pub topic: usize,
    /// Mapa rdzenia: czy widac i co pokazuje.
    pub map: bool,
    pub layer: usize,
    pub(crate) naming: bool,
    pub(crate) saved: bool,
    /// Projekt bez zmian, plik, w ktorym lezy, i jego kopia robocza z suma tresci.
    base: Plan,
    home: Option<keep::Home>,
    copy: Option<(String, u64)>,
    /// To elektrownia z karty dyzuru: jej program ma wlasny plik.
    post: bool,
    /// Co ostatnio trafilo do pliku zlecenia albo dyzuru, czy cos jeszcze czeka na zapis i kiedy byl poprzedni.
    kept: String,
    stale: bool,
    put_at: f32,
    /// Ostatni zapis w tle sie nie udal; do kiedy wazne jest ostrzezenie o tym.
    stuck: bool,
    warned: f32,
    /// Kiedy gra zapytala, czy przerwac dyzur.
    parting: f32,
    /// Elektrownia i dyzur z chwili, gdy gra zapowiedziala burze: stad zaczyna sie powtorka.
    eve: Option<Box<(Plant, crate::shift::Shift)>>,
    /// Lista projektow, dopoki menu jest otwarte, i kopia, o ktorej usuniecie gra pyta.
    shelf: Option<Vec<keep::Saved>>,
    doomed: String,
    pub message: Option<(String, f32)>,
    /// Gdzie na ekranie lezy komunikat.
    pub bubble: Option<R>,
    /// Gdzie lezy tablica alarmow i czy jest rozwinieta.
    pub siren: Option<R>,
    /// Gdzie narysowano miasto w burzy.
    pub town: Option<R>,
    pub alarmed: bool,
    /// Tyle miejsca na dole otwartej strony albo szuflady zajmuje komunikat.
    tray: f32,
    pub time: f32,
    pub sounds: Vec<(Snd, f32, f32)>,
    pub loops: [f32; LOOPS],
    pub hdr: Option<f32>,
    pub hdr_on: bool,
    /// Karta nie umie liczyc (WebGL): widoku realistycznego nie ma.
    pub flat: bool,
    /// Karta przygotowala juz widok realistyczny; do tego czasu widac schemat.
    pub ready: bool,
    /// Widok realistyczny zawiodl na tej karcie, wiec zostal schemat. Prosba gracza o jeszcze jedna probe czeka na okno.
    pub beaten: bool,
    pub again: bool,
    /// Czy okno zajmuje caly ekran; brak, gdy nie da sie tego zmienic. Prosba czeka na okno.
    pub full: Option<bool>,
    pub fill: bool,
    /// Adres strony do otwarcia w przegladarce; zabiera go okno.
    pub visit: Option<String>,
    /// Widok 3D pod przezroczystym interfejsem gry.
    pub deep: deep::Deep,
    /// Czy jest widok 3D: na stronie zawsze, a w programie, gdy ma jego pliki.
    pub solid: bool,
    /// Otwarta strona automatyki i wybrana regula.
    pub rules: bool,
    pub rule: Option<usize>,
    /// Na tej samej stronie jest teraz program, i ile linii z niego gracz juz widzial.
    pub program: bool,
    heard: u64,
    /// Edytor programu: tekst, czy slucha klawiatury, o ile jest przewiniety w bok, od kiedy miga kursor.
    pub desk: Desk,
    focus: bool,
    slid: f32,
    beat: f32,
    /// Zmiana gotowego programu zastapilaby wlasny: gracz ma wybrac.
    ask: bool,
    /// Czas stoi, bo gracz pisze; bez tego `paused` jest pauza gracza.
    still: bool,
    /// Gdzie na ekranie widac kod i na jakiej wysokosci zaczyna sie jego pierwsza linia.
    paper: Option<(R, f32)>,
    /// Kod zmienia pole tekstowe strony internetowej, a tu widac tylko wynik.
    pub field: bool,
    /// Tekst dla schowka; zabiera go okno.
    pub copied: Option<String>,
    /// Uwaga do gry, ktora gracz wlasnie rysuje, prosba o nia i obraz, ktory okno ma zapisac do pliku.
    note: Option<note::Note>,
    wish: bool,
    pub snap: Option<std::path::PathBuf>,
    /// Czy cennik zlecenia jest rozwiniety.
    pub prices: bool,
    /// Ile odbiorow oblala proba, do ktorej jest gotowa odpowiedz.
    pub flunked: u32,
    /// Wyposazenie obudowy, ktore gracz ostatnio dodal albo zdjal: jego opis stoi pod przyciskami.
    extra: Option<Extra>,
    /// Ktory to juz rozruch: przy nowym gaz z poprzedniego znika.
    launched: u32,
    /// Hala paliwa: ktora czesc widac (za hakiem, cala, reaktor, plac) i gdzie teraz jest widok.
    pub bay: usize,
    /// Ile sekund kamera jeszcze jedzie sama.
    glide: f32,
    /// Lezacy telefon: czy elektrownia ustapila miejsca komunikatowi albo radzie i ile go zostalo z prawej strony.
    aloud: Option<bool>,
    column: f32,
    /// Lista elementow w zleceniu: co, gdzie konczy sie nazwa, gdzie zaczyna sie cena i ile wynosi [mln zl].
    pub listed: Vec<(Kind, f32, f32, f64)>,
    /// Stojacy telefon: na ktore miejsce rysunku patrzy kamera, gdy elektrownia jest szersza od ekranu.
    lean: Option<f32>,
    /// Fragment okretu, na ktory patrzy kamera, gdy pali sie w nim rakieta.
    eye: Option<R>,
    /// Suchy dok, w ktorym okret wymienia paliwo.
    dock: Option<(Plan, Check)>,
    /// Szerokosc i wysokosc okna w pikselach.
    wide: f32,
    high: f32,
    /// Skala interfejsu wybrana przez wielkosc okna.
    pub scale: f32,
    /// Katalog na projekty i postepy; bez niego gra niczego nie zapisuje.
    pub folder: std::path::PathBuf,
    /// Trwajaca lekcja samouczka i podswietlona kontrolka.
    pub lesson: Option<Lesson>,
    /// Rozdzial samouczka wybrany w menu; bez wyboru ten, w ktorym czeka nastepna lekcja.
    pub chapter: Option<usize>,
    pub spot: Option<R>,
    /// Pikseli ekranu na jednostke systemu; telefony maja okolo trzech.
    pub dpi: f32,
    /// Ostatnio uzyto palca, nie myszy.
    touched: bool,
    /// Maly ekran: panele sa szufladami, a pod spodem jest pasek z przyciskami.
    small: bool,
    /// Telefon trzymany pionowo.
    upright: bool,
    drawer: Option<Side>,
    /// Przewiniecie i wysokosc tresci: lewa szuflada, prawa, lista projektow, automatyka, karta lekcji.
    scroll: [f32; 5],
    tall: [f32; 5],
    /// Ktora tresc palec przewija i gdzie ja trzyma.
    grip: Option<(usize, f32)>,
    /// Co pokazuje karta lekcji: lekcja, krok, cofniecie, podpowiedz i rada. Nowa tresc zaczyna sie od poczatku.
    page: (usize, usize, usize, bool, Option<&'static str>),
    /// Pompa, ktorej przelacznik jest pod mysza.
    hover: Option<u32>,
    /// Do ktorej podswietlonej kontrolki szuflada juz sie przewinela.
    led: &'static str,
    /// Wysokosc strony automatyki w poprzedniej klatce.
    laid: f32,
    /// Karta stabilizatora na rysunku: czy otwarta i gdzie lezy.
    keeper: bool,
    /// Dokad przewinac lewa szuflade, zeby widac bylo przyciski ekipy.
    crews: f32,
    /// Szuflada otwarta wlasnie tym kliknieciem, wiec ono jej nie zamyka.
    summoned: bool,
    pub held: Option<R>,
}

impl App {
    pub fn new() -> Self {
        let plan = Plan::ready(Fuel::Bwr);
        App {
            paint: Some(Paint::new()),
            fluid: Default::default(),
            check: plan.check(),
            run: None,
            trials: None,
            hands: vec![],
            solo: None,
            reach: 0.0,
            contest: None,
            raced: 0.0,
            order: None,
            roots: None,
            offer: None,
            album: None,
            twin: None,
            block: 0,
            real: false,
            tool: Tool::Select,
            chosen: None,
            drag: Drag::None,
            landed: [0.0; 2],
            aside: None,
            marked: false,
            halted: None,
            pinned: None,
            trace: None,
            undo: vec![],
            redo: vec![],
            cam: [0.0; 2],
            zoom: 1.0,
            whole: false,
            fit: true,
            menu: true,
            over: false,
            breaking: false,
            topic: 0,
            keeper: false,
            held: None,
            map: true,
            layer: 0,
            naming: false,
            hover: None,
            saved: true,
            base: plan.clone(),
            plan,
            home: None,
            copy: None,
            post: false,
            kept: String::new(),
            stale: false,
            put_at: -1.0e6,
            stuck: false,
            warned: 0.0,
            parting: f32::NEG_INFINITY,
            eve: None,
            shelf: None,
            doomed: String::new(),
            message: None,
            bubble: None,
            siren: None,
            town: None,
            alarmed: false,
            tray: 0.0,
            time: 0.0,
            sounds: vec![],
            loops: [0.0; LOOPS],
            hdr: None,
            hdr_on: true,
            flat: false,
            ready: true,
            beaten: false,
            again: false,
            full: None,
            fill: false,
            visit: None,
            deep: Default::default(),
            solid: false,
            rules: false,
            rule: None,
            program: false,
            heard: 0,
            desk: Desk::default(),
            focus: false,
            slid: 0.0,
            beat: 0.0,
            ask: false,
            still: false,
            paper: None,
            field: false,
            note: None,
            wish: false,
            snap: None,
            copied: None,
            prices: false,
            flunked: 0,
            extra: None,
            launched: 0,
            bay: 0,
            glide: 0.0,
            aloud: None,
            column: 0.0,
            listed: vec![],
            lean: None,
            eye: None,
            dock: None,
            wide: 0.0,
            high: 0.0,
            scale: 1.0,
            folder: Default::default(),
            lesson: None,
            chapter: None,
            spot: None,
            dpi: 1.0,
            touched: false,
            small: false,
            upright: false,
            drawer: None,
            scroll: [0.0; 5],
            tall: [0.0; 5],
            crews: 0.0,
            summoned: false,
            grip: None,
            page: Default::default(),
            led: "",
            laid: 0.0,
        }
    }

    /// Woda i para na rysunku. Osobno od `frame`, bo testy sterowania ich nie potrzebuja.
    pub fn flow(&mut self, dt: f32) {
        if self.noting() { return }
        let paint = self.paint.as_mut().expect("pioro");
        let docked = self.dock.is_some();
        let Some(r) = self.run.as_ref().filter(|r| !docked || r.hall.as_ref().is_none_or(|h| !h.inside)) else { return self.fluid.clear() };
        let sight = crate::flow::Sight { plan: &self.plan, check: &self.check, p: &r.plant, m: r.motion };
        paint.rows = self.fluid.run(&sight, self.launched, if r.paused { 0.0 } else { dt }, &mut paint.sheet);
    }
    pub fn paint(&mut self) -> &mut Paint {
        self.paint.as_mut().expect("pioro")
    }
    /// Czy na malym ekranie jest wysuniety panel.
    pub fn drawn(&self) -> bool {
        self.drawer.is_some()
    }
    pub fn small(&self) -> bool {
        self.small
    }
    /// Ile tekstu karty lekcji chowa sie jeszcze na dole; do konca przewija palec albo kolko.
    pub fn unread(&self) -> f32 {
        self.tall[4] - self.scroll[4]
    }
    /// Czy gracz wpisuje nazwe projektu; na telefonie pyta o nia przegladarka.
    pub fn naming(&self) -> bool {
        self.naming
    }
    pub fn rename(&mut self, name: Option<String>) {
        self.naming = false;
        if let Some(n) = name.map(|n| n.trim().chars().take(40).collect::<String>()).filter(|n| !n.is_empty()) {
            self.plan.name = n;
            (self.saved, self.stale) = (false, true);
        }
    }
    fn say(&mut self, t: impl Into<String>) {
        self.message = Some((t.into(), 4.0));
    }
    /// Schemat albo widok realistyczny.
    fn show(&mut self, real: bool) {
        if self.rig().is_some() || real && self.dimmed() { return }
        self.real = real && !self.flat;
        if self.real && std::mem::take(&mut self.beaten) { self.again = true }
        if real && self.flat {
            self.say(tr("Widok realistyczny liczy parę i światło na karcie graficznej przez WebGPU, a ta przeglądarka go nie udostępnia. Schemat pokazuje to samo i działa w całości."));
        }
    }
    /// Czy na ekranie ma byc teraz widok realistyczny, choc karta moze go jeszcze przygotowywac.
    pub fn vivid(&self) -> bool {
        self.real && !self.flat && self.run.is_some() && !self.yields()
    }
    /// Karta nie narysowala widoku realistycznego: zostaje schemat i jedno zdanie wyjasnienia.
    pub fn plain(&mut self) {
        (self.real, self.beaten, self.again) = (false, true, false);
        self.message = Some((tr("Ta karta graficzna nie poradziła sobie z widokiem realistycznym, więc widzisz schemat, który pokazuje to samo.").into(), 9.0));
    }
    pub fn open(&mut self, p: Plan) {
        (self.run, self.trials) = (None, None);
        self.retire();
        self.put_by();
        let left = self.copy.is_some();
        (self.order, self.roots, self.offer, self.album) = (None, None, None, None);
        (self.twin, self.block) = (None, 0);
        (self.trials, self.contest) = (None, None);
        self.plan = p;
        self.base = self.plan.clone();
        (self.home, self.copy, self.post, self.stale) = (None, None, false, false);
        (self.kept, self.warned) = (String::new(), 0.0);
        self.check = self.plan.check();
        self.run = None;
        (self.chosen, self.lean) = (None, None);
        self.trace = None;
        self.undo.clear();
        self.redo.clear();
        self.fit = true;
        self.whole = false;
        self.menu = false;
        self.saved = true;
        self.breaking = false;
        self.lesson = None;
        self.drawer = None;
        self.keeper = false;
        (self.rules, self.rule) = (false, None);
        self.desk = Desk::default();
        if left { self.say(tr("Niezapisany projekt czeka na liście Twoje projekty.")) }
    }
    pub fn learn(&mut self, n: usize) {
        let l = Lesson::new(n);
        self.open(l.sheet());
        self.tool = Tool::Select;
        self.topic = 0;
        self.real = false;
        // Lekcja, ktora uczy otwierac mape rdzenia, zaczyna sie z zamknieta.
        self.map &= !l.course().steps.iter().any(|s| matches!(s.goal, Goal::Do("Rdzeń", _)));
        self.layer = 0;
        self.prices &= !l.course().uses(PRICES);
        self.order = l.course().order();
        if l.course().twins() { self.twin = Some(Box::new(Twin::new(l.sheet()))) }
        self.lesson = Some(l);
    }
    /// Zmienia jezyk. Komunikat jest juz zlozony w poprzednim, wiec znika.
    fn other_tongue(&mut self) {
        set_english(!english());
        self.message = None;
        // Bez zapisu gra przy nastepnym starcie znowu wezmie jezyk systemu, wiec nie ma o czym mowic graczowi.
        let _ = store::write(&self.folder.join(TONGUE), if english() { "en" } else { "pl" });
    }
    /// Jezyk na start: ten, ktory gracz sam wybral, a bez wyboru polski w polskim systemie i angielski w kazdym innym.
    pub fn greet(&mut self, polish: bool) {
        let mine = store::read(&self.folder.join(TONGUE));
        set_english(match mine.as_deref().map(str::trim) { Some("en") => true, Some("pl") => false, _ => !polish });
    }
    fn diary(&self) -> std::path::PathBuf {
        self.folder.join("samouczek.txt")
    }
    /// Numery ukonczonych lekcji.
    fn learned(&self) -> Vec<usize> {
        store::read(&self.diary()).unwrap_or_default().split_whitespace().filter_map(|w| w.parse().ok()).collect()
    }
    /// Przechodzi do nastepnego kroku lekcji albo cofa sie, gdy ktos cos rozebral.
    fn teach(&mut self, dt: f32) {
        self.rehearse();
        let Some(l) = &self.lesson else { return };
        // Puszczenie suwaka trafiloby w to, co odslania zamkniety panel.
        if matches!(self.drag, Drag::Slider(_)) { return }
        let (n, was, steps) = (l.n, l.at, l.course().steps);
        let marks: Option<Vec<_>> = self.trials.as_ref().filter(|_| self.order.is_some() && l.marks(&self.plan).is_none_or(|m| m.1 != was)).and_then(|t| t.iter().map(|t| Some((t.case, t.done?.good))).collect());
        let anew = l.launched != self.launched;
        let (mut at, mut far) = (was, l.far);
        if at < steps.len() {
            let edit = |k: usize| matches!(steps[k].goal, Goal::Do("Projekt", _));
            if self.run.is_none() {
                // Naprawiony rysunek wraca tam, skad go cofnieto: kroki po drodze pokazuja, co bylo przed zmiana.
                at = at.max(std::mem::take(&mut far));
                // Kto wrocil do projektu, zanim przeczytal do konca, i tak mial tam wrocic.
                if matches!(steps[at].goal, Goal::Read) && at + 1 < steps.len() && edit(at + 1) { at += 1 }
                // Zatrzymana elektrownia wraca do kroku z uruchomieniem.
                if let Some(k) = l.base(at).filter(|_| !edit(at)) { at = k }
                // W zadaniu gracz moze zmienic takze to, co ustawil w lekcji.
                let task = steps[..=at].iter().rposition(|s| matches!(s.goal, Goal::Try(_))).unwrap_or(0);
                if let Some(k) = (0..at).find(|&k| steps[k].goal.build() && !(k < task && matches!(steps[k].goal, Goal::Tune(..) | Goal::Boost(..))) && !steps[k].goal.met(self)) {
                    (at, far) = if self.drag == Drag::None { (k, at) } else { (was, l.far) };
                }
            } else if anew {
                // Elektrownia ruszyla od nowa, wiec to, co w niej zrobiono, przepadlo.
                if let Some(k) = l.working() { at = k }
            }
            if at == was {
                if let Some(k) = l.undone(self) { at = k }
            }
        }
        if let Some(r) = self.run.as_mut().filter(|_| anew && steps[at.min(steps.len())..].iter().find(|s| !matches!(s.goal, Goal::Start)).is_some_and(|s| s.raw)) { r.rewind() }
        while steps.get(at).is_some_and(|s| s.goal.met(self)) { at += 1 }
        let l = self.lesson.as_mut().unwrap();
        (l.launched, l.far) = (self.launched, far);
        if let Some(m) = marks { l.graded = Some((self.plan.clone(), m, was)) }
        if anew { l.waited = 0.0 }
        if let Some((r, pace)) = self.run.as_ref().filter(|r| !r.paused).zip(steps.get(at).and_then(|s| s.goal.pace())) { l.waited += dt * (r.speed / pace).min(1.0) }
        self.advance(n, was, at);
        // Klopot naprawiony w szufladzie, a nastepne miejsce do klikniecia lezy na rysunku pod nia.
        let stuck = steps.get(at).is_some_and(|s| s.goal.trouble(self).is_some());
        if self.small && at == was && !stuck && self.lesson.as_ref().is_some_and(|l| l.stuck) && self.aim().is_some() { self.drawer = None }
        self.lesson.as_mut().unwrap().stuck = stuck;
        // Nowy rozruch moze wrocic do tego samego kroku.
        if let Some((r, s)) = self.run.as_mut().zip(steps.get(at)).filter(|_| anew) {
            r.paused |= s.halt;
            if let Some(crew) = s.crew.filter(|_| at == was) { crew(r) }
        }
    }
    fn advance(&mut self, n: usize, was: usize, at: usize) {
        if at == was { return }
        let l = self.lesson.as_mut().unwrap();
        (l.at, l.back, l.asked, l.waited, l.flew) = (at, 0, false, 0.0, false);
        let steps = COURSES[n].steps;
        if self.small && !self.rules && at > was && matches!(steps[was].goal, Goal::Do("Poziom wody" | "Bor w wodzie" | "Ksenon w paliwie" | "Najgorętsza kula" | "Ciśnienie helu" | "Ciśnienie w reaktorze" | "Woda w stabilizatorze" | "Prędkość okrętu" | "Moderator" | "Dawka na zewnątrz" | "Ciśnienie w skraplaczu", _))
            // Mapa lezy pod panelem: przy powtorce, gdy jest juz otwarta, nastepnego przycisku nie dalo sie nacisnac.
            && !steps.get(at).is_some_and(|s| matches!(s.goal, Goal::Do("Zużycie" | "Miesiąc pracy", _))) {
            // Wzor, o ktory chodzi, jest na dole tego panelu.
            self.scroll[1] = f32::MAX;
        } else if !(at > was && steps[was].goal.asks(PRICES)) {
            // Nastepna wskazowka jest na karcie, ktora szuflada zaslania.
            self.drawer = None;
        }
        // W warsztacie nic nie minie bez gracza, a skutek ma byc widoczny od razu.
        if let Some(r) = self.run.as_mut().filter(|r| r.bench.is_none()) {
            // Zaden krok nie moze minac, zanim gracz go przeczyta.
            r.speed = r.speed.min(steps.get(at).and_then(|s| s.goal.pace()).unwrap_or(1.0));
        }
        if at > was {
            self.sounds.push((Snd::Click, 0.35, 1.6));
            // Zaznaczony element zaslania rysunek i zajmuje panel, a widok ma objac nastepne miejsce.
            self.chosen = None;
            if self.run.is_none() { self.fit = true }
            if steps.get(at).is_some_and(|s| s.goal.draws() || s.goal.asks(PRICES) || matches!(s.goal, Goal::Try(_)) && self.order.is_some()) { self.trials = None }
        }
        if let Some(r) = self.run.as_mut().filter(|_| steps.get(at).is_some_and(|s| s.halt)) { r.paused = true }
        if let Some((r, crew)) = self.run.as_mut().zip(steps.get(at).and_then(|s| s.crew)) { crew(r) }
        if at == steps.len() {
            self.chapter = None;
            let mut done = self.learned();
            if !done.contains(&n) {
                done.push(n);
                let text: Vec<String> = done.iter().map(|n| n.to_string()).collect();
                if let Err(e) = store::write(&self.diary(), &text.join(" ")) {
                    self.say(format!("{} {e}", tr("Nie udało się zapisać:")));
                }
            }
        }
    }
    /// Czy na kartce jest magiczne zrodlo z samouczka zamiast rdzenia.
    fn magic(&self) -> bool {
        self.lesson.as_ref().map_or_else(|| self.plan.first(Kind::Core).is_some_and(|c| c.fuel == Fuel::Magic), |l| l.course().fuel == Fuel::Magic)
    }
    /// Nazwa i opis elementu; przy magicznym zrodle basen jest czajnikiem.
    fn called(&self, k: Kind) -> (&'static str, &'static str) {
        match k {
            Kind::Core if self.magic() => ("Źródło ciepła", "Magiczne: daje tyle ciepła, ile nastawisz, i gaśnie od razu po wyłączeniu."),
            Kind::Core if self.plan.space() => ("Rdzeń silnika", "Uran w grafitowych prętach z kanałami. Wodór płynie nimi wzdłuż osi i nagrzewa się do 2400 °C."),
            Kind::Pool if self.magic() => ("Czajnik", "Otwarte naczynie z wodą. Para ucieka w powietrze."),
            // W lekcji o budowaniu RBMK reaktora jeszcze nie ma, ale wiadomo, jaki to bedzie.
            Kind::Vessel | Kind::Lid if [Some(&self.plan), self.lesson.as_ref().map(|l| &l.model)].into_iter().flatten().any(|p| p.first(Kind::Vessel).is_some_and(|v| v.drum)) => crate::rbmk::about(k),
            _ => (k.name(), k.about()),
        }
    }
    /// Czy lekcja czeka na zaznaczenie elementu, ktory ma sie zmienic.
    fn unpicked(&self) -> bool {
        let Some(Goal::Pick(k, ..)) = self.lesson.as_ref().and_then(|l| l.step()).map(|s| &s.goal) else { return false };
        self.run.is_none() && self.plan.first(*k).is_some_and(|i| self.chosen != Some(i.id))
    }
    /// Ktora kontrolke podswietlic. Kod i jego przyciski widac dopiero na stronie programu.
    fn point(&self) -> &'static str {
        match self.wanted() {
            "Kod" | "Program" | "Uruchom program" | "Uruchom zmiany" | "Uruchom od nowa" if !(self.rules && self.program) => if self.rules || self.small || self.run.is_none() { "Program" } else { "Automatyka" },
            name => name,
        }
    }
    fn wanted(&self) -> &'static str {
        let Some(l) = self.lesson.as_ref().filter(|_| !self.menu) else { return "" };
        let Some(step) = l.step() else { return "" };
        // Kontrolki elementu widac dopiero, gdy jest zaznaczony.
        if self.unpicked() { return "" }
        if let Some((_, fix)) = step.goal.trouble(self) {
            return fix;
        }
        let done = self.trials.as_ref().map(|t| t.iter().all(|t| t.done.is_some()));
        match step.goal {
            Goal::Tune(k, name, _) if self.chosen.is_some() && self.chosen == self.plan.first(k).map(|i| i.id) => name,
            Goal::Boost(r, _) if self.chosen.is_some() && self.chosen == pump(&self.plan, &self.check, r).map(|i| i.id) => "Wydajność",
            // Proby licza sie chwile, a potem ich tabela zaslania rysunek.
            Goal::Do("Próby awarii" | "Odbiór", _) if done.is_some() => "",
            Goal::Try(_) if l.course().guards() => match done { None if self.order.is_some() => if l.marks(&self.plan).is_some_and(|m| m.0.iter().any(|m| !m.1)) { "" } else { "Odbiór" }, None => "Próby awarii", Some(true) => "Zamknij", Some(false) => "" },
            Goal::Try(_) if l.course().design() && self.run.as_ref().is_some_and(|r| r.bench.is_none() && r.speed < 60.0) => "60×",
            Goal::Do("Pęknięcie rury", _) if self.breaking => "",
            Goal::Place(k) | Goal::Add(k) if self.tool != Tool::Place(k) => self.called(k).0,
            Goal::Drop(k) if self.chosen.and_then(|id| self.plan.item(id)).is_some_and(|i| i.kind == k) => "Usuń",
            Goal::Wall(_) if self.tool != Tool::Place(Kind::Wall) => Kind::Wall.name(),
            Goal::Gear(k, ..) if self.tool != Tool::Place(k) => k.name(),
            Goal::Join(..) | Goal::Fork(..) if self.tool != Tool::Pipe => "Rura",
            Goal::Start => "Uruchom",
            // Tempo i tak dobiera gra, wiec zostaje czekac.
            Goal::Do("Tempo auto", _) if self.run.as_ref().and_then(|r| r.exam.as_ref()).is_some_and(|e| e.auto) => "",
            Goal::Read => "Dalej",
            // Na telefonie otwarte pomiary zaslaniaja karte z nowym poleceniem, wiec najpierw trzeba je zamknac.
            Goal::Do(..) if step.goal.pace().is_some() && self.small && self.drawer == Some(Side::Right) && l.waited == 0.0 => "Dalej",
            // Tempo juz wybrane, zostaje czekac.
            Goal::Do(b, _) if step.goal.pace().is_none_or(|v| self.run.as_ref().is_some_and(|r| r.speed < v)) => b,
            Goal::Set(b, ..) | Goal::Pick(_, b, _) => b,
            Goal::Fly(_, good) if self.desk.fault().is_none() && good(&l.dry[0]) => self.fly_name(),
            Goal::Write(..) | Goal::Fly(..) => "Kod",
            Goal::Crane(..) => match self.next() { To::Press(b) => b, _ => self.target_name() },
            Goal::Try(_) if l.asked && self.tool == Tool::Place(Kind::Pump) => "",
            Goal::Try(_) if l.asked => step.tip(self).map_or("", |h| h.0),
            _ => "",
        }
    }
    /// Co teraz kliknac i gdzie to jest: na telefonie wiekszosc kontrolek siedzi w szufladach.
    fn cue(&self) -> Option<String> {
        let step = self.lesson.as_ref()?.step()?;
        let small = self.small;
        let name = self.point();
        let at = match (name, &step.goal) {
            ("", g) => {
                if g.slip(self).is_some() && !self.unpicked() { return None }
                return Some(tr(match g {
                    Goal::Place(_) if small => "Stuknij zaznaczone miejsce.",
                    Goal::Place(_) => "Kliknij zaznaczone miejsce.",
                    Goal::Add(_) if small => "Stuknij wolne miejsce na rysunku.",
                    Goal::Add(_) => "Kliknij wolne miejsce na rysunku.",
                    Goal::Wall(_) => "Przeciągnij od jednego końca zaznaczenia do drugiego.",
                    Goal::Gear(..) if small => "Stuknij rurę w zielonym kółku.",
                    Goal::Gear(..) => "Kliknij rurę w zielonym kółku.",
                    Goal::Join(..) | Goal::Fork(..) if self.trace.is_some() => "Teraz wybierz drugie zielone kółko.",
                    Goal::Join(..) | Goal::Fork(..) if small => "Stuknij jedno z zielonych kółek.",
                    Goal::Join(..) | Goal::Fork(..) => "Kliknij jedno z zielonych kółek.",
                    Goal::Try(_) if step.quiz() && self.lesson.as_ref().is_some_and(|l| l.asked && (!l.course().design() || self.run.is_some() || self.trials.is_some())) => "Teraz wystarczy poczekać.",
                    Goal::Try(_) if step.quiz() && !self.lesson.as_ref().is_some_and(|l| l.asked) => "Gdy nie wiesz, co dalej, naciśnij Podpowiedź.",
                    Goal::Lift(_) if !small => "Przeciągnij element w zaznaczone miejsce.",
                    Goal::Lift(k) if self.chosen == self.plan.first(*k).map(|i| i.id) => "Przeciągnij go palcem w zaznaczone miejsce.",
                    Goal::Lift(_) => "Stuknij generator awaryjny, żeby go zaznaczyć.",
                    Goal::Move(..) if !small => "Przeciągnij pompę z zielonego kółka w zaznaczone miejsce.",
                    Goal::Move(r, _) if self.chosen.is_some() && self.chosen == pump(&self.plan, &self.check, *r).map(|i| i.id) => "Przeciągnij ją palcem w zaznaczone miejsce.",
                    Goal::Move(..) => "Stuknij pompę w zielonym kółku.",
                    Goal::Boost(..) if small => "Stuknij pompę w zielonym kółku.",
                    Goal::Boost(..) => "Kliknij pompę w zielonym kółku.",
                    Goal::Tune(..) | Goal::Pick(..) | Goal::Drop(_) if small => "Stuknij element w zielonym kółku.",
                    Goal::Tune(..) | Goal::Pick(..) | Goal::Drop(_) => "Kliknij element w zielonym kółku.",
                    Goal::Do("Pęknięcie rury", _) if small => "Stuknij rurę w zielonym kółku.",
                    Goal::Do("Pęknięcie rury", _) => "Kliknij rurę w zielonym kółku.",
                    Goal::Try(_) if self.order.is_some() && self.run.is_none() && self.trials.is_none() => "Zmień projekt i zrób odbiór.",
                    Goal::Try(_) if self.lesson.as_ref().is_some_and(|l| l.course().design()) && self.run.is_none() && self.trials.is_none() => "Zmień projekt i uruchom elektrownię.",
                    Goal::Try(_) if self.lesson.as_ref().is_some_and(|l| l.course().design()) => "Teraz wystarczy poczekać.",
                    Goal::Try(_) => "Użyj dowolnych suwaków.",
                    _ => "Teraz wystarczy poczekać.",
                }).to_string());
            }
            ("Dalej", _) => return None,
            ("Kod", Goal::Write(t, _) | Goal::Fly(t, _)) => return Some(tr(t).to_string()),
            ("Kod", _) => return None,
            ("Automatyka", _) if self.run.is_some() && !small => "Naciśnij u góry:",
            (n, _) if HAND.contains(&n) && !self.keeper => return Some(tr(if small { "Stuknij stabilizator na rysunku." } else { "Kliknij stabilizator na rysunku." }).to_string()),
            (n, _) if HAND.contains(&n) => "Naciśnij w panelu:",
            _ if self.target().is_some() => match (self.again_there(), small) {
                (false, true) => "Stuknij na rysunku:",
                (false, false) => "Kliknij na rysunku:",
                (true, true) => "Stuknij jeszcze raz:",
                (true, false) => "Kliknij jeszcze raz:",
            },
            (LEAVE, _) if small => "Naciśnij na dole:",
            (FUEL, _) if !small => "Naciśnij po lewej na dole:",
            _ if self.in_hall() && !matches!(name, "1×") => if small { "Naciśnij przycisk:" } else { "Naciśnij po lewej:" },
            ("Projekt" | "Realistyczny" | "Blok 1" | "Blok 2" | "1×" | "10×" | "60×" | "600×", _) => "Naciśnij u góry:",
            ("Uruchom" | "SCRAM" | "Skasuj SCRAM" | "Włącz źródło", _) if small => "Naciśnij na dole:",
            ("Uruchom", _) => "Naciśnij po prawej na dole:",
            ("Odbiór", _) if small => "Naciśnij u góry:",
            ("Próby awarii" | "Odbiór", _) => if small { "Otwórz Sprawdź i naciśnij:" } else { "Naciśnij po prawej:" },
            ("Zacznij dyżur", _) => "Naciśnij pod wynikami:",
            (SOLO, _) => "Naciśnij przy próbie:",
            ("Wróć do prób", _) => "Naciśnij pod oceną:",
            ("Pauza", _) => "Naciśnij u góry:",
            ("Zacznij od gotowca" | PRICES, _) => if small { "Otwórz Sprawdź i naciśnij:" } else { "Naciśnij po prawej:" },
            ("Zamknij", _) if self.trials.is_some() => "Przeczytaj wyniki i naciśnij:",
            ("Automatyka", _) if self.run.is_none() => if small { "Otwórz Elementy i naciśnij:" } else { "Naciśnij po lewej na dole:" },
            ("Próg", _) => "Przesuń suwak:",
            ("Szerokość" | "Wysokość" | "Wydajność" | "Wzbogacenie paliwa", _) => if small { "Otwórz Właściwości i przesuń suwak:" } else { "W panelu po prawej przesuń suwak:" },
            ("Cofnij", _) => "Naciśnij na dole:",
            ("Usuń", _) => if small { "Naciśnij na dole:" } else { "W panelu po prawej naciśnij:" },
            ("Rura" | "Pompa", Goal::Try(_)) | (_, Goal::Add(_)) => if small { "Otwórz Elementy i wybierz:" } else { "Wybierz z listy po lewej:" },
            (_, Goal::Pick(..)) => if small { "Otwórz Właściwości i naciśnij:" } else { "W panelu po prawej naciśnij:" },
            _ if self.rules => if small { "Stuknij:" } else { "Kliknij:" },
            ("Od nowa", _) if self.rig().is_some() => if small { "Naciśnij przycisk:" } else { "Naciśnij po lewej:" },
            ("Od nowa" | "Rozruch", _) if !small => "Naciśnij po lewej na dole:",
            (_, g) if g.build() => if small { "Otwórz Elementy i wybierz:" } else { "Wybierz z listy po lewej:" },
            (n, Goal::Set(b, now, [lo, ..])) if n == *b && small && self.rig().is_some() => if self.run.as_ref().is_some_and(|r| now(r) < *lo) { "Przesuń w prawo suwak:" } else { "Przesuń w lewo suwak:" },
            ("RBMK", _) if small => "Naciśnij przycisk:",
            ("Rdzeń", _) => "Naciśnij u góry:",
            ("Rura za zaworem" | "Rura przed zaworem" | "Rura przed pompą" | "Rura za pompą" | "Rura z basenu" | "Rura do basenu" | "Rura chłodząca" | "Rura za turbiną" | "Zawór na rurze parowej" | "Zawór na rurze do podgrzewacza", _) => if small { "Stuknij na rysunku:" } else { "Kliknij na rysunku:" },
            ("Zużycie" | "Miesiąc pracy" | "Najciemniejsza kolumna", _) => if small { "Stuknij na mapie rdzenia:" } else { "Kliknij na mapie rdzenia:" },
            ("Poziom wody" | "Gaz przed dyszą" | "Bor w wodzie" | "Ksenon w paliwie" | "Najgorętsza kula" | "Ciśnienie helu" | "Ciśnienie w reaktorze" | "Woda w stabilizatorze" | "Prędkość okrętu" | "Moderator" | "Dawka na zewnątrz" | "Ciśnienie w skraplaczu", _) => if small { "Otwórz Pomiary i wybierz:" } else { "Kliknij po prawej:" },
            (n, Goal::Set(b, now, [lo, ..])) if n == *b => match (self.run.as_ref().is_some_and(|r| now(r) < *lo), small) {
                (true, true) => "Otwórz Sterowanie i przesuń w prawo suwak:",
                (true, false) => "W panelu po lewej przesuń w prawo suwak:",
                (false, true) => "Otwórz Sterowanie i przesuń w lewo suwak:",
                (false, false) => "W panelu po lewej przesuń w lewo suwak:",
            },
            ("Moc zadana" | "Ciąg zadany" | "Blok 1: moc zadana" | "Blok 2: moc zadana", _) => if small { "Otwórz Sterowanie i przesuń:" } else { "W panelu po lewej przesuń suwak:" },
            ("Otwarcie obejścia", _) => if small { "Otwórz Sterowanie i przesuń w prawo suwak:" } else { "W panelu po lewej przesuń w prawo suwak:" },
            _ => if small { "Otwórz Sterowanie i naciśnij:" } else { "Naciśnij po lewej:" },
        };
        Some(format!("{} {}", tr(at), tr(name)))
    }
    /// Miejsce na rysunku pracujacej elektrowni, w ktore lekcja kaze kliknac, i rura, ktora tam jest.
    fn aim(&self) -> Option<(V2, u32)> {
        match self.point() {
            n if n.starts_with("Rura ") => crack(&self.plan, &self.check, n),
            n if HAND.contains(&n) && !self.keeper => self.plan.first(Kind::Pressurizer).map(|i| (i.center(), i.id)),
            n @ ("Zawór na rurze parowej" | "Zawór na rurze do podgrzewacza") => {
                let role = if n.ends_with("podgrzewacza") { Role::Bleed } else { Role::Main };
                let c = self.check.chains.iter().find(|c| c.role == role)?;
                c.gear.iter().filter_map(|g| self.plan.item(g.0)).find(|i| i.kind == Kind::Valve).map(|i| (i.center(), i.id))
            }
            _ if self.breaking && self.lesson.as_ref().and_then(|l| l.step()).is_some_and(|s| s.goal.asks("Pęknięcie rury")) => weak(&self.plan, &self.check),
            _ => None,
        }
    }
    /// Czy w lekcji wolno teraz uzyc tego narzedzia na rysunku; inne czekaja, az przyjdzie ich krok.
    fn allowed(&self, t: Tool) -> bool {
        match self.lesson.as_ref().and_then(|l| l.step()).map(|s| &s.goal) {
            Some(Goal::Place(k) | Goal::Gear(k, _)) => t == Tool::Place(*k),
            Some(Goal::Wall(_)) => t == Tool::Place(Kind::Wall),
            Some(Goal::Join(..) | Goal::Fork(..)) => t == Tool::Pipe,
            _ => true,
        }
    }
    fn mark(&mut self) {
        if self.undo.last() != Some(&self.plan) {
            self.undo.push(self.plan.clone());
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.saved = false;
    }
    fn changed(&mut self) {
        self.stale = true;
        crate::rbmk::settle(&mut self.plan);
        self.check = self.plan.check();
        (self.trials, self.contest) = (None, None);
    }
    pub fn start(&mut self) {
        self.tidy();
        self.launch(Run::new);
    }
    /// Rozruch od zimnego reaktora.
    pub fn start_cold(&mut self) {
        self.launch(Run::cold);
    }
    fn launch(&mut self, make: fn(&Check, &Plan) -> Option<Run>) {
        self.put_by();
        if let Some(p) = self.lesson.as_ref().and_then(|l| l.site()) { (self.check, self.plan) = (p.check(), p) }
        self.run = make(&self.check, &self.plan);
        self.dock = crate::refuel::dock(&self.plan).map(|p| { let mut c = p.check(); c.spec = self.check.spec; (p, c) });
        if let Some(t) = &mut self.twin { t.run = None }
        self.launched += 1;
        self.eve = None;
        self.drawer = None;
        self.breaking = false;
        self.tool = Tool::Select;
        self.trace = None;
        self.chosen = None;
        self.fit = true;
        self.aloud = None;
        if self.run.is_none() {
            let why = self.check.notes.iter().find(|n| n.0 == Level::Bad).map_or("Projekt jest niepełny".into(), |n| n.1.clone());
            self.say(tr(&why).to_string());
        } else {
            self.sounds.push((Snd::Click, 0.6, 1.0));
            self.topic = if self.check.spec.is_some_and(|k| k.open) { 1 } else { 0 };
        }
        if let Some((r, l)) = self.run.as_mut().zip(self.lesson.as_ref()) { r.shift = l.course().duty(&mut r.plant) }
        if self.run.is_some() && self.lesson.is_some() && self.twin.is_some() { self.start_lesson_twin() }
    }
    fn field(&self, w: f32, h: f32) -> R {
        let s = self.scale;
        if self.small {
            let (top, low) = self.bars();
            return [0.0, top, w, h - top - low];
        }
        let top = 72.0 * s + self.strip();
        [300.0 * s, top, w - 670.0 * s, h - top]
    }
    /// Wysokosc paskow na malym ekranie: u gory i u dolu.
    fn bars(&self) -> (f32, f32) {
        let s = self.scale;
        (if (self.run.is_some() || self.order.is_some() && !self.menu) && self.upright { 124.0 * s } else { 72.0 * s } + self.strip(), 72.0 * s)
    }
    /// Na krotkim lezacym telefonie karta i kolumny sa wezsze, zeby zostalo miejsce na rysunek.
    fn slim(&self, w: f32) -> f32 {
        if self.small && !self.upright { (w / (1125.0 * self.scale)).min(1.0) } else { 1.0 }
    }
    /// Dokad w dol moze siegac karta lekcji.
    fn sill(&self, w: f32, h: f32) -> f32 {
        let s = self.scale;
        if !self.small { return h - 10.0 * s }
        let f = self.field(w, h);
        if !self.upright { return f[1] + f[3] - 5.0 * s }
        // Miedzy karta a tym, co lezy na dole, musi byc jeszcze widac rysunek.
        if self.in_hall() { return self.stage(w, h).1[1] - 115.0 * s }
        if let Some(c) = self.console(w, h) { return c[1] - 142.0 * s }
        self.keeper_box(w, h).map_or(f[1] + f[3] * 0.7, |c| c[1] - 110.0 * s)
    }
    /// Czesc pola, ktorej nie zaslania karta lekcji.
    fn clear(&self, w: f32, h: f32) -> R {
        let f = self.field(w, h);
        match &self.lesson {
            Some(l) if self.small && self.upright => {
                let y = (l.card[1] + l.card[3]).clamp(f[1], f[1] + f[3] * 0.7);
                self.beside([f[0], y, f[2], f[1] + f[3] - y], w, h)
            }
            Some(l) if self.small => self.beside([f[0], f[1], f[2] - l.card[2].min(f[2] * 0.5), f[3]], w, h),
            _ => self.beside(f, w, h),
        }
    }
    /// Miejsce na cala strone albo tabele obok karty lekcji.
    fn aside(&self, w: f32, h: f32) -> R {
        let f = self.field(w, h);
        let r = match &self.lesson {
            Some(_) if self.small => {
                let c = self.clear(w, h);
                [c[0], c[1], c[2] - if self.upright { 0.0 } else { 10.0 * self.scale }, c[3]]
            }
            // Zaraz po zmianie okna karta lezy jeszcze po staremu, na przyklad tam, gdzie na pionowym telefonie.
            Some(l) if l.card[2] > 0.0 => [f[0], f[1], (l.card[0] - 12.0 * self.scale - f[0]).max(300.0 * self.scale), f[3]],
            _ => f,
        };
        [r[0], r[1], r[2], r[3] - self.tray]
    }
    /// Co teraz mowi komunikat i ile sekund mu zostalo. Na telefonie nie ma dymka myszy, wiec prosba o wskazanie rury stoi, az gracz ja wskaze.
    fn news(&self) -> Option<(String, f32)> {
        if self.breaking && self.touched && !self.menu && self.run.is_some() {
            let strict = self.lesson.as_ref().is_some_and(|l| l.course().uses("Pęknięcie rury"));
            return Some((tr(if strict { "Stuknij zaznaczone miejsce." } else { "Stuknij rurę, która ma pęknąć." }).into(), 1.0));
        }
        self.message.clone()
    }
    /// Komunikat. Na rysunku lezy u gory, obok otwartych kart. Strona i szuflada maja u gory przyciski,
    /// wiec tam dostaje wlasny pasek na dole, a tresc konczy sie nad nim.
    fn notice(&mut self, k: &mut Ink, w: f32, h: f32) {
        let was = std::mem::take(&mut self.tray);
        self.bubble = None;
        let page = self.small && (self.menu || self.drawer.is_some());
        let Some((t, left)) = self.news() else {
            // Otwarta szuflada zaslania karte lekcji, wiec na jej dole stoi droga powrotna i tytul kroku.
            let task = self.lesson.as_ref().filter(|_| page && !self.menu).and_then(|l| l.step()).map(|q| tr(q.title));
            if let Some(t) = task { self.way_back(k, t, was, w, h) }
            return;
        };
        let (s, fade) = (self.scale, left.min(1.0));
        // W hali u gory jezdzi suwnica.
        let hall = self.in_hall() && !self.menu;
        let low = page || hall || !self.menu && (self.rules || self.tried());
        let f = if self.menu && self.small { [0.0, self.bars().0, w, h - self.bars().0] } else if page || self.menu { self.field(w, h) } else if hall { self.stage(w, h).0 } else { self.aside(w, h) };
        // W czasie pracy na rysunku: na lezacym telefonie obok elektrowni, a na komputerze nad nia, obok otwartych kart.
        let free = self.run.is_some() && !low && !self.menu;
        let mut f = f;
        if free && self.small && !self.upright && self.lesson.is_none() {
            let wide = self.column.max(300.0 * s);
            f = [f[0] + f[2] - wide, f[1] - 14.0 * s, wide, f[3]];
        } else if free && !self.small {
            let left = [self.held, self.map_card(h)].into_iter().flatten().map(|c| c[0] + c[2]).fold(f[0], f32::max);
            let right = self.ship_map(w, h).filter(|_| self.lesson.is_none()).map_or(f[0] + f[2], |c| c[0]);
            // Tablica alarmow stoi przy ktoryms brzegu.
            let (left, right) = match self.siren { Some(c) if c[0] + c[2] / 2.0 < (left + right) / 2.0 => (left.max(c[0] + c[2]), right), Some(c) => (left, right.min(c[0])), None => (left, right) };
            if right - left > 500.0 * s { f = [left, f[1] - 8.0 * s, right - left, f[3]] }
        }
        // W projekcie u gory jest przycisk basenu, a pod rysunkiem pusto.
        let foot = !low && self.run.is_none() && !self.menu && self.lesson.is_none();
        let one = k.p.width(&t, 19.0 * s, Medium) + 40.0 * s;
        let wide = one.min(f[2] - 24.0 * s);
        // Najpierw poza ekranem, zeby poznac wysokosc.
        let tall = if one <= wide { 44.0 * s } else { k.p.wrap(0.0, -1.0e5, wide - 36.0 * s, &t, 19.0 * s, LINE) + 1.0e5 + 22.0 * s };
        let x = f[0] + (f[2] - wide) / 2.0;
        let mut y = f[1] + 24.0 * s;
        if low {
            y = f[1] + f[3] - tall - 12.0 * s;
            if !hall {
                self.tray = tall + 24.0 * s;
                // Komunikat mogl zaslonic kontrolke, o ktora prosi lekcja: szuflada przewinie sie do niej jeszcze raz.
                if self.tray > was { self.led = "" }
                // Na telefonie tresc konczy sie dopiero na krawedzi ekranu. Dwa piksele zachodza na dolny pasek, zeby nie bylo szpary.
                k.p.rect(f[0], y - 12.0 * s, f[2], self.tray + 2.0, 0.0, INK);
            }
        } else if foot {
            y = f[1] + f[3] - tall - if self.small { 8.0 } else { 46.0 } * s;
        } else {
            for c in [self.held, self.map_card(h)].into_iter().flatten() {
                if x < c[0] + c[2] && c[0] < x + wide && y < c[1] + c[3] && c[1] < y + tall { y = c[1] + c[3] + 10.0 * s }
            }
        }
        self.bubble = Some([x, y, wide, tall]);
        k.p.rect(x, y, wide, tall, 8.0 * s, alpha(INK, 0.95 * fade));
        if low { k.p.frame(x, y, wide, tall, 8.0 * s, 1.5 * s, alpha(k.l.edge, fade)) }
        if one <= wide { k.p.center(x + wide / 2.0, y + 29.0 * s, &t, 19.0 * s, Medium, alpha(LINE, fade)) } else { k.p.wrap(x + 18.0 * s, y + 30.0 * s, wide - 36.0 * s, &t, 19.0 * s, alpha(LINE, fade)); }
    }
    /// Pasek nad dolnym rzedem przyciskow, gdy szuflada zaslania karte lekcji: strzalka i „Wróć do lekcji”, a pod spodem tytul kroku,
    /// zeby nikt nie wzial go za przycisk, ktory ten krok zrobi.
    fn way_back(&mut self, k: &mut Ink, title: &str, was: f32, w: f32, h: f32) {
        let s = self.scale;
        let f = self.field(w, h);
        let r = [f[0] + 10.0 * s, f[1] + f[3] - 74.0 * s, f[2] - 20.0 * s, 62.0 * s];
        self.tray = 86.0 * s;
        // Pasek mogl zaslonic kontrolke, o ktora prosi lekcja: szuflada przewinie sie do niej jeszcze raz.
        if self.tray > was { self.led = "" }
        k.p.rect(f[0], r[1] - 12.0 * s, f[2], self.tray + 2.0, 0.0, INK);
        k.p.rect(r[0], r[1], r[2], r[3], 8.0 * s, WORK.deep);
        k.p.frame(r[0], r[1], r[2], r[3], 8.0 * s, 1.5 * s, alpha(GREEN, 0.7));
        let (x, y) = (r[0] + 24.0 * s, r[1] + r[3] / 2.0);
        for d in [-1.0, 1.0] { k.p.line([x - 6.0 * s, y], [x + 4.0 * s, y + d * 10.0 * s], 3.0 * s, GREEN) }
        k.text(r[0] + 46.0 * s, r[1] + 26.0 * s, tr("Wróć do lekcji"), 19.0, Bold, GREEN);
        k.squeezed(r[0] + 46.0 * s, r[1] + 48.0 * s, &format!("{} {title}", tr("Krok:")), 16.0, Regular, r[2] - 60.0 * s, WORK.sub);
        self.bubble = Some(r);
        if k.hit(r) && !self.menu { self.drawer = None }
    }
    /// Co zostaje obok wynikow i suwakow warsztatu, gdy sa na rysunku.
    fn beside(&self, f: R, w: f32, h: f32) -> R {
        match self.console(w, h) {
            Some(c) if c[1] > f[1] => [f[0], f[1], f[2], (c[1] - f[1]).max(60.0 * self.scale)],
            Some(c) => [c[0] + c[2], f[1], (f[2] - c[2]).max(60.0 * self.scale), f[3]],
            None => match self.keeper_box(w, h).filter(|_| self.small) {
                Some(c) if self.upright => [f[0], f[1], f[2], (c[1] - f[1]).max(60.0 * self.scale)],
                Some(c) => [c[0] + c[2], f[1], (f[2] - c[0] - c[2]).max(60.0 * self.scale), f[3]],
                None => f,
            },
        }
    }
    /// Zwykla praca elektrowni na ladzie: kadr wybiera `settle_view`. Lekcje maja wlasny.
    fn broad(&self) -> bool {
        self.fit && self.eye.is_none() && self.lesson.is_none() && self.rig().is_none() && !(self.small && self.keeper) && self.plan.hull.is_none() && !self.plan.space() && self.run.as_ref().is_some_and(|r| !r.plant.spec.magic)
    }
    /// Projekt na stojacym telefonie ma ten sam kadr co praca. Pusta kartka i widok z basenem mieszcza sie w calosci.
    fn drafting(&self) -> bool {
        self.small && self.upright && self.fit && !self.whole && self.run.is_none() && self.lesson.is_none() && self.rig().is_none() && self.plan.hull.is_none() && !self.plan.space() && !self.magic() && !self.plan.items.is_empty()
    }
    /// Kadr razem z basenem i suwnica. Elektrownia stoi nisko: pod nia jest tylko tyle ziemi, ile zajmuja miernik dawki,
    /// os czasu albo pasek dyzuru, a nad nia zostaje miejsce na karte rdzenia i komunikat.
    fn settle_view(&mut self, w: f32, h: f32) {
        let (s, f, c) = (self.scale, self.field(w, h), self.clear(w, h));
        // Na stojacym telefonie z basenem wszystko byloby o jedna trzecia mniejsze.
        // Tak samo na lezacym w czasie dyzuru, bo polowe wysokosci zabiera pasek.
        // Na komputerze najpierw widac sama elektrownie, a basen i suwnice pokazuje przycisk obok „Wymiana paliwa”.
        let alone = if self.small { self.upright || self.helm(w, h).is_some() } else { !self.whole };
        let mut e = if alone { self.plan.extent() } else { self.plan.reach() };
        // Miejsce na pare nad chlodnia i na miernik dawki pod ziemia.
        if let Some(t) = self.plan.first(Kind::Tower) { e[1] = e[1].min(t.at[1] - 100.0) }
        e[3] += 70.0;
        let talks = self.news().is_some_and(|m| m.0.chars().count() > 40);
        let strip = self.run.as_ref().is_some_and(|r| r.steps.is_some() || r.shift.is_some() || r.exam.is_some());
        let (top, low, ground) = if !self.small {
            (318.0, if strip { 295.0 } else { 135.0 }, 0.08)
        } else {
            let low = self.helm(w, h).map_or(if strip { 178.0 } else { 34.0 }, |b| b[3] / s + 26.0);
            // Nad turbina jest miejsce na dwa rzedy podpisow, a pod ziemia na strzalki. Mapa rdzenia lezy na dole, a komunikat u gory.
            if self.upright {
                let map = self.map_card(h).map_or(0.0, |m| (f[1] + f[3] - m[1]) / s + 52.0);
                // Komunikat lezy u gory albo, w projekcie i pod otwarta szuflada, na dole.
                let b = self.bubble.filter(|_| talks);
                let (over, under) = if b.is_some_and(|b| b[1] + b[3] / 2.0 < f[1] + f[3] / 2.0) { (b, None) } else { (None, b) };
                let high = over.map_or(60.0, |b| (b[1] + b[3] - f[1]) / s + 46.0);
                let foot = under.map_or(0.0, |b| (f[1] + f[3] - b[1]) / s + 20.0);
                (high, (low + 46.0).max(150.0).max(map).max(foot), 0.35)
            } else { (if low > 60.0 { 22.0 } else { 44.0 }, low.max(34.0), 0.5) }
        };
        let pad = if self.small { 30.0 } else { 45.0 };
        let wide = e[2] - e[0] + 2.0 * pad;
        // Na lezacym telefonie komunikat i rada staja obok elektrowni, bo nad nia nie ma miejsca.
        let aloud = self.small && !self.upright && (talks || !self.map && self.lifeline().is_some());
        // Obok stoi tam tez miasto w burzy.
        let town = self.town_card(w, h).map_or(0.0, |r| r[2] + 18.0 * s);
        let room = c[2] - town.max(if aloud { 250.0 * s } else { 0.0 });
        let tall = (c[3] - (top + low) * s) / (e[3] - e[1]);
        self.zoom = (room / wide).min(tall).max(0.05);
        // Na stojacym telefonie szeroka elektrownia bylaby malym paskiem, wiec jest wieksza, a widok przesuwa sie w bok.
        let own = self.plan.extent();
        if self.small && self.upright { self.zoom = self.zoom.max((STAND * f[3] / (own[3] - own[1])).min(tall)) }
        self.column = if aloud || town > 0.0 { c[2] - wide * self.zoom } else { 0.0 };
        // Po rozruchu kadr jest gotowy od razu, a pozniej kamera odjezdza plynnie.
        let shy = aloud || self.small && self.upright && talks;
        if self.aloud.replace(shy).is_some_and(|a| a != shy) { self.glide = refuel::GLIDE }
        let spare = (c[3] - (top + low) * s - (e[3] - e[1]) * self.zoom).max(0.0);
        let (x, y) = (c[0] + (c[2] - self.column) / 2.0, c[1] + c[3] - low * s - ground * spare);
        // Najpierw widac reaktor i poczatek turbiny.
        let half = room / self.zoom / 2.0;
        let (lo, hi) = (e[0] - pad + half, e[2] + pad - half);
        let middle = if self.small && self.upright && lo < hi {
            let usual = |k| self.plan.first(k).map(|i| i.center()[0]);
            // RBMK z walczakiem jest tak szeroki, ze srodek kadru ucialby sam rdzen: kadr zaczyna sie od sciany bloku.
            let drum = || self.plan.items.iter().find_map(crate::rbmk::Body::of).map(|b| b.back + b.s * (half - 20.0));
            self.lean.or_else(drum).or_else(|| Some((usual(Kind::Core)? + usual(Kind::Turbine)?) / 2.0)).unwrap_or((lo + hi) / 2.0).clamp(lo, hi)
        } else { (e[0] + e[2]) / 2.0 };
        self.cam = [middle - (x - f[0] - f[2] / 2.0) / self.zoom, e[3] - (y - f[1] - f[3] / 2.0) / self.zoom];
    }
    /// Rzad przyciskow pod elektrownia na stojacym telefonie.
    fn lower_row(&self, w: f32, h: f32) -> f32 {
        let (e, s, f) = (self.plan.extent(), self.scale, self.field(w, h));
        let low = self.helm(w, h).map_or(f[1] + f[3] - 42.0 * s, |c| c[1] - 8.0 * s);
        (self.screen([e[0], e[3]], w, h)[1] + 30.0 * self.zoom).min(low - 44.0 * s).max(f[1] + 60.0 * s)
    }
    /// Strzalki pod elektrownia na stojacym telefonie: przesuwaja widok w te strone, w ktora jest jeszcze co pokazac.
    fn arrows(&self, w: f32, h: f32) -> [Option<R>; 2] {
        let busy = self.menu || self.rules || self.drawer.is_some() || self.trials.is_some() || self.judged() || self.graded() || self.in_hall() || self.keeper || !self.map && self.lifeline().is_some();
        if !(self.small && self.upright) || busy || self.plan.items.is_empty() || !(self.lesson.is_none() && self.rig().is_none() && self.plan.hull.is_none() && !self.plan.space()) || self.whole && self.run.is_none() { return [None; 2] }
        let (e, s) = (self.plan.extent(), self.scale);
        let (a, b) = (self.screen([e[0], e[3]], w, h), self.screen([e[2], e[3]], w, h));
        let y = self.lower_row(w, h);
        [(a[0] < -2.0 * s).then_some([w - 128.0 * s, y, 56.0 * s, 44.0 * s]), (b[0] > w + 2.0 * s).then_some([w - 66.0 * s, y, 56.0 * s, 44.0 * s])]
    }
    fn arrow_buttons(&mut self, k: &mut Ink, w: f32, all: [Option<R>; 2]) {
        for (n, r) in all.into_iter().enumerate().filter_map(|(n, r)| Some((n, r?))) {
            let (s, d) = (self.scale, n as f32 * 2.0 - 1.0);
            let hit = k.button(r, "", false);
            let c = [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0];
            for q in [-1.0, 1.0] { k.p.line([c[0] + 6.0 * d * s, c[1]], [c[0] - 5.0 * d * s, c[1] + 11.0 * q * s], 4.0 * s, k.l.text) }
            // Strzalka wraca tez do zwyklego kadru, gdy gracz sam przesunal widok.
            if hit { (self.lean, self.fit, self.glide) = (Some(self.cam[0] + 0.6 * d * w / self.zoom), true, GLIDE) }
        }
    }
    fn origin(&self, w: f32, h: f32) -> V2 {
        let f = self.field(w, h);
        [f[0] + f[2] / 2.0 - self.cam[0] * self.zoom, f[1] + f[3] / 2.0 - self.cam[1] * self.zoom]
    }
    fn world(&self, m: V2, w: f32, h: f32) -> V2 {
        if let Some(p) = self.beneath(m) { return p }
        let o = self.origin(w, h);
        [(m[0] - o[0]) / self.zoom, (m[1] - o[1]) / self.zoom]
    }
    /// Punkt rysunku na ekranie (dla nagran i testow).
    pub fn screen(&self, p: V2, w: f32, h: f32) -> V2 {
        self.on(self.origin(w, h), p)
    }

    /// Jedna klatka: reaguje na wejscie, liczy i rysuje.
    pub fn frame(&mut self, i: &Input, w: f32, h: f32, dt: f32) -> Frame {
        if self.noting() { return self.note_frame(i) }
        self.time += dt;
        if i.touch { self.touched = true } else if i.pressed { self.touched = false }
        if i.pressed { (self.landed, self.aside) = (i.mouse, None) }
        if i.touch && i.left && self.aside.is_none() {
            let [x, y] = [0, 1].map(|a| (i.mouse[a] - self.landed[a]).abs());
            if x.max(y) > 6.0 * self.dpi { self.aside = Some(x > y) }
        }
        let (wide, high) = (w / self.dpi, h / self.dpi);
        let small = wide < 900.0 || high < 500.0 || self.touched && wide.min(high) < 1100.0;
        if small && !self.small { self.map = false }
        self.small = small;
        // Pod otwarta szuflada karta lekcji sie nie rysuje, wiec po obroceniu telefonu zostalaby w starym miejscu.
        if w != self.wide { self.drawer = None }
        (self.wide, self.high) = (w, h);
        let upright = small && w < h;
        // Po obroceniu telefonu znow widac calosc.
        if upright != self.upright { self.fit = true }
        self.upright = upright;
        // Pasek z tempem, karta i rysunek obok siebie potrzebuja co najmniej 960 jednostek szerokosci.
        self.scale = if small { (self.dpi * 0.75).min(w / if self.upright { 500.0 } else { 960.0 }) } else { (w / 2560.0).min(h / 1440.0).max(0.5) };
        let mut paint = self.paint.take().expect("pioro");
        paint.shapes.clear();
        paint.busy.clear();
        paint.names.clear();
        if let Some(m) = &mut self.message {
            m.1 -= dt;
            if m.1 <= 0.0 { self.message = None }
        }
        self.paper = None;
        self.keys(i);
        self.resume();
        self.teach(dt);
        let judged = self.judged();
        // Pod otwartym menu nie widac elektrowni, wiec czas w niej stoi, tak jak przy Dobie na probe. Pauza gracza zostaje.
        let waits = self.menu || self.waiting();
        let paused = self.run.as_mut().filter(|_| waits).map(|r| std::mem::replace(&mut r.paused, true));
        self.turn(dt);
        if let Some((r, was)) = self.run.as_mut().zip(paused) { r.paused = was }
        if let Some(r) = &mut self.run {
            // Rdzenia juz nie ma, wiec jego mapa tylko zaslania zniszczony blok.
            if r.news && (r.motion.ruin > crate::scene::SECOND || r.plant.rocket.burst.is_some_and(|t| r.plant.time - t < 1.0)) { self.map = false }
            if r.news && r.speed > 1.0 && (r.plant.exploded || r.plant.popped || r.plant.ruptured || r.plant.lid[0] > 0.0 || r.plant.fire > 0.0 || r.plant.holed > 0.0) {
                r.speed = 1.0;
            }
            // Stopiony rdzen wylewa sie przez kilka sekund, a przy przyspieszonym czasie nikt by tego nie zobaczyl.
            let asked = self.lesson.is_some();
            if r.news && r.plant.fallen && r.motion.pour < 0.2 && !asked { r.speed = 1.0 }
            // Przy najszybszym tempie zdarzenie minieloby, zanim ktokolwiek je zobaczy.
            let asked = self.lesson.as_ref().and_then(|l| l.step()).is_some_and(|s| s.goal.pace() == Some(600.0));
            if r.news && r.speed > 60.0 && !asked {
                r.speed = 10.0;
                // Zwolnienie bez slowa wyglada jak usterka gry.
                let what = r.plant.events.last().filter(|e| r.plant.time - e.0 < 600.0).map_or("", |e| tr(e.1));
                if self.message.is_none() { self.message = Some((if what.is_empty() { format!("{}.", tr("Czas zwolnił do 10×")) } else { format!("{}: {what}", tr("Czas zwolnił do 10×")) }, 6.0)) }
            }
            // Przy peknietej rurce liczy sie chwila, w ktorej reaktor jest juz pelny: wtedy trzeba wylaczyc wtrysk.
            let full = r.plant.tube && r.plant.hole.is_none() && r.plant.scram.is_some() && r.plant.injection > 0.0 && r.plant.primary.p < 20.0 && !r.plant.primary.boiling;
            if full && !r.brim && r.shift.is_none() {
                r.plant.events.push((r.plant.time, "Reaktor jest pełny"));
                r.speed = r.speed.min(1.0);
            }
            r.brim = full;
            self.sounds.append(&mut r.sounds);
            self.loops = r.loops;
            // Pozar rakiety widac z bliska, a wybuch na calym okrecie.
            if let (Some(all), None, Some(h)) = (r.cue.take(), &self.lesson, self.plan.hull) {
                let k = (h[3] - h[1]) / 720.0;
                (self.fit, self.whole, self.glide) = (true, all, refuel::GLIDE);
                self.eye = (!all).then_some([h[0] - 1250.0 * k, h[1] - 620.0 * k, h[0] + 800.0 * k, h[3] + 60.0 * k]);
            }
        } else {
            self.loops = [0.0; LOOPS];
        }
        self.invigilate(dt);
        self.deep_tend(dt);
        let deep = self.deep();
        self.alarm();
        self.bulletin();
        self.overhear();
        self.herald();
        self.reshape();
        self.record(judged);
        self.attempt();
        self.race();
        let f = self.field(w, h);
        let was = [self.cam[0], self.cam[1], self.zoom];
        if !self.fit || self.run.is_none() { self.eye = None }
        if let Some(e) = self.crane_eye(w, h).filter(|_| self.fit) {
            (self.cam, self.zoom) = ([e[0], e[1]], e[2]);
        } else if self.fit {
            let mut e = self.plan.whole().filter(|_| self.whole).unwrap_or_else(|| if self.whole && self.run.is_none() { self.plan.reach() } else { self.plan.extent() });
            if let Some(b) = self.eye { e = b }
            // Sonde widac cala, a na telefonie sam naped.
            if let Some(c) = Craft::of(&self.plan) { e = if self.small { c.drive() } else { c.whole() } }
            if let Some(l) = &self.lesson {
                // Od poczatku widac miejsce na cala budowe.
                let m = l.model.extent();
                e = if self.plan.items.is_empty() { m } else { [e[0].min(m[0]), e[1].min(m[1]), e[2].max(m[2]), e[3].max(m[3])] };
            }
            // Obok otwartej karty stabilizatora widac z bliska to, na co ona dziala.
            let close = self.keeper_box(w, h).filter(|_| self.small).and_then(|_| self.plan.first(Kind::Containment).or(self.plan.first(Kind::Pressurizer))).map(|i| i.bounds());
            if let Some(b) = close { e = b }
            let room = match &self.run { _ if close.is_some() => 20.0, Some(r) if r.bench.is_some() => 40.0, Some(r) if r.steps.is_some() || r.shift.is_some() || r.exam.is_some() => 280.0, Some(_) => 150.0, None if self.small && self.lesson.is_none() => 116.0, None => 60.0 } * self.scale * if self.small { 0.5 } else { 1.0 };
            // Pasek dyzuru na telefonie nie moze zaslaniac dolu rysunku.
            let room = self.helm(w, h).map_or(room, |b| b[3] + if self.upright { 12.0 } else { 28.0 } * self.scale);
            let pad = if self.small { 30.0 } else { 70.0 };
            // Nad chlodnia zostaje miejsce na pare, a na pokrywe miejsce na lot. Z okretu nic nie leci w gore.
            let mut head: f32 = if self.small { if self.plan.hull.is_some() { 10.0 } else if self.rig() == Some(crate::plant::bench::Rig::Core) { 0.0 } else if self.run.is_some() && self.rig().is_none_or(|r| r == crate::plant::bench::Rig::Power) { 110.0 } else { 60.0 } } else if self.run.is_some() && self.map || self.lesson.is_some() { 250.0 } else if self.run.is_some() { 170.0 } else { 40.0 };
            if close.is_some() { head = 60.0 }
            // W projekcie nad turbinami jest miejsce na dwa rzedy podpisow.
            if self.small && !self.upright && self.run.is_none() && self.lesson.is_none() && self.plan.first(Kind::LowTurbine).is_some() { head = head.max(100.0) }
            // Zakladki blokow na lezacym telefonie zabieraja miejsce nad chlodnia.
            if self.small && !self.upright && self.twin.is_some() && head > 85.0 { head = 85.0 }
            let (ww, hh) = (e[2] - e[0] + 2.0 * pad, e[3] - e[1] + pad + head);
            let c = self.clear(w, h);
            self.zoom = (c[2] / ww).min((c[3] - room) / hh).max(0.05);
            if let Some(l) = self.lesson.as_ref().filter(|l| !self.small && f[0] + (f[2] + (e[2] - e[0]) * self.zoom) / 2.0 > l.card[0]) {
                // Szeroka elektrownia siega pod karte lekcji, wiec zaczyna sie dopiero pod nia. Karty roznia sie
                // wysokoscia, a rysunek nie powinien przez to skakac, dlatego liczy sie co najmniej typowa.
                let low = l.card[1] - f[1] + l.card[3].max(300.0 * self.scale.max(0.75)) + 12.0 * self.scale;
                self.zoom = self.zoom.min((c[3] - room - low) / (e[3] - e[1] + pad)).max(0.05);
                head = head.max(low / self.zoom);
            }
            let off = [0, 1].map(|a| (f[a] + f[a + 2] / 2.0 - c[a] - c[a + 2] / 2.0) / self.zoom);
            self.cam = [(e[0] + e[2]) / 2.0 + off[0], (e[1] - head + e[3] + pad) / 2.0 + room / 2.0 / self.zoom + off[1]];
            if self.broad() || self.drafting() { self.settle_view(w, h) }
        }
        // W 3D widokiem rusza kamera strony, wiec mapka okretu i strzalki nie maja co przesuwac.
        let map = self.ship_map(w, h).filter(|_| !self.in_hall() && !deep);
        let far = self.far_box(w, h).filter(|_| !deep);
        let sides = if deep { Default::default() } else { self.arrows(w, h) };
        let inside = !sides.iter().flatten().any(|r| i.mouse[0] > r[0] && i.mouse[1] > r[1] && i.mouse[0] < r[0] + r[2] && i.mouse[1] < r[1] + r[3]) && !far.is_some_and(|r| i.mouse[0] > r[0] && i.mouse[1] > r[1] && i.mouse[0] < r[0] + r[2] && i.mouse[1] < r[1] + r[3]) && !map.is_some_and(|r| i.mouse[0] > r[0] && i.mouse[1] > r[1] && i.mouse[0] < r[0] + r[2] && i.mouse[1] < r[1] + r[3]) && i.mouse[0] > f[0] && i.mouse[0] < f[0] + f[2] && i.mouse[1] > f[1] && i.mouse[1] < f[1] + f[3] && self.drawer.is_none() && !self.console(w, h).is_some_and(|c| i.mouse[0] > c[0] && i.mouse[1] > c[1] && i.mouse[0] < c[0] + c[2] && i.mouse[1] < c[1] + c[3]) && !self.held.is_some_and(|c| i.mouse[0] > c[0] && i.mouse[1] > c[1] && i.mouse[0] < c[0] + c[2] && i.mouse[1] < c[1] + c[3]) && !self.map_card(h).is_some_and(|c| i.mouse[0] > c[0] && i.mouse[1] > c[1] && i.mouse[0] < c[0] + c[2] && i.mouse[1] < c[1] + c[3]) && !self.rules && !self.judged() && !self.graded() && !self.tried() && !self.helm(w, h).is_some_and(|c| i.mouse[1] > c[1]) && !self.lesson.as_ref().is_some_and(|l| {
            let c = l.card;
            i.mouse[0] > c[0] && i.mouse[0] < c[0] + c[2] && i.mouse[1] > c[1] && i.mouse[1] < c[1] + c[3]
        });
        let inside = inside && !self.deep_over(i.mouse) && ![self.siren, self.town_card(w, h)].into_iter().flatten().any(|c| i.mouse[0] > c[0] && i.mouse[1] > c[1] && i.mouse[0] < c[0] + c[2] && i.mouse[1] < c[1] + c[3]);
        let hall = self.in_hall();
        if inside && !deep && !self.menu && (!hall || { let a = self.stage(w, h).0; i.mouse[0] > a[0] && i.mouse[0] < a[0] + a[2] && i.mouse[1] > a[1] && i.mouse[1] < a[1] + a[3] }) {
            self.navigate(i, w, h);
        }
        if let Drag::View(a) = self.drag {
            if i.pan || i.touch && i.left {
                self.cam = [self.cam[0] - (i.mouse[0] - a[0]) / self.zoom, self.cam[1] - (i.mouse[1] - a[1]) / self.zoom];
                self.drag = Drag::View(i.mouse);
                self.fit &= i.mouse == a;
            } else {
                self.drag = Drag::None;
            }
        }
        if self.vivid() && self.ready && !hall && (self.glide == 0.0 || self.fit) && !self.broad() {
            // Scena ma brzegi. Na duzym ekranie wypelnia cale pole; na telefonie miesci sie
            // cala obok karty lekcji i ma luz, a za jej brzegiem ciagnie sie niebo i grunt.
            let win = Craft::of(&self.plan).map(|c| c.whole()).or(self.plan.whole()).map_or_else(|| Window::around(self.plan.extent()), Window::entire);
            let c = self.clear(w, h);
            let fill = [c[2] / win.size()[0], c[3] / win.size()[1]];
            let least = if self.small { fill[0].min(fill[1]) } else { fill[0].max(fill[1]) };
            // Gdy gracz sam przesuwa widok, siega on takze do basenu i placu.
            let (from, size) = if self.fit { (win.from, win.size()) } else { let a = self.scenery(); ([a[0], a[1]], [a[2] - a[0], a[3] - a[1]]) };
            let fill = [c[2] / size[0], c[3] / size[1]];
            self.zoom = self.zoom.max(least.min(if self.small { fill[0].min(fill[1]) } else { fill[0].max(fill[1]) }));
            for a in 0..2 {
                let slack = if self.small { c[2 + a] * 0.35 } else { 0.0 };
                let (near, far) = (c[a], c[a] + c[2 + a] - size[a] * self.zoom);
                let middle = f[a] + f[2 + a] / 2.0;
                let at = middle + (from[a] - self.cam[a]) * self.zoom;
                let at = at.max(near.min(far) - slack).min(near.max(far) + slack);
                self.cam[a] = from[a] + (middle - at) / self.zoom;
            }
        }
        let goal = [self.cam[0], self.cam[1], self.zoom];
        let e = self.glided(was, goal, dt);
        (self.cam, self.zoom) = ([e[0], e[1]], e[2]);
        let remote = !deep && self.plan.remote(f[2] / self.zoom);
        let mut org = self.origin(w, h);
        if let Some(r) = &self.run {
            let k = r.fx.shake * r.fx.shake * 14.0 * self.scale;
            org = [org[0] + (self.time * 91.0).sin() * k, org[1] + (self.time * 77.0).cos() * k];
        }
        let look = match (&self.run, self.vivid() && self.ready) {
            (None, _) => Look::Edit,
            (_, false) => Look::Blocks,
            _ => Look::Real,
        };
        paint.bare = deep;
        if deep {
            (paint.world, paint.glare) = (None, 0.0);
        } else {
            let win = self.window(f, goal);
            let (plan, check) = self.yard();
            let run = self.run.as_ref().map(|r| (&r.plant, r.motion));
            let crane = self.run.as_ref().and_then(|r| r.hall.as_ref()).filter(|h| self.dock.is_none() || h.inside);
            let fluid = Some(&self.fluid).filter(|f| (!hall || self.dock.is_none()) && run.is_some() && !(f.tanks.is_empty() && f.lanes.is_empty()));
            [paint.rift, paint.bow] = run.and_then(|(p, m)| Salvo::of(plan, p, &m)).map_or([[0.0; 4]; 2], |s| s.rift());
            let mut s = Scene { p: &mut paint, plan, check, run, hall: crane, fluid, look, org, zoom: self.zoom, ui: self.scale * if self.small { 0.76 } else { 1.0 }, time: self.time };
            if let (Look::Real, Some(r)) = (look, &self.run) {
                // Elektrownia w pikselach sceny; karta doda gaz, swiatlo i tlo, a na wierzchu zostaja podpisy.
                (s.org, s.zoom) = ([-win.from[0] / win.unit, -win.from[1] / win.unit], 1.0 / win.unit);
                s.draw();
                r.fx.grains(s.p, s.org, s.zoom);
                r.wake.draw(s.p, s.org, s.zoom, [0.0, 0.0, crate::real::SCENE[0] as f32, crate::real::SCENE[1] as f32], true);
                let shapes = std::mem::take(&mut s.p.shapes);
                (s.org, s.zoom) = (org, self.zoom);
                if remote { s.rooms() }
                s.soundings(f);
                let sunk = Wreck::any(plan, &r.plant, &r.motion).filter(|_| r.plant.holed > 0.0 || r.plant.fire > 0.0);
                // Pod woda, w kosmosie i w kuchni pory dnia nie widac.
                let day = r.shift.as_ref().filter(|_| plan.hull.is_none() && !plan.space() && !plan.homely()).map(|d| Day::of(d, r.plant.time));
                s.p.glare = day.map_or(0.0, |d| d.bright()).max(r.motion.veil);
                s.p.world = Some(World {
                    shapes,
                    emits: r.fx.emits.clone(),
                    window: win,
                    // Pod okretem dna nie widac z bliska: grunt lezy pod obrazem.
                    ground: if let Some(w) = sunk { w.bed(win.from[0] + 0.5 * win.size()[0]) } else if plan.hull.is_some() || plan.space() { win.from[1] + win.size()[1] + 300.0 } else { plan.floor() },
                    sea: plan.hull.map(|_| r.motion.sail),
                    surface: s.waterline(),
                    sink: sunk.map(|w| [w.dive, w.fall, w.lean, r.wake.rush]),
                    wash: r.wake.wash,
                    rift: [s.p.rift, s.p.bow],
                    kitchen: plan.homely(),
                    day,
                    space: s.burn(),
                    field: f,
                    dt: if r.paused { 0.0 } else { dt },
                    time: self.time,
                    blast: r.fx.blast,
                    key: self.launched,
                    dim: r.shift.as_ref().map_or(0.0, |d| d.gloom(&r.plant) as f32),
                });
            } else {
                (s.p.world, s.p.glare) = (None, 0.0);
                let c = s.background();
                s.p.rect(f[0], f[1], f[2], f[3], 0.0, c);
                if look == Look::Edit {
                    grid(s.p, f, org, self.zoom, plan.unit, self.scale);
                }
                s.abyss(f);
                s.draw();
                if let Some(r) = &self.run {
                    r.fx.draw(s.p, org, s.zoom);
                    r.wake.draw(s.p, org, s.zoom, f, false);
                }
                s.mire(f);
                if remote { s.rooms() }
                s.soundings(f);
            }
        }
        let mine;
        let hand = if deep { mine = self.deep_input(i, inside); &mine } else { i };
        let mut ink = Ink { p: &mut paint, i: hand, s: self.scale, l: if self.run.is_some() { &WORK } else { &EDIT }, point: self.point(), spot: None, time: self.time, aside: self.aside };
        let first = ink.p.shapes.len();
        // Z daleka plakietki zaslonilyby cala silownie.
        let labelled = !remote && self.labelled();
        if labelled && self.rig().is_none() && !hall { self.chips(&mut ink, org) }
        if hall {
            self.crane_touch(&mut ink, org, inside, w, h);
        } else if self.rig().is_some() {
            self.spells(&mut ink, org);
        } else if self.run.is_some() {
            if labelled {
                self.tags(&mut ink, org);
                self.counters(&mut ink, org);
            }
            // Miejsce wskazane przez lekcje jest wazniejsze od czujnika, ktory lezy obok.
            let aim = self.aim().map(|a| (self.on(org, a.0), (30.0 * self.grain()).max(18.0 * self.scale)));
            let near = aim.is_some_and(|(q, d)| (i.mouse[0] - q[0]).abs().max((i.mouse[1] - q[1]).abs()) < d);
            let probe = labelled && self.ruin(org).is_none() && !self.menu && !self.rules && !self.breaking && self.sensors(&mut ink, org, inside && !near);
            if probe {
            } else if self.breaking && !self.menu {
                self.hints(&mut ink, w, h);
                if inside { self.rupture(&mut ink, w, h) }
            } else if inside && !self.menu {
                let drawn = ink.p.shapes.len();
                self.touch(&mut ink, w, h);
                if deep && ink.p.shapes.len() == drawn { self.deep_info(&mut ink) }
            }
            if let Some((q, d)) = aim {
                let name = tr(ink.point);
                ink.mark([q[0] - d, q[1] - d, 2.0 * d, 2.0 * d], name);
            }
        } else if deep && !self.menu {
            self.deep_info(&mut ink);
        } else if !self.menu {
            self.hints(&mut ink, w, h);
            self.edit(&mut ink, w, h, inside);
            if let Some(r) = far { self.far_button(&mut ink, r) }
        }
        // Panele dostaja jeszcze przycisk z nastawni 3D.
        let near = Input { reach: self.deep_reach(), ..i.clone() };
        ink.i = &near;
        self.alarm_board(&mut ink, w, h);
        self.town = None;
        for c in [self.siren, self.town_card(w, h)].into_iter().flatten() { ink.p.busy.push([c[0], c[1], c[0] + c[2], c[1] + c[3]]) }
        if !remote && !deep && (!hall || self.dock.is_none()) {
            // Podpisy omijaja plakietki, ale leza pod nimi i pod dymkami.
            let seen = ink.p.shapes.len();
            // Karta lekcji zaslania podpis w calosci.
            if let Some(c) = self.lesson.as_ref().map(|l| l.card).filter(|c| c[2] > 0.0) { ink.p.busy.push([c[0], c[1], c[0] + c[2], c[1] + c[3]]) }
            // Na telefonie pasek dyzuru zabiera duzo miejsca. Elektrownia jest wtedy tak mala, ze zostaja tylko podpisy, ktore maja wolne miejsce.
            let most = if self.small && self.helm(w, h).is_some() { 0.2 } else { f32::MAX };
            Scene { p: ink.p, plan: &self.plan, check: &self.check, run: self.run.as_ref().filter(|r| r.plant.rocket.burst.is_some()).map(|r| (&r.plant, r.motion)), hall: None, fluid: None, look, org, zoom: self.zoom, ui: self.scale * if self.small { 0.76 } else { 1.0 }, time: self.time }.labels([f[0], f[1], f[0] + f[2], f[1] + f[3]], self.bubble.map(|b| [b[0], b[1], b[0] + b[2], b[1] + b[3]]), most);
            let new = ink.p.shapes.len() - seen;
            ink.p.shapes[first..].rotate_right(new);
        }
        if let Some(r) = &self.run {
            let k = r.fx.flash;
            if k > 0.0 && !deep {
                ink.p.rect(f[0], f[1], f[2], f[3], 0.0, if self.plan.hull.is_some() { alpha(hex(0xE4F6FF), k.powi(8)) } else { alpha(hex(0xFFF2D8), k * k * 0.85) });
            }
        }
        // Na telefonie rozwinieta lista alarmow lezy w miejscu mapki.
        if let Some(r) = map.filter(|_| !self.menu && !self.rules && !(self.small && self.alarmed && self.siren.is_some())) { self.ship_view(&mut ink, r, [f[2], f[3]], remote) }
        self.arrow_buttons(&mut ink, w, sides);
        // Klikniecie, ktore dopiero otwiera menu, nie moze trafic w karte pod spodem.
        let menu = self.menu;
        if self.small {
            self.pocket(&mut ink, w, h);
        } else {
            self.drawer = None;
            let point = ink.point;
            if self.rules && !self.menu {
                let area = self.aside(w, h);
                ink.p.rect(f[0], f[1], f[2], f[3], 0.0, INK);
                self.rules_page(&mut ink, area);
                // Te same nazwy sa tez na panelach obok.
                if ink.spot.is_some() { ink.point = "" }
            }
            self.panels(&mut ink, w, h);
            ink.point = point;
            if !self.rules && self.trials.is_some() { self.trial_panel(&mut ink, w, h) }
            if !self.rules || self.lesson.is_some() { self.card(&mut ink, w, h) }
            self.verdict(&mut ink, w, h);
            self.grade_card(&mut ink, w, h);
            if menu && self.menu { self.menu_page(&mut ink, w, h) }
        }
        if deep || self.deep.worn { self.deep_tools(&mut ink, w, h) }
        self.spot = ink.spot;
        self.notice(&mut ink, w, h);
        let typed = i.keys.iter().any(|q| q.key.is_some()) || !i.strokes.is_empty();
        if !i.left {
            self.marked = false;
            if matches!(self.drag, Drag::Item(..) | Drag::Size(..) | Drag::Bend(_)) {
                self.changed();
            }
            if !matches!(self.drag, Drag::View(_)) {
                self.drag = Drag::None;
            }
        }
        // Praca gracza zapisuje sie sama po kazdym ruchu.
        self.tend(i.released, typed);
        self.bookmark(i.released || typed);
        if !self.menu {
            // Po zaliczonym dyzurze strona zlecenia czeka, az gracz otworzy menu.
            if self.run.is_none() { self.offer = None }
            self.album = None;
            self.shelf = None;
            self.doomed.clear();
        }
        self.paint = Some(paint);
        let hdr = self.hdr.filter(|_| self.hdr_on);
        let frame = Frame {
            screen: [w, h],
            org,
            zoom: self.zoom,
            time: self.time,
            pad0: 0.0,
            white: if hdr.is_some() { 2.5 } else { 1.0 },
            srgb: 0.0,
            boost: hdr.map_or(0.0, |p| p / 200.0 - 1.0),
            pad: [0.0; 2],
            rift: self.paint().rift,
            bow: self.paint().bow,
            mini: self.paint().mini,
            ..Default::default()
        };
        self.freeze(frame);
        frame
    }

    fn keys(&mut self, i: &Input) {
        let mut keys = i.keys.iter();
        if self.naming {
            // Klawisze za Enterem steruja juz gra.
            for q in keys.by_ref() {
                match q.key {
                    Some(Key::Backspace) => { self.plan.name.pop(); }
                    Some(Key::Enter | Key::Escape) => { self.naming = false; break }
                    _ => for c in q.text.chars().filter(|c| !q.ctrl && !c.is_control()) {
                        if self.plan.name.chars().count() < 40 { self.plan.name.push(c) }
                    },
                }
            }
            if i.pressed { self.naming = false }
            (self.saved, self.stale) = (false, true);
        }
        // Klikniecie obok kodu oddaje klawiature grze; klikniecie w kod zabierze ja z powrotem.
        self.focus &= self.writing() && !i.click();
        if self.focus { return }
        for q in keys {
            let Some(k) = q.key else { continue };
            if self.in_hall() && !self.menu && self.steer(k) { continue }
            match k {
                Key::Z if q.ctrl && self.run.is_none() => self.back(),
                Key::Y if q.ctrl && self.run.is_none() => {
                    if let Some(p) = self.redo.pop() {
                        let old = self.swap(p);
                        self.undo.push(old);
                        self.chosen = None;
                        self.changed();
                    }
                }
                Key::S if q.ctrl => self.save(),
                Key::S => if let Some(r) = self.run.as_mut().filter(|r| r.bench.is_none()) { r.plant.trip(Trip::Manual) },
                Key::V => self.show(!self.real),
                Key::Tab if !self.menu => self.swap_block(),
                Key::L => self.other_tongue(),
                Key::H => {
                    self.hdr_on = !self.hdr_on;
                    let t = match (self.hdr_on, self.hdr) {
                        (false, _) => tr("HDR wyłączony").to_string(),
                        (true, Some(p)) => format!("{} {p:.0}", tr("HDR włączony, najwyższa jasność w nitach:")),
                        (true, None) => tr("Włącz HDR w ustawieniach ekranu Windows").to_string(),
                    };
                    self.say(t);
                }
                Key::Space => match &mut self.run {
                    Some(r) => r.paused = !r.paused,
                    None if !self.menu => self.start(),
                    None => {}
                },
                Key::One | Key::Two | Key::Three | Key::Four => {
                    if let Some(r) = &mut self.run {
                        r.speed = [1.0, 10.0, 60.0, 600.0][k as usize - Key::One as usize];
                        if let Some(e) = &mut r.exam { e.grab() }
                    }
                }
                Key::Escape => {
                    if self.menu { self.menu = false }
                    else if self.rules { self.automation(false) }
                    else if self.breaking { self.breaking = false }
                    else if self.trace.is_some() { self.trace = None }
                    else if self.tool != Tool::Select { self.tool = Tool::Select }
                    else { self.chosen = None }
                }
                Key::Delete | Key::Backspace if self.run.is_none() && !self.rules => self.delete(),
                Key::F if self.run.is_none() => self.flip(),
                Key::R if self.run.is_none() => {
                    if let Some(id) = self.chosen {
                        if self.plan.item(id).is_some_and(|i| i.kind.inline()) {
                            self.mark();
                            let i = self.plan.item_mut(id).unwrap();
                            i.rot = (i.rot + 1) % 4;
                            self.changed();
                        }
                    }
                }
                _ => {}
            }
        }
    }
    /// Wstawia inny rysunek. Program zostaje, bo ma wlasne cofanie w edytorze.
    fn swap(&mut self, p: Plan) -> Plan {
        let program = self.plan.program.clone();
        std::mem::replace(&mut self.plan, Plan { program, ..p })
    }
    /// Cofa ostatnia zmiane projektu.
    fn back(&mut self) {
        if let Some(p) = self.undo.pop() {
            let old = self.swap(p);
            self.redo.push(old);
            self.chosen = None;
            self.changed();
        }
    }
    fn delete(&mut self) {
        if let Some(id) = self.chosen.take() {
            self.mark();
            self.plan.remove(id);
            self.changed();
        }
    }
    fn flip(&mut self) {
        if let Some(id) = self.chosen.filter(|&id| self.plan.item(id).is_some()) {
            self.mark();
            let i = self.plan.item_mut(id).unwrap();
            i.flip = !i.flip;
            self.changed();
        }
    }

    fn navigate(&mut self, i: &Input, w: f32, h: f32) {
        if i.wheel != 0.0 {
            let a = self.world(i.mouse, w, h);
            self.zoom = (self.zoom * 1.15f32.powf(i.wheel)).clamp(if self.plan.hull.is_some() { 0.05 } else { 0.2 }, 8.0);
            let b = self.world(i.mouse, w, h);
            self.cam = [self.cam[0] + a[0] - b[0], self.cam[1] + a[1] - b[1]];
            self.fit = false;
        }
        // Przy pracy jeden palec tez przesuwa widok; w projekcie decyduje o tym edycja.
        let one = i.touch && i.pressed && self.run.is_some() && !self.breaking;
        if (i.pan || one) && self.drag == Drag::None {
            self.drag = Drag::View(i.mouse);
        }
    }

    // ---------------------------------------------------------------- edycja

    fn edit(&mut self, k: &mut Ink, w: f32, h: f32, inside: bool) {
        let m = self.world(k.i.mouse, w, h);
        let org = self.origin(w, h);
        let z = self.zoom;
        let to = |p: V2| [org[0] + p[0] * z, org[1] + p[1] * z];
        let snap = |v: f32| (v / SNAP).round() * SNAP;
        let s = self.scale;
        // W trakcie edycji widok stoi w miejscu.
        if self.drag != Drag::None {
            self.fit = false;
        }
        // Przeciaganie dziala takze poza polem.
        match self.drag {
            Drag::Item(id, grip) => {
                if let Some(i) = self.plan.item(id).cloned() {
                    let far = [m[0] - grip[0], m[1] - grip[1]];
                    // Armatura stoi na osi rury, a nie na siatce: samo klikniecie nie moze jej z niej zepchnac.
                    let d = if i.kind.fitting() { [snap(far[0] - i.at[0]), snap(far[1] - i.at[1])] } else { [snap(far[0]) - i.at[0], snap(far[1]) - i.at[1]] };
                    if d != [0.0, 0.0] {
                        self.shift(&i, d);
                        self.check = self.plan.check();
                    }
                }
            }
            Drag::Size(id, corner) => {
                // Liczy sie od rysunku sprzed ciagniecia, wiec sasiedzi wracaja, gdy element znowu maleje.
                if let Some((from, i)) = self.undo.last().and_then(|p| Some((p.clone(), p.item(id)?.clone()))) {
                    let (x, y) = (snap(m[0]), snap(m[1]));
                    let (x0, y0, x1, y1) = (i.at[0], i.at[1], i.at[0] + i.size[0], i.at[1] + i.size[1]);
                    let least = match i.kind { Kind::Wall => 10.0, Kind::Lid => 20.0, _ => 40.0 };
                    let (nx0, nx1) = if corner % 2 == 0 { (x.min(x1 - least), x1) } else { (x0, x.max(x0 + least)) };
                    let (ny0, ny1) = if corner < 2 { (y.min(y1 - least), y1) } else { (y0, y.max(y0 + least)) };
                    let was = self.swap(from);
                    if [nx0, ny0, nx1, ny1] != [x0, y0, x1, y1] { self.plan.stretch(id, [nx0, ny0], [nx1 - nx0, ny1 - ny0]) }
                    if self.plan != was { self.check = self.plan.check() }
                }
            }
            Drag::Bend(id) => {
                let q = [snap(m[0]), snap(m[1])];
                if let Some(p) = self.plan.pipes.iter_mut().find(|p| p.id == id) {
                    let near = p.via.iter().enumerate().map(|(n, v)| ((v[0] - q[0]).hypot(v[1] - q[1]), n)).min_by(|a, b| a.0.total_cmp(&b.0));
                    match near {
                        Some((_, n)) => p.via[n] = q,
                        None => p.via.push(q),
                    }
                }
            }
            _ => {}
        }

        if let Some(id) = self.chosen {
            self.outline(k, id, &to);
        }
        let touch = k.i.touch;
        if !inside {
            // Bez palca na ekranie dalej widac przylacza i zaczeta rure.
            if touch && self.tool == Tool::Pipe && self.drawer.is_none() { self.trace(k, m, &to) }
            return;
        }
        match self.tool {
            Tool::Select => {
                if let Some(id) = self.chosen {
                    // Uchwyty rozmiaru.
                    if let Some(i) = self.plan.item(id).filter(|i| !i.kind.fitting()) {
                        let b = i.bounds();
                        let corners = [[b[0], b[1]], [b[2], b[1]], [b[0], b[3]], [b[2], b[3]]];
                        // Srodek malego elementu sluzy do przesuwania, chociaz palec siega z niego do rogow.
                        let middle = [0, 1].iter().all(|&a| (m[a] - (b[a] + b[a + 2]) / 2.0).abs() < 0.3 * (b[a + 2] - b[a]));
                        if let Some(n) = corners.iter().position(|c| !middle && {
                            let q = to(*c);
                            (q[0] - k.i.mouse[0]).abs().max((q[1] - k.i.mouse[1]).abs()) < if touch { 20.0 } else { 11.0 } * s
                        }) {
                            if k.i.pressed {
                                self.mark();
                                self.drag = Drag::Size(id, n);
                            }
                            return;
                        }
                    }
                }
                let over = self.pick(m, if touch { 16.0 * s / z } else { 0.0 });
                if touch {
                    // Stukniecie wybiera, a przeciaga sie dopiero to, co wybrane; reszta przesuwa widok.
                    if k.i.tap { self.chosen = over }
                    if k.i.pressed {
                        self.drag = Drag::View(k.i.mouse);
                        if let Some(id) = over.filter(|&id| Some(id) == self.chosen) {
                            self.mark();
                            self.drag = match self.plan.item(id) {
                                Some(i) => Drag::Item(id, [m[0] - i.at[0], m[1] - i.at[1]]),
                                None => Drag::Bend(id),
                            };
                        }
                    }
                    return;
                }
                if self.drag == Drag::None {
                    if let Some(id) = over.filter(|&id| Some(id) != self.chosen) {
                        self.outline_thin(k, id, &to);
                    }
                }
                if k.i.pressed {
                    self.chosen = over;
                    if let Some(id) = over {
                        self.mark();
                        self.drag = match self.plan.item(id) {
                            Some(i) => Drag::Item(id, [m[0] - i.at[0], m[1] - i.at[1]]),
                            None => Drag::Bend(id),
                        };
                    }
                }
            }
            Tool::Place(kind) => self.ghost(k, kind, m, &to),
            Tool::Pipe => self.trace(k, m, &to),
        }
    }

    /// Samouczek: gdzie na rysunku postawic element albo poprowadzic rure.
    fn hints(&self, k: &mut Ink, w: f32, h: f32) {
        let Some((l, step)) = self.lesson.as_ref().and_then(|l| Some((l, l.step()?))) else { return };
        let s = self.scale;
        let to = |p: V2| self.screen(p, w, h);
        let pulse = 0.5 + 0.5 * (self.time * 4.5).sin();
        let c = alpha(GREEN, 0.95 - 0.4 * pulse);
        match &step.goal {
            Goal::Tune(kind, ..) | Goal::Pick(kind, ..) | Goal::Drop(kind) if self.chosen.is_none() || self.chosen != self.plan.first(*kind).map(|i| i.id) => {
                let Some(q) = self.plan.first(*kind).map(|i| to(i.center())) else { return };
                k.p.ring(q[0], q[1], (34.0 + 5.0 * pulse) * s, 3.0 * s, c);
            }
            Goal::Boost(role, _) => {
                let Some(i) = pump(&self.plan, &self.check, *role).filter(|i| self.chosen != Some(i.id)) else { return };
                let q = to(i.center());
                k.p.ring(q[0], q[1], (34.0 + 5.0 * pulse) * s, 3.0 * s, c);
            }
            Goal::Do("Pęknięcie rury", _) if self.breaking => {
                let Some(q) = self.aim().map(|t| to(t.0)) else { return };
                k.p.ring(q[0], q[1], (26.0 + 5.0 * pulse) * s, 3.0 * s, c);
            }
            Goal::Place(_) | Goal::Lift(_) | Goal::Move(..) | Goal::Wall(_) => {
                if let Goal::Move(role, _) = &step.goal {
                    let Some(i) = pump(&self.plan, &self.check, *role) else { return };
                    let q = to(i.center());
                    if self.chosen != Some(i.id) { k.p.ring(q[0], q[1], 34.0 * self.zoom + (8.0 + 5.0 * pulse) * s, 3.0 * s, c) }
                }
                let model = match &step.goal { Goal::Move(role, up) => l.moved(*role, *up), Goal::Wall(n) => l.wall(*n), Goal::Place(kind) | Goal::Lift(kind) => l.model.first(*kind).cloned(), _ => None };
                let Some(b) = model.map(|i| i.bounds()) else { return };
                let (p, q) = (to([b[0], b[1]]), to([b[2], b[3]]));
                k.p.rect(p[0], p[1], q[0] - p[0], q[1] - p[1], 4.0 * s, alpha(GREEN, 0.10));
                for (a, e) in [(p, [q[0], p[1]]), ([q[0], p[1]], q), (q, [p[0], q[1]]), ([p[0], q[1]], p)] {
                    k.p.dash(a, e, 2.5 * s, 16.0 * s, c);
                }
            }
            Goal::Join(role, a, b, via) => {
                let ends = [a, b].map(|e| find(&self.plan, *e).and_then(|e| self.plan.end(e)));
                let [Some(a), Some(b)] = ends else { return };
                for g in route(&a, &b, &l.bends(*role, via)).windows(2) {
                    k.p.dash(to(g[0]), to(g[1]), 3.0 * s, 16.0 * s, c);
                }
                for e in [a, b] {
                    let q = to(e.at);
                    k.p.ring(q[0], q[1], (15.0 + 5.0 * pulse) * s, 3.0 * s, c);
                }
            }
            Goal::Fork(..) if step.goal.trouble(self).is_none() => {
                let Some((p, e, via)) = l.fork(&self.plan, &self.check) else { return };
                let (Some(b), Some(turn)) = (self.plan.end(e), via.first()) else { return };
                let d = [turn[0] - p[0], turn[1] - p[1]];
                let dir = if d[0].abs() > d[1].abs() { [d[0].signum(), 0.0] } else { [0.0, d[1].signum()] };
                for g in route(&Socket { port: Port::Joint, at: p, dir }, &b, &via).windows(2) {
                    k.p.dash(to(g[0]), to(g[1]), 3.0 * s, 16.0 * s, c);
                }
                for q in [p, b.at] {
                    let q = to(q);
                    k.p.ring(q[0], q[1], (15.0 + 5.0 * pulse) * s, 3.0 * s, c);
                }
            }
            Goal::Gear(kind, role) => {
                let Some(at) = l.gear(*kind, *role) else { return };
                // Rura moze lezec troche inaczej niz we wzorze.
                let near = |g: &[V2]| {
                    let d = [g[1][0] - g[0][0], g[1][1] - g[0][1]];
                    let t = (((at[0] - g[0][0]) * d[0] + (at[1] - g[0][1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1.0)).clamp(0.0, 1.0);
                    [g[0][0] + t * d[0], g[0][1] + t * d[1]]
                };
                let far = |p: &V2| (p[0] - at[0]).hypot(p[1] - at[1]);
                let at = self.plan.pipes.iter().filter(|p| self.check.role(p.id).0 == *role)
                    .flat_map(|p| self.plan.path(p).windows(2).map(near).collect::<Vec<_>>())
                    .min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(at);
                let q = to(at);
                k.p.ring(q[0], q[1], 34.0 * self.zoom + 5.0 * pulse * s, 3.0 * s, c);
            }
            _ => {}
        }
    }

    /// Karta lekcji w prawym gornym rogu rysunku. Gdy sie nie miesci, robi sie ciasniejsza, a potem przewija sam tekst:
    /// polecenie i przyciski widac zawsze.
    fn card(&mut self, k: &mut Ink, w: f32, h: f32) {
        let Some(l) = &self.lesson else { return };
        // W malym oknie na komputerze panele sa drobne, ale karte trzeba czytac.
        let s = if self.small { self.scale } else { self.scale.max(0.75) };
        let ui = std::mem::replace(&mut k.s, s);
        let (n, at, course) = (l.n, l.at, l.course());
        let mut wide = 500.0 * s;
        let (mut x0, mut y0) = (w - 394.0 * self.scale - wide, 96.0 * self.scale + self.strip());
        if self.small {
            wide = if self.upright { w - 20.0 * s } else { 410.0 * s * self.slim(w) };
            (x0, y0) = (w - wide - 10.0 * s, self.bars().0 + 10.0 * s);
        }
        let (x, inner) = (x0 + 22.0 * s, wide - 44.0 * s);
        // Gracz moze wrocic do tego, co juz przeczytal; lekcja czeka wtedy w swoim miejscu.
        let gone = l.back.min(at);
        let seen = course.steps.get(at - gone);
        let (title, text) = seen.map_or(("Lekcja skończona", course.end), |s| (s.title, s.text));
        // Podpowiedz zastepuje polecenie, bo na lezacym telefonie nie ma miejsca na jedno i drugie.
        let now = l.step().filter(|_| gone == 0);
        let hint = now.and_then(|s| s.tip(self));
        let (text, ink) = hint.filter(|_| l.asked).map_or((text, hex(0xC9D5EA)), |h| (h.1, ACCENT));
        let show = now.and_then(|s| s.show).zip(self.run.as_ref()).map(|(f, r)| f(r));
        let bill = (self.priced() && self.run.is_none() && gone == 0).then(|| self.bill());
        let whole = if self.order.is_some() { "Cała elektrownia" } else { "Nowe pompy" };
        let slip = now.and_then(|s| s.goal.slip(self));
        let cue = self.cue().filter(|_| gone == 0);
        let page = (n, at, gone, l.asked, slip);
        // Tekst od podanego wiersza; zwraca, gdzie bylby nastepny. `f` zmniejsza pismo.
        let body = |k: &mut Ink, from: f32, f: f32| {
            let mut y = k.p.wrap(x, from, inner, tr(text), 18.0 * f * s, ink);
            if gone > 0 { y = k.p.wrap(x, y + 6.0 * s, inner, tr("To już było. Lekcja czeka na dalszy ciąg."), 18.0 * f * s, GREEN) }
            if let Some(show) = &show {
                y += 2.0 * s;
                for (name, value) in show {
                    k.text(x, y, tr(name), 17.0 * f, Medium, WORK.sub);
                    k.p.right(x + inner, y, value, 19.0 * f * s, Bold, LINE);
                    y += 26.0 * f * s;
                }
            }
            if let Some((paid, limit)) = bill {
                y += 4.0 * s;
                k.text(x, y, tr(whole), 17.0 * f, Medium, WORK.sub);
                k.p.right(x + inner, y, &trials::budget(paid, limit), 19.0 * f * s, Bold, if paid <= limit { GREEN } else { RED });
                y += 26.0 * f * s;
            }
            if let Some(t) = slip { y = k.p.wrap(x, y + 6.0 * s, inner, tr(t), 18.0 * f * s, ACCENT) }
            y
        };
        let order = |k: &mut Ink, y: f32, f: f32| cue.iter().flat_map(|t| t.split('\n')).enumerate().fold(y, |y, (n, t)| {
            // Kod do przepisania zachowuje wciecie.
            let code = t.trim_start_matches(' ');
            let left = 7.0 * f * s * (t.len() - code.len()) as f32;
            k.p.wrap(x + left, y + if n == 0 { 6.0 * s } else { 0.0 }, inner - left, code, 18.0 * f * s, GREEN)
        });
        // Najpierw sama wysokosc: tekst rysuje sie na probe.
        let room = self.sill(w, h) - y0;
        let mut size = |f: f32| {
            let from = k.p.shapes.len();
            let all = [body(k, 0.0, f), order(k, 0.0, f)];
            k.p.shapes.truncate(from);
            all
        };
        // Wiersze naglowka, tytulu i tekstu oraz miejsce pod przyciskami.
        let (mut f, mut rows, mut foot) = (1.0, [32.0, 44.0, 80.0, 110.0], 20.0);
        let [mut long, mut ask] = size(f);
        if rows[3] * s + long + ask + (32.0 + foot) * s > room {
            (f, rows, foot) = (0.92, [25.0, 33.0, 59.0, 82.0], 10.0);
            [long, ask] = size(f);
        }
        let first = y0 + rows[3] * s;
        let view = long.min(room - rows[3] * s - ask - (32.0 + foot) * s).max(26.0 * s);
        // Tlo ma juz dobra wysokosc.
        let tall = rows[3] * s + view + ask + (32.0 + foot) * s;
        k.p.rect(x0, y0, wide, tall, 10.0 * s, INK);
        k.p.frame(x0, y0, wide, tall, 10.0 * s, 1.5 * s, alpha(GREEN, 0.7));
        k.text(x, y0 + rows[0] * s, tr(course.name), 16.5 * f, Medium, GREEN);
        let count = format!("{} / {}", (at - gone + 1).min(course.steps.len()), course.steps.len());
        k.p.right(x + inner, y0 + rows[0] * s, &count, 16.5 * f * s, Medium, WORK.sub);
        let bar = y0 + rows[1] * s;
        k.p.rect(x, bar, inner, 4.0 * s, 2.0 * s, WORK.edge);
        k.p.rect(x, bar, inner * at as f32 / course.steps.len() as f32, 4.0 * s, 2.0 * s, GREEN);
        k.text(x, y0 + rows[2] * s, tr(title), 23.0 * f, Bold, LINE);
        if self.page != page {
            // Rada jest na koncu tekstu, ktory gracz juz czytal, wiec ma byc widoczna od razu.
            let old = self.page;
            self.scroll[4] = if slip.is_some() && slip != old.4 && n == old.0 && at <= old.1 { f32::MAX } else { 0.0 };
            self.page = page;
        }
        self.tall[4] = long - view;
        let top = first - 18.0 * f * s;
        if !self.menu { self.pull(k, 4, [x0, y0, wide, tall], 0.0) }
        let from = k.p.shapes.len();
        body(k, first - self.scroll[4].round(), f);
        if view < long {
            k.p.crop(from, [x0, top, x0 + wide, top + view]);
            let (bx, part) = (x0 + wide - 12.0 * s, view / long);
            k.p.rect(bx, top, 4.0 * s, view, 2.0 * s, WORK.edge);
            k.p.rect(bx, top + self.scroll[4] * part, 4.0 * s, view * part, 2.0 * s, GREEN);
        }
        let l = self.lesson.as_ref().unwrap();
        let y = order(k, first + view, f) - 6.0 * s;
        let old = k.l;
        k.l = &WORK;
        // Trzy przyciski obok siebie musza zmiescic sie takze na waskiej karcie.
        let thin = (inner / (366.0 * s)).min(1.0);
        let (one, two, three) = if inner < 400.0 * s { (104.0 * s * thin, 100.0 * s * thin, 146.0 * s * thin) } else { (130.0 * s, 100.0 * s, 190.0 * s) };
        let leave = k.button([x, y, one, 38.0 * s], tr(if l.step().is_some() { "Przerwij" } else { "Zakończ" }), false) && !self.menu;
        let read = matches!(l.step(), Some(s) if matches!(s.goal, Goal::Read));
        let next = [x + inner - three, y, three, 38.0 * s];
        let done = l.step().is_none();
        let earlier = at > gone && k.button([x + one + 8.0 * s, y, two, 38.0 * s], tr("Wstecz"), false) && !self.menu;
        let resume = gone > 0 && k.button(next, tr("Wróć do lekcji"), true) && !self.menu;
        let more = gone == 0 && read && k.button(next, tr("Dalej"), true) && !self.menu;
        let help = hint.is_some() && !l.asked && k.button(next, tr("Podpowiedź"), false) && !self.menu;
        let after = crate::lesson::order().skip_while(|&o| o != n).skip(1).find(|&o| !COURSES[o].extra());
        let other = gone == 0 && done && after.is_some() && k.button(next, tr("Następna lekcja"), true) && !self.menu;
        (k.l, k.s) = (old, ui);
        let l = self.lesson.as_mut().unwrap();
        l.card = [x0, y0, wide, tall];
        l.back = if resume { 0 } else { gone + earlier as usize };
        l.asked |= help;
        if leave {
            self.lesson = None;
            // Zlecenie z lekcji jest na niby, wiec bez niej zostaje zwykly projekt.
            if self.order.is_some() || self.twin.is_some() { (self.order, self.run, self.trials, self.twin, self.block) = (None, None, None, None, 0) }
            // Pusta kartka bez lekcji nic nie mowi, a na liscie przerwana lekcja czeka na samej gorze.
            if done || self.plan.first(Kind::Core).is_none() { self.menu = true }
            // Rysunek z lekcji to jeszcze nie praca gracza.
            self.base = self.plan.clone();
        } else if other {
            self.learn(after.unwrap());
        } else if more {
            self.advance(n, at, at + 1);
        }
    }

    /// Pompa albo zawor pod mysza; palec moze trafic obok.
    fn gear_at(&self, m: V2, slack: f32) -> Option<&Item> {
        let far = |i: &Item| {
            let c = i.center();
            (c[0] - m[0]).hypot(c[1] - m[1])
        };
        let list = || self.plan.items.iter().rev().filter(|i| i.kind.fitting());
        list().find(|i| i.holds(m)).or_else(|| list().filter(|i| far(i) < slack * 1.6).min_by(|a, b| far(a).total_cmp(&far(b))))
    }

    /// Element pod mysza: najpierw maly, potem rura, na koncu wielki pojemnik.
    fn pick(&self, m: V2, slack: f32) -> Option<u32> {
        let small = self.plan.items.iter().rev().find(|i| i.kind != Kind::Containment && i.holds(m));
        // Palec w samym srodku elementu wybiera ten element, a nie zawor albo rure obok.
        let middle = |i: &&Item| {
            let (b, c) = (i.bounds(), i.center());
            [0, 1].iter().all(|&a| (m[a] - c[a]).abs() < 0.2 * (b[a + 2] - b[a]))
        };
        if let Some(i) = small.filter(middle).filter(|_| slack > 0.0 && self.gear_at(m, 0.0).is_none() && self.plan.pipe_at(m, 9.0).is_none()) {
            return Some(i.id);
        }
        if let Some(i) = self.gear_at(m, slack) {
            return Some(i.id);
        }
        let wall = |i: &Item| {
            let b = i.bounds();
            i.holds(m) && (m[0] - b[0]).min(b[2] - m[0]).min(m[1] - b[1]).min(b[3] - m[1]) < 24.0
        };
        if let Some((p, _)) = self.plan.pipe_at(m, slack.max(9.0)) {
            return Some(p);
        }
        // Walczak, pompa i basen sa czescia reaktora RBMK.
        small.or_else(|| crate::rbmk::hit(&self.plan, m).and_then(|id| self.plan.item(id))).or_else(|| self.plan.items.iter().find(|i| i.kind == Kind::Containment && wall(i))).map(|i| i.id)
    }

    /// Przesuwa element z tym, co w nim stoi.
    fn shift(&mut self, i: &Item, d: V2) {
        let b = i.bounds();
        let holder = matches!(i.kind, Kind::Containment | Kind::Vessel | Kind::Pool);
        let inside: Vec<u32> = self
            .plan
            .items
            .iter()
            .filter(|o| {
                let c = o.center();
                let lid = i.kind == Kind::Vessel && o.kind == Kind::Lid && (o.at[1] + o.size[1] - b[1]).abs() < 45.0 && c[0] > b[0] && c[0] < b[2];
                o.id == i.id || lid || holder && c[0] > b[0] && c[0] < b[2] && c[1] > b[1] && c[1] < b[3]
            })
            .map(|o| o.id)
            .collect();
        for o in self.plan.items.iter_mut().filter(|o| inside.contains(&o.id)) {
            o.at = [o.at[0] + d[0], o.at[1] + d[1]];
        }
        for p in &mut self.plan.pipes {
            if inside.contains(&p.from.0) && inside.contains(&p.to.0) {
                p.via.iter_mut().for_each(|v| *v = [v[0] + d[0], v[1] + d[1]]);
            }
        }
    }

    fn outline(&self, k: &mut Ink, id: u32, to: &dyn Fn(V2) -> V2) {
        let s = self.scale;
        if let Some(i) = self.plan.item(id) {
            let b = i.bounds();
            let (p, q) = (to([b[0], b[1]]), to([b[2], b[3]]));
            k.p.frame(p[0] - 4.0 * s, p[1] - 4.0 * s, q[0] - p[0] + 8.0 * s, q[1] - p[1] + 8.0 * s, 2.0, 2.0 * s, ACCENT);
            self.annexed(k, i, to, 2.0 * s, ACCENT);
            if !i.kind.fitting() {
                for c in [[p[0], p[1]], [q[0], p[1]], [p[0], q[1]], [q[0], q[1]]] {
                    k.p.rect(c[0] - 6.0 * s, c[1] - 6.0 * s, 12.0 * s, 12.0 * s, 2.0, ACCENT);
                }
                let m = self.plan.unit;
                let t = format!("{} × {}", length(i.size[0] / m), length(i.size[1] / m));
                // Pod blokiem RBMK jest jeszcze basen.
                let low = crate::rbmk::Body::of(i).map_or(q[1], |b| to([b.back, b.pool()[3]])[1]);
                k.p.center((p[0] + q[0]) / 2.0, low + 28.0 * s, &t, 17.0 * s, Medium, ACCENT);
            }
        } else if let Some(p) = self.plan.pipes.iter().find(|p| p.id == id) {
            for g in self.plan.path(p).windows(2) {
                k.p.line(to(g[0]), to(g[1]), 4.0 * s, ACCENT);
            }
            for v in &p.via {
                let q = to(*v);
                k.p.disc(q[0], q[1], 7.0 * s, ACCENT);
            }
        }
    }
    /// Ramka wokol tego, co dobudowano do reaktora RBMK: walczaka z pompa i basenu.
    fn annexed(&self, k: &mut Ink, i: &Item, to: &dyn Fn(V2) -> V2, w: f32, c: Col) {
        for b in crate::rbmk::Body::of(i).into_iter().flat_map(|b| b.annex()) {
            let (p, q) = (to([b[0], b[1]]), to([b[2], b[3]]));
            k.p.frame(p[0] - 3.0, p[1] - 3.0, q[0] - p[0] + 6.0, q[1] - p[1] + 6.0, 2.0, w, alpha(c, 0.55));
        }
    }
    fn outline_thin(&self, k: &mut Ink, id: u32, to: &dyn Fn(V2) -> V2) {
        let c = alpha(ACCENT, 0.6);
        if let Some(i) = self.plan.item(id) {
            let b = i.bounds();
            let (p, q) = (to([b[0], b[1]]), to([b[2], b[3]]));
            k.p.frame(p[0] - 3.0, p[1] - 3.0, q[0] - p[0] + 6.0, q[1] - p[1] + 6.0, 2.0, 1.5 * self.scale, c);
            self.annexed(k, i, to, 1.5 * self.scale, c);
        } else if let Some(p) = self.plan.pipes.iter().find(|p| p.id == id) {
            for g in self.plan.path(p).windows(2) {
                k.p.line(to(g[0]), to(g[1]), 2.5 * self.scale, c);
            }
        }
    }

    fn tip(&self, k: &mut Ink, title: &str, body: &str, bad: bool) {
        let s = self.scale;
        let (x, y) = (k.i.mouse[0] + 34.0 * s, k.i.mouse[1] + 26.0 * s);
        let w = k.p.width(title, 18.5 * s, Bold).max(k.p.width(body, 16.5 * s, Regular)) + 34.0 * s;
        // Palec zaslania to, co pod nim, wiec podpis jest wyzej i nie wychodzi poza ekran.
        let (x, y) = if k.i.touch { ((k.i.mouse[0] - w / 2.0).min(self.wide - w - 8.0 * s).max(8.0 * s), k.i.mouse[1] - 140.0 * s) } else { (x, y) };
        k.p.rect(x, y, w, 68.0 * s, 7.0 * s, alpha(INK, 0.95));
        k.text(x + 17.0 * s, y + 28.0 * s, title, 18.5, Bold, if bad { RED } else { ACCENT });
        k.text(x + 17.0 * s, y + 52.0 * s, body, 16.5, Regular, LINE);
    }

    /// Podglad: co sie pojawi, gdzie i jak daleko od sasiadow.
    fn ghost(&mut self, k: &mut Ink, kind: Kind, m: V2, to: &dyn Fn(V2) -> V2) {
        if !self.allowed(Tool::Place(kind)) { return }
        let s = self.scale;
        let z = self.zoom;
        if kind.inline() {
            // W lekcji pompa i zawor pasuja tylko do rury, o ktorej mowi karta.
            let role = self.lesson.as_ref().and_then(|l| l.step()).and_then(|q| if let Goal::Gear(_, r) = q.goal { Some(r) } else { None });
            let Some((pipe, seg)) = self.plan.pipe_at(m, 26.0).filter(|p| role.is_none_or(|r| self.check.role(p.0).0 == r)) else {
                let q = k.i.mouse;
                let r = kind.size()[0] / 2.0 * z;
                k.p.frame(q[0] - r, q[1] - r, 2.0 * r, 2.0 * r, 3.0, 2.0 * s, alpha(RED, 0.8));
                self.tip(k, tr(kind.name()), tr("Najedź na rurę, w którą ma wejść"), true);
                return;
            };
            // Probne wstawienie na kopii: podglad jest dokladnie tym, co powstanie.
            let mut trial = self.plan.clone();
            let snapped = [(m[0] / SNAP).round() * SNAP, (m[1] / SNAP).round() * SNAP];
            let id = trial.insert(kind, snapped, pipe, seg);
            let i = trial.item(id).unwrap().clone();
            let check = trial.check();
            let mut sc = Scene { p: k.p, plan: &trial, check: &check, run: None, hall: None, fluid: None, look: Look::Edit, org: to([0.0, 0.0]), zoom: z, ui: s, time: 0.0 };
            sc.gear(&i, Some(ACCENT));
            let b = i.bounds();
            let (p, q) = (to([b[0], b[1]]), to([b[2], b[3]]));
            k.p.frame(p[0] - 5.0, p[1] - 5.0, q[0] - p[0] + 10.0, q[1] - p[1] + 10.0, 3.0, 2.0 * s, alpha(ACCENT, 0.7));
            self.tip(k, tr(kind.name()), tr("Wejdzie w tę rurę. Kliknij, aby wstawić."), false);
            if k.i.drop() {
                self.mark();
                self.plan = trial;
                self.chosen = Some(id);
                self.tool = Tool::Select;
                self.changed();
                self.sounds.push((Snd::Click, 0.4, 1.3));
            }
            return;
        }
        if kind == Kind::Wall { return self.plank(k, m, to) }
        let model = if crate::refuel::KINDS.contains(&kind) { Plan::ready } else { Plan::preset };
        let mut size = model(self.plan.first(Kind::Core).map_or(if self.plan.space() { Fuel::Rocket } else { Fuel::Bwr }, |c| c.fuel)).first(kind).map_or(kind.size(), |i| i.size);
        if kind == Kind::Lid {
            if let Some(v) = self.plan.first(Kind::Vessel) { size[0] = if v.drum { crate::rbmk::plate(v.size[0] + 20.0) } else { v.size[0] + 20.0 } }
        }
        let mut at = [((m[0] - size[0] / 2.0) / SNAP).round() * SNAP, ((m[1] - size[1] / 2.0) / SNAP).round() * SNAP];
        let mut fuel = self.plan.first(Kind::Core).map_or(if self.plan.space() { Fuel::Rocket } else { Fuel::Bwr }, |c| c.fuel);
        // Rdzen stawiany w basenie dostaje paliwo, ktore w nim pracuje.
        if kind == Kind::Core && self.plan.first(kind).is_none() && self.plan.items.iter().any(|i| i.kind == Kind::Pool && i.holds(m)) { fuel = Fuel::Pool }
        // Przeciagniecie rysuje element od rogu do rogu, a samo klikniecie stawia zwykly rozmiar.
        if k.i.pressed { self.drag = Drag::Draw(m) }
        let mut drawn = false;
        if let Drag::Draw(a) = self.drag {
            if (m[0] - a[0]).abs().max((m[1] - a[1]).abs()) * z > 24.0 * s {
                drawn = true;
                let least = if kind == Kind::Lid { 20.0 } else { 40.0 };
                for n in 0..2 {
                    let (p, q) = ((a[n] / SNAP).round() * SNAP, (m[n] / SNAP).round() * SNAP);
                    size[n] = (q - p).abs().max(least);
                    at[n] = if q < p { p - size[n] } else { p };
                }
            }
        }
        let done = matches!(self.drag, Drag::Draw(_)) && k.i.released;
        // Krok lekcji czeka na ten element w zaznaczonym miejscu, wiec gdzie indziej nie da sie go postawic.
        let aimed = self.lesson.as_ref().and_then(|l| l.step()).is_some_and(|q| matches!(q.goal, Goal::Place(_)));
        let mut astray = aimed;
        if let Some(l) = &self.lesson {
            // W samouczku element ma od razu dobry rozmiar i wskakuje na zaznaczone miejsce.
            fuel = l.course().fuel;
            if let Some(i) = l.model.first(kind).filter(|i| {
                // To, co narysowano mniej wiecej na miejscu, tez wskakuje, ale dopiero po puszczeniu.
                let (c, reach) = (i.center(), 0.35 * i.size[0].max(i.size[1]).max(90.0));
                !drawn || done && (at[0] + size[0] / 2.0 - c[0]).hypot(at[1] + size[1] / 2.0 - c[1]) < reach
            }) {
                size = i.size;
                let (c, b) = (i.center(), i.bounds());
                // Drugi taki element nie moze wskoczyc na pierwszy.
                let taken = self.plan.items.iter().any(|o| o.kind == kind && o.at == i.at);
                let near = !taken && (drawn || (c[0] - m[0]).hypot(c[1] - m[1]) < 90.0 || m[0] > b[0] && m[0] < b[2] && m[1] > b[1] && m[1] < b[3]);
                astray &= !near;
                at = if near { i.at } else { [((m[0] - size[0] / 2.0) / SNAP).round() * SNAP, ((m[1] - size[1] / 2.0) / SNAP).round() * SNAP] };
            }
        }
        // Modul niskoprezny wskakuje na wal za turbina, a generator robi mu miejsce.
        let berth = (kind == Kind::LowTurbine && self.lesson.is_none()).then(|| self.plan.berth(size, [at[0], at[1], at[0] + size[0], at[1] + size[1]], None)).flatten();
        if let Some(b) = berth { at = b.0 }
        // W lekcji element stoi tak, jak we wzorze.
        let flip = match &self.lesson {
            Some(l) => l.model.first(kind).is_some_and(|i| i.flip),
            None => berth.map_or_else(|| self.plan.facing(kind, [at[0] + size[0] / 2.0, at[1] + size[1] / 2.0]), |b| b.1),
        };
        let mut trial = Plan { unit: self.plan.unit, ..Default::default() };
        let id = trial.add(kind, at);
        {
            let i = trial.item_mut(id).unwrap();
            (i.size, i.fuel, i.flip, i.drum) = (size, fuel, flip, kind == Kind::Vessel && fuel == Fuel::Rbmk);
        }
        let i = trial.items[0].clone();
        let b = i.bounds();
        let clash = self.plan.items.iter().any(|o| {
            let c = o.bounds();
            let holds = matches!(o.kind, Kind::Containment | Kind::Vessel | Kind::Pool | Kind::Wall) || matches!(kind, Kind::Containment | Kind::Vessel | Kind::Pool | Kind::Lid);
            // Czesc stoi cala w obudowie albo cala poza nia.
            let wall = o.kind == Kind::Containment && !matches!(kind, Kind::Containment | Kind::Vessel | Kind::Lid) && !(b[0] >= c[0] && b[1] >= c[1] && b[2] <= c[2] && b[3] <= c[3]);
            (wall || !holds) && !o.kind.fitting() && b[0] < c[2] && b[2] > c[0] && b[1] < c[3] && b[3] > c[1]
        });
        // Obok reaktora RBMK stoi jeszcze walczak z pompa, a pod nim jest basen.
        let clash = clash || !matches!(kind, Kind::Containment | Kind::Vessel | Kind::Core | Kind::Lid) && crate::rbmk::annex(&self.plan).any(|(_, c)| b[0] < c[2] && b[2] > c[0] && b[1] < c[3] && b[3] > c[1]);
        // Suwnica jezdzi nad wszystkim.
        let clash = clash && !aimed && berth.is_none() && kind != Kind::Crane;
        let col = if clash { RED } else { ACCENT };
        let check = trial.check();
        Scene { p: k.p, plan: &trial, check: &check, run: None, hall: None, fluid: None, look: Look::Edit, org: to([0.0, 0.0]), zoom: z, ui: s, time: 0.0 }.draw_items();
        let (p, q) = (to([b[0], b[1]]), to([b[2], b[3]]));
        k.p.rect(p[0], p[1], q[0] - p[0], q[1] - p[1], 3.0, alpha(col, 0.12));
        k.p.frame(p[0] - 4.0, p[1] - 4.0, q[0] - p[0] + 8.0, q[1] - p[1] + 8.0, 3.0, 2.0 * s, col);
        // Wymiary do najblizszych sasiadow.
        let mut near: [Option<f32>; 4] = [None; 4];
        for o in self.plan.items.iter().filter(|o| !o.kind.fitting()) {
            let c = o.bounds();
            let row = b[1] < c[3] && b[3] > c[1];
            let col = b[0] < c[2] && b[2] > c[0];
            let mut take = |n: usize, d: f32| if d > 0.0 && near[n].is_none_or(|v| d < v) { near[n] = Some(d) };
            if row { take(0, b[0] - c[2]); take(1, c[0] - b[2]) }
            if col { take(2, b[1] - c[3]); take(3, c[1] - b[3]) }
        }
        let c = i.center();
        for (n, d) in near.into_iter().enumerate().filter_map(|(n, d)| Some((n, d.filter(|&d| d < 700.0)?))) {
            let (a, e) = match n {
                0 => ([b[0] - d, c[1]], [b[0], c[1]]),
                1 => ([b[2], c[1]], [b[2] + d, c[1]]),
                2 => ([c[0], b[1] - d], [c[0], b[1]]),
                _ => ([c[0], b[3]], [c[0], b[3] + d]),
            };
            let (a, e) = (to(a), to(e));
            k.p.line(a, e, 1.5 * s, alpha(ACCENT, 0.9));
            let t = length(d / self.plan.unit);
            let (x, y) = ((a[0] + e[0]) / 2.0, (a[1] + e[1]) / 2.0);
            let w = k.p.width(&t, 15.5 * s, Medium) + 12.0 * s;
            k.p.rect(x - w / 2.0, y - 12.0 * s, w, 24.0 * s, 4.0, FIELD);
            k.p.center(x, y + 5.5 * s, &t, 15.5 * s, Medium, ACCENT);
        }
        let dims = format!("{} × {}", length(size[0] / self.plan.unit), length(size[1] / self.plan.unit));
        let body = if clash { format!("{dims}. {}", tr("Tu coś już stoi")) } else { match drawn {
            // Rdzen od razu mowi, jaka bedzie mial moc.
            true => {
                let mut whole = self.plan.clone();
                if let Some(c) = (kind == Kind::Core).then(|| whole.first(Kind::Core).map(|c| c.id)).flatten() { whole.remove(c) }
                let id = whole.add(kind, at);
                let i = whole.item_mut(id).unwrap();
                (i.size, i.fuel) = (size, fuel);
                match whole.check().spec.filter(|_| kind == Kind::Core) {
                    Some(q) => { let (v, u) = watts(q.rated); format!("{dims}, {v} {u}") }
                    None => dims,
                }
            }
            false => format!("{dims}. {}", tr("Kliknij, aby postawić, albo narysuj własny rozmiar, przeciągając.")),
        } };
        let place = tr(if self.small { "Stuknij zaznaczone miejsce." } else { "Kliknij zaznaczone miejsce." });
        self.tip(k, tr(self.called(kind).0), if aimed { place } else { &body }, clash);
        if done && astray {
            self.say(place);
        } else if done && !clash {
            self.mark();
            let id = self.plan.add(kind, at);
            let i = self.plan.item_mut(id).unwrap();
            (i.size, i.fuel, i.flip, i.drum) = (size, fuel, flip, kind == Kind::Vessel && fuel == Fuel::Rbmk);
            // W lekcji rysunek ma zostac taki, jak we wzorze.
            if kind == Kind::Heater && self.plan.thread(id) && self.lesson.is_none() { self.plan.ease(id) }
            if kind == Kind::LowTurbine { self.plan.mount(id); }
            if let Some(l) = &self.lesson { l.wire(&mut self.plan) } else if kind == Kind::Injection { self.plan.outfit(id) }
            self.chosen = Some(id);
            self.tool = Tool::Select;
            self.fit = false;
            self.changed();
            self.sounds.push((Snd::Click, 0.4, 1.3));
        }
    }

    /// Rysowanie sciany: prosta kreska w poziomie albo w pionie. Narzedzie zostaje w rece na nastepna.
    fn plank(&mut self, k: &mut Ink, m: V2, to: &dyn Fn(V2) -> V2) {
        let (s, z) = (self.scale, self.zoom);
        let snap = |v: f32| (v / SNAP).round() * SNAP;
        if k.i.pressed { self.drag = Drag::Draw(m) }
        let a = if let Drag::Draw(a) = self.drag { a } else { m };
        let d = [(m[0] - a[0]).abs(), (m[1] - a[1]).abs()];
        let flat = d[0] >= d[1];
        let n = if flat { 0 } else { 1 };
        let drawn = d[n] * z > 24.0 * s;
        let mut size = [WALL; 2];
        let mut at = [snap(a[0]) - WALL / 2.0, snap(a[1]) - WALL / 2.0];
        if drawn {
            let (p, q) = (snap(a[n].min(m[n])), snap(a[n].max(m[n])));
            (at[n], size[n]) = (p, (q - p).max(20.0));
        }
        let done = matches!(self.drag, Drag::Draw(_)) && k.i.released;
        let (mut ready, mut fuel) = (drawn, self.plan.first(Kind::Core).map_or(Fuel::Bwr, |c| c.fuel));
        if let Some(l) = &self.lesson {
            fuel = l.course().fuel;
            if done {
                // Kreska narysowana blisko zaznaczenia wskakuje na miejsce; wystarczy tez stuknac zaznaczona sciane.
                let line = Item { at, size, ..Plan::walls([0.0; 4])[0].clone() };
                let goal = l.step().and_then(|g| if let Goal::Wall(n) = g.goal { l.wall(n) } else { None });
                let hit = goal.clone().filter(|w| if drawn { like(&line, w) } else { let b = w.bounds(); m[0] > b[0] - 30.0 && m[0] < b[2] + 30.0 && m[1] > b[1] - 30.0 && m[1] < b[3] + 30.0 });
                if let Some(w) = hit {
                    (at, size, ready) = (w.at, w.size, true);
                } else if goal.is_some() {
                    ready = false;
                    self.say(tr("Przeciągnij od jednego końca zaznaczenia do drugiego."));
                }
            }
        }
        let (p, q) = (to(at), to([at[0] + size[0], at[1] + size[1]]));
        k.p.rect(p[0], p[1], q[0] - p[0], q[1] - p[1], 0.0, ACCENT);
        let body = if drawn { length(size[n] / self.plan.unit) } else { tr("Przeciągnij, aby narysować ścianę.").to_string() };
        self.tip(k, tr(Kind::Wall.name()), &body, false);
        if done && ready {
            self.mark();
            let id = self.plan.add(Kind::Wall, at);
            let i = self.plan.item_mut(id).unwrap();
            (i.size, i.fuel) = (size, fuel);
            self.chosen = None;
            self.fit = false;
            self.close_up();
            self.sounds.push((Snd::Click, 0.4, 1.3));
        }
    }
    /// Sprawdza, czy sciany juz trzymaja wode.
    fn close_up(&mut self) {
        if let Some(id) = self.plan.enclose() {
            let sealed = self.plan.item(id).is_some_and(|i| i.kind == Kind::Vessel);
            self.say(tr(if sealed { "Zbiornik jest zamknięty ze wszystkich stron i utrzyma ciśnienie." } else { "Ściany się zetknęły: naczynie trzyma wodę." }).to_string());
            self.chosen = None;
            self.tool = Tool::Select;
        }
        self.changed();
    }

    /// Prowadzenie rury od przylacza do przylacza.
    fn trace(&mut self, k: &mut Ink, m: V2, to: &dyn Fn(V2) -> V2) {
        let s = self.scale;
        let used = |e: End| self.plan.pipes.iter().any(|p| p.from == e || p.to == e);
        let touch = k.i.touch;
        let seen = k.i.mouse[0] > -1.0e5;
        let mut near: (f32, Option<Tap>) = (if touch { 36.0 } else { 24.0 } * s, None);
        let start = self.trace.as_ref().map(|t| t.0);
        // W lekcji licza sie tylko dwa zaznaczone przylacza.
        let aim = self.lesson.as_ref().and_then(|l| match &l.step()?.goal {
            Goal::Join(role, p, q, bends) => Some((Tap::Port(find(&self.plan, *p)?), Tap::Port(find(&self.plan, *q)?), l.bends(*role, bends))),
            Goal::Fork(..) => l.fork(&self.plan, &self.check).map(|(p, e, via)| (Tap::Pipe(p), Tap::Port(e), via)),
            _ => None,
        });
        for i in self.plan.items.iter().filter(|i| i.kind != Kind::Joint) {
            for (n, q) in i.sockets().enumerate().map(|(n, _)| (n, self.plan.plug(i, n))) {
                let e = (i.id, n);
                // Drugi wylot pary do skraplacza jest potrzebny tylko pod turbina niskoprezna.
                if i.kind == Kind::Condenser && n == 5 && !used(e) && self.plan.first(Kind::LowTurbine).is_none() { continue }
                let at = to(q.at);
                let ok = match start {
                    None => true,
                    Some(Tap::Port(a)) => self.plan.fits(a, e),
                    Some(a) => self.plan.tie(a, Tap::Port(e), &[]).is_some(),
                } && aim.as_ref().is_none_or(|(p, q, _)| [*p, *q].contains(&Tap::Port(e)));
                let busy = used(e) && !(q.port == crate::plan::Port::In && i.kind == Kind::Condenser) && q.port != crate::plan::Port::Relief && !matches!(q.port, crate::plan::Port::Feed);
                let c = if start == Some(Tap::Port(e)) { ACCENT } else if busy { alpha(LINE, 0.25) } else if ok { if start.is_some() { GREEN } else { LINE } } else { alpha(LINE, 0.25) };
                k.p.disc(at[0], at[1], 7.5 * s, FIELD);
                k.p.ring(at[0], at[1], 8.5 * s, 2.5 * s, c);
                let d = (at[0] - k.i.mouse[0]).hypot(at[1] - k.i.mouse[1]);
                if ok && !busy && d < near.0 {
                    near = (d, Some(Tap::Port(e)));
                }
            }
        }
        // Inna rura tez moze byc poczatkiem albo koncem: tam sie rozgalezi. W lekcji tylko wtedy, gdy uczy tego krok, i tylko
        // tam, gdzie pokazuje karta.
        let mut clash = false;
        let mark = aim.as_ref().and_then(|a| if let Tap::Pipe(p) = a.0 { Some(p) } else { None });
        if near.1.is_none() && (self.lesson.is_none() || mark.is_some()) && seen {
            let mut spot = self.plan.branch_at(m, if touch { 30.0 } else { 18.0 } * s / self.zoom);
            if let (Some(p), Some(q)) = (mark, spot) {
                // Klikniecie troche obok zaznaczenia tez wskakuje na miejsce.
                let of = |p: V2| self.plan.pipe_at(p, 2.0).map(|p| self.check.role(p.0).0);
                let same = of(p) == of(q);
                spot = (same && (p[0] - q[0]).hypot(p[1] - q[1]) < 90.0).then_some(p);
                if spot.is_none() && start != Some(Tap::Pipe(p)) && if start.is_some() { k.i.drop() } else { k.i.pressed } {
                    self.say(tr(if !same { "W tej rurze płynie co innego. Wybierz inną." } else if self.small { "Stuknij zaznaczone miejsce." } else { "Kliknij zaznaczone miejsce." }));
                }
            }
            let spot = spot.map(Tap::Pipe)
                // Dwa rozgalezienia nie moga na siebie zachodzic.
                .filter(|p| !matches!((p, start), (Tap::Pipe(p), Some(Tap::Pipe(q))) if crate::plan::dist(*p, q, q) < crate::plan::APART));
            match (spot, start) {
                (Some(p), Some(a)) if self.plan.tie(a, p, &self.trace.as_ref().unwrap().1).is_none() => clash = true,
                _ => near.1 = spot,
            }
            if let Some(Tap::Pipe(p)) = spot {
                let q = to(p);
                k.p.disc(q[0], q[1], 7.5 * s, FIELD);
                k.p.ring(q[0], q[1], 9.5 * s, 2.5 * s, if clash { RED } else if start.is_some() { GREEN } else { ACCENT });
            }
        }
        let snap = [(m[0] / SNAP).round() * SNAP, (m[1] / SNAP).round() * SNAP];
        if let Some((a, via)) = self.trace.clone() {
            // Rozgalezienia jeszcze nie ma, wiec rura wychodzi z niego w strone, w ktora ma isc.
            let socket = |t: Tap, goal: V2| match t {
                Tap::Port(e) => self.plan.end(e),
                Tap::Pipe(p) => {
                    let along = |d: &V2| d[0] * (goal[0] - p[0]) + d[1] * (goal[1] - p[1]);
                    let pipe = self.plan.pipe_at(p, 2.0)?;
                    let pts = self.plan.path(self.plan.pipes.iter().find(|q| q.id == pipe.0)?);
                    let flat = (pts[pipe.1][1] - pts[pipe.1 + 1][1]).abs() < 0.5;
                    DIRS.into_iter().filter(|d| flat == (d[0] == 0.0)).max_by(|x, y| along(x).total_cmp(&along(y))).map(|dir| Socket { port: Port::Joint, at: p, dir })
                }
            };
            let Some(from) = socket(a, *via.first().unwrap_or(&m)) else { self.trace = None; return };
            if !seen {
                // Palec oderwany: zostaje to, co juz wyznaczone.
                let q = to(from.at);
                k.p.ring(q[0], q[1], 13.0 * s, 3.0 * s, ACCENT);
                if let Some((last, rest)) = via.split_last() {
                    for g in route(&from, &Socket { port: from.port, at: *last, dir: [0.0, 0.0] }, rest).windows(2) {
                        k.p.line(to(g[0]), to(g[1]), 2.5 * s, ACCENT);
                    }
                }
                return;
            }
            let goal = near.1.and_then(|e| socket(e, *via.last().unwrap_or(&from.at))).unwrap_or(Socket { port: from.port, at: snap, dir: [0.0, 0.0] });
            let pts = route(&from, &goal, &via);
            for g in pts.windows(2) {
                k.p.line(to(g[0]), to(g[1]), 14.0 * self.zoom, alpha(ACCENT, 0.35));
                k.p.line(to(g[0]), to(g[1]), 2.5 * s, ACCENT);
            }
            let len: f32 = pts.windows(2).map(|g| dist(g[0], g[1], g[1])).sum();
            let t = format!("{} m", num((len / self.plan.unit) as f64, 1));
            self.tip(k, &t, tr(if clash { "W tej rurze płynie co innego. Wybierz inną." } else if let Some(Tap::Pipe(_)) = near.1 { "Kliknij, aby połączyć rury." } else if near.1.is_some() { "Kliknij, aby połączyć." } else { "Kliknij, aby zakręcić, albo wybierz zielone przyłącze." }), clash);
            // Dotkniecie poczatku rury tylko ja zaczyna, a zakret stawia samo stukniecie.
            let q = to(from.at);
            let away = (q[0] - k.i.mouse[0]).hypot(q[1] - k.i.mouse[1]) > 36.0 * s;
            // Mysza mozna tez przeciagnac rure od przylacza do przylacza.
            let pulled = !touch && k.i.released && near.1.is_some() && away;
            if pulled || k.i.drop() && (!touch || near.1.is_some() || k.i.tap && away) {
                match near.1 {
                    Some(e) => {
                        self.mark();
                        let mut via = via;
                        let (mut a, mut e) = (a, e);
                        // Rura z samouczka idzie droga z podgladu i zgodnie z woda, zeby pompa wstawila sie we wlasciwa strone.
                        if let Some((p, q, bends)) = aim { (a, e, via) = (p, q, bends) }
                        let Some((plan, id)) = self.plan.tie(a, e, &via) else { return };
                        (self.plan, self.chosen) = (plan, Some(id));
                        self.trace = None;
                        // Na komputerze rur kladzie sie zwykle kilka pod rzad. Narzedzie odklada Esc albo drugie klikniecie w liste.
                        if touch || self.lesson.is_some() { self.tool = Tool::Select }
                        self.changed();
                        self.sounds.push((Snd::Click, 0.4, 1.3));
                    }
                    // Zakrety w lekcji sa juz gotowe.
                    None if aim.is_some() || clash => {}
                    None => self.trace.as_mut().unwrap().1.push(snap),
                }
            }
        } else if seen {
            self.tip(k, tr("Rura"), tr(if let Some(Tap::Pipe(_)) = near.1 { "Tu rura się rozgałęzi. Kliknij, aby zacząć." } else { "Wybierz przyłącze, od którego ma iść." }), false);
            if let (true, Some(e)) = (k.i.pressed, near.1) {
                self.trace = Some((e, vec![]));
            }
        }
    }

    // ---------------------------------------------------------------- praca

    /// Miejsce numeru pompy na rysunku; pompy wbudowane maja go na dole zbiornika.
    fn chip_at(&self, id: u32) -> Option<V2> {
        let i = self.plan.item(id)?;
        let c = i.center();
        if let Some(b) = crate::rbmk::Body::of(i) { return Some(b.chip()) }
        Some(if i.kind == Kind::Pump { [c[0] + 32.0, c[1] - 32.0] } else { [c[0], i.at[1] + i.size[1] - 26.0] })
    }

    /// Przenosi widok w to miejsce w poziomie, bez zmiany skali.
    pub fn look(&mut self, x: f32) {
        (self.fit, self.whole) = (false, false);
        self.cam[0] = x;
    }
    /// Miejsce na maly rysunek calego okretu: morze nad kadlubem, po prawej.
    fn ship_map(&self, w: f32, h: f32) -> Option<R> {
        self.plan.hull?;
        let (f, s) = (self.field(w, h), self.scale);
        // Na lezacym telefonie nad kadlubem jest malo miejsca.
        let (wide, tall) = if self.small && !self.upright { (230.0 * s, 74.0 * s) } else { (330.0 * s, 96.0 * s) };
        Some([f[0] + f[2] - wide - 12.0 * s, f[1] + 12.0 * s, wide, tall])
    }
    /// Caly okret w pomniejszeniu z ramka tego, co widac. Klikniecie przenosi widok w to miejsce, a silownia wraca do zwyklego dopasowania.
    fn ship_view(&mut self, k: &mut Ink, r: R, seen: V2, remote: bool) {
        let (Some(e), s) = (self.plan.whole(), self.scale) else { return };
        let over = k.over(r);
        k.p.rect(r[0], r[1], r[2], r[3], 8.0 * s, alpha(k.l.panel, 0.88));
        k.p.frame(r[0], r[1], r[2], r[3], 8.0 * s, 1.5 * s, if over { ACCENT } else { k.l.edge });
        let z = (r[2] - 20.0 * s) / (e[2] - e[0]);
        let org = [r[0] + 10.0 * s - e[0] * z, r[1] + 4.0 * s - e[1] * z];
        let look = if self.run.is_some() { Look::Blocks } else { Look::Edit };
        // Wrak widac takze tutaj, razem z dnem, ktore sie zbliza.
        let sunk = self.run.as_ref().filter(|r| r.plant.holed > 0.0 || r.plant.fire > 0.0);
        k.p.mini = [org[0], org[1], z, 0.0];
        let sea = [r[0] + 2.0 * s, r[1] + 2.0 * s, r[2] - 4.0 * s, r[3] - 4.0 * s];
        let mut c = Scene { p: k.p, plan: &self.plan, check: &self.check, run: sunk.map(|r| (&r.plant, r.motion)), hall: None, fluid: None, look, org, zoom: z, ui: 0.4 * s, time: self.time };
        c.abyss(sea);
        c.hull();
        c.drowned();
        if let Some(q) = sunk { q.wake.draw(c.p, org, z, [sea[0], sea[1], sea[2], sea[3] - 24.0 * s], false) }
        c.mire(sea);
        // Silownia na zolto, zeby bylo wiadomo, gdzie jest reaktor.
        if let Some(h) = self.plan.hull.filter(|_| sunk.is_none()) { k.p.rect(org[0] + h[0] * z, org[1] + h[1] * z, (h[2] - h[0]) * z, (h[3] - h[1]) * z, 2.0 * s, alpha(ACCENT, 0.75)) }
        let half = [seen[0] / 2.0 / self.zoom, seen[1] / 2.0 / self.zoom];
        let x = [0, 1].map(|n| (org[0] + (self.cam[0] + half[0] * [-1.0, 1.0][n]) * z).clamp(r[0] + 3.0 * s, r[0] + r[2] - 3.0 * s));
        k.p.frame(x[0], r[1] + 3.0 * s, x[1] - x[0], r[3] - 28.0 * s, 4.0 * s, 1.5 * s, ACCENT);
        let t = tr("Kliknij miejsce, które chcesz zobaczyć");
        let px = k.p.fitting(r[2] - 12.0 * s, t, 15.0 * s, Medium, 1);
        k.p.center(r[0] + r[2] / 2.0, r[1] + r[3] - 9.0 * s, t, px, Medium, k.l.text);
        if k.hit(r) {
            let to = (k.i.mouse[0] - org[0]) / z;
            self.whole = false;
            self.fit = self.plan.hull.is_some_and(|h| to > h[0] && to < h[2]);
            if !self.fit {
                // Z daleka najpierw zbliza do wielkosci, w ktorej cos widac.
                if remote { self.zoom = seen[0] / 2100.0 }
                self.cam[0] = to.clamp(e[0], e[2]);
            }
        }
    }

    /// Numery pomp: te same, co w panelu po lewej.
    fn chips(&self, k: &mut Ink, org: V2) {
        let s = self.scale * if self.small { 0.72 } else { 1.0 };
        let run = self.run.as_ref().map(|r| &r.plant);
        let not = self.plan.standby();
        let own: Vec<u32> = self.plan.items.iter().filter(|i| i.kind == Kind::Pump && !not.contains(&i.id)).map(|i| i.id).collect();
        let mut list: Vec<(u32, usize)> = own.iter().map(|&i| (i, own.iter().filter(|&&j| j <= i).count())).collect();
        list.extend(self.check.pumps.iter().filter(|p| p.inside).map(|p| (p.id, p.number)));
        let ruin = self.ruin(org);
        for (id, number) in list {
            let Some(at) = self.chip_at(id) else { continue };
            let q = self.on(org, at);
            if ruin.is_some_and(|b| meets(b, [q[0] - 19.0 * s, q[1] - 13.0 * s, q[0] + 19.0 * s, q[1] + 13.0 * s])) { continue }
            let on = run.is_none_or(|p| p.pumps.iter().position(|x| x.id == id).is_some_and(|n| p.running(n)));
            let (w, h) = (38.0 * s, 26.0 * s);
            let r = [q[0] - w / 2.0, q[1] - h / 2.0, w, h];
            k.p.busy.push([r[0], r[1], r[0] + w, r[1] + h]);
            k.p.rect(r[0], r[1], w, h, 6.0 * s, if on { ACCENT } else { INK });
            k.p.frame(r[0], r[1], w, h, 6.0 * s, 1.5 * s, if on { ACCENT } else { RED });
            k.p.center(q[0], q[1] + 6.0 * s, &format!("P{number}"), 17.0 * s, Bold, if on { INK } else { LINE });
            if self.hover == Some(id) { k.pulse_plain(r) }
        }
    }

    /// Etykiety z liczbami przy elementach.
    fn tags(&self, k: &mut Ink, org: V2) {
        let Some(r) = &self.run else { return };
        let p = &r.plant;
        let z = self.grain();
        let chips = k.p.busy.len();
        let ruin = self.ruin(org);
        // Zbiornik zrzutowy PWR: napis stoi obok niego, nad pusta podloga.
        let tub = crate::scene::tub(&self.plan, &self.check).filter(|_| p.holed == 0.0).map(|c| {
            let (q, bar) = (&p.quench, p.quench.pressure(p.containment));
            let t = if q.burst { tr("pęknięta membrana").into() } else if q.into > 0.5 || bar > 2.0 { format!("{} °C, {} bar", num(q.t, 0), num(bar, 1)) } else { format!("{} °C", num(q.t, 0)) };
            let s = self.scale * if self.small { 0.72 } else { 1.0 };
            let half = (k.p.width(&t, 18.0 * s, Bold) / 2.0 + 21.0 * s) / z;
            ([if c.left(&self.plan) { c.b[0] - half } else { c.b[2] + half }, c.b[3] - 17.0 * s / z], t, q.burst || q.t > 60.0)
        });
        let mut tag = |at: V2, t: String, hot: bool| {
            let s = self.scale * if self.small { 0.72 } else { 1.0 };
            let w = k.p.width(&t, 18.0 * s, Bold) + 26.0 * s;
            let q = self.on(org, at);
            let (x, y) = (q[0] - w / 2.0, q[1] - 17.0 * s);
            // Numer pompy zostaje widoczny: liczba staje nad nim.
            let y = k.p.busy[..chips].iter().filter(|b| x < b[2] && b[0] < x + w && y < b[3] && b[1] < y + 34.0 * s).fold(y, |y, b| y.min(b[1] - 36.0 * s));
            if ruin.is_some_and(|b| meets(b, [x, y, x + w, y + 34.0 * s])) { return }
            k.p.busy.push([x, y, x + w, y + 34.0 * s]);
            k.p.rect(x, y, w, 34.0 * s, 6.0 * s, alpha(INK, 0.9));
            k.p.frame(x, y, w, 34.0 * s, 6.0 * s, 1.5 * s, if hot { RED } else { WORK.edge });
            k.p.center(x + w / 2.0, y + 23.5 * s, &t, 18.0 * s, Bold, LINE);
        };
        if let Some((at, t, hot)) = tub { tag(at, t, hot) }
        if let Some(b) = self.plan.drive() { tag([(b[0] + b[2]) / 2.0, b[3] + 42.0], format!("{} MW", num(p.thrust, if p.thrust < 9.95 { 1 } else { 0 })), false) }
        for i in &self.plan.items {
            let c = i.center();
            match i.kind {
                Kind::Generator if p.spec.ship => tag([c[0], i.at[1] + i.size[1] + 26.0], format!("{} MW", num(p.electric, 1)), false),
                Kind::Vessel if p.spec.gas.is_some() => {}
                Kind::Core if p.spec.gas.is_some() => tag([c[0], i.at[1] + i.size[1] + 40.0], format!("{} °C", num(p.dry, 0)), p.dry > crate::plant::TRISO),
                Kind::Vessel if i.drum => tag(crate::rbmk::Body::of(i).unwrap().tag(), format!("{} °C", num(p.water_t(), 0)), p.vessel.s.p > p.spec.pressure * 1.05),
                // Dwie rozne wody: goraca plynie w rurach, a chlodna stoi w zbiorniku. Kazdy napis wisi przy swojej.
                Kind::Vessel if p.spec.heavy => {
                    let half = 17.0 * self.scale * if self.small { 0.72 } else { 1.0 } / z;
                    tag([c[0] + if self.small { 60.0 } else { 0.0 }, crate::header::top(i) - 12.0 - half], format!("{} {} °C", tr("W rurach"), num(p.water_t(), 0)), p.primary.boiling);
                    if p.bath.level > 0.05 && !p.fallen { tag([c[0], i.at[1] + i.size[1] + 7.0 + half], format!("{} {} °C", tr("Moderator"), num(p.bath.t, 0)), p.bath.t > 95.0) }
                }
                Kind::Vessel => tag([c[0], i.at[1] + i.size[1] * if p.spec.below { 0.065 } else { 0.17 }], format!("{} °C", num(p.water_t(), 0)), p.primary.boiling || p.spec.primary.is_none() && p.vessel.s.p > p.spec.pressure * 1.12),
                Kind::Boiler => tag([c[0], i.at[1] + i.size[1] * 0.2], format!("{} °C", num(p.vessel.s.t, 0)), p.level() < 0.2 * p.spec.level),
                Kind::Pool => tag([c[0], i.at[1] + i.size[1] * 0.2], format!("{} °C", num(p.vessel.s.t, 0)), !p.spec.magic && p.vessel.s.t > 70.0),
                Kind::Condenser => tag([c[0], i.at[1] + i.size[1] * 0.42], format!("{} °C", num(p.condenser.s.t, 0)), p.back() > 0.3),
                // Ile stopni ma woda, gdy z niego wychodzi: stoi nad wylotem i nie zaslania rury z para.
                Kind::Heater if p.spec.heater > 0.0 => tag([c[0] + (i.socket(self.check.gear(i.id).1 as usize).at[0] - c[0]).signum() * (12.0 + 43.0 * self.scale * if self.small { 0.72 } else { 1.0 } / z), i.at[1] - 26.0], format!("{} °C", num(p.feed_temp, 0)), false),
                Kind::Turbine | Kind::LowTurbine if p.tremor() > wet::ROUGH && (i.kind == Kind::LowTurbine || !p.spec.split) => tag([c[0], i.bounds()[1] - 86.0], format!("{} {} mm/s", tr("drgania"), num(p.tremor(), 0)), true),
                Kind::Turbine if p.alone.is_some() || p.adrift && p.speed > 1.005 && (p.hung || self.lesson.is_none()) => tag([c[0], if self.small && !self.upright { i.center()[1] } else { i.bounds()[1] - 86.0 }], format!("{} {}%", tr("obroty"), num(100.0 * p.speed, 0)), p.speed > 1.06 || p.alone.is_some() && p.speed < 0.985),
                Kind::Tower => tag([c[0], i.at[1] + i.size[1] + 24.0], format!("{} °C", num(p.basin, 0)), p.basin > 45.0),
                Kind::Injection if p.backup.line(i.id).is_some_and(|n| p.backup.lines[n].on || p.backup.lines[n].left < 0.995) => {
                    let l = &p.backup.lines[p.backup.line(i.id).unwrap()];
                    let t = if l.on && p.backup.sump { tr("woda z dna obudowy").into() } else { format!("{}%", num(100.0 * l.left, 0)) };
                    tag([c[0], i.at[1] + i.size[1] * 0.5], t, l.on && p.backup.pull < 0.5)
                }
                // Silnik drugiego wtrysku bez chlodzenia. Na telefonie napis stoi obok miernika przy ogrodzeniu.
                Kind::Pump if p.backup.motor > 40.0 && p.backup.line(i.id).is_some_and(|n| n > 0) => tag([c[0] + if self.small { 92.0 * self.scale / z } else { 0.0 }, c[1] + 52.0], if p.backup.burnt { tr("silnik spalony").into() } else { format!("{} {} °C", tr("silnik"), num(p.backup.motor, 0)) }, p.backup.motor > crate::plant::HOT),
                Kind::Pump if p.choking(i.id) > 0.05 => {
                    let of = p.pumps.iter().find(|x| x.id == i.id).map(|x| x.of);
                    tag([c[0], c[1] + 52.0], tr(gulp(of)).into(), true)
                }
                Kind::Sea => tag([c[0], i.at[1] + i.size[1] + 24.0], format!("{} °C", num(p.basin, 0)), false),
                Kind::Core | Kind::Nozzle if p.rocket.burst.is_some() => {}
                Kind::Core if p.spec.engine.is_some() => tag([c[0], i.at[1] + i.size[1] * 0.5 - 4.0], format!("{} °C", num(p.dry, 0)), p.rocket.peak > crate::plant::rocket::EDGE),
                Kind::Tank => tag(c, format!("{} t", num(p.rocket.tank / 1000.0, 1)), p.rocket.tank < p.spare()),
                Kind::Nozzle => tag([c[0] + 0.32 * i.size[0], i.at[1] + i.size[1] + 24.0], format!("{} kN", num(p.rocket.thrust, if p.rocket.thrust < 9.95 { 1 } else { 0 })), false),
                Kind::Core if p.spec.magic => tag([c[0], i.at[1] - 26.0], format!("{} °C", num(p.fuel, 0)), p.bare() > 0.02),
                Kind::Core if p.bare() > 0.02 || p.shattered => tag([c[0], i.at[1] - 26.0], format!("{} °C", num(p.dry.max(if p.spec.primary.is_some() { 0.0 } else { p.fuel }), 0)), true),
                _ => {}
            }
        }
        // Para z reaktora z kulami jest duzo goretsza niz woda, ktora wrze w wytwornicy.
        if p.spec.gas.is_some() && p.steam > 0.02 * p.spec.steam {
            let long = |s: &[V2]| dist(s[0], s[1], s[1]);
            let all = self.plan.pipes.iter().filter(|q| self.check.role(q.id).0 == Role::Main).flat_map(|q| self.plan.path(q).windows(2).map(|s| [s[0], s[1]]).collect::<Vec<_>>());
            if let Some(g) = all.max_by(|a, b| long(a).total_cmp(&long(b))) {
                tag([(g[0][0] + g[1][0]) / 2.0, (g[0][1] + g[1][1]) / 2.0 - 34.0], format!("{} °C", num(p.steam_t(), 0)), false);
            }
        }
        for q in &self.plan.pipes {
            if self.check.role(q.id).0 == Role::Hot {
                let pts = self.plan.path(q);
                let g = pts.windows(2).max_by(|a, b| dist(a[0], a[1], a[1]).total_cmp(&dist(b[0], b[1], b[1]))).unwrap();
                tag([(g[0][0] + g[1][0]) / 2.0, (g[0][1] + g[1][1]) / 2.0 - 34.0], format!("{} °C", num(p.outlet(), 0)), false);
            }
        }
    }

    /// Mierniki promieniowania: w obudowie i przy ogrodzeniu. W alarmie mrugaja.
    fn counters(&self, k: &mut Ink, org: V2) {
        let Some(r) = &self.run else { return };
        let p = &r.plant;
        if p.spec.magic || p.spec.engine.is_some() { return }
        let s = self.scale * if self.small { 0.72 } else { 1.0 };
        let mut list = vec![];
        if let Some(b) = self.plan.first(Kind::Containment).filter(|_| p.spec.contained) {
            // Na telefonie w srodku PWR nie ma miejsca miedzy podpisami, wiec miernik wisi na rogu obudowy.
            let at = match p.spec.primary { Some(_) if self.small => [0.12 * b.size[0], -20.0], Some(_) => [0.465 * b.size[0], 58.0], None => [0.2 * b.size[0], 58.0] };
            list.push(([b.at[0] + at[0], b.at[1] + at[1]], p.dose.inside, p.dose.alarm[0]));
        }
        let e = self.plan.extent();
        list.push(([e[0] + if self.plan.hull.is_some() { 150.0 } else { 80.0 }, if self.plan.hull.is_some() { e[3] } else { e[3] + 52.0 }], p.dose.outside, p.dose.alarm[1]));
        if let Some(b) = self.plan.first(Kind::Boiler).filter(|_| p.dose.alarm[2]) { list.push(([b.center()[0], b.at[1] + if self.small { 0.5 } else { 0.32 } * b.size[1]], f64::NAN, true)) }
        // W burzy tablica zabiera na telefonie pol ekranu, wiec zostaja tylko mierniki, ktore alarmuja.
        if self.small && self.stormy() { list.retain(|c| c.2) }
        for (at, v, alarm) in list {
            let t = if v.is_nan() { tr("skażona para").to_string() } else { sievert(v) };
            let w = k.p.width(&t, 18.0 * s, Bold) + 54.0 * s;
            let q = self.on(org, at);
            let (x, y) = (q[0] - w / 2.0, q[1] - 17.0 * s);
            // Miernik na obudowie, ktora wyjechala za ekran, wyjezdza razem z nia.
            let gone = self.small && self.upright && at[1] < e[3] && self.plan.first(Kind::Containment).is_some_and(|b| org[0] + b.bounds()[2] * self.zoom < x + w);
            let x = if self.small && !gone { x.max(8.0 * s) } else { x };
            if self.ruin(org).is_some_and(|b| meets(b, [x, y, x + w, y + 34.0 * s])) { continue }
            let lit = alarm && self.time * 2.0 % 1.0 < 0.6;
            k.p.busy.push([x, y, x + w, y + 34.0 * s]);
            k.p.rect(x, y, w, 34.0 * s, 6.0 * s, if lit { RED } else { alpha(INK, 0.9) });
            k.p.frame(x, y, w, 34.0 * s, 6.0 * s, 1.5 * s, if alarm { RED } else { WORK.edge });
            // Znak promieniowania: trzy skrzydla.
            let c = [x + 20.0 * s, y + 17.0 * s];
            k.p.disc(c[0], c[1], 11.0 * s, ACCENT);
            for n in 0..3 {
                let a = std::f32::consts::FRAC_PI_6 * (4.0 * n as f32 + 1.0);
                let pt = |r: f32, a: f32| [c[0] + r * s * a.cos(), c[1] + r * s * a.sin()];
                k.p.tri(c, pt(9.5, a - 0.5), pt(9.5, a + 0.5), 0.0, INK);
            }
            k.p.disc(c[0], c[1], 3.4 * s, ACCENT);
            k.p.disc(c[0], c[1], 2.0 * s, INK);
            k.p.text(x + 38.0 * s, y + 23.5 * s, &t, 18.0 * s, Bold, LINE);
        }
    }

    /// Klikanie pomp i zaworow wprost na rysunku.
    fn touch(&mut self, k: &mut Ink, w: f32, h: f32) {
        let m = self.world(k.i.mouse, w, h);
        let click = k.i.click();
        let slack = if k.i.touch { 20.0 * self.scale / self.grain() } else { 0.0 };
        if self.flying() { return self.rocket_touch(k, m, slack) }
        let inside = self.check.pumps.iter().find(|p| p.inside && self.chip_at(p.id).is_some_and(|c| (c[0] - m[0]).abs() < 24.0 + slack && (c[1] - m[1]).abs() < 18.0 + slack)).map(|p| p.id);
        // Palec w stabilizatorze otwiera jego karte, a nie blokuje zaworu, ktory stoi tuz obok.
        let keep = self.plan.first(Kind::Pressurizer).is_some_and(|i| i.holds(m)) && self.run.as_ref().is_some_and(|r| r.plant.spec.primary.is_some() && r.plant.spec.gas.is_none());
        let gear = self.gear_at(m, if keep { 0.0 } else { slack }).filter(|i| i.kind != Kind::Joint).cloned();
        let id = inside.or(gear.as_ref().filter(|i| i.kind == Kind::Pump).map(|i| i.id));
        if let (Some(id), Some(r)) = (id, &mut self.run) {
            let p = &mut r.plant;
            let Some(n) = p.pumps.iter().position(|x| x.id == id) else { return self.valve_line(k, id, click) };
            if click {
                p.press(n);
                self.sounds.push((Snd::Click, 0.5, 1.0));
            }
            let (x, on) = (p.pumps[n], p.running(n));
            let name = pump_name(x.of, &p.spec);
            self.tip(k, &format!("P{}  {}", x.number, tr(name)), tr(if x.dead { "Ta pompa jest zepsuta. Wyślij do niej ekipę." } else if on { "Kliknij, aby zatrzymać pompę." } else { "Kliknij, aby włączyć pompę." }), false);
            return;
        }
        // Kran i stabilizator obsluguje sie wprost na rysunku.
        if let (Some(q), Some(r)) = (self.plan.tap(), &mut self.run) {
            if (q[0] - m[0]).abs() < 34.0 + slack && (q[1] - m[1]).abs() < 34.0 + slack {
                if click {
                    r.plant.tap = !r.plant.tap;
                    self.sounds.push((Snd::Click, 0.5, 1.0));
                }
                let on = r.plant.tap;
                return self.tip(k, tr("Kran"), tr(if on { "Kliknij, aby zakręcić wodę." } else { "Kliknij, aby puścić wodę." }), false);
            }
        }
        if gear.is_none() && keep {
            if click {
                // Na telefonie karta zabiera pol ekranu, wiec widok przesuwa sie obok niej.
                (self.keeper, self.fit) = (!self.keeper, self.fit || self.small);
                self.sounds.push((Snd::Click, 0.5, 1.0));
            }
            if !self.keeper { self.tip(k, tr("Stabilizator ciśnienia"), tr("Kliknij, aby sterować ciśnieniem."), false) }
            return;
        }
        if gear.is_none() && self.fuel_touch(k, m, click) { return }
        let Some(i) = gear else { return };
        let role = self.check.gear(i.id).0;
        let Some(r) = &mut self.run else { return };
        let p = &mut r.plant;
        let mut seize = false;
        if role == Role::Injection { return self.valve_line(k, i.id, click) }
        let state = match (i.kind, role) {
            (Kind::Valve, Role::Reserve) => Some((&mut p.backup.on[Source::Tank as usize], true, "Kliknij, aby zamknąć zawór.", "Kliknij, aby otworzyć zawór.")),
            (Kind::Valve, Role::Bleed) => Some((&mut p.bleed, true, "Kliknij, aby zamknąć zawór.", "Kliknij, aby otworzyć zawór.")),
            (Kind::Relief, _) => Some((&mut p.relief_ok, true, "Kliknij, aby zablokować zawór.", "Kliknij, aby odblokować zawór.")),
            _ => None,
        };
        let text = if let Some((on, can, off, back)) = state {
            if click { *on = !*on && can }
            // Zawor, ktorym rusza program, gracz odbiera mu razem ze sterami.
            seize = click && role == Role::Bleed && p.pilot.as_ref().is_some_and(|q| q.holds(crate::pilot::BLEED));
            if *on { off } else { back }
        } else if i.kind == Kind::Valve && role == Role::Main {
            if click { p.isolate = !p.isolate }
            if p.isolate { "Kliknij, aby otworzyć zawór." } else { "Kliknij, aby zamknąć zawór." }
        } else if i.kind == Kind::Valve && role == Role::Bypass {
            if click {
                p.bypass_set = if p.bypass_shown() > 0.02 { 0.0 } else { 1.0 };
                p.bypass_auto = false;
            }
            match (p.bypass_auto, p.bypass_shown() > 0.02) {
                (true, false) => "Pilnuje go automat. Kliknij, aby przejąć zawór i go otworzyć.",
                (true, true) => "Otworzył go automat. Kliknij, aby przejąć zawór i go zamknąć.",
                (false, false) => "Sterujesz sam. Kliknij, aby otworzyć zawór.",
                (false, true) => "Sterujesz sam. Kliknij, aby zamknąć zawór.",
            }
        } else {
            return;
        };
        if click { self.sounds.push((Snd::Click, 0.5, 1.0)) }
        self.tip(k, tr(i.kind.name()), tr(text), false);
        if seize { self.seize() }
    }

    /// Pompa i zawor wtrysku maja jeden przelacznik, ten sam co w panelu.
    fn valve_line(&mut self, k: &mut Ink, id: u32, click: bool) {
        let Some(p) = self.run.as_mut().map(|r| &mut r.plant) else { return };
        let Some(n) = p.backup.line(id) else { return };
        if click {
            if n == 0 { p.injection_ok = !p.injection_ok } else { p.backup.spare_ok = !p.backup.spare_ok }
            self.sounds.push((Snd::Click, 0.5, 1.0));
        }
        let text = if n > 0 && p.backup.burnt { "Silnik tej pompy się spalił. Na tym dyżurze już nie ruszy." } else if n > 0 && p.backup.stuffy() { "Silnika tej pompy nic nie chłodzi, dopóki stoi główny wtrysk. Przy 130 °C się spali." } else if n == 0 && p.backup.dead[0] && p.backup.mute { "Ta pompa nie tłoczy wody. Dlaczego, sprawdzi ekipa." } else if n == 0 && p.backup.dead[0] { "Ta pompa jest zepsuta. Wyślij do niej ekipę." } else if p.backup.allowed(n, p.injection_ok) { "Rusza sam, gdy brakuje wody. Kliknij, aby wyłączyć wtrysk." } else { "Kliknij, aby włączyć wtrysk." };
        self.tip(k, tr(if n == 0 { "Wtrysk awaryjny" } else { "Drugi wtrysk" }), tr(text), false);
    }

    /// Karta obok stabilizatora: automat albo cztery reczne ruchy.
    fn keeper_card(&mut self, k: &mut Ink, w: f32, h: f32) {
        self.held = None;
        let Some(r) = self.keeper_box(w, h).filter(|_| !self.menu && !self.rules && self.drawer.is_none()) else { return };
        let Some(i) = self.plan.first(Kind::Pressurizer) else { return };
        let b = i.bounds();
        let (p, q) = (self.screen([b[0], b[1]], w, h), self.screen([b[2], b[3]], w, h));
        k.p.frame(p[0] - 5.0, p[1] - 5.0, q[0] - p[0] + 10.0, q[1] - p[1] + 10.0, 8.0, 2.0 * self.scale, ACCENT);
        let [x, y, wide, tall] = r;
        let s = wide / 300.0;
        self.held = Some(r);
        let Some(run) = &mut self.run else { return };
        let plant = &mut run.plant;
        let was = std::mem::replace(&mut k.s, s);
        k.p.rect(x, y, wide, tall, 10.0 * s, alpha(INK, 0.97));
        k.p.frame(x, y, wide, tall, 10.0 * s, 1.5 * s, k.l.edge);
        k.text(x + 16.0 * s, y + 29.0 * s, tr("Stabilizator ciśnienia"), 18.5, Bold, k.l.text);
        let shut = k.button([x + wide - 42.0 * s, y + 9.0 * s, 32.0 * s, 32.0 * s], "×", false);
        let c = &plant.primary;
        let t = format!("{} bar, {} {}%", num(c.p, 1), tr("woda"), num(c.level * 100.0, 0));
        k.text(x + 16.0 * s, y + 55.0 * s, &t, 16.5, Medium, k.l.sub);
        let hand = &mut plant.keeper;
        if k.switch([x + 12.0 * s, y + 68.0 * s, wide - 24.0 * s, 56.0 * s], tr("Automat stabilizatora"), tr(if hand.auto { "trzyma ciśnienie i poziom" } else { "wyłączony, sterujesz sam" }), hand.auto) {
            *hand = crate::plant::Keeper { auto: !hand.auto, ..crate::plant::Keeper::AUTO };
        }
        let half = (wide - 32.0 * s) / 2.0;
        for (n, name) in ["Grzałki", "Prysznic", "Dopływ wody", "Upust wody"].into_iter().enumerate() {
            let on = if hand.auto { [hand.heating > 0.05, hand.spraying > 0.05, hand.flow > 0.1, hand.flow < -0.1][n] } else { [hand.heat, hand.spray, hand.fill, hand.drain][n] };
            let r = [x + 12.0 * s + (n % 2) as f32 * (half + 8.0 * s), y + 134.0 * s + (n / 2) as f32 * 58.0 * s, half, 50.0 * s];
            k.mark(r, tr(name));
            if k.button(r, tr(name), on) {
                // Pierwszy ruch reka zabiera stabilizator automatowi.
                if hand.auto { *hand = crate::plant::Keeper { auto: false, ..crate::plant::Keeper::AUTO } }
                match n {
                    0 => hand.heat = !on,
                    1 => hand.spray = !on,
                    2 => (hand.fill, hand.drain) = (!on, false),
                    _ => (hand.drain, hand.fill) = (!on, false),
                }
            }
        }
        k.s = was;
        if shut { (self.keeper, self.fit) = (false, self.fit || self.small) }
    }
    /// Gdzie lezy karta stabilizatora, gdy jest otwarta.
    fn keeper_box(&self, w: f32, h: f32) -> Option<R> {
        if !self.keeper || self.run.is_none() || self.plan.first(Kind::Pressurizer).is_none() { return None }
        let f = self.field(w, h);
        let s = self.scale * if self.small { 1.0 } else { 1.15 };
        let (wide, tall) = (300.0 * s, 262.0 * s);
        // Nad rysunkiem, obok mapy rdzenia, a na telefonie pod nim: elektrownia ma byc caly czas widoczna.
        let x = if self.small { f[0] + 10.0 * s } else { f[0] + if self.map { 364.0 } else { 12.0 } * self.scale };
        let y = if self.small { (f[1] + f[3] - tall - 52.0 * s).max(f[1] + 4.0 * s) } else { f[1] + 10.0 * s };
        Some([x, y, wide, tall])
    }

    fn rupture(&mut self, k: &mut Ink, w: f32, h: f32) {
        let m = self.world(k.i.mouse, w, h);
        let org = self.origin(w, h);
        let z = self.grain();
        let pts = |id: u32| -> Vec<V2> { self.plan.path(self.plan.pipes.iter().find(|p| p.id == id).unwrap()).into_iter().map(|p| self.on(org, p)).collect() };
        let Some((id, seg)) = self.plan.pipe_at(m, if k.i.touch { (26.0 * self.scale / z).max(22.0) } else { 22.0 }) else {
            self.tip(k, tr("Pęknięcie rury"), tr(if k.i.touch { "Stuknij rurę, która ma pęknąć." } else { "Najedź na rurę, która ma pęknąć." }), true);
            return;
        };
        // Lekcja o peknietej rurze sama wybiera miejsce.
        let aim = self.aim();
        let strict = self.lesson.as_ref().is_some_and(|l| l.course().uses("Pęknięcie rury"));
        if strict && aim.is_none_or(|a| a.1 != id) {
            self.tip(k, tr("Pęknięcie rury"), tr("W tej lekcji pęka rura w zaznaczonym miejscu."), true);
            return;
        }
        let seen = pts(id);
        let pts = self.plan.path(self.plan.pipes.iter().find(|p| p.id == id).unwrap());
        let (a, b) = (pts[seg], pts[seg + 1]);
        for g in seen.windows(2) {
            k.p.line(g[0], g[1], 3.0 * self.scale, RED);
        }
        self.tip(k, tr("Pęknięcie rury"), tr("Kliknij miejsce, w którym ma pęknąć."), true);
        if k.i.drop() {
            let flat = (a[1] - b[1]).abs() < 0.5;
            let at = if flat { [m[0].clamp(a[0].min(b[0]), a[0].max(b[0])), a[1]] } else { [a[0], m[1].clamp(a[1].min(b[1]), a[1].max(b[1]))] };
            let (at, dir) = match aim.filter(|_| strict) { Some((at, _)) => (at, [0.0, -1.0]), None => (at, if flat { [0.0, -1.0] } else { [1.0, 0.0] }) };
            self.snap(id, at, dir);
        }
    }
    /// Rura peka w tym miejscu.
    fn snap(&mut self, id: u32, at: V2, dir: V2) {
        let role = self.check.role(id).0;
        // Basen oproznia sie tylko do wysokosci dziury albo przylacza, jezeli ono lezy wyzej.
        let height = self.plan.first(Kind::Pool).map_or(0.0, |b| {
            let port = self.plan.pipes.iter().find(|p| p.id == id).into_iter().flat_map(|p| [p.from, p.to]).find(|e| e.0 == b.id).and_then(|e| self.plan.end(e));
            let y = port.map_or(if role == Role::PoolIn { b.at[1] + b.size[1] * 0.45 } else { b.at[1] + b.size[1] * 0.3 }, |s| s.at[1]).min(at[1]);
            ((b.at[1] + b.size[1] - 16.0 - y) / self.plan.unit).max(0.0) as f64
        });
        if let Some(r) = &mut self.run {
            r.burst(at, dir, id, &self.check, &self.plan, height);
        }
        self.breaking = false;
    }

    // ---------------------------------------------------------------- panele

    fn panels(&mut self, k: &mut Ink, w: f32, h: f32) {
        let s = self.scale;
        let l = k.l;
        let on = self.run.is_some();
        k.p.rect(0.0, 72.0 * s, 300.0 * s, h, 0.0, l.panel);
        k.p.rect(w - 370.0 * s, 72.0 * s, 370.0 * s, h, 0.0, l.panel);
        // Pod przewijanym menu pasek rysuje sie na koncu.
        if !self.menu { self.top_bar(k, w) }
        if on {
            if self.rig().is_some() { return self.bench_panels(k, w) }
            if self.in_hall() { return self.hall_panels(k, w, h) }
            self.left_run(k, h);
            self.right_run(k, w, h);
            self.tabs(k, [300.0 * s, 72.0 * s, w - 670.0 * s, self.strip()]);
            if !self.rules {
                self.core_map(k, h);
                self.keeper_card(k, w, h);
                self.timeline(k, w, h);
                self.mission(k, w, h);
                self.demand(k, w, h);
                self.quest(k, w, h);
            }
        } else {
            self.left_edit(k, h);
            self.right_edit(k, w, h);
            self.tabs(k, [300.0 * s, 72.0 * s, w - 670.0 * s, self.strip()]);
            // Lekcja ma w 3D w tym miejscu przycisk powrotu do rysunku.
            if self.rules || self.deep() && self.flat_step() { return }
            let help = if self.deep() { tr("Przeciągnij, żeby obrócić widok    Prawy przycisk przesuwa, kółko przybliża    Kliknij element, żeby zobaczyć liczby    Rysuje się w 2D") } else { tr("Przeciągnij, aby przesunąć    F odwróć    R obróć    Del usuń    Ctrl+Z cofnij    Prawy przycisk przesuwa widok, kółko przybliża") };
            if self.deep() {
                let wide = k.p.width(help, 16.5 * s, Regular) + 28.0 * s;
                k.p.rect(312.0 * s, h - 50.0 * s, wide, 38.0 * s, 8.0 * s, alpha(INK, 0.72));
            }
            k.text(324.0 * s, h - 26.0 * s, help, 16.5, Regular, alpha(LINE, if self.deep() { 0.95 } else { 0.7 }));
        }
    }
    /// Lewy brzeg przyciskow widoku i czasu na gornym pasku.
    fn rail(&self, w: f32) -> f32 {
        w - if self.full.is_some() { 1118.0 } else { 1064.0 } * self.scale
    }
    /// Srodek przelacznika Projekt / Praca: srodek paska, a w waskim oknie dalej w lewo, bo po prawej sa przyciski widoku i czasu.
    fn middle(&self, w: f32) -> f32 {
        (w / 2.0).min(self.rail(w) - 162.0 * self.scale)
    }
    fn top_bar(&mut self, k: &mut Ink, w: f32) {
        let (s, l) = (self.scale, k.l);
        k.p.rect(0.0, 0.0, w, 72.0 * s, 0.0, l.panel);
        let (cx, tw) = (self.middle(w), 150.0 * s);
        // Nazwa projektu: klikniecie pozwala ja zmienic. Za dluga skraca sie, a gdy i tak brakuje miejsca, znika tytul gry.
        let mut name = if self.naming { format!("{}|", self.plan.name) } else { titled(&self.plan.name) };
        let ends = cx - tw - (162.0 + self.view_wide()) * s;
        let title = 32.0 * s + k.p.width("Elektrownia", 27.0 * s, Bold) + 28.0 * s;
        let nx = if ends - title > 150.0 * s || k.p.width(&name, 21.0 * s, Regular) < ends - title { k.text(32.0 * s, 46.0 * s, "Elektrownia", 27.0, Bold, l.text) + 28.0 * s } else { 32.0 * s };
        while name.chars().count() > 2 && nx + k.p.width(&name, 21.0 * s, Regular) > ends {
            // Przy pisaniu widac koniec nazwy, a normalnie poczatek.
            if self.naming { name = name.chars().skip(1).collect() } else { name = name.trim_end_matches('…').chars().rev().skip(1).collect::<Vec<_>>().into_iter().rev().collect::<String>().trim_end().to_string() + "…" }
        }
        let end = k.text(nx, 46.0 * s, &name, 21.0, Regular, if self.naming { ACCENT } else { l.sub });
        if k.hit([nx - 6.0, 16.0 * s, end - nx + 12.0, 42.0 * s]) && self.run.is_none() {
            self.naming = true;
        }
        if k.button([end + 24.0 * s, 17.0 * s, 120.0 * s, 38.0 * s], tr("Projekty"), self.menu) {
            self.menu = !self.menu;
            self.over = self.menu;
        }
        // Przy dlugiej nazwie projektu nie ma na niego miejsca, ale zostaje klawisz F9.
        let at = self.view_button(k, end + 152.0 * s, cx - tw - 10.0 * s);
        if !cfg!(target_arch = "wasm32") && at + 96.0 * s < cx - tw - 10.0 * s && k.button([at, 17.0 * s, 96.0 * s, 38.0 * s], tr("Uwaga"), false) { self.remark() }
        k.p.rect(cx - tw, 14.0 * s, 2.0 * tw, 44.0 * s, 22.0 * s, l.deep);
        let on = self.run.is_some();
        k.p.rect(if on { cx } else { cx - tw }, 14.0 * s, tw, 44.0 * s, 22.0 * s, ACCENT);
        k.p.center(cx - tw / 2.0, 43.0 * s, tr("Projekt"), 20.0 * s, Bold, if on { l.text } else { INK });
        k.p.center(cx + tw / 2.0, 43.0 * s, tr("Praca"), 20.0 * s, Bold, if on { INK } else { l.text });
        if on { k.mark([cx - tw, 14.0 * s, tw, 44.0 * s], tr("Projekt")) }
        if k.hit([cx - tw, 14.0 * s, tw, 44.0 * s]) && on && self.forsake() {
            self.run = None;
            self.breaking = false;
            self.fit = true;
        } else if k.hit([cx, 14.0 * s, tw, 44.0 * s]) && !on && !self.menu {
            self.start();
        }
        if k.button([w - 78.0 * s, 17.0 * s, 54.0 * s, 38.0 * s], if english() { "PL" } else { "EN" }, false) {
            self.other_tongue();
        }
        let w = if self.full.is_some() { w - 54.0 * s } else { w };
        if self.full.is_some() { self.full_button(k, [w - 78.0 * s, 17.0 * s, 46.0 * s, 38.0 * s]) }
        if on { return self.top_run(k, w) }
        // Zlecenie zapisuje sie samo.
        let t = tr(if self.saved || self.deal().is_some() && !self.stuck { "Zapisane" } else { "Niezapisane, Ctrl+S" });
        k.p.right(w - 100.0 * s, 44.0 * s, t, 18.0 * s, Regular, l.sub);
    }

    fn left_edit(&mut self, k: &mut Ink, h: f32) -> f32 {
        let s = self.scale;
        let mut y = 104.0 * s;
        let space = self.plan.space();
        let groups: [(&str, &[Tool]); 6] = if space { [
            ("Silnik", &[Tool::Place(Kind::Tank), Tool::Place(Kind::Turbopump), Tool::Place(Kind::Shield), Tool::Place(Kind::Reflector), Tool::Place(Kind::Core), Tool::Place(Kind::Nozzle)]),
            ("Rury i armatura", &[Tool::Pipe, Tool::Place(Kind::Valve)]),
            ("", &[]), ("", &[]), ("", &[]), ("", &[]),
        ] } else { [
            ("Zbiorniki", &[Tool::Place(Kind::Wall), Tool::Place(Kind::Vessel), Tool::Place(Kind::Pool), Tool::Place(Kind::Containment), Tool::Place(Kind::Lid)]),
            ("Reaktor", &[Tool::Place(Kind::Core), Tool::Place(Kind::Injection), Tool::Place(Kind::Boiler), Tool::Place(Kind::Pressurizer)]),
            ("Rury i armatura", &[Tool::Pipe, Tool::Place(Kind::Pump), Tool::Place(Kind::Valve), Tool::Place(Kind::Relief)]),
            ("Maszyny", &[Tool::Place(Kind::Turbine), Tool::Place(Kind::LowTurbine), Tool::Place(Kind::Generator), Tool::Place(Kind::Condenser), Tool::Place(Kind::Heater), Tool::Place(Kind::Exchanger), Tool::Place(if self.plan.hull.is_some() { Kind::Sea } else { Kind::Tower })]),
            ("Zabezpieczenia", &[Tool::Place(Kind::Diesel), Tool::Place(Kind::Battery), Tool::Place(Kind::Accumulator), Tool::Place(Kind::Filter)]),
            ("Wymiana paliwa", &[Tool::Place(Kind::Store), Tool::Place(Kind::Crane), Tool::Place(Kind::Supply), Tool::Place(Kind::Yard)]),
        ] };
        let mut about = None;
        // Okret wymienia paliwo w stoczni, a kule i rury maja wlasne maszyny.
        let bare = self.lesson.is_some() || self.magic() || self.plan.hull.is_some() || self.plan.first(Kind::Core).is_some_and(|c| !crate::hall::Hall::suits(&c.fuel.spec()));
        // Magiczne zrodlo i wiekszosc lekcji obywaja sie bez zasilania awaryjnego.
        let calm = self.magic() || self.lesson.as_ref().is_some_and(|l| !l.course().guards());
        let groups: Vec<_> = groups.into_iter().enumerate().filter(|(n, g)| !(g.1.is_empty() || *n == 4 && calm || *n == 5 && bare)).map(|g| g.1).collect();
        // Na monitorze lista ma sie zmiescic bez przewijania, razem z przyciskami pod nia.
        let count = groups.iter().map(|g| g.1.len()).sum::<usize>() as f32;
        let free = h / s - 104.0 - 34.0 * groups.len() as f32 - 62.0;
        let tight = !self.small && free < 41.0 * count + 6.0 * groups.len() as f32;
        let row = if self.small { 45.0 } else { (free / count).clamp(26.0, 41.0) } * s;
        self.listed.clear();
        // Ceny takich elementow, jakie stawia samo klikniecie, w elektrowni z zamowionym reaktorem.
        let model = self.order.map(|n| Plan::preset(ORDERS[n].fuel));
        let sold = |q: Kind| {
            let (n, m) = (self.order?, model.as_ref()?);
            if matches!(q, Kind::Core | Kind::Injection | Kind::Diesel | Kind::Battery | Kind::Accumulator | Kind::Filter) { return Some(crate::order::fresh(q, ORDERS[n].fuel)) }
            let mut p = m.clone();
            let id = p.add(q, [0.0; 2]);
            p.item_mut(id)?.size = m.first(q).map_or(q.size(), |i| i.size);
            Some(crate::order::worth(&p, p.item(id)?)).filter(|v| *v >= 0.5)
        };
        for (name, tools) in groups {
            k.text(28.0 * s, y + 14.0 * s, tr(name), 17.0, Medium, k.l.sub);
            if tools.iter().any(|t| matches!(t, Tool::Place(q) if sold(*q).is_some())) { k.p.right(281.0 * s, y + 14.0 * s, tr("mln zł"), 15.5 * s, Regular, k.l.sub) }
            y += if tight { 22.0 } else { 28.0 } * s;
            for &t in tools {
                // Czajnik buduje sie ze scian, wiec nie ma go na liscie gotowych elementow.
                if t == Tool::Place(Kind::Pool) && self.magic() { continue }
                let r = [14.0 * s, y, 272.0 * s, row - 1.0 * s];
                let on = self.tool == t;
                if on { k.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, ACCENT) } else if k.over(r) { k.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, k.l.edge) }
                let c = if on { INK } else { k.l.text };
                icon(k.p, t, 44.0 * s, y + 0.5 * row, s, c);
                let n = match t { Tool::Place(q) => self.called(q).0, _ => "Rura" };
                let paid = if let Tool::Place(q) = t { sold(q).map(|v| (q, v)) } else { None };
                let cost = paid.map(|p| num(p.1, 0));
                // Dluga nazwa maleje, zamiast wejsc na cene.
                let free = 209.0 * s - cost.as_ref().map_or(0.0, |v| k.p.width(v, 17.0 * s, Medium) + 8.0 * s);
                let px = k.p.fitting(free, tr(n), 19.0 * s, Medium, 1);
                let end = k.p.text(72.0 * s, y + 0.5 * row + 6.5 * s, tr(n), px, Medium, c);
                if let Some((v, (q, sum))) = cost.zip(paid) {
                    self.listed.push((q, end, 281.0 * s - k.p.width(&v, 17.0 * s, Medium), sum));
                    k.p.right(281.0 * s, y + 0.5 * row + 6.5 * s, &v, 17.0 * s, Medium, if on { INK } else { k.l.sub });
                }
                k.mark(r, tr(n));
                if k.over(r) {
                    about = Some((match t { Tool::Place(q) => self.called(q).1, _ => "Łączy przyłącza elementów. Możesz ją zacząć albo skończyć na innej rurze: powstanie tam rozgałęzienie." }, y));
                }
                if k.hit(r) && !self.menu {
                    self.tool = if on { Tool::Select } else { t };
                    self.trace = None;
                    self.chosen = None;
                    self.drawer = None;
                }
                y += row;
            }
            y += 12.0 * s;
        }
        self.page_buttons(k, y);
        y += 56.0 * s;
        let end = y;
        if let Some((t, y)) = about.filter(|_| !self.menu && !self.small) {
            let x = 312.0 * s;
            let tall = k.p.wrap(0.0, -1.0e5, 336.0 * s, tr(t), 17.0 * s, LINE) + 1.0e5 + 20.0 * s;
            k.p.rect(x, y - 6.0 * s, 370.0 * s, tall, 8.0 * s, alpha(INK, 0.96));
            k.p.wrap(x + 18.0 * s, y + 21.0 * s, 336.0 * s, tr(t), 17.0 * s, LINE);
        }
        end
    }

    fn right_edit(&mut self, k: &mut Ink, w: f32, h: f32) -> f32 {
        let s = self.scale;
        let (x, wide) = (w - 344.0 * s, 318.0 * s);
        let mut y = 122.0 * s;
        let l = k.l;
        if self.small {
            k.text(x, y, &titled(&self.plan.name), 21.0, Medium, l.text);
            if k.button([x, y + 14.0 * s, wide, 42.0 * s], tr("Zmień nazwę"), false) { self.naming = true }
            y += 102.0 * s;
        }
        let chosen = self.chosen.and_then(|id| self.plan.item(id).cloned());
        if let Some(i) = chosen {
            let (name, about) = self.called(i.kind);
            k.text(x, y, tr(name), 25.0, Bold, l.text);
            // Rdzen ma najwiecej ustawien, wiec na monitorze jego ogolny opis ustepuje im miejsca.
            y = if i.kind == Kind::Core && i.fuel.clads() && !self.small { y + 30.0 * s } else { k.p.wrap(x, y + 32.0 * s, wide, tr(about), 16.5 * s, l.sub) + 22.0 * s };
            let (mut new, mut size) = (i.clone(), None);
            let role = self.check.gear(i.id).0;
            if i.kind == Kind::Turbopump {
                if let Some(v) = k.slider(1, &mut self.drag, x, y, wide, tr("Wydajność"), &format!("{}%", num(i.power as f64 * 100.0, 0)), (i.power - 0.25) / 1.75) { new.power = ((0.25 + v * 1.75) * 20.0).round() / 20.0 }
                y += 66.0 * s;
            }
            // Statek ma jedno paliwo, a w elektrowni silnik nie mialby czego pchac.
            if i.kind == Kind::Core && i.fuel != Fuel::Rocket && !(self.magic() && self.plan.first(Kind::Pool).is_some()) {
                k.text(x, y, tr("Rodzaj paliwa"), 17.5, Medium, l.sub);
                y += 14.0 * s;
                for (n, f) in Fuel::ALL.into_iter().filter(|&f| f != Fuel::Rocket).chain([Fuel::Magic]).filter(|&f| f != Fuel::Magic || self.plan.first(Kind::Pool).is_none()).enumerate() {
                    let r = [x + (n % 2) as f32 * 162.0 * s, y + (n / 2) as f32 * 52.0 * s, 156.0 * s, 44.0 * s];
                    if k.button(r, tr(f.name()), i.fuel == f) && i.fuel != f { (new.fuel, new.enrich, new.clad, new.blunt) = (f, 0.0, Default::default(), false) }
                }
                y += (((Fuel::ALL.len() + self.plan.first(Kind::Pool).is_none() as usize) / 2) as f32 * 52.0 + 24.0) * s;
                if i.fuel != Fuel::Magic {
                    let normal = i.fuel.spec().feed.normal as f32;
                    let now = if i.enrich > 0.0 { i.enrich } else { normal };
                    let end = (ENRICH.len() - 1) as f32;
                    let at = ENRICH.iter().position(|&e| e >= now - 0.01).unwrap_or(0) as f32 / end;
                    if let Some(v) = k.slider(30, &mut self.drag, x, y, wide, tr("Wzbogacenie paliwa"), &format!("{}%", num(now as f64, if now < 10.0 { 1 } else { 0 })), at) {
                        let e = ENRICH[(v * end).round() as usize];
                        new.enrich = if e == normal { 0.0 } else { e };
                    }
                    y += 54.0 * s;
                    let t = match self.check.spec {
                        Some(q) if q.days() > 1.0 => format!("{} {}.", tr("Przy pełnej mocy wystarczy go na ok."), span(q.days()).trim_end_matches('.')),
                        Some(_) => tr("Tego paliwa nie starczy na pełną moc.").to_string(),
                        None => String::new(),
                    };
                    y = k.p.wrap(x, y, wide, &t, 16.5 * s, l.sub) + 26.0 * s;
                }
                if i.fuel.clads() {
                    k.text(x, y, tr("Koszulki paliwa"), 17.5, Medium, l.sub);
                    y += 14.0 * s;
                    for (n, c) in crate::clad::Clad::ALL.into_iter().enumerate() {
                        if k.button([x + n as f32 * 108.0 * s, y, 102.0 * s, 44.0 * s], tr(c.name()), i.clad == c) { new.clad = c }
                    }
                    y = k.p.wrap(x, y + 70.0 * s, wide, tr(i.clad.about()), 16.5 * s, l.sub) + 26.0 * s;
                }
                if i.fuel == Fuel::Rbmk {
                    k.text(x, y, tr("Końcówki prętów"), 17.5, Medium, l.sub);
                    y += 14.0 * s;
                    for (n, (t, b)) in [("Grafit", false), ("Bez grafitu", true)].into_iter().enumerate() {
                        if k.button([x + n as f32 * 162.0 * s, y, 156.0 * s, 44.0 * s], tr(t), i.blunt == b) { new.blunt = b }
                    }
                    // Poza zleceniem poprawki nic nie kosztuja. Na niskim ekranie nie ma miejsca na oba opisy.
                    let t = if self.priced() {
                        let cure = crate::order::cured(&Item { blunt: true, enrich: 2.4, ..i.clone() });
                        tr("Grafit dodaje mocy na początku SCRAM. Po 1986 roku RBMK dostały nowe pręty (tu {} mln zł) i paliwo 2,4% ({} mln zł).").replacen("{}", &num(cure[1], 0), 1).replacen("{}", &num(cure[2], 0), 1)
                    } else { tr("Grafit pomaga paliwu, gdy pręt jest wyciągnięty, ale na początku SCRAM dodaje mocy.").into() };
                    y = k.p.wrap(x, y + 70.0 * s, wide, &t, 16.5 * s, l.sub) + 26.0 * s;
                }
            }
            if i.kind == Kind::Containment && self.lesson.is_none() {
                let list: Vec<Extra> = Extra::ALL.into_iter().filter(|e| self.check.spec.is_some_and(|q| q.contained && e.fits(&q)) || i.extra.has(*e)).collect();
                if !list.is_empty() {
                    k.text(x, y, tr("Wyposażenie"), 17.5, Medium, l.sub);
                    y += 14.0 * s;
                    let heat = self.plan.heat();
                    for (n, &e) in list.iter().enumerate() {
                        let on = i.extra.has(e);
                        let r = [x + (n % 2) as f32 * 162.0 * s, y + (n / 2) as f32 * 62.0 * s, if n + 1 == list.len() && n % 2 == 0 { wide } else { 156.0 * s }, 54.0 * s];
                        if k.button(r, "", on) { new.extra.flip(e); self.extra = Some(e) }
                        k.mark(r, tr(e.name()));
                        let c = if on { INK } else { l.text };
                        let px = 17.0 * s * ((r[2] - 14.0 * s) / k.p.width(tr(e.name()), 17.0 * s, Medium)).min(1.0);
                        k.p.center(r[0] + r[2] / 2.0, r[1] + 23.0 * s, tr(e.name()), px, Medium, c);
                        k.p.center(r[0] + r[2] / 2.0, r[1] + 43.0 * s, &format!("{} {}", num(e.price(heat), 0), tr("mln zł")), 15.0 * s, Regular, if on { INK } else { l.sub });
                    }
                    y += list.len().div_ceil(2) as f32 * 62.0 * s + 16.0 * s;
                    // Opis tego, co gracz ostatnio dotknal; cztery opisy naraz nie zmiescilyby sie na telefonie.
                    let t = self.extra.filter(|e| list.contains(e)).map_or("Każde chroni przed czym innym i ma inną wadę. Dotknij, żeby dodać i przeczytać.", |e| e.about());
                    y = k.p.wrap(x, y, wide, tr(t), 16.5 * s, l.sub) + 26.0 * s;
                }
            }
            // Pompa wtrysku ma stala moc, dobrana do reaktora, a kupuje sie ja ze zbiornikiem.
            let kit = self.plan.kit(i.id);
            if kit { y = k.p.wrap(x, y, wide, tr("Należy do zbiornika z wodą awaryjną i jest już w jego cenie."), 16.5 * s, l.sub) + 26.0 * s }
            if i.kind == Kind::Pump {
                k.text(x, y, tr("Strona tłoczenia"), 17.5, Medium, l.sub);
                y += 14.0 * s;
                let fwd = self.check.gear(i.id).1 != i.flip;
                if k.button([x, y, 156.0 * s, 44.0 * s], tr("Zwykła"), fwd) && !fwd { new.flip = !new.flip }
                if k.button([x + 162.0 * s, y, 156.0 * s, 44.0 * s], tr("Odwrotna"), !fwd) && fwd { new.flip = !new.flip }
                y += 82.0 * s;
            }
            if i.kind == Kind::Pump && !kit {
                let what = match role {
                    Role::Feed => num(i.power as f64 * self.check.spec.map_or(0.0, |q| q.steam), 0) + " kg/s",
                    Role::Hot | Role::Cold => num(self.check.spec.map_or(0.0, |q| q.coolant) / 1000.0, 1) + " t/s",
                    _ => num(i.power as f64 * 100.0, 0) + "%",
                };
                if let Some(v) = k.slider(1, &mut self.drag, x, y, wide, tr("Wydajność"), &what, (i.power - 0.25) / 1.75) {
                    let v = ((0.25 + v * 1.75) * 20.0).round() / 20.0;
                    new.power = self.lesson.as_ref().and_then(|l| l.step()).map_or(v, |q| q.goal.snug("Wydajność", v as f64) as f32);
                }
                y += 66.0 * s;
                if self.priced() {
                    if let Some(t) = self.check.without(i.id) { y = k.p.wrap(x, y, wide, tr(t), 16.5 * s, l.sub) + 22.0 * s }
                }
            }
            if matches!(i.kind, Kind::Condenser | Kind::Exchanger) {
                k.text(x, y, tr("Zimna woda wchodzi"), 17.5, Medium, l.sub);
                y += 14.0 * s;
                let top = self.check.top;
                let a = k.button([x, y, 156.0 * s, 44.0 * s], tr("Od dołu"), !top) && top;
                let b = k.button([x + 162.0 * s, y, 156.0 * s, 44.0 * s], tr("Od góry"), top) && !top;
                if a || b {
                    self.mark();
                    self.plan.swap_entry(i.id);
                    self.changed();
                }
                let t = if i.kind == Kind::Condenser {
                    "Skraplana para ma wszędzie tę samą temperaturę, dlatego kierunek prawie nic tu nie zmienia."
                } else {
                    "Najlepiej, gdy obie wody płyną naprzeciw siebie. Od góry wymiennik oddaje o jedną czwartą mniej ciepła."
                };
                y = k.p.wrap(x, y + 70.0 * s, wide, tr(t), 16.5 * s, l.sub) + 22.0 * s;
            }
            let price = if self.priced() { crate::order::worth(&self.plan, &i) } else { self.plan.price(&i) };
            if price > 0.0 {
                // W rozbudowie jeden wiersz: ile z tej ceny trzeba dolozyc. Drugi nie zmiescilby sie na niskim ekranie.
                let (name, v) = self.surcharge(i.id).map_or(("Cena", String::new()), |v| ("Dopłata z całej ceny", format!("{} / ", num(v, 0))));
                k.text(x, y, tr(name), 17.5, Medium, l.sub);
                k.p.right(x + wide, y, &format!("{v}{} {}", num(price, 0), tr("mln zł")), 18.5 * s, Bold, l.text);
                y += 34.0 * s;
                if i.kind == Kind::Diesel && self.plan.hull.is_some() {
                    y = k.p.wrap(x, y, wide, tr("Silnik potrzebuje powietrza, więc rusza dopiero tuż pod powierzchnią, gdy maszt wystaje nad wodę. Głębiej prąd dają akumulatory."), 16.5 * s, l.sub) + 24.0 * s;
                }
                if matches!(i.kind, Kind::Diesel | Kind::Battery) && self.plan.hull.is_none() {
                    let high = self.plan.dry(&i);
                    k.p.disc(x + 7.0 * s, y - 6.0 * s, 6.0 * s, if high { GREEN } else { ACCENT });
                    y = k.p.wrap(x + 26.0 * s, y, wide - 26.0 * s, tr(if high { "Stoi wysoko, więc fala go nie dosięgnie. Kosztuje o połowę więcej." } else { "Stoi nisko, więc zaleje go fala. Bezpiecznie jest 7,5 m nad ziemią." }), 16.5 * s, l.sub) + 24.0 * s;
                }
            }
            if !i.kind.fitting() && i.kind != Kind::Wall {
                let u = self.plan.unit;
                for (n, name) in [(0, "Szerokość"), (1, "Wysokość")] {
                    let std = i.kind.size()[n];
                    let (lo, hi) = (if i.kind == Kind::Lid { 20.0 } else { 40.0f32.min(std * 0.5) }, std * 2.2);
                    if let Some(v) = k.slider(10 + n as u32, &mut self.drag, x, y, wide, tr(name), &length(i.size[n] / u), (i.size[n] - lo) / (hi - lo)) {
                        let v = ((lo + v * (hi - lo)) / SNAP).round() * SNAP;
                        let v = self.lesson.as_ref().and_then(|l| l.step()).map_or(v, |q| q.goal.snug(name, (v / u) as f64) as f32 * u);
                        if v != i.size[n] { size = Some((n, v)) }
                    }
                    y += 62.0 * s;
                }
            }
            if new != i || size.is_some() {
                if !matches!(self.drag, Drag::Slider(_)) || !std::mem::replace(&mut self.marked, true) { self.mark() }
                *self.plan.item_mut(i.id).unwrap() = new;
                if let Some((n, v)) = size {
                    // Tak samo: suwak cofniety w tym samym ruchu cofa tez to, co sie przez niego odsunelo.
                    if let Some(p) = self.undo.last().filter(|p| p.item(i.id).is_some() && matches!(self.drag, Drag::Slider(_))).cloned() { self.swap(p); }
                    self.plan.resize(i.id, n, v)
                }
                self.saved = false;
                self.changed();
            }
            if k.button([x, y, wide, 42.0 * s], tr("Usuń"), false) { self.delete() }
            y += 78.0 * s;
        } else if let Some(p) = self.chosen.and_then(|id| self.plan.pipes.iter().find(|p| p.id == id).cloned()) {
            let role = self.check.role(p.id).0;
            let helium = self.plan.pebbles() && matches!(role, Role::HotLeg | Role::ColdLeg);
            let (name, about) = match role {
                Role::HotLeg if helium => ("Gorący hel z reaktora", "Hel ma tu 750 °C. To gaz szlachetny: nie pali się, nie wrze i nie staje się promieniotwórczy."),
                Role::ColdLeg if helium => ("Hel wraca do reaktora", "Hel oddał ciepło w wytwornicy, ma teraz 250 °C i dmuchawa pcha go z powrotem na górę złoża."),
                Role::HotLeg if self.check.spec.is_some_and(|k| k.heavy) => (role_name(role), "Ciężka woda ma tu 310 °C i nie wrze, bo ściska ją 100 barów. Zebrał ją kolektor, do którego dochodzą cienkie rurki z kanałów z paliwem."),
                Role::ColdLeg if self.check.spec.is_some_and(|k| k.heavy) => (role_name(role), "Woda oddała ciepło w wytwornicy. Pompa pcha ją do kolektora, a cienkie rurki rozprowadzają ją do kanałów z paliwem."),
                _ => (role_name(role), role_about(role)),
            };
            k.text(x, y, tr(name), 25.0, Bold, l.text);
            y = k.p.wrap(x, y + 32.0 * s, wide, tr(about), 16.5 * s, l.sub) + 10.0 * s;
            y = k.p.wrap(x, y + 12.0 * s, wide, tr("Przeciągnij rurę, aby poprowadzić ją inaczej."), 16.5 * s, l.sub) + 22.0 * s;
            if k.button([x, y, wide, 42.0 * s], tr("Usuń"), false) { self.delete() }
            y += 78.0 * s;
        }
        // Wlasciwosci zepchnelyby uwagi pod krawedz panelu, a gracz ma widziec, czemu Uruchom jest szare.
        let blocked = !self.check.ready() && self.chosen.is_some();
        if blocked { y = self.obstacles(k, x, y, wide) }
        // Na monitorze pod przeszkodami moze juz nie byc miejsca na reszte.
        let rest = !blocked || self.small || y + 150.0 * s < h - 110.0 * s;
        // --- zlecenie: moc i cena sa zawsze na wierzchu, a lista prob stoi tuz nad Odbiorem ---
        let exams = self.order.map_or(0.0, |n| (ORDERS[n].cases.len() as f32 * orders::EXAM + 30.0) * s);
        if let Some(n) = self.order.filter(|_| rest) {
            let (paid, limit) = self.bill();
            k.text(x, y, tr("Zamówiona moc"), 17.5, Medium, l.sub);
            k.p.right(x + wide, y, &format!("{} MW", num(ORDERS[n].mw, 0)), 18.5 * s, Bold, l.text);
            y += 28.0 * s;
            let (mw, level, why) = self.forecast();
            k.text(x, y, tr("Przewidywany prąd"), 17.5, Medium, l.sub);
            k.p.right(x + wide, y, &mw, 18.5 * s, Bold, if level == Level::Bad { RED } else { l.text });
            if self.twin.is_some() {
                y += 28.0 * s;
                k.text(x, y, tr("Oba bloki razem"), 17.5, Medium, l.sub);
                k.p.right(x + wide, y, &format!("{} MW", num(self.check.output().map_or(0.0, |o| o.mw) + self.rest(), 0)), 18.5 * s, Bold, if level == Level::Bad { RED } else { l.text });
            }
            if let Some(t) = why {
                k.p.disc(x + 7.0 * s, y + 22.0 * s, 6.0 * s, if level == Level::Bad { RED } else { ACCENT });
                y = k.p.wrap(x + 26.0 * s, y + 28.0 * s, wide - 26.0 * s, &t, 17.0 * s, l.text) - 22.0 * s;
            }
            y += 28.0 * s;
            k.text(x, y, tr(self.bill_name()), 17.5, Medium, l.sub);
            k.p.right(x + wide, y, &trials::budget(paid, limit), 18.5 * s, Bold, if paid <= limit { l.text } else { RED });
            y += 18.0 * s;
            if self.chosen.is_none() && self.twin.is_some() {
                if k.button([x, y, wide, 38.0 * s], tr(["Taki sam jak blok 2", "Taki sam jak blok 1"][self.block]), false) && !self.menu { self.copy_block() }
                y += 44.0 * s;
            }
            // Przy zaznaczonym elemencie tylko wtedy, gdy prosi o to lekcja.
            if self.chosen.is_none() || self.point() == "Zacznij od gotowca" {
                if k.button([x, y, wide, 38.0 * s], tr(self.anew()), false) && !self.menu { self.restart(n) }
                y += 38.0 * s;
            }
            if self.chosen.is_none() || self.point() == PRICES { y = self.price_list(k, x, y + 34.0 * s, wide, h - 160.0 * s - exams) }
            y += 34.0 * s;
        }
        // --- sprawdzenie projektu ---
        let rest = rest && (!blocked || self.small || y + 80.0 * s < h - 110.0 * s);
        if rest { k.text(x, y, tr("Sprawdzenie projektu"), 21.0, Bold, l.text); } else { y = h }
        y += 36.0 * s;
        if let Some(q) = self.check.spec.filter(|_| rest) {
            let (v, u) = watts(q.rated);
            k.text(x, y, &format!("{} {v} {u}", tr(if self.magic() { "Moc źródła:" } else { "Moc cieplna rdzenia:" })), 17.5, Regular, l.sub);
            y += 34.0 * s;
        }
        // W zleceniu nad Odbiorem moze zabraknac miejsca: najpierw znika tabela tego, co wystarcza, potem koniec listy uwag.
        let floor = if self.order.is_some() && !self.small { h - 160.0 * s } else if blocked && !self.small { h - 110.0 * s } else { f32::MAX };
        let rows = self.check.room.iter().chain(self.check.ring.iter().flatten()).count() as f32;
        let full = y + (28.0 * rows + 12.0) * s > floor;
        if self.check.room.iter().chain(self.check.ring.iter().flatten()).any(|v| if full { *v < 0.95 } else { (v - 1.0).abs() > 0.05 }) && y + 40.0 * s < floor {
            // Najmniejsza z tych liczb mowi, ile mocy rdzenia zamieni sie w prad.
            k.text(x, y, tr("Ile ciepła rdzenia odbiorą:"), 17.5, Regular, l.sub);
            let ring = self.check.ring.into_iter().flatten().zip([pump_name(Circle::Recirc, &self.check.spec.unwrap_or(crate::plant::PWR)), "Wytwornica pary"]);
            for (v, name) in ring.chain(self.check.room.into_iter().zip([if self.check.slim { "Turbina niskoprężna" } else { "Turbina" }, "Skraplacz", "Pompa chłodząca", "Chłodnia"])) {
                if name == "Chłodnia" && self.plan.first(Kind::Tower).is_none() || full && v >= 0.95 || y + 40.0 * s > floor { continue }
                y += 28.0 * s;
                k.text(x + 26.0 * s, y, tr(name), 17.5, Medium, l.text);
                k.p.right(x + wide, y, &format!("{}%", num(100.0 * v, 0)), 18.5 * s, Bold, if v < 0.95 { ACCENT } else { l.text });
            }
            y += 38.0 * s;
        }
        // Gdy na monitorze brakuje miejsca nad przyciskiem, zostaja same uwagi, bez pochwal.
        let low = h - exams - if self.order.is_some() { 160.0 } else { 110.0 } * s;
        let tight = !self.small && y + if self.order.is_some() { self.wordy(true) + 20.0 } else { self.remarks(false).len() as f32 * 46.0 + 80.0 } * s > low;
        // W zleceniu ustepuja miejsca liscie prob takze te uwagi, ktore powtarzaja tabele powyzej.
        let brief = tight && self.order.is_some() && y + (self.wordy(false) + 20.0) * s > low;
        // Lekcja o pompie najpierw kaze zgadywac, a uwagi pomagaja dopiero w ostatnim zadaniu.
        let quiet = self.lesson.as_ref().is_some_and(|l| l.at + 1 < l.course().steps.len() && l.course().steps.iter().any(|s| matches!(s.goal, Goal::Move(..))));
        // Tak samo stabilizator: jest pytaniem, dopoki lekcja sama nie kaze go powiekszyc.
        let later = self.lesson.as_ref().is_some_and(|l| l.course().steps.iter().skip(l.at + 1).any(|s| matches!(s.goal, Goal::Tune(Kind::Pressurizer, ..))));
        // Przycisk pod uwagami o basenie musi sie zmiescic zawsze.
        let fitted = self.fitted().filter(|_| !blocked || self.small);
        let floor = if fitted.is_some() { floor - 50.0 * s } else { floor };
        for (lev, t) in self.remarks(tight) {
            if later && t.starts_with("Stabilizator za mały") { continue }
            if quiet && t.contains("zassie powietrze") { continue }
            if tight && matches!(lev, Level::Good) || blocked && self.obstacle(&t) { continue }
            if brief && ["Turbina za mała", "Turbina niskoprężna za mała", "Chłodnia za mała", "Skraplacz i chłodnia", "Pompa obiegowa za słaba", "Dmuchawa za słaba", "Wytwornica pary za mała"].iter().any(|p| t.starts_with(p)) { continue }
            let c = match lev { Level::Good => GREEN, Level::Warn => ACCENT, Level::Bad => RED };
            let t = if self.magic() && t == "Brak rdzenia" { "Brak źródła ciepła".into() } else { t };
            if floor < f32::MAX && k.p.wrap(0.0, -1.0e5, wide - 26.0 * s, tr(&t), 17.5 * s, l.text) + 1.0e5 + y - 17.5 * s > floor { continue }
            k.p.disc(x + 7.0 * s, y - 6.0 * s, 6.0 * s, c);
            y = k.p.wrap(x + 26.0 * s, y, wide - 26.0 * s, tr(&t), 17.5 * s, l.text) + 9.0 * s;
        }
        if let Some(p) = fitted {
            if k.button([x, y - 10.0 * s, wide, 40.0 * s], tr(refuel::FIT), false) && !self.menu { self.refit_pool(p) }
            y += 50.0 * s;
        }
        let ready = self.check.ready();
        if ready && self.lesson.as_ref().is_none_or(|l| l.course().guards()) && self.plan.bench.is_none() && self.check.spec.is_some_and(|q| !q.open && !q.magic && !q.ship && q.engine.is_none()) {
            y += 20.0 * s;
            let (paid, limit) = self.bill();
            let ordered = self.order.is_some();
            if !ordered {
                k.text(x, y, tr("Zabezpieczenia"), 17.5, Medium, l.sub);
                k.p.right(x + wide, y, &trials::budget(paid, limit), 18.5 * s, Bold, if paid <= limit { l.text } else { RED });
            }
            // Odbior stoi tuz nad Uruchom, zeby uwagi go nie zepchnely.
            let mut at = if ordered && !self.small { h - 154.0 * s } else { y + 14.0 * s };
            if let Some(n) = self.order {
                if self.small {
                    y = self.exam_list(k, x, y, n);
                    at = y + 18.0 * s;
                } else if y < at - exams {
                    self.exam_list(k, x, at - exams + 10.0 * s, n);
                }
            }
            if k.button([x, at, wide, 44.0 * s], tr(if self.order.is_some() { "Odbiór" } else { "Próby awarii" }), self.trials.is_some()) && !self.menu { self.try_out() }
            y += 78.0 * s;
        }
        let r = [x, h - 100.0 * s, wide, 64.0 * s];
        k.p.rect(r[0], r[1], r[2], r[3], 8.0 * s, if ready { ACCENT } else { l.edge });
        k.p.center(x + wide / 2.0, r[1] + 41.0 * s, tr("Uruchom"), 25.0 * s, Bold, if ready { INK } else { l.sub });
        k.mark(r, tr("Uruchom"));
        if k.hit(r) && !self.menu { self.start() }
        y
    }

    // ---------------------------------------------------------------- maly ekran

    /// Uklad na telefon: rysunek na calym ekranie, panele wysuwane z bokow, przyciski w paskach.
    fn pocket(&mut self, k: &mut Ink, w: f32, h: f32) {
        let s = self.scale;
        let l = k.l;
        let (top, low) = self.bars();
        let on = self.run.is_some();
        let bench = self.rig().is_some();
        let (hall, menu) = (self.in_hall(), self.menu);
        if hall && !self.menu { self.hall_pocket(k, w, h) } else if bench && !self.menu { self.bench_pocket(k, w, h) } else if on && !self.menu && !self.rules {
            self.core_map(k, h);
            self.latest(k, h);
            if self.drawer.is_none() && !self.keeper { self.rescue(k, w, h) }
            self.keeper_card(k, w, h);
            // Na lezacym telefonie karta lekcji siega az tutaj, a mowi to samo.
            if self.lesson.is_none() || self.upright { self.mission(k, w, h) }
            self.demand(k, w, h);
            self.verdict(k, w, h);
            self.quest(k, w, h);
            self.grade_card(k, w, h);
        }
        if !self.menu && !self.rules { self.trial_panel(k, w, h) }
        if self.drawer.is_none() && !self.menu && !self.rules { self.card(k, w, h) }
        if self.rules && !self.menu {
            let area = self.aside(w, h);
            k.p.rect(0.0, top, w, h - top - low, 0.0, INK);
            self.rules_page(k, area);
            self.card(k, w, h);
        }
        if !self.menu && !self.rules { self.why_strip(k, w, h) }
        // Podswietlona kontrolka moze byc w zamknietej szufladzie: wtedy swieci jej przycisk.
        let mut inner = [None; 2];
        for side in [Side::Left, Side::Right] {
            if self.menu || self.rules || bench || hall { break }
            let open = self.drawer == Some(side);
            // Nastawnia 3D naciska te same przyciski, wiec zamknieta szuflada tez ma je znac.
            let far = side == Side::Left && self.run.is_some() && (k.i.reach.waits() || self.deep_wanted());
            if open || far || !k.point.is_empty() { inner[side as usize] = self.slide(k, side, w, h) }
        }
        if menu && self.menu {
            k.p.rect(0.0, 0.0, w, h, 0.0, alpha(INK, 0.96));
            let area = [0.0, top, w, h - top - self.tray];
            self.pull(k, 2, area, area[3]);
            let off = [0.0, (top - 130.0 * s - self.scroll[2]).round()];
            k.shifted(area, off, true, false, |k| self.projects(k, w));
        }
        k.p.rect(0.0, 0.0, w, top, 0.0, l.panel);
        // --- pasek gorny ---
        let (y, tall) = (15.0 * s, 42.0 * s);
        if k.button([10.0 * s, y, 104.0 * s, tall], tr("Projekty"), self.menu) {
            self.menu = !self.menu;
            self.over = self.menu;
            self.drawer = None;
        }
        let (x, half) = (122.0 * s, if self.full.is_some() { 84.0 } else { 96.0 } * s);
        k.p.rect(x, y, 2.0 * half, tall, tall / 2.0, l.deep);
        k.p.rect(if on { x + half } else { x }, y, half, tall, tall / 2.0, ACCENT);
        k.p.center(x + half / 2.0, y + 28.0 * s, tr("Projekt"), 19.0 * s, Bold, if on { l.text } else { INK });
        k.p.center(x + 1.5 * half, y + 28.0 * s, tr("Praca"), 19.0 * s, Bold, if on { INK } else { l.text });
        if on { k.mark([x, y, half, tall], tr("Projekt")) }
        if k.hit([x, y, half, tall]) && on && self.forsake() {
            self.run = None;
            self.breaking = false;
            self.fit = true;
            self.drawer = None;
        } else if k.hit([x + half, y, half, tall]) && !on && !self.menu {
            self.start();
        }
        let w0 = w;
        let side = if self.full.is_some() { 48.0 * s } else { 0.0 };
        if self.full.is_some() { self.full_button(k, [w - 104.0 * s, y, 42.0 * s, tall]) }
        if k.button([w - 58.0 * s, y, 48.0 * s, tall], if english() { "PL" } else { "EN" }, false) { self.other_tongue() }
        if let Some(r) = &mut self.run {
            let t = if r.shift.is_some() { crate::shift::Shift::clock(r.plant.time) } else { clock(r.plant.time) };
            let end = w - 68.0 * s - side - k.p.width(&t, 19.0 * s, Bold);
            k.text(end, y + 28.0 * s, &t, 19.0, Bold, l.text);
            // Drugi rzad, a gdy telefon lezy, dalszy ciag pierwszego.
            let (mut x, y) = if self.upright { (10.0 * s, y + 52.0 * s) } else { (330.0 * s, y) };
            let gap = 6.0 * s;
            let room = if self.upright { w - 20.0 * s } else { end - 12.0 * s - x };
            let unit = (room.min(500.0 * s) - 6.0 * gap) / 482.0;
            let mut next = |k: &mut Ink, wide: f32, t: &str, on: bool| {
                let hit = k.button([x, y, wide * unit, tall], t, on);
                x += wide * unit + gap;
                hit
            };
            if next(k, 76.0, tr("Pauza"), r.paused) { r.paused = !r.paused }
            for (t, v) in [("1×", 1.0), ("10×", 10.0), ("60×", 60.0), ("600×", 600.0)] {
                if next(k, 56.0, t, !r.paused && r.speed == v) {
                    r.tempo(v);
                }
            }
            if !r.plant.spec.magic && !bench && !hall && next(k, 76.0, tr(if r.plant.spec.engine.is_some() { "Bębny" } else { "Rdzeń" }), self.map) { self.map = !self.map }
            // Bez WebGPU nie ma czego przelaczac.
            if !self.flat && !bench && !hall && !self.deep() && next(k, 106.0, tr("Realistyczny"), self.real) { self.show(!self.real) }
        } else {
            let end = w0 - 66.0 * s - side - 80.0 * s;
            if k.button([end, y, 80.0 * s, tall], tr("Zapisz"), false) { self.save() }
            // Prad, cena i odbior zlecenia sa zawsze na wierzchu.
            if let Some(n) = self.order.filter(|_| !self.menu) {
                let r = if self.upright { [10.0 * s, y + 52.0 * s, w0 - 20.0 * s, tall] } else { [330.0 * s, y, end - 344.0 * s, tall] };
                self.order_bar(k, r, n);
            }
        }
        if self.menu { return }
        self.tabs(k, [0.0, top - self.strip(), w, self.strip()]);
        // --- pasek dolny ---
        let y = h - low;
        k.p.rect(0.0, y, w, low, 0.0, l.panel);
        let (y, tall, gap) = (y + 10.0 * s, 52.0 * s, 8.0 * s);
        // Widok 3D ma wlasne miejsce na koncu paska.
        let side = if hall { 0.0 } else { self.view_slot() };
        let free = if side > 0.0 { w - side - gap } else { w };
        self.view_slot_button(k, [free - 10.0 * s + gap, y, side, tall]);
        let each = |n: f32, of: f32| {
            let one = (free - 20.0 * s - (of - 1.0) * gap) / of;
            [10.0 * s + n * (one + gap), y, one, tall]
        };
        if hall { return self.hall_bar(k, [each(0.0, 2.0), each(1.0, 2.0)]) }
        if bench {
            if k.button(each(1.0, 3.0), tr("Od nowa"), false) { self.again() }
            return;
        }
        // Przycisk w gornym pasku mogl przed chwila zatrzymac albo uruchomic elektrownie.
        let on = self.run.is_some();
        // W projekcie dlugi podpis dostaje wiecej miejsca niz krotki.
        let need = if on { vec![0.0; 3] } else { ["Elementy", "Cofnij", "Usuń", "Właściwości", "Uruchom"].map(|t| k.p.width(tr(t), 19.0 * s, Medium)).to_vec() };
        let spare = (free - 20.0 * s - (need.len() - 1) as f32 * gap - need.iter().sum::<f32>()) / need.len() as f32;
        let cell = |n: usize| [10.0 * s + need[..n].iter().sum::<f32>() + n as f32 * (spare + gap), y, need[n] + spare, tall];
        let (a, b) = (cell(0), cell(if on { 2 } else { 3 }));
        let names = if on { ["Sterowanie", "Pomiary"] } else { ["Elementy", if self.chosen.is_some() { "Właściwości" } else { "Sprawdź" }] };
        for (n, (r, side)) in [(a, Side::Left), (b, Side::Right)].into_iter().enumerate() {
            let open = self.drawer == Some(side);
            if k.button(r, tr(names[n]), open) {
                self.drawer = (!open).then_some(side);
                self.rules = false;
                self.led = "";
            }
            if let Some(q) = inner[n] {
                // SCRAM, Usun, Odbior i Uruchom sa i w panelu, i w pasku: wystarczy podswietlic ten w pasku.
                let near = matches!(k.point, "SCRAM" | "Skasuj SCRAM" | "Włącz źródło" | "Usuń" | "Odbiór" | "Uruchom");
                if open { k.spot = Some(q) } else if k.spot.is_none() && !near { k.pulse(r) }
            }
            // Strona programu zaslania szuflady.
            if self.rules && side == Side::Left && k.spot.is_none() && !k.point.is_empty() && self.lesson.is_some() { k.pulse(r) }
            // Dalszy ciag lekcji jest na karcie pod otwarta szuflada.
            if open && k.point == "Dalej" { k.pulse(r) }
        }
        if let Some(r) = &mut self.run {
            scram(k, &mut r.plant, cell(1));
        } else {
            if k.button(cell(1), tr("Cofnij"), false) { self.back() }
            if k.button(cell(2), tr("Usuń"), false) { self.delete() }
            let r = cell(4);
            let ready = self.check.ready();
            if k.button(r, tr("Uruchom"), ready) { self.start() }
        }
    }

    /// Przewijanie palcem albo kolkiem tresci, z ktorej widac tyle, ile mowi `view`.
    fn pull(&mut self, k: &Ink, n: usize, area: R, view: f32) {
        let y = k.i.mouse[1];
        if self.grip.is_none() && k.i.pressed && k.i.touch && k.over(area) { self.grip = Some((n, y)) }
        if !k.i.left { self.grip = None }
        if let Some((_, a)) = self.grip.filter(|g| g.0 == n && !matches!(self.drag, Drag::Slider(_))) {
            self.scroll[n] += a - y;
            self.grip = Some((n, y));
        }
        if k.over(area) { self.scroll[n] -= k.i.wheel * 60.0 * self.scale }
        self.scroll[n] = self.scroll[n].min(self.tall[n] - view).max(0.0);
    }

    /// Szuflada z panelem znanym z duzego ekranu. Zwraca miejsce podswietlonej kontrolki.
    fn slide(&mut self, k: &mut Ink, side: Side, w: f32, h: f32) -> Option<R> {
        let s = self.scale;
        let n = side as usize;
        let open = self.drawer == Some(side);
        let (top, low) = self.bars();
        let wide = if side == Side::Left { 300.0 } else { 370.0 } * s;
        let area = [if side == Side::Left { 0.0 } else { w - wide }, top, wide, h - top - low - self.tray];
        // Otwarta przyciskiem ekipy: to samo dotkniecie jej nie zamyka.
        let called = open && std::mem::take(&mut self.summoned);
        if open {
            if !called && k.i.click() && !k.over(area) && k.i.mouse[1] > top && k.i.mouse[1] < h - low { self.drawer = None }
            self.pull(k, n, area, area[3]);
            k.p.rect(area[0], area[1], area[2], area[3], 0.0, k.l.panel);
        }
        // Tresc zaczyna sie tam, gdzie na duzym ekranie, czyli pod paskiem o wysokosci 72.
        let full = self.tall[n].max(area[3]) + 72.0 * s;
        let off = [area[0], (top - 72.0 * s - self.scroll[n]).round()];
        let held = matches!(self.drag, Drag::Slider(_));
        let work = self.run.is_some();
        let (end, spot) = k.shifted(area, off, open, held, |k| match (side, work) {
            (Side::Left, false) => self.left_edit(k, h),
            (Side::Left, true) => self.left_run(k, full),
            (Side::Right, false) => self.right_edit(k, wide, full),
            (Side::Right, true) => self.right_run(k, wide, full),
        });
        let foot = if side == Side::Left && !work || side == Side::Right && work { 20.0 } else { 100.0 };
        self.tall[n] = end - 72.0 * s + foot * s;
        // Dopiero teraz wiadomo, gdzie jest lista miejsc: zamknieta szuflada nie jest ukladana.
        if called { self.scroll[n] = self.crews.min(self.tall[n] - area[3]).max(0.0) }
        // Zaraz po otwarciu wysokosc tresci jest jeszcze z zamknietej szuflady, a przyciski na dole leza wedlug niej.
        let steady = (self.tall[n].max(area[3]) + 72.0 * s - full).abs() < 1.0;
        if open && steady && self.led != k.point {
            self.led = k.point;
            if let Some(r) = spot.filter(|r| r[1] < area[1] || r[1] + r[3] > area[1] + area[3]) {
                self.scroll[n] += r[1] + r[3] / 2.0 - area[1] - area[3] / 2.0;
                return None;
            }
        }
        // Kontrolka przewinieta poza szuflade jest niewidoczna.
        spot.filter(|r| !open || r[1] + r[3] / 2.0 > area[1] && r[1] + r[3] / 2.0 < area[1] + area[3])
    }

    /// Co sie dzieje w pracujacej elektrowni, a po naprawie i w rozruchu takze co teraz zrobic. W lekcji prowadzi karta.
    fn happening(&self) -> String {
        let Some(r) = &self.run else { return String::new() };
        let led = self.lesson.is_some() || r.shift.as_ref().is_some_and(|d| d.excused());
        App::why_dark(r.shift.as_ref(), &r.plant).map(|t| tr(t).into()).or_else(|| onward::onward(&r.plant).filter(|_| !led)).unwrap_or_else(|| tr(story(&r.plant)).into())
    }
    /// Co zrobic w czasie awarii. Lekcja, dyzur i Fukushima maja wlasne zadania.
    fn lifeline(&self) -> Option<&'static str> {
        let r = self.run.as_ref().filter(|r| self.lesson.is_none() && r.shift.is_none() && r.exam.is_none() && !r.fuku)?;
        crate::remedy::remedy(&r.plant).map(|t| t.1)
    }
    /// Na telefonie pomiary sa schowane, wiec rada lezy na rysunku, nad ostatnim zdarzeniem.
    fn rescue(&self, k: &mut Ink, w: f32, h: f32) {
        if self.map || self.stunned() { return }
        let Some(t) = self.lifeline() else { return };
        let s = self.scale;
        // Komunikat stoi w tym samym miejscu i zaraz zniknie.
        if !self.upright && self.message.is_some() { return }
        let wide = if self.column > 0.0 { self.column - 20.0 * s } else { w - 20.0 * s }.min(430.0 * s);
        // Najpierw poza ekranem, zeby poznac wysokosc.
        let tall = k.p.wrap(0.0, -1.0e5, wide - 24.0 * s, tr(t), 16.5 * s, LINE) + 1.0e5 + 34.0 * s;
        // Na lezacym telefonie z lewej sa mierniki dawki i zbiornik wtrysku, wiec rada lezy przy prawej krawedzi.
        let x = if self.upright { 10.0 * s } else { w - wide - 10.0 * s };
        // W widoku 3D w prawym dolnym rogu stoi przycisk „Widok”.
        let y = h - self.bars().1 - if self.deep() { 92.0 } else { 42.0 } * s - tall;
        k.p.rect(x, y, wide, tall, 9.0 * s, alpha(INK, 0.94));
        k.p.frame(x, y, wide, tall, 9.0 * s, 1.5 * s, alpha(GREEN, 0.7));
        k.text(x + 12.0 * s, y + 24.0 * s, tr("Co zrobić"), 17.0, Bold, GREEN);
        k.p.wrap(x + 12.0 * s, y + 47.0 * s, wide - 24.0 * s, tr(t), 16.5 * s, LINE);
    }
    /// Ostatnie zdarzenie, zamiast calej osi czasu.
    fn latest(&self, k: &mut Ink, h: f32) {
        let s = self.scale;
        let Some((t, name)) = self.run.as_ref().filter(|r| r.steps.is_none() && r.shift.is_none() && r.exam.is_none()).and_then(|r| r.plant.events.last().copied()) else { return };
        let y = h - self.bars().1 - 16.0 * s;
        let x = k.text(16.0 * s, y, &clock(t), 17.0, Bold, ACCENT);
        k.text(x + 10.0 * s, y, tr(name), 17.0, Regular, LINE);
    }

    /// Przycisk pelnego ekranu: cztery narozniki, na zewnatrz albo do srodka.
    fn full_button(&mut self, k: &mut Ink, r: R) {
        let s = self.scale;
        let on = self.full == Some(true);
        if k.button(r, "", false) { self.fill = true }
        let c = [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0];
        let (far, len) = (9.0 * s, 6.0 * s);
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let (q, d) = if on { ([c[0] + a * (far - len), c[1] + b * (far - len)], len) } else { ([c[0] + a * far, c[1] + b * far], -len) };
            k.p.line(q, [q[0] + a * d, q[1]], 2.5 * s, k.l.text);
            k.p.line(q, [q[0], q[1] + b * d], 2.5 * s, k.l.text);
        }
    }

    fn top_run(&mut self, k: &mut Ink, w: f32) {
        let s = self.scale;
        let Some(r) = &mut self.run else { return };
        let mut x = w - 104.0 * s;
        // Na dyzurze liczy sie godzina, ta sama co na wykresie.
        let t = if r.shift.is_some() { crate::shift::Shift::clock(r.plant.time) } else { clock(r.plant.time) };
        k.p.right(x, 44.0 * s, &t, 21.0 * s, Bold, k.l.text);
        x -= 100.0 * s;
        for (n, v) in [(3, 600.0), (2, 60.0), (1, 10.0), (0, 1.0)] {
            x -= 62.0 * s;
            if k.button([x, 17.0 * s, 56.0 * s, 38.0 * s], ["1×", "10×", "60×", "600×"][n], !r.paused && r.speed == v) {
                r.tempo(v);
            }
        }
        x -= 92.0 * s;
        if k.button([x, 17.0 * s, 86.0 * s, 38.0 * s], tr("Pauza"), r.paused) { r.paused = !r.paused }
        if r.bench.is_some() || r.hall.as_ref().is_some_and(|h| h.inside) { return }
        x -= 100.0 * s;
        let core = !r.plant.spec.magic;
        let space = r.plant.spec.engine.is_some();
        if core && k.button([x, 17.0 * s, 92.0 * s, 38.0 * s], tr(if space { "Bębny" } else { "Rdzeń" }), self.map) { self.map = !self.map }
        if !space { x -= 130.0 * s }
        // W kosmosie progi i program elektrowni nie maja czego pilnowac.
        let auto = !space && k.button([x, 17.0 * s, 122.0 * s, 38.0 * s], tr("Automatyka"), self.rules);
        // Dwa widoki tej samej elektrowni.
        x -= 290.0 * s;
        let flat = !self.deep();
        if flat && k.button([x, 17.0 * s, 124.0 * s, 38.0 * s], tr("Schemat"), !self.real) { self.real = false }
        if flat && k.button([x + 130.0 * s, 17.0 * s, 144.0 * s, 38.0 * s], tr("Realistyczny"), self.real) { self.show(true) }
        if auto { self.automation(!self.rules) }
    }

    /// Czy na ekranie leci statek: ma wlasne panele i nie ma ani sieci, ani hali paliwa, ani miasta.
    fn flying(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.plant.spec.engine.is_some())
    }

    fn left_run(&mut self, k: &mut Ink, h: f32) -> f32 {
        if self.flying() { return self.rocket_left(k, h) }
        let s = self.scale;
        let relief = self.check.relief;
        let (injection, shut) = (self.check.injection, self.check.shut);
        // Suwak doskakuje do liczby, o ktora prosi lekcja.
        let step = self.lesson.as_ref().and_then(|l| l.step());
        let snug = |name: &str, v: f64| step.map_or(v, |q| q.goal.snug(name, v));
        let asks = |name: &str| step.is_some_and(|q| q.goal.asks(name));
        // Przycisk z lekcji o Czarnobylu zostaje, odkad byl pierwszy raz potrzebny.
        let blunt = self.lesson.as_ref().is_some_and(|l| l.course().steps.iter().take(l.at + 1).any(|q| q.goal.asks("Bez grafitu")));
        let bare = self.lesson.as_ref().is_some_and(|l| l.course().uses("Automat"));
        let Some(r) = &mut self.run else { return 0.0 };
        let open = r.plant.spec.open;
        let bypass = self.check.bypass;
        let mut hover = None;
        let (mut night, mut tmi, mut fuku, mut alone) = (false, false, false, false);
        let (mut dull, mut seize, mut flowed) = (false, false, false);
        let rescue = r.fuku;
        let crisis = r.shift.as_ref().is_some_and(|d| d.raging().is_some());
        let own = if self.twin.as_ref().is_some_and(|t| t.run.is_some()) { ["Blok 1: moc zadana", "Blok 2: moc zadana"][self.block] } else { "Moc zadana" };
        // W trudnej awarii ekipe wysyla sie z tablicy pod rysunkiem, a tu zostaja zawory, wozy i obejscie.
        let hard = r.shift.as_ref().and_then(|d| d.raging()).is_some_and(|c| !c.jobs.is_empty());
        // W probie awaria juz jest i nic jej nie cofnie, wiec zostaje samo sterowanie i ratunek, jak w trudnej awarii na dyzurze.
        let exam = r.exam.as_ref().map(|e| e.case);
        let (crisis, hard) = (crisis || exam.is_some(), hard || exam.is_some());
        let mut shift = r.shift.take();
        let duty = shift.is_some() || exam.is_some();
        let quiet = shift.as_ref().is_some_and(|d| d.quiet());
        // Pompa i miejsce dla ekipy nazywaja sie tak samo: lekcja podswietla ekipe tylko w zadaniu.
        let send = duty && step.is_some_and(|q| q.quiz());
        let p = &mut r.plant;
        let mut y = 104.0 * s;
        k.text(28.0 * s, y + 10.0 * s, tr("Sterowanie"), 17.0, Medium, k.l.sub);
        y += 24.0 * s;
        let at = std::cell::Cell::new(y);
        let sw = |k: &mut Ink, name: &str, state: String, on: bool| {
            let hit = k.switch([14.0 * s, at.get(), 272.0 * s, 56.0 * s], tr(name), &state, on);
            at.set(at.get() + 62.0 * s);
            hit
        };
        let magic = p.spec.magic;
        // Zalany reaktor okretu: nie ma juz czym sterowac.
        let gone = p.holed > 0.0;
        if gone {
            sw(k, "Automat", tr("nie działa").into(), false);
        } else if !magic && sw(k, "Automat", tr(if p.auto { "pilnuje mocy" } else { "wyłączony, sterujesz sam" }).into(), p.auto) {
            p.auto = !p.auto;
            // Lekcja, ktora sama kaze wylaczyc automat, pokazuje, co sie dzieje bez zadnej ochrony.
            p.guard = !p.auto && !bare;
        }
        if !magic && !gone && !p.auto && !bare && sw(k, "Zabezpieczenia", tr(if p.guard { "same zrobią SCRAM" } else { "nie zrobią SCRAM" }).into(), p.guard) { p.guard = !p.guard }
        // Tyle przelacznikow, ile pomp na rysunku, i te same numery.
        for n in 0..p.pumps.len() {
            let (x, on) = (p.pumps[n], p.running(n));
            let all: f64 = (0..p.pumps.len()).filter(|&j| p.pumps[j].of == x.of && p.running(j)).map(|j| p.pumps[j].power).sum();
            let part = |v: f64| format!("{}%", num(100.0 * v * x.power / all.max(0.01), 0));
            let t = match x.of {
                _ if x.power < 0.0 => tr("tłoczy w złą stronę").into(),
                _ if x.dead || x.of == Circle::Feed && p.backup.dead[1] => tr(if p.backup.mute && !x.dead { "nie tłoczy" } else { "zepsuta" }).into(),
                _ if !on => tr("stoi").into(),
                Circle::Cool if !p.cooling_ok => tr("rura pęknięta").into(),
                Circle::Cool | Circle::Basin if p.gasping(n) > 0.05 => tr(gulp(Some(x.of))).into(),
                Circle::Feed if p.gasping(n) > 0.05 => format!("{}, {}", tr(gulp(Some(x.of))), part(p.feed / p.spec.steam.max(0.01))),
                Circle::Recirc if p.gasping(n) > 0.05 => format!("{}, {}", tr(gulp(Some(x.of))), part(p.ring())),
                Circle::Feed => part(p.feed / p.spec.steam.max(0.01)),
                Circle::Recirc => part(p.recirc) + if x.inside { tr(if self.plan.item(x.id).is_some_and(|i| i.drum) { ", obok reaktora" } else { ", wbudowana w reaktor" }) } else { "" },
                Circle::Cool | Circle::Basin => tr("pracuje").into(),
            };
            let r = [14.0 * s, at.get(), 272.0 * s, 56.0 * s];
            let hit = sw(k, &format!("P{}  {}", x.number, tr(pump_name(x.of, &p.spec))), t, on);
            // W naglej awarii ekipa jedzie tylko do diesla albo do wtrysku, wiec nic sie nie myli.
            if !send || crisis { k.mark(r, tr(pump_name(x.of, &p.spec))) }
            if k.over(r) { hover = Some(x.id) }
            if hit {
                seize |= p.pilot.as_ref().is_some_and(|q| q.spins(x.of));
                p.press(n);
            }
        }
        if !open && sw(k, "Turbina", tr(if p.grid { "kręci się" } else if p.alone.is_some() { "zasila tylko ten blok" } else if p.turbine_on { "nabiera obrotów" } else { "odcięta" }).into(), p.turbine_on) {
            if p.turbine_on { p.stop_turbine("Turbina odcięta ręcznie") } else { p.roll() }
        }
        if !open && p.generator {
            let ship = p.spec.ship;
            let t = if p.grid { tr(if ship { "połączony z turbiną" } else { "połączona" }).to_string() } else { format!("{} {}%", tr(if ship { "odłączony, turbina" } else { "odłączona, obroty" }), num(p.speed * 100.0, 0)) };
            if sw(k, if ship { "Wał śruby" } else { "Sieć" }, t, p.grid) {
                if p.grid { p.stop_turbine(if ship { "Wał odłączony: turbiny odcięte" } else { "Odłączono od sieci: turbina odcięta" }) } else { p.sync() }
            }
        }
        if bypass {
            let t = tr(if p.severed() { "odcięte zaworem" } else if p.bypass_stuck { "zablokowane" } else if p.bypass_auto { "automat" } else { "sterujesz sam" });
            let t = format!("{t}, {} {}%", tr("otwarte"), num(p.bypass_shown() * 100.0, 0));
            if sw(k, "Obejście turbiny", t, p.bypass_auto) {
                p.bypass_auto = !p.bypass_auto;
                p.bypass_set = p.bypass_shown();
            }
        }
        // Bez glownego automatu bor i tak stoi: przelacznik nic by nie robil, a miejsce zajmuja zabezpieczenia.
        if p.spec.primary.is_some_and(|l| l.boron > 0.0) && (p.auto || bare || asks("Automat boru")) {
            let e = p.boron_set - p.boron;
            let t = if !p.boron_auto || !p.auto { "wyłączony, sterujesz sam" } else if e > 3.0 { "dodaje bor" } else if e < -3.0 { "rozcieńcza bor" } else { "trzyma stężenie" };
            if sw(k, "Automat boru", tr(t).into(), p.boron_auto && p.auto) {
                p.boron_auto = !p.boron_auto || !p.auto;
                seize |= p.pilot.as_ref().is_some_and(|q| q.holds(crate::pilot::ACID));
            }
        }
        if relief && sw(k, "Zawór bezpieczeństwa", tr(if !p.relief_ok { "zablokowany" } else if p.stuck && p.relief > 0.02 && p.primary.p < 152.0 { "lampka mówi: zamknięty" } else if p.relief > 0.02 { "otwarty" } else { "zamknięty, gotowy" }).into(), p.relief_ok) {
            p.relief_ok = !p.relief_ok;
        }
        // Stan pompy, a za nim, ile wody zostalo w jej zbiorniku.
        let look = |p: &Plant, n: usize| {
            let (t, l) = (tr(p.outlook(n)), &p.backup.lines[n]);
            if l.wet() || !l.on { format!("{t}, {} {}%", tr("woda"), num(100.0 * l.left, 0)) } else { t.to_string() }
        };
        if injection && sw(k, "Wtrysk awaryjny", if exam == Some(crate::trial::Case::Pumps) { tr("zepsuty").into() } else { look(p, 0) }, p.injection_ok) { p.injection_ok = !p.injection_ok }
        if p.backup.spare && sw(k, "Drugi wtrysk", look(p, 1), p.backup.spare_ok) { p.backup.spare_ok = !p.backup.spare_ok }
        // W lekcjach okret plynie w gore sam, o czym mowia ich teksty.
        if p.spec.ship && !gone && self.lesson.is_none() {
            let way = if p.rise && !p.airy() { "płynie w górę" } else if p.rise { "maszt nad wodą" } else if p.depth < crate::plant::DEPTH[0] { "schodzi głębiej" } else { "płynie głęboko" };
            if sw(k, "Wynurzenie", format!("{}, {} m", tr(way), num(p.depth, 0)), p.rise) { p.rise = !p.rise }
        }
        // Zabezpieczenia: male kafelki po dwa w rzedzie.
        let count = [Source::Diesel, Source::Battery, Source::Tank, Source::Filter].iter().filter(|&&k| !magic && p.backup.has(k)).count();
        // Misa pod reaktorem nic nie robi, dopoki nie wpadnie do niej stop, a wtedy widac ja na rysunku.
        let kit: Vec<Extra> = [Extra::Spray, Extra::Plates, Extra::Roof].into_iter().filter(|&e| p.kitted(e)).collect();
        let count = count + kit.len();
        let mut n = 0;
        for (kind, name) in [(Source::Diesel, "Diesle"), (Source::Battery, "Akumulatory"), (Source::Tank, "Azot"), (Source::Filter, "Filtr")] {
            if magic || !p.backup.has(kind) { continue }
            let on = p.backup.on[kind as usize];
            let ready = p.backup.ready(kind) && (kind != Source::Diesel || p.airy());
            let state = match kind {
                _ if !on => tr("wyłączone").to_string(),
                Source::Diesel => tr(if !p.airy() && !p.backup.flooded { "brak powietrza" } else if !ready { if p.backup.flooded { "zalane" } else if p.backup.mute { "nie dają prądu" } else { "zepsute" } } else if p.lost && p.ac() { "pracują" } else { "gotowe" }).into(),
                Source::Battery => format!("{} {}", num(p.backup.hours(), 1), tr("godz.")),
                Source::Tank => format!("{} {}%", tr("woda"), num(p.backup.left(kind) * 100.0, 0)),
                Source::Filter => tr(if p.hatch { "pracuje" } else { "gotowy" }).into(),
            };
            let r = [(14.0 + 138.0 * (n % 2) as f32) * s, at.get() + (n / 2) as f32 * 58.0 * s, if n + 1 == count && n % 2 == 0 { 272.0 } else { 134.0 } * s, 52.0 * s];
            // Gleboko pod woda diesel czeka, ale nie jest zepsuty.
            let c = if !on || !p.lost && !p.airy() && kind == Source::Diesel { k.l.edge } else if ready { GREEN } else { RED };
            k.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, if k.over(r) { k.l.edge } else { k.l.deep });
            k.p.frame(r[0], r[1], r[2], r[3], 7.0 * s, 1.5 * s, k.l.edge);
            k.p.disc(r[0] + r[2] - 14.0 * s, r[1] + 37.0 * s, 5.0 * s, c);
            k.text(r[0] + 12.0 * s, r[1] + 22.0 * s, tr(name), 17.0, Medium, k.l.text);
            k.text(r[0] + 12.0 * s, r[1] + 42.0 * s, &state, 15.0, Regular, k.l.sub);
            k.mark(r, tr(name));
            // Bez zaworu na rurze azotu nie da sie zatrzymac.
            if k.hit(r) && (kind != Source::Tank || shut) { p.backup.on[kind as usize] = !on }
            n += 1;
        }
        for e in kit {
            let h = &p.shelter;
            let (name, state, c) = match e {
                Extra::Spray => { let t = p.shower(); ("Natrysk", tr(t).to_string(), match t { "wyłączony" => k.l.edge, "pada" | "gotowy" => GREEN, _ => RED }) }
                Extra::Plates => ("Płytki", if h.pace > 1.0 { format!("{} kg/h", num(h.pace, 0)) } else { tr("gotowe").into() }, GREEN),
                _ => ("Dach", format!("{} {}%", tr("woda"), num(100.0 * h.left, 0)), if h.left > 0.0 { GREEN } else { RED }),
            };
            let r = [(14.0 + 138.0 * (n % 2) as f32) * s, at.get() + (n / 2) as f32 * 58.0 * s, if n + 1 == count && n % 2 == 0 { 272.0 } else { 134.0 } * s, 52.0 * s];
            // Plytki i woda na dachu dzialaja same, wiec nie ma czego przelaczac.
            let live = e == Extra::Spray;
            k.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, if live && k.over(r) { k.l.edge } else { k.l.deep });
            k.p.frame(r[0], r[1], r[2], r[3], 7.0 * s, 1.5 * s, k.l.edge);
            k.p.disc(r[0] + r[2] - 14.0 * s, r[1] + 37.0 * s, 5.0 * s, c);
            k.text(r[0] + 12.0 * s, r[1] + 22.0 * s, tr(name), 17.0, Medium, k.l.text);
            k.text(r[0] + 12.0 * s, r[1] + 42.0 * s, &state, 15.0, Regular, k.l.sub);
            k.mark(r, tr(name));
            if live && k.hit(r) { p.shelter.on = !p.shelter.on }
            n += 1;
        }
        at.set(at.get() + ((n + 1) / 2) as f32 * 58.0 * s);
        y = at.get() + 26.0 * s;
        let (x, wide) = (28.0 * s, 244.0 * s);
        if magic {
            // Zrodlo z samouczka: najpierw nastawia sie temperature, a potem moc.
            k.text(x, y, tr("Co nastawiasz"), 17.5, Medium, k.l.sub);
            for (n, (name, mode)) in [("Temperatura", false), ("Moc", true)].into_iter().enumerate() {
                let r = [x + n as f32 * 125.0 * s, y + 12.0 * s, 119.0 * s, 42.0 * s];
                if k.button(r, tr(name), p.by_power == mode) { p.dial(mode) }
                k.mark(r, tr(name));
            }
            y += 88.0 * s;
            if p.by_power {
                let top = if open { 1.5 } else { 1.1 };
                let (v, u) = watts(p.target * p.spec.rated);
                if let Some(v) = k.slider(24, &mut self.drag, x, y, wide, tr("Moc źródła"), &format!("{v} {u}"), (p.target / top) as f32) { p.target = snug("Moc źródła", (v as f64 * top * 20.0).round() / 20.0) }
            } else {
                let (lo, hi) = if open { (20.0, 200.0) } else { (100.0, 400.0) };
                if let Some(v) = k.slider(25, &mut self.drag, x, y, wide, tr("Temperatura źródła"), &format!("{} °C", num(p.heat_set, 0)), ((p.heat_set - lo) / (hi - lo)) as f32) { p.heat_set = snug("Temperatura źródła", (lo + v as f64 * (hi - lo)).round()) }
            }
            if open {
                y += 48.0 * s;
                if k.switch([14.0 * s, y, 272.0 * s, 56.0 * s], tr("Kran"), tr(if p.tap { "otwarty, leci woda" } else { "zakręcony" }), p.tap) { p.tap = !p.tap }
                y += 18.0 * s;
            }
        } else if gone {
            k.p.wrap(x, y, wide, tr("Prętami nie da się już sterować. Reaktor zalało morze."), 17.0 * s, RED);
        } else if p.auto && p.scram.is_none() {
            let flies = p.pilot.as_ref().is_some_and(|q| q.flies());
            let value = format!("{}{}%", if flies { tr("program: ") } else { "" }, num(p.target * 100.0, 0));
            if let Some(v) = k.slider(20, &mut self.drag, x, y, wide, tr(own), &value, p.target as f32) {
                p.target = snug("Moc zadana", (v as f64).max(0.05));
                seize |= flies;
            }
            if p.streams() && self.lesson.as_ref().map_or(!self.small && shift.as_ref().is_some_and(|d| d.loose), |l| l.course().uses("Przepływ")) {
                y += 58.0 * s;
                k.text(x, y, tr("Mocą steruje"), 16.0, Medium, k.l.sub);
                k.p.right(x + wide, y, &if p.by_flow { format!("{} {}%", tr("przepływ"), num(p.recirc * 100.0, 0)) } else { format!("{} {}%", tr("pręty wsunięte"), num(p.rods * 100.0, 0)) }, 16.0 * s, Bold, LINE);
                y += 12.0 * s;
                let half = (wide - 8.0 * s) * 0.5;
                for (n, name) in ["Pręty", "Przepływ"].into_iter().enumerate() {
                    if k.button([x + n as f32 * (half + 8.0 * s), y, half, 40.0 * s], tr(name), p.by_flow == (n == 1)) { (flowed, p.by_flow) = (p.by_flow != (n == 1), n == 1) }
                }
                y += 22.0 * s;
            }
        } else if let Some(v) = k.slider(21, &mut self.drag, x, y, wide, tr("Pręty wsunięte"), &format!("{}{}%", if r.rods_goal < p.rods && p.block().is_some() { tr("blokada, ") } else { "" }, num(p.rods * 100.0, if p.starting { 1 } else { 0 })), r.rods_goal as f32) {
            r.rods_goal = snug("Pręty wsunięte", v as f64);
        }
        if bypass && !r.plant.bypass_auto {
            y += 58.0 * s;
            let p = &mut r.plant;
            if let Some(v) = k.slider(23, &mut self.drag, x, y, wide, tr("Otwarcie obejścia"), &format!("{}%", num(p.bypass_set * 100.0, 0)), p.bypass_set as f32) {
                p.bypass_set = snug("Otwarcie obejścia", v as f64);
            }
        }
        if r.plant.spec.primary.is_some_and(|l| l.boron > 0.0) {
            y += 58.0 * s;
            let p = &mut r.plant;
            let text = if p.boron.max(p.boron_set) > ACID { ppm(p.boron) } else { format!("{} / {} ppm", num(p.boron, 0), num(p.boron_set, 0)) };
            if let Some(v) = k.slider(22, &mut self.drag, x, y, wide, tr("Zadany bor"), &text, (p.boron_set / 2500.0) as f32) {
                // Suwak przejmuje bor od automatu i od razu pokazuje, czym on jest.
                p.boron_auto = false;
                seize |= p.pilot.as_ref().is_some_and(|q| q.holds(crate::pilot::ACID));
                self.topic = 8;
                p.boron_set = snug("Zadany bor", (v as f64 * 250.0).round() * 10.0);
            }
        }
        r.shift = shift;
        if duty { y += self.twin_slider(k, x, y + 58.0 * s, wide) }
        let Some(r) = &mut self.run else { return y };
        shift = r.shift.take();
        let p = &mut r.plant;
        if let Some(d) = shift.as_ref().filter(|_| self.small) {
            // Szuflada zaslania pasek z tymi liczbami.
            y += 56.0 * s;
            let far = !d.excused() && (d.given(p) - d.demand(p.time)).abs() > crate::shift::SLACK * d.full;
            let t = format!("{} {}, {} {} MW", tr("Miasto chce"), num(d.demand(p.time), 0), tr("dajesz"), num(d.given(p), 0));
            k.text(x, y, &t, 16.0, Medium, if far { RED } else { GREEN });
            y -= 28.0 * s;
        }
        y += 48.0 * s;
        scram(k, p, [14.0 * s, y, 272.0 * s, 58.0 * s]);
        y += 92.0 * s;
        if duty { self.crews = y - 110.0 * s }
        let burnt = gone && (p.fire > 0.0 || duty || self.lesson.is_some());
        if !(magic && open) && !quiet && !burnt { k.text(28.0 * s, y, tr(if shift.as_ref().is_some_and(|d| d.mending().is_some()) { "Naprawa" } else if own != "Moc zadana" { "Wyślij ekipę do tego bloku" } else if hard { "Ratunek" } else if duty { "Wyślij ekipę" } else if rescue { "Ratunek" } else { "Wywołaj awarię" }), 17.0, Medium, k.l.sub); }
        y += 14.0 * s;
        if let Some(d) = shift.as_mut().filter(|_| !quiet && !hard) { y = Self::crew(k, s, y, d, p.time, send) }
        let pair = p.spec.name == "PWR" && injection && !rescue && self.lesson.is_none();
        let ship_free = p.spec.ship && self.lesson.is_none() && !duty && !rescue;
        let mut acts = vec![];
        let mut act = |k: &mut Ink, t: &'static str, on: bool| {
            // Wrakowi nic wiecej nie zaszkodzi, najwyzej pozar rakiet.
            if gone && (burnt || t != "Wybuch rakiety") { return false }
            // PWR ma po dwa przyciski w wierszu: osobno nie zmiescilyby sie nad wymiana paliwa.
            let (x, wide) = match t { "Wyrwany pręt" | "Three Mile Island" if pair => (14.0, 133.0), "Podgrzewacz" => (14.0, 133.0), "Osuszacz" => (153.0, 133.0), "Utrata sieci" => (14.0, 128.0), "Zacięte zawory" => (147.0, 139.0), "Brak prądu" | "Fukushima" if pair => (153.0, 133.0), "Wyrwany pręt" if ship_free => (14.0, 133.0), "Wszystkie pręty" => (153.0, 133.0), "Brak prądu" if ship_free => (14.0, 133.0), "Wybuch rakiety" => (153.0, 133.0), _ => (14.0, 272.0) };
            acts.push((t, on));
            let hit = k.button([x * s, y, wide * s, 42.0 * s], tr(t), on);
            if wide > 200.0 || x > 100.0 { y += 48.0 * s }
            hit
        };
        if rescue || crisis {
            // To samo, co mogla zrobic zaloga w Fukushimie. W PWR ani zawory, ani wozy nie siegaja do rdzenia.
            if p.spec.primary.is_none() {
                if act(k, "Otwórz zawory", p.blow) { p.blow = !p.blow }
                if !exam.is_some_and(|c| c.quota().is_some()) && act(k, "Wozy strażackie", p.trucks) { p.trucks = !p.trucks }
            } else if hard && bypass {
                let open = !p.bypass_auto && p.bypass_set > 0.99;
                if act(k, "Obejście turbiny na 100%", open) { (p.bypass_auto, p.bypass_set) = (open, 1.0) }
            }
            if act(k, "Upust gazu z obudowy", p.hatch) { p.hatch = !p.hatch }
            if exam.is_some() && p.spec.heavy && act(k, "Wylej moderator", p.bath.open) { p.dump() }
        }
        if !duty && !rescue && !(magic && open) && act(k, "Pęknięcie rury", self.breaking) {
            self.breaking = !self.breaking;
            // Rura jest na rysunku pod szuflada.
            self.drawer = None;
        }
        // Nowe czesci stoja przed pretem, bo w PWR ma on w swoim wierszu sasiada.
        let short = pair && p.spec.heater > 0.0 && p.spec.split;
        for (n, on) in [p.spec.heater > 0.0, p.spec.split].into_iter().enumerate() {
            if on && !duty && !rescue && !magic && p.wet.ruin.is_none() && act(k, wet::FAULTS[n][short as usize], [p.wet.tube, p.wet.clog][n] > 0.0) { wet::spoil(p, n) }
        }
        if !duty && !rescue && !magic && act(k, "Wyrwany pręt", false) {
            p.eject(match p.spec.name { "PWR" => 0.0070, "BWR" => 0.0085, "RBMK" => 0.010, "SUB" => 0.005, "HTR" => 0.004, "CANDU" => 0.005, "Reaktor basenowy" => 0.013, _ => 0.020 });
        }
        if p.spec.ship && !duty && !rescue && self.lesson.is_none() && act(k, "Wszystkie pręty", p.holed > 0.0) && p.holed == 0.0 {
            p.eject_all();
            self.message = Some((tr("Tak wybuchł reaktor okrętu K-431 w 1985 roku: dźwig w stoczni podniósł pokrywę razem z prętami. Tam okręt stał w porcie, a ten tonie.").into(), 12.0));
        }
        if !duty && !rescue && !(magic && open) && act(k, "Brak prądu", p.lost) {
            if p.lost { p.restore() } else { p.blackout() }
        }
        // Dwa w wierszu: bez obejscia blok i tak gasnie, tak samo jak przy braku pradu.
        if !duty && !rescue && !magic && !p.spec.ship && !open && bypass && p.generator && self.lesson.is_none() && p.wet.ruin.is_none() && !short {
            if act(k, "Utrata sieci", p.alone.is_some()) && p.grid {
                p.house = true;
                p.sever(crate::plant::Wires::Live);
                p.house = false;
                self.message = Some((tr("Zniknęło obciążenie i para rozpędziła turbinę. Zawory szybkie powinny ją zatrzymać w ułamku sekundy. Blok zasila teraz tylko sam siebie. Do sieci wraca się przełącznikiem Sieć.").into(), 12.0));
            }
            if act(k, "Zacięte zawory", p.hung) {
                p.hung = !p.hung;
                if p.hung { self.message = Some((tr("Zawory szybkie turbiny się zacięły. Na razie nic się nie dzieje. Naciśnij Utrata sieci i patrz na obroty.").into(), 9.0)) }
            }
        }
        if p.spec.ship && !duty && !rescue && self.lesson.is_none() && act(k, "Wybuch rakiety", p.fire > 0.0) && p.fire == 0.0 {
            p.kindle();
            self.message = Some((tr("Na radzieckim okręcie K-219 w 1986 roku woda dostała się do wyrzutni i rakieta wybuchła. Okręt zatonął trzy dni później. Tutaj wybuch przenosi się na sąsiednie rakiety.").into(), 12.0));
        }
        if duty {
            // Na dyzurze psuje sie samo.
        } else if p.spec.gas.is_some() {
            if act(k, "Wyłącz wszystko", p.lost && !p.auto) {
                alone = true;
                self.message = Some((tr("Stoją dmuchawa, pompy i automat, a prętów nikt nie wsunął. Patrz na najgorętszą kulę. Najcieplej będzie po kilkunastu godzinach.").into(), 12.0));
            }
        } else if p.spec.primary.is_some() {
            if act(k, "Pęknięta rurka wytwornicy", p.tube) && !p.tube {
                p.tube = true;
                p.events.push((p.time, "Pęka rurka w wytwornicy"));
            }
            if p.spec.heavy {
                if act(k, "Zacięte pręty", p.bath.jammed) {
                    p.jam();
                    if p.bath.jammed && self.lesson.is_none() && p.scram.is_none() { self.message = Some((tr("Pręty już nie drgną. Na razie niczego nie widać: kłopot zacznie się dopiero wtedy, gdy trzeba będzie wyłączyć reaktor.").into(), 9.0)) }
                }
                if act(k, "Wylej moderator", p.bath.open) { p.dump() }
            }
            if !p.spec.ship && !p.spec.heavy && act(k, "Three Mile Island", false) { tmi = true }
            if pair && act(k, "Fukushima", false) { fuku = true }
        }
        if p.spec.name == "BWR" && relief && injection && (!rescue || asks("Fukushima")) && !duty && act(k, "Fukushima", false) { fuku = true }
        if p.spec.tips > 0.0 && !duty && act(k, "Noc w Czarnobylu", false) {
            night = true;
            self.message = Some((tr("Tak wyglądał reaktor chwilę przed katastrofą. Naciśnij SCRAM.").into(), 9.0));
        }
        if blunt && act(k, "Bez grafitu", false) { (night, dull) = (true, true) }
        if alone { r.leave_alone() }
        r.shift = shift;
        self.deep.room.acts = acts;
        self.hover = hover;
        if seize { self.seize() }
        if flowed { self.flowing() }
        if self.small {
            self.page_buttons(k, y + 10.0 * s);
            y += 64.0 * s;
        }
        let (door, busy) = (self.fuel_door(), self.run.as_ref().is_some_and(|r| r.plant.outage));
        if self.small && door { y += 50.0 * s }
        let end = y;
        let pool = self.pool_switch();
        if pool && k.button(if door { [154.0 * s, h - 116.0 * s, 132.0 * s, 44.0 * s] } else { [14.0 * s, h - 116.0 * s, 272.0 * s, 44.0 * s] }, tr(if self.whole { "Ukryj basen" } else { "Pokaż basen" }), false) {
            (self.whole, self.fit, self.glide) = (!self.whole, true, refuel::GLIDE);
        }
        if door && k.button([14.0 * s, h - 116.0 * s, if pool { 132.0 } else { 272.0 } * s, 44.0 * s], tr(FUEL), busy) {
            self.open_fuel();
            return end;
        }
        let ask = duty && self.asking();
        let again = k.button([14.0 * s, h - 66.0 * s, 132.0 * s, 44.0 * s], tr(if ask { "Na pewno?" } else if exam.is_some() { "Jeszcze raz" } else { "Od nowa" }), ask) && self.forsake();
        let cold = !magic && !duty && self.lesson.as_ref().is_none_or(|l| l.course().uses("Rozruch")) && k.button([154.0 * s, h - 66.0 * s, 132.0 * s, 44.0 * s], tr("Rozruch"), false);
        if dull {
            for i in self.plan.items.iter_mut().filter(|i| i.kind == Kind::Core) { i.blunt = true }
            self.changed();
        }
        if again && exam.is_some() {
            self.once_more();
        } else if again && duty && self.lesson.is_none() {
            self.new_duty();
        } else if night || again || tmi || fuku {
            self.start();
            if let Some(r) = self.run.as_mut().filter(|_| fuku) {
                r.fukushima();
                self.message = Some((tr("Jest 14:46, 11 marca 2011. Za 51 minut fala zaleje generatory. Do tego czasu wtrysk ma prąd.").into(), 12.0));
            }
            if let Some(r) = self.run.as_mut().filter(|_| tmi) {
                r.three_mile();
                self.message = Some((tr("Jest 4 rano, 28 marca 1979. Znajdź, którędy ucieka woda, zanim odsłoni się rdzeń.").into(), 9.0));
            }
            if let Some(r) = self.run.as_mut().filter(|_| night) { r.night() }
            // W lekcji to samo mowi karta, tylko po kolei.
            if self.lesson.is_some() { self.message = None }
        } else if cold {
            self.start_cold();
        }
        end
    }

    fn right_run(&mut self, k: &mut Ink, w: f32, h: f32) -> f32 {
        if self.flying() { return self.rocket_right(k, w, h) }
        let s = self.scale;
        let l = k.l;
        let Some(r) = &self.run else { return 0.0 };
        let p = &r.plant;
        let (x, wide) = (w - 344.0 * s, 318.0 * s);
        let open = p.spec.open;
        let gas = p.spec.gas.is_some();
        let pwr = p.spec.primary.is_some();
        let mut y = 120.0 * s;
        let (big, unit) = watts(if open { p.power() } else if p.spec.ship { p.thrust } else { p.electric });
        k.text(x, y, tr(if p.spec.magic && open { "Moc źródła" } else if open { "Moc reaktora" } else if p.spec.ship { "Moc na wale śruby" } else { "Moc generatora" }), 17.5, Medium, l.sub);
        // Pompy i reszta elektrowni biora prad z tego samego generatora.
        let own = p.own_use();
        if p.grid && own >= 1.0 && p.electric > own {
            k.p.right(x + wide, y, tr("Sama zużywa"), 17.5 * s, Medium, l.sub);
            k.p.right(x + wide, y + 62.0 * s, &format!("{} MW", num(own, 0)), 25.0 * s, Medium, l.text);
            if gas { k.p.right(x + wide, y + 82.0 * s, &format!("{} {} MW", tr("w tym dmuchawa"), num(p.blowing(), 1)), 15.0 * s, Regular, l.sub) }
        }
        y += 62.0 * s;
        let e = k.text(x, y, &big, 66.0, Bold, l.text);
        k.text(e + 14.0 * s, y, unit, 25.0, Medium, l.sub);
        if k.hit([x, y - 60.0 * s, wide, 70.0 * s]) { self.topic = if open { 1 } else { 0 } }
        y += 44.0 * s;
        let (pw, pu) = watts(p.power());
        let mut rows: Vec<(usize, &str, String, usize, Col, bool)> = vec![];
        if !open {
            rows.push((1, if p.spec.magic { "Moc źródła" } else { "Moc reaktora" }, format!("{pw} {pu}"), 0, ACCENT, p.power() > 1.13 * p.spec.rated));
            let bad = p.spec.primary.map_or(p.vessel.s.p > 1.12 * p.spec.pressure, |l| p.primary.p > l.high || p.primary.p < l.low);
            rows.push((2, if gas { "Ciśnienie helu" } else if pwr { "Ciśnienie w reaktorze" } else { "Ciśnienie" }, format!("{} bar", num(p.pressure(), 1)), 2, hex(0xFFE6BF), bad));
        }
        if gas {
            rows.push((15, "Najgorętsza kula", format!("{} °C", num(p.dry, 0)), 7, hex(0xFF7A3C), p.dry > crate::plant::TRISO));
            rows.push((16, "Ciepło przez ścianę", format!("{} MW", num(p.bed.lost, 2)), 8, hex(0xF2A6C8), false));
        } else if pwr {
            rows.push((7, "Woda w stabilizatorze", format!("{}%", num(p.primary.level * 100.0, 0)), 7, hex(0x63D2E0), p.primary.level < 0.1));
        }
        if p.spec.magic { rows.push((9, "Temperatura źródła", format!("{} °C", num(p.fuel, 0)), 6, hex(0xFF7A3C), p.bare() > 0.02)) }
        if p.spec.magic && open {
            rows.push((10, "Temperatura wody", format!("{} °C", num(p.vessel.s.t, 0)), 7, hex(0x63D2E0), false));
            rows.push((11, "Ilość wody", format!("{} l", num(p.vessel.water() * 1000.0, 2)), 3, hex(0x4DA3FF), p.bare() > 0.02));
            rows.push((12, "Para", format!("{} g/s", num(p.vapour * 1000.0, 2)), 8, hex(0xE6EEF8), false));
        }
        if !(p.spec.magic && open) { rows.push((3, if pwr { "Woda w wytwornicy" } else { "Poziom wody" }, format!("{} m", num(p.gauge(), 1)), 3, hex(0x4DA3FF), p.gauge() < 0.85 * p.spec.level)) }
        if !open {
            rows.push((4, "Ciśnienie w skraplaczu", format!("{} kPa", num(p.back() * 100.0, 1)), 4, hex(0xB79BE8), p.back() > 0.25));
        }
        rows.extend(wet::rows(p));
        // Z nowymi czesciami jest wiecej miernikow, a to samo cieplo widac po wodzie z chlodni.
        if !pwr && !(p.spec.magic && open) && !(p.spec.heater > 0.0 && p.spec.split) { rows.push((5, "Ciepło do chłodni", { let (a, b) = watts(p.rejected); format!("{a} {b}") }, 5, hex(0xFF7A3C), false)); }
        if p.spec.ship { rows.push((14, "Prędkość okrętu", format!("{} {} ({} km/h)", num(p.knots, 0), tr("w."), num(p.knots * 1.852, 0)), 8, hex(0xF2A6C8), false)) }
        if p.spec.heavy { rows.push((17, "Moderator", format!("{}%, {} °C", num(p.bath.level * 100.0, 0), num(p.bath.t, 0)), 8, hex(0xF2A6C8), p.bath.level < 0.9 || p.bath.t > 95.0)) }
        if p.spec.primary.is_some_and(|l| l.boron > 0.0) { rows.push((8, "Bor w wodzie", ppm(p.boron), 8, hex(0xF2A6C8), false)) }
        if !p.spec.magic { rows.push((6, "Ksenon w paliwie", format!("{} pcm", num(p.poisoning() * 1.0e5, 0)), 6, hex(0x8FD694), p.starved)) }
        if !p.spec.magic { rows.push((13, "Dawka na zewnątrz", sievert(p.dose.outside), 9, hex(0xC8E45A), p.dose.alarm[1])) }
        // Przy wielu miernikach wykresy sa nizsze, zeby starczylo miejsca na opis.
        let each = if self.small { 96.0 } else { ((h / s - 226.0 - if rows.len() > 9 { 410.0 } else { 330.0 }) / rows.len() as f32).clamp(66.0, 96.0) };
        for (topic, name, value, col, c, bad) in rows {
            let b = [x - 12.0 * s, y - 24.0 * s, wide + 24.0 * s, (each - 4.0) * s];
            if self.topic == topic { k.p.rect(b[0], b[1], b[2], b[3], 8.0 * s, l.deep) } else if k.over(b) { k.p.rect(b[0], b[1], b[2], b[3], 8.0 * s, alpha(l.edge, 0.5)) }
            k.text(x, y, tr(name), 18.5, Medium, l.text);
            k.p.right(x + wide, y, &value, 20.0 * s, Bold, if bad { RED } else { l.text });
            spark(k.p, &r.history, col, [x, y + 14.0 * s, wide, (each - 54.0) * s], c, s, Some(100.0 * crate::plant::VACUUM as f32).filter(|_| topic == 4));
            // Przy magicznym zrodle tak samo nazywaja sie suwaki, a na stronie regul czujnik, i to je pokazuje lekcja.
            if !self.rules && !matches!(name, "Moc źródła" | "Temperatura źródła") { k.mark(b, tr(name)) }
            if k.hit(b) { self.topic = topic }
            y += each * s;
        }
        y += 14.0 * s;
        if self.topic == 13 && !p.spec.magic { return escaped(k, p, x, y, wide, s) }
        // Opis nie moze zdradzic rozwiazania zadania, a przy zacietych pretach takze zadania, ktore dopiero bedzie.
        let quiz = self.lesson.as_ref().is_some_and(|l| !l.asked && l.course().steps.iter().skip(l.at).take(if p.bath.jammed { 9 } else { 1 }).any(|q| q.quiz()));
        k.text(x, y, tr("Co się dzieje"), 21.0, Bold, l.text);
        y = k.p.wrap(x, y + 32.0 * s, wide, &if quiz { tr("Coś się tu nie zgadza. Porównaj wskaźniki ze sobą i z rysunkiem.").into() } else { self.happening() }, 18.0 * s, hex(0xC9D5EA)) + 20.0 * s;
        // Lekcja sama prowadzi, a na dyzurze i w Fukushimie trzeba zgadnac samemu.
        if let Some(t) = self.lifeline() {
            k.text(x, y, tr("Co zrobić"), 21.0, Bold, GREEN);
            y = k.p.wrap(x, y + 32.0 * s, wide, tr(t), 18.0 * s, l.text) + 20.0 * s;
        }
        k.text(x, y, tr("Skąd ta liczba?"), 19.0, Bold, ACCENT);
        let (law, with) = source(p, self.topic);
        y = k.p.wrap(x, y + 30.0 * s, wide, tr(law), 17.5 * s, l.text);
        if y < h - 20.0 * s || self.small { y = k.p.wrap(x, y + 4.0 * s, wide, &with, 17.0 * s, l.sub); }
        y
    }

    /// Przyciski paliwa sa tylko w zwyklej pracy: lekcja, dyzur i scenariusz maja wlasny bieg.
    fn refuels(&self) -> bool {
        self.layer == 4 && self.run.as_ref().is_some_and(|r| r.calm()) && self.lesson.as_ref().is_none_or(|l| l.course().steps.iter().any(|s| matches!(s.goal, Goal::Do("Miesiąc pracy", _))))
    }
    /// Karta mapy rdzenia. Klikniecie w nia nie trafia w pompe pod spodem.
    fn map_card(&self, h: f32) -> Option<R> {
        let r = self.run.as_ref().filter(|r| self.map && !self.rules && !self.in_hall() && !r.plant.spec.magic)?;
        let (s, more) = (self.scale, if self.refuels() { 52.0 } else { 0.0 });
        // Na stojacym telefonie karta konczy sie nad paskiem dyzuru; na lezacym nie ma na to wysokosci.
        let low = self.helm(0.0, h).filter(|_| self.upright).map_or(f32::MAX, |b| b[1] - (280.0 + more) * s);
        let [x, y] = if self.small { [10.0 * s, (h - (if r.steps.is_some() { 520.0 } else { 390.0 } + more) * s).min(low).max(self.bars().0 + 6.0 * s)] } else { [316.0 * s, 88.0 * s + self.strip()] };
        Some([x, y, 332.0 * s, (272.0 + more) * s])
    }
    /// Przekroj rdzenia: kazda komorka siatki osobno.
    fn core_map(&mut self, k: &mut Ink, h: f32) {
        if self.flying() { return self.drum_card(k, h) }
        enum Do { Month, Hall, Swap(usize) }
        let mut act = None;
        let Some(r) = self.run.as_ref().filter(|r| !r.plant.spec.magic) else { return };
        let p = &r.plant;
        let s = self.scale;
        let (nx, nz) = (p.core.nx, p.core.nz);
        let fuel = self.refuels();
        let (wide, tall) = (300.0 * s, 160.0 * s);
        let Some(card) = self.map_card(h) else { return };
        let (x0, y0) = (card[0], card[1]);
        let (cw, ch) = (wide / nx as f32, tall / nz as f32);
        k.p.rect(card[0], card[1], card[2], card[3], 10.0 * s, alpha(WORK.panel, 0.94));
        let names = ["Moc", "Paliwo", "Para", "Ksenon", "Zużycie"];
        // Szerokosc idzie za napisem, a wszystkie napisy maja te sama wielkosc.
        let long = names.map(|n| k.p.width(tr(n), 16.0 * s, Medium));
        let pad = (card[2] - 32.0 * s - long.iter().sum::<f32>()) / 5.0;
        let mut x = x0 + 8.0 * s;
        for (n, name) in names.into_iter().enumerate() {
            let r = [x, y0 + 8.0 * s, long[n] + pad, 32.0 * s];
            x += r[2] + 4.0 * s;
            if k.button(r, "", self.layer == n) { self.layer = n }
            k.p.center(r[0] + r[2] / 2.0, r[1] + 21.5 * s, tr(name), 16.0 * s, Medium, if self.layer == n { INK } else { LINE });
            k.mark(r, tr(name));
        }
        let c = &p.core;
        let (gx, gy) = (x0 + 16.0 * s, y0 + 54.0 * s);
        let ramp = |a: u32, b: u32, c: u32, t: f64| {
            let t = t.clamp(0.0, 1.0) as f32;
            if t < 0.5 { blend(hex(a), hex(b), t * 2.0) } else { blend(hex(b), hex(c), t * 2.0 - 1.0) }
        };
        let look = |i: usize| match self.layer {
            0 => (ramp(0x10254A, 0x2A8FF0, 0xF0FCFF, c.flux[i] / 2.2), format!("{}×", num(c.flux[i], 2))),
            1 => (ramp(0x2A1A30, 0xD9481F, 0xFFF0B8, (c.fuel[i] - 100.0) / 2000.0), format!("{} °C", num(c.fuel[i], 0))),
            2 => (ramp(0x123A7A, 0x5FA8E8, 0xFFFFFF, c.void[i]), format!("{}%", num(c.void[i] * 100.0, 0))),
            3 => (ramp(0x14251C, 0x3F9A55, 0xE6FFD0, c.xenon[i] / 2.4), format!("{}%", num(c.xenon[i] * 100.0, 0))),
            _ => (ramp(0x7BE08A, 0xC98A2E, 0x3A1A16, c.burn[i / nz] / (1.2 * p.spec.span())), format!("{} MWd/kg", num(c.burn[i / nz], 0))),
        };
        let mut tip = None;
        for i in 0..nx * nz {
            let r = [gx + (i / nz) as f32 * cw, gy + (nz - 1 - i % nz) as f32 * ch, cw - 1.0, ch - 1.0];
            k.p.rect(r[0], r[1], r[2], r[3], 0.0, if c.molten[i] { INK } else { look(i).0 });
            if k.over(r) { tip = Some(i) }
        }
        let old = (0..nx).max_by(|&a, &b| c.burn[a].total_cmp(&c.burn[b])).unwrap_or(0);
        if fuel { k.mark([gx + old as f32 * cw, gy, cw, tall], tr("Najciemniejsza kolumna")) }
        if let (true, Some(i)) = (fuel, tip) {
            k.p.frame(gx + (i / nz) as f32 * cw - 1.0, gy - 1.0, cw + 1.0, tall + 1.0, 0.0, 2.0 * s, LINE);
            if k.i.click() { act = Some(Do::Swap(i / nz)) }
        }
        if let Some((x, _, done)) = p.changing.filter(|_| self.layer == 4) {
            k.p.rect(gx + x as f32 * cw, gy + tall + 3.0 * s, (cw - 1.0).max(1.0), 5.0 * s, 0.0, ACCENT);
            k.p.frame(gx + x as f32 * cw - 1.0, gy - 1.0, cw + 1.0, tall + 1.0, 0.0, 2.0 * s, ACCENT);
            k.p.right(gx + wide, y0 + tall + 104.0 * s, &format!("{}%", num(done * 100.0, 0)), 16.0 * s, Bold, ACCENT);
        }
        // Prety: cienka kreska na dlugosc wsuniecia.
        for x in 0..nx {
            let out = c.pulled == Some(x);
            let len = if out { 0.0 } else { c.depth[x] as f32 * tall };
            let mid = gx + (x as f32 + 0.5) * cw - 0.5;
            let from = if p.spec.below { gy + tall - len } else { gy };
            k.p.rect(mid - 3.0 * s, from, 6.0 * s, len, 0.0, INK);
            k.p.rect(mid - 1.5 * s, from, 3.0 * s, len, 0.0, ACCENT);
            if out { k.p.disc(mid, if p.spec.below { gy + tall } else { gy }, 5.0 * s, RED) }
        }
        let y = gy + tall + 26.0 * s;
        let (name, value) = match tip {
            Some(i) if c.molten[i] => ("Tu paliwo się stopiło", String::new()),
            Some(i) => ("W tym miejscu", look(i).1),
            None if self.layer == 4 => ("Paliwa zostało na ok.", if p.left() > 1.0 { span(p.left()) } else { format!("0 {}", tr("dni")) }),
            None => {
                let g = [&c.flux, &c.fuel, &c.void, &c.xenon][self.layer];
                let top = (0..nx * nz).max_by(|&a, &b| g[a].total_cmp(&g[b])).unwrap();
                ("Najwięcej", look(top).1)
            }
        };
        k.text(gx, y, tr(name), 17.0, Medium, WORK.sub);
        k.p.right(gx + wide, y, &value, 18.0 * s, Bold, LINE);
        let about = ["Moc względem średniej", "Średnia temperatura pastylek", "Udział pary w wodzie", "100% to równowaga przy pełnej mocy",
            if !fuel { "Zielone paliwo jest świeże, ciemne zużyte" } else if p.changing.is_some() { "Maszyna wymienia paliwo" } else if p.online() { "Kliknij kolumnę, aby dać jej świeże paliwo" } else { "Kasety wymienia suwnica, po otwarciu reaktora" }][self.layer];
        k.text(gx, y + 24.0 * s, tr(about), 15.5, Regular, WORK.sub);
        if fuel {
            let half = wide / 2.0 - 4.0 * s;
            let r = [gx, y0 + tall + 114.0 * s, half, 40.0 * s];
            if p.outage {
                if k.button([gx, r[1], wide, r[3]], tr(FUEL), true) { act = Some(Do::Hall) }
            } else if !self.fuel_door() || self.lesson.is_some() {
                if k.button([gx, r[1], wide, r[3]], tr("Miesiąc pracy"), false) { act = Some(Do::Month) }
            } else {
                if k.button(r, tr("Miesiąc pracy"), false) { act = Some(Do::Month) }
                if k.button([gx + half + 8.0 * s, r[1], half, r[3]], tr(FUEL), false) { act = Some(Do::Hall) }
            }
        }
        // Szuflada albo menu lezy na wierzchu, wiec klikniecie nalezy do nich.
        let Some(act) = act.filter(|_| self.drawer.is_none() && !self.menu) else { return };
        let r = self.run.as_mut().unwrap();
        let said = match act {
            Do::Month if !r.plant.steady() => "Miesiąc można przeskoczyć tylko przy spokojnej pracy z automatem",
            Do::Month => if r.month() { "Minął miesiąc pracy" } else { "Paliwo się kończy: pręty są już wysunięte" },
            Do::Hall => return self.open_fuel(),
            Do::Swap(_) if !r.plant.online() => "Kasety wymienia suwnica, po otwarciu reaktora",
            Do::Swap(_) if r.hall.is_none() && self.lesson.is_none() && crate::refuel::suits(&self.plan) => return self.open_fuel(),
            Do::Swap(x) if r.plant.changeable() => {
                let old = r.plant.core.burn[x];
                if r.hall.as_mut().is_some_and(|h| !h.stow(old)) { "W basenie nie ma miejsca. Najpierw przełóż suwnicą stare paliwo do pojemnika." }
                else if r.plant.change(x) { "Maszyna zaczyna wymianę paliwa" } else { "Teraz nie da się wymienić paliwa" }
            }
            Do::Swap(_) if r.plant.changing.is_some() => "Maszyna jest zajęta inną kolumną",
            Do::Swap(_) => "Teraz nie da się wymienić paliwa",
        };
        self.say(tr(said).to_string());
    }

    /// Karta rozruchu: co juz zrobione i co teraz.
    fn mission(&self, k: &mut Ink, w: f32, h: f32) {
        let s = self.scale;
        let Some((r, done)) = self.run.as_ref().and_then(|r| Some((r, r.steps?))) else { return };
        let p = &r.plant;
        let space = p.spec.engine.is_some();
        let names = if space { rocket::STAGES } else { ["Uruchom reakcję", "Rozgrzej reaktor do ciśnienia pracy", "Rozpędź turbinę", "Połącz generator z siecią", "Wejdź na pełną moc"] };
        let list: Vec<usize> = (0..5).filter(|n| space || !p.spec.open && (p.generator || *n != 3) || [0, 4].contains(n)).collect();
        let now = list.iter().copied().find(|&n| !done[n]);
        let (guide, gauge) = if space { rocket::coach(r, now) } else { ("", String::new()) };
        let hint = match now {
            _ if space => guide,
            _ if !p.auto && matches!(p.scram, Some((Trip::Period | Trip::Flux, _))) => "Moc rosła za szybko i reaktor się wyłączył. Skasuj SCRAM i wysuwaj pręty po trochu.",
            _ if !p.auto && matches!(p.scram, Some((Trip::LevelHigh, _))) => "Za duża moc: woda spuchła od ciepła i pary, więc reaktor się wyłączył. Skasuj SCRAM i grzej wolniej.",
            _ if p.scram.is_some() => "Reaktor się wyłączył. Usuń przyczynę, skasuj SCRAM i spróbuj jeszcze raz.",
            None => "Gotowe. Ksenon będzie narastał jeszcze przez dwie doby, a automat powoli wysunie pręty.",
            Some(0) if p.auto && p.spec.primary.is_some_and(|l| l.boron > 0.0) && p.rods < 0.12 => "Automat rozcieńcza bor czystą wodą. To powolne: kilka ppm na minutę.",
            Some(0) if p.auto => "Automat wyciąga pręty. Neutronów jest miliard razy mniej niż przy pełnej mocy, więc potrwa to kilkanaście minut.",
            Some(0) if r.rods_goal < p.rods && p.block().is_some() => "Blokada zatrzymała pręty, bo moc rośnie za szybko. Poczekaj: gdy wzrost się uspokoi, ruszą dalej.",
            Some(0) => "Wyciągaj pręty po trochu i czekaj. Reaktywność ma być dodatnia, ale poniżej 100 pcm.",
            Some(1) if p.warming > 1.5 * crate::plant::WARMING => "Za szybko! Gruba ściana zbiornika nie nadąża się nagrzewać i powstają w niej naprężenia. Wsuń trochę pręty.",
            Some(1) => "Najwyżej 55 °C na godzinę, żeby ściana zbiornika grzała się równo. Czas przyspieszysz klawiszem 4.",
            Some(2) if p.turbine_on => "Wał rozpędza się dziesięć minut, żeby nagrzać się równo i się nie wygiąć.",
            Some(2) => "Para jest gotowa. Włącz turbinę po lewej.",
            Some(3) => "Obroty zgadzają się z siecią. Włącz Sieć po lewej.",
            _ if p.auto => "Automat podnosi moc do zadanej.",
            _ => "Wyciągaj pręty, aż moc dojdzie do znamionowej.",
        };
        // Pas miedzy rysunkiem a osia czasu.
        let (x0, x1, y0) = if self.small { (10.0 * s, w - 10.0 * s, h - 224.0 * s) } else { (324.0 * s, w - 394.0 * s, h - 262.0 * s) };
        if self.small { k.p.rect(x0, y0, x1 - x0, 142.0 * s, 10.0 * s, WORK.panel) }
        k.p.rect(x0, y0, x1 - x0, 120.0 * s, 10.0 * s, WORK.panel);
        let cell = (x1 - x0 - 40.0 * s) / list.len() as f32;
        for (i, &n) in list.iter().enumerate() {
            let x = x0 + 20.0 * s + cell * i as f32;
            let c = if done[n] { GREEN } else if now == Some(n) { ACCENT } else { WORK.edge };
            k.p.rect(x, y0 + 18.0 * s, cell - 12.0 * s, 5.0 * s, 2.5 * s, c);
            if self.small {
                if now == Some(n) { k.text(x0 + 20.0 * s, y0 + 48.0 * s, tr(names[n]), 17.5, Bold, LINE); }
                continue;
            }
            k.text(x, y0 + 50.0 * s, tr(names[n]), 17.5, if now == Some(n) { Bold } else { Regular }, if done[n] || now == Some(n) { LINE } else { WORK.sub });
        }
        let hot = !space && p.warming > 1.5 * crate::plant::WARMING;
        let value = match now {
            _ if space => gauge,
            Some(0) => format!("{} pcm", num(p.rho * 1.0e5, 0)),
            Some(1) => format!("{} °C/h", num(p.warming, 0)),
            Some(2) => format!("{}%", num(p.speed * 100.0, 0)),
            _ => String::new(),
        };
        if self.small {
            k.p.right(x1 - 20.0 * s, y0 + 48.0 * s, &value, 19.0 * s, Bold, if hot && now == Some(1) { RED } else { ACCENT });
            k.p.wrap(x0 + 20.0 * s, y0 + 76.0 * s, x1 - x0 - 40.0 * s, tr(hint), 16.0 * s, hex(0xC9D5EA));
            return;
        }
        let from = if value.is_empty() { x0 + 20.0 * s } else { k.text(x0 + 20.0 * s, y0 + 93.0 * s, &value, 24.0, Bold, if hot && now == Some(1) { RED } else { ACCENT }) + 22.0 * s };
        k.text(from, y0 + 92.0 * s, tr(hint), 18.0, Regular, hex(0xC9D5EA));
    }

    fn timeline(&mut self, k: &mut Ink, w: f32, h: f32) {
        let s = self.scale;
        let Some(r) = &self.run else { return };
        let (x0, x1, y) = (340.0 * s, w - 410.0 * s, h - 74.0 * s);
        let now = r.plant.time.max(1.0);
        let span = now.max(60.0) * 1.12;
        let at = |t: f64| x0 + (x1 - x0) * (t / span) as f32;
        // Nad swiatem 3D os musi miec ciemne tlo, inaczej opisy gina w trawie.
        if self.deep() { k.p.rect(x0 - 26.0 * s, y - 42.0 * s, x1 - x0 + 52.0 * s, 82.0 * s, 12.0 * s, alpha(INK, 0.72)) }
        k.p.rect(x0, y - 1.5 * s, x1 - x0, 3.0 * s, 1.5 * s, WORK.edge);
        k.p.rect(x0, y - 1.5 * s, at(now) - x0, 3.0 * s, 1.5 * s, LINE);
        // Opisy od najnowszego; te, ktore by na siebie weszly, pomijamy.
        let mut free = [f32::MAX, f32::MAX];
        for &(t, name) in r.plant.events.iter().rev() {
            let x = at(t.min(now));
            k.p.disc(x, y, 6.5 * s, if name.starts_with("SCRAM") || name.starts_with("Wybucha") || name.starts_with("Pokrywa") { RED } else { LINE });
            let t = tr(name);
            let wide = k.p.width(t, 16.0 * s, Regular);
            let from = (x - wide / 2.0).clamp(x0 - 20.0 * s, (x1 - wide).max(x0));
            if let Some(n) = (0..2).find(|&n| from + wide + 14.0 * s < free[n]) {
                free[n] = from;
                let ty = if n == 0 { y + 30.0 * s } else { y - 18.0 * s };
                k.text(from, ty, t, 16.0, Regular, hex(0xC2CFE6));
            }
        }
        k.p.disc(at(now), y, 9.0 * s, ACCENT);
    }

    // ---------------------------------------------------------------- lista projektow

    /// Menu na komputerze: przewija sie kolkiem albo paskiem z boku, pod nieruchomym paskiem gornym.
    fn menu_page(&mut self, k: &mut Ink, w: f32, h: f32) {
        let s = self.scale;
        let area = [0.0, 72.0 * s, w, h - 72.0 * s];
        k.p.rect(0.0, area[1], w, h, 0.0, alpha(INK, 0.94));
        self.pull(k, 2, area, area[3]);
        let (view, all) = (area[3] - 16.0 * s, self.tall[2]);
        if all > area[3] {
            let (x, y, part) = (w - 18.0 * s, area[1] + 8.0 * s, view * area[3] / all);
            if k.i.pressed && k.over([x - 8.0 * s, area[1], 26.0 * s, area[3]]) { self.drag = Drag::Slider(SIDE) }
            let held = self.drag == Drag::Slider(SIDE);
            if held && k.i.left { self.scroll[2] = ((k.i.mouse[1] - y - part / 2.0) / view * all).min(all - area[3]).max(0.0) }
            k.p.rect(x, y, 8.0 * s, view, 4.0 * s, WORK.edge);
            k.p.rect(x, y + self.scroll[2] / all * view, 8.0 * s, part, 4.0 * s, if held { ACCENT } else { hex(0x4A78C8) });
        }
        k.shifted(area, [0.0, -self.scroll[2].round()], true, false, |k| self.projects(k, w));
        if k.button([w - 160.0 * s, 100.0 * s, 130.0 * s, 44.0 * s], tr("Zamknij"), false) { self.menu = false }
        self.top_bar(k, w);
    }
    fn projects(&mut self, k: &mut Ink, w: f32) {
        if let Some(n) = self.offer { return self.offer_page(k, w, n) }
        self.sketch();
        let s = self.scale;
        let cards: [(Fuel, &str, &str); 9] = [
            (Fuel::Pool, "Reaktor szkolny w basenie", "Rdzeń stoi pod siedmioma metrami wody. Wyrwij pręt: moc skoczy i sama zgaśnie, bo gorące paliwo hamuje reakcję."),
            (Fuel::Test, "Mała elektrownia wojskowa (SL-1)", "Dawała prąd i ciepło odległej bazie. Paliwo prawie nie hamuje. Wyłącz automat i wyrwij pręt: para podrywa pokrywę, tak jak w 1961 roku."),
            (Fuel::Bwr, "BWR, wodny wrzący", "Prawdziwa elektrownia, 1385 MW. Woda wrze w reaktorze, a para idzie prosto na turbinę."),
            (Fuel::Pwr, "PWR, wodny ciśnieniowy", "Najczęstszy typ na świecie. Woda w reaktorze nie wrze, a parę robi wytwornica. Możesz powtórzyć awarię z Three Mile Island."),
            (Fuel::Heavy, "CANDU, ciężka woda", "Pracuje na uranie prosto z kopalni i nie staje do wymiany paliwa. Zatnij pręty i zgaś go, wylewając ciężką wodę."),
            (Fuel::Rbmk, "RBMK, reaktor grafitowy", "Reaktor z Czarnobyla. Para dodaje mu mocy, a przycisk awaryjny w złej chwili robi to samo."),
            (Fuel::Sub, "Okręt podwodny", "Mały reaktor w ciasnym kadłubie. Paliwo wystarcza na lata, a chłodnię zastępuje morze. Zatrzymaj pompy, a okręt ucichnie."),
            (Fuel::Pebble, "HTR, reaktor z kulami", "Paliwo jest w grafitowych kulach, a chłodzi je hel. Wyłącz wszystko i patrz, jak reaktor sam stygnie."),
            (Fuel::Rocket, "Silnik statku kosmicznego", "Reaktor ogrzewa wodór do 2400 °C, a gaz ucieka dyszą i pcha statek. Rozpędź turbopompę i nie rozgrzewaj rdzenia za szybko."),
        ];
        let (mut cw, ch, mut gap) = (400.0 * s, 330.0 * s, 26.0 * s);
        // Na telefonie jedna albo dwie kolumny.
        let cols = if !self.small { 5 } else if self.upright { 1 } else { 2 };
        if self.small {
            gap = 14.0 * s;
            cw = (w - 28.0 * s - (cols - 1) as f32 * gap) / cols as f32;
        }
        let x0 = (w - cols as f32 * cw - (cols - 1) as f32 * gap) / 2.0;
        // --- zlecenia ---
        // To glowna gra, wiec stoi na samej gorze. Na telefonie z zamknietych zlecen widac tylko najblizsze.
        let wide = cols == 5;
        let (book, feats) = (self.deals(), self.feats());
        let learned = self.learned();
        // Nad nimi jedna karta: nowy gracz widzi, od czego zaczac, a kto przerwal lekcje, wraca do niej jednym ruchem.
        let fresh = learned.is_empty() && book.0.iter().all(|&g| g == 0);
        let mut begin = false;
        let lead = self.halted_lesson().map(|(n, at)| (n, Some(at))).or_else(|| fresh.then(|| (CHAPTERS[0].1[0], None)));
        let rise = if let Some((n, at)) = lead {
            let r = [x0, 136.0 * s, if wide { 2.0 * cw + gap } else { cols as f32 * (cw + gap) - gap }, 116.0 * s];
            begin = lead_card(k, r, n, at);
            136.0 * s
        } else { 0.0 };
        // Na telefonie gotowe reaktory sa daleko w dole, wiec zaproszenie do srodka stoi na gorze.
        let rise = if !wide && self.solid {
            self.invite(k, [x0, rise + 136.0 * s, cols as f32 * (cw + gap) - gap, 46.0 * s]);
            rise + 60.0 * s
        } else { rise };
        let e = k.text(x0, rise + 168.0 * s, tr("Zlecenia"), 38.0, Bold, LINE);
        k.text(e + 24.0 * s, rise + 166.0 * s, tr(if wide { "Zaprojektuj elektrownię dla miasta w budżecie, przejdź odbiór i dyżur. Każda następna jest większa." } else { "Coraz większe elektrownie dla miast." }), if self.small { 15.5 } else { 19.0 }, Regular, hex(0xB9C9E8));
        let shut = (crate::order::TOWN..ORDERS.len()).find(|&n| !book.open(n));
        let mut order = None;
        let mut low = rise + 200.0 * s;
        // Uzdrowisko otwiera trzeci rzad, wiec na komputerze pojawia sie dopiero, gdy mozna je wziac.
        for (at, n) in (0..ORDERS.len()).filter(|&n| wide && n != crate::order::SPA || book.open(n) || shut == Some(n)).enumerate() {
            let r = [x0 + (at % cols) as f32 * (cw + gap), rise + 200.0 * s + (at / cols) as f32 * (116.0 * s + gap), cw, 116.0 * s];
            low = r[1] + r[3];
            if self.order_card(k, n, [&book, &feats], r) { order = Some(n) }
        }
        let down = low - 88.0 * s;
        // --- samouczek ---
        // Na komputerze dyzur jest ostatnia karta w tej samej siatce, wiec wszystko miesci sie bez przewijania.
        let low = if wide { 16.0 * s } else { gap };
        let title = k.text(x0, down + 168.0 * s, tr(if wide { "Samouczek i dyżur" } else { "Samouczek" }), 38.0, Bold, LINE);
        let next = crate::lesson::order().find(|&n| !learned.contains(&n) && !COURSES[n].extra());
        let open = self.chapter.unwrap_or_else(|| CHAPTERS.iter().position(|c| c.1.iter().any(|&n| next == Some(n))).unwrap_or(0));
        // Zakladki rozdzialow: na komputerze obok tytulu, na telefonie pod nim po dwie w rzedzie, a na lezacym po cztery.
        let shown: Vec<usize> = (0..CHAPTERS.len()).filter(|&c| !CHAPTERS[c].1.is_empty()).collect();
        let all = cols as f32 * (cw + gap) - gap;
        let label = |c: usize| {
            let (name, list) = CHAPTERS[c];
            let main = || list.iter().filter(|&&n| !COURSES[n].extra());
            format!("{}  {}/{}", tr(name), main().filter(|n| learned.contains(n)).count(), main().count())
        };
        let from = title + 40.0 * s;
        let (ty, per) = if wide { (down + 122.0 * s, shown.len().div_ceil(2)) } else { (down + 190.0 * s, if self.upright { 2 } else { 4 }) };
        // Na komputerze szerokosc zakladki zalezy od podpisu, a zakladki wypelniaja dwa rzedy: w jednym podpisy bylyby za drobne.
        let need: Vec<f32> = shown.iter().map(|&c| k.p.width(&label(c), 19.0 * s, Medium) + 24.0 * s).collect();
        let mut tx = from;
        let mut picked = false;
        for (at, &c) in shown.iter().enumerate() {
            if at % per == 0 { tx = from }
            let share = (x0 + all - from + 12.0 * s) / need.chunks(per).nth(at / per).unwrap().iter().sum::<f32>();
            let tw = if wide { need[at] * share } else { (all + 12.0 * s) / per as f32 };
            let x = if wide { tx } else { x0 + (at % per) as f32 * tw };
            tx += tw;
            let r = [x, ty + (at / per) as f32 * 56.0 * s, tw - 12.0 * s, 46.0 * s];
            if k.button(r, &label(c), open == c) { (self.chapter, picked) = (Some(c), true) }
        }
        let top = if wide { down + 238.0 * s } else { ty + shown.len().div_ceil(per) as f32 * 56.0 * s + 8.0 * s };
        // Zakladki zajmuja na telefonie caly ekran, wiec bez tego nie widac, ze lekcje pod nimi sie zmienily.
        if picked && self.small { self.scroll[2] = top - 142.0 * s }
        let cell = |n: usize| [x0 + (n % cols) as f32 * (cw + gap), top + (n / cols) as f32 * (116.0 * s + low)];
        let list = CHAPTERS[open].1;
        let count = list.len();
        // Dyzur ma stale miejsce na koncu drugiego rzedu.
        let slots = (count + 1).div_ceil(cols).max(2) * cols;
        let mut lesson = None;
        for (place, &n) in list.iter().enumerate() {
            let c = &COURSES[n];
            let at = cell(place);
            let r = [at[0], at[1], cw, 116.0 * s];
            let over = k.over(r);
            let edge = if over { ACCENT } else if next == Some(n) { GREEN } else { hex(0x4A78C8) };
            k.p.rect(r[0], r[1], r[2], r[3], 12.0 * s, if over { hex(0x2A5DB4) } else { hex(0x17408A) });
            k.p.frame(r[0], r[1], r[2], r[3], 12.0 * s, 2.0 * s, edge);
            let (cx, cy) = (r[0] + 40.0 * s, r[1] + 36.0 * s);
            let done = learned.contains(&n);
            k.p.disc(cx, cy, 17.0 * s, if done || next == Some(n) { GREEN } else { hex(0x4A78C8) });
            if done {
                k.p.line([cx - 7.0 * s, cy], [cx - 2.0 * s, cy + 6.0 * s], 3.0 * s, INK);
                k.p.line([cx - 2.0 * s, cy + 6.0 * s], [cx + 8.0 * s, cy - 6.0 * s], 3.0 * s, INK);
            } else {
                k.p.center(cx, cy + 7.0 * s, &(place + 1).to_string(), 19.0 * s, Bold, if next == Some(n) { INK } else { LINE });
            }
            let px = k.p.fitting(cw - 78.0 * s, tr(c.name), 21.0 * s, Bold, 1);
            k.p.text(r[0] + 70.0 * s, cy + 7.0 * s, tr(c.name), px, Bold, LINE);
            let px = k.p.fitting(cw - 48.0 * s, tr(c.about), 16.5 * s, Regular, 2);
            k.p.wrap(r[0] + 24.0 * s, r[1] + 78.0 * s, cw - 48.0 * s, tr(c.about), px, hex(0xC5D4F0));
            if c.extra() { self.optional(k, r, tr("Lekcja dodatkowa")) }
            if k.hit(r) { lesson = Some(n) }
        }
        // --- dyzur ---
        let end = cell(slots - 1);
        let y0 = 248.0 * s + cell(count - 1)[1];
        if !wide { k.text(x0, y0 - 62.0 * s, tr("Dyżur"), 38.0, Bold, LINE); }
        let r = if wide { [end[0], end[1], cw, 116.0 * s] } else { [x0, y0 - 38.0 * s, if cols > 1 { 2.0 * cw + gap } else { cw }, if cols > 1 { 116.0 } else { 140.0 } * s] };
        let over = k.over(r);
        k.p.rect(r[0], r[1], r[2], r[3], 12.0 * s, if over { hex(0x2A5DB4) } else { hex(0x17408A) });
        k.p.frame(r[0], r[1], r[2], r[3], 12.0 * s, 2.0 * s, if over { ACCENT } else { hex(0x4A78C8) });
        k.text(r[0] + 24.0 * s, r[1] + 43.0 * s, tr(if wide { "Dyżur: doba w BWR" } else { "Doba w BWR" }), 21.0, Bold, LINE);
        if let Some(b) = self.best(true) { self.plate(k, r, b) }
        if let Some(b) = self.best(false) { k.p.right(r[0] + r[2] - 24.0 * s, r[1] + 43.0 * s, &if wide { b.to_string() } else { format!("{} {b}", tr("Najlepszy wynik:")) }, 17.0 * s, Bold, GREEN) }
        k.p.wrap(r[0] + 24.0 * s, r[1] + 78.0 * s, r[2] - 48.0 * s, tr(if wide { "Dawaj miastu tyle prądu, ile chce. Coś się zepsuje i nikt nie powie co." } else { "Dawaj miastu tyle prądu, ile potrzebuje. Po drodze coś się zepsuje i nikt nie powie co. Na końcu czeka ocena." }), 16.5 * s, hex(0xC5D4F0));
        let duty = k.hit(r);
        let y0 = r[1] + r[3] + 124.0 * s;
        let e = k.text(x0, y0 - 62.0 * s, tr("Gotowe reaktory"), 38.0, Bold, LINE);
        if wide { self.invite(k, [e + 24.0 * s, y0 - 94.0 * s, 300.0 * s, 40.0 * s]) }
        let px = if self.small { 15.5 } else { 19.0 };
        k.text(x0, y0 - 26.0 * s, tr("Każdy projekt możesz przerobić: przesuń, powiększ, przepnij rury."), px, Regular, hex(0xB9C9E8));
        let mut open = None;
        let first = y0;
        // Na komputerze wszystkie reaktory stoja w jednym rzedzie, wiec ich karty sa wezsze niz lekcje.
        let (cw0, cols0) = (cw, cols);
        let (cw, ch, cols) = if self.small { (cw, ch, cols) } else { let n = cards.len(); ((cols as f32 * (cw + gap) - n as f32 * gap) / n as f32, 372.0 * s, n) };
        let spot = |n: usize, high: f32| [x0 + (n % cols) as f32 * (cw + gap), (n / cols) as f32 * (high + gap)];
        for (n, (f, name, text)) in cards.iter().copied().enumerate() {
            let at = spot(n, ch);
            let (x, y0) = (at[0], first + at[1]);
            let r = [x, y0, cw, ch];
            let over = k.over(r);
            k.p.rect(x, y0, cw, ch, 12.0 * s, if over { hex(0x2A5DB4) } else { FIELD });
            k.p.frame(x, y0, cw, ch, 12.0 * s, 2.0 * s, if over { ACCENT } else { hex(0x4A78C8) });
            // Miniatura to prawdziwy projekt.
            let plan = Plan::preset(f);
            let check = plan.check();
            let craft = Craft::of(&plan);
            let e = craft.map(|c| c.whole()).or(plan.whole()).unwrap_or(plan.extent());
            let z = ((cw - if plan.hull.is_some() || craft.is_some() { 24.0 } else { 50.0 } * s) / (e[2] - e[0])).min(150.0 * s / (e[3] - e[1]));
            let org = [x + cw / 2.0 - (e[0] + e[2]) / 2.0 * z, y0 + 90.0 * s - (e[1] + e[3]) / 2.0 * z];
            let mut view = Scene { p: k.p, plan: &plan, check: &check, run: None, hall: None, fluid: None, look: Look::Edit, org, zoom: z, ui: 0.55 * s, time: 0.0 };
            if let Some(c) = &craft { view.probe(c) } else { view.hull() }
            view.draw_items();
            // Na waskiej karcie dluga nazwa jest mniejsza.
            let px = 21.0 * ((cw - 40.0 * s) / k.p.width(tr(name), 21.0 * s, Bold)).min(1.0);
            k.text(x + 24.0 * s, y0 + 188.0 * s, tr(name), px, Bold, LINE);
            let px = if self.small { 16.5 * s } else { k.p.fitting(cw - 48.0 * s, tr(text), 16.5 * s, Regular, 7) };
            k.p.wrap(x + 24.0 * s, y0 + 215.0 * s, cw - 48.0 * s, tr(text), px, hex(0xC5D4F0));
            if k.hit(r) { open = Some(Plan::ready(f)) }
        }
        let mut y = y0 + spot(cards.len() - 1, ch)[1] + ch + 60.0 * s;
        let (cw, cols) = (cw0, cols0);
        let e = k.text(x0, y, tr("Twoje projekty"), 23.0, Bold, LINE);
        if k.button([e + 24.0 * s, y - 27.0 * s, 160.0 * s, 38.0 * s], tr("Pusta kartka"), false) {
            open = Some(Plan { name: "Nowy projekt".into(), unit: 20.0, ..Default::default() });
        }
        y += 22.0 * s;
        let files = self.shelf();
        let mut end = y + 30.0 * s;
        if files.is_empty() {
            k.text(x0, y + 22.0 * s, tr(if self.small { "Tu pojawią się projekty, które zapiszesz." } else { "Tu pojawią się projekty zapisane przez Ctrl+S." }), 18.0, Regular, hex(0xB9C9E8));
        }
        let (mut file, mut gone) = (None, None);
        for (n, p) in files.into_iter().enumerate() {
            let r = [x0 + (n % cols) as f32 * (cw + gap), y + (n / cols) as f32 * 58.0 * s, cw, 48.0 * s];
            end = r[1] + r[3];
            let name = tr(if p.name.trim().is_empty() { "Nowy projekt" } else { &p.name });
            if !p.copy {
                if k.button(r, name, false) { file = Some(p.file) }
                continue;
            }
            // Kopie mozna usunac, ale dopiero drugim kliknieciem.
            let ask = self.doomed == p.file;
            let side = if ask { 118.0 } else { 84.0 } * s;
            if k.button([r[0] + r[2] - side, r[1], side, r[3]], tr(if ask { "Na pewno?" } else { "Usuń" }), ask) { gone = Some((p.file.clone(), ask)) }
            let r = [r[0], r[1], r[2] - side - 8.0 * s, r[3]];
            if k.button(r, "", false) { file = Some(p.file) }
            let px = 18.0 * s * ((r[2] - 16.0 * s) / k.p.width(name, 18.0 * s, Medium)).min(1.0);
            k.p.center(r[0] + r[2] / 2.0, r[1] + 21.0 * s, name, px, Medium, LINE);
            k.p.center(r[0] + r[2] / 2.0, r[1] + 39.0 * s, tr("niezapisany"), 15.0 * s, Regular, ACCENT);
        }
        if k.i.click() { self.doomed.clear() }
        match gone {
            Some((f, true)) => self.discard(&f),
            Some((f, false)) => self.doomed = f,
            None => {}
        }
        // Tresc zaczyna sie pod paskiem gornym, a na telefonie menu jest podsuniete az do tytulu.
        self.tall[2] = end + 30.0 * s - if self.small { 130.0 } else { 72.0 } * s;
        // Wybor, od czego zaczac, niczego jeszcze nie zamyka.
        if let Some(n) = order.filter(|&n| self.offers(n)) {
            (self.offer, self.scroll[2]) = (Some(n), 0.0);
            return;
        }
        // Ta lekcja jest otwarta pod menu.
        if let (true, Some((n, Some(at)))) = (begin, lead) {
            if self.lesson.as_ref().is_some_and(|l| (l.n, l.at) == (n, at)) {
                self.menu = false;
                return;
            }
        }
        if !(begin || open.is_some() || file.is_some() || lesson.is_some() || order.is_some() || duty) || !self.leave() { return }
        if let Some(p) = open { self.open(p) }
        if let Some(f) = file { self.open_file(&f) }
        if let Some(n) = lesson { self.learn(n) }
        match lead.filter(|_| begin) {
            Some((_, Some(_))) => self.finish_lesson(),
            Some((n, None)) => self.learn(n),
            None => {}
        }
        if let Some(n) = order { self.take(n) }
        if duty { self.duty(duty::seed()) }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// Zolta karta na gorze menu: pierwsza lekcja albo ta, ktora gracz przerwal. Mowi, czy ja stuknieto.
fn lead_card(k: &mut Ink, r: R, n: usize, at: Option<usize>) -> bool {
    let (s, c) = (k.s, &COURSES[n]);
    k.p.rect(r[0], r[1], r[2], r[3], 12.0 * s, if k.over(r) { hex(0xFFE08A) } else { ACCENT });
    let title = tr(if at.is_some() { "Dokończ lekcję" } else { "Zacznij tutaj" });
    k.p.text(r[0] + 24.0 * s, r[1] + 43.0 * s, title, 26.0 * s, Bold, INK);
    let name = match at {
        Some(at) => format!("{}, {} {}/{}", tr(c.name), tr("krok"), at + 1, c.steps.len()),
        None => tr(c.name).to_string(),
    };
    let room = r[2] - 100.0 * s;
    let px = k.p.fitting(room, &name, 20.0 * s, Medium, 1);
    k.p.text(r[0] + 24.0 * s, r[1] + 72.0 * s, &name, px, Medium, INK);
    let text = tr(if at.is_some() { "Wszystko jest tak, jak przed przerwą." } else { c.about });
    let px = k.p.fitting(room, text, 16.5 * s, Regular, 1);
    k.p.text(r[0] + 24.0 * s, r[1] + 98.0 * s, text, px, Regular, INK);
    let (x, y) = (r[0] + r[2] - 34.0 * s, r[1] + r[3] / 2.0);
    for d in [-1.0, 1.0] { k.p.line([x - 9.0 * s, y + d * 15.0 * s], [x + 6.0 * s, y], 4.0 * s, INK) }
    k.hit(r)
}

/// Czy dwa prostokaty zachodza na siebie; oba jako lewy, gorny, prawy i dolny brzeg.
fn meets(a: R, b: R) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Numer suwaka: pasek z boku menu.
const SIDE: u32 = 42;
/// Przycisk awaryjny. Gdy prety sa na dole, ten sam przycisk pozwala wrocic do pracy.
/// Kontrolki z karty stabilizatora.
const HAND: [&str; 5] = ["Automat stabilizatora", "Grzałki", "Prysznic", "Dopływ wody", "Upust wody"];

fn scram(k: &mut Ink, p: &mut Plant, b: R) {
    let s = k.s;
    if p.spec.magic {
        let off = p.scram.is_some();
        let t = tr(if off { "Włącz źródło" } else { "Wyłącz źródło" });
        if k.button(b, t, off) { if off { p.reset(); } else { p.trip(Trip::Manual) } }
        k.mark(b, t);
        return;
    }
    let torn = p.rocket.burst.is_some();
    let done = p.scram.is_some() || torn;
    let done = done || p.holed > 0.0;
    let back = done && p.holed == 0.0 && !p.outage && !p.lost && p.rods >= 0.98 && !p.shattered && !p.ruptured && p.dry < 1200.0 && (p.spec.engine.is_none() || p.relight());
    k.p.rect(b[0], b[1], b[2], b[3], 8.0 * s, if back { ACCENT } else if done { alpha(RED, 0.4) } else { RED });
    let t = if back { tr("Skasuj SCRAM") } else if p.holed > 0.0 { tr("Reaktor zalany") } else if torn { tr("Silnik rozerwany") } else if done && p.spec.engine.is_some() { tr("Silnik wyłączony") } else if done && p.bath.jammed && p.rods < 0.98 { tr("Pręty się zacięły") } else if done { tr("Pręty w rdzeniu") } else { "SCRAM" };
    let px = if k.p.width(t, 23.0 * s, Bold) > b[2] - 10.0 * s { 18.0 } else { 23.0 };
    k.p.center(b[0] + b[2] / 2.0, b[1] + b[3] / 2.0 + 0.39 * px * s, t, px * s, Bold, if back { INK } else { LINE });
    k.mark(b, if back { tr("Skasuj SCRAM") } else { "SCRAM" });
    if k.hit(b) || k.reached(if back { tr("Skasuj SCRAM") } else if done { "" } else { "SCRAM" }) { if back { p.reset(); } else if !torn && p.holed == 0.0 { p.trip(Trip::Manual) } }
}

fn grid(p: &mut Paint, f: R, org: V2, zoom: f32, unit: f32, s: f32) {
    // Kratka co metr, grubsza co piec.
    let step = unit * zoom;
    for axis in 0..2 {
        let (from, len) = (f[axis], f[axis + 2]);
        let mut n = ((from - org[axis]) / step).ceil() as i32;
        while org[axis] + n as f32 * step < from + len {
            let v = (org[axis] + n as f32 * step).round() + 0.5;
            let c = alpha(LINE, if n % 5 == 0 { 0.13 } else { 0.055 });
            if n % 5 == 0 || step > 9.0 * s {
                if axis == 0 { p.line([v, f[1]], [v, f[1] + f[3]], 1.0, c) } else { p.line([f[0], v], [f[0] + f[2], v], 1.0, c) }
            }
            n += 1;
        }
    }
}

/// Narzedzie, ktorym wklada sie to do zbiornika. Pompa jest zwykla pompa.

fn icon(p: &mut Paint, t: Tool, x: f32, y: f32, s: f32, c: Col) {
    let l = 2.0 * s;
    let a = 12.0 * s;
    match t {
        Tool::Pipe => {
            p.line([x - a, y - 5.0 * s], [x + a, y - 5.0 * s], l, c);
            p.line([x - a, y + 5.0 * s], [x + a, y + 5.0 * s], l, c);
        }
        Tool::Place(k) => match k {
            Kind::Vessel => p.frame(x - 8.0 * s, y - a, 16.0 * s, 2.0 * a, 8.0 * s, l, c),
            Kind::Pool => {
                p.line([x - a, y - 9.0 * s], [x - a, y + 10.0 * s], l, c);
                p.line([x + a, y - 9.0 * s], [x + a, y + 10.0 * s], l, c);
                p.line([x - a - 1.0, y + 10.0 * s], [x + a + 1.0, y + 10.0 * s], l, c);
                p.line([x - a, y - 3.0 * s], [x + a, y - 3.0 * s], l * 0.7, c);
            }
            Kind::Containment => {
                p.frame(x - a, y - a, 2.0 * a, 2.0 * a, 5.0 * s, l, c);
                p.frame(x - 4.0 * s, y - 6.0 * s, 8.0 * s, 12.0 * s, 4.0 * s, l * 0.7, c);
            }
            Kind::Wall => p.rect(x - 13.0 * s, y - 2.5 * s, 26.0 * s, 5.0 * s, 0.0, c),
            Kind::Lid => p.rect(x - 13.0 * s, y - 4.0 * s, 26.0 * s, 8.0 * s, 2.0 * s, c),
            Kind::Core => (0..4).for_each(|n| p.rect(x - 11.0 * s + n as f32 * 6.5 * s, y - 10.0 * s, 3.0 * s, 20.0 * s, 0.0, c)),
            Kind::Pump => {
                p.ring(x, y, a, l, c);
                p.tri([x + 7.0 * s, y], [x - 5.0 * s, y + 7.0 * s], [x - 5.0 * s, y - 7.0 * s], 0.0, c);
            }
            Kind::Valve | Kind::Relief => {
                p.tri([x - a, y + 7.0 * s], [x - a, y - 7.0 * s], [x, y], l, c);
                p.tri([x + a, y + 7.0 * s], [x + a, y - 7.0 * s], [x, y], l, c);
                if k == Kind::Relief { p.line([x, y], [x, y - 11.0 * s], l, c); }
            }
            Kind::Injection => {
                p.frame(x - 9.0 * s, y - a, 18.0 * s, 2.0 * a, 4.0 * s, l, c);
                p.tri([x, y + 7.0 * s], [x - 5.0 * s, y - 1.0 * s], [x + 5.0 * s, y - 1.0 * s], 0.0, c);
            }
            Kind::Diesel => {
                p.frame(x - a, y - 5.0 * s, 2.0 * a, 14.0 * s, 2.0 * s, l, c);
                p.line([x - 7.0 * s, y - 5.0 * s], [x - 7.0 * s, y - a], l, c);
                (0..3).for_each(|n| p.rect(x - 3.0 * s + n as f32 * 4.5 * s, y - 1.0 * s, 2.0 * s, 6.0 * s, 0.0, c));
            }
            Kind::Battery => {
                p.frame(x - a, y - 6.0 * s, 2.0 * a, 15.0 * s, 2.0 * s, l, c);
                p.rect(x - 8.0 * s, y - 10.0 * s, 5.0 * s, 4.0 * s, 0.0, c);
                p.rect(x + 3.0 * s, y - 10.0 * s, 5.0 * s, 4.0 * s, 0.0, c);
            }
            Kind::Accumulator => {
                p.frame(x - 8.0 * s, y - a, 16.0 * s, 2.0 * a, 8.0 * s, l, c);
                p.rect(x - 5.0 * s, y + 1.0 * s, 10.0 * s, 7.0 * s, 2.0 * s, c);
            }
            Kind::Filter => {
                p.frame(x - 9.0 * s, y - 4.0 * s, 18.0 * s, 15.0 * s, 2.0 * s, l, c);
                p.line([x + 4.0 * s, y - 4.0 * s], [x + 4.0 * s, y - a], l, c);
                (0..3).for_each(|n| p.disc(x - 5.0 * s + n as f32 * 5.0 * s, y + 4.0 * s, 1.6 * s, c));
            }
            Kind::Turbine => {
                p.line([x - a, y - 5.0 * s], [x + a, y - 11.0 * s], l, c);
                p.line([x - a, y + 5.0 * s], [x + a, y + 11.0 * s], l, c);
                p.line([x - a, y - 6.0 * s], [x - a, y + 6.0 * s], l, c);
                p.line([x + a, y - 12.0 * s], [x + a, y + 12.0 * s], l, c);
            }
            Kind::LowTurbine => {
                p.line([x - a, y - 9.0 * s], [x + a, y - 13.0 * s], l, c);
                p.line([x - a, y + 1.0 * s], [x + a, y + 5.0 * s], l, c);
                p.line([x - a, y - 10.0 * s], [x - a, y + 2.0 * s], l, c);
                p.line([x + a, y - 14.0 * s], [x + a, y + 6.0 * s], l, c);
                p.frame(x - a, y + 5.0 * s, 0.9 * a, 8.0 * s, 3.0 * s, l * 0.8, c);
            }
            Kind::Generator => {
                p.ring(x, y, a, l, c);
                p.center(x, y + 6.0 * s, "G", 17.0 * s, Bold, c);
            }
            Kind::Condenser | Kind::Exchanger => {
                p.frame(x - a, y - 9.0 * s, 2.0 * a, 18.0 * s, 2.0 * s, l, c);
                p.line([x - 6.0 * s, y - 3.0 * s], [x + a, y - 3.0 * s], l * 0.8, c);
                p.line([x - 6.0 * s, y + 3.0 * s], [x + a, y + 3.0 * s], l * 0.8, c);
            }
            Kind::Heater => {
                p.frame(x - a, y - 6.0 * s, 2.0 * a, 14.0 * s, 5.0 * s, l, c);
                p.line([x - a, y + 1.0 * s], [x + a, y + 1.0 * s], l * 0.8, c);
                p.line([x, y - 12.0 * s], [x, y - 6.0 * s], l, c);
            }
            Kind::Boiler => {
                p.frame(x - 8.0 * s, y - a, 16.0 * s, 2.0 * a, 8.0 * s, l, c);
                p.line([x - 3.0 * s, y + a], [x - 3.0 * s, y - 3.0 * s], l * 0.7, c);
                p.line([x + 3.0 * s, y + a], [x + 3.0 * s, y - 3.0 * s], l * 0.7, c);
                p.line([x - 3.0 * s, y - 3.0 * s], [x + 3.0 * s, y - 3.0 * s], l * 0.7, c);
            }
            Kind::Pressurizer => {
                p.frame(x - 6.0 * s, y - a, 12.0 * s, 2.0 * a, 6.0 * s, l, c);
                p.line([x - 6.0 * s, y], [x + 6.0 * s, y], l * 0.7, c);
            }
            Kind::Sea => {
                p.frame(x - a, y - a, 2.0 * a, 10.0 * s, 2.0 * s, l, c);
                for n in 0..2 {
                    let y = y + (4.0 + 6.0 * n as f32) * s;
                    (0..4).for_each(|m| { let x = x - a + 5.5 * s * m as f32; let d = if m % 2 == 0 { 2.0 } else { -2.0 } * s; p.line([x, y + d], [x + 5.5 * s, y - d], l, c) });
                }
            }
            Kind::Tower => {
                p.line([x - 7.0 * s, y - a], [x - 5.0 * s, y - 2.0 * s], l, c);
                p.line([x - 5.0 * s, y - 2.0 * s], [x - 10.0 * s, y + a], l, c);
                p.line([x + 7.0 * s, y - a], [x + 5.0 * s, y - 2.0 * s], l, c);
                p.line([x + 5.0 * s, y - 2.0 * s], [x + 10.0 * s, y + a], l, c);
            }
            Kind::Tank => {
                p.frame(x - a, y - 8.0 * s, 2.0 * a, 16.0 * s, 7.0 * s, l, c);
                p.line([x - 2.0 * s, y - 8.0 * s], [x - 2.0 * s, y + 8.0 * s], l * 0.7, c);
            }
            Kind::Shield => (0..3).for_each(|n| p.rect(x + (n as f32 * 6.0 - 8.0) * s, y - a, 3.5 * s, 2.0 * a, 0.0, c)),
            Kind::Reflector => {
                p.ring(x, y, a, l, c);
                (0..8).for_each(|n| { let (v, u) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos(); p.disc(x + 7.0 * s * u, y + 7.0 * s * v, 1.9 * s, c) });
            }
            Kind::Nozzle => for k in [-1.0, 1.0] {
                p.line([x - a, y + k * 5.0 * s], [x - 6.0 * s, y + k * 2.5 * s], l, c);
                p.line([x - 6.0 * s, y + k * 2.5 * s], [x + a, y + k * 11.0 * s], l, c);
            },
            Kind::Store | Kind::Crane | Kind::Supply | Kind::Yard => fuel_icon(p, k, x, y, s, c),
            Kind::Turbopump => {
                p.ring(x - 7.0 * s, y, 5.5 * s, l, c);
                p.ring(x + 7.0 * s, y, 5.5 * s, l, c);
                p.line([x - 2.0 * s, y], [x + 2.0 * s, y], 2.0 * l, c);
            }
            Kind::Joint => {
                p.line([x - a, y], [x + a, y], 2.0 * l, c);
                p.line([x, y], [x, y + a], 2.0 * l, c);
            }
        },
        Tool::Select => {}
    }
}

/// Wykres ostatnich chwil.
/// `limit`: granica, ktorej ta liczba nie moze przekroczyc. Czerwona kreska pojawia sie, gdy jest juz do niej niedaleko.
fn spark(p: &mut Paint, h: &[crate::run::Point], col: usize, r: R, c: Col, s: f32, limit: Option<f32>) {
    let h = &h[h.len().saturating_sub(240)..];
    if h.len() < 2 {
        return;
    }
    let (mut lo, mut hi) = h.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v[col]), a.1.max(v[col])));
    let limit = limit.filter(|v| hi > 0.6 * v);
    if let Some(v) = limit { (lo, hi) = (lo.min(0.5 * v), hi.max(1.05 * v)) }
    // Male wahania nie maja wygladac jak burza.
    let least = hi.abs().max(1e-3) * 0.12;
    if hi - lo < least {
        let m = (hi + lo) / 2.0;
        (lo, hi) = (m - least / 2.0, m + least / 2.0);
    }
    let n = 80.min(h.len());
    let at = |k: usize| {
        let v = h[k * (h.len() - 1) / (n - 1)][col];
        [r[0] + r[2] * k as f32 / (n - 1) as f32, r[1] + r[3] * (1.0 - (v - lo) / (hi - lo)).clamp(0.0, 1.0)]
    };
    if let Some(v) = limit {
        let y = r[1] + r[3] * (1.0 - (v - lo) / (hi - lo));
        p.line([r[0], y], [r[0] + r[2], y], 1.8 * s, RED);
    }
    for k in 1..n {
        p.line(at(k - 1), at(k), 2.4 * s, c);
    }
}

/// Co lapie pompa zamiast wody. W obiegu i w skraplaczu nad woda stoi para, a w zbiorniku i w chlodni powietrze.
fn gulp(c: Option<Circle>) -> &'static str {
    if matches!(c, Some(Circle::Feed | Circle::Recirc)) { "zasysa parę" } else { "zasysa powietrze" }
}
pub(crate) fn pump_name(c: Circle, k: &crate::plant::Spec) -> &'static str {
    match c {
        Circle::Recirc if k.gas.is_some() => "Dmuchawa helu",
        Circle::Feed => "Pompa zasilająca",
        Circle::Cool => "Pompa chłodząca",
        Circle::Basin => "Pompa basenu",
        Circle::Recirc => "Pompa obiegowa",
    }
}
pub(crate) fn role_name(r: Role) -> &'static str {
    match r {
        Role::Main => "Rura parowa",
        Role::Exhaust => "Wylot turbiny",
        Role::Feed => "Woda zasilająca",
        Role::Hot => "Ciepła woda do chłodni",
        Role::Cold => "Zimna woda z chłodni",
        Role::Relief => "Zrzut pary do wody",
        Role::Bypass => "Obejście turbiny",
        Role::Injection => "Woda awaryjna",
        Role::Reserve => "Woda spod azotu",
        Role::PoolOut => "Woda z basenu",
        Role::PoolIn => "Woda do basenu",
        Role::HotLeg => "Gorąca woda z reaktora",
        Role::ColdLeg => "Woda wraca do reaktora",
        Role::Surge => "Rura stabilizatora",
        Role::Suction => "Ciekły wodór do pompy",
        Role::Propellant => "Wodór do dyszy",
        Role::Drive => "Gaz do turbiny pompy",
        Role::Spent => "Gaz do rdzenia",
        Role::Bleed => "Para z upustu turbiny",
        Role::Cross => "Para między turbinami",
        Role::None => "Rura donikąd",
    }
}
pub(crate) fn role_about(r: Role) -> &'static str {
    match r {
        Role::Main => "Niesie parę z reaktora do turbiny.",
        Role::Exhaust => "Zużyta para spada do skraplacza. Jest tu prawie próżnia.",
        Role::Feed => "Skroplona woda wraca do reaktora. Pompa musi pokonać ciśnienie w zbiorniku.",
        Role::Hot => "Woda zabrała ciepło ze skraplacza i jedzie je oddać.",
        Role::Cold => "Ochłodzona woda wraca do skraplacza.",
        Role::Relief => "Gdy ciśnienie rośnie za bardzo, para ucieka tędy do wody i się skrapla.",
        Role::Bypass => "Gdy turbina stanie, para może ją ominąć i iść prosto do skraplacza. Decyduje o tym zawór na tej rurze: otwiera go automat albo ty.",
        Role::Injection => "Zimna woda na wypadek, gdy w reaktorze zaczyna jej brakować.",
        Role::Reserve => "Gaz wypycha tędy wodę do reaktora, gdy spadnie w nim ciśnienie.",
        Role::PoolOut => "Ciepła woda z góry basenu idzie do wymiennika.",
        Role::PoolIn => "Ochłodzona woda wchodzi nad rdzeniem, a w basenie schodzi rurą na dno. Gdy rura pęknie, przez otwór u jej góry wpada powietrze i woda przestaje uciekać.",
        Role::HotLeg => "Woda ma tu 320 °C i nie wrze, bo ściska ją 150 barów.",
        Role::ColdLeg => "Woda oddała ciepło w wytwornicy i pompa pcha ją z powrotem przez rdzeń.",
        Role::Surge => "Gdy woda w obiegu puchnie, jej nadmiar wciska się tędy do stabilizatora.",
        Role::Suction => "Wodór ma tu -253 °C. Dopóki rury są ciepłe, wrze w nich i pompa nie ma czego tłoczyć.",
        Role::Propellant => "Pompa wtłacza zimny wodór w ściankę dyszy. Chłodzi ją, a sam się ogrzewa.",
        Role::Drive => "Wodór ogrzany w dyszy i reflektorze jest już gazem i kręci turbiną pompy.",
        Role::Spent => "Gaz oddał turbinie trochę energii i wchodzi do rdzenia, gdzie ogrzeje się do 2400 °C.",
        Role::Cross => "Para zrobiła już połowę pracy i niesie krople wody. Osuszacz je wyłapie, zanim trafią na drugie łopatki.",
        Role::Bleed => "Para wychodzi z turbiny w połowie drogi i skrapla się w podgrzewaczu. Tak oddaje wodzie całe swoje ciepło, zamiast wyrzucić je w chłodni.",
        Role::None => "Te dwa przyłącza do siebie nie pasują, więc nic tędy nie płynie.",
    }
}

/// Jedno zdanie o tym, co teraz najwazniejsze.
fn story(p: &Plant) -> &'static str {
    let k = p.spec;
    let after = p.scram.is_some();
    if k.magic {
        if let Some(t) = story_magic(p) { return t }
    }
    if p.bare() < 0.02 && p.hole.is_none() && (!p.lost || matches!(p.wet.ruin, Some((crate::plant::Ruin::Speed, _)))) {
        if let Some(t) = wet::story(p) { return t }
    }
    if p.adrift && p.hung && p.speed > 1.05 { return "Generator nie oddaje już prądu, więc nic nie hamuje wału. Zacięte zawory dalej wpuszczają parę, a ona rozpędza turbinę. Przy 150% obrotów wirnik się rozerwie. Parę odetnie jeszcze główny zawór na rurze z reaktora." }
    if p.alone.is_some() {
        return if p.speed < 0.985 { "Turbina zwalnia, bo odbiorcy chcą więcej prądu, niż daje para. Podnieś moc reaktora, zanim pompy staną." }
        else if !p.streets.is_empty() { "Blok zasila siebie i obudzone dzielnice. Zawór turbiny otwiera się tyle, żeby obroty stały na 100%, a reszta pary idzie obejściem. Ta reszta to zapas dla następnych dzielnic." }
        else { "Blok zasila tylko własne pompy. Turbina bierze trochę pary, a prawie cała reszta idzie obejściem prosto do skraplacza." };
    }
    if p.outdoor > 26.0 && p.grid && p.scram.is_none() && p.back() > 0.22 && p.bare() < 0.02 && p.hole.is_none() { return "Próżnia w skraplaczu jest słaba, a upał ją pogarsza: woda z chłodni nie ostygnie poniżej temperatury powietrza. Przy 34 kPa automat odetnie turbinę. Mniejsza moc to mniej ciepła dla chłodni." }
    if p.by_stream() && p.stream < 0.97 && p.bare() < 0.02 && p.hole.is_none() { return "Pompy obiegowe zwolniły, więc woda wolniej płynie przez rdzeń i zostaje w nim więcej pary. Para gorzej spowalnia neutrony i moc spada, a pręty prawie się nie ruszają. Poniżej 45% przepływu mocy pilnują już pręty." }
    if p.outage {
        return "Reaktor jest zimny i otwarty. Pręty siedzą w rdzeniu, więc można wyjąć zużyte paliwo i włożyć świeże. Świeże daje więcej mocy, dlatego lepiej nie kłaść go obok siebie.";
    }
    if p.scram.is_none() && !p.starting && p.leak < 1.0 && p.power() < 1.5 * k.rated && p.core.pulled.is_none() {
        if p.changing.is_some() && k.gas.is_some() { return "Dołem wypadają zużyte kule, a górą dosypuje się świeże. Reaktor przez cały czas pracuje. W prawdziwym każda kula przechodzi przez złoże około piętnastu razy." }
        if p.changing.is_some() && k.heavy { return "Maszyna podjeżdża do rur, wypycha z nich zużyte wiązki i wkłada świeże, a reaktor cały czas pracuje. Naturalny uran zużywa się szybko, więc w CANDU robi się to niemal codziennie." }
        if p.changing.is_some() { return "Maszyna nad reaktorem wyjmuje zużyte paliwo i wkłada świeże, a reaktor cały czas pracuje. W RBMK każdy kanał ma własny korek, więc nie trzeba zdejmować pokrywy. W tej kolumnie moc rośnie." }
        if p.weak { return "Paliwo jest za słabe na pełną moc: zużyło się albo ma za mało uranu-235. Pręty są już wysunięte, więc nie ma czym dodać reaktywności. Potrzebne jest świeże paliwo." }
    }
    if k.gas.is_some() {
        if let Some(t) = story_pebble(p) { return t }
    }
    if k.heavy {
        if let Some(t) = story_heavy(p) { return t }
    }
    if k.primary.is_some() && k.gas.is_none() {
        if p.fire > 0.0 && p.holed == 0.0 { return "W jednej z wyrzutni pali się paliwo rakiety. Ma w sobie własny tlen, więc woda go nie zgasi. Zaraz wybuchnie." }
        if p.holed > 0.0 {
            return if p.depth >= crate::plant::DEPTH[1] { "Wrak leży na dnie. Zimne morze chłodzi rdzeń z wierzchu, ale stopiona bryła jeszcze długo jest gorąca w środku. Na dnie oceanów naprawdę leży kilka reaktorów z zatopionych okrętów." }
            else if p.blast > 0.0 { "Paliwo rakiet i zwykłe materiały wybuchowe w głowicach wybuchły i złamały okręt. Głowice nie dały wybuchu jądrowego, bo są zbudowane tak, żeby wypadek go nie wywołał." }
            else if p.exploded { "Wybuch rozerwał kadłub i do przedziału reaktora wdarło się morze. Reakcja ustała, a okręt nabiera wody i tonie. Nie był to wybuch jądrowy." }
            else { "Stopiony rdzeń przepalił stalowy kadłub. Morze zalewa przedział i gasi stop, ale okręt nabiera wody i tonie." };
        }
        if p.exploded && !k.contained { return "Wodór z płonących koszulek zebrał się pod dachem i wybuchł. Budynek stracił dach, ale to nie był wybuch jądrowy." }
        if p.exploded {
            return if p.lost { "Bez prądu nie było iskry, która wcześnie spaliłaby wodór. Zebrało się go dużo, zapalił się cały naraz i rozerwał beton. W Fukushimie też wybuchł wodór z koszulek, a nie paliwo." } else { "W ciasnej obudowie ciśnienie było już wysokie, więc płonący wodór rozerwał beton. W większej ściany by to wytrzymały." };
        }
        if p.popped { return "Wodór uszedł przez filtr do lekkiej hali nad obudową i tam wybuchł. Beton stoi, a stopiony rdzeń został w środku. Podobnie było w Fukushimie: rozleciały się budynki, a nie zbiorniki reaktorów." }
        if p.lost && !p.burned && !p.hatch && !k.ship && k.contained && p.rich() > 0.5 { return "W obudowie zbiera się wodór, a bez prądu nie ma iskry, która wcześnie by go spaliła. Otwórz upust, bo inaczej wybuchnie cały naraz i rozerwie obudowę." }
    }
    if p.fallen {
        if k.ship && p.slag_t > 1300.0 { return "Stopiony rdzeń przepalił dno zbiornika i leży na stalowym kadłubie. Za stalą jest już morze." }
        if k.tips > 0.0 { return if p.slag_t > 1300.0 { "Stopione paliwo przepaliło dolną płytę i strop i spływa do basenu pod reaktorem. Mieszanina paliwa, stali i betonu nazywa się corium. W Czarnobylu zastygła tam w kształt zwany stopą słonia." } else { "Stopione paliwo spłynęło do pomieszczeń pod reaktorem i zastygło, ale w środku długo jeszcze będzie gorące." } }
        if p.shelter.spread > 0.0 { return if p.slag_t > 1300.0 { "Stopiony rdzeń przepalił dno zbiornika i rozlewa się w misie. Cienka warstwa stygnie szybko, a materiał misy nie daje się przetopić, więc beton jest bezpieczny. Rdzenia to już nie uratuje." } else { "Stopiony rdzeń zastygł w misie pod zbiornikiem. Beton jest cały, więc nic nie wydostanie się dołem. Takie misy mają nowe reaktory, na przykład EPR i WWER-1200." } }
        return if p.slag_t > 1300.0 { "Stopiony rdzeń przepalił dno zbiornika i wgryza się w beton. Mieszanina paliwa, stali i betonu nazywa się corium. W Czarnobylu zastygła w kształt zwany stopą słonia." } else { "Stopiony rdzeń przepalił dno zbiornika. Woda pod nim ochłodziła go i zastygł, ale w środku długo jeszcze będzie gorący." };
    }
    if p.slag > 0.0 && p.slag_t > 1300.0 && p.lid[0] == 0.0 && !p.exploded {
        if p.bare() < 0.7 { return "Woda dotarła do stopionego paliwa. Gwałtownie paruje, a metal zabiera jej tlen i zostaje wodór. Pod skorupą stop stygnie bardzo powoli." }
        if p.wall < 0.8 { return "Stopione paliwo leży na dnie zbiornika i przetapia stal. Zatrzyma je tylko woda, ale zetknięcie z nią da dużo pary i wodoru." }
    }
    if p.lost && !p.exploded && !p.shattered && !p.ruptured && p.bare() < 0.02 && p.melted() == 0.0 && !p.ac() {
        if p.shelter.coil > 1.0 { return "Woda ze zbiornika na dachu chłodzi reaktor bez prądu. Para z reaktora sama płynie w górę, skrapla się w wężownicy i wraca, bo woda jest cięższa. Zbiornik powoli się wygotowuje." }
        if p.shelter.kit.roof && p.shelter.left <= 0.0 { return "Woda na dachu się skończyła. Od teraz nic nie zabiera ciepła, więc trzeba przywrócić prąd." }
        if let Some(t) = story_backup(p) { return t }
    }
    if p.shelter.rain > 0.0 && p.melted() == 0.0 && p.bare() < 0.02 { return "Z dysz pod kopułą pada zimna woda. Skrapla parę, więc ciśnienie w obudowie spada, a przy okazji zmywa jod z powietrza. Pompa natrysku potrzebuje prądu i bierze wodę z tego samego zbiornika co wtrysk." }
    if p.backup.gush > 0.0 { return "Ściśnięty azot wypycha wodę ze zbiornika do reaktora. Nie potrzeba do tego prądu ani pomp." }
    if k.ship && p.grid && p.scram.is_none() && p.leak < 1.0 && !p.tube && p.relief < 0.02 && p.dry < 400.0 && (p.power() / k.rated - p.target).abs() < 0.1 {
        return if p.recirc < 0.05 { "Pompy obiegowe stoją, a mimo to woda krąży: gorąca jest lżejsza i sama płynie w górę. Pompy to jedno z głośniejszych urządzeń na okręcie, więc bez nich trudniej go usłyszeć." }
        else if p.poisoning() > 1.15 * k.xenon[0] { "Po zmniejszeniu mocy przybywa ksenonu, który łapie neutrony. Paliwo okrętowe ma taki zapas, że pręty bez trudu to wyrównują." }
        else { "Para dzieli się między dwie turbiny. Duża przez przekładnię kręci śrubą, a mała napędza generator i daje prąd załodze oraz pompom. Skraplacze chłodzi woda morska." };
    }
    if p.spec.primary.is_some() && k.gas.is_none() {
        if let Some(t) = story_pwr(p) { return t }
    }
    if p.lost { return story_dark(p) }
    if p.exploded {
        "Wodór z płonących koszulek zebrał się pod dachem i wybuchł. Budynek stracił dach, ale to nie był wybuch jądrowy."
    } else if p.lid[0] > 0.0 && k.tips > 0.0 {
        "Moc skoczyła tak szybko, że paliwo rozpadło się w wodzie. Para rozerwała kanały i podrzuciła płytę o masie dwóch tysięcy ton. Prawdziwa do dziś stoi na sztorc w szybie. Rdzeń jest w kawałkach, a grafit płonie."
    } else if p.lid[0] > 0.0 {
        "Paliwo roztopiło się w ułamku sekundy i zamieniło wodę w parę. Ciśnienie zerwało śruby i podniosło pokrywę."
    } else if p.shattered {
        "Paliwo rozprysło się w wodzie. Reaktor sam zgasł, bo rdzenia już nie ma w jednym kawałku."
    } else if p.ruptured {
        "Zbiornik nie wytrzymał ciśnienia i pękł. Gorąca woda zamienia się w parę i zalewa obudowę."
    } else if p.dry > k.melt {
        "Rdzeń stał bez wody i się topi. Reakcja dawno ustała, topi go ciepło, które paliwo oddaje jeszcze długo po wyłączeniu."
    } else if p.dry > 1200.0 && k.zirc > 0.0 && k.clad == crate::clad::Clad::Zircon {
        "Rozgrzane koszulki paliwa palą się w parze. Powstaje przy tym wodór, a ten może wybuchnąć."
    } else if p.bare() > 0.02 && k.open && p.dry < 400.0 {
        "Rdzeń wystaje z wody i nic nie zatrzymuje promieniowania. Mały reaktor grzeje po wyłączeniu tak słabo, że wystarcza mu powietrze."
    } else if p.bare() > 0.02 {
        "Woda opadła poniżej czubka rdzenia. Odsłonięte paliwo szybko się nagrzewa. Potrzebna jest woda."
    } else if p.leak > 0.02 * k.steam.max(10.0) {
        if k.open { "Basen przecieka. Woda zejdzie tylko do wysokości dziury, a gdy przyłącze rury jest wyżej, zatrzyma się przy nim." }
        else if p.outside && k.contained { "Rura pękła poza obudową, więc para i woda uciekają do hali. Trzeba odciąć rurę zaworem i dolewać wody." }
        else if k.contained { "Z pękniętej rury ucieka para i woda. Obudowa ją zatrzymuje. To wyciek, nie wybuch: groźnie będzie dopiero, gdy zabraknie wody." }
        else { "Z pękniętej rury ucieka para i woda. Bez obudowy wszystko leci na zewnątrz." }
    } else if p.relief > 0.02 && p.backup.drop {
        "W reaktorze jest za mało wody, więc automat otworzył zawory. Ciśnienie spada, żeby wtrysk mógł jej dolać."
    } else if p.relief > 0.02 && p.blow {
        "Zawory są otwarte, więc para uchodzi z reaktora do basenu i tam się skrapla. Ciśnienie spada."
    } else if p.relief > 0.02 {
        "Ciśnienie było za duże, więc otworzył się zawór bezpieczeństwa. Para idzie do basenu i tam się skrapla."
    } else if p.injection > 0.0 {
        "Wody było za mało, dlatego ruszył wtrysk awaryjny."
    } else if p.closed > 0.5 {
        "Rura parowa jest odcięta. Para nie ma dokąd iść, więc ciśnienie zrzuca zawór bezpieczeństwa."
    } else if k.open && p.peak > 20.0 * k.rated && p.power() < 5.0 * k.rated {
        "Moc skoczyła na ułamek sekundy i sama zgasła. Gorące paliwo pochłania więcej neutronów, dlatego hamuje reakcję szybciej niż jakikolwiek pręt."
    } else if p.starved {
        "Jama jodowa. Ksenon pochłania neutrony i reaktor nie chce ruszyć, choć pręty są prawie całe wysunięte. Wyciągnięcie reszty byłoby niebezpieczne. Trzeba poczekać, aż ksenon się rozpadnie: około doby."
    } else if p.core.pulled.is_some() && !after && p.power() < 1.5 * k.rated {
        "Z jednej kolumny wyrwało pręt. Obok tego miejsca paliwo grzeje mocniej niż reszta rdzenia, choć moc całego reaktora może wyglądać zwyczajnie."
    } else if p.tilt() > 0.35 && !after && p.neutrons > 0.05 {
        "Moc uciekła na jedną stronę rdzenia. Tam wypala się ksenon, więc moc rośnie jeszcze bardziej, a po drugiej stronie ksenonu przybywa. Automat wyrównuje to pojedynczymi prętami."
    } else if p.power() > 1.5 * k.rated {
        "Moc rośnie szybciej, niż ktokolwiek zdąży zareagować."
    } else if matches!(p.scram, Some((Trip::Period, t)) if p.time - t < 1800.0) {
        "Moc rosła tak szybko, że zabezpieczenia wyłączyły reaktor, zanim zdążył się przegrzać. Ostatni kawałek drogi do reakcji trzeba przejechać prętami powoli."
    } else if after && p.xenon > 1.05 && p.time - p.scram.map_or(0.0, |s| s.1) > 1800.0 {
        "Reaktor stoi, a ksenonu przybywa. Powstaje z jodu, który został w paliwie, a nie ma neutronów, które by go wypaliły. Najwięcej będzie go po 8–10 godzinach."
    } else if after {
        "Pręty są w rdzeniu i reakcja ustała. Paliwo nadal grzeje: zaraz po wyłączeniu to ok. 6% mocy, po godzinie ok. 1%. Dlatego chłodzenie musi działać dalej."
    } else if p.starting && p.neutrons < 1.0e-4 {
        "Reaktor jest wyłączony, w rdzeniu błąka się tylko trochę neutronów. Każdy wysunięty kawałek pręta pozwala im rozmnażać się dłużej, aż reakcja zacznie podtrzymywać się sama."
    } else if p.starting && !k.open && p.vessel.s.p < 0.95 * k.pressure {
        "Reaktor grzeje wodę małą częścią mocy. Ciśnienie rośnie razem z temperaturą, a nadmiar puchnącej wody spływa upustem."
    } else if p.turbine_on && !p.grid {
        "Para rozpędza turbinę bez obciążenia. Generator można połączyć z siecią dopiero wtedy, gdy kręci się w jej rytmie."
    } else if k.open {
        if p.vessel.s.t > 60.0 { "Basen się grzeje, bo nikt nie odbiera ciepła. Wody jest dużo, więc zagotuje się dopiero po paru godzinach." }
        else if p.power() < 0.3 * k.rated { "Reaktor pracuje na małej mocy." }
        else { "Rdzeń świeci na niebiesko: elektrony lecą w wodzie szybciej niż światło w wodzie. To promieniowanie Czerenkowa. Woda chłodzi rdzeń i zatrzymuje promieniowanie." }
    } else if !p.turbine_on {
        "Turbina stoi. Para omija ją i skrapla się bez wytwarzania prądu, a automat zmniejsza moc."
    } else if p.back() > 0.2 {
        "Skraplacz jest za ciepły i traci próżnię. Para słabiej się rozpręża, więc prądu jest coraz mniej."
    } else if k.tips > 0.0 && p.power() < 0.2 * k.rated {
        "Mała moc, wyciągnięte pręty i słabnące pompy. W tym stanie każdy dodatkowy bąbel pary dodaje mocy."
    } else if k.tips > 0.0 {
        "Woda gotuje się w rurach między blokami grafitu. Walczak oddziela z niej parę dla turbiny, a pompa obok reaktora tłoczy resztę z powrotem do rur. Para skrapla się w skraplaczu i też wraca do walczaka."
    } else {
        "Paliwo gotuje wodę w rdzeniu. Para pcha turbinę, a potem trafia do skraplacza. Tam oddaje ciepło wodzie z chłodni i jako woda wraca do reaktora."
    }
}

/// Magiczne zrodlo: skad bierze sie temperatura i po co jest chlodzenie.
fn story_magic(p: &Plant) -> Option<&'static str> {
    let k = p.spec;
    let off = p.scram.is_some();
    Some(if p.bare() > 0.02 && p.fuel > 200.0 {
        "Źródło wystaje z wody. Powietrze i para prawie nie odbierają ciepła, więc źródło robi się coraz gorętsze."
    } else if k.open {
        if off { "Źródło jest wyłączone, więc nic nie grzeje." }
        else if p.vapour > 1.0e-4 { "Woda wrze i stoi na 100 °C. Całe ciepło idzie na zamianę wody w parę, a para ucieka." }
        else if p.power() < 0.03 * k.rated { "Woda i źródło mają prawie tę samą temperaturę, więc ciepło nie płynie." }
        else { "Źródło jest cieplejsze od wody, więc oddaje jej ciepło. Woda się grzeje." }
    } else if p.ruptured || p.leak > 10.0 {
        return None;
    } else if off {
        "Źródło jest wyłączone i nie grzeje. Prawdziwy rdzeń po wyłączeniu grzałby dalej."
    } else if !p.turbine_on {
        "Turbina stoi i para nie ma dokąd iść. Źródło dalej grzeje, więc ciśnienie rośnie."
    } else if p.back() > 0.2 || !p.grid {
        return None;
    } else {
        "Źródło gotuje wodę. Para pcha turbinę, w skraplaczu oddaje resztę ciepła wodzie z chłodni i jako woda wraca do zbiornika."
    })
}

/// Fukushima: co teraz grozi i co jeszcze mozna zrobic.
/// Zasilanie awaryjne: co jeszcze dziala, gdy nie ma sieci.
fn story_backup(p: &Plant) -> Option<&'static str> {
    let pwr = p.spec.primary.is_some();
    Some(if p.backup.gush > 0.0 {
        "Ściśnięty azot wypycha wodę ze zbiornika do reaktora. Nie potrzeba do tego prądu ani pomp."
    } else if p.dark && p.dc() && !p.airy() {
        "Diesel nie rusza, bo pod wodą nie ma powietrza. Prąd dają akumulatory, a para z wytwornicy sama napędza małą pompę, która dolewa do niej wodę. Włącz Wynurzenie, zanim się rozładują."
    } else if p.dark && !p.airy() {
        "Nie ma prądu: diesel nie ma pod wodą powietrza, a akumulatory nie działają. Nikt nie dolewa wody do wytwornicy pary. Włącz Wynurzenie."
    } else if p.dark && p.dc() && pwr {
        "Nie ma prądu z sieci ani z diesli. Zostały akumulatory: para z wytwornicy sama napędza małą pompę, która dolewa do niej wodę. Gdy się rozładują, wytwornica wyschnie."
    } else if p.dark && p.dc() {
        "Nie ma prądu z sieci ani z diesli. Zostały akumulatory: sterują zaworami, a para z reaktora sama napędza pompę wtrysku. To wystarczy, dopóki się nie rozładują."
    } else if p.dark && pwr {
        "Nie ma prądu i nikt nie dolewa wody do wytwornicy pary. Gdy wyschnie, zacznie gotować się woda w reaktorze."
    } else if !p.dark && p.backup.flooded {
        "Fala zalała dół elektrowni, ale zasilanie awaryjne stoi wyżej i pracuje dalej. W Fukushimie tego zabrakło."
    } else if !p.dark && pwr && p.leak < 1.0 {
        "Nie ma sieci, więc duże pompy stoją. Diesle zasilają wtrysk i małą pompę, która dolewa wodę do wytwornicy pary. Tyle wystarcza, żeby odebrać ciepło."
    } else {
        return None;
    })
}

fn story_dark(p: &Plant) -> &'static str {
    let high = p.vessel.s.p > crate::plant::HOSE[1];
    if p.exploded {
        "Wodór uciekł z obudowy pod dach i wybuchł. Tak samo było w blokach 1 i 3. To nie był wybuch jądrowy."
    } else if p.bare() > 0.02 && p.dry > 1200.0 && !p.hatch {
        "Odsłonięty rdzeń się topi, a z koszulek powstaje wodór. Upust wypuści go z obudowy w powietrze, zanim wybuchnie."
    } else if p.bare() > 0.02 && high {
        "Rdzeń wystaje z wody. Wozy strażackie pomogą dopiero po otwarciu zaworów, bo przy tym ciśnieniu nie wtłoczą ani litra."
    } else if p.bare() > 0.02 {
        "Rdzeń wystaje z wody i się rozgrzewa. Ciśnienie jest już niskie, więc wozy strażackie mogą dolewać wodę."
    } else if p.melted() > 0.01 {
        "Woda znów zakrywa rdzeń. Część paliwa się stopiła, ale dalej już się nie topi."
    } else if p.dark && p.trucks && high {
        "Wozy stoją, ale woda nie płynie: ciśnienie w reaktorze jest o wiele za duże dla ich pomp. Trzeba otworzyć zawory."
    } else if p.dark && p.trucks {
        "Wozy uzupełniają wodę, a para skrapla się w basenie. Rdzeń jest zakryty i chłodzony, choć nigdzie nie ma prądu."
    } else if p.dark && !high {
        "Ciśnienie jest niskie, ale woda powoli się wygotowuje. Podłącz wozy strażackie, zanim odsłoni się rdzeń."
    } else if p.dark {
        "Nie ma prądu, więc żadna pompa nie działa. Paliwo wygotowuje wodę, a para ucieka zaworem do basenu. Za około godzinę odsłoni się rdzeń."
    } else if p.blow {
        "Ciśnienie spadło, więc z diesli mogą pracować mocne pompy niskiego ciśnienia. Zimny i pełny reaktor łatwiej przetrwa falę."
    } else {
        "Reaktor się wyłączył, ale paliwo nadal grzeje. Nie ma sieci, diesle zasilają tylko wtrysk. Otwarcie zaworów teraz obniży ciśnienie, póki pompy zdążą dolać wody."
    }
}

/// Reaktor z kulami: dokad idzie cieplo, gdy nic nie dziala.
fn story_pebble(p: &Plant) -> Option<&'static str> {
    let k = p.spec;
    let still = p.recirc < 0.05;
    let empty = p.bed.fill < 0.2;
    let cooling = p.bed.top - p.dry > 3.0;
    Some(if p.core.scorched.contains(&true) {
        "Kule są gorętsze niż 1620 °C. Grafit się nie topi, ale otoczki ziaren paliwa zaczynają przepuszczać. To złoże daje za dużo ciepła: nie zdążyło ono dojść do ściany."
    } else if p.power() > 1.5 * k.rated {
        "Moc skoczyła, więc kule szybko się grzeją. Gorące paliwo pochłania więcej neutronów i samo hamuje reakcję."
    } else if p.leak > 0.05 && !empty {
        "Hel ucieka przez pękniętą rurę. Im go mniej, tym słabiej chłodzi, ale paliwo zostaje zamknięte w kulach."
    } else if still && cooling && p.scram.is_none() && p.bed.quiet() && !p.starting {
        "Najgorsze minęło. Przez ścianę wychodzi już więcej ciepła, niż powstaje w najgorętszych kulach. Nikt nic nie zrobił: ani człowiek, ani pompa, ani pręty."
    } else if (still || empty) && cooling && !p.starting {
        "Najgorsze minęło i kule stygną. Ciepło przechodzi z kuli na kulę, przez grafit i stal, a na końcu zabiera je woda, która sama krąży w ścianach szybu."
    } else if still && p.scram.is_none() && p.bed.quiet() && !p.starting {
        "Hel stoi, więc kule się rozgrzały i same zgasiły reakcję, choć nikt nie wsunął prętów. Teraz grzeje tylko rozpad tego, co powstało wcześniej. Temperatura rośnie coraz wolniej."
    } else if empty && !p.starting {
        "Helu już prawie nie ma. Zostało przewodzenie i świecenie jednej kuli na drugą. Będzie cieplej niż z helem, ale wąskie złoże powinno wytrzymać."
    } else if still && !p.starting && p.power() < 0.1 * k.rated {
        "Dmuchawa stoi. Paliwo nadal grzeje, a kule i grafit wchłaniają to ciepło przez wiele godzin."
    } else if still && !p.starting {
        "Dmuchawa stanęła, a reakcja jeszcze trwa. Kule szybko się grzeją i za chwilę same ją zgaszą."
    } else if p.core.pulled.is_some() && p.scram.is_none() {
        "Brakuje jednego pręta. Kule rozgrzały się trochę bardziej i tym wyrównały dodaną reaktywność."
    } else if p.scram.is_some() {
        "Pręty są wsunięte i reakcja ustała. Dmuchawa pcha hel przez gorące kule i studzi je szybciej, niż zrobiłyby to same."
    } else if p.starting && p.neutrons > 1.0e-4 && p.vessel.s.p < 0.95 * k.pressure {
        "Reaktor powoli grzeje kule, grafit i wodę w wytwornicy. To setki ton, więc potrwa to kilka godzin."
    } else if p.grid && !p.weak && !p.starved && p.leak < 0.05 && p.back() < 0.2 {
        "Hel wpada górą, przeciska się między kulami i wychodzi dołem z temperaturą 750 °C. W wytwornicy robi parę gorętszą niż w reaktorach wodnych, więc z tego samego ciepła jest więcej prądu."
    } else {
        return None;
    })
}

/// To, co dzieje sie tylko w PWR.
fn story_heavy(p: &Plant) -> Option<&'static str> {
    let b = &p.bath;
    if p.fallen || p.slag > 0.0 || p.exploded { return None }
    Some(if b.heat > 1.0 && b.level < 0.9 && b.t > 95.0 {
        "Moderator wrze i powoli go ubywa. Rury ponad jego lustrem nie mają już czym się chłodzić. Potrzebny jest prąd do chłodnicy moderatora albo wtrysk."
    } else if b.heat > 1.0 {
        "W rurach z paliwem nie ma wody, a mimo to rdzeń się nie topi. Gorące rury uginają się, dotykają zimnych rur wokół siebie i oddają ciepło moderatorowi."
    } else if b.jammed && !b.open && p.scram.is_some() && p.neutrons > 0.1 {
        "Był SCRAM, a pręty stoją. Tak zaczęła się awaria kanadyjskiego reaktora NRX w 1952 roku. Zostaje jedno wyjście: wylać moderator."
    } else if b.open || p.drained() {
        if b.open { "Ciężka woda spływa ze zbiornika. Bez niej neutrony są za szybkie i uran prawie ich nie łapie, więc reakcja gaśnie, choćby pręty stały. Tak zatrzymano NRX w 1952 roku." }
        else { "Pompy wlewają ciężką wodę z powrotem. Automat trzyma pręty w rdzeniu, dopóki zbiornik się nie napełni." }
    } else if p.leak > 5.0 && p.primary.boiling && p.scram.is_none() {
        "Woda w rurach zamienia się w parę, a moc rośnie. Zwykły reaktor by przygasł, ale tu neutrony spowalnia osobna ciężka woda, a para przestaje je łapać. Dlatego CANDU ma dwa niezależne systemy wyłączania."
    } else if p.scram.is_none() && !p.starting && p.grid && p.leak < 1.0 && !p.tube && p.relief < 0.02 && p.core.pulled.is_none() && p.tilt() < 0.35 && !p.primary.boiling {
        "Ciężka woda spowalnia neutrony i prawie ich nie łapie, więc wystarcza uran bez wzbogacania. Ta wokół rur ma przy pełnej mocy 70 °C i stoi bez ciśnienia, a druga płynie w rurach i niesie ciepło do wytwornicy."
    } else { return None })
}

fn story_pwr(p: &Plant) -> Option<&'static str> {
    let c = &p.primary;
    Some(if p.dry > p.spec.melt {
        "Rdzeń się topi. W TMI stopiła się prawie połowa, ale zbiornik i obudowa wytrzymały, a na zewnątrz wydostało się niewiele."
    } else if p.bare() > 0.02 && !p.stuck {
        "Rdzeń wystaje z wody i się rozgrzewa. Trzeba dolać wody wtryskiem awaryjnym."
    } else if p.bare() > 0.02 {
        "Rdzeń wystaje z wody i się rozgrzewa. Stabilizator nadal pokazuje, że wody jest dość. Zamknij zawór i włącz wtrysk awaryjny."
    } else if p.stuck && p.relief > 0.02 && c.boiling {
        "Wskaźnik pokazuje pełny stabilizator, a w reaktorze jest coraz więcej pary. Woda ucieka zaworem, który powinien być zamknięty. To zmyliło operatorów w Three Mile Island."
    } else if p.stuck && p.relief > 0.02 && p.scram.is_some() {
        "Reaktor się wyłączył, a ciśnienie wciąż spada. Zawór na stabilizatorze otworzył się i już się nie zamknął."
    } else if p.relief > 0.02 {
        if p.quench.burst { "Zrzut trwał za długo. Woda w zbiorniku zrzutowym przestała skraplać parę i pękła jego membrana. Teraz wszystko, co wypuszcza zawór, trafia do obudowy." }
        else if p.quench.size > 0.0 { "Ciśnienie było za duże, więc stabilizator wypuszcza parę do zbiornika zrzutowego. Tam wpada ona pod zimną wodę i się skrapla." }
        else { "Ciśnienie było za duże, więc stabilizator wypuszcza parę do basenu." }
    } else if p.leak > 5.0 && c.boiling {
        "Woda ucieka z obiegu pierwotnego. Ciśnienie spadło tak bardzo, że reszta zaczęła wrzeć. Wtrysk musi dolewać szybciej, niż ubywa."
    } else if p.tube {
        "Woda z reaktora przecieka przez pękniętą rurkę do wytwornicy, dopóki w reaktorze jest wyższe ciśnienie. Promieniotwórcza woda trafia do pary, mimo że obudowa jest cała."
    } else if p.level() < 0.15 * p.spec.level && !p.starting {
        "Wytwornica wyschła i nie odbiera ciepła. Woda w reaktorze grzeje się, puchnie i podnosi ciśnienie."
    } else if c.boiling {
        "W obiegu pierwotnym jest para, choć nie powinno jej tam być. Trzeba podnieść ciśnienie albo dolać wody."
    } else if !p.recirc_on && p.scram.is_some() && p.recirc < 0.1 {
        "Pompy stoją, a woda krąży dalej sama: gorąca unosi się do wytwornicy, a ochłodzona opada. Do odebrania ciepła po wyłączeniu to wystarcza."
    } else if p.scram.is_none() && p.core.pulled.is_none() && p.tilt() < 0.35 && p.neutrons > 1.0e-3 && (p.boron_set - p.boron).abs() > 15.0 {
        if p.boron_set < p.boron { "Do obiegu płynie czysta woda i rozcieńcza bor. Bor pochłania neutrony, więc reaktywność powoli rośnie, a pręty mogą zostać na swoim miejscu." }
        else { "Do obiegu płynie roztwór boru. Bor pochłania neutrony w całym rdzeniu równo, więc hamuje reakcję bez przesuwania prętów." }
    } else if p.scram.is_none() && !p.starting && p.grid && p.leak < 1.0 && p.core.pulled.is_none() && p.tilt() < 0.35 {
        "Woda w reaktorze ma ponad 300 °C, ale nie wrze, bo ściska ją 150 barów. W wytwornicy oddaje ciepło drugiej wodzie i dopiero ta zamienia się w parę dla turbiny."
    } else {
        return None;
    })
}

/// Wzor i podstawione liczby.
/// Aktywnosc z jednostka. Wejscie w TBq.
pub(crate) fn becquerel(v: f64) -> String {
    let (v, u) = if v < 1.0e-3 { return "0 TBq".into() } else if v < 1.0 { (v * 1000.0, "GBq") } else if v < 1000.0 { (v, "TBq") } else { (v / 1000.0, "PBq") };
    format!("{} {u}", num(v, if v < 10.0 { 1 } else { 0 }))
}

/// Gdzie jest jod-131 i jak to, co ucieklo, wypada obok prawdziwych awarii.
fn escaped(k: &mut Ink, p: &Plant, x: f32, mut y: f32, wide: f32, s: f32) -> f32 {
    let l = k.l;
    let v = p.dose.iodine(p.spec.rated);
    k.text(x, y, tr("Dokąd trafił jod-131"), 21.0, Bold, l.text);
    y += 30.0 * s;
    let names = ["W wodzie i parze reaktora", "W obudowie", "Uciekło na zewnątrz", "w tym z wylaną wodą"];
    for n in 0..4 {
        if n == 1 && !p.spec.contained { continue }
        k.text(x + if n == 3 { 16.0 * s } else { 0.0 }, y, tr(names[n]), 17.0, if n == 2 { Bold } else { Regular }, if n == 3 { l.sub } else { l.text });
        k.p.right(x + wide, y, &becquerel(v[n]), 17.0 * s, Bold, if n == 2 && p.dose.alarm[1] { RED } else { l.text });
        y += 25.0 * s;
    }
    y += 8.0 * s;
    k.text(x, y, tr("Obok prawdziwych awarii"), 17.0, Bold, ACCENT);
    y += 25.0 * s;
    // Skala liniowa: widac od razu, o ile wieksza byla ktora awaria. Caly pasek to najwieksza z nich.
    let most = crate::dose::REAL.iter().map(|r| r.1).fold(v[2], f64::max);
    let part = |v: f64| (v / most) as f32;
    let own = ("Twoja elektrownia", v[2]);
    for (n, (name, v)) in std::iter::once(own).chain(crate::dose::REAL).enumerate() {
        k.text(x, y, tr(name), 16.0, Medium, if n == 0 { l.text } else { l.sub });
        k.p.right(x + wide, y, &becquerel(v), 16.0 * s, Bold, if n == 0 { l.text } else { l.sub });
        k.p.rect(x, y + 6.0 * s, wide, 5.0 * s, 2.5 * s, l.edge);
        if part(v) > 0.002 { k.p.rect(x, y + 6.0 * s, (wide * part(v)).max(2.0 * s), 5.0 * s, 2.5 * s, if n == 0 { hex(0xC8E45A) } else { l.sub }) }
        y += 33.0 * s;
    }
    k.p.wrap(x, y + 2.0 * s, wide, tr("Pasek dwa razy dłuższy to dwa razy więcej jodu. Zwykłe tło przy ogrodzeniu to 0,1 µSv/h."), 15.5 * s, l.sub)
}

/// Moc dawki z jednostka: od tla po wnetrze zniszczonego bloku. Wejscie w uSv/h.
pub(crate) fn sievert(v: f64) -> String {
    let (v, u) = if v < 1000.0 { (v, "µSv/h") } else if v < 1.0e6 { (v / 1000.0, "mSv/h") } else { (v / 1.0e6, "Sv/h") };
    format!("{} {u}", num(v, if v < 1.0 { 2 } else if v < 10.0 { 1 } else { 0 }))
}

fn source(p: &Plant, topic: usize) -> (&'static str, String) {
    let k = p.spec;
    if k.magic && matches!(topic, 1 | 9) {
        let (v, u) = watts(p.power());
        let ua = p.power() * 1000.0 / (p.fuel - p.water_t()).max(0.01);
        return if topic == 1 || !p.by_power {
            ("Moc = przewodzenie × (temperatura źródła − temperatura wody)", format!("{} kW/°C × ({} − {}) °C = {v} {u}", num(ua, if ua < 10.0 { 3 } else { 0 }), num(p.fuel, 1), num(p.water_t(), 1)))
        } else {
            ("Temperatura źródła = temperatura wody + moc / przewodzenie. Suche źródło przewodzi dużo gorzej", format!("{} °C + {v} {u} / {} kW/°C", num(p.water_t(), 0), num(ua, if ua < 10.0 { 3 } else { 0 })))
        };
    }
    match topic {
        18 | 19 => wet::source(p, topic),
        10 => ("Woda grzeje się, dopóki nie zawrze. Na 1 °C litr potrzebuje 4,2 kJ", format!("{} l × 4,2 kJ = {} kJ/°C", num(p.vessel.water() * 1000.0, 2), num(p.vessel.water() * 4180.0, 1))),
        11 => ("Wody ubywa tylko wtedy, gdy paruje", format!("{}: {} g", tr("wyparowało"), num(p.boiled * 1000.0, 0))),
        12 => ("Ilość pary = moc / 2257 kJ, bo tyle ciepła zabiera kilogram parującej wody", { let (v, u) = watts(p.power()); format!("{v} {u} / 2257 kJ/kg = {} g/s", num(p.vapour * 1000.0, 2)) }),
        0 if k.ship => {
            let all = p.thrust + p.electric;
            ("Para oddaje energię w dwóch turbinach. Najpierw bierze swoje generator, a cała reszta idzie na wał śruby", format!("{} kg/s × {} kJ/kg = {} MW, {}: {} MW, {}: {} MW", num(p.steam, 0), num(if p.steam > 1.0e-6 { all * 1000.0 / p.steam } else { 0.0 }, 0), num(all, 1), tr("prąd"), num(p.electric, 1), tr("śruba"), num(p.thrust, 1)))
        }
        0 => {
            let fan = if p.electric > 0.0 { p.blowing() } else { 0.0 };
            let drop = if p.steam > 1.0e-6 { (p.electric + fan) * 1000.0 / p.steam } else { 0.0 };
            if k.gas.is_some() { return ("Dmuchawa helu bierze prąd z tego samego generatora, dlatego liczba na górze jest już o niego mniejsza", format!("{} kg/s × {} kJ/kg − {} MW = {} MW", num(p.steam, 0), num(drop, 0), num(fan, 1), num(p.electric, 0))) }
            ("Prąd = ilość pary × energia, którą turbina odbiera z kilograma", format!("{} kg/s × {} kJ/kg = {} MW", num(p.steam, if p.steam < 10.0 { 2 } else { 0 }), num(drop, 0), num(p.electric, if p.electric < 10.0 { 2 } else { 0 })))
        }
        1 => {
            let decay = p.residual();
            let (a, ua) = watts(p.power() - decay);
            let (b, ub) = watts(decay);
            ("Moc = rozszczepienia uranu teraz + ciepło z rozpadu ich produktów", format!("{a} {ua} + {b} {ub}. {}: {}", tr("Reaktywność"), num(p.rho * 1.0e5, 0)) + " pcm. " + &{ let (c, u) = watts(p.peak); format!("{}: {c} {u}", tr("Najwyższa moc")) })
        }
        2 if k.gas.is_some() => ("Ciśnienie gazu zależy od jego ilości i temperatury. Hel nie wrze i się nie skrapla", format!("{}: {} kg ({}%), {}–{} °C", tr("hel"), num(p.helium(), 0), num(p.bed.fill * 100.0, 0), num(p.bed.cold, 0), num(p.bed.hot, 0))),
        15 => ("Otoczki ziaren paliwa trzymają promieniotwórczość do ok. 1620 °C. Kula grzeje się, dopóki ciepło z rozpadu jest większe od tego, które od niej odchodzi", format!("{}: {} °C, {}: {} °C, {}: {} °C", tr("średnio w kulach"), num(p.fuel, 0), tr("w grafitowym murze"), num(crate::lattice::most(&p.bed.brick), 0), tr("najwięcej dotąd"), num(p.bed.top, 0))),
        16 => ("Gorąca stal świeci w podczerwieni na chłodne ściany szybu. Taka moc rośnie z czwartą potęgą temperatury, więc im goręcej, tym lepiej się chłodzi", { let (v, u) = watts(p.residual()); format!("{}: {} °C, {} MW. {}: {v} {u}", tr("ściana zbiornika"), num(p.bed.shell, 0), num(p.bed.lost, 2), tr("Paliwo wciąż daje")) }),
        17 => ("Osobny zbiornik ciężkiej wody. Zwykle grzeją go neutrony i promieniowanie, a po awarii także gorące rury z paliwem", format!("{}: {} MW", tr("ciepło z rur"), num(p.bath.heat, 1))),
        2 if k.primary.is_some() => ("Ciśnienie trzyma poduszka pary w stabilizatorze. Woda w reaktorze nie wrze, dopóki jest chłodniejsza od temperatury wrzenia przy tym ciśnieniu", format!("{} °C < {} °C", num(p.primary.t, 0), num(crate::steam::at_p(p.primary.p).t, 0))),
        7 => ("To tylko wysokość wody w stabilizatorze. Mówi, ile wody jest w reaktorze, pod warunkiem że nie ma w nim pary", format!("{}: {} m³, {}: {}%", tr("woda w całym obiegu"), num(p.primary.water, 0), tr("para w obiegu"), num(p.primary.void * 100.0, 0))),
        2 => ("Woda i para są w równowadze, więc ciśnienie zależy tylko od temperatury (tablice parowe)", format!("{} °C: {} bar", num(p.vessel.s.t, 1), num(p.vessel.s.p, 1))),
        3 => ("Poziom = objętość wody i bąbli / przekrój zbiornika", {
            let v = p.gauge() * k.area;
            format!("{} m³ / {} m² = {} m", num(v, 0), num(k.area, 1), num(p.gauge(), 1))
        }),
        4 => ("Skraplająca się para ma ciśnienie zależne tylko od temperatury. Im zimniejszy skraplacz, tym lepsza próżnia", format!("{} °C: {} kPa", num(p.condenser.s.t, 1), num(p.condenser.s.p * 100.0, 1)) + &if p.outdoor != crate::plant::MILD { format!(", {} {} °C", tr("na dworze"), num(p.outdoor, 0)) } else { String::new() } + &if p.air > 0.001 { format!(" + {} {} kPa", tr("powietrze"), num(p.air * 100.0, 0)) } else { String::new() }),
        14 => ("Opór wody rośnie z kwadratem prędkości, dlatego dwa razy szybciej to osiem razy więcej mocy. Śrubę kręci turbina przez przekładnię, która zwalnia obroty", format!("{} {kn} × {} ({} / {}) = {} {kn}", num(crate::plant::KNOTS, 0), tr("pierwiastek sześcienny z"), num(p.thrust, 1), num(k.rated * crate::plant::DRIVE, 1), num(p.pace(), 1), kn = tr("w."))),
        8 => ("Bor to pierwiastek, który łapie neutrony. Rozpuszcza się go w wodzie reaktora: im go więcej, tym słabsza reakcja. Pręty poprawiają moc szybko, a bor powoli i równo w całym rdzeniu. 1 ppm to gram boru na tonę wody", format!("{} ppm × {} pcm = {} pcm", num(p.boron, 0), num(p.absorbed() / p.boron.max(0.1) * 1.0e5, 1), num(p.absorbed() * 1.0e5, 0))),
        6 => ("Ksenon przybywa z rozpadu jodu, a ubywa go przez rozpad i pochłanianie neutronów. 100% to równowaga przy pełnej mocy", format!("{} {}%, {} {}%, {}: {} pcm", tr("jod"), num(p.iodine * 100.0, 0), tr("ksenon"), num(p.xenon * 100.0, 0), tr("zabiera reaktywność"), num(p.poisoning() * 1.0e5, 0))),
        _ => {
            let flow = k.coolant * p.cooling;
            let rise = if flow > 1.0 { p.rejected * 1000.0 / (flow * 4.18) } else { 0.0 };
            ("Ciepło = przepływ × 4,18 kJ/(kg·°C) × ochłodzenie wody", format!("{} kg/s × {} × {} °C = {} MW", num(flow, 0), num(4.18, 2), num(rise, 1), num(p.rejected, if p.rejected < 10.0 { 2 } else { 0 })))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Po wygotowaniu wody liczba boru rosnie bez konca, wiec panel podaje tylko granice.
    #[test]
    fn bor_ma_rozsadna_granice() {
        assert!(ppm(812.4) == "812 ppm" && ppm(ACID) == "4000 ppm" && ppm(40_000.0) == "ponad 4000 ppm");
    }
}
