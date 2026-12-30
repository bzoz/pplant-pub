//! Proby awarii przechodzone przez gracza: ta sama awaria i ten sam sedzia co w przebiegu automatycznym, zapis wynikow i brak drog na skroty.
use elektrownia::app::{App, Input, Key};
use elektrownia::order::begin;
use elektrownia::plan::{Fuel, Kind, Plan};
use elektrownia::plant::Plant;
use elektrownia::trial::Case;

fn game(name: &str) -> App {
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-proby-{name}"));
    let _ = std::fs::remove_dir_all(&a.folder);
    a
}
fn frame(a: &mut App, i: Input) {
    a.frame(&Input { mouse: [-1.0e6; 2], ..i }, 1920.0, 1080.0, 1.0 / 60.0);
}
/// Zwykly projekt albo zlecenie: zaciete prety sprawdza tylko zlecenie na CANDU.
fn set(a: &mut App, plan: Plan, case: Case) {
    if case == Case::Jam { a.take(2) } else { a.open(plan) }
}
/// Liczy tylko te probe, o ktora chodzi, zeby test nie czekal na reszte.
fn list(a: &mut App, case: Case) -> usize {
    a.try_out();
    let all = a.trials.as_mut().unwrap();
    let n = all.iter().position(|t| t.case == case).unwrap();
    while all[n].done.is_none() { all[n].go(2.0) }
    n
}
fn good(a: &App, n: usize) -> bool { a.trials.as_ref().unwrap()[n].done.unwrap().good }
/// Przechodzi probe do oceny; `act` co klatke steruje elektrownia. Zwraca wynik i ile sekund prawdziwego czasu to trwalo.
fn play(a: &mut App, act: impl Fn(&mut Plant)) -> (bool, f32) {
    let from = a.time;
    for _ in 0..60 * 600 {
        act(&mut a.run.as_mut().unwrap().plant);
        frame(a, Input::default());
        let e = a.run.as_ref().unwrap().exam.as_ref().unwrap();
        if e.graded { return (e.done.unwrap().good, a.time - from) }
    }
    panic!("proba sie nie konczy")
}
fn idle(_: &mut Plant) {}
/// Rozsadny gracz w BWR i RBMK: od razu otwiera zawory i wzywa wozy.
fn soak(p: &mut Plant) { (p.blow, p.trucks) = (true, true) }
fn leave(a: &mut App) {
    a.run = None;
    frame(a, Input::default());
}

/// Bez ruchu gracza wychodzi co do joty to samo, co w przebiegu automatycznym, takze moment stopienia.
#[test]
fn bezczynny_gracz_to_przebieg_automatyczny() {
    std::thread::scope(|s| for (name, plan, case) in [("bwr", Plan::preset(Fuel::Bwr), Case::Pumps), ("pwr", Plan::preset(Fuel::Pwr), Case::Pumps), ("candu", begin(2), Case::Jam), ("fala", Plan::preset(Fuel::Bwr), Case::Wave)] {
        s.spawn(move || {
            let mut a = game(&format!("bez-{name}"));
            set(&mut a, plan, case);
            let n = list(&mut a, case);
            let t = &a.trials.as_ref().unwrap()[n];
            let (done, dry, tight) = (t.done.unwrap(), t.judge.dry, t.judge.tight);
            assert!(!done.good, "{name}");
            a.go_solo(n);
            assert!(!play(&mut a, idle).0);
            let e = a.run.as_ref().unwrap().exam.as_ref().unwrap();
            assert_eq!((e.done.unwrap(), e.judge.dry, e.judge.tight), (done, dry, tight), "{name}");
            leave(&mut a);
            assert!(!a.hands[n] && !a.folder.join("proby-reczne.txt").exists());
        });
    });
}

/// Projekty, ktore same nie przechodza, ratuje rozsadny gracz. Zly ruch nadal konczy sie porazka.
#[test]
fn gracz_ratuje_to_czego_automat_nie_umie() {
    fn bypass(p: &mut Plant) { (p.bypass_auto, p.bypass_set) = (false, 1.0) }
    fn dump(p: &mut Plant) { if !p.bath.open { p.dump() } }
    fn valves(p: &mut Plant) { p.blow = true }
    let all: [(&str, Plan, Case, fn(&mut Plant), fn(&mut Plant)); 4] = [
        ("bwr", Plan::preset(Fuel::Bwr), Case::Wave, soak, valves),
        ("rbmk", begin(4), Case::Wave, soak, |p| p.trucks = true),
        ("pwr", begin(3), Case::Pumps, bypass, |p| p.hatch = true),
        ("candu", begin(2), Case::Jam, dump, |p| (p.bypass_auto, p.bypass_set) = (false, 1.0)),
    ];
    std::thread::scope(|s| for (name, plan, case, wise, poor) in all {
        s.spawn(move || {
            let mut a = game(&format!("ratuje-{name}"));
            set(&mut a, plan, case);
            let n = list(&mut a, case);
            assert!(!good(&a, n), "{name}: automat i tak zdaje");
            a.go_solo(n);
            let (bad, long) = play(&mut a, poor);
            assert!(!bad, "{name}: zly ruch wystarczyl");
            a.once_more();
            let (ok, time) = play(&mut a, wise);
            println!("{name}: zly {long:.0} s, dobry {time:.0} s");
            assert!(ok, "{name}");
            // Wiele godzin modelu mija w kilka minut.
            assert!(time < 240.0 && long < 300.0, "{name}: {time} {long}");
            leave(&mut a);
            assert!(a.hands[n] && !good(&a, n), "{name}");
        });
    });
}

/// Zolty przycisk „Przejdz sam” jest tylko tam, gdzie gracz naprawde moze wygrac: robot naciska to samo, co gra sprawdzila w tle,
/// i kazda taka probe przechodzi recznie. Tam, gdzie sie nie da, przycisk nie zacheca.
#[test]
fn zolty_przycisk_nie_oszukuje() {
    let plans = [("bwr", Plan::preset(Fuel::Bwr)), ("pwr", Plan::preset(Fuel::Pwr)), ("rbmk", Plan::preset(Fuel::Rbmk)), ("candu", Plan::preset(Fuel::Heavy))]
        .into_iter().map(|(n, p)| (n.to_string(), p)).chain((0..10).map(|n| (format!("zlecenie-{n}"), begin(n))));
    let (lit, dull) = (std::sync::Mutex::new(vec![]), std::sync::Mutex::new(vec![]));
    std::thread::scope(|s| for (name, plan) in plans {
        let (lit, dull) = (&lit, &dull);
        s.spawn(move || {
            let mut a = game(&format!("zolty-{name}"));
            // Zlecenie ma wlasne proby, na przyklad zaciete prety w CANDU.
            match name.strip_prefix("zlecenie-") { Some(n) => a.take(n.parse().unwrap()), None => a.open(plan) }
            a.try_out();
            let Some(all) = a.trials.as_mut() else { return };
            for t in all.iter_mut() { while t.done.is_none() || t.doubted() { t.think(20.0) } }
            for n in 0..a.trials.as_ref().unwrap().len() {
                let t = &a.trials.as_ref().unwrap()[n];
                if t.done.unwrap().good || !t.case.hands(&t.plant.spec) { continue }
                let what = format!("{name}: {:?}", t.case);
                if t.saved() != Some(true) { dull.lock().unwrap().push(what); continue }
                let way = t.savior.as_ref().unwrap().way.unwrap();
                a.go_solo(n);
                assert!(play(&mut a, |p| way.act(p)).0, "{what}: {way:?} nie wystarczylo");
                leave(&mut a);
                lit.lock().unwrap().push(format!("{what} {way:?}"));
            }
        });
    });
    let (mut lit, mut dull) = (lit.into_inner().unwrap(), dull.into_inner().unwrap());
    (lit.sort(), dull.sort());
    println!("da sie: {lit:#?}\nnie da sie: {dull:#?}");
    assert!(lit.len() > 3 && dull.iter().any(|w| w == "bwr: Pumps"));
}

/// Wynik zostaje po ponownym uruchomieniu, znika po zmianie projektu, a cofniecie zmiany go przywraca.
#[test]
fn wynik_nalezy_do_projektu() {
    let mut a = game("zapis");
    let plan = Plan::preset(Fuel::Pwr);
    a.open(plan.clone());
    let n = list(&mut a, Case::Pumps);
    a.go_solo(n);
    // Regula dodana w czasie proby pomaga w niej, ale do projektu nie wchodzi.
    a.plan.rules = Some((Fuel::Pwr, vec![]));
    a.check = a.plan.check();
    assert!(play(&mut a, |p| (p.bypass_auto, p.bypass_set) = (false, 1.0)).0);
    leave(&mut a);
    assert!(a.plan == plan && a.hands[n]);

    let mut b = App::new();
    b.folder = a.folder.clone();
    b.open(Plan { name: "Inna nazwa".into(), ..plan.clone() });
    b.try_out();
    assert!(b.hands[n], "nowe uruchomienie gry");
    let mut other = plan.clone();
    let id = other.first(Kind::Turbine).unwrap().id;
    other.item_mut(id).unwrap().size[0] += 20.0;
    b.open(other);
    b.try_out();
    assert!(!b.hands[n], "zmieniony projekt");
    b.open(plan);
    b.try_out();
    assert!(b.hands[n], "cofnieta zmiana");
    // Zepsuty plik to brak wynikow, a nie koniec gry.
    std::fs::write(b.folder.join("proby-reczne.txt"), "zepsute").unwrap();
    b.try_out();
    assert!(!b.hands[n]);
}

/// Zadna droga na skroty nie daje zaliczenia.
#[test]
fn nie_ma_drogi_na_skroty() {
    let mut a = game("skroty");
    a.open(Plan::preset(Fuel::Bwr));
    let n = list(&mut a, Case::Pumps);
    a.go_solo(n);
    // Pauza: czas proby stoi razem z elektrownia.
    a.run.as_mut().unwrap().paused = true;
    for _ in 0..300 { frame(&mut a, Input::default()) }
    let r = a.run.as_ref().unwrap();
    assert!(r.plant.time == 0.0 && !r.exam.as_ref().unwrap().graded);
    // Zepsutego wtrysku i pomp nie da sie wlaczyc, a miesiaca nie da sie przeskoczyc.
    assert!(!r.calm());
    a.run.as_mut().unwrap().paused = false;
    assert!(!play(&mut a, |p| { (p.injection_ok, p.feed_on) = (true, true); for n in 0..p.pumps.len() { if !p.running(n) { p.press(n) } } }).0);
    assert!(a.run.as_ref().unwrap().plant.injection < 1.0);
    leave(&mut a);
    assert!(!a.hands[n]);

    // Zwykla praca po wyjsciu z proby nie jest proba, a inny projekt nie dziedziczy listy.
    a.go_solo(n);
    a.start();
    frame(&mut a, Input::default());
    assert!(a.run.as_ref().unwrap().exam.is_none() && a.solo.is_none());
    a.run = None;
    a.open(Plan::preset(Fuel::Bwr));
    let n = list(&mut a, Case::Pumps);
    a.go_solo(n);
    a.open(Plan::preset(Fuel::Pwr));
    frame(&mut a, Input::default());
    assert!(a.trials.is_none() && a.solo.is_none() && a.plan == Plan::preset(Fuel::Pwr));

    // Najgorsza proba: nic nie dolewa wody, wozy tez nie.
    a.open(Plan::preset(Fuel::Bwr));
    let n = list(&mut a, Case::Worst);
    a.go_solo(n);
    for _ in 0..1200 { soak(&mut a.run.as_mut().unwrap().plant); frame(&mut a, Input::default()) }
    let p = &a.run.as_ref().unwrap().plant;
    assert!(!p.trucks && p.hosed == 0.0 && p.time > 60.0);
}

/// Tempo dobiera gra, dopoki gracz nie wybierze wlasnego.
#[test]
fn gracz_moze_wybrac_tempo() {
    let mut a = game("tempo");
    a.open(Plan::preset(Fuel::Bwr));
    let n = list(&mut a, Case::Grid);
    assert!(good(&a, n));
    a.go_solo(n);
    let fast = (0..60 * 60).position(|_| { frame(&mut a, Input::default()); a.run.as_ref().unwrap().speed == 600.0 });
    assert!(fast.is_some_and(|n| n > 60 * 5), "{fast:?}");
    frame(&mut a, Input { keys: vec![Key::Two.into()], ..Default::default() });
    for _ in 0..30 { frame(&mut a, Input::default()) }
    assert_eq!(a.run.as_ref().unwrap().speed, 10.0);
}
