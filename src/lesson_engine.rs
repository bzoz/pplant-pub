//! Dalsze lekcje o silniku statku kosmicznego: budowa, turbopompa, zaciecia, wyciek wodoru i za szybki rozruch.

use super::rocket::{cold, flight, heating, push};
use super::*;
use crate::plant::rocket::{Rocket, HOT, LEAK, MELT, SHOCK};
use crate::plant::Trip;

fn ship() -> Plan {
    Plan::preset(Fuel::Rocket)
}
fn rate(name: &'static str, v: f64) -> (&'static str, String) {
    (name, format!("{} kg/s", num(v, 1)))
}
fn part(name: &'static str, v: f64) -> (&'static str, String) {
    (name, percent(v))
}
fn hottest(r: &Run) -> (&'static str, String) {
    ("Najgorętsze paliwo", cold(r.plant.rocket.peak))
}
fn tank(r: &Run) -> (&'static str, String) {
    ("Wodór w zbiorniku", format!("{} t", num(r.plant.rocket.tank / 1000.0, 1)))
}
fn drums(r: &Rocket) -> String {
    // Zaciety beben stoi pierwszy, wiec trzeci pokazuje wszystkie sprawne.
    format!("{}°", num(r.drums[2], 0))
}
/// Od tego zdarzenia minelo tyle sekund.
fn since(p: &Plant, what: &str) -> f64 {
    p.events.iter().rev().find(|e| e.1.starts_with(what)).map_or(0.0, |e| p.time - e.0)
}
/// Sprawny silnik z pelna moca, jeszcze przed awaria.
fn fresh(a: &App) -> bool {
    plant(a, |p| { let r = &p.rocket; p.auto && !p.starting && p.scram.is_none() && !r.dead && !r.shut && !r.leak && r.jam.is_none() && r.cracks == 0.0 && p.neutrons > 0.5 })
}
fn launching(a: &App) -> bool {
    plant(a, |p| p.starting && !p.rocket.hasty && p.scram.is_none())
}
fn stopped(a: &App) -> bool {
    a.run.is_none()
}

// Czego pilnuje krok. Kazdy wybiera swoje, bo w tych lekcjach awarie sa zadaniem.
const AUTO: Need = (|p| !p.auto, "Bębnami i pompą steruje automat, a teraz jest wyłączony.", "Automat");
const HASTY: Need = (|p| p.rocket.hasty, "Automat grzeje rdzeń za szybko i paliwo może popękać. Wyłącz tę awarię.", "Za szybki rozruch");
const WARMING: Need = (|p| p.starting, "Silnik jest zimny i dopiero się rozgrzewa. Zacznij od pracującego.", "Od nowa");
const DEAD: Need = (|p| p.rocket.dead, "Turbopompa jest zepsuta. Napraw ją tym samym przyciskiem.", "Staje turbopompa");
const SHUT: Need = (|p| p.rocket.shut, "Zawór się zaciął. Napraw go tym samym przyciskiem.", "Zacięty zawór");
const JAM: Need = (|p| p.rocket.jam.is_some(), "Jeden bęben się zaciął. Napraw go tym samym przyciskiem.", "Zacięty bęben");
const SPILL: Need = (|p| p.rocket.leak, "Wodór ucieka w kosmos. Zatkaj dziurę tym samym przyciskiem.", "Wyciek wodoru");
const CLOSED: Need = (|p| p.scram.is_none() && !p.rocket.open, "Zawór wodoru jest zamknięty. Otwórz go.", "Zawór wodoru");
const IDLE: Need = (|p| p.scram.is_none() && !p.rocket.spin, "Turbopompa jest wyłączona. Włącz ją.", "Turbopompa");
const MOLTEN: Need = (|p| p.rocket.slag > 0.0, "Paliwo zaczęło się topić. Zacznij od nowa.", "Od nowa");

pub const ENGINE: Course = Course {
    name: "Zbuduj silnik statku",
    about: "Złóż silnik jądrowy z sześciu części i sprawdź, co zmieni słabsza pompa.",
    fuel: Fuel::Rocket,
    given: Given::Less(ship, &[Kind::Shield, Kind::Reflector, Kind::Core, Kind::Nozzle, Kind::Turbopump]),
    calm: true,
    rough: false,
    steps: &[
        s("Postaw tarczę", "Zbiornik z ciekłym wodorem już wisi w kadłubie. Przed nim, w dziobie, polecą ludzie. Tarcza stoi między nimi a reaktorem i zatrzymuje promieniowanie.", Place(Kind::Shield)),
        s("Postaw reflektor", "To gruba osłona z berylu. Odbija neutrony, które uciekają z rdzenia. W środku ma dwanaście obrotowych bębnów, które sterują mocą.", Place(Kind::Reflector)),
        s("Wstaw rdzeń", "Pasuje do środka reflektora. W prętach z uranem są kanały: wodór przeleci nimi na wylot.", Place(Kind::Core)),
        s("Postaw dyszę", "Musi dotykać reflektora, bo gorący gaz wpada do niej prosto z rdzenia. To ona pcha statek.", Place(Kind::Nozzle)),
        s("Postaw turbopompę", "To pompa i turbina na jednym wale. Silnika elektrycznego nie ma. Zgadnij, skąd turbina weźmie gaz.", Place(Kind::Turbopump)),
        s("Doprowadź ciekły wodór", "Ze zbiornika do pompy. Wodór ma tu -253 °C.", Join(Role::Suction, (Kind::Tank, 0), (Kind::Turbopump, 0), TRACK)),
        s("Wstaw zawór", "Bez niego wodór uciekałby przez cały lot.", Gear(Kind::Valve, Role::Suction)),
        s("Poprowadź wodór do dyszy", "Nie prosto do rdzenia! Zimny wodór najpierw chłodzi ściankę dyszy. Bez tego by się stopiła, bo gaz w środku ma ponad 2400 °C.", Join(Role::Propellant, (Kind::Turbopump, 1), (Kind::Nozzle, 0), TRACK)),
        s("Daj turbinie gaz", "Z dyszy wodór przechodzi do reflektora i tam też zabiera ciepło. Stąd weźmie go turbina.", Join(Role::Drive, (Kind::Reflector, 0), (Kind::Turbopump, 2), TRACK)),
        s("Oddaj gaz do rdzenia", "Za turbiną wodór dalej jest potrzebny. Dopiero teraz wleci do rdzenia i rozgrzeje się naprawdę.", Join(Role::Spent, (Kind::Turbopump, 3), (Kind::Reflector, 1), TRACK)),
        s("Uruchom silnik", "Ani gram wodoru się nie marnuje: chłodzi dyszę i reflektor, kręci pompą, a na końcu pcha statek.", Start),
        s("Zapamiętaj ciąg", "Silnik pcha z siłą 73 kN. Tyle na Ziemi waży ponad siedem ton.", Read).show(flight),
        s("Wróć do projektu", "Mniejsza pompa byłaby lżejsza. Sprawdźmy, czy wystarczy.", Do("Projekt", stopped)),
        s("Osłab pompę", "Ustaw jej wydajność na mniej więcej 50%.", Pick(Kind::Turbopump, "Wydajność", |i| (0.4..=0.6).contains(&i.power))),
        s("Uruchom silnik drugi raz", "Wodoru popłynie dużo mniej, a to on chłodzi rdzeń. Zgadnij: rdzeń się przegrzeje czy silnik osłabnie?", Start).hold(1),
        s("Patrz na ciąg i paliwo", "Automat dopasowuje moc do wodoru, który dociera do rdzenia.", Do("10×", |a| plant(a, |p| p.time > 60.0))).calm().needs(&[HASTY, AUTO, CLOSED, IDLE, DEAD, SHUT, JAM, SPILL])
            .show(|r| vec![push(r), hottest(r), ("Impuls właściwy", format!("{} s", num(r.plant.rocket.isp, 0)))]),
        s("Porównaj z poprzednim lotem", "Paliwo jest tak samo gorące, a impuls właściwy się nie zmienił. Ciąg za to mocno spadł: przy pompie na 50% o ponad 40%. Reaktor mógłby dać więcej, ale mocy pilnuje najsłabsza część, czyli pompa.", Read).show(flight),
        s("Wróć do projektu drugi raz", "Statek potrzebuje pełnego ciągu.", Do("Projekt", stopped)),
        s("Przywróć pompę", "Ustaw co najmniej 100%. Sprawdzenie projektu przestanie ostrzegać.", Pick(Kind::Turbopump, "Wydajność", |i| i.power >= 1.0)),
        s("Uruchom swój silnik", "Teraz wszystkie części do siebie pasują.", Start).hold(1),
    ],
    end: "Ten sam wodór robi tu cztery rzeczy, więc gdy go zabraknie, psuje się wszystko naraz. Co się stanie, gdy pompa stanie w locie, pokazuje lekcja Turbopompa bez prądu. W zwykłej grze powiększ rdzeń i sprawdź, jakiej pompy potrzebuje.",
};

fn drive(r: &Run) -> Vec<(&'static str, String)> {
    let e = &r.plant.rocket;
    vec![("Gaz przed turbiną", cold(e.drive)), part("Obroty pompy", e.pump), rate("Przepływ wodoru", e.flow)]
}
fn throttled(r: &Run) -> Vec<(&'static str, String)> {
    let e = &r.plant.rocket;
    vec![rate("Przepływ wodoru", e.flow), ("Moc reaktora", mw(r.plant.power())), ("Obrót bębnów", drums(e))]
}
fn stalled(r: &Run) -> Vec<(&'static str, String)> {
    let e = &r.plant.rocket;
    vec![part("Obroty pompy", e.pump), rate("Przepływ wodoru", e.flow), hottest(r)]
}
fn wet(r: &Run) -> Vec<(&'static str, String)> {
    let e = &r.plant.rocket;
    vec![("Rury mają", cold(e.pipe)), part("Obroty pompy", e.pump), rate("Przepływ wodoru", e.flow)]
}
fn damage(r: &Run) -> Vec<(&'static str, String)> {
    vec![hottest(r), part("Popękane paliwo", r.plant.rocket.cracks)]
}
/// Recznie wolno ruszyc tylko gaz do turbiny.
const TURNED: Need = (|p| !p.auto && !(125.0..133.0).contains(&p.rocket.want), "Bębny się obróciły, więc nie wiadomo, co zmieniło moc. Zacznij od nowa i ich nie ruszaj.", "Od nowa");
const HAND: &[Need] = &[WARMING, MOLTEN, CLOSED, IDLE, DEAD, SHUT, JAM, SPILL, TURNED];
const RISE: &[Need] = &[HASTY, AUTO, DEAD, SHUT, JAM, SPILL];
/// Rury ostygly, zanim ruszyla pompa.
const COOLED: Need = (|p| p.rocket.wet() > 0.3 && !p.rocket.spin, "Rury zdążyły ostygnąć. Zacznij rozruch jeszcze raz i od razu włącz pompę.", "Rozruch");

pub const PUMP: Course = Course {
    name: "Turbopompa bez prądu",
    about: "Kręci nią ten sam wodór, który tłoczy. Zwolnij ją, zatrzymaj i uruchom za wcześnie.",
    fuel: Fuel::Rocket,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom silnik", "Pompa tłoczy 8,5 kg wodoru na sekundę. Nie ma kabla ani silnika elektrycznego. Zgadnij, co nią kręci.", Start),
        s("Znajdź gaz dla turbiny", "Wodór zabrał trochę ciepła dyszy i reflektorowi. Przed turbiną ma ok. -20 °C. Dla nas to mróz, ale wodór jest już dawno gazem i rozpiera się tak mocno, że kręci pompą.", Read).show(drive),
        s("Wyłącz automat", "Teraz to ty wpuszczasz gaz na turbinę. Bębnów nie ruszaj.", Do("Automat", |a| plant(a, |p| !p.auto))).calm().needs(HAND).show(throttled),
        s("Przymknij gaz do turbiny", "Ustaw mniej więcej 40%. Zgadnij, co zrobi moc reaktora, skoro bębny stoją.", Set("Gaz do turbiny pompy", |r| if r.plant.auto { f64::NAN } else { r.plant.rocket.throttle }, [0.35, 0.4, 0.45])).hold(1).calm().needs(HAND).show(throttled),
        s("Patrz na moc", "Pompa zwalnia, więc przez rdzeń płynie coraz mniej wodoru.", Do("1×", |a| plant(a, |p| p.rocket.flow < 6.4))).hold(2).calm().needs(HAND).show(throttled),
        s("Znajdź, co zmniejszyło moc", "Bębny ani drgnęły, a moc spadła o ok. jedną trzecią. Wodór nie tylko chłodzi: zwalnia też neutrony, a powolne łatwiej rozbijają uran. Mniej wodoru to słabsza reakcja, więc reaktor sam poszedł za pompą.", Read).halt().show(throttled),
        s("Włącz automat", "Otworzy turbinie gaz z powrotem.", Do("Automat", |a| plant(a, |p| p.auto))).calm().needs(HAND).show(throttled),
        s("Poczekaj na pełny przepływ", "Pompa znów się rozpędza.", Do("1×", |a| plant(a, |p| p.rocket.flow > 0.98 * p.spec.core_flow))).hold(1).calm().needs(HAND).show(drive),
        s("Zatrzymaj pompę", "Teraz nie zwolni, tylko się zepsuje. Zgadnij, czy rdzeń się stopi.", Do("Staje turbopompa", |a| plant(a, |p| p.rocket.dead))).needs(&[WARMING, AUTO, CLOSED, IDLE, SHUT, JAM, SPILL]).show(stalled),
        s("Patrz na przepływ", "Wodoru ubywa szybciej, niż spada moc, więc paliwo robi się gorętsze.", Do("1×", |a| plant(a, |p| p.scram.is_some() && p.rocket.flow < 0.45))).hold(1).needs(&[AUTO, SHUT, JAM, SPILL]).show(stalled),
        s("Znajdź resztkę wodoru", "Automat zrobił SCRAM. Pompa stoi, a przez rdzeń dalej płynie 0,4 kg wodoru na sekundę, 20 razy mniej niż przedtem. Wypycha go samo ciśnienie w zbiorniku. Zgadnij, czy to wystarczy.", Read).halt().show(stalled),
        s("Poczekaj, aż rdzeń ostygnie", "Reakcja zgasła. Zostało ciepło rozpadu.", Do("60×", |a| plant(a, |p| p.rocket.dead && p.scram.is_some() && p.rocket.peak < 1273.0))).needs(&[AUTO, MOLTEN, SHUT, JAM, SPILL]).show(stalled),
        s("Policz straty", "Rdzeń ocalał bez pompy. Ale na początku paliwo miało ponad 2680 °C i gorący wodór wyżarł kilka procent prętów.", Read).halt().show(damage),
        s("Weź zimny silnik", "Sprawdzimy jeszcze, jak pompa rusza.", Do("Rozruch", launching)).fresh(),
        s("Od razu włącz pompę", "Zawór jest zamknięty, a rury jeszcze ciepłe. Zgadnij, co wciągnie pompa, gdy zaraz otworzysz wodór.", Do("Turbopompa", |a| plant(a, |p| p.rocket.spin))).hold(1).calm().needs(&[COOLED, HASTY, AUTO, DEAD, SHUT, JAM, SPILL]).show(wet),
        s("Otwórz zawór wodoru", "Ciekły wodór wpadnie do ciepłych rur.", Do("Zawór wodoru", |a| plant(a, |p| p.rocket.open))).hold(1).calm().needs(RISE).show(wet),
        s("Patrz na obroty", "Pompa jest włączona i dostaje gaz na turbinę.", Do("1×", |a| plant(a, |p| p.rocket.wet() > 0.9))).hold(2).calm().needs(RISE).show(wet),
        s("Zobacz, na co był ten pośpiech", "Na nic. Wodór wrzał w rurach, a pompa nie umie tłoczyć pary, więc prawie się nie kręciła. Rury ostygły tak samo szybko, jak gdyby była wyłączona.", Read).halt().show(wet),
        s("Patrz, jak pompa się rozpędza", "Rury są zimne i pompa ma już co tłoczyć. Im goręcej w rdzeniu, tym więcej wodoru mu trzeba, więc automat wpuszcza na turbinę coraz więcej gazu.", Do("10×", |a| plant(a, |p| p.rocket.pump > 0.88))).hold(3).calm().needs(RISE).show(drive),
    ],
    end: "Pompa, reaktor i wodór trzymają się nawzajem: gdy jedno zwalnia, zwalnia reszta. Dlatego taki silnik łatwo zmniejsza ciąg, ale po awarii pompy potrzebuje natychmiastowego SCRAM. Zawór za zbiornikiem jest jeszcze ważniejszy: sprawdź to w lekcji Zacięty bęben i zawór.",
};

fn tilted(r: &Run) -> Vec<(&'static str, String)> {
    let e = &r.plant.rocket;
    vec![("Sprawne bębny", drums(e)), ("Gaz przed dyszą", cold(e.chamber)), push(r)]
}
fn fading(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Reaktywność", format!("{} pcm", num(r.plant.rho * 1.0e5, 0)))]
}
fn starved(r: &Run) -> Vec<(&'static str, String)> {
    vec![rate("Przepływ wodoru", r.plant.rocket.flow), hottest(r), ("Topi się od", cold(MELT))]
}

pub const STUCK: Course = Course {
    name: "Zacięty bęben i zawór",
    about: "Dwie części zacinają się w złym miejscu. Jedna psuje lot trochę, a druga w minutę topi rdzeń.",
    fuel: Fuel::Rocket,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom silnik", "Mocą sterują bębny. Z jednej strony mają bor, który łapie neutrony, a z drugiej beryl, który je odbija.", Start),
        s("Zatnij bęben", "Obróci się sam berylem do rdzenia i tak zostanie. Zgadnij, czy trzeba będzie wyłączyć silnik.", Do("Zacięty bęben", |a| plant(a, |p| p.rocket.jam.is_some()))).calm().needs(&[WARMING, AUTO, CLOSED, IDLE, DEAD, SHUT, SPILL]).show(tilted),
        s("Patrz na resztę bębnów", "Zacięty bęben odbija więcej neutronów, niż powinien. Na karcie bębnów jest czerwony.", Do("10×", |a| plant(a, |p| p.rocket.jam.is_some() && since(p, "Bęben obraca się sam do końca i zacina") > 60.0))).hold(1).calm().needs(&[WARMING, AUTO, CLOSED, IDLE, DEAD, SHUT, SPILL]).show(tilted),
        s("Sprawdź, co zrobił automat", "Obrócił pozostałe bębny o kilka stopni w stronę boru. Strona przy zaciętym i tak grzeje się mocniej, więc gaz jest teraz o ok. 40 °C chłodniejszy. Ciąg prawie się nie zmienił i można lecieć dalej.", Read).show(tilted),
        s("Wyłącz silnik", "Do rdzenia odwróci bor tylko jedenaście bębnów. Zgadnij, czy to wystarczy.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(fading),
        s("Patrz na moc", "Zostaną tylko ostatnie neutrony i ciepło rozpadu.", Do("10×", |a| plant(a, |p| p.scram.is_some() && p.neutrons < 0.003))).hold(1).needs(&[AUTO, DEAD, SHUT, SPILL]).show(fading),
        s("Sprawdź zapas", "Reaktywność mówi, co robi reakcja: na plusie przybiera, na minusie gaśnie. Jest głęboko poniżej zera, więc reakcja nie wróci. Bębny mają zapas właśnie po to, żeby jeden mógł się zaciąć.", Read).show(fading),
        s("Weź sprawny silnik", "Teraz zatnie się coś, czego nic nie zastąpi.", Do("Od nowa", fresh)).fresh(),
        s("Zatnij zawór", "To jedyna droga ze zbiornika. Gdy staje pompa, ciśnienie w zbiorniku wypycha jeszcze trochę wodoru. Zgadnij, ile go popłynie teraz.", Do("Zacięty zawór", |a| plant(a, |p| p.rocket.shut))).needs(&[WARMING, AUTO, CLOSED, IDLE, DEAD, JAM, SPILL]).show(starved),
        s("Patrz na paliwo", "Automat od razu zrobił SCRAM, ale wodoru nie ma wcale. Rdzeń traci ciepło już tylko przez promieniowanie.", Do("1×", |a| plant(a, |p| p.rocket.shut && p.scram.is_some() && p.rocket.peak > 3033.0))).hold(1).needs(&[AUTO, DEAD, JAM, SPILL]).show(starved),
        s("Uratuj rdzeń", "Reakcja zgasła, a paliwo dalej się rozgrzewa od ciepła rozpadu. Za kilkadziesiąt sekund zacznie się topić. Czas stoi, więc pomyśl: czego brakuje rdzeniowi?", Try(|a| plant(a, |p| !p.rocket.shut))).halt().needs(&[MOLTEN]).show(starved)
            .hint("Zacięty zawór", "Brakuje wodoru, a zawór się zaciął. Załoga ruszy go ręcznie: naciśnij jeszcze raz przycisk Zacięty zawór."),
        s("Poczekaj, aż rdzeń ostygnie", "Automat trzymał zawór otwarty, więc wodór ruszył od razu.", Do("10×", |a| plant(a, |p| p.scram.is_some() && p.rocket.peak < 1373.0))).hold(1).needs(&[MOLTEN, AUTO, DEAD, JAM, SPILL]).show(starved),
        s("Porównaj obie awarie", "Rdzeń się nie stopił, ale gorący wodór wyżarł trochę paliwa, bo miało ponad 2680 °C. Bęben miał jedenastu zastępców, a zawór żadnego.", Read).halt().show(damage),
    ],
    end: "Najgroźniejsza jest ta część, której nic nie zastąpi. Dlatego w projektach takich silników dubluje się pompy i zawory. W grze zapasowego zaworu nie ma, więc gdy się zatnie, liczy się każda sekunda.",
};

fn hole(p: &Plant) -> f64 {
    if p.rocket.leak && p.rocket.tank > 0.0 { LEAK * p.spec.scale() * p.rocket.valve } else { 0.0 }
}
fn split(r: &Run) -> Vec<(&'static str, String)> {
    vec![rate("Leci dyszą", r.plant.rocket.flow), rate("Ucieka dziurą", hole(&r.plant)), tank(r)]
}
fn lost(r: &Run) -> Vec<(&'static str, String)> {
    vec![hottest(r), ("Uciekło dziurą", format!("{} t", num(r.plant.rocket.spilled / 1000.0, 1))), tank(r)]
}
const FLY: &[Need] = &[WARMING, AUTO, CLOSED, IDLE, DEAD, SHUT, JAM];
const COOL: &[Need] = &[AUTO, MOLTEN, SHUT, JAM];

pub const LEAKING: Course = Course {
    name: "Wyciek wodoru w kosmosie",
    about: "Pęka rura za zbiornikiem. Sprawdź, czy da się oszczędzać i ile kosztuje zwlekanie.",
    fuel: Fuel::Rocket,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom silnik", "W zbiorniku jest 20 ton wodoru. Wystarczy na ponad pół godziny pełnego ciągu.", Start),
        s("Przebij rurę", "Pęknie między zaworem a pompą. Zgadnij dwie rzeczy: czy wodór się zapali i czy silnik osłabnie.", Do("Wyciek wodoru", |a| plant(a, |p| p.rocket.leak))).calm().needs(FLY).show(split),
        s("Patrz na oba strumienie", "Jeden pcha statek, drugi leci w bok.", Do("10×", |a| plant(a, |p| p.rocket.leak && p.rocket.spilled > 150.0))).hold(1).calm().needs(FLY).show(split),
        s("Zobacz, czego nie widać", "Nic się nie pali, bo w kosmosie nie ma tlenu. Pompa daje radę i ciąg jest taki sam jak przedtem. Tylko że co czwarty kilogram wodoru ucieka dziurą.", Read).show(split),
        s("Spróbuj oszczędzać", "Ustaw ciąg na mniej więcej 40%. Zgadnij, co się stanie z wyciekiem.", Set("Ciąg zadany", |r| r.plant.target, [0.35, 0.4, 0.45])).hold(3).calm().needs(FLY).show(split),
        s("Poczekaj, aż pompa zwolni", "Automat zmniejsza przepływ i moc.", Do("1×", |a| plant(a, |p| p.rocket.leak && p.rocket.flow < 0.43 * p.spec.core_flow))).hold(1).calm().needs(FLY).show(split),
        s("Sprawdź, czy to pomogło", "Pogorszyło! Dziurą ucieka tyle samo, a dyszą leci mniej, więc marnuje się prawie połowa. Do końca zapasu statek zyskałby tak ok. 3,2 km/s. Pełnym ciągiem zyskałby ok. 4,4 km/s, a bez dziury ok. 6 km/s.", Read).show(split),
        s("Uratuj wodór", "Oszczędzanie pogorszyło sprawę, a dziury nie zatkasz, dopóki płynie wodór. Zrób tak, żeby jak najwięcej zostało go w zbiorniku.", Try(|a| plant(a, |p| p.scram.is_some()))).needs(&[WARMING, AUTO, SHUT, JAM]).show(lost)
            .hint("SCRAM", "Trzeba zamknąć zawór, ale gorący rdzeń potrzebuje wodoru. Najpierw wyłącz silnik, żeby rdzeń ostygł."),
        s("Poczekaj, aż zawór się zamknie", "Od razu nie można, bo wyłączony rdzeń trzeba chłodzić. Automat zamknie zawór, gdy paliwo ostygnie poniżej 330 °C.", Do("60×", |a| plant(a, |p| p.scram.is_some() && p.rocket.leak && p.rocket.valve == 0.0))).hold(1).needs(COOL).show(lost),
        s("Policz, ile kosztowało chłodzenie", "Zawór jest zamknięty i nic już nie ucieka. W czasie chłodzenia dziurą uciekło mniej więcej cztery razy więcej wodoru, niż przeszło przez rdzeń. Ale większość zapasu ocalała.", Read).halt().show(lost),
        s("Leć od nowa", "Teraz zobacz pilota, który zlekceważył wyciek i leciał do końca.", Do("Od nowa", fresh)).fresh(),
        s("Znowu przebij rurę", "Tym razem niczego nie zmieniaj.", Do("Wyciek wodoru", |a| plant(a, |p| p.rocket.leak))).needs(FLY).show(split),
        s("Leć, aż silnik się wyłączy", "Automat zostawia w zbiorniku 5% wodoru na ochłodzenie rdzenia.", Do("600×", |a| plant(a, |p| p.rocket.leak && matches!(p.scram, Some((Trip::Empty, _)))))).hold(1).needs(LONG).show(split),
        s("Oceń zapas", "Została tona. Bez dziury by wystarczyła. Zgadnij, na ile minut wystarczy teraz.", Read).halt().show(lost),
        s("Patrz na zbiornik", "Zawór musi być otwarty, bo rdzeń jest gorący.", Do("60×", |a| plant(a, |p| p.rocket.leak && p.rocket.tank == 0.0))).needs(COOL).show(lost),
        s("Patrz na rdzeń bez wodoru", "Zapas zniknął w niecałe pięć minut. Ciepło rozpadu dalej grzeje, a chłodzić nie ma czym.", Do("600×", |a| plant(a, |p| p.rocket.tank == 0.0 && p.rocket.peak > 1873.0))).hold(1).needs(COOL).show(lost),
        s("Zobacz koniec tego lotu", "Paliwo ostygło do ok. 840 °C, a potem znów rozgrzało się do ponad 1600 °C. Do stopienia trochę zabrakło: pierwsze minuty chłodzenia zabrały najgorsze ciepło. Tego silnika już jednak nie uruchomisz.", Read).halt().show(lost),
    ],
    end: "Przy wycieku liczy się czas, a nie ciąg: im dłużej zawór jest otwarty, tym więcej tracisz. Dlatego przy dziurze najpierw SCRAM, potem chłodzenie, a na końcu zawór i naprawa. Statek, który ma jeszcze wodór, może uruchomić silnik drugi raz.",
};
/// Na dlugim locie z dziura: ktos sam wylaczyl silnik, wiec zbiornik nie oprozni sie do zapasu.
const LONG: &[Need] = &[WARMING, AUTO, (|p| p.scram.is_some_and(|s| s.0 != Trip::Empty), "Silnik wyłączył się za wcześnie. Zacznij ten lot od nowa.", "Od nowa"), CLOSED, IDLE, DEAD, SHUT, JAM];

fn cracking(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = heating(r);
    v.push(part("Popękane paliwo", r.plant.rocket.cracks));
    v
}
fn rushed(a: &App) -> bool {
    plant(a, |p| p.rocket.hasty)
}
/// Awarie, ktore zmienilyby przebieg rozruchu.
const RACE: &[Need] = &[AUTO, DEAD, SHUT, JAM, SPILL, CLOSED, IDLE];
const LATE: Need = (|p| p.rocket.cracks > 0.02, "Za późno: paliwo zdążyło popękać. Zacznij od nowa i naciśnij SCRAM, gdy tempo przekroczy 80 °C na sekundę.", "Od nowa");

pub const RUSH: Course = Course {
    name: "Nie grzej za szybko",
    about: "Rozgrzej silnik na wyścigi, zniszcz trochę paliwa, a potem naucz się zatrzymać to w porę.",
    fuel: Fuel::Rocket,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom silnik", "Ten już pracuje. Zimny rozgrzewa się ok. dwóch i pół minuty. Zgadnij, czemu nie szybciej, skoro reaktor może dać tyle mocy, ile zechcesz.", Start),
        s("Rozgrzej zimny silnik na wyścigi", "Ten przycisk stawia zimny silnik z wodorem w rurach i każe automatowi grzać bez ograniczeń. Za pierwszym razem nic nie rób.", Do("Za szybki rozruch", rushed)),
        s("Patrz na tempo grzania", "Automat szybko odwraca bor od rdzenia.", Do("1×", |a| plant(a, |p| p.rocket.hasty && p.rocket.haste > SHOCK))).hold(1).needs(RACE).show(cracking),
        s("Zapamiętaj tę liczbę", "Tempo właśnie przekroczyło 80 °C na sekundę. Środek pręta grzeje się i rozszerza szybciej niż brzeg, który chłodzi wodór. Pręt pęka tak jak szklanka zalana wrzątkiem.", Read).halt().show(cracking),
        s("Zobacz, co zrobi automat", "Sam wyłączy silnik, gdy uzna, że jest źle.", Do("1×", |a| plant(a, |p| p.rocket.hasty && p.scram.is_some()))).hold(1).needs(&[AUTO]).show(cracking),
        s("Policz straty", "SCRAM przyszedł za późno. Automat czekał, aż wodoru będzie za mało na taką moc, a na pękanie nie patrzy. W niecałe dziesięć sekund popękało ok. 7% paliwa i nikt go w locie nie naprawi.", Read).halt().show(cracking),
        s("Weź nowy silnik", "Popękanego nie warto grzać drugi raz.", Do("Od nowa", |a| fresh(a) || plant(a, |p| p.rocket.hasty && p.rocket.cracks == 0.0))).fresh(),
        s("Znowu grzej na wyścigi", "Teraz pilnujesz ty.", Do("Za szybki rozruch", rushed)),
        s("Czekaj na 80 °C na sekundę", "Patrz tylko na tempo grzania.", Do("1×", |a| plant(a, |p| p.rocket.hasty && p.rocket.haste > SHOCK))).hold(1).needs(RACE).show(cracking),
        s("Naciśnij SCRAM", "Teraz! Bębny odwrócą bor do rdzenia w ok. sekundę.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some() && p.rocket.cracks <= 0.02))).halt().needs(&[LATE]).show(cracking),
        s("Porównaj obie próby", "Prawie nic nie popękało. Kto patrzy na tempo, a nie tylko na temperaturę, zdąży przed automatem.", Read).show(cracking),
        s("Weź zimny silnik", "Na koniec rozruch, w którym automat pilnuje tempa.", Do("Rozruch", launching)).fresh(),
        Step { crew: Some(prepare), ..s("Rozgrzej go spokojnie", "Załoga schłodziła już rury i włączyła pompę. Automat pilnuje, żeby tempo grzania nie przekroczyło ok. 60 °C na sekundę.", Do("10×", |a| plant(a, |p| p.rocket.chamber > 0.97 * HOT))).calm().needs(&[HASTY, AUTO, DEAD, SHUT, JAM, SPILL, CLOSED, IDLE]).show(cracking) },
        s("Sprawdź paliwo", "Tempo ani razu nie doszło do 80 °C na sekundę i nie pękł ani jeden pręt. Te dwie minuty to cena całego paliwa.", Read).show(cracking),
    ],
    end: "Paliwo niszczy nie tylko za wysoka temperatura, ale też za szybki jej wzrost. W pierwszych prawdziwych próbach takich silników pręty też pękały, choć od drgań, i kawałki rdzenia wylatywały dyszą. W zwykłej grze wyłącz automat i uruchom silnik samemu: obracaj bębny po trochu.",
};
/// Zaloga otwiera zawor, czeka na zimne rury i wlacza pompe.
fn prepare(r: &mut Run) {
    let p = &mut r.plant;
    if !p.starting || p.rocket.open { return }
    p.open_tank(true);
    p.run(20.0);
    p.spin_up(true);
}
