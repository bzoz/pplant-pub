//! Lekcje w hali paliwa: wymiana paliwa w BWR, a potem basen, wypadek krytyczny i pojemniki.
//! Gracz moze przestawiac kasety, jak chce, wiec kazdy krok patrzy na stan hali i na nowo wybiera nastepne miejsce.

use super::*;
use crate::hall::{Cask, Hall, Load, Rod, Spot, CELLS, COOL, HOLD, LIMIT, SAFE};
use crate::plant::MARGIN;

const OPEN: &str = "Otwórz reaktor";
const SHUT: &str = "Zamknij reaktor";
const MORE: &str = "Zamów świeże kasety";
const TAKE: &str = "Zabierz pojemnik";
const BORON: &str = "Wlej bor do basenu";
const AGAIN: &str = "Od nowa";

pub(super) fn hall(a: &App, f: impl Fn(&Hall, &Plant) -> bool) -> bool {
    a.run.as_ref().is_some_and(|r| r.hall.as_ref().is_some_and(|h| f(h, &r.plant)))
}
fn held(h: &Hall) -> Option<&Rod> {
    match &h.load { Some(Load::Fuel(r)) => Some(r), _ => None }
}
pub(super) fn part(h: &Hall) -> Option<usize> {
    match h.load { Some(Load::Part(n)) => Some(n), _ => None }
}
fn good(r: &Rod) -> bool {
    r.fresh() && !r.broken
}
fn fresh(h: &Hall, n: usize) -> bool {
    h.racks[n].is_some_and(|r| r.fresh())
}
/// Najdluzszy rzad swiezych kaset obok siebie w gestym stojaku: ile ich jest i ktora stoi na koncu.
fn row(h: &Hall) -> (usize, usize) {
    let (mut best, mut n) = ((0, SAFE), 0);
    for k in SAFE..h.room() {
        n = if fresh(h, k) { n + 1 } else { 0 };
        if n > best.0 { best = (n, k) }
    }
    best
}
/// Czesc numer `n` stoi juz z boku.
fn off(h: &Hall, n: usize) -> bool {
    h.gone > n && part(h) != Some(n)
}

fn free(h: &Hall) -> impl DoubleEndedIterator<Item = usize> + '_ {
    (0..h.room()).filter(|&n| h.racks[n].is_none())
}
/// Dokad odlozyc to, co wisi na haku, zeby nie przeszkadzalo: swieze do boru albo daleko od swiezych.
fn aside(h: &Hall) -> To {
    let full = To::Slip("W basenie nie ma już miejsca. Zacznij od nowa.", AGAIN);
    let place = match &h.load {
        Some(Load::Part(n)) => return To::Spot(Spot::Rest(*n)),
        Some(Load::Cask(_)) => return To::Spot(Spot::Pit),
        Some(Load::Fuel(r)) if r.fresh() => free(h).find(|&n| n < SAFE).or_else(|| {
            let near = |n: usize| (SAFE..h.room()).filter(|&k| h.racks[k].is_some()).map(|k| if fresh(h, k) { 1.0 } else { 0.7 } * 0.12f32.powi(k.abs_diff(n) as i32)).sum::<f32>();
            free(h).min_by(|&a, &b| near(a).total_cmp(&near(b)))
        }),
        Some(Load::Fuel(_)) => free(h).next_back(),
        None => return To::Wait,
    };
    place.map_or(full, |n| To::Spot(Spot::Rack(n)))
}
/// Skad wziac swieza kasete: z basenu, a gdy tam nie ma, z dostawy.
fn fetch(h: &Hall, f: impl Fn(usize) -> bool) -> To {
    let truck = || h.truck.and_then(|t| t.iter().position(|q| *q)).map(Spot::Truck);
    let Some(s) = (0..h.room()).find(|&n| h.racks[n].as_ref().is_some_and(good) && f(n)).map(Spot::Rack).or_else(truck) else { return To::Press(MORE) };
    if matches!(s, Spot::Truck(_)) && h.stored() == h.room() { return To::Slip("W basenie nie ma już miejsca. Zacznij od nowa.", AGAIN) }
    To::Spot(s)
}
const EARLY: To = To::Slip("Świeże kasety stanęły za blisko siebie i ruszyła reakcja. Wlej bor.", BORON);

// --- wymiana paliwa ---

/// Swieza kaseta, obejrzana i odstawiona w basenie.
pub(super) fn stored(h: &Hall) -> bool {
    h.racks.iter().flatten().any(good) && !held(h).is_some_and(|r| r.fresh())
}
pub(super) fn unload(h: &Hall, _: &Plant) -> To {
    if h.live { return EARLY }
    if h.load.is_some() { return aside(h) }
    match h.truck.and_then(|t| t.iter().position(|q| *q)) { Some(n) => To::Spot(Spot::Truck(n)), None => To::Press(MORE) }
}
/// Nastepna czesc na bok, az rdzen bedzie odsloniety.
pub(super) fn strip(h: &Hall, p: &Plant) -> To {
    if h.live { return EARLY }
    if h.load.is_some() { return aside(h) }
    if !p.outage { return To::Press(OPEN) }
    if h.gone < h.parts.len() { To::Spot(Spot::Stack) } else { To::Wait }
}
fn oldest(h: &Hall, p: &Plant) -> usize {
    (0..h.core.len()).filter(|&n| h.core[n]).max_by(|&a, &b| p.oldest(a).total_cmp(&p.oldest(b))).unwrap_or(0)
}
fn pull(h: &Hall, p: &Plant) -> To {
    if h.live || h.load.is_some() || !h.open() { return strip(h, p) }
    To::Spot(Spot::Core(oldest(h, p)))
}
pub(super) fn refill(h: &Hall, p: &Plant) -> To {
    let gap = h.core.iter().position(|c| !c);
    match (gap, held(h)) {
        _ if h.live || !h.open() => strip(h, p),
        (Some(n), Some(r)) if good(r) && r.checked => To::Spot(Spot::Core(n)),
        (Some(_), None) if h.load.is_none() => fetch(h, |_| true),
        _ => pull(h, p),
    }
}
/// Skladanie: najpierw kasety, potem czesci w odwrotnej kolejnosci.
pub(super) fn build(h: &Hall, p: &Plant) -> To {
    if h.live { return EARLY }
    if part(h).is_some() { return To::Spot(Spot::Stack) }
    if h.gaps() > 0 { return refill(h, p) }
    if h.load.is_some() { return aside(h) }
    if h.gone > 0 && p.rho > MARGIN { return To::Slip("W rdzeniu jest za dużo świeżego paliwa i nie wolno go zamknąć. Zacznij od nowa.", AGAIN) }
    if h.gone > 0 { To::Spot(Spot::Rest(h.gone - 1)) } else if p.outage { To::Press(SHUT) } else { To::Wait }
}
/// Zaloga wymienia jeszcze trzy najstarsze kasety i wstawia separator z osuszaczem.
pub(super) fn crew(r: &mut Run) {
    let (p, Some(h)) = (&mut r.plant, &mut r.hall) else { return };
    if !h.open() || h.load.is_some() || h.gaps() > 0 { return }
    for _ in h.changed..4 {
        let n = oldest(h, p);
        let was = p.oldest(n);
        p.insert(n, was, 0.0);
        if p.rho > MARGIN { p.insert(n, 0.0, was); break }
        h.changed += 1;
        h.stow(was);
    }
    (h.gone, h.goal) = (2, None);
}
fn left(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Paliwa starczy na ok.", format!("{} {}", num(r.plant.left(), 0), tr("dni")))]
}

pub const REFUEL: Course = Course {
    name: "Wymiana paliwa",
    about: "Rozbierasz reaktor suwnicą, wyjmujesz zużytą kasetę i wstawiasz świeżą.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To BWR. Raz na rok albo dwa trzeba go wyłączyć i wymienić część paliwa. Tym razem zrobisz to samodzielnie.", Start),
        s("Otwórz wymianę paliwa", "Kamera podjedzie do reaktora. Pod dachem jeździ dźwig, czyli suwnica, a obok reaktora jest głęboki basen na paliwo.", Do(FUEL, |a| a.in_hall())),
        s("Otwórz reaktor", "Najpierw reaktor musi stanąć i ostygnąć. Naprawdę trwa to około doby, a tutaj chwilę.", Crane(|a| plant(a, |p| p.outage), |h, p| if p.outage { To::Wait } else { strip(h, p) })),
        s("Chwyć świeżą kasetę", "Kaseta to wiązka prętów z uranem. Zielone są świeże i przyjechały dziś. Pierwsze kliknięcie wysyła hak w to miejsce, drugie chwyta.", Crane(|a| hall(a, |h, _| held(h).is_some_and(good) || stored(h) || h.changed > 0), unload)),
        s("Odstaw ją w basenie", "Nowe paliwo najpierw się ogląda i mierzy. W tym stojaku są płyty z borem. Bor łapie neutrony, więc świeża kaseta jest tu bezpieczna.", Crane(|a| hall(a, |h, _| stored(h) || h.changed > 0), |h, p| if held(h).is_some() { aside(h) } else { unload(h, p) })),
        s("Zdejmij płytę osłonową", "To gruby beton. Gdy reaktor pracuje, chroni ludzi w hali przed promieniowaniem. Odstaw go na bok.", Crane(|a| hall(a, |h, _| off(h, 0)), strip)),
        s("Zdejmij pokrywę", "Pokrywę trzyma kilkadziesiąt śrub, więc hak chwilę poczeka, aż ktoś je odkręci.", Crane(|a| hall(a, |h, _| off(h, 1)), strip)),
        s("Zobacz, po co ta woda", "Szyb nad reaktorem właśnie zalewa się wodą. Dalej są części, które stały przy paliwie i same promieniują. Kilka metrów wody zatrzymuje promieniowanie, a wszystko przez nią widać.", Read),
        s("Zdejmij osuszacz i separator", "Separator oddziela parę od wody, a osuszacz zbiera ostatnie krople. Obie części cały czas zostają pod wodą.", Crane(|a| hall(a, |h, _| h.open()), strip)),
        s("Wyjmij najciemniejszą kasetę", "Tak wygląda rdzeń z bliska. Im ciemniejsza kaseta, tym mniej zostało w niej uranu, który łatwo pęka.", Crane(|a| hall(a, |h, _| h.gaps() > 0 || h.changed > 0), pull)),
        s("Odłóż ją do basenu", "Bez wody ta kaseta zabiłaby człowieka stojącego obok w niecałą minutę. Dlatego suwnica nie podniesie jej wyżej. W basenie będzie stygła przez kilka lat.", Crane(|a| hall(a, |h, _| h.changed > 0 || h.gaps() > 0 && !held(h).is_some_and(|r| !r.fresh())), pull)).hold(1),
        s("Wstaw świeżą kasetę", "Weź zieloną kasetę z basenu i wstaw ją w puste miejsce. Bez niej reaktora nie da się zamknąć.", Crane(|a| hall(a, |h, _| h.changed > 0 && h.gaps() == 0 && h.load.is_none()), refill)).hold(2),
        Step { crew: Some(crew), ..s("Zobacz, co zrobiła załoga", "W prawdziwym BWR jest kilkaset kaset, a wymienia się mniej więcej co trzecią. Trwa to kilka dni i nocy. Resztę zrobiła za ciebie załoga. Wstawiła też separator i osuszacz.", Read).show(left) },
        s("Załóż pokrywę", "Teraz wszystko w odwrotnej kolejności. Paliwo jest już przykryte, więc wodę z szybu można odpompować.", Crane(|a| hall(a, |h, _| h.gone <= 1 && h.load.is_none() && h.gaps() == 0), build)),
        s("Połóż płytę osłonową", "Beton wraca na miejsce i znów chroni halę.", Crane(|a| hall(a, |h, _| h.gone == 0 && h.load.is_none() && h.gaps() == 0), build)),
        s("Zamknij reaktor", "Gra sprawdzi jeszcze, czy same pręty utrzymają ten rdzeń wyłączony. Świeże paliwo daje więcej neutronów, więc nie jest to oczywiste.", Crane(|a| plant(a, |p| !p.outage), build)),
    ],
    end: "Reaktor ma paliwo na następne miesiące i czeka na rozruch. Zużyte kasety zostały w basenie. Co się z nimi robi dalej i dlaczego świeżych nie wolno stawiać obok siebie, pokazuje następna lekcja.",
};

// --- basen, wypadek krytyczny i pojemnik ---

/// Trzy sasiednie miejsca w gestym stojaku, wolne albo zajete przez swieze kasety: poczatek i ile ich juz tam stoi.
fn bay(h: &Hall) -> Option<(usize, usize)> {
    (SAFE..=h.room() - 3).filter(|&n| (n..n + 3).all(|k| h.racks[k].is_none() || fresh(h, k))).map(|n| (n, (n..n + 3).filter(|&k| fresh(h, k)).count())).max_by_key(|q| (q.1, h.room() - q.0))
}
/// Ustawia swieze kasety jedna obok drugiej.
fn crowd(h: &Hall, _: &Plant) -> To {
    let Some((from, count)) = bay(h) else { return To::Slip("W gęstym stojaku nie ma już trzech wolnych miejsc obok siebie. Zacznij od nowa.", AGAIN) };
    let cells = from..from + 3;
    if held(h).is_some_and(|r| r.fresh()) {
        let next = cells.clone().find(|&n| h.racks[n].is_none() && (count == 0 || n > from && fresh(h, n - 1) || n < from + 2 && fresh(h, n + 1)));
        return next.map_or_else(|| aside(h), |n| To::Spot(Spot::Rack(n)));
    }
    if h.load.is_some() { return aside(h) }
    // Dwie po bokach, a miedzy nimi dziura: trzecia weszlaby od razu w srodek.
    if count == 2 && row(h).0 < 2 { return To::Spot(Spot::Rack(from + 2)) }
    fetch(h, |n| !cells.contains(&n))
}
fn pair(h: &Hall, p: &Plant) -> To {
    if h.live { EARLY } else { crowd(h, p) }
}
/// Trzecia kaseta. Z borem w wodzie nic by sie nie stalo, wiec najpierw wylapuja go filtry.
fn third(h: &Hall, p: &Plant) -> To {
    if h.live { return To::Wait }
    if h.boron > 0.01 {
        // Filtry nie ruszaja boru, dopoki bez niego mnozenie byloby za duze.
        if h.load.is_some() || h.raw() >= HOLD { return spread(h, p) }
        return To::Slip("W wodzie jest bor i reakcja nie ruszy. Filtry za chwilę go wyłapią.", "");
    }
    if row(h).0 > 2 && h.load.is_none() { return To::Wait }
    let to = crowd(h, p);
    // Kaseta juz stoi na miejscu, wiec zostaje czekac na blysk.
    if matches!(to, To::Spot(s) if h.ready() && h.goal.is_some_and(|g| g.0 == Some(s)) && held(h).is_some() && row(h).0 > 1) { To::Wait } else { to }
}
fn rescue(h: &Hall, _: &Plant) -> To {
    match held(h) {
        Some(r) if r.fresh() => aside(h),
        None if h.live && h.load.is_none() && row(h).0 > 0 => To::Spot(Spot::Rack(row(h).1)),
        _ => To::Press(BORON),
    }
}
fn spread(h: &Hall, _: &Plant) -> To {
    if h.live { return EARLY }
    if h.load.is_some() { return aside(h) }
    if h.stored() > 10 { return To::Slip("W basenie jest za ciasno, żeby rozstawić kasety bezpiecznie. Zacznij od nowa.", AGAIN) }
    // Ta, bez ktorej mnozenie spadnie najbardziej: nie zawsze stoi w najdluzszym rzedzie.
    let without = |n: usize| { let mut q = h.clone(); q.racks[n] = None; q.raw() };
    let worst = (SAFE..h.room()).filter(|&n| fresh(h, n)).map(|n| (n, without(n))).min_by(|a, b| a.1.total_cmp(&b.1));
    worst.map_or(To::Wait, |w| To::Spot(Spot::Rack(w.0)))
}
/// Najstarsze kasety do pojemnika, a z nim na plac.
fn pack(h: &Hall, _: &Plant) -> To {
    if h.live { return EARLY }
    let heat = |c: &Cask, r: &Rod| c.heat(h.span()) + r.heat(h.span()) / CELLS as f64;
    match (&h.load, &h.pit) {
        (Some(Load::Cask(_)), _) => To::Spot((0..h.lots()).find(|&n| h.pads[n].is_none()).map_or(Spot::Pit, Spot::Pad)),
        (Some(Load::Fuel(r)), Some(c)) if !r.fresh() && heat(c, r) < COOL => match c.rods.iter().position(|r| r.is_none()) { Some(n) => To::Spot(Spot::Cell(n)), None => aside(h) },
        (Some(_), _) => aside(h),
        (None, Some(c)) if c.heat(h.span()) > COOL => To::Spot(Spot::Cell((0..CELLS).filter(|&n| c.rods[n].is_some()).min_by(|&a, &b| c.rods[a].unwrap().age.total_cmp(&c.rods[b].unwrap().age)).unwrap())),
        (None, Some(c)) if c.count() > 0 => if h.goal.is_some_and(|g| g.0 == Some(Spot::Pit)) && h.then { To::Wait } else { To::Press(TAKE) },
        _ => aged(h).map_or(To::Slip("W basenie nie ma już starych kaset. Zacznij od nowa.", AGAIN), |n| To::Spot(Spot::Rack(n))),
    }
}
fn aged(h: &Hall) -> Option<usize> {
    let age = |n: usize| h.racks[n].filter(|r| !r.fresh()).map(|r| r.age);
    (0..h.room()).filter(|&n| age(n).is_some()).max_by(|&a, &b| age(a).unwrap().total_cmp(&age(b).unwrap()))
}
/// Zaloga doklada do pojemnika najstarsze kasety, ktore juz ostygly.
fn load(r: &mut Run) {
    let Some(h) = &mut r.hall else { return };
    if h.load.is_some() { return }
    for _ in 0..CELLS {
        let Some(n) = aged(h).filter(|&n| h.racks[n].unwrap().age > 4.0 * 365.0) else { return };
        let Some(cell) = h.pit.as_mut().and_then(|c| c.rods.iter_mut().find(|r| r.is_none())) else { return };
        *cell = h.racks[n].take();
    }
}
fn gone(h: &Hall) -> bool {
    h.casks() > 0 || matches!(h.load, Some(Load::Cask(_)))
}
fn ratio(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Mnożenie w basenie", r.hall.as_ref().map_or(String::new(), |h| num(h.pool.k, 2)))]
}
fn alarm(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = ratio(r);
    v.push(("Dawka w hali", r.hall.as_ref().map_or(String::new(), |h| sievert(h.dose))));
    v
}
fn warm(r: &Run) -> Vec<(&'static str, String)> {
    let c = r.hall.as_ref().and_then(|h| match h.load { Some(Load::Cask(c)) => Some((c, h.span())), _ => h.pit.map(|c| (c, h.span())) });
    c.map_or(vec![], |(c, span)| vec![("Ciepło w pojemniku", format!("{} / {} kW/t", num(c.heat(span), 1), num(COOL, 0)))])
}

pub const CRITICAL: Course = Course {
    name: "Basen i błysk",
    about: "Trzy świeże kasety obok siebie i wypadek, który trzeba zgasić. Potem stare paliwo jedzie na plac.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Reaktor będzie pracował, a ty zajmiesz się paliwem w basenie.", Start),
        s("Otwórz wymianę paliwa", "W basenie stoi zużyte paliwo z poprzednich lat, a na ciężarówce czekają świeże kasety, czyli wiązki prętów z uranem.", Do(FUEL, |a| a.in_hall())),
        s("Postaw świeżą kasetę w basenie", "Zrobimy coś, czego w prawdziwej elektrowni nie wolno. Pierwsze kliknięcie wysyła hak w to miejsce, drugie chwyta albo puszcza kasetę.", Crane(|a| hall(a, |h, _| row(h).0 > 0 && !h.live), pair)),
        s("Postaw drugą tuż obok", "Pękający atom uranu wyrzuca neutrony, a one rozbijają następne atomy. Mnożenie mówi, ile nowych pęknięć wywołuje średnio jedno. Obserwuj tę liczbę.", Crane(|a| hall(a, |h, _| row(h).0 > 1 && !h.live), pair)).hold(1).show(ratio),
        s("Porównaj mnożenie z jedynką", "Jedna kaseta w wodzie ma 0,78, bo sporo neutronów z niej ucieka. Dwie obok siebie mają już 0,94, bo część tych neutronów trafia do sąsiadki. Poniżej 1 reakcja sama gaśnie.", Read).show(ratio),
        s("Dostaw trzecią", "Środkowa kaseta będzie miała sąsiadki z obu stron. Wybierz miejsce obok i słuchaj: licznik trzaska tym szybciej, im bliżej jest hak.", Crane(|a| hall(a, |h, _| h.live && h.pool.heat > 0.5), third)).show(ratio),
        s("Zgaś reakcję!", "Mnożenie przekroczyło 1 i zaczął się wypadek krytyczny. Woda osłania halę, ale wrze, a paliwo się niszczy. Odsuń kasetę albo wlej bor. Zatrzymaliśmy czas, a ruszy, gdy klikniesz.", Crane(|a| hall(a, |h, _| !h.live && h.pool.k < HOLD), rescue)).halt().show(alarm),
        s("Zrozum, co się stało", "Woda spowalnia neutrony i bez niej reakcja by nie ruszyła. Ale też je łapie, więc przez puste miejsce przelatuje ich mało, a przez płytę z borem jeszcze mniej. Dlatego w basenach są przerwy i bor. W żadnej elektrowni do takiego wypadku w basenie nie doszło.", Read),
        s("Rozstaw kasety bezpiecznie", "Trzecia niech stanie w stojaku z borem. Mnożenie ma zostać poniżej 0,95, bo tak każą przepisy.", Crane(|a| hall(a, |h, _| h.load.is_none() && !h.live && h.raw() < LIMIT), spread)).show(ratio),
        s("Włóż starą kasetę do pojemnika", "Basen kiedyś się zapełni. Zużyte paliwo grzeje, ale coraz słabiej: po pięciu latach pięć razy mniej niż po roku. Wtedy może stać na sucho. Weź najstarszą kasetę.", Crane(|a| hall(a, |h, _| gone(h) || h.load.is_none() && h.pit.is_some_and(|c| c.rods.iter().flatten().any(|r| !r.fresh()))), pack)),
        Step { crew: Some(load), ..s("Zamknij pojemnik", "Załoga dołożyła trzy następne. Teraz trzeba wypompować wodę, osuszyć środek i zakręcić pokrywę. Ciepła musi być mniej niż 4 kW na tonę uranu.", Crane(|a| hall(a, |h, _| gone(h)), pack)).show(warm) },
        s("Wywieź pojemnik na plac", "Grube ściany zatrzymują promieniowanie. Ciepło zabiera samo powietrze, bez pomp i bez prądu.", Crane(|a| hall(a, |h, _| h.casks() > 0 && !matches!(h.load, Some(Load::Cask(_)))), pack)),
    ],
    end: "Takie pojemniki mogą stać na placu dziesiątki lat. Potem paliwo ma trafić głęboko pod ziemię. W Finlandii wykuto już na nie tunele w skale, ponad 400 metrów pod powierzchnią. Wypadki krytyczne zdarzały się w zakładach, w których uran był rozpuszczony. W Tokaimurze w 1999 roku zginęły dwie osoby.",
};
