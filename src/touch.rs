//! Palce na ekranie zamienione na wejscie: stukniecie, przeciaganie jednym palcem
//! oraz przesuwanie i przyblizanie dwoma.

use crate::app::Input;
use crate::paint::V2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Down,
    Move,
    /// Palec oderwany albo gest przerwany przez system.
    Up,
    Lost,
}

#[derive(Default)]
pub struct Fingers {
    down: Vec<(u64, V2)>,
    from: V2,
    /// Palec odjechal za daleko na stukniecie albo doszedl drugi.
    moved: bool,
    /// Po gescie dwoma palcami ten, ktory zostal, nic juz nie robi.
    spent: bool,
}

/// Ile pikseli moze drgnac palec przy stuknieciu, na jednostke gestosci ekranu.
const SHAKE: f32 = 9.0;

impl Fingers {
    pub fn event(&mut self, i: &mut Input, id: u64, phase: Phase, at: V2, dpi: f32) {
        i.touch = true;
        match phase {
            Phase::Down => {
                self.down.retain(|f| f.0 != id);
                self.down.push((id, at));
                if self.down.len() == 1 {
                    (self.from, self.moved, self.spent) = (at, false, false);
                    i.mouse = at;
                    i.left = true;
                    i.pressed = true;
                } else {
                    (self.moved, self.spent) = (true, true);
                    i.left = false;
                    i.pressed = false;
                    i.pan = self.down.len() == 2;
                    i.mouse = self.middle();
                }
            }
            Phase::Move => {
                let before = self.spread();
                let Some(f) = self.down.iter_mut().find(|f| f.0 == id) else { return };
                f.1 = at;
                if self.down.len() == 2 {
                    i.mouse = self.middle();
                    if before > 1.0 && self.spread() > 1.0 {
                        i.wheel += (self.spread() / before).ln() / 1.15f32.ln();
                    }
                } else if !self.spent {
                    i.mouse = at;
                    self.moved |= (at[0] - self.from[0]).hypot(at[1] - self.from[1]) > SHAKE * dpi;
                }
            }
            Phase::Up | Phase::Lost => {
                self.down.retain(|f| f.0 != id);
                i.pan = false;
                if self.down.is_empty() && !self.spent {
                    i.mouse = at;
                    i.left = false;
                    i.released = phase == Phase::Up;
                    i.tap = phase == Phase::Up && !self.moved;
                }
            }
        }
    }
    fn middle(&self) -> V2 {
        let (a, b) = (self.down[0].1, self.down[1].1);
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
    }
    fn spread(&self) -> f32 {
        match self.down[..] {
            [a, b] => (a.1[0] - b.1[0]).hypot(a.1[1] - b.1[1]),
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stukniecie_przeciaganie_i_szczypanie() {
        let (mut f, mut i) = (Fingers::default(), Input::default());
        f.event(&mut i, 1, Phase::Down, [100.0, 100.0], 1.0);
        assert!(i.pressed && i.left && !i.tap);
        f.event(&mut i, 1, Phase::Up, [104.0, 100.0], 1.0);
        assert!(i.tap && i.released && !i.left);
        i.settle();
        assert!(!i.tap && i.mouse[0] < 0.0, "palec oderwany niczego nie wskazuje");

        f.event(&mut i, 1, Phase::Down, [100.0, 100.0], 1.0);
        f.event(&mut i, 1, Phase::Move, [160.0, 100.0], 1.0);
        f.event(&mut i, 1, Phase::Up, [160.0, 100.0], 1.0);
        assert!(i.released && !i.tap);
        i.settle();

        f.event(&mut i, 1, Phase::Down, [100.0, 100.0], 1.0);
        f.event(&mut i, 2, Phase::Down, [200.0, 100.0], 1.0);
        assert!(i.pan && !i.left && !i.pressed && i.mouse == [150.0, 100.0]);
        f.event(&mut i, 2, Phase::Move, [300.0, 100.0], 1.0);
        assert!((1.15f32.powf(i.wheel) - 2.0).abs() < 1e-3, "dwa razy dalej to dwa razy wiekszy obraz");
        f.event(&mut i, 2, Phase::Up, [300.0, 100.0], 1.0);
        f.event(&mut i, 1, Phase::Up, [100.0, 100.0], 1.0);
        assert!(!i.tap && !i.released && !i.pan);
    }
}
