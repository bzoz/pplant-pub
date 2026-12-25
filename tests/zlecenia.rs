//! Zlecenie od karty w menu, przez odbior i dyzur, do nastepnego zlecenia.
use elektrownia::app::{App, Input};
use elektrownia::order::{begin, cost, Book, CITY, ORDERS, TOWN};
use elektrownia::plan::{Kind, Plan};
use elektrownia::shift::DAY;

fn idle(a: &mut App, n: usize) {
    for _ in 0..n { a.frame(&Input { mouse: [-1.0e6; 2], ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0); }
}

/// Maly BWR na 450 MW; wal zostaje przy generatorze.
fn shrink(p: &mut Plan) {
    for i in &mut p.items {
        let new = match i.kind {
            Kind::Core => [60.0, 60.0],
            Kind::Turbine => [110.0, 70.0],
            Kind::Condenser => [240.0, 60.0],
            Kind::Tower => [140.0, 440.0],
            _ => i.size,
        };
        if i.kind == Kind::Core { i.at = [i.at[0] + 15.0, i.at[1] + 20.0] }
        if i.kind == Kind::Turbine { i.at = [i.at[0] + 70.0, i.at[1] + 20.0] }
        i.size = new;
        if i.kind == Kind::Pump { i.power = 0.8 }
    }
}
/// Przeskakuje na koniec doby; ekipa znalazla usterke albo nie.
fn finish(a: &mut App, found: bool) {
    let r = a.run.as_mut().unwrap();
    if found { r.shift.as_mut().unwrap().fixed = Some(0.0) }
    r.plant.time = DAY - 0.05;
    idle(a, 3);
}
fn examine(a: &mut App) -> Vec<bool> {
    a.try_out();
    while a.trials.as_ref().unwrap().iter().any(|t| t.done.is_none()) { a.attempt() }
    a.trials.as_ref().unwrap().iter().map(|t| t.done.unwrap().good).collect()
}

#[test]
fn zlecenie_od_karty_do_premii() {
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-zlecenia");
    let _ = std::fs::remove_dir_all(&a.folder);
    idle(&mut a, 1);
    a.take(TOWN);
    assert!(a.order == Some(TOWN) && !a.menu && a.plan == begin(TOWN));

    // Gotowiec daje dosc pradu, ale jest za drogi.
    assert!(cost(&a.plan) > a.deals().budget(TOWN));
    shrink(&mut a.plan);
    a.check = a.plan.check();
    let good = examine(&mut a);
    assert!(good.iter().all(|g| *g) && cost(&a.plan) <= a.deals().budget(TOWN), "{good:?} {} {:?}", cost(&a.plan), a.check.notes);
    idle(&mut a, 2);

    // Wyjscie do innego projektu i powrot: rysunek zostaje, ale poza zleceniem nie obowiazuje.
    let mine = a.plan.clone();
    a.open(Plan::preset(elektrownia::plan::Fuel::Pwr));
    assert!(a.order.is_none());
    a.take(TOWN);
    assert_eq!(a.plan, mine);

    a.order_duty(5);
    let r = a.run.as_ref().expect("dyzur");
    let d = r.shift.as_ref().unwrap();
    assert!(d.full == ORDERS[TOWN].mw && (r.plant.target * r.plant.electric - 450.0).abs() < 1.0, "{} {}", r.plant.target, r.plant.electric);
    // Kto nie znajdzie usterki, nie zalicza zlecenia.
    finish(&mut a, false);
    assert!(!a.deals().done(TOWN));
    a.order_duty(5);
    finish(&mut a, true);
    let score = a.run.as_ref().unwrap().shift.as_ref().unwrap().score();
    assert!(score >= 60, "{score}");
    let b = a.deals();
    assert!(b.0 == Book::load(&score.to_string()).0 && b.1[TOWN] == cost(&a.plan).ceil() as u32 && (0..=CITY).all(|n| b.open(n)) && !b.open(5) && !b.open(6) && b.budget(0) > ORDERS[0].budget);
    assert!(!a.folder.join("dyzur.txt").exists(), "wynik zlecenia nie jest rekordem zwyklego dyzuru");

    // Gorszy wynik nie psuje lepszego.
    std::fs::write(a.folder.join("zlecenia.txt"), "95 0 0").unwrap();
    a.order_duty(5);
    a.run.as_mut().unwrap().plant.time = DAY - 0.05;
    idle(&mut a, 3);
    assert_eq!(a.deals().0[TOWN], 95);

    // Wyniki odbioru nie przechodza na nastepne zlecenie, a rysunek bez rdzenia wraca do gotowca.
    a.take(TOWN);
    examine(&mut a);
    a.take(3);
    assert!(a.trials.is_none() && a.plan == begin(3));
    a.plan.items.clear();
    a.take(3);
    assert_eq!(a.plan, begin(3));
    // Kazdy ruch mysza zapisuje rysunek, wiec zamkniecie okna nic nie zabiera.
    a.plan.name = "Moje".into();
    a.frame(&Input { mouse: [-1.0e6; 2], released: true, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0);
    let mut b = App::new();
    b.folder = a.folder.clone();
    b.take(3);
    assert_eq!(b.plan.name, "Moje");

    // Inny reaktor niz zamowiony nie przejdzie, a w kazdym zleceniu zamowiony jest ten z gotowca.
    for n in 0..ORDERS.len() {
        a.take(n);
        assert!(a.refusal().is_none(), "{n}");
        a.plan = begin(if ORDERS[n].fuel == ORDERS[TOWN].fuel { 3 } else { TOWN });
        a.check = a.plan.check();
        assert!(a.refusal().is_some_and(|w| w.contains("inny rodzaj")), "{n}");
    }

    // Zwykly projekt po zleceniu ma zwykle proby.
    a.open(begin(TOWN));
    a.try_out();
    assert_eq!(a.trials.as_ref().unwrap().len(), 5);
    std::fs::remove_dir_all(&a.folder).unwrap();
}

/// Gracz z czasow, gdy zlecenia byly trzy i wszystkie na BWR: wyniki i rysunki zostaja przy swoich miastach.
#[test]
fn stary_zapis_otwiera_te_same_zlecenia() {
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-stare-zlecenia");
    let _ = std::fs::remove_dir_all(&a.folder);
    std::fs::create_dir_all(&a.folder).unwrap();
    std::fs::write(a.folder.join("zlecenia.txt"), "90 61 0").unwrap();
    let mw = [450.0, 1350.0, 2000.0].map(|v| ORDERS.iter().position(|o| o.mw == v).unwrap());
    for (n, at) in mw.into_iter().enumerate() {
        let p = Plan { name: format!("Stare {n}"), ..begin(at) };
        std::fs::write(a.folder.join(format!("zlecenie-{}.txt", n + 1)), p.save()).unwrap();
    }
    let b = a.deals();
    assert!(b.done(mw[0]) && b.done(mw[1]) && !b.done(mw[2]) && b.open(mw[2]) && b.count() == 2);
    for (n, at) in mw.into_iter().enumerate() {
        a.take(at);
        assert_eq!(a.plan.name, format!("Stare {n}"));
    }
    // Nowe zlecenie zaczyna sie od gotowca, a jego wynik nie rusza starych.
    a.take(3);
    assert_eq!(a.plan, begin(3));
    a.order_duty(5);
    finish(&mut a, true);
    let now = a.deals();
    assert!(now.done(3) && mw.iter().all(|&n| now.0[n] == b.0[n]), "{now:?}");
    assert!(std::fs::read_to_string(a.folder.join("zlecenia.txt")).unwrap().starts_with("90 61 0 "));
    std::fs::remove_dir_all(&a.folder).unwrap();
}
/// Program w zleceniu ma osobny wynik: niczego nie zalicza, nie daje premii i nie rusza wynikow gracza. Gra mowi o tym na poczatku.
#[test]
fn program_nie_zalicza_zlecenia() {
    use elektrownia::pilot::{Program, READY};
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-zlecenia-program");
    let _ = std::fs::remove_dir_all(&a.folder);
    std::fs::create_dir_all(&a.folder).unwrap();
    std::fs::write(a.folder.join("zlecenia.txt"), "61 0 0").unwrap();
    let (was, budget) = (a.deals(), a.deals().budget(CITY));
    a.take(TOWN);
    a.order_duty(5);
    assert!(!a.message.as_ref().unwrap().0.contains("program"));
    a.set_program(Some(Program { on: true, text: READY[1].text[0].into(), own: None }));
    a.order_duty(5);
    assert!(a.message.as_ref().unwrap().0.contains("zlecenia nie zaliczy"), "{:?}", a.message);
    a.run.as_mut().unwrap().plant.run(120.0);
    finish(&mut a, true);
    let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
    assert!(d.piloted && d.score() > 61, "{}", d.score());
    assert!(a.deals() == was && a.deals().budget(CITY) == budget && a.feats().0[TOWN] == d.score());
    assert_eq!(std::fs::read_to_string(a.folder.join("zlecenia.txt")).unwrap(), "61 0 0");
    std::fs::remove_dir_all(&a.folder).unwrap();
}
/// HTR: ekran mowi, ile pradu brakuje i ze winny jest rdzen, a wynik proby powtarza to samo zamiast odsylac do zielonych uwag.
#[test]
fn zlecenie_mowi_czego_brakuje() {
    use elektrownia::plan::Level;
    let mut a = App::new();
    a.folder = std::env::temp_dir().join("elektrownia-zlecenia-prad");
    let _ = std::fs::remove_dir_all(&a.folder);
    idle(&mut a, 1);
    a.take(0);
    let (mw, level, why) = a.forecast();
    assert!(mw == "96 MW" && level == Level::Bad && why.as_ref().is_some_and(|w| w.starts_with("Rdzeń daje za mało ciepła") && w.contains("96 MW")), "{mw} {why:?}");
    // Rdzen dwa razy mocniejszy: teraz nie nadaza turbina.
    let i = a.plan.items.iter_mut().find(|i| i.kind == Kind::Core).unwrap();
    (i.at[1], i.size[1]) = (i.at[1] - 60.0, i.size[1] * 1.3);
    a.check = a.plan.check();
    let (_, level, why) = a.forecast();
    assert!(level == Level::Bad && why.as_ref().is_some_and(|w| w.contains("Rdzeń") && w.contains("Turbina jest za mała")), "{why:?}");
    // Niepelny projekt nie ma przewidywania, a Odbior mowi, czemu nie rusza.
    a.plan.items.retain(|i| i.kind != Kind::Turbine);
    a.check = a.plan.check();
    a.message = None;
    a.try_out();
    assert!(a.forecast().0 == "–" && a.trials.is_none() && a.message.is_some());
    let _ = std::fs::remove_dir_all(&a.folder);
}
/// CANDU z zacietymi pretami: po pierwszej porazce wskazowka, po drugiej gotowa regula.
#[test]
fn odpowiedz_dopiero_po_drugiej_porazce() {
    use elektrownia::trial::Case;
    let mut a = App::new();
    a.folder = std::env::temp_dir().join("elektrownia-zlecenia-prety");
    let _ = std::fs::remove_dir_all(&a.folder);
    idle(&mut a, 1);
    a.take(2);
    for n in 1..=2 {
        assert_eq!(examine(&mut a), [true, true, true, false]);
        a.attempt();
        assert_eq!(a.flunked, n);
    }
    assert!(!Case::Jam.hint().contains("moderator") && Case::Jam.answer().unwrap().contains("wylej moderator"));
    std::fs::remove_dir_all(&a.folder).unwrap();
}
/// Na telefonie Odbior i cena sa na wierzchu: stukniecie zaczyna proby, a liczby otwieraja szuflade.
#[test]
fn telefon_ma_odbior_na_wierzchu() {
    for (w, h) in [(1080.0, 2340.0), (2340.0, 1080.0), (720.0, 1600.0), (1334.0, 750.0)] {
        let mut a = App::new();
        a.folder = std::env::temp_dir().join("elektrownia-zlecenia-telefon");
        a.dpi = if w * h > 2.0e6 { 3.0 } else { 2.0 };
        let show = |a: &mut App| { a.frame(&Input { mouse: [-1.0e6; 2], ..Default::default() }, w, h, 1.0 / 60.0); };
        show(&mut a);
        a.take(2);
        show(&mut a);
        let s = a.scale;
        let at = if w < h { [w - 60.0 * s, 88.0 * s] } else { [w - 220.0 * s, 36.0 * s] };
        a.frame(&Input { mouse: at, pressed: true, ..Default::default() }, w, h, 1.0 / 60.0);
        assert!(a.trials.is_some(), "{w}x{h}");
    }
    let _ = std::fs::remove_dir_all(std::env::temp_dir().join("elektrownia-zlecenia-telefon"));
}
/// Karta zlecenia ma miejsce na nazwe i opis; najwezsza jest na komputerze, bo tam wszystkie stoja w jednym rzedzie.
#[test]
fn karty_zlecen_mieszcza_tekst() {
    use elektrownia::paint::{hex, Paint, Weight};
    // 1920x1080 przy skali 0,75: rzad kart ma 1578 punktow, odstep 12, a pod opis zostaja cztery wiersze.
    let (s, inner) = (0.75, 1590.0 / ORDERS.len() as f32 - 12.0 - 36.0 * 0.75);
    let mut p = Paint::new();
    let both = |t: &'static str| [t.to_string(), elektrownia::tr::table()[t].to_string()];
    for o in &ORDERS {
        for t in both(o.name) {
            let (city, mw) = t.split_once(": ").unwrap();
            assert!(p.width(city, 18.0 * s, Weight::Bold) < inner, "{t}");
            assert!(p.width(mw, 21.0 * s, Weight::Bold) + p.width("  100", 17.0 * s, Weight::Bold) < inner, "{t}");
        }
        for t in both(o.about) {
            let px = 16.5 * s;
            assert!(p.wrap(0.0, 0.0, inner, &t, px, hex(0xFFFFFF)) <= 4.0 * (px * 1.4).round(), "{t}");
        }
    }
}

/// Nagla awaria zwalnia czas, pokazuje przyciski ratunku, a ekipa naprawia to, co wskaze gracz.
#[test]
fn nagla_awaria_na_ekranie() {
    use elektrownia::shift::{Mishap, Place, CHECK, CRISIS};
    // Miejsca dla ekipy sa w lewym panelu, a w BWR pod nimi sa jeszcze zawory i wozy.
    for (n, kind, cure, at, more) in [(CITY, Mishap::Grid, Place::Diesel, [94.0, 591.0], Some([94.0, 651.0])), (3, Mishap::Rupture, Place::Injection, [94.0, 696.0], None)] {
        let mut a = App::new();
        a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-awaria-{n}"));
        let _ = std::fs::remove_dir_all(&a.folder);
        idle(&mut a, 1);
        a.take(n);
        a.order_duty(5);
        let r = a.run.as_mut().unwrap();
        let d = r.shift.take().unwrap();
        r.shift = Some(d.struck(kind, 3.0));
        idle(&mut a, 10);
        let r = a.run.as_ref().unwrap();
        assert!(r.speed == 1.0 && r.shift.as_ref().unwrap().raging().is_some() && a.message.is_some(), "{}", r.speed);
        let press = |a: &mut App, at: [f32; 2]| for i in [Input { pressed: true, left: true, ..Default::default() }, Input { released: true, ..Default::default() }] {
            a.frame(&Input { mouse: at, ..i }, 1600.0, 900.0, 1.0 / 60.0);
        };
        if let Some(v) = more {
            for want in [true, false] { press(&mut a, v); assert_eq!(a.run.as_ref().unwrap().plant.blow, want, "zawory") }
        }
        press(&mut a, at);
        let r = a.run.as_mut().unwrap();
        assert_eq!(r.shift.as_ref().unwrap().team.expect("ekipa jedzie").0, cure);
        let mut d = r.shift.take().unwrap();
        let end = r.plant.time + CHECK + 60.0;
        while r.plant.time < end { r.plant.step(); d.step(&mut r.plant, 0.01) }
        assert!(d.raging().unwrap().fixed.is_some() && r.plant.melted() == 0.0, "{:?}", r.plant.events);
        r.shift = Some(d);
        r.plant.time = 3.0 + CRISIS;
        idle(&mut a, 3);
        let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
        assert!(d.done && d.lesson().is_some() && a.deals().done(n), "{} {:?}", d.score(), d.lines());
        std::fs::remove_dir_all(&a.folder).unwrap();
    }
}

/// Staje jedna pompa: gra zwalnia i mowi ktora, ekipa jedzie z pierwszego przycisku, a dyzur po postoju konczy sie sam i jest zaliczony.
#[test]
fn zepsuta_pompa_na_ekranie() {
    use elektrownia::{plant::Circle, shift::{Place, AFTER, CHECK}};
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-pompa");
    let _ = std::fs::remove_dir_all(&a.folder);
    idle(&mut a, 1);
    a.take(CITY);
    a.order_duty(5);
    let r = a.run.as_mut().unwrap();
    let mut d = r.shift.take().unwrap();
    d.crisis = None;
    r.shift = Some(d.stalled(Circle::Feed, 0.0, 3.0));
    idle(&mut a, 10);
    let number = a.run.as_ref().unwrap().shift.as_ref().unwrap().broken().expect("pompa stoi").number.unwrap();
    assert!(a.run.as_ref().unwrap().speed == 1.0 && a.message.as_ref().unwrap().0.starts_with(&format!("P{number}, pompa zasilająca")), "{:?}", a.message);
    let r = a.run.as_mut().unwrap();
    let mut d = r.shift.take().unwrap();
    assert_eq!(d.places()[0], Place::Pump);
    d.send(Place::Pump, r.plant.time);
    let end = r.plant.time + CHECK + 60.0;
    while r.plant.time < end { r.plant.step(); d.step(&mut r.plant, 0.01) }
    let q = d.stall.clone().unwrap();
    assert!(q.fixed.is_some() && q.stopped.is_some() && d.broken().is_none() && d.scrams == 0 && d.excused());
    assert!(!d.places().contains(&Place::Pump));
    r.shift = Some(d);
    r.plant.time = q.stopped.unwrap() + AFTER;
    idle(&mut a, 3);
    let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
    assert!(d.done && d.spare().is_some() && a.deals().done(CITY), "{} {:?}", d.score(), d.lines());
    std::fs::remove_dir_all(&a.folder).unwrap();
}
