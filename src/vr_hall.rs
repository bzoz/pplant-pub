//! Hala paliwa dla widoku 3D: to samo, co rysuje `scene_refuel`, przepisane do ukladu i stanu strony, zeby kaseta wisiala tam,
//! gdzie na schemacie. Miejsca pochodza z `refuel::Site`, ruch z `hall::Hall`. Wspolrzedne sa z rysunku: x w prawo, y w dol.

use crate::hall::{Cask, Load, Rod, Spot, CASK, CELLS, LOAD, LONG, LOTS, MOST, SAFE};
use crate::plan::{Kind, Plan};
use crate::run::Run;
use crate::scene::{fierce, serving};
use serde_json::{json, Value};

/// Tyle liczb o hali lezy na samym koncu stanu.
pub const HALL: usize = 144;
const _: () = assert!(HALL % 4 == 0 && MOST == 32 && LOTS == 8 && CELLS == 4 && LOAD == 4);
/// Puste miejsce; pelne ma wypalenie wzgledem calego.
const NONE: f32 = -1.0;
/// Najwiecej miejsc w rdzeniu i czesci nad nim.
const CORE: usize = 16;
const PARTS: usize = 4;

/// Miejsca i miary hali; `at` mowi, gdzie zaczyna sie jej stan. Brak, gdy na rysunku nie da sie wymieniac paliwa.
pub fn layout(plan: &Plan, run: &Run, at: usize) -> Value {
    let site = match &run.hall {
        Some(h) => h.site.clone(),
        None => match crate::refuel::site(plan, &run.plant.spec) { Ok(s) if plan.first(Kind::Store).is_some() => s, _ => return Value::Null },
    };
    let parts: Vec<Value> = run.hall.as_ref().map_or(vec![], |h| h.parts.iter().enumerate().map(|(n, p)| json!({ "kind": p, "half": h.half(n), "tall": h.tall(n), "seat": h.seat(n), "tray": h.tray(n), "wet": p.wet() })).collect());
    json!({ "at": at, "site": site, "parts": parts, "long": LONG, "tall": CASK, "safe": SAFE, "groups": run.plant.groups().min(CORE), "wheels": crate::refuel::WHEELS, "slab": crate::refuel::SLAB, "wide": crate::refuel::WALL })
}

fn cells(c: Option<&Cask>, span: f64) -> [f32; CELLS] {
    c.map_or([NONE; CELLS], |c| c.rods.map(|r| r.map_or(NONE, |r| burnt(&r, span))))
}
/// Barwa kasety: wypalenie wzgledem calego, a rozszczelniona ma dodane dwa.
fn burnt(r: &Rod, span: f64) -> f32 {
    (r.burn / span).clamp(0.0, 1.0) as f32 + if r.broken { 2.0 } else { 0.0 }
}

/// Dopisuje stan hali. Bez niej zostaja same zera i puste miejsca.
pub fn fill(run: &Run, out: &mut Vec<f32>) {
    let from = out.len();
    out.resize(from + HALL, 0.0);
    let v = &mut out[from..];
    v[12..16].fill(NONE);
    v[36..44].fill(NONE);
    v[60..92].fill(NONE);
    v[124..140].fill(NONE);
    let Some(h) = &run.hall else { return };
    let (q, u, p) = (&h.site, h.site.u, &run.plant);
    let span = h.span();
    let ([hx, hy], held) = serving(p, h).unwrap_or(([h.at[0] * u, h.at[1] * u], h.load));
    // Liny wychylaja sie tym bardziej, im nizej jest hak.
    let sway = if q.tube { 0.0 } else { h.sway[0] * (h.at[1] - q.rail[2]).clamp(0.0, 14.0) * 0.35 * u };
    (v[0], v[1], v[2], v[3]) = (1.0, p.outage as u8 as f32, h.open() as u8 as f32, h.flood);
    (v[4], v[5], v[6]) = (hx + sway, hy, hx);
    match &held {
        Some(Load::Part(_)) => v[7] = 1.0,
        Some(Load::Fuel(r)) => (v[7], v[8], v[9]) = (2.0, burnt(r, span), if r.fresh() { 0.0 } else { fierce(r, span) }),
        Some(Load::Cask(c)) => { v[7] = 3.0; v[12..16].copy_from_slice(&cells(Some(c), span)) }
        None => {}
    }
    for n in 0..h.parts.len().min(PARTS) {
        let hung = matches!(h.load, Some(Load::Part(m)) if m == n);
        let top = if hung { [v[4], hy] } else if n < h.gone { let t = h.tray(n); [t[0] * u, (t[1] - h.tall(n)) * u] } else { [q.well * u, (h.seat(n) - h.tall(n)) * u] };
        v[16 + 4 * n..20 + 4 * n].copy_from_slice(&[top[0], top[1], (n < h.gone) as u8 as f32, hung as u8 as f32]);
    }
    if let Some(c) = &h.pit { (v[32], v[33]) = (1.0, (1.0 - h.roll[0]) * 15.0 * u); v[36..40].copy_from_slice(&cells(Some(c), span)) }
    if let Some(t) = &h.truck {
        (v[34], v[35]) = (1.0, q.side * (1.0 - h.roll[1]).powi(2) * 11.0 * u);
        for (n, on) in t.iter().enumerate() { v[40 + n] = if *on { 0.0 } else { NONE } }
    }
    let much = |power: f64| if power < 4.0e-4 { 0.0 } else { ((power / 1.0e-5).ln() / 13.0).clamp(0.0, 1.15) as f32 };
    (v[44], v[45], v[46], v[47]) = (h.rows as f32, h.boron as f32, much(h.pool.power), much(h.heart.power));
    for (n, c) in h.pads.iter().enumerate() { v[48 + n] = c.is_some() as u8 as f32 }
    (v[56], v[57], v[58]) = (h.pool.heat as f32, h.heart.heat as f32, h.hot() * u);
    for (n, r) in h.racks.iter().enumerate() { if let Some(r) = r { (v[60 + n], v[92 + n]) = (burnt(r, span), if r.fresh() { 0.0 } else { fierce(r, span) }) } }
    for g in 0..h.core.len().min(CORE) { if h.core[g] { v[124 + g] = (p.oldest(g) / span).clamp(0.0, 1.0) as f32 } }
}

/// Pokaz wymiany: kolejne ruchy haka, takie same, jakie gracz robi na schemacie.
#[derive(Clone, Debug, Default)]
pub struct Show {
    list: Vec<Spot>,
    /// Czy hak cos trzymal, zanim zaczal ten ruch.
    held: Option<bool>,
    pub close: bool,
}
impl Show {
    /// Cala wymiana jednej kasety: otwarcie, stara do basenu, swieza z ciezarowki przez stojak do rdzenia i zamkniecie.
    pub fn whole(run: &Run) -> Option<Show> {
        let h = run.hall.as_ref()?;
        let g = (0..h.core.len()).max_by(|&a, &b| run.plant.oldest(a).total_cmp(&run.plant.oldest(b)))?;
        let free = (SAFE..h.site.racks.len()).find(|&n| h.racks[n].is_none())?;
        let dry = (0..SAFE).find(|&n| h.racks[n].is_none())?;
        let car = h.truck?.iter().position(|t| *t)?;
        let mut list = vec![];
        for n in 0..h.parts.len() { list.extend([Spot::Stack, Spot::Rest(n)]) }
        list.extend([Spot::Core(g), Spot::Rack(free), Spot::Truck(car), Spot::Rack(dry), Spot::Rack(dry), Spot::Core(g)]);
        for n in (0..h.parts.len()).rev() { list.extend([Spot::Rest(n), Spot::Stack]) }
        list.reverse();
        Some(Show { list, held: None, close: !h.online })
    }
    pub fn one(to: Spot) -> Show {
        Show { list: vec![to], held: None, close: false }
    }
    /// Pilnuje kolejnosci. Falsz, gdy juz po wszystkim.
    pub fn step(&mut self, run: &mut Run) -> bool {
        let Some(h) = &mut run.hall else { return false };
        let Some(&to) = self.list.last() else { return false };
        let now = h.load.is_some();
        match self.held {
            Some(was) if was != now && h.busy.is_none() => {
                (self.held, _) = (None, self.list.pop());
                if self.list.is_empty() { if self.close { run.close_up() } return false }
            }
            // Brama albo woda jeszcze nie jest gotowa, wiec hak probuje dalej.
            Some(_) => if h.busy.is_none() { if h.goal.is_none_or(|g| g.0 != Some(to)) { h.aim(Some(to), [0.0; 2]) } h.then = true },
            None => { h.aim(Some(to), [0.0; 2]); h.then = true; self.held = Some(now) }
        }
        true
    }
}

/// Miejsce z nazwy, tak jak w `film`: "rack 5", "core 2", "stack".
pub fn spot(what: &str) -> Option<Spot> {
    let mut w = what.split_whitespace();
    let (kind, n) = (w.next()?, w.next().and_then(|n| n.parse().ok()).unwrap_or(0));
    Some(match kind { "stack" => Spot::Stack, "rest" => Spot::Rest(n), "core" => Spot::Core(n), "rack" => Spot::Rack(n), "truck" => Spot::Truck(n), "cell" => Spot::Cell(n), "pit" => Spot::Pit, "pad" => Spot::Pad(n), _ => return None })
}

/// Polecenie ze strony: "pokaz" cala wymiane, "stop", "open", "close" albo miejsce dla haka. Falsz, gdy teraz sie nie da.
pub fn order(run: &mut Run, show: &mut Option<Show>, what: &str) -> bool {
    if run.hall.is_none() { return false }
    let unlock = |run: &mut Run| {
        if run.hall.as_ref().is_some_and(|h| h.online) || run.plant.outage { return true }
        if run.plant.scram.is_none() { run.plant.trip(crate::plant::Trip::Manual); run.plant.run(60.0) }
        run.open_up()
    };
    match what {
        "pokaz" => { if show.is_some() || !unlock(run) { return false } *show = Show::whole(run); show.is_some() }
        "stop" => show.take().is_some(),
        "open" => unlock(run),
        "close" => { *show = None; run.close_up(); true }
        // Ze slowem "zaraz" hak robi to od razu, bez jazdy. Tak ustawia sie chwile do zdjecia.
        w => {
            let (now, w) = w.strip_prefix("zaraz ").map_or((false, w), |w| (true, w));
            let Some(to) = spot(w) else { return false };
            let mut s = Show::one(to);
            if !now { *show = Some(s); return true }
            for _ in 0..4000 { if !s.step(run) { return true } if let Some(h) = &mut run.hall { h.step(1.0 / 60.0, &mut run.plant) } }
            false
        }
    }
}
