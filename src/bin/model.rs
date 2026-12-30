//! Przebiegi awarii w konsoli: cargo run --release --bin model
use elektrownia::plant::*;

fn show(name: &str, spec: Spec, secs: usize, every: usize, set: impl Fn(&mut Plant)) {
    let mut p = Plant::new(spec);
    p.run(60.0);
    let t0 = p.time;
    set(&mut p);
    println!("\n== {name}\n   t   MWt  MWe   bar  poziom  para woda  kPa  rurki basen  prety pecherze paliwo sucho  H2  wyciek obud");
    let mut peak = (0.0, 0.0);
    for t in 0..=secs {
        if t % every == 0 {
            println!(
                "{t:4} {:5.0} {:4.0} {:5.1} {:6.2} {:5.0} {:4.0} {:5.1} {:5.1} {:5.1} {:5.2} {:6.2} {:7.0} {:6.0} {:4.0} {:6.0} {:5.2}",
                p.power(), p.electric, p.vessel.s.p, p.level(), p.steam, p.feed, p.condenser.s.p * 100.0, p.coil, p.basin,
                p.rods, p.void, p.fuel, p.dry, p.hydrogen, p.leak, p.containment
            );
        }
        for _ in 0..10 {
            p.run(0.1);
            if p.vessel.s.p > peak.0 { peak = (p.vessel.s.p, p.time - t0) }
        }
    }
    println!("szczyt {:.1} bar po {:.0} s", peak.0, peak.1);
    println!("szczyt mocy {:.0} MW, pokrywa {:.1} m", p.peak, p.lid[0]);
    for (t, e) in &p.events {
        println!("  {:6.1} s  {e}", t - t0);
    }
}

/// Doba na probe we wszystkich reaktorach: bez programu, z programem z pliku i z wzorcowym.
/// Bez pliku probe przechodzi gotowy „Szuka usterki” z jedna dopisana linia.
fn days(file: Option<&str>) {
    use elektrownia::contest::{Contest, WHO};
    use elektrownia::plan::{Fuel, Plan};
    let own = file.map(|f| std::fs::read_to_string(f).unwrap());
    for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Pebble] {
        let check = Plan::preset(f).check();
        let text = own.clone().unwrap_or_else(|| elektrownia::contest::lined(&check.spec.unwrap()));
        let mut c = Contest::new(&check, None, &text, None).unwrap();
        let from = std::time::Instant::now();
        while !c.over() { c.attempt(1000) }
        println!("{f:?}, {:.0} s", from.elapsed().as_secs_f64());
        for (n, bad) in c.days.iter().enumerate() {
            println!("  {:?} {bad:?}", WHO.map(|w| c.score(w, n).unwrap()));
            for r in WHO.map(|w| c.race(w, n).unwrap()) {
                println!("    {:?} {:?} {:?} {:?} {:?}", r.who, r.shift.lines().iter().map(|l| l.2.round()).collect::<Vec<_>>(), r.shift.wreck, r.fault(), r.plant.events.iter().map(|e| format!("{:.1} {}", e.0 / 3600.0, e.1)).collect::<Vec<_>>());
            }
        }
    }
}

/// Mapa rdzenia: moc kazdej komorki w procentach sredniej, gora na gorze.
fn map(p: &Plant) {
    use elektrownia::lattice::most;
    let (nx, nz) = (p.core.nx, p.core.nz);
    println!("{} {:.0} s: n {:.3} rho {:.0} pcm, prety {:.2}, bor {:.0}, najwiecej {:.2}, pecherze {:.2}, paliwo {:.0}/{:.0} C, ksenon {:.2}", p.spec.name, p.time, p.neutrons, p.rho * 1.0e5, p.rods, p.boron, most(&p.core.flux), p.void, p.fuel, most(&p.core.fuel), p.xenon);
    for z in (0..nz).rev().step_by(3) {
        println!("   {}", (0..nx).map(|x| format!("{:4.0}", 100.0 * p.core.flux[x * nz + z])).collect::<String>());
    }
}

/// Rdzen po starcie, po minucie, po godzinie i po 12 godzinach oraz czas liczenia jednego kroku.
fn cores(only: &str) {
    std::thread::scope(|t| {
        for k in [BWR, POOL, LIDDED, RBMK, PWR].into_iter().filter(|k| k.name.contains(only)) {
            t.spawn(move || {
                let mut p = Plant::new(k);
                let mut shots = vec![p.clone()];
                let from = std::time::Instant::now();
                for s in [60.0, 3540.0, 3600.0 * 11.0] { p.run(s); shots.push(p.clone()) }
                let each = from.elapsed().as_secs_f64() / (p.time / 0.01) * 1.0e6;
                let _out = std::io::stdout().lock();
                shots.iter().for_each(map);
                println!("krok {each:.2} us, {:?}\n", p.events);
            });
        }
    });
}

/// Elektrownie roznej wielkosci: kazda jednostke liczy osobny watek.
/// Rdzen: szerokosc i wysokosc wzgledem gotowca, reszta (turbina, skraplacz, pompy, chlodnia) dopasowana albo nie.
fn sizes() {
    use elektrownia::plan::{Fuel, Kind, Plan};
    let mut cases: Vec<(Fuel, f32, f32, f32, bool)> = vec![];
    for f in [Fuel::Bwr, Fuel::Pwr] {
        for (w, h) in [(0.6, 0.9), (1.0, 1.0), (1.1, 1.0), (1.2, 1.0), (1.3, 1.0), (1.0, 1.44), (1.2, 1.2)] { cases.push((f, w, h, 1.0, true)) }
    }
    for (w, h) in [(1.2, 1.0), (1.35, 1.0), (1.45, 1.0), (1.55, 1.0), (1.0, 2.1)] { for all in [false, true] { cases.push((Fuel::Bwr, w, h, if all { 9.0 } else { 1.0 }, false)) } }
    for t in [0.5, 0.7, 1.0, 1.4] { cases.push((Fuel::Bwr, 1.0, 1.0, t, false)) }
    std::thread::scope(|s| {
        for (f, w, h, tower, fit) in cases {
            s.spawn(move || {
                let mut plan = Plan::preset(f);
                let r = w * w * h;
                for i in &mut plan.items {
                    let (x, y) = match i.kind {
                        Kind::Core => (w, h),
                        Kind::Turbine | Kind::Condenser if fit || tower == 9.0 => (r.sqrt(), r.sqrt()),
                        Kind::Tower if fit || tower == 9.0 => (r.sqrt(), 1.0),
                        Kind::Tower => (tower, 1.0),
                        Kind::Vessel if fit => (w, 1.0),
                        Kind::Boiler | Kind::Pressurizer => (r.sqrt(), 1.0),
                        _ => (1.0, 1.0),
                    };
                    if i.kind == Kind::Core { i.at[0] -= i.size[0] * (x - 1.0) / 2.0; i.at[1] -= i.size[1] * (y - 1.0) }
                    if i.kind == Kind::Vessel { i.at[0] -= i.size[0] * (x - 1.0) / 2.0 }
                    (i.size[0], i.size[1]) = (i.size[0] * x, i.size[1] * y);
                    if i.kind == Kind::Pump && (fit || tower == 9.0) { i.power *= r }
                }
                let c = plan.check();
                let bad: Vec<_> = c.notes.iter().filter(|n| n.0 != elektrownia::plan::Level::Good).map(|n| n.1.clone()).collect();
                let Some(mut p) = c.plant() else { return println!("{f:?} {w}x{h}: {bad:?}") };
                p.run(1800.0);
                println!("{f:?} rdzen {w}x{h} chlodnia {tower} siatka {:?}: {:.0} z {:.0} MWt, {:.0} MWe, basen {:.1} C, {:.1} kPa, poziom {:.1}/{:.1}, prety {:.2}, uwagi {bad:?}, {:?}", p.spec.grid, p.power(), p.spec.rated, p.electric, p.basin, p.condenser.s.p * 100.0, p.level(), p.spec.level, p.rods, p.events);
            });
        }
    });
}

/// Ksztalt rdzenia, zbiornik i stabilnosc: rozrzut mocy w kolejnych pieciu minutach i przechyl miedzy kolumnami.
fn shapes() {
    use elektrownia::plan::{Fuel, Kind, Plan};
    std::thread::scope(|s| {
        for (w, h) in [(1.0, 1.0), (1.23, 1.0), (1.3, 0.9), (1.45, 0.72), (1.6, 0.6), (1.7, 0.52), (1.35, 1.0), (1.45, 1.0)] { for wide in [1.0, 1.25, 1.5] {
            s.spawn(move || {
                let mut plan = Plan::preset(Fuel::Bwr);
                let r: f32 = w * w * h;
                for i in &mut plan.items {
                    let (x, y) = match i.kind {
                        Kind::Core => (w, h),
                        Kind::Turbine | Kind::Condenser | Kind::Tower => (r.sqrt(), r.sqrt()),
                        Kind::Vessel => (wide, 1.0),
                        _ => (1.0, 1.0),
                    };
                    if matches!(i.kind, Kind::Core | Kind::Vessel) { i.at[0] -= i.size[0] * (x - 1.0) / 2.0 }
                    if i.kind == Kind::Core { i.at[1] -= i.size[1] * (y - 1.0) }
                    (i.size[0], i.size[1]) = (i.size[0] * x, i.size[1] * y);
                    if i.kind == Kind::Pump { i.power *= r }
                }
                let c = plan.check();
                let Some(mut p) = c.plant() else { return println!("{w}x{h} zbiornik {wide}: {:?}", c.notes.iter().filter(|n| n.0 == elektrownia::plan::Level::Bad).collect::<Vec<_>>()) };
                p.generator = true;
                let mut row = String::new();
                for _ in 0..6 {
                    let (mut a, mut b, mut t) = (f64::MAX, 0.0f64, 0.0f64);
                    for _ in 0..600 { p.run(0.5); let v = p.power() / p.spec.rated; a = a.min(v); b = b.max(v); t = t.max(p.tilt()) }
                    row += &format!(" {:.0}-{:.0}% ({:.2})", a * 100.0, b * 100.0, t);
                }
                println!("{w}x{h} zbiornik {wide} {:.0} MWt siatka {:?}:{row} {:?}", p.spec.rated, p.spec.grid, p.scram);
            });
        } }
    });
}

/// Wyposazenie obudowy w probach: "model oslony Seal" liczy wszystkie zestawy w kazdym reaktorze z obudowa.
fn shelters(only: String) {
    use elektrownia::plan::{Fuel, Kind, Plan};
    use elektrownia::trial::{cost, Case, Trial};
    let args: Vec<String> = std::env::args().collect();
    let sets: Vec<&str> = args.get(4).map_or(vec!["", "f", "s", "p", "d", "r", "sd", "rd", "pd", "sp", "spd", "rpd", "fd", "sr", "spdr"], |a| a.split(',').collect());
    for f in [Fuel::Pwr, Fuel::Bwr, Fuel::Heavy].into_iter().filter(|f| args.get(3).is_none_or(|a| *a == format!("{f:?}"))) {
        for case in [Case::Grid, Case::Wave, Case::Break, Case::Pumps, Case::Worst, Case::Day, Case::Seal].into_iter().filter(|c| only.is_empty() || only == format!("{c:?}")) {
            println!("== {f:?} {case:?}");
            for part in sets.chunks(4) { std::thread::scope(|s| {
                let all: Vec<_> = part.iter().map(|&set| s.spawn(move || {
                    let mut plan = Plan::preset(f);
                    if set.contains('f') { plan.equip(Kind::Filter, 0.0); }
                    if set.contains('a') { plan.equip(Kind::Accumulator, 0.0); }
                    if set.contains('b') { let b = plan.equip(Kind::Battery, 0.0); plan.item_mut(b).unwrap().size[1] *= 6.5; }
                    let i = plan.items.iter_mut().find(|i| i.kind == Kind::Containment).unwrap();
                    i.extra = Kit { spray: set.contains('s'), plates: set.contains('p'), dish: set.contains('d'), roof: set.contains('r') };
                    let from = std::time::Instant::now();
                    let mut t = Trial::new(case, &plan.check()).unwrap();
                    let (mut top, mut rich) = (0.0f64, 0.0f64);
                    let mut row = String::new();
                    while t.done.is_none() {
                        t.go(60.0);
                        let p = &t.plant;
                        (top, rich) = (top.max(p.containment), rich.max(p.hydrogen));
                        if std::env::var("CO").is_ok() && p.time % 3600.0 < 60.0 { row += &format!("\n   {:4.1} h: obudowa {:.2} bar, H2 {:.0}, basen {:.0} C, mgla {:.0} t, stop {:.2} {:.0} C, beton {:.2} m, dach {:.2}, poziom {:.1}, paliwo {:.0}, jod {:.5}% w obudowie {:.3}, zbiornik {:.2}", p.time / 3600.0, p.containment, p.hydrogen, p.pool, p.fog() / 1000.0, p.slag, p.slag_t, p.eaten, p.shelter.left, p.level(), p.dry, 100.0 * p.dose.out, p.dose.house, p.backup.lines.first().map_or(0.0, |l| l.left)) }
                    }
                    let (p, d) = (&t.plant, t.done.unwrap());
                    format!("{set:>5} {:3.0} mln {} {:4.1} h, topi sie {:?}, obudowa do {top:.2} z {:.1}, H2 do {rich:.0} kg, spalony {}, peklo {}, jod {:.5}%, beton {:.2} m, stop {:.0} C, dach {:.2} plytki {:.0} kg ({:.0} s liczenia){row}", cost(&plan), if d.good { "OK " } else { "NIE" }, p.time / 3600.0, d.melted.map(|t| (t / 360.0).round() / 10.0), p.spec.limit(), p.burned, p.exploded, 100.0 * d.out, p.eaten, p.slag_t, p.shelter.left, p.shelter.joined, from.elapsed().as_secs_f64())
                })).collect();
                for t in all { println!("{}", t.join().unwrap()) }
            }) }
        }
    }
}

fn main() {
    let only = std::env::args().nth(1).unwrap_or_default();
    if only == "tmi" {
        let mut p = Plant::new(PWR);
        p.run(300.0);
        p.time = 0.0;
        (p.stuck, p.feed_on, p.feed, p.injection_ok) = (true, false, 0.0, false);
        p.stop_turbine("proba");
        while p.time < 20000.0 {
            if p.time > 479.0 { p.feed_on = true }
            if p.time > 5999.0 { p.recirc_on = false }
            println!("{:6.0} {:5.0} MW {:5.1} bar {:4.0} C pecherze {:.2} poziom {:.2} bor {:.0} rho {:.0} odsloniete {:.2} sucho {:.0} H2 {:.0} stopione {:.2} ucieklo {:.0}", p.time, p.power(), p.primary.p, p.primary.t, p.primary.void, p.primary.level, p.boron, p.rho * 1.0e5, p.bare(), p.dry, p.hydrogen, p.melted(), p.primary.lost);
            p.run(if p.time < 60.0 { 10.0 } else if p.time < 480.0 { 60.0f64.min(480.0 - p.time).max(1.0) } else { 460.0f64.min(if p.time < 6000.0 { 6000.0 - p.time } else { 460.0 }).max(1.0) });
        }
        return println!("{:?}", p.events);
    }
    if only == "oslony" { return shelters(std::env::args().nth(2).unwrap_or_default()) }
    if only == "doby" { return days(std::env::args().nth(2).as_deref()) }
    if only == "wielkosci" { return sizes() }
    if only == "ksztalty" { return shapes() }
    if only == "rdzen" { return cores(&std::env::args().nth(2).unwrap_or_default()) }
    let all: [(&str, Spec, usize, usize, fn(&mut Plant)); 14] = [
        ("praca", BWR, 600, 100, |_| {}),
        ("turbina stop, obejscie zablokowane", BWR, 60, 5, |p| { p.bypass_stuck = true; p.stop_turbine("Turbina stop") }),
        ("turbina stop, obejscie dziala", BWR, 120, 15, |p| p.stop_turbine("Turbina stop")),
        ("pompy zasilajace stop", BWR, 240, 20, |p| p.feed_on = false),
        ("pompa chlodzaca stop", BWR, 300, 20, |p| p.cooling_set = 0.0),
        ("recyrkulacja stop", BWR, 60, 10, |p| p.recirc_on = false),
        ("peknieta rura zasilajaca, bez wtrysku", BWR, 3600, 300, |p| { p.hole = Some(Break::Water(0.03)); p.feed_on = false; p.injection_ok = false }),
        ("basen", POOL, 600, 100, |_| {}),
        ("basen: pret wyrwany, 2 dolary", POOL, 20, 2, |p| { p.auto = false; p.extra = 0.013 }),
        ("z pokrywa", LIDDED, 600, 100, |_| {}),
        ("z pokrywa: SL-1", LIDDED, 4, 1, |p| { p.auto = false; p.extra = 0.020 }),
        ("rbmk", RBMK, 600, 100, |_| {}),
        ("rbmk: czarnobyl", RBMK, 30, 1, |p| {
            p.auto = false;
            p.hold(0.0625, 0.0, 900.0);
            p.recirc_on = false;
            p.run(8.0);
            p.trip(Trip::Manual);
        }),
        ("rbmk: ten sam przycisk przy pelnej mocy", RBMK, 60, 10, |p| p.trip(Trip::Manual)),
    ];
    for (name, spec, secs, every, set) in all {
        if name.contains(&only) {
            show(name, spec, secs, every, set);
        }
    }
}
