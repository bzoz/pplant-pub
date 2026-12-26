//! Zasilanie i woda na czarna godzine: generatory awaryjne, akumulatory, zbiornik pod azotem i filtr upustu.
//! Sily i pojemnosci sa przyjete, tylko co do rzedu wielkosci.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Diesel,
    Battery,
    Tank,
    Filter,
}

/// Jedno urzadzenie z rysunku.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Unit {
    pub id: u32,
    pub kind: Source,
    /// Wielkosc wzgledem wzorcowej.
    pub size: f64,
    /// Stoi tak wysoko, ze fala go nie dosiegnie.
    pub high: bool,
    pub wet: bool,
    /// Ile zostalo pradu albo wody, 0..1.
    pub left: f64,
}

impl Unit {
    pub fn new(id: u32, kind: Source, size: f64, high: bool) -> Unit {
        Unit { id, kind, size, high, wet: false, left: 1.0 }
    }
    fn ready(&self) -> bool {
        !self.wet && self.left > 0.0
    }
}

#[derive(Clone, Debug)]
pub struct Backup {
    pub units: Vec<Unit>,
    /// Wlaczniki, osobno dla kazdego rodzaju.
    pub on: [bool; 4],
    /// Drugi, niezalezny wtrysk: czy jest i czy jest wlaczony.
    pub spare: bool,
    pub spare_ok: bool,
    /// Zepsute pompy, ktorych nie da sie wlaczyc: glowny wtrysk i zasilajace.
    pub dead: [bool; 2],
    /// Fala juz przeszla.
    pub flooded: bool,
    /// Ile sekund nie ma sieci.
    pub cut: f64,
    /// Woda ze zbiornika pod azotem i do wytwornicy PWR [kg/s].
    pub gush: f64,
    pub aux: f64,
    /// Zawory same spuszczaja cisnienie, zeby zbiornik mogl oddac wode.
    pub drop: bool,
}

impl Default for Backup {
    /// Jeden generator w piwnicy, jak w gotowym projekcie.
    fn default() -> Self {
        Backup { units: vec![Unit::new(0, Source::Diesel, 1.0, false)], on: [true; 4], spare: false, spare_ok: true, dead: [false; 2], flooded: false, cut: 0.0, gush: 0.0, aux: 0.0, drop: false }
    }
}

/// Tyle sekund rozpedza sie diesel.
const START: f64 = 12.0;
/// Akumulatory wzorcowej wielkosci starczaja na cztery godziny.
pub const HOURS: f64 = 4.0;
/// Zbiornik pod azotem: woda [kg] przy mocy BWR, cisnienie [bar] i udzial gazu w pelnym zbiorniku.
const WATER: f64 = 240_000.0;
const GAS: [f64; 2] = [45.0, 0.35];

/// Ile pradu potrzebuje blok tej mocy wzgledem gotowego BWR. Mniejszym wystarcza to samo urzadzenie.
pub fn bulk(rated: f64) -> f64 {
    (rated / 3926.0).max(1.0)
}

impl Backup {
    pub fn has(&self, kind: Source) -> bool {
        self.units.iter().any(|u| u.kind == kind)
    }
    pub fn ready(&self, kind: Source) -> bool {
        self.on[kind as usize] && self.units.iter().any(|u| u.kind == kind && u.ready())
    }
    /// Ile zostalo we wszystkich razem, 0..1.
    pub fn left(&self, kind: Source) -> f64 {
        let of = || self.units.iter().filter(|u| u.kind == kind);
        let all: f64 = of().map(|u| u.size).sum();
        if all > 0.0 { of().filter(|u| !u.wet).map(|u| u.size * u.left).sum::<f64>() / all } else { 0.0 }
    }
    /// Na ile godzin starczy akumulatorow.
    pub fn hours(&self) -> f64 {
        self.units.iter().filter(|u| u.kind == Source::Battery && !u.wet).map(|u| u.size * u.left * HOURS).sum()
    }
}

impl Plant {
    /// Prad do pomp wtrysku: z sieci albo z diesli.
    pub fn ac(&self) -> bool {
        !self.lost || self.backup.cut > START && self.backup.ready(Source::Diesel)
    }
    /// Jaka czesc pomp wtrysku uciagna diesle. Jeden wzorcowej wielkosci wystarcza na blok jak gotowy BWR.
    pub fn might(&self) -> f64 {
        if !self.lost { return 1.0 }
        let all: f64 = self.backup.units.iter().filter(|u| u.kind == Source::Diesel && u.ready()).map(|u| u.size).sum();
        (all / bulk(self.spec.rated)).min(1.0)
    }
    /// Prad do zaworow i przyrzadow. Wystarcza pompie, ktora napedza para z reaktora.
    pub fn dc(&self) -> bool {
        self.ac() || self.backup.ready(Source::Battery)
    }
    /// Znika siec, reszta elektrowni jest cala.
    pub fn blackout(&mut self) {
        if self.lost { return }
        self.stop_turbine("Brak prądu: turbina odcięta");
        self.lost = true;
        self.log("Brak prądu: stoją wszystkie pompy");
        if self.guarded() { self.trip(Trip::Grid) }
    }
    /// Siec wraca, wiec pompy znow maja prad.
    pub fn restore(&mut self) {
        (self.lost, self.dark) = (false, false);
        (self.feed_on, self.recirc_on, self.basin_on) = (true, true, true);
        self.cooling_set = if self.pumps.is_empty() || self.pumps.iter().any(|p| p.of == Circle::Cool) { 1.0 } else { 0.0 };
        self.log("Sieć wraca, pompy ruszają");
    }

    pub(super) fn supply(&mut self, dt: f64) {
        if self.lost {
            let before = self.backup.cut;
            self.backup.cut += dt;
            if before <= START && self.backup.cut > START && self.ac() { self.log("Ruszają generatory awaryjne") }
        } else { self.backup.cut = 0.0 }
        let ac = self.ac();
        self.dark = !ac;
        // Dopoki jest prad, akumulatory sie laduja; bez niego oddaja go po kolei.
        if ac {
            for u in self.backup.units.iter_mut().filter(|u| u.kind == Source::Battery && !u.wet) { u.left = (u.left + dt / 36_000.0).min(1.0) }
        } else if self.backup.ready(Source::Battery) {
            if let Some(u) = self.backup.units.iter_mut().find(|u| u.kind == Source::Battery && u.ready()) { u.left = (u.left - dt / (HOURS * 3600.0 * u.size) * bulk(self.spec.rated)).max(0.0) }
            if !self.backup.ready(Source::Battery) { self.log("Akumulatory się rozładowały") }
        }
        if !self.hatch && self.spec.contained && self.containment > 3.8 && self.backup.ready(Source::Filter) {
            self.hatch = true;
            self.log("Gaz z obudowy uchodzi przez filtr");
        }
        if self.spec.primary.is_none() && !self.spec.open && !self.spec.magic && !self.starting {
            // Mocne pompy i zbiornik pod azotem nie przepchna wody, dopoki w reaktorze jest wysokie cisnienie.
            let level = self.level() / self.spec.level;
            if !self.backup.drop && self.guarded() && self.relief_ok && level < 0.72 && (self.backup.ready(Source::Tank) || self.trains().1) {
                self.backup.drop = true;
                self.log("Mało wody: zawory spuszczają ciśnienie, żeby można było jej dolać");
            }
            if level > 0.96 { self.backup.drop = false }
        }
    }

    /// Ktory wtrysk dziala: pompa napedzana para i pompy na prad.
    pub fn trains(&self) -> (bool, bool) {
        let any = self.injection_ok && !self.backup.dead[0] || self.backup.spare && self.backup.spare_ok;
        (any && self.dc(), any && self.ac())
    }

    /// Woda ze zbiornika pod azotem przy cisnieniu `p` w reaktorze [kg/s]. Nie potrzebuje pradu ani pomp.
    pub(super) fn gush(&mut self, p: f64, need: bool, dt: f64) -> f64 {
        let size = self.spec.rated / 3926.0;
        let mut sum = 0.0;
        if need && self.backup.on[Source::Tank as usize] {
            for u in self.backup.units.iter_mut().filter(|u| u.kind == Source::Tank && u.left > 0.0) {
                let gas = GAS[0] * GAS[1] / (GAS[1] + (1.0 - GAS[1]) * (1.0 - u.left));
                let w = 700.0 * size * u.size * ((gas - p).max(0.0) / GAS[0]).sqrt();
                u.left = (u.left - w * dt / (WATER * size * u.size)).max(0.0);
                sum += w;
            }
        }
        if sum > 0.0 && self.backup.gush == 0.0 { self.log("Zbiornik pod azotem oddaje wodę") }
        self.backup.gush = sum;
        sum
    }

    /// Bez sieci: diesle chlodza basen pod reaktorem, a mala pompa na pare zasila wytwornice PWR.
    pub(super) fn upkeep(&mut self, dt: f64) {
        self.backup.aux = 0.0;
        if !self.lost || self.spec.open { return }
        if self.ac() { self.pool -= self.might() * 0.01 * self.spec.rated * ((self.pool - 25.0) / 65.0).max(0.0) * 1000.0 / (self.pool_mass * CP) * dt }
        if self.spec.primary.is_some() && self.dc() && (self.vessel.s.p > 8.0 || self.ac()) {
            self.backup.aux = 0.04 * self.spec.steam * ((self.spec.level - self.level()) / (0.02 * self.spec.level)).clamp(0.0, 1.0);
            self.vessel.add(self.backup.aux, CP * 40.0, dt);
        }
    }
}
