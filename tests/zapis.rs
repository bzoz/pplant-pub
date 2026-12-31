//! Praca gracza nie ginie: projekty, kopie robocze, rysunki zlecen i program z dyzuru.
use elektrownia::app::{App, Input};
use elektrownia::order::TOWN;
use elektrownia::pilot::Program;
use elektrownia::plan::{Fuel, Kind, Plan};
use elektrownia::shift::DAY;

const AWAY: [f32; 2] = [-1.0e6; 2];
const PC: [f32; 3] = [1920.0, 1080.0, 1.0];
const MINE: &str = "def krok(e):\n    e.moc_zadana = 0.77\n";

struct Game(App, [f32; 3]);
impl std::ops::Deref for Game {
    type Target = App;
    fn deref(&self) -> &App { &self.0 }
}
impl std::ops::DerefMut for Game {
    fn deref_mut(&mut self) -> &mut App { &mut self.0 }
}
impl Drop for Game {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0.folder); }
}
fn game(name: &str, screen: [f32; 3]) -> Game {
    let mut a = App::new();
    a.dpi = screen[2];
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-zapis-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&a.folder);
    Game(a, screen)
}
impl Game {
    fn step(&mut self, i: Input) {
        let [w, h, dpi] = self.1;
        self.0.frame(&Input { touch: dpi > 1.0, ..i }, w, h, 1.0 / 60.0);
    }
    fn idle(&mut self, n: usize) {
        for _ in 0..n { self.step(Input { mouse: AWAY, ..Default::default() }) }
    }
    fn click(&mut self, at: [f32; 2]) {
        self.step(Input { mouse: at, pressed: true, left: true, ..Default::default() });
        self.step(Input { mouse: at, released: true, tap: true, ..Default::default() });
        self.idle(1);
    }
    /// Ta sama gra po zamknieciu i ponownym otwarciu.
    fn again(&self) -> Game {
        let mut a = App::new();
        a.dpi = self.1[2];
        // Osobny katalog, zeby koniec jednej gry nie skasowal drugiej.
        a.folder = self.folder.with_extension("nowa");
        let _ = std::fs::remove_dir_all(&a.folder);
        std::fs::create_dir_all(&a.folder).unwrap();
        for e in std::fs::read_dir(&self.folder).unwrap().flatten() { std::fs::copy(e.path(), a.folder.join(e.file_name())).unwrap(); }
        Game(a, self.1)
    }
    /// Wszystkie pliki z tym tekstem.
    fn holding(&self, text: &str) -> Vec<String> {
        let all = std::fs::read_dir(&self.folder).into_iter().flatten().flatten().filter(|e| e.path().is_file());
        all.filter(|e| std::fs::read_to_string(e.path()).unwrap().contains(text)).map(|e| e.file_name().into_string().unwrap()).collect()
    }
    fn holding_file(&self, text: &str) -> bool {
        self.holding(text).len() == 1
    }
    /// Zmiana, ktora latwo znalezc w pliku.
    fn rework(&mut self, power: f32) {
        let id = self.plan.first(Kind::Pump).unwrap().id;
        self.plan.item_mut(id).unwrap().power = power;
        self.check = self.plan.check();
        self.step(Input { mouse: AWAY, released: true, ..Default::default() });
    }
    /// Prostokaty na ekranie o tej wysokosci.
    fn boxes(&mut self, high: f32) -> Vec<[f32; 4]> {
        let s = self.scale;
        self.paint().shapes.iter().filter(|q| q.geo[0] == 0.0 && (q.ab[3] - q.ab[1] - high * s).abs() < 0.6).map(|q| q.ab).collect()
    }
    /// Srodki wszystkich przyciskow z listy projektow, takze tych poza ekranem.
    fn list(&mut self) -> Vec<[f32; 2]> {
        // Lista rysuje sie po kartach gotowych reaktorow, ktore sa wysokie na 330 albo 372.
        let s = self.scale;
        let all: Vec<_> = self.paint().shapes.iter().filter(|q| q.geo[0] == 0.0).map(|q| q.ab).collect();
        let tall = |r: &[f32; 4], h: f32| (r[3] - r[1] - h * s).abs() < 0.6;
        let from = all.iter().rposition(|r| tall(r, 330.0) || tall(r, 372.0)).unwrap();
        let mut v: Vec<_> = all[from..].iter().filter(|r| tall(r, 48.0)).map(|r| [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0]).collect();
        v.dedup();
        v
    }
    fn file(&self, name: &str) -> String {
        std::fs::read_to_string(self.folder.join(name)).unwrap()
    }
    fn files(&self) -> Vec<String> {
        let mut v = self.holding("");
        v.sort();
        v
    }
    /// Tak zapisywala projekty poprzednia wersja gry.
    fn many(&mut self, n: usize) {
        std::fs::create_dir_all(&self.folder).unwrap();
        for n in 1..=n {
            let p = Plan { name: format!("Projekt {n:02}"), ..Plan::preset(Fuel::Test) };
            std::fs::write(self.folder.join(format!("Projekt_{n:02}.json")), p.save()).unwrap();
        }
    }
    fn menu(&mut self) {
        self.menu = true;
        self.idle(2);
        self.bottom();
    }
    /// Przewija menu na sam dol.
    fn bottom(&mut self) {
        let [w, h, _] = self.1;
        for _ in 0..60 { self.step(Input { mouse: [w / 2.0, h / 2.0], wheel: -5.0, ..Default::default() }) }
        self.idle(1);
    }
}
fn mine() -> Option<Program> {
    Some(Program { on: true, text: MINE.into(), own: None })
}

#[test]
fn wlasny_program_czeka_na_nastepny_dyzur() {
    let mut a = game("dyzur", [1600.0, 900.0, 1.0]);
    a.duty(3);
    a.set_program(mine());
    a.run.as_mut().unwrap().plant.time = DAY - 0.05;
    a.idle(3);
    assert!(a.run.as_ref().unwrap().shift.as_ref().unwrap().done);
    // Zakoncz, a potem znowu karta dyzuru.
    let leave = a.boxes(46.0).into_iter().filter(|r| r[0] > 500.0 && r[2] - r[0] > 60.0).min_by(|a, b| a[0].total_cmp(&b[0])).unwrap();
    a.click([leave[0] + 20.0, leave[1] + 10.0]);
    assert!(a.run.is_none() && a.menu);
    // Nad zleceniami stoi jeszcze karta nowego gracza.
    let low = 490.0 + 136.0 * a.scale;
    a.click([1331.0, low]);
    assert!(a.run.as_ref().is_some_and(|r| r.shift.is_some()));
    assert_eq!(a.plan.program.as_ref().and_then(|p| p.mine()), Some(MINE));
    let mut b = a.again();
    b.duty(4);
    assert_eq!(b.plan.program.as_ref().and_then(|p| p.mine()), Some(MINE), "po ponownym otwarciu gry");
}

#[test]
fn zapis_nie_nadpisuje_innego_projektu() {
    let mut a = game("nadpis", PC);
    a.open(Plan::preset(Fuel::Bwr));
    a.rework(0.71);
    a.save();
    assert_eq!(a.holding("0.71").len(), 1);
    a.duty(3);
    a.save();
    assert_eq!(a.holding("0.71").len(), 1, "przerobiony projekt zniknal");
}

#[test]
fn niezapisany_projekt_nie_ginie() {
    let mut a = game("karta", PC);
    a.open(Plan::preset(Fuel::Bwr));
    a.rework(0.71);
    a.idle(80);
    assert_eq!(a.holding("0.71").len(), 1, "zamkniecie okna w tej chwili zabiera projekt");
    a.menu = true;
    a.idle(1);
    let card = a.boxes(372.0)[0];
    a.click([(card[0] + card[2]) / 2.0, card[1] + 20.0]);
    assert!(!a.menu && a.plan == Plan::ready(Fuel::Pool));
    assert_eq!(a.holding("0.71").len(), 1);
}

#[test]
fn program_zmieniony_w_pracy_trafia_do_zlecenia() {
    let mut a = game("zlecenie", PC);
    a.take(TOWN);
    a.start();
    a.idle(1);
    a.set_program(mine());
    a.idle(80);
    assert!(a.run.is_some());
    assert_eq!(a.holding("0.77"), ["zlecenie-1.txt"]);
}

/// Widok 3D dostaje dokladnie to, co jest na rysunku: niezapisane i niegotowe tez. Praca gracza zostaje, jaka byla.
#[test]
fn widok_3d_dostaje_rysunek() {
    for screen in [PC, [1366.0, 768.0, 1.0], [1080.0, 2340.0, 3.0], [2340.0, 1080.0, 3.0]] {
        let mut a = game(&format!("widok-{}", screen[0]), screen);
        let small = screen[2] > 1.0;
        a.menu = false;
        a.idle(2);
        // Na duzym ekranie poznaje sie go po szerokosci, a na telefonie jest ostatni w dolnym pasku.
        let button = |a: &mut Game| {
            let s = a.scale;
            let all: Vec<_> = a.boxes(if small { 52.0 } else { 38.0 }).into_iter().filter(|b| if small { b[1] > screen[1] - 72.0 * s } else { b[1] < 72.0 * s && (b[2] - b[0] - 112.0 * s).abs() < 0.6 }).collect();
            all.iter().copied().max_by(|a, b| a[0].total_cmp(&b[0])).map(|b| (all.len(), [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0], b[2] <= screen[0]))
        };
        let without = button(&mut a).map_or(0, |b| b.0);
        a.solid = true;
        a.idle(1);
        let (with, at, inside) = button(&mut a).unwrap();
        assert!(with > without && inside, "{screen:?}: {without} {with}");
        let id = a.plan.first(Kind::Turbine).unwrap().id;
        a.plan.remove(id);
        a.rework(0.61);
        assert!(!a.check.ready(), "{screen:?}");
        a.click(at);
        assert_eq!(a.visit.take().as_deref(), Some("vr/?plik=widok-3d.txt&pl"), "{screen:?}");
        let drawn = |a: &Game| Plan::load(&std::fs::read_to_string(a.folder.join("widok-3d.txt")).unwrap()).unwrap();
        assert!(drawn(&a).items == a.plan.items && drawn(&a).pipes == a.plan.pipes && !a.menu, "{screen:?}");
        // W czasie pracy tez, a powrot do projektu niczego nie psuje.
        a.plan = Plan::ready(Fuel::Pwr);
        a.check = a.plan.check();
        a.start();
        a.idle(2);
        let (_, at, _) = button(&mut a).unwrap();
        a.click(at);
        assert!(a.visit.take().is_some_and(|v| !v.contains("awaria")) && a.run.is_some() && drawn(&a).items == a.plan.items, "{screen:?}");
        // Druga strona rusza od nowa, wiec w czasie awarii mowi, ze ta czeka w grze.
        a.run.as_mut().unwrap().plant.trip(elektrownia::plant::Trip::Manual);
        a.idle(1);
        a.click(at);
        assert!(a.visit.take().unwrap().ends_with("&awaria"), "{screen:?}");
        a.click([if small { 160.0 * a.scale } else { screen[0] / 2.0 - 75.0 * a.scale }, 36.0 * a.scale]);
        assert!(a.run.is_none(), "{screen:?}");
        // Pusta kartka: nie ma czego pokazac.
        a.plan.items.clear();
        a.plan.pipes.clear();
        a.check = a.plan.check();
        a.idle(2);
        let (_, at, _) = button(&mut a).unwrap();
        a.click(at);
        assert!(a.visit.is_none() && a.message.as_ref().unwrap().0.contains("nic jeszcze nie ma"), "{screen:?}");
    }
}

#[test]
fn lista_pokazuje_wszystkie_projekty() {
    for screen in [PC, [2560.0, 1440.0, 1.0], [1080.0, 2340.0, 3.0], [2340.0, 1080.0, 3.0]] {
        let mut a = game(&format!("lista-{}", screen[0]), screen);
        a.many(23);
        a.menu();
        let all = a.list();
        assert_eq!(all.len(), 23, "{screen:?}");
        // Pasek gorny lezy na przewinietej liscie, a na samym dole widac jej koniec.
        assert!(all[22][1] > 72.0 * a.scale && all[22][1] < screen[1], "{screen:?}: {all:?}");
        a.click(all[22]);
        assert_eq!(a.plan.name, "Projekt 23", "{screen:?}");
        // Pierwszy tez da sie otworzyc: kawalek wyzej.
        a.menu();
        let mut at = a.list()[0];
        while at[1] < 100.0 * a.scale {
            a.step(Input { mouse: [screen[0] / 2.0, screen[1] / 2.0], wheel: 1.0, ..Default::default() });
            at = a.list()[0];
        }
        a.click(at);
        assert_eq!(a.plan.name, "Projekt 01", "{screen:?}");
    }
}

/// Pasek z boku menu przewija je mysza bez kolka.
#[test]
fn menu_przewija_sie_paskiem() {
    let mut a = game("pasek", PC);
    a.many(23);
    a.menu = true;
    a.idle(2);
    let was = a.boxes(372.0)[0][1];
    a.step(Input { mouse: [PC[0] - 10.0, PC[1] - 10.0], pressed: true, left: true, ..Default::default() });
    a.step(Input { mouse: [PC[0] - 10.0, PC[1] - 10.0], released: true, ..Default::default() });
    a.idle(1);
    let now = a.boxes(372.0)[0][1];
    assert!(a.menu && now < was - 50.0, "{was} {now}");
}

/// Kopia czeka na liscie takze po zamknieciu gry, a Ctrl+S zapisuje ja do wlasnego pliku.
#[test]
fn kopia_wraca_do_swojego_projektu() {
    let mut a = game("kopia", PC);
    a.open(Plan { name: "Moja".into(), ..Plan::preset(Fuel::Bwr) });
    a.rework(0.71);
    a.save();
    assert_eq!(a.files(), ["Moja.json"]);
    // Zmiana bez zapisu i zamkniecie okna.
    a.rework(0.72);
    assert!(a.leave());
    assert_eq!(a.files(), ["Moja.json", "kopia-1.txt"]);
    let mut b = a.again();
    b.remind();
    assert!(b.message.is_some());
    b.menu();
    let first = b.list()[1];
    b.click(first);
    assert!(b.plan.name == "Moja" && b.plan.save().contains("0.72"), "{}", b.plan.name);
    b.save();
    assert!(b.files() == ["Moja.json"] && b.file("Moja.json").contains("0.72"));
    // Cofniecie zmiany nie zostawia niepotrzebnej kopii.
    b.rework(0.73);
    assert!(b.leave() && b.files().len() == 2);
    b.rework(0.72);
    assert!(b.leave() && b.files() == ["Moja.json"]);
}

/// Kazdy porzucony projekt ma wlasna kopie, a kopii nie nadpisuje gotowiec o tej samej nazwie.
#[test]
fn kopie_nie_nadpisuja_sie() {
    let mut a = game("kopie", PC);
    for power in [0.71, 0.72, 0.73] {
        a.open(Plan::preset(Fuel::Bwr));
        a.rework(power);
    }
    a.open(Plan::preset(Fuel::Pwr));
    assert_eq!(a.files(), ["kopia-1.txt", "kopia-2.txt", "kopia-3.txt"]);
    // Pierwszy na liscie jest najnowszy. Usun dziala dopiero za drugim razem.
    a.menu();
    let bin = a.list()[0];
    a.click(bin);
    assert_eq!(a.files().len(), 3);
    a.click(bin);
    assert!(a.menu && a.files() == ["kopia-1.txt", "kopia-2.txt"] && a.holding("0.73").is_empty());
    // Usunieta kopia otwartego projektu nie wraca sama.
    a.open_file("kopia-2.txt");
    a.menu();
    let bin = a.list()[0];
    a.click(bin);
    a.click(bin);
    a.open(Plan::preset(Fuel::Pwr));
    assert_eq!(a.files(), ["kopia-1.txt"]);
}

#[test]
fn zajeta_nazwa_dostaje_numer() {
    let mut a = game("numer", PC);
    let name = |n: &str| Plan { name: n.into(), ..Plan::preset(Fuel::Bwr) };
    a.open(name("Moja"));
    a.rework(0.71);
    a.save();
    a.open(name("Moja"));
    a.rework(0.72);
    a.save();
    assert!(a.plan.name == "Moja 2" && a.files() == ["Moja.json", "Moja_2.json"]);
    // Nastepny zapis trafia juz do tego samego pliku.
    a.rework(0.73);
    a.save();
    assert!(a.files() == ["Moja.json", "Moja_2.json"] && a.file("Moja.json").contains("0.71") && a.file("Moja_2.json").contains("0.73"));
    // Plik zmieniony poza ta gra, na przyklad w drugiej karcie przegladarki, tez zostaje.
    std::fs::write(a.folder.join("Moja_2.json"), "cudze").unwrap();
    a.rework(0.74);
    a.save();
    assert!(a.file("Moja_2.json") == "cudze" && a.holding("0.74").len() == 1);
    // Bez nazwy plik nie trafilby na liste.
    a.open(name(""));
    a.rework(0.75);
    a.save();
    assert_eq!(a.holding("0.75"), ["Nowy_projekt.json"]);
    // Zlecenie zachowuje nazwe miasta, a dwa zapisy pod rzad to jeden odpis.
    a.take(TOWN);
    std::fs::write(a.folder.join("Miasteczko.json"), "cudze").unwrap();
    a.rework(0.76);
    a.save();
    a.rework(0.77);
    a.save();
    assert!(a.plan.name == "Miasteczko" && a.holding("0.76").is_empty());
    assert_eq!(a.holding("0.77").len(), 2, "odpis i plik zlecenia");
}

/// Nieudany zapis nie udaje udanego, nie rusza starego pliku i nie pozwala stracic projektu bez ostrzezenia.
#[test]
fn nieudany_zapis() {
    let mut a = game("blad", PC);
    a.open(Plan { name: "Moja".into(), ..Plan::preset(Fuel::Bwr) });
    a.rework(0.71);
    a.save();
    let old = a.file("Moja.json");
    // Katalog na miejscu pliku pomocniczego: zapis nie moze sie nawet zaczac.
    let block = |n: &str| std::path::PathBuf::from(n).with_extension(format!("{}.tmp", std::process::id()));
    for n in ["Moja", "kopia-1"] { std::fs::create_dir_all(a.folder.join(block(n))).unwrap() }
    a.rework(0.72);
    a.save();
    assert!(a.message.as_ref().unwrap().0.starts_with("Nie udało się zapisać:"), "{:?}", a.message);
    assert_eq!(a.file("Moja.json"), old);
    // Karta w menu za pierwszym razem ostrzega.
    a.menu = true;
    a.idle(1);
    let card = a.boxes(372.0)[0];
    let at = [(card[0] + card[2]) / 2.0, card[1] + 20.0];
    a.click(at);
    assert!(a.menu && a.plan.name == "Moja" && a.message.as_ref().unwrap().0.contains("stracisz"), "{:?}", a.message);
    a.click(at);
    assert!(!a.menu && a.plan.name != "Moja");
    // Gdy dysk znow dziala, okno zamyka sie bez pytania.
    a.open(Plan { name: "Moja".into(), ..Plan::preset(Fuel::Bwr) });
    a.rework(0.73);
    assert!(!a.leave());
    std::fs::remove_dir(a.folder.join(block("kopia-1"))).unwrap();
    assert!(a.leave() && a.holding_file("0.73"));
}

/// Lekcja nie zostawia kopii i nie rusza tego, co zapisal gracz.
#[test]
fn lekcja_nie_rusza_pracy_gracza() {
    let mut a = game("lekcja", PC);
    a.duty(3);
    a.set_program(mine());
    a.idle(80);
    a.open(Plan::preset(Fuel::Bwr));
    a.rework(0.71);
    a.learn(0);
    let was: Vec<_> = a.files().iter().map(|f| a.file(f)).collect();
    assert_eq!(a.files(), ["dyzur-program.txt", "kopia-1.txt"]);
    let duties = elektrownia::lesson::COURSES.iter().position(|c| c.order().is_none() && c.steps.len() > 3 && c.fuel == Fuel::Bwr).unwrap();
    for n in [0, 1, duties] {
        a.learn(n);
        a.plan = Plan::preset(Fuel::Bwr);
        a.set_program(Some(Program { on: true, text: "x = 1\n".into(), own: None }));
        a.rework(0.72);
        a.idle(80);
        // Przerwij albo Zakoncz.
        let c = a.lesson.as_ref().unwrap().card;
        a.click([c[0] + 80.0 * 0.75, c[1] + c[3] - 39.0 * 0.75]);
        assert!(a.lesson.is_none());
        a.idle(80);
    }
    // Zostaje tylko zakladka przerwanej lekcji.
    let now: Vec<_> = a.files().into_iter().filter(|f| f != "lekcja.json").collect();
    assert!(was == now.iter().map(|f| a.file(f)).collect::<Vec<_>>(), "{now:?}");
    a.duty(4);
    assert_eq!(a.plan.program.as_ref().and_then(|p| p.mine()), Some(MINE));
}

/// Elektrownia z dyzuru przerobiona w projekcie to juz praca gracza; sam dyzur nie zostawia kopii.
#[test]
fn dyzur_zostawia_kopie_tylko_po_przerobce() {
    let mut a = game("przerobka", PC);
    a.duty(3);
    a.set_program(mine());
    a.idle(80);
    a.duty(4);
    assert!(a.run.as_ref().unwrap().plant.pilot.is_some(), "nastepny dyzur bierze program razem z wlacznikiem");
    assert_eq!(a.files(), ["dyzur-program.txt"]);
    a.run = None;
    a.rework(0.71);
    a.duty(5);
    assert_eq!(a.files(), ["dyzur-program.txt", "kopia-1.txt"]);
    assert!(a.plan.program.as_ref().is_some_and(|p| !p.on && p.mine() == Some(MINE)));
}

/// Rysunek bez rdzenia zostaje, a pliku, ktorego gra nie umie odczytac, nie zastepuje po cichu gotowiec.
#[test]
fn nieczytelny_rysunek_zlecenia_zostaje() {
    let mut a = game("miasto", PC);
    std::fs::create_dir_all(&a.folder).unwrap();
    let mut p = Plan { name: "Bez rdzenia".into(), ..Plan::preset(Fuel::Bwr) };
    let core = p.first(Kind::Core).unwrap().id;
    p.remove(core);
    std::fs::write(a.folder.join("zlecenie-1.txt"), p.save()).unwrap();
    // Rozebrany rysunek to tez praca gracza.
    a.take(TOWN);
    assert!(a.plan == p, "{}", a.plan.name);
    a.open(Plan::preset(Fuel::Pwr));
    std::fs::write(a.folder.join("zlecenie-1.txt"), "zepsute").unwrap();
    a.take(TOWN);
    assert_eq!(a.holding("zepsute").len(), 2);
}

/// Numer dochodzi do nazwy w jezyku gry, bo takiej nie ma w tlumaczeniach.
#[test]
fn zapis_po_angielsku() {
    let mut a = game("en", PC);
    elektrownia::tr::set_english(true);
    a.open(Plan::preset(Fuel::Bwr));
    a.rework(0.71);
    a.save();
    a.open(Plan::preset(Fuel::Bwr));
    a.rework(0.72);
    a.save();
    let name = a.plan.name.clone();
    elektrownia::tr::set_english(false);
    assert_eq!(name, format!("{} 2", elektrownia::tr::table()["BWR, wodny wrzący"]));
}

/// Jedno klikniecie nie kasuje doby pracy: ani "Od nowa", ani "Projekt", ani karta w menu, ani zamkniecie okna.
#[test]
fn dyzur_nie_ginie_od_jednego_klikniecia() {
    for screen in [PC, [1080.0, 2340.0, 3.0]] {
        for order in [None, Some(TOWN), Some(elektrownia::order::METRO)] {
            let mut a = game(&format!("przerwa-{}-{order:?}", screen[0]), screen);
            let small = screen[2] > 1.0;
            match order {
                Some(n) => { a.take(n); a.order_duty(5) }
                None => a.duty(3),
            }
            a.idle(1);
            let s = a.scale;
            let project = if small { [140.0 * s, 36.0 * s] } else { [screen[0] / 2.0 - 75.0 * s, 36.0 * s] };
            let alive = |a: &Game| a.run.as_ref().is_some_and(|r| r.shift.is_some() && r.plant.time >= 3000.0);
            // Na samym poczatku nie ma czego zalowac.
            assert!(a.leave());
            a.run.as_mut().unwrap().plant.time = 3000.0;
            a.click(project);
            assert!(alive(&a) && a.message.as_ref().unwrap().0.contains("przepadnie"), "{screen:?} {order:?}");
            // Podwojne klikniecie to nie jest odpowiedz.
            a.click(project);
            assert!(alive(&a), "{screen:?} {order:?}");
            // Pytanie po chwili wygasa.
            a.idle(60 * 9);
            a.click(project);
            assert!(alive(&a));
            a.idle(40);
            a.click(project);
            assert!(a.run.is_none(), "{screen:?} {order:?}");

            match order {
                Some(_) => a.order_duty(5),
                None => a.duty(3),
            }
            a.run.as_mut().unwrap().plant.time = 3000.0;
            a.idle(1);
            assert!(!a.leave() && alive(&a), "zamkniecie okna");
            a.idle(60 * 9);
            if small { continue }
            let again = [80.0 * s, screen[1] - 44.0 * s];
            a.click(again);
            assert!(alive(&a), "{order:?}");
            a.idle(40);
            a.click(again);
            assert!(a.run.as_ref().unwrap().plant.time < 1000.0, "{order:?}");
        }
    }
}

/// Pod otwartym menu dyzur czeka, a po zamknieciu idzie dalej. Pauza gracza zostaje pauza.
#[test]
fn pod_menu_czas_stoi() {
    for order in [None, Some(elektrownia::order::METRO)] {
        let mut a = game(&format!("menu-{order:?}"), PC);
        match order {
            Some(n) => { a.take(n); a.order_duty(5) }
            None => a.duty(3),
        }
        a.idle(5);
        let now = |a: &Game| a.run.as_ref().unwrap().plant.time;
        a.menu = true;
        let was = now(&a);
        a.idle(30);
        assert!(now(&a) == was && !a.run.as_ref().unwrap().paused);
        a.menu = false;
        a.idle(5);
        assert!(now(&a) > was);
        a.run.as_mut().unwrap().paused = true;
        a.menu = true;
        a.idle(2);
        a.menu = false;
        a.idle(2);
        assert!(a.run.as_ref().unwrap().paused);
    }
}

/// Zapis sprzed zmiany: rura idzie prosto ze zbiornika do reaktora, a plik nie zna wersji.
fn before(p: &Plan, tank: Option<[f32; 2]>) -> String {
    let mut p = p.clone();
    let kit: Vec<u32> = p.items.iter().filter(|i| i.kind.inline() && p.kit(i.id)).map(|i| i.id).collect();
    for id in kit { p.remove(id) }
    // Tu stal zbiornik w dawnych gotowcach, a rura nie miala dodatkowych zakretow.
    if let Some(at) = tank {
        let id = p.first(Kind::Injection).unwrap().id;
        p.item_mut(id).unwrap().at = at;
        p.pipes.retain(|q| q.from.0 != id && q.to.0 != id);
        let v = p.first(Kind::Vessel).unwrap().id;
        p.join((id, 0), (v, 3), &[]);
    }
    let mut v: serde_json::Value = serde_json::from_str(&p.save()).unwrap();
    v.as_object_mut().unwrap().remove("age").expect("wersja zapisu");
    v.to_string()
}

#[test]
fn stary_zapis_dostaje_pompe_i_zawor_wtrysku() {
    let old = [(Fuel::Bwr, [-140.0, 420.0]), (Fuel::Pwr, [-140.0, 430.0]), (Fuel::Heavy, [-140.0, 430.0]), (Fuel::Sub, [-140.0, 430.0]), (Fuel::Rbmk, [-120.0, 340.0])];
    for (f, tank) in old.iter().flat_map(|&(f, at)| [(f, None), (f, Some(at))]) {
        let mut new = Plan::preset(f);
        if f != Fuel::Sub {
            new.equip(Kind::Injection, 0.0);
            new.equip(Kind::Accumulator, 200.0);
        }
        let q = Plan::load(&before(&new, tank)).unwrap();
        let (a, b) = (new.check(), q.check());
        assert!(b.injection && b.spare == (f != Fuel::Sub) && b.shut == b.spare && b.lines.iter().all(|l| l.gear.len() == 2 && l.need < 0.5), "{f:?} {:?} {:?}", b.lines, b.notes);
        assert!(a.notes == b.notes && a.pumps.len() == b.pumps.len() && q.standby().len() == b.lines.len(), "{f:?} {:?}", b.notes);
        assert_eq!(elektrownia::order::cost(&q), elektrownia::order::cost(&new), "{f:?}");
        // Nic na niczym nie stoi.
        for i in q.items.iter().filter(|i| q.kit(i.id)) {
            let (p, c) = (i.bounds(), |o: &&elektrownia::plan::Item| o.id != i.id && o.kind != Kind::Containment);
            for o in q.items.iter().filter(c) {
                let r = o.bounds();
                assert!(p[0] >= r[2] || r[0] >= p[2] || p[1] >= r[3] || r[1] >= p[3], "{f:?}: {:?} {p:?} na {:?} {r:?}", i.kind, o.kind);
            }
        }
        // Basen i suwnica tez doszly i da sie nimi wymienic paliwo.
        assert_eq!(elektrownia::refuel::suits(&q), !matches!(f, Fuel::Heavy | Fuel::Sub), "{f:?}");
        if elektrownia::refuel::suits(&q) { assert_eq!(elektrownia::refuel::site(&q, &b.spec.unwrap()).err(), None, "{f:?}") }
        // Drugi raz nic juz nie dochodzi.
        assert_eq!(Plan::load(&q.save()).unwrap(), q, "{f:?}");
    }
}

/// W nowym projekcie brak pompy to wybor gracza.
#[test]
fn nowy_zapis_zostaje_bez_pompy() {
    let mut p = Plan::preset(Fuel::Bwr);
    let pump = p.standby()[0];
    p.remove(pump);
    let q = Plan::load(&p.save()).unwrap();
    assert!(q == p && !q.check().injection);
}

/// Bez wyboru gracza gra mowi jezykiem systemu: po polsku albo po angielsku. Wybor gracza jest wazniejszy i przezywa ponowne uruchomienie.
#[test]
fn jezyk_systemu_i_wybor_gracza() {
    use elektrownia::app::Key;
    use elektrownia::tr::{english, polish};
    for (tag, yes) in [("pl", true), ("pl-PL", true), ("pl_PL.UTF-8", true), ("PL", true), ("en-US", false), ("de_DE", false), ("plt", false), ("C", false), ("", false)] { assert_eq!(polish(tag), yes, "{tag}") }
    let folder = std::env::temp_dir().join(format!("elektrownia-jezyk-{}", std::process::id()));
    let start = |system: bool| {
        let mut a = App::new();
        a.folder = folder.clone();
        a.greet(system);
        (a, english())
    };
    assert!(!start(true).1 && start(false).1);
    // W polskim systemie gracz przelacza na angielski.
    let mut a = start(true).0;
    a.frame(&Input { mouse: [-1.0e6; 2], keys: vec![Key::L.into()], ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0);
    assert!(english() && start(true).1 && start(false).1);
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(!start(true).1);
}
