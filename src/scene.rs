//! Rysuje projekt na trzy sposoby: niebieska kreska (edycja), klocki i widok realistyczny.

use crate::flow::{Fluid, Key};
use crate::paint::{alpha, blend, hex, Col, Paint, Shape, Weight, V2};
use crate::plan::{Check, Fuel, Item, Kind, Plan, Role, DIRS, PLATE};
use crate::plant::{Plant, Source};
use crate::space::Craft;
use Kind::*;
#[path = "scene_rocket.rs"]
mod rocket;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    Edit,
    Blocks,
    Real,
}

pub const FIELD: Col = hex(0x1D4C9E);
pub const LINE: Col = hex(0xEAF1FF);
pub const ACCENT: Col = hex(0xFFD23F);
const NIGHT: Col = hex(0x0B1730);
const DARK: Col = hex(0x0C1118);

/// Co rusza sie na ekranie.
#[derive(Clone, Copy, Default, Debug)]
pub struct Motion {
    pub main: f32,
    pub exhaust: f32,
    pub feed: f32,
    pub cooling: f32,
    pub relief: f32,
    pub bypass: f32,
    pub injection: f32,
    pub reserve: f32,
    pub shaft: f32,
    pub primary: f32,
    /// Kat i predkosc wirnika kazdej pompy, w kolejnosci z `Plant::pumps`.
    pub wheels: [f32; 12],
    pub spins: [f32; 12],
    /// To samo dla pomp wtrysku, a na koncu, na ile otwarty jest zawor.
    pub lines: [[f32; 3]; 4],
    /// Predkosc przeplywu [jednostki rysunku na sekunde]: para, wylot, obejscie, zawor bezpieczenstwa, obieg pierwotny,
    /// zasilanie, chlodzenie, wtrysk, zbiorniki pod azotem.
    pub speed: [f32; 9],
    /// Otwarcie obejscia i zaworu bezpieczenstwa. Zawor, ktory drga na granicy, na rysunku stoi uchylony, a rura nie miga.
    pub open: [f32; 2],
    /// Dziura w rurze: miejsce, kierunek i rodzaj rury.
    pub hole: Option<(V2, V2, Role)>,
    /// Gdzie pekl zbiornik: bok (-1 lewy, 1 prawy) i wysokosc na rysunku.
    pub rift: Option<(f32, f32)>,
    /// Stopiona czesc rdzenia.
    pub melted: f32,
    /// Przechyl zerwanej pokrywy: zostaje po ladowaniu.
    pub tilt: f32,
    /// Trzesienie ziemi: ile sekund jeszcze potrwa. Tsunami: ile sekund temu przyszlo, 0 to wcale.
    pub quake: f32,
    pub wave: f32,
    /// Woz strazacki: 0 za kadrem, 1 na miejscu.
    pub truck: f32,
    /// Okret: kat sruby i przeplynieta droga na obrazie.
    pub screw: f32,
    pub sail: f32,
    /// Silnik statku: droga cieczy, gazu w kanalach i gazu za dysza, kat wirnika pompy oraz predkosc cieczy i gazu w rurach.
    pub liquid: f32,
    pub gas: f32,
    pub jet: f32,
    pub rotor: f32,
    pub rush: [f32; 2],
    /// Na ile ciag przyciska wodor do dna zbiornika: 0 plywa, 1 stoi.
    pub settled: f32,
}

/// Czolo fali idzie z prawej strony na lewa.
pub fn front(w: &crate::real::Window, t: f32) -> f32 {
    w.from[0] + w.size()[0] - 520.0 * t
}

/// Podpis elementu: zwykle miejsce (poczatek linii pisma) i prostokat elementu na ekranie.
struct Label {
    text: &'static str,
    at: V2,
    body: [f32; 4],
    col: Col,
}

pub struct Scene<'a> {
    pub p: &'a mut Paint,
    pub plan: &'a Plan,
    pub check: &'a Check,
    pub run: Option<(&'a Plant, Motion)>,
    /// Woda i para policzone piksel po pikselu; bez nich rysunek pokazuje klocki.
    pub fluid: Option<&'a Fluid>,
    pub look: Look,
    pub org: V2,
    pub zoom: f32,
    /// Grubosc kreski i wielkosc pisma interfejsu.
    pub ui: f32,
    pub time: f32,
}

const WATER: f32 = 1.0;
const STEAM: f32 = 2.0;
pub const STEEL: f32 = 3.0;
const BOIL: f32 = 4.0;
const MIST: f32 = 5.0;
const STONE: f32 = 7.0;
const GRADIENT: f32 = 8.0;
const COPPER: f32 = 9.0;
const DROPS: f32 = 10.0;
// Tylko w widoku realistycznym (real.wgsl).
const HOLLOW: f32 = 11.0;
const HALL: f32 = 12.0;
pub const LAMP: f32 = 13.0;
const FUEL: f32 = 14.0;
const BLUE: f32 = 15.0;
const WHEEL: f32 = 16.0;
const BLADES: f32 = 17.0;
const BUBBLES: f32 = 18.0;
const SHADE: f32 = 19.0;
const ROD: f32 = 20.0;
const GRAPHITE: f32 = 21.0;
const FLOOD: f32 = 22.0;
/// Obraz z `fluid`: miejsce w teksturze i bok piksela.
const FLUID: f32 = 23.0;
/// Stal i beton, ktore stoja w tle: gaz przechodzi przed nimi.
pub const BEHIND: [f32; 4] = [STEEL, 1.0, 0.0, 0.0];
/// Malowana blacha poszycia, bez rdzy.
pub const PAINTED: [f32; 4] = [STEEL, 0.0, 1.0, 0.0];
/// Wysokosc garbu nad wyrzutniami rakiet.
const HUMP: f32 = 118.0;
const PILLAR: [f32; 4] = [STONE, 1.0, 0.0, 0.0];

pub fn pipe_width(r: Role) -> f32 {
    match r {
        Role::Exhaust => 40.0,
        Role::Main | Role::HotLeg | Role::ColdLeg => 24.0,
        Role::Hot | Role::Cold | Role::PoolOut | Role::PoolIn => 20.0,
        Role::Feed | Role::Bypass | Role::Suction | Role::Propellant => 16.0,
        _ => 14.0,
    }
}

/// 1, gdy punkt lezy na lewo od srodka.
fn s_side(x: f32, c: f32) -> f32 {
    if x < c { 1.0 } else { -1.0 }
}

/// Jedna skala barw dla calej wody: 0 niebieska, 1 pomaranczowa. Rozciagnieta wokol temperatury pracy, bo nitki
/// obiegu roznia sie tylko o trzydziesci stopni.
pub fn warmth(t: f64) -> f32 {
    if t < 250.0 { (t - 20.0) / 230.0 * 0.45 } else { 0.45 + (t - 250.0) / 80.0 * 0.5 }.clamp(0.0, 1.0) as f32
}
/// Zaokraglenie zbiornika.
pub fn curve(plan: &Plan, i: &Item) -> f32 {
    match i.kind {
        Vessel if plan.first(Core).is_some_and(|c| c.fuel == Fuel::Rbmk) => 30.0,
        Vessel | Boiler | Pressurizer => i.size[0].min(i.size[1]) * 0.48,
        Tank => rocket::dome(i),
        _ => 0.0,
    }
}
/// Jak daleko od przylacza jest zaokraglona sciana, liczac przy krawedzi rury o szerokosci `wide`.
pub fn gap(plan: &Plan, i: &Item, q: &crate::plan::Socket, wide: f32) -> f32 {
    if i.kind == Nozzle { return rocket::shy(i) }
    let (b, r) = (i.bounds(), curve(plan, i));
    let a = if q.dir[0] != 0.0 { 1 } else { 0 };
    let near = (q.at[a] - b[a]).min(b[a + 2] - q.at[a]) - wide / 2.0;
    let d = (r - near).clamp(0.0, r);
    r - (r * r - d * d).sqrt()
}

/// Lustro wody w obiegu pierwotnym albo nic, gdy wypelnia go cala woda. Nad rdzeniem i w nim jest to jedno i to samo lustro:
/// dopoki pompy pedza mieszanine wody i pary przez rdzen, nie ma go wcale, bo mieszanina zajmuje wszystko.
pub fn primary_line(plan: &Plan, i: &Item, p: &Plant) -> Option<f32> {
    let (core, l) = (plan.first(Core)?, p.spec.primary?);
    let down = ((l.bare[0] - p.primary.water) / (l.bare[0] - l.bare[1])) as f32;
    let carried = p.recirc * ((0.95 - p.primary.void) / 0.15).clamp(0.0, 1.0);
    if !p.primary.boiling || carried > 0.9 { return None }
    let down = if down > 0.0 { p.bare() as f32 } else { down };
    Some((core.at[1] + down * core.size[1]).clamp(i.at[1] + 8.0, i.at[1] + i.size[1] - 14.0))
}

/// Otwor rury w scianie naczynia, od przylacza w glab.
#[derive(Clone, Copy, Debug)]
pub struct Mouth {
    pub at: V2,
    /// W glab naczynia.
    pub dir: V2,
    /// Grubosc sciany i promien jej rogu od srodka.
    pub wall: f32,
    pub r: f32,
    /// Odleglosc osi rury od rogu wnetrza, liczac w prawo od kierunku w glab, i dlugosc tego boku.
    pub from: f32,
    pub side: f32,
}
impl Mouth {
    /// Jak daleko od przylacza jest wewnetrzna strona sciany `y` od osi rury (w prawo, patrzac w glab).
    pub fn deep(&self, y: f32) -> f32 {
        let s = self.from + y;
        let h = (self.r - s.min(self.side - s)).clamp(0.0, self.r);
        self.wall + self.r - (self.r * self.r - h * h).max(0.0).sqrt()
    }
    /// Najdalszy punkt otworu szerokosci `w`.
    pub fn most(&self, w: f32) -> f32 {
        self.deep(-w / 2.0).max(self.deep(w / 2.0))
    }
}
/// Otwor w scianie, przez ktory przechodzi rura do przylacza `n`.
pub fn mouth(plan: &Plan, i: &Item, n: usize) -> Option<Mouth> {
    let (wall, r) = match i.kind {
        Vessel => (11.0, curve(plan, i)),
        Boiler | Pressurizer => (9.0, curve(plan, i)),
        Condenser | Exchanger => (9.0, 9.0),
        Injection | Accumulator => (7.0, 14.0),
        Pool => (if i.fuel == Fuel::Magic { crate::plan::WALL } else { 16.0 }, 0.0),
        Turbine if n == 0 => (8.0, 0.0),
        Tower if n == 1 => (9.0, 0.0),
        Sea => (7.0, 0.0),
        _ => return None,
    };
    let q = i.socket(n);
    Some(hole(i, q.at, [-q.dir[0], -q.dir[1]], wall, r))
}
/// Otwor w scianie grubosci `wall` z rogami o promieniu `r`; `dir` pokazuje w glab.
fn hole(i: &Item, at: V2, dir: V2, wall: f32, r: f32) -> Mouth {
    let b = i.bounds();
    // Os wzdluz sciany i to, czy "w prawo" znaczy w strone rosnacych wspolrzednych.
    let (a, up) = if dir[0] != 0.0 { (1, dir[0] > 0.0) } else { (0, dir[1] < 0.0) };
    let side = b[a + 2] - b[a] - 2.0 * wall;
    let from = at[a] - b[a] - wall;
    Mouth { at, dir, wall, r: (r - wall).max(0.0), from: if up { from } else { side - from }, side }
}
/// Wylot pary z boku zbiornika, ktory lezy pod zwyklym lustrem: w srodku stoi rura, ktora bierze pare znad wody.
/// Od jej otwartej gory do przylacza `n`.
fn hood(plan: &Plan, i: &Item, n: usize, w: f32, spec: &crate::plant::Spec) -> Option<[V2; 3]> {
    if i.kind != Vessel || spec.primary.is_some() || spec.heavy || !plan.hot(i) { return None }
    let (core, s) = (plan.first(Core)?, i.socket(n));
    let unit = core.size[1] / (spec.core[1] - spec.core[0]) as f32;
    let y = core.at[1] + core.size[1] + (spec.core[0] - spec.level) as f32 * unit;
    if s.dir[0] == 0.0 || s.at[1] + w / 2.0 < y - 4.0 { return None }
    let x = s.at[0] - s.dir[0] * (11.0 + 8.0 + w / 2.0);
    Some([[x, (y - 12.0).max(i.at[1] + 16.0)], [x, s.at[1]], [s.at[0] - s.dir[0] * 11.0, s.at[1]]])
}
/// Takie rury przy zbiorniku `i`: najszersza rura parowa kazdego przylacza, jego numer, os i szerokosc.
pub fn hoods(plan: &Plan, check: &Check, i: &Item, spec: &crate::plant::Spec) -> Vec<(u32, usize, [V2; 3], f32)> {
    let mut out: Vec<(u32, usize, [V2; 3], f32)> = vec![];
    for q in &plan.pipes {
        for e in [q.from, q.to].into_iter().filter(|e| e.0 == i.id) {
            let role = check.role(q.id).0;
            if !matches!(role, Role::Main | Role::Bypass | Role::Relief) { continue }
            let w = pipe_width(role);
            let Some(pts) = hood(plan, i, e.1, w, spec) else { continue };
            match out.iter_mut().find(|h| h.1 == e.1) { Some(h) if h.3 >= w => {} Some(h) => *h = (q.id, e.1, pts, w), None => out.push((q.id, e.1, pts, w)) }
        }
    }
    out
}
/// Ile rury o szerokosci `w` lezy na rysunku za jej przylaczem: w otworze sciany, w krocu turbiny albo w chlodni az do zraszacza.
pub fn reach(plan: &Plan, i: &Item, n: usize, w: f32) -> f32 {
    match (i.kind, n) {
        (Tower, 0) => { let (s, x) = (i.socket(0).at[0], i.center()[0]); (x - s).abs() - 0.243 * i.size[0] }
        (Turbine, 1) => i.socket(1).at[1] - i.at[1] - 0.7 * i.size[1],
        _ => mouth(plan, i, n).map_or(0.0, |m| m.most(w) + 3.0),
    }
}

/// Naped okretu, ktory nie jest elementem projektu: skraplacz, czerpnia i dwie polowy glownej turbiny.
pub struct Drive {
    pub items: [Item; 4],
    pub pipes: Vec<Line>,
}
/// Rura napedu i to, ile jej lezy za oboma koncami, w otworach scian.
pub struct Line {
    pub id: u32,
    pub pts: Vec<V2>,
    pub w: f32,
    pub role: Role,
    pub ends: [Option<Mouth>; 2],
}
impl Line {
    pub fn necks(&self) -> [f32; 2] {
        self.ends.map(|m| m.map_or(0.0, |m| m.most(self.w) + 3.0))
    }
}
pub fn drive(plan: &Plan) -> Option<Drive> {
    let h = plan.hull?;
    let k = (h[3] - h[1]) / 720.0;
    let (a, y) = (|d: f32| h[2] + d * k, |d: f32| h[1] + d * k);
    let item = |id: u32, kind: Kind, b: [f32; 4], flip: bool| Item { id: u32::MAX - id, kind, at: [a(b[0]), y(b[1])], size: [(b[2] - b[0]) * k, (b[3] - b[1]) * k], rot: 0, flip, power: 1.0, fuel: Default::default(), enrich: 0.0, clad: Default::default(), blunt: false };
    // Morze chlodzi glowny skraplacz przez wlasna czerpnie. Para wpada miedzy dwa korpusy i rozchodzi sie na obie strony.
    let items = [item(1, Condenser, [40.0, 330.0, 540.0, 550.0], false), item(2, Sea, [570.0, 705.0, 710.0, 775.0], false), item(3, Turbine, [70.0, 55.0, 290.0, 245.0], true), item(4, Turbine, [290.0, 55.0, 510.0, 245.0], false)];
    let [cond, sea, ..] = &items;
    let (h1, c1, h0, c0) = (cond.socket(2).at, cond.socket(3).at, sea.socket(0).at, sea.socket(1).at);
    let line = |id: u32, pts: Vec<V2>, w: f32, role: Role, ends: [Option<Mouth>; 2]| Line { id: u32::MAX - id, pts, w, role, ends };
    let mut pipes = vec![
        line(10, vec![h1, [h0[0], h1[1]], h0], 20.0, Role::Hot, [mouth(plan, cond, 2), mouth(plan, sea, 0)]),
        line(11, vec![c0, [c0[0], c1[1]], c1], 20.0, Role::Cold, [mouth(plan, sea, 1), mouth(plan, cond, 3)]),
    ];
    for (n, t) in items[2..].iter().enumerate() {
        let e = t.socket(1).at;
        let top = [e[0], cond.at[1]];
        pipes.push(line(12 + n as u32, vec![[e[0], e[1] - 30.0 * k], top], 40.0, Role::Exhaust, [None, Some(hole(cond, top, [0.0, 1.0], 9.0, 9.0))]));
    }
    // Rura parowa odchodzi przed turbina generatora i biegnie pod stropem.
    let (x, from) = (a(290.0), plan.first(Turbine).map_or([h[2], y(16.0)], |t| t.socket(0).at));
    pipes.push(line(14, vec![from, [from[0], y(16.0)], [x, y(16.0)], [x, y(126.0)]], 20.0, Role::Main, [None; 2]));
    Some(Drive { items, pipes })
}

/// Poziom wody na rysunku.
pub fn surface(plan: &Plan, i: &Item, p: &Plant) -> f32 {
    // Wysokosc zbiornika w metrach: rdzen na rysunku ustala skale.
    let k = p.spec;
    let Some(core) = plan.first(Core) else { return i.at[1] };
    if k.gas.is_some() { return i.at[1] + i.size[1] }
    // Tu widac moderator, a woda chlodzaca plynie w rurach.
    if k.heavy { return i.at[1] + i.size[1] - 11.0 - p.bath.level as f32 * (i.size[1] - 30.0) }
    if k.primary.is_some() {
        return primary_line(plan, i, p).unwrap_or(i.at[1] + 8.0);
    }
    let unit = core.size[1] as f64 / (k.core[1] - k.core[0]);
    let foot = (core.at[1] + core.size[1]) as f64 + k.core[0] * unit;
    ((foot - p.level() * unit) as f32).clamp(i.at[1] + 8.0, i.at[1] + i.size[1])
}

/// Rurki wytwornicy w ksztalcie odwroconego U i wezownica skraplacza, zgodnie z biegiem wody.
pub fn utube(plan: &Plan, i: &Item) -> Vec<V2> {
    let b = i.bounds();
    let (mut hot, mut cold) = (i.socket(3).at, i.socket(4).at);
    // Rurki zaczynaja sie na scianie, a nie na rogu prostokata.
    hot[0] += if i.flip { -1.0 } else { 1.0 } * gap(plan, i, &i.socket(3), 0.0);
    cold[1] -= gap(plan, i, &i.socket(4), 0.0);
    let far = if i.flip { b[0] + b[2] - cold[0] } else { b[0] + i.size[0] * 0.25 };
    let top = b[1] + i.size[1] * 0.42;
    vec![hot, [far, hot[1]], [far, top], [cold[0], top], cold]
}
pub fn snake(i: &Item) -> Vec<V2> {
    let b = i.bounds();
    let (hot, cold) = (i.socket(2).at, i.socket(3).at);
    let far = if i.flip { b[2] - 33.0 } else { b[0] + 33.0 };
    if (hot[1] - cold[1]).abs() > 1.0 { vec![cold, [far, cold[1]], [far, hot[1]], hot] } else { vec![cold, hot] }
}

/// Kawalek przekroju wymiennika w widoku realistycznym: komora wodna albo rurka.
pub struct Duct {
    pub pts: Vec<V2>,
    pub w: f32,
    /// Barwa na poczatku i na koncu: 0 to woda, ktora wchodzi do wymiennika, 1 to ta, ktora wychodzi.
    pub warm: [f32; 2],
    /// Predkosc wzgledem rury; w szerokiej komorze woda plynie wolniej, a minus znaczy, ze pod prad `pts`.
    pub pace: f32,
}
/// Jaka czesc odstepu miedzy rurkami zajmuje ich wnetrze: musza sie w nim zmiescic ze trzy piksele wody.
const BORE: f32 = 0.55;
/// Numery kawalkow: komora wlotowa i wylotowa, a dalej rurki (w skraplaczu przed nimi komora zwrotna).
pub fn ducts(i: &Item) -> Vec<Duct> {
    let b = i.bounds();
    let d = if i.flip { -1.0 } else { 1.0 };
    let duct = |pts: Vec<V2>, w: f32, warm: [f32; 2], pace: f32| Duct { pts, w, warm, pace };
    match i.kind {
        Condenser | Exchanger => {
            let s = Shell::new(i);
            let (hot, cold) = (i.socket(2).at, i.socket(3).at);
            // Dolna polowa rurek plynie w glab, gorna wraca; gdy zimna woda wchodzi gora, jest odwrotnie.
            let under = cold[1] > hot[1];
            let (low, high) = ((s.mid + s.y1 + 6.0) / 2.0, (s.y0 - 6.0 + s.mid) / 2.0);
            let (first, second) = if under { (low, high) } else { (high, low) };
            let tall = |y: f32| if y == low { s.y1 + 6.0 - s.mid } else { s.mid - s.y0 + 6.0 };
            let deep = s.near - d * 21.0;
            let mut out = vec![
                duct(vec![[s.near, first], [deep, first]], tall(first), [0.0; 2], 0.4),
                duct(vec![[deep, second], [s.near, second]], tall(second), [1.0; 2], 0.4),
                duct(if under { vec![[s.far + d * 7.0, s.y1 + 6.0], [s.far + d * 7.0, s.y0 - 6.0]] } else { vec![[s.far + d * 7.0, s.y0 - 6.0], [s.far + d * 7.0, s.y1 + 6.0]] }, 14.0, [0.5; 2], 0.6),
            ];
            let gap = (s.y1 - s.y0) / s.rows as f32;
            let bore = (BORE * gap).min(14.0);
            for k in 0..s.rows {
                let y = s.y0 + (k as f32 + 0.5) * gap;
                let (start, turn) = ([s.near - d * 24.0, y], [s.far + d * 17.0, y]);
                out.push(if (k * 2 >= s.rows) == under { duct(vec![start, turn], bore, [0.0, 0.5], 1.0) } else { duct(vec![turn, start], bore, [0.5, 1.0], 1.0) });
            }
            out
        }
        Boiler => {
            let (sheet, mid) = (i.socket(3).at[1] - 24.0, (b[0] + b[2]) / 2.0);
            let (x0, x1) = (b[0] + 9.0, b[2] - 9.0);
            let (y, tall) = ((sheet + b[3] - 9.0) / 2.0, b[3] - 9.0 - sheet);
            // Komory sa obrazami od lewej do prawej, bo wycina sie z nich ksztalt dna.
            let (near, far) = if i.flip { ([mid, x1], [x0, mid]) } else { ([x0, mid], [mid, x1]) };
            let room = |x: [f32; 2], t: f32| duct(vec![[x[0], y], [x[1], y]], tall, [t; 2], 0.35 * d);
            let mut out = vec![room(near, 0.0), room(far, 1.0)];
            let (n, top) = (3, b[1] + i.size[1] * 0.42);
            let gap = (mid - x0) / n as f32;
            for k in 0..n {
                let (e, y) = (d * (k as f32 + 0.5) * gap, top + (n - 1 - k) as f32 * gap);
                out.push(duct(vec![[mid - e, sheet], [mid - e, y], [mid + e, y], [mid + e, sheet]], (BORE * gap).min(14.0), [0.0, 1.0], 1.0));
            }
            out
        }
        _ => vec![],
    }
}
/// Przekroj skraplacza: `near` to sciana z przylaczami, `far` naprzeciwko, a miedzy nimi rurki od `y0` do `y1`.
struct Shell {
    near: f32,
    far: f32,
    y0: f32,
    y1: f32,
    mid: f32,
    rows: usize,
}
impl Shell {
    fn new(i: &Item) -> Self {
        let b = i.bounds();
        let (near, far) = if i.flip { (b[0] + 9.0, b[2] - 9.0) } else { (b[2] - 9.0, b[0] + 9.0) };
        let y0 = b[1] + 9.0 + 0.10 * i.size[1];
        let y1 = b[3] - 9.0 - 0.30 * i.size[1] * if i.kind == Condenser { 1.0 } else { 0.35 };
        let rows = ((y1 - y0) / 18.0).clamp(4.0, 12.0) as usize / 2 * 2;
        Shell { near, far, y0, y1, mid: (i.socket(2).at[1] + i.socket(3).at[1]) / 2.0, rows }
    }
}
/// Rury z woda w betonowym szybie wokol reaktora z kulami: woda krazy sama, przy cieplejszej scianie szybciej.
pub fn risers(plan: &Plan) -> Vec<Vec<V2>> {
    plan.shaft().map_or(vec![], |b| [b[0] + 19.0, b[2] - 19.0].map(|x| vec![[x, b[3] - 20.0], [x, b[1] + 6.0]]).to_vec())
}
/// Cieplo oddane scianie szybu na skali 0..1.
pub fn radiant(p: &Plant) -> f32 {
    (p.bed.lost / 2.0).clamp(0.0, 1.0) as f32
}

/// Rura kranu nad czajnikiem i jej srednica.
pub fn spout(plan: &Plan) -> Option<(Vec<V2>, f32)> {
    let (at, b) = (plan.tap()?, plan.first(Pool)?.bounds());
    let k = (b[2] - b[0]) / 260.0;
    let out = b[0] + 0.14 * (b[2] - b[0]);
    Some((vec![[at[0] - 90.0 * k, at[1]], [out, at[1]], [out, at[1] + 22.0 * k]], 14.0 * k))
}

/// Kawalek rury: prosty (`r` = 0, `a` to poczatek) albo kolanko (`a` to srodek luku, znak `r` mowi, w ktora strone skreca).
#[derive(Clone, Copy, Debug)]
pub struct Bend {
    pub a: V2,
    pub d: V2,
    pub r: f32,
    pub len: f32,
    /// Droga od poczatku rury.
    pub done: f32,
}
impl Bend {
    /// Punkt na rysunku: `s` wzdluz kawalka, `t` w poprzek.
    pub fn at(&self, s: f32, t: f32) -> V2 {
        let (a, d) = (self.a, self.d);
        if self.r == 0.0 { return [a[0] + d[0] * s - d[1] * t, a[1] + d[1] * s + d[0] * t] }
        let (turn, r) = (self.r.signum(), self.r.abs());
        let ((sin, cos), far) = ((s / r).sin_cos(), r - t * turn);
        [a[0] + (d[1] * turn * cos + d[0] * sin) * far, a[1] + (-d[0] * turn * cos + d[1] * sin) * far]
    }
}
/// Os rury o srednicy `w` z okraglymi kolankami i jej dlugosc.
pub fn bends(pts: &[V2], w: f32) -> (Vec<Bend>, f32) {
    let span = |s: &[V2]| (s[0][0] - s[1][0]).abs() + (s[0][1] - s[1][1]).abs();
    // Zakret o zerowej dlugosci albo na wprost nie jest zakretem.
    let mut way: Vec<V2> = vec![];
    for q in pts {
        if way.last().is_some_and(|l| span(&[*l, *q]) < 0.5) { continue }
        if let [.., a, b] = way[..] {
            if (a[0] - b[0]).abs() < 0.1 && (b[0] - q[0]).abs() < 0.1 || (a[1] - b[1]).abs() < 0.1 && (b[1] - q[1]).abs() < 0.1 { way.pop(); }
        }
        way.push(*q);
    }
    let n = way.len();
    if n < 2 { return (vec![], 0.0) }
    let turn = |j: usize| {
        if j == 0 || j == n - 1 { return 0.0 }
        let room = |k: usize, end: bool| span(&way[k..k + 2]) * if end { 1.0 } else { 0.5 };
        (w * 0.5 + 9.0).min(room(j - 1, j == 1)).min(room(j, j == n - 2))
    };
    let (mut out, mut done) = (vec![], 0.0);
    for k in 0..n - 1 {
        let (a, b) = (way[k], way[k + 1]);
        let len = span(&way[k..k + 2]);
        let d = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        let (r0, r1) = (turn(k), turn(k + 1));
        let straight = len - r0 - r1;
        if straight > 0.01 {
            out.push(Bend { a: [a[0] + d[0] * r0, a[1] + d[1] * r0], d, r: 0.0, len: straight, done });
            done += straight;
        }
        if r1 > 0.0 {
            let c = way[k + 2];
            let side = if d[0] * (c[1] - b[1]) - d[1] * (c[0] - b[0]) > 0.0 { 1.0 } else { -1.0 };
            let len = r1 * std::f32::consts::FRAC_PI_2;
            out.push(Bend { a: [b[0] - d[0] * r1 - d[1] * side * r1, b[1] - d[1] * r1 + d[0] * side * r1], d, r: side * r1, len, done });
            done += len;
        }
    }
    (out, done)
}

/// Kolor rozgrzanego metalu.
fn ember(t: f64) -> Col {
    let k = ((t - 550.0) / 2000.0).clamp(0.0, 1.0) as f32;
    if k < 0.4 { blend(hex(0x7A1E16), hex(0xF0561D), k / 0.4) } else { blend(hex(0xF0561D), hex(0xFFF0B8), (k - 0.4) / 0.6) }
}

impl Scene<'_> {
    pub fn at(&self, p: V2) -> V2 {
        [self.org[0] + p[0] * self.zoom, self.org[1] + p[1] * self.zoom]
    }
    pub fn steel(&self) -> Col {
        match self.look {
            Look::Edit => LINE,
            Look::Blocks => hex(0x8FA3C4),
            Look::Real => hex(0x8C98A5),
        }
    }
    fn hollow(&self) -> Col {
        match self.look {
            Look::Edit => FIELD,
            Look::Blocks => NIGHT,
            Look::Real => hex(0x10161D),
        }
    }
    pub fn block(&mut self, b: [f32; 4], r: f32, stroke: f32, clip: f32, col: Col, mat: [f32; 4], alt: [f32; 2]) {
        let (a, c) = (self.at([b[0], b[1]]), self.at([b[2], b[3]]));
        let clip = if clip != 0.0 && clip > b[1] { self.at([0.0, clip])[1].max(0.01) } else { 0.0 };
        self.p.push(Shape { ab: [a[0], a[1], c[0], c[1]], geo: [0.0, r * self.zoom, stroke * self.zoom, clip], col, alt: [alt[0], alt[1], 0.0, 0.0], mat });
    }
    pub fn fill(&mut self, b: [f32; 4], r: f32, col: Col) {
        self.block(b, r, 0.0, 0.0, col, [0.0; 4], [0.0; 2]);
    }
    pub fn real(&self) -> bool {
        self.look == Look::Real
    }
    /// Wnetrze urzadzenia.
    fn cavity(&mut self, b: [f32; 4], r: f32) {
        let mat = if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        self.block(b, r, 0.0, 0.0, self.hollow(), mat, [0.0; 2]);
    }
    /// Prostokat z materialem.
    pub fn slab(&mut self, b: [f32; 4], r: f32, col: Col, mat: [f32; 4]) {
        self.block(b, r, 0.0, 0.0, col, mat, [0.0; 2]);
    }
    /// Naczynie wypelnione policzona woda i para; bez symulacji nic nie rysuje.
    fn fluid(&mut self, id: u32, b: [f32; 4], r: f32) -> bool {
        let Some((mat, at)) = self.vat(id) else { return false };
        self.block(b, r, 0.0, 0.0, [1.0; 4], mat, at);
        true
    }
    /// Obraz naczynia: material i piksel, w ktorym sie zaczyna.
    fn vat(&self, id: u32) -> Option<([f32; 4], V2)> {
        let f = self.fluid?;
        let t = f.tanks.get(&(id, 0))?;
        Some(([FLUID, t.place[0] as f32, t.place[1] as f32, f.cell], self.at(t.at)))
    }
    /// Obraz rury od miejsca odleglego o `from` od jej poczatku (z kroccem).
    fn lane(&self, key: Key, from: impl Fn(&crate::flow::Lane) -> f32) -> Option<[f32; 4]> {
        let f = self.fluid?;
        let l = f.lanes.get(&key)?;
        Some([FLUID, l.strip.place[0] as f32 + from(l) / f.cell, l.strip.place[1] as f32, f.cell])
    }
    /// Lampy gasna, gdy fala zaleje generatory, a w czasie trzesienia ziemi mrugaja.
    pub fn lit(&self) -> f32 {
        match self.run {
            Some((p, m)) if p.dark && !(0.001..2.6).contains(&m.wave) => 0.0,
            Some((_, m)) if m.quake > 0.0 => if (m.quake * 19.0).sin() + (m.quake * 7.3).sin() > 0.4 { 0.25 } else { 1.0 },
            _ => 1.0,
        }
    }
    pub fn lamp(&mut self, b: [f32; 4], col: Col, k: f32) {
        let on = self.lit();
        let (k, col) = (k * on, blend(hex(0x2A2E32), col, 0.15 + 0.85 * on));
        self.slab(b, 0.0, col, [LAMP, k, 0.0, 0.0]);
    }
    /// Kolnierz w poprzek rury.
    fn flange(&mut self, at: V2, d: V2, w: f32) {
        self.bar([at[0] - d[0] * 2.5, at[1] - d[1] * 2.5], [at[0] + d[0] * 2.5, at[1] + d[1] * 2.5], w + 14.0, hex(0x9AA5B0), [STEEL, 0.0, 0.0, 0.0]);
    }
    /// Sciana: w edycji podwojna kreska, w pracy blacha albo beton.
    fn wall(&mut self, b: [f32; 4], r: f32, w: f32, stone: bool) {
        if self.look == Look::Edit {
            self.block(b, r, w, 0.0, hex(0x2A5DB4), [0.0; 4], [0.0; 2]);
            let s = 1.8 * self.ui / self.zoom;
            self.block(b, r, s, 0.0, LINE, [0.0; 4], [0.0; 2]);
            self.block([b[0] + w, b[1] + w, b[2] - w, b[3] - w], (r - w).max(0.0), s * 0.6, 0.0, LINE, [0.0; 4], [0.0; 2]);
        } else {
            let c = match (stone, self.look) {
                (true, Look::Real) => hex(0x9A9A94),
                (true, _) => hex(0x7587A8),
                _ => self.steel(),
            };
            // W kosmosie nic nie rdzewieje.
            self.block(b, r, w, 0.0, c, [if stone { STONE } else { STEEL }, 0.0, self.plan.space() as u8 as f32, 0.0], [0.0; 2]);
        }
    }
    pub fn bar(&mut self, a: V2, b: V2, w: f32, col: Col, mat: [f32; 4]) {
        let (p, q) = (self.at(a), self.at(b));
        self.p.push(Shape { ab: [p[0], p[1], q[0], q[1]], geo: [1.0, w * self.zoom, 0.0, 0.0], col, alt: [0.0; 4], mat });
    }
    pub fn thin(&mut self, a: V2, b: V2, col: Col) {
        let w = 1.6 * self.ui / self.zoom;
        self.bar(a, b, w, col, [0.0; 4]);
    }
    fn dashed(&mut self, a: V2, b: V2, col: Col) {
        let (p, q) = (self.at(a), self.at(b));
        self.p.dash(p, q, 1.4 * self.ui, 10.0 * self.ui, col);
    }
    pub fn glow(&mut self, c: V2, r: f32, col: Col) {
        let q = self.at(c);
        self.p.glow(q[0], q[1], r * self.zoom, col);
    }

    pub fn draw(&mut self) {
        // Jedyne miejsce, w ktorym wybiera sie tlo.
        if let Some(c) = Craft::of(self.plan) { self.space(c) } else {
            self.ground();
            self.hull();
            if self.real() { self.pillars() }
        }
        self.flood();
        self.parts();
        self.rescue();
    }

    /// Tsunami: walec wody przechodzi przez teren, stoi chwile i splywa, zostawiajac kaluze.
    fn flood(&mut self) {
        let Some((_, m)) = self.run.filter(|r| r.1.wave > 0.0) else { return };
        let t = m.wave;
        let e = self.plan.extent();
        let win = crate::real::Window::around(e);
        let (foot, head) = (e[3] + 20.0, front(&win, t));
        let stay = if t < 9.0 { 1.0 } else { 0.07 + 0.93 * (-(t - 9.0) / 4.0).exp() };
        let more = if self.real() { 0.0 } else { 700.0 };
        let step = 6.0 * win.unit;
        let mut x = win.from[0] - more;
        while x < win.from[0] + win.size()[0] + more {
            let d = x - head;
            if d > 0.0 {
                let s = (d / 170.0).min(1.0);
                let roll = 34.0 * (-((d - 130.0) / 80.0).powi(2)).exp();
                let chop = (x * 0.021 + t * 2.3).sin() * 4.0 + (x * 0.057 - t * 3.1).sin() * 2.5;
                let tall = (112.0 * s * s * (3.0 - 2.0 * s) + roll + chop * s) * stay;
                if tall > 1.0 {
                    let y = foot - tall;
                    if self.real() {
                        // Piana bieleje na czole fali.
                        let foam = (-(d - 60.0).max(0.0) / 160.0).exp();
                        self.block([x, y, x + step, foot], 0.0, 0.0, 0.0, [1.0; 4], [FLOOD, foam, 0.0, 0.0], [self.at([0.0, y])[1], self.at([0.0, foot])[1]]);
                    } else {
                        self.fill([x, y, x + step, foot], 0.0, alpha(hex(0x2F6FC0), 0.75));
                        self.fill([x, y, x + step, y + 4.0], 0.0, hex(0x9CCBFF));
                    }
                }
            }
            x += step;
        }
    }

    /// Woz strazacki z wezem do zbiornika wtrysku i komin upustu na obudowie.
    fn rescue(&mut self) {
        let Some((p, m)) = self.run else { return };
        let foot = self.plan.floor();
        let (iron, dull) = ([STEEL, 1.0, 0.0, 0.0], if self.real() { BEHIND } else { [0.0; 4] });
        let iron = if self.real() { iron } else { [0.0; 4] };
        if let Some(b) = self.plan.first(Containment).filter(|_| p.lost).map(|i| i.bounds()) {
            let x = b[0] + 0.8 * (b[2] - b[0]);
            self.slab([x - 7.0, b[1] - 52.0, x + 7.0, b[1] + 2.0], 0.0, hex(0x8C98A5), iron);
            self.slab([x - 10.0, b[1] - 56.0, x + 10.0, b[1] - 50.0], 0.0, hex(0xB04A3A), dull);
        }
        if m.truck < 0.02 { return }
        let Some(b) = self.plan.first(Injection).map(|i| i.bounds()) else { return };
        // Staje pod zbiornikiem wtrysku.
        let x = (b[0] + b[2]) / 2.0 - 620.0 * (1.0 - m.truck);
        let y = foot - 9.0;
        let red = hex(0xC8322B);
        if m.truck > 0.97 {
            let (hose, side) = (hex(0xD9C48A), b[0] - 12.0);
            self.bar([x - 40.0, y - 22.0], [side, y - 22.0], 4.0, hose, [0.0; 4]);
            self.bar([side, y - 20.0], [side, b[3] - 18.0], 4.0, hose, [0.0; 4]);
            self.bar([side - 2.0, b[3] - 18.0], [b[0] + 4.0, b[3] - 18.0], 4.0, hose, [0.0; 4]);
        }
        self.slab([x - 44.0, y - 42.0, x + 14.0, y - 4.0], 3.0, red, [0.0; 4]);
        self.slab([x + 16.0, y - 36.0, x + 40.0, y - 4.0], 4.0, red, [0.0; 4]);
        self.slab([x + 25.0, y - 32.0, x + 38.0, y - 20.0], 2.0, hex(0xA9D4E8), [0.0; 4]);
        self.slab([x - 44.0, y - 16.0, x + 40.0, y - 12.0], 0.0, hex(0xF2EEDD), [0.0; 4]);
        // Drabina na dachu.
        self.bar([x - 46.0, y - 48.0], [x + 26.0, y - 48.0], 2.0, hex(0xB9C4CE), [0.0; 4]);
        for k in 0..9 { let r = x - 42.0 + 8.0 * k as f32; self.bar([r, y - 48.0], [r, y - 43.0], 1.6, hex(0xB9C4CE), [0.0; 4]) }
        for w in [x - 28.0, x + 26.0] {
            self.slab([w - 9.0, y - 9.0, w + 9.0, y + 9.0], 9.0, hex(0x17191C), [0.0; 4]);
            self.slab([w - 4.0, y - 4.0, w + 4.0, y + 4.0], 4.0, hex(0x8C98A5), [0.0; 4]);
        }
        let on = (self.time * 2.2).fract() < 0.5;
        let blue = [x + 22.0, y - 41.0, x + 30.0, y - 36.0];
        if self.real() { self.slab(blue, 0.0, hex(0x3A7BFF), [LAMP, if on { 7.0 } else { 0.3 }, 0.0, 0.0]) } else { self.slab(blue, 0.0, if on { hex(0x8FC0FF) } else { hex(0x2A4FA0) }, [0.0; 4]) }
    }

    /// Same elementy i rury z podpisami, bez tla: podglad i miniatury.
    pub fn draw_items(&mut self) {
        self.parts();
        if self.plan.hull.is_none() { self.labels([f32::MIN, f32::MIN, f32::MAX, f32::MAX]) }
    }

    fn parts(&mut self) {
        let items: Vec<Item> = self.plan.items.clone();
        for i in items.iter().filter(|i| i.kind == Containment) {
            self.containment(i);
        }
        self.necks();
        for i in items.iter().filter(|i| !i.kind.inline() && !matches!(i.kind, Containment | Core | Lid)) {
            match i.kind {
                Vessel => self.vessel(i),
                Boiler => self.boiler(i),
                Pressurizer => self.pressurizer(i),
                Pool => self.pool(i),
                Wall => self.plank(i.bounds()),
                Turbine => self.turbine(i),
                Generator => self.generator(i),
                Condenser | Exchanger => self.condenser(i),
                Tower => self.tower(i),
                Sea => self.intake(i),
                Diesel => self.diesel(i),
                Battery => self.battery(i),
                Filter => self.filter(i),
                Tank => self.hydrogen(i),
                Shield => self.shield(i),
                Reflector => self.reflector(i),
                Nozzle => self.nozzle(i),
                Turbopump => self.turbopump(i),
                _ => self.tank(i),
            }
        }
        for i in items.iter().filter(|i| i.kind == Core) {
            if self.plan.space() { self.rods(i) } else { self.core(i) }
        }
        // Sciana zbiornika na wierzchu: prety przechodza przez nia, a nie nad nia.
        for i in items.iter().filter(|i| i.kind == Vessel) {
            self.vessel_wall(i);
        }
        self.corium();
        for i in items.iter().filter(|i| i.kind == Lid) {
            self.lid(i);
        }
        let mut pipes: Vec<_> = self.plan.pipes.iter().map(|p| (p.id, self.plan.path(p), self.check.role(p.id))).collect();
        pipes.sort_by(|a, b| pipe_width(b.2 .0).total_cmp(&pipe_width(a.2 .0)));
        for (id, pts, (role, fwd)) in pipes {
            self.pipe(id, &pts, role, fwd);
        }
        for i in items.iter().filter(|i| i.kind.inline()) {
            self.gear(i, None);
        }
        if self.real() { self.gash() }
    }

    /// Przylacze lezy na boku prostokata, a sciana zbiornika jest zaokraglona. Krociec dochodzi do niej pod spodem; woda i para
    /// w nim sa dalszym ciagiem rury (`port`).
    fn necks(&mut self) {
        let plan = self.plan;
        for p in &plan.pipes {
            for e in [p.from, p.to] {
                let Some(i) = plan.item(e.0) else { continue };
                let q = i.socket(e.1);
                let w = pipe_width(self.check.role(p.id).0);
                let d = gap(plan, i, &q, w + 6.0);
                if d < 1.0 { continue }
                let pts = [[q.at[0] + q.dir[0] * 2.0, q.at[1] + q.dir[1] * 2.0], [q.at[0] - q.dir[0] * (d + 4.0), q.at[1] - q.dir[1] * (d + 4.0)]];
                let first = self.p.shapes.len();
                self.tube(&pts, w, [0.0; 4], 1.0);
                if self.real() { self.aside(first); continue }
                // Na schemacie do przylaczy z wezownica nie ma otworu, wiec rura jest pelna az do niej.
                let start = (e == p.from) == self.check.role(p.id).1;
                if let Some(mat) = self.lane((p.id, 2), |l| if start { (l.head - d - 4.0).max(0.0) } else { l.head + l.len }) {
                    self.contents(&if start { [pts[1], q.at] } else { [q.at, pts[1]] }, w, mat, 1.0);
                }
            }
        }
    }

    /// Otwor w scianie naczynia na koncu rury: siega dokladnie do jej wewnetrznej strony, takze zaokraglonej, a w nim jest
    /// dalszy ciag tego, co w rurze. `start`: naczynie lezy na poczatku biegu.
    fn port(&mut self, id: u32, m: Mouth, start: bool, w: f32, mat: [f32; 4], fade: f32) {
        if self.look == Look::Edit { return }
        let deep = m.deep(0.0);
        let inner = [m.at[0] + m.dir[0] * deep, m.at[1] + m.dir[1] * deep];
        let (a, b) = if start { (inner, m.at) } else { (m.at, inner) };
        let (p, q) = (self.at(a), self.at(b));
        let own = self.lane((id, 2), |_| 0.0);
        let from = self.fluid.and_then(|f| f.lanes.get(&(id, 2))).map_or(0.0, |l| if start { l.head - deep } else { l.head + l.len });
        // Material bez obrazu z `fluid` ma jedna barwe: te, ktora jest na tym koncu rury.
        let mat = own.unwrap_or(if mat[0] == GRADIENT { let t = mat[if start { 1 } else { 2 }]; [GRADIENT, t, t, mat[3]] } else { mat });
        let void = if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        let rim = if self.real() { [STEEL, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        for (wide, col, mat) in [(w + 4.0, self.steel(), rim), (w, self.hollow(), void), (w, [1.0, 1.0, 1.0, fade], mat)] {
            if mat[0] == 0.0 && col[0] == 1.0 { continue }
            let z = self.zoom;
            self.p.push(Shape { ab: [p[0], p[1], q[0], q[1]], geo: [10.0, wide * z, m.from * z, m.side * z], col, alt: [from, m.r * z, 0.0, if start { 2.0 } else { 1.0 }], mat });
        }
    }

    /// Rozdarta scianka rury: poszarpane brzegi odgiete na zewnatrz.
    fn gash(&mut self) {
        let Some((at, d, role)) = self.run.and_then(|r| r.1.hole) else { return };
        let (w, n) = (pipe_width(role) / 2.0, [-d[1], d[0]]);
        let pt = |a: f32, b: f32| [at[0] + n[0] * a + d[0] * b, at[1] + n[1] * a + d[1] * b];
        self.bar(pt(0.0, w - 3.0), pt(0.0, w + 6.0), 15.0, self.hollow(), [HOLLOW, 0.0, 0.0, 0.0]);
        for s in [-1.0, 1.0] {
            self.bar(pt(s * 7.0, w - 1.0), pt(s * 13.0, w + 9.0), 3.0, hex(0xB9C4CE), BEHIND);
            self.bar(pt(s * 10.0, w), pt(s * 18.0, w + 5.0), 2.5, hex(0x9AA5B0), BEHIND);
        }
    }

    /// Podpisy elementow. Rysuje je aplikacja na koncu, gdy wiadomo juz, gdzie leza plakietki z liczbami.
    /// Podpis stoi na zwyklym miejscu, a gdy tam cos juz jest, szuka wolnego przy swoim elemencie. Bez wolnego miejsca znika.
    /// `field` to widoczna czesc rysunku.
    pub fn labels(&mut self, field: [f32; 4]) {
        self.p.names.clear();
        let busy = std::mem::take(&mut self.p.busy);
        let px = 17.0 * self.ui;
        if px < 11.0 {
            return;
        }
        // Naped nie ma innego miejsca na podpis, wiec wybiera pierwszy.
        let mut list = self.drive_labels();
        list.extend(self.plan.items.iter().filter_map(|i| self.label(i)));
        let gap = 3.0 * self.ui;
        let wide: Vec<f32> = list.iter().map(|l| self.p.width(l.text, px, Weight::Medium)).collect();
        // Od gory liter do dolu ogonkow.
        let room = |at: V2, w: f32| [at[0], at[1] - 0.8 * px, at[0] + w, at[1] + 0.25 * px];
        let near = |a: [f32; 4], b: [f32; 4]| a[0] < b[2] + gap && b[0] < a[2] + gap && a[1] < b[3] && b[1] < a[3];
        let grown = |b: [f32; 4]| [b[0] - gap, b[1], b[2] + gap, b[3]];
        // Jaka czesc podpisu `a` lezy na `b`.
        let over = |a: [f32; 4], b: [f32; 4]| (a[2].min(b[2]) - a[0].max(b[0])).max(0.0) * (a[3].min(b[3]) - a[1].max(b[1])).max(0.0) / ((a[2] - a[0]) * (a[3] - a[1]));
        let usual: Vec<_> = (0..list.len()).map(|n| room(list[n].at, wide[n])).collect();
        // Najpierw te, ktorym nic nie przeszkadza: zostaja tam, gdzie zawsze.
        // Plakietka moze najwyzej musnac brzeg podpisu.
        let hides = |a: [f32; 4], b: [f32; 4]| Some(over(a, grown(b))).filter(|v| *v > 0.03);
        // Na rurze i na poszyciu okretu podpis jest nieczytelny. Rury leza osobno, wiec ich czesci sie dodaja.
        let mut tubes = self.tubes();
        if let Some(h) = self.plan.hull { tubes.extend([h[1] - PLATE, h[3]].map(|y| self.frame([h[0] - 9000.0, y, h[2] + 9000.0, y + PLATE]))) }
        let piped = |a: [f32; 4]| tubes.iter().map(|b| over(a, *b)).sum::<f32>();
        let calm = |n: usize| piped(usual[n]) < 0.08 && !busy.iter().any(|b| hides(usual[n], *b).is_some()) && !(0..usual.len()).any(|m| m != n && near(usual[n], usual[m]));
        let mut order: Vec<usize> = (0..list.len()).collect();
        order.sort_by_key(|&n| !calm(n));
        let mut bodies: Vec<[f32; 4]> = self.plan.items.iter().filter(|i| !matches!(i.kind, Containment | Wall)).map(|i| self.frame(i.bounds())).collect();
        // Pod turbina napedowa stoi jej skraplacz.
        bodies.extend(self.plan.drive().map(|b| self.frame([b[0], b[1], b[2], b[3] + 1.7 * (b[3] - b[1])])));
        for n in order {
            let (l, w) = (&list[n], wide[n]);
            let b = l.body;
            let (above, below) = (b[1] - 9.0 * self.ui, b[3] + 1.1 * px);
            // Najpierw male przesuniecia, potem inne strony elementu.
            let mut spots: Vec<V2> = [0.0, 0.6, 1.1, 1.6].iter().map(|k| [l.at[0], l.at[1] - k * px]).collect();
            spots.extend([b[0] - w - 8.0 * self.ui, b[2] + 8.0 * self.ui].map(|x| [x, b[1] + 1.1 * px]));
            for y in [above, below, above - 1.1 * px, below + 1.1 * px, above - 2.2 * px] {
                spots.extend([b[0], b[2] - w, (b[0] + b[2] - w) / 2.0].map(|x| [x, y]));
            }
            spots.extend([b[2] + 8.0 * self.ui, b[0] - w - 8.0 * self.ui].map(|x| [x, (b[1] + b[3]) / 2.0 + 0.3 * px]));
            // Element jest na ekranie, wiec jego przesuniety podpis tez ma sie na nim zmiescic.
            let c = [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
            if c[0] > field[0] && c[0] < field[2] && c[1] > field[1] && c[1] < field[3] {
                for q in &mut spots[1..] { q[0] = q[0].min(field[2] - w - gap).max(field[0] + gap) }
                spots.retain(|q| q[1] - px > field[1] && q[1] + 0.3 * px < field[3]);
            }
            let cost = |(k, &at): (usize, &V2)| {
                let r = room(at, w);
                if self.p.names.iter().any(|q| near(r, q.0)) { return None }
                let badge = busy.iter().filter_map(|b| hides(r, *b)).map(|v| 1.0 + 3.0 * v).sum::<f32>();
                let part = 3.0 * piped(r) + if at == l.at { 0.0 } else { bodies.iter().map(|b| over(r, *b)).sum::<f32>() + 0.05 * k as f32 };
                Some((badge + part, at))
            };
            let Some((_, at)) = spots.iter().enumerate().filter_map(cost).min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
            self.p.names.push((room(at, w), l.text));
            self.p.text(at[0], at[1], l.text, px, Weight::Medium, l.col);
        }
    }
    /// Odcinki rur na ekranie, razem z ta do turbiny napedowej.
    fn tubes(&self) -> Vec<[f32; 4]> {
        let mut all: Vec<(Vec<V2>, f32)> = self.plan.pipes.iter().map(|p| (self.plan.path(p), pipe_width(self.check.role(p.id).0))).collect();
        if let Some(q) = drive(self.plan).and_then(|mut d| d.pipes.pop()) { all.push((q.pts, q.w)) }
        let sides = |s: &[V2], w: f32| self.frame([s[0][0].min(s[1][0]) - w / 2.0, s[0][1].min(s[1][1]) - w / 2.0, s[0][0].max(s[1][0]) + w / 2.0, s[0][1].max(s[1][1]) + w / 2.0]);
        all.iter().flat_map(|(q, w)| q.windows(2).map(move |s| sides(s, *w))).collect()
    }
    /// Prostokat rysunku na ekranie.
    fn frame(&self, b: [f32; 4]) -> [f32; 4] {
        let (p, q) = (self.at([b[0], b[1]]), self.at([b[2], b[3]]));
        [p[0], p[1], q[0], q[1]]
    }

    /// Slupy pod tym, co inaczej wisialoby w powietrzu.
    fn pillars(&mut self) {
        let ground = self.plan.floor();
        let items = self.plan.items.clone();
        let house = items.iter().find(|i| i.kind == Containment);
        for i in &items {
            let b = i.bounds();
            let inside = house.filter(|h| h.id != i.id && h.holds(i.center()));
            let foot = inside.map_or(ground, |h| h.bounds()[3] - 14.0);
            let (wide, deck) = match i.kind {
                Core | Lid | Pump | Valve | Relief | Sea => continue,
                Containment | Tower | Pool => (34.0, false),
                Turbine | Generator | Diesel | Battery => (18.0, true),
                _ => (20.0, false),
            };
            if foot - b[3] < 2.0 { continue }
            let w = i.size[0];
            let (l, r) = if deck { (b[0] + 4.0, b[2] - 4.0 - wide) } else { (b[0] + w * 0.12, b[2] - w * 0.12 - wide) };
            // Zaokraglone dno: slup siega w gore az pod sciane.
            let up = if matches!(i.kind, Vessel | Boiler | Pressurizer) { w * 0.34 } else { 6.0 };
            for x in [l, r] {
                self.slab([x, b[3] - up, x + wide, foot], 0.0, hex(0x77756E), PILLAR);
            }
            if deck {
                self.slab([b[0] - 6.0, b[3], b[2] + 6.0, b[3] + 12.0], 0.0, hex(0x8A887F), PILLAR);
            }
        }
    }

    fn ground(&mut self) {
        if self.plan.hull.is_some() { return }
        let e = self.plan.extent();
        let y = e[3] + 20.0;
        match self.look {
            Look::Edit => self.thin([e[0] - 60.0, y], [e[2] + 60.0, y], alpha(LINE, 0.5)),
            Look::Blocks => self.thin([e[0] - 60.0, y], [e[2] + 60.0, y], hex(0x3A4C70)),
            Look::Real => {
                // Hala maszyn za turbina. Niebo i ziemie rysuje karta.
                let hall: Vec<&Item> = self.plan.items.iter().filter(|i| matches!(i.kind, Turbine | Generator | Condenser | Exchanger)).collect();
                if !hall.is_empty() {
                    let b = hall.iter().fold([f32::MAX, f32::MAX, f32::MIN], |b, i| [b[0].min(i.at[0]), b[1].min(i.at[1]), b[2].max(i.at[0] + i.size[0])]);
                    let (x0, x1, y0) = (b[0] - 40.0, b[2] + 30.0, b[1] - 60.0);
                    self.slab([x0, y0, x1, y], 0.0, [1.0; 4], [HALL, 1.0 - self.lit(), 0.0, 0.0]);
                    let n = ((x1 - x0) / 90.0).max(2.0) as usize;
                    for k in 0..n {
                        let x = x0 + (k as f32 + 0.5) * (x1 - x0) / n as f32;
                        self.slab([x - 1.0, y0, x + 1.0, y0 + 10.0], 0.0, hex(0x4A5663), BEHIND);
                        self.lamp([x - 15.0, y0 + 10.0, x + 15.0, y0 + 14.0], hex(0xFFE6B4), 4.5);
                    }
                    self.block([x0 - 8.0, y0 - 10.0, x1 + 8.0, y0], 0.0, 0.0, 0.0, hex(0x5C6670), [STEEL, 0.0, 0.0, 0.0], [0.0; 2]);
                }
            }
        }
    }

    /// Bryla kadluba: dziob to pol elipsy dlugosci `nose`, rufa zweza sie na dlugosci `tail` do polowy wysokosci `end`.
    /// `top` zostawia tylko gorna polowe.
    #[allow(clippy::too_many_arguments)]
    fn body(&mut self, b: [f32; 4], nose: f32, tail: f32, end: f32, top: bool, stroke: f32, col: Col, mat: [f32; 4]) {
        let (z, a, c) = (self.zoom, self.at([b[0], b[1]]), self.at([b[2], b[3]]));
        self.p.push(Shape { ab: [a[0], a[1], c[0], c[1]], geo: [9.0, nose * z, stroke * z, tail * z], col, alt: [end * z, top as u8 as f32, 0.0, 0.0], mat });
    }
    /// Czesc poszycia: w edycji z kreska, w widoku realistycznym malowana blacha.
    pub fn plate(&mut self, b: [f32; 4], r: f32, col: Col) {
        let mat = if self.real() { PAINTED } else { [0.0; 4] };
        self.slab(b, r, col, mat);
        if self.look == Look::Edit { self.block(b, r, 1.6 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]) }
    }
    /// Trojkatna czesc poszycia, bez kreski.
    pub fn wedge(&mut self, a: V2, b: V2, c: V2, col: Col) {
        let (p, q, r) = (self.at(a), self.at(b), self.at(c));
        let mat = if self.real() { PAINTED } else { [0.0; 4] };
        self.p.push(Shape { ab: [p[0], p[1], q[0], q[1]], geo: [3.0, 0.0, 0.0, 0.0], col, alt: [r[0], r[1], 0.0, 0.0], mat });
        if self.look == Look::Edit { for (a, b) in [(a, b), (b, c), (c, a)] { self.thin(a, b, LINE) } }
    }

    /// Okret z rakietami balistycznymi w przekroju. Od dziobu: sonar i torpedy, centrum dowodzenia pod kioskiem, wyrzutnie rakiet,
    /// a za nimi miedzy dwiema grodziami elektrownia. Dalej glowna turbina, przekladnia, silnik awaryjny, stery i sruba.
    pub fn hull(&mut self) {
        let Some(h) = self.plan.hull else { return };
        let (real, edit) = (self.real(), self.look == Look::Edit);
        // Wymiary na 720 jednostek wysokosci: `f` w strone dziobu od przedniej grodzi, `a` w strone rufy od tylnej, `y` w dol od stropu.
        let k = (h[3] - h[1]) / 720.0;
        let (f, a, y) = (|d: f32| h[0] - d * k, |d: f32| h[2] + d * k, |d: f32| h[1] + d * k);
        let mid = y(360.0);
        let skin = if edit { hex(0x2A5DB4) } else if real { hex(0x5E6E79) } else { hex(0x4E6289) };
        let dark = if edit { hex(0x23509E) } else if real { hex(0x46545F) } else { hex(0x3A4C70) };

        // --- na zewnatrz: maszty, kiosk ze sterami glebokosci, garb nad rakietami, stery krzyzowe, wal i sruba ---
        for (d, up, w) in [(3315.0, 395.0, 10.0), (3365.0, 430.0, 14.0), (3420.0, 372.0, 22.0), (3495.0, 410.0, 12.0)] {
            self.plate([f(d), y(-up), f(d) + w * k, y(-250.0)], 4.0 * k, dark);
        }
        self.wedge([f(3660.0), y(-14.0)], [f(3570.0), y(-290.0)], [f(3570.0), y(-14.0)], skin);
        self.plate([f(3585.0), y(-300.0), f(3210.0), y(40.0)], 22.0 * k, skin);
        self.plate([f(3550.0), y(-204.0), f(3330.0), y(-170.0)], 17.0 * k, dark);
        let hump = [f(3400.0), y(-HUMP), h[0] + 520.0 * k, y(720.0 + HUMP)];
        let casing = if real { PAINTED } else { [0.0; 4] };
        self.body(hump, 260.0 * k, 520.0 * k, 370.0 * k, true, 0.0, skin, casing);
        if edit { self.body(hump, 260.0 * k, 520.0 * k, 370.0 * k, true, 1.6 * self.ui / self.zoom, LINE, [0.0; 4]) }
        for s in [-1.0, 1.0] {
            // Statecznik z ruchoma czescia z tylu.
            let v = |d: f32| mid + s * d * k;
            self.wedge([a(2230.0), v(60.0)], [a(2415.0), v(400.0)], [a(2415.0), v(60.0)], skin);
            self.plate([a(2415.0), v(60.0).min(v(400.0)), a(2490.0), v(60.0).max(v(400.0))], 6.0 * k, skin);
            self.plate([a(2496.0), v(55.0).min(v(392.0)), a(2600.0), v(55.0).max(v(392.0))], 14.0 * k, dark);
        }
        let turn = self.run.map_or(0.5, |r| r.1.screw);
        let bronze = if edit { hex(0x2A5DB4) } else { hex(0xB98540) };
        let tip = a(2790.0);
        for n in 0..7 {
            // Lopaty widac z boku: przy obrocie raz sa dlugie, raz krotkie.
            let t = turn + n as f32 * std::f32::consts::TAU / 7.0;
            let (long, wide) = (215.0 * k * t.cos(), (14.0 + 34.0 * t.sin().abs()) * k);
            if long.abs() < 30.0 * k { continue }
            let shade = if edit { bronze } else { blend(bronze, hex(0x4A3216), 0.45 * (0.5 - 0.5 * t.sin())) };
            // Lopata odgina sie do tylu jak szabla.
            for (from, to, lean) in [(0.0, 0.45, 0.0), (0.35, 0.8, 9.0), (0.7, 1.0, 24.0)] {
                let x = tip + lean * k;
                self.plate([x - wide / 2.0, mid + (long * from).min(long * to), x + wide / 2.0, mid + (long * from).max(long * to)], wide * 0.45, shade);
            }
        }

        // --- kadlub i wnetrze ---
        let out = [f(6000.0), h[1] - PLATE, a(2755.0), h[3] + PLATE];
        let (nose, tail, end) = (1000.0 * k, 1850.0 * k, 42.0 * k);
        if edit { self.body(out, nose, tail, end, false, 0.0, FIELD, [0.0; 4]) } else if real { self.body(out, nose, tail, end, false, 0.0, [1.0; 4], [HALL, 1.0 - self.lit(), 0.0, 0.0]) } else { self.body(out, nose, tail, end, false, 0.0, hex(0x101D38), [0.0; 4]) }
        let dull = if real { [STEEL, 1.0, 1.0, 0.0] } else { [0.0; 4] };
        let (deck, gear) = if edit { (alpha(LINE, 0.45), hex(0x23509E)) } else if real { (hex(0x55626D), hex(0x5F7264)) } else { (hex(0x33466B), hex(0x44587F)) };
        let pale = if edit { hex(0x3A6CC4) } else if real { hex(0xB9C0BE) } else { hex(0x8FA3C4) };
        // Sonar w dziobie i torpedy ze stojakami; wyrzutnie torped wychodza przez poszycie za sonarem.
        self.slab([f(5965.0), mid - 165.0 * k, f(5635.0), mid + 165.0 * k], 165.0 * k, gear, dull);
        if edit { self.block([f(5965.0), mid - 165.0 * k, f(5635.0), mid + 165.0 * k], 165.0 * k, 1.6 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]) } else { self.slab([f(5945.0), mid - 145.0 * k, f(5655.0), mid + 145.0 * k], 145.0 * k, deck, dull) }
        self.slab([f(5595.0), y(90.0), f(5583.0), y(630.0)], 0.0, deck, dull);
        for n in 0..3 {
            let v = 385.0 + 78.0 * n as f32;
            self.slab([f(5550.0), y(v + 46.0), f(4560.0), y(v + 52.0)], 0.0, deck, dull);
            self.slab([f(5585.0), y(v - 2.0), f(5500.0), y(v + 44.0)], 4.0 * k, gear, dull);
            for d in [5480.0, 5030.0] {
                self.slab([f(d), y(v), f(d - 360.0), y(v + 42.0)], 21.0 * k, if edit { gear } else { hex(0x5E8068) }, dull);
                self.slab([f(d), y(v), f(d - 50.0), y(v + 42.0)], 21.0 * k, if edit { deck } else { hex(0xA9502F) }, dull);
            }
        }
        // Centrum dowodzenia pod kioskiem, nizej kabiny i zapasy.
        for v in [190.0, 350.0, 530.0] { self.slab([f(if v == 350.0 { 5585.0 } else { 4488.0 }), y(v), f(2790.0), y(v + 10.0)], 0.0, deck, dull) }
        for (d, up) in [(3365.0, 14.0), (3420.0, 22.0)] { self.slab([f(d), y(-20.0), f(d) + up * k, y(150.0)], 3.0 * k, pale, dull) }
        for n in 0..9 {
            let x = f(4420.0 - 180.0 * n as f32);
            self.slab([x, y(120.0), x + 100.0 * k, y(190.0)], 6.0 * k, gear, dull);
            let on = [x + 10.0 * k, y(128.0), x + 90.0 * k, y(156.0)];
            if edit { self.fill(on, 3.0 * k, deck) } else if real { self.lamp(on, hex(0x3FCB9C), 0.9) } else { self.fill(on, 3.0 * k, hex(0x5FD0A0)) }
            for v in [246.0, 300.0] { self.slab([x, y(v), x + 130.0 * k, y(v + 16.0)], 4.0 * k, pale, dull) }
            self.slab([x, y(430.0), x + 110.0 * k, y(530.0)], 8.0 * k, gear, dull);
        }
        self.propulsion(h, k, gear, dull);
        for x in [f(4500.0), f(2790.0), h[0] - 12.0, h[2], a(1180.0), a(1560.0)] {
            // Na rufie kadlub juz sie zweza.
            let less = if x > h[2] + 1.0 { 0.000135 * ((x - h[2]) / k - 860.0).powi(2) * k } else { 0.0 };
            self.slab([x, h[1] + less, x + 12.0, h[3] - less], 0.0, if edit { alpha(LINE, 0.8) } else { deck }, dull);
        }
        if real {
            let warm = hex(0xFFE6B4);
            let n = ((h[2] - h[0]) / 200.0).max(2.0) as usize;
            for q in 0..n {
                let x = h[0] + (q as f32 + 0.5) * (h[2] - h[0]) / n as f32;
                self.lamp([x - 16.0, h[1] + 4.0, x + 16.0, h[1] + 8.0], warm, 4.0);
            }
            for n in 0..18 {
                // Pietra centrum dowodzenia, a dalej dziob.
                let d = 4330.0 - 290.0 * (n % 6) as f32;
                self.lamp([f(d), y([4.0, 204.0, 364.0][n / 6]), f(d) + 34.0 * k, y([9.0, 209.0, 369.0][n / 6])], warm, 3.0);
            }
            for (x, v) in [(5350.0, 110.0), (5050.0, 80.0), (4750.0, 60.0), (5300.0, 364.0), (4900.0, 364.0), (4200.0, 544.0), (3700.0, 544.0), (3200.0, 544.0)] {
                self.lamp([f(x), y(v), f(x) + 34.0 * k, y(v + 5.0)], warm, 3.0);
            }
            for (x, v) in [(170.0, 36.0), (400.0, 36.0), (620.0, 60.0), (900.0, 16.0), (1110.0, 60.0), (1450.0, 130.0), (1750.0, 190.0)] { self.lamp([a(x), y(v), a(x) + 30.0 * k, y(v + 5.0)], hex(0xFF9A6A), 3.0) }
        }
        if edit {
            let s = 1.8 * self.ui / self.zoom;
            self.body(out, nose, tail, end, false, PLATE, hex(0x2A5DB4), [0.0; 4]);
            self.body(out, nose, tail, end, false, s, LINE, [0.0; 4]);
            self.body([out[0] + PLATE, h[1], out[2] - PLATE, h[3]], nose - PLATE, tail - PLATE, end - PLATE, false, s * 0.6, LINE, [0.0; 4]);
        } else {
            self.body(out, nose, tail, end, false, PLATE, self.steel(), if real { [STEEL, 0.0, 0.3, 0.0] } else { [0.0; 4] });
        }
        // Piasta stoi juz za rufa.
        self.plate([tip - 45.0 * k, mid - 44.0 * k, tip + 50.0 * k, mid + 44.0 * k], 40.0 * k, bronze);
        self.missiles(h, k);
        // Co nie miesci sie miedzy grodziami, dostaje czerwona ramke.
        if edit {
            for b in self.plan.items.iter().filter(|i| self.plan.sticks(i)).map(|i| i.bounds()).collect::<Vec<_>>() {
                let w = 4.0 * self.ui / self.zoom;
                self.block([b[0] - w, b[1] - w, b[2] + w, b[3] + w], 6.0, w, 0.0, hex(0xFF5A4F), [0.0; 4], [0.0; 2]);
            }
        }
    }

    /// Dwanascie pionowych wyrzutni w jednym rzedzie; drugi rzad stoi za nimi. Rura idzie od dna przez kadlub az do pokrywy na garbie.
    fn missiles(&mut self, h: [f32; 4], k: f32) {
        let (real, edit) = (self.real(), self.look == Look::Edit);
        let y = |d: f32| h[1] + d * k;
        let dull = if real { BEHIND } else { [0.0; 4] };
        let tube = if edit { LINE } else if real { hex(0x7C8892) } else { hex(0x6F84AA) };
        let (shell, band) = if edit { (hex(0x3A6CC4), hex(0x1D4C9E)) } else if real { (hex(0xC9CCC4), hex(0x3B434A)) } else { (hex(0xC4D0E4), hex(0x4E6289)) };
        let line = if edit { 1.6 * self.ui / self.zoom } else { 0.0 };
        for n in 0..12 {
            let c = h[0] - (130.0 + 230.0 * n as f32) * k;
            let b = [c - 74.0 * k, y(20.0 - HUMP), c + 74.0 * k, y(690.0)];
            self.cavity(b, 8.0 * k);
            // Rakieta: ostrolukowy czub, trzy stopnie i dysza.
            self.slab([c - 26.0 * k, y(640.0), c + 26.0 * k, y(678.0)], 6.0 * k, band, dull);
            let (a, q) = (self.at([c - 56.0 * k, y(34.0 - HUMP)]), self.at([c + 56.0 * k, y(650.0)]));
            self.p.push(Shape { ab: [a[0], a[1], q[0], q[1]], geo: [0.0, 52.0 * k * self.zoom, 0.0, 0.0], col: shell, alt: [0.0; 4], mat: if real { [STEEL, 1.0, 1.0, 0.0] } else { [0.0; 4] } });
            for v in [120.0, 300.0, 330.0, 570.0] { self.slab([c - 56.0 * k, y(v), c + 56.0 * k, y(v + 7.0)], 0.0, band, dull) }
            self.block(b, 8.0 * k, if edit { line } else { 9.0 * k }, 0.0, tube, if real { [STEEL, 0.0, 1.0, 0.0] } else { [0.0; 4] }, [0.0; 2]);
            // Pokrywa na grzbiecie.
            self.plate([c - 84.0 * k, y(-HUMP - 16.0), c + 84.0 * k, y(-HUMP + 12.0)], 9.0 * k, if edit { hex(0x2A5DB4) } else if real { hex(0x3D4A54) } else { hex(0x8FA3C4) });
        }
        if real {
            // Lampy miedzy rurami.
            for n in 0..12 {
                let x = h[0] - (245.0 + 230.0 * n as f32) * k;
                self.lamp([x - 5.0 * k, y(60.0), x + 5.0 * k, y(110.0)], hex(0xFFD9A0), 3.0);
            }
        }
    }

    /// Naped: para z wytwornicy kreci glowna turbina, a przekladnia zwalnia obroty dla sruby.
    /// Ta sama para napedza mniejsza turbine generatora, ktora stoi w silowni.
    fn propulsion(&mut self, h: [f32; 4], k: f32, gear: Col, dull: [f32; 4]) {
        let edit = self.look == Look::Edit;
        let (a, y) = (|d: f32| h[2] + d * k, |d: f32| h[1] + d * k);
        let mid = y(360.0);
        let shine = if edit { LINE } else { hex(0x8C98A5) };
        let slow = self.run.map_or(0.5, |r| r.1.screw);
        // Waly: szybki od turbiny i wolny do sruby.
        self.slab([a(490.0), y(142.0), a(850.0), y(158.0)], 0.0, shine, dull);
        self.slab([a(960.0), mid - 15.0 * k, a(2765.0), mid + 15.0 * k], 0.0, shine, dull);
        for x in [1090.0, 1620.0, 1960.0] { self.slab([a(x), mid - 34.0 * k, a(x + 60.0), mid + 34.0 * k], 6.0 * k, gear, dull) }
        // Przekladnia z boku: male kolo na szybkim wale i wielkie na wale sruby.
        self.plate([a(760.0), y(62.0), a(1050.0), y(552.0)], 26.0 * k, gear);
        self.cavity([a(782.0), y(84.0), a(1028.0), y(530.0)], 14.0 * k);
        for (r, c, turn) in [(55.0, 150.0, -slow * 2.8), (152.0, 360.0, slow)] {
            let (u, v) = (y(c - r), y(c + r));
            self.slab([a(800.0), y(c) - 13.0 * k, a(1010.0), y(c) + 13.0 * k], 0.0, shine, dull);
            self.slab([a(840.0), u, a(970.0), v], 5.0 * k, if edit { gear } else { hex(0x6E7B86) }, dull);
            // Zeby widziane z boku: im blizej brzegu kola, tym ciasniej.
            let teeth = if r > 100.0 { 36 } else { 14 };
            for n in 0..teeth {
                let t = (turn + n as f32 * std::f32::consts::TAU / teeth as f32).rem_euclid(std::f32::consts::TAU);
                if t > std::f32::consts::PI { continue }
                let q = y(c) - r * k * 0.98 * t.cos();
                self.slab([a(844.0), q - 1.8 * k, a(966.0), q + 1.8 * k], 0.0, if edit { alpha(LINE, 0.6) } else { hex(0xC3CCD4) }, dull);
            }
        }
        // Silnik awaryjny na wale: na prad z akumulatorow albo diesla.
        self.plate([a(1260.0), mid - 95.0 * k, a(1420.0), mid + 95.0 * k], 14.0 * k, gear);
        for n in 0..6 { let x = a(1276.0 + 22.0 * n as f32); self.slab([x, mid - 76.0 * k, x + 8.0 * k, mid + 76.0 * k], 0.0, if edit { alpha(LINE, 0.45) } else { hex(0xB0703A) }, dull) }
        let Some(Drive { items: [cond, sea, left, right], mut pipes }) = drive(self.plan) else { return };
        let steam = pipes.pop().unwrap();
        self.intake(&sea);
        self.condenser(&cond);
        for q in &pipes { self.line(q) }
        for t in [&left, &right] { self.turbine(t) }
        // Miedzy korpusami nie ma sciany, a rura konczy sie w srodku.
        if !edit {
            let x = left.bounds()[2];
            let r = [x - 9.0, left.center()[1] - 0.21 * left.size[1] + 7.0, x + 9.0, left.center()[1] + 0.21 * left.size[1] - 7.0];
            self.slab(r, 0.0, self.hollow(), if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] });
            if let Some(mat) = self.lane((left.id, 1), |_| 0.0) { let at = self.at([r[0], r[1]]); self.block(r, 0.0, 0.0, 0.0, [1.0; 4], mat, at) }
        }
        self.line(&steam);
    }

    /// Rura napedu razem z otworami w scianach.
    fn line(&mut self, q: &Line) {
        let first = self.p.shapes.len();
        let mat = self.stuff(q.role, [0.0; 2]);
        let own = self.lane((q.id, 2), |l| l.head);
        let fade = if own.is_some() { 1.0 } else { self.steam_in(q.role) };
        self.tube(&q.pts, q.w, own.unwrap_or(mat), fade);
        for (m, start) in [(q.ends[0], true), (q.ends[1], false)] { if let Some(m) = m { self.port(q.id, m, start, q.w, mat, fade) } }
        if self.real() { self.aside(first) }
    }

    /// Podpisy napedu, ktory nie jest elementem projektu.
    fn drive_labels(&mut self) -> Vec<Label> {
        let Some(h) = self.plan.hull else { return vec![] };
        let k = (h[3] - h[1]) / 720.0;
        let px = 17.0 * self.ui;
        [(290.0, 585.0, "Turbina napędowa i skraplacz"), (905.0, 585.0, "Przekładnia"), (1340.0, 490.0, "Silnik awaryjny")].into_iter().map(|(x, v, t)| {
            let (q, text) = (self.at([h[2] + x * k, h[1] + v * k]), crate::tr::tr(t));
            let half = self.p.width(text, px, Weight::Medium) / 2.0;
            Label { text, at: [q[0] - half, q[1]], body: [q[0] - half, q[1] - 0.6 * px, q[0] + half, q[1]], col: alpha(LINE, 0.75) }
        }).collect()
    }

    /// Nazwy przedzialow pod kadlubem, gdy widac caly okret.
    pub fn rooms(&mut self) {
        let Some(h) = self.plan.hull else { return };
        let k = (h[3] - h[1]) / 720.0;
        let wall = self.plan.first(Containment).map_or([h[0], h[0] + 0.55 * (h[2] - h[0])], |i| [i.bounds()[0], i.bounds()[2]]);
        let ui = self.ui.max(0.76);
        let low = self.at([0.0, h[3] + PLATE + 62.0])[1];
        for (x, t) in [
            (h[0] - 5150.0 * k, "Sonar i torpedy"),
            (h[0] - 3640.0 * k, "Centrum dowodzenia"),
            (h[0] - 1400.0 * k, "Wyrzutnie rakiet"),
            ((wall[0] + wall[1]) / 2.0, "Reaktor"),
            ((wall[1] + h[2]) / 2.0, "Turbogenerator"),
            (h[2] + 290.0 * k, "Turbina napędowa"),
            (h[2] + 905.0 * k, "Przekładnia"),
            (h[2] + 1500.0 * k, "Silnik awaryjny"),
        ] {
            let (t, px, q) = (crate::tr::tr(t), 17.0 * ui, self.at([x, 0.0])[0]);
            let half = self.p.width(t, px, Weight::Medium) / 2.0;
            // Nazwa schodzi do pierwszego rzedu, w ktorym ma miejsce.
            let room = |n: i32| { let y = low + (24.0 + 26.0 * n as f32) * ui; [q - half, y - 0.8 * px, q + half, y + 0.25 * px] };
            let n = (0..8).find(|n| { let r = room(*n); !self.p.names.iter().any(|(b, _)| r[0] < b[2] + 0.5 * px && b[0] < r[2] + 0.5 * px && r[1] < b[3] && b[1] < r[3]) }).unwrap_or(7);
            let y = low + (24.0 + 26.0 * n as f32) * ui;
            self.p.names.push((room(n), t));
            self.p.line([q, low - 8.0 * ui], [q, y - 17.0 * ui], 1.5 * ui, alpha(LINE, 0.55));
            self.p.text(q - half, y, t, px, Weight::Medium, alpha(LINE, 0.9));
        }
    }

    /// Czerpnia w dnie kadluba: jedna komora wpuszcza zimna wode, druga wypuszcza ciepla.
    fn intake(&mut self, i: &Item) {
        let b = i.bounds();
        self.cavity(b, 6.0);
        let mid = (b[0] + b[2]) / 2.0;
        let hot = i.socket(0).at[0];
        let (cold, warm, _) = self.coolant();
        for (l, r) in [(b[0], mid), (mid, b[2])] {
            let k = if hot > l && hot < r { warm } else { cold };
            if self.run.is_some() { self.block([l + 5.0, b[1] + 7.0, r - 5.0, b[3] - 4.0], 0.0, 0.0, 0.0, [1.0; 4], [WATER, k, 0.0, 0.0], [0.0; 2]) }
            // Krata, zeby nie wessac ryb.
            for n in 1..5 {
                let x = l + (r - l) * n as f32 / 5.0;
                self.bar([x, b[3] - 16.0], [x, b[3]], if self.look == Look::Edit { 1.6 * self.ui / self.zoom } else { 3.0 }, self.steel(), if self.real() { BEHIND } else { [0.0; 4] });
            }
        }
        for s in [[b[0], b[1], b[2], b[1] + 7.0], [b[0], b[1], b[0] + 7.0, b[3]], [mid - 4.0, b[1], mid + 4.0, b[3]], [b[2] - 7.0, b[1], b[2], b[3]]] {
            self.slab(s, 0.0, if self.look == Look::Edit { LINE } else { self.steel() }, if self.real() { [STEEL, 0.0, 0.0, 0.0] } else { [0.0; 4] });
        }
    }

    fn containment(&mut self, i: &Item) {
        let b = i.bounds();
        let w = 16.0;
        let inner = [b[0] + w, b[1] + w, b[2] - w, b[3] - w];
        let top = b[3] - 0.13 * i.size[1];
        let hole = self.run.is_some_and(|r| r.0.exploded);
        if self.look != Look::Edit {
            if self.real() { self.slab(inner, 24.0, [1.0; 4], [HOLLOW, 1.0, 0.0, 0.0]) } else { self.fill(inner, 24.0, hex(0x0E1C39)) }
        }
        if let Some((p, _)) = self.run {
            let level = crate::flow::pond(i, self.plan, p);
            // Para w obudowie gestnieje razem z cisnieniem.
            let fog = ((p.containment - 1.1) * 0.35).clamp(0.0, 0.6) as f32;
            if fog > 0.0 && self.real() {
                self.block(inner, 24.0, 0.0, 0.0, [1.0; 4], [MIST, fog * 1.3, 0.0, 1.0], [b[1], b[3] * 3.0]);
            } else if fog > 0.0 {
                self.block(inner, 24.0, 0.0, 0.0, [1.0, 1.0, 1.0, fog], [MIST, 0.9, 0.0, self.time * 3.0], [b[1], b[3] * 3.0]);
            }
            let warm = ((p.pool - 25.0) / 90.0).clamp(0.0, 1.0) as f32;
            if let Some((mat, at)) = self.vat(i.id) {
                let from = self.fluid.map_or(level, |f| f.tanks[&(i.id, 0)].at[1]);
                self.block(inner, 24.0, 0.0, from, [1.0; 4], mat, at);
            } else { self.block(inner, 24.0, 0.0, level, [1.0; 4], [WATER, warm, 0.0, 0.0], [0.0; 2]) }
        } else {
            self.dashed([inner[0], top], [inner[2], top], LINE);
        }
        self.wall(b, 40.0, w, true);
        if self.real() && !hole {
            for k in 0..3 {
                let x = b[0] + i.size[0] * (0.2 + 0.3 * k as f32);
                self.lamp([x - 11.0, b[1] + w, x + 11.0, b[1] + w + 4.0], hex(0xE4F2E0), 2.6);
            }
        }
        if hole {
            // Wybuch wodoru zrywa dach.
            let gap = [b[0] + 30.0, b[1] - 2.0, b[2] - 60.0, b[1] + 20.0];
            if self.real() { self.cavity(gap, 0.0) } else { self.fill(gap, 0.0, NIGHT) }
            for k in 0..9 {
                let x = b[0] + 34.0 + k as f32 * (i.size[0] - 90.0) / 9.0;
                let h = 6.0 + 9.0 * ((k * 37 % 11) as f32 / 11.0);
                self.bar([x, b[1] + 20.0], [x + 9.0, b[1] + 20.0 - h], 2.5, hex(0x5A4A40), [0.0; 4]);
            }
        }
    }

    fn vessel(&mut self, i: &Item) {
        let b = i.bounds();
        let square = self.plan.first(Core).is_some_and(|c| c.fuel == Fuel::Rbmk);
        let r = if square { 30.0 } else { i.size[0].min(i.size[1]) * 0.48 };
        let w = 11.0;
        let inner = [b[0] + w, b[1] + w, b[2] - w, b[3] - w];
        if self.plan.pebbles() {
            self.shaft();
            self.cavity(b, r);
            // Szary grafit i stal; hel jest niewidoczny.
            if self.run.is_some() { self.fill(inner, r - w, if self.real() { hex(0x1B1F25) } else { hex(0x182541) }) }
            return;
        }
        self.cavity(b, r);
        // Pusty zbiornik czeka na zawartosc.
        if self.plan.first(Core).is_some() && !self.plan.hot(i) { return }
        if self.fluid(i.id, inner, r - w) { return }
        if let Some((p, _)) = self.run {
            let y = surface(self.plan, i, p);
            let dry = p.pressure() < 2.0;
            let warm = warmth(if p.spec.heavy { p.bath.t } else { p.water_t() });
            self.block(inner, r - w, 0.0, 0.0, [1.0; 4], [STEAM, if dry { 0.2 } else { 1.0 }, 0.0, 0.0], [0.0; 2]);
            let boil = if p.spec.heavy { if p.bath.t > 100.0 { 0.3 } else { 0.0 } } else { (p.void * 1.1).clamp(0.0, 0.8) as f32 };
            if !p.fallen { self.block(inner, r - w, 0.0, y, [1.0; 4], [BOIL, boil, warm, 0.0], [y, b[3]]) }
            // Jasna linia lustra.
            if y < b[3] - r && y > b[1] + r * 0.6 && !self.real() {
                self.fill([inner[0], y, inner[2], y + 4.0], 0.0, alpha(hex(0x8EC3FF), 0.8));
            }
        } else {
            let y = b[1] + 0.36 * i.size[1];
            if self.plan.first(Core).is_none_or(|c| !matches!(c.fuel, Fuel::Pwr | Fuel::Sub | Fuel::Heavy)) { self.dashed([inner[0], y], [inner[2], y], LINE) }
        }
    }

    fn vessel_wall(&mut self, i: &Item) {
        let b = i.bounds();
        let square = self.plan.first(Core).is_some_and(|c| c.fuel == Fuel::Rbmk);
        let r = if square { 30.0 } else { i.size[0].min(i.size[1]) * 0.48 };
        if let Some((p, _)) = self.run {
            for (id, _, pts, w) in hoods(self.plan, self.check, i, &p.spec) {
                let first = self.p.shapes.len();
                let mat = self.lane((id, 3), |l| l.head).unwrap_or(self.stuff(self.check.role(id).0, [0.0; 2]));
                self.tube(&pts, w, mat, 1.0);
                if self.real() { self.aside(first) }
            }
        }
        self.wall(b, r, 11.0, false);
        if self.real() && !square && self.plan.first(Core).is_none_or(|c| c.fuel != Fuel::Heavy) {
            // Kolnierz glowicy, nad rurami, ktore wchodza bokiem na tej wysokosci.
            let plan = self.plan;
            let mut y = b[1] + r;
            for p in &plan.pipes {
                for e in [p.from, p.to].into_iter().filter(|e| e.0 == i.id) {
                    let (q, w) = (i.socket(e.1), pipe_width(self.check.role(p.id).0));
                    if q.dir[0] != 0.0 && (q.at[1] - y).abs() < w / 2.0 + 16.0 { y = q.at[1] - w / 2.0 - 16.0 }
                }
            }
            let x = r - (r * r - (b[1] + r - y).max(0.0).powi(2)).max(0.0).sqrt();
            self.slab([b[0] + x - 5.0, y - 5.0, b[0] + x + 11.0, y + 5.0], 0.0, self.steel(), [STEEL, 0.0, 0.0, 0.0]);
            self.slab([b[2] - x - 11.0, y - 5.0, b[2] - x + 5.0, y + 5.0], 0.0, self.steel(), [STEEL, 0.0, 0.0, 0.0]);
        }
        if self.run.is_some_and(|r| r.0.ruptured) {
            // Rozdarta sciana.
            let (s, y) = self.run.and_then(|r| r.1.rift).unwrap_or((1.0, b[1] + 0.55 * i.size[1]));
            let edge = if s > 0.0 { b[2] } else { b[0] };
            for k in 0..5 {
                let (d, y) = ((k * 53 % 17) as f32, y - 18.0 + k as f32 * 9.0);
                self.bar([edge - s * (14.0 - d * 0.8), y], [edge + s * (6.0 + d), y - 6.0], 7.0, self.hollow(), if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] });
            }
        }
    }

    /// Zbiornik z para u gory i woda do wysokosci `part`.
    fn drum(&mut self, i: &Item, part: f32, steam: f32, boil: f32, warm: f32) {
        let b = i.bounds();
        let w = 9.0;
        let r = i.size[0] * 0.48;
        let inner = [b[0] + w, b[1] + w, b[2] - w, b[3] - w];
        self.cavity(b, r);
        let y = inner[3] - part.clamp(0.0, 1.0) * (inner[3] - inner[1]);
        if self.fluid(i.id, inner, r - w) { return }
        if self.run.is_some() {
            self.block(inner, r - w, 0.0, 0.0, [1.0; 4], [STEAM, steam, 0.0, 0.0], [0.0; 2]);
            if part > 0.01 { self.block(inner, r - w, 0.0, y, [1.0; 4], [BOIL, boil, warm, 0.0], [y, b[3]]) }
        } else {
            self.dashed([inner[0], y], [inner[2], y], LINE);
        }
    }

    /// Goraca i zimna nitka obiegu pierwotnego na skali barw oraz material: woda albo para.
    fn legs(&self) -> (f32, f32, f32, bool) {
        let Some((p, m)) = self.run else { return (0.0, 0.0, 0.0, false) };
        if p.spec.gas.is_some() {
            let warm = |t: f64| (t / 800.0).clamp(0.0, 1.0) as f32;
            return (warm(p.bed.hot), warm(p.bed.cold), m.primary, false);
        }
        let flow = p.spec.core_flow * (p.ring() + (1.0 - p.ring()) * p.spec.natural);
        let half = (p.primary.given.max(0.0) * 1000.0 / (flow * 5.7) / 2.0).min(40.0);
        (warmth(p.primary.t + half), warmth(p.primary.t - half), m.primary, p.primary.void > 0.6)
    }

    /// Ile pary plynie razem z woda w obiegu, ktory zaczal wrzec: ta sama barwa co para nad rdzeniem.
    fn froth(&self) -> f32 {
        self.run.map_or(0.0, |(p, _)| if p.spec.gas.is_none() && p.primary.boiling { (0.25 + 1.2 * p.primary.void as f32).min(0.9) } else { 0.0 })
    }
    /// Dokladka pary na rure z woda.
    fn foam(&mut self, pts: &[V2], w: f32, m: f32) {
        let k = self.froth();
        if k > 0.0 { self.contents(pts, w, [STEAM, 0.8, 0.0, m], k) }
    }

    fn boiler(&mut self, i: &Item) {
        let b = i.bounds();
        let (mut part, mut steam, mut boil, mut warm) = (0.64, 1.0, 0.0, 0.0);
        if let Some((p, _)) = self.run {
            part = (p.level() / p.spec.level * 0.64) as f32;
            steam = if p.vessel.s.p < 2.0 { 0.2 } else { 1.0 };
            boil = (p.primary.given / p.spec.rated * 0.55).clamp(0.0, 0.6) as f32;
            warm = warmth(p.vessel.s.t);
        }
        self.drum(i, part, steam, boil, warm);
        if self.real() { return self.bundle(i) }
        // Rurki w ksztalcie odwroconego U.
        let pipe = utube(self.plan, i);
        let (hot, cold) = (pipe[0], pipe[4]);
        let (t0, t1, m, gas) = self.legs();
        if let Some(mat) = self.lane((i.id, 1), |_| 0.0) {
            // Sciana lezy pod rurka tam, gdzie rurka przez nia przechodzi.
            self.wall(b, i.size[0] * 0.48, 9.0, false);
            return self.tube(&pipe, 13.0, mat, 1.0);
        }
        let mat = if gas { [STEAM, 0.8, 0.0, m] } else { [GRADIENT, t0, t1, m] };
        self.tube(&pipe, 13.0, mat, 1.0);
        if !gas { self.foam(&pipe, 13.0, m) }
        self.wall(b, i.size[0] * 0.48, 9.0, false);
        let (dx, m0) = (if i.flip { -12.0 } else { 12.0 }, if gas { mat } else { [GRADIENT, t0, t0, m] });
        self.tube(&[hot, [hot[0] + dx, hot[1]]], 13.0, m0, 1.0);
        self.tube(&[[cold[0], cold[1] - 14.0], cold], 13.0, if gas { mat } else { [GRADIENT, t1, t1, m] }, 1.0);
    }

    /// Wytwornica w przekroju: komora wlotowa i wylotowa na dole, plyta, a nad nia peczek rurek U.
    fn bundle(&mut self, i: &Item) {
        let b = i.bounds();
        let (t0, t1, m, gas) = self.legs();
        let r = i.size[0] * 0.48;
        let sheet = i.socket(3).at[1] - 24.0;
        let mid = (b[0] + b[2]) / 2.0;
        let inner = [b[0] + 9.0, b[1] + 9.0, b[2] - 9.0, b[3] - 9.0];
        let parts = ducts(i);
        let first = self.p.shapes.len();
        // Komory konczy zaokraglone dno.
        for (k, t) in [t0, t1].into_iter().enumerate() {
            let (d, z, left) = (&parts[k], self.zoom, (k == 0) != i.flip);
            let (y, tall) = (d.pts[0][1] - inner[1], inner[3] - inner[1]);
            let h = (r - 9.0 - y.min(tall - y)).clamp(0.0, r - 9.0);
            let bite = r - 9.0 - ((r - 9.0).powi(2) - h * h).max(0.0).sqrt();
            let (p, q) = (self.at([d.pts[0][0] + if left { bite } else { 0.0 }, d.pts[0][1]]), self.at([d.pts[1][0] - if left { 0.0 } else { bite }, d.pts[1][1]]));
            let mat = self.lane((i.id, 3 + k as u8), |_| 0.0).unwrap_or(if gas { [STEAM, 0.8, 0.0, 0.0] } else { [GRADIENT, t, t, 0.0] });
            self.p.push(Shape { ab: [p[0], p[1], q[0], q[1]], geo: [10.0, d.w * z, if left { tall - y } else { y } * z, tall * z], col: [1.0; 4], alt: [if left { bite } else { 0.0 }, (9.0 - r) * z, 0.0, if left { 2.0 } else { 1.0 }], mat });
        }
        for (k, d) in parts.iter().enumerate().skip(2) {
            let own = self.lane((i.id, 3 + k as u8), |_| 0.0);
            self.straw(&d.pts, d.w + 3.0, own.unwrap_or(if gas { [STEAM, 0.8, 0.0, m] } else { [GRADIENT, t0, t1, m] }));
            if !gas && own.is_none() { self.foam(&d.pts, d.w, m) }
        }
        self.slab([inner[0], sheet - 5.0, inner[2], sheet + 5.0], 0.0, hex(0x9AA5B0), [STEEL, 0.0, 0.0, 0.0]);
        self.slab([mid - 2.5, sheet, mid + 2.5, b[3] - 5.0], 0.0, hex(0x9AA5B0), [STEEL, 0.0, 0.0, 0.0]);
        self.wall(b, r, 9.0, false);
        self.sealed(first);
    }

    /// Cienka rurka bez kolnierzy.
    fn straw(&mut self, pts: &[V2], w: f32, mat: [f32; 4]) {
        let steel = if self.real() { hex(0xB08A5C) } else { self.steel() };
        self.ribbon(pts, w - 3.0, w, steel, BEHIND);
        if self.real() { self.ribbon(pts, w - 3.0, w - 3.0, self.hollow(), [HOLLOW, 0.0, 0.0, 0.0]) }
        self.contents(pts, w - 3.0, mat, 1.0);
    }

    fn pressurizer(&mut self, i: &Item) {
        let part = self.run.map_or(0.6, |r| r.0.primary.level as f32);
        // Woda jest tu najgoretsza w calym obiegu: wrze, a para nad nia trzyma cisnienie.
        let warm = self.run.map_or(0.0, |r| warmth(crate::steam::at_p(r.0.primary.p.max(1.0)).t));
        self.drum(i, part, 1.0, 0.0, warm);
        self.wall(i.bounds(), i.size[0] * 0.48, 9.0, false);
        // Grzalki przy dnie.
        let b = i.bounds();
        let hand = self.run.map(|r| r.0.keeper);
        let on = hand.map_or(0.0, |k| k.heating as f32);
        let c = if self.look == Look::Edit { LINE } else { blend(hex(0x4A3A36), hex(0xFFF0A8), on) };
        // Prysznic zimna woda z gory skrapla pare.
        if let Some(q) = hand.filter(|k| k.spraying > 0.02 && self.fluid.is_none()) {
            let top = b[1] + 16.0;
            let low = b[3] - 9.0 - part.clamp(0.0, 1.0) * (i.size[1] - 18.0);
            if low > top + 8.0 { self.block([b[0] + 16.0, top, b[2] - 16.0, low], 0.0, 0.0, 0.0, [1.0; 4], [DROPS, 0.0, 0.25 + 0.35 * q.spraying as f32, self.time * 9.0], [top, low]) }
        }
        for k in 0..3 {
            let x = b[0] + i.size[0] * (0.34 + 0.16 * k as f32);
            if self.real() { self.lamp([x - 2.0, b[3] - 44.0, x + 2.0, b[3] - 14.0], if on > 0.02 { hex(0xFF9A4A) } else { c }, 0.15 + 1.5 * on) } else { self.fill([x - 2.0, b[3] - 44.0, x + 2.0, b[3] - 16.0], 1.0, c) }
        }
    }

    /// Jedna narysowana sciana.
    fn plank(&mut self, b: [f32; 4]) {
        if self.look == Look::Edit {
            self.fill(b, 0.0, hex(0x2A5DB4));
            self.block(b, 0.0, 1.8 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]);
        } else {
            let col = self.steel();
            self.fill(b, 0.0, col);
        }
    }

    /// Czajnik: woda miedzy trzema scianami.
    fn kettle(&mut self, i: &Item) {
        let b = i.bounds();
        let (tall, w) = (i.size[1], crate::plan::WALL);
        let inner = [b[0] + w, b[1], b[2] - w, b[3] - w];
        self.cavity(inner, 0.0);
        if let Some((p, _)) = self.run {
            let y = surface(self.plan, i, p);
            let warm = ((p.vessel.s.t - 30.0) / 110.0).clamp(0.0, 1.0) as f32;
            let boil = (p.void * 0.9).clamp(0.0, 0.7) as f32;
            if self.fluid(i.id, inner, 0.0) {
            } else if p.level() > 0.001 {
                let mat = if boil > 0.02 { [BOIL, boil, 0.0, 0.0] } else { [WATER, warm, 0.0, 0.0] };
                self.block(inner, 0.0, 0.0, y, [1.0; 4], mat, if boil > 0.02 { [y, b[3]] } else { [0.0; 2] });
                if !self.real() { self.fill([inner[0], y, inner[2], y + 3.0], 0.0, alpha(hex(0xA9D3FF), 0.7)) }
            }
        } else {
            let y = b[1] + 0.2 * tall;
            self.dashed([inner[0], y], [inner[2], y], LINE);
        }
        for q in Plan::walls(b) { self.plank(q.bounds()) }
        if let Some((p, _)) = self.run { self.faucet(b, if p.level() > 0.001 { surface(self.plan, i, p) } else { b[3] - w }) }
    }

    /// Kran nad czajnikiem; strumien siega lustra wody.
    fn faucet(&mut self, b: [f32; 4], y: f32) {
        let (Some(at), Some((pts, w)), Some((p, _))) = (self.plan.tap(), spout(self.plan), self.run) else { return };
        let (on, k) = (p.tap, (b[2] - b[0]) / 260.0);
        let out = pts[1][0];
        let water = [GRADIENT, 0.0, 0.0, if on { self.time * 6.0 } else { 0.0 }];
        // Dalej spadaja juz policzone krople.
        if on { self.bar([out, at[1]], [out, if self.fluid.is_some() { b[1] + 2.0 } else { y }], w * 0.7, [1.0; 4], water) }
        let own = self.plan.first(Pool).and_then(|i| self.lane((i.id, 1), |_| 0.0));
        self.tube(&pts, w, own.unwrap_or(if on { water } else { [WATER, 0.0, 0.0, 0.0] }), 1.0);
        // Zawor z kurkiem.
        let c = if on { hex(0x57D08C) } else { hex(0xF3C63F) };
        let (h, v) = (20.0 * k, 13.0 * k);
        self.wedge([at[0] - h, at[1] - v], [at[0] - h, at[1] + v], at, c);
        self.wedge([at[0] + h, at[1] - v], [at[0] + h, at[1] + v], at, c);
        self.bar(at, [at[0], at[1] - 24.0 * k], 4.0 * k, c, [0.0; 4]);
        self.bar([at[0] - 12.0 * k, at[1] - 24.0 * k], [at[0] + 12.0 * k, at[1] - 24.0 * k], 5.0 * k, c, [0.0; 4]);
    }

    /// Magiczne zrodlo ciepla: plyta z wezownica, ktora swieci, gdy robi sie goraca.
    fn source(&mut self, i: &Item) {
        let b = i.bounds();
        let h = i.size[1];
        let (r, n) = (0.18 * h.min(i.size[0]), 7);
        if self.look == Look::Edit {
            self.fill(b, r, FIELD);
            self.block(b, r, 1.8 * self.ui / self.zoom, 0.0, ACCENT, [0.0; 4], [0.0; 2]);
        } else {
            let (hot, load) = self.run.map_or((20.0, 0.0), |(p, _)| (p.fuel, (p.power() / p.spec.rated).clamp(0.0, 1.5) as f32));
            // W wodzie zrodlo jest chlodne, wiec o tym, ze grzeje, mowi zoltawa poswiata.
            let c = i.center();
            let wide = i.size[0].max(h);
            self.glow(c, wide * 0.5, alpha(hex(0xFFB347), if self.real() { 0.12 } else { 0.35 } * load));
            if hot > 550.0 { self.glow(c, wide * 0.7, alpha(hex(0xFF6A1A), (((hot - 550.0) / 900.0) as f32).clamp(0.0, 0.7))) }
            self.fill(b, r, hex(0x39424F));
        }
        for k in 0..n {
            let step = i.size[0] / n as f32;
            let x = b[0] + (k as f32 + 0.5) * step;
            let bar = [x - 0.22 * step, b[1] + 0.2 * h, x + 0.22 * step, b[3] - 0.2 * h];
            let c = match self.run {
                Some((p, _)) if p.fuel > 550.0 => ember(p.fuel),
                Some((p, _)) => blend(hex(0x8A6A4A), hex(0xFFC56B), (p.power() / p.spec.rated).clamp(0.0, 1.0) as f32),
                None => ACCENT,
            };
            self.fill(bar, 0.2 * step, c);
        }
    }

    fn pool(&mut self, i: &Item) {
        if i.fuel == Fuel::Magic { return self.kettle(i) }
        let b = i.bounds();
        let w = 16.0;
        let inner = [b[0] + w, b[1], b[2] - w, b[3] - w];
        self.cavity(inner, 0.0);
        if self.fluid(i.id, inner, 0.0) {
        } else if let Some((p, _)) = self.run {
            let y = surface(self.plan, i, p).max(b[1] + 14.0);
            let warm = ((p.vessel.s.t - 30.0) / 110.0).clamp(0.0, 1.0) as f32;
            self.block(inner, 0.0, 0.0, y, [1.0; 4], [WATER, warm, 0.0, 0.0], [0.0; 2]);
            if !self.real() { self.fill([inner[0], y, inner[2], y + 3.0], 0.0, alpha(hex(0xA9D3FF), 0.7)) }
        } else {
            let y = b[1] + 40.0;
            self.dashed([inner[0], y], [inner[2], y], LINE);
        }
        for s in [[b[0], b[1], b[0] + w, b[3]], [b[2] - w, b[1], b[2], b[3]], [b[0], b[3] - w, b[2], b[3]]] {
            if self.look == Look::Edit {
                self.fill(s, 0.0, hex(0x2A5DB4));
                self.block(s, 0.0, 1.8 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]);
            } else {
                self.block(s, 0.0, 0.0, 0.0, if self.look == Look::Real { hex(0xA2A29A) } else { hex(0x7587A8) }, [STONE, 0.0, 0.0, 0.0], [0.0; 2]);
            }
        }
    }

    /// Stop, ktory przebil dno: dziura w zbiorniku, a pod nia zar wgryzajacy sie w podloge. Do tego kaluza bez obudowy.
    fn corium(&mut self) {
        let Some((p, m)) = self.run else { return };
        let Some(o) = self.plan.items.iter().find(|h| matches!(h.kind, Vessel | Pool)).cloned() else { return };
        let (b, cx, real) = (o.bounds(), o.center()[0], self.real());
        let house = self.plan.items.iter().find(|h| h.kind == Containment && h.holds(o.center())).map(|h| h.bounds());
        let ground = self.plan.floor();
        let floor = house.map_or(ground, |h| h[3] - 16.0);
        if p.puddle > 200.0 {
            let v = (p.puddle / 1000.0) as f32;
            let half = (30.0 + 14.0 * v.sqrt()).min(0.8 * (b[2] - b[0]) + 260.0);
            let tall = (3.0 + 0.6 * v.sqrt()).min(13.0);
            // Pod dziura w rurze, a gdy przecieka zbiornik, to pod nim.
            let cx = m.hole.map_or(cx, |h| h.0[0]);
            self.slab([cx - half, ground - tall, cx + half, ground + 1.0], tall * 0.6, if real { [1.0; 4] } else { hex(0x3F86D8) }, [WATER, 0.1, 0.0, 0.0]);
        }
        if !p.fallen { return }
        let size = (p.slag as f32).clamp(0.1, 1.0);
        let gap = (b[2] - b[0]) * 0.10 * (0.6 + 0.4 * size);
        let void = if real { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        self.slab([cx - gap, b[3] - 18.0, cx + gap, b[3] + 3.0], 0.0, self.hollow(), void);
        let hot = p.slag_t as f32;
        let c = if p.slag_t > 600.0 { ember(p.slag_t) } else { hex(0x4A3A36) };
        // Duza plama swieci mocniej niz cienkie paliwo, wiec jej zar jest przyciemniony.
        let mat = if real { [FUEL, if hot > 500.0 { 500.0 + 0.4 * (hot - 500.0) } else { hot }, 0.0, 0.0] } else { [0.0; 4] };
        // Zacieki na brzegach dziury i sople pod nia.
        for (k, s) in [(0, -1.0), (1, 1.0), (2, -0.5), (3, 0.6)] {
            let long = [10.0, 7.0, 16.0, 12.0][k];
            self.slab([cx + s * gap - 3.0, b[3] - 15.0, cx + s * gap + 3.0, b[3] + long], 3.0, c, mat);
        }
        let half = (b[2] - b[0]) * 0.42 * (0.5 + 0.5 * size);
        let deep = (p.eaten as f32 * self.plan.unit).min(3.2 * self.plan.unit);
        // Kopiec na podlodze i dol, ktory pod nim powstaje.
        if deep > 1.0 { self.slab([cx - half * 0.8, floor - 6.0, cx + half * 0.8, floor + deep], (deep * 0.5).min(half * 0.4), c, mat) }
        self.slab([cx - half, floor - 5.0 - 7.0 * size, cx + half, floor + 2.0], 6.0, c, mat);
        self.slab([cx - half * 0.55, floor - 9.0 - 15.0 * size, cx + half * 0.5, floor], 10.0, c, mat);
        if !real && p.slag_t > 800.0 { self.glow([cx, floor - 8.0], half * 1.7, alpha(hex(0xFF6A1A), 0.6)) }
    }

    /// Betonowy szyb, a w nim rury z woda, ktora krazy sama i zabiera cieplo ze sciany zbiornika.
    fn shaft(&mut self) {
        let Some(b) = self.plan.shaft() else { return };
        let w = 14.0;
        let edit = self.look == Look::Edit;
        if !edit { self.slab(b, 0.0, if self.real() { [1.0; 4] } else { hex(0x0E1C39) }, if self.real() { [HOLLOW, 1.0, 0.0, 0.0] } else { [0.0; 4] }) }
        for s in [[b[0], b[1], b[0] + w, b[3]], [b[2] - w, b[1], b[2], b[3]], [b[0], b[3] - w, b[2], b[3]]] {
            if edit {
                self.fill(s, 0.0, hex(0x2A5DB4));
                self.block(s, 0.0, 1.8 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]);
            } else {
                self.block(s, 0.0, 0.0, 0.0, if self.real() { hex(0xA2A29A) } else { hex(0x7587A8) }, [STONE, 0.0, 0.0, 0.0], [0.0; 2]);
            }
        }
        // Im wiecej ciepla przechodzi przez sciane, tym cieplejsza woda w rurach.
        let warm = self.run.map_or(0.0, |(p, _)| radiant(p));
        for (n, pts) in risers(self.plan).iter().enumerate() {
            let own = self.lane((u32::MAX, n as u8 + 1), |_| 0.0).unwrap_or([GRADIENT, 0.1 + 0.4 * warm, 0.15 + 0.7 * warm, self.time * 0.4]);
            if edit { self.thin(pts[0], pts[1], LINE) } else { self.straw(pts, 8.0, own) }
        }
    }

    /// Zloze kul. Na rysunku sa wieksze niz naprawde: prawdziwe maja 6 cm i jest ich 420 tysiecy.
    fn bed(&mut self, i: &Item) {
        let b = i.bounds();
        let (edit, real) = (self.look == Look::Edit, self.real());
        let home = self.plan.items.iter().find(|h| h.kind == Vessel && h.holds(i.center())).map(|h| h.bounds());
        let core = self.run.map(|r| &r.0.core);
        let m = 20.0;
        let cx = i.center()[0];
        let out = [b[0] - m, b[1] - 10.0, b[2] + m, b[3] + 26.0];
        // Grafit wokol zloza: odbija neutrony i przejmuje cieplo.
        self.slab(out, 6.0, if edit { hex(0x2A5DB4) } else { hex(0x363C46) }, if real { [GRAPHITE, 0.0, 0.0, 0.0] } else { [0.0; 4] });
        if edit { self.block(out, 6.0, 1.4 * self.ui / self.zoom, 0.0, alpha(LINE, 0.7), [0.0; 4], [0.0; 2]) }
        if let Some((p, _)) = self.run {
            let n = p.bed.brick.len();
            for (z, t) in p.bed.brick.iter().enumerate() {
                if *t < 500.0 { continue }
                let (y1, y0) = (b[3] - i.size[1] * z as f32 / n as f32, b[3] - i.size[1] * (z + 1) as f32 / n as f32);
                let c = alpha(hex(0xC23A1C), (((t - 500.0) / 500.0) as f32).clamp(0.0, 0.8));
                self.fill([b[0] - m, y0, b[0], y1 + 0.3], 0.0, c);
                self.fill([b[2], y0, b[2] + m, y1 + 0.3], 0.0, c);
            }
        }
        let dark = if edit { FIELD } else { hex(0x0B0D11) };
        self.fill(b, 0.0, dark);
        // Rura, ktora zuzyte kule wypadaja dolem.
        let foot = home.map_or(b[3] + 60.0, |h| h[3] - 11.0);
        let pipe = [cx - 9.0, b[3], cx + 9.0, foot];
        self.fill(pipe, 0.0, dark);
        let d = (i.size[0] / 9.0).clamp(7.0, 12.0).max((i.size[0] * i.size[1] / 520.0).sqrt());
        let ball = |s: &mut Self, c: V2, t: Option<f64>| {
            let q = [c[0] - d * 0.46, c[1] - d * 0.46, c[0] + d * 0.46, c[1] + d * 0.46];
            let Some(t) = t else { return s.block(q, d * 0.46, 1.3 * s.ui / s.zoom, 0.0, alpha(LINE, 0.8), [0.0; 4], [0.0; 2]) };
            let cold = blend(hex(0x474D57), hex(0x7A1E16), ((t - 350.0) / 200.0).clamp(0.0, 1.0) as f32);
            let col = if t > 550.0 { ember(t) } else { cold };
            s.slab(q, d * 0.46, blend(col, hex(0x0B0D11), 0.45), [0.0; 4]);
            // Jasniejszy srodek robi z kolka kule.
            let r = d * 0.30;
            let c = [c[0] - d * 0.06, c[1] - d * 0.07];
            s.slab([c[0] - r, c[1] - r, c[0] + r, c[1] + r], r, col, [0.0; 4]);
        };
        let rows = ((i.size[1] - d) / (d * 0.866)) as usize + 1;
        let cols = (i.size[0] / d) as usize;
        let side = (i.size[0] - cols as f32 * d) / 2.0;
        for r in 0..rows {
            let y = b[3] - d / 2.0 - r as f32 * d * 0.866;
            let odd = r % 2;
            for n in 0..cols - odd {
                let x = b[0] + side + d * (0.5 + n as f32 + 0.5 * odd as f32);
                let t = core.map(|c| {
                    let u = (((x - b[0]) / i.size[0] * c.nx as f32) as usize).min(c.nx - 1);
                    let z = (((b[3] - y) / i.size[1] * c.nz as f32) as usize).min(c.nz - 1);
                    c.fuel[u * c.nz + z]
                });
                ball(self, [x, y], t);
            }
        }
        let low = core.map(|c| c.fuel.iter().step_by(c.nz).sum::<f64>() / c.nx as f64);
        let mut y = b[3] + d * 0.5;
        while y + d * 0.5 < foot {
            // Po drodze w dol kule stygna.
            let t = low.map(|t| t + (120.0 - t) * ((y - b[3]) / (foot - b[3])) as f64);
            ball(self, [cx, y], t);
            y += d;
        }
        if let (Some((p, _)), false) = (self.run, edit) {
            if p.dry > 700.0 { self.glow(i.center(), i.size[1] * 0.75, alpha(hex(0xFF6A1A), (((p.fuel - 450.0) / 1400.0) as f32).clamp(0.05, 0.42))) }
        }
        // Prety nie wchodza miedzy kule, tylko w kanaly w graficie po bokach.
        let (depth, out) = core.map_or((0.3, false), |c| (c.depth.iter().sum::<f64>() as f32 / c.nx as f32, c.pulled.is_some()));
        for (n, x) in [b[0] - m * 0.5, b[2] + m * 0.5].into_iter().enumerate() {
            let gone = out && n == 1;
            let len = if gone { 0.0 } else { i.size[1] * depth };
            let c = if gone { hex(0xFF5A4F) } else if real { hex(0xD8B24A) } else { ACCENT };
            let top = home.map_or(b[1] - 60.0, |h| h[1] - 26.0);
            self.fill([x - 4.5, b[1], x + 4.5, b[3]], 0.0, dark);
            self.fill([x - 1.4, top, x + 1.4, b[1] + len], 0.0, if real { hex(0x59636E) } else { alpha(c, 0.5) });
            self.fill([x - 3.5, b[1] + len - (i.size[1] * 0.3).min(len + 40.0), x + 3.5, b[1] + len], 1.0, c);
        }
    }

    fn core(&mut self, i: &Item) {
        if i.fuel == Fuel::Magic { return self.source(i) }
        if i.fuel == Fuel::Pebble { return self.bed(i) }
        let b = i.bounds();
        let home = self.plan.items.iter().find(|h| matches!(h.kind, Vessel | Pool) && h.holds(i.center()));
        let below = i.fuel == Fuel::Bwr;
        // Tyle kaset, ile kolumn ma siatka rdzenia.
        let n = self.check.spec.map_or((i.size[0] / 10.0).round().clamp(6.0, 24.0) as usize, |k| k.grid[0]);
        let step = i.size[0] / n as f32;
        let h = i.size[1];
        let rods = 0.45;
        let real = self.look == Look::Real;
        if i.fuel == Fuel::Rbmk {
            // Grafit: cegly miedzy kanalami.
            let c = if self.look == Look::Edit { hex(0x2A5DB4) } else { hex(0x363C46) };
            self.slab([b[0] - 8.0, b[1] - 8.0, b[2] + 8.0, b[3] + 8.0], 0.0, c, if real { [GRAPHITE, 0.0, 0.0, 0.0] } else { [0.0; 4] });
            if !real { for k in 1..(h / 34.0) as usize + 1 {
                let y = b[1] + k as f32 * 34.0 - 8.0;
                if y < b[3] { self.thin([b[0] - 8.0, y], [b[2] + 8.0, y], alpha(hex(0x8894A8), 0.35)) }
            } }
        }
        let (mut melted, mut bare, mut hot, mut load, mut wet) = (0.0, 0.0, 300.0, 0.0, 1.0);
        if let Some((p, m)) = self.run {
            melted = m.melted;
            bare = p.bare() as f32;
            hot = if p.slag > 0.0 { p.slag_t } else { p.dry };
            load = (p.power() / p.spec.rated) as f32;
            wet = 1.0 - bare;
        }
        // Blekit Czerenkowa: tylko w wodzie i tylko razem z moca.
        if self.run.is_some() && self.look != Look::Edit {
            let k = (load.max(0.0).powf(0.6)).min(3.0) * wet * (1.0 - melted);
            if let (true, Some(o)) = (real, home) {
                // Swieci cala woda wokol paliwa, coraz slabiej z odlegloscia.
                let oo = o.bounds();
                let (w, r) = if o.kind == Pool { (16.0, 0.0) } else if i.fuel == Fuel::Rbmk { (11.0, 19.0) } else { (11.0, o.size[0].min(o.size[1]) * 0.48 - 11.0) };
                let y = self.run.map_or(oo[1], |r| surface(self.plan, o, r.0)).max(oo[1] + w);
                let (p, q) = (self.at([oo[0] + w, oo[1] + w]), self.at([oo[2] - w, oo[3] - w]));
                let (e, f) = (self.at([b[0], b[1] + h * bare]), self.at([b[2], b[3]]));
                let clip = self.at([0.0, y])[1].max(0.01);
                self.p.push(Shape { ab: [p[0], p[1], q[0], q[1]], geo: [0.0, r * self.zoom, 0.0, clip], col: [1.0; 4], alt: [e[0], e[1], f[0], f[1]], mat: [BLUE, k * if i.fuel == Fuel::Rbmk { 0.16 } else { 0.36 }, self.zoom, 0.0] });
            }
            let c = [i.center()[0], b[1] + h * (0.5 + bare * 0.5)];
            if !real {
            let wide = home.map_or(h, |o| o.size[0] * 0.5);
            let r = i.size[0].max(h).min(wide * 0.85);
            self.glow(c, r * 1.35, alpha(hex(0x2AA0FF), 0.55 * k));
            self.glow(c, r * 0.75, alpha(hex(0x8FE4FF), 0.5 * k));
            }
        }
        let core = self.run.map(|r| &r.0.core);
        if let (true, false, Some(c)) = (real, i.fuel == Fuel::Heavy, core) {
            // Gdzie w komorce jest para, tam rodza sie babelki.
            let (nz, tall) = (c.nz, h / c.nz as f32);
            for x in 0..n {
                for z in 0..nz {
                    let k = c.void[x * nz + z] as f32;
                    if k > 0.03 && c.nx == n && bare * (nz as f32) < (nz - z) as f32 - 0.5 {
                        let y = b[3] - z as f32 * tall;
                        // W RBMK woda plynie tylko w kanalach, miedzy nimi jest grafit.
                        let side = if i.fuel == Fuel::Rbmk { step * 0.25 } else { 0.0 };
                        self.slab([b[0] + x as f32 * step + side, y - tall - 0.3, b[0] + (x + 1) as f32 * step - side, y], 0.0, [1.0; 4], [BUBBLES, (k * 0.6).min(0.45), -1.6 * k, 0.0]);
                    }
                }
            }
        }
        for k in 0..n {
            let x = b[0] + (k as f32 + 0.5) * step;
            let w = step * 0.42;
            let col = k;
            if i.fuel == Fuel::Heavy {
                // Rury cisnieniowe widziane od czola: w kazdej wiazka paliwa.
                let nz = self.check.spec.map_or(12, |k| k.grid[1]);
                let tall = h / nz as f32;
                let r = step.min(tall) * 0.36;
                for z in 0..nz {
                    let (cx, cy, at) = (x, b[3] - (z as f32 + 0.5) * tall, col * nz + z);
                    let ring = [cx - r, cy - r, cx + r, cy + r];
                    let q = r * 0.62;
                    let inner = [cx - q, cy - q, cx + q, cy + q];
                    let Some(c) = core else {
                        self.fill(ring, r, LINE);
                        self.fill(inner, q, FIELD);
                        continue;
                    };
                    if c.molten[at] { continue }
                    let dry = c.scorched[at] || c.fuel[at] > 550.0 && bare * nz as f32 > (nz - z) as f32 - 0.5;
                    let lit = (load * c.flux[at] as f32 / 1.7).clamp(0.0, 1.0);
                    self.fill(ring, r, if real { hex(0x8D98A3) } else { hex(0x9FB4D6) });
                    self.fill(inner, q, if dry { ember(c.fuel[at]) } else { blend(hex(0x2B3642), hex(0xF2FDFF), lit) });
                }
            } else if let Some(c) = core {
                // Kazde pietro ma wlasna moc i temperature. Stopionych juz nie ma.
                let (cold, lit) = if real { (hex(0x566470), hex(0xC9F0FF)) } else { (hex(0x7E95BA), hex(0xF2FDFF)) };
                let nz = c.nz;
                let tall = h / nz as f32;
                for z in 0..nz {
                    let i = col * nz + z;
                    if c.molten[i] { continue }
                    let y = b[3] - z as f32 * tall;
                    let dry = c.scorched[i] || bare * nz as f32 > (nz - z) as f32 - 0.5;
                    let own = if dry && c.fuel[i] > 550.0 { ember(c.fuel[i]) } else { blend(cold, lit, (load * c.flux[i] as f32 / 1.7).clamp(0.0, 1.0)) };
                    let cell = [x - w / 2.0, y - tall - 0.3, x + w / 2.0, y];
                    if real {
                        let lit = (load * c.flux[i] as f32 / 1.7).clamp(0.0, 1.0) * if dry { 0.0 } else { 1.0 };
                        self.slab(cell, 0.0, [1.0; 4], [FUEL, if dry { c.fuel[i] as f32 } else { 0.0 }, lit, 0.0]);
                    } else {
                        self.fill(cell, 0.0, own);
                    }
                }
            } else {
                self.fill([x - w / 2.0, b[1], x + w / 2.0, b[3]], 0.0, FIELD);
                self.block([x - w / 2.0, b[1], x + w / 2.0, b[3]], 0.0, 1.6 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]);
            }
            // Pret miedzy kasetami, z napedem.
            if k + 1 < n {
                let x = x + step / 2.0;
                let out = core.is_some_and(|c| c.pulled == Some(col));
                let len = h * core.map_or(rods, |c| if out { 0.0 } else { c.depth[col] as f32 });
                let w = step * 0.3;
                let c = if out { hex(0xFF5A4F) } else if real { hex(0xD8B24A) } else { ACCENT };
                let away = home.map_or(h, |o| if below { o.at[1] + o.size[1] + 34.0 - b[3] } else { (b[1] - o.at[1] + 24.0).max(20.0) });
                let shaft = if real { hex(0x59636E) } else { alpha(c, 0.45) };
                let (sm, rm) = if real { (BEHIND, [ROD, self.at([0.0, b[1] + if below { -len } else { len }])[1], 0.0, 0.0]) } else { ([0.0; 4], [0.0; 4]) };
                if below {
                    self.slab([x - w * 0.3, b[3] - len, x + w * 0.3, b[3] + away - len * 0.3], 0.0, shaft, sm);
                    self.slab([x - w / 2.0, b[3] - len, x + w / 2.0, b[3] + (h - len).min(away * 0.6)], 0.0, c, rm);
                } else {
                    self.slab([x - w * 0.3, b[1] - away + len * 0.3, x + w * 0.3, b[1] + len], 0.0, shaft, sm);
                    self.slab([x - w / 2.0, b[1] - (h - len).min(away * 0.6), x + w / 2.0, b[1] + len], 0.0, c, rm);
                }
            }
        }
        if melted > 0.02 && !self.run.is_some_and(|r| r.0.fallen) {
            if let Some(o) = home {
                // Stopione paliwo zbiera sie na dnie.
                let y = o.at[1] + o.size[1] - 14.0;
                let half = o.size[0] * 0.30 * (0.4 + 0.6 * melted);
                let hot = if self.run.is_some_and(|r| r.0.slag > 0.0) { hot } else { hot.max(1500.0) };
                let c = ember(hot);
                let cx = i.center()[0];
                let pool = [cx - half, y - 26.0 * melted, cx + half, y];
                if real { self.slab(pool, 12.0, [1.0; 4], [FUEL, hot as f32, 0.0, 0.0]) } else {
                    self.fill(pool, 12.0, c);
                    self.glow([cx, y - 10.0], half * 2.2, alpha(hex(0xFF6A1A), 0.7 * melted));
                }
            }
        }
        if let (Some((x, _, done)), Some(o)) = (self.run.and_then(|r| r.0.changing), home) {
            if i.fuel == Fuel::Heavy {
                // Maszyna podjezdza od czola i zjezdza wzdluz kolumny rur.
                let (cx, cy) = (b[0] + (x as f32 + 0.5) * step, b[1] + done as f32 * h);
                self.fill([cx - 2.0, o.at[1] - 20.0, cx + 2.0, o.at[1] + o.size[1] + 10.0], 1.0, hex(0x59636E));
                self.fill([cx - 13.0, cy - 13.0, cx + 13.0, cy + 13.0], 4.0, hex(0x59636E));
                self.fill([cx - 9.0, cy - 9.0, cx + 9.0, cy + 9.0], 9.0, ACCENT);
                return;
            }
            let (dark, light, yellow) = (hex(0x59636E), if real { hex(0xB9C2CC) } else { LINE }, hex(0xF2B52E));
            let cx = b[0] + (x as f32 + 0.5) * step;
            let done = done as f32;
            if i.fuel == Fuel::Pebble {
                // Kule sypia sie rura z gory, a zuzyte wypadaja dolem.
                let (mid, top, low) = (o.center()[0], o.at[1] - 46.0, o.at[1] + o.size[1]);
                for (y0, y1) in [(top, o.at[1] + 6.0), (low - 6.0, low + 40.0)] {
                    self.fill([mid - 7.0, y0, mid + 7.0, y1], 2.0, dark);
                    self.fill([mid - 4.5, y0, mid + 4.5, y1], 0.0, hex(0x0B1730));
                    for n in 0..4 {
                        let y = y0 + (y1 - y0 - 8.0) * ((n as f32 / 4.0 + self.time * 0.6).fract()) + 4.0;
                        self.fill([mid - 3.5, y - 3.5, mid + 3.5, y + 3.5], 3.5, if y0 == top { hex(0x7BE08A) } else { hex(0xC98A2E) });
                    }
                }
                return;
            }
            // Suwnica hali: dwa slupy, kratownica i wozek z chwytakiem na linach.
            let (l, r, rail, foot) = (o.at[0] - 34.0, o.at[0] + o.size[0] + 34.0, o.at[1] - 108.0, o.at[1] - 6.0);
            for x in [l, r] {
                self.fill([x - 5.0, rail, x + 5.0, foot], 1.0, dark);
                self.fill([x - 13.0, foot - 5.0, x + 13.0, foot], 1.0, dark);
            }
            for y in [rail - 16.0, rail] { self.fill([l - 14.0, y - 2.5, r + 14.0, y + 2.5], 1.0, yellow) }
            let n = ((r - l) / 18.0).round().max(1.0);
            let bay = (r - l) / n;
            for k in 0..n as usize {
                let x = l + k as f32 * bay;
                self.bar([x, rail], [x + bay / 2.0, rail - 16.0], 2.0, yellow, [0.0; 4]);
                self.bar([x + bay / 2.0, rail - 16.0], [x + bay, rail], 2.0, yellow, [0.0; 4]);
            }
            // Najpierw wyjmuje zuzyta kasete, odwozi ja na bok i wraca ze swieza.
            let (t, fresh) = ((done * 2.0).fract(), done >= 0.5);
            let (side, down) = if t < 0.4 { (if fresh { 1.0 - t / 0.4 } else { 0.0 }, 0.0) } else { (if fresh { 0.0 } else { ((t - 0.7) / 0.3).max(0.0) }, 1.0 - ((t - 0.55).abs() / 0.15).min(1.0)) };
            let hx = cx + (r - 30.0 - cx) * side;
            let hy = rail + 24.0 + (b[1] - rail - 24.0) * down;
            let held = if fresh { t < 0.55 } else { t >= 0.55 };
            for d in [-3.0, 3.0] { self.fill([hx + d - 0.8, rail, hx + d + 0.8, hy], 0.0, light) }
            self.fill([hx - 20.0, rail - 30.0, hx + 20.0, rail - 18.0], 3.0, yellow);
            for d in [-13.0, 13.0] { self.fill([hx + d - 4.0, rail - 22.0, hx + d + 4.0, rail - 14.0], 4.0, dark) }
            self.fill([hx + 8.0, rail + 4.0, hx + 24.0, rail + 20.0], 2.0, yellow);
            self.fill([hx + 10.0, rail + 6.0, hx + 22.0, rail + 13.0], 1.0, hex(0xBFE6FF));
            self.fill([hx - 6.0, hy - 6.0, hx + 6.0, hy + 2.0], 1.5, yellow);
            if held {
                let c = if fresh { hex(0x7BE08A) } else { hex(0x8A5A34) };
                self.fill([hx - 4.0, hy + 2.0, hx + 4.0, hy + 74.0], 1.0, c);
                for n in 0..4 { let y = hy + 10.0 + n as f32 * 18.0; self.fill([hx - 5.0, y, hx + 5.0, y + 2.0], 0.0, light) }
            }
        }
        if self.look == Look::Edit {
            self.block([b[0] - 4.0, b[1] - 4.0, b[2] + 4.0, b[3] + 4.0], 2.0, 1.2 * self.ui / self.zoom, 0.0, alpha(LINE, 0.5), [0.0; 4], [0.0; 2]);
        }
    }

    fn lid(&mut self, i: &Item) {
        let c = i.center();
        let (mut up, mut tilt) = (0.0, 0.0);
        if let Some((p, m)) = self.run {
            // Lot w metrach na jednostki rysunku, przyciety, zeby zostala w kadrze.
            up = (p.lid[0] as f32 * self.plan.unit).min(i.size[1] * 12.0);
            tilt = m.tilt;
            // Oparta krawedzia o brzeg reaktora.
            up = up.max(tilt.sin() * i.size[0] * 0.42);
        }
        let half = i.size[0] / 2.0;
        let (a, b) = ([c[0] - half * tilt.cos(), c[1] - up + half * tilt.sin()], [c[0] + half * tilt.cos(), c[1] - up - half * tilt.sin()]);
        if self.look == Look::Edit {
            self.wall(i.bounds(), 4.0, 6.0, false);
        } else {
            self.bar(a, b, i.size[1], blend(self.steel(), hex(0xC9A36B), 0.35), [STEEL, 0.0, 0.0, 0.0]);
        }
        // Sruby.
        if tilt == 0.0 {
            for k in 0..5 {
                let x = i.at[0] + i.size[0] * (0.1 + 0.2 * k as f32);
                self.fill([x - 4.0, i.at[1] - 5.0, x + 4.0, i.at[1] + 2.0], 1.0, self.steel());
            }
        }
    }

    fn turbine(&mut self, i: &Item) {
        let b = i.bounds();
        let mirror = i.flip as u32 as f32;
        let shape = |s: &Self, b: [f32; 4], col: Col, mat: [f32; 4], stroke: f32| {
            let (p, q) = (s.at([b[0], b[1]]), s.at([b[2], b[3]]));
            Shape { ab: [p[0], p[1], q[0], q[1]], geo: [4.0, 0.42, stroke * s.zoom, 0.0], col, alt: [0.0, 0.0, mirror, 0.0], mat }
        };
        let inner = [b[0] + 8.0, b[1] + 9.0, b[2] - 8.0, b[3] - 9.0];
        let spin = self.run.map_or(0.0, |r| r.1.shaft);
        let live = self.run.is_some_and(|r| r.0.steam > 0.02 * r.0.spec.steam && r.0.valve > 0.01);
        // Krociec wylotowy: siega w glab kadluba, bo jego spod jest skosny.
        let end = i.socket(1).at;
        let density = self.steam_in(Role::Exhaust);
        let first = self.p.shapes.len();
        let mat = match self.run {
            Some((_, m)) if density > 0.0 => [STEAM, 0.1, (m.speed[1] * self.zoom / 120.0).min(4.0), m.exhaust],
            _ => [0.0; 4],
        };
        let neck = [[end[0], b[1] + 0.7 * i.size[1]], [end[0], end[1] + 1.0]];
        self.tube(&neck, pipe_width(Role::Exhaust), [0.0; 4], 1.0);
        let out = self.plan.pipes.iter().find(|p| [p.from, p.to].contains(&(i.id, 1))).map(|p| p.id).or_else(|| drive(self.plan)?.pipes.iter().find(|q| q.role == Role::Exhaust && q.pts[0][0] == end[0]).map(|q| q.id)).and_then(|id| self.lane((id, 2), |_| 0.0));
        self.aside(first);
        if self.look == Look::Edit {
            self.p.push(shape(self, b, hex(0x2A5DB4), [0.0; 4], 0.0));
            self.p.push(shape(self, b, LINE, [0.0; 4], 1.8 * self.ui / self.zoom));
        } else {
            self.p.push(shape(self, b, self.steel(), [STEEL, 0.0, 0.0, 0.0], 0.0));
            // Otwor wylotowy w skosnym spodzie: na scianie, a pod wnetrzem.
            let first = self.p.shapes.len();
            let wide = pipe_width(Role::Exhaust);
            self.bar(neck[0], [end[0], end[1]], wide, self.hollow(), if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] });
            if let Some(mat) = out { self.contents(&neck, wide, mat, 1.0) } else { self.contents(&neck, wide, mat, density) }
            self.aside(first);
            self.p.push(shape(self, inner, self.hollow(), [if self.real() { HOLLOW } else { 0.0 }, 0.0, 0.0, 0.0], 0.0));
            if let Some(mat) = self.lane((i.id, 1), |_| 0.0) {
                let mut s = shape(self, inner, [1.0; 4], mat, 0.0);
                s.alt[..2].copy_from_slice(&s.ab[..2].to_vec());
                self.p.push(s);
            } else if live {
                self.p.push(shape(self, inner, [1.0; 4], [STEAM, if self.real() { 0.35 } else { 0.75 }, 0.0, 0.0], 0.0));
            }
            if self.real() {
                self.p.push(shape(self, inner, [1.0; 4], [BLADES, spin * 0.35, 0.0, 0.0], 0.0));
            }
        }
        let cy = i.center()[1];
        let n = (i.size[0] / 20.0).round().max(3.0) as usize;
        for k in 0..if self.real() { 0 } else { n } {
            let u = (k as f32 + 0.7) / (n as f32 + 0.4);
            let x = b[0] + 8.0 + (i.size[0] - 16.0) * if i.flip { 1.0 - u } else { u };
            let half = (i.size[1] / 2.0 - 11.0) * (0.42 + 0.58 * u);
            if self.look == Look::Edit {
                self.thin([x, cy - half], [x, cy + half], LINE);
                continue;
            }
            // Lopatki wirnika: pasy jasnosci przesuwaja sie z obrotem.
            let m = 7;
            for j in 0..m {
                let (y0, y1) = (cy - half + 2.0 * half * j as f32 / m as f32, cy - half + 2.0 * half * (j + 1) as f32 / m as f32);
                let phase = spin * 5.0 + j as f32 * 0.9 + k as f32 * 0.7;
                let c = blend(hex(0x3B4A66), hex(0xC9D6EA), 0.5 + 0.5 * phase.sin());
                self.fill([x - 3.5, y0, x + 3.5, y1], 0.0, c);
            }
        }
        // Wal az do generatora.
        let g = self.plan.first(Generator).map_or(b[2], |g| if i.flip { g.at[0] + g.size[0] } else { g.at[0] });
        let (x0, x1) = if i.flip { (g.min(b[0]), b[2] - 10.0) } else { (b[0] + 10.0, g.max(b[2])) };
        if x1 - x0 < i.size[0] + 160.0 {
            self.bar([x0, cy], [x1, cy], 8.0, if self.look == Look::Edit { LINE } else { hex(0xDCE6F5) }, if self.real() { BEHIND } else { [0.0; 4] });
        }
    }

    fn generator(&mut self, i: &Item) {
        let b = i.bounds();
        self.fill(b, 6.0, self.hollow());
        if self.look == Look::Edit {
            self.wall(b, 6.0, 7.0, false);
            let c = self.at(i.center());
            self.p.center(c[0], c[1] + 9.0 * self.ui, "G", 26.0 * self.ui, Weight::Bold, LINE);
            return;
        }
        let (h, w) = (i.size[1], 7.0);
        let a = [b[0] + w, b[1] + w, b[2] - w, b[3] - w];
        let coil = (h - 2.0 * w) * 0.28;
        self.block([a[0], a[1], a[2], a[1] + coil], 0.0, 0.0, 0.0, [1.0; 4], [COPPER, 0.0, 0.0, 0.0], [0.0; 2]);
        self.block([a[0], a[3] - coil, a[2], a[3]], 0.0, 0.0, 0.0, [1.0; 4], [COPPER, 0.0, 0.0, 0.0], [0.0; 2]);
        let spin = self.run.map_or(0.0, |r| r.1.shaft);
        let (y0, y1) = (a[1] + coil + 3.0, a[3] - coil - 3.0);
        for j in 0..8 {
            let (u, v) = (y0 + (y1 - y0) * j as f32 / 8.0, y0 + (y1 - y0) * (j + 1) as f32 / 8.0);
            let c = blend(hex(0x46546E), hex(0xE4EDFB), 0.5 + 0.5 * (spin * 5.0 + j as f32 * 0.8).sin());
            self.fill([a[0] + 6.0, u, a[2] - 6.0, v], 0.0, c);
        }
        if let Some((p, _)) = self.run {
            let k = (p.electric / if p.spec.ship { p.spec.rated * crate::plant::HOUSE } else { p.spec.rated * 0.35 }).clamp(0.0, 1.2) as f32;
            if k > 0.0 && !self.real() {
                self.glow(i.center(), i.size[0] * 0.8, alpha(ACCENT, 0.16 * k));
            }
        }
        self.wall(b, 6.0, w, false);
    }

    fn condenser(&mut self, i: &Item) {
        let b = i.bounds();
        let w = 9.0;
        let inner = [b[0] + w, b[1] + w, b[2] - w, b[3] - w];
        let steam = i.kind == Condenser;
        self.cavity(b, 6.0);
        let pts: Vec<V2> = i.sockets().map(|s| s.at).collect();
        let (hot, cold) = (pts[2], pts[3]);
        if self.fluid(i.id, inner, 0.0) {
        } else if let Some((p, _)) = self.run {
            if steam {
                let load = (p.steam / p.spec.steam).clamp(0.0, 1.2) as f32;
                let dense = (load.sqrt() * 0.75 + (p.condenser.s.p as f32 - 0.1).max(0.0) * 0.6).min(1.0);
                let part = (p.condenser.water() / (0.19 * p.spec.steam) * 0.24).clamp(0.02, 0.6) as f32;
                let y = inner[3] - part * (inner[3] - inner[1]);
                self.block(inner, 0.0, 0.0, 0.0, [1.0; 4], [MIST, if self.real() { dense * 0.62 } else { dense }, if self.real() { 0.7 * load } else { 0.0 }, self.time * 6.0 * load.max(0.1)], [inner[1], y]);
                self.block(inner, 0.0, 0.0, y, [1.0; 4], [WATER, 0.0, 0.0, 0.0], [0.0; 2]);
            } else {
                let warm = ((p.vessel.s.t - 25.0) / 60.0).clamp(0.0, 1.0) as f32;
                self.block(inner, 0.0, 0.0, 0.0, [1.0; 4], [WATER, warm * 0.6, 0.0, 0.0], [0.0; 2]);
            }
        }
        // Wezownica od zimnego do goracego przylacza.
        let snake = snake(i);
        let (t0, t1, move_) = self.coolant();
        let (t0, t1, move_) = if self.check.top { (t1, t0, -move_) } else { (t0, t1, move_) };
        if self.real() { return self.shell(i, (t0, t1, move_)) }
        if let Some(mat) = self.lane((i.id, 1), |_| 0.0) {
            self.wall(b, 6.0, w, false);
            return self.tube(&snake, 18.0, mat, 1.0);
        }
        self.tube(&snake, 18.0, [GRADIENT, t0, t1, move_], 1.0);
        self.wall(b, 6.0, w, false);
        // Rurka przechodzi przez sciane.
        for q in [cold, hot] {
            let d = if i.flip { -1.0 } else { 1.0 };
            let t = if q == cold { t0 } else { t1 };
            self.tube(&[[q[0] - 14.0 * d, q[1]], q], 18.0, [GRADIENT, t, t, move_], 1.0);
        }
    }

    /// Skraplacz w przekroju: komora wodna przy przylaczach, a od niej rzedy poziomych rurek.
    fn shell(&mut self, i: &Item, (t0, t1, m): (f32, f32, f32)) {
        let b = i.bounds();
        let d = if i.flip { -1.0 } else { 1.0 };
        let Shell { near, far, y0, y1, mid, .. } = Shell::new(i);
        let box_ = |x: f32, w: f32| [x.min(x + w), x.max(x + w)];
        let parts = ducts(i);
        let mats: Vec<[f32; 4]> = parts.iter().enumerate().map(|(k, q)| {
            let [a, z] = q.warm.map(|u| t0 + (t1 - t0) * u);
            self.lane((i.id, 3 + k as u8), |_| 0.0).unwrap_or([GRADIENT, a, z, m * q.pace])
        }).collect();
        let first = self.p.shapes.len();
        for k in 3..parts.len() { self.straw(&parts[k].pts, parts[k].w + 3.0, mats[k]) }
        for k in 0..3 { self.contents(&parts[k].pts, parts[k].w, mats[k], 1.0) }
        let (c, t) = (box_(near, -d * 21.0), box_(far, d * 14.0));
        let steel = [STEEL, 0.0, 0.0, 0.0];
        for x in [box_(near - d * 21.0, -d * 4.0), box_(far + d * 14.0, d * 4.0)] {
            self.slab([x[0], y0 - 10.0, x[1], y1 + 10.0], 0.0, hex(0x9AA5B0), steel);
        }
        for x in [c, t] {
            self.slab([x[0], y0 - 10.0, x[1], y0 - 6.0], 0.0, hex(0x9AA5B0), steel);
            self.slab([x[0], y1 + 6.0, x[1], y1 + 10.0], 0.0, hex(0x9AA5B0), steel);
        }
        self.slab([c[0], mid - 2.0, c[1], mid + 2.0], 0.0, hex(0x9AA5B0), steel);
        self.wall(b, 6.0, 9.0, false);
        self.sealed(first);
    }

    /// Temperatury wody chlodzacej na skali barw i przesuniecie wzoru.
    fn coolant(&self) -> (f32, f32, f32) {
        let Some((p, m)) = self.run else { return (0.0, 0.0, 0.0) };
        // Tu liczy sie roznica kilkunastu stopni, wiec skala jest wlasna, ale nie siega czerwieni goracej wody z reaktora.
        let k = |t: f64| ((t - 22.0) / 34.0 * 0.42).clamp(0.02, 0.42) as f32;
        (k(p.basin), k(p.outlet()), m.cooling)
    }

    /// Rura: scianka, zawartosc i ruch.
    fn tube(&mut self, pts: &[V2], w: f32, mat: [f32; 4], fade: f32) {
        let wall = if self.look == Look::Edit { 1.8 * self.ui / self.zoom } else { 3.0 };
        let steel = alpha(self.steel(), fade);
        let stuff = if self.look == Look::Real { STEEL } else { 0.0 };
        let void = if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        let joints = |s: &mut Self, w: f32, c: Col, mat: [f32; 4]| {
            for q in &pts[1..pts.len() - 1] {
                s.block([q[0] - w / 2.0, q[1] - w / 2.0, q[0] + w / 2.0, q[1] + w / 2.0], w * 0.3, 0.0, 0.0, c, mat, [0.0; 2]);
            }
        };
        if self.look != Look::Edit {
            // Cien pod rura: widac, ktora biegnie z przodu.
            if self.real() { self.ribbon(pts, w, w + 2.0 * wall + 12.0, [0.0, 0.0, 0.0, 0.55], [SHADE, 0.0, 0.0, 0.0]) }
            self.ribbon(pts, w, w + 2.0 * wall, steel, [stuff, 0.0, 0.0, 0.0]);
            self.ribbon(pts, w, w, self.hollow(), void);
            return self.contents(pts, w, mat, fade);
        }
        for s in pts.windows(2) {
            self.bar(s[0], s[1], w + 2.0 * wall, steel, [stuff, 0.0, 0.0, 0.0]);
        }
        joints(self, w + 2.0 * wall, steel, [stuff, 0.0, 0.0, 0.0]);
        for s in pts.windows(2) {
            self.bar(s[0], s[1], w, self.hollow(), void);
        }
        joints(self, w, self.hollow(), void);
        for s in pts.windows(2) {
            self.dashed(s[0], s[1], alpha(LINE, 0.45));
        }
    }

    /// Rura o osi `pts` z okraglymi kolankami, rysowana jedna ciagla wstega szerokosci `wide`. `w` to srednica rury.
    fn ribbon(&mut self, pts: &[V2], w: f32, wide: f32, col: Col, mat: [f32; 4]) {
        let (way, total) = bends(pts, w);
        // Kazda rura ma inny kawalek wzoru.
        let own = (pts[0][0] * 1.7 + pts[0][1] * 3.1) % 900.0;
        for b in way {
            let (from, to) = (b.done, b.done + b.len);
            let mut m = mat;
            if mat[0] == GRADIENT { for (k, u) in [(1, from), (2, to)] { m[k] = mat[1] + (mat[2] - mat[1]) * u / total.max(1.0) } }
            // Bez wzoru kawalki moga na siebie zachodzic, wiec na laczeniach nie widac kresek.
            let lap = if mat[0] == 0.0 { 0.8 / self.zoom } else { 0.0 };
            if b.r == 0.0 { self.bar(b.at(-lap, 0.0), b.at(b.len + lap, 0.0), wide, col, m) } else {
                let mid = self.at(b.a);
                self.p.push(Shape { ab: [mid[0], mid[1], b.d[0], b.d[1]], geo: [8.0, wide * self.zoom, 0.0, b.r * self.zoom], col, alt: [0.0; 4], mat: m });
            }
            self.p.shapes.last_mut().unwrap().alt = [from, own, 0.0, 1.0];
        }
    }

    /// To, co plynie w rurze.
    fn contents(&mut self, pts: &[V2], w: f32, mat: [f32; 4], fade: f32) {
        if mat[0] == 0.0 {
            return;
        }
        self.ribbon(pts, w, w, [1.0, 1.0, 1.0, fade], mat);
    }

    /// Ile pary jest w rurze (0..1). Za turbina jest tylko ta, ktora wlasnie plynie, a przed nia ta, ktora trzyma cisnienie.
    fn steam_in(&self, role: Role) -> f32 {
        let Some((p, _)) = self.run else { return 1.0 };
        let flow = ((p.steam - p.around) / p.spec.steam.max(1.0e-6)).clamp(0.0, 1.0) as f32;
        let k = match role {
            Role::Exhaust => flow.sqrt(),
            Role::Main => flow.sqrt().max(((p.vessel.s.p - 1.1) / (0.3 * p.spec.pressure).max(0.5)).clamp(0.0, 1.0) as f32),
            _ => 1.0,
        };
        if k < 0.08 { 0.0 } else { k }
    }

    /// Co plynie w rurze: material, barwa na poczatku i na koncu oraz ruch.
    fn stuff(&self, role: Role, span: [f32; 2]) -> [f32; 4] {
        let steam = self.steam_in(role);
        match self.run {
            None => [0.0; 4],
            Some((p, m)) => {
                // Predkosc dla gazu: komorki siatki na klatke.
                let fast = |n: usize| (m.speed[n] * self.zoom / 120.0).min(4.0);
                let warm = warmth;
                let (t0, t1, move_) = self.coolant();
                match role {
                    Role::Main if steam > 0.0 => [STEAM, 1.0, fast(0), m.main],
                    Role::Exhaust if steam > 0.0 => [STEAM, 0.1, fast(1), m.exhaust],
                    Role::Bypass if p.bypass > 0.01 => [STEAM, 1.0, fast(2), m.bypass],
                    Role::Relief if p.relief > 0.02 => [STEAM, 1.0, fast(3), m.relief],
                    Role::Feed => {
                        // Podgrzewacze sa za pompa: przed nia woda jest jeszcze zimna.
                        let (a, b) = (warm(p.condenser.s.t), warm(p.feed_temp));
                        let at = |u: f32| a + (b - a) * (2.0 * u - 1.0).max(0.0);
                        [GRADIENT, at(span[0]), at(span[1]), m.feed]
                    },
                    Role::Cold => [GRADIENT, t0, t0, move_],
                    Role::Hot => [GRADIENT, t1, t1, move_],
                    Role::PoolOut => [GRADIENT, warm(p.vessel.s.t) * 3.0, warm(p.vessel.s.t) * 3.0, m.feed],
                    Role::PoolIn => [GRADIENT, warm(p.coil) * 3.0, warm(p.coil) * 3.0, m.feed],
                    Role::Injection => [GRADIENT, 0.0, 0.0, m.injection],
                    Role::Reserve => [GRADIENT, 0.0, 0.0, m.reserve],
                    Role::HotLeg | Role::ColdLeg | Role::Surge => {
                        let (hot, cold, move_, gas) = self.legs();
                        if gas && role != Role::Surge { [STEAM, 0.8, fast(4), move_] } else {
                            let t = if role == Role::ColdLeg { cold } else { hot };
                            [GRADIENT, t, t, if role == Role::Surge { 0.0 } else { move_ }]
                        }
                    }
                    _ => [0.0; 4],
                }
            }
        }
    }

    fn pipe(&mut self, id: u32, pts: &[V2], role: Role, fwd: bool) {
        if pts.len() < 2 {
            return;
        }
        let first = self.p.shapes.len();
        let mut pts = pts.to_vec();
        if !fwd {
            pts.reverse();
        }
        let steam = self.steam_in(role);
        let mat = self.stuff(role, self.check.span(id));
        let w = pipe_width(role);
        self.tube(&pts, w, [0.0; 4], 1.0);
        let own = self.lane((id, 2), |l| l.head);
        self.contents(&pts, w, own.unwrap_or(mat), if own.is_some() { 1.0 } else { steam });
        if own.is_none() && matches!(role, Role::HotLeg | Role::ColdLeg) && mat[0] == GRADIENT { self.foam(&pts, w, mat[3]) }
        if let Some(q) = self.plan.pipes.iter().find(|q| q.id == id) {
            let plan = self.plan;
            for (e, start) in [(q.from, fwd), (q.to, !fwd)] {
                let Some((i, m)) = plan.item(e.0).and_then(|i| Some((i, mouth(plan, i, e.1)?))) else { continue };
                // Na schemacie w scianie widac tu wezownice i rurki, ktore maja wlasna srednice.
                if !self.real() && matches!((i.kind, e.1), (Boiler, 3 | 4) | (Condenser | Exchanger, 2 | 3)) { continue }
                self.port(id, m, start, w, mat, steam)
            }
        }
        if !self.real() {
            return;
        }
        self.aside(first);
        let first = self.p.shapes.len();
        // Kolnierze na koncach i co kilka metrow.
        for s in pts.windows(2) {
            let len = (s[0][0] - s[1][0]).abs() + (s[0][1] - s[1][1]).abs();
            let d = [(s[1][0] - s[0][0]) / len.max(0.1), (s[1][1] - s[0][1]) / len.max(0.1)];
            for k in 1..(len / 110.0) as usize + 1 {
                let u = len * k as f32 / ((len / 110.0).floor() + 1.0);
                self.flange([s[0][0] + d[0] * u, s[0][1] + d[1] * u], d, w - 3.0);
            }
        }
        for (a, b) in [(pts[0], pts[1]), (pts[pts.len() - 1], pts[pts.len() - 2])] {
            let len = (a[0] - b[0]).abs() + (a[1] - b[1]).abs();
            let d = [(b[0] - a[0]) / len.max(0.1), (b[1] - a[1]) / len.max(0.1)];
            self.flange([a[0] + d[0] * 2.5, a[1] + d[1] * 2.5], d, w);
        }
        if role == Role::Relief {
            // Bełkotka w basenie: para wychodzi szeroko, wiec skrapla sie w wodzie.
            let q = pts[pts.len() - 1];
            self.slab([q[0] - 26.0, q[1] - 4.0, q[0] + 26.0, q[1] + 5.0], 4.0, hex(0x9AA5B0), BEHIND);
        }
        self.aside(first);
    }

    /// Rury biegna przed reszta albo za nia: para je oplywa, wiec nie dziela przestrzeni na zamkniete komory.
    fn aside(&mut self, first: usize) {
        for s in &mut self.p.shapes[first..] {
            if s.geo[0] < 2.0 || s.geo[0] == 8.0 || s.geo[0] == 10.0 { s.alt[2] = 1.0 }
        }
    }

    /// Hel, para albo pustka w rurkach i komorach wymiennika nie miesza sie z para obok nich i nie ucieka przez sciane.
    fn sealed(&mut self, first: usize) {
        for s in &mut self.p.shapes[first..] {
            if s.mat[0] == FLUID { s.alt[2] = 2.0 }
        }
    }

    /// Pompa z wirnikiem albo zawor z zasuwa: tak, jak wygladaja, a nie jak na schemacie.
    /// Srodek pompy. Ta, ktora lapie pare albo powietrze, drzy.
    fn shaken(&self, i: &Item) -> V2 {
        let c = i.center();
        let g = self.run.map_or(0.0, |(p, _)| p.choking(i.id)) as f32;
        if i.kind != Pump || g < 0.05 { return c }
        [c[0] + 1.8 * g * (self.time * 61.0).sin(), c[1] + 1.8 * g * (self.time * 47.0).sin()]
    }
    /// Na ile otwarty jest zawor.
    fn open(&self, id: u32, role: Role) -> f32 {
        let Some((p, m)) = self.run else { return 1.0 };
        match role {
            Role::Main => 1.0 - p.closed as f32,
            Role::Suction => p.rocket.valve as f32,
            Role::Bypass => p.bypass as f32,
            Role::Relief => p.relief as f32,
            Role::Injection => p.backup.line(id).map_or(0.0, |n| m.lines[n % 4][2]),
            Role::Reserve => p.backup.on[Source::Tank as usize] as u8 as f32,
            _ => 1.0,
        }.clamp(0.0, 1.0)
    }
    fn machine(&mut self, i: &Item) {
        let Some((p, m)) = self.run else { return };
        let c = self.shaken(i);
        let u = DIRS[i.rot as usize % 4];
        // Naped zawsze stoi u gory, a przy pionowej rurze z prawej.
        let n = if u[0] != 0.0 { [0.0, -1.0] } else { [1.0, 0.0] };
        let role = self.check.gear(i.id).0;
        let pt = |a: f32, b: f32| [c[0] + u[0] * a + n[0] * b, c[1] + u[1] * a + n[1] * b];
        let steel = [STEEL, 0.0, 0.0, 0.0];
        let status = |s: &mut Self, at: V2, on: bool| {
            let (col, k) = if on { (hex(0x5CFF8A), 3.0) } else { (hex(0xFF4A3A), 1.6) };
            s.lamp([at[0] - 2.5, at[1] - 2.5, at[0] + 2.5, at[1] + 2.5], col, k);
        };
        let disc = |s: &mut Self, r: f32, col: Col, mat: [f32; 4]| {
            let q = s.at(c);
            s.p.push(Shape { ab: [q[0], q[1], q[0], q[1]], geo: [7.0, r * s.zoom, 0.0, 0.0], col, alt: [0.0; 4], mat });
        };
        if i.kind == Pump {
            let r = i.size[0] * 0.5 * (0.75 + 0.25 * i.power.min(1.6));
            // Kazda pompa ma wlasny wirnik i lampke.
            let own = p.pumps.iter().position(|x| x.id == i.id);
            let line = p.backup.line(i.id);
            let (turn, live) = own.map(|n| (m.wheels[n % 12], p.running(n))).or(line.map(|n| (m.lines[n % 4][0], p.backup.lines[n].on))).unwrap_or((0.0, false));
            // Silnik z zebrami i sprzegielko.
            self.bar(pt(0.0, r - 2.0), pt(0.0, r + 7.0), 12.0, self.steel(), steel);
            self.bar(pt(0.0, r + 6.0), pt(0.0, r + 30.0), 28.0, hex(0x3F6E86), steel);
            for k in 0..4 {
                let y = r + 10.0 + 5.0 * k as f32;
                self.bar(pt(0.0, y), pt(0.0, y + 1.2), 28.0, hex(0x24424F), [0.0; 4]);
            }
            disc(self, r + 2.0, self.steel(), steel);
            // W srodku jest to, co dochodzi rura ssaca.
            let gear = self.check.gear(i.id).1;
            let near = self.plan.pipes.iter().find(|q| { let e = (i.id, !gear as usize); q.from == e || q.to == e });
            let (wet, warm) = near.and_then(|q| Some(self.fluid?.lanes.get(&(q.id, 2))?.strip.end(true))).unwrap_or((1.0, 0.0));
            disc(self, r - 5.0, [1.0; 4], [WHEEL, turn, wet, warm]);
            for a in [-r - 1.0, r + 1.0] {
                self.flange(pt(a, 0.0), u, pipe_width(role));
            }
            // Pompa wtrysku, ktora czeka w gotowosci, ma zolta lampke; czerwona znaczy, ze nie ruszy.
            if line.is_some_and(|n| !live && p.able(n)) { let at = pt(9.0, r + 26.0); self.lamp([at[0] - 2.5, at[1] - 2.5, at[0] + 2.5, at[1] + 2.5], hex(0xFFD23F), 2.4) } else { status(self, pt(9.0, r + 26.0), live) }
            return;
        }
        let open = self.open(i.id, role);
        let w = pipe_width(role);
        let l = i.size[0] * 0.5;
        // Korpus: krotka rura z ta sama zawartoscia, przegrodzona zasuwa.
        self.bar(pt(-l, 0.0), pt(l, 0.0), w + 6.0, self.steel(), steel);
        self.bar(pt(-l * 0.6, 0.0), pt(l * 0.6, 0.0), w + 14.0, self.steel(), steel);
        self.bar(pt(-l, 0.0), pt(l, 0.0), w, self.hollow(), [HOLLOW, 0.0, 0.0, 0.0]);
        let live = match role {
            Role::Main => Some((0, m.main, p.steam > 1.0)),
            Role::Bypass => Some((2, m.bypass, true)),
            Role::Relief => Some((3, m.relief, true)),
            _ => None,
        };
        if self.fluid.is_some() {
            // Para stoi az do samej zasuwy, a za nia plynie to, co jest w nastepnej rurze.
            let s = if self.check.gear(i.id).1 { 1.0 } else { -1.0 };
            for (end, a, b) in [(0, -l, 0.0), (1, 0.0, l)] {
                let e = (i.id, if s > 0.0 { end } else { 1 - end });
                let Some(q) = self.plan.pipes.iter().find(|q| q.from == e || q.to == e) else { continue };
                let Some(mat) = self.lane((q.id, 2), |c| if end == 0 { (c.head + c.len - l).max(0.0) } else { c.head }) else { continue };
                self.contents(&[pt(a * s, 0.0), pt(b * s, 0.0)], w, mat, 1.0);
            }
        } else if let Some((k, phase, true)) = live {
            if open > 0.02 {
                let s = if self.check.gear(i.id).1 { 1.0 } else { -1.0 };
                self.contents(&[pt(-l * s, 0.0), pt(l * s, 0.0)], w, [STEAM, 1.0, (m.speed[k] * self.zoom / 120.0).min(4.0), phase], 1.0);
            }
        }
        let h = w / 2.0 + 7.0;
        self.bar(pt(0.0, h - 2.0), pt(0.0, h + 14.0), 20.0, self.steel(), steel);
        if open < 0.98 {
            self.bar(pt(0.0, w / 2.0 + 2.0), pt(0.0, w / 2.0 - w * (1.0 - open)), 8.0, hex(0xB9C4CE), steel);
        }
        if i.kind == Relief {
            // Sprezyna trzyma zawor zamkniety.
            self.bar(pt(0.0, h + 14.0), pt(0.0, h + 34.0 - 7.0 * open), 13.0, [1.0; 4], [COPPER, 0.0, 0.0, 0.0]);
            self.bar(pt(0.0, h + 34.0 - 7.0 * open), pt(0.0, h + 39.0 - 7.0 * open), 20.0, self.steel(), steel);
        } else {
            // Wrzeciono wysuwa sie, gdy zasuwa idzie w gore; na nim kolo.
            let y = h + 16.0 + 12.0 * open;
            self.bar(pt(0.0, h + 14.0), pt(0.0, y + 3.0), 4.0, hex(0xC9D2DA), steel);
            self.bar(pt(0.0, y), pt(0.0, y + 5.0), 30.0, hex(0xB8402E), steel);
        }
        status(self, pt(0.0, h + 7.0), open > 0.05);
    }

    /// Pompa albo zawor. `ghost`: kolor podgladu.
    pub fn gear(&mut self, i: &Item, ghost: Option<Col>) {
        if self.real() && ghost.is_none() {
            let first = self.p.shapes.len();
            self.machine(i);
            return self.aside(first);
        }
        let c = self.shaken(i);
        let u = DIRS[i.rot as usize % 4];
        let u = if i.flip { [-u[0], -u[1]] } else { u };
        let n = [-u[1], u[0]];
        let role = self.check.gear(i.id).0;
        let line = ghost.unwrap_or(LINE);
        let s = 1.8 * self.ui;
        let q = self.at(c);
        let z = self.zoom;
        let pt = |a: f32, b: f32| [q[0] + (u[0] * a + n[0] * b) * z, q[1] + (u[1] * a + n[1] * b) * z];
        let body = match self.look {
            Look::Edit => FIELD,
            Look::Blocks => hex(0x13244A),
            Look::Real => hex(0x4A5663),
        };
        match i.kind {
            Pump => {
                let r = i.size[0] * 0.5 * (0.75 + 0.25 * i.power.min(1.6));
                self.p.disc(q[0], q[1], r * z, body);
                self.p.ring(q[0], q[1], r * z, s, line);
                let line = self.run.and_then(|(p, _)| p.backup.line(i.id));
                let live = self.run.map_or(1.0, |(p, m)| p.pumps.iter().position(|x| x.id == i.id).map(|n| m.spins[n % 12]).or(line.map(|n| m.lines[n % 4][1])).unwrap_or(0.0));
                // Pompa wtrysku, ktora nie ruszy, jest czerwona.
                let rest = if self.run.is_some_and(|(p, _)| line.is_some_and(|n| !p.able(n))) { hex(0xC0453F) } else { hex(0x4A5A7A) };
                let c = ghost.unwrap_or(blend(rest, ACCENT, live.clamp(0.0, 1.0)));
                let k = r * 0.62;
                self.p.tri(pt(k, 0.0), pt(-k * 0.6, k * 0.85), pt(-k * 0.6, -k * 0.85), 0.0, c);
            }
            _ => {
                let open = self.open(i.id, role);
                let (l, h) = (i.size[0] * 0.44, i.size[1] * 0.55);
                self.p.tri(pt(-l, h), pt(-l, -h), pt(0.0, 0.0), 0.0, body);
                self.p.tri(pt(l, h), pt(l, -h), pt(0.0, 0.0), 0.0, body);
                let shade = if self.run.is_some() { blend(hex(0x4A5A7A), ACCENT, open) } else { line };
                if self.run.is_some() {
                    self.p.tri(pt(-l, h), pt(-l, -h), pt(0.0, 0.0), 0.0, alpha(shade, 0.85));
                    self.p.tri(pt(l, h), pt(l, -h), pt(0.0, 0.0), 0.0, alpha(shade, 0.85));
                }
                self.p.tri(pt(-l, h), pt(-l, -h), pt(0.0, 0.0), s, line);
                self.p.tri(pt(l, h), pt(l, -h), pt(0.0, 0.0), s, line);
                if i.kind == Relief {
                    // Sprezyna zaworu bezpieczenstwa.
                    self.p.line(pt(0.0, 0.0), pt(0.0, -h * 1.5), s, line);
                    for k in 0..3 {
                        let y = -h * (0.7 + 0.3 * k as f32);
                        self.p.line(pt(-6.0, y), pt(6.0, y - 3.0), s, line);
                    }
                }
            }
        }
    }

    fn tower(&mut self, i: &Item) {
        let b = i.bounds();
        let edge = b[1] + i.size[1] * 0.84;
        let shell = [b[0] + 8.0, b[1], b[2] - 8.0, edge];
        let hyper = |s: &Self, b: [f32; 4], col: Col, mat: [f32; 4], stroke: f32| {
            let (p, q) = (s.at([b[0], b[1]]), s.at([b[2], b[3]]));
            Shape { ab: [p[0], p[1], q[0], q[1]], geo: [6.0, 0.0, stroke * s.zoom, 0.0], col, alt: [0.0; 4], mat }
        };
        let spray = i.socket(0).at[1];
        if self.look == Look::Edit {
            self.p.push(hyper(self, shell, hex(0x2A5DB4), [0.0; 4], 6.0));
            self.p.push(hyper(self, shell, LINE, [0.0; 4], 1.8 * self.ui / self.zoom));
        } else {
            let c = if self.look == Look::Real { hex(0xB9B7AE) } else { hex(0x7587A8) };
            self.p.push(hyper(self, shell, c, [STONE, 0.0, 0.0, 0.0], 0.0));
            self.p.push(hyper(self, [shell[0] + 9.0, shell[1] - 1.0, shell[2] - 9.0, shell[3]], self.hollow(), [if self.real() { HOLLOW } else { 0.0 }, 0.0, 0.0, 0.0], 0.0));
            if let Some((mat, at)) = self.vat(i.id) {
                let mut s = hyper(self, [shell[0] + 9.0, shell[1] - 1.0, shell[2] - 9.0, shell[3]], [1.0; 4], mat, 0.0);
                s.alt = [at[0], at[1], 0.0, 0.0];
                self.p.push(s);
            } else if let (false, Some((p, _))) = (self.real(), self.run) {
                // Na schemacie tak samo: para od zraszacza az po wylot.
                let load = p.plume() as f32;
                let mut s = hyper(self, [shell[0] + 9.0, shell[1] - 1.0, shell[2] - 9.0, shell[3]], [1.0; 4], [MIST, 0.8 * load.min(1.0), 0.0, self.time * 6.0 * load.max(0.1)], 0.0);
                s.alt = [shell[1], spray, 0.0, 0.0];
                self.p.push(s);
            }
            if let (true, Some((p, _)), None) = (self.real(), self.run, self.fluid) {
                // Para wznosi sie z kropel przez cala szerokosc plaszcza.
                let load = p.plume() as f32;
                let mut s = hyper(self, [shell[0] + 9.0, shell[1] - 1.0, shell[2] - 9.0, shell[3]], [1.0; 4], [MIST, 0.75 * load, -0.55 * load.sqrt(), 0.0], 0.0);
                s.alt = [shell[1] - 60.0, spray + 40.0, 0.0, 0.0];
                self.p.push(s);
            }
        }
        let cx = i.center()[0];
        let half = i.size[0] * 0.27;
        {
            // Rura z goraca woda dochodzi az do rozdzielacza.
            let s = i.socket(0).at;
            let (_, hot, m) = self.coolant();
            let plain = if self.look == Look::Edit { [0.0; 4] } else { [GRADIENT, hot, hot, m] };
            let first = self.p.shapes.len();
            let own = self.plan.pipes.iter().find(|p| [p.from, p.to].contains(&(i.id, 0))).and_then(|p| self.lane((p.id, 2), |l| l.head + l.len));
            self.tube(&[s, [cx - s_side(s[0], cx) * half * 0.9, spray]], pipe_width(Role::Hot), own.unwrap_or(plain), 1.0);
            if self.real() { self.aside(first) }
        }
        self.bar([cx - half, spray], [cx + half, spray], if self.real() { 9.0 } else { 5.0 }, self.steel(), if self.real() { BEHIND } else { [0.0; 4] });
        let pool = [b[0], edge, b[2], b[3]];
        let w = 9.0;
        let inner = [b[0] + w, edge, b[2] - w, b[3] - w];
        self.cavity(pool, 0.0);
        if self.fluid(i.id, inner, 0.0) {
        } else if let Some((p, m)) = self.run {
            let (_, hot, _) = self.coolant();
            let flow = p.cooling as f32;
            let y = inner[1] + 14.0;
            if flow > 0.03 {
                self.block([cx - half, spray + 3.0, cx + half, y], 0.0, 0.0, 0.0, [1.0; 4], [DROPS, hot, 0.35 * flow, m.cooling * 1.6], [spray, y]);
            }
            self.block(inner, 0.0, 0.0, y, [1.0; 4], [WATER, ((p.basin - 22.0) / 60.0).clamp(0.0, 1.0) as f32, 0.0, 0.0], [0.0; 2]);
        } else {
            self.dashed([inner[0], edge + 14.0], [inner[2], edge + 14.0], LINE);
        }
        for s in [[b[0], edge, b[0] + w, b[3]], [b[2] - w, edge, b[2], b[3]], [b[0], b[3] - w, b[2], b[3]]] {
            if self.look == Look::Edit { self.fill(s, 0.0, hex(0x2A5DB4)) } else {
                self.block(s, 0.0, 0.0, 0.0, if self.look == Look::Real { hex(0xA2A29A) } else { hex(0x7587A8) }, [STONE, 0.0, 0.0, 0.0], [0.0; 2]);
            }
            if self.look == Look::Edit { self.block(s, 0.0, 1.4 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]) }
        }
    }

    fn tank(&mut self, i: &Item) {
        let b = i.bounds();
        self.cavity(b, 14.0);
        if self.fluid(i.id, [b[0] + 7.0, b[1] + 7.0, b[2] - 7.0, b[3] - 7.0], 8.0) {
        } else if let Some((p, _)) = self.run {
            let top = crate::flow::shelf(i, p);
            self.block([b[0] + 7.0, b[1] + 7.0, b[2] - 7.0, b[3] - 7.0], 8.0, 0.0, b[1] + top * i.size[1], [1.0; 4], [WATER, 0.0, 0.0, 0.0], [0.0; 2]);
        } else {
            self.dashed([b[0] + 7.0, b[1] + 24.0], [b[2] - 7.0, b[1] + 24.0], LINE);
        }
        self.wall(b, 14.0, 7.0, false);
    }

    /// Czy urzadzenie awaryjne nie jest zalane ani wylaczone, ile mu zostalo i czy akurat pracuje.
    fn unit(&self, i: &Item) -> (bool, f32, bool) {
        let Some((p, _)) = self.run else { return (true, 1.0, false) };
        let Some(u) = p.backup.units.iter().find(|u| u.id == i.id) else { return (false, 0.0, false) };
        let fine = !u.wet && u.left > 0.0 && p.backup.on[u.kind as usize];
        let busy = match u.kind {
            Source::Diesel => p.lost && p.ac(),
            Source::Battery => p.dark && p.dc(),
            Source::Tank => p.backup.gush > 0.0,
            Source::Filter => p.hatch,
        };
        (fine, if u.wet { 0.0 } else { u.left as f32 }, fine && busy)
    }
    /// Lampka stanu: zielona, zolta przy pracy, czerwona po zalaniu.
    fn sign(&mut self, at: V2, fine: bool, busy: bool) {
        if self.run.is_none() { return }
        let c = if !fine { hex(0xF0524A) } else if busy { ACCENT } else { hex(0x3FCB7C) };
        let b = [at[0] - 4.0, at[1] - 4.0, at[0] + 4.0, at[1] + 4.0];
        if self.real() { self.slab(b, 0.0, c, [LAMP, if fine { 5.0 } else { 0.6 }, 0.0, 0.0]) } else { self.fill(b, 4.0, c) }
    }
    fn diesel(&mut self, i: &Item) {
        let b = i.bounds();
        let (w, h) = (i.size[0], i.size[1]);
        let (fine, _, busy) = self.unit(i);
        let metal = if self.real() { BEHIND } else { [0.0; 4] };
        let steel = self.steel();
        // Komin silnika.
        self.slab([b[0] + 0.16 * w, b[1] - 0.35 * h, b[0] + 0.16 * w + 8.0, b[1] + 4.0], 0.0, steel, metal);
        self.cavity(b, 5.0);
        let shake = if busy { (self.time * 40.0).sin() * 0.7 } else { 0.0 };
        let y = b[3] - 0.16 * h + shake;
        // Blok silnika z cylindrami, wal i pradnica.
        let body = if self.look == Look::Edit { hex(0x2A5DB4) } else { hex(0x5F7F4E) };
        self.slab([b[0] + 0.1 * w, y - 0.36 * h, b[0] + 0.58 * w, y], 2.0, body, metal);
        for n in 0..4 {
            let x = b[0] + (0.13 + 0.115 * n as f32) * w;
            let up = if busy { 2.0 * (self.time * 20.0 + n as f32 * 1.6).sin() } else { 0.0 };
            self.slab([x, y - 0.52 * h + up, x + 0.08 * w, y - 0.34 * h], 1.0, steel, metal);
        }
        self.slab([b[0] + 0.58 * w, y - 0.22 * h, b[0] + 0.66 * w, y - 0.14 * h], 0.0, steel, metal);
        let g = [b[0] + 0.66 * w, y - 0.38 * h, b[0] + 0.9 * w, y];
        if self.look == Look::Edit { self.fill(g, 3.0, LINE) } else { self.slab(g, 3.0, [1.0; 4], [COPPER, 0.0, 0.0, 0.0]) }
        self.wall(b, 5.0, 5.0, false);
        self.sign([b[2] - 13.0, b[1] + 13.0], fine, busy);
    }
    fn battery(&mut self, i: &Item) {
        let b = i.bounds();
        let (fine, left, busy) = self.unit(i);
        self.cavity(b, 5.0);
        // Rzedy ogniw: tyle swieci, ile zostalo pradu.
        let (n, m) = (((i.size[0] - 16.0) / 13.0).max(2.0) as usize, ((i.size[1] - 24.0) / 17.0).max(1.0) as usize);
        let (cw, ch) = ((i.size[0] - 16.0) / n as f32, (i.size[1] - 24.0) / m as f32);
        for k in 0..n * m {
            let (x, y) = (b[0] + 8.0 + (k % n) as f32 * cw, b[3] - 8.0 - (k / n + 1) as f32 * ch);
            let on = (k as f32 + 0.5) / ((n * m) as f32) < left;
            let c = if self.look == Look::Edit { LINE } else if on { hex(0x3FCB7C) } else { hex(0x33424F) };
            self.slab([x + 1.5, y + 3.0, x + cw - 1.5, y + ch - 1.5], 1.0, c, if self.real() && !on { BEHIND } else { [0.0; 4] });
            self.fill([x + 0.35 * cw, y + 1.0, x + 0.65 * cw, y + 3.0], 0.0, self.steel());
        }
        self.wall(b, 5.0, 5.0, false);
        self.sign([b[2] - 12.0, b[1] + 11.0], fine, busy);
    }
    fn filter(&mut self, i: &Item) {
        let b = i.bounds();
        let (fine, _, busy) = self.unit(i);
        let metal = if self.real() { [STEEL, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        let x = b[0] + 0.7 * i.size[0];
        let top = b[1] + 0.35 * i.size[1];
        let steel = self.steel();
        self.slab([x - 5.0, b[1], x + 5.0, top + 6.0], 0.0, steel, metal);
        let c = [b[0], top, b[2], b[3]];
        self.cavity(c, 6.0);
        if self.run.is_some() {
            self.block([c[0] + 6.0, c[1] + 6.0, c[2] - 6.0, c[3] - 6.0], 3.0, 0.0, c[1] + 0.45 * (c[3] - c[1]), [1.0; 4], [WATER, if busy { 0.4 } else { 0.0 }, 0.0, 0.0], [0.0; 2]);
        }
        // Zloze, przez ktore przechodzi gaz.
        for n in 0..3 { self.thin([c[0] + 9.0, top + 12.0 + 5.0 * n as f32], [c[2] - 9.0, top + 12.0 + 5.0 * n as f32], steel) }
        self.wall(c, 6.0, 6.0, false);
        self.sign([b[0] + 13.0, top - 7.0], fine, busy);
    }

    /// Zwykle miejsce podpisu tego elementu.
    fn label(&mut self, i: &Item) -> Option<Label> {
        if i.kind.inline() || matches!(i.kind, Core | Lid | Vessel | Wall) {
            return None;
        }
        let q = self.at([i.at[0], i.at[1]]);
        let col = if self.look == Look::Edit { alpha(LINE, 0.8) } else { hex(0xA9B8D3) };
        let text = crate::tr::tr(if i.kind == Pool && i.fuel == Fuel::Magic { "Czajnik" } else { i.kind.name() });
        let wide = self.p.width(text, 17.0 * self.ui, Weight::Medium);
        let up = q[1] - 9.0 * self.ui;
        let at = match i.kind {
            Sea => [q[0] - wide - 10.0 * self.ui, self.at([0.0, i.bounds()[3]])[1]],
            // Obok wylotu, zeby para go nie zaslaniala.
            Tower => [self.at([i.at[0] + 0.19 * i.size[0] - 8.0, 0.0])[0] - wide, q[1] + 16.0 * self.ui],
            // Po lewej stronie wisi mapa rdzenia, wiec podpis stoi przy prawej krawedzi.
            Containment if self.look != Look::Edit => [self.at([i.at[0] + i.size[0], 0.0])[0] - wide, up],
            // Dzwon rozszerza sie ku wylotowi, wiec podpis stoi nad krawedzia, a nie nad gardziela.
            Nozzle => [self.at([if i.flip { i.at[0] } else { i.at[0] + i.size[0] }, 0.0])[0] - if i.flip { 0.0 } else { wide }, up],
            // Nad skraplaczem wchodza dwie rury: podpis stoi miedzy nimi a krawedzia.
            Condenser => [self.at([i.at[0] + if i.flip { 0.0 } else { 0.5 * i.size[0] }, 0.0])[0], up],
            // Nad wytwornica srodkiem idzie rura z para, wiec podpis konczy sie przed nia.
            Boiler => [self.at([i.at[0] + 0.5 * i.size[0] - 20.0, 0.0])[0] - wide, up],
            _ => [q[0], up],
        };
        Some(Label { text, at, body: self.frame(i.bounds()), col })
    }

    pub fn background(&self) -> Col {
        match self.look {
            Look::Edit => FIELD,
            Look::Blocks if self.plan.space() => hex(0x05070F),
            Look::Blocks if self.plan.hull.is_some() => hex(0x08283C),
            Look::Blocks => NIGHT,
            Look::Real => DARK,
        }
    }
}
