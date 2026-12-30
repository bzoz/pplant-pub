//! Pompa nad woda, wyciek w RBMK bez obudowy i wyciek na okrecie.

use super::rescue::leak_next;
use super::*;

fn flow(v: f64) -> String {
    format!("{} kg/s", num(v, 0))
}
fn knots(r: &Run) -> (&'static str, String) {
    ("Prędkość okrętu", format!("{} {}", num(r.plant.knots, 1), tr("w.")))
}

fn feeding(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Pompa zasilająca tłoczy", format!("{} t/s", num(r.plant.feed / 1000.0, 1))), ("Rdzeń pod wodą", percent(1.0 - r.plant.bare()))]
}
fn vacuum(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * r.plant.back(), 0))), ("Ciśnienie w reaktorze", format!("{} bar", num(r.plant.vessel.s.p, 0)))]
}
fn stopped(a: &App) -> bool {
    a.run.is_none()
}

pub const HIGH_PUMP: Course = Course {
    name: "Pompa, która stoi za wysoko",
    about: "Postaw pompę nad wodą i sprawdź, czy ją wciągnie. Potem napraw elektrownię.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Podnieś pompę zasilającą", "Ta pompa bierze wodę ze skraplacza i wpycha ją do reaktora. Postaw ją wyżej niż woda na dnie skraplacza.", Move(Role::Feed, -120.0)),
        s("Uruchom elektrownię", "Pompa ruszy jak zwykle. Zgadnij, czy wciągnie wodę w górę.", Start).hold(1),
        s("Spójrz na pompę", "Pompa pracuje, ale nie tłoczy ani kropli. Woda sama nie wejdzie do niej pod górę. Zgadnij, co stanie się z wodą nad rdzeniem.", Read).show(feeding).halt(),
        s("Patrz na rdzeń", "Reaktor zamienia wodę w parę, a nowa nie wraca. Wtrysk awaryjny ruszy, ale jest dużo słabszy.", Do("10×", |a| plant(a, |p| p.bare() > 0.1))).show(feeding),
        s("Znajdź powód", "Pompa nie ciągnie wody. Do pompy musi ją coś wepchnąć. Powietrze dookoła ma 100 kPa, a w skraplaczu jest prawie próżnia, więc nic nie pcha. Woda może tylko sama spłynąć w dół.", Read).show(|r| vacuum(r).into_iter().take(1).collect()),
        s("Wróć do projektu", "Pompa jest sprawna. Złe jest tylko miejsce.", Do("Projekt", stopped)),
        s("Opuść pompę", "Postaw ją z powrotem przy dnie skraplacza.", Move(Role::Feed, 0.0)),
        s("Uruchom elektrownię drugi raz", "Teraz woda sama spływa do pompy. Zgadnij, ile ton wody na sekundę popłynie.", Start).hold(1),
        s("Sprawdź wodę", "Ponad dwie tony na sekundę. Tyle samo wody odpływa z parą, więc poziom stoi.", Do("10×", |a| plant(a, |p| p.time > 60.0 && p.feed > 1000.0))).show(feeding).calm(),
        s("Znów wróć do projektu", "Jest jeszcze druga pompa, która musi sięgać wody.", Do("Projekt", stopped)),
        s("Podnieś pompę chłodzącą", "Bierze zimną wodę z basenu pod chłodnią. Postaw ją wyżej niż ta woda.", Move(Role::Cold, -80.0)),
        s("Uruchom elektrownię trzeci raz", "Tym razem reaktor dostaje wodę. Zgadnij, co stanie pierwsze: reaktor czy turbina.", Start).hold(1),
        s("Patrz na skraplacz", "Nie płynie do niego zimna woda, więc para nie ma się na czym skroplić.", Do("1×", |a| plant(a, |p| !p.turbine_on))).show(vacuum),
        s("Patrz na reaktor", "Turbina stanęła, bo znikła próżnia. Reaktor dalej robi parę, a ona nie ma dokąd iść.", Do("10×", |a| plant(a, |p| p.scram.is_some()))).show(vacuum),
        s("Porównaj obie pompy", "Bez zasilającej reaktor tracił wodę. Bez chłodzącej urosło ciśnienie i automat zrobił SCRAM. Za każdym razem pompa była sprawna, tylko nie sięgała wody.", Read).show(vacuum),
        s("Wróć do projektu trzeci raz", "Teraz nic nie będzie zaznaczone, ale pomoże ci Sprawdzenie projektu.", Do("Projekt", stopped)),
        s("Napraw elektrownię", "Znajdź pompę, która stoi za wysoko, i ją przesuń. Elektrownia ma dawać prąd przez minutę.",
            Try(|a| plant(a, |p| p.grid && p.scram.is_none() && p.time > 60.0 && p.feed > 1000.0 && p.back() < 0.2))),
    ],
    end: "Dlatego pompy przy skraplaczu stoją najniżej, czasem w dole pod podłogą. Nad basenem jest powietrze i wpycha ono wodę do prawdziwej pompy, ale najwyżej na kilka metrów. W grze jest prościej: pompa nad wodą zawsze łapie powietrze.",
};

/// Rura zasilajaca pekla za pompa.
pub(super) fn cut(a: &App) -> bool {
    a.run.as_ref().is_some_and(|r| r.hole.is_some_and(|h| h.2 == Role::Feed) && r.plant.hole.is_some())
}
fn escape(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Wyciek", flow(r.plant.leak)), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]
}
fn core(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Rdzeń pod wodą", percent(1.0 - r.plant.bare())), ("Najgorętsze paliwo", deg(r.plant.dry))]
}
fn press(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie w reaktorze", format!("{} bar", num(r.plant.pressure(), 0))), ("Wtrysk dolewa", flow(r.plant.injection))]
}
fn rescue(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = core(r);
    v.extend(escape(r));
    v
}
/// Kto zalal rdzen w tym czasie od SCRAM, temu paliwo nie przekroczylo 600 stopni [s].
const SOON: f64 = 765.0;
fn off(p: &Plant) -> f64 {
    p.scram.map_or(0.0, |s| p.time - s.1)
}
const NO_WATER: Need = (|p| !p.injection_ok, "Wtrysk jest wyłączony, a w reaktorze brakuje wody.", "Wtrysk awaryjny");
const HOT_FUEL: Need = (|p| p.dry > 600.0 || off(p) > SOON, "Za późno: paliwo przekroczyło 600 °C. Zacznij od nowa i działaj szybciej.", "Od nowa");
const TOO_SOON: Need = (|p| !p.bypass_auto, "Obejście jest już otwarte. Najpierw zobaczmy, co się stanie bez niego. Zacznij od nowa.", "Od nowa");

pub const OPEN_AIR: Course = Course {
    name: "RBMK: wyciek bez obudowy",
    about: "Pęka rura i nic nie zatrzymuje tego, co z niej ucieka. Sprawdź, co jeszcze możesz zrobić.",
    fuel: Fuel::Rbmk,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To RBMK, reaktor taki jak w Czarnobylu. Tym razem nic nie wybuchnie. Zobaczysz, co znaczy brak szczelnej obudowy.", Start),
        s("Zapamiętaj dawkę", "Tyle jest przy ogrodzeniu, gdy wszystko działa.", Read).show(|r| escape(r).split_off(1)),
        s("Wybierz awarię", "Pęknie rura, którą woda wraca do reaktora. Za pierwszym razem zostaw wszystko automatowi.", Do("Pęknięcie rury", |a| a.breaking || cut(a))),
        s("Rozerwij rurę za pompą", "Woda ucieknie prosto z reaktora, a pcha ją 70 barów. Zgadnij, co ją zatrzyma.", Do("Rura za pompą", cut)).hold(1),
        s("Patrz na dawkę", "Nic nie rób. Automat sam zrobi SCRAM.", Do("10×", |a| cut(a) && plant(a, |p| p.dose.outside > 11.0))).hold(2).show(escape),
        s("Sprawdź, co zatrzymało wodę", "Nic. Dawka wzrosła ponad sto razy. W BWR ta rura też wychodzi poza obudowę, ale prawdziwe elektrownie mają w niej zawór zwrotny. W RBMK każda dziura, nawet tuż przy reaktorze, wypuszcza wszystko na zewnątrz.", Read).show(escape).halt(),
        s("Patrz na rdzeń", "Działa już wtrysk awaryjny. Zgadnij, czy nadąży dolewać wodę.", Do("60×", |a| plant(a, |p| p.dry > 700.0))).show(core).needs(&[NO_WATER, TOO_SOON]),
        s("Znajdź powód", "Nie nadążył: odsłoniła się ponad połowa rdzenia. Ciśnienie szkodzi tu dwa razy. Wypycha wodę przez dziurę i nie wpuszcza nowej: mocne pompy ruszyły dopiero, gdy spadło poniżej 12 barów.", Read).show(press),
        s("Zacznij od nowa", "Dziury nie zatkasz i obudowy nie dostawisz. Zgadnij, co jeszcze możesz zmienić.", Do("Od nowa", |a| plant(a, |p| p.scram.is_none() && p.feed_on))).fresh(),
        s("Wybierz tę samą awarię", "Tym razem nie czekaj na automat.", Do("Pęknięcie rury", |a| a.breaking || cut(a))),
        s("Rozerwij tę samą rurę", "Zaraz potem zacznij ratować rdzeń.", Do("Rura za pompą", cut)).hold(1),
        s("Zatrzymaj wyciek", "Wyłącz reaktor i zabierz mu ciśnienie. Paliwo nie może przekroczyć 600 °C.", Try(|a| cut(a) && plant(a, |p| p.scram.is_some() && off(p) < SOON && !p.bypass_auto && p.leak < 20.0 && p.bare() == 0.0))).hold(1).show(rescue).guide(leak_next).needs(&[HOT_FUEL]),
        s("Porównaj obie próby", "Przedtem paliwo miało ponad 700 °C, a teraz mniej niż 600. Bez ciśnienia mocne pompy ruszyły wcześniej, a przez dziurę prawie nic nie ucieka. Dawka wraca do zwykłej.", Read).show(escape),
    ],
    end: "Rdzeń i tak na chwilę wyszedł nad wodę, a dawka na początku wzrosła prawie tak samo. Tego bez obudowy nie cofniesz. Nowsze RBMK mają szczelne komory, ale tylko wokół części rur. W BWR i PWR wyciek przy samym reaktorze zatrzymuje obudowa.",
};

fn sailing(r: &Run) -> Vec<(&'static str, String)> {
    vec![knots(r), ("Wyciek", flow(r.plant.leak))]
}
/// Ile ucieka, ile wraca i ile zapasu zostalo.
fn stock(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    let small = |v: f64| format!("{} kg/s", num(v, 1));
    vec![knots(r), ("Wyciek", small(p.leak)), ("Wtrysk dolewa", small(p.injection)), ("Woda w stabilizatorze", percent(p.primary.level))]
}
const NO_DRIVE: Need = (|p| !p.grid && p.scram.is_none(), "Turbina nie kręci już śrubą. Zacznij od nowa.", "Od nowa");
fn hull(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = stock(r).split_off(3);
    v.extend([("Dawka w obudowie", sievert(r.plant.dose.inside)), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]);
    v
}
fn drained(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = stock(r).split_off(1);
    v.push(("Ciśnienie w reaktorze", format!("{} bar", num(r.plant.primary.p, 0))));
    v
}

pub const SHIP_LEAK: Course = Course {
    name: "Wyciek na okręcie",
    about: "Na lądzie od razu robisz SCRAM. Pod wodą ten sam przycisk zatrzymuje śrubę.",
    fuel: Fuel::Sub,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom reaktor", "Okręt płynie głęboko pod wodą. Para z tego reaktora kręci śrubą, a śruba pomaga mu wypłynąć.", Start),
        s("Rozerwij rurę obiegu", "Cienka strużka gorącej wody poleci do przedziału reaktora. Przedział jest szczelnie zamknięty.", Do("Pęknięcie rury", |a| plant(a, |p| p.hole.is_some()))),
        s("Naciśnij SCRAM", "Tak robisz na lądzie. Zgadnij, co stanie się z okrętem.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(sailing),
        s("Patrz na prędkość", "Reaktor jest wyłączony i pary szybko ubywa.", Do("10×", |a| plant(a, |p| p.scram.is_some() && p.knots < 0.5))).hold(1).show(sailing),
        s("Zobacz, co się zatrzymało", "Rdzeń jest bezpieczny, ale po trzech minutach okręt stoi pod wodą. W 1963 roku zatonął USS Thresher ze 129 ludźmi. Najpewniej pękła rura z wodą morską, stanął reaktor, a zbiorniki balastowe opróżniały się za wolno.", Read).show(sailing),
        s("Zacznij od nowa", "Ten sam wyciek, ale teraz najpierw wypłyniesz.", Do("Od nowa", |a| plant(a, |p| p.hole.is_none() && p.scram.is_none()))).fresh(),
        s("Rozerwij tę samą rurę", "Reaktora jeszcze nie wyłączaj.", Do("Pęknięcie rury", |a| plant(a, |p| p.hole.is_some()))).calm(),
        s("Znajdź zapas wody", "Obieg traci wodę. Najpierw widać to w stabilizatorze, bo z niego obieg bierze zapas.", Do("Woda w stabilizatorze", |a| a.topic == 7)).calm(),
        s("Płyń dwadzieścia minut", "Wtrysk zaraz ruszy. Porównuj, ile wody ucieka i ile wraca.", Do("60×", |a| plant(a, |p| p.scram.is_none() && p.grid && p.primary.lost > 3600.0))).calm().show(stock).needs(&[NO_WATER, NO_DRIVE]),
        s("Policz zapas", "Okręt przepłynął ok. 15 km i jest na powierzchni. Wtrysk prawie nadążał, ale zapasu ubyło o połowę. Dawka urosła tylko w zamkniętym przedziale.", Read).show(hull).halt(),
        s("Wyłącz reaktor", "Teraz śruba nie jest już potrzebna. Nie czekaj, aż zapas się skończy.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(drained),
        s("Zatrzymaj wyciek", "Wodę dalej pcha ciśnienie. Zabierz je i napełnij obieg.", Try(|a| plant(a, |p| p.scram.is_some() && !p.bypass_auto && p.primary.p < 10.0 && !p.primary.boiling && p.primary.level > 0.5 && p.bare() == 0.0))).hold(1).show(drained).guide(leak_next),
        s("Zobacz wynik", "Ucieka już tylko odrobina wody, a obieg jest pełny. Rdzeń ani na chwilę nie był suchy, a okręt wypłynął.", Read).show(drained),
    ],
    end: "Na lądzie rób SCRAM od razu, bo elektrownia nie musi nigdzie dopłynąć. Na okręcie najpierw sprawdź, na ile starczy wody. Przy dużej dziurze nie byłoby takiego wyboru. Po katastrofie Threshera amerykańska marynarka zaczęła sprawdzać każdą rurę, przez którą może wedrzeć się morze.",
};
