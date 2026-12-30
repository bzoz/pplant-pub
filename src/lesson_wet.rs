//! Lekcje o wodzie w turbinie: peknieta rurka podgrzewacza i zatkany osuszacz. Obie pokazuja tez, co sie dzieje, gdy nikt nic nie zrobi.

use super::heater::{warm, TAP};
use super::shifts::{duty, mended, sent};
use super::*;
use crate::plant::Wet;
use crate::shift::Place as Spot;

const GONE: Need = (|p| p.wet.ruin.is_some(), "Turbina już się rozpadła. Zacznij ten kawałek od nowa i działaj szybciej.", "Od nowa");
const STOPPED: Need = (|p| p.scram.is_some(), "Reaktor się wyłączył, więc nie ma pary. Zacznij ten kawałek od nowa.", "Od nowa");
const STILL: Need = (|p| !p.turbine_on && p.wet.ruin.is_none(), "Turbina stoi, a chcemy zobaczyć, co się w niej dzieje. Włącz ją z powrotem.", "Turbina");
const SHUT: Need = (|p| !p.bleed, "Zawór na rurze upustu jest zamknięty. Najpierw zobaczmy, co się stanie bez niego, więc go otwórz.", TAP);
const OPEN: Need = (|p| p.bleed, "Zawór jest znowu otwarty i woda płynie do turbiny. Zamknij go.", TAP);

fn level(v: f64) -> String {
    format!("{}%", num(Wet::gauge(v), 0))
}
fn shakes(p: &Plant) -> String {
    format!("{} mm/s", num(p.tremor(), 0))
}
fn flood(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Woda w podgrzewaczu", level(p.wet.shell)), ("Woda do reaktora", deg(p.feed_temp)), ("Drgania turbiny", shakes(p)), ("Moc generatora", mw(p.electric))]
}
fn whole(p: &Plant) -> bool {
    p.wet.ruin.is_none() && p.scram.is_none() && p.wet.hits.max(p.wet.worn) < 0.01
}

pub const FLOODED: Course = Course {
    name: "Zalany podgrzewacz",
    about: "Pęknie cienka rurka, a zniszczyć może całą turbinę. Zobacz jak, a potem ją uratuj.",
    fuel: Fuel::Bwr,
    given: Given::Ready(warm),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Ma podgrzewacz wody i zawór na rurze upustu, którą płynie do niego para.", Start),
        s("Znajdź wodę w podgrzewaczu", "Para skrapla się tu na rurkach, a mała pompka zabiera skropliny. Wskaźnik stoi wtedy na 20%.", Do("Woda w podgrzewaczu", |a| a.topic == 18)),
        Step { crew: Some(|r| r.plant.wet.tube = 1.0), ..s("Patrz, jak przybywa wody", "Pękła rurka. Woda w rurkach ma większe ciśnienie niż w reaktorze, a para wokół nich kilka razy mniejsze. Tryska więc i przecina następne rurki. Pompka nie nadąża.", Do("60×", |a| plant(a, |p| p.wet.shell > 0.6))) }.show(flood).needs(&[GONE, STOPPED, STILL, SHUT]),
        s("Patrz na rurę upustu", "Gdy podgrzewacz się wypełni, woda pójdzie w górę rurą, którą zwykle płynie w dół para. Na jej końcu jest turbina.", Do("60×", |a| plant(a, |p| p.wet.back > 1.0))).show(flood).needs(&[GONE, STOPPED, STILL, SHUT]),
        // Od pierwszych kropel mija dobry kwadrans, wiec lekcja zaczyna, gdy lopatki sa juz nadgryzione.
        Step { crew: Some(|r| r.plant.wet.hits = r.plant.wet.hits.max(0.45)), ..s("Posłuchaj turbiny", "Końce łopatek pędzą tak szybko jak pocisk z pistoletu. Przy takiej prędkości woda jest dla nich twarda jak mur. Wał drży coraz mocniej.", Do("60×", |a| plant(a, |p| p.wet.ruin.is_some()))) }.show(flood).needs(&[STOPPED, STILL, SHUT]),
        s("Obejrzyj szkody", "Łopatki są połamane, a wał zgięty. Rdzeń jest cały, bo jego ciepło odbiera skraplacz przez obejście turbiny. Ale na nową turbinę czeka się ponad rok.", Read).show(flood),
        s("Zacznij od nowa", "Ta sama rurka pęknie jeszcze raz. Tym razem możesz coś zrobić.", Do("Od nowa", |a| plant(a, |p| whole(p) && p.wet.shell < 0.1))).fresh(),
        Step { crew: Some(|r| (r.plant.wet.tube, r.plant.wet.shell) = (1.0, 0.3)), ..s("Uratuj turbinę", "Wody w podgrzewaczu już przybywa i pompki nie przyspieszysz. Jednym kliknięciem odetnij drogę, którą woda dostaje się do turbiny.", Try(|a| plant(a, |p| !p.bleed && p.wet.ruin.is_none()))) }
            .hint(TAP, "Woda wraca do turbiny rurą upustu. Zamknij zawór na tej rurze.").show(flood).needs(&[GONE, STOPPED, STILL]),
        s("Sprawdź, czy to wystarczy", "Podgrzewacz i tak się wypełni. Zobacz, czy turbina zadrży.", Do("60×", |a| plant(a, |p| !p.bleed && p.wet.shell >= 1.0 && p.wet.back < 0.5))).hold(1).show(flood).needs(&[GONE, STOPPED, STILL, OPEN]),
        s("Policz, ile to kosztuje", "Podgrzewacz jest pełny, a turbina kręci się spokojnie. Woda do reaktora nie jest już podgrzewana, więc prądu jest trochę mniej. To mała cena za całą turbinę.", Read).show(flood).needs(&[GONE, OPEN]),
    ],
    end: "Na dyżurze sam zawór nie wystarczy: wyślij ekipę do rurek podgrzewacza, żeby zatkała te pęknięte. W prawdziwych elektrowniach taki zawór zamyka się sam, gdy wody jest za dużo. U ciebie może to robić program: niech patrzy na e.woda_w_podgrzewaczu i ustawi e.upust = False.",
};

/// BWR z turbina niskoprezna. Miasto caly czas chce calej mocy, a odplyw osuszacza zatyka sie juz od jakiegos czasu.
fn staged() -> Plan {
    Plan::staged(Fuel::Bwr)
}
fn post(p: &mut Plant) -> Shift {
    let mut d = Shift::drill(p.electric, Spot::Cooling);
    (d.fault, d.from, d.list, d.load) = (Spot::Dryer, p.time - 1.8 * 3600.0, Spot::list(&p.spec), vec![1.0; 25]);
    d
}
/// Odplyw jest zatkany od wielu godzin, wiec lopatki sa juz zuzyte.
fn old(r: &mut Run, worn: f64) {
    if let Some(d) = &mut r.shift { d.from = r.plant.time - 4.0 * 3600.0 }
    let w = &mut r.plant.wet;
    if w.worn < worn { (w.clog, w.sump, w.slip, w.worn) = (0.75, 1.0, 0.65, worn) }
}
fn drops(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Woda w parze za turbiną", percent(p.dampness())), ("Woda w osuszaczu", level(p.wet.sump)), ("Drgania turbiny", shakes(p)), ("Moc generatora", mw(p.electric))]
}
/// Ekipa pojechala nie tam: dlaczego to nie to miejsce.
fn astray(a: &App) -> Option<(&'static str, &'static str)> {
    let r = a.run.as_ref()?;
    let why = match r.shift.as_ref()?.team?.0 {
        Spot::Dryer => return None,
        Spot::Cooling => "Gdy słabnie ta pompa, w skraplaczu rośnie ciśnienie. A ono stoi w miejscu. Poczekaj na ekipę i wybierz inne miejsce.",
        Spot::Bypass => "Przez nieszczelne obejście ucieka para, ale ta w turbinie nie robi się od tego bardziej mokra. Poczekaj na ekipę i wybierz inne miejsce.",
        _ => "Stamtąd nie weźmie się woda w parze za turbiną. Poczekaj na ekipę i wybierz inne miejsce.",
    };
    Some((why, if r.speed < 60.0 || r.paused { "60×" } else { "" }))
}

pub const SOAKED: Course = Course {
    name: "Mokra para",
    about: "Krople wody potrafią zetrzeć stal. Znajdź usterkę, zanim z turbiny wyleci łopatka.",
    fuel: Fuel::Bwr,
    given: Given::Watch(staged, post),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Zaczynasz dyżur przy dwóch turbinach na jednym wale. Coś już się psuje, ale żadna lampka się nie świeci.", Start),
        s("Znajdź wodę w parze", "Para w turbinie stygnie i robią się w niej krople. Osuszacz między turbinami zatrzymuje ich większość.", Do("Woda w parze za turbiną", |a| a.topic == 19)),
        s("Patrz, co się zmienia", "Miasto cały czas chce tyle samo, więc wszystko powinno stać w miejscu. Sprawdź, czy naprawdę stoi.", Do("60×", |a| duty(a, |d, p| p.dampness() > 0.23 || d.fixed.is_some()))).show(drops).needs(&[GONE, STOPPED, STILL]),
        s("Znajdź usterkę", "Para jest coraz bardziej mokra, a prądu powoli ubywa. Ciśnienie w skraplaczu się nie zmieniło. Wyślij ekipę we właściwe miejsce.", Try(|a| sent(a, Spot::Dryer))).advice(astray)
            .hint("Osuszacz turbiny", "Osuszacz jest pełny, bo zatkał się jego odpływ. Para porywa z niego krople i niesie je na łopatki.").show(drops).needs(&[GONE, STOPPED, STILL]),
        s("Poczekaj na ekipę", "Łopatki wytrzymają jeszcze kilka godzin, więc zdążysz.", Do("60×", mended)).hold(1).show(drops).needs(&[GONE, STOPPED, STILL]),
        s("Patrz, jak para wysycha", "Odpływ jest czysty i osuszacz się opróżnia.", Do("60×", |a| plant(a, |p| p.dampness() < 0.195 && p.wet.clog == 0.0))).show(drops).needs(&[GONE, STOPPED, STILL]),
        s("Zacznij następny dyżur", "Ta sama usterka, ale tym razem ekipa jest daleko.", Do("Od nowa", |a| plant(a, whole))).fresh(),
        Step { crew: Some(|r| old(r, 0.6)), ..s("Osusz parę bez ekipy", "Odpływ przepuszcza już tylko odrobinę wody. Mniej pary to mniej kropel. Zmniejsz moc do 25%.", Set("Moc zadana", |r| r.plant.target, [0.2, 0.25, 0.28])) }.show(drops).needs(&[GONE, STOPPED, STILL]),
        s("Patrz na parę", "Reaktor schodzi z mocą. Zobacz, kiedy resztka odpływu zacznie nadążać.", Do("60×", |a| plant(a, |p| p.wet.slip < 0.01 && p.power() < 0.35 * p.spec.rated))).hold(1).show(drops).needs(&[GONE, STOPPED, STILL]),
        s("Policz, co wybierasz", "Łopatki są bezpieczne, ale miasto dostaje mało prądu. Tak kupuje się czas dla ekipy. To, co krople już starły, nie odrośnie.", Read).show(drops).needs(&[GONE]),
        s("Zacznij jeszcze raz", "A teraz zobacz, co się dzieje, gdy nikt nie patrzy na wskaźniki.", Do("Od nowa", |a| plant(a, whole))).fresh(),
        Step { crew: Some(|r| old(r, 0.92)), ..s("Czekaj i słuchaj", "Osuszacz jest pełny od wielu godzin. Ostatnie, najdłuższe łopatki są już cienkie, a wał drży.", Do("60×", |a| plant(a, |p| p.wet.ruin.is_some()))) }.show(drops).needs(&[STOPPED, STILL]),
        s("Zobacz, skąd ten ogień", "Urwana łopatka przebiła kadłub. Wał bez niej bił tak mocno, że rozszczelnił generator. Chłodzi się go wodorem, a wodór się zapalił.", Read).show(drops),
    ],
    end: "W 1993 roku w Narorze w Indiach urwały się dwie łopatki, bo pękły ze zmęczenia. Zapalił się wodór i olej, a pożar odciął prąd na 17 godzin. Rdzeń ocalał, bo załoga od razu wyłączyła reaktor, a wodę do chłodzenia podały pompy strażackie z własnymi silnikami. Na dyżurze patrz więc nie tylko na prąd, ale też na to, jak kręci się turbina.",
};
