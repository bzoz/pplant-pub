//! Zlecenie od karty w menu, przez odbior i dyzur, do nastepnego zlecenia.
use elektrownia::app::{App, Input};
use elektrownia::order::{begin, cost, Book, CITY, ORDERS};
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
fn examine(a: &mut App) -> Vec<bool> {
    a.try_out();
    while a.trials.as_ref().unwrap().iter().any(|t| t.done.is_none()) { a.attempt() }
    a.trials.as_ref().unwrap().iter().map(|t| t.done.unwrap().good).collect()
}

#[test]
fn zlecenie_od_karty_do_premii() {
    let mut a = App::new();
    a.folder = std::env::temp_dir().join("elektrownia-zlecenia");
    let _ = std::fs::remove_dir_all(&a.folder);
    idle(&mut a, 1);
    a.take(0);
    assert!(a.order == Some(0) && !a.menu && a.plan == begin(0));

    // Gotowiec daje dosc pradu, ale jest za drogi.
    assert!(cost(&a.plan) > a.deals().budget(0));
    shrink(&mut a.plan);
    a.check = a.plan.check();
    let good = examine(&mut a);
    assert!(good.iter().all(|g| *g) && cost(&a.plan) <= a.deals().budget(0), "{good:?} {} {:?}", cost(&a.plan), a.check.notes);
    idle(&mut a, 2);

    // Wyjscie do innego projektu i powrot: rysunek zostaje, ale poza zleceniem nie obowiazuje.
    let mine = a.plan.clone();
    a.open(Plan::preset(elektrownia::plan::Fuel::Pwr));
    assert!(a.order.is_none());
    a.take(0);
    assert_eq!(a.plan, mine);

    a.order_duty(5);
    let r = a.run.as_ref().expect("dyzur");
    let d = r.shift.as_ref().unwrap();
    assert!(d.full == ORDERS[0].mw && (r.plant.target * r.plant.electric - 450.0).abs() < 1.0, "{} {}", r.plant.target, r.plant.electric);
    a.run.as_mut().unwrap().plant.time = DAY - 0.05;
    idle(&mut a, 3);
    let score = a.run.as_ref().unwrap().shift.as_ref().unwrap().score();
    assert!(score >= 60, "{score}");
    let b = a.deals();
    assert!(b == Book([score, 0, 0, 0, 0]) && b.open(1) && b.open(CITY) && !b.open(4) && b.budget(1) > ORDERS[1].budget);
    assert!(!a.folder.join("dyzur.txt").exists(), "wynik zlecenia nie jest rekordem zwyklego dyzuru");

    // Gorszy wynik nie psuje lepszego.
    std::fs::write(a.folder.join("zlecenia.txt"), "95 0 0").unwrap();
    a.order_duty(5);
    a.run.as_mut().unwrap().plant.time = DAY - 0.05;
    idle(&mut a, 3);
    assert_eq!(a.deals().0[0], 95);

    // Wyniki odbioru nie przechodza na nastepne zlecenie, a rysunek bez rdzenia wraca do gotowca.
    a.take(0);
    examine(&mut a);
    a.take(1);
    assert!(a.trials.is_none() && a.plan == begin(1));
    a.plan.items.clear();
    a.take(1);
    assert_eq!(a.plan, begin(1));
    // Kazdy ruch mysza zapisuje rysunek, wiec zamkniecie okna nic nie zabiera.
    a.plan.name = "Moje".into();
    a.frame(&Input { mouse: [-1.0e6; 2], released: true, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0);
    let mut b = App::new();
    b.folder = a.folder.clone();
    b.take(1);
    assert_eq!(b.plan.name, "Moje");

    // Inny reaktor niz zamowiony nie przejdzie, a w kazdym zleceniu zamowiony jest ten z gotowca.
    for n in 0..ORDERS.len() {
        a.take(n);
        assert!(a.refusal().is_none(), "{n}");
        a.plan = begin(if ORDERS[n].fuel == ORDERS[0].fuel { 1 } else { 0 });
        a.check = a.plan.check();
        assert!(a.refusal().is_some_and(|w| w.contains("inny rodzaj")), "{n}");
    }

    // Zwykly projekt po zleceniu ma zwykle proby.
    a.open(begin(0));
    a.try_out();
    assert_eq!(a.trials.as_ref().unwrap().len(), 5);
    std::fs::remove_dir_all(&a.folder).unwrap();
}

/// Gracz z czasow, gdy zlecenia byly trzy i wszystkie na BWR: wyniki i rysunki zostaja przy swoich miastach.
#[test]
fn stary_zapis_otwiera_te_same_zlecenia() {
    let mut a = App::new();
    a.folder = std::env::temp_dir().join("elektrownia-stare-zlecenia");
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
    a.take(1);
    assert_eq!(a.plan, begin(1));
    a.order_duty(5);
    a.run.as_mut().unwrap().plant.time = DAY - 0.05;
    idle(&mut a, 3);
    let now = a.deals();
    assert!(now.done(1) && mw.iter().all(|&n| now.0[n] == b.0[n]), "{now:?}");
    assert!(std::fs::read_to_string(a.folder.join("zlecenia.txt")).unwrap().starts_with("90 61 0 "));
    std::fs::remove_dir_all(&a.folder).unwrap();
}
/// Karta zlecenia ma miejsce na nazwe z wynikiem i dwa wiersze opisu; najwezsza jest na komputerze.
#[test]
fn karty_zlecen_mieszcza_tekst() {
    use elektrownia::paint::{hex, Paint, Weight};
    // 1920x1080: piec kart po 300 punktow przy skali 0,75.
    let (s, inner) = (0.75, 300.0 - 48.0 * 0.75);
    let mut p = Paint::new();
    let mut all: Vec<(&str, bool)> = vec![];
    for o in &ORDERS { for (t, name) in [(o.name, true), (o.about, false)] { all.extend([(t, name), (elektrownia::tr::table()[t].as_str(), name)]) } }
    for (t, name) in all {
        if name {
            assert!(p.width(t, 21.0 * s, Weight::Bold) + p.width("  100", 17.0 * s, Weight::Bold) < inner, "{t}");
        } else {
            let px = 16.5 * s;
            assert!(p.wrap(0.0, 0.0, inner, t, px, hex(0xFFFFFF)) <= 2.0 * (px * 1.4).round(), "{t}");
        }
    }
}
