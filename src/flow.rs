//! Przeklada stan elektrowni na to, co ma byc w kazdym naczyniu i kazdej rurze na rysunku, a `fluid` to liczy.

use crate::fluid::{Dice, Fill, Flow, Form, Strip, Tank, Tap, Want, CELL, TICK};
use crate::paint::V2;
use crate::plan::{Check, Fuel, Item, Kind, Pipe, Plan, Role};
use crate::plant::Plant;
use crate::scene::{bends, curve, ducts, gap, pipe_width, radiant, risers, snake, surface, utube, warmth, Bend, Motion};
use std::collections::HashMap;
use Kind::*;

/// Tekstura, w ktorej leza obok siebie obrazy wszystkich naczyn i rur.
pub const SHEET: [usize; 2] = [2048, 512];
/// Tyle pikseli wody i pary liczy sie najwyzej; wieksze elektrownie maja wieksze piksele.
const MOST: f32 = if cfg!(target_arch = "wasm32") { 60_000.0 } else { 90_000.0 };

pub type Key = (u32, u8);

/// Pasek rury: ile jego dlugosci lezy przed przylaczem, dlugosc samej rury i czy obraz jest odwrocony.
pub struct Lane {
    pub strip: Strip,
    pub head: f32,
    pub len: f32,
    flip: bool,
}

pub struct Fluid {
    pub tanks: HashMap<Key, Tank>,
    pub lanes: HashMap<Key, Lane>,
    pub cell: f32,
    seen: (Vec<Item>, Vec<Pipe>, u32),
    dice: Dice,
    left: f32,
    /// Srednio tyle milisekund zajmuje krok; na wolnym komputerze piksele robia sie wieksze.
    cost: f32,
    rough: f32,
}
impl Default for Fluid {
    fn default() -> Self {
        Fluid { tanks: HashMap::new(), lanes: HashMap::new(), cell: CELL, seen: (vec![], vec![], 0), dice: Dice(0x2F6E_2B1), left: 0.0, cost: 0.0, rough: 1.0 }
    }
}

/// Lustro wody w basenie chlodni i w skraplaczu.
pub fn basin(t: &Item) -> f32 {
    t.at[1] + 0.84 * t.size[1] + 14.0
}
pub fn hotwell(c: &Item, p: &Plant) -> f32 {
    let part = (p.hotwell() * 0.24).clamp(0.02, 0.6) as f32;
    c.at[1] + c.size[1] - 9.0 - part * (c.size[1] - 18.0)
}

/// Stan elektrowni razem z rysunkiem.
#[derive(Clone, Copy)]
pub struct Sight<'a> {
    pub plan: &'a Plan,
    pub check: &'a Check,
    pub p: &'a Plant,
    pub m: Motion,
}

impl Sight<'_> {
    /// Na ile otwarta jest armatura w tym ciagu.
    fn open(&self, role: Role) -> f64 {
        match role { Role::Main => 1.0 - self.p.closed, Role::Suction => self.p.rocket.valve, Role::Bypass => self.p.bypass, Role::Relief => self.p.relief, _ => 1.0 }
    }
    /// Czy pompa siega wody. Obieg bez pompy na rysunku nie ma czego zasysac.
    fn primed(&self, id: u32) -> bool {
        self.p.pumps.iter().position(|x| x.id == id).is_none_or(|n| self.p.primed(n))
    }

    /// Co jest w rurze. Para dochodzi do pierwszego zamknietego zaworu, a woda do pompy, ktora siega lustra.
    pub fn flow(&self, pipe: u32) -> Flow {
        let (p, s) = (self.p, self.m.speed);
        let Some((c, k)) = self.check.chains.iter().find_map(|c| Some((c, c.pipes.iter().position(|q| q.0 == pipe)?))) else { return Flow::default() };
        let kind = |g: usize| self.plan.item(c.gear[g].0).map(|i| i.kind);
        let role = c.role;
        let shut = (0..c.gear.len()).find(|&g| matches!(kind(g), Some(Valve | Relief)) && self.open(role) < 0.015);
        let before = shut.is_none_or(|g| k <= g);
        let press = |p: f64, full: f64| ((p - 1.1) / (0.3 * full).max(0.5)).clamp(0.0, 1.0) as f32;
        let hold = press(p.vessel.s.p, p.spec.pressure);
        let level = |kind: Kind| self.plan.first(kind);
        let steam = |v: f32, d: f32| if before { Flow { v: if shut.is_some() { 0.0 } else { v }, steam: d, cream: 1.0, ..Default::default() } } else { Flow { cream: 1.0, ..Default::default() } };
        let water = |v: f32, a: f32, b: f32| Flow { v, warm: [a, b], fill: Fill::Full, ..Default::default() };
        // Rura przed pompa ma wode tylko do wysokosci lustra, chyba ze pompa ja zassie. Za pompa trzyma ja zawor zwrotny.
        let sucked = |mut f: Flow, y: Option<f32>, keeps: bool| {
            let own: Vec<usize> = (0..c.gear.len()).filter(|&g| kind(g) == Some(Pump)).collect();
            if let (Some(y), false) = (y, own.is_empty() || own.iter().any(|&g| self.primed(c.gear[g].0))) {
                f.v = 0.0;
                f.fill = if k <= own[0] { Fill::Below(y) } else if keeps { Fill::Full } else { Fill::None };
            }
            f
        };
        let (t0, t1) = coolant(p);
        match role {
            Role::Main => {
                let flow = ((p.steam - p.around) / p.spec.steam.max(1.0e-6)).clamp(0.0, 1.0) as f32;
                steam(s[0], flow.sqrt().max(hold))
            }
            Role::Bypass => steam(s[2], hold),
            Role::Relief => {
                let d = p.spec.primary.map_or(hold, |l| press(p.primary.p, l.pressure));
                let mut f = steam(s[3], d);
                // Koniec rury jest pod woda w basenie obudowy; plynaca para ja wypycha.
                if let (Some(b), true) = (level(Containment), f.v <= 1.0) { f.fill = Fill::Below(pond(b, self.plan, p)); f.warm = [((p.pool - 25.0) / 90.0).clamp(0.0, 1.0) as f32; 2] }
                f
            }
            Role::Exhaust => {
                let flow = ((p.steam - p.around) / p.spec.steam.max(1.0e-6)).clamp(0.0, 1.0) as f32;
                Flow { v: s[1], steam: if flow < 0.006 { 0.0 } else { flow.sqrt() }, cream: 0.35, ..Default::default() }
            }
            Role::Feed => {
                let (a, b) = (warmth(p.condenser.s.t), warmth(p.feed_temp));
                let n = c.pipes.len() as f32;
                let at = |u: f32| a + (b - a) * (2.0 * u - 1.0).max(0.0);
                sucked(water(s[5], at(k as f32 / n), at((k + 1) as f32 / n)), level(Condenser).map(|c| hotwell(c, p)), true)
            }
            Role::Cold => sucked(water(s[6], t0, t0), level(Tower).map(basin), false),
            Role::Hot => {
                let mut f = water(s[6], t1, t1);
                if self.dry() { (f.v, f.fill) = (0.0, Fill::None) }
                f
            }
            Role::PoolOut | Role::PoolIn => {
                let t = warmth(if role == Role::PoolOut { p.vessel.s.t } else { p.coil }) * 3.0;
                sucked(water(s[5], t, t), level(Pool).map(|b| surface(self.plan, b, p)), true)
            }
            Role::Injection => {
                let b = &self.p.backup;
                let n = c.gear.iter().find_map(|g| b.line(g.0));
                let (on, dry) = n.map_or((false, false), |n| (b.lines[n].flow > 0.0, !b.lines[n].wet()));
                let mut f = water(if on || n == Some(0) && p.hosed > 0.0 { s[7] } else { 0.0 }, 0.0, 0.0);
                // Zbiornik jest pusty: do pompy nic juz z niego nie plynie. Wode z dna obudowy bierze ona druga rura, ktorej nie rysujemy.
                let own = (0..c.gear.len()).find(|&g| kind(g) == Some(Pump));
                if dry && p.hosed == 0.0 && own.is_some_and(|g| k <= g) { (f.v, f.fill) = (0.0, Fill::None) }
                f
            }
            Role::Reserve => water(s[8], 0.0, 0.0),
            Role::HotLeg | Role::ColdLeg | Role::Surge => self.leg(role),
            Role::Suction | Role::Propellant | Role::Drive | Role::Spent => self.propellant(role, before),
            _ => Flow::default(),
        }
    }
    /// Pompy chlodzace stoja nad woda, wiec w obiegu jest powietrze.
    fn dry(&self) -> bool {
        let mut own = self.p.pumps.iter().enumerate().filter(|(_, x)| x.of == crate::plant::Circle::Cool).peekable();
        own.peek().is_some() && own.all(|(n, _)| !self.p.primed(n))
    }
    fn leg(&self, role: Role) -> Flow {
        let (p, v) = (self.p, if role == Role::Surge { 0.0 } else { self.m.speed[4] });
        if p.spec.gas.is_some() { return Flow { v, steam: 0.7, ..Default::default() } }
        let flow = p.spec.core_flow * (p.ring() + (1.0 - p.ring()) * p.spec.natural);
        let half = (p.primary.given.max(0.0) * 1000.0 / (flow * 5.7) / 2.0).min(40.0);
        let t = warmth(p.primary.t + if role == Role::ColdLeg { -half } else { half });
        let foam = if p.primary.boiling { (0.15 + 1.2 * p.primary.void as f32).min(0.9) } else { 0.0 };
        if p.primary.void > 0.6 { Flow { v, steam: 0.8, cream: 1.0, ..Default::default() } } else { Flow { v, warm: [t, t], foam, fill: Fill::Full, ..Default::default() } }
    }

    /// Przylacza naczynia: co nimi wplywa i wyplywa.
    fn taps(&self, i: &Item, wall: f32, skip: &[Role]) -> Vec<Tap> {
        let mut out = vec![];
        for q in &self.plan.pipes {
            for e in [q.from, q.to] {
                let (role, fwd) = self.check.role(q.id);
                if e.0 != i.id || role == Role::None || skip.contains(&role) { continue }
                let f = self.flow(q.id);
                if f.v.abs() < 1.0 { continue }
                let (s, w) = (i.socket(e.1), pipe_width(role));
                let deep = gap(self.plan, i, &s, w) + wall + 6.0;
                let c = [s.at[0] - s.dir[0] * deep, s.at[1] - s.dir[1] * deep];
                let half = [if s.dir[0] != 0.0 { 5.0 } else { w / 2.0 }, if s.dir[1] != 0.0 { 5.0 } else { w / 2.0 }];
                let much = f.v * w * if (e == q.to) == fwd { 1.0 } else { -1.0 };
                let wet = f.fill == Fill::Full;
                out.push(Tap {
                    r: [c[0] - half[0], c[1] - half[1], c[0] + half[0], c[1] + half[1]],
                    v: [-s.dir[0] * f.v, -s.dir[1] * f.v],
                    water: if wet { much } else { 0.0 },
                    gas: if wet { much * f.foam * 0.5 } else { much * f.steam },
                    warm: f.warm[1],
                });
            }
        }
        out
    }

    /// Naczynie, w ktorym woda wrze. Zasilajaca wchodzi przez dziurkowany pierscien, a nie jednym strumieniem: ten krecilby cala woda w kolko i lustro stawaloby na skos.
    fn ring(&self, i: &Item, wall: f32, skip: &[Role]) -> Vec<Tap> {
        self.taps(i, wall, skip).into_iter().map(|t| Tap { v: t.v.map(|v| 0.3 * v), ..t }).collect()
    }

    /// Naczynie: ksztalt, prostokat, ktory sie liczy, i to, co ma w nim byc.
    fn vat(&self, i: &Item) -> Option<(Form, [f32; 4], Want)> {
        let (p, plan, b) = (self.p, self.plan, i.bounds());
        let inset = |w: f32| [b[0] + w, b[1] + w, b[2] - w, b[3] - w];
        let round = |w: f32, r: f32| Form::Round { full: inset(w), r: (r - w).max(0.0) };
        let zone = plan.first(Core).map_or([0.0; 4], |c| c.bounds());
        let drum = |part: f32| b[3] - 9.0 - part.clamp(0.0, 1.0) * (i.size[1] - 18.0);
        Some(match i.kind {
            Vessel if !plan.pebbles() && plan.hot(i) => {
                let y = surface(plan, i, p);
                let boil = if p.spec.heavy { if p.bath.t > 100.0 { 0.3 } else { 0.0 } } else { (p.void * 1.1).clamp(0.0, 0.8) as f32 };
                let want = Want {
                    level: Some(y).filter(|_| !p.fallen),
                    warm: warmth(if p.spec.heavy { p.bath.t } else { p.water_t() }),
                    steam: if p.pressure() < 2.0 { 0.25 } else { 1.0 }, cream: 1.0, boil, zone, open: false,
                    taps: if p.spec.heavy { vec![] } else { self.ring(i, 11.0, &[]) },
                };
                (round(11.0, curve(plan, i)), inset(11.0), want)
            }
            Boiler => {
                let want = Want {
                    level: Some(drum((p.level() / p.spec.level * 0.64) as f32)), warm: warmth(p.vessel.s.t),
                    steam: if p.vessel.s.p < 2.0 { 0.25 } else { 1.0 }, cream: 1.0,
                    boil: (p.primary.given / p.spec.rated * 0.5).clamp(0.0, 0.55) as f32,
                    zone: [b[0] + 0.25 * i.size[0], b[1] + 0.42 * i.size[1], b[2] - 0.25 * i.size[0], b[1] + 0.88 * i.size[1]], open: false,
                    taps: self.ring(i, 9.0, &[Role::HotLeg, Role::ColdLeg]),
                };
                (round(9.0, curve(plan, i)), inset(9.0), want)
            }
            Pressurizer => {
                let mut taps = self.taps(i, 9.0, &[]);
                let k = p.keeper.spraying as f32;
                if k > 0.02 { taps.push(Tap { r: [b[0] + 18.0, b[1] + 18.0, b[2] - 18.0, b[1] + 24.0], v: [0.0, 90.0], water: 900.0 * k, ..Default::default() }) }
                let want = Want {
                    level: Some(drum(p.primary.level as f32)), warm: warmth(crate::steam::at_p(p.primary.p.max(1.0)).t), steam: 1.0, cream: 1.0,
                    boil: 0.25 * p.keeper.heating as f32, zone: [b[0] + 0.3 * i.size[0], b[3] - 44.0, b[2] - 0.3 * i.size[0], b[3] - 16.0], open: false, taps,
                };
                (round(9.0, curve(plan, i)), inset(9.0), want)
            }
            Condenser => {
                let load = (p.steam / p.spec.steam).clamp(0.0, 1.2) as f32;
                let coil = snake(i);
                let e = coil.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |e, q| [e[0].min(q[0]), e[1].min(q[1]), e[2].max(q[0]), e[3].max(q[1])]);
                let mut taps = self.taps(i, 9.0, &[Role::Hot, Role::Cold]);
                let gas: f32 = taps.iter().map(|t| t.gas.max(0.0)).sum();
                // Para znika przy zimnych rurkach i kapie z nich woda.
                taps.push(Tap { r: [e[0], e[1] - 6.0, (e[2]).min(b[2] - 20.0), e[3] + 12.0], v: [0.0, 20.0], water: 1500.0 * load, gas: -gas, warm: warmth(p.condenser.s.t) });
                let want = Want {
                    level: Some(hotwell(i, p)), warm: warmth(p.condenser.s.t),
                    steam: (load.sqrt() * 0.6 + (p.condenser.s.p as f32 - 0.1).max(0.0) * 0.6).min(1.0), cream: 0.25, taps, ..Default::default()
                };
                (round(9.0, 9.0), inset(9.0), want)
            }
            Exchanger => {
                let warm = ((p.vessel.s.t - 25.0) / 60.0).clamp(0.0, 1.0) as f32;
                (round(9.0, 9.0), inset(9.0), Want { level: Some(b[1]), warm: warm * 0.6, taps: self.taps(i, 9.0, &[Role::Hot, Role::Cold]), ..Default::default() })
            }
            Tower => {
                let edge = b[1] + 0.84 * i.size[1];
                let (spray, cx, half) = (i.socket(0).at[1], i.center()[0], 0.27 * i.size[0]);
                let plume = p.plume() as f32;
                let flow = if self.dry() { 0.0 } else { p.cooling as f32 };
                let mut taps = self.taps(i, 9.0, &[Role::Hot]);
                if flow > 0.03 { taps.push(Tap { r: [cx - half, spray + 4.0, cx + half, spray + 9.0], v: [0.0, 60.0], water: 3600.0 * flow, warm: coolant(p).1, ..Default::default() }) }
                if plume > 0.02 { taps.push(Tap { r: [cx - half, spray - 6.0, cx + half, spray + 30.0], gas: 6500.0 * plume.sqrt(), ..Default::default() }) }
                let shell = [b[0] + 17.0, b[1] - 1.0, b[2] - 17.0, edge];
                let form = Form::Tower { shell, edge, pool: [b[0] + 9.0, edge - 9.0, b[2] - 9.0, b[3] - 9.0] };
                let want = Want { level: Some(basin(i)), warm: ((p.basin - 22.0) / 60.0).clamp(0.0, 1.0) as f32, steam: (0.75 * plume).min(0.9), open: true, taps, ..Default::default() };
                (form, [b[0] + 9.0, shell[1], b[2] - 9.0, b[3] - 9.0], want)
            }
            Containment => {
                let y = pond(i, plan, p);
                let full = inset(16.0);
                // Liczy sie tylko dol obudowy, o dwa skoki wyzej niz woda.
                let top = (y - 45.0 - ((y - b[1]) % 120.0)).max(full[1]);
                (Form::Round { full, r: 24.0 }, [full[0], top, full[2], full[3]], Want { level: Some(y), warm: ((p.pool - 25.0) / 90.0).clamp(0.0, 1.0) as f32, taps: self.taps(i, 0.0, &[]), ..Default::default() })
            }
            Pool => {
                let magic = i.fuel == Fuel::Magic;
                let w = if magic { crate::plan::WALL } else { 16.0 };
                let full = [b[0] + w, b[1], b[2] - w, b[3] - w];
                let mut taps = self.taps(i, w, &[]);
                if p.tap && magic { let x = b[0] + 0.14 * i.size[0]; taps.push(Tap { r: [x - 5.0, b[1] + 1.0, x + 5.0, b[1] + 6.0], v: [0.0, 170.0], water: 1300.0, ..Default::default() }) }
                let y = surface(plan, i, p);
                let want = Want {
                    level: Some(if magic { y } else { y.max(b[1] + 14.0) }).filter(|_| p.level() > 0.001), warm: ((p.vessel.s.t - 30.0) / 110.0).clamp(0.0, 1.0) as f32,
                    boil: (p.void * 0.9).clamp(0.0, 0.7) as f32, zone, open: true, taps, ..Default::default()
                };
                (Form::Round { full, r: 0.0 }, full, want)
            }
            Accumulator | Injection => {
                let top = shelf(i, p);
                (round(7.0, 15.0), inset(7.0), Want { level: Some(b[1] + top * i.size[1]), taps: self.taps(i, 7.0, &[]), ..Default::default() })
            }
            _ => return None,
        })
    }

    /// Wezownica, rurki wytwornicy i turbina.
    fn inner(&self, i: &Item) -> Option<(Vec<V2>, f32, Flow)> {
        let (p, s) = (self.p, self.m.speed);
        match i.kind {
            Boiler => {
                let (hot, cold) = (self.leg(Role::HotLeg), self.leg(Role::ColdLeg));
                Some((utube(self.plan, i), 13.0, Flow { warm: [hot.warm[0], cold.warm[0]], ..hot }))
            }
            Condenser | Exchanger => {
                let (t0, t1) = coolant(p);
                let dry = self.dry();
                let back = if self.check.top { -1.0 } else { 1.0 };
                let warm = if self.check.top { [t1, t0] } else { [t0, t1] };
                Some((snake(i), 18.0, Flow { v: if dry { 0.0 } else { s[6] * back }, warm, fill: if dry { Fill::None } else { Fill::Full }, ..Default::default() }))
            }
            Pool => {
                let (pts, w) = crate::scene::spout(self.plan)?;
                Some((pts, w, Flow { v: if p.tap { 90.0 } else { 0.0 }, fill: Fill::Full, ..Default::default() }))
            }
            Turbine => {
                let b = i.bounds();
                let y = (b[1] + b[3]) / 2.0;
                let load = (p.steam - p.around) as f32 / p.spec.steam.max(1.0e-6) as f32;
                let live = p.steam > 0.02 * p.spec.steam && p.valve > 0.01;
                let x = if i.flip { [b[2] - 8.0, b[0] + 8.0] } else { [b[0] + 8.0, b[2] - 8.0] };
                Some((vec![[x[0], y], [x[1], y]], i.size[1] - 18.0, Flow { v: s[0], steam: if live { 0.35 + 0.5 * load.clamp(0.0, 1.0) } else { 0.0 }, cream: 0.8, ..Default::default() }))
            }
            _ => None,
        }
    }
}

/// Temperatury wody chlodzacej na skali barw: tu liczy sie roznica kilkunastu stopni, wiec skala jest wlasna.
pub fn coolant(p: &Plant) -> (f32, f32) {
    let k = |t: f64| ((t - 22.0) / 34.0 * 0.42).clamp(0.02, 0.42) as f32;
    (k(p.basin), k(p.outlet()))
}
/// Lustro w zbiorniku wtrysku albo pod azotem, liczone od gory jako czesc wysokosci. Pusty wtrysk ma je przy wylocie.
pub fn shelf(i: &Item, p: &Plant) -> f32 {
    if i.kind == Accumulator { return 0.35 + 0.6 * (1.0 - p.backup.units.iter().find(|u| u.id == i.id).map_or(1.0, |u| u.left as f32)) }
    let left = p.backup.line(i.id).map_or(1.0, |n| p.backup.lines[n].left as f32);
    crate::plan::FULL + (crate::plan::OUT - crate::plan::FULL) * (1.0 - left)
}
/// Lustro wody na dnie obudowy: to, co wycieklo, zbiera sie na ok. 90 m2 podlogi.
pub fn pond(i: &Item, plan: &Plan, p: &Plant) -> f32 {
    let b = i.bounds();
    let floor = 90.0 * (p.spec.sump / 5.0e6).powf(2.0 / 3.0);
    let rise = ((p.pool_mass - p.spec.sump) / 1000.0 / floor) as f32 * plan.unit;
    (b[3] - 0.13 * i.size[1] - rise).clamp(b[1] + 0.45 * i.size[1], b[3] - 20.0)
}

/// Wysokosci pikseli rury na rysunku.
fn heights(way: &[Bend], head: f32, len: f32, ends: [f32; 2], n: usize, m: usize, w: f32, cell: f32) -> Vec<f32> {
    let mut ys = vec![0.0; n * m];
    for i in 0..n {
        let s = (i as f32 + 0.5) * cell - head;
        for r in 0..m {
            let t = ((r as f32 + 0.5) / m as f32 - 0.5) * w;
            ys[r * n + i] = if s < 0.0 { ends[0] } else if s > len { ends[1] } else { way.iter().find(|b| s <= b.done + b.len + 0.01).or(way.last()).map_or(0.0, |b| b.at(s - b.done, t)[1]) };
        }
    }
    ys
}

impl Fluid {
    /// Liczy ruch i wpisuje gotowy obraz do `sheet`; zwraca, ile wierszy jest zajetych.
    pub fn run(&mut self, s: &Sight, key: u32, dt: f32, sheet: &mut Vec<[u8; 4]>) -> usize {
        if self.seen.2 != key || self.seen.0 != s.plan.items || self.seen.1 != s.plan.pipes {
            self.seen = (s.plan.items.clone(), s.plan.pipes.clone(), key);
            self.tanks.clear();
            self.lanes.clear();
            let size = |b: [f32; 4]| (b[2] - b[0]) * (b[3] - b[1]);
            let area: f32 = s.plan.items.iter().filter_map(|i| s.vat(i)).map(|v| size(v.1)).sum();
            self.cell = CELL * (area / CELL / CELL / MOST).sqrt().max(1.0) * self.rough;
        }
        for _ in 0..12 {
            self.sync(s);
            if self.pack() > 0 { break }
            (self.tanks, self.lanes) = Default::default();
            self.cell *= 1.25;
        }
        self.left = (self.left + dt).min(0.05);
        while self.left >= TICK {
            self.left -= TICK;
            let start = web_time::Instant::now();
            for t in self.tanks.values_mut() { t.step(&mut self.dice) }
            for l in self.lanes.values_mut() { l.strip.step(&mut self.dice) }
            self.cost += (start.elapsed().as_secs_f32() * 1000.0 - self.cost) * 0.01;
            // Po zmniejszeniu pikseli krok trwa 1,7 raza dluzej, wiec prog powrotu jest duzo nizszy.
            if self.cost > 8.0 && self.rough < 3.0 || self.cost < 2.8 && self.rough > 1.05 {
                self.rough = if self.cost > 8.0 { self.rough * 1.3 } else { (self.rough / 1.3).max(1.0) };
                self.cost = 5.0;
                self.seen.2 = u32::MAX;
            }
        }
        let rows = self.pack();
        self.print(sheet);
        rows
    }
    pub fn clear(&mut self) {
        if !self.tanks.is_empty() || !self.lanes.is_empty() { *self = Self { dice: self.dice, rough: self.rough, ..Default::default() } }
    }

    fn sync(&mut self, s: &Sight) {
        let cell = self.cell;
        for i in &s.plan.items {
            if let Some((form, b, want)) = s.vat(i) {
                match self.tanks.get_mut(&(i.id, 0)) {
                    Some(t) if t.at == [b[0], b[1]] => t.want = want,
                    _ => { let t = Tank::new(form, b, cell, want, &mut self.dice); self.tanks.insert((i.id, 0), t); }
                }
            } else { self.tanks.remove(&(i.id, 0)); }
            if let Some((pts, w, want)) = s.inner(i) {
                self.lane((i.id, 1), &pts, w, [0.0; 2], want, i.kind == Turbine && i.flip);
                // Ten sam wymiennik w przekroju: komory i osobne rurki.
                for (n, d) in ducts(i).into_iter().enumerate() {
                    let warm = d.warm.map(|u| want.warm[0] + (want.warm[1] - want.warm[0]) * u);
                    self.lane((i.id, 3 + n as u8), &d.pts, d.w, [0.0; 2], Flow { v: want.v * d.pace, warm, ..want }, false);
                }
            }
        }
        let hot = radiant(s.p);
        for (n, pts) in risers(s.plan).iter().enumerate() {
            self.lane((u32::MAX, n as u8 + 1), pts, 5.0, [0.0; 2], Flow { v: 8.0 + 30.0 * hot, warm: [0.1 + 0.4 * hot, 0.15 + 0.7 * hot], fill: Fill::Full, ..Default::default() }, false);
        }
        for q in &s.plan.pipes {
            let (role, fwd) = s.check.role(q.id);
            let mut pts = s.plan.path(q);
            if role == Role::None || pts.len() < 2 { continue }
            if !fwd { pts.reverse() }
            // Krocce w zaokraglonych scianach sa dalszym ciagiem rury.
            let w = pipe_width(role);
            let neck = |e: crate::plan::End| s.plan.item(e.0).filter(|i| !i.kind.inline()).map(|i| gap(s.plan, i, &i.socket(e.1), w + 6.0)).filter(|d| *d >= 1.0).map_or(0.0, |d| d + 4.0);
            let (a, b) = if fwd { (q.from, q.to) } else { (q.to, q.from) };
            self.lane((q.id, 2), &pts, w, [neck(a), neck(b)], s.flow(q.id), false);
        }
    }
    fn lane(&mut self, key: Key, pts: &[V2], w: f32, necks: [f32; 2], want: Flow, flip: bool) {
        if let Some(l) = self.lanes.get_mut(&key) { l.strip.want = want; return }
        let (way, len) = bends(pts, w);
        let cell = self.cell;
        // Zawor bierze z obrazu sasiedniej rury kawalek dlugi na pol swojej szerokosci, takze gdy sama rura jest krotsza.
        let n = (((necks[0] + len + necks[1]).max(28.0) / cell).ceil() as usize + 1).min(SHEET[0] - 2);
        let m = (w / cell).round().max(1.0) as usize;
        let ys = heights(&way, necks[0], len, [pts[0][1], pts[pts.len() - 1][1]], n, m, w, cell);
        self.lanes.insert(key, Lane { strip: Strip::new(n, m, ys, cell, want, &mut self.dice), head: necks[0], len, flip });
    }

    /// Uklada obrazy polkami, od najwyzszego. Zero: nie mieszcza sie.
    fn pack(&mut self) -> usize {
        let mut all: Vec<([usize; 2], Key)> = self.tanks.iter().map(|(k, t)| (t.size(), *k)).chain(self.lanes.iter().map(|(k, l)| ([l.strip.n, l.strip.m], *k))).collect();
        all.sort_by_key(|(s, k)| (std::cmp::Reverse(s[1]), *k));
        let (mut x, mut y, mut high) = (0, 0, 0);
        for (s, k) in all {
            if s[0] + 2 > SHEET[0] { return 0 }
            if x + s[0] + 2 > SHEET[0] { (x, y, high) = (0, y + high, 0) }
            if y + s[1] + 2 > SHEET[1] { return 0 }
            let at = [x + 1, y + 1];
            if k.1 == 0 { self.tanks.get_mut(&k).unwrap().place = at } else { self.lanes.get_mut(&k).unwrap().strip.place = at }
            x += s[0] + 2;
            high = high.max(s[1] + 2);
        }
        y + high.max(1)
    }
    fn print(&self, sheet: &mut Vec<[u8; 4]>) {
        sheet.resize(SHEET[0] * SHEET[1], [0; 4]);
        // Brzeg obrazu powtarza sie o jeden piksel dalej, na wypadek zaokraglen na karcie.
        let mut put = |at: [usize; 2], w: usize, h: usize, img: &[[u8; 4]], flip: bool| {
            for y in 0..h + 2 {
                let row = &img[(y.max(1) - 1).min(h - 1) * w..][..w];
                let to = (at[1] + y - 1) * SHEET[0] + at[0];
                if flip { for (x, p) in row.iter().rev().enumerate() { sheet[to + x] = *p } } else { sheet[to..to + w].copy_from_slice(row) }
                (sheet[to - 1], sheet[to + w]) = (sheet[to], sheet[to + w - 1]);
            }
        };
        for t in self.tanks.values() { put(t.place, t.size()[0], t.size()[1], &t.img, false) }
        for l in self.lanes.values() { put(l.strip.place, l.strip.n, l.strip.m, &l.strip.img, l.flip) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn watch(plan: &Plan, sec: f32, change: impl Fn(&mut Plant)) -> (Fluid, Plant, Check) {
        let check = plan.check();
        let mut p = check.plant().unwrap();
        change(&mut p);
        let (mut f, mut sheet) = (Fluid::default(), vec![]);
        for _ in 0..(sec * 60.0) as usize {
            let s = Sight { plan, check: &check, p: &p, m: Motion { speed: [160.0, 110.0, 0.0, 0.0, 140.0, 50.0, 60.0, 0.0, 0.0], ..Default::default() } };
            assert!(f.run(&s, 1, TICK, &mut sheet) > 1);
        }
        (f, p, check)
    }
    /// Ktory ciag i ktora z kolei rura.
    fn pipe(c: &Check, role: Role, n: usize) -> Key {
        (c.chains.iter().find(|x| x.role == role).unwrap().pipes[n].0, 2)
    }

    /// Para stoi az do zamknietego zaworu obejscia i zaworu bezpieczenstwa, a za nimi jej nie ma.
    #[test]
    fn para_siega_zaworu() {
        let (f, _, c) = watch(&Plan::preset(Fuel::Bwr), 3.0, |_| {});
        for role in [Role::Bypass, Role::Relief] {
            assert!(f.lanes[&pipe(&c, role, 0)].strip.sum().1 > 0.95, "{role:?}");
            assert!(f.lanes[&pipe(&c, role, 1)].strip.sum().1 < 0.05, "{role:?}");
        }
        let end = f.lanes[&pipe(&c, Role::Relief, 1)].strip.sum().0;
        assert!(end > 0.05 && end < 0.6, "woda w koncu rury bezpieczenstwa: {end}");
    }
    /// Woda na rysunku trzyma poziom z modelu w kazdej elektrowni.
    #[test]
    fn woda_trzyma_poziom() {
        std::thread::scope(|t| for fuel in Fuel::ALL { t.spawn(move || {
            let plan = Plan::preset(fuel);
            let (f, ..) = watch(&plan, 5.0, |_| {});
            for (k, t) in &f.tanks {
                let (have, goal) = t.sum();
                assert!((have as f32 - goal as f32).abs() < 0.08 * goal as f32 + 60.0, "{fuel:?} {:?}: {have} zamiast {goal}", plan.item(k.0).unwrap().kind);
            }
        }); });
    }
    /// Stojaca woda nie puchnie z czasem ani nie opada.
    #[test]
    fn woda_nie_puchnie() {
        let plan = Plan::preset(Fuel::Bwr);
        let id = plan.first(Containment).unwrap().id;
        let bulk = |sec: f32| watch(&plan, sec, |_| {}).0.tanks[&(id, 0)].bulk();
        let (a, b) = std::thread::scope(|t| { let a = t.spawn(|| bulk(2.0)); let b = t.spawn(|| bulk(40.0)); (a.join().unwrap(), b.join().unwrap()) });
        println!("{a} {b}");
        assert!((a - 1.0).abs() < 0.1 && (b - a).abs() < 0.07, "{a} {b}");
    }
    /// Obraz zbiornikow przez `sec` sekund: najwieksza dziura pod lustrem, woda nad nim i sredni skos lustra. Pierwsze dwie sekundy sie nie licza.
    fn unrest(plan: &Plan, mut r: crate::run::Run, sec: usize) -> Vec<(Kind, [f32; 3])> {
        let check = plan.check();
        let (mut f, mut sheet) = (Fluid::default(), vec![]);
        let mut top: HashMap<Key, [f32; 3]> = HashMap::new();
        for n in 0..sec * 60 {
            r.step(TICK, plan);
            // Na zajetym komputerze piksele zrobilyby sie wieksze, a tu maja byc zawsze te same.
            (f.cost, f.rough) = (5.0, 1.0);
            f.run(&Sight { plan, check: &check, p: &r.plant, m: r.motion }, 1, TICK, &mut sheet);
            if n < 120 { continue }
            for (k, t) in &f.tanks {
                let (m, e) = (t.mess(3.0), top.entry(*k).or_default());
                *e = [e[0].max(m.0), e[1].max(m.1), e[2] + t.slope().abs() / (sec * 60 - 120) as f32];
            }
        }
        top.into_iter().map(|(k, v)| (plan.item(k.0).unwrap().kind, v)).filter(|(k, _)| matches!(k, Vessel | Boiler | Pressurizer)).collect()
    }
    /// Woda w zimnym reaktorze i wytwornicy stoi: nie robia sie w niej dziury i nie skacze pod dach.
    #[test]
    fn zimna_woda_stoi() {
        std::thread::scope(|t| for fuel in Fuel::ALL { t.spawn(move || {
            let plan = Plan::preset(fuel);
            let Some(r) = crate::run::Run::cold(&plan.check(), &plan) else { return };
            for (kind, v) in unrest(&plan, r, 12) {
                println!("{fuel:?} {kind:?} {v:.3?}");
                assert!(v[0] < 0.03 && v[1] < 0.01 && v[2] < 1.0, "{fuel:?} {kind:?} {v:?}");
            }
        }); });
    }
    /// Wzrost mocy w oczach gracza: pecherzy szybko przybywa, a lustro nie staje na skos.
    #[test]
    fn lustro_nie_staje_na_skos() {
        let plan = Plan::preset(Fuel::Bwr);
        let check = plan.check();
        let mut r = crate::run::Run::cold(&check, &plan).unwrap();
        while r.plant.time < 17770.0 {
            r.plant.run(1.0);
            if r.plant.vessel.s.p > 0.985 * r.plant.spec.pressure && !r.plant.turbine_on { r.plant.roll() }
            if r.plant.in_step() { r.plant.sync() }
        }
        r.speed = 60.0;
        let (mut f, mut sheet, mut sum) = (Fluid::default(), vec![], 0.0);
        for n in 0..24 * 60 {
            r.step(TICK, &plan);
            (f.cost, f.rough) = (5.0, 1.0);
            f.run(&Sight { plan: &plan, check: &check, p: &r.plant, m: r.motion }, 1, TICK, &mut sheet);
            let t = f.tanks.iter().find(|(k, _)| plan.item(k.0).unwrap().kind == Vessel).unwrap().1;
            if n >= 480 { sum += t.slope() / 960.0 }
        }
        println!("{:.0} MW, para {:.3}, skos {sum:.1}", r.plant.power(), r.plant.void);
        assert!(r.plant.void > 0.35 && sum.abs() < 3.0, "skos {sum:.1}");
    }
    /// Caly rozruch BWR: na kazdym etapie lustro jest tam, gdzie mowi model, takze gdy woda juz wrze i doplywa swieza.
    #[test]
    fn woda_nie_ucieka_przy_rozruchu() {
        let plan = Plan::preset(Fuel::Bwr);
        let check = plan.check();
        let mut p = crate::run::Run::cold(&check, &plan).unwrap().plant;
        std::thread::scope(|t| for at in [3400.0, 9000.0, 17200.0, 17500.0, 17740.0, 17800.0, 17900.0, 18600.0] {
            while p.time < at {
                p.run(1.0);
                if p.vessel.s.p > 0.985 * p.spec.pressure && !p.turbine_on { p.roll() }
                if p.in_step() { p.sync() }
            }
            let mut r = crate::run::Run::cold(&check, &plan).unwrap();
            r.plant = p.clone();
            let plan = &plan;
            t.spawn(move || {
                let (mw, void) = (r.plant.power(), r.plant.void);
                for (kind, v) in unrest(plan, r, 20) {
                    println!("{at} s, {mw:.0} MW, para {void:.3}: {kind:?} {v:.3?}");
                    assert!(v[0] < 0.03 && v[1] < 0.12 && v[2] < 3.0, "{at} s, {mw:.0} MW: {v:?}");
                }
            });
        });
        assert!(p.power() > 0.95 * p.spec.rated);
    }
    /// W widoku realistycznym woda i hel w wymiennikach tez sa z policzonych pikseli: w rurkach, komorach i kroccach, i plyna.
    #[test]
    fn w_wymiennikach_plyna_czastki() {
        use crate::scene::{Look, Scene};
        for fuel in Fuel::ALL {
            let plan = Plan::preset(fuel);
            let (f, p, check) = watch(&plan, 1.0, |_| {});
            let (later, ..) = watch(&plan, 1.1, |_| {});
            let mut paint = crate::paint::Paint::new();
            Scene { p: &mut paint, plan: &plan, check: &check, run: Some((&p, Motion::default())), fluid: Some(&f), look: Look::Real, org: [0.0; 2], zoom: 1.0, ui: 1.0, time: 0.0 }.draw_items();
            let shaft = plan.shaft().map(|b| ([b, [b[0] + 25.0, b[1], b[2] - 25.0, b[3]]], 2));
            for (name, b, skip, parts) in plan.items.iter().filter_map(|i| Some((format!("{:?}", i.kind), i.bounds(), [f32::MAX; 4], if ducts(i).is_empty() { return None } else { ducts(i).len() })))
                .chain(shaft.map(|(b, n)| ("szyb".into(), b[0], b[1], n))) {
                let within = |b: [f32; 4], s: &crate::paint::Shape| {
                    let c = if s.geo[0] > 7.5 { [s.ab[0], s.ab[1]] } else { [(s.ab[0] + s.ab[2]) / 2.0, (s.ab[1] + s.ab[3]) / 2.0] };
                    c[0] > b[0] && c[0] < b[2] && c[1] > b[1] && c[1] < b[3]
                };
                let count = |m: &[f32]| paint.shapes.iter().filter(|s| m.contains(&s.mat[0]) && within(b, s) && !within(skip, s)).count();
                // 1, 2 i 8 to wzory liczone na karcie: woda, para i woda w rurze.
                let (drawn, plain) = (count(&[23.0]), count(&[1.0, 2.0, 8.0]));
                assert!(plain == 0 && drawn >= parts, "{fuel:?}, {name}: {drawn} z czastek, {plain} bez, kawalkow {parts}");
            }
            for (k, l) in f.lanes.iter().filter(|(k, _)| k.1 > 2 || k.0 == u32::MAX) {
                assert!(l.strip.want.v != 0.0 && l.strip.img != later.lanes[k].strip.img, "{fuel:?}, {k:?}: stoi");
            }
        }
    }
    /// Odwrocony wymiennik ma te same rurki i komory w lustrzanym odbiciu.
    #[test]
    fn odwrocony_wymiennik_jest_lustrem() {
        for fuel in Fuel::ALL {
            for i in &Plan::preset(fuel).items {
                let c = i.center()[0];
                for (a, b) in ducts(i).iter().zip(&ducts(&Item { flip: !i.flip, ..i.clone() })) {
                    let ends = |d: &crate::scene::Duct| { let mut e = [d.pts[0], d.pts[d.pts.len() - 1]]; if d.pace < 0.0 { e.reverse() } e };
                    let (a, b) = ((ends(a), a.w), (ends(b).map(|q| [2.0 * c - q[0], q[1]]), b.w));
                    assert!(a.1 == b.1 && (0..2).all(|k| (a.0[k][0] - b.0[k][0]).abs() + (a.0[k][1] - b.0[k][1]).abs() < 0.01), "{fuel:?}, {:?}: {a:?}, a w lustrze {b:?}", i.kind);
                }
            }
        }
    }
    /// Zawor pokazuje kawalek sasiedniej rury. Gdy rura jest bardzo krotka, nie moze pokazac cudzej.
    #[test]
    fn krotka_rura_starcza_na_zawor() {
        let mut f = Fluid::default();
        f.lane((1, 2), &[[0.0, 0.0], [10.0, 0.0]], 22.0, [0.0; 2], Flow::default(), false);
        assert!(f.lanes[&(1, 2)].strip.n as f32 * f.cell >= Valve.size()[0] / 2.0);
    }
    /// Rura przed pompa stojaca nad woda napelnia sie tylko do lustra, a dalej jest pusta.
    #[test]
    fn sucha_pompa() {
        let mut plan = Plan::preset(Fuel::Bwr);
        let c = plan.check();
        let id = plan.items.iter().find(|i| i.kind == Pump && c.gear(i.id).0 == Role::Cold).unwrap().id;
        plan.item_mut(id).unwrap().at[1] -= 60.0;
        let (f, _, c) = watch(&plan, 1.0, |_| {});
        let wet = f.lanes[&pipe(&c, Role::Cold, 0)].strip.sum().0;
        assert!(wet > 0.1 && wet < 0.9, "{wet}");
        for k in [pipe(&c, Role::Cold, 1), pipe(&c, Role::Hot, 0)] { assert_eq!(f.lanes[&k].strip.sum().0, 0.0) }
    }
}
