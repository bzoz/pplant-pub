//! Lekcje o wyciekach i o ich najgorszym koncu: dziura w basenie, rura parowa w PWR i stopiony rdzen.

use super::*;
use crate::app::{becquerel, sievert};
use crate::plant::Source;

/// Czy pekla ta rura.
fn torn(a: &App, role: Role) -> bool {
    a.run.as_ref().is_some_and(|r| r.hole.is_some_and(|h| h.2 == role) && r.plant.hole.is_some())
}
/// Od pekniecia rury minelo tyle sekund.
fn since(p: &Plant) -> f64 {
    p.events.iter().rev().find(|e| e.1 == "Pęka rura").map_or(0.0, |e| p.time - e.0)
}
fn fresh(a: &App) -> bool {
    plant(a, |p| p.hole.is_none() && !p.lost && p.scram.is_none())
}
fn pool(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = depth(r);
    v.push(("Dawka na zewnątrz", sievert(r.plant.dose.outside)));
    v
}

pub const POOL: Course = Course {
    name: "Dziura w basenie",
    about: "Woda ucieka z reaktora szkolnego. O wszystkim decyduje to, jak wysoko pękła rura.",
    fuel: Fuel::Pool,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom reaktor", "Rdzeń stoi na dnie, a nad nim jest ponad pięć metrów wody. Woda go chłodzi i zatrzymuje promieniowanie.", Start),
        s("Wybierz awarię", "Rozerwiemy rurę, którą ciepła woda wypływa z basenu. Zgadnij, ile wody zostanie.", Do("Pęknięcie rury", |a| a.breaking || torn(a, Role::PoolOut))),
        s("Rozerwij górną rurę", "Jest przyłączona wysoko, pięć metrów nad dnem.", Do("Rura z basenu", |a| torn(a, Role::PoolOut))).hold(1),
        s("Patrz na poziom wody", "Dziury nikt nie zatka i nikt nie doleje wody.", Do("60×", |a| plant(a, |p| since(p) > 540.0))).hold(2).show(pool),
        s("Zobacz, gdzie stanęła woda", "Woda opadła do przyłącza rury i dalej nie ucieka. Powyżej dziury już jej nie ma, a ta poniżej nie ma jak wypłynąć. Nad rdzeniem zostały prawie cztery metry.", Read).show(pool),
        s("Zacznij od nowa", "Jest jeszcze druga rura.", Do("Od nowa", fresh)).fresh(),
        s("Wybierz tę samą awarię", "Dolną rurą wraca chłodna woda. W basenie ta rura schodzi aż na dno. Zgadnij, czy wyssie wodę do końca.", Do("Pęknięcie rury", |a| a.breaking || torn(a, Role::PoolIn))),
        s("Rozerwij dolną rurę", "Wchodzi do basenu metr niżej niż górna, ale też nad rdzeniem.", Do("Rura do basenu", |a| torn(a, Role::PoolIn))).hold(1),
        s("Naciśnij SCRAM", "Nie czekaj na automat. Pompa stoi, więc rdzeń schłodzi tylko ta woda, która zostanie.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(pool),
        s("Patrz na wodę i dawkę", "Reakcja zgasła, a woda ucieka dalej.", Do("60×", |a| plant(a, |p| p.level() < 4.05))).hold(2).show(pool),
        s("Zobacz, co zatrzymało wodę", "Rura ciągnęła wodę z dna jak słomka. Gdy lustro opadło do jej wejścia, przez mały otwór u góry wpadło powietrze i ssanie ustało. Nad rdzeniem zostało ponad 2,7 metra wody, więc dawka się nie zmieniła.", Read).show(pool),
    ],
    end: "Basen opróżnia się tylko do miejsca, w którym wchodzi pęknięta rura, dlatego wszystkie rury wchodzą wysoko nad rdzeniem. Bez małego otworu dolna rura wyssałaby wodę aż do dna. Goły rdzeń by się nie stopił, bo jest mały, ale nic nie zatrzymałoby jego promieniowania.",
};

fn chill(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Woda w reaktorze ma", deg(r.plant.primary.t)), ("Pręty wsunięte", percent(r.plant.rods))]
}
fn boron(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Woda w reaktorze ma", deg(r.plant.primary.t)), ("Bor w wodzie", format!("{} ppm", num(r.plant.boron, 0))), ("Wyciek", format!("{} kg/s", num(r.plant.leak, 0)))]
}
/// Pekla rura parowa przed zaworem albo za nim.
fn split(a: &App, behind: bool) -> bool {
    torn(a, Role::Main) && plant(a, |p| p.guards == behind)
}
const WATCH: Need = (|p| !p.auto, "Mocy pilnuje automat, a teraz jest wyłączony.", "Automat");
/// Automat przy 30% trzyma prety w tych granicach, a bor stoi.
const STIRRED: Need = (|p| p.scram.is_none() && (!(0.10..0.23).contains(&p.rods) || (p.boron_set - p.boron).abs() > 5.0), "Pręty albo bor się zmieniły, więc nie wiadomo, skąd zmiana mocy. Zacznij od nowa i ich nie ruszaj.", "Od nowa");
const DOSED: Need = (|p| !p.injection_ok, "Wtrysk jest wyłączony, a to on dolewa wodę z borem. Włącz go.", "Wtrysk awaryjny");

pub const STEAM: Course = Course {
    name: "Pęknięta rura parowa w PWR",
    about: "Para ucieka z wytwornicy. Sprawdź, co zrobi z tym reaktor i po co w wodzie jest bor.",
    fuel: Fuel::Pwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To PWR. Para powstaje w wytwornicy i zabiera ciepło wodzie z reaktora. Dziura w rurze parowej nie wypuści więc wody z rdzenia.", Start),
        s("Zmniejsz moc", "Ustaw 30%. Turbina bierze wtedy mało pary, więc łatwiej zobaczyć, ile zabiera dziura.", Set("Moc zadana", |r| r.plant.target, [0.27, 0.30, 0.33])).calm().needs(&[WATCH]),
        s("Poczekaj, aż moc spadnie", "Automat robi to powoli.", Do("60×", |a| plant(a, |p| p.power() < 0.298 * p.spec.rated && (p.boron_set - p.boron).abs() < 1.0))).hold(1).calm().show(reactor).needs(&[WATCH]),
        s("Wyłącz automat", "Automat od razu zrobiłby SCRAM. My chcemy zobaczyć, co zrobi sam reaktor.", Do("Automat", |a| plant(a, |p| !p.auto))).calm(),
        s("Wyłącz wtrysk", "Para w obudowie od razu by go uruchomiła, a on dolewa bor, który hamuje reakcję.", Do("Wtrysk awaryjny", |a| plant(a, |p| !p.injection_ok))).hold(1).calm(),
        s("Wybierz awarię", "Od teraz nie ruszaj prętów. Zgadnij: moc spadnie czy wzrośnie?", Do("Pęknięcie rury", |a| a.breaking || split(a, false))).hold(2).calm(),
        s("Rozerwij rurę przed zaworem", "To kawałek między wytwornicą a zaworem, więc zawór tej dziury nie odetnie.", Do("Rura przed zaworem", |a| split(a, false))).hold(3).calm(),
        s("Patrz na moc", "Para ucieka, wytwornica stygnie i chłodzi wodę w reaktorze.", Do("10×", |a| split(a, false) && plant(a, |p| since(p) > 45.0 && p.power() > 0.33 * p.spec.rated))).hold(1).calm().show(chill).needs(&[STIRRED]),
        s("Znajdź, co dodało mocy", "Pręty stoją, a mocy przybyło ponad 100 MW. Woda ostygła o ok. 9 °C. Chłodna woda jest gęstsza i lepiej spowalnia neutrony, a powolne łatwiej rozbijają uran.", Read).halt().show(chill),
        s("Naciśnij SCRAM", "Najpierw zgaś reakcję.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(chill),
        s("Włącz wtrysk", "W prawdziwej elektrowni nikt by go nie wyłączał. Niech teraz zrobi swoje.", Do("Wtrysk awaryjny", |a| plant(a, |p| p.injection_ok))).hold(1).show(boron),
        s("Poczekaj cztery minuty", "Para dalej ucieka i woda dalej stygnie. Patrz, co dolewa wtrysk.", Do("60×", |a| plant(a, |p| p.scram.is_some_and(|s| p.time - s.1 > 240.0)))).hold(2).show(boron).needs(&[DOSED]),
        s("Zobacz, po co jest bor", "Woda ostygła o ponad 100 °C, a to osłabia hamowanie. Pręty wystarczyły, ale gdyby jeden się zaciął, reakcja mogłaby wrócić. Dlatego wtrysk dolewa bor.", Read).show(boron),
        s("Zacznij od nowa", "Teraz rura pęknie po drugiej stronie zaworu.", Do("Od nowa", |a| fresh(a) && plant(a, |p| p.auto))).fresh(),
        s("Wybierz awarię drugi raz", "Automat jest włączony. Zgadnij, co zrobi najpierw.", Do("Pęknięcie rury", |a| a.breaking || split(a, true))),
        s("Rozerwij rurę za zaworem", "Ta dziura jest już poza obudową.", Do("Rura za zaworem", |a| split(a, true))).hold(1),
        s("Patrz na wyciek", "Zawór na rurze parowej zamyka się w kilka sekund.", Do("1×", |a| split(a, true) && plant(a, |p| since(p) > 8.0 && p.leak < 1.0))).hold(2).show(boron),
        s("Porównaj obie dziury", "Zawór odciął dziurę i wyciek ustał. Wytwornica została pełna pary, więc nie wychłodzi reaktora. Wtrysk i bor nie były potrzebne.", Read).show(boron),
    ],
    end: "Pęknięta rura parowa nie zabiera wody z rdzenia, tylko go wychładza. Najpierw SCRAM, potem zamknij zawór, a wtrysk zostaw włączony. Gdy zawór nie odetnie dziury, prawdziwa załoga odcina też wodę do uszkodzonej wytwornicy i chłodzi reaktor pozostałymi.",
};

fn on(p: &Plant, s: Source) -> bool {
    p.backup.on[s as usize]
}
fn dark(a: &App) -> bool {
    plant(a, |p| p.lost && !on(p, Source::Diesel))
}
fn molten(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Stopione paliwo", percent(p.melted())), ("Ciśnienie w obudowie", format!("{} bar", num(p.containment, 1))), ("Dawka na zewnątrz", sievert(p.dose.outside))]
}
/// Ile jodu zostalo w obudowie, a ile wyszlo.
fn kept(r: &Run) -> Vec<(&'static str, String)> {
    let v = r.plant.dose.iodine(r.plant.spec.rated);
    vec![("Stopione paliwo", percent(r.plant.melted())), ("Jod w obudowie", becquerel(v[1])), ("Uciekło na zewnątrz", becquerel(v[2]))]
}
const SIEVE: Need = (|p| !on(p, Source::Filter), "Filtr jest wyłączony. Bez niego obudowa zacznie przepuszczać, więc go włącz.", "Filtr");
const BURNT: Need = (|p| p.fallen, "Dno zbiornika już się przepaliło. Zacznij od nowa i włącz diesla wcześniej.", "Od nowa");

pub const MELT: Course = Course {
    name: "Stopiony rdzeń",
    about: "Rdzenia nie da się już uratować. Teraz liczy się tylko to, ile z niego wyjdzie na zewnątrz.",
    fuel: Fuel::Bwr,
    given: Given::Less(uranium::filtered, &[]),
    calm: false,
    rough: true,
    steps: &[
        s("Uruchom elektrownię", "Między paliwem a ludźmi są trzy ściany: koszulki paliwa, stalowy zbiornik i obudowa. Zgadnij, które wytrzymają.", Start),
        s("Odetnij prąd", "Reaktor sam zrobi SCRAM, a pompy staną.", Do("Brak prądu", |a| plant(a, |p| p.lost))),
        s("Wyłącz diesla", "Teraz nic nie doleje wody.", Do("Diesle", dark)).hold(1),
        s("Poczekaj, aż paliwo się stopi", "Woda wygotuje się po godzinie. Potem pójdzie szybko.", Do("600×", |a| plant(a, |p| p.melted() > 0.25))).hold(2).show(molten).needs(&[SIEVE]),
        s("Policz ściany", "Pierwsza ściana padła: koszulki się spaliły. Stopione paliwo spływa na dno stalowego zbiornika. Zgadnij, czy stal je utrzyma.", Read).halt().show(molten),
        s("Poczekaj na dno zbiornika", "Patrz też na ciśnienie w obudowie.", Do("600×", |a| plant(a, |p| p.fallen && p.time > 3.0 * 3600.0))).hold(3).show(molten).needs(&[SIEVE]),
        s("Znajdź ostatnią ścianę", "Paliwo przepaliło stal i leży na betonie. Została obudowa. Ciśnienie rozszczelniłoby i ją, ale filtr wypuszcza gaz, a zatrzymuje pył.", Read).halt().show(molten),
        s("Sprawdź, dokąd trafił jod", "Jod-131 z paliwa jest po awarii najgroźniejszy dla ludzi w okolicy.", Do("Dawka na zewnątrz", |a| a.topic == 13)).show(kept),
        s("Porównaj z Fukushimą", "Stopiła się większość rdzenia, a prawie cały jod został w obudowie. W Fukushimie, z trzech bloków bez filtrów, wyszło go setki razy więcej.", Read).show(kept),
        s("Zacznij od nowa", "Ta sama awaria, ale tym razem włączysz diesla w trakcie topienia.", Do("Od nowa", fresh)).fresh(),
        s("Znowu odetnij prąd", "Pompy znów stoją.", Do("Brak prądu", |a| plant(a, |p| p.lost))),
        s("Znowu wyłącz diesla", "Teraz nic nie doleje wody.", Do("Diesle", dark)).hold(1),
        s("Poczekaj, aż stopi się ćwierć rdzenia", "Tego paliwa nic już nie naprawi.", Do("600×", |a| plant(a, |p| p.melted() > 0.25))).hold(2).show(molten).needs(&[SIEVE]),
        s("Włącz diesla", "Zgadnij, czy woda jeszcze coś da.", Do("Diesle", |a| plant(a, |p| p.lost && on(p, Source::Diesel)))).halt().show(molten).needs(&[BURNT]),
        s("Poczekaj, aż paliwo zastygnie", "Wtrysk zalewa stopione paliwo wodą.", Do("600×", |a| plant(a, |p| p.lost && on(p, Source::Diesel) && !p.fallen && p.slag_t < 1000.0 && p.bare() == 0.0))).hold(1).show(molten)
            .needs(&[BURNT, (|p| !p.injection_ok, "Wtrysk jest wyłączony, a bez niego nikt nie dolewa wody. Włącz go.", "Wtrysk awaryjny"), SIEVE]),
        s("Porównaj obie próby", "Stopiła się ponad jedna trzecia rdzenia, ale paliwo zastygło pod wodą i stal wytrzymała. Prawie cały jod został w środku. Tak samo skończyło się w Three Mile Island.", Read).halt().show(kept),
    ],
    end: "Woda jest potrzebna nawet wtedy, gdy rdzeń już się topi. Każda ściana, którą obronisz, zmniejsza awarię. Najgorszą próbę awarii zdaje projekt, z którego wyjdzie najwyżej jedna tysięczna jodu. Co dzieje się bez filtra, pokazuje lekcja Wodór pod dachem.",
};
