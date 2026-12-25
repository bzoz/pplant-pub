//! Lekcje o wyrwanym precie w dwoch reaktorach, w ktorych konczy sie to inaczej niz w PWR: CANDU i HTR.

use super::*;

fn pulled(p: &Plant) -> bool {
    p.core.pulled.is_some()
}
/// Od wyrwania preta minelo tyle sekund.
fn since(p: &Plant) -> f64 {
    p.events.iter().rev().find(|e| e.1.starts_with("Pręt wyrwany")).map_or(0.0, |e| p.time - e.0)
}
fn spike(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Pełna moc", mw(r.plant.spec.rated)), ("Najwyższa moc", mw(r.plant.peak)), ("Moc reaktora", mw(r.plant.power()))]
}
fn stuck(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Pręty wsunięte", percent(r.plant.rods)), ("Pełna moc", mw(r.plant.spec.rated)), ("Moc reaktora", mw(r.plant.power()))]
}
fn drain(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Moderator w zbiorniku", percent(r.plant.bath.level)), ("Rdzeń pod wodą", percent(1.0 - r.plant.bare()))]
}

pub const HEAVY_ROD: Course = Course {
    name: "Wyrwany pręt w CANDU",
    about: "Paliwo prawie tu nie hamuje, a pręty się zacinają. Moc rośnie dwukrotnie i sama prędko nie spadnie.",
    fuel: Fuel::Heavy,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To CANDU. W rurach z paliwem jest 100 barów, więc i tutaj pręt może wylecieć z rdzenia.", Start),
        s("Wyrwij pręt", "Automat jest włączony, a pozostałe pręty są sprawne.", Do("Wyrwany pręt", |a| plant(a, |p| pulled(p) && p.scram.is_some()))),
        s("Poczekaj kilka sekund", "Pręty już wpadają do rdzenia.", Do("1×", |a| plant(a, |p| pulled(p) && p.scram.is_some() && p.power() < 0.15 * p.spec.rated))).hold(1).show(spike),
        s("Zobacz, kto zatrzymał moc", "Moc wzrosła półtora raza i zgasła. Zrobił to sam SCRAM: ruszył po pięciu setnych sekundy. Sprawdź, co będzie, gdy pręty nie zadziałają.", Read).show(spike),
        s("Zacznij od nowa", "Ta sama awaria, ale z zaciętymi prętami.", Do("Od nowa", |a| plant(a, |p| !pulled(p) && p.scram.is_none()))).fresh(),
        s("Zatnij pręty", "Zostaną tam, gdzie teraz stoją.", Do("Zacięte pręty", |a| plant(a, |p| p.bath.jammed && p.rods < 0.9))),
        s("Wyrwij pręt jeszcze raz", "W PWR moc skoczyła i sama opadła prawie do pełnej. Zgadnij, czy tu będzie tak samo.", Do("Wyrwany pręt", |a| plant(a, pulled))).hold(1),
        s("Poczekaj kilkanaście sekund", "Automat od razu zrobi SCRAM. Patrz, czy to coś zmieni.", Do("1×", |a| plant(a, |p| pulled(p) && since(p) > 15.0))).hold(2).show(stuck),
        s("Porównaj z PWR", "Czas stoi. SCRAM był, a pręty stoją. Moc jest dwa razy większa niż pełna. W PWR było to tylko 20% za dużo, bo tam gorące paliwo hamuje reakcję pięć razy mocniej.", Read).halt().show(stuck),
        s("Zgaś reakcję", "Możesz pomyśleć spokojnie, bo czas dalej stoi. Prętów nie ruszysz. Co jeszcze jest potrzebne neutronom w tym reaktorze?", Try(|a| plant(a, |p| p.bath.open)))
            .hint("Wylej moderator", "Ciężka woda wokół rur zwalnia neutrony. Bez niej uran prawie ich nie złapie.").show(stuck),
        s("Patrz na moc", "Zbiornik opróżnia się w pół minuty, a moc spadnie, zanim będzie pusty.", Do("1×", |a| plant(a, |p| p.bath.open && p.power() < 0.1 * p.spec.rated))).hold(1).show(drain),
        s("Sprawdź, czy paliwo jest całe", "Rdzeń cały czas był pod wodą i nic się nie stopiło. Gdybyś nic nie zrobił, reakcję zgasiłaby dopiero woda z wtrysku awaryjnego, po ponad sześciu minutach.", Read).show(drain),
    ],
    end: "Zapamiętaj: gdy po SCRAM moc nie spada, a reaktor ma moderator w osobnym zbiorniku, wylej go. Automat sam tego nie zrobi, więc w zleceniu na CANDU dopisz mu taką regułę.",
};

fn balls(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Najgorętsza kula", deg(r.plant.dry)), ("Granica dla kul", deg(1620.0))]
}

pub const BALL_ROD: Course = Course {
    name: "Wyrwany pręt w HTR",
    about: "Automat jest wyłączony, a SCRAM zakazany. Zgaś reaktor z kulami czymś zupełnie innym.",
    fuel: Fuel::Pebble,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To HTR, reaktor z kulami. Chłodzi go hel, a hel tłoczy dmuchawa. Zapamiętaj ją.", Start),
        s("Wyłącz automat", "Zrobiłby SCRAM po ułamku sekundy. Dziś zobaczymy, co potrafią same kule.", Do("Automat", |a| plant(a, |p| !p.auto))).calm(),
        s("Wyrwij pręt", "W PWR moc skoczyła w ułamku sekundy. Zmierz, ile to potrwa tutaj.", Do("Wyrwany pręt", |a| plant(a, pulled))).hold(1).calm(),
        s("Patrz na moc", "Skok potrwa kilka sekund. Potem przyspiesz i poczekaj, aż moc przestanie się wahać.", Do("10×", |a| plant(a, |p| pulled(p) && since(p) > 200.0))).hold(2).calm().show(spike),
        s("Znajdź hamulec", "Moc wzrosła prawie pięciokrotnie, ale powoli, a kule zdążyły się rozgrzać i ją zahamować. Teraz stoi ok. 30% powyżej pełnej.", Read).calm().show(balls),
        s("Zgaś reakcję bez prętów", "Nie używaj SCRAM. Gorące kule hamują reakcję, więc zrób coś, żeby były jeszcze gorętsze.", Try(|a| plant(a, |p| pulled(p) && !p.recirc_on))).calm()
            .hint("Dmuchawa helu", "Hel zabiera z kul ciepło. Zatrzymaj dmuchawę, a zaczną się grzać.").show(balls),
        s("Poczekaj, aż reakcja zgaśnie", "Nikt już nie chłodzi kul. Patrz, co jest pierwsze: przegrzanie czy koniec reakcji.", Do("60×", |a| plant(a, |p| pulled(p) && !p.recirc_on && p.neutrons < 1.0e-3))).hold(1).calm().show(balls),
        s("Zobacz, co ją zgasiło", "Reakcji nie ma, choć jednego pręta brakuje, a pozostałe nie drgnęły. Do granicy zostało kulom ponad 400 °C.", Read).calm().show(balls),
        s("Włącz dmuchawę", "Kule znów zaczną stygnąć. Zgadnij, co na to reakcja.", Do("Dmuchawa helu", |a| plant(a, |p| p.recirc_on))).calm().show(balls),
        s("Patrz na moc", "Przez pierwszą minutę nic nie widać.", Do("10×", |a| plant(a, |p| p.recirc_on && p.power() > p.spec.rated))).hold(1).calm().show(balls),
        s("Zrozum, dlaczego wróciła", "Chłodniejsze kule przestały hamować i reakcja ruszyła od nowa. Dmuchawa ją zatrzymała, ale nie wyłączyła reaktora. Od tego są pręty.", Read).calm().show(balls),
        s("Wyłącz reaktor", "Teraz już wolno.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(balls),
        s("Poczekaj na pręty", "Tym razem żadne chłodzenie nie obudzi reakcji.", Do("10×", |a| plant(a, |p| p.scram.is_some() && p.power() < 0.1 * p.spec.rated))).hold(1).show(balls),
    ],
    end: "W HTR dmuchawa działa jak pedał gazu: mniej helu to gorętsze kule i mniejsza moc. W 1970 roku w niemieckim reaktorze AVR zatrzymano dmuchawy i celowo nie wsunięto prętów. Reakcja zgasła sama, a wróciła dopiero po niecałej dobie.",
};
