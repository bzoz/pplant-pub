//! Zasilanie i woda na czarna godzine: generatory awaryjne, akumulatory, zbiornik pod azotem i filtr upustu.
//! Sily i pojemnosci sa przyjete, tylko co do rzedu wielkosci.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Source {
    Diesel,
    Battery,
    Tank,
    Filter,
}

/// Jedno urzadzenie z rysunku.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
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
    /// Zbiornik pod azotem podlaczony przed zaworem tego wtrysku: zamkniety zawor zatrzymuje takze jego wode.
    pub behind: Option<usize>,
}

impl Unit {
    pub fn new(id: u32, kind: Source, size: f64, high: bool) -> Unit {
        Unit { id, kind, size, high, wet: false, left: 1.0, behind: None }
    }
    fn ready(&self) -> bool {
        !self.wet && self.left > 0.0
    }
}

/// Wtrysk z rysunku: zbiornik z zimna woda, a na jego rurze pompa i zawor.
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Line {
    pub tank: u32,
    /// Inne zbiorniki, z ktorych bierze ta sama pompa.
    pub more: Vec<u32>,
    pub gear: Vec<u32>,
    /// Wielkosc wzgledem wzorcowej i od jakiej czesci zapasu pompa nie siega juz wody, bo stoi za wysoko.
    pub size: f64,
    pub need: f64,
    /// Ile zostalo w zbiorniku, 0..1, i ile wody tloczy pompa [kg/s].
    pub left: f64,
    pub flow: f64,
    /// Pompa ma tloczyc: dostala prad i sygnal.
    pub on: bool,
}

impl Line {
    pub fn new(tank: u32, gear: Vec<u32>, size: f64, need: f64) -> Line {
        Line { tank, more: vec![], gear, size, need, left: 1.0, flow: 0.0, on: false }
    }
    /// Czy pompa bierze ze zbiornika sama wode. Przy ostatnim procencie nad wylotem robi sie wir i lapie tez powietrze.
    pub fn wet(&self) -> bool {
        self.left > self.need + VORTEX
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Backup {
    pub units: Vec<Unit>,
    /// Wtryski w kolejnosci stawiania: pierwszy jest glowny, reszta to drugi wtrysk.
    pub lines: Vec<Line>,
    /// Zbiorniki sa puste i pompy biora teraz wode, ktora zebrala sie na dnie obudowy.
    pub sump: bool,
    /// Jaka czesc wydatku daja pompy wtrysku: ponizej jednosci zasysaja powietrze.
    pub pull: f64,
    /// Temperatura tloczonej wody.
    pub cold: f64,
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
    /// Automat tych zaworow jest zepsuty: nie otworzy ich sam, ale recznie dalej sie da.
    #[serde(default)]
    pub mute: bool,
    /// Silnik pompy drugiego wtrysku [stopnie] i czy juz sie spalil.
    #[serde(default = "room")]
    pub motor: f64,
    #[serde(default)]
    pub burnt: bool,
}
fn room() -> f64 {
    ROOM
}

impl Default for Backup {
    /// Jeden generator w piwnicy, jak w gotowym projekcie.
    fn default() -> Self {
        Backup { units: vec![Unit::new(0, Source::Diesel, 1.0, false)], lines: vec![Line::new(0, vec![], 1.0, 0.0)], sump: false, pull: 1.0, cold: STOCK[1], on: [true; 4], spare: false, spare_ok: true, dead: [false; 2], flooded: false, cut: 0.0, gush: 0.0, aux: 0.0, drop: false, mute: false, motor: ROOM, burnt: false }
    }
}

/// Tyle sekund rozpedza sie diesel.
const START: f64 = 12.0;
/// Okret wynurza sie i zanurza z ta predkoscia [m/s].
const LIFT: f64 = 0.5;
/// Akumulatory wzorcowej wielkosci starczaja na cztery godziny.
pub const HOURS: f64 = 4.0;
/// Zbiornik pod azotem: woda [kg] przy mocy BWR, cisnienie [bar] i udzial gazu w pelnym zbiorniku.
const WATER: f64 = 240_000.0;
const GAS: [f64; 2] = [45.0, 0.35];

/// Zbiornik wtrysku: woda [kg] na megawat ciepla i jej temperatura. W prawdziwych blokach PWR 1300-1700 ton na 3400 MW, w BWR ok. 1900 ton.
pub const STOCK: [f64; 2] = [450.0, 32.0];
/// Tyle wody na dnie obudowy [kg na megawat] wystarcza, zeby pompa nie zasysala powietrza.
const PUDDLE: f64 = 15.0;
/// Tyle wody na megawat zostaje na podlodze PWR: ok. 100 t, czyli kilkanascie centymetrow.
const SHALLOW: f64 = 36.0;
/// Czesc zapasu tuz nad wylotem, przy ktorej pompa zaczyna lapac powietrze.
const VORTEX: f64 = 0.01;
/// Silnik pompy drugiego wtrysku: temperatura spoczynkowa, ta, przy ktorej sie pali, i ile minut pracy bez chlodzenia je dzieli.
const ROOM: f64 = 30.0;
const BURN: f64 = 130.0;
const LASTS: f64 = 40.0;
/// Od tej temperatury gra ostrzega: zostalo pol czasu.
pub const HOT: f64 = 80.0;
/// Tyle sekund napelnia sie z sieci pusty zbiornik wtrysku.
const REFILL: f64 = 86_400.0;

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
    /// Czy ten wtrysk jest caly i wlaczony.
    pub fn allowed(&self, n: usize, main: bool) -> bool {
        if n == 0 { main && !self.dead[0] } else { self.spare && self.spare_ok && !self.burnt }
    }
    /// Pompy obu wtryskow chlodzi jeden obieg. Stoi razem z glownym wtryskiem, a zepsuty komputer nie wlacza zapasowego.
    pub fn stuffy(&self) -> bool {
        self.mute && self.dead[0]
    }
    /// Na ile minut pracy starczy jeszcze silnik bez chlodzenia.
    pub fn lasts(&self) -> f64 {
        LASTS * (BURN - self.motor) / (BURN - ROOM)
    }
    /// Wtrysk, do ktorego nalezy ten element rysunku.
    pub fn line(&self, id: u32) -> Option<usize> {
        self.lines.iter().position(|l| l.tank == id || l.more.contains(&id) || l.gear.contains(&id))
    }
    /// Na ile godzin starczy akumulatorow.
    pub fn hours(&self) -> f64 {
        self.units.iter().filter(|u| u.kind == Source::Battery && !u.wet).map(|u| u.size * u.left * HOURS).sum()
    }
}

impl Plant {
    /// Prad do pomp wtrysku: z sieci albo z diesli.
    pub fn ac(&self) -> bool {
        !self.lost || self.cranked() > START && self.backup.ready(Source::Diesel)
    }
    /// Czy diesel ma powietrze. Na okrecie dopiero wtedy, gdy maszt wystaje nad wode.
    pub fn airy(&self) -> bool {
        !self.spec.ship || self.depth < SNORKEL + 0.01
    }
    /// Ile sekund diesle maja juz i powod, i powietrze, zeby ruszyc.
    fn cranked(&self) -> f64 {
        if self.spec.ship { self.backup.cut.min(self.breath) } else { self.backup.cut }
    }
    /// Sprezone powietrze wypycha wode ze zbiornikow balastowych i okret idzie w gore. Nie potrzeba do tego pradu.
    fn swim(&mut self, dt: f64) {
        if !self.spec.ship || self.holed > 0.0 { return }
        let to = if self.rise { SNORKEL } else { DEPTH[0] };
        let deep = !self.airy();
        self.depth += (to - self.depth).clamp(-LIFT * dt, LIFT * dt);
        if deep && self.airy() { self.log("Maszt wystaje nad wodę: diesel ma powietrze") }
        self.breath = if self.airy() { self.breath + dt } else { 0.0 };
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
        self.unload();
        self.stop_turbine("Brak prądu: turbina odcięta");
        self.lost = true;
        self.log("Brak prądu: stoją wszystkie pompy");
        if !self.airy() && self.backup.ready(Source::Diesel) { self.log("Diesel nie rusza: pod wodą nie ma powietrza") }
        if self.guarded() { self.trip(Trip::Grid) }
    }
    /// Siec wraca, wiec pompy znow maja prad.
    pub fn restore(&mut self) {
        (self.lost, self.dark, self.wires) = (false, false, Wires::Live);
        (self.feed_on, self.recirc_on, self.basin_on) = (true, true, true);
        self.cooling_set = if self.pumps.is_empty() || self.pumps.iter().any(|p| p.of == Circle::Cool) { 1.0 } else { 0.0 };
        self.log("Sieć wraca, pompy ruszają");
    }

    pub(super) fn supply(&mut self, dt: f64) {
        let before = self.cranked();
        self.swim(dt);
        if self.lost {
            self.backup.cut += dt;
            let now = self.cranked();
            if before <= START && now > START && self.ac() { self.log("Ruszają generatory awaryjne") }
            if before > START && now <= START && self.backup.ready(Source::Diesel) { self.log("Diesel gaśnie: pod wodą nie ma powietrza") }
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
        let b = &mut self.backup;
        if !b.stuffy() { b.motor -= (b.motor - ROOM) * dt / 600.0 } else if !b.burnt && b.lines.iter().skip(1).any(|l| l.on) {
            b.motor += (BURN - ROOM) * dt / (60.0 * LASTS);
            if b.motor >= BURN {
                b.burnt = true;
                self.log("Drugi wtrysk staje: silnik pompy się spalił");
            }
        }
        // W PWR cisnienie rosnie powoli, a grozny jest sam wodor, wiec filtr wypuszcza go, zanim zbierze sie go tyle, zeby wybuchl.
        let risky = self.spec.primary.is_some() && !self.spec.ship && !self.burned && self.rich() > 0.4;
        if !self.hatch && self.spec.contained && (self.containment > 3.8 || risky) && self.backup.ready(Source::Filter) {
            self.hatch = true;
            self.log("Gaz z obudowy uchodzi przez filtr");
        }
        if self.spec.primary.is_none() && !self.spec.open && !self.spec.magic && !self.starting {
            // Mocne pompy i zbiornik pod azotem nie przepchna wody, dopoki w reaktorze jest wysokie cisnienie.
            let level = self.level() / self.spec.level;
            if !self.backup.drop && !self.backup.mute && self.guarded() && self.relief_ok && level < 0.72 && (self.backup.ready(Source::Tank) || self.trains().1) {
                // Zawory maja wlasne czujniki, niezalezne od tego, ktoremu wierzy automat. Gdy one widza malo wody, reaktor tez ma stanac.
                self.trip(crate::plant::Trip::LevelLow);
                self.backup.drop = true;
                self.log("Mało wody: zawory spuszczają ciśnienie, żeby można było jej dolać");
            }
            if level > 0.96 { self.backup.drop = false }
        }
    }

    /// Ktory wtrysk dziala: pompa napedzana para i pompy na prad.
    pub fn trains(&self) -> (bool, bool) {
        let any = (0..self.backup.lines.len()).any(|n| self.backup.allowed(n, self.injection_ok));
        (any && self.dc(), any && self.ac())
    }
    /// Czy ten wtrysk moze ruszyc: jest caly, wlaczony i ma prad albo pare z reaktora.
    pub fn able(&self, n: usize) -> bool {
        self.backup.allowed(n, self.injection_ok) && (self.ac() || self.spec.primary.is_none() && self.dc() && self.vessel.s.p > 8.0)
    }
    /// Co robi wtrysk, jednym zdaniem dla gracza.
    pub fn outlook(&self, n: usize) -> &'static str {
        let (b, l) = (&self.backup, &self.backup.lines[n]);
        if n > 0 && b.burnt { "spalony" }
        else if n == 0 && b.dead[0] { if !b.mute { "zepsuty" } else if !self.injection_ok { "wyłączony" } else if !self.ac() { "brak prądu" } else { "nie tłoczy" } }
        else if !b.allowed(n, self.injection_ok) { "wyłączony" }
        else if !self.able(n) { "brak prądu" }
        else if !l.on { if l.wet() || self.bilge() > 0.0 { "gotowy" } else { "brak wody" } }
        else if b.pull < 0.5 { "zasysa powietrze" }
        else if n > 0 && b.motor > HOT { "przegrzewa się" }
        else if b.sump { "bierze wodę z dna obudowy" }
        else { "pracuje" }
    }
    /// Woda na dnie obudowy, ktorej siegaja pompy [kg]. Z basenu ostatnia jedna piata zostaje, bo wylot jest nad dnem.
    /// W PWR jest tylko to, co wycieklo, bez kilkunastu centymetrow na podlodze: studzienka zaczyna zasysac dopiero spod nich.
    pub fn bilge(&self) -> f64 {
        let k = &self.spec;
        if !k.contained { 0.0 } else if k.dry() { (self.spilt() - SHALLOW * k.rated).max(0.0) } else { (self.pool_mass - 0.2 * k.sump).max(0.0) }
    }
    /// Pompy wtrysku tlocza `want` [kg/s], o ile maja skad: najpierw ze zbiornikow, a potem z dna obudowy.
    pub(super) fn draw(&mut self, want: f64, dt: f64) -> f64 {
        let (rated, main, bilge) = (self.spec.rated, self.injection_ok, self.bilge());
        let b = &mut self.backup;
        let live: Vec<usize> = (0..b.lines.len()).filter(|&n| b.allowed(n, main)).collect();
        for (n, l) in b.lines.iter_mut().enumerate() { (l.flow, l.on) = (0.0, want > 0.0 && live.contains(&n)) }
        b.sump = false;
        if want <= 0.0 || live.is_empty() {
            b.pull = 1.0;
            // W spoczynku stacja uzdatniania powoli uzupelnia zapas.
            if self.grid { for l in &mut b.lines { l.left = (l.left + dt / REFILL).min(1.0) } }
            return 0.0;
        }
        let full: Vec<usize> = live.iter().copied().filter(|&n| b.lines[n].wet()).collect();
        let from = if full.is_empty() { live } else { full.clone() };
        // Pompy przelaczaja sie na dno obudowy, zanim w zbiorniku zrobi sie wir.
        let floor = if full.is_empty() { (bilge / (PUDDLE * rated)).min(1.0) } else { 0.0 };
        let mut sum = 0.0;
        for &n in &from {
            let l = &mut b.lines[n];
            l.flow = want / from.len() as f64 * if floor > 0.0 { floor } else if l.wet() { 1.0 } else if l.left > l.need { ((l.left - l.need) / VORTEX).max(0.05) } else { 0.0 };
            if floor == 0.0 { l.left = (l.left - l.flow * dt / (STOCK[0] * rated * l.size.max(0.05))).max(0.0) }
            sum += l.flow;
        }
        (b.pull, b.sump) = (sum / want, floor > 0.0);
        b.cold = if floor > 0.0 { self.pool } else { STOCK[1] };
        if floor > 0.0 { self.pool_mass -= sum * dt }
        if floor > 0.5 { self.murmur("Zbiornik wtrysku jest pusty: pompa bierze wodę z dna obudowy") } else if full.is_empty() { self.murmur("Zbiornik wtrysku jest pusty i pompa zasysa powietrze") }
        sum
    }

    /// Woda ze zbiornika pod azotem przy cisnieniu `p` w reaktorze [kg/s]. Nie potrzebuje pradu ani pomp.
    pub(super) fn gush(&mut self, p: f64, need: bool, dt: f64) -> f64 {
        let size = self.spec.rated / 3926.0;
        let mut sum = 0.0;
        if need && self.backup.on[Source::Tank as usize] {
            let open = [self.injection_ok, self.backup.spare_ok];
            for u in self.backup.units.iter_mut().filter(|u| u.kind == Source::Tank && u.left > 0.0 && u.behind.is_none_or(|n| open[n.min(1)])) {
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
        if self.ac() { self.pool -= self.might() * 0.01 * self.spec.rated * ((self.pool - 25.0) / 65.0).max(0.0) * 1000.0 / (self.heft() * CP) * dt }
        if self.spec.primary.is_some() && self.dc() && (self.vessel.s.p > 8.0 || self.ac()) {
            self.backup.aux = 0.04 * self.spec.steam * ((self.spec.level - self.level()) / (0.02 * self.spec.level)).clamp(0.0, 1.0);
            self.vessel.add(self.backup.aux, CP * 40.0, dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Fuel, Kind, Level, Plan, Role};
    use crate::plant::Break;

    /// Okret bez sieci: gleboko diesel milczy, a akumulatory wystarczaja na godziny. Po wynurzeniu diesel rusza.
    #[test]
    fn diesel_okretu_potrzebuje_powietrza() {
        let start = || { let mut p = Plan::preset(Fuel::Sub).check().plant().unwrap(); p.run(60.0); p.blackout(); p };
        let heard = |p: &Plant, t: &str| p.events.iter().any(|e| e.1.starts_with(t));
        let mut p = start();
        p.run(3600.0);
        assert!(!p.ac() && p.dc() && p.depth == DEPTH[0] && heard(&p, "Diesel nie rusza") && !heard(&p, "Ruszają generatory"), "{:?}", p.events);
        // Szesc godzin bez niczyjej reakcji.
        p.run(5.0 * 3600.0);
        println!("po 6 h: paliwo {:.0} C, akumulatory {:.1} h, woda w wytwornicy {:.1} m", p.dry, p.backup.hours(), p.level());
        assert!(p.melted() == 0.0 && p.bare() == 0.0 && p.dry < 400.0, "{} {} {:?}", p.dry, p.bare(), p.events);
        p.rise = true;
        p.run(300.0);
        assert!(p.ac() && p.airy() && heard(&p, "Maszt wystaje") && heard(&p, "Ruszają generatory"), "{} m {:?}", p.depth, p.events);
        p.rise = false;
        p.run(60.0);
        assert!(!p.ac() && heard(&p, "Diesel gaśnie"), "{:?}", p.events);
        // Peknieta rura i brak pradu naraz: kto od razu wynurzy okret, ratuje rdzen.
        let mut p = start();
        p.hole = Some(Break::Loop(0.001));
        p.run(30.0);
        p.rise = true;
        p.run(3600.0);
        println!("dziura i brak pradu: paliwo {:.0} C, odkryte {:.2}", p.dry, p.bare());
        assert!(p.ac() && p.injection > 0.0 && p.melted() == 0.0 && p.dry < 1200.0, "{} {} {:?}", p.dry, p.bare(), p.events);
        // Na ladzie nic sie nie zmienilo.
        let mut q = Plan::preset(Fuel::Pwr).check().plant().unwrap();
        q.blackout();
        q.run(START + 1.0);
        assert!(q.ac() && q.airy());
    }
    /// Zapis okretu sprzed akumulatorow dostaje je w wolnym miejscu, a nowy bez nich zostaje, jaki jest.
    #[test]
    fn stary_okret_dostaje_akumulatory() {
        let mut p = Plan::preset(Fuel::Sub);
        p.items.retain(|i| i.kind != Kind::Battery);
        assert!(p.check().notes.iter().any(|n| n.1.starts_with("Brak akumulatorów")));
        assert!(Plan::load(&p.save()).unwrap().first(Kind::Battery).is_none());
        p.age = 2;
        let q = Plan::load(&p.save()).unwrap();
        assert!(q.first(Kind::Battery).is_some() && q.check().notes == Plan::preset(Fuel::Sub).check().notes, "{:?}", q.check().notes);
        println!("{:?}", q.check().notes);
    }
    /// Pompa i zawor na rurze wtrysku.
    fn gear(p: &Plan, k: Kind) -> u32 {
        let c = p.check();
        p.items.iter().find(|i| i.kind == k && c.gear(i.id).0 == Role::Injection).unwrap().id
    }
    /// Wtrysk pracuje, dopoki reaktor go potrzebuje: dziura w rurze wody.
    fn broken(f: Fuel) -> Plant {
        let mut p = Plan::preset(f).check().plant().unwrap();
        p.hole = Some(if p.spec.primary.is_some() { Break::Loop(0.05) } else { Break::Water(0.03) });
        p.feed_on = false;
        p
    }

    /// Bez chlodzenia drugi wtrysk pracuje 40 minut i staje. Z glownym wtryskiem albo z calym komputerem zabezpieczen pracuje, ile trzeba.
    #[test]
    fn drugi_wtrysk_bez_chlodzenia_sie_pali() {
        for (dead, mute, back) in [(true, true, false), (true, true, true), (true, false, false), (false, true, false)] {
            let mut plan = Plan::preset(Fuel::Pwr);
            plan.equip(Kind::Injection, 0.0);
            let mut p = plan.check().plant().unwrap();
            p.hole = Some(Break::Loop(0.003));
            (p.backup.dead[0], p.backup.mute) = (dead, mute);
            let mut on = 0.0;
            while on < 1500.0 { p.run(10.0); if p.backup.lines[1].on { on += 10.0 } }
            if dead && mute { assert!(p.backup.motor > HOT && p.outlook(1) == "przegrzewa się" && (10.0..20.0).contains(&p.backup.lasts()), "{}", p.backup.motor) }
            // Ekipa naprawia glowny wtrysk: chlodzenie wraca i silnik stygnie.
            if back { p.backup.dead[0] = false }
            p.run(1800.0);
            assert_eq!(p.backup.burnt, dead && mute && !back, "{dead} {mute} {back}: {}", p.backup.motor);
            assert_eq!(p.outlook(1) == "spalony", p.backup.burnt);
            assert!(p.backup.burnt || p.backup.motor < HOT);
        }
    }

    #[test]
    fn zbiornik_opada_a_potem_pompa_bierze_wode_z_dna() {
        for f in [Fuel::Bwr, Fuel::Pwr] {
            let mut p = broken(f);
            let (full, floor) = (STOCK[0] * p.spec.rated, p.pool_mass);
            // Suche dno PWR musi najpierw zebrac wode z wycieku, wiec zbiornik oddaje jej tam wiecej.
            let left = if p.spec.dry() { 0.3 } else { 0.05 };
            p.backup.lines[0].left = left;
            let mut out = 0.0;
            for _ in 0..600_000 {
                if !p.backup.lines[0].wet() { break }
                p.step();
                out += (p.injection - p.backup.gush) * 0.01;
            }
            // Ile ubylo ze zbiornika, tyle doplynelo do reaktora.
            let want = (left - VORTEX) * full;
            assert!((out / want - 1.0).abs() < 0.02, "{f:?} {out:.0} z {want:.0}");
            assert!(p.pool_mass >= floor, "{f:?}: z dna nic jeszcze nie ubywa");
            let (mut low, mut sump) = (f64::MAX, false);
            for _ in 0..60_000 {
                let was = p.pool_mass;
                p.step();
                low = low.min(p.pool_mass - was);
                sump |= p.backup.sump;
                if p.backup.lines[0].on { assert_eq!(p.outlook(0), "bierze wodę z dna obudowy", "{f:?}") }
            }
            assert!(low < -0.1 && sump && p.bare() < 0.5 && p.events.iter().any(|e| e.1.contains("pompa bierze wodę z dna obudowy")), "{f:?} {low} {:?}", p.events);
        }
    }
    /// Bez obudowy nie ma skad wziac wody: pompa zasysa powietrze i nic nie tloczy.
    #[test]
    fn bez_obudowy_woda_sie_konczy() {
        let mut p = broken(Fuel::Rbmk);
        assert!(!p.spec.contained);
        p.backup.lines[0].left = 0.01;
        p.run(1500.0);
        let pump = p.backup.lines[0].gear[0];
        assert!(p.backup.lines[0].on && p.injection < 1.0 && p.outlook(0) == "zasysa powietrze" && p.choking(pump) > 0.9, "{} {} {:?}", p.injection, p.outlook(0), p.events);
        // Wylaczona cichnie.
        p.injection_ok = false;
        p.run(1.0);
        assert!(p.choking(pump) == 0.0 && p.outlook(0) == "wyłączony");
    }
    #[test]
    fn stan_wtrysku_mowi_prawde() {
        let mut p = Plan::preset(Fuel::Pwr).check().plant().unwrap();
        assert_eq!(p.outlook(0), "gotowy");
        p.backup.dead[0] = true;
        assert_eq!(p.outlook(0), "zepsuty");
        p.backup.dead[0] = false;
        p.backup.on[Source::Diesel as usize] = false;
        p.blackout();
        p.run(5.0);
        assert_eq!(p.outlook(0), "brak prądu");
    }
    /// Bez pompy, bez zaworu, z pompa odwrocona albo za wysoko woda nie plynie, a projekt o tym mowi.
    #[test]
    fn wtrysk_potrzebuje_pompy_i_zaworu() {
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Sub, Fuel::Rbmk] {
            let p = Plan::preset(f);
            assert!(p.check().injection && p.check().lines[0].need <= 0.0, "{f:?}");
            let bad = |change: &dyn Fn(&mut Plan), word: &str| {
                let mut q = p.clone();
                change(&mut q);
                let c = q.check();
                assert!(!c.injection && c.ready(), "{f:?} {word}");
                assert!(c.notes.iter().any(|n| n.0 == Level::Warn && n.1.contains(word)), "{f:?} {word}: {:?}", c.notes);
                assert!(!c.notes.iter().any(|n| n.1 == "Brak wtrysku awaryjnego"), "{f:?} {word}");
                let mut m = c.plant().unwrap();
                (m.hole, m.feed_on) = (Some(if m.spec.primary.is_some() { Break::Loop(0.05) } else { Break::Water(0.03) }), false);
                m.run(120.0);
                assert_eq!(m.injection, 0.0, "{f:?} {word}");
            };
            bad(&|q| q.remove(gear(&p, Kind::Pump)), "nie ma pompy");
            bad(&|q| q.remove(gear(&p, Kind::Valve)), "bez zaworu");
            bad(&|q| { let i = q.item_mut(gear(&p, Kind::Pump)).unwrap(); i.flip = !i.flip }, "stoi odwrotnie");
        }
    }
    /// Zbiornik, pompa i zawor kosztuja razem tyle, ile dawniej sam wtrysk, a pompa nie dostaje numeru.
    #[test]
    fn drugi_wtrysk_przychodzi_z_pompa() {
        // Na okrecie nie ma miejsca na drugi zbiornik.
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Rbmk] {
            let mut p = Plan::preset(f);
            let (was, cost) = (p.check(), crate::order::cost(&p));
            let id = p.equip(Kind::Injection, 0.0);
            let c = p.check();
            assert!(c.spare && c.lines.len() == 2 && c.pumps == was.pumps && c.notes == was.notes, "{f:?} {:?}", c.notes);
            assert!((crate::order::cost(&p) - cost - 70.0).abs() < 1.0e-6, "{f:?}");
            assert_eq!(p.standby().len(), 2);
            // Schodzi z rysunku razem z tym, co do niego nalezy.
            p.remove(id);
            assert_eq!((p.items.len(), p.pipes.len()), (Plan::preset(f).items.len(), Plan::preset(f).pipes.len()), "{f:?}");
        }
    }
    /// Pompa obiegowa w wodzie z para: do 20% pary radzi sobie, a w samej parze nie tloczy nic. Dmuchawa helu tego nie zna.
    #[test]
    fn pompy_nie_tlocza_pary() {
        let mut p = Plan::preset(Fuel::Pwr).check().plant().unwrap();
        let n = p.pumps.iter().position(|x| x.of == crate::plant::Circle::Recirc).unwrap();
        for (void, want) in [(0.0, 1.0), (0.2, 1.0), (0.575, 0.5), (0.95, 0.0), (1.0, 0.0)] {
            p.primary.void = void;
            assert!((p.pull(n) - want).abs() < 1.0e-9 && (p.gasping(n) - 1.0 + want).abs() < 1.0e-9, "{void} {}", p.pull(n));
        }
        p.press(n);
        assert_eq!(p.gasping(n), 0.0);
        let mut h = Plan::preset(Fuel::Pebble).check().plant().unwrap();
        h.primary.void = 1.0;
        assert!((0..h.pumps.len()).all(|n| h.pull(n) == 1.0));
        // Pusty skraplacz: pompa zasilajaca lapie pare i nie daje wody.
        let mut b = Plan::preset(Fuel::Bwr).check().plant().unwrap();
        b.condenser.s.x = 1.0;
        let feed = b.pumps.iter().position(|x| x.of == crate::plant::Circle::Feed).unwrap();
        assert!(b.pull(feed) == 0.0 && b.gasping(feed) == 1.0, "{}", b.pull(feed));
    }
}
