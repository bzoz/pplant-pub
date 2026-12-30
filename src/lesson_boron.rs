//! Wymiana paliwa w PWR: swieze paliwo trzyma w rownowadze bor rozpuszczony w wodzie.

use super::crane::{crew, hall, part, refill, stored, strip, unload, build};
use super::*;

/// Tyle dni przepracowal reaktor, gdy zaloga oddaje go do wymiany paliwa.
const LONG_RUN: f64 = 285.0;

fn acid(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Bor w wodzie", format!("{} ppm", num(p.boron, 0))), ("Pręty wsunięte", percent(p.rods)), ("Paliwa starczy na ok.", format!("{} {}", num(p.left(), 0), tr("dni")))]
}
/// Zaloga prowadzi reaktor az do konca paliwa.
fn wear(r: &mut Run) {
    while r.plant.days < LONG_RUN && r.plant.month() {}
}

/// Miesiac mozna przeskoczyc tylko przy spokojnej pracy.
const RESTLESS: Need = (|p| !p.steady(), "Miesiąc przeskoczysz tylko wtedy, gdy reaktor spokojnie pracuje, a teraz coś mu w tym przeszkadza. Zacznij ten kawałek od nowa.", "Od nowa");

pub const BORON: Course = Course {
    name: "Wymiana paliwa w PWR",
    about: "Świeże paliwo daje za dużo neutronów, a pręty są prawie całe wysunięte. Zobacz, co je łapie.",
    fuel: Fuel::Pwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To PWR. Paliwo wkłada się raz na wiele miesięcy, więc na początku jest go w rdzeniu za dużo. Coś musi łapać nadmiar neutronów.", Start),
        s("Znajdź bor", "Prętów prawie nie ma w rdzeniu, a neutrony i tak coś łapie. To bor rozpuszczony w wodzie. Naciśnij jego wskaźnik.", Do("Bor w wodzie", |a| a.topic == 8)).show(acid),
        s("Otwórz mapę rdzenia", "Na niej przeskoczysz w czasie.", Do("Rdzeń", |a| a.map)),
        s("Pokaż zużycie", "Im dłużej kaseta pracuje, tym mniej zostaje w niej uranu, który łatwo pęka.", Do("Zużycie", |a| a.map && a.layer == 4)).hold(1),
        s("Przeskocz miesiąc", "Zapamiętaj, ile jest boru. Zgadnij, co zrobi z nim automat, gdy paliwa ubędzie.", Do("Miesiąc pracy", |a| plant(a, |p| p.days > 20.0))).hold(2).show(acid).needs(&[RESTLESS]),
        Step { crew: Some(wear), ..s("Zobacz, co zniknęło", "Automat co dzień dolewał czystej wody, a pręty stały prawie w miejscu. Załoga przepracowała tak jeszcze dziewięć miesięcy. Boru już nie ma, a paliwa starczy na tydzień.", Read).show(acid) },
        s("Otwórz wymianę paliwa", "Czas wymienić paliwo. Nad reaktorem jeździ suwnica, a obok jest basen.", Do(FUEL, |a| a.in_hall())),
        s("Otwórz reaktor", "Reaktor najpierw stanie i ostygnie. Zgadnij, co w tym czasie zrobi załoga z borem.", Crane(|a| plant(a, |p| p.outage), |h, p| if p.outage { To::Wait } else { strip(h, p) })),
        s("Zobacz, ile jest boru", "Aż 2500 ppm, czyli 2,5 grama w każdym kilogramie wody. Otwarty rdzeń BWR trzymają same pręty. Tutaj pomaga im bor, więc zapas bezpieczeństwa jest kilka razy większy.", Read).show(|r| vec![("Bor w wodzie", format!("{} ppm", num(r.plant.boron, 0))), ("Pręty wsunięte", percent(r.plant.rods))]),
        s("Odstaw świeżą kasetę w basenie", "Zielone kasety są świeże. Pierwsze kliknięcie wysyła hak w to miejsce, drugie chwyta albo puszcza.", Crane(|a| hall(a, |h, _| stored(h) || h.changed > 0), unload)),
        s("Odsłoń rdzeń", "Zdejmij po kolei trzy rzeczy: płytę osłonową, pokrywę i prowadnice prętów. W BWR pod pokrywą był separator z osuszaczem. Tu para powstaje poza reaktorem, więc ich nie ma.", Crane(|a| hall(a, |h, _| h.open() && part(h).is_none() || h.changed > 0), strip)),
        s("Wymień najstarszą kasetę", "Najciemniejsza pracowała najdłużej. Odłóż ją do basenu, a w puste miejsce wstaw zieloną.", Crane(|a| hall(a, |h, _| h.changed > 0 && h.gaps() == 0 && h.load.is_none()), refill)),
        Step { crew: Some(crew), ..s("Policz zapas", "Załoga wymieniła jeszcze trzy kasety i wstawiła prowadnice prętów. Prawdziwy PWR ma ok. 200 kaset i co półtora roku wymienia mniej więcej co trzecią.", Read).show(acid) },
        s("Zamknij reaktor", "Załóż pokrywę i płytę osłonową, a potem naciśnij Zamknij reaktor. Zgadnij, ile boru będzie potrzeba przy świeżym paliwie: mniej czy więcej niż na początku lekcji.", Crane(|a| plant(a, |p| !p.outage), build)),
        s("Porównaj bor", "Na początku było 800 ppm, przed wymianą zero, a teraz potrzeba ponad dwa razy więcej niż na początku. Świeże paliwo daje więcej neutronów, a zimny reaktor bez ksenonu jeszcze więcej.", Read).show(acid),
    ],
    end: "Bor w PWR to hamulec, który powoli puszcza: co miesiąc jest go mniej, bo paliwo słabnie. Gdy się skończy, trzeba wymienić paliwo. W BWR boru w wodzie na co dzień nie ma: moc reguluje się tam prętami i przepływem wody. Bor czeka tylko w zbiorniku na wypadek awarii.",
};
