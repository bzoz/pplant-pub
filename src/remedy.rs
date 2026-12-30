//! Co zrobic podczas awarii: jeden nastepny ruch, tak jak podpowiedzialby go doswiadczony operator.
//! Test `posluszny_operator` wykonuje te ruchy i sprawdza, ze naprawde ratuja rdzen.

use crate::plant::{Break, Circle, Plant, Source};

/// Ruch, ktory da sie wykonac na panelu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    Scram,
    Dump,
    /// Zawor na rurze parowej.
    Isolate,
    /// Zaciety zawor na stabilizatorze.
    Relief,
    Inject(bool),
    /// Obejscie turbiny otwarte recznie: chlodzi reaktor i zrzuca w nim cisnienie.
    Bypass,
    Pumps,
    Cool,
    Diesel,
    /// Zawor na upuscie turbiny, wylacznik turbiny i mniejsza moc: chronia turbine przed woda.
    Bleed,
    Turbine,
    Ease,
    /// Okret pod powierzchnie, zeby diesel mial powietrze.
    Rise,
    /// Nic nie trzeba robic, ale warto wiedziec, na co patrzec.
    Watch,
    Lost,
}

/// Czy awaria trwa i co teraz zrobic. `None` w zwyklej pracy.
pub fn remedy(p: &Plant) -> Option<(Move, &'static str)> {
    use Move::*;
    let k = p.spec;
    if k.engine.is_some() { return crate::plant::rocket::advice(p) }
    if k.magic || p.outage || p.starting { return None }
    if p.fire > 0.0 || p.holed > 0.0 {
        return Some((Lost, "Tego okrętu nie da się już uratować. Naciśnij Od nowa i spróbuj jeszcze raz."));
    }
    if !p.whole() && (p.shattered || p.lid[0] > 0.0 || p.fallen) {
        return Some((Lost, "Tego rdzenia nie da się już uratować. Naciśnij Od nowa i spróbuj zareagować wcześniej."));
    }
    let broken = p.tube || p.hole.is_some() || p.stuck && p.relief > 0.02 || p.lost;
    let wild = p.power() > 1.5 * k.rated || p.core.pulled.is_some();
    let on = p.neutrons > 0.1;
    if k.heavy && p.bath.jammed && !p.bath.open && p.scram.is_some() && on {
        return Some((Dump, "Pręty nie wpadły. Naciśnij Wylej moderator, a reakcja zgaśnie bez nich."));
    }
    if (broken || wild) && p.scram.is_none() {
        return Some((Scram, if p.tube { "Naciśnij SCRAM. Wyłączony reaktor potrzebuje dużo mniej wody, a dziury i tak nie zatkasz." } else { "Naciśnij SCRAM. Najpierw trzeba zatrzymać reakcję, a potem zadbać o wodę." }));
    }
    if k.gas.is_some() {
        return (p.leak > 0.05 || p.recirc < 0.05).then_some((Watch, "Nic nie musisz robić. Kule same oddadzą ciepło przez ścianę. Przyspiesz czas i patrz na najgorętszą kulę."));
    }
    if !broken && p.bare() < 0.02 { return soaked(p) }
    if k.open {
        if matches!(p.hole, Some(Break::Drain(_, h)) if h < k.core[1]) {
            return Some((Watch, "Dziura jest niżej niż czubek rdzenia, więc rdzeń będzie wystawał z wody. Reaktor ma pozostać wyłączony."));
        }
        return p.hole.is_some().then_some((Watch, "Rdzeń zostanie pod wodą, bo woda zatrzyma się powyżej niego. Reaktor ma tylko pozostać wyłączony."));
    }
    // Najpierw to, przez co ucieka woda.
    if p.stuck && p.relief > 0.02 && p.relief_ok && k.primary.is_some() {
        return Some((Relief, "Wyłącz Zawór bezpieczeństwa. Zaciął się otwarty i to nim ucieka woda."));
    }
    if p.guards && p.main_valve && !p.isolate && p.hole.is_some() {
        return Some((Isolate, "Kliknij na rysunku zawór na rurze parowej. Dziura jest za nim, więc zamknięty zawór ją odetnie."));
    }
    let off = !p.injection_ok && !(p.backup.spare && p.backup.spare_ok);
    // Brak sieci przy calych rurach: cieplo odbiera wytwornica, dopoki ma wode, wiec wtrysk jest zbedny.
    let calm = p.lost && !p.tube && p.hole.is_none() && !(p.stuck && p.relief > 0.02) && p.bare() < 0.02
        && k.primary.is_some_and(|l| p.primary.water > 0.8 * l.volume && !p.primary.boiling) && p.level() > 0.4 * k.level;
    if let Some(l) = k.primary {
        let c = &p.primary;
        // Mniejsze cisnienie to mniejszy wyciek i mocniejszy wtrysk. Automat otwiera obejscie tylko tyle, zeby cisnienie trzymac.
        let leaky = p.tube || matches!(p.hole, Some(Break::Loop(_)));
        let steam = leaky && !p.lost && !p.bypass_stuck && !p.severed() && p.back() < 0.6;
        // Zawor zamkniety bez powodu odcina parze droge do skraplacza.
        if leaky && !p.lost && !p.bypass_stuck && p.severed() && p.back() < 0.6 {
            return Some((Watch, "Otwórz na rysunku zawór na rurze parowej. Zamknięty odcina też obejście turbiny, a para musi zabrać ciepło do skraplacza."));
        }
        // Schlodzonemu reaktorowi wystarczy woda w rurach. Dolewanie do pelnego stabilizatora trzyma w nim cisnienie i wyciek.
        let short = p.bare() > 0.02 || c.void > 0.3 || c.water < 0.8 * l.volume && !(p.tube && steam);
        if steam && !(short && off) {
            if p.bypass_auto { return Some((Bypass, "Kliknij Obejście turbiny, żeby zabrać je automatowi. Przełącznik zgaśnie, a niżej pojawi się suwak: przesuń go do końca. Para zabierze ciepło, ciśnienie w reaktorze spadnie i wyciek osłabnie.")) }
            if p.bypass_set < 0.4 { return Some((Bypass, "Przesuń suwak Otwarcie obejścia do końca. Para zabierze ciepło, ciśnienie w reaktorze spadnie i wyciek osłabnie.")) }
        }
        // Sama rurka: wtrysk trzyma wysokie cisnienie i pcha przez nia wode.
        if p.tube && p.hole.is_none() && !(p.stuck && p.relief > 0.02) && !p.lost {
            if short && off { return Some((Inject(true), "Włącz Wtrysk awaryjny. W reaktorze jest już za mało wody.")) }
            if short { return Some((Watch, "Poczekaj, aż wtrysk uzupełni wodę w reaktorze.")) }
            if steam && !off && (c.p > 20.0 || c.boiling || c.void > 0.01) {
                return Some((Watch, "Dobrze. Teraz poczekaj, najlepiej przy 10×. Reaktor stygnie, a wtrysk go napełnia. Gdy zniknie para, czas zwolni, a ty od razu wyłącz wtrysk."));
            }
            if !off && (steam || c.p > p.vessel.s.p + 3.0) {
                return Some((Inject(false), "Wyłącz Wtrysk awaryjny. Reaktor jest pełny, a wtrysk już tylko pcha wodę przez pękniętą rurkę."));
            }
            if steam && c.p < 20.0 && c.p > p.vessel.s.p + 3.0 { return Some((Watch, "W stabilizatorze jest za dużo wody i to on trzyma ciśnienie. Nic więcej nie musisz robić. Przyspiesz czas: gdy woda z niego ubędzie, wyciek prawie ustanie.")) }
            if c.p > p.vessel.s.p + 3.0 { return Some((Watch, "Dobrze. Teraz poczekaj, najlepiej przy 60×. Ciśnienie w reaktorze spada, a gdy zrówna się z ciśnieniem w wytwornicy, wyciek prawie ustanie.")) }
            return Some((Watch, "Opanowane: po obu stronach rurki jest prawie to samo ciśnienie. Pilnuj tylko, żeby pompa dawała wodę do wytwornicy. Gdy woda w reaktorze zacznie znikać, włącz wtrysk."));
        }
    }
    if k.heavy && p.bath.heat > 1.0 && p.bare() > 0.3 && off && !p.dark { return Some((Inject(true), "Paliwo chłodzi teraz tylko moderator. Nie wylewaj go i włącz Wtrysk awaryjny.")) }
    // Bez pradu wtrysk i tak nie ruszy.
    if p.dark && p.backup.has(Source::Diesel) && !p.backup.on[Source::Diesel as usize] { return Some((Diesel, "Włącz Diesle. Bez prądu nie ruszy żadna pompa.")) }
    if p.dark && p.holed == 0.0 && !p.airy() && p.backup.ready(Source::Diesel) {
        if !p.rise { return Some((Rise, "Włącz Wynurzenie. Diesel ruszy dopiero tuż pod powierzchnią, bo głębiej nie ma powietrza.")) }
        return Some((Watch, "Okręt płynie w górę. Diesel ruszy, gdy maszt wystanie nad wodę."));
    }
    if off && calm && !p.dark { return Some((Watch, "Nic nie musisz włączać. Wytwornica odbiera ciepło, a mała pompa zasilana z diesla dolewa do niej wodę. Pilnuj, żeby wody w niej nie ubywało.")) }
    if off && !calm { return Some((Inject(true), "Włącz Wtrysk awaryjny. Paliwo grzeje jeszcze długo po wyłączeniu i cały czas trzeba mu dolewać wody.")) }
    if p.lost {
        if p.dark && p.backup.ready(Source::Diesel) { return Some((Watch, "Poczekaj chwilę. Diesle właśnie ruszają i zaraz dadzą prąd pompom wtrysku.")) }
        if p.dark && p.dc() { return Some((Watch, "Akumulatory wystarczą na kilka godzin. Przywróć sieć przyciskiem Brak prądu, zanim się rozładują.")) }
        if p.dark { return Some((Watch, "Nie ma czym dolać wody. Przywróć sieć przyciskiem Brak prądu, zanim odsłoni się rdzeń.")) }
        return Some((Watch, "Diesle zasilają wtrysk, więc rdzeń ma chłodzenie. Sprawdź, czy poziom wody się trzyma."));
    }
    // Wytwornica odbiera cieplo tylko wtedy, gdy ma wode.
    let still = |of: Circle| (0..p.pumps.len()).any(|n| p.pumps[n].of == of && !p.running(n));
    if still(Circle::Feed) && !matches!(p.hole, Some(Break::Water(_))) && k.primary.is_some() {
        return Some((Pumps, "Włącz pompę zasilającą. Wytwornica bez wody nie odbierze ciepła z reaktora."));
    }
    if p.cooling_ok && still(Circle::Cool) { return Some((Cool, "Włącz pompę chłodzącą, żeby skraplacz mógł odbierać parę.")) }
    if p.bare() > 0.02 {
        return Some((Watch, if p.injection > 0.0 { "Wtrysk dolewa wodę, a rdzeń jeszcze wystaje. Nie wyłączaj wtrysku, dopóki poziom nie wróci." } else if p.backup.lines.iter().any(|l| l.on) { "Rdzeń wystaje z wody, a zapas wody się skończył. Pompa wtrysku zasysa już tylko powietrze." } else { "Rdzeń wystaje z wody, a wtrysk nie płynie. Sprawdź, czy ma prąd." }));
    }
    // Wtrysk rusza i staje co chwile, wiec rada jest jedna.
    if p.hole.is_some() { return Some((Watch, "Opanowane. Zostaw wtrysk włączony. Sam rusza i staje, gdy trzeba dolać wody.")) }
    Some((Watch, if p.injection > 0.0 { "Wtrysk uzupełnia to, co ucieka. Zostaw go włączony i pilnuj, żeby rdzeń był pod wodą." } else { "Rdzeń ma wodę. Zostaw wtrysk gotowy: ruszy sam, gdy zacznie jej brakować." }))
}

/// Woda w turbinie: rdzeniowi nic nie grozi, ale turbina moze sie rozpasc.
fn soaked(p: &Plant) -> Option<(Move, &'static str)> {
    use Move::*;
    let w = &p.wet;
    Some(if w.ruin.is_some() {
        if p.scram.is_none() { (Scram, "Turbina jest zniszczona, a reaktor dalej grzeje. Naciśnij SCRAM.") } else { (Lost, "Tej turbiny nie da się już naprawić, ale rdzeń jest cały i ma wodę. Naciśnij Od nowa i spróbuj ją ochronić.") }
    } else if w.tube > 0.0 && w.shell > 0.05 && p.bleed && p.snapped.is_none() && p.turbine_on {
        if p.gate { (Bleed, "Kliknij na rysunku zawór na rurze upustu. Woda z podgrzewacza nie wróci wtedy do turbiny.") } else { (Turbine, "Wyłącz turbinę. Na rurze upustu nie ma zaworu, więc nic innego nie zatrzyma wody.") }
    } else if w.tube > 0.0 && w.shell > 0.05 {
        (Watch, "Opanowane: woda została w podgrzewaczu. Ten sam przycisk awarii naprawia rurkę. Potem otwórz zawór.")
    } else if w.clog > 0.05 && p.turbine_on && p.target > 0.3 {
        (Ease, "Zmniejsz moc zadaną do 25%. Przy małej ilości pary resztka odpływu zabiera całą wodę z osuszacza.")
    } else if w.clog > 0.0 {
        (Watch, "Łopatki są bezpieczne, dopóki pary jest mało. Ten sam przycisk awarii czyści odpływ osuszacza.")
    } else { return None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Fuel, Plan};
    use crate::plant::Trip;

    fn obey(p: &mut Plant, m: Move) {
        match m {
            Move::Scram => p.trip(Trip::Manual),
            Move::Dump => p.dump(),
            Move::Isolate => p.isolate = true,
            Move::Relief => p.relief_ok = false,
            Move::Bypass => (p.bypass_auto, p.bypass_set) = (false, 1.0),
            Move::Inject(on) => { p.injection_ok = on; if !on { p.backup.spare_ok = false } }
            Move::Pumps | Move::Cool => {
                let of = if m == Move::Pumps { Circle::Feed } else { Circle::Cool };
                if let Some(n) = (0..p.pumps.len()).find(|&n| p.pumps[n].of == of && !p.running(n)) { p.press(n) }
            }
            Move::Diesel => p.backup.on[Source::Diesel as usize] = true,
            Move::Bleed => p.bleed = false,
            Move::Turbine => p.stop_turbine("Turbina odcięta ręcznie"),
            Move::Ease => p.target = 0.25,
            Move::Rise => p.rise = true,
            Move::Watch | Move::Lost => {}
        }
    }

    /// Kazda awaria w kazdym reaktorze, a do tego wylaczony wtrysk: kto slucha podpowiedzi, ratuje rdzen.
    #[test]
    fn posluszny_operator() {
        const TWO: [Fuel; 3] = [Fuel::Pwr, Fuel::Heavy, Fuel::Sub];
        const ALL: [Fuel; 5] = [Fuel::Bwr, Fuel::Rbmk, Fuel::Pwr, Fuel::Heavy, Fuel::Sub];
        let faults: [(&str, &[Fuel], fn(&mut Plant, f64)); 7] = [
            ("rurka", &TWO, |p, _| p.tube = true),
            ("rura obiegu", &TWO, |p, b| p.hole = Some(Break::Loop(0.010 * b.max(0.05)))),
            ("rura parowa", &ALL, |p, b| p.hole = Some(Break::Steam(0.08 * b))),
            ("rura zasilajaca", &ALL, |p, b| { p.hole = Some(Break::Water(0.06 * b)); p.feed_on = false }),
            ("zawor", &TWO, |p, _| { p.stuck = true; p.relief = 1.0 }),
            ("zaciete prety", &[Fuel::Heavy], |p, _| { p.jam(); p.trip(Trip::Manual) }),
            ("brak pradu", &ALL, |p, _| p.blackout()),
        ];
        std::thread::scope(|t| for (name, list, fault) in faults { for &f in list { t.spawn(move || {
            for off in [false, true] {
                let mut p = Plan::preset(f).check().plant().unwrap();
                p.run(60.0);
                assert!(remedy(&p).is_none(), "{f:?}: podpowiedz w zwyklej pracy {:?}", remedy(&p));
                let big = p.spec.steam.max(1.0) / 2122.0;
                fault(&mut p, big);
                if off { p.injection_ok = false }
                let mut said = vec![];
                for _ in 0..if name == "rurka" { 120 } else { 60 } {
                    p.run(30.0);
                    if let Some((m, _)) = remedy(&p) { if said.last() != Some(&m) { said.push(m) } obey(&mut p, m) }
                }
                println!("{f:?} {name} wtrysk {}: {said:?} paliwo {:.0}, odkryte {:.2}, ucieklo {:.0} t", !off, p.dry, p.bare(), p.primary.lost / 1000.0);
                assert!(p.melted() == 0.0 && p.bare() < 0.3 && p.dry < 1200.0, "{f:?} {name} {off}: {said:?} {:.0} {:.2} {:?}", p.dry, p.bare(), p.events);
                // Kazdy ruch najwyzej raz, a miedzy nimi czekanie.
                let once = said.iter().enumerate().all(|(n, m)| *m == Move::Watch || !said[..n].contains(m));
                assert!(!said.is_empty() && once, "{f:?} {name}: podpowiedz sie waha {said:?}");
                // Bez obejscia z CANDU ucieka przez godzine 9 t zamiast 3 t.
                if name == "rurka" { assert!(said.contains(&Move::Bypass) && p.primary.lost < 0.05 * p.primary.water * 1000.0, "{f:?}: {:.0} kg", p.primary.lost) }
            }
        }); } });
    }

    /// Woda w podgrzewaczu i w osuszaczu: kto slucha rady, ratuje turbine, takze bez zaworu na upuscie.
    #[test]
    fn posluszny_operator_ratuje_turbine() {
        std::thread::scope(|t| for (fault, valve) in [("rurka", true), ("rurka", false), ("osuszacz", true)] { t.spawn(move || {
            let mut p = crate::order::large().check().plant().unwrap();
            assert!(p.gate);
            p.gate = valve;
            p.run(60.0);
            assert!(remedy(&p).is_none());
            if fault == "rurka" { p.wet.tube = 1.0 } else { p.wet.clog = 0.75 }
            let mut said = vec![];
            for _ in 0..90 {
                p.run(60.0);
                if let Some((m, _)) = remedy(&p) { if said.last() != Some(&m) { said.push(m) } obey(&mut p, m) }
            }
            println!("{fault} zawor {valve}: {said:?} {:?}", p.wet);
            let want = if fault == "osuszacz" { Move::Ease } else if valve { Move::Bleed } else { Move::Turbine };
            assert!(said[0] == want && said.len() == 2 && p.wet.ruin.is_none() && p.wet.worn < 0.3, "{said:?}");
        }); });
    }

    /// Bez sieci, z dieslem i wylaczonym wtryskiem cieplo odbiera wytwornica: rada nie kaze wlaczac wtrysku i rdzen naprawde to wytrzymuje.
    /// Gdy wody w wytwornicy zabraknie, rada znowu prosi o wtrysk.
    #[test]
    fn rada_w_pwr_bez_zbednego_wtrysku() {
        let mut p = Plan::preset(Fuel::Pwr).check().plant().unwrap();
        p.run(60.0);
        p.blackout();
        p.injection_ok = false;
        for hour in 0..24 {
            p.run(3600.0);
            let said = remedy(&p);
            assert!(said.is_some_and(|m| m.0 == Move::Watch), "{hour} h: {said:?}");
        }
        assert!(p.bare() == 0.0 && p.melted() == 0.0);
        p.vessel.m *= 0.1;
        p.run(1.0);
        assert_eq!(remedy(&p).unwrap().0, Move::Inject(true));
    }
}
