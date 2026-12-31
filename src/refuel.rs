//! Wymiana paliwa na rysunku gracza: z basenu, suwnicy, dostawy i placu uklada miejsca dla `hall`
//! i mowi, czego brakuje. Bez rysowania: to robi `scene/refuel.rs`.

use crate::hall::{Hall, Site, CASK, LONG, LOTS, MOST, SAFE};
use crate::plan::{Fuel, Item, Kind, Plan};
use crate::plant::Spec;
use Kind::*;

/// Elementy, ktorych potrzebuje wymiana paliwa. Reszta elektrowni o nich nie wie.
pub const KINDS: [Kind; 4] = [Store, Crane, Supply, Yard];
/// Sciana basenu [jednostki rysunku].
pub const WALL: f32 = 14.0;
/// Lustro wody ponizej brzegu basenu, woda nad napromieniowana kaseta i luz pod nia [m].
const BRIM: f32 = 0.5;
const SHIELD: f32 = 2.2;
const SPARE: f32 = 0.35;
/// Tyle jednostek zajmuja po bokach toru zderzaki, a pod nim wozek z hakiem.
const STOP: f32 = 20.0;
const HOIST: f32 = 14.0;
/// Podwozie ciezarowki i plyta placu.
pub const WHEELS: f32 = 18.0;
pub const SLAB: f32 = 8.0;

/// Miary w jednostkach rysunku, ktore wynikaja z samego rdzenia.
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    /// Jednostek rysunku na metr hali.
    pub u: f32,
    /// Odstep kaset w rdzeniu, w gestym stojaku, w stojaku z borem i w pojemniku.
    pub slot: f32,
    pub pitch: f32,
    pub wide: f32,
    pub cell: f32,
    /// Polowa szerokosci pojemnika.
    pub cask: f32,
}

fn groups(k: &Spec) -> usize {
    let nx = k.grid[0];
    nx.div_ceil(nx.div_ceil(12))
}
pub fn scale(core: &Item, k: &Spec) -> Scale {
    let (u, slot) = (core.size[1] / LONG, core.size[0] / groups(k) as f32);
    let pitch = slot + (0.8 * slot).clamp(3.0, 6.0);
    Scale { u, slot, pitch, wide: pitch * 1.5, cell: slot * 1.15, cask: slot * 2.3 + (0.35 * u).max(5.0) }
}

/// Reaktor na rysunku: rdzen, naczynie i pokrywa.
struct Heart<'a> {
    core: &'a Item,
    home: &'a Item,
    /// Gora pokrywy i kolnierz [jednostki rysunku].
    top: f32,
    flange: f32,
}
fn heart(plan: &Plan) -> Option<Heart<'_>> {
    let core = plan.first(Core)?;
    let home = plan.items.iter().find(|i| matches!(i.kind, Vessel | Pool) && i.holds(core.center()))?;
    let lid = plan.first(Lid).map(|l| l.at[1]).filter(|_| home.kind == Vessel);
    let top = lid.unwrap_or(home.at[1]).min(home.at[1]);
    let flange = if home.kind == Pool { core.at[1] - 6.0 } else { (home.at[1] + crate::scene::curve(plan, home)).min(core.at[1] - 10.0) };
    Some(Heart { core, home, top, flange })
}
/// Czy ten projekt w ogole moze miec suwnice nad reaktorem. Kule i rury maja wlasne maszyny, a okret dok.
pub fn suits(plan: &Plan) -> bool {
    plan.hull.is_none() && plan.bench.is_none() && heart(plan).is_some_and(|h| Hall::suits(&h.core.fuel.spec()))
}
/// Maszyna przeladunkowa nad RBMK wciaga kasete do oslony, wiec nie potrzebuje szybu z woda.
fn tube(f: Fuel) -> bool {
    f == Fuel::Rbmk
}
/// Ile wody musi byc nad kolnierzem i ile w basenie [m]. W basenie kaseta przechodzi pod woda nad brzegiem pojemnika, wyzszego od kaset.
fn deep(tube: bool) -> [f32; 2] {
    if tube { [0.0, LONG + SHIELD + SPARE] } else { [LONG + SHIELD + SPARE, CASK + LONG + SHIELD + 2.0 * SPARE] }
}

/// Miejsca w basenie i na placu [jednostki rysunku]: kolejne stojaki od strony reaktora, pojemnik i miejsca na placu.
pub struct Berths {
    pub q: Scale,
    pub side: f32,
    /// Lustro wody. W reaktorze szkolnym stoi na tej samej wysokosci w obu basenach.
    pub water: f32,
    pub racks: Vec<f32>,
    pub pit: f32,
    pub pads: Vec<f32>,
}
/// Uklad samych elementow. Dziala tez bez reaktora, zeby bylo co narysowac.
pub fn berths(plan: &Plan, k: Option<&Spec>, store: [f32; 4], yard: Option<[f32; 4]>) -> Berths {
    let h = heart(plan);
    let usual = Scale { u: 18.0, slot: 7.5, pitch: 13.5, wide: 20.0, cell: 8.6, cask: 23.5 };
    let q = h.as_ref().map_or(usual, |h| scale(h.core, &k.copied().unwrap_or(h.core.fuel.spec())));
    let well = h.as_ref().map_or(f32::MAX, |h| h.home.center()[0]);
    let water = (store[1] + BRIM * q.u).max(h.as_ref().filter(|h| h.home.kind == Pool).map_or(f32::MIN, |h| h.home.at[1] + 16.0));
    let side = if (store[0] + store[2]) / 2.0 > well { 1.0 } else { -1.0 };
    let (near, far) = if side > 0.0 { (store[0] + WALL, store[2] - WALL) } else { (store[2] - WALL, store[0] + WALL) };
    let first = near + side * (0.3 * q.pitch + q.wide / 2.0);
    let mut racks = vec![first, first + side * q.wide];
    let dense = racks[1] + side * (q.wide + q.pitch) * 0.55;
    let pit = far - side * (q.cask + 5.0);
    let room = (pit - side * (q.cask + 5.0) - dense) * side - q.pitch / 2.0;
    let more = if room > 0.0 { (room / q.pitch) as usize + 1 } else { 0 };
    racks.extend((0..more.min(MOST - SAFE)).map(|n| dense + side * q.pitch * n as f32));
    let step = 2.0 * q.cask + 5.0;
    let pads = yard.map_or(vec![], |y| {
        let n = (((y[2] - y[0] - 6.0) / step) as usize).clamp(1, LOTS);
        let gap = (y[2] - y[0]) / n as f32;
        let mut v: Vec<f32> = (0..n).map(|m| y[0] + gap * (m as f32 + 0.5)).collect();
        // Pierwsze jest to najblizej basenu.
        if side < 0.0 { v.reverse() }
        v
    });
    Berths { q, side, water, racks, pit, pads }
}

/// Czego brakuje do wymiany paliwa: pelne zdanie, to samo w kilku slowach i co zrobic. Miary sa w jednostkach rysunku, juz do siatki.
#[derive(Clone, PartialEq, Debug)]
pub struct Lack {
    pub text: &'static str,
    pub brief: &'static str,
    pub cure: Vec<(&'static str, f32)>,
}
fn lack(text: &'static str, brief: &'static str, cure: &[(&'static str, f32)]) -> Lack {
    Lack { text, brief, cure: cure.iter().map(|c| (c.0, ((c.1 - 0.01) / GRID).ceil() * GRID)).filter(|c| c.1 > 0.0).collect() }
}
/// Siatka, na ktorej gracz stawia elementy [jednostki rysunku].
const GRID: f32 = 10.0;
/// Ile kaset musi zmiescic basen.
const LEAST: usize = 8;

/// Gdzie co stoi, albo czego brakuje, zeby wymienic paliwo.
pub fn site(plan: &Plan, k: &Spec) -> Result<Site, Vec<Lack>> {
    let Some(h) = heart(plan) else { return Err(vec![]) };
    let find = |kind| plan.first(kind).map(|i: &Item| i.bounds());
    let mut lacks = vec![];
    let (store, crane, supply, yard) = (find(Store), find(Crane), find(Supply), find(Yard));
    if store.is_none() { lacks.push(lack("Brak basenu na paliwo: zużytych kaset nie ma gdzie odłożyć", "brak basenu", &[])) }
    if crane.is_none() { lacks.push(lack("Brak suwnicy nad reaktorem i basenem na paliwo", "brak suwnicy", &[])) }
    if supply.is_none() { lacks.push(lack("Brak dostawy świeżego paliwa", "brak dostawy paliwa", &[])) }
    let (Some(store), Some(crane), Some(supply)) = (store, crane, supply) else { return Err(lacks) };
    let Berths { q, side, water, racks, pit, pads } = berths(plan, Some(k), store, yard);
    let (u, tube) = (q.u, tube(h.core.fuel));
    let (c, b) = (h.core.bounds(), h.home.bounds());
    let well = if h.home.kind == Pool { h.core.center()[0] } else { h.home.center()[0] };
    let half = if h.home.kind == Pool { h.core.size[0] / 2.0 + 10.0 } else { h.home.size[0] / 2.0 };
    if store[0] < b[2] && store[2] > b[0] { return Err(vec![lack("Basen na paliwo musi stać obok reaktora, a nie nad nim ani pod nim", "basen nie stoi obok reaktora", &[])]) }
    let open = h.home.kind == Pool;
    let rim = store[1];
    let [over, under] = deep(tube).map(|v| v * u);
    let (near, far) = if side > 0.0 { (store[0] + WALL, store[2] - WALL) } else { (store[2] - WALL, store[0] + WALL) };
    if racks.len() < LEAST { lacks.push(lack("Basen na paliwo jest za wąski: zmieści za mało kaset", "basen za wąski", &[("poszerz o", (LEAST - racks.len()) as f32 * q.pitch)])) }
    let floor = store[3] - WALL;
    if floor - water < under { lacks.push(lack("Basen na paliwo jest za płytki: nad kasetami musi zostać gruba warstwa wody", "basen za płytki", &[("pogłęb o", under - floor + water)])) }
    // W otwartym basenie szkolnym lustro wyznacza reaktor, wiec tam podnoszenie nic nie da.
    let rise = if tube || open { 0.0 } else { (over - h.flange + water).max(0.0) };
    if !tube && h.flange - water < over { lacks.push(lack("Basen na paliwo stoi za nisko: jego lustro musi być wysoko nad reaktorem, żeby kasety cały czas płynęły pod wodą", "basen za nisko", &[("podnieś o", rise)])) }
    // --- szyb nad reaktorem i czesci ---
    let away = well - side * 1.5 * half;
    let ends = |a: f32, b: f32| [a.min(b), a.max(b)];
    let cavity = if open || tube { ends(b[0] + 16.0, b[2] - 16.0) } else { ends(well + side * (half + 0.4 * u), well - side * (2.5 * half - 0.7 * u)) };
    // Razem ze sciana basenu od strony reaktora: jest w niej wyciecie az do dna kanalu.
    let gate = ends(near, if side > 0.0 { cavity[1] } else { cavity[0] });
    // --- dostawa i plac ---
    let truck = [(supply[0] + supply[2]) / 2.0, supply[3] - WHEELS];
    if pads.iter().any(|x| (x - pit) * side < 2.0 * q.cask) { lacks.push(lack("Plac z pojemnikami musi stać za basenem na paliwo: pojemników nie wolno nosić nad kasetami", "plac nie stoi za basenem", &[])) }
    // --- tor ---
    let rail = [crane[0] + STOP, crane[2] - STOP, crane[3] + HOIST];
    // O ile wydluzyc suwnice, zeby siegnela nad ten odcinek.
    let within = |a: f32, b: f32| a.min(b) >= rail[0] && a.max(b) <= rail[1];
    let longer = |a: f32, b: f32| [("wydłuż w lewo o", rail[0] - a.min(b)), ("wydłuż w prawo o", a.max(b) - rail[1])];
    let core = if open || tube { [c[0], c[2]] } else { [well, away] };
    let mut reach = |a: f32, b: f32, text, brief| if !within(a, b) { lacks.push(lack(text, brief, &longer(a, b))) };
    reach(core[0], core[1], "Suwnica nie sięga nad reaktor", "suwnica nie sięga nad reaktor");
    reach(near, pit, "Suwnica nie sięga nad cały basen na paliwo", "suwnica nie sięga nad cały basen");
    reach(truck[0], truck[0], "Suwnica nie sięga do dostawy paliwa", "suwnica nie sięga do dostawy");
    if let (Some(a), Some(b)) = (pads.first(), pads.last()) { reach(*a, *b, "Suwnica nie sięga na plac z pojemnikami", "suwnica nie sięga na plac") }
    let cap = h.flange - h.top;
    // Podniesiony basen podnosi tez brzeg, nad ktorym musi przejsc ladunek.
    let up = (rise / GRID).ceil() * GRID;
    let high = |rim: f32| rail[2] - hook(q, tube, rim, h.top, if open || tube { 0.0 } else { cap }) - 0.5;
    if high(rim - up) > 0.0 { lacks.push(lack("Suwnica wisi za nisko: ładunek nie przejdzie nad brzegiem basenu", "suwnica za nisko", &[("podnieś o", high(rim - up))])) }
    if !lacks.is_empty() { return Err(lacks) }
    // Maszyna przeladunkowa nie ma bramy, wiec tam obie sciany basenu sa pelne.
    let walls = [[store[0], store[0] + WALL], [store[2] - WALL, store[2]]];
    let solid = walls.into_iter().enumerate().filter(|(n, _)| tube || (*n == 0) != (side > 0.0));
    let m = |v: f32| v / u;
    Ok(Site {
        u,
        side,
        rim: m(rim),
        water: m(water),
        sill: m(water + (LONG + SHIELD + SPARE) * u),
        floor: m(floor),
        well: m(well),
        half: m(half),
        flange: m(h.flange),
        cap: m(cap),
        core: [m(c[1]), m(c[3])],
        slot: [m(c[0] + q.slot / 2.0), m(q.slot)],
        cavity: cavity.map(m),
        gate: gate.map(m),
        pool: ends(near, far).map(m),
        racks: racks.into_iter().map(m).collect(),
        rod: m(0.32 * q.slot),
        pitch: m(q.pitch),
        pit: m(pit),
        cask: m(q.cask),
        cell: m(q.cell),
        truck: truck.map(m),
        pads: pads.into_iter().map(m).collect(),
        yard: m(yard.map_or(supply[3], |y| y[3]) - SLAB),
        trays: [m(away); 2],
        rail: rail.map(m),
        blocks: solid.map(|(_, w)| [m(w[0]), m(w[1]), m(rim)]).collect(),
        tube,
    })
}
/// Najnizsze polozenie haka u gory, przy ktorym kazdy ladunek przejdzie nad brzegiem [jednostki rysunku].
fn hook(q: Scale, tube: bool, rim: f32, top: f32, cap: f32) -> f32 {
    let over = rim - 0.3 * q.u;
    let shield = 1.2 * q.u;
    // Pokrywa kladzie sie na plycie oslonowej, a maszyna przeladunkowa jezdzi z cala kaseta w oslonie.
    let head = if cap > 0.0 { over - shield - cap } else { f32::MAX };
    let shaft = if tube { over.min(top - 0.3 * q.u) - LONG * q.u } else { f32::MAX };
    (over - CASK * q.u).min(head).min(shaft)
}

/// Dostawia basen, suwnice, dostawe i plac w wolnym miejscu po lewej stronie. Reszty nie rusza.
pub fn furnish(plan: &mut Plan) -> bool {
    if !suits(plan) || plan.items.iter().any(|i| KINDS.contains(&i.kind)) { return false }
    let k = plan.check().spec.unwrap_or_else(|| plan.first(Core).unwrap().fuel.spec());
    let Some(h) = heart(plan) else { return false };
    let q = scale(h.core, &k);
    let (u, tube) = (q.u, tube(h.core.fuel));
    let (b, open) = (h.home.bounds(), h.home.kind == Pool);
    let snap = |v: f32| (v / 10.0).round() * 10.0;
    let [over, under] = deep(tube).map(|v| v * u);
    // Basen stoi obok wszystkiego, co jest na jego wysokosci.
    let count = if q.slot < 10.0 { 16 } else { 12 };
    let wide = snap(2.0 * WALL + 2.55 * q.wide + (count - SAFE) as f32 * q.pitch + 2.0 * q.cask + 24.0);
    let rim = if open { b[1] } else if tube { b[1] + 0.25 * h.home.size[1] } else { h.flange - over - BRIM * u - 3.0 };
    let rim = (rim / 10.0).floor() * 10.0;
    let tall = ((under + BRIM * u + WALL + if open { 16.0 } else { 0.0 } + 5.0) / 10.0).ceil() * 10.0;
    let left = |y0: f32, y1: f32, from: f32| {
        let boxes = plan.items.iter().map(|i| i.bounds()).chain(crate::rbmk::annex(plan).map(|a| a.1)).chain(plan.pipes.iter().flat_map(|p| plan.path(p).windows(2).map(|s| [s[0][0].min(s[1][0]) - 12.0, s[0][1].min(s[1][1]) - 12.0, s[0][0].max(s[1][0]) + 12.0, s[0][1].max(s[1][1]) + 12.0]).collect::<Vec<_>>()));
        boxes.filter(|r| r[3] > y0 && r[1] < y1).map(|r| r[0]).fold(from, f32::min)
    };
    let foot = plan.floor() - 20.0;
    let well = if open { h.core.center()[0] } else { h.home.center()[0] };
    let half = if open { h.core.size[0] / 2.0 + 10.0 } else { h.home.size[0] / 2.0 };
    let x = snap(left(rim - 10.0, rim + tall + 10.0, b[0]) - 20.0 - wide);
    let car = [snap(4.0 * q.cell + 40.0), snap(LONG * u + 0.9 * u + WHEELS + 14.0)];
    let x1 = snap(left(foot - car[1] - 10.0, foot, x) - 20.0 - car[0]);
    let lots = if q.slot < 10.0 { 5 } else { 4 };
    let lot = [snap(lots as f32 * (2.0 * q.cask + 6.0) + 10.0), snap(CASK * u + SLAB + 6.0)];
    let x2 = snap(left(foot - lot[1] - 10.0, foot, x1) - 20.0 - lot[0]);
    let cap = if open || tube { 0.0 } else { h.flange - h.top };
    let y = (((hook(q, tube, rim, h.top, cap) - HOIST - 40.0) / 10.0).floor() * 10.0).min(snap(h.top) - 110.0).min(-50.0 + plan.first(Containment).map_or(f32::MAX, |c| c.at[1]));
    let end = if open || tube { b[2] } else { well + 1.5 * half } + STOP + 30.0;
    for (kind, at, size) in [(Store, [x, rim], [wide, tall]), (Supply, [x1, foot - car[1]], car), (Yard, [x2, foot - lot[1]], lot), (Crane, [x2 - 20.0, y], [snap(end - x2 + 20.0), 40.0])] {
        let id = plan.add(kind, at);
        plan.item_mut(id).unwrap().size = size;
    }
    true
}

/// Suchy dok w stoczni: przedzial reaktora okretu, a obok basen, suwnica i plac na nabrzezu.
/// To osobny rysunek, bo na morzu nikt paliwa nie wymienia.
pub fn dock(plan: &Plan) -> Option<Plan> {
    plan.hull?;
    let h = heart(plan)?;
    if !Hall::suits(&h.core.fuel.spec()) { return None }
    let keep = [h.core.id, h.home.id];
    let mut p = Plan { hull: None, dock: true, pipes: vec![], ..plan.clone() };
    p.items.retain(|i| keep.contains(&i.id));
    furnish(&mut p).then_some(p)
}

/// Uwagi do sprawdzenia projektu. Bez tych elementow elektrownia pracuje, wiec to nigdy nie jest blad.
pub fn notes(plan: &Plan, k: &Spec) -> Vec<Lack> {
    let any = plan.items.iter().any(|i| KINDS.contains(&i.kind));
    let only = |text, brief| vec![lack(text, brief, &[])];
    if !suits(plan) { return if any { only("Ten reaktor wymienia paliwo inaczej: basen na paliwo i suwnica nic tu nie robią", "ten reaktor wymienia paliwo inaczej") } else { vec![] } }
    if !any { return only("Bez basenu na paliwo i suwnicy elektrownia pracuje, ale paliwa nie wymieni", "brak basenu i suwnicy") }
    site(plan, k).err().unwrap_or_else(|| if crowded(plan) { only("Basen na paliwo wchodzi na inne części elektrowni", "basen wchodzi na inne części") } else { vec![] })
}
/// Czy basen stoi na czyms innym. Paliwo da sie wtedy wymienic, ale na rysunku i w 3D jedno przechodzi przez drugie.
/// Tak bylo, gdy obudowa rosla, a basen zostawal na miejscu.
fn crowded(plan: &Plan) -> bool {
    plan.clashes().into_iter().any(|(a, b)| {
        let kind = |i: u32| plan.item(i).map(|i| i.kind);
        let other = |i: u32| kind(i).is_some_and(|k| !KINDS.contains(&k));
        kind(a) == Some(Store) && other(b) || kind(b) == Some(Store) && other(a)
    })
}

type Box4 = [f32; 4];
fn meet(a: &Box4, b: &Box4) -> bool {
    a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1]
}
/// Dopasowuje basen, suwnice, dostawe i plac do reaktora, zeby dalo sie wymienic paliwo: zmienia jak najmniej,
/// niczego nie nasuwa na inne elementy ani rury, a poza ta czworka nie rusza niczego.
/// Brak, gdy nic nie trzeba poprawiac albo ktoregos z tych elementow nie ma.
pub fn fit(plan: &Plan, k: &Spec) -> Option<Plan> {
    if !suits(plan) || site(plan, k).is_ok() && !crowded(plan) { return None }
    let h = heart(plan)?;
    let (store, crane, supply, yard) = (plan.first(Store)?.clone(), plan.first(Crane)?.clone(), plan.first(Supply)?.clone(), plan.first(Yard).cloned());
    let (q, tube, open) = (scale(h.core, k), tube(h.core.fuel), h.home.kind == Pool);
    let u = q.u;
    let (home, was) = (h.home.bounds(), store.bounds());
    let well = if open { h.core.center()[0] } else { home[0] / 2.0 + home[2] / 2.0 };
    let half = if open { h.core.size[0] / 2.0 + 10.0 } else { h.home.size[0] / 2.0 };
    let side = if store.center()[0] > well { 1.0 } else { -1.0 };
    let (down, up) = (|v: f32| (v / GRID).floor() * GRID, |v: f32| (v / GRID).ceil() * GRID);
    let shut: Vec<Box4> = plan.items.iter().filter(|i| !KINDS.contains(&i.kind)).map(|i| i.bounds())
        .chain(crate::rbmk::annex(plan).map(|a| a.1))
        .chain(plan.pipes.iter().flat_map(|p| plan.path(p).windows(2).map(|s| [s[0][0].min(s[1][0]) - 12.0, s[0][1].min(s[1][1]) - 12.0, s[0][0].max(s[1][0]) + 12.0, s[0][1].max(s[1][1]) + 12.0]).collect::<Vec<_>>())).collect();
    let free = |b: &Box4| !shut.iter().any(|o| meet(b, o));
    // --- wymiary basenu ---
    let [over, under] = deep(tube).map(|v| v * u);
    let mut wide = store.size[0];
    while berths(plan, Some(k), [0.0, was[1], wide, was[3]], None).racks.len() < LEAST { wide += GRID }
    let most = if tube || open { was[1] } else { was[1].min(down(h.flange - over - BRIM * u)) };
    // Z bliska reaktor stoi obok, a najdalej basen mija wszystko, co jest na rysunku.
    let edge = shut.iter().map(|b| if side > 0.0 { b[2] } else { b[0] }).fold(well, |a, b| if (b - a) * side > 0.0 { b } else { a });
    let near = if side > 0.0 { was[0] } else { was[2] - wide };
    let far = (((edge - if side > 0.0 { near } else { near + wide }) * side / GRID).ceil().max(0.0) as i32 + 2).max(4);
    // Dostawa i plac ustepuja miejsca tylko na zewnatrz i tylko tyle, ile trzeba.
    let clear = |i: &Item, shy: &[Box4], ok: &dyn Fn(&Box4) -> bool| (0..far + 200).find_map(|n| {
        let mut i = i.clone();
        i.at[0] += side * GRID * n as f32;
        let b = i.bounds();
        // To, co gracz sam gdzies postawil, wolno zostawic.
        (ok(&b) && !shy.iter().any(|o| meet(&b, o)) && (n == 0 || free(&b))).then_some((i, n))
    });
    let mut best: Option<(f32, Plan)> = None;
    for lift in 0..40 {
        let top = most - GRID * lift as f32;
        let water = berths(plan, Some(k), [was[0], top, was[2], was[3]], None).water;
        // Podniesiony basen zachowuje wysokosc, chyba ze jest za plytki.
        let low = (top + store.size[1]).max(up(water + under + WALL));
        for n in -4..=far {
            // Przesuwanie jest gorsze od podnoszenia, bo rusza tez sasiadow.
            let cost = lift as f32 + 1.5 * n.abs() as f32;
            if best.as_ref().is_some_and(|b| b.0 <= cost) { continue }
            let x = near + side * GRID * n as f32;
            let b = [x, top, x + wide, low];
            if meet(&[b[0], home[1], b[2], home[3]], &home) || !free(&b) { continue }
            let Some((supply, a)) = clear(&supply, &[b], &|_| true) else { continue };
            let pit = berths(plan, Some(k), b, None).pit;
            let lot = match &yard {
                Some(y) => { let Some(y) = clear(y, &[b, supply.bounds()], &|r| berths(plan, Some(k), b, Some(*r)).pads.iter().all(|p| (p - pit) * side >= 2.0 * q.cask)) else { continue }; Some(y) }
                None => None,
            };
            let cost = cost + (a + lot.as_ref().map_or(0, |y| y.1)) as f32;
            if best.as_ref().is_some_and(|b| b.0 <= cost) { continue }
            // --- suwnica ---
            let pads = lot.as_ref().map_or(vec![], |y| berths(plan, Some(k), b, Some(y.0.bounds())).pads);
            let core = if open || tube { [h.core.bounds()[0], h.core.bounds()[2]] } else { [well, well - side * 1.5 * half] };
            let spots = core.into_iter().chain([b[0] + WALL, b[2] - WALL, supply.center()[0]]).chain(pads);
            let (lo, hi) = spots.fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
            let c = crane.bounds();
            let (left, right) = (c[0].min(down(lo - STOP)), c[2].max(up(hi + STOP)));
            let cap = if open || tube { 0.0 } else { h.flange - h.top };
            let y = c[1].min(down(hook(q, tube, top, h.top, cap) - HOIST - crane.size[1]));
            // Tor nie wjezdza w nic, na czym juz przedtem nie lezal.
            let Some(y) = (0..60).map(|n| y - GRID * n as f32).find(|y| !shut.iter().any(|o| meet(&[left, *y, right, y + crane.size[1]], o) && !meet(&c, o))) else { continue };
            let mut p = plan.clone();
            let mut set = |id: u32, at: [f32; 2], size: [f32; 2]| if let Some(i) = p.item_mut(id) { (i.at, i.size) = (at, size) };
            set(store.id, [b[0], b[1]], [wide, low - top]);
            set(supply.id, supply.at, supply.size);
            if let Some((y, _)) = &lot { set(y.id, y.at, y.size) }
            set(crane.id, [left, y], [right - left, crane.size[1]]);
            if site(&p, k).is_ok() { best = Some((cost, p)) }
        }
    }
    best.map(|b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gotowce od razu moga wymieniac paliwo, a nowe elementy nie wchodza na stare.
    #[test]
    fn gotowce_maja_gdzie_wymienic_paliwo() {
        for f in [Fuel::Pwr, Fuel::Bwr, Fuel::Rbmk, Fuel::Test, Fuel::Pool] {
            let old = Plan::preset(f);
            let p = Plan::ready(f);
            let c = p.check();
            for i in p.items.iter().filter(|i| KINDS.contains(&i.kind)) { println!("{f:?} {:?} {:?} {:?}", i.kind, i.at, i.size) }
            let q = site(&p, &c.spec.unwrap()).unwrap_or_else(|e| panic!("{f:?}: {e:?}"));
            println!("{f:?}: {} kaset, {} pojemnikow, {q:?}", q.racks.len(), q.pads.len());
            assert!(p.items.len() == old.items.len() + 4 && p.extent() == old.extent() && format!("{:?}", c.spec) == format!("{:?}", old.check().spec));
            for a in p.items.iter().filter(|i| KINDS.contains(&i.kind) && i.kind != Crane) {
                for b in p.items.iter().filter(|b| b.id != a.id && b.kind != Crane) {
                    let (x, y) = (a.bounds(), b.bounds());
                    assert!(x[0] >= y[2] || x[2] <= y[0] || x[1] >= y[3] || x[3] <= y[1], "{f:?}: {:?} wchodzi na {:?}", a.kind, b.kind);
                }
            }
        }
        for f in [Fuel::Sub, Fuel::Pebble, Fuel::Heavy, Fuel::Magic] { assert!(Plan::ready(f) == Plan::preset(f), "{f:?}") }
    }

    /// Rozbudowa bez ruszania basenu: „Dopasuj” usuwa wszystkie uwagi, a reszta rysunku zostaje, jak byla.
    #[test]
    fn dopasuj_nadaza_za_reaktorem() {
        use crate::order::{begin, prior, tests::grown, ORDERS};
        let check = |name: &str, p: &Plan| -> Option<Plan> {
            let c = p.check();
            let k = c.spec.unwrap();
            let said = notes(p, &k);
            let done = fit(p, &k);
            println!("{name}: {said:?}");
            assert_eq!(done.is_none(), said.is_empty(), "{name}");
            let q = done?;
            for (a, b) in p.items.iter().zip(&q.items) {
                if a != b { println!("   {:?} {:?} {:?} -> {:?} {:?}", a.kind, a.at, a.size, b.at, b.size) }
                assert!(a == b || KINDS.contains(&a.kind), "{name}: {:?}", a.kind);
            }
            assert!(p.pipes == q.pipes && p.items.len() == q.items.len() && notes(&q, &k).is_empty(), "{name}");
            assert_eq!(format!("{c:?}"), format!("{:?}", q.check()), "{name}");
            // Nic na nic nie weszlo, takze na rury.
            for a in q.items.iter().filter(|i| KINDS.contains(&i.kind)) {
                let old = p.item(a.id).unwrap().bounds();
                for b in q.items.iter().filter(|b| b.id != a.id) {
                    let was = p.item(b.id).unwrap().bounds();
                    assert!(!meet(&a.bounds(), &b.bounds()) || meet(&old, &was), "{name}: {:?} na {:?}", a.kind, b.kind);
                }
                for s in q.pipes.iter().flat_map(|r| q.path(r).windows(2).map(|s| [s[0], s[1]]).collect::<Vec<_>>()) {
                    let r = [s[0][0].min(s[1][0]) - 8.0, s[0][1].min(s[1][1]) - 8.0, s[0][0].max(s[1][0]) + 8.0, s[0][1].max(s[1][1]) + 8.0];
                    assert!(!meet(&a.bounds(), &r) || meet(&old, &r), "{name}: {:?} na rurze", a.kind);
                }
            }
            // Drugi raz nie ma juz co robic, a paliwo naprawde da sie wymienic.
            assert!(fit(&q, &k).is_none() && Hall::suits(&k) && site(&q, &k).is_ok());
            Some(q)
        };
        for (n, o) in ORDERS.iter().enumerate() {
            let p = begin(n);
            if suits(&p) { assert_eq!(check(&format!("gotowiec {}", o.mw), &p), None) }
            let Some(m) = prior(n).filter(|_| suits(&p)) else { continue };
            // Od gotowca poprzedniego zlecenia i od juz raz powiekszonej elektrowni.
            let mut all = vec![begin(m)];
            all.push(grown(&all[0], m));
            for (at, was) in all.into_iter().enumerate() {
                let was = fit(&was, &was.check().spec.unwrap()).unwrap_or(was);
                let new = grown(&was, n);
                let name = format!("{} -> {} ({at})", ORDERS[m].mw, o.mw);
                let q = check(&name, &new);
                if [1600.0, 2000.0].contains(&o.mw) { assert!(q.is_some(), "{name}: nie bylo czego poprawiac") }
            }
        }
        // Basen zostawiony na innej czesci, na reaktorze, maly i bez miejsca obok.
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Test, Fuel::Pool] {
            let p = Plan::ready(f);
            let id = |k: Kind| p.first(k).unwrap().id;
            for (what, k, at, size) in [
                ("nizej", Store, [0.0, 120.0], [0.0, 0.0]), ("na reaktorze", Store, [300.0, 0.0], [0.0, 0.0]), ("plytki", Store, [0.0, 0.0], [0.0, -90.0]), ("waski", Store, [0.0, 0.0], [-120.0, 0.0]),
                ("suwnica nizej", Crane, [0.0, 90.0], [0.0, 0.0]), ("krotka suwnica", Crane, [200.0, 0.0], [-400.0, 0.0]), ("plac przy reaktorze", Yard, [500.0, 0.0], [0.0, 0.0]),
            ] {
                let mut q = p.clone();
                let i = q.item_mut(id(k)).unwrap();
                i.at = [i.at[0] + at[0], i.at[1] + at[1]];
                i.size = [i.size[0] + size[0], i.size[1] + size[1]];
                check(&format!("{f:?} {what}"), &q);
            }
            // Bez suwnicy nie ma czego dopasowac, a gra sama jej nie wstawi.
            let mut q = p.clone();
            q.remove(id(Crane));
            assert!(fit(&q, &q.check().spec.unwrap()).is_none() && !notes(&q, &q.check().spec.unwrap()).is_empty());
        }
    }
}
