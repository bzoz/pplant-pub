//! Klawiatura zamieniona na wejscie. Kazdy klawisz pamieta, co bylo trzymane, gdy go wcisnieto:
//! przy wolnej klatce caly skrot, razem z puszczeniem Ctrl, miesci sie miedzy dwiema klatkami.

use crate::app::{Input, Key, Stroke};

#[derive(Default)]
pub struct Keyboard {
    pub ctrl: bool,
    pub shift: bool,
    /// Ostatnie zdarzenie dolozylo klawisz do wejscia.
    fresh: bool,
}

impl Keyboard {
    /// Co jest teraz trzymane. `late`: przegladarka mowi o tym dopiero po klawiszu, ktory nacisnieto z Ctrl,
    /// gdy sam Ctrl wcisnieto poza gra, na przyklad przy przelaczaniu kart.
    pub fn hold(&mut self, i: &mut Input, ctrl: bool, shift: bool, late: bool) {
        (self.ctrl, self.shift) = (ctrl, shift);
        if late && self.fresh {
            if let Some(q) = i.keys.last_mut() {
                q.ctrl |= ctrl;
                q.shift |= shift;
            }
        }
        self.fresh = false;
    }
    /// Kazde inne zdarzenie okna.
    pub fn pass(&mut self) {
        self.fresh = false;
    }
    /// Wcisniety klawisz gry. Trzymany dalej tylko pisze i kasuje: skrot dziala raz.
    pub fn press(&mut self, i: &mut Input, key: Option<Key>, text: &str, repeat: bool) {
        let key = key.filter(|&k| !repeat || k == Key::Backspace);
        self.fresh = key.is_some() || !text.is_empty();
        if self.fresh { i.keys.push(self.stroke(key, text.into())) }
    }
    pub fn stroke(&self, key: Option<Key>, text: String) -> Stroke {
        Stroke { key, text, ctrl: self.ctrl, shift: self.shift }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::App, plan::{Fuel, Kind, Plan}};

    /// Gra i klawiatura jak w oknie, z tyloma zdarzeniami w jednej klatce, ile test chce.
    struct Desk { a: App, k: Keyboard, i: Input }
    impl Desk {
        fn new(name: &str) -> Desk {
            let mut a = App::new();
            a.folder = std::env::temp_dir().join(format!("elektrownia-klawisze-{name}-{}", std::process::id()));
            a.open(Plan::ready(Fuel::Pwr));
            Desk { a, k: Keyboard::default(), i: Input { mouse: [-1.0e6; 2], ..Default::default() } }
        }
        fn hold(&mut self, ctrl: bool) { self.k.hold(&mut self.i, ctrl, false, false) }
        fn press(&mut self, k: Key) { self.k.press(&mut self.i, Some(k), "", false) }
        /// Skrot od wcisniecia Ctrl do puszczenia.
        fn chord(&mut self, k: Key) { self.hold(true); self.press(k); self.hold(false) }
        fn frame(&mut self) { self.a.frame(&self.i, 1600.0, 900.0, 0.3); self.i.settle() }
        fn has(&self, k: Kind) -> bool { self.a.plan.first(k).is_some() }
        fn remove(&mut self, k: Kind) { self.a.chosen = Some(self.a.plan.first(k).unwrap().id); self.press(Key::Delete); self.frame() }
    }
    impl Drop for Desk { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.a.folder); } }

    #[test]
    fn skrot_w_jednej_klatce_dziala_raz() {
        let mut d = Desk::new("cofnij");
        d.remove(Kind::Turbine);
        d.remove(Kind::Condenser);
        d.chord(Key::Z);
        d.frame();
        assert!(d.has(Kind::Condenser) && !d.has(Kind::Turbine), "jedno Ctrl+Z cofa jedna zmiane");
        d.frame();
        assert!(!d.has(Kind::Turbine), "nastepna klatka nie powtarza skrotu");
        // Dwa rozne skroty w jednej klatce ida po kolei.
        d.chord(Key::Z);
        d.chord(Key::Y);
        d.frame();
        assert!(d.has(Kind::Condenser) && !d.has(Kind::Turbine));
        d.chord(Key::Z);
        d.frame();
        assert!(d.has(Kind::Turbine));
    }

    #[test]
    fn trzymany_skrot_dziala_raz_a_ctrl_nie_przechodzi_na_inne_klawisze() {
        let mut d = Desk::new("trzymaj");
        d.remove(Kind::Turbine);
        d.remove(Kind::Condenser);
        d.hold(true);
        d.press(Key::Z);
        for _ in 0..4 {
            d.k.press(&mut d.i, Some(Key::Z), "z", true);
            d.frame();
        }
        assert!(d.has(Kind::Condenser) && !d.has(Kind::Turbine));
        // Z bez Ctrl nic nie cofa, chocby Ctrl wcisnieto zaraz po nim.
        d.hold(false);
        d.press(Key::Z);
        d.hold(true);
        d.frame();
        assert!(!d.has(Kind::Turbine));
    }

    /// Ctrl+S w jednej klatce zapisuje, a nie wylacza reaktora.
    #[test]
    fn zapis_nie_wylacza_reaktora() {
        let mut d = Desk::new("zapisz");
        d.a.rename(Some("Blok".into()));
        d.a.start();
        d.frame();
        let off = |d: &Desk| d.a.run.as_ref().unwrap().plant.scram.is_some();
        assert!(!d.a.saved);
        d.chord(Key::S);
        d.frame();
        assert!(!off(&d) && d.a.saved);
        d.press(Key::S);
        d.hold(true);
        d.frame();
        assert!(off(&d));
    }

    #[test]
    fn nazwa_pisze_sie_po_kolei() {
        let mut d = Desk::new("nazwa");
        d.a.plan.name.clear();
        d.a.naming = true;
        for t in ["B", "l", "x", "y"] { d.k.press(&mut d.i, None, t, false) }
        d.press(Key::Backspace);
        d.k.press(&mut d.i, Some(Key::Backspace), "\u{8}", true);
        d.k.press(&mut d.i, None, "ok", false);
        d.hold(true);
        d.k.press(&mut d.i, Some(Key::S), "s", false);
        d.hold(false);
        d.press(Key::Enter);
        d.frame();
        assert_eq!(d.a.plan.name, "Blok");
        assert!(!d.a.naming);
    }

    #[test]
    fn przegladarka_mowi_o_ctrl_po_klawiszu() {
        let (mut k, mut i) = (Keyboard::default(), Input::default());
        k.press(&mut i, Some(Key::S), "s", false);
        k.hold(&mut i, true, false, true);
        assert!(i.keys[0].ctrl);
        // Puszczenie Ctrl to osobne zdarzenie i juz nie zmienia klawisza.
        k.press(&mut i, Some(Key::Z), "z", false);
        k.pass();
        k.hold(&mut i, false, false, true);
        assert!(i.keys[1].ctrl && !k.ctrl);
        k.press(&mut i, Some(Key::S), "s", false);
        k.pass();
        k.hold(&mut i, true, false, true);
        assert!(!i.keys[2].ctrl);
    }
}
