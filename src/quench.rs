//! Zbiornik zrzutowy PWR: para z zaworu stabilizatora wpada dziurkami pod chlodna wode i tam sie skrapla.
//! Miesci jeden krotki zrzut. Gdy zawor nie zamknie sie dlugo, woda sie grzeje, sciska azot nad soba i peka membrana,
//! a dalej wszystko idzie do obudowy, jak w Three Mile Island.
//!
//! Liczby z podrecznika szkoleniowego NRC o blokach Westinghouse (ML11223A213, s. 3.2-11 i 3.2-30): 1800 stop szesciennych, trzy czwarte wody,
//! azot 3 psi nad cisnienie atmosferyczne, membrana na 100 psi, po zrzucie godzina chlodzenia.

use super::*;

/// Objetosc zbiornika przy bloku wielkosci gotowca [m3] i jaka jej czesc zajmuje woda.
pub const ROOM: f64 = 51.0;
const FILL: f64 = 0.75;
/// Zwykla temperatura wody i cisnienie azotu nad nia [bar].
const COOL: f64 = 40.0;
const GAS: f64 = 1.2;
/// Przy takiej roznicy cisnien peka membrana [bar].
pub const DISC: f64 = 6.9;
/// Alarm goracej wody w zbiorniku [°C]; w podreczniku 114°F.
pub const WARM: f64 = 46.0;
/// Tyle sekund ma dopompowywanie zimnej wody i odprowadzanie cieplej po zrzucie: po godzinie jest prawie jak przedtem.
const CALM: f64 = 1800.0;
/// Tak szybko goraca woda paruje i przelewa sie przez pekniete okno [s].
const RUSH: f64 = 15.0;

#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Quench {
    /// Wielkosc wzgledem gotowca. Zero: nie ma zbiornika i zawor zrzuca prosto do obudowy.
    pub size: f64,
    /// Woda [kg] i jej temperatura.
    pub water: f64,
    pub t: f64,
    pub burst: bool,
    /// Ile wpada teraz ze stabilizatora i ile wychodzi do obudowy [kg/s].
    pub into: f64,
    pub out: f64,
    /// Jod, ktory zostal w wodzie: czesc zapasu rdzenia.
    pub iodine: f64,
}

impl Quench {
    pub fn new(size: f64) -> Self {
        Quench { size, water: FILL * ROOM * size / at_t(COOL).vf, t: COOL, ..Default::default() }
    }
    /// Jaka czesc zbiornika zajmuje woda.
    pub fn level(&self) -> f64 {
        if self.size > 0.0 { (self.water * at_t(self.t).vf / (ROOM * self.size)).min(1.0) } else { 0.0 }
    }
    /// Cisnienie w zbiorniku [bar]: azot scisniety woda i para nad nia. Po peknieciu membrany jest takie jak w obudowie.
    pub fn pressure(&self, outer: f64) -> f64 {
        if self.burst { return outer }
        let azote = (GAS - at_t(COOL).p) * (1.0 - FILL) / (COOL + 273.0);
        azote * (self.t + 273.0) / (1.0 - self.level()).max(0.02) + at_t(self.t).p
    }
    /// Krok: wpada `m` [kg/s] o energii `e` [kW], w obudowie jest `outer` [bar]. `tidy`: jest prad, wiec po zrzucie zbiornik wraca do zwyklego stanu.
    /// Zwraca, co wychodzi do obudowy [kg/s, kW].
    pub fn step(&mut self, m: f64, e: f64, outer: f64, tidy: bool, dt: f64) -> [f64; 2] {
        if self.size <= 0.0 { return [m, e] }
        self.into = m;
        let heat = self.water * CP * self.t + e * dt;
        self.water += m * dt;
        self.t = heat / (self.water * CP);
        self.out = 0.0;
        if !self.burst {
            self.burst = self.pressure(outer) > outer + DISC;
            if m <= 0.0 && tidy {
                let new = Quench::new(self.size);
                self.t += (new.t - self.t) * dt / CALM;
                self.water += (new.water - self.water) * dt / CALM;
            }
            return [0.0; 2];
        }
        // Przez okno po membranie ucieka para z przegrzanej wody i to, co sie nie miesci.
        let boil = (self.water * CP * (self.t - at_p(outer).t) / LATENT / RUSH).max(0.0);
        let over = ((self.water - 0.95 * ROOM * self.size / at_t(self.t).vf) / RUSH).max(0.0);
        self.out = boil + over;
        self.water -= self.out * dt;
        self.t -= boil * LATENT * dt / (self.water * CP);
        [self.out, self.out * CP * self.t + boil * LATENT]
    }
}
/// Cieplo parowania [kJ/kg].
const LATENT: f64 = 2250.0;

impl Spec {
    /// Obudowa z sucha podloga: PWR. Woda pojawia sie w niej dopiero po wycieku.
    /// Pozostale obudowy maja na dnie basen, ktory jest czescia projektu.
    pub fn dry(&self) -> bool {
        self.primary.is_some() && self.gas.is_none() && !self.ship && !self.heavy
    }
}

/// Tyle wody pod reaktorem wystarcza, zeby przykryc stop [kg].
const PIT: f64 = 50_000.0;

impl Plant {
    /// Woda, ktora zebrala sie na dnie obudowy od poczatku [kg].
    pub fn spilt(&self) -> f64 {
        (self.pool_mass - if self.spec.dry() { self.fog } else { self.spec.sump }).max(0.0)
    }
    /// Ile wody grzeje sie jak wszystko, co przyjmuje cieplo na dole obudowy [kg]. W PWR to beton i stal, a dopiero po wycieku takze woda.
    pub(super) fn heft(&self) -> f64 {
        self.pool_mass + if self.spec.dry() { self.spec.sump } else { 0.0 }
    }
    /// Na ile stop, ktory wypadl ze zbiornika, trafia do wody.
    pub(super) fn pit(&self) -> f64 {
        if self.spec.dry() { (self.spilt() / (PIT * self.spec.rated / 2772.0)).min(1.0) } else { 1.0 }
    }
    /// Zrzut ze stabilizatora przez zbiornik. Zwraca, co trafia do obudowy [kg/s, kW].
    pub(super) fn quench(&mut self, m: f64, e: f64, dt: f64) -> [f64; 2] {
        let was = self.quench.burst;
        let out = self.quench.step(m, e, self.containment, !self.dark && !self.lost, dt);
        if self.quench.burst && !was { self.log("Pęka membrana zbiornika zrzutowego: para idzie do obudowy") }
        out
    }
    /// Postoj na wymiane paliwa: dno jest wypompowane, a zbiornik ma nowa membrane i swieza wode.
    pub(super) fn swab(&mut self) {
        if !self.spec.dry() { return }
        self.quench = Quench::new(self.quench.size);
        (self.pool_mass, self.fog) = (0.0, 0.0);
    }
    /// Stan z dawnego zapisu: PWR mial na dnie basen, a teraz ma sucha podloge i zbiornik zrzutowy.
    pub fn dried(&mut self) {
        if self.spec.dry() { self.pool_mass = (self.pool_mass - self.spec.sump).max(0.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Fuel, Kind, Plan};

    fn plant(f: Fuel) -> Plant {
        let mut p = Plan::preset(f).check().plant().unwrap();
        p.run(60.0);
        p
    }
    fn told(p: &Plant, s: &str) -> bool {
        p.events.iter().any(|e| e.1.contains(s))
    }

    /// Zrzut, na ktory zbiornik jest zrobiony: para o objetosci 110% tego, co w stabilizatorze nad 25% wody. Podrecznik podaje najwyzej 50 psi i 93°C.
    /// U nas woda jest o kilkanascie stopni cieplejsza, bo cala para z rysunku wpada naraz.
    #[test]
    fn projektowy_zrzut_miesci_sie_w_zbiorniku() {
        let mut q = Quench::new(1.0);
        q.t = 49.0;
        let (m, s) = (1.1 * 0.75 * 51.0 / at_p(155.0).vg, at_p(155.0));
        for _ in 0..1000 { assert_eq!(q.step(m / 100.0, m / 100.0 * s.hg, 1.013, false, 0.1), [0.0; 2]) }
        println!("{m:.0} kg pary: {:.0} C, {:.1} bar, woda {:.0}%", q.t, q.pressure(1.013), 100.0 * q.level());
        assert!((90.0..112.0).contains(&q.t) && (2.0..4.5).contains(&q.pressure(1.013)) && !q.burst);
        // Potem w ok. godzine wraca do zwyklego stanu.
        for _ in 0..36_000 { q.step(0.0, 0.0, 1.013, true, 0.1); }
        println!("po godzinie {:.0} C, woda {:.0}%", q.t, 100.0 * q.level());
        assert!(q.t < 50.0 && (q.level() - FILL).abs() < 0.02);
    }

    /// Krotkie otwarcie zaworu: para skrapla sie w zbiorniku, a obudowa nic o tym nie wie.
    #[test]
    fn para_skrapla_sie_w_zbiorniku() {
        let mut p = plant(Fuel::Pwr);
        let was = p.quench;
        assert!(was.size == 1.0 && p.spilt() == 0.0 && p.pool_mass == 0.0, "{was:?}");
        p.stuck = true;
        p.relief = 1.0;
        p.run(60.0);
        (p.stuck, p.relief_ok) = (false, false);
        p.run(30.0);
        let q = p.quench;
        println!("po minucie: {:.0} C, {:.1} bar, woda {:.0}%, obudowa {:.3} bar, na dnie {:.0} kg", q.t, q.pressure(p.containment), 100.0 * q.level(), p.containment, p.spilt());
        assert!(q.t > was.t + 5.0 && q.water > was.water + 500.0 && !q.burst);
        assert!(p.spilt() < 1.0 && p.containment < 1.02 && !told(&p, "membrana"));
    }

    /// Zacieta para grzeje wode, sciska azot i po kilku minutach peka membrana. Dopiero wtedy na dnie zbiera sie woda, a cisnienie rosnie.
    #[test]
    fn dlugi_zrzut_peka_membrane() {
        let mut p = plant(Fuel::Pwr);
        (p.stuck, p.relief) = (true, 1.0);
        let from = p.time;
        while !p.quench.burst && p.time < from + 3600.0 {
            p.run(1.0);
            if !p.quench.burst { assert!(p.spilt() < 1.0 && p.containment < 1.03, "{} {}", p.spilt(), p.containment) }
        }
        let t = (p.time - from) / 60.0;
        println!("membrana po {t:.1} min, woda {:.0} C", p.quench.t);
        // W Three Mile Island po 15 min, ale tam zbiornik mial jeszcze wlasny zawor, ktory otworzyl sie po 3 min i odciazal membrane.
        assert!((2.0..15.0).contains(&t) && told(&p, "membrana"), "{t}");
        p.run(1800.0);
        println!("pol godziny pozniej: na dnie {:.0} t, obudowa {:.2} bar, zbiornik {:.0} C, {:.0}%", p.spilt() / 1000.0, p.containment, p.quench.t, 100.0 * p.quench.level());
        assert!(p.spilt() > 10_000.0 && p.containment > 1.05);
        assert!((95.0..115.0).contains(&p.quench.t));
    }

    /// Masa sie zgadza: co ucieklo z obiegu, jest w zbiorniku, na dnie albo w powietrzu.
    #[test]
    fn nic_nie_ginie_po_drodze() {
        let mut p = plant(Fuel::Pwr);
        (p.stuck, p.relief) = (true, 1.0);
        let (lost, had) = (p.primary.lost, p.quench.water);
        p.run(1500.0);
        let (lost, got) = (p.primary.lost - lost, p.pool_mass + p.quench.water - had);
        println!("ucieklo {lost:.0} kg, jest {got:.0} kg");
        assert!(p.quench.burst && (got / lost - 1.0).abs() < 0.02);
    }

    /// Bez rury zrzutowej nie ma zbiornika, a ukryty zawor wypuszcza pare prosto do obudowy.
    #[test]
    fn bez_rury_nie_ma_zbiornika() {
        let mut d = Plan::preset(Fuel::Pwr);
        let id = d.first(Kind::Relief).unwrap().id;
        d.remove(id);
        let p = d.check().plant().unwrap();
        assert!(p.quench.size == 0.0 && p.quench.level() == 0.0);
        assert_eq!(Quench::default().step(3.0, 9.0, 1.0, true, 0.01), [3.0, 9.0]);
    }

    /// Sucha podloga jest tylko w PWR. Inne obudowy maja swoj basen jak dawniej.
    #[test]
    fn suche_dno_tylko_w_pwr() {
        for f in Fuel::ALL {
            let Some(mut p) = Plan::preset(f).check().plant() else { continue };
            p.run(600.0);
            assert_eq!(p.spec.dry(), f == Fuel::Pwr, "{f:?}");
            if f == Fuel::Pwr { assert!(p.pool_mass < 1.0 && p.bilge() == 0.0 && p.containment < 1.02) } else { assert!(p.quench.size == 0.0 && p.pool_mass >= p.spec.sump * 0.99, "{f:?}") }
        }
    }

    /// Pompa bierze wode z dna dopiero wtedy, gdy cos na nie wycieklo. Gdy woda ucieka rurka wytwornicy poza obudowe, podloga jest sucha i po oproznieniu zbiornika nie ma skad brac.
    #[test]
    fn pompa_siega_na_dno_dopiero_po_wycieku() {
        let run = |leak: bool| {
            let mut p = plant(Fuel::Pwr);
            if leak { p.hole = Some(Break::Loop(0.05)) } else { p.tube = true }
            for l in &mut p.backup.lines { l.left = if leak { 0.3 } else { 0.02 } }
            let (mut sump, mut air) = (false, false);
            for _ in 0..14_400 {
                p.run(1.0);
                sump |= p.backup.sump && p.injection > 10.0;
                air |= p.outlook(0) == "zasysa powietrze";
            }
            println!("na dnie {:.0} t, dla pomp {:.0} t, z dna {sump}, powietrze {air}", p.spilt() / 1000.0, p.bilge() / 1000.0);
            (p.spilt(), sump, air)
        };
        let (wet, sump, air) = run(true);
        assert!(wet > 200_000.0 && sump && !air);
        let (wet, sump, air) = run(false);
        assert!(wet < 100_000.0 && !sump && air);
    }

    /// Chwila zapisana, gdy PWR mial jeszcze wode na dnie i rure zrzutowa do niej. Po wczytaniu dno jest suche, zbiornik stoi u konca tej samej rury i peka jak w nowym ukladzie.
    #[test]
    fn stary_zapis_dostaje_suche_dno_i_zbiornik() {
        use crate::run::Run;
        for spilt in [0.0, 80_000.0] {
            let old = Plan::load(&Plan::direct(Fuel::Pwr).save()).unwrap();
            let c = old.check();
            assert!(c.relief && crate::scene::tub(&old, &c).is_some());
            let mut r = Run::new(&c, &old).unwrap();
            let mut q = r.moment();
            let k = r.plant.spec;
            let plant = q["plant"].as_object_mut().unwrap();
            plant.remove("quench");
            plant.insert("pool_mass".into(), (k.sump + spilt).into());
            r.resume(&q).unwrap();
            let p = &mut r.plant;
            assert!((p.pool_mass - spilt).abs() < 1.0 && p.quench == Quench::new(1.0), "{} {:?}", p.pool_mass, p.quench);
            (p.stuck, p.relief) = (true, 1.0);
            p.run(1500.0);
            assert!(p.quench.burst && p.spilt() > spilt && told(p, "membrana"));
        }
    }
}
