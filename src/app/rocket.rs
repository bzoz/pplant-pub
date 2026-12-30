//! Panele silnika statku: sterowanie, wskazniki, karta bebnow, kroki rozruchu i opis tego, co sie dzieje.

use super::*;
use crate::plant::rocket::{enthalpy, EDGE, G0, HALF, HOT, MELT, SHOCK};

/// Wskazniki silnika maja wlasne numery opisow, od tego miejsca.
const TOPIC: usize = 20;
/// Zero Celsjusza [K].
const ICE: f64 = 273.15;
/// Ciag, od ktorego silnik naprawde pcha statek [kN].
const PUSH: f64 = 5.0;

pub(super) const STAGES: [&str; 5] = ["Schłodź rury wodorem", "Uruchom reakcję", "Rozpędź turbopompę", "Rozgrzej gaz", "Wejdź na zadany ciąg"];

fn warm(k: f64) -> String {
    format!("{} °C", num(k - ICE, 0))
}
fn left(p: &Plant) -> f64 {
    p.rocket.tank / p.spec.engine.map_or(1.0, |e| e.tank)
}

impl App {
    pub(super) fn rocket_left(&mut self, k: &mut Ink, h: f32) -> f32 {
        let s = self.scale;
        let step = self.lesson.as_ref().and_then(|l| l.step());
        let snug = |name: &str, v: f64| step.map_or(v, |q| q.goal.snug(name, v));
        let bare = self.lesson.as_ref().is_some_and(|l| l.course().uses("Automat"));
        let Some(r) = &mut self.run else { return 0.0 };
        let p = &mut r.plant;
        let torn = p.rocket.burst.is_some();
        let (mut y, x, wide) = (128.0 * s, 28.0 * s, 244.0 * s);
        k.text(x, 114.0 * s, tr("Sterowanie"), 17.0, Medium, k.l.sub);
        let mut sw = |k: &mut Ink, name: &str, state: String, on: bool| {
            let hit = k.switch([14.0 * s, y, 272.0 * s, 56.0 * s], tr(name), &state, on);
            y += 62.0 * s;
            hit
        };
        if sw(k, "Automat", tr(if torn { "nie ma czym sterować" } else if p.auto { "prowadzi bębny i pompę" } else { "wyłączony, sterujesz sam" }).into(), p.auto) {
            p.auto = !p.auto;
            p.guard = !p.auto && !bare;
        }
        if !p.auto && !bare && sw(k, "Zabezpieczenia", tr(if p.guard { "same zrobią SCRAM" } else { "nie zrobią SCRAM" }).into(), p.guard) { p.guard = !p.guard }
        let e = &p.rocket;
        let state = if e.shut { tr("zacięty").to_string() } else if e.valve > 0.98 { tr("otwarty").into() } else if e.valve < 0.02 { tr("zamknięty").into() } else { format!("{}%", num(100.0 * e.valve, 0)) };
        if sw(k, "Zawór wodoru", state, e.open) { p.open_tank(!p.rocket.open) }
        let e = &p.rocket;
        let state = if torn { tr("urwana").to_string() } else if e.dead { tr("zepsuta").to_string() } else if e.spin && e.wet() < 0.5 && e.valve > 0.5 { tr("zasysa parę").into() } else if e.pump > 0.01 { format!("{} {}%", tr("obroty"), num(100.0 * e.pump, 0)) } else { tr("stoi").into() };
        if sw(k, "Turbopompa", state, e.spin) { p.spin_up(!p.rocket.spin) }
        y += 26.0 * s;
        let off = p.scram.is_some() || torn;
        if p.auto || off {
            let value = if torn { tr("brak").to_string() } else if off { tr("silnik wyłączony").to_string() } else { format!("{}%", num(100.0 * p.target, 0)) };
            if let Some(v) = k.slider(20, &mut self.drag, x, y, wide, tr("Ciąg zadany"), &value, p.target as f32) { p.target = snug("Ciąg zadany", (v as f64).max(0.2)) }
        } else {
            let held = r.rods_goal < p.rods - 1.0e-3 && p.block().is_some();
            let value = format!("{}{}°", if held { tr("blokada, ") } else { "" }, num(p.rocket.angle(), 0));
            if let Some(v) = k.slider(21, &mut self.drag, x, y, wide, tr("Obrót bębnów"), &value, 1.0 - r.rods_goal as f32) { r.rods_goal = 1.0 - snug("Obrót bębnów", v as f64 * HALF) / HALF }
            y += 58.0 * s;
            if let Some(v) = k.slider(22, &mut self.drag, x, y, wide, tr("Gaz do turbiny pompy"), &format!("{}%", num(100.0 * p.rocket.throttle, 0)), p.rocket.throttle as f32) { p.rocket.throttle = snug("Gaz do turbiny pompy", v as f64) }
        }
        y += 48.0 * s;
        let b = [14.0 * s, y, 272.0 * s, 58.0 * s];
        scram(k, p, b);
        y += 92.0 * s;
        k.text(x, y, tr("Wywołaj awarię"), 17.0, Medium, k.l.sub);
        y += 14.0 * s;
        // W niskim oknie przyciski sa nizsze, zeby nie zaslonily dwoch dolnych.
        let each = if self.small { 48.0 } else { ((h - 80.0 * s - y) / 6.0 / s).clamp(34.0, 48.0) };
        let mut act = |k: &mut Ink, t: &str, on: bool| {
            let b = [14.0 * s, y, 272.0 * s, (each - 6.0) * s];
            let hit = k.button(b, tr(t), on);
            k.mark(b, tr(t));
            y += each * s;
            hit
        };
        let mut late = false;
        let e = &p.rocket;
        let faults: [(&str, bool, fn(&mut Plant)); 4] = [("Staje turbopompa", e.dead && !torn, Plant::fail_pump), ("Zacięty bęben", e.jam.is_some(), Plant::fail_drum), ("Wyciek wodoru", e.leak, Plant::fail_pipe), ("Zacięty zawór", e.shut, Plant::fail_valve)];
        for (name, on, fail) in faults {
            if act(k, name, on) { if torn { late = true } else { fail(p) } }
        }
        let rush = act(k, "Za szybki rozruch", p.rocket.hasty);
        if act(k, "Bębny obracają się naraz", p.rocket.wild || torn) {
            if torn { late = true } else {
                p.fail_drums();
                // Wszystko trwa ulamek sekundy, wiec szybszy czas pokazalby juz tylko wrak.
                if p.rocket.wild { r.speed = r.speed.min(1.0) }
            }
        }
        if late { self.message = Some((tr("Silnik już się rozerwał. Naciśnij Od nowa.").into(), 5.0)) }
        if self.small {
            self.page_buttons(k, y + 10.0 * s);
            y += 64.0 * s;
        }
        let again = k.button([14.0 * s, h - 66.0 * s, 132.0 * s, 44.0 * s], tr("Od nowa"), false);
        let cold = self.lesson.as_ref().is_none_or(|l| l.course().uses("Rozruch")) && k.button([154.0 * s, h - 66.0 * s, 132.0 * s, 44.0 * s], tr("Rozruch"), false);
        if again { self.start() } else if cold { self.start_cold() } else if rush { if let Some(e) = self.run.as_mut().map(|r| &mut r.plant.rocket).filter(|e| e.hasty) { e.hasty = false } else { self.rush() } }
        y
    }
    /// Rozruch, w ktorym nikt nie pilnuje tempa grzania: rury sa juz zimne, a pompa wlaczona.
    pub fn rush(&mut self) {
        self.start_cold();
        let Some(r) = &mut self.run else { return };
        let p = &mut r.plant;
        p.rocket.hasty = true;
        p.open_tank(true);
        p.run(20.0);
        p.spin_up(true);
        self.message = Some((tr("Automat grzeje teraz rdzeń tak szybko, jak się da. Patrz na tempo grzania na karcie bębnów.").into(), 9.0));
    }

    pub(super) fn rocket_right(&mut self, k: &mut Ink, w: f32, h: f32) -> f32 {
        let s = self.scale;
        let l = k.l;
        let Some(r) = &self.run else { return 0.0 };
        let (p, e) = (&r.plant, &r.plant.rocket);
        let (x, wide) = (w - 344.0 * s, 318.0 * s);
        let mut y = 120.0 * s;
        k.text(x, y, tr("Ciąg silnika"), 17.5, Medium, l.sub);
        y += 62.0 * s;
        let end = k.text(x, y, &num(e.thrust, if e.thrust < 9.95 { 1 } else { 0 }), 66.0, Bold, l.text);
        k.text(end + 14.0 * s, y, "kN", 25.0, Medium, l.sub);
        if k.hit([x, y - 60.0 * s, wide, 70.0 * s]) { self.topic = TOPIC }
        y += 44.0 * s;
        let (v, u) = watts(p.power());
        let torn = e.burst.is_some();
        let mut rows: [(&str, String, usize, Col, bool); 8] = [
            ("Moc reaktora", format!("{v} {u}"), 0, ACCENT, p.power() > 1.15 * p.spec.rated),
            ("Przepływ wodoru", format!("{} kg/s", num(e.flow, 2)), 2, hex(0x4DA3FF), p.power() > 0.1 * p.spec.rated && e.flow < 0.4 * p.spec.core_flow * p.power() / p.spec.rated),
            ("Gaz przed dyszą", warm(e.chamber), 7, hex(0xFFE6BF), e.chamber > HOT + 120.0),
            ("Najgorętsze paliwo", warm(e.peak), 6, hex(0xFF7A3C), e.peak > EDGE),
            ("Impuls właściwy", format!("{} s", num(e.isp, 0)), 4, hex(0xF2A6C8), false),
            ("Wodór w zbiorniku", format!("{} t", num(e.tank / 1000.0, 1)), 3, hex(0x63D2E0), left(p) < 0.06),
            ("Zysk prędkości", if e.gained < 1000.0 { format!("{} m/s", num(e.gained, 0)) } else { format!("{} km/s", num(e.gained / 1000.0, 2)) }, 5, hex(0x8FD694), false),
            ("Obrót bębnów", format!("{}°", num(e.angle(), 0)), 8, hex(0xB79BE8), e.jam.is_some()),
        ];
        if torn {
            // Tych czesci juz nie ma. Zamiast bebnow widac, jak wysoko skoczyla moc; krzywa jest w skali logarytmicznej.
            for n in [2, 4] { (rows[n].1, rows[n].4) = (tr("brak").into(), false) }
            let (v, u) = watts(p.peak);
            rows[7] = ("Szczyt mocy", format!("{v} {u}"), 9, hex(0xB79BE8), true);
        }
        let topic = if (TOPIC..TOPIC + 9).contains(&self.topic) { self.topic } else { TOPIC };
        let each = if self.small { 96.0 } else { ((h / s - 226.0 - 330.0) / rows.len() as f32).clamp(66.0, 96.0) };
        for (n, (name, value, col, c, bad)) in rows.into_iter().enumerate() {
            let b = [x - 12.0 * s, y - 24.0 * s, wide + 24.0 * s, (each - 4.0) * s];
            if topic == TOPIC + 1 + n { k.p.rect(b[0], b[1], b[2], b[3], 8.0 * s, l.deep) } else if k.over(b) { k.p.rect(b[0], b[1], b[2], b[3], 8.0 * s, alpha(l.edge, 0.5)) }
            k.text(x, y, tr(name), 18.5, Medium, l.text);
            k.p.right(x + wide, y, &value, 20.0 * s, Bold, if bad { RED } else { l.text });
            spark(k.p, &r.history, col, [x, y + 14.0 * s, wide, (each - 54.0) * s], c, s, None);
            // Suwak bebnow po lewej nazywa sie tak samo i to jego pokazuje lekcja.
            if name != "Obrót bębnów" { k.mark(b, tr(name)) }
            if k.hit(b) { self.topic = TOPIC + 1 + n }
            y += each * s;
        }
        y += 14.0 * s;
        k.text(x, y, tr("Co się dzieje"), 21.0, Bold, l.text);
        y = k.p.wrap(x, y + 32.0 * s, wide, tr(tale(p)), 18.0 * s, hex(0xC9D5EA)) + 20.0 * s;
        if let Some(t) = self.lifeline() {
            k.text(x, y, tr("Co zrobić"), 21.0, Bold, GREEN);
            y = k.p.wrap(x, y + 32.0 * s, wide, tr(t), 18.0 * s, l.text) + 20.0 * s;
        }
        k.text(x, y, tr("Skąd ta liczba?"), 19.0, Bold, ACCENT);
        let (law, with) = match topic - TOPIC {
            8 if torn => ("Tyle razy moc przekroczyła pełną moc silnika. Skok trwał kilka setnych sekundy", { let ((a, b), (c, d)) = (watts(p.peak), watts(p.spec.rated)); format!("{a} {b} / {c} {d} = {}", num(p.peak / p.spec.rated, 0)) }),
            n if torn && [3, 5].contains(&n) => (origin(p, n).0, tr("brak").into()),
            n => origin(p, n),
        };
        y = k.p.wrap(x, y + 30.0 * s, wide, tr(law), 17.5 * s, l.text);
        if y < h - 20.0 * s || self.small { y = k.p.wrap(x, y + 4.0 * s, wide, &with, 17.0 * s, l.sub); }
        y
    }

    /// Przekroj reaktora od strony zbiornika: rdzen, a wokol niego dwanascie bebnow z plyta boru.
    pub(super) fn drum_card(&mut self, k: &mut Ink, h: f32) {
        let Some(card) = self.map_card(h) else { return };
        let Some(r) = &self.run else { return };
        let (p, e) = (&r.plant, &r.plant.rocket);
        let s = self.scale;
        k.p.rect(card[0], card[1], card[2], card[3], 10.0 * s, alpha(WORK.panel, 0.94));
        k.mark(card, tr("Bębny"));
        k.text(card[0] + 16.0 * s, card[1] + 30.0 * s, tr("Bębny wokół rdzenia"), 18.0, Bold, LINE);
        let c = [card[0] + 98.0 * s, card[1] + 146.0 * s];
        k.p.disc(c[0], c[1], 86.0 * s, hex(0x5C6B70));
        k.p.ring(c[0], c[1], 86.0 * s, 2.0 * s, LINE);
        // Barwa rdzenia idzie za temperatura.
        let torn = e.burst.is_some();
        let t = ((e.peak - 700.0) / 2200.0).clamp(0.0, 1.0) as f32;
        let glow = if t < 0.5 { blend(hex(0x2A2F3A), hex(0xE2481F), 2.0 * t) } else { blend(hex(0xE2481F), hex(0xFFF0C0), 2.0 * t - 1.0) };

        k.p.disc(c[0], c[1], 43.0 * s, INK);
        for q in -2i32..=2 {
            for n in (-2i32).max(-q - 2)..=2.min(2 - q) {
                let at = [c[0] + 16.0 * s * (q as f32 + n as f32 / 2.0), c[1] + 14.0 * s * n as f32];
                // Topi sie od srodka, bo tam jest najgorecej.
                let left = !torn && e.slag < match q * q + q * n + n * n { 0 => 0.05, 1 => 0.35, _ => 0.75 };
                if left { k.p.disc(at[0], at[1], 7.0 * s, glow) }
            }
        }
        for (n, a) in e.drums.iter().enumerate() {
            let way = std::f32::consts::TAU * n as f32 / e.drums.len() as f32 - std::f32::consts::FRAC_PI_2;
            let at = [c[0] + 64.0 * s * way.cos(), c[1] + 64.0 * s * way.sin()];
            if torn { k.p.disc(at[0], at[1], 14.0 * s, blend(INK, hex(0x5C6B70), 0.35)); continue }
            let stuck = e.jam == Some(n);
            k.p.disc(at[0], at[1], 15.0 * s, if stuck { RED } else { INK });
            k.p.disc(at[0], at[1], 13.0 * s, hex(0xB9C8C4));
            // Bor zajmuje jedna trzecia obwodu; przy zerze patrzy na rdzen.
            let face = way + std::f32::consts::PI + (*a as f32).to_radians();
            let pt = |v: f32| [at[0] + 9.5 * s * v.cos(), at[1] + 9.5 * s * v.sin()];
            for m in 0..6 { k.p.line(pt(face - 1.05 + 0.35 * m as f32), pt(face - 0.70 + 0.35 * m as f32), 6.0 * s, hex(0x2B2433)) }
            k.p.disc(pt(face)[0], pt(face)[1], 2.6 * s, ACCENT);
        }
        let (x, end) = (card[0] + 200.0 * s, card[0] + card[2] - 14.0 * s);
        let mut y = card[1] + 68.0 * s;
        let pcm = p.rho * 1.0e5;
        let rate = if e.haste.abs() < 0.5 { 0.0 } else { e.haste };
        let (v, u) = watts(p.peak);
        let rows = [("Reaktywność", format!("{} pcm", num(if pcm.abs() < 0.5 { 0.0 } else { pcm }, 0)), pcm > 600.0), ("Tempo grzania", format!("{} °C/s", num(rate, 0)), rate > SHOCK), ("Popękane paliwo", format!("{}%", num(100.0 * e.cracks, 0)), e.cracks > 0.01)];
        for (name, value, bad) in if torn { vec![("Szczyt mocy", format!("{v} {u}"), true)] } else { rows.to_vec() } {
            k.text(x, y, tr(name), 15.0, Medium, WORK.sub);
            k.p.right(end, y + 23.0 * s, &value, 18.0 * s, Bold, if bad { RED } else { LINE });
            y += 54.0 * s;
        }
        k.text(card[0] + 16.0 * s, card[1] + card[3] - 14.0 * s, tr(if torn { "Rdzeń i bębny odleciały." } else { "Ciemna płyta z borem łapie neutrony." }), 15.5, Regular, WORK.sub);
    }

    /// Klikniecie zaworu, pompy albo reflektora. Oddaje, czy cos bylo pod kursorem.
    pub(super) fn rocket_touch(&mut self, k: &mut Ink, m: V2, slack: f32) {
        let click = k.i.click();
        let valve = self.gear_at(m, slack).is_some_and(|i| i.kind == Kind::Valve && self.check.gear(i.id).0 == Role::Suction);
        let on = |q: Kind| self.plan.first(q).is_some_and(|i| i.holds(m));
        let (pump, drums) = (on(Kind::Turbopump), on(Kind::Reflector));
        let Some(r) = &mut self.run else { return };
        let p = &mut r.plant;
        // Po wybuchu z tych czesci zostal tylko zawor.
        let whole = p.rocket.burst.is_none();
        let (name, text) = if valve {
            if click { p.open_tank(!p.rocket.open) }
            ("Zawór wodoru", if p.rocket.shut { "Zawór się zaciął. Wyłącz awarię po lewej, aby go naprawić." } else if p.rocket.open { "Kliknij, aby zamknąć zawór." } else { "Kliknij, aby otworzyć zawór." })
        } else if pump && whole {
            if click { p.spin_up(!p.rocket.spin) }
            ("Turbopompa", if p.rocket.dead { "Pompa się zepsuła. Wyłącz awarię po lewej, aby ją naprawić." } else if p.rocket.spin { "Kliknij, aby zatrzymać pompę." } else { "Kliknij, aby włączyć pompę." })
        } else if drums && whole {
            if click { self.map = !self.map }
            ("Reflektor z bębnami", if self.map { "Kliknij, aby schować kartę bębnów." } else { "Kliknij, aby zobaczyć wszystkie bębny." })
        } else { return };
        if click { self.sounds.push((Snd::Click, 0.5, 1.0)) }
        self.tip(k, tr(name), tr(text), false);
    }
}

/// Podpowiedz do kroku rozruchu i liczba, na ktora trzeba patrzec.
pub(super) fn coach(r: &Run, now: Option<usize>) -> (&'static str, String) {
    let (p, e) = (&r.plant, &r.plant.rocket);
    let hint = match now {
        _ if e.burst.is_some() => "Silnik się rozerwał. Naciśnij Rozruch, a dostaniesz cały i zimny.",
        _ if e.slag > 0.0 => "Tego rdzenia nie da się już uratować. Naciśnij Rozruch i spróbuj wolniej.",
        _ if p.scram.is_some() && e.peak > 600.0 => "Silnik się wyłączył. Poczekaj, aż resztka wodoru ochłodzi rdzeń, i skasuj SCRAM.",
        _ if p.scram.is_some() => "Silnik się wyłączył. Usuń przyczynę, skasuj SCRAM i spróbuj jeszcze raz.",
        None if p.auto => "Gotowe. Automat trzyma zadany ciąg, dopóki starczy wodoru.",
        None => "Gotowe. Trzymaj paliwo poniżej 2680 °C: po każdej zmianie bębnów albo pompy sprawdź temperaturę.",
        Some(0) if !e.open => "Otwórz Zawór wodoru po lewej. W ciepłych rurach wodór wrze, a pompa nie umie tłoczyć pary.",
        Some(0) => "Ciekły wodór ma -253 °C i schładza rury. Poczekaj, aż przestanie w nich wrzeć.",
        Some(1) if p.auto => "Automat obraca bębny borem od rdzenia. Coraz więcej neutronów wraca do uranu.",
        Some(1) => "Obracaj bębny po trochu, do około 90°. Reaktywność ma być dodatnia, ale poniżej 400 pcm.",
        Some(2) if !e.spin => "Włącz Turbopompę po lewej. Ruszy ją gaz, który ogrzał się w dyszy i reflektorze.",
        Some(2) => "Im cieplejszy reflektor, tym mocniej gaz kręci turbiną, a ta pompą.",
        Some(3) if p.auto => "Automat grzeje gaz o 45 °C na sekundę. Przy 80 °C na sekundę paliwo zaczęłoby pękać.",
        Some(3) => "Dodawaj na zmianę wodoru i mocy. Paliwo ma się grzać wolniej niż 80 °C na sekundę.",
        _ if p.auto => "Automat rozpędza pompę, a za przepływem rośnie moc i ciąg.",
        _ => "Zwiększaj przepływ, a bębnami trzymaj temperaturę gazu blisko 2430 °C.",
    };
    let value = match now {
        Some(0) => warm(e.pipe),
        Some(1) => format!("{} pcm", num(p.rho * 1.0e5, 0)),
        Some(2) => format!("{}%", num(100.0 * e.pump, 0)),
        Some(3) => warm(e.chamber),
        Some(_) => format!("{} kN", num(e.thrust, 0)),
        None => String::new(),
    };
    (hint, value)
}

/// Jedno zdanie o tym, co teraz najwazniejsze w silniku.
fn tale(p: &Plant) -> &'static str {
    let e = &p.rocket;
    let off = p.scram.is_some();
    let flows = e.flow > 0.02 * p.spec.core_flow;
    if let Some(t) = e.burst {
        if p.time - t < 40.0 {
            return match p.peak / p.spec.rated {
                k if k > 1000.0 => "Bębny odsłoniły rdzeń w ułamku sekundy i moc skoczyła ponad tysiąc razy. Paliwo zamieniło się w parę i rozerwało silnik. To nie był wybuch jak z bomby atomowej: kawałki rdzenia rozleciały się i reakcja sama zgasła.",
                k if k > 100.0 => "Bębny odsłoniły rdzeń w ułamku sekundy i moc skoczyła ponad sto razy. Paliwo zamieniło się w parę i rozerwało silnik. To nie był wybuch jak z bomby atomowej: kawałki rdzenia rozleciały się i reakcja sama zgasła.",
                _ => "Bębny odsłoniły rdzeń w ułamku sekundy i moc nagle skoczyła. Paliwo zamieniło się w parę i rozerwało silnik. To nie był wybuch jak z bomby atomowej: kawałki rdzenia rozleciały się i reakcja sama zgasła.",
            };
        }
        if e.valve > 0.05 && e.tank > 0.0 { return "Z urwanej rury wodór ucieka w próżnię. Nie zapali się, bo w kosmosie nie ma tlenu. Zbiornik ocalał, bo zasłoniła go tarcza." }
        return if e.peak > 900.0 { "Resztki paliwa na tarczy jeszcze się żarzą. Nic ich nie chłodzi, więc oddają ciepło tylko przez promieniowanie." } else { "Został zimny wrak. Odłamki lecą dalej po prostych, bo w próżni nic ich nie zatrzyma." };
    }
    if e.wild { return if e.slag > 0.0 { "Bębny obróciły się do końca, ale z rdzenia zostało za mało, żeby reakcja znów ruszyła." } else { "Wszystkie bębny naraz odsłaniają rdzeń. Moc rośnie szybciej, niż ktokolwiek zdąży zareagować." } }
    // Stopione paliwo, ktore juz nie plynie.
    if e.slag > 0.0 && e.peak < MELT {
        let solid = e.peak < 1000.0;
        if e.slag >= 0.3 { return if solid { "Stopiony rdzeń zastygł w ciemną bryłę bez kształtu. Reakcja już w nim nie ruszy, a z dyszy może lecieć najwyżej zimny wodór." } else { "Stopiony rdzeń przestał płynąć i zastyga. Reakcja zgasła, ale bryła długo jeszcze będzie gorąca." } }
        if !off && p.neutrons > 0.01 { return "Część paliwa stopiła się i zastygła w kanałach. Reszta rdzenia dalej pracuje, ale gorzej się chłodzi." }
        return if !solid { "Paliwo już się nie topi, ale dalej jest gorące. Stopiona część zastyga między prętami." } else if flows { "Stopiona część rdzenia zastygła w ciemne bryły. Nic już nie grzeje wodoru, więc z dyszy leci zimny gaz i prawie nie pcha statku." } else { "Stopiona część rdzenia zastygła w ciemne bryły. Tego silnika nie da się już uruchomić." };
    }
    if e.slag >= 0.3 { return "Rdzeń stracił kształt i wypływa przez dyszę. Reakcja sama zgasła, bo stopiony uran nie trzyma się razem. To nie jest wybuch jądrowy." }
    if e.slag > 0.0 { return if off { "Paliwo się topi, choć reakcja już zgasła. Topi je ciepło, które rdzeń oddaje jeszcze długo po wyłączeniu, a wodoru do chłodzenia jest za mało." } else { "Paliwo się topi. Wodór zabiera mniej ciepła, niż daje reakcja." } }
    if e.haste > SHOCK { return "Środek prętów rozszerza się szybciej niż brzeg, więc paliwo pęka. Odłamki porywa wodór i wynosi przez dyszę." }
    if e.peak > EDGE { return "Paliwo jest za gorące. Wodór reaguje z węglem w prętach i wyżera je od środka kanałów." }
    if e.tank <= 0.0 { return if e.peak > 1000.0 { "Wodór się skończył i nic nie chłodzi rdzenia. Ciepło ucieka już tylko promieniowaniem." } else { "Wodór się skończył. Bez niego silnik już nie zadziała, choć uranu starczyłoby na wiele lotów." } }
    if e.dead && !off { return "Turbopompa stoi. Do rdzenia płynie tylko tyle wodoru, ile wypchnie samo ciśnienie w zbiorniku, czyli kilka procent." }
    if e.shut && !flows { return "Zawór jest zamknięty, więc żaden wodór nie płynie. Rdzeń może oddawać ciepło tylko promieniowaniem." }
    if e.leak && e.valve > 0.1 { return "Z pękniętej rury ucieka trzy kilogramy wodoru na sekundę. Nie zapali się, bo w kosmosie nie ma tlenu, ale tego zapasu zabraknie do lotu." }
    if off && p.neutrons < 0.05 {
        if e.peak < 600.0 { return "Silnik jest wyłączony i chłodny. Można go uruchomić jeszcze raz." }
        if flows || e.cooling() { return "Reakcja zgasła, ale produkty rozpadu dalej grzeją paliwo. Resztka wodoru zabiera to ciepło i przy okazji daje słaby ciąg." }
        return "Reakcja zgasła, a rdzeń stygnie. Gdy znów się nagrzeje, automat przepuści kolejną porcję wodoru.";
    }
    if off { return "Bębny odwróciły bor do rdzenia i reakcja gaśnie w parę sekund." }
    if e.jam.is_some() { return "Jeden bęben obrócił się do końca i tam został. Reszta odwróciła się trochę mocniej, ale strona przy zaciętym bębnie grzeje się bardziej, więc automat obniża temperaturę gazu." }
    if p.starting {
        if !e.open { return "Silnik jest zimny, a bębny zwrócone borem do rdzenia. Zbiornik oddziela od niego zamknięty zawór." }
        if e.wet() < 0.9 { return "Pierwszy wodór wrze w ciepłych rurach i ucieka dyszą jako zimna para. Rury stygną z każdą sekundą." }
        if p.neutrons < 1.0e-4 { return "Bębny odsłaniają beryl, który odbija neutrony z powrotem do uranu. Reakcja rozkręca się od bardzo małej mocy." }
        if !e.spin { return "Rdzeń jest już ciepły, a wodór płynie pod samym ciśnieniem zbiornika. Większa moc musi poczekać na pompę." }
        return "Wodór zabiera ciepło dyszy i reflektorowi, kręci turbiną pompy i wpada do rdzenia. Im jest cieplejszy, tym szybciej kręci się pompa.";
    }
    if e.thrust < PUSH { return "Silnik prawie nie pcha: przez rdzeń płynie za mało wodoru." }
    if p.target < 0.6 { return "Mniejszy przepływ to mniejszy ciąg, ale gaz jest tak samo gorący, więc każdy kilogram wodoru pcha prawie tak samo dobrze." }
    "Reaktor nie spala wodoru, tylko go ogrzewa. Lekki, gorący gaz ucieka dyszą dwa razy szybciej niż spaliny zwykłej rakiety, więc na ten sam lot potrzeba dużo mniej paliwa."
}

/// Wzor na wskaznik i ten sam wzor z liczbami.
fn origin(p: &Plant, n: usize) -> (&'static str, String) {
    let e = &p.rocket;
    let v = e.isp * G0;
    let (mw, unit) = watts(p.power());
    let heat = (e.gulp() - enthalpy(20.0)) / 1000.0;
    match n {
        0 => ("Ciąg = przepływ gazu × jego prędkość", format!("{} kg/s × {} km/s = {} kN", num(e.flow, 2), num(v / 1000.0, 2), num(e.thrust, 1))),
        1 => ("Prawie cała moc idzie na ogrzanie wodoru: przepływ × ciepło, które zabiera kilogram", if e.flow > 0.01 { format!("{} kg/s × {} MJ/kg = {} MW, {} {mw} {unit}", num(e.flow, 2), num(heat, 1), num(e.flow * heat, 0), tr("a rdzeń daje")) } else { format!("{} {mw} {unit}", tr("Bez przepływu ciepło zostaje w rdzeniu:")) }),
        2 => if e.pump > 0.08 { ("Przepływ = obroty pompy × wydajność przy pełnych obrotach", format!("{}% × {} kg/s", num(100.0 * e.pump, 0), num(if e.pump > 0.0 { e.flow / e.pump } else { 0.0 }, 1))) } else { ("Bez pompy wodór pcha tylko lekkie ciśnienie w zbiorniku: około 5% pełnego przepływu", format!("{} kg/s", num(e.flow, 2))) },
        3 => ("Temperatura gazu = temperatura, przy której wodór unosi całe ciepło rdzenia. Mniej wodoru albo więcej mocy to goręcej", if e.flow > 0.01 { format!("{mw} {unit} / {} kg/s = {} MJ/kg, {} {}", num(e.flow, 2), num(p.power() / e.flow, 1), tr("czyli"), warm(e.chamber)) } else { warm(e.chamber) }),
        4 => ("Ciepło musi wypłynąć ze środka pręta do kanału, więc paliwo jest gorętsze od gazu. Od 2680 °C wyżera je wodór, a od 2830 °C się topi", format!("{} + {} °C, {} {} °C", warm(e.chamber), num(e.peak - e.chamber, 0), tr("do granicy"), num(if e.peak < EDGE { EDGE } else { MELT } - e.peak, 0))),
        5 => ("Impuls właściwy = prędkość gazu / 9,81 m/s². Rośnie z pierwiastkiem temperatury, a najlepszy jest najlżejszy gaz", format!("{} m/s / 9,81 m/s² = {} s", num(v, 0), num(e.isp, 0))),
        6 => ("Czas pracy = wodór w zbiorniku / przepływ. Automat zostawia 5% na ochłodzenie rdzenia", if e.flow > 0.01 { format!("{} t / {} kg/s = {} min", num(e.tank / 1000.0, 1), num(e.flow, 2), num(e.tank / e.flow / 60.0, 0)) } else { format!("{} t", num(e.tank / 1000.0, 1)) }),
        7 => {
            let (ship, tank) = p.spec.engine.map_or((1.0, 1.0), |k| (k.ship, k.tank));
            let (a, b) = ((ship + tank) / 1000.0, (ship + e.tank) / 1000.0);
            ("Zysk prędkości = prędkość gazu × ln(masa na starcie / masa teraz). To wzór Ciołkowskiego", format!("{} km/s × ln({} t / {} t)", num(v / 1000.0, 2), num(a, 1), num(b, 1)))
        }
        _ => ("Bęben stoi borem do rdzenia przy 0°, a berylem przy 180°. Część odsłonięcia = (1 − cos kąta) / 2", format!("(1 − cos {}°) / 2 = {}%", num(e.angle(), 0), num(100.0 * e.bright(), 0))),
    }
}
