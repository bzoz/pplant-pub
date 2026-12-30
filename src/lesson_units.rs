//! Lekcje o obudowie bezpieczenstwa i o generatorze.

use super::*;
use crate::app::sievert;

fn bwr() -> Plan {
    Plan::preset(Fuel::Bwr)
}
fn doses(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Dawka w obudowie", sievert(r.plant.dose.inside)), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]
}
fn fence(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Dawka na zewnątrz", sievert(r.plant.dose.outside)), ("Zwykle", sievert(crate::dose::NATURAL))]
}
fn output(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Obejście turbiny", percent(r.plant.bypass_shown())), ("Moc generatora", mw(r.plant.electric))]
}
fn shaft(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Obroty turbiny", percent(r.plant.speed)), ("Moc generatora", mw(r.plant.electric))]
}
fn torn(p: &Plant) -> bool {
    p.hole.is_some()
}

pub const HOUSE: Course = Course {
    name: "Obudowa bezpieczeństwa",
    about: "Ta sama pęknięta rura dwa razy: najpierw bez betonowych ścian dookoła reaktora, potem z nimi.",
    fuel: Fuel::Bwr,
    given: Given::Less(bwr, &[Kind::Containment]),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom bez obudowy", "Ten reaktor nie ma dookoła siebie żadnych ścian. Prąd zrobi tak samo dobrze.", Start),
        s("Wybierz awarię", "Pęknie rura, którą para płynie do turbiny.", Do("Pęknięcie rury", |a| a.breaking || plant(a, torn))),
        s("Rozerwij rurę przy reaktorze", "Zaznaczone miejsce leży przed zaworem, więc zawór nie zatrzyma pary.", Do("Rura przed zaworem", |a| plant(a, torn))).hold(1),
        s("Patrz na dawkę przy ogrodzeniu", "Para prosto z reaktora jest trochę promieniotwórcza.", Do("10×", |a| plant(a, |p| p.scram.is_some() && p.dose.outside > 0.5))).hold(2).show(fence),
        s("Zobacz, co się stało", "Automat wyłączył reaktor, a rdzeń jest cały i pod wodą. Mimo to dawka na zewnątrz wzrosła pięć razy. Nic nie stało parze na drodze.", Read).show(fence),
        s("Wróć do projektu", "Dołożymy ostatnią ścianę.", Do("Projekt", |a| a.run.is_none())),
        s("Postaw obudowę", "To grube ściany z betonu i stali. Reaktor ma się znaleźć w środku.", Place(Kind::Containment)),
        s("Dodaj drogę ucieczki pary", "Na dnie obudowy jest basen z wodą. Gdy ciśnienie w reaktorze będzie za duże, para ucieknie tędy i skropli się w wodzie.", Join(Role::Relief, (Kind::Vessel, 1), (Kind::Containment, 0), TRACK)),
        s("Wstaw zawór bezpieczeństwa", "Bez obudowy nie było go gdzie podłączyć. Otworzy się sam, gdy ciśnienie będzie za duże.", Gear(Kind::Relief, Role::Relief)),
        s("Uruchom z obudową", "Reszta elektrowni jest taka sama.", Start),
        s("Wybierz tę samą awarię", "Zgadnij, gdzie teraz wzrośnie dawka.", Do("Pęknięcie rury", |a| a.breaking || plant(a, torn))),
        s("Rozerwij rurę w tym samym miejscu", "Teraz leży ono w środku obudowy.", Do("Rura przed zaworem", |a| plant(a, torn))).hold(1),
        s("Patrz na dwa mierniki", "Jeden jest w obudowie, a drugi przy ogrodzeniu.", Do("10×", |a| plant(a, |p| p.scram.is_some() && p.dose.inside > 60.0))).hold(2).show(doses),
        s("Porównaj obie próby", "W obudowie dawka rośnie, a na zewnątrz ani drgnęła. Para skropli się na ścianach i w basenie na dnie.", Read).show(doses),
    ],
    end: "Obudowa nie ratuje rdzenia, tylko ludzi dookoła. W Czarnobylu takiej nie było. W Three Mile Island stopiła się prawie połowa rdzenia, a obudowa zatrzymała prawie wszystko. Zbyt duże ciśnienie może jednak rozerwać i ją. Wtedy pomaga filtr upustu z lekcji Przejdź próby awarii.",
};

pub const GRID: Course = Course {
    name: "Generator i sieć",
    about: "Turbina się kręci, a prądu nie ma. Postaw generator, odłącz go od sieci i połącz z powrotem.",
    fuel: Fuel::Bwr,
    given: Given::Less(bwr, &[Kind::Generator]),
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom bez generatora", "Są reaktor, turbina i chłodnia. Na końcu wału turbiny brakuje jednej maszyny.", Start),
        s("Patrz, dokąd idzie para", "Generator stawia opór, a bez niego wał rozpędza się za bardzo. Automat zaraz odetnie turbinę i puści parę obejściem.", Do("10×", |a| plant(a, |p| !p.turbine_on && p.power() < 0.65 * p.spec.rated))).show(output),
        s("Policz prąd", "Zero. Reaktor zszedł do ok. 60% mocy, a całe jego ciepło trafia obejściem do skraplacza i do chłodni.", Read).show(output),
        s("Wróć do projektu", "Trzeba zamienić ruch wału w prąd.", Do("Projekt", |a| a.run.is_none())),
        s("Postaw generator", "Stoi na tym samym wale co turbina. W środku kręci się magnes, a jego ruch robi prąd w zwojach drutu dookoła.", Place(Kind::Generator)),
        s("Uruchom z generatorem", "Teraz para ma co robić.", Start),
        s("Odłącz się od sieci", "Prąd odpływa do sieci, czyli do wszystkich domów i fabryk. Udaj awarię linii i odłącz elektrownię.", Do("Sieć", |a| plant(a, |p| !p.grid))).show(shaft),
        s("Patrz na wał i reaktor", "Prąd nie ma dokąd płynąć, więc automat odciął turbinę i wał zwalnia. Zgadnij, co zrobi reaktor.", Do("10×", |a| plant(a, |p| !p.grid && p.speed < 0.75))).hold(1).show(|r| vec![("Obroty turbiny", percent(r.plant.speed)), ("Moc reaktora", mw(r.plant.power()))]),
        s("Włącz turbinę", "Reaktor czeka na ok. 60% mocy i wysyła parę obejściem. Linia jest naprawiona, więc wpuść parę na łopatki.", Do("Turbina", |a| plant(a, |p| p.turbine_on))).show(shaft),
        s("Poczekaj na pełne obroty", "Napięcie w sieci zmienia kierunek dokładnie 100 razy na sekundę. Wał musi obracać się w tym samym rytmie.", Do("60×", |a| plant(a, |p| p.in_step() || p.grid))).hold(1).show(shaft),
        s("Połącz się z siecią", "Obroty się zgadzają. Gdyby połączyć się za wcześnie, sieć szarpnęłaby wałem, dlatego automat odciąłby turbinę.", Do("Sieć", |a| plant(a, |p| p.grid))).hold(2).show(shaft),
        s("Poczekaj na pełną moc", "Obejście się zamyka, cała para wraca do turbiny, a reaktor znów przyspiesza.", Do("60×", |a| plant(a, |p| p.grid && p.power() > 0.97 * p.spec.rated))).hold(1).show(output),
    ],
    end: "Reaktor ani razu się nie wyłączył. Dlatego każda elektrownia ma obejście: awaria linii nie musi oznaczać wielu godzin nowego rozruchu. Gdy sieć zniknie razem z zasilaniem pomp, jest gorzej. O tym jest lekcja Gdy zabraknie prądu.",
};
