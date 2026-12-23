//! Robot przechodzi wszystkie lekcje, klikajac tylko to, co samouczek podswietla.
use elektrownia::app::{App, Input, Tool};
use elektrownia::lesson::{find, Goal, COURSES};
use elektrownia::plan::{Kind, Role};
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
        if !b.touch || b.drawn() { return r }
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
                assert!(a.check.notes.iter().all(|n| n.0 == elektrownia::plan::Level::Good), "{:?}", a.check.notes);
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
