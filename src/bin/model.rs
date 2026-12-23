//! Przebiegi awarii w konsoli: cargo run --release --bin model
use elektrownia::plant::*;

fn show(name: &str, spec: Spec, secs: usize, every: usize, set: impl Fn(&mut Plant)) {
    let mut p = Plant::new(spec);
    p.run(60.0);
    let t0 = p.time;
    set(&mut p);
    println!("\n== {name}\n   t   MWt  MWe   bar  poziom  para woda  kPa  rurki basen  prety pecherze paliwo sucho  H2  wyciek obud");
    let mut peak = (0.0, 0.0);
    for t in 0..=secs {
        if t % every == 0 {
            println!(
                "{t:4} {:5.0} {:4.0} {:5.1} {:6.2} {:5.0} {:4.0} {:5.1} {:5.1} {:5.1} {:5.2} {:6.2} {:7.0} {:6.0} {:4.0} {:6.0} {:5.2}",
                p.power(), p.electric, p.vessel.s.p, p.level(), p.steam, p.feed, p.condenser.s.p * 100.0, p.coil, p.basin,
                p.rods, p.void, p.fuel, p.dry, p.hydrogen, p.leak, p.containment
            );
        }
        for _ in 0..10 {
            p.run(0.1);
            if p.vessel.s.p > peak.0 { peak = (p.vessel.s.p, p.time - t0) }
        }
    }
    println!("szczyt {:.1} bar po {:.0} s", peak.0, peak.1);
    println!("szczyt mocy {:.0} MW, pokrywa {:.1} m", p.peak, p.lid[0]);
    for (t, e) in &p.events {
        println!("  {:6.1} s  {e}", t - t0);
    }
}

/// Mapa rdzenia: moc kazdej komorki w procentach sredniej, gora na gorze.
fn map(p: &Plant) {
    use elektrownia::lattice::most;
    let (nx, nz) = (p.core.nx, p.core.nz);
    println!("{} {:.0} s: n {:.3} rho {:.0} pcm, prety {:.2}, bor {:.0}, najwiecej {:.2}, pecherze {:.2}, paliwo {:.0}/{:.0} C, ksenon {:.2}", p.spec.name, p.time, p.neutrons, p.rho * 1.0e5, p.rods, p.boron, most(&p.core.flux), p.void, p.fuel, most(&p.core.fuel), p.xenon);
    for z in (0..nz).rev().step_by(3) {
        println!("   {}", (0..nx).map(|x| format!("{:4.0}", 100.0 * p.core.flux[x * nz + z])).collect::<String>());
    }
}

/// Rdzen po starcie, po minucie, po godzinie i po 12 godzinach oraz czas liczenia jednego kroku.
fn cores(only: &str) {
    std::thread::scope(|t| {
        for k in [BWR, POOL, LIDDED, RBMK, PWR].into_iter().filter(|k| k.name.contains(only)) {
            t.spawn(move || {
                let mut p = Plant::new(k);
                let mut shots = vec![p.clone()];
                let from = std::time::Instant::now();
                for s in [60.0, 3540.0, 3600.0 * 11.0] { p.run(s); shots.push(p.clone()) }
                let each = from.elapsed().as_secs_f64() / (p.time / 0.01) * 1.0e6;
                let _out = std::io::stdout().lock();
                shots.iter().for_each(map);
                println!("krok {each:.2} us, {:?}\n", p.events);
            });
        }
    });
}

fn main() {
    let only = std::env::args().nth(1).unwrap_or_default();
    if only == "tmi" {
        let mut p = Plant::new(PWR);
        p.run(300.0);
        p.time = 0.0;
        (p.stuck, p.feed_on, p.feed, p.injection_ok) = (true, false, 0.0, false);
        p.stop_turbine("proba");
        while p.time < 20000.0 {
            if p.time > 479.0 { p.feed_on = true }
            if p.time > 5999.0 { p.recirc_on = false }
            println!("{:6.0} {:5.0} MW {:5.1} bar {:4.0} C pecherze {:.2} poziom {:.2} bor {:.0} rho {:.0} odsloniete {:.2} sucho {:.0} H2 {:.0} stopione {:.2} ucieklo {:.0}", p.time, p.power(), p.primary.p, p.primary.t, p.primary.void, p.primary.level, p.boron, p.rho * 1.0e5, p.bare(), p.dry, p.hydrogen, p.melted(), p.primary.lost);
            p.run(if p.time < 60.0 { 10.0 } else if p.time < 480.0 { 60.0f64.min(480.0 - p.time).max(1.0) } else { 460.0f64.min(if p.time < 6000.0 { 6000.0 - p.time } else { 460.0 }).max(1.0) });
        }
        return println!("{:?}", p.events);
    }
    if only == "rdzen" { return cores(&std::env::args().nth(2).unwrap_or_default()) }
    let all: [(&str, Spec, usize, usize, fn(&mut Plant)); 14] = [
        ("praca", BWR, 600, 100, |_| {}),
        ("turbina stop, obejscie zablokowane", BWR, 60, 5, |p| { p.bypass_stuck = true; p.stop_turbine("Turbina stop") }),
        ("turbina stop, obejscie dziala", BWR, 120, 15, |p| p.stop_turbine("Turbina stop")),
        ("pompy zasilajace stop", BWR, 240, 20, |p| p.feed_on = false),
        ("pompa chlodzaca stop", BWR, 300, 20, |p| p.cooling_set = 0.0),
        ("recyrkulacja stop", BWR, 60, 10, |p| p.recirc_on = false),
        ("peknieta rura zasilajaca, bez wtrysku", BWR, 3600, 300, |p| { p.hole = Some(Break::Water(0.03)); p.feed_on = false; p.injection_ok = false }),
        ("basen", POOL, 600, 100, |_| {}),
        ("basen: pret wyrwany, 2 dolary", POOL, 20, 2, |p| { p.auto = false; p.extra = 0.013 }),
        ("z pokrywa", LIDDED, 600, 100, |_| {}),
        ("z pokrywa: SL-1", LIDDED, 4, 1, |p| { p.auto = false; p.extra = 0.020 }),
        ("rbmk", RBMK, 600, 100, |_| {}),
        ("rbmk: czarnobyl", RBMK, 30, 1, |p| {
            p.auto = false;
            p.hold(0.0625, 0.0, 900.0);
            p.recirc_on = false;
            p.run(8.0);
            p.trip(Trip::Manual);
        }),
        ("rbmk: ten sam przycisk przy pelnej mocy", RBMK, 60, 10, |p| p.trip(Trip::Manual)),
    ];
    for (name, spec, secs, every, set) in all {
        if name.contains(&only) {
            show(name, spec, secs, every, set);
        }
    }
}
