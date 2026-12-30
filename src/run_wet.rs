//! Woda na lopatkach turbiny: krople, drgania i huk, a na koncu odlamki, para z uszczelnien i plonacy wodor z generatora.

use super::*;
use crate::plant::Ruin;
use crate::scene::{burst_at, casing, victim};

/// Ile sekund na ekranie mija od rozpadu turbiny do zaplonu wodoru w generatorze.
const SPARK: f32 = 1.4;
/// Tyle sekund modelu plonie wodor, zanim go zabraknie.
pub const BURNS: f64 = 1500.0;

impl Run {
    pub(super) fn soggy(&mut self, plan: &Plan, dt: f32) {
        let (w, now, tremor) = (self.plant.wet, self.plant.time, self.plant.tremor() as f32);
        // Woda z upustu tryska z dolu miedzy lopatki.
        if let Some(t) = plan.first(Kind::Turbine).filter(|_| w.back > 0.5) {
            let (b, x) = (casing(t), t.socket(2).at[0]);
            let k = (w.back / (0.009 * self.plant.spec.steam)).min(1.0) as f32;
            let h = b[3] - b[1];
            // Kadlub zweza sie ku wlotowi pary, wiec krople gina juz troche pod jego dachem.
            let from = self.fx.count();
            self.fx.spray(Puff::Water, [x, b[3] - 0.2 * h], 9.0, [70.0 * if t.flip { -1.0 } else { 1.0 }, -2.2 * h], 90.0, 160.0 + 320.0 * k, dt);
            self.fx.confine(from, [b[0] + 6.0, b[1] + 0.26 * h, b[2] - 6.0, b[3] - 0.14 * h]);
        }
        if tremor > 4.0 {
            let hard = ((tremor - 4.0) / 14.0).min(1.0);
            // Wal bije: uderzenie za uderzeniem, coraz mocniej.
            self.motion.thud += dt * (1.1 + 1.6 * hard);
            if self.motion.thud >= 1.0 {
                self.motion.thud = 0.0;
                self.fx.shake = self.fx.shake.max(0.06 + 0.26 * hard);
                self.sounds.push((Snd::Groan, 0.12 + 0.3 * hard, 1.7 - 0.6 * hard));
                if let Some(t) = plan.first(Kind::LowTurbine).filter(|_| w.back < 0.5).or(plan.first(Kind::Turbine)).filter(|_| hard > 0.35) {
                    // Iskrzy tam, gdzie wal ociera o uszczelnienia.
                    let (b, from) = (casing(t), self.fx.count());
                    for x in [b[0], b[2]] { self.fx.burst(Puff::Spark, [x, t.center()[1]], 5.0, 150.0, 60.0, (16.0 * hard) as usize) }
                    self.fx.confine(from, [b[0] - 60.0, b[1] - 40.0, b[2] + 60.0, b[3] + 45.0]);
                }
            }
        }
        let Some((how, at)) = w.ruin else { return };
        let Some(t) = victim(plan, how) else { return };
        let b = casing(t);
        let old = self.motion.struck;
        self.motion.struck += dt;
        let ends = [[b[0] - 2.0, t.center()[1].min(b[1] + 0.5 * (b[3] - b[1]))], [b[2] + 2.0, b[1] + 0.5 * (b[3] - b[1])]];
        if old == 0.0 {
            self.news = true;
            self.fx.shake = 1.0;
            self.sounds.push((Snd::Boom, 0.75, 0.9));
            self.sounds.push((Snd::Debris, 0.9, 0.9));
            let (from, up) = if how != Ruin::Water { (burst_at(t), 620.0) } else { ([t.center()[0], b[1] + 6.0], 260.0) };
            self.fx.burst(Puff::Debris, from, 16.0, 330.0, up, if how != Ruin::Water { 110 } else { 45 });
            self.fx.burst(Puff::Spark, from, 20.0, 520.0, up, 260);
            self.fx.burst(Puff::Steam, from, 22.0, 380.0, 260.0, 420);
            if how == Ruin::Water { for e in ends { self.fx.burst(Puff::Water, e, 8.0, 260.0, 120.0, 160) } }
        }
        // Reszta pary z kadluba wychodzi tam, gdzie pusci stal.
        let left = (-self.motion.struck / 7.0).exp();
        if left > 0.03 {
            if how != Ruin::Water { self.fx.jet(Puff::Steam, burst_at(t), 12.0, [0.0, -420.0 * left], 60.0, 420.0 * left, dt) }
            else { for (n, e) in ends.into_iter().enumerate() { self.fx.jet(Puff::Steam, e, 5.0, [if n == 0 { -330.0 } else { 330.0 } * left, -40.0], 40.0, 260.0 * left, dt) } }
        }
        let Some(g) = plan.first(Kind::Generator).filter(|_| how != Ruin::Water) else { return };
        let top = [g.center()[0], g.at[1] + 6.0];
        if old < SPARK && self.motion.struck >= SPARK {
            self.news = true;
            self.fx.burst(Puff::Fire, top, 0.4 * g.size[0], 460.0, 380.0, 900);
            self.fx.burst(Puff::Smoke, top, 0.4 * g.size[0], 200.0, 220.0, 160);
            (self.fx.flash, self.fx.shake) = (0.7, self.fx.shake.max(0.7));
            self.sounds.push((Snd::Boom, 0.6, 1.3));
        }
        let fuel = (1.0 - (now - at) / BURNS).clamp(0.0, 1.0) as f32;
        if self.motion.struck > SPARK && fuel > 0.0 {
            let k = fuel.sqrt();
            self.fx.jet(Puff::Fire, top, 0.42 * g.size[0], [0.0, -170.0 * k], 50.0, 150.0 * k, dt);
            self.fx.jet(Puff::Smoke, [top[0], top[1] - 40.0], 0.3 * g.size[0], [16.0, -120.0], 30.0, 26.0 * k, dt);
        }
    }
}
