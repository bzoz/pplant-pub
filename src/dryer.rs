//! Turbina niskoprezna za osuszaczem.
//!
//! Nasycona para skrapla sie juz w turbinie. Krople uderzaja w lopatki i hamuja je: jeden procent wilgoci zabiera wedlug wzoru Baumanna
//! ok. pol procenta pracy. Osuszacz miedzy turbinami wylapuje prawie cala wode, wiec druga polowa rozprezania jest o wiele suchsza.
//! Woda z osuszacza grzeje wode zasilajaca i zastepuje pare z wbudowanych upustow, wiec jej energia nie ginie, ale tez nic nie dodaje.
use super::regen::Expansion;
use crate::steam::{at_p, expand, Sat};

/// Osuszacz stoi tam, gdzie zostalo tyle cisnienia sprzed turbiny.
const SPLIT: f64 = 0.15;
/// Tyle pracy zabiera wilgoc: czesc pracy na czesc wody w parze.
const DRAG: f64 = 0.5;
/// Jaka czesc kropel przechodzi przez osuszacz i ile cisnienia traci w nim para.
const SLIP: f64 = 0.05;
const LOSS: f64 = 0.03;

/// Ile wody jest w parze przy osuszaczu i za ostatnimi lopatkami: bez osuszacza i z nim. Brak: para nie dochodzi do turbiny z takim cisnieniem, zeby bylo co dzielic.
fn drops(line: Expansion) -> Option<[f64; 3]> {
    let mid = SPLIT * line.p;
    if mid * (1.0 - LOSS) <= 1.5 * line.back { return None }
    let (m, z) = (at_p(mid), at_p(line.back));
    let wet = |h: f64, s: &Sat| ((s.hg - h) / (s.hg - s.hf)).clamp(0.0, 1.0);
    let (a, b) = (wet(line.at(mid)[0], &m), wet(line.at(line.back)[0], &z));
    // Za osuszaczem para jest prawie sucha i zaczyna sie skraplac od nowa.
    let end = wet(m.hg - super::regen::ETA * (m.hg - expand((1.0 - LOSS) * mid, line.back)), &z) + SLIP * a;
    Some([a, b, if a > 0.0 { end.min(b) } else { b }])
}
/// Jaka czesc pary jest woda za ostatnimi lopatkami.
pub fn left(line: Expansion, split: bool) -> f64 {
    drops(line).map_or(0.0, |d| d[1 + split as usize])
}
/// Jaka czesc pary jest woda przed osuszaczem.
pub fn caught(line: Expansion) -> f64 {
    drops(line).map_or(0.0, |d| d[0])
}
/// Jaka czesc pracy zostaje, gdy pelny osuszacz przepuszcza `slip` kropel.
pub fn spoiled(line: Expansion, slip: f64) -> f64 {
    if slip <= 0.0 { return 1.0 }
    1.0 - DRAG * slip * caught(line) * line.at(SPLIT * line.p)[1] / line.at(line.p)[1]
}
/// O jaka czesc wiecej pracy daje para rozprezana w dwoch turbinach z osuszaczem niz w jednej.
pub fn gain(line: Expansion) -> f64 {
    let Some([a, b, end]) = drops(line) else { return 0.0 };
    let (was, now) = ((a + b) / 2.0, (SLIP * a + end) / 2.0);
    if a <= 0.0 { 0.0 } else { DRAG * (was - now) * line.at(SPLIT * line.p)[1] / line.at(line.p)[1] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plant::*;

    #[test]
    fn osuszacz_pomaga_tylko_mokrej_parze() {
        let at = |p: f64, extra: f64| gain(Expansion { p, back: 0.1175, extra });
        println!("woda na koncu {:?}", drops(Expansion { p: 70.7, back: 0.1175, extra: 0.0 }));
        println!("nasycona 70 barow +{:.2}%, 45 barow +{:.2}%, przegrzana o 100 kJ/kg +{:.2}%, o 700 kJ/kg +{:.2}%, przy rozruchu +{:.2}%", 100.0 * at(70.7, 0.0), 100.0 * at(45.0, 0.0), 100.0 * at(70.7, 100.0), 100.0 * at(70.7, 700.0), 100.0 * at(1.0, 0.0));
        assert!((0.025..0.045).contains(&at(70.7, 0.0)) && at(70.7, 100.0) < at(70.7, 0.0) && at(70.7, 700.0) == 0.0 && at(1.0, 0.0) == 0.0);
    }
    #[test]
    fn dwie_turbiny_daja_wiecej_pradu_z_tego_samego_reaktora() {
        let settled = |k: Spec| { let mut p = Plant::fitted(k, Fit::EVEN); p.run(1200.0); assert!(p.scram.is_none(), "{:?}", p.events); (p.power(), p.electric) };
        for k in [BWR, PWR, HEAVY, RBMK, PEBBLE] {
            let a = settled(k);
            for heater in [0.0, 1.0] {
                let two = Spec { split: true, heater, ..k };
                let b = settled(two);
                let (more, seen) = (b.1 / b.0 / (a.1 / a.0) - 1.0, two.balance(Fit::EVEN).mw);
                println!("{} podgrzewacz {heater}: {:.0} -> {:.0} MW, moc {:.0} -> {:.0}, sprawnosc {:.2}% -> {:.2}%, +{:.2}%, przewidziane {seen:.0}", &*k.name, a.1, b.1, a.0, b.0, 100.0 * a.1 / a.0, 100.0 * b.1 / b.0, 100.0 * more);
                assert!((b.0 / a.0 - 1.0).abs() < 0.01 && (seen / b.1 - 1.0).abs() < 0.012);
                if k.gas.is_some() { assert!(more < 0.013) } else { assert!((0.02..0.065).contains(&more)) }
            }
        }
    }
}
