//! Proby awarii na ekranie: piec wypadkow liczonych w tle i ich wyniki.

use super::*;
use crate::trial::{cost, Trial, BUDGET};

/// Tyle czasu klatki wolno zajac liczeniem prob [ms].
const SLICE: u128 = 10;

impl App {
    pub fn try_out(&mut self) {
        self.trials = Some(Trial::all(&self.check));
        self.drawer = None;
        self.trace = None;
        self.tool = Tool::Select;
    }
    pub(super) fn tried(&self) -> bool {
        self.trials.is_some() && self.run.is_none()
    }
    /// Liczy proby po kawalku, zeby obraz sie nie zacinal.
    pub fn attempt(&mut self) {
        if self.run.is_some() { self.trials = None }
        let Some(all) = &mut self.trials else { return };
        let from = web_time::Instant::now();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::scope(|s| for t in all.iter_mut().filter(|t| t.done.is_none()) {
            s.spawn(move || while t.done.is_none() && from.elapsed().as_millis() < SLICE { t.go(2.0) });
        });
        #[cfg(target_arch = "wasm32")]
        while all.iter().any(|t| t.done.is_none()) && from.elapsed().as_millis() < SLICE {
            all.iter_mut().filter(|t| t.done.is_none()).for_each(|t| t.go(1.0));
        }
    }

    pub(super) fn trial_panel(&mut self, k: &mut Ink, w: f32, h: f32) {
        let Some(all) = self.trials.as_ref().filter(|_| self.run.is_none()) else { return };
        let s = self.scale;
        let f = self.field(w, h);
        k.p.rect(f[0], f[1], f[2], f[3], 0.0, alpha(INK, 0.72));
        let wide = (720.0 * s).min(f[2] - 20.0 * s);
        let (x0, y0) = (f[0] + (f[2] - wide) / 2.0, f[1] + if self.small { 10.0 } else { 60.0 } * s);
        let (x, inner) = (x0 + 28.0 * s, wide - 56.0 * s);
        let back = k.p.shapes.len();
        let paid = cost(&self.plan);
        let fits = paid <= BUDGET;
        let over = all.iter().all(|t| t.done.is_some());
        let good = all.iter().filter(|t| t.done.is_some_and(|d| d.good)).count();
        let c = if !over { ACCENT } else if good == all.len() && fits { GREEN } else { ACCENT };
        k.p.rect(x0, y0, wide, 100.0, 12.0 * s, WORK.panel);
        k.p.frame(x0, y0, wide, 100.0, 12.0 * s, 2.0 * s, c);
        k.text(x, y0 + 50.0 * s, tr("Próby awarii"), 30.0, Bold, LINE);
        k.p.right(x + inner, y0 + 50.0 * s, &format!("{good} / {}", all.len()), 32.0 * s, Bold, c);
        let mut y = y0 + 94.0 * s;
        for t in all {
            k.text(x, y, tr(t.case.name()), 19.0, Bold, LINE);
            match t.done {
                None => {
                    let bar = 130.0 * s;
                    k.p.rect(x + inner - bar, y - 11.0 * s, bar, 8.0 * s, 4.0 * s, WORK.edge);
                    k.p.rect(x + inner - bar, y - 11.0 * s, (bar * t.part() as f32).max(8.0 * s), 8.0 * s, 4.0 * s, ACCENT);
                    y += 34.0 * s;
                }
                Some(d) => {
                    k.p.right(x + inner, y, tr(if d.good { "zdana" } else { "niezdana" }), 18.5 * s, Bold, if d.good { GREEN } else { RED });
                    y += 26.0 * s;
                    let what = if let Some(t) = d.melted {
                        format!("{} {} {}", tr("Rdzeń zaczął się topić po"), num(t / 3600.0, 1), tr("godz."))
                    } else if d.burst {
                        tr("Pękł zbiornik reaktora: nic nie spuściło ciśnienia.").into()
                    } else if t.case == crate::trial::Case::Worst {
                        format!("{} {}%", tr("Na zewnątrz wyszło jodu:"), num(100.0 * d.out, if d.out < 0.0001 { 4 } else if d.out < 0.01 { 2 } else { 0 }))
                    } else {
                        tr("Rdzeń jest cały.").into()
                    };
                    let what = if d.good { what } else { format!("{} {}", if what.ends_with('.') { what } else { what + "." }, tr(t.case.hint())) };
                    y = k.p.wrap(x, y, inner, &what, 16.5 * s, WORK.sub) + 14.0 * s;
                }
            }
        }
        y += 6.0 * s;
        k.text(x, y, tr("Zabezpieczenia"), 19.0, Bold, LINE);
        k.p.right(x + inner, y, &budget(paid), 18.5 * s, Bold, if fits { GREEN } else { RED });
        y += 30.0 * s;
        let end = if !over { "Liczę kolejne godziny każdej awarii." }
            else if good < all.len() { "Popraw projekt i spróbuj jeszcze raz." }
            else if fits { "Elektrownia przetrwała wszystko i zmieściła się w budżecie." }
            else { "Elektrownia przetrwała wszystko, ale kosztuje za dużo. Da się taniej." };
        y = k.p.wrap(x, y, inner, tr(end), 17.5 * s, hex(0xC9D5EA)) + 6.0 * s;
        let old = k.l;
        k.l = &WORK;
        let leave = k.button([x, y, inner, 46.0 * s], tr("Zamknij"), over) && !self.menu;
        k.l = old;
        let tall = y + 70.0 * s - y0;
        for q in &mut k.p.shapes[back..back + 2] { q.ab[3] = y0 + tall }
        if leave { self.trials = None }
    }
}

pub(super) fn budget(paid: f64) -> String {
    format!("{} / {} {}", num(paid, 0), num(BUDGET, 0), tr("mln zł"))
}
