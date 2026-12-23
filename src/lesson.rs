//! Samouczek: lekcje krok po kroku. Tu jest tresc i warunki zaliczenia, a rysuje to `app`.

use crate::app::App;
use crate::paint::V2;
use crate::plan::{Check, End, Fuel, Item, Kind, Plan, Role};
use Goal::*;

/// Przylacze w projekcie: rodzaj elementu i numer przylacza.
pub type Spot = (Kind, usize);

pub enum Goal {
    /// Postaw element.
    Place(Kind),
    /// Narysuj sciane naczynia: 0 dno, 1 lewa, 2 prawa.
    Wall(usize),
    /// Poprowadz rure i ewentualne zalamania po drodze.
    Join(Role, Spot, Spot, &'static [V2]),
    /// Wstaw armature w rure.
    Gear(Kind, Role),
    Start,
    /// Cos do zrobienia w czasie pracy: podswietlony przycisk i warunek.
    Do(&'static str, fn(&App) -> bool),
    /// Do przeczytania: idzie dalej po kliknieciu.
    Read,
}

pub struct Step {
    pub title: &'static str,
    pub text: &'static str,
    pub goal: Goal,
}

pub struct Course {
    pub name: &'static str,
    pub about: &'static str,
    pub fuel: Fuel,
    /// Co jest na kartce na poczatku.
    given: Given,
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
    Step { title, text, goal }
}

fn plant(a: &App, f: impl Fn(&crate::plant::Plant) -> bool) -> bool {
    a.run.as_ref().is_some_and(|r| f(&r.plant))
}
fn stage(a: &App, n: usize) -> bool {
    a.run.as_ref().and_then(|r| r.steps).is_some_and(|s| s[n])
}

/// Kolejnosc na liscie. Numery lekcji sa zapisane u graczy, wiec nowe dochodza na koncu tablicy.
pub const ORDER: [usize; 8] = [6, 7, 0, 1, 2, 3, 4, 5];

pub const COURSES: [Course; 8] = [
    Course {
        name: "Zbuduj pierwszy reaktor",
        about: "Od pustej kartki do działającego reaktora w basenie.",
        fuel: Fuel::Pool,
        given: Given::Nothing,
        steps: &[
            s("Postaw basen", "Zaczynamy od najbezpieczniejszego reaktora: rdzenia pod wodą. Wybierz Basen z listy po lewej i kliknij w zaznaczonym miejscu.", Place(Kind::Pool)),
            s("Wstaw rdzeń", "W rdzeniu pękają atomy uranu i powstaje ciepło. Postaw go na dnie basenu. Kilka metrów wody nad nim zatrzyma promieniowanie.", Place(Kind::Core)),
            s("Postaw wymiennik ciepła", "Woda z basenu dotyka paliwa, więc nie wolno jej wypuścić na zewnątrz. W wymienniku odda ciepło drugiej wodzie, ale się z nią nie zmiesza.", Place(Kind::Exchanger)),
            s("Postaw chłodnię", "Tu ciepło ucieka do powietrza.", Place(Kind::Tower)),
            s("Poprowadź rurę z basenu", "Wybierz Rurę, kliknij górne przyłącze basenu, a potem górne przyłącze wymiennika. Ciepła woda zbiera się u góry, dlatego stąd ją bierzemy.", Join(Role::PoolOut, (Kind::Pool, 0), (Kind::Exchanger, 0), &[])),
            s("Wstaw pompę w rurę", "Sama rura nie wystarczy, coś musi pchać wodę. Wybierz Pompę i kliknij rurę. Strzałka na pompie pokazuje, dokąd płynie woda.", Gear(Kind::Pump, Role::PoolOut)),
            s("Poprowadź rurę powrotną", "Ochłodzona woda wraca na dno basenu, prosto pod rdzeń.", Join(Role::PoolIn, (Kind::Exchanger, 1), (Kind::Pool, 1), &[])),
            s("Połącz wymiennik z chłodnią", "To już drugi obieg, z czystą wodą. Zacznij od górnego przyłącza po prawej stronie wymiennika.", Join(Role::Hot, (Kind::Exchanger, 2), (Kind::Tower, 0), &[])),
            s("Zamknij drugi obieg", "Zimna woda wraca z dołu chłodni do wymiennika.", Join(Role::Cold, (Kind::Tower, 1), (Kind::Exchanger, 3), &[[740.0, 420.0]])),
            s("Wstaw drugą pompę", "Każdy obieg potrzebuje własnej pompy. Gdyby tłoczyła w złą stronę, klawisz F ją odwróci.", Gear(Kind::Pump, Role::Cold)),
            s("Uruchom reaktor", "Po prawej jest sprawdzenie projektu. Zielone kropki znaczą, że wszystko się zgadza. Naciśnij Uruchom.", Start),
            s("Zatrzymaj chłodzenie", "Działa! Zobaczmy, po co były te wszystkie rury. Wyłącz pompę chłodzącą.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))),
            s("Poczekaj, aż woda się nagrzeje", "Przyspiesz czas do 60× i patrz na temperaturę basenu. Wody jest dużo, więc grzeje się powoli i masz godziny na reakcję.", Do("60×", |a| plant(a, |p| p.vessel.s.t > 40.0))),
            s("Włącz chłodzenie", "Ponad 40 °C. Włącz pompę z powrotem, a basen znów zacznie stygnąć.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set > 0.0))),
        ],
        end: "To cała zasada: rdzeń grzeje wodę, a obiegi zabierają ciepło. Każda elektrownia atomowa robi to samo, tylko goręcej.",
    },
    Course {
        name: "Naucz się sterować",
        about: "Pręty, SCRAM i ciepło, którego nie da się wyłączyć.",
        fuel: Fuel::Pool,
        given: Given::All,
        steps: &[
            s("Uruchom reaktor", "Ten sam reaktor w basenie, już gotowy. Naciśnij Uruchom.", Start),
            s("Sprawdź, skąd są liczby", "Kliknij Poziom wody po prawej. Na dole pojawi się wzór z podstawionymi wartościami. Działa to dla każdego wskaźnika.", Do("Poziom wody", |a| a.topic == 3)),
            s("Wyłącz reaktor", "SCRAM wrzuca wszystkie pręty do rdzenia. Pochłaniają neutrony i reakcja gaśnie. Naciśnij SCRAM.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))),
            s("Spójrz na moc", "Reakcja ustała, a moc nie spadła do zera. Resztki rozbitych atomów dalej się rozpadają i grzeją. Dlatego wyłączony reaktor też trzeba chłodzić.", Read),
            s("Skasuj SCRAM", "Pręty są na dole, więc można zaczynać od nowa. Ten sam przycisk zdejmuje blokadę.", Do("Skasuj SCRAM", |a| plant(a, |p| p.scram.is_none()))),
            s("Wyłącz automat", "Dotąd prętami ruszał automat. Teraz twoja kolej.", Do("Automat", |a| plant(a, |p| !p.auto))),
            s("Wysuń pręty", "Przesuń suwak prętów na mniej więcej 36% i poczekaj. Pręty jadą powoli, a moc rośnie z opóźnieniem.", Do("Pręty wsunięte", |a| plant(a, |p| p.scram.is_none() && !p.auto && p.power() > 0.85 * p.spec.rated))),
            s("Zauważ, że moc staje sama", "Moc nie rośnie bez końca. Gorące paliwo łapie więcej neutronów i samo hamuje reakcję. To najważniejszy bezpiecznik tego reaktora.", Read),
            s("Wyrwij pręt", "Sprawdźmy ten hamulec w najgorszym wypadku. Naciśnij Wyrwany pręt.", Do("Wyrwany pręt", |a| plant(a, |p| p.peak > 20.0 * p.spec.rated))),
        ],
        end: "Moc skoczyła ponad sto razy i zgasła w ułamku sekundy, zanim pręty zdążyły wpaść. Nie każdy reaktor ma taki hamulec: porównaj reaktor testowy z pokrywą.",
    },
    Course {
        name: "Zbuduj elektrownię",
        about: "Dokładasz reaktor do turbiny i podłączasz zabezpieczenia.",
        fuel: Fuel::Bwr,
        given: Given::Machines,
        steps: &[
            s("Postaw zbiornik ciśnieniowy", "Turbina, skraplacz i chłodnia już stoją. Brakuje reaktora. Zbiornik musi stać w obudowie bezpieczeństwa, która zatrzyma wyciek.", Place(Kind::Vessel)),
            s("Wstaw rdzeń", "Rdzeń musi być głęboko pod wodą. W tym reaktorze woda ma wrzeć: para zbierze się nad nią.", Place(Kind::Core)),
            s("Poprowadź parę do turbiny", "Wybierz Rurę i połącz wierzch zbiornika z wlotem turbiny. Para pod ciśnieniem 70 barów zakręci wałem i generatorem.", Join(Role::Main, (Kind::Vessel, 0), (Kind::Turbine, 0), &[[210.0, 70.0]])),
            s("Wstaw zawór na rurze parowej", "Gdy rura pęknie za zaworem, zamkniesz go i para przestanie uciekać.", Gear(Kind::Valve, Role::Main)),
            s("Zawróć wodę do reaktora", "W skraplaczu para znów staje się wodą. Połącz jego dno ze zbiornikiem, żeby krążyła w kółko.", Join(Role::Feed, (Kind::Condenser, 1), (Kind::Vessel, 2), &[])),
            s("Wstaw pompę zasilającą", "W skraplaczu jest prawie próżnia, a w reaktorze 70 barów. Bez pompy woda nie wróci.", Gear(Kind::Pump, Role::Feed)),
            s("Dodaj drogę ucieczki pary", "Elektrownia by już ruszyła, ale bez zabezpieczeń. Połącz bok zbiornika z wodą na dnie obudowy.", Join(Role::Relief, (Kind::Vessel, 1), (Kind::Containment, 0), &[])),
            s("Wstaw zawór bezpieczeństwa", "Otworzy się sam, gdy ciśnienie będzie za duże. Bez niego mógłby pęknąć zbiornik.", Gear(Kind::Relief, Role::Relief)),
            s("Dodaj obejście turbiny", "Gdy turbina nagle stanie, para musi mieć dokąd pójść. Połącz bok zbiornika ze skraplaczem.", Join(Role::Bypass, (Kind::Vessel, 1), (Kind::Condenser, 4), &[[340.0, 200.0], [500.0, 200.0]])),
            s("Wstaw zawór na obejściu", "Sam z siebie nic się nie przełącza: parę puszcza bokiem ten zawór. W czasie pracy pilnuje go automat, ale możesz go przejąć.", Gear(Kind::Valve, Role::Bypass)),
            s("Postaw wtrysk awaryjny", "To zapas wody i osobna pompa na wypadek, gdy w reaktorze zacznie jej brakować.", Place(Kind::Injection)),
            s("Podłącz wtrysk", "Połącz go z lewym bokiem zbiornika.", Join(Role::Injection, (Kind::Injection, 0), (Kind::Vessel, 3), &[])),
            s("Uruchom elektrownię", "Wszystkie zabezpieczenia są na miejscu. Naciśnij Uruchom.", Start),
            s("Obejrzyj swoje dzieło", "Klawisz V przełącza na widok realistyczny. Liczba po prawej u góry to prąd, który płynie do sieci.", Read),
        ],
        end: "Zauważ, że prądu jest około trzech razy mniej niż ciepła z rdzenia. Reszta ucieka chłodnią i żadna elektrownia cieplna tego nie uniknie.",
    },
    Course {
        name: "Rozruch od zera",
        about: "Od zimnego reaktora do prądu w sieci.",
        fuel: Fuel::Bwr,
        given: Given::All,
        steps: &[
            s("Uruchom elektrownię", "Uruchom zaczyna od razu od pełnej mocy. Za chwilę cofniemy się do początku.", Start),
            s("Zacznij od zimnego reaktora", "Naciśnij Rozruch na dole po lewej. Pręty będą wsunięte, a woda zimna.", Do("Rozruch", |a| a.run.as_ref().is_some_and(|r| r.steps.is_some()))),
            s("Poczekaj na reakcję łańcuchową", "Automat wyciąga pręty po kawałku. Przyspiesz czas do 600×. Postęp widać na pasku pod rysunkiem.", Do("600×", |a| stage(a, 0))),
            s("Rozgrzej reaktor", "Potrwa to kilka godzin, bo gruba stal musi grzać się równo. Najwyżej 55 °C na godzinę.", Do("600×", |a| stage(a, 1))),
            s("Włącz turbinę", "Ciśnienie jest gotowe. Wpuść parę na łopatki.", Do("Turbina", |a| plant(a, |p| p.turbine_on))),
            s("Poczekaj na pełne obroty", "Wał rozpędza się dziesięć minut. Generator musi kręcić się dokładnie w rytmie sieci.", Do("600×", |a| stage(a, 2))),
            s("Połącz się z siecią", "Obroty się zgadzają. Włącz Sieć. Zrobione za wcześnie, odcięłoby turbinę.", Do("Sieć", |a| plant(a, |p| p.grid))),
            s("Dojdź do pełnej mocy", "Automat podniesie moc do zadanej. Możesz też obejrzeć mapę rdzenia w lewym górnym rogu.", Do("600×", |a| stage(a, 4))),
        ],
        end: "Elektrownia pracuje pełną mocą. Prawdziwy rozruch wygląda podobnie i zajmuje od jednego do kilku dni.",
    },
    Course {
        name: "Uratuj rdzeń",
        about: "Reaktor traci wodę, a ty masz kilka minut.",
        fuel: Fuel::Bwr,
        given: Given::All,
        steps: &[
            s("Uruchom elektrownię", "Zepsujemy ją celowo, żeby zobaczyć, co naprawdę grozi reaktorowi. Naciśnij Uruchom.", Start),
            s("Wyłącz wtrysk awaryjny", "Inaczej uratowałby reaktor za ciebie.", Do("Wtrysk awaryjny", |a| plant(a, |p| !p.injection_ok))),
            s("Zatrzymaj pompę zasilającą", "Para dalej odpływa do turbiny, a woda przestaje wracać. Patrz na poziom wody po prawej.", Do("Pompa zasilająca", |a| plant(a, |p| !p.feed_on))),
            s("Obserwuj poziom wody", "Przy niskim poziomie reaktor sam zrobi SCRAM. Reakcja ustanie, ale paliwo dalej będzie gotować wodę.", Do("10×", |a| plant(a, |p| p.scram.is_some() && p.level() < 0.665 * p.spec.level))),
            s("Dolej wody!", "Czas stoi, bo zostało kilka minut do odsłonięcia rdzenia. Włącz pompę zasilającą.", Do("Pompa zasilająca", |a| plant(a, |p| p.feed_on))),
            s("Włącz też wtrysk", "Zabezpieczenia mają być zawsze gotowe.", Do("Wtrysk awaryjny", |a| plant(a, |p| p.injection_ok))),
            s("Poczekaj, aż woda wróci", "Puść czas i zobacz, jak zimna woda znów przykrywa rdzeń z zapasem.", Do("10×", |a| plant(a, |p| p.level() > 0.8 * p.spec.level))),
        ],
        end: "Rdzeń jest cały. W Three Mile Island i w Fukushimie zabrakło właśnie wody po wyłączeniu reaktora. Oba wypadki możesz powtórzyć: pierwszy w PWR, drugi w BWR.",
    },
    Course {
        name: "Bor, hamulec w wodzie",
        about: "Po co w wodzie reaktora PWR jest bor.",
        fuel: Fuel::Pwr,
        given: Given::All,
        steps: &[
            s("Uruchom elektrownię", "W PWR moc hamują dwie rzeczy: pręty i bor rozpuszczony w wodzie. Naciśnij Uruchom.", Start),
            s("Sprawdź, ile jest boru", "Kliknij Bor w wodzie po prawej. Bor łapie neutrony, tak jak pręty, tylko że jest wszędzie naraz. Jednostka ppm to gram boru na tonę wody.", Do("Bor w wodzie", |a| a.topic == 8)),
            s("Przejmij bor", "Dotąd stężenia pilnował automat. Wyłącz Automat boru.", Do("Automat boru", |a| plant(a, |p| !p.boron_auto))),
            s("Dodaj boru", "Przesuń suwak Zadany bor na mniej więcej 850 ppm. Pompy zaczną wtłaczać roztwór kwasu borowego.", Do("Zadany bor", |a| plant(a, |p| p.boron_set > 835.0 || p.boron > 835.0))),
            s("Poczekaj, aż się rozpuści", "Więcej boru to mniej neutronów, więc automat musi wysunąć pręty, żeby utrzymać moc. Patrz na mapę rdzenia.", Do("60×", |a| plant(a, |p| p.boron > 830.0))),
            s("Zauważ zamianę", "Bor i pręty robią to samo, więc jedno zastępuje drugie. Pręty działają w sekundy, ale zniekształcają rozkład mocy. Bor działa powoli i równo, dlatego wyrównuje się nim zmiany z godzin i miesięcy.", Read),
            s("Oddaj bor automatowi", "Włącz Automat boru. Doda albo rozcieńczy bor, gdy pręty odjadą za daleko od swojego miejsca.", Do("Automat boru", |a| plant(a, |p| p.boron_auto))),
        ],
        end: "Świeże paliwo ma zapas reaktywności, więc na początku boru jest dużo. Z miesiąca na miesiąc rozcieńcza się go czystą wodą, a gdy dojdzie prawie do zera, pora wymienić paliwo.",
    },
    Course {
        name: "Zacznij od czajnika",
        about: "Magiczne źródło ciepła, trochę wody i pytanie, skąd się bierze para.",
        fuel: Fuel::Magic,
        given: Given::Kettle,
        steps: &[
            s("Narysuj dno czajnika", "Każda elektrownia cieplna to wielki czajnik. Zbudujmy mały, ze ścian. Wybierz Ścianę z listy po lewej i przeciągnij wzdłuż zaznaczonego miejsca.", Wall(0)),
            s("Dorysuj lewy bok", "Woda rozlałaby się po samym dnie. Pociągnij ścianę z góry do dna.", Wall(1)),
            s("Dorysuj prawy bok", "Gdy ostatnia ściana zetknie się z dnem, naczynie będzie szczelne i utrzyma wodę. Góra zostaje otwarta.", Wall(2)),
            s("Wstaw źródło ciepła", "To źródło jest magiczne: grzeje, a my na razie nie pytamy dlaczego. Postaw je na dnie, pod wodą.", Place(Kind::Core)),
            s("Uruchom", "W środku jest półtora litra wody o temperaturze 20 °C. Naciśnij Uruchom.", Start),
            s("Nastaw 90 °C", "Najpierw sterujemy temperaturą źródła. Przesuń suwak na mniej więcej 90 °C.", Do("Temperatura źródła", |a| plant(a, |p| !p.by_power && (80.0..=97.0).contains(&p.heat_set)))),
            s("Poczekaj, aż woda się nagrzeje", "Ciepło płynie tylko od gorącego do zimnego. Im mniejsza różnica temperatur, tym słabiej grzeje źródło. Patrz na jego moc po prawej.", Do("10×", |a| plant(a, |p| p.by_power || p.vessel.s.t > p.heat_set - 4.0))),
            s("Zauważ, że moc spadła", "Woda dogoniła źródło i przestała brać ciepło. Może tak stać cały dzień i nigdy się nie zagotuje.", Read),
            s("Nastaw 120 °C", "Do wrzenia źródło musi być gorętsze niż 100 °C. Przesuń suwak na mniej więcej 120 °C.", Do("Temperatura źródła", |a| plant(a, |p| p.by_power || (106.0..=140.0).contains(&p.heat_set)))),
            s("Zagotuj wodę", "Jeszcze chwila. Zwróć uwagę, na ilu stopniach woda się zatrzyma.", Do("10×", |a| plant(a, |p| p.vapour > 2.0e-4))),
            s("Sprawdź temperaturę wody", "Źródło ma 120 °C, a woda stoi na 100 °C. Całe ciepło idzie teraz na zamianę wody w parę. Żeby odparować litr wody, trzeba ponad pięć razy więcej ciepła, niż żeby ogrzać go od 0 do 100 °C.", Read),
            s("Nastawiaj moc zamiast temperatury", "Prawdziwe źródła nie mają nastawionej temperatury. Grzałka, węgiel i uran dają pewną moc, a temperatura wychodzi sama. Naciśnij Moc.", Do("Moc", |a| plant(a, |p| p.by_power))),
            s("Nastaw 2 kW", "Tyle ma zwykły czajnik elektryczny. Przesuń suwak.", Do("Moc źródła", |a| plant(a, |p| (0.85..=1.15).contains(&p.target)))),
            s("Nic nie rób", "Źródło jest teraz tylko trochę cieplejsze od wody, bo wrząca woda świetnie odbiera ciepło. Przyspiesz czas i patrz, jak jej ubywa.", Do("60×", |a| plant(a, |p| p.bare() > 0.5))),
            s("Zobacz, co robi suche źródło", "Moc jest ta sama, ale nie ma już wody, która zabierała ciepło. Temperatura źródła rośnie, aż zacznie świecić.", Do("10×", |a| plant(a, |p| p.fuel > 600.0))),
            s("Dolej wody", "Dokładnie tak topi się reaktor, w którym zabraknie wody. Tu wystarczy dolać.", Do("Dolej wody", |a| plant(a, |p| p.level() > 0.9 * p.spec.level))),
        ],
        end: "Zapamiętaj trzy rzeczy. Źródło daje moc, a temperatura zależy od tego, jak dobrze ktoś odbiera ciepło. Wrząca woda odbiera je świetnie. Bez wody robi się bardzo gorąco.",
    },
    Course {
        name: "Z czajnika elektrownia",
        about: "To samo źródło w szczelnym zbiorniku. Para kręci turbiną, a chłodnia zabiera resztę.",
        fuel: Fuel::Magic,
        given: Given::Turbine,
        steps: &[
            s("Postaw szczelny zbiornik", "Z czajnika para ucieka w powietrze. W zamkniętym zbiorniku zbiera się nad wodą i jej ciśnienie rośnie. Przy 70 barach woda wrze dopiero w 286 °C.", Place(Kind::Vessel)),
            s("Wstaw źródło ciepła", "To samo magiczne źródło, tylko dwa miliony razy mocniejsze. Postaw je głęboko pod wodą.", Place(Kind::Core)),
            s("Wypuść parę na turbinę", "Para pod ciśnieniem chce się rozprężyć. Niech po drodze popchnie łopatki. Połącz wierzch zbiornika z wlotem turbiny.", Join(Role::Main, (Kind::Vessel, 0), (Kind::Turbine, 0), &[[80.0, 70.0]])),
            s("Postaw skraplacz", "Za turbiną para jest już słaba, ale to nadal nasza woda. Szkoda ją wypuścić. W skraplaczu dotknie zimnych rurek i znów będzie wodą.", Place(Kind::Condenser)),
            s("Połącz turbinę ze skraplaczem", "Znikająca para zostawia po sobie próżnię, która ciągnie następną parę przez turbinę.", Join(Role::Exhaust, (Kind::Turbine, 1), (Kind::Condenser, 0), &[])),
            s("Zawróć wodę do zbiornika", "Czajnik wysechł, bo woda uciekała. Tutaj wraca. Połącz dno skraplacza ze zbiornikiem.", Join(Role::Feed, (Kind::Condenser, 1), (Kind::Vessel, 2), &[])),
            s("Wstaw pompę zasilającą", "W zbiorniku jest wysokie ciśnienie, więc wodę trzeba tam wepchnąć.", Gear(Kind::Pump, Role::Feed)),
            s("Postaw chłodnię", "Rurki w skraplaczu muszą być stale zimne. Ciepło, które od nich odbierzemy, wypuści do powietrza chłodnia.", Place(Kind::Tower)),
            s("Odprowadź ciepłą wodę", "To osobny obieg: jego woda nie miesza się z wodą ze zbiornika. Połącz górne przyłącze skraplacza z chłodnią.", Join(Role::Hot, (Kind::Condenser, 2), (Kind::Tower, 0), &[])),
            s("Zamknij obieg chłodzenia", "Ochłodzona woda wraca z dołu chłodni do skraplacza.", Join(Role::Cold, (Kind::Tower, 1), (Kind::Condenser, 3), &[[710.0, 410.0]])),
            s("Wstaw pompę chłodzącą", "Bez niej woda w rurkach stałaby w miejscu.", Gear(Kind::Pump, Role::Cold)),
            s("Uruchom elektrownię", "Woda krąży w kółko, a ciepło idzie w jedną stronę: ze źródła do powietrza. Naciśnij Uruchom.", Start),
            s("Policz, dokąd idzie ciepło", "Po prawej widać moc źródła, prąd i ciepło do chłodni. Z trzech części ciepła jedna staje się prądem, a dwie trzeba wyrzucić.", Read),
            s("Wyłącz pompę chłodzącą", "Skoro to ciepło i tak przepada, może da się bez chłodzenia? Sprawdź.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))),
            s("Patrz, co się stanie", "Skraplacz się nagrzewa i próżnia znika. Para nie ma się gdzie skroplić, turbina staje, a źródło dalej grzeje.", Do("10×", |a| plant(a, |p| p.scram.is_some()))),
            s("Zobacz, kto wyłączył źródło", "Ciśnienie rosło, więc automat wyłączył źródło. Magiczne gaśnie od razu. Prawdziwy uran po wyłączeniu grzeje jeszcze przez wiele dni i dlatego potrzebuje tylu zabezpieczeń.", Read),
            s("Włącz chłodzenie", "Elektrownia bez chłodzenia nie pracuje, choćby miała najlepsze źródło ciepła.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set > 0.0))),
        ],
        end: "Zamień magiczne źródło na rdzeń z uranem i masz reaktor wodny wrzący, czyli BWR. Reszta zostaje taka sama. W następnych lekcjach poznasz to prawdziwe źródło.",
    },
];

pub struct Lesson {
    pub n: usize,
    pub at: usize,
    /// Wzor, z ktorego biora sie zaznaczone miejsca.
    pub model: Plan,
    /// Karta na ekranie: klikniecie w nia nie trafia w rysunek.
    pub card: [f32; 4],
}

impl Lesson {
    pub fn new(n: usize) -> Self {
        let model = if matches!(COURSES[n].given, Given::Kettle) { Plan::kettle() } else { Plan::preset(COURSES[n].fuel) };
        Lesson { n, at: 0, model, card: [0.0; 4] }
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

impl Goal {
    /// Czy to budowanie: takie kroki sprawdzamy stale, bo element mozna usunac.
    pub fn build(&self) -> bool {
        matches!(self, Place(_) | Wall(_) | Join(..) | Gear(..))
    }
    pub fn met(&self, a: &App) -> bool {
        match self {
            Start => a.run.is_some(),
            Do(_, done) => done(a),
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
    /// Podpowiedz, gdy cos zrobiono, ale nie tak.
    pub fn slip(&self, a: &App) -> Option<&'static str> {
        match self {
            Place(k) if a.plan.first(*k).is_some() => Some("Element stoi w złym miejscu. Przeciągnij go w zaznaczone."),
            Gear(k, r) if gears(&a.plan, &a.check, *k, *r).next().is_some() => Some("Pompa tłoczy w złą stronę. Kliknij ją i naciśnij F."),
            Do(b, _) if b.ends_with('×') && a.run.as_ref().is_some_and(|r| r.paused) => Some("Czas stoi. Puść go spacją albo wybierz tempo u góry."),
            Do("Pręty wsunięte", _) if plant(a, |p| p.scram.is_some()) => Some("Za szybko, zadziałał SCRAM. Gdy pręty opadną, skasuj go i ustaw suwak ostrożniej."),
            _ => None,
        }
    }
}

/// Armatura danego rodzaju w ciagu rur i czy dziala we wlasciwa strone.
fn gears<'a>(plan: &'a Plan, check: &'a Check, k: Kind, r: Role) -> impl Iterator<Item = bool> + 'a {
    check.chains.iter().filter(move |c| c.role == r).flat_map(|c| &c.gear).filter_map(move |&(id, fwd)| plan.item(id).filter(|i| i.kind == k).map(|i| k != Kind::Pump || fwd != i.flip))
}
