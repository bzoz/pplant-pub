//! Lekcja o turbinie niskopreznej: osuszacz zabiera parze krople, a druga turbina wyciska z niej wiecej pradu.

use super::*;

fn staged() -> Plan {
    Plan::staged(Fuel::Bwr)
}
fn drops(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Woda w parze na końcu turbiny", format!("{:.0}%", 100.0 * r.plant.dampness())), ("Moc generatora", mw(r.plant.electric))]
}

const STILL: Need = (|p| !p.turbine_on, "Turbina stoi, więc nie ma czego mierzyć. Włącz ją z powrotem.", "Turbina");

pub const STAGE: Course = Course {
    name: "Turbina niskoprężna",
    about: "Osusz parę w połowie drogi i dołóż jej drugą turbinę na tym samym wale.",
    fuel: Fuel::Bwr,
    given: Given::Less(staged, &[Kind::LowTurbine]),
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Na razie ma jedną turbinę. Zmierzysz, ile daje prądu, a potem dobudujesz drugą.", Start),
        s("Zapamiętaj trzy liczby", "Para w turbinie stygnie i zaczyna się skraplać. Na końcu ponad jedna czwarta to już woda. Jej krople uderzają w łopatki i je hamują.", Read).show(drops).needs(&[STILL]),
        s("Wróć do projektu", "Trzeba zabrać parze wodę w połowie drogi, zanim zdąży narobić szkody.", Do("Projekt", |a| a.run.is_none())),
        s("Postaw turbinę niskoprężną", "Pod nią wisi osuszacz: blachy, na których zostają krople. Postaw ją na wale za turbiną. Generator sam się odsunie, a rury przepną się same.", Place(Kind::LowTurbine)),
        s("Uruchom ją", "Reaktora nie zmieniasz. Zgadnij, czy prądu przybędzie.", Start),
        s("Porównaj liczby", "Para na końcu ma 18% wody zamiast 27%, a prądu jest o ok. 55 MW więcej. Paliwa to nie kosztuje.", Read).show(drops).needs(&[STILL]),
        s("Znów wróć do projektu", "Długie łopatki dla rozprężonej pary są teraz w drugiej turbinie. Pierwsza może być mniejsza, a więc tańsza.", Do("Projekt", |a| a.run.is_none())),
        s("Zwęź pierwszą turbinę do 6 m", "Miała 9 m i sama musiała przepuścić całą parę. Dwie razem przepuszczają do 1,7 raza więcej niż pierwsza w pojedynkę.", Tune(Kind::Turbine, "Szerokość", [5.8, 6.0, 6.2])),
        s("Sprawdź, czy to wystarczy", "Bez drugiej turbiny tak wąska nie przyjęłaby całej pary i automat wyłączyłby reaktor.", Start),
        s("Policz zysk", "Prąd został, a jedna trzecia pierwszej turbiny zniknęła z rachunku. Dlatego największe zlecenia opłaca się budować z dwiema.", Read).show(drops).needs(&[STILL]),
    ],
    end: "Sprawdzenie projektu powie, gdy któraś turbina będzie za mała. Para z reaktora kulowego jest sucha do samego końca, więc tam osuszacz nic nie daje. Prawdziwe turbiny mają jeszcze przegrzewacz, który po osuszeniu dogrzewa parę.",
};
