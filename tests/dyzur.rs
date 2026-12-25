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
