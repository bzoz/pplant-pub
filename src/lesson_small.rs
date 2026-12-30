//! Lekcja o tym, dlaczego male reaktory sie powiela: wysokie zloze zjada prad dmuchawa, a szerokie nie stygnie samo.

use super::*;

/// Zloze dwa razy wyzsze niz w gotowcu.
fn tall() -> Plan {
    grown([80.0, 440.0])
}
/// Zloze o 3/8 szersze: tez prawie dwa razy wiecej kul.
fn wide() -> Plan {
    grown([110.0, 220.0])
}
fn plain() -> Plan {
    Plan::preset(Fuel::Pebble)
}
fn grown(core: V2) -> Plan {
    let mut p = crate::order::around(Fuel::Pebble, core, &[], false);
    // Skraplacz tej wielkosci, ale nizszy i szerszy, bo wysoki wchodzilby na generator.
    if let Some(i) = p.items.iter_mut().find(|i| i.kind == Kind::Condenser) {
        i.at[1] += i.size[1] - 230.0;
        i.size = [340.0, 230.0];
    }
    // Turbina jest dwa razy dluzsza i rosnie w lewo, na zawor pary. Dlatego odsuwa sie razem ze wszystkim, co stoi dalej.
    let over = p.first(Kind::Turbine).map_or(0.0, |t| t.size[0] - 180.0);
    for i in &mut p.items { if i.kind == Kind::Turbine || i.at[0] > 640.0 { i.at[0] += over } }
    for v in p.pipes.iter_mut().flat_map(|q| &mut q.via) { if v[0] > 640.0 { v[0] += over } }
    p.settle(&plain());
    p
}
/// Pracuje elektrownia ze zlozem o takiej mocy cieplnej i ma cale rury.
fn whole(a: &App, mw: std::ops::Range<f64>) -> bool {
    plant(a, |p| p.hole.is_none() && p.scram.is_none() && mw.contains(&p.spec.rated))
}

fn bill(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Moc reaktora", mw(p.power())), ("Bierze dmuchawa", mw(p.blowing())), ("Moc generatora", mw(p.electric))]
}
fn heat(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Czas pracy", format!("{} h", num(r.plant.time / 3600.0, 1))), ("Najgorętsza kula", deg(r.plant.dry)), ("Granica", deg(1620.0))]
}

pub const SMALL: Course = Course {
    name: "Dwa małe zamiast jednego",
    about: "Zrób z reaktora z kulami olbrzyma, raz wyższego, a raz szerszego. Zgadnij, co pójdzie nie tak.",
    fuel: Fuel::Pebble,
    given: Given::Less(tall, &[]),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom wysoki reaktor", "Zwykły HTR daje ok. 93 MW prądu, a miasto chce dwa razy tyle. Ten jest dwa razy wyższy, więc ma dwa razy więcej kul i ciepła. Zgadnij, ile da prądu.", Start).site(tall),
        s("Policz prąd", "Ciepła jest dwa razy więcej, a prądu nie. Dwa zwykłe reaktory dałyby 185 MW, a ten daje ok. 165 MW. Resztę bierze dmuchawa, która tłoczy hel.", Read).show(bill),
        s("Zobacz, co robi dmuchawa", "Hel przeciska się między kulami. Tu ma dwa razy dłuższą drogę i płynie dwa razy szybciej. Dlatego dmuchawa bierze ok. 29 MW zamiast 4 MW.", Read).show(bill),
        s("Przejdź do szerokiego reaktora", "Ten nie jest wyższy, tylko szerszy. Hel ma w nim więcej miejsca. Przycisk Od nowa cię do niego przeniesie.", Do("Od nowa", |a| whole(a, 450.0..490.0))).fresh().site(wide),
        s("Sprawdź dmuchawę", "Teraz bierze tylko ok. 7 MW, a prądu jest ok. 175 MW. Wygląda dobrze. Ale ten reaktor ma jeszcze przeżyć awarię.", Read).show(bill),
        s("Rozerwij rurę z helem", "Hel ucieknie i nikt nie doleje nowego. Resztę gazu tłoczy jeszcze dmuchawa.", Do("Pęknięcie rury", |a| plant(a, |p| p.hole.is_some()))),
        s("Odetnij prąd", "Stanie też dmuchawa. Ciepło z kul musi samo wyjść przez ścianę zbiornika. Zgadnij, czy zdąży.", Do("Brak prądu", |a| plant(a, |p| p.hole.is_some() && p.lost))),
        s("Patrz na najgorętszą kulę", "Kule w środku mają teraz dalej do ściany. Potrwa to pół doby, a na ekranie minutę.", Do("600×", |a| plant(a, |p| p.hole.is_some() && p.bed.top > 1625.0))).hold(1).show(heat),
        s("Porównaj z granicą", "Do 1620 °C otoczki ziarenek trzymają całą promieniotwórczość. Kule w środku są już gorętsze. Reaktor jest za gruby, żeby stygnąć sam.", Read).show(heat).halt(),
        s("Wróć do zwykłego reaktora", "Jest wąski, więc stygnie sam. Jest też niski, więc dmuchawa bierze mało.", Do("Od nowa", |a| whole(a, 240.0..260.0))).fresh().site(plain),
        s("Postaw obok drugi taki sam", "Dwa dadzą 185 MW. Każdy ostygnie sam, tak jak jeden. A gdy jeden stanie do naprawy, drugi dalej robi prąd.", Read).show(bill),
    ],
    end: "Tak zrobiono naprawdę. W Chinach najpierw planowano jeden duży reaktor z kulami. Potem zamieniono go na dwa mniejsze, które napędzają jedną turbinę. Sam zbudujesz dwa takie bloki w zleceniu Wyspa.",
};
