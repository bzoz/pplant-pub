//! Lekcja o powiekszaniu PWR: za rdzeniem musi nadazyc takze obieg, ktorego BWR nie ma.

use super::*;
use crate::plant::Trip;

const BOILER: f32 = 8.0;
const CUSHION: f32 = 5.0;

fn swell(r: &Run) -> Vec<(&'static str, String)> {
    let c = &r.plant.primary;
    vec![("Woda w stabilizatorze", percent(c.level)), ("Woda w reaktorze ma", deg(c.t)), ("Ciśnienie w reaktorze", format!("{} bar", num(c.p, 0)))]
}
/// To samo bez temperatury: po SCRAM liczy sie woda, ktora jeszcze zostala.
fn spare(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = swell(r);
    v.remove(1);
    v
}
fn output(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * r.plant.back(), 0))), ("Moc generatora", mw(r.plant.electric))]
}
/// Ile sekund temu byl SCRAM.
fn since(p: &Plant) -> f64 {
    p.scram.map_or(-1.0, |s| p.time - s.1)
}
/// Turbina stanela, bo skraplacz nie nadazyl.
fn flooded(p: &Plant) -> bool {
    p.events.iter().any(|e| e.1.starts_with("Utrata próżni"))
}
/// Stabilizator wiekszy niz w gotowcu.
fn roomy(p: &Plant) -> bool {
    p.spec.primary.zip(Fuel::Pwr.spec().primary).is_some_and(|(l, was)| l.cushion > 1.05 * was.cushion)
}
/// Gracz wyprzedzil lekcje i powiekszyl obieg reaktora albo maszyny. Awarii, na ktora krok kaze patrzec, juz nie bedzie, wiec idziemy dalej.
fn ring(a: &App) -> bool {
    a.check.ring.is_some_and(|r| r.iter().any(|v| *v > AHEAD))
}
fn hall(a: &App) -> bool {
    a.check.room.iter().any(|v| *v > AHEAD)
}
/// Czesci z gotowca odbieraja 56% ciepla poszerzonego rdzenia.
const AHEAD: f64 = 0.65;
/// Dziesiec minut pelnej mocy. Kto juz to zrobil i dopiero potem wylaczyl reaktor, ma to dalej zaliczone.
fn strong(a: &App) -> bool {
    let passed = a.lesson.as_ref().and_then(|l| l.step()).is_some_and(|s| !matches!(s.goal, Try(_)));
    plant(a, |p| !roomy(p) && p.time >= 600.0 && match p.scram { None => p.electric >= 1600.0, Some(s) => passed && s.1 >= 600.0 })
}

const OTHER: &str = "Coś stanęło z innego powodu, niż trzeba. Zacznij od nowa i tylko patrz.";

pub const PWR: Course = Course {
    name: "Powiększ PWR",
    about: "Miasto chce 1600 MW z reaktora, w którym woda nie wrze. Sprawdź, co musi urosnąć razem z rdzeniem.",
    fuel: Fuel::Pwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Poszerz rdzeń do 6 m", "Ten PWR daje ok. 960 MW prądu. Miasto chce 1600 MW, tyle co największe bloki w Europie. Szerszy rdzeń zrobi o trzy czwarte więcej ciepła.", Tune(Kind::Core, "Szerokość", [5.8, 6.0, 6.2])),
        s("Uruchom większy rdzeń", "W BWR pierwsza nie nadążyła turbina. Zgadnij, co zawiedzie tutaj.", Start),
        s("Patrz na stabilizator", "To zbiornik na lewo od reaktora. Przyjmuje nadmiar wody, gdy ta puchnie.", Do("1×", |a| ring(a) || plant(a, |p| p.scram.is_some_and(|s| s.0 == Trip::Pressure)))).raw().halt().show(swell)
            .needs(&[(|p| p.scram.is_some_and(|s| s.0 != Trip::Pressure), OTHER, "Od nowa")]),
        s("Wróć do projektu", "Wytwornica nie odebrała całego ciepła. Woda się rozgrzała i spuchła, ciśnienie skoczyło i automat zrobił SCRAM.", Do("Projekt", |a| ring(a) || a.run.is_none())).show(swell),
        s("Poszerz wytwornicę do 8 m", "W jej rurkach woda z reaktora oddaje ciepło i robi parę. Więcej rurek odbierze więcej ciepła.", Tune(Kind::Boiler, "Szerokość", [BOILER - 0.2, BOILER, BOILER + 0.2])),
        s("Ustaw pompę obiegową na 180%", "Większy rdzeń potrzebuje też więcej wody, a tę pcha pompa pod wytwornicą. Ze starą pompą woda w reaktorze miałaby 320 °C, a z mocniejszą 308 °C.", Boost(Role::ColdLeg, [1.7, 1.8, 2.0])),
        s("Uruchom jeszcze raz", "Ciepło ma już którędy wyjść z reaktora. Zgadnij, co zawiedzie teraz.", Start),
        s("Patrz na maszyny", "Reaktor pracuje. Para płynie do turbiny i skraplacza, których nikt nie powiększył.", Do("10×", |a| hall(a) || plant(a, |p| flooded(p) && p.scram.is_none() && p.power() < 0.65 * p.spec.rated))).raw().halt().show(output)
            .needs(&[(|p| p.scram.is_some() || !p.turbine_on && !flooded(p), OTHER, "Od nowa")]),
        s("Wróć do projektu", "Reaktor wytrzymał. Za to para zalała skraplacz i automat odciął turbinę. Dalej jest już tak samo jak w BWR.", Do("Projekt", |a| hall(a) || a.run.is_none())).show(output),
        s("Zrób 1600 MW", "Powiększ to, co nie nadąża. Liczby są w panelu Sprawdzenie projektu. Elektrownia ma dawać 1600 MW przez dziesięć minut.", Try(strong))
            .show(|r| vec![("Moc generatora", mw(r.plant.electric)), ("Czas pracy", format!("{} / 10 min", num((r.plant.time / 60.0).min(10.0), 0)))])
            .hint("", "Ustaw: szerokość turbiny 16 m, wysokość skraplacza 14,5 m, pompę chłodzącą na 45 t/s, szerokość chłodni 15,5 m.")
            .needs(&[(roomy, "Stabilizator jest już większy. Zmniejsz go z powrotem do 3,5 m, a za chwilę zobaczysz, po co on jest.", "Projekt")]),
        s("Wyłącz wielki reaktor", "Miasto ma swoje 1600 MW. Po SCRAM woda stygnie i się kurczy, a stabilizator oddaje jej swoją. Zgadnij, czy mu starczy.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).hold(1).show(spare),
        s("Patrz, ile wody zostanie", "Teraz to stabilizator oddaje swoją wodę reaktorowi.", Do("10×", |a| plant(a, |p| since(p) > 45.0))).hold(2).show(spare),
        s("Wróć do projektu", "Stabilizator jest prawie pusty, a ciśnienie spadło jak po pęknięciu rury. W większej wytwornicy jest więcej wody, więc i więcej się jej kurczy.", Do("Projekt", |a| a.run.is_none())).show(spare),
        s("Poszerz stabilizator do 5 m", "Zmieści dwa razy więcej wody i pary.", Tune(Kind::Pressurizer, "Szerokość", [CUSHION - 0.2, CUSHION, CUSHION + 0.2])),
        s("Uruchom z większym stabilizatorem", "Teraz wszystkie części pasują do rdzenia.", Start),
        s("Wyłącz reaktor jeszcze raz", "Ta sama próba. Zgadnij, ile wody zostanie tym razem.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(spare),
        s("Patrz na poziom wody", "Woda w obiegu stygnie tak samo jak przedtem.", Do("10×", |a| plant(a, |p| since(p) > 45.0))).hold(1).show(spare),
        s("Porównaj obie próby", "Przedtem zostało tylko kilka procent wody, a teraz ponad jedna czwarta. Ciśnienie też spadło mniej.", Read).show(spare),
    ],
    end: "W BWR para idzie prosto z reaktora do turbiny. W PWR po drodze są pompa obiegowa, wytwornica i stabilizator, więc one też muszą rosnąć z rdzeniem. Prawdziwe bloki tej wielkości mają po cztery wytwornice i cztery pompy obiegowe, a tu wystarcza po jednej, za to większej.",
};
