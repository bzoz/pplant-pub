//! Suwnica na glownym ekranie obslugiwana mysza i palcem: cala wymiana paliwa, a potem wypadek krytyczny i ratunek.
use elektrownia::app::{App, Input, Key};
use elektrownia::hall::{Spot, LIMIT};
use elektrownia::plan::{Fuel, Plan};
use elektrownia::plant::Trip;

/// Komputer, telefon pionowo i poziomo: szerokosc, wysokosc, gestosc.
const SCREENS: [(f32, f32, f32); 3] = [(1600.0, 900.0, 1.0), (1170.0, 2340.0, 3.0), (2532.0, 1170.0, 3.0)];

struct Hand {
    a: App,
    w: f32,
    h: f32,
}
impl Hand {
    fn frame(&mut self, i: Input) {
        self.a.frame(&Input { touch: self.a.dpi > 1.0, ..i }, self.w, self.h, 1.0 / 60.0);
    }
    fn wait(&mut self, n: usize) {
        for _ in 0..n { self.frame(Input { mouse: [-1.0e6; 2], ..Default::default() }) }
    }
    fn click(&mut self, at: [f32; 2]) {
        self.frame(Input { mouse: at, pressed: true, left: true, ..Default::default() });
        self.frame(Input { mouse: at, released: true, tap: self.a.dpi > 1.0, ..Default::default() });
    }
    fn key(&mut self, k: Key) {
        self.frame(Input { mouse: [-1.0e6; 2], keys: vec![k.into()], ..Default::default() });
    }
    fn loaded(&self) -> bool {
        self.a.run.as_ref().unwrap().hall.as_ref().unwrap().load.is_some()
    }
    /// Dwa klikniecia w miejsce: hak jedzie, a potem chwyta albo puszcza. Drugie klikniecie wypada, gdy hak jest juz na miejscu.
    fn work(&mut self, q: Spot) {
        let was = self.loaded();
        // Miejsce poza kadrem: gracz przelacza widok.
        for bay in [0, 2, 4, 1] {
            self.a.bay = bay;
            self.wait(90);
            if self.a.hall_at(q, self.w, self.h).is_some() { break }
        }
        let at = self.a.hall_at(q, self.w, self.h).unwrap();
        self.click(at);
        let hall = |b: &Hand| b.a.run.as_ref().unwrap().hall.as_ref().unwrap().clone();
        assert_eq!(hall(self).goal.and_then(|g| g.0), Some(q), "klikniecie {at:?} trafilo gdzie indziej: {:?}", self.a.message);
        for _ in 0..1500 { if hall(self).ready() { break } self.wait(1) }
        self.wait(30);
        let at = self.a.hall_at(q, self.w, self.h).unwrap();
        self.click(at);
        for _ in 0..1500 { if self.loaded() != was { break } self.wait(1) }
        assert!(self.loaded() != was, "{q:?}: {:?}", self.a.message);
        self.a.bay = 0;
        self.wait(60);
    }
}

fn hand(f: Fuel, (w, h, dpi): (f32, f32, f32), tag: usize) -> Hand {
    let mut a = App::new();
    a.dpi = dpi;
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-hala-{f:?}-{tag}"));
    a.open(Plan::ready(f));
    a.start();
    let mut b = Hand { a, w, h };
    b.wait(5);
    let r = b.a.run.as_mut().unwrap();
    r.plant.trip(Trip::Manual);
    r.plant.run(60.0);
    assert!(r.open_up());
    b.a.enter(true);
    b.wait(90);
    b
}

#[test]
fn wymiana_klikaniem() {
    std::thread::scope(|t| {
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Sub] {
            for (n, s) in SCREENS.into_iter().enumerate() {
                t.spawn(move || {
                    let mut b = hand(f, s, n);
                    let parts = b.a.run.as_ref().unwrap().hall.as_ref().unwrap().parts.len();
                    let room = b.a.run.as_ref().unwrap().hall.as_ref().unwrap().room();
                    // Zapas dni ma gorna granice, a nowy okret juz na niej stoi, wiec liczy sie samo wypalenie.
                    let burnt = |b: &Hand| b.a.run.as_ref().unwrap().plant.core.burn.iter().sum::<f64>();
                    let (old, days) = (burnt(&b), b.a.run.as_ref().unwrap().plant.left());
                    // Swieza kaseta do stojaka z borem, czesci na bok, wymiana, czesci z powrotem.
                    b.work(Spot::Truck(0));
                    b.work(Spot::Rack(0));
                    for n in 0..parts { b.work(Spot::Stack); b.work(Spot::Rest(n)) }
                    b.wait(200);
                    b.work(Spot::Core(1));
                    b.work(Spot::Rack(room - 1));
                    b.work(Spot::Rack(0));
                    b.work(Spot::Core(1));
                    for n in (0..parts).rev() { b.work(Spot::Rest(n)); b.wait(200); b.work(Spot::Stack) }
                    let r = b.a.run.as_mut().unwrap();
                    let h = r.hall.as_ref().unwrap();
                    assert!(h.blocked(&r.plant).is_none() && h.changed == 1 && h.accidents == 0 && h.pool.k < LIMIT, "{:?}", h.blocked(&r.plant));
                    r.close_up();
                    assert!(r.plant.left() >= days, "{days} -> {}", r.plant.left());
                    assert!(burnt(&b) < old, "{old} -> {}", burnt(&b));
                });
            }
        }
    });
}

#[test]
fn trzy_swieze_kasety_obok_siebie() {
    let mut b = hand(Fuel::Bwr, SCREENS[0], 9);
    b.a.run.as_mut().unwrap().hall.as_mut().unwrap().racks = Default::default();
    for n in 0..3 { b.work(Spot::Truck(n)); if n < 2 { b.work(Spot::Rack(6 + n)) } }
    let at = b.a.hall_at(Spot::Rack(8), b.w, b.h).unwrap();
    b.click(at);
    b.wait(900);
    let hall = |b: &Hand| b.a.run.as_ref().unwrap().hall.as_ref().unwrap().clone();
    assert!(hall(&b).live && hall(&b).accidents == 1 && hall(&b).dose > 50.0, "{:?}", hall(&b).pool);
    // Dlugi wypadek niszczy paliwo.
    b.wait(4000);
    assert!(hall(&b).racks.iter().flatten().all(|r| r.broken) && hall(&b).accidents == 1);
    // Strzalka w gore wyciaga kasete i reakcja gasnie.
    b.key(Key::Up);
    b.wait(900);
    assert!(!hall(&b).live && hall(&b).pool.k < 1.0, "{:?}", hall(&b).pool);
}
