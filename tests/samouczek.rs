//! Robot przechodzi wszystkie lekcje, klikajac tylko to, co samouczek podswietla.
use elektrownia::app::{App, Input, Tool};
use elektrownia::lesson::{find, Goal, COURSES};
use elektrownia::plan::{Kind, Role};
use elektrownia::tr::{english, table};

const W: f32 = 1600.0;
const H: f32 = 900.0;

fn frames(a: &mut App, n: usize) {
    for _ in 0..n { a.frame(&Input::default(), W, H, 1.0 / 60.0); }
}
fn click(a: &mut App, at: [f32; 2]) {
    a.frame(&Input { mouse: at, pressed: true, left: true, ..Default::default() }, W, H, 1.0 / 60.0);
    a.frame(&Input { mouse: at, released: true, ..Default::default() }, W, H, 1.0 / 60.0);
    frames(a, 1);
}
fn spot(a: &mut App, what: &str) {
    let r = a.spot.unwrap_or_else(|| panic!("{what}: nic nie jest podswietlone"));
    assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= W && r[1] + r[3] <= H, "{what}: poza ekranem {r:?}");
    click(a, [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]);
}

fn app(n: usize, tag: &str) -> App {
    let mut a = App::new();
    a.folder = std::env::temp_dir().join(format!("elektrownia-lekcja-{tag}-{n}"));
    let _ = std::fs::remove_dir_all(&a.folder);
    a.learn(n);
    frames(&mut a, 2);
    a
}

fn act(a: &mut App) {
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
            let p = a.screen([c[0] + 25.0, c[1] - 20.0], W, H);
            click(a, p);
            assert_eq!(a.plan.first(*k).unwrap().at, model.first(*k).unwrap().at, "{name}");
        }
        Goal::Join(_, from, to, _) => {
            spot(a, name);
            for e in [from, to] {
                let at = a.plan.end(find(&a.plan, *e).unwrap()).unwrap().at;
                let p = a.screen(at, W, H);
                click(a, p);
            }
        }
        Goal::Gear(k, r) => {
            let at = l.gear(*k, *r).expect("armatura we wzorze");
            spot(a, name);
            let p = a.screen(at, W, H);
            click(a, p);
        }
        Goal::Do("Pręty wsunięte", _) => {
            let r = a.spot.expect("suwak");
            click(a, [r[0] + 0.36 * r[2], r[1] + r[3] / 2.0]);
        }
        _ => if a.spot.is_some() { spot(a, name) },
    }
}

#[test]
fn kazda_lekcje_da_sie_przejsc() {
    std::thread::scope(|t| {
        for n in 0..COURSES.len() {
            t.spawn(move || {
                let mut a = app(n, "cala");
                for k in 0..COURSES[n].steps.len() {
                    let step = &COURSES[n].steps[k];
                    assert_eq!(a.lesson.as_ref().unwrap().at, k, "{}: {}", COURSES[n].name, step.title);
                    act(&mut a);
                    // Najwyzej piec minut czekania przed ekranem; przycisk bywa gotowy pozniej, a zdarzenia zwalniaja tempo.
                    for _ in 0..300 {
                        if a.lesson.as_ref().unwrap().at != k { break }
                        frames(&mut a, 60);
                        if matches!(step.goal, Goal::Do(..)) && a.spot.is_some() && a.lesson.as_ref().unwrap().at == k { act(&mut a) }
                    }
                    let p = a.run.as_ref().map(|r| (r.plant.time, r.plant.power(), r.plant.level(), r.plant.events.clone()));
                    assert_eq!(a.lesson.as_ref().unwrap().at, k + 1, "{}: {} {p:?} {:?}", COURSES[n].name, step.title, a.check.notes);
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
    let mut a = app(0, "bledy");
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

#[test]
fn tresc_ma_tlumaczenie() {
    assert!(!english());
    let all = COURSES.iter().flat_map(|c| [c.name, c.about, c.end].into_iter().chain(c.steps.iter().flat_map(|s| [s.title, s.text])));
    let missing: Vec<_> = all.filter(|t| !table().contains_key(*t)).collect();
    assert!(missing.is_empty(), "{missing:#?}");
}
