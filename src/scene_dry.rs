//! Czesci blokow na zwykla wode, ktore nie sa osobnymi elementami: separatory i osuszacz pary nad rdzeniem BWR, strop z rurami nad woda
//! w jego obudowie, mostki na skrzyzowaniach rur, fundamenty i zadaszenie toru suwnicy.

use super::*;

impl Scene<'_> {
    /// Osuszacz pary: rzad falistych blach w ramie. `x` to srodek, `y` gora, `w` polowa szerokosci, `t` wysokosc, `u` jednostek na metr.
    /// W pracy blachy stoja w parze, wiec tlo miedzy nimi przeswituje.
    pub(super) fn dryer(&mut self, [x, y]: V2, w: f32, t: f32, u: f32, gray: Col, wet: bool) {
        let (steel, metal) = (self.steel(), if self.real() { BEHIND } else { [0.0; 4] });
        let first = self.p.shapes.len();
        self.slab([x - w, y, x + w, y + t], 2.0, if !wet { gray } else if self.real() { alpha(hex(0x2A333C), 0.45) } else { alpha(gray, 0.35) }, metal);
        if wet && self.real() { self.aside(first) }
        let near = if wet && self.real() { PAINTED } else { metal };
        // Na tle jasnej pary widac ciemne blachy, a w wyjetym osuszaczu jasne.
        let vane = if !wet { steel } else if self.real() { hex(0x2A333C) } else { hex(0x33456E) };
        let n = (2.0 * w / 9.0).round().max(4.0);
        for j in 0..n as usize {
            let q = x - w + (j as f32 + 0.5) * 2.0 * w / n;
            self.bar([q - 2.0, y + t - 0.2 * u], [q + 2.0, y + 0.45 * t], 2.0, vane, near);
            self.bar([q + 2.0, y + 0.45 * t], [q - 1.0, y + 0.15 * t], 2.0, vane, near);
        }
        let first = self.p.shapes.len();
        self.slab([x - w - 1.0, y - 0.1 * u, x + w + 1.0, y + 0.12 * u], 0.0, steel, metal);
        // Rama nie zamyka parze drogi do kopuly; blachy stoja przed para.
        if wet && self.real() { self.aside(first) }
        if wet { for (a, b) in [(x - w - 1.0, x - w + 2.0), (x + w - 2.0, x + w + 1.0)] { self.slab([a, y, b, y + t + 4.0], 0.0, steel, near) } }
    }
    /// Separator pary: rurki, a na nich szersze wirowki. `bare`: jaka czesc wysokosci zajmuja same rurki.
    pub(super) fn cyclones(&mut self, [x, y]: V2, w: f32, t: f32, u: f32, gray: Col, bare: f32, wet: bool) {
        let (steel, metal) = (self.steel(), if !self.real() { [0.0; 4] } else if wet { PAINTED } else { BEHIND });
        let plate = 0.4 * u.min(8.0 + 0.5 * u);
        self.slab([x - w, y + t - plate, x + w, y + t], 1.0, steel, metal);
        let n = (2.0 * w / 13.0).round().max(3.0);
        let pitch = 2.0 * w / n;
        let cap = y + (1.0 - bare) * t;
        for j in 0..n as usize {
            let q = x - w + (j as f32 + 0.5) * pitch;
            self.slab([q - 0.16 * pitch, cap - 0.1 * t, q + 0.16 * pitch, y + t - 0.75 * plate], 0.0, gray, metal);
            self.slab([q - 0.36 * pitch, y, q + 0.36 * pitch, cap], 1.5, steel, metal);
        }
    }
    /// Zamkniety BWR: nad rdzeniem stoja separatory, a pod kopula osuszacz. Te same czesci wyjmuje sie przy wymianie paliwa.
    /// Miedzy paliwem a separatorami zostaje miejsce, w ktorym widac wrzenie.
    pub(super) fn innards(&mut self) {
        if self.run.is_none() || self.wreck().is_some() || self.blasted() { return }
        let plan = self.plan;
        let (Some(core), Some(k)) = (plan.first(Core).filter(|c| c.fuel == Fuel::Bwr), self.check.spec) else { return };
        let Some(v) = plan.items.iter().find(|v| v.kind == Vessel && v.holds(core.center())) else { return };
        if self.stripped(v).is_some() || !k.turbine { return }
        let (b, r, c) = (v.bounds(), curve(plan, v), core.bounds());
        let u = core.size[1] / (k.core[1] - k.core[0]) as f32;
        // Zwykle lustro wody: wirowki stoja na nim, a osuszacz wisi wysoko nad nim.
        let s = c[3] + (k.core[0] - k.level) as f32 * u;
        let top = b[1] + 0.70 * r;
        let span = s - top;
        if span < 34.0 || c[1] - s < 24.0 { return }
        let (x, gray) = ((b[0] + b[2]) / 2.0, if self.real() { hex(0x6D7984) } else { hex(0x66789B) });
        let y = top + 0.03 * span;
        let hem = r - 11.0;
        let rise = (b[1] + r - y).clamp(0.0, hem);
        let half = (0.5 * v.size[0] - 11.0 - (hem - (hem * hem - rise * rise).sqrt()) - 4.0).min(0.5 * v.size[0] - 0.12 * v.size[0]);
        self.dryer([x, y], half, 0.36 * span, 0.5 * u.min(18.0), gray, true);
        let (from, to) = (s - 0.32 * span, s + 0.42 * (c[1] - s));
        self.cyclones([x, from], 0.5 * v.size[0] - 0.13 * v.size[0], to - from, 0.5 * u.min(18.0), gray, 0.52, true);
    }
    /// Strop nad woda w obudowie BWR. Para z peknietej rury schodzi rurami pod wode i tam sie skrapla.
    pub(super) fn wetwell(&mut self) {
        let plan = self.plan;
        let (Some(core), Some(h)) = (plan.first(Core).filter(|c| c.fuel == Fuel::Bwr), plan.first(Containment)) else { return };
        let Some(v) = plan.items.iter().find(|v| v.kind == Vessel && v.holds(core.center()) && h.holds(v.center())) else { return };
        if self.run.is_some_and(|r| r.0.exploded) { return }
        let (b, d, w) = (h.bounds(), v.bounds(), 16.0);
        let water = b[3] - 0.13 * h.size[1];
        // Pod zbiornikiem musza sie jeszcze zmiescic napedy pretow.
        if water - d[3] < 26.0 { return }
        let y = water - 15.0;
        let (x, gap) = ((d[0] + d[2]) / 2.0, 0.5 * core.size[0] + 12.0);
        let edit = self.look == Look::Edit;
        let (stone, rock) = (if self.real() { hex(0x9A9A94) } else { hex(0x5C6F96) }, if self.real() { PILLAR } else { [0.0; 4] });
        let metal = if self.real() { BEHIND } else { [0.0; 4] };
        for (a, z) in [(b[0] + w, x - gap), (x + gap, b[2] - w)] {
            if z - a < 30.0 { continue }
            let n = ((z - a) / 42.0).round().max(1.0);
            for j in 0..n as usize {
                let q = a + (j as f32 + 0.5) * (z - a) / n;
                // Rura zrzutowa ma wlasna droge przez strop.
                if plan.pipes.iter().any(|p| plan.path(p).windows(2).any(|s| (s[0][0] - s[1][0]).abs() < 0.5 && (s[0][0] - q).abs() < 18.0 && s[0][1].max(s[1][1]) > y)) { continue }
                let low = y + 0.62 * (b[3] - w - y);
                if edit { for e in [-4.0, 4.0] { self.thin([q + e, y], [q + e, low], alpha(LINE, 0.5)) } continue }
                for e in [-5.0, 3.0] { self.slab([q + e, y + 4.0, q + e + 2.0, low], 0.0, self.steel(), metal) }
            }
            if edit { self.thin([a, y], [z, y], alpha(LINE, 0.5)); continue }
            self.slab([a, y, z, y + 7.0], 0.0, stone, rock);
        }
    }
    /// Skrzyzowanie rur, ktore sie nie lacza: rura `id` idzie gora, wiec te pod nia przerywa ciemny odstep po obu jej stronach.
    pub(super) fn overpass(&mut self, id: u32, w: f32, under: &[(u32, f32)]) {
        let plan = self.plan;
        let Some(me) = plan.pipes.iter().find(|p| p.id == id) else { return };
        let way = plan.path(me);
        for &(other, thick) in under {
            let Some(q) = plan.pipes.iter().find(|p| p.id == other) else { continue };
            let below = plan.path(q);
            for s in way.windows(2) { for t in below.windows(2) {
                let flat = |s: &[V2]| (s[0][1] - s[1][1]).abs() < 0.5;
                if flat(s) == flat(t) { continue }
                let (h, v) = if flat(s) { (s, t) } else { (t, s) };
                let (x, y) = (v[0][0], h[0][1]);
                let deep = |a: f32, b: f32, c: f32, by: f32| c > a.min(b) + by && c < a.max(b) - by;
                // Styk rur na rozgalezieniu albo przy wspolnym przylaczu to nie jest skrzyzowanie.
                if !deep(h[0][0], h[1][0], x, 9.0) || !deep(v[0][1], v[1][1], y, 9.0) { continue }
                let (far, c) = (thick / 2.0 + 3.6, if self.look == Look::Edit { FIELD } else if self.real() { alpha(hex(0x0A0D11), 0.86) } else { NIGHT });
                let (a, b) = if flat(s) { ([x - far, y], [x + far, y]) } else { ([x, y - far], [x, y + far]) };
                self.bar(a, b, w + 17.0, c, [0.0; 4]);
            } }
        }
    }
    /// Fundament pod chlodnia i skraplaczem: pelny beton az do ziemi zamiast dwoch slupow.
    pub(super) fn footing(&mut self, i: &Item, foot: f32) {
        let b = i.bounds();
        let (inset, y) = (if i.kind == Tower { 0.0 } else { 0.05 * i.size[0] }, b[3] - 4.0);
        let (a, z) = (b[0] + inset, b[2] - inset);
        self.slab([a, y, z, foot], 0.0, hex(0x77756E), PILLAR);
        // Przerwy dylatacyjne i cokol.
        let n = ((z - a) / 60.0).round().max(2.0) as usize;
        for k in 1..n { let x = a + (z - a) * k as f32 / n as f32; self.fill([x - 0.8, y + 8.0, x + 0.8, foot], 0.0, alpha(hex(0x15181B), 0.55)) }
        self.slab([a - 5.0, y, z + 5.0, y + 8.0], 0.0, hex(0x8A887F), PILLAR);
        if foot - y > 30.0 { self.slab([a - 5.0, foot - 8.0, z + 5.0, foot], 0.0, hex(0x8A887F), PILLAR) }
    }
    /// Lekki dach nad ta czescia toru suwnicy, ktora wychodzi z hali na plac z pojemnikami.
    pub(super) fn canopy(&mut self, crane: [f32; 4], hall: [f32; 4]) {
        let (roof, iron) = (if self.real() { hex(0x5C6670) } else { hex(0x4A5C86) }, if self.real() { [STEEL, 0.0, 0.0, 0.0] } else { [0.0; 4] });
        let y = crane[1] - 24.0;
        for (a, b, edge) in [(crane[0] - 14.0, hall[0] - 5.0, crane[0] + 12.0), (hall[2] + 5.0, crane[2] + 14.0, crane[2] - 12.0)] {
            if b - a < 40.0 { continue }
            self.slab([a, y - 7.0, b, y], 0.0, roof, iron);
            let n = ((b - a) / 75.0).round().max(1.0) as usize;
            for k in 0..n {
                let (p, q) = (a + (b - a) * k as f32 / n as f32, a + (b - a) * (k as f32 + 0.5) / n as f32);
                self.bar([p, y], [q, y + 9.0], 1.8, roof, iron);
                self.bar([q, y + 9.0], [a + (b - a) * (k + 1) as f32 / n as f32, y], 1.8, roof, iron);
            }
            self.slab([edge - 5.0, y, edge + 5.0, crane[1]], 0.0, roof, iron);
        }
    }
    /// Dwa jednakowe agregaty obok siebie: gdy jeden nie ruszy, wystarczy drugi. `k` to numer agregatu.
    pub(super) fn genset(&mut self, b: [f32; 4], busy: bool, k: usize) {
        let (w, h) = (b[2] - b[0], b[3] - b[1]);
        let metal = if self.real() { BEHIND } else { [0.0; 4] };
        let steel = self.steel();
        let shake = if busy { (self.time * 40.0 + 2.0 * k as f32).sin() * 0.5 } else { 0.0 };
        let y = b[3] + shake;
        let body = if self.look == Look::Edit { hex(0x2A5DB4) } else { hex(0x5F7F4E) };
        self.slab([b[0], y - 0.62 * h, b[0] + 0.58 * w, y], 1.5, body, metal);
        for n in 0..3 {
            let x = b[0] + (0.04 + 0.18 * n as f32) * w;
            let up = if busy { 1.6 * (self.time * 20.0 + n as f32 * 2.1 + k as f32).sin() } else { 0.0 };
            self.slab([x, y - 0.94 * h + up, x + 0.13 * w, y - 0.58 * h], 1.0, steel, metal);
        }
        self.slab([b[0] + 0.58 * w, y - 0.40 * h, b[0] + 0.68 * w, y - 0.24 * h], 0.0, steel, metal);
        let g = [b[0] + 0.68 * w, y - 0.70 * h, b[2], y];
        if self.look == Look::Edit { self.fill(g, 2.0, LINE) } else { self.slab(g, 2.0, [1.0; 4], [COPPER, 0.0, 0.0, 0.0]) }
    }
}
