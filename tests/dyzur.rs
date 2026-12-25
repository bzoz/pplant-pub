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
    click(&mut a, [1331.0, 421.0]);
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
            let list = a.run.as_ref().unwrap().shift.as_ref().unwrap().list;
            assert_eq!(all.len(), list.len(), "{what}: {all:?}");
            tap(&mut a, [150.0 * s, (all[1][1] + all[1][3]) / 2.0]);
            let r = a.run.as_ref().unwrap();
            assert!(r.plant.scram.is_none() && r.shift.as_ref().unwrap().team.is_some_and(|t| t.0 == list[1]), "{what}");
            let _ = std::fs::remove_dir_all(&a.folder);
        }
    }
}
