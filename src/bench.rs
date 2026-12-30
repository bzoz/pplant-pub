//! Warsztaty z samouczka: jeden prawdziwy element elektrowni, a reszte zalatwia magia.
//! Suwaki zmieniaja to, co w zwyklej grze wynika z calosci: temperature wody, pare, cisnienie.
//! Liczby daja te same wzory co w zwyklej pracy: siatka rdzenia, kinetyka, wytwornica, turbina i skraplacz.

use super::*;
use crate::steam::at_t;

/// Co stoi w warsztacie.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Rig {
    /// Sam rdzen. Woda ma zawsze taka temperature i tyle pary, ile nastawi gracz.
    Core,
    /// Sama wytwornica pary. Goraca woda pochodzi z magicznego zrodla.
    Steam,
    /// Turbina ze skraplaczem. Magia trzyma cisnienie pary i pogode.
    Power,
}

/// Suwak: podpis, zakres, skok, wartosc na poczatku i jak szybko zmiana dochodzi do skutku (czesc zakresu na sekunde).
#[derive(Clone, Copy, Debug)]
pub struct Dial {
    pub name: &'static str,
    pub lo: f64,
    pub hi: f64,
    pub step: f64,
    pub start: f64,
    pub unit: &'static str,
    speed: f64,
}

const fn dial(name: &'static str, [lo, hi, step]: [f64; 3], start: f64, unit: &'static str, speed: f64) -> Dial {
    Dial { name, lo, hi, step, start, unit, speed }
}

/// Numery suwakow, takze dla lekcji.
pub const RODS: usize = 0;
pub const WATER: usize = 1;
pub const VOID: usize = 2;
pub const SIZE: usize = 3;
pub const ENRICH: usize = 4;
pub const FLOW: usize = 0;
pub const WIDE: usize = 1;
pub const HOT: usize = 2;
pub const BOIL: usize = 3;
pub const COLD: usize = 0;
pub const PUMP: usize = 1;
pub const PRESS: usize = 2;

/// Rdzen RBMK jest wiekszy, ma slabsze paliwo i glebiej wsuniete prety.
const RBMK_START: [(usize, f64); 3] = [(RODS, 45.0), (VOID, 45.0), (ENRICH, 2.0)];
const CORE: [Dial; 5] = [
    dial("Pręty wsunięte", [0.0, 100.0, 1.0], 25.0, "%", 0.004),
    dial("Temperatura wody", [20.0, 300.0, 5.0], 285.0, "°C", 0.01),
    dial("Para w wodzie", [0.0, 80.0, 1.0], 42.0, "%", 0.008),
    dial("Wielkość rdzenia", [50.0, 150.0, 5.0], 100.0, "%", 0.01),
    dial("Wzbogacenie paliwa", [2.0, 8.0, 0.1], 4.2, "%", 0.01),
];
const STEAM: [Dial; 4] = [
    dial("Przepływ gorącej wody", [0.0, 150.0, 5.0], 100.0, "%", 0.05),
    dial("Wielkość wytwornicy", [30.0, 180.0, 5.0], 100.0, "%", 0.05),
    dial("Gorąca woda", [240.0, 330.0, 1.0], 320.0, "°C", 0.05),
    dial("Ciśnienie pary", [20.0, 100.0, 1.0], 64.0, "bar", 0.05),
];
const POWER: [Dial; 3] = [
    dial("Woda z chłodni", [5.0, 45.0, 1.0], 28.0, "°C", 0.05),
    dial("Przepływ chłodzenia", [10.0, 100.0, 5.0], 100.0, "%", 0.05),
    dial("Ciśnienie pary", [10.0, 120.0, 1.0], 70.0, "bar", 0.03),
];

impl Rig {
    pub fn dials(self) -> &'static [Dial] {
        match self {
            Rig::Core => &CORE,
            Rig::Steam => &STEAM,
            Rig::Power => &POWER,
        }
    }
}

/// Warsztat w ruchu.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Bench {
    pub rig: Rig,
    /// Nastawione przez gracza i to, co jest teraz: magia tez potrzebuje chwili.
    pub set: Vec<f64>,
    pub now: Vec<f64>,
    base: Spec,
    /// Rozklad pary, od ktorego liczy sie zmiany.
    void: Grid,
    /// Bilans sprzed ostatniego ruchu suwakiem.
    #[serde(skip)]
    pub was: Option<Parts>,
    /// Bilans i stan, przy ktorym go policzono: skladniki w kazdej komorce, ksztalt mocy i wielkosc.
    sums: Parts,
    #[serde(skip)]
    last: Option<(Shares, Grid, f64)>,
    /// Wytwornica: goraca woda wchodzi i wychodzi [C].
    pub legs: [f64; 2],
    ready: bool,
}

/// Prety, cieplo paliwa, woda i para: ile kazde z nich daje reaktywnosci w kazdej komorce.
type Shares = [Grid; 4];

/// Co ile dodaje i zabiera [bez jednostki]. Razem to reaktywnosc.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Parts {
    pub fuel: f64,
    pub leak: f64,
    pub rods: f64,
    pub heat: f64,
    pub water: f64,
    pub void: f64,
}

impl Parts {
    pub fn total(&self) -> f64 {
        self.fuel + self.leak + self.rods + self.heat + self.water + self.void
    }
}

/// Rdzen nigdy nie gasnie do konca: magiczne zrodlo neutronow podtrzymuje iskre, zeby nie czekac godzinami.
const SPARK: f64 = 1.0e-3;
/// Woda w zimnym rdzeniu, od ktorej liczy sie, ile zabiera cieplo [C].
const COOL: f64 = 20.0;

impl Bench {
    pub fn new(rig: Rig, base: Spec) -> Self {
        let mut start: Vec<f64> = rig.dials().iter().map(|d| d.start).collect();
        if rig == Rig::Core && base.void_coef > 0.0 { RBMK_START.iter().for_each(|&(n, v)| start[n] = v) }
        Bench { rig, set: start.clone(), now: start, base, void: vec![], was: None, sums: Parts::default(), last: None, legs: [320.0, 290.0], ready: false }
    }
    pub fn dial(&self, n: usize) -> f64 {
        self.set.get(n).copied().unwrap_or(f64::NAN)
    }
    /// Czy magia nadazyla juz za suwakiem.
    pub fn settled(&self, n: usize) -> bool {
        (self.set[n] - self.now[n]).abs() < 1.0e-6
    }
    /// Czy w rdzeniu nic sie juz samo nie zmieni: magia skonczyla, moc stoi, a paliwo oddaje tyle ciepla, ile robi.
    pub fn still(&self, p: &Plant) -> bool {
        self.rig == Rig::Core && (0..self.set.len()).all(|n| self.settled(n)) && {
            let out = p.core.given.iter().sum::<f64>();
            p.rho.abs() < 3.0e-5 && (out / p.power() - 1.0).abs() < 0.01 || p.rho < 0.0 && p.neutrons <= 1.01 * SPARK
        }
    }
    /// Krok warsztatu zamiast zwyklego kroku elektrowni.
    pub fn step(&mut self, p: &mut Plant) {
        let first = !std::mem::replace(&mut self.ready, true);
        if first && self.rig == Rig::Core { self.void = p.core.void.clone() }
        let mut moved = [first; 5];
        for (n, d) in self.rig.dials().iter().enumerate() {
            let most = (d.hi - d.lo) * d.speed * DT;
            let was = self.now[n];
            self.now[n] += (self.set[n] - was).clamp(-most, most);
            moved[n] |= self.now[n] != was;
        }
        match self.rig {
            Rig::Core => self.core(p, moved),
            Rig::Steam => self.steam(p),
            Rig::Power => self.power(p, moved),
        }
    }

    fn core(&mut self, p: &mut Plant, moved: [bool; 5]) {
        p.time += DT;
        p.auto = false;
        p.rods = self.now[RODS] / 100.0;
        if moved[SIZE] || moved[ENRICH] {
            let r = self.now[SIZE] / 100.0;
            let mut k = self.base.enriched(self.now[ENRICH]);
            for x in [&mut k.rated, &mut k.fuel_ua, &mut k.fuel_c, &mut k.zirc, &mut k.core_flow, &mut k.feed.tons] { *x *= r.powi(3) }
            // W mniejszym rdzeniu neutrony maja blizej do brzegu, wiec wiecej ich ucieka.
            p.core.couple(k.spread.map(|s| s / (r * r)));
            p.core.rich.fill(k.spare());
            p.core.seen = Default::default();
            p.spec = k;
        }
        if moved[VOID] {
            let much = self.now[VOID] / 100.0 / self.base.void0;
            for (v, was) in p.core.void.iter_mut().zip(&self.void) { *v = (was * much).min(0.95) }
            p.void = mean(&p.core.void);
        }
        // Magia: woda ma zawsze zadana temperature, chocby rdzen grzal ile wlezie.
        p.vessel.s.t = self.now[WATER];
        p.neutronics(DT);
        if p.neutrons < SPARK {
            p.groups.iter_mut().for_each(|g| *g *= SPARK / p.neutrons.max(1.0e-12));
            p.neutrons = SPARK;
        }
        p.fuel_heat(DT);
        p.peak = p.peak.max(p.power());
        self.count(p);
    }

    fn steam(&mut self, p: &mut Plant) {
        p.time += DT;
        let k = self.base;
        let l = k.primary.unwrap();
        let (flow, wide, hot, press) = (self.now[FLOW] / 100.0, self.now[WIDE] / 100.0, self.now[HOT], self.now[BOIL]);
        let s = at_p(press);
        p.recirc = flow;
        // Bez pompy zostaje obieg naturalny, tak jak w zwyklej pracy.
        let drive = flow + (1.0 - flow).max(0.0) * k.natural;
        let ua = l.ua * wide * drive.powf(0.8);
        // Woda oddaje cieplo przy swojej sredniej temperaturze, a im wiecej oddaje, tym jest zimniejsza.
        let cp = (at_t(hot).hf - at_t(hot - 30.0).hf) / 30.0;
        let carry = k.core_flow * drive * cp / 1000.0;
        let gap = hot - s.t;
        let q = (ua * gap / (1.0 + ua / (2.0 * carry))).clamp(0.0, carry * gap.max(0.0));
        self.legs = [hot, hot - q / carry];
        p.primary.t = 0.5 * (self.legs[0] + self.legs[1]);
        p.primary.given = q;
        p.vessel = Node::wet(press, k.level * k.area, k.volume);
        p.feed = q * 1000.0 / (s.hg - at_t(p.feed_temp.min(s.t)).hf);
        p.steam = p.feed;
        p.electric = q;
        p.fuel = hot + 20.0;
        p.neutrons = q / k.rated;
    }

    fn power(&mut self, p: &mut Plant, moved: [bool; 5]) {
        p.rules.clear();
        p.cooling_set = self.now[PUMP] / 100.0;
        if moved[PRESS] {
            p.spec.pressure = self.now[PRESS];
            p.vessel = Node::wet(self.now[PRESS], p.vessel.water(), p.vessel.v);
        }
        p.basin = self.now[COLD];
        p.step();
        p.basin = self.now[COLD];
    }

    /// Dolicza do bilansu to, co sie zmienilo od poprzedniego kroku. Ksztalt mocy tez sie zmienia, wiec zwykle srednie
    /// przerzucalyby reaktywnosc miedzy pretami, para i ucieczka. Zmiana wartosci wlasnej to dokladnie <f0,dA f>/<f0,f>,
    /// gdzie f0 i f to ksztalt mocy przed i po, dlatego kazda zmiana trafia do tego, kto ja zrobil.
    fn count(&mut self, p: &Plant) {
        let (k, c) = (p.spec, &p.core);
        let r = self.now[SIZE] / 100.0;
        let now: Shares = [
            c.held.clone(),
            c.fuel.iter().map(|t| -k.doppler * (t - COOL)).collect(),
            vec![k.water_coef * (p.water_t() - COOL); c.flux.len()],
            c.void.iter().map(|v| k.void_coef * v).collect(),
        ];
        let leak = c.lost();
        let Some((was, f0, r0)) = self.last.take() else {
            // Na poczatku kazda rzecz dostaje tyle, ile by ubylo, gdyby jej wcale nie bylo. Dzieki temu wyciagniete prety maja zero.
            let calm = |g: &Grid, spread: [f64; 2]| {
                let mut c = c.clone();
                c.couple(spread);
                let mut v = 0.0;
                for _ in 0..1500 { v = c.sweep(g) }
                v
            };
            let g = p.local();
            let rest = calm(&g, k.spread);
            let without = |n: usize| rest - calm(&g.iter().zip(&now[n]).map(|(a, b)| a - b).collect(), k.spread);
            // Ucieczka maleje z kwadratem wielkosci, wiec mowi o niej porownanie z rdzeniem troche wiekszym.
            let most = 1.2f64.powi(2);
            let leak = (rest - calm(&g, k.spread.map(|s| s / most))) / (1.0 - 1.0 / most);
            self.sums = Parts { rods: without(0), heat: without(1), water: now[2][0], void: without(3), leak, fuel: 0.0 };
            self.sums.fuel = p.rho - self.sums.total();
            self.last = Some((now, c.flux.clone(), r));
            return;
        };
        let all: f64 = f0.iter().zip(&c.flux).map(|(a, b)| a * b).sum();
        let add = |n: usize| (0..f0.len()).map(|i| f0[i] * c.flux[i] * (now[n][i] - was[n][i])).sum::<f64>() / all;
        let s = &mut self.sums;
        s.rods += add(0);
        s.heat += add(1);
        s.water += add(2);
        s.void += add(3);
        // Zwiazanie komorek maleje z kwadratem wielkosci.
        if r != r0 { s.leak += f0.iter().zip(&leak).map(|(a, b)| a * b).sum::<f64>() / all * (1.0 - (r / r0).powi(2)) }
        s.fuel = 0.0;
        s.fuel = p.rho - s.total();
        self.last = Some((now, c.flux.clone(), r));
    }
    /// Co ile dodaje i zabiera. Suma zgadza sie z reaktywnoscia calego rdzenia.
    pub fn parts(&self) -> Parts {
        self.sums
    }

    /// Ile ciepla idzie w prad, a wiecej sie nie da: granica zalezy tylko od obu temperatur.
    pub fn share(&self, p: &Plant) -> [f64; 2] {
        let (hot, cold) = (p.vessel.s.t + 273.15, p.condenser.s.t + 273.15);
        [p.electric / p.power().max(1.0e-6), 1.0 - cold / hot]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Warsztat po ustawieniu suwakow, gdy wszystko juz sie uspokoi.
    fn after(rig: Rig, k: Spec, dials: &[(usize, f64)]) -> (Bench, Plant) {
        let (mut p, mut b) = (Plant::new(k), Bench::new(rig, k));
        b.step(&mut p);
        for &(n, v) in dials { b.set[n] = v }
        for _ in 0..if rig == Rig::Steam { 3000 } else { 30000 } { b.step(&mut p) }
        (b, p)
    }

    #[test]
    fn rdzen_zaczyna_od_pelnej_mocy() {
        for k in [BWR, RBMK] {
            let (b, p) = after(Rig::Core, k, &[]);
            assert!((p.power() / k.rated - 1.0).abs() < 0.02 && p.rho.abs() < 1.0e-5, "{} {} {}", k.name, p.power(), p.rho);
            assert!((b.parts().total() - p.rho).abs() < 1.0e-9);
        }
    }

    /// Zmienia sie tylko to, co ruszyl gracz, i goracosc paliwa, ktora na to odpowiada.
    #[test]
    fn bilans_wskazuje_sprawce() {
        let was = after(Rig::Core, BWR, &[]).0.parts();
        let all = |q: Parts| [q.fuel, q.leak, q.rods, q.water, q.void];
        for (n, v, who) in [(ENRICH, 5.0, 0), (SIZE, 80.0, 1), (RODS, 0.0, 2), (WATER, 100.0, 3), (VOID, 0.0, 4)] {
            let (b, p) = after(Rig::Core, BWR, &[(n, v)]);
            let q = b.parts();
            let moved: Vec<f64> = all(q).iter().zip(all(was)).map(|(a, b)| (a - b).abs() * 1.0e5).collect();
            println!("{} {v}: {:.0} MW, zmiany {moved:.0?}, paliwo {:.0}", CORE[n].name, p.power(), (q.heat - was.heat) * 1.0e5);
            assert!((q.total() - p.rho).abs() < 1.0e-9 && moved[who] > 300.0);
            assert!((0..5).all(|i| i == who || moved[i] < 30.0), "{} {moved:?}", CORE[n].name);
            // Wyciagniete prety i woda bez pary nie zabieraja prawie nic.
            if n == RODS { assert!(q.rods.abs() < 0.2 * was.rods.abs()) }
            if n == VOID { assert!(q.void.abs() < 0.2 * was.void.abs()) }
        }
    }

    /// Para gasi BWR, a RBMK rozpedza. Nic w warsztacie sie nie topi, choc moze byc zbyt gorace.
    #[test]
    fn para_dziala_odwrotnie_w_rbmk() {
        let part = |k: Spec, v: f64| { let (_, p) = after(Rig::Core, k, &[(VOID, v)]); p.power() / k.rated };
        assert!(part(BWR, 60.0) < 0.5 && part(BWR, 30.0) > 1.5);
        assert!(part(RBMK, 65.0) > 1.3 && part(RBMK, 30.0) < 0.8);
        let (_, p) = after(Rig::Core, BWR, &[(VOID, 0.0), (RODS, 0.0), (WATER, 20.0)]);
        assert!(most(&p.core.fuel) > 2800.0 && p.melted() == 0.0 && !p.ruptured && p.events.is_empty(), "{:?}", p.events);
    }

    /// Maly rdzen gasnie, ale nie do zera, i da sie go rozpalic.
    #[test]
    fn maly_rdzen_gasnie() {
        let (_, p) = after(Rig::Core, BWR, &[(SIZE, 60.0)]);
        assert!(p.power() < 0.1 * p.spec.rated && p.neutrons >= 0.99 * SPARK);
        let (_, p) = after(Rig::Core, BWR, &[(SIZE, 60.0), (RODS, 0.0), (VOID, 20.0)]);
        assert!(p.power() > p.spec.rated);
    }

    /// Przy tych samych temperaturach co w pracujacym PWR warsztat daje tyle samo ciepla.
    #[test]
    fn wytwornica_liczy_jak_pwr() {
        let mut real = Plant::new(PWR);
        real.run(600.0);
        let (c, k) = (&real.primary, PWR);
        let half = c.given * 1000.0 / (k.core_flow * 5.7) / 2.0;
        let (b, p) = after(Rig::Steam, PWR, &[(HOT, c.t + half), (BOIL, real.vessel.s.p)]);
        println!("gra {:.0} MW, warsztat {:.0} MW, {:?}", c.given, p.primary.given, b.legs);
        assert!((p.primary.given / c.given - 1.0).abs() < 0.05);
    }

    /// To, co mowia lekcje o wytwornicy.
    #[test]
    fn wytwornica_z_lekcji() {
        let heat = |d: &[(usize, f64)]| { let (b, p) = after(Rig::Steam, PWR, d); (p.primary.given, b.legs[1]) };
        let (full, out) = heat(&[]);
        let (slow, cool) = heat(&[(FLOW, 30.0)]);
        assert!(slow < 0.75 * full && cool < out - 3.0, "{slow} {full} {cool} {out}");
        let (wide, _) = heat(&[(WIDE, 180.0)]);
        assert!((1.15..1.5).contains(&(wide / full)), "{}", wide / full);
        assert!(heat(&[(WIDE, 180.0), (HOT, 280.0)]).0 < 0.02 * full);
        assert!(heat(&[(WIDE, 180.0), (HOT, 280.0), (BOIL, 30.0)]).0 > full);
        assert!(heat(&[(WIDE, 60.0), (BOIL, 50.0)]).0 < 2800.0);
    }

    #[test]
    fn sprawnosc_z_lekcji() {
        let share = |d: &[(usize, f64)]| { let (b, p) = after(Rig::Power, MAGIC, d); assert!(p.events.is_empty(), "{:?}", p.events); b.share(&p) };
        let [plain, limit] = share(&[]);
        assert!((0.33..0.37).contains(&plain) && limit > plain);
        let (winter, summer, weak, thin) = (share(&[(COLD, 5.0)])[0], share(&[(COLD, 40.0)])[0], share(&[(PUMP, 50.0)])[0], share(&[(PRESS, 20.0)])[0]);
        println!("zwykle {plain:.3}, zima {winter:.3}, lato {summer:.3}, slaba pompa {weak:.3}, slaba para {thin:.3}");
        assert!(winter > plain + 0.015 && summer < plain - 0.01 && weak < plain - 0.01 && thin < plain - 0.03);
        // Rekordu nie da sam mroz ani samo cisnienie.
        assert!(winter < 0.39 && share(&[(PRESS, 120.0)])[0] < 0.39 && share(&[(COLD, 5.0), (PRESS, 110.0)])[0] > 0.39);
    }
}
