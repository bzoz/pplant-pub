//! Zlecenie od karty w menu, przez odbior i dyzur, do nastepnego zlecenia.
use elektrownia::app::{growth::Start, App, Input};
use elektrownia::order::{begin, blank, cost, growth, later, prior, Book, CITY, ORDERS, TOWN};
use elektrownia::plan::{Fuel, Kind, Plan};
use elektrownia::shift::DAY;

fn idle(a: &mut App, n: usize) {
    for _ in 0..n { a.frame(&Input { mouse: [-1.0e6; 2], ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0); }
}

/// Ustawia wymiary elementu: dno i srodek zostaja, a wal turbiny konczy sie przy generatorze.
fn resize(p: &mut Plan, k: Kind, new: [f32; 2]) {
    let i = p.items.iter_mut().find(|i| i.kind == k).unwrap();
    let [w, h] = [new[0] - i.size[0], new[1] - i.size[1]];
    i.at = if k == Kind::Turbine { [i.at[0] - w, i.at[1] - h / 2.0] } else { [i.at[0] - w / 2.0, i.at[1] - h] };
    i.size = new;
}
/// Maly BWR z gotowca powiekszony do 450 MW.
fn enlarge(a: &mut App) {
    for (k, s) in [(Kind::Core, [60.0, 60.0]), (Kind::Turbine, [120.0, 60.0]), (Kind::Condenser, [140.0, 100.0]), (Kind::Tower, [150.0, 320.0])] { resize(&mut a.plan, k, s) }
    a.check = a.plan.check();
}
/// Pelny gotowiec, ktory ma dosc mocy na zlecenia do 1350 MW.
fn full(a: &mut App, n: usize) {
    a.plan = Plan { name: blank(n).name, ..Plan::ready(ORDERS[n].fuel) };
    a.check = a.plan.check();
}
fn folder(name: &str) -> App {
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&a.folder);
    std::fs::create_dir_all(&a.folder).unwrap();
    a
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

    // Maly gotowiec miesci sie w cenie, ale daje za malo pradu.
    assert!(cost(&a.plan) < a.deals().budget(TOWN) && a.check.output().unwrap().mw < 0.7 * ORDERS[TOWN].mw);
    assert_eq!(examine(&mut a), [false, true]);
    enlarge(&mut a);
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
    assert!(b.0 == Book::load(&score.to_string()).0 && (1.0..100.0).contains(&b.saved(TOWN)) && b.1[TOWN] == cost(&a.plan).ceil() as u32 && (0..ORDERS.len()).all(|n| b.open(n) == (n <= CITY)) && b.budget(0) > ORDERS[0].budget);
    assert!(!a.folder.join("dyzur.txt").exists(), "wynik zlecenia nie jest rekordem zwyklego dyzuru");

    // Gorszy wynik nie psuje lepszego.
    std::fs::write(a.folder.join("zlecenia.txt"), "95 0 0").unwrap();
    a.order_duty(5);
    a.run.as_mut().unwrap().plant.time = DAY - 0.05;
    idle(&mut a, 3);
    assert_eq!(a.deals().0[TOWN], 95);

    // Wyniki odbioru nie przechodza na nastepne zlecenie, a rozebrany rysunek zostaje rozebrany.
    a.take(TOWN);
    examine(&mut a);
    a.take(3);
    assert!(a.trials.is_none() && a.plan == begin(3));
    a.plan.items.clear();
    a.plan.pipes.clear();
    a.take(3);
    assert!(a.plan.items.is_empty());
    // Kazdy ruch mysza zapisuje rysunek, wiec zamkniecie okna nic nie zabiera.
    a.plan.name = "Moje".into();
    a.frame(&Input { mouse: [-1.0e6; 2], released: true, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0);
    let mut b = App::new();
    b.folder = a.folder.clone();
    b.take(3);
    assert_eq!(b.plan.name, "Moje");

    // Inny reaktor niz zamowiony nie przejdzie, a w kazdym zleceniu zamowiony jest ten z gotowca.
    a.set_out(3, Start::Ready);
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

/// Ciag RBMK na zapisie sprzed tych zlecen: noc w Czarnobylu oblewa gotowca, poprawki ja ratuja, a elektrownia przechodzi na 1500 MW.
#[test]
fn rbmk_od_nocy_w_czarnobylu_do_rozbudowy() {
    use elektrownia::{order::cured, trial::Case};
    let at = |mw: f64| ORDERS.iter().position(|o| o.mw == mw).unwrap();
    let (small, big) = (at(1000.0), at(1500.0));
    let mut a = folder("elektrownia-rbmk");
    std::fs::write(a.folder.join("zlecenia.txt"), "90 61 0").unwrap();
    idle(&mut a, 1);
    assert!(a.deals().open(small) && !a.deals().open(big) && prior(big) == Some(small) && later(small) == Some(big) && later(big).is_none());
    a.take(small);
    full(&mut a, small);
    a.plan.equip(Kind::Injection, 0.0);
    a.check = a.plan.check();
    // Brak pelnej obudowy nie zamyka drogi do odbioru.
    assert!(a.refusal().is_none() && !a.check.spec.unwrap().contained);
    let night = |a: &App, c: Case| a.trials.as_ref().unwrap().iter().find(|t| t.case == c).map(|t| (t.done.unwrap().good, t.plant.peak / t.plant.spec.rated));
    for n in 1..=2 {
        assert_eq!(examine(&mut a), [true, true, true, false]);
        a.attempt();
        assert!(a.flunked == n && night(&a, Case::Night).unwrap().1 > 5.0);
    }
    let bare = a.bill().0;
    let core = a.plan.first(Kind::Core).unwrap().id;
    a.plan.item_mut(core).unwrap().blunt = true;
    a.check = a.plan.check();
    assert!((a.bill().0 - bare - cured(a.plan.item(core).unwrap())[1]).abs() < 0.1 && a.bill().0 > bare + 20.0);
    assert_eq!(examine(&mut a), [true; 4]);
    a.order_duty(5);
    finish(&mut a, true);
    let b = a.deals();
    assert!(b.done(small) && b.open(big) && b.0[TOWN] == 90 && b.0[CITY] == 61);

    // Na 1500 MW ten sam przycisk przychodzi pozniej, wiec same prety nie wystarcza.
    a.take(big);
    assert!(a.roots.is_some() && a.bill().0 == 0.0 && a.plan.item(core).unwrap().blunt);
    examine(&mut a);
    assert!(night(&a, Case::Night).unwrap().0 && !night(&a, Case::Late).unwrap().0);
    a.plan.item_mut(core).unwrap().enrich = 2.4;
    a.check = a.plan.check();
    assert!((a.bill().0 - cured(a.plan.item(core).unwrap())[2]).abs() < 0.1 && a.bill().0 > 50.0);
    examine(&mut a);
    assert!(night(&a, Case::Night).unwrap().0 && night(&a, Case::Late).unwrap().0);
    // Mocy dalej brakuje: poprawki to nie wszystko.
    assert!(!a.trials.as_ref().unwrap()[0].done.unwrap().good);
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
    // Bez zapisanej elektrowni zostaje wybor jak dotad: gotowiec albo pusta kartka, a rysunek czeka.
    assert!(mw.iter().all(|&n| a.own(n).is_none()) && a.roots.is_none());
    a.set_out(mw[1], Start::Own);
    assert!(a.plan == begin(mw[1]) && a.roots.is_none() && a.bill() == (cost(&a.plan), b.budget(mw[1])));
    // Poprzedni rysunek lezy na liscie projektow.
    assert!(texts(&a.folder).iter().any(|t| t.contains("Stare 1")));
    a.set_out(mw[1], Start::Blank);
    assert_eq!(a.plan, blank(mw[1]));
    // Nowe zlecenie zaczyna sie od gotowca, a jego wynik nie rusza starych.
    a.take(3);
    assert_eq!(a.plan, begin(3));
    full(&mut a, 3);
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
    enlarge(&mut a);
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
/// PWR: ekran mowi, ile pradu brakuje i ze winny jest rdzen, a wynik proby powtarza to samo zamiast odsylac do zielonych uwag.
#[test]
fn zlecenie_mowi_czego_brakuje() {
    use elektrownia::plan::Level;
    let mut a = App::new();
    a.folder = std::env::temp_dir().join("elektrownia-zlecenia-prad");
    let _ = std::fs::remove_dir_all(&a.folder);
    idle(&mut a, 1);
    a.take(3);
    let (mw, level, why) = a.forecast();
    assert!(mw == "583 MW" && level == Level::Bad && why.as_ref().is_some_and(|w| w.starts_with("Rdzeń daje za mało ciepła") && w.contains("583 MW")), "{mw} {why:?}");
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
    full(&mut a, 2);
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
/// Karta zlecenia ma miejsce na nazwe z wynikiem i na dwa wiersze opisu.
#[test]
fn karty_zlecen_mieszcza_tekst() {
    use elektrownia::paint::{hex, Paint, Weight};
    // 1920x1080 przy skali 0,75: karta ma 400 punktow, po 24 z bokow zostaja puste.
    let (s, inner) = (0.75, 352.0 * 0.75);
    let mut p = Paint::new();
    let both = |t: &'static str| [t.to_string(), elektrownia::tr::table()[t].to_string()];
    for o in &ORDERS {
        for t in both(o.name) {
            assert!(p.width(&t, 21.0 * s, Weight::Bold) + p.width("  100", 17.0 * s, Weight::Bold) < inner, "{t}");
        }
        for t in both(o.about) {
            let px = 16.5 * s;
            assert!(p.wrap(0.0, 0.0, inner, &t, px, hex(0xFFFFFF)) <= 2.0 * (px * 1.4).round(), "{t}");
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
        full(&mut a, n);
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
    full(&mut a, CITY);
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

/// Teksty wszystkich plikow gracza.
fn texts(f: &std::path::Path) -> Vec<String> {
    std::fs::read_dir(f).unwrap().filter_map(|f| std::fs::read_to_string(f.ok()?.path()).ok()).collect()
}
/// Miasteczko zaliczone na 450 MW: ta elektrownia przechodzi do zlecenia na 1350 MW ze wszystkimi czesciami, a placi sie za roznice.
#[test]
fn wlasna_elektrownia_przechodzi_dalej() {
    let mut a = folder("elektrownia-rozbudowa");
    idle(&mut a, 1);
    a.take(TOWN);
    enlarge(&mut a);
    a.plan.equip(Kind::Battery, 0.0);
    a.check = a.plan.check();
    let mine = a.plan.clone();
    // Porazka na dyzurze niczego nie zapisuje.
    a.order_duty(5);
    finish(&mut a, false);
    assert!(a.built(TOWN).is_none() && a.own(CITY).is_none());
    a.order_duty(5);
    finish(&mut a, true);
    assert!(a.deals().done(TOWN));
    let b = a.built(TOWN).expect("zapisana elektrownia");
    assert!(b.plan.items == mine.items && b.plan.pipes == mine.pipes && b.from.is_none());
    // Po dyzurze w menu czeka strona zlecenia.
    a.menu = true;
    idle(&mut a, 2);
    assert_eq!(a.offer, Some(TOWN));

    a.take(CITY);
    assert!(a.order == Some(CITY) && a.offer.is_none() && a.plan.name == blank(CITY).name);
    assert!(a.plan.items == mine.items && a.plan.pipes == mine.pipes, "nic nie zniknelo");
    assert_eq!(a.bill(), (0.0, a.deals().grow(CITY)));
    assert!(a.deals().grow(CITY) > ORDERS[CITY].grow, "premia dziala tez w rozbudowie");
    // Samo przesuwanie i usuwanie nie zmienia rachunku.
    for i in &mut a.plan.items { i.at[0] += 40.0 }
    a.plan.items.retain(|i| i.kind != Kind::Battery);
    assert_eq!(a.bill().0, 0.0);
    // Placi sie dokladnie za nowe i wieksze czesci.
    let core = |p: &Plan| elektrownia::order::worth(p, p.first(Kind::Core).unwrap());
    let old = core(&a.plan);
    resize(&mut a.plan, Kind::Core, [90.0, 80.0]);
    a.plan.equip(Kind::Injection, 0.0);
    a.check = a.plan.check();
    let want = core(&a.plan) - old + elektrownia::order::fresh(Kind::Injection, ORDERS[CITY].fuel);
    assert!((a.bill().0 - want).abs() < 0.1 && a.bill().0 == growth(&mine, &a.plan), "{} {want}", a.bill().0);
    let ids: Vec<u32> = mine.items.iter().filter(|i| i.kind != Kind::Battery).map(|i| i.id).collect();
    assert!(ids.iter().all(|&id| a.plan.item(id).is_some()));

    // Po ponownym otwarciu gry zostaje i rysunek, i to, z czego rosnie.
    let (plan, bill) = (a.plan.clone(), a.bill());
    a.open(Plan::preset(elektrownia::plan::Fuel::Pwr));
    assert!(a.roots.is_none());
    let mut c = App::new();
    c.folder = a.folder.clone();
    idle(&mut c, 1);
    c.take(CITY);
    assert!(c.plan == plan && c.bill() == bill && c.roots.is_some());
    // Gotowiec to druga droga: placi sie za calosc, a rozbudowa trafia na liste projektow.
    c.set_out(CITY, Start::Ready);
    assert!(c.plan == begin(CITY) && c.roots.is_none() && c.bill() == (cost(&c.plan), c.deals().budget(CITY)));
    assert!(texts(&c.folder).iter().filter_map(|t| t.strip_prefix("null\n")).any(|t| Plan::load(t).is_ok_and(|p| p.items == plan.items)));
    c.set_out(CITY, Start::Own);
    assert!(c.plan.items == mine.items && c.bill().0 == 0.0);

    // Drugie zlecenie w ciagu pamieta, z czego uroslo, i oddaje swoja elektrownie trzeciemu.
    c.plan = plan.clone();
    c.check = c.plan.check();
    c.order_duty(5);
    finish(&mut c, true);
    let score = c.run.as_ref().unwrap().shift.as_ref().unwrap().score();
    if score >= 60 {
        let b = c.built(CITY).unwrap();
        assert!(b.plan.items == plan.items && b.from.unwrap().items == mine.items);
        let top = later(CITY).unwrap();
        c.take(top);
        assert!(prior(top) == Some(CITY) && c.plan.items == plan.items);
    } else { panic!("{score}") }

    // Ponowne zaliczenie: wygrywa ostatnia elektrownia, a rozpoczeta rozbudowa dalej liczy sie od starej.
    let top = later(CITY).unwrap();
    c.plan.items[0].at[0] += 10.0;
    c.take(TOWN);
    c.plan.items.retain(|i| i.kind != Kind::Battery);
    c.check = c.plan.check();
    c.order_duty(5);
    finish(&mut c, true);
    assert!(c.built(TOWN).unwrap().plan.first(Kind::Battery).is_none());
    c.take(top);
    assert!(c.roots.as_ref().unwrap().items == plan.items);
    std::fs::remove_dir_all(&a.folder).unwrap();
}
/// Strona zlecenia: karta ja otwiera, a kazdy przycisk robi to, co mowi. Na komputerze i na telefonie w obu polozeniach.
#[test]
fn strona_zlecenia_daje_wybor() {
    for (at, (w, h, dpi)) in [(1600.0, 900.0, 1.0), (1080.0, 2340.0, 3.0), (2340.0, 1080.0, 3.0), (720.0, 1600.0, 2.0)].into_iter().enumerate() {
        let mut a = folder(&format!("elektrownia-strona-{at}"));
        a.dpi = dpi;
        let show = |a: &mut App| for _ in 0..3 { a.frame(&Input { mouse: [-1.0e6; 2], ..Default::default() }, w, h, 1.0 / 60.0); };
        show(&mut a);
        a.take(TOWN);
        enlarge(&mut a);
        a.order_duty(5);
        let r = a.run.as_mut().unwrap();
        r.shift.as_mut().unwrap().fixed = Some(0.0);
        r.plant.time = DAY - 0.05;
        show(&mut a);
        let roll = |a: &mut App| { a.frame(&Input { mouse: [w / 2.0, h / 2.0], wheel: -3.0, ..Default::default() }, w, h, 1.0 / 60.0); show(a); };
        // Stuka po calej stronie, az ktorys przycisk zrobi to, na co czeka.
        let hunt = |a: &mut App, what: &str, done: &dyn Fn(&App) -> bool| {
            for page in 0..3 {
                let mut y = 72.0 * a.scale;
                while y < h {
                    for x in [0.12, 0.22, 0.4, 0.6, 0.78] {
                        let (offer, menu) = (a.offer, a.menu);
                        a.frame(&Input { mouse: [x * w, y], pressed: true, left: true, ..Default::default() }, w, h, 1.0 / 60.0);
                        a.frame(&Input { mouse: [x * w, y], released: true, ..Default::default() }, w, h, 1.0 / 60.0);
                        if done(a) { return }
                        // To byl inny przycisk: wroc na te sama strone.
                        if a.offer != offer || a.menu != menu { (a.offer, a.menu) = (offer, menu); a.run = None; show(a); for _ in 0..page { roll(a) } }
                    }
                    y += 12.0 * a.scale;
                }
                // Dalszy ciag strony jest nizej.
                roll(a);
            }
            panic!("{w}x{h}: nie ma przycisku {what}");
        };
        let turn = |a: &mut App| { a.menu = true; a.offer = Some(CITY); show(a); };
        // Widok 3D: przycisk stoi przy ocenie dyzuru i na stronie zlecenia.
        let seek = |a: &mut App, x: f32| {
            // Wyzej jest pasek, a na nim przelacznik, ktory konczy dyzur.
            let mut y = 72.0 * a.scale;
            while y < h && a.visit.is_none() {
                for end in [false, true] { a.frame(&Input { mouse: [x * w, y], pressed: !end, left: !end, released: end, ..Default::default() }, w, h, 1.0 / 60.0); }
                y += 12.0 * a.scale;
            }
            a.visit.take()
        };
        let there = Some("vr/?plik=zlecenie-1-zaliczone.txt&pl".to_string());
        a.solid = true;
        assert_eq!(seek(&mut a, 0.5), there, "{w}x{h}: ocena");
        a.solid = false;
        assert_eq!(seek(&mut a, 0.5), None, "{w}x{h}: ocena w programie bez strony 3D");
        (a.solid, a.run) = (true, None);
        (a.menu, a.offer) = (true, Some(TOWN));
        show(&mut a);
        assert_eq!(seek(&mut a, if h > w { 0.5 } else if dpi > 1.0 { 0.9 } else { 0.8 }), there, "{w}x{h}: strona zlecenia");
        a.solid = false;
        turn(&mut a);
        hunt(&mut a, "rozbuduj", &|a| !a.menu && a.order == Some(CITY) && a.roots.is_some());
        turn(&mut a);
        hunt(&mut a, "gotowiec", &|a| !a.menu && a.order == Some(CITY) && a.roots.is_none() && !a.plan.items.is_empty());
        turn(&mut a);
        hunt(&mut a, "pusta kartka", &|a| !a.menu && a.order == Some(CITY) && a.plan.items.is_empty());
        turn(&mut a);
        hunt(&mut a, "wroc", &|a| a.menu && a.offer.is_none());
        std::fs::remove_dir_all(&a.folder).unwrap();
    }
}

/// Za mala chlodnia: pasek nie mowi "0 MW", tylko ile pradu elektrownia da na mniejszej mocy, i tyle naprawde daje.
#[test]
fn prognoza_ze_slaba_proznia_to_nie_zero() {
    use elektrownia::plan::Kind;
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-slaba-proznia");
    a.take(CITY);
    a.plan = Plan::ready(Fuel::Bwr);
    for i in a.plan.items.iter_mut().filter(|i| i.kind == Kind::Tower) { i.size[0] *= 0.6 }
    a.check = a.plan.check();
    let held = a.check.held();
    let (text, _, why) = a.forecast();
    assert!(a.check.output().unwrap().mw == 0.0 && held > 700.0 && text == format!("{held:.0} MW") && why.unwrap().contains("mniejszej mocy"), "{held} {text}");
    let mut p = a.check.plant().unwrap();
    p.target = 0.6;
    p.run(1200.0);
    while p.electric < held - 3.0 && p.target < 1.0 { p.target += 0.01; p.run(120.0) }
    p.run(3000.0);
    assert!(p.turbine_on && (p.electric / held - 1.0).abs() < 0.03, "{held} {} {}", p.electric, p.back());
}
