//! Samouczek: lekcje krok po kroku. Tu jest tresc i warunki zaliczenia, a rysuje to `app`.

use crate::app::App;
use crate::paint::V2;
use crate::plan::{Check, End, Fuel, Kind, Plan, Role};
use Goal::*;

/// Przylacze w projekcie: rodzaj elementu i numer przylacza.
pub type Spot = (Kind, usize);

pub enum Goal {
    /// Postaw element.
    Place(Kind),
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

pub const COURSES: [Course; 6] = [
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
        Lesson { n, at: 0, model: Plan::preset(COURSES[n].fuel), card: [0.0; 4] }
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
    /// Biezacy krok albo nic, gdy lekcja jest skonczona.
    pub fn step(&self) -> Option<&'static Step> {
        COURSES[self.n].steps.get(self.at)
    }
    /// Rysunek na poczatek lekcji.
    pub fn sheet(&self) -> Plan {
        let mut p = self.model.clone();
        match self.course().given {
            Given::All => return p,
            Given::Nothing => (p.items, p.pipes) = (vec![], vec![]),
            Given::Machines => {
                let keep = [Role::Exhaust, Role::Hot, Role::Cold];
                for c in p.check().chains.iter().filter(|c| !keep.contains(&c.role)) {
                    p.pipes.retain(|q| c.pipes.iter().all(|x| x.0 != q.id));
                    p.items.retain(|i| c.gear.iter().all(|x| x.0 != i.id));
                }
                p.items.retain(|i| !matches!(i.kind, Kind::Vessel | Kind::Core | Kind::Injection));
            }
        }
        p.name = if self.course().fuel == Fuel::Pool { "Mój pierwszy reaktor" } else { "Moja elektrownia" }.into();
        p
    }
}

pub fn find(plan: &Plan, s: Spot) -> Option<End> {
    plan.first(s.0).map(|i| (i.id, s.1))
}

impl Goal {
    /// Czy to budowanie: takie kroki sprawdzamy stale, bo element mozna usunac.
    pub fn build(&self) -> bool {
        matches!(self, Place(_) | Join(..) | Gear(..))
    }
    pub fn met(&self, a: &App) -> bool {
        match self {
            Start => a.run.is_some(),
            Do(_, done) => done(a),
            Read => false,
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
