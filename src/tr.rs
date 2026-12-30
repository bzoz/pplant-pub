//! Tlumaczenia: kluczem jest polski tekst.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

thread_local! {
    /// Napisy rysuje jeden watek, a testy graja naraz w obu jezykach.
    static ENGLISH: Cell<bool> = const { Cell::new(false) };
}

pub fn english() -> bool {
    ENGLISH.get()
}
pub fn set_english(on: bool) {
    ENGLISH.set(on);
}

/// Czy to polski: "pl", "pl-PL", "pl_PL.UTF-8".
pub fn polish(tag: &str) -> bool {
    tag.trim().split(['-', '_', '.', '@']).next().is_some_and(|t| t.eq_ignore_ascii_case("pl"))
}

pub fn table() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("../assets/en.json")).expect("en.json"))
}

/// Tekst w wybranym jezyku. Brak tlumaczenia zostawia polski.
pub fn tr(s: &str) -> &str {
    if english() { table().get(s).map_or(s, |v| v.as_str()) } else { s }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::Path;

    /// Teksty, ktorych gracz nie widzi po polsku albo ktore maja w sobie oba jezyki.
    const EXEMPT: [&str; 3] = ["Elektrownia", "projekt nie działa", "Gra się zatrzymała. / The game has stopped.\n\n{info}"];

    /// Wszystkie pliki gry. Programy pomocnicze z `bin` pisza tylko do konsoli.
    fn sources(dir: &Path, all: &mut Vec<(String, String)>) {
        for f in std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()) {
            if f.is_dir() { if f.file_name().unwrap() != "bin" { sources(&f, all) } } else if f.extension().is_some_and(|e| e == "rs") {
                all.push((f.display().to_string(), std::fs::read_to_string(&f).unwrap()));
            }
        }
    }
    fn words(t: &str) -> impl Iterator<Item = String> + '_ {
        t.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(str::to_lowercase)
    }
    fn polish(t: &str) -> bool {
        t.chars().any(|c| "ąćęłńóśźżĄĆĘŁŃÓŚŹŻ".contains(c))
    }
    /// Napisy z jednej linii kodu i czy kazdy z nich stoi w nawiasie `tr(...)`.
    fn literals(line: &str) -> Vec<(String, bool)> {
        // Cudzyslow w srodku tekstu nie jest jego koncem.
        let line = line.replace("\\\"", "\u{1}");
        let (mut all, mut depth, mut from): (Vec<(String, bool)>, i32, Vec<i32>) = (vec![], 0, vec![]);
        let mut before = "";
        for (n, part) in line.split('"').enumerate() {
            if n % 2 == 1 {
                // Poczatek nazwy zdarzenia, z ktorym porownuje je lekcja, nie trafia na ekran.
                if ["since(p, ", "event(p, "].iter().any(|c| before.ends_with(c)) { continue }
                all.push((part.replace("\\n", "\n").replace('\u{1}', "\""), !from.is_empty()));
                continue;
            }
            before = part;
            let code: Vec<char> = part.chars().collect();
            for (k, c) in code.iter().enumerate() {
                match c {
                    '(' => {
                        depth += 1;
                        let name: String = code[..k].iter().rev().take_while(|c| c.is_alphanumeric() || **c == '_').collect();
                        if name == "rt" { from.push(depth) }
                    }
                    ')' => {
                        if from.last() == Some(&depth) { from.pop(); }
                        depth -= 1;
                    }
                    _ => {}
                }
            }
        }
        all
    }
    /// Polskie teksty bez tlumaczenia: maja polskie litery, stoja w `tr(...)` albo skladaja sie z samych slow,
    /// ktore w tabeli sa tylko po polskiej stronie.
    fn missing(code: &str, only: &HashSet<String>) -> Vec<String> {
        let code = code.split("#[cfg(test)]").next().unwrap();
        code.lines().filter(|l| !l.trim_start().starts_with("//") && !l.contains("Err(") && !l.contains("starts_with")).flat_map(literals).filter(|(s, told)| {
            let plain = || s.chars().next().is_some_and(char::is_uppercase) && words(s).all(|w| only.contains(&w));
            // W `tr(...)` bywa tez porownanie z nazwa zmiennej albo jednostka; tekst ma co najmniej trzy litery.
            let shown = *told && s.chars().filter(|c| c.is_alphabetic()).count() > 2;
            (polish(s) || shown || plain()) && !super::table().contains_key(s) && !EXEMPT.contains(&s.as_str())
        }).map(|s| s.0).collect()
    }
    fn one_sided() -> HashSet<String> {
        let english: HashSet<String> = super::table().values().flat_map(|v| words(v)).collect();
        super::table().keys().flat_map(|k| words(k)).filter(|w| !english.contains(w)).collect()
    }

    /// Kazdy polski tekst widoczny na ekranie ma angielski odpowiednik. Lista plikow zbiera sie sama.
    #[test]
    fn nic_nie_zostalo_po_polsku() {
        let (mut all, only) = (vec![], one_sided());
        sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        assert!(all.len() > 80, "{}", all.len());
        for name in ["note.rs", "app.rs", "lesson_vacuum.rs"] { assert!(all.iter().any(|f| f.0.ends_with(name)), "{name}") }
        let bad: Vec<_> = all.iter().flat_map(|(f, code)| missing(code, &only).into_iter().map(move |s| format!("{f}: {s}"))).collect();
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// Test widzi tez tekst bez polskich liter i nie zatrzymuje sie na nawiasach i cudzyslowach.
    #[test]
    fn test_tlumaczen_lapie_tekst_bez_polskich_liter() {
        let only = one_sided();
        let of = |t: &str| missing(t, &only);
        assert_eq!(of(r#"k.button([w - (2.0 * s), y], tr("Skasuj wpisy"), false) || k.button(r, tr("Pompa"), on)"#), ["Skasuj wpisy"]);
        assert_eq!(of(r#"tr(if a(1) { "Panel w bok" } else { "Pompa" })"#), ["Panel w bok"]);
        assert_eq!(of(r#"const A: &str = "Pompa stoi"; const B: &str = "Żółw";"#), ["Pompa stoi", "Żółw"]);
        assert!(of(r#"// tr("Komentarz obok")"#).is_empty() && of(r#"x("feed", 'a', "MW")"#).is_empty());
    }
}
