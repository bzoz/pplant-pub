//! Lekcje o paliwie: wodor z rozgrzanych koszulek, ich material i wzbogacenie uranu.

use super::*;
use crate::clad::Clad;
use crate::plant::Source;

/// Gotowy BWR z filtrem na upuscie.
pub(super) fn filtered() -> Plan {
    let mut p = Plan::preset(Fuel::Bwr);
    let id = p.equip(Kind::Filter, 0.0);
    if let Some(i) = p.item_mut(id) { i.at = [-130.0, 200.0] }
    p
}

fn kilos(v: f64) -> String {
    format!("{} kg", num(v, 0))
}
fn house(r: &Run) -> (&'static str, String) {
    ("Ciśnienie w obudowie", format!("{} bar", num(r.plant.containment, 1)))
}
fn fence(r: &Run) -> (&'static str, String) {
    ("Dawka na zewnątrz", sievert(r.plant.dose.outside))
}
/// Rdzen wysycha, a koszulki sie rozgrzewaja.
fn drying(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Rdzeń pod wodą", percent(1.0 - r.plant.bare())), ("Temperatura koszulek", deg(r.plant.dry))]
}
fn filling(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Wodór", kilos(r.plant.hydrogen)), house(r)]
}
fn venting(r: &Run) -> Vec<(&'static str, String)> {
    vec![house(r), fence(r)]
}

/// Dzien trzesienia ziemi od poczatku, jeszcze przed fala.
fn quake(a: &App) -> bool {
    a.run.as_ref().is_some_and(|r| r.fuku) && plant(a, |p| p.lost && !p.backup.flooded)
}
/// Koszulki plona w parze.
fn burning(a: &App) -> bool {
    plant(a, |p| p.dry > 1200.0)
}
/// Chwila, w ktorej lekcja porownuje trzy przebiegi: bez upustu jest juz po wybuchu.
const SAME: f64 = 3.5 * 3600.0;

pub const HYDROGEN: Course = Course {
    name: "Wodór pod dachem",
    about: "Dlaczego w Fukushimie wybuchły budynki. Tu wybuch jest częścią lekcji.",
    fuel: Fuel::Bwr,
    given: Given::Fix(filtered),
    calm: false,
    rough: true,
    steps: &[
        s("Uruchom elektrownię", "To BWR, taki jak w Fukushimie. Rdzeń jest w szczelnej obudowie, a obudowa stoi w zwykłym budynku z dachem. W grze widać tylko obudowę.", Start),
        s("Cofnij się do 11 marca 2011", "Jak uratować rdzeń, pokazuje lekcja Fukushima: przed falą. Tym razem nic nie ratuj. Zobaczysz, co dzieje się potem.", Do("Fukushima", quake)).fresh(),
        s("Poczekaj, aż rdzeń wyschnie", "Paliwo siedzi w cienkich rurkach z cyrkonu, czyli w koszulkach. Fala zabierze prąd i zwolni czas. Naciśnij wtedy 600× jeszcze raz.", Do("600×", burning)).show(drying),
        s("Zobacz, skąd bierze się wodór", "Powyżej 1200 °C cyrkon płonie w parze. Zabiera jej tlen, a zostaje wodór. Oddaje przy tym ciepło, więc koszulki robią się coraz gorętsze i wodoru przybywa coraz szybciej.", Read).halt()
            .show(|r| vec![("Temperatura koszulek", deg(r.plant.dry)), ("Wodór", kilos(r.plant.hydrogen))]),
        s("Patrz na obudowę", "Wodór zbiera się w obudowie i ciśnienie rośnie. Zapalić się tam nie może, bo w obudowie jest azot zamiast powietrza.", Do("600×", |a| plant(a, |p| p.containment > 4.1 || p.exploded))).show(filling),
        s("Zgadnij, gdzie wybuchnie", "Powyżej 4 barów obudowa zaczyna przepuszczać. Wodór ucieka z niej pod dach budynku, a tam jest powietrze. Wystarczy iskra.", Do("60×", |a| plant(a, |p| p.exploded)))
            .show(|r| vec![house(r), ("Wodór pod dachem", kilos(r.plant.loose))]),
        s("Patrz na dawkę", "Wybuchł wodór, a nie paliwo: reakcja ustała prawie trzy godziny temu. Popatrz jeszcze kilka minut na dawkę przy ogrodzeniu.", Do("60×", |a| plant(a, |p| p.exploded && p.time > SAME))).show(|r| vec![fence(r)]),
        s("Zapamiętaj dawkę", "Budynek stracił dach, a to, co wyszło ze stopionego paliwa, ucieka na zewnątrz. Zapamiętaj tę liczbę.", Read).halt().show(|r| vec![fence(r)]),
        s("Zacznij ten dzień jeszcze raz", "Rdzenia znów nie ratujemy. Tym razem ocalimy budynek.", Do("Fukushima", quake)).fresh(),
        s("Znów poczekaj na wodór", "Po fali naciśnij 600× jeszcze raz. Gdy koszulki zaczną płonąć, zatrzymamy czas.", Do("600×", burning)).show(drying),
        s("Otwórz upust", "To rura z obudowy prosto do komina. Gaz wyjdzie wysoko w powietrze, zamiast zbierać się pod dachem.", Do(VENT, |a| plant(a, |p| p.hatch))).halt().show(filling),
        s("Patrz na ciśnienie", "Rdzeń dalej się topi i robi wodór, ale ciśnienie zatrzyma się nisko i obudowa pozostanie szczelna.", Do("600×", |a| plant(a, |p| p.time > SAME && !p.exploded))).hold(1).show(venting),
        s("Policz, ile to kosztowało", "O tej porze poprzednio było już po wybuchu. Teraz budynek stoi, ale razem z wodorem wyleciało to, co wyszło ze stopionego paliwa. Dawka jest kilka razy mniejsza, a i tak ogromna.", Read).halt().show(venting),
        s("Wróć do projektu", "Gaz trzeba wypuścić, tylko najpierw oczyścić.", Do("Projekt", |a| a.run.is_none())),
        s("Postaw filtr upustu", "Gaz przejdzie w nim przez wodę i gęste sito. Zostanie tam prawie wszystko, co promieniotwórcze.", Place(Kind::Filter)),
        s("Uruchom jeszcze raz", "Ta sama elektrownia, a na upuście filtr.", Start),
        s("Zacznij ten dzień ostatni raz", "Teraz niczego nie otwieraj. Filtr zrobi to sam, zanim obudowa zacznie przepuszczać.", Do("Fukushima", quake)).fresh(),
        s("Poczekaj na filtr", "Po fali naciśnij 600× jeszcze raz. Patrz, jak ciśnienie dojdzie prawie do 4 barów i nagle spadnie.", Do("600×", |a| plant(a, |p| p.hatch && p.time > SAME && !p.exploded))).show(venting),
        s("Porównaj dawki", "Rdzeń stopił się tak samo, a dawka jest kilkaset razy mniejsza niż bez filtra. Wodór uszedł kominem, a reszta została w filtrze.", Read).halt().show(venting),
    ],
    end: "Rdzeń bez wody robi wodór i trzeba go wypuścić, zanim znajdzie powietrze. W Fukushimie wybuchły budynki trzech bloków. Upust otwierano tam ręcznie, w ciemności, a filtrów nie było. W PWR obudowa jest o wiele większa: w Three Mile Island wodór spalił się w środku, a ściany to wytrzymały.",
};

/// Siec i diesel odciete: nikt nie doleje wody.
fn dark(a: &App) -> bool {
    plant(a, |p| p.lost && !p.backup.on[Source::Diesel as usize])
}
/// Chwila, w ktorej lekcja porownuje cyrkon z ceramika. Warunek na temperature pilnuje, zeby rdzen naprawde byl bez wody.
fn parched(a: &App) -> bool {
    plant(a, |p| p.time > 5400.0 && p.dry > 1700.0)
}
/// Cyrkon: krok konczy sie dopiero wtedy, gdy zgadzaja sie liczby z karty, takze gdy gracz odcial prad pozniej.
fn scorched(a: &App) -> bool {
    parched(a) && plant(a, |p| p.hydrogen > 600.0 && p.melted() > 0.34)
}
fn shells(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Temperatura koszulek", deg(r.plant.dry)), ("Wodór", kilos(r.plant.hydrogen)), ("Stopiona część rdzenia", percent(r.plant.melted()))]
}
/// Ile z pelnej mocy daje rdzen i ile pretow jeszcze ja hamuje.
fn share(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Pręty wsunięte", percent(r.plant.rods)), ("Moc reaktora", mw(r.plant.power())), ("Pełna moc", mw(r.plant.spec.rated))]
}

pub const CLADDING: Course = Course {
    name: "Koszulki paliwa",
    about: "Cyrkon, stal czy ceramika? Rdzeń bez wody pokaże różnicę.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: true,
    steps: &[
        s("Uruchom elektrownię", "Pastylki uranu siedzą w cienkich rurkach, czyli w koszulkach. Zwykle są one z cyrkonu. Zabierzemy im wodę i zobaczymy, co z nich zostanie.", Start),
        s("Odetnij prąd", "Reaktor sam zrobi SCRAM, a pompy staną.", Do("Brak prądu", |a| plant(a, |p| p.lost))),
        s("Wyłącz diesla", "Teraz nic nie doleje wody.", Do("Diesle", dark)).hold(1),
        s("Patrz na koszulki", "Paliwo wygotuje wodę w godzinę, a potem koszulki zostaną w gorącej parze.", Do("600×", scorched)).hold(2).show(shells),
        s("Zapamiętaj wynik", "Minęło ponad półtorej godziny. Cyrkon płonie w parze i sam dokłada ciepła. Stopiła się ponad jedna trzecia rdzenia i powstało ponad 600 kg wodoru.", Read).halt().show(shells),
        s("Wróć do projektu", "Wymienimy koszulki na stalowe. Takie miały niektóre z pierwszych reaktorów.", Do("Projekt", |a| a.run.is_none())),
        s("Wybierz stal", "Stal w parze oddaje dziesięć razy mniej ciepła niż cyrkon, więc rdzeń topi się później. Wodór też robi. Gdzie jest drugi haczyk?", Pick(Kind::Core, "Stal", |i| i.clad == Clad::Steel)),
        s("Uruchom ze stalą", "Tym razem bez awarii. Zobaczymy zwykłą pracę.", Start).hold(1),
        s("Poczekaj kilka minut", "Automat próbuje dojść do pełnej mocy. Patrz na pręty.", Do("60×", |a| plant(a, |p| p.time > 300.0))).show(share),
        s("Zobacz, co zabrała stal", "Automat zatrzymał pręty na 22%, bo dalej nie dodają już mocy. Brakuje jej ok. 8%. Stal łapie neutrony, a cyrkon prawie nie. Pomogłoby mocniejsze paliwo, ale za nie też się płaci.", Read).show(share),
        s("Znów wróć do projektu", "Został trzeci materiał.", Do("Projekt", |a| a.run.is_none())),
        s("Wybierz ceramikę", "To węglik krzemu. Nie zabiera mocy i prawie nie reaguje z parą, ale kosztuje w grze 150 mln zł.", Pick(Kind::Core, "Ceramika", |i| i.clad == Clad::Carbide)),
        s("Uruchom z ceramiką", "Moc będzie pełna, więc od razu powtórzymy awarię.", Start).hold(1),
        s("Znowu odetnij prąd", "Ta sama awaria.", Do("Brak prądu", |a| plant(a, |p| p.lost))),
        s("Znowu wyłącz diesla", "Pompy znów stoją.", Do("Diesle", dark)).hold(1),
        s("Poczekaj tyle samo", "Woda wygotuje się tak samo szybko. Porównaj wodór.", Do("600×", parched)).hold(2).show(shells),
        s("Porównaj z cyrkonem", "Wodoru są tylko niecałe 2 kilogramy i nic się nie stopiło. Rdzeń jest jednak bardzo gorący i bez wody też się stopi, tylko trzy kwadranse później.", Read).halt().show(shells),
    ],
    end: "Ceramika nie zastąpi wody, ale daje czas na ratunek. Większość elektrowni ma dziś cyrkon, bo prawie nie łapie neutronów. Po Fukushimie zaczęto próby materiałów, które lepiej znoszą gorącą parę. W zwykłej grze koszulki wybierzesz, gdy klikniesz rdzeń BWR albo PWR.",
};

/// Czy w rdzeniu jest paliwo o tym wzbogaceniu [%]. Zero znaczy fabryczne.
fn grade(i: &Item, e: f32) -> bool {
    let now = if i.enrich > 0.0 { i.enrich } else { i.fuel.spec().feed.normal as f32 };
    (now - e).abs() < 0.05
}
fn stock(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = fuel(r);
    v.push(("Moc reaktora", mw(r.plant.power())));
    v
}

pub const ENRICHMENT: Course = Course {
    name: "Wzbogacanie uranu",
    about: "Dlaczego uran z kopalni nie wystarczy i co daje mocniejsze paliwo.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Włóż uran z kopalni", "Na tysiąc atomów uranu z kopalni tylko siedem to uran-235, który łatwo pęka. Reszta to uran-238, który głównie łapie neutrony. Ustaw 0,7%.", Pick(Kind::Core, "Wzbogacenie paliwa", |i| grade(i, 0.7))),
        s("Uruchom elektrownię", "Zgadnij, ile mocy da taki rdzeń.", Start).hold(1),
        s("Poczekaj kilka minut", "Automat wysunął pręty tak daleko, jak to coś daje. Patrz, co zrobi moc.", Do("60×", |a| plant(a, |p| p.time > 300.0))).show(share),
        s("Zobacz, czego brakuje", "Zostało kilka procent mocy. Neutrony łapie uran-238 i zwykła woda, więc nowych jest za mało. Uranu z kopalni używa CANDU, ale on ma ciężką wodę.", Read).show(share),
        s("Wróć do projektu", "Potrzeba więcej uranu-235.", Do("Projekt", |a| a.run.is_none())),
        s("Wzbogać uran", "Wirówki oddzielają część uranu-238, więc uranu-235 jest w reszcie więcej. Ustaw 4,2%. Podobne paliwo mają zwykłe elektrownie.", Pick(Kind::Core, "Wzbogacenie paliwa", |i| grade(i, 4.2))),
        s("Uruchom jeszcze raz", "Ten sam rdzeń, tylko uranu-235 jest w nim sześć razy więcej.", Start).hold(1),
        s("Sprawdź zapas", "Moc jest pełna, a część prętów siedzi w rdzeniu. To zapas: gdy uran-235 się zużyje, automat będzie je wysuwał. Starczy na niecałe osiem miesięcy.", Read).show(stock),
        s("Znów wróć do projektu", "Na czas wymiany paliwa BWR trzeba wyłączyć. Spróbujmy robić to rzadziej.", Do("Projekt", |a| a.run.is_none())),
        s("Dobierz paliwo na dwa lata", "Mocniejsze paliwo jest droższe, więc znajdź najsłabsze, które wystarczy na co najmniej dwa lata. Pod suwakiem jest napisane, na ile starczy.", Pick(Kind::Core, "Wzbogacenie paliwa", |i| grade(i, 5.0)))
            .hint("Wzbogacenie paliwa", "Przesuń suwak o jeden krok w prawo od 4,2%. Paliwo 5% wystarczy na prawie trzy lata."),
        s("Uruchom z nowym paliwem", "Zgadnij, czy mocy będzie więcej.", Start).hold(1),
        s("Porównaj oba paliwa", "Moc jest taka sama, bo automat trzyma ją na 100%. Pręty siedzą głębiej i łapią nadmiar neutronów. Będzie z czego dokładać przez prawie trzy lata.", Read).show(stock),
    ],
    end: "Mocniejsze paliwo nie daje więcej mocy, tylko wystarcza na dłużej. Zwykłe elektrownie używają najczęściej do 5%. Uran powyżej 20% pilnie się strzeże, bo nadaje się też na bombę. Pływają na nim niektóre okręty podwodne i przez wiele lat nie wymieniają paliwa.",
};
