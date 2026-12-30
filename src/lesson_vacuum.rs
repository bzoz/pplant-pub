//! Pekniete rury przy skraplaczu: chlodzaca i ta za turbina. Obie zabieraja proznie, ale kazda inaczej.

use super::*;
use crate::app::sievert;
use crate::plant::Trip;

/// Reaktor, w ktorym para trafia prosto do turbiny.
fn first() -> Plan {
    Plan::preset(Fuel::Bwr)
}
/// Reaktor z czysta para w drugim obiegu.
fn second() -> Plan {
    Plan::preset(Fuel::Pwr)
}

/// Pekla rura w tym miejscu obiegu.
fn torn(a: &App, role: Role) -> bool {
    a.run.as_ref().is_some_and(|r| r.hole.is_some_and(|h| h.2 == role))
}
/// Elektrownia tego rodzaju pracuje i ma cale rury.
fn whole(a: &App, primary: bool) -> bool {
    a.run.as_ref().is_some_and(|r| r.hole.is_none() && r.plant.scram.is_none() && r.plant.turbine_on && r.plant.spec.primary.is_some() == primary)
}
fn event(p: &Plant, name: &str) -> Option<f64> {
    p.events.iter().rev().find(|e| e.1.starts_with(name)).map(|e| e.0)
}
/// Ile sekund minelo od pekniecia rury.
fn since(p: &Plant) -> f64 {
    event(p, "Pęka rura").map_or(0.0, |t| p.time - t)
}
fn off(p: &Plant) -> f64 {
    p.scram.map_or(0.0, |s| p.time - s.1)
}
/// Gracz wylaczyl reaktor sam, zanim zrobil to automat.
fn manual(p: &Plant) -> bool {
    p.scram.is_some_and(|s| s.0 == Trip::Manual)
}

fn back(p: &Plant) -> (&'static str, String) {
    ("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * p.back(), 0)))
}
fn signs(r: &Run) -> Vec<(&'static str, String)> {
    vec![back(&r.plant), ("Przepływ zimnej wody", percent(r.plant.cooling)), ("Moc generatora", mw(r.plant.electric))]
}
/// Po ilu sekundach od pekniecia automat odcial turbine.
fn stood(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    let after = event(p, "Pęka rura").zip(event(p, "Utrata próżni")).map_or(0.0, |t| t.1 - t.0);
    vec![("Turbina stanęła po", format!("{} s", num(after, 0))), back(p), ("Przepływ zimnej wody", percent(p.cooling))]
}
fn reactor_side(r: &Run) -> Vec<(&'static str, String)> {
    vec![back(&r.plant), ("Ciśnienie w reaktorze", format!("{} bar", num(r.plant.pressure(), 0)))]
}
fn kept(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Rdzeń pod wodą", percent(1.0 - r.plant.bare())), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]
}
fn sky(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Para leci w niebo", format!("{} kg/s", num(p.vent, 0))), ("Woda w wytwornicy", format!("{} m", num(p.level(), 1))), ("Moc reaktora", percent(p.power() / p.spec.rated))]
}

const HASTY: Need = (|p| p.scram.is_some(), "Reaktor już stoi, a tym razem mieliśmy zobaczyć, co zrobi automat. Zacznij ten kawałek od nowa.", "Od nowa");
const LATE: Need = (|p| p.scram.is_some() && !manual(p), "Automat zrobił SCRAM dopiero wtedy, gdy zabrakło wody. Zacznij od nowa i naciśnij go wcześniej.", "Od nowa");
/// Przyspieszony krok konczy sie zatrzymaniem turbiny, a nie proba bez niej.
const STOPPED: Need = (|p| !p.turbine_on && event(p, "Utrata próżni").is_none(), "Turbina stanęła, ale nie z powodu próżni. Zacznij ten kawałek od nowa.", "Od nowa");

pub const VACUUM: Course = Course {
    name: "Dwie rury, jedna próżnia",
    about: "Pęka rura z zimną wodą, a potem rura za turbiną. Skutek jest ten sam, ale powód inny.",
    fuel: Fuel::Bwr,
    given: Given::Less(first, &[]),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To BWR. Za turbiną zimna woda skrapla parę i zostaje prawie pustka, czyli próżnia. Dziś stracisz ją na dwa sposoby.", Start).site(first),
        s("Wybierz awarię", "Reaktora nie wyłączaj. Zobaczymy, co zrobi automat.", Do("Pęknięcie rury", |a| a.breaking || torn(a, Role::Cold))),
        s("Rozerwij rurę z zimną wodą", "Płynie nią woda z chłodni do skraplacza. Zgadnij, czy turbina stanie od razu, czy dopiero po chwili.", Do("Rura chłodząca", |a| torn(a, Role::Cold))).hold(1),
        s("Patrz na próżnię", "Im wyższe ciśnienie w skraplaczu, tym słabiej para pcha łopatki.", Do("10×", |a| torn(a, Role::Cold) && plant(a, |p| event(p, "Utrata próżni").is_some()))).hold(1).show(signs).needs(&[HASTY, STOPPED]),
        s("Znajdź powód", "Zimna woda wyciekła. Skraplacz nagrzewał się przez pół minuty, aż para przestała się skraplać i wypełniła pustkę. Wtedy automat odciął turbinę.", Read).show(stood).halt(),
        s("Zacznij od nowa", "Teraz ta druga rura.", Do("Od nowa", |a| whole(a, false))).fresh(),
        s("Wybierz awarię jeszcze raz", "Tym razem zimna woda będzie płynąć.", Do("Pęknięcie rury", |a| a.breaking || torn(a, Role::Exhaust))),
        s("Rozerwij rurę za turbiną", "Płynie nią para, która już popracowała. W środku ma 12 kPa, a powietrze na zewnątrz 100. Zgadnij, w którą stronę coś poleci.", Do("Rura za turbiną", |a| torn(a, Role::Exhaust))).hold(1),
        s("Porównaj z poprzednią rurą", "Patrz na te same trzy liczby.", Do("10×", |a| torn(a, Role::Exhaust) && plant(a, |p| event(p, "Utrata próżni").is_some()))).hold(1).show(signs).needs(&[HASTY, STOPPED]),
        s("Zobacz, kto zepsuł próżnię", "Para nie uciekła. To powietrze wpadło do środka, a ono nie skropli się nawet na zimnej wodzie. Dlatego turbina stanęła trzy razy szybciej, choć woda płynie jak zwykle.", Read).show(stood).halt(),
        s("Patrz na reaktor", "Obejście turbiny prowadzi do tego samego skraplacza. Zgadnij, dokąd pójdzie para z reaktora.", Do("10×", |a| plant(a, |p| p.scram.is_some() && event(p, "Otwiera się zawór bezpieczeństwa").is_some()))).show(reactor_side),
        s("Znajdź parę", "Ciśnienie urosło, więc automat zrobił SCRAM. Zawory bezpieczeństwa wypuszczają parę do basenu z wodą. Basen jest w środku obudowy, więc nic nie wychodzi na zewnątrz.", Read).show(kept),
        s("Przejdź do drugiej elektrowni", "To PWR. Tam zawory nie mają takiego basenu. Zgadnij, dokąd wypuszczą parę.", Do("Od nowa", |a| whole(a, true))).fresh().site(second),
        s("Wybierz awarię w PWR", "Reaktora znowu nie wyłączaj.", Do("Pęknięcie rury", |a| a.breaking || torn(a, Role::Exhaust))),
        s("Rozerwij tę samą rurę", "Ona też biegnie od turbiny do skraplacza.", Do("Rura za turbiną", |a| torn(a, Role::Exhaust))).hold(1),
        s("Patrz na wytwornicę", "Poczekaj dwie minuty i sprawdź, czy automat zrobi SCRAM.", Do("10×", |a| torn(a, Role::Exhaust) && plant(a, |p| p.scram.is_none() && since(p) > 120.0))).hold(1).show(sky).needs(&[HASTY]),
        s("Policz straty", "Automat zmniejszył moc do 60% i na tym poprzestał. Para leci w niebo. Jest czysta, bo to drugi obieg, ale każda sekunda kosztuje ponad 600 kg wody. Zapas w skraplaczu skończy się siedem minut po awarii.", Read).show(sky).halt(),
        s("Oszczędź wodę", "Bez wody wytwornica nie odbierze ciepła z rdzenia. Dziury nie zatkasz. Zrób tak, żeby para prawie przestała powstawać.", Try(|a| torn(a, Role::Exhaust) && plant(a, manual))).show(sky).needs(&[LATE])
            .hint("SCRAM", "Wyłączony reaktor robi 30 razy mniej pary. Automat zrobiłby to dopiero wtedy, gdy zabraknie wody."),
        s("Poczekaj dziesięć minut", "Rura dalej jest pęknięta, a próżni dalej nie ma.", Do("60×", |a| plant(a, |p| manual(p) && off(p) > 600.0 && p.level() > 8.0))).hold(1).show(sky).needs(&[LATE]),
        s("Porównaj obie elektrownie", "Teraz wystarcza ok. 20 kg pary na sekundę, a wytwornica jest pełna. W BWR para została w basenie. W PWR wylatuje w niebo, więc wody trzeba pilnować.", Read).show(sky),
    ],
    end: "Gdy znika próżnia, sprawdź, czy płynie zimna woda. Nie płynie: pękła rura chłodząca albo stoi pompa. Płynie: za turbinę wpada powietrze i pompa nic nie pomoże. W grze w PWR od razu zrób SCRAM, bo minuta zwłoki kosztuje ok. 37 ton wody. W wielu prawdziwych PWR automat sam wyłącza reaktor, gdy turbina stanie przy dużej mocy.",
};
