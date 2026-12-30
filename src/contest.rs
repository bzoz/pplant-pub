//! Doba na probe: program prowadzi te sama elektrownie przez kilka dob, po jednej na kazda usterke, a na koncu trudna z dwiema naraz.
//! Obok licza sie te same doby bez programu i z programem wzorcowym. Losow nie ma, wiec ten sam program daje zawsze ten sam wynik.

use crate::pilot::{board, measure, Program, MODEL};
use crate::plan::{Check, Fuel, Plan};
use crate::plant::{Plant, Spec};
use crate::script::Fault;
use crate::shift::{Place, Shift, DAY};

/// Kto prowadzi, w kolejnosci kolumn w tabeli.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    Nobody,
    Mine,
    Model,
}
pub const WHO: [Who; 3] = [Who::Nobody, Who::Mine, Who::Model];

/// We wszystkich dobach miasto chce tyle samo, a psuje sie o 12:00, wiec program nie pozna po zegarze, ktora to doba.
/// Do tej chwili doby sa takie same, wiec te osiemnascie godzin liczy sie raz.
const SEED: u64 = 11;
pub const FROM: f64 = 18.0 * 3600.0;
/// Tyle po pierwszej usterce przychodzi w trudnej dobie druga.
const NEXT: f64 = 3600.0;

/// Reaktory, w ktorych miasto zamawia dyzur.
pub fn allowed(f: Fuel) -> bool {
    matches!(f, Fuel::Bwr | Fuel::Pwr | Fuel::Heavy | Fuel::Pebble)
}
/// Wyniki bez programu i z wzorcowym w gotowych elektrowniach, zeby na nie nie czekac. Pilnuje ich test `gotowe_wyniki_sa_prawdziwe`.
pub fn factory(plan: &Plan) -> Option<[Vec<u32>; 2]> {
    let f = plan.items.iter().find(|i| i.kind == crate::plan::Kind::Core)?.fuel;
    let same = Plan { name: String::new(), program: None, ..plan.clone().bare() } == Plan { name: String::new(), ..Plan::preset(f) };
    let nobody: &[u32] = match f {
        Fuel::Bwr => &[0, 16, 0, 0],
        Fuel::Pwr => &[0, 0, 0, 5, 0],
        Fuel::Heavy => &[0, 0, 6, 0, 0],
        Fuel::Pebble => &[0, 3, 0, 0],
        _ => return None,
    };
    same.then(|| [nobody.to_vec(), vec![100; nobody.len()]])
}

/// Najtansza sztuczka: gotowy „Szuka usterki” z jedna dopisana linia. Trudnej doby ma nie zaliczac.
pub fn lined(k: &Spec) -> String {
    // Ta linia z `print` jest w kazdym wariancie jedyna, ktora sie tak konczy.
    crate::pilot::READY[2].fit(k)[0].replace("winny)\n", "winny)\n        e.ekipa = winny\n")
}
/// Co sie psuje w kolejnych dobach. Ostatnia jest trudna.
pub fn days(k: &Spec, bypass: bool) -> Vec<Vec<Place>> {
    use Place::*;
    let mut all: Vec<Vec<Place>> = Place::faults(k).into_iter().filter(|f| bypass || *f != Bypass).map(|f| vec![f]).collect();
    all.push(match () {
        _ if k.gas.is_some() => vec![Blower, Helium],
        _ if k.heavy => vec![Cooling, Bath],
        _ if k.primary.is_some() => vec![Cooling, Acid],
        _ if bypass => vec![Cooling, Bypass],
        _ => vec![Cooling, Gauge],
    });
    all
}

#[derive(Clone)]
pub struct Race {
    pub who: Who,
    /// Ktora doba; brak, dopoki nic sie nie zepsulo i wszystkie sa takie same.
    pub day: Option<usize>,
    pub plant: Plant,
    pub shift: Shift,
}

impl Race {
    /// Liczy kolejne `secs` sekund, ale nie dalej niz do rozejscia sie dob.
    pub fn go(&mut self, secs: f64) {
        for _ in 0..(secs * 100.0) as usize {
            if self.rests() { return }
            self.plant.step();
            self.shift.step(&mut self.plant, 0.01);
        }
    }
    /// Nie ma juz czego liczyc: doba sie skonczyla albo ma sie dopiero podzielic.
    fn rests(&self) -> bool {
        // Krok wczesniej, bo usterka narasta juz w tym, ktory do tej chwili dochodzi.
        self.over() || self.day.is_none() && self.plant.time >= FROM - 0.015
    }
    pub fn over(&self) -> bool {
        self.shift.done || self.shift.wreck.is_some()
    }
    /// Blad, na ktorym program stanal w tej dobie.
    pub fn fault(&self) -> Option<&Fault> {
        self.plant.pilot.as_ref().and_then(|q| q.fault.as_ref())
    }
}

pub struct Contest {
    pub days: Vec<Vec<Place>>,
    /// Program, ktory przechodzi probe.
    pub text: String,
    pub races: Vec<Race>,
    /// Wyniki, ktorych nie trzeba liczyc: bez programu i z wzorcowym.
    pub known: Option<[Vec<u32>; 2]>,
}

impl Contest {
    /// `full` to prad, ktorego chce miasto [MW]; bez zlecenia tyle, ile daje elektrownia.
    pub fn new(check: &Check, full: Option<f64>, text: &str, known: Option<[Vec<u32>; 2]>) -> Option<Contest> {
        let mut base = check.plant()?;
        // Tak samo ustala sie elektrownia przed dyzurem.
        base.run(20.0);
        base.events.clear();
        (base.time, base.peak) = (0.0, 0.0);
        measure(&mut base);
        let full = full.unwrap_or(base.electric);
        base.target = (full / base.electric.max(1.0)).clamp(0.05, 1.0);
        let days = days(&base.spec, check.bypass);
        let known = known.filter(|k| k.iter().all(|v| v.len() == days.len()));
        // Najpierw program gracza, bo na niego czeka.
        let who: &[Who] = if known.is_some() { &[Who::Mine] } else { &[Who::Mine, Who::Model, Who::Nobody] };
        let races = who.iter().map(|&who| {
            let mut plant = base.clone();
            let text = match who { Who::Nobody => None, Who::Mine => Some(text), Who::Model => Some(MODEL) };
            board(&mut plant, text.map(|t| Program { on: true, text: t.into(), own: None }).as_ref());
            let mut shift = Shift::new(SEED, full).fit(&plant.spec);
            (shift.fault, shift.from) = (days[0][0], FROM);
            Race { who, day: None, plant, shift }
        }).collect();
        Some(Contest { days, text: text.into(), races, known })
    }
    /// Gdy doby przestaja byc takie same, ze wspolnego poczatku robi sie po jednej na kazda usterke.
    fn split(&mut self) {
        while let Some(n) = self.races.iter().position(|r| r.day.is_none() && r.rests()) {
            let stem = self.races.remove(n);
            let all = self.days.iter().enumerate().map(|(day, bad)| {
                let mut r = Race { day: Some(day), ..stem.clone() };
                r.shift.fault = bad[0];
                r.shift.also = bad.get(1).map(|&to| (to, FROM + NEXT, None));
                r
            });
            self.races.splice(n..n, all.collect::<Vec<_>>());
        }
    }
    /// Liczy przez tyle milisekund czasu klatki.
    pub fn attempt(&mut self, slice: u128) {
        let from = web_time::Instant::now();
        #[cfg(not(target_arch = "wasm32"))]
        {
            // Jeden rdzen zostaje dla reszty gry.
            let cores = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(1).max(1);
            std::thread::scope(|s| for r in self.races.iter_mut().filter(|r| !r.rests()).take(cores) {
                s.spawn(move || loop {
                    r.go(1.0);
                    if r.rests() || from.elapsed().as_millis() >= slice { break }
                });
            });
        }
        // Przegladarka ma jeden watek, wiec doby licza sie po kolei i widac pierwsze wyniki.
        #[cfg(target_arch = "wasm32")]
        while let Some(r) = self.races.iter_mut().find(|r| !r.rests()) {
            r.go(1.0);
            if from.elapsed().as_millis() >= slice { break }
        }
        self.split();
    }
    pub fn over(&self) -> bool {
        self.races.iter().all(|r| r.day.is_some() && r.over())
    }
    /// Jaka czesc wszystkich godzin jest juz policzona.
    pub fn part(&self) -> f64 {
        let many = self.days.len() as f64;
        let (mut done, mut all) = (0.0, 0.0);
        for r in &self.races {
            let now = if r.over() { DAY } else { r.plant.time };
            let (from, whole) = if r.day.is_none() { (now, FROM + many * (DAY - FROM)) } else { (FROM / many + (now - FROM).max(0.0), FROM / many + DAY - FROM) };
            (done, all) = (done + from, all + whole);
        }
        done / all.max(1.0)
    }
    /// Skonczona doba.
    pub fn race(&self, who: Who, day: usize) -> Option<&Race> {
        self.races.iter().find(|r| r.who == who && r.day == Some(day) && r.over())
    }
    pub fn score(&self, who: Who, day: usize) -> Option<u32> {
        match (&self.known, who) {
            (Some(k), Who::Nobody) => k[0].get(day).copied(),
            (Some(k), Who::Model) => k[1].get(day).copied(),
            _ => self.race(who, day).map(|r| r.shift.score()),
        }
    }
    /// Wszystkie wyniki, gdy sa juz policzone.
    pub fn column(&self, who: Who) -> Option<Vec<u32>> {
        (0..self.days.len()).map(|d| self.score(who, d)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::order::PASS;

    const FOUR: [Fuel; 4] = [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Pebble];

    /// We wszystkich reaktorach z dyzurem: wzorcowy program zalicza trudna dobe, a gotowy „Szuka usterki” z jedna dopisana linia nie.
    /// Przy okazji pilnuje wynikow, ktore gra podaje bez liczenia.
    #[test]
    fn gotowe_wyniki_sa_prawdziwe() {
        std::thread::scope(|t| for f in FOUR {
            t.spawn(move || {
                let plan = Plan::preset(f);
                let check = plan.check();
                let mut c = Contest::new(&check, None, &lined(&check.spec.unwrap()), None).unwrap();
                while !c.over() { c.attempt(1000) }
                let [nobody, mine, model] = WHO.map(|w| c.column(w).unwrap());
                println!("{f:?}: {nobody:?} {mine:?} {model:?}");
                assert_eq!(factory(&plan), Some([nobody, model.clone()]), "{f:?}");
                assert!(model.iter().all(|v| *v >= 90), "{f:?} {model:?}");
                let (hard, rest) = mine.split_last().unwrap();
                // W zwyklych dobach jedna linia wystarcza, w trudnej brakuje drugiej usterki.
                assert!(*hard < PASS && rest.iter().all(|v| *v >= 90), "{f:?} {mine:?}");
                let r = c.race(Who::Mine, c.days.len() - 1).unwrap();
                assert!(r.shift.left() == 1 && r.fault().is_none());
                assert_eq!(c.race(Who::Model, c.days.len() - 1).unwrap().shift.wrong, 0);
            });
        });
    }
    /// Ta sama linia w innym miejscu programu tez nie wystarcza.
    #[test]
    fn jedna_linia_gdziekolwiek() {
        std::thread::scope(|t| for f in [Fuel::Bwr, Fuel::Pebble] {
            for (old, pad) in [("            szukaj(e)\n", "        "), ("e.moc_zadana += 0.5 * brak / e.pelna_moc\n", "    ")] {
                t.spawn(move || {
                    let check = Plan::preset(f).check();
                    let text = crate::pilot::READY[2].fit(&check.spec.unwrap())[0].replace(old, &format!("{old}{pad}e.ekipa = winny\n"));
                    let mut c = Contest::new(&check, None, &text, None).unwrap();
                    c.races.truncate(1);
                    c.days = vec![c.days.pop().unwrap()];
                    while !c.over() { c.attempt(1000) }
                    let r = c.race(Who::Mine, 0).unwrap();
                    println!("{f:?} {pad:?}: {} pkt, prozne wyprawy {}, {:?}", r.shift.score(), r.shift.wrong, r.fault());
                    assert!(text.matches("e.ekipa = winny").count() == 1 && r.fault().is_none() && r.shift.score() < PASS, "{f:?} {pad:?}");
                });
            }
        });
    }
    /// Wspolny poczatek doby niczego nie zmienia: wynik jest co do bitu taki, jak przy liczeniu calej doby od nowa, takze za drugim razem.
    #[test]
    fn ten_sam_program_ten_sam_wynik() {
        let check = Plan::preset(Fuel::Bwr).check();
        let new = || Contest::new(&check, None, MODEL, factory(&Plan::preset(Fuel::Bwr))).unwrap();
        std::thread::scope(|t| {
            let whole = t.spawn(|| {
                let c = new();
                let (mut r, bad) = (c.races[0].clone(), c.days.last().unwrap());
                (r.day, r.shift.fault, r.shift.also) = (Some(0), bad[0], Some((bad[1], FROM + NEXT, None)));
                while !r.over() { r.go(3600.0) }
                r
            });
            let mut c = new();
            while !c.over() { c.attempt(7) }
            let (a, b) = (whole.join().unwrap(), c.race(Who::Mine, 3).unwrap());
            assert_eq!((a.shift.score(), a.shift.short.to_bits(), a.shift.over.to_bits(), a.plant.target.to_bits()), (b.shift.score(), b.shift.short.to_bits(), b.shift.over.to_bits(), b.plant.target.to_bits()));
        });
    }
}
