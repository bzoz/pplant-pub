//! Samouczek: lekcje krok po kroku. Tu jest tresc i warunki zaliczenia, a rysuje to `app`.

use crate::app::{num, watts, App};
use crate::paint::V2;
use crate::plan::{Check, End, Fuel, Item, Kind, Plan, Role};
use crate::plant::Plant;
use crate::run::Run;
use Goal::*;

/// Przylacze w projekcie: rodzaj elementu i numer przylacza.
pub type Spot = (Kind, usize);

pub enum Goal {
    /// Postaw element.
    Place(Kind),
    /// Narysuj sciane naczynia: 0 dno, 1 lewa, 2 prawa.
    Wall(usize),
    /// Poprowadz rure i ewentualne zalamania po drodze. Konce sa podane tak, jak plynie woda.
    Join(Role, Spot, Spot, &'static [V2]),
    /// Wstaw armature w rure.
    Gear(Kind, Role),
    Start,
    /// Cos do zrobienia w czasie pracy: podswietlony przycisk i warunek. Gdy przyciskiem jest tempo, zostaje czekac.
    Do(&'static str, fn(&App) -> bool),
    /// Suwak do ustawienia: ktory, co teraz pokazuje i jaki zakres wystarczy. Srodkowa liczba to cel, do ktorego suwak doskakuje.
    Set(&'static str, fn(&Run) -> f64, [f64; 3]),
    /// Do przeczytania: idzie dalej po kliknieciu.
    Read,
}

/// Wskazniki na karcie lekcji: na telefonie panel z pomiarami jest schowany.
type Show = fn(&Run) -> Vec<(&'static str, String)>;

pub struct Step {
    pub title: &'static str,
    pub text: &'static str,
    pub goal: Goal,
    /// Ile poprzednich krokow musi byc dalej spelnionych. Gdy gracz ktorys cofnie, lekcja do niego wraca.
    hold: usize,
    pub show: Option<Show>,
}

pub struct Course {
    pub name: &'static str,
    pub about: &'static str,
    pub fuel: Fuel,
    /// Co jest na kartce na poczatku.
    given: Given,
    /// Wylaczenie reaktora psuje te lekcje.
    calm: bool,
    pub steps: &'static [Step],
    pub end: &'static str,
}

enum Given {
    Nothing,
    /// Pusta kartka w skali czajnika.
    Kettle,
    /// Sama turbina z generatorem.
    Turbine,
    /// Maszynownia i obudowa, bez reaktora.
    Machines,
    All,
}

const fn s(title: &'static str, text: &'static str, goal: Goal) -> Step {
    Step { title, text, goal, hold: 0, show: None }
}
impl Step {
    const fn hold(self, hold: usize) -> Step {
        Step { hold, ..self }
    }
    const fn show(self, f: Show) -> Step {
        Step { show: Some(f), ..self }
    }
}

fn plant(a: &App, f: impl Fn(&Plant) -> bool) -> bool {
    a.run.as_ref().is_some_and(|r| f(&r.plant))
}
fn stage(a: &App, n: usize) -> bool {
    a.run.as_ref().and_then(|r| r.steps).is_some_and(|s| s[n])
}
fn mw(v: f64) -> String {
    let (v, u) = watts(v);
    format!("{v} {u}")
}
fn deg(v: f64) -> String {
    format!("{} °C", num(v, 0))
}
fn percent(v: f64) -> String {
    format!("{}%", num(100.0 * v, 0))
}
/// Woda i to, ile brakuje jej do odsloniecia rdzenia.
fn depth(r: &Run) -> Vec<(&'static str, String)> {
    let m = |v: f64| format!("{} m", num(v, 1));
    vec![("Poziom wody", m(r.plant.level())), ("Czubek rdzenia", m(r.plant.spec.core[1]))]
}
fn heats(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Temperatura źródła", deg(r.plant.fuel)), ("Temperatura wody", deg(r.plant.vessel.s.t))]
}
fn reactor(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power()))]
}
/// Nastawiona temperatura zrodla; przy nastawianiu mocy tego suwaka nie ma, wiec zaden zakres nie pasuje.
fn warmth(r: &Run) -> f64 {
    if r.plant.by_power { f64::NAN } else { r.plant.heat_set }
}

/// Kolejnosc na liscie. Numery lekcji sa zapisane u graczy, wiec nowe dochodza na koncu tablicy.
pub const ORDER: [usize; 8] = [6, 7, 0, 1, 2, 3, 4, 5];

pub const COURSES: [Course; 8] = [
    Course {
        name: "Zbuduj pierwszy reaktor",
        about: "Od pustej kartki do działającego reaktora w basenie.",
        fuel: Fuel::Pool,
        given: Given::Nothing,
        calm: true,
        steps: &[
            s("Postaw basen", "Zaczynamy od najbezpieczniejszego reaktora: rdzenia pod wodą. Najpierw sam basen.", Place(Kind::Pool)),
            s("Wstaw rdzeń", "W rdzeniu pękają atomy uranu i powstaje ciepło. Kilka metrów wody nad nim zatrzyma promieniowanie.", Place(Kind::Core)),
            s("Postaw wymiennik ciepła", "Woda z basenu dotyka paliwa, więc nie wolno jej wypuścić na zewnątrz. W wymienniku odda ciepło drugiej wodzie, ale się z nią nie zmiesza.", Place(Kind::Exchanger)),
            s("Postaw chłodnię", "Tu ciepło ucieka do powietrza.", Place(Kind::Tower)),
            s("Poprowadź rurę z basenu", "Ciepła woda zbiera się u góry basenu, dlatego stąd płynie do wymiennika.", Join(Role::PoolOut, (Kind::Pool, 0), (Kind::Exchanger, 0), &[])),
            s("Wstaw pompę w rurę", "Sama rura nie wystarczy, coś musi pchać wodę. Strzałka na pompie pokazuje, dokąd woda płynie.", Gear(Kind::Pump, Role::PoolOut)),
            s("Poprowadź rurę powrotną", "Ochłodzona woda wraca na dno basenu, prosto pod rdzeń.", Join(Role::PoolIn, (Kind::Exchanger, 1), (Kind::Pool, 1), &[])),
            s("Połącz wymiennik z chłodnią", "To już drugi obieg, z czystą wodą. Zabierze ciepło z wymiennika do chłodni.", Join(Role::Hot, (Kind::Exchanger, 2), (Kind::Tower, 0), &[])),
            s("Zamknij drugi obieg", "Zimna woda wraca z dołu chłodni do wymiennika.", Join(Role::Cold, (Kind::Tower, 1), (Kind::Exchanger, 3), &[[740.0, 420.0]])),
            s("Wstaw drugą pompę", "Każdy obieg potrzebuje własnej pompy.", Gear(Kind::Pump, Role::Cold)),
            s("Uruchom reaktor", "Oba obiegi są zamknięte i każdy ma pompę. Można ruszać.", Start),
            s("Zatrzymaj chłodzenie", "Działa! Zobaczmy, po co były te wszystkie rury. Zatrzymaj pompę, która tłoczy wodę z chłodni.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))),
            s("Poczekaj, aż woda się nagrzeje", "Rdzeń dalej grzeje, a nikt nie zabiera ciepła. Wody jest dużo, więc robi się cieplejsza powoli i masz dużo czasu na reakcję.", Do("60×", |a| plant(a, |p| p.vessel.s.t > 40.0)))
                .hold(1).show(|r| vec![("Temperatura wody", format!("{} / 40 °C", num(r.plant.vessel.s.t, 0)))]),
            s("Włącz chłodzenie", "Woda ma już ponad 40 °C. Włącz pompę z powrotem, a basen znów zacznie stygnąć.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set > 0.0))),
        ],
        end: "To cała zasada: rdzeń grzeje wodę, a obiegi zabierają ciepło. Każda elektrownia atomowa robi to samo, tylko goręcej.",
    },
    Course {
        name: "Naucz się sterować",
        about: "Pręty, SCRAM i ciepło, którego nie da się wyłączyć.",
        fuel: Fuel::Pool,
        given: Given::All,
        calm: false,
        steps: &[
            s("Uruchom reaktor", "To ten sam reaktor w basenie, już gotowy.", Start),
            s("Sprawdź, skąd są liczby", "Każdy wskaźnik umie pokazać, jak go policzono. Zacznij od poziomu wody.", Do("Poziom wody", |a| a.topic == 3)),
            s("Przeczytaj wzór", "Pod wskaźnikami jest teraz wzór, a niżej ten sam wzór z liczbami z tej chwili. Tak działa każdy wskaźnik.", Read),
            s("Wyłącz reaktor", "Neutrony rozbijają atomy uranu, a z każdego wylatują następne neutrony. SCRAM wrzuca do rdzenia wszystkie pręty. One łapią neutrony i reakcja gaśnie.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))),
            s("Spójrz na moc", "Reakcja ustała, a moc nie spadła do zera. Resztki rozbitych atomów dalej się rozpadają i grzeją. Dlatego wyłączony reaktor też trzeba chłodzić.", Read).show(reactor),
            s("Skasuj SCRAM", "Pręty są na dole, więc można zaczynać od nowa. Ten sam przycisk zdejmuje blokadę.", Do("Skasuj SCRAM", |a| plant(a, |p| p.scram.is_none()))),
            s("Wyłącz automat", "Dotąd prętami ruszał automat. Teraz twoja kolej.", Do("Automat", |a| plant(a, |p| !p.auto))).hold(1),
            s("Wysuń pręty", "Im głębiej siedzą pręty, tym więcej neutronów łapią. Ustaw mniej więcej 36%.", Set("Pręty wsunięte", |r| r.rods_goal, [0.27, 0.36, 0.45])).hold(1),
            s("Poczekaj na moc", "Pręty jadą powoli, a moc rośnie z opóźnieniem.", Do("1×", |a| plant(a, |p| p.scram.is_none() && p.power() > 0.85 * p.spec.rated)))
                .hold(2).show(|r| vec![("Pręty wsunięte", percent(r.plant.rods)), ("Moc reaktora", mw(r.plant.power()))]),
            s("Zauważ, że moc staje sama", "Moc podskoczyła, ale zaraz sama opadnie. Gorące paliwo łapie więcej neutronów i hamuje reakcję. To najważniejszy bezpiecznik tego reaktora.", Read).show(reactor),
            s("Wyrwij pręt", "Sprawdźmy ten hamulec w najgorszym wypadku: pręt nagle wylatuje z rdzenia.", Do("Wyrwany pręt", |a| plant(a, |p| p.core.pulled.is_some() && p.peak > 20.0 * p.spec.rated))),
            s("Zobacz, jak wysoko skoczyła moc", "Moc skoczyła ponad sto razy i zgasła w ułamku sekundy. Zatrzymało ją rozgrzane paliwo, a nie pręty.", Read)
                .show(|r| vec![("Najwyższa moc", mw(r.plant.peak)), ("Moc reaktora", mw(r.plant.power()))]),
        ],
        end: "Umiesz już wyłączyć reaktor i ruszyć go od nowa. Nie każdy ma taki hamulec w paliwie: porównaj reaktor testowy z pokrywą.",
    },
    Course {
        name: "Zbuduj elektrownię",
        about: "Dokładasz reaktor do turbiny i podłączasz zabezpieczenia.",
        fuel: Fuel::Bwr,
        given: Given::Machines,
        calm: false,
        steps: &[
            s("Postaw zbiornik ciśnieniowy", "Turbina, skraplacz i chłodnia już stoją. Brakuje reaktora. Zbiornik musi stać w obudowie bezpieczeństwa, która zatrzyma wyciek.", Place(Kind::Vessel)),
            s("Wstaw rdzeń", "Rdzeń musi być głęboko pod wodą. W tym reaktorze woda ma wrzeć: para zbierze się nad nią.", Place(Kind::Core)),
            s("Poprowadź parę do turbiny", "Para wychodzi wierzchem zbiornika. Ma 70 barów, czyli 70 razy wyższe ciśnienie niż powietrze wokół nas. Zakręci wałem i generatorem.", Join(Role::Main, (Kind::Vessel, 0), (Kind::Turbine, 0), &[[210.0, 70.0]])),
            s("Wstaw zawór na rurze parowej", "Gdy rura pęknie za zaworem, zamkniesz go i para przestanie uciekać.", Gear(Kind::Valve, Role::Main)),
            s("Zawróć wodę do reaktora", "W skraplaczu para znów staje się wodą. Z jego dna wraca do zbiornika, żeby krążyć w kółko.", Join(Role::Feed, (Kind::Condenser, 1), (Kind::Vessel, 2), &[])),
            s("Wstaw pompę zasilającą", "W skraplaczu jest prawie próżnia, a w reaktorze 70 barów. Bez pompy woda nie wróci.", Gear(Kind::Pump, Role::Feed)),
            s("Dodaj drogę ucieczki pary", "Elektrownia by już ruszyła, ale bez zabezpieczeń. Gdy ciśnienie będzie za duże, para ucieknie tędy do wody na dnie obudowy.", Join(Role::Relief, (Kind::Vessel, 1), (Kind::Containment, 0), &[])),
            s("Wstaw zawór bezpieczeństwa", "Otworzy się sam, gdy ciśnienie będzie za duże. Bez niego mógłby pęknąć zbiornik.", Gear(Kind::Relief, Role::Relief)),
            s("Dodaj obejście turbiny", "Gdy turbina nagle stanie, para musi mieć dokąd pójść. Ta rura prowadzi ją prosto do skraplacza.", Join(Role::Bypass, (Kind::Vessel, 1), (Kind::Condenser, 4), &[[340.0, 200.0], [500.0, 200.0]])),
            s("Wstaw zawór na obejściu", "Zwykle jest zamknięty. Gdy turbina stanie, automat go otworzy i para pójdzie bokiem.", Gear(Kind::Valve, Role::Bypass)),
            s("Postaw wtrysk awaryjny", "To zapas wody i osobna pompa na wypadek, gdy w reaktorze zacznie jej brakować.", Place(Kind::Injection)),
            s("Podłącz wtrysk", "Zapas musi mieć własną drogę do reaktora, z lewej strony zbiornika.", Join(Role::Injection, (Kind::Injection, 0), (Kind::Vessel, 3), &[])),
            s("Uruchom elektrownię", "Wszystkie zabezpieczenia są na miejscu.", Start),
            // Bez WebGPU nie ma widoku realistycznego.
            s("Obejrzyj swoje dzieło", "Prąd już płynie do sieci. Zobacz, jak ta elektrownia wygląda naprawdę.", Do("Realistyczny", |a| a.real || a.flat)).show(|r| vec![("Prąd do sieci", mw(r.plant.electric))]),
        ],
        end: "Prądu jest około trzech razy mniej niż ciepła z rdzenia. Reszta ucieka chłodnią i żadna elektrownia cieplna tego nie uniknie.",
    },
    Course {
        name: "Rozruch od zera",
        about: "Od zimnego reaktora do prądu w sieci.",
        fuel: Fuel::Bwr,
        given: Given::All,
        calm: true,
        steps: &[
            s("Uruchom elektrownię", "Gra zaczyna od razu od pełnej mocy. Za chwilę cofniemy się do prawdziwego początku.", Start),
            s("Zacznij od zimnego reaktora", "Teraz wszystkie pręty będą wsunięte, a woda chłodna.", Do("Rozruch", |a| a.run.as_ref().is_some_and(|r| r.steps.is_some()))),
            s("Poczekaj na reakcję łańcuchową", "Automat wyciąga pręty po kawałku. W pewnej chwili reakcja zacznie podtrzymywać się sama.", Do("60×", |a| stage(a, 0))).hold(1),
            s("Rozgrzej reaktor", "Gruba stal musi grzać się równo, najwyżej 55 °C na godzinę. Dlatego potrwa to kilka godzin.", Do("600×", |a| stage(a, 1)))
                .hold(2).show(|r| vec![("Temperatura wody", deg(r.plant.vessel.s.t)), ("Ciśnienie", format!("{} / {} bar", num(r.plant.pressure(), 0), num(r.plant.spec.pressure, 0)))]),
            s("Włącz turbinę", "Ciśnienie jest gotowe. Wpuść parę na łopatki.", Do("Turbina", |a| plant(a, |p| p.turbine_on))).hold(3),
            s("Poczekaj na pełne obroty", "Wał rozpędza się dziesięć minut. Generator musi kręcić się dokładnie w rytmie sieci.", Do("60×", |a| stage(a, 2)))
                .hold(4).show(|r| vec![("Obroty turbiny", percent(r.plant.speed))]),
            s("Połącz się z siecią", "Obroty się zgadzają, więc można się połączyć. Zrobione za wcześnie, odcięłoby turbinę.", Do("Sieć", |a| plant(a, |p| p.grid))).hold(5),
            s("Dojdź do pełnej mocy", "Automat podnosi moc reaktora, a za nią rośnie prąd.", Do("60×", |a| stage(a, 4)))
                .hold(6).show(|r| vec![("Moc reaktora", mw(r.plant.power())), ("Prąd do sieci", mw(r.plant.electric))]),
        ],
        end: "Elektrownia pracuje pełną mocą. Prawdziwy rozruch wygląda podobnie i zajmuje od jednego do kilku dni.",
    },
    Course {
        name: "Uratuj rdzeń",
        about: "Reaktor traci wodę, a ty masz kilka minut.",
        fuel: Fuel::Bwr,
        given: Given::All,
        calm: false,
        steps: &[
            s("Uruchom elektrownię", "Zepsujemy ją celowo, żeby zobaczyć, co naprawdę grozi reaktorowi.", Start),
            s("Wyłącz wtrysk awaryjny", "Sam dolałby wody i uratował reaktor za ciebie.", Do("Wtrysk awaryjny", |a| plant(a, |p| !p.injection_ok))),
            s("Zatrzymaj pompę zasilającą", "Para dalej będzie odpływać do turbiny, a woda przestanie wracać.", Do("Pompa zasilająca", |a| plant(a, |p| !p.feed_on))).hold(1).show(depth),
            s("Obserwuj poziom wody", "Przy niskim poziomie reaktor sam zrobi SCRAM. Reakcja ustanie, ale paliwo dalej będzie gotować wodę.", Do("10×", |a| plant(a, |p| p.scram.is_some() && p.level() < 0.665 * p.spec.level))).hold(2).show(depth),
            s("Dolej wody!", "Zatrzymaliśmy czas. Gdyby płynął, za niecałe trzy minuty rdzeń zacząłby wystawać z wody.", Do("Pompa zasilająca", |a| plant(a, |p| p.feed_on))).show(depth),
            s("Włącz też wtrysk", "Zabezpieczenia mają być zawsze gotowe.", Do("Wtrysk awaryjny", |a| plant(a, |p| p.injection_ok))).hold(1).show(depth),
            s("Poczekaj, aż woda wróci", "Puść czas i zobacz, jak zimna woda znów przykrywa rdzeń z zapasem.", Do("10×", |a| plant(a, |p| p.level() > 0.8 * p.spec.level))).hold(2).show(depth),
        ],
        end: "Rdzeń jest cały. W Three Mile Island i w Fukushimie zabrakło właśnie wody po wyłączeniu reaktora. Oba wypadki możesz powtórzyć: pierwszy w PWR, drugi w BWR.",
    },
    Course {
        name: "Bor, hamulec w wodzie",
        about: "Po co w wodzie reaktora PWR jest bor.",
        fuel: Fuel::Pwr,
        given: Given::All,
        calm: true,
        steps: &[
            s("Uruchom elektrownię", "To PWR, najczęstszy typ reaktora. Moc hamują w nim dwie rzeczy: pręty i bor rozpuszczony w wodzie.", Start),
            s("Sprawdź, ile jest boru", "Bor to pierwiastek, który łapie neutrony, tak jak pręty.", Do("Bor w wodzie", |a| a.topic == 8)),
            s("Zobacz, czym bor różni się od prętów", "Pręt działa tam, gdzie siedzi, a bor jest w całej wodzie naraz. Jednostka ppm to gram boru na tonę wody.", Read).show(|r| vec![("Bor w wodzie", format!("{} ppm", num(r.plant.boron, 0)))]),
            s("Przejmij bor", "Dotąd stężenia pilnował automat. Teraz twoja kolej.", Do("Automat boru", |a| plant(a, |p| !p.boron_auto))),
            // Powyzej 870 ppm prety wychodza do konca i moc spada, dlatego suwak doskakuje do 850.
            s("Dodaj boru", "Ustaw mniej więcej 850 ppm. Pompy zaczną wtłaczać roztwór kwasu borowego.", Set("Zadany bor", |r| r.plant.boron_set, [820.0, 850.0, 950.0])).hold(1),
            s("Poczekaj, aż się rozpuści", "Więcej boru to mniej neutronów, więc automat musi wysunąć pręty, żeby utrzymać moc.", Do("10×", |a| plant(a, |p| p.boron > p.boron_set - 5.0)))
                .hold(2).show(|r| vec![("Bor w wodzie", format!("{} / {} ppm", num(r.plant.boron, 0), num(r.plant.boron_set, 0))), ("Pręty wsunięte", percent(r.plant.rods))]),
            s("Zauważ zamianę", "Bor i pręty robią to samo, więc jedno zastępuje drugie. Pręty działają w sekundy, ale zniekształcają rozkład mocy. Bor działa powoli i równo, dlatego wyrównuje się nim zmiany z godzin i miesięcy.", Read)
                .show(|r| vec![("Pręty wsunięte", percent(r.plant.rods))]),
            s("Oddaj bor automatowi", "Automat doda albo rozcieńczy bor, gdy pręty odjadą za daleko od swojego miejsca.", Do("Automat boru", |a| plant(a, |p| p.boron_auto))),
        ],
        end: "Świeże paliwo ma zapas reaktywności, więc na początku boru jest dużo. Z miesiąca na miesiąc rozcieńcza się go czystą wodą, a gdy dojdzie prawie do zera, pora wymienić paliwo.",
    },
    Course {
        name: "Zacznij od czajnika",
        about: "Magiczne źródło ciepła, trochę wody i pytanie, skąd się bierze para.",
        fuel: Fuel::Magic,
        given: Given::Kettle,
        calm: false,
        steps: &[
            s("Narysuj dno czajnika", "Każda elektrownia cieplna to wielki czajnik. Zbudujmy mały, ze ścian.", Wall(0)),
            s("Dorysuj lewy bok", "Woda rozlałaby się po samym dnie.", Wall(1)),
            s("Dorysuj prawy bok", "Gdy ostatnia ściana zetknie się z dnem, naczynie będzie szczelne i utrzyma wodę. Góra zostaje otwarta.", Wall(2)),
            s("Wstaw źródło ciepła", "To źródło jest magiczne: grzeje, a my na razie nie pytamy dlaczego. Stanie na dnie, pod wodą.", Place(Kind::Core)),
            s("Uruchom czajnik", "W środku jest półtora litra wody o temperaturze 20 °C.", Start),
            s("Nastaw 90 °C", "Najpierw sterujemy temperaturą źródła. Wystarczy mniej więcej 90 °C.", Set("Temperatura źródła", warmth, [78.0, 90.0, 99.0])),
            s("Poczekaj, aż woda się nagrzeje", "Ciepło płynie tylko od gorącego do zimnego. Im mniejsza różnica temperatur, tym słabiej grzeje źródło. Patrz, jak spada jego moc.", Do("10×", |a| plant(a, |p| p.vessel.s.t > p.heat_set - 4.0)))
                .hold(1).show(|r| vec![("Moc źródła", mw(r.plant.power())), ("Temperatura wody", deg(r.plant.vessel.s.t))]),
            s("Zauważ, że moc spadła", "Woda dogoniła źródło i prawie przestała brać ciepło. Może tak stać cały dzień i nigdy się nie zagotuje.", Read).show(|r| vec![("Moc źródła", mw(r.plant.power()))]),
            s("Nastaw 120 °C", "Woda wrze w 100 °C, więc źródło musi być gorętsze. Wystarczy mniej więcej 120 °C.", Set("Temperatura źródła", warmth, [106.0, 120.0, 140.0])),
            s("Zagotuj wodę", "Jeszcze chwila. Zwróć uwagę, na ilu stopniach woda się zatrzyma.", Do("10×", |a| plant(a, |p| p.vapour > 2.0e-4))).hold(1).show(heats),
            s("Sprawdź temperaturę wody", "Źródło jest gorętsze, a woda stoi na 100 °C. Całe ciepło idzie teraz na zamianę wody w parę. Żeby odparować litr wody, trzeba ponad pięć razy więcej ciepła, niż żeby ogrzać go od 0 do 100 °C.", Read).show(heats),
            s("Nastawiaj moc zamiast temperatury", "Prawdziwe źródła nie mają nastawionej temperatury. Grzałka, węgiel i uran dają pewną moc, a temperatura wychodzi sama.", Do("Moc", |a| plant(a, |p| p.by_power))),
            s("Nastaw 2 kW", "Tyle ma zwykły czajnik elektryczny.", Set("Moc źródła", |r| r.plant.target, [0.75, 1.0, 1.25])).hold(1),
            s("Patrz, jak ubywa wody", "Para ucieka, a nikt nie dolewa. Źródło jest tylko trochę cieplejsze od wody, bo wrząca woda świetnie odbiera ciepło.", Do("60×", |a| plant(a, |p| p.bare() > 0.5)))
                .hold(2).show(|r| vec![("Ilość wody", format!("{} l", num(r.plant.vessel.water() * 1000.0, 2))), ("Temperatura źródła", deg(r.plant.fuel))]),
            s("Zobacz, co robi suche źródło", "Nastawiona moc jest ta sama, ale prawie nie ma już wody, która zabierała ciepło. Źródło nagrzewa samo siebie, aż zacznie świecić.", Do("10×", |a| plant(a, |p| p.fuel > 550.0)))
                .hold(3).show(|r| vec![("Temperatura źródła", deg(r.plant.fuel))]),
            s("Dolej wody", "Dokładnie tak topi się reaktor, w którym zabraknie wody. Tu wystarczy dolać.", Do("Dolej wody", |a| plant(a, |p| p.level() > 0.9 * p.spec.level))).show(|r| vec![("Temperatura źródła", deg(r.plant.fuel))]),
        ],
        end: "Zapamiętaj trzy rzeczy. Źródło daje moc, a temperatura zależy od tego, jak dobrze ktoś odbiera ciepło. Wrząca woda odbiera je świetnie. Bez wody robi się bardzo gorąco.",
    },
    Course {
        name: "Z czajnika elektrownia",
        about: "To samo źródło w szczelnym zbiorniku. Para kręci turbiną, a chłodnia zabiera resztę.",
        fuel: Fuel::Magic,
        given: Given::Turbine,
        calm: false,
        steps: &[
            s("Postaw szczelny zbiornik", "Z czajnika para ucieka. W zamkniętym zbiorniku zostaje i ciśnienie rośnie do 70 barów, czyli 70 razy więcej niż wokół nas. Woda wrze wtedy dopiero w 286 °C.", Place(Kind::Vessel)),
            s("Wstaw źródło ciepła", "To samo magiczne źródło, tylko dwa miliony razy mocniejsze. Musi być głęboko pod wodą.", Place(Kind::Core)),
            s("Wypuść parę na turbinę", "Para zbiera się u góry zbiornika i chce się rozprężyć. Niech po drodze popchnie łopatki turbiny.", Join(Role::Main, (Kind::Vessel, 0), (Kind::Turbine, 0), &[[80.0, 70.0]])),
            s("Postaw skraplacz", "Za turbiną para jest już słaba, ale to nadal nasza woda. Szkoda ją wypuścić. W skraplaczu dotknie zimnych rurek i znów będzie wodą.", Place(Kind::Condenser)),
            s("Połącz turbinę ze skraplaczem", "Znikająca para zostawia po sobie próżnię, która ciągnie następną parę przez turbinę.", Join(Role::Exhaust, (Kind::Turbine, 1), (Kind::Condenser, 0), &[])),
            s("Zawróć wodę do zbiornika", "Czajnik wysechł, bo woda uciekała. Tutaj wraca z dna skraplacza do zbiornika.", Join(Role::Feed, (Kind::Condenser, 1), (Kind::Vessel, 2), &[])),
            s("Wstaw pompę zasilającą", "W zbiorniku jest wysokie ciśnienie, więc wodę trzeba tam wepchnąć. Strzałka na pompie pokazuje, dokąd woda płynie.", Gear(Kind::Pump, Role::Feed)),
            s("Postaw chłodnię", "Rurki w skraplaczu muszą być stale zimne. Ciepło, które od nich odbierzemy, wypuści do powietrza chłodnia.", Place(Kind::Tower)),
            s("Odprowadź ciepłą wodę", "To osobny obieg: jego woda nie miesza się z wodą ze zbiornika. Ze skraplacza zabiera ciepło do chłodni.", Join(Role::Hot, (Kind::Condenser, 2), (Kind::Tower, 0), &[])),
            s("Zamknij obieg chłodzenia", "Ochłodzona woda wraca z dołu chłodni do skraplacza.", Join(Role::Cold, (Kind::Tower, 1), (Kind::Condenser, 3), &[[710.0, 410.0]])),
            s("Wstaw pompę chłodzącą", "Bez niej woda w rurkach stałaby w miejscu.", Gear(Kind::Pump, Role::Cold)),
            s("Uruchom elektrownię", "Woda krąży w kółko, a ciepło idzie w jedną stronę: ze źródła do powietrza.", Start),
            s("Policz, dokąd idzie ciepło", "Z trzech części ciepła jedna staje się prądem, a dwie trzeba wyrzucić.", Read)
                .show(|r| vec![("Moc źródła", mw(r.plant.power())), ("Prąd do sieci", mw(r.plant.electric)), ("Ciepło do chłodni", mw(r.plant.rejected))]),
            s("Wyłącz pompę chłodzącą", "Skoro to ciepło i tak przepada, może da się bez chłodzenia? Sprawdź.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))),
            s("Patrz, co się stanie", "Skraplacz się nagrzewa i próżnia znika. Turbina stanie, para nie będzie miała dokąd pójść, a źródło dalej grzeje.", Do("10×", |a| plant(a, |p| p.scram.is_some())))
                .hold(1).show(|r| vec![("Prąd do sieci", mw(r.plant.electric)), ("Ciśnienie", format!("{} bar", num(r.plant.pressure(), 1)))]),
            s("Zobacz, kto wyłączył źródło", "Ciśnienie rosło, więc automat wyłączył źródło. Magiczne gaśnie od razu. Prawdziwy uran po wyłączeniu grzeje jeszcze przez wiele dni i dlatego potrzebuje tylu zabezpieczeń.", Read),
            s("Włącz chłodzenie", "Elektrownia bez chłodzenia nie pracuje, choćby miała najlepsze źródło ciepła.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set > 0.0))),
        ],
        end: "Zamień magiczne źródło na rdzeń z uranem i masz reaktor wodny wrzący, czyli BWR. Reszta zostaje taka sama. W następnych lekcjach poznasz to prawdziwe źródło.",
    },
];

pub struct Lesson {
    pub n: usize,
    pub at: usize,
    /// Numer rozruchu, ktory lekcja juz widziala.
    pub launched: u32,
    /// Wzor, z ktorego biora sie zaznaczone miejsca.
    pub model: Plan,
    /// Karta na ekranie: klikniecie w nia nie trafia w rysunek.
    pub card: [f32; 4],
}

impl Lesson {
    pub fn new(n: usize) -> Self {
        let model = if matches!(COURSES[n].given, Given::Kettle) { Plan::kettle() } else { Plan::preset(COURSES[n].fuel) };
        Lesson { n, at: 0, launched: 0, model, card: [0.0; 4] }
    }
    pub fn course(&self) -> &'static Course {
        &COURSES[self.n]
    }
    /// Srodek armatury we wzorze: tam lezy tez rura w rysunku.
    pub fn gear(&self, k: Kind, r: Role) -> Option<V2> {
        let c = self.model.check();
        let id = c.chains.iter().filter(|c| c.role == r).flat_map(|c| &c.gear).find(|g| self.model.item(g.0).is_some_and(|i| i.kind == k))?.0;
        self.model.item(id).map(|i| i.center())
    }
    /// Sciana naczynia we wzorze.
    pub fn wall(&self, n: usize) -> Option<Item> {
        self.model.first(Kind::Pool).map(|p| Plan::walls(p.bounds())[n].clone())
    }
    /// Biezacy krok albo nic, gdy lekcja jest skonczona.
    pub fn step(&self) -> Option<&'static Step> {
        COURSES[self.n].steps.get(self.at)
    }
    /// Pierwszy krok w dzialajacej elektrowni.
    pub fn working(&self) -> usize {
        self.course().steps.iter().position(|s| matches!(s.goal, Start)).map_or(0, |k| k + 1)
    }
    /// Krok, do ktorego trzeba wrocic, bo gracz cofnal to, na czym stoi biezacy.
    pub fn undone(&self, a: &App) -> Option<usize> {
        let hold = self.step()?.hold;
        (self.at - hold..self.at).find(|&k| !self.course().steps[k].goal.met(a))
    }
    /// Rysunek na poczatek lekcji.
    pub fn sheet(&self) -> Plan {
        let mut p = self.model.clone();
        match self.course().given {
            Given::All => return p,
            Given::Nothing | Given::Kettle => (p.items, p.pipes) = (vec![], vec![]),
            Given::Turbine => {
                p.items.retain(|i| matches!(i.kind, Kind::Turbine | Kind::Generator));
                p.pipes.clear();
            }
            Given::Machines => {
                let keep = [Role::Exhaust, Role::Hot, Role::Cold];
                for c in p.check().chains.iter().filter(|c| !keep.contains(&c.role)) {
                    p.pipes.retain(|q| c.pipes.iter().all(|x| x.0 != q.id));
                    p.items.retain(|i| c.gear.iter().all(|x| x.0 != i.id));
                }
                p.items.retain(|i| !matches!(i.kind, Kind::Vessel | Kind::Core | Kind::Injection));
            }
        }
        p.name = match self.course().given {
            Given::Kettle => "Mój czajnik",
            Given::Nothing => "Mój pierwszy reaktor",
            _ => "Moja elektrownia",
        }.into();
        p
    }
}

/// Czy sciana lezy mniej wiecej tam, gdzie wzor.
pub fn like(a: &Item, b: &Item) -> bool {
    let (p, q) = (a.bounds(), b.bounds());
    (0..4).all(|n| (p[n] - q[n]).abs() < 60.0)
}

pub fn find(plan: &Plan, s: Spot) -> Option<End> {
    plan.first(s.0).map(|i| (i.id, s.1))
}

/// Czy tego przebiegu nie da sie juz doprowadzic do konca lekcji.
fn spoiled(a: &App) -> bool {
    let calm = a.lesson.as_ref().is_some_and(|l| l.course().calm);
    plant(a, |p| calm && p.scram.is_some() || p.hole.is_some() || p.ruptured || p.shattered || p.exploded || p.lost || !p.spec.magic && p.melted() > 0.01)
}

impl Goal {
    /// Czy to budowanie: takie kroki sprawdzamy stale, bo element mozna usunac.
    pub fn build(&self) -> bool {
        matches!(self, Place(_) | Wall(_) | Join(..) | Gear(..))
    }
    /// Tempo, przy ktorym krok wystarczy przeczekac.
    pub fn pace(&self) -> Option<f32> {
        match self {
            Do(b, _) => b.strip_suffix('×')?.parse().ok(),
            _ => None,
        }
    }
    pub fn met(&self, a: &App) -> bool {
        match self {
            Start => a.run.is_some(),
            Do(_, done) => done(a),
            Set(_, now, [lo, _, hi]) => a.run.as_ref().is_some_and(|r| (*lo..=*hi).contains(&now(r))),
            Read => false,
            Wall(n) => a.plan.first(Kind::Pool).is_some() || a.lesson.as_ref().and_then(|l| l.wall(*n)).is_some_and(|w| a.plan.items.iter().any(|i| i.kind == Kind::Wall && like(i, &w))),
            _ => self.built(&a.plan, &a.check),
        }
    }
    fn built(&self, plan: &Plan, check: &Check) -> bool {
        match self {
            Place(Kind::Core) => check.spec.is_some() && !check.notes.iter().any(|n| n.1 == "Rdzeń wystaje nad wodę"),
            Place(Kind::Vessel) => plan.first(Kind::Vessel).is_some_and(|v| plan.first(Kind::Containment).is_none_or(|b| b.holds(v.center()))),
            Place(k) => plan.first(*k).is_some(),
            Join(r, ..) => check.chains.iter().any(|c| c.role == *r),
            Gear(k, r) => gears(plan, check, *k, *r).any(|good| good),
            _ => true,
        }
    }
    /// Suwak z lekcji doskakuje do celu, bo na telefonie trudno trafic w liczbe.
    pub fn snug(&self, name: &str, v: f64) -> f64 {
        match self {
            Set(n, _, [lo, aim, hi]) if *n == name && (*lo..=*hi).contains(&v) => *aim,
            _ => v,
        }
    }
    /// Co przeszkadza w tym kroku i ktora kontrolka to naprawi (pusta, gdy zadna).
    pub fn trouble(&self, a: &App) -> Option<(&'static str, &'static str)> {
        let paused = a.run.as_ref().is_some_and(|r| r.paused);
        let off = plant(a, |p| p.scram.is_some());
        Some(match self {
            _ if self.build() && a.run.is_some() => ("Budowa nie jest jeszcze skończona.", "Projekt"),
            Place(k) if a.plan.first(*k).is_some() => ("Element stoi w złym miejscu. Przeciągnij go w zaznaczone.", ""),
            Gear(k, r) if gears(&a.plan, &a.check, *k, *r).next().is_some() => (if a.small() { "Pompa tłoczy w złą stronę. Stuknij ją, otwórz Właściwości i zmień stronę tłoczenia." } else { "Pompa tłoczy w złą stronę. Kliknij ją i naciśnij F." }, ""),
            Start if !a.check.ready() => ("Rysunek jest niepełny. Czego brakuje, mówi Sprawdzenie projektu.", ""),
            Do(..) | Set(..) if spoiled(a) => ("Coś się zepsuło i tak tej lekcji nie skończysz. Spróbuj jeszcze raz.", if a.run.as_ref().is_some_and(|r| r.steps.is_some()) { "Rozruch" } else { "Od nowa" }),
            Do(..) | Set(..) if off && plant(a, |p| p.spec.magic && p.spec.open) => ("Źródło jest wyłączone.", "Włącz źródło"),
            Set("Pręty wsunięte", ..) | Do("1×" | "Wyrwany pręt", _) if off => ("Reaktor jest wyłączony, więc pręty się nie ruszą.", "Skasuj SCRAM"),
            Set("Temperatura źródła", ..) if plant(a, |p| p.by_power) => ("Teraz nastawiasz moc, a potrzebna jest temperatura.", "Temperatura"),
            Do(b, _) if self.pace().is_some() && paused => ("Czas stoi.", b),
            Do("Skasuj SCRAM" | "Wyrwany pręt", _) if paused => ("Czas stoi.", "1×"),
            _ => return None,
        })
    }
    /// Podpowiedz, gdy cos zrobiono, ale nie tak.
    pub fn slip(&self, a: &App) -> Option<&'static str> {
        self.trouble(a).map(|t| t.0)
    }
}

/// Armatura danego rodzaju w ciagu rur i czy dziala we wlasciwa strone.
fn gears<'a>(plan: &'a Plan, check: &'a Check, k: Kind, r: Role) -> impl Iterator<Item = bool> + 'a {
    check.chains.iter().filter(move |c| c.role == r).flat_map(|c| &c.gear).filter_map(move |&(id, fwd)| plan.item(id).filter(|i| i.kind == k).map(|i| k != Kind::Pump || fwd != i.flip))
}
