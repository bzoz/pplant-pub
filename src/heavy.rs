//! Reaktor na ciezka wode, wzorowany na CANDU 6. Paliwo siedzi w rurach cisnieniowych, a wokol nich stoi
//! w osobnym zbiorniku zimna ciezka woda: moderator. Bez niej nie ma reakcji, a po awarii odbiera cieplo paliwu.

use super::*;

/// Masa moderatora w pelnym zbiorniku [t] i jego zwykla temperatura [C].
const TONS: f64 = 260.0;
const COOL: f64 = 70.0;
/// Taka czesc mocy grzeje sam moderator (neutrony i promieniowanie gamma).
const STRAY: f64 = 0.045;
/// Cieplo parowania ciezkiej wody [MJ/kg] i cieplo wlasciwe [MJ/(t K)].
const BOILS: f64 = 2.07;
const HEAT: f64 = 4.2;
/// Gorace rury uginaja sie i dotykaja chlodnych: wtedy caly rdzen oddaje moderatorowi tyle [MW/K]. Wartosc przyjeta.
const TOUCH: f64 = 0.10;
/// Wylewanie moderatora trwa pol minuty, a wlewanie z powrotem kwadrans.
const DUMP: f64 = 30.0;
const FILL: f64 = 900.0;
/// Tyle sekund po SCRAM automat czeka, zanim wyleje moderator.
pub(super) const WAIT: f64 = 5.0;
/// Czesc rdzenia bez moderatora traci tyle reaktywnosci.
const LOSS: f64 = 0.35;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Bath {
    /// Ile moderatora jest w ukladzie i ile z tego w zbiorniku, 1 to pelny.
    pub mass: f64,
    pub level: f64,
    pub t: f64,
    /// Zawory na dnie sa otwarte.
    pub open: bool,
    /// Prety sie zaciely: ani SCRAM, ani automat ich nie ruszy.
    pub jammed: bool,
    /// Cieplo, ktore paliwo oddaje teraz przez scianki rur [MW].
    pub heat: f64,
}

impl Default for Bath {
    fn default() -> Self {
        Bath { mass: 1.0, level: 1.0, t: COOL, open: false, jammed: false, heat: 0.0 }
    }
}

impl Bath {
    /// Jaka czesc rdzenia wystaje ponad moderator. Rdzen zajmuje srodkowe 80% zbiornika.
    pub fn short(&self) -> f64 {
        ((0.9 - self.level) / 0.8).clamp(0.0, 1.0)
    }
    /// Cieplo z komorki paliwa do moderatora na jednostke udzialu w rdzeniu [MW].
    pub(super) fn sink(&self, size: f64, fuel: f64, i: usize, nz: usize) -> f64 {
        TOUCH * size * ((fuel - 600.0) / 300.0).clamp(0.0, 1.0) * (fuel - self.t) * (1.0 - dryness(i, nz, self.short()))
    }
    pub(super) fn missing(&self, i: usize, nz: usize) -> f64 {
        LOSS * dryness(i, nz, self.short())
    }
}

impl Plant {
    /// Wielkosc rdzenia wzgledem CANDU 6.
    pub(super) fn bulk(&self) -> f64 {
        self.spec.rated / HEAVY.rated
    }
    /// Otwiera albo zamyka zawory pod zbiornikiem z moderatorem.
    pub fn dump(&mut self) {
        self.bath.open = !self.bath.open;
        self.log(if self.bath.open { "Moderator spływa ze zbiornika" } else { "Pompy wlewają moderator z powrotem" });
    }
    /// Zacina prety tam, gdzie stoja, jak w NRX w 1952 roku.
    pub fn jam(&mut self) {
        self.bath.jammed = !self.bath.jammed;
        self.log(if self.bath.jammed { "Pręty się zacięły" } else { "Pręty znów się poruszają" });
    }
    /// Czy moderatora jest za malo, zeby reaktor mogl pracowac.
    pub fn drained(&self) -> bool {
        self.spec.heavy && self.bath.level < 0.9
    }
    pub(super) fn steep(&mut self, dt: f64) {
        if !self.spec.heavy { return }
        let (size, power, dark) = (self.bulk(), self.power(), self.dark);
        let b = &mut self.bath;
        let was = b.level;
        if b.open {
            b.level = (b.level - dt / DUMP).max(0.0);
        } else if !dark {
            b.level = (b.level + dt / FILL).min(b.mass);
        }
        b.level = b.level.min(b.mass);
        let whole = TONS * size * self.spec.pond;
        let tons = whole * b.level.max(0.02);
        let cool = if dark { 0.0 } else { size * STRAY * HEAVY.rated / (COOL - 35.0) * (b.t - 35.0) };
        let net = b.heat + STRAY * power * b.level - cool;
        b.t += net * dt / (tons * HEAT);
        if b.t > 101.0 {
            // Nadmiar odparowuje, a poziom opada.
            let gone = (b.t - 101.0) * tons * HEAT / BOILS / 1000.0;
            b.t = 101.0;
            b.mass = (b.mass - gone / whole).max(0.0);
            b.level = b.level.min(b.mass);
        }
        if was > 0.0 && b.level == 0.0 {
            let text = if b.open { "Zbiornik moderatora jest pusty" } else { "Moderator się wygotował" };
            self.log(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready() -> Plant {
        let mut p = Plant::new(HEAVY);
        p.run(300.0);
        p
    }

    /// Proba z fala: woda z obiegu wygotowuje sie do zera, a paliwo chlodzi sam moderator. Bez pradu wystarcza go na okolo dziewiec godzin.
    /// Wyschniecie nie rozrywa zbiornika.
    #[test]
    fn suchy_obieg_chlodzi_moderator() {
        use crate::trial::{Case, Trial};
        let mut t = Trial::new(Case::Wave, &crate::plan::Plan::preset(crate::plan::Fuel::Heavy).check()).unwrap();
        let mut top = 0.0f64;
        while t.done.is_none() {
            t.go(60.0);
            if t.plant.primary.water == 0.0 { top = top.max(t.plant.pressure()) }
        }
        println!("{:?}, po wyschnieciu najwyzej {top:.1} bar, moderator {:.2}", t.done, t.plant.bath.level);
        let end = t.done.unwrap();
        assert!(!end.burst && end.melted.is_none_or(|s| s > 8.0 * 3600.0) && t.plant.bath.level < 0.9 && (90.0..120.0).contains(&top));
    }
    #[test]
    fn pracuje_na_naturalnym_uranie() {
        let p = ready();
        println!("{:.0} MW, {:.0} MW pradu, woda {:.0} C, {:.0} bar, para {:.0} bar, prety {:.2}, {:.0} dni, moderator {:.0} C, {:?}", p.power(), p.electric, p.water_t(), p.pressure(), p.vessel.s.p, p.rods, p.spec.days(), p.bath.t, p.events);
        assert!(p.scram.is_none() && (p.power() / HEAVY.rated - 1.0).abs() < 0.03 && (600.0..750.0).contains(&p.electric));
        assert!((p.bath.t - COOL).abs() < 3.0);
        // Ten sam uran w zwyklej wodzie nie wystarcza.
        for k in [PWR, BWR] { assert!(k.enriched(0.7).reserve() < 0.0, "{}", k.name) }
    }

    /// Jak w NRX w 1952 roku: preta nie ma, a reakcje gasi wylany moderator.
    #[test]
    fn wylany_moderator_gasi_reakcje() {
        let mut p = ready();
        let rods = p.rods;
        p.jam();
        p.trip(Trip::Manual);
        p.run(20.0);
        println!("po SCRAM: {:.0} MW", p.power());
        assert!(p.neutrons > 0.5);
        p.dump();
        p.run(60.0);
        println!("{:.0} MW, prety {rods:.2} -> {:.2}, rho {}", p.power(), p.rods, p.rho);
        assert!(p.rods == rods && p.neutrons < 0.03 && p.bath.level == 0.0);
    }

    /// Ponizej 90% moderatora automat gasi reaktor i mowi, dlaczego; powyzej milczy.
    #[test]
    fn automat_mowi_o_braku_moderatora() {
        for (left, said) in [(0.93, 0), (0.85, 1)] {
            let mut p = ready();
            (p.bath.mass, p.bath.level) = (left, left);
            p.run(120.0);
            assert_eq!(p.events.iter().filter(|e| e.1.starts_with("Mało moderatora")).count(), said, "{left}: {:?}", p.events);
        }
    }

    #[test]
    fn para_dodaje_mocy() {
        assert!(HEAVY.void_coef > 0.0);
    }

    /// Pusty obieg i zadnego wtrysku. Chlodzony moderator ratuje paliwo, niechlodzony daje godziny, a wylany nie daje nic.
    #[test]
    fn moderator_chlodzi_paliwo() {
        let run = |power: bool, keep: bool| {
            let mut p = ready();
            (p.injection_ok, p.feed_on, p.recirc_on) = (false, false, false);
            p.trip(Trip::Manual);
            if !power {
                p.blackout();
                p.backup.units.clear();
            }
            p.hole = Some(Break::Loop(0.05));
            if !keep { p.dump() }
            let mut log = vec![];
            for h in 1..=20 {
                p.run(1800.0);
                if h % 2 == 0 { log.push(format!("{}h {:.0}C lvl {:.2} t {:.0} {:.0} MW stop {:.2}", h / 2, p.dry, p.bath.level, p.bath.t, p.bath.heat, p.slag)) }
            }
            println!("prad {power}, moderator {keep}: {log:#?} {:?}", p.events);
            p
        };
        let run = &run;
        let [a, b, c] = std::thread::scope(|s| [(true, true), (false, true), (true, false)].map(|(x, y)| s.spawn(move || run(x, y))).map(|t| t.join().unwrap()));
        assert!(a.slag == 0.0 && a.bath.level > 0.95 && a.dry < 1600.0);
        assert!(c.slag > 0.5 && b.slag <= c.slag);
    }
}
