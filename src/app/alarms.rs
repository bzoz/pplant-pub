//! Tablica alarmow na schemacie: widac tylko te, ktore sie pala, najwazniejszy na gorze. Liste liczy model (`crate::alarm`), ta sama jest w nastawni 3D.

use super::*;
use crate::alarm::{about, ALARMS};

/// Wysokosc jednego wiersza zwinietej listy.
const ROW: f32 = 31.0;

impl App {
    /// Trwa zadanie, ktorego rozwiazania gra nie moze zdradzic; przy zacietych pretach takze to, ktore dopiero bedzie.
    pub(super) fn riddle(&self) -> bool {
        let Some(r) = &self.run else { return false };
        self.lesson.as_ref().is_some_and(|l| !l.asked && l.course().steps.iter().skip(l.at).take(if r.plant.bath.jammed { 9 } else { 1 }).any(|q| q.quiz()))
    }
    /// Alarmy do pokazania, na schemacie i w widoku 3D. Pod menu, strona, szuflada i karta widoku 3D nie ma na nie miejsca.
    fn ringing(&self) -> Vec<usize> {
        let away = self.menu || self.rules || self.drawer.is_some() || self.deep_carded() || self.in_hall() || self.rig().is_some() || self.judged() || self.graded() || self.tried() || self.riddle();
        // Gdy gracz ma wskazac rure, musi widziec wszystkie.
        let away = away || self.breaking;
        self.run.as_ref().filter(|_| !away).map_or(vec![], |r| r.plant.alarms.list().collect())
    }
    /// Lewy gorny rog listy, jej najwieksza szerokosc i to, do jakiej wysokosci nic pod nia nie lezy.
    fn alarm_room(&self, w: f32, h: f32, wide: f32) -> (V2, f32) {
        let (s, f, map) = (self.scale, self.clear(w, h), self.ship_map(w, h));
        let mut busy: Vec<R> = [self.held, self.keeper_box(w, h), self.map_card(h), map, self.town_card(w, h)].into_iter().flatten().collect();
        // Na komputerze to komunikat omija liste.
        if self.small { busy.extend(self.bubble) }
        if let Some(l) = &self.lesson { busy.push(l.card) }
        // W 3D rysunek jest schowany, wiec nie ma czego omijac.
        for i in self.plan.items.iter().filter(|_| !self.deep()) {
            let b = i.bounds();
            let (p, q) = (self.screen([b[0], b[1]], w, h), self.screen([b[2], b[3]], w, h));
            busy.push([p[0], p[1], q[0] - p[0], q[1] - p[1]]);
        }
        let edge = if self.small { 8.0 } else { 16.0 } * s;
        // Na telefonie pole siega pod pasek dyzuru.
        let floor = self.helm(w, h).map_or(f[1] + f[3], |b| b[1]);
        let floor = if self.deep() { floor.min(self.deep_floor(w, h)) } else { floor };
        // Z lewej, a gdy tam jest ciasno, z prawej.
        let best = [f[0] + edge, f[0] + f[2] - edge - wide].into_iter().map(|mut x| {
            let mut y = f[1] + edge;
            // To, co lezy u samej gory, lista omija: karte bokiem, a komunikat i mapke okretu na telefonie dolem.
            for _ in 0..2 {
                for r in &busy {
                    if r[2] <= 0.0 || x >= r[0] + r[2] || r[0] >= x + wide || y + ROW * s <= r[1] || y >= r[1] + r[3] || r[1] > f[1] + 0.3 * f[3] { continue }
                    if !self.small && r[0] + r[2] + 10.0 * s + wide < f[0] + 0.7 * f[2] { x = r[0] + r[2] + 10.0 * s } else if self.bubble == Some(*r) || self.small && map == Some(*r) { y = r[1] + r[3] + 8.0 * s }
                }
            }
            let low = busy.iter().filter(|r| r[2] > 0.0 && x < r[0] + r[2] && r[0] < x + wide && r[1] + r[3] > y).map(|r| r[1]).fold(floor, f32::min);
            ([x, y], low)
        });
        best.into_iter().reduce(|a, b| if b.1 - b.0[1] > a.1 - a.0[1] + ROW * s && a.1 - a.0[1] < 3.6 * ROW * s { b } else { a }).unwrap()
    }
    pub(super) fn alarm_board(&mut self, k: &mut Ink, w: f32, h: f32) {
        let all = self.ringing();
        self.siren = None;
        let Some(r) = self.run.as_ref().filter(|_| !all.is_empty()) else {
            // Rozwinieta karta zwija sie razem z koncem serii, a nie przez samo zajrzenie do szuflady.
            if self.run.as_ref().is_none_or(|r| r.plant.alarms.lit == 0) { self.alarmed = false }
            return;
        };
        let (s, first, spec) = (self.scale, r.plant.alarms.first.map(|n| n as usize), r.plant.spec);
        let area = if self.alarmed { self.alarm_page(k, w, h, &all, first, &spec) } else {
            let tag = tr("pierwszy");
            let badge = k.p.width(tag, 14.0 * s, Bold) + 14.0 * s;
            // Szerokosc nie zalezy od tego, co sie akurat pali, wiec lista nie skacze.
            let name = ALARMS.iter().map(|a| k.p.width(tr(a.name), 17.0 * s, Medium)).fold(0.0, f32::max);
            let wide = name + badge + 78.0 * s;
            let ([mut x, mut y], low) = self.alarm_room(w, h, wide);
            let most = if self.small { 3 } else { 6 };
            let fit = (((low - y - 14.0 * s) / (ROW * s)) as usize).min(most);
            // Na malym telefonie obok karty lekcji nie ma miejsca nawet na jeden wiersz. Zostaje sama liczba alarmow.
            if fit == 0 {
                let wide = 66.0 * s;
                [x, y] = self.alarm_room(w, h, wide).0;
                let r = [x, y, wide, 38.0 * s];
                k.p.rect(r[0], r[1], r[2], r[3], 8.0 * s, alpha(INK, 0.95));
                k.p.frame(r[0], r[1], r[2], r[3], 8.0 * s, 1.5 * s, alpha(RED, 0.8));
                k.p.disc(x + 18.0 * s, y + 19.0 * s, 5.5 * s, RED);
                k.p.center(x + 43.0 * s, y + 25.5 * s, &all.len().to_string(), 18.0 * s, Bold, k.l.text);
                self.siren = Some(r);
                if k.hit(r) { self.alarmed = true }
                return;
            }
            let mut shown: Vec<usize> = all.iter().copied().take(fit).collect();
            // Pierwszy alarm ma byc widac zawsze, gdy tylko jest gdzie.
            if let Some(q) = first.filter(|q| fit > 1 && all.contains(q) && !shown.contains(q)) { *shown.last_mut().unwrap() = q }
            let r = [x, y, wide, (ROW * shown.len() as f32 + 8.0) * s];
            let over = k.over(r);
            k.p.rect(r[0], r[1], r[2], r[3], 8.0 * s, alpha(if over && !k.i.touch { k.l.panel } else { INK }, 0.95));
            k.p.frame(r[0], r[1], r[2], r[3], 8.0 * s, 1.5 * s, alpha(RED, 0.8));
            for (n, &q) in shown.iter().enumerate() {
                let line = y + (4.0 + ROW * n as f32 + ROW / 2.0) * s;
                k.p.disc(x + 17.0 * s, line, 5.5 * s, RED);
                let e = k.text(x + 32.0 * s, line + 6.0 * s, tr(ALARMS[q].name), 17.0, Medium, k.l.text);
                if first == Some(q) { Self::badge(k, e + 10.0 * s, line, tag) }
            }
            if all.len() > shown.len() {
                let line = y + r[3] - (4.0 + ROW / 2.0) * s;
                k.p.right(x + wide - 11.0 * s, line + 6.0 * s, &format!("+{}", all.len() - shown.len()), 17.0 * s, Bold, ACCENT);
            }
            r
        };
        self.siren = Some(area);
        if k.hit(area) { self.alarmed = !self.alarmed }
    }
    /// Zolta plakietka przy alarmie, od ktorego zaczela sie seria. Zwraca jej koniec.
    fn badge(k: &mut Ink, x: f32, mid: f32, t: &str) {
        let s = k.s;
        let wide = k.p.width(t, 14.0 * s, Bold) + 14.0 * s;
        k.p.rect(x, mid - 10.0 * s, wide, 20.0 * s, 5.0 * s, ACCENT);
        k.p.center(x + wide / 2.0, mid + 4.8 * s, t, 14.0 * s, Bold, INK);
    }
    /// Rozwinieta lista: kazdy alarm z jednym zdaniem wyjasnienia. Dotkniecie ja zwija.
    fn alarm_page(&mut self, k: &mut Ink, w: f32, h: f32, all: &[usize], first: Option<usize>, spec: &crate::plant::Spec) -> R {
        let s = self.scale;
        let f = self.clear(w, h);
        // Na lezacym telefonie brakuje wysokosci, wiec sa dwie kolumny.
        let cols = if self.small && !self.upright && all.len() > 3 { 2 } else { 1 };
        let one = if self.small && self.upright { f[2] - 16.0 * s } else { 430.0 * s };
        let wide = (one * cols as f32).min(f[2] - 16.0 * s);
        let one = wide / cols as f32;
        let ([x, y], _) = if self.small { ([f[0] + 8.0 * s, f[1] + 8.0 * s], 0.0) } else { self.alarm_room(w, h, wide) };
        // Paski na dole maja wlasne suwaki i przyciski.
        let end = [self.helm(w, h), self.map_card(h).filter(|_| self.small), self.keeper_box(w, h).filter(|_| self.small)].into_iter().flatten().map(|r| r[1]).fold(f[1] + f[3], f32::min) - 8.0 * s;
        let end = if self.deep() { end.min(self.deep_floor(w, h)) } else { end };
        let inner = one - 46.0 * s;
        let head = 42.0 * s;
        // Najpierw poza ekranem, zeby poznac wysokosc.
        let mut tall = |t: &str| k.p.wrap(0.0, -1.0e5, inner, t, 16.0 * s, LINE) + 1.0e5 + 28.0 * s;
        let each: Vec<f32> = all.iter().map(|&n| tall(tr(about(n, spec)))).collect();
        let gone = first.filter(|q| !all.contains(q));
        let foot = if gone.is_some() { 30.0 * s } else { 0.0 };
        let rows = (((end - y - head - foot - 6.0 * s) / each.iter().copied().fold(1.0, f32::max)).floor() as usize).max(1);
        let shown = all.len().min(rows * cols);
        let used = shown.div_ceil(cols);
        // Wiersz jest tak wysoki, jak najdluzsze zdanie w nim.
        let high: Vec<f32> = (0..used).map(|a| each[..shown].iter().skip(a).step_by(used).copied().fold(0.0, f32::max)).collect();
        let r = [x, y, wide, head + high.iter().sum::<f32>() + foot + 6.0 * s];
        k.p.rect(r[0], r[1], r[2], r[3], 9.0 * s, INK);
        k.p.frame(r[0], r[1], r[2], r[3], 9.0 * s, 1.5 * s, alpha(RED, 0.8));
        let title = if all.len() > shown { format!("{} (+{})", tr("Alarmy"), all.len() - shown) } else { tr("Alarmy").into() };
        k.text(x + 15.0 * s, y + 28.0 * s, &title, 19.0, Bold, k.l.text);
        let (c, d) = ([x + wide - 24.0 * s, y + 22.0 * s], 7.0 * s);
        for q in [-1.0, 1.0] { k.p.line([c[0] - d, c[1] - q * d], [c[0] + d, c[1] + q * d], 2.5 * s, k.l.sub) }
        for (n, &q) in all.iter().take(shown).enumerate() {
            let (left, top) = (x + (n / used) as f32 * one, y + head + high[..n % used].iter().sum::<f32>());
            k.p.disc(left + 19.0 * s, top + 11.0 * s, 5.5 * s, RED);
            let e = k.text(left + 34.0 * s, top + 17.0 * s, tr(ALARMS[q].name), 17.5, Bold, k.l.text);
            if first == Some(q) { Self::badge(k, e + 10.0 * s, top + 11.0 * s, tr("pierwszy")) }
            k.p.wrap(left + 34.0 * s, top + 38.0 * s, inner, tr(about(q, spec)), 16.0 * s, hex(0xC9D5EA));
        }
        if let Some(q) = gone { k.text(x + 15.0 * s, y + r[3] - 14.0 * s, &format!("{}: {}", tr("Zaczęło się od"), tr(ALARMS[q].name)), 16.0, Medium, ACCENT); }
        r
    }
}
