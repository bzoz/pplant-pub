//! Droga z powrotem do pracy: po naprawie i w rozruchu „Co się dzieje” mowi, co teraz nacisnac, a gdy trzeba czekac, to na co.

use super::*;
use crate::plant::Wires;

/// Ponizej tylu barow w skraplaczu turbina da sie uruchomic: tyle samo sprawdza `Plant::roll`.
const VOID: f64 = 0.3;

/// Czy nic sie teraz nie dzieje, co byloby wazniejsze od turbiny. Bez prozni obejscie jest zamkniete, wiec zawor bezpieczenstwa
/// pracuje az do jej powrotu i nie znaczy nic zlego.
fn calm(p: &Plant) -> bool {
    let k = p.spec;
    k.turbine && !k.magic && k.engine.is_none() && !p.outage && !p.lost && p.alone.is_none() && !p.isolate && p.closed <= 0.5
        && p.hole.is_none() && !p.tube && !p.ruptured && !p.exploded && !p.popped && !p.shattered && !p.fallen && p.melted() == 0.0 && p.bare() < 0.02
        && p.fire == 0.0 && p.holed == 0.0 && (p.relief <= 0.02 || p.back() > VOID && !p.stuck && !p.blow) && p.injection == 0.0 && !p.starved && !p.weak && !p.bath.jammed && !p.bath.open && !p.drained()
        && p.core.pulled.is_none() && p.power() < 1.5 * k.rated && p.recirc_on && p.wet.ruin.is_none() && wet::story(p).is_none()
        && (k.primary.is_none() || p.starting || p.level() > 0.15 * k.level)
}

/// Nastepny krok do sieci. Brak, gdy blok pracuje albo trwa cos wazniejszego.
pub(super) fn onward(p: &Plant) -> Option<String> {
    let k = p.spec;
    if p.grid || !calm(p) { return None }
    if let Some((_, at)) = p.scram {
        if p.rods < 0.98 { return None }
        if p.back() > VOID { return Some(tr("Reaktor stoi, a w skraplaczu nie ma próżni, więc para nie ma dokąd iść. Napraw skraplacz albo jego chłodzenie i poczekaj, aż ciśnienie w nim spadnie poniżej 30 kPa. Potem naciśnij Skasuj SCRAM.").into()) }
        // Ksenon rosnie przez pierwsze godziny, wiec zwlekanie utrudnia rozruch.
        let late = p.xenon > 1.05 && (1800.0..8.0 * 3600.0).contains(&(p.time - at));
        return Some(tr(if late { "Reaktor stoi, a ksenonu przybywa. Im dłużej czekasz, tym trudniej będzie ruszyć. Gdy przyczyna jest usunięta, naciśnij Skasuj SCRAM." }
            else { "Pręty są w rdzeniu i reakcja ustała, ale paliwo nadal grzeje, więc chłodzenie musi działać dalej. Gdy przyczyna jest usunięta, naciśnij Skasuj SCRAM." }).into());
    }
    if p.turbine_on {
        if !p.generator { return None }
        let full = p.in_step();
        return Some(match (full, k.ship) {
            (true, false) if p.wires == Wires::Down => tr("Turbina ma pełne obroty, ale linie są zerwane. Poczekaj z siecią, aż ktoś je naprawi.").into(),
            (true, false) => tr("Turbina ma pełne obroty i kręci się w rytmie sieci. Teraz włącz Sieć, a miasto dostanie prąd.").into(),
            (true, true) => tr("Turbina ma pełne obroty. Teraz włącz Wał śruby, a okręt ruszy.").into(),
            _ if p.speed > 1.0 => tr("Turbina kręci się za szybko. Poczekaj, aż zwolni do 100% obrotów.").into(),
            (_, ship) => format!("{} {}% {}", tr("Turbina się rozpędza i ma"), num((p.speed * 100.0).floor(), 0), tr(if ship { "obrotów. Poczekaj z wałem śruby, aż dojdzie do 100%. Od zera trwa to 10 minut." } else { "obrotów. Poczekaj z siecią, aż dojdzie do 100%. Od zera trwa to 10 minut." })),
        });
    }
    // Bez automatu tempo zalezy od gracza i mowi o nim pasek rozruchu.
    if p.starting && p.neutrons < 1.0e-4 {
        return p.auto.then(|| tr("Automat powoli wysuwa pręty, aż reakcja zacznie podtrzymywać się sama. Poczekaj, potrwa to kilkanaście minut. Turbina przyjdzie na koniec.").into());
    }
    let least = if p.starting { 0.97 } else { 0.8 } * k.pressure;
    if p.vessel.s.p < least {
        if p.starting && !p.auto { return None }
        return Some(format!("{} {} {}", tr("Turbina musi poczekać na parę. Włącz ją, gdy ciśnienie pary dojdzie do"), num(least.ceil(), 0), tr("bar. Teraz ma")) + &format!(" {}.", num(p.vessel.s.p.floor(), 0)));
    }
    if p.back() > VOID {
        return Some(format!("{} {} {}", tr("Turbina nie ruszy bez próżni. Poczekaj, aż ciśnienie w skraplaczu spadnie poniżej 30 kPa. Teraz ma"), num((p.back() * 100.0).ceil(), 0), tr("kPa. Jeśli nie spada, trzeba naprawić skraplacz albo jego chłodzenie.")));
    }
    Some(tr(if k.ship { "Turbina stoi, a para i próżnia są już gotowe. Włącz Turbinę, a przy 100% obrotów włącz Wał śruby." } else { "Turbina stoi, a para i próżnia są już gotowe. Włącz Turbinę, a przy 100% obrotów włącz Sieć." }).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plant(fuel: Fuel) -> Plant {
        let mut p = Plan::ready(fuel).check().plant().unwrap();
        p.run(20.0);
        p
    }
    fn says(p: &Plant, t: &str) {
        let s = onward(p).unwrap_or_default();
        assert!(s.contains(t), "{} po {} s: „{s}” zamiast „{t}”, {:?}", p.spec.name, p.time, p.events.last());
    }
    /// Robi tylko to, co kaze opis. Zwraca, ile razy cos nacisnal.
    fn obey(p: &mut Plant, hours: f64) -> usize {
        let mut n = 0;
        for _ in 0..(hours * 360.0) as usize {
            let t = onward(p).unwrap_or_default();
            let was = (p.scram.is_some(), p.turbine_on, p.grid);
            if t.contains("Skasuj SCRAM") { p.reset(); }
            if t.contains("Włącz Turbinę") { p.roll() }
            if t.contains("Teraz włącz") { p.sync() }
            let now = (p.scram.is_some(), p.turbine_on, p.grid);
            if now != was { n += 1 } else { assert!(!t.contains("łącz Turbinę,") && !t.contains("Teraz włącz"), "przycisk nic nie dal: {t} {:?}", p.events.last()) }
            if p.grid { break }
            p.run(10.0);
        }
        n
    }

    /// W czasie zwyklej pracy i awarii mowi dawny opis.
    #[test]
    fn w_pracy_i_w_awarii_milczy() {
        for fuel in [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy, Fuel::Pebble, Fuel::Sub] {
            let mut p = plant(fuel);
            assert_eq!(onward(&p), None, "{fuel:?}");
            p.blackout();
            p.run(30.0);
            assert_eq!(onward(&p), None, "{fuel:?} bez pradu");
        }
    }
    /// Turbina stanela: kto robi to, co mowi opis, wraca do sieci w kazdym reaktorze.
    #[test]
    fn po_zatrzymaniu_turbiny_prowadzi_do_sieci() {
        for fuel in [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy, Fuel::Pebble, Fuel::Sub] {
            let mut p = plant(fuel);
            p.stop_turbine("proba");
            p.run(5.0);
            let n = obey(&mut p, 12.0);
            assert!(p.grid && n >= 2, "{fuel:?}: {n} {:?} {:?}", onward(&p), p.events);
        }
    }
    /// Od SCRAM az do sieci.
    #[test]
    fn po_scram_prowadzi_do_sieci() {
        for fuel in [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk] {
            let mut p = plant(fuel);
            p.trip(Trip::Manual);
            p.run(60.0);
            says(&p, "Skasuj SCRAM");
            let n = obey(&mut p, 24.0);
            assert!(p.grid && n >= 3, "{fuel:?}: {n} {:?} {:?}", onward(&p), p.events);
        }
    }
    /// Kiedy czekac i na co: proznia, obroty, siec.
    #[test]
    fn mowi_na_co_czekac() {
        let mut p = plant(Fuel::Bwr);
        p.stop_turbine("proba");
        p.run(120.0);
        says(&p, "Włącz Turbinę, a przy 100% obrotów włącz Sieć");
        p.air = 0.4;
        says(&p, "nie ruszy bez próżni");
        p.roll();
        assert!(!p.turbine_on);
        // Bez prozni dluzej: cisnienie rosnie i reaktor sam sie wylacza.
        p.air_leak = true;
        p.run(80.0);
        says(&p, "a w skraplaczu nie ma próżni");
        p.air_leak = false;
        p.run(120.0);
        says(&p, "ale paliwo nadal grzeje");
        assert!(p.reset());
        for _ in 0..4000 { if onward(&p).is_some_and(|t| t.contains("Włącz Turbinę")) { break } p.run(10.0) }
        p.roll();
        p.run(5.0);
        says(&p, "Poczekaj z siecią");
        assert!(!p.in_step());
        p.run(600.0);
        says(&p, "Teraz włącz Sieć");
        p.sync();
        assert!(p.grid && onward(&p).is_none());
    }
    /// Rozruch od zimnego: najpierw prety, potem cisnienie, a turbina na koncu.
    #[test]
    fn rozruch_mowi_co_po_kolei() {
        let mut p = plant(Fuel::Bwr);
        p.cool_down();
        p.auto = true;
        p.run(10.0);
        says(&p, "Automat powoli wysuwa pręty");
        while p.neutrons < 1.0e-3 { p.run(10.0) }
        says(&p, "musi poczekać na parę");
        let n = obey(&mut p, 24.0);
        assert!(p.grid && n == 2, "{n} {:?}", p.events);
    }
    /// W lekcji prowadzi karta, a na ekranie poza nia widac nowy opis, takze na dyzurze.
    #[test]
    fn opis_jest_w_panelu() {
        let mut a = App::new();
        a.folder = std::env::temp_dir().join(format!("elektrownia-dalej-{}", std::process::id()));
        a.duty(1);
        a.run.as_mut().unwrap().plant.stop_turbine("proba");
        let i = Input { mouse: [-1.0e6; 2], ..Default::default() };
        for _ in 0..3 { a.frame(&i, 1600.0, 900.0, 0.016); }
        assert!(a.happening().contains("Włącz Turbinę"), "{}", a.happening());
        a.lesson = Some(crate::lesson::Lesson::new(0));
        assert!(!a.happening().contains("Włącz Turbinę"));
    }
}
