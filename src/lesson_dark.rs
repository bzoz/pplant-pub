//! Brak pradu bez automatu: RBMK rozpedza sie i wybucha, a reaktor okretu przygasa sam.

use super::*;
use crate::plant::Source;

/// Reaktor, w ktorym para dodaje mocy.
fn land() -> Plan {
    Plan::preset(Fuel::Rbmk)
}
/// Maly PWR, w ktorym goraca woda odbiera moc.
fn sea() -> Plan {
    Plan::preset(Fuel::Sub)
}

/// Caly reaktor tego rodzaju pracuje i ma prad.
fn whole(a: &App, ship: bool) -> bool {
    plant(a, |p| p.scram.is_none() && !p.lost && !p.shattered && p.turbine_on) && a.run.as_ref().is_some_and(|r| r.plant.spec.ship == ship)
}
fn alone(p: &Plant) -> bool {
    p.lost && !p.auto
}
fn cells(p: &Plant) -> bool {
    p.backup.on[Source::Battery as usize]
}

fn steam(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Moc reaktora", mw(p.power())), ("Para w rdzeniu", percent(p.void)), ("Pręty wsunięte", percent(p.rods))]
}
fn record(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Pełna moc", mw(p.spec.rated)), ("Najwyższa moc", mw(p.peak)), ("Pręty wsunięte", percent(p.rods))]
}
fn heat(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Moc reaktora", mw(p.power())), ("Woda w reaktorze ma", deg(p.primary.t)), ("Pręty wsunięte", percent(p.rods))]
}
fn way(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Moc reaktora", mw(p.power())), ("Obroty turbiny", percent(p.speed)), ("Prędkość okrętu", format!("{} {}", num(p.knots, 1), tr("w.")))]
}

/// Kolejne ruchy od ciemnego okretu do krecacej sie sruby.
fn sail(r: &Run) -> (&'static str, &'static str) {
    let p = &r.plant;
    if p.lost { return ("Brak prądu", "Załoga naprawiła rozdzielnię. Przywróć prąd, a pompy ruszą.") }
    if !p.auto { return ("Automat", "Najpierw włącz automat. Przy rozruchu ma pilnować mocy.") }
    if r.paused { return ("1×", "Czas stoi.") }
    if p.scram.is_some() && p.rods >= 0.98 { return ("Skasuj SCRAM", "Pręty są na dole, a pompy pracują. Możesz zdjąć blokadę.") }
    if p.scram.is_some() { return ("", "Pręty jeszcze jadą w dół. Poczekaj chwilę.") }
    if !p.turbine_on { return ("Turbina", "Wpuść parę na turbinę.") }
    if p.in_step() { return ("Wał śruby", "Turbina ma pełne obroty. Połącz ją ze śrubą.") }
    let wait = if r.speed < 60.0 { "60×" } else { "" };
    if !p.grid { return (wait, "Turbina rozpędza się ok. dziesięciu minut. Poczekaj na pełne obroty.") }
    (wait, "Śruba już się kręci. Poczekaj, aż okręt nabierze prędkości.")
}

const HASTY: Need = (|p| p.scram.is_some(), "Reaktor jest już wyłączony, a tym razem mieliśmy zobaczyć, co zrobi sam. Zacznij ten kawałek od nowa.", "Od nowa");
const STOPPED: Need = (|p| !p.lost && !p.turbine_on, "Turbina już stoi, więc to nie będzie ta sama awaria. Zacznij ten kawałek od nowa.", "Od nowa");
const ALONE: Need = (|p| !p.auto, "Automat jest wyłączony, a tym razem ma pracować. Włącz go.", "Automat");
const NO_CELLS: Need = (|p| p.lost && !cells(p), "Akumulatory są wyłączone, więc nic nie dolewa wody do wytwornicy. Włącz je.", "Akumulatory");

pub const DARK: Course = Course {
    name: "Brak prądu: RBMK i okręt",
    about: "Pompy stają, a automat jest wyłączony. Zobacz, co każdy z dwóch reaktorów zrobi sam.",
    fuel: Fuel::Sub,
    given: Given::Less(land, &[]),
    calm: false,
    rough: true,
    steps: &[
        s("Uruchom elektrownię", "To RBMK, reaktor z grafitem. Pompy pchają wodę przez rury z paliwem i potrzebują do tego prądu. Zaraz go zabraknie.", Start).site(land),
        s("Wyłącz automat", "Przy braku prądu automat od razu robi SCRAM. W prawdziwej elektrowni nie wolno go wyłączać. My to zrobimy, żeby zobaczyć, jak zachowa się sam reaktor.", Do("Automat", |a| plant(a, |p| !p.auto))),
        s("Odetnij prąd", "Diesle potrzebują 12 sekund na rozruch. Zgadnij, co do tego czasu zrobi moc.", Do("Brak prądu", |a| plant(a, |p| p.lost))).hold(1).needs(&[HASTY, STOPPED]),
        s("Patrz na moc i parę", "Pompy zwalniają. Prętów nikt nie rusza.", Do("1×", |a| plant(a, |p| p.lost && p.shattered))).hold(2).show(steam).needs(&[HASTY]),
        s("Zobacz, co rozpędziło reaktor", "Woda płynęła coraz wolniej i zamieniała się w parę. W RBMK woda głównie łapie neutrony, bo zwalnia je grafit. Bez niej neutronów przybyło, a moc skoczyła sześciokrotnie. Diesle nie zdążyły.", Read).show(record).halt(),
        s("Zacznij od nowa", "Ta sama awaria, ale z automatem.", Do("Od nowa", |a| whole(a, false) && plant(a, |p| p.auto))).fresh(),
        s("Odetnij prąd z automatem", "Pręty ruszą od razu, ale do samego dołu jadą 18 sekund. Zgadnij, czy zdążą przed parą.", Do("Brak prądu", |a| plant(a, |p| p.lost && p.auto))).show(steam).needs(&[ALONE, HASTY, STOPPED]),
        s("Patrz na wyścig", "Pręty zabierają neutrony, a para ich dodaje.", Do("1×", |a| plant(a, |p| p.lost && !p.shattered && p.scram.is_some() && p.rods > 0.99))).show(steam),
        s("Zobacz, kto wygrał", "Po drodze moc na chwilę przestała spadać, bo pary było coraz więcej. Pręty jednak wygrały, bo ruszyły od razu.", Read).show(steam).halt(),
        s("Przejdź na okręt", "To mały PWR, który kręci śrubą. Grafitu tu nie ma. Neutrony zwalnia sama woda.", Do("Od nowa", |a| whole(a, true))).fresh().site(sea),
        s("Wyłącz automat na okręcie", "Znowu sprawdzimy, co reaktor zrobi sam.", Do("Automat", |a| plant(a, |p| !p.auto && p.scram.is_none()))).needs(&[HASTY]),
        s("Odetnij prąd na okręcie", "Pompa stanie tak samo jak przedtem. Zgadnij, czy ten reaktor też się rozpędzi.", Do("Brak prądu", |a| plant(a, alone))).hold(1).needs(&[HASTY, STOPPED]),
        s("Poczekaj pięć minut", "Patrz na moc, temperaturę wody i pręty.", Do("60×", |a| plant(a, |p| alone(p) && p.backup.cut > 300.0))).hold(2).show(heat).needs(&[HASTY]),
        s("Zobacz, co go przygasiło", "Pręty nie drgnęły, a moc spadła 30 razy. Woda ogrzała się i zrobiła się rzadsza, więc gorzej zwalnia neutrony. Wolne są potrzebne do reakcji.", Read).show(heat).halt(),
        s("Poczekaj, aż woda ostygnie", "Diesel milczy, bo 100 m pod wodą nie ma powietrza. Akumulatory sterują małą pompą na parę, która dolewa wody do wytwornicy. Zgadnij, czy reaktor zostanie wygaszony.", Do("60×", |a| plant(a, |p| alone(p) && (p.backup.cut > 400.0 && p.neutrons > 0.05 || p.backup.cut > 900.0 && p.neutrons > 0.025)))).show(heat).needs(&[HASTY, NO_CELLS]),
        s("Wyłącz go naprawdę", "Woda ostygła, znów dobrze zwalnia neutrony i moc rośnie. Gorąca woda tylko przyhamowała reakcję. Dopiero pręty ją wyłączą.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(heat).halt(),
        s("Rusz dalej", "Rdzeń jest bezpieczny, ale okręt stoi pod wodą. Uruchom wszystko po kolei i rozpędź go do 10 węzłów.", Try(|a| plant(a, |p| p.auto && p.grid && p.knots > 10.0))).show(way).guide(sail),
        s("Porównaj oba reaktory", "W grze RBMK bez automatu wybuchł po 12 sekundach. Okręt przetrwał to sam, ale stracił napęd na ponad 20 minut.", Read).show(way),
    ],
    end: "Zapytaj o każdy reaktor: co zrobi moc, gdy ubędzie wody? W PWR, BWR i na okręcie spada. W RBMK rosła. Próba w Czarnobylu miała sprawdzić właśnie to, czy zwalniająca turbina zasili pompy, zanim ruszą diesle. Po katastrofie w innych RBMK zmieniono paliwo i dodano pręty, żeby para dodawała mniej mocy.",
};
