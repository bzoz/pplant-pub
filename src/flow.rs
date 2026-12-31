//! Przeklada stan elektrowni na to, co ma byc w kazdym naczyniu i kazdej rurze na rysunku, a `fluid` to liczy.

use crate::fluid::{Dice, Fill, Flow, Form, Strip, Tank, Tap, Want, CELL, DRY, SHUT, TICK};
use crate::paint::V2;
use crate::plan::{Chain, Check, End, Fuel, Item, Kind, Pipe, Plan, Role};
use crate::plant::Plant;
use crate::scene::{bends, bore, brimmed, casing, coil, curve, drive, ducts, feed_warm, gap, hoods, pipe_width, primary_line, radiant, reach, risers, separator, snake, sump, surface, warmth, Bend, Motion, SKIN};
use std::collections::BTreeMap;
use Kind::*;

/// Tekstura, w ktorej leza obok siebie obrazy wszystkich naczyn i rur.
pub const SHEET: [usize; 2] = [2048, 512];
/// Tyle pikseli wody i pary liczy sie najwyzej; wieksze elektrownie maja wieksze piksele.
const MOST: f32 = if cfg!(target_arch = "wasm32") { 60_000.0 } else { 90_000.0 };

pub type Key = (u32, u8);
/// Basen pod reaktorem RBMK i zbiornik zrzutowy PWR sa drugim naczyniem tego samego elementu: maja numer liczony od gory.
pub const BATH: u32 = u32::MAX / 2;

/// Pasek rury: ile jego dlugosci lezy przed przylaczem, dlugosc samej rury i czy obraz jest odwrocony.
pub struct Lane {
    pub strip: Strip,
    pub head: f32,
    pub len: f32,
    flip: bool,
}

pub struct Fluid {
    pub tanks: BTreeMap<Key, Tank>,
    pub lanes: BTreeMap<Key, Lane>,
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
        Fluid { tanks: BTreeMap::new(), lanes: BTreeMap::new(), cell: CELL, seen: (vec![], vec![], 0), dice: Dice(0x2F6E_2B1), left: 0.0, cost: 0.0, rough: 1.0 }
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

/// Lustro w wytwornicy albo stabilizatorze napelnionym w tej czesci.
pub fn drum(i: &Item, part: f32) -> f32 {
    i.at[1] + i.size[1] - 9.0 - part.clamp(0.0, 1.0) * (i.size[1] - 18.0)
}
/// Lustro w zbiorniku wtrysku albo pod azotem: widac, ile wody zostalo.
pub fn stock(i: &Item, p: &Plant) -> f32 {
    i.at[1] + i.size[1] * shelf(i, p)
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
    fn open(&self, role: Role) -> f32 {
        match role { Role::Main => 1.0 - self.p.closed as f32, Role::Suction => self.p.rocket.valve as f32, Role::Bypass => self.m.open[0], Role::Relief => self.m.open[1], Role::Bleed => self.p.bleed as u8 as f32, _ => 1.0 }
    }
    /// Czy pompa siega wody. Obieg bez pompy na rysunku nie ma czego zasysac.
    fn primed(&self, id: u32) -> bool {
        self.p.pumps.iter().position(|x| x.id == id).is_none_or(|n| self.p.primed(n))
    }

    /// Co jest w rurze, takze peknietej.
    pub fn flow(&self, pipe: u32) -> Flow {
        let f = self.whole(pipe);
        self.torn(pipe, f).unwrap_or(f)
    }
    /// Pekla rura z woda: do dziury dochodzi to, co splywa z naczynia albo tloczy pompa, a za nia zostaje woda, ktorej nic nie wypuszcza.
    fn torn(&self, pipe: u32, f: Flow) -> Option<Flow> {
        let (hole, _, role) = self.m.hole?;
        if !matches!(role, Role::Feed | Role::Cold | Role::Hot | Role::PoolOut | Role::PoolIn | Role::Injection | Role::Reserve) || self.p.spec.gas.is_some() && role == Role::Hot { return None }
        let c = self.check.chains.iter().find(|c| c.role == role && c.pipes.iter().any(|q| q.0 == pipe))?;
        // Dziura lezy na osi jednej z rur ciagu.
        let far = |id: u32| self.plan.pipes.iter().find(|q| q.id == id).map_or(f32::MAX, |q| self.plan.path(q).windows(2).map(|s| crate::plan::dist(hole, s[0], s[1])).fold(f32::MAX, f32::min));
        let at = (0..c.pipes.len()).min_by(|a, b| far(c.pipes[*a].0).total_cmp(&far(c.pipes[*b].0)))?;
        // Dziura jest w innej odnodze.
        if far(c.pipes[at].0) > 2.0 { return None }
        let k = c.pipes.iter().position(|q| q.0 == pipe)?;
        let pump = |r: std::ops::Range<usize>| r.into_iter().any(|g| self.plan.item(c.gear[g].0).is_some_and(|i| i.kind == Pump));
        let pushed = f.v.abs() > 1.0;
        if k < at { return None }
        let ends = self.ends(c);
        // Zawor zwrotny za pompa nie puszcza wody z powrotem, a z chlodni i rurek skraplacza nie ma co wracac.
        let back = if pump(at..c.gear.len().min(c.pipes.len() - 1)) || ends[1] == SHUT { DRY } else { ends[1] };
        if k > at { return Some(Flow { v: 0.0, fill: if pump(at..k) { f.fill } else { Fill::Ends { at: [DRY, back], held: [false; 2] } }, ..f }) }
        let q = self.plan.pipes.iter().find(|q| q.id == pipe)?;
        let (mut pts, w, fwd) = (self.plan.path(q), pipe_width(role), c.pipes[k].1);
        if !fwd { pts.reverse() }
        let head = self.plan.item(if fwd { q.from.0 } else { q.to.0 }).map_or(0.0, |i| reach(self.plan, i, if fwd { q.from.1 } else { q.to.1 }, w));
        let (way, len) = bends(&pts, w);
        let along = (0..=len as usize).map(|s| s as f32).min_by(|a, b| {
            let off = |s: f32| way.iter().find(|b| s <= b.done + b.len + 0.01).map_or(f32::MAX, |b| { let p = b.at(s - b.done, 0.0); (p[0] - hole[0]).hypot(p[1] - hole[1]) });
            off(*a).total_cmp(&off(*b))
        })?;
        let near = if pushed { SHUT } else if ends[0] == SHUT { DRY } else { ends[0] };
        let v = if pushed { f.v } else if near < hole[1] { 30.0 } else { 0.0 };
        Some(Flow { v, fill: Fill::Torn { at: head + along, line: [near, back] }, ..f })
    }
    /// Co jest w calej rurze. Para dochodzi do pierwszego zamknietego zaworu, a woda do pompy, ktora siega lustra.
    fn whole(&self, pipe: u32) -> Flow {
        let mut all = self.check.chains.iter().filter_map(|c| Some((c, c.pipes.iter().position(|q| q.0 == pipe)?)));
        let Some((c, k)) = all.next() else { return Flow::default() };
        // Przed rozgalezieniem plynie takze to, co bierze druga odnoga, choc pierwsza stoi.
        let part = |c: &Chain, k: usize| { let f = self.part(c, k); if self.idle(c) { Flow { v: 0.0, ..f } } else { f } };
        let own = part(c, k);
        all.filter(|(o, n)| o.pipes[*n].1 == c.pipes[k].1).map(|(o, n)| part(o, n)).fold(own, |a, b| if b.v.abs() > a.v.abs() + 1.0 { b } else { a })
    }
    /// Pompa w tym ciagu stoi, a wode tloczy inna, na drugiej rurze.
    fn idle(&self, c: &Chain) -> bool {
        let own = |x: &crate::plant::Pump| c.gear.iter().any(|g| g.0 == x.id);
        let works = |x: &crate::plant::Pump| x.on && !x.dead;
        let Some(of) = self.p.pumps.iter().find(|x| own(x)).map(|x| x.of) else { return false };
        !self.p.pumps.iter().any(|x| own(x) && works(x)) && self.p.pumps.iter().any(|x| x.of == of && !x.inside && works(x))
    }
    /// To samo w rurze numer `k` jednego ciagu.
    fn part(&self, c: &Chain, k: usize) -> Flow {
        let (p, s) = (self.p, self.m.speed);
        let kind = |g: usize| self.plan.item(c.gear[g].0).map(|i| i.kind);
        let role = c.role;
        let closed: Vec<usize> = (0..c.gear.len()).filter(|&g| matches!(kind(g), Some(Valve | Relief)) && self.open(self.check.gear(c.gear[g].0).0) < 0.015).collect();
        let shut = closed.first().copied();
        let before = shut.is_none_or(|g| k <= g);
        let press = |p: f64, full: f64| ((p - 1.1) / (0.3 * full).max(0.5)).clamp(0.0, 1.0) as f32;
        let hold = press(p.vessel.s.p, p.spec.pressure);
        let steam = |v: f32, d: f32| {
            let v = if shut.is_some() { 0.0 } else { v };
            Flow { v, steam: if before { d } else { 0.0 }, cream: 1.0, ..self.damp(c, k, &closed, v) }
        };
        let water = |v: f32, a: f32, b: f32| Flow { v, warm: [a, b], fill: Fill::Full, ..Default::default() };
        // Rura przed pompa ma wode tylko do wysokosci lustra, chyba ze pompa ja zassie. Za pompa trzyma ja zawor zwrotny.
        let sucked = |mut f: Flow, keeps: bool| {
            let pumps: Vec<usize> = (0..c.gear.len()).filter(|&g| kind(g) == Some(Pump)).collect();
            let fed = pumps.is_empty() || pumps.iter().any(|&g| self.primed(c.gear[g].0));
            if !fed { f.v = 0.0 }
            if !fed && !keeps && k > pumps[0] { f.fill = Fill::None; return f }
            let (mut at, flows, last, [lip, foot]) = (self.ends(c), f.v.abs() > 1.0, c.pipes.len() - 1, self.rim(c));
            let held = fed && (flows || !pumps.is_empty());
            // Bez pompy rura jest pelna, dopoki woda w zbiorniku zakrywa wylot.
            if pumps.is_empty() && !flows && at[0] < lip { at[0] = SHUT }
            // Za zaworem stoi to samo lustro, az do pompy albo do progu.
            if k > 0 && at[0] != SHUT {
                let sill = self.sill(c, 0..k);
                at[0] = if pumps.iter().any(|g| *g < k) || held && sill < foot - CELL { SHUT } else { at[0].min(if held { foot - 0.34 * self.bore(c, 0) } else { sill }) };
            }
            if flows || !keeps || pumps.iter().any(|g| (k..last).contains(g)) { at[1] = SHUT } else if k < last { at[1] = at[1].min(self.sill(c, k + 1..last + 1)) }
            f.fill = Fill::Ends { at, held: [held, false] };
            f
        };
        let (t0, t1) = coolant(p);
        match role {
            Role::Main => {
                let flow = ((p.steam - p.around) / p.spec.steam.max(1.0e-6)).clamp(0.0, 1.0) as f32;
                steam(s[0], flow.sqrt().max(hold))
            }
            Role::Bypass => steam(s[2], hold),
            // Rura jest waska, a para rzadsza niz przed turbina, wiec plynie prawie tak samo szybko.
            Role::Bleed => {
                let flow = ((p.steam - p.around) / p.spec.steam.max(1.0e-6)).clamp(0.0, 1.0) as f32;
                // Z pelnego podgrzewacza woda wraca do turbiny, ale najwyzej do zamknietego zaworu.
                if p.wet.shell >= 1.0 && closed.last().is_none_or(|g| k > *g) {
                    let warm = warmth(p.regen.before);
                    return water(if shut.is_some() { 0.0 } else { -60.0 * (p.wet.back / (0.004 * p.spec.steam)).min(1.0) as f32 }, warm, warm);
                }
                steam(s[0] * (8.0 * p.regen.bled as f32).min(1.0), if flow < 0.006 { 0.0 } else { flow.sqrt() })
            }
            Role::Relief => {
                let d = p.spec.primary.map_or(hold, |l| press(p.primary.p, l.pressure));
                steam(s[3], d)
            }
            Role::Exhaust => {
                let flow = ((p.steam - p.around) / p.spec.steam.max(1.0e-6)).clamp(0.0, 1.0) as f32;
                Flow { v: s[1], steam: if flow < 0.006 { 0.0 } else { flow.sqrt() }, cream: 0.35, ..Default::default() }
            }
            // Dziesiec barow: para gesciejsza niz w wylocie i rzadsza niz przed turbina.
            Role::Cross => {
                let flow = ((p.steam - p.around) / p.spec.steam.max(1.0e-6)).clamp(0.0, 1.0) as f32;
                Flow { v: s[0], steam: if flow < 0.006 { 0.0 } else { 0.85 * flow.sqrt() }, cream: 0.7, ..Default::default() }
            }
            Role::Feed => {
                let [a, b] = feed_warm(self.plan, c, k, p);
                sucked(water(s[5], a, b), true)
            }
            Role::Cold => sucked(water(s[6], t0, t0), false),
            Role::Hot => {
                let mut f = water(s[6], t1, t1);
                if self.dry() { (f.v, f.fill) = (0.0, Fill::None) }
                f
            }
            Role::PoolOut | Role::PoolIn => {
                let t = warmth(if role == Role::PoolOut { p.vessel.s.t } else { p.coil }) * 3.0;
                // Powrot do basenu plynie tylko tyle, ile pompa po drugiej stronie wymiennika wyssie.
                let mut own = self.check.chains.iter().filter(|c| c.role == Role::PoolOut).flat_map(|c| &c.gear).filter(|g| self.plan.item(g.0).is_some_and(|i| i.kind == Pump)).peekable();
                let v = if own.peek().is_none() || own.any(|g| self.primed(g.0)) { s[5] } else { 0.0 };
                sucked(water(v, t, t), true)
            }
            Role::Injection => {
                let b = &p.backup;
                let n = c.gear.iter().find_map(|g| b.line(g.0));
                let (on, dry) = n.map_or((false, false), |n| (b.lines[n].flow > 0.0, !b.lines[n].wet()));
                let mut f = sucked(water(if on || n == Some(0) && p.hosed > 0.0 { s[7] } else { 0.0 }, 0.0, 0.0), true);
                // Zbiornik jest pusty: do pompy nic juz z niego nie plynie, a w rurze zostaje tyle wody, ile przy wylocie zbiornika.
                // Wode z dna obudowy pompa bierze druga rura, ktorej nie rysujemy.
                let own = (0..c.gear.len()).find(|&g| kind(g) == Some(Pump));
                if dry && p.hosed == 0.0 && own.is_some_and(|g| k <= g) { f.v = 0.0; if let Fill::Ends { held, .. } = &mut f.fill { held[0] = false } }
                f
            }
            Role::Reserve => sucked(water(s[8], 0.0, 0.0), true),
            Role::HotLeg | Role::ColdLeg | Role::Surge => {
                let mut f = self.leg(role);
                if role == Role::Surge && f.fill != Fill::None { f.fill = Fill::Ends { at: self.ends(c), held: [false; 2] } }
                f
            }
            Role::Suction | Role::Propellant | Role::Drive | Role::Spent => self.propellant(role, before),
            _ => Flow::default(),
        }
    }
    /// Lustro wody przy przylaczu elementu. `SHUT`: element jest zawsze pelny.
    pub(crate) fn level(&self, e: End) -> f32 {
        let Some(i) = self.plan.item(e.0) else { return SHUT };
        let p = self.p;
        match i.kind {
            Vessel | Boiler if self.is_primary(e) => self.primary(),
            Vessel if p.fallen => DRY,
            Vessel | Pool => if p.level() > 0.001 { surface(self.plan, i, p) } else { DRY },
            Boiler => drum(i, self.boiler()),
            Pressurizer => drum(i, p.primary.level as f32),
            Condenser if e.1 == 1 => hotwell(i, p),
            Tower if e.1 == 1 => basin(i),
            Accumulator | Injection => stock(i, p),
            _ => SHUT,
        }
    }
    fn is_primary(&self, e: End) -> bool {
        self.p.spec.primary.is_some() && self.plan.item(e.0).is_some_and(|i| i.kind == Vessel || e.1 > 2)
    }
    /// Lustro wody w obiegu pierwotnym.
    fn primary(&self) -> f32 {
        if self.p.fallen { return DRY }
        self.plan.first(Vessel).and_then(|v| primary_line(self.plan, v, self.p)).unwrap_or(SHUT)
    }
    fn boiler(&self) -> f32 {
        (self.p.level() / self.p.spec.level * 0.64) as f32
    }
    /// Pierwszy albo ostatni koniec ciagu.
    fn far(&self, c: &Chain, start: bool) -> Option<End> {
        let (id, fwd) = if start { c.pipes[0] } else { c.pipes[c.pipes.len() - 1] };
        self.plan.pipes.iter().find(|q| q.id == id).map(|q| if start == fwd { q.from } else { q.to })
    }
    /// Lustra na obu koncach ciagu.
    fn ends(&self, c: &Chain) -> [f32; 2] {
        [true, false].map(|s| self.far(c, s).map_or(SHUT, |e| self.level(e)))
    }
    /// Gorna i dolna krawedz otworu, od ktorego zaczyna sie ciag.
    fn rim(&self, c: &Chain) -> [f32; 2] {
        let s = self.far(c, true).and_then(|e| Some(self.plan.plug(self.plan.item(e.0)?, e.1)));
        s.map_or([SHUT; 2], |s| [-0.5, 0.5].map(|u| s.at[1] + if s.dir[0] != 0.0 { u * self.bore(c, 0) } else { 0.0 }))
    }
    /// Srednica rury numer `k`. Przed rozgalezieniem ciag biegnie rura, ktora moze byc szersza niz jego wlasne.
    fn bore(&self, c: &Chain, k: usize) -> f32 {
        pipe_width(self.check.role(c.pipes[k].0).0)
    }
    /// Spod najwyzszego miejsca w tych rurach ciagu: nizsza woda przez nie nie przejdzie.
    fn sill(&self, c: &Chain, r: std::ops::Range<usize>) -> f32 {
        r.filter_map(|k| Some((k, self.plan.pipes.iter().find(|q| q.id == c.pipes[k].0)?))).map(|(k, q)| {
            let (pts, half) = (self.plan.path(q), self.bore(c, k) / 2.0);
            let flat = |a: V2, b: V2| (a[1] - b[1]).abs() < 0.5;
            // Pionowy koniec rury nie ma spodu: liczy sie wysokosc przylacza.
            (0..pts.len()).map(|n| pts[n][1] + if n > 0 && flat(pts[n], pts[n - 1]) || n + 1 < pts.len() && flat(pts[n], pts[n + 1]) { half } else { 0.0 }).fold(DRY, f32::min)
        }).fold(DRY, f32::min)
    }
    /// Woda w rurze z para. Lustro naczynia siega w niej do zamknietego zaworu albo do progu, a z dalszego konca plynaca para wypycha wode.
    fn damp(&self, c: &Chain, k: usize, closed: &[usize], v: f32) -> Flow {
        let (p, last) = (self.p, c.pipes.len() - 1);
        let look = |start: bool| {
            let Some((e, i)) = self.far(c, start).and_then(|e| Some((e, self.plan.item(e.0)?))) else { return (DRY, 0.0) };
            match i.kind {
                // Koniec rury zrzutowej: w PWR stoi w zbiorniku, a gdzie indziej w basenie na dnie.
                Containment => crate::scene::tub(self.plan, self.check).map_or_else(|| (pond(i, self.plan, p), ((p.pool - 25.0) / 90.0).clamp(0.0, 1.0) as f32), |c| (c.brim(&p.quench), crate::scene::tub::chill(&p.quench))),
                // Do rury, ktora bierze pare znad lustra, woda wlewa sie dopiero gora.
                Vessel if !self.is_primary(e) => (self.level(e), warmth(p.water_t())),
                Boiler if !self.is_primary(e) => (self.level(e), warmth(p.vessel.s.t)),
                Pressurizer => (self.level(e), warmth(crate::steam::at_p(p.primary.p.max(1.0)).t)),
                // Odnoga goracej nitki: do zamknietego zaworu stoi w niej ta sama woda.
                Vessel | Boiler if p.spec.gas.is_none() => (self.level(e), self.leg(Role::HotLeg).warm[0]),
                _ => (DRY, 0.0),
            }
        };
        let (mut a, mut b) = (look(true), look(false));
        let top = self.far(c, true).and_then(|e| hoods(self.plan, self.check, self.plan.item(e.0)?, &p.spec).into_iter().find(|h| h.1 == e.1)).map_or(DRY, |h| h.2[0][1]);
        if a.0 >= top.min(self.sill(c, 0..k)) || closed.iter().any(|g| *g < k) { a.0 = DRY }
        if v > 1.0 || b.0 >= self.sill(c, k + 1..last + 1) || closed.iter().any(|g| (k..last).contains(g)) { b.0 = DRY }
        // Woda jest zwykle tylko na jednym koncu i cala ma jego cieplo.
        if a.0 == DRY { a.1 = b.1 } else if b.0 == DRY { b.1 = a.1 }
        Flow { warm: [a.1, b.1], fill: Fill::Below([a.0, b.0]), ..Default::default() }
    }
    /// Czy rura z para jest cala pod woda.
    fn soaked(&self, q: &Pipe, f: &Flow) -> bool {
        let Fill::Below(at) = f.fill else { return false };
        let y = at[0].min(at[1]);
        y != DRY && self.plan.path(q).iter().all(|a| a[1] - 0.5 * pipe_width(self.check.role(q.id).0) > y)
    }
    /// Pompy chlodzace stoja nad woda, wiec w obiegu jest powietrze.
    fn dry(&self) -> bool {
        let mut own = self.p.pumps.iter().enumerate().filter(|(_, x)| x.of == crate::plant::Circle::Cool).peekable();
        own.peek().is_some() && own.all(|(n, _)| !self.p.primed(n))
    }
    pub(crate) fn leg(&self, role: Role) -> Flow {
        let (p, v) = (self.p, if role == Role::Surge { 0.0 } else { self.m.speed[4] });
        if p.spec.gas.is_some() { return Flow { v, steam: 0.7, ..Default::default() } }
        let flow = p.spec.core_flow * (p.ring() + (1.0 - p.ring()) * p.spec.natural);
        let half = (p.primary.given.max(0.0) * 1000.0 / (flow * 5.7) / 2.0).min(40.0);
        let t = warmth(p.primary.t + if role == Role::ColdLeg { -half } else { half });
        let foam = if p.primary.boiling { (0.15 + 1.2 * p.primary.void as f32).min(0.9) } else { 0.0 };
        let y = self.primary();
        let steam = if p.pressure() < 2.0 { 0.25 } else { 0.8 };
        // Gdy gora obiegu jest odslonieta i pompy stoja, woda juz nie krazy.
        if y == SHUT { Flow { v, warm: [t, t], foam, fill: Fill::Full, steam, cream: 1.0, rise: false } } else {
            Flow { v: if self.broken_loop(y) { 0.0 } else { v }, warm: [t, t], foam: 0.4 * foam, fill: Fill::Ends { at: [y, y], held: [false; 2] }, steam, cream: 1.0, rise: false }
        }
    }

    /// Lustro nizej niz gorne przylacze reaktora przerywa obieg.
    fn broken_loop(&self, y: f32) -> bool {
        self.plan.first(Vessel).is_some_and(|v| y > self.plan.plug(v, 1).at[1] - pipe_width(Role::HotLeg) / 2.0)
    }

    /// Przylacza naczynia: co nimi wplywa i wyplywa.
    fn taps(&self, i: &Item, wall: f32, skip: &[Role]) -> Vec<Tap> {
        let mut out = vec![];
        let own = hoods(self.plan, self.check, i, &self.p.spec);
        for q in &self.plan.pipes {
            for e in [q.from, q.to] {
                let (role, fwd) = self.check.role(q.id);
                if e.0 != i.id || role == Role::None || skip.contains(&role) { continue }
                let f = self.flow(q.id);
                if f.v.abs() < 1.0 || matches!(f.fill, Fill::Torn { .. }) && (e == q.to) == fwd { continue }
                let (mut s, w) = (self.plan.plug(i, e.1), pipe_width(role));
                // Para wchodzi do rury nad woda, a nie przy samej scianie.
                let wet = f.liquid() || self.soaked(q, &f);
                let over = own.iter().find(|h| h.1 == e.1 && !wet);
                if let Some(h) = over { (s.at, s.dir) = (h.2[0], [0.0, -1.0]) }
                let mut deep = if over.is_some() { -4.0 } else { gap(self.plan, i, &s, w) + wall + 6.0 };
                // Rura w basenie konczy sie dopiero nad dnem.
                if let Some((pts, _)) = crate::scene::dip::dip(self.plan, i).filter(|_| e.1 == 1) { (s.at, s.dir, deep) = (pts[2], [0.0, -1.0], 4.0) }
                let c = [s.at[0] - s.dir[0] * deep, s.at[1] - s.dir[1] * deep];
                let half = [if s.dir[0] != 0.0 { 5.0 } else { w / 2.0 }, if s.dir[1] != 0.0 { 5.0 } else { w / 2.0 }];
                let much = f.v * w * if (e == q.to) == fwd { 1.0 } else { -1.0 };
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
    /// Nad lustrem woda wpada zwyklym strumieniem, ktory rozrywa sie w locie. Gdyby spadala przy scianie zwartym slupem, wygladaloby to jak drugie lustro.
    fn ring(&self, i: &Item, wall: f32, skip: &[Role], level: f32) -> Vec<Tap> {
        self.taps(i, wall, skip).into_iter().map(|t| {
            if t.water > 0.0 && t.r[3] < level { Tap { water: 0.4 * t.water, gas: 0.0, ..t } } else { Tap { v: t.v.map(|v| 0.3 * v), ..t } }
        }).collect()
    }

    /// Naczynie: ksztalt, prostokat, ktory sie liczy, i to, co ma w nim byc.
    pub(crate) fn vat(&self, i: &Item) -> Option<(Form, [f32; 4], Want)> {
        let (p, plan, b) = (self.p, self.plan, i.bounds());
        let inset = |w: f32| [b[0] + w, b[1] + w, b[2] - w, b[3] - w];
        let round = |w: f32, r: f32| Form::Round { full: inset(w), r: (r - w).max(0.0) };
        let zone = plan.first(Core).map_or([0.0; 4], |c| c.bounds());
        Some(match i.kind {
            Vessel if i.drum => {
                let taps = self.ring(i, crate::rbmk::SKIN, &[Role::Injection, Role::Reserve], surface(plan, i, p));
                return self.drum(i, taps).filter(|_| plan.hot(i));
            }
            Vessel if !plan.pebbles() && plan.hot(i) => {
                let y = surface(plan, i, p);
                let boil = if p.spec.heavy { if p.bath.t > 100.0 { 0.3 } else { 0.0 } } else { (p.void * 1.1).clamp(0.0, 0.8) as f32 };
                let want = Want {
                    level: Some(y).filter(|_| !p.fallen),
                    warm: warmth(if p.spec.heavy { p.bath.t } else { p.water_t() }),
                    // Nad moderatorem jest hel, a nie para, dopoki sam moderator nie wrze.
                    steam: if if p.spec.heavy { p.bath.t < 100.0 } else { p.pressure() < 2.0 } { 0.25 } else { 1.0 }, cream: 1.0, boil, zone, open: false,
                    taps: if p.spec.heavy { vec![] } else { self.ring(i, 11.0, &[], y) },
                };
                (round(11.0, curve(plan, i)), inset(11.0), want)
            }
            Boiler => {
                let want = Want {
                    level: Some(drum(i, self.boiler())), warm: warmth(p.vessel.s.t),
                    steam: if p.vessel.s.p < 2.0 { 0.25 } else { 1.0 }, cream: 1.0,
                    boil: (p.primary.given / p.spec.rated * 0.5).clamp(0.0, 0.55) as f32,
                    zone: [b[0] + 0.25 * i.size[0], b[1] + 0.42 * i.size[1], b[2] - 0.25 * i.size[0], b[1] + 0.88 * i.size[1]], open: false,
                    taps: self.ring(i, 9.0, &[Role::HotLeg, Role::ColdLeg], drum(i, self.boiler())),
                };
                (round(9.0, curve(plan, i)), inset(9.0), want)
            }
            Pressurizer => {
                let mut taps = self.taps(i, 9.0, &[]);
                let k = p.keeper.spraying as f32;
                if k > 0.02 { taps.push(Tap { r: [b[0] + 18.0, b[1] + 18.0, b[2] - 18.0, b[1] + 24.0], v: [0.0, 90.0], water: 900.0 * k, warm: self.leg(Role::ColdLeg).warm[0], ..Default::default() }) }
                let want = Want {
                    level: Some(drum(i, p.primary.level as f32)), warm: warmth(crate::steam::at_p(p.primary.p.max(1.0)).t), steam: 1.0, cream: 1.0,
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
            Heater => {
                let on = (8.0 * p.regen.bled as f32).min(1.0);
                let mut taps = self.taps(i, 8.0, &[Role::Feed]);
                let gas: f32 = taps.iter().map(|t| t.gas.max(0.0)).sum();
                // Para znika przy rurkach, a krople spadaja na dno, skad zabiera je pompka.
                taps.push(Tap { r: [b[0] + 26.0, b[1] + 0.4 * i.size[1], b[2] - 26.0, b[1] + 0.7 * i.size[1]], v: [0.0, 20.0], water: 500.0 * on, gas: -gas, warm: warmth(p.regen.tap), ..Default::default() });
                // Z peknietej rurki tryska w gore woda pod cisnieniem reaktora.
                if p.wet.tube > 0.0 && p.feed > 1.0 {
                    let (x, y) = (i.center()[0], b[1] + 0.55 * i.size[1]);
                    taps.push(Tap { r: [x - 5.0, y - 5.0, x + 5.0, y + 3.0], v: [140.0, -190.0], water: 300.0 + 1100.0 * p.wet.tube as f32, warm: warmth(p.regen.before), ..Default::default() });
                }
                let want = Want { level: Some(brimmed(i, p)), warm: warmth(p.regen.tap.max(p.regen.before)), steam: 0.1 + 0.75 * on, cream: 0.9, taps, ..Default::default() };
                (round(8.0, 16.0), inset(8.0), want)
            }
            LowTurbine => {
                let (d, on) = (separator(i), ((p.steam - p.around) / p.spec.steam.max(1.0e-6)).clamp(0.0, 1.0) as f32);
                // Blachy hamuja pare, wiec nie burzy wody pod soba.
                let mut taps: Vec<Tap> = self.taps(i, SKIN, &[Role::Exhaust]).into_iter().map(|t| Tap { v: t.v.map(|v| 0.25 * v), ..t }).collect();
                let gas: f32 = taps.iter().map(|t| t.gas.max(0.0)).sum();
                let (x, hot) = ((d[0] + d[2]) / 2.0, warmth(crate::steam::at_p((0.15 * p.vessel.s.p).max(1.0)).t));
                // Sucha para wychodzi gora, a krople z blach zostaja.
                taps.push(Tap { r: [x - 9.0, d[1] + SKIN, x + 9.0, d[1] + SKIN + 8.0], v: [0.0, -60.0], water: 0.0, gas: -gas, warm: hot });
                taps.push(Tap { r: [d[0] + 10.0, d[1] + 12.0, d[2] - 10.0, sump(i).min(brimmed(i, p)) - 4.0], v: [0.0, 20.0], water: 260.0 * on, gas: 0.0, warm: hot });
                let own = [d[0] + SKIN, d[1] + SKIN, d[2] - SKIN, d[3] - SKIN];
                (Form::Round { full: own, r: 12.0 - SKIN }, own, Want { level: Some(brimmed(i, p)), warm: hot, steam: 0.1 + 0.75 * on, cream: 0.8, taps, ..Default::default() })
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
            // Do rozerwanego okretu wlewa sie morze, a to rysuje karta.
            Containment if p.holed > 0.0 => return None,
            Containment => {
                let y = pond(i, plan, p);
                let full = inset(16.0);
                if y >= full[3] { return None }
                // Liczy sie tylko dol obudowy, o dwa skoki wyzej niz woda.
                let top = (y - 45.0 - ((y - b[1]) % 120.0)).max(full[1]);
                // Nad rozzarzonym stopem, ktory wypadl ze zbiornika, woda wrze.
                let (boil, zone) = match plan.first(Vessel).filter(|v| p.fallen && i.holds(v.center())) {
                    Some(v) => {
                        let (x, half) = (v.center()[0], 0.36 * v.size[0]);
                        (seethe(p), [x - half, full[3] - 34.0, x + half, full[3] - 8.0])
                    }
                    None => (0.0, [0.0; 4]),
                };
                (Form::Round { full, r: 24.0 }, [full[0], top, full[2], full[3]], Want { level: Some(y), warm: ((p.pool - 25.0) / 90.0).clamp(0.0, 1.0) as f32, boil, zone, taps: if p.quench.size > 0.0 { vec![] } else { self.taps(i, 0.0, &[]) }, ..Default::default() })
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
                (round(7.0, 15.0), inset(7.0), Want { level: Some(stock(i, p)), taps: self.taps(i, 7.0, &[]), ..Default::default() })
            }
            _ => return None,
        })
    }

    /// Zbiornik zrzutowy PWR: para wychodzi dziurkami pod woda i zaraz znika, a gdy woda jest goraca, wrze.
    fn tub(&self) -> Option<(u32, (Form, [f32; 4], Want))> {
        let (c, q) = (crate::scene::tub(self.plan, self.check).filter(|_| self.p.holed == 0.0)?, &self.p.quench);
        let (i, s, on) = (c.inner(), c.sparger(), (q.into / (0.01 * self.p.spec.rated)).clamp(0.0, 1.0) as f32);
        let warm = crate::scene::tub::chill(q);
        let mut taps = vec![];
        if on > 0.01 { taps.push(Tap { r: s, v: [0.0, -50.0], water: 0.0, gas: 2200.0 * on.sqrt(), warm }) }
        // Przez krociec po membranie wychodzi tyle samo pary.
        let d = c.disc;
        if q.burst && on > 0.01 { taps.push(Tap { r: [d[0] - 6.0, i[1] + 1.0, d[0] + 6.0, i[1] + 7.0], v: [0.0, -120.0], water: 0.0, gas: -2200.0 * on.sqrt(), warm }) }
        let hot = ((q.t - 60.0) / 40.0).clamp(0.0, 1.0) as f32;
        let want = Want { level: Some(c.brim(q)), warm, steam: 0.7 * hot, boil: on.sqrt() * (0.25 + 0.35 * hot), zone: [s[0], s[1], s[2], i[3]], taps, ..Default::default() };
        Some((c.house, (Form::Round { full: i, r: c.round() - crate::scene::tub::SKIN }, i, want)))
    }

    /// Wezownica, rurki wytwornicy i turbina.
    fn inner(&self, i: &Item) -> Option<(Vec<V2>, f32, Flow)> {
        let (p, s) = (self.p, self.m.speed);
        match i.kind {
            Boiler => {
                let (hot, cold) = (self.leg(Role::HotLeg), self.leg(Role::ColdLeg));
                Some((vec![], 0.0, Flow { warm: [hot.warm[0], cold.warm[0]], ..hot }))
            }
            Condenser | Exchanger => {
                let (t0, t1) = coolant(p);
                let dry = self.dry();
                let back = if self.check.top { -1.0 } else { 1.0 };
                let warm = if self.check.top { [t1, t0] } else { [t0, t1] };
                Some((snake(i), bore(i.kind, 2), Flow { v: if dry { 0.0 } else { s[6] * back }, warm, fill: if dry { Fill::None } else { Fill::Full }, ..Default::default() }))
            }
            Heater => {
                let gear = self.check.gear(i.id);
                let warm = [warmth(p.regen.before), warmth(p.feed_temp)];
                // Ciag bez skraplacza albo reaktora nie jest obiegiem i nic nim nie plynie.
                let live = gear.0 == Role::Feed;
                Some((coil(i), bore(Heater, 0), Flow { v: if !live { 0.0 } else if gear.1 { s[5] } else { -s[5] }, warm: if gear.1 { warm } else { [warm[1], warm[0]] }, fill: Fill::Full, ..Default::default() }))
            }
            Pool if i.fuel != Fuel::Magic => self.dipped(i),
            Pool => {
                let (pts, w) = crate::scene::spout(self.plan)?;
                Some((pts, w, Flow { v: if p.tap { 90.0 } else { 0.0 }, fill: Fill::Full, ..Default::default() }))
            }
            Turbine | LowTurbine => {
                let (b, low) = (casing(i), i.kind == LowTurbine);
                let y = (b[1] + b[3]) / 2.0;
                let load = (p.steam - p.around) as f32 / p.spec.steam.max(1.0e-6) as f32;
                let live = p.steam > 0.02 * p.spec.steam && p.valve > 0.01;
                let x = if i.flip { [b[2] - 8.0, b[0] + 8.0] } else { [b[0] + 8.0, b[2] - 8.0] };
                Some((vec![[x[0], y], [x[1], y]], b[3] - b[1] - 18.0, Flow { v: s[0], steam: if live { (0.35 + 0.5 * load.clamp(0.0, 1.0)) * if low { 0.75 } else { 1.0 } } else { 0.0 }, cream: if low { 0.5 } else { 0.8 }, ..Default::default() }))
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
/// Lustro wody na dnie obudowy: to, co wycieklo, zbiera sie na ok. 90 m2 podlogi. Suche dno PWR jest na wysokosci samej podlogi.
pub fn pond(i: &Item, plan: &Plan, p: &Plant) -> f32 {
    let b = i.bounds();
    if p.spec.dry() {
        // Woda rozlewa sie na okraglej podlodze, na ktorej jedna czwarta zajmuja sciany i urzadzenia.
        let wide = (i.size[0] / plan.unit) as f64;
        let deep = (p.spilt() / 1000.0 / (0.75 * std::f64::consts::FRAC_PI_4 * wide * wide)) as f32 * plan.unit;
        let floor = b[3] - 16.0;
        // Ponizej kilku ton to tylko mokra podloga.
        return if p.spilt() < 2.0 * p.spec.rated { floor } else { floor - deep.clamp(3.0, 0.5 * i.size[1]) };
    }
    let floor = 90.0 * (p.spec.sump / 5.0e6).powf(2.0 / 3.0);
    let rise = ((p.pool_mass - p.spec.sump) / 1000.0 / floor) as f32 * plan.unit;
    (b[3] - 0.13 * i.size[1] - rise).clamp(b[1] + 0.45 * i.size[1], b[3] - 20.0)
}

/// Jak mocno wrze woda nad stopem, ktory wypadl ze zbiornika.
pub fn seethe(p: &Plant) -> f32 {
    if p.fallen { 0.38 * ((p.slag_t - 250.0) / 1300.0).clamp(0.0, 1.0).sqrt() as f32 } else { 0.0 }
}

/// Wysokosci pikseli rury na rysunku; przed poczatkiem i za koncem rura idzie prosto dalej.
fn heights(way: &[Bend], head: f32, len: f32, n: usize, m: usize, w: f32, cell: f32) -> Vec<f32> {
    let mut ys = vec![0.0; n * m];
    for i in 0..n {
        let s = (i as f32 + 0.5) * cell - head;
        for r in 0..m {
            let t = ((r as f32 + 0.5) / m as f32 - 0.5) * w;
            let Some(b) = way.iter().find(|b| s <= b.done + b.len + 0.01).or(way.last()) else { continue };
            // Kierunek w tym miejscu bierze sie z roznicy, wiec w kolanku tez jest dobry.
            let (at, out) = (s.clamp(0.0, len) - b.done, s - s.clamp(0.0, len));
            let near = if out > 0.0 { b.at(at, t)[1] - b.at(at - 0.1, t)[1] } else { b.at(at + 0.1, t)[1] - b.at(at, t)[1] };
            ys[r * n + i] = b.at(at, t)[1] + if out == 0.0 { 0.0 } else { (near / 0.1).round() * out };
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
            let own = drive(s.plan);
            let area: f32 = s.plan.items.iter().chain(own.iter().flat_map(|d| &d.items)).filter_map(|i| s.vat(i)).map(|v| size(v.1)).sum();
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

    /// Naczynie `key`: nowe albo to samo, ale z nowym stanem.
    fn tank(&mut self, key: Key, vat: Option<(Form, [f32; 4], Want)>) {
        let Some((form, b, want)) = vat else { self.tanks.remove(&key); return };
        match self.tanks.get_mut(&key) {
            Some(t) if t.at == [b[0], b[1]] => t.aim(want),
            _ => { let t = Tank::new(form, b, self.cell, want, &mut self.dice); self.tanks.insert(key, t); }
        }
    }
    fn sync(&mut self, s: &Sight) {
        // Naped okretu nie jest elementem projektu, ale plynie w nim to samo.
        let own = drive(s.plan);
        for i in s.plan.items.iter().chain(own.iter().flat_map(|d| &d.items)) {
            self.tank((i.id, 0), s.vat(i));
            if i.kind == Containment { self.tank((BATH - i.id, 0), s.tub().filter(|c| c.0 == i.id).map(|c| c.1)) }
            if i.drum {
                self.tank((BATH - i.id, 0), s.bath(i));
                for r in crate::rbmk::reeds(s.plan, i) { self.lane((i.id, r.key), &r.pts, r.w, [0.0; 2], s.reed(i, r.part), false) }
            }
            if let Some((pts, w, want)) = s.inner(i) {
                // Wytwornica ma same komory i rurki.
                if i.kind != Boiler { self.lane((i.id, 1), &pts, w, [0.0; 2], want, matches!(i.kind, Turbine | LowTurbine) && i.flip) }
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
            // Otwory w scianach sa dalszym ciagiem rury.
            let w = pipe_width(role);
            let neck = |e: End| s.plan.item(e.0).map_or(0.0, |i| reach(s.plan, i, e.1, w));
            let (a, b) = if fwd { (q.from, q.to) } else { (q.to, q.from) };
            self.lane((q.id, 2), &pts, w, [neck(a), neck(b)], s.flow(q.id), false);
        }
        for i in s.plan.items.iter().filter(|i| i.kind == Vessel) {
            for (id, _, pts, w) in hoods(s.plan, s.check, i, &s.p.spec) { self.lane((id, 3), &pts, w, [0.0; 2], s.flow(id), false) }
        }
        for i in s.plan.items.iter().filter(|i| i.kind == Vessel) {
            for (n, pts, w, want) in s.headers(i) { self.lane((i.id, n), &pts, w, [0.0; 2], want, false) }
        }
        for q in own.iter().flat_map(|d| &d.pipes) {
            let Some(c) = s.check.chains.iter().find(|c| c.role == q.role) else { continue };
            self.lane((q.id, 2), &q.pts, q.w, q.necks(), s.flow(c.pipes[if q.role == Role::Exhaust { 0 } else { c.pipes.len() - 1 }].0), false);
        }
    }
    fn lane(&mut self, key: Key, pts: &[V2], w: f32, necks: [f32; 2], want: Flow, flip: bool) {
        if let Some(l) = self.lanes.get_mut(&key) { l.strip.aim(want); return }
        let (way, len) = bends(pts, w);
        let cell = self.cell;
        // Zawor bierze z obrazu sasiedniej rury kawalek dlugi na pol swojej szerokosci, takze gdy sama rura jest krotsza.
        let n = (((necks[0] + len + necks[1]).max(28.0) / cell).ceil() as usize + 1).min(SHEET[0] - 2);
        let m = (w / cell).round().max(1.0) as usize;
        let ys = heights(&way, necks[0], len, n, m, w, cell);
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
            let s = Sight { plan, check: &check, p: &p, m: Motion { speed: [160.0, 110.0, 0.0, 0.0, 140.0, 50.0, 60.0, 0.0, 0.0], open: [p.bypass as f32, p.relief as f32], ..Default::default() } };
            // Wielkosc piksela nie moze zalezec od tego, jak zajety jest komputer.
            (f.cost, f.rough) = (5.0, 1.0);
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
            // Obejscie odchodzi od rury parowej, wiec jego zawor jest przed ostatnia rura ciagu.
            let last = c.chains.iter().find(|x| x.role == role).unwrap().pipes.len() - 1;
            assert!(f.lanes[&pipe(&c, role, last - 1)].strip.sum().1 > 0.95, "{role:?}");
            assert!(f.lanes[&pipe(&c, role, last)].strip.sum().1 < 0.05, "{role:?}");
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
    /// Narysowane lustro stoi tam, gdzie w modelu, a wiec i w rurach, ktore wychodza ze zbiornika, takze gdy woda wrze.
    #[test]
    fn lustro_stoi_jak_w_rurach() {
        std::thread::scope(|t| for (fuel, k) in Fuel::ALL.into_iter().map(|f| (f, 1.0)).chain([(Fuel::Bwr, 1.2), (Fuel::Pwr, 1.2), (Fuel::Rbmk, 1.1)]) { t.spawn(move || {
            let plan = Plan::preset(fuel);
            let check = plan.check();
            let mut r = crate::run::Run::new(&check, &plan).unwrap();
            r.plant.vessel.m *= k;
            let (mut f, mut sheet) = (Fluid::default(), vec![]);
            let mut sum: BTreeMap<Key, [[f32; 2]; 3]> = BTreeMap::new();
            for n in 0..480 {
                r.step(TICK, &plan);
                (f.cost, f.rough) = (5.0, 1.0);
                let sight = Sight { plan: &plan, check: &check, p: &r.plant, m: r.motion };
                f.run(&sight, 1, TICK, &mut sheet);
                // Srednia z czterech sekund, bo wrzaca woda faluje.
                if n < 240 { continue }
                for (k, t) in &f.tanks {
                    // Walczak dostaje troche mniej wody, zeby lustro podbite przez mieszanine stalo tam, gdzie w modelu.
                    let low = plan.item(k.0).filter(|i| i.drum && k.1 == 0).and_then(|i| Some(sight.vat(i)?.2.level? - surface(&plan, i, &r.plant))).unwrap_or(0.0);
                    for (s, d) in sum.entry(*k).or_default().iter_mut().zip(t.drawn()) { if let Some(d) = d { *s = [s[0] + d - low, s[1] + 1.0] } }
                }
            }
            for (key, v) in sum {
                let Some(i) = plan.item(key.0).filter(|i| matches!(i.kind, Vessel | Boiler | Pressurizer | Pool | Containment | Injection)) else { continue };
                // Pod samym sufitem lustro widac tylko chwilami.
                let off = v.map(|s| if s[1] > 120.0 { s[0] / s[1] } else { 0.0 });
                println!("{fuel:?} x{k} {:?}: {off:.1?}", i.kind);
                // W okraglym zbiorniku ciezkiej wody nad lustrem jest tylko waski pasek.
                let most = if fuel == Fuel::Heavy && i.kind == Vessel { 12.0 } else { 6.0 };
                assert!(off.iter().all(|d| d.abs() < most), "{fuel:?} x{k} {:?}: {off:.1?}", i.kind);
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
        let mut top: BTreeMap<Key, [f32; 3]> = BTreeMap::new();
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
        top.into_iter().filter_map(|(k, v)| Some((plan.item(k.0)?.kind, v))).filter(|(k, _)| matches!(k, Vessel | Boiler | Pressurizer)).collect()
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
    /// Z peknietego basenu woda ubywa na rysunku tak szybko jak w modelu, a rury przy nim oprozniaja sie razem z nim.
    #[test]
    fn basen_oproznia_sie_jak_w_modelu() {
        let plan = Plan::preset(Fuel::Pool);
        let check = plan.check();
        for (wide, time) in [(0.35, 10), (0.1, 35)] {
            let mut r = crate::run::Run::new(&check, &plan).unwrap();
            r.plant.hole = Some(crate::plant::Break::Drain(wide, 0.0));
            let (mut f, mut sheet, mut all) = (Fluid::default(), vec![], 0.0);
            let wet = |f: &Fluid, role, n| f.lanes[&pipe(&check, role, n)].strip.sum().0;
            for n in 0..time * 60 {
                r.step(TICK, &plan);
                (f.cost, f.rough) = (5.0, 1.0);
                f.run(&Sight { plan: &plan, check: &check, p: &r.plant, m: r.motion }, 1, TICK, &mut sheet);
                let t = f.tanks.iter().find(|(k, _)| plan.item(k.0).unwrap().kind == Pool).unwrap().1;
                let ((have, goal), (hole, over), t) = (t.sum(), t.mess(4.0), n as f32 / 60.0);
                if n == 0 { all = goal as f32 }
                assert!((have as f32 - goal as f32).abs() < 0.1 * all, "po {t:.1} s: {have} zamiast {goal}");
                // Sama liczba czastek nie wystarczy: rzadka woda dlugo stala ponad lustrem z modelu, gdy rura obok byla juz pusta.
                assert!(wide > 0.2 || n < 900 || hole < 0.02 && over < 0.012, "po {t:.1} s: dziury {hole:.3}, woda nad lustrem {over:.3}");
            }
            assert!(r.plant.level() < 0.2 && wet(&f, Role::PoolOut, 0) < 0.05, "{} m, {}", r.plant.level(), wet(&f, Role::PoolOut, 0));
            // Powrot za sciana lezy nizej niz wejscie do basenu, wiec woda w nim zostaje. Rura w samym basenie oproznia sie razem z nim.
            let inside = f.lanes[&(plan.first(Pool).unwrap().id, 1)].strip.sum().0;
            assert!(wet(&f, Role::PoolIn, 0) > 0.5 && inside < 0.1, "powrot {}, w basenie {inside}", wet(&f, Role::PoolIn, 0));
            assert!(wet(&f, Role::PoolOut, 1) > 0.95, "za pompa wode trzyma zawor zwrotny");
        }
    }
    /// Pasek rury, ktorej kolejne kolumny maja srodek na tych wysokosciach: jaka czesc kazdej kolumny zajmuje po chwili woda.
    fn fills(mid: &[f32], fill: Fill) -> Vec<f32> {
        let (n, m) = (mid.len(), 8);
        let ys = (0..n * m).map(|k| mid[k % n] + (k / n) as f32 * 2.0 - 7.0).collect();
        let mut dice = Dice(7);
        // Zaczyna od pustej, wiec widac tez, czy woda dochodzi wszedzie, gdzie ma stac.
        let mut s = Strip::new(n, m, ys, 2.0, Flow::default(), &mut dice);
        s.aim(Flow { fill, ..Default::default() });
        for _ in 0..240 { s.step(&mut dice) }
        (0..n).map(|i| (0..m).filter(|r| s.img[r * n + i][0] > 0).count() as f32 / m as f32).collect()
    }
    /// Rura pelna tylko czesciowo: przy zbiorniku woda stoi w niej tak wysoko jak w nim, chyba ze trzyma ja pompa.
    #[test]
    fn rura_czesciowo_pelna() {
        let flat = [100.0; 60];
        let ends = |a, b, held| Fill::Ends { at: [a, b], held: [held, false] };
        assert!(fills(&flat, ends(100.0, SHUT, false)).iter().all(|w| *w == 0.5), "woda do polowy rury");
        assert!(fills(&flat, ends(120.0, SHUT, false)).iter().all(|w| *w == 0.0), "lustro nizej niz wylot");
        assert!(fills(&flat, ends(80.0, SHUT, false)).iter().all(|w| *w == 1.0), "wylot zakryty");
        // Pompa ciagnie wode w dol: poziomy odcinek ma lustro zbiornika, a pionowy jest pelny.
        let down: Vec<f32> = (0..60).map(|i| 100.0 + 4.0 * (i as f32 - 30.0).max(0.0)).collect();
        let w = fills(&down, ends(100.0, SHUT, true));
        assert!(w[5] == 0.5 && w[50] == 1.0, "{w:?}");
        // Syfon: z odslonietego konca woda schodzi, a za progiem zostaje.
        let hump: Vec<f32> = (0..60).map(|i| 60.0 + 3.0 * (i as f32 - 30.0).abs()).collect();
        let w = fills(&hump, ends(DRY, SHUT, false));
        assert!(w[5] == 0.0 && w[55] == 1.0, "{w:?}");
        // Pekla: do dziury tloczy pompa, a za nia jest pusto.
        let w = fills(&flat, Fill::Torn { at: 60.0, line: [SHUT, DRY] });
        assert!(w[10] == 1.0 && w[50] == 0.0, "{w:?}");
        // Rura z para: przy zbiorniku woda dolem, pionowy odcinek pelny ponizej lustra i suchy powyzej.
        let w = fills(&flat, Fill::Below([100.0, DRY]));
        assert!(w.iter().all(|w| *w == 0.5), "{w:?}");
        let w = fills(&down, Fill::Below([100.0, DRY]));
        assert!(w[5] == 0.5 && w[50] == 1.0, "{w:?}");
        let up: Vec<f32> = down.iter().map(|y| 200.0 - y).collect();
        let w = fills(&up, Fill::Below([100.0, DRY]));
        assert!(w[5] == 0.5 && w[45..].iter().all(|w| *w == 0.0), "{w:?}");
        // Do syfonu za suchym progiem woda z naczynia nie dojdzie.
        let w = fills(&hump, Fill::Below([100.0, DRY]));
        assert!(w[5] == 1.0 && w[30] == 0.0 && w[55] == 0.0, "{w:?}");
        // Koniec pod woda, a nad nia sucho.
        let w = fills(&down, Fill::Below([DRY, 150.0]));
        assert!(w[5] == 0.0 && w[55] == 1.0, "{w:?}");
    }
    /// Gdy lustro w zbiorniku wypada w polowie rury, rura jest w polowie pelna: woda dolem, para albo powietrze gora. Tak samo przy kazdym
    /// zbiorniku, takze w scianie, a za pompa, ktora tloczy, rura zostaje pelna.
    #[test]
    fn rura_zalana_do_lustra() {
        /// Reaktor, zbiornik i jego przylacze, rola rury, czy woda plynie i pokretlo, ktore podnosi lustro.
        type Case = (Fuel, Kind, usize, Role, bool, fn(&mut Plant, f64));
        let mass: fn(&mut Plant, f64) = |p, u| p.vessel.m *= 2.5 * u;
        let cases: &[Case] = &[
            (Fuel::Pool, Pool, 0, Role::PoolOut, false, mass),
            (Fuel::Pool, Pool, 0, Role::PoolOut, true, mass),
            (Fuel::Pool, Pool, 1, Role::PoolIn, false, mass),
            (Fuel::Bwr, Vessel, 1, Role::Bypass, false, mass),
            (Fuel::Bwr, Vessel, 1, Role::Relief, false, mass),
            (Fuel::Bwr, Vessel, 2, Role::Feed, false, mass),
            (Fuel::Bwr, Vessel, 3, Role::Injection, false, mass),
            (Fuel::Pwr, Boiler, 1, Role::Bypass, false, mass),
            (Fuel::Pwr, Boiler, 2, Role::Feed, false, mass),
            (Fuel::Pwr, Pressurizer, 1, Role::Relief, false, |p, u| p.primary.level = u),
            (Fuel::Pwr, Vessel, 1, Role::HotLeg, false, |p, u| { let l = p.spec.primary.unwrap(); (p.primary.boiling, p.recirc, p.primary.water) = (true, 0.0, l.bare[1] + (3.0 * l.bare[0] - l.bare[1]) * u) }),
            (Fuel::Bwr, Injection, 0, Role::Injection, false, |p, u| p.backup.lines[0].left = 0.5 * u),
            (Fuel::Bwr, Injection, 0, Role::Injection, true, |p, u| p.backup.lines[0].left = 0.5 * u),
            (Fuel::Pwr, Accumulator, 0, Role::Reserve, true, |p, u| p.backup.units.iter_mut().for_each(|x| x.left = u)),
            (Fuel::Bwr, Tower, 1, Role::Cold, true, |_, _| {}),
        ];
        for &(fuel, kind, n, role, runs, turn) in cases {
            let name = format!("{fuel:?} {kind:?} {role:?}, plynie {runs}");
            let mut plan = Plan::direct(fuel);
            if kind == Accumulator { plan.equip(kind, 200.0); }
            // Niska chlodnia ma basen na wysokosci swojej rury.
            if kind == Tower {
                let t = plan.first(Tower).unwrap().clone();
                let off = |h: f32| { let t = Item { size: [t.size[0], h], ..t.clone() }; (basin(&t) - t.socket(1).at[1]).abs() };
                plan.item_mut(t.id).unwrap().size[1] = (120..200).map(|h| h as f32).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap();
            }
            let check = plan.check();
            let base = check.plant().unwrap();
            let i = plan.first(kind).unwrap();
            let e = (i.id, n);
            let (y, w) = (plan.plug(i, n).at[1], pipe_width(role));
            let motion = Motion { speed: [if runs { 60.0 } else { 0.0 }; 9], ..Default::default() };
            let at = |u: f64| { let mut p = base.clone(); turn(&mut p, u); p };
            let line = |p: &Plant| Sight { plan: &plan, check: &check, p, m: motion }.level(e);
            // Pokretlo ustawia lustro na osi rury.
            let (mut lo, mut hi) = (0.001, 1.0);
            for _ in 0..40 { let mid = (lo + hi) / 2.0; if line(&at(mid)) > y { lo = mid } else { hi = mid } }
            let p = at(hi);
            let part = (y + w / 2.0 - line(&p)) / w;
            assert!((part - 0.5).abs() < 0.2, "{name}: lustro zajmuje {part} rury");
            let (mut f, mut sheet) = (Fluid::default(), vec![]);
            for _ in 0..30 { f.run(&Sight { plan: &plan, check: &check, p: &p, m: motion }, 1, TICK, &mut sheet); }
            let c = check.chains.iter().find(|c| c.role == role && c.pipes.iter().any(|q| plan.pipes.iter().any(|o| o.id == q.0 && (o.from == e || o.to == e)))).unwrap();
            let start = Sight { plan: &plan, check: &check, p: &p, m: motion }.far(c, true) == Some(e);
            let l = &f.lanes[&(c.pipes[if start { 0 } else { c.pipes.len() - 1 }].0, 2)];
            // Od wnetrza zbiornika przez sciane az na zewnatrz.
            let wet = |i: usize| (0..l.strip.m).filter(|r| l.strip.img[r * l.strip.n + i][0] > 0).count() as f32 / l.strip.m as f32;
            let q = plan.pipes.iter().find(|q| q.from == e || q.to == e).unwrap();
            let mut pts = plan.path(q);
            if q.to == e { pts.reverse() }
            // Kolanko jest juz poza przylaczem.
            let flat = bends(&pts, w).0.first().filter(|b| b.r == 0.0).map_or(0.0, |b| b.len.min(14.0));
            for k in 0..((reach(&plan, i, n, w) + flat) / f.cell) as usize - 1 {
                let k = if start { k } else { l.strip.n - 1 - k };
                assert!((wet(k) - part).abs() < 0.2, "{name}: kolumna {k} z {} pelna w {}, a powinna w {part}, prosto {flat}", l.strip.n, wet(k));
            }
            if role == Role::Feed {
                // Ta sama rura, gdy pompa tloczy, jest pelna.
                let m = Motion { speed: [60.0; 9], ..Default::default() };
                for _ in 0..60 { f.run(&Sight { plan: &plan, check: &check, p: &p, m }, 1, TICK, &mut sheet); }
                let q = c.pipes[c.pipes.len() - 1].0;
                assert!(f.lanes[&(q, 2)].strip.sum().0 > 0.98, "{name}: za pompa {}", f.lanes[&(q, 2)].strip.sum().0);
            }
        }
    }
    /// Otwor w scianie konczy sie rowno z jej wewnetrzna strona, takze gdy element jest odwrocony, obrocony albo powiekszony.
    #[test]
    fn otwory_siegaja_wnetrza() {
        for fuel in Fuel::ALL {
            let check = Plan::preset(fuel).check();
            let p = check.plant().unwrap();
            for (flip, turn, k) in [(false, 0, 1.0), (true, 0, 1.0), (false, 1, 1.0), (false, 0, 1.3), (true, 0, 0.8)] {
                let mut plan = Plan::preset(fuel);
                for i in &mut plan.items { (i.flip, i.rot, i.size) = (i.flip ^ flip, (i.rot + turn) % 4, i.size.map(|v| v * k)) }
                let s = Sight { plan: &plan, check: &check, p: &p, m: Motion::default() };
                // Rury CANDU koncza sie na kolektorach, a nie w zbiorniku, ktorego wode liczy `vat`.
                for i in plan.items.iter().filter(|i| !crate::header::has(&plan, i)) {
                    let Some((form @ Form::Round { .. }, ..)) = s.vat(i) else { continue };
                    for q in &plan.pipes {
                        for e in [q.from, q.to].iter().filter(|e| e.0 == i.id) {
                            let (Some(m), w) = (crate::scene::mouth(&plan, i, e.1), pipe_width(check.role(q.id).0)) else { continue };
                            for y in [-w / 2.0, 0.0, w / 2.0] {
                                let (d, side) = (m.deep(y), [-m.dir[1], m.dir[0]]);
                                let at = [0, 1].map(|a| m.at[a] + m.dir[a] * d + side[a] * y);
                                let off = form.far(at);
                                assert!(off.abs() < 1.5, "{fuel:?} {:?} przylacze {}, odwrocony {flip}, obrot {turn}, skala {k}: {off:.1} od sciany", i.kind, e.1);
                            }
                        }
                    }
                }
            }
        }
    }
    /// Czy ksztalt zakrywa ten punkt; te same wzory ma shape.wgsl.
    fn covers(s: &crate::paint::Shape, p: V2) -> bool {
        let (a, b, g) = ([s.ab[0], s.ab[1]], [s.ab[2], s.ab[3]], s.geo);
        let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.001);
        let (u, v) = ([(b[0] - a[0]) / len, (b[1] - a[1]) / len], [p[0] - a[0], p[1] - a[1]]);
        let (x, y) = (v[0] * u[0] + v[1] * u[1], u[0] * v[1] - u[1] * v[0]);
        let bite = |s: f32, side: f32, r: f32| { let (q, h) = (r.abs(), (r.abs() - s.min(side - s)).clamp(0.0, r.abs())); (q - (q * q - h * h).max(0.0).sqrt()) * r.signum() };
        match g[0] as u32 {
            0 => {
                let r = g[1].min((b[0] - a[0]).min(b[1] - a[1]) / 2.0);
                let far = Form::Round { full: s.ab, r }.far(p);
                far < 0.0 && (g[2] == 0.0 || far > -g[2]) && (g[3] == 0.0 || p[1] > g[3])
            }
            1 => y.abs() < g[1] / 2.0 && x > 0.0 && x < len,
            4 => {
                let k = ((p[0] - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
                let tall = (b[1] - a[1]) / 2.0 * (g[1] + (1.0 - g[1]) * if s.alt[2] > 0.5 { 1.0 - k } else { k });
                p[0] > a[0] && p[0] < b[0] && (p[1] - (a[1] + b[1]) / 2.0).abs() < tall
            }
            7 => v[0].hypot(v[1]) < g[1],
            8 => {
                let (t, d) = (g[3].signum(), b);
                let turn = (v[0] * d[0] + v[1] * d[1]).atan2((v[0] * d[1] - v[1] * d[0]) * t);
                (v[0].hypot(v[1]) - g[3].abs()).abs() < g[1] / 2.0 && turn > 0.0 && turn < std::f32::consts::FRAC_PI_2
            }
            10 => {
                let back = s.alt[3] > 1.5;
                let deep = bite(g[2] + if back { -y } else { y }, g[3], s.alt[1]) - bite(g[2], g[3], s.alt[1]);
                y.abs() < g[1] / 2.0 && if back { x < len && x > -deep } else { x > 0.0 && x < len + deep }
            }
            _ => false,
        }
    }
    /// Jak szeroka jest rura w tym miejscu, patrzac w poprzek kierunku `d`. Na wierzchu jest tam woda, para albo puste wnetrze, a nie stal
    /// i beton. Kolnierz obejmuje rure o szerokosci `w`, wiec sie nie liczy.
    fn light(paint: &crate::paint::Paint, metal: crate::paint::Col, w: f32, at: V2, d: V2) -> f32 {
        let ring = |s: &crate::paint::Shape| s.geo[0] == 1.0 && s.geo[1] == w + 14.0 && (s.ab[0] - s.ab[2]).abs() + (s.ab[1] - s.ab[3]).abs() < 5.1;
        let clear = |p: V2| paint.shapes.iter().rev().find(|s| s.col[3] > 0.6 && !ring(s) && covers(s, p)).is_some_and(|s| !matches!(s.mat[0] as u32, 3 | 7) && s.col != metal);
        [-1.0, 1.0].map(|k| (0..80).map(|n| n as f32 * 0.5).find(|y| !clear([at[0] - d[1] * k * y, at[1] + d[0] * k * y])).unwrap_or(40.0)).iter().sum()
    }
    /// Rura ma te sama srednice przed przylaczem i za nim: w scianie, w krocu, w wezownicy i przy armaturze. Zawsze liczy sie to, co widac
    /// na wierzchu: od osi rury na boki az do pierwszej blachy. Kazde przylacze stoi tu samo, z prosta rura do pompy obok.
    #[test]
    fn rury_maja_srednice_przylaczy() {
        use crate::plan::DIRS;
        use crate::scene::{mouth, width, Look, Scene};
        let bad = std::sync::Mutex::new(vec![]);
        std::thread::scope(|t| for fuel in Fuel::ALL { let bad = &bad; t.spawn(move || {
            let whole = Plan::preset(fuel);
            let check = whole.check();
            let p = check.plant().unwrap();
            for (q, e) in whole.pipes.iter().flat_map(|q| [(q, q.from), (q, q.to)]) {
                for (flip, k, power) in [(false, 1.0, 1.0), (true, 1.0, 0.3), (false, 1.3, 2.0), (true, 0.7, 0.6)] {
                    let mut i = whole.item(e.0).unwrap().clone();
                    if i.kind == Containment { continue }
                    (i.flip, i.power) = (i.flip ^ flip, power);
                    if !i.kind.inline() { i.size = i.size.map(|v| v * k) }
                    let s = whole.plug(&i, e.1);
                    let other = if e == q.from { q.to } else { q.from };
                    let mut far = Item { id: other.0, kind: Pump, size: Pump.size(), rot: DIRS.iter().position(|d| *d == s.dir).unwrap() as u8, ..i.clone() };
                    far.at = [0, 1].map(|a| s.at[a] + 200.0 * s.dir[a] - far.size[a] / 2.0);
                    let core = whole.items.iter().filter(|c| c.kind == Core && matches!(i.kind, Vessel | Pool | Reflector)).cloned();
                    let pipe = Pipe { from: e, to: (other.0, 0), via: vec![], ..q.clone() };
                    let plan = Plan { items: core.chain([far, i.clone()]).collect(), pipes: vec![pipe], hull: None, ..whole.clone() };
                    let (mut f, mut sheet, w) = (Fluid::default(), vec![], width(&whole, &check, q.id));
                    f.run(&Sight { plan: &plan, check: &check, p: &p, m: Motion::default() }, 1, TICK, &mut sheet);
                    for look in [Look::Blocks, Look::Real] {
                        let mut paint = crate::paint::Paint::new();
                        let mut scene = Scene { p: &mut paint, plan: &plan, check: &check, hall: None, run: Some((&p, Motion::default())), fluid: Some(&f), look, org: [0.0; 2], zoom: 1.0, ui: 1.0, time: 0.0 };
                        scene.draw_items();
                        let metal = scene.steel();
                        let half = i.size[0] / 2.0;
                        // Jak gleboko rura siega na pewno i jak dlugo ma po bokach blache.
                        let (deep, least) = match mouth(&plan, &i, e.1) {
                            Some(m) => (m.deep(0.0) - 1.0, m.deep(-w / 2.0).min(m.deep(w / 2.0)) - 1.0),
                            // Obudowa duzej pompy zaslania koniec rury, a przed mala widac krociec.
                            None if i.kind == Pump => (half - half * (0.75 + 0.25 * power.min(1.6)) - if look == Look::Real { 5.0 } else { 3.0 }, 0.0),
                            None if i.kind.inline() => (0.0, 0.0),
                            // Na koncu rury w chlodni lezy juz rozdzielacz.
                            None => (reach(&plan, &i, e.1, w) - if i.kind == Tower { 0.03 * i.size[0] + 3.0 } else { 6.0 }, 0.0),
                        };
                        for d in (0..=((deep + 10.0) / 2.0).max(5.0) as usize).map(|n| n as f32 * 2.0 - 9.7) {
                            if d > if i.kind == Pump { deep } else { deep.max(0.0) } { continue }
                            let wide = light(&paint, metal, w, [0, 1].map(|a| s.at[a] - s.dir[a] * d), s.dir);
                            if wide < w - 1.5 || d < least && wide > w + 1.5 { bad.lock().unwrap().push(format!("{fuel:?} {look:?} {:?} przylacze {}, {d} od przylacza: {wide} zamiast {w}, odwrocony {flip}, skala {k}, moc {power}", i.kind, e.1)) }
                        }
                    }
                }
            }
        }); });
        let mut bad = bad.into_inner().unwrap();
        bad.sort();
        assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
    }
    /// Rozgalezienie jest dalszym ciagiem rur: ma ich srednice, a lustro wody przechodzi przez nie tak jak przez prosta rure.
    #[test]
    fn rozgalezienie_jest_dalszym_ciagiem_rur() {
        use crate::plan::{Tap, DIRS};
        use crate::scene::{width, Look, Scene};
        // Reaktor, rura do odciecia, miejsce rozgalezienia i ktoredy idzie odnoga.
        let cases: [(Fuel, Role, usize, V2, &[V2]); 6] = [
            (Fuel::Bwr, Role::Relief, 0, [400.0, 200.0], &[]),
            (Fuel::Bwr, Role::Bypass, 0, [335.0, 200.0], &[[335.0, 150.0], [470.0, 150.0]]),
            (Fuel::Bwr, Role::Bypass, 0, [340.0, 70.0], &[]),
            (Fuel::Bwr, Role::Injection, 2, [420.0, 420.0], &[]),
            (Fuel::Pwr, Role::Injection, 2, [370.0, 500.0], &[]),
            (Fuel::Pwr, Role::Relief, 0, [380.0, 350.0], &[]),
        ];
        for (n, (fuel, role, cut, spot, via)) in cases.into_iter().enumerate() {
            let mut plan = Plan::direct(fuel);
            let chain = plan.check().chains.into_iter().find(|c| c.role == role).unwrap();
            let (id, fwd) = chain.pipes[cut];
            let q = plan.pipes.iter().find(|q| q.id == id).unwrap().clone();
            // Zostaje koniec przy armaturze.
            let loose = if (cut == 0) == fwd { q.to } else { q.from };
            plan.pipes.retain(|q| q.id != id);
            let (plan, arm) = plan.tie(Tap::Pipe(spot), Tap::Port(loose), via).unwrap_or_else(|| panic!("{n}"));
            let check = plan.check();
            for q in &plan.pipes {
                let all = check.chains.iter().filter(|c| c.pipes.iter().any(|x| x.0 == q.id)).map(|c| pipe_width(c.role)).fold(0.0, f32::max);
                assert_eq!(width(&plan, &check, q.id), all, "{n}: {:?} do {:?}", plan.item(q.from.0).unwrap().kind, plan.item(q.to.0).unwrap().kind);
            }
            let fork = plan.first(Joint).unwrap();
            let arms: Vec<(u32, V2, f32, bool)> = plan.pipes.iter().flat_map(|q| [(q, q.from), (q, q.to)]).filter(|a| a.1.0 == fork.id)
                .map(|(q, e)| (q.id, DIRS[e.1], width(&plan, &check, q.id), (e == q.from) == check.role(q.id).1)).collect();
            assert_eq!(arms.len(), 3);
            let mut p = check.plant().unwrap();
            // Lustro w BWR staje na osi rury, ktora wychodzi z boku zbiornika.
            let y = plan.first(Vessel).unwrap().socket(1).at[1];
            let half = n < 2;
            if half {
                let (full, mut lo, mut hi) = (p.vessel.m, 0.0, 2.5);
                for _ in 0..40 {
                    let mid = (lo + hi) / 2.0;
                    p.vessel.m = full * mid;
                    if (Sight { plan: &plan, check: &check, p: &p, m: Motion::default() }).level((plan.first(Vessel).unwrap().id, 1)) > y { lo = mid } else { hi = mid }
                }
            }
            let (mut f, mut sheet) = (Fluid::default(), vec![]);
            for _ in 0..30 { f.run(&Sight { plan: &plan, check: &check, p: &p, m: Motion::default() }, 1, TICK, &mut sheet); }
            for &(id, d, _, out) in arms.iter().filter(|_| half) {
                let l = &f.lanes[&(id, 2)].strip;
                let wet = |k: usize| (0..l.m).filter(|r| l.img[r * l.n + if out { k } else { l.n - 1 - k }][0] > 0).count() as f32 / l.m as f32;
                // Tuz za scianka rury, od ktorej odchodzi odnoga.
                let (now, want) = (wet(((12.0 + 4.0) / f.cell) as usize), if id != arm { 0.5 } else if d[1] > 0.0 { 1.0 } else { 0.0 });
                assert!((now - want).abs() < 0.2, "{n}: rura w strone {d:?} pelna w {now}, a powinna w {want}");
            }
            // Odnoga rury z woda tez jest pelna wody, a pary z para.
            for &(id, d, ..) in arms.iter().filter(|_| !half) {
                let wet = f.lanes[&(id, 2)].strip.sum().0;
                assert!(if n == 2 { wet < 0.02 } else { wet > 0.98 }, "{n}: rura w strone {d:?} pelna w {wet}");
            }
            for look in [Look::Blocks, Look::Real] {
                let mut paint = crate::paint::Paint::new();
                let mut scene = Scene { p: &mut paint, plan: &plan, check: &check, hall: None, run: Some((&p, Motion::default())), fluid: Some(&f), look, org: [0.0; 2], zoom: 1.0, ui: 1.0, time: 0.0 };
                scene.draw_items();
                let metal = scene.steel();
                for &(id, d, w, _) in &arms {
                    let side = arms.iter().filter(|a| a.1[0] * d[0] + a.1[1] * d[1] == 0.0).map(|a| a.2).fold(0.0, f32::max) / 2.0;
                    // Zakret moze byc tuz za rozgalezieniem, wiec mierzy sie w poprzek osi rury.
                    let q = plan.pipes.iter().find(|q| q.id == id).unwrap();
                    let mut pts = plan.path(q);
                    if q.to.0 == fork.id { pts.reverse() }
                    let way = bends(&pts, w).0;
                    for far in [1.3, 4.3, 7.3, 10.3, 14.3, 20.3, 26.3] {
                        let Some(b) = way.iter().find(|b| side + far < b.done + b.len) else { continue };
                        let (s, e) = (side + far - b.done, 0.1);
                        let (at, on) = (b.at(s, 0.0), b.at(s + e, 0.0));
                        let wide = light(&paint, metal, w, at, [0, 1].map(|a| (on[a] - at[a]) / e));
                        assert!((wide - w).abs() < 1.5, "{n} {look:?}: w strone {d:?}, {far} za scianka {wide} zamiast {w}");
                    }
                }
            }
        }
    }
    /// Awarie, ktore moze wywolac gracz: nazwa, reaktor i to, co sie dzieje w trzeciej sekundzie.
    type Mishap = (&'static str, Fuel, fn(&mut crate::run::Run, &Plan, &Check));
    fn snap(r: &mut crate::run::Run, plan: &Plan, check: &Check, role: Role) {
        let p = plan.pipes.iter().find(|p| check.role(p.id).0 == role).unwrap();
        let pts = plan.path(p);
        let s = pts.windows(2).max_by(|a, b| (a[0][0] - a[1][0]).abs().total_cmp(&(b[0][0] - b[1][0]).abs())).unwrap();
        r.burst([(s[0][0] + s[1][0]) / 2.0, (s[0][1] + s[1][1]) / 2.0], [0.0, -1.0], p.id, check, plan, 4.8);
    }
    fn crack(r: &mut crate::run::Run) {
        use crate::plant::Break;
        let k = r.plant.spec;
        (r.plant.ruptured, r.plant.hole) = (true, Some(if k.primary.is_some() { Break::Loop(0.3) } else { Break::Water(0.02 * k.area) }));
    }
    const MISHAPS: &[Mishap] = &[
        ("zbiornik", Fuel::Bwr, |r, _, _| crack(r)),
        ("zbiornik", Fuel::Pwr, |r, _, _| crack(r)),
        ("zbiornik", Fuel::Heavy, |r, _, _| crack(r)),
        ("rura parowa", Fuel::Bwr, |r, p, c| snap(r, p, c, Role::Main)),
        ("rura parowa", Fuel::Pwr, |r, p, c| snap(r, p, c, Role::Main)),
        ("woda zasilajaca", Fuel::Bwr, |r, p, c| snap(r, p, c, Role::Feed)),
        ("woda zasilajaca", Fuel::Pwr, |r, p, c| snap(r, p, c, Role::Feed)),
        ("chlodzenie", Fuel::Bwr, |r, p, c| snap(r, p, c, Role::Cold)),
        ("wylot turbiny", Fuel::Pwr, |r, p, c| snap(r, p, c, Role::Exhaust)),
        ("goraca nitka", Fuel::Pwr, |r, p, c| snap(r, p, c, Role::HotLeg)),
        ("zimna nitka", Fuel::Sub, |r, p, c| snap(r, p, c, Role::ColdLeg)),
        ("zimna nitka", Fuel::Heavy, |r, p, c| snap(r, p, c, Role::ColdLeg)),
        ("rura basenu", Fuel::Pool, |r, p, c| snap(r, p, c, Role::PoolOut)),
        ("rurka wytwornicy", Fuel::Pwr, |r, _, _| r.plant.tube = true),
        ("brak pradu", Fuel::Bwr, |r, _, _| r.plant.blackout()),
        ("brak pradu", Fuel::Pwr, |r, _, _| r.plant.blackout()),
        ("fala", Fuel::Bwr, |r, _, _| r.plant.drown()),
        ("wrzenie obiegu", Fuel::Pwr, |r, _, _| { (r.plant.injection_ok, r.plant.feed_on, r.plant.recirc_on) = (false, false, false); r.plant.hole = Some(crate::plant::Break::Loop(0.05)) }),
        ("Three Mile Island", Fuel::Pwr, |r, _, _| r.three_mile()),
        ("moderator", Fuel::Heavy, |r, _, _| r.plant.dump()),
        ("SCRAM", Fuel::Rbmk, |r, _, _| r.plant.trip(crate::plant::Trip::Manual)),
        ("stoja pompy", Fuel::Bwr, |r, _, _| (r.plant.feed_on, r.plant.recirc_on, r.plant.cooling_set) = (false, false, 0.0)),
        ("stoja pompy", Fuel::Pebble, |r, _, _| (r.plant.feed_on, r.plant.recirc_on, r.plant.cooling_set) = (false, false, 0.0)),
    ];
    /// W awarii nic na rysunku nie przeskakuje ani nie miga: lustra ida po trochu, a rura nie napelnia sie i nie oproznia w kolko.
    #[test]
    fn w_awariach_nic_nie_miga() {
        let bad = std::sync::Mutex::new(vec![]);
        std::thread::scope(|t| for (name, fuel, go) in MISHAPS { let bad = &bad; t.spawn(move || {
            let plan = Plan::preset(*fuel);
            let check = plan.check();
            let mut r = crate::run::Run::new(&check, &plan).unwrap();
            #[derive(Default)]
            struct Seen { kind: Option<u8>, turns: usize, stops: usize, runs: bool, last: f32, jump: f32, when: f32 }
            let mut seen: std::collections::BTreeMap<(u32, u8), Seen> = Default::default();
            for n in 0..100 * 60 {
                let sec = n as f32 / 60.0;
                if n == 180 { go(&mut r, &plan, &check) }
                r.speed = if sec > 60.0 { 10.0 } else { 1.0 };
                r.step(TICK, &plan);
                let s = Sight { plan: &plan, check: &check, p: &r.plant, m: r.motion };
                let mut note = |key, now: f32, first: bool, kind: Option<u8>, runs: bool| {
                    let e = seen.entry(key).or_default();
                    if first { (e.kind, e.runs, e.last) = (kind, runs, now) }
                    if kind != e.kind { (e.kind, e.turns) = (kind, e.turns + 1) }
                    if runs != e.runs { (e.runs, e.stops) = (runs, e.stops + 1) }
                    let d = (now - e.last).abs();
                    if d > e.jump && sec < 60.0 { (e.jump, e.when) = (d, sec) }
                    e.last = now;
                };
                for q in &plan.pipes {
                    let f = s.flow(q.id);
                    let kind = match f.fill { Fill::None => 0, Fill::Full => 1, Fill::Below(at) => if at[1] == DRY { 0 } else { 2 }, Fill::Ends { .. } => 1, Fill::Torn { .. } => 3 };
                    note((q.id, 2), 0.0, n == 0, Some(kind), f.v.abs() > 1.0);
                    // Poczatek rury z para zalewa inna woda niz jej koniec.
                    note((q.id, 3), 0.0, n == 0, Some(matches!(f.fill, Fill::Below(at) if at[0] != DRY) as u8), true);
                }
                for i in &plan.items {
                    // Suche dno PWR tez ma lustro: na wysokosci podlogi.
                    let (y, wet) = match s.vat(i) { Some((_, _, w)) => (w.level.unwrap_or(0.0), w.level.is_some()), None if i.kind == Containment => (pond(i, &plan, &r.plant), false), None => continue };
                    note((i.id, 0), y, n == 0, Some(wet as u8), true);
                }
                if let Some((house, (_, _, w))) = s.tub() { note((BATH - house, 0), w.level.unwrap(), n == 0, Some(1), true) }
            }
            for (k, e) in seen {
                let what = if k.1 == 0 { plan.item(k.0).map_or("zbiornik zrzutowy".into(), |i| format!("{:?}", i.kind)) } else { format!("rura {:?}", check.role(k.0).0) };
                if e.turns > 3 || e.stops > 6 || e.jump > 8.0 { bad.lock().unwrap().push(format!("{name} {fuel:?}, {what}: zmian {}, zatrzyman {}, skok {:.1} w {:.1} s", e.turns, e.stops, e.jump, e.when)) }
            }
        }); });
        let bad = bad.into_inner().unwrap();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// Pekniety zbiornik: lustro nad rdzeniem i przy scianach jest jedno i to z modelu, takze gdy z boku wpada woda z wtrysku.
    #[test]
    fn w_peknietym_zbiorniku_jest_jedno_lustro() {
        use crate::plant::Break;
        std::thread::scope(|t| for fuel in [Fuel::Bwr, Fuel::Test, Fuel::Pwr] { t.spawn(move || {
            let plan = Plan::preset(fuel);
            let check = plan.check();
            let mut r = crate::run::Run::new(&check, &plan).unwrap();
            let k = r.plant.spec;
            (r.plant.ruptured, r.plant.hole) = (true, Some(if k.primary.is_some() { Break::Loop(0.3) } else { Break::Water(0.02 * k.area) }));
            let (home, core) = (plan.first(Vessel).unwrap().bounds(), plan.first(Core).unwrap().bounds());
            let (mut f, mut sheet, mut sum) = (Fluid::default(), vec![], [[0.0; 2]; 3]);
            for n in 1..=24 * 60 {
                r.step(TICK, &plan);
                (f.cost, f.rough) = (5.0, 1.0);
                f.run(&Sight { plan: &plan, check: &check, p: &r.plant, m: r.motion }, 1, TICK, &mut sheet);
                if n <= 480 || n % 10 != 0 || r.plant.fallen { continue }
                let t = &f.tanks[&(plan.first(Vessel).unwrap().id, 0)];
                // Nad lustrem liczy sie tylko pas tuz nad nim: wyzej sa strumienie z rur.
                // Krople lecace z dyszy sa raz geste, raz rzadkie, wiec liczy sie srednia z czterech sekund.
                for (s, x) in sum.iter_mut().zip([[core[0], core[2]], [home[0], core[0]], [core[2], home[2]]]) { let m = t.mess_in(3.0, x[0], x[1]); (s[0], s[1]) = (s[0] + m.0 / 24.0, s[1] + m.1 / 24.0) }
                if n % 240 != 0 { continue }
                let [mid, left, right] = std::mem::take(&mut sum);
                println!("{fuel:?} {} s, poziom {:.2}: srodek {mid:.3?}, boki {left:.3?} {right:.3?}", n / 60, r.plant.level());
                for (hole, over, most) in [(mid[0], mid[1], 0.03), (left[0], left[1], 0.15), (right[0], right[1], 0.15)] {
                    assert!(hole < 0.06 && over < most, "{fuel:?} {} s: dziury {hole:.3}, woda nad lustrem {over:.3}", n / 60);
                }
            }
        }); });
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
            Scene { p: &mut paint, plan: &plan, check: &check, run: Some((&p, Motion::default())), hall: None, fluid: Some(&f), look: Look::Real, org: [0.0; 2], zoom: 1.0, ui: 1.0, time: 0.0 }.draw_items();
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
            // W rurze zaworu bezpieczenstwa RBMK nic nie plynie, dopoki zawor jest zamkniety.
            let shut: Vec<u8> = plan.items.iter().flat_map(|i| crate::rbmk::reeds(&plan, i)).filter(|r| matches!(r.part, crate::rbmk::Part::Dump(_))).map(|r| r.key).collect();
            for (k, l) in f.lanes.iter().filter(|(k, _)| k.1 > 2 && plan.item(k.0).is_some_and(|i| !i.drum || !shut.contains(&k.1)) || k.0 == u32::MAX) {
                assert!(l.strip.want.v != 0.0 && l.strip.img != later.lanes[k].strip.img, "{fuel:?}, {k:?}: stoi, {:?}", l.strip.want);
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
