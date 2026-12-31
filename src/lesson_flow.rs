//! Lekcja o mocy BWR prowadzonej przeplywem: ta sama moc raz pompami, a raz pretami.

use super::*;

/// Najgoretsza komorka paliwa w rdzeniu.
fn hottest(p: &Plant) -> f64 {
    crate::lattice::most(&p.core.fuel)
}
fn part(p: &Plant) -> f64 {
    p.power() / p.spec.rated
}
fn flow(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Moc reaktora", percent(part(p))), ("Przepływ", percent(p.recirc)), ("Para w rdzeniu", percent(p.void)), ("Pręty wsunięte", percent(p.rods))]
}
fn heat(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Moc reaktora", percent(part(p))), ("Przepływ", percent(p.recirc)), ("Pręty wsunięte", percent(p.rods)), ("Najgorętsze paliwo", deg(hottest(p)))]
}
const PUMPS: Need = (|p| !p.recirc_on, "Pompy obiegowe stoją. Włącz je z powrotem.", "Pompa obiegowa");
const TURBINE: Need = (|p| !p.turbine_on, "Turbina stoi, a automat steruje przepływem tylko wtedy, gdy blok daje prąd miastu. Włącz ją z powrotem.", "Turbina");
const STREAM: Need = (|p| !p.by_flow, "Mocą sterują teraz pręty. Przełącz ją na przepływ.", "Przepływ");
/// Wsuniete prety przeplyw zostawia tam, gdzie sa, wiec pompy nie mialyby czego zmniejszac.
const DEEP: Need = (|p| p.rods > 0.33, "Pręty zdążyły się wsunąć i zasłaniają to, co robią pompy. Zacznij od nowa.", "Od nowa");
const HALF: Need = (|p| !(0.46..=0.54).contains(&p.target), "Do porównania potrzebna jest ta sama moc co przedtem: 50%.", "Moc zadana");

pub const FLOW: Course = Course {
    name: "Pręty czy przepływ",
    about: "W BWR moc mogą zmieniać pręty albo pompy. Sprawdź jedno i drugie, zanim przyda się to na dyżurze.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To BWR. Woda wrze w samym rdzeniu, a pompy obiegowe bez przerwy ją przez niego pchają.", Start),
        s("Przełącz moc na przepływ", "Na razie moc zmieniają pręty. Niech teraz robią to pompy: przepływ mówi, ile wody pchają przez rdzeń.", Do("Przepływ", |a| plant(a, |p| p.by_flow))).show(flow).needs(&[PUMPS, TURBINE]),
        s("Zmniejsz moc do 80%", "Miasto chce mniej prądu. Zgadnij, co się ruszy: pręty czy pompy.", Set("Moc zadana", |r| r.plant.target, [0.77, 0.80, 0.83])).show(flow).needs(&[PUMPS, TURBINE, STREAM]),
        s("Patrz na pompy", "Automat zwalnia pompy, a pręty stoją. Zobacz, czy pary w rdzeniu ubywa razem z mocą.", Do("10×", |a| plant(a, |p| part(p) < 0.825 && p.recirc < 0.65 && p.by_flow))).hold(1).show(flow).needs(&[PUMPS, TURBINE, STREAM, DEEP]),
        s("Wróć do pełnej mocy", "Wolniejsza woda nie nadąża wynosić pary, więc jest jej w rdzeniu więcej. Para spowalnia neutrony gorzej niż woda, a szybkie neutrony rzadziej rozbijają uran. Dlatego moc spadła. Teraz ustaw 100%.", Set("Moc zadana", |r| r.plant.target, [0.95, 1.0, 1.0])).show(flow).needs(&[PUMPS, TURBINE, STREAM]),
        s("Patrz, jak moc wraca", "Pompy przyspieszają i woda zabiera nadmiar pary. Pręty dalej stoją.", Do("10×", |a| plant(a, |p| part(p) > 0.97 && p.by_flow))).hold(1).show(flow).needs(&[PUMPS, TURBINE, STREAM]),
        s("Zejdź do połowy mocy", "Pełna moc wróciła, a prętów nikt nie ruszał. Teraz ustaw 50% i sprawdź, czy pompy poradzą sobie same.", Set("Moc zadana", |r| r.plant.target, [0.47, 0.50, 0.53])).show(heat).needs(&[PUMPS, TURBINE, STREAM]),
        s("Znajdź granicę", "Patrz, na ilu procentach zatrzyma się przepływ i co zrobią wtedy pręty.", Do("10×", |a| plant(a, |p| part(p) < 0.53 && p.recirc < 0.47 && p.rods > 0.4 && p.by_flow))).hold(1).show(heat).needs(&[PUMPS, TURBINE, STREAM]),
        s("Zrób to samo prętami", "Automat nie zwalnia pomp poniżej 45%. To wystarcza mniej więcej do 75% mocy, a niżej pomagają pręty. Najgorętsze paliwo nie ma teraz nawet 700 °C. Przełącz moc na same pręty.", Do("Pręty", |a| plant(a, |p| !p.by_flow))).show(heat).needs(&[PUMPS, TURBINE]),
        s("Patrz na najgorętsze paliwo", "Moc będzie ta sama, a pompy wrócą do pełnego przepływu. Zgadnij, co stanie się z paliwem.", Do("10×", |a| plant(a, |p| part(p) < 0.53 && p.recirc > 0.98 && hottest(p) > 1100.0))).hold(1).show(heat).needs(&[PUMPS, TURBINE, HALF]),
    ],
    end: "To dalej połowa mocy, a najgorętsze paliwo ma ponad 1100 °C, więcej niż przy pełnej. Pręty weszły głęboko od dołu i cała moc ścisnęła się u góry rdzenia. Dlatego zmniejszaj moc przepływem, a pompy zużyją też mniej prądu. Przełączaj na niego przy pełnej mocy, bo prętów, które już weszły, przepływ sam nie wyciągnie.",
};
