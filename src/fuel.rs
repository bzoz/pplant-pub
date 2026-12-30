//! Paliwo: wzbogacenie, wypalanie i wymiana. Kazda kolumna siatki ma wlasne wypalenie.
//! Fabryczne paliwo na poczatku nie zmienia reaktywnosci: licza sie tylko roznice wzgledem niego.

use super::*;

/// Paliwo wzorcowe: wzbogacenie [%], masa uranu [t], wypalenie przy wyjmowaniu [MWd/kg]
/// i ile reaktywnosci zabiera kazda MWd/kg (juz z wypalajacym sie pochlaniaczem).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Feed {
    pub normal: f64,
    pub tons: f64,
    pub span: f64,
    pub wear: f64,
    /// Zapas reaktywnosci przy pelnej mocy z paliwem wzorcowym (zmierzony na modelu) i najwiekszy dodatek, ktory uniosa prety.
    pub hold: f64,
    pub most: f64,
}

/// Maszyna RBMK wymienia kolumne w pol godziny. Naprawde to kilkadziesiat kanalow, po jednym lub dwa na dobe.
const SWAP: f64 = 1800.0;
/// Tyle trwa, zanim kanal z nowa kaseta dojdzie do swojej mocy.
const SETTLE: f64 = 900.0;
/// Wymienia sie najstarsza trzecia czesc kaset w kolumnie, a reszta zostaje: swieze paliwo miesza sie ze starym.
const KEEP: f64 = 2.0 / 3.0;
/// Tyle reaktywnosci musi brakowac zimnemu rdzeniowi z wsunietymi pretami.
pub const MARGIN: f64 = -0.01;

/// Mnoznosc neutronow rosnie ze wzbogaceniem coraz wolniej.
fn grade(e: f64) -> f64 {
    (e / (e + 0.9)).ln()
}
/// Na starcie w rdzeniu jest paliwo w roznym wieku, przemieszane.
fn age(x: usize, nx: usize) -> f64 {
    // Krok bez wspolnego dzielnika z liczba kolumn: kazdy wiek trafia sie raz, a sasiedzi roznia sie mocno.
    let both = |mut a: usize, mut b: usize| { while b > 0 { (a, b) = (b, a % b) } a };
    let step = (nx * 2 / 5..nx).find(|&s| s > 0 && both(s, nx) == 1).unwrap_or(1);
    0.1 + 0.9 * ((x * step + 3) % nx) as f64 / (nx - 1) as f64
}

impl Spec {
    /// Ten sam reaktor z innym paliwem.
    pub fn enriched(mut self, e: f64) -> Spec {
        let n = self.feed.normal;
        self.enrich = e;
        // Rozgrzany uran-238 lapie wiecej neutronow. Im go mniej, tym slabszy ten hamulec.
        self.doppler *= (100.0 - e) / (100.0 - n);
        if self.tips > 0.0 {
            // Mocniejsze paliwo pozwala wstawic dodatkowe pochlaniacze: tak zmieniono RBMK po 1986 roku.
            self.void_coef = (self.void_coef - 0.059 * (e - n)).max(0.003);
        }
        // Wiekszy zapas wymaga mocniejszych pretow.
        if self.primary.is_none() || self.heavy { self.worth += self.spare().max(0.0) }
        self
    }
    /// Ile barow wytrzyma szczelna obudowa. BWR ma projektowo 3,1 bar ponad powietrze na zewnatrz, a Three Mile Island mial 4,5.
    pub fn limit(&self) -> f64 {
        if self.primary.is_some() { 4.5 } else { 4.1 }
    }
    /// Najmniejsza obudowa, ktora to wytrzyma, w mierze `house`. Zmierzone w modelu: decyduje para z urwanej grubej rury. W PWR jest jej tyle, ile wody w obiegu, a nie ile mocy.
    pub fn snug(&self) -> f64 {
        self.primary.map_or(0.58, |l| 0.7 * l.volume / 290.0 * 2772.0 / self.rated)
    }
    pub fn cramped(&self) -> bool {
        self.contained && self.gas.is_none() && self.house < self.snug()
    }
    /// Zapas reaktywnosci ponad paliwo wzorcowe. Reszte nadmiaru zjada wypalajacy sie pochlaniacz.
    pub fn spare(&self) -> f64 {
        let d = grade(self.enrich) - grade(self.feed.normal);
        // Zwykla woda i jej rury zabieraja za duzo neutronow, zeby naturalny uran podtrzymal reakcje. Ciezka tego nie robi.
        let poor = if self.heavy { 0.0 } else { 0.055 * (1.8 - self.enrich).max(0.0) };
        (if d > 0.0 { (0.15 * d).min(self.feed.most) } else { 0.1 * d }) - poor - self.clad.loss()
    }
    /// Wypalenie, przy ktorym paliwo trzeba wyjac [MWd/kg].
    pub fn span(&self) -> f64 {
        self.feed.span * self.enrich / self.feed.normal
    }
    /// Zapas przy pelnej mocy: prety do wyciagniecia albo bor do rozcienczenia.
    pub fn reserve(&self) -> f64 {
        self.feed.hold + self.spare()
    }
    /// Na ile dob pelnej mocy wystarczy tego zapasu.
    pub fn days(&self) -> f64 {
        self.lasts(self.reserve())
    }
    fn lasts(&self, reserve: f64) -> f64 {
        let burn = (reserve.max(0.0) / (self.feed.wear * self.feed.span / self.span())).min(0.5 * self.span());
        burn * self.feed.tons * 1000.0 / self.rated
    }
}

impl Plant {
    /// Paliwo z rysunku: ten sam wiek wzgledny co wzorcowe, ale inne wzbogacenie.
    pub(super) fn load(&mut self) {
        let k = self.spec;
        let nx = self.core.nx;
        self.core.burn = (0..nx).map(|x| age(x, nx) * k.span()).collect();
        self.core.rich = vec![0.0; nx];
        if k.enrich != k.feed.normal || k.clad.loss() > 0.0 {
            self.refresh();
            self.weak = !self.settle_in();
        }
    }
    fn refresh(&mut self) {
        let k = self.spec;
        let (extra, l, s) = (k.spare(), k.span(), k.feed.span * k.feed.wear);
        let nx = self.core.nx;
        for x in 0..nx { self.core.rich[x] = extra + s * (age(x, nx) - self.core.burn[x] / l) }
    }
    /// Wypala paliwo i przesuwa maszyne wymieniajaca kolumne.
    pub(super) fn consume(&mut self, dt: f64) {
        self.burn(self.neutrons.min(10.0) * dt / 86400.0);
        if let Some((x, was, done)) = self.changing {
            let done = (done + dt / SWAP).min(1.0);
            self.core.burn[x] = was * (1.0 - (1.0 - KEEP) * done);
            self.changing = Some((x, was, done));
            if done >= 1.0 {
                self.changing = None;
                self.weak = false;
                self.core.share = self.core.shares();
                self.log("Maszyna wymieniła paliwo w kolumnie");
            }
        }
        // Po wymianie z suwnicy w czasie pracy kanal rozgrzewa sie i dochodzi do mocy powoli.
        let part = (dt / SETTLE).min(1.0);
        for m in &mut self.mix {
            let d = part.min(m.2);
            m.2 -= d;
            self.core.burn[m.0] = (self.core.burn[m.0] + m.1 * d).max(0.0);
        }
        if self.mix.iter().any(|m| m.2 <= 0.0) {
            self.mix.retain(|m| m.2 > 0.0);
            self.weak = false;
            self.core.share = self.core.shares();
        }
        self.refresh();
    }
    /// `days`: doby pracy na pelnej mocy.
    fn burn(&mut self, days: f64) {
        let k = self.spec;
        let per = k.rated * days / (k.feed.tons * 1000.0);
        for (b, s) in self.core.burn.iter_mut().zip(self.core.flux.chunks_exact(self.core.nz)) { *b += per * mean(s) }
        self.days += days;
    }

    fn reach(&mut self) -> f64 {
        self.align();
        self.solve() + self.critical + self.extra + self.common()
    }
    /// Szuka polozenia pretow (w PWR najpierw stezenia boru), przy ktorym reakcja sie rownowazy.
    fn balance(&mut self) -> bool {
        if self.spec.primary.is_some_and(|l| l.boron > 0.0) {
            self.rods = self.spec.rods;
            for _ in 0..3 {
                let ppm = self.boron + self.reach() / (BORON * self.dense());
                self.dissolve(ppm.max(0.0));
            }
            if self.boron > 0.0 { return true }
        }
        let (mut a, mut b) = (Plant::reserve(self), 0.98);
        self.rods = a;
        if self.reach() < 0.0 { return false }
        for _ in 0..16 {
            self.rods = 0.5 * (a + b);
            if self.reach() > 0.0 { a = self.rods } else { b = self.rods }
        }
        true
    }
    /// Rozklad mocy, pary i ksenonu po dlugiej pracy z obecnym paliwem.
    fn settle_in(&mut self) -> bool {
        let k = self.spec;
        let burn = k.xenon[1];
        let n = self.neutrons;
        let heat = self.power();
        let mut ok = true;
        self.core.trim.fill(0.0);
        for _ in 0..4 {
            for _ in 0..150 {
                let tw = self.water_t();
                let c = &mut self.core;
                let cells = c.flux.len();
                for i in 0..cells {
                    let f = c.flux[i];
                    let near = |x: &mut f64, goal: f64| *x += (goal - *x) * 0.08;
                    near(&mut c.past[i], f);
                    near(&mut c.iodine[i], n * f);
                    near(&mut c.xenon[i], (XENON + burn) * n * f / (XENON + burn * n * f));
                    if k.gas.is_none() { near(&mut c.fuel[i], tw + f * heat / k.fuel_ua) }
                    near(&mut c.given[i], f * heat / cells as f64);
                }
                if k.gas.is_some() {
                    let t = self.rest(&self.core.flux, heat);
                    for (x, t) in self.core.fuel.iter_mut().zip(t) { *x += (t - *x) * 0.08 }
                }
                if k.primary.is_none() {
                    let v = self.bubbles(0.0, self.feed, self.feed_temp);
                    let bias = self.bias;
                    for (x, v) in self.core.void.iter_mut().zip(v) { *x += ((v * bias).min(0.95) - *x) * 0.08 }
                }
                let g = self.local();
                for _ in 0..8 { self.core.sweep(&g); }
            }
            ok = self.balance();
        }
        self.core.share = self.core.shares();
        self.iodine = mean(&self.core.iodine);
        self.xenon = mean(&self.core.xenon) / self.settled;
        self.void = if k.primary.is_none() { mean(&self.core.void) } else { self.void };
        self.fuel = mean(&self.core.fuel);
        self.groups = std::array::from_fn(|i| BETA[i] / (LAMBDA[i] * k.life) * n);
        ok
    }

    /// Na ile dob pelnej mocy wystarczy tego, co jest teraz w rdzeniu.
    pub fn left(&self) -> f64 {
        if self.weak { return 0.0 }
        self.spec.lasts(self.spec.feed.hold + mean(&self.core.rich))
    }

    /// Czy elektrownia pracuje spokojnie, wiec mozna przeskoczyc miesiac.
    pub fn steady(&self) -> bool {
        !self.spec.magic && self.auto && self.scram.is_none() && !self.starting && (self.grid || self.spec.open) && self.neutrons > 0.2
            && self.hole.is_none() && !self.tube && self.changing.is_none() && self.core.pulled.is_none() && self.slag == 0.0
    }
    /// Trzydziesci dob pracy na obecnej mocy. Zegar stoi, zmienia sie tylko paliwo. Zwraca, czy starczylo go do konca.
    pub fn month(&mut self) -> bool {
        if !self.steady() { return false }
        for _ in 0..3 {
            self.burn(10.0 * self.neutrons);
            self.refresh();
            if !self.settle_in() {
                self.weak = true;
                self.events.push((self.time, "Paliwo się kończy: pręty są już wysunięte"));
                return false;
            }
        }
        self.weak = false;
        self.events.push((self.time, "Minął miesiąc pracy"));
        true
    }

    /// RBMK wymienia paliwo w czasie pracy: kazdy kanal ma wlasny korek w pokrywie.
    pub fn online(&self) -> bool {
        self.spec.tips > 0.0 || self.spec.gas.is_some() || self.spec.heavy
    }
    pub fn whole(&self) -> bool {
        !self.shattered && !self.ruptured && self.hole.is_none() && self.slag == 0.0 && self.lid[0] == 0.0 && self.melted() == 0.0 && !self.lost
    }
    /// Czy reaktor da sie teraz ostudzic i otworzyc.
    pub fn openable(&self) -> bool {
        self.spec.refuels() && !self.online() && !self.outage && self.scram.is_some() && self.rods > 0.98 && self.whole()
    }
    /// Studzi i otwiera reaktor. To kilka dni, wiec gra je przeskakuje.
    pub fn open_up(&mut self) -> bool {
        if !self.openable() { return false }
        self.cool_down();
        // Na czas wymiany woda dostaje duzo boru.
        if self.spec.primary.is_some() { self.dissolve(INJECTED) }
        self.outage = true;
        self.scram = Some((Trip::Manual, self.time));
        self.events.push((self.time, "Reaktor otwarty do wymiany paliwa"));
        true
    }
    pub fn close_up(&mut self) {
        if !self.outage { return }
        self.outage = false;
        self.weak = false;
        self.cool_down();
        self.events.push((self.time, "Reaktor zamknięty, gotowy do rozruchu"));
    }
    /// Miejsca w rdzeniu widoczne z hali: kazde to jedna, dwie albo trzy kolumny siatki.
    pub fn groups(&self) -> usize {
        let nx = self.core.nx;
        nx.div_ceil(nx.div_ceil(12))
    }
    fn columns(&self, g: usize) -> std::ops::Range<usize> {
        let (n, nx) = (self.groups(), self.core.nx);
        g * nx / n..(g + 1) * nx / n
    }
    /// Najstarsza trzecia czesc paliwa w miejscu `g`: wypalenie [MWd/kg]. Przy otwartym reaktorze kasety
    /// maja za soba jeden, dwa i trzy okresy pracy, a RBMK wymienia je pojedynczo, wiec bierze przecietna.
    pub fn oldest(&self, g: usize) -> f64 {
        mean(&self.core.burn[self.columns(g)]) * if self.online() { 1.0 } else { 1.5 }
    }
    /// Kaseta o wypaleniu `new` zamiast wyjetej o wypaleniu `old`.
    pub fn insert(&mut self, g: usize, old: f64, new: f64) {
        let d = (new - old) / 3.0;
        let whole = mean(&self.core.burn[self.columns(g)]).max(1.0e-9);
        for x in self.columns(g) {
            // Zmiana jest proporcjonalna, zeby zadna kolumna nie zeszla ponizej zera.
            let d = if d < 0.0 { d * self.core.burn[x] / whole } else { d };
            if self.outage { self.core.burn[x] = (self.core.burn[x] + d).max(0.0) } else { self.mix.push((x, d, 1.0)) }
        }
        if self.outage {
            self.refresh();
            self.rods = 1.0;
            self.rho = self.reach();
        }
    }
    /// Czy kanal po wymianie dochodzi jeszcze do mocy.
    pub fn mixing(&self) -> bool {
        !self.mix.is_empty()
    }
    pub fn changeable(&self) -> bool {
        self.outage || self.online() && self.changing.is_none() && self.whole()
    }
    /// Swieze paliwo w kolumnie `x`. Falsz, gdy teraz nie mozna albo prety nie utrzymalyby takiego rdzenia.
    pub fn change(&mut self, x: usize) -> bool {
        if !self.changeable() || x >= self.core.nx { return false }
        if !self.outage {
            self.changing = Some((x, self.core.burn[x], 0.0));
            self.log("Maszyna zaczyna wymianę paliwa");
            return true;
        }
        let old = self.core.burn[x];
        self.core.burn[x] *= KEEP;
        self.refresh();
        // W PWR liczy sie takze bor z wymiany.
        self.rods = 1.0;
        self.rho = self.reach();
        if self.rho < MARGIN { return true }
        self.core.burn[x] = old;
        self.refresh();
        self.rho = self.reach();
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(k: Spec, e: f64) -> Plant {
        let mut p = Plant::new(k.enriched(e));
        p.run(60.0);
        p
    }

    #[test]
    fn mocniejsze_paliwo_ma_wiekszy_zapas() {
        for (k, list) in [(BWR, [3.0, 4.2, 10.0, 93.0]), (PWR, [2.4, 3.0, 5.0, 93.0]), (RBMK, [1.8, 2.0, 2.4, 10.0])] {
            let mut last = 0.0;
            for e in list {
                let p = with(k, e);
                let d = p.spec.days();
                println!("{} {e}%: {d:.0} dni, prety {:.2}, bor {:.0}, moc {:.0}, {:?}", k.name, p.rods, p.boron, p.power(), p.events);
                assert!(d >= last && p.scram.is_none(), "{} {e}", k.name);
                if e >= k.feed.normal { assert!((p.power() / k.rated - 1.0).abs() < 0.03) }
                last = d;
            }
        }
    }

    /// Ksenon po wylaczeniu: slabe paliwo utyka w jamie jodowej, a okretowe rusza.
    #[test]
    fn okretowe_paliwo_przebija_ksenon() {
        let over = |e: f64| {
            let mut p = with(RBMK, e);
            p.history(&[(0.0, 9.0)]);
            p.rods = Plant::reserve(&p);
            p.reach()
        };
        let (weak, strong) = (over(2.0), over(93.0));
        println!("{weak} {strong}");
        assert!(weak < 0.0 && strong > 0.0);
    }

    /// Miesiace pracy wyciagaja prety, a wymiana paliwa wsuwa je z powrotem.
    #[test]
    fn paliwo_sie_wypala_i_wymienia() {
        let mut p = with(BWR, BWR.feed.normal);
        let first = p.rods;
        let mut n = 0;
        while p.month() {
            n += 1;
            p.run(120.0);
            println!("{n}: {:.0} MW, prety {:.3}", p.power(), p.rods);
            assert!(p.scram.is_none() && (p.power() / BWR.rated - 1.0).abs() < 0.03, "miesiac {n}: {} MW {:?}", p.power(), p.events);
            assert!(n < 40);
        }
        println!("{n} miesiecy, prety {first} -> {}", p.rods);
        assert!((3..20).contains(&n) && p.rods < first);
        // Dalej moc sama spada, ale reaktor pracuje.
        p.run(300.0);
        println!("na resztkach: {:.0} MW", p.power());
        assert!(p.weak && p.scram.is_none() && p.power() > 0.7 * BWR.rated);
        p.trip(Trip::Manual);
        p.run(60.0);
        assert!(p.open_up());
        let mut old: Vec<usize> = (0..p.core.nx).collect();
        old.sort_by(|a, b| p.core.burn[*b].total_cmp(&p.core.burn[*a]));
        for x in &old[..p.core.nx / 2] { assert!(p.change(*x), "{}", p.rho) }
        println!("zimny, prety wsuniete: {}", p.rho);
        p.close_up();
        assert!(p.starting && p.rho < 0.0);
    }

    /// Po wymianie paliwa automat sam wraca od zimnego reaktora do pelnej mocy.
    #[test]
    fn po_wymianie_rusza() {
        std::thread::scope(|s| for k in [BWR, PWR] {
            s.spawn(move || {
                let mut p = with(k, k.feed.normal);
                assert!(p.month());
                p.trip(Trip::Manual);
                p.run(60.0);
                assert!(p.open_up());
                for x in 0..p.core.nx / 3 { p.change(3 * x); }
                p.close_up();
                let mut hours = 0;
                while p.power() < 0.95 * k.rated && hours < 40 {
                    p.run(3600.0);
                    if !p.turbine_on && p.vessel.s.p > 0.97 * k.pressure { p.roll() }
                    if p.speed > 0.995 && !p.grid { p.sync() }
                    hours += 1;
                }
                println!("{} po {hours} h: {:.0} MW, {:?}", k.name, p.power(), p.events);
                assert!(hours < 40 && p.scram.is_none());
            });
        });
    }

    #[test]
    fn rbmk_wymienia_w_czasie_pracy() {
        let mut p = with(RBMK, 2.0);
        let x = (0..p.core.nx).max_by(|a, b| p.core.burn[*a].total_cmp(&p.core.burn[*b])).unwrap();
        let rods = p.rods;
        assert!(p.change(x) && !p.change(x));
        let mut top = 0.0f64;
        for _ in 0..40 { p.run(50.0); top = top.max(p.power()) }
        println!("moc najwyzej {top}, prety {rods} -> {}, kolumna {}x, paliwo {:.0}", p.rods, p.core.shares()[x], most(&p.core.fuel));
        assert!(p.changing.is_none() && p.core.burn[x] < 0.7 * 20.0 && p.scram.is_none() && top < 1.05 * RBMK.rated && p.rods > rods, "{:?}", p.events);
        assert!(most(&p.core.fuel) < 2000.0);
    }

    /// Po 1986 roku: 2,4% i dodatkowe pochlaniacze. Ta sama noc nie konczy sie wybuchem.
    #[test]
    fn poprawiony_rbmk_przetrwa_noc() {
        for (e, boom) in [(2.0, true), (2.4, false)] {
            let mut p = with(RBMK, e);
            p.auto = false;
            p.history(&[(0.5, 23.0), (0.01, 1.5)]);
            p.hold(0.0625, 0.0, 300.0);
            p.recirc_on = false;
            p.run(4.0);
            p.trip(Trip::Manual);
            p.run(60.0);
            println!("{e}: {} MW, {:?}", p.peak, p.events);
            assert_eq!(p.shattered, boom);
        }
    }
}
