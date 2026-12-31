//! Widok 3D w samej grze. Swiat rysuje strona (web/vr/live.js) pod plotnem, z tego samego stanu, ktory liczy gra, a gra zostawia
//! nad nim przezroczysty interfejs: te same panele, lekcje, komunikaty i SCRAM. Tu jest przelacznik 2D | 3D | VR, rzut kamery i to,
//! co idzie do strony i co z niej wraca. W goglach jest odwrotnie: gracz stoi w swiecie 3D, a cala gra lezy na tablecie, ktory trzyma w reku.

use super::*;
use crate::vr::{age, View, Vr, SINCE};
use serde::Deserialize;

/// Jak gracz patrzy na elektrownie.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Eye {
    #[default]
    Flat,
    Solid,
    Goggles,
}

/// Czy strona ma juz swiat 3D: wczytuje go dopiero przy pierwszym wejsciu.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Stage {
    #[default]
    Asleep,
    Loading(f32),
    Ready,
}

/// Rzut plaszczyzny rysunku na plotno gry, w pikselach. Liczy go kamera strony.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens(pub [f32; 9]);
impl Lens {
    /// Miejsce na plotnie; brak, gdy punkt jest za kamera.
    pub fn at(&self, p: V2) -> Option<V2> {
        let m = &self.0;
        let [x, y, w] = [0, 3, 6].map(|n| m[n] * p[0] + m[n + 1] * p[1] + m[n + 2]);
        (w > 1.0e-6).then(|| [x / w, y / w])
    }
    /// Miejsce na rysunku pod tym pikselem.
    pub fn back(&self, q: V2) -> Option<V2> {
        let m = &self.0;
        let row = |n: usize, v: f32| [m[n] - v * m[6], m[n + 1] - v * m[7], v * m[8] - m[n + 2]];
        let (a, b) = (row(0, q[0]), row(3, q[1]));
        let d = a[0] * b[1] - a[1] * b[0];
        (d.abs() > 1.0e-12).then(|| [(a[2] * b[1] - a[1] * b[2]) / d, (a[0] * b[2] - a[2] * b[0]) / d])
    }
    /// Ile pikseli ma jednostka rysunku w tym miejscu.
    fn zoom(&self, p: V2) -> f32 {
        let (Some(a), Some(b)) = (self.at([p[0] - 10.0, p[1]]), self.at([p[0] + 10.0, p[1]])) else { return 0.05 };
        ((b[0] - a[0]).hypot(b[1] - a[1]) / 20.0).max(0.02)
    }
}

/// Element pod mysza albo pod promieniem z gogli.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hit {
    id: Option<u32>,
    at: V2,
}

/// To, czym strona pozwala ruszac: przekroje, ujecia kamery i pora dnia.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Panes {
    cuts: Vec<(String, String, bool)>,
    slide: f32,
    shots: Vec<(String, String)>,
    shot: String,
    hour: String,
    /// Czy na tym urzadzeniu da sie wejsc do srodka elektrowni.
    inside: bool,
    /// Wyglad swiata z `LOOKS`; pusty, gdy strona nie umie go zmienic.
    look: String,
}

/// Dlugosc wiadomosci ze strony: patrz `App::deep_hear`.
pub const SAID: usize = 24;
/// Dlugosc wiadomosci do strony: patrz `App::deep_meta`.
pub const META: usize = 20;
/// Tyle sekund po wybuchu maly ekran nie pokazuje zadnych plakietek.
const CLEAR: f32 = 10.0;
const LOOKS: [(&str, &str); 2] = [("zwykly", "Wygląd: zwykły"), ("lowpoly", "Wygląd: low-poly")];
const HOURS: [(&str, &str); 3] = [("day", "Dzień"), ("dusk", "Zmierzch"), ("night", "Noc")];

#[derive(Default)]
pub struct Deep {
    /// Strona, w ktorej dziala gra, umie pokazac swiat pod jej plotnem.
    pub there: bool,
    pub eye: Eye,
    pub stage: Stage,
    /// Przegladarka zglasza gogle, i czy gracz wlasnie ma je na glowie.
    pub goggles: bool,
    pub worn: bool,
    /// Telefon: na raz miesci sie w jego karcie graficznej albo swiat 3D, albo widok realistyczny.
    pub frugal: bool,
    /// Przegladarka nie daje teraz karty graficznej: obraz liczy procesor (src/soft.rs).
    dim: bool,
    /// Strona trzyma teraz swiat 3D na karcie. Gasi to most, gdy powie jej, ze gracz patrzy na rysunek.
    pub awake: bool,
    /// Strona zaraz przebuduje swiat, a na telefonie trwa to chwile.
    busy: bool,
    lens: Option<Lens>,
    hit: Option<Hit>,
    panes: Panes,
    pub orders: Vec<String>,
    /// Stan dla strony, taki jak w `vr.rs`.
    pub state: Vec<f32>,
    /// Ile sekund temu cos sie stalo, osobno w kazdym bloku.
    since: [[f32; SINCE]; 2],
    born: u32,
    /// Rysunek, z ktorego strona zbudowala swiat, i jezyk, w ktorym to zrobila.
    built: Option<Plan>,
    /// Elektrownia z projektu, ktorego gracz jeszcze nie uruchomil.
    model: Option<Box<Vr>>,
    /// Mysz jest nad swiatem, a nie nad panelem.
    free: bool,
    press: Option<V2>,
    /// Otwarta karta: 0 przekroje, 1 kamera, 2 obie naraz na telefonie. I miejsca, ktore naleza do niej, a nie do swiata.
    open: Option<usize>,
    pane: Vec<R>,
    /// Ile bylo komunikatow i jaki byl ostatni: w goglach kontroler drga przy kazdym nowym.
    news: u32,
    /// Pokrywa reaktora juz zerwana i gracz o tym wie.
    torn: bool,
    told: String,
    /// Czy gracz wlasnie wybiera rure, ktora ma peknac.
    aiming: bool,
    /// Element, ktorego liczby gracz chce widziec.
    picked: Option<Hit>,
    /// Bez plakietek z liczbami.
    plain: bool,
    /// Gracz wlasnie nacisnal przycisk widoku przy wymianie paliwa; i kadr, ktory swiat ostatnio dostal.
    looked: bool,
    framed: Option<[f32; 4]>,
    /// Guziki z nastawni w swiecie 3D.
    pub(super) room: super::reach::Room,
}

impl App {
    /// Warsztat z lekcji ma tylko pojedynczy element na niby, a na pustym rysunku nie ma czego pokazac.
    pub fn deep_wanted(&self) -> bool {
        self.deep.there && self.deep.eye != Eye::Flat && self.plan.bench.is_none() && !self.magic() && !self.plan.items.is_empty()
    }
    /// Czy zamiast rysunku widac swiat 3D.
    pub fn deep(&self) -> bool {
        self.deep_wanted() && !self.deep.worn && self.deep.stage == Stage::Ready && self.deep.built.is_some() && !self.noting()
    }
    /// Gracz wybral inny sposob patrzenia. Swiat wczytuje sie wtedy, gdy jest potrzebny pierwszy raz.
    pub fn see(&mut self, eye: Eye) {
        if eye != Eye::Flat && self.plan.items.is_empty() { return self.say(tr("Na rysunku nic jeszcze nie ma.")) }
        if eye != Eye::Flat && self.dimmed() { return }
        let d = &mut self.deep;
        if eye != Eye::Goggles && d.worn { d.orders.push("leave".into()) }
        (d.eye, d.open, d.picked, d.press) = (eye, None, None, None);
        // Element wybrany z listy rysuje sie w 2D, wiec w 3D nie ma go w rece.
        if eye != Eye::Flat { (self.drawer, self.chosen, self.keeper, self.tool) = (None, None, false, Tool::Select) }
    }
    /// Przegladarka odebrala grze karte graficzna: obraz liczy procesor, a 3D i widok realistyczny czekaja na jej powrot.
    pub fn dim(&mut self, on: bool) {
        if self.deep.dim == on { return }
        if on { self.see(Eye::Flat) }
        self.deep.dim = on;
        self.message = Some(if on {
            (tr("Przeglądarka odebrała grze kartę graficzną. Schemat rysuje teraz procesor i możesz grać dalej, a karta wróci sama, zwykle po dwóch minutach.").into(), 14.0)
        } else { (tr("Karta graficzna wróciła.").into(), 4.0) });
    }
    /// Swiat 3D przepadl razem z karta gry. Nie wraca sam, bo druga awaria pod rzad zabralaby karte takze grze.
    pub fn deep_fell(&mut self) {
        self.see(Eye::Flat);
        self.message = Some((tr("Karta graficzna się zawiesiła, więc gra wróciła do 2D i trwa dalej. Do 3D możesz wejść jeszcze raz.").into(), 10.0));
    }
    /// Zdanie dla gracza, ktory chce czegos od karty, gdy jej nie ma.
    pub(super) fn dimmed(&mut self) -> bool {
        if self.deep.dim { self.say(tr("Karty graficznej na razie nie ma. Spróbuj za dwie minuty.")) }
        self.deep.dim
    }
    /// Prosto do widoku 3D, z pominieciem listy projektow.
    pub fn straight(&mut self) {
        self.menu = false;
        self.see(Eye::Solid);
    }
    /// Co strona wie o urzadzeniu: czy sa gogle, czy to telefon i czy gracz ma gogle na glowie.
    pub fn deep_device(&mut self, goggles: bool, frugal: bool, worn: bool) {
        let d = &mut self.deep;
        // Zdjecie gogli zostawia zwykly widok 3D.
        if d.worn && !worn && d.eye == Eye::Goggles { d.eye = Eye::Solid }
        (d.goggles, d.frugal, d.worn) = (goggles, frugal, worn);
    }
    /// Czy na telefonie widok realistyczny chce teraz calej karty dla siebie.
    pub fn lush(&self) -> bool {
        self.deep.frugal && self.real && !self.flat && self.run.is_some()
    }
    /// Czy widok realistyczny ma ustapic karty swiatu 3D.
    pub(super) fn yields(&self) -> bool {
        let d = &self.deep;
        d.worn || self.deep() || d.frugal && (d.awake || self.deep_wanted())
    }
    /// Wiadomosc ze strony przed kazda klatka: czy swiat jest gotowy (-1 nie da sie, 0..1 wczytuje, 2 gotowy), dwie liczby zapasu,
    /// dziewiec liczb rzutu, co jest pod mysza (0 nic, 1 element, 2 sciana), gdzie na rysunku i jego numer, klopot (1 siec, 2 przegladarka
    /// na chwile zabrala grafike, 3 nie ma jej wcale, 4 za slabe urzadzenie, 5 do gogli trzeba nacisnac jeszcze raz) i czy swiat czeka na budowe.
    pub fn deep_hear(&mut self, said: &[f32]) {
        if said.len() < SAID { return }
        let d = &mut self.deep;
        d.stage = match said[0] { v if v > 1.5 => Stage::Ready, v => Stage::Loading(v.max(0.0)) };
        d.lens = said[3..12].iter().any(|v| *v != 0.0).then(|| Lens(std::array::from_fn(|n| said[3 + n])));
        d.hit = (said[12] > 0.5).then(|| Hit { id: (said[12] < 1.5).then_some(said[15] as u32), at: [said[13], said[14]] });
        d.busy = said[17] > 0.5;
        if said[0] < 0.0 { (d.stage, d.eye) = (Stage::Asleep, Eye::Flat) }
        let why = match said[16] as u32 {
            0 => return,
            1 => "Nie udało się pobrać widoku 3D. Sprawdź połączenie z internetem i spróbuj jeszcze raz.",
            2 => "Przeglądarka na chwilę wyłączyła grafikę 3D na tej stronie. Zamknij inne karty i spróbuj za dwie minuty.",
            3 => "Ta przeglądarka nie potrafi wyświetlić grafiki 3D.",
            5 => { d.eye = Eye::Solid; "Świat 3D jest gotowy. Naciśnij VR jeszcze raz, żeby do niego wejść." }
            _ => "To urządzenie nie poradziło sobie z widokiem 3D. Zamknij inne karty i aplikacje, a potem spróbuj jeszcze raz.",
        };
        self.message = Some((tr(why).into(), 9.0));
    }
    /// Lista tego, czym strona pozwala ruszac.
    pub fn deep_panes(&mut self, json: &str) {
        if let Ok(p) = serde_json::from_str(json) { self.deep.panes = p }
    }
    /// Uklad elektrowni, gdy strona ma ja zbudowac od nowa.
    pub fn deep_plan(&mut self) -> Option<String> {
        if !self.deep_wanted() { return None }
        let same = |a: &Plan, b: &Plan| a.items == b.items && a.pipes == b.pipes && a.hull == b.hull && a.unit == b.unit;
        if self.deep.built.as_ref().is_some_and(|p| same(p, &self.plan)) { return None }
        self.deep.built = Some(self.plan.clone());
        self.deep.picked = None;
        self.deep.model = None;
        self.deep_model();
        Some(self.deep_view()?.layout().to_string())
    }
    /// W projekcie nic jeszcze nie pracuje, wiec swiat pokazuje, jak ta elektrownia bedzie dzialac.
    fn deep_model(&mut self) {
        if self.run.is_some() { return self.deep.model = None }
        if self.deep.model.is_none() { self.deep.model = Vr::new(self.plan.clone()).ok().map(Box::new) }
    }
    fn deep_view(&self) -> Option<View<'_>> {
        match &self.run {
            Some(run) => Some(View { plan: &self.plan, check: &self.check, run, still: false, since: self.deep.since[self.block] }),
            None => self.deep.model.as_ref().map(|m| m.view()),
        }
    }
    /// Nazwa i liczby elementu jako JSON.
    pub fn deep_element(&self, id: u32) -> Option<String> {
        self.deep_view()?.info(id).map(|v| v.to_string())
    }
    /// Stan elektrowni dla strony.
    pub fn deep_state(&mut self, dt: f32) {
        self.deep_model();
        if let Some(m) = &mut self.deep.model { if !self.menu { m.step(dt) } }
        let mut out = std::mem::take(&mut self.deep.state);
        if let Some(v) = self.deep_view() { v.fill(&mut out) }
        self.deep.state = out;
    }
    /// Pora dnia na dyzurze: 0 dzien, 1 zmierzch, 2 noc.
    pub(super) fn duty_hour(&self) -> Option<usize> {
        let r = self.run.as_ref()?;
        let b = Day::of(r.shift.as_ref()?, r.plant.time).bright();
        Some(if b > 0.6 { 0 } else if b > 0.12 { 1 } else { 2 })
    }
    /// Reszta tego, co strona musi wiedziec: sposob patrzenia, gestosc ekranu, pole rysunku i jego czesc wolna od kart, czy mysz jest nad swiatem,
    /// ile czasu minelo, ktore to uruchomienie, pora dnia z dyzuru (-1, gdy wybiera gracz), czy swiat jest teraz zasloniety, jezyk, ile bylo komunikatow i czy trwa awaria, ktora zdarzyla sie w nocy.
    pub fn deep_meta(&self, w: f32, h: f32, dt: f32) -> [f32; META] {
        let (f, mut c) = (self.field(w, h), self.clear(w, h));
        // Na telefonie panel suwnicy zaslania dol swiata, wiec kamera kadruje to, co zostaje nad nim.
        if self.small && self.in_hall() { c = self.stage(w, h).0 }
        // Elektrownia ma stac nad paskiem dyzuru i osia czasu, a nie za nimi.
        c[3] = (self.deep_foot(w, h) - c[1]).max(0.35 * f[3]).min(c[3]);
        let hour = self.duty_hour().map_or(-1.0, |h| h as f32);
        let still = self.run.as_ref().map_or(self.menu, |r| r.paused || self.menu || self.waiting());
        let mut m = [0.0; META];
        m[0] = self.deep.eye as u8 as f32;
        m[1] = self.dpi;
        m[2..6].copy_from_slice(&f);
        m[6..10].copy_from_slice(&c);
        m[10] = (self.deep.free && !self.menu) as u8 as f32;
        m[11] = if still { 0.0 } else { dt };
        m[12] = (self.launched * 4 + self.block as u32 * 2 + self.run.is_some() as u32) as f32;
        m[13] = hour;
        m[14] = (self.menu || self.rules) as u8 as f32;
        m[15] = english() as u8 as f32;
        m[16] = self.deep.news as f32;
        // Czarnobyl i Three Mile Island zaczely sie przed switem.
        m[17] = self.run.as_ref().is_some_and(|r| r.before_dawn()) as u8 as f32;
        m
    }
    /// Przycisk widoku przy wymianie paliwa rusza tez kamere 3D.
    pub(super) fn deep_look(&mut self) {
        self.deep.looked = true;
    }
    /// Kamera 3D pokazuje to samo, co kadr w 2D, i tak jak on idzie za hakiem, dopoki gracz sam jej nie ruszy.
    fn deep_crane(&mut self) {
        let looked = std::mem::take(&mut self.deep.looked);
        if !self.in_hall() {
            if self.deep.framed.take().is_some() { self.deep.orders.push("frame off".into()) }
            return;
        }
        // Okret w suchym doku ma inny rysunek niz ten, ktory widac w 3D.
        if !self.deep() || self.dock.is_some() || !looked && self.deep.framed.is_none() { return }
        let Some(p) = self.crane_part() else { return };
        if !looked && self.deep.framed.is_some_and(|q| (0..4).all(|n| (p[n] - q[n]).abs() < 30.0)) { return }
        self.deep.framed = Some(p);
        self.deep.orders.push(format!("frame {} {} {} {} {}", looked as u8, p[0], p[1], p[2], p[3]));
    }
    /// Zegary zdarzen ida takze w 2D, zeby swiat otwarty w trakcie wybuchu pokazal te sama jego chwile.
    pub(super) fn deep_tend(&mut self, dt: f32) {
        let d = &mut self.deep;
        if d.born != self.launched { (d.born, d.since) = (self.launched, Default::default()) }
        let other = self.twin.as_ref().and_then(|t| t.run.as_ref());
        for (n, r) in [(self.block, self.run.as_ref()), (1 - self.block, other)] {
            let Some(r) = r else { d.since[n] = Default::default(); continue };
            age(&mut d.since[n], r, dt);
        }
        // Po zerwaniu pokrywy nikt juz nie ma czego naciskac: zamiast polecenia gra mowi, co sie stalo.
        let torn = self.deep.since[self.block][2] > 0.0;
        if torn && !std::mem::replace(&mut self.deep.torn, torn) && self.lesson.is_none() && self.run.as_ref().is_some_and(|r| r.plant.spec.tips > 0.0) {
            self.message = Some((tr("Moc wymknęła się spod kontroli i para zerwała pokrywę reaktora. Chwilę później drugi wybuch rozrzucił rdzeń.").into(), 14.0));
        }
        self.deep.torn = torn;
        let text = self.news().map_or(String::new(), |m| m.0);
        if text != self.deep.told {
            self.deep.news += !text.is_empty() as u32;
            self.deep.told = text;
        }
        self.deep_crane();
        let deep = self.deep();
        // Rura, ktora ma peknac, nie moze sie chowac za sciana.
        if std::mem::replace(&mut self.deep.aiming, deep && self.breaking) != (deep && self.breaking) && self.deep.aiming {
            for c in ["walls", "containment"] { self.deep.orders.push(format!("cut {c} 1")) }
        }
        // Rysuje sie na plasko: kto wybral element z listy, wraca do rysunku.
        if deep && self.run.is_none() && self.tool != Tool::Select {
            self.deep.eye = Eye::Flat;
            self.say(tr("Elektrownię rysuje się w widoku 2D."));
        }
    }
    pub(super) fn lens(&self) -> Option<Lens> {
        self.deep.lens.filter(|_| self.deep())
    }
    /// Miejsce z rysunku na ekranie, w widoku plaskim i w 3D.
    pub(super) fn on(&self, org: V2, p: V2) -> V2 {
        match self.lens() {
            Some(l) => l.at(p).unwrap_or([-1.0e6; 2]),
            None => [org[0] + p[0] * self.zoom, org[1] + p[1] * self.zoom],
        }
    }
    /// Ile pikseli ma jednostka rysunku.
    pub(super) fn grain(&self) -> f32 {
        let e = self.plan.extent();
        self.lens().map_or(self.zoom, |l| l.zoom([(e[0] + e[2]) / 2.0, (e[1] + e[3]) / 2.0]))
    }
    /// Miejsce na rysunku pod mysza: numer pompy, element, w ktory trafil promien, a poza nimi plaszczyzna rysunku.
    pub(super) fn beneath(&self, m: V2) -> Option<V2> {
        if !self.deep() { return None }
        let near = 22.0 * self.scale;
        let chip = self.plan.items.iter().filter(|i| i.kind == Kind::Pump).map(|i| i.id).filter_map(|id| self.chip_at(id)).find(|c| { let q = self.on([0.0; 2], *c); (q[0] - m[0]).abs() < near && (q[1] - m[1]).abs() < near });
        Some(chip.or(self.deep.hit.map(|h| h.at)).or_else(|| self.deep.lens?.back(m)).unwrap_or([-1.0e6; 2]))
    }
    /// Wejscie dla swiata: przeciaganie obraca kamere, wiec klikniecie liczy sie dopiero przy puszczeniu i tylko w miejscu.
    pub(super) fn deep_input(&mut self, i: &Input, inside: bool) -> Input {
        let d = &mut self.deep;
        d.free = inside;
        let far = |a: V2| (a[0] - i.mouse[0]).hypot(a[1] - i.mouse[1]) > 5.0 * self.dpi;
        if i.pressed { d.press = inside.then_some(i.mouse) }
        if d.press.is_some_and(far) { d.press = None }
        let click = i.released && d.press.take().is_some();
        Input { pressed: click, left: false, released: i.touch && i.tap, ..i.clone() }
    }
    /// Czy mysz jest nad karta albo przyciskiem widoku 3D.
    pub(super) fn deep_over(&self, m: V2) -> bool {
        self.deep.pane.iter().any(|r| m[0] > r[0] && m[1] > r[1] && m[0] < r[0] + r[2] && m[1] < r[1] + r[3])
    }
    /// Krok lekcji, ktory robi sie tylko na plaskim rysunku.
    pub(super) fn flat_step(&self) -> bool {
        let Some(l) = self.lesson.as_ref().filter(|_| !self.menu && !self.rules) else { return false };
        use Goal::*;
        self.run.is_none() && l.step().is_some_and(|q| matches!(q.goal, Place(_) | Wall(_) | Join(..) | Fork(..) | Gear(..) | Lift(_) | Move(..) | Tune(..) | Boost(..) | Pick(..) | Drop(_) | Add(_)))
    }

    // ---- To, co widac ----------------------------------------------------------------------------------------------

    /// Ktora czesc przelacznika swieci: wczytywany widok jeszcze nie jest wybrany.
    fn seen(&self) -> Eye {
        if self.deep.worn { Eye::Goggles } else if self.deep() { Eye::Solid } else { Eye::Flat }
    }
    /// Szerokosc przelacznika, w jednostkach interfejsu.
    pub(super) fn eye_wide(&self) -> f32 {
        46.0 * if self.deep.goggles { 3.0 } else { 2.0 }
    }
    /// Przelacznik 2D | 3D | VR, zawsze w tym samym miejscu. VR jest tylko tam, gdzie zglasza je urzadzenie.
    pub(super) fn eye_switch(&mut self, k: &mut Ink, r: R) {
        let s = self.scale;
        let now = self.seen();
        let list: &[(Eye, &str)] = &[(Eye::Flat, "2D"), (Eye::Solid, "3D"), (Eye::Goggles, "VR")];
        let list = &list[..if self.deep.goggles || self.deep.worn { 3 } else { 2 }];
        let one = r[2] / list.len() as f32;
        k.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, k.l.deep);
        k.p.frame(r[0], r[1], r[2], r[3], 7.0 * s, 1.5 * s, k.l.edge);
        for (n, (eye, t)) in list.iter().enumerate() {
            let c = [r[0] + n as f32 * one, r[1], one, r[3]];
            let on = now == *eye;
            if on { k.p.rect(c[0], c[1], c[2], c[3], 7.0 * s, ACCENT) } else if k.over(c) { k.p.rect(c[0], c[1], c[2], c[3], 7.0 * s, k.l.edge) }
            // Pasek postepu przy pierwszym wejsciu.
            if let (Stage::Loading(v), true) = (self.deep.stage, self.deep.eye == *eye && *eye != Eye::Flat) {
                k.p.rect(c[0] + 5.0 * s, c[1] + c[3] - 7.0 * s, (c[2] - 10.0 * s) * v.clamp(0.04, 1.0), 4.0 * s, 2.0 * s, ACCENT);
            }
            k.p.center(c[0] + c[2] / 2.0, c[1] + c[3] / 2.0 + 6.5 * s, t, 19.0 * s, Bold, if on { INK } else { k.l.text });
            if k.hit(c) && (!on || self.deep.eye != *eye) { self.see(*eye); }
        }
    }
    /// Ile sekund minelo na telefonie w 3D od wybuchu.
    fn blast(&self) -> Option<f32> {
        let t = self.deep.since[self.block];
        (self.small && self.deep()).then(|| t[0].max(t[1]).max(t[2])).filter(|&t| t > 0.0)
    }
    /// Pierwsze sekundy po wybuchu: maly ekran nalezy do niego.
    pub(super) fn stunned(&self) -> bool {
        self.blast().is_some_and(|t| t < CLEAR)
    }
    /// Miejsce ruiny na telefonie w 3D: zadna plakietka na nim nie staje.
    pub(super) fn ruin(&self, org: V2) -> Option<R> {
        self.blast()?;
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for i in self.plan.items.iter().filter(|i| matches!(i.kind, Kind::Vessel | Kind::Core | Kind::Pool | Kind::Lid | Kind::Boiler)) {
            let e = i.bounds();
            for p in [[e[0], e[1]], [e[2], e[1]], [e[0], e[3]], [e[2], e[3]]] {
                let q = self.on(org, p);
                b = [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])];
            }
        }
        (b[0] < b[2]).then_some(b)
    }
    /// Czy plakietki z liczbami i numery pomp maja byc widoczne: w calym budynku nie ma czego podpisywac, a na malym ekranie
    /// zaslonilyby wybuch.
    pub(super) fn labelled(&self) -> bool {
        if self.stunned() { return false }
        !self.deep() || !self.deep.plain && self.deep.panes.cuts.iter().find(|c| c.0 == "walls").is_none_or(|c| c.2)
    }
    /// Przyciski widoku: na duzym ekranie stoja tam, gdzie w 2D wybor schematu i widoku realistycznego, a na telefonie jest jeden, nad rogiem swiata.
    pub(super) fn deep_tools(&mut self, k: &mut Ink, w: f32, h: f32) {
        self.deep.pane.clear();
        // W goglach te same przekroje wlacza sie na tablecie.
        let worn = self.deep.worn && self.deep.stage == Stage::Ready && !self.deep.panes.cuts.is_empty();
        if !self.deep() && !worn || self.menu || self.rules || self.drawer.is_some() { return }
        let s = self.scale;
        let c = self.clear(w, h);
        let foot = self.deep_foot(w, h);
        let was = self.deep.open;
        if self.small || worn {
            let b = [c[0] + c[2] - 104.0 * s, foot - 54.0 * s, 94.0 * s, 44.0 * s];
            if k.button(b, tr("Widok"), was.is_some()) { self.deep.open = if was.is_some() { None } else { Some(2) } }
            self.deep.pane.push(b);
            // Karta rusza dopiero klatke po przycisku, zeby to samo dotkniecie nie nacisnelo czegos na niej.
            if was.is_some() && self.deep.open.is_some() {
                // Na lezacym telefonie brakuje wysokosci, wiec karta ma dwie kolumny i stoi obok przycisku.
                if self.upright {
                    let wide = (c[2] - 20.0 * s).min(480.0 * s);
                    self.deep_card(k, [c[0] + c[2] - wide - 10.0 * s, b[1] - 10.0 * s], wide, true);
                } else {
                    let wide = (b[0] - c[0] - 20.0 * s).min(860.0 * s);
                    self.deep_card(k, [b[0] - wide - 10.0 * s, foot - 8.0 * s], wide, true);
                }
            }
        } else {
            let x = self.rail(w);
            for (n, (t, r)) in [("Przekroje", [x, 17.0 * s, 124.0 * s, 38.0 * s]), ("Kamera", [x + 130.0 * s, 17.0 * s, 144.0 * s, 38.0 * s])].into_iter().enumerate() {
                if k.button(r, tr(t), was == Some(n)) { self.deep.open = if was == Some(n) { None } else { Some(n) } }
            }
            if was.is_some() && self.deep.open.is_some() { self.deep_card(k, [x - 123.0 * s, 84.0 * s + self.strip()], 520.0 * s, false) }
            if self.deep.panes.inside && !self.deep.busy {
                let b = [c[0] + c[2] - 256.0 * s, foot - 70.0 * s, 240.0 * s, 54.0 * s];
                if k.button(b, tr("Wejdź do środka"), true) { self.deep.orders.push("inside".into()) }
                self.deep.pane.push(b);
            }
        }
        if self.deep.busy {
            let t = tr("Buduję elektrownię…");
            let wide = k.p.width(t, 21.0 * s, Bold) + 48.0 * s;
            let (x, y) = (c[0] + (c[2] - wide) / 2.0, c[1] + 0.42 * c[3]);
            k.p.rect(x, y, wide, 54.0 * s, 9.0 * s, alpha(INK, 0.92));
            k.p.center(x + wide / 2.0, y + 34.0 * s, t, 21.0 * s, Bold, ACCENT);
        }
        if self.flat_step() && !worn { self.flat_bar(k, c, foot) }
    }
    /// Czy w 3D otwarta karta zajmuje miejsce, w ktorym stalaby lista alarmow.
    pub(super) fn deep_carded(&self) -> bool {
        self.deep() && (self.deep.open.is_some() || self.deep.picked.is_some() || self.stunned())
    }
    /// To, do czego siega lista alarmow nad swiatem: pod nia zostaja przyciski widoku i pasek o kroku lekcji.
    pub(super) fn deep_floor(&self, w: f32, h: f32) -> f32 {
        self.deep_foot(w, h) - if self.flat_step() { 130.0 } else { 80.0 } * self.scale
    }
    /// Dolna krawedz swiata, ktorej nie zaslania pasek dyzuru ani os czasu.
    fn deep_foot(&self, w: f32, h: f32) -> f32 {
        let (s, c) = (self.scale, self.clear(w, h));
        let low = self.helm(w, h).map_or(c[1] + c[3], |b| b[1]);
        // Na duzym ekranie pod swiatem lezy os czasu, a w czasie dyzuru, rozruchu i odbioru nad nia jeszcze wykres.
        let line = match &self.run {
            Some(r) if r.steps.is_some() || r.exam.is_some() || r.shift.is_some() && !self.small => if self.small { 140.0 } else { 280.0 },
            Some(r) if r.bench.is_none() && !self.small => 118.0,
            _ => 0.0,
        };
        low.min(c[1] + c[3]) - line * s
    }
    /// Lekcja kaze cos narysowac: w swiecie 3D sie tego nie zrobi, a stad jest do rysunku jedno klikniecie.
    fn flat_bar(&mut self, k: &mut Ink, c: R, foot: f32) {
        let s = self.scale;
        let (t, go) = (tr("Ten krok robi się na rysunku."), tr("Wróć do 2D"));
        let (a, b) = (k.p.width(t, 18.0 * s, Medium), k.p.width(go, 19.0 * s, Medium) + 36.0 * s);
        let wide = a + b + 46.0 * s;
        let r = [c[0] + (c[2] - wide) / 2.0, foot - if self.small { 122.0 } else { 90.0 } * s, wide, 58.0 * s];
        k.p.rect(r[0], r[1], r[2], r[3], 9.0 * s, alpha(INK, 0.95));
        k.p.frame(r[0], r[1], r[2], r[3], 9.0 * s, 1.5 * s, k.l.edge);
        k.text(r[0] + 18.0 * s, r[1] + 36.0 * s, t, 18.0, Medium, LINE);
        let b = [r[0] + r[2] - b - 9.0 * s, r[1] + 8.0 * s, b, 42.0 * s];
        if k.button(b, go, false) { self.see(Eye::Flat) }
        k.pulse_plain(b);
        self.deep.pane.push(r);
    }
    /// Karta pod przyciskiem albo, gdy `up`, nad nim: przekroje, ujecia kamery, pora dnia i plakietki z liczbami.
    fn deep_card(&mut self, k: &mut Ink, at: V2, wide: f32, up: bool) {
        let s = self.scale;
        let p = self.deep.panes.clone();
        // W goglach gracz sam jest kamera.
        let worn = self.deep.worn;
        let (cuts, shots) = (self.deep.open != Some(1), self.deep.open != Some(0) && !worn);
        let duty = self.run.as_ref().is_some_and(|r| r.shift.is_some());
        let hours = (shots || worn) && !p.hour.is_empty() && !duty;
        let (row, gap, pad) = (44.0 * s, 8.0 * s, 16.0 * s);
        // Kolumny: przekroje i kamera obok siebie albo jedna pod druga.
        let pair = cuts && shots && wide > 700.0 * s;
        let col = if pair { (wide - 3.0 * pad) / 2.0 } else { wide - 2.0 * pad };
        let two = (col - gap) / 2.0;
        let lines = |n: usize| n.div_ceil(2) as f32 * (row + gap);
        let title = 34.0 * s;
        let one = if cuts { title + lines(p.cuts.len()) + row + gap + 62.0 * s } else { 0.0 };
        // Na malym ekranie wejscie do srodka jest w tej karcie, a na duzym ma wlasny przycisk nad swiatem.
        let walk = shots && up && p.inside;
        // W goglach zmiana wygladu zdjelaby je graczowi z glowy.
        let looks = shots && !p.look.is_empty();
        let two_ = if shots { title + lines(p.shots.len()) + row + gap } else { 0.0 } + if walk { row + gap } else { 0.0 } + if hours { row + gap } else { 0.0 } + if looks { row + gap } else { 0.0 };
        let tall = if pair { one.max(two_) } else { one + two_ } + 2.0 * pad - gap;
        let mut y = if up { (at[1] - tall).max(self.field(self.wide, self.high)[1] + 4.0 * s) } else { at[1] };
        let area = [at[0], y, wide, tall];
        k.p.rect(area[0], area[1], area[2], area[3], 11.0 * s, alpha(INK, 0.96));
        k.p.frame(area[0], area[1], area[2], area[3], 11.0 * s, 1.5 * s, k.l.edge);
        self.deep.pane.push(area);
        let mut x = at[0] + pad;
        y += pad;
        let top = y;
        let cell = |x: f32, y: f32, n: usize| [x + (n % 2) as f32 * (two + gap), y + (n / 2) as f32 * (row + gap), two, row];
        if cuts {
            k.text(x, y + 18.0 * s, tr("Przekroje"), 18.0, Medium, WORK.sub);
            y += title;
            for (n, (key, name, on)) in p.cuts.iter().enumerate() {
                if k.button(cell(x, y, n), name, *on) { self.deep.orders.push(format!("cut {key} {}", !on as u8)) }
            }
            y += lines(p.cuts.len());
            if k.button(cell(x, y, 0), tr("Wszystko całe"), false) { self.deep.orders.push("all 0".into()) }
            if k.button(cell(x, y, 1), tr("Wszystko w przekroju"), false) { self.deep.orders.push("all 1".into()) }
            y += row + gap;
            if let Some(v) = k.slider(900, &mut self.drag, x, y + 20.0 * s, col, tr("Miejsce cięcia"), "", p.slide) { self.deep.orders.push(format!("slide {v:.4}")) }
            y += 62.0 * s;
        }
        if pair { (x, y) = (x + col + pad, top) }
        if shots {
            k.text(x, y + 18.0 * s, tr("Kamera"), 18.0, Medium, WORK.sub);
            y += title;
            for (n, (key, name)) in p.shots.iter().enumerate() {
                if k.button(cell(x, y, n), name, *key == p.shot) { self.deep.orders.push(format!("shot {key}")) }
            }
            y += lines(p.shots.len());
        }
        if walk {
            if k.button([x, y, col, row], tr("Wejdź do środka"), true) { self.deep.orders.push("inside".into()) }
            y += row + gap;
        }
        if hours {
            let one = (col - 2.0 * gap) / 3.0;
            for (n, (key, name)) in HOURS.into_iter().enumerate() {
                if k.button([x + n as f32 * (one + gap), y, one, row], tr(name), p.hour == key) { self.deep.orders.push(format!("hour {key}")) }
            }
            y += row + gap;
        }
        if looks {
            for (n, (key, name)) in LOOKS.into_iter().enumerate() {
                if k.button(cell(x, y, n), tr(name), p.look == key) && p.look != key { self.deep.orders.push(format!("look {key}")) }
            }
            y += row + gap;
        }
        if shots {
            if k.button([x, y, col, row], tr("Liczby na elementach"), !self.deep.plain) { self.deep.plain = !self.deep.plain }
        }
    }
    /// Nazwa i liczby elementu, na ktory gracz patrzy, i karta tego, w ktory kliknal.
    pub(super) fn deep_info(&mut self, k: &mut Ink) {
        let s = self.scale;
        let under = self.deep.hit.filter(|_| self.deep.free);
        let click = k.i.click();
        if click { self.deep.picked = under.filter(|h| h.id.is_some() && self.deep.picked.is_none_or(|p| p.id != h.id)) }
        let info = |h: Hit| h.id.and_then(|id| self.deep_view()?.info(id));
        let word = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_string();
        let rows = |v: &serde_json::Value| -> Vec<(String, String)> { v["rows"].as_array().into_iter().flatten().map(|r| (word(&r[0]), word(&r[1]))).collect() };
        if let Some(h) = self.deep.picked {
            let (Some(v), Some(q)) = (info(h), self.deep.lens.and_then(|l| l.at(h.at))) else { return };
            let list = rows(&v);
            let wide = 330.0 * s;
            let mut tall = (56.0 + 30.0 * list.len() as f32) * s;
            let about = word(&v["about"]);
            if list.is_empty() { tall += 64.0 * s }
            let f = self.field(self.wide, self.high);
            let x = (q[0] + 40.0 * s).min(f[0] + f[2] - wide - 12.0 * s).max(f[0] + 12.0 * s);
            let y = (q[1] - tall - 30.0 * s).max(f[1] + 70.0 * s).min(f[1] + f[3] - tall - 70.0 * s);
            k.p.line(q, [x + 14.0 * s, y + tall - 14.0 * s], 2.0 * s, ACCENT);
            k.p.disc(q[0], q[1], 5.0 * s, ACCENT);
            k.p.rect(x, y, wide, tall, 9.0 * s, alpha(INK, 0.95));
            k.p.frame(x, y, wide, tall, 9.0 * s, 1.5 * s, k.l.edge);
            k.name(x + 18.0 * s, y + 33.0 * s, &word(&v["name"]), 20.0, wide - 36.0 * s, ACCENT);
            if list.is_empty() { k.p.wrap(x + 18.0 * s, y + 60.0 * s, wide - 36.0 * s, &about, 16.5 * s, LINE); }
            for (n, (a, b)) in list.iter().enumerate() {
                let y = y + (62.0 + 30.0 * n as f32) * s;
                k.p.right(x + wide - 18.0 * s, y, b, 18.0 * s, Bold, LINE);
                let free = wide - 42.0 * s - k.p.width(b, 18.0 * s, Bold);
                k.name(x + 18.0 * s, y, a, 17.0, free, WORK.sub);
            }
            return;
        }
        if k.i.touch { return }
        let Some(h) = under else { return };
        match info(h) {
            Some(v) => { let t = rows(&v).iter().take(2).map(|(a, b)| format!("{a}: {b}")).collect::<Vec<_>>().join("   "); self.tip(k, &word(&v["name"]), &t, false) }
            None if h.id.is_none() => self.tip(k, tr("Ściana budynku"), tr("Zdejmij ją w „Przekrojach”, żeby zajrzeć do środka."), false),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rzut i jego odwrotnosc zgadzaja sie takze przy kamerze patrzacej z ukosa.
    #[test]
    fn rzut_tam_i_z_powrotem() {
        let l = Lens([1.2, 0.1, 300.0, -0.2, 0.9, 150.0, 2.0e-4, -1.0e-4, 1.0]);
        for p in [[0.0, 0.0], [500.0, -200.0], [-800.0, 640.0], [1200.0, 90.0]] {
            let q = l.back(l.at(p).unwrap()).unwrap();
            assert!((q[0] - p[0]).hypot(q[1] - p[1]) < 0.05, "{p:?} {q:?}");
        }
        assert!(l.at([-9000.0, 0.0]).is_none(), "za kamera nic nie widac");
    }

    /// Gra na stronie, ktorej swiat jest juz gotowy.
    fn solid(fuel: Fuel) -> App {
        let mut a = App::new();
        a.folder = std::env::temp_dir().join(format!("elektrownia-swiat-{}-{fuel:?}", std::process::id()));
        a.open(Plan::ready(fuel));
        a.deep.there = true;
        a.see(Eye::Solid);
        a
    }
    fn ready() -> [f32; SAID] {
        let mut said = [0.0; SAID];
        said[0] = 2.0;
        said[3..12].copy_from_slice(&[1.0, 0.0, 800.0, 0.0, 1.0, 450.0, 0.0, 0.0, 1.0]);
        said
    }
    fn go(a: &mut App, i: &mut Input) {
        a.frame(i, 1600.0, 900.0, 0.016);
        i.settle();
    }

    /// "Noc w Czarnobylu" jest noca takze w swiecie 3D w grze, a po zerwaniu pokrywy polecenie "Nacisnij SCRAM" znika.
    #[test]
    fn noc_w_czarnobylu_jest_noca() {
        let mut a = solid(Fuel::Rbmk);
        let mut i = Input::default();
        a.start();
        go(&mut a, &mut i);
        assert_eq!(a.deep_meta(1600.0, 900.0, 0.016)[17], 0.0);
        a.run.as_mut().unwrap().night();
        a.message = Some((tr("Tak wyglądał reaktor chwilę przed katastrofą. Naciśnij SCRAM.").into(), 9.0));
        go(&mut a, &mut i);
        assert_eq!(a.deep_meta(1600.0, 900.0, 0.016)[17], 1.0);
        assert!(a.message.as_ref().unwrap().0.contains("SCRAM"));
        a.run.as_mut().unwrap().plant.lid[0] = 0.5;
        go(&mut a, &mut i);
        let said = a.message.clone().unwrap().0;
        assert!(said.contains("pokrywę") && !said.contains("SCRAM"), "{said}");
        a.message = None;
        go(&mut a, &mut i);
        assert!(a.message.is_none(), "mowi sie to raz");
    }

    /// Oba wyglady swiata stoja w karcie kamery na komputerze i na telefonie, a nacisniecie drugiego wysyla stronie rozkaz. Strona, ktora wygladu nie zmieni, przyciskow nie dostaje.
    #[test]
    fn wyglad_swiata_przelacza_sie_z_karty_kamery() {
        for (wide, high, dpi, open) in [(1600.0, 900.0, 1.0, 1), (1080.0, 1848.0, 2.8125, 2)] {
            let mut a = solid(Fuel::Pwr);
            a.dpi = dpi;
            a.deep_hear(&ready());
            a.deep_plan();
            let mut card = |look: &str| {
                a.deep_panes(&format!(r#"{{"shots":[["side","Z boku"]],"hour":"day","look":"{look}"}}"#));
                a.deep.open = Some(open);
                a.frame(&Input { mouse: [-1.0e6; 2], ..Default::default() }, wide, high, 0.016);
                let area = *a.deep.pane.iter().max_by(|a, b| a[3].total_cmp(&b[3])).unwrap();
                let mut said = std::collections::BTreeSet::new();
                for n in 0..(area[3] / 10.0) as usize {
                    for x in [0.25, 0.75] {
                        a.deep.open = Some(open);
                        a.deep.orders.clear();
                        let mouse = [area[0] + area[2] * x, area[1] + 5.0 + 10.0 * n as f32];
                        a.frame(&Input { mouse, pressed: true, left: true, ..Default::default() }, wide, high, 0.016);
                        said.extend(a.deep.orders.iter().filter(|o| o.starts_with("look")).cloned());
                    }
                }
                (area[3], said.into_iter().collect::<Vec<_>>())
            };
            let (whole, said) = card("zwykly");
            assert_eq!(said, ["look lowpoly"], "{wide}");
            assert_eq!(card("lowpoly"), (whole, vec!["look zwykly".into()]), "{wide}");
            let (less, said) = card("");
            assert!(less < whole && said.is_empty(), "{wide}: {said:?}");
        }
    }

    /// W waskim oknie przyciski widoku nie leza na przelaczniku Projekt / Praca, a po lewej zostaje miejsce na nazwe.
    #[test]
    fn gorny_pasek_miesci_sie_w_waskim_oknie() {
        let mut a = solid(Fuel::Bwr);
        for full in [None, Some(false)] {
            a.full = full;
            for w in (1100..=1920).step_by(20) {
                a.frame(&Input::default(), w as f32, 900.0, 0.016);
                let (s, w) = (a.scale, w as f32);
                assert!(!a.small && a.middle(w) + 150.0 * s < a.rail(w) - 8.0 * s && a.middle(w) - 150.0 * s > 700.0 * s, "{w} {full:?}");
                assert!(w < 1300.0 || (a.middle(w) - w / 2.0).abs() < 1.0, "{w}: na szerokim ekranie zostaje na srodku");
            }
        }
    }

    /// Swiat widac dopiero, gdy strona go zbudowala, a do tego czasu gracz widzi rysunek.
    #[test]
    fn swiat_pojawia_sie_dopiero_gotowy() {
        let mut a = solid(Fuel::Bwr);
        assert!(a.deep_wanted() && !a.deep());
        let mut half = [0.0; SAID];
        half[0] = 0.5;
        a.deep_hear(&half);
        assert!(!a.deep() && a.deep.stage == Stage::Loading(0.5));
        a.deep_hear(&ready());
        assert!(!a.deep(), "strona nie dostala jeszcze ukladu");
        assert!(a.deep_plan().is_some_and(|t| t.starts_with('{')));
        assert!(a.deep());
        assert!(a.deep_plan().is_none(), "ten sam rysunek nie buduje sie drugi raz");
        a.see(Eye::Flat);
        assert!(!a.deep_wanted());
        // Klopot strony odsyla do rysunku i mowi dlaczego.
        a.see(Eye::Solid);
        let mut bad = [0.0; SAID];
        (bad[0], bad[16]) = (-1.0, 3.0);
        a.deep_hear(&bad);
        assert!(!a.deep_wanted() && a.message.is_some());
    }
    /// Wybuch na telefonie przez dziesiec sekund nie ma na sobie zadnej plakietki, a potem omijaja one reaktor.
    #[test]
    fn plakietki_nie_zaslaniaja_wybuchu() {
        for (wide, high, dpi) in [(1080.0, 1848.0, 2.8125), (1600.0, 900.0, 1.0)] {
            let mut a = solid(Fuel::Rbmk);
            a.dpi = dpi;
            a.deep_hear(&ready());
            a.deep_plan();
            a.start();
            let mut i = Input { mouse: [-1.0e6; 2], ..Default::default() };
            let mut go = |a: &mut App, n: usize| for _ in 0..n { a.frame(&i, wide, high, 0.1); i.settle() };
            go(&mut a, 3);
            let org = a.origin(wide, high);
            assert!(a.deep() && a.labelled() && a.ruin(org).is_none());
            a.run.as_mut().unwrap().plant.exploded = true;
            go(&mut a, 90);
            let small = dpi > 2.0;
            assert_eq!(a.small, small);
            assert_eq!(a.labelled(), !small, "9 s po wybuchu");
            go(&mut a, 20);
            assert!(a.labelled(), "11 s po wybuchu");
            assert_eq!(a.ruin(org).is_some(), small);
        }
    }
    /// Element trzymany w rece rysuje sie w 2D: wejscie w 3D go odklada, a wybranie nastepnego z listy wraca do rysunku.
    #[test]
    fn rysuje_sie_w_dwoch_wymiarach() {
        let mut a = solid(Fuel::Bwr);
        a.deep_hear(&ready());
        a.deep_plan();
        a.see(Eye::Flat);
        a.tool = Tool::Place(Kind::Pump);
        a.see(Eye::Solid);
        let mut i = Input::default();
        go(&mut a, &mut i);
        assert!(a.deep() && a.tool == Tool::Select);
        a.tool = Tool::Place(Kind::Pump);
        go(&mut a, &mut i);
        assert!(!a.deep_wanted() && a.message.is_some());
    }
    /// Zegar zerwanej pokrywy nie cofa sie, gdy pokrywa opadnie: inaczej swiat powtarzalby wybuch po kazdym powrocie z 2D.
    #[test]
    fn zegary_zdarzen_ida_tez_w_dwoch_wymiarach() {
        let mut a = solid(Fuel::Rbmk);
        a.see(Eye::Flat);
        a.start();
        let mut i = Input::default();
        go(&mut a, &mut i);
        assert_eq!(a.deep.since[a.block], [0.0; SINCE]);
        a.run.as_mut().unwrap().plant.lid[0] = 0.5;
        a.deep_tend(1.0);
        a.run.as_mut().unwrap().plant.lid[0] = 0.0;
        a.deep_tend(1.0);
        assert!((a.deep.since[a.block][2] - 2.0).abs() < 1.0e-4, "{:?}", a.deep.since);
        a.run.as_mut().unwrap().paused = true;
        a.deep_tend(1.0);
        assert!(a.deep.since[a.block][2] < 2.001, "pauza zatrzymuje zegar");
        a.start();
        a.deep_tend(1.0);
        assert_eq!(a.deep.since[a.block], [0.0; SINCE], "nowe uruchomienie zaczyna od zera");
    }
    /// Zdjecie gogli zostawia widok 3D, a wejscie do gogli, na ktore przegladarka nie pozwolila, mowi, co zrobic.
    #[test]
    fn gogle_zdjete_i_odmowione() {
        let mut a = solid(Fuel::Pwr);
        a.deep_hear(&ready());
        a.deep_plan();
        a.see(Eye::Goggles);
        a.deep_device(true, false, true);
        assert!(!a.deep() && a.yields(), "w goglach gra jest zwyklym rysunkiem na tablecie");
        a.deep_device(true, false, false);
        assert!(a.deep.eye == Eye::Solid && a.deep());
        a.see(Eye::Goggles);
        let mut said = ready();
        said[16] = 5.0;
        a.deep_hear(&said);
        assert!(a.deep.eye == Eye::Solid && a.message.as_ref().is_some_and(|m| m.0.contains("VR")));
    }
    /// Na telefonie swiat 3D i widok realistyczny nie trzymaja karty naraz.
    #[test]
    fn telefon_ma_jedna_karte_na_dwa_widoki() {
        let mut a = solid(Fuel::Bwr);
        a.deep_device(false, true, false);
        a.see(Eye::Flat);
        a.start();
        (a.real, a.flat, a.deep.awake) = (true, false, true);
        assert!(a.lush() && a.yields(), "swiat jeszcze trzyma karte, wiec widok realistyczny czeka");
        a.deep.awake = false;
        assert!(!a.yields());
        a.see(Eye::Solid);
        assert!(a.yields());
    }
    /// Bez karty gra zostaje w 2D i mowi dlaczego, a po jej powrocie znow wpuszcza do 3D i widoku realistycznego.
    #[test]
    fn bez_karty_zostaje_schemat() {
        let mut a = solid(Fuel::Bwr);
        a.deep_hear(&ready());
        a.deep_plan();
        a.start();
        a.dim(true);
        assert!(!a.deep_wanted() && a.message.is_some());
        for eye in [Eye::Solid, Eye::Goggles] {
            a.message = None;
            a.see(eye);
            assert!(!a.deep_wanted() && a.message.is_some());
        }
        a.show(true);
        assert!(!a.real);
        a.view();
        assert!(a.visit.is_none());
        a.dim(false);
        a.see(Eye::Solid);
        assert!(a.deep_wanted());
        // Zawieszona karta, ktora od razu wrocila: 3D czeka na decyzje gracza.
        a.deep_fell();
        assert!(!a.deep_wanted() && a.message.is_some());
    }
}
