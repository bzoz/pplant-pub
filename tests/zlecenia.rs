//! Zlecenie od karty w menu, przez odbior i dyzur, do nastepnego zlecenia.
use elektrownia::app::{App, Input};
use elektrownia::order::{begin, cost, Book, ORDERS};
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
    assert!(b == Book([score, 0, 0]) && b.open(1) && !b.open(2) && b.budget(1) > ORDERS[1].budget);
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

    // Zwykly projekt po zleceniu ma zwykle proby.
    a.open(begin(0));
    a.try_out();
    assert_eq!(a.trials.as_ref().unwrap().len(), 5);
    std::fs::remove_dir_all(&a.folder).unwrap();
}
