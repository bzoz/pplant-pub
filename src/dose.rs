//! Promieniotworczosc, ktora wydostala sie z paliwa: ile jej jest w reaktorze, w obudowie i na zewnatrz.
//! Miara jest ulamek lotnych produktow rozpadu (jod, cez, gazy szlachetne) z calego rdzenia.

use crate::plant::{Break, Plant, Source};

/// Zanieczyszczenie wody reaktora w zwyklej pracy: pojedyncze nieszczelne prety.
const TRACE: f64 = 5.0e-7;
/// Dawka [uSv/h] w obudowie od calego ulamka i przy ogrodzeniu od ulamka uwalnianego w sekunde, dla rdzenia 3926 MW.
const HOUSE: f64 = 1.0e10;
const FENCE: f64 = 1.0e10;
/// Dawka od tego, co juz opadlo na ziemie.
const GROUND: f64 = 1.5e4;
/// Jodu-131 w rdzeniu na megawat mocy cieplnej [TBq]: w Czarnobylu bylo go 3200 PBq przy 3200 MW.
const IODINE: f64 = 1000.0;
/// Ile jodu-131 ucieklo naprawde [TBq].
pub const REAL: [(&str, f64); 3] = [("Three Mile Island", 0.55), ("Fukushima, trzy bloki", 1.6e5), ("Czarnobyl", 1.76e6)];
/// Zwykle tlo [uSv/h].
pub const NATURAL: f64 = 0.1;
/// Progi alarmu [uSv/h]: w obudowie i na zewnatrz.
pub const LIMIT: [f64; 2] = [50.0, 1.0];

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Dose {
    /// Najwieksza czesc koszulek, ktore popekaly, i to, co wyszlo juz z paliwa.
    burst: f64,
    given: f64,
    /// W wodzie i parze reaktora, w obiegu turbiny (PWR), w obudowie i na zewnatrz (razem).
    pub water: f64,
    pub side: f64,
    pub house: f64,
    pub out: f64,
    /// Ta czesc `out`, ktora wylala sie z woda.
    pub wet: f64,
    /// Ile ucieka na zewnatrz w ciagu sekundy, wygladzone.
    rate: f64,
    lost: f64,
    /// Mierniki [uSv/h].
    pub inside: f64,
    pub outside: f64,
    /// Alarmy: obudowa, na zewnatrz, para. Ostatni wlaczyl sie o `since`.
    pub alarm: [bool; 3],
    told: [bool; 3],
    pub since: f64,
}

impl Default for Dose {
    fn default() -> Self {
        Dose { burst: 0.0, given: 0.0, water: TRACE, side: 0.0, house: 0.0, out: 0.0, wet: 0.0, rate: 0.0, lost: 0.0, inside: 10.0, outside: NATURAL, alarm: [false; 3], told: [false; 3], since: f64::MIN }
    }
}

impl Dose {
    /// Jod-131 [TBq]: w wodzie reaktora, zatrzymany w obudowie, na zewnatrz, w tym wylany z woda.
    pub fn iodine(&self, rated: f64) -> [f64; 4] {
        let kept = (TRACE + self.given - self.water - self.side - self.out).max(0.0);
        [self.water, kept, self.out, self.wet].map(|v| v * rated * IODINE)
    }
    pub fn any(&self) -> bool {
        self.alarm.contains(&true)
    }
}

pub fn spread(p: &mut Plant, dt: f64) {
    let k = p.spec;
    let mut d = p.dose;
    let size = k.rated / 3926.0;
    let bare = p.bare();

    // --- z paliwa: pekniete koszulki oddaja gaz spod siebie, a stopione paliwo wiekszosc lotnych pierwiastkow ---
    let cells = p.core.scorched.len().max(1) as f64;
    d.burst = d.burst.max(p.core.scorched.iter().filter(|s| **s).count() as f64 / cells);
    let goal = (0.05 * d.burst * k.clad.split() + 0.6 * p.melted()).min(0.65);
    let new = (goal - d.given).max(0.0) * (dt / 60.0).min(1.0);
    d.given += new;
    d.water += new;

    // --- z reaktora: razem z woda albo z para, ktora niesie dziesiec razy mniej ---
    let mass = if k.primary.is_some() { p.water_mass() } else { p.vessel.m }.max(1000.0);
    let steam = 0.1 + 0.9 * bare;
    let mut go = |rate: f64| {
        let part = d.water * (rate * dt).min(1.0);
        d.water -= part;
        part
    };
    let tube = p.seeping();
    let relief = if k.primary.is_some() { ((p.primary.lost - d.lost) / dt - p.leak - tube).max(0.0) * 0.3 } else { 1.1 * k.steam * p.relief * p.vessel.s.p / (1.146 * k.pressure) * steam };
    let hole = go(p.leak / mass * if matches!(p.hole, Some(Break::Steam(_))) { steam } else { 1.0 });
    // Basen pod reaktorem BWR zatrzymuje prawie wszystko, co przez niego przejdzie.
    let washed = go(relief / mass) * if k.primary.is_some() { 1.0 } else { 0.02 };
    let into = go(tube / mass);
    let mut open = 0.0;
    if k.open { open += go(3.0e-6 + 3.0e-4 * bare + if p.shattered { 1.0e-4 } else { 0.0 }) }
    if p.lid[0] > 0.0 && !k.open { open += go(1.0 / 300.0) }
    if p.fallen { open += go(1.0 / 200.0) }
    d.lost = p.primary.lost;

    let mut air = 0.0;
    if p.outside || !k.contained {
        air += hole;
        // Z wrzacej wody mniej wiecej dziesiata czesc jodu uchodzi z para, reszta zostaje w kaluzy.
        if k.gas.is_none() && !matches!(p.hole, Some(Break::Steam(_))) { d.wet += 0.9 * hole }
    } else { d.house += hole }
    if k.contained { d.house += open } else { air += open }
    // Zbiornik zrzutowy PWR trzyma jod w wodzie, dopoki nie peknie jego membrana.
    let q = &mut p.quench;
    if q.size > 0.0 && !q.burst { q.iodine += washed } else {
        let old = q.iodine * (dt / 60.0).min(1.0);
        q.iodine -= old;
        d.house += washed + old;
    }
    // Pekniete rurki wytwornicy: gaz wychodzi razem z powietrzem ze skraplacza albo zaworami w pole.
    d.side += into;
    let blown = d.side * ((0.3 * p.steam + 0.5 * p.vent) / p.vessel.m.max(1000.0) * dt).min(1.0);
    d.side -= blown;
    air += blown;

    // --- z obudowy: caly beton przepuszcza ulamek promila, dziurawy wszystko ---
    let over = p.containment - 1.013;
    // Filtr zatrzymuje prawie wszystko: z obudowy znika tyle samo, a w powietrze idzie jedna tysieczna.
    let vent = if p.hatch { 5.0e-5 * over.clamp(0.0, 1.0) } else { 0.0 };
    let caught = if p.backup.ready(Source::Filter) { d.house * (0.999 * vent * dt).min(1.0) } else { 0.0 };
    let vent = if caught > 0.0 { 0.001 * vent } else { vent };
    d.house -= caught;
    let seep = if !k.contained { 1.0 / 900.0 } else if p.exploded { if k.primary.is_some() { 1.0 / 1800.0 } else { 1.0 / 7200.0 } } else {
        1.0e-8 * over.max(0.0) + 1.0e-6 * p.strain() + vent
    };
    let part = d.house * (seep * dt).min(1.0);
    d.house -= part;
    air += part;
    // Reszta powoli osiada na scianach.
    d.house -= d.house * dt / 10_000.0;
    // Deszcz spod kopuly zmywa jod do wody na dnie.
    if p.shelter.rain > 0.0 { d.house -= d.house * dt / crate::plant::WASH }

    d.out += air;
    d.rate += (air / dt - d.rate) * (dt / 60.0).min(1.0);
    d.inside = 10.0 + HOUSE * size * d.house;
    // Odkryty rdzen w basenie swieci prosto w gore: nie oslania go juz woda.
    let shine = if k.open { 2.0e4 * bare * (p.power() / k.rated).min(3.0) } else { 0.0 };
    d.outside = NATURAL + size * (FENCE * d.rate + GROUND * d.out) + shine;

    let now = [(k.contained, d.inside / LIMIT[0]), (true, d.outside / LIMIT[1]), (k.primary.is_some(), d.side / 1.0e-10)];
    let names = ["Alarm: rośnie promieniowanie w obudowie", "Alarm: promieniowanie wydostaje się na zewnątrz", "Alarm: promieniotwórcza para w wytwornicy"];
    for n in 0..3 {
        let on = now[n].0 && now[n].1 > if d.alarm[n] { 0.6 } else { 1.0 };
        if on && !d.alarm[n] {
            d.since = p.time;
            if !d.told[n] {
                d.told[n] = true;
                p.log(names[n]);
            }
        }
        d.alarm[n] = on;
    }
    p.dose = d;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plant::{BWR, POOL, PWR, RBMK};

    #[test]
    fn zwykla_praca_nie_wlacza_alarmu() {
        for k in [BWR, PWR, RBMK, POOL] {
            let mut p = Plant::new(k);
            p.run(1800.0);
            assert!(!p.dose.any() && p.dose.outside < 0.2, "{} {:?}", k.name, p.dose);
        }
    }

    #[test]
    fn obudowa_zatrzymuje_wyciek() {
        let leak = |outside: bool| {
            let mut p = Plant::new(BWR);
            p.run(20.0);
            p.hole = Some(Break::Water(0.1));
            p.outside = outside;
            p.run(300.0);
            println!("{outside} {:?}", p.dose);
            p.dose
        };
        let (kept, free) = (leak(false), leak(true));
        assert!(kept.alarm[0] && !kept.alarm[1] && kept.outside < 0.2);
        assert!(free.alarm[1] && free.outside > 5.0 * kept.outside);
    }

    /// Dopiero stopiony rdzen i dziura w obudowie razem daja wielka dawke na zewnatrz.
    #[test]
    fn stopiony_rdzen_i_wybuch() {
        let mut p = Plant::new(BWR);
        p.run(20.0);
        p.hole = Some(Break::Water(0.03));
        (p.feed_on, p.injection_ok) = (false, false);
        let mut before = 0.0;
        for _ in 0..720 {
            if !p.exploded { before = p.dose.outside }
            p.run(10.0);
        }
        println!("przed wybuchem {before}, teraz {:?}", p.dose);
        assert!(p.exploded && p.dose.inside > 1.0e6 && p.dose.outside > 1.0e4 && p.dose.outside > 20.0 * before && p.dose.out <= 0.65);
        assert!(p.events.iter().any(|e| e.1.contains("na zewnątrz")));
    }

    /// Jod nie znika: to, czego nie ma juz w reaktorze, jest w obudowie albo na zewnatrz.
    #[test]
    fn wylana_woda_jest_skazona() {
        let mut p = Plant::new(BWR);
        p.run(20.0);
        let all: f64 = p.dose.iodine(BWR.rated)[..3].iter().sum();
        assert!((1.0..3.0).contains(&all), "{all} TBq");
        p.hole = Some(Break::Water(0.1));
        p.outside = true;
        p.run(120.0);
        let v = p.dose.iodine(BWR.rated);
        assert!(v[2] > 0.1 * all && (v[3] / v[2] - 0.9).abs() < 1.0e-6 && (v[0] + v[1] + v[2] - all).abs() < 1.0e-6 * all, "{v:?}");
    }

    #[test]
    fn peknieta_rurka_wynosi_ja_poza_obudowe() {
        let mut p = Plant::new(PWR);
        p.run(20.0);
        p.tube = true;
        p.run(300.0);
        println!("{:?}", p.dose);
        assert!(p.dose.alarm[2] && !p.dose.alarm[0]);
    }
}
