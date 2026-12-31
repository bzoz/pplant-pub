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
                    let all = a.plan.items.iter().filter(|i| !i.kind.fitting() && !matches!(i.kind, Kind::Core | Kind::Lid | Kind::Vessel | Kind::Wall)).count();
                    // Zbiornik zrzutowy jest czescia obudowy PWR, a walczak i basen pod blokiem czescia reaktora RBMK. Napis na basenie pojawia sie tylko wtedy, gdy sie w nim miesci.
                    let pool = names.iter().filter(|n| f == Fuel::Rbmk && n.1 == elektrownia::tr::tr("Basen pod reaktorem")).count();
                    assert_eq!(names.len() - pool, all + match f { Fuel::Sub => 3, Fuel::Rbmk | Fuel::Pwr => 1, _ => 0 }, "{what}: {names:?}");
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

/// Karta lekcji na komputerze ma stala wysokosc: tytul miesci sie w jednej linii, a opis w dwoch.
/// Za dlugi tekst dostaje mniejsze pismo, ale nie duzo mniejsze.
#[test]
fn opisy_lekcji_mieszcza_sie_na_kartach() {
    use elektrownia::paint::Weight::{Bold, Regular};
    let mut p = elektrownia::paint::Paint::new();
    let mut bad = vec![];
    for english in [false, true] {
        elektrownia::tr::set_english(english);
        for s in [1.0f32, 0.75, 0.625, 0.5] {
            for c in &elektrownia::lesson::COURSES {
                let (name, about) = (elektrownia::tr::tr(c.name), elektrownia::tr::tr(c.about));
                let px = p.fitting(322.0 * s, name, 21.0 * s, Bold, 1);
                if px < 0.8 * 21.0 * s || p.width(name, px, Bold) > 322.0 * s { bad.push(format!("tytul {s}, pismo {px}: {name}")) }
                let px = p.fitting(352.0 * s, about, 16.5 * s, Regular, 2);
                if px < 0.8 * 16.5 * s || p.wrap(0.0, 0.0, 352.0 * s, about, px, [1.0; 4]) > 2.5 * (px * 1.4).round() { bad.push(format!("opis {s}, pismo {px}: {about}")) }
            }
        }
    }
    elektrownia::tr::set_english(false);
    assert!(bad.is_empty(), "{bad:#?}");
}

const IDLE: [f32; 2] = [-1.0e6; 2];
fn frames(a: &mut App, n: usize, w: f32, h: f32) {
    for _ in 0..n { a.frame(&Input { mouse: IDLE, ..Default::default() }, w, h, 1.0 / 60.0); }
}
fn fresh(dpi: f32) -> App {
    let mut a = App::new();
    (a.dpi, a.folder) = (dpi, std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-podpisy-kadr"));
    a
}
/// Prostokat rysunku na ekranie.
fn seen(a: &App, b: [f32; 4], w: f32, h: f32) -> [f32; 4] {
    let (p, q) = (a.screen([b[0], b[1]], w, h), a.screen([b[2], b[3]], w, h));
    [p[0], p[1], q[0], q[1]]
}

/// Komin wychodzi z dachu generatora awaryjnego tam, gdzie zwykle zaczyna sie podpis.
#[test]
fn komin_diesla_nie_przechodzi_przez_napis() {
    for f in Fuel::ALL {
        for (w, h, dpi) in [(1920.0, 1080.0, 1.0), (1600.0, 900.0, 1.0), (2340.0, 1080.0, 3.0), (1080.0, 2340.0, 3.0), (1334.0, 750.0, 2.0)] {
            for run in [false, true] {
                let mut a = fresh(dpi);
                a.open(Plan::preset(f));
                if run { a.start() }
                frames(&mut a, 3, w, h);
                let Some(i) = a.plan.first(Kind::Diesel) else { continue };
                let pipe = seen(&a, elektrownia::scene::funnel(i), w, h);
                for n in &a.paint().names { assert!(part(n.0, pipe) == 0.0, "{f:?} {w}x{h} praca {run}: komin na napisie {}", n.1) }
            }
        }
    }
}

/// Czujniki (w, z, p, n, h), numery pomp i liczby na malym rysunku.
#[test]
fn znaczki_na_telefonie_nie_nachodza_na_siebie() {
    for f in Fuel::ALL {
        for (w, h, dpi) in [(2340.0, 1080.0, 3.0), (1600.0, 720.0, 2.0), (1334.0, 750.0, 2.0), (1080.0, 2340.0, 3.0), (1920.0, 1080.0, 1.0)] {
            let mut a = fresh(dpi);
            a.open(Plan::preset(f));
            a.start();
            frames(&mut a, 3, w, h);
            // Male kolka i zolte tabliczki maja najwyzej 45 jednostek szerokosci, a liczby sa szersze.
            let all = a.paint().busy.clone();
            for (n, p) in all.iter().enumerate() {
                for q in &all[n + 1..] {
                    let small = p[2] - p[0] < 45.0 * a.scale || q[2] - q[0] < 45.0 * a.scale;
                    assert!(!small || part(*p, *q) == 0.0, "{f:?} {w}x{h}: {p:?} i {q:?}");
                }
            }
        }
    }
}

/// Praca na komputerze zaczyna od samej elektrowni, wiekszej niz z basenem. Przycisk pokazuje caly basen i suwnice,
/// karta rdzenia ich nie zaslania, a pod ziemia nie ma pustego pasa.
#[test]
fn basen_i_suwnica_w_kadrze() {
    for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk] {
        for (w, h, dpi) in [(1920.0, 1080.0, 1.0), (1600.0, 900.0, 1.0), (2560.0, 1440.0, 1.0), (2340.0, 1080.0, 3.0)] {
            for real in [false, true] {
                let mut a = fresh(dpi);
                a.open(Plan::ready(f));
                a.start();
                a.real = real;
                frames(&mut a, 3, w, h);
                let s = a.scale;
                if dpi == 1.0 {
                    let (own, near) = (seen(&a, a.plan.extent(), w, h), a.zoom);
                    assert!(own[0] > 300.0 * s && own[2] < w - 370.0 * s && own[1] > 72.0 * s && own[3] < h && h - own[3] < 0.3 * h, "{f:?} {w}x{h}: sama elektrownia {own:?}");
                    a.whole = true;
                    frames(&mut a, 100, w, h);
                    // Kadr BWR ogranicza wysokosc, a nie szerokosc, wiec basen miesci sie obok bez zmniejszania.
                    assert!(near >= a.zoom && (f != Fuel::Rbmk || near > 1.15 * a.zoom), "{f:?} {w}x{h}: {near} i {}", a.zoom);
                }
                let (left, right, top) = if dpi > 1.0 { (0.0, w, 72.0 * s) } else { (300.0 * s, w - 370.0 * s, 72.0 * s) };
                let e = seen(&a, a.plan.reach(), w, h);
                assert!(e[0] > left && e[2] < right && e[1] > top && e[3] < h, "{f:?} {w}x{h} {real}: {e:?}");
                if dpi == 1.0 {
                    // Karta "Rdzen" konczy sie 360 jednostek od gory okna.
                    assert!(e[1] >= 360.0 * s, "{f:?} {w}x{h}: suwnica pod karta {e:?}");
                    assert!(h - e[3] < 0.25 * h, "{f:?} {w}x{h}: za duzo ziemi {e:?}");
                }
            }
        }
    }
}

/// Komunikat o naglej awarii i powitanie dyzuru nie leza na zadnym elemencie, takze na telefonie.
#[test]
fn komunikat_nie_zaslania_elektrowni() {
    use elektrownia::shift::Mishap;
    for (n, kind) in [(3, Mishap::Grid), (4, Mishap::Rupture), (6, Mishap::Rupture)] {
        for (w, h, dpi) in [(1920.0, 1080.0, 1.0), (1600.0, 900.0, 1.0), (2340.0, 1080.0, 3.0), (1600.0, 720.0, 2.0), (1080.0, 2340.0, 3.0), (720.0, 1600.0, 2.0)] {
            let mut a = fresh(dpi);
            frames(&mut a, 1, w, h);
            a.take(n);
            a.order_duty(5);
            let check = |a: &App, what: &str| {
                let b = a.bubble.unwrap_or_else(|| panic!("{what}: nie ma komunikatu"));
                let b = [b[0], b[1], b[0] + b[2], b[1] + b[3]];
                assert!(b[0] >= 0.0 && b[2] <= w && b[1] >= 0.0 && b[3] <= h, "{n} {w}x{h} {what}: poza ekranem {b:?}");
                for i in a.plan.items.iter().filter(|i| !matches!(i.kind, Kind::Crane)) {
                    assert!(part(seen(a, i.bounds(), w, h), b) == 0.0, "{n} {w}x{h} {what}: komunikat lezy na {:?}", i.kind);
                }
            };
            // Kamera musi zdazyc odjechac.
            a.run.as_mut().unwrap().paused = true;
            frames(&mut a, 100, w, h);
            check(&a, "powitanie");
            let r = a.run.as_mut().unwrap();
            r.paused = false;
            r.speed = 1.0;
            let d = r.shift.take().unwrap();
            r.shift = Some(d.struck(kind, r.plant.time + 0.5).twice([0.5; 2], r.plant.spec.primary.is_some()));
            a.message = None;
            frames(&mut a, 150, w, h);
            check(&a, "awaria");
        }
    }
}

/// Wielka elektrownia: BWR albo PWR z turbina niskoprezna i podgrzewaczem wody.
fn grand(f: Fuel) -> Plan {
    let mut p = Plan::staged(f);
    p.warm(Kind::Heater.size());
    p
}
const GRAND: [(f32, f32, f32); 8] = [(1920.0, 1080.0, 1.0), (2560.0, 1440.0, 1.0), (2340.0, 1080.0, 3.0), (1600.0, 720.0, 2.0), (1334.0, 750.0, 2.0), (1080.0, 2340.0, 3.0), (720.0, 1600.0, 2.0), (750.0, 1334.0, 2.0)];

/// Podpisy obu nowych czesci sa czytelne: nie leza na lampach, rurach, plakietkach ani maszynach i mieszcza sie w kadrze.
#[test]
fn podpisy_wielkiej_elektrowni_sa_czytelne() {
    let mut bad = vec![];
    for english in [false, true] {
        elektrownia::tr::set_english(english);
        for f in [Fuel::Bwr, Fuel::Pwr] {
            for (w, h, dpi) in GRAND {
                for (run, real) in [(false, false), (true, false), (true, true)] {
                    let mut a = fresh(dpi);
                    a.open(grand(f));
                    a.real = real;
                    if run { a.start() }
                    frames(&mut a, 3, w, h);
                    let what = format!("{f:?} {w}x{h} praca {run} realistyczny {real} angielski {english}");
                    let names = a.paint().names.clone();
                    let all = a.plan.items.iter().filter(|i| !i.kind.fitting() && !matches!(i.kind, Kind::Core | Kind::Lid | Kind::Vessel | Kind::Wall)).count() + (f == Fuel::Pwr) as usize;
                    if names.len() != all { bad.push(format!("{what}: {} z {all}", names.len())) }
                    for (n, p) in names.iter().enumerate() { for q in &names[n + 1..] { if part(p.0, q.0) > 0.0 { bad.push(format!("{what}: {} na {}", p.1, q.1)) } } }
                    let badges = a.paint().busy.clone();
                    for b in &badges { if b[0] >= 0.0 && b[1] < 72.0 * a.scale { bad.push(format!("{what}: ucieta tabliczka {b:?}")) } }
                    let top = a.plan.first(Kind::Turbine).unwrap().bounds()[1].min(a.plan.first(Kind::LowTurbine).unwrap().bounds()[1]);
                    for kind in [Kind::LowTurbine, Kind::Heater] {
                        let i = a.plan.first(kind).unwrap();
                        let text = elektrownia::tr::tr(kind.name());
                        let Some(own) = names.iter().find(|n| n.1 == text).map(|n| n.0) else { continue };
                        let c = a.screen(i.center(), w, h);
                        // Na stojacym telefonie reszta elektrowni jest za brzegiem.
                        if c[0] < 0.0 || c[0] > w { continue }
                        if own[0] < 0.0 || own[2] > w || own[1] < 72.0 * a.scale { bad.push(format!("{what}: {text} poza kadrem {own:?}")) }
                        for b in &badges { if part(own, *b) > 0.03 { bad.push(format!("{what}: {text} na plakietce")) } }
                        if real { let lamp = seen(&a, [-1.0e4, top - 50.0, 1.0e4, top - 46.0], w, h); if part(own, lamp) > 0.0 { bad.push(format!("{what}: {text} na lampach")) } }
                        for o in a.plan.items.iter().filter(|o| !matches!(o.kind, Kind::Containment | Kind::Wall)) { let v = part(own, seen(&a, o.bounds(), w, h)); if v > 0.05 { bad.push(format!("{what}: {text} na {:?} {v:.2}", o.kind)) } }
                        let mut pipes = 0.0;
                        for p in &a.plan.pipes { for s in a.plan.path(p).windows(2) { pipes += part(own, seen(&a, [s[0][0].min(s[1][0]) - 7.0, s[0][1].min(s[1][1]) - 7.0, s[0][0].max(s[1][0]) + 7.0, s[0][1].max(s[1][1]) + 7.0], w, h)) } }
                        if pipes > 0.1 { bad.push(format!("{what}: {text} na rurze {pipes:.2}")) }
                    }
                }
            }
        }
    }
    elektrownia::tr::set_english(false);
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Na stojacym telefonie elektrownia zajmuje co najmniej 40% wysokosci miedzy paskami, a strzalki pokazuja reszte.
#[test]
fn stojacy_telefon_nie_jest_pusty() {
    for (name, plan) in [("bwr", Plan::ready(Fuel::Bwr)), ("pwr", Plan::ready(Fuel::Pwr)), ("rbmk", Plan::ready(Fuel::Rbmk)), ("candu", Plan::ready(Fuel::Heavy)), ("kule", Plan::ready(Fuel::Pebble)), ("duzy bwr", grand(Fuel::Bwr)), ("duzy pwr", grand(Fuel::Pwr))] {
        for (w, h, dpi) in [(1080.0, 2340.0, 3.0), (1290.0, 2796.0, 3.0), (720.0, 1600.0, 2.0), (750.0, 1334.0, 2.0)] {
            for run in [false, true] {
                let mut a = fresh(dpi);
                a.open(plan.clone());
                if run { a.start() }
                frames(&mut a, 3, w, h);
                let (e, s) = (a.plan.extent(), a.scale);
                let field = h - (72.0 + if run { 124.0 } else { 72.0 }) * s;
                let b = seen(&a, e, w, h);
                let what = format!("{name} {w}x{h} praca {run}: {b:?}");
                assert!((b[3] - b[1]) / field >= 0.4, "{what} zajmuje {}", (b[3] - b[1]) / field);
                assert!(b[1] > h - 72.0 * s - field && b[3] < h - 72.0 * s, "{what}");
                let core = a.screen(a.plan.first(Kind::Core).unwrap().center(), w, h);
                assert!(core[0] > 0.0 && core[0] < w, "{what}: nie widac rdzenia");
                // Strzalka w prawo dojezdza do konca, w lewo do poczatku, a potem znika.
                for (x, side) in [(w - 38.0 * s, 1), (w - 100.0 * s, 0)] {
                    for _ in 0..4 {
                        let b = seen(&a, e, w, h);
                        let y = (b[3] + 30.0 * a.zoom + 22.0 * s).min(h - 136.0 * s);
                        a.frame(&Input { mouse: [x, y], tap: true, touch: true, ..Default::default() }, w, h, 1.0 / 60.0);
                        frames(&mut a, 100, w, h);
                    }
                    let b = seen(&a, e, w, h);
                    assert!(if side == 1 { b[2] <= w + 2.1 * s } else { b[0] >= -2.1 * s }, "{what}: strona {side} {b:?}");
                }
            }
        }
    }
}

/// Dluga nazwa na liscie nie wchodzi na cene, a cene ma tez to, co w rozbudowie najwazniejsze.
#[test]
fn ceny_na_liscie_elementow() {
    for english in [false, true] {
        elektrownia::tr::set_english(english);
        for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0)] {
            for n in 0..elektrownia::order::ORDERS.len() {
                let mut a = fresh(1.0);
                a.order = Some(n);
                a.open(elektrownia::order::begin(n));
                (a.order, a.menu) = (Some(n), false);
                frames(&mut a, 2, w, h);
                let list = a.listed.clone();
                for k in [Kind::Core, Kind::Turbine, Kind::LowTurbine, Kind::Heater, Kind::Condenser, Kind::Tower, Kind::Vessel, Kind::Containment, Kind::Diesel] {
                    let q = list.iter().find(|q| q.0 == k).unwrap_or_else(|| panic!("{n} {k:?}: brak ceny"));
                    assert!(q.2 > q.1 + 1.0 && q.3 > 0.0, "{w}x{h} {q:?}");
                }
            }
        }
    }
    elektrownia::tr::set_english(false);
}

/// Elektrownia z podgrzewaczem i turbina niskoprezna ma najwiecej podpisow, a po awarii dochodzi etykieta z drganiami.
#[test]
fn podpisy_nowych_czesci_nie_nachodza_na_siebie() {
    let idle = Input { mouse: [-1.0e6; 2], ..Default::default() };
    for (w, h, dpi) in [(1080.0, 2340.0, 3.0), (2340.0, 1080.0, 3.0), (1334.0, 750.0, 2.0), (750.0, 1334.0, 2.0), (1920.0, 1080.0, 1.0), (2560.0, 1440.0, 1.0)] {
        for hit in [false, true] {
            let mut a = App::new();
            a.dpi = dpi;
            a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-podpisy-nowe");
            a.open(elektrownia::order::large());
            a.start();
            if hit { a.run.as_mut().unwrap().plant.wet = elektrownia::plant::Wet { tube: 1.0, shell: 1.0, back: 20.0, hits: 0.4, ..Default::default() } }
            for _ in 0..3 { a.frame(&idle, w, h, 1.0 / 60.0); }
            let names = a.paint().names.clone();
            for (n, p) in names.iter().enumerate() { for q in &names[n + 1..] { assert!(part(p.0, q.0) == 0.0, "{w}x{h} {hit}: {} i {}", p.1, q.1) } }
            for own in ["Podgrzewacz wody", "Turbina niskoprężna"] { assert!(names.iter().any(|n| n.1 == own), "{w}x{h} {hit}: nie ma podpisu {own}") }
        }
    }
}

/// Na poczatku dyzuru lezacy telefon ma malo miejsca: podpis nie lezy na plakietce ani na komunikacie, a bez wolnego miejsca znika.
#[test]
fn podpisy_na_poczatku_dyzuru() {
    use elektrownia::order::{ISLE, METRO};
    for n in [ISLE, 3, METRO] {
        for (w, h, dpi) in [(2340.0, 1080.0, 3.0), (1600.0, 720.0, 2.0), (1334.0, 750.0, 2.0)] {
            let mut a = fresh(dpi);
            frames(&mut a, 1, w, h);
            a.take(n);
            a.order_duty(5);
            a.run.as_mut().unwrap().paused = true;
            // Kamera musi zdazyc odjechac.
            frames(&mut a, 100, w, h);
            let b = a.bubble.expect("powitanie");
            let mut busy = a.paint().busy.clone();
            busy.push([b[0], b[1], b[0] + b[2], b[1] + b[3]]);
            let names = a.paint().names.clone();
            assert!(names.len() >= 3, "{n} {w}x{h}: {names:?}");
            for p in &names { for q in &busy { assert!(part(p.0, *q) <= 0.03, "{n} {w}x{h}: {} na {q:?}", p.1) } }
        }
    }
}

/// Na lezacym telefonie karta lekcji zaslaniala podpis chlodni, a w malym reaktorze podpis wytwornicy lezal na scianie szybu.
#[test]
fn podpis_nie_chowa_sie_pod_karta_ani_na_scianie() {
    let little = elektrownia::lesson::COURSES.iter().position(|c| c.name == "Dwa małe zamiast jednego").unwrap();
    for (w, h, dpi) in [(1080.0, 1848.0, 2.8125), (2081.0, 928.0, 2.8125)] {
        for n in [little, 9, 14] {
            let mut a = fresh(dpi);
            a.learn(n);
            frames(&mut a, 60, w, h);
            let c = a.lesson.as_ref().unwrap().card;
            assert!(n != little || a.plan.first(Kind::Core).unwrap().fuel == Fuel::Pebble, "to nie jest lekcja o malych reaktorach");
            let wall: Vec<[f32; 4]> = a.plan.first(Kind::Containment).map(|i| seen(&a, i.bounds(), w, h)).into_iter().flat_map(|b| [[b[0] - 2.0, b[1], b[0] + 2.0, b[3]], [b[2] - 2.0, b[1], b[2] + 2.0, b[3]]]).collect();
            for (r, t) in &a.paint().names.clone() {
                assert!(part(*r, [c[0], c[1], c[0] + c[2], c[1] + c[3]]) < 0.05, "{w} lekcja {n}: {t} pod karta");
                assert!(a.plan.shaft().is_none_or(|b| part(*r, seen(&a, b, w, h)) < 0.03), "{w} lekcja {n}: {t} na szybie reaktora");
                assert!(*t == Kind::Containment.name() || wall.iter().all(|b| part(*r, *b) < 0.03), "{w} lekcja {n}: {t} na scianie");
            }
        }
    }
}
