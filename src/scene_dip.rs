//! Rura powrotna w basenie reaktora szkolnego: wchodzi nad rdzeniem, schodzi na dno, a otwor u gory przerywa ssanie, gdy rura peknie.

use super::*;
use crate::flow::Sight;
use crate::fluid::{Fill, Flow};

/// Grubosc scian basenu.
const SHELL: f32 = 16.0;

/// Os rury od sciany do konca nad dnem i jej srednica.
pub fn dip(plan: &Plan, i: &Item) -> Option<(Vec<V2>, f32)> {
    if i.kind != Pool || i.fuel == Fuel::Magic { return None }
    let joined = |e: (u32, usize)| e.0 == i.id && e.1 == 1;
    let q = plan.pipes.iter().find(|q| joined(q.from) || joined(q.to))?;
    // Woda ze zbiornika wtrysku wpada wprost do basenu.
    let other = if joined(q.from) { q.to } else { q.from };
    if plan.item(other.0).is_none_or(|o| o.kind == Injection) { return None }
    let (s, b, w) = (i.socket(1), i.bounds(), pipe_width(Role::PoolIn));
    let x = s.at[0] - s.dir[0] * (SHELL + 1.3 * w);
    let low = b[3] - SHELL - 1.6 * w;
    (low > s.at[1] + 2.0 * w).then(|| (vec![[s.at[0] - s.dir[0] * SHELL, s.at[1]], [x, s.at[1]], [x, low]], w))
}

impl Sight<'_> {
    /// Co jest w rurze w basenie: to samo, co w tej za sciana, a gdy nic nie plynie, woda do lustra basenu.
    pub(crate) fn dipped(&self, i: &Item) -> Option<(Vec<V2>, f32, Flow)> {
        let (pts, w) = dip(self.plan, i)?;
        let own = |e: (u32, usize)| e == (i.id, 1);
        let f = self.flow(self.plan.pipes.iter().find(|q| own(q.from) || own(q.to))?.id);
        let y = self.level((i.id, 1));
        let runs = f.v > 1.0 && !matches!(f.fill, Fill::Torn { .. });
        let fill = if runs { Fill::Full } else { Fill::Ends { at: [y, y], held: [false; 2] } };
        Some((pts, w, Flow { v: if runs { f.v } else { 0.0 }, fill, ..f }))
    }
}

impl Scene<'_> {
    pub(super) fn downcomer(&mut self, i: &Item) {
        let Some((pts, w)) = dip(self.plan, i) else { return };
        let own = self.lane((i.id, 1), |_| 0.0);
        self.tube(&pts, w, own.unwrap_or(self.stuff(Role::PoolIn, [0.0; 2])), 1.0);
        // Otwor na wierzchu poziomego odcinka.
        let (x, y) = ((pts[0][0] + pts[1][0]) / 2.0, pts[0][1] - w / 2.0);
        if self.look == Look::Edit { return self.fill([x - 2.5, y - 4.0, x + 2.5, y + 2.0], 0.0, LINE) }
        let c = if self.real() { hex(0x0A1418) } else { hex(0x1C4F8C) };
        self.fill([x - 3.0, y - 4.0, x + 3.0, y + 1.0], 0.0, c);
    }
}
