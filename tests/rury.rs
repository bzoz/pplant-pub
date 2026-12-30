//! Laczenie rur na ekranie: rura zaczeta albo skonczona na innej rurze robi rozgalezienie.

use elektrownia::app::{App, Input, Tool};
use elektrownia::plan::{Fuel, Kind, Plan, Role, Tap};

const SCREENS: [(f32, f32, bool, f32); 3] = [(1920.0, 1080.0, false, 1.0), (1170.0, 2340.0, true, 3.0), (2532.0, 1170.0, true, 3.0)];

struct Hand {
    a: App,
    w: f32,
    h: f32,
    touch: bool,
}
impl Hand {
    fn new((w, h, touch, dpi): (f32, f32, bool, f32), plan: Plan) -> Hand {
        let mut a = App::new();
        a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-rury-{w}"));
        a.dpi = dpi;
        a.open(plan);
        let mut q = Hand { a, w, h, touch };
        q.idle(5);
        q
    }
    fn idle(&mut self, n: usize) {
        for _ in 0..n { self.a.frame(&Input { touch: self.touch, mouse: [-1.0e6; 2], ..Default::default() }, self.w, self.h, 1.0 / 60.0); }
    }
    fn click(&mut self, p: [f32; 2]) {
        let at = self.a.screen(p, self.w, self.h);
        let t = self.touch;
        self.a.frame(&Input { mouse: at, pressed: true, left: true, touch: t, ..Default::default() }, self.w, self.h, 1.0 / 60.0);
        self.a.frame(&Input { mouse: at, released: true, touch: t, tap: t, ..Default::default() }, self.w, self.h, 1.0 / 60.0);
        self.idle(2);
    }
}

/// BWR bez kawalka obejscia od reaktora do zaworu i srodek tego zaworu.
fn severed() -> (Plan, u32) {
    let mut p = Plan::direct(Fuel::Bwr);
    let c = p.check();
    let by = c.chains.iter().find(|c| c.role == Role::Bypass).unwrap();
    let (pipe, valve) = (by.pipes[0].0, by.gear[0].0);
    p.pipes.retain(|q| q.id != pipe);
    (p, valve)
}

#[test]
fn obejscie_z_rury_parowej_kliknieciami() {
    for s in SCREENS {
        // Raz od rury do zaworu, raz od zaworu do rury.
        for back in [false, true] {
            let (plan, valve) = severed();
            let mut h = Hand::new(s, plan.clone());
            let port = h.a.plan.end((valve, 0)).unwrap().at;
            let mut way = [[340.0, 70.0], port];
            if back { way.reverse() }
            h.a.tool = Tool::Pipe;
            for p in way { h.click(p) }
            let c = &h.a.check;
            assert!(h.a.plan.first(Kind::Joint).is_some() && c.bypass && c.ready(), "{s:?} {back} {:?}", c.notes);
            // Mysz zostawia narzedzie w rece na nastepna rure, dotyk je odklada.
            assert_eq!(h.a.tool, if s.2 { Tool::Select } else { Tool::Pipe });
            // Uruchomiona elektrownia pracuje i daje prad.
            h.a.start();
            h.idle(60);
            let r = h.a.run.as_mut().unwrap();
            r.plant.run(300.0);
            assert!(r.plant.scram.is_none() && r.plant.electric > 1000.0, "{:?}", r.plant.events);
            h.idle(5);
        }
    }
}

/// Zasilajacej wody nie da sie wpuscic do rury parowej, a klikniecie nic nie psuje.
#[test]
fn pary_i_wody_nie_da_sie_polaczyc() {
    let mut h = Hand::new(SCREENS[0], Plan::preset(Fuel::Bwr));
    let c = h.a.check.clone();
    let feed = h.a.plan.pipes.iter().filter(|q| c.role(q.id).0 == Role::Feed).flat_map(|q| h.a.plan.path(q).windows(2).map(|s| [(s[0][0] + s[1][0]) / 2.0, (s[0][1] + s[1][1]) / 2.0]).collect::<Vec<_>>())
        .find_map(|p| h.a.plan.branch_at(p, 2.0)).unwrap();
    let before = h.a.plan.clone();
    h.a.tool = Tool::Pipe;
    h.click([340.0, 70.0]);
    h.click(feed);
    assert_eq!(h.a.plan, before);
    assert_eq!(h.a.tool, Tool::Pipe);
}

/// Klikniecie rozgalezienia tylko je wybiera, a w pracy niczego nie wylacza.
#[test]
fn klikniecie_rozgalezienia_nic_nie_psuje() {
    let mut p = Plan::preset(Fuel::Bwr);
    let c = p.check();
    let line = c.chains.iter().find(|c| c.role == Role::Injection).unwrap().clone();
    // Wyzej stojacy zbiornik ma dosc dluga rure.
    let one = p.first(Kind::Injection).unwrap().id;
    p.items.iter_mut().find(|i| i.id == one).unwrap().at[1] -= 100.0;
    let one = p.item(one).unwrap().clone();
    let q = p.pipes.iter().find(|q| q.id == line.pipes[0].0).unwrap().clone();
    let at = p.path(&q).windows(2).find_map(|s| p.branch_at([(s[0][0] + s[1][0]) / 2.0, (s[0][1] + s[1][1]) / 2.0], 2.0)).unwrap();
    let two = p.add(Kind::Injection, [one.at[0], one.at[1] - 200.0]);
    let (p, _) = p.tie(Tap::Port((two, 0)), Tap::Pipe(at), &[]).unwrap();
    for s in SCREENS {
        let mut h = Hand::new(s, p.clone());
        let i = h.a.plan.first(Kind::Joint).unwrap().clone();
        h.click(i.center());
        assert_eq!(h.a.plan, p, "{s:?}");
        h.a.start();
        h.idle(5);
        h.click(i.center());
        assert!(h.a.run.as_ref().unwrap().plant.injection_ok, "{s:?}");
    }
}
