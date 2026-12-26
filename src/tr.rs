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
    /// Kazdy polski tekst widoczny na ekranie ma angielski odpowiednik.
    #[test]
    fn nic_nie_zostalo_po_polsku() {
        let mut missing = vec![];
        for src in [include_str!("app.rs"), include_str!("lesson.rs"), include_str!("lesson_parts.rs"), include_str!("lesson_types.rs"), include_str!("lesson_accidents.rs"), include_str!("lesson_fuel.rs"), include_str!("lesson_hall.rs"), include_str!("lesson_rescue.rs"), include_str!("lesson_tanks.rs"), include_str!("lesson_units.rs"), include_str!("lesson_build.rs"), include_str!("lesson_faults.rs"), include_str!("lesson_leaks.rs"), include_str!("lesson_more.rs"), include_str!("lesson_orders.rs"), include_str!("lesson_bigger.rs"), include_str!("lesson_code.rs"), include_str!("lesson_rods.rs"), include_str!("lesson_shifts.rs"), include_str!("plan.rs"), include_str!("plant.rs"), include_str!("run.rs"), include_str!("auto.rs"), include_str!("app/rules.rs"), include_str!("app/duty.rs"), include_str!("shift.rs"), include_str!("dose.rs"), include_str!("fuel.rs"), include_str!("backup.rs"), include_str!("pebble.rs"), include_str!("clad.rs"), include_str!("heavy.rs"), include_str!("trial.rs"), include_str!("app/trials.rs"), include_str!("order.rs"), include_str!("app/orders.rs"), include_str!("bench.rs"), include_str!("app/bench.rs"), include_str!("hall.rs"), include_str!("remedy.rs"), include_str!("script.rs"), include_str!("pilot.rs"), include_str!("app/program.rs"), include_str!("app/hall.rs"), include_str!("app/keep.rs"), include_str!("app/blocks.rs"), include_str!("app/contest.rs"), include_str!("contest.rs"), include_str!("lesson_blocks.rs"), include_str!("lesson_spares.rs"), include_str!("lesson_same.rs"), include_str!("rocket.rs"), include_str!("app/rocket.rs"), include_str!("plan_rocket.rs"), include_str!("lesson_rocket.rs")] {
            let code = src.split("#[cfg(test)]").next().unwrap();
            for line in code.lines().filter(|l| !l.trim_start().starts_with("//") && !l.contains("Err(") && !l.contains("starts_with")) {
                // Cudzyslow w srodku tekstu nie jest jego koncem.
                let line = line.replace("\\\"", "\u{1}");
                for s in line.split('"').skip(1).step_by(2) {
                    let s = &*s.replace("\\n", "\n").replace('\u{1}', "\"");
                    if s.chars().any(|c| "ąćęłńóśźżĄĆĘŁŃÓŚŹŻ".contains(c)) && !super::table().contains_key(s) {
                        missing.push(s.to_string());
                    }
                }
            }
        }
        assert!(missing.is_empty(), "{missing:#?}");
    }
}
