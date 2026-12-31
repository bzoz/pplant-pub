//! Widok 3D: uklad elektrowni i stan modelu dla strony `web/vr`. Bez rysowania i bez karty graficznej.
//!
//! Uklad (`Vr::layout`) idzie raz jako JSON, a stan (`Vr::state`) w kazdej klatce jako jedna tablica f32.
//! Kolejnosc liczb w tablicy: `HEAD` liczb wspolnych, po `PART` na element, po `TUBE` na rure, a na koncu siatka rdzenia:
//! po `CELL` na komorke (kolumnami od lewej, w kolumnie od dolu) i glebokosc preta w kazdej kolumnie. Za nimi, od miejsca
//! podzielnego przez cztery, lezy hala paliwa (`vr_hall`), a po niej przeplyw [kg/s] w kazdej rurze i w obiegu reaktora.

use crate::app::{num, pump_name, role_about, role_name};
use crate::flow::Sight;
use crate::fluid::{Fill, Flow, DRY, SHUT};
use crate::fx::Fx;
use crate::order::ORDERS;
use crate::plan::{Check, Fuel, Item, Kind, Pipe, Plan, Role, V2};
use crate::plant::quench::{Quench, WARM};
use crate::plant::{Break, Circle, Extra, Plant, Ruin, Source, Trip, Wires, STREETS};
use crate::run::Run;
use crate::scene::{bends, bore, casing, curve, drip, ducts, mouth, reach, separator, sump, warmth, width, SKIN};
use crate::tr::tr;
use serde_json::{json, Value};
use Kind::*;

/// Karta czyta stan po cztery liczby naraz, wiec kazdy kawalek tablicy zaczyna sie w miejscu podzielnym przez cztery; za ostatnia wspolna liczba zostaje zapas.
pub const HEAD: usize = 100;
const _: () = assert!(HEAD % 4 == 0 && PART % 4 == 0 && TUBE % 4 == 0 && CELL == 4);
pub const PART: usize = 8;
pub const TUBE: usize = 12;
/// Zbiornik zrzutowy PWR nie jest elementem projektu, ale makieta, karta i tablica widza go jak element. Jego stan lezy na koncu wspolnych liczb.
const TUB: u32 = u32::MAX - 70;
const TUB_AT: usize = HEAD - PART;
/// Numer goracego kolektora CANDU w makiecie; zimny ma o jeden mniejszy.
const HEADER: u32 = u32::MAX - 40;
/// Czesci bloku RBMK, ktore w makiecie maja wlasne liczby: walczak, pompa obiegowa, basen i zawor.
const UNIT4: u32 = u32::MAX - 60;
pub const CELL: usize = 4;

/// Gotowe projekty w kolejnosci z menu: najpierw duze elektrownie.
pub const READY: [Fuel; 9] = [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy, Fuel::Pebble, Fuel::Pool, Fuel::Test, Fuel::Sub, Fuel::Rocket];

/// Ile elektrowni jest do wyboru: gotowce, a za nimi najwieksza elektrownia ze zlecen.
pub const COUNT: usize = READY.len() + 1;
fn pick(n: usize, hall: bool) -> Option<Plan> {
    let mut p = if n == READY.len() { crate::order::large() } else { Plan::preset(*READY.get(n)?) };
    if hall { crate::refuel::furnish(&mut p); }
    Some(p)
}

/// Projekt z zapisu gry. W kopii roboczej stoi nad nim wiersz z adresem oryginalu, a w zaliczonym zleceniu pod nim elektrownia, z ktorej urosl.
fn read(text: &str) -> Option<Plan> {
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    // Adres to null albo opis bez elementow. Uszkodzonego pierwszego wiersza nie zastepuje dawna elektrownia z drugiego.
    let address = serde_json::from_str::<Value>(first).is_ok_and(|v| v.get("items").is_none());
    Plan::load(text).or_else(|_| Plan::load(if address { rest } else { first })).ok()
}
/// Tu gra odklada to, co gracz ma wlasnie na rysunku, gdy otwiera widok 3D.
pub const DRAWN: &str = "widok-3d.txt";

/// Zapis gry na liste do wyboru: rodzaj, kolejnosc i nazwa. Brak oznacza plik, ktorego gra tez nie pokazuje.
pub fn entry(file: &str, text: &str) -> Option<Value> {
    let file = file.rsplit('/').next()?;
    let plan = read(text).filter(|p| !p.items.is_empty());
    if let Some((n, o)) = ORDERS.iter().enumerate().find(|(_, o)| o.done_file() == file) {
        let name = tr(o.name);
        return Some(json!({ "kind": "order", "at": n, "name": if plan.is_some() { name.into() } else { format!("{name} ({})", tr("uszkodzony plik")) } }));
    }
    let (name, drawn) = (plan?.name, file == DRAWN);
    let name = match name.trim() { "" if drawn => tr("Nowy projekt"), "" => file, n => tr(n) };
    Some(json!({ "kind": if drawn { "drawn" } else if file.starts_with("kopia-") { "copy" } else { "plan" }, "at": 0, "name": name }))
}

/// Wysokosc lustra, gdy wody nie ma wcale. Strona porownuje ja z wysokoscia na rysunku.
const NONE: f32 = 1.0e6;

pub struct Vr {
    pub plan: Plan,
    pub check: Check,
    pub run: Run,
    /// Projekt niegotowy do pracy: stoi zimny i nic w nim nie plynie, ale mozna go obejrzec.
    pub still: bool,
    /// Ostatnia wlaczona awaria z listy `faults`; puste, gdy nic sie nie dzieje.
    cause: &'static str,
    /// Chwila przetopienia dna na zegarze modelu.
    fell: Option<f64>,
    /// Pokaz wymiany paliwa, ktory sam prowadzi suwnice.
    show: Option<crate::vr_hall::Show>,
    since: [f32; SINCE],
    out: Vec<f32>,
}

impl Vr {
    pub fn new(plan: Plan) -> Result<Vr, String> {
        if plan.items.is_empty() { return Err(tr("Na rysunku nic jeszcze nie ma.").into()) }
        let check = plan.check();
        let still = !check.ready();
        let run = Run::new(&if still { stand_in(&check, &plan) } else { check.clone() }, &plan).ok_or("model")?;
        let mut v = Vr { plan, check, run, still, cause: "", fell: None, since: [0.0; SINCE], show: None, out: vec![] };
        v.settle();
        Ok(v)
    }
    /// Chwila ruchu, zeby zawory i wirniki od razu stanely tak, jak pracuja.
    fn settle(&mut self) {
        if self.still { return self.write() }
        for _ in 0..30 { self.step(1.0 / 30.0) }
        self.run.plant.time = 0.0;
        self.write();
    }
    /// Od nowa: ta sama elektrownia na pelnej mocy.
    pub fn again(&mut self) {
        if self.still { return }
        if let Some(r) = Run::new(&self.check, &self.plan) { self.run = r }
        (self.cause, self.since, self.show) = ("", [0.0; SINCE], None);
        self.settle();
    }
    /// Elektrownia numer `n` z listy `names`; `hall` dostawia basen na paliwo, suwnice i plac.
    pub fn ready(n: usize, hall: bool) -> Result<Vr, String> {
        Vr::new(pick(n, hall).ok_or("numer projektu")?)
    }
    /// Stawia obudowe z calym wyposazeniem, ktore do niej pasuje, albo z pusta. Zaczyna prace od nowa.
    pub fn equip(&mut self, on: bool) {
        let k = self.run.plant.spec;
        for i in self.plan.items.iter_mut().filter(|i| i.kind == Containment) {
            for e in Extra::ALL { if i.extra.has(e) != (on && e.fits(&k)) { i.extra.flip(e) } }
        }
        self.check = self.plan.check();
        self.again();
    }
    /// Zapis gracza.
    pub fn load(text: &str) -> Result<Vr, String> {
        Vr::new(read(text).ok_or_else(|| tr("Jest uszkodzony albo to nie jest zapis elektrowni z tej gry."))?)
    }

    pub fn step(&mut self, dt: f32) {
        if self.still { return }
        if self.show.as_mut().is_some_and(|s| !s.step(&mut self.run)) { self.show = None }
        self.run.step(dt.clamp(0.0, 0.1), &self.plan);
        // Strona sama rysuje dym i pare, wiec czastek z plaskiego widoku nie trzeba dalej liczyc.
        self.run.sounds.clear();
        let mut fx = Fx::default();
        (fx.floor, fx.room) = (self.run.fx.floor, self.run.fx.room);
        self.run.fx = fx;
        let p = &self.run.plant;
        self.fell = if p.fallen { self.fell.or(Some(p.time)) } else { None };
        age(&mut self.since, &self.run, dt);
        self.write();
    }
    /// Wymiana paliwa: polecenia opisuje `vr_hall::order`.
    pub fn refuel(&mut self, what: &str) -> bool {
        !self.still && { let ok = crate::vr_hall::order(&mut self.run, &mut self.show, what); self.write(); ok }
    }
    /// Ta chwila jako tekst: strona odklada go na czas ponownego wczytania, gdy gracz zmienia wyglad.
    pub fn save(&self) -> String {
        json!({ "run": self.run.moment(), "extra": self.run.extra(), "motion": self.run.motion, "cause": self.cause, "fell": self.fell, "since": self.since }).to_string()
    }
    /// Swiezo wczytana elektrownia z tego samego projektu wraca do chwili z `save`. Gdy zapis nie pasuje, stoi dalej tak, jak stala.
    pub fn restore(&mut self, text: &str) -> Result<(), String> {
        let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let Some(mut run) = Some(()).filter(|_| !self.still).and_then(|_| Run::new(&self.check, &self.plan)) else { return Ok(()) };
        run.resume(&v["run"])?;
        run.regain(&v["extra"])?;
        run.motion = serde_json::from_value(v["motion"].clone()).map_err(|e| e.to_string())?;
        (self.run, self.show) = (run, None);
        self.cause = self.faults().into_iter().map(|f| f.0).find(|k| v["cause"] == *k).unwrap_or("");
        self.fell = v["fell"].as_f64();
        self.since = serde_json::from_value(v["since"].clone()).unwrap_or_default();
        self.write();
        Ok(())
    }
    /// Co mozna popsuc w tej elektrowni: klucz dla `act` i nazwa przycisku.
    pub fn faults(&self) -> Vec<(&'static str, &'static str)> {
        let (p, c) = (&self.run.plant, |r: Role| self.check.chains.iter().any(|c| c.role == r));
        let k = &p.spec;
        if k.engine.is_some() || k.magic || self.still { return vec![] }
        let mut v = vec![];
        if k.tips > 0.0 { v.push(("night", "Noc w Czarnobylu")) }
        if k.primary.is_some() && k.gas.is_none() { v.push(("loop", "Pęka rura przy reaktorze")) }
        if c(Role::Main) { v.push(("main", "Pęka rura parowa")) }
        if k.open && c(Role::PoolOut) { v.push(("pool", "Pęka rura basenu")) }
        if k.primary.is_some() && k.gas.is_none() && !k.ship && !k.heavy && c(Role::Relief) { v.push(("tmi", "Three Mile Island")) }
        if k.primary.is_none() && c(Role::Relief) { v.push(("relief", "Zawór bezpieczeństwa")) }
        v.push(("blackout", "Brak prądu"));
        if k.zirc > 0.0 && !k.open && !k.ship && k.tips == 0.0 && k.rated > 200.0 { v.push(("melt", "Topi się rdzeń")) }
        if self.plan.first(Generator).is_some() && c(Role::Main) && !k.ship { v.extend([("turbine", "Rozbiegana turbina"), ("island", "Praca na własne potrzeby")]) }
        if k.gas.is_some() { v.push(("alone", "Wyłącz wszystko")) } else { v.push(("eject", "Wyrwany pręt")) }
        if k.name == "BWR" && c(Role::Relief) && c(Role::Injection) || k.name == "PWR" && c(Role::Relief) { v.push(("fukushima", "Fukushima")) }
        v
    }
    /// Awaria z listy `faults` albo jej cofniecie. Zwraca tempo, przy ktorym warto na nia patrzec.
    pub fn act(&mut self, what: &str) -> f32 {
        let Some((what, _)) = self.faults().into_iter().find(|f| f.0 == what) else { return 1.0 };
        let zero = |v: &mut Vr| if v.run.plant.time > 0.0 { v.again() };
        if ["tmi", "alone", "fukushima", "night"].contains(&what) { zero(self) }
        // Blok na wyspie budzi miasto po dzielnicy: ten sam przycisk daje prad nastepnej.
        if what == "island" && self.run.plant.alone.is_some() { self.run.plant.sync(); return 1.0 }
        let back = what == "blackout" && self.run.plant.lost;
        self.cause = if back { "" } else { what };
        match what {
            "main" => self.burst(Role::Main),
            "loop" => self.burst(Role::ColdLeg),
            "pool" => self.burst(Role::PoolOut),
            "relief" => self.run.plant.blow = !self.run.plant.blow,
            // Zawor stabilizatora zacina sie otwarty, a woda ucieka godzinami.
            "tmi" => { self.run.three_mile(); return 60.0 }
            "blackout" => {
                if back { self.run.plant.restore() } else { self.run.plant.blackout() }
            }
            // Nie ma ani sieci, ani wtrysku: woda sie wygotowuje, rdzen sie topi, a wodor wybucha. W PWR woda ucieka tez dziura.
            "melt" => {
                if self.run.plant.spec.primary.is_some() { self.burst(Role::ColdLeg) }
                let p = &mut self.run.plant;
                if !p.lost { p.blackout() }
                (p.injection_ok, p.feed_on, p.recirc_on) = (false, false, false);
                p.backup.spare_ok = false;
                return 600.0;
            }
            "eject" => {
                let p = &mut self.run.plant;
                p.eject(match p.spec.name { "PWR" => 0.0070, "BWR" => 0.0085, "RBMK" => 0.010, "SUB" | "CANDU" => 0.005, "Reaktor basenowy" => 0.013, _ => 0.020 });
            }
            // Zawory szybkie stoja, siec znika i para rozpedza wal, az wirnik sie rozerwie.
            "turbine" => {
                let p = &mut self.run.plant;
                p.hung = true;
                p.blackout();
            }
            // Siec gasnie razem z miastem, a blok zasila sam siebie.
            "island" => {
                let p = &mut self.run.plant;
                p.house = true;
                p.sever(Wires::Dead);
            }
            "alone" => { self.run.leave_alone(); return 600.0 }
            "fukushima" => { self.run.fukushima(); return 600.0 }
            // Noc w Czarnobylu zaczyna sie od malej mocy; reszte robi przycisk SCRAM.
            "night" => self.run.night(),
            _ => {}
        }
        1.0
    }
    /// Czy awaria z listy teraz trwa.
    fn ongoing(&self, what: &str) -> bool {
        let p = &self.run.plant;
        let torn = |r: &[Role]| self.run.hole.is_some_and(|h| r.contains(&h.2));
        match what {
            "main" => torn(&[Role::Main]),
            "loop" => torn(&[Role::ColdLeg]) && self.cause != "melt",
            "pool" => torn(&[Role::PoolOut]),
            "relief" => p.blow,
            "blackout" => p.lost && self.cause == what,
            // Wyrwany pret to chwila, a nie stan.
            "melt" | "tmi" | "alone" | "fukushima" | "night" | "turbine" => self.cause == what,
            "island" => p.alone.is_some(),
            _ => false,
        }
    }
    /// Pekniecie w polowie najdluzszego poziomego odcinka rury; para leci w gore.
    fn burst(&mut self, role: Role) {
        if self.run.hole.is_some() { return }
        let Some(q) = self.plan.pipes.iter().filter(|q| self.check.role(q.id).0 == role).max_by(|a, b| flat(&self.plan, a).1.total_cmp(&flat(&self.plan, b).1)) else { return };
        let (at, _) = flat(&self.plan, q);
        let id = q.id;
        self.run.burst(at, [0.0, -1.0], id, &self.check, &self.plan, 4.8);
    }
    pub fn scram(&mut self) {
        let p = &mut self.run.plant;
        if p.scram.is_none() { p.trip(Trip::Manual) }
    }
    /// Moc zadana 0.05..1. Reczne sterowanie wraca wtedy do automatu, a wylaczony reaktor rusza, gdy model na to pozwala.
    pub fn power(&mut self, part: f64) {
        let p = &mut self.run.plant;
        p.target = part.clamp(0.05, 1.0);
        if p.scram.is_some() { p.reset(); }
        if p.scram.is_none() && !p.shattered { p.auto = true }
    }
    /// To, co pokazuje zakladka sterowania: moc zadana i prawdziwa, SCRAM, lista awarii i ostatnie zdarzenia.
    pub fn panel(&self) -> Value {
        let p = &self.run.plant;
        // Po wybuchu albo przetopieniu nie ma juz czego psuc: ruiny czekaja na "Od nowa". Druga dziura w rurze tez sie nie zmiesci.
        // Po przetopieniu dna gracz ma jeszcze zobaczyc, co zrobi wodor, wiec podpowiedz czeka kwadrans.
        let broken = p.exploded || p.popped || p.shattered || p.fallen;
        let spent = p.wet.ruin.is_some() || broken && (!p.fallen || p.exploded || p.popped || self.fell.is_some_and(|t| p.time - t > 900.0));
        let faults: Vec<Value> = self.faults().iter().map(|(k, n)| {
            let on = self.ongoing(k);
            let idle = ["turbine", "island"].contains(k) && (!p.grid || p.wet.ruin.is_some());
            let n = if on && *k == "island" { "Obudź dzielnicę" } else { n };
            json!({ "key": k, "name": tr(n), "on": on, "off": !on && (broken || idle || self.run.hole.is_some() && ["main", "loop", "pool", "melt"].contains(k)) })
        }).collect();
        let clock = |t: f64| format!("{}:{:02}:{:02}", t as u64 / 3600, t as u64 / 60 % 60, t as u64 % 60);
        let told: Vec<Value> = p.events.iter().rev().take(4).map(|e| json!([clock(e.0), tr(e.1)])).collect();
        json!({
            "target": p.target, "power": p.power() / p.spec.rated, "scram": p.scram.is_some(), "auto": p.auto, "calm": self.calm(), "spent": spent, "clock": clock(p.time),
            "drives": !self.still && p.spec.engine.is_none() && !p.spec.magic, "faults": faults, "events": told,
        })
    }
    /// Nic sie jeszcze nie popsulo, wiec przycisk "Od nowa" nie jest potrzebny.
    fn calm(&self) -> bool {
        let p = &self.run.plant;
        p.scram.is_none() && !p.lost && p.alone.is_none() && p.wet.ruin.is_none() && self.run.hole.is_none() && p.auto && !p.stuck && !p.blow && p.melted() == 0.0 && !p.exploded
    }
    pub fn state(&self) -> &[f32] {
        &self.out
    }
    /// To samo, co ta elektrownia pokazuje stronie, ale bez prawa do zmian.
    pub fn view(&self) -> View<'_> {
        View { plan: &self.plan, check: &self.check, run: &self.run, still: self.still, since: self.since }
    }
    pub fn layout(&self) -> Value {
        self.view().layout()
    }
    pub fn info(&self, id: u32) -> Option<Value> {
        self.view().info(id)
    }
    pub fn summary(&self) -> Value {
        self.view().summary()
    }
    fn write(&mut self) {
        let mut out = std::mem::take(&mut self.out);
        self.view().fill(&mut out);
        self.out = out;
    }
}

/// Jak mocno szaleje burza o chwili `t`: chmury nadciagaja od zapowiedzi, najgorzej jest, gdy zrywa linie, a po godzinie niebo sie przeciera.
fn gale(told: f64, at: f64, t: f64) -> f32 {
    if t < at { 0.8 * ((t - told) / (at - told).max(1.0)).clamp(0.0, 1.0) as f32 } else { 1.0 - ((t - at - 3600.0) / 1800.0).clamp(0.0, 1.0) as f32 }
}

/// Tyle zegarow zdarzen idzie w stanie: patrz `View::since`.
pub const SINCE: usize = 5;
/// Posuwa te zegary o `dt` sekund ekranu. Kazdy rusza, gdy cos sie stalo, a w pauzie stoi.
pub fn age(clocks: &mut [f32; SINCE], r: &Run, dt: f32) {
    let p = &r.plant;
    let now = [p.exploded, p.popped, p.lid[0] > 0.02, r.hole.is_some() || p.ruptured, false];
    for (k, (t, on)) in clocks.iter_mut().zip(now).enumerate() {
        // Zerwana pokrywa podskakuje i opada, ale na swoje miejsce juz nie wraca.
        let on = on || k == 2 && *t > 0.0;
        *t = if on { *t + if r.paused { 0.0 } else { dt }.max(1.0e-4) } else { 0.0 }
    }
    clocks[4] = r.motion.struck;
}
/// Elektrownia do obejrzenia: rysunek, jego sprawdzenie i to, co sie w niej teraz dzieje. Gra podaje tu wlasna, a strona z gotowcami swoja.
pub struct View<'a> {
    pub plan: &'a Plan,
    pub check: &'a Check,
    pub run: &'a Run,
    /// Projekt niegotowy do pracy stoi zimny.
    pub still: bool,
    /// Ile sekund temu na ekranie: wybuchla obudowa, wybuchl wodor, poleciala pokrywa, pekla rura albo zbiornik i rozpadla sie turbina; 0 to wcale.
    /// Strona, ktora dopiero sie otwiera, zaczyna od tej chwili, a nie od poczatku wybuchu.
    pub since: [f32; SINCE],
}

impl View<'_> {
    /// Czego brakuje niegotowemu projektowi, zdaniem w jezyku gracza.
    fn lacks(&self) -> Option<String> {
        let bad: Vec<&str> = self.check.notes.iter().filter(|n| n.0 == crate::plan::Level::Bad).map(|n| tr(&n.1)).collect();
        self.still.then(|| format!("{} {}", tr("Ten projekt nie jest jeszcze gotowy do pracy, więc stoi."), bad.iter().map(|b| format!("{b}. ")).collect::<String>()).trim().to_string())
    }

    fn sight(&self) -> Sight<'_> {
        Sight { plan: self.plan, check: self.check, p: &self.run.plant, m: self.run.motion }
    }

    /// Uklad elektrowni. Wspolrzedne sa z rysunku gry: x w prawo, y w dol, `unit` jednostek na metr.
    pub fn layout(&self) -> Value {
        let (plan, p) = (self.plan, &self.run.plant);
        let k = &p.spec;
        let mut items: Vec<Value> = plan.items.iter().enumerate().map(|(n, i)| self.item(n, i)).collect();
        items.extend(self.tub().map(|c| json!({
            "id": TUB, "kind": "quench", "name": tr("Zbiornik zrzutowy"), "b": c.b, "size": [c.b[2] - c.b[0], c.b[3] - c.b[1]], "rot": 0, "flip": false,
            "r": c.round(), "number": 0, "hot": false, "at": TUB_AT, "sockets": [], "ducts": [], "forward": true, "role": "none",
            "skin": crate::scene::tub::SKIN, "mouth": c.mouth, "disc": c.disc, "sparger": c.sparger(),
        })));
        let mut pipes: Vec<Value> = plan.pipes.iter().enumerate().map(|(n, q)| self.pipe(n, q)).collect();
        // Kolektory CANDU sa dla makiety dwiema krotkimi rurami. Cienkich rurek do kanalow makieta jeszcze nie ma.
        for (k, (v, pts, w, _)) in self.heads(&self.sight()).into_iter().enumerate() {
            // Rura w basenie nalezy do powrotu, a nie do obiegu pierwotnego.
            let (role, far) = if p.spec.open { (Role::PoolIn, 1) } else { ([Role::HotLeg, Role::ColdLeg][k], 2) };
            pipes.push(json!({ "flow": null, "id": HEADER - k as u32, "name": tr(role_name(role)), "role": role_key(role), "w": w, "pts": pts, "ends": [[v, 1], [v, far]], "necks": [0.0, 0.0], "len": bends(&pts, w).1, "at": HEAD + PART * plan.items.len() + TUBE * (plan.pipes.len() + k) }));
        }
        let core = plan.first(Core);
        let grid = self.grid();
        json!({
            "name": tr(&plan.name), "unit": plan.unit, "floor": plan.floor(), "extent": plan.extent(), "reach": plan.reach(),
            "still": self.lacks(), "hull": plan.hull, "shaft": plan.shaft(), "fuel": core.map(|c| c.fuel), "homely": plan.homely(),
            "around": { "flow": self.flow_at() + plan.pipes.len(), "top": k.core_flow },
            "below": k.below, "gas": k.gas.is_some(), "heavy": k.heavy, "primary": k.primary.is_some(), "open": k.open, "engine": k.engine.is_some(),
            "items": items, "pipes": pipes,
            "alarms": crate::alarm::ALARMS.iter().enumerate().map(|(n, a)| json!({ "key": a.key, "name": tr(a.name), "about": tr(crate::alarm::about(n, k)) })).collect::<Vec<_>>(),
            "head": HEAD, "part": PART, "tube": TUBE, "cell": CELL,
            "grid": grid, "cells": self.cells(), "len": self.len(), "hala": crate::vr_hall::layout(plan, self.run, self.hall_at()),
        })
    }
    /// Zbiornik zrzutowy PWR: stoi tam, gdzie konczy sie rura z zaworu stabilizatora.
    fn tub(&self) -> Option<crate::scene::tub::Tub> {
        crate::scene::tub(self.plan, self.check)
    }
    fn grid(&self) -> [usize; 2] {
        [self.run.plant.core.nx, self.run.plant.core.nz]
    }
    fn cells(&self) -> usize {
        HEAD + PART * self.plan.items.len() + TUBE * (self.plan.pipes.len() + self.heads(&self.sight()).len() + self.reeds().1.len())
    }
    /// Blok RBMK i rury w jego srodku.
    fn reeds(&self) -> (Option<&Item>, Vec<crate::rbmk::Reed>) {
        let i = self.plan.items.iter().find(|i| i.drum);
        (i, i.map_or(vec![], |i| crate::rbmk::reeds(&self.plan, i)))
    }
    /// Kolektory CANDU i rura w basenie: element, do ktorego naleza, os zgodna z biegiem, srednica i to, co w nich plynie.
    fn heads(&self, s: &Sight) -> Vec<(u32, Vec<V2>, f32, Flow)> {
        if let Some(b) = self.plan.first(Pool) { return s.dipped(b).map(|(pts, w, f)| (b.id, pts, w, f)).into_iter().collect() }
        let v = self.plan.items.iter().find(|i| i.kind == Vessel);
        v.map_or(vec![], |v| s.headers(v).into_iter().filter(|h| crate::header::LANES.contains(&h.0)).map(|h| (v.id, h.1, h.2, h.3)).collect())
    }

    fn item(&self, n: usize, i: &Item) -> Value {
        let plan = self.plan;
        let used = |k: usize| plan.pipes.iter().find(|q| q.from == (i.id, k) || q.to == (i.id, k)).map(|q| width(plan, self.check, q.id));
        let sockets: Vec<Value> = i.sockets().enumerate().map(|(k, _)| (k, plan.plug(i, k))).map(|(k, s)| json!({
            "at": s.at, "dir": s.dir, "pipe": used(k), "bore": bore(i.kind, k), "wall": mouth(plan, i, k).map(|m| m.wall),
        })).collect();
        // Tego, co jest w srodku nowych maszyn, nie widac z samego prostokata: kadlub, osuszacz pod nim, wal i lustra wody.
        let inner = match i.kind {
            LowTurbine => json!({ "casing": casing(i), "drum": separator(i), "skin": SKIN, "sump": sump(i), "axle": crate::plan::axle(i) }),
            Heater => json!({ "sump": drip(i) }),
            Vessel if i.drum => {
                let mut v = crate::rbmk::layout(plan, i);
                // Stan rurek bloku lezy za stanem zwyklych rur i kolektorow.
                let first = self.cells() - TUBE * self.reeds().1.len();
                for (k, r) in self.reeds().1.iter().enumerate() {
                    (v["reeds"][k]["at"], v["reeds"][k]["len"]) = (json!(first + TUBE * k), json!(bends(&r.pts, r.w).1));
                }
                v["ids"] = json!([UNIT4, UNIT4 + 1, UNIT4 + 2, UNIT4 + 3]);
                v["tips"] = json!(crate::rbmk::plan_core(plan, i).is_some_and(|c| !c.blunt));
                v
            }
            _ => Value::Null,
        };
        let ducts: Vec<Value> = ducts(i).into_iter().map(|d| json!({ "pts": d.pts, "w": d.w, "warm": d.warm, "pace": d.pace })).collect();
        json!({
            "id": i.id, "kind": i.kind, "name": tr(self.title(i)), "b": i.bounds(), "size": i.size, "rot": i.rot, "flip": i.flip,
            "r": curve(plan, i), "fuel": i.fuel, "number": plan.number(i.id), "hot": i.kind == Vessel && plan.hot(i), "at": HEAD + PART * n,
            "sockets": sockets, "ducts": ducts, "inner": inner,
            "forward": self.check.gear(i.id).1, "role": role_key(self.check.gear(i.id).0),
            "kit": (i.kind == Containment).then_some(i.extra),
        })
    }
    fn title(&self, i: &Item) -> &'static str {
        match i.kind {
            Pump => match self.run.plant.pumps.iter().find(|x| x.id == i.id) {
                Some(x) => pump_name(x.of, &self.run.plant.spec),
                None if self.plan.kit(i.id) => "Pompa wtrysku",
                None => "Pompa",
            },
            Pool if i.fuel == Fuel::Magic => "Czajnik",
            Vessel | Lid if self.plan.items.iter().any(|v| v.drum) => crate::rbmk::about(i.kind).0,
            k => k.name(),
        }
    }

    /// Punkty rury zgodnie z biegiem wody.
    fn way(&self, q: &Pipe) -> (Vec<V2>, bool) {
        let fwd = self.check.role(q.id).1;
        let mut pts = self.plan.path(q);
        if !fwd { pts.reverse() }
        (pts, fwd)
    }
    fn pipe(&self, n: usize, q: &Pipe) -> Value {
        let plan = self.plan;
        let role = self.check.role(q.id).0;
        let w = width(plan, self.check, q.id);
        let (pts, fwd) = self.way(q);
        let ends = if fwd { [q.from, q.to] } else { [q.to, q.from] };
        // Tyle rury lezy jeszcze za przylaczem, w otworze sciany.
        let necks = ends.map(|e| plan.item(e.0).map_or(0.0, |i| if i.kind.fitting() { 0.0 } else { reach(plan, i, e.1, w) }));
        let len = bends(&pts, w).1;
        // Miejsce w stanie, gdzie jest przeplyw, i przeplyw przy pelnej mocy; bez nich model go nie liczy.
        let top = self.rush(role).map(|r| r[1]);
        json!({ "flow": top.map(|_| self.flow_at() + n), "top": top, "id": q.id, "name": tr(role_name(role)), "role": role_key(role), "w": w, "pts": pts, "ends": ends, "necks": necks, "len": len, "at": HEAD + PART * plan.items.len() + TUBE * n })
    }

    /// Gdzie zaczyna sie stan hali paliwa.
    fn hall_at(&self) -> usize {
        let [nx, nz] = self.grid();
        (self.cells() + CELL * nx * nz + nx).next_multiple_of(4)
    }
    /// Gdzie zaczynaja sie przeplywy rur.
    fn flow_at(&self) -> usize {
        self.hall_at() + crate::vr_hall::HALL
    }
    fn len(&self) -> usize {
        (self.flow_at() + self.plan.pipes.len() + 1).next_multiple_of(4)
    }
    /// Przeplyw w rurze o tej roli [kg/s]: teraz i przy pelnej mocy.
    fn rush(&self, role: Role) -> Option<[f64; 2]> {
        let (p, k) = (&self.run.plant, &self.run.plant.spec);
        let gas = p.steam - p.around;
        let bled = self.tapped().0;
        Some(match role {
            Role::Main => [gas, k.steam],
            Role::Exhaust | Role::Cross => [gas - bled, k.steam],
            Role::Feed => [p.feed, k.steam],
            Role::Hot | Role::Cold => [k.coolant * p.cooling, k.coolant],
            Role::Bypass => [p.around, k.steam],
            Role::Bleed => [if p.wet.shell >= 1.0 { p.wet.back } else { bled }, 0.3 * k.steam],
            Role::HotLeg | Role::ColdLeg => [k.core_flow * (p.ring() + (1.0 - p.ring()) * k.natural), k.core_flow],
            // Wszystkie pompy wtrysku przy niskim cisnieniu.
            Role::Injection | Role::Reserve => [p.injection, if k.primary.is_some() { k.rated / 2772.0 * 470.0 } else { k.rated / 3926.0 * 798.0 }],
            Role::Suction | Role::Propellant | Role::Drive | Role::Spent => [p.rocket.flow, p.rocket.flow],
            _ => return None,
        })
    }
    /// Przeplyw w tej rurze [kg/s]; ujemny plynie pod prad. Zero, gdy droge zamyka zawor albo pompa nie ma czego tloczyc.
    fn through(&self, q: &Pipe) -> f64 {
        let role = self.check.role(q.id).0;
        let Some([now, _]) = self.rush(role) else { return 0.0 };
        // Liczy sie sam znak predkosci, a ta w pauzie jest zerem.
        let mut s = self.sight();
        s.m.speed = [100.0; 9];
        let v = s.flow(q.id).v;
        // Przed rozgalezieniem plynie takze para, ktora za nim omija turbine.
        let both = role == Role::Main && self.check.chains.iter().any(|c| c.role == Role::Bypass && c.pipes.iter().any(|x| x.0 == q.id));
        if v == 0.0 { 0.0 } else { v.signum() as f64 * if both { self.run.plant.steam } else { now } }
    }
    /// Przeplyw w obiegu reaktora [kg/s]. W bloku RBMK bez wody w walczaku pompa nie ma czego tloczyc.
    fn orbit(&self) -> f64 {
        let mut s = self.sight();
        s.m.speed = [100.0; 9];
        let live = match self.reeds() {
            (Some(i), all) => all.first().is_some_and(|r| s.reed(i, r.part).v != 0.0),
            _ => true,
        };
        if live { self.rush(Role::HotLeg).map_or(0.0, |r| r[0]) } else { 0.0 }
    }
    /// Zapisuje stan do tablicy.
    pub fn fill(&self, out: &mut Vec<f32>) {
        out.clear();
        let s = self.sight();
        let p = s.p;
        let (t0, t1) = crate::flow::coolant(p);
        let load = p.power() / p.spec.rated;
        let dry = p.pumps.iter().enumerate().any(|(_, x)| x.of == Circle::Cool) && !p.pumps.iter().enumerate().any(|(n, x)| x.of == Circle::Cool && p.primed(n));
        let gas = ((p.steam - p.around) / p.spec.steam.max(1.0e-6)).clamp(0.0, 1.2);
        let live = p.steam > 0.02 * p.spec.steam && p.valve > 0.01;
        // Blekit Czerenkowa: tylko w wodzie i tylko razem z moca, tak jak w widoku realistycznym.
        let blue = if p.spec.gas.is_some() || p.spec.magic || p.spec.engine.is_some() { 0.0 } else { load.max(0.0).powf(0.6).min(3.0) * (1.0 - p.bare()) * (1.0 - s.m.melted as f64) };
        let (fault, m) = (self.fault(), s.m);
        let head: [f64; 72] = [
            p.time, load, p.power(), p.electric, p.pressure(), p.speed, s.m.shaft as f64, p.rods,
            p.plume(), p.bare(), p.melted(), p.fuel, p.basin, t0 as f64, t1 as f64, if dry { 0.0 } else { p.cooling },
            p.scram.is_some() as u8 as f64, p.exploded as u8 as f64, p.ruptured as u8 as f64, p.lid[0], p.containment, p.void, p.leak, p.hydrogen,
            p.keeper.heating, p.keeper.spraying, blue, if live { gas } else { 0.0 }, p.grid as u8 as f64, p.dry, p.bath.level, p.popped as u8 as f64,
            s.m.speed[4] as f64, p.fallen as u8 as f64, p.shattered as u8 as f64, p.flood, p.hydrogen + p.loose, hole(p),
            // 38: swiatla, siec i diesle; stop na dnie i pod zbiornikiem.
            p.dark as u8 as f64, p.lost as u8 as f64, (p.lost && p.ac()) as u8 as f64, p.slag, p.slag_t, p.wall, m.pour as f64, crate::flow::seethe(p) as f64, p.eaten, p.melted(),
            // 48: gdzie i jak mocno leci para i woda.
            fault[0], fault[1], fault[2], fault[3], fault[4], fault[5], fault[6], m.ruin as f64, m.tilt as f64, m.quake as f64, m.wave as f64, p.relief,
            // 60: mgla w obudowie, wodor i ratunek.
            ((p.containment - 1.1) * 0.35).clamp(0.0, 0.6), p.burned as u8 as f64, p.hatch as u8 as f64, m.truck as f64, p.backup.flooded as u8 as f64, self.run.news as u8 as f64, p.stuck as u8 as f64, p.lid[1], p.peak, p.injection, self.run.speed as f64, self.run.fuku as u8 as f64,
        ];
        out.extend(head.iter().map(|v| *v as f32));
        out.extend(self.since);
        // 77: deszcz w obudowie, jak szeroko rozlal sie stop w misie i ile ciepla zabiera woda z dachu; 1 to najwiecej.
        let h = &p.shelter;
        out.extend([(h.rain > 0.0) as u8 as f32, h.spread as f32, ((h.film + h.coil) / (0.02 * p.spec.rated)).min(1.0) as f32]);
        // 80: co zniszczylo turbine (1 woda, 2 lopatka, 3 obroty), ile sekund temu na ekranie i jak mocno drzy wal.
        let ruin = p.wet.ruin.map_or(0.0, |r| match r.0 { Ruin::Water => 1.0, Ruin::Blade => 2.0, Ruin::Speed => 3.0 });
        out.extend([ruin, if ruin > 0.0 { m.struck.max(0.001) } else { 0.0 }, ((p.tremor() - 3.0) / 15.0).clamp(0.0, 1.0) as f32]);
        // 83: blok na wyspie, jaka czesc miasta ma prad, dawka w obudowie i na zewnatrz [uSv/h] i ile wodoru z generatora jeszcze plonie.
        let woken = p.streets.len() as f32 / STREETS as f32;
        let city = if p.wires != Wires::Live { woken } else if p.lost { 0.0 } else { 1.0 };
        out.extend([p.alone.is_some() as u8 as f32, city, p.dose.inside as f32, p.dose.outside as f32]);
        out.push(p.wet.ruin.map_or(0.0, |(how, at)| if how == Ruin::Water { 0.0 } else { (1.0 - (p.time - at) / crate::run::BURNS).clamp(0.0, 1.0) as f32 }));
        // 88: burza z dyzuru, 0..1.
        out.push(self.run.shift.as_ref().and_then(|s| s.storm.as_ref()).map_or(0.0, |s| gale(s.told, s.at, p.time)));
        // 89: ktore alarmy sie pala (bit to numer w `alarm::ALARMS`), 90: od ktorego zaczela sie seria, liczac od jednego, albo 0.
        out.extend([p.alarms.lit as f32, p.alarms.first.map_or(0.0, |n| n as f32 + 1.0)]);
        out.resize(TUB_AT, 0.0);
        // 92: zbiornik zrzutowy, w tej samej kolejnosci co element: lustro, cieplo, wrzenie, para, ile wpada, lampka (zielona, zolta goracy, czerwona pekla membrana), ile ucieka do obudowy.
        out.extend(self.tub().map_or([0.0; PART], |c| self.quench(&c)));
        for i in &self.plan.items { out.extend(self.part(&s, i)) }
        for q in &self.plan.pipes { out.extend(self.tube(&s, q)) }
        for (_, pts, w, f) in self.heads(&s) { out.extend(self.strip(f, &pts, w)) }
        if let (Some(i), all) = self.reeds() { for r in all { out.extend(self.strip(s.reed(i, r.part), &r.pts, r.w)) } }
        let c = &p.core;
        let bare = p.bare() as f32 * c.nz as f32;
        for n in 0..c.nx * c.nz {
            let dry = c.scorched[n] || bare > (c.nz - n % c.nz) as f32 - 0.5;
            let lit = if c.molten[n] { -1.0 } else { (load * c.flux[n] / 1.7).clamp(0.0, 1.0) as f32 };
            out.extend([lit, c.fuel[n] as f32, c.void[n] as f32, dry as u8 as f32]);
        }
        out.extend(c.depth.iter().map(|d| *d as f32));
        if self.still { self.chill(out) }
        out.resize(self.hall_at(), 0.0);
        crate::vr_hall::fill(self.run, out);
        // Przeplywy na koncu, zeby zadne miejsce przed nimi sie nie przesunelo.
        if !self.still {
            out.extend(self.plan.pipes.iter().map(|q| self.through(q) as f32));
            out.push(self.orbit() as f32);
        }
        out.resize(self.len(), 0.0);
        // Strona dostaje same zwykle liczby, chocby model sie rozsypal.
        for v in out.iter_mut() { if !v.is_finite() { *v = 0.0 } }
    }

    /// Niegotowy projekt: prety w rdzeniu, wszystko zimne, bez pary i ruchu. Zostaje tylko woda w zbiornikach i pelnych rurach.
    fn chill(&self, out: &mut [f32]) {
        let cold = warmth(20.0);
        let (head, rest) = out.split_at_mut(HEAD);
        head.fill(0.0);
        // Cisnienie, prety, paliwo i basen w stopniach, moderator i obudowa.
        for (n, v) in [(4, 1.0), (7, 1.0), (11, 25.0), (12, 25.0), (13, 0.02), (14, 0.02), (20, 1.0), (30, 1.0)] { head[n] = v }
        if let Some(c) = self.tub() { (head[TUB_AT], head[TUB_AT + 1]) = (c.brim(&Quench::new(1.0)), cold) }
        let (parts, rest) = rest.split_at_mut(PART * self.plan.items.len());
        for v in parts.chunks_exact_mut(PART) { (v[1], v[6]) = (cold, 1.0); v[2..6].fill(0.0); v[7] = 0.0; }
        let (tubes, core) = rest.split_at_mut(self.cells() - HEAD - PART * self.plan.items.len());
        for v in tubes.chunks_exact_mut(TUBE) { (v[0], v[1], v[2], v[11]) = (0.0, cold, cold, 0.0); v[3..6].fill(0.0); }
        let [nx, nz] = self.grid();
        let (cells, rods) = core.split_at_mut(CELL * nx * nz);
        for v in cells.chunks_exact_mut(CELL) { v.copy_from_slice(&[0.0, 25.0, 0.0, 0.0]) }
        rods.fill(1.0);
    }

    /// Miejsce (na rysunku), kierunek, sila 0..1, udzial pary i wody w strudze: dziura w rurze albo rozdarty zbiornik.
    fn fault(&self) -> [f64; 7] {
        let (p, r) = (&self.run.plant, &self.run);
        let k = &p.spec;
        let hot = p.vessel.s.t > 105.0;
        if let Some((at, dir, role)) = r.hole {
            let gas = matches!(role, Role::Main | Role::Bypass | Role::Bleed | Role::Cross | Role::Relief | Role::Exhaust);
            let helium = k.gas.is_some() && matches!(role, Role::HotLeg | Role::ColdLeg);
            let push = match role {
                Role::Hot | Role::Cold => p.cooling,
                Role::Exhaust | Role::Cross => 0.15,
                Role::Feed => p.leak.max(p.feed) / (0.25 * k.steam.max(20.0)),
                _ => p.leak / (0.25 * k.steam.max(20.0)),
            };
            return [at[0] as f64, at[1] as f64, dir[0] as f64, dir[1] as f64, push.clamp(0.0, 1.0), if gas || hot && !matches!(role, Role::Hot | Role::Cold) { 1.0 } else { 0.0 }, if gas || helium { 0.0 } else { 1.0 }];
        }
        let home = self.plan.items.iter().find(|i| matches!(i.kind, Vessel | Pool));
        if let (true, Some(h), Some((side, y))) = (p.ruptured, home, r.motion.rift) {
            let push = (p.leak / (3.0 * k.steam.max(1.0))).clamp(0.0, 1.0);
            // W CANDU peka kolektor nad zbiornikiem.
            if crate::header::has(self.plan, h) {
                let (at, dir) = crate::header::burst(h);
                return [at[0] as f64, at[1] as f64, dir[0] as f64, dir[1] as f64, push, 1.0, crate::header::wet(self.plan, h, p) as u8 as f64];
            }
            let x = crate::rbmk::Body::of(h).map_or(h.center()[0] + side * (0.5 * h.size[0] + 2.0), |b| b.drum()[if side > 0.0 { 2 } else { 0 }]);
            let wet = y + 10.0 > crate::scene::surface(self.plan, h, p);
            return [x as f64, y as f64, side as f64, 0.0, push, 1.0, wet as u8 as f64];
        }
        [0.0; 7]
    }

    fn quench(&self, c: &crate::scene::tub::Tub) -> [f32; PART] {
        let (q, full) = (&self.run.plant.quench, 0.01 * self.run.plant.spec.rated);
        let hot = ((q.t - 60.0) / 40.0).clamp(0.0, 1.0) as f32;
        let (into, out) = ((q.into / full).clamp(0.0, 1.0) as f32, if q.burst { (q.out / full).clamp(0.0, 1.0) as f32 } else { 0.0 });
        [c.brim(q), crate::scene::tub::chill(q), into.sqrt() * (0.25 + 0.35 * hot), 0.7 * hot, into, if q.burst { 3.0 } else if q.t > WARM { 2.0 } else { 1.0 }, out, 0.0]
    }

    /// Lustro wody, cieplo wody, udzial pecherzy, gestosc pary, ruch albo otwarcie, lampka (0 brak, 1 zielona, 2 zolta, 3 czerwona) i ile zostalo zapasu.
    fn part(&self, s: &Sight, i: &Item) -> [f32; PART] {
        let p = s.p;
        let mut v = [NONE, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        if let Some(w) = s.vat(i).map(|v| v.2) {
            v[..4].copy_from_slice(&[w.level.unwrap_or(NONE), w.warm, w.boil, w.steam]);
            v[7] = w.cream;
        }
        match i.kind {
            Pump => {
                let own = p.pumps.iter().position(|x| x.id == i.id);
                let line = p.backup.line(i.id);
                v[4] = own.filter(|n| *n < s.m.wheels.len()).map(|n| s.m.wheels[n]).or(line.filter(|n| *n < s.m.lines.len()).map(|n| s.m.lines[n][0])).unwrap_or(s.m.main);
                v[5] = match (own, line) {
                    (Some(n), _) if p.pumps[n].dead => 3.0,
                    (Some(n), _) => if p.running(n) { 1.0 } else { 2.0 },
                    (_, Some(n)) => if p.backup.lines[n].on { 1.0 } else { 2.0 },
                    _ => 0.0,
                };
            }
            Valve | Relief => {
                let role = self.check.gear(i.id).0;
                v[4] = match role {
                    Role::Main => 1.0 - p.closed as f32,
                    Role::Bypass => s.m.open[0],
                    Role::Relief => s.m.open[1],
                    Role::Injection => p.backup.line(i.id).filter(|n| *n < s.m.lines.len()).map_or(0.0, |n| s.m.lines[n][2]),
                    Role::Suction => p.rocket.valve as f32,
                    Role::Bleed => p.bleed as u8 as f32,
                    _ => 1.0,
                };
                v[5] = if v[4] > 0.02 { 1.0 } else { 3.0 };
            }
            Diesel | Battery | Accumulator | Filter => {
                if let Some(u) = p.backup.units.iter().find(|u| u.id == i.id) {
                    let busy = match u.kind {
                        Source::Diesel => p.lost && p.ac(),
                        Source::Battery => p.dark && p.dc(),
                        Source::Tank => p.backup.gush > 0.0,
                        Source::Filter => p.hatch,
                    };
                    v[4] = busy as u8 as f32;
                    v[5] = if u.wet || u.left <= 0.0 { 3.0 } else if busy { 2.0 } else { 1.0 };
                    v[6] = u.left as f32;
                }
            }
            // Woda w zbiorniku na dachu i to, jak bardzo zarza sie plytki.
            Containment => (v[4], v[5]) = (p.shelter.left as f32, (p.shelter.pace / 150.0).min(1.0) as f32),
            Generator => v[4] = (p.electric / (0.35 * p.spec.rated)).clamp(0.0, 1.2) as f32,
            Store => v[0] = crate::refuel::berths(self.plan, Some(&p.spec), i.bounds(), None).water,
            Injection => v[6] = p.backup.line(i.id).map_or(1.0, |n| p.backup.lines[n].left as f32),
            _ => {}
        }
        v
    }

    /// Predkosc [jednostki rysunku na sekunde], cieplo na poczatku i na koncu, gestosc i barwa pary, udzial pary w wodzie,
    /// ile rury od poczatku i od konca ma wode i do jakiej wysokosci, czy to rura z woda, i czy pekla.
    fn tube(&self, s: &Sight, q: &Pipe) -> [f32; TUBE] {
        self.strip(s.flow(q.id), &self.way(q).0, width(self.plan, self.check, q.id))
    }
    fn strip(&self, f: Flow, pts: &[V2], w: f32) -> [f32; TUBE] {
        let (way, len) = bends(pts, w);
        // Woda siega od konca rury do pierwszego miejsca, ktore cale lezy nad lustrem.
        let wet = |line: f32, back: bool| {
            if line == SHUT || line < -1.0e30 { return len }
            if line == DRY || line > 1.0e30 { return 0.0 }
            let n = (len / 4.0).ceil().max(1.0) as usize;
            let low = |s: f32| way.iter().find(|b| s <= b.done + b.len + 0.01).or(way.last()).map_or(0.0, |b| [-0.5, 0.5].map(|t| b.at(s - b.done, t * w)[1]).into_iter().fold(f32::MIN, f32::max));
            let far = (0..=n).map(|k| len * k as f32 / n as f32).find(|d| low(if back { len - d } else { *d }) < line);
            far.unwrap_or(len)
        };
        let line = |y: f32| if y == SHUT || y < -NONE { -NONE } else { y.min(NONE) };
        let ([a, b], torn) = match f.fill {
            Fill::None => ([DRY; 2], 0.0),
            Fill::Full => ([SHUT, DRY], 0.0),
            Fill::Below(at) | Fill::Ends { at, .. } => (at, 0.0),
            Fill::Torn { line, .. } => (line, 1.0),
        };
        [f.v, f.warm[0], f.warm[1], f.steam, f.cream, f.foam, wet(a, false), line(a), wet(b, true), line(b), f.liquid() as u8 as f32, torn]
    }

    /// Para z upustu do podgrzewacza [kg/s] i cisnienie w rurze miedzy turbinami [bar], ktore spada razem z przeplywem.
    fn tapped(&self) -> (f64, f64) {
        let p = &self.run.plant;
        let gas = (p.steam - p.around).max(0.0);
        (p.regen.bled * p.feed.min(gas), (0.15 * p.vessel.s.p * (gas / p.spec.steam.max(1.0e-6)).min(1.0)).max(p.back()))
    }
    /// Nazwa, jedno zdanie i dwie do czterech liczb o elemencie albo rurze.
    pub fn info(&self, id: u32) -> Option<Value> {
        let mut v = self.card(id)?;
        // Liczby stojacego projektu bylyby zmyslone.
        if self.still { v["rows"] = json!([]) }
        Some(v)
    }
    fn card(&self, id: u32) -> Option<Value> {
        // Kolektor nalezy do reaktora.
        if [HEADER, HEADER - 1].contains(&id) { return self.card(self.plan.first(Vessel).or_else(|| self.plan.first(Pool))?.id) }
        let p = &self.run.plant;
        let row = |name: &str, value: String| (tr(name).to_string(), value);
        let deg = |t: f64| format!("{} °C", num(t, 0));
        let bar = |p: f64| if p < 0.9 { format!("{} kPa", num(p * 100.0, 1)) } else { format!("{} bar", num(p, 1)) };
        let kgs = |w: f64| format!("{} kg/s", num(w, if w < 10.0 { 2 } else { 0 }));
        let mw = |v: f64| if v.abs() < 1.0 { format!("{} kW", num(v * 1000.0, 0)) } else { format!("{} MW", num(v, if v < 10.0 { 1 } else { 0 })) };
        let part = |v: f64| format!("{}%", num(v * 100.0, 0));
        let (bled, mid) = self.tapped();
        let boil = |p: f64| crate::steam::at_p(p).t;
        if let Some(q) = self.plan.pipes.iter().find(|q| q.id == id) {
            let role = self.check.role(q.id).0;
            // Te sama liczbe pokazuje przeplywomierz w spacerze.
            let flow = || row("Przepływ", kgs(self.through(q)));
            let rows = match role {
                Role::Main => vec![flow(), row("Ciśnienie", bar(p.vessel.s.p)), row("Temperatura", deg(p.steam_t()))],
                Role::Exhaust => vec![flow(), row("Ciśnienie", bar(p.back())), row("Temperatura", deg(p.condenser.s.t))],
                Role::Feed => vec![flow(), row("Temperatura", deg(p.feed_temp))],
                Role::Hot => vec![flow(), row("Temperatura", deg(p.outlet()))],
                Role::Cold => vec![flow(), row("Temperatura", deg(p.basin))],
                Role::Bypass => vec![flow(), row("Otwarcie", part(p.bypass)), row("Ciśnienie", bar(p.vessel.s.p))],
                Role::Relief => vec![row("Otwarcie", part(p.relief)), row("Ciśnienie", bar(p.pressure()))],
                Role::HotLeg | Role::ColdLeg | Role::Surge => {
                    let gas = p.spec.gas.is_some();
                    let around = self.rush(Role::HotLeg).map_or(0.0, |r| r[0]);
                    let half = (p.primary.given.max(0.0) * 1000.0 / (around.max(1.0e-3) * 5.7) / 2.0).min(40.0);
                    let hot = role != Role::ColdLeg;
                    let t = if gas { if hot { p.bed.hot } else { p.bed.cold } } else { p.primary.t + if hot { half } else { -half } };
                    let mut v = vec![row("Temperatura", deg(t)), row("Ciśnienie", bar(p.primary.p))];
                    if role != Role::Surge { v.insert(0, flow()) }
                    v
                }
                Role::Injection | Role::Reserve => vec![flow()],
                Role::PoolOut => vec![row("Temperatura", deg(p.vessel.s.t)), row("Wydajność", part(p.circling))],
                Role::PoolIn => vec![row("Temperatura", deg(p.coil)), row("Wydajność", part(p.circling))],
                Role::Suction | Role::Propellant | Role::Drive | Role::Spent => vec![row("Przepływ", kgs(p.rocket.flow))],
                Role::Bleed => vec![flow(), row("Ciśnienie", bar(if p.regen.tap > 0.0 { crate::steam::at_t(p.regen.tap).p } else { p.back() })), row("Temperatura", deg(if p.regen.tap > 0.0 { p.regen.tap } else { p.condenser.s.t }))],
                Role::Cross => vec![flow(), row("Ciśnienie", bar(mid)), row("Temperatura", deg(boil(mid)))],
                Role::None => vec![],
            };
            return Some(json!({ "id": id, "name": tr(role_name(role)), "about": tr(role_about(role)), "rows": rows }));
        }
        let level = || row("Poziom wody", format!("{} m", num(p.gauge(), 1)));
        if let (Some(v), Some((name, about))) = (self.reeds().0, id.checked_sub(UNIT4).and_then(|n| crate::rbmk::PARTS.get(n as usize))) {
            let rows = match id - UNIT4 {
                0 => vec![row("Ciśnienie", bar(p.vessel.s.p)), row("Temperatura wody", deg(p.vessel.s.t)), level(), row("Para", kgs(p.steam))],
                1 => p.pumps.iter().position(|x| x.id == v.id).map_or(vec![], |n| vec![row("Stan", tr(if p.running(n) { "pracuje" } else { "stoi" }).into()), row("Wydajność", part(p.pumps[n].power.abs())), row("Przepływ", kgs(p.spec.core_flow * p.ring()))]),
                _ => vec![row("Otwarcie", part(p.relief))],
            };
            return Some(json!({ "id": id, "name": tr(name), "about": tr(about), "rows": rows }));
        }
        if id == TUB {
            let q = &p.quench;
            // Tablica w spacerze pokazuje trzy pierwsze wiersze.
            let rows = vec![row("Temperatura wody", deg(q.t)), row("Ciśnienie", bar(q.pressure(p.containment))), row("Membrana", tr(if q.burst { "pęknięta" } else { "cała" }).into()), row("Poziom wody", part(q.level()))];
            return self.tub().map(|_| json!({ "id": id, "name": tr("Zbiornik zrzutowy"), "about": tr("Para z zaworu stabilizatora wpada tu dziurkami pod chłodną wodę i się skrapla. Zbiornik mieści jeden krótki zrzut. Po dłuższym pęka jego membrana i para idzie do obudowy."), "rows": rows }));
        }
        let i = self.plan.item(id)?;
        let rows = match i.kind {
            Vessel | Pool if p.spec.engine.is_none() => {
                let mut v = vec![row("Moc", mw(p.power()))];
                if p.spec.gas.is_some() {
                    v.extend([row("Ciśnienie helu", bar(p.primary.p)), row("Hel za rdzeniem", deg(p.bed.hot))]);
                } else if p.spec.primary.is_some() {
                    v.extend([row("Ciśnienie", bar(p.primary.p)), row("Temperatura wody", deg(p.primary.t))]);
                } else {
                    if !p.spec.open { v.push(row("Ciśnienie", bar(p.vessel.s.p))) }
                    v.extend([row("Temperatura wody", deg(p.vessel.s.t)), level()]);
                }
                if p.spec.heavy { v.push(row("Moderator", format!("{}, {}", part(p.bath.level), deg(p.bath.t)))) }
                v
            }
            Core => vec![row("Moc", mw(p.power())), row("Temperatura paliwa", deg(p.fuel)), row("Pręty wsunięte", part(p.rods)), row("Para w rdzeniu", part(p.void))].into_iter().take(if p.spec.gas.is_some() || p.spec.open { 3 } else { 4 }).collect(),
            // Suche dno PWR nie ma temperatury wody, dopoki woda sie na nim nie zbierze.
            Containment if p.spec.dry() => vec![row("Ciśnienie", bar(p.containment)), row("Woda na dnie", format!("{} t", num(p.spilt() / 1000.0, 0)))],
            Containment => vec![row("Ciśnienie", bar(p.containment)), row("Woda na dnie", deg(p.pool))],
            Turbine => vec![row("Obroty", format!("{} {}", num(3000.0 * p.speed, 0), tr("obr./min"))), row("Para", kgs(p.steam - p.around)), row("Ciśnienie na wlocie", bar(p.vessel.s.p)), row("Ciśnienie na wylocie", bar(if p.spec.split { mid } else { p.back() }))],
            LowTurbine => vec![row("Obroty", format!("{} {}", num(3000.0 * p.speed, 0), tr("obr./min"))), row("Para", kgs(p.steam - p.around - bled)), row("Ciśnienie na wlocie", bar(mid)), row("Woda w parze", part(p.dampness()))],
            Heater => vec![row("Woda przed", deg(p.regen.before)), row("Woda za", deg(p.feed_temp)), row("Para z upustu", kgs(bled)), row("Oddane ciepło", mw(p.feed * (crate::steam::at_t(p.feed_temp).hf - crate::steam::at_t(p.regen.before).hf).max(0.0) / 1000.0))],
            Generator => vec![row("Prąd", mw(p.electric)), row("Sieć", tr(if p.grid { "połączona" } else { "odłączona" }).into())],
            Condenser => vec![row("Ciśnienie", bar(p.back())), row("Temperatura", deg(p.condenser.s.t)), row("Oddane ciepło", mw(p.rejected))],
            Exchanger => vec![row("Oddane ciepło", mw(p.rejected)), row("Woda z basenu", deg(p.vessel.s.t)), row("Woda chłodząca", deg(p.basin))],
            Tower | Sea => vec![row("Oddane ciepło", mw(p.rejected)), row("Ciepła woda", deg(p.outlet())), row("Zimna woda", deg(p.basin))],
            Boiler => vec![row("Para", kgs(p.steam)), row("Ciśnienie", bar(p.vessel.s.p)), row("Temperatura", deg(p.vessel.s.t)), row("Woda w wytwornicy", format!("{} m", num(p.gauge(), 1)))],
            Pressurizer => vec![row("Ciśnienie", bar(p.primary.p)), row("Poziom wody", part(p.primary.level)), row("Temperatura", deg(crate::steam::at_p(p.primary.p.max(1.0)).t))],
            Pump => match p.pumps.iter().position(|x| x.id == i.id) {
                Some(n) => vec![row("Stan", tr(if p.running(n) { "pracuje" } else { "stoi" }).into()), row("Wydajność", part(p.pumps[n].power.abs())), row("Przepływ", kgs(match p.pumps[n].of { Circle::Feed => p.feed, Circle::Cool => p.spec.coolant * p.cooling, Circle::Basin => p.spec.coolant * p.circling, Circle::Recirc => p.spec.core_flow * p.ring() }))],
                None => vec![row("Stan", tr(if p.backup.line(i.id).is_some_and(|n| p.backup.lines[n].on) { "pracuje" } else { "stoi" }).into()), row("Przepływ", kgs(p.injection))],
            },
            Valve | Relief => vec![row("Otwarcie", part(self.part(&self.sight(), i)[4] as f64))],
            Injection => vec![row("Zapas wody", part(p.backup.line(i.id).map_or(1.0, |n| p.backup.lines[n].left))), row("Przepływ", kgs(p.injection))],
            Diesel | Battery | Accumulator | Filter => match p.backup.units.iter().find(|u| u.id == i.id) {
                Some(u) => vec![row("Stan", tr(if u.wet { "zalany" } else if self.part(&self.sight(), i)[4] > 0.5 { "pracuje" } else { "czeka" }).into()), row("Zapas", part(u.left))],
                None => vec![],
            },
            Lid => vec![row("Ciśnienie", bar(p.pressure()))],
            _ if p.spec.engine.is_some() => vec![row("Moc", mw(p.power())), row("Przepływ wodoru", kgs(p.rocket.flow)), row("Ciąg", format!("{} kN", num(p.rocket.thrust, 0)))],
            _ => vec![],
        };
        Some(json!({ "id": id, "name": tr(self.title(i)), "about": tr(if matches!(i.kind, Vessel | Lid) && self.plan.items.iter().any(|v| v.drum) { crate::rbmk::about(i.kind).1 } else { i.kind.about() }), "rows": rows }))
    }

    /// Liczby, ktore widac caly czas: prad, moc, cisnienie, temperatura wody.
    pub fn summary(&self) -> Value {
        if self.still { return json!([]) }
        let p = &self.run.plant;
        let mw = |v: f64| if v.abs() < 1.0 { format!("{} kW", num(v * 1000.0, 0)) } else { format!("{} MW", num(v, if v < 10.0 { 1 } else { 0 })) };
        let mut rows = vec![];
        if p.spec.ship { rows.push((tr("Moc na wale śruby"), mw(p.thrust))) } else if !p.spec.open && p.spec.engine.is_none() { rows.push((tr("Moc generatora"), mw(p.electric))) }
        rows.push((tr("Moc reaktora"), mw(p.power())));
        if !p.spec.open { rows.push((tr("Ciśnienie w reaktorze"), format!("{} bar", num(p.pressure(), 1)))) }
        if p.spec.primary.is_none() && p.spec.engine.is_none() { rows.push((tr("Poziom wody"), format!("{} m", num(p.gauge(), 1)))) }
        json!(rows)
    }
}

/// Niegotowy projekt nie ma modelu, wiec dostaje zastepczy z reaktora, do ktorego jest najbardziej podobny. Liczy sie z niego tylko siatka rdzenia i lustro wody.
fn stand_in(check: &Check, plan: &Plan) -> Check {
    let has = |k: Kind| plan.first(k).is_some();
    let like = if plan.space() { Fuel::Rocket } else if plan.hull.is_some() { Fuel::Sub } else if has(Pool) { Fuel::Pool } else if has(Boiler) || has(Pressurizer) { Fuel::Pwr } else { Fuel::Bwr };
    let mut c = check.clone();
    c.spec = c.spec.or(Some(plan.first(Core).map_or(like, |i| i.fuel).spec()));
    c.notes.clear();
    c
}

/// Srodek i dlugosc najdluzszego poziomego odcinka rury.
fn flat(plan: &Plan, q: &Pipe) -> (V2, f32) {
    let pts = plan.path(q);
    pts.windows(2).map(|s| ([(s[0][0] + s[1][0]) / 2.0, (s[0][1] + s[1][1]) / 2.0], (s[0][0] - s[1][0]).abs())).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((pts[0], 0.0))
}

/// Jaka rura pekla: 0 zadna, 1 z para, 2 z woda, 3 basen, 4 obieg pierwotny.
fn hole(p: &Plant) -> f64 {
    match p.hole { None => 0.0, Some(Break::Steam(_)) => 1.0, Some(Break::Water(_)) => 2.0, Some(Break::Drain(..)) => 3.0, Some(Break::Loop(_)) => 4.0 }
}

fn role_key(r: Role) -> &'static str {
    match r {
        Role::Main => "main",
        Role::Exhaust => "exhaust",
        Role::Bleed => "bleed",
        Role::Cross => "cross",
        Role::Feed => "feed",
        Role::Hot => "hot",
        Role::Cold => "cold",
        Role::Relief => "relief",
        Role::Bypass => "bypass",
        Role::Injection => "injection",
        Role::Reserve => "reserve",
        Role::PoolOut => "pool_out",
        Role::PoolIn => "pool_in",
        Role::HotLeg => "hot_leg",
        Role::ColdLeg => "cold_leg",
        Role::Surge => "surge",
        Role::Suction => "suction",
        Role::Propellant => "propellant",
        Role::Drive => "drive",
        Role::Spent => "spent",
        // Rura w nowej roli rysuje sie jak zwykla, dopoki makieta nie pozna jej nazwy.
        _ => "none",
    }
}

/// Nazwy elektrowni do wyboru.
pub fn names() -> Vec<String> {
    (0..COUNT).filter_map(|n| pick(n, false)).map(|p| tr(&p.name).to_string()).collect()
}

/// Barwa wody o tej temperaturze na wspolnej skali gry.
pub fn tint(t: f64) -> f32 {
    warmth(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::Tap;

    fn sound(v: &Vr, name: &str) {
        let l = v.layout();
        assert_eq!(l["len"].as_u64().unwrap() as usize, v.state().len(), "{name}");
        let [nx, nz] = v.view().grid();
        assert_eq!(v.state().len(), (v.view().cells() + CELL * nx * nz + nx).next_multiple_of(4) + crate::vr_hall::HALL + (v.plan.pipes.len() + 1).next_multiple_of(4), "{name}");
        assert!(v.state().iter().all(|x| x.is_finite()), "{name}");
        // W JSON nieskonczonosc i NaN staja sie nullem, a strona liczy na liczby.
        for i in l["items"].as_array().unwrap() {
            assert!(i["b"].as_array().unwrap().iter().all(|x| x.is_number()), "{name}: {i}");
            for s in i["sockets"].as_array().unwrap() { assert!(s["at"].as_array().unwrap().iter().all(|x| x.is_number()), "{name}: {s}") }
        }
        for q in l["pipes"].as_array().unwrap() {
            assert!(q["pts"].as_array().unwrap().len() > 1 && q["len"].as_f64().unwrap() > 0.0 && q["w"].as_f64().unwrap() > 0.0, "{name}: {q}");
            assert!(q["necks"].as_array().unwrap().iter().all(|x| x.is_number()), "{name}: {q}");
        }
        assert!(l["extent"].as_array().unwrap().iter().all(|x| x.is_number()), "{name}");
        for i in v.plan.items.iter().map(|i| i.id).chain(v.plan.pipes.iter().map(|q| q.id)) {
            let t = v.info(i).unwrap();
            assert!(t["rows"].as_array().unwrap().len() <= 4, "{name}: {t}");
            assert!(!t.to_string().contains("NaN") && !t.to_string().contains("inf"), "{name}: {t}");
        }
        assert!(v.info(u32::MAX).is_none());
    }

    /// Nastawnia czyta alarmy z miejsc 89 i 90, a ich kolejnosc z ukladu.
    #[test]
    fn alarmy_ida_do_nastawni() {
        let mut v = Vr::ready(0, false).unwrap();
        v.step(0.1);
        assert_eq!(v.state()[89..91], [0.0, 0.0]);
        v.run.plant.blackout();
        v.step(1.0);
        let (s, a) = (v.state(), v.run.plant.alarms);
        assert!(a.lit != 0 && s[89] == a.lit as f32 && s[90] == a.first.unwrap() as f32 + 1.0);
        let l = v.layout();
        let list = l["alarms"].as_array().unwrap();
        assert_eq!(list.len(), crate::alarm::COUNT);
        assert_eq!(list[s[90] as usize - 1]["key"], "grid");
    }

    /// Zapisana chwila wraca co do liczby w swiezo wczytanej elektrowni i idzie dalej tak samo, takze po awarii.
    #[test]
    fn chwila_wraca_po_ponownym_wczytaniu() {
        for (n, f) in names().into_iter().enumerate() {
            let causes: Vec<_> = Vr::ready(n, false).unwrap().faults().into_iter().map(|f| f.0).collect();
            for cause in std::iter::once("").chain(causes) {
                let mut a = Vr::ready(n, false).unwrap();
                a.run.speed = 3.0;
                if !cause.is_empty() { a.act(cause); }
                for _ in 0..40 { a.step(0.1) }
                let mut b = Vr::ready(n, false).unwrap();
                b.restore(&a.save()).unwrap_or_else(|e| panic!("{f:?} {cause}: {e}"));
                assert_eq!(a.cause, b.cause, "{f:?}");
                assert_eq!(a.since, b.since, "{f:?} {cause}");
                assert_eq!(serde_json::to_value(&a.run.plant).unwrap(), serde_json::to_value(&b.run.plant).unwrap(), "{f:?} {cause}");
                let far = a.state().iter().zip(b.state()).enumerate().find(|(_, (x, y))| (*x - *y).abs() > 1.0e-3 * x.abs().max(1.0));
                assert!(far.is_none(), "{f:?} {cause}: {far:?}");
            }
        }
        let mut v = Vr::ready(0, false).unwrap();
        let before = v.state().to_vec();
        assert!(v.restore("{}").is_err() && v.restore("bzdura").is_err());
        assert_eq!(before, v.state(), "zly zapis niczego nie rusza");
    }

    /// Kazdy gotowy projekt daje uklad i skonczone liczby, takze z hala paliwa i po minucie pracy.
    #[test]
    fn kazdy_gotowiec_ma_diorame() {
        for (n, f) in names().into_iter().enumerate() {
            for hall in [false, true] {
                let mut v = Vr::ready(n, hall).unwrap_or_else(|e| panic!("{f:?}: {e}"));
                sound(&v, &format!("{f:?}"));
                v.run.speed = 10.0;
                for _ in 0..60 { v.step(0.1) }
                sound(&v, &format!("{f:?} po minucie"));
                assert!(v.state()[1] > 0.5, "{f:?}: moc {}", v.state()[1]);
            }
        }
        assert!(Vr::ready(COUNT, false).is_err());
        assert_eq!(names().len(), COUNT);
    }

    /// Rura, ktora odchodzi od innej rury: obejscie turbiny wziete prosto z rury parowej.
    #[test]
    fn odnoga_ma_diorame() {
        for f in [Fuel::Bwr, Fuel::Pwr] {
            let mut p = Plan::preset(f);
            let c = p.check();
            let by = c.chains.iter().find(|c| c.role == Role::Bypass).unwrap();
            // Ciag zaczyna sie rura parowa i zaworem na niej, wspolnymi z turbina.
            let (pipe, valve) = (by.pipes.iter().find(|q| c.role(q.0).0 == Role::Bypass).unwrap().0, by.gear.iter().find(|g| c.gear(g.0).0 == Role::Bypass).unwrap().0);
            p.pipes.retain(|q| q.id != pipe);
            p.tidy();
            let c = p.check();
            let main = p.pipes.iter().filter(|q| c.role(q.id).0 == Role::Main).flat_map(|q| p.path(q).windows(2).map(|s| [(s[0][0] + s[1][0]) / 2.0, (s[0][1] + s[1][1]) / 2.0]).collect::<Vec<_>>());
            let (p, _) = main.filter_map(|m| p.branch_at(m, 5.0)).find_map(|m| p.tie(Tap::Pipe(m), Tap::Port((valve, 0)), &[])).expect("obejscie");
            let mut v = Vr::new(p).unwrap();
            assert!(v.plan.first(Joint).is_some());
            for _ in 0..60 { v.step(0.1) }
            sound(&v, &format!("{f:?} z odnoga"));
        }
    }

    /// Zapisy z gry: z zaliczonego zlecenia liczy sie pierwszy wiersz, z kopii roboczej drugi, a zly plik daje zdanie w jezyku gracza.
    #[test]
    fn zapisy_z_gry() {
        let (new, old) = (Plan { name: "Nowa".into(), ..Plan::preset(Fuel::Bwr) }, Plan { name: "Dawna".into(), ..Plan::preset(Fuel::Pwr) });
        let line = |p: &Plan| serde_json::to_string(p).unwrap();
        let both = format!("{}\n{}", line(&new), line(&old));
        let home = r#"{"file":"Nowa.json","sum":7,"name":"Nowa","title":"Nowa"}"#;
        for t in [both.clone(), both.replace('\n', "\r\n"), line(&new), new.save(), format!("null\n{}", new.save()), format!("{home}\n{}", new.save())] {
            assert_eq!(Vr::load(&t).unwrap_or_else(|e| panic!("{e}: {}", &t[..60])).plan.name, "Nowa");
        }
        let file = |mw: f64| ORDERS.iter().find(|o| o.mw == mw).unwrap().done_file();
        let name = |f: &str, t: &str| entry(f, t).map(|v| (v["kind"].as_str().unwrap().to_string(), v["name"].as_str().unwrap().to_string()));
        let is = |kind: &str, name: &str| Some((kind.to_string(), name.to_string()));
        assert_eq!(name(&format!("projekty/{}", file(1350.0)), &both), is("order", "Wojewódzkie miasto: 1350 MW"));
        assert_eq!(name("projekty/kopia-3.txt", &format!("{home}\n{}", new.save())), is("copy", "Nowa"));
        assert_eq!(name("Nowa.json", &new.save()), is("plan", "Nowa"));
        assert_eq!(name(DRAWN, &new.save()), is("drawn", "Nowa"));
        assert_eq!(name(&format!("projekty/{DRAWN}"), &Plan { name: " ".into(), ..new.clone() }.save()), is("drawn", "Nowy projekt"));
        assert!(entry(&file(450.0), &both).unwrap()["at"].as_u64() < entry(&file(2000.0), &both).unwrap()["at"].as_u64());
        assert!(name("puste.json", &Plan { unit: 20.0, ..Default::default() }.save()).is_none() && name("zly.json", "{").is_none());
        // Gdy pierwszy wiersz jest uszkodzony, dawna elektrownia z drugiego go nie udaje.
        let torn = both[100..].to_string();
        let bad = ["", "null", "{", "to nie jest zapis", r#"{"a": 1}"#, &both[..200], &torn, home];
        for (english, says, mark) in [(false, "Jest uszkodzony", "Miasteczko: 450 MW (uszkodzony plik)"), (true, "It is damaged", "Small town: 450 MW (damaged file)")] {
            crate::tr::set_english(english);
            for t in bad {
                let e = Vr::load(t).err().unwrap_or_else(|| panic!("wczytane: {t}"));
                assert!(e.starts_with(says) && !e.contains("line"), "{e}");
                assert_eq!(name(&file(450.0), t), is("order", mark));
            }
        }
        crate::tr::set_english(false);
    }

    /// Najwieksza elektrownia ma obie nowe czesci: generator stoi za modulem, karty pokazuja liczby z modelu, a po zatrzymaniu upust ustaje.
    #[test]
    fn duza_elektrownia() {
        let mut v = Vr::ready(READY.len(), false).unwrap();
        for _ in 0..200 { v.step(0.1) }
        assert!((1950.0..2150.0).contains(&v.run.plant.electric), "{}", v.run.plant.electric);
        let l = v.layout();
        let item = |k: &str| l["items"].as_array().unwrap().iter().find(|i| i["kind"] == k).unwrap_or_else(|| panic!("{k}")).clone();
        let x = |i: &Value, n: usize| i["b"][n].as_f64().unwrap();
        let (t, m, g, h) = (item("turbine"), item("low_turbine"), item("generator"), item("heater"));
        assert!(x(&t, 2) < x(&m, 0) && x(&m, 2) < x(&g, 0) && ((x(&g, 1) + x(&g, 3)) / 2.0 - m["inner"]["axle"].as_f64().unwrap()).abs() < 1.0);
        for (i, y) in [(&m, m["inner"]["sump"].as_f64()), (&h, h["inner"]["sump"].as_f64())] {
            let y = y.unwrap();
            assert!(y > x(i, 1) && y < x(i, 3) && (v.state()[i["at"].as_u64().unwrap() as usize] as f64 - y).abs() < 1.0, "{i}");
        }
        assert!(h["ducts"].as_array().unwrap().len() > 4);
        let card = |v: &Vr, id: &Value, k: usize| {
            let t = v.info(id.as_u64().unwrap() as u32).unwrap();
            println!("{t}");
            t["rows"][k][1].as_str().unwrap().split([' ', '%']).next().unwrap().replace(',', ".").parse::<f64>().unwrap()
        };
        let pipe = |r: &str| l["pipes"].as_array().unwrap().iter().find(|q| q["role"] == r).unwrap_or_else(|| panic!("{r}"))["id"].clone();
        let flow = ["bleed", "cross", "exhaust", "main"].map(|r| card(&v, &pipe(r), 0));
        assert!(flow[0] > 50.0 && flow[1] == flow[2] && (flow[0] + flow[1] - flow[3]).abs() < 2.0, "{flow:?}");
        assert!(card(&v, &pipe("cross"), 1) > 9.0 && card(&v, &t["id"], 3) > 9.0 && (15.0..22.0).contains(&card(&v, &m["id"], 3)));
        assert!(card(&v, &h["id"], 1) - card(&v, &h["id"], 0) > 20.0 && card(&v, &h["id"], 3) > 50.0);
        v.scram();
        for _ in 0..1200 { v.step(0.1) }
        assert!(card(&v, &pipe("bleed"), 0) < 5.0 && card(&v, &pipe("cross"), 1) < 5.0);
        sound(&v, "duza po zatrzymaniu");
    }

    /// Zapis gracza wraca jako ta sama elektrownia, a zly plik i pusty rysunek daja opis bledu.
    #[test]
    fn zapis_gracza_i_bledy() {
        let p = Plan::ready(Fuel::Bwr);
        let v = Vr::load(&p.save()).unwrap();
        assert_eq!(v.plan.items, p.items);
        assert!(Vr::load("{}").is_err());
        assert!(Vr::load(&Plan { unit: 20.0, ..Default::default() }.save()).is_err_and(|e| e.starts_with("Na rysunku")));
    }

    /// Rysunek w trakcie budowy: bez dowolnego elementu, bez dowolnej rury albo z samym poczatkiem. Kazdy da sie obejrzec, a niegotowy stoi zimny.
    #[test]
    fn niegotowy_projekt_stoi() {
        let look = |p: Plan, what: &str| {
            let ready = p.check().ready();
            let mut v = Vr::new(p).unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(v.still, !ready, "{what}");
            sound(&v, what);
            if ready { return }
            let was = v.state().to_vec();
            v.act("melt");
            v.scram();
            v.power(0.5);
            v.step(0.1);
            v.again();
            assert_eq!(was, v.state(), "{what}");
            assert!(was[..4].iter().all(|x| *x == 0.0) && was[17] == 0.0 && was[26] == 0.0, "{what}");
            assert!(v.layout()["still"].as_str().is_some_and(|s| s.len() > 60 && s.ends_with('.')), "{what}: {}", v.layout()["still"]);
            assert!(v.panel()["faults"].as_array().unwrap().is_empty() && v.panel()["drives"] == false && v.summary().as_array().unwrap().is_empty(), "{what}");
        };
        for f in READY {
            let whole = Plan::ready(f);
            assert!(Vr::new(whole.clone()).unwrap().layout()["still"].is_null());
            for i in &whole.items {
                let mut p = whole.clone();
                p.remove(i.id);
                if !p.items.is_empty() { look(p, &format!("{f:?} bez {:?}", i.kind)) }
                look(Plan { items: vec![i.clone()], pipes: vec![], ..whole.clone() }, &format!("{f:?}, sam {:?}", i.kind));
            }
            for n in 0..whole.pipes.len() {
                let mut p = whole.clone();
                p.pipes.remove(n);
                look(p, &format!("{f:?} bez rury {n}"));
            }
            for n in (1..whole.items.len()).step_by(3) {
                let mut p = whole.clone();
                for i in &whole.items[n..] { p.remove(i.id) }
                look(p, &format!("{f:?}, pierwsze {n}"));
            }
        }
    }

    /// Stan pokazuje to samo co gra: SCRAM wsuwa prety i gasi rdzen, a rura parowa pustoszeje za zaworem.
    #[test]
    fn stan_idzie_za_modelem() {
        let mut v = Vr::ready(0, false).unwrap();
        let rods = |v: &Vr| { let [nx, nz] = v.view().grid(); let at = v.view().cells() + CELL * nx * nz; v.state()[at..at + nx].iter().sum::<f32>() / nx as f32 };
        let (was, lit) = (rods(&v), v.state()[1]);
        assert!(was < 0.9 && lit > 0.9, "{was} {lit}");
        v.run.plant.trip(crate::plant::Trip::Manual);
        for _ in 0..100 { v.step(0.1) }
        assert!(rods(&v) > 0.95 && v.state()[1] < 0.2 && v.state()[16] == 1.0, "{} {}", rods(&v), v.state()[1]);
    }

    /// Pokaz wymiany paliwa prowadzi hak przez cala wymiane, a stan hali zmienia sie razem z nim.
    #[test]
    fn wymiana_paliwa_w_stanie() {
        for n in [1, 2] {
            let mut v = Vr::ready(n, true).unwrap();
            let at = v.layout()["hala"]["at"].as_u64().unwrap() as usize;
            assert!(at % 4 == 0 && v.state()[at] == 1.0, "{n}");
            let full = |v: &Vr| v.state()[at + 60..at + 92].iter().filter(|x| **x > -0.5).count();
            let was = full(&v);
            assert!(v.refuel("pokaz"), "{n}");
            let (mut hung, mut most, mut steps) = (false, 0, 0);
            while v.show.is_some() && steps < 40_000 {
                v.step(0.05);
                steps += 1;
                hung |= v.state()[at + 7] == 2.0;
                most = most.max(full(&v));
            }
            assert!(v.show.is_none() && hung && most > was, "{n}: {steps} {hung} {was} {most}");
        }
        assert!(Vr::ready(1, false).unwrap().layout()["hala"].is_null());
    }

    /// Kazda awaria z listy daje sie wlaczyc, scena dostaje same skonczone liczby, a "Od nowa" przywraca prace.
    #[test]
    fn awarie_i_od_nowa() {
        for (n, f) in names().into_iter().enumerate() {
            let mut v = Vr::ready(n, true).unwrap();
            assert!(v.calm(), "{f:?}");
            for (key, _) in v.faults() {
                let name = format!("{f:?} {key}");
                v.run.speed = v.act(key);
                if key != "eject" { assert!(v.ongoing(key), "{name}") }
                for _ in 0..200 { v.step(0.05) }
                sound(&v, &name);
                assert!(!v.calm(), "{name}");
                assert_eq!(v.panel()["faults"].as_array().unwrap().len(), v.faults().len(), "{name}");
                v.again();
                v.run.speed = 1.0;
                assert!(v.calm() && v.state()[1] > 0.9 && v.state()[0] == 0.0, "{name}");
            }
            if { let k = &v.run.plant.spec; k.engine.is_none() && !k.magic } {
                // W RBMK prety zjezdzaja 18 sekund.
                v.scram();
                for _ in 0..250 { v.step(0.1) }
                assert!(v.state()[16] == 1.0 && v.state()[1] < 0.2, "{f:?}");
                v.power(1.0);
                assert!(v.run.plant.auto || v.run.plant.scram.is_some(), "{f:?}");
            }
        }
    }

    /// Awarie dochodza do konca, a stan mowi stronie, co ma pokazac: stopiony rdzen, stop na dnie, dziure, wybuch.
    #[test]
    fn ciezkie_awarie_do_konca() {
        // Rdzen bez wody w BWR: stop przepala dno, a wodor rozrywa hale. W PWR ten sam wodor spala sie w duzej obudowie.
        for (n, burst) in [(0, true), (1, false)] {
            let mut v = Vr::ready(n, false).unwrap();
            v.run.speed = v.act("melt");
            let mut seen = [false; 4];
            for _ in 0..1500 {
                v.step(1.0 / 60.0);
                let s = v.state();
                for (k, now) in [s[41] > 0.3 && s[42] > 2000.0, s[33] > 0.0 && s[44] > 0.0, s[60] > 0.2, s[17] > 0.0].into_iter().enumerate() { seen[k] |= now }
            }
            let cells = &v.state()[v.view().cells()..];
            assert_eq!(seen, [true, true, true, burst], "{:?}", v.run.plant.events);
            assert!(cells.chunks(CELL).take(v.view().grid()[0] * v.view().grid()[1]).any(|c| c[0] == -1.0));
            let q = v.panel();
            assert!(q["spent"] == true && q["faults"].as_array().unwrap().iter().all(|f| f["on"] == true || f["off"] == true), "{q}");
            sound(&v, "melt");
        }
        // Czarnobyl: SCRAM przy malej mocy zrywa pokrywe, a drugi wybuch rozrzuca rdzen.
        let mut v = Vr::ready(2, false).unwrap();
        v.run.speed = v.act("night");
        v.scram();
        for _ in 0..600 { v.step(1.0 / 60.0) }
        let s = v.state();
        assert!(s[19] > 0.0 && s[34] == 1.0 && s[55] > 1.6 && s[56].abs() > 0.1, "{:?}", v.run.plant.events);
        sound(&v, "night");
        // Peknieta rura: miejsce i sila strugi, w PWR mgla w obudowie.
        let mut v = Vr::ready(1, false).unwrap();
        v.act("loop");
        for _ in 0..300 { v.step(0.1) }
        let s = v.state();
        assert!(s[52] > 0.1 && s[53] == 1.0 && s[54] == 1.0 && s[60] > 0.005 && s[49] > 0.0, "{:?}", &s[48..61]);
    }

    /// Woda stoi w rurze tylko tam, dokad siega lustro.
    #[test]
    fn woda_w_rurach() {
        let v = Vr::ready(0, false).unwrap();
        let l = v.layout();
        let state = |role: &str| {
            let q = l["pipes"].as_array().unwrap().iter().find(|q| q["role"] == role).unwrap();
            let at = q["at"].as_u64().unwrap() as usize;
            (v.state()[at..at + TUBE].to_vec(), q["len"].as_f64().unwrap() as f32)
        };
        let (feed, len) = state("feed");
        assert!(feed[0] > 10.0 && feed[10] == 1.0 && (feed[6] >= len - 0.1 || feed[8] >= len - 0.1), "{feed:?} {len}");
        let (main, _) = state("main");
        assert!(main[0] > 10.0 && main[3] > 0.5 && main[6] == 0.0 && main[8] == 0.0, "{main:?}");
    }

    /// Przeplywomierz: przy pelnej mocy pokazuje tyle, ile plynie, a po zatrzymaniu pomp i turbiny spada.
    #[test]
    fn przeplyw_w_rurach() {
        for n in [1, 2] {
            let mut v = Vr::ready(n, false).unwrap();
            for _ in 0..60 { v.step(1.0 / 60.0) }
            let l = v.layout();
            let at = |role: &str| { let q = l["pipes"].as_array().unwrap().iter().rev().find(|q| q["role"] == role).unwrap(); (q["flow"].as_u64().unwrap() as usize, q["top"].as_f64().unwrap() as f32) };
            let orbit = (l["around"]["flow"].as_u64().unwrap() as usize, l["around"]["top"].as_f64().unwrap() as f32);
            for (k, top) in ["main", "exhaust", "feed", "hot", "cold"].map(at).into_iter().chain([orbit]) { assert!((0.8..1.1).contains(&(v.state()[k] / top)), "{n}: {} z {top}", v.state()[k]) }
            assert_eq!(v.state()[at("bypass").0], 0.0);
            // Pauza niczego nie zatrzymuje.
            v.step(0.0);
            assert!(v.state()[at("feed").0] > 0.8 * at("feed").1);
            v.act("blackout");
            for _ in 0..600 { v.step(0.1) }
            for r in ["main", "exhaust", "feed", "cold"] { let (k, top) = at(r); assert!(v.state()[k].abs() < 0.1 * top, "{n} {r}: {} z {top}", v.state()[k]) }
            // Zostaje sam obieg naturalny.
            assert!(v.state()[orbit.0] < 0.5 * orbit.1, "{n}: {}", v.state()[orbit.0]);
        }
    }

    /// Pole 88: burza nadciaga od zapowiedzi, a po godzinie od zerwania linii mija.
    #[test]
    fn burza_nadciaga_i_mija() {
        let g = |t| gale(1000.0, 3000.0, t);
        assert_eq!((g(0.0), g(1000.0), g(3000.0), g(6600.0), g(9000.0)), (0.0, 0.0, 1.0, 1.0, 0.0));
        assert!(g(1500.0) < g(2900.0) && g(2900.0) < 0.81);
    }

    /// Pola 77-87: rozerwana turbina, miasto budzone po dzielnicy i wyposazenie obudowy, ktore naprawde pracuje.
    #[test]
    fn turbina_miasto_i_wyposazenie() {
        let mut v = Vr::ready(0, false).unwrap();
        v.act("turbine");
        for _ in 0..400 { v.step(0.05) }
        let s = v.state();
        assert!(s[80] == 3.0 && s[81] > 1.0 && s[87] > 0.0 && s[5] < 1.0, "{:?}", &s[80..88]);
        let mut v = Vr::ready(0, false).unwrap();
        assert!(v.state()[83] == 0.0 && v.state()[84] == 1.0, "{:?}", &v.state()[80..88]);
        v.act("island");
        for _ in 0..40 { v.step(0.05) }
        let dark = v.state()[84];
        assert!(v.state()[83] == 1.0 && dark < 0.5, "{dark}");
        for _ in 0..200 { v.step(0.1) }
        v.act("island");
        for _ in 0..40 { v.step(0.05) }
        assert!(v.state()[84] > dark && v.state()[84] < 1.0, "{dark} {}", v.state()[84]);
        let mut v = Vr::ready(1, false).unwrap();
        let kit = |v: &Vr| v.layout()["items"].as_array().unwrap().iter().find(|i| i["kind"] == "containment").unwrap()["kit"].clone();
        assert!(kit(&v)["spray"] == false, "{}", kit(&v));
        v.equip(true);
        assert!(["spray", "plates", "dish"].iter().all(|k| kit(&v)[k] == true), "{}", kit(&v));
        v.act("loop");
        v.run.speed = 10.0;
        let mut rain = 0.0f32;
        for _ in 0..1500 { v.step(0.1); rain = rain.max(v.state()[77]) }
        assert_eq!(rain, 1.0);
        sound(&v, "equip");
    }
}
