//! Siatka rozmiarow: elektrownia sama staje albo nie daje mocy dokladnie wtedy, gdy Sprawdzenie projektu o tym mowi.

use elektrownia::plan::{Fuel, Kind, Level, Plan, Role};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

/// Uwagi, ktore zapowiadaja, ze projekt nie popracuje na pelnej mocy.
const STOPS: [&str; 5] = ["Turbina za mała", "Pompa zasilająca jest za słaba", "Skraplacz i chłodnia nie odbiorą", "Pompa obiegowa za słaba", "Wytwornica pary za mała"];

/// Gotowiec ze zmieniona szerokoscia (i wysokoscia rdzenia); `ring` to wydajnosc pompy obiegowej, `rest` powieksza maszyny i chlodzenie.
#[derive(Clone, Copy, Debug)]
struct Size {
    fuel: Fuel,
    core: [f32; 2],
    boiler: f32,
    ring: f32,
    cushion: f32,
    turbine: f32,
    rest: f32,
    bypass: bool,
}
const READY: Size = Size { fuel: Fuel::Pwr, core: [1.0; 2], boiler: 1.0, ring: 1.0, cushion: 1.0, turbine: 1.0, rest: 1.0, bypass: true };

fn build(s: Size) -> Plan {
    let mut p = Plan::preset(s.fuel);
    let c = p.check();
    let role = |id: u32| c.gear(id).0;
    if !s.bypass { p.items.retain(|i| !(i.kind == Kind::Valve && role(i.id) == Role::Bypass)) }
    for i in &mut p.items {
        let was = i.size;
        match i.kind {
            Kind::Core => {
                i.size = [was[0] * s.core[0], was[1] * s.core[1]];
                i.at = [i.at[0] - (i.size[0] - was[0]) / 2.0, i.at[1] - (i.size[1] - was[1])];
            }
            Kind::Boiler => i.size[0] *= s.boiler,
            Kind::Pressurizer => i.size[0] *= s.cushion,
            Kind::Turbine => {
                // Rosnie w strone reaktora, zeby wal dalej trafial w generator.
                let r = (s.turbine * s.rest).sqrt();
                i.size = [was[0] * r, was[1] * r];
                i.at = [i.at[0] - (i.size[0] - was[0]), i.at[1] - (i.size[1] - was[1]) / 2.0];
            }
            Kind::Condenser => {
                i.size[1] *= s.rest;
                i.at[1] -= i.size[1] - was[1];
            }
            Kind::Tower => i.size[0] *= s.rest.sqrt(),
            Kind::Pump if role(i.id) == Role::ColdLeg => i.power *= s.ring,
            Kind::Pump if role(i.id) == Role::Cold => i.power *= s.rest,
            _ => {}
        }
    }
    p
}

/// Siatki licza sie po kolei, kazda na pieciu watkach.
static TURN: Mutex<()> = Mutex::new(());

/// Liczy godzine pracy kazdego projektu. Zwraca, ile dziala i ile staje.
fn sweep(sizes: Vec<Size>) -> [usize; 2] {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let (next, wrong, seen) = (AtomicUsize::new(0), Mutex::new(vec![]), [AtomicUsize::new(0), AtomicUsize::new(0)]);
    std::thread::scope(|t| for _ in 0..5 {
        t.spawn(|| while let Some(&s) = sizes.get(next.fetch_add(1, Relaxed)) {
            let c = build(s).check();
            let mut m = c.plant().unwrap_or_else(|| panic!("{s:?} {:?}", c.notes));
            // O wlos od granicy wynik zalezy od drobiazgow, a awaria przychodzi po wielu godzinach.
            let b = m.spec.balance(c.fit());
            if (1.28..1.33).contains(&b.flow) { continue }
            let said: Vec<_> = c.notes.iter().filter(|n| n.0 == Level::Warn && STOPS.iter().any(|t| n.1.starts_with(t))).map(|n| n.1.clone()).collect();
            let t = m.primary.t;
            while m.time < 3600.0 && m.scram.is_none() && m.turbine_on { m.run(5.0) }
            let part = m.power() / m.spec.rated;
            let works = m.scram.is_none() && m.turbine_on && part > 0.95;
            seen[!works as usize].fetch_add(1, Relaxed);
            // Dzialajaca elektrownia zaczyna od rownowagi: woda w reaktorze nie zmienia temperatury.
            let calm = !works || (m.primary.t - t).abs() < 0.5;
            if works != said.is_empty() || !calm { wrong.lock().unwrap().push(format!("{s:?}: {:.0} s, moc {part:.2}, woda {t:.1} -> {:.1} C, {:?}, uwagi {said:?}", m.time, m.primary.t, m.events)) }
        });
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{} z {}:\n{}", wrong.len(), sizes.len(), wrong.join("\n"));
    let seen = seen.map(|n| n.into_inner());
    println!("dziala {}, staje {}", seen[0], seen[1]);
    seen
}

#[test]
fn uwagi_o_pwr_zgadzaja_sie_z_modelem() {
    let mut all = vec![];
    for core in [0.8, 1.0, 1.15, 1.33] {
        for (n, boiler) in [0.62, 0.8, 1.0, 1.3, 1.7].into_iter().enumerate() {
            for ring in [0.6, 1.0, 1.8] {
                for rest in [1.0, 1.8] {
                    // Stabilizator nie zmienia tego, czy elektrownia pracuje, wiec jego rozmiary ida po kolei.
                    let cushion = [0.7, 1.0, 1.4][(n + (ring * 5.0) as usize) % 3];
                    all.push(Size { core: [core, 1.0], boiler, ring, cushion, rest, ..READY });
                }
            }
        }
    }
    let [good, bad] = sweep(all);
    assert!(good > 60 && bad > 25, "{good} {bad}");
}

#[test]
fn uwagi_o_bwr_zgadzaja_sie_z_modelem() {
    let mut all = vec![];
    for core in [[0.667, 0.75], [0.85, 1.0], [1.0, 1.0], [1.15, 1.0], [1.5, 1.0]] {
        for turbine in [0.7, 1.0, 1.5, 3.0, 6.0] {
            for rest in [1.0, 2.0] { all.push(Size { fuel: Fuel::Bwr, core, turbine, rest, ..READY }) }
        }
        // Bez obejscia nadmiar pary nie ma dokad pojsc.
        for turbine in [0.85, 1.0, 1.3] { all.push(Size { fuel: Fuel::Bwr, core, turbine, bypass: false, ..READY }) }
    }
    let [good, bad] = sweep(all);
    assert!(good > 35 && bad > 8, "{good} {bad}");
}
