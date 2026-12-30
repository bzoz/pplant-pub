//! Okret tuz pod powierzchnia: niebo nad lustrem wody i fale. Maszt nad kioskiem siega wtedy powietrza.

use super::*;
use crate::wreck::Wreck;

/// Glebsze lustro wody i tak nie zmiesciloby sie na ekranie.
const SEEN: f64 = 60.0;

impl Scene<'_> {
    /// Wysokosc lustra morza na rysunku, gdy okret jest blisko niego.
    pub fn waterline(&self) -> Option<f32> {
        let (p, m) = self.run.filter(|r| r.0.spec.ship && r.0.depth < SEEN)?;
        Wreck::any(self.plan, p, &m).map(|w| w.mark(p.depth as f32, 0.0))
    }
    /// Na schemacie niebo i fale sa ksztaltami. W widoku realistycznym maluje je tlo morza.
    pub(super) fn surface(&mut self) {
        let Some(top) = self.waterline().filter(|_| !self.real()) else { return };
        let (Some(h), Some((_, m))) = (self.plan.hull, self.run) else { return };
        let k = (h[3] - h[1]) / 720.0;
        let (from, to, step) = (h[0] - 9000.0 * k, h[2] + 9000.0 * k, 60.0 * k);
        self.plate([from, top - 6000.0 * k, to, top - 8.0 * k], 0.0, hex(0x2A4A6B));
        // Grzbiety fal zostaja w tyle razem z morzem.
        let drift = m.sail.rem_euclid(8.0 * step);
        for n in 0..((to - from) / step) as i32 {
            let x = from + n as f32 * step + drift;
            let y = top - 8.0 * k + 7.0 * k * (n as f32 * std::f32::consts::FRAC_PI_4).sin();
            self.plate([x, y - 9.0 * k, x + step + 1.0, y + 9.0 * k], 0.0, hex(0x9CCBE0));
        }
    }
}
