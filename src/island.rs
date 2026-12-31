//! Blok bez sieci: rozbieg turbiny po utracie obciazenia i praca na wlasne potrzeby.
//!
//! Generator hamuje turbine tylko wtedy, gdy ktos bierze z niego prad. Gdy siec znika, cala moc pary rozpedza wal. Zawory szybkie maja
//! ja odciac w ulamku sekundy. Potem blok albo gasnie, albo zostaje „na wyspie”: turbina zasila tylko jego wlasne pompy, a reszta pary
//! idzie obejsciem do skraplacza. Taki blok moze sam obudzic ciemna siec, dzielnica po dzielnicy.
use super::{Plant, Ruin, SNAP};

/// Prad brutto na megawat ciepla i energia obracajacego sie walu [s]: tyle sekund pelnej mocy trzeba, zeby go rozpedzic od zera.
/// W duzych turbozespolach to 4-6 s. DRAG: jaka czesc mocy zjadaja lozyska i powietrze.
pub(super) const GROSS: f64 = 0.353;
const INERTIA: f64 = 5.0;
const DRAG: f64 = 0.012;
/// Przy takich obrotach dziala zabezpieczenie, a przy takich wirnik sie rozrywa. Turbine sprawdza sie przy 120%; w Salem w 1991 roku
/// rozpadla sie przy ok. 160%.
const FAST: f64 = 1.10;
pub const APART: f64 = 1.5;
/// Ponizej takich obrotow prad jest juz za slaby dla pomp.
const SLOW: f64 = 0.94;
/// Na tyle dzielnic dzieli sie miasto, ktore blok budzi sam.
pub const STREETS: usize = 6;
/// Po dlugim braku pradu wszystkie lodowki i piece ruszaja naraz: dzielnica chce wtedy o tyle wiecej, a nadmiar maleje e razy w tym czasie [s].
pub const RUSH: f64 = 0.6;
const EASE: f64 = 150.0;
/// Tyle po ostatniej dzielnicy siec stoi juz sama i dolaczaja do niej inne elektrownie [s].
const FIRM: f64 = 300.0;

/// Linie wysokiego napiecia za brama elektrowni.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Wires {
    /// Zwykla siec z wieloma elektrowniami.
    #[default]
    Live,
    Down,
    /// Linie sa cale, ale nikt nie daje w nie pradu. Moze to zrobic ten blok.
    Dead,
}

impl Plant {
    /// Prad brutto przy pelnej mocy [MW].
    pub fn gross(&self) -> f64 {
        GROSS * self.spec.rated
    }
    /// Znika obciazenie: od tej chwili para rozpedza wal.
    pub(super) fn unload(&mut self) {
        if !self.grid || self.spec.ship { return }
        (self.grid, self.adrift) = (false, true);
        // Sprawne zawory odcinaja pare w ulamku sekundy: wtedy wazny jest brak pradu, a nie obroty.
        if self.hung || self.house { self.log("Turbina bez obciążenia: para ją rozpędza") }
    }
    /// Znika siec. Blok z wlaczona praca na wlasne potrzeby probuje zasilac sam siebie, kazdy inny gasnie.
    pub fn sever(&mut self, wires: Wires) {
        self.wires = wires;
        if !self.house || !self.grid || self.scram.is_some() || self.spec.ship { return self.blackout() }
        self.unload();
        self.alone = Some(self.time);
        self.log("Blok zasila tylko sam siebie");
    }
    /// Ile pradu bierze to, co jest podlaczone do bloku na wyspie [MW].
    pub(super) fn burden(&self) -> f64 {
        if self.alone.is_some() { (self.own_use() - self.blowing()).max(0.0) + self.towns } else { 0.0 }
    }
    /// Regulator obrotow na wyspie: otwiera zawory turbiny na tyle, ile trzeba dla podlaczonych odbiorcow.
    pub(super) fn govern(&self) -> f64 {
        let whole = self.gross();
        // Ile daje calkiem otwarty zawor: z malego otwarcia nie da sie tego dobrze odczytac.
        let per = if self.valve > 0.05 { (self.push / self.valve).clamp(0.3 * whole, 1.2 * whole) } else { whole };
        self.burden() / per + DRAG + 8.0 * (1.0 - self.speed)
    }
    /// Czy obejscie otworzy sie samo, gdy turbina przestanie brac pare.
    pub fn vents(&self) -> bool {
        self.bypass_auto && !self.bypass_stuck && !self.severed() && self.rules.iter().any(|r| r.on && r.act == crate::auto::Act::Bypass)
    }
    /// Otwarcie obejscia na wyspie: reszta pary, ktorej regulator cisnienia nie moze juz dac turbinie.
    pub(super) fn relieve(&self) -> f64 {
        ((self.spec.throttle(self.vessel.s.p).clamp(0.0, 1.0) - self.valve) / 0.75).clamp(0.0, 1.0)
    }
    /// Czy blok dalej zasila sam siebie. Bez obrotow nie ma pradu dla pomp i zostaje zwykly brak zasilania.
    pub(super) fn hold_out(&mut self) {
        if self.alone.is_none() { return }
        if self.turbine_on && self.speed > SLOW && self.scram.is_none() { return self.light() }
        if self.scram.is_some() { self.log("Wyłączony reaktor nie da pary dla turbiny, więc blok traci własny prąd") }
        else if self.turbine_on { self.log("Za mało pary: turbina zwalnia i nie ma czym zasilać pomp") }
        self.alone = None;
        self.part();
        self.blackout();
    }
    fn part(&mut self) {
        self.towns = 0.0;
        self.streets.clear();
    }
    /// O jaka czesc wiecej niz zwykle bierze dzielnica przylaczona w chwili `t`.
    pub fn surge(&self, t: f64) -> f64 {
        RUSH * (-(self.time - t) / EASE).exp()
    }
    /// Ile pradu biora teraz obudzone dzielnice. Gdy swieci cale miasto, siec zyje i blok pracuje w niej jak zwykle.
    fn light(&mut self) {
        self.towns = self.streets.iter().map(|t| self.street * (1.0 + self.surge(*t))).sum();
        if self.streets.len() < STREETS || self.streets.last().is_none_or(|t| self.time - t < FIRM) { return }
        self.wires = Wires::Live;
        (self.grid, self.alone) = (true, None);
        self.part();
        self.log("Miasto znowu ma prąd: obudził je ten blok");
    }
    /// Przycisk Siec na wyspie: laczy z zywa siecia albo daje prad pierwszej dzielnicy.
    pub(super) fn rejoin(&mut self) {
        if !self.steady_spin() { return self.log("Obroty nie pasują do sieci: poczekaj, aż się ustalą") }
        match self.wires {
            Wires::Live => {
                (self.grid, self.alone) = (true, None);
                self.part();
                self.log("Generator połączony z siecią");
            }
            Wires::Down => self.log("Linie są zerwane, nie ma z czym się połączyć"),
            Wires::Dead if self.streets.len() < STREETS => {
                self.streets.push(self.time);
                self.events.push((self.time, "Kolejna dzielnica ma prąd z tego bloku"));
            }
            Wires::Dead => {}
        }
    }
    /// Wal bez sieci: roznica mocy pary i pradu idzie w obroty, az zawory odetna pare.
    pub(super) fn whirl(&mut self, dt: f64) {
        let was = self.speed;
        let whole = self.gross();
        self.speed = (was * was + ((self.push - self.burden()) / whole - DRAG * was.powi(3)) / INERTIA * dt).max(0.0).sqrt();
        if was < FAST && self.speed >= FAST {
            self.stop_turbine("Obroty turbiny są o 10% za duże: zabezpieczenie odcina parę");
            if self.hung { self.log("Zawory szybkie się zacięły i para dalej rozpędza turbinę") }
        }
        if self.speed >= APART { self.break_turbine(Ruin::Speed) }
        if self.alone.is_none() && self.speed < 1.0 && self.push < 0.01 * whole { self.adrift = false }
    }
    /// Obroty na tyle rowne, ze mozna cos przylaczyc.
    pub fn steady_spin(&self) -> bool {
        self.alone.is_some() && (0.98..1.02).contains(&self.speed)
    }
    /// Ile pary zostaje jeszcze dla nowych odbiorcow: to, co idzie obejsciem, jako czesc pelnej mocy.
    pub fn spare_steam(&self) -> f64 {
        self.around / self.spec.steam.max(1.0e-6)
    }
    /// Jak szybko rusza sie zawor turbiny bez obciazenia [1/s]. Zaciety stoi tak, jak stal.
    pub(super) fn snappy(&self, want: f64) -> f64 {
        if self.hung { 0.0 } else if want < self.valve { SNAP } else { 0.5 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Fuel, Plan};

    const ALL: [Fuel; 5] = [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy, Fuel::Pebble];
    fn plant(f: Fuel) -> Plant {
        let mut p = Plan::ready(f).check().plant().unwrap();
        p.run(20.0);
        p
    }

    /// Prawdziwe turbiny dochodza po zrzucie obciazenia do 103-109%, a rozrywaja sie dopiero wtedy, gdy zawory zawioda.
    #[test]
    fn bez_obciazenia_turbina_przyspiesza_a_zawory_ja_zatrzymuja() {
        for f in ALL {
            let top = |hung: bool, part: f64| {
                let mut p = plant(f);
                (p.target, p.hung) = (part, hung);
                if part < 1.0 { p.run(1800.0) }
                let at = p.time;
                p.blackout();
                let mut top = 0.0f64;
                while p.time < at + 40.0 && p.wet.ruin.is_none() { p.step(); top = top.max(p.speed) }
                (top, p.time - at, p.wet.ruin.map(|r| r.0))
            };
            let (full, half, bad) = (top(false, 1.0), top(false, 0.5), top(true, 1.0));
            println!("{f:?}: {full:?} {half:?} {bad:?}");
            assert!((1.02..1.09).contains(&full.0) && full.2.is_none(), "{f:?} {full:?}");
            assert!(half.0 < full.0 && half.0 > 1.0, "{f:?} {half:?}");
            assert!(bad.2 == Some(Ruin::Speed) && (3.0..12.0).contains(&bad.1), "{f:?} {bad:?}");
        }
    }
    /// Zaciete zawory nic nie znacza, dopoki turbine trzyma siec, a pare odcina tez glowny zawor.
    #[test]
    fn glowny_zawor_ratuje_turbine() {
        let mut p = plant(Fuel::Bwr);
        p.hung = true;
        p.run(120.0);
        assert!(p.grid && p.wet.ruin.is_none());
        p.sever(Wires::Live);
        p.run(1.0);
        p.isolate = true;
        p.run(60.0);
        assert!(p.wet.ruin.is_none() && p.speed > 1.05, "{} {:?}", p.speed, p.events);
    }
    /// Blok na wyspie stoi godzinami, po cwierci mocy tez, i wraca do sieci jednym przyciskiem.
    #[test]
    fn blok_zasila_sam_siebie_i_wraca_do_sieci() {
        for f in ALL {
            let mut p = plant(f);
            (p.target, p.house) = (0.9, true);
            p.run(1200.0);
            p.sever(Wires::Live);
            p.run(3600.0);
            assert!(p.alone.is_some() && !p.lost && p.scram.is_none(), "{f:?} {:?}", p.events);
            assert!((0.98..1.02).contains(&p.speed) && (p.electric - (p.own_use() - p.blowing())).abs() < 0.01 * p.gross(), "{f:?} {} {}", p.speed, p.electric);
            p.sync();
            p.run(1800.0);
            assert!(p.grid && p.alone.is_none() && p.electric > 0.7 * p.gross(), "{f:?} {} {:?}", p.electric, p.events);
        }
    }
    /// Bez wlaczonej pracy na wlasne potrzeby albo z zacietym obejsciem blok gasnie.
    #[test]
    fn bez_przygotowania_blok_gasnie() {
        for (house, stuck) in [(false, false), (true, true)] {
            let mut p = plant(Fuel::Bwr);
            (p.house, p.bypass_stuck) = (house, stuck);
            p.sever(Wires::Down);
            p.run(120.0);
            assert!(p.alone.is_none() && p.lost && p.scram.is_some(), "{house} {stuck} {:?}", p.events);
        }
    }
    /// Miasto da sie obudzic tylko z zapasem pary: na malej mocy turbina zwalnia i pompy staja.
    #[test]
    fn miasto_budzi_tylko_blok_z_zapasem_pary() {
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy] {
            let wake = |part: f64, gap: f64| {
                let mut p = plant(f);
                (p.target, p.house) = (0.9, true);
                p.run(600.0);
                p.sever(Wires::Dead);
                p.street *= 0.68;
                p.run(1800.0);
                p.target = part;
                p.run(300.0);
                for _ in 0..STREETS { if p.alone.is_some() { p.sync() } p.run(gap) }
                p.run(600.0);
                p
            };
            let (good, weak) = (wake(0.95, 180.0), wake(0.4, 180.0));
            assert!(good.grid && good.wires == Wires::Live && good.scram.is_none(), "{f:?} {:?}", good.events);
            assert!(!weak.grid && weak.lost, "{f:?} {:?}", weak.events);
        }
    }
    #[test]
    fn stary_zapis_wczytuje_sie_bez_nowych_pol() {
        let mut v = serde_json::to_value(plant(Fuel::Bwr)).unwrap();
        let o = v.as_object_mut().unwrap();
        for k in ["adrift", "push", "hung", "house", "alone", "wires", "towns", "streets", "street"] { assert!(o.remove(k).is_some(), "{k}") }
        let mut p: Plant = serde_json::from_value(v).unwrap();
        p.run(60.0);
        assert!(p.grid && p.wires == Wires::Live && p.alone.is_none());
    }
}
