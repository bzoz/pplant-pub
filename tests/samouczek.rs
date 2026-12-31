//! Robot przechodzi wszystkie lekcje, klikajac tylko to, co samouczek podswietla.
use elektrownia::app::{App, Input, Key, Stroke, Tool};
use elektrownia::lesson::{find, pump, weak, Goal, CHAPTERS, COURSES};
use elektrownia::plan::{Kind, Role};
use elektrownia::plant::bench::{BOIL, COLD, FLOW, HOT, PRESS, PUMP, RODS, SIZE, VOID, WATER, WIDE};
use elektrownia::tr::{english, set_english, table};

/// Ekrany, na ktorych robot gra: komputer z mysza i telefon z palcem, pionowo i poziomo.
const SCREENS: [(&str, f32, f32, f32); 4] = [("mysz", 1600.0, 900.0, 1.0), ("pion", 1170.0, 2340.0, 3.0), ("poziom", 2532.0, 1170.0, 3.0), ("laptop", 1280.0, 720.0, 1.0)];

/// Male telefony: niski, iPhone SE poziomo i pionowo.
const SMALL: [(&str, f32, f32, f32); 3] = [("niski", 1600.0, 720.0, 2.0), ("se", 1334.0, 750.0, 2.0), ("se-pion", 750.0, 1334.0, 2.0)];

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
fn drag(b: &mut Bot, p: [f32; 2], q: [f32; 2]) {
    let t = b.touch;
    for i in [
        Input { mouse: p, pressed: true, left: true, touch: t, ..Default::default() },
        Input { mouse: q, left: true, touch: t, ..Default::default() },
        Input { mouse: q, released: true, touch: t, ..Default::default() },
    ] { b.a.frame(&i, b.w, b.h, 1.0 / 60.0); }
    frames(b, 2);
}
/// Skraplacz i pompa chlodzaca tak samo wieksze jak rdzen i turbina.
fn enlarge(b: &mut Bot) {
    let c = b.plan.first(Kind::Condenser).unwrap().id;
    let p = b.plan.items.iter().find(|i| i.kind == Kind::Pump && b.check.gear(i.id).0 == Role::Cold).unwrap().id;
    let i = b.plan.item_mut(c).unwrap();
    (i.at[1], i.size[1]) = (i.at[1] - 0.5 * i.size[1], 1.5 * i.size[1]);
    b.plan.item_mut(p).unwrap().power = 1.5;
    let t = b.plan.first(Kind::Tower).unwrap().id;
    b.plan.item_mut(t).unwrap().size[0] *= 1.25;
    let d = b.plan.first(Kind::Diesel).unwrap().id;
    b.plan.item_mut(d).unwrap().size[0] *= 1.25;
    b.check = b.plan.check();
}
/// Maszynownia do PWR z rdzeniem na 6 m, tak jak radzi podpowiedz.
fn complete(b: &mut Bot) {
    for (k, axis, v) in [(Kind::Turbine, 0, 320.0), (Kind::Condenser, 1, 290.0), (Kind::Tower, 0, 310.0), (Kind::Diesel, 0, 140.0)] { resize(b, k, axis, v) }
    boost(b, Role::Cold, 1.8);
}
fn boost(b: &mut Bot, r: Role, v: f32) {
    let id = pump(&b.plan, &b.check, r).unwrap().id;
    b.plan.item_mut(id).unwrap().power = v;
    b.check = b.plan.check();
    frames(b, 3);
}
/// Skraplacz na 5 m i chlodnia na 7,5 m, tak jak radzi podpowiedz.
fn suit(b: &mut Bot) {
    resize(b, Kind::Condenser, 1, 100.0);
    resize(b, Kind::Tower, 0, 150.0);
}
/// Dostawia zabezpieczenie po lewej stronie, razem z rura.
fn furnish(b: &mut Bot, k: Kind) {
    b.plan.equip(k, 0.0);
    b.check = b.plan.check();
    b.trials = None;
    b.fit = true;
    frames(b, 3);
}
/// Miejsce podswietlonej kontrolki. Na telefonie moze najpierw trzeba wysunac panel, w ktorym jest.
fn lit(b: &mut Bot, what: &str) -> [f32; 4] {
    for _ in 0..2 {
        // Komunikat, ktory wlasnie wyskoczyl na dole szuflady, przewija ja dopiero w nastepnej klatce.
        if b.spot.is_none() { frames(b, 5) }
        let r = b.spot.unwrap_or_else(|| panic!("{what}: nic nie jest podswietlone na ekranie {}x{}, {:?}", b.w, b.h, b.lesson.as_ref().and_then(|l| l.step()?.goal.slip(&b.a))));
        assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= b.w && r[1] + r[3] <= b.h, "{what}: poza ekranem {r:?}");
        // Przycisk panelu lezy w dolnym pasku, a przyciski z paska dzialaja od razu.
        // W warsztacie suwaki sa od razu na ekranie.
        if !b.touch || b.drawn() || b.run.as_ref().is_some_and(|r| r.bench.is_some()) { return r }
        click(b, [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]);
        if !b.drawn() { return [0.0; 4] }
        // Komunikat na dole szuflady potrafi przewinac ja drugi raz.
        frames(b, 5);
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
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-lekcja-{tag}-{n}"));
    let _ = std::fs::remove_dir_all(&a.folder);
    a.learn(n);
    let mut b = Bot { a, w, h, touch: dpi > 1.0 };
    frames(&mut b, 3);
    b
}

/// Karta nie wchodzi pod paski, wiec widac jej przyciski.
fn fits(b: &Bot, what: &str) {
    let c = b.lesson.as_ref().unwrap().card;
    let bar = if b.small() { b.scale * 72.0 } else { 0.0 };
    assert!(c[0] >= 0.0 && c[0] + c[2] <= b.w && c[1] >= bar && c[1] + c[3] <= b.h - bar, "{what}: karta {c:?} nie miesci sie na ekranie");
}
/// Karta miesci sie na ekranie, a to, co trzeba kliknac na rysunku, nie lezy pod nia.
fn clear(b: &Bot, what: &str) {
    fits(b, what);
    let l = b.lesson.as_ref().unwrap();
    let c = l.card;
    let bar = if b.small() { b.scale * 72.0 } else { 0.0 };
    if let Some(d) = b.console(b.w, b.h) {
        assert!(d[1] >= c[1] + c[3] || d[0] + d[2] <= c[0], "{what}: karta {c:?} zaslania suwaki {d:?}");
        // Miedzy karta a suwakami musi byc jeszcze widac element.
        let e = b.plan.extent();
        let (p, q) = (place(b, [e[0], e[1]]), place(b, [e[2], e[3]]));
        assert!((q[0] - p[0]).max(q[1] - p[1]) > 250.0 * b.w.min(b.h) / 1170.0, "{what}: rysunek {p:?} {q:?} jest za maly");
    }
    // Karta stabilizatora lezy obok karty lekcji i nie zaslania stabilizatora.
    if let Some(d) = b.held {
        let over = |r: [f32; 4]| d[0] < r[0] + r[2] && r[0] < d[0] + d[2] && d[1] < r[1] + r[3] && r[1] < d[1] + d[3];
        let i = b.plan.first(Kind::Pressurizer).unwrap().bounds();
        let (p, q) = (place(b, [i[0], i[1]]), place(b, [i[2], i[3]]));
        let z = [p[0], p[1], q[0] - p[0], q[1] - p[1]];
        assert!(d[0] >= 0.0 && d[1] >= 0.0 && d[0] + d[2] <= b.w && d[1] + d[3] <= b.h - bar, "{what}: panel {d:?} poza ekranem");
        assert!(!over(c) && !over(z), "{what}: panel {d:?} zaslania karte {c:?} albo stabilizator {z:?}");
        assert!(p[1] >= c[1] + c[3] || q[0] <= c[0] && p[1] >= 0.0, "{what}: karta {c:?} zaslania stabilizator {z:?}");
    }
    // Strona programu lezy obok karty: widac kod i to, co na niej swieci.
    if let Some(q) = b.sheet() {
        let p = q.paper.map(|v| v * b.dpi);
        // Dlugi program sie przewija, ale osiem linii ma byc widac naraz.
        let rows = (b.h - bar - q.top * b.dpi) / (q.row * b.dpi);
        assert!(rows >= q.text.lines().count().min(8) as f32, "{what}: widac tylko {rows:.1} linii kodu");
        // „Dalej” jest na samej karcie.
        for r in b.spot.into_iter().filter(|r| r[1] < c[1] || r[1] + r[3] > c[1] + c[3] || r[0] < c[0] || r[0] > c[0] + c[2]).chain([p]) { assert!(r[0] >= c[0] + c[2] || r[0] + r[2] <= c[0] || r[1] >= c[1] + c[3] || r[1] + r[3] <= c[1], "{what}: karta {c:?} zaslania {r:?}") }
    }
    let mut spots: Vec<[f32; 2]> = vec![];
    match &l.step().unwrap().goal {
        Goal::Place(k) => { let i = l.model.first(*k).unwrap().bounds(); spots.extend([[i[0], i[1]], [i[2], i[3]]]) }
        Goal::Wall(n) => { let i = l.wall(*n).unwrap().bounds(); spots.extend([[i[0], i[1]], [i[2], i[3]]]) }
        Goal::Join(_, p, q, _) => spots.extend([p, q].map(|e| b.plan.end(find(&b.plan, *e).unwrap()).unwrap().at)),
        Goal::Fork(..) => { let (p, e, _) = l.fork(&b.plan, &b.check).unwrap(); spots.extend([p, b.plan.end(e).unwrap().at]) }
        Goal::Gear(k, r) => spots.extend(l.gear(*k, *r)),
        Goal::Lift(k) => for i in [&l.model, &b.plan].map(|p| p.first(*k).unwrap().bounds()) { spots.extend([[i[0], i[1]], [i[2], i[3]]]) }
        Goal::Move(r, up) => for i in [l.moved(*r, *up).unwrap().bounds(), pump(&b.plan, &b.check, *r).unwrap().bounds()] { spots.extend([[i[0], i[1]], [i[2], i[3]]]) }
        Goal::Drop(k) => spots.push(b.plan.first(*k).unwrap().center()),
        Goal::Tune(k, ..) => spots.push(b.plan.first(*k).unwrap().center()),
        Goal::Boost(r, _) => spots.push(pump(&b.plan, &b.check, *r).unwrap().center()),
        Goal::Do("Pęknięcie rury", _) => spots.push(weak(&b.plan, &b.check).unwrap().0),
        _ => {}
    }
    for p in spots {
        let q = place(b, p);
        assert!(q[0] >= 0.0 && q[0] <= b.w && q[1] >= 0.0 && q[1] <= b.h - bar, "{what}: cel {q:?} poza ekranem");
        assert!(q[0] < c[0] || q[0] > c[0] + c[2] || q[1] < c[1] || q[1] > c[1] + c[3], "{what}: karta {c:?} zaslania cel {q:?}");
    }
}

fn act(a: &mut Bot) {
    // Po zmianie kroku karta ma inna wysokosc, a rysunek dopasowuje sie do niej dopiero w nastepnej klatce.
    // Odbior konczy sie w dowolnej klatce, wiec przed kliknieciem w rysunek robot czeka, az sie ustali.
    if a.lesson.as_ref().unwrap().step().unwrap().goal.draws() {
        let at = a.lesson.as_ref().unwrap().at;
        frames(a, 1);
        if a.lesson.as_ref().unwrap().at != at { return }
    }
    let l = a.lesson.as_ref().unwrap();
    let step = l.step().unwrap();
    let model = l.model.clone();
    let name = step.title;
    match &step.goal {
        // Elektrownia uruchomiona za wczesnie: najpierw z powrotem do projektu.
        Goal::Place(_) if a.run.is_some() => spot(a, name),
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
        Goal::Fork(..) => {
            let (p, e, _) = l.fork(&a.plan, &a.check).expect("miejsce na odnoge");
            let q = a.plan.end(e).unwrap().at;
            spot(a, name);
            // Na telefonie od konca i troche obok zaznaczenia.
            for at in if a.touch { [q, [p[0] - 30.0, p[1] + 5.0]] } else { [p, q] } {
                let at = place(a, at);
                click(a, at);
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
        Goal::Try(_) if name == "Zmieść się w cenie" => {
            if a.check.room.iter().any(|r| *r < 1.0) { suit(a) }
            if a.spot.is_some() { spot(a, name) }
        }
        Goal::Try(_) if name == "Zrób 1600 MW" => {
            if a.run.is_none() {
                a.lesson.as_mut().unwrap().asked = true;
                frames(a, 2);
                clear(a, name);
                complete(a);
                a.start();
                frames(a, 2);
            }
            if a.spot.is_some() { spot(a, name) }
        }
        Goal::Try(_) if name.starts_with("Zdaj odbiór") => {
            // Na telefonie robot kupuje zbiornik pod azotem, a na komputerze drugi wtrysk.
            let k = if name != "Zdaj odbiór" { Kind::Diesel } else if a.touch { Kind::Accumulator } else { Kind::Injection };
            let have = |k: Kind| a.plan.items.iter().filter(|i| i.kind == k).count();
            if if k == Kind::Diesel { have(k) == 0 } else { have(Kind::Injection) < 2 && have(Kind::Accumulator) == 0 } {
                a.lesson.as_mut().unwrap().asked = true;
                frames(a, 2);
                clear(a, name);
                furnish(a, k);
            }
            if a.spot.is_some() { spot(a, name) }
        }
        // Druga duza pompa zasilajaca w rurze do reaktora.
        Goal::Try(_) if name == "Wydaj 60 mln zł" => if a.run.is_some() { spot(a, name) } else { buy(a, [470.0, 420.0], 1.0) },
        Goal::Drop(k) => {
            let p = place(a, a.plan.first(*k).unwrap().center());
            click(a, p);
            spot(a, name);
        }
        Goal::Add(_) => {
            spot(a, name);
            // Nisko, tam, gdzie przedtem stal diesel.
            let p = place(a, model.first(Kind::Diesel).unwrap().center());
            click(a, p);
        }
        // Zadanie z podpowiedzia: robot od razu o nia prosi.
        Goal::Try(_) if step.quiz() => {
            let at = a.lesson.as_ref().unwrap().at;
            a.lesson.as_mut().unwrap().asked = true;
            frames(a, 2);
            // Zadanie moglo sie skonczyc wlasnie w tych klatkach.
            if a.lesson.as_ref().unwrap().at != at { return }
            clear(a, name);
            // W zadaniu z kilkoma ruchami bywa, ze trzeba juz tylko poczekac.
            if a.spot.is_some() {
                // Suwak trzeba trafic we wlasciwym miejscu, a przycisk gdziekolwiek.
                let k = match name { "Wybierz moc na noc" => 0.65, "Uzupełnij brak prądu" => 0.99, "Wybierz porę postoju" => if slip(a) { 0.8 } else { 0.03 }, _ => 0.5 };
                let r = lit(a, name);
                if r[2] > 0.0 { click(a, [r[0] + k * r[2], r[1] + r[3] / 2.0]) }
            }
        }
        Goal::Lift(k) => {
            let (from, to) = (a.plan.first(*k).unwrap().center(), model.first(*k).unwrap().center());
            let (p, q) = (place(a, from), place(a, [to[0] + 20.0, to[1] - 15.0]));
            // Palec najpierw zaznacza, a dopiero potem przeciaga.
            if a.touch { click(a, p) }
            drag(a, p, q);
        }
        Goal::Move(r, up) => { let to = l.moved(*r, *up).unwrap().center(); haul_pump(a, *r, to) }
        Goal::Tune(k, n, [_, aim, _]) => {
            let i = a.plan.first(*k).unwrap().clone();
            let (axis, u) = ((*n == "Wysokość") as usize, a.plan.unit);
            let (lo, hi) = (40.0f32.min(k.size()[axis] * 0.5), k.size()[axis] * 2.2);
            let p = place(a, i.center());
            click(a, p);
            let r = lit(a, name);
            click(a, [r[0] + (aim * u - lo) / (hi - lo) * r[2], r[1] + r[3] / 2.0]);
        }
        Goal::Boost(r, [_, aim, _]) => {
            let p = place(a, pump(&a.plan, &a.check, *r).unwrap().center());
            click(a, p);
            let r = lit(a, name);
            // Troche obok, bo suwak ma sam doskoczyc.
            click(a, [r[0] + ((aim - 0.25) / 1.75 + 0.02) * r[2], r[1] + r[3] / 2.0]);
        }
        Goal::Pick(k, n, _) => {
            let p = place(a, a.plan.first(*k).unwrap().center());
            click(a, p);
            // Suwak ma czternascie wartosci, od uranu naturalnego po okretowy.
            let at = match (*n, name) { ("Wzbogacenie paliwa", "Włóż uran z kopalni") => 0.0, ("Wzbogacenie paliwa", "Wzbogać uran") => 6.0 / 13.0, ("Wzbogacenie paliwa", _) => 7.0 / 13.0, ("Wydajność", "Osłab pompę") => 0.25 / 1.75, ("Wydajność", _) => 0.85 / 1.75, _ => 0.5 };
            let r = lit(a, name);
            click(a, [r[0] + at * r[2], r[1] + r[3] / 2.0]);
        }
        Goal::Do("Próg", _) => {
            let r = a.spot.unwrap_or_else(|| panic!("{name}: nie widac suwaka"));
            click(a, [r[0] + 0.2 * r[2], r[1] + r[3] / 2.0]);
        }
        Goal::Do("Pęknięcie rury", _) => {
            if !a.breaking { spot(a, name) }
            // Lekcja o peknietej rurze miejsce pokazuje dopiero w nastepnym kroku.
            if title(a) == name {
                let p = place(a, weak(&a.plan, &a.check).unwrap().0);
                click(a, p);
            }
        }
        // Zadania w projekcie: robot poprawia go od razu, a potem klika to, co swieci.
        Goal::Try(_) if name == "Zdaj wszystkie próby" => {
            if a.plan.first(Kind::Filter).is_none() {
                a.plan.items.push(elektrownia::plan::Item { id: 900, ..model.first(Kind::Filter).unwrap().clone() });
                a.check = a.plan.check();
                a.trials = None;
                frames(a, 2);
            }
            if a.spot.is_some() { spot(a, name) }
        }
        Goal::Try(_) if name == "Zrób 2000 MW" => {
            if a.run.is_none() {
                enlarge(a);
                a.start();
                frames(a, 2);
            }
            if a.spot.is_some() { spot(a, name) }
        }
        Goal::Try(_) if name == "Napraw elektrownię" => {
            if a.run.is_none() {
                let to = l.moved(Role::Cold, 0.0).unwrap().center();
                haul_pump(a, Role::Cold, to);
                a.start();
                frames(a, 2);
            }
            if a.spot.is_some() { spot(a, name) }
        }
        // Zadanie w warsztacie: robot zna jedno z rozwiazan.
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
            let k = match name { "Wysuń pręty" => 0.39, "Dodaj boru" => 0.355, "Nastaw 90 °C" => 0.37, "Nastaw 120 °C" => 0.53, "Nastaw 2 kW" => 0.70, "Zmniejsz moc" => 0.29, "Osusz parę bez ekipy" => 0.22, "Zmniejsz ciąg" | "Przymknij gaz do turbiny" | "Spróbuj oszczędzać" => 0.43, "Zejdź za miastem" => 0.33, "Ratuj poranek" | "Obudź reaktor" | "Wróć do pełnej mocy" => 0.97, "Zejdź do połowy mocy" => 0.51, "Ustaw moc dla miasta" | "Zmniejsz moc do 80%" => 0.81, "Zamknij obejście" => 0.02, "Otwórz obejście" => 0.9, _ => panic!("{name}") };
            let r = lit(a, name);
            if r[2] > 0.0 { click(a, [r[0] + k * r[2], r[1] + r[3] / 2.0]) }
        }
        Goal::Crane(..) => {
            // Kamera dojezdza do miejsca, a hak bywa jeszcze w drodze.
            let to = a.target();
            frames(a, 45);
            if title(a) != name || a.spot.is_none() || a.target() != to { return }
            if to.is_some() { framed(a, name) }
            spot(a, name);
            // Pierwsze klikniecie musi trafic w to miejsce, a nie w sasiednie.
            if let (Some(q), true) = (to, title(a) == name) {
                let h = hall(a);
                assert!(h.busy.is_some() || h.then || h.goal.is_none() || h.goal.unwrap().0 == Some(q), "{name}: klikniecie w {q:?} poslalo hak do {:?}", h.goal);
            }
        }
        // Najpierw klopot z elektrownia, a dopiero potem kod.
        Goal::Write(..) | Goal::Fly(..) if step.goal.trouble(&a.a).is_some_and(|t| t.1 != "Kod") => spot(a, name),
        Goal::Write(..) => rewrite(a, name),
        Goal::Fly(..) => {
            rewrite(a, name);
            assert_eq!(title(a), name, "sama zmiana tekstu skonczyla krok");
            let n = a.lesson.as_ref().unwrap().flights;
            spot(a, name);
            assert_eq!(a.lesson.as_ref().unwrap().flights, n + 1, "{name}: nie swieci przycisk uruchamiania");
        }
        _ => if a.spot.is_some() { spot(a, name) },
    }
}
/// Klika w kod i pisze to, o co prosi krok, tak jak gracz: po jednym klawiszu.
fn rewrite(b: &mut Bot, name: &str) {
    into_code(b);
    let en = english();
    // Gdy w kodzie jest co innego, niz sadzi lekcja, gracz naciska „Kod z lekcji”.
    let was = b.lesson.as_ref().unwrap().sample().unwrap()[en as usize].to_string();
    let ready = match name {
        "Uruchom zmiany" => b.desk.text() == was.replace("= 1", "= 0.6"),
        "Popraw błąd" => b.desk.text() == was.replace(':', ""),
        _ => b.desk.text() == was,
    };
    if !ready {
        rescue(b);
        assert_eq!(b.desk.text(), was);
        if title(b) != name { return }
        into_code(b);
    }
    let pick = |pl: &'static str, e: &'static str| if en { e } else { pl };
    let (top, end) = (|| vec![ctrl(Key::Home), key(Key::End)], || vec![ctrl(Key::End)]);
    let keys: Vec<Vec<Stroke>> = match name {
        "Zmień liczbę" => vec![end(), vec![key(Key::Backspace)], typed("0.6")],
        "Uruchom zmiany" if ready => vec![],
        "Uruchom zmiany" => vec![end(), vec![key(Key::Backspace)], typed("0.6")],
        "Zrób błąd" => vec![top(), vec![key(Key::Backspace)]],
        "Popraw błąd" => vec![top(), typed(":")],
        "Podnieś moc" => vec![end(), vec![key(Key::Backspace)], typed("9")],
        "Zapytaj miasto" => vec![top(), typed(pick("\nchce = e.zapotrzebowanie\nprint(chce)", "\nwants = e.demand\nprint(wants)"))],
        "Zamień megawaty na część" => vec![end(), vec![key(Key::Backspace)], typed(pick("chce / e.pelna_moc", "wants / e.full_power"))],
        "Policz, ile brakuje" => vec![end(), vec![key(Key::Home)], typed(pick("brak = chce - e.moc\nprint(brak)\n", "missing = wants - e.power\nprint(missing)\n"))],
        "Dodawaj po trochu" => vec![end(), vec![Stroke { shift: true, ..key(Key::Home) }], typed(pick("e.moc_zadana += 0.01 * brak / e.pelna_moc", "e.target += 0.01 * missing / e.full_power"))],
        "Postaw warunek" => vec![end(), typed(pick("\nif e.proznia > 20:\ne.pompa_chlodzaca = True", "\nif e.vacuum > 20:\ne.cooling_pump = True"))],
        "Zmniejsz moc" => vec![end(), typed(pick("\ne.moc_zadana = 0.7", "\ne.target = 0.7"))],
        // Nowa linia ma wciecie z poprzedniej, wiec przed else trzeba je skrocic.
        "Dopisz, co w przeciwnym razie" => vec![end(), typed("\n"), vec![key(Key::Backspace)], typed(pick("else:\ne.moc_zadana = 1", "else:\ne.target = 1"))],
        "Każ programowi wezwać ekipę" => vec![end(), typed(pick("\nif e.proznia > 14:\ne.ekipa = \"Pompa chłodząca\"", "\nif e.vacuum > 14:\ne.crew = \"Cooling pump\""))],
        "Zatrzymaj drugi wyjazd" => vec![end(), vec![key(Key::Up), key(Key::End), key(Key::Left)], typed(pick(" and not e.naprawione", " and not e.repaired"))],
        "Dopisz drugi ślad" => vec![end(), typed("\n"), vec![key(Key::Backspace)], typed(pick("elif brak > 60 and not e.naprawione:\ne.ekipa = \"Zawór obejścia turbiny\"", "elif missing > 60 and not e.repaired:\ne.crew = \"Turbine bypass valve\""))],
        // Nad def staje nowa zmienna, a pod nim linia global.
        "Zrób licznik" => vec![vec![ctrl(Key::Home)], typed(pick("sekundy = 0\n", "seconds = 0\n")), vec![key(Key::End)], typed(pick("\nglobal sekundy", "\nglobal seconds")), end(), typed(pick("\nsekundy += 1\nprint(sekundy)", "\nseconds += 1\nprint(seconds)"))],
        "Porównaj teraz z przedtem" => vec![top(), typed(pick("\nprzedtem = 0", "\nbefore = 0")), vec![key(Key::Down), key(Key::Down), key(Key::End)], typed(pick(", przedtem", ", before")), end(), vec![Stroke { shift: true, ..key(Key::Home) }],
            typed(pick("if sekundy % 300 == 0:\nzmiana = e.proznia - przedtem\nprint(round(zmiana, 2))\nprzedtem = e.proznia", "if seconds % 300 == 0:\nchange = e.vacuum - before\nprint(round(change, 2))\nbefore = e.vacuum"))],
        "Wezwij ekipę, gdy rośnie" => vec![top(), vec![key(Key::Down), key(Key::End), key(Key::Backspace)], typed("100"), end(), typed(pick("\nif zmiana > 0.1:\ne.ekipa = \"Pompa chłodząca\"", "\nif change > 0.1:\ne.crew = \"Cooling pump\""))],
        "Licz wodę" => vec![top(), vec![key(Key::Down), key(Key::End)], typed(pick("\nbilans = 0", "\nbalance = 0")), vec![key(Key::Down), key(Key::Down), key(Key::End)], typed(pick(", bilans", ", balance")), end(), typed("\n"), vec![key(Key::Backspace); 2],
            typed(pick("bilans += (e.para - e.woda) / 1000\nif sekundy % 300 == 0:\nprint(round(bilans, 1))", "balance += (e.steam - e.feedwater) / 1000\nif seconds % 300 == 0:\nprint(round(balance, 1))"))],
        "Dopisz trzeci ślad" => vec![end(), typed("\n"), vec![key(Key::Backspace)], typed(pick("if bilans > 10 and not e.naprawione:\ne.ekipa = \"Czujnik poziomu wody\"", "if balance > 10 and not e.repaired:\ne.crew = \"Water level sensor\""))],
        "Prowadź moc" => vec![end(), vec![key(Key::Backspace)], typed(pick("e.zapotrzebowanie / e.pelna_moc", "e.demand / e.full_power"))],
        "Znajdź nieszczelny zawór" => vec![end(), typed(pick("\nbrak = e.zapotrzebowanie - e.moc\nif brak > 80 and not e.naprawione:\ne.ekipa = \"Zawór obejścia turbiny\"", "\nmissing = e.demand - e.power\nif missing > 80 and not e.repaired:\ne.crew = \"Turbine bypass valve\""))],
        // Pytanie o cisnienie staje pierwsze, wiec dawne if zamienia sie w elif.
        "Znajdź słabą pompę" => vec![top(), vec![key(Key::Down), key(Key::Down), key(Key::End)], typed(pick("\nif e.proznia > 14 and not e.naprawione:\ne.ekipa = \"Pompa chłodząca\"", "\nif e.vacuum > 14 and not e.repaired:\ne.crew = \"Cooling pump\"")), vec![key(Key::Down), key(Key::Home)], typed("el")],
        "Znajdź kłamiący czujnik" => vec![vec![ctrl(Key::Home)], typed(pick("bilans = 0\n", "balance = 0\n")), vec![key(Key::End)], typed(pick("\nglobal bilans\nbilans += (e.para - e.woda) / 1000", "\nglobal balance\nbalance += (e.steam - e.feedwater) / 1000")), end(), typed("\n"), vec![key(Key::Backspace)],
            typed(pick("elif bilans > 10 and not e.naprawione:\ne.ekipa = \"Czujnik poziomu wody\"", "elif balance > 10 and not e.repaired:\ne.crew = \"Water level sensor\""))],
        _ => panic!("{name}"),
    };
    strokes(b, keys.concat());
}
fn key(k: Key) -> Stroke { Stroke { key: Some(k), ..Default::default() } }
fn ctrl(k: Key) -> Stroke { Stroke { ctrl: true, ..key(k) } }
fn typed(t: &str) -> Vec<Stroke> {
    t.chars().map(|c| if c == '\n' { key(Key::Enter) } else { Stroke { text: c.into(), ..Default::default() } }).collect()
}
fn strokes(b: &mut Bot, all: Vec<Stroke>) {
    for q in all {
        assert!(b.writing(), "klawisze nie trafiaja do kodu");
        b.a.frame(&Input { mouse: [-1.0e6; 2], strokes: vec![q], touch: b.touch, ..Default::default() }, b.w, b.h, 1.0 / 60.0);
    }
    frames(b, 2);
}
/// Klika to, co swieci, az otworzy sie strona programu, a potem w kod.
fn into_code(b: &mut Bot) {
    for _ in 0..3 { if b.sheet().is_none() && b.spot.is_some() { spot(b, title(b)) } }
    // Gracz moze tam tez zajrzec, gdy lekcja o to nie prosi.
    if b.sheet().is_none() { b.a.coding(); frames(b, 3) }
    // Karta nowego kroku ma inna wysokosc, wiec strona pod nia jeszcze sie przesuwa.
    frames(b, 3);
    let q = b.sheet().unwrap_or_else(|| panic!("{}: strona programu sie nie otworzyla", title(b)));
    let (p, d) = (q.paper, b.dpi);
    // Pierwsza linia moze byc przewinieta za brzeg.
    click(b, [(p[0] + 0.6 * p[2]) * d, (q.top + 0.5 * q.row).max(p[1] + 0.5 * q.row) * d]);
    assert!(b.writing(), "{}: klikniecie w kod nie daje pisac", b.lesson.as_ref().map_or("bez lekcji", |l| l.step().map_or("koniec", |s| s.title)));
}
/// Przycisk „Kod z lekcji”, tuz nad kodem.
fn rescue(b: &mut Bot) {
    // Przy dlugim programie strona stoi tam, gdzie kursor, a przycisk jest na jej poczatku.
    let q = b.sheet().unwrap().paper;
    let at = [(q[0] + 0.5 * q[2]) * b.dpi, (q[1] + 0.5 * q[3]) * b.dpi];
    for _ in 0..3 { b.a.frame(&Input { mouse: at, wheel: 9.0, touch: b.touch, ..Default::default() }, b.w, b.h, 1.0 / 60.0); }
    frames(b, 2);
    let (p, d, s) = (b.sheet().unwrap().paper, b.dpi, b.scale);
    click(b, [p[0] * d + 262.0 * s, p[1] * d - 36.0 * s]);
}
/// Wlacznik programu jest na samym dole strony.
fn power_off(b: &mut Bot) {
    into_code(b);
    let q = b.sheet().unwrap().paper;
    let at = [(q[0] + 0.5 * q[2]) * b.dpi, (q[1] + 0.5 * q[3]) * b.dpi];
    for _ in 0..3 { b.a.frame(&Input { mouse: at, wheel: -9.0, touch: b.touch, ..Default::default() }, b.w, b.h, 1.0 / 60.0); }
    frames(b, 2);
    let p = b.sheet().unwrap().paper.map(|v| v * b.dpi);
    // Komunikat na dole i suwak liczby pod kodem moga w tym czasie zniknac i przesunac strone, wiec robot szuka drugi raz.
    let low = b.h - if b.small() { 86.0 * b.scale } else { 10.0 };
    for _ in 0..2 {
        let mut y = low;
        while b.plan.program.as_ref().unwrap().on && y > p[1] + p[3] {
            click(b, [p[0] + 0.2 * p[2], y]);
            y -= 20.0 * b.scale;
        }
    }
    assert!(!b.plan.program.as_ref().unwrap().on, "{}: nie ma wlacznika programu", title(b));
}
/// Gracz lapie suwak mocy mimo programu.
fn grab(b: &mut Bot) {
    b.a.automation(false);
    frames(b, 2);
    let s = b.scale;
    click(b, [133.0 * s, 795.0 * s]);
    assert!(!b.plan.program.as_ref().unwrap().on, "{}: suwak nie wylaczyl programu", title(b));
}
/// Wkleja caly program zamiast tego, co jest, i go uruchamia.
fn replace(b: &mut Bot, text: &str) {
    into_code(b);
    strokes(b, vec![ctrl(Key::A), Stroke { text: text.into(), ..ctrl(Key::V) }]);
}
fn fly(b: &mut Bot, text: &str) {
    replace(b, text);
    b.a.fly();
    frames(b, 3);
}
/// Przeciaga pompe w to miejsce, troche niedokladnie.
fn haul_pump(b: &mut Bot, r: Role, to: [f32; 2]) {
    let from = pump(&b.plan, &b.check, r).unwrap().center();
    let (p, q) = (place(b, from), place(b, [to[0] + 8.0, to[1] - 6.0]));
    // Palec najpierw zaznacza, a dopiero potem przeciaga.
    if b.touch { click(b, p) }
    drag(b, p, q);
}
fn hall(b: &mut Bot) -> &mut elektrownia::hall::Hall {
    b.a.run.as_mut().unwrap().hall.as_mut().unwrap()
}
/// Miejsce w hali, o ktore prosi lekcja, jest cale na ekranie i nic go nie zaslania.
fn framed(b: &Bot, what: &str) {
    let (r, c) = (b.spot.unwrap(), b.lesson.as_ref().unwrap().card);
    let s = b.scale;
    // Pole przekroju: miedzy panelami na komputerze, a na telefonie obok paska albo nad paskiem przyciskow.
    let f = if !b.touch { let k = (b.w / 2560.0).max(0.5); [300.0 * k, 72.0 * k, b.w - 370.0 * k, b.h] } else if b.w < b.h { [0.0, c[1] + c[3], b.w, b.h - (72.0 + 118.0 + 138.0) * s] } else { [330.0 * s * (b.w / (1125.0 * s)).min(1.0), 72.0 * s, c[0], b.h - 72.0 * s] };
    assert!(r[0] >= f[0] && r[1] >= f[1] && r[0] + r[2] <= f[2] && r[1] + r[3] <= f[3], "{what}: {:?} {r:?} poza kadrem {f:?}", b.target());
    assert!(r[0] + r[2] <= c[0] || r[0] >= c[0] + c[2] || r[1] + r[3] <= c[1] || r[1] >= c[1] + c[3], "{what}: karta {c:?} zaslania {r:?}");
}

/// Oglada ten sam krok na kazdym telefonie i w obu jezykach, bez grania na nim osobno.
fn look_around(b: &mut Bot, what: &str) {
    let was = (b.w, b.h, b.dpi, b.map, b.fit, b.whole, b.cam, b.zoom);
    let l = b.lesson.as_ref().unwrap();
    let (at, asked) = (l.at, l.asked);
    let still = |b: &mut Bot| for _ in 0..2 { b.a.frame(&Input { mouse: [-1.0e6; 2], ..Default::default() }, b.w, b.h, 0.0); };
    for (tag, w, h, dpi) in SCREENS[1..3].iter().chain(&SMALL).copied() {
        (b.w, b.h, b.a.dpi) = (w, h, dpi);
        // Zmiana komputera na telefon zamyka mape rdzenia, a lekcja by sie przez to cofnela.
        let l = b.a.lesson.take();
        still(b);
        (b.a.lesson, b.a.map) = (l, was.3);
        for lang in [false, true] {
            set_english(lang);
            let what = format!("{what}, na ekranie {tag}, angielski {lang}");
            // Krok, jego podpowiedz i krok przeczytany jeszcze raz.
            for (asked, back) in [(false, 0), (true, 0), (false, 1)] {
                let l = b.a.lesson.as_mut().unwrap();
                (l.asked, l.back) = (asked, back.min(at));
                b.a.fit = true;
                still(b);
                assert_eq!(b.lesson.as_ref().unwrap().at, at, "{what}: samo patrzenie zmienilo krok");
                if b.lesson.as_ref().unwrap().step().is_some() && !b.in_hall() { clear(b, &what) } else { fits(b, &what) }
            }
        }
    }
    set_english(false);
    let l = b.a.lesson.as_mut().unwrap();
    (l.asked, l.back) = (asked, 0);
    (b.w, b.h, b.a.dpi) = (was.0, was.1, was.2);
    still(b);
    (b.a.fit, b.a.whole, b.a.cam, b.a.zoom) = (was.4, was.5, was.6, was.7);
    still(b);
}

#[test]
fn kazda_lekcje_da_sie_przejsc() {
    // LEKCJE=14,15 sprawdza tylko te, nad ktorymi ktos pracuje.
    let only: Option<Vec<usize>> = std::env::var("LEKCJE").ok().map(|v| v.split(',').map(|n| n.trim().parse().expect("numer lekcji")).collect());
    // Male telefony zmieniaja sie co krok w jednym przejsciu, a EKRANY=se,niski gra cala lekcje na kazdym z podanych. EKRANY=male to samo to jedno przejscie.
    let plays: Vec<Vec<_>> = match std::env::var("EKRANY") {
        Ok(v) if v == "male" => vec![SMALL.to_vec()],
        Ok(v) => v.split(',').map(|n| vec![*SCREENS.iter().chain(&SMALL).find(|s| s.0 == n).expect("nazwa ekranu")]).collect(),
        Err(_) => SCREENS.iter().map(|&s| vec![s]).chain([SMALL.to_vec()]).collect(),
    };
    std::thread::scope(|t| {
        for (n, play) in (0..COURSES.len()).filter(|n| only.as_ref().is_none_or(|o| o.contains(n))).flat_map(|n| plays.iter().map(move |p| (n, p))) {
            t.spawn(move || {
                let mut on = play[n % play.len()];
                let mut a = app(n, on.0, on);
                for k in 0..COURSES[n].steps.len() {
                    if play.len() > 1 {
                        on = play[(n + k) % play.len()];
                        (a.w, a.h, a.a.dpi) = (on.1, on.2, on.3);
                        frames(&mut a, 3);
                        a = again(a, k);
                    }
                    let step = &COURSES[n].steps[k];
                    assert_eq!(a.lesson.as_ref().unwrap().at, k, "{} {}: {}", on.0, COURSES[n].name, step.title);
                    clear(&a, &format!("{} {}: {}", on.0, COURSES[n].name, step.title));
                    if on.0 == "mysz" { look_around(&mut a, &format!("{}: {}", COURSES[n].name, step.title)) }
                    act(&mut a);
                    // Najwyzej piec minut czekania przed ekranem; przycisk bywa gotowy pozniej, a zdarzenia zwalniaja tempo.
                    for _ in 0..300 {
                        if a.lesson.as_ref().unwrap_or_else(|| panic!("{} {}: {}: lekcja zamknieta", on.0, COURSES[n].name, step.title)).at != k { break }
                        frames(&mut a, 60);
                        if matches!(step.goal, Goal::Do(..) | Goal::Set(..) | Goal::Read | Goal::Try(_) | Goal::Crane(..)) && a.spot.is_some() && a.lesson.as_ref().unwrap().at == k { act(&mut a) }
                    }
                    let p = a.run.as_ref().map(|r| (r.plant.time, r.plant.power(), r.plant.level(), r.plant.events.clone()));
                    assert_eq!(a.lesson.as_ref().unwrap().at, k + 1, "{} {}: {} {p:?} {:?}", on.0, COURSES[n].name, step.title, a.check.notes);
                }
                if on.0 == "mysz" { look_around(&mut a, &format!("{}: koniec", COURSES[n].name)) }
                if let Some(r) = a.run.as_ref().filter(|_| !COURSES[n].rough) { assert!(r.plant.melted() < 0.01 && !r.plant.ruptured, "{}", COURSES[n].name) }
                // RBMK i reaktor testowy z zalozenia nie maja obudowy, wiec tam uwagi maja byc te same, co w gotowym projekcie.
                let mut ready = elektrownia::plan::Plan::preset(COURSES[n].fuel);
                let blunt = a.plan.first(Kind::Core).is_some_and(|c| c.blunt);
                for i in ready.items.iter_mut().filter(|i| i.kind == Kind::Core) { i.blunt = blunt }
                let (ready, big) = (ready.check().notes, COURSES[n].name);
                if matches!(COURSES[n].fuel, elektrownia::plan::Fuel::Rbmk | elektrownia::plan::Fuel::Test) { assert_eq!(format!("{:?}", a.check.notes), format!("{ready:?}")) }
                else { assert!(a.check.notes.iter().all(|n| n.0 == elektrownia::plan::Level::Good || n.1.starts_with("Większy niż każdy prawdziwy reaktor") && big == "Powiększ elektrownię"), "{:?}", a.check.notes) }
                assert_eq!(std::fs::read_to_string(a.folder.join("samouczek.txt")).unwrap(), n.to_string());
                std::fs::remove_dir_all(&a.folder).unwrap();
            });
        }
    });
}

/// Telefon zamknal strone: nowa gra bierze lekcje z zakladki i stawia ja na tym samym kroku, z ta sama elektrownia.
fn again(mut old: Bot, k: usize) -> Bot {
    let n = old.lesson.as_ref().unwrap().n;
    // Drugi blok, odbior i proba prowadzona przez gracza nie mieszcza sie w zakladce: tam lekcja wraca do wczesniejszego kroku.
    let odd = old.twin.as_ref().is_some_and(|t| t.run.is_some()) || old.trials.is_some() || old.run.as_ref().is_some_and(|r| r.exam.is_some());
    if k == 0 { return old }
    let mut a = App::new();
    (a.dpi, a.folder) = (old.a.dpi, old.a.folder.clone());
    let mut b = Bot { a, w: old.w, h: old.h, touch: old.touch };
    frames(&mut b, 1);
    b.finish_lesson();
    let what = format!("{}: {}", COURSES[n].name, COURSES[n].steps[k].title);
    let at = |b: &Bot| b.lesson.as_ref().map(|l| (l.n, l.at));
    if odd {
        assert!(at(&b).is_none_or(|q| q.0 == n && q.1 <= k), "{what}: {:?}", at(&b));
        return old;
    }
    assert_eq!(at(&b), Some((n, k)), "{what}: zakladka");
    frames(&mut b, 3);
    assert_eq!(at(&b), Some((n, k)), "{what}: po powrocie");
    frames(&mut old, 1);
    let see = |b: &Bot| b.run.as_ref().map(|r| (r.bench.is_some(), r.hall.is_some(), r.shift.is_some(), r.steps.is_some(), r.paused, r.plant.scram.is_some(), (r.plant.power() * 1.0e-8) as i64, r.plant.level().round() as i64));
    if old.run.as_ref().is_none_or(|r| r.paused) { assert_eq!(see(&b), see(&old), "{what}: inna elektrownia") }
    assert_eq!(b.run.is_some(), old.run.is_some(), "{what}: praca albo projekt");
    assert_eq!(b.plan.items.len(), old.plan.items.len(), "{what}: inny rysunek");
    b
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
        if b.lesson.as_ref().unwrap().step().unwrap_or_else(|| panic!("minal krok {title}")).title == title { return }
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
    spot(b, title(b));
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
    let all = COURSES.iter().flat_map(|c| [c.name, c.about, c.end].into_iter().chain(c.steps.iter().flat_map(|s| [s.title, s.text].into_iter().chain(match s.goal { Goal::Write(t, _) | Goal::Fly(t, _) => Some(t), _ => None }))));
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

/// W przegladarce lezacy telefon jest tak niski, ze tekst karty sie nie miesci: przewija go palec, a rysunek stoi.
#[test]
fn karta_przewija_sie_a_rysunek_stoi() {
    let low = ("pasek", 1600.0, 560.0, 2.0);
    let card = |b: &Bot| b.lesson.as_ref().unwrap().card;
    let mut b = app(called("Generator i sieć"), "przewijanie", low);
    act(&mut b);
    frames(&mut b, 5);
    fits(&b, "praca");
    let (c, all) = (card(&b), b.unread());
    assert!(all > 20.0, "caly tekst sie zmiescil, nie ma czego sprawdzac");
    let was = (place(&b, [0.0, 0.0]), b.zoom);
    let swipe = |b: &mut Bot, from: [f32; 2], to: [f32; 2]| for (n, i) in [(0, true), (1, false), (2, false), (3, false)] {
        let k = n as f32 / 3.0;
        b.a.frame(&Input { mouse: [from[0] + k * (to[0] - from[0]), from[1] + k * (to[1] - from[1])], pressed: i, left: n < 3, released: n == 3, touch: true, ..Default::default() }, b.w, b.h, 1.0 / 60.0);
    };
    // Palec moze wyjechac poza karte.
    let mid = [c[0] + c[2] / 2.0, c[1] + c[3] / 2.0];
    swipe(&mut b, mid, [c[0] - 200.0, c[1] - 150.0]);
    frames(&mut b, 2);
    assert!(b.unread() < 1.0, "zostalo {}", b.unread());
    swipe(&mut b, mid, [mid[0], mid[1] + 300.0]);
    frames(&mut b, 2);
    assert!((b.unread() - all).abs() < 1.0);
    b.a.frame(&Input { mouse: mid, wheel: -3.0, ..Default::default() }, low.1, low.2, 1.0 / 60.0);
    assert!(b.unread() < all, "kolko nie przewija");
    assert_eq!((place(&b, [0.0, 0.0]), b.zoom), was, "przewijanie karty ruszylo rysunek");
    // Przyciski leza zawsze na dole karty.
    let k = b.scale;
    click(&mut b, [c[0] + 60.0 * k, c[1] + c[3] - 29.0 * k]);
    assert!(b.lesson.is_none());
    // Rada po pomylce pojawia sie na koncu tekstu, wiec karta sama do niej zjezdza.
    let mut b = app(0, "przewijanie", low);
    until(&mut b, "Poprowadź rurę powrotną");
    let id = b.plan.items.iter().find(|i| i.kind == Kind::Pump).unwrap().id;
    b.plan.item_mut(id).unwrap().flip = true;
    b.check = b.plan.check();
    frames(&mut b, 3);
    assert!(slip(&b) && b.unread() < 1.0, "zostalo {}", b.unread());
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
    let hall = b.run.as_ref().and_then(|r| r.hall.as_ref()).filter(|_| b.in_hall()).map(|h| format!("{:?} na haku {:?}, basen {:?}, bor {:.2}, k {:.3}", b.target(), h.load, h.racks.map(|r| r.map_or('.', |r| if r.fresh() { 'S' } else { 'z' })).iter().collect::<String>(), h.boron, h.pool.k));
    panic!("{what}: lekcja stoi na {}, {hall:?}", title(b));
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
    let mut all = elektrownia::lesson::order().collect::<Vec<_>>();
    all.sort();
    assert_eq!(all, (0..COURSES.len()).collect::<Vec<_>>());
    // Dyzur zajmuje dziesiate miejsce.
    assert!(CHAPTERS.iter().all(|c| c.1.len() <= 9));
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

/// Numer lekcji o tej nazwie.
fn called(name: &str) -> usize {
    COURSES.iter().position(|c| c.name == name).unwrap_or_else(|| panic!("nie ma lekcji {name}"))
}
fn typ(name: &str, tag: &str, s: usize) -> Bot {
    app(called(name), &format!("typ-{tag}"), SCREENS[s])
}
/// Czeka, az warunek sie spelni; tempo jest takie, jakie wybral gracz.
fn wait(b: &mut Bot, what: &str, ok: impl Fn(&Bot) -> bool) {
    for _ in 0..4000 { if ok(b) { return } frames(b, 10) }
    panic!("{what}: nie doczekano sie, lekcja stoi na {}", title(b));
}
fn plant(b: &mut Bot) -> &mut elektrownia::plant::Plant {
    &mut b.a.run.as_mut().unwrap().plant
}

/// Jak `fix`, ale w wysuwanym panelu trzeba czasem najpierw przewinac do przycisku.
fn mend(b: &mut Bot) {
    assert!(slip(b), "{}: nie ma podpowiedzi", title(b));
    for _ in 0..10 {
        if !slip(b) { return }
        spot(b, title(b));
        frames(b, 5);
    }
    panic!("{}: podpowiedz nie pomaga", title(b));
}

/// Lekcja sama kaze zaczac od nowa i po rozruchu idzie dalej, a nie wraca na poczatek.
#[test]
fn rodzaje_reaktorow_wybaczaja_pomylki() {
    use elektrownia::plant::Trip;
    std::thread::scope(|t| {
        t.spawn(|| {
            let mut b = typ("Dwa obiegi wody", "pwr", 0);
            until(&mut b, "Wstaw pompę obiegową");
            // Bez wytwornicy znikaja jej rury, a po postawieniu wracaja i kazda jest jedna.
            let id = b.plan.first(Kind::Boiler).unwrap().id;
            b.plan.remove(id);
            b.check = b.plan.check();
            frames(&mut b, 2);
            assert_eq!(title(&b), "Postaw wytwornicę pary");
            until(&mut b, "Uruchom elektrownię");
            for r in [Role::Main, Role::Feed, Role::Bypass, Role::Relief, Role::Injection, Role::HotLeg, Role::ColdLeg, Role::Surge] {
                assert_eq!(b.check.chains.iter().filter(|c| c.role == r).count(), 1, "{r:?}");
            }
            assert!(b.check.chains.iter().all(|c| c.role != Role::None));
            // Za wczesny SCRAM nie blokuje lekcji.
            until(&mut b, "Zgadnij, czy woda wrze");
            plant(&mut b).trip(Trip::Manual);
            finish(&mut b, "pwr");
        });
        t.spawn(|| {
            let mut b = typ("Cisza pod wodą", "okret", 1);
            until(&mut b, "Zmniejsz moc");
            plant(&mut b).trip(Trip::Manual);
            frames(&mut b, 3);
            mend(&mut b);
            assert_eq!(title(&b), "Sprawdź prędkość");
            until(&mut b, "Poczekaj, aż okręt zwolni");
            plant(&mut b).auto = false;
            frames(&mut b, 3);
            mend(&mut b);
            assert!(plant(&mut b).auto);
            until(&mut b, "Poczekaj, aż woda ruszy sama");
            plant(&mut b).target = 1.0;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Zmniejsz moc");
            finish(&mut b, "okret");
        });
        t.spawn(|| {
            let mut b = typ("Ciężka woda", "candu", 2);
            until(&mut b, "Zatnij pręty");
            // Najpierw SCRAM: prety sa juz na dole i nie ma czego zacinac.
            plant(&mut b).trip(Trip::Manual);
            frames(&mut b, 180);
            mend(&mut b);
            until(&mut b, "Patrz na moc");
            plant(&mut b).dump();
            frames(&mut b, 2);
            assert_eq!(title(&b), "Wylej moderator");
            until(&mut b, "Poczekaj na pompy");
            plant(&mut b).jam();
            frames(&mut b, 2);
            assert_eq!(title(&b), "Odblokuj pręty");
            finish(&mut b, "candu");
        });
        t.spawn(|| {
            let mut b = typ("Reaktor bez hamulca", "test", 0);
            until(&mut b, "Wyrwij pręt");
            plant(&mut b).auto = false;
            plant(&mut b).eject(0.020);
            frames(&mut b, 300);
            assert_eq!(title(&b), "Wyrwij pręt");
            mend(&mut b);
            assert_eq!(title(&b), "Wyrwij pręt");
            until(&mut b, "Wyłącz automat");
            plant(&mut b).trip(Trip::Manual);
            frames(&mut b, 90);
            mend(&mut b);
            assert_eq!(title(&b), "Wyłącz automat");
            until(&mut b, "Wyrwij pręt jeszcze raz");
            // Glebiej wsuniete prety ratuja pokrywe, ale nie paliwo.
            plant(&mut b).rods = 0.45;
            b.run.as_mut().unwrap().rods_goal = 0.45;
            frames(&mut b, 30);
            plant(&mut b).eject(0.020);
            frames(&mut b, 300);
            mend(&mut b);
            assert_eq!(title(&b), "Wyłącz automat");
            finish(&mut b, "test");
        });
    });
}

/// Czekanie na skutek trwa przed ekranem od pieciu do szescdziesieciu sekund.
#[test]
fn w_lekcjach_o_reaktorach_nie_czeka_sie_dlugo() {
    for name in ["Dwa obiegi wody", "Cisza pod wodą", "Ciężka woda"] {
        let mut b = typ(name, "czas", 0);
        for (k, s) in COURSES[called(name)].steps.iter().enumerate() {
            let wait = matches!(s.goal, Goal::Do(b, _) if b.ends_with('×'));
            let mut n = 0;
            while b.lesson.as_ref().unwrap().at == k {
                act(&mut b);
                frames(&mut b, 6);
                n += 1;
                assert!(n < 1000, "{name}: {}", s.title);
            }
            println!("{name}: {}: {} s", s.title, n as f64 / 10.0);
            if wait { assert!((50..=600).contains(&n), "{name}: {}: {} s", s.title, n as f64 / 10.0) }
        }
    }
}

/// Liczby i obietnice z tekstow lekcji o rodzajach reaktorow.
#[test]
fn lekcje_o_reaktorach_mowia_prawde() {
    use elektrownia::plan::Fuel;
    use elektrownia::plant::{Plant, Trip, KNOTS};
    use elektrownia::steam::at_p;
    let says = |n: &str, t: &str| { let c = &COURSES[called(n)]; assert!(c.steps.iter().any(|s| s.text.contains(t)), "{n}: nie ma {t}") };

    let k = Fuel::Pwr.spec();
    let mut p = Plant::new(k);
    p.run(60.0);
    says("Dwa obiegi wody", "150 barów");
    says("Dwa obiegi wody", &format!("{:.0} °C", at_p(150.0).t));
    says("Dwa obiegi wody", "ponad 17 ton");
    assert!((17_000.0..18_000.0).contains(&k.core_flow));
    let was = (p.primary.t, p.primary.level);
    assert!(was.0 > 300.0 && p.primary.p > 2.0 * p.vessel.s.p);
    p.trip(Trip::Manual);
    while p.primary.level > 0.2 { p.run(1.0) }
    println!("PWR po SCRAM: {was:?} -> {} C, {} , wrze w {}", p.primary.t, p.primary.level, at_p(p.primary.p).t);
    assert!((11.0..19.5).contains(&(was.0 - p.primary.t)) && p.primary.level < 0.5 * was.1 && !p.primary.boiling);
    assert!(at_p(p.primary.p).t - p.primary.t > 25.0);

    says("Cisza pod wodą", &format!("{KNOTS:.0} węzłów, czyli {:.0} km/h", KNOTS * 1.852));
    let mut p = Plant::new(Fuel::Sub.spec());
    p.spec.ship = true;
    p.spec.sea = true;
    p.target = 0.3;
    p.run(600.0);
    let was = p.knots;
    println!("okret: {:.3} mocy, {was} w.", p.power() / p.spec.rated);
    assert!(p.power() < p.spec.rated / 3.0 && (0.5..0.66).contains(&(was / KNOTS)));
    p.recirc_on = false;
    let mut low = was;
    for _ in 0..40 { p.run(10.0); low = low.min(p.knots) }
    println!("bez pompy: najmniej {low}, potem {}", p.knots);
    assert!(p.scram.is_none() && low < 0.92 * was && p.knots > 0.95 * was);

    // Z zacietymi pretami wlana ciezka woda znow rozpala reaktor.
    let mut p = Plant::new(Fuel::Heavy.spec());
    p.run(20.0);
    p.jam();
    p.trip(Trip::Manual);
    p.run(60.0);
    assert!(p.power() > 0.95 * p.spec.rated);
    p.dump();
    p.run(35.0);
    assert!(p.power() < 0.1 * p.spec.rated && p.bath.level < 0.01);
    p.dump();
    let mut high = 0.0f64;
    for _ in 0..180 { p.run(10.0); high = high.max(p.neutrons) }
    println!("CANDU z zacietymi pretami po wlaniu: {high}");
    assert!(high > 0.05);

    let mut p = Plant::new(Fuel::Test.spec());
    p.run(20.0);
    assert!(Fuel::Bwr.spec().rated / p.spec.rated > 1000.0 && p.spec.rated == 3.0);
    p.eject(0.020);
    p.run(5.0);
    let at = |p: &Plant, t: &str| p.events.iter().find(|e| e.1.starts_with(t)).map(|e| e.0).unwrap() - 20.0;
    println!("test: SCRAM {}, paliwo {}, prety na dole po {} s", at(&p, "SCRAM"), at(&p, "Paliwo"), 0.6 * p.spec.scram);
    assert!(at(&p, "SCRAM") < at(&p, "Paliwo") && at(&p, "Paliwo") < 0.1 && (1.0 - p.spec.rods) * p.spec.scram > 1.0);
}

/// Pomylki w lekcjach o awariach: kazda da sie naprawic tym, co podswietla karta.
#[test]
fn awarie_wybaczaja_pomylki() {
    use elektrownia::plant::Trip;
    use elektrownia::shift::Place;
    std::thread::scope(|t| {
        t.spawn(|| for s in &SCREENS[..2] {
            let mut b = app(called("Pęknięta rura"), &format!("rura-{}", s.0), *s);
            until(&mut b, "Rozerwij rurę");
            // Inna rura w tej lekcji nie peka.
            let feed = b.plan.pipes.iter().find(|p| b.check.role(p.id).0 == Role::Feed).unwrap();
            let way = b.plan.path(feed);
            let at = place(&b, [(way[0][0] + way[1][0]) / 2.0, (way[0][1] + way[1][1]) / 2.0]);
            click(&mut b, at);
            assert!(plant(&mut b).hole.is_none() && title(&b) == "Rozerwij rurę");
            until(&mut b, "Patrz, co ucieka");
            // Wlaczony automat sam zamyka zawor: lekcja idzie dalej, zamiast czekac na dawke.
            plant(&mut b).auto = true;
            wait(&mut b, "automat", |b| title(b) == "Wyłącz reaktor");
            plant(&mut b).auto = false;
            plant(&mut b).isolate = false;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Zamknij zawór");
            until(&mut b, "Sprawdź, czy zawór pomógł");
            b.start();
            frames(&mut b, 3);
            assert_eq!(title(&b), "Wybierz tę samą awarię");
            finish(&mut b, s.0);
        });
        t.spawn(|| {
            let mut b = app(called("Pęknięta rurka"), "rurka", SCREENS[1]);
            until(&mut b, "Poczekaj na równowagę");
            plant(&mut b).injection_ok = true;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Zatrzymaj wyciek");
            finish(&mut b, "rurka");
            // Wtrysk wylaczony, zanim lekcja o to prosi.
            let mut b = app(called("Pęknięta rurka"), "rurka2", SCREENS[0]);
            until(&mut b, "Przebij jedną rurkę");
            plant(&mut b).injection_ok = false;
            finish(&mut b, "rurka2");
        });
        t.spawn(|| {
            let mut b = app(called("Three Mile Island"), "tmi", SCREENS[0]);
            until(&mut b, "Poczekaj na SCRAM");
            plant(&mut b).relief_ok = false;
            finish(&mut b, "zawor zamkniety za wczesnie");
            let mut b = app(called("Three Mile Island"), "tmi2", SCREENS[2]);
            until(&mut b, "Znajdź wyciek");
            // Gracz nic nie robi, az rdzen sie stopi.
            b.run.as_mut().unwrap().speed = 60.0;
            wait(&mut b, "topienie", slip);
            assert!(plant(&mut b).melted() > 0.0);
            fix(&mut b);
            assert_eq!(title(&b), "Cofnij się do 1979 roku");
            until(&mut b, "Poczekaj, aż para zniknie");
            plant(&mut b).relief_ok = true;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Znajdź wyciek");
            finish(&mut b, "tmi2");
        });
        t.spawn(|| {
            let mut b = app(called("Fukushima: przed falą"), "fala", SCREENS[0]);
            until(&mut b, "Patrz na wodę");
            plant(&mut b).blow = true;
            frames(&mut b, 3);
            fix(&mut b);
            assert_eq!(title(&b), "Zacznij 11 marca 2011");
            until(&mut b, "Obniż ciśnienie");
            // Zawory otwarte dopiero, gdy rdzen sie topi.
            b.run.as_mut().unwrap().paused = false;
            b.run.as_mut().unwrap().speed = 60.0;
            wait(&mut b, "topienie", slip);
            fix(&mut b);
            assert_eq!(title(&b), "Zacznij 11 marca 2011");
            until(&mut b, "Znów poczekaj na falę");
            // Zamkniete zawory: cisnienie wroci i wozy nic nie wtlocza.
            plant(&mut b).blow = false;
            until(&mut b, "Przetrwaj cztery godziny");
            b.run.as_mut().unwrap().speed = 60.0;
            wait(&mut b, "cisnienie", slip);
            fix(&mut b);
            assert!(plant(&mut b).blow);
            finish(&mut b, "fala");
        });
        t.spawn(|| {
            let mut b = app(called("Czarnobyl: przycisk awaryjny"), "przycisk", SCREENS[2]);
            for (step, back) in [("Sprawdź pręty", "Znajdź ksenon"), ("Naciśnij go jeszcze raz", "Naciśnij go jeszcze raz")] {
                until(&mut b, step);
                let stood = plant(&mut b).time;
                frames(&mut b, 60);
                assert!(plant(&mut b).time == stood, "czas mial stac");
                // Czas puszczony przed SCRAM: reaktor wybucha bez przycisku.
                b.run.as_mut().unwrap().paused = false;
                wait(&mut b, "wybuch", |b| b.run.as_ref().unwrap().plant.shattered);
                for _ in 0..3 { if title(&b) == "Sprawdź pręty" { act(&mut b); frames(&mut b, 3) } }
                fix(&mut b);
                assert_eq!(title(&b), back);
                assert!(!plant(&mut b).shattered && b.run.as_ref().unwrap().paused);
            }
            finish(&mut b, "przycisk");
        });
        t.spawn(|| {
            let mut b = app(called("Ćwiczenia przed dyżurem"), "cwiczenia", SCREENS[1]);
            until(&mut b, "Pilnuj prądu");
            plant(&mut b).target = 1.0;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Ustaw moc dla miasta");
            until(&mut b, "Pilnuj prądu");
            plant(&mut b).trip(Trip::Manual);
            frames(&mut b, 3);
            fix(&mut b);
            // Od nowa zostawia lekcje i cwiczebny dyzur.
            assert!(b.lesson.is_some() && title(&b) == "Ustaw moc dla miasta" && b.run.as_ref().unwrap().shift.is_some());
            until(&mut b, "Znajdź usterkę");
            let now = plant(&mut b).time;
            b.run.as_mut().unwrap().shift.as_mut().unwrap().send(Place::Relief, now);
            frames(&mut b, 3);
            fix(&mut b);
            assert_eq!(b.run.as_ref().unwrap().speed, 60.0);
            wait(&mut b, "powrot ekipy", |b| b.run.as_ref().unwrap().shift.as_ref().unwrap().team.is_none());
            assert_eq!(title(&b), "Znajdź usterkę");
            until(&mut b, "Znajdź drugą usterkę");
            // Nikt nie szuka, az zabraknie wody i zawory wylacza reaktor: ocena dyzuru sie nie pokazuje, a lekcja prosi o nowy poczatek.
            b.run.as_mut().unwrap().speed = 60.0;
            wait(&mut b, "malo wody", slip);
            assert!(matches!(plant(&mut b).scram, Some((Trip::LevelLow, _))));
            frames(&mut b, 900);
            assert!(plant(&mut b).melted() == 0.0);
            assert!(!b.run.as_ref().unwrap().shift.as_ref().unwrap().done);
            fix(&mut b);
            assert_eq!(title(&b), "Ustaw moc dla miasta");
            finish(&mut b, "cwiczenia");
            assert!(!b.folder.join("dyzur.txt").exists());
        });
    });
}

/// Liczby z tekstow o awariach zgadzaja sie z modelem.
#[test]
fn liczby_o_awariach_sa_z_modelu() {
    use elektrownia::plan::{Fuel, Plan};
    use elektrownia::plant::{Trip, HOSE};
    use elektrownia::run::Run;
    let says = |name: &str, t: &str| { let c = &COURSES[called(name)]; assert!(c.about.contains(t) || c.end.contains(t) || c.steps.iter().any(|s| s.text.contains(t)), "{name}: nie ma {t}") };
    let make = |f: Fuel, blunt: bool| {
        let mut p = Plan::preset(f);
        for i in p.items.iter_mut().filter(|i| i.kind == Kind::Core) { i.blunt = blunt }
        Run::new(&p.check(), &p).unwrap()
    };
    // Czarnobyl: ksenon, czas jazdy pretow i skok mocy.
    let b = "Czarnobyl: przycisk awaryjny";
    says(b, "3000 pcm");
    assert!((make(Fuel::Rbmk, false).plant.poisoning() * 1.0e5 - 3000.0).abs() < 50.0);
    for blunt in [false, true] {
        let mut r = make(Fuel::Rbmk, blunt);
        r.night();
        let p = &mut r.plant;
        assert!(p.poisoning() * 1.0e5 > 3300.0 && p.rods < 0.01);
        p.trip(Trip::Manual);
        let from = p.time;
        while p.rods < 1.0 { p.run(0.1) }
        assert_eq!(p.shattered, !blunt);
        if blunt { assert!(p.peak < 260.0, "{}", p.peak) } else { assert!(p.peak > 10.0 * p.spec.rated, "{}", p.peak) }
        says(b, "18 sekund");
        assert!((p.time - from - 18.0).abs() < 0.6, "{}", p.time - from);
    }
    // Fukushima: bez niczyjej pomocy rdzen topi sie, zanim mina trzy godziny.
    let w = "Fukushima: przed falą";
    says(w, "9 barów");
    assert_eq!(HOSE[1], 9.0);
    says(w, "51 minut");
    says(w, "po trzech godzinach");
    let mut r = make(Fuel::Bwr, false);
    let plan = Plan::preset(Fuel::Bwr);
    r.fukushima();
    while r.plant.melted() == 0.0 && r.plant.time < 5.0 * 3600.0 {
        let dry = r.plant.backup.flooded;
        r.speed = 600.0;
        r.step(0.1, &plan);
        if r.plant.backup.flooded && !dry { assert!((r.plant.time - 51.0 * 60.0).abs() < 1.0) }
    }
    assert!((2.0..2.9).contains(&(r.plant.time / 3600.0)), "{}", r.plant.time / 3600.0);
    // TMI: stabilizator pelny, a cisnienie o polowe nizsze.
    says("Three Mile Island", "150 barów");
    says("Three Mile Island", "o połowę");
    let mut r = make(Fuel::Pwr, false);
    let plan = Plan::preset(Fuel::Pwr);
    let was = r.plant.primary.p;
    assert!((was - 150.0).abs() < 7.0, "{was}");
    r.three_mile();
    while r.plant.time < 900.0 { r.speed = 60.0; r.step(0.1, &plan) }
    let c = &r.plant.primary;
    assert!(c.level > 0.95 && c.void > 0.2 && (0.4..0.6).contains(&(c.p / was)), "{} {} {}", c.level, c.void, c.p);
    says("Ćwiczenia przed dyżurem", "20 minut");
    assert_eq!(elektrownia::shift::CHECK, 20.0 * 60.0);
}

/// Pomylki w lekcjach o czesciach elektrowni: kazda ma podpowiedz albo cofa do wlasciwego kroku.
#[test]
fn czesci_wybaczaja_pomylki() {
    use elektrownia::plant::Trip;
    fn valves() {
        let mut b = app(called("Po co są zawory"), "p-zawory", SCREENS[0]);
        until(&mut b, "Poczekaj chwilę");
        b.run.as_mut().unwrap().plant.bypass_auto = true;
        frames(&mut b, 3);
        assert!(["Patrz na ciśnienie", "Odbierz obejście automatowi"].contains(&title(&b)), "{}", title(&b));
        until(&mut b, "Poczekaj kilka minut");
        // Kto przegapi podpowiedz, rozerwie zbiornik i zaczyna od nowa.
        b.run.as_mut().unwrap().plant.run(3000.0);
        assert!(b.run.as_ref().unwrap().plant.ruptured);
        frames(&mut b, 3);
        fix(&mut b);
        assert_eq!(title(&b), "Zatrzymaj turbinę");
        until(&mut b, "Rozerwij rurę parową");
        spot(&mut b, "pekniecie");
        assert!(b.breaking);
        // Rura zasilajaca nie jest ta, o ktora chodzi.
        let feed = b.plan.pipes.iter().find(|p| b.check.role(p.id).0 == Role::Feed).unwrap().clone();
        let path = b.plan.path(&feed);
        let g = path.windows(2).max_by(|a, b| { let d = |g: &[[f32; 2]]| (g[1][0] - g[0][0]).abs() + (g[1][1] - g[0][1]).abs(); d(a).total_cmp(&d(b)) }).unwrap();
        let p = place(&b, [(g[0][0] + g[1][0]) / 2.0, (g[0][1] + g[1][1]) / 2.0]);
        click(&mut b, p);
        assert!(b.breaking && b.run.as_ref().unwrap().plant.hole.is_none());
        finish(&mut b, "zawory");
    }
    fn power() {
        let mut b = app(called("Gdy zabraknie prądu"), "p-prad", SCREENS[1]);
        until(&mut b, "Patrz na poziom wody");
        b.run.as_mut().unwrap().plant.restore();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Odetnij prąd");
        until(&mut b, "Policz czas");
        // Projekt nacisniety zamiast Dalej: i tak tam mielismy isc.
        b.run = None;
        frames(&mut b, 3);
        assert_eq!(title(&b), "Postaw akumulatory");
        b.start();
        frames(&mut b, 3);
        fix(&mut b);
        assert!(b.run.is_none());
        until(&mut b, "Poczekaj, aż się wyczerpią");
        b.run = None;
        frames(&mut b, 3);
        assert_eq!(title(&b), "Uruchom jeszcze raz");
        let id = b.plan.first(Kind::Battery).unwrap().id;
        b.plan.remove(id);
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Postaw akumulatory");
        finish(&mut b, "prad");
    }
    fn trials() {
        let mut b = app(called("Przejdź próby awarii"), "p-proby", SCREENS[2]);
        until(&mut b, "Postaw zbiornik pod azotem");
        assert!(b.trials.is_none());
        let id = b.plan.first(Kind::Diesel).unwrap().id;
        b.plan.item_mut(id).unwrap().at[1] += 390.0;
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Podnieś generator");
        until(&mut b, "Zdaj wszystkie próby");
        let extra = [0, 1].map(|_| b.a.plan.equip(Kind::Battery, 200.0));
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert!(slip(&b));
        for id in extra { b.plan.remove(id) }
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert!(!slip(&b));
        b.start();
        frames(&mut b, 3);
        fix(&mut b);
        assert!(b.run.is_none());
    }
    fn rules() {
        let mut b = app(called("Naucz elektrownię reagować"), "p-reguly", SCREENS[1]);
        until(&mut b, "Ustaw próg na ok. 20 kPa");
        b.a.automation(false);
        frames(&mut b, 3);
        assert_eq!(title(&b), "Otwórz automatykę");
        until(&mut b, "Ustaw próg na ok. 20 kPa");
        // Suwak na koncu to za wysoki prog.
        let r = b.spot.unwrap();
        click(&mut b, [r[0] + 0.8 * r[2], r[1] + r[3] / 2.0]);
        assert_eq!(title(&b), "Ustaw próg na ok. 20 kPa");
        until(&mut b, "Zamknij automatykę");
        b.check.rules = None;
        frames(&mut b, 3);
        assert_eq!(title(&b), "Dodaj regułę");
        until(&mut b, "Patrz na regułę przy pracy");
        b.run.as_mut().unwrap().plant.trip(Trip::Manual);
        frames(&mut b, 3);
        fix(&mut b);
        assert_eq!(title(&b), "Znowu zatrzymaj pompę");
        finish(&mut b, "reguly");
    }
    fn grow() {
        let mut b = app(called("Powiększ elektrownię"), "p-wieksza", SCREENS[3]);
        let size = |b: &mut Bot, k: Kind, w: f32| {
            let id = b.plan.first(k).unwrap().id;
            let i = b.plan.item_mut(id).unwrap();
            (i.at[0], i.size[0]) = (i.at[0] - (w - i.size[0]) / 2.0, w);
            b.check = b.plan.check();
            frames(b, 3);
        };
        until(&mut b, "Uruchom większy rdzeń");
        size(&mut b, Kind::Core, 90.0);
        assert_eq!(title(&b), "Poszerz rdzeń do 5,5 m");
        until(&mut b, "Zrób 2000 MW");
        // Ta sama elektrownia jeszcze raz: po dziesieciu minutach karta odsyla do projektu.
        b.start();
        b.run.as_mut().unwrap().plant.run(620.0);
        frames(&mut b, 3);
        fix(&mut b);
        assert!(b.run.is_none());
        // W zadaniu wolno zmienic takze turbine.
        size(&mut b, Kind::Turbine, 280.0);
        assert_eq!(title(&b), "Zrób 2000 MW");
        finish(&mut b, "wieksza");
    }
    std::thread::scope(|t| for f in [valves as fn(), power, trials, rules, grow] { t.spawn(f); });
}

/// Liczby w lekcjach o czesciach elektrowni.
#[test]
fn czesci_maja_liczby_z_modelu() {
    use elektrownia::plan::{Fuel, Plan};
    use elektrownia::plant::{Circle, Plant};
    let model = |p: &Plan| { let mut m = p.check().plant().unwrap(); m.run(20.0); m.time = 0.0; m };
    let wait = |p: &mut Plant, end: f64, f: &dyn Fn(&Plant) -> bool| { while !f(p) { assert!(p.time < end, "{:?}", p.events); p.run(0.5) } p.time };
    let bwr = Plan::preset(Fuel::Bwr);

    // Zawory: 60% mocy z obejsciem, a bez niego ok. 80 barow i wciaz rosnie.
    let mut p = model(&bwr);
    p.stop_turbine("Turbina odcięta ręcznie");
    p.run(60.0);
    assert!((0.55..0.66).contains(&(p.power() / p.spec.rated)) && p.scram.is_none());
    (p.bypass_auto, p.bypass_set) = (false, 0.0);
    wait(&mut p, 80.0, &|p| p.relief > 0.02);
    assert!(p.scram.is_some() && (77.0..83.0).contains(&p.vessel.s.p), "{}", p.vessel.s.p);
    p.relief_ok = false;
    wait(&mut p, 4000.0, &|p| p.ruptured);

    // Prad: godzina do czubka rdzenia, pol godziny pozniej topienie, a z akumulatorami cztery godziny.
    let mut p = model(&bwr);
    p.blackout();
    p.backup.on[0] = false;
    let bare = wait(&mut p, 9000.0, &|p| p.level() < p.spec.core[1] + 0.3);
    let melt = wait(&mut p, 9000.0, &|p| p.melted() > 0.0);
    assert!((3000.0..4200.0).contains(&bare) && (1200.0..2100.0).contains(&(melt - bare)), "{bare} {melt}");
    let mut p = model(&elektrownia::lesson::Lesson::new(called("Gdy zabraknie prądu")).model);
    p.blackout();
    p.backup.on[0] = false;
    let long = wait(&mut p, 20000.0, &|p| p.backup.hours() < 0.05);
    assert!((13000.0..15500.0).contains(&long) && p.level() > p.spec.core[1], "{long}");

    // Proby: cena wzoru i tansza droga.
    let safe = elektrownia::lesson::Lesson::new(called("Przejdź próby awarii")).model;
    let price = |k: Kind| safe.price(safe.first(k).unwrap());
    assert!(elektrownia::trial::cost(&safe) <= elektrownia::trial::BUDGET && elektrownia::trial::BUDGET == 350.0);
    assert_eq!(price(Kind::Accumulator) - price(Kind::Injection), 20.0);
    assert!(safe.dry(safe.first(Kind::Diesel).unwrap()));

    // Automatyka: proznia zwykle i przy odcieciu turbiny.
    let mut p = model(&bwr);
    assert!((11.0..13.0).contains(&(100.0 * p.back())));
    let n = p.pumps.iter().position(|x| x.of == Circle::Cool).unwrap();
    p.press(n);
    let t = wait(&mut p, 60.0, &|p| !p.turbine_on);
    assert!((28.0..40.0).contains(&t) && (32.0..36.0).contains(&(100.0 * p.back())), "{t} {}", p.back());

    // Wieksza elektrownia: krok po kroku tak, jak w lekcji.
    let size = |p: &mut Plan, k: Kind, a: usize, v: f32| { let id = p.first(k).unwrap().id; p.item_mut(id).unwrap().size[a] = v };
    let mut plan = bwr.clone();
    let p = model(&plan);
    assert!((1350.0..1400.0).contains(&p.electric) && (3900.0..4000.0).contains(&p.power()));
    size(&mut plan, Kind::Core, 0, 110.0);
    let p = model(&plan);
    assert!(p.electric < 1.0 && p.scram.is_some() && (1.45..1.55).contains(&(p.spec.rated / 3926.0)));
    size(&mut plan, Kind::Turbine, 0, 270.0);
    let mut p = model(&plan);
    p.run(300.0);
    assert!((1800.0..1980.0).contains(&p.electric) && p.scram.is_none());
    assert!(plan.check().room[0] > 0.95 && plan.check().room[1..].iter().all(|&v| v < 0.7));
}

/// W gotowych projektach nic nie hamuje rdzenia, wiec panel nie pokazuje waskich gardel.
#[test]
fn gotowe_projekty_pasuja_do_siebie() {
    for f in elektrownia::plan::Fuel::ALL {
        let c = elektrownia::plan::Plan::preset(f).check();
        assert!(c.room.iter().chain(c.ring.iter().flatten()).all(|v| (v - 1.0).abs() < 0.05), "{f:?} {:?}", c.room);
    }
}

/// Naturalne pomylki: gracz rusza cos, o co lekcja nie prosi. Zadna nie moze zablokowac lekcji bez podpowiedzi.
#[test]
fn psoty_nie_blokuja_lekcji() {
    use elektrownia::plant::Trip;
    type Prank = fn(&mut elektrownia::plant::Plant);
    let auto: Prank = |p| p.auto = false;
    let stop: Prank = |p| p.trip(Trip::Manual);
    let relief: Prank = |p| p.relief_ok = false;
    let turbine: Prank = |p| p.turbine_on = false;
    let list: [(&str, &str, Prank); 23] = [
        ("Reaktor w rakiecie", "Poczekaj, aż rury ostygną", |p| p.open_tank(false)),
        ("Reaktor w rakiecie", "Rozgrzej rdzeń", auto),
        ("Reaktor w rakiecie", "Rozgrzej rdzeń", |p| p.fail_drum()),
        ("Reaktor w rakiecie", "Dojdź do pełnego ciągu", |p| p.fail_pump()),
        ("Reaktor w rakiecie", "Poczekaj, aż pompa zwolni", |p| p.fail_valve()),
        ("Pęknięta rurka", "Przebij jedną rurkę", stop),
        ("Pęknięta rurka", "Patrz na mierniki", stop),
        ("Pęknięta rurka", "Patrz na mierniki", turbine),
        ("Ćwiczenia przed dyżurem", "Ustaw moc dla miasta", auto),
        ("Ćwiczenia przed dyżurem", "Poczekaj na właściwą moc", auto),
        ("Po co są zawory", "Poczekaj chwilę", auto),
        ("Po co są zawory", "Poczekaj chwilę", relief),
        ("Po co są zawory", "Poczekaj kilka minut", |p| p.bypass_auto = true),
        ("Po co są zawory", "Patrz na wyciek", auto),
        ("Cisza pod wodą", "Poczekaj na skutek", auto),
        ("Cisza pod wodą", "Poczekaj na skutek", turbine),
        ("Dwa obiegi wody", "Zgadnij, czy woda wrze", |p| p.stuck = true),
        ("Fukushima: przed falą", "Patrz, co robi woda", relief),
        ("Naucz elektrownię reagować", "Patrz na regułę przy pracy", turbine),
        ("Powiększ PWR", "Patrz na stabilizator", auto),
        ("Powiększ PWR", "Patrz na maszyny", relief),
        ("Powiększ PWR", "Patrz na maszyny", auto),
        ("Powiększ PWR", "Patrz, ile wody zostanie", auto),
    ];
    std::thread::scope(|t| {
        for (n, (name, step, prank)) in list.into_iter().enumerate() {
            t.spawn(move || {
                let mut b = app(called(name), &format!("psota-{n}"), SCREENS[0]);
                until(&mut b, step);
                prank(plant(&mut b));
                finish(&mut b, &format!("{name}, {step}, psota {n}"));
            });
        }
    });
}

/// Ile sekund przed ekranem trwa kazdy krok lekcji, gdy ktos robi od razu to, co podswietlone.
fn clocked(name: &str) {
    let mut b = app(called(name), "zegar", SCREENS[0]);
    // Kule stygna osiem godzin, a szybciej niz 600x sie nie da.
    let most = if name == "Zbuduj reaktor z kul" { 60.0 } else { 40.0 };
    for (k, s) in COURSES[called(name)].steps.iter().enumerate() {
        let from = b.time;
        while b.lesson.as_ref().unwrap().at == k {
            act(&mut b);
            frames(&mut b, 6);
            assert!(b.time - from < most, "{name}: {}: ponad {most} s", s.title);
        }
        println!("{name}: {}: {:.0} s", s.title, b.time - from);
    }
}
/// Krotkie czekanie w lekcjach o paliwie.
#[test]
fn w_lekcjach_o_paliwie_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in ["Wodór pod dachem", "Koszulki paliwa", "Wzbogacanie uranu", "Wymiana paliwa", "Basen i błysk"] { t.spawn(move || clocked(name)); });
}

/// Liczby, o ktorych mowi lekcja o silniku statku, i czas czekania na kolejne kroki.
#[test]
fn lekcja_o_silniku_mowi_prawde() {
    const NAME: &str = "Reaktor w rakiecie";
    std::thread::scope(|t| {
        t.spawn(|| clocked(NAME));
        t.spawn(|| {
            let mut b = app(called(NAME), "silnik", SCREENS[0]);
            until(&mut b, "Zacznij od zimnego silnika");
            let full = b.run.as_ref().unwrap().plant.rocket.clone();
            assert!((70.0..76.0).contains(&full.thrust) && (860.0..890.0).contains(&full.isp));
            until(&mut b, "Porównaj oba wskaźniki");
            let slow = b.run.as_ref().unwrap().plant.rocket.clone();
            // Ciag spadl o ponad polowe, a impuls wlasciwy prawie sie nie zmienil i dalej jest prawie dwa razy wiekszy niz 450 s.
            assert!(slow.thrust < 0.5 * full.thrust && slow.isp > 0.95 * full.isp && slow.isp > 1.8 * 450.0, "{} kN {} s", slow.thrust, slow.isp);
            assert!(slow.cracks == 0.0 && slow.haste < 80.0);
            until(&mut b, "Zrozum, po co był zapas");
            let p = plant(&mut b).clone();
            assert!(p.scram.is_some() && p.rocket.peak < 900.0 && p.rocket.cracks < 0.01 && p.rocket.tank > p.spare(), "{:?}", p.events);
        });
    });
}

/// Pomylki w lekcji o wodorze: ratunek za wczesnie, wybuch mimo upustu, wylaczony filtr.
#[test]
fn lekcja_o_wodorze_wybacza_pomylki() {
    use elektrownia::plant::Source;
    const NAME: &str = "Wodór pod dachem";
    fn hurry(b: &mut Bot) {
        let r = b.run.as_mut().unwrap();
        (r.paused, r.speed) = (false, 600.0);
    }
    std::thread::scope(|t| {
        t.spawn(|| {
            let mut b = app(called(NAME), "wodor-1", SCREENS[0]);
            until(&mut b, "Poczekaj, aż rdzeń wyschnie");
            // Upust otwarty, zanim lekcja o niego poprosi.
            plant(&mut b).hatch = true;
            frames(&mut b, 3);
            fix(&mut b);
            assert!(!plant(&mut b).hatch);
            // Zawory i wozy ratuja rdzen, wiec wodoru by nie bylo.
            (plant(&mut b).blow, plant(&mut b).trucks) = (true, true);
            frames(&mut b, 3);
            fix(&mut b);
            assert_eq!(title(&b), "Cofnij się do 11 marca 2011");
            until(&mut b, "Zgadnij, gdzie wybuchnie");
            plant(&mut b).hatch = true;
            frames(&mut b, 3);
            fix(&mut b);
            assert!(!plant(&mut b).hatch);
            finish(&mut b, "wodor-1");
        });
        t.spawn(|| {
            let mut b = app(called(NAME), "wodor-2", SCREENS[1]);
            until(&mut b, "Otwórz upust");
            assert!(b.run.as_ref().unwrap().paused);
            // Gracz puszcza czas i czeka, az budynek wybuchnie.
            hurry(&mut b);
            wait(&mut b, "wybuch", slip);
            assert!(plant(&mut b).exploded);
            fix(&mut b);
            assert_eq!(title(&b), "Zacznij ten dzień jeszcze raz");
            until(&mut b, "Patrz na ciśnienie");
            plant(&mut b).hatch = false;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Otwórz upust");
            until(&mut b, "Poczekaj na filtr");
            plant(&mut b).backup.on[Source::Filter as usize] = false;
            for _ in 0..400 { if slip(&b) { break } hurry(&mut b); frames(&mut b, 10) }
            assert!(plant(&mut b).exploded);
            fix(&mut b);
            assert_eq!(title(&b), "Zacznij ten dzień ostatni raz");
            finish(&mut b, "wodor-2");
        });
        t.spawn(|| {
            let mut b = app(called(NAME), "wodor-3", SCREENS[2]);
            until(&mut b, "Uruchom jeszcze raz");
            let id = b.plan.first(Kind::Filter).unwrap().id;
            b.plan.remove(id);
            b.check = b.plan.check();
            frames(&mut b, 3);
            assert_eq!(title(&b), "Postaw filtr upustu");
            until(&mut b, "Poczekaj na filtr");
            // Projekt w srodku dnia: wystarczy uruchomic jeszcze raz.
            b.run = None;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Uruchom jeszcze raz");
            finish(&mut b, "wodor-3");
        });
        for (n, step) in ["Poczekaj, aż rdzeń wyschnie", "Patrz na obudowę", "Patrz na ciśnienie", "Poczekaj na filtr"].into_iter().enumerate() {
            t.spawn(move || for prank in 0..5 {
                let mut b = app(called(NAME), &format!("wodor-psota-{n}-{prank}"), SCREENS[0]);
                until(&mut b, step);
                let p = plant(&mut b);
                match prank {
                    0 => p.auto = false,
                    1 => p.relief_ok = false,
                    2 => p.injection_ok = false,
                    3 => p.backup.on[Source::Diesel as usize] = false,
                    _ => (p.blow, p.trucks) = (true, true),
                }
                finish(&mut b, &format!("{step}, psota {prank}"));
            });
        }
    });
}

/// Liczby z lekcji o wodorze: trzy takie same dni, z upustem, z filtrem i bez niczego.
#[test]
fn lekcja_o_wodorze_mowi_prawde() {
    use elektrownia::plan::{Fuel, Plan};
    use elektrownia::run::Run;
    const NAME: &str = "Wodór pod dachem";
    let says = |t: &str| { let c = &COURSES[called(NAME)]; assert!(c.end.contains(t) || c.steps.iter().any(|s| s.text.contains(t)), "nie ma {t}") };
    let clean = Plan::preset(Fuel::Bwr);
    let filtered = elektrownia::lesson::Lesson::new(called(NAME)).model;
    // Zwraca dawke przy ogrodzeniu trzy i pol godziny po trzesieniu.
    let day = |plan: &Plan, vent: bool| {
        let mut r = Run::new(&plan.check(), plan).unwrap();
        r.fukushima();
        let (mut top, mut boom, mut melt) = (0.0f64, 0.0, 0.0);
        while r.plant.time < 3.5 * 3600.0 {
            r.speed = 60.0;
            r.step(0.1, plan);
            let p = &mut r.plant;
            if vent && p.dry > 1200.0 { p.hatch = true }
            if p.events.iter().any(|e| e.1.starts_with("Koszulki paliwa płoną")) { assert!(p.dry > 1200.0 || p.time > 9000.0) } else { assert!(p.dry <= 1201.0 && p.hydrogen < 5.0) }
            if p.loose > 0.0 { assert!(p.containment > 4.0 || p.exploded) }
            if p.exploded && boom == 0.0 { boom = p.time - p.scram.unwrap().1 }
            if !p.exploded { top = top.max(p.containment) }
            melt = p.melted();
        }
        println!("upust {vent}: dawka {} uSv/h, najwyzej {top:.2} bar, wybuch po {:.2} h, stopione {melt:.2}, otwarty {}", r.plant.dose.outside, boom / 3600.0, r.plant.hatch);
        (r.plant.dose.outside, top, boom, melt)
    };
    let (none, vent, filter) = std::thread::scope(|t| {
        let all = [(&clean, false), (&clean, true), (&filtered, false)].map(|(p, v)| t.spawn(move || day(p, v)));
        let [a, b, c] = all.map(|h| h.join().unwrap());
        (a, b, c)
    });
    says("Powyżej 1200 °C");
    says("Powyżej 4 barów");
    says("prawie trzy godziny temu");
    assert!((2.75 * 3600.0..3.0 * 3600.0).contains(&none.2) && none.1 > 4.1);
    says("kilka razy mniejsza");
    assert!(vent.2 == 0.0 && vent.1 < 2.5 && (3.0..9.0).contains(&(none.0 / vent.0)) && vent.0 > 10_000.0);
    says("prawie do 4 barów");
    says("kilkaset razy mniejsza");
    assert!(filter.2 == 0.0 && (3.7..4.0).contains(&filter.1) && (300.0..999.0).contains(&(vent.0 / filter.0)));
    assert!((filter.3 - vent.3).abs() < 0.05);
}

/// Zmienia rdzen na rysunku tak, jak zrobilby to gracz w panelu.
fn recore(b: &mut Bot, f: impl Fn(&mut elektrownia::plan::Item)) {
    let id = b.plan.first(Kind::Core).unwrap().id;
    f(b.plan.item_mut(id).unwrap());
    b.check = b.plan.check();
    frames(b, 3);
}
/// Kontrolki elementu sa w panelu dopiero po jego zaznaczeniu.
fn choose(b: &mut Bot, k: Kind) {
    let at = place(b, b.plan.first(k).unwrap().center());
    click(b, at);
}

fn press(b: &mut Bot, key: elektrownia::app::Key) {
    let t = b.touch;
    b.a.frame(&Input { mouse: [-1.0e6; 2], keys: vec![ctrl(key)], touch: t, ..Default::default() }, b.w, b.h, 1.0 / 60.0);
    frames(b, 3);
}

/// Pomylki w lekcjach o koszulkach i wzbogaceniu: inne paliwo, usuniety rdzen, rozruch za wczesnie, wybuch.
#[test]
fn lekcje_o_paliwie_wybaczaja_pomylki() {
    use elektrownia::clad::Clad;
    use elektrownia::plan::Fuel;
    use elektrownia::plant::{Plant, Source};
    std::thread::scope(|t| {
        t.spawn(|| for s in &SCREENS[..3] {
            let mut b = app(called("Koszulki paliwa"), &format!("koszulki-{}", s.0), *s);
            until(&mut b, "Patrz na koszulki");
            // Diesel wlaczony z powrotem: trzeba go znow wylaczyc.
            plant(&mut b).backup.on[Source::Diesel as usize] = true;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Wyłącz diesla");
            until(&mut b, "Wybierz stal");
            // Uruchomiona ze starymi koszulkami.
            b.start();
            frames(&mut b, 3);
            assert_eq!(title(&b), "Wybierz stal");
            fix(&mut b);
            assert!(b.run.is_none());
            // Inny reaktor w panelu: karta mowi, ktory przycisk go cofa, a przedtem kaze zaznaczyc rdzen.
            recore(&mut b, |i| i.fuel = Fuel::Pwr);
            assert!(slip(&b) && b.spot.is_none());
            choose(&mut b, Kind::Core);
            mend(&mut b);
            assert_eq!(b.plan.first(Kind::Core).unwrap().fuel, Fuel::Bwr);
            until(&mut b, "Uruchom ze stalą");
            recore(&mut b, |i| i.clad = Clad::Zircon);
            assert_eq!(title(&b), "Wybierz stal");
            until(&mut b, "Wybierz ceramikę");
            assert_eq!(b.plan.first(Kind::Core).unwrap().clad, Clad::Steel);
            // Projekt w srodku awarii.
            until(&mut b, "Poczekaj tyle samo");
            b.run = None;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Uruchom z ceramiką");
            finish(&mut b, s.0);
        });
        t.spawn(|| {
            let mut b = app(called("Koszulki paliwa"), "koszulki-wybuch", SCREENS[0]);
            // Czas zostal puszczony i budynek wybuchl, zanim ktos przeczytal wynik: Projekt dalej wystarcza.
            until(&mut b, "Zapamiętaj wynik");
            (b.run.as_mut().unwrap().paused, b.run.as_mut().unwrap().speed) = (false, 600.0);
            wait(&mut b, "wybuch", |b| b.run.as_ref().unwrap().plant.exploded);
            act(&mut b);
            frames(&mut b, 3);
            assert!(title(&b) == "Wróć do projektu" && !slip(&b));
            finish(&mut b, "koszulki-wybuch");
        });
        t.spawn(|| for s in &SCREENS[..3] {
            let mut b = app(called("Wzbogacanie uranu"), &format!("uran-{}", s.0), *s);
            b.start();
            frames(&mut b, 3);
            assert_eq!(title(&b), "Włóż uran z kopalni");
            fix(&mut b);
            assert!(b.run.is_none());
            // Rdzen usuniety i cofniety. Na telefonie jest do tego przycisk.
            choose(&mut b, Kind::Core);
            press(&mut b, elektrownia::app::Key::Delete);
            assert!(slip(&b) && b.plan.first(Kind::Core).is_none());
            if b.touch { fix(&mut b) } else { press(&mut b, elektrownia::app::Key::Z) }
            assert!(!slip(&b) && title(&b) == "Włóż uran z kopalni");
            until(&mut b, "Dobierz paliwo na dwa lata");
            // Za mocne paliwo nie zalicza zadania i niczego nie cofa.
            recore(&mut b, |i| i.enrich = 10.0);
            assert_eq!(title(&b), "Dobierz paliwo na dwa lata");
            until(&mut b, "Uruchom z nowym paliwem");
            recore(&mut b, |i| i.enrich = 0.0);
            assert_eq!(title(&b), "Dobierz paliwo na dwa lata");
            finish(&mut b, s.0);
        });
        type Prank = fn(&mut Plant);
        let list: [(&str, &str, Prank); 7] = [
            ("Koszulki paliwa", "Patrz na koszulki", |p| p.auto = false),
            ("Koszulki paliwa", "Patrz na koszulki", |p| p.relief_ok = false),
            ("Koszulki paliwa", "Poczekaj kilka minut", |p| p.auto = false),
            ("Koszulki paliwa", "Poczekaj kilka minut", |p| p.trip(elektrownia::plant::Trip::Manual)),
            ("Koszulki paliwa", "Poczekaj tyle samo", |p| p.restore()),
            ("Wzbogacanie uranu", "Poczekaj kilka minut", |p| p.auto = false),
            ("Wzbogacanie uranu", "Poczekaj kilka minut", |p| p.trip(elektrownia::plant::Trip::Manual)),
        ];
        for (n, (name, step, prank)) in list.into_iter().enumerate() {
            t.spawn(move || {
                let mut b = app(called(name), &format!("paliwo-psota-{n}"), SCREENS[0]);
                until(&mut b, step);
                prank(plant(&mut b));
                finish(&mut b, &format!("{name}, {step}, psota {n}"));
            });
        }
    });
}

/// Liczby z lekcji o koszulkach i wzbogaceniu.
#[test]
fn lekcje_o_paliwie_mowia_prawde() {
    use elektrownia::clad::Clad;
    use elektrownia::plan::{Fuel, Plan};
    use elektrownia::plant::Plant;
    let says = |n: &str, t: &str| { let c = &COURSES[called(n)]; assert!(c.end.contains(t) || c.steps.iter().any(|s| s.text.contains(t) || s.hint.is_some_and(|h| h.1.contains(t))), "{n}: nie ma {t}") };
    let make = |c: Clad, e: f32| -> Plant {
        let mut p = Plan::preset(Fuel::Bwr);
        let id = p.first(Kind::Core).unwrap().id;
        let i = p.item_mut(id).unwrap();
        (i.clad, i.enrich) = (c, e);
        let mut m = p.check().plant().unwrap();
        m.run(20.0);
        m.time = 0.0;
        m
    };
    // Woda, wodor i stopienie po 5400 s oraz chwila, w ktorej zaczyna sie topic.
    let dry = |c: Clad| {
        let mut p = make(c, 0.0);
        p.blackout();
        p.backup.on[0] = false;
        let (mut now, mut melt, mut bare) = ((0.0, 0.0, 0.0), 0.0, 0.0);
        while melt == 0.0 || p.time < 5701.0 {
            p.run(1.0);
            if bare == 0.0 && p.bare() > 0.0 { bare = p.time }
            if melt == 0.0 && p.melted() > 0.0 { melt = p.time }
            // Z cyrkonem karta czeka na swoje liczby.
            if p.time <= 5401.0 || c == Clad::Zircon && (now.0 < 600.0 || now.1 < 0.34) && p.time < 5700.0 { now = (p.hydrogen, p.melted(), p.dry) }
            assert!(p.time < 12000.0);
        }
        println!("{c:?}: {now:?}, odsloniety po {bare:.0} s, topi sie po {melt:.0} s");
        (now, melt, bare)
    };
    let [z, s, c] = std::thread::scope(|t| Clad::ALL.map(|c| t.spawn(move || dry(c))).map(|h| h.join().unwrap()));
    let n = "Koszulki paliwa";
    says(n, "w godzinę");
    assert!((3000.0..3900.0).contains(&z.2));
    says(n, "półtorej godziny");
    says(n, "ponad 600 kg");
    says(n, "ponad jedna trzecia");
    assert!((600.0..700.0).contains(&z.0.0) && (0.34..0.5).contains(&z.0.1));
    // Gracz moze odciac prad pozno: krok czeka, az liczby obok karty zgadzaja sie z jej tekstem.
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-koszulki-pozno");
    a.learn(called(n));
    a.start();
    let step = COURSES[called(n)].steps.iter().find(|s| s.title == "Patrz na koszulki").unwrap();
    let Goal::Do(_, done) = &step.goal else { panic!() };
    let mut p = make(Clad::Zircon, 0.0);
    p.run(1800.0);
    p.blackout();
    p.backup.on[0] = false;
    a.run.as_mut().unwrap().plant = p;
    while !done(&a) {
        let p = &mut a.run.as_mut().unwrap().plant;
        p.run(10.0);
        assert!(p.time < 9000.0, "{:.0} kg, {:.2}", p.hydrogen, p.melted());
    }
    let p = &a.run.as_ref().unwrap().plant;
    assert!((600.0..700.0).contains(&p.hydrogen) && (0.34..0.5).contains(&p.melted()), "{:.0} kg, {:.2} po {:.0} s", p.hydrogen, p.melted(), p.time);
    says(n, "topi się później");
    says(n, "dziesięć razy mniej ciepła");
    says(n, "Wodór też robi");
    assert!(s.0.0 > 500.0 && s.1 > z.1 + 600.0 && (9.0..12.0).contains(&(Clad::Zircon.heat() / Clad::Steel.heat())));
    says(n, "niecałe 2 kilogramy");
    says(n, "trzy kwadranse później");
    assert!((1.0..2.0).contains(&c.0.0) && c.0.1 == 0.0 && c.0.2 > 1700.0 && (2600.0..3000.0).contains(&(c.1 - z.1)));
    says(n, &format!("{:.0} mln zł", Clad::Carbide.price()));
    let mut p = make(Clad::Steel, 0.0);
    p.run(300.0);
    says(n, "pręty na 22%");
    says(n, "ok. 8%");
    assert!((p.rods - 0.22).abs() < 0.005 && (0.91..0.93).contains(&(p.power() / p.spec.rated)) && p.scram.is_none());
    let p = make(Clad::Carbide, 0.0);
    assert!((p.power() / p.spec.rated - 1.0).abs() < 0.02);

    let n = "Wzbogacanie uranu";
    let mut p = make(Clad::Zircon, 0.7);
    p.run(300.0);
    says(n, "0,7%");
    says(n, "kilka procent mocy");
    assert!((p.rods - 0.22).abs() < 0.005 && (0.015..0.06).contains(&(p.power() / p.spec.rated)) && p.scram.is_none());
    assert_eq!(Fuel::Heavy.spec().feed.normal, 0.7);
    says(n, "4,2%");
    says(n, "sześć razy");
    assert!((Fuel::Bwr.spec().feed.normal - 4.2).abs() < 1e-6);
    let (a, b) = (make(Clad::Zircon, 0.0), make(Clad::Zircon, 5.0));
    println!("zapas {:.0} i {:.0} dni, prety {:.2} i {:.2}, moc {:.0} i {:.0}", a.left(), b.left(), a.rods, b.rods, a.power(), b.power());
    says(n, "niecałe osiem miesięcy");
    assert!((7.3..8.0).contains(&(a.left() / 30.4)));
    says(n, "prawie trzy lata");
    assert!((2.7..3.0).contains(&(b.left() / 365.0)) && a.left() < 730.0);
    says(n, "Pręty siedzą głębiej");
    assert!(b.rods > a.rods + 0.05 && a.rods > 0.1 && (a.power() / b.power() - 1.0).abs() < 0.01 && (a.power() / a.spec.rated - 1.0).abs() < 0.02);
}

/// Jeden ruch dzwigu bez patrzenia na lekcje: hak jedzie i chwyta albo puszcza, jezeli mu wolno.
fn haul(b: &mut Bot, q: elektrownia::hall::Spot) {
    let h = hall(b);
    if h.busy.is_some() || !h.spots().contains(&q) { return }
    h.aim(Some(q), [0.0; 2]);
    h.then = true;
    let was = h.load.is_some();
    for _ in 0..200 {
        frames(b, 5);
        if hall(b).load.is_some() != was || hall(b).goal.is_none() || b.run.as_ref().unwrap().paused { return }
    }
}

/// Gracz przestawia w hali, co chce, wychodzi, zamawia, wlewa bor i zamyka reaktor. Lekcja zawsze da sie dokonczyc.
#[test]
fn lekcje_w_hali_wybaczaja_pomylki() {
    std::thread::scope(|t| {
        for name in ["Wymiana paliwa", "Basen i błysk", ACID] {
            for k in 2..COURSES[called(name)].steps.len() {
                for seed in 0..6u64 {
                    t.spawn(move || {
                        let mut b = app(called(name), &format!("hala-{seed}-{k}"), SCREENS[seed as usize % 4]);
                        let step = COURSES[called(name)].steps[k].title;
                        until(&mut b, step);
                        let mut z = 7919 * (k as u64 + 31 * seed) + 12345;
                        let mut roll = |n: usize| { z = z.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (z >> 33) as usize % n };
                        for _ in 0..6 + 3 * seed {
                            let r = b.a.run.as_mut().unwrap();
                            match roll(14) {
                                0 => { let on = b.in_hall(); b.enter(!on) }
                                1 => { hall(&mut b).order(); }
                                2 => hall(&mut b).dose_boron(),
                                3 => r.paused = !r.paused,
                                4 => if r.plant.outage && r.hall.as_ref().unwrap().blocked(&r.plant).is_none() { r.close_up(); b.enter(false) },
                                5 => if !r.plant.outage { r.plant.trip(elektrownia::plant::Trip::Manual); r.plant.run(60.0); r.open_up(); },
                                6 => b.bay = roll(5),
                                _ => { let list = hall(&mut b).spots(); if let Some(q) = (!list.is_empty()).then(|| list[roll(list.len())]) { haul(&mut b, q) } }
                            }
                            frames(&mut b, 10);
                            if b.lesson.as_ref().unwrap().step().is_none() { return }
                        }
                        finish(&mut b, &format!("{name}, {step}, los {seed}"));
                    });
                }
            }
        }
    });
}

/// Trzy klopoty z zadania: wypadek za wczesnie, brak swiezych kaset i zuzyta kaseta wstawiona z powrotem.
#[test]
fn lekcje_w_hali_naprawiaja_klopoty() {
    use elektrownia::hall::Spot;
    let mut b = typ("Basen i błysk", "wczesny", 0);
    until(&mut b, "Postaw świeżą kasetę w basenie");
    for n in 0..3 { haul(&mut b, Spot::Truck(n)); haul(&mut b, Spot::Rack(2 + n)) }
    frames(&mut b, 120);
    assert!(hall(&mut b).live && slip(&b), "{}", title(&b));
    fix(&mut b);
    wait(&mut b, "zgaszona", |b| !b.a.run.as_ref().unwrap().hall.as_ref().unwrap().live);
    until(&mut b, "Zgaś reakcję!");
    assert!(b.run.as_ref().unwrap().paused);
    // Tym razem bor zamiast dzwigu.
    hall(&mut b).dose_boron();
    b.run.as_mut().unwrap().paused = false;
    finish(&mut b, "wypadek za wcześnie");

    let mut b = typ("Wymiana paliwa", "bez-swiezych", 1);
    until(&mut b, "Wyjmij najciemniejszą kasetę");
    let h = hall(&mut b);
    h.truck = None;
    for r in h.racks.iter_mut().filter(|r| r.is_some_and(|r| r.fresh())) { r.as_mut().unwrap().broken = true }
    until(&mut b, "Odłóż ją do basenu");
    let gap = hall(&mut b).core.iter().position(|c| !c).unwrap();
    haul(&mut b, Spot::Core(gap));
    frames(&mut b, 3);
    assert_eq!(title(&b), "Wyjmij najciemniejszą kasetę");
    finish(&mut b, "brak świeżych");

    // Wyjscie z hali i awaria elektrowni: najpierw droga powrotna, a potem przycisk od nowa.
    let mut b = typ("Basen i błysk", "awaria", 2);
    until(&mut b, "Dostaw trzecią");
    b.enter(false);
    frames(&mut b, 3);
    mend(&mut b);
    assert!(b.in_hall());
    b.a.run.as_mut().unwrap().plant.blackout();
    frames(&mut b, 3);
    mend(&mut b);
    assert!(b.a.run.as_ref().unwrap().plant.scram.is_none());
    finish(&mut b, "awaria w czasie lekcji");
}

/// Liczby i zdania w lekcjach o hali zgadzaja sie z modelem.
#[test]
fn lekcje_w_hali_mowia_prawde() {
    use elektrownia::hall::{multiply, Rod, COOL, LIMIT, STEP};
    let says = |name: &str, t: &str| assert!(COURSES[called(name)].steps.iter().any(|s| s.text.contains(t)), "{name}: nie ma {t}");
    let row = |n: usize| multiply(&(0..n).map(|n| (n as f32 * STEP, 1.0, 1.0, false)).collect::<Vec<_>>());
    let two = |v: f64| format!("{v:.2}").replace('.', ",");
    says("Basen i błysk", &format!("Jedna kaseta w wodzie ma {}", two(row(1))));
    says("Basen i błysk", &format!("mają już {}", two(row(2))));
    says("Basen i błysk", &format!("poniżej {}", two(LIMIT)));
    says("Basen i błysk", &format!("mniej niż {COOL:.0} kW"));
    assert!(row(2) < LIMIT && row(3) > 1.0);
    let old = |years: f64| Rod { burn: 45.0, age: 365.0 * years, broken: false, checked: true }.heat(45.0);
    assert!((4.5..5.5).contains(&(old(1.0) / old(5.0))), "{}", old(1.0) / old(5.0));

    // Zgaszenie od razu po zatrzymaniu czasu ratuje paliwo, a zaloga przedluza prace o miesiace.
    let mut b = typ("Basen i błysk", "prawda", 0);
    until(&mut b, "Zgaś reakcję!");
    let h = hall(&mut b);
    assert!(h.pool.k > 1.0 && h.dose > 50.0, "{} {}", h.pool.k, h.dose);
    finish(&mut b, "zgaszenie");
    let h = hall(&mut b);
    assert!(h.accidents == 1 && h.racks.iter().flatten().all(|r| !r.broken) && h.casks() == 1, "{}", h.accidents);
    let mut b = typ("Wymiana paliwa", "prawda", 0);
    let was = { frames(&mut b, 1); until(&mut b, "Otwórz wymianę paliwa"); plant(&mut b).left() };
    until(&mut b, "Zobacz, co zrobiła załoga");
    let now = plant(&mut b).left();
    println!("paliwo na {was:.0} -> {now:.0} dni, wymienione {}", hall(&mut b).changed);
    assert!(now > was + 60.0 && hall(&mut b).changed == 4 && hall(&mut b).accidents == 0);
}

/// Krotkie czekanie w lekcjach o ratowaniu elektrowni.
#[test]
fn w_lekcjach_o_ratunku_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in RESCUE { t.spawn(move || clocked(name)); });
}
const RESCUE: [&str; 3] = ["Pęknięta rurka w CANDU", "Duży wyciek", "CANDU: rury bez wody"];

/// Liczby i obietnice z lekcji o ratowaniu elektrowni.
#[test]
fn lekcje_o_ratunku_mowia_prawde() {
    use elektrownia::plan::Fuel;
    use elektrownia::plant::{Break, Plant, Trip};
    let says = |n: &str, t: &str| { let c = &COURSES[called(n)]; assert!(c.about.contains(t) || c.end.contains(t) || c.steps.iter().any(|s| s.text.contains(t)), "{n}: nie ma {t}") };
    let ready = |f: Fuel| { let mut p = Plant::new(f.spec()); p.run(60.0); p };
    let full = |p: &Plant| !p.primary.boiling && p.primary.void < 0.01 && p.bare() == 0.0;
    // Cztery ruchy z lekcji; zwraca, ile wody ucieklo do ich konca [t].
    let save = |p: &mut Plant| {
        p.tube = true;
        p.run(150.0);
        p.trip(Trip::Manual);
        (p.bypass_auto, p.bypass_set) = (false, 1.0);
        let mut t = 0;
        while !full(p) || p.primary.p > 20.0 || t < 60 { p.run(1.0); t += 1; assert!(t < 1200, "{} bar, para {}", p.primary.p, p.primary.void) }
        p.injection_ok = false;
        p.primary.lost / 1000.0
    };
    std::thread::scope(|t| {
        t.spawn(|| {
            let n = "Pęknięta rurka w CANDU";
            let mut p = ready(Fuel::Heavy);
            says(n, &format!("{:.0} barów, a w wytwornicy {:.0}", p.primary.p, p.vessel.s.p));
            let was = p.dose.inside;
            p.tube = true;
            while p.scram.is_none() { p.run(1.0); if p.time < 300.0 { assert!((p.dose.inside / was - 1.0).abs() < 0.05) } }
            let (m, lost) = (p.scram.unwrap().1 / 60.0 - 1.0, p.primary.lost / 1000.0);
            p.run(4.0 * 3600.0 - m * 60.0);
            println!("CANDU, rurka: SCRAM po {m:.1} min, uciekło {lost:.1} t, po 4 h {:.0} t", p.primary.lost / 1000.0);
            says(n, "po kwadransie");
            says(n, "kilkanaście ton");
            says(n, "ok. 160 ton");
            assert!((13.0..17.0).contains(&m) && (11.0..19.0).contains(&lost) && (150.0..170.0).contains(&(p.primary.lost / 1000.0)));
        });
        for f in [Fuel::Heavy, Fuel::Pwr] {
            t.spawn(move || {
                let mut p = ready(f);
                let lost = save(&mut p);
                let end = p.time;
                p.run(4.0 * 3600.0);
                println!("{f:?}, cztery ruchy: {end:.0} s, {lost:.1} t, po 4 h {:.1} t, {:.1}/{:.1} bar, woda {:.0}", p.primary.lost / 1000.0, p.primary.p, p.vessel.s.p, p.primary.water);
                // Lekcja mowi o kilku tonach i o tym, ze rurka dalej troche przecieka.
                assert!((2.0..8.0).contains(&lost) && p.bare() == 0.0 && p.primary.lost < 12_000.0 && p.dose.outside < 0.2);
            });
        }
        t.spawn(|| {
            let n = "Duży wyciek";
            for (f, lead) in [(Fuel::Pwr, 140.0), (Fuel::Pwr, 1.0e9), (Fuel::Heavy, 140.0)] {
                let mut p = ready(f);
                let (water, was, big) = (p.primary.water, p.dose.outside, f.spec().steam / 2122.0);
                p.hole = Some(Break::Loop(0.01 * big));
                let start = p.time;
                let (mut half, mut low, mut first, mut best) = (None, water, None, 0.0f64);
                while !full(&p) || p.time - start < 200.0 {
                    p.run(1.0);
                    let t = p.time - start;
                    if t >= lead { (p.bypass_auto, p.bypass_set) = (false, 1.0) }
                    if t > 120.0 && first.is_none() { first = Some((p.leak, p.injection)) }
                    if p.primary.p < 15.0 { best = best.max(p.injection) }
                    if p.primary.water < 0.5 * water && half.is_none() { half = Some(t) }
                    low = low.min(p.primary.water);
                    assert!(t < 4000.0);
                }
                println!("{f:?}, wyciek, obejście po {lead:.0} s: {water:.0} -> {low:.0} m3, połowa po {half:?} s, pełny po {:.0} s, wyciek i wtrysk {first:?}, potem {best:.0}", p.time - start);
                assert!(p.dose.outside < 1.1 * was && p.dose.inside > 5.0 * was);
                if f == Fuel::Pwr {
                    assert!((water - 315.0).abs() < 1.0);
                    let (leak, pump) = first.unwrap();
                    says(n, "trzy razy szybciej");
                    says(n, "ponad pięć razy więcej");
                    assert!((2.7..3.4).contains(&(leak / pump)) && best > 5.0 * pump);
                    assert_eq!(half.is_some(), lead > 1.0e6);
                }
            }
        });
        t.spawn(|| {
            let n = "CANDU: rury bez wody";
            let mut p = ready(Fuel::Heavy);
            p.injection_ok = false;
            p.hole = Some(Break::Loop(0.01 * p.spec.steam / 2122.0));
            while p.bare() < 0.95 { p.run(10.0) }
            says(n, "ponad godzinę");
            println!("CANDU, suche rury po {:.0} min", p.time / 60.0);
            assert!((60.0..100.0).contains(&(p.time / 60.0)));
            let mut dump = p.clone();
            dump.dump();
            let start = p.time;
            while dump.melted() < 0.01 { dump.run(10.0); assert!(dump.time - start < 4.0 * 3600.0) }
            println!("po wylaniu moderatora topi sie po {:.0} min", (dump.time - start) / 60.0);
            says(n, "po niecałych 10 minutach");
            assert!((7.0..10.0).contains(&((dump.time - start) / 60.0)));
            // Z pradem moderator dalej jest chlodny i pelny, a bez pradu wrze i opada.
            let mut dark = p.clone();
            p.run(8.0 * 3600.0);
            assert!(p.melted() == 0.0 && p.bath.t < 45.0 && p.bath.level > 0.99);
            dark.blackout();
            dark.backup.on[0] = false;
            dark.run(8.0 * 3600.0);
            println!("po 8 h: z pradem {:.0} C, bez pradu {:.0} C, moderator {:.0} C, {:.2}", p.dry, dark.dry, dark.bath.t, dark.bath.level);
            assert!(dark.bath.t > 100.0 && dark.bath.level < 0.75 && dark.dry > p.dry + 50.0);
        });
    });
}

/// Pomylki w lekcjach o ratunku: kazda da sie naprawic tym, co podswietla karta.
#[test]
fn lekcje_o_ratunku_wybaczaja_pomylki() {
    use elektrownia::plant::Trip;
    std::thread::scope(|t| {
        t.spawn(|| for s in &SCREENS[..2] {
            let mut b = app(called(RESCUE[0]), &format!("rurka-candu-{}", s.0), *s);
            until(&mut b, "Patrz na trzy mierniki");
            // SCRAM za wczesnie: lekcja idzie dalej.
            plant(&mut b).trip(Trip::Manual);
            until(&mut b, "Poczekaj, aż zniknie para");
            plant(&mut b).injection_ok = false;
            frames(&mut b, 3);
            mend(&mut b);
            assert!(plant(&mut b).injection_ok);
            plant(&mut b).bypass_auto = true;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Zabierz obejście automatowi");
            // Zadanie zaczete od konca: podpowiedz prowadzi przez to, czego brakuje.
            until(&mut b, "Uratuj ciężką wodę");
            plant(&mut b).injection_ok = false;
            finish(&mut b, s.0);
            assert!(plant(&mut b).bare() == 0.0);
        });
        t.spawn(|| for s in &SCREENS[1..3] {
            let mut b = app(called(RESCUE[1]), &format!("wyciek-{}", s.0), *s);
            until(&mut b, "Porównaj wyciek z wtryskiem");
            plant(&mut b).injection_ok = false;
            frames(&mut b, 3);
            mend(&mut b);
            until(&mut b, "Patrz, jak wtrysk wygrywa");
            plant(&mut b).bypass_set = 0.0;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Otwórz obejście");
            // W zadaniu nikt nic nie robi: automat sam nie zdazy, wiec trzeba zaczac od nowa.
            until(&mut b, "Wygraj wyścig z wyciekiem");
            b.run.as_mut().unwrap().speed = 60.0;
            wait(&mut b, "polowa wody", slip);
            assert!(title(&b) == "Wygraj wyścig z wyciekiem" && plant(&mut b).melted() == 0.0);
            mend(&mut b);
            assert_eq!(title(&b), "Rozerwij tę samą rurę");
            finish(&mut b, s.0);
        });
        t.spawn(|| {
            let mut b = app(called(RESCUE[2]), "suche-rury", SCREENS[0]);
            until(&mut b, "Patrz, jak rury wysychają");
            plant(&mut b).injection_ok = true;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Wyłącz wtrysk");
            until(&mut b, "Patrz, jak moderator wrze");
            plant(&mut b).dump();
            frames(&mut b, 3);
            mend(&mut b);
            assert!(!plant(&mut b).bath.open);
            plant(&mut b).injection_ok = true;
            frames(&mut b, 3);
            mend(&mut b);
            plant(&mut b).backup.on[0] = true;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Wyłącz diesle");
            finish(&mut b, "suche-rury");
        });
        t.spawn(|| {
            // Moderator wylany w zadaniu: rdzen sie topi i trzeba zaczac od nowa.
            let mut b = app(called(RESCUE[2]), "suche-rury2", SCREENS[1]);
            until(&mut b, "Uratuj rdzeń");
            plant(&mut b).dump();
            b.run.as_mut().unwrap().speed = 60.0;
            wait(&mut b, "topienie", |b| b.run.as_ref().unwrap().plant.melted() > 0.011);
            frames(&mut b, 3);
            mend(&mut b);
            assert_eq!(title(&b), "Wyłącz wtrysk");
            finish(&mut b, "suche-rury2");
        });
    });
}

const TANKS: [&str; 2] = ["Stabilizator ciśnienia", "Wytwornica i zapas wody"];

/// Krotkie czekanie w lekcjach o skladaniu elementow.
#[test]
fn w_lekcjach_o_skladaniu_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in TANKS { t.spawn(move || clocked(name)); });
}

/// Liczby i obietnice z lekcji o skladaniu elementow.
#[test]
fn lekcje_o_skladaniu_mowia_prawde() {
    use elektrownia::plan::Fuel;
    use elektrownia::plant::{Break, Plant};
    let says = |n: usize, t: &str| { let c = &COURSES[called(TANKS[n])]; assert!(c.end.contains(t) || c.steps.iter().any(|s| s.text.contains(t) || s.title.contains(t)), "{}: nie ma {t}", c.name) };
    let ready = || { let mut p = Plant::new(Fuel::Pwr.spec()); p.run(60.0); p.keeper.auto = false; p };
    let p = ready();
    println!("PWR: {:.1} bar, woda {:.3}", p.primary.p, p.primary.level);
    assert!((p.primary.p - 150.0).abs() < 1.0 && (p.primary.level - 0.6).abs() < 0.01);
    says(0, "150 barów, a wodę na 60%");

    // Bez automatu i bez ruszania niczego nic sie nie zmienia.
    let mut q = p.clone();
    q.run(1800.0);
    assert!((q.primary.p - p.primary.p).abs() < 1.0 && (q.primary.level - p.primary.level).abs() < 0.01);

    let mut hot = p.clone();
    hot.keeper.heat = true;
    hot.run(60.0);
    let up = hot.primary.p - p.primary.p;
    while hot.relief < 0.5 { hot.run(1.0); assert!(hot.time < 1200.0) }
    says(0, "Powyżej 155 barów");
    assert!((155.0..156.5).contains(&hot.primary.p), "{}", hot.primary.p);

    let mut wet = p.clone();
    wet.keeper.spray = true;
    wet.run(60.0);
    let down = p.primary.p - wet.primary.p;
    println!("na minute: grzalki +{up:.1} bar, prysznic -{down:.1} bar");
    says(0, "cztery razy szybciej");
    assert!((3.3..4.7).contains(&(down / up)));
    let mut low = wet.primary.p;
    while wet.scram.is_none() { low = wet.primary.p; wet.run(1.0); assert!(wet.time < 1200.0) }
    says(0, "poniżej 131 barów");
    assert!((130.0..132.5).contains(&low), "{low}");

    // Upust obniza naraz poziom i cisnienie, a doplyw oba podnosi.
    let mut out = p.clone();
    out.keeper.drain = true;
    while out.primary.level > 0.5 { out.run(1.0); assert!(out.time < 600.0 && out.scram.is_none()) }
    assert!(out.primary.p < p.primary.p - 5.0);
    (out.keeper.drain, out.keeper.fill) = (false, true);
    let was = out.primary.p;
    while out.primary.level < 0.6 { out.run(1.0); assert!(out.time < 1200.0) }
    assert!(out.primary.p > was + 4.0);

    // Bez zapasu wody i bez wtrysku.
    let mut bare = ready();
    (bare.keeper.auto, bare.injection_ok, bare.hole) = (true, false, Some(Break::Loop(0.01 * bare.spec.steam / 2122.0)));
    let from = bare.time;
    while bare.melted() == 0.0 { bare.run(5.0); assert!(bare.time < 7200.0) }
    println!("bez zbiornika topi sie po {:.0} min", (bare.time - from) / 60.0);
    says(1, "ok. 50 minut");
    assert!((45.0..55.0).contains(&((bare.time - from) / 60.0)));

    // Ten sam wyciek w elektrowni zlozonej w lekcji.
    let mut b = typ(TANKS[1], "zapas", 0);
    until(&mut b, "Sprawdź wytwornicę");
    assert!((plant(&mut b).electric / 964.0 - 1.0).abs() < 0.03, "{}", plant(&mut b).electric);
    until(&mut b, "Poczekaj, aż woda ruszy");
    let p = &mut plant(&mut b).clone();
    let (from, tank) = (p.time, elektrownia::plant::Source::Tank);
    let mut above = p.primary.p;
    while p.backup.left(tank) > 0.999 { above = p.primary.p; p.run(1.0); assert!(p.time - from < 3600.0) }
    println!("azot rusza przy {above:.1} bar po {:.0} min", (p.time - from) / 60.0);
    says(1, "45 barów");
    says(1, "ok. 20 minut");
    assert!((above - 45.0).abs() < 1.0 && (18.0..23.0).contains(&((p.time - from) / 60.0)));
    while p.backup.left(tank) > 0.2 { p.run(1.0) }
    assert!(p.bare() == 0.0 && p.melted() == 0.0);
}

/// Pomylki w lekcjach o stabilizatorze, wytwornicy i zapasie wody.
#[test]
fn lekcje_o_zbiornikach_wybaczaja_pomylki() {
    use elektrownia::plant::{Keeper, Source, Trip};
    std::thread::scope(|t| {
        t.spawn(|| for s in &SCREENS[..3] {
            let mut b = app(called(TANKS[0]), &format!("stabilizator-{}", s.0), *s);
            until(&mut b, "Uruchom elektrownię");
            let id = b.plan.first(Kind::Pressurizer).unwrap().id;
            b.plan.remove(id);
            b.check = b.plan.check();
            frames(&mut b, 3);
            assert_eq!(title(&b), "Postaw stabilizator ciśnienia");

            until(&mut b, "Poczekaj, aż ciśnienie wzrośnie");
            plant(&mut b).keeper.spray = true;
            frames(&mut b, 3);
            mend(&mut b);
            assert!(!plant(&mut b).keeper.spray);
            plant(&mut b).keeper.heat = false;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Włącz grzałki");
            until(&mut b, "Poczekaj, aż ciśnienie wzrośnie");
            plant(&mut b).keeper = Keeper { auto: true, ..Keeper::AUTO };
            frames(&mut b, 3);
            assert_eq!(title(&b), "Wyłącz automat stabilizatora");

            // Prysznic zostawiony az do SCRAM.
            until(&mut b, "Wyłącz prysznic");
            b.run.as_mut().unwrap().speed = 10.0;
            wait(&mut b, "SCRAM", slip);
            assert!(plant(&mut b).scram.is_some());
            mend(&mut b);
            assert_eq!(title(&b), "Wyłącz automat stabilizatora");

            // Tak samo upust, ale lekcja wraca juz tylko do poziomu wody.
            until(&mut b, "Zamknij upust");
            b.run.as_mut().unwrap().speed = 10.0;
            wait(&mut b, "SCRAM", slip);
            mend(&mut b);
            assert_eq!(title(&b), "Upuść trochę wody");

            // Zadanie: gracz robi na opak, a podpowiedz go z tego wyprowadza.
            until(&mut b, "Ustaw 150 barów i 60% wody");
            let k = &mut plant(&mut b).keeper;
            (k.spray, k.drain) = (true, true);
            frames(&mut b, 120);
            until(&mut b, "Oddaj stabilizator automatowi");
            let p = plant(&mut b);
            assert!((148.0..=152.0).contains(&p.primary.p) && (0.57..=0.63).contains(&p.primary.level), "{} {}", p.primary.p, p.primary.level);
            plant(&mut b).trip(Trip::Manual);
            frames(&mut b, 3);
            mend(&mut b);
            assert!(plant(&mut b).scram.is_none());
            finish(&mut b, s.0);
            assert!(plant(&mut b).keeper.auto);
        });
        t.spawn(|| for s in &SCREENS[..3] {
            let mut b = app(called(TANKS[1]), &format!("zapas-{}", s.0), *s);
            until(&mut b, "Postaw zbiornik pod azotem");
            let id = b.plan.first(Kind::Boiler).unwrap().id;
            b.plan.remove(id);
            b.check = b.plan.check();
            frames(&mut b, 3);
            assert_eq!(title(&b), "Postaw wytwornicę pary");
            until(&mut b, "Poczekaj, aż woda ruszy");
            plant(&mut b).injection_ok = true;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Wyłącz wtrysk");
            until(&mut b, "Poczekaj, aż woda ruszy");
            for step in ["Poczekaj, aż woda ruszy", "Patrz, jak wody przybywa"] {
                until(&mut b, step);
                plant(&mut b).backup.on[Source::Tank as usize] = false;
                frames(&mut b, 3);
                mend(&mut b);
                assert!(plant(&mut b).backup.on[Source::Tank as usize]);
            }
            finish(&mut b, s.0);
            assert!(plant(&mut b).melted() == 0.0);
        });
    });
}

const UNITS: [&str; 10] = ["Obudowa bezpieczeństwa", "Generator i sieć", "Zbuduj okręt podwodny", "Zbuduj reaktor z kul", "Zbuduj CANDU", "Zbuduj RBMK", "Pęknięta rura zasilająca", "Skraplacz traci próżnię", "PWR bez prądu", "Wyrwany pręt w PWR"];

/// Krotkie czekanie w lekcjach o budowaniu reaktorow i o awariach, ktorych brakowalo.
#[test]
fn w_lekcjach_o_budowaniu_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in UNITS { t.spawn(move || clocked(name)); });
}

/// Kazda liczba z tekstu ma stac na miernikach w chwili, gdy gracz ten tekst czyta.
#[test]
fn lekcje_o_budowaniu_mowia_prawde() {
    use elektrownia::{plan::Fuel, plant::{Plant, Trip}};
    type P = Plant;
    // Lekcja, krok, slowa z tego kroku i warunek w modelu.
    let facts: [(usize, &str, &str, fn(&P) -> bool); 25] = [
        (0, "Zobacz, co się stało", "pięć razy", |p| (0.48..0.56).contains(&p.dose.outside) && p.scram.is_some() && p.bare() == 0.0),
        (0, "Porównaj obie próby", "na zewnątrz ani drgnęła", |p| p.dose.inside > 55.0 && p.dose.outside < 0.101),
        (1, "Policz prąd", "ok. 60% mocy", |p| p.electric == 0.0 && (0.57..0.66).contains(&(p.power() / p.spec.rated)) && p.bypass_shown() > 0.4),
        (1, "Włącz turbinę", "ok. 60% mocy", |p| (0.57..0.63).contains(&(p.power() / p.spec.rated)) && p.scram.is_none()),
        (2, "Włącz pompę", "automat ją odciął", |p| !p.turbine_on && p.back() > 0.4 && p.scram.is_none()),
        (2, "Włącz turbinę", "Reaktor cały czas pracował", |p| p.scram.is_none() && p.power() > 0.5 * p.spec.rated),
        (3, "Wyprowadź gorący hel", "750 °C", |p| (2.0 * p.primary.t - 250.0 - 750.0).abs() < 5.0),
        (3, "Poczekaj, aż hel ucieknie", "trzy kwadranse", |p| { let mut p = p.clone(); let from = p.time; while !p.events.iter().any(|e| e.1.starts_with("Hel uciekł")) { p.run(10.0) } (40.0..50.0).contains(&((p.time - from) / 60.0)) }),
        (3, "Sprawdź dawkę", "już wróciła do zwykłej", |p| p.dose.outside < 0.12),
        (3, "Porównaj z granicą", "ok. 900 °C", |p| (880.0..920.0).contains(&p.bed.top) && p.dry < p.bed.top && (7.0..9.0).contains(&(p.time / 3600.0))),
        (4, "Patrz na moc", "wysunął już wszystkie pręty", |p| p.rods == 0.0 && p.power() < p.spec.rated),
        (4, "Poczekaj na maszynę", "Moc jeszcze trochę spadnie", |p| { let (mut p, was) = (p.clone(), p.power()); let from = p.time; while p.changing.is_some() { p.run(5.0) } (29.0..31.0).contains(&((p.time - from) / 60.0)) && p.power() > was }),
        (4, "Sprawdź, co się zatrzymało", "automat znów wsuwa pręty", |p| p.rods > 0.03 && p.scram.is_none() && p.power() > 0.97 * p.spec.rated),
        (5, "Zobacz, co zostało", "nie zdążył", |p| p.peak > 5.0 * p.spec.rated && p.scram.is_some() && p.shattered && p.lid[0] > 0.0),
        (6, "Policz sekundy", "Połowa rdzenia", |p| (0.5..0.55).contains(&p.bare()) && (50.0..65.0).contains(&p.scram.unwrap().1)),
        (6, "Porównaj obie próby", "cały czas był pod wodą", |p| p.bare() == 0.0 && p.time > 600.0),
        (6, "Zobacz różnicę", "sto razy", |p| (10.0..12.0).contains(&p.dose.outside)),
        (7, "Zobacz kolejność", "automat go wyłączył", |p| p.scram.unwrap().0 == Trip::Pressure && !p.turbine_on && p.back() > 0.4),
        (8, "Uruchom elektrownię", "17 ton", |_| (17_000.0..18_000.0).contains(&Fuel::Pwr.spec().core_flow)),
        (8, "Znajdź to, co pcha wodę", "nie grzeje się bardziej", |p| { let mut q = p.clone(); q.run(300.0); q.primary.t <= p.primary.t + 1.0 && p.primary.t < 305.0 }),
        (8, "Uratuj rdzeń", "Za ok. godzinę", |p| { let mut p = p.clone(); let from = p.time; while p.melted() == 0.0 { p.run(10.0) } (50.0..70.0).contains(&((p.time - from) / 60.0)) }),
        (8, "Uratuj rdzeń", "Przywróć", |p| { let mut p = p.clone(); p.backup.on[0] = true; p.run(1800.0); p.level() > 6.0 && p.bare() == 0.0 && !p.primary.boiling && p.primary.t < 305.0 }),
        (9, "Zobacz, jak wysoko skoczyła moc", "Prawie cztery razy", |p| (3.6..4.0).contains(&(p.peak / p.spec.rated))),
        (9, "Znajdź hamulec", "ok. 20% powyżej pełnej", |p| (1.17..1.24).contains(&(p.power() / p.spec.rated)) && p.scram.is_none()),
        (9, "Wyłącz reaktor", "daje czas", |p| p.melted() == 0.0),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, words, ok)) in facts.into_iter().enumerate() {
            t.spawn(move || {
                let mut b = app(called(UNITS[k]), &format!("prawda-{n}"), SCREENS[0]);
                until(&mut b, step);
                assert!(b.lesson.as_ref().unwrap().step().unwrap().text.contains(words), "{step}: nie ma {words}");
                if b.run.is_none() { assert!(ok(&P::new(COURSES[called(UNITS[k])].fuel.spec()))); return }
                let p = plant(&mut b);
                assert!(ok(p), "{}: {step}: {words}: t {} P {} n {} dawka {:?} bare {} rods {} lv {} bed {} c {} scram {:?}", UNITS[k], p.time, p.power(), p.peak, p.dose.outside, p.bare(), p.rods, p.level(), p.bed.top, p.primary.t, p.scram);
            });
        }
        // Zlozenie o polowe szersze niz w lekcji.
        t.spawn(|| {
            let mut p = elektrownia::plan::Plan::preset(Fuel::Pebble);
            let i = p.first(Kind::Core).unwrap().id;
            let i = p.item_mut(i).unwrap();
            i.at[0] -= 0.25 * i.size[0];
            i.size[0] *= 1.5;
            let c = p.check();
            let mut r = elektrownia::run::Run::new(&c, &p).unwrap();
            let q = p.pipes.iter().find(|q| c.role(q.id).0 == Role::HotLeg).unwrap();
            r.burst(p.path(q)[0], [0.0, -1.0], q.id, &c, &p, 4.8);
            r.plant.run(16.0 * 3600.0);
            assert!((1500.0..1620.0).contains(&r.plant.bed.top), "{}", r.plant.bed.top);
        });
        // Wylaczony reaktor gotuje wode 30 razy wolniej.
        t.spawn(|| {
            let mut p = P::new(Fuel::Bwr.spec());
            p.trip(Trip::Manual);
            p.run(120.0);
            assert!((26.0..36.0).contains(&(p.spec.rated / p.power())), "{}", p.spec.rated / p.power());
        });
    });
}

/// Dwa male zamiast jednego: ile bierze dmuchawa, ile jest pradu i ktory reaktor nie stygnie sam.
#[test]
fn dwa_male_reaktory_mowia_prawde() {
    use elektrownia::plant::Plant;
    let facts: [(&str, &str, fn(&Plant) -> bool); 7] = [
        ("Policz prąd", "ok. 165 MW", |p| (160.0..170.0).contains(&p.electric) && (485.0..515.0).contains(&p.power())),
        ("Zobacz, co robi dmuchawa", "ok. 29 MW zamiast 4 MW", |p| (26.5..29.5).contains(&p.blowing())),
        ("Sprawdź dmuchawę", "tylko ok. 7 MW, a prądu jest ok. 175 MW", |p| (6.5..7.5).contains(&p.blowing()) && (170.0..180.0).contains(&p.electric)),
        ("Odetnij prąd", "zdąży", |p| p.scram.is_none() && p.bed.top < 1100.0),
        ("Porównaj z granicą", "już gorętsze", |p| p.bed.top > 1620.0 && (6.0..15.0).contains(&(p.time / 3600.0))),
        ("Wróć do zwykłego reaktora", "stygnie sam", |p| p.bed.top > 1620.0),
        ("Postaw obok drugi taki sam", "185 MW", |p| (183.0..187.0).contains(&(2.0 * p.electric)) && (3.4..4.2).contains(&p.blowing())),
    ];
    std::thread::scope(|t| for (n, (step, words, ok)) in facts.into_iter().enumerate() {
        t.spawn(move || {
            let mut b = app(called("Dwa małe zamiast jednego"), &format!("male-{n}"), SCREENS[0]);
            until(&mut b, step);
            assert!(b.lesson.as_ref().unwrap().step().unwrap().text.contains(words), "{step}: nie ma {words}");
            let p = plant(&mut b);
            println!("{step}: {:.1} MW, dmuchawa {:.1}, cieplo {:.0}, kula {:.0}, {:.1} h", p.electric, p.blowing(), p.power(), p.bed.top, p.time / 3600.0);
            assert!(ok(p), "{step}: prad {} dmuchawa {} cieplo {} kula {} czas {}", p.electric, p.blowing(), p.power(), p.bed.top, p.time);
        });
    });
}

/// Pomylki w tych lekcjach: za wczesnie, za pozno albo nie ten przycisk.
#[test]
fn lekcje_o_budowaniu_wybaczaja_pomylki() {
    use elektrownia::plant::{Source, Trip};
    type Prank = fn(&mut Bot);
    let stop: Prank = |b| plant(b).trip(Trip::Manual);
    let turbine: Prank = |b| plant(b).stop_turbine("Turbina odcięta ręcznie");
    let auto: Prank = |b| plant(b).auto ^= true;
    let diesel: Prank = |b| plant(b).backup.on[Source::Diesel as usize] ^= true;
    let list: [(usize, &str, Prank); 27] = [
        (0, "Patrz na dawkę przy ogrodzeniu", auto),
        (0, "Patrz na dwa mierniki", stop),
        (1, "Patrz, dokąd idzie para", stop),
        (1, "Patrz na wał i reaktor", stop),
        (1, "Poczekaj na pełne obroty", turbine),
        (1, "Poczekaj na pełne obroty", |b| plant(b).sync()),
        (1, "Poczekaj na pełną moc", stop),
        (2, "Patrz na skraplacz", |b| plant(b).cooling_set = 1.0),
        (2, "Poczekaj na próżnię", |b| plant(b).cooling_set = 0.0),
        (2, "Poczekaj na obroty", stop),
        (2, "Płyń", turbine),
        (3, "Patrz na ciśnienie helu", stop),
        (3, "Poczekaj na najgorętszą chwilę", |b| plant(b).blackout()),
        (4, "Pokaż zużycie", |b| b.map = false),
        (4, "Wymień najstarsze paliwo", |b| plant(b).run(1200.0)),
        (4, "Wymień najstarsze paliwo", |b| plant(b).run(400.0)),
        (4, "Poczekaj na maszynę", stop),
        (6, "Patrz na wodę", stop),
        (6, "Naciśnij SCRAM", |b| plant(b).run(300.0)),
        (6, "Poczekaj dziesięć minut", |b| plant(b).injection_ok = false),
        (7, "Pilnuj obu liczb", stop),
        (7, "Patrz na próżnię", |b| plant(b).cooling_set = 1.0),
        (8, "Poczekaj kwadrans", diesel),
        (8, "Patrz na reaktor", diesel),
        (8, "Uratuj rdzeń", |b| plant(b).run(5400.0)),
        (9, "Wyrwij pręt jeszcze raz", auto),
        (9, "Poczekaj kilkanaście sekund", auto),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, prank)) in list.into_iter().enumerate() {
            t.spawn(move || for s in &SCREENS[..2] {
                let mut b = app(called(UNITS[k]), &format!("budowa-{n}-{}", s.0), *s);
                until(&mut b, step);
                prank(&mut b);
                frames(&mut b, 3);
                finish(&mut b, &format!("{} {}, {step}, psota {n}", s.0, UNITS[k]));
            });
        }
        // Dyzur: ekipa wyslana najpierw w zle miejsce.
        t.spawn(|| for s in &SCREENS[..3] {
            let mut b = app(called(UNITS[7]), &format!("ekipa-{}", s.0), *s);
            until(&mut b, "Znajdź usterkę");
            let r = b.run.as_mut().unwrap();
            let now = r.plant.time;
            r.shift.as_mut().unwrap().send(elektrownia::shift::Place::Bypass, now);
            frames(&mut b, 3);
            assert!(title(&b) == "Znajdź usterkę" && slip(&b));
            finish(&mut b, s.0);
        });
        // Usunieta obudowa zabiera ze soba zawor, wiec lekcja kaze postawic ja od nowa.
        t.spawn(|| {
            let mut b = app(called(UNITS[0]), "obudowa", SCREENS[0]);
            until(&mut b, "Wstaw zawór bezpieczeństwa");
            let id = b.plan.first(Kind::Containment).unwrap().id;
            b.plan.remove(id);
            b.check = b.plan.check();
            frames(&mut b, 3);
            assert_eq!(title(&b), "Postaw obudowę");
            finish(&mut b, "obudowa");
        });
    });
}

const LEAKS: [&str; 3] = ["Dziura w basenie", "Pęknięta rura parowa w PWR", "Stopiony rdzeń"];

/// Krotkie czekanie w lekcjach o wyciekach i stopionym rdzeniu.
#[test]
fn w_lekcjach_o_wyciekach_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in LEAKS { t.spawn(move || clocked(name)); });
}

/// Liczby z lekcji o wyciekach zgadzaja sie z modelem w chwili, gdy gracz je czyta.
#[test]
fn lekcje_o_wyciekach_mowia_prawde() {
    use elektrownia::plant::{Break, Plant, Source};
    type P = Plant;
    // Rada spoza lekcji nie moze jej przeczyc.
    fn advice(p: &P) -> &'static str { elektrownia::remedy::remedy(p).unwrap().1 }
    let facts: [(usize, &str, &str, fn(&P) -> bool); 17] = [
        (0, "Wybierz awarię", "ile wody zostanie", |p| (5.4..5.8).contains(&(p.level() - p.spec.core[1]))),
        (0, "Patrz na poziom wody", "Dziury nikt nie zatka", |p| matches!(p.hole, Some(Break::Drain(_, h)) if (4.9..5.2).contains(&h))),
        (0, "Zobacz, gdzie stanęła woda", "prawie cztery metry", |p| { let mut q = p.clone(); q.run(3600.0); (3.8..4.0).contains(&(p.level() - p.spec.core[1])) && p.level() - q.level() < 0.1 && q.dose.outside < 0.12 && advice(p).contains("powyżej") }),
        (0, "Naciśnij SCRAM", "Nie czekaj", |p| matches!(p.hole, Some(Break::Drain(_, h)) if (3.9..4.0).contains(&h))),
        (0, "Patrz na wodę i dawkę", "ucieka dalej", |p| p.leak > 20.0 && p.scram.is_some()),
        (0, "Zobacz, co zatrzymało wodę", "2,7 metra wody", |p| { let mut q = p.clone(); q.run(7200.0); [p, &q].iter().all(|p| (2.69..2.9).contains(&(p.level() - p.spec.core[1])) && p.dose.outside < 0.2 && p.dry < 100.0) && advice(p).contains("powyżej") }),
        (1, "Wyłącz automat", "od razu zrobiłby SCRAM", |p| (0.29..0.31).contains(&(p.power() / p.spec.rated)) && (285.5..287.0).contains(&p.primary.t) && (890.0..920.0).contains(&p.boron)),
        (1, "Znajdź, co dodało mocy", "ponad 100 MW", |p| p.scram.is_none() && (100.0..130.0).contains(&(p.power() - 822.0)) && (0.18..0.23).contains(&p.rods) && (8.5..9.5).contains(&(286.0 - p.primary.t))),
        (1, "Zobacz, po co jest bor", "ponad 100 °C", |p| (100.0..130.0).contains(&(286.0 - p.primary.t)) && p.boron > 1150.0 && p.neutrons < 0.001 && p.bare() == 0.0),
        (1, "Porównaj obie dziury", "nie były potrzebne", |p| { let mut q = p.clone(); q.run(600.0); p.leak < 1.0 && [p, &q].iter().all(|p| p.vessel.s.p > 60.0 && p.primary.t > 280.0 && p.boron < 805.0 && p.injection == 0.0) }),
        (2, "Poczekaj, aż paliwo się stopi", "po godzinie", |p| { let mut q = p.clone(); while q.bare() == 0.0 { q.run(10.0) } (50.0..70.0).contains(&((q.time - p.time) / 60.0)) }),
        (2, "Policz ściany", "koszulki się spaliły", |p| p.melted() > 0.25 && !p.fallen && p.dry > 2500.0 && p.dose.outside < 0.12),
        (2, "Znajdź ostatnią ścianę", "przepaliło stal", |p| p.fallen && p.hatch && !p.exploded && p.containment < 4.0),
        (2, "Poczekaj na dno zbiornika", "ciśnienie", |p| { let mut q = p.clone(); q.backup.on[Source::Filter as usize] = false; q.run(7200.0); q.exploded }),
        (2, "Porównaj z Fukushimą", "setki razy", |p| { let mut q = p.clone(); q.run(4.0 * 3600.0); let v = p.dose.iodine(p.spec.rated); p.melted() > 0.5 && q.dose.iodine(q.spec.rated)[2] * 500.0 < 160_000.0 && v[2] < 0.001 * v[1] }),
        (2, "Porównaj obie próby", "ponad jedna trzecia", |p| (0.34..0.5).contains(&p.melted()) && !p.fallen && !p.exploded && p.bare() == 0.0 && p.dose.iodine(p.spec.rated)[2] < 1.0 && p.dose.outside < 0.3),
        // Bez diesla dno przepala sie w godzine: tyle gracz ma na decyzje.
        (2, "Włącz diesla", "jeszcze coś da", |p| { let mut q = p.clone(); q.run(4200.0); p.melted() > 0.25 && !p.fallen && q.fallen }),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, words, ok)) in facts.into_iter().enumerate() {
            t.spawn(move || {
                let mut b = app(called(LEAKS[k]), &format!("wyciek-{n}"), SCREENS[0]);
                until(&mut b, step);
                assert!(b.lesson.as_ref().unwrap().step().unwrap().text.contains(words), "{step}: nie ma {words}");
                let p = plant(&mut b);
                assert!(ok(p), "{step}: {words}: t {} P {} woda {} dawka {} bare {} prety {} obieg {} bor {} wyciek {} stopione {} jod {:?} obudowa {}", p.time, p.power(), p.level(), p.dose.outside, p.bare(), p.rods, p.primary.t, p.boron, p.leak, p.melted(), p.dose.iodine(p.spec.rated), p.containment);
            });
        }
        // Bez wtrysku z borem zimna woda oddaje czesc hamowania.
        t.spawn(|| {
            let mut b = app(called(LEAKS[1]), "bor", SCREENS[0]);
            until(&mut b, "Poczekaj cztery minuty");
            let [with, without] = [true, false].map(|on| { let mut p = plant(&mut b).clone(); p.injection_ok = on; p.run(240.0); p.rho });
            assert!(with < without - 0.008 && without < -0.05, "{with} {without}");
        });
    });
}

/// Pomylki w tych lekcjach: ruszony automat, prety, wtrysk, diesel albo filtr.
#[test]
fn lekcje_o_wyciekach_wybaczaja_pomylki() {
    use elektrownia::plant::{Source, Trip};
    type Prank = fn(&mut Bot);
    let stop: Prank = |b| plant(b).trip(Trip::Manual);
    let auto: Prank = |b| plant(b).auto ^= true;
    let inject: Prank = |b| plant(b).injection_ok = false;
    let diesel: Prank = |b| plant(b).backup.on[Source::Diesel as usize] ^= true;
    let sieve: Prank = |b| plant(b).backup.on[Source::Filter as usize] = false;
    let list: [(usize, &str, Prank); 26] = [
        (0, "Patrz na poziom wody", stop),
        (0, "Rozerwij górną rurę", |b| b.breaking = false),
        (0, "Wybierz tę samą awarię", stop),
        (0, "Naciśnij SCRAM", |b| plant(b).run(900.0)),
        (0, "Patrz na wodę i dawkę", |b| plant(b).scram = None),
        (1, "Zmniejsz moc", auto),
        (1, "Poczekaj, aż moc spadnie", auto),
        (1, "Poczekaj, aż moc spadnie", stop),
        (1, "Poczekaj, aż moc spadnie", |b| plant(b).target = 1.0),
        (1, "Wybierz awarię", auto),
        (1, "Wybierz awarię", |b| plant(b).injection_ok = true),
        (1, "Rozerwij rurę przed zaworem", |b| b.breaking = false),
        (1, "Patrz na moc", auto),
        (1, "Patrz na moc", stop),
        (1, "Patrz na moc", |b| b.run.as_mut().unwrap().rods_goal = 0.5),
        (1, "Patrz na moc", |b| plant(b).boron_set = 1500.0),
        (1, "Patrz na moc", |b| plant(b).isolate = true),
        (1, "Poczekaj cztery minuty", inject),
        (1, "Patrz na wyciek", auto),
        (2, "Poczekaj, aż paliwo się stopi", diesel),
        (2, "Poczekaj, aż paliwo się stopi", sieve),
        (2, "Poczekaj na dno zbiornika", diesel),
        (2, "Poczekaj na dno zbiornika", |b| { let p = plant(b); p.backup.on[Source::Filter as usize] = false; p.run(7200.0) }),
        (2, "Włącz diesla", |b| plant(b).run(7200.0)),
        (2, "Poczekaj, aż paliwo zastygnie", inject),
        (2, "Poczekaj, aż paliwo zastygnie", diesel),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, prank)) in list.into_iter().enumerate() {
            t.spawn(move || for s in &SCREENS[..2] {
                let mut b = app(called(LEAKS[k]), &format!("dziura-{n}-{}", s.0), *s);
                until(&mut b, step);
                prank(&mut b);
                frames(&mut b, 3);
                finish(&mut b, &format!("{} {}, {step}, psota {n}", s.0, LEAKS[k]));
            });
        }
    });
}

const HARD: [&str; 3] = ["Pompa, która stoi za wysoko", "RBMK: wyciek bez obudowy", "Wyciek na okręcie"];

/// Krotkie czekanie w lekcjach o pompie, o RBMK bez obudowy i o wycieku na okrecie.
#[test]
fn w_trudnych_awariach_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in HARD { t.spawn(move || clocked(name)); });
}

/// Liczby z tekstow stoja na miernikach albo wynikaja z modelu.
#[test]
fn trudne_awarie_mowia_prawde() {
    use elektrownia::plant::{Plant, Trip};
    type P = Plant;
    // Najmocniej odsloniety rdzen, zanim paliwo dojdzie do 700 stopni, i cisnienie, przy ktorym ruszyly mocne pompy.
    fn alone(p: &P) -> (f64, f64) {
        let (mut p, mut bare, mut bar) = (p.clone(), 0.0f64, 0.0);
        while p.dry < 700.0 { p.run(1.0); bare = bare.max(p.bare()); if p.injection > 300.0 && bar == 0.0 { bar = p.pressure() } assert!(p.time < 3600.0) }
        (bare, bar)
    }
    let facts: [(usize, &str, &str, fn(&P) -> bool); 19] = [
        (0, "Spójrz na pompę", "nie tłoczy ani kropli", |p| p.feed < 5.0 && p.scram.is_none()),
        (0, "Patrz na rdzeń", "dużo słabszy", |p| { let mut p = p.clone(); p.run(40.0); (1.0..60.0).contains(&p.injection) }),
        (0, "Znajdź powód", "prawie próżnia", |p| p.back() < 0.06 && p.feed < 1.0 && p.bare() > 0.1),
        (0, "Sprawdź wodę", "Ponad dwie tony", |p| (2000.0..2200.0).contains(&p.feed) && (p.steam / p.feed - 1.0).abs() < 0.03),
        (0, "Patrz na reaktor", "bo znikła próżnia", |p| !p.turbine_on && p.scram.is_none() && p.back() > 0.3 && p.bare() == 0.0),
        (0, "Porównaj obie pompy", "urosło ciśnienie", |p| p.scram.unwrap().0 == Trip::Pressure && p.bare() == 0.0),
        (1, "Rozerwij rurę za pompą", "70 barów", |p| (68.0..72.0).contains(&p.pressure())),
        (1, "Sprawdź, co zatrzymało wodę", "ponad sto razy", |p| p.dose.outside > 10.0 && p.scram.unwrap().0 == Trip::LevelLow),
        (1, "Patrz na rdzeń", "nadąży", |p| alone(p).0 > 0.5),
        (1, "Znajdź powód", "ponad połowa rdzenia", |p| p.bare() > 0.4 && p.injection > 500.0),
        (1, "Patrz na rdzeń", "wtrysk", |p| (10.0..12.5).contains(&alone(p).1)),
        (1, "Porównaj obie próby", "Dawka wraca do zwykłej", |p| p.dose.outside < 0.25 && p.dry < 300.0 && p.melted() == 0.0),
        (2, "Zobacz, co się zatrzymało", "po trzech minutach", |p| p.knots < 0.6 && (150.0..200.0).contains(&p.time) && p.bare() == 0.0),
        (2, "Policz zapas", "ok. 15 km", |p| p.knots > 24.0 && (14.0..16.0).contains(&(p.knots * 1.852 * p.time / 3600.0))),
        (2, "Policz zapas", "ubyło o połowę", |p| (0.27..0.33).contains(&p.primary.level) && (18.0..22.0).contains(&(p.time / 60.0))),
        (2, "Policz zapas", "prawie nadążał", |p| (0.7..0.95).contains(&(p.injection / p.leak))),
        (2, "Policz zapas", "tylko w zamkniętym przedziale", |p| p.dose.inside > 50.0 && p.dose.outside < 0.101),
        (2, "Wyłącz reaktor", "zapas się skończy", |p| { let mut p = p.clone(); while p.scram.is_none() { p.run(10.0) } (45.0..60.0).contains(&(p.time / 60.0)) && p.primary.level < 0.15 }),
        (2, "Zobacz wynik", "odrobina wody", |p| p.leak < 0.3 && p.primary.void < 0.01 && p.bare() == 0.0 && p.dose.outside < 0.101),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, words, ok)) in facts.into_iter().enumerate() {
            t.spawn(move || {
                let mut b = app(called(HARD[k]), &format!("trudne-{n}"), SCREENS[0]);
                until(&mut b, step);
                assert!(b.lesson.as_ref().unwrap().step().unwrap().text.contains(words), "{step}: nie ma {words}");
                let p = plant(&mut b);
                assert!(ok(p), "{}: {step}: {words}: t {} feed {} back {} bare {} bar {} wyciek {} wtrysk {} dawki {:?} stabilizator {} wezly {} scram {:?}", HARD[k], p.time, p.feed, p.back(), p.bare(), p.pressure(), p.leak, p.injection, (p.dose.inside, p.dose.outside), p.primary.level, p.knots, p.scram);
            });
        }
        // Kiedykolwiek gracz otworzy obejscie: gdy lekcja uzna ratunek, paliwo nie przekroczylo 600 stopni, a bez ratunku nie uzna go nigdy.
        for (wait, open) in [(5.0, 1.0), (60.0, 1.0), (150.0, 1.0), (240.0, 1.0), (330.0, 1.0), (5.0, 0.4), (200.0, 0.4), (300.0, 0.4)] {
            t.spawn(move || {
                let mut b = app(called(HARD[1]), &format!("obejscie-{wait}-{open}"), SCREENS[0]);
                until(&mut b, "Zatrzymaj wyciek");
                let p = plant(&mut b);
                p.run(wait);
                if p.scram.is_none() { p.trip(Trip::Manual) }
                (p.bypass_auto, p.bypass_set) = (false, open);
                b.run.as_mut().unwrap().speed = 60.0;
                let mut dry = 0.0f64;
                while title(&b) == "Zatrzymaj wyciek" && !slip(&b) { frames(&mut b, 1); dry = dry.max(plant(&mut b).dry) }
                println!("obejście {open} po {wait} s: {dry:.0} st., {}", title(&b));
                assert_eq!(title(&b) != "Zatrzymaj wyciek", dry < 600.0 && wait < 300.0, "{wait} {open}: {dry}");
                assert!(dry < 602.0);
            });
        }
    });
}

/// Pomylki w tych lekcjach: kazda da sie naprawic tym, co podswietla karta.
#[test]
fn trudne_awarie_wybaczaja_pomylki() {
    use elektrownia::plant::Trip;
    type Prank = fn(&mut Bot);
    let stop: Prank = |b| plant(b).trip(Trip::Manual);
    let turbine: Prank = |b| plant(b).stop_turbine("Turbina odcięta ręcznie");
    let auto: Prank = |b| plant(b).auto ^= true;
    let inject: Prank = |b| plant(b).injection_ok = false;
    let project: Prank = |b| b.run = None;
    // Wzor bez zmian: obie pompy nisko.
    let lower: Prank = |b| { b.plan = b.lesson.as_ref().unwrap().model.clone(); b.check = b.plan.check() };
    let list: [(usize, &str, Prank); 24] = [
        (0, "Uruchom elektrownię", lower),
        (0, "Spójrz na pompę", project),
        (0, "Patrz na rdzeń", project),
        (0, "Patrz na rdzeń", stop),
        (0, "Patrz na rdzeń", inject),
        (0, "Sprawdź wodę", stop),
        (0, "Sprawdź wodę", turbine),
        (0, "Uruchom elektrownię trzeci raz", lower),
        (0, "Patrz na skraplacz", auto),
        (0, "Patrz na skraplacz", stop),
        (0, "Patrz na reaktor", |b| plant(b).cooling_set = 0.0),
        (1, "Zapamiętaj dawkę", stop),
        (1, "Patrz na dawkę", auto),
        (1, "Patrz na dawkę", |b| { let p = plant(b); (p.bypass_auto, p.bypass_set) = (false, 1.0) }),
        (1, "Patrz na rdzeń", inject),
        (1, "Patrz na rdzeń", |b| { let p = plant(b); (p.bypass_auto, p.bypass_set) = (false, 1.0) }),
        (1, "Zatrzymaj wyciek", |b| plant(b).run(900.0)),
        (1, "Zatrzymaj wyciek", inject),
        (2, "Patrz na prędkość", inject),
        (2, "Znajdź zapas wody", stop),
        (2, "Płyń dwadzieścia minut", stop),
        (2, "Płyń dwadzieścia minut", inject),
        (2, "Płyń dwadzieścia minut", turbine),
        (2, "Zatrzymaj wyciek", |b| plant(b).run(3000.0)),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, prank)) in list.into_iter().enumerate() {
            t.spawn(move || for s in &SCREENS[..2] {
                let mut b = app(called(HARD[k]), &format!("trudna-psota-{n}-{}", s.0), *s);
                until(&mut b, step);
                prank(&mut b);
                frames(&mut b, 3);
                finish(&mut b, &format!("{} {}, {step}, psota {n}", s.0, HARD[k]));
                assert!(plant(&mut b).melted() < 0.01);
            });
        }
        t.spawn(|| for s in &SCREENS[..2] {
            let mut b = app(called(HARD[0]), &format!("pompa-{}", s.0), *s);
            // Usunieta pompa: karta mowi, zeby to cofnac.
            let was = b.plan.clone();
            let id = pump(&b.plan, &b.check, Role::Feed).unwrap().id;
            b.plan.remove(id);
            b.check = b.plan.check();
            frames(&mut b, 3);
            assert!(slip(&b));
            b.plan = was;
            b.check = b.plan.check();
            frames(&mut b, 3);
            // Podniesiona tylko troche dalej siega wody, wiec krok nie mija.
            let at = pump(&b.plan, &b.check, Role::Feed).unwrap().center();
            haul_pump(&mut b, Role::Feed, [at[0], at[1] - 40.0]);
            assert_eq!(title(&b), "Podnieś pompę zasilającą");
            until(&mut b, "Napraw elektrownię");
            // Uruchomiona bez poprawki staje, a karta odsyla do projektu.
            b.start();
            frames(&mut b, 3);
            b.run.as_mut().unwrap().speed = 60.0;
            wait(&mut b, "zla pompa", slip);
            mend(&mut b);
            assert!(b.run.is_none());
            finish(&mut b, s.0);
            assert!(b.check.pumps.iter().all(|p| p.need <= 1.0));
        });
    });
}

const RODS_AND_DUTY: [&str; 4] = ["Wyrwany pręt w CANDU", "Wyrwany pręt w HTR", "Dyżur przy kulach", "Dyżur przy PWR"];

/// Krotkie czekanie w lekcjach o wyrwanych pretach i o dyzurze w HTR i w PWR.
#[test]
fn przy_pretach_i_na_dyzurach_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in RODS_AND_DUTY { t.spawn(move || clocked(name)); });
}

/// Liczby z tych lekcji zgadzaja sie z modelem w chwili, gdy gracz je czyta.
#[test]
fn prety_i_dyzury_mowia_prawde() {
    use elektrownia::plant::{Plant, Trip};
    use elektrownia::shift::Shift;
    type P = Plant;
    type D = Option<Shift>;
    // Co byloby dalej, gdyby nikt nic nie zrobil: usterka narasta az do SCRAM.
    fn bad(d: &D) -> Shift {
        let d = d.as_ref().unwrap();
        let mut q = Shift::drill(d.full, elektrownia::shift::Place::Cooling);
        (q.fault, q.from) = (d.fault, d.from);
        q
    }
    fn alone(p: &P, d: &D) -> P {
        let (mut p, mut d) = (p.clone(), bad(d));
        while p.scram.is_none() { p.step(); d.step(&mut p, 0.01); assert!(p.time < 20_000.0) }
        p
    }
    fn part(p: &P) -> f64 { p.power() / p.spec.rated }
    let facts: [(usize, &str, &str, fn(&P, &D) -> bool); 30] = [
        // Tak mowi pierwszy krok, w ktorym elektrownia jeszcze nie pracuje.
        (0, "Wyrwij pręt", "", |p, _| (99.0..101.0).contains(&p.pressure())),
        (0, "Zobacz, kto zatrzymał moc", "półtora raza", |p, _| (1.45..1.55).contains(&(p.peak / p.spec.rated))),
        (0, "Zobacz, kto zatrzymał moc", "pięciu setnych", |p, _| { let at = |t: &str| p.events.iter().find(|e| e.1.starts_with(t)).unwrap().0; (0.04..0.061).contains(&(at("SCRAM") - at("Pręt wyrwany"))) }),
        (0, "Porównaj z PWR", "dwa razy większa", |p, _| (1.9..2.1).contains(&part(p)) && p.scram.is_some() && p.rods < 0.3),
        (0, "Porównaj z PWR", "pięć razy mocniej", |p, _| (elektrownia::plan::Fuel::Pwr.spec().doppler / p.spec.doppler - 5.0).abs() < 0.01),
        (0, "Zgaś reakcję", "Prętów nie ruszysz", |p, _| p.bath.jammed && p.melted() == 0.0),
        (0, "Sprawdź, czy paliwo jest całe", "cały czas był pod wodą", |p, _| { let mut q = p.clone(); let mut bare = p.bare(); for _ in 0..180 { q.run(10.0); bare = bare.max(q.bare()) } bare == 0.0 && q.melted() == 0.0 && q.power() < 0.03 * p.spec.rated }),
        // Ponad szesc minut do zgasniecia przez sam wtrysk.
        (0, "Zgaś reakcję", "Prętów nie ruszysz", |p, _| { let mut q = p.clone(); while part(&q) > 0.1 { q.run(5.0) } (361.0..480.0).contains(&(q.time - p.time)) && q.melted() == 0.0 }),
        (1, "Patrz na moc", "kilka sekund", |p, _| { let mut q = p.clone(); let (mut top, mut at) = (0.0, 0.0); for _ in 0..300 { q.run(0.1); if q.power() > top { (top, at) = (q.power(), q.time) } } (3.0..9.0).contains(&(at - p.time)) }),
        (1, "Znajdź hamulec", "prawie pięciokrotnie", |p, _| (4.6..5.1).contains(&(p.peak / p.spec.rated))),
        (1, "Znajdź hamulec", "30% powyżej pełnej", |p, _| (1.24..1.36).contains(&part(p)) && { let mut q = p.clone(); q.run(300.0); (1.24..1.36).contains(&part(&q)) }),
        (1, "Zobacz, co ją zgasiło", "ponad 400 °C", |p, _| (400.0..500.0).contains(&(1620.0 - p.bed.top)) && p.scram.is_none() && p.neutrons < 1.0e-3 && p.rods < 0.5),
        (1, "Zrozum, dlaczego wróciła", "ruszyła od nowa", |p, _| p.power() > p.spec.rated && p.scram.is_none() && !p.auto),
        (1, "Poczekaj na pręty", "nie obudzi reakcji", |p, _| { let mut q = p.clone(); q.run(4.0 * 3600.0); q.neutrons < 1.0e-3 && q.dry < 1620.0 }),
        (2, "Znajdź usterkę", "o 100 °C za gorące", |p, d| (p.dry - 850.0 - 100.0).abs() < 15.0 && p.recirc < 0.7 && d.as_ref().unwrap().fixed.is_none() && p.pressure() > 64.0),
        (2, "Poczekaj na ekipę", "Przy 1200 °C", |p, d| { let q = alone(p, d); (1190.0..1210.0).contains(&q.dry) && q.time - p.time > 3600.0 }),
        (2, "Patrz, jak stygną kule", "ile trzeba", |p, d| d.as_ref().unwrap().fixed.is_some() && p.scram.is_none()),
        (2, "Znajdź ciśnienie helu", "ponad 60 barów", |p, _| p.pressure() > 60.0),
        (2, "Znajdź drugą usterkę", "ciśnienie spada", |p, d| p.pressure() < 60.0 && (0.77..0.83).contains(&p.recirc) && d.as_ref().unwrap().fixed.is_none()),
        (2, "Poczekaj na ekipę 2", "Poniżej 55 barów", |p, d| { let q = alone(p, d); q.scram.unwrap().0 == Trip::PressureLow && (54.0..56.0).contains(&q.pressure()) && q.time - p.time > 3600.0 }),
        (2, "Zapamiętaj różnicę", "trzymała 80%", |p, _| (0.78..0.82).contains(&p.recirc) && p.pressure() > 63.0),
        (2, "Porównuj trzy liczby 2", "prawie nic nie pokażą", |p, d| { let (mut q, mut d) = (p.clone(), bad(d)); q.target = 0.8; while q.pressure() > 60.0 { q.step(); d.step(&mut q, 0.01) } (q.dry - p.dry).abs() < 20.0 }),
        (3, "Znajdź usterkę", "prawie wyjęte", |p, d| p.rods < 0.1 && (755.0..775.0).contains(&p.electric) && p.boron > 860.0 && d.as_ref().unwrap().fixed.is_none()),
        (3, "Poczekaj na ekipę", "moc zacznie spadać", |p, d| { let (mut q, mut d) = (p.clone(), bad(d)); for _ in 0..720_000 { q.step(); d.step(&mut q, 0.01) } q.rods == 0.0 && part(&q) < 0.65 }),
        (3, "Patrz, jak wracają pręty", "Boru ubywa", |p, _| { let mut q = p.clone(); q.run(900.0); q.boron < p.boron - 5.0 && q.rods > p.rods }),
        (3, "Znajdź ciśnienie w reaktorze", "150 barów", |p, _| (148.0..152.0).contains(&p.primary.p)),
        (3, "Znajdź drugą usterkę", "pracują na 100%", |p, d| p.keeper.heating > 0.99 && p.primary.p < 146.0 && (0.59..0.61).contains(&p.primary.level) && d.as_ref().unwrap().fixed.is_none()),
        (3, "Poczekaj na ekipę 2", "automat wyłączyłby reaktor", |p, d| { let q = alone(p, d); q.scram.unwrap().0 == Trip::PressureLow && q.time - p.time > 2400.0 }),
        (3, "Patrz, jak wraca ciśnienie", "grzałki dalej grzeją", |p, d| p.keeper.heating > 0.9 && d.as_ref().unwrap().fixed.is_some()),
        (3, "Zapamiętaj ślady", "ukrywa usterkę", |p, _| p.primary.p > 149.0 && p.scram.is_none()),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, words, ok)) in facts.into_iter().enumerate() {
            t.spawn(move || {
                let mut b = app(called(RODS_AND_DUTY[k]), &format!("dyzury-{n}"), SCREENS[0]);
                // Krok z tym samym tytulem w drugiej czesci lekcji.
                let step = step.strip_suffix(" 2").map_or(step, |s| { until(&mut b, if k == 2 { "Znajdź ciśnienie helu" } else { "Znajdź drugą usterkę" }); s });
                until(&mut b, step);
                assert!(b.lesson.as_ref().unwrap().step().unwrap().text.contains(words), "{step}: nie ma {words}");
                let r = b.run.as_ref().unwrap();
                let p = &r.plant;
                assert!(ok(p, &r.shift), "{}: {step}: {words}: t {} P {} szczyt {} kula {} do {} dmuchawa {} bar {} prety {} bor {} prad {} grzalki {} stabilizator {} n {} scram {:?}", RODS_AND_DUTY[k], p.time, p.power(), p.peak, p.dry, p.bed.top, p.recirc, p.pressure(), p.rods, p.boron, p.electric, p.keeper.heating, p.primary.level, p.neutrons, p.scram);
            });
        }
        // Kto dlugo mysli nad zadaniem albo zwleka z dmuchawa, i tak widzi to, co obiecuje tekst.
        for (wait, late) in [(0.0, 0.0), (1800.0, 0.0), (0.0, 1800.0), (7200.0, 3600.0)] {
            t.spawn(move || {
                let mut b = app(called(RODS_AND_DUTY[1]), &format!("mysli-{wait}-{late}"), SCREENS[0]);
                until(&mut b, "Zgaś reakcję bez prętów");
                plant(&mut b).run(wait);
                until(&mut b, "Włącz dmuchawę");
                plant(&mut b).run(late);
                until(&mut b, "Wyłącz reaktor");
                let top = plant(&mut b).bed.top;
                assert!(top < 1350.0, "{wait} {late}: {top}");
                finish(&mut b, "dlugie myslenie");
            });
        }
    });
}

/// Pomylki w tych lekcjach: kazda da sie naprawic tym, co podswietla karta.
#[test]
fn prety_i_dyzury_wybaczaja_pomylki() {
    use elektrownia::plant::Trip;
    use elektrownia::shift::Place as Spot;
    type Prank = fn(&mut Bot);
    let stop: Prank = |b| plant(b).trip(Trip::Manual);
    let auto: Prank = |b| plant(b).auto ^= true;
    let fan: Prank = |b| plant(b).recirc_on ^= true;
    let turbine: Prank = |b| plant(b).stop_turbine("Turbina odcięta ręcznie");
    let anew: Prank = |b| b.start();
    // Ekipa w zlym miejscu: sprawdza je 20 minut i wraca.
    let wrong: Prank = |b| { let now = plant(b).time; b.run.as_mut().unwrap().shift.as_mut().unwrap().send(Spot::Gauge, now) };
    let list: [(usize, &str, Prank); 39] = [
        (0, "Wyrwij pręt", auto),
        (0, "Wyrwij pręt", stop),
        (0, "Zatnij pręty", stop),
        (0, "Zatnij pręty", |b| plant(b).eject(0.005)),
        (0, "Wyrwij pręt jeszcze raz", |b| plant(b).jam()),
        (0, "Wyrwij pręt jeszcze raz", stop),
        (0, "Wyrwij pręt jeszcze raz", auto),
        (0, "Poczekaj kilkanaście sekund", |b| plant(b).dump()),
        (0, "Zgaś reakcję", |b| plant(b).run(900.0)),
        (0, "Zgaś reakcję", |b| plant(b).jam()),
        (0, "Zgaś reakcję", anew),
        (0, "Zgaś reakcję", |b| plant(b).injection_ok = false),
        (1, "Wyrwij pręt", auto),
        (1, "Wyrwij pręt", fan),
        (1, "Wyrwij pręt", stop),
        (1, "Zgaś reakcję bez prętów", stop),
        (1, "Zgaś reakcję bez prętów", auto),
        (1, "Zgaś reakcję bez prętów", anew),
        (1, "Poczekaj, aż reakcja zgaśnie", fan),
        (1, "Włącz dmuchawę", stop),
        (1, "Włącz dmuchawę", |b| plant(b).run(7200.0)),
        (2, "Ustaw moc dla miasta", fan),
        (2, "Porównuj trzy liczby", fan),
        (2, "Porównuj trzy liczby", auto),
        (2, "Porównuj trzy liczby", |b| plant(b).target = 0.4),
        (2, "Znajdź usterkę", wrong),
        (2, "Znajdź usterkę", fan),
        (2, "Znajdź usterkę", stop),
        (2, "Patrz, jak stygną kule", turbine),
        (2, "Znajdź drugą usterkę", wrong),
        (2, "Znajdź drugą usterkę", anew),
        (2, "Znajdź drugą usterkę", stop),
        (3, "Patrz, co robi automat", auto),
        (3, "Patrz, co robi automat", |b| plant(b).boron_set = 1200.0),
        (3, "Znajdź usterkę", wrong),
        (3, "Znajdź usterkę", stop),
        (3, "Znajdź drugą usterkę", wrong),
        (3, "Znajdź drugą usterkę", anew),
        (3, "Patrz, jak wraca ciśnienie", turbine),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, prank)) in list.into_iter().enumerate() {
            t.spawn(move || for s in &SCREENS[..2] {
                let mut b = app(called(RODS_AND_DUTY[k]), &format!("dyzur-psota-{n}-{}", s.0), *s);
                until(&mut b, step);
                prank(&mut b);
                frames(&mut b, 3);
                finish(&mut b, &format!("{} {}, {step}, psota {n}", s.0, RODS_AND_DUTY[k]));
                assert!(plant(&mut b).melted() < 0.01);
            });
        }
    });
}

const CITY: [&str; 3] = ["Pierwsze zlecenie", "Miasto zasypia", "Surowszy odbiór"];

/// Krotkie czekanie w lekcjach o pracy dla miasta.
#[test]
fn w_lekcjach_o_miescie_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in CITY { t.spawn(move || clocked(name)); });
}

/// Zmienia element na rysunku od srodka, tak jak suwak w panelu.
fn resize(b: &mut Bot, k: Kind, axis: usize, v: f32) {
    let id = b.plan.first(k).unwrap().id;
    let i = b.plan.item_mut(id).unwrap();
    (i.at[axis], i.size[axis]) = (i.at[axis] - if axis == 0 || k == Kind::Turbine { (v - i.size[axis]) / 2.0 } else { v - i.size[axis] }, v);
    b.check = b.plan.check();
    b.trials = None;
    frames(b, 3);
}
fn hours(b: &mut Bot) -> f64 {
    plant(b).time / 3600.0
}

/// Pomylki w lekcjach o pracy dla miasta.
#[test]
fn lekcje_o_miescie_wybaczaja_pomylki() {
    use elektrownia::plant::Trip;
    std::thread::scope(|t| {
        // Zlecenie: rozruch zamiast odbioru, rozebrany projekt, za mala turbina, zamkniete wyniki i dyzur od nowa.
        for s in &SCREENS[..3] { t.spawn(move || {
            let mut b = app(called(CITY[0]), &format!("zlecenie-{}", s.0), *s);
            until(&mut b, "Zrób odbiór gotowca");
            b.start();
            frames(&mut b, 3);
            mend(&mut b);
            assert!(b.run.is_none());
            // Odbior ma dotyczyc gotowca, bo o jego wyniku mowi nastepny krok.
            resize(&mut b, Kind::Core, 0, 60.0);
            mend(&mut b);
            assert_eq!(title(&b), "Zrób odbiór gotowca");
            until(&mut b, "Poszerz turbinę do 6 m");
            let whole = b.plan.clone();
            let id = b.plan.first(Kind::Turbine).unwrap().id;
            b.plan.remove(id);
            b.check = b.plan.check();
            frames(&mut b, 3);
            assert!(slip(&b), "bez turbiny");
            b.plan = whole;
            b.check = b.plan.check();
            frames(&mut b, 3);
            resize(&mut b, Kind::Core, 0, 50.0);
            assert_eq!(title(&b), "Poszerz rdzeń do 3 m");
            until(&mut b, "Zmieść się w cenie");
            // Za duza chlodnia nie miesci sie w cenie.
            resize(&mut b, Kind::Tower, 0, 260.0);
            resize(&mut b, Kind::Condenser, 1, 180.0);
            assert!(b.bill().0 > b.bill().1 && slip(&b), "cena {:?}", b.bill());
            suit(&mut b);
            // Przesunieta obudowa zostaje zaznaczona, a przycisk i tak ma byc widoczny.
            let id = b.plan.first(Kind::Containment).unwrap().id;
            b.plan.item_mut(id).unwrap().at[0] += 150.0;
            b.check = b.plan.check();
            b.chosen = Some(id);
            frames(&mut b, 3);
            mend(&mut b);
            assert_eq!(title(&b), "Poszerz rdzeń do 3 m");
            until(&mut b, "Zmieść się w cenie");
            let id = b.plan.first(Kind::Containment).unwrap().id;
            b.plan.remove(id);
            b.check = b.plan.check();
            frames(&mut b, 3);
            mend(&mut b);
            assert_eq!(title(&b), "Poszerz rdzeń do 3 m");
            until(&mut b, "Zmieść się w cenie");
            // Skraplacz juz pasuje, a o chlodni gracz zapomnial.
            resize(&mut b, Kind::Condenser, 1, 100.0);
            resize(&mut b, Kind::Tower, 0, 90.0);
            assert!(!slip(&b));
            spot(&mut b, "odbior");
            wait(&mut b, "wyniki", |b| b.trials.as_ref().is_some_and(|t| t.iter().all(|t| t.done.is_some())));
            assert!(b.trials.as_ref().unwrap().iter().any(|t| !t.done.unwrap().good), "{} {:?} {:?}", s.0, b.check.room, b.trials.as_ref().unwrap().iter().map(|t| t.done.unwrap().mw).collect::<Vec<_>>());
            spot(&mut b, "zamknij");
            assert!(b.trials.is_none() && title(&b) == "Zmieść się w cenie");
            // Troche inny projekt tez jest dobry, a lekcja nie wraca juz do rozmiarow z polecen.
            resize(&mut b, Kind::Tower, 0, 160.0);
            resize(&mut b, Kind::Core, 1, 63.0);
            until(&mut b, "Zacznij dyżur");
            b.trials = None;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Zmieść się w cenie");
            until(&mut b, "Zobacz, co cię czeka");
            b.start();
            frames(&mut b, 3);
            mend(&mut b);
            finish(&mut b, s.0);
        }); }
        for s in &SCREENS[..3] { t.spawn(move || strict_slips(s)); }
        // Noc: za nisko, za wysoko, wylaczony automat, SCRAM i odcieta turbina.
        for s in &SCREENS[..2] { t.spawn(move || {
            let mut b = app(called(CITY[1]), &format!("noc-{}", s.0), *s);
            until(&mut b, "Patrz na pręty");
            plant(&mut b).target = 0.8;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Zejdź za miastem");
            until(&mut b, "Patrz na pręty");
            plant(&mut b).trip(Trip::Manual);
            frames(&mut b, 3);
            mend(&mut b);
            assert_eq!(title(&b), "Przeczytaj noc z wykresu");
            // Kto przeczeka cala dobe, i tak zaczyna noc od nowa.
            until(&mut b, "Zacznij noc od nowa");
            let p = plant(&mut b);
            (p.starved, p.scram, p.time) = (false, None, 31.0 * 3600.0);
            frames(&mut b, 3);
            assert_eq!(title(&b), "Zacznij noc od nowa");
            until(&mut b, "Wybierz moc na noc");
            for (low, h) in [(0.55, 8.0), (1.0, 10.0)] {
                plant(&mut b).target = low;
                b.run.as_mut().unwrap().speed = 600.0;
                for _ in 0..600 { if hours(&mut b) > h { break } b.run.as_mut().unwrap().speed = 600.0; frames(&mut b, 6) }
                assert!(title(&b) == "Wybierz moc na noc" && slip(&b), "{low}");
                mend_once(&mut b);
                assert!((4.0..4.1).contains(&hours(&mut b)), "{low}");
            }
            plant(&mut b).auto = false;
            frames(&mut b, 3);
            mend(&mut b);
            assert!(plant(&mut b).auto && title(&b) == "Wybierz moc na noc");
            until(&mut b, "Poczekaj do piątej jeszcze raz");
            plant(&mut b).trip(Trip::Manual);
            frames(&mut b, 3);
            mend_once(&mut b);
            assert_eq!(title(&b), "Wybierz moc na noc");
            until(&mut b, "Poczekaj do piątej jeszcze raz");
            plant(&mut b).stop_turbine("Turbina odcięta ręcznie");
            finish(&mut b, s.0);
        }); }
    });
}
/// Usuwa pierwszy taki element.
fn take_away(b: &mut Bot, k: Kind) {
    let id = b.plan.first(k).unwrap().id;
    b.plan.remove(id);
    b.check = b.plan.check();
    b.trials = None;
    frames(b, 3);
}
/// Odbior az do wynikow, a potem to, co podswietli lekcja: zamkniecie wynikow.
fn fails(b: &mut Bot, advice: &str) {
    spot(b, "odbior");
    wait(b, "wyniki", |b| b.trials.as_ref().is_some_and(|t| t.iter().all(|t| t.done.is_some())));
    frames(b, 3);
    let said = |b: &Bot| b.lesson.as_ref().unwrap().step().unwrap().goal.slip(&b.a).unwrap_or("");
    assert!(said(b).starts_with(advice), "{}: {:?}", title(b), said(b));
    // Najdluzsza karta: podpowiedz, rada i polecenie naraz.
    let asked = std::mem::replace(&mut b.lesson.as_mut().unwrap().asked, true);
    frames(b, 2);
    clear(b, advice);
    b.lesson.as_mut().unwrap().asked = asked;
    frames(b, 2);
    spot(b, "zamknij");
    // Rada zostaje, a odbior tego samego rysunku nie swieci, bo nic nowego nie powie.
    assert!(b.trials.is_none() && said(b).starts_with(advice) && b.spot.is_none(), "{}: {:?}", title(b), said(b));
}
/// Surowszy odbior: rozruch zamiast odbioru, zly zakup, brak rury, za wysoka cena, cofniety diesel, za slabe akumulatory i gotowiec w polowie.
fn strict_slips(s: &(&str, f32, f32, f32)) {
    let mut b = app(called(CITY[2]), &format!("surowy-{}", s.0), *s);
    until(&mut b, "Zrób odbiór tego bloku");
    b.start();
    frames(&mut b, 3);
    mend(&mut b);
    assert!(b.run.is_none());
    resize(&mut b, Kind::Core, 0, 60.0);
    mend(&mut b);
    // Poprawiony juz projekt nie zalicza odbioru gotowca, bo nastepny krok mowi o jego wyniku.
    b.plan.equip(Kind::Injection, 0.0);
    b.check = b.plan.check();
    b.try_out();
    wait(&mut b, "wyniki", |b| b.trials.as_ref().is_some_and(|t| t.iter().all(|t| t.done.is_some())));
    frames(&mut b, 3);
    assert_eq!(title(&b), "Zrób odbiór tego bloku");
    mend(&mut b);
    until(&mut b, "Otwórz cennik");
    // Zaznaczony element nie chowa cennika, o ktory prosi lekcja.
    b.chosen = Some(b.plan.first(Kind::Turbine).unwrap().id);
    b.start();
    frames(&mut b, 3);
    mend(&mut b);
    until(&mut b, "Zdaj odbiór");
    assert!(!slip(&b) && b.spot.is_none(), "{}: od razu nic nie podpowiada", s.0);
    // Drugi diesel daje prad, a zabraklo wody.
    furnish(&mut b, Kind::Diesel);
    fails(&mut b, "Znowu zabrakło wody");
    let id = b.plan.items.iter().filter(|i| i.kind == Kind::Diesel).map(|i| i.id).max().unwrap();
    b.plan.remove(id);
    // Zbiornik bez rury, ale lekcja prowadzi do narzedzia.
    b.plan.equip(Kind::Accumulator, 0.0);
    let all = b.plan.clone();
    b.plan.pipes.pop();
    b.check = b.plan.check();
    frames(&mut b, 3);
    assert!(slip(&b), "bez rury");
    spot(&mut b, "rura");
    assert_eq!(b.tool, Tool::Pipe);
    b.tool = Tool::Select;
    b.plan = all;
    // Wszystko naraz jest za drogie.
    for k in [Kind::Injection, Kind::Battery, Kind::Diesel, Kind::Filter] { b.plan.equip(k, 0.0); }
    b.check = b.plan.check();
    frames(&mut b, 3);
    assert!(b.bill().0 > b.bill().1 && slip(&b), "cena");
    b.plan.items.retain(|i| !matches!(i.kind, Kind::Battery | Kind::Filter));
    take_away(&mut b, Kind::Accumulator);
    let id = b.plan.items.iter().filter(|i| i.kind == Kind::Diesel).map(|i| i.id).max().unwrap();
    b.plan.remove(id);
    b.check = b.plan.check();
    until(&mut b, "Postaw akumulatory");
    // Cofniety diesel wraca do usuwania.
    furnish(&mut b, Kind::Diesel);
    assert_eq!(title(&b), "Usuń generator awaryjny");
    b.start();
    frames(&mut b, 3);
    mend(&mut b);
    until(&mut b, "Zrób odbiór z akumulatorami");
    take_away(&mut b, Kind::Battery);
    assert_eq!(title(&b), "Postaw akumulatory");
    until(&mut b, "Zrób odbiór z akumulatorami");
    // Malutkie akumulatory nie starcza na nic, a dwa zbiorniki pod azotem na wszystko.
    resize(&mut b, Kind::Battery, 0, 40.0);
    resize(&mut b, Kind::Battery, 1, 30.0);
    fails(&mut b, "Te akumulatory");
    resize(&mut b, Kind::Battery, 0, 80.0);
    resize(&mut b, Kind::Battery, 1, 60.0);
    for _ in 0..2 { furnish(&mut b, Kind::Accumulator) }
    fails(&mut b, "Zapas pod azotem");
    for _ in 0..2 { take_away(&mut b, Kind::Accumulator) }
    until(&mut b, "Zdaj odbiór jeszcze raz");
    assert!(!slip(&b) && b.spot.is_none(), "{}: od razu nic nie podpowiada", s.0);
    // Gotowiec w polowie: znowu brakuje drugiego wtrysku.
    let mine = b.plan.clone();
    b.plan = elektrownia::plan::Plan { name: mine.name.clone(), ..elektrownia::order::drill(elektrownia::order::CITY) };
    b.check = b.plan.check();
    frames(&mut b, 3);
    fails(&mut b, "Znowu zabrakło wody");
    // Bez akumulatorow, z drugim zbiornikiem: to tez dobre rozwiazanie.
    furnish(&mut b, Kind::Accumulator);
    finish(&mut b, s.0);
    assert!(b.bill().0 <= b.bill().1);
}
/// Jedno klikniecie podpowiedzi; po nowej nocy karta od razu prosi o nizsza moc.
fn mend_once(b: &mut Bot) {
    assert!(slip(b), "{}: nie ma podpowiedzi", title(b));
    spot(b, title(b));
    frames(b, 5);
}

/// Zlecenie z lekcji jest na niby: nie rusza wynikow, rysunku ani rekordu gracza.
#[test]
fn lekcja_nie_psuje_zlecen_gracza() {
    let mut b = app(called(CITY[0]), "zapis", SCREENS[0]);
    let mine = [("zlecenia.txt", "72 0 0"), ("zlecenie-1.txt", "moj rysunek"), ("dyzur.txt", "81")];
    std::fs::create_dir_all(&b.folder).unwrap();
    for (name, text) in mine { std::fs::write(b.folder.join(name), text).unwrap() }
    let same = |b: &Bot| for (name, text) in mine { assert_eq!(std::fs::read_to_string(b.folder.join(name)).unwrap(), text, "{name}") };
    until(&mut b, "Zobacz, co cię czeka");
    // Gracz nie klika Dalej, tylko prowadzi dyzur do konca.
    plant(&mut b).time = elektrownia::shift::DAY - 0.05;
    frames(&mut b, 5);
    assert!(b.run.as_ref().unwrap().shift.as_ref().unwrap().done);
    same(&b);
    // Przerwij: zostaje zwykly projekt bez zlecenia i bez dyzuru.
    let (c, s) = (b.lesson.as_ref().unwrap().card, 0.75);
    click(&mut b, [c[0] + 80.0 * s, c[1] + c[3] - 39.0 * s]);
    assert!(b.lesson.is_none() && b.order.is_none() && b.run.is_none());
    b.start();
    frames(&mut b, 5);
    b.save();
    same(&b);
    // Zapis z lekcji nie trafia do pliku prawdziwego zlecenia.
    b.take(elektrownia::order::TOWN);
    b.save();
    let mine_too = std::fs::read_to_string(b.folder.join("Miasteczko.json")).unwrap();
    b.learn(called(CITY[0]));
    b.plan.items.pop();
    b.save();
    assert_eq!(std::fs::read_to_string(b.folder.join("Miasteczko.json")).unwrap(), mine_too);
    std::fs::write(b.folder.join(mine[1].0), mine[1].1).unwrap();
    // Prawdziwe zlecenie po lekcji zaczyna sie od rysunku gracza, a lekcja po zleceniu go zapisuje.
    b.learn(called(CITY[0]));
    b.take(elektrownia::order::CITY);
    assert!(b.plan.name.contains("Wojew"));
    b.plan.name = "Moje".into();
    b.learn(called(CITY[0]));
    assert!(std::fs::read_to_string(b.folder.join("zlecenie-2.txt")).unwrap().contains("Moje"));
    b.open(elektrownia::plan::Plan::preset(elektrownia::plan::Fuel::Pwr));
    same(&b);
    assert!(b.order.is_none());
    // Tak samo zwykla lekcja: gotowiec nazywa sie jak projekt gracza.
    b.save();
    let file = b.folder.join(format!("{}.json", b.plan.name.replace(|c: char| !c.is_alphanumeric() && c != '-', "_")));
    let mine_pwr = std::fs::read_to_string(&file).unwrap();
    b.learn(called(BIGGER));
    resize(&mut b, Kind::Core, 0, 120.0);
    b.save();
    assert!(!b.plan.name.contains("lekcja") && std::fs::read_to_string(&file).unwrap() == mine_pwr);
    // Drugie zlecenie: premia gracza nie zmienia budzetu z lekcji, a jego rysunek zostaje.
    let two = std::fs::read_to_string(b.folder.join("zlecenie-2.txt")).unwrap();
    b.learn(called(CITY[2]));
    frames(&mut b, 3);
    assert!(b.deals().bonus(elektrownia::order::CITY) > 0.0 && b.bill().1 == elektrownia::order::ORDERS[elektrownia::order::CITY].budget);
    until(&mut b, "Usuń generator awaryjny");
    b.trials = None;
    b.order_duty(5);
    plant(&mut b).time = elektrownia::shift::DAY - 0.05;
    frames(&mut b, 5);
    b.save();
    same(&b);
    assert_eq!(std::fs::read_to_string(b.folder.join("zlecenie-2.txt")).unwrap(), two);
    b.take(elektrownia::order::CITY);
    assert!(b.plan.name == "Moje" && b.bill().1 > elektrownia::order::ORDERS[elektrownia::order::CITY].budget);
    std::fs::remove_dir_all(&b.folder).unwrap();
}

/// Liczby i obietnice z lekcji o pracy dla miasta.
#[test]
fn lekcje_o_miescie_mowia_prawde() {
    use elektrownia::order::{cost, worth, Book, CITY as BIG, ORDERS, PASS, TOWN};
    use elektrownia::plan::{Fuel, Plan};
    let says = |k: usize, step: &str, words: &str| { let c = &COURSES[called(CITY[k])]; assert!(c.steps.iter().any(|s| s.title == step && s.text.contains(words)) || step == "koniec" && c.end.contains(words), "{step}: {words}") };
    let full = |b: &Bot| b.trials.as_ref().unwrap()[0].done.unwrap().mw;
    std::thread::scope(|t| {
        t.spawn(move || {
            let mut b = app(called(CITY[0]), "prawda-zlecenie", SCREENS[0]);
            says(0, "Przeczytaj zamówienie", &format!("{:.0} mln", ORDERS[TOWN].budget));
            assert!(cost(&b.plan) < ORDERS[TOWN].budget);
            until(&mut b, "Przeczytaj wynik");
            says(0, "Przeczytaj wynik", "261 MW");
            let good = b.trials.as_ref().unwrap().iter().map(|t| t.done.unwrap().good).collect::<Vec<_>>();
            assert!((full(&b) - 261.0).abs() < 1.0 && good == [false, true], "{} {good:?}", full(&b));
            until(&mut b, "Poszerz rdzeń do 3 m");
            let price = |b: &Bot, k| worth(&b.plan, b.plan.first(k).unwrap());
            let was = b.check.spec.unwrap().rated;
            until(&mut b, "Podwyższ rdzeń do 3 m");
            assert!((1.40..1.48).contains(&(b.check.spec.unwrap().rated / was)));
            until(&mut b, "Znajdź, co nie nadąża");
            let room = b.check.room.map(|r| (100.0 * r).round());
            says(0, "Znajdź, co nie nadąża", &format!("{}% pary, skraplacz odbierze {}% ciepła, a chłodnia {}%", room[0], room[1], room[3]));
            assert!(room[2] > 200.0, "{room:?}");
            assert!([Kind::Condenser, Kind::Tower, Kind::Pump].iter().all(|&k| price(&b, k) < price(&b, Kind::Turbine) + price(&b, Kind::Generator)));
            until(&mut b, "Zmieść się w cenie");
            let (room, paid) = (b.check.room, cost(&b.plan));
            assert!((1.07..1.12).contains(&room[0]) && room[1] < 0.8 && room[3] < 0.62, "{room:?} {paid}");
            suit(&mut b);
            assert!((50.0..70.0).contains(&(cost(&b.plan) - paid)) && b.check.room.iter().all(|r| *r > 1.0), "{} {:?}", cost(&b.plan) - paid, b.check.room);
            until(&mut b, "Zacznij dyżur");
            assert!(full(&b) >= 450.0 && b.check.ready() && cost(&b.plan) < ORDERS[TOWN].budget);
            until(&mut b, "Zobacz, co cię czeka");
            says(0, "Zobacz, co cię czeka", &format!("Od {PASS} punktów"));
            says(0, "Zobacz, co cię czeka", &format!("{:.0} mln", Book::load(&(PASS + 1).to_string()).bonus(BIG)));
            for o in ORDERS.iter().filter(|o| o.mw != 450.0) { says(0, "koniec", &format!("{:.0} MW", o.mw)) }
            // Po miasteczku otwiera sie dokladnie tych piec.
            let book = Book::load(&PASS.to_string());
            for (n, o) in ORDERS.iter().enumerate().filter(|x| x.0 != TOWN) {
                assert!(book.open(n) == (n <= BIG), "{}", o.name);
                if book.open(n) && n != BIG { says(0, "koniec", &format!("{:.0} MW z {}{}", o.mw, if o.blocks > 1 { "dwoma " } else { "" }, Plan::preset(o.fuel).check().spec.unwrap().name)) }
            }
        });
        t.spawn(move || {
            let mut b = app(called(CITY[1]), "prawda-noc", SCREENS[0]);
            until(&mut b, "Przeczytaj noc z wykresu");
            let d = b.run.as_ref().unwrap().shift.as_ref().unwrap();
            assert!([(5.0, 0.3), (10.0, 0.3), (11.0, 1.0)].iter().all(|(h, v)| (d.demand(h * 3600.0) / d.full - v).abs() < 1.0e-6));
            until(&mut b, "Zobacz, co zgasiło reaktor");
            says(1, "Zobacz, co zgasiło reaktor", "Przy 20%");
            assert!((0.199..0.202).contains(&plant(&mut b).rods), "{}", plant(&mut b).rods);
            until(&mut b, "Zobacz miasto bez prądu");
            says(1, "Zobacz miasto bez prądu", "dwa razy tyle");
            let p = plant(&mut b);
            assert!((1.9..2.2).contains(&p.xenon) && p.target == 1.0 && p.electric < 10.0, "{} {}", p.xenon, p.electric);
            let mut p = p.clone();
            while p.power() < 0.5 * p.spec.rated && p.time < 40.0 * 3600.0 { p.run(600.0) }
            assert!((24.0 + 3.0..24.0 + 12.0).contains(&(p.time / 3600.0)), "rusza po {}", p.time / 3600.0);
            until(&mut b, "Obudź reaktor");
            let held = plant(&mut b).rods;
            // Kilka minut do pelnej mocy, a miastu nie brakuje pradu ani przez chwile.
            until(&mut b, "Poczekaj do piątej jeszcze raz");
            let r = b.run.as_ref().unwrap();
            let (d, mut p) = (r.shift.as_ref().unwrap(), r.plant.clone());
            let from = p.time;
            let mut full = None;
            while p.time < 11.0 * 3600.0 {
                p.run(10.0);
                assert!(d.lack(&p) == 0.0, "{}", p.time);
                if p.power() > 0.97 * p.spec.rated { full = full.or(Some(p.time - from)) }
            }
            assert!(full.is_some_and(|t| t < 900.0), "{full:?}");
            until(&mut b, "Porównaj obie noce");
            let p = plant(&mut b);
            assert!(p.rods > held + 0.02 && p.electric > 0.97 * p.spec.rated / 2.87, "{} {held} {}", p.rods, p.electric);
        });
        t.spawn(move || {
            use elektrownia::order::fresh;
            use elektrownia::trial::Case;
            let mut b = app(called(CITY[2]), "prawda-surowy", SCREENS[0]);
            says(2, "Przeczytaj zamówienie", &format!("{:.0} MW i ma {:.0} mln", ORDERS[BIG].mw, ORDERS[BIG].budget));
            assert!(ORDERS[BIG].cases == [Case::Full, Case::Grid, Case::Break, Case::Pumps]);
            until(&mut b, "Znajdź, czego zabrakło");
            let done = |b: &Bot| b.trials.as_ref().unwrap().iter().map(|t| t.done.unwrap()).collect::<Vec<_>>();
            let good = |b: &Bot| done(b).iter().map(|d| d.good).collect::<Vec<_>>();
            assert!(good(&b) == [true, true, true, false] && (full(&b) - 1385.0).abs() < 1.0);
            assert!((15.0..20.0).contains(&(done(&b)[3].melted.unwrap() / 60.0)), "{:?}", done(&b));
            let left = b.bill().1 - b.bill().0;
            assert!((245.0..265.0).contains(&left), "{left}");
            let price = |k| worth(&b.plan, b.plan.first(k).unwrap());
            assert!(price(Kind::Core) == 700.0 && price(Kind::Diesel) + price(Kind::Injection) == 150.0 && elektrownia::order::prices(&b.plan)[0].0 == Kind::Core);
            let each = [Kind::Injection, Kind::Accumulator, Kind::Diesel, Kind::Battery, Kind::Filter].map(|k| fresh(k, Fuel::Bwr));
            assert!(each == [70.0, 90.0, 80.0, 40.0, 60.0] && each.iter().sum::<f64>() == 340.0 && left < 340.0);
            // Sama elektrownia bez diesla oblewa, a z akumulatorami tylko probe z rura, takze ze zbiornikiem pod azotem.
            until(&mut b, "Porównaj diesla z akumulatorami");
            assert_eq!(good(&b), [true, true, false, true]);
            assert_eq!(worth(&b.plan, b.plan.first(Kind::Battery).unwrap()), 40.0);
            for o in &ORDERS[BIG + 1..] {
                let told = COURSES[called(CITY[2])].end.contains(&format!("{:.0} MW", o.mw));
                assert!(told == o.cases.contains(&Case::Wave) && told == (o.cases.contains(&Case::Worst) && !o.extra()), "{}", o.name);
            }
        });
        // Granica, o ktorej mowi podpowiedz, i cena przetrwania.
        for low in [0.59, 0.60, 0.65, 0.75] {
            t.spawn(move || {
                let mut p = Plan::preset(Fuel::Rbmk).check().plant().unwrap();
                p.run(10.0);
                let full = p.electric;
                p.target = low;
                p.run(6.0 * 3600.0);
                assert_eq!(p.starved, low < 0.6, "{low}");
                assert!(p.starved || p.electric >= 1.98 * 0.3 * full, "{low}");
            });
        }
        t.spawn(move || {
            says(1, "koniec", "po ok. pół godzinie");
            let mut p = Plan::preset(Fuel::Pwr).check().plant().unwrap();
            p.run(10.0);
            p.target = 0.3;
            p.run(6.0 * 3600.0);
            let (from, bor) = (p.time, p.boron);
            p.target = 1.0;
            while p.power() < 0.98 * p.spec.rated && p.time < from + 7200.0 { p.run(30.0) }
            assert!((22.0..38.0).contains(&((p.time - from) / 60.0)) && p.boron < bor - 30.0, "{} {bor} {}", (p.time - from) / 60.0, p.boron);
        });
        t.spawn(move || {
            says(1, "koniec", "ok. 60%");
            for seed in 0..50 {
                let d = elektrownia::shift::Shift::new(seed, 1.0);
                let least = (0..=24).map(|h| d.demand(h as f64 * 3600.0)).fold(1.0, f64::min);
                assert!((0.57..0.64).contains(&least), "{least}");
            }
        });
    });
}

const BIGGER: &str = "Powiększ PWR";

/// Krotkie czekanie w lekcji o wiekszym PWR.
#[test]
fn w_lekcji_o_wiekszym_pwr_nie_czeka_sie_dlugo() {
    clocked(BIGGER);
}

/// Pomylki w lekcji o wiekszym PWR: usuniety element, zly wymiar, za wczesne uruchomienie i SCRAM nie w pore.
#[test]
fn lekcja_o_wiekszym_pwr_wybacza_pomylki() {
    use elektrownia::plant::Trip;
    let undo = |b: &mut Bot, plan: &elektrownia::plan::Plan| { b.plan = plan.clone(); b.check = b.plan.check(); frames(b, 3) };
    let remove = |b: &mut Bot, id: u32| { b.plan.remove(id); b.check = b.plan.check(); frames(b, 3) };
    std::thread::scope(|t| {
        // Budowanie: pompy nie ma, jest za slaba, wytwornica zmalala, a na koncu ktos uruchamia za wczesnie.
        t.spawn(move || for s in [SCREENS[1], SCREENS[3]] {
            let mut b = app(called(BIGGER), &format!("wiekszy-budowa-{}", s.0), s);
            until(&mut b, "Poszerz wytwornicę do 8 m");
            let whole = b.plan.clone();
            let id = b.plan.first(Kind::Boiler).unwrap().id;
            remove(&mut b, id);
            assert!(slip(&b), "{}", s.0);
            undo(&mut b, &whole);
            until(&mut b, "Ustaw pompę obiegową na 180%");
            let whole = b.plan.clone();
            let id = pump(&b.plan, &b.check, Role::ColdLeg).unwrap().id;
            remove(&mut b, id);
            assert!(slip(&b) && title(&b) == "Ustaw pompę obiegową na 180%");
            undo(&mut b, &whole);
            boost(&mut b, Role::ColdLeg, 1.4);
            assert_eq!(title(&b), "Ustaw pompę obiegową na 180%");
            // Inna pompa to nie ta.
            boost(&mut b, Role::Feed, 1.8);
            assert_eq!(title(&b), "Ustaw pompę obiegową na 180%");
            b.start();
            frames(&mut b, 3);
            fix(&mut b);
            assert!(b.run.is_none());
            resize(&mut b, Kind::Boiler, 0, 120.0);
            assert_eq!(title(&b), "Poszerz wytwornicę do 8 m");
            until(&mut b, "Uruchom jeszcze raz");
            resize(&mut b, Kind::Core, 0, 90.0);
            assert_eq!(title(&b), "Poszerz rdzeń do 6 m");
            // Po naprawie nie ma sensu patrzec drugi raz na awarie, ktorej juz nie bedzie.
            resize(&mut b, Kind::Core, 0, 120.0);
            assert_eq!(title(&b), "Uruchom jeszcze raz");
            finish(&mut b, s.0);
        });
        // Patrzenie: SCRAM albo turbina odcieta recznie. Lekcja prosi o nowy start.
        for (n, (step, prank)) in [
            ("Patrz na stabilizator", (|p| p.trip(Trip::Manual)) as fn(&mut elektrownia::plant::Plant)),
            ("Patrz na maszyny", |p| p.trip(Trip::Manual)),
            ("Patrz na maszyny", |p| p.stop_turbine("Turbina odcięta ręcznie")),
        ].into_iter().enumerate() {
            t.spawn(move || {
                let mut b = app(called(BIGGER), &format!("wiekszy-patrz-{n}"), SCREENS[n]);
                until(&mut b, step);
                assert!(plant(&mut b).time < 1.0 && b.run.as_ref().unwrap().paused);
                prank(plant(&mut b));
                frames(&mut b, 3);
                fix(&mut b);
                assert!(title(&b) == step && plant(&mut b).scram.is_none() && plant(&mut b).turbine_on, "{step}");
                finish(&mut b, step);
            });
        }
        // Zadanie: za malo, za wczesnie i stabilizator powiekszony przed czasem.
        t.spawn(move || {
            let mut b = app(called(BIGGER), "wiekszy-zadanie", SCREENS[3]);
            until(&mut b, "Zrób 1600 MW");
            b.start();
            wait(&mut b, "turbina stoi", |b| !b.run.as_ref().unwrap().plant.turbine_on);
            fix(&mut b);
            assert!(b.run.is_none());
            // Sama turbina: prad jest, ale za malo.
            resize(&mut b, Kind::Turbine, 0, 320.0);
            b.start();
            plant(&mut b).run(610.0);
            frames(&mut b, 3);
            assert!(plant(&mut b).electric > 1500.0 && title(&b) == "Zrób 1600 MW");
            fix(&mut b);
            complete(&mut b);
            resize(&mut b, Kind::Pressurizer, 0, 100.0);
            b.start();
            frames(&mut b, 3);
            assert!(b.lesson.as_ref().unwrap().step().unwrap().goal.slip(&b.a).unwrap().starts_with("Stabilizator jest już większy"));
            plant(&mut b).run(610.0);
            frames(&mut b, 3);
            assert!(title(&b) == "Zrób 1600 MW" && b.lesson.as_ref().unwrap().step().unwrap().goal.slip(&b.a).unwrap().starts_with("Stabilizator jest już większy"));
            fix(&mut b);
            resize(&mut b, Kind::Pressurizer, 0, 70.0);
            // Wczesniejszy SCRAM nie zalicza zadania.
            b.start();
            plant(&mut b).run(60.0);
            plant(&mut b).trip(Trip::Manual);
            plant(&mut b).run(600.0);
            frames(&mut b, 3);
            assert_eq!(title(&b), "Zrób 1600 MW");
            fix(&mut b);
            finish(&mut b, "zadanie");
        });
        // Kto powiekszy czesci przed czasem, nie czeka na awarie, ktorej juz nie bedzie.
        for (n, early) in ["wytwornica", "obieg", "wszystko", "skraplacz"].into_iter().enumerate() {
            t.spawn(move || {
                let mut b = app(called(BIGGER), &format!("wiekszy-naraz-{early}"), SCREENS[n]);
                until(&mut b, if early == "skraplacz" { "Uruchom jeszcze raz" } else { "Uruchom większy rdzeń" });
                match early {
                    "wytwornica" => resize(&mut b, Kind::Boiler, 0, 160.0),
                    "skraplacz" => resize(&mut b, Kind::Condenser, 1, 290.0),
                    _ => { resize(&mut b, Kind::Boiler, 0, 160.0); boost(&mut b, Role::ColdLeg, 1.8) }
                }
                if early == "wszystko" { complete(&mut b) }
                b.start();
                frames(&mut b, 3);
                let next = match early { "wytwornica" => "Ustaw pompę obiegową na 180%", "obieg" => "Patrz na maszyny", _ => "Zrób 1600 MW" };
                assert_eq!(title(&b), next, "{early}");
                finish(&mut b, early);
            });
        }
        // Koniec: nowy start i powrot do projektu miedzy SCRAM a patrzeniem.
        t.spawn(move || {
            let mut b = app(called(BIGGER), "wiekszy-koniec", SCREENS[2]);
            until(&mut b, "Wyłącz wielki reaktor");
            b.start();
            frames(&mut b, 3);
            assert_eq!(title(&b), "Zrób 1600 MW");
            until(&mut b, "Patrz, ile wody zostanie");
            b.run = None;
            frames(&mut b, 3);
            assert_eq!(title(&b), "Zrób 1600 MW");
            until(&mut b, "Poszerz stabilizator do 5 m");
            let whole = b.plan.clone();
            let id = b.plan.first(Kind::Pressurizer).unwrap().id;
            remove(&mut b, id);
            assert!(slip(&b));
            undo(&mut b, &whole);
            until(&mut b, "Patrz na poziom wody");
            b.start();
            frames(&mut b, 3);
            assert_eq!(title(&b), "Wyłącz reaktor jeszcze raz");
            b.run = None;
            frames(&mut b, 3);
            resize(&mut b, Kind::Pressurizer, 0, 70.0);
            assert_eq!(title(&b), "Poszerz stabilizator do 5 m");
            finish(&mut b, "koniec");
        });
    });
}

/// Liczby z lekcji o wiekszym PWR.
#[test]
fn lekcja_o_wiekszym_pwr_mowi_prawde() {
    use elektrownia::{plan::{Fuel, Plan}, plant::{Plant, Trip}};
    let says = |step: &str, words: &str| assert!(COURSES[called(BIGGER)].steps.iter().any(|s| s.title == step && (s.text.contains(words) || s.hint.is_some_and(|h| h.1.contains(words)))), "{step}: {words}");
    let go = |p: &Plan, t: f64| -> Plant { let mut m = p.check().plant().unwrap(); while m.scram.is_none() && m.time < t { m.run(0.5) } m };
    let ready = Plan::preset(Fuel::Pwr);
    says("Poszerz rdzeń do 6 m", "960 MW");
    assert!((950.0..970.0).contains(&go(&ready, 600.0).electric));

    let mut b = app(called(BIGGER), "prawda-wiekszy", SCREENS[0]);
    until(&mut b, "Uruchom większy rdzeń");
    says("Poszerz rdzeń do 6 m", "trzy czwarte więcej");
    assert!((1.7..1.8).contains(&(b.check.spec.unwrap().rated / ready.check().spec.unwrap().rated)));
    // Zawodzi obieg reaktora, a nie turbina: z cala maszynownia jest tak samo.
    let core = b.plan.clone();
    complete(&mut b);
    let all = go(&b.plan, 600.0);
    b.plan = core.clone();
    b.check = b.plan.check();
    let first = go(&core, 600.0);
    for m in [&first, &all] { assert!(m.scram.unwrap().0 == Trip::Pressure && m.time < 10.0 && m.primary.level > 0.85 && m.primary.t > 311.0, "{} {}", m.time, m.primary.level) }

    until(&mut b, "Ustaw pompę obiegową na 180%");
    says("Ustaw pompę obiegową na 180%", "320 °C, a z mocniejszą 308 °C");
    let t = |p: &Plan| go(p, 0.0).primary.t;
    let mut strong = b.plan.clone();
    for i in strong.items.iter_mut().filter(|i| i.kind == Kind::Pump && b.check.gear(i.id).0 == Role::ColdLeg) { i.power = 1.8 }
    assert!((319.5..320.5).contains(&t(&b.plan)) && (307.5..308.5).contains(&t(&strong)), "{} {}", t(&b.plan), t(&strong));
    // Kazda wydajnosc, ktora lekcja przyjmuje, wystarcza.
    let plan = b.plan.clone();
    for v in [1.7, 1.8, 2.0] {
        b.plan = plan.clone();
        boost(&mut b, Role::ColdLeg, v);
        let m = go(&b.plan, 120.0);
        assert!(m.scram.is_none() && !m.turbine_on && m.events.iter().any(|e| e.1.starts_with("Utrata próżni")), "{v}: {:?}", m.events);
    }

    until(&mut b, "Zrób 1600 MW");
    assert!(b.plan.items.iter().filter(|i| i.kind == Kind::Boiler).all(|i| i.size[0] == 160.0));
    complete(&mut b);
    for (what, now) in [
        ("turbiny 16 m", b.plan.first(Kind::Turbine).unwrap().size[0] / 20.0 == 16.0),
        ("skraplacza 14,5 m", b.plan.first(Kind::Condenser).unwrap().size[1] / 20.0 == 14.5),
        ("45 t/s", (b.check.spec.unwrap().coolant - 45_000.0).abs() < 1.0),
        ("chłodni 15,5 m", b.plan.first(Kind::Tower).unwrap().size[0] / 20.0 == 15.5),
    ] { says("Zrób 1600 MW", what); assert!(now, "{what}") }
    assert!(b.check.room.iter().chain(b.check.ring.iter().flatten()).all(|r| (0.97..1.15).contains(r)), "{:?} {:?}", b.check.room, b.check.ring);
    let m = go(&b.plan, 3600.0);
    assert!(m.scram.is_none() && m.electric > 1650.0);

    // Po SCRAM: dno, a z wiekszym stabilizatorem zapas i zadnego wtrysku.
    let low = |b: &mut Bot| { let p = plant(b).clone(); (p.primary.level, p.primary.p) };
    until(&mut b, "Wyłącz wielki reaktor");
    until(&mut b, "Poszerz stabilizator do 5 m");
    let stop = |p: &Plan| { let mut m = go(p, 600.0); m.trip(Trip::Manual); let mut low = (1.0f64, 200.0f64); let mut help = false; for _ in 0..600 { m.run(1.0); low = (low.0.min(m.primary.level), low.1.min(m.primary.p)); help |= m.injection > 0.0 } (low, help) };
    let ((level, press), help) = stop(&b.plan);
    assert!((0.02..0.08).contains(&level) && press < 112.0 && help, "{level} {press}");
    until(&mut b, "Uruchom z większym stabilizatorem");
    says("Poszerz stabilizator do 5 m", "dwa razy więcej");
    let (now, was) = (b.plan.first(Kind::Pressurizer).unwrap().size, ready.first(Kind::Pressurizer).unwrap().size);
    assert!((1.95..2.1).contains(&((now[0] / was[0]).powi(2) * now[1] / was[1])));
    until(&mut b, "Porównaj obie próby");
    says("Porównaj obie próby", "ponad jedna czwarta");
    let (seen, _) = low(&mut b);
    let ((level, press), help) = stop(&b.plan);
    assert!((0.25..0.33).contains(&level) && (0.25..0.4).contains(&seen) && press > 125.0 && !help, "{level} {seen} {press} {help}");
}

const CODES: [&str; 6] = ["Pierwszy program", "Za miastem", "Jeżeli", "Program wzywa ekipę", "Zapamiętaj", "Noc bez operatora"];
/// Lekcje programowania, nad ktorymi ktos pracuje: LEKCJE=85,86, a bez tego wszystkie.
fn codes() -> impl Iterator<Item = &'static str> {
    let only = std::env::var("LEKCJE").ok();
    CODES.into_iter().filter(move |c| only.as_ref().is_none_or(|o| o.split(',').any(|n| n.trim() == called(c).to_string())))
}
/// Bledy, z ktorymi kazdy krok ma sobie poradzic.
const BAD: [(&str, &str); 9] = [
    ("nic", ""),
    ("przecinek", "def krok(e):\n    e.moc_zadana = 0,6"),
    ("bez wciecia", "def krok(e):\ne.moc_zadana = 0.6"),
    ("literowka", "def krok(e):\n    e.moc_zadan = 0.6"),
    ("zla liczba", "def krok(e):\n    e.moc_zadana = 0.3"),
    ("procenty", "def krok(e):\n    e.moc_zadana = 60"),
    ("megawaty", "def krok(e):\n    chce = e.zapotrzebowanie\n    print(chce)\n    e.moc_zadana = chce"),
    ("dzielenie przez zero", "def krok(e):\n    e.moc_zadana = 1 / 0"),
    ("bez konca", "def krok(e):\n    while True:\n        pass"),
];

/// Krotkie czekanie w lekcjach programowania.
#[test]
fn w_lekcjach_programowania_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in codes() { t.spawn(move || clocked(name)); });
}

/// Zly program, wylaczony program, zlapany suwak, „Od nowa” i wylaczony reaktor w kazdym kroku: lekcja zawsze idzie dalej.
#[test]
fn lekcje_programowania_wybaczaja_pomylki() {
    fn play(name: &str, k: usize) {
        let step = &COURSES[called(name)].steps[k];
        // Kazda pomylka zdarza sie na innym ekranie.
        let turn = std::cell::Cell::new(k);
        let on = |s: usize, tag: &str, spoil: &dyn Fn(&mut Bot)| {
            let what = format!("{} {name}: {}: {tag}", SCREENS[s].0, step.title);
            let mut b = app(called(name), &format!("{k}-{tag}"), SCREENS[s]);
            until(&mut b, step.title);
            spoil(&mut b);
            frames(&mut b, 30);
            // Kto przy ostatnim kroku szuka strony programu, moze po drodze skonczyc lekcje.
            if b.lesson.as_ref().unwrap().step().is_none() { println!("{what}: koniec"); return }
            clear(&b, &what);
            for _ in 0..300 {
                if b.lesson.as_ref().unwrap().at > k { break }
                act(&mut b);
                frames(&mut b, 30);
            }
            assert!(b.lesson.as_ref().unwrap().at > k, "{what}: lekcja stoi na {}, {:?}", title(&b), b.desk.text());
            assert!(plant(&mut b).melted() < 0.01, "{what}");
            let _ = std::fs::remove_dir_all(&b.folder);
        };
        let go = |tag: &str, spoil: &dyn Fn(&mut Bot)| { turn.set(turn.get() + 1); on(turn.get() % 3, tag, spoil) };
        go("od nowa", &|b| b.start());
        go("projekt", &|b| b.run = None);
        go("scram", &|b| plant(b).trip(elektrownia::plant::Trip::Manual));
        go("automat", &|b| plant(b).auto = false);
        go("strona", &|b| { let on = b.rules; b.a.automation(!on) });
        // W pierwszych krokach gracz nie zna jeszcze strony programu.
        if step.title == "Otwórz program" { return }
        go("wylaczony", &|b| power_off(b));
        on(0, "suwak", &|b| grab(b));
        // Lekcje o pamieci trwaja wiele godzin modelu, wiec kazdy krok dostaje co trzeci zly program, za kazdym razem inny.
        let long = CODES[4..].contains(&name);
        for (n, (tag, text)) in BAD.into_iter().enumerate().filter(|b| !long || (b.0 + k) % 3 == 0) { let swapped = if long { n % 3 > 0 } else { (n + k) % 3 > 0 }; go(tag, &|b| if swapped { fly(b, text) } else { replace(b, text) }) }
    }
    std::thread::scope(|t| for name in codes() { for k in 1..COURSES[called(name)].steps.len() { t.spawn(move || play(name, k)); } });
}

/// Lekcja patrzy na skutek: przechodzi kazdy sensowny program, a zly dostaje rade.
#[test]
fn lekcje_programowania_oceniaja_skutek() {
    use elektrownia::pilot::READY;
    let head = "def krok(e):\n    chce = e.zapotrzebowanie\n    print(chce)\n    brak = chce - e.moc\n    print(brak)\n    ";
    let own = |t: &str| format!("{head}{t}");
    let ask = "Zapytaj miasto";
    let (part, count, add) = ("Zamień megawaty na część", "Policz, ile brakuje", "Dodawaj po trochu");
    let (when, less, back) = ("Postaw warunek", "Zmniejsz moc", "Dopisz, co w przeciwnym razie");
    let (call, twice, other) = ("Każ programowi wezwać ekipę", "Zatrzymaj drugi wyjazd", "Dopisz drugi ślad");
    let look = |v: &str, more: &str| format!("def krok(e):\n    if e.proznia > {v}:\n        e.pompa_chlodzaca = True{more}");
    let team = |when: &str, to: &str| format!("def krok(e):\n    brak = e.zapotrzebowanie - e.moc\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc\n    if {when}:\n        e.ekipa = \"{to}\"");
    let duo = |when: &str, to: &str| format!("{}\n    elif {when} and not e.naprawione:\n        e.ekipa = \"{to}\"", team("e.proznia > 14 and not e.naprawione", "Pompa chłodząca"));
    let (tick, change, rises) = ("Zrób licznik", "Porównaj teraz z przedtem", "Wezwij ekipę, gdy rośnie");
    let (sum, third) = ("Licz wodę", "Dopisz trzeci ślad");
    let (lead, valve, pump, gauge) = ("Prowadź moc", "Znajdź nieszczelny zawór", "Znajdź słabą pompę", "Znajdź kłamiący czujnik");
    let tally = |top: &str, more: &str| format!("sekundy = 0\n{top}def krok(e):\n    global sekundy, przedtem\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc\n    sekundy += 1\n    {more}");
    let diff = |body: &str| tally("przedtem = 0\n", &format!("if sekundy % 300 == 0:\n        {body}"));
    let rise = |start: &str, when: &str, to: &str| tally(&format!("przedtem = {start}\n"), &format!("if sekundy % 300 == 0:\n        zmiana = e.proznia - przedtem\n        print(round(zmiana, 2))\n        przedtem = e.proznia\n        if {when}:\n            e.ekipa = \"{to}\""));
    let summed = |line: &str| format!("bilans = 0\n{}\n    global bilans\n    {line}\n    if sekundy % 300 == 0:\n        print(round(bilans, 1))", rise("100", "zmiana > 0.1", "Pompa chłodząca"));
    let lie = |when: &str, to: &str| format!("{}\n    if {when}:\n        e.ekipa = \"{to}\"", summed("bilans += (e.para - e.woda) / 1000"));
    let good: Vec<(usize, &str, String)> = vec![
        (0, "Uruchom zmiany", "def step(e):\n    e.target = 60 / 100".into()),
        (0, "Uruchom zmiany", "def krok(e):\n    e.moc_zadana = max(0.6, e.moc_zadana - 0.01)  # powoli".into()),
        (0, "Podnieś moc", "moc = 0.9\ndef krok(elektrownia):\n    elektrownia.moc_zadana = moc".into()),
        (1, ask, "def krok(e):\n    print('Miasto chce', e.zapotrzebowanie, 'MW')\n    e.moc_zadana = 1".into()),
        (1, ask, "def krok(e):\n    ile = round(e.zapotrzebowanie)\n    print(ile)".into()),
        (1, part, READY[0].text[0].into()),
        (1, part, READY[1].text[0].into()),
        (1, part, "def step(e):\n    if e.demand < e.full_power:\n        e.target = e.demand / e.full_power\n    else:\n        e.target = 1".into()),
        (1, count, own("e.moc_zadana = chce / e.pelna_moc")),
        (1, count, "def krok(e):\n    print('brakuje', e.zapotrzebowanie - e.moc)\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc".into()),
        (1, add, own("e.moc_zadana = e.moc_zadana + brak / e.pelna_moc / 100")),
        (1, add, own("e.moc_zadana += 0.02 * brak / e.pelna_moc")),
        (1, add, own("if brak > 0:\n        e.moc_zadana += 0.001\n    else:\n        e.moc_zadana -= 0.001")),
        (1, add, READY[1].text[0].into()),
        (1, add, READY[2].text[0].into()),
        (2, when, "def krok(e):\n    if e.proznia >= 30:\n        e.pompa_chlodzaca = True".into()),
        (2, when, "def krok(e):\n    if e.proznia > 13:\n        e.pompa_chlodzaca = True".into()),
        (2, when, "def step(e):\n    if not e.cooling_pump and e.vacuum > 15:\n        e.cooling_pump = True".into()),
        (2, less, look("20", "\n        e.moc_zadana = 0.5")),
        (2, less, "def krok(e):\n    if e.proznia > 16:\n        e.pompa_chlodzaca = True\n    if e.proznia > 25:\n        e.moc_zadana = 0.6".into()),
        // Kto od razu pomysli o powrocie, ma krok z else za soba.
        (2, less, look("28", "\n        e.moc_zadana = 0.75\n    else:\n        e.moc_zadana = 1")),
        (2, back, look("13", "\n        e.moc_zadana = 0.7\n    elif e.proznia < 12:\n        e.moc_zadana = 1")),
        (2, back, "def krok(e):\n    if e.proznia > 20:\n        e.pompa_chlodzaca = True\n        e.moc_zadana -= 0.01\n    else:\n        e.moc_zadana += 0.01".into()),
        (3, call, team("e.proznia > 20", "Pompa chłodząca")),
        (3, call, team("e.proznia > 12 and e.ekipa == '' and not e.naprawione", "Pompa chłodząca")),
        (3, twice, "def krok(e):\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc\n    if e.naprawione:\n        return\n    if e.proznia > 13:\n        e.ekipa = 'Pompa chłodząca'".into()),
        (3, other, duo("e.zapotrzebowanie - e.moc > 100", "Zawór obejścia turbiny")),
        (3, other, duo("e.moc < 0.95 * e.zapotrzebowanie", "Zawór obejścia turbiny")),
        (4, tick, "ile = 0\ndef krok(e):\n    global ile\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc\n    ile = ile + 1\n    print('Sekunda', ile)".into()),
        (4, change, diff("print('zmiana:', e.proznia - przedtem, 'kPa')\n        przedtem = e.proznia")),
        (4, change, diff("print(round(e.proznia - przedtem, 2))\n        przedtem = e.proznia").replace("300", "60")),
        // Kto od razu wzywa ekipe, ma nastepny krok za soba.
        (4, change, rise("100", "zmiana > 0.2", "Pompa chłodząca")),
        (4, rises, rise("0", "zmiana > 0.05 and zmiana < 3", "Pompa chłodząca")),
        (4, rises, rise("0", "sekundy > 300 and zmiana > 0.4 and not e.naprawione", "Pompa chłodząca")),
        (4, sum, summed("bilans = bilans + e.para / 1000 - e.woda / 1000")),
        (4, third, lie("bilans > 25 and not e.naprawione", "Czujnik poziomu wody")),
        (4, third, lie("bilans > 8", "Czujnik poziomu wody").replace("    if bilans > 8", "    if e.naprawione:\n        bilans = 0\n    if bilans > 8")),
        // Sama roznica tez wystarcza, bo jest zawsze taka sama.
        (4, third, lie("e.para - e.woda > 5 and not e.naprawione", "Czujnik poziomu wody")),
        (5, lead, READY[1].text[0].into()),
        (5, valve, team("e.moc < 0.85 * e.zapotrzebowanie and not e.naprawione", "Zawór obejścia turbiny")),
        (5, pump, duo("brak > 150", "Zawór obejścia turbiny")),
        (5, pump, format!("{}\n    if e.proznia > 16 and not e.naprawione:\n        e.ekipa = \"Pompa chłodząca\"", team("brak > 60 and e.proznia < 11 and not e.naprawione", "Zawór obejścia turbiny"))),
        (5, gauge, format!("{}\n    if not e.naprawione:\n        e.ekipa = winny", READY[2].text[0].trim_end())),
        (5, gauge, elektrownia::pilot::MODEL.into()),
    ];
    let bad: Vec<(usize, &str, String, &str)> = vec![
        (0, "Uruchom zmiany", "def krok(e):\n    e.moc_zadana = 0.3".into(), "Program działa, ale"),
        (0, "Uruchom zmiany", "def krok(e):\n    e.moc_zadana = 60".into(), "Program działa, ale"),
        (1, ask, "def krok(e):\n    print('chce')".into(), "nie wypisuje, ile chce"),
        (1, part, "def krok(e):\n    e.moc_zadana = e.zapotrzebowanie".into(), "Wyszło więcej"),
        (1, part, "def krok(e):\n    e.moc_zadana = e.pelna_moc / e.zapotrzebowanie".into(), "Wyszło więcej"),
        (1, part, "def krok(e):\n    e.moc_zadana = 0.5".into(), "Podziel chce przez"),
        (1, count, "def krok(e):\n    brak = e.moc - e.zapotrzebowanie\n    print(brak)\n    e.moc_zadana = 0.55".into(), "To chce - e.moc"),
        (1, add, own("e.moc_zadana -= 0.01 * brak / e.pelna_moc"), "moc ucieka"),
        (1, add, own("e.moc_zadana += 0.01 * brak"), "Moc skacze"),
        (1, add, own("e.moc_zadana += 0.5 * brak / e.pelna_moc"), "Moc skacze"),
        (1, add, own("e.moc_zadana = chce / e.pelna_moc"), "jeszcze nie dodaje go"),
        (1, add, own("e.moc_zadana = chce / e.pelna_moc + 0.8 * brak / e.pelna_moc"), "dalej brakuje"),
        (2, when, look("34", ""), "za późno"),
        (2, when, look("40", ""), "nie włączył"),
        (2, when, look("5", ""), "jeszcze dobre"),
        (2, when, look("12", ""), "większą niż 12"),
        (2, less, look("20", "\n        e.moc_zadana = 0.8"), "za duża"),
        (2, when, "def krok(e):\n    e.pompa_chlodzaca = True".into(), "jeszcze dobre"),
        (2, less, look("20", "\n    e.moc_zadana = 0.7"), "zawsze"),
        (2, less, look("20", "\n        e.moc_zadana = 0.95"), "za duża"),
        (2, less, look("20", "\n        e.moc_zadana = 0"), "za mało mocy"),
        (2, less, "def krok(e):\n    if e.proznia > 20:\n        e.moc_zadana = 0.7".into(), "nie włączył"),
        (2, back, look("20", "\n        e.moc_zadana = 0.7\n    else:\n        e.moc_zadana = 0.7"), "zawsze"),
        (2, back, look("20", "\n        e.moc_zadana = 0.7\n        if e.proznia < 12:\n            e.moc_zadana = 1"), "nie podnosi"),
        (3, call, team("e.proznia > 5", "Pompa chłodząca"), "zdrowej"),
        (3, call, team("e.proznia > 60", "Pompa chłodząca"), "nie wzywa"),
        (3, call, team("e.proznia > 21 - 0.5", "Pompa chłodząca"), "bliżej 12"),
        (3, call, team("e.proznia > 14", "Pompa zasilająca"), "złe miejsce"),
        (3, twice, team("e.proznia > 14 and e.ekipa == ''", "Pompa chłodząca"), "jeszcze raz"),
        (3, call, "def krok(e):\n    e.moc_zadana = 0.3\n    if e.proznia > 14:\n        e.ekipa = 'Pompa chłodząca'".into(), "za miastem"),
        (3, other, duo("brak > 5", "Zawór obejścia turbiny"), "zdrowej"),
        (3, other, duo("brak > 900", "Zawór obejścia turbiny"), "Brakuje ponad 100"),
        (3, other, duo("brak > 60", "Zawór bezpieczeństwa"), "omija turbinę"),
        (3, other, duo("brak > 60", "Zawór obejścia turbiny").replace("elif brak > 60 and not e.naprawione", "elif brak > 60"), "przy elif"),
        (4, tick, "def krok(e):\n    sekundy = 0\n    e.moc_zadana = 0.6\n    sekundy += 1\n    print(sekundy)".into(), "stoi w miejscu"),
        (4, tick, "def krok(e):\n    e.moc_zadana = 0.6\n    print(e.czas)".into(), "nie jest liczba sekund"),
        (4, tick, tally("przedtem = 0\n", ""), "nic nie wypisuje"),
        (4, change, diff("zmiana = przedtem - e.proznia\n        print(round(zmiana, 2))\n        przedtem = e.proznia"), "na minusie"),
        (4, change, diff("przedtem = e.proznia\n        zmiana = e.proznia - przedtem\n        print(round(zmiana, 2))"), "zawsze 0"),
        (4, change, diff("zmiana = e.proznia - przedtem\n        print(round(zmiana, 2))"), "ma wynosić 0"),
        (4, change, diff("print(round(e.proznia, 2))\n        przedtem = e.proznia"), "ma wynosić 0"),
        (4, change, diff("zmiana = e.proznia - przedtem\n        przedtem = e.proznia"), "nie wypisuje zmiany"),
        (4, change, format!("{}\n    print(sekundy)", diff("print(round(e.proznia - przedtem, 2))\n        przedtem = e.proznia")), "ciągle coś wypisuje"),
        (4, rises, rise("0", "zmiana > 0.1", "Pompa chłodząca"), "przedtem = 100"),
        (4, rises, rise("100", "zmiana > -1", "Pompa chłodząca"), "zdrowej pompy"),
        (4, rises, rise("100", "e.proznia > 8", "Pompa chłodząca"), "W dzień zdrowy"),
        (4, rises, rise("100", "e.proznia > 14", "Pompa chłodząca"), "po długim czasie"),
        (4, rises, rise("100", "zmiana > 20", "Pompa chłodząca"), "nie wzywa ekipy"),
        (4, rises, rise("100", "zmiana > 0.1", "Zawór obejścia turbiny"), "gdzie indziej"),
        (4, rises, rise("100", "zmiana > 0.1", "Pompa chłodząca").replace("e.zapotrzebowanie / e.pelna_moc", "0.9"), "za miastem"),
        (4, sum, summed("bilans += (e.woda - e.para) / 1000"), "na minusie"),
        (4, sum, summed("bilans += e.para - e.woda"), "kilogramy"),
        (4, sum, summed("bilans = (e.para - e.woda) / 1000"), "nie sumuje"),
        (4, sum, summed("bilans += 2 * (e.para - e.woda) / 1000"), "dwa razy"),
        (4, sum, rise("100", "zmiana > 0.1", "Pompa chłodząca").replace("print(round(zmiana, 2))", "pass"), "nie wypisuje bilansu"),
        (4, third, lie("bilans > 0.5 and not e.naprawione", "Czujnik poziomu wody"), "zdrowego czujnika"),
        (4, third, lie("bilans > 100 and not e.naprawione", "Czujnik poziomu wody"), "ponad 40 ton"),
        (4, third, lie("bilans > 10 and not e.naprawione", "Pompa zasilająca"), "gdzie indziej"),
        (4, third, lie("bilans > 10", "Czujnik poziomu wody"), "pamięta starą wodę"),
        (5, lead, "def krok(e):\n    e.moc_zadana = e.zapotrzebowanie".into(), "Moc nie trafia"),
        (5, valve, team("brak > 5 and not e.naprawione", "Zawór obejścia turbiny"), "do zaworu. Trochę prądu"),
        (5, valve, team("brak > 900 and not e.naprawione", "Zawór obejścia turbiny"), "ponad 200 MW"),
        (5, valve, team("brak > 80", "Zawór obejścia turbiny"), "jeszcze raz"),
        (5, valve, team("brak > 80 and not e.naprawione", "Zawór bezpieczeństwa"), "gdzie indziej"),
        (5, valve, format!("{}\n    if e.zapotrzebowanie - e.moc > 80 and not e.naprawione:\n        e.ekipa = \"Zawór obejścia turbiny\"", READY[1].text[0].trim_end()), "śladu nie widać"),
        (5, pump, format!("{}\n    if e.proznia > 14 and not e.naprawione:\n        e.ekipa = \"Pompa chłodząca\"", team("brak > 30 and not e.naprawione", "Zawór obejścia turbiny")), "też zabiera trochę prądu"),
        (5, pump, duo("brak > 80", "Zawór obejścia turbiny").replace("e.proznia > 14", "e.proznia > 11"), "Nad ranem"),
        (5, pump, duo("brak > 200", "Zawór obejścia turbiny").replace("e.proznia > 14", "e.proznia > 33"), "za późno"),
        (5, gauge, duo("brak > 80", "Zawór obejścia turbiny"), "Przez dwie godziny"),
        (5, gauge, format!("bilans = 0\n{}\n    global bilans\n    bilans += (e.para - e.woda) / 1000\n    if bilans > 10:\n        e.ekipa = \"Czujnik poziomu wody\"", duo("brak > 80", "Zawór obejścia turbiny")), "pamięta starą wodę"),
        // Zgadywanie po zegarze.
        (5, gauge, "ile = 0\ndef krok(e):\n    global ile\n    ile += 1\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc\n    if ile > 6000 and not e.naprawione:\n        e.ekipa = \"Czujnik poziomu wody\"".into(), "do czujnika"),
    ];
    let mine = |n: usize| codes().any(|c| c == CODES[n]);
    std::thread::scope(|t| {
        for (n, step, text) in good.iter().filter(|g| mine(g.0)) { t.spawn(move || {
            let mut b = typ(CODES[*n], &format!("dobry-{step}-{}", text.len()), 0);
            until(&mut b, step);
            let k = b.lesson.as_ref().unwrap().at;
            fly(&mut b, text);
            assert!(b.lesson.as_ref().unwrap().at > k, "{step}: nie przeszedl {text}\n{:?} {:?}", b.lesson.as_ref().unwrap().dry[1].gives, b.lesson.as_ref().unwrap().step().unwrap().goal.slip(&b.a));
            finish(&mut b, text);
        }); }
        for (n, step, text, advice) in bad.iter().filter(|g| mine(g.0)) { t.spawn(move || {
            let mut b = typ(CODES[*n], &format!("zly-{step}-{}", text.len()), 0);
            until(&mut b, step);
            // Przed uruchomieniem nie ma jeszcze czego wytykac.
            replace(&mut b, text);
            assert!(!slip(&b), "{step}: rada przed uruchomieniem {text}");
            b.a.fly();
            frames(&mut b, 3);
            assert_eq!(title(&b), *step, "{text}");
            let said = b.lesson.as_ref().unwrap().step().unwrap().goal.slip(&b.a).unwrap_or("");
            assert!(said.contains(advice), "{step}: {said:?} na {text}");
            finish(&mut b, text);
        }); }
        // Po angielsku program z lekcji i to, co pisze gracz, tez sa po angielsku.
        for name in codes() { for s in [0, 1] { t.spawn(move || {
            set_english(true);
            let mut b = typ(name, &format!("en-{s}"), s);
            assert!(b.desk.text().contains("def step(e):") || b.lesson.as_ref().unwrap().at == 0);
            finish(&mut b, name);
            assert!(b.plan.program.as_ref().unwrap().text.contains("def step(e):"), "{:?}", b.plan.program);
        }); } }
    });
}

/// Program z lekcji nie rusza projektu gracza, a w innych lekcjach strony programu dalej nie ma.
#[test]
fn lekcja_programowania_nie_psuje_programu_gracza() {
    let mut b = typ(CODES[0], "projekt", 0);
    let mine = "def krok(e):\n    e.moc_zadana = 0.77\n";
    b.open(elektrownia::plan::Plan::preset(elektrownia::plan::Fuel::Bwr));
    frames(&mut b, 3);
    b.a.coding();
    frames(&mut b, 3);
    fly(&mut b, mine);
    b.save();
    let file = b.folder.join(format!("{}.json", b.plan.name.replace(|c: char| !c.is_alphanumeric() && c != '-', "_")));
    let was = std::fs::read_to_string(&file).unwrap();
    assert!(was.contains("0.77"));
    for name in CODES {
        b.learn(called(name));
        frames(&mut b, 3);
        assert!(b.desk.text().trim() == "def krok(e):\n    e.moc_zadana = 1" || b.run.is_none());
        until(&mut b, COURSES[called(name)].steps[4].title);
        b.save();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), was, "{name}");
    }
    for n in (0..COURSES.len()).filter(|n| !CODES.contains(&COURSES[*n].name)) {
        b.learn(n);
        b.a.coding();
        frames(&mut b, 2);
        assert!(b.sheet().is_none() && b.plan.program.is_none() && !b.program, "{}", COURSES[n].name);
    }
    std::fs::remove_dir_all(&b.folder).unwrap();
}

/// Liczby z lekcji „Jeżeli” i „Program wzywa ekipę” zgadzaja sie z modelem, a prog gracza dziala w calym zakresie, ktory lekcja przyjmuje.
#[test]
fn jezeli_i_ekipa_mowia_prawde() {
    use elektrownia::pilot::{board, Program};
    use elektrownia::plan::{Fuel, Plan};
    use elektrownia::plant::{Circle, Plant};
    use elektrownia::shift::{Place as Spot, CHECK};
    let ready = |code: &str| { let p = Plan::preset(Fuel::Bwr); let mut p = elektrownia::run::Run::new(&p.check(), &p).unwrap().plant; if !code.is_empty() { board(&mut p, Some(&Program { on: true, text: code.into(), own: None })) } p };
    let kpa = |p: &Plant| 100.0 * p.back();
    let says = |n: usize, title: &str, words: &str| {
        let c = &COURSES[called(CODES[n])];
        let text = if title == "koniec" { c.end } else { c.steps.iter().find(|s| s.title == title).unwrap_or_else(|| panic!("nie ma kroku {title}")).text };
        assert!(text.contains(words), "{title}: nie ma {words}");
    };
    std::thread::scope(|t| {
        t.spawn(|| {
            // Bez programu: 12 kPa, pol minuty i turbina odcieta przy 34.
            let mut p = ready("");
            p.run(30.0);
            assert!((11.5..12.4).contains(&kpa(&p)), "{}", kpa(&p));
            p.order(Circle::Cool, false);
            let from = p.time;
            while p.turbine_on { p.run(0.1) }
            println!("bez pompy turbina staje po {:.0} s przy {:.1} kPa", p.time - from, kpa(&p));
            says(2, "Zapamiętaj dwie liczby", "ok. 12 kPa. Przy ok. 34 automat odciął turbinę");
            says(2, "Zapamiętaj dwie liczby", "pół minuty");
            assert!((27.0..36.0).contains(&(p.time - from)) && (33.0..35.5).contains(&kpa(&p)));
        });
        t.spawn(|| {
            // Zuzyta pompa przy pelnej mocy.
            let mut p = ready("");
            p.run(30.0);
            p.worn = 0.6;
            let from = p.time;
            while p.turbine_on { p.run(0.1) }
            println!("ze zuzyta pompa turbina staje po {:.0} s", p.time - from);
            says(2, "Patrz, czy turbina wytrzyma", "niecałych trzech minutach");
            says(2, "Zobacz gorszą awarię", "mniej niż połowę");
            assert!((145.0..180.0).contains(&(p.time - from)) && p.cooling < 0.5);
        });
        // Kazdy prog i kazda moc, ktore lekcja przyjmuje, ratuja turbine: stojaca pompa, pol godziny ze zuzyta i powrot po naprawie.
        for th in [12.5, 13.0, 20.0, 30.0] { for cut in [0.3, 0.7, 0.75] { t.spawn(move || {
            let what = format!("prog {th}, moc {cut}");
            let mut p = ready(&format!("def krok(e):\n    if e.proznia > {th}:\n        e.pompa_chlodzaca = True\n        e.moc_zadana = {cut}\n    else:\n        e.moc_zadana = 1"));
            p.order(Circle::Cool, false);
            p.run(240.0);
            assert!(p.cooling_set > 0.0 && p.turbine_on && kpa(&p) < 13.0, "{what}: po stojacej pompie {} kPa", kpa(&p));
            p.worn = 0.6;
            p.run(1800.0);
            assert!(p.turbine_on && p.scram.is_none(), "{what}: ze zuzyta pompa {} kPa", kpa(&p));
            p.worn = 0.0;
            p.run(600.0);
            assert!(p.electric > 0.95 * p.full && p.scram.is_none(), "{what}: po naprawie {} MW", p.electric);
        }); } }
        t.spawn(|| {
            let mut b = app(called(CODES[2]), "jezeli-prawda", SCREENS[0]);
            until(&mut b, "Zmniejsz moc");
            says(2, "Zmniejsz moc", "Czas stoi");
            assert!(b.run.as_ref().unwrap().paused);
            until(&mut b, "Dopisz, co w przeciwnym razie");
            says(2, "Dopisz, co w przeciwnym razie", "stoi na 70%");
            let p = plant(&mut b);
            assert!((0.67..0.73).contains(&(p.power() / p.spec.rated)) && kpa(p) < 12.5, "{} {}", p.power(), kpa(p));
        });
        t.spawn(|| {
            let mut b = app(called(CODES[3]), "ekipa-prawda", SCREENS[0]);
            // Zdrowy skraplacz przy 80%.
            let mut p = ready("");
            p.target = 0.8;
            p.run(900.0);
            says(3, "Znajdź ślad", "80% prądu. Zdrowy skraplacz ma przy tej mocy ok. 9 kPa");
            assert!((8.5..9.5).contains(&kpa(&p)), "{}", kpa(&p));
            until(&mut b, "Każ programowi wezwać ekipę");
            says(3, "Każ programowi wezwać ekipę", "teraz ma już 15");
            assert!((15.0..16.0).contains(&kpa(plant(&mut b))) && plant(&mut b).cooling_set > 0.0);
            says(3, "Poczekaj na ekipę", "20 minut");
            assert_eq!(CHECK, 1200.0);
            // Program z tego kroku naprawde wysyla ekipe drugi raz.
            until(&mut b, "Zatrzymaj drugi wyjazd");
            says(3, "Zatrzymaj drugi wyjazd", "od razu wysyła ekipę drugi raz");
            frames(&mut b, 120);
            let d = b.run.as_ref().unwrap().shift.as_ref().unwrap();
            assert!(d.fixed.is_some() && d.team.is_some_and(|t| t.0 == Spot::Cooling), "{:?}", d.team);
            until(&mut b, "Dopisz drugi ślad");
            says(3, "Znajdź drugi ślad", "w skraplaczu jest dobre");
            let p = plant(&mut b);
            assert!(kpa(p) < 11.0 && p.wanted.unwrap() - p.electric > 100.0, "{} {}", kpa(p), p.electric);
            until(&mut b, "Porównaj oba ślady");
            // Drugiego wyjazdu juz nie ma, takze pozniej.
            b.a.run.as_mut().unwrap().speed = 60.0;
            frames(&mut b, 1800);
            let r = b.run.as_ref().unwrap();
            let d = r.shift.as_ref().unwrap();
            assert!(d.fixed.is_some() && d.team.is_none() && d.wrong == 0 && r.plant.scram.is_none(), "{:?} {}", d.team, d.wrong);
        });
    });
}

/// Program na prawdziwej elektrowni od 23:00: ile razy ekipa pojechala na prozno, przy jakim cisnieniu [kPa] pojechala pierwszy raz, czy usterka jest naprawiona i czy turbina pracuje.
fn night(text: &str, load: &[f64], fault: Option<(elektrownia::shift::Place, f64)>, hours: f64) -> (usize, Option<f64>, bool, bool) {
    use elektrownia::pilot::{board, Program};
    use elektrownia::shift::{Place, Shift};
    let plan = elektrownia::plan::Plan::preset(elektrownia::plan::Fuel::Bwr);
    let mut p = elektrownia::run::Run::new(&plan.check(), &plan).unwrap().plant;
    p.time = 5.0 * 3600.0;
    let mut d = Shift::drill(p.electric, Place::Cooling);
    let (what, from) = fault.unwrap_or((Place::Gauge, f64::INFINITY));
    (d.load, d.fault, d.from) = (load.to_vec(), what, from * 3600.0);
    board(&mut p, Some(&Program { on: true, text: text.into(), own: None }));
    let mut went = None;
    while p.time < (5.0 + hours) * 3600.0 {
        p.step();
        d.step(&mut p, 0.01);
        if went.is_none() && d.team.is_some() { went = Some(100.0 * p.back()) }
    }
    (d.wrong, went, d.fixed.is_some(), p.turbine_on && p.scram.is_none())
}

/// Proba na sucho nie obiecuje za duzo: program, ktory przeszedl, radzi sobie takze w prawdziwej elektrowni, ze zdrowa i z kazda usterka.
#[test]
fn programy_z_pamiecia_prowadza_prawdziwa_noc() {
    use elektrownia::pilot::MODEL;
    use elektrownia::shift::Place as Spot;
    let ready = { let p = elektrownia::plan::Plan::preset(elektrownia::plan::Fuel::Bwr); elektrownia::run::Run::new(&p.check(), &p).unwrap().plant };
    let last = |n: usize| COURSES[called(CODES[n])].steps.iter().rev().find_map(|s| match s.goal { Goal::Fly(_, f) => Some(f), _ => None }).unwrap();
    let dawn: Vec<f64> = (0..25).map(|h| match h { 6 | 10 => 0.7, 7..=9 => 0.6, _ => 0.9 }).collect();
    let all = |kpa: &str, mw: &str, tons: &str| format!("bilans = 0\ndef krok(e):\n    global bilans\n    bilans += (e.para - e.woda) / 1000\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc\n    if e.naprawione:\n        return\n    if e.proznia > {kpa}:\n        e.ekipa = \"Pompa chłodząca\"\n    elif e.zapotrzebowanie - e.moc > {mw}:\n        e.ekipa = \"Zawór obejścia turbiny\"\n    elif {tons}:\n        e.ekipa = \"Czujnik poziomu wody\"");
    let sums = COURSES[called(CODES[4])].steps.iter().rev().find_map(|s| s.code).unwrap()[0];
    let rise = |v: &str| format!("{}\n    if bilans > 10 and not e.naprawione:\n        e.ekipa = \"Czujnik poziomu wody\"", sums.replace("zmiana > 0.1", &format!("zmiana > {v}")));
    // Numer lekcji, program i czy ma przejsc.
    let list: Vec<(usize, String, bool)> = vec![
        (5, all("14", "80", "bilans > 10"), true),
        (5, all("12.5", "60", "bilans > 5"), true),
        (5, all("20", "200", "bilans > 25"), true),
        (5, all("14", "80", "e.para - e.woda > 5"), true),
        (5, MODEL.into(), true),
        (5, all("26", "80", "bilans > 10"), false),
        (5, all("11", "80", "bilans > 10"), false),
        (5, all("14", "40", "bilans > 10"), false),
        (4, rise("0.05"), true),
        (4, rise("0.1"), true),
        (4, rise("0.4"), true),
        (4, rise("0.1").replace("przedtem = 100", "przedtem = 0"), false),
    ];
    std::thread::scope(|t| for (n, text, good) in &list {
        let (ready, dawn) = (&ready, &dawn);
        t.spawn(move || {
            assert_eq!(last(*n)(&elektrownia::lesson::Dry::new(text, ready)), *good, "na sucho: {text}");
            let flat = [0.6; 25];
            let (load, faults): (&[f64], Vec<_>) = if *n == 5 { (dawn, vec![None, Some((Spot::Cooling, 5.5)), Some((Spot::Bypass, 5.5)), Some((Spot::Gauge, 6.0))]) } else { (&flat, vec![None, Some((Spot::Cooling, 3.7)), Some((Spot::Gauge, 5.0))]) };
            let bad: Vec<String> = faults.into_iter().filter_map(|f| {
                let (wrong, at, fixed, runs) = night(text, load, f, if *n == 5 { 6.2 } else { 3.0 });
                // Lekcja o pamieci obiecuje, ze program zauwazy pompe wczesniej niz prog 14.
                let late = *n == 4 && f.is_some_and(|f| f.0 == Spot::Cooling) && at.is_none_or(|v| v > 12.5);
                (wrong > 0 || fixed != f.is_some() || !runs || late).then(|| format!("{f:?}: na prozno {wrong}, {at:?} kPa, naprawione {fixed}, pracuje {runs}"))
            }).collect();
            println!("{} {good}: {bad:?}", CODES[*n]);
            assert_eq!(bad.is_empty(), *good, "{bad:?}\n{text}");
        });
    });
}

/// Liczby z lekcji „Zapamiętaj” i „Noc bez operatora” zgadzaja sie z modelem.
#[test]
fn lekcje_o_pamieci_mowia_prawde() {
    use elektrownia::shift::{Place as Spot, Shift, CHECK};
    let kpa = |b: &mut Bot| 100.0 * plant(b).back();
    let duty = |b: &Bot| b.run.as_ref().unwrap().shift.clone().unwrap();
    let print = |b: &Bot| b.run.as_ref().unwrap().plant.pilot.as_ref().unwrap().lines().iter().filter_map(|l| l.parse::<f64>().ok()).collect::<Vec<_>>();
    let says = |n: usize, title: &str, words: &str| {
        let c = &COURSES[called(CODES[n])];
        let text = if title == "koniec" { c.end } else { c.steps.iter().find(|s| s.title == title).unwrap_or_else(|| panic!("nie ma kroku {title}")).text };
        assert!(text.contains(words), "{title}: nie ma {words}");
    };
    std::thread::scope(|t| {
        t.spawn(|| {
            // Prog 14 przy 60% mocy odzywa sie ponad dwie godziny po tym, jak pompa zaczela slabnac.
            says(4, "Zobacz, czego program nie wie", "Próg 14 milczałby ponad dwie godziny");
            let call = |after: f64| night("def krok(e):\n    e.moc_zadana = 0.6\n    if e.proznia > 14:\n        e.ekipa = \"Pompa chłodząca\"", &[0.6; 25], Some((Spot::Cooling, 5.0)), after).1;
            assert!(call(2.05).is_none() && call(2.6).is_some());
        });
        t.spawn(|| {
            // Bez linii global gra sama mowi, co dopisac, i lekcja da sie dokonczyc.
            let mut b = app(called(CODES[4]), "pamiec-global", SCREENS[0]);
            until(&mut b, "Zrób licznik");
            fly(&mut b, "sekundy = 0\ndef krok(e):\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc\n    sekundy += 1\n    print(sekundy)");
            frames(&mut b, 120);
            let hint = plant(&mut b).pilot.as_ref().unwrap().fault.as_ref().expect("program bez global dziala").text();
            assert!(hint[1].contains("global sekundy"), "{hint:?}");
            assert_eq!(title(&b), "Zrób licznik");
            until(&mut b, "Zobacz, że program pamięta");
        });
        t.spawn(|| {
            let mut b = app(called(CODES[4]), "pamiec-prawda", SCREENS[0]);
            until(&mut b, "Patrz na skraplacz");
            says(4, "Uruchom elektrownię", "Jest 23:00. Miasto śpi i całą noc chce 60% prądu");
            assert_eq!(Shift::clock(plant(&mut b).time), "23:00");
            let d = duty(&b);
            assert!((0..6).all(|h| (d.demand((5.0 + h as f64) * 3600.0) / d.full - 0.6).abs() < 0.001));
            says(4, "Patrz na skraplacz", "ok. 6 kPa");
            let mut p = plant(&mut b).clone();
            (p.pilot, p.target, p.worn) = (None, 0.6, 0.0);
            p.run(1800.0);
            assert!((5.5..6.6).contains(&(100.0 * p.back())), "{}", p.back());
            until(&mut b, "Zobacz, czego program nie wie");
            assert!(kpa(&mut b) > 9.5);
            until(&mut b, "Wezwij ekipę, gdy rośnie");
            says(4, "Patrz na zmiany", "Pierwsza liczba kłamie");
            let v = print(&b);
            assert!(v.len() >= 2 && v[0] > 9.0 && (0.05..1.0).contains(&v[1]), "{v:?}");
            until(&mut b, "Zobacz minus");
            says(4, "Zobacz minus", "zmiana jest ujemna");
            let (v, d) = (print(&b), duty(&b));
            assert!(*v.last().unwrap() < 0.0 && d.wrong == 0 && d.fixed.is_some(), "{v:?}");
            assert!(!b.plan.program.as_ref().unwrap().text.contains("naprawione"));
            let (mut p, mut d) = (plant(&mut b).clone(), d);
            for _ in 0..360_000 { p.step(); d.step(&mut p, 0.01) }
            assert!(d.wrong == 0 && d.team.is_none(), "ekipa pojechala drugi raz");
            until(&mut b, "Szukaj śladu");
            let was = plant(&mut b).clone();
            until(&mut b, "Zobacz, kto kłamie");
            says(4, "Zobacz, kto kłamie", "Wskaźniki są w porządku, a wody w reaktorze ubywa");
            let p = plant(&mut b).clone();
            assert!((p.gauge() - was.gauge()).abs() < 0.1 && p.level() < p.gauge() - 0.2, "{} {}", p.gauge(), p.level());
            assert!(100.0 * p.back() < 8.0 && p.wanted.unwrap() - p.electric < 20.0, "{} {}", p.back(), p.electric);
            says(4, "Licz wodę", "ok. 8 kilogramów z ponad tysiąca");
            assert!((7.0..9.0).contains(&(p.steam - p.feed)) && p.steam > 1000.0, "{} {}", p.steam, p.feed);
            until(&mut b, "Dopisz trzeci ślad");
            says(4, "Patrz, jak suma rośnie", "Co 5 minut ubywa ponad 2 tony");
            // Zmiana i bilans wychodza na przemian, wiec bilans to co druga liczba.
            let v: Vec<f64> = print(&b).into_iter().skip(1).step_by(2).collect();
            assert!(v.len() > 1 && v.windows(2).all(|w| (2.0..3.0).contains(&(w[1] - w[0]))), "{v:?}");
            says(4, "Dopisz trzeci ślad", "o kilka ton");
            until(&mut b, "Poczekaj na ekipę");
            let low = plant(&mut b).level();
            until(&mut b, "Porównaj dwie pamięci");
            says(4, "Poczekaj na ekipę", "20 minut");
            assert_eq!(CHECK, 1200.0);
            b.a.run.as_mut().unwrap().speed = 60.0;
            frames(&mut b, 900);
            let (p, d) = (plant(&mut b).clone(), duty(&b));
            assert!(p.level() > low + 0.1 && (p.level() - p.gauge()).abs() < 0.01 && p.scram.is_none() && d.wrong == 0, "{} {}", p.level(), low);
        });
        t.spawn(|| {
            let mut b = app(called(CODES[5]), "noc-prawda", SCREENS[0]);
            until(&mut b, "Przeczytaj zadanie");
            says(5, "Uruchom elektrownię", "Jest 23:00. Operator kończy pracę, a następny przyjdzie o 5:00");
            says(5, "Przeczytaj zadanie", "Miasto zaraz zaśnie, a przed 5:00 zacznie się budzić");
            assert_eq!(Shift::clock(plant(&mut b).time), "23:00");
            let d = duty(&b);
            let want = |h: f64| d.demand((5.0 + h) * 3600.0) / d.full;
            assert!(want(0.0) > 0.85 && want(3.0) < 0.61 && want(5.5) > 0.7 && want(6.0) > 0.85);
            until(&mut b, "Znajdź nieszczelny zawór");
            says(5, "Zobacz, jak noc idzie źle", "Poczekaj do 3:00");
            let d = duty(&b);
            assert!(Shift::clock(plant(&mut b).time).starts_with("03:0") && d.fault == Spot::Bypass && d.fixed.is_none() && d.wrong == 0);
            let p = plant(&mut b);
            // Slad jest taki, jak w lekcji o ekipie: brakuje pradu, a cisnienie jest dobre.
            assert!(p.wanted.unwrap() - p.electric > 200.0 && p.back() < 0.12 && p.scram.is_none());
            until(&mut b, "Sprawdź, jak minęła noc");
            says(5, "Sprawdź, jak minęła noc", "O północy zaczął kłamać czujnik wody");
            let d = duty(&b);
            assert!(d.fault == Spot::Gauge && Shift::clock(d.from) == "00:00" && d.fixed.is_some() && d.wrong == 0);
            assert!(plant(&mut b).time >= 11.0 * 3600.0 && plant(&mut b).scram.is_none());
        });
        t.spawn(|| {
            // Dalej ten sam program na probe: w ostatniej dobie jedna wyprawa na prozno.
            use elektrownia::contest::{factory, Contest, Who};
            says(5, "koniec", "Program sobie poradzi, ale raz wyśle ekipę na próżno");
            let mut b = app(called(CODES[5]), "noc-doba", SCREENS[0]);
            until(&mut b, "Zacznij noc od nowa");
            let text = b.desk.text().to_string();
            let plan = elektrownia::plan::Plan::preset(elektrownia::plan::Fuel::Bwr);
            let mut c = Contest::new(&plan.check(), None, &text, factory(&plan)).unwrap();
            while !c.over() { c.attempt(1000) }
            for day in 0..c.days.len() {
                let r = c.race(Who::Mine, day).unwrap();
                println!("doba {day}: {} pkt, na prozno {}", r.shift.score(), r.shift.wrong);
                assert!(r.shift.left() == 0 && r.fault().is_none() && r.shift.wrong == (day + 1 == c.days.len()) as usize && r.shift.score() >= elektrownia::order::PASS);
            }
        });
    });
}

/// Gracz sam rusza pompa, wysyla ekipe gdzie indziej albo wylacza turbine: kazda taka lekcja da sie dokonczyc.
#[test]
fn jezeli_i_ekipa_wybaczaja_pomylki() {
    use elektrownia::plant::{Circle, Trip};
    use elektrownia::shift::Place as Spot;
    type Prank = fn(&mut Bot);
    let pump: Prank = |b| { let p = plant(b); let on = p.cooling_set > 0.0; p.order(Circle::Cool, !on) };
    let turbine: Prank = |b| plant(b).stop_turbine("Turbina odcięta ręcznie");
    let stop: Prank = |b| plant(b).trip(Trip::Manual);
    let anew: Prank = |b| b.start();
    let fast: Prank = |b| { let r = b.a.run.as_mut().unwrap(); (r.speed, r.paused) = (600.0, false); frames(b, 600) };
    fn send(b: &mut Bot, to: Spot) { let now = plant(b).time; b.a.run.as_mut().unwrap().shift.as_mut().unwrap().send(to, now) }
    let list: Vec<(usize, &str, Prank)> = vec![
        (2, "Zatrzymaj pompę chłodzącą", stop),
        (2, "Patrz, co się stanie", pump),
        (2, "Patrz, co się stanie", stop),
        (2, "Postaw warunek", pump),
        (2, "Postaw warunek", turbine),
        (2, "Znowu zatrzymaj pompę", turbine),
        (2, "Patrz, co zrobi program", pump),
        (2, "Patrz, co zrobi program", anew),
        (2, "Zobacz gorszą awarię", pump),
        (2, "Zmniejsz moc", pump),
        (2, "Zmniejsz moc", fast),
        (2, "Zmniejsz moc", anew),
        (2, "Patrz, czy turbina wytrzyma", pump),
        (2, "Patrz, czy turbina wytrzyma", turbine),
        (2, "Patrz, co będzie po naprawie", pump),
        (2, "Patrz, jak moc wraca", anew),
        (2, "Patrz, jak moc wraca", stop),
        (3, "Znajdź ślad", |b| send(b, Spot::Cooling)),
        (3, "Znajdź ślad", |b| send(b, Spot::Feed)),
        (3, "Każ programowi wezwać ekipę", |b| send(b, Spot::Cooling)),
        (3, "Każ programowi wezwać ekipę", |b| send(b, Spot::Feed)),
        (3, "Każ programowi wezwać ekipę", fast),
        (3, "Poczekaj na ekipę", pump),
        (3, "Zatrzymaj drugi wyjazd", anew),
        (3, "Zatrzymaj drugi wyjazd", fast),
        (3, "Znajdź drugi ślad", |b| send(b, Spot::Bypass)),
        (3, "Znajdź drugi ślad", anew),
        (3, "Znajdź drugi ślad", turbine),
        (3, "Dopisz drugi ślad", |b| send(b, Spot::Relief)),
        (3, "Dopisz drugi ślad", |b| send(b, Spot::Bypass)),
        (3, "Dopisz drugi ślad", fast),
        (3, "Dopisz drugi ślad", |b| fly(b, "def krok(e):\n    e.ekipa = \"?\"")),
        (3, "Patrz, jak wraca prąd", anew),
        (3, "Patrz, jak wraca prąd", stop),
        (4, "Patrz na skraplacz", pump),
        (4, "Patrz na skraplacz", stop),
        (4, "Patrz na skraplacz", anew),
        (4, "Patrz na skraplacz", |b| send(b, Spot::Cooling)),
        (4, "Zrób licznik", pump),
        (4, "Zrób licznik", fast),
        (4, "Zrób licznik", |b| send(b, Spot::Cooling)),
        (4, "Patrz na zmiany", fast),
        (4, "Patrz na zmiany", |b| send(b, Spot::Feed)),
        (4, "Wezwij ekipę, gdy rośnie", fast),
        (4, "Wezwij ekipę, gdy rośnie", |b| send(b, Spot::Cooling)),
        (4, "Wezwij ekipę, gdy rośnie", turbine),
        (4, "Poczekaj na ekipę", anew),
        (4, "Poczekaj na ekipę", pump),
        (4, "Szukaj śladu", anew),
        (4, "Szukaj śladu", turbine),
        (4, "Szukaj śladu", |b| send(b, Spot::Gauge)),
        (4, "Licz wodę", fast),
        (4, "Licz wodę", turbine),
        (4, "Licz wodę", |b| send(b, Spot::Gauge)),
        (4, "Patrz, jak suma rośnie", anew),
        (4, "Patrz, jak suma rośnie", |b| send(b, Spot::Gauge)),
        (4, "Dopisz trzeci ślad", fast),
        (4, "Dopisz trzeci ślad", |b| send(b, Spot::Feed)),
        (4, "Dopisz trzeci ślad", |b| send(b, Spot::Gauge)),
        (4, "Patrz, kiedy zadzwoni", stop),
        (4, "Patrz, kiedy zadzwoni", |b| send(b, Spot::Relief)),
        (5, "Zobacz, jak noc idzie źle", pump),
        (5, "Zobacz, jak noc idzie źle", turbine),
        (5, "Zobacz, jak noc idzie źle", |b| send(b, Spot::Bypass)),
        (5, "Znajdź nieszczelny zawór", |b| send(b, Spot::Bypass)),
        (5, "Znajdź słabą pompę", fast),
        (5, "Zacznij noc od nowa", stop),
        (5, "Idź spać", anew),
        (5, "Idź spać", stop),
        (5, "Idź spać", pump),
        (5, "Idź spać", |b| send(b, Spot::Feed)),
        (5, "Idź spać", |b| send(b, Spot::Gauge)),
        (5, "Idź spać", |b| fly(b, "def krok(e):\n    e.moc_zadana = 0.6")),
        (5, "Idź spać", |b| { b.a.run.as_mut().unwrap().speed = 600.0; frames(b, 1200); power_off(b) }),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, prank)) in list.into_iter().enumerate().filter(|p| codes().any(|c| c == CODES[p.1.0])) {
            t.spawn(move || for s in &SCREENS[..2] {
                let mut b = app(called(CODES[k]), &format!("program-psota-{n}-{}", s.0), *s);
                until(&mut b, step);
                prank(&mut b);
                frames(&mut b, 3);
                finish(&mut b, &format!("{} {}, {step}, psota {n}", s.0, CODES[k]));
                assert!(plant(&mut b).melted() < 0.01);
            });
        }
    });
}

/// Lekcja o dwoch blokach.
const PAIR: &str = "Dwa bloki, jedno miasto";
/// Blok o tym numerze, takze ten, ktorego nie widac.
fn unit(b: &mut Bot, n: usize) -> &mut elektrownia::plant::Plant {
    if b.block == n { plant(b) } else { &mut b.a.twin.as_mut().unwrap().run.as_mut().unwrap().plant }
}
fn post(b: &mut Bot) -> &mut elektrownia::shift::Shift {
    b.a.run.as_mut().unwrap().shift.as_mut().unwrap()
}
/// Ekipa jedzie do bloku o tym numerze.
fn dispatch(b: &mut Bot, n: usize, to: elektrownia::shift::Place) {
    if b.block != n { b.swap_block() }
    let now = plant(b).time;
    post(b).send(to, now);
    frames(b, 3);
}
/// Przyspiesza, az na dyzurze bedzie ta godzina, liczac od 18:00.
fn later(b: &mut Bot, h: f64) {
    let r = b.a.run.as_mut().unwrap();
    (r.speed, r.paused) = (600.0, false);
    while plant(b).time < h * 3600.0 { frames(b, 5) }
}
fn said(b: &Bot) -> &'static str {
    b.lesson.as_ref().unwrap().step().and_then(|s| s.goal.slip(&b.a)).unwrap_or("")
}
#[test]
fn w_lekcji_o_dwoch_blokach_nie_czeka_sie_dlugo() {
    clocked(PAIR);
}

/// Zadna zla odpowiedz nie konczy kroku: kazda dostaje wyjasnienie, a potem lekcje da sie dokonczyc.
#[test]
fn zly_wybor_w_dwoch_blokach_nie_wystarcza() {
    use elektrownia::shift::Place as Spot;
    type Prank = fn(&mut Bot);
    let list: Vec<(&str, Prank, &str)> = vec![
        ("Znajdź chorego", |b| dispatch(b, 0, Spot::Bypass), "W bloku 1 wszystko się zgadza"),
        ("Znajdź chorego", |b| dispatch(b, 0, Spot::Cooling), "W bloku 1 wszystko się zgadza"),
        ("Znajdź chorego", |b| dispatch(b, 1, Spot::Cooling), "Gdy słabnie ta pompa"),
        ("Znajdź chorego", |b| dispatch(b, 1, Spot::Relief), "Ten zawór wypuszcza"),
        ("Znajdź chorego", |b| dispatch(b, 1, Spot::Feed), "To miejsce nie zabiera"),
        ("Znajdź chorego", |b| dispatch(b, 1, Spot::Gauge), "To miejsce nie zabiera"),
        ("Znajdź chorego", |b| unit(b, 0).trip(elektrownia::plant::Trip::Manual), "Jeden z bloków stanął"),
        ("Znajdź chorego", |b| unit(b, 1).trip(elektrownia::plant::Trip::Manual), "Jeden z bloków stanął"),
        ("Poczekaj na ekipę", |b| unit(b, 0).auto = false, "drugim bloku automat jest"),
        ("Uzupełnij brak prądu", |b| unit(b, 1).target = 1.0, "W bloku 2 prawie co trzecia"),
        ("Uzupełnij brak prądu", |b| unit(b, 0).target = 0.05, "Zatrzymujesz zdrowy blok"),
        ("Uzupełnij brak prądu", |b| unit(b, 0).target = 0.5, "Gdy prądu jest za dużo"),
        // Postoj od razu wieczorem: najpierw rada, a po naprawie trzeba zaczac od nowa.
        ("Wybierz porę postoju", |b| unit(b, 1).target = 0.05, "Za wcześnie. Miasto chce"),
        ("Wybierz porę postoju", |b| { unit(b, 1).target = 0.05; later(b, 4.6) }, "Postój zaczął się za wcześnie"),
        ("Wybierz porę postoju", |b| { later(b, 2.0); unit(b, 1).target = 0.05; later(b, 5.2) }, "Postój zaczął się za wcześnie"),
        ("Wybierz porę postoju", |b| { unit(b, 1).target = 0.05; later(b, 1.0); unit(b, 1).target = 1.0; later(b, 9.0); unit(b, 1).target = 0.05 }, "Za późno"),
        ("Wybierz porę postoju", |b| later(b, 8.6), "Za późno"),
        ("Pilnuj naprawy", |b| unit(b, 1).target = 0.8, "Naprawa stoi"),
        ("Pilnuj naprawy", |b| { unit(b, 0).target = 0.6; frames(b, 300) }, "Miasto żyje teraz"),
        ("Przygotuj się na ranek", |b| unit(b, 1).target = 0.3, "To jeszcze za mało"),
        // Za malo na ranek: lekcja wraca do suwaka.
        ("Poczekaj do ósmej", |b| unit(b, 1).target = 0.2, "To jeszcze za mało"),
    ];
    std::thread::scope(|t| {
        for (n, (step, prank, words)) in list.into_iter().enumerate() {
            t.spawn(move || {
                let s = SCREENS[n % 2];
                let mut b = app(called(PAIR), &format!("bloki-psota-{n}"), s);
                until(&mut b, step);
                prank(&mut b);
                frames(&mut b, 90);
                let what = format!("{}, {step}, psota {n}", s.0);
                assert!(title(&b) == if step == "Poczekaj do ósmej" { "Przygotuj się na ranek" } else { step } && said(&b).contains(words), "{what}: {} mowi {:?}", title(&b), said(&b));
                clear(&b, &what);
                // Pilnowanie naprawy: suwak trzeba przesunac prawie do zera, a nie na srodek.
                if words == "Naprawa stoi" { unit(&mut b, 1).target = 0.05 }
                if words.starts_with("Miasto") { unit(&mut b, 0).target = 1.0 }
                frames(&mut b, 3);
                finish(&mut b, &what);
                assert!(unit(&mut b, 0).melted() < 0.01 && unit(&mut b, 1).melted() < 0.01 && post(&mut b).fixed.is_some());
            });
        }
        // Samo klikanie „Dalej” i czekanie nie wystarcza.
        t.spawn(|| {
            let mut b = app(called(PAIR), "bloki-biernie", SCREENS[0]);
            until(&mut b, "Znajdź chorego");
            later(&mut b, 14.0);
            assert_eq!(title(&b), "Znajdź chorego");
        });
        // Krotka, naprawiona pomylka nie kaze zaczynac od nowa.
        t.spawn(|| {
            let mut b = app(called(PAIR), "bloki-zawrocil", SCREENS[0]);
            until(&mut b, "Wybierz porę postoju");
            unit(&mut b, 1).target = 0.05;
            later(&mut b, 0.5);
            assert!(said(&b).starts_with("Za wcześnie"));
            unit(&mut b, 1).target = 0.8;
            later(&mut b, 6.0);
            assert_eq!(said(&b), "");
            unit(&mut b, 1).target = 0.05;
            frames(&mut b, 120);
            assert_eq!(title(&b), "Pilnuj naprawy");
        });
        // Przerwana lekcja nie zostawia drugiego bloku ani dyzuru.
        t.spawn(|| {
            let mut b = app(called(PAIR), "bloki-przerwij", SCREENS[0]);
            until(&mut b, "Znajdź chorego");
            b.swap_block();
            frames(&mut b, 3);
            let c = b.lesson.as_ref().unwrap().card;
            click(&mut b, [c[0] + 60.0, c[1] + c[3] - 29.0]);
            assert!(b.lesson.is_none() && b.twin.is_none() && b.run.is_none() && b.block == 0);
            b.start();
            frames(&mut b, 5);
            assert!(b.run.as_ref().unwrap().shift.is_none());
        });
    });
}

/// Liczby z lekcji o dwoch blokach.
#[test]
fn dwa_bloki_mowia_prawde() {
    use elektrownia::shift::{Shift, CALM, CHECK, MEND};
    let c = &COURSES[called(PAIR)];
    let kpa = |b: &mut Bot, n: usize| 100.0 * unit(b, n).back();
    // Ile MWh zabraknie do 8:00, gdy chory blok stanie o tej godzinie, a zdrowy od poczatku daje wszystko.
    let night = |stop: f64| {
        let mut b = app(called(PAIR), &format!("bloki-noc-{stop}"), SCREENS[0]);
        until(&mut b, "Uzupełnij brak prądu");
        unit(&mut b, 0).target = 1.0;
        frames(&mut b, 60);
        later(&mut b, stop);
        unit(&mut b, 1).target = 0.05;
        while post(&mut b).fixed.is_none() { frames(&mut b, 5) }
        let end = plant(&mut b).time;
        unit(&mut b, 1).target = 0.8;
        later(&mut b, 14.0);
        assert!((0..2).all(|n| unit(&mut b, n).scram.is_none()));
        let short = post(&mut b).short;
        println!("postoj {}: koniec {}, zabraklo {short:.0} MWh", Shift::clock(stop * 3600.0), Shift::clock(end));
        (short, end / 3600.0)
    };
    std::thread::scope(|t| {
        t.spawn(|| {
            let mut b = app(called(PAIR), "bloki-prawda", SCREENS[0]);
            until(&mut b, "Zapamiętaj trzy liczby");
            for (n, mw, back) in [(0, 1100.0, 9.0), (1, 690.0, 11.0)] {
                let (share, el, p) = { let p = unit(&mut b, n); (p.power() / p.spec.rated, p.electric, kpa(&mut b, n)) };
                println!("blok {}: {share:.3} {el:.0} MW {p:.1} kPa", n + 1);
                assert!((share - 0.8).abs() < 0.005 && (el - mw).abs() < 20.0 && (p - back).abs() < 0.5);
            }
            let d = unit(&mut b, 0).electric - unit(&mut b, 1).electric;
            assert!((380.0..430.0).contains(&d) && unit(&mut b, 1).seep == 0.3, "{d}");
            assert!(c.steps[5].text.contains("poniżej 15%") && c.steps[5].text.contains("4 godzin") && c.steps[4].text.contains("20 minut"));
            assert!((CALM, MEND, CHECK) == (0.15, 4.0 * 3600.0, 1200.0));
            until(&mut b, "Uzupełnij brak prądu");
            let lack = { let e = unit(&mut b, 1).electric + unit(&mut b, 0).electric; post(&mut b).demand(0.0) - e };
            println!("na poczatku brakuje {lack:.0} MW");
            assert!((300.0..380.0).contains(&lack));
            until(&mut b, "Wybierz porę postoju");
            b.a.run.as_mut().unwrap().speed = 60.0;
            unit(&mut b, 0).target = 1.0;
            frames(&mut b, 900);
            // Zdrowy na pelnej mocy i chory na 80% wystarcza.
            let full = unit(&mut b, 0).electric;
            let p = plant(&mut b).clone();
            println!("pelna moc {full:.0} MW, brakuje {:.0}", post(&mut b).lack(&p));
            assert!((1380.0..=1390.0).contains(&full) && post(&mut b).lack(&p) == 0.0);
            // Miasto: osma rano, siodma i noc.
            let d = |h: f64| b.run.as_ref().unwrap().shift.as_ref().unwrap().demand(h * 3600.0);
            println!("8:00 {:.0}, 7:00 {:.0}, 6:00 {:.0}, 23:00 {:.0}, 0:00 {:.0}, 3:00 {:.0} MW", d(14.0), d(13.0), d(12.0), d(5.0), d(6.0), d(9.0));
            assert!((d(14.0) - 1900.0).abs() < 10.0 && d(13.0) > full + 200.0 && d(9.0) < full && d(6.0) < full + 100.0);
            until(&mut b, "Policz, co dała cierpliwość");
            println!("robot stracil {:.0} MWh", post(&mut b).short);
            assert!(post(&mut b).short < 300.0);
        });
        let evening = t.spawn(|| night(0.05));
        let good: Vec<_> = [5.0, 5.5, 6.0, 7.0, 8.4].into_iter().map(|h| t.spawn(move || night(h))).collect();
        let (short, end) = evening.join().unwrap();
        assert!((1900.0..2150.0).contains(&short) && (4.0..4.5).contains(&end), "{short} {end}");
        for g in good {
            let (s, end) = g.join().unwrap();
            assert!(10.0 * s < short * 1.5 && end < 13.0, "{s} {end}");
        }
    });
}

/// Dyzur w CANDU i wyrwany pret w BWR.
const FOAM_AND_WATERS: [&str; 2] = ["Dyżur w CANDU", "Wyrwany pręt w BWR"];

#[test]
fn w_dyzurze_candu_i_przy_precie_bwr_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in FOAM_AND_WATERS { t.spawn(move || clocked(name)); });
}

/// Liczby z tych dwoch lekcji zgadzaja sie z modelem w chwili, gdy gracz je czyta.
#[test]
fn dyzur_candu_i_pret_bwr_mowia_prawde() {
    use elektrownia::plant::{Plant, Trip, BWR, PWR};
    use elektrownia::shift::{Place as Spot, Shift, CHECK};
    type P = Plant;
    type D = Shift;
    // Co byloby dalej, gdyby nikt nie wyslal ekipy.
    fn alone(p: &P, d: &D, secs: f64, stop: impl Fn(&P) -> bool) -> P {
        let (mut p, mut q) = (p.clone(), Shift::drill(d.full, Spot::Cooling));
        (q.fault, q.from) = (d.fault, d.from);
        let end = p.time + secs;
        while p.time < end && !stop(&p) { p.step(); q.step(&mut p, 0.01) }
        p
    }
    fn part(p: &P) -> f64 { p.power() / p.spec.rated }
    fn after(p: &P, secs: f64) -> P { let mut q = p.clone(); q.run(secs); q }
    fn torn(k: elektrownia::plant::Spec, x: f64) -> P {
        let mut p = P::new(k);
        p.run(1.0);
        p.auto = false;
        p.eject(x);
        p
    }
    let facts: Vec<(usize, &str, usize, &str, fn(&P, &D) -> bool)> = vec![
        (0, "Znajdź usterkę", 0, "jedna liczba powoli", |p, d| {
            let q = alone(p, d, 3600.0, |_| false);
            println!("zbiornik: moderator {:.3} -> {:.3}, prad {:.1} -> {:.1}, stabilizator {:.3} -> {:.3}, bar {:.2} -> {:.2}", p.bath.level, q.bath.level, p.electric, q.electric, p.primary.level, q.primary.level, p.primary.p, q.primary.p);
            p.bath.level < 0.97 && p.bath.level - q.bath.level > 0.03 && (p.electric - q.electric).abs() < 2.0 && (0.59..0.61).contains(&q.primary.level) && (p.primary.p - q.primary.p).abs() < 0.5
        }),
        (0, "Poczekaj na ekipę", 0, "ubędzie ok. 1%", |p, d| {
            let (q, low) = (alone(p, d, CHECK, |_| false), alone(p, d, 20_000.0, |p| p.drained()));
            println!("w 20 minut {:.4}, granica po {:.0} min", p.bath.level - q.bath.level, (low.time - p.time) / 60.0);
            CHECK == 1200.0 && (0.008..0.0149).contains(&(p.bath.level - q.bath.level)) && low.bath.level > 0.89 && low.time - p.time > 4.0 * CHECK
        }),
        (0, "Zobacz, co się nie zmieniło", 0, "w kilka minut miasto straciłoby cały prąd", |p, _| {
            let mut q = p.clone();
            (q.bath.mass, q.bath.level) = (0.895, 0.895);
            let q = after(&q, 600.0);
            println!("ponizej 90%: prety {:.2}, prad {:.0} MW", q.rods, q.electric);
            p.bath.level > 0.995 && (530.0..560.0).contains(&p.electric) && q.rods > 0.95 && q.electric < 0.05 * p.electric && q.scram.is_none()
        }),
        (0, "Porównuj cztery liczby", 0, "w kwadrans dolewa ją do 60%", |p, d| {
            // Bez usterki ta sama zmiana mocy: najpierw ubywa, a po kwadransie znow jest prawie 60%.
            let mut h = P::new(p.spec);
            h.target = 0.8;
            h.run(250.0);
            let low = h.primary.level;
            h.run(650.0);
            let q = alone(p, d, 900.0 - p.time, |_| false);
            println!("po kwadransie: zdrowy {low:.3} -> {:.3}, chory {:.3}", h.primary.level, q.primary.level);
            low < 0.55 && h.primary.level > 0.585 && q.primary.level < 0.5 && p.target == 0.8 && p.bath.level > 0.99
        }),
        (0, "Znajdź drugą usterkę", 0, "już tyle, ile umie", |p, d| {
            let q = alone(p, d, 1800.0, |_| false);
            println!("rurki: doplyw {:.3} -> {:.3}, stabilizator {:.3} -> {:.3}, na zewnatrz {:.3}, w obudowie {:.1}, basen {:.0}", p.keeper.flow, q.keeper.flow, p.primary.level, q.primary.level, p.dose.outside, p.dose.inside, p.pool_mass - p.spec.sump);
            p.keeper.flow > 0.4 && q.keeper.flow - p.keeper.flow < 0.02 && q.primary.level < p.primary.level - 0.02 && p.pool_mass - p.spec.sump < 100.0 && p.dose.outside > 0.13 && p.events.iter().any(|e| e.1 == "Alarm: promieniotwórcza para w wytwornicy")
        }),
        (0, "Poczekaj na ekipę", 1, "Gdyby stabilizator się opróżnił", |p, d| {
            let q = alone(p, d, 20_000.0, |p| p.scram.is_some());
            println!("rurki: SCRAM po {:.0} min przy {:.3}", (q.time - p.time) / 60.0, q.primary.level);
            q.scram.unwrap().0 == Trip::PressureLow && q.primary.level < 0.1 && q.time - p.time > 4.0 * CHECK
        }),
        (0, "Patrz, jak wraca woda", 0, "automat nadrabia", |p, d| d.fixed.is_some() && p.keeper.flow > 0.1),
        (0, "Znajdź trzecią usterkę", 0, "Znasz już ślady", |p, d| {
            // Podpowiedz pojawia sie ponizej 98 barow.
            let q = alone(p, d, 20_000.0, |p| p.time > 900.0 && p.primary.p < 98.0);
            println!("prysznic: po {:.0} min {:.1} bar, grzalki {:.2}, stabilizator {:.3}, prad {:.0}", (q.time - p.time) / 60.0, q.primary.p, q.keeper.heating, q.primary.level, q.electric);
            q.keeper.heating > 0.99 && (0.59..0.61).contains(&q.primary.level) && q.bath.level > 0.99 && (530.0..560.0).contains(&q.electric) && alone(&q, d, 20_000.0, |p| p.scram.is_some()).time - q.time > 3.0 * CHECK
        }),
        (0, "Poczekaj na ekipę", 2, "Poniżej 86 barów", |p, d| { let q = alone(p, d, 20_000.0, |p| p.scram.is_some()); println!("prysznic: SCRAM przy {:.2}", q.primary.p); q.scram.unwrap().0 == Trip::PressureLow && (85.5..86.5).contains(&q.primary.p) }),
        (0, "Zapamiętaj trzy ślady", 0, "Prąd za każdym razem był dobry", |p, _| (530.0..560.0).contains(&p.electric) && p.scram.is_none()),
        (1, "Wyłącz automat", 0, "ułamku sekundy", |p, _| { let mut q = p.clone(); q.eject(0.0085); while q.scram.is_none() { q.step() } println!("w rdzeniu {:.3} pary, SCRAM po {:.3} s", p.void, q.time - p.time); q.time - p.time < 0.1 && (0.38..0.43).contains(&p.void) }),
        (1, "Wyrwij pręt", 0, "opadła do ok. 120%", |_, _| {
            // To samo w PWR: skok ponad piec razy, a potem ani razu ponizej pelnej mocy.
            let (mut q, mut low) = (torn(PWR, 0.007), 9.0f64);
            q.run(1.0);
            for _ in 0..600 { q.run(0.1); low = low.min(part(&q)) }
            println!("PWR: szczyt {:.2}, najmniej {low:.3}, po minucie {:.3}", q.peak / q.spec.rated, part(&q));
            q.peak > 5.0 * q.spec.rated && low > 1.15 && (1.17..1.25).contains(&part(&q))
        }),
        (1, "Znajdź drugi hamulec", 0, "niższa niż przed awarią", |p, _| {
            let was = P::new(BWR);
            println!("BWR: szczyt {:.2}, teraz {:.3}, para {:.3} -> {:.3}", p.peak / p.spec.rated, part(p), was.void, p.void);
            p.peak > 5.0 * p.spec.rated && part(p) < 0.92 && p.void > was.void + 0.02 && p.rods < 0.35
        }),
        (1, "Zmniejsz moc", 0, "ponad 20% za wysoko", |p, _| { println!("BWR: moc {:.3}", part(p)); (1.2..1.27).contains(&part(p)) && (1.2..1.36).contains(&part(&after(p, 1200.0))) }),
        // Zle odpowiedzi: ile czasu jest na ich cofniecie i czy naprawde szkodza tak, jak mowi rada.
        (1, "Zmniejsz moc", 0, "Nie używaj SCRAM", |p, _| {
            let with = |f: fn(&mut P), secs: f64| { let mut q = p.clone(); f(&mut q); q.run(secs); q };
            let mut dry = with(|p| p.feed_on = false, 0.0);
            while dry.bare() == 0.0 { dry.run(1.0) }
            let mut warm = with(|p| p.cooling_set = 0.0, 0.0);
            while warm.turbine_on { warm.run(1.0) }
            let (shut, stop, past) = (with(|p| p.isolate = true, 60.0), with(|p| p.stop_turbine("Turbina odcięta ręcznie"), 60.0), with(|p| (p.bypass_auto, p.bypass_set) = (false, 1.0), 120.0));
            println!("bez zasilajacej odsloniety po {:.0} s; bez chlodzacej turbina staje po {:.0} s; zawor: {:.0} bar, moc {:.2}; turbina: {:.0} bar, {:.2}; obejscie: woda {:.0} -> {:.0} st., {:.2}, przedtem {:.0} bar i {:.2}", dry.time - p.time, warm.time - p.time, shut.pressure(), part(&shut), stop.pressure(), part(&stop), p.feed_temp, past.feed_temp, part(&past), p.pressure(), part(p));
            (60.0..90.0).contains(&(dry.time - p.time)) && warm.time - p.time < 60.0 && [&shut, &stop].iter().all(|q| q.pressure() > p.pressure() + 5.0 && part(q) > part(p) + 0.1) && past.feed_temp < p.feed_temp - 20.0 && part(&past) > part(p)
        }),
        (1, "Porównaj z PWR", 0, "do ok. 65%", |p, _| {
            let q = after(p, 1200.0);
            let mut w = torn(PWR, 0.007);
            w.run(60.0);
            w.recirc_on = false;
            let from = w.time;
            while !w.ruptured && w.time < from + 1800.0 { w.run(1.0) }
            println!("BWR: {:.3}, po 20 min {:.3}, stopione {:.3}; PWR peka po {:.0} s, scram {:?}", part(p), part(&q), q.melted(), w.time - from, w.scram);
            (0.60..0.70).contains(&part(p)) && (0.62..0.68).contains(&part(&q)) && q.bare() == 0.0 && q.melted() == 0.0 && p.scram.is_none() && w.ruptured && w.scram.is_none()
        }),
        (1, "Zatrzymaj turbinę", 0, "moc jest bezpieczna", |p, _| { let q = after(p, 1200.0); q.melted() == 0.0 && q.bare() == 0.0 && q.pressure() < 75.0 }),
        (1, "Zrozum, dlaczego wzrosła", 0, "ok. 65 °C", |p, _| {
            let q = after(p, 1200.0);
            println!("woda {:.0} st., para {:.3}, moc {:.3}, potem {:.0} st. i {:.3}", p.feed_temp, p.void, part(p), q.feed_temp, part(&q));
            part(p) > 1.0 && !p.recirc_on && [p, &q].iter().all(|p| (60.0..70.0).contains(&p.feed_temp)) && part(&q) > 1.0 && q.melted() == 0.0 && q.bare() == 0.0
        }),
        (1, "Poczekaj na pręty", 0, "pozostałe i tak wystarczą", |p, _| { let q = after(p, 1200.0); q.neutrons < 1.0e-3 && q.melted() == 0.0 }),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, skip, words, ok)) in facts.into_iter().enumerate() {
            t.spawn(move || {
                let mut b = app(called(FOAM_AND_WATERS[k]), &format!("woda-{n}"), SCREENS[0]);
                // Kroki z tym samym tytulem: ktory z kolei.
                for part in &["Znajdź drugą usterkę", "Znajdź trzecią usterkę"][..skip] { until(&mut b, part) }
                until(&mut b, step);
                assert!(b.lesson.as_ref().unwrap().step().unwrap().text.contains(words), "{step}: nie ma {words}");
                let r = b.run.as_ref().unwrap();
                let none = Shift::new(0, 1.0);
                assert!(ok(&r.plant, r.shift.as_ref().unwrap_or(&none)), "{}: {step}: {words}", FOAM_AND_WATERS[k]);
            });
        }
        // Kto dlugo czeka z turbina, widzi to samo: chlodniejsza woda, mniej pary, wieksza moc.
        for wait in [0.0, 1200.0] { t.spawn(move || {
            let mut b = app(called(FOAM_AND_WATERS[1]), &format!("woda-ciepla-{wait}"), SCREENS[0]);
            until(&mut b, "Zatrzymaj turbinę");
            plant(&mut b).run(wait);
            let (hot, foam) = (plant(&mut b).feed_temp, plant(&mut b).void);
            until(&mut b, "Zrozum, dlaczego wzrosła");
            let p = plant(&mut b);
            println!("woda {hot:.0} -> {:.0}, para {foam:.3} -> {:.3}", p.feed_temp, p.void);
            assert!(hot > 150.0 && p.feed_temp < 70.0 && p.void < foam);
        }); }
    });
    // Cztery usterki, o ktorych mowi koniec lekcji: te trzy i pompa chlodzaca.
    let all = Spot::faults(&elektrownia::plan::Fuel::Heavy.spec());
    assert!(all.len() == 4 && [Spot::Cooling, Spot::Tube, Spot::Spray, Spot::Bath].iter().all(|f| all.contains(f)), "{all:?}");
    assert!(elektrownia::order::ORDERS.iter().any(|o| o.name == "Kopalnia uranu: 650 MW"));
}

/// Zadna zla odpowiedz nie konczy kroku: kazda dostaje wyjasnienie, a potem lekcje da sie dokonczyc.
#[test]
fn zly_wybor_w_candu_i_przy_precie_bwr_nie_wystarcza() {
    use elektrownia::plant::Trip;
    use elektrownia::shift::Place as Spot;
    type Prank = fn(&mut Bot);
    fn send(b: &mut Bot, to: Spot) { let now = plant(b).time; post(b).send(to, now) }
    fn late(b: &mut Bot, h: f64) { let h = plant(b).time / 3600.0 + h; later(b, h) }
    let stop: Prank = |b| plant(b).trip(Trip::Manual);
    let auto: Prank = |b| plant(b).auto ^= true;
    let turbine: Prank = |b| plant(b).stop_turbine("Turbina odcięta ręcznie");
    let [gauge, cooling, tube, spray, bath]: [Prank; 5] = [|b| send(b, Spot::Gauge), |b| send(b, Spot::Cooling), |b| send(b, Spot::Tube), |b| send(b, Spot::Spray), |b| send(b, Spot::Bath)];
    let (one, two, three) = ("Znajdź usterkę", "Znajdź drugą usterkę", "Znajdź trzecią usterkę");
    let list: Vec<(usize, &str, Prank, &str)> = vec![
        (0, "Patrz, co się zmienia", auto, "Mocy pilnuje automat"),
        (0, one, gauge, "Ten czujnik mierzy"),
        (0, one, cooling, "Gdy słabnie ta pompa"),
        (0, one, tube, "A tam stoi na 60%"),
        (0, one, spray, "a ono stoi w miejscu"),
        (0, one, stop, "Reaktor się wyłączył"),
        (0, one, turbine, "Turbina stoi"),
        // Kto nie robi nic, traci moderator i dowiaduje sie dlaczego.
        (0, one, |b| late(b, 2.4), "Moderatora jest mniej niż 90%"),
        (0, "Poczekaj na ekipę", auto, "Mocy pilnuje automat"),
        (0, two, gauge, "Ten czujnik mierzy"),
        (0, two, cooling, "Gdy słabnie ta pompa"),
        (0, two, spray, "Tu jest odwrotnie"),
        (0, two, bath, "Zbiornik moderatora jest pełny"),
        (0, two, |b| late(b, 1.8), "Reaktor się wyłączył"),
        (0, three, gauge, "Ten czujnik mierzy"),
        (0, three, cooling, "Gdy słabnie ta pompa"),
        (0, three, tube, "Spada tylko ciśnienie"),
        (0, three, bath, "Zbiornik moderatora jest pełny"),
        (0, three, |b| { late(b, 0.6); send(b, Spot::Tube) }, "Spada tylko ciśnienie"),
        (0, three, |b| late(b, 1.8), "Reaktor się wyłączył"),
        (0, three, |b| b.start(), ""),
        (1, "Wyłącz automat", stop, "Zacznij od nowa"),
        // Dlugie czekanie z automatem nie rusza pretow tak daleko, zeby lekcja kazala zaczac od nowa.
        (1, "Wyłącz automat", |b| { late(b, 2.0); plant(b).auto = false; frames(b, 60); assert_eq!((title(b), said(b)), ("Wyrwij pręt", "")) }, ""),
        (1, "Wyrwij pręt", auto, ">Wyłącz automat"),
        // Znak > to powrot do wczesniejszego kroku.
        (1, "Wyrwij pręt", stop, "SCRAM wsunął pręty"),
        (1, "Poczekaj, aż moc się ustali", |b| plant(b).eject(0.0085), "Brakuje już dwóch prętów"),
        (1, "Poczekaj, aż moc się ustali", |b| b.start(), ">Wyłącz automat"),
        (1, "Zmniejsz moc", stop, "SCRAM wsunął pręty"),
        // Automat widzi za duza moc i od razu robi SCRAM.
        (1, "Zmniejsz moc", auto, "SCRAM wsunął pręty"),
        (1, "Zmniejsz moc", |b| { b.a.run.as_mut().unwrap().rods_goal = 0.35; frames(b, 30) }, "Pozostałe pręty"),
        (1, "Zmniejsz moc", turbine, "Turbina stoi"),
        (1, "Zmniejsz moc", |b| plant(b).isolate = true, "Otwórz ten zawór"),
        (1, "Zmniejsz moc", |b| plant(b).feed_on = false, "Bez pompy zasilającej"),
        (1, "Zmniejsz moc", |b| plant(b).cooling_set = 0.0, "Bez pompy chłodzącej"),
        (1, "Zmniejsz moc", |b| (plant(b).bypass_auto, plant(b).bypass_set) = (false, 1.0), "Turbina dostaje mniej pary"),
        (1, "Zmniejsz moc", |b| (plant(b).bypass_auto, plant(b).bypass_set) = (false, 0.0), "Oddaj je automatowi"),
        (1, "Patrz na pęcherze", |b| plant(b).turbine_on = false, "Turbinę zatrzymasz za chwilę"),
        (1, "Zatrzymaj turbinę", |b| plant(b).recirc_on = true, "znów pracuje i wypłukuje"),
        (1, "Zatrzymaj turbinę", stop, "SCRAM wsunął pręty"),
        (1, "Patrz na trzy liczby", |b| plant(b).recirc_on = true, "znów pracuje i wypłukuje"),
        (1, "Patrz na trzy liczby", |b| plant(b).roll(), ">Zatrzymaj turbinę"),
    ];
    std::thread::scope(|t| {
        for (n, (k, step, prank, words)) in list.into_iter().enumerate() {
            t.spawn(move || {
                let s = SCREENS[n % 2];
                let mut b = app(called(FOAM_AND_WATERS[k]), &format!("woda-psota-{n}"), s);
                until(&mut b, step);
                prank(&mut b);
                frames(&mut b, 30);
                let what = format!("{} {}, {step}, psota {n}", s.0, FOAM_AND_WATERS[k]);
                assert!(words.is_empty() || words.strip_prefix('>').map_or(title(&b) == step && said(&b).contains(words), |w| title(&b) == w), "{what}: {} mowi {:?}", title(&b), said(&b));
                clear(&b, &what);
                finish(&mut b, &what);
                assert!(plant(&mut b).melted() < 0.01, "{what}");
            });
        }
        // Cztery pomylki z rzedu i dopiero wtedy dobre miejsce: miasto dalej ma prad.
        for (step, wrong) in [(one, [Spot::Gauge, Spot::Cooling, Spot::Tube, Spot::Spray]), (two, [Spot::Gauge, Spot::Cooling, Spot::Spray, Spot::Bath])] {
            t.spawn(move || {
                let mut b = app(called(FOAM_AND_WATERS[0]), &format!("woda-cztery-{step}"), SCREENS[0]);
                until(&mut b, step);
                for to in wrong {
                    send(&mut b, to);
                    while post(&mut b).team.is_some() { frames(&mut b, 1); b.a.run.as_mut().unwrap().speed = 60.0 }
                    assert_eq!(title(&b), step);
                }
                assert!(plant(&mut b).scram.is_none() && !plant(&mut b).drained());
                finish(&mut b, step);
            });
        }
        // Czekanie bez pompy obiegowej nic nie da: moc sama nie spadnie.
        t.spawn(|| {
            let mut b = app(called(FOAM_AND_WATERS[1]), "woda-biernie", SCREENS[0]);
            until(&mut b, "Zmniejsz moc");
            later(&mut b, 0.5);
            assert_eq!(title(&b), "Zmniejsz moc");
        });
    });
}

/// Lekcja o zapasowych pompach.
const SPARE: &str = "Zapasowa pompa";
/// Gracz wybiera pompe i wstawia ja w rure w tym miejscu, a potem ustawia jej wydajnosc.
fn buy(b: &mut Bot, at: [f32; 2], power: f32) {
    b.a.tool = Tool::Place(Kind::Pump);
    frames(b, 2);
    let p = place(b, at);
    click(b, p);
    let near = |i: &elektrownia::plan::Item| (i.center()[0] - at[0]).abs() + (i.center()[1] - at[1]).abs() < 25.0;
    let id = b.plan.items.iter().find(|i| i.kind == Kind::Pump && near(i)).expect("pompa nie weszla w rure").id;
    b.plan.item_mut(id).unwrap().power = power;
    b.check = b.plan.check();
    frames(b, 3);
}
/// Wydajnosc wszystkich pomp tego obiegu.
fn split(b: &mut Bot, of: elektrownia::plant::Circle, power: f32) {
    let ids: Vec<u32> = b.check.pumps.iter().filter(|p| p.of == of).map(|p| p.id).collect();
    for id in ids { b.plan.item_mut(id).unwrap().power = power }
    b.check = b.plan.check();
    frames(b, 3);
}

#[test]
fn w_lekcji_o_zapasowej_pompie_nie_czeka_sie_dlugo() {
    clocked(SPARE);
}

/// Liczby z lekcji: ile wytrzymuje reaktor, ile kosztuje pompa i ile pradu ubywa bez polowy chlodzenia.
#[test]
fn lekcja_o_zapasowej_pompie_mowi_prawde() {
    use elektrownia::order::{cost, prices, ORDERS};
    use elektrownia::plan::Plan;
    use elektrownia::plant::{Circle, Plant, Trip};
    let course = &COURSES[called(SPARE)];
    let says = |k: usize, t: &str| assert!(course.steps[k].text.contains(t), "{}: nie ma {t}", course.steps[k].title);
    let add = |p: &Plan, at: [f32; 2], power: f32| {
        let mut p = p.clone();
        let (pipe, seg) = p.pipe_at(at, 26.0).unwrap();
        let id = p.insert(Kind::Pump, at, pipe, seg);
        p.item_mut(id).unwrap().power = power;
        p
    };
    let set = |p: &Plan, of: Circle, power: f32| {
        let mut q = p.clone();
        for x in p.check().pumps.iter().filter(|x| x.of == of) { q.item_mut(x.id).unwrap().power = power }
        q
    };
    // Po awarii jednej pompy: stan po tylu sekundach albo w chwili SCRAM; moc nastawiona po `cut` sekundach.
    let fail = |p: &Plan, of: Circle, secs: usize, cut: Option<(usize, f64)>| -> (Plant, f64, f64) {
        let mut m = p.check().plant().unwrap();
        m.run(5.0);
        let (from, was) = (m.time, m.electric);
        let n = m.pumps.iter().position(|x| x.of == of).unwrap();
        m.wreck_pump(n);
        for k in 0..secs {
            if let Some((_, v)) = cut.filter(|c| c.0 == k) { m.target = v }
            m.run(1.0);
            if m.scram.is_some() { break }
        }
        let after = m.time - from;
        println!("{of:?}: {:?} po {after:.0} s, {was:.0} -> {:.0} MW, woda {:.2} / {:.2}", m.scram.map(|s| s.0), m.electric, m.level(), m.spec.level);
        (m, after, was)
    };
    let (feed, cool) = ([470.0, 420.0], [900.0, 360.0]);
    let plan = elektrownia::lesson::Lesson::new(called(SPARE)).sheet();
    // Dwie po polowie chlodza tak samo jak jedna duza w gotowcu, a panel nie ma uwag.
    assert!(plan.check().notes.iter().all(|n| n.0 == elektrownia::plan::Level::Good));
    let (one, wait, was) = fail(&plan, Circle::Feed, 600, None);
    assert!(one.scram.unwrap().0 == Trip::LevelLow && (45.0..55.0).contains(&wait) && (was - 1385.0).abs() < 3.0, "{wait} {was}");
    says(2, "dwie tony wody na sekundę");
    assert!((1900.0..2300.0).contains(&one.spec.steam), "{}", one.spec.steam);
    for (k, t) in [(3, "ok. 50 sekund"), (3, "prawie 1400 MW"), (3, "40 mln zł"), (4, "60 mln zł"), (4, "55 mln zł"), (4, "słabsza 35"), (11, "ok. 100 MW"), (11, "prawie 1400 MW")] { says(k, t) }
    // --- ceny ---
    let first = prices(&Plan::preset(elektrownia::plan::Fuel::Bwr)).into_iter().find(|p| p.0 == Kind::Pump).unwrap();
    assert!(first.1 == 2 && (first.2 - 80.0).abs() < 0.5, "{first:?}");
    let more = |p: &Plan| cost(p) - cost(&plan);
    for at in [feed, cool] { assert!((more(&add(&plan, at, 1.0)) - 55.0).abs() < 0.5 && (more(&add(&plan, at, 0.5)) - 35.0).abs() < 0.5) }
    // --- zasilanie: druga duza i trzy po polowie wystarcza, dwie po polowie tylko z szybkim ruchem ---
    let halves = set(&add(&plan, feed, 0.5), Circle::Feed, 0.5);
    for p in [add(&plan, feed, 1.0), add(&halves, [390.0, 420.0], 0.5)] {
        assert!(more(&p) <= 60.0);
        let (m, _, was) = fail(&p, Circle::Feed, 900, None);
        assert!(m.scram.is_none() && (m.electric - was).abs() < 5.0);
    }
    let (m, wait, _) = fail(&halves, Circle::Feed, 600, None);
    assert!(m.scram.unwrap().0 == Trip::LevelLow && (85.0..110.0).contains(&wait), "{wait}");
    assert!(fail(&halves, Circle::Feed, 900, Some((20, 0.45))).0.scram.is_none());
    // Jednej pompy zmniejszenie mocy nie uratuje.
    assert!(fail(&plan, Circle::Feed, 600, Some((10, 0.05))).0.scram.is_some());
    // --- chlodzenie: bez zapasu dwie po polowie wystarcza, trzecia oddaje tylko ok. 100 MW, a jedyna zatrzymuje blok ---
    for secs in [240, 1800] {
        let (m, _, was) = fail(&plan, Circle::Cool, secs, None);
        assert!(m.scram.is_none() && (80.0..115.0).contains(&(was - m.electric)), "{}", was - m.electric);
        let (q, _, _) = fail(&add(&plan, cool, 0.5), Circle::Cool, secs, None);
        assert!((80.0..115.0).contains(&(q.electric - m.electric)), "{}", q.electric - m.electric);
    }
    assert!(fail(&Plan::preset(elektrownia::plan::Fuel::Bwr), Circle::Cool, 600, None).0.scram.is_some());
    // Zakonczenie: w PWR stoi blok bez pompy obiegowej, wiec i ona potrzebuje zapasu.
    assert!(course.end.contains("pompa obiegowa") && ORDERS.iter().any(|o| o.fuel == elektrownia::plan::Fuel::Pwr));
    assert!(fail(&Plan::preset(elektrownia::plan::Fuel::Pwr), Circle::Recirc, 600, None).0.scram.is_some());
}

/// Kazdy wybor dostaje swoja odpowiedz z modelu, a zaden nie blokuje lekcji.
#[test]
fn lekcja_o_zapasowej_pompie_wybacza_pomylki() {
    use elektrownia::plant::{Circle, Trip};
    const TRY: &str = "Wydaj 60 mln zł";
    const GO: &str = "Uruchom i sprawdź się";
    const CHECK: &str = "Sprawdź swój zapas";
    const OTHER: &str = "Patrz na skraplacz";
    const FEED: [f32; 2] = [470.0, 420.0];
    const COOL: [f32; 2] = [900.0, 360.0];
    fn open(tag: &str, n: usize) -> Bot { app(called(SPARE), &format!("zapas-{tag}"), SCREENS[n % 2]) }
    // Gra tym, co kupil, az cos sie powie albo lekcja pojdzie dalej.
    fn play(b: &mut Bot, to: &str) {
        for _ in 0..400 {
            if title(b) == to || !said(b).is_empty() && said(b) != "Czas stoi." { return }
            if b.spot.is_some() { let t = title(b); spot(b, t) }
            frames(b, 30);
        }
        panic!("{to}: lekcja stoi na {}", title(b));
    }
    // Rada prowadzi do projektu, a tam druga duza pompa zasilajaca konczy sprawe.
    fn repair(b: &mut Bot) {
        assert!(!said(b).is_empty(), "{}", title(b));
        clear(b, "rada");
        fix(b);
        assert!(b.run.is_none() && title(b) == GO, "{}", title(b));
        for id in b.plan.items.iter().filter(|i| i.kind == Kind::Pump).map(|i| i.id).collect::<Vec<_>>() { if !b.lesson.as_ref().unwrap().model.items.iter().any(|i| i.id == id) { b.plan.remove(id) } }
        b.plan = b.lesson.as_ref().unwrap().model.clone();
        b.check = b.plan.check();
        b.fit = true;
        frames(b, 3);
        buy(b, FEED, 1.0);
        finish(b, "po naprawie");
    }
    fn target(b: &mut Bot, v: f64) { plant(b).target = v }
    let tests: Vec<fn()> = vec![
        // Zapas w zlym obiegu.
        || {
            let mut b = open("chlodzenie", 0);
            until(&mut b, TRY);
            buy(&mut b, COOL, 1.0);
            assert_eq!(title(&b), GO);
            play(&mut b, OTHER);
            assert!(title(&b) == CHECK && said(&b).starts_with("W zasilaniu znowu nic nie zostało"), "{} {}", title(&b), said(&b));
            repair(&mut b);
        },
        // Pieniadze podzielone: dwie po polowie w zasilaniu i trzecia w chlodzeniu. Bez ruchu reaktor staje.
        || {
            let mut b = open("po-polowie", 1);
            until(&mut b, TRY);
            buy(&mut b, FEED, 0.5);
            split(&mut b, Circle::Feed, 0.5);
            buy(&mut b, COOL, 0.5);
            assert!(b.bill().0 <= b.bill().1 && title(&b) == GO, "{:?}", b.bill());
            play(&mut b, OTHER);
            assert!(title(&b) == CHECK && said(&b).starts_with("Zostało za mało wody"), "{} {}", title(&b), said(&b));
            repair(&mut b);
        },
        // To samo, ale gracz zdazyl zmniejszyc moc. Druga proba idzie juz znowu na pelnej.
        || {
            let mut b = open("refleks", 0);
            until(&mut b, TRY);
            buy(&mut b, FEED, 0.5);
            split(&mut b, Circle::Feed, 0.5);
            until(&mut b, CHECK);
            frames(&mut b, 20 * 60);
            assert_eq!(title(&b), CHECK);
            target(&mut b, 0.45);
            play(&mut b, "Sprawdź drugi obieg");
            assert_eq!((title(&b), said(&b)), ("Sprawdź drugi obieg", "Czas stoi."));
            until(&mut b, "Porównaj oba obiegi");
            let p = plant(&mut b);
            assert!(p.scram.is_none() && (1250.0..1320.0).contains(&p.electric), "{}", p.electric);
            finish(&mut b, "refleks");
        },
        // Trzy czwarte wody: reaktor stanalby dopiero po 20 minutach, ale rada przychodzi wczesniej.
        || {
            let mut b = open("trzy-czwarte", 1);
            until(&mut b, TRY);
            buy(&mut b, FEED, 0.75);
            split(&mut b, Circle::Feed, 0.75);
            play(&mut b, OTHER);
            assert!(title(&b) == CHECK && said(&b).starts_with("Wody wciąż ubywa"), "{} {}", title(&b), said(&b));
            clear(&b, "trzy czwarte");
            target(&mut b, 0.65);
            finish(&mut b, "trzy czwarte");
        },
        // Trzy male pompy w zasilaniu tez mieszcza sie w cenie.
        || {
            let mut b = open("trzy", 0);
            until(&mut b, TRY);
            buy(&mut b, FEED, 0.5);
            split(&mut b, Circle::Feed, 0.5);
            buy(&mut b, [390.0, 420.0], 0.5);
            assert!(b.bill().0 <= b.bill().1, "{:?}", b.bill());
            finish(&mut b, "trzy");
        },
        // Trzecia mala pompa wpadla w sasiednia rure zaworu bezpieczenstwa.
        || {
            let mut b = open("obok", 0);
            until(&mut b, TRY);
            buy(&mut b, FEED, 0.5);
            split(&mut b, Circle::Feed, 0.5);
            buy(&mut b, [360.0, 420.0], 0.5);
            play(&mut b, OTHER);
            assert!(title(&b) == CHECK && said(&b).starts_with("Jedna z pomp stoi w złej rurze"), "{} {}", title(&b), said(&b));
            repair(&mut b);
        },
        // Dwie nowe duze: za drogo, a zla rura i rozruch bez zakupu tez dostaja rade.
        || {
            let mut b = open("drogo", 1);
            until(&mut b, TRY);
            b.start();
            frames(&mut b, 5);
            assert!(title(&b) == TRY && said(&b).starts_with("Ten blok nie ma jeszcze zapasu"), "{} {}", title(&b), said(&b));
            fix(&mut b);
            assert!(b.run.is_none() && title(&b) == TRY);
            let clean = b.plan.clone();
            buy(&mut b, [600.0, 200.0], 1.0);
            assert!(title(&b) == TRY && said(&b).starts_with("Ta pompa trafiła w złą rurę"), "{} {}", title(&b), said(&b));
            b.plan = clean;
            b.check = b.plan.check();
            frames(&mut b, 3);
            buy(&mut b, FEED, 2.0);
            assert_eq!(title(&b), GO, "zakup zaliczyl sie, zanim pompa urosla");
            b.start();
            frames(&mut b, 5);
            assert!(said(&b).starts_with("Pompy kosztują za dużo"), "{}", said(&b));
            repair(&mut b);
        },
        // Oszczednosc na chlodzeniu: jedna duza zamiast dwoch malych zatrzymuje blok w drugiej probie.
        || {
            let mut b = open("jedna", 0);
            until(&mut b, TRY);
            buy(&mut b, FEED, 1.0);
            let last = b.check.pumps.iter().filter(|p| p.of == Circle::Cool).map(|p| p.id).max().unwrap();
            split(&mut b, Circle::Cool, 1.0);
            b.plan.remove(last);
            let ends: Vec<_> = b.lesson.as_ref().unwrap().model.pipes.iter().filter(|p| p.from.0 == last || p.to.0 == last).cloned().collect();
            b.plan.join(ends[0].from, ends[1].to, &[]);
            b.check = b.plan.check();
            frames(&mut b, 3);
            if b.check.pumps.iter().filter(|p| p.of == Circle::Cool).count() != 1 || !b.check.ready() { panic!("{:?}", b.check.notes) }
            play(&mut b, OTHER);
            play(&mut b, "Porównaj oba obiegi");
            assert!(title(&b) == OTHER && said(&b).starts_with("W chłodzeniu zostało za mało"), "{} {}", title(&b), said(&b));
            repair(&mut b);
        },
        // Zapas stoi wylaczony; SCRAM przed awaria; ponowny rozruch w srodku proby; wylaczony automat.
        || {
            let mut b = open("psoty", 1);
            until(&mut b, "Poczekaj na awarię");
            plant(&mut b).trip(Trip::Manual);
            frames(&mut b, 5);
            assert!(said(&b).starts_with("Reaktor stanął, zanim"), "{}", said(&b));
            fix(&mut b);
            until(&mut b, "Powtórz awarię");
            let n = plant(&mut b).pumps.iter().rposition(|x| x.of == Circle::Feed).unwrap();
            plant(&mut b).press(n);
            play(&mut b, OTHER);
            assert!(title(&b) == CHECK && said(&b).starts_with("Zapasowa pompa stała wyłączona"), "{} {}", title(&b), said(&b));
            fix(&mut b);
            until(&mut b, CHECK);
            b.start();
            frames(&mut b, 5);
            assert_eq!(title(&b), "Powtórz awarię");
            plant(&mut b).auto = false;
            finish(&mut b, "psoty");
        },
    ];
    std::thread::scope(|t| for f in tests { t.spawn(f); });
}

/// Lekcja o tej samej awarii w dwoch elektrowniach.
const SAME: &str = "Ta sama awaria, dwie elektrownie";
/// Ta sama awaria w gotowym BWR z tym jednym dodatkiem. Minuty liczone od awarii: otwarcie zaworow razem z wozami, wyslanie ekipy do diesla i koniec.
/// Zwraca, kiedy rdzen wystaje z wody, kiedy zaczyna sie topic i ile wody na sekunde daly najwiecej zbiornik i wozy.
fn struck(extra: Option<Kind>, valves: f64, crew: f64, end: f64) -> (Option<f64>, Option<f64>, f64, f64) {
    use elektrownia::shift::Place as Spot;
    let mut plan = elektrownia::plan::Plan::preset(elektrownia::plan::Fuel::Bwr);
    if let Some(k) = extra { plan.equip(k, 0.0); }
    let mut p = plan.check().plant().unwrap();
    p.run(10.0);
    let mut d = COURSES[called(SAME)].duty(&mut p).unwrap();
    let from = p.time;
    d.crisis.as_mut().unwrap().at = from;
    let (mut bare, mut melt, mut tank, mut hoses) = (None, None, 0.0f64, 0.0f64);
    while p.time < from + 60.0 * end && melt.is_none() {
        let m = (p.time - from) / 60.0;
        if m >= valves { (p.blow, p.trucks) = (true, true) }
        if m >= crew && d.team.is_none() && d.crisis.as_ref().unwrap().fixed.is_none() { d.send(Spot::Diesel, p.time) }
        p.step();
        d.step(&mut p, 0.01);
        (tank, hoses) = (tank.max(p.backup.gush), hoses.max(p.hosed));
        if p.bare() > 0.02 { bare = bare.or(Some(m)) }
        if p.melted() > 0.0 { melt = Some(m) }
    }
    (bare, melt, tank, hoses)
}
#[test]
fn w_lekcji_o_tej_samej_awarii_nie_czeka_sie_dlugo() {
    clocked(SAME);
}

/// Ten sam ruch o tej samej porze: ze zbiornikiem pod azotem rdzen jest caly, z drugim wtryskiem sie topi, i to szybciej niz bez zadnego ruchu.
#[test]
fn ten_sam_ruch_ratuje_jedna_elektrownie_a_topi_druga() {
    let never = f64::INFINITY;
    std::thread::scope(|t| {
        for at in [0.5, 2.0, 5.0, 10.0, 20.0, 30.0] {
            t.spawn(move || {
                let (a, b) = (struck(Some(Kind::Accumulator), at, never, 240.0), struck(Some(Kind::Injection), at, never, 240.0));
                println!("ruch po {at} min: azot {a:?}, drugi wtrysk {b:?}");
                assert!(a.0.is_none() && a.1.is_none(), "{at}: {a:?}");
                // Bez ruchu rdzen topi sie dopiero po ok. 73 minutach.
                assert!(b.1.is_some_and(|m| m < 50.0), "{at}: {b:?}");
            });
        }
        t.spawn(move || {
            let b = struck(Some(Kind::Injection), never, never, 240.0);
            println!("bez ruchu: {b:?}");
            assert!(b.0.is_some_and(|m| (53.0..58.0).contains(&m)) && b.1.is_some_and(|m| m > 70.0), "{b:?}");
        });
        // Sama ekipa wyslana w ciagu pierwszego kwadransa ratuje obie.
        for k in [Kind::Accumulator, Kind::Injection] { for crew in [1.0, 15.0] { t.spawn(move || {
            let r = struck(Some(k), never, crew, 240.0);
            assert!(r.0.is_none() && r.1.is_none(), "{k:?} {crew}: {r:?}");
        }); } }
        // Same akumulatory: bez ruchu rdzen jest caly, a zawory go topia.
        t.spawn(move || {
            let (calm, open) = (struck(Some(Kind::Battery), never, never, 240.0), struck(Some(Kind::Battery), 1.0, never, 240.0));
            println!("akumulatory: {calm:?}, z zaworami {open:?}");
            assert!(calm.1.is_none() && open.1.is_some(), "{calm:?} {open:?}");
        });
    });
}

/// Liczby z lekcji sprawdzone na obu elektrowniach wprost z lekcji.
#[test]
fn ta_sama_awaria_mowi_prawde() {
    use elektrownia::order::{cost, CITY, ORDERS, RISKY};
    use elektrownia::plant::Source;
    use elektrownia::shift::{CHECK, CRISIS};
    let c = &COURSES[called(SAME)];
    let says = |step: &str, t: &str| assert!(c.steps.iter().any(|s| s.title == step && s.text.contains(t)), "{step}: nie ma {t}");
    let mut b = app(called(SAME), "same-prawda", SCREENS[0]);
    until(&mut b, "Sprawdź, co tu masz");
    let first = b.plan.clone();
    says("Sprawdź, co tu masz", "mniej niż 45 barów, a teraz jest 70");
    assert!((69.0..72.0).contains(&plant(&mut b).pressure()) && plant(&mut b).backup.has(Source::Tank) && !plant(&mut b).backup.spare);
    until(&mut b, "Zobacz, co jeszcze działa");
    frames(&mut b, 5);
    assert!(!plant(&mut b).ac() && plant(&mut b).injection == 0.0);
    until(&mut b, "Patrz na poziom wody");
    says("Podłącz wozy strażackie", "poniżej 9 barów");
    says("Zobacz, czego zabrakło", "ok. 10 razy wolniej niż zbiornik");
    // Dalej klatka po klatce: kiedy rusza zbiornik, kiedy wozy i jak nisko opada woda.
    let (mut tank, mut hoses, mut most, mut low) = (0.0, 0.0, 0.0f64, f64::MAX);
    b.run.as_mut().unwrap().speed = 60.0;
    while title(&b) == "Patrz na poziom wody" {
        frames(&mut b, 1);
        let p = plant(&mut b);
        if tank == 0.0 && p.backup.gush > 0.0 { tank = p.pressure() }
        if hoses == 0.0 && p.hosed > 0.0 { hoses = p.pressure() }
        (most, low) = (most.max(p.backup.gush), low.min(p.level() - p.spec.core[1]));
        assert!(p.bare() == 0.0);
    }
    println!("zbiornik rusza przy {tank:.1} bar i daje do {most:.0} kg/s, wozy przy {hoses:.1} bar, woda co najmniej {low:.1} m nad rdzeniem");
    assert!((40.0..45.5).contains(&tank) && (7.0..9.1).contains(&hoses) && low > 1.0);
    until(&mut b, "Przejdź do drugiej elektrowni");
    says("Poczekaj na pomoc", "po czterech godzinach");
    says("Przejdź do drugiej elektrowni", "Rdzeń cały czas był pod wodą");
    assert!(CRISIS == 4.0 * 3600.0 && plant(&mut b).melted() == 0.0 && plant(&mut b).bare() == 0.0 && !plant(&mut b).ac());
    until(&mut b, "Znajdź różnicę");
    let second = b.plan.clone();
    says("Przejdź do drugiej elektrowni", "kosztowała 20 mln zł mniej");
    println!("ceny {:.1} i {:.1}", cost(&first), cost(&second));
    assert!((cost(&first) - cost(&second) - 20.0).abs() < 0.5 && !plant(&mut b).backup.has(Source::Tank) && plant(&mut b).backup.spare);
    until(&mut b, "Zobacz, czego zabrakło");
    says("Porównaj obie elektrownie", "po ok. 20 minutach");
    let now = plant(&mut b).time;
    let gone = (now - post(&mut b).crisis.as_ref().unwrap().at) / 60.0;
    println!("druga: topi sie po {gone:.1} min, wozy {:.0} kg/s", plant(&mut b).hosed);
    assert!((18.0..25.0).contains(&gone) && plant(&mut b).melted() > 0.0 && (7.0..13.0).contains(&(most / plant(&mut b).hosed)));
    says("Zobacz, czego zabrakło", "woda zakrywałaby rdzeń przez pierwszą godzinę");
    says("Wróć do początku awarii", "trwa 20 minut");
    assert_eq!(CHECK, 1200.0);
    until(&mut b, "Porównaj obie elektrownie");
    assert!(plant(&mut b).ac() && plant(&mut b).melted() == 0.0 && plant(&mut b).bare() == 0.0);
    assert!(c.end.contains("od 950 MW") && RISKY == 950.0);
    // Obie zdaly ten sam, surowszy odbior i mieszcza sie w cenie.
    let o = &ORDERS[CITY];
    std::thread::scope(|t| for plan in [&first, &second] { t.spawn(move || {
        assert!(cost(plan) <= o.budget, "{}", cost(plan));
        for mut e in elektrownia::trial::Trial::some(&plan.check(), o.cases, o.mw) {
            while e.done.is_none() { e.go(60.0) }
            assert!(e.done.unwrap().good, "{:?}: {:?}", e.case, e.done);
        }
    }); });
}

/// Pomylki w obu elektrowniach: kazda dostaje wyjasnienie, a lekcje da sie dokonczyc.
#[test]
fn ta_sama_awaria_wybacza_pomylki() {
    use elektrownia::plant::{Source, Trip};
    use elektrownia::shift::Place as Spot;
    type Prank = fn(&mut Bot);
    fn send(b: &mut Bot, to: Spot) { let now = plant(b).time; post(b).send(to, now) }
    fn late(b: &mut Bot, h: f64) { let h = plant(b).time / 3600.0 + h; later(b, h) }
    let dry: Prank = |b| plant(b).backup.on[Source::Tank as usize] = false;
    let melt: Prank = |b| { plant(b).backup.on[Source::Tank as usize] = false; plant(b).blow = true; late(b, 0.7) };
    let stuck: Prank = |b| plant(b).relief_ok = false;
    let again: Prank = |b| b.start();
    let list: Vec<(&str, Prank, &str)> = vec![
        ("Otwórz zawory", dry, "Zbiornik pod azotem jest wyłączony"),
        ("Otwórz zawory", stuck, "są zablokowane"),
        ("Otwórz zawory", melt, ""),
        ("Otwórz zawory", again, ""),
        ("Otwórz zawory", |b| late(b, 1.5), ""),
        ("Otwórz zawory", |b| send(b, Spot::Diesel), ""),
        ("Podłącz wozy strażackie", melt, "zaczął się topić"),
        ("Patrz na poziom wody", dry, "Zbiornik pod azotem jest wyłączony"),
        ("Patrz na poziom wody", melt, "zaczął się topić"),
        ("Patrz na poziom wody", |b| plant(b).blow = false, ""),
        ("Patrz na poziom wody", |b| plant(b).trucks = false, ""),
        ("Poczekaj na pomoc", |b| plant(b).trucks = false, ""),
        ("Poczekaj na pomoc", again, ""),
        ("Znajdź różnicę", again, ""),
        ("Znajdź różnicę", |b| plant(b).trip(Trip::Manual), ""),
        ("Zrób to samo", stuck, "są zablokowane"),
        ("Zrób to samo", |b| late(b, 1.2), "Woda opadła, zanim"),
        ("Zrób to samo", |b| late(b, 2.0), ""),
        ("Zrób to samo", again, ""),
        ("Zrób to samo", |b| send(b, Spot::Diesel), ""),
        ("Podłącz te same wozy", |b| late(b, 0.6), ""),
        ("Patrz, jak opada woda", |b| { send(b, Spot::Diesel); late(b, 0.34) }, ""),
        ("Patrz, jak opada woda", |b| plant(b).blow = false, ""),
        ("Patrz, jak opada woda", again, ""),
        ("Uratuj rdzeń", |b| plant(b).blow = true, "Zawory są otwarte i woda ucieka"),
        ("Uratuj rdzeń", |b| plant(b).trucks = true, ""),
        ("Uratuj rdzeń", |b| send(b, Spot::Injection), "Pompy wtrysku są całe"),
        ("Uratuj rdzeń", |b| { plant(b).blow = true; late(b, 0.6) }, "zaczął się topić"),
        ("Uratuj rdzeń", |b| late(b, 1.8), "zaczął się topić"),
        ("Uratuj rdzeń", again, ""),
        ("Poczekaj na diesla", |b| plant(b).blow = true, "Zawory są otwarte i woda ucieka"),
        ("Poczekaj na diesla", again, ""),
    ];
    std::thread::scope(|t| {
        for (n, (step, prank, words)) in list.into_iter().enumerate() {
            t.spawn(move || {
                let s = SCREENS[n % 2];
                let mut b = app(called(SAME), &format!("same-psota-{n}"), s);
                until(&mut b, step);
                let at = b.lesson.as_ref().unwrap().at;
                let tank = plant(&mut b).backup.has(Source::Tank);
                prank(&mut b);
                frames(&mut b, 30);
                let what = format!("{}, {step}, psota {n}", s.0);
                assert!(words.is_empty() || title(&b) == step && said(&b).contains(words), "{what}: {} mowi {:?}", title(&b), said(&b));
                clear(&b, &what);
                // Powtarza sie tylko ten kawalek: gracz zostaje w tej samej elektrowni.
                let mut back = at;
                for _ in 0..600 {
                    let Some(_) = b.lesson.as_ref().unwrap().step() else { break };
                    let now = b.lesson.as_ref().unwrap().at;
                    back = back.min(now);
                    if now <= at { assert_eq!(b.a.run.as_ref().is_some_and(|r| r.plant.backup.has(Source::Tank)), tank, "{what}: {}", title(&b)) }
                    act(&mut b);
                    frames(&mut b, 60);
                }
                println!("{what}: cofnelo o {}", at - back);
                finish(&mut b, &what);
                assert!(plant(&mut b).melted() < 0.01 && plant(&mut b).ac(), "{what}");
                // Poczatki kawalkow: po rozruchu i po kazdym „Od nowa”.
                let part = |k: usize| [1, 7, 13].iter().filter(|&&f| f <= k).count();
                assert!(part(back) == part(at), "{what}: cofnelo do {}", COURSES[called(SAME)].steps[back].title);
            });
        }
        // Powrot do projektu w drugiej elektrowni: lekcja znow stawia te, ktora pasuje do kroku, i da sie dokonczyc.
        t.spawn(|| {
            let mut b = app(called(SAME), "same-projekt", SCREENS[0]);
            until(&mut b, "Zrób to samo");
            b.a.run = None;
            frames(&mut b, 5);
            finish(&mut b, "powrot do projektu");
            assert!(plant(&mut b).melted() < 0.01 && plant(&mut b).backup.spare);
        });
        // Samo czekanie nie ratuje rdzenia i nie konczy kroku.
        t.spawn(|| {
            let mut b = app(called(SAME), "same-biernie", SCREENS[0]);
            until(&mut b, "Uratuj rdzeń");
            later(&mut b, 3.0);
            assert_eq!(title(&b), "Uratuj rdzeń");
            assert!(plant(&mut b).melted() > 0.0);
        });
    });
}

/// Wylaczony automat nie zabiera ochrony: osobny przelacznik gasi ja dopiero swiadomie. Lekcje, ktore kaza wylaczyc automat, pokazuja reaktor bez niej.
#[test]
fn automat_i_zabezpieczenia_osobno() {
    use elektrownia::plan::{Fuel, Plan};
    let row = |b: &mut Bot, n: usize| { let s = b.scale; click(b, [150.0 * s, (156.0 + 62.0 * n as f32) * s]) };
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-zabezpieczenia");
    a.open(Plan::preset(Fuel::Bwr));
    let mut b = Bot { a, w: 1600.0, h: 900.0, touch: false };
    b.start_cold();
    frames(&mut b, 3);
    let state = |b: &Bot| { let p = &b.run.as_ref().unwrap().plant; (p.auto, p.guard) };
    row(&mut b, 0);
    assert_eq!(state(&b), (false, true));
    row(&mut b, 1);
    assert_eq!(state(&b), (false, false));
    row(&mut b, 1);
    assert_eq!(state(&b), (false, true));
    row(&mut b, 0);
    assert_eq!(state(&b), (true, false));

    let mut b = app(1, "ochrona", SCREENS[0]);
    until(&mut b, "Wyłącz automat");
    frames(&mut b, 3);
    let pumps = b.run.as_ref().unwrap().plant.pumps.iter().map(|p| p.on).collect::<Vec<_>>();
    act(&mut b);
    frames(&mut b, 3);
    assert_eq!(state(&b), (false, false));
    // Pod automatem sa dalej pompy, a nie nowy przelacznik.
    row(&mut b, 1);
    assert!(state(&b) == (false, false) && b.run.as_ref().unwrap().plant.pumps.iter().map(|p| p.on).collect::<Vec<_>>() != pumps);
}

const SHIP: [&str; 5] = ["Zbuduj silnik statku", "Turbopompa bez prądu", "Zacięty bęben i zawór", "Wyciek wodoru w kosmosie", "Nie grzej za szybko"];

/// Krotkie czekanie w dalszych lekcjach o silniku statku.
#[test]
fn w_lekcjach_o_statku_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in SHIP { t.spawn(move || clocked(name)); });
}

/// Kazda liczba z dalszych lekcji o silniku statku zgadza sie z modelem.
#[test]
fn lekcje_o_statku_mowia_prawde() {
    use elektrownia::plan::{Fuel, Plan};
    use elektrownia::plant::rocket::LEAK;
    use elektrownia::plant::{Plant as P, Trip};
    type Fact = (usize, &'static str, &'static str, fn(&P) -> bool);
    fn new() -> P { Plan::preset(Fuel::Rocket).check().plant().unwrap() }
    /// Silnik po minucie lotu, gdy wszystko sie ustalilo.
    fn calm() -> P { let mut p = new(); p.run(60.0); p }
    fn c(k: f64) -> f64 { k - 273.15 }
    fn part(p: &P) -> f64 { LEAK / (LEAK + p.rocket.flow) }
    /// Dokad doleci statek: pelnym ciagiem albo slabszym, z dziura albo bez.
    fn gain(target: f64, leak: bool) -> f64 {
        let mut p = new();
        p.target = target;
        if leak { p.fail_pipe() }
        while p.scram.is_none() { p.run(10.0) }
        assert!(matches!(p.scram, Some((Trip::Empty, _))));
        p.rocket.gained / 1000.0
    }
    let facts: Vec<Fact> = vec![
        (0, "Zapamiętaj ciąg", "73 kN. Tyle na Ziemi waży ponad siedem ton", |p| (72.5..73.5).contains(&p.rocket.thrust) && p.rocket.thrust / 9.81 > 7.0),
        (0, "Porównaj z poprzednim lotem", "tak samo gorące, a impuls właściwy się nie zmienił", |p| { let q = calm(); (p.rocket.peak - q.rocket.peak).abs() < 5.0 && (p.rocket.isp - 877.0).abs() < 3.0 && p.scram.is_none() }),
        (1, "Uruchom silnik", "8,5 kg", |p| (8.45..8.55).contains(&p.rocket.flow)),
        (1, "Znajdź gaz dla turbiny", "ok. -20 °C", |p| (-26.0..-14.0).contains(&c(p.rocket.drive))),
        (1, "Znajdź, co zmniejszyło moc", "Bębny ani drgnęły, a moc spadła o ok. jedną trzecią", |p| (0.6..0.72).contains(&(p.power() / 363.0)) && (p.rocket.drums[2] - p.rocket.want).abs() < 0.1),
        (1, "Znajdź resztkę wodoru", "0,4 kg wodoru na sekundę, 20 razy mniej", |p| (0.36..0.45).contains(&p.rocket.flow) && (18.5..21.5).contains(&(8.5 / p.rocket.flow)) && matches!(p.scram, Some((Trip::Flow, _)))),
        (1, "Policz straty", "kilka procent prętów", |p| (0.02..0.08).contains(&p.rocket.cracks) && p.rocket.slag == 0.0),
        (1, "Zobacz, na co był ten pośpiech", "prawie się nie kręciła", |p| p.rocket.pump < 0.1 && p.rocket.wet() > 0.9),
        (2, "Sprawdź, co zrobił automat", "ok. 40 °C chłodniejszy", |p| (33.0..47.0).contains(&(calm().rocket.chamber - p.rocket.chamber)) && (3.0..9.0).contains(&(calm().rocket.drums[2] - p.rocket.drums[2])) && p.rocket.drums[0] > 175.0 && p.rocket.thrust > 0.96 * 73.0),
        (2, "Sprawdź zapas", "głęboko poniżej zera", |p| p.rho < -0.02 && p.rocket.jam.is_some()),
        (2, "Uratuj rdzeń", "Za kilkadziesiąt sekund zacznie się topić", |p| { let mut q = p.clone(); let t = q.time; while q.rocket.slag == 0.0 { q.run(1.0) } println!("topi sie po {:.0} s", q.time - t); (25.0..80.0).contains(&(q.time - t)) }),
        (2, "Porównaj obie awarie", "ponad 2680 °C", |p| c(p.rocket.top) > 2680.0 && p.rocket.slag == 0.0 && (0.005..0.05).contains(&p.rocket.cracks)),
        (3, "Uruchom silnik", "20 ton wodoru. Wystarczy na ponad pół godziny", |p| (19_500.0..20_500.0).contains(&p.rocket.tank) && 0.95 * p.rocket.tank / p.rocket.flow > 1800.0),
        (3, "Zobacz, czego nie widać", "co czwarty kilogram", |p| (0.23..0.28).contains(&part(p)) && p.rocket.thrust > 72.5),
        (3, "Sprawdź, czy to pomogło", "prawie połowa", |p| (0.42..0.5).contains(&part(p))),
        (3, "Policz, ile kosztowało chłodzenie", "większość zapasu ocalała", |p| p.rocket.tank > 10_000.0 && c(p.rocket.peak) < 330.0 && p.rocket.slag == 0.0),
        (3, "Oceń zapas", "Została tona", |p| (900.0..1050.0).contains(&p.rocket.tank)),
        (3, "Patrz na rdzeń bez wodoru", "niecałe pięć minut", |p| { let Some((_, at)) = p.scram else { return false }; println!("zbiornik pusty po {:.0} s", p.time - at); (240.0..345.0).contains(&(p.time - at)) }),
        (3, "Zobacz koniec tego lotu", "ponad 1600 °C. Do stopienia trochę zabrakło", |p| { let mut q = p.clone(); q.run(20_000.0); c(p.rocket.peak) > 1600.0 && q.rocket.slag == 0.0 && !q.reset() }),
        (4, "Zapamiętaj tę liczbę", "przekroczyło 80 °C na sekundę", |p| (80.0..95.0).contains(&p.rocket.haste) && p.scram.is_none()),
        (4, "Policz straty", "ok. 7% paliwa", |p| (0.06..0.08).contains(&p.rocket.cracks) && matches!(p.scram, Some((Trip::Flow, _)))),
        (4, "Porównaj obie próby", "Prawie nic nie popękało", |p| p.rocket.cracks < 0.021 && p.scram.is_some()),
        (4, "Sprawdź paliwo", "nie pękł ani jeden pręt", |p| p.rocket.cracks == 0.0 && p.scram.is_none()),
    ];
    let says = |n: usize, step: &str, words: &str| assert!(COURSES[called(SHIP[n])].steps.iter().any(|s| s.title == step && s.text.contains(words)), "{step}: nie ma {words}");
    let mut bots: Vec<_> = (0..SHIP.len()).map(|n| Some(app(called(SHIP[n]), "prawda-statek", SCREENS[0]))).collect();
    std::thread::scope(|t| {
        for (n, b) in bots.iter_mut().enumerate() {
            let (mut b, facts) = (b.take().unwrap(), &facts);
            t.spawn(move || for (_, step, words, right) in facts.iter().filter(|f| f.0 == n) {
                says(n, step, words);
                // Pierwszy krok konczy sie startem, wiec liczby sprawdza sie zaraz po nim.
                if *step == "Uruchom silnik" { while title(&b) == *step { act(&mut b); frames(&mut b, 10) } } else { until(&mut b, step) }
                let p = plant(&mut b).clone();
                let r = &p.rocket;
                assert!(right(&p), "{step}: {words}: moc {:.0}, ciag {:.1}, przeplyw {:.2}, gaz {:.0}, przed turbina {:.0}, paliwo {:.0} (bylo {:.0}), bebny {:.1}, zbiornik {:.0}, pekniecia {:.3}, tempo {:.0}, {:?}", p.power(), r.thrust, r.flow, c(r.chamber), c(r.drive), c(r.peak), c(r.top), r.drums[2], r.tank, r.cracks, r.haste, p.scram);
            });
        }
        // Pompa na 50% i ta, ktora przestaje ostrzegac.
        t.spawn(move || {
            says(0, "Porównaj z poprzednim lotem", "przy pompie na 50% o ponad 40%");
            says(0, "Przywróć pompę", "co najmniej 100%");
            let with = |v: f32| { let mut p = Plan::preset(Fuel::Rocket); p.items.iter_mut().filter(|i| i.kind == Kind::Turbopump).for_each(|i| i.power = v); p.check() };
            let warns = |v: f32| with(v).notes.iter().any(|n| n.1.starts_with("Turbopompa jest za słaba"));
            assert!(warns(0.9) && !warns(1.0) && !warns(1.1));
            for v in [0.4, 0.5, 0.6] {
                let mut p = with(v).plant().unwrap();
                p.run(65.0);
                assert!(p.scram.is_none() && p.rocket.cracks < 0.005 && p.rocket.thrust < 0.7 * 73.0 && (p.rocket.thrust < 0.6 * 73.0 || v > 0.5), "{v}: {}", p.rocket.thrust);
            }
        });
        // Kazdy gaz, ktory lekcja przyjmuje, zalicza krok i daje spadek o ok. jedna trzecia.
        t.spawn(|| for v in [0.35, 0.4, 0.45] {
            let mut p = new();
            (p.auto, p.guard) = (false, false);
            p.rocket.throttle = v;
            while p.rocket.flow >= 6.4 { p.run(1.0); assert!(p.time < 60.0, "{v}: {}", p.rocket.flow) }
            assert!((0.6..0.72).contains(&(p.power() / 363.0)), "{v}: {}", p.power());
        });
        // Pompa psuje sie po dlugim spokojnym locie: najpierw ponad 2680 stopni, potem stygnie.
        t.spawn(move || {
            says(1, "Policz straty", "na początku paliwo miało ponad 2680 °C");
            let mut p = new();
            p.run(30.0);
            p.fail_pump();
            let mut hot = 0.0;
            for _ in 0..6000 { p.run(0.1); if c(p.rocket.peak) > 2680.0 { hot += 0.1 } }
            println!("powyzej 2680: {hot:.0} s, najwiecej {:.0}", c(p.rocket.top));
            assert!((20.0..40.0).contains(&hot) && p.rocket.slag == 0.0 && (0.02..0.08).contains(&p.rocket.cracks));
        });
        // Rury stygna tak samo szybko z wlaczona pompa i bez niej.
        t.spawn(move || {
            says(1, "Zobacz, na co był ten pośpiech", "tak samo szybko");
            let cool = |spin: bool| { let mut p = new(); p.cool_down(); p.open_tank(true); if spin { p.spin_up(true) } while p.rocket.wet() < 0.9 { p.run(0.1) } p.time };
            let (with, without) = (cool(true), cool(false));
            println!("rury zimne po {with:.1} i {without:.1} s");
            assert!((with - without).abs() < 0.1 * without);
        });
        // Zaciety zawor topi rdzen w minute.
        t.spawn(|| {
            assert!(COURSES[called(SHIP[2])].about.contains("w minutę topi rdzeń"));
            let mut p = new();
            p.run(30.0);
            p.fail_valve();
            while p.rocket.slag == 0.0 { p.run(0.5) }
            assert!((50.0..70.0).contains(&(p.time - 30.0)), "{}", p.time);
        });
        // Ile predkosci zyska statek.
        t.spawn(move || {
            let step = "Sprawdź, czy to pomogło";
            let all = [(0.4, true, 3.2, "ok. 3,2 km/s"), (1.0, true, 4.4, "ok. 4,4 km/s"), (1.0, false, 6.0, "ok. 6 km/s")];
            for (target, leak, v, words) in all {
                says(3, step, words);
                let now = gain(target, leak);
                println!("ciag {target}, dziura {leak}: {now:.2} km/s");
                assert!((now - v).abs() < 0.1, "{now}");
            }
        });
        // Chlodzenie z dziura: ile ucieka, a ile chlodzi; potem lot do konca.
        t.spawn(move || {
            says(3, "Policz, ile kosztowało chłodzenie", "cztery razy więcej");
            says(3, "Poczekaj, aż zawór się zamknie", "poniżej 330 °C");
            let mut p = new();
            p.fail_pipe();
            p.run(120.0);
            p.trip(Trip::Manual);
            let was = (p.rocket.tank, p.rocket.spilled);
            while p.rocket.valve > 0.0 { p.run(1.0); assert!(p.rocket.valve > 0.95 || p.rocket.peak < 603.2) }
            let hole = p.rocket.spilled - was.1;
            let core = was.0 - p.rocket.tank - hole;
            println!("dziura {hole:.0} kg, rdzen {core:.0} kg");
            assert!((3.3..4.7).contains(&(hole / core)));
            says(3, "Oceń zapas", "Bez dziury by wystarczyła");
            says(3, "Zobacz koniec tego lotu", "ok. 840 °C");
            says(3, "Patrz na rdzeń bez wodoru", "niecałe pięć minut");
            let mut p = new();
            while p.scram.is_none() { p.run(10.0) }
            p.run(20_000.0);
            assert!(p.rocket.slag == 0.0 && p.rocket.tank > 0.0 && p.rocket.peak < 1100.0);
            let mut p = new();
            p.fail_pipe();
            while p.scram.is_none() { p.run(10.0) }
            let from = p.time;
            while p.rocket.tank > 0.0 { p.run(1.0) }
            assert!((240.0..300.0).contains(&(p.time - from)), "{}", p.time - from);
            let mut low = f64::MAX;
            for _ in 0..600 { p.run(1.0); low = low.min(c(p.rocket.peak)) }
            assert!((820.0..860.0).contains(&low), "{low}");
        });
        // Rozruch: spokojny trwa dwie i pol minuty, a na wyscigi peka w niecale dziesiec sekund.
        t.spawn(move || {
            says(4, "Uruchom silnik", "ok. dwóch i pół minuty");
            says(4, "Policz straty", "W niecałe dziesięć sekund");
            says(4, "Rozgrzej go spokojnie", "ok. 60 °C na sekundę");
            says(4, "Naciśnij SCRAM", "w ok. sekundę");
            let start = |hasty: bool| { let mut p = new(); p.cool_down(); p.rocket.hasty = hasty; p.open_tank(true); p.run(20.0); p.spin_up(true); p };
            let mut p = start(false);
            let mut most = 0.0f64;
            while p.starting {
                p.run(1.0);
                most = most.max(p.rocket.haste);
            }
            println!("spokojnie {:.0} s, tempo do {most:.0}", p.time);
            assert!((135.0..165.0).contains(&p.time) && (55.0..63.0).contains(&most));
            let mut p = start(true);
            while p.rocket.haste <= 80.0 { p.run(0.1) }
            let (from, mut mine) = (p.time, p.clone());
            while p.scram.is_none() { p.run(0.1) }
            assert!((5.0..10.0).contains(&(p.time - from)), "{}", p.time - from);
            mine.trip(Trip::Manual);
            let from = mine.time;
            while mine.rocket.drums[2] > 5.0 { mine.run(0.05) }
            println!("bebny {:.2} s", mine.time - from);
            assert!((0.5..1.4).contains(&(mine.time - from)));
        });
    });
}

/// Pomylki w dalszych lekcjach o silniku statku: kazda dostaje wyjasnienie, a lekcje da sie dokonczyc.
#[test]
fn lekcje_o_statku_wybaczaja_pomylki() {
    use elektrownia::plant::{Plant as P, Trip};
    type Prank = fn(&mut P);
    let auto: Prank = |p| p.auto = false;
    let close: Prank = |p| p.open_tank(false);
    let halt: Prank = |p| p.spin_up(false);
    let stop: Prank = |p| p.trip(Trip::Manual);
    let (pump, valve, drum, hole): (Prank, Prank, Prank, Prank) = (|p| p.fail_pump(), |p| p.fail_valve(), |p| p.fail_drum(), |p| p.fail_pipe());
    let long: Prank = |p| p.run(1200.0);
    let list: Vec<(usize, &str, Prank)> = vec![
        (0, "Patrz na ciąg i paliwo", auto), (0, "Patrz na ciąg i paliwo", close), (0, "Patrz na ciąg i paliwo", pump), (0, "Patrz na ciąg i paliwo", stop), (0, "Porównaj z poprzednim lotem", valve),
        (1, "Wyłącz automat", drum), (1, "Przymknij gaz do turbiny", |p| p.rocket.want = 60.0), (1, "Przymknij gaz do turbiny", |p| p.rocket.want = 170.0), (1, "Patrz na moc", close), (1, "Patrz na moc", halt), (1, "Patrz na moc", stop), (1, "Patrz na moc", |p| p.auto = true),
        (1, "Poczekaj na pełny przepływ", hole), (1, "Zatrzymaj pompę", auto), (1, "Zatrzymaj pompę", stop), (1, "Zatrzymaj pompę", valve), (1, "Patrz na przepływ", pump), (1, "Patrz na przepływ", valve), (1, "Poczekaj, aż rdzeń ostygnie", auto), (1, "Poczekaj, aż rdzeń ostygnie", valve), (1, "Poczekaj, aż rdzeń ostygnie", pump), (1, "Poczekaj, aż rdzeń ostygnie", |p| { p.fail_valve(); p.run(3600.0) }),
        (1, "Od razu włącz pompę", |p| p.open_tank(true)), (1, "Od razu włącz pompę", |p| { p.open_tank(true); p.run(40.0) }), (1, "Otwórz zawór wodoru", halt), (1, "Patrz na obroty", close), (1, "Patrz na obroty", |p| p.rocket.hasty = true), (1, "Patrz, jak pompa się rozpędza", pump), (1, "Patrz, jak pompa się rozpędza", stop), (1, "Patrz, jak pompa się rozpędza", halt),
        (2, "Zatnij bęben", auto), (2, "Zatnij bęben", pump), (2, "Patrz na resztę bębnów", drum), (2, "Patrz na resztę bębnów", stop), (2, "Wyłącz silnik", drum), (2, "Patrz na moc", auto), (2, "Patrz na moc", drum), (2, "Zatnij zawór", close), (2, "Zatnij zawór", halt), (2, "Zatnij zawór", drum), (2, "Patrz na paliwo", valve), (2, "Patrz na paliwo", |p| p.run(400.0)),
        (2, "Uratuj rdzeń", |p| p.run(200.0)), (2, "Uratuj rdzeń", auto), (2, "Poczekaj, aż rdzeń ostygnie", valve), (2, "Poczekaj, aż rdzeń ostygnie", pump), (2, "Poczekaj, aż rdzeń ostygnie", hole),
        (3, "Przebij rurę", pump), (3, "Patrz na oba strumienie", hole), (3, "Patrz na oba strumienie", close), (3, "Patrz na oba strumienie", stop), (3, "Spróbuj oszczędzać", auto), (3, "Poczekaj, aż pompa zwolni", |p| p.target = 1.0), (3, "Poczekaj, aż pompa zwolni", |p| p.target = 0.7), (3, "Poczekaj, aż pompa zwolni", long), (3, "Uratuj wodór", hole), (3, "Uratuj wodór", |p| p.run(5000.0)),
        (3, "Poczekaj, aż zawór się zamknie", hole), (3, "Poczekaj, aż zawór się zamknie", auto), (3, "Poczekaj, aż zawór się zamknie", valve), (3, "Poczekaj, aż zawór się zamknie", pump), (3, "Leć, aż silnik się wyłączy", hole), (3, "Leć, aż silnik się wyłączy", stop), (3, "Leć, aż silnik się wyłączy", auto), (3, "Leć, aż silnik się wyłączy", |p| p.target = 0.4),
        (3, "Patrz na zbiornik", hole), (3, "Patrz na zbiornik", auto), (3, "Patrz na zbiornik", valve), (3, "Patrz na rdzeń bez wodoru", hole), (3, "Patrz na rdzeń bez wodoru", auto),
        (4, "Patrz na tempo grzania", |p| p.rocket.hasty = false), (4, "Patrz na tempo grzania", stop), (4, "Patrz na tempo grzania", auto), (4, "Patrz na tempo grzania", halt), (4, "Zobacz, co zrobi automat", |p| p.rocket.hasty = false), (4, "Zobacz, co zrobi automat", auto), (4, "Czekaj na 80 °C na sekundę", |p| p.run(60.0)), (4, "Czekaj na 80 °C na sekundę", close),
        (4, "Naciśnij SCRAM", |p| p.run(4.0)), (4, "Naciśnij SCRAM", |p| p.run(60.0)), (4, "Rozgrzej go spokojnie", |p| p.rocket.hasty = true), (4, "Rozgrzej go spokojnie", auto), (4, "Rozgrzej go spokojnie", halt), (4, "Rozgrzej go spokojnie", stop), (4, "Rozgrzej go spokojnie", close),
    ];
    let next = std::sync::atomic::AtomicUsize::new(0);
    let bad = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|t| for _ in 0..4 {
        t.spawn(|| loop {
            let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let Some(&(c, step, prank)) = list.get(n) else { break };
            let what = format!("{}, {step}, psota {n}", SHIP[c]);
            let run = std::panic::catch_unwind(|| {
                let mut b = app(called(SHIP[c]), &format!("statek-psota-{n}"), SCREENS[n % 2]);
                until(&mut b, step);
                prank(plant(&mut b));
                finish(&mut b, &what);
            });
            if run.is_err() { bad.lock().unwrap().push(what) }
        });
    });
    assert!(bad.lock().unwrap().is_empty(), "{:#?}", bad.lock().unwrap());

    // Budowa: usunieta czesc, zla pompa, start za wczesnie i powrot do projektu.
    for s in &SCREENS[..2] {
        let mut b = app(called(SHIP[0]), &format!("statek-budowa-{}", s.0), *s);
        until(&mut b, "Daj turbinie gaz");
        let id = b.plan.first(Kind::Nozzle).unwrap().id;
        b.plan.remove(id);
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Postaw dyszę");
        until(&mut b, "Osłab pompę");
        // Start bez zmiany pompy pokazalby to samo co przedtem.
        b.start();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Osłab pompę");
        mend(&mut b);
        until(&mut b, "Patrz na ciąg i paliwo");
        b.run = None;
        frames(&mut b, 3);
        until(&mut b, "Uruchom swój silnik");
        // Znowu za slaba pompa.
        b.plan.items.iter_mut().filter(|i| i.kind == Kind::Turbopump).for_each(|i| i.power = 0.5);
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Przywróć pompę");
        finish(&mut b, s.0);
    }
}

const VACUUM: &str = "Dwie rury, jedna próżnia";

/// Krotkie czekanie w lekcji o dwoch rurach przy skraplaczu.
#[test]
fn w_lekcji_o_dwoch_rurach_nie_czeka_sie_dlugo() {
    clocked(VACUUM);
}

/// Sprawdza, ze krok zawiera te slowa, a elektrownia w nim robi to, o czym mowia.
fn honest(name: &'static str, facts: &'static [(&'static str, &'static str, fn(&elektrownia::plant::Plant) -> bool)]) {
    std::thread::scope(|t| for (n, &(step, words, ok)) in facts.iter().enumerate() {
        t.spawn(move || {
            let mut b = app(called(name), &format!("prawda-{}-{n}", called(name)), SCREENS[0]);
            until(&mut b, step);
            assert!(b.lesson.as_ref().unwrap().step().unwrap().text.contains(words), "{step}: nie ma {words}");
            let p = plant(&mut b);
            assert!(ok(p), "{name}: {step}: {words}: t {} moc {} szczyt {} skraplacz {} woda {} bare {} bar {:?} para {} dawki {:?} stabilizator {} wezly {} scram {:?} bor {} dni {} {:?}", p.time, p.power(), p.peak, p.back(), p.level(), p.bare(), (p.pressure(), p.vessel.s.p), p.vent, (p.dose.inside, p.dose.outside), p.primary.level, p.knots, p.scram, p.boron, p.left(), p.events);
        });
    });
}
/// Psoty w lekcji: kazda da sie naprawic tym, co podswietla karta.
fn forgiven(name: &'static str, list: &'static [(&'static str, fn(&mut Bot))]) {
    std::thread::scope(|t| for (n, &(step, prank)) in list.iter().enumerate() {
        t.spawn(move || for s in &SCREENS[..2] {
            let mut b = app(called(name), &format!("psota-{}-{n}-{}", called(name), s.0), *s);
            until(&mut b, step);
            prank(&mut b);
            frames(&mut b, 3);
            finish(&mut b, &format!("{} {name}, {step}, psota {n}", s.0));
            assert!(COURSES[called(name)].rough || plant(&mut b).melted() < 0.01);
        });
    });
}
fn between(p: &elektrownia::plant::Plant, from: &str, to: &str) -> f64 {
    let at = |n: &str| p.events.iter().rev().find(|e| e.1.starts_with(n)).unwrap_or_else(|| panic!("nie bylo: {n}")).0;
    at(to) - at(from)
}

/// Obie rury zabieraja proznie, ale kazda w innym czasie i z innego powodu. Liczby z tekstow sa z modelu.
#[test]
fn lekcja_o_dwoch_rurach_mowi_prawde() {
    use elektrownia::plant::Trip;
    honest(VACUUM, &[
        ("Znajdź powód", "pół minuty", |p| (28.0..36.0).contains(&between(p, "Pęka rura", "Utrata próżni")) && p.cooling == 0.0 && !p.air_leak),
        ("Rozerwij rurę za turbiną", "12 kPa", |p| (0.115..0.125).contains(&p.back())),
        ("Zobacz, kto zepsuł próżnię", "trzy razy szybciej", |p| (10.0..12.0).contains(&between(p, "Pęka rura", "Utrata próżni")) && p.cooling > 0.99 && p.air_leak && p.leak == 0.0 && p.dose.outside < 0.11),
        ("Znajdź parę", "Ciśnienie urosło", |p| p.scram.unwrap().0 == Trip::Pressure && p.bare() == 0.0 && p.dose.outside < 0.11),
        // Basen w obudowie: woda ze zbiornika tam trafia, wiec go przybywa.
        ("Znajdź parę", "do basenu z wodą", |p| { let was = p.pool_mass; let mut p = p.clone(); p.run(600.0); p.pool_mass > was && p.vent == 0.0 && p.dose.outside < 0.11 && p.bare() == 0.0 }),
        ("Policz straty", "do 60%", |p| (0.57..0.63).contains(&(p.power() / p.spec.rated)) && p.scram.is_none()),
        ("Policz straty", "ponad 600 kg", |p| (600.0..660.0).contains(&p.vent) && p.dose.outside < 0.11),
        ("Policz straty", "siedem minut", |p| { let mut p = p.clone(); while p.scram.is_none() { p.run(5.0) } (6.5..7.5).contains(&(between(&p, "Pęka rura", "Skraplacz jest prawie pusty") / 60.0)) }),
        ("Oszczędź wodę", "wytwornica nie odbierze", |p| { let mut p = p.clone(); p.run(1500.0); p.scram.unwrap().0 != Trip::Manual && p.level() < 0.1 }),
        ("Porównaj obie elektrownie", "ok. 20 kg", |p| (17.0..23.0).contains(&p.vent) && p.level() > 8.5),
        // Skraplacz ma zapas na prawie cztery godziny.
        ("Porównaj obie elektrownie", "20 kg", |p| { let mut p = p.clone(); p.run(3.5 * 3600.0); p.level() > 8.5 && p.bare() == 0.0 }),
    ]);
    // Podpowiedz: 30 razy mniej pary. Koniec: 37 ton na minute.
    assert!(COURSES[called(VACUUM)].end.contains("37 ton"));
    let mut b = typ(VACUUM, "para", 0);
    until(&mut b, "Oszczędź wodę");
    let was = plant(&mut b).vent;
    until(&mut b, "Porównaj obie elektrownie");
    let now = plant(&mut b).vent;
    assert!((27.0..36.0).contains(&(was / now)) && (36.0..39.0).contains(&(0.06 * was)), "{was} {now}");
}

/// Wylaczony za wczesnie reaktor, cofnieta awaria i czekanie na automat: karta zawsze mowi, co dalej.
#[test]
fn lekcja_o_dwoch_rurach_wybacza_pomylki() {
    use elektrownia::plant::Trip;
    forgiven(VACUUM, &[
        ("Wybierz awarię", |b| plant(b).trip(Trip::Manual)),
        ("Rozerwij rurę z zimną wodą", |b| b.breaking = false),
        ("Patrz na próżnię", |b| plant(b).trip(Trip::Manual)),
        ("Patrz na próżnię", |b| plant(b).stop_turbine("Turbina odcięta ręcznie")),
        ("Patrz na próżnię", |b| plant(b).auto = false),
        ("Patrz na próżnię", |b| b.start()),
        ("Porównaj z poprzednią rurą", |b| plant(b).trip(Trip::Manual)),
        ("Patrz na reaktor", |b| plant(b).trip(Trip::Manual)),
        ("Patrz na reaktor", |b| plant(b).auto = false),
        ("Przejdź do drugiej elektrowni", |b| plant(b).run(3600.0)),
        ("Wybierz awarię w PWR", |b| plant(b).trip(Trip::Manual)),
        ("Patrz na wytwornicę", |b| plant(b).trip(Trip::Manual)),
        ("Patrz na wytwornicę", |b| plant(b).cooling_set = 0.0),
        ("Oszczędź wodę", |b| plant(b).run(600.0)),
        ("Oszczędź wodę", |b| plant(b).blackout()),
        ("Poczekaj dziesięć minut", |b| plant(b).feed_on = false),
    ]);
}

const DARK_PAIR: &str = "Brak prądu: RBMK i okręt";

/// Krotkie czekanie w lekcji o braku pradu.
#[test]
fn w_lekcji_o_braku_pradu_nie_czeka_sie_dlugo() {
    clocked(DARK_PAIR);
}

/// RBMK bez automatu wybucha przed startem diesli, a okret przygasa sam, ale sie nie wylacza.
#[test]
fn lekcja_o_braku_pradu_mowi_prawde() {
    use elektrownia::plant::Plant;
    fn event(p: &Plant, n: &str) -> f64 { p.events.iter().rev().find(|e| e.1.starts_with(n)).unwrap_or_else(|| panic!("nie bylo: {n}")).0 }
    honest(DARK_PAIR, &[
        ("Odetnij prąd", "12 sekund", |p| { let mut p = p.clone(); p.auto = true; p.blackout(); p.run(14.0); (11.5..12.5).contains(&between(&p, "Brak prądu: stoją", "Ruszają generatory")) }),
        ("Zobacz, co rozpędziło reaktor", "sześciokrotnie", |p| (5.7..6.4).contains(&(p.peak / p.spec.rated)) && p.scram.is_none() && p.rods < 0.5 && (0.7..0.95).contains(&p.void)),
        ("Zobacz, co rozpędziło reaktor", "Diesle nie zdążyły", |p| (11.7..12.9).contains(&between(p, "Brak prądu: stoją", "Paliwo rozpryskuje"))),
        ("Odetnij prąd z automatem", "18 sekund", |p| { let mut p = p.clone(); p.blackout(); let t = p.time; while p.rods < 0.99 { p.run(0.1) } (17.0..18.6).contains(&(p.time - t)) }),
        // Moc spada, prawie staje, a potem znow spada; pary przez ten czas przybywa.
        ("Odetnij prąd z automatem", "Zgadnij", |p| { let mut p = p.clone(); p.blackout(); p.run(6.0); let (a, v) = (p.power(), p.void); p.run(3.0); let (b, w) = (p.power(), p.void); p.run(9.0); b > 0.95 * a && w > v + 0.05 && p.power() < 0.2 * b && !p.shattered }),
        ("Zobacz, kto wygrał", "Pręty jednak wygrały", |p| p.rods > 0.98 && p.power() < 0.12 * p.spec.rated && !p.shattered && p.peak < 1.05 * p.spec.rated && p.dose.outside < 0.11),
        ("Zobacz, co go przygasiło", "30 razy", |p| (27.0..36.0).contains(&(p.spec.rated / p.power())) && (0.45..0.55).contains(&p.rods) && p.scram.is_none() && p.primary.t > 309.0 && p.bare() == 0.0),
        ("Wyłącz go naprawdę", "moc rośnie", |p| { let was = p.neutrons; let mut p = p.clone(); let t = p.primary.t; p.run(20.0); p.neutrons > was && t < 302.0 && p.scram.is_none() && p.knots < 0.1 }),
        ("Porównaj oba reaktory", "ponad 20 minut", |p| p.time - event(p, "Brak prądu: stoją") > 1200.0 && p.melted() == 0.0 && p.knots > 10.0),
    ]);
    // Woda na okrecie grzeje sie, zanim moc spadnie.
    let mut b = typ(DARK_PAIR, "okret", 0);
    until(&mut b, "Odetnij prąd na okręcie");
    let mut p = plant(&mut b).clone();
    let (cold, was) = (p.primary.t, p.power());
    p.blackout();
    p.run(25.0);
    assert!(p.primary.t > cold + 10.0 && p.power() < 0.5 * was, "{cold} {} {}", p.primary.t, p.power());
}

/// Za wczesny SCRAM, automat wlaczony w zlej chwili, wylaczone diesle: karta zawsze mowi, co dalej.
#[test]
fn lekcja_o_braku_pradu_wybacza_pomylki() {
    use elektrownia::plant::{Source, Trip};
    forgiven(DARK_PAIR, &[
        ("Wyłącz automat", |b| plant(b).trip(Trip::Manual)),
        ("Wyłącz automat", |b| plant(b).blackout()),
        ("Odetnij prąd", |b| plant(b).trip(Trip::Manual)),
        ("Odetnij prąd", |b| plant(b).auto = true),
        ("Odetnij prąd", |b| plant(b).stop_turbine("Turbina odcięta ręcznie")),
        ("Patrz na moc i parę", |b| plant(b).trip(Trip::Manual)),
        ("Patrz na moc i parę", |b| plant(b).auto = true),
        ("Patrz na moc i parę", |b| plant(b).restore()),
        ("Patrz na moc i parę", |b| b.start()),
        ("Odetnij prąd z automatem", |b| plant(b).auto = false),
        ("Odetnij prąd z automatem", |b| { plant(b).auto = false; plant(b).blackout() }),
        ("Odetnij prąd z automatem", |b| plant(b).trip(Trip::Manual)),
        ("Patrz na wyścig", |b| plant(b).auto = false),
        ("Patrz na wyścig", |b| plant(b).restore()),
        ("Przejdź na okręt", |b| plant(b).run(3600.0)),
        ("Wyłącz automat na okręcie", |b| plant(b).trip(Trip::Manual)),
        ("Wyłącz automat na okręcie", |b| plant(b).blackout()),
        ("Odetnij prąd na okręcie", |b| plant(b).trip(Trip::Manual)),
        ("Poczekaj pięć minut", |b| plant(b).trip(Trip::Manual)),
        ("Poczekaj pięć minut", |b| plant(b).restore()),
        ("Poczekaj pięć minut", |b| plant(b).auto = true),
        ("Poczekaj, aż woda ostygnie", |b| plant(b).trip(Trip::Manual)),
        ("Poczekaj, aż woda ostygnie", |b| plant(b).backup.on[Source::Battery as usize] = false),
        ("Poczekaj, aż woda ostygnie", |b| plant(b).restore()),
        ("Wyłącz go naprawdę", |b| plant(b).run(3.0 * 3600.0)),
        ("Wyłącz go naprawdę", |b| plant(b).auto = true),
        ("Rusz dalej", |b| { plant(b).restore(); plant(b).run(8.0 * 3600.0) }),
        ("Rusz dalej", |b| plant(b).backup.on[Source::Battery as usize] = false),
        ("Rusz dalej", |b| b.start()),
    ]);
}

const DEEP: &str = "Okręt: kto zatrzyma śrubę";

/// Krotkie czekanie w lekcji o usterkach pod woda.
#[test]
fn w_lekcji_o_usterkach_okretu_nie_czeka_sie_dlugo() {
    clocked(DEEP);
}

/// Wyrwany pret i peknieta rurka na okrecie: liczby z tekstow sa z modelu.
#[test]
fn lekcja_o_usterkach_okretu_mowi_prawde() {
    use elektrownia::plant::{Plant, Trip};
    fn event(p: &Plant, n: &str) -> f64 { p.events.iter().rev().find(|e| e.1.starts_with(n)).unwrap_or_else(|| panic!("nie bylo: {n}")).0 }
    honest(DEEP, &[
        ("Wyrwij pręt", "ile czasu", |p| (24.5..25.5).contains(&p.knots) && p.auto),
        ("Zobacz, kto zdecydował", "dwóch setnych sekundy", |p| between(p, "Pręt wyrwany", "SCRAM: za duża moc") < 0.025 && (170.0..200.0).contains(&(p.time - event(p, "Pręt wyrwany"))) && p.knots < 0.5),
        ("Znajdź hamulec", "ponad sześciokrotnie", |p| (6.0..6.9).contains(&(p.peak / p.spec.rated)) && (1.37..1.46).contains(&(p.power() / p.spec.rated)) && p.knots > 25.0 && p.melted() == 0.0),
        // Rozgrzana woda, a nie prety: te stoja tam, gdzie staly.
        ("Znajdź hamulec", "rozgrzana woda", |p| p.primary.t > 317.0 && (0.45..0.55).contains(&p.rods)),
        ("Policz, ile zostało", "mniej niż 20%", |p| (0.1..0.2).contains(&p.primary.level) && (24.5..25.5).contains(&p.knots) && p.dose.outside < 0.2),
        ("Policz, ile zostało", "ok. pięć minut", |p| { let mut p = p.clone(); let t = p.time; while p.scram.is_none() { p.run(1.0) } (4.5..6.0).contains(&((p.time - t) / 60.0)) && p.scram.unwrap().0 == Trip::PressureLow }),
        // Wlaczony wtrysk znow podnosi cisnienie i wyciek.
        ("Zmniejsz wyciek", "zacznie je podnosić", |p| { let mut p = p.clone(); p.run(180.0); let was = p.seeping(); p.run(600.0); p.seeping() > 1.0 && was < 0.3 }),
        ("Porównaj obie usterki", "dziesięć razy", |p| (0.15..0.25).contains(&p.seeping()) && p.bare() == 0.0),
        ("Porównaj obie usterki", "dziesięć razy", |p| { let mut p = p.clone(); p.run(3600.0); p.seeping() < 0.2 && p.bare() == 0.0 && p.melted() == 0.0 }),
    ]);
    let mut b = typ(DEEP, "rurka", 0);
    until(&mut b, "Wyłącz reaktor");
    let was = plant(&mut b).seeping();
    until(&mut b, "Porównaj obie usterki");
    let now = plant(&mut b).seeping();
    assert!((8.0..12.0).contains(&(was / now)), "{was} {now}");
}

/// SCRAM za wczesnie, odlaczony wal, automat wylaczony nie w tym kroku, czekanie do konca zapasu.
#[test]
fn lekcja_o_usterkach_okretu_wybacza_pomylki() {
    use elektrownia::plant::Trip;
    forgiven(DEEP, &[
        ("Wyrwij pręt", |b| plant(b).auto = false),
        ("Wyrwij pręt", |b| { plant(b).auto = false; plant(b).eject(0.005) }),
        ("Wyrwij pręt", |b| plant(b).trip(Trip::Manual)),
        ("Zacznij od nowa", |b| plant(b).run(3600.0)),
        ("Wyłącz automat", |b| plant(b).trip(Trip::Manual)),
        ("Wyłącz automat", |b| plant(b).eject(0.005)),
        ("Wyrwij ten sam pręt", |b| plant(b).auto = true),
        ("Wyrwij ten sam pręt", |b| plant(b).stop_turbine("Wał odłączony: turbiny odcięte")),
        ("Płyń pięć minut", |b| plant(b).auto = true),
        ("Płyń pięć minut", |b| plant(b).trip(Trip::Manual)),
        ("Płyń pięć minut", |b| plant(b).stop_turbine("Wał odłączony: turbiny odcięte")),
        ("Płyń pięć minut", |b| b.start()),
        ("Przebij rurkę wytwornicy", |b| plant(b).trip(Trip::Manual)),
        ("Przebij rurkę wytwornicy", |b| plant(b).auto = false),
        ("Przebij rurkę wytwornicy", |b| plant(b).eject(0.005)),
        ("Płyń kwadrans", |b| plant(b).trip(Trip::Manual)),
        ("Płyń kwadrans", |b| { plant(b).auto = false; plant(b).eject(0.005) }),
        ("Płyń kwadrans", |b| plant(b).stop_turbine("Wał odłączony: turbiny odcięte")),
        ("Płyń kwadrans", |b| plant(b).run(1300.0)),
        ("Płyń kwadrans", |b| plant(b).injection_ok = false),
        ("Wyłącz reaktor", |b| plant(b).run(1300.0)),
        ("Wyłącz reaktor", |b| plant(b).stop_turbine("Wał odłączony: turbiny odcięte")),
        ("Zmniejsz wyciek", |b| plant(b).run(1800.0)),
        ("Zmniejsz wyciek", |b| { plant(b).bypass_auto = false; plant(b).bypass_set = 1.0 }),
        ("Zmniejsz wyciek", |b| plant(b).blackout()),
    ]);
}

const ACID: &str = "Wymiana paliwa w PWR";

/// Krotkie czekanie przy wymianie paliwa w PWR.
#[test]
fn w_lekcji_o_wymianie_w_pwr_nie_czeka_sie_dlugo() {
    clocked(ACID);
}

/// Bor w lekcji o wymianie paliwa: ile go jest na poczatku, po miesiacach pracy, przy otwartym i zamknietym reaktorze.
#[test]
fn lekcja_o_wymianie_w_pwr_mowi_prawde() {
    honest(ACID, &[
        ("Znajdź bor", "Prętów prawie nie ma", |p| p.rods < 0.2 && (790.0..810.0).contains(&p.boron)),
        ("Przeskocz miesiąc", "Zgadnij", |p| { let mut p = p.clone(); let (b, r) = (p.boron, p.rods); p.month(); p.boron < b - 60.0 && (p.rods - r).abs() < 0.03 }),
        ("Zobacz, co zniknęło", "dziewięć miesięcy", |p| (285.0..305.0).contains(&p.days) && p.boron < 1.0 && p.rods < 0.2),
        ("Zobacz, co zniknęło", "na tydzień", |p| (5.0..9.0).contains(&p.left())),
        ("Zobacz, ile jest boru", "2500 ppm", |p| (2490.0..2510.0).contains(&p.boron) && p.rods > 0.98 && p.outage),
        ("Policz zapas", "jeszcze trzy", |p| p.left() > 200.0),
        ("Porównaj bor", "ponad dwa razy więcej", |p| (1650.0..2400.0).contains(&p.boron) && !p.outage && p.left() > 200.0),
    ]);
    // Zapas otwartego rdzenia: w BWR trzymaja go same prety.
    let open = |name: &str, step: &str| { let mut b = typ(name, "zapas", 0); until(&mut b, step); plant(&mut b).clone() };
    let (pwr, bwr) = (open(ACID, "Zobacz, ile jest boru"), open("Wymiana paliwa", "Chwyć świeżą kasetę"));
    assert!(bwr.outage && bwr.boron == 0.0 && pwr.rho < 3.0 * bwr.rho && pwr.rho > 9.0 * bwr.rho, "{} {}", pwr.rho, bwr.rho);
    let mut b = typ(ACID, "czesci", 0);
    until(&mut b, "Odsłoń rdzeń");
    assert_eq!(hall(&mut b).parts.len(), 3);
}

/// Miesiace na zapas, bor nastawiony recznie, SCRAM i powrot do poczatku.
#[test]
fn lekcja_o_wymianie_w_pwr_wybacza_pomylki() {
    use elektrownia::plant::Trip;
    forgiven(ACID, &[
        ("Znajdź bor", |b| plant(b).trip(Trip::Manual)),
        ("Pokaż zużycie", |b| b.map = false),
        ("Przeskocz miesiąc", |b| plant(b).trip(Trip::Manual)),
        ("Przeskocz miesiąc", |b| for _ in 0..14 { plant(b).month(); }),
        ("Przeskocz miesiąc", |b| { plant(b).boron_auto = false; plant(b).boron_set = 2000.0; plant(b).run(600.0) }),
        ("Przeskocz miesiąc", |b| b.layer = 0),
        ("Zobacz, co zniknęło", |b| for _ in 0..3 { plant(b).month(); }),
        ("Otwórz wymianę paliwa", |b| plant(b).trip(Trip::Manual)),
        ("Otwórz wymianę paliwa", |b| b.start()),
        ("Otwórz reaktor", |b| plant(b).blackout()),
        ("Otwórz reaktor", |b| b.enter(false)),
        ("Zobacz, ile jest boru", |b| b.start()),
        ("Odsłoń rdzeń", |b| b.start()),
        ("Zamknij reaktor", |b| b.start()),
    ]);
}

/// Lekcje o wtrysku: zepsuta pompa, pusty zbiornik i pompa, ktora wciaga pare.
const DEAD: &str = "Wtrysk milczy";
const LAST: &str = "Gdy skończy się zapas wody";
const STEAM: &str = "Pompa, która wciąga parę";
#[test]
fn w_lekcjach_o_wtrysku_nie_czeka_sie_dlugo() {
    std::thread::scope(|t| for name in [DEAD, LAST, STEAM] { t.spawn(move || clocked(name)); });
}
/// PWR z peknieta rura i zepsutym wtryskiem: ekipa jedzie w te miejsca, za kazdym razem od razu po powrocie. Najwiekszy odsloniety kawalek rdzenia, najgoretsze paliwo i ile sie stopilo.
fn wrecked(crew: &[elektrownia::shift::Place], at: f64) -> (f64, f64, f64) {
    use elektrownia::shift::{Mishap, Place, Shift};
    let mut p = elektrownia::plan::Plan::preset(elektrownia::plan::Fuel::Pwr).check().plant().unwrap();
    let mut d = Shift::drill(p.electric, Place::Gauge).struck(Mishap::Rupture, 0.0);
    let (mut n, mut most) = (0, (0.0f64, 0.0f64));
    while p.time < 3600.0 {
        if p.time >= at && d.team.is_none() && n < crew.len() { d.send(crew[n], p.time); n += 1 }
        p.step();
        d.step(&mut p, 0.01);
        most = (most.0.max(p.bare()), most.1.max(p.dry));
    }
    (most.0, most.1, p.melted())
}
fn told(name: &str, step: &str, t: &str) {
    assert!(COURSES[called(name)].steps.iter().any(|s| s.title == step && s.text.contains(t)), "{step}: nie ma {t}");
}
/// Gra dalej klatka po klatce, dopoki trwa ten krok, i po kazdej pyta o cos elektrownie.
fn during(b: &mut Bot, step: &str, mut look: impl FnMut(&elektrownia::plant::Plant)) {
    until(b, step);
    act(b);
    while title(b) == step { frames(b, 1); look(plant(b)) }
}
/// Liczby z lekcji o zepsutej pompie wtrysku.
#[test]
fn zepsuta_pompa_wtrysku_mowi_prawde() {
    use elektrownia::order::cost;
    use elektrownia::shift::{Place::{Diesel, Injection}, CHECK};
    let mut b = app(called(DEAD), "wtrysk-prawda", SCREENS[0]);
    let starts = |p: &elektrownia::plant::Plant| p.events.iter().find(|e| e.1 == "Rusza wtrysk awaryjny").unwrap().0;
    until(&mut b, "Znajdź wtrysk na rysunku");
    assert_eq!(plant(&mut b).outlook(0), "gotowy");
    let first = b.plan.clone();
    until(&mut b, "Zapamiętaj ten widok");
    let from = post(&mut b).crisis.as_ref().unwrap().at;
    let p = plant(&mut b);
    told(DEAD, "Poczekaj na wtrysk", "ruszył po 20 sekundach");
    assert!(p.outlook(0) == "pracuje" && p.injection > 10.0 && (18.0..22.0).contains(&(starts(p) - from)), "{} {}", p.outlook(0), starts(p) - from);
    until(&mut b, "Znajdź przyczynę");
    let p = plant(&mut b);
    // Wszystko, co gracz sprawdza po kolei, jest dobre, tylko pompa nie.
    assert!(p.outlook(0) == "zepsuty" && p.injection == 0.0 && p.ac() && p.injection_ok && p.backup.lines[0].left == 1.0);
    let mut most = 0.0f64;
    during(&mut b, "Poczekaj na ekipę", |p| most = most.max(p.bare()));
    println!("odslonilo sie najwyzej {most:.3}");
    told(DEAD, "Zobacz, jak mało brakowało", "Czubek rdzenia zaczynał już z niej wystawać");
    assert!((0.02..0.2).contains(&most) && plant(&mut b).melted() == 0.0 && CHECK == 1200.0);
    told(DEAD, "Zobacz, jak mało brakowało", "ponad 2500 °C");
    let (wrong, slow) = (wrecked(&[Diesel, Injection], 45.0), wrecked(&[Injection], 900.0));
    println!("najpierw do diesla {wrong:?}, po 15 minutach {slow:?}");
    assert!(wrong.1 > 2500.0 && slow.0 > 0.5);
    until(&mut b, "Porównaj oba wtryski");
    let from = post(&mut b).crisis.as_ref().unwrap().at;
    told(DEAD, "Przejdź do drugiej elektrowni", "70 mln zł więcej");
    assert!((cost(&b.plan) - cost(&first) - 70.0).abs() < 0.5, "{} {}", cost(&b.plan), cost(&first));
    let p = plant(&mut b);
    assert!(starts(p) - from < 30.0 && p.outlook(0) == "zepsuty" && p.outlook(1) == "pracuje" && p.bare() == 0.0, "{} {}", p.outlook(0), p.outlook(1));
}
/// Liczby z lekcji o zapasie wody: godziny, tony i to, co robi pompa po oproznieniu zbiornika.
#[test]
fn zapas_wody_mowi_prawde() {
    use elektrownia::plant::{Plant, STOCK};
    let mut b = app(called(LAST), "zapas-prawda", SCREENS[0]);
    let hours = |p: &Plant| p.scram.map_or(0.0, |s| (p.time - s.1) / 3600.0);
    until(&mut b, "Wybierz awarię");
    let big = STOCK[0] * plant(&mut b).spec.rated / 1000.0;
    told(LAST, "Rozerwij rurę za pompą", "1440 ton");
    assert!((big - 1440.0).abs() < 1.0 && !plant(&mut b).spec.contained);
    let (mut most, mut half, mut four, mut now) = (0.0f64, 0.0, 1.0, 0.0);
    during(&mut b, "Patrz na zapas", |p| { most = most.max(p.bare()); (half, now) = (hours(p), p.bare()) });
    assert!(most > 0.1 && now == 0.0 && (2.0..2.5).contains(&half), "{most} {now} {half}");
    during(&mut b, "Poczekaj na dno", |p| if hours(p) < 4.0 { four = p.backup.lines[0].left });
    let all = hours(plant(&mut b));
    println!("RBMK: polowa po {half:.2} h, po 4 h zostalo {four:.2}, pusto po {all:.2} h");
    assert!(all - half > half && (4.7..5.0).contains(&all) && four < 0.25);
    let p = plant(&mut b);
    assert!(p.outlook(0) == "zasysa powietrze" && p.injection < 1.0 && p.backup.lines[0].on, "{} {}", p.outlook(0), p.injection);
    until(&mut b, "Pomyśl, gdzie jest ta woda");
    assert!(plant(&mut b).bare() > 0.3 && plant(&mut b).melted() == 0.0);
    until(&mut b, "Porównaj obie próby");
    let p = plant(&mut b);
    println!("oszczedzanie: po {:.2} h zostalo {:.2}", hours(p), p.backup.lines[0].left);
    assert!(p.backup.lines[0].left > 0.5 && hours(p) >= 4.0);
    until(&mut b, "Rozerwij rurę w obudowie");
    assert!((0.75..0.95).contains(&(STOCK[0] * plant(&mut b).spec.rated / 1000.0 / big)) && plant(&mut b).spec.contained);
    let mut most = 0.0f64;
    during(&mut b, "Poczekaj, aż zbiornik się opróżni", |p| most = most.max(p.bare()));
    let p = plant(&mut b);
    let was = p.pool_mass - p.spec.sump;
    assert!(p.outlook(0) == "bierze wodę z dna obudowy" && p.injection > 10.0 && !p.backup.lines[0].wet(), "{} {}", p.outlook(0), p.injection);
    during(&mut b, "Poczekaj jeszcze dwie godziny", |p| most = most.max(p.bare()));
    let p = plant(&mut b);
    let is = p.pool_mass - p.spec.sump;
    println!("PWR: pusto po {:.2} h, na dnie przybylo {:.0} t, dwie godziny pozniej {:.0} t", hours(p) - 2.0, was / 1000.0, is / 1000.0);
    assert!(most == 0.0 && (is / was - 1.0).abs() < 0.02 && was > 0.8 * STOCK[0] * p.spec.rated);
}
/// Co robi pompa obiegowa, gdy woda w obiegu wrze.
#[test]
fn pompa_wciagajaca_pare_mowi_prawde() {
    let mut b = app(called(STEAM), "para-prawda", SCREENS[0]);
    until(&mut b, "Znajdź powód");
    let p = plant(&mut b);
    println!("tloczy {:.2}, pary {:.2}", p.ring(), p.primary.void);
    assert!((0.5..0.6).contains(&p.ring()) && p.primary.boiling && p.bare() == 0.0 && p.scram.is_some());
    until(&mut b, "Patrz na rdzeń");
    let from = plant(&mut b).time;
    assert_eq!(plant(&mut b).bare(), 0.0);
    let mut hot = 0.0f64;
    during(&mut b, "Patrz na rdzeń", |p| hot = hot.max(p.dry));
    let p = plant(&mut b);
    println!("po {:.0} s odslonilo sie {:.2}", p.time - from, p.bare());
    told(STEAM, "Oceń ten ruch", "W niecałe dwie minuty odsłoniła się jedna trzecia");
    assert!(p.time - from < 120.0 && (0.3..0.4).contains(&p.bare()));
    until(&mut b, "Przywróć pompie całą siłę");
    assert!((0.4..0.6).contains(&plant(&mut b).ring()) && plant(&mut b).bare() == 0.0, "{}", plant(&mut b).ring());
    until(&mut b, "Zobacz, co ją naprawiło");
    let p = plant(&mut b);
    println!("na koncu tloczy {:.2}, pary {:.2}", p.ring(), p.primary.void);
    assert!(p.ring() > 0.97 && p.melted() == 0.0);
}
/// Pomylki w lekcjach o wtrysku: kazda dostaje wyjasnienie albo niczego nie psuje, a lekcje da sie dokonczyc.
#[test]
fn lekcje_o_wtrysku_wybaczaja_pomylki() {
    use elektrownia::plant::Trip;
    use elektrownia::shift::Place as Spot;
    type Prank = fn(&mut Bot);
    fn send(b: &mut Bot, to: Spot) { let now = plant(b).time; post(b).send(to, now) }
    fn late(b: &mut Bot, h: f64) { let h = plant(b).time / 3600.0 + h; later(b, h) }
    let list: Vec<(&str, &str, Prank, &str)> = vec![
        (DEAD, "Znajdź wtrysk na rysunku", |b| b.start(), ""),
        (DEAD, "Znajdź wtrysk na rysunku", |b| plant(b).trip(Trip::Manual), ""),
        (DEAD, "Patrz na pompę i zawór", |b| plant(b).injection_ok = false, "Wtrysk jest wyłączony"),
        (DEAD, "Patrz na pompę i zawór", |b| b.start(), ""),
        (DEAD, "Poczekaj na wtrysk", |b| plant(b).injection_ok = false, "Wtrysk jest wyłączony"),
        (DEAD, "Poczekaj na wtrysk", |b| send(b, Spot::Injection), ""),
        (DEAD, "Znajdź przyczynę", |b| send(b, Spot::Diesel), "diesel nie pomoże"),
        (DEAD, "Znajdź przyczynę", |b| plant(b).injection_ok = false, "Wtrysk jest wyłączony"),
        (DEAD, "Znajdź przyczynę", |b| plant(b).recirc_on = false, "Pompa obiegowa stoi"),
        (DEAD, "Znajdź przyczynę", |b| late(b, 0.3), "Minęło 15 minut"),
        (DEAD, "Znajdź przyczynę", |b| late(b, 0.8), "zaczął się topić"),
        (DEAD, "Znajdź przyczynę", |b| b.start(), ""),
        (DEAD, "Poczekaj na ekipę", |b| plant(b).recirc_on = false, "Pompa obiegowa stoi"),
        (DEAD, "Poczekaj na ekipę", |b| { plant(b).recirc_on = false; late(b, 0.3) }, ""),
        (DEAD, "Poczekaj na ekipę", |b| plant(b).injection_ok = false, "Wtrysk jest wyłączony"),
        (DEAD, "Poczekaj na ekipę", |b| (plant(b).bypass_auto, plant(b).bypass_set) = (false, 1.0), ""),
        (DEAD, "Tym razem tylko patrz", |b| plant(b).backup.spare_ok = false, "Drugi wtrysk jest wyłączony"),
        (DEAD, "Tym razem tylko patrz", |b| b.start(), ""),
        (DEAD, "Tym razem tylko patrz", |b| send(b, Spot::Injection), ""),
        (LAST, "Rozerwij rurę za pompą", |b| b.start(), ""),
        (LAST, "Patrz na zapas", |b| plant(b).injection_ok = false, "Wtrysk jest wyłączony"),
        (LAST, "Patrz na zapas", |b| (plant(b).bypass_auto, plant(b).bypass_set) = (false, 1.0), "Obejście jest już otwarte"),
        (LAST, "Poczekaj na dno", |b| plant(b).injection_ok = false, "Wtrysk jest wyłączony"),
        (LAST, "Patrz na rdzeń", |b| plant(b).run(8.0 * 3600.0), ""),
        (LAST, "Oszczędź wodę", |b| plant(b).run(3.0 * 3600.0), "Zostało mniej niż pół zbiornika"),
        (LAST, "Oszczędź wodę", |b| plant(b).run(720.0), ""),
        (LAST, "Oszczędź wodę", |b| { plant(b).injection_ok = false; plant(b).run(3.0 * 3600.0) }, "Coś się zepsuło"),
        (LAST, "Oszczędź wodę", |b| b.start(), ""),
        (LAST, "Rozerwij rurę w obudowie", |b| plant(b).trip(Trip::Manual), ""),
        (LAST, "Poczekaj, aż zbiornik się opróżni", |b| (plant(b).bypass_auto, plant(b).bypass_set) = (false, 1.0), "Obejście jest już otwarte"),
        (LAST, "Poczekaj, aż zbiornik się opróżni", |b| b.start(), ""),
        (LAST, "Poczekaj, aż zbiornik się opróżni", |b| b.a.run = None, ""),
        (LAST, "Poczekaj jeszcze dwie godziny", |b| plant(b).injection_ok = false, "Wtrysk jest wyłączony"),
        (STEAM, "Rozerwij rurę obiegu", |b| plant(b).injection_ok = true, ""),
        (STEAM, "Rozerwij rurę obiegu", |b| plant(b).recirc_on = false, ""),
        (STEAM, "Patrz na pompę", |b| plant(b).recirc_on = false, "Pompa obiegowa stoi"),
        (STEAM, "Patrz na pompę", |b| plant(b).injection_ok = true, ""),
        (STEAM, "Patrz na pompę", |b| plant(b).run(3600.0), "Coś się zepsuło"),
        (STEAM, "Wyłącz pompę", |b| plant(b).injection_ok = true, "Wtrysk dolewa wodę"),
        (STEAM, "Wyłącz pompę", |b| late(b, 0.5), ""),
        (STEAM, "Patrz na rdzeń", |b| plant(b).recirc_on = true, ""),
        (STEAM, "Patrz na rdzeń", |b| plant(b).injection_ok = true, "Wtrysk dolewa wodę"),
        (STEAM, "Włącz pompę", |b| late(b, 0.2), ""),
        (STEAM, "Włącz pompę", |b| plant(b).injection_ok = true, ""),
        (STEAM, "Poczekaj, aż woda wróci na rdzeń", |b| plant(b).recirc_on = false, ""),
        (STEAM, "Przywróć pompie całą siłę", |b| plant(b).recirc_on = false, "Pompa obiegowa stoi"),
        (STEAM, "Przywróć pompie całą siłę", |b| (plant(b).bypass_auto, plant(b).bypass_set) = (false, 1.0), ""),
        (STEAM, "Przywróć pompie całą siłę", |b| late(b, 0.8), ""),
        (STEAM, "Przywróć pompie całą siłę", |b| b.start(), ""),
    ];
    std::thread::scope(|t| {
        for (n, (name, step, prank, words)) in list.into_iter().enumerate() {
            t.spawn(move || {
                let s = SCREENS[n % 2];
                let mut b = app(called(name), &format!("wtrysk-psota-{n}"), s);
                until(&mut b, step);
                prank(&mut b);
                frames(&mut b, 30);
                let what = format!("{} {name}, {step}, psota {n}", s.0);
                println!("{what}: {} mowi {:?}", title(&b), said(&b));
                assert!(words.is_empty() || title(&b) == step && said(&b).contains(words), "{what}: {} mowi {:?}", title(&b), said(&b));
                clear(&b, &what);
                finish(&mut b, &what);
                assert!(plant(&mut b).melted() < 0.01, "{what}");
            });
        }
    });
}

const FORK: &str = "Rura odchodzi od rury";

/// Krotkie czekanie w lekcji o odnodze.
#[test]
fn w_lekcji_o_odnodze_nie_czeka_sie_dlugo() {
    clocked(FORK);
}

/// Para idzie najpierw tylko do turbiny, a po jej zatrzymaniu tylko odnoga. Bez odnogi reaktor by sie wylaczyl.
#[test]
fn lekcja_o_odnodze_mowi_prawde() {
    fn ways(p: &elektrownia::plant::Plant) -> [f64; 2] { [p.steam - p.around, p.around].map(|v| v / p.spec.steam) }
    honest(FORK, &[
        ("Zatrzymaj turbinę", "a w odnodze stoi", |p| { let [t, a] = ways(p); (0.95..1.05).contains(&t) && a == 0.0 && p.bypass_auto }),
        ("Zobacz, którędy idzie para", "skręca w odnogę", |p| { let [t, a] = ways(p); t < 0.001 && a > 0.3 && p.closed == 0.0 }),
        ("Zobacz, którędy idzie para", "pracuje słabiej, ale dalej pracuje", |p| { let mut p = p.clone(); p.run(1800.0); let [t, a] = ways(&p); let k = p.power() / p.spec.rated; p.scram.is_none() && (0.3..0.75).contains(&k) && t < 0.001 && a > 0.3 }),
        ("Zobacz, którędy idzie para", "wróci do reaktora", |p| { let mut p = p.clone(); p.run(600.0); (p.feed / p.around - 1.0).abs() < 0.1 }),
        // Zawor na rurze parowej przed rozgalezieniem odcina tez odnoge.
        ("Zobacz, którędy idzie para", "Do rozgałęzienia", |p| { let mut p = p.clone(); p.isolate = true; p.run(10.0); p.closed > 0.99 && p.around == 0.0 && p.cut == [true, false] }),
    ]);
    // Ta sama elektrownia bez odnogi.
    let mut b = typ(FORK, "bez", 0);
    b.start();
    let p = plant(&mut b);
    p.run(5.0);
    p.stop_turbine("Turbina odcięta ręcznie");
    p.run(60.0);
    assert!(p.scram.is_some_and(|s| s.0 != elektrownia::plant::Trip::Manual), "{:?}", p.events);
}

/// Polozenie rur na poczatku: gotowy BWR bez obejscia, a z niego tylko jedna rura do zrobienia.
#[test]
fn lekcja_o_odnodze_zaczyna_sie_bez_obejscia() {
    let b = typ(FORK, "poczatek", 0);
    let has = |r: Role| b.check.chains.iter().any(|c| c.role == r);
    assert!(!has(Role::Bypass) && has(Role::Main) && has(Role::Relief) && has(Role::Feed) && b.check.ready(), "{:?}", b.check.notes);
    assert!(b.plan.first(Kind::Joint).is_none());
    assert_eq!(b.check.chains.iter().find(|c| c.role == Role::Main).unwrap().pipes.len(), 2);
}

/// Zle klikniecia niczego nie buduja, a usunieta albo cofnieta odnoga wraca do swojego kroku.
#[test]
fn lekcja_o_odnodze_wybacza_pomylki() {
    let tap = |b: &mut Bot, p: [f32; 2]| { let p = place(b, p); click(b, p) };
    for s in &SCREENS {
        let mut b = typ(FORK, &format!("pomylki-{}", s.0), SCREENS.iter().position(|q| q.0 == s.0).unwrap());
        let before = b.plan.clone();
        let (at, end, _) = b.lesson.as_ref().unwrap().fork(&b.plan, &b.check).unwrap();
        let end = b.plan.end(end).unwrap().at;
        // Na telefonie palec siega daleko, wiec zle miejsca leza z dala od zaznaczonych.
        let water = b.plan.branch_at([400.0, 420.0], 5.0).unwrap();
        assert_eq!(b.check.role(b.plan.pipe_at(water, 2.0).unwrap().0).0, Role::Feed);
        // Zaworu i tak nie ma jeszcze gdzie wstawic, a rura od zbiornika to nie ta lekcja.
        b.tool = Tool::Pipe;
        frames(&mut b, 2);
        let vessel = b.plan.end((b.plan.first(Kind::Vessel).unwrap().id, 1)).unwrap().at;
        for p in [water, vessel, [240.0, 70.0], [900.0, 60.0]] {
            tap(&mut b, p);
            assert_eq!(b.plan, before, "{} {p:?}", s.0);
        }
        // Dobry poczatek, a potem zly koniec: rura z woda i pusty kawalek kartki.
        tap(&mut b, at);
        for p in [water, [900.0, 60.0]] {
            tap(&mut b, p);
            assert_eq!(b.plan, before, "{} {p:?}", s.0);
        }
        // Zaczeta rura czeka na dobry koniec.
        tap(&mut b, end);
        assert_eq!(title(&b), "Wstaw zawór na odnodze", "{} {:?}", s.0, b.check.notes);
        let done = b.plan.clone();
        // To samo od drugiego konca, z woda po drodze.
        b.plan = before.clone();
        b.check = b.plan.check();
        frames(&mut b, 2);
        assert_eq!(title(&b), "Poprowadź odnogę");
        b.tool = Tool::Pipe;
        for p in [end, water] { tap(&mut b, p) }
        assert_eq!(b.plan, before, "{}", s.0);
        tap(&mut b, at);
        assert_eq!(b.plan.items.len(), done.items.len());
        assert_eq!(title(&b), "Wstaw zawór na odnodze");
        // Usunieta odnoga: rozgalezienie znika i lekcja o nia prosi.
        let pipe = b.plan.pipes.iter().find(|q| b.check.role(q.id).0 == Role::Bypass).unwrap().id;
        b.plan.remove(pipe);
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Poprowadź odnogę");
        assert!(b.plan.first(Kind::Joint).is_none() && !slip(&b));
        until(&mut b, "Uruchom elektrownię");
        // Usuniety zawor, a potem samo rozgalezienie.
        let id = b.plan.items.iter().find(|i| i.kind == Kind::Valve && b.check.gear(i.id).0 == Role::Bypass).unwrap().id;
        b.plan.remove(id);
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Wstaw zawór na odnodze");
        until(&mut b, "Uruchom elektrownię");
        let id = b.plan.first(Kind::Joint).unwrap().id;
        b.plan.remove(id);
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Poprowadź odnogę");
        finish(&mut b, s.0);
        assert!(b.check.bypass && b.check.cut == [true, false]);
    }
    // Cofniecie klawiszem.
    let mut b = typ(FORK, "cofnij", 0);
    until(&mut b, "Wstaw zawór na odnodze");
    b.a.frame(&Input { mouse: [-1.0e6; 2], keys: vec![ctrl(Key::Z)], ..Default::default() }, b.w, b.h, 1.0 / 60.0);
    frames(&mut b, 3);
    assert_eq!(title(&b), "Poprowadź odnogę");
    finish(&mut b, "cofnij");
}

/// Zawor przesuniety pod sama turbine nie zostawia miejsca, a odnoga sprzed zaworu nie dalaby sie zamknac: karta mowi o jednym i o drugim.
#[test]
fn odnoga_musi_odchodzic_za_zaworem() {
    for s in 0..2 {
        let mut b = typ(FORK, &format!("zawor-{s}"), s);
        let id = b.plan.items.iter().find(|i| i.kind == Kind::Valve && b.check.gear(i.id).0 == Role::Main).unwrap().id;
        let was = b.plan.item(id).unwrap().at;
        b.plan.item_mut(id).unwrap().at[0] = 440.0;
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert!(slip(&b));
        b.plan.item_mut(id).unwrap().at = was;
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert!(!slip(&b));
        until(&mut b, "Uruchom elektrownię");
        let good = b.plan.clone();
        // Zawor przestawiony za rozgalezienie.
        b.plan.remove(id);
        let (pipe, seg) = b.plan.pipe_at([490.0, 70.0], 5.0).unwrap();
        b.plan.insert(Kind::Valve, [490.0, 70.0], pipe, seg);
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Poprowadź odnogę");
        assert!(slip(&b) && !b.check.cut[0]);
        b.plan = good;
        b.check = b.plan.check();
        frames(&mut b, 3);
        assert_eq!(title(&b), "Uruchom elektrownię");
        finish(&mut b, "zawor");
    }
}

/// Pomylki w czasie pracy: kazda da sie naprawic tym, co podswietla karta.
#[test]
fn lekcja_o_odnodze_wybacza_pomylki_w_czasie_pracy() {
    use elektrownia::plant::Trip;
    forgiven(FORK, &[
        ("Poprowadź odnogę", |b| b.start()),
        ("Wstaw zawór na odnodze", |b| b.start()),
        ("Zatrzymaj turbinę", |b| plant(b).trip(Trip::Manual)),
        ("Zatrzymaj turbinę", |b| plant(b).isolate = true),
        ("Zatrzymaj turbinę", |b| { plant(b).bypass_auto = false; plant(b).bypass_set = 0.0 }),
        ("Zatrzymaj turbinę", |b| { plant(b).bypass_auto = false; plant(b).bypass_set = 1.0 }),
        ("Zatrzymaj turbinę", |b| plant(b).run(3600.0)),
        ("Patrz na rozgałęzienie", |b| plant(b).trip(Trip::Manual)),
        ("Patrz na rozgałęzienie", |b| { plant(b).bypass_auto = false; plant(b).bypass_set = 0.0 }),
        ("Patrz na rozgałęzienie", |b| { plant(b).bypass_auto = false; plant(b).bypass_set = 0.0; plant(b).run(600.0) }),
        ("Patrz na rozgałęzienie", |b| b.a.run.as_mut().unwrap().paused = true),
        ("Patrz na rozgałęzienie", |b| b.start()),
        ("Zobacz, którędy idzie para", |b| plant(b).run(3600.0)),
        ("Zobacz, którędy idzie para", |b| plant(b).trip(Trip::Manual)),
    ]);
}

/// Laczenie rur dziala tylko w kroku, ktory go uczy: w innych lekcjach rura dalej idzie od przylacza do przylacza.
#[test]
fn w_innych_lekcjach_rury_sie_nie_lacza() {
    for s in 0..2 {
        let mut b = typ("Zbuduj elektrownię", &format!("bez-odnog-{s}"), s);
        until(&mut b, "Dodaj drogę ucieczki pary");
        let before = b.plan.clone();
        b.tool = Tool::Pipe;
        frames(&mut b, 2);
        for p in [[340.0, 70.0], b.plan.end((b.plan.first(Kind::Containment).unwrap().id, 0)).unwrap().at, [340.0, 70.0]] {
            let p = place(&b, p);
            click(&mut b, p);
        }
        assert_eq!(b.plan, before);
        // Rura zostala zaczeta przy obudowie, a konczy ja dopiero zaznaczone przylacze.
        let p = b.plan.end((b.plan.first(Kind::Vessel).unwrap().id, 1)).unwrap().at;
        let p = place(&b, p);
        click(&mut b, p);
        assert_eq!(title(&b), "Wstaw zawór bezpieczeństwa");
        assert!(b.plan.first(Kind::Joint).is_none());
    }
    // W odnodze uczy tego tylko jeden krok.
    let mut b = typ(FORK, "tylko-raz", 0);
    until(&mut b, "Uruchom elektrownię");
    let before = b.plan.clone();
    b.tool = Tool::Pipe;
    frames(&mut b, 2);
    for p in [[300.0, 70.0], [340.0, 70.0]] { let p = place(&b, p); click(&mut b, p) }
    assert_eq!(b.plan, before);
}

const HEATER: &str = "Podgrzewacz wody";

/// Podgrzewacz oddaje turbinie wiecej, niz jej zabiera: liczby z tekstow sa z modelu, a moc reaktora sie nie zmienia.
#[test]
fn lekcja_o_podgrzewaczu_mowi_prawde() {
    use elektrownia::plant::Plant;
    /// Ta sama elektrownia pol godziny pozniej, z upustem otwartym albo zamknietym.
    fn later(p: &Plant, open: bool) -> Plant { let mut p = p.clone(); p.bleed = open; p.run(1800.0); p }
    clocked(HEATER);
    honest(HEATER, &[
        ("Zapamiętaj trzy liczby", "prawie 10%", |p| (0.092..0.10).contains(&p.regen.bled) && (1404.0..1407.0).contains(&p.electric)),
        ("Porównaj liczby", "tak samo mocno", |p| (p.power() / 3926.0 - 1.0).abs() < 0.005 && (later(p, false).power() / 3926.0 - 1.0).abs() < 0.005),
        ("Porównaj liczby", "ok. 20 MW mniej", |p| (1379.0..1386.0).contains(&p.electric) && (1379.0..1391.0).contains(&later(p, false).electric)),
        ("Odzyskaj stracony prąd", "ponad 220 °C", |p| p.feed_temp < 218.0 && later(p, true).feed_temp > 221.0),
        ("Policz zysk", "ani grama paliwa", |p| p.electric > later(p, false).electric + 10.0),
        ("Policz zysk", "zamiast uciec przez chłodnię", |p| { let (a, b) = (later(p, true), later(p, false)); a.power() - a.electric < b.power() - b.electric - 15.0 }),
    ]);
}

#[test]
fn lekcja_o_podgrzewaczu_wybacza_pomylki() {
    use elektrownia::plant::Trip;
    forgiven(HEATER, &[
        ("Poprowadź do niego parę z turbiny", |b| b.start()),
        ("Poprowadź do niego parę z turbiny", |b| { let id = b.plan.first(Kind::Heater).unwrap().id; b.plan.remove(id); b.check = b.plan.check() }),
        ("Zapamiętaj trzy liczby", |b| plant(b).bleed = false),
        ("Zapamiętaj trzy liczby", |b| plant(b).trip(Trip::Manual)),
        ("Zamknij parę z upustu", |b| plant(b).turbine_on = false),
        ("Patrz na wodę do reaktora", |b| plant(b).bleed = true),
        ("Patrz na wodę do reaktora", |b| b.a.run.as_mut().unwrap().paused = true),
        ("Porównaj liczby", |b| plant(b).bleed = true),
        ("Odzyskaj stracony prąd", |b| plant(b).trip(Trip::Manual)),
        ("Policz zysk", |b| plant(b).bleed = false),
    ]);
}

const STAGE: &str = "Turbina niskoprężna";

/// Osuszacz i druga turbina: ta sama moc reaktora, mniej wody w parze i wiecej pradu. Zwezona pierwsza turbina dalej wystarcza, ale tylko z druga.
#[test]
fn lekcja_o_turbinie_niskopreznej_mowi_prawde() {
    use elektrownia::plan::{Fuel, Plan};
    clocked(STAGE);
    honest(STAGE, &[
        ("Zapamiętaj trzy liczby", "ponad jedna czwarta", |p| (0.26..0.275).contains(&p.dampness()) && (1383.0..1387.0).contains(&p.electric)),
        ("Porównaj liczby", "18% wody zamiast 27%", |p| (0.18..0.185).contains(&p.dampness())),
        ("Porównaj liczby", "ok. 55 MW więcej", |p| (1437.0..1444.0).contains(&p.electric) && (p.power() / 3926.0 - 1.0).abs() < 0.006),
        ("Porównaj liczby", "Paliwa to nie kosztuje", |p| { let mut p = p.clone(); p.run(1800.0); (p.power() / 3926.0 - 1.0).abs() < 0.005 && (1435.0..1444.0).contains(&p.electric) }),
        ("Policz zysk", "Prąd został", |p| { let mut p = p.clone(); p.run(3600.0); p.scram.is_none() && (1435.0..1444.0).contains(&p.electric) }),
    ]);
    // Zwezona turbina bez niskopreznej nie przyjmuje calej pary.
    let mut p = Plan::staged(Fuel::Bwr);
    let id = p.first(Kind::Turbine).unwrap().id;
    let i = p.item_mut(id).unwrap();
    (i.at[0], i.size[0]) = (i.at[0] + 60.0, 120.0);
    let id = p.first(Kind::LowTurbine).unwrap().id;
    assert!(p.check().output().unwrap().mw > 1430.0);
    p.remove(id);
    let mut m = p.check().plant().unwrap();
    m.run(1800.0);
    assert!(m.scram.is_some(), "{:.0} MW", m.electric);
}

#[test]
fn lekcja_o_turbinie_niskopreznej_wybacza_pomylki() {
    use elektrownia::plant::Trip;
    forgiven(STAGE, &[
        ("Zapamiętaj trzy liczby", |b| plant(b).turbine_on = false),
        ("Zapamiętaj trzy liczby", |b| plant(b).trip(Trip::Manual)),
        ("Postaw turbinę niskoprężną", |b| b.start()),
        ("Uruchom ją", |b| { let id = b.plan.first(Kind::LowTurbine).unwrap().id; b.plan.remove(id); b.check = b.plan.check() }),
        ("Porównaj liczby", |b| b.a.run.as_mut().unwrap().paused = true),
        ("Porównaj liczby", |b| plant(b).trip(Trip::Manual)),
        ("Zwęź pierwszą turbinę do 6 m", |b| b.start()),
        ("Policz zysk", |b| plant(b).turbine_on = false),
    ]);
}

const WET: [&str; 2] = ["Zalany podgrzewacz", "Mokra para"];

/// Woda w turbinie: to, co mowia obie lekcje, widac w modelu, a czekanie jest krotkie.
#[test]
fn lekcje_o_wodzie_w_turbinie_mowia_prawde() {
    use elektrownia::plant::Ruin;
    std::thread::scope(|t| for name in WET { t.spawn(move || clocked(name)); });
    honest(WET[0], &[
        ("Znajdź wodę w podgrzewaczu", "na 20%", |p| p.wet.shell == 0.0 && p.bleed && p.gate),
        ("Patrz, jak przybywa wody", "kilka razy mniejsze", |p| { let mut p = p.clone(); p.run(900.0); (0.2..0.4).contains(&p.wet.shell) && p.pressure() / 27.0 > 2.0 }),
        ("Obejrzyj szkody", "Rdzeń jest cały", |p| { let mut p = p.clone(); p.run(1800.0); p.wet.ruin.unwrap().0 == Ruin::Water && p.electric == 0.0 && p.melted() == 0.0 && p.bare() == 0.0 }),
        ("Policz, ile to kosztuje", "trochę mniej", |p| p.wet.shell == 1.0 && p.tremor() < 3.0 && p.wet.ruin.is_none() && (1360.0..1400.0).contains(&p.electric) && p.feed_temp < 218.0),
        ("Policz, ile to kosztuje", "kręci się spokojnie", |p| { let mut p = p.clone(); p.run(4.0 * 3600.0); p.wet.ruin.is_none() && p.scram.is_none() && p.wet.hits < 0.05 }),
    ]);
    honest(WET[1], &[
        ("Znajdź usterkę", "prądu powoli ubywa", |p| p.dampness() > 0.23 && p.electric < 1438.0 && p.back() < 0.122),
        ("Poczekaj na ekipę", "jeszcze kilka godzin", |p| { let mut p = p.clone(); p.run(2.0 * 3600.0); p.wet.ruin.is_none() }),
        ("Policz, co wybierasz", "Łopatki są bezpieczne", |p| { let (was, mut p) = (p.wet.worn, p.clone()); p.run(6.0 * 3600.0); p.wet.worn < was + 0.01 && p.electric < 400.0 }),
        ("Zobacz, skąd ten ogień", "Urwana łopatka", |p| p.wet.ruin.unwrap().0 == Ruin::Blade && p.air_leak && p.melted() == 0.0),
    ]);
}

#[test]
fn lekcje_o_wodzie_w_turbinie_wybaczaja_pomylki() {
    use elektrownia::{plant::Trip, shift::Place as Spot};
    forgiven(WET[0], &[
        ("Patrz, jak przybywa wody", |b| plant(b).bleed = false),
        ("Patrz, jak przybywa wody", |b| plant(b).trip(Trip::Manual)),
        ("Patrz na rurę upustu", |b| plant(b).turbine_on = false),
        ("Posłuchaj turbiny", |b| plant(b).bleed = false),
        ("Posłuchaj turbiny", |b| b.start()),
        ("Uratuj turbinę", |b| plant(b).run(3.0 * 3600.0)),
        ("Uratuj turbinę", |b| plant(b).turbine_on = false),
        ("Sprawdź, czy to wystarczy", |b| plant(b).bleed = true),
        ("Policz, ile to kosztuje", |b| plant(b).bleed = true),
    ]);
    forgiven(WET[1], &[
        ("Patrz, co się zmienia", |b| plant(b).trip(Trip::Manual)),
        ("Patrz, co się zmienia", |b| plant(b).auto = false),
        ("Znajdź usterkę", |b| { let r = b.a.run.as_mut().unwrap(); let now = r.plant.time; r.shift.as_mut().unwrap().send(Spot::Cooling, now) }),
        ("Znajdź usterkę", |b| plant(b).break_turbine(elektrownia::plant::Ruin::Blade)),
        ("Poczekaj na ekipę", |b| b.start()),
        ("Osusz parę bez ekipy", |b| plant(b).run(4.0 * 3600.0)),
        ("Patrz na parę", |b| plant(b).target = 1.0),
        ("Czekaj i słuchaj", |b| plant(b).trip(Trip::Manual)),
        ("Czekaj i słuchaj", |b| plant(b).target = 0.3),
    ]);
}

/// Porazka, przerwana proba, pauza i wlasne tempo: karta zawsze doprowadza do zdanej proby.
#[test]
fn lekcja_o_wlasnej_probie_wybacza_pomylki() {
    fn lost(b: &mut Bot) {
        for _ in 0..600 {
            if b.run.as_ref().unwrap().exam.as_ref().unwrap().graded { return }
            frames(b, 60);
        }
        panic!("proba sama nie przegrala");
    }
    // Po tej lekcji elektrownia juz nie pracuje, wiec `forgiven` nie mialby czego sprawdzic na koncu.
    let list: [(&str, fn(&mut Bot)); 8] = [
        ("Usiądź za sterami", |b| b.trials = None),
        ("Usiądź za sterami", |b| b.start()),
        ("Zmniejsz wyciek", lost),
        ("Zmniejsz wyciek", |b| { b.a.run = None; frames(b, 2) }),
        ("Wytrzymaj dwie godziny", |b| plant(b).bypass_auto = true),
        ("Wytrzymaj dwie godziny", |b| b.a.run.as_mut().unwrap().paused = true),
        ("Wytrzymaj dwie godziny", |b| b.start()),
        ("Przeczytaj ocenę", |b| b.once_more()),
    ];
    let name = "Przejdź próbę sam";
    std::thread::scope(|t| for (n, &(step, prank)) in list.iter().enumerate() {
        t.spawn(move || for s in &SCREENS[..2] {
            let mut b = app(called(name), &format!("wlasna-{n}-{}", s.0), *s);
            until(&mut b, step);
            prank(&mut b);
            frames(&mut b, 3);
            finish(&mut b, &format!("{} {step}, psota {n}", s.0));
            assert!(b.run.is_none() && b.trials.is_some());
        });
    });
}

const STREAM: &str = "Pręty czy przepływ";

/// Krotkie czekanie w lekcji o przeplywie.
#[test]
fn w_lekcji_o_przeplywie_nie_czeka_sie_dlugo() {
    clocked(STREAM);
}

/// Pompy zmniejszaja moc bez pretow, ale tylko do 45% przeplywu, a same prety przy tej samej mocy mocniej grzeja paliwo.
#[test]
fn lekcja_o_przeplywie_mowi_prawde() {
    use elektrownia::{lattice::most, plant::Plant};
    fn part(p: &Plant) -> f64 { p.power() / p.spec.rated }
    fn hot(p: &Plant) -> f64 { most(&p.core.fuel) }
    honest(STREAM, &[
        ("Przełącz moc na przepływ", "Na razie moc zmieniają pręty", |p| p.streams() && !p.by_flow && p.recirc > 0.99 && hot(p) < 1100.0),
        // Pary jest wiecej mimo mniejszej mocy, a prety nie ruszyly sie ani troche.
        ("Wróć do pełnej mocy", "więc jest jej w rdzeniu więcej", |p| { let q = Plant::bwr(); part(p) < 0.83 && p.void > q.void + 0.01 && (p.rods - q.rods).abs() < 0.005 }),
        ("Zejdź do połowy mocy", "a prętów nikt nie ruszał", |p| { let q = Plant::bwr(); part(p) > 0.97 && (p.rods - q.rods).abs() < 0.005 && p.recirc > 0.8 }),
        // Granica przeplywu i moc, do ktorej same pompy wystarczaja.
        ("Zrób to samo prętami", "poniżej 45%. To wystarcza mniej więcej do 75% mocy", |p| {
            let mut q = Plant::bwr();
            let rods = q.rods;
            (q.by_flow, q.target) = (true, 0.76);
            q.run(900.0);
            let alone = (part(&q) - 0.76).abs() < 0.01 && (q.rods - rods).abs() < 0.005;
            q.target = 0.72;
            q.run(900.0);
            alone && (part(&q) - 0.72).abs() < 0.01 && q.rods > rods + 0.04 && (p.recirc - 0.45).abs() < 0.01 && p.rods > 0.4
        }),
        ("Zrób to samo prętami", "nie ma teraz nawet 700 °C", |p| { let mut q = p.clone(); q.run(1800.0); hot(p).max(hot(&q)) < 700.0 && (part(&q) - 0.5).abs() < 0.02 }),
    ]);
    // Koniec: ta sama moc z samych pretow, wiecej pradu na pompy i przeplyw, ktory nie wyciaga juz wsunietych pretow.
    let mut b = typ(STREAM, "koniec", 0);
    until(&mut b, "Patrz na najgorętsze paliwo");
    let own = plant(&mut b).own_use();
    finish(&mut b, "koniec");
    let p = plant(&mut b);
    assert!((part(p) - 0.5).abs() < 0.03 && hot(p) > 1100.0 && p.own_use() > own + 5.0, "{} {} {} {own}", part(p), hot(p), p.own_use());
    let full = hot(&Plant::bwr());
    p.run(600.0);
    let deep = p.rods;
    let (nx, nz) = (p.core.nx, p.core.nz);
    let top: f64 = (0..nx * nz).filter(|i| i % nz >= nz / 2).map(|i| p.core.flux[i]).sum::<f64>() / p.core.flux.iter().sum::<f64>();
    assert!(hot(p) > 1100.0 && full < 1050.0 && deep > 0.8 && top > 0.9, "{} {full} {deep} {top}", hot(p));
    p.by_flow = true;
    p.run(600.0);
    assert!((p.rods - deep).abs() < 0.02 && hot(p) > 1100.0, "{} {deep}", p.rods);
}

/// Pomylki: kazda da sie naprawic tym, co podswietla karta.
#[test]
fn lekcja_o_przeplywie_wybacza_pomylki() {
    use elektrownia::plant::{Circle, Trip};
    fn halt(b: &mut Bot) { let p = plant(b); for n in 0..p.pumps.len() { if p.pumps[n].of == Circle::Recirc { p.press(n) } } assert!(!p.recirc_on) }
    forgiven(STREAM, &[
        ("Przełącz moc na przepływ", |b| plant(b).trip(Trip::Manual)),
        ("Przełącz moc na przepływ", |b| { plant(b).target = 0.5; plant(b).run(300.0) }),
        ("Zmniejsz moc do 80%", |b| plant(b).by_flow = false),
        ("Zmniejsz moc do 80%", |b| plant(b).auto = false),
        ("Patrz na pompy", |b| { plant(b).by_flow = false; plant(b).run(120.0) }),
        ("Patrz na pompy", |b| plant(b).target = 0.3),
        ("Patrz na pompy", halt),
        ("Wróć do pełnej mocy", |b| { plant(b).by_flow = false; plant(b).run(120.0) }),
        ("Wróć do pełnej mocy", |b| plant(b).turbine_on = false),
        ("Wróć do pełnej mocy", |b| { plant(b).target = 0.5; plant(b).run(300.0) }),
        ("Patrz, jak moc wraca", |b| { plant(b).by_flow = false; plant(b).target = 0.6; plant(b).run(200.0) }),
        ("Zejdź do połowy mocy", |b| { plant(b).target = 0.4; plant(b).run(200.0) }),
        ("Zejdź do połowy mocy", |b| plant(b).auto = false),
        ("Znajdź granicę", |b| { plant(b).by_flow = false; plant(b).run(200.0) }),
        ("Znajdź granicę", |b| plant(b).target = 1.0),
        ("Znajdź granicę", halt),
        ("Zrób to samo prętami", |b| { plant(b).target = 1.0; plant(b).run(300.0) }),
        ("Patrz na najgorętsze paliwo", |b| { plant(b).target = 1.0; plant(b).run(300.0) }),
        ("Patrz na najgorętsze paliwo", |b| plant(b).by_flow = true),
        ("Patrz na najgorętsze paliwo", |b| plant(b).trip(Trip::Manual)),
        ("Patrz na najgorętsze paliwo", halt),
    ]);
}

/// Przelacznik jest tylko w tej lekcji: w innych BWR prowadza prety.
#[test]
fn przeplyw_wlacza_sie_tylko_w_swojej_lekcji() {
    for (n, c) in COURSES.iter().enumerate() { assert_eq!(c.uses("Przepływ"), n == called(STREAM), "{}", c.name) }
}
