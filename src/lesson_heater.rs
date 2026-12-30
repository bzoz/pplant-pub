//! Lekcja o podgrzewaczu wody: para z upustu turbiny grzeje wode dla reaktora, a zawor pokazuje, ile to daje.

use super::*;

/// Zakrety odnogi: pod turbina i pod obejsciem, a potem w dol do podgrzewacza. Zawor stoi nad nim.
const TURNS: &[V2] = &[[570.0, 224.0], [500.0, 224.0]];
const DOOR: V2 = [500.0, 280.0];
pub const TAP: &str = "Zawór na rurze do podgrzewacza";

/// BWR z podgrzewaczem i zaworem na jego parze.
pub fn warm() -> Plan {
    let mut p = Plan::warmed(Fuel::Bwr);
    if let Some((pipe, seg)) = p.pipe_at(DOOR, 5.0) { p.insert(Kind::Valve, DOOR, pipe, seg); }
    p
}

fn gain(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Woda do reaktora", deg(r.plant.feed_temp)), ("Moc generatora", mw(r.plant.electric))]
}
/// Podgrzewacz grzeje (albo nie) i woda ma juz swoja nowa temperature.
fn settled(p: &Plant, on: bool) -> bool {
    p.bleed == on && p.scram.is_none() && p.turbine_on && if on { p.feed_temp > p.regen.plain + 6.0 } else { p.regen.bled < 1.0e-3 && p.feed_temp < p.regen.plain + 0.4 }
}

const STILL: Need = (|p| !p.turbine_on, "Turbina stoi, a z niej bierze się para do podgrzewacza. Włącz ją z powrotem.", "Turbina");
const SHUT: Need = (|p| !p.bleed, "Podgrzewacz nie dostaje pary. Otwórz zawór na jego rurze.", TAP);
const OPEN: Need = (|p| p.bleed, "Zawór jest już otwarty, a chcemy zobaczyć elektrownię bez podgrzewacza. Zamknij go jeszcze raz.", TAP);

pub const HEATER: Course = Course {
    name: "Podgrzewacz wody",
    about: "Zabierz turbinie trochę pary i zrób z tego samego ciepła więcej prądu.",
    fuel: Fuel::Bwr,
    given: Given::Less(warm, &[Kind::Heater]),
    calm: true,
    rough: false,
    steps: &[
        s("Postaw podgrzewacz wody", "Zanim woda w reaktorze zawrze, trzeba ją zagrzać. Im cieplejsza do niego wraca, tym mniej ciepła na to idzie. Postaw podgrzewacz na rurze, którą wraca woda ze skraplacza.", Place(Kind::Heater)),
        s("Poprowadź do niego parę z turbiny", "Upust to otwór w połowie turbiny. Ta para zrobiła już część pracy, ale jest jeszcze gorąca. W podgrzewaczu skropli się i odda całe ciepło wodzie.", Join(Role::Bleed, (Kind::Turbine, 2), (Kind::Heater, 2), TURNS)),
        s("Wstaw zawór na tej rurze", "Zamkniesz nim podgrzewacz i zmierzysz, ile on daje.", Gear(Kind::Valve, Role::Bleed)),
        s("Uruchom elektrownię", "Skropliny nie potrzebują osobnej rury: mała pompka dotłacza je do grzanej wody.", Start),
        s("Zapamiętaj trzy liczby", "Turbina oddaje podgrzewaczowi prawie 10% swojej pary. Zaraz mu ją zabierzesz.", Read).show(gain).needs(&[STILL, SHUT]),
        s("Zamknij parę z upustu", "Teraz cała para dojdzie do końca turbiny. Zgadnij, czy prądu będzie więcej, czy mniej.", Do(TAP, |a| plant(a, |p| !p.bleed))).show(gain).needs(&[STILL]),
        s("Patrz na wodę do reaktora", "Bez pary z upustu woda stygnie.", Do("10×", |a| plant(a, |p| settled(p, false)))).hold(1).show(gain).needs(&[STILL, OPEN]),
        s("Porównaj liczby", "Reaktor pracuje tak samo mocno, a prądu jest o ok. 20 MW mniej. Chłodniejsza woda zabiera ciepło, z którego byłaby para dla turbiny.", Read).show(gain).needs(&[STILL, OPEN]),
        s("Odzyskaj stracony prąd", "Zrób to bez ruszania mocy reaktora. Woda ma mieć znowu ponad 220 °C.", Try(|a| plant(a, |p| settled(p, true)))).show(gain).needs(&[STILL]).guide(|r| if r.plant.bleed { ("10×", "Podgrzewacz znowu dostaje parę. Poczekaj, aż woda się ogrzeje.") } else { (TAP, "Woda ostygła, bo zamknięty zawór nie wpuszcza pary do podgrzewacza.") }),
        s("Policz zysk", "Ten dodatkowy prąd nie kosztuje ani grama paliwa. Para z upustu nie popchnie już ostatnich łopatek, ale jej ciepło wraca do reaktora, zamiast uciec przez chłodnię.", Read).show(gain).needs(&[STILL, SHUT]),
    ],
    end: "W zwykłej grze upuszczony na rurę zasilającą podgrzewacz sam się w nią wpina. Zostaje poprowadzić parę z dolnego przyłącza turbiny. Do większego rdzenia potrzebny jest większy podgrzewacz. Prawdziwe elektrownie mają ich po kilka, jeden za drugim.",
};
