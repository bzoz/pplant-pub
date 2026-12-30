//! CANDU z przodu: kolektory nad zbiornikiem moderatora, cienkie rurki do kanalow i same kanaly. Miejsca podaje `header`.

use super::*;
use crate::flow::Sight;
use crate::fluid::Flow;
use crate::header::{self, FEEDER, LANES, THIN, WALL as SHELL, WIDE};

/// Pasy wody w kolektorach i rurkach: numer obrazu, os zgodna z biegiem, srednica i to, co plynie.
impl Sight<'_> {
    pub(crate) fn headers(&self, i: &Item) -> Vec<(u8, Vec<V2>, f32, Flow)> {
        if !header::has(self.plan, i) { return vec![] }
        let mut out = vec![];
        for (k, (role, n)) in [(Role::HotLeg, 1), (Role::ColdLeg, 2)].into_iter().enumerate() {
            let own = self.leg(role);
            let (mut axis, mut stem) = (header::pair(i)[k].to_vec(), header::stem(i, k).to_vec());
            // Z goracego kolektora woda wyplywa tam, gdzie jest gruba rura, a do zimnego z tej samej strony wplywa.
            let right = self.plan.plug(i, n).dir[0] > 0.0;
            if right != (k == 0) { axis.reverse() }
            if k == 0 { stem.reverse() }
            out.push((LANES[k], axis, WIDE, Flow { v: 0.5 * own.v, ..own }));
            out.push((THIN[k], stem, FEEDER, Flow { v: 0.7 * own.v, ..own }));
        }
        out
    }
}

impl Scene<'_> {
    /// Ile rzedow i kolumn kanalow ma ten rdzen.
    fn mesh(&self, core: &Item) -> [usize; 2] {
        self.check.spec.map_or([(core.size[0] / 10.0).round().clamp(6.0, 24.0) as usize, 12], |k| k.grid)
    }
    /// Czolo reaktora: rurki przed zbiornikiem, na nich kanaly, a na wierzchu kolektory. Goraca woda jest tylko w nich.
    pub(super) fn face(&mut self, i: &Item) {
        let Some(core) = self.plan.first(Core).filter(|_| header::has(self.plan, i)).cloned() else { return };
        let (gone, live) = (self.wreck().is_some() || self.blasted(), self.run.map(|r| &r.0.core));
        let mesh = self.mesh(&core);
        let stands = |x: usize, z: usize| live.is_none_or(|c| !c.molten[x * c.nz + z]);
        let mut holes = header::holes(i, &core, mesh);
        holes.retain(|&(x, z, _)| !gone && stands(x, z));
        let columns = header::columns(&header::holes(i, &core, mesh));
        let pair = header::pair(i);
        for k in 0..2 {
            for &(x, at, _) in columns.iter().filter(|c| c.0 % 2 == k) {
                // Rurka konczy sie na ostatnim kanale, ktory jeszcze jest.
                let low = holes.iter().filter(|h| h.0 == x).map(|h| h.2[1]).fold(i.at[1] - 2.0 - 5.0 * (x % 3) as f32, f32::max);
                self.feeder(i, k, at, [pair[k][0][1], low]);
            }
        }
        for &(x, z, at) in &holes { self.channel(&core, mesh, [x, z], at) }
        for k in [1, 0] { self.header(i, k) }
        if self.run.is_some_and(|r| r.0.ruptured) { self.split(i) }
        if !gone { self.fueling(i, &core, mesh) }
    }
    /// Pionowa rurka od kolektora `k` do dolnego kanalu kolumny.
    fn feeder(&mut self, i: &Item, k: usize, x: f32, [top, low]: [f32; 2]) {
        let pts = if k == 0 { [[x, low], [x, top]] } else { [[x, top], [x, low]] };
        if self.look == Look::Edit { return self.bar(pts[0], pts[1], FEEDER, if k == 0 { hex(0xC76A6E) } else { hex(0x7E95E0) }, [0.0; 4]) }
        let first = self.p.shapes.len();
        let shell = if self.real() { hex(0x59636E) } else { self.steel() };
        self.bar(pts[0], pts[1], FEEDER + 2.0, shell, if self.real() { BEHIND } else { [0.0; 4] });
        self.bar(pts[0], pts[1], FEEDER, self.hollow(), [0.0; 4]);
        let from = if k == 0 { header::stem(i, k)[1][1] - low } else { 0.0 };
        let mat = self.lane((i.id, THIN[k]), |_| from);
        let role = [Role::HotLeg, Role::ColdLeg][k];
        self.contents(&pts, FEEDER, mat.unwrap_or(self.stuff(role, [0.0; 2])), 1.0);
        if self.real() { self.aside(first) }
    }
    /// Kolektor: gruba rura zamknieta z obu stron, do ktorej dochodza rury obiegu.
    fn header(&mut self, i: &Item, k: usize) {
        let [a, b] = header::pair(i)[k];
        let half = WIDE / 2.0;
        let (outer, inner) = ([a[0], a[1] - half - SHELL, b[0], b[1] + half + SHELL], [a[0] + SHELL, a[1] - half, b[0] - SHELL, b[1] + half]);
        if self.look == Look::Edit { return self.wall(outer, 5.0, SHELL, false) }
        let first = self.p.shapes.len();
        self.cavity(outer, 5.0);
        let (l, r) = ([inner[0], a[1]], [inner[2], a[1]]);
        let role = [Role::HotLeg, Role::ColdLeg][k];
        // Obraz wody biegnie w te strone, w ktora woda plynie.
        let right = self.plan.plug(i, k + 1).dir[0] > 0.0;
        let pts = if right == (k == 0) { [l, r] } else { [r, l] };
        let own = self.lane((i.id, LANES[k]), |_| SHELL);
        let mat = own.unwrap_or(self.stuff(role, [0.0; 2]));
        self.contents(&pts, WIDE, mat, 1.0);
        if own.is_none() && mat[0] == GRADIENT { self.foam(&pts, WIDE, mat[3]) }
        if self.real() { self.aside(first) }
        self.wall(outer, 5.0, SHELL, false);
    }
    /// Kanal widziany od czola: rura cisnieniowa, a w niej wiazka paliwa.
    fn channel(&mut self, core: &Item, [nx, nz]: [usize; 2], [x, z]: [usize; 2], [cx, cy]: V2) {
        let r = (core.size[0] / nx as f32).min(core.size[1] / nz as f32) * 0.36;
        let q = r * 0.62;
        let (ring, inner) = ([cx - r, cy - r, cx + r, cy + r], [cx - q, cy - q, cx + q, cy + q]);
        let Some((p, c)) = self.run.map(|r| (r.0, &r.0.core)) else {
            self.fill(ring, r, LINE);
            return self.fill(inner, q, FIELD);
        };
        let (at, bare) = (x * nz + z, p.bare() as f32);
        let dry = c.scorched[at] || c.fuel[at] > 550.0 && bare * nz as f32 > (nz - z) as f32 - 0.5;
        let lit = ((p.power() / p.spec.rated) as f32 * c.flux[at] as f32 / 1.7).clamp(0.0, 1.0);
        self.fill(ring, r, if self.real() { hex(0x8D98A3) } else { hex(0x9FB4D6) });
        self.fill(inner, q, if dry { ember(c.fuel[at]) } else { blend(hex(0x2B3642), hex(0xF2FDFF), lit) });
    }
    /// Maszyna do wymiany paliwa podjezdza od czola i zjezdza wzdluz kolumny kanalow.
    fn fueling(&mut self, i: &Item, core: &Item, [nx, _]: [usize; 2]) {
        let Some((x, _, done)) = self.run.filter(|_| self.hall.is_none()).and_then(|r| r.0.changing) else { return };
        let b = core.bounds();
        let (cx, cy) = (b[0] + (x as f32 + 0.5) * core.size[0] / nx as f32, b[1] + done as f32 * core.size[1]);
        self.fill([cx - 2.0, i.at[1] - 14.0, cx + 2.0, i.at[1] + i.size[1] + 10.0], 1.0, hex(0x59636E));
        self.fill([cx - 13.0, cy - 13.0, cx + 13.0, cy + 13.0], 4.0, hex(0x59636E));
        self.fill([cx - 9.0, cy - 9.0, cx + 9.0, cy + 9.0], 9.0, ACCENT);
    }
    /// Rozerwany goracy kolektor: dziura u gory i wywiniete blachy.
    fn split(&mut self, i: &Item) {
        let ([x, y], _) = header::burst(i);
        let (steel, half) = (self.steel(), 17.0);
        let (dark, mat) = if self.real() { ([HOLLOW, 0.0, 0.0, 0.0], [STEEL, 0.0, 0.0, 0.0]) } else { ([0.0; 4], [0.0; 4]) };
        self.slab([x - half, y - 1.0, x + half, y + SHELL + 3.0], 0.0, self.hollow(), dark);
        for (n, s) in [(0, -1.0), (1, 1.0f32)] {
            let (root, knee) = ([x + s * (half + 3.0), y + 3.0], [x + s * (half - 1.0), y - 9.0]);
            self.bar(root, knee, 5.0, steel, mat);
            self.wedge([knee[0] - 2.5, knee[1] + 1.0], [knee[0] + 2.5, knee[1] + 1.0], [knee[0] + s * 7.0, knee[1] - 11.0 - 5.0 * n as f32], steel);
            // Pekniecie biegnie dalej po sciance.
            let mut a = [x + s * half, y + 3.0];
            for (dx, dy) in [(6.0, 4.0), (5.0, -3.0), (6.0, 5.0)] {
                let b = [a[0] + s * dx, a[1] + dy];
                self.bar(a, b, 1.8, self.hollow(), dark);
                a = b;
            }
        }
    }
}
