//! Robot przechodzi wszystkie lekcje, klikajac tylko to, co samouczek podswietla.
use elektrownia::app::{App, Input, Tool};
use elektrownia::lesson::{find, Goal, COURSES, ORDER};
use elektrownia::plan::{Kind, Role};
use elektrownia::plant::bench::{BOIL, COLD, FLOW, HOT, PRESS, PUMP, RODS, SIZE, VOID, WATER, WIDE};
use elektrownia::tr::{english, table};

/// Ekrany, na ktorych robot gra: komputer z mysza i telefon z palcem, pionowo i poziomo.
const SCREENS: [(&str, f32, f32, f32); 4] = [("mysz", 1600.0, 900.0, 1.0), ("pion", 1170.0, 2340.0, 3.0), ("poziom", 2532.0, 1170.0, 3.0), ("laptop", 1280.0, 720.0, 1.0)];

struct Bot {
    a: App,
    w: f32,
    h: f32,
    touch: bool,
}

impl std::ops::Deref for Bot {
    type Target = App;
    fn deref(&self) -> &App { &self.a }
}
impl std::ops::DerefMut for Bot {
    fn deref_mut(&mut self) -> &mut App { &mut self.a }
}

fn frames(b: &mut Bot, n: usize) {
    for _ in 0..n { b.a.frame(&Input { touch: b.touch, mouse: [-1.0e6; 2], ..Default::default() }, b.w, b.h, 1.0 / 60.0); }
}
fn click(b: &mut Bot, at: [f32; 2]) {
    let t = b.touch;
    b.a.frame(&Input { mouse: at, pressed: true, left: true, touch: t, ..Default::default() }, b.w, b.h, 1.0 / 60.0);
    b.a.frame(&Input { mouse: at, released: true, touch: t, tap: t, ..Default::default() }, b.w, b.h, 1.0 / 60.0);
    frames(b, 2);
}
fn place(b: &Bot, p: [f32; 2]) -> [f32; 2] {
    b.a.screen(p, b.w, b.h)
}
/// Miejsce podswietlonej kontrolki. Na telefonie moze najpierw trzeba wysunac panel, w ktorym jest.
fn lit(b: &mut Bot, what: &str) -> [f32; 4] {
    for _ in 0..2 {
        let r = b.spot.unwrap_or_else(|| panic!("{what}: nic nie jest podswietlone"));
        assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= b.w && r[1] + r[3] <= b.h, "{what}: poza ekranem {r:?}");
        // Przycisk panelu lezy w dolnym pasku, a przyciski z paska dzialaja od razu.
        // W warsztacie suwaki sa od razu na ekranie.
        if !b.touch || b.drawn() || b.run.as_ref().is_some_and(|r| r.bench.is_some()) { return r }
        click(b, [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]);
        if !b.drawn() { return [0.0; 4] }
        frames(b, 3);
    }
    b.spot.unwrap_or_else(|| panic!("{what}: w panelu nic nie jest podswietlone"))
}
fn spot(b: &mut Bot, what: &str) {
    let r = lit(b, what);
    if r[2] > 0.0 { click(b, [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]) }
}

fn app(n: usize, tag: &str, (_, w, h, dpi): (&str, f32, f32, f32)) -> Bot {
    let mut a = App::new();
    a.dpi = dpi;
    a.folder = std::env::temp_dir().join(format!("elektrownia-lekcja-{tag}-{n}"));
    let _ = std::fs::remove_dir_all(&a.folder);
    a.learn(n);
    let mut b = Bot { a, w, h, touch: dpi > 1.0 };
    frames(&mut b, 3);
    b
}

/// Karta miesci sie na ekranie, a to, co trzeba kliknac na rysunku, nie lezy pod nia.
fn clear(b: &Bot, what: &str) {
    let l = b.lesson.as_ref().unwrap();
    let c = l.card;
    let bar = if b.touch { b.dpi * 0.75 * 72.0 } else { 0.0 };
    assert!(c[0] >= 0.0 && c[0] + c[2] <= b.w && c[1] + c[3] <= b.h - bar, "{what}: karta {c:?} nie miesci sie na ekranie");
    if let Some(d) = b.console(b.w, b.h) {
        assert!(d[1] >= c[1] + c[3] || d[0] + d[2] <= c[0], "{what}: karta {c:?} zaslania suwaki {d:?}");
        // Miedzy karta a suwakami musi byc jeszcze widac element.
        let e = b.plan.extent();
        let (p, q) = (place(b, [e[0], e[1]]), place(b, [e[2], e[3]]));
        assert!((q[0] - p[0]).max(q[1] - p[1]) > 250.0, "{what}: rysunek {p:?} {q:?} jest za maly");
    }
    let mut spots: Vec<[f32; 2]> = vec![];
    match &l.step().unwrap().goal {
        Goal::Place(k) => { let i = l.model.first(*k).unwrap().bounds(); spots.extend([[i[0], i[1]], [i[2], i[3]]]) }
        Goal::Wall(n) => { let i = l.wall(*n).unwrap().bounds(); spots.extend([[i[0], i[1]], [i[2], i[3]]]) }
        Goal::Join(_, p, q, _) => spots.extend([p, q].map(|e| b.plan.end(find(&b.plan, *e).unwrap()).unwrap().at)),
        Goal::Gear(k, r) => spots.extend(l.gear(*k, *r)),
        _ => {}
    }
    for p in spots {
        let q = place(b, p);
        assert!(q[0] >= 0.0 && q[0] <= b.w && q[1] >= 0.0 && q[1] <= b.h - bar, "{what}: cel {q:?} poza ekranem");
        assert!(q[0] < c[0] || q[0] > c[0] + c[2] || q[1] < c[1] || q[1] > c[1] + c[3], "{what}: karta {c:?} zaslania cel {q:?}");
    }
}

fn act(a: &mut Bot) {
    let l = a.lesson.as_ref().unwrap();
    let step = l.step().unwrap();
    let model = l.model.clone();
    let name = step.title;
    match &step.goal {
        Goal::Place(k) => {
            spot(a, name);
            assert_eq!(a.tool, Tool::Place(*k));
            let c = model.first(*k).unwrap().center();
            // Troche obok: element ma sam wskoczyc na miejsce.
            let p = place(a, [c[0] + 25.0, c[1] - 20.0]);
            click(a, p);
            assert_eq!(a.plan.first(*k).unwrap().at, model.first(*k).unwrap().at, "{name}");
        }
        Goal::Wall(n) => {
            let w = l.wall(*n).unwrap().bounds();
            if a.tool != Tool::Place(Kind::Wall) { spot(a, name) }
            assert_eq!(a.tool, Tool::Place(Kind::Wall));
            // Kreska odrobine krzywa i za krotka.
            let (p, q) = (place(a, [w[0] + 12.0, w[1] + 12.0]), place(a, [w[2] - 9.0, w[3] - 14.0]));
            let (t, w, h) = (a.touch, a.w, a.h);
            for i in [
                Input { mouse: p, pressed: true, left: true, touch: t, ..Default::default() },
                Input { mouse: q, left: true, touch: t, ..Default::default() },
                Input { mouse: q, released: true, touch: t, ..Default::default() },
            ] { a.a.frame(&i, w, h, 1.0 / 60.0); }
            frames(a, 2);
        }
        Goal::Join(_, from, to, _) => {
            spot(a, name);
            // Kolejnosc klikania nie moze miec znaczenia, wiec na telefonie robot zaczyna od konca.
            for e in if a.touch { [to, from] } else { [from, to] } {
                let at = a.plan.end(find(&a.plan, *e).unwrap()).unwrap().at;
                let p = place(a, at);
                click(a, p);
            }
        }
        Goal::Gear(k, r) => {
            let at = l.gear(*k, *r).expect("armatura we wzorze");
            spot(a, name);
            let p = place(a, at);
            click(a, p);
        }
        Goal::Set(name, _, [_, aim, _]) if a.run.as_ref().is_some_and(|r| r.bench.is_some()) => {
            let d = a.run.as_ref().unwrap().bench.as_ref().unwrap().rig.dials().iter().find(|d| d.name == *name).unwrap();
            let k = ((aim - d.lo) / (d.hi - d.lo)) as f32;
            let r = lit(a, name);
            // Troche obok, chyba ze to juz koniec suwaka.
            click(a, [r[0] + if k > 0.95 || k < 0.05 { k } else { k + 0.015 } * r[2], r[1] + r[3] / 2.0]);
        }
        // Zadanie: robot zna jedno z rozwiazan.
        Goal::Try(_) => {
            let list: &[(usize, f64)] = match name {
                "Rozpal mały rdzeń" => &[(SIZE, 60.0), (RODS, 10.0), (VOID, 20.0), (WATER, 200.0)],
                "Oszczędź na wytwornicy" => &[(WIDE, 60.0), (HOT, 325.0), (FLOW, 130.0), (BOIL, 52.0)],
                "Pobij rekord" => &[(COLD, 5.0), (PUMP, 100.0), (PRESS, 110.0)],
                _ => panic!("{name}"),
            };
            let b = a.run.as_mut().unwrap().bench.as_mut().unwrap();
            for &(n, v) in list { b.set[n] = v }
        }
        Goal::Set(..) => {
            // Suwak ma sam doskoczyc do celu, wiec wystarczy trafic obok.
            let k = match name { "Wysuń pręty" => 0.39, "Dodaj boru" => 0.355, "Nastaw 90 °C" => 0.37, "Nastaw 120 °C" => 0.53, "Nastaw 2 kW" => 0.70, _ => panic!("{name}") };
            let r = lit(a, name);
            if r[2] > 0.0 { click(a, [r[0] + k * r[2], r[1] + r[3] / 2.0]) }
        }
        _ => if a.spot.is_some() { spot(a, name) },
    }
}

#[test]
fn kazda_lekcje_da_sie_przejsc() {
    std::thread::scope(|t| {
        for (n, on) in (0..COURSES.len()).flat_map(|n| SCREENS.map(|s| (n, s))) {
            t.spawn(move || {
                let mut a = app(n, on.0, on);
                for k in 0..COURSES[n].steps.len() {
                    let step = &COURSES[n].steps[k];
                    assert_eq!(a.lesson.as_ref().unwrap().at, k, "{} {}: {}", on.0, COURSES[n].name, step.title);
                    clear(&a, &format!("{} {}: {}", on.0, COURSES[n].name, step.title));
                    act(&mut a);
                    // Najwyzej piec minut czekania przed ekranem; przycisk bywa gotowy pozniej, a zdarzenia zwalniaja tempo.
                    for _ in 0..300 {
                        if a.lesson.as_ref().unwrap_or_else(|| panic!("{} {}: {}: lekcja zamknieta", on.0, COURSES[n].name, step.title)).at != k { break }
                        frames(&mut a, 60);
                        if matches!(step.goal, Goal::Do(..) | Goal::Set(..) | Goal::Read) && a.spot.is_some() && a.lesson.as_ref().unwrap().at == k { act(&mut a) }
                    }
                    let p = a.run.as_ref().map(|r| (r.plant.time, r.plant.power(), r.plant.level(), r.plant.events.clone()));
                    assert_eq!(a.lesson.as_ref().unwrap().at, k + 1, "{} {}: {} {p:?} {:?}", on.0, COURSES[n].name, step.title, a.check.notes);
                }
                if let Some(r) = &a.run { assert!(r.plant.melted() < 0.01 && !r.plant.ruptured, "{}", COURSES[n].name) }
                // RBMK z zalozenia nie ma obudowy, wiec tam uwagi maja byc te same, co w gotowym projekcie.
                let ready = elektrownia::plan::Plan::preset(COURSES[n].fuel).check().notes;
                if COURSES[n].fuel == elektrownia::plan::Fuel::Rbmk { assert_eq!(format!("{:?}", a.check.notes), format!("{ready:?}")) }
                else { assert!(a.check.notes.iter().all(|n| n.0 == elektrownia::plan::Level::Good), "{:?}", a.check.notes) }
                assert_eq!(std::fs::read_to_string(a.folder.join("samouczek.txt")).unwrap(), n.to_string());
                std::fs::remove_dir_all(&a.folder).unwrap();
            });
        }
    });
}

/// Usuniety element cofa lekcje, a odwrocona pompa daje podpowiedz.
#[test]
fn lekcja_zauwaza_pomylki() {
    let mut a = app(0, "bledy", SCREENS[0]);
    for _ in 0..6 { act(&mut a) }
    assert_eq!(a.lesson.as_ref().unwrap().at, 6);
    let id = a.plan.items.iter().find(|i| i.kind == Kind::Pump).unwrap().id;
    a.plan.item_mut(id).unwrap().flip = true;
    a.check = a.plan.check();
    frames(&mut a, 2);
    assert_eq!(a.lesson.as_ref().unwrap().at, 5);
    assert!(COURSES[0].steps[5].goal.slip(&a).is_some());
    a.plan.item_mut(id).unwrap().flip = false;
    a.check = a.plan.check();
    frames(&mut a, 2);
    assert_eq!(a.lesson.as_ref().unwrap().at, 6);
    let pipe = a.plan.pipes.iter().find(|p| a.check.role(p.id).0 == Role::PoolOut).unwrap().id;
    a.plan.remove(pipe);
    a.check = a.plan.check();
    frames(&mut a, 2);
    assert_eq!(a.lesson.as_ref().unwrap().at, 4);
}

/// Przechodzi lekcje do kroku o tym tytule.
fn until(b: &mut Bot, title: &str) {
    for _ in 0..600 {
        if b.lesson.as_ref().unwrap().step().unwrap().title == title { return }
        act(b);
        frames(b, 60);
    }
    panic!("nie doszlo do kroku {title}");
}
fn title(b: &Bot) -> &'static str {
    b.lesson.as_ref().unwrap().step().map_or("", |s| s.title)
}
fn slip(b: &Bot) -> bool {
    b.lesson.as_ref().unwrap().step().unwrap().goal.slip(&b.a).is_some()
}
/// Podswietlona kontrolka naprawia klopot.
fn fix(b: &mut Bot) {
    assert!(slip(b), "{}: nie ma podpowiedzi", title(b));
    spot(b, "naprawa");
    frames(b, 5);
}

/// Klikniecie nie tam, gdzie trzeba, niczego nie stawia, a zly element czeka na swoj krok.
#[test]
fn zlego_miejsca_nie_da_sie_kliknac() {
    for s in &SCREENS[..2] {
        let mut b = app(0, &format!("obok-{}", s.0), *s);
        b.tool = Tool::Place(Kind::Pool);
        let p = place(&b, [900.0, 300.0]);
        click(&mut b, p);
        assert!(b.plan.items.is_empty());
        b.tool = Tool::Place(Kind::Vessel);
        let p = place(&b, [130.0, 200.0]);
        click(&mut b, p);
        assert!(b.plan.items.is_empty());
        until(&mut b, "Poprowadź rurę z basenu");
        // Rura nie ruszy z przylacza innego niz zaznaczone.
        b.tool = Tool::Pipe;
        for e in [(Kind::Exchanger, 2), (Kind::Tower, 0)] {
            let p = b.plan.end(find(&b.plan, e).unwrap()).unwrap().at;
            let p = place(&b, p);
            click(&mut b, p);
        }
        assert!(b.plan.pipes.is_empty());
        b.tool = Tool::Select;
        frames(&mut b, 1);
        until(&mut b, "Wstaw drugą pompę");
        // Druga pompa nie wejdzie w pierwszy obieg.
        let n = b.plan.items.len();
        b.tool = Tool::Place(Kind::Pump);
        let at = b.lesson.as_ref().unwrap().gear(Kind::Pump, Role::PoolOut).unwrap();
        let p = place(&b, [at[0] - 40.0, at[1]]);
        click(&mut b, p);
        assert_eq!(b.plan.items.len(), n, "{}", s.0);
        assert_eq!(title(&b), "Wstaw drugą pompę");
    }
}

/// Gdy gracz cofnie to, na czym stoi krok, lekcja wraca do tego miejsca, zamiast czekac bez konca.
#[test]
fn lekcja_wraca_do_cofnietego_kroku() {
    let mut b = app(0, "wraca", SCREENS[0]);
    // Uruchomienie w polowie budowy: podswietla sie powrot do projektu.
    until(&mut b, "Poprowadź rurę z basenu");
    b.start();
    frames(&mut b, 3);
    assert!(b.run.is_some());
    fix(&mut b);
    assert!(b.run.is_none());
    until(&mut b, "Poczekaj, aż woda się nagrzeje");
    b.run.as_mut().unwrap().plant.cooling_set = 1.0;
    frames(&mut b, 2);
    assert_eq!(title(&b), "Zatrzymaj chłodzenie");
    until(&mut b, "Poczekaj, aż woda się nagrzeje");
    // Wylaczony reaktor juz tak nie nagrzeje wody: trzeba zaczac prace od nowa.
    b.run.as_mut().unwrap().plant.trip(elektrownia::plant::Trip::Manual);
    frames(&mut b, 2);
    fix(&mut b);
    assert!(b.run.as_ref().unwrap().plant.scram.is_none());
    assert_eq!(title(&b), "Zatrzymaj chłodzenie");

    let mut b = app(6, "czajnik", SCREENS[1]);
    until(&mut b, "Poczekaj, aż woda się nagrzeje");
    b.run.as_mut().unwrap().plant.heat_set = 40.0;
    frames(&mut b, 2);
    assert_eq!(title(&b), "Nastaw 90 °C");
    b.run.as_mut().unwrap().plant.dial(true);
    frames(&mut b, 2);
    fix(&mut b);
    assert!(!b.run.as_ref().unwrap().plant.by_power);
    until(&mut b, "Zagotuj wodę");
    b.run.as_mut().unwrap().plant.trip(elektrownia::plant::Trip::Manual);
    frames(&mut b, 2);
    fix(&mut b);
    assert!(b.run.as_ref().unwrap().plant.scram.is_none());
    until(&mut b, "Dolej wody");

    let mut b = app(3, "rozruch", SCREENS[0]);
    until(&mut b, "Poczekaj na pełne obroty");
    b.run.as_mut().unwrap().plant.stop_turbine("Turbina odcięta ręcznie");
    frames(&mut b, 2);
    assert_eq!(title(&b), "Włącz turbinę");
    until(&mut b, "Dojdź do pełnej mocy");
    b.run.as_mut().unwrap().plant.trip(elektrownia::plant::Trip::Manual);
    frames(&mut b, 2);
    fix(&mut b);
    assert!(b.run.as_ref().unwrap().steps.is_some());
    assert_eq!(title(&b), "Poczekaj na reakcję łańcuchową");

    let mut b = app(1, "prety", SCREENS[2]);
    until(&mut b, "Poczekaj na moc");
    b.run.as_mut().unwrap().plant.trip(elektrownia::plant::Trip::Manual);
    frames(&mut b, 300);
    fix(&mut b);
    assert!(b.run.as_ref().unwrap().plant.scram.is_none());
    b.run.as_mut().unwrap().paused = true;
    frames(&mut b, 2);
    fix(&mut b);
    assert!(!b.run.as_ref().unwrap().paused);
    until(&mut b, "Wyrwij pręt");
}

/// Po kazdym kroku czas zwalnia, wiec nastepny nie minie, zanim ktos go przeczyta.
#[test]
fn czas_czeka_na_czytajacego() {
    let mut b = app(6, "czas", SCREENS[0]);
    until(&mut b, "Patrz, jak ubywa wody");
    act(&mut b);
    assert_eq!(b.run.as_ref().unwrap().speed, 60.0);
    until(&mut b, "Zobacz, co robi suche źródło");
    assert!(b.run.as_ref().unwrap().speed <= 10.0);
    until(&mut b, "Dolej wody");
    assert_eq!(b.run.as_ref().unwrap().speed, 1.0);
}

/// Krok z borem nie wylacza reaktora: suwak doskakuje do wartosci, przy ktorej prety maja jeszcze zapas.
#[test]
fn bor_nie_gasi_reaktora() {
    let mut b = app(5, "bor", SCREENS[0]);
    until(&mut b, "Zauważ zamianę");
    assert_eq!(b.run.as_ref().unwrap().plant.boron_set, 850.0);
    b.run.as_mut().unwrap().plant.run(3600.0);
    let p = &b.run.as_ref().unwrap().plant;
    assert!(p.scram.is_none() && p.power() > 0.98 * p.spec.rated && p.rods > 0.01, "{} {}", p.power(), p.rods);
}

#[test]
fn tresc_ma_tlumaczenie() {
    assert!(!english());
    let all = COURSES.iter().flat_map(|c| [c.name, c.about, c.end].into_iter().chain(c.steps.iter().flat_map(|s| [s.title, s.text])));
    let missing: Vec<_> = all.filter(|t| !table().contains_key(*t)).collect();
    assert!(missing.is_empty(), "{missing:#?}");
}

/// Zbiornik i rdzen narysowane przeciagnieciem maja narysowany rozmiar, a od niego zalezy moc.
#[test]
fn element_rysuje_sie_przeciagnieciem() {
    use elektrownia::plan::{Fuel, Plan};
    for (tag, w, h, dpi) in SCREENS {
        let mut a = App::new();
        a.dpi = dpi;
        a.open(Plan { unit: 20.0, ..Default::default() });
        let mut b = Bot { a, w, h, touch: dpi > 1.0 };
        frames(&mut b, 3);
        for (kind, from, to) in [(Kind::Vessel, [500.0, 100.0], [700.0, 600.0]), (Kind::Core, [640.0, 520.0], [560.0, 420.0])] {
            b.tool = Tool::Place(kind);
            let (p, q) = (place(&b, from), place(&b, to));
            let t = b.touch;
            for i in [
                Input { mouse: p, pressed: true, left: true, touch: t, ..Default::default() },
                Input { mouse: q, left: true, touch: t, ..Default::default() },
                Input { mouse: q, released: true, touch: t, ..Default::default() },
            ] { b.a.frame(&i, w, h, 1.0 / 60.0); }
            frames(&mut b, 2);
            let i = b.plan.first(kind).unwrap_or_else(|| panic!("{tag}: {kind:?}")).clone();
            let near = |a: f32, b: f32| (a - b).abs() <= 10.0;
            assert!(near(i.at[0], from[0].min(to[0])) && near(i.at[1], from[1].min(to[1])) && near(i.size[0], (to[0] - from[0]).abs()) && near(i.size[1], (to[1] - from[1]).abs()), "{tag}: {i:?}");
            assert_eq!(b.tool, Tool::Select);
        }
        let c = b.plan.first(Kind::Core).unwrap().size;
        let was = Plan::preset(Fuel::Bwr).first(Kind::Core).unwrap().size;
        let ratio = ((c[0] / was[0]).powi(2) * c[1] / was[1]) as f64;
        assert!((b.check.spec.unwrap().rated / (Fuel::Bwr.spec().rated * ratio) - 1.0).abs() < 1e-3, "{tag}");
    }
}

/// Na telefonie karta lekcji nie zaslania elektrowni, a obraz da sie przesunac palcem w kazda strone.
#[test]
fn karta_nie_zaslania_a_palec_przesuwa() {
    for s in &SCREENS[1..3] {
        for real in [false, true] {
            let mut b = app(4, &format!("widok-{}-{real}", s.0), *s);
            b.start();
            b.real = real;
            frames(&mut b, 5);
            let what = format!("{} realistyczny={real}", s.0);
            let e = b.plan.extent();
            let c = b.lesson.as_ref().unwrap().card;
            let (p, q) = (place(&b, [e[0], e[1]]), place(&b, [e[2], e[3]]));
            assert!(p[0] >= 0.0 && q[1] <= b.h, "{what}: elektrownia poza ekranem {p:?} {q:?}");
            assert!(p[1] >= c[1] + c[3] || q[0] <= c[0], "{what}: karta {c:?} zaslania {p:?} {q:?}");
            for (dx, dy) in [(0.0, 200.0), (0.0, -200.0), (150.0, 0.0), (-150.0, 0.0)] {
                b.fit = true;
                frames(&mut b, 2);
                let was = place(&b, [e[0], e[1]]);
                let from = [b.w * 0.3, b.h * 0.7];
                let to = [from[0] + dx, from[1] + dy];
                for i in [
                    Input { mouse: from, pressed: true, left: true, touch: true, ..Default::default() },
                    Input { mouse: to, left: true, touch: true, ..Default::default() },
                    Input { mouse: to, released: true, touch: true, ..Default::default() },
                ] { b.a.frame(&i, b.w, b.h, 1.0 / 60.0); }
                frames(&mut b, 2);
                let now = place(&b, [e[0], e[1]]);
                let went = (now[0] - was[0]) * dx.signum() * dx.abs().min(1.0) + (now[1] - was[1]) * dy.signum() * dy.abs().min(1.0);
                assert!(went > 100.0, "{what}: przeciagniecie o {dx} {dy} przesunelo tylko o {went}");
            }
        }
    }
}

/// Suwak warsztatu nastawiony przez gracza, z chwila na reakcje.
fn set(b: &mut Bot, n: usize, v: f64) {
    b.run.as_mut().unwrap().bench.as_mut().unwrap().set[n] = v;
    frames(b, 3);
}
/// Reszta lekcji od miejsca, w ktorym stoi.
fn finish(b: &mut Bot, what: &str) {
    for _ in 0..600 {
        if b.lesson.as_ref().unwrap().step().is_none() { return }
        act(b);
        frames(b, 60);
    }
    panic!("{what}: lekcja stoi na {}", title(b));
}

/// Pomylki w warsztatach: cofniety suwak, ruszony nie ten suwak, zly rdzen, powrot do projektu.
#[test]
fn warsztat_wybacza_pomylki() {
    for s in &SCREENS[..3] {
        let mut b = app(8, &format!("rdzen-{}", s.0), *s);
        until(&mut b, "Poczekaj, aż moc stanie");
        set(&mut b, RODS, 25.0);
        assert_eq!(title(&b), "Wysuń pręty");
        until(&mut b, "Patrz, jak rdzeń gaśnie");
        // Bez pary i pretow maly rdzen nie zgasnie: karta mowi dlaczego, a Od nowa pomaga.
        set(&mut b, RODS, 0.0);
        set(&mut b, VOID, 0.0);
        for _ in 0..300 { if slip(&b) { break } frames(&mut b, 60) }
        assert_eq!(title(&b), "Patrz, jak rdzeń gaśnie");
        fix(&mut b);
        assert_eq!(title(&b), "Zmniejsz rdzeń");
        assert_eq!(b.run.as_ref().unwrap().bench.as_ref().unwrap().set[RODS], 25.0);
        // Wyjscie do projektu wraca do rozruchu, ale rdzenia nie trzeba stawiac od nowa.
        b.run = None;
        frames(&mut b, 3);
        assert_eq!(title(&b), "Uruchom warsztat");
        until(&mut b, "Dodaj pary w RBMK");
        b.a.refit(elektrownia::plan::Fuel::Bwr);
        frames(&mut b, 3);
        assert_eq!(title(&b), "Zamień rdzeń na RBMK");
        finish(&mut b, s.0);
    }

    let mut b = app(9, "wymiennik", SCREENS[0]);
    until(&mut b, "Uruchom warsztat");
    let id = b.plan.items.iter().find(|i| i.kind == Kind::Pump).unwrap().id;
    b.plan.item_mut(id).unwrap().flip ^= true;
    b.check = b.plan.check();
    frames(&mut b, 2);
    assert!(title(&b) == "Wstaw pompę obiegową" && slip(&b));
    b.plan.item_mut(id).unwrap().flip ^= true;
    b.check = b.plan.check();
    frames(&mut b, 2);
    until(&mut b, "Zapamiętaj zero");
    assert!(b.run.as_ref().unwrap().plant.primary.given < 50.0);
    set(&mut b, HOT, 320.0);
    assert_eq!(title(&b), "Zabierz różnicę temperatur");
    finish(&mut b, "wymiennik");

    let mut b = app(10, "lato", SCREENS[1]);
    until(&mut b, "Patrz na próżnię");
    // Bez upalu proznia tak nie oslabnie, wiec lekcja prosi o niego jeszcze raz.
    set(&mut b, COLD, 5.0);
    assert_eq!(title(&b), "Zrób upalne lato");
    finish(&mut b, "lato");
}

/// Od nowa w dowolnym miejscu warsztatu cofa najwyzej kilka krokow i lekcje dalej da sie skonczyc.
#[test]
fn od_nowa_nie_psuje_warsztatu() {
    std::thread::scope(|t| {
        for (n, k) in [8, 9, 10].into_iter().flat_map(|n| (0..COURSES[n].steps.len()).map(move |k| (n, k))) {
            let first = COURSES[n].steps.iter().position(|s| matches!(s.goal, Goal::Start)).unwrap();
            if k <= first { continue }
            t.spawn(move || {
                let mut b = app(n, &format!("nowa-{k}"), SCREENS[k % 3]);
                let step = COURSES[n].steps[k].title;
                until(&mut b, step);
                let was = b.plan.first(Kind::Core).map(|c| c.fuel);
                // Tak samo dziala przycisk: nowy przebieg, ten sam rysunek.
                b.run = elektrownia::run::Run::new(&b.check, &b.plan);
                frames(&mut b, 3);
                assert!(b.lesson.as_ref().unwrap().at + 5 > k, "{step}: lekcja cofnela sie do {}", title(&b));
                assert_eq!(b.plan.first(Kind::Core).map(|c| c.fuel), was);
                finish(&mut b, step);
                let _ = std::fs::remove_dir_all(&b.folder);
            });
        }
    });
}

/// Pomylki w lekcjach o ksenonie, paliwie i kulach.
#[test]
fn nowe_lekcje_wybaczaja_pomylki() {
    use elektrownia::plant::Trip;
    let mut b = app(11, "ksenon", SCREENS[1]);
    until(&mut b, "Poczekaj kilka godzin");
    // Blokada zdjeta za wczesnie: trzeba wylaczyc reaktor jeszcze raz.
    for _ in 0..60 { if b.run.as_mut().unwrap().plant.reset() { break } frames(&mut b, 60) }
    frames(&mut b, 3);
    assert_eq!(title(&b), "Wyłącz reaktor");
    until(&mut b, "Patrz na pręty");
    b.run.as_mut().unwrap().plant.trip(Trip::Manual);
    frames(&mut b, 3);
    assert_eq!(title(&b), "Spróbuj włączyć reaktor");
    finish(&mut b, "ksenon");

    let mut b = app(12, "paliwo", SCREENS[0]);
    until(&mut b, "Wymień najstarsze paliwo");
    b.map = false;
    frames(&mut b, 3);
    assert_eq!(title(&b), "Otwórz mapę rdzenia");
    until(&mut b, "Poczekaj na maszynę");
    b.run.as_mut().unwrap().plant.trip(Trip::Manual);
    frames(&mut b, 3);
    fix(&mut b);
    assert!(b.run.as_ref().unwrap().plant.scram.is_none());
    finish(&mut b, "paliwo");

    let mut b = app(13, "kule", SCREENS[2]);
    until(&mut b, "Wyłącz wszystko");
    // Gracz najpierw sam gasi reaktor.
    b.run.as_mut().unwrap().plant.trip(Trip::Manual);
    until(&mut b, "Poczekaj na najgorętszą chwilę");
    b.start();
    frames(&mut b, 3);
    assert_eq!(title(&b), "Znajdź najgorętszą kulę");
    until(&mut b, "Sprawdź wynik");
    // Karta obiecuje kilkanascie godzin i poltorej minuty przed ekranem.
    let hours = b.run.as_ref().unwrap().plant.time / 3600.0;
    assert!((11.0..19.0).contains(&hours), "{hours}");
    finish(&mut b, "kule");
}

/// Wstecz pokazuje przeczytany krok, a lekcja czeka w swoim miejscu.
#[test]
fn wstecz_pozwala_przeczytac_jeszcze_raz() {
    for s in &SCREENS[..3] {
        let mut b = app(9, &format!("wstecz-{}", s.0), *s);
        until(&mut b, "Porównaj temperatury");
        let at = b.lesson.as_ref().unwrap().at;
        let k = if b.touch { b.dpi * 0.75 } else { 0.75 };
        let button = |b: &Bot, x: f32| { let c = b.lesson.as_ref().unwrap().card; [c[0] + if x > 0.0 { x * k } else { c[2] + x * k }, c[1] + c[3] - 39.0 * k] };
        for n in 1..=2 {
            // Na poziomym telefonie karta jest waska i przyciski sa krotsze.
            let p = button(&b, if s.0 == "poziom" { 176.0 } else { 210.0 });
            click(&mut b, p);
            let l = b.lesson.as_ref().unwrap();
            assert_eq!((l.at, l.back), (at, n), "{}", s.0);
        }
        let p = button(&b, -100.0);
        click(&mut b, p);
        let l = b.lesson.as_ref().unwrap();
        assert_eq!((l.at, l.back), (at, 0), "{}", s.0);
        finish(&mut b, s.0);
    }
}

/// Numery lekcji sa w zapisie gracza, wiec stare nie moga zmienic miejsca w tablicy, a lista ma pokazac kazda.
#[test]
fn zapisany_postep_zostaje() {
    let mut all = ORDER.to_vec();
    all.sort();
    assert_eq!(all, (0..COURSES.len()).collect::<Vec<_>>());
    let old = ["Zbuduj pierwszy reaktor", "Naucz się sterować", "Zbuduj elektrownię", "Rozruch od zera", "Uratuj rdzeń", "Bor, hamulec w wodzie", "Zacznij od czajnika", "Z czajnika elektrownia"];
    assert_eq!(COURSES[..8].iter().map(|c| c.name).collect::<Vec<_>>(), old);
}

/// Liczby wpisane w teksty lekcji zgadzaja sie z modelem.
#[test]
fn liczby_w_tekstach_sa_z_modelu() {
    use elektrownia::plan::Fuel;
    use elektrownia::plant::bench::Rig;
    use elektrownia::steam::at_p;
    let says = |n: usize, t: &str| assert!(COURSES[n].steps.iter().any(|s| s.text.contains(t)) || COURSES[n].end.contains(t), "{}: nie ma {t}", COURSES[n].name);
    for f in [Fuel::Magic, Fuel::Bwr] { assert!((f.spec().pressure - 70.0).abs() < 1.0) }
    says(7, "70 barów");
    says(7, &format!("{:.0} °C", at_p(70.0).t));
    says(2, "70 barów");
    says(8, &format!("{:.0} °C", Rig::Core.dials()[WATER].start));
    says(9, &format!("{:.0} °C", at_p(Rig::Steam.dials()[BOIL].start).t));
    // Rdzen z kulami jest kilkanascie razy slabszy od BWR.
    assert!((11.0..19.0).contains(&(Fuel::Bwr.spec().rated / Fuel::Pebble.spec().rated)));
    // Zatruty RBMK rusza znowu mniej wiecej po dobie.
    let mut p = elektrownia::plant::Plant::new(Fuel::Rbmk.spec());
    p.trip(elektrownia::plant::Trip::Manual);
    p.run(6.0 * 3600.0);
    assert!(p.xenon > 1.6, "{}", p.xenon);
    assert!(p.reset());
    let mut hours = 6;
    while p.power() < 0.1 * p.spec.rated && hours < 100 { p.run(3600.0); hours += 1 }
    assert!((20..=32).contains(&hours), "{hours}");
}
