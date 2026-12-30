//! Lekcje programowania: najpierw jedna liczba, potem program, ktory sam prowadzi moc za miastem,
//! pilnuje skraplacza, a na koniec rozpoznaje usterke i wzywa ekipe.

use super::*;
use crate::pilot::{show, Crew};
use crate::plant::Circle;
use crate::shift::Place as Spot;

/// Same dwie linie, od ktorych wszystko sie zaczyna.
pub(super) const ONE: [&str; 2] = ["def krok(e):\n    e.moc_zadana = 1", "def step(e):\n    e.target = 1"];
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
    vec![("Moc zadana", percent(r.plant.target)), ("Pręty wsunięte", percent(r.plant.rods)), ("Moc generatora", mw(r.plant.electric))]
}
pub(super) fn city(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Miasto chce", mw(r.plant.wanted.unwrap_or(r.plant.full))), ("Dajesz", mw(r.plant.electric)), ("Moc zadana", percent(r.plant.target))]
}
/// Program trzyma taka moc, czegokolwiek chce miasto.
fn keeps(d: &Dry, share: f64) -> bool {
    !d.sways && d.gives[..2].iter().all(|v| (v - share).abs() < 0.06)
}
pub(super) fn heeds(d: &Dry) -> bool {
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
pub(super) fn flown(a: &App) -> Option<&Dry> {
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

// ---------------------------------------------------------------- lekcje o if

const LOOKS: [&str; 2] = ["def krok(e):\n    print(round(e.proznia))", "def step(e):\n    print(round(e.vacuum))"];
const STARTS: [&str; 2] = [
    "def krok(e):\n    print(round(e.proznia))\n    if e.proznia > 20:\n        e.pompa_chlodzaca = True",
    "def step(e):\n    print(round(e.vacuum))\n    if e.vacuum > 20:\n        e.cooling_pump = True",
];
const EASES: [&str; 2] = [
    "def krok(e):\n    print(round(e.proznia))\n    if e.proznia > 20:\n        e.pompa_chlodzaca = True\n        e.moc_zadana = 0.7",
    "def step(e):\n    print(round(e.vacuum))\n    if e.vacuum > 20:\n        e.cooling_pump = True\n        e.target = 0.7",
];
const FOLLOWS: [&str; 2] = [
    "def krok(e):\n    brak = e.zapotrzebowanie - e.moc\n    print(round(brak))\n    e.moc_zadana = e.zapotrzebowanie / e.pelna_moc",
    "def step(e):\n    missing = e.demand - e.power\n    print(round(missing))\n    e.target = e.demand / e.full_power",
];
/// Nazwy miejsc maja polskie litery, wiec te programy sa w plikach obok gotowych.
const SENDS: [&str; 2] = [include_str!("../assets/programy/lekcja_pompa.py"), include_str!("../assets/programy/lekcja_pompa_en.py")];
const ONCE: [&str; 2] = [include_str!("../assets/programy/lekcja_raz.py"), include_str!("../assets/programy/lekcja_raz_en.py")];

/// Skraplacz przy pelnej mocy i przy 80% [kPa].
const FULL: f64 = 11.7;
const PART: f64 = 9.0;
/// Przy nizszym progu if odzywa sie takze w zdrowym skraplaczu, bo przy powrocie do pelnej mocy bywa w nim troche ponad 12 [kPa].
const EARLY: f64 = 12.3;
/// Pompa rozpedza sie kilka sekund, wiec przy wyzszym progu turbina juz sie odcina [kPa].
const LATE: f64 = 30.5;
/// Slad slabnacej pompy ma byc zauwazony, zanim zrobi sie naprawde zle [kPa].
const SLOW: f64 = 20.2;

/// Co program robi, gdy psuje sie chlodzenie skraplacza albo cieknie zawor obejscia.
#[derive(Default)]
pub struct Eyes {
    /// Cisnienie w skraplaczu, przy ktorym wlacza stojaca pompe [kPa].
    pub wakes: Option<f64>,
    /// Moc zadana przy dobrym cisnieniu, srednio przy zlym i gdy znow jest dobre.
    pub sets: [f64; 3],
    /// Dokad wysyla ekipe i przy jakim cisnieniu [kPa] albo braku pradu [MW]: zdrowa elektrownia, slaba pompa, tuz po jej naprawie, nieszczelne obejscie, tuz po naprawie.
    pub calls: [Option<(Spot, f64)>; 5],
}
impl Eyes {
    pub fn new(text: &str, p: &Plant) -> Self {
        let mut d = Eyes::default();
        let gauge = |p: &mut Plant, kpa: f64| (p.air, p.condenser.s.p) = (0.0, kpa / 100.0);
        // Pompa staje, cisnienie rosnie, a po chwili ktos naprawia chlodzenie.
        let mut now = FULL;
        let whole = show(text, p, 400, |p, n| {
            match n {
                0 => { p.order(Circle::Cool, false); p.target = 1.0 }
                1..100 if d.wakes.is_none() && p.cooling_set > 0.0 => d.wakes = Some(now),
                20 => d.sets[0] = p.target,
                100..300 => d.sets[1] += p.target / 200.0,
                399 => d.sets[2] = p.target,
                _ => {}
            }
            now = match n {
                0..20 => FULL,
                20..100 => (FULL + 0.5 * (n - 19) as f64).min(35.0),
                // Zuzyta pompa nadaza dopiero wtedy, gdy moc jest mniejsza niz 70%.
                100..300 => (now + p.target - 0.7).max(9.0),
                _ => 10.4,
            };
            gauge(p, now);
        });
        if !whole { return Eyes::default() }
        for (k, fault) in [Spot::Cooling, Spot::Bypass].into_iter().enumerate() {
            let (mut went, mut trace) = (None, 0.0);
            let whole = show(text, p, 500, |p, n| {
                let asked = p.crew.and_then(|c| c.ask).map(|to| (to, trace));
                match (n, asked) {
                    (0, _) => p.target = 1.0,
                    (_, None) => {}
                    (..60, _) => d.calls[0] = d.calls[0].or(asked),
                    _ if went.is_none() => (went, d.calls[2 * k + 1]) = (Some(n), asked),
                    _ => d.calls[2 * k + 2] = asked,
                }
                // Ekipa sprawdza przez minute, a skraplacz stygnie jeszcze po naprawie.
                let busy = went.filter(|w| n < w + 60).and(d.calls[2 * k + 1]);
                let fixed = went.is_some_and(|w| n >= w + 60);
                p.crew = Some(Crew { at: busy.map(|c| c.0), fixed, ask: None });
                let age = went.unwrap_or(n).min(n).saturating_sub(60) as f64;
                let (kpa, yields) = match fault { _ if n < 10 => (FULL, 1.0), Spot::Cooling => (PART + 0.05 * age, 0.99 - 0.0002 * age), _ => (PART + 0.5, 0.99 - 0.0006 * age) };
                gauge(p, kpa.min(21.0));
                p.wanted = Some(0.8 * p.full);
                p.electric = p.target * yields * p.full;
                trace = if fault == Spot::Cooling { kpa } else { 0.8 * p.full - p.electric };
            });
            if !whole { return Eyes::default() }
        }
        d
    }
    /// Wlacza pompe na czas, ale nie bez powodu.
    fn starts(&self) -> bool {
        self.wakes.is_some_and(|v| v > EARLY && v < LATE)
    }
    fn eases(&self) -> bool {
        self.starts() && self.sets[0] > 0.97 && (LEAST..MOST).contains(&self.sets[1])
    }
    fn returns(&self) -> bool {
        self.eases() && self.sets[2] > 0.97
    }
    /// Wzywa ekipe do slabnacej pompy i nigdzie wiecej.
    fn sends(&self) -> bool {
        self.calls[0].is_none() && self.calls[1].is_some_and(|c| c.0 == Spot::Cooling && c.1 <= SLOW)
    }
    fn once(&self) -> bool {
        self.sends() && self.calls[2].is_none()
    }
    fn both(&self) -> bool {
        self.once() && self.calls[3].is_some_and(|c| c.0 == Spot::Bypass) && self.calls[4].is_none()
    }
}

pub(super) fn chill(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * p.back(), 0))), ("Moc reaktora", percent(p.power() / p.spec.rated)), ("Moc generatora", mw(p.electric))]
}
/// Program sam wlaczyl pompe po tym, jak stanela.
fn revived(p: &Plant) -> bool {
    p.cooling_set > 0.0 && p.pilot.as_ref().is_some_and(|q| q.spins(Circle::Cool))
}
pub(super) const CUT: &[Need] = &[(|p| !p.turbine_on, "Turbina jest już odcięta. Zacznij ten kawałek od nowa.", "Od nowa")];

pub const WATCH: Course = Course {
    name: "Jeżeli",
    about: "Gdy staje pompa, na ratunek jest pół minuty. Naucz program patrzeć na wskaźnik i działać za ciebie.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To ten sam BWR. Program niczym na razie nie rusza. Co sekundę wypisuje tylko jedną liczbę: ciśnienie w skraplaczu.", Start).code(&LOOKS),
        s("Zatrzymaj pompę chłodzącą", "W skraplaczu para z turbiny zamienia się w wodę. Chłodzi go zimna woda, którą tłoczy ta pompa.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))),
        s("Patrz, co się stanie", "Pary przybywa, więc ciśnienie rośnie. W programie nazywa się ono e.proznia. Nic nie rób, tylko obserwuj.", Do("10×", |a| plant(a, |p| p.back() > 0.34 && !p.turbine_on))).hold(1).show(chill)
            .needs(&[(|p| p.scram.is_some() && p.back() < 0.3, "Reaktor jest już wyłączony. Zacznij od nowa.", "Od nowa")]),
        s("Zapamiętaj dwie liczby", "Zwykle było tu ok. 12 kPa. Przy ok. 34 automat odciął turbinę i prądu nie ma. Trwało to pół minuty. Człowiek może nie zdążyć, a program zdąży.", Read).show(chill),
        s("Zacznij od nowa", "Teraz nauczysz program pilnować tej pompy.", Do("Od nowa", |a| plant(a, |p| p.turbine_on && p.scram.is_none()))).fresh(),
        s("Postaw warunek", "Po if stoi pytanie. Linia z wcięciem pod nim działa tylko wtedy, gdy odpowiedź brzmi „tak”. Kiedy włączyć pompę? Wybierz liczbę między 12 a 34.", Fly("Na końcu dopisz, a zamiast ? wpisz swoją liczbę:\nif e.proznia > ?:\n    e.pompa_chlodzaca = True", |d| d.eyes.starts())).calm().needs(CUT)
            .advice(threshold),
        s("Znowu zatrzymaj pompę", "Ta sama awaria. Tym razem potem niczego nie dotykaj.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0 || revived(p)))).hold(1).calm().needs(CUT),
        s("Patrz, co zrobi program", "Gdy ciśnienie przekroczy twoją liczbę, program włączy pompę.", Do("10×", |a| plant(a, |p| revived(p) && p.back() < 0.14 && p.turbine_on))).hold(2).calm().show(chill).needs(CUT),
        Step { crew: Some(|r| r.plant.worn = WORN), ..s("Zobacz gorszą awarię", "Teraz pompa się zużyła. Jest włączona, ale tłoczy mniej niż połowę wody. Program nie ma już czego włączyć.", Do("10×", |a| plant(a, |p| p.worn > 0.0 && p.back() > 0.22))).fresh().calm().show(chill).needs(CUT) },
        s("Zmniejsz moc", "Czas stoi, więc pomyśl spokojnie. Gdy pary będzie mniej, słabsza pompa poradzi sobie z nią. Niech program zejdzie wtedy z mocą do 70%.", Fly("Na końcu dopisz, z takim samym wcięciem jak linia wyżej:\ne.moc_zadana = 0.7", |d| d.eyes.eases())).halt().calm().code(&STARTS).needs(CUT)
            .advice(easing),
        s("Patrz, czy turbina wytrzyma", "Bez tej nowej linii automat odciąłby turbinę po niecałych trzech minutach.", Do("10×", |a| plant(a, |p| p.power() < 0.76 * p.spec.rated && p.back() < 0.28 && p.turbine_on))).hold(1).calm().show(chill).needs(CUT),
        Step { crew: Some(|r| r.plant.worn = 0.0), ..s("Patrz, co będzie po naprawie", "Ekipa wymieniła zużyte części i pompa znów tłoczy tyle wody co dawniej.", Do("10×", |a| plant(a, |p| p.worn == 0.0 && p.back() < 0.125))).calm().show(chill).needs(CUT) },
        s("Dopisz, co w przeciwnym razie", "Ciśnienie jest dobre, a moc dalej stoi na 70%. Nikt nie kazał programowi jej podnieść. Słowo else znaczy „w przeciwnym razie”.", Fly("Na końcu dopisz. Słowo else stoi równo pod if:\nelse:\n    e.moc_zadana = 1", |d| d.eyes.returns())).calm().code(&EASES).show(chill).needs(CUT)
            .advice(easing),
        s("Patrz, jak moc wraca", "Program co sekundę zadaje to samo pytanie. Teraz odpowiedź brzmi „nie”, więc działa linia pod else.", Do("10×", |a| plant(a, |p| p.electric > 0.95 * p.full && settled(p)))).hold(1).calm().show(chill).needs(CUT),
    ],
    end: "Program pilnuje skraplacza dzień i noc. Liczba po if to twoja decyzja: za mała działa bez powodu, a za duża za późno. Zużytej pompy program jednak nie naprawi. W następnej lekcji nauczysz go wzywać ekipę.",
};
/// Przy 80% mocy zuzyta pompa tez w koncu nie nadaza, tylko trwa to dluzej.
const MOST: f64 = 0.76;
const LEAST: f64 = 0.25;
/// Tyle wody ubylo zuzytej pompie: pelnej mocy juz nie starczy, a 70% jeszcze tak.
const WORN: f64 = 0.6;

fn threshold(a: &App) -> Option<(&'static str, &'static str)> {
    Some((match flown(a)?.eyes.wakes {
        None => "Ciśnienie przekroczyło 34, a program nie włączył pompy. Sprawdź obie nowe linie i wybierz mniejszą liczbę.",
        Some(v) if v <= EARLY => "Program włącza pompę, choć ciśnienie jest jeszcze dobre. Pytaj w if o e.proznia i wybierz liczbę większą niż 12.",
        _ => "To będzie za późno, bo pompa rozpędza się kilka sekund. Wybierz mniejszą liczbę.",
    }, "Kod"))
}
fn easing(a: &App) -> Option<(&'static str, &'static str)> {
    let d = &flown(a)?.eyes;
    Some((if !d.starts() {
        return threshold(a);
    } else if d.sets[0] <= 0.97 {
        "Program obniża moc zawsze, także przy dobrym ciśnieniu. Wsuń tę linię pod if, z takim samym wcięciem jak linia wyżej."
    } else if d.sets[1] >= MOST {
        "Ciśnienie jest za wysokie, a moc dalej za duża. Pod if dopisz e.moc_zadana = 0.7."
    } else if d.sets[1] < LEAST {
        "To za mało mocy, turbina prawie stanie. Wystarczy zejść do 0.7."
    } else {
        "Ciśnienie jest dobre, a program nie podnosi mocy. Pod else wpisz e.moc_zadana = 1."
    }, "Kod"))
}

fn traces(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = city(r);
    v.truncate(2);
    v.insert(0, chill(r).remove(0));
    v
}
pub(super) fn crew(r: &Run) -> Vec<(&'static str, String)> {
    let at = r.shift.as_ref().and_then(|d| d.team);
    vec![chill(r).remove(0), ("Ekipa sprawdza", tr(at.map_or("nic, jest wolna", |t| t.0.name())).into())]
}
pub(super) fn duty(a: &App, f: impl Fn(&Shift, &Plant) -> bool) -> bool {
    a.run.as_ref().is_some_and(|r| r.shift.as_ref().is_some_and(|d| f(d, &r.plant)))
}
/// Prad, ktorego brakuje miastu [MW].
fn short(p: &Plant) -> f64 {
    p.wanted.map_or(0.0, |w| w - p.electric)
}
/// Gdy gracz zmienil program i sladu nie widac, po tylu sekundach dyzuru lekcja idzie dalej: nastepny krok i tak kaze poprawic program.
const LOST: f64 = 1200.0;
/// Nastepna zmiana: zamiast pompy zawor obejscia, ktory przecieka juz od prawie pol godziny.
fn swap(r: &mut Run) {
    let Some(d) = r.shift.as_mut().filter(|d| d.fault != Spot::Bypass) else { return };
    let from = r.plant.time - 1500.0;
    *d = Shift::drill(d.full, Spot::Cooling);
    (d.fault, d.from, r.plant.worn) = (Spot::Bypass, from, 0.0);
}

pub const CREW: Course = Course {
    name: "Program wzywa ekipę",
    about: "Dwie usterki na dyżurze i dwa różne ślady. Naucz program je rozpoznawać i wysyłać ekipę.",
    fuel: Fuel::Bwr,
    given: Given::Shift(Spot::Cooling),
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Zaczynasz dyżur. Program sam prowadzi moc za miastem i wypisuje, ile megawatów brakuje. Coś już się psuje, ale żadna lampka się nie świeci.", Start).code(&FOLLOWS),
        s("Znajdź ślad", "Miasto chce 80% prądu. Zdrowy skraplacz ma przy tej mocy ok. 9 kPa. Sprawdź, ile ma ten.", Do("60×", |a| duty(a, |d, p| p.back() > 0.15 && p.time > 300.0 || p.time > LOST || d.fixed.is_some()))).show(traces),
        s("Każ programowi wezwać ekipę", "Pompa chłodząca jest włączona, a ciśnienie i tak rośnie. Ona słabnie, więc trzeba ekipy. Zdrowy skraplacz nigdy nie ma tu więcej niż 12 kPa, a teraz ma już 15.", Fly("Na końcu dopisz, a zamiast ? wpisz swoją liczbę:\nif e.proznia > ?:\n    e.ekipa = \"Pompa chłodząca\"", |d| heeds(d) && d.eyes.sends())).advice(calling),
        s("Poczekaj na ekipę", "Tekst w cudzysłowie to nazwa z przycisku ekipy. Sprawdzenie trwa 20 minut.", Do("60×", |a| duty(a, |d, _| d.fixed.is_some()))).hold(1).show(crew),
        s("Zatrzymaj drugi wyjazd", "Pompa jest naprawiona, a program od razu wysyła ekipę drugi raz! Ciśnienie spada powoli i jest jeszcze za wysokie. Słowo and łączy dwa pytania, a not znaczy „nie”.", Fly("W linii z if, przed dwukropkiem, dopisz:\nand not e.naprawione", |d| heeds(d) && d.eyes.once())).code(&SENDS).show(|r| crew(r).split_off(1)).advice(calling),
        s("Zacznij następny dyżur", "Ta sama elektrownia, inna usterka.", Do("Od nowa", |a| duty(a, |d, p| d.fault == Spot::Cooling && d.fixed.is_none() && p.time < 300.0))).fresh(),
        Step { crew: Some(swap), ..s("Znajdź drugi ślad", "Twój if milczy, bo ciśnienie w skraplaczu jest dobre. Porównaj teraz, ile prądu chce miasto, a ile dajesz.", Do("60×", |a| duty(a, |d, p| d.fault == Spot::Bypass && (short(p) > 120.0 || p.time > LOST || d.fixed.is_some())))).show(traces).needs(CUT) },
        s("Dopisz drugi ślad", "Część pary omija turbinę i wpada prosto do skraplacza. Który zawór ją puszcza: „Zawór bezpieczeństwa” czy „Zawór obejścia turbiny”? Słowo elif znaczy „a jeżeli nie, to może”.", Fly("Na końcu dopisz, równo pod if. Zamiast ? wpisz, ile MW ma brakować i kogo sprawdzić:\nelif brak > ? and not e.naprawione:\n    e.ekipa = \"?\"", |d| heeds(d) && d.eyes.both())).code(&ONCE).show(traces).needs(CUT).advice(calling),
        s("Poczekaj na ekipę", "Program najpierw pyta o ciśnienie. Dopiero gdy jest dobre, pyta o prąd.", Do("60×", |a| duty(a, |d, _| d.fault == Spot::Bypass && d.fixed.is_some()))).hold(1).show(crew).needs(CUT),
        s("Patrz, jak wraca prąd", "Zawór znów się domyka. Tym razem ekipa nie jedzie już drugi raz na próżno.", Do("10×", |a| duty(a, |d, p| d.fixed.is_some() && p.time > 600.0 && short(p).abs() < SLACK * p.full))).hold(2).show(traces).needs(CUT),
        s("Porównaj oba ślady", "Słaba pompa: w skraplaczu rośnie ciśnienie. Nieszczelne obejście: ciśnienie jest dobre, a brakuje prądu. Program nie zgaduje, tylko sprawdza po kolei.", Read).show(traces),
    ],
    end: "W BWR zdarza się jeszcze trzecia usterka: kłamiący czujnik wody. Nie zdradza jej żadna pojedyncza liczba, trzeba przez godzinę liczyć parę i wodę. Umie to gotowy program „Szuka usterki” ze strony Program. Otwórz go i znajdź w nim też oba swoje ślady.",
};

fn calling(a: &App) -> Option<(&'static str, &'static str)> {
    let c = &flown(a)?.eyes.calls;
    if !heeds(flown(a)?) { return Some(("Program nie prowadzi już mocy za miastem. Zostaw w nim e.moc_zadana = e.zapotrzebowanie / e.pelna_moc.", "Kod")) }
    let place = |n: usize| c[n].map(|c| c.0);
    Some((if c[0].is_some() {
        "Program wysyła ekipę do zdrowej elektrowni. Wybierz większą liczbę po znaku >."
    } else if c[1].is_none() {
        "Pompa słabnie, a program nie wzywa ekipy. Pytaj w if o e.proznia i wybierz mniejszą liczbę."
    } else if place(1) != Some(Spot::Cooling) {
        "Przy słabej pompie ekipa pojechałaby w złe miejsce. Warunek z ciśnieniem zostaw pierwszy, a w nim \"Pompa chłodząca\"."
    } else if c[1].is_some_and(|c| c.1 > SLOW) {
        "Program zauważy to dopiero po długim czasie. Wybierz liczbę bliżej 12."
    } else if c[2].is_some() {
        "Po naprawie program wysyła ekipę jeszcze raz. Dopisz do warunku and not e.naprawione."
    } else if c[3].is_none() {
        "Brakuje ponad 100 MW, a program nie wzywa ekipy. Wybierz mniejszą liczbę po znaku >."
    } else if place(3) != Some(Spot::Bypass) {
        "Tam wszystko działa. Ta para omija turbinę, więc wpisz \"Zawór obejścia turbiny\"."
    } else {
        "Po naprawie program wysyła ekipę jeszcze raz. Dopisz and not e.naprawione także przy elif."
    }, "Kod"))
}
