//! Proby awarii: ta sama elektrownia przechodzi piec wypadkow, a gracz placi za kazde zabezpieczenie.

use crate::plan::{Check, Plan};
use crate::plant::{Break, Plant, TRISO};

/// Tyle mozna wydac na zabezpieczenia [mln zl]. Ceny i budzet sa przyjete dla gry.
pub const BUDGET: f64 = 350.0;
/// Taka czesc lotnych produktow rozpadu wolno wypuscic w najgorszej probie.
pub const LEAK: f64 = 0.001;
/// Kiedy przychodzi fala [s].
const WAVE: f64 = 3000.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Case {
    /// Odbior zlecenia: praca pelna moca.
    Full,
    Grid,
    Wave,
    Break,
    Pumps,
    Worst,
    /// CANDU: SCRAM nie dziala, bo prety utknely.
    Jam,
    /// HTR: hel ucieka, dmuchawa stoi i nikt nie chlodzi kul.
    Helium,
}

impl Case {
    pub const ALL: [Case; 5] = [Case::Grid, Case::Wave, Case::Break, Case::Pumps, Case::Worst];
    pub fn name(self) -> &'static str {
        match self {
            Case::Full => "Praca pełną mocą",
            Case::Grid => "Brak sieci",
            Case::Wave => "Trzęsienie ziemi i fala",
            Case::Break => "Pęknięta rura i brak sieci",
            Case::Pumps => "Zawodzi główny wtrysk",
            Case::Worst => "Rdzeń się stopił: ile wyjdzie na zewnątrz",
            Case::Jam => "Brak sieci i zacięte pręty",
            Case::Helium => "Ucieka hel i nie ma prądu",
        }
    }
    /// Co zwykle pomaga.
    pub fn hint(self) -> &'static str {
        match self {
            Case::Full => "Porównaj przewidywany prąd z zamówionym i zostaw trochę zapasu.",
            Case::Grid => "Bez sieci stoją pompy. Pomoże generator awaryjny albo duże akumulatory.",
            Case::Wave => "Fala zalewa wszystko, co stoi nisko. Postaw zasilanie wyżej albo dodaj wodę, która nie potrzebuje prądu.",
            Case::Break => "Woda ucieka szybko, więc trzeba ją szybko uzupełnić. Akumulatory nie uciągną dużych pomp.",
            Case::Pumps => "Wody ubywa, a wtrysk nie rusza. Pomoże drugi wtrysk albo zbiornik pod azotem.",
            Case::Worst => "Potrzebna jest obudowa, a na niej filtr upustu, żeby gaz jej nie rozerwał.",
            Case::Jam => "Pręty utknęły, więc reakcja trwa, a wody nikt już nie pompuje. Bez czego neutrony w tym reaktorze nie rozbiją uranu? Naucz automat to zabrać: służy do tego Automatyka.",
            Case::Helium => "Ciepło musi samo dojść z kul do ściany. Pomoże węższe złoże, a mocy doda mu wysokość.",
        }
    }
    /// Gotowe rozwiazanie, gdy sama wskazowka nie wystarczyla.
    pub fn answer(self) -> Option<&'static str> {
        (self == Case::Jam).then_some("Neutrony spowalnia ciężka woda w zbiorniku moderatora. W Automatyce dodaj regułę: gdy po SCRAM moc z rozszczepień jest powyżej 20%, wylej moderator.")
    }
    fn hours(self) -> f64 {
        match self {
            // Kwadrans na ustalenie temperatur i dziesiec minut pomiaru.
            Case::Full => 25.0 / 60.0,
            Case::Grid => 4.0,
            Case::Wave => 10.0,
            Case::Break => 2.0,
            Case::Pumps => 2.0,
            Case::Worst => 4.0,
            Case::Jam => 2.0,
            Case::Helium => 36.0,
        }
    }
}

pub struct Trial {
    pub case: Case,
    /// Ktory blok, liczac od zera; zwykle jest tylko jeden.
    pub block: usize,
    pub plant: Plant,
    /// Ile pradu zamowiono i najmniej, ile bylo w ostatnich dziesieciu minutach [MW].
    want: f64,
    least: f64,
    /// Ile sekund rdzen wystawal z wody i do jakiej czesci granicy doszlo cisnienie w obudowie.
    pub dry: f64,
    pub tight: f64,
    /// Wynik: czy sie udalo, kiedy stopil sie rdzen, czy pekl zbiornik albo obudowa i jaka czesc wyszla na zewnatrz.
    pub done: Option<Outcome>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Outcome {
    pub good: bool,
    pub melted: Option<f64>,
    pub burst: bool,
    pub split: bool,
    pub out: f64,
    /// Prad, ktory elektrownia utrzymala [MW]; liczy sie tylko przy pracy pelna moca.
    pub mw: f64,
}

impl Trial {
    pub fn new(case: Case, check: &Check) -> Option<Trial> {
        Self::ordered(case, check, 0.0)
    }
    fn ordered(case: Case, check: &Check, want: f64) -> Option<Trial> {
        let mut p = check.plant()?;
        p.run(10.0);
        p.time = 0.0;
        p.events.clear();
        crate::pilot::measure(&mut p);
        crate::pilot::board(&mut p, check.program.as_ref());
        let hole = if p.spec.primary.is_some() { Break::Loop(0.01) } else { Break::Water(0.05 * p.spec.rated / 3926.0) };
        match case {
            Case::Full => {}
            Case::Grid => p.blackout(),
            Case::Wave => p.quake(),
            Case::Break => {
                p.hole = Some(hole);
                p.blackout();
            }
            Case::Pumps => {
                // PWR bez pomp zasilajacych tylko gotuje wytwornice, wiec tam wody ubywa przez dziure.
                if p.spec.primary.is_some() { p.hole = Some(hole) } else { p.feed_on = false }
                p.injection_ok = false;
            }
            Case::Jam => {
                p.jam();
                p.blackout();
            }
            Case::Helium => {
                p.hole = Some(Break::Loop(5.0e-4));
                p.blackout();
            }
            Case::Worst => {
                // Nie dziala nic, co dolewa wode.
                p.hole = Some(hole);
                p.blackout();
                for u in &mut p.backup.units { if u.kind != crate::plant::Source::Filter { (u.left, u.wet) = (0.0, true) } }
            }
        }
        Some(Trial { case, block: 0, plant: p, want, least: f64::MAX, dry: 0.0, tight: 0.0, done: None })
    }
    pub fn all(check: &Check) -> Vec<Trial> {
        Case::ALL.iter().filter_map(|&c| Trial::new(c, check)).collect()
    }
    /// Tylko wybrane proby; `want` to zamowiona moc [MW].
    pub fn some(check: &Check, cases: &[Case], want: f64) -> Vec<Trial> {
        cases.iter().filter_map(|&c| Trial::ordered(c, check, want)).collect()
    }
    pub fn part(&self) -> f64 {
        if self.done.is_some() { 1.0 } else { self.plant.time / (3600.0 * self.case.hours()) }
    }
    /// Liczy kolejne `secs` sekund proby.
    pub fn go(&mut self, secs: f64) {
        if self.done.is_some() { return }
        let p = &mut self.plant;
        if self.case == Case::Wave && !p.backup.flooded && p.time > WAVE { p.drown() }
        if !p.coast(secs) { p.run(secs) }
        if p.bare() > 0.02 { self.dry += secs }
        if p.spec.contained { self.tight = self.tight.max(p.containment / p.spec.limit()) }
        // Kule sie nie topia, ale ponad granica otoczki ziaren przepuszczaja.
        let melted = (p.melted() > 0.0 || p.shattered || p.spec.gas.is_some() && p.bed.top > TRISO).then_some(p.time);
        // Kule, ktore juz stygna, goretsze nie beda.
        let over = p.time >= 3600.0 * self.case.hours() || self.case == Case::Helium && p.time > 4.0 * 3600.0 && p.dry < p.bed.top - 2.0;
        let worst = self.case == Case::Worst;
        let burst = p.ruptured || p.lid[0] > 0.0;
        let split = p.spec.contained && p.strain() > 0.0;
        if self.case == Case::Full {
            if p.time > 900.0 { self.least = self.least.min(p.electric) }
            // Wylaczony reaktor juz tej proby nie zda.
            if over || p.scram.is_some() || burst || melted.is_some() {
                let mw = if p.scram.is_some() || self.least == f64::MAX { 0.0 } else { self.least };
                self.done = Some(Outcome { good: over && melted.is_none() && !burst && mw >= self.want, melted, burst, split: false, out: p.dose.out, mw });
            }
            return;
        }
        if !over && (worst || melted.is_none() && !burst && !split) { return }
        self.done = Some(Outcome { good: if worst { p.dose.out < LEAK } else { melted.is_none() && !burst && !split }, melted: melted.filter(|_| !worst), burst: burst && !worst, split: split && !worst, out: p.dose.out, mw: 0.0 });
    }
}

/// Ile kosztuja zabezpieczenia na rysunku.
pub fn cost(plan: &Plan) -> f64 {
    plan.items.iter().map(|i| plan.price(i)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Fuel, Kind};

    fn judge(plan: &Plan) -> [Outcome; 5] {
        let check = plan.check();
        assert!(check.ready(), "{:?}", check.notes);
        std::thread::scope(|s| {
            let all: Vec<_> = Trial::all(&check).into_iter().map(|mut t| s.spawn(move || {
                while t.done.is_none() { t.go(60.0) }
                let p = &t.plant;
println!("{:?} {:?} poziom {:.2} P {:.1} zostalo {:.2}", t.case, t.done.unwrap(), p.level(), p.pressure(), p.backup.left(crate::plant::Source::Tank));
                t.done.unwrap()
            })).collect();
            all.into_iter().map(|t| t.join().unwrap()).collect::<Vec<_>>().try_into().unwrap()
        })
    }

    /// Gotowy projekt ma tylko diesel w piwnicy. Fala, zepsuty wtrysk i stopiony rdzen go przerastaja.
    #[test]
    fn gotowy_bwr_zdaje_dwie() {
        let r = judge(&Plan::preset(Fuel::Bwr));
        assert_eq!(r.map(|o| o.good), [true, false, true, false, false]);
    }
    /// Diesel wyzej, drugi wtrysk i filtr: wszystko zdane i miesci sie w budzecie.
    fn better(f: Fuel, extra: Kind) -> Plan {
        let mut p = Plan::preset(f);
        let foot = p.extent()[3];
        let d = p.first(Kind::Diesel).unwrap().id;
        let i = p.item_mut(d).unwrap();
        i.at[1] = foot - 220.0;
        p.equip(extra, 0.0);
        if f == Fuel::Bwr { p.equip(Kind::Filter, 0.0); }
        assert!(cost(&p) <= BUDGET, "{}", cost(&p));
        p
    }
    #[test]
    fn bwr_z_drugim_wtryskiem_zdaje() {
        assert_eq!(judge(&better(Fuel::Bwr, Kind::Injection)).map(|o| o.good), [true; 5]);
    }
    #[test]
    fn bwr_ze_zbiornikiem_zdaje() {
        assert_eq!(judge(&better(Fuel::Bwr, Kind::Accumulator)).map(|o| o.good), [true; 5]);
    }
    #[test]
    fn pwr_zdaje() {
        for k in [Kind::Injection, Kind::Accumulator] { assert_eq!(judge(&better(Fuel::Pwr, k)).map(|o| o.good), [true; 5], "{k:?}") }
    }
    #[test]
    fn candu_zdaje() {
        let bare = judge(&Plan::preset(Fuel::Heavy));
        println!("{bare:?}");
        for k in [Kind::Injection, Kind::Accumulator] {
            let o = judge(&better(Fuel::Heavy, k));
            println!("{k:?} {o:?}");
            assert_eq!(o.map(|o| o.good), [true; 5], "{k:?}")
        }
    }
    /// Zadnych zabezpieczen: kule same oddaja cieplo przez sciane zbiornika.
    #[test]
    fn kule_zdaja_bez_zabezpieczen() {
        let p = Plan::preset(Fuel::Pebble);
        assert_eq!(cost(&p), 0.0);
        assert_eq!(judge(&p).map(|o| o.good), [true; 5]);
    }
    /// Same akumulatory: pompa na pare dziala, dopoki nie zabraknie pradu.
    #[test]
    fn akumulatory_maja_swoj_czas() {
        let wave = |size: f32| {
            let mut p = Plan::preset(Fuel::Bwr);
            let b = p.equip(Kind::Battery, 200.0);
            p.item_mut(b).unwrap().size[1] *= size;
            let mut t = Trial::new(Case::Wave, &p.check()).unwrap();
            while t.done.is_none() { t.go(60.0) }
            t.done.unwrap()
        };
        let (a, b) = std::thread::scope(|s| { let (a, b) = (s.spawn(|| wave(1.0)), s.spawn(|| wave(2.0))); (a.join().unwrap(), b.join().unwrap()) });
        println!("{a:?} {b:?}");
        assert!(a.melted.is_some_and(|t| t > 5.0 * 3600.0) && b.good);
    }
}
