//! Reaktor z kulami, wzorowany na chinskim HTR-PM: grafitowe kule z paliwem, hel zamiast wody.
//! Hel plynie z gory na dol i oddaje cieplo w wytwornicy pary. Gdy stanie, cieplo przechodzi przez kule,
//! grafit i stal do scian szybu, bez pomp i bez pradu.

use super::*;

/// Wymiary zloza kul wzgledem HTR-PM: szerokosc i wysokosc.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Gas {
    pub wide: f64,
    pub tall: f64,
}

/// Zloze HTR-PM: promien i wysokosc [m].
const BED: [f64; 2] = [1.5, 11.0];
/// Cieplo wlasciwe helu [kJ/kg/K].
const CP_HE: f64 = 5.193;
/// Hel przed rdzeniem i za nim przy pelnej mocy [C].
pub(super) const COLD: f64 = 250.0;
pub(super) const HOT: f64 = 750.0;
/// Srednica kuli [m] i jaka czesc zloza to szczeliny miedzy kulami.
const BALL: f64 = 0.06;
const GAPS: f64 = 0.39;
/// Opor wytwornicy i rur przy pelnym przeplywie [Pa]. Przyjety tak, zeby ze zlozem wychodzily 2 bary.
const PIPES: f64 = 1.15e5;
/// Sprawnosc dmuchawy razem z silnikiem. Przyjeta.
const FAN: f64 = 0.8;
/// Hel w obiegu [kg] przy mocy HTR-PM. Przyjete.
const HELIUM: f64 = 3500.0;
/// Pojemnosc grafitu wokol kul i stalowego zbiornika [MJ/K]. Oszacowane z ich mas.
const BRICK: f64 = 200.0;
const SHELL: f64 = 300.0;
/// Sciany szybu chlodzi woda, ktora krazy sama [C].
const SHAFT: f64 = 50.0;
/// Powyzej tej temperatury otoczki ziaren paliwa zaczynaja przepuszczac [C].
pub const LIMIT: f64 = 1620.0;
/// Tyle godzin pracy oglada prognoza i takim krokiem [s]: ksenon zmienia sie godzinami.
const HOURS: usize = 12;
const PACE: usize = 600;
/// Automat zostawia taka czesc mocy, bo ostatnich 0,4% juz nie goni.
const SLACK: f64 = 0.996;
/// Przy takiej temperaturze kul [C] fabryczna regula automatu wylacza reaktor.
pub const HOTTEST: f64 = 1200.0;
/// Para za wytwornica jest przegrzana o tyle [kJ/kg] ponad nasycona.
const SUPER: f64 = 828.0;

/// O ile stopni ponad nasycona jest para, ktora ma o tyle wiecej ciepla [kJ/kg -> C]. Z tablic pary przy 132 barach.
const OVER: [[f64; 2]; 7] = [[0.0, 0.0], [129.0, 18.0], [364.0, 68.0], [531.0, 118.0], [677.0, 168.0], [811.0, 218.0], [941.0, 268.0]];

/// Stan grafitu i stali wokol zloza.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Bed {
    /// Temperatura grafitu na kazdym pietrze i zbiornika [C].
    pub brick: Vec<f64>,
    pub shell: f64,
    /// Ile helu zostalo, 0..1.
    pub fill: f64,
    /// Hel za rdzeniem i za wytwornica [C].
    pub hot: f64,
    pub cold: f64,
    /// Cieplo, ktore przechodzi przez sciane do szybu [MW].
    pub lost: f64,
    /// Najwieksza temperatura kul od poczatku [C].
    pub top: f64,
    /// Czy reakcja sama zgasla bez pretow i czy hel juz uciekl.
    quiet: bool,
    empty: bool,
    /// Reaktor wraca po postoju dmuchawy. Stygnace kule same dodaja reaktywnosci, wiec automat podnosi moc powoli.
    #[serde(default)]
    pub(super) back: bool,
}

/// Promieniowanie miedzy dwiema powierzchniami [MW] na m2 i jednostke czerni.
fn shine(a: f64, b: f64) -> f64 {
    5.67e-14 * ((a + 273.15).powi(4) - (b + 273.15).powi(4))
}

impl Bed {
    pub fn quiet(&self) -> bool {
        self.quiet
    }
}

impl Spec {
    /// O ile para jest przegrzana [kJ/kg], gdy zloze pracuje pelna moca, dmuchawa pcha `part` przeplywu, a para ma `vt` stopni.
    pub(super) fn dried(&self, part: f64, vt: f64, feed_temp: f64, flow: f64) -> f64 {
        let Some(l) = self.primary.filter(|_| self.gas.is_some()) else { return 0.0 };
        SUPER * ((self.legs(&l, part, vt, feed_temp, flow)[1] - vt) / (HOT - 331.0)).clamp(0.0, 1.0)
    }
    /// Hel za wytwornica i za rdzeniem [C], gdy wytwornica zabiera dokladnie tyle ciepla, ile robi rdzen.
    fn legs(&self, l: &Circuit, part: f64, vt: f64, feed_temp: f64, flow: f64) -> [f64; 2] {
        let (part, stream) = (part.max(0.01), self.core_flow * CP_HE);
        let rise = self.rated * 1000.0 / (stream * part);
        let sink = vt - (vt - feed_temp).max(0.0) * (flow / part).min(1.0);
        let hot = sink + rise / (1.0 - (-l.ua * 1000.0 / stream * part.powf(-0.4)).exp());
        [hot - rise, hot]
    }
    /// Ile pradu bierze dmuchawa [MW], gdy pcha `w` kg/s helu o cisnieniu `p` [bar], a przed zlozem i za nim ma on `cold` i `hot` stopni.
    /// Opor kul wedlug niemieckiej normy KTA 3102.3: rosnie prosto z wysokoscia i prawie z kwadratem przeplywu.
    pub fn blower(&self, w: f64, p: f64, cold: f64, hot: f64) -> f64 {
        let Some(g) = self.gas else { return 0.0 };
        let dense = |t: f64| p * 1.0e5 / (2077.0 * (t + 273.15));
        let mid = 0.5 * (cold + hot);
        let rush = w / (std::f64::consts::PI * (BED[0] * g.wide).powi(2));
        let re = rush * BALL / (3.674e-7 * (mid + 273.15).powf(0.7)) / (1.0 - GAPS);
        let bed = (320.0 / re + 6.0 / re.powf(0.1)) * (1.0 - GAPS) / GAPS.powi(3) * BED[1] * g.tall / BALL * rush * rush / (2.0 * dense(mid));
        // Rury i wytwornica sa dobrane do przeplywu, a rzadszy hel plynie w nich szybciej.
        let pipes = PIPES * (w / self.core_flow).powi(2) * 70.0 / p;
        w * (bed + pipes) / (dense(cold) * FAN) / 1.0e6
    }
}

impl Plant {
    /// Jaka czesc pelnej mocy utrzyma zloze po wielu godzinach, gdy reszte elektrowni opisuja `k` i `fit`. Zero: automat wylaczy reaktor.
    /// Przy slabym chlodzeniu ksenon powoli spycha moc z chlodnej gory na dol, gdzie hel jest juz goracy. Kule grzeja sie wtedy bardziej,
    /// wiec rosnie cisnienie helu, a prety wychodza, az nie maja juz dokad. Te same wzory co w pracy, tylko duzymi krokami.
    pub(crate) fn lasting(&self, k: &Spec, fit: Fit) -> f64 {
        let Some(l) = k.primary.filter(|_| k.gas.is_some()) else { return 1.0 };
        let mut p = self.clone();
        (p.spec, p.recirc) = (*k, fit.recirc.max(0.01));
        let (mut n, mut seen) = (1.0f64, 0.0f64);
        for step in 0..HOURS * 3600 / PACE {
            // Chlodzenie zalezy tylko od mocy, a ta zmienia sie tu powoli.
            if (n - seen).abs() > 0.005 {
                let k = Spec { rated: SLACK * n * k.rated, ..*k };
                let b = k.balance(fit);
                let Some(on) = b.p else { return 0.0 };
                [p.bed.cold, p.bed.hot] = k.legs(&l, p.recirc, at_p(on).t, b.feed_temp, b.flow);
                seen = n;
            }
            if step > 0 { p.poison(n, PACE as f64) }
            for _ in 0..3 {
                let warm = p.rest(&p.core.flux, SLACK * n * k.rated);
                p.core.fuel.iter_mut().zip(warm).for_each(|(t, w)| *t += 0.5 * (w - *t));
                p.align();
                let g = p.local();
                let mut rho = 0.0;
                for _ in 0..8 { rho = p.core.sweep(&g) }
                rho += p.critical + p.common();
                // Prety trzymaja moc, a gdy sa juz calkiem wyciagniete, spada ona sama.
                p.rods = (p.rods + 0.5 * rho / p.core.slope(p.rods, k.worth, k.banks, k.below).max(0.2 * k.worth)).clamp(0.0, 1.0);
                n = if p.rods <= 0.0 { n + 5.0 * rho } else { n + 0.01 }.clamp(0.1, 1.0);
            }
            p.fuel = mean(&p.core.fuel);
            p.bed.shell += (p.bed.cold - 10.0 - p.bed.shell) * (PACE as f64 / 1500.0).min(1.0);
            if p.squeeze() > l.high || most(&p.core.fuel) > HOTTEST { return 0.0 }
        }
        n
    }
}
/// Srednia temperatura helu [K]: wiekszosc gazu jest w chlodnych czesciach obiegu.
fn mix(core: f64, cold: f64, shell: f64) -> f64 {
    273.15 + 0.15 * core + 0.5 * cold + 0.35 * shell
}

impl Plant {
    /// Przeplyw helu [kg/s]. Bez dmuchawy klapa zamyka obieg.
    fn blow_rate(&self) -> f64 {
        (self.flow() * self.bed.fill.min(1.2)).max(0.0002 * self.spec.core_flow)
    }
    /// Ile pradu bierze teraz dmuchawa helu [MW].
    pub fn blowing(&self) -> f64 {
        if self.spec.gas.is_none() { return 0.0 }
        self.spec.blower(self.blow_rate(), self.primary.p, self.bed.cold, self.bed.hot)
    }
    /// Ile ciepla kula oddaje helowi: jaka czesc roznicy temperatur znika na jednym pietrze.
    fn grip(&self, w: f64) -> f64 {
        let k = self.spec;
        let ntu = k.fuel_ua * (w / k.core_flow).powf(0.6) * 1000.0 / (w * CP_HE * self.core.nz as f64);
        1.0 - (-ntu).exp()
    }
    /// Temperatury kul po dlugiej pracy z moca `heat` [MW] rozlozona jak `f`.
    pub(super) fn rest(&self, f: &[f64], heat: f64) -> Grid {
        let nz = self.core.nz;
        let w = self.blow_rate();
        let (e, per) = (self.grip(w), 1000.0 / (w / self.core.nx as f64 * CP_HE));
        let mut out = vec![0.0; f.len()];
        for x in 0..self.core.nx {
            let mut t = self.bed.cold;
            for z in (0..nz).rev() {
                let i = x * nz + z;
                let up = f[i] * heat / f.len() as f64 * per;
                out[i] = t + up / e;
                t += up;
            }
        }
        out
    }
    pub(super) fn lay(&mut self) {
        self.bed = Bed { brick: vec![320.0; self.core.nz], shell: 240.0, fill: 1.0, hot: HOT, cold: COLD, ..Default::default() };
        self.primary = Primary { p: self.spec.primary.map_or(70.0, |l| l.pressure), t: 0.5 * (HOT + COLD), level: 1.0, water: 1.0, ..Default::default() };
    }
    /// Zimny reaktor: wszystko ma te sama temperature.
    pub(super) fn chill(&mut self, t: f64) {
        let b = &mut self.bed;
        b.brick.fill(t);
        (b.shell, b.hot, b.cold, b.fill, b.top, b.quiet, b.empty) = (t, t, t, 1.0, t, false, false);
        self.primary = Primary { t, level: 1.0, water: 1.0, ..Default::default() };
        self.primary.p = self.squeeze();
    }
    /// Masa helu w obiegu [kg].
    pub(crate) fn helium(&self) -> f64 {
        HELIUM * self.spec.rated / 250.0 * self.bed.fill
    }
    /// Cisnienie helu.
    fn squeeze(&self) -> f64 {
        let b = &self.bed;
        let l = self.spec.primary.unwrap();
        (l.pressure * b.fill * mix(self.fuel, b.cold, b.shell) / mix(560.0, COLD, 240.0)).max(1.013)
    }
    /// O ile para jest cieplejsza od nasyconej [kJ/kg].
    pub(super) fn superheat(&self) -> f64 {
        if self.spec.gas.is_none() { return 0.0 }
        SUPER * ((self.bed.hot - self.vessel.s.t) / (HOT - 331.0)).clamp(0.0, 1.0)
    }

    /// Temperatura pary w rurze do turbiny [C]. Tylko przy helu jest wyzsza niz temperatura wrzenia.
    pub fn steam_t(&self) -> f64 {
        let h = self.superheat();
        let n = OVER.iter().rposition(|a| a[0] <= h).unwrap_or(0).min(OVER.len() - 2);
        let (a, b) = (OVER[n], OVER[n + 1]);
        self.vessel.s.t + a[1] + (h - a[0]) / (b[0] - a[0]) * (b[1] - a[1])
    }

    /// Kule: grzeja sie rozszczepieniami i cieplem powylaczeniowym, a chlodzi je hel. Zwraca cieplo oddane helowi [MW].
    pub(super) fn pebbles(&mut self, dt: f64) -> f64 {
        let k = self.spec;
        let (nx, nz) = (self.core.nx, self.core.nz);
        let n = 1.0 / (nx * nz) as f64;
        let decay = self.decay.iter().sum::<f64>();
        let fresh = self.neutrons * (1.0 - k.after().iter().map(|d| d[0]).sum::<f64>());
        let w = self.blow_rate();
        let (e, per) = (self.grip(w), w / nx as f64 * CP_HE / 1000.0);
        let (a, b, cap) = (k.rated * n * fresh, k.rated * n * decay, dt / (k.fuel_c * n));
        let (mut out, mut heat) = (0.0, 0.0);
        let c = &mut self.core;
        for x in 0..nx {
            let mut t = self.bed.cold;
            for z in (0..nz).rev() {
                let i = x * nz + z;
                let up = e * (c.fuel[i] - t);
                t += up;
                c.given[i] = up * per;
                heat += c.given[i];
                c.fuel[i] += (a * c.flux[i] + b * c.past[i] - c.given[i]) * cap;
            }
            out += t / nx as f64;
        }
        if self.ticks % 10 == 0 { self.soak(w / k.core_flow, 10.0 * dt) }
        self.fuel = mean(&self.core.fuel);
        self.dry = most(&self.core.fuel);
        let still = dt / 1800.0;
        let go = (dt / 5.0 * (w / k.core_flow)).min(1.0);
        self.bed.hot += (out - self.bed.hot) * go + (self.vessel.s.t - self.bed.hot) * still * (1.0 - w / k.core_flow).max(0.0);
        self.bed.top = self.bed.top.max(self.dry);
        heat
    }

    /// Dlugie stygniecie: reaktor zgasl, a hel stoi albo uciekl, wiec wystarczy krok sekundy zamiast setnej. Mowi, czy bylo mozna.
    pub fn coast(&mut self, secs: f64) -> bool {
        // Uciekajacy hel i zawor bezpieczenstwa sa na to za szybkie.
        let calm = self.bed.empty || self.hole.is_none() && self.relief < 1.0e-3 && self.spec.primary.is_some_and(|l| self.primary.p < 0.98 * l.opens);
        if self.spec.gas.is_none() || !calm || self.scram.is_none() || self.neutrons > 1.0e-6 || self.recirc > 1.0e-3 { return false }
        for _ in 0..secs.ceil() as usize {
            self.time += 1.0;
            self.ticks += 1;
            for (d, c) in self.decay.iter_mut().zip(self.spec.after()) { *d *= (-c[1]).exp() }
            self.pebbles(1.0);
            // Para z wytwornicy ma dokad uciec, wiec jej stan zostaje.
            let u = self.vessel.u;
            self.helium_loop(1.0);
            self.vessel.u = u;
        }
        true
    }
    /// Cieplo przechodzi z kuli na kule, do grafitu, przez stal i do szybu.
    fn soak(&mut self, flow: f64, dt: f64) {
        let k = self.spec;
        let g = k.gas.unwrap();
        let (nx, nz) = (self.core.nx, self.core.nz);
        let (r, dz) = (BED[0] * g.wide, BED[1] * g.tall / nz as f64);
        // Kolumna to polowa pierscienia; wszystkie maja te sama objetosc.
        let mid = 0.5 * (nx as f64 - 1.0);
        let ring = |x: f64| r * ((2.0 * (x - mid).abs() / nx as f64).min(1.0)).sqrt();
        // Im gorecej, tym wiecej ciepla niesie swiatlo miedzy kulami. Gesty hel miesza sie sam i pomaga.
        let calm = self.bed.fill.min(1.0).powi(2) * (1.0 - flow).clamp(0.0, 1.0);
        let lead = |t: f64| 5.5 + 17.0 * ((t + 273.15) / 1273.0).powi(3) + 30.0 * calm;
        let c = &mut self.core;
        let old = c.fuel.clone();
        let cap = k.fuel_c / (nx * nz) as f64;
        let mut brick = vec![0.0; nz];
        for x in 0..nx {
            for z in 0..nz {
                let i = x * nz + z;
                if x + 1 < nx {
                    let j = i + nz;
                    let at = ring(x as f64 + 0.5).max(0.3 * r);
                    let gap = (ring(x as f64 + 1.0) - ring(x as f64)).abs().max(0.2 * r);
                    let q = lead(0.5 * (old[i] + old[j])) * std::f64::consts::PI * at * dz / gap * 1.0e-6 * (old[i] - old[j]) * dt;
                    c.fuel[i] -= q / cap;
                    c.fuel[j] += q / cap;
                }
                if z + 1 < nz {
                    let q = (lead(0.5 * (old[i] + old[i + 1])) + 400.0 * calm) * std::f64::consts::PI * r * r / nx as f64 / dz * 1.0e-6 * (old[i] - old[i + 1]) * dt;
                    c.fuel[i] -= q / cap;
                    c.fuel[i + 1] += q / cap;
                }
                if x == 0 || x + 1 == nx {
                    // Ostatnia kula, szczelina i polowa grafitu.
                    let h = 1.0 / ((r - ring(x as f64)).max(0.05) / lead(old[i]) + 0.018);
                    let q = h * std::f64::consts::PI * r * dz * 1.0e-6 * (old[i] - self.bed.brick[z]) * dt;
                    c.fuel[i] -= q / cap;
                    brick[z] += q;
                }
            }
        }
        // Zimny hel wraca kanalami w graficie, wiec w czasie pracy grafit jest chlodny.
        let own = BRICK * g.wide * g.tall / nz as f64;
        let wall = 2.0 * std::f64::consts::PI * 2.5 * g.wide * dz;
        let mut into = 0.0;
        for (b, q) in self.bed.brick.iter_mut().zip(&brick) {
            let out = 0.20 * wall * shine(*b, self.bed.shell) * dt;
            *b += (q - out) / own + (self.bed.cold + 40.0 - *b) * (flow * dt / 400.0).min(1.0);
            into += out;
        }
        let skin = 2.0 * std::f64::consts::PI * 2.85 * g.wide * 20.0 * g.tall;
        self.bed.lost = 0.75 * skin * shine(self.bed.shell, SHAFT);
        self.bed.shell += (into - self.bed.lost * dt) / (SHELL * g.wide * g.tall) + (self.bed.cold - 10.0 - self.bed.shell) * (flow * dt / 1500.0).min(1.0);
        // Ponad granica otoczki pekaja powoli, a nie naraz.
        let (mut new, before) = (false, c.scorched.contains(&true));
        for i in 0..c.fuel.len() {
            if c.fuel[i] > LIMIT && !c.scorched[i] { (c.scorched[i], new) = (true, true) }
        }
        if new && !before { self.log("Kule gorętsze niż 1620 °C: otoczki paliwa zaczynają przepuszczać") }
        if self.scram.is_none() && !self.starting {
            if !self.bed.quiet && flow < 0.05 && self.neutrons < 0.01 {
                self.bed.quiet = true;
                self.log("Reakcja gaśnie sama: rozgrzane kule ją hamują");
            } else if self.bed.quiet && self.neutrons > 0.01 {
                self.bed.quiet = false;
                // Przy pracujacej dmuchawie wraca skokiem.
                self.log(if flow < 0.05 { "Kule ostygły i reakcja sama wraca, ale słaba" } else { "Kule ostygły i reakcja wraca" });
            }
        }
    }

    /// Obieg helu: wytwornica pary, cisnienie i wyciek. Zwraca hel, ktory wpadl do obudowy [kg/s].
    pub(super) fn helium_loop(&mut self, dt: f64) -> f64 {
        let k = self.spec;
        let l = k.primary.unwrap();
        let w = self.blow_rate();
        let part = w / k.core_flow;
        let vt = self.vessel.s.t;
        // Zimna woda zasilajaca pozwala ochlodzic hel ponizej temperatury wrzenia.
        let fed = (self.feed / (k.steam * part).max(1.0e-6)).clamp(0.0, 1.0);
        let sink = vt - (vt - self.feed_temp).max(0.0) * fed;
        let wet = (self.level() / (0.5 * k.level)).clamp(0.0, 1.0);
        let ntu = l.ua * 1000.0 / (k.core_flow * CP_HE) * part.powf(-0.4) * wet;
        let cold = sink + (self.bed.hot - sink) * (-ntu).exp();
        let q = w * CP_HE * (self.bed.hot - cold) / 1000.0;
        self.vessel.u += q * 1000.0 * dt;
        self.bed.cold += (cold - self.bed.cold) * (dt / 5.0 * part + dt / 1800.0).min(1.0);

        let push = (self.primary.p - self.containment).max(0.0) / self.primary.p.max(1.0);
        let hole = match self.hole { Some(Break::Loop(a)) => a * l.scale, _ => 0.0 } * 70.0 * self.primary.p * push;
        let safety = (l.hole * self.relief * l.scale + 0.002 * ((self.primary.p - 95.0) / 3.0).clamp(0.0, 1.0)) * 70.0 * self.primary.p * push;
        self.bed.fill = (self.bed.fill - (hole + safety) * dt / (HELIUM * k.rated / 250.0)).max(0.0);
        if self.primary.p < 1.2 && !self.bed.empty {
            self.bed.empty = true;
            self.log("Hel uciekł, w reaktorze zostało zwykłe ciśnienie");
        }
        self.leak += hole;
        let p = self.squeeze();
        let c = &mut self.primary;
        c.lost += (hole + safety) * dt;
        (c.p, c.given, c.water) = (p, q, self.bed.fill);
        c.t = 0.5 * (self.bed.hot + self.bed.cold);
        hole + safety
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Prawdziwy HTR-PM ma 567 C. Po odcieciu ciepla para stygnie do temperatury wrzenia.
    #[test]
    fn para_z_kul_jest_przegrzana() {
        let mut p = crate::plan::Plan::preset(crate::plan::Fuel::Pebble).check().plant().unwrap();
        p.run(600.0);
        assert!((545.0..575.0).contains(&p.steam_t()) && (325.0..340.0).contains(&p.vessel.s.t), "{} {}", p.steam_t(), p.vessel.s.t);
        p.bed.hot = p.vessel.s.t;
        assert_eq!(p.steam_t(), p.vessel.s.t);
        assert_eq!(Plant::new(BWR).steam_t(), Plant::new(BWR).vessel.s.t);
    }

    #[test]
    fn pelna_moc() {
        let mut p = Plant::new(PEBBLE);
        p.run(3600.0);
        println!("{:.1} MW, prad {:.1}, hel {:.0}-{:.0} C, {:.1} bar, kule {:.0}/{:.0}, sciana {:.2} MW", p.power(), p.electric, p.bed.cold, p.bed.hot, p.primary.p, p.fuel, p.dry, p.bed.lost);
        assert!(p.events.is_empty() && !p.dose.any(), "{:?}", p.events);
        assert!((p.power() - 250.0).abs() < 3.0 && (90.0..110.0).contains(&p.electric));
        assert!((p.bed.hot - 750.0).abs() < 10.0 && (p.bed.cold - 250.0).abs() < 10.0 && (p.primary.p - 70.0).abs() < 3.0);
    }

    /// Bez pradu i bez automatu. Zwraca elektrownie i godzine, w ktorej kule byly najgoretsze.
    fn alone(leak: bool, scram: bool, hours: usize) -> (Plant, f64) {
        let mut p = Plant::new(PEBBLE);
        p.run(60.0);
        p.auto = false;
        p.backup.units.clear();
        if scram { p.trip(Trip::Manual) }
        if leak { p.hole = Some(Break::Loop(5.0e-4)) }
        p.blackout();
        let mut at = 0.0;
        for _ in 0..hours * 4 {
            let was = p.bed.top;
            p.run(900.0);
            if p.bed.top > was { at = p.time / 3600.0 }
        }
        println!("hel uciekl {leak}, prety {scram}: szczyt {:.0} C po {at:.1} h, teraz {:.0} C, {:?}", p.bed.top, p.dry, p.events);
        (p, at)
    }

    /// Obliczenia dla HTR-PM: 1195 C po 15 h z helem pod cisnieniem.
    #[test]
    fn stygnie_z_helem() {
        let (p, at) = alone(false, true, 24);
        assert!((1130.0..1260.0).contains(&p.bed.top) && (11.0..20.0).contains(&at) && p.dry < p.bed.top - 5.0);
    }
    /// Bez helu 1449 C po 26 h albo srednio 1493 C po 20-30 h, zawsze ponizej 1620 C.
    #[test]
    fn stygnie_bez_helu() {
        let (p, at) = alone(true, true, 30);
        assert!((1420.0..1560.0).contains(&p.bed.top) && (17.0..28.0).contains(&at) && p.dry < p.bed.top - 5.0);
        assert!(!p.core.scorched.contains(&true) && p.dose.outside < 1.0, "{:?}", p.dose);
    }
    /// Nikt nie wsuwa pretow: rozgrzane kule same gasza reakcje.
    #[test]
    fn stygnie_bez_pretow() {
        let (p, _) = alone(false, false, 20);
        let quiet = p.events.iter().find(|e| e.1.starts_with("Reakcja gaśnie")).expect("zgasla").0;
        assert!(quiet < 900.0 && p.scram.is_none() && p.bed.top < 1300.0 && p.neutrons < 1.0e-3);
    }
    /// Cztery razy mocniejszy ma za malo sciany na swoje cieplo, wiec bez helu otoczki pekaja.
    #[test]
    fn za_duzy_sie_przegrzewa() {
        let s: f64 = 1.6;
        let mut k = PEBBLE;
        for x in [&mut k.rated, &mut k.fuel_ua, &mut k.fuel_c, &mut k.core_flow, &mut k.feed.tons, &mut k.steam, &mut k.volume, &mut k.area, &mut k.coolant, &mut k.film, &mut k.basin] { *x *= s.powi(3) }
        k.spread = k.spread.map(|x| x / s / s);
        k.gas = Some(Gas { wide: s, tall: s });
        k.primary.as_mut().unwrap().ua *= s.powi(3);
        let mut p = Plant::new(k);
        p.run(60.0);
        p.trip(Trip::Manual);
        p.hole = Some(Break::Loop(5.0e-4));
        p.blackout();
        p.run(18.0 * 3600.0);
        println!("{:.0} C, {:?}", p.bed.top, p.dose);
        assert!(p.bed.top > 1650.0 && p.dose.alarm[1] && p.melted() == 0.0);
    }
    /// Dlugi krok daje to samo, co zwykly.
    #[test]
    fn dlugie_stygniecie_liczy_sie_szybko() {
        for hole in [None, Some(Break::Loop(5.0e-4))] {
            let mut p = Plant::new(PEBBLE);
            p.run(60.0);
            p.hole = hole;
            p.blackout();
            while !p.coast(1.0) { p.run(60.0) }
            let (mut q, from) = (p.clone(), p.time);
            p.run(2.0 * 3600.0);
            assert!(q.coast(2.0 * 3600.0));
            println!("{hole:?} od {from:.0} s: {:.1} i {:.1} C, sciana {:.1} i {:.1}, {:.2} i {:.2} bar", p.dry, q.dry, p.bed.shell, q.bed.shell, p.primary.p, q.primary.p);
            assert!((p.dry - q.dry).abs() < 3.0 && (p.bed.shell - q.bed.shell).abs() < 2.0 && (p.primary.p - q.primary.p).abs() < 0.5 && (p.time - q.time).abs() < 0.1);
        }
    }
    #[test]
    fn wyrwany_pret_nie_szkodzi() {
        let mut p = Plant::new(PEBBLE);
        p.run(30.0);
        p.auto = false;
        p.eject(0.004);
        p.run(900.0);
        println!("szczyt {:.0} MW, teraz {:.0} MW, kule {:.0} C", p.peak, p.power(), p.bed.top);
        assert!(p.peak > 1.5 * 250.0 && p.power() < 0.8 * p.peak && p.bed.top < LIMIT);
    }
    /// Staje dmuchawa, a automat nie probuje na sile trzymac mocy.
    #[test]
    fn automat_bez_dmuchawy() {
        let mut p = Plant::new(PEBBLE);
        p.run(30.0);
        p.recirc_on = false;
        p.run(3600.0);
        println!("prety {:.2}, {:.1} MW, kule {:.0} C, {:?}", p.rods, p.power(), p.dry, p.events);
        assert!(p.power() < 6.0 && p.rods > 0.25 && p.dry < 1200.0);
    }
    #[test]
    fn rozruch() {
        let mut p = Plant::new(PEBBLE);
        p.cool_down();
        assert!(p.rho < -0.05);
        let mut top = 0.0f64;
        for _ in 0..8 * 3600 {
            if p.vessel.s.p < 0.9 * p.spec.pressure { top = top.max(p.warming) }
            if p.vessel.s.p > 0.97 * p.spec.pressure && !p.turbine_on && !p.grid { p.roll() }
            if p.in_step() { p.sync() }
            p.run(1.0);
        }
        println!("{:.1} MW, prad {:.1}, kule {:.0}, grzanie {top:.0} C/h, {:?}", p.power(), p.electric, p.bed.top, p.events);
        assert!(top < 75.0 && p.grid && p.scram.is_none() && p.power() > 240.0 && p.electric > 88.0);
    }
    #[test]
    fn zapas_paliwa() {
        let mut p = Plant::new(PEBBLE);
        p.run(60.0);
        let days = PEBBLE.days();
        let mut n = 0;
        while p.month() { n += 1 }
        println!("{days:.0} dni, starczylo na {n} miesiecy");
        assert!((60.0..130.0).contains(&days) && (2..=4).contains(&n));
        let rich = Plant::new(PEBBLE.enriched(12.0));
        assert!(!rich.weak && rich.rods > p.spec.rods);
    }
}
