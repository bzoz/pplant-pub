//! Material koszulek paliwa: ile neutronow zabiera i jak zachowuje sie w goracej parze.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Clad {
    /// Stop cyrkonu: prawie nie lapie neutronow, ale plonie w parze.
    #[default]
    Zircon,
    /// Stal nierdzewna z pierwszych reaktorow.
    Steel,
    /// Weglik krzemu, dopiero w probach.
    Carbide,
}

impl Clad {
    pub const ALL: [Clad; 3] = [Clad::Zircon, Clad::Steel, Clad::Carbide];
    pub fn name(self) -> &'static str {
        match self {
            Clad::Zircon => "Cyrkon",
            Clad::Steel => "Stal",
            Clad::Carbide => "Ceramika",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Clad::Zircon => "Nie przeszkadza neutronom, ale powyżej 1200 °C płonie w parze i robi wodór.",
            Clad::Steel => "Łapie neutrony, więc wymaga mocniejszego paliwa. Za to w parze oddaje dużo mniej ciepła.",
            Clad::Carbide => "Węglik krzemu prawie nie reaguje z parą. Jest drogi i dopiero się go testuje.",
        }
    }
    /// Ile reaktywnosci zabiera wiecej niz cyrkon.
    pub fn loss(self) -> f64 {
        if self == Clad::Steel { 0.006 } else { 0.0 }
    }
    /// Szybkosc utleniania wzgledem cyrkonu.
    pub fn rate(self) -> f64 {
        if self == Clad::Carbide { 0.002 } else { 1.0 }
    }
    /// Cieplo utleniania [MJ/kg]. Stal oddaje ok. dziesiec razy mniej niz cyrkon.
    pub fn heat(self) -> f64 {
        if self == Clad::Steel { 0.6 } else { 6.5 }
    }
    /// Jaka czesc rozgrzanych koszulek peka i wypuszcza gaz spod siebie.
    pub fn split(self) -> f64 {
        if self == Clad::Carbide { 0.1 } else { 1.0 }
    }
    /// Cena [mln zl].
    pub fn price(self) -> f64 {
        if self == Clad::Carbide { 150.0 } else { 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Fuel, Kind, Plan};
    use crate::plant::{Plant, Trip};

    fn with(f: Fuel, c: Clad, e: f32, blunt: bool) -> Plant {
        let mut p = Plan::preset(f);
        let id = p.first(Kind::Core).unwrap().id;
        let i = p.item_mut(id).unwrap();
        (i.clad, i.enrich, i.blunt) = (c, e, blunt);
        p.check().plant().unwrap()
    }

    /// Odslonieta BWR bez wody: cyrkon sam sie grzeje, stal mniej, a ceramika nie robi wodoru.
    #[test]
    fn koszulki_bez_wody() {
        let r = std::thread::scope(|t| Clad::ALL.map(|c| t.spawn(move || {
            let mut p = with(Fuel::Bwr, c, 0.0, false);
            p.run(30.0);
            (p.feed_on, p.injection_ok) = (false, false);
            p.backup.units.clear();
            p.blackout();
            let mut melted = 0.0;
            while p.time < 4.0 * 3600.0 {
                p.run(60.0);
                if melted == 0.0 && p.melted() > 0.0 { melted = p.time / 60.0 }
            }
            println!("{c:?}: wodor {:.0} kg, topi sie po {melted:.0} min, stopione {:.2}", p.hydrogen, p.melted());
            (p.hydrogen, melted)
        })).map(|h| h.join().unwrap()));
        // Reszta wodoru przy ceramice bierze sie ze stopionego rdzenia na dnie.
        assert!(r[2].0 < 0.15 * r[0].0 && r[2].1 > r[1].1 && r[1].1 > r[0].1, "{r:?}");
    }

    /// Stal lapie neutrony: zwykle paliwo nie wystarcza, a mocniejsze tak.
    #[test]
    fn stal_chce_mocniejszego_paliwa() {
        let run = |e: f32| {
            let mut p = with(Fuel::Bwr, Clad::Steel, e, false);
            p.run(300.0);
            println!("stal {e}%: {:.0} MW, prety {:.2}, {:.0} dni, {:?}", p.power(), p.rods, p.spec.days(), p.events);
            p
        };
        let (a, b) = (run(0.0), run(7.0));
        assert!(a.power() < 0.97 * a.spec.rated && a.scram.is_none());
        assert!((b.power() / b.spec.rated - 1.0).abs() < 0.03 && b.scram.is_none());
    }

    /// Noc w Czarnobylu z pretami bez grafitowych koncowek.
    #[test]
    fn prety_bez_grafitu() {
        for blunt in [false, true] {
            let mut p = with(Fuel::Rbmk, Clad::Zircon, 0.0, blunt);
            p.auto = false;
            p.history(&[(0.5, 23.0), (0.01, 1.5)]);
            p.hold(0.0625, 0.0, 900.0);
            p.recirc_on = false;
            p.run(2.0);
            p.trip(Trip::Manual);
            p.run(60.0);
            println!("bez grafitu {blunt}: szczyt {:.0} MW, rozerwany {}", p.peak, p.shattered);
            assert_eq!(p.shattered, !blunt);
        }
    }
}
