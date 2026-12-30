//! Wyrwany pret i peknieta rurka wytwornicy na okrecie: kto decyduje, kiedy stanie sruba.

use super::*;
use crate::plant::Trip;

fn pulled(p: &Plant) -> bool {
    p.core.pulled.is_some()
}
/// Ile sekund minelo od zdarzenia, ktorego opis tak sie zaczyna.
fn since(p: &Plant, name: &str) -> f64 {
    p.events.iter().rev().find(|e| e.1.starts_with(name)).map_or(0.0, |e| p.time - e.0)
}
/// Okret plynie i nic sie w nim nie zepsulo.
fn sound(p: &Plant) -> bool {
    p.scram.is_none() && !pulled(p) && !p.tube && p.grid && p.auto
}
fn manual(p: &Plant) -> bool {
    p.scram.is_some_and(|s| s.0 == Trip::Manual)
}

fn knots(p: &Plant) -> (&'static str, String) {
    ("Prędkość okrętu", format!("{} {}", num(p.knots, 1), tr("w.")))
}
fn bars(v: f64) -> String {
    format!("{} bar", num(v, 0))
}
fn sailing(r: &Run) -> Vec<(&'static str, String)> {
    vec![knots(&r.plant), ("Moc reaktora", mw(r.plant.power()))]
}
fn spike(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Pełna moc", mw(p.spec.rated)), ("Najwyższa moc", mw(p.peak)), knots(p)]
}
fn brake(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Najwyższa moc", mw(p.peak)), ("Moc reaktora", mw(p.power())), ("Woda w reaktorze ma", deg(p.primary.t)), knots(p)]
}
fn drip(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Wyciek", format!("{} kg/s", num(p.seeping(), 1))), ("Woda w stabilizatorze", percent(p.primary.level)), knots(p)]
}
fn sides(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Ciśnienie w reaktorze", bars(p.primary.p)), ("Ciśnienie w wytwornicy", bars(p.vessel.s.p)), ("Wyciek", format!("{} kg/s", num(p.seeping(), 1)))]
}

const HASTY: Need = (|p| p.scram.is_some(), "Reaktor już stoi, a okręt miał jeszcze płynąć. Zacznij ten kawałek od nowa.", "Od nowa");
const ALONE: Need = (|p| !p.auto, "Automat jest wyłączony, a tym razem ma pracować. Włącz go.", "Automat");
const NO_DRIVE: Need = (|p| p.scram.is_none() && !p.grid, "Śruba jest odłączona, a okręt miał jeszcze płynąć. Zacznij ten kawałek od nowa.", "Od nowa");
const NO_ROD: Need = (pulled, "Tym razem pręty miały być całe. Zacznij ten kawałek od nowa.", "Od nowa");
const LATE: Need = (|p| p.scram.is_some() && !manual(p), "Automat był szybszy i zatrzymał śrubę za ciebie. Zacznij ten kawałek od nowa.", "Od nowa");

pub const DEEP: Course = Course {
    name: "Okręt: kto zatrzyma śrubę",
    about: "Wyrwany pręt i pęknięta rurka pod wodą. Raz automat działa od razu, a raz długo milczy.",
    fuel: Fuel::Sub,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom reaktor", "Okręt płynie pod wodą z prędkością 25 węzłów. SCRAM zatrzyma śrubę, a bez niej trudno wypłynąć. Zepsujesz dwie rzeczy i za każdym razem sprawdzisz, kto naciśnie SCRAM.", Start),
        s("Wyrwij pręt", "Ciśnienie wypchnie jeden pręt z rdzenia. Automat jest włączony. Zgadnij, ile czasu będzie miała załoga.", Do("Wyrwany pręt", |a| plant(a, |p| pulled(p) && p.scram.is_some()))).needs(&[ALONE]),
        s("Patrz na prędkość", "Pary szybko ubywa.", Do("60×", |a| plant(a, |p| p.scram.is_some() && p.knots < 0.5))).show(sailing),
        s("Zobacz, kto zdecydował", "Załoga nie miała ani chwili. Automat zrobił SCRAM po dwóch setnych sekundy, a po trzech minutach okręt stał pod wodą.", Read).show(spike),
        s("Zacznij od nowa", "Sprawdźmy, co by się stało bez automatu.", Do("Od nowa", |a| plant(a, sound))).fresh(),
        s("Wyłącz automat", "To tylko próba w grze. Teraz nikt nie zrobi SCRAM.", Do("Automat", |a| plant(a, |p| !p.auto))).needs(&[HASTY]),
        s("Wyrwij ten sam pręt", "Zgadnij, co się zatrzyma: reaktor, śruba czy nic.", Do("Wyrwany pręt", |a| plant(a, pulled))).hold(1).needs(&[HASTY, NO_DRIVE]),
        s("Płyń pięć minut", "Patrz na moc i na temperaturę wody.", Do("60×", |a| plant(a, |p| pulled(p) && p.scram.is_none() && p.grid && since(p, "Pręt wyrwany") > 300.0))).hold(2).show(brake).needs(&[HASTY, NO_DRIVE]),
        s("Znajdź hamulec", "Moc skoczyła ponad sześciokrotnie i sama opadła. W PWR na lądzie hamuje uran-238: im gorętszy, tym więcej łapie neutronów. Tu jest go w paliwie tylko 7%, więc hamuje głównie rozgrzana woda, i to słabiej: reaktor daje o 40% za dużo ciepła.", Read).show(brake).halt(),
        s("Zacznij jeszcze raz", "Teraz druga usterka, znowu z automatem.", Do("Od nowa", |a| plant(a, sound))).fresh(),
        s("Przebij rurkę wytwornicy", "Woda z reaktora pocieknie do czystej wody, z której powstaje para. Zgadnij, kiedy automat zrobi SCRAM.", Do("Pęknięta rurka wytwornicy", |a| plant(a, |p| p.tube))).needs(&[ALONE, HASTY]),
        s("Płyń kwadrans", "Okręt kieruje się na powierzchnię. Pilnuj zapasu wody w stabilizatorze.", Do("60×", |a| plant(a, |p| p.tube && p.scram.is_none() && p.grid && since(p, "Alarm: promieniotwórcza para") > 900.0))).show(drip).needs(&[ALONE, HASTY, NO_DRIVE, NO_ROD]),
        s("Policz, ile zostało", "Automat milczy, bo wyciek jest mały. Zapasu w stabilizatorze zostało mniej niż 20%. Za ok. pięć minut się skończy i dopiero wtedy automat zrobi SCRAM, czy będzie to dobra chwila, czy zła.", Read).show(drip).halt(),
        s("Wyłącz reaktor", "Okręt jest już na powierzchni, więc śruba może stanąć. Wybierz tę chwilę sam.", Do("SCRAM", |a| plant(a, |p| p.tube && manual(p)))).show(drip).needs(&[LATE, NO_DRIVE]),
        s("Zmniejsz wyciek", "Wodę przez rurkę pcha różnica ciśnień. Po SCRAM ciśnienie w reaktorze spadło, ale coś zaraz zacznie je podnosić. Znajdź to i wyłącz.", Try(|a| plant(a, |p| p.tube && p.scram.is_some() && !p.injection_ok && p.seeping() < 0.22))).show(sides).guide(level),
        s("Porównaj obie usterki", "Wyciek zmalał prawie dziesięć razy. Przy wyrwanym pręcie decydował automat, i dobrze, bo człowiek by nie zdążył. Przy rurce był czas, żeby najpierw wypłynąć.", Read).show(sides),
    ],
    end: "Zapytaj o każdą usterkę, ile masz czasu. Setne sekundy zostaw automatowi. Gdy są to minuty, zdecyduj sam, zanim automat zrobi to w złej chwili. Pęknięta rurka na okręcie grozi też załodze, bo promieniotwórcza para trafia do maszynowni, w której pracują ludzie.",
};

fn level(r: &Run) -> (&'static str, &'static str) {
    if r.plant.injection_ok { return ("Wtrysk awaryjny", "Wtrysk dolewa wodę do reaktora i podnosi w nim ciśnienie. Wyłącz go.") }
    if r.paused { return ("1×", "Czas stoi.") }
    (if r.speed < 10.0 { "10×" } else { "" }, "Ciśnienia po obu stronach rurki się wyrównują. Poczekaj, aż wyciek spadnie do 0,2 kg/s.")
}
