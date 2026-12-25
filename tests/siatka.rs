//! Siatka rozmiarow: elektrownia sama staje albo nie daje mocy dokladnie wtedy, gdy Sprawdzenie projektu o tym mowi.

use elektrownia::plan::{Fuel, Kind, Level, Plan, Role};
use elektrownia::plant::Break;
use elektrownia::trial::{Case, Trial};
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

/// Obudowa roznej szerokosci i wysokosci. Zwraca jej wielkosc wzgledem najmniejszej dozwolonej, czy uwaga mowi, ze jest za mala, i najwyzsze cisnienie w awarii, przed ktora ostrzega.
fn squeeze(fuel: Fuel, core: f32, [w, h]: [f32; 2]) -> (f64, bool, f64) {
    let mut p = Plan::preset(fuel);
    for i in &mut p.items {
        let to = match i.kind { Kind::Core => [core, 1.0], Kind::Containment => [w, h], _ => continue };
        let new = [i.size[0] * to[0], i.size[1] * to[1]];
        i.at = [i.at[0] + (i.size[0] - new[0]) / 2.0, i.at[1] + i.size[1] - new[1]];
        i.size = new;
    }
    let c = p.check();
    let k = c.spec.unwrap();
    let said = c.notes.iter().any(|n| n.1.starts_with("Obudowa za mała"));
    let mut top = 0.0f64;
    // Urywa sie gruba rura: szczyt przychodzi po kilkunastu sekundach, a w PWR po poltorej minuty.
    let mut m = c.plant().unwrap();
    m.run(10.0);
    m.hole = Some(if fuel == Fuel::Bwr { Break::Water(0.6 * k.rated / 3926.0) } else { Break::Loop(0.3) });
    m.blackout();
    for _ in 0..240 { m.run(1.0); top = top.max(m.containment) }
    let pipe = top;
    if fuel != Fuel::Bwr {
        let mut t = Trial::new(Case::Worst, &c).unwrap();
        while t.done.is_none() { t.go(20.0); top = top.max(t.plant.containment) }
    }
    println!("{fuel:?} rdzen {core} obudowa {w}x{h}: {:.2}, granica {:.2}, rura {pipe:.2}, {top:.2} bar, uwaga {said}", k.house, k.snug());
    (k.house / k.snug(), said, top)
}

#[test]
fn uwaga_o_obudowie_zgadza_sie_z_modelem() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let shapes = [[1.0, 1.0], [0.86, 1.0], [0.83, 1.0], [0.76, 1.0], [1.0, 0.86], [0.7, 0.9], [0.67, 1.0], [0.6, 1.0]];
    let all: Vec<_> = [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy].into_iter().flat_map(|f| [1.0, 1.15].into_iter().flat_map(move |c| shapes.into_iter().map(move |s| (f, c, s)))).collect();
    let (next, seen) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|t| for _ in 0..5 {
        t.spawn(|| while let Some(&(f, c, s)) = all.get(next.fetch_add(1, Relaxed)) { let r = squeeze(f, c, s); seen.lock().unwrap().push((f, r)) });
    });
    for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy] {
        let of: Vec<_> = seen.lock().unwrap().iter().filter(|s| s.0 == f).map(|s| s.1).collect();
        let k = f.spec();
        // Przy samej granicy decyduja drobiazgi, na przyklad ile wody mial zbiornik.
        for (house, said, top) in of.iter().filter(|r| (r.0 - 1.0).abs() > 0.12) { assert_eq!(*said, *top > k.limit(), "{f:?} {house:.2} {top:.2}") }
        assert!(of.iter().filter(|r| r.1).count() > 2 && of.iter().filter(|r| !r.1).count() > 2);
        // Mniejsza obudowa znaczy wyzsze cisnienie.
        let mut of = of;
        of.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(of.first().unwrap().2 > of.last().unwrap().2 + 1.0);
    }
}
