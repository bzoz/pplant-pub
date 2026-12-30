//! Proba awarii, ktora gracz przechodzi sam: ta sama elektrownia, ten sam wypadek i ten sam sedzia co w przebiegu automatycznym.

use crate::plant::{Plant, Spec};
use crate::tr::tr;
use crate::trial::{Case, Judge, Outcome, Trial, WAVE};

/// Co tyle sekund sedzia patrzy na elektrownie, tak samo jak w przebiegu automatycznym.
const LOOK: f64 = 2.0;
/// Tyle sekund prawdziwego czasu gra szuka skutku porazki, a tyle kazdy wybuch jest na ekranie w zwyklym tempie.
const HUNT: f32 = 7.0;
const SHOW: f32 = 5.0;
/// Tyle wody [kg] juz cos zmienia.
const DRINK: f64 = 1.0e4;

impl Case {
    /// Czy gracz ma tu co robic. Gdzie rozstrzyga sam rdzen albo kule, zostaje przebieg automatyczny.
    pub fn hands(self, k: &Spec) -> bool {
        k.gas.is_none() && !matches!(self, Case::Full | Case::Helium | Case::Night | Case::Late)
    }
    /// Co sie zepsulo; `wet`: fala juz przyszla.
    pub fn broken(self, k: &Spec, wet: bool) -> &'static str {
        match self {
            Case::Wave if wet => "Fala zalała wszystko, co stoi nisko.",
            Case::Wave => "Trzęsienie ziemi odcięło sieć. Zaraz przyjdzie fala.",
            Case::Break => "Pękła rura i nie ma sieci.",
            Case::Pumps if k.primary.is_some() => "Z pękniętej rury ucieka woda, a główny wtrysk jest zepsuty.",
            Case::Pumps => "Stoją pompy zasilające, a główny wtrysk jest zepsuty.",
            Case::Worst => "Pękła rura i nic nie doleje wody. Rdzeń się stopi.",
            Case::Seal => "Pękła rura, a zawory wtrysku się zacięły. Rdzeń się stopi.",
            Case::Day => "Nie ma sieci, a diesel nie rusza.",
            Case::Jam => "Nie ma sieci, a pręty utknęły: reakcja trwa.",
            _ => "Nie ma sieci, więc duże pompy stoją.",
        }
    }
    /// Co trzeba utrzymac.
    pub fn aim(self, k: &Spec) -> &'static str {
        match self {
            Case::Worst => "Nie wypuść na zewnątrz więcej niż 0,1% jodu.",
            Case::Seal => "Na zewnątrz może wyjść najwyżej 0,002% jodu, a beton pod reaktorem ma zostać cały.",
            _ if k.contained => "Rdzeń, zbiornik i obudowa mają zostać całe.",
            _ => "Rdzeń i zbiornik mają zostać całe.",
        }
    }
}

/// Jak blisko porazki: 0 to spokoj, 1 to porazka. Do tego nazwa miernika i jego wartosc.
pub fn danger(p: &Plant, case: Case) -> (f64, &'static str, String) {
    let (k, num) = (&p.spec, crate::app::num);
    if let Some(most) = case.quota() {
        let v = p.dose.out / most;
        return (v.min(1.0), "Jod na zewnątrz", format!("{}%", num(100.0 * p.dose.out, if p.dose.out < 0.0001 { 4 } else if p.dose.out < 0.01 { 2 } else { 0 })));
    }
    let bare = p.bare();
    let water = if bare > 0.02 {
        let hot = ((p.dry - 400.0) / (k.melt - 400.0)).clamp(0.0, 1.0);
        (0.4 + 0.6 * hot, "Rdzeń bez wody", format!("{}%, {} °C", num(100.0 * bare, 0), num(p.dry, 0)))
    } else if let Some(l) = k.primary {
        let part = p.primary.water / l.volume;
        let low = l.bare[0] / l.volume;
        (0.4 * (1.0 - (part - low) / (1.0 - low)).clamp(0.0, 1.0), "Woda w obiegu", format!("{}%", num(100.0 * part, 0)))
    } else {
        let over = p.level() - k.core[1];
        (0.4 * (1.0 - over / (k.level - k.core[1])).clamp(0.0, 1.0), "Woda nad rdzeniem", format!("{} m", num(over.max(0.0), 1)))
    };
    // Zwykle cisnienie nie jest jeszcze zadnym niebezpieczenstwem.
    let calm = k.primary.map_or(k.pressure, |l| l.pressure) * 1.08;
    let burst = if p.ruptured || p.lid[0] > 0.0 { 1.0 } else { ((p.pressure() - calm) / (k.burst - calm)).clamp(0.0, 1.0) };
    let mut all = vec![water, (burst, "Ciśnienie w zbiorniku", format!("{} bar", num(p.pressure(), 0)))];
    if k.contained {
        let part = p.containment / k.limit();
        all.push(((0.9 * part).clamp(0.0, 1.0), "Ciśnienie w obudowie", format!("{}%", num(100.0 * part, 0))));
    }
    all.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}

/// Co gracz zrobil i kiedy pierwszy raz [s].
#[derive(Clone, Copy, Default, Debug)]
pub struct Deeds {
    pub blow: Option<f64>,
    pub trucks: Option<f64>,
    pub hatch: Option<f64>,
    pub bypass: Option<f64>,
    pub dump: Option<f64>,
    /// Woda [kg] z wozow, ze zbiornika z azotem i z drugiego wtrysku.
    pub gave: [f64; 3],
}

pub struct Exam {
    pub case: Case,
    pub judge: Judge,
    pub done: Option<Outcome>,
    /// Poziom wody i cisnienie w obudowie w chwili wyniku: bez zadnego ruchu gracza takie same jak w przebiegu automatycznym.
    pub end: [f64; 2],
    pub deeds: Deeds,
    /// Zdarzenia przed poczatkiem proby juz byly.
    left: f64,
    /// Ile sekund prawdziwego czasu minelo od wyniku, ile rzeczy juz peklo i jak dlugo jeszcze widac ostatnia.
    since: f32,
    hits: usize,
    hold: f32,
    pub graded: bool,
    /// Gra sama dobiera tempo, dopoki gracz nie wybierze wlasnego.
    pub auto: bool,
    slow: f32,
    seen: usize,
    /// Poprzedni pomiar niebezpieczenstwa: kiedy, ile i jak szybko roslo na sekunde.
    was: (f64, f64),
    trend: f64,
}

impl Exam {
    /// Nowe podejscie: elektrownia wprost z proby automatycznej, tuz po awarii.
    pub fn new(t: &Trial) -> Exam {
        Exam { case: t.case, judge: t.judge, done: None, end: [0.0; 2], deeds: Deeds::default(), left: 0.0, since: 0.0, hits: 0, hold: 0.0, graded: false, auto: true, slow: 0.0, seen: t.plant.events.len(), was: (0.0, 0.0), trend: 0.0 }
    }
    /// Przed krokiem: co sie zepsulo, zostaje zepsute, a po trzesieniu ziemi przychodzi fala. Mowi, czy wlasnie przyszla.
    pub fn before(&mut self, p: &mut Plant) -> bool {
        match self.case {
            Case::Pumps => {
                p.injection_ok = false;
                p.feed_on &= p.spec.primary.is_some();
            }
            // Nic nie dolewa wody, takze z zewnatrz.
            Case::Worst => p.trucks = false,
            Case::Seal => crate::trial::seal(p),
            _ => {}
        }
        if self.done.is_some() || self.left > 0.0 { return false }
        self.left = LOOK;
        self.judge.worsen(p)
    }
    /// Po kroku: czy proba wlasnie sie rozstrzygnela.
    pub fn after(&mut self, p: &Plant, dt: f64) -> bool {
        if self.done.is_some() { return false }
        let (d, t) = (&mut self.deeds, Some(p.time));
        if p.blow { d.blow = d.blow.or(t) }
        if p.trucks { d.trucks = d.trucks.or(t) }
        if p.hatch { d.hatch = d.hatch.or(t) }
        if !p.bypass_auto && p.bypass_set > 0.4 { d.bypass = d.bypass.or(t) }
        if p.bath.open { d.dump = d.dump.or(t) }
        for (n, v) in [p.hosed, p.backup.gush, if p.backup.spare { p.backup.lines.get(1).map_or(0.0, |l| l.flow) } else { 0.0 }].into_iter().enumerate() { d.gave[n] += v * dt }
        self.left -= dt;
        if self.left > 0.005 { return false }
        self.left = 0.0;
        self.done = self.judge.look(p, LOOK);
        self.end = [p.level(), p.containment];
        self.done.is_some()
    }
    /// Ile sekund proby zostalo.
    pub fn rest(&self, p: &Plant) -> f64 {
        (3600.0 * self.case.hours() - p.time).max(0.0)
    }
    /// Za ile sekund przyjdzie fala.
    pub fn tide(&self, p: &Plant) -> Option<f64> {
        (self.case == Case::Wave && !p.backup.flooded).then(|| (WAVE - p.time).max(0.0))
    }
    /// Gracz sam wybral tempo.
    pub fn grab(&mut self) {
        self.auto = false;
    }
    /// Raz na klatke: tempo na nastepna albo ocena, gdy skutek juz bylo widac. Brak tempa zostawia to, ktore jest.
    pub fn pace(&mut self, p: &Plant, dt: f32) -> Option<f32> {
        let hits = [p.exploded, p.ruptured, p.popped, p.shattered, p.fallen, p.lid[0] > 0.0].into_iter().filter(|b| *b).count();
        self.hold = if hits > self.hits { SHOW } else { (self.hold - dt).max(0.0) };
        self.hits = hits;
        if let Some(d) = self.done {
            self.since += dt;
            // Zdana konczy sie od razu, a stopiony rdzen ma jeszcze chwile, zeby pokazac, co z tego wyniknie.
            self.graded = if d.good { self.since > 1.2 } else if hits > 0 { self.since > 3.0 && self.hold == 0.0 } else { self.since > HUNT };
            return Some(if d.good || hits > 0 { 1.0 } else { 600.0 });
        }
        let (risk, ..) = danger(p, self.case);
        let gone = p.time - self.was.0;
        if gone >= 10.0 {
            let v = (risk - self.was.1) / gone;
            self.trend += (v - self.trend) * (gone / 60.0).min(1.0);
            self.was = (p.time, risk);
        }
        let fresh = p.events.len() > self.seen;
        self.seen = p.events.len();
        self.slow = (self.slow - dt).max(0.0);
        if fresh { self.slow = self.slow.max(0.8) }
        if !self.auto { return None }
        // Tyle sekund modelu do porazki, jezeli dalej bedzie tak, jak teraz.
        let eta = if self.trend > 1.0e-7 { (1.0 - risk) / self.trend } else { f64::MAX };
        let wild = self.case == Case::Jam && p.neutrons > 0.1;
        let mut v: f32 = if wild || p.time < 8.0 { 1.0 } else if p.time < 120.0 || eta < 300.0 { 10.0 } else if eta < 5400.0 || risk > 0.6 { 60.0 } else { 600.0 };
        if self.slow > 0.0 { v = v.min(10.0) }
        // Przed fala jest czas, zeby cos zrobic, a sama fale trzeba zobaczyc.
        if let Some(t) = self.tide(p) { v = v.min(if t < 60.0 { 10.0 } else { 60.0 }) }
        if p.backup.flooded && p.time < WAVE + 12.0 { v = 1.0 }
        Some(if self.hold > 0.0 { 1.0 } else { v })
    }
    /// Pomin czekanie na skutek i pokaz ocene.
    pub fn grade(&mut self) {
        self.graded |= self.done.is_some();
    }

    /// Jedno zdanie o tym, co zdecydowalo. `alike`: skonczylo sie dokladnie tak samo jak bez gracza, `alone`: sama elektrownia to zdaje.
    pub fn why(&self, p: &Plant, alike: bool, alone: bool) -> String {
        let (d, Some(o)) = (&self.deeds, self.done) else { return String::new() };
        let min = |t: f64| if t < 90.0 { format!("{} s", crate::app::num(t, 0)) } else { format!("{} min", crate::app::num(t / 60.0, 0)) };
        let pwr = p.spec.primary.is_some();
        let most = d.gave.iter().fold(DRINK, |a, &b| a.max(b));
        if o.good {
            let t = match self.case {
                Case::Worst | Case::Seal if !p.credit().is_empty() => return p.credit(),
                Case::Day if p.shelter.coil > 0.0 || p.shelter.left < 0.995 => return p.credit(),
                _ if alike => "Nic nie trzeba było robić: zabezpieczenia poradziły sobie same.",
                Case::Worst if d.hatch.is_some() => "Zdecydował upust: gaz przeszedł przez filtr, a obudowa wytrzymała.",
                Case::Worst | Case::Seal => "Zdecydowała obudowa: wytrzymała i zatrzymała jod.",
                Case::Jam if d.dump.is_some() => return tr("Zdecydował moderator wylany po {}: bez ciężkiej wody reakcja zgasła.").replacen("{}", &min(d.dump.unwrap()), 1),
                _ if d.gave[0] >= most => return tr("Zdecydowała woda z wozów strażackich. Popłynęła, bo zawory otwarte po {} obniżyły ciśnienie.").replacen("{}", &min(d.blow.unwrap_or(0.0)), 1),
                _ if d.gave[1] >= most && !pwr && d.blow.is_some() => "Zdecydował zbiornik z azotem: przy otwartych zaworach ciśnienie spadło i woda popłynęła bez prądu.",
                _ if d.gave[2] >= most => "Zdecydował drugi wtrysk: pompował, gdy główny stał.",
                _ if d.gave[1] >= most => "Zdecydował zbiornik z azotem: oddał wodę bez prądu i bez pomp.",
                Case::Pumps if d.bypass.is_some() => "Zdecydowało obejście turbiny: wystudziło obieg, ciśnienie spadło i z rury uciekało mniej wody.",
                _ => "Zdecydowały zabezpieczenia: wody w rdzeniu wystarczyło do końca.",
            };
            return tr(t).into();
        }
        if self.case == Case::Seal { return self.case.blame(p).unwrap_or_default() }
        let late = |t: Option<f64>| t.is_some_and(|t| t > 1500.0);
        tr(match self.case {
            _ if alone && d.blow.is_some() && d.gave[0] + d.gave[1] < DRINK => "Zaszkodziły otwarte zawory: wypuściły wodę, a nie było czym jej zastąpić. Sama elektrownia by to zdała.",
            _ if alone => "Zaszkodziły zmiany w sterowaniu: bez nich ta elektrownia to zdaje.",
            Case::Worst if d.hatch.is_none() => "Nikt nie otworzył upustu. Gaz rozerwał obudowę i wyszedł bez filtra.",
            Case::Worst if !p.backup.has(crate::plant::Source::Filter) => "Upust uratował obudowę, ale gaz wyszedł bez oczyszczenia. Potrzebny jest filtr.",
            Case::Worst => "Upust otwarto za późno albo na za krótko i gaz znalazł inną drogę.",
            _ if o.split => "Para rozszczelniła obudowę. Upust gazu obniża w niej ciśnienie.",
            Case::Jam if d.dump.is_some() => "Moderator wylano za późno. Moc rośnie od pierwszych sekund, więc trzeba to zrobić od razu.",
            Case::Jam => "Reakcja trwała dalej. Pręty utknęły, ale zgasi ją wylanie moderatora w pierwszych sekundach.",
            Case::Pumps if pwr && d.bypass.is_none() => "Wysokie ciśnienie wypychało wodę przez dziurę. Obejście turbiny otwarte na 100% studzi obieg i ucieka jej mniej.",
            _ if !pwr && self.judge.dry > 0.0 && d.trucks.is_some() && d.blow.is_none() => "Wozy podjechały, ale nie wtłoczyły wody: ciśnienie w reaktorze było za duże dla ich pomp. Obniżają je otwarte zawory.",
            Case::Wave | Case::Grid | Case::Break | Case::Day if !pwr && d.blow.is_none() => "Zabrakło wody. Wozy strażackie tłoczą ją tylko przy niskim ciśnieniu, a obniżają je otwarte zawory. Obie rzeczy trzeba zrobić wcześnie.",
            Case::Wave | Case::Grid | Case::Break | Case::Day if !pwr && d.trucks.is_none() => "Otwarte zawory wypuściły wodę, a nikt jej nie dolał. Razem z nimi wezwij wozy strażackie.",
            Case::Wave if !pwr && (late(d.blow) || late(d.trucks)) => "Zawory i wozy przyszły za późno. Po trzęsieniu ziemi jest jeszcze prąd, więc to najlepszy moment.",
            _ if !pwr && self.judge.dry > 0.0 && d.trucks.is_some() => "Wozy nie zdążyły. Otwarte zawory wypuszczają wodę od razu, a wozy tłoczą nową dopiero, gdy ciśnienie spadnie poniżej 9 barów. Pomoże zmiana projektu.",
            _ if self.judge.dry > 0.0 => "Zabrakło wody w rdzeniu, a tu ręcznie nie ma jej skąd wziąć. Pomoże zmiana projektu.",
            _ => "Ciśnienie rozerwało zbiornik. Obniżają je otwarte zawory.",
        }).into()
    }
}

/// Co po kolei probuje rozsadny gracz.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// Zawory i wozy od razu.
    Soak,
    /// Wozy od razu, a zawory dopiero, gdy wody jest malo: wczesniej wystarcza wtrysk.
    Later,
    /// Obejscie turbiny otwarte na cala szerokosc.
    Bypass,
    /// Moderator wylany od razu.
    Dump,
    /// Upust gazu z obudowy, gdy cisnienie rosnie, i od razu.
    Vent,
    Hatch,
}
impl Way {
    fn list(case: Case, k: &Spec) -> &'static [Way] {
        match case {
            Case::Worst => &[Way::Vent, Way::Hatch],
            // Rozstrzyga wyposazenie obudowy, a nie to, co gracz nacisnie.
            Case::Seal => &[],
            Case::Jam if k.heavy => &[Way::Dump],
            _ if k.primary.is_some() => &[Way::Bypass],
            _ => &[Way::Soak, Way::Later],
        }
    }
    /// Raz na chwile: to, co gracz naciska w panelu.
    pub fn act(self, p: &mut Plant) {
        match self {
            Way::Soak => (p.blow, p.trucks) = (true, true),
            Way::Later => {
                p.trucks = true;
                p.blow |= p.level() < p.spec.core[1] + 0.35 * (p.spec.level - p.spec.core[1]);
            }
            Way::Bypass => (p.bypass_auto, p.bypass_set) = (false, 1.0),
            Way::Dump => if !p.bath.open { p.dump() },
            Way::Vent => p.hatch |= p.containment > 0.7 * p.spec.limit(),
            Way::Hatch => p.hatch = true,
        }
    }
}
/// Rozsadny gracz: przechodzi niezdana probe w tle, zeby gra nie namawiala do ratowania czegos, czego uratowac sie nie da.
pub struct Savior {
    ways: std::slice::Iter<'static, Way>,
    /// Ruch, ktory teraz sprawdza albo ktory wystarczyl.
    pub way: Option<Way>,
    plant: Plant,
    exam: Exam,
    pub done: Option<bool>,
}
impl Savior {
    pub fn new(t: &Trial) -> Savior {
        let mut ways = Way::list(t.case, &t.plant.spec).iter();
        let way = ways.next().copied();
        Savior { ways, way, plant: (*t.first).clone(), exam: Self::sheet(t), done: way.is_none().then_some(false) }
    }
    /// Sedzia bez pamieci o przebiegu automatycznym.
    fn sheet(t: &Trial) -> Exam {
        Exam { judge: Judge::new(t.case, 0.0), ..Exam::new(t) }
    }
    pub fn go(&mut self, t: &Trial, secs: f64) {
        let Some(way) = self.way.filter(|_| self.done.is_none()) else { return };
        let p = &mut self.plant;
        let end = p.time + secs;
        while p.time < end - 0.005 {
            way.act(p);
            self.exam.before(p);
            p.run(LOOK);
            self.exam.after(p, LOOK);
            if let Some(o) = self.exam.done {
                if o.good { self.done = Some(true) } else {
                    self.way = self.ways.next().copied();
                    if self.way.is_none() { self.done = Some(false) }
                    (self.plant, self.exam) = ((*t.first).clone(), Self::sheet(t));
                }
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{App, Input};
    use crate::order::{begin, tests::solved, METRO};
    use crate::plan::{Fuel, Plan};
    use crate::plant::Source;

    fn game(name: &str) -> App {
        let mut a = App::new();
        a.folder = std::env::temp_dir().join(format!("elektrownia-solo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&a.folder);
        a
    }
    fn frame(a: &mut App) {
        a.frame(&Input { mouse: [-1.0e6; 2], ..Default::default() }, 1920.0, 1080.0, 1.0 / 60.0);
    }
    fn play(a: &mut App, act: impl Fn(&mut Plant)) -> bool {
        for _ in 0..60 * 600 {
            act(&mut a.run.as_mut().unwrap().plant);
            frame(a);
            let e = a.run.as_ref().unwrap().exam.as_ref().unwrap();
            if e.graded { return e.done.unwrap().good }
        }
        panic!("proba sie nie konczy")
    }
    fn spill(p: &mut Plant) { if !p.bath.open { p.dump() } }

    /// CANDU bez reguly o moderatorze oblewa jedna probe. Gracz zdaje ja sam i miasto przyjmuje elektrownie, dopoki projekt jest ten sam.
    #[test]
    fn reczny_wynik_zalicza_odbior() {
        let mut a = game("odbior");
        a.take(2);
        a.plan = Plan { rules: None, name: a.plan.name.clone(), ..solved(2) };
        a.check = a.plan.check();
        let count = |a: &mut App| { a.try_out(); while a.trials.as_ref().unwrap().iter().any(|t| t.done.is_none()) { a.attempt() } };
        count(&mut a);
        let bad: Vec<usize> = a.trials.as_ref().unwrap().iter().enumerate().filter(|t| !t.1.done.unwrap().good).map(|t| t.0).collect();
        assert!(bad.len() == 1 && a.trials.as_ref().unwrap()[bad[0]].case == Case::Jam && !a.accepted(), "{bad:?}");
        a.go_solo(bad[0]);
        assert!(play(&mut a, spill));
        a.run = None;
        frame(&mut a);
        assert!(a.accepted());
        // Kto sprzedal pompe albo cokolwiek innego, zdaje od nowa.
        let id = a.plan.first(crate::plan::Kind::Turbine).unwrap().id;
        a.plan.item_mut(id).unwrap().size[0] += 10.0;
        a.check = a.plan.check();
        count(&mut a);
        assert!(!a.accepted());
        let _ = std::fs::remove_dir_all(&a.folder);
    }

    /// Dwa bloki: gracz przechodzi probe w tym bloku, ktory ja oblal, a wynik nie przenosi sie na drugi.
    #[test]
    fn kazdy_blok_zdaje_osobno() {
        let mut a = game("bloki");
        a.take(METRO);
        a.try_out();
        let cases = crate::order::ORDERS[METRO].cases;
        let n = cases.len() + cases.iter().position(|c| c.hands(&a.check.spec.unwrap())).unwrap();
        let t = &mut a.trials.as_mut().unwrap()[n];
        assert_eq!(t.block, 1);
        while t.done.is_none() { t.go(2.0) }
        a.go_solo(n);
        assert!(a.block == 1 && a.twin.as_ref().unwrap().run.is_none());
        a.swap_block();
        assert!(a.block == 1 && a.run.as_ref().unwrap().exam.is_some(), "w czasie proby bloki sie nie zamieniaja");
        let good = play(&mut a, |p| if p.spec.primary.is_none() { (p.blow, p.trucks) = (true, true) });
        a.run = None;
        frame(&mut a);
        assert!(a.block == 1 && a.hands[n] == good);
        println!("{:?} {good} {:?}", cases, a.hands);
        // Bloki roznia sie tylko nazwa, wiec ten sam rysunek ma ten sam wynik; zmieniony juz nie.
        assert_eq!(a.hands[n - cases.len()], good);
        a.plan.items[0].at[0] += 20.0;
        a.check = a.plan.check();
        a.try_out();
        assert!(!a.hands[n] && a.hands[n - cases.len()] == good);
        let _ = std::fs::remove_dir_all(&a.folder);
    }

    /// Miernik na karcie: na poczatku proby daleko od konca, a w chwili porazki przy samym koncu.
    #[test]
    fn miernik_rosnie_do_porazki() {
        let all = [(Plan::preset(Fuel::Bwr), Case::Pumps), (Plan::preset(Fuel::Pwr), Case::Pumps), (begin(2), Case::Jam), (Plan::preset(Fuel::Bwr), Case::Worst), (begin(4), Case::Wave)];
        std::thread::scope(|s| for (plan, case) in all {
            s.spawn(move || {
                let mut t = Trial::new(case, &plan.check()).unwrap();
                let first = danger(&t.plant, case).0;
                while t.done.is_none() { t.go(2.0) }
                let last = danger(&t.plant, case);
                println!("{case:?} {first:.2} {last:?}");
                assert!(first < 0.3 && last.0 > 0.9 && !t.done.unwrap().good, "{case:?} {first} {last:?}");
            });
        });
    }

    /// Ocena mowi o tym, co naprawde sie stalo, a rada nie zacheca do czegos, co ten gracz juz zrobil.
    #[test]
    fn ocena_mowi_co_zdecydowalo() {
        let sit = |plan: &Plan, case, act: fn(&mut Plant)| {
            let mut t = Trial::new(case, &plan.check()).unwrap();
            let mut e = Exam::new(&t);
            let p = &mut t.plant;
            while e.done.is_none() {
                act(p);
                e.before(p);
                p.step();
                e.after(p, 0.01);
            }
            (e.done.unwrap().good, e.why(p, false, false))
        };
        let bwr = Plan::preset(Fuel::Bwr);
        let all: [(&Plan, Case, fn(&mut Plant), bool, &str); 8] = [
            (&bwr, Case::Wave, |p| (p.blow, p.trucks) = (true, true), true, "Zdecydowała woda z wozów"),
            (&bwr, Case::Wave, |p| p.blow = true, false, "Razem z nimi wezwij wozy"),
            (&bwr, Case::Pumps, |_| {}, false, "nie ma jej skąd wziąć"),
            // Na rysunku stoja wozy, wiec ocena mowi, czemu nie pomogly.
            (&bwr, Case::Pumps, |p| p.trucks = true, false, "za duże dla ich pomp"),
            (&bwr, Case::Pumps, |p| (p.blow, p.trucks) = (true, true), false, "Wozy nie zdążyły"),
            (&Plan::preset(Fuel::Pwr), Case::Pumps, |p| (p.bypass_auto, p.bypass_set) = (false, 1.0), true, "Zdecydowało obejście"),
            (&begin(2), Case::Jam, spill, true, "Zdecydował moderator"),
            (&begin(2), Case::Jam, |_| {}, false, "zgasi ją wylanie"),
        ];
        std::thread::scope(|s| for (plan, case, act, good, part) in all {
            s.spawn(move || { let (g, t) = sit(plan, case, act); assert!(g == good && t.contains(part), "{case:?} {g} {t}") });
        });
        assert!(!bwr.check().plant().unwrap().backup.has(Source::Filter));
    }
}
