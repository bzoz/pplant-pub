//! RBMK w przekroju: suchy grafit w betonowym szybie, w nim kanaly z woda, z boku walczak i pompa, pod spodem basen.
//! Gdzie co lezy, mowi `rbmk::Body`; co w tym plynie, liczy `Sight::reed`.

use super::ruin::FLIGHT;
use super::*;
use crate::rbmk::{reeds, Body, Part, Reed, BEND, DECK, MAIN, RIM, ROOF, SIDE, SKIN, TUBE, WALL};

/// Skad dokad siega grafitowa koncowka preta ponizej jego konca, wzgledem wysokosci rdzenia: 4,5 m dlugosci i 1,25 m odstepu.
const TIP: [f32; 2] = [0.18, 0.82];

impl Scene<'_> {
    fn edit(&self) -> bool {
        self.look == Look::Edit
    }
    /// Beton albo wypelnienie oslony.
    fn mass(&mut self, b: [f32; 4], col: [u32; 2]) {
        if b[2] <= b[0] || b[3] <= b[1] { return }
        if self.edit() {
            self.fill(b, 0.0, hex(0x2A5DB4));
            self.block(b, 0.0, 1.4 * self.ui / self.zoom, 0.0, alpha(LINE, 0.8), [0.0; 4], [0.0; 2]);
        } else { self.slab(b, 0.0, hex(col[self.real() as usize]), [STONE, 0.0, 0.0, 0.0]) }
    }
    fn concrete(&mut self, b: [f32; 4]) {
        self.mass(b, [0x7587A8, 0xA2A29A]);
    }
    /// Wnetrze pomieszczenia.
    fn room(&mut self, b: [f32; 4]) {
        if self.edit() { return }
        self.slab(b, 0.0, if self.real() { [1.0; 4] } else { hex(0x0E1C39) }, if self.real() { [HOLLOW, 1.0, 0.0, 0.0] } else { [0.0; 4] });
    }
    fn metal(&self) -> [f32; 4] {
        if self.real() { [STEEL, 0.0, 0.0, 0.0] } else { [0.0; 4] }
    }
    /// Stalowe plyty nad grafitem i pod nim.
    fn plate_col(&self) -> Col {
        if self.edit() { hex(0x2A5DB4) } else { blend(self.steel(), hex(0xC9A36B), 0.35) }
    }
    /// Kolumna rdzenia w modelu, ktorej odpowiada narysowany kanal, i odwrotnie.
    pub(super) fn stack_of(&self, core: &Item, col: usize, n: usize) -> f32 {
        let m = (core.size[0] / 33.0).round().max(3.0);
        let k = ((col as f32 + 0.5) / n.max(1) as f32 * m).floor().min(m - 1.0);
        core.at[0] + (k + 0.5) * core.size[0] / m
    }

    /// Cienka rura w srodku reaktora z tym, co w niej plynie.
    fn reed(&mut self, id: u32, r: &Reed, wall: f32) {
        let own = self.lane((id, r.key), |_| 0.0);
        let mat = own.unwrap_or(match self.run {
            Some((p, m)) if !matches!(r.part, Part::Dump(_)) => { let t = warmth(p.water_t()); [GRADIENT, t, t, m.primary] }
            _ => [0.0; 4],
        });
        let first = self.p.shapes.len();
        let steel = match self.look { Look::Edit => LINE, Look::Blocks => hex(0x8FA3C4), Look::Real => hex(0x9FABB6) };
        let dark = if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        self.ribbon(&r.pts, r.w, r.w + 2.0 * wall, steel, if self.real() { BEHIND } else { [0.0; 4] });
        self.ribbon(&r.pts, r.w, r.w, self.hollow(), dark);
        self.contents(&r.pts, r.w, mat, 1.0);
        if self.real() { self.aside(first) }
    }

    /// To, co lezy za rdzeniem: pomieszczenia, dolna plyta i basen.
    pub(super) fn unit4(&mut self, i: &Item) {
        let Some(b) = Body::of(i) else { return };
        let (c, pool) = (i.bounds(), b.pool());
        let (x0, x1) = (b.x(0.0).min(b.x(SIDE)), b.x(0.0).max(b.x(SIDE)));
        self.room([c[0], c[1], c[2], pool[1]]);
        self.room([x0, b.top - ROOF, x1, pool[1]]);
        self.room(pool);
        // Woda w basenie pod reaktorem.
        let bath = [pool[0] + WALL, b.brim(), pool[2] - WALL, pool[3] - DECK];
        if let Some((mat, at)) = self.vat(crate::flow::BATH - i.id) {
            self.block([bath[0], bath[1] - 18.0, bath[2], bath[3]], 0.0, 0.0, 0.0, [1.0; 4], mat, at);
        } else if self.run.is_some() {
            self.slab(bath, 0.0, [1.0; 4], [WATER, 0.1, 0.0, 0.0]);
        } else { self.dashed([bath[0], bath[1]], [bath[2], bath[1]], LINE) }
        // Oslona boczna: stal, piasek i woda wokol grafitu.
        if let Some(core) = crate::rbmk::plan_core(self.plan, i).cloned() {
            let g = core.bounds();
            for s in [[c[0] + WALL, g[1] - RIM, g[0] - RIM - 3.0, c[3]], [g[2] + RIM + 3.0, g[1] - RIM, c[2] - WALL, c[3]]] { self.mass(s, [0x35476A, 0x6E6A60]) }
        }
    }

    /// Dolna plyta: po wybuchu lezy nizej i krzywo.
    fn sole(&mut self, i: &Item, core: &Item) {
        let (c, g) = (i.bounds(), core.bounds());
        let (y0, y1) = (g[3] + RIM + 2.0, (g[3] + RIM + 34.0).min(c[3].max(g[3] + RIM + 14.0)));
        let (col, mat, m) = (self.plate_col(), self.metal(), (y0 + y1) / 2.0);
        let (a, z) = ([c[0] + WALL, m], [c[2] - WALL, m]);
        if self.edit() { self.plate([a[0], y0, z[0], y1], 0.0, col) } else if self.wreck().is_some() {
            self.bar([a[0] + 3.0, a[1] + 34.0], [z[0] - 3.0, z[1] + 16.0], y1 - y0, col, mat);
        } else { self.bar(a, z, y1 - y0, col, mat) }
    }

    /// Gruz po rdzeniu, a w RBMK pod nim zapadnieta dolna plyta.
    pub(super) fn grave(&mut self, i: &Item) {
        if let Some(h) = self.plan.items.iter().find(|h| h.drum && i.within(h)).cloned() { self.sole(&h, i) }
        self.rubble(i)
    }
    /// Grafit z kanalami, paliwo i prety.
    pub(super) fn pile(&mut self, i: &Item, home: &Item) {
        let Some(b) = Body::of(home) else { return };
        self.sole(home, i);
        let (c, real, edit) = (i.bounds(), self.real(), self.edit());
        let (h, (xs, step)) = (i.size[1], b.stacks(i));
        let load = self.run.map_or(0.0, |(p, _)| (p.power() / p.spec.rated) as f32);
        let g = [c[0] - RIM, c[1] - RIM, c[2] + RIM, c[3] + RIM];
        // Grafit pracuje w 600-700 stopniach, wiec na schemacie lekko cieplej wyglada, gdy reaktor grzeje.
        let col = if edit { hex(0x1E4A9A) } else { blend(hex(0x39404C), hex(0x5C4540), 0.55 * load.clamp(0.0, 1.0)) };
        self.slab([g[0] - 3.0, g[1] - 1.5, g[2] + 3.0, g[3] + 1.5], 0.0, self.steel(), if real { BEHIND } else { [0.0; 4] });
        self.slab(g, 0.0, col, if real { [GRAPHITE, 0.0, 0.0, 0.0] } else { [0.0; 4] });
        if !real {
            // Kazdy kanal idzie przez wlasna kolumne blokow.
            let seam = alpha(if edit { LINE } else { hex(0x0B1020) }, if edit { 0.35 } else { 0.55 });
            for k in 1..xs.len() { let x = c[0] + k as f32 * step; self.thin([x, g[1]], [x, g[3]], seam) }
            let rows = ((g[3] - g[1]) / 24.0).round().max(1.0);
            for k in 1..rows as usize {
                let y = g[1] + k as f32 * (g[3] - g[1]) / rows;
                self.thin([g[0], y], [g[2], y], seam);
            }
        }
        let all = reeds(self.plan, home);
        for r in all.iter().filter(|r| matches!(r.part, Part::Tube(_))) { self.reed(home.id, r, if real { 2.2 } else { 1.8 }) }
        let (core, n) = (self.run.map(|r| &r.0.core), self.check.spec.map_or(18, |k| k.grid[0]));
        let bare = self.run.map_or(0.0, |r| r.0.bare() as f32);
        for (k, &x) in xs.iter().enumerate() {
            let w = 0.24 * TUBE;
            let Some(core) = core else {
                self.fill([x - w, c[1], x + w, c[3]], 0.0, LINE);
                continue;
            };
            let col = ((k as f32 + 0.5) / xs.len() as f32 * core.nx as f32) as usize;
            let (cold, hot, nz) = (if real { hex(0x566470) } else { hex(0x5B7096) }, if real { hex(0xC9F0FF) } else { hex(0xF2FDFF) }, core.nz);
            let tall = h / nz as f32;
            for z in 0..nz {
                let at = col * nz + z;
                if core.molten[at] { continue }
                let y = c[3] - z as f32 * tall;
                let dry = core.scorched[at] || bare * nz as f32 > (nz - z) as f32 - 0.5;
                let lit = (load * core.flux[at] as f32 / 1.7).clamp(0.0, 1.0);
                let cell = [x - w, y - tall - 0.3, x + w, y];
                if real {
                    self.slab(cell, 0.0, [1.0; 4], [FUEL, if dry { core.fuel[at] as f32 } else { 0.0 }, if dry { 0.0 } else { lit }, 0.0]);
                } else { self.fill(cell, 0.0, if dry && core.fuel[at] > 550.0 { ember(core.fuel[at]) } else { blend(cold, hot, lit) }) }
            }
        }
        // Prety miedzy kanalami z paliwem: wchodza od gory, a pod kazdym wisi grafitowa koncowka.
        let own = |k: usize| (((k + 1) as f32 / xs.len() as f32 * n as f32).round() as usize).saturating_sub(1);
        let pulled = core.and_then(|c| c.pulled).map(|p| (0..xs.len() - 1).min_by_key(|k| own(*k).abs_diff(p)).unwrap());
        for k in 0..xs.len() - 1 {
            let x = c[0] + (k + 1) as f32 * step;
            let out = pulled == Some(k);
            let len = h * core.map_or(0.45, |c| if out { 0.0 } else { c.depth.get(own(k)).copied().unwrap_or(0.0) as f32 });
            let (dark, slim) = (if real { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] }, if real { BEHIND } else { [0.0; 4] });
            self.slab([x - 4.4, g[1], x + 4.4, g[3]], 0.0, if edit { LINE } else { self.steel() }, slim);
            self.slab([x - 3.0, g[1], x + 3.0, g[3]], 0.0, if real { self.hollow() } else if edit { FIELD } else { hex(0x143056) }, dark);
            if !i.blunt {
                let (t0, t1) = ((c[1] + len + TIP[0] * h).min(g[3]), (c[1] + len + TIP[1] * h).min(g[3]));
                if t0 < g[3] {
                    self.slab([x - 0.7, c[1] + len, x + 0.7, t0], 0.0, self.steel(), slim);
                    self.slab([x - 2.6, t0, x + 2.6, t1], 0.5, if edit { alpha(LINE, 0.5) } else if real { hex(0x7E858F) } else { hex(0x99A2B4) }, if real { [GRAPHITE, 0.0, 0.0, 0.0] } else { [0.0; 4] });
                }
            }
            let c0 = if out { hex(0xFF5A4F) } else if real { hex(0xD8B24A) } else { ACCENT };
            // Gdy plyta poleciala, zabrala ze soba ciegna pretow.
            let hung = if self.run.is_some_and(|r| r.0.lid[0] > 0.02) { g[1] - 6.0 } else { b.top + DECK };
            self.slab([x - 1.1, hung, x + 1.1, c[1] + len], 0.0, if real { hex(0x59636E) } else { alpha(c0, 0.45) }, slim);
            self.slab([x - 2.6, (c[1] + len - h).max(hung.max(g[1] - 34.0)), x + 2.6, c[1] + len], 0.5, c0, if real { [ROD, self.at([0.0, c[1] + len])[1], 0.0, 0.0] } else { [0.0; 4] });
        }
    }

    /// Sciany szybu, stropy i podloga hali nad reaktorem.
    pub(super) fn bunker(&mut self, i: &Item) {
        let Some(b) = Body::of(i) else { return };
        let (c, pool, low) = (i.bounds(), b.pool(), b.foot + crate::rbmk::DOWN);
        let gone = self.wreck().is_some();
        let torn = if gone { self.torn(i) } else { c[1] };
        let wall = |b: &Body, u: f32, w: f32, y0: f32, y1: f32| { let (p, q) = (b.x(u), b.x(u + w)); [p.min(q), y0, p.max(q), y1] };
        let far = -(c[2] - c[0]);
        // Szyb: sciana daleka od walczaka schodzi az do dna basenu.
        self.concrete(wall(&b, far, WALL, torn, low));
        self.concrete(wall(&b, -WALL, WALL, if gone { torn } else { b.top - ROOF }, pool[1]));
        self.concrete(wall(&b, SIDE - 12.0, 12.0, b.top - ROOF, low));
        // Walczak ma wlasne szczelne pomieszczenie. Wybuch zrywa z niego pol dachu.
        let left = if gone { 0.56 * SIDE } else { 0.0 };
        self.concrete(wall(&b, left, SIDE - left, b.top - ROOF, b.top - ROOF + DECK));
        if gone {
            let (y, col) = (b.top - ROOF + DECK / 2.0, if self.real() { hex(0xA2A29A) } else { hex(0x7587A8) });
            self.bar([b.x(left + 3.0), y], [b.x(left - 24.0), y + 15.0], DECK, col, [STONE, 0.0, 0.0, 0.0]);
            for d in [-2.0, 2.0] { self.bar([b.x(left - 20.0), y + 12.0 + d], [b.x(left - 40.0), y + 21.0 + 3.0 * d], 1.8, hex(0x6A4A38), self.metal()) }
        }
        // Strop pod walczakiem, nad basenem i dno.
        self.concrete(wall(&b, 0.0, SIDE, b.top + 68.0, b.top + 68.0 + DECK));
        self.concrete([pool[0], pool[1] - DECK, pool[2], pool[1]]);
        self.concrete([pool[0], low - DECK, pool[2], low]);
        // Stopione paliwo przepala strop i splywa do basenu.
        if self.run.is_some_and(|r| r.0.fallen) {
            let m = i.center()[0];
            self.slab([m - 17.0, pool[1] - DECK - 0.5, m + 17.0, pool[1] + 0.5], 0.0, self.hollow(), if self.real() { [HOLLOW, 0.0, 0.0, 0.0] } else { [0.0; 4] });
        }
        if gone { return self.jagged(i, torn) }
        // Podloga hali: z klockow, pod kazdym konczy sie jeden kanal.
        if self.run.is_some_and(|r| r.0.lid[0] > 0.02) { return self.burst_floor(c) }
        self.concrete([c[0], c[1], c[2], c[1] + DECK]);
        if self.edit() { return }
        if let Some(core) = crate::rbmk::plan_core(self.plan, i) {
            let (xs, step) = b.stacks(core);
            for (k, x) in xs.iter().enumerate() {
                self.slab([x - 7.0, c[1] - 3.0, x + 7.0, c[1] + 3.0], 1.5, self.steel(), self.metal());
                // Naped preta.
                if k > 0 { let x = x - step / 2.0; self.slab([x - 3.5, c[1] - 7.0, x + 3.5, c[1] + 3.0], 1.0, if self.real() { hex(0xD8B24A) } else { ACCENT }, self.metal()) }
            }
        }
    }
    /// Podloga hali przebita od dolu: zostaly kawalki przy scianach, a klocki leza obok, rozrzucone.
    fn burst_floor(&mut self, c: [f32; 4]) {
        let (real, w, y) = (self.real(), c[2] - c[0], c[1] + DECK / 2.0);
        let col = if real { hex(0xA2A29A) } else { hex(0x7587A8) };
        for (x, s) in [(c[0], 1.0f32), (c[2], -1.0)] {
            self.concrete([x.min(x + s * 0.14 * w), c[1], x.max(x + s * 0.14 * w), c[1] + DECK]);
            self.bar([x + s * 0.14 * w, y], [x + s * 0.21 * w, y - 12.0], DECK, col, [STONE, 0.0, 0.0, 0.0]);
        }
        for (u, up, a) in [(0.05, 8.0, 0.2f32), (0.11, 9.0, -0.5), (0.9, 8.0, 0.1), (0.96, 10.0, 0.9)] {
            let (q, d) = ([c[0] + u * w, c[1] - up], [7.0 * a.cos(), 7.0 * a.sin()]);
            self.bar([q[0] - d[0], q[1] - d[1]], [q[0] + d[0], q[1] + d[1]], 6.0, self.steel(), self.metal());
        }
    }
    /// Gorna plyta, w Rosji nazywana Jelena: po pierwszym wybuchu unosi sie i zrywa rurki, a po drugim obraca sie w powietrzu
    /// i spada na sztorc do szybu. Tak stoi do dzis, pochylona o jakies 15 stopni.
    pub(super) fn elena(&mut self, i: &Item) {
        let Some(v) = self.plan.items.iter().find(|v| v.drum).cloned() else { return };
        let b = Body::of(&v).unwrap();
        let (mut c, mut tilt) = (i.center(), 0.0);
        if let Some((p, m)) = self.run {
            // Nad plyta jest tylko przestrzen z rurkami, wiec przy malym skoku zatrzymuje ja resztka podlogi.
            let up = ((p.lid[0] as f32 * self.plan.unit).min(i.size[1] * 12.0)).max(m.tilt.sin() * i.size[0] * 0.2);
            tilt = 0.45 * m.tilt;
            c[1] -= up;
            if let Some(t) = self.wreck() {
                let s = (t / FLIGHT).min(1.0);
                let (from, to) = (c, [v.center()[0] - 24.0 * b.s, self.torn(&v) + 30.0]);
                // Na sztorc, gora ku walczakowi albo od niego: zawsze o jeden obrot i cwierc dalej.
                let turn = std::f32::consts::TAU + b.s * (std::f32::consts::FRAC_PI_2 - 0.26);
                c = [from[0] + (to[0] - from[0]) * s, from[1] + (to[1] - from[1]) * s - 2300.0 * s * (1.0 - s)];
                tilt += (turn - tilt) * s;
            }
        }
        if self.edit() { return self.wall(i.bounds(), 4.0, 6.0, false) }
        let (along, up) = ([tilt.cos(), -tilt.sin()], [-tilt.sin(), -tilt.cos()]);
        let at = |u: f32, h: f32| [c[0] + along[0] * u + up[0] * h, c[1] + along[1] * u + up[1] * h];
        let (half, thick) = (i.size[0] / 2.0, i.size[1] / 2.0);
        let (torn, mat) = (self.run.is_some_and(|r| r.0.lid[0] > 0.02), if self.real() { BEHIND } else { [0.0; 4] });
        if let Some(core) = crate::rbmk::plan_core(self.plan, &v).filter(|_| torn) {
            // Urwane rurki sterczace z plyty jak wlosy, a od spodu resztki kanalow.
            let pipe = if self.real() { hex(0x9FABB6) } else { hex(0x8FA3C4) };
            for (k, x) in b.stacks(core).0.iter().enumerate() {
                let (u, r) = (x - i.center()[0], (k as f32 * 0.618 + 0.31).fract());
                for (n, d) in [(0.0, 0.0), (1.0, 11.0)] {
                    let long = 13.0 + 17.0 * (r + 0.41 * n).fract();
                    let (a, knee) = (at(u + d, thick - 2.0), at(u + d, thick + long));
                    self.bar(a, knee, 4.4, pipe, mat);
                    self.bar(knee, at(u + d + 22.0 * (r - 0.5 + 0.3 * n), thick + long + 8.0), 4.0, pipe, mat);
                }
                self.bar(at(u, 2.0 - thick), at(u + 5.0 * (r - 0.5), -thick - 7.0 - 14.0 * r), 6.0, pipe, mat);
            }
        }
        self.bar(at(-half, 0.0), at(half, 0.0), i.size[1], self.plate_col(), self.metal());
        if self.real() && !torn { return }
        // Stalowe obrzeze i zebra: widac, ze to jedna gruba plyta.
        let edge = blend(self.plate_col(), hex(0x20242C), 0.45);
        for h in [thick - 3.0, 3.0 - thick] { self.bar(at(-half, h), at(half, h), 3.0, edge, mat) }
        for u in [1.5 - half, half - 1.5] { self.bar(at(u, -thick), at(u, thick), 3.0, edge, mat) }
    }
    /// Poszarpane brzegi scian szybu po wybuchu.
    fn jagged(&mut self, i: &Item, y: f32) {
        let (c, real) = (i.bounds(), self.real());
        let col = if real { hex(0xA2A29A) } else { hex(0x7587A8) };
        let iron = if real { [STEEL, 0.0, 0.0, 0.0] } else { [0.0; 4] };
        for (x, s) in [(c[0], -1.0f32), (c[2] - WALL, 1.0)] {
            for (n, (up, w)) in [(16.0, 0.8), (27.0, 0.5), (35.0, 0.25)].into_iter().enumerate() {
                let left = if s > 0.0 { x + WALL * (1.0 - w) } else { x };
                self.slab([left, y - up, left + WALL * w, y + 1.0], 0.0, col, [STONE, 0.0, 0.0, 0.0]);
                let from = [x + WALL * (0.25 + 0.25 * n as f32), y - 6.0 * n as f32];
                let mid = [from[0] + s * (6.0 + 3.0 * n as f32), from[1] - 26.0];
                self.bar(from, mid, 2.0, hex(0x6A4A38), iron);
                self.bar(mid, [mid[0] + s * 13.0, mid[1] - 4.0 + 9.0 * n as f32], 1.8, hex(0x6A4A38), iron);
            }
        }
    }

    /// Rury reaktora, walczak i pompa: leza na wierzchu, bo przechodza przez plyty i stropy.
    pub(super) fn piping(&mut self, i: &Item) {
        let Some(b) = Body::of(i) else { return };
        let (all, real) = (reeds(self.plan, i), self.real());
        let broken = self.wreck().is_some() || self.run.is_some_and(|r| r.0.lid[0] > 0.02);
        let gone = self.wreck().is_some();
        for r in &all {
            match r.part {
                Part::Foot(_) if gone => continue,
                // Kolektor zmiazdzyla dolna plyta: zostal kawalek przy pompie.
                Part::Main if gone => {
                    let cut = Reed { key: r.key, part: r.part, w: r.w, pts: vec![r.pts[0], r.pts[1], [b.x(-WALL - 8.0), r.pts[1][1]]] };
                    self.reed(i.id, &cut, 2.4);
                }
                Part::Head(_) if broken => self.severed(&b, r),
                Part::Tube(_) => continue,
                Part::Foot(_) | Part::Head(_) => self.reed(i.id, r, 1.2),
                _ => self.reed(i.id, r, if r.w > MAIN { 3.0 } else { 2.4 }),
            }
        }
        self.dump_valve(&b);
        self.main_pump(&b, i.id);
        let d = b.drum();
        // Walczak lezy na dwoch siodlach.
        for u in [48.0, 110.0] { let x = b.x(u); self.slab([x - 9.0, d[3] - 5.0, x + 9.0, b.top + 69.0], 0.0, self.steel(), self.metal()) }
        // Krociec wody zasilajacej. Rura gracza dochodzi do sciany pomieszczenia.
        let feed = i.socket(2).at;
        if self.edit() {
            let nozzle = [feed, [b.x(150.0), feed[1]]];
            self.ribbon(&nozzle, 16.0, 19.0, LINE, [0.0; 4]);
            self.ribbon(&nozzle, 16.0, 16.0, FIELD, [0.0; 4]);
        }
        self.cavity(d, BEND);
        let inner = [d[0] + SKIN, d[1] + SKIN, d[2] - SKIN, d[3] - SKIN];
        if !self.fluid(i.id, inner, BEND - SKIN) {
            if let Some((p, _)) = self.run {
                let (y, t) = (surface(self.plan, i, p), warmth(p.water_t()));
                self.block(inner, BEND - SKIN, 0.0, 0.0, [1.0; 4], [STEAM, if p.pressure() < 2.0 { 0.2 } else { 1.0 }, 0.0, 0.0], [0.0; 2]);
                if y < inner[3] { self.block(inner, BEND - SKIN, 0.0, y, [1.0; 4], [BOIL, 0.05, t, 0.0], [y, d[3]]) }
            } else { let y = (d[1] + d[3]) / 2.0; self.dashed([inner[0], y], [inner[2], y], LINE) }
        }
        self.wall(d, BEND, SKIN, false);
        if real {
            // Spawane pasy plaszcza.
            for u in [58.0, 94.0, 130.0] { let x = b.x(u); self.slab([x - 1.5, d[1] - 1.0, x + 1.5, d[1] + SKIN], 0.0, hex(0x6E7A86), BEHIND); self.slab([x - 1.5, d[3] - SKIN, x + 1.5, d[3] + 1.0], 0.0, hex(0x6E7A86), BEHIND) }
        }
        if let (true, Some((_, m))) = (self.run.is_some_and(|r| r.0.ruptured), self.run) {
            let (s, y) = m.rift.unwrap_or((b.s, (d[1] + d[3]) / 2.0));
            self.rip(if s > 0.0 { d[2] } else { d[0] }, y, s);
        }
    }

    /// Urwana rurka: kawalek przy walczaku i kawalek nad kanalem.
    fn severed(&mut self, b: &Body, r: &Reed) {
        let [a, mid, end] = [r.pts[0], r.pts[1], r.pts[2]];
        let steel = if self.real() { hex(0x9FABB6) } else { hex(0x8FA3C4) };
        let (mat, k) = (if self.real() { BEHIND } else { [0.0; 4] }, (mid[1] * 0.37).fract());
        // Przy walczaku kazda jest inaczej dluga i zagieta.
        let from = [end[0] - b.s * (13.0 + 12.0 * k), end[1] - 5.0 * (k - 0.6)];
        self.bar(end, from, 5.4, steel, mat);
        self.bar(from, [from[0] - b.s * 9.0, from[1] + 13.0 * (k - 0.3)], 4.6, steel, mat);
        if self.wreck().is_some() { return }
        let top = [a[0], a[1] - 10.0];
        self.bar(a, top, 5.4, steel, mat);
        self.bar(top, [top[0] + 14.0 * (k - 0.5), top[1] - 9.0], 4.6, steel, mat);
    }

    /// Zawor bezpieczenstwa na rurze do basenu: ze sprezyna, jak kazdy inny.
    fn dump_valve(&mut self, b: &Body) {
        let (c, open) = (b.valve(), self.run.map_or(0.0, |r| r.0.relief as f32).clamp(0.0, 1.0));
        let (s, z, first) = (1.8 * self.ui, self.zoom, self.p.shapes.len());
        if self.real() {
            let steel = self.metal();
            self.bar([c[0], c[1] - 13.0], [c[0], c[1] + 13.0], 20.0, self.steel(), steel);
            for d in [-13.0, 13.0] { self.bar([c[0], c[1] + d - 2.0], [c[0], c[1] + d + 2.0], 26.0, hex(0x9AA5B0), steel) }
            let n = -b.s;
            self.bar([c[0] + n * 9.0, c[1]], [c[0] + n * (27.0 - 6.0 * open), c[1]], 11.0, [1.0; 4], [COPPER, 0.0, 0.0, 0.0]);
            self.bar([c[0] + n * (27.0 - 6.0 * open), c[1]], [c[0] + n * (31.0 - 6.0 * open), c[1]], 17.0, self.steel(), steel);
            let col = if open > 0.05 { hex(0x5CFF8A) } else { hex(0xFF4A3A) };
            self.lamp([c[0] + n * 14.0 - 2.0, c[1] - 12.0, c[0] + n * 14.0 + 2.0, c[1] - 8.0], col, if open > 0.05 { 3.0 } else { 1.6 });
            return self.aside(first);
        }
        let q = self.at(c);
        let pt = |a: f32, u: f32| [q[0] + u * z, q[1] + a * z];
        let (l, h) = (13.0, 11.0);
        let body = if self.edit() { FIELD } else { hex(0x13244A) };
        let shade = if self.run.is_some() { blend(hex(0x4A5A7A), ACCENT, open) } else { body };
        for d in [-l, l] {
            self.p.tri(pt(d, h), pt(d, -h), pt(0.0, 0.0), 0.0, shade);
            self.p.tri(pt(d, h), pt(d, -h), pt(0.0, 0.0), s, LINE);
        }
        self.p.line(pt(0.0, 0.0), pt(0.0, -b.s * 1.5 * h), s, LINE);
        for k in 0..3 { let u = -b.s * h * (0.7 + 0.3 * k as f32); self.p.line(pt(-5.0, u), pt(5.0, u), s, LINE) }
    }

    /// Glowna pompa obiegowa: korpus przy dnie, a nad nim wysoki silnik z kolem zamachowym, dzieki ktoremu po zaniku pradu
    /// pompa jeszcze chwile tloczy wode.
    fn main_pump(&mut self, b: &Body, id: u32) {
        let (c, r, real) = (b.pump(), 23.0, self.real());
        let on = self.run.map_or(1.0, |(p, m)| p.pumps.iter().position(|x| x.id == id).map_or(p.recirc as f32, |n| m.spins[n % 12]));
        let turn = self.run.map_or(0.0, |(p, m)| p.pumps.iter().position(|x| x.id == id).map_or(m.primary / 14.0, |n| m.wheels[n % 12]));
        let (top, first) = ((c[1] - r - 84.0).max(b.top + 82.0), self.p.shapes.len());
        let (steel, blue) = (self.steel(), if real { hex(0x3E5B78) } else if self.edit() { hex(0x2A5DB4) } else { hex(0x3D5C94) });
        self.slab([c[0] - 4.0, c[1] - r - 16.0, c[0] + 4.0, c[1] - r + 4.0], 0.0, steel, self.metal());
        self.plate_box([c[0] - 17.0, top, c[0] + 17.0, c[1] - r - 20.0], 4.0, blue);
        self.plate_box([c[0] - 23.0, c[1] - r - 22.0, c[0] + 23.0, c[1] - r - 12.0], 2.0, steel);
        if !self.edit() {
            let n = ((c[1] - r - 26.0 - top) / 8.0) as usize;
            for k in 0..n { let y = top + 6.0 + 8.0 * k as f32; self.slab([c[0] - 14.0, y, c[0] + 14.0, y + 2.0], 0.0, blend(blue, hex(0x0A1020), 0.5), if real { BEHIND } else { [0.0; 4] }) }
        }
        let q = self.at(c);
        if real {
            let ring = |s: &mut Self, r: f32, col: Col, mat: [f32; 4]| { let q = s.at(c); s.p.push(Shape { ab: [q[0], q[1], q[0], q[1]], geo: [7.0, r * s.zoom, 0.0, 0.0], col, alt: [0.0; 4], mat }) };
            ring(self, r, steel, [STEEL, 0.0, 0.0, 0.0]);
            let (wet, warm) = self.fluid.and_then(|f| f.lanes.get(&(id, 3))).map_or((1.0, 0.6), |l| l.strip.end(true));
            ring(self, r - 5.0, [1.0; 4], [WHEEL, turn, wet, warm]);
            self.lamp([c[0] - 2.5, top + 1.0, c[0] + 2.5, top + 5.0], if on > 0.5 { hex(0x5CFF8A) } else { hex(0xFF4A3A) }, if on > 0.5 { 3.0 } else { 1.6 });
            return self.aside(first);
        }
        let z = self.zoom;
        self.p.disc(q[0], q[1], r * z, if self.edit() { FIELD } else { hex(0x13244A) });
        self.p.ring(q[0], q[1], r * z, 1.8 * self.ui, LINE);
        // Tloczy w dol, do kolektora pod reaktorem.
        let k = r * 0.6 * z;
        self.p.tri([q[0], q[1] + k], [q[0] - 0.85 * k, q[1] - 0.6 * k], [q[0] + 0.85 * k, q[1] - 0.6 * k], 0.0, blend(hex(0x4A5A7A), ACCENT, on.clamp(0.0, 1.0)));
    }
    /// Podpisy czesci reaktora.
    pub(super) fn part_labels(&mut self) -> Vec<Label> {
        let Some(b) = self.plan.items.iter().find_map(Body::of) else { return vec![] };
        let col = if self.edit() { alpha(LINE, 0.8) } else { hex(0xA9B8D3) };
        let (drum, pool) = (b.drum(), b.pool());
        let name = crate::tr::tr("Walczak");
        let wide = self.p.width(name, 17.0 * self.ui, Weight::Medium);
        // Nad walczakiem wychodzi rura z para, wiec podpis konczy sie przed nia albo zaczyna za nia.
        let q = self.at([b.x(42.0), b.top - ROOF - 36.0]);
        let mut all = vec![Label { kind: None, text: name, at: [if b.s > 0.0 { q[0] - wide } else { q[0] }, q[1]], body: self.frame(drum), col }];
        // W basenie miesci sie tylko tam, gdzie widac go z bliska.
        if (b.brim() - pool[1]) * self.zoom > 21.0 * self.ui {
            all.push(Label { kind: None, text: crate::tr::tr("Basen pod reaktorem"), at: self.at([pool[0] + WALL + 6.0, b.brim() - 7.0]), body: self.frame([pool[0], b.brim() - 20.0, pool[2], pool[3]]), col });
        }
        all
    }
    fn plate_box(&mut self, b: [f32; 4], r: f32, col: Col) {
        self.slab(b, r, col, if self.real() { PAINTED } else { [0.0; 4] });
        if self.edit() { self.block(b, r, 1.4 * self.ui / self.zoom, 0.0, LINE, [0.0; 4], [0.0; 2]) }
    }
}
