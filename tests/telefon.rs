//! Gra palcem na stojacym telefonie: rysunek, suwaki i prosba o wskazanie rury.
use elektrownia::app::{App, Input, Tool};
use elektrownia::lesson::CHAPTERS;
use elektrownia::order::ORDERS;
use elektrownia::plan::{Fuel, Plan};
use elektrownia::scene::ACCENT;
use elektrownia::tr::set_english;

/// Telefon autora: 384x657 punktow, czyli 1080x1848 pikseli.
const TALL: [f32; 3] = [1080.0, 1848.0, 2.8125];
const AWAY: [f32; 2] = [-1.0e6; 2];

fn phone(name: &str) -> App {
    let mut a = App::new();
    a.dpi = TALL[2];
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-palec-{name}"));
    let _ = std::fs::remove_dir_all(&a.folder);
    std::fs::create_dir_all(&a.folder).unwrap();
    idle(&mut a, 1);
    a
}
fn step(a: &mut App, i: Input) { a.frame(&Input { touch: true, ..i }, TALL[0], TALL[1], 1.0 / 60.0); }
fn idle(a: &mut App, n: usize) { for _ in 0..n { step(a, Input { mouse: AWAY, ..Default::default() }) } }
/// Palec dotyka, przejezdza przez kolejne punkty i odrywa sie. Bez punktow to stukniecie.
fn finger(a: &mut App, from: [f32; 2], way: &[[f32; 2]]) {
    step(a, Input { mouse: from, pressed: true, left: true, ..Default::default() });
    for &p in way { step(a, Input { mouse: p, left: true, ..Default::default() }) }
    step(a, Input { mouse: way.last().copied().unwrap_or(from), released: true, tap: way.is_empty(), ..Default::default() });
}
/// Otwiera szuflade: 0 lewa, 1 prawa.
fn drawer(a: &mut App, right: bool) {
    let y = TALL[1] - 36.0 * a.scale;
    finger(a, [if right { 0.68 * TALL[0] } else { 50.0 * a.scale }, y], &[]);
    idle(a, 3);
    assert!(a.drawn());
}
/// Srodki uchwytow suwakow, ktore widac miedzy paskami.
fn knobs(a: &mut App) -> Vec<[f32; 2]> {
    let s = a.scale;
    a.paint().shapes.iter().filter(|q| q.geo[0] == 7.0 && q.geo[1] == 9.0 * s && q.geo[2] == 0.0 && q.col == ACCENT).map(|q| [q.ab[0], q.ab[1]])
        .filter(|c| c[1] > 170.0 * s && c[1] < TALL[1] - 110.0 * s).collect()
}

/// Kazde zlecenie od pierwszej chwili pokazuje elektrownie na co najmniej 80% szerokosci, takze gdy na dole lezy powitanie.
#[test]
fn zlecenie_od_razu_wypelnia_ekran() {
    for english in [false, true] {
        set_english(english);
        for n in 0..ORDERS.len() {
            let mut a = phone(&format!("zlecenie-{n}"));
            a.take(n);
            for t in 0..40 {
                idle(&mut a, 1);
                let e = a.plan.extent();
                let (p, q) = (a.screen([e[0], e[1]], TALL[0], TALL[1]), a.screen([e[2], e[3]], TALL[0], TALL[1]));
                let seen = (q[0].min(TALL[0]) - p[0].max(0.0)) / TALL[0];
                assert!(seen >= 0.8, "zlecenie {n}, klatka {t}: elektrownia zajmuje {seen} szerokosci");
                let b = a.bubble.expect("powitanie");
                assert!(q[1] <= b[1] + 1.0, "zlecenie {n}, klatka {t}: powitanie {b:?} zaslania dol {q:?}");
            }
            std::fs::remove_dir_all(&a.folder).unwrap();
        }
    }
    set_english(false);
}

/// Palec polozony na suwaku i przesuniety w pionie przewija panel, a zadna liczba sie nie zmienia.
#[test]
fn przewijanie_nie_rusza_suwakow() {
    let mut a = phone("suwak");
    a.open(Plan::ready(Fuel::Bwr));
    a.menu = false;
    let core = a.plan.first(elektrownia::plan::Kind::Core).map(|i| i.id);
    a.chosen = core;
    idle(&mut a, 2);
    drawer(&mut a, true);
    let was = a.plan.clone();
    let all = knobs(&mut a);
    assert!(!all.is_empty());
    for at in all {
        for d in [-1.0, 1.0] {
            // Reka nigdy nie jedzie idealnie prosto.
            let way: Vec<_> = (1..12).map(|n| [at[0] + 2.0 * n as f32, at[1] + d * 30.0 * n as f32]).collect();
            finger(&mut a, at, &way);
            idle(&mut a, 1);
            assert!(a.plan == was, "palec w pionie zmienil projekt");
        }
        let to = [at[0] + 90.0, at[1]];
        // Ruch w bok zmienia, a jedno cofniecie przywraca wszystko.
        finger(&mut a, at, &[[at[0] + 40.0, at[1] + 4.0], [at[0] + 70.0, at[1] + 6.0], to]);
        idle(&mut a, 1);
        assert!(a.plan != was, "palec w bok nie rusza suwaka {at:?}");
        a.frame(&Input { mouse: AWAY, keys: vec![elektrownia::app::Stroke { key: Some(elektrownia::app::Key::Z), ctrl: true, ..Default::default() }], touch: true, ..Default::default() }, TALL[0], TALL[1], 1.0 / 60.0);
        assert!(a.plan == was, "jedno cofniecie nie wystarcza");
        // Zwykle stukniecie obok uchwytu tez dziala. Cofniecie zdjelo wybor z rdzenia.
        a.chosen = core;
        idle(&mut a, 1);
        finger(&mut a, to, &[]);
        idle(&mut a, 1);
        assert!(a.plan != was, "stukniecie nie rusza suwaka {at:?}");
        a.plan = was.clone();
        idle(&mut a, 1);
    }

    // W pracy ten sam ruch przewija Sterowanie i nie rusza mocy.
    a.start();
    idle(&mut a, 2);
    drawer(&mut a, false);
    // Moc zadana lezy pod przelacznikami.
    for _ in 0..12 {
        if !knobs(&mut a).is_empty() { break }
        let x = 150.0 * a.scale;
        finger(&mut a, [x, 0.75 * TALL[1]], &[[x, 0.65 * TALL[1]], [x, 0.55 * TALL[1]]]);
        idle(&mut a, 1);
    }
    let at = knobs(&mut a)[0];
    finger(&mut a, at, &(1..12).map(|n| [at[0] - 3.0 * n as f32, at[1] - 25.0 * n as f32]).collect::<Vec<_>>());
    idle(&mut a, 1);
    assert_eq!(a.run.as_ref().unwrap().plant.target, 1.0);
    let now = knobs(&mut a);
    assert!(now.is_empty() || now[0][1] < at[1] - 20.0, "panel sie nie przewinal: {at:?} {now:?}");
    std::fs::remove_dir_all(&a.folder).unwrap();
}

/// Po „Pekniecie rury” napis mowi, co zrobic, i stoi, az gracz stuknie rure.
#[test]
fn pekniecie_rury_czeka_na_stukniecie() {
    for english in [false, true] {
        set_english(english);
        let mut a = phone("rura");
        a.open(Plan::ready(Fuel::Bwr));
        a.menu = false;
        a.start();
        a.breaking = true;
        // Zwykly komunikat znika, a ten zostaje.
        a.message = None;
        idle(&mut a, 200);
        assert!(a.bubble.is_some(), "nic nie mowi, ze trzeba stuknac rure");
        // Stukniecie obok rury go nie gasi.
        let e = a.plan.extent();
        let off = a.screen([(e[0] + e[2]) / 2.0, e[1] - 60.0], TALL[0], TALL[1]);
        finger(&mut a, off, &[]);
        idle(&mut a, 1);
        assert!(a.breaking && a.bubble.is_some());
        // Rura, ktorej srodek widac na ekranie.
        let s = a.scale;
        let mid = a.plan.pipes.iter().flat_map(|p| a.plan.path(p).windows(2).map(|g| [(g[0][0] + g[1][0]) / 2.0, (g[0][1] + g[1][1]) / 2.0]).collect::<Vec<_>>())
            .map(|p| a.screen(p, TALL[0], TALL[1])).find(|q| q[0] > 100.0 && q[0] < TALL[0] - 100.0 && q[1] > 400.0 * s && q[1] < TALL[1] - 250.0 * s).unwrap();
        finger(&mut a, mid, &[]);
        idle(&mut a, 1);
        assert!(!a.breaking && a.run.as_ref().unwrap().hole.is_some());
        std::fs::remove_dir_all(&a.folder).unwrap();
    }
    set_english(false);
}

/// Nowy gracz widzi na gorze menu jedna zolta karte: jedno stukniecie i trwa pierwsza lekcja. Kto wrocil po przerwie, ta sama
/// karta wraca do tego samego kroku i tego samego rysunku.
#[test]
fn pierwsza_karta_prowadzi_do_lekcji() {
    let mut a = phone("karta");
    assert!(a.menu);
    let card = [TALL[0] / 2.0, 136.0 * a.scale];
    finger(&mut a, card, &[]);
    idle(&mut a, 2);
    let l = a.lesson.as_ref().expect("lekcja");
    assert!(!a.menu && l.n == CHAPTERS[0].1[0] && l.at == 0);
    // Pierwszy krok zrobiony jak przez robota z samouczka: element stoi na swoim miejscu.
    let model = a.lesson.as_ref().unwrap().model.clone();
    let pool = model.items.iter().find(|i| i.kind == elektrownia::plan::Kind::Pool).unwrap().clone();
    a.plan.items.push(pool);
    a.check = a.plan.check();
    idle(&mut a, 3);
    let at = a.lesson.as_ref().unwrap().at;
    assert!(at > 0, "krok nie minal");
    let plan = a.plan.clone();

    let mut b = App::new();
    (b.dpi, b.folder) = (a.dpi, a.folder.clone());
    idle(&mut b, 1);
    assert!(b.menu && b.lesson.is_none());
    finger(&mut b, card, &[]);
    idle(&mut b, 2);
    let l = b.lesson.as_ref().expect("lekcja po przerwie");
    assert!((l.n, l.at) == (CHAPTERS[0].1[0], at) && b.plan == plan && !b.menu);

    // Kto juz cos ukonczyl, od razu widzi zlecenia, a zepsuta zakladka niczego nie psuje.
    std::fs::write(b.folder.join("samouczek.txt"), "6").unwrap();
    std::fs::write(b.folder.join("lekcja.json"), "zepsute").unwrap();
    let mut c = App::new();
    (c.dpi, c.folder) = (a.dpi, a.folder.clone());
    idle(&mut c, 1);
    finger(&mut c, card, &[]);
    idle(&mut c, 2);
    assert!(c.lesson.is_none());
    std::fs::remove_dir_all(&a.folder).unwrap();
}

/// Stukniecie rozdzialu przewija menu tak, ze jego pierwsza lekcja lezy tuz pod gornym paskiem.
#[test]
fn rozdzial_przewija_do_lekcji() {
    let mut a = phone("rozdzial");
    let s = a.scale;
    // Drugi rzad rozdzialow, prawa kolumna, jest widoczny bez przewijania.
    let mut found = None;
    for y in (700..860).step_by(20) {
        finger(&mut a, [0.75 * TALL[0], y as f32 * s], &[]);
        idle(&mut a, 2);
        if a.lesson.is_some() || !a.menu { panic!("stukniecie w rozdzial {y} otworzylo co innego") }
        if a.chapter.is_some_and(|c| c > 0) { found = a.chapter; break }
    }
    let c = found.expect("rozdzial");
    finger(&mut a, [TALL[0] / 2.0, 200.0 * s], &[]);
    idle(&mut a, 2);
    assert_eq!(a.lesson.as_ref().expect("lekcja pod paskiem").n, CHAPTERS[c].1[0]);
    std::fs::remove_dir_all(&a.folder).unwrap();
}

/// W zleceniu powod, dla ktorego miasto nie przyjmie projektu, stoi pod liczbami bez otwierania panelu, a po wybraniu czesci
/// gra mowi, co gracz trzyma.
#[test]
fn powod_i_trzymana_czesc_sa_na_wierzchu() {
    use elektrownia::plan::Kind;
    let mut a = phone("powod");
    a.take(1);
    idle(&mut a, 3);
    let words = |a: &App| a.strip_words().unwrap_or_default();
    assert!(words(&a).ends_with('.') && words(&a).len() > 20, "{:?}", words(&a));
    a.tool = Tool::Place(Kind::Turbine);
    assert_eq!(words(&a), "Trzymasz: Turbina. Przeciągnij na rysunek.");
    a.tool = Tool::Pipe;
    assert_eq!(words(&a), "Trzymasz: Rura. Stuknij przyłącze, od którego ma iść.");
    std::fs::remove_dir_all(&a.folder).unwrap();
}

/// Mysza rura daje sie przeciagnac od przylacza do przylacza, a narzedzie zostaje w rece na nastepna.
#[test]
fn rure_mozna_przeciagnac() {
    use elektrownia::plan::{Fuel, Plan};
    let mut a = App::new();
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("elektrownia-rura");
    let mut p = Plan::preset(Fuel::Bwr);
    let gone = p.pipes.iter().position(|q| [q.from, q.to].iter().all(|e| p.item(e.0).is_some_and(|i| !i.kind.inline()))).expect("rura miedzy elementami");
    let q = p.pipes.remove(gone);
    a.open(p);
    let go = |a: &mut App, i: Input| { a.frame(&i, 1600.0, 900.0, 1.0 / 60.0); };
    for _ in 0..90 { go(&mut a, Input { mouse: [-1.0e6; 2], ..Default::default() }) }
    a.tool = Tool::Pipe;
    let [from, to] = [q.from, q.to].map(|e| a.screen(a.plan.end(e).unwrap().at, 1600.0, 900.0));
    let n = a.plan.pipes.len();
    go(&mut a, Input { mouse: from, pressed: true, left: true, ..Default::default() });
    for k in 1..=10 { let t = k as f32 / 10.0; go(&mut a, Input { mouse: [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t], left: true, ..Default::default() }) }
    go(&mut a, Input { mouse: to, released: true, ..Default::default() });
    assert_eq!(a.plan.pipes.len(), n + 1);
    assert_eq!(a.tool, Tool::Pipe);
    let _ = std::fs::remove_dir_all(&a.folder);
}

/// Lekcja kaze nacisnac Uruchom: pulsuje tylko ten przycisk, a nie Sprawdz obok.
#[test]
fn obwodka_uruchom_nie_obejmuje_sprawdz() {
    let green = elektrownia::paint::hex(0x5FD6A0);
    let n = elektrownia::lesson::COURSES.iter().position(|c| c.name == "Brak prądu: RBMK i okręt").unwrap();
    let mut a = phone("obwodka");
    a.learn(n);
    idle(&mut a, 3);
    let s = a.scale;
    let all: Vec<_> = a.paint().shapes.iter().filter(|q| q.geo[0] == 0.0 && q.geo[2] == 3.0 * s && q.col[..3] == green[..3] && q.ab[1] > TALL[1] - 100.0 * s).map(|q| q.ab).collect();
    assert_eq!(all.len(), 1, "{all:?}");
    let r = a.spot.expect("Uruchom");
    assert!(all[0][0] < r[0] && all[0][2] > r[0] + r[2] && r[0] > 0.6 * TALL[0], "{r:?} {all:?}");
    std::fs::remove_dir_all(&a.folder).unwrap();
}

/// Szuflada zaslania karte lekcji: pasek na dole wraca do niej jednym stuknieciem i sam nie robi tego, o co prosi krok.
#[test]
fn pasek_pod_szuflada_wraca_do_lekcji() {
    let n = elektrownia::lesson::COURSES.iter().position(|c| c.name == "Brak prądu: RBMK i okręt").unwrap();
    for english in [false, true] {
        set_english(english);
        let mut a = phone("powrot");
        a.learn(n);
        idle(&mut a, 2);
        a.start();
        a.message = None;
        idle(&mut a, 5);
        a.message = None;
        drawer(&mut a, false);
        let (b, at, auto) = (a.bubble.expect("pasek"), a.lesson.as_ref().unwrap().at, a.run.as_ref().unwrap().plant.auto);
        assert!(b[1] + b[3] <= TALL[1] - 72.0 * a.scale && b[2] > 0.9 * TALL[0], "{b:?}");
        finger(&mut a, [b[0] + b[2] / 2.0, b[1] + b[3] / 2.0], &[]);
        idle(&mut a, 2);
        assert!(!a.drawn() && a.lesson.as_ref().unwrap().at == at && a.run.as_ref().unwrap().plant.auto == auto);
        std::fs::remove_dir_all(&a.folder).unwrap();
    }
    set_english(false);
}

/// Tablica alarmow bez alarmow nie zajmuje miejsca, w awarii nie lezy na elektrowni ani na przyciskach, a stukniecie pokazuje i chowa wyjasnienia.
#[test]
fn alarmy_nie_zaslaniaja_schematu() {
    for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy, Fuel::Pebble, Fuel::Sub, Fuel::Test, Fuel::Pool] {
        let mut a = phone(&format!("alarmy-{f:?}"));
        a.open(Plan::ready(f));
        a.menu = false;
        a.start();
        a.message = None;
        idle(&mut a, 120);
        assert!(a.siren.is_none() && !a.alarmed, "{f:?}: tablica bez alarmow");
        a.run.as_mut().unwrap().plant.blackout();
        for t in 0..240 {
            idle(&mut a, 1);
            if t < 30 { continue }
            let (r, s) = (a.siren.unwrap_or_else(|| panic!("{f:?}: nie ma tablicy")), a.scale);
            assert!(r[1] > 112.0 * s && r[1] + r[3] < TALL[1] * 0.5 && r[0] >= 0.0 && r[0] + r[2] <= TALL[0], "{f:?}: {r:?}");
            if let Some(b) = a.bubble { assert!(r[0] >= b[0] + b[2] || b[0] >= r[0] + r[2] || r[1] >= b[1] + b[3] || b[1] >= r[1] + r[3] || t < 40, "{f:?}, klatka {t}: {r:?} na komunikacie {b:?}") }
            for i in &a.plan.items {
                let b = i.bounds();
                let (p, q) = (a.screen([b[0], b[1]], TALL[0], TALL[1]), a.screen([b[2], b[3]], TALL[0], TALL[1]));
                assert!(r[0] >= q[0] || p[0] >= r[0] + r[2] || r[1] >= q[1] || p[1] >= r[1] + r[3], "{f:?}, klatka {t}: {r:?} zaslania {:?} {p:?} {q:?}", i.kind);
            }
        }
        let low = a.siren.unwrap();
        let mid = [low[0] + low[2] / 2.0, low[1] + low[3] / 2.0];
        finger(&mut a, mid, &[]);
        idle(&mut a, 2);
        assert!(a.alarmed && a.siren.unwrap()[3] > low[3], "{f:?}: nie ma wyjasnien");
        finger(&mut a, mid, &[]);
        idle(&mut a, 2);
        assert!(!a.alarmed && a.siren.is_some());
        a.menu = true;
        idle(&mut a, 2);
        assert!(a.siren.is_none(), "{f:?}: tablica na menu");
    }
}

/// Palec w stabilizatorze otwiera jego karte, a zawor bezpieczenstwa, ktory stoi tuz obok, zostaje w spokoju. Sam zawor dalej daje sie nacisnac.
#[test]
fn palec_trafia_w_to_co_wskazuje() {
    use elektrownia::plan::{Kind, Role};
    for f in [Fuel::Pwr, Fuel::Heavy] {
        for size in [[1080.0, 1848.0], [2340.0, 1080.0], [750.0, 1334.0]] {
            let dpi = if size[0] == 750.0 { 2.0 } else { TALL[2] };
            let mut a = phone(&format!("trafia-{f:?}-{}", size[0]));
            a.dpi = dpi;
            let go = |a: &mut App, i: Input| { a.frame(&Input { touch: true, ..i }, size[0], size[1], 1.0 / 60.0); };
            let rest = |a: &mut App, n: usize| for _ in 0..n { go(a, Input { mouse: AWAY, ..Default::default() }) };
            let tap = |a: &mut App, at: [f32; 2]| {
                let p = a.screen(at, size[0], size[1]);
                go(a, Input { mouse: p, pressed: true, left: true, ..Default::default() });
                go(a, Input { mouse: p, released: true, tap: true, ..Default::default() });
                rest(a, 90);
            };
            a.open(Plan::ready(f));
            a.start();
            rest(&mut a, 60);
            let b = a.plan.first(Kind::Pressurizer).unwrap().bounds();
            for (u, v) in [(0.5, 0.5), (0.85, 0.5), (0.15, 0.5), (0.5, 0.85), (0.85, 0.35)] {
                let at = [b[0] + u * (b[2] - b[0]), b[1] + v * (b[3] - b[1])];
                tap(&mut a, at);
                assert!(a.held.is_some() && a.run.as_ref().unwrap().plant.relief_ok, "{f:?} {size:?} {u} {v}: karta {:?}", a.held);
                tap(&mut a, at);
                assert!(a.held.is_none(), "{f:?} {size:?} {u} {v}: karta sie nie zamyka");
            }
            if f != Fuel::Pwr { continue }
            // Kazda pompa i kazdy zawor PWR reaguje na stukniecie w swoj srodek, a sasiad stoi.
            let see = |a: &App| { let p = &a.run.as_ref().unwrap().plant; let mut v = vec![p.relief_ok, p.injection_ok, p.isolate, p.bypass_auto, a.held.is_some()]; v.extend(p.pumps.iter().map(|x| x.on)); v };
            for i in a.plan.items.clone().into_iter().filter(|i| matches!(i.kind, Kind::Relief | Kind::Pump | Kind::Valve)) {
                // Stojacy telefon pokazuje kawalek elektrowni, a reszte sie przesuwa.
                let at = a.screen(i.center(), size[0], size[1]);
                if at[0] < 0.0 || at[0] > size[0] { continue }
                let was = see(&a);
                tap(&mut a, i.center());
                let new = see(&a);
                let changed: Vec<usize> = (0..was.len()).filter(|&n| was[n] != new[n]).collect();
                let want = match (i.kind, a.check.gear(i.id).0) { (Kind::Relief, _) => 0, (_, Role::Injection) => 1, (Kind::Valve, Role::Main) => 2, (Kind::Valve, _) => 3, _ => 5 + a.run.as_ref().unwrap().plant.pumps.iter().position(|x| x.id == i.id).unwrap() };
                assert_eq!(changed, [want], "{size:?} {:?} {:?}", i.kind, a.check.gear(i.id).0);
                // Od nowa, zeby skutki poprzedniego stukniecia nie mieszaly sie z nastepnym.
                a.start();
                rest(&mut a, 60);
            }
        }
    }
}

/// Przycisk Wstecz telefonu zdejmuje po jednej rzeczy i dopiero z listy projektow wychodzi z gry.
#[test]
fn wstecz_cofa_po_kroku() {
    let mut a = phone("wstecz");
    assert!(!a.step_back(), "na starcie nie ma dokad wracac");
    a.open(Plan::ready(Fuel::Bwr));
    a.start();
    idle(&mut a, 2);
    drawer(&mut a, false);
    assert!(a.step_back() && !a.drawn() && a.run.is_some(), "najpierw szuflada");
    assert!(a.step_back() && a.run.is_none() && !a.menu, "potem praca");
    assert!(a.step_back() && a.menu, "potem lista");
    assert!(!a.step_back() && a.menu, "z listy wychodzi sie z gry");
    // Lista otwarta przyciskiem lezy na projekcie.
    a.menu = false;
    idle(&mut a, 2);
    let skala = a.scale;
    finger(&mut a, [60.0 * skala, 36.0 * skala], &[]);
    assert!(a.menu, "przycisk Projekty");
    assert!(a.step_back() && !a.menu, "powrot do projektu");
    // Lekcja nie przepada.
    a.learn(0);
    idle(&mut a, 2);
    for _ in 0..4 { if a.menu { break } assert!(a.step_back()) }
    assert!(a.menu && a.lesson.is_some());
    std::fs::remove_dir_all(&a.folder).unwrap();
}
