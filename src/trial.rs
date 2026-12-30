//! Proby awarii: ta sama elektrownia przechodzi piec wypadkow, a gracz placi za kazde zabezpieczenie.

use crate::plan::{Check, Plan};
use crate::plant::{Break, Plant, Trip, TRISO};
use crate::tr::tr;

/// Tyle mozna wydac na zabezpieczenia [mln zl]. Ceny i budzet sa przyjete dla gry.
pub const BUDGET: f64 = 350.0;
/// Tyle doklada miasto, gdy gracz wybral wyposazenie obudowy i przybyly proby, ktore je sprawdzaja.
pub const MORE: f64 = 180.0;
/// Taka czesc lotnych produktow rozpadu wolno wypuscic w najgorszej probie.
pub const LEAK: f64 = 0.001;
/// A taka, gdy obudowa ma zostac szczelna. Filtr przepuszcza kilka razy wiecej. Stop moze wgryzc sie w beton najwyzej na tyle [m].
pub const TIGHT: f64 = 2.0e-5;
pub const BITE: f64 = 0.02;
/// Kiedy przychodzi fala [s].
pub const WAVE: f64 = 3000.0;
/// RBMK: tyle sekund reaktor pracuje na bardzo malej mocy, zanim pompy zaczna zwalniac, i tyle patrzymy po SCRAM.
const LULL: f64 = 900.0;
const AFTER: f64 = 180.0;
/// Tyle razy ponad pelna moc wystarcza, zeby paliwo sie rozpadlo, chocby zbiornik wytrzymal. Przyjete dla gry; w probach wychodzi albo mniej niz 0,5, albo ponad 20.
const SPIKE: f64 = 3.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Case {
    /// Odbior zlecenia: praca pelna moca.
    Full,
    Grid,
    Wave,
    Break,
    Pumps,
    Worst,
    /// Dlugo nie ma sieci, a diesle nie ruszaja.
    Day,
    /// Rdzen sie stopil, a z obudowy ma nie wyjsc prawie nic.
    Seal,
    /// CANDU: SCRAM nie dziala, bo prety utknely.
    Jam,
    /// HTR: hel ucieka, dmuchawa stoi i nikt nie chlodzi kul.
    Helium,
    /// RBMK: stan z Czarnobyla i SCRAM zaraz po tym, jak pompy zaczna zwalniac.
    Night,
    /// To samo, ale SCRAM po 36 sekundach, jak naprawde: proba zaczela sie o 1:23:04, a przycisk nacisnieto o 1:23:40.
    Late,
}

impl Case {
    /// Proby dla wyposazenia obudowy. W BWR gaz nie ma gdzie sie zmiescic bez upustu, wiec szczelnej obudowy sie tam nie sprawdza.
    pub fn fitted(check: &Check) -> &'static [Case] {
        match check.spec {
            Some(k) if k.contained && !check.extra.none() && k.primary.is_some() && !k.heavy && !k.ship => &[Case::Day, Case::Seal],
            Some(k) if k.contained && check.extra.roof && k.primary.is_none() => &[Case::Day],
            _ => &[],
        }
    }
    pub const ALL: [Case; 5] = [Case::Grid, Case::Wave, Case::Break, Case::Pumps, Case::Worst];
    pub fn name(self) -> &'static str {
        match self {
            Case::Full => "Praca pełną mocą",
            Case::Grid => "Brak sieci",
            Case::Wave => "Trzęsienie ziemi i fala",
            Case::Break => "Pęknięta rura i brak sieci",
            Case::Pumps => "Zawodzi główny wtrysk",
            Case::Worst => "Rdzeń się stopił: ile wyjdzie na zewnątrz",
            Case::Day => "16 godzin bez prądu, diesel nie rusza",
            Case::Seal => "Rdzeń się stopił: obudowa ma być szczelna",
            Case::Jam => "Brak sieci i zacięte pręty",
            Case::Helium => "Ucieka hel i nie ma prądu",
            Case::Night => "Noc w Czarnobylu",
            Case::Late => "Ta sama noc, spóźniony przycisk",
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
            Case::Day => "Nikt nie dowiezie prądu, a ciepło rozpadu nie ustaje. Zwykłe akumulatory starczą na 4 godziny. Bez prądu chłodzi woda na dachu, którą wybierzesz w ustawieniach obudowy.",
            Case::Seal => "Filtr wypuszcza za dużo. Zaznacz obudowę i dobierz wyposażenie: ciśnienie obniży natrysk albo woda na dachu, wodór usuną rekombinatory, a beton osłoni misa.",
            Case::Jam => "Pręty utknęły, więc reakcja trwa, a wody nikt już nie pompuje. Bez czego neutrony w tym reaktorze nie rozbiją uranu? Naucz automat to zabrać: służy do tego Automatyka.",
            Case::Helium => "Ciepło musi samo dojść z kul do ściany. Pomoże węższe złoże, a mocy doda drugi taki sam reaktor.",
            Case::Night => "Przycisk awaryjny dodał mocy, zamiast ją zabrać. Zawiniły para, która rozpędza ten reaktor, i grafit na końcach prętów. Jedno i drugie zmienisz w ustawieniach rdzenia.",
            Case::Late => "Przez 36 sekund w rdzeniu przybyło pary, a tu para dodaje mocy. Same pręty już nie zdążą. Trzeba osłabić to, co robi para.",
        }
    }
    /// Ile jodu wolno wypuscic, jezeli o wyniku decyduje jod.
    pub fn quota(self) -> Option<f64> {
        match self {
            Case::Worst => Some(LEAK),
            Case::Seal => Some(TIGHT),
            _ => None,
        }
    }
    /// Dlaczego obudowa nie zdala: jednym zdaniem to, co zaszkodzilo najbardziej.
    pub fn blame(self, p: &Plant) -> Option<String> {
        self.quota()?;
        let num = |v: f64| crate::app::num(v, 0);
        if p.exploded { return Some(tr(if p.spec.primary.is_some() { "Wodór wybuchł i rozerwał obudowę." } else { "Wodór rozepchnął obudowę, uciekł pod dach i wybuchł." }).into()) }
        if self == Case::Worst { return None }
        if p.dose.out >= TIGHT { return Some(tr(if p.hatch { "Obudowa wytrzymała, ale filtr przepuścił za dużo." } else { "Pod dużym ciśnieniem jod przecisnął się przez szczeliny w betonie." }).into()) }
        (p.eaten >= BITE).then(|| tr("Stopiony rdzeń wgryzł się {} cm w beton.").replacen("{}", &num(100.0 * p.eaten), 1))
    }
    /// Gotowe rozwiazanie, gdy sama wskazowka nie wystarczyla.
    pub fn answer(self) -> Option<&'static str> {
        match self {
            Case::Jam => Some("Neutrony spowalnia ciężka woda w zbiorniku moderatora. W Automatyce dodaj regułę: gdy po SCRAM moc z rozszczepień jest powyżej 20%, wylej moderator."),
            Case::Night => Some("Zaznacz rdzeń. Pręty „Bez grafitu” od razu hamują, a paliwo 2,4% pozwala dodać pochłaniacze, które osłabiają wpływ pary. Tu wystarczy jedno z nich, a prawdziwe RBMK dostały po 1986 roku oba."),
            Case::Late => Some("Zaznacz rdzeń i ustaw wzbogacenie 2,4%. Mocniejsze paliwo pozwala dodać pochłaniacze, które osłabiają wpływ pary. Prawdziwe RBMK dostały je po 1986 roku."),
            _ => None,
        }
    }
    /// Czy to noc w Czarnobylu, takze ze spoznionym przyciskiem.
    pub fn night(self) -> bool {
        matches!(self, Case::Night | Case::Late)
    }
    /// Ile sekund po tym, jak pompy zaczna zwalniac, ktos naciska SCRAM.
    fn wait(self) -> f64 {
        if self == Case::Late { 36.0 } else { 4.0 }
    }
    pub fn hours(self) -> f64 {
        match self {
            // Kwadrans na ustalenie temperatur i dziesiec minut pomiaru.
            Case::Full => 25.0 / 60.0,
            Case::Grid => 4.0,
            Case::Wave => 10.0,
            Case::Break => 2.0,
            Case::Pumps => 2.0,
            Case::Worst => 4.0,
            Case::Day => 16.0,
            Case::Seal => 12.0,
            Case::Jam => 2.0,
            Case::Helium => 36.0,
            Case::Night | Case::Late => (LULL + self.wait() + AFTER) / 3600.0,
        }
    }
}

pub struct Trial {
    pub case: Case,
    /// Ktory blok, liczac od zera; zwykle jest tylko jeden.
    pub block: usize,
    pub plant: Plant,
    /// Kto rozstrzyga; ten sam sedziuje graczowi, ktory przechodzi probe sam.
    pub judge: Judge,
    /// Wynik: czy sie udalo, kiedy stopil sie rdzen, czy pekl zbiornik albo obudowa i jaka czesc wyszla na zewnatrz.
    pub done: Option<Outcome>,
    /// Elektrownia tuz po awarii i rozsadny gracz, ktory probuje ja uratowac, gdy sama sobie nie poradzila.
    pub first: Box<Plant>,
    pub savior: Option<crate::solo::Savior>,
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

/// Sedzia proby: te same warunki dla przebiegu automatycznego i dla gracza.
#[derive(Clone, Copy, Debug)]
pub struct Judge {
    pub case: Case,
    /// Ile pradu zamowiono i najmniej, ile bylo w ostatnich dziesieciu minutach [MW].
    want: f64,
    least: f64,
    /// Ile sekund rdzen wystawal z wody i do jakiej czesci granicy doszlo cisnienie w obudowie.
    pub dry: f64,
    pub tight: f64,
}

impl Judge {
    pub fn new(case: Case, want: f64) -> Judge {
        Judge { case, want, least: f64::MAX, dry: 0.0, tight: 0.0 }
    }
    /// Druga czesc wypadku: fala po trzesieniu ziemi. Mowi, czy wlasnie przyszla.
    pub fn worsen(&self, p: &mut Plant) -> bool {
        let now = self.case == Case::Wave && !p.backup.flooded && p.time > WAVE;
        if now { p.drown() }
        now
    }
    /// Po kazdych `secs` sekundach: wynik, gdy juz go znamy.
    pub fn look(&mut self, p: &Plant, secs: f64) -> Option<Outcome> {
        if self.case.night() {
            let press = LULL + self.case.wait();
            let burst = p.shattered || p.ruptured || p.lid[0] > 0.0 || p.peak > SPIKE * p.spec.rated;
            let melted = (p.melted() > 0.0).then_some(p.time);
            let over = burst || melted.is_some() || p.time > press + AFTER - 0.005;
            return over.then(|| Outcome { good: !burst && melted.is_none(), melted, burst, split: false, out: p.dose.out, mw: 0.0 });
        }
        if p.bare() > 0.02 { self.dry += secs }
        if p.spec.contained { self.tight = self.tight.max(p.containment / p.spec.limit()) }
        // Kule sie nie topia, ale ponad granica otoczki ziaren przepuszczaja.
        let melted = (p.melted() > 0.0 || p.shattered || p.spec.gas.is_some() && p.bed.top > TRISO).then_some(p.time);
        // Kule, ktore juz stygna, goretsze nie beda.
        let over = p.time >= 3600.0 * self.case.hours() || self.case == Case::Helium && p.time > 4.0 * 3600.0 && p.dry < p.bed.top - 2.0;
        let worst = matches!(self.case, Case::Worst | Case::Seal);
        let burst = p.ruptured || p.lid[0] > 0.0;
        let split = p.spec.contained && p.strain() > 0.0;
        if self.case == Case::Full {
            if p.time > 900.0 { self.least = self.least.min(p.electric) }
            // Wylaczony reaktor juz tej proby nie zda.
            if !over && p.scram.is_none() && !burst && melted.is_none() { return None }
            let mw = if p.scram.is_some() || self.least == f64::MAX { 0.0 } else { self.least };
            return Some(Outcome { good: over && melted.is_none() && !burst && mw >= self.want, melted, burst, split: false, out: p.dose.out, mw });
        }
        if !over && (worst || melted.is_none() && !burst && !split) { return None }
        Some(Outcome { good: if self.case == Case::Seal { p.dose.out < TIGHT && p.eaten < BITE } else if worst { p.dose.out < LEAK } else { melted.is_none() && !burst && !split }, melted: melted.filter(|_| !worst), burst: burst && !worst, split: split && !worst, out: p.dose.out, mw: 0.0 })
    }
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
            Case::Day => {
                for u in &mut p.backup.units { if u.kind == crate::plant::Source::Diesel { u.wet = true } }
                p.blackout();
            }
            Case::Seal => {
                // Zawory wtrysku sie zaciely, ale woda w zbiorniku i diesle sa: moze z nich korzystac natrysk.
                p.hole = Some(hole);
                p.blackout();
                seal(&mut p);
                for u in &mut p.backup.units { if u.kind == crate::plant::Source::Tank { (u.left, u.wet) = (0.0, true) } }
            }
            Case::Night | Case::Late => {
                // Jak naprawde: zabezpieczenia wylaczone, a ksenonu przybylo, bo moc spadala od wielu godzin.
                (p.auto, p.guard, p.pilot) = (false, false, None);
                p.history(&[(0.5, 23.0), (0.01, 1.5)]);
            }
            Case::Worst => {
                // Nie dziala nic, co dolewa wode.
                p.hole = Some(hole);
                p.blackout();
                for u in &mut p.backup.units { if u.kind != crate::plant::Source::Filter { (u.left, u.wet) = (0.0, true) } }
            }
        }
        Some(Trial { case, block: 0, first: Box::new(p.clone()), savior: None, plant: p, judge: Judge::new(case, want), done: None })
    }
    /// Kolejne sekundy nocy w Czarnobylu: spokojna praca na malej mocy, zwalniajace pompy i SCRAM.
    fn relive(&mut self, secs: f64) {
        let (p, press) = (&mut self.plant, LULL + self.case.wait());
        let end = p.time + secs;
        while p.time < end - 0.005 {
            let to = if p.time < LULL - 0.005 { LULL } else if p.scram.is_none() { press } else { press + AFTER };
            let part = (end.min(to) - p.time).max(0.01);
            if p.time < LULL - 0.005 {
                p.hold(0.0625, 0.0, part);
                if p.time > LULL - 0.005 { p.recirc_on = false }
            } else { p.run(part) }
            if p.time > press - 0.005 && p.scram.is_none() && p.time > LULL { p.trip(Trip::Manual) }
            self.done = self.judge.look(p, part);
            if self.done.is_some() { return }
        }
    }
    /// Czy trzeba jeszcze sprawdzic, czy gracz ma tu szanse.
    pub fn doubted(&self) -> bool {
        self.done.is_some_and(|d| !d.good) && self.case.hands(&self.plant.spec) && self.savior.as_ref().is_none_or(|s| s.done.is_none())
    }
    /// Czy reczne sterowanie moze uratowac te probe. Brak odpowiedzi, dopoki gra to liczy.
    pub fn saved(&self) -> Option<bool> {
        if self.doubted() { None } else { Some(self.savior.as_ref().is_some_and(|s| s.done == Some(true))) }
    }
    /// Liczy kolejne `secs` sekund: najpierw probe, a potem rozsadnego gracza.
    pub fn think(&mut self, secs: f64) {
        if !self.doubted() { return self.go(secs) }
        let mut s = self.savior.take().unwrap_or_else(|| crate::solo::Savior::new(self));
        s.go(self, secs);
        self.savior = Some(s);
    }
    /// Piec prob, a w obudowie z wyposazeniem jeszcze te, w ktorych ono decyduje.
    pub fn all(check: &Check) -> Vec<Trial> {
        Case::ALL.iter().chain(Case::fitted(check)).filter_map(|&c| Trial::new(c, check)).collect()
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
        if self.case.night() { return self.relive(secs) }
        let p = &mut self.plant;
        self.judge.worsen(p);
        if !p.coast(secs) { p.run(secs) }
        self.done = self.judge.look(p, secs);
    }
}

/// Woda ze zbiornikow nie dochodzi do reaktora.
pub fn seal(p: &mut Plant) {
    (p.injection_ok, p.backup.spare_ok, p.trucks) = (false, false, false);
    p.backup.dead[0] = true;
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
        if f != Fuel::Heavy { p.equip(Kind::Filter, 0.0); }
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
