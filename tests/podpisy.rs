//! Podpisy na rysunku: na zadnym ekranie nie nachodza na siebie i zaden nie znika.
use elektrownia::app::{App, Input};
use elektrownia::plan::{Fuel, Kind, Plan};

fn part(a: [f32; 4], b: [f32; 4]) -> f32 {
    let side = |n: usize| (a[n + 2].min(b[n + 2]) - a[n].max(b[n])).max(0.0);
    side(0) * side(1) / ((a[2] - a[0]) * (a[3] - a[1]))
}

#[test]
fn podpisy_nie_nachodza_na_siebie() {
    let idle = Input { mouse: [-1.0e6; 2], ..Default::default() };
    for english in [false, true] {
        elektrownia::tr::set_english(english);
        for f in Fuel::ALL {
            for (w, h, dpi) in [(1080.0, 2340.0, 3.0), (2340.0, 1080.0, 3.0), (1290.0, 2796.0, 3.0), (720.0, 1600.0, 2.0), (1600.0, 720.0, 2.0), (1334.0, 750.0, 2.0), (750.0, 1334.0, 2.0), (2560.0, 1440.0, 1.0)] {
                for (run, real, whole) in [(false, false, false), (true, false, false), (true, true, false), (true, false, true)] {
                    let mut a = App::new();
                    a.dpi = dpi;
                    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-podpisy");
                    a.open(Plan::preset(f));
                    a.real = real;
                    if run { a.start() }
                    (a.whole, a.fit) = (whole, true);
                    for _ in 0..3 { a.frame(&idle, w, h, 1.0 / 60.0); }
                    let (names, what) = (a.paint().names.clone(), format!("{f:?} {w}x{h} praca {run} realistyczny {real} caly {whole} angielski {english}"));
                    for (n, p) in names.iter().enumerate() {
                        for q in &names[n + 1..] { assert!(part(p.0, q.0) == 0.0, "{what}: {} i {}", p.1, q.1) }
                    }
                    if whole && f == Fuel::Sub { continue }
                    // Zaden podpis nie znikl.
                    let all = a.plan.items.iter().filter(|i| !i.kind.inline() && !matches!(i.kind, Kind::Core | Kind::Lid | Kind::Vessel | Kind::Wall)).count();
                    assert_eq!(names.len(), all + if f == Fuel::Sub { 3 } else { 0 }, "{what}: {names:?}");
                }
            }
        }
    }
    elektrownia::tr::set_english(false);
}

/// Na okrecie nad turbina biegnie rura parowa, a nad nia poszycie.
#[test]
fn podpisy_na_okrecie_nie_leza_na_rurach() {
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-podpisy-okret");
    a.open(Plan::preset(Fuel::Sub));
    a.start();
    let (w, h) = (2560.0, 1440.0);
    for _ in 0..3 { a.frame(&Input { mouse: [-1.0e6; 2], ..Default::default() }, w, h, 1.0 / 60.0); }
    let names = a.paint().names.clone();
    for (name, kind) in [("Turbina", Kind::Turbine), ("Wytwornica pary", Kind::Boiler)] {
        let own = names.iter().find(|n| n.1 == name).unwrap().0;
        for p in &a.plan.pipes {
            for s in a.plan.path(p).windows(2) {
                let (q, r) = (a.screen([s[0][0].min(s[1][0]) - 7.0, s[0][1].min(s[1][1]) - 7.0], w, h), a.screen([s[0][0].max(s[1][0]) + 7.0, s[0][1].max(s[1][1]) + 7.0], w, h));
                assert!(part(own, [q[0], q[1], r[0], r[1]]) < 0.03, "{name} lezy na rurze {}", p.id);
            }
        }
        let b = a.plan.first(kind).unwrap().bounds();
        assert!(own[1] > a.screen([0.0, a.plan.hull.unwrap()[1]], w, h)[1] && own[1] < a.screen([0.0, b[3]], w, h)[1] + 40.0, "{name} odszedl od elementu");
    }
}
