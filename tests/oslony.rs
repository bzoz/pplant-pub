//! Wyposazenie obudowy: natrysk, rekombinatory, misa pod rdzen i woda na dachu. Kazde robi co innego i kazde ma swoja wade.
use elektrownia::app::{App, Input};
use elektrownia::plan::{Fuel, Kind, Level, Plan};
use elektrownia::plant::{Break, Kit, Plant, Source};
use elektrownia::trial::{cost, Case, Trial};

/// Gotowiec z wyposazeniem: litery s, p, d, r to natrysk, plytki, misa i dach, a f to filtr upustu.
fn fitted(f: Fuel, w: &str) -> Plan {
    let mut p = Plan::preset(f);
    if w.contains('f') { p.equip(Kind::Filter, 0.0); }
    p.items.iter_mut().find(|i| i.kind == Kind::Containment).unwrap().extra = Kit { spray: w.contains('s'), plates: w.contains('p'), dish: w.contains('d'), roof: w.contains('r') };
    p
}
fn plant(f: Fuel, w: &str) -> Plant {
    let mut p = fitted(f, w).check().plant().unwrap();
    p.run(10.0);
    p.time = 0.0;
    p
}
fn tried(f: Fuel, w: &str, case: Case) -> Trial {
    let mut t = Trial::new(case, &fitted(f, w).check()).unwrap();
    while t.done.is_none() { t.go(60.0) }
    println!("{f:?} {w} {case:?}: {:?} beton {:.3} m, plytki {:.0} kg, dach {:.2}", t.done.unwrap(), t.plant.eaten, t.plant.shelter.joined, t.plant.shelter.left);
    t
}
fn all(of: &[(Fuel, &'static str, Case)]) -> Vec<Trial> {
    std::thread::scope(|s| of.iter().map(|&(f, w, c)| s.spawn(move || tried(f, w, c))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect())
}

/// Deszcz obniza cisnienie, ale bierze wode ze zbiornika wtrysku, a bez pradu i bez wody nie pada.
#[test]
fn natrysk_chce_pradu_i_wody() {
    let run = |w: &str, dark: bool, empty: bool| {
        let mut p = plant(Fuel::Pwr, w);
        p.hole = Some(Break::Loop(0.03));
        if dark {
            for u in &mut p.backup.units { if u.kind == Source::Diesel { u.wet = true } }
            p.blackout();
        }
        if empty { elektrownia::trial::seal(&mut p); for l in &mut p.backup.lines { l.left = 0.0 } }
        let (mut top, mut rain) = (0.0f64, false);
        for _ in 0..90 { p.run(10.0); top = top.max(p.containment); rain |= p.shelter.rain > 0.0 }
        println!("natrysk {w} ciemno {dark} pusto {empty}: do {top:.2}, na koncu {:.2} bar, spadlo {:.0} kg, woda {:.3}, {}", p.containment, p.shelter.fell, p.backup.lines[0].left, p.shower());
        (p.containment, rain, p.backup.lines[0].left, p.shower())
    };
    let (bare, wet, dark, floor) = (run("", false, false), run("s", false, false), run("s", true, false), run("s", false, true));
    assert!(wet.1 && !bare.1 && wet.0 < bare.0 - 0.2, "{bare:?} {wet:?}");
    assert!(wet.2 < bare.2, "deszcz bierze wode z tego samego zbiornika: {} {}", wet.2, bare.2);
    assert!(!dark.1 && dark.3 == "brak prądu");
    assert!(floor.1 && floor.2 < 0.01, "gdy zbiornik jest pusty, pompa bierze wode z dna obudowy");
}

/// Plytki usuwaja wodor powoli, a w azocie BWR wcale, i gra to mowi przed budowa.
#[test]
fn rekombinatory_sa_powolne() {
    let left = |f: Fuel, w: &str, secs: f64| { let mut p = plant(f, w); p.hydrogen = 400.0; p.run(secs); p.hydrogen };
    let (soon, hour) = (left(Fuel::Pwr, "p", 300.0), left(Fuel::Pwr, "p", 3600.0));
    println!("po 5 min {soon:.0} kg, po godzinie {hour:.0} kg");
    assert!(soon > 330.0 && (70.0..150.0).contains(&hour), "{soon} {hour}");
    assert!(left(Fuel::Pwr, "", 3600.0) > 390.0 && left(Fuel::Bwr, "p", 3600.0) > 390.0);
    let warned = |f: Fuel| fitted(f, "p").check().notes.iter().any(|n| n.0 == Level::Warn && n.1.contains("azot zamiast"));
    assert!(warned(Fuel::Bwr) && !warned(Fuel::Pwr));
}

/// Misa ratuje beton, a nie rdzen. Zadne zabezpieczenie samo nie wystarcza, a filtr wypuszcza za duzo na szczelna obudowe.
#[test]
fn zadne_nie_zastepuje_pozostalych() {
    use Case::{Seal, Worst};
    let of = [("", Seal), ("d", Seal), ("fd", Seal), ("rd", Seal), ("sd", Seal), ("rpd", Seal), ("s", Worst), ("p", Worst), ("d", Worst), ("r", Worst), ("rpd", Worst), ("f", Worst)];
    let got = all(&of.map(|(w, c)| (Fuel::Pwr, w, c)));
    let good: Vec<_> = of.iter().zip(&got).filter(|t| t.1.done.unwrap().good).map(|t| *t.0).collect();
    assert_eq!(good, [("rd", Seal), ("sd", Seal), ("rpd", Seal), ("rpd", Worst), ("f", Worst)]);
    assert!(got.iter().all(|t| t.plant.melted() > 0.3), "rdzen i tak sie stapia");
    assert!(got[0].plant.eaten > 0.1 && got[1].plant.eaten == 0.0 && got[1].plant.shelter.spread > 0.0);
    // Ocena mowi, co zadzialalo, a przy porazce, co zawiodlo.
    let says = got[5].plant.credit();
    assert!(["Woda z dachu", "Rekombinatory", "w misie"].iter().all(|w| says.contains(w)), "{says}");
    assert!(Seal.blame(&got[2].plant).unwrap().contains("filtr") && Worst.blame(&got[6].plant).unwrap().contains("Wodór"));
    assert!(got[0].plant.credit().is_empty());
}

/// Woda na dachu zastepuje prad na 16 godzin, ale sie konczy i nie zastapi wody, ktora wyciekla.
#[test]
fn woda_na_dachu_sie_konczy() {
    let got = all(&[(Fuel::Pwr, "", Case::Day), (Fuel::Pwr, "r", Case::Day), (Fuel::Bwr, "", Case::Day), (Fuel::Bwr, "r", Case::Day), (Fuel::Pwr, "r", Case::Worst)]);
    assert_eq!(got.iter().map(|t| t.done.unwrap().good).collect::<Vec<_>>(), [false, true, false, true, false]);
    let mut p = got[1].plant.clone();
    println!("po 16 h zostalo {:.2}", p.shelter.left);
    assert!((0.2..0.7).contains(&p.shelter.left), "{}", p.shelter.left);
    // Resztke wody skracamy, zeby nie liczyc nastepnej doby.
    p.shelter.left = 0.01;
    while p.shelter.left > 0.0 && p.time < 24.0 * 3600.0 { p.run(600.0) }
    let empty = p.time / 3600.0;
    while p.melted() == 0.0 && p.time < 40.0 * 3600.0 { p.run(600.0) }
    println!("dach pusty po {empty:.1} h, topi sie po {:.1} h", p.time / 3600.0);
    assert!(p.shelter.left == 0.0);
    assert!(p.melted() > 0.0, "bez wody na dachu rdzen w koncu sie topi");
}

/// Dach, plytki, misa i zbiornik pod azotem zdaja wszystkie siedem prob i mieszcza sie w wiekszym budzecie. Drugi zestaw na nowe
/// proby to akumulatory na 26 godzin z natryskiem zamiast dachu.
#[test]
fn da_sie_zdac_wszystko() {
    use elektrownia::trial::{BUDGET, MORE};
    let judge = |p: &Plan, cases: &[Case]| -> Vec<bool> {
        let c = p.check();
        std::thread::scope(|s| Trial::some(&c, cases, 0.0).into_iter().map(|mut t| s.spawn(move || { while t.done.is_none() { t.go(60.0) } t.done.unwrap().good })).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect())
    };
    let mut p = fitted(Fuel::Pwr, "rpd");
    p.equip(Kind::Accumulator, 0.0);
    let all: Vec<Case> = Case::ALL.into_iter().chain([Case::Day, Case::Seal]).collect();
    let paid = cost(&p) / (BUDGET + MORE);
    assert!((0.8..0.96).contains(&paid), "{paid}");
    assert_eq!(judge(&p, &all), [true; 7]);
    let mut p = fitted(Fuel::Pwr, "spd");
    let b = p.equip(Kind::Battery, 0.0);
    p.item_mut(b).unwrap().size[1] *= 6.5;
    println!("akumulatory: {:.0} mln", cost(&p));
    assert_eq!(judge(&p, &[Case::Day, Case::Worst, Case::Seal]), [true; 3]);
}

/// Bez wyposazenia nic sie nie zmienia: rysunek zapisuje sie jak dawniej, stary sie wczytuje, a prob jest piec.
#[test]
fn stare_projekty_zostaja() {
    for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy] {
        let bare = Plan::preset(f);
        assert!(!bare.save().contains("extra"));
        assert_eq!(Trial::all(&bare.check()).len(), 5);
        let new = fitted(f, "sdr");
        assert_eq!(Plan::load(&new.save()).unwrap(), new);
        assert!(cost(&new) > cost(&bare) + 100.0);
    }
    assert_eq!(Trial::all(&fitted(Fuel::Pwr, "p").check()).len(), 7);
    assert_eq!(Trial::all(&fitted(Fuel::Bwr, "r").check()).len(), 6);
}

/// Szukanie palcem: stuka w panel co kilka punktow i zbiera, co sie wlaczylo.
#[test]
fn wyposazenie_dodaje_sie_palcem() {
    for (n, [w, h, dpi]) in [[1600.0, 900.0, 1.0], [1080.0, 1848.0, 2.8125], [1848.0, 1080.0, 2.8125]].into_iter().enumerate() {
        let mut a = App::new();
        a.dpi = dpi;
        a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-oslony-{n}"));
        let away = [-1.0e6; 2];
        let frame = |a: &mut App, i: Input| { a.frame(&Input { touch: dpi > 1.0, ..i }, w, h, 1.0 / 60.0); };
        frame(&mut a, Input { mouse: away, ..Default::default() });
        a.open(Plan::ready(Fuel::Pwr));
        a.menu = false;
        let id = a.plan.first(Kind::Containment).unwrap().id;
        a.chosen = Some(id);
        for _ in 0..3 { frame(&mut a, Input { mouse: away, ..Default::default() }) }
        let tap = |a: &mut App, at: [f32; 2]| {
            frame(a, Input { mouse: at, pressed: true, left: true, ..Default::default() });
            frame(a, Input { mouse: at, released: true, tap: dpi > 1.0, ..Default::default() });
        };
        if dpi > 1.0 { let y = h - 36.0 * a.scale; let x = if h > w { 0.68 * w } else { 0.67 * w }; tap(&mut a, [x, y]); for _ in 0..5 { frame(&mut a, Input { mouse: away, ..Default::default() }) } assert!(a.drawn()); }
        let s = a.scale;
        let names = ["Natrysk", "Rekombinatory", "Misa pod rdzeń", "Woda na dachu"].map(elektrownia::tr::tr);
        let mut seen = vec![];
        let was = a.plan.clone();
        let mut y = 60.0 * s;
        while y < h - 90.0 * s {
            for x in [w - 230.0 * s, w - 80.0 * s] {
                tap(&mut a, [x, y]);
                let new = a.plan.item(id).map(|i| i.extra);
                if let Some(k) = new.filter(|k| !k.none()) { if !seen.contains(&k) { seen.push(k) } }
                if a.plan != was { a.plan = was.clone() }
                a.chosen = Some(id);
                (a.menu, a.run) = (false, None);
                frame(&mut a, Input { mouse: away, ..Default::default() });
            }
            y += 24.0 * s;
        }
        println!("{w}x{h}: {seen:?} {names:?}");
        assert_eq!(seen.len(), 4, "{w}x{h}: nie da sie dotknac wszystkich przyciskow: {seen:?}");
        let _ = std::fs::remove_dir_all(&a.folder);
    }
}
