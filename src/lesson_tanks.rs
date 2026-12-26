//! Lekcje o skladaniu elementow z pustego zbiornika: stabilizator cisnienia, wytwornica i zapas wody.

use super::*;
use crate::plant::Source;

const AUTO: &str = "Automat stabilizatora";
const PACE: &str = "10×";
/// Dokad gracz ma doprowadzic cisnienie [bar] i poziom w zadaniu.
const BARS: [f64; 2] = [148.0, 152.0];
const DEPTH: [f64; 2] = [0.57, 0.63];

fn pwr() -> Plan {
    Plan::preset(Fuel::Pwr)
}
/// Gotowy PWR z azotem tuz obok reaktora, w obudowie, jak w prawdziwych elektrowniach.
fn stocked() -> Plan {
    let mut p = pwr();
    let a = p.add(Kind::Accumulator, [70.0, 250.0]);
    if let Some(v) = p.first(Kind::Vessel).map(|v| v.id) { p.join((a, 0), (v, 3), &[]); }
    p.arm(a);
    p
}

fn bar(v: f64) -> String {
    format!("{} bar", num(v, 0))
}
/// Dwa wskazniki, ktore w tej lekcji licza sie zawsze razem.
fn pair(r: &Run) -> Vec<(&'static str, String)> {
    let c = &r.plant.primary;
    vec![("Ciśnienie w reaktorze", bar(c.p)), ("Woda w stabilizatorze", percent(c.level))]
}
fn boiler(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie w wytwornicy", bar(r.plant.vessel.s.p)), ("Prąd do sieci", mw(r.plant.electric))]
}
fn stock(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Ciśnienie w reaktorze", bar(p.primary.p)), ("Woda w obiegu", format!("{} m³", num(p.primary.water, 0))), ("Woda w zbiorniku", percent(p.backup.left(Source::Tank)))]
}

/// Nic nie jest wlaczone.
fn idle(p: &Plant) -> bool {
    let k = p.keeper;
    !k.heat && !k.spray && !k.fill && !k.drain
}
fn settled(p: &Plant) -> bool {
    !p.keeper.auto && idle(p) && (BARS[0]..=BARS[1]).contains(&p.primary.p) && (DEPTH[0]..=DEPTH[1]).contains(&p.primary.level)
}
/// Nastepny ruch: najpierw to, co szkodzi, potem woda, bo ona zmienia tez cisnienie, a na koncu cisnienie.
fn next(r: &Run) -> (&'static str, &'static str) {
    let (p, l, k) = (r.plant.primary.p, r.plant.primary.level, r.plant.keeper);
    let (mid, half) = ((BARS[0] + BARS[1]) / 2.0, (DEPTH[0] + DEPTH[1]) / 2.0);
    if k.auto { return (AUTO, "Teraz robi to automat. Wyłącz go i spróbuj sam.") }
    if k.drain && l <= half { return ("Upust wody", "Wody nie jest za dużo, a upust dalej ją wypuszcza. Zamknij go.") }
    if k.spray && p <= mid { return ("Prysznic", "Ciśnienie jest już dość niskie. Wyłącz prysznic.") }
    if k.fill && l >= half { return ("Dopływ wody", "Wody jest dość. Zamknij dopływ.") }
    if k.heat && p >= mid { return ("Grzałki", "Ciśnienie jest dobre. Wyłącz grzałki.") }
    if l < DEPTH[0] && !k.fill { return ("Dopływ wody", "Brakuje wody. Otwórz dopływ. Ściśnie parę, więc ciśnienie też trochę wzrośnie.") }
    if l > DEPTH[1] && !k.drain { return ("Upust wody", "Wody jest za dużo. Otwórz upust.") }
    if p < BARS[0] && !k.heat { return ("Grzałki", "Ciśnienie jest za niskie. Włącz grzałki, żeby przybyło pary.") }
    if p > BARS[1] && !k.spray { return ("Prysznic", "Ciśnienie jest za wysokie. Włącz prysznic, żeby ubyło pary.") }
    (if r.speed != 10.0 { PACE } else { "" }, "Poczekaj i pilnuj obu wskaźników.")
}

const TRIPPED: Need = (|p| p.scram.is_some(), "Reaktor się wyłączył. Woda w nim stygnie i się kurczy, więc ciśnienie ucieka. Zacznij ten kawałek od nowa.", "Od nowa");
const SHOWER: Need = (|p| p.keeper.spray, "Prysznic jest włączony i obniża ciśnienie. Wyłącz go.", "Prysznic");
const LEAKY: Need = (|p| p.keeper.drain, "Upust jest otwarty i obniża ciśnienie. Zamknij go.", "Upust wody");
/// Zawor na rurze ze zbiornika z azotem.
const SHUT: Need = (|p| !p.backup.on[Source::Tank as usize], "Zawór pod zbiornikiem z azotem jest zamknięty. Otwórz go.", "Azot");

pub const KEEPER: Course = Course {
    name: "Stabilizator ciśnienia",
    about: "Zbuduj go z pustego zbiornika i grzałki, a potem sam utrzymaj ciśnienie w reaktorze.",
    fuel: Fuel::Pwr,
    given: Given::Less(pwr, &[Kind::Pressurizer]),
    calm: false,
    rough: false,
    steps: &[
        s("Postaw pusty zbiornik", "To PWR. Woda w reaktorze ma ponad 300 °C i nie może wrzeć, więc musi ją ściskać ogromne ciśnienie. Brakuje części, która go pilnuje. Zbudujesz ją sam.", Shell(Kind::Pressurizer)),
        s("Włóż grzałkę", "Zamieni trochę wody w parę, która zbierze się u góry. Wody prawie nie da się ścisnąć, a parę tak. Będzie działać jak sprężysta poduszka.", Fit(Fill::Heater, Kind::Pressurizer)),
        s("Połącz go z reaktorem", "Masz stabilizator ciśnienia. Wystarczy jedna rura: poduszka pary naciśnie na wodę w całym obiegu. Rura do zaworu bezpieczeństwa podłączyła się sama.", Join(Role::Surge, (Kind::Pressurizer, 0), (Kind::Vessel, 4), &[])),
        s("Uruchom elektrownię", "Na początku stabilizatora pilnuje automat.", Start),
        s("Wyłącz automat stabilizatora", "Automat trzyma 150 barów, a wodę na 60% wysokości. Teraz ty go zastąpisz.", Do(AUTO, |a| plant(a, |p| !p.keeper.auto))).show(pair).needs(&[TRIPPED]),
        s("Włącz grzałki", "Zrobią więcej pary, a zbiornik się nie powiększy. Zgadnij, co stanie się z ciśnieniem.", Do("Grzałki", |a| plant(a, |p| p.keeper.heat))).show(pair).needs(&[TRIPPED]),
        s("Poczekaj, aż ciśnienie wzrośnie", "Pary przybywa, więc mocniej naciska na wodę. Czekamy na 154 bary.", Do(PACE, |a| plant(a, |p| p.primary.p >= 154.0))).hold(2).show(pair).needs(&[TRIPPED, SHOWER, LEAKY]),
        s("Wyłącz grzałki", "W samą porę. Powyżej 155 barów zawór bezpieczeństwa zacząłby wypuszczać parę.", Do("Grzałki", |a| plant(a, |p| !p.keeper.heat))).show(pair).needs(&[TRIPPED]),
        s("Włącz prysznic", "U góry zbiornika jest prysznic. Pryska chłodniejszą wodą i zamienia część pary z powrotem w wodę.", Do("Prysznic", |a| plant(a, |p| p.keeper.spray))).show(pair).needs(&[TRIPPED]),
        s("Patrz, jak ciśnienie spada", "Prysznic działa cztery razy szybciej niż grzałki. Nie zostawiaj go: poniżej 131 barów automat wyłączy reaktor.", Do(PACE, |a| plant(a, |p| p.primary.p <= 145.0))).hold(2).show(pair).needs(&[TRIPPED]),
        s("Wyłącz prysznic", "Pary przestanie ubywać i ciśnienie się zatrzyma.", Do("Prysznic", |a| plant(a, |p| !p.keeper.spray))).show(pair).needs(&[TRIPPED]),
        s("Upuść trochę wody", "Został poziom wody. Upust wypuszcza ją z obiegu. Zgadnij, co zrobi ciśnienie, choć grzałki i prysznic są wyłączone.", Do("Upust wody", |a| plant(a, |p| p.keeper.drain))).fresh().show(pair).needs(&[TRIPPED]),
        s("Patrz na oba wskaźniki", "Wody ubywa, więc para ma więcej miejsca. Rozpręża się i słabiej naciska. Czekamy na 50% wody.", Do(PACE, |a| plant(a, |p| p.primary.level <= 0.5))).hold(1).show(pair).needs(&[TRIPPED, SHOWER]),
        s("Zamknij upust", "Dopływ działa odwrotnie: dolewa wody, a ona ściska parę. Dlatego oba zawory zmieniają naraz poziom i ciśnienie.", Do("Upust wody", |a| plant(a, |p| !p.keeper.drain))).show(pair).needs(&[TRIPPED]),
        s("Ustaw 150 barów i 60% wody", "Teraz bez prowadzenia. Wystarczy 148–152 bary i 57–63% wody. Na koniec wyłącz wszystkie cztery przyciski.", Try(|a| plant(a, settled))).show(pair).guide(next).needs(&[TRIPPED]),
        s("Oddaj stabilizator automatowi", "Udało się. Automat robi to samo, tylko bez przerwy.", Do(AUTO, |a| plant(a, |p| p.keeper.auto))).show(pair).needs(&[TRIPPED]),
    ],
    end: "Zapamiętaj: grzałki podnoszą ciśnienie, prysznic je obniża, a dopływ i upust zmieniają poziom i przy okazji ciśnienie. Patrz zawsze na oba wskaźniki. W Three Mile Island załoga widziała, że stabilizator jest pełny, i uznała, że wody nie brakuje. A ciśnienie było za niskie i woda w reaktorze już wrzała.",
};

pub const TANKS: Course = Course {
    name: "Wytwornica i zapas wody",
    about: "Złóż je z pustych zbiorników, rurek i azotu, a potem sprawdź, czy działają w awarii.",
    fuel: Fuel::Pwr,
    given: Given::Less(stocked, &[Kind::Boiler, Kind::Accumulator]),
    calm: false,
    rough: false,
    steps: &[
        s("Postaw wysoki zbiornik", "W tym PWR woda z reaktora nie ma komu oddać ciepła, więc turbina nie dostanie pary. Zbudujesz wytwornicę. Zacznij od pustego zbiornika.", Shell(Kind::Boiler)),
        s("Włóż rurki", "W środku rurek popłynie gorąca woda z reaktora i zagotuje drugą wodę dookoła nich. Rury do reaktora i turbiny podłączą się same.", Fit(Fill::Coil, Kind::Boiler)),
        s("Postaw mniejszy zbiornik", "Wytwornica gotowa. Teraz zapas wody na wypadek, gdyby pękła rura i reaktor zaczął ją tracić.", Shell(Kind::Accumulator)),
        s("Wpuść azot", "Ściśnięty gaz naciska na wodę i sam ją wypchnie. Nie potrzebuje pompy ani prądu.", Fit(Fill::Gas, Kind::Accumulator)),
        s("Połącz go z reaktorem", "Teraz ta woda czeka. Ruszy dopiero wtedy, gdy ciśnienie w reaktorze będzie niższe niż w zbiorniku.", Join(Role::Reserve, (Kind::Accumulator, 0), (Kind::Vessel, 3), &[])),
        s("Wstaw zawór", "Pompy tu nie trzeba, ale wodę musi się dać zatrzymać. Ten zawór jest zawsze otwarty, a zamyka go przycisk Azot.", Gear(Kind::Valve, Role::Reserve)),
        s("Uruchom elektrownię", "Najpierw wytwornica. Zobacz, czy robi parę.", Start),
        s("Sprawdź wytwornicę", "Działa: woda wokół rurek wrze, a jej para kręci turbiną. Gdyby zbiornik leżał, z tymi samymi rurkami zostałby skraplaczem.", Read).show(boiler),
        s("Wyłącz wtrysk", "To drugi zapas wody, ale z pompą. Udamy, że się zepsuła. Zostaje tylko twój zbiornik z azotem.", Do("Wtrysk awaryjny", |a| plant(a, |p| !p.injection_ok))),
        s("Rozerwij rurę obiegu", "Woda z reaktora zacznie uciekać do obudowy.", Do("Pęknięcie rury", |a| plant(a, |p| p.hole.is_some()))).hold(1),
        s("Poczekaj, aż woda ruszy", "Azot ściśnięto do 45 barów. Dopóki w reaktorze jest więcej, zbiornik czeka. Potrwa to ok. 20 minut.", Do("60×", |a| plant(a, |p| p.backup.left(Source::Tank) < 0.995))).hold(2).show(stock).needs(&[SHUT]),
        s("Patrz, jak wody przybywa", "Ciśnienie spadło poniżej 45 barów i azot wypycha wodę do reaktora.", Do("60×", |a| plant(a, |p| p.backup.left(Source::Tank) < 0.2))).hold(3).show(stock).needs(&[SHUT]),
        s("Sprawdź, co dał zbiornik", "Bez niego paliwo zaczęłoby się topić ok. 50 minut po pęknięciu. Teraz jest pod wodą, ale zapas zaraz się skończy.", Read).show(stock),
        s("Włącz wtrysk", "Zbiornik dał czas na naprawę pompy. Od teraz to ona będzie dolewać wodę.", Do("Wtrysk awaryjny", |a| plant(a, |p| p.injection_ok))).show(stock),
    ],
    end: "Pusty zbiornik staje się tym, co do niego włożysz. Rurki dają wytwornicę, grzałka stabilizator, a azot zapas wody, który działa bez prądu. Pompa włożona do pustego zbiornika zrobi z niego wtrysk awaryjny. W zwykłej grze możesz tak składać części w swoich projektach.",
};
