//! Lista alarmow: jedna dla schematu 2D i nastawni 3D. Model liczy ja sam, wiec oba widoki pokazuja to samo.
//! SCRAM do niej nie nalezy, bo to dzialanie zabezpieczen, a nie przyczyna.

use crate::plant::{Circle, Plant, TRISO};

/// Alarm: klucz okienka w nastawni, nazwa i jedno zdanie o tym, co znaczy.
pub struct Alarm {
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
}
const fn a(key: &'static str, name: &'static str, about: &'static str) -> Alarm {
    Alarm { key, name, about }
}

pub const COUNT: usize = 16;
/// Od najwazniejszego: najpierw szkoda dla paliwa, potem to, co do niej prowadzi, na koncu klopoty z pradem i turbina.
pub const ALARMS: [Alarm; COUNT] = [
    a("melt", "Paliwo się topi", "Rdzeń jest już zniszczony, ratuj obudowę."),
    a("bare", "Rdzeń wystaje z wody", "Odsłonięte paliwo szybko się przegrzeje."),
    a("fuel", "Przegrzane paliwo", "Paliwo oddaje za mało ciepła wodzie."),
    a("power", "Za duża moc", "Reaktor grzeje mocniej, niż powinien."),
    a("period", "Moc rośnie za szybko", "Za chwilę moc może być za duża."),
    a("dark", "Brak zasilania pomp", "Nic nie tłoczy wody do chłodzenia."),
    a("pipe", "Pęknięta rura", "Woda albo para ucieka z obiegu."),
    a("level", "Mało wody w reaktorze", "Woda ubywa szybciej, niż dopływa."),
    a("high", "Za wysokie ciśnienie", "Para nie ma dokąd odpłynąć."),
    a("low", "Za niskie ciśnienie", "Woda może zacząć wrzeć albo gdzieś ucieka."),
    a("box", "Wyciek do obudowy", "W obudowie rośnie ciśnienie."),
    a("feed", "Pompa zasilająca stoi", "Do reaktora albo wytwornicy nie dopływa woda."),
    a("ring", "Pompa obiegowa stoi", "Woda słabiej zabiera ciepło z rdzenia."),
    a("grid", "Brak prądu z sieci", "Pompy zależą od generatorów awaryjnych."),
    a("vacuum", "Zła próżnia w skraplaczu", "Turbina daje mniej prądu i może stanąć."),
    a("trip", "Turbina odcięta", "Para nie napędza turbiny, nie ma prądu."),
];
/// Kilka alarmow potrafi zapalic sie w tej samej chwili. Za pierwszy uchodzi wtedy ten, ktory zwykle powoduje pozostale.
const CAUSES: [&str; COUNT] = ["grid", "pipe", "dark", "ring", "feed", "period", "power", "vacuum", "trip", "high", "low", "box", "level", "bare", "fuel", "melt"];

/// Zdanie o alarmie. Bez wody w rdzeniu cieplo zabiera hel albo wodor.
pub fn about(n: usize, k: &crate::plant::Spec) -> &'static str {
    match ALARMS[n].key {
        "fuel" if k.engine.is_some() => "Paliwo oddaje za mało ciepła wodorowi.",
        "fuel" if k.gas.is_some() => "Paliwo oddaje za mało ciepła helowi.",
        "dark" if k.gas.is_some() => "Nic nie tłoczy helu ani wody do chłodzenia.",
        "pipe" if k.engine.is_some() => "Wodór ucieka w kosmos.",
        "high" if k.gas.is_some() => "Hel jest za gorący i rozpiera obieg.",
        "low" if k.gas.is_some() => "Hel ucieka albo za mocno ostygł.",
        "ring" if k.gas.is_some() => "Hel słabiej zabiera ciepło z rdzenia.",
        t if t == ALARMS[n].key => ALARMS[n].about,
        _ => "",
    }
}

/// Co sie teraz pali i od czego zaczela sie seria. Seria konczy sie, gdy zgasnie wszystko.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Alarms {
    /// Bit `n` to alarm `ALARMS[n]`.
    pub lit: u16,
    pub first: Option<u8>,
}

impl Alarms {
    pub fn on(&self, n: usize) -> bool {
        self.lit >> n & 1 == 1
    }
    /// Numery palacych sie, od najwazniejszego.
    pub fn list(&self) -> impl Iterator<Item = usize> + '_ {
        (0..COUNT).filter(|&n| self.on(n))
    }
    pub fn lit(&self, key: &str) -> bool {
        self.list().any(|n| ALARMS[n].key == key)
    }
    fn take(&mut self, lit: u16) {
        self.lit = lit;
        if lit == 0 { self.first = None } else if self.first.is_none() {
            self.first = CAUSES.iter().find_map(|c| self.list().find(|&n| ALARMS[n].key == *c)).map(|n| n as u8);
        }
    }
}

/// Liczy alarmy od nowa. Kazdy gasnie przy innej wartosci, niz sie zapala, zeby nie migal na granicy.
pub fn watch(p: &mut Plant) {
    let was = p.alarms;
    let mut lit = 0;
    for (n, alarm) in ALARMS.iter().enumerate() {
        if judge(p, alarm.key, was.on(n)).unwrap_or(false) { lit |= 1 << n }
    }
    p.alarms.take(lit);
}

/// Czy pompy tego obiegu daja mniej, niz potrzeba. Zapasowa, ktora stoi, nikomu nie szkodzi.
fn still(p: &Plant, of: Circle) -> Option<bool> {
    let sum = |on: bool| (0..p.pumps.len()).filter(|&n| p.pumps[n].of == of && (!on || p.running(n))).map(|n| p.pumps[n].power.max(0.0)).sum::<f64>();
    p.pumps.iter().any(|x| x.of == of).then(|| p.spins(of) == Some(false) || sum(true) < 0.95 * sum(false).min(1.0) || of == Circle::Feed && p.backup.dead[1])
}

/// Czy alarm ma sie palic. `was`: czy palil sie przed chwila. Brak: ta elektrownia go nie ma.
fn judge(p: &Plant, key: &str, was: bool) -> Option<bool> {
    let k = &p.spec;
    // Magiczne zrodlo z samouczka nie ma rdzenia, ktorego trzeba by pilnowac.
    if k.magic { return None }
    let over = |v: f64, on: f64, off: f64| v > if was { off } else { on };
    let under = |v: f64, on: f64, off: f64| v < if was { off } else { on };
    let (space, gas) = (k.engine.is_some(), k.gas.is_some());
    let closed = !k.open && !space;
    let load = p.power() / k.rated;
    // W rozruchu i przy otwartym reaktorze elektrownia ma stac zimna i bez turbiny.
    let idle = p.starting || p.outage;
    Some(match key {
        "melt" => p.melted() > 0.0 || p.shattered || p.fallen,
        "bare" if !gas && !space => over(p.bare(), 0.01, 0.003),
        "fuel" => {
            // Cyrkon od 800 stopni puchnie i peka. Plytki basenu i malego reaktora topia sie wczesniej, a kule i paliwo silnika wytrzymuja o wiele wiecej.
            let on = if space { crate::plant::rocket::EDGE + 30.0 - 273.15 } else if gas { TRISO } else { (0.7 * k.melt).min(800.0) };
            let hot = if space || gas { p.dry } else { p.dry.max(p.fuel - 700.0) };
            over(hot, on, on - 50.0)
        }
        "power" => {
            // Zapala sie troche przed SCRAM od mocy, a ten kazdy typ ma gdzie indziej.
            let on = if space { 1.2 } else { (k.flux_trip - 0.02).min(1.12) };
            over(load, on, on - 0.04)
        }
        // Silnik rusza szybko, wiec alarm czeka na tempo bliskie jego SCRAM.
        "period" if space => p.neutrons > if was { 0.01 } else { 0.02 } && over(p.racing, 0.4, 0.22),
        // Liczy sie, ile mocy bedzie za dwie sekundy. Przy malej mocy szybki wzrost to zwykla czesc rozruchu, a BWR i RBMK
        // skacza na ulamek sekundy takze przy zmianie mocy i po wlaczeniu turbiny, stad gorna granica tempa.
        "period" => p.racing > 0.02 && over(p.neutrons * (2.0 * p.racing.min(0.5)).exp(), 1.25, 1.05),
        "dark" if !space => p.dark,
        "pipe" => if space { p.rocket.leak } else { p.hole.is_some() || p.ruptured || !p.cooling_ok || p.snapped.is_some() },
        // W obiegu pod cisnieniem o ubytku mowi stabilizator.
        "level" if !gas && !space => over(p.bare(), 0.01, 0.003) || if k.primary.is_some() { under(p.primary.level, 0.1, 0.15) } else { under(p.gauge() / k.level, 0.86, 0.9) },
        "high" if closed => match k.primary {
            // Od otwarcia zaworu bezpieczenstwa. Gasnie nizej, niz on sie zamyka, wiec nie miga z kazdym jego otwarciem.
            // Maly obieg okretu dobija do zaworu przy zwyklej zmianie mocy.
            Some(l) => over(p.primary.p, if k.ship { 1.06 * l.pressure } else { (0.998 * l.opens).min(1.06 * l.pressure) }, (l.shuts - 0.006 * l.pressure).min(1.04 * l.pressure)),
            None => over(p.vessel.s.p / k.pressure, 1.06, 1.04),
        },
        // Zimny reaktor ma niskie cisnienie z natury.
        "low" if closed => !idle && p.water_t() > 100.0 && match k.primary {
            // Po SCRAM woda stygnie, kurczy sie i cisnienie na chwile spada samo. Gorzej jest dopiero blisko progu wtrysku.
            Some(l) => { let on = if p.scram.is_some() { (1.05 * l.inject).max(0.55 * l.pressure) } else { 1.005 * l.low }; under(p.primary.p, on, on + 0.035 * l.pressure) }
            None => under(p.vessel.s.p / k.pressure, 0.86, 0.9),
        },
        "box" if k.contained => over(p.containment, 1.25, 1.15),
        "feed" if k.turbine => still(p, Circle::Feed)?,
        "ring" => still(p, if k.open { Circle::Basin } else { Circle::Recirc })?,
        "grid" if !space => p.lost,
        "vacuum" if k.turbine => !(idle && !p.turbine_on) && over(p.back(), 0.20, 0.18),
        "trip" if k.turbine => !p.turbine_on && (!idle || p.wet.ruin.is_some()),
        _ => return None,
    })
}

/// Czy ta elektrownia w ogole ma taki alarm.
pub fn fits(p: &Plant, n: usize) -> bool {
    judge(p, ALARMS[n].key, false).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Fuel, Plan};

    const REAL: [Fuel; 9] = [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy, Fuel::Pebble, Fuel::Pool, Fuel::Test, Fuel::Sub, Fuel::Rocket];
    fn plant(f: Fuel) -> Plant {
        Plan::ready(f).check().plant().unwrap()
    }
    fn names(p: &Plant) -> Vec<&'static str> {
        p.alarms.list().map(|n| ALARMS[n].key).collect()
    }
    fn first(p: &Plant) -> &'static str {
        p.alarms.first.map_or("", |n| ALARMS[n as usize].key)
    }
    /// Zapisuje kazde zapalenie razem z chwila.
    fn track(p: &mut Plant, secs: f64, seen: &mut Vec<(f64, &'static str)>) {
        for _ in 0..(secs * 10.0) as usize {
            let was = p.alarms;
            p.run(0.1);
            seen.extend(p.alarms.list().filter(|&n| !was.on(n)).map(|n| (p.time, ALARMS[n].key)));
        }
    }

    #[test]
    fn lista_ma_szesnascie_roznych_alarmow() {
        for (n, a) in ALARMS.iter().enumerate() {
            assert!(!ALARMS[..n].iter().any(|b| b.key == a.key || b.name == a.name), "{}", a.key);
            assert_eq!(CAUSES.iter().filter(|c| **c == a.key).count(), 1, "{}", a.key);
            assert!(a.about.ends_with('.') && a.about.matches('.').count() == 1, "{}", a.about);
        }
        let all = Alarms { lit: u16::MAX, first: None };
        assert_eq!(all.list().collect::<Vec<_>>(), (0..COUNT).collect::<Vec<_>>());
    }

    #[test]
    fn w_zwyklej_pracy_nic_sie_nie_pali() {
        let mut all: Vec<_> = REAL.into_iter().map(|f| (format!("{f:?}"), Plan::ready(f))).collect();
        all.push(("duzy BWR".into(), crate::order::large()));
        std::thread::scope(|t| for (name, plan) in all { t.spawn(move || {
            let mut p = plan.check().plant().unwrap();
            let mut seen = vec![];
            track(&mut p, 900.0, &mut seen);
            assert!(seen.is_empty(), "{name}, pelna moc: {seen:?}");
            for part in [0.5, 1.0, 0.3, 1.0] { p.target = part; track(&mut p, 1500.0, &mut seen) }
            assert!(seen.is_empty(), "{name}, zmiany mocy: {seen:?}");
            p.cool_down();
            if p.spec.engine.is_some() {
                p.open_tank(true);
                track(&mut p, 20.0, &mut seen);
                p.spin_up(true);
                track(&mut p, 300.0, &mut seen);
            } else {
                for _ in 0..8 * 60 {
                    track(&mut p, 60.0, &mut seen);
                    if p.starting && p.vessel.s.p > 0.97 * p.spec.pressure { p.roll() }
                    if p.in_step() { p.sync() }
                }
            }
            assert!(p.power() > 0.9 * p.spec.rated, "{name}: rozruch stanal na {:.2}", p.power() / p.spec.rated);
            assert!(seen.is_empty(), "{name}, rozruch: {seen:?}");
        }); });
    }

    /// Miedzy progiem zapalenia a progiem zgaszenia alarm zostaje taki, jaki byl.
    #[test]
    fn progi_maja_histereze() {
        fn check(f: Fuel, key: &str, set: fn(&mut Plant, f64), [off, mid, on]: [f64; 3]) {
            let mut p = plant(f);
            let mut at = |v: f64, was: bool| { set(&mut p, v); judge(&p, key, was) };
            for (v, was, now) in [(off, false, false), (off, true, false), (mid, false, false), (mid, true, true), (on, false, true), (on, true, true)] {
                assert_eq!(at(v, was), Some(now), "{f:?} {key}: {v}, przedtem {was}");
            }
        }
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Sub] { check(f, "box", |p, v| p.containment = v, [1.10, 1.20, 1.30]) }
        for f in [Fuel::Bwr, Fuel::Rbmk] {
            check(f, "high", |p, v| p.vessel.s.p = v * p.spec.pressure, [1.03, 1.05, 1.07]);
            check(f, "low", |p, v| p.vessel.s.p = v * p.spec.pressure, [0.92, 0.88, 0.84]);
        }
        check(Fuel::Pwr, "high", |p, v| p.primary.p = v, [150.0, 153.5, 156.0]);
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Pool] {
            check(f, "period", |p, v| (p.neutrons, p.racing) = (1.0, v), [0.01, 0.07, 0.13]);
            check(f, "fuel", |p, v| p.dry = v * (0.7 * p.spec.melt).min(800.0), [0.90, 0.97, 1.01]);
        }
        check(Fuel::Pebble, "fuel", |p, v| p.dry = v, [1560.0, 1600.0, 1630.0]);
        check(Fuel::Rocket, "period", |p, v| p.racing = v, [0.20, 0.30, 0.45]);
        check(Fuel::Pwr, "level", |p, v| p.primary.level = v, [0.16, 0.12, 0.08]);
    }

    #[test]
    fn elektrownia_ma_tylko_swoje_alarmy() {
        let has = |f: Fuel| { let p = plant(f); (0..COUNT).filter(|&n| fits(&p, n)).map(|n| ALARMS[n].key).collect::<Vec<_>>() };
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Sub] { assert_eq!(has(f).len(), COUNT, "{f:?}") }
        assert_eq!(has(Fuel::Rocket), ["melt", "fuel", "power", "period", "pipe"]);
        assert!(!has(Fuel::Rbmk).contains(&"box") && !has(Fuel::Pebble).contains(&"bare") && !has(Fuel::Pool).contains(&"trip"));
        // Gaz nie jest woda, wiec zdania sa inne.
        let at = |k: &str| ALARMS.iter().position(|a| a.key == k).unwrap();
        assert!(about(at("fuel"), &plant(Fuel::Pebble).spec).contains("helowi") && about(at("fuel"), &plant(Fuel::Pwr).spec).contains("wodzie"));
    }

    /// Bez sieci gasnie wszystko naraz, a pierwszy jest prad. Zostaje nim, az zgasnie cala seria.
    #[test]
    fn pierwszy_alarm_trwa_do_konca_serii() {
        let mut p = plant(Fuel::Pwr);
        p.run(1.0);
        assert_eq!(first(&p), "");
        p.blackout();
        p.run(1.0);
        assert!(names(&p).len() > 2 && first(&p) == "grid", "{:?} {}", names(&p), first(&p));
        let bit = |k: &str| 1u16 << ALARMS.iter().position(|a| a.key == k).unwrap();
        let mut a = Alarms::default();
        a.take(bit("trip"));
        a.take(bit("trip") | bit("melt") | bit("grid"));
        assert_eq!(a.first.map(|n| ALARMS[n as usize].key), Some("trip"));
        // Pierwszy zgasl, ale seria trwa.
        a.take(bit("grid"));
        assert_eq!(a.first.map(|n| ALARMS[n as usize].key), Some("trip"));
        a.take(0);
        assert_eq!(a, Alarms::default());
        a.take(bit("melt") | bit("pipe"));
        assert_eq!(a.first.map(|n| ALARMS[n as usize].key), Some("pipe"));
    }

    #[test]
    fn peknieta_rura_zapala_swoj_alarm_i_gasnie_po_nowym_starcie() {
        for f in [Fuel::Pwr, Fuel::Rbmk, Fuel::Bwr] {
            let mut p = plant(f);
            p.run(1.0);
            p.ruptured = true;
            p.run(0.2);
            assert!(p.alarms.lit("pipe") && first(&p) == "pipe", "{f:?}: {:?}", names(&p));
            p.cool_down();
            assert_eq!(p.alarms, Alarms::default());
        }
    }

    /// Zapis sprzed alarmow wczytuje sie, a alarmy licza sie od nowa.
    #[test]
    fn stary_zapis_nie_ma_alarmow() {
        let mut p = plant(Fuel::Bwr);
        p.blackout();
        p.run(1.0);
        let mut v = serde_json::to_value(&p).unwrap();
        assert!(v.as_object_mut().unwrap().remove("alarms").is_some());
        let mut q: Plant = serde_json::from_value(v).unwrap();
        assert_eq!(q.alarms, Alarms::default());
        q.run(0.2);
        assert_eq!(names(&q), names(&p));
    }

    /// Okienka nastawni maja te same klucze i napisy, a o ich swieceniu nie decyduje strona.
    #[test]
    fn nastawnia_ma_te_same_okienka() {
        let js = include_str!("../web/vr/sterownia/sygnaly.js");
        for a in &ALARMS {
            let at = js.find(&format!("['{}', '", a.key)).unwrap_or_else(|| panic!("brak okienka {}", a.key));
            let mut q = js[at..].split('\'').skip(3);
            assert_eq!(q.next().unwrap().replace("\\n", " "), a.name);
            assert!(q.next().unwrap().starts_with(", model, "), "{}", a.key);
        }
        assert_eq!(js.matches(", model, ").count(), COUNT);
    }
}
