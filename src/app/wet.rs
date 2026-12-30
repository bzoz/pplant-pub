//! Woda w podgrzewaczu, osuszaczu i turbinie: wskazniki po prawej, opis i przyciski awarii.

use super::*;
use crate::plant::{Ruin, Wet};

/// Od takich drgan [mm/s] turbina ma na rysunku czerwona etykiete.
pub(super) const ROUGH: f64 = 4.0;
/// Tyle procent wody w parze zniosa jeszcze dlugie lopatki, a tyle moze jej stac w podgrzewaczu.
const DAMP: f64 = 0.22;
const HIGH: f64 = 0.5;

/// Wiersze wskaznikow: numer opisu, nazwa, wartosc, kolumna wykresu, kolor i czy jest zle.
pub(super) fn rows(p: &Plant) -> impl Iterator<Item = (usize, &'static str, String, usize, Col, bool)> {
    let heater = (p.spec.heater > 0.0).then(|| (18, "Woda w podgrzewaczu", format!("{}%", num(Wet::gauge(p.wet.shell), 0)), 10, hex(0x4DA3FF), p.wet.shell > HIGH));
    let dryer = p.spec.split.then(|| (19, "Woda w parze za turbiną", format!("{}%", num(100.0 * p.dampness(), 0)), 11, hex(0x9FD3E8), p.dampness() > DAMP));
    heater.into_iter().chain(dryer)
}
/// Skad ta liczba.
pub(super) fn source(p: &Plant, topic: usize) -> (&'static str, String) {
    if topic == 18 {
        ("Para z upustu skrapla się na rurkach, a mała pompka zabiera skropliny. Lustro stoi, dopóki pompka nadąża", format!("{}: {} °C, {}: {} °C", tr("woda do reaktora"), num(p.feed_temp, 0), tr("przed podgrzewaczem"), num(p.regen.before, 0)))
    } else {
        ("Rozprężona para stygnie i zaczyna się skraplać. Osuszacz w połowie drogi zatrzymuje krople, dopóki ma dokąd je spuścić", format!("{}: {}%, {}: {} mm/s", tr("woda w osuszaczu"), num(Wet::gauge(p.wet.sump), 0), tr("drgania turbiny"), num(p.tremor(), 1)))
    }
}
/// Co sie dzieje z woda w turbinie. Na dyzurze usterke trzeba znalezc samemu, wiec opis mowi dopiero o tym, co slychac w calej hali.
pub(super) fn story(p: &Plant) -> Option<&'static str> {
    let w = &p.wet;
    let open = p.crew.is_none();
    Some(match w.ruin {
        Some((Ruin::Water, _)) => "Woda uderzyła w wirujące łopatki jak młot. Połamała je i zgięła wał, więc turbina nadaje się już tylko do wymiany. Rdzeń jest cały, a jego ciepło odbiera skraplacz przez obejście.",
        Some((Ruin::Speed, _)) => "Bez obciążenia para rozpędziła turbinę o połowę ponad normę, bo zawory szybkie się nie zamknęły. Siła odśrodkowa rozerwała wirnik, a w generatorze zapalił się wodór. Tak było w Salem w USA w 1991 roku. Rdzeń jest cały.",
        Some((Ruin::Blade, _)) => "Urwana łopatka przebiła kadłub. Wał bez niej bił tak mocno, że rozszczelnił generator i zapalił się wodór, którym się go chłodzi. Tak było w Narorze w Indiach w 1993 roku. Tam też rdzeń ocalał.",
        None if w.back > 0.5 => "Turbina drży coraz mocniej: z rury upustu wpada do niej woda. Łopatki uderzają w nią z prędkością pocisku.",
        None if p.tremor() > ROUGH => "Turbina drży coraz mocniej. Ostatnie łopatki są już starte przez krople i wał traci równowagę.",
        None if open && w.shell > 0.05 && !p.bleed => "Podgrzewacz jest zalany, ale zamknięty zawór nie wpuszcza wody do turbiny. Prądu jest trochę mniej, a turbina jest bezpieczna.",
        None if open && w.tube > 0.0 && w.shell > 0.05 => "W podgrzewaczu pękła rurka. Woda pod ciśnieniem reaktora tryska do pary i zalewa płaszcz szybciej, niż pompka ją zabiera. Gdy go wypełni, wróci rurą upustu do turbiny.",
        None if open && w.clog > 0.0 && w.slip > 0.02 => "Osuszacz jest pełny, bo zatkał się jego odpływ. Para porywa z niego krople i niesie je na łopatki turbiny niskoprężnej. Każda ściera odrobinę stali.",
        None if open && w.clog > 0.0 && w.sump < 1.0 => "Odpływ osuszacza jest zatkany. Dopóki pary jest mało, resztka odpływu wystarcza i łopatki dostają suchą parę.",
        None => return None,
    })
}

/// Przyciski awarii nowych czesci.
/// PWR ma ich najwiecej, wiec stoja tam w jednym wierszu, pod krotszymi nazwami.
pub(super) const FAULTS: [[&str; 2]; 2] = [["Zalany podgrzewacz", "Podgrzewacz"], ["Zatkany osuszacz", "Osuszacz"]];
/// Psuje rurki podgrzewacza (0) albo osuszacz (1), a za drugim razem naprawia.
pub(super) fn spoil(p: &mut Plant, n: usize) {
    let on = [p.wet.tube, p.wet.clog][n] > 0.0;
    *[&mut p.wet.tube, &mut p.wet.clog][n] = if on { 0.0 } else { [1.0, 0.75][n] };
    if !on { p.events.push((p.time, ["Pęka rurka w podgrzewaczu", "Zatyka się odpływ osuszacza"][n])) }
}
