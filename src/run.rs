//! Pracujaca elektrownia: model, historia do wykresow, ruch na ekranie, efekty i dzwieki.

use crate::audio::{Snd, ALARM, BOIL, HUM, LOOPS, STEAM};
use crate::fx::{Fx, Puff};
use crate::hall::{Hall, News};
use crate::paint::V2;
use crate::plan::{Check, Item, Kind, Plan, Role};
use crate::plant::bench::Bench;
use crate::plant::{Break, Plant};
use crate::scene::Motion;
use crate::shift::Shift;
#[path = "run_rocket.rs"]
mod rocket;

/// Punkt historii: moc, prad, cisnienie, poziom, proznia [kPa], woda chlodzaca [C], ksenon [pcm], stabilizator [%], bor [ppm].
/// Magiczne zrodlo ma na koncu wlasna temperature, temperature wody i pare [g/s].
pub type Point = [f32; 10];

pub struct Run {
    pub plant: Plant,
    pub motion: Motion,
    pub fx: Fx,
    pub speed: f32,
    pub paused: bool,
    pub history: Vec<Point>,
    /// Co ile sekund jest punkt historii.
    pub every: f64,
    next: f64,
    left: f64,
    /// Ile krokow minelo od ostatniego rachunku dwoch blokow.
    beat: usize,
    /// Dziura w rurze: miejsce, kierunek i co z niej leci.
    pub hole: Option<(V2, V2, Role)>,
    pub rods_goal: f64,
    pub sounds: Vec<(Snd, f32, f32)>,
    pub loops: [f32; LOOPS],
    seen: usize,
    flew: bool,
    blew: bool,
    split: bool,
    fell: bool,
    tera: bool,
    /// Kiedy cos wybuchlo: na chwile wracamy do zwyklego tempa.
    pub news: bool,
    /// Reaktor z peknieta rurka jest pelny, a wtrysk dalej leje.
    pub brim: bool,
    /// Rozruch krok po kroku: co juz sie udalo. Brak, gdy elektrownia zaczyna od pelnej mocy.
    pub steps: Option<[bool; 5]>,
    /// Scenariusz TMI: ile zdarzen z przebiegu juz bylo.
    tmi: Option<usize>,
    /// Scenariusz Fukushimy trwa.
    pub fuku: bool,
    /// Dyzur z ocena.
    pub shift: Option<Shift>,
    /// Warsztat z samouczka: liczy sie tylko jeden element.
    pub bench: Option<Bench>,
    /// Hala paliwa; brak, gdy ten reaktor wymienia paliwo inaczej.
    pub hall: Option<Hall>,
    /// Elektrownia sprzed ustalenia wskazan: tylko tu widac awarie, ktora przychodzi w pierwszych sekundach.
    raw: Box<Plant>,
    /// Do nastepnego trzasku licznika.
    tick: f32,
}

/// Co tyle krokow miasto liczy prad z dwoch blokow.
const BEAT: usize = 100;
/// Od trzesienia ziemi do utraty pradu w bloku 1 minelo 51 minut.
const WAVE: f64 = 51.0 * 60.0;

impl Run {
    pub fn new(check: &Check, plan: &Plan) -> Option<Self> {
        let mut plant = check.plant()?;
        let mut raw = Box::new(plant.clone());
        // Chwila na ustalenie wskazan.
        let mut bench = plan.bench.map(|rig| Bench::new(rig, plant.spec));
        match &mut bench {
            Some(b) => for _ in 0..2000 { b.step(&mut plant) },
            None => plant.run(20.0),
        }
        plant.events.clear();
        plant.time = 0.0;
        plant.peak = 0.0;
        crate::pilot::measure(&mut plant);
        crate::pilot::board(&mut plant, check.program.as_ref());
        (raw.full, raw.pilot) = (plant.full, plant.pilot.clone());
        let hall = Hall::new(&plant).filter(|_| bench.is_none());
        let mut fx = Fx::default();
        fx.floor = plan.floor() - 2.0;
        fx.room = plan.first(Kind::Containment).map(|b| [b.at[0] + 22.0, b.at[1] + 22.0, b.at[0] + b.size[0] - 22.0, b.at[1] + b.size[1] - 22.0]);
        Some(Run {
            rods_goal: plant.rods,
            plant,
            motion: Motion::default(),
            fx,
            // W warsztacie skutek ma byc widoczny od razu.
            speed: if bench.is_some() { 10.0 } else { 1.0 },
            paused: false,
            history: vec![],
            every: 0.5,
            next: 0.0,
            left: 0.0,
            beat: 0,
            hole: None,
            sounds: vec![],
            loops: [0.0; LOOPS],
            seen: 0,
            flew: false,
            blew: false,
            split: false,
            fell: false,
            tera: false,
            news: false,
            brim: false,
            steps: None,
            tmi: None,
            fuku: false,
            shift: None,
            bench,
            hall,
            raw,
            tick: 0.0,
        })
    }

    /// Cofa sie do pierwszej sekundy pelnej mocy.
    pub fn rewind(&mut self) {
        self.plant = (*self.raw).clone();
        self.rods_goal = self.plant.rods;
    }
    /// Ta sama elektrownia, ale zimna i wylaczona.
    pub fn cold(check: &Check, plan: &Plan) -> Option<Self> {
        let mut r = Self::new(check, plan)?;
        r.plant.cool_down();
        r.rods_goal = 1.0;
        r.steps = Some([false; 5]);
        Some(r)
    }

    /// Zwykla praca, bez scenariusza i dyzuru: mozna przeskakiwac miesiace i wymieniac paliwo.
    pub fn calm(&self) -> bool {
        self.shift.is_none() && self.bench.is_none() && !self.fuku && self.tmi.is_none() && self.plant.spec.refuels()
    }
    pub fn month(&mut self) -> bool {
        let done = self.plant.month();
        self.rods_goal = self.plant.rods;
        if let Some(h) = &mut self.hall { h.grow(30.0) }
        done
    }
    /// Postoj zeruje zegar, wiec wykresy zaczynaja sie od nowa.
    fn anew(&mut self) {
        (self.next, self.every, self.left, self.seen) = (0.0, 0.5, 0.0, 0);
        self.history.clear();
        self.rods_goal = 1.0;
    }
    pub fn open_up(&mut self) -> bool {
        if !self.plant.open_up() { return false }
        self.anew();
        self.steps = None;
        true
    }
    pub fn close_up(&mut self) {
        self.plant.close_up();
        if let Some(h) = &mut self.hall { h.closed() }
        self.anew();
        self.steps = Some([false; 5]);
    }

    /// Noc 26 kwietnia 1986: mala moc, prety wyciagniete, pompy zwalniaja.
    pub fn night(&mut self) {
        let p = &mut self.plant;
        (p.auto, p.guard) = (false, false);
        // Doba na polowie mocy, potem spadek prawie do zera: ksenon narasta.
        p.history(&[(0.5, 23.0), (0.01, 1.5)]);
        p.hold(0.0625, 0.0, 900.0);
        p.recirc_on = false;
        p.events.push((p.time, "Mała moc, pręty wyciągnięte, pompy zwalniają"));
        self.rods_goal = 0.0;
        self.speed = 1.0;
    }

    /// 28 marca 1979, Three Mile Island: pompy zasilajace staja, zawor stabilizatora sie zacina,
    /// a operatorzy wylaczaja wtrysk, bo wskaznik pokazuje pelny stabilizator.
    pub fn three_mile(&mut self) {
        let p = &mut self.plant;
        p.stuck = true;
        p.feed_on = false;
        p.feed = 0.0;
        p.injection_ok = false;
        p.stop_turbine("Stają pompy zasilające, turbina odcięta");
        self.tmi = Some(0);
        self.speed = 1.0;
    }

    /// Reaktor z kulami bez niczego: ani dmuchawy, ani pomp, ani automatu, a prety zostaja tam, gdzie byly.
    pub fn leave_alone(&mut self) {
        let p = &mut self.plant;
        (p.auto, p.guard) = (false, false);
        p.blackout();
        p.events.push((p.time, "Wszystko wyłączone, pręty zostają na miejscu"));
        self.rods_goal = p.rods;
        self.speed = 60.0;
    }

    /// 11 marca 2011, Fukushima: trzesienie ziemi odcina siec, a po 51 minutach fala zalewa diesle.
    pub fn fukushima(&mut self) {
        self.plant.quake();
        self.fuku = true;
        self.motion.quake = 7.0;
        self.speed = 1.0;
        self.sounds.push((Snd::Groan, 0.9, 0.6));
        self.sounds.push((Snd::Debris, 0.5, 0.6));
    }

    /// Dalszy ciag tamtego dnia: zasilanie po osmiu minutach, pompy obiegowe stop po stu.
    fn follow(&mut self) {
        if self.fuku && !self.plant.backup.flooded && self.plant.time > WAVE {
            self.plant.drown();
            self.motion.wave = 0.01;
            // Fale trzeba zobaczyc, wiec czas wraca do zwyklego tempa.
            (self.speed, self.left) = (1.0, 0.0);
            self.sounds.push((Snd::Groan, 1.0, 0.5));
            self.sounds.push((Snd::Debris, 0.9, 0.6));
        }
        let Some(n) = self.tmi else { return };
        let p = &mut self.plant;
        if n == 0 && p.time > 480.0 {
            p.feed_on = true;
            p.events.push((p.time, "Ktoś otwiera zawory: woda znów płynie do wytwornicy"));
            self.tmi = Some(1);
        } else if n == 1 && p.time > 6000.0 {
            // Tylko jezeli nikt nie uratowal reaktora wczesniej.
            if p.primary.void > 0.2 && p.recirc_on {
                p.recirc_on = false;
                p.events.push((p.time, "Pompy obiegowe drżą od pary: operatorzy je zatrzymują"));
            }
            self.tmi = None;
        }
    }

    /// Dziura w rurze `pipe`.
    pub fn burst(&mut self, at: V2, dir: V2, pipe: u32, check: &Check, plan: &Plan, height: f64) {
        let role = check.role(pipe).0;
        let p = &mut self.plant;
        p.outside = !self.fx.room.is_some_and(|r| at[0] > r[0] && at[1] > r[1] && at[0] < r[2] && at[1] < r[3]);
        p.guards = role == Role::Main && check.behind(plan, pipe, Kind::Valve);
        // Przed pompa zasilajaca nie ma cisnienia reaktora: ginie tylko woda ze skraplacza.
        let dry = role == Role::Feed && !check.behind(plan, pipe, Kind::Pump);
        let big = p.spec.steam.max(1.0) / 2122.0;
        match role {
            Role::Relief if p.spec.primary.is_some() => p.hole = Some(Break::Loop(0.002)),
            Role::Main | Role::Bypass | Role::Relief => p.hole = Some(Break::Steam(0.08 * big)),
            Role::Feed if dry => {}
            Role::Injection | Role::Reserve if p.spec.primary.is_some() => p.hole = Some(Break::Loop(0.006 * big.max(0.05))),
            Role::Feed | Role::Injection | Role::Reserve if !p.spec.open => p.hole = Some(Break::Water(0.06 * big)),
            Role::PoolOut | Role::PoolIn | Role::Injection | Role::Reserve | Role::Feed => {
                p.hole = Some(Break::Drain(0.004, height));
                p.cooling_set = 0.0;
            }
            Role::Hot | Role::Cold => p.cooling_ok = false,
            Role::Exhaust => p.air_leak = true,
            Role::HotLeg | Role::ColdLeg | Role::Surge => p.hole = Some(Break::Loop(0.010 * big.max(0.05))),
            Role::Suction | Role::Propellant | Role::Drive | Role::Spent => p.rocket.leak = true,
            Role::None => return,
        }
        if role == Role::Feed {
            p.feed_on = false;
        }
        self.hole = Some((at, dir, role));
        self.sounds.push((Snd::Crack, 0.9, 1.0));
        self.fx.shake = self.fx.shake.max(0.12);
        self.plant.events.push((self.plant.time, "Pęka rura"));
    }

    pub fn step(&mut self, dt: f32, plan: &Plan) {
        self.news = false;
        if self.shift.as_ref().is_some_and(|s| s.done) {
            self.loops = [0.0; LOOPS];
            return;
        }
        if self.paused {
            return;
        }
        if let Some(s) = &mut self.shift { s.watch(dt) }
        let sim = dt as f64 * self.speed as f64;
        // Przy otwartym reaktorze elektrownia stoi, a czas liczy hala.
        if !self.plant.outage { self.left += sim }
        while self.left > 0.0 {
            if let Some(b) = &mut self.bench {
                b.step(&mut self.plant);
            } else {
                self.nudge();
                self.plant.step();
            }
            self.follow();
            if let Some(s) = &mut self.shift {
                s.step(&mut self.plant, 0.01);
                if s.done { self.left = 0.0 }
            }
            self.left -= 0.01;
            self.note();
        }
        self.wrap_up(dt, sim, plan);
    }
    /// Kolejne kroki modelu bez dyzuru i bez ruchu na ekranie.
    fn tick(&mut self, n: usize) {
        for _ in 0..n {
            self.nudge();
            self.plant.step();
            self.note();
        }
    }
    /// Dwa bloki jednego miasta: ten na ekranie i drugi, ktory pracuje w tle tym samym tempem. Miasto liczy prad obu raz na sekunde modelu.
    pub fn pair(&mut self, other: &mut Run, dt: f32, plan: &Plan) {
        self.news = false;
        let Some(mut s) = self.shift.take_if(|s| !s.done) else {
            self.loops = [0.0; LOOPS];
            return;
        };
        if self.paused {
            self.shift = Some(s);
            return;
        }
        s.watch(dt);
        let sim = dt as f64 * self.speed as f64;
        self.left += sim;
        // Przy zwyklym tempie to kilkaset krokow i nie oplaca sie ich dzielic, a przegladarka ma jeden watek.
        let split = cfg!(not(target_arch = "wasm32")) && sim > 3.0;
        while self.left > 0.0 && !s.done {
            let n = ((self.left / 0.01).ceil() as usize).min(BEAT - self.beat);
            if split {
                std::thread::scope(|t| { t.spawn(|| other.tick(n)); self.tick(n) });
            } else {
                self.tick(n);
                other.tick(n);
            }
            self.left -= 0.01 * n as f64;
            self.beat += n;
            if self.beat == BEAT {
                self.beat = 0;
                let mut p = [&mut self.plant, &mut other.plant];
                if s.pair.as_ref().is_some_and(|q| q.here == 1) { p.reverse() }
                s.both(p, 0.01 * BEAT as f64);
            }
        }
        self.shift = Some(s);
        if other.plant.auto { other.rods_goal = other.plant.rods }
        self.wrap_up(dt, sim, plan);
    }
    /// Drugi blok wchodzi na ekran z tym samym dyzurem i tempem. To, co bylo przedtem, juz sie nie odezwie.
    pub fn relieve(&mut self, old: &mut Run) {
        (self.shift, self.speed, self.paused, self.left, self.beat) = (old.shift.take(), old.speed, old.paused, old.left, old.beat);
        self.seen = self.plant.events.len();
        let rest = old.plant.electric;
        let Some(s) = &mut self.shift else { return };
        s.list = crate::shift::Place::list(&self.plant.spec);
        if let Some(q) = &mut s.pair { (q.here, q.rest) = (1 - q.here, rest) }
    }
    /// Prety ida za suwakiem, gdy automat jest wylaczony.
    fn nudge(&mut self) {
        if !self.plant.auto && self.plant.scram.is_none() {
            self.plant.haul(self.rods_goal);
        }
    }
    fn note(&mut self) {
        if self.plant.time >= self.next {
            let p = &self.plant;
            self.history.push(if p.spec.engine.is_some() { self.flown() } else { [p.power() as f32, if p.spec.ship { p.thrust } else { p.electric } as f32, p.pressure() as f32, p.gauge() as f32, p.back() as f32 * 100.0, p.outlet() as f32, if p.spec.magic { p.fuel as f32 } else { (p.poisoning() * 1.0e5) as f32 }, if p.spec.magic { p.water_t() as f32 } else if p.spec.gas.is_some() { p.dry as f32 } else { p.primary.level as f32 * 100.0 }, if p.spec.magic { p.vapour as f32 * 1000.0 } else if p.spec.ship { p.knots as f32 } else if p.spec.gas.is_some() { p.bed.lost as f32 } else { p.boron as f32 }, (p.dose.outside / crate::dose::NATURAL).log10() as f32] });
            self.next = p.time + self.every;
            if self.history.len() > 1600 {
                let mut k = 0;
                self.history.retain(|_| { k += 1; k % 2 == 0 });
                self.every *= 2.0;
            }
        }
    }
    fn wrap_up(&mut self, dt: f32, sim: f64, plan: &Plan) {
        if self.plant.auto {
            self.rods_goal = self.plant.rods;
        } else if self.plant.guard && self.plant.scram.is_some() {
            // Po skasowaniu SCRAM prety maja zostac na dole, a nie same wracac tam, gdzie byly.
            self.rods_goal = 1.0;
        }
        if let Some(s) = &mut self.steps {
            let p = &self.plant;
            let now = if p.spec.engine.is_some() { Self::ignition(p) } else { [p.neutrons > 1.0e-5, p.vessel.s.p > 0.97 * p.spec.pressure, p.speed > 0.995, p.grid, p.power() > 0.95 * p.spec.rated] };
            // Kazdy krok liczy sie dopiero po poprzednim i zostaje zaliczony.
            for n in 0..5 {
                let skip = p.spec.open && (1..4).contains(&n);
                s[n] = s[n] || ((n == 0 || s[n - 1]) && (skip || now[n]));
            }
        }
        self.animate(dt, plan);
        self.handle(dt, sim);
    }

    /// Hala paliwa: suwnica, neutrony w basenie i licznik, ktory trzaska coraz szybciej.
    fn handle(&mut self, dt: f32, sim: f64) {
        let Some(h) = &mut self.hall else { return };
        if !self.plant.outage { h.grow(sim / 86400.0) }
        h.step(dt, &mut self.plant);
        let mut say = |s, v, r| self.sounds.push((s, v, r));
        for n in &h.news {
            match n {
                News::Took => say(Snd::Click, 0.7, 0.7),
                News::Put => { say(Snd::Click, 0.7, 0.5); if h.inside { say(Snd::Groan, 0.12, 1.9) } }
                News::Flash => { say(Snd::Boom, 0.45, 1.7); say(Snd::Crack, 0.5, 1.4) }
                News::Broke => say(Snd::Crack, 0.7, 0.8),
                News::Arrived => say(Snd::Groan, 0.3, 1.5),
                News::Flooded | News::Drained | News::Calm | News::Refused(_) => {}
            }
        }
        if h.news.contains(&News::Flash) { self.fx.flash = 0.6 }
        if h.live { self.loops[ALARM] = 0.16 }
        if !h.inside { return }
        if h.live { self.loops[BOIL] = 0.5 } else if self.plant.outage { self.loops[BOIL] = 0.0 }
        // Bez paliwa obok siebie slychac tylko tlo, a tuz przed reakcja trzaski zlewaja sie w terkot.
        let near = h.worst();
        self.tick += dt * (0.8 + 1.2 * ((near - 0.80).max(0.0) * 26.0).exp().min(40.0)) as f32 * (0.4 + 1.2 * (self.motion.shaft.sin() * 43758.5 + h.at[0] * 91.7 + self.tick * 57.3).sin().abs());
        if self.tick > 1.0 {
            self.tick = 0.0;
            self.sounds.push((Snd::Tick, 0.35, 1.0));
        }
    }

    fn animate(&mut self, dt: f32, plan: &Plan) {
        if self.plant.spec.engine.is_some() { return self.soar(dt, plan) }
        let p = &self.plant;
        let k = p.spec;
        let flow = dt * self.speed.min(4.0);
        let part = |w: f64| (w / k.steam.max(1e-6)) as f32;
        self.fx.begin(dt);
        let old = self.motion;
        let m = &mut self.motion;
        m.main += part(p.steam - p.around) * 16.0 * flow;
        m.exhaust += part(p.steam - p.around) * 11.0 * flow;
        m.feed += if k.open { p.circling as f32 } else { part(p.feed) } * 5.0 * flow;
        m.cooling += p.cooling as f32 * 6.0 * flow;
        // Wirnik rusza i staje razem ze swoja pompa, a nie z cala rura.
        for n in 0..p.pumps.len().min(m.wheels.len()) {
            m.spins[n] += (p.running(n) as u8 as f32 - m.spins[n]) * (dt * 1.5).min(1.0);
            m.wheels[n] = (m.wheels[n] + m.spins[n] * 1.3 * flow).fract();
        }
        for (o, goal) in m.open.iter_mut().zip([p.bypass, p.relief]) {
            // Prawie zamkniety domyka sie powoli, zeby drgania zaworu nie zatrzymywaly pary.
            let pace = if *o < 0.1 && (goal as f32) < *o { 0.6 } else { 3.0 };
            *o += (goal as f32 - *o) * (dt * pace).min(1.0);
        }
        let truck = p.hosed > 0.0;
        for (n, l) in p.backup.lines.iter().enumerate().take(m.lines.len()) {
            let q = &mut m.lines[n];
            q[1] += (l.on as u8 as f32 - q[1]) * (dt * 1.5).min(1.0);
            q[0] = (q[0] + q[1] * 1.3 * flow).fract();
            // Zawor otwiera sie razem z pompa, a wozom strazackim takze bez niej.
            q[2] += ((l.on || truck && n == 0) as u8 as f32 - q[2]) * (dt * 2.5).min(1.0);
        }
        m.relief += m.open[1] * 18.0 * flow;
        m.bypass += m.open[0] * 16.0 * flow;
        m.injection += if p.injection > p.backup.gush + p.hosed || p.hosed > 0.0 { 6.0 * flow * if p.hosed > 0.0 { 1.0 } else { p.backup.pull as f32 } } else { 0.0 };
        m.reserve += if p.backup.gush > 0.0 { 6.0 * flow } else { 0.0 };
        // Polaczona z siecia turbina kreci sie zawsze tak samo szybko; po odcieciu dlugo wybiega.
        m.primary += (p.ring() + (1.0 - p.ring()) * k.natural) as f32 * 14.0 * flow;
        // Predkosc wzoru w jednostkach rysunku na sekunde.
        let rate = |a: f32, b: f32| if dt > 0.0 { (a - b) * 10.0 / dt } else { 0.0 };
        m.speed = [rate(m.main, old.main), rate(m.exhaust, old.exhaust), rate(m.bypass, old.bypass), rate(m.relief, old.relief), rate(m.primary, old.primary), rate(m.feed, old.feed), rate(m.cooling, old.cooling), rate(m.injection, old.injection), rate(m.reserve, old.reserve)];
        m.shaft += dt * 2.2 * p.speed as f32;
        m.screw = (m.screw + dt * 0.35 * p.pace() as f32) % std::f32::consts::TAU;
        m.sail = (m.sail + dt * 7.0 * p.knots as f32) % 100_000.0;
        if m.quake > 0.0 {
            m.quake -= dt;
            self.fx.shake = self.fx.shake.max(0.5 * (m.quake / 3.0).clamp(0.0, 1.0));
        }
        if m.wave > 0.0 { m.wave += dt }
        m.truck += (p.trucks as u8 as f32 - m.truck) * (dt * 1.6).min(1.0);
        let gone = p.melted().max(if p.shattered { 0.25 } else { 0.0 }) as f32;
        m.melted += (gone - m.melted) * (dt * 2.0).min(1.0);

        if p.lid[0] > 0.02 {
            let goal = (p.lid[0] as f32 * 0.2).min(1.2).max(m.tilt);
            m.tilt += (goal - m.tilt) * (dt * 5.0).min(1.0);
        }

        for n in self.seen..p.events.len() {
            let e = p.events[n].1;
            if e.starts_with("SCRAM") { self.sounds.push((Snd::Click, 0.8, 0.8)) }
            if e.starts_with("Utrata") || e.starts_with("Turbina") { self.sounds.push((Snd::Groan, 0.5, 1.2)) }
            self.news = true;
        }
        self.seen = p.events.len();

        // --- efekty ---
        if let Some(t) = plan.first(Kind::Tower) {
            let load = p.plume() as f32;
            let c = [t.at[0] + t.size[0] / 2.0, t.at[1] - 4.0];
            self.fx.spray(Puff::Steam, c, t.size[0] * 0.26, [14.0, -52.0], 16.0, 95.0 * load, dt);
        }
        let home = plan.items.iter().find(|i| matches!(i.kind, Kind::Vessel | Kind::Pool)).cloned();
        let core = plan.first(Kind::Core).cloned();
        if let Some((at, dir, role)) = self.hole {
            let push = match role {
                Role::Main | Role::Bypass | Role::Relief | Role::Feed | Role::Injection | Role::Reserve | Role::PoolOut | Role::PoolIn | Role::HotLeg | Role::ColdLeg | Role::Surge => (p.leak.max(if role == Role::Feed { p.feed } else { 0.0 }) / (0.25 * k.steam.max(20.0))).clamp(0.0, 1.0) as f32,
                Role::Hot | Role::Cold => (p.cooling as f32).max(if p.cooling_set > 0.0 { 0.25 } else { 0.0 }),
                _ => 0.15,
            };
            // Skraplacz sam wylewa sie przez dziure przed pompa.
            let push = if role == Role::Feed && p.hole.is_none() && p.condenser.water() > 0.0 { push.max(0.05) } else { push };
            let hot = p.vessel.s.t > 105.0;
            // Zrodlo stoi tuz za scianka, bo w stali gaz nie poplynie.
            let off = crate::scene::pipe_width(role) / 2.0 + 9.0;
            self.motion.hole = Some((at, dir, role));
            let at = [at[0] + dir[0] * off, at[1] + dir[1] * off];
            let v = [dir[0] * 420.0 * push.max(0.1), dir[1] * 420.0 * push.max(0.1)];
            if matches!(role, Role::Main | Role::Bypass | Role::Relief | Role::Exhaust) || (hot && matches!(role, Role::Feed | Role::Injection | Role::Reserve | Role::HotLeg | Role::ColdLeg | Role::Surge)) {
                self.fx.jet(Puff::Steam, at, 4.0, v, 60.0, 420.0 * push, dt);
            }
            if !(matches!(role, Role::Main | Role::Bypass | Role::Relief | Role::Exhaust) || k.gas.is_some() && matches!(role, Role::HotLeg | Role::ColdLeg)) {
                self.fx.jet(Puff::Water, at, 4.0, [v[0] * 0.6, v[1] * 0.6], 40.0, 380.0 * push, dt);
            }
        }
        let m = self.motion;
        if m.wave > 0.0 && m.wave < 7.0 {
            let (win, foot) = (crate::real::Window::around(plan.extent()), plan.floor());
            let x = crate::scene::front(&win, m.wave) + 90.0;
            if x > win.from[0] {
                self.fx.jet(Puff::Water, [x, foot - 110.0], 30.0, [-300.0, -190.0], 130.0, 420.0, dt);
                self.fx.shake = self.fx.shake.max(0.22);
            }
        }
        if p.hatch {
            if let Some(b) = plan.first(Kind::Containment) {
                let k = ((p.containment - 1.013) * 1.6).clamp(0.12, 1.0) as f32;
                self.fx.jet(Puff::Steam, [b.at[0] + 0.8 * b.size[0], b.at[1] - 58.0], 7.0, [30.0, -240.0 * k], 30.0, 260.0 * k, dt);
            }
        }
        if p.relief > 0.02 {
            if let Some(b) = plan.first(Kind::Containment) {
                let end = plan.pipes.iter().find_map(|q| [q.from, q.to].into_iter().find(|e| e.0 == b.id)).and_then(|e| plan.end(e));
                if let Some(s) = end {
                    self.fx.jet(Puff::Steam, s.at, 26.0, [0.0, -30.0], 60.0, 260.0 * p.relief as f32, dt);
                }
            }
        }
        let Some(home) = home else { return };
        if k.magic && k.open && p.vapour > 1.0e-5 {
            let much = (p.vapour * 2257.0 / (1000.0 * k.rated)).min(3.0) as f32;
            self.fx.spray(Puff::Steam, [home.center()[0], home.at[1] - 6.0], home.size[0] * 0.34, [10.0, -60.0], 14.0, 70.0 * much, dt);
        }
        self.disasters(&home, core.as_ref(), plan, dt);

        // --- dzwiek ---
        let p = &self.plant;
        let power = (p.power() / k.rated).min(1.5) as f32;
        self.loops[BOIL] = 0.10 * power.max(0.0).sqrt() + 0.25 * p.void as f32 * if k.open && !k.magic { 0.0 } else { 1.0 };
        self.loops[HUM] = 0.22 * p.speed as f32;
        // Pompa, ktora lapie pare, terkocze, jakby mielila zwir.
        let choke = plan.items.iter().filter(|i| i.kind == Kind::Pump).map(|i| p.choking(i.id)).fold(0.0, f64::max) as f32;
        if choke > 0.05 { self.loops[BOIL] = self.loops[BOIL].max(0.15 + 0.35 * choke * (0.7 + 0.3 * (self.motion.shaft * 7.0 + p.time as f32 * 23.0).sin())) }
        let leak = (p.leak / (0.3 * k.steam.max(20.0))).min(1.0) as f32;
        self.loops[STEAM] = (0.6 * leak + 0.5 * p.relief as f32).min(0.8);
        if m.wave > 0.0 && m.wave < 14.0 { self.loops[STEAM] = 0.7 * (1.0 - m.wave / 14.0) }
        let fresh = |t: f64, secs: f64| p.time - t < secs * self.speed as f64;
        self.loops[ALARM] = if p.scram.is_some_and(|s| fresh(s.1, 6.0)) || p.dose.any() && fresh(p.dose.since, 10.0) { 0.16 } else { 0.0 };
        if self.paused {
            self.loops = [0.0; LOOPS];
        }
    }

    fn disasters(&mut self, home: &Item, core: Option<&Item>, plan: &Plan, dt: f32) {
        let p = &self.plant;
        let c = core.map_or(home.center(), |i| i.center());
        let top = [home.center()[0], home.at[1]];
        let huge = p.spec.lid.is_some_and(|l| l.mass > 200.0);
        let (lid, ruptured, exploded, shattered) = (p.lid[0], p.ruptured, p.exploded, p.shattered);
        let (leak, steam) = (p.leak, p.spec.steam.max(1.0));
        if lid > 0.0 && !self.flew {
            self.flew = true;
            self.news = true;
            // Maly reaktor: slup pary i wody. RBMK: takze plonacy grafit i paliwo.
            let n = if huge { 5 } else { 1 };
            self.fx.burst(Puff::Steam, top, home.size[0] * 0.4, 520.0, 700.0, 500 * n);
            self.fx.burst(Puff::Water, top, home.size[0] * 0.3, 260.0, 620.0, 260 * n);
            self.fx.shake = if huge { 1.0 } else { 0.45 };
            self.fx.flash = if huge { 0.9 } else { 0.15 };
            if huge {
                self.fx.burst(Puff::Fire, c, home.size[0] * 0.5, 620.0, 520.0, 1500);
                self.fx.burst(Puff::Debris, c, home.size[0] * 0.4, 520.0, 700.0, 420);
                self.fx.burst(Puff::Spark, c, home.size[0] * 0.4, 700.0, 600.0, 700);
                self.sounds.push((Snd::Boom, 1.0, 0.7));
                self.sounds.push((Snd::Debris, 0.9, 1.0));
            } else {
                self.sounds.push((Snd::Boom, 0.55, 1.5));
            }
        }
        // Terawaty: paliwo paruje, zanim cokolwiek zdazy peknac.
        if shattered && self.plant.peak > 1.0e6 && !self.tera {
            self.tera = true;
            self.news = true;
            self.fx.room = None;
            self.fx.burst(Puff::Fire, c, home.size[0] * 0.5, 1100.0, 300.0, 3600);
            self.fx.burst(Puff::Steam, c, home.size[0] * 0.5, 900.0, 300.0, 1600);
            self.fx.burst(Puff::Spark, c, home.size[0] * 0.4, 1200.0, 500.0, 1400);
            self.fx.burst(Puff::Debris, c, home.size[0] * 0.4, 800.0, 600.0, 500);
            self.fx.flash = 1.0;
            self.fx.shake = 1.2;
            self.sounds.push((Snd::Boom, 1.0, 0.6));
            self.sounds.push((Snd::Debris, 1.0, 0.9));
        }
        if exploded && !self.blew {
            self.blew = true;
            self.fx.room = None;
            self.news = true;
            let at = plan.first(Kind::Containment).map_or(top, |b| [b.center()[0], b.at[1] + 10.0]);
            let wide = plan.first(Kind::Containment).map_or(home.size[0], |b| b.size[0]) * 0.4;
            // Wodor plonie szybko i jasno, prawie bez dymu; dym daje dach.
            self.fx.burst(Puff::Fire, at, wide, 900.0, 420.0, 2600);
            self.fx.burst(Puff::Spark, at, wide, 900.0, 500.0, 900);
            self.fx.burst(Puff::Debris, at, wide, 560.0, 560.0, 420);
            self.fx.burst(Puff::Smoke, at, wide, 260.0, 260.0, 700);
            self.fx.flash = 1.0;
            self.fx.shake = 1.0;
            self.sounds.push((Snd::Boom, 1.0, 1.0));
            self.sounds.push((Snd::Debris, 0.8, 1.0));
        }
        if ruptured && self.motion.rift.is_none() { self.motion.rift = Some(weak(home, plan, self.plant.time)) }
        let (dir, y) = self.motion.rift.unwrap_or((1.0, home.center()[1]));
        let side = [home.center()[0] + dir * (0.5 * home.size[0] + 8.0), y];
        if ruptured && !self.split {
            self.split = true;
            self.news = true;
            self.fx.burst(Puff::Steam, side, 30.0, 700.0, 100.0, 1800);
            self.fx.burst(Puff::Water, side, 30.0, 520.0, 160.0, 900);
            self.fx.burst(Puff::Debris, side, 20.0, 520.0, 200.0, 60);
            self.fx.shake = 0.8;
            self.sounds.push((Snd::Boom, 0.8, 1.2));
        }
        let push = (leak / (3.0 * steam)).clamp(0.0, 1.0) as f32;
        if ruptured && self.hole.is_none() {
            self.fx.jet(Puff::Steam, side, 12.0, [460.0 * dir, -40.0], 120.0, 700.0 * push, dt);
            // Woda tryska, dopoki jej lustro jest nad rozdarciem.
            if y + 10.0 > crate::scene::surface(plan, home, &self.plant) { self.fx.jet(Puff::Water, side, 12.0, [300.0 * dir, 0.0], 80.0, 300.0 * push, dt) }
        }
        if lid > 0.0 {
            self.fx.jet(Puff::Steam, top, home.size[0] * 0.35, [0.0, -260.0], 70.0, if huge { 200.0 } else { 500.0 } * push.max(if huge { 0.1 } else { 0.0 }), dt);
            if huge && shattered {
                // Grafit plonie u gory szybu, nad woda.
                let mouth = [c[0], top[1] + 4.0];
                self.fx.jet(Puff::Fire, mouth, home.size[0] * 0.26, [0.0, -130.0], 60.0, 90.0, dt);
                self.fx.jet(Puff::Smoke, [mouth[0], mouth[1] - 26.0], home.size[0] * 0.3, [20.0, -150.0], 40.0, 150.0, dt);
            }
        }
        let p = &self.plant;
        if p.fallen {
            let house = plan.items.iter().find(|h| h.kind == Kind::Containment && h.holds(home.center()));
            let floor = house.map_or(plan.floor(), |h| h.at[1] + h.size[1] - 16.0);
            let (hot, under) = (((p.slag_t - 900.0) / 1500.0).clamp(0.0, 1.0) as f32, [c[0], home.at[1] + home.size[1] + 8.0]);
            if !self.fell {
                self.fell = true;
                self.news = true;
                self.fx.burst(Puff::Spark, under, home.size[0] * 0.15, 260.0, -80.0, 500);
                self.fx.burst(Puff::Fire, under, home.size[0] * 0.12, 160.0, -60.0, 260);
                self.fx.burst(Puff::Steam, [c[0], floor - 20.0], home.size[0] * 0.4, 520.0, 260.0, 1300);
                self.fx.shake = self.fx.shake.max(0.6);
                self.fx.flash = self.fx.flash.max(0.25);
                self.sounds.push((Snd::Boom, 0.7, 0.8));
                self.sounds.push((Snd::Groan, 0.9, 0.7));
            }
            if hot > 0.0 {
                let at = [c[0], floor - 26.0];
                self.fx.jet(Puff::Steam, at, home.size[0] * 0.3, [0.0, -120.0], 50.0, 220.0 * hot, dt);
                self.fx.jet(Puff::Smoke, at, home.size[0] * 0.25, [0.0, -70.0], 30.0, 60.0 * hot, dt);
                self.fx.jet(Puff::Spark, at, home.size[0] * 0.2, [0.0, -150.0], 90.0, 26.0 * hot, dt);
            }
        }
        if exploded {
            if let Some(b) = plan.first(Kind::Containment) {
                self.fx.jet(Puff::Smoke, [b.center()[0], b.at[1]], b.size[0] * 0.3, [26.0, -90.0], 30.0, 45.0, dt);
            }
        }
        self.fx.step(dt);
    }
}

/// Najslabsze miejsce sciany zbiornika: za kazdym razem inne, ale nie przy krocach, bo te sa wzmocnione.
fn weak(home: &Item, plan: &Plan, seed: f64) -> (f32, f32) {
    let (l, t, r, b) = (home.at[0], home.at[1], home.at[0] + home.size[0], home.at[1] + home.size[1]);
    let bend = (home.size[0].min(home.size[1]) * 0.48).min(0.4 * home.size[1]);
    let ports: Vec<V2> = plan.pipes.iter().flat_map(|p| [&p.from, &p.to]).filter(|e| e.0 == home.id).filter_map(|e| plan.end(*e)).map(|s| s.at).collect();
    let mut spots = vec![];
    for k in 0..24 {
        let (s, y) = (if k % 2 == 0 { -1.0 } else { 1.0 }, t + bend + (b - t - 2.0 * bend) * (k / 2) as f32 / 11.0);
        let x = if s < 0.0 { l } else { r };
        let near = ports.iter().map(|q| (q[0] - x).hypot(q[1] - y)).fold(f32::MAX, f32::min);
        spots.push((near, (s, y)));
    }
    let far: Vec<_> = spots.iter().filter(|s| s.0 > 45.0).map(|s| s.1).collect();
    if far.is_empty() { return spots.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1 }
    // Mieszanie bitow czasu daje dobry los bez generatora.
    let mut z = seed.to_bits().wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    far[((z ^ (z >> 29)) % far.len() as u64) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reczny rozruch: prety od razu na sam koniec i czekanie. Oddaje najwieksza moc wzgledem znamionowej.
    fn yank(fuel: crate::plan::Fuel, cold: bool, guard: bool, pumps: bool) -> (Run, f64) {
        let plan = Plan::preset(fuel);
        let mut r = if cold { Run::cold(&plan.check(), &plan) } else { Run::new(&plan.check(), &plan) }.unwrap();
        (r.plant.auto, r.plant.guard, r.rods_goal) = (false, guard, 0.0);
        if !pumps { r.plant.recirc_on = false }
        let mut top = 0.0f64;
        for _ in 0..9000 {
            r.step(0.2, &plan);
            top = top.max(r.plant.neutrons);
            if r.plant.scram.is_some() || r.plant.shattered { break }
        }
        (r, top)
    }
    /// Zwykly gracz wylacza automat i ciagnie suwak do konca: ma zobaczyc blokade albo SCRAM, a nie stopiony rdzen.
    #[test]
    fn prety_wyciagniete_naraz_nie_topia_rdzenia() {
        use crate::plan::Fuel;
        std::thread::scope(|t| for fuel in Fuel::ALL.into_iter().filter(|f| *f != Fuel::Magic) { for cold in [true, false] { for pumps in [true, false] { t.spawn(move || {
            let (r, top) = yank(fuel, cold, true, pumps);
            let p = &r.plant;
            let what = format!("{fuel:?} zimny {cold} pompy {pumps}: moc {top:.2}, paliwo {:.0} C, {:?} {:?}", p.dry.max(crate::lattice::most(&p.core.fuel)), p.scram, p.events);
            assert!(!p.shattered && !p.core.molten.contains(&true) && top < 1.5 && p.pressure() < p.spec.burst, "{what}");
            assert!(p.events.iter().any(|e| e.1.starts_with("Blokada")), "{what}");
            if p.scram.is_some() {
                // Po skasowaniu SCRAM prety nie jada same tam, gdzie byly.
                let mut r = r;
                r.plant.run(30.0);
                r.step(0.02, &Plan::preset(fuel));
                assert_eq!(r.rods_goal, 1.0, "{what}");
            }
        }); } } });
    }
    /// Bez zabezpieczen ta sama proba konczy sie zniszczeniem rdzenia, ale nie po jednym ruchu suwaka.
    #[test]
    fn bez_zabezpieczen_rdzen_da_sie_stopic() {
        let (r, _) = yank(crate::plan::Fuel::Bwr, true, false, true);
        let when = r.plant.events.iter().find(|e| e.1 == "Paliwo się topi").map(|e| e.0);
        assert!(r.plant.core.molten.contains(&true) && r.plant.scram.is_none() && when.is_some_and(|t| t > 60.0), "{:?}", r.plant.events);
    }

    #[test]
    fn zbiornik_peka_w_roznych_miejscach() {
        let plan = Plan::preset(crate::plan::Fuel::Bwr);
        let home = plan.first(Kind::Vessel).unwrap();
        let spots: Vec<_> = (0..40).map(|k| weak(home, &plan, 10.0 + 7.31 * k as f64)).collect();
        let left = spots.iter().filter(|s| s.0 < 0.0).count();
        assert!((8..32).contains(&left), "{left}");
        let high = spots.iter().filter(|s| s.1 < home.center()[1]).count();
        assert!((8..32).contains(&high), "{high}");
    }
}
