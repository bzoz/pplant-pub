//! Woda w podgrzewaczu i osuszaczu oraz to, co zostaje z turbiny, gdy woda dostanie sie na lopatki.

use super::*;
use crate::plant::Ruin;

/// Lustro w podgrzewaczu albo osuszaczu: zwykle nisko, a po awarii az pod sam wierzch.
pub fn brimmed(i: &Item, p: &Plant) -> f32 {
    let (low, top, part) = if i.kind == LowTurbine { (sump(i), separator(i)[1] + SKIN + 2.0, p.wet.sump) } else { (drip(i), i.at[1] + SHEATH + 5.0, p.wet.shell) };
    low + (top - low) * part as f32
}
/// Miejsce, w ktorym urwana lopatka przebila kadlub: nad ostatnim, najdluzszym stopniem.
pub fn burst_at(i: &Item) -> V2 {
    let b = casing(i);
    [if i.flip { b[0] + 0.2 * (b[2] - b[0]) } else { b[2] - 0.2 * (b[2] - b[0]) }, b[1] + 4.0]
}
/// Ktora turbine zniszczyla woda: z podgrzewacza ta, z ktorej jest upust, a z osuszacza niskoprezna.
pub fn victim(plan: &Plan, how: Ruin) -> Option<&Item> {
    let low = plan.first(LowTurbine).filter(|_| how != Ruin::Water);
    low.or(plan.first(Turbine))
}

impl Scene<'_> {
    /// Ta sama turbina, przesunieta o to, jak bardzo w tej chwili drzy.
    pub(super) fn rattled(&self, i: &Item) -> Item {
        let mut i = i.clone();
        let far = self.run.map_or(0.0, |(p, _)| ((p.tremor() - 3.0) / 15.0).clamp(0.0, 1.0)) as f32;
        if far > 0.0 { i.at[1] += 2.4 * far * (self.time * 61.0).sin() + 1.2 * far * (self.time * 97.0).sin() }
        i
    }
    /// Kadlub po awarii. Rysowany na gotowej turbinie.
    pub(super) fn ruined(&mut self, i: &Item) {
        let Some(how) = self.run.and_then(|r| r.0.wet.ruin).map(|r| r.0) else { return };
        if !victim(self.plan, how).is_some_and(|v| v.id == i.id) { return }
        let b = casing(i);
        let (iron, dull) = (hex(0xAEB9C4), if self.real() { BEHIND } else { [0.0; 4] });
        let (w, h) = (b[2] - b[0], b[3] - b[1]);
        // Polamane lopatki leza na dnie kadluba.
        for n in 0..11 {
            let u = (n as f32 * 0.618 + 0.13).fract();
            let x = b[0] + w * (0.2 + 0.68 * u);
            let tall = h * (0.24 + 0.16 * if i.flip { 1.0 - u } else { u });
            let a = 0.35 + 2.4 * (n as f32 * 0.37).fract();
            let (y, l) = (b[1] + 0.5 * h + tall, 5.0 + 5.0 * (n as f32 * 0.71).fract());
            self.bar([x - a.cos() * l, y - a.sin() * l * 0.5], [x + a.cos() * l, y + a.sin() * l * 0.5], 3.0, iron, dull);
        }
        let cy = (b[1] + b[3]) / 2.0;
        if how == Ruin::Water {
            // Zgiety wal: kreska pod katem na miejscu prostej, od srodka kadluba az za uszczelnienie.
            let (dark, d) = (self.hollow(), if i.flip { -1.0 } else { 1.0 });
            let (x0, x1) = (b[0] + 10.0, b[2] - 10.0);
            self.bar([x0, cy], [x1, cy], 10.0, dark, if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] });
            let mid = [i.center()[0] + d * 0.1 * w, cy + 0.11 * h];
            self.bar([x0, cy], mid, 8.0, hex(0xDCE6F5), dull);
            self.bar(mid, [x1, cy - 0.05 * h], 8.0, hex(0xDCE6F5), dull);
            return;
        }
        let at = burst_at(i);
        self.bar([at[0], at[1] - 6.0], [at[0], at[1] + 16.0], 0.17 * w + 12.0, self.hollow(), if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] });
        let half = 0.085 * w + 6.0;
        // Blacha odgieta na zewnatrz, poszarpana.
        for (s, k, up) in [(-1.0, 1.0, 21.0), (1.0, 1.0, 16.0), (-1.0, 0.62, 11.0), (1.0, 0.58, 13.0)] {
            self.bar([at[0] + s * half * k, at[1] + 4.0], [at[0] + s * (half * k + 9.0), at[1] - up], 4.5, hex(0x9AA5B0), dull);
        }
        // Sadza po plonacym wodorze na generatorze.
        if let Some(g) = self.plan.first(Generator).cloned() {
            let g = g.bounds();
            for n in 0..5 {
                let x = g[0] + (g[2] - g[0]) * (0.1 + 0.2 * n as f32);
                self.fill([x - 9.0, g[1] - 1.0, x + 11.0, g[1] + 12.0 + 9.0 * (n as f32 * 0.618).fract()], 5.0, alpha(hex(0x0B0D11), 0.72));
            }
        }
    }
}
