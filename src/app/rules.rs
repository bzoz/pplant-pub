//! Strona automatyki: lista regul, ich ustawianie i czujniki na rysunku.

use super::*;
use crate::auto::{defaults, Act, Rule, Sensor, When};

/// Wartosc czujnika z jednostka.
fn show(s: Sensor, v: f64, k: &Spec) -> String {
    let (by, unit, places) = s.scale(k);
    let gap = if unit == "%" { "" } else { " " };
    format!("{}{gap}{unit}", num(v * by, places))
}

/// Najblizsze miejsce, w ktorym kolko o promieniu `r` nie zachodzi na nic z `busy`.
fn roomy(busy: &[[f32; 4]], at: V2, r: f32) -> V2 {
    let free = |c: &V2| !busy.iter().any(|b| c[0] + r > b[0] && c[0] - r < b[2] && c[1] + r > b[1] && c[1] - r < b[3]);
    let around = |n: usize| (0..16).map(move |a| { let (d, a) = (0.25 * r * n as f32, a as f32 * std::f32::consts::FRAC_PI_8); [at[0] + d * a.cos(), at[1] + d * a.sin()] });
    std::iter::once(at).chain((1..24).flat_map(around)).find(free).unwrap_or(at)
}

impl App {
    /// Obowiazujace reguly: z pracujacej elektrowni, z projektu albo fabryczne.
    fn book(&self) -> Vec<Rule> {
        if let Some(r) = &self.run { return r.plant.rules.clone() }
        self.check.rules.clone().or_else(|| self.check.spec.map(|k| defaults(&k))).unwrap_or_default()
    }
    /// Zapisuje reguly w projekcie i w pracujacej elektrowni.
    fn keep(&mut self, rules: Option<Vec<Rule>>) {
        let Some(k) = self.check.spec else { return };
        let fuel = self.plan.first(Kind::Core).map_or(Fuel::Bwr, |c| c.fuel);
        if self.run.is_none() && (!matches!(self.drag, Drag::Slider(_)) || !std::mem::replace(&mut self.marked, true)) { self.mark() }
        (self.saved, self.stale, self.contest) = (false, true, None);
        self.plan.rules = rules.clone().map(|r| (fuel, r));
        self.check.rules = rules.clone();
        if let Some(r) = &mut self.run {
            let new = rules.unwrap_or_else(|| defaults(&k));
            // Regula, ktorej nikt nie ruszal, dziala dalej bez przerwy.
            let old = std::mem::take(&mut r.plant.acts);
            r.plant.acts = new.iter().enumerate().map(|(n, x)| if r.plant.rules.get(n) == Some(x) { old.get(n).copied().unwrap_or(0.0) } else { 0.0 }).collect();
            r.plant.rules = new;
        }
    }
    pub fn automation(&mut self, on: bool) {
        self.rules = on && self.check.spec.is_some() && !self.plan.space();
        (self.rule, self.program, self.focus) = (None, false, false);
        self.scroll[3] = 0.0;
        if on {
            (self.menu, self.drawer, self.breaking) = (false, None, false);
            if !self.rules && !self.plan.space() { self.say(tr("Najpierw postaw reaktor z rdzeniem.")) }
        }
    }

    /// Cala strona w podanym prostokacie.
    pub(super) fn rules_page(&mut self, k: &mut Ink, area: R) {
        let s = self.scale;
        k.p.rect(area[0], area[1], area[2], area[3], 0.0, INK);
        // Lekcja ustawia wlasna regule gracza, czyli ostatnia, wiec nie zgubi sie ona wsrod fabrycznych.
        if matches!(k.point, "Ciśnienie w skraplaczu" | "Próg" | "Włącz pompy chłodzące") { self.rule = self.book().len().checked_sub(1) }
        self.pull(k, 3, area, area[3]);
        let off = [0.0, (area[1] - self.scroll[3]).round()];
        let held = matches!(self.drag, Drag::Slider(_) | Drag::Text);
        let (end, spot) = k.shifted(area, off, true, held, |k| if self.program { self.program_body(k, area[0], area[2], area[3]) } else { self.rules_body(k, area[0], area[2]) });
        // Karta lekcji urosla albo ktos obrocil telefon: wskazowka znow ma byc na widoku.
        let bent = !self.program && !held && (self.laid - area[3]).abs() > 1.0;
        self.laid = area[3];
        let fresh = std::mem::replace(&mut self.led, k.point) != k.point || bent;
        if let Some(r) = spot {
            // Widoczna wskazowka swieci od razu, zeby ani przez chwile nie swiecil jeszcze przycisk z poprzedniego kroku.
            if r[1] >= area[1] && r[1] + r[3] <= area[1] + area[3] { k.spot = spot }
            else if fresh { self.scroll[3] += r[1] + r[3] / 2.0 - area[1] - area[3] / 2.0 }
        }
        // Na ekranie widac tylko te czesc kodu, ktora jest miedzy paskami.
        self.paper = self.paper.map(|(r, first)| {
            let (y, low) = ((r[1] + off[1]).max(area[1]), (r[1] + r[3] + off[1]).min(area[1] + area[3]));
            ([r[0], y, r[2], (low - y).max(0.0)], first + off[1])
        });
        self.tall[3] = end + 24.0 * s;
    }

    fn rules_body(&mut self, k: &mut Ink, x0: f32, w: f32) -> f32 {
        let s = self.scale;
        let Some(spec) = self.check.spec else { return 0.0 };
        let mut book = self.book();
        let was = book.clone();
        let narrow = w < 1000.0 * s;
        let pad = if narrow { 14.0 } else { 32.0 } * s;
        let (x, wide) = (x0 + pad, w - 2.0 * pad);
        if self.rule.is_some_and(|n| n >= book.len()) { self.rule = None }
        let mut factory = false;

        // --- naglowek ---
        let mut y = 46.0 * s;
        k.text(x, y, tr("Automatyka"), 30.0, Bold, LINE);
        if k.button([x + wide - 110.0 * s, y - 30.0 * s, 110.0 * s, 42.0 * s], tr("Zamknij"), false) { self.rules = false }
        if self.codes() && k.button([x + wide - 250.0 * s, y - 30.0 * s, 132.0 * s, 42.0 * s], tr("Program"), false) { self.coding() }
        y = k.p.wrap(x, y + 36.0 * s, wide, tr("Czujnik mierzy, a gdy wartość przekroczy próg, automat coś robi. Tu ustawiasz, kiedy i co."), 17.0 * s, hex(0xB9C9E8)) + 14.0 * s;

        let list = if narrow { wide } else { (wide * 0.56).min(1000.0 * s) };
        let mut end = y;
        if !narrow || self.rule.is_none() {
            let half = (list - 10.0 * s) / 2.0;
            if k.button([x, y, half, 44.0 * s], tr("Dodaj regułę"), false) {
                let sensor = if spec.open { Sensor::Water } else { Sensor::Pressure };
                let act = Act::ALL.into_iter().filter(|a| *a != Act::Scram).find(|a| a.fits(&spec, &self.check)).unwrap_or(Act::Scram);
                let mut r = Rule::new(sensor, true, if spec.open { 45.0 } else { 1.05 }, act);
                r.tidy();
                book.push(r);
                self.rule = Some(book.len() - 1);
            }
            if k.button([x + half + 10.0 * s, y, half, 44.0 * s], tr("Przywróć fabryczne"), false) { (factory, self.rule) = (true, None) }
            let mut ly = y + 62.0 * s;
            for act in Act::ALL {
                for n in 0..book.len() {
                    let r = book[n];
                    if r.act != act || !r.act.fits(&spec, &self.check) || !r.sensor.fits(&spec) { continue }
                    let b = [x, ly, list, 60.0 * s];
                    let live = self.run.as_ref().and_then(|q| q.plant.acts.get(n)).is_some_and(|a| *a > 0.0);
                    let chosen = self.rule == Some(n) && !narrow;
                    k.p.rect(b[0], b[1], b[2], b[3], 8.0 * s, if k.over(b) { k.l.edge } else { k.l.deep });
                    k.p.frame(b[0], b[1], b[2], b[3], 8.0 * s, if chosen || live { 2.5 } else { 1.5 } * s, if chosen { LINE } else if live { ACCENT } else { k.l.edge });
                    let ink = if r.on { LINE } else { alpha(LINE, 0.45) };
                    let sign = if r.above { ">" } else { "<" };
                    k.text(b[0] + 16.0 * s, ly + 25.0 * s, tr(r.act.name()), 18.5, Bold, if live { ACCENT } else { ink });
                    let mut t = format!("{} {sign} {}", tr(r.sensor.name(&spec)), show(r.sensor, r.at as f64, &spec));
                    if r.when != When::Always { 
                        // Mala litera tylko na poczatku, bo SCRAM zostaje duzymi.
                        let mut c = tr(r.when.name()).chars();
                        t += &format!(", {}{}", c.next().map(|c| c.to_lowercase().to_string()).unwrap_or_default(), c.as_str());
                    }
                    k.text(b[0] + 16.0 * s, ly + 48.0 * s, &t, 16.0, Regular, alpha(ink, 0.8 * ink[3]));
                    // Wlacznik reguly.
                    let (tw, th) = (42.0 * s, 23.0 * s);
                    let (tx, ty) = (b[0] + b[2] - tw - 14.0 * s, ly + (b[3] - th) / 2.0);
                    k.p.rect(tx, ty, tw, th, th / 2.0, if r.on { ACCENT } else { k.l.edge });
                    k.p.disc(if r.on { tx + tw - th / 2.0 } else { tx + th / 2.0 }, ty + th / 2.0, th * 0.36, if r.on { INK } else { LINE });
                    if let Some(q) = &self.run {
                        k.p.right(tx - 14.0 * s, ly + 25.0 * s, &show(r.sensor, r.sensor.read(&q.plant), &spec), 17.0 * s, Bold, if live { ACCENT } else { hex(0xB9C9E8) });
                    }
                    if k.hit([tx - 12.0 * s, ly, tw + 26.0 * s, b[3]]) {
                        book[n].on = !r.on;
                    } else if k.hit(b) {
                        self.rule = Some(n);
                        if narrow { self.scroll[3] = 0.0 }
                    }
                    ly += 66.0 * s;
                }
            }
            end = ly;
        }
        if let Some(n) = self.rule.filter(|n| *n < book.len()) {
            let (ex, ew) = if narrow { (x, wide) } else { (x + list + 36.0 * s, wide - list - 36.0 * s) };
            let mut ey = y;
            if narrow {
                if k.button([ex, ey, 150.0 * s, 44.0 * s], tr("Wróć do listy"), false) { self.rule = None }
                ey += 70.0 * s;
            } else {
                ey += 18.0 * s;
            }
            end = end.max(self.rule_editor(k, &mut book, n, &spec, ex, ey, ew));
        } else if !narrow {
            k.p.wrap(x + list + 36.0 * s, y + 28.0 * s, wide - list - 36.0 * s, tr("Wybierz regułę z listy, aby ją zmienić. Bez reguły dane urządzenie nie ruszy samo."), 17.5 * s, hex(0xB9C9E8));
        }
        if factory { self.keep(None) } else if book != was { self.keep(Some(book)) }
        end
    }

    /// Ustawienia jednej reguly.
    fn rule_editor(&mut self, k: &mut Ink, book: &mut Vec<Rule>, n: usize, spec: &Spec, x: f32, mut y: f32, w: f32) -> f32 {
        let s = self.scale;
        let mut r = book[n];
        let half = (w - 8.0 * s) / 2.0;
        let cell = |n: usize, y: f32| [x + (n % 2) as f32 * (half + 8.0 * s), y + (n / 2) as f32 * 48.0 * s, half, 42.0 * s];
        let title = |k: &mut Ink, y: f32, t: &str| { k.text(x, y, tr(t), 17.5, Medium, hex(0xB9C9E8)); };

        title(k, y, "Gdy czujnik");
        y += 12.0 * s;
        let sensors: Vec<Sensor> = Sensor::ALL.into_iter().filter(|q| q.fits(spec)).collect();
        for (m, q) in sensors.iter().enumerate() {
            if k.button(cell(m, y), tr(q.name(spec)), r.sensor == *q) && r.sensor != *q {
                r.sensor = *q;
                // Zaczynamy od tego, co czujnik pokazuje teraz.
                let [lo, hi] = q.range();
                let now = self.run.as_ref().map_or(0.5 * (lo + hi), |p| q.read(&p.plant) as f32).clamp(lo, hi);
                (r.at, r.full, r.reset) = (now, now, now);
            }
        }
        y += sensors.len().div_ceil(2) as f32 * 48.0 * s + 8.0 * s;
        if k.button(cell(0, y), tr("jest powyżej"), r.above) && !r.above { (r.above, r.full, r.reset) = (true, r.at, r.at) }
        if k.button(cell(1, y), tr("jest poniżej"), !r.above) && r.above { (r.above, r.full, r.reset) = (false, r.at, r.at) }
        y += 80.0 * s;
        let [lo, hi] = r.sensor.range();
        let slide = |k: &mut Ink, drag: &mut Drag, id: u32, y: &mut f32, name: &str, v: &mut f32| {
            let got = k.slider(id, drag, x + 4.0 * s, *y, w - 8.0 * s, tr(name), &show(r.sensor, *v as f64, spec), (*v - lo) / (hi - lo));
            *y += 62.0 * s;
            let Some(t) = got else { return false };
            // Skok suwaka: dwusetna czesc zakresu.
            *v = lo + (t * 200.0).round() / 200.0 * (hi - lo);
            true
        };
        let (mut at, mut full, mut reset) = (r.at, r.full, r.reset);
        if slide(k, &mut self.drag, 30, &mut y, "Próg", &mut at) {
            // Pozostale progi ida razem z glownym.
            let d = at - r.at;
            (full, reset) = (full + d, reset + d);
        }
        if r.act.gradual() { slide(k, &mut self.drag, 31, &mut y, "Pełne otwarcie przy", &mut full); }
        // W PWR wtrysk konczy dopiero zapas zimnej wody w obiegu, a nie prog.
        if r.act.returns() && !(r.act == Act::Inject && spec.primary.is_some()) { slide(k, &mut self.drag, 32, &mut y, if r.act == Act::Inject { "Wyłącza się przy" } else { "Zamyka się przy" }, &mut reset); }
        (r.at, r.full, r.reset) = (at, full, reset);

        title(k, y, "to automat");
        y += 12.0 * s;
        let acts: Vec<Act> = Act::ALL.into_iter().filter(|a| a.fits(spec, &self.check)).collect();
        for (m, a) in acts.iter().enumerate() {
            if k.button(cell(m, y), tr(a.name()), r.act == *a) { r.act = *a }
        }
        y += acts.len().div_ceil(2) as f32 * 48.0 * s + 26.0 * s;
        if !spec.open {
            title(k, y, "Kiedy pilnuje");
            y += 12.0 * s;
            for (m, q) in When::ALL.into_iter().enumerate() {
                if k.button(cell(m, y), tr(q.name()), r.when == q) { r.when = q }
            }
            y += 2.0 * 48.0 * s + 14.0 * s;
        }
        if r != book[n] {
            r.tidy();
            book[n] = r;
        }
        if k.button([x, y, w, 44.0 * s], tr("Usuń regułę"), false) {
            book.remove(n);
            self.rule = None;
        }
        y + 60.0 * s
    }

    /// Gdzie na rysunku wisi czujnik.
    fn probe(&self, q: Sensor, k: &Spec) -> Option<V2> {
        let home = || self.plan.items.iter().find(|i| matches!(i.kind, Kind::Vessel | Kind::Pool));
        let on = |i: &Item, u: f32, v: f32| [i.at[0] + u * i.size[0], i.at[1] + v * i.size[1]];
        let steam = || if k.primary.is_some() { self.plan.first(Kind::Boiler) } else { home() };
        let main = || self.check.chains.iter().filter(|c| c.role == Role::Main).flat_map(|c| &c.gear).find_map(|g| self.plan.item(g.0).filter(|i| i.kind == Kind::Valve));
        // Cisnienie i poziom mierzy sie w walczaku.
        if let (Sensor::Pressure | Sensor::Level, Some(b)) = (q, home().and_then(crate::rbmk::Body::of)) { return Some(b.gauge(q == Sensor::Level)) }
        match q {
            Sensor::Pressure => steam().map(|i| on(i, 0.0, 0.3)),
            Sensor::Level => steam().map(|i| on(i, 0.0, 0.42)),
            // W CANDU cisnienie jest w rurach, a nie w zbiorniku moderatora.
            Sensor::Primary if k.heavy => home().map(|i| { let q = self.plan.plug(i, 1); [q.at[0] + 28.0 * q.dir[0], q.at[1]] }),
            Sensor::Primary => home().map(|i| on(i, 0.0, 0.3)),
            Sensor::Flux => self.plan.first(Kind::Core).map(|i| [i.at[0] - 18.0, i.center()[1] + 16.0]),
            Sensor::Fuel => self.plan.first(Kind::Core).map(|i| [i.at[0] - 18.0, i.center()[1] - 16.0]),
            Sensor::Vacuum => self.plan.first(Kind::Condenser).map(|i| on(i, 0.12, 1.0)),
            Sensor::Leak => main().map(|i| [i.center()[0] - 17.0, i.center()[1] + 40.0]),
            Sensor::Shut => main().map(|i| [i.center()[0] + 17.0, i.center()[1] + 40.0]),
            Sensor::Containment => self.plan.first(Kind::Containment).map(|i| on(i, 0.0, 0.5)),
            Sensor::Water if k.open => home().map(|i| on(i, 0.0, 0.6)),
            Sensor::Water => self.plan.first(Kind::Tower).or(self.plan.first(Kind::Sea)).map(|i| on(i, 0.0, 0.92)),
        }
    }
    /// Czym regula rusza: miejsca na rysunku.
    fn targets(&self, a: Act) -> Vec<V2> {
        let gear = |role: Role, kind: Kind| -> Vec<V2> {
            self.check.chains.iter().filter(|c| c.role == role).flat_map(|c| &c.gear).filter(|g| self.check.gear(g.0).0 == role).filter_map(|g| self.plan.item(g.0).filter(|i| i.kind == kind).map(|i| i.center())).collect()
        };
        let one = |k: Kind| self.plan.first(k).map(|i| i.center()).into_iter().collect::<Vec<_>>();
        match a {
            Act::Bypass => gear(Role::Bypass, Kind::Valve),
            Act::Relief | Act::Blow => gear(Role::Relief, Kind::Relief),
            Act::Isolate => gear(Role::Main, Kind::Valve),
            Act::Inject => one(Kind::Injection),
            Act::Scram | Act::Dump => one(Kind::Core),
            Act::StopTurbine => one(Kind::Turbine),
            Act::Start(c) | Act::Stop(c) => self.check.pumps.iter().filter(|p| p.of == c).filter_map(|p| self.chip_at(p.id)).collect(),
        }
    }

    /// Czujniki na rysunku. Najechanie pokazuje, co od nich zalezy. Zwraca prawde, gdy mysz jest nad ktoryms.
    pub(super) fn sensors(&mut self, k: &mut Ink, org: V2, inside: bool) -> bool {
        let Some(run) = &self.run else { return false };
        let (p, spec) = (&run.plant, run.plant.spec);
        if spec.engine.is_some() { return false }
        let s = self.scale * if self.small { 0.8 } else { 1.0 };
        let to = |q: V2| self.on(org, q);
        let mut found = None;
        // Palec wybiera to, co lezy blizej: stukniecie w srodek zaworu nie otwiera czujnika, ktory wisi tuz obok.
        let gear = if k.i.touch { self.plan.items.iter().filter(|i| i.kind.fitting() && i.kind != Kind::Joint).map(|i| { let c = to(i.center()); (k.i.mouse[0] - c[0]).hypot(k.i.mouse[1] - c[1]) }).fold(f32::MAX, f32::min) } else { f32::MAX };
        for q in Sensor::ALL.into_iter().filter(|q| q.fits(&spec)) {
            let mine: Vec<usize> = (0..p.rules.len()).filter(|&n| p.rules[n].on && p.rules[n].sensor == q && p.rules[n].act.fits(&spec, &self.check)).collect();
            if mine.is_empty() { continue }
            let Some(at) = self.probe(q, &spec) else { continue };
            let r = 11.0 * s;
            // Obok liczby, numeru pompy i innego czujnika znaczek sie odsuwa, a kreska pokazuje jego miejsce.
            let (from, c) = (to(at), roomy(&k.p.busy, to(at), r + 2.0 * s));
            let live = mine.iter().any(|&n| p.acts.get(n).is_some_and(|a| *a > 0.0));
            let reach = if k.i.touch { 22.0 * s } else { 14.0 * s };
            let over = inside && (k.i.mouse[0] - c[0]).hypot(k.i.mouse[1] - c[1]) < reach.min(gear);
            for &n in &mine {
                let on = p.acts.get(n).is_some_and(|a| *a > 0.0);
                if !(over || on) { continue }
                for t in self.targets(p.rules[n].act) {
                    let t = to(t);
                    let col = alpha(if on { ACCENT } else { LINE }, if over { 0.9 } else { 0.55 });
                    k.p.dash([c[0], c[1]], [t[0], c[1]], 2.0 * s, 9.0 * s, col);
                    k.p.dash([t[0], c[1]], [t[0], t[1]], 2.0 * s, 9.0 * s, col);
                }
            }
            k.p.busy.push([c[0] - r, c[1] - r, c[0] + r, c[1] + r]);
            if (c[0] - from[0]).hypot(c[1] - from[1]) > r { k.p.line(from, c, 1.5 * s, alpha(LINE, 0.7)) }
            k.p.disc(c[0], c[1], r + 1.5 * s, if live { INK } else { alpha(LINE, 0.9) });
            k.p.disc(c[0], c[1], r, if live { ACCENT } else { INK });
            k.p.center(c[0], c[1] + 5.5 * s, q.sign(), 16.0 * s, Bold, if live { INK } else { LINE });
            if over { found = Some((q, mine)) }
        }
        let Some((q, mine)) = found else { return false };
        let title = format!("{}: {}", tr(q.name(&spec)), show(q, q.read(p), &spec));
        let list: Vec<String> = mine.iter().take(3).map(|&n| format!("{} {} {}", tr(p.rules[n].act.name()), if p.rules[n].above { ">" } else { "<" }, show(q, p.rules[n].at as f64, &spec))).collect();
        let body = list.join("   ") + if mine.len() > 3 { "   …" } else { "" };
        self.tip(k, &title, &body, false);
        if k.i.click() {
            self.automation(true);
            self.rule = Some(mine[0]);
        }
        true
    }
}
