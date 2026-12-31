//! Dyzur od karty na ekranie startowym do oceny, klikany mysza.
use elektrownia::app::{App, Input};
use elektrownia::shift::{Place, DAY};

fn click(a: &mut App, at: [f32; 2]) {
    a.frame(&Input { mouse: at, pressed: true, left: true, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0);
    a.frame(&Input { mouse: at, released: true, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0);
}

#[test]
fn dyzur_od_karty_do_oceny() {
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-dyzur");
    let _ = std::fs::remove_dir_all(&a.folder);
    let idle = Input { mouse: [-1.0e6; 2], ..Default::default() };
    a.frame(&idle, 1600.0, 900.0, 1.0 / 60.0);
    // Dyzur jest dziesiata karta, w kazdym rozdziale w tym samym miejscu.
    // Nad zleceniami stoi jeszcze karta nowego gracza.
    let low = 490.0 + 136.0 * a.scale;
    click(&mut a, [1331.0, low]);
    let r = a.run.as_ref().expect("karta uruchamia elektrownie");
    assert!(r.shift.is_some() && !a.menu);

    // Pierwszy przycisk ekipy w lewym panelu.
    click(&mut a, [94.0, 590.0]);
    assert_eq!(a.run.as_ref().unwrap().shift.as_ref().unwrap().team.expect("ekipa").0, Place::Gauge);

    // Ostatnia sekunda doby.
    a.run.as_mut().unwrap().plant.time = DAY - 0.05;
    for _ in 0..3 { a.frame(&idle, 1600.0, 900.0, 1.0 / 60.0); }
    let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
    assert!(d.done && d.wrong == 1, "ekipa pojechala, zanim cos sie zepsulo");
    let score = d.score();
    assert_eq!(std::fs::read_to_string(a.folder.join("dyzur.txt")).unwrap(), score.to_string());

    // Po ocenie czas stoi, a spacja go nie rusza.
    let was = a.run.as_ref().unwrap().plant.time;
    for _ in 0..5 { a.frame(&idle, 1600.0, 900.0, 1.0 / 60.0); }
    assert_eq!(a.run.as_ref().unwrap().plant.time, was);

    // Nowy dyzur zaczyna sie od nowa.
    click(&mut a, [884.0, 379.0]);
    let r = a.run.as_ref().unwrap();
    assert!(!r.shift.as_ref().unwrap().done && r.plant.time < 60.0);
    std::fs::remove_dir_all(&a.folder).unwrap();
}

/// Na telefonie ocena bywa dluzsza niz ekran, ale jej przyciski widac zawsze.
#[test]
fn ocena_na_telefonie_ma_przyciski() {
    for (w, h, dpi) in [(2532.0, 1170.0, 3.0), (1600.0, 720.0, 2.0), (1334.0, 750.0, 2.0), (750.0, 1334.0, 2.0)] {
        let mut a = App::new();
        a.dpi = dpi;
        a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-ocena-{w}"));
        let frame = |a: &mut App, i: Input| { a.frame(&Input { touch: true, ..i }, w, h, 1.0 / 60.0); };
        a.duty(3);
        frame(&mut a, Input { mouse: [-1.0e6; 2], ..Default::default() });
        a.run.as_mut().unwrap().plant.time = DAY - 0.05;
        for _ in 0..3 { frame(&mut a, Input { mouse: [-1.0e6; 2], ..Default::default() }) }
        assert!(a.run.as_ref().unwrap().shift.as_ref().unwrap().done);
        // Przycisk po prawej, nad dolnym paskiem.
        let at = [w / 2.0 + 100.0 * a.scale, h - (72.0 + 33.0) * a.scale];
        frame(&mut a, Input { mouse: at, pressed: true, left: true, ..Default::default() });
        frame(&mut a, Input { mouse: at, released: true, tap: true, ..Default::default() });
        assert!(!a.run.as_ref().unwrap().shift.as_ref().unwrap().done, "{w}x{h}: nowy dyzur sie nie zaczal");
        let _ = std::fs::remove_dir_all(&a.folder);
    }
}

/// Na telefonie suwak mocy i ekipa sa od razu na ekranie, a rysunek konczy sie nad paskiem dyzuru.
#[test]
fn na_telefonie_moc_i_ekipa_sa_pod_reka() {
    for (w, h, dpi) in [(1080.0, 2340.0, 3.0), (2340.0, 1080.0, 3.0), (720.0, 1600.0, 2.0), (1334.0, 750.0, 2.0)] {
        for twins in [false, true] {
            let what = format!("{w}x{h} {twins}");
            let mut a = App::new();
            a.dpi = dpi;
            a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-telefon-{w}-{twins}"));
            let _ = std::fs::remove_dir_all(&a.folder);
            let step = |a: &mut App, i: Input| { a.frame(&Input { touch: true, ..i }, w, h, 1.0 / 60.0); };
            let idle = |a: &mut App| for _ in 0..3 { step(a, Input { mouse: [-1.0e6; 2], ..Default::default() }) };
            idle(&mut a);
            if twins { a.take(elektrownia::order::METRO); a.order_duty(5) } else { a.duty(3) }
            idle(&mut a);
            let s = a.scale;
            let up = h > w;
            // Pasek dyzuru konczy sie tuz nad dolnymi przyciskami.
            let top = h - (82.0 + if up { 208.0 } else { 92.0 }) * s;
            for i in &a.plan.items { assert!(a.screen([i.at[0], i.at[1] + i.size[1]], w, h)[1] < top + 1.0, "{what}: {:?} pod paskiem", i.kind) }

            let y = top + if up { 188.0 } else { 62.0 } * s;
            let (x0, x1) = (if up { 28.0 } else { 10.0 + 0.52 * (w / s - 20.0) } * s, w - (if up { 24.0 } else { 24.0 } + 168.0) * s);
            let to = x0 + 0.6 * (x1 - x0);
            step(&mut a, Input { mouse: [x1 - 10.0 * s, y], pressed: true, left: true, ..Default::default() });
            step(&mut a, Input { mouse: [to, y], left: true, ..Default::default() });
            step(&mut a, Input { mouse: [to, y], released: true, ..Default::default() });
            let now = a.run.as_ref().unwrap().plant.target;
            assert!((now - 0.6).abs() < 0.03, "{what}: {now}");

            // Przycisk ekipy otwiera szuflade tak przewinieta, ze widac cala liste miejsc.
            let tap = |a: &mut App, at: [f32; 2]| {
                step(a, Input { mouse: at, pressed: true, left: true, ..Default::default() });
                step(a, Input { mouse: at, released: true, tap: true, ..Default::default() });
            };
            tap(&mut a, [w - 90.0 * s, top + if up { 172.0 } else { 46.0 } * s]);
            idle(&mut a);
            let from = (if up { 124.0 } else { 72.0 } + if !twins { 0.0 } else if up { 60.0 } else { 42.0 }) * s;
            let mut all: Vec<[f32; 4]> = a.paint().shapes.iter().filter(|q| q.geo[0] == 0.0).map(|q| q.ab)
                .filter(|r| (r[0] - 14.0 * s).abs() < 1.0 && (r[2] - 286.0 * s).abs() < 1.0 && (r[3] - r[1] - 42.0 * s).abs() < 1.0 && r[1] >= from && r[3] <= h - 72.0 * s).collect();
            all.sort_by(|a, b| a[1].total_cmp(&b[1]));
            all.dedup_by(|a, b| (a[1] - b[1]).abs() < 1.0);
            let list = a.run.as_ref().unwrap().shift.as_ref().unwrap().list.clone();
            assert_eq!(all.len(), list.len(), "{what}: {all:?}");
            tap(&mut a, [150.0 * s, (all[1][1] + all[1][3]) / 2.0]);
            let r = a.run.as_ref().unwrap();
            assert!(r.plant.scram.is_none() && r.shift.as_ref().unwrap().team.is_some_and(|t| t.0 == list[1]), "{what}");
            let _ = std::fs::remove_dir_all(&a.folder);
        }
    }
}

/// Trudna nagla awaria: tablica z czterema miejscami stoi pod rysunkiem, a klikniecie wysyla ekipe, na komputerze i na telefonie.
#[test]
fn tablica_naglej_awarii() {
    use elektrownia::{order::CITY, shift::{Mishap, Turn}};
    for (w, h, dpi) in [(1600.0, 900.0, 1.0), (1080.0, 2340.0, 3.0), (2340.0, 1080.0, 3.0), (720.0, 1600.0, 2.0), (1334.0, 750.0, 2.0)] {
        let (what, touch) = (format!("{w}x{h}"), dpi > 1.0);
        let mut a = App::new();
        a.dpi = dpi;
        a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-tablica-{w}"));
        let _ = std::fs::remove_dir_all(&a.folder);
        let step = |a: &mut App, i: Input| { a.frame(&Input { touch, ..i }, w, h, 1.0 / 60.0); };
        let idle = |a: &mut App| for _ in 0..3 { step(a, Input { mouse: [-1.0e6; 2], ..Default::default() }) };
        let tap = |a: &mut App, at: [f32; 2]| {
            step(a, Input { mouse: at, pressed: true, left: true, ..Default::default() });
            step(a, Input { mouse: at, released: true, tap: touch, ..Default::default() });
        };
        idle(&mut a);
        a.take(CITY);
        a.order_duty(5);
        let r = a.run.as_mut().unwrap();
        let d = r.shift.take().unwrap();
        r.shift = Some(d.struck(Mishap::Rupture, 1.0).twice([0.5; 2], false));
        r.speed = 60.0;
        for _ in 0..4 { idle(&mut a) }
        assert!(a.run.as_ref().unwrap().speed == 1.0 && a.message.is_some(), "{what}");
        // Cztery pola jednakowej wielkosci w pasku pod rysunkiem.
        let s = a.scale;
        let (x0, y0, x1) = if !touch { (324.0 * s, h - 270.0 * s, w - 394.0 * s) } else { (10.0 * s, h - (82.0 + if h > w { 264.0 } else { 104.0 }) * s, w - 10.0 * s) };
        let places = a.run.as_ref().unwrap().shift.as_ref().unwrap().places();
        let wide = if h > w { x1 - x0 - 12.0 * s } else { (x1 - x0 - if touch { 132.0 } else { 212.0 } * s) / 2.0 - 9.0 * s };
        let mut all: Vec<[f32; 4]> = a.paint().shapes.iter().filter(|q| q.geo[0] == 0.0).map(|q| q.ab)
            .filter(|r| r[0] > x0 && r[2] < x1 && r[1] > y0 && r[3] < h - 82.0 * s && (r[2] - r[0] - wide).abs() < 1.0).collect();
        all.sort_by(|a, b| (a[1], a[0]).partial_cmp(&(b[1], b[0])).unwrap());
        all.dedup_by(|a, b| (a[0] - b[0]).abs() < 1.0 && (a[1] - b[1]).abs() < 1.0);
        assert!(all.len() == 4 && all.iter().all(|r| r[3] - r[1] > 38.0 * s), "{what}: {all:?}");
        for n in [1, 3] {
            tap(&mut a, [(all[n][0] + all[n][2]) / 2.0, (all[n][1] + all[n][3]) / 2.0]);
            assert_eq!(a.run.as_ref().unwrap().shift.as_ref().unwrap().team.expect("ekipa jedzie").0, places[n], "{what}");
        }
        // Zawory i wozy: na telefonie prowadzi do nich przycisk na pasku.
        if touch {
            tap(&mut a, if h > w { [w - 90.0 * s, y0 + 26.0 * s] } else { [x1 - 60.0 * s, y0 + 70.0 * s] });
            idle(&mut a);
            let y = a.paint().shapes.iter().filter(|q| q.geo[0] == 0.0).map(|q| q.ab).filter(|r| (r[0] - 14.0 * s).abs() < 1.0 && (r[2] - 286.0 * s).abs() < 1.0 && (r[3] - r[1] - 42.0 * s).abs() < 1.0 && r[1] >= if h > w { 124.0 } else { 72.0 } * s && r[3] < h - 72.0 * s).map(|r| r[1]).fold(f32::MAX, f32::min);
            tap(&mut a, [150.0 * s, y + 21.0 * s]);
            assert!(a.run.as_ref().unwrap().plant.blow, "{what}: zawory w szufladzie");
        }
        // Zwrot w akcji zwalnia czas i mowi, co sie stalo.
        let r = a.run.as_mut().unwrap();
        r.speed = 60.0;
        r.shift.as_mut().unwrap().crisis.as_mut().unwrap().news = Some(Turn::Empty(Place::Feed));
        idle(&mut a);
        assert!(a.run.as_ref().unwrap().speed == 1.0 && a.message.as_ref().unwrap().0.starts_with("Pompa zasilająca: sprawne"), "{what}: {:?}", a.message);
        a.run.as_mut().unwrap().plant.time = 2.0 + elektrownia::shift::CRISIS;
        idle(&mut a);
        let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
        assert!(d.done && !d.board() && !d.debrief().is_empty(), "{what}");
        let _ = std::fs::remove_dir_all(&a.folder);
    }
}

/// HTR: gra mowi, ze ubywa helu i ze po naprawie dmuchawy moc wroci powoli.
#[test]
fn podpowiedzi_w_htr() {
    use elektrownia::{plant::Circle, shift::News};
    for (w, h, dpi) in [(1600.0, 900.0, 1.0), (1080.0, 2340.0, 3.0)] {
        let mut a = App::new();
        a.dpi = dpi;
        a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-htr-{w}"));
        let _ = std::fs::remove_dir_all(&a.folder);
        let idle = |a: &mut App| for _ in 0..3 { a.frame(&Input { mouse: [-1.0e6; 2], touch: dpi > 1.0, ..Default::default() }, w, h, 1.0 / 60.0); };
        idle(&mut a);
        a.take(elektrownia::order::ISLE);
        a.order_duty(5);
        // Przy dwoch blokach gra mowi, w ktorym ubywa helu.
        let r = a.run.as_mut().unwrap();
        r.speed = 60.0;
        let d = r.shift.as_mut().unwrap();
        d.thin = Some(45.0);
        let sick = d.pair.as_ref().unwrap().sick + 1;
        idle(&mut a);
        let text = a.message.clone().unwrap().0;
        assert!(a.run.as_ref().unwrap().speed == 1.0 && text.starts_with(&format!("Blok {sick}: mało helu")), "{text}");
        // Reszta dotyczy elektrowni z jednym blokiem.
        a.twin = None;
        let r = a.run.as_mut().unwrap();
        r.speed = 60.0;
        r.shift.as_mut().unwrap().pair = None;
        r.shift.as_mut().unwrap().thin = Some(45.0);
        idle(&mut a);
        let text = a.message.clone().unwrap().0;
        assert!(a.run.as_ref().unwrap().speed == 1.0 && text.contains("poniżej 55 bar") && text.contains("za 45 min"), "{text}");
        let r = a.run.as_mut().unwrap();
        let d = r.shift.take().unwrap();
        r.shift = Some(d.stalled(Circle::Recirc, 0.0, r.plant.time));
        idle(&mut a);
        assert!(a.message.as_ref().unwrap().0.contains("Zepsuła się"));
        a.run.as_mut().unwrap().shift.as_mut().unwrap().stall.as_mut().unwrap().news = Some(News::Mended);
        idle(&mut a);
        let text = a.message.clone().unwrap().0;
        assert!(text.contains("po 10% na 10 minut"), "{text}");
        let _ = std::fs::remove_dir_all(&a.folder);
    }
}

/// W 24 kolejnych dobach stolicy (2000 MW) psuja sie tez nowe czesci, a w miescie 1350 MW, ktore ich nie ma, nigdy.
#[test]
fn nowe_czesci_psuja_sie_tylko_tam_gdzie_sa() {
    let hits = |n: usize, plan: Option<elektrownia::plan::Plan>| {
        let mut a = App::new();
        a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-losy-{n}"));
        let _ = std::fs::remove_dir_all(&a.folder);
        a.take(n);
        if let Some(p) = plan { (a.check, a.plan) = (p.check(), p) }
        let drawn = (1..=24).filter(|&seed| {
            a.order_duty(seed);
            let r = a.run.as_ref().expect("elektrownia pracuje");
            let (d, own) = (r.shift.as_ref().unwrap(), Place::added(&r.plant.spec).collect::<Vec<_>>());
            d.soggy() && own.contains(&d.fault) || d.also.is_some_and(|o| own.contains(&o.0)) || d.list.iter().any(|p| matches!(p, Place::Coil | Place::Dryer)) != !own.is_empty()
        }).count();
        let _ = std::fs::remove_dir_all(&a.folder);
        drawn
    };
    let (large, city) = (hits(elektrownia::order::CAPITAL, Some(elektrownia::order::large())), hits(elektrownia::order::CITY, None));
    println!("nowe czesci: 2000 MW {large} z 24, 1350 MW {city} z 24");
    assert!(large >= 5 && city == 0, "{large} {city}");
}

/// Burza: na kazdym ekranie da sie wlaczyc prace na wlasne potrzeby, zrobic jedna probe, a potem przylaczyc dzielnice i podniesc moc.
#[test]
fn tablica_burzy() {
    use elektrownia::{plant::Wires, storm::Phase};
    for (w, h, dpi) in [(1600.0, 900.0, 1.0), (1280.0, 720.0, 1.0), (1075.0, 1840.0, 2.8), (1840.0, 1075.0, 2.8), (720.0, 1600.0, 2.0), (1334.0, 750.0, 2.0)] {
        let (what, touch) = (format!("{w}x{h}"), dpi > 1.0);
        let mut a = App::new();
        a.dpi = dpi;
        let step = |a: &mut App, i: Input| { a.frame(&Input { touch, ..i }, w, h, 1.0 / 60.0); };
        let idle = |a: &mut App| for _ in 0..3 { step(a, Input { mouse: [-1.0e6; 2], ..Default::default() }) };
        let tap = |a: &mut App, at: [f32; 2]| {
            step(a, Input { mouse: at, pressed: true, left: true, ..Default::default() });
            step(a, Input { mouse: at, released: true, tap: touch, ..Default::default() });
        };
        a.duty(3);
        a.menu = false;
        let r = a.run.as_mut().unwrap();
        r.shift = Some(r.shift.take().unwrap().blown([0.0, 0.0, 0.0, 0.5], true));
        r.plant.time = r.shift.as_ref().unwrap().storm.as_ref().unwrap().told;
        r.speed = 60.0;
        idle(&mut a);
        assert!(a.run.as_ref().unwrap().speed == 1.0 && a.message.as_ref().unwrap().0.starts_with("Idzie burza"), "{what}: {:?}", a.message);
        // Trzy pola tablicy, od lewej albo od gory.
        let s = a.scale;
        let tall = if h > w { 318.0 } else { 104.0 };
        let (x0, y0) = if touch { (10.0 * s, h - (82.0 + tall) * s) } else { (324.0 * s, h - 270.0 * s) };
        let cells = |a: &mut App| {
            let mut all: Vec<[f32; 4]> = a.paint().shapes.iter().filter(|q| q.geo[0] == 0.0).map(|q| q.ab).filter(|r| (r[0] - x0 - 6.0 * s).abs() < 1.0 && r[1] > y0 + 20.0 * s && r[3] < y0 + if h > w { 255.0 } else { 142.0 } * s).collect();
            if h < w {
                let first = all[0];
                all = (0..3).map(|n| { let d = n as f32 * (first[2] - first[0] + 6.0 * s); [first[0] + d, first[1], first[2] + d, first[3]] }).collect();
            }
            all.sort_by(|a, b| (a[1], a[0]).partial_cmp(&(b[1], b[0])).unwrap());
            all.dedup_by(|a, b| (a[0] - b[0]).abs() < 1.0 && (a[1] - b[1]).abs() < 1.0);
            assert!(all.len() == 3 && all.iter().all(|r| r[3] - r[1] > 38.0 * s), "{what}: {all:?}");
            all.iter().map(|r| [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0]).collect::<Vec<_>>()
        };
        let at = cells(&mut a);
        tap(&mut a, at[0]);
        tap(&mut a, at[1]);
        let r = a.run.as_ref().unwrap();
        assert!(r.plant.house && r.shift.as_ref().unwrap().team.unwrap().0 == Place::Stopper, "{what}");
        // Ekipa rozruszala zawory, a siec znika.
        let r = a.run.as_mut().unwrap();
        let q = r.shift.as_mut().unwrap().storm.as_mut().unwrap();
        (q.seen[0], q.at) = (true, r.plant.time);
        idle(&mut a);
        let r = a.run.as_ref().unwrap();
        assert!(r.plant.alone.is_some() && r.shift.as_ref().unwrap().storm.as_ref().unwrap().phase == Phase::Dark, "{what}");
        let gloom = r.shift.as_ref().unwrap().gloom(&r.plant);
        assert_eq!(gloom, 1.0);
        for _ in 0..12 { let r = a.run.as_mut().unwrap(); r.speed = 10.0; r.step(1.0, &a.plan); idle(&mut a) }
        // Przed naprawa linii klikniecie nic nie daje, a potem przylacza dzielnice.
        let at = cells(&mut a);
        tap(&mut a, at[2]);
        assert!(a.run.as_ref().unwrap().plant.streets.is_empty(), "{what}");
        a.run.as_mut().unwrap().plant.wires = Wires::Dead;
        tap(&mut a, at[2]);
        let r = a.run.as_ref().unwrap();
        assert!(r.plant.streets.len() == 1 && r.shift.as_ref().unwrap().gloom(&r.plant) < 0.9, "{what}");
        // Na telefonie suwak mocy stoi na tym samym pasku.
        if touch {
            let y = y0 + if h > w { 296.0 } else { 62.0 } * s;
            let x = if h > w { x0 + 60.0 * s } else { x0 + 0.64 * (w - 20.0 * s) + 20.0 * s };
            let was = a.run.as_ref().unwrap().plant.target;
            tap(&mut a, [x, y]);
            assert!(a.run.as_ref().unwrap().plant.target < was - 0.1, "{what}: {was} {}", a.run.as_ref().unwrap().plant.target);
        }
    }
}

/// Miasto w burzy: na kazdym ekranie widac je od zapowiedzi do konca, swieci w nim tyle dzielnic, ile ma prad w modelu,
/// a nie nachodzi na elektrownie, pola tablicy, przyciski, komunikat ani alarmy.
#[test]
fn miasto_w_burzy() {
    use elektrownia::{plan::{Fuel, Plan}, plant::Wires, storm::Phase};
    let screens = [(1600.0, 900.0, 1.0), (1280.0, 720.0, 1.0), (720.0, 1560.0, 2.0), (1560.0, 720.0, 2.0), (720.0, 1280.0, 2.0), (1280.0, 720.0, 2.0)];
    std::thread::scope(|all| for (w, h, dpi) in screens { for fuel in [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk] { all.spawn(move || {
        let touch = dpi > 1.0;
        let mut a = App::new();
        a.dpi = dpi;
        a.open(Plan::ready(fuel));
        a.menu = false;
        a.start();
        let r = a.run.as_mut().unwrap();
        r.shift = Some(elektrownia::shift::Shift::new(3, r.plant.electric).blown([0.0, 0.0, 0.0, 0.5], true));
        r.speed = 0.0;
        let what = format!("{w}x{h} {fuel:?}");
        let idle = |a: &mut App, n: usize| for _ in 0..n { a.frame(&Input { touch, mouse: [-1.0e6; 2], ..Default::default() }, w, h, 1.0 / 60.0); };
        let meet = |a: [f32; 4], b: [f32; 4]| a[0] < b[0] + b[2] - 1.0 && b[0] < a[0] + a[2] - 1.0 && a[1] < b[1] + b[3] - 1.0 && b[1] < a[1] + a[3] - 1.0;
        idle(&mut a, 90);
        assert!(a.town.is_none(), "{what}: miasto przed burza");
        // Ile dzielnic swieci na rysunku: zolte okna w kolejnych szostych czesciach miasta, liczac od slupa.
        let look = |a: &mut App, when: &str| {
            for (n, talk) in [true, false].into_iter().enumerate() {
                if !talk { a.message = None }
                idle(a, if n == 0 { 2 } else { 90 });
                let (r, s) = (a.town.unwrap_or_else(|| panic!("{what} {when}: nie ma miasta")), a.scale);
                assert!(r[0] >= 0.0 && r[1] >= 72.0 * s && r[0] + r[2] <= w && r[1] + r[3] <= h && r[2] > 200.0 * s && r[3] > 50.0 * s, "{what} {when}: {r:?}");
                for b in [a.bubble, a.siren].into_iter().flatten() { assert!(!meet(r, b), "{what} {when}: miasto {r:?} pod {b:?}") }
                for i in &a.plan.items {
                    let b = i.bounds();
                    let (p, q) = (a.screen([b[0], b[1]], w, h), a.screen([b[2], b[3]], w, h));
                    assert!(!meet(r, [p[0], p[1], q[0] - p[0], q[1] - p[1]]), "{what} {when}: miasto na {:?}", i.kind);
                }
                // Przyciski i pola tablicy maja ramke; miasto ma najwyzej wlasna, a budynki sa mniejsze od przyciskow.
                for b in a.paint().shapes.iter().filter(|q| q.geo[0] == 0.0 && q.geo[2] > 0.0).map(|q| [q.ab[0], q.ab[1], q.ab[2] - q.ab[0], q.ab[3] - q.ab[1]]).filter(|b| b[2] > 90.0 * s && b[3] > 30.0 * s) {
                    if (b[0] - r[0]).abs() < 1.0 && (b[1] - r[1]).abs() < 1.0 { continue }
                    // Na stojacym telefonie miasto jest naglowkiem tablicy.
                    assert!(!meet(r, b), "{what} {when}: {b:?} na miescie {r:?}");
                }
            }
            let r = a.town.unwrap();
            let lamps: Vec<[f32; 4]> = a.paint().shapes.iter().filter(|q| q.geo[0] == 0.0 && q.geo[2] == 0.0 && q.col[0] > 0.4 && q.col[0] > 1.4 * q.col[2] && q.col[1] > 0.4 * q.col[0]).map(|q| q.ab).filter(|b| b[0] > r[0] && b[2] < r[0] + r[2] && b[1] > r[1] && b[3] < r[1] + r[3]).collect();
            let s = a.scale;
            let side = if a.run.as_ref().unwrap().shift.as_ref().unwrap().storm.as_ref().unwrap().phase == Phase::Lost { 0.0 } else { 14.0 * s };
            let (x, slot) = (r[0] + side + 34.0 * s, (r[2] - 2.0 * side - 34.0 * s) / 6.0);
            let lit: Vec<bool> = (0..6).map(|n| lamps.iter().any(|b| (x + n as f32 * slot..x + (n + 1) as f32 * slot).contains(&((b[0] + b[2]) / 2.0)))).collect();
            let run = a.run.as_ref().unwrap();
            let want = run.shift.as_ref().unwrap().awake(&run.plant);
            assert_eq!(lit, (0..6).map(|n| n < want).collect::<Vec<_>>(), "{what} {when}");
            want
        };
        let r = a.run.as_mut().unwrap();
        r.plant.house = true;
        let q = r.shift.as_mut().unwrap().storm.as_mut().unwrap();
        (q.phase, q.seen) = (Phase::Told, [true; 2]);
        assert_eq!(look(&mut a, "przed burza"), 6);
        let r = a.run.as_mut().unwrap();
        r.plant.sever(Wires::Down);
        r.shift.as_mut().unwrap().storm.as_mut().unwrap().phase = Phase::Dark;
        assert_eq!(look(&mut a, "zerwane linie"), 0);
        a.run.as_mut().unwrap().plant.wires = Wires::Dead;
        for n in 1..=6 {
            let p = &mut a.run.as_mut().unwrap().plant;
            p.streets.push(p.time);
            assert_eq!(look(&mut a, &format!("dzielnica {n}")), n);
        }
        // Blok gasnie, a miasto razem z nim.
        let r = a.run.as_mut().unwrap();
        r.plant.streets.clear();
        r.plant.alone = None;
        r.plant.blackout();
        let now = r.plant.time;
        let q = r.shift.as_mut().unwrap().storm.as_mut().unwrap();
        (q.phase, q.end, q.tried) = (Phase::Lost, Some(now), true);
        for _ in 0..200 { r.plant.step() }
        assert_eq!(look(&mut a, "blok zgasl"), 0);
        assert!(a.siren.is_some(), "{what}: bez alarmow");
        a.run.as_mut().unwrap().shift.as_mut().unwrap().storm.as_mut().unwrap().phase = Phase::Woken;
        idle(&mut a, 2);
        assert!(a.town.is_none(), "{what}: miasto po burzy");
    }); } });
}

/// Przelacznik "Pręty / Przepływ" jest tylko na dyzurze, ktory na to pozwala, i tylko w BWR.
#[test]
fn przelacznik_przeplywu() {
    for (w, h, dpi) in [(1600.0, 900.0, 1.0), (1280.0, 720.0, 1.0), (1075.0, 1840.0, 2.8), (1840.0, 1075.0, 2.8)] {
        let touch = dpi > 1.0;
        let mut a = App::new();
        a.dpi = dpi;
        let step = |a: &mut App, i: Input| { a.frame(&Input { touch, ..i }, w, h, 1.0 / 60.0); };
        a.duty(3);
        a.menu = false;
        a.run.as_mut().unwrap().speed = 0.0;
        let tap = |a: &mut App, at: [f32; 2]| {
            step(a, Input { mouse: at, pressed: true, left: true, ..Default::default() });
            step(a, Input { mouse: at, released: true, tap: touch, ..Default::default() });
        };
        let find = |a: &mut App| {
            for _ in 0..3 { step(a, Input { mouse: [-1.0e6; 2], ..Default::default() }) }
            let s = a.scale;
            // Na komputerze drugi z dwoch guzikow pod suwakiem, a na telefonie drugie z dwoch pol nad suwakiem na pasku.
            let (tall, wide, low) = if touch { (36.0 * s, 90.0 * s..150.0 * s, h) } else { (40.0 * s, 90.0 * s..140.0 * s, h - 76.0 * s) };
            let all: Vec<[f32; 4]> = a.paint().shapes.iter().filter(|q| q.geo[0] == 0.0).map(|q| q.ab).filter(|r| (r[3] - r[1] - tall).abs() < 1.0 && (wide.start - 1.0..wide.end).contains(&(r[2] - r[0])) && r[3] < low).filter(|r| touch || r[2] < 290.0 * s).collect();
            all.iter().map(|r| [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0]).max_by(|a, b| a[0].total_cmp(&b[0]))
        };
        a.run.as_mut().unwrap().shift.as_mut().unwrap().loose = false;
        assert!(find(&mut a).is_none(), "{w}x{h}");
        a.run.as_mut().unwrap().shift.as_mut().unwrap().loose = true;
        let at = find(&mut a).unwrap_or_else(|| panic!("{w}x{h}: nie ma przelacznika"));
        tap(&mut a, at);
        assert!(a.run.as_ref().unwrap().plant.by_flow, "{w}x{h}");
    }
}

/// Blok, ktory zgasl w burzy, nie zalicza zlecenia, a gracz zaczyna jeszcze raz od zapowiedzi, z tym samym zacietym zaworem.
#[test]
fn burze_mozna_powtorzyc() {
    use elektrownia::{order::{CITY, PASS}, plan::Plan, storm::{Phase, Why}};
    for (w, h, dpi) in [(1600.0, 900.0, 1.0), (1075.0, 1840.0, 2.8), (1840.0, 1075.0, 2.8)] {
        let mut a = App::new();
        a.dpi = dpi;
        a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("burza-od-nowa-{w}"));
        let _ = std::fs::remove_dir_all(&a.folder);
        let touch = dpi > 1.0;
        let step = |a: &mut App, i: Input| { a.frame(&Input { touch, ..i }, w, h, 1.0 / 60.0); };
        let idle = |a: &mut App, n: usize| for _ in 0..n { step(a, Input { mouse: [-1.0e6; 2], ..Default::default() }) };
        idle(&mut a, 1);
        a.take(CITY);
        a.plan = Plan::load(include_str!("bwr-1381.json")).unwrap();
        a.check = a.plan.check();
        a.order_duty(5);
        a.menu = false;
        let r = a.run.as_mut().unwrap();
        r.shift = Some(r.shift.take().unwrap().blown([0.0, 0.0, 0.0, 0.5], true));
        let told = r.shift.as_ref().unwrap().storm.as_ref().unwrap().told;
        r.plant.time = told;
        for round in 0..2 {
            idle(&mut a, 2);
            let r = a.run.as_mut().unwrap();
            let q = r.shift.as_mut().unwrap().storm.as_mut().unwrap();
            assert!(q.phase == Phase::Told && q.seen == [false; 2] && r.plant.time < told + 5.0, "{round}");
            // Gracz nic nie robi, a siec znika od razu; zeby turbina zostala cala, zawory sa sprawne.
            (q.seen[0], q.at) = (true, r.plant.time);
            idle(&mut a, 2);
            a.run.as_mut().unwrap().speed = 600.0;
            for _ in 0..200 { a.run.as_mut().unwrap().speed = 600.0; idle(&mut a, 1); if a.run.as_ref().unwrap().shift.as_ref().unwrap().done { break } }
            let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
            assert!(d.done && d.score() < PASS && !a.deals().done(CITY) && d.storm.as_ref().unwrap().why == Some(Why::Plain), "{w}: {} {:?}", d.score(), d.lines());
            assert!(d.lines().iter().any(|l| l.0 == "Miasto ciemne po burzy" && l.1 == "30 min"), "{:?}", d.lines());
            idle(&mut a, 2);
            // Ostatni z trzech przyciskow w rzedzie.
            let s = a.scale;
            let b = a.paint().shapes.iter().filter(|q| q.geo[0] == 0.0 && (q.ab[3] - q.ab[1] - 46.0 * s).abs() < 1.0).map(|q| q.ab).max_by(|a, b| (a[1], a[0]).partial_cmp(&(b[1], b[0])).unwrap()).unwrap();
            let at = [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
            step(&mut a, Input { mouse: at, pressed: true, left: true, ..Default::default() });
            step(&mut a, Input { mouse: at, released: true, tap: touch, ..Default::default() });
        }
        let _ = std::fs::remove_dir_all(&a.folder);
    }
}
