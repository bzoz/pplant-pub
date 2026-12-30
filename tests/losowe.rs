//! Losowe klikanie i losowe projekty: nic nie moze sie wywrocic ani dac bzdurnych liczb.
use elektrownia::app::{App, Input, Key, Stroke, Tool};
use elektrownia::plan::{Fuel, Kind, Plan};
use elektrownia::plant::{Plant, Trip};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.next() * n as f32) as usize).min(n - 1)
    }
}

fn sane(p: &Plant, what: &str) {
    let v = [p.power(), p.electric, p.vessel.s.p, p.vessel.s.t, p.level(), p.condenser.s.p, p.basin, p.coil, p.dry, p.fuel, p.containment, p.pool, p.hydrogen, p.lid[0], p.feed_temp, p.pressure(), p.water_t(), p.primary.water];
    // Zimny wodor chlodzi paliwo silnika daleko ponizej zera, najwyzej do zera bezwzglednego.
    let cold = |n: usize| if p.spec.engine.is_some() && matches!(n, 8 | 9) { -273.15 } else { 0.0 };
    assert!(v.iter().enumerate().all(|(n, x)| x.is_finite() && *x > cold(n) - 1.0e-6), "{what}: {v:?} po {} s, {:?}", p.time, p.events);
    assert!(p.electric <= 1.6 * p.spec.rated && p.basin < 105.0, "{what}: {v:?}");
    if p.spec.engine.is_some() {
        let r = &p.rocket;
        let v = [r.fuel[0], r.fuel[1], r.fuel[2], r.mirror, r.pipe, r.jacket, r.drive, r.chamber, r.press, r.flow, r.pump, r.valve, r.tank, r.spilled, r.thrust, r.isp, r.gained, r.cracks, r.slag, r.peak, p.neutrons, r.angle()];
        assert!(v.iter().all(|x| x.is_finite() && *x >= 0.0), "{what}: {r:?}");
        // Gaz z jadrowego silnika na wodor nie ucieknie szybciej niz ok. 9,5 km/s, a rdzen nie wybucha.
        assert!(r.isp < 970.0 && r.chamber < 3400.0 && r.cracks <= 1.0 && r.slag <= 1.0 && p.power() < 60.0 * p.spec.rated, "{what}: {} MW, {r:?}", p.power());
    }
}

#[test]
fn losowe_klikanie() {
    std::thread::scope(|t| {
        for seed in 1..=10u64 {
            t.spawn(move || {
                let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                let mut a = App::new();
                a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-test-{seed}"));
                a.open(Plan::ready(Fuel::ALL[seed as usize % Fuel::ALL.len()]));
                // Co trzeci robot stuka palcem w telefon, raz pionowy, raz poziomy.
                let touch = seed % 3 == 0;
                let (w, h) = if !touch { (1600.0, 900.0) } else if seed % 2 == 0 { (1170.0, 2340.0) } else { (2532.0, 1170.0) };
                if touch { a.dpi = 3.0 }
                let mut i = Input::default();
                let keys = [Key::Space, Key::Escape, Key::Delete, Key::F, Key::R, Key::S, Key::V, Key::Z, Key::Y, Key::One, Key::Two, Key::Three, Key::Four, Key::Enter, Key::Backspace, Key::Left, Key::Right, Key::Up, Key::Down];
                for n in 0..4000 {
                    i.keys.clear();
                    i.pressed = false;
                    i.released = false;
                    i.wheel = if r.below(40) == 0 { r.next() * 4.0 - 2.0 } else { 0.0 };
                    if r.below(3) == 0 { i.mouse = [r.next() * w, r.next() * h] }
                    if r.below(5) == 0 { i.pressed = !i.left; i.left = !i.left; i.released = !i.left }
                    i.touch = touch;
                    i.tap = touch && i.released && r.below(2) == 0;
                    if r.below(50) == 0 { i.pan = !i.pan }
                    if r.below(12) == 0 { i.keys.push(Stroke { ctrl: r.below(2) == 0, ..keys[r.below(keys.len())].into() }) }
                    if a.run.is_none() && r.below(8) == 0 {
                        a.tool = match r.below(5) { 0 => Tool::Pipe, 1 => Tool::Select, _ => Tool::Place(Kind::ALL[r.below(Kind::ALL.len())]) };
                    }
                    if n % 700 == 699 { a.open(Plan::ready(Fuel::ALL[r.below(Fuel::ALL.len())])); a.start() }
                    // Co jakis czas robot trafia do suwnicy, czasem przy otwartym reaktorze.
                    if n % 700 == 100 {
                        if let Some(run) = &mut a.run {
                            if r.below(2) == 0 { run.plant.trip(Trip::Manual); run.plant.run(60.0); run.open_up(); }
                        }
                        a.enter(true);
                    }
                    a.frame(&i, w, h, 1.0 / 60.0);
                    if let Some(run) = &a.run {
                        sane(&run.plant, "klikanie");
                        if let Some(q) = &run.hall { assert!([q.pool.k, q.pool.power, q.dose].iter().all(|x| x.is_finite()) && q.at.iter().all(|x| x.is_finite()) && q.pool.k < 1.3, "{q:?}") }
                    }
                    // Kazdy stan edytora da sie zapisac i wczytac.
                    if n % 50 == 0 {
                        // Warsztatu gra nie zapisuje, wiec w pliku nie ma o nim znaku.
                        assert_eq!(Plan::load(&a.plan.save()).expect("wczytanie"), Plan { bench: None, ..a.plan.clone() })
                    }
                }
                let _ = std::fs::remove_dir_all(&a.folder);
            });
        }
    });
}

/// Rdzen silnika musi zmiescic sie w reflektorze, a dysza go dotykac: inaczej projekt slusznie sie nie uruchomi.
fn tidy(p: &mut Plan) {
    let find = |p: &Plan, k| p.items.iter().position(|i| i.kind == k).unwrap();
    let (r, c, n) = (find(p, Kind::Reflector), find(p, Kind::Core), find(p, Kind::Nozzle));
    let (at, size) = (p.items[r].at, p.items[r].size);
    for a in 0..2 {
        p.items[c].size[a] = p.items[c].size[a].min(size[a] - 50.0);
        p.items[c].at[a] = at[a] + (size[a] - p.items[c].size[a]) / 2.0;
    }
    p.items[n].at = [at[0] + size[0], at[1] + (size[1] - p.items[n].size[1]) / 2.0];
}

#[test]
fn losowe_wymiary_i_awarie() {
    std::thread::scope(|t| {
        for f in Fuel::ALL {
            t.spawn(move || {
                let mut r = Rng(f as u64 + 77);
                let mut ran = 0;
                // W okrecie jest ciasno: wiekszosc losowych wymiarow przebija kadlub i slusznie nie rusza.
                for n in 0..if f == Fuel::Sub { 45 } else { 14 } {
                    let mut p = Plan::preset(f);
                    for i in p.items.iter_mut().filter(|i| !i.kind.fitting()) {
                        for a in 0..2 { i.size[a] = (i.size[a] * (0.6 + 0.9 * r.next()) / 10.0).round().max(2.0) * 10.0 }
                    }
                    // Pompa i zawor wtrysku nie maja suwaka wydajnosci.
                    let kit: Vec<u32> = p.items.iter().map(|i| i.id).filter(|&i| p.kit(i)).collect();
                    for i in p.items.iter_mut().filter(|i| !kit.contains(&i.id)) { i.power = 0.3 + 1.5 * r.next() }
                    if f == Fuel::Rocket { tidy(&mut p) }
                    let Some(mut m) = p.check().plant() else { continue };
                    ran += 1;
                    m.run(120.0);
                    sane(&m, "ustalanie");
                    if f == Fuel::Rocket {
                        m.auto = n % 2 == 0;
                        [Plant::fail_pump, Plant::fail_drum, Plant::fail_pipe, Plant::fail_valve, |m: &mut Plant| m.trip(Trip::Manual)][n % 5](&mut m);
                    }
                    match n % 5 {
                        _ if f == Fuel::Rocket => {}
                        0 => m.trip(Trip::Manual),
                        1 => { m.cooling_set = 0.0; m.relief_ok = false }
                        2 => { m.auto = false; m.extra += 0.02 * r.next() as f64 }
                        3 => { m.feed_on = false; m.injection_ok = false }
                        _ => { m.auto = false; m.cooling_set = 0.0; m.feed_on = false; m.relief_ok = false }
                    }
                    for _ in 0..60 { m.run(20.0); sane(&m, &format!("{f:?} {n}")) }
                }
                assert!(ran > 3, "{f:?}: za malo dzialajacych projektow");
            });
        }
    });
}

/// Zimny rozruch ma sie udac automatowi takze w przerobionej elektrowni.
#[test]
fn rozruch_przerobionych_elektrowni() {
    let good = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|t| {
        for f in Fuel::ALL {
            for seed in 0..3u64 {
                let good = &good;
                t.spawn(move || {
                    let mut r = Rng((f as u64 + 5) * 7919 + seed * 104_729);
                    let mut p = Plan::preset(f);
                    if seed > 0 {
                        for i in p.items.iter_mut().filter(|i| !i.kind.fitting()) {
                            for a in 0..2 { i.size[a] = (i.size[a] * (0.85 + 0.3 * r.next()) / 10.0).round().max(2.0) * 10.0 }
                        }
                        if f == Fuel::Rocket { tidy(&mut p) }
                    }
                    let c = p.check();
                    // Mniejsza chlodnia albo skraplacz moga zostawic pompe nad woda, o czym projekt ostrzega.
                    if seed > 0 && c.notes.iter().any(|n| n.1.contains("zassie powietrze")) { return }
                    let Some(mut m) = c.plant() else { return };
                    // Za duzy rdzen przy malej turbinie nie pracuje takze bez rozruchu: to wina projektu.
                    let mut hot = m.clone();
                    hot.run(900.0);
                    if hot.scram.is_some() || hot.power() < 0.95 * hot.spec.rated {
                        assert!(seed > 0, "{f:?}: gotowiec nie pracuje");
                        return;
                    }
                    good.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    m.cool_down();
                    if m.spec.engine.is_some() {
                        // Silnik rusza w minuty: najpierw wodor chlodzi rury, potem pompa i bebny.
                        m.open_tank(true);
                        m.run(20.0);
                        m.spin_up(true);
                        for _ in 0..30 { m.run(10.0); sane(&m, "rozruch silnika") }
                        assert!(m.scram.is_none() && !m.starting && m.rocket.cracks < 0.01 && m.power() > 0.95 * m.spec.rated, "{f:?} {seed}: {} MW, {:?}", m.power(), m.events);
                        return;
                    }
                    let mut top = 0.0f64;
                    for _ in 0..8 * 60 {
                        m.run(60.0);
                        sane(&m, "rozruch");
                        if m.starting && m.vessel.s.p < 0.9 * m.spec.pressure { top = top.max(m.warming) }
                        if m.starting && m.vessel.s.p > 0.97 * m.spec.pressure { m.roll() }
                        if m.in_step() { m.sync() }
                    }
                    assert!(m.scram.is_none(), "{f:?} {seed}: {:?}", m.events);
                    assert!(m.power() > 0.95 * m.spec.rated, "{f:?} {seed}: {} MW, {:?}", m.power(), m.events);
                    assert!(m.spec.open || top < 75.0, "{f:?} {seed}: grzanie {top} C/h");
                });
            }
        }
    });
    let good = good.into_inner();
    assert!(good >= 18, "tylko {good} projektow z 27");
    println!("{good} projektow z 27");
}

/// Wylaczony gotowiec sam oddaje cieplo powylaczeniowe: przez osiem godzin nic nie peka.
#[test]
fn gotowce_spokojnie_stygna() {
    std::thread::scope(|t| {
        for f in Fuel::ALL {
            t.spawn(move || {
                let mut m = Plan::preset(f).check().plant().unwrap();
                m.run(60.0);
                m.trip(Trip::Manual);
                m.run(8.0 * 3600.0);
                sane(&m, "stygniecie");
                assert!(!m.ruptured && m.lid[0] == 0.0 && m.bare() < 0.01 && m.relief < 0.02, "{f:?} {:?}", m.events);
                if m.spec.engine.is_some() { assert!(m.rocket.cracks < 0.01 && m.rocket.slag == 0.0 && m.rocket.peak < 1100.0 && m.rocket.tank > 0.0, "{f:?} {:?}", m.events) }
            });
        }
    });
}

/// Przycisk w RBMK ma byc grozny nie tylko w jednej wybranej sekundzie.
#[test]
fn czarnobyl_nie_zalezy_od_sekundy() {
    let mut seen = vec![];
    for wait in [2.0, 5.0, 8.0, 12.0, 20.0, 40.0] {
        let mut m = Plan::preset(Fuel::Rbmk).check().plant().unwrap();
        m.auto = false;
        m.hold(0.0625, 0.0, 900.0);
        m.recirc_on = false;
        m.run(wait);
        let before = m.shattered;
        m.trip(Trip::Manual);
        m.run(20.0);
        seen.push((wait, before, m.shattered, m.peak.round()));
    }
    println!("{seen:?}");
    assert!(seen.iter().filter(|s| s.0 >= 5.0).all(|s| s.2), "{seen:?}");
}
