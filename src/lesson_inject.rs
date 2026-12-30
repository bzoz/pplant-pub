//! Lekcje o wtrysku awaryjnym: zepsuta pompa, zapas wody, ktory sie konczy, i pompa, ktora wciaga pare.

use super::*;
use super::more::cut;
use super::rescue::leak_next;
use super::same::{duty, mended, since, watch};
use crate::plant::{Break, STOCK};
use crate::shift::{Mishap, Place as Spot, Shift};

fn flow(v: f64) -> String {
    format!("{} kg/s", num(v, 0))
}
fn tons(kg: f64) -> String {
    format!("{} t", num(kg / 1000.0, 0))
}
fn pouring(r: &Run) -> (&'static str, String) {
    ("Wtrysk dolewa", flow(r.plant.injection))
}
fn core(r: &Run) -> (&'static str, String) {
    ("Rdzeń pod wodą", percent(1.0 - r.plant.bare()))
}

// Zepsuta pompa.

/// Gotowy PWR.
fn single() -> Plan {
    Plan::preset(Fuel::Pwr)
}
/// Gotowy PWR i drugi wtrysk.
fn double() -> Plan {
    let mut p = single();
    p.equip(Kind::Injection, 0.0);
    p
}
/// Dyzur bez oceny. Rura peka dopiero w kroku lekcji.
pub fn post(p: &Plant) -> Shift {
    watch(p, Mishap::Rupture)
}
/// Rura peka, a wtrysk jest caly: tak samo jak w naglej awarii, tylko bez zepsutej pompy.
fn tear(r: &mut Run) {
    let now = r.plant.time;
    let Some(c) = r.shift.as_mut().and_then(|d| d.crisis.as_mut()).filter(|c| !c.on) else { return };
    (c.on, c.at) = (true, now);
    r.plant.hole = Some(Break::Loop(0.01));
    r.plant.events.push((now, "Pęka rura"));
}
/// Rura peka, a pompa wtrysku nie rusza.
fn strike(r: &mut Run) {
    let now = r.plant.time;
    if let Some(c) = r.shift.as_mut().and_then(|d| d.crisis.as_mut()).filter(|c| !c.on) { c.at = now }
}
fn calm(a: &App, spare: bool) -> bool {
    duty(a).is_some_and(|d| d.raging().is_none()) && plant(a, |p| p.backup.spare == spare)
}
/// Ekipa jest w drodze do pomp wtrysku albo juz je naprawila.
fn sent(a: &App) -> bool {
    duty(a).is_some_and(|d| mended(d) || d.team.is_some_and(|t| t.0 == Spot::Injection))
}
/// Czego potrzebuje wtrysk: woda, prad, przelacznik. I czy cos z tego wychodzi.
fn list(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![
        ("Zapas wody", percent(p.backup.lines[0].left)),
        ("Prąd dla pomp", tr(if p.ac() { "jest" } else { "brak" }).into()),
        ("Przełącznik wtrysku", tr(if p.injection_ok { "włączony" } else { "wyłączony" }).into()),
        pouring(r),
    ]
}
fn repair(r: &Run) -> Vec<(&'static str, String)> {
    let left = r.shift.as_ref().and_then(|d| d.team).map_or(0.0, |t| t.1 - r.plant.time);
    vec![("Do końca naprawy", format!("{} min", num(left.max(0.0) / 60.0, 0))), core(r), pouring(r)]
}
fn pair(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    let mut v: Vec<_> = ["Pierwszy wtrysk", "Drugi wtrysk"].into_iter().zip(0..p.backup.lines.len()).map(|(t, n)| (t, tr(p.outlook(n)).to_string())).collect();
    v.push(core(r));
    v
}
const WRECK: Need = (|p| p.melted() > 0.0, "Rdzeń zaczął się topić. Zacznij ten kawałek od nowa.", "Od nowa");
const SWITCH: Need = (|p| !p.injection_ok, "Wtrysk jest wyłączony, więc nie ruszy, nawet gdy pompa jest cała. Włącz go.", "Wtrysk awaryjny");
const STILL: Need = (|p| !p.recirc_on, "Pompa obiegowa stoi i woda opada z rdzenia. Włącz ją.", "Pompa obiegowa");
const SPARE: Need = (|p| !p.backup.spare_ok, "Drugi wtrysk jest wyłączony, a tylko on działa. Włącz go.", "Drugi wtrysk");
/// Tyle sekund po peknieciu rury ekipa wyslana do pomp jeszcze zdazy.
const IN_TIME: f64 = 900.0;

fn astray(a: &App) -> Option<(&'static str, &'static str)> {
    let r = a.run.as_ref()?;
    let d = r.shift.as_ref()?;
    match d.team {
        Some(t) if t.0 != Spot::Injection => Some(("Prąd jest, więc diesel nie pomoże. Zanim ekipa wróci i naprawi pompę, paliwo prawie się stopi. Zacznij ten kawałek od nowa.", "Od nowa")),
        None if since(Some(d), r.plant.time) > IN_TIME => Some(("Minęło 15 minut, a naprawa trwa 20. Rdzeń zdąży się odsłonić. Zacznij ten kawałek od nowa.", "Od nowa")),
        _ => None,
    }
}
fn cause(_: &Run) -> (&'static str, &'static str) {
    (Spot::Injection.name(), "Zbiornik jest pełny, prąd jest, przełącznik włączony, a woda nie płynie. Zostaje sama pompa. Wyślij do niej ekipę.")
}

pub const DEAD_PUMP: Course = Course {
    name: "Wtrysk milczy",
    about: "Pęka rura, a wtrysk nie dolewa ani kropli. Znajdź przyczynę, zanim woda opadnie z rdzenia.",
    fuel: Fuel::Pwr,
    given: Given::Stuck(single),
    calm: false,
    // Pomylka moze stopic rdzen, a rura peka bez przycisku.
    rough: true,
    steps: &[
        s("Uruchom elektrownię", "To PWR. Zaraz pęknie w nim rura. Najpierw zobaczysz wtrysk awaryjny, który działa, a potem taki, który się zepsuł.", Start).site(single),
        s("Znajdź wtrysk na rysunku", "To zbiornik z zimną wodą i rura do reaktora. Na rurze są pompa i zawór. Teraz pompa stoi, a zawór jest zamknięty. Czekają na awarię.", Read).show(list),
        Step { crew: Some(tear), ..s("Patrz na pompę i zawór", "Właśnie pękła rura obiegu. Nic nie rób. Automat sam włączy wtrysk, gdy w reaktorze spadnie ciśnienie.", Do("1×", |a| plant(a, |p| p.injection > 10.0))).show(list).needs(&[SWITCH]) },
        s("Zapamiętaj ten widok", "Zawór się otworzył, pompa się kręci i zimna woda płynie do reaktora. Tak wygląda sprawny wtrysk.", Read).show(list).halt(),
        s("Zacznij od nowa", "Pęknie ta sama rura. Ale tym razem jeszcze coś pójdzie źle.", Do("Od nowa", |a| calm(a, false))).fresh(),
        Step { crew: Some(strike), ..s("Poczekaj na wtrysk", "Rura właśnie pękła. Przedtem wtrysk ruszył po 20 sekundach.", Do("10×", |a| a.run.as_ref().is_some_and(|r| since(duty(a), r.plant.time) > 45.0))).show(list).needs(&[SWITCH]) },
        s("Znajdź przyczynę", "Wtrysk milczy. Musi mieć wodę, prąd, włączony przełącznik i sprawną pompę. Sprawdź to po kolei i wyślij ekipę tam, gdzie pomoże. Zdąży tylko w jedno miejsce.", Try(sent)).hold(1).show(list).guide(cause).needs(&[WRECK, SWITCH, STILL]).advice(astray).halt(),
        s("Poczekaj na ekipę", "Naprawa trwa 20 minut, a wody ubywa. Pompa obiegowa pcha przez rdzeń to, co zostało, więc jej nie wyłączaj.", Do("60×", |a| duty(a).is_some_and(mended) && plant(a, |p| p.injection > 10.0 && p.bare() == 0.0))).hold(1).show(repair).needs(&[WRECK, SWITCH, STILL]),
        s("Zobacz, jak mało brakowało", "Wtrysk znowu dolewa wodę. Czubek rdzenia zaczynał już z niej wystawać. Gdyby ekipa pojechała najpierw do diesla, paliwo miałoby ponad 2500 °C.", Read).show(list).halt(),
        s("Przejdź do drugiej elektrowni", "Ma dwa wtryski, każdy z własnym zbiornikiem, pompą i zaworem. Kosztowała 70 mln zł więcej. Przycisk Od nowa cię do niej przeniesie.", Do("Od nowa", |a| calm(a, true))).fresh().site(double),
        Step { crew: Some(strike), ..s("Tym razem tylko patrz", "Pękła ta sama rura i zepsuła się ta sama pompa. Zgadnij, ile poczekasz na wodę.", Do("1×", |a| plant(a, |p| p.injection > 10.0))).show(pair).needs(&[WRECK, SPARE, STILL]) },
        s("Porównaj oba wtryski", "Drugi wtrysk ruszył sam, po niecałej pół minucie. Na ekipę czekało się 20 minut. Zepsutą pompę można teraz naprawić bez pośpiechu.", Read).show(pair).halt(),
    ],
    end: "Gdy wtrysk nie dolewa, przeczytaj stan pod jego przełącznikiem: wyłączony, brak prądu, brak wody albo zepsuty. Ekipa pomoże tylko na zepsuty. W nagłej awarii na dyżurze zobaczysz sam objaw: „nie tłoczy”. W grze pompa i zawór psują się razem i naprawia je jedna ekipa. W prawdziwej elektrowni każde z nich może zawieść osobno. Dlatego jest kilka takich zestawów i załoga regularnie je próbuje.",
};

// Zapas wody.

/// Gotowy RBMK: nie ma szczelnej obudowy, wiec woda, ktora wyciekla, przepada.
fn leaky() -> Plan {
    Plan::preset(Fuel::Rbmk)
}
/// Ile wody jest jeszcze w zbiorniku [kg].
fn stock(p: &Plant) -> f64 {
    STOCK[0] * p.spec.rated * p.backup.lines[0].left
}
/// Ile czasu minelo od SCRAM, czyli prawie od pekniecia rury [s].
fn off(p: &Plant) -> f64 {
    p.scram.map_or(0.0, |s| p.time - s.1)
}
fn clock(r: &Run) -> (&'static str, String) {
    ("Czas od SCRAM", format!("{} {}", num(off(&r.plant) / 3600.0, 1), tr("godz.")))
}
fn tank(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Zapas wody", tons(stock(&r.plant))), clock(r)]
}
fn gulp(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Zapas wody", percent(r.plant.backup.lines[0].left)), ("Pompa wtrysku", tr(r.plant.outlook(0)).into()), pouring(r)]
}
fn thirst(r: &Run) -> Vec<(&'static str, String)> {
    vec![pouring(r), core(r), clock(r)]
}
fn thrift(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Zapas wody", percent(r.plant.backup.lines[0].left)), ("Ciśnienie w reaktorze", format!("{} bar", num(r.plant.pressure(), 0))), clock(r)]
}
/// Ile ubylo ze zbiornika i ile przybylo na dnie obudowy.
fn floor(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Zapas wody", tons(stock(p))), ("Przybyło na dnie obudowy", tons((p.pool_mass - p.spec.sump).max(0.0))), core(r)]
}
/// Pompa siega juz po wode z dna obudowy.
fn turned(p: &Plant) -> Option<f64> {
    p.events.iter().find(|e| e.1 == "Zbiornik wtrysku jest pusty: pompa bierze wodę z dna obudowy").map(|e| e.0)
}
fn empty(p: &Plant) -> bool {
    !p.backup.lines[0].wet()
}
/// Tyle godzin ma wystarczyc zapas.
const LASTS: f64 = 4.0 * 3600.0;
const IDLE: Need = (|p| !p.injection_ok, "Wtrysk jest wyłączony, więc zapasu nie ubywa, ale rdzeń zostaje bez wody. Włącz go.", "Wtrysk awaryjny");
const TOO_SOON: Need = (|p| !p.bypass_auto, "Obejście jest już otwarte. Najpierw zobaczmy, co się stanie bez niego. Zacznij od nowa.", "Od nowa");
const SPENT: Need = (|p| p.backup.lines[0].left < 0.5, "Zostało mniej niż pół zbiornika. Zacznij od nowa i szybciej obniż ciśnienie.", "Od nowa");

fn save_next(r: &Run) -> (&'static str, &'static str) {
    match leak_next(r) {
        ("60×" | "", _) => (if r.speed < 600.0 { "600×" } else { "" }, "Obejście jest otwarte i ciśnienie spada. Teraz wystarczy poczekać."),
        go => go,
    }
}

pub const LAST_WATER: Course = Course {
    name: "Gdy skończy się zapas wody",
    about: "Zbiornik wtrysku kiedyś się opróżni. Sprawdź, na ile starcza i skąd wziąć wodę potem.",
    fuel: Fuel::Pwr,
    given: Given::Ready(leaky),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To RBMK, reaktor bez szczelnej obudowy. Zaraz pęknie rura. Wodę będzie dolewał wtrysk, a ty popatrzysz na jego zbiornik.", Start).site(leaky),
        s("Wybierz awarię", "Pęknie rura, którą woda wraca do reaktora.", Do("Pęknięcie rury", |a| a.breaking || cut(a))),
        s("Rozerwij rurę za pompą", "W zbiorniku wtrysku jest 1440 ton wody. Zgadnij, na ile godzin wystarczy.", Do("Rura za pompą", cut)).hold(1).show(tank),
        s("Patrz na zapas", "Nic nie rób. Rdzeń na chwilę się odsłoni, a potem wtrysk go zaleje. Poczekaj, aż ubędzie pół zbiornika.", Do("600×", |a| plant(a, |p| p.backup.lines[0].left < 0.5))).hold(1).show(tank).needs(&[IDLE, TOO_SOON]),
        s("Poczekaj na dno", "Połowa zniknęła w niewiele ponad dwie godziny. Reaktor stygnie, więc druga połowa starczy na trochę dłużej.", Do("600×", |a| plant(a, |p| empty(p) && p.backup.lines[0].on && p.injection < 1.0))).hold(1).show(tank).needs(&[IDLE, TOO_SOON]),
        s("Sprawdź pompę", "Zbiornik jest pusty, a pompa dalej się kręci. Zamiast wody wciąga powietrze i nic nie tłoczy. Nie zepsuła się. Po prostu nie ma czego pompować.", Read).show(gulp).halt(),
        s("Patrz na rdzeń", "Po prawie pięciu godzinach paliwo dalej grzeje i gotuje wodę. A nowej nikt nie dolewa.", Do("600×", |a| plant(a, |p| p.bare() > 0.3))).show(thirst).needs(&[IDLE]),
        s("Pomyśl, gdzie jest ta woda", "Cały zbiornik przepłynął przez reaktor i wyleciał dziurą na zewnątrz. Bez obudowy nikt tej wody nie zatrzymał, więc nie ma jej jak użyć drugi raz.", Read).show(thirst),
        s("Zacznij od nowa", "Dziury nie zatkasz i wody nie dołożysz. Zgadnij, jak sprawić, żeby zapas starczył na dłużej.", Do("Od nowa", |a| plant(a, |p| p.scram.is_none() && p.feed_on))).fresh(),
        s("Wybierz tę samą awarię", "Dalej masz tylko jeden zbiornik.", Do("Pęknięcie rury", |a| a.breaking || cut(a))),
        s("Rozerwij tę samą rurę", "Zaraz potem zacznij oszczędzać wodę.", Do("Rura za pompą", cut)).hold(1),
        s("Oszczędź wodę", "Przedtem po czterech godzinach została mniej niż ćwierć zbiornika. Spraw, żeby teraz został ponad pół zbiornika.", Try(|a| cut(a) && plant(a, |p| off(p) > LASTS && p.backup.lines[0].left > 0.5 && p.bare() == 0.0 && p.injection_ok))).hold(1).show(thrift).guide(save_next).needs(&[SPENT]),
        s("Porównaj obie próby", "Niskie ciśnienie wypycha mniej wody, więc mniej trzeba jej dolewać. Zyskujesz godziny na naprawę. Ale zbiornik i tak kiedyś się opróżni.", Read).show(thrift),
        s("Przejdź do PWR", "Ten reaktor stoi w szczelnej obudowie. Zapas wody ma nawet trochę mniejszy. Przycisk Od nowa cię do niego przeniesie.", Do("Od nowa", |a| plant(a, |p| p.spec.contained && p.scram.is_none() && p.hole.is_none()))).fresh().site(single),
        s("Rozerwij rurę w obudowie", "Woda wyleje się na podłogę obudowy i tam zostanie.", Do("Pęknięcie rury", |a| plant(a, |p| p.spec.contained && p.hole.is_some()))),
        s("Poczekaj, aż zbiornik się opróżni", "Znowu nic nie rób. Patrz, ile wody ubywa ze zbiornika, a ile przybywa na dnie. Zgadnij, co zrobi pompa, gdy zbiornik będzie pusty.", Do("600×", |a| plant(a, |p| turned(p).is_some() && p.backup.sump))).hold(1).show(floor).needs(&[IDLE, TOO_SOON]),
        s("Sprawdź pompę jeszcze raz", "Zbiornik jest pusty, a woda dalej płynie. Pompa sama przełączyła się na wodę z dna obudowy, czyli na tę, która wyciekła.", Read).show(gulp).halt(),
        s("Poczekaj jeszcze dwie godziny", "Woda krąży teraz w kółko: z dna do reaktora i przez dziurę znowu na dno.", Do("600×", |a| plant(a, |p| turned(p).is_some_and(|t| p.time > t + 7200.0)))).show(floor).needs(&[IDLE]),
        s("Zobacz, co dała obudowa", "Zbiornik jest pusty, a rdzeń cały czas jest pod wodą. Na dnie wody już nie przybywa ani nie ubywa. Taki obieg może działać, dopóki pompa ma prąd.", Read).show(floor),
    ],
    end: "Zapas w zbiorniku daje czas. Niskie ciśnienie ten czas wydłuża, a szczelna obudowa pozwala użyć wody jeszcze raz. W grze pompa przełącza się sama. W wielu prawdziwych elektrowniach robi to załoga. Na dnie są też siatki, żeby pompa nie wciągnęła śmieci. W 1992 roku w szwedzkim Barsebäck częściowo zatkała je izolacja zerwana z rur. Potem w wielu krajach wstawiono większe.",
};

// Pompa, ktora wciaga pare.

fn whirl(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Para w wodzie reaktora", percent(r.plant.primary.void)), ("Pompa obiegowa tłoczy", percent(r.plant.ring())), core(r)]
}
fn sinking(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = whirl(r).split_off(1);
    v.push(("Najgorętsze paliwo", deg(r.plant.dry)));
    v
}
fn feed_pump(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = whirl(r);
    v.push(pouring(r));
    v
}
fn drink(r: &Run) -> (&'static str, &'static str) {
    let p = &r.plant;
    if !p.injection_ok { return ("Wtrysk awaryjny", "Pompa jest cała, tylko brakuje jej wody. Doleje ją wtrysk awaryjny. Włącz go.") }
    (if r.speed < 60.0 { "60×" } else { "" }, "Wtrysk dolewa wodę i pary ubywa. Poczekaj, aż pompa znowu będzie tłoczyć samą wodę.")
}
const STOPPED: Need = (|p| !p.recirc_on, "Pompa obiegowa stoi. Włącz ją, bo pcha wodę przez rdzeń.", "Pompa obiegowa");
const FLOODED: Need = (|p| p.injection_ok, "Wtrysk dolewa wodę, a miało jej ubywać. Wyłącz go.", "Wtrysk awaryjny");
/// Obieg jest juz prawie pusty, wiec wlaczona pompa niczego nie zaleje.
const DRY: Need = (|p| p.dry > 900.0 || p.melted() > 0.0, "Paliwo jest już za gorące. Zacznij od nowa i nie czekaj tak długo.", "Od nowa");

pub const STEAM_PUMP: Course = Course {
    name: "Pompa, która wciąga parę",
    about: "Sprawna pompa nagle tłoczy połowę wody. Sprawdź, dlaczego, a potem ją wyłącz.",
    fuel: Fuel::Pwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To PWR. Pompa obiegowa pcha gorącą wodę przez rdzeń i wytwornicę, i tak w kółko.", Start),
        s("Wyłącz wtrysk", "Zaraz pęknie rura. Bez wtrysku nikt nie doleje wody i lepiej zobaczysz, co się dzieje z pompą.", Do("Wtrysk awaryjny", |a| plant(a, |p| !p.injection_ok))).show(whirl),
        s("Rozerwij rurę obiegu", "Woda zacznie uciekać, a ciśnienie spadnie. Zgadnij, co zrobi pompa.", Do("Pęknięcie rury", |a| plant(a, |p| p.hole.is_some()))).hold(1).show(whirl),
        s("Patrz na pompę", "Reaktor zaraz sam się wyłączy. Pompy nikt nie rusza.", Do("60×", |a| plant(a, |p| p.ring() < 0.6 && p.bare() == 0.0))).hold(2).show(whirl).needs(&[DRY, STOPPED]),
        s("Znajdź powód", "Pompa się kręci, ale tłoczy niewiele ponad połowę. Pod niskim ciśnieniem woda zaczęła wrzeć i do pompy wpadają bąble pary. Wodę łopatki pchają mocno, a para jest za lekka. Pompa nie jest zepsuta.", Read).show(whirl).halt(),
        s("Wyłącz pompę", "Pompa, która łapie parę, drży i hałasuje, więc szkoda jej dalej męczyć. Zgadnij, co na to rdzeń.", Do("Pompa obiegowa", |a| plant(a, |p| !p.recirc_on))).show(whirl).needs(&[DRY, FLOODED]),
        s("Patrz na rdzeń", "Pompa mieszała wodę z parą i ta mieszanina zakrywała cały rdzeń. Teraz woda opada, a para zbiera się u góry.", Do("10×", |a| plant(a, |p| p.bare() > 0.3))).hold(1).show(sinking).needs(&[DRY, FLOODED]),
        s("Oceń ten ruch", "Wyglądało to rozsądnie, a było błędem. W niecałe dwie minuty odsłoniła się jedna trzecia rdzenia. Podobnie zrobiła załoga w Three Mile Island w 1979 roku: wyłączyła drżące pompy, a potem stopiła się prawie połowa rdzenia.", Read).show(sinking).halt(),
        s("Włącz pompę", "Zrób to szybko, bo paliwo się grzeje. Słaba pompa jest lepsza niż żadna.", Do("Pompa obiegowa", |a| plant(a, |p| p.recirc_on))).show(sinking).needs(&[DRY]),
        s("Poczekaj, aż woda wróci na rdzeń", "Pompa znowu miesza wodę z parą.", Do("10×", |a| plant(a, |p| p.bare() == 0.0 && p.dry < 400.0))).hold(1).show(sinking).needs(&[DRY]),
        s("Przywróć pompie całą siłę", "Pompa dalej tłoczy połowę i będzie coraz gorzej, bo wody ubywa. Ekipa tu nie pomoże. Spraw, żeby pompa tłoczyła prawie 100%.", Try(|a| plant(a, |p| p.recirc_on && p.injection_ok && p.ring() > 0.97 && p.bare() == 0.0))).show(feed_pump).guide(drink).needs(&[DRY, STOPPED]),
        s("Zobacz, co ją naprawiło", "Woda. Wtrysk dolał jej do obiegu, pary ubyło i ta sama pompa znowu tłoczy pełną siłą.", Read).show(feed_pump),
    ],
    end: "Pompa, która wciąga parę albo powietrze, kręci się, ale nie tłoczy. Nie naprawiaj jej, tylko daj jej wodę. Tak samo jest z pompą zasilającą, gdy skraplacz jest pusty, i z pompą wtrysku, gdy opróżni się zbiornik. Dziś załogi PWR wyłączają pompy obiegowe na samym początku wycieku, ale tylko wtedy, gdy działa wtrysk. Najgorzej zrobić to późno, gdy w obiegu jest już dużo pary.",
};
