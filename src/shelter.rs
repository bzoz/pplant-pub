//! Wyposazenie obudowy: natrysk, rekombinatory wodoru, chwytacz rdzenia i zbiornik wody na dachu.
//! Kazde ma inna wade: natrysk chce pradu i wody, rekombinatory sa powolne, chwytacz nie ratuje rdzenia, a woda na dachu sie konczy.
//! Wielkosci sa przyjete, tylko co do rzedu wielkosci.

use super::*;
use crate::tr::tr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Extra {
    Spray,
    Plates,
    Dish,
    Roof,
}

/// Co wstawiono do obudowy na rysunku.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Kit {
    pub spray: bool,
    pub plates: bool,
    pub dish: bool,
    pub roof: bool,
}

impl Extra {
    pub const ALL: [Extra; 4] = [Extra::Spray, Extra::Plates, Extra::Dish, Extra::Roof];
    pub fn name(self) -> &'static str {
        match self {
            Extra::Spray => "Natrysk",
            Extra::Plates => "Rekombinatory",
            Extra::Dish => "Misa pod rdzeń",
            Extra::Roof => "Woda na dachu",
        }
    }
    /// Co daje i jaka ma wade.
    pub fn about(self) -> &'static str {
        match self {
            Extra::Spray => "Zimny deszcz skrapla parę i zmywa jod z powietrza. Bierze wodę ze zbiornika wtrysku i potrzebuje prądu.",
            Extra::Plates => "Płytki zamieniają wodór z powrotem w wodę. Działają bez prądu, ale powoli: w godzinę ubywa ok. trzech czwartych.",
            Extra::Dish => "Stopiony rdzeń rozleje się w niej i zastygnie pod wodą, zamiast wgryzać się w beton. Samego rdzenia nie uratuje.",
            Extra::Roof => "Skrapla parę z reaktora i chłodzi obudowę bez prądu i bez pomp. Starcza na ponad dobę. Nie zastąpi wody, która wycieknie.",
        }
    }
    /// Cena [mln zl], przyjeta dla gry; `heat` to moc cieplna [MW]. Zbiornik na dachu rosnie razem z moca.
    pub fn price(self, heat: f64) -> f64 {
        match self {
            Extra::Spray => 35.0,
            Extra::Plates => 30.0,
            Extra::Dish => 60.0,
            Extra::Roof => (0.045 * heat).max(30.0).round(),
        }
    }
    /// Czy w tym reaktorze ma to sens: obudowa BWR jest wypelniona azotem, wiec plytki nie maja tlenu.
    pub fn fits(self, k: &Spec) -> bool {
        k.gas.is_none() && !k.ship && !k.open && !k.magic && (self != Extra::Plates || k.primary.is_some())
    }
}

impl Kit {
    pub fn has(&self, e: Extra) -> bool {
        match e {
            Extra::Spray => self.spray,
            Extra::Plates => self.plates,
            Extra::Dish => self.dish,
            Extra::Roof => self.roof,
        }
    }
    pub fn flip(&mut self, e: Extra) {
        let v = match e {
            Extra::Spray => &mut self.spray,
            Extra::Plates => &mut self.plates,
            Extra::Dish => &mut self.dish,
            Extra::Roof => &mut self.roof,
        };
        *v = !*v;
    }
    pub fn none(&self) -> bool {
        *self == Kit::default()
    }
}

/// Stan wyposazenia w czasie gry.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Shelter {
    pub kit: Kit,
    /// Natrysk wolno wlaczyc: gracz moze go zatrzymac, zeby zostawic wode dla reaktora.
    pub on: bool,
    /// Ile wody leci teraz spod kopuly [kg/s] i ile spadlo razem [kg].
    pub rain: f64,
    pub fell: f64,
    /// Ile wody zostalo na dachu, 0..1, i ile ciepla zabiera teraz z obudowy i z pary reaktora [MW].
    pub left: f64,
    pub film: f64,
    pub coil: f64,
    /// Ile wodoru zamienily plytki, na godzine i razem [kg].
    pub pace: f64,
    pub joined: f64,
    /// Jak szeroko stop rozlal sie w misie, 0..1.
    pub spread: f64,
}

impl Default for Shelter {
    fn default() -> Self {
        Shelter { kit: Kit::default(), on: true, rain: 0.0, fell: 0.0, left: 1.0, film: 0.0, coil: 0.0, pace: 0.0, joined: 0.0, spread: 0.0 }
    }
}

/// Deszcz [kg/s na megawat]: dwie pompy po ok. 220 kg/s na blok 2772 MW. Rusza i gasnie przy tych cisnieniach [bar].
const RAIN: f64 = 0.16;
const WET: [f64; 2] = [1.9, 1.3];
/// Zimne krople zbieraja jod z powietrza w tyle sekund.
pub const WASH: f64 = 1200.0;
/// Plytki: w tyle sekund ubywa e razy wodoru. Kilogram wodoru oddaje tyle ciepla [kJ].
const SLOW: f64 = 2700.0;
const FLAME: f64 = 120_000.0;
/// Woda na dachu [kg na megawat]. Kilogram zabiera tyle ciepla, zanim wyparuje [kJ].
const POND: f64 = 330.0;
const BOIL: f64 = 2600.0;
/// Najwieksza moc wezownicy w zbiorniku i mokrej kopuly, jako czesc mocy reaktora.
const COIL: f64 = 0.03;
const DOME: f64 = 0.02;
/// Tyle sekund stop rozlewa sie po misie i tyle razy szybciej potem stygnie.
const RUNNY: f64 = 90.0;
const THIN: f64 = 4.0;

impl Plant {
    pub fn kitted(&self, e: Extra) -> bool {
        self.shelter.kit.has(e) && self.spec.contained && e.fits(&self.spec)
    }
    /// Natrysk ma wode: ze zbiornika wtrysku albo z dna obudowy.
    fn supplied(&self) -> bool {
        self.backup.lines.iter().any(|l| l.wet()) || self.bilge() > 0.0
    }
    /// Co robi natrysk, jednym zdaniem dla gracza.
    pub fn shower(&self) -> &'static str {
        let s = &self.shelter;
        if !s.on { "wyłączony" } else if s.rain > 0.0 { "pada" } else if !self.ac() { "brak prądu" } else if !self.supplied() { "brak wody" } else { "gotowy" }
    }
    /// Czy zbiornik na dachu ma teraz zabierac cieplo: bez sieci albo gdy w obudowie jest duzo pary.
    fn called(&self) -> bool {
        self.lost || self.containment > WET[0] || self.scram.is_some() && self.level() < 0.8 * self.spec.level
    }
    /// Jeden krok wyposazenia. Zwraca, ile razy slabsza jest mgla pary w obudowie BWR i ile pary skroplilo sie w PWR [kg/s].
    pub(super) fn protect(&mut self, dt: f64) -> [f64; 2] {
        let k = self.spec;
        let (mut mist, mut drops) = (1.0, 0.0);
        // Pod peknieta kopula nie ma juz czego chronic, ale woda i misa dalej sa.
        let shut = !self.exploded;

        // --- natrysk ---
        let s = self.shelter;
        let want = self.kitted(Extra::Spray) && s.on && shut && self.containment > WET[(s.rain > 0.0) as usize];
        let mut rain = 0.0;
        if want && self.ac() && self.supplied() {
            let size = RAIN * k.rated * self.might();
            let full = self.backup.lines.iter().position(|l| l.wet());
            let cold = if let Some(n) = full {
                let l = &mut self.backup.lines[n];
                l.left = (l.left - size * dt / (STOCK[0] * k.rated * l.size.max(0.05))).max(0.0);
                // Ta woda spada na dno i tam zostaje.
                self.pool += size * (STOCK[1] - self.pool) / self.pool_mass * dt;
                self.pool_mass += size * dt;
                STOCK[1]
            } else { self.pool };
            rain = size;
            let warm = at_p((self.containment - 1.0).max(0.1)).t;
            drops += size * CP * (warm - cold).max(0.0) / 2250.0;
            mist = 0.4;
            if s.rain == 0.0 { self.log("Natrysk rusza: zimny deszcz skrapla parę w obudowie") }
        } else if want && s.rain > 0.0 { self.log(if self.ac() { "Natrysk staje: skończyła się woda" } else { "Natrysk staje: nie ma prądu" }) }
        self.shelter.rain = rain;
        self.shelter.fell += rain * dt;

        // --- plytki z katalizatorem ---
        self.shelter.pace = 0.0;
        if self.kitted(Extra::Plates) && shut && self.rich() > 0.02 {
            let gone = self.hydrogen / SLOW;
            self.hydrogen -= gone * dt;
            self.shelter.pace = gone * 3600.0;
            self.shelter.joined += gone * dt;
            // Woda, ktora powstaje, jest goraca para.
            drops -= gone * FLAME / 2250.0;
            self.murmur("Rekombinatory zamieniają wodór w wodę");
        }

        // --- zbiornik na dachu ---
        let (mut film, mut coil) = (0.0, 0.0);
        if self.kitted(Extra::Roof) && self.shelter.left > 0.0 && self.called() {
            // Para reaktora sama wchodzi do wezownicy, skrapla sie i splywa z powrotem.
            if !self.ruptured && !self.fallen && !self.shattered { coil = COIL * k.rated * ((self.vessel.s.t - 100.0) / 180.0).clamp(0.0, 1.2) }
            self.vessel.u -= coil * 1000.0 * dt;
            if shut {
                let warm = at_p((self.containment - 1.0).max(0.05)).t;
                film = DOME * k.rated * ((warm - 50.0) / 80.0).clamp(0.0, 1.0);
                self.pool -= film * 1000.0 / (self.pool_mass * CP) * dt * ((self.pool - 40.0) / 20.0).clamp(0.0, 1.0);
                drops += film * 1000.0 / 2250.0;
            }
            let was = self.shelter.left;
            self.shelter.left = (was - (film + coil) * 1000.0 / BOIL * dt / (POND * k.rated)).max(0.0);
            self.murmur("Woda z dachu chłodzi reaktor i obudowę");
            if self.shelter.left == 0.0 { self.log("Zbiornik na dachu jest pusty") }
        } else if self.grid { self.shelter.left = (self.shelter.left + dt / 86_400.0).min(1.0) }
        (self.shelter.film, self.shelter.coil) = (film, coil);
        [mist, drops]
    }
    /// Stop w misie: rozlewa sie i stygnie szybciej. Mowi, ile razy szybciej; jeden, gdy misy nie ma.
    pub(super) fn catch(&mut self, dt: f64) -> f64 {
        if !self.kitted(Extra::Dish) { return 1.0 }
        if self.shelter.spread == 0.0 { self.log("Stopiony rdzeń rozlewa się w misie pod zbiornikiem") }
        self.shelter.spread = (self.shelter.spread + dt / RUNNY).min(1.0);
        1.0 + (THIN - 1.0) * self.shelter.spread
    }
    /// Ktore wyposazenie obudowy cos dalo, po zdaniu na kazde, do oceny proby.
    pub fn credit(&self) -> String {
        let s = &self.shelter;
        let num = |v: f64| crate::app::num(v, 0);
        let mut all = vec![];
        if s.kit.roof && s.left < 0.995 { all.push(tr("Woda z dachu odbierała ciepło bez prądu, zostało jej {}%.").replacen("{}", &num(100.0 * s.left), 1)) }
        if s.joined > 20.0 { all.push(tr("Rekombinatory usunęły {} kg wodoru.").replacen("{}", &num(s.joined), 1)) }
        if s.fell > 0.0 { all.push(tr("Natrysk skroplił parę i zmył jod z powietrza.").to_string()) }
        if s.spread > 0.0 { all.push(tr("Stopiony rdzeń zastygł w misie, więc beton jest cały.").to_string()) }
        all.join(" ")
    }
}
