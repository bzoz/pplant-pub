//! Hala paliwa na ekranie: przekroj z suwnica, basenem i placem, a obok licznik neutronow i przyciski.

use super::*;
use crate::hall::*;
use crate::lesson::To;

const STEEL: Col = hex(0x9FB0CC);
const DARK: Col = hex(0x4A5878);
const STONE: Col = hex(0x33456E);
const SHADE: Col = hex(0x0A1328);
const SEA: Col = hex(0x1F6FD0);
const GLOW: Col = hex(0x5CC8FF);
const PLATE: Col = hex(0x4FAF8A);
const WARN: Col = hex(0xF0A23A);
/// Przyciski na telefonie.
const ROW: f32 = 46.0;

/// Przelicza metry hali na piksele.
#[derive(Clone, Copy)]
struct Eye {
    z: f32,
    o: V2,
}
impl Eye {
    fn at(&self, x: f32, y: f32) -> V2 {
        [self.o[0] + x * self.z, self.o[1] + y * self.z]
    }
    fn fill(&self, p: &mut Paint, b: [f32; 4], r: f32, c: Col) {
        let (a, q) = (self.at(b[0], b[1]), self.at(b[2], b[3]));
        p.rect(a[0], a[1], q[0] - a[0], q[1] - a[1], r * self.z, c);
    }
    fn edge(&self, p: &mut Paint, b: [f32; 4], r: f32, w: f32, c: Col) {
        let (a, q) = (self.at(b[0], b[1]), self.at(b[2], b[3]));
        p.frame(a[0], a[1], q[0] - a[0], q[1] - a[1], r * self.z, w, c);
    }
    fn line(&self, p: &mut Paint, a: V2, b: V2, w: f32, c: Col) {
        p.line(self.at(a[0], a[1]), self.at(b[0], b[1]), (w * self.z).max(1.0), c);
    }
    fn glow(&self, p: &mut Paint, x: f32, y: f32, r: f32, c: Col) {
        let q = self.at(x, y);
        p.glow(q[0], q[1], r * self.z, c);
    }
}

/// Zielone jest swieze, brazowe zuzyte: tak samo jak na mapie rdzenia.
fn tint(burn: f64, span: f64) -> Col {
    let t = (burn / span).clamp(0.0, 1.0) as f32;
    if t < 0.5 { blend(hex(0x7BE08A), hex(0xC98A2E), t * 2.0) } else { blend(hex(0xC98A2E), hex(0x6B3A2A), t * 2.0 - 1.0) }
}

/// Kaseta: glowica z uchwytem, prety w kratkach i stopka.
fn rod(p: &mut Paint, e: Eye, x: f32, y: f32, half: f32, r: &Rod, span: f64) {
    let c = tint(r.burn, span);
    e.fill(p, [x - half, y + 0.3, x + half, y + LONG], 0.05, blend(c, SHADE, 0.45));
    for n in 0..3 {
        let q = x + (n as f32 - 1.0) * half * 0.6;
        e.fill(p, [q - half * 0.2, y + 0.4, q + half * 0.2, y + LONG - 0.2], 0.0, c);
    }
    for n in 0..4 { let q = y + 0.8 + n as f32 * 0.95; e.fill(p, [x - half, q, x + half, q + 0.1], 0.0, STEEL) }
    e.fill(p, [x - half, y + 0.22, x + half, y + 0.42], 0.03, STEEL);
    e.fill(p, [x - half * 0.35, y, x + half * 0.35, y + 0.24], 0.05, STEEL);
    e.fill(p, [x - half * 0.7, y + LONG - 0.2, x + half * 0.7, y + LONG], 0.0, STEEL);
    if r.broken { for n in 0..3 { let q = y + 1.0 + n as f32; e.line(p, [x - half, q], [x + half, q + 0.5], 0.09, RED) } }
}

fn cask(p: &mut Paint, e: Eye, x: f32, y: f32, c: &Cask, span: f64, shut: bool) {
    let b = [x - 1.7, y, x + 1.7, y + CASK];
    e.fill(p, b, 0.15, hex(0xB9C3D3));
    if shut {
        for n in 0..8 { let q = x - 1.4 + n as f32 * 0.4; e.fill(p, [q - 0.05, y + 0.7, q + 0.05, y + CASK - 0.5], 0.0, hex(0x8D9BB3)) }
        e.fill(p, [x - 1.8, y - 0.15, x + 1.8, y + 0.35], 0.08, STEEL);
        let q = e.at(x, y + 2.6);
        sign(p, q, 0.62 * e.z);
    } else {
        e.fill(p, [x - 1.5, y, x + 1.5, y + CASK - 0.35], 0.05, SHADE);
        for n in 0..=CELLS { let q = x + (n as f32 - 2.0) * 0.72; e.fill(p, [q - 0.05, y + 0.6, q + 0.05, y + CASK - 0.35], 0.0, PLATE) }
        for (n, r) in c.rods.iter().enumerate() {
            if let Some(r) = r { rod(p, e, x + (n as f32 - 1.5) * 0.72, y + CASK - 0.5 - LONG, 0.28, r, span) }
        }
    }
}
/// Znak promieniowania.
fn sign(p: &mut Paint, q: V2, r: f32) {
    p.disc(q[0], q[1], r, hex(0xFFD23F));
    for n in 0..3 {
        let a = std::f32::consts::FRAC_PI_2 + n as f32 * std::f32::consts::TAU / 3.0;
        let f = |d: f32| [q[0] + 0.85 * r * (a + d).cos(), q[1] - 0.85 * r * (a + d).sin()];
        p.tri(q, f(0.5), f(-0.5), 0.0, INK);
    }
    p.disc(q[0], q[1], r * 0.26, hex(0xFFD23F));
    p.disc(q[0], q[1], r * 0.16, INK);
}

fn piece(p: &mut Paint, e: Eye, x: f32, y: f32, part: Part) {
    let (h, t) = (part.half(), part.tall());
    match part {
        Part::Shield => {
            e.fill(p, [x - h, y, x + h, y + t], 0.1, hex(0x8D97A8));
            for n in 0..6 { let q = x - h + (n as f32 + 0.5) * h / 3.0; e.fill(p, [q - 0.9, y + 0.25, q + 0.9, y + 0.4], 0.0, hex(0xA9B3C4)) }
        }
        Part::Hatch => {
            e.fill(p, [x - h, y, x + h, y + t], 0.5, hex(0x2C3442));
            e.fill(p, [x - h + 0.3, y + 0.2, x + h - 0.3, y + 0.4], 0.0, hex(0x55617A));
        }
        Part::Head => {
            // Kopula: wysoki prostokat z okraglymi rogami, u dolu kolnierz ze srubami.
            e.fill(p, [x - h + 0.9, y, x + h - 0.9, y + t], 2.4, STEEL);
            e.fill(p, [x - h + 1.5, y + 0.5, x + h - 1.5, y + t], 1.9, hex(0x7F91B0));
            e.fill(p, [x - h, y + t - 0.8, x + h, y + t], 0.1, STEEL);
            for n in 0..13 { let q = x - h + 0.4 + n as f32 * (2.0 * h - 0.8) / 12.0; e.fill(p, [q - 0.12, y + t - 1.15, q + 0.12, y + t - 0.8], 0.0, DARK) }
        }
        Part::Dryer => {
            e.fill(p, [x - h, y, x + h, y + t], 0.1, hex(0x66789B));
            for n in 0..14 { let q = x - h + 0.5 + n as f32 * (2.0 * h - 1.0) / 13.0; e.line(p, [q - 0.2, y + t - 0.3], [q + 0.2, y + 0.3], 0.14, STEEL) }
        }
        Part::Separator => {
            e.fill(p, [x - h, y + t - 0.5, x + h, y + t], 0.1, STEEL);
            for n in 0..11 {
                let q = x - h + 0.6 + n as f32 * (2.0 * h - 1.2) / 10.0;
                e.fill(p, [q - 0.32, y, q + 0.32, y + 1.5], 0.1, hex(0x8799BA));
                e.fill(p, [q - 0.15, y + 1.5, q + 0.15, y + t - 0.4], 0.0, STEEL);
            }
        }
        Part::Guides => {
            e.fill(p, [x - h, y, x + h, y + 0.5], 0.1, STEEL);
            e.fill(p, [x - h, y + t - 0.5, x + h, y + t], 0.1, STEEL);
            for n in 0..9 { let q = x - h + 0.8 + n as f32 * (2.0 * h - 1.6) / 8.0; e.fill(p, [q - 0.18, y + 0.4, q + 0.18, y + t - 0.4], 0.0, hex(0x8799BA)) }
        }
    }
}

/// Kolor wody na tej glebokosci.
fn deep(y: f32) -> Col {
    blend(SEA, hex(0x0D2C66), ((y - WATER) / (FLOOR - WATER)).clamp(0.0, 1.0))
}
fn years(days: f64) -> String {
    if days < 365.0 { span(days) } else { format!("{} {}", num(days / 365.0, 1), tr("lat")) }
}
fn tone(k: f64, limit: f64) -> Col {
    if k >= 1.0 { RED } else if k >= limit { WARN } else { GREEN }
}

#[derive(Clone, Copy, PartialEq)]
enum Do {
    Leave,
    Grab,
    Open,
    Close,
    Order,
    Cask,
    Boron,
    Later,
    View(usize),
}

impl App {
    pub fn in_hall(&self) -> bool {
        self.run.as_ref().and_then(|r| r.hall.as_ref()).is_some_and(|h| h.inside)
    }
    /// Wejscie do hali i wyjscie z niej.
    pub fn enter(&mut self, on: bool) {
        let Some(h) = self.run.as_mut().and_then(|r| r.hall.as_mut()) else { return };
        h.inside = on;
        self.eye = None;
        self.drawer = None;
        self.rules = false;
        self.breaking = false;
        self.fit = true;
        self.bay = 0;
        self.message = None;
    }

    /// Nastepny ruch, o ktory prosi lekcja.
    pub(crate) fn next(&self) -> To {
        let Some(Goal::Crane(_, to)) = self.lesson.as_ref().and_then(|l| l.step()).map(|s| &s.goal) else { return To::Wait };
        let Some((h, p)) = self.run.as_ref().and_then(|r| Some((r.hall.as_ref()?, &r.plant))) else { return To::Wait };
        match to(h, p) {
            // Hak juz jedzie i na koncu sam zrobi swoje.
            To::Spot(s) if h.busy.is_some() || h.then && h.goal.is_some_and(|g| g.0 == Some(s)) => To::Wait,
            To::Press(_) if h.busy.is_some() => To::Wait,
            t => t,
        }
    }
    /// Miejsce, ktore lekcja teraz podswietla.
    pub fn target(&self) -> Option<Spot> {
        if self.menu || !self.in_hall() || self.lesson.as_ref()?.step()?.goal.trouble(self).is_some() { return None }
        match self.next() { To::Spot(s) => Some(s), _ => None }
    }
    /// Czy hak juz tam jedzie, wiec nastepne klikniecie chwyci albo pusci.
    pub(super) fn again_there(&self) -> bool {
        self.target().is_some_and(|s| self.run.as_ref().and_then(|r| r.hall.as_ref()?.goal).is_some_and(|g| g.0 == Some(s)))
    }
    pub(super) fn target_name(&self) -> &'static str {
        let (Some(q), Some(h)) = (self.target(), self.run.as_ref().and_then(|r| r.hall.as_ref())) else { return "" };
        let carry = h.load.is_some();
        match q {
            Spot::Stack if carry => "Reaktor",
            Spot::Stack => h.part().map_or("Reaktor", |p| p.name()),
            Spot::Rest(_) if carry => "Miejsce na odłożone części",
            Spot::Rest(n) => h.parts[n].name(),
            Spot::Core(_) => if carry { "Puste miejsce w rdzeniu" } else { "Kaseta w rdzeniu" },
            Spot::Rack(n) if carry => if n < SAFE { "Stojak z borem" } else { "Gęsty stojak" },
            Spot::Rack(n) => if h.racks[n].is_some_and(|r| r.fresh()) { "Świeża kaseta" } else { "Zużyta kaseta" },
            Spot::Truck(_) => "Świeża kaseta",
            Spot::Cell(_) => if carry { "Miejsce w pojemniku" } else { "Zużyta kaseta" },
            Spot::Pit => "Pojemnik",
            Spot::Pad(_) => "Miejsce na placu",
        }
    }

    /// Wiadomosci z hali: odmowa dzwigu, blysk, zalanie szybu.
    pub(super) fn bulletin(&mut self) {
        let Some(r) = &mut self.run else { return };
        // Zniszczony reaktor jest wazniejszy od paliwa w basenie.
        let gone = !r.plant.whole();
        let Some(h) = &mut r.hall else { return };
        let news = std::mem::take(&mut h.news);
        if !h.inside { return }
        if gone { return self.enter(false) }
        for n in news {
            let t = match n {
                News::Refused(t) => t,
                News::Flash => "Błysk! Reakcja ruszyła poza reaktorem. Odsuń ostatnią kasetę albo wlej bor.",
                News::Calm => "Reakcja zgasła. Teraz odstaw kasety dalej od siebie.",
                News::Broke => "Świeże kasety popękały od wrzenia i wypuszczają gazy do hali",
                News::Flooded => "Szyb jest zalany, a brama do basenu otwarta",
                News::Drained => "Woda z szybu odpompowana",
                News::Arrived => "Przyjechały cztery świeże kasety",
                News::Took | News::Put => continue,
            };
            // W lekcji przebieg opisuje karta, a zostaja tylko odmowy.
            if self.lesson.is_some() && !matches!(n, News::Refused(_)) { continue }
            self.message = Some((tr(t).into(), if matches!(n, News::Refused(_) | News::Flash) { 7.0 } else { 4.0 }));
        }
    }

    /// Srodek miejsca w hali na ekranie, jesli jest w kadrze.
    pub fn hall_at(&self, q: Spot, w: f32, h: f32) -> Option<V2> {
        let (hall, e, a) = (self.run.as_ref()?.hall.as_ref()?, self.eye?, self.clean(w, h));
        let b = hall.bounds(q);
        let q = [a[0] + a[2] / 2.0 + ((b[0] + b[2]) / 2.0 - e[0]) * e[2], a[1] + a[3] / 2.0 + ((b[1] + b[3]) / 2.0 - e[1]) * e[2]];
        (q[0] > a[0] && q[0] < a[0] + a[2] && q[1] > a[1] && q[1] < a[1] + a[3]).then_some(q)
    }

    /// Klawisze suwnicy. Zwraca, czy klawisz nalezal do niej.
    pub(super) fn steer(&mut self, key: Key) -> bool {
        let Some(h) = self.run.as_mut().and_then(|r| r.hall.as_mut()) else { return false };
        match key {
            Key::Left => h.hop(-1.0),
            Key::Right => h.hop(1.0),
            Key::Up => { let x = h.at[0]; h.aim(None, [x, RAIL]) }
            Key::Down | Key::Space | Key::Enter => h.press(),
            Key::Escape => h.goal = None,
            // Te klawisze naleza do widoku elektrowni.
            Key::S | Key::V | Key::F | Key::R | Key::Z | Key::Y | Key::Delete | Key::Backspace => {}
            _ => return false,
        }
        true
    }

    /// Gdzie jest przekroj, a gdzie na malym ekranie przyciski.
    pub(super) fn stage(&self, w: f32, h: f32) -> (R, R) {
        let s = self.scale;
        let f = self.field(w, h);
        if !self.small { return ([f[0], f[1], f[2], f[3]], [0.0; 4]) }
        if self.upright {
            let low = (118.0 + 3.0 * ROW) * s;
            let top = self.lesson.as_ref().map_or(f[1], |l| (l.card[1] + l.card[3]).clamp(f[1], f[1] + f[3] * 0.6));
            return ([f[0], top, f[2], (f[1] + f[3] - low - top).max(60.0 * s)], [f[0], f[1] + f[3] - low, f[2], low]);
        }
        let side = 330.0 * s * self.slim(w);
        let right = self.lesson.as_ref().map_or(w, |l| l.card[0]);
        ([side, f[1], (right - side).max(60.0 * s), f[3]], [0.0, f[1], side, f[3]])
    }

    /// Czesc przekroju, ktorej nie zaslania karta lekcji. Na telefonie przekroj sam ja omija.
    fn clean(&self, w: f32, h: f32) -> R {
        let a = self.stage(w, h).0;
        match &self.lesson { Some(l) if !self.small && l.card[2] > 0.0 => [a[0], a[1], l.card[0] - 12.0 * self.scale - a[0], a[3]], _ => a }
    }
    /// Przekroj hali i obsluga klikniec w nim.
    pub(super) fn hall_scene(&mut self, k: &mut Ink, w: f32, h: f32) {
        let (area, _) = self.stage(w, h);
        let (clean, field) = (self.clean(w, h), self.field(w, h));
        let (target, taught) = (self.target(), self.lesson.is_some());
        let s = self.scale;
        let time = self.time;
        let Some(r) = &mut self.run else { return };
        let (plant, Some(hall)) = (&r.plant, &mut r.hall) else { return };
        // --- widok: cala hala albo jej czesc ---
        let wide = clean[2] * 37.4 / clean[3].max(1.0);
        let aim = target.map(|q| hall.bounds(q));
        let fits = |q: &[f32; 2]| aim.is_none_or(|b| b[0] > q[0] && b[2] < q[1]);
        let part = match (self.bay, &hall.load) {
            (1, _) => [DECK - 0.5, END + 0.5],
            (2, _) | (0, Some(Load::Part(_))) => [DECK, POOL + 1.0],
            (3, _) | (0, Some(Load::Cask(_))) => [PIT - 4.0, END],
            // Przy rozbieraniu reaktora widac miejsce, gdzie staja czesci, a przy paliwie dostawe i pojemnik.
            _ if hall.load.is_none() && plant.outage && (hall.gone < hall.parts.len() && hall.changed == 0 || hall.gone > 0 && hall.changed > 0 && !hall.spare()) && hall.at[0] < POOL => [DECK, POOL + 1.0],
            _ => [WELL - 7.5, EDGE + 7.0],
        };
        // Miejsce z lekcji musi byc w kadrze, takze gdy gracz wybral inny widok.
        let part = if fits(&part) { part } else { [[DECK, POOL + 1.0], [WELL - 7.5, EDGE + 7.0], [PIT - 4.0, END]].into_iter().find(fits).unwrap_or([DECK - 0.5, END + 0.5]) };
        let (tall, top) = (37.4, -15.2);
        let z = (clean[2] / (part[1] - part[0])).min(clean[3] / tall);
        let mid = (part[0] + part[1]) / 2.0;
        // Waski ekran nie pomiesci calej czesci w dobrej skali, wiec widok jedzie za hakiem.
        let zoom = if self.bay == 1 { z } else if wide >= part[1] - part[0] { clean[3] / tall } else { z.max((clean[3] / tall).min(17.0 * s)) };
        let half = clean[2] / zoom / 2.0;
        let x = if half * 2.0 >= part[1] - part[0] { mid.clamp((DECK + half).min(mid), (END + 1.0 - half).max(mid)) } else { hall.at[0].clamp(part[0] + half, part[1] - half) };
        let x = aim.map_or(x, |b| {
            let (lo, hi) = (b[2] + 1.0 - half, b[0] - 1.0 + half);
            if lo < hi { x.clamp(lo, hi) } else { (b[0] + b[2]) / 2.0 }
        });
        let goal = [x, top + tall / 2.0, zoom];
        let now = self.eye.get_or_insert(goal);
        for n in 0..3 { now[n] += (goal[n] - now[n]) * 0.12 }
        let e = Eye { z: now[2], o: [clean[0] + clean[2] / 2.0 - now[0] * now[2], clean[1] + clean[3] / 2.0 - now[1] * now[2]] };

        // --- co jest pod mysza ---
        let m = k.i.mouse;
        let at = [(m[0] - e.o[0]) / e.z, (m[1] - e.o[1]) / e.z];
        let free = k.over(area) && !self.menu && !self.lesson.as_ref().is_some_and(|l| k.over(l.card));
        let reach = if k.i.touch { 20.0 } else { 7.0 } * s / e.z;
        let spots = hall.spots();
        let under = spots.iter().copied().filter(|_| free).filter_map(|q| {
            let b = hall.bounds(q);
            let d = [(b[0] - at[0]).max(at[0] - b[2]).max(0.0), (b[1] - at[1]).max(at[1] - b[3]).max(0.0)];
            // Caly pojemnik chwyta sie za brzeg, bo srodek zajmuja kasety.
            let whole = if matches!(q, Spot::Pit) && hall.load.is_none() { 0.02 } else { 0.0 };
            // Palec jest szerszy od kasety, wiec blisko celu z lekcji wygrywa cel.
            let whole = whole - if k.i.touch && target == Some(q) { 0.4 * reach } else { 0.0 };
            let c = (b[0] + b[2]) / 2.0;
            (d[0].hypot(d[1]) <= reach).then_some((q, d[0].hypot(d[1]) + whole + 0.001 * (c - at[0]).abs()))
        }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0);
        if free && k.i.click() {
            // Klikniecie w ladunek na haku tez go puszcza.
            hall.aim(under, at);
            if taught { r.paused = false }
        }

        // --- tlo ---
        let p = &mut *k.p;
        p.rect(field[0], field[1], field[2], field[3], 0.0, hex(0x0B1730));
        for n in 0..6 { e.fill(p, [DOOR, -30.0 + n as f32 * 5.0, END + 60.0, -25.0 + n as f32 * 5.0], 0.0, blend(hex(0x0B1730), hex(0x244A86), n as f32 / 6.0)) }
        e.fill(p, [DECK - 60.0, -14.4, DOOR, 0.0], 0.0, hex(0x14264A));
        for n in 0..10 {
            let x = DECK + 3.0 + n as f32 * 7.6;
            if x > DOOR - 2.0 { break }
            e.fill(p, [x - 0.35, -14.4, x + 0.35, 0.0], 0.0, hex(0x1B3160));
            // Lampy pod dachem i ich swiatlo na scianie.
            e.glow(p, x + 3.8, -10.5, 5.2, alpha(hex(0xFFE9B8), 0.16));
            e.fill(p, [x + 3.1, -12.0, x + 4.5, -11.75], 0.05, hex(0xFFF1CF));
        }
        // Beton pod posadzka i ziemia za sciana.
        e.fill(p, [DECK - 60.0, 0.0, DOOR + 0.4, 60.0], 0.0, STONE);
        for n in 0..8 { e.fill(p, [DECK - 60.0, 2.6 + n as f32 * 2.6, DOOR + 0.4, 2.68 + n as f32 * 2.6], 0.0, alpha(SHADE, 0.25)) }
        e.fill(p, [DOOR + 0.4, 0.0, END + 60.0, 60.0], 0.0, hex(0x23314A));
        e.fill(p, [DOOR + 0.4, 0.0, END + 60.0, 0.7], 0.0, hex(0x7E8AA2));
        e.fill(p, [DECK - 60.0, 0.0, POOL - 1.3 - (CAVITY - TRAY) - 4.2, 0.25], 0.0, STEEL);
        e.fill(p, [EDGE, 0.0, DOOR + 0.4, 0.25], 0.0, STEEL);

        // --- niecki ---
        let live = hall.live;
        let left = TRAY - 4.0;
        e.fill(p, [left, 0.0, CAVITY, FLANGE], 0.0, SHADE);
        e.fill(p, [WELL - 6.9, FLANGE - 0.1, WELL + 6.9, 21.4], 0.0, SHADE);
        e.fill(p, [POOL, 0.0, EDGE, FLOOR], 0.0, SHADE);
        // Zbiornik reaktora.
        e.fill(p, [WELL - 6.4, FLANGE, WELL + 6.4, 21.2], 3.4, STEEL);
        e.fill(p, [WELL - 6.4, FLANGE, WELL + 6.4, 14.0], 0.0, STEEL);
        e.fill(p, [WELL - 5.8, FLANGE, WELL + 5.8, 20.6], 2.9, deep(FLOOR));
        for n in 0..23 { let y = FLANGE + n as f32 * 0.4; e.fill(p, [WELL - 5.8, y, WELL + 5.8, y + 0.45], 0.0, deep(y)) }
        e.fill(p, [WELL - 6.9, FLANGE, WELL - 5.8, FLANGE + 0.7], 0.0, STEEL);
        e.fill(p, [WELL + 5.8, FLANGE, WELL + 6.9, FLANGE + 0.7], 0.0, STEEL);
        // Woda: od jasnej u gory do ciemnej na dnie.
        let boil = |x: f32| if live { 0.10 * (time * 9.0 + x * 2.1).sin() } else { 0.03 * (time * 1.4 + x * 0.7).sin() };
        let water = |p: &mut Paint, x0: f32, x1: f32, y0: f32, y1: f32| {
            let mut y = y0;
            while y < y1 {
                // Zakladka chroni przed szparami miedzy paskami.
                e.fill(p, [x0, y, x1, (y + 0.45).min(y1)], 0.0, deep(y));
                y += 0.4;
            }
            let steps = ((x1 - x0) / 0.8) as usize;
            for n in 0..steps { let x = x0 + n as f32 * (x1 - x0) / steps as f32; e.fill(p, [x, y0 - 0.06 + boil(x), x + (x1 - x0) / steps as f32, y0 + 0.08], 0.0, hex(0x9CD4FF)) }
        };
        water(p, POOL, EDGE, WATER, FLOOR);
        if hall.flood > 0.0 { water(p, left, CAVITY, FLANGE + (WATER - FLANGE) * hall.flood, FLANGE) }
        // Brama miedzy szybem a basenem.
        e.fill(p, [CAVITY, 0.0, POOL, FLOOR + 1.0], 0.0, STONE);
        let gate = if hall.open() { 1.0 } else { 0.0 };
        if gate > 0.0 { water(p, CAVITY, POOL, WATER, SILL) } else { e.fill(p, [CAVITY + 0.3, 0.2, POOL - 0.3, SILL], 0.05, hex(0xC9A24A)) }

        let core_n = hall.core.len();
        // --- swiecenie wokol goracego paliwa ---
        for (n, r) in hall.racks.iter().enumerate() {
            let Some(r) = r.filter(|r| !r.fresh()) else { continue };
            let q = hall.place(Spot::Rack(n));
            let much = (r.heat(hall.span()) / 40.0).powf(0.35).min(1.6) as f32;
            e.glow(p, q[0], q[1] + 2.4, 2.4 + 1.2 * much, alpha(GLOW, 0.13 + 0.22 * much));
        }
        if plant.outage && hall.open() { e.glow(p, WELL, CORE[0] + 2.0, 8.5, alpha(GLOW, 0.5)) }

        // --- rdzen ---
        e.fill(p, [WELL - 5.9, CORE[1], WELL + 5.9, CORE[1] + 0.4], 0.0, STEEL);
        for n in 0..core_n {
            let q = hall.place(Spot::Core(n));
            if hall.core[n] { rod(p, e, q[0], q[1], 0.38, &Rod { burn: plant.oldest(n), ..Rod::NEW }, hall.span()) }
            else { e.edge(p, [q[0] - 0.4, q[1], q[0] + 0.4, q[1] + LONG], 0.05, 1.5 * s, alpha(LINE, 0.35)) }
        }
        if hall.online {
            // RBMK: plyta z korkami, po jednym nad kazdym kanalem.
            e.fill(p, [WELL - 6.9, FLANGE - 0.4, WELL + 6.9, FLANGE + 0.5], 0.0, hex(0x8D97A8));
            for n in 0..core_n { let q = hall.place(Spot::Core(n)); if hall.core[n] { e.fill(p, [q[0] - 0.3, FLANGE - 0.6, q[0] + 0.3, FLANGE + 0.5], 0.05, DARK) } }
        }
        for n in (hall.gone..hall.parts.len()).rev() {
            piece(p, e, WELL, hall.seat(n) - hall.parts[n].tall(), hall.parts[n]);
        }
        for n in 0..hall.gone {
            if hall.resting(n) { let t = hall.tray(n); piece(p, e, t[0], t[1] - hall.parts[n].tall(), hall.parts[n]) }
        }

        // --- stojaki ---
        for n in 0..RACKS {
            let q = hall.place(Spot::Rack(n));
            let (half, c) = if n < SAFE { (0.6, PLATE) } else { (STEP / 2.0, DARK) };
            for x in [q[0] - half, q[0] + half] { e.fill(p, [x - 0.06, FLOOR - LONG + 0.3, x + 0.06, FLOOR], 0.0, c) }
            e.fill(p, [q[0] - half, FLOOR - 0.12, q[0] + half, FLOOR], 0.0, c);
            if let Some(r) = &hall.racks[n] { rod(p, e, q[0], q[1], 0.38, r, hall.span()) }
        }
        // --- pojemniki, kontener i sciana ---
        if let Some(c) = &hall.pit { cask(p, e, PIT, FLOOR - CASK - (1.0 - hall.roll[0]) * 16.0, c, hall.span(), false) }
        for n in 0..hall.rows.min(3) {
            for m in 0..PADS { let x = YARD + 2.6 + m as f32 * 3.6 + n as f32 * 0.5; e.fill(p, [x - 1.6, -CASK - 0.5 - 0.4 * n as f32, x + 1.6, 0.0], 0.15, hex(0x6F7D96)) }
        }
        for n in 0..PADS {
            let q = hall.place(Spot::Pad(n));
            e.fill(p, [q[0] - 1.75, -0.12, q[0] + 1.75, 0.3], 0.0, hex(0xA7B1C2));
            if let Some(c) = &hall.pads[n] { cask(p, e, q[0], q[1], c, hall.span(), true) }
        }
        if let Some(t) = &hall.truck {
            let far = (1.0 - hall.roll[1]).powi(2) * 9.0;
            let x = TRUCK + far;
            e.fill(p, [x - 1.8, -5.3, x + 1.8, -0.15], 0.1, hex(0x3F7F5C));
            e.fill(p, [x - 1.55, -5.1, x + 1.55, -0.35], 0.05, SHADE);
            for (n, on) in t.iter().enumerate() { if *on { rod(p, e, x + (n as f32 - 1.5) * 0.72, -0.4 - LONG, 0.28, &Rod::NEW, hall.span()) } }
        }
        e.fill(p, [DOOR - 0.4, -14.9, DOOR + 0.4, -12.6], 0.0, STEEL);
        e.fill(p, [DOOR - 0.4, 0.0, DOOR + 0.4, 6.0], 0.0, STEEL);
        e.fill(p, [DECK - 60.0, -15.0, DOOR + 0.4, -14.4], 0.0, STEEL);

        // --- suwnica: tor, wozek, kabina, liny i chwytak ---
        let yellow = hex(0xF2B52E);
        for x in [DOOR + 9.6, END] { e.fill(p, [x - 0.25, RAIL + 0.5, x + 0.25, 0.0], 0.0, hex(0x5B6A88)) }
        e.fill(p, [DECK - 60.0, RAIL - 0.75, END + 0.6, RAIL - 0.55], 0.0, yellow);
        e.fill(p, [DECK - 60.0, RAIL + 0.35, END + 0.6, RAIL + 0.6], 0.0, yellow);
        let mut x = DECK - 60.4;
        while x < END { e.line(p, [x, RAIL + 0.35], [x + 0.9, RAIL - 0.55], 0.12, blend(yellow, INK, 0.25)); e.line(p, [x + 0.9, RAIL - 0.55], [x + 1.8, RAIL + 0.35], 0.12, blend(yellow, INK, 0.25)); x += 1.8 }
        let [hx, hy] = hall.at;
        for d in [-1.3, 1.3] { let q = e.at(hx + d, RAIL - 0.95); p.disc(q[0], q[1], 0.28 * e.z, INK); p.disc(q[0], q[1], 0.14 * e.z, STEEL) }
        e.fill(p, [hx - 1.9, RAIL - 1.75, hx + 1.9, RAIL - 1.0], 0.12, yellow);
        e.fill(p, [hx + 0.95, RAIL + 0.6, hx + 2.3, RAIL + 2.2], 0.15, yellow);
        e.fill(p, [hx + 1.1, RAIL + 0.85, hx + 2.15, RAIL + 1.55], 0.08, hex(0xBFE6FF));
        // Beben kreci sie, gdy hak jedzie w gore albo w dol.
        let q = e.at(hx, RAIL - 0.1);
        p.disc(q[0], q[1], 0.6 * e.z, DARK);
        for n in 0..3 { let a = hy * 1.7 + n as f32 * 2.1; p.line(q, [q[0] + 0.5 * e.z * a.cos(), q[1] + 0.5 * e.z * a.sin()], (0.1 * e.z).max(1.0), STEEL) }
        let dx = hall.sway[0] * (hy - RAIL).min(14.0) * 0.35;
        let hook = [hx + dx, hy];
        for d in [-0.28, 0.28] { e.line(p, [hx + d, RAIL + 0.3], [hook[0] + d * 0.7, hy - 0.8], 0.07, hex(0xD9E2F2)) }
        match &hall.load {
            Some(Load::Part(n)) => {
                let part = hall.parts[*n];
                for d in [-0.7, 0.7] { e.line(p, [hook[0], hy - 0.8], [hook[0] + d * part.half(), hy + 0.3], 0.09, hex(0xD9E2F2)) }
                piece(p, e, hook[0], hy, part);
            }
            Some(Load::Cask(c)) => {
                for d in [-1.4, 1.4] { e.line(p, [hook[0], hy - 0.8], [hook[0] + d, hy + 0.3], 0.12, hex(0xD9E2F2)) }
                cask(p, e, hook[0], hy, c, hall.span(), true);
            }
            Some(Load::Fuel(r)) => {
                if !r.fresh() { e.glow(p, hook[0], hy + 2.4, 3.4, alpha(GLOW, 0.4)) }
                rod(p, e, hook[0], hy, 0.38, r, hall.span());
            }
            None => {}
        }
        e.fill(p, [hook[0] - 0.42, hy - 1.15, hook[0] + 0.42, hy - 0.45], 0.1, yellow);
        for d in [-1.0, 1.0] { let grip = if hall.load.is_some() { 0.2 } else { 0.42 }; e.line(p, [hook[0] + d * 0.3, hy - 0.5], [hook[0] + d * grip, hy + 0.12], 0.13, STEEL) }

        // --- reakcja poza reaktorem ---
        for (pile, x, y) in [(hall.pool, Self::hot(hall), FLOOR - 2.0), (hall.heart, WELL, CORE[0] + 2.0)] {
            let much = ((pile.power / 1.0e-5).ln() / 13.0).clamp(0.0, 1.15) as f32;
            if pile.power > 4.0e-4 {
                let beat = 1.0 + 0.06 * (time * 23.0).sin();
                e.glow(p, x, y, (3.0 + 11.0 * much) * beat, alpha(hex(0x4DB8FF), 0.95 * much));
                e.glow(p, x, y, (1.5 + 4.5 * much) * beat, alpha(hex(0xE4F6FF), 0.9 * much * much));
            }
            if pile.heat > 0.4 {
                for n in 0..40 {
                    let a = (n as f32 * 0.618 + time * (0.35 + 0.02 * (n % 7) as f32)).fract();
                    let q = e.at(x + ((n * 37 % 23) as f32 / 23.0 - 0.5) * (3.0 + 4.0 * a) , y + 1.5 - a * (y + 1.5 - WATER));
                    p.disc(q[0], q[1], (0.10 + 0.14 * a) * e.z, alpha(hex(0xE6F4FF), 0.55));
                }
                e.glow(p, x, WATER - 1.5, 4.0, alpha(hex(0xE6EEF8), 0.25));
            }
        }

        // --- podpisy i wskazania ---
        // Przy malej skali podpisy zachodzilyby na siebie.
        let px = (14.5 * s).min(1.9 * e.z).max(11.0);
        let label = |p: &mut Paint, x: f32, y: f32, t: &str, c: Col| {
            let q = e.at(x, y);
            if q[0] > area[0] + 30.0 * s && q[0] < area[0] + area[2] - 30.0 * s { p.center(q[0], q[1], t, px, Medium, c) }
        };
        let soft = alpha(LINE, 0.75);
        label(p, WELL, 21.4 + 1.2, tr("Reaktor"), soft);
        label(p, RACK + 1.35, FLOOR + 1.3, tr("Z borem"), PLATE);
        label(p, 43.5, FLOOR + 1.3, tr("Gęsty stojak"), soft);
        label(p, PIT, FLOOR + 1.3, tr("Pojemnik"), soft);
        label(p, TRUCK, 1.7, tr("Dostawa"), soft);
        label(p, YARD + 9.2, 2.2, tr("Plac z pojemnikami"), soft);
        let carry = hall.load.is_some();
        let pulse = 0.5 + 0.5 * (time * 4.5).sin();
        if carry {
            // Dokad mozna to odlozyc.
            for q in &spots { e.edge(p, hall.bounds(*q), 0.08, 1.5 * s, alpha(GREEN, if aim.is_some() { 0.18 } else { 0.25 + 0.25 * pulse })) }
        }
        if let Some(q) = under { e.edge(p, hall.bounds(q), 0.08, 2.5 * s, ACCENT) }
        if let Some((spot, to)) = hall.goal {
            match spot {
                Some(q) => e.edge(p, hall.bounds(q), 0.08, 3.0 * s, if hall.then { GREEN } else { ACCENT }),
                None => { let q = e.at(to[0], to[1]); p.ring(q[0], q[1], 9.0 * s, 2.0 * s, ACCENT) }
            }
        }
        // Podpis przy haku: ile zostalo pracy albo co zrobi nastepne klikniecie.
        let q = e.at(hook[0] - 1.2, hy - 1.2);
        if let Some((t, much)) = hall.busy {
            let t = format!("{} {}%", tr(t), num(much as f64 * 100.0, 0));
            tag(p, q, &t, s, ACCENT, area);
        } else if hall.ready() {
            tag(p, q, tr(if carry { "Kliknij jeszcze raz: puść" } else { "Kliknij jeszcze raz: chwyć" }), s, GREEN, area);
        }
        if let Some(t) = under.map(|q| describe(hall, plant, q)).filter(|_| !k.i.touch) {
            tag(p, [m[0] - 16.0 * s, m[1] + 34.0 * s], &t, s, LINE, area);
        }
        if let Some(b) = aim {
            let (a, c) = (e.at(b[0], b[1]), e.at(b[2], b[3]));
            // Kaseta na telefonie ma kilka pikseli, wiec obwodka jest cienka, a nad miejscem skacze strzalka.
            let d = (1.0 + 2.0 * pulse) * s;
            k.p.frame(a[0] - d, a[1] - d, c[0] - a[0] + 2.0 * d, c[1] - a[1] + 2.0 * d, 3.0 * s, 3.0 * s, GREEN);
            let (x, y) = ((a[0] + c[0]) / 2.0, a[1] - (8.0 + 7.0 * pulse) * s);
            k.p.tri([x - 12.0 * s, y - 17.0 * s], [x + 12.0 * s, y - 17.0 * s], [x, y], 0.0, GREEN);
            k.spot = Some([a[0], a[1], c[0] - a[0], c[1] - a[1]]);
        }
    }
    /// Srodek najgoretszej kupki: tam, gdzie swieze kasety stoja najblizej siebie.
    fn hot(h: &Hall) -> f32 {
        let mut list: Vec<(f32, f64)> = h.racks.iter().enumerate().filter_map(|(n, r)| Some((h.place(Spot::Rack(n))[0], r.as_ref()?.burn))).collect();
        if let Some(Load::Fuel(r)) = &h.load { if h.at[1] > SILL { list.push((h.at[0], r.burn)) } }
        let weight = |b: f64| (1.0 - 0.8 * (b / h.span()).min(1.0)) as f32;
        let near = |x: f32| list.iter().map(|q| weight(q.1).powi(2) * (-(q.0 - x).abs() / 1.2).exp()).sum::<f32>();
        list.iter().map(|q| q.0).max_by(|a, b| near(*a).total_cmp(&near(*b))).unwrap_or(43.0)
    }

    /// Przyciski, ktore maja teraz sens: nazwa, co robi i czy jest wyrozniony.
    fn orders_of(&self) -> Vec<(&'static str, Do, bool)> {
        let Some((r, h)) = self.run.as_ref().and_then(|r| Some((r, r.hall.as_ref()?))) else { return vec![] };
        let mut v = vec![];
        if !h.parts.is_empty() || !h.online {
            v.push(if r.plant.outage { ("Zamknij reaktor", Do::Close, h.blocked(&r.plant).is_none() && h.changed > 0) } else { ("Otwórz reaktor", Do::Open, false) });
        }
        v.push(("Zamów świeże kasety", Do::Order, false));
        v.push(("Zabierz pojemnik", Do::Cask, false));
        v.push(("Wlej bor do basenu", Do::Boron, h.live || h.pool.k > 1.0));
        v.push((if r.plant.outage { "Rok później" } else { "Miesiąc pracy" }, Do::Later, false));
        v
    }
    fn carry_out(&mut self, act: Do) {
        let taught = self.lesson.is_some();
        let Some(r) = &mut self.run else { return };
        let Some(h) = &mut r.hall else { return };
        if taught && matches!(act, Do::Grab | Do::Boron | Do::Cask) { r.paused = false }
        let said = match act {
            Do::Leave => return self.enter(false),
            Do::View(n) => { self.bay = n; return }
            Do::Grab => return h.press(),
            Do::Open => {
                // Wylaczenie i pierwsza minuta stygniecia mieszcza sie w jednym przycisku.
                if r.plant.scram.is_none() { r.plant.trip(Trip::Manual); r.plant.run(60.0) }
                if r.open_up() { "Reaktor wyłączony i ostudzony. Zdejmij z niego części, jedna po drugiej." } else { "Teraz nie da się otworzyć reaktora" }
            }
            Do::Close => match h.blocked(&r.plant) {
                Some(t) => t,
                None => {
                    r.close_up();
                    self.enter(false);
                    "Reaktor zamknięty, gotowy do rozruchu"
                }
            },
            Do::Order => if h.order() { return } else { "Najpierw rozładuj kasety, które już przyjechały" },
            Do::Cask if h.load.is_some() => "Najpierw odłóż to, co wisi na haku",
            Do::Cask if h.pit.is_none_or(|c| c.count() == 0) => "Pojemnik jest pusty. Włóż do niego najstarsze kasety z basenu.",
            Do::Cask => { h.aim(Some(Spot::Pit), [0.0; 2]); h.then = true; return }
            Do::Boron => { h.dose_boron(); "Bor łapie neutrony w całym basenie. Filtry usuną go, gdy będzie bezpiecznie." }
            Do::Later if h.live => "Najpierw zgaś reakcję",
            Do::Later if r.plant.outage => { h.grow(365.0); h.days += 365.0; "Minął rok. Paliwo w basenie ostygło, a elektrownia stała." }
            Do::Later if !r.plant.steady() => "Miesiąc można przeskoczyć tylko przy spokojnej pracy z automatem",
            Do::Later => if r.month() { "Minął miesiąc pracy" } else { "Paliwo się kończy: pręty są już wysunięte" },
        };
        // Lekcja sama mowi, co dalej, wiec zostaja tylko odmowy.
        let done = self.run.as_ref().is_some_and(|r| match act { Do::Open => r.plant.outage, Do::Close => !r.plant.outage, Do::Boron => true, _ => false });
        if taught && done { return }
        self.message = Some((tr(said).into(), 5.0));
    }

    /// Miernik mnozenia: skala od 0,7 do 1,05 z granica przepisow i kreska, za ktora reakcja sama sie podtrzymuje.
    fn meter(k: &mut Ink, x: f32, y: f32, wide: f32, name: &str, v: f64, limit: f64, big: bool) {
        let s = k.s;
        k.text(x, y, tr(name), 17.5, Medium, k.l.sub);
        k.p.right(x + wide, y, &num(v, 3), if big { 28.0 } else { 20.0 } * s, Bold, tone(v, limit));
        let (by, tall) = (y + 14.0 * s, 10.0 * s);
        let at = |v: f64| x + wide * ((v - 0.7) / 0.35).clamp(0.0, 1.0) as f32;
        k.p.rect(x, by, wide, tall, tall / 2.0, k.l.edge);
        k.p.rect(x, by, at(v) - x, tall, tall / 2.0, tone(v, limit));
        for (v, c) in [(limit, WARN), (1.0, RED)] { k.p.rect(at(v) - 1.5 * s, by - 4.0 * s, 3.0 * s, tall + 8.0 * s, 0.0, c) }
    }
    fn advice(&self) -> &'static str {
        let Some((r, h)) = self.run.as_ref().and_then(|r| Some((r, r.hall.as_ref()?))) else { return "" };
        let p = &r.plant;
        if h.live { return "To wypadek krytyczny: kasety stoją tak blisko, że reakcja sama się podtrzymuje. Niebieski błysk, wrzenie, promieniowanie. Woda osłania ludzi, ale paliwo się niszczy. Odsuń kasetę albo wlej bor. W 1999 roku w Tokaimurze robotnicy wlali do zbiornika za dużo uranu i dwóch z nich zmarło." }
        if h.pool.k >= 1.0 || h.heart.k >= 1.0 { return "Mnożenie przekroczyło 1. Każde rozszczepienie wywołuje więcej niż jedno następne, więc za chwilę będzie błysk. Zabierz kasetę!" }
        if h.pool.k >= LIMIT { return "Za blisko granicy. Przepisy każą trzymać mnożenie poniżej 0,95. Odstaw świeżą kasetę dalej: puste miejsce między kasetami albo płyta boru wystarczy." }
        match h.load {
            Some(Load::Fuel(r)) if r.fresh() => return "Świeża kaseta ma najwięcej uranu-235. Dwie obok siebie są jeszcze bezpieczne, trzy już nie. Stawiaj je w stojaku z borem albo z przerwami i słuchaj licznika.",
            Some(Load::Fuel(_)) => return "Zużyta kaseta zabiłaby człowieka w kilka minut, dlatego cały czas zostaje pod wodą. Odłóż ją do basenu. Najstarsze, już chłodne, mogą iść do pojemnika.",
            Some(Load::Cask(_)) => return "Pojemnik stoi potem na placu i chłodzi go samo powietrze, bez pomp i bez prądu. Może tak stać dziesiątki lat.",
            Some(Load::Part(n)) => return h.parts[n].about(),
            None => {}
        }
        if h.stored() >= RACKS - 3 { return "Basen jest prawie pełny. Włóż cztery najstarsze kasety do pojemnika i wywieź go na plac." }
        if h.online { return "Ten reaktor wymienia paliwo w czasie pracy. Wyjmij kasetę z kanału, odłóż ją do basenu i wstaw świeżą. Kanał dochodzi do mocy przez kwadrans, więc przyspiesz czas." }
        if !p.outage { return "Reaktor pracuje. Możesz rozładować świeże paliwo do basenu albo wywieźć stare w pojemniku. Żeby wymienić paliwo w rdzeniu, otwórz reaktor." }
        if let Some(q) = h.part().filter(|_| h.changed == 0) { return q.about() }
        if h.gaps() > 0 { return "W rdzeniu jest puste miejsce. Weź z basenu świeżą kasetę i wstaw ją tam." }
        if h.changed == 0 { return "Rdzeń jest odsłonięty. Zabierz najciemniejsze kasety do basenu, a na ich miejsce wstaw zielone. Zwykle wymienia się jedną trzecią." }
        if h.gone > 0 { return "Możesz wymieniać dalej albo złożyć reaktor: odstaw części w odwrotnej kolejności." }
        "Reaktor jest złożony. Zamknij go i zrób rozruch."
    }

    /// Duzy ekran: przyciski po lewej, liczby i rada po prawej.
    pub(super) fn hall_panels(&mut self, k: &mut Ink, w: f32, h: f32) {
        let s = self.scale;
        let mut act = None;
        let grabs = self.run.as_ref().and_then(|r| r.hall.as_ref()).is_some_and(|h| h.load.is_some());
        let mut y = 104.0 * s;
        k.text(28.0 * s, y + 10.0 * s, tr("Hala paliwa"), 21.0, Bold, k.l.text);
        y += 34.0 * s;
        let mut row = |k: &mut Ink, t: &str, on: bool, tall: f32, a: Do| {
            let r = [14.0 * s, y, 272.0 * s, tall * s];
            if k.button(r, tr(t), on) { act = Some(a) }
            y += (tall + 8.0) * s;
        };
        row(k, "Wróć do elektrowni", false, 44.0, Do::Leave);
        row(k, if grabs { "Puść" } else { "Chwyć" }, true, 58.0, Do::Grab);
        for (t, a, on) in self.orders_of() { row(k, t, on, 44.0, a) }
        y += 26.0 * s;
        k.text(28.0 * s, y, tr("Widok"), 17.0, Medium, k.l.sub);
        for (n, t) in ["Za hakiem", "Całość", "Reaktor", "Plac"].into_iter().enumerate() {
            let r = [(14.0 + 138.0 * (n % 2) as f32) * s, y + (14.0 + 48.0 * (n / 2) as f32) * s, 134.0 * s, 42.0 * s];
            if k.button(r, "", self.bay == n) { act = Some(Do::View(n)) }
            k.p.center(r[0] + r[2] / 2.0, r[1] + 27.0 * s, tr(t), 18.0 * s, Medium, if self.bay == n { INK } else { k.l.text });
        }
        y += 140.0 * s;
        k.p.wrap(28.0 * s, y, 250.0 * s, tr("Kliknij miejsce, a hak tam pojedzie. Drugie kliknięcie chwyta albo puszcza. Działają też strzałki i spacja."), 16.5 * s, k.l.sub);

        let Some((r, q)) = self.run.as_ref().and_then(|r| Some((r, r.hall.as_ref()?))) else { return };
        let (x, wide) = (w - 344.0 * s, 318.0 * s);
        let mut y = 124.0 * s;
        k.text(x, y, tr("Mnożenie neutronów"), 21.0, Bold, k.l.text);
        y += 44.0 * s;
        Self::meter(k, x, y, wide, "W basenie", q.pool.k, LIMIT, true);
        y += 66.0 * s;
        if r.plant.outage {
            Self::meter(k, x, y, wide, "W rdzeniu", q.heart.k, 1.0 / (1.0 - crate::plant::MARGIN), false);
            y += 60.0 * s;
        }
        for (name, v, c) in Self::facts(r, q) {
            k.text(x, y, tr(name), 18.5, Medium, k.l.text);
            k.p.right(x + wide, y, &v, 19.0 * s, Bold, c.unwrap_or(k.l.text));
            y += 36.0 * s;
        }
        y += 24.0 * s;
        k.text(x, y, tr("Co się dzieje"), 21.0, Bold, k.l.text);
        y = k.p.wrap(x, y + 32.0 * s, wide, tr(self.advice()), 18.0 * s, hex(0xC9D5EA)) + 20.0 * s;
        k.text(x, y, tr("Skąd ta liczba?"), 19.0, Bold, ACCENT);
        let y = k.p.wrap(x, y + 30.0 * s, wide, tr("Mnożenie mówi, ile nowych rozszczepień wywołuje średnio jedno. Zależy od tego, jak świeże są kasety, jak blisko stoją i co jest między nimi. Woda je spowalnia, ale też łapie, więc już jedno puste miejsce prawie rozdziela sąsiadów."), 17.0 * s, k.l.text);
        if y < h - 90.0 * s { k.p.wrap(x, y + 6.0 * s, wide, tr("W żadnym basenie elektrowni do takiego wypadku nie doszło. Pilnują tego płyty boru, przerwy i obliczenia przed każdym ruchem."), 16.5 * s, k.l.sub); }
        if let Some(a) = act.filter(|_| !self.menu) { self.carry_out(a) }
    }
    fn facts(r: &Run, h: &Hall) -> Vec<(&'static str, String, Option<Col>)> {
        let mut v = vec![("Dawka w hali", super::sievert(h.dose), Some(RED).filter(|_| h.dose > 50.0))];
        if r.plant.outage {
            v.push(("Postój", format!("{} {}", num(h.days, 1), tr("doby")), None));
            v.push(("Wymienione kasety", h.changed.to_string(), None));
        } else {
            let (p, u) = watts(r.plant.power());
            v.push(("Moc reaktora", format!("{p} {u}"), None));
        }
        v.push(("Kasety w basenie", format!("{} / {}", h.stored(), RACKS), Some(WARN).filter(|_| h.stored() > RACKS - 3)));
        if let Some(c) = h.pit.filter(|c| c.count() > 0) { v.push(("Ciepło w pojemniku", format!("{} / {} kW/t", num(c.heat(h.span()), 1), num(COOL, 0)), Some(RED).filter(|_| c.heat(h.span()) > COOL))) }
        v.push(("Pojemniki na placu", h.casks().to_string(), None));
        v
    }

    /// Telefon: licznik, rada i przyciski pod przekrojem albo obok niego.
    pub(super) fn hall_pocket(&mut self, k: &mut Ink, w: f32, h: f32) {
        let (_, a) = self.stage(w, h);
        let s = self.scale;
        k.p.rect(a[0], a[1], a[2], a[3], 0.0, k.l.panel);
        let (x, wide) = (a[0] + 12.0 * s, a[2] - 24.0 * s);
        let mut act = None;
        {
            let Some((r, q)) = self.run.as_ref().and_then(|r| Some((r, r.hall.as_ref()?))) else { return };
            Self::meter(k, x, a[1] + 26.0 * s, wide, "Mnożenie w basenie", q.pool.k, LIMIT, false);
            let mut t = format!("{} {} / {}", tr("Kasety w basenie"), q.stored(), RACKS);
            if r.plant.outage { t = format!("{t}   {} {}", tr("W rdzeniu"), num(q.heart.k, 3)) }
            if let Some(c) = q.pit.filter(|c| c.count() > 0) { t = format!("{t}   {} kW/t", num(c.heat(q.span()), 1)) }
            let px = (16.0 * s * (wide / k.p.width(&t, 16.0 * s, Medium)).min(1.0)).floor() / s;
            k.text(x, a[1] + 72.0 * s, &t, px, Medium, k.l.sub);
        }
        let mut list = self.orders_of();
        for (n, t) in ["Za hakiem", "Całość", "Reaktor", "Plac"].into_iter().enumerate() { list.push((t, Do::View(n), self.bay == n)) }
        let cols = if a[2] > 400.0 * s { 3 } else { 2 };
        let one = (wide - (cols - 1) as f32 * 6.0 * s) / cols as f32;
        let top = a[1] + 90.0 * s;
        // Na lezacym telefonie jest mniej miejsca w pionie, wiec rzedy sa nizsze.
        let each = ((a[3] - 98.0 * s) / list.len().div_ceil(cols) as f32).min(ROW * s);
        for (n, (t, a, on)) in list.into_iter().enumerate() {
            let r = [x + (n % cols) as f32 * (one + 6.0 * s), top + (n / cols) as f32 * each, one, each - 6.0 * s];
            // Nazwy widokow powtarzaja sie na rysunku, a lekcja wskazuje rysunek.
            let point = k.point;
            if matches!(a, Do::View(_)) { k.point = "" }
            if k.button(r, tr(t), on) { act = Some(a) }
            k.point = point;
        }
        if let Some(a) = act.filter(|_| !self.menu) { self.carry_out(a) }
    }
    pub(super) fn hall_bar(&mut self, k: &mut Ink, r: [R; 2]) {
        let grabs = self.run.as_ref().and_then(|r| r.hall.as_ref()).is_some_and(|h| h.load.is_some());
        let back = k.button(r[0], tr("Wróć do elektrowni"), false);
        let grab = k.button(r[1], tr(if grabs { "Puść" } else { "Chwyć" }), true);
        if back { self.carry_out(Do::Leave) } else if grab { self.carry_out(Do::Grab) }
    }
}

fn tag(p: &mut Paint, at: V2, t: &str, s: f32, c: Col, area: R) {
    let wide = p.width(t, 16.0 * s, Medium) + 20.0 * s;
    let x = at[0].min(area[0] + area[2] - wide - 6.0 * s).max(area[0] + 6.0 * s);
    let y = (at[1] - 30.0 * s).clamp(area[1] + 4.0 * s, area[1] + area[3] - 34.0 * s);
    p.rect(x, y, wide, 30.0 * s, 6.0 * s, alpha(INK, 0.94));
    p.frame(x, y, wide, 30.0 * s, 6.0 * s, 1.5 * s, alpha(c, 0.6));
    p.text(x + 10.0 * s, y + 20.5 * s, t, 16.0 * s, Medium, c);
}
/// Co wiadomo o tym, co stoi w tym miejscu.
fn describe(h: &Hall, p: &Plant, q: Spot) -> String {
    let fuel = |r: &Rod| {
        if r.fresh() { return format!("{}{}", tr("Świeża kaseta"), if r.broken { tr(", rozszczelniona") } else { "" }) }
        format!("{}: {} MWd/kg, {} {}, {} kW/t{}", tr("Zużyta kaseta"), num(r.burn, 0), years(r.age), tr("poza rdzeniem"), num(r.heat(h.span()), 1), if r.broken { tr(", rozszczelniona") } else { "" })
    };
    if h.load.is_some() {
        return tr(match q { Spot::Rack(n) if n < SAFE => "Stojak z płytami boru", Spot::Rack(_) => "Gęsty stojak, bez boru", Spot::Core(_) => "Puste miejsce w rdzeniu", Spot::Cell(_) => "Miejsce w pojemniku", Spot::Pad(_) => "Miejsce na placu", _ => "Tu stanie ta część" }).into();
    }
    match q {
        Spot::Stack | Spot::Rest(_) => tr(if let Spot::Rest(n) = q { h.parts[n] } else { h.parts[h.gone] }.name()).into(),
        Spot::Core(n) => format!("{}: {} MWd/kg", tr("Kaseta w rdzeniu"), num(p.oldest(n), 0)),
        Spot::Rack(n) => h.racks[n].as_ref().map_or(String::new(), fuel),
        Spot::Cell(n) => h.pit.and_then(|c| c.rods[n]).as_ref().map_or(String::new(), fuel),
        Spot::Truck(_) => tr("Świeża kaseta").into(),
        Spot::Pit => tr("Zamknij pojemnik i wywieź go na plac").into(),
        Spot::Pad(_) => tr("Pojemnik na placu").into(),
    }
}
