//! RBMK z bliska. Zbiornik z `drum` to sam blok: betonowy szyb, w nim grafit z kanalami, ciezka plyta nad nim i druga pod nim.
//! Do bloku dobudowane sa z boku walczak, rura opadowa i pompa obiegowa, a pod spodem kolektor i basen, do ktorego zawory
//! bezpieczenstwa wypuszczaja pare. To jeden element: przesuwa sie i kosztuje razem z blokiem, wiec wymiary, z ktorych liczy sie
//! model, sa takie same jak dawniej. Prawdziwy RBMK-1000 ma cztery walczaki, osiem pomp i ponad 1660 kanalow.

use crate::fluid::{Fill, Flow, Form, Tap, Want, DRY};
use crate::flow::Sight;
use crate::paint::V2;
use crate::plan::{Fuel, Item, Kind, Plan, Role, Socket, SNAP};
use crate::plant::Plant;
use crate::scene::{surface, warmth};

/// Ile miejsca obok bloku zajmuja walczak i pompa, a ile pod nim kolektor i basen [jednostki rysunku].
pub const SIDE: f32 = 200.0;
pub const DOWN: f32 = 120.0;
/// Walczak wystaje troche nad blok, a nad nim jest jeszcze strop jego pomieszczenia.
const RISE: f32 = 4.0;
pub const ROOF: f32 = 32.0;
/// Walczak: dlugosc, wysokosc, promien dna i grubosc sciany. Prawdziwy ma 2,6 m srednicy w srodku i 31 m dlugosci.
const DRUM: V2 = [144.0, 70.0];
pub const BEND: f32 = 30.0;
pub const SKIN: f32 = 7.0;
/// O tyle zwykle lustro stoi wyzej niz polowa walczaka: rura z woda zasilajaca konczy sie pod woda.
const FULL: f32 = 6.0;
/// Grubosc betonowych scian szybu i stropow.
pub const WALL: f32 = 14.0;
pub const DECK: f32 = 8.0;
/// Srednice rur: opadowej, kolektora, kanalu w graficie, rurek do niego i od niego oraz zrzutowej.
pub const FALL: f32 = 16.0;
pub const MAIN: f32 = 12.0;
pub const TUBE: f32 = 9.0;
pub const REED: f32 = 4.0;
pub const DUMP: f32 = 12.0;
/// Grafit wystaje poza czesc z paliwem: to reflektor.
pub const RIM: f32 = 8.0;

/// Gdzie co lezy na rysunku. Prostokaty sa juz odbite, gdy walczak stoi z lewej.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// 1, gdy walczak stoi na prawo od bloku.
    pub s: f32,
    /// Sciana bloku od strony walczaka i przeciwna.
    pub edge: f32,
    pub back: f32,
    pub top: f32,
    pub foot: f32,
}

impl Body {
    pub fn of(i: &Item) -> Option<Body> {
        if !i.drum || i.kind != Kind::Vessel { return None }
        let (b, s) = (i.bounds(), if i.flip { -1.0 } else { 1.0 });
        Some(Body { s, edge: if i.flip { b[0] } else { b[2] }, back: if i.flip { b[2] } else { b[0] }, top: b[1], foot: b[3] })
    }
    /// Miejsce odlegle o `u` od bloku w strone walczaka.
    pub fn x(&self, u: f32) -> f32 {
        self.edge + self.s * u
    }
    fn span(&self, u: [f32; 2], y: [f32; 2]) -> [f32; 4] {
        let (a, b) = (self.x(u[0]), self.x(u[1]));
        [a.min(b), y[0], a.max(b), y[1]]
    }
    fn wide(&self) -> f32 {
        (self.edge - self.back).abs()
    }
    pub fn drum(&self) -> [f32; 4] {
        self.span([22.0, 22.0 + DRUM[0]], [self.top - RISE, self.top - RISE + DRUM[1]])
    }
    pub fn pump(&self) -> V2 {
        [self.x(62.0), self.foot - 26.0]
    }
    /// Kolektor pod blokiem i strop nad basenem.
    pub fn header(&self) -> f32 {
        grid(self.foot + 30.0)
    }
    pub fn pool(&self) -> [f32; 4] {
        self.span([-self.wide(), SIDE], [self.header() + 20.0, self.foot + DOWN])
    }
    /// Zwykle lustro w basenie pod reaktorem.
    pub fn brim(&self) -> f32 {
        self.pool()[1] + 28.0
    }
    pub fn valve(&self) -> V2 {
        [self.x(178.0), self.top + 150.0]
    }
    /// Os rury od walczaka przez zawor bezpieczenstwa do basenu; rozchodzi sie w nim szeroko.
    fn dump(&self) -> [Vec<V2>; 2] {
        let (d, v, low) = (self.drum(), self.valve(), self.foot + DOWN - 24.0);
        [vec![[self.x(146.0), d[1] + 3.0], [self.x(146.0), d[1] - 10.0], [v[0], d[1] - 10.0], v], vec![v, [v[0], low], [self.x(-0.7 * self.wide()), low]]]
    }
    /// Numer pompy, temperatura wody i czujniki przy walczaku.
    pub fn chip(&self) -> V2 {
        [self.x(98.0), self.foot + 6.0]
    }
    pub fn tag(&self) -> V2 {
        [self.x(66.0), self.top + 100.0]
    }
    pub fn gauge(&self, level: bool) -> V2 {
        [self.x(if level { 28.0 } else { -2.0 }), self.top - ROOF - 17.0]
    }
    /// Wszystko, co wystaje poza blok: walczak z pompa i podziemie.
    pub fn annex(&self) -> [[f32; 4]; 2] {
        [self.span([0.0, SIDE], [self.top - ROOF, self.foot + DOWN]), self.span([-self.wide(), SIDE], [self.foot, self.foot + DOWN])]
    }
    /// Os kanalow i odstep miedzy nimi. Rysunek pokazuje kilka z ponad 1660.
    pub fn stacks(&self, core: &Item) -> (Vec<f32>, f32) {
        let n = (core.size[0] / 33.0).round().max(3.0);
        let step = core.size[0] / n;
        ((0..n as usize).map(|k| core.at[0] + (k as f32 + 0.5) * step).collect(), step)
    }
    /// Lustro wody przy poziomie `l` z modelu [m]: najpierw ubywa jej z walczaka, potem z rurek nad reaktorem, a na koncu z kanalow.
    pub fn line(&self, core: &Item, k: &crate::plant::Spec, l: f64) -> f32 {
        let unit = core.size[1] / (k.core[1] - k.core[0]) as f32;
        let (d, head) = (self.drum(), core.at[1]);
        let (mid, low) = ((d[1] + d[3]) / 2.0 - FULL, d[3] - SKIN);
        // Srednica walczaka w srodku to 2,6 m.
        let scale = (DRUM[1] - 2.0 * SKIN) / 2.6;
        let y = mid - (l - k.level) as f32 * scale;
        let floor = (k.level - (low - mid) as f64 / scale as f64).max(k.core[1] + 0.05);
        if l >= floor { return y.max(d[1] + SKIN) }
        if l >= k.core[1] { return low + (head - low) * ((floor - l) / (floor - k.core[1])) as f32 }
        head + (k.core[1] - l) as f32 * unit
    }
}
fn grid(v: f32) -> f32 {
    (v / SNAP).round() * SNAP
}

/// Przylacza: para wychodzi gora walczaka, woda zasilajaca wchodzi w jego bok, a wtrysk awaryjny w kolektor pod reaktorem.
pub fn socket(i: &Item, n: usize) -> Option<Socket> {
    let b = Body::of(i)?;
    let port = i.kind.sockets()[n].0;
    let up = |u: f32| Socket { port, at: [grid(b.x(u)), b.drum()[1]], dir: [0.0, -1.0] };
    Some(match n {
        0 => up(70.0),
        1 => up(100.0),
        4 => up(130.0),
        2 => Socket { port, at: [b.x(SIDE), grid(b.top + 40.0)], dir: [b.s, 0.0] },
        _ => Socket { port, at: [b.back, b.header()], dir: [-b.s, 0.0] },
    })
}
/// Walczak jako osobne naczynie: ma te same przylacza, a wlasne sciany.
pub fn vessel(i: &Item, n: usize) -> Option<([f32; 4], f32, f32)> {
    let b = Body::of(i)?;
    let d = b.drum();
    // Rura zasilajaca dochodzi do walczaka z boku, z miejsca odleglego o kawalek krocca.
    let far = if n == 2 { SIDE - 22.0 - DRUM[0] } else { 0.0 };
    (n != 3).then_some((d, SKIN + far, BEND))
}
/// Nazwa i opis w edytorze.
pub fn about(k: Kind) -> (&'static str, &'static str) {
    if k == Kind::Lid { return ("Górna płyta", "Stal i beton o masie dwóch tysięcy ton. Leży nad grafitem, oparta na brzegach szybu, a przez nią przechodzą rurki wszystkich kanałów. W Czarnobylu para ją podrzuciła.") }
    ("Reaktor RBMK", "Blok suchego grafitu z pionowymi rurami. Woda płynie tylko w rurach. Walczak obok oddziela parę od wody, pompa tłoczy wodę z powrotem, a pod spodem jest basen na parę z zaworów. Prawdziwy ma cztery walczaki i osiem pomp.")
}
/// Czesci bloku, ktore w widoku 3D maja wlasne liczby: nazwa i opis.
pub const PARTS: [(&str, &str); 4] = [
    ("Walczak", "Leżący zbiornik obok reaktora. Z rurek wpada do niego woda z parą: para idzie górą do turbiny, a woda dołem do pompy. Prawdziwy RBMK ma cztery takie."),
    ("Pompa obiegowa", "Tłoczy wodę z walczaka do kolektora pod reaktorem, a stamtąd rurkami do kanałów w graficie. Prawdziwy RBMK ma osiem takich pomp."),
    ("Basen pod reaktorem", "Zawory bezpieczeństwa wypuszczają tu parę, a zimna woda ją skrapla. W Czarnobylu trzeba go było opróżnić, żeby stopione paliwo nie spadło do wody."),
    ("Zawór bezpieczeństwa", "Otwiera się, gdy ciśnienie jest za duże, i wypuszcza parę z walczaka do basenu pod reaktorem."),
];
/// Wymiary dla widoku 3D, w jednostkach rysunku: prostokaty `[x0, y0, x1, y1]`, punkty i osie rur zgodnie z biegiem wody.
pub fn layout(plan: &Plan, i: &Item) -> serde_json::Value {
    let Some(b) = Body::of(i) else { return serde_json::Value::Null };
    let pipes: Vec<_> = reeds(plan, i).into_iter().map(|r| {
        let (part, n) = match r.part { Part::Fall => ("fall", 0), Part::Main => ("main", 0), Part::Foot(n) => ("foot", n), Part::Tube(n) => ("tube", n), Part::Head(n) => ("head", n), Part::Dump(n) => ("dump", n) };
        serde_json::json!({ "part": part, "n": n, "pts": r.pts, "w": r.w })
    }).collect();
    serde_json::json!({
        "side": b.s, "drum": b.drum(), "bend": BEND, "skin": SKIN, "pump": b.pump(), "header": b.header(), "pool": b.pool(), "brim": b.brim(),
        "valve": b.valve(), "wall": WALL, "rim": RIM, "annex": b.annex(), "reeds": pipes,
    })
}
/// Prostokaty zajete przez to, co dobudowano do bloku.
pub fn annex(plan: &Plan) -> impl Iterator<Item = (u32, [f32; 4])> + '_ {
    plan.items.iter().filter_map(|i| Some((i.id, Body::of(i)?.annex()))).flat_map(|(id, a)| a.map(|b| (id, b)))
}
/// Reaktor, na ktorego walczak, pompe albo basen pokazuje ten punkt.
pub fn hit(plan: &Plan, p: V2) -> Option<u32> {
    annex(plan).find(|(_, b)| p[0] >= b[0] && p[1] >= b[1] && p[0] <= b[2] && p[1] <= b[3]).map(|a| a.0)
}

/// Kawalek obiegu narysowany jako rura.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    /// Z walczaka w dol do pompy.
    Fall,
    /// Od pompy pod reaktor.
    Main,
    /// Kanal numer `n`: rurka do niego, sam kanal i rurka do walczaka.
    Foot(usize),
    Tube(usize),
    Head(usize),
    /// Rura zaworu bezpieczenstwa przed nim i za nim.
    Dump(usize),
}
pub struct Reed {
    pub key: u8,
    pub part: Part,
    pub pts: Vec<V2>,
    pub w: f32,
}
/// Rury w srodku reaktora, zgodnie z biegiem wody.
pub fn reeds(plan: &Plan, i: &Item) -> Vec<Reed> {
    let Some(b) = Body::of(i) else { return vec![] };
    let (p, h, d) = (b.pump(), b.header(), b.drum());
    let mut all = vec![(Part::Fall, vec![[b.x(130.0), d[3] - SKIN], [b.x(130.0), p[1]], p], FALL), (Part::Main, vec![p, [p[0], h], [b.back, h]], MAIN)];
    for (n, pts) in b.dump().into_iter().enumerate() { all.push((Part::Dump(n), pts, DUMP)) }
    if let Some(core) = plan.items.iter().find(|c| c.kind == Kind::Core && c.within(i)) {
        let (xs, _) = b.stacks(core);
        let c = core.bounds();
        for (n, &x) in xs.iter().enumerate() {
            all.push((Part::Foot(n), vec![[x, h - MAIN / 2.0], [x, c[3] + RIM]], REED));
            all.push((Part::Tube(n), vec![[x, c[3] + RIM], [x, c[1] - RIM]], TUBE));
            let (y, end) = riser(&b, xs.len(), n);
            all.push((Part::Head(n), vec![[x, c[1] - RIM], [x, y], [end, y]], REED));
        }
    }
    all.into_iter().enumerate().map(|(n, (part, pts, w))| Reed { key: 3 + n as u8, part, pts, w }).collect()
}
/// Na jakiej wysokosci rurka z kanalu `n` biegnie do walczaka i gdzie w niego wchodzi. Najdalszy kanal ma najwyzsza, wiec sie nie krzyzuja.
fn riser(b: &Body, all: usize, n: usize) -> (f32, f32) {
    let d = b.drum();
    let near = if b.s > 0.0 { all - 1 - n } else { n };
    let y = b.top + 54.0 - near as f32 * (38.0 / (all.max(2) - 1) as f32).min(8.0);
    // Dno walczaka jest zaokraglone.
    let off = ((y - (d[1] + d[3]) / 2.0).abs() - (DRUM[1] / 2.0 - BEND)).clamp(0.0, BEND);
    (y, b.x(22.0 + BEND - (BEND * BEND - off * off).sqrt() + 3.0))
}

impl Sight<'_> {
    /// Jaka czesc kanalu `n` u gory zajmuje para.
    fn froth(&self, all: usize, n: usize) -> f32 {
        let c = &self.p.core;
        let col = ((n as f32 + 0.5) / all.max(1) as f32 * c.nx as f32) as usize;
        c.void.get(col * c.nz + c.nz - 1).map_or(0.0, |v| *v as f32).clamp(0.0, 0.9)
    }
    /// Co plynie w tej czesci obiegu.
    pub fn reed(&self, i: &Item, part: Part) -> Flow {
        let (p, Some(b)) = (self.p, Body::of(i)) else { return Flow::default() };
        let y = if p.fallen || p.level() < 0.001 { DRY } else { surface(self.plan, i, p) };
        let warm = warmth(p.water_t());
        let steam = if p.pressure() < 2.0 { 0.25 } else { 0.8 };
        if let Part::Dump(n) = part {
            let open = p.relief as f32;
            // Przed zamknietym zaworem para stoi, a za nim jest woda z basenu.
            return Flow { v: 160.0 * open, steam: if n == 0 { steam } else if open > 0.02 { 0.4 + 0.6 * open } else { 0.0 }, cream: 1.0, fill: if n == 0 || open > 0.1 { Fill::None } else { Fill::Below([DRY, b.brim()]) }, warm: [0.1; 2], ..Default::default() };
        }
        // Bez wody w walczaku pompa nie ma czego zasysac i obieg sie rwie.
        let live = y < b.drum()[3] - SKIN;
        let v = if live { self.m.speed[4] } else { 0.0 };
        let xs = plan_core(self.plan, i).map_or(1, |c| b.stacks(c).0.len());
        // Woda wraca do kanalow o kilkanascie stopni chlodniejsza, bo miesza sie z zasilajaca.
        let cold = warmth(p.water_t() - 14.0 * (p.feed / p.spec.steam.max(1.0)).min(1.5));
        let (v, foam, warm) = match part {
            Part::Fall => (0.8 * v, 0.0, [cold; 2]),
            Part::Main => (0.9 * v, 0.0, [cold; 2]),
            Part::Foot(_) => (0.9 * v, 0.0, [cold; 2]),
            Part::Tube(n) => (0.55 * v, self.froth(xs, n), [cold, warm]),
            Part::Head(n) => (1.2 * v, self.froth(xs, n), [warm; 2]),
            Part::Dump(_) => unreachable!(),
        };
        let fill = if y == DRY { Fill::None } else if live && v > 1.0 { Fill::Full } else { Fill::Ends { at: [y, y], held: [false; 2] } };
        Flow { v, warm, steam, cream: 1.0, foam, rise: matches!(part, Part::Tube(_)), fill }
    }
    /// Walczak: woda i para z kanalow wpadaja z boku, para wychodzi gora, a woda dolem do pompy.
    pub fn drum(&self, i: &Item, taps: Vec<Tap>) -> Option<(Form, [f32; 4], Want)> {
        let (p, b) = (self.p, Body::of(i)?);
        let d = b.drum();
        let own = [d[0] + SKIN, d[1] + SKIN, d[2] - SKIN, d[3] - SKIN];
        let y = surface(self.plan, i, p);
        // Przylacze wody zasilajacej lezy kawalek od walczaka, a woda wpada dopiero w nim.
        let mut taps: Vec<Tap> = taps.into_iter().map(|t| {
            let shift = (own[0] + 2.0 - t.r[0]).max(0.0) - (t.r[2] - own[2] + 2.0).max(0.0);
            Tap { r: [t.r[0] + shift, t.r[1], t.r[2] + shift, t.r[3]], ..t }
        }).collect();
        let live = (self.m.speed[4] / 140.0).clamp(0.0, 1.2);
        if live > 0.02 && y < own[3] && !p.fallen {
            let gas: f32 = taps.iter().map(|t| t.gas.min(0.0)).sum();
            let (a, z) = (b.x(22.0 + SKIN + 5.0), b.x(130.0));
            // Mieszanina rozdziela sie przy samym wlocie: para idzie nad lustro, woda pod nie.
            taps.push(Tap { r: [a - 5.0, y.max(own[1] + 10.0), a + 5.0, own[3] - 10.0], v: [b.s * 40.0 * live, 0.0], water: 700.0 * live, gas: 0.0, warm: warmth(p.water_t()) });
            taps.push(Tap { r: [a - 5.0, own[1] + 6.0, a + 8.0, (y - 6.0).max(own[1] + 9.0)], v: [b.s * 60.0 * live, 0.0], water: 0.0, gas: -gas, warm: 0.0 });
            taps.push(Tap { r: [z - FALL / 2.0, own[3] - 8.0, z + FALL / 2.0, own[3]], v: [0.0, 60.0 * live], water: -700.0 * live, gas: 0.0, warm: 0.0 });
        }
        let want = Want {
            // Wpadajaca mieszanina podbija lustro o kilka jednostek, wiec wody jest odrobine mniej, zeby stalo tam, gdzie w modelu.
            level: Some(y + 5.0 * live.min(1.0)).filter(|_| !p.fallen), warm: warmth(p.water_t()), steam: if p.pressure() < 2.0 { 0.25 } else { 1.0 }, cream: 1.0,
            boil: (0.25 * p.void as f32 * live).min(0.2), zone: own, open: false, taps,
        };
        Some((Form::Round { full: own, r: BEND - SKIN }, own, want))
    }
    /// Basen pod reaktorem.
    pub fn bath(&self, i: &Item) -> Option<(Form, [f32; 4], Want)> {
        let (p, b) = (self.p, Body::of(i)?);
        let q = b.pool();
        let own = [q[0] + WALL, b.brim() - 18.0, q[2] - WALL, q[3] - DECK];
        let mut taps = vec![];
        if p.relief > 0.02 {
            let (low, x) = (b.foot + DOWN - 24.0, [b.x(-0.7 * b.wide()), b.x(150.0)]);
            taps.push(Tap { r: [x[0].min(x[1]), low - 8.0, x[0].max(x[1]), low - 2.0], v: [0.0, -40.0], water: 0.0, gas: 2600.0 * p.relief as f32, warm: 0.5 });
        }
        let want = Want { level: Some(b.brim()), warm: 0.12, boil: 0.5 * p.relief as f32, zone: [own[0], own[3] - 14.0, own[2], own[3]], taps, ..Default::default() };
        Some((Form::Round { full: own, r: 0.0 }, own, want))
    }
}
/// Rdzen w tym bloku.
pub fn plan_core<'a>(plan: &'a Plan, i: &Item) -> Option<&'a Item> {
    plan.items.iter().find(|c| c.kind == Kind::Core && c.within(i))
}
/// Lustro wody w RBMK na rysunku.
pub fn line(i: &Item, core: &Item, p: &Plant) -> Option<f32> {
    Some(Body::of(i)?.line(core, &p.spec, p.level()))
}

/// Gorna plyta lezy tuz nad grafitem i jest gruba na trzy metry.
pub const PLATE: f32 = 60.0;
/// Szerokosc gornej plyty, ktora dawniej lezala na calym zbiorniku i miala szerokosc `w`. W dol do siatki, zeby zmiescila sie w szybie
/// i nie zdrozala rozbudowa.
pub fn plate(w: f32) -> f32 {
    (0.8 * w / SNAP + 0.01).floor() * SNAP
}
/// Kladzie gorna plyte na grafit.
pub fn cover(plan: &mut Plan) {
    let Some((v, c)) = plan.items.iter().find(|v| v.drum).and_then(|v| Some((v.clone(), plan_core(plan, v)?.clone()))) else { return };
    for l in plan.items.iter_mut().filter(|l| l.kind == Kind::Lid && (l.center()[0] - v.center()[0]).abs() < 0.5 * v.size[0]) {
        l.at[1] = ((c.at[1] - RIM) / SNAP).floor() * SNAP - l.size[1];
    }
}
/// Zbiornik, w ktorym stoi rdzen RBMK, dostaje walczak, pompe i basen, a inny je traci. Dziala tak samo na starym zapisie i na
/// projekcie, w ktorym gracz wlasnie zmienil paliwo: sasiedzi odsuwaja sie, rury zostaja polaczone.
pub fn settle(plan: &mut Plan) -> bool {
    let core = |p: &Plan, v: &Item| plan_core(p, v).cloned();
    if let Some(i) = plan.items.iter().position(|v| v.drum && core(plan, v).is_some_and(|c| c.fuel != Fuel::Rbmk)) {
        plan.items[i].drum = false;
        for l in plan.items.iter_mut().filter(|l| l.kind == Kind::Lid) {
            let new = [grid(l.size[0] / 0.8), grid(l.size[1] * 40.0 / PLATE).max(SNAP)];
            l.at[0] = grid(l.at[0] + (l.size[0] - new[0]) / 2.0);
            l.size = new;
        }
        return true;
    }
    let Some(at) = plan.items.iter().position(|v| v.kind == Kind::Vessel && !v.drum && core(plan, v).is_some_and(|c| c.fuel == Fuel::Rbmk)) else { return false };
    let id = plan.items[at].id;
    // Walczak staje od strony turbiny.
    let mid = plan.items[at].center()[0];
    let left = plan.first(Kind::Turbine).is_some_and(|t| t.center()[0] < mid);
    // Woda zasilajaca wchodzi teraz tylko od strony walczaka, a wtrysk z przeciwnej.
    let roles = plan.check();
    let swap: Vec<u32> = plan.pipes.iter().filter(|q| {
        let n = if q.from.0 == id { q.from.1 } else if q.to.0 == id { q.to.1 } else { return false };
        match roles.role(q.id).0 { Role::Feed => n == 3, Role::Injection | Role::Reserve => n == 2, _ => false }
    }).map(|q| q.id).collect();
    for q in &mut plan.pipes {
        if !swap.contains(&q.id) { continue }
        for e in [&mut q.from, &mut q.to] { if e.0 == id { e.1 = 5 - e.1 } }
    }
    let v = &mut plan.items[at];
    let was = [2, 3].map(|n| v.socket(n).at[1]);
    (v.drum, v.flip) = (true, left);
    let b = Body::of(v).unwrap();
    // Przylacza sa teraz na innej wysokosci: ostatni odcinek rury idzie za swoim, zamiast zawracac.
    let now = [2, 3].map(|n| v.socket(n).at[1]);
    for q in &mut plan.pipes {
        let (first, n) = if q.to.0 == id { (false, q.to.1) } else if q.from.0 == id { (true, q.from.1) } else { continue };
        if let (Some(k), Some(p)) = (n.checked_sub(2), if first { q.via.first_mut() } else { q.via.last_mut() }) {
            if (p[1] - was[k as usize]).abs() < SNAP { p[1] = now[k as usize] }
        }
    }
    // Pokrywa schodzi w glab szybu, na sam grafit, wiec jest wezsza, a za to grubsza.
    for l in plan.items.iter_mut().filter(|l| l.kind == Kind::Lid) {
        let new = [plate(l.size[0]), grid(l.size[1] * PLATE / 40.0)];
        l.at[0] = grid(l.at[0] + (l.size[0] - new[0]) / 2.0);
        l.size = new;
    }
    cover(plan);
    let annex = b.annex();
    let need = |r: [f32; 4]| annex.iter().filter(|a| r[1] < a[3] && r[3] > a[1]).map(|_| ((b.x(SIDE) - if b.s > 0.0 { r[0] } else { r[2] }) * b.s + 40.0).max(0.0)).fold(0.0, f32::max);
    let beyond = |x: f32| (x - b.edge) * b.s > 0.0;
    let by = plan.items.iter().filter(|i| i.id != id && !matches!(i.kind, Kind::Core | Kind::Lid | Kind::Containment | Kind::Crane) && beyond(i.center()[0])).map(|i| need(i.bounds())).fold(0.0, f32::max);
    let by = (by / SNAP).ceil() * SNAP * b.s;
    if by == 0.0 { return true }
    for i in &mut plan.items {
        let q = i.bounds();
        let across = q[0] < b.edge && q[2] > b.edge;
        if i.id == id || matches!(i.kind, Kind::Core | Kind::Lid) || matches!(i.kind, Kind::Crane) && across { continue }
        if across && i.kind == Kind::Containment {
            i.size[0] += by.abs();
            if by < 0.0 { i.at[0] += by }
        } else if beyond(i.center()[0]) { i.at[0] += by }
    }
    for v in plan.pipes.iter_mut().flat_map(|q| &mut q.via).filter(|v| beyond(v[0])) { v[0] += by }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use Kind::*;

    /// Gotowy projekt sprzed walczaka: szeroki zbiornik z grafitem w srodku, pokrywa na wierzchu i maszyny tuz obok.
    fn old() -> Plan {
        let mut p = Plan { unit: 20.0, ..Default::default() };
        let put = |p: &mut Plan, k: Kind, x: f32, y: f32, w: f32, h: f32| { let id = p.add(k, [x, y]); p.item_mut(id).unwrap().size = [w, h]; id };
        let v = put(&mut p, Vessel, 60.0, 140.0, 280.0, 340.0);
        let c = put(&mut p, Core, 100.0, 270.0, 200.0, 170.0);
        p.item_mut(c).unwrap().fuel = Fuel::Rbmk;
        put(&mut p, Lid, 50.0, 120.0, 300.0, 40.0);
        let t = put(&mut p, Turbine, 520.0, 40.0, 180.0, 110.0);
        put(&mut p, Generator, 720.0, 55.0, 110.0, 80.0);
        let s = put(&mut p, Condenser, 580.0, 230.0, 240.0, 160.0);
        p.join((v, 1), (t, 0), &[]);
        p.join((t, 1), (s, 0), &[]);
        p.join((s, 1), (v, 2), &[]);
        let i = put(&mut p, Injection, -170.0, 230.0, 90.0, 110.0);
        p.join((i, 0), (v, 3), &[[40.0, 440.0], [40.0, 350.0]]);
        p
    }
    fn cross(a: [f32; 4], b: [f32; 4]) -> bool {
        a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1]
    }

    #[test]
    fn dawny_projekt_dostaje_walczak() {
        for mirror in [false, true] {
            let mut p = old();
            // Ten sam projekt odbity w lustrze: turbina stoi z lewej.
            if mirror {
                for i in &mut p.items { i.at[0] = 400.0 - i.at[0] - i.size[0] }
                for v in p.pipes.iter_mut().flat_map(|q| &mut q.via) { v[0] = 400.0 - v[0] }
                for q in &mut p.pipes { for e in [&mut q.from, &mut q.to] { if e.0 == p.items[0].id && e.1 > 1 { e.1 = 5 - e.1 } } }
            }
            let was = p.clone();
            assert!(settle(&mut p) && !settle(&mut p), "drugi raz nie ma czego poprawiac");
            let v = p.first(Vessel).unwrap();
            let (b, c) = (Body::of(v).unwrap(), p.first(Core).unwrap());
            assert_eq!(b.s, if mirror { -1.0 } else { 1.0 });
            // Blok i rdzen stoja tam, gdzie staly, wiec model liczy to samo co dawniej.
            assert!(v.at == was.first(Vessel).unwrap().at && c.at == was.first(Core).unwrap().at && p.pipes.len() == was.pipes.len());
            let l = p.first(Lid).unwrap().bounds();
            assert!(l[3] <= c.at[1] - RIM && l[1] > b.top + DECK && l[0] > v.at[0] + WALL && l[2] < v.at[0] + v.size[0] - WALL, "{l:?}");
            for i in p.items.iter().filter(|i| !matches!(i.kind, Vessel | Core | Lid)) {
                for a in b.annex() { assert!(!cross(a, i.bounds()), "{mirror} {:?} {:?} {a:?}", i.kind, i.bounds()) }
            }
            // Zadna rura nie zawraca sama po sobie.
            for q in &p.pipes {
                assert!(p.path(q).windows(3).all(|w| (w[1][0] - w[0][0]) * (w[2][0] - w[1][0]) + (w[1][1] - w[0][1]) * (w[2][1] - w[1][1]) >= 0.0), "{mirror} {:?}", p.path(q));
                let n = [q.from, q.to].into_iter().find(|e| e.0 == v.id).map(|e| e.1);
                let role = p.check().role(q.id).0;
                match role { Role::Main => assert_eq!(n, Some(1)), Role::Feed => assert_eq!(n, Some(2)), Role::Injection => assert_eq!(n, Some(3)), _ => {} }
            }
        }
    }
    #[test]
    fn zmiana_paliwa_w_obie_strony() {
        let mut p = Plan::preset(Fuel::Rbmk);
        let lid = p.first(Lid).unwrap().size;
        let fuel = |p: &mut Plan, f: Fuel| p.items.iter_mut().find(|i| i.kind == Core).unwrap().fuel = f;
        fuel(&mut p, Fuel::Bwr);
        assert!(settle(&mut p) && Body::of(p.first(Vessel).unwrap()).is_none());
        let at = p.first(Turbine).unwrap().at;
        fuel(&mut p, Fuel::Rbmk);
        assert!(settle(&mut p) && p.first(Lid).unwrap().size == lid && p.first(Turbine).unwrap().at == at, "{:?}", p.first(Lid));
    }
    /// Zwykle lustro stoi troche ponad polowa walczaka, a paliwo odslania sie dokladnie wtedy, gdy mowi tak model.
    #[test]
    fn lustro_schodzi_z_walczaka_do_kanalow() {
        let p = Plan::preset(Fuel::Rbmk);
        let (b, c, k) = (Body::of(p.first(Vessel).unwrap()).unwrap(), p.first(Core).unwrap(), Fuel::Rbmk.spec());
        let (d, at) = (b.drum(), |l: f64| b.line(c, &k, l));
        assert!((at(k.level) + FULL - (d[1] + d[3]) / 2.0).abs() < 0.1);
        assert!((at(k.core[1]) - c.at[1]).abs() < 0.1 && (at(k.core[0]) - c.at[1] - c.size[1]).abs() < 0.1);
        let all: Vec<f32> = (0..160).map(|n| at(0.1 * n as f64)).collect();
        assert!(all.windows(2).all(|w| w[1] <= w[0] + 1.0e-3 && w[0] - w[1] < 12.0), "{all:?}");
    }
    /// Kazdy kanal ma wlasna rurke do walczaka, rurki sie nie krzyzuja, a wszystko miesci sie w bloku i dobudowce.
    #[test]
    fn rurki_trafiaja_do_walczaka() {
        for flip in [false, true] {
            for n in [4, 6] {
                let mut p = crate::order::begin(n);
                p.items.iter_mut().find(|i| i.kind == Vessel).unwrap().flip = flip;
                let v = p.first(Vessel).unwrap();
                let (b, d, all) = (Body::of(v).unwrap(), Body::of(v).unwrap().drum(), reeds(&p, v));
                let heads: Vec<&Reed> = all.iter().filter(|r| matches!(r.part, Part::Head(_))).collect();
                assert!(heads.len() >= 3 && all.windows(2).all(|w| w[1].key == w[0].key + 1));
                for r in &heads { let e = r.pts[2]; assert!(e[0] > d[0] && e[0] < d[2] && e[1] > d[1] && e[1] < d[3], "{e:?} {d:?}") }
                for (n, a) in heads.iter().enumerate() { for o in &heads[n + 1..] {
                    assert!((a.pts[1][1] - o.pts[1][1]).abs() > REED + 1.0);
                    // Rurka blizszego kanalu idzie w gore przed ta, ktora nad nia przechodzi.
                    let (far, near) = if (a.pts[0][0] - o.pts[0][0]) * b.s < 0.0 { (a, o) } else { (o, a) };
                    assert!(far.pts[1][1] < near.pts[1][1]);
                } }
                let boxes: Vec<[f32; 4]> = b.annex().into_iter().chain([v.bounds()]).collect();
                for q in all.iter().flat_map(|r| &r.pts) { assert!(boxes.iter().any(|a| q[0] >= a[0] && q[0] <= a[2] && q[1] >= a[1] - 8.0 && q[1] <= a[3]), "{q:?}") }
            }
        }
    }
}
