//! Lekcje programowania: najpierw jedna liczba, potem program, ktory sam prowadzi moc za miastem.

use super::*;

/// Same dwie linie, od ktorych wszystko sie zaczyna.
const ONE: [&str; 2] = ["def krok(e):\n    e.moc_zadana = 1", "def step(e):\n    e.target = 1"];
const SIXTY: [&str; 2] = ["def krok(e):\n    e.moc_zadana = 0.6", "def step(e):\n    e.target = 0.6"];
const ASKS: [&str; 2] = [
    "def krok(e):\n    chce = e.zapotrzebowanie\n    print(chce)\n    e.moc_zadana = 1",
    "def step(e):\n    wants = e.demand\n    print(wants)\n    e.target = 1",
];
const HEEDS: [&str; 2] = [
    "def krok(e):\n    chce = e.zapotrzebowanie\n    print(chce)\n    e.moc_zadana = chce / e.pelna_moc",
    "def step(e):\n    wants = e.demand\n    print(wants)\n    e.target = wants / e.full_power",
];
const COUNTS: [&str; 2] = [
    "def krok(e):\n    chce = e.zapotrzebowanie\n    print(chce)\n    brak = chce - e.moc\n    print(brak)\n    e.moc_zadana = chce / e.pelna_moc",
    "def step(e):\n    wants = e.demand\n    print(wants)\n    missing = wants - e.power\n    print(missing)\n    e.target = wants / e.full_power",
];

fn rods(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc zadana", percent(r.plant.target)), ("Pręty wsunięte", percent(r.plant.rods)), ("Prąd do sieci", mw(r.plant.electric))]
}
fn city(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Miasto chce", mw(r.plant.wanted.unwrap_or(r.plant.full))), ("Dajesz", mw(r.plant.electric)), ("Moc zadana", percent(r.plant.target))]
}
/// Program trzyma taka moc, czegokolwiek chce miasto.
fn keeps(d: &Dry, share: f64) -> bool {
    !d.sways && d.gives[..2].iter().all(|v| (v - share).abs() < 0.06)
}
fn heeds(d: &Dry) -> bool {
    !d.sways && (d.gives[0] - 0.5).abs() < SLACK && (d.gives[1] - 0.8).abs() < SLACK
}
fn mends(d: &Dry) -> bool {
    heeds(d) && (d.gives[2] - 0.55).abs() < SLACK
}
/// Reaktor nadazyl za nastawa i juz sie nie waha.
fn settled(p: &Plant) -> bool {
    (p.power() / p.spec.rated - p.target).abs() < 0.03
}
/// Miasto juz zasnelo i dostaje tyle, ile chce.
fn served(p: &Plant) -> bool {
    p.wanted.is_some_and(|w| w < 0.56 * p.full && (p.electric - w).abs() < SLACK * p.full) && settled(p)
}
fn flown(a: &App) -> Option<&Dry> {
    a.lesson.as_ref().map(|l| &l.dry[1])
}
/// Zawor obejscia przestaje sie domykac. Po „Od nowa” od razu jest noc, zeby pradu dalo sie jeszcze dolozyc.
fn leak(r: &mut Run) {
    r.plant.seep = 0.12;
    r.plant.time = r.plant.time.max(4.0 * 3600.0);
}

pub const FIRST: Course = Course {
    name: "Pierwszy program",
    about: "Dwie linie w Pythonie ustawiają moc reaktora. Zmień jedną liczbę i patrz na pręty.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To BWR. Zwykle moc ustawiasz suwakiem. W tej lekcji robi to za ciebie program, czyli lista poleceń.", Start).code(&ONE),
        s("Otwórz program", "Program ma własną stronę, obok reguł automatyki.", Do("Program", |a| a.rules && a.program)),
        s("Przeczytaj dwie linie", "Gra wykonuje ten program co sekundę. Literka e to twoja elektrownia. Druga linia ustawia jej moc: 1 to 100%, a 0.5 to połowa.", Read),
        s("Zmień liczbę", "Chcemy 60% mocy. Ułamek zapisuje się tu z kropką, a nie z przecinkiem.", Write("Zamień 1 na 0.6", |a| a.lesson.as_ref().is_some_and(|l| keeps(&l.dry[0], 0.6)))),
        s("Uruchom zmiany", "Nowa liczba jeszcze nie działa. Gdy piszesz, czas stoi, więc nie musisz się spieszyć. Ruszy, gdy uruchomisz zmiany.", Fly("Zamień 1 na 0.6", |d| keeps(d, 0.6))),
        s("Wróć do rysunku", "Program steruje dalej, także gdy jego strona jest zamknięta. Zamknij ją, żeby zobaczyć pręty.", Do("Zamknij", |a| !a.rules)).hold(1).show(rods),
        s("Patrz na pręty", "Program prosi o 60%. Automat wsuwa pręty, aż reaktor tyle da.", Do("10×", |a| plant(a, |p| p.target < 0.7 && settled(p) && p.electric < 0.7 * p.full))).hold(2).show(rods),
        s("Zrób błąd", "Każdy, kto programuje, robi błędy. Zrób teraz jeden specjalnie i zobacz, co się stanie.", Write("Skasuj dwukropek na końcu pierwszej linii", |a| a.desk.fault().is_some())).code(&SIXTY),
        s("Popraw błąd", "Linia z błędem jest czerwona, a pod kodem jest jej numer i rada. Czas stoi, więc możesz szukać spokojnie. Gdy się pogubisz, naciśnij Kod z lekcji.", Write("Popraw czerwoną linię", |a| a.desk.fault().is_none())),
        s("Podnieś moc", "Teraz ustaw 90%. Pamiętaj, że sama zmiana tekstu jeszcze niczego nie rusza.", Fly("Zamień 0.6 na 0.9", |d| keeps(d, 0.9))),
        s("Patrz, jak moc rośnie", "Teraz automat wysuwa pręty.", Do("10×", |a| plant(a, |p| p.electric > 0.84 * p.full && settled(p)))).hold(1).show(rods),
    ],
    end: "Tak pracuje się z programem: zmieniasz tekst, uruchamiasz go i patrzysz, co zrobiła elektrownia. Gdy złapiesz suwak mocy, program się wyłączy i sterujesz sam. W następnej lekcji program sam zapyta, ile prądu chce miasto.",
};

pub const CITY: Course = Course {
    name: "Za miastem",
    about: "Miasto chce raz więcej prądu, raz mniej. Napisz program, który sam za nim nadąży.",
    fuel: Fuel::Bwr,
    given: Given::Evening,
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To ten sam BWR. Program trzyma w nim cały czas 100% mocy.", Start).code(&ONE),
        s("Porównaj dwie liczby", "Jest wieczór i miasto chce coraz mniej prądu, a ty dalej dajesz wszystko. Nadmiaru nikt nie potrzebuje. Niech program sam sprawdza, ile trzeba.", Read).show(city),
        s("Zapytaj miasto", "Zmienna to nazwa, pod którą program pamięta liczbę. Nowa zmienna zapamięta, ile chce miasto, a print wypisze ją pod kodem.", Fly("Za dwukropkiem naciśnij Enter i dopisz:\nchce = e.zapotrzebowanie\nprint(chce)", |d| d.asks))
            .advice(|_| Some(("Program działa, ale nie wypisuje, ile chce miasto. Sprawdź obie nowe linie.", "Kod"))),
        s("Zamień megawaty na część", "Pod kodem widać, ile megawatów chce miasto. Moc zadana jest jednak częścią całości, od 0 do 1. Podziel więc przez pełną moc. Kreska / to dzielenie.", Fly("W ostatniej linii zamień 1 na:\nchce / e.pelna_moc", heeds)).advice(ratio).code(&ASKS).show(city),
        s("Patrz, jak moc idzie za miastem", "Miasto zasypia, a program co sekundę liczy od nowa. Możesz zamknąć stronę i zobaczyć to na wykresie.", Do("60×", |a| plant(a, served))).hold(1).show(city)
            .advice(|a| late(a, "Moc nie trafia w to, czego chce miasto. Sprawdź działanie w ostatniej linii.")),
        Step { crew: Some(leak), ..s("Zobacz, że prądu brakuje", "Zawór obejścia właśnie przestał się domykać i część pary omija turbinę. Program prosi o tyle samo mocy, a prądu jest za mało.", Read).fresh().show(city) },
        s("Policz, ile brakuje", "Program może to sam zauważyć. Od tego, czego chce miasto, odejmij to, co naprawdę daje turbina.", Fly("Nad ostatnią linią dopisz:\nbrak = chce - e.moc\nprint(brak)", |d| d.lacks)).code(&HEEDS).show(city)
            .advice(|_| Some(("Program działa, ale nie wypisuje, ile brakuje. To chce - e.moc.", "Kod"))),
        s("Dodawaj po trochu", "Znak += dodaje do tego, co już jest. Co sekundę dołóż jedną setną braku. Moc będzie rosła, aż brak zniknie.", Fly("Zamień całą ostatnią linię na:\ne.moc_zadana += 0.01 * brak / e.pelna_moc", mends)).advice(mending).code(&COUNTS).show(city),
        s("Patrz, jak brak znika", "Im mniej brakuje, tym mniej program dodaje.", Do("10×", |a| plant(a, |p| served(p) && p.seep > 0.0))).hold(1).show(city)
            .advice(|a| late(a, WILD)),
        s("Zobacz, co zrobił program", "Miasto ma cały swój prąd, choć zawór dalej przecieka. Reaktor musi za to grzać mocniej. Program wyrównał stratę, ale zaworu nie naprawił.", Read).show(city),
    ],
    end: "Mierz, porównaj, popraw: tak działa też termostat w domu i tempomat w samochodzie. Na zwykłym dyżurze gotowy program „Szuka usterki” robi to samo i pisze, dokąd wysłać ekipę. Znajdziesz go na stronie Program.",
};

const WILD: &str = "Moc skacze w górę i w dół, bo poprawka jest za duża. Dodawaj 0.01 * brak / e.pelna_moc.";
fn ratio(a: &App) -> Option<(&'static str, &'static str)> {
    let full = flown(a)?.gives[..2].iter().all(|v| *v > 0.97);
    Some((if full { "Wyszło więcej niż cała moc, bo chce jest w megawatach. Podziel je przez e.pelna_moc." } else { "Moc nie trafia w to, czego chce miasto. Podziel chce przez e.pelna_moc." }, "Kod"))
}
fn mending(a: &App) -> Option<(&'static str, &'static str)> {
    let d = flown(a)?;
    Some((if d.sways {
        WILD
    } else if !heeds(d) {
        "Teraz moc ucieka od tego, czego chce miasto. Dodawaj brak, czyli chce - e.moc."
    } else if d.gives[2] > 0.55 * WEAK + 0.01 {
        "Brakuje już mniej, ale dalej brakuje. Dodawaj przez += do tego, co już jest."
    } else {
        "Program zna brak, ale jeszcze nie dodaje go do mocy."
    }, "Kod"))
}
/// Rada dopiero wtedy, gdy na skutek czeka sie dluzej niz zwykle.
fn late(a: &App, t: &'static str) -> Option<(&'static str, &'static str)> {
    (a.lesson.as_ref()?.waited > 45.0).then_some((t, "Kod"))
}
