//! Burza i upal na dyzurze na ekranie: tablica w miejscu wykresu i to, co gra o niej mowi.

use super::*;
use crate::shift::Shift;
use crate::plant::{Wires, RUSH, STREETS};
use crate::storm::{Gust, Phase, Why, TESTS};

/// Miesiace: 1 miesiac, 2 miesiace, 5 miesiecy.
fn ago(n: u32) -> String {
    let t = match (n, n % 10) { (1, _) => "miesiąc temu", (_, 2..=4) if !(12..=14).contains(&n) => "miesiące temu", _ => "miesięcy temu" };
    format!("{n} {}", tr(t))
}

/// Pole tablicy: nazwa, dwa wiersze pod nia i ich kolor, czy swieci i czy da sie kliknac.
struct Cell {
    name: &'static str,
    rows: [String; 2],
    tint: Col,
    on: bool,
    live: bool,
    /// Pierwszy wiersz ostrzega.
    warn: bool,
}

impl App {
    /// Czy pod rysunkiem stoi tablica burzy.
    pub(super) fn stormy(&self) -> bool {
        self.run.as_ref().and_then(|r| r.shift.as_ref()).is_some_and(|d| !d.done && d.storm.as_ref().is_some_and(|q| q.board()))
    }
    /// Tablica burzy. Zwraca, gdzie na telefonie zaczyna sie miejsce na suwak mocy.
    pub(super) fn storm_board(&mut self, k: &mut Ink, w: f32, h: f32, helm: Option<R>) {
        let s = self.scale;
        let live = !self.menu && self.drawer.is_none();
        let finger = self.small || self.touched;
        let (tower, flat) = (helm.is_some() && self.upright, helm.is_some() && !self.upright);
        let [x0, y0, wide, tall] = helm.unwrap_or(if self.small { [10.0 * s, h - 224.0 * s, w - 20.0 * s, 142.0 * s] } else { [324.0 * s, h - 270.0 * s, w - 718.0 * s, 142.0 * s] });
        // Poswiata okien nie moze lezec na polach tablicy, wiec miasto rysuje sie przed nimi.
        if flat { self.town(k, w, h) }
        k.p.rect(x0, y0, wide, tall, 10.0 * s, WORK.panel);
        if !flat { self.town(k, w, h) }
        let town = self.town;
        let Some(r) = &mut self.run else { return };
        let p = &mut r.plant;
        let Some(d) = &mut r.shift else { return };
        let team = d.team;
        let Some(q) = &d.storm else { return };
        let told = q.phase == Phase::Told;
        let whole = p.streets.len() == STREETS;
        let mins = |t: f64| num((t / 60.0).max(0.0).ceil(), 0);
        let mw = |v: f64| format!("{} MW", num(v, 0));
        // Nowa dzielnica bierze na poczatku duzo wiecej niz potem.
        let (spare, next) = (p.spare_steam() * p.gross(), (1.0 + RUSH) * p.street);
        let head = match (told, p.wires) {
            (true, _) => format!("{} {} min", tr("Burza za"), mins(q.at - p.time)),
            (_, Wires::Down) => format!("{} {} min", tr("Linie zerwane, naprawa za"), mins(q.mended() - p.time)),
            // Ile dzielnic swieci, widac na rysunku miasta. Liczba zostaje tam, gdzie na rysunek nie ma miejsca.
            _ if town.is_none() => format!("{} {} / {STREETS}", tr("Dzielnice z prądem:"), p.streets.len()),
            _ => tr(if whole { "Całe miasto ma prąd" } else { "Obudź miasto" }).into(),
        };
        let cells = if told {
            let test = |n: usize| {
                let busy = team.filter(|t| t.0 == TESTS[n]);
                let (state, tint) = match (q.seen[n], busy) {
                    (true, _) => (tr("sprawdzone, działa").to_string(), GREEN),
                    (_, Some(t)) => (format!("{} {} min", tr("próba trwa, jeszcze"), mins(t.1 - p.time)), ACCENT),
                    _ => (tr(if finger { "Stuknij, aby zrobić próbę" } else { "Kliknij, aby zrobić próbę" }).to_string(), LINE),
                };
                Cell { name: TESTS[n].name(), rows: [if q.seen[n] { tr("ostatnia próba przed chwilą").into() } else { format!("{} {}", tr("ostatnia próba"), ago(q.months[n])) }, state], tint, on: busy.is_some(), live: team.is_none() && !q.seen[n], warn: false }
            };
            let mut v = vec![if q.able {
                let risk = q.risk.map(|w| w.advice());
                Cell { name: "Praca na własne potrzeby", warn: risk.is_some(), rows: [tr(risk.unwrap_or("Po burzy zasila tylko siebie")).into(), tr(if p.house { "włączona" } else if finger { "wyłączona, stuknij" } else { "wyłączona, kliknij" }).into()], tint: if p.house { GREEN } else { LINE }, on: p.house, live: true }
            } else {
                Cell { name: "Praca na własne potrzeby", rows: [tr("Bez obejścia turbiny się nie uda").into(), tr("blok zgaśnie razem z siecią").into()], tint: WORK.sub, on: false, live: false, warn: false }
            }];
            v.extend((0..q.places().len()).map(test));
            v
        } else {
            let ready = p.wires == Wires::Dead && p.steady_spin() && !whole;
            let short = p.wires == Wires::Dead && spare < next && !whole;
            vec![
                Cell { name: "Obroty turbiny", rows: [format!("{}%", num(100.0 * p.speed, 1)), tr(if p.speed < 0.985 { "za mało pary!" } else { "mają być blisko 100%" }).into()], tint: if p.speed < 0.985 { RED } else { WORK.sub }, on: false, live: false, warn: false },
                Cell { name: "Zapas pary", rows: [format!("{} {}", tr("na"), mw(spare)), tr(if short { "za mały: podnieś moc" } else { "idzie obejściem" }).into()], tint: if short { RED } else { GREEN }, on: false, live: false, warn: false },
                Cell { name: "Przyłącz dzielnicę", rows: [if whole { tr("wszystkie mają już prąd").into() } else { format!("{} {}", tr("na początku chce"), mw(next)) }, tr(if whole { "zaraz wróci zwykła sieć" } else if ready { if finger { "Stuknij, aby dać jej prąd" } else { "Kliknij, aby dać jej prąd" } } else if p.wires == Wires::Down { "czekaj na naprawę linii" } else { "czekaj na równe obroty" }).into()], tint: if ready { LINE } else { WORK.sub }, on: ready && !short, live: ready, warn: false },
            ]
        };
        // Na lezacym telefonie tablica zajmuje lewa czesc, a po prawej jest suwak.
        let room = if flat { 0.62 * wide } else { town.filter(|_| !tower).map_or(wide, |t| t[0] - x0) };
        let top = if flat { 26.0 } else if tower { town::TOWER } else { 38.0 } * s;
        k.name(x0 + 14.0 * s, y0 + if flat { 19.0 } else if tower { 24.0 } else { 26.0 } * s, &head, if flat { 16.0 } else { 20.0 }, room - if tower { 110.0 } else if flat { 28.0 } else { 120.0 } * s, ACCENT);
        if !tower && !flat {
            let c = Shift::clock(p.time);
            k.p.right(x0 + room - 14.0 * s, y0 + 27.0 * s, &c, 22.0 * s, Bold, LINE);
        }
        let gap = 6.0 * s;
        let (cols, rows) = if tower { (1, cells.len()) } else { (cells.len(), 1) };
        let area = if tower { 162.0 * s } else { tall - top - gap };
        let one = [(room - gap) / cols as f32 - gap, area / rows as f32 - if tower { gap } else { 0.0 }];
        let mut go = None;
        for (n, c) in cells.iter().enumerate() {
            let b = [x0 + gap + (n % cols) as f32 * (one[0] + gap), y0 + top + (n / cols) as f32 * (one[1] + gap), one[0], one[1]];
            k.p.rect(b[0], b[1], b[2], b[3], 7.0 * s, if c.live && k.over(b) { WORK.edge } else { WORK.deep });
            k.p.frame(b[0], b[1], b[2], b[3], 7.0 * s, if c.on { 2.5 } else { 1.5 } * s, if c.on { ACCENT } else { WORK.edge });
            let (x, free) = (b[0] + 10.0 * s, b[2] - 20.0 * s);
            if tower {
                // Nazwa z lewej, a stan pod nia: trzy pola musza sie zmiescic jedno pod drugim.
                k.name(x, b[1] + 20.0 * s, tr(c.name), 17.0, free * 0.52, LINE);
                let long = k.p.width(&c.rows[0], 15.0 * s, Medium).min(free * 0.46);
                k.name(x + free - long, b[1] + 20.0 * s, &c.rows[0], 15.0, free * 0.46, if c.warn { RED } else { WORK.sub });
                k.name(x, b[1] + 40.0 * s, &c.rows[1], 15.0, free, c.tint);
            } else {
                let y = if flat { [19.0, 38.0, 57.0] } else { [30.0, 56.0, 80.0] };
                k.name(x, b[1] + y[0] * s, tr(c.name), if flat { 15.0 } else { 17.0 }, free, LINE);
                k.name(x, b[1] + y[1] * s, &c.rows[0], if flat { 14.0 } else { 16.0 }, free, if c.warn { RED } else { WORK.sub });
                k.name(x, b[1] + y[2] * s, &c.rows[1], if flat { 14.0 } else { 16.0 }, free, c.tint);
            }
            if live && c.live && k.hit(b) { go = Some(n) }
        }
        match (told, go) {
            (true, Some(0)) => p.house = !p.house,
            (true, Some(n)) => { let now = p.time; d.send(TESTS[n - 1], now) }
            (false, Some(_)) => p.sync(),
            _ => return,
        }
        self.sounds.push((Snd::Click, 0.5, 1.0));
    }

    /// Ten sam dyzur jeszcze raz od zapowiedzi burzy.
    pub(super) fn relive(&mut self) {
        let Some(e) = self.eve.take() else { return };
        self.start();
        let Some(r) = &mut self.run else { return };
        r.restore(e.0);
        r.shift = Some(e.1);
    }
    /// Czemu blok zgasl w burzy: tego wylaczenia nie widac z samych wskaznikow.
    pub(super) fn why_dark(d: Option<&Shift>, p: &Plant) -> Option<&'static str> {
        d.and_then(|d| d.storm.as_ref()).filter(|q| q.phase == Phase::Lost && p.scram.is_some() && p.hole.is_none() && p.bare() < 0.02 && p.wet.ruin.is_none())?.why.map(Why::text)
    }
    /// Co zmienia przelaczenie mocy miedzy pretami a przeplywem. W lekcji mowi to karta.
    pub(super) fn flowing(&mut self) {
        let Some(r) = self.run.as_ref().filter(|_| self.lesson.is_none()) else { return };
        let t = if r.plant.by_flow { "Moc zmieniają teraz pompy. Tak rdzeń grzeje się równiej, a pompy zużywają mniej prądu. Poniżej ok. 75% mocy pomagają pręty." } else { "Moc zmieniają teraz same pręty, a pompy wracają do pełnego przepływu." };
        self.message = Some((tr(t).into(), 10.0));
    }
    /// Co gra mowi o upale i o przeplywie na poczatku dyzuru.
    pub(super) fn swelter(&mut self) {
        let over = self.check.over();
        if let Some(q) = self.run.as_mut().and_then(|r| r.shift.as_mut()?.heat.as_mut()) { q.know(over) }
        let Some(d) = self.run.as_ref().and_then(|r| r.shift.as_ref()) else { return };
        // Odbior i dyzur zaczynaja sie od pelnej mocy, wiec prognoza na popoludnie jest gotowa od razu.
        let grave = self.run.as_ref().is_some_and(|r| d.heat.as_ref().is_some_and(|q| q.grave(&r.plant)));
        let Some(peak) = d.heat.as_ref().map(|q| q.peak) else {
            if let (true, Some(m)) = (d.loose, &mut self.message) { m.0 = format!("{} {}", m.0, tr("Mocą może tu sterować także przepływ wody, który równiej grzeje rdzeń i oszczędza prąd na pompy: przełącznik jest przy mocy zadanej.")) }
            return;
        };
        let Some(m) = &mut self.message else { return };
        m.0 += &format!(" {} {} °C. {}", tr("Jest upał: jutro po południu będzie"), num(peak, 0), tr(if grave { "Ta chłodnia jest na to za mała: przy pełnej mocy automat odetnie turbinę, więc zmniejsz wtedy moc." } else { "Skraplacz będzie słabszy, a prądu mniej." }));
        m.1 = 20.0;
    }
    /// Co gra mowi o burzy. Czas zwalnia juz model, zeby nic nie stalo sie w jednej klatce.
    pub(super) fn weather(&mut self) -> bool {
        let small = self.small;
        let Some(r) = &mut self.run else { return false };
        let p = &r.plant;
        let Some(d) = &mut r.shift else { return false };
        if d.heat.as_mut().is_some_and(|q| std::mem::take(&mut q.news)) {
            self.message = Some((tr(if small { "Upał! Przy tej mocy automat odetnie po południu turbinę. Zmniejsz moc." } else { "Upał: chłodnia słabo studzi wodę i przy tej mocy ciśnienie w skraplaczu dojdzie po południu do 34 kPa, a wtedy automat odetnie turbinę. Zmniejsz moc zadaną, dopóki nie zrobi się chłodniej. Czas zwolnił do 1×." }).into(), 20.0));
            return true;
        }
        let Some(q) = &mut d.storm else { return false };
        let Some(news) = q.news else { return false };
        // Zapowiedz burzy zostaje w kopii, wiec powtorka zaczyna sie od niej.
        if news == Gust::Told { self.eve = Some(Box::new((p.clone(), d.clone()))) }
        let Some(q) = &mut d.storm else { return false };
        q.news = None;
        let burst = p.wet.ruin.is_some() || p.hung;
        // Prawdziwy powod: przed burza z prognozy, a po niej z tego, co sie stalo.
        let why = match news { Gust::Told if q.able => q.risk, Gust::Lost if q.tried && !burst => q.why, _ => None };
        // Na telefonie komunikat lezy nad rysunkiem i zabiera mu miejsce, wiec jest krotki.
        let pick = |long: &'static str, short: &'static str| if small { short } else { long };
        let t = match news {
            Gust::Told if q.able => pick("Idzie burza i za ok. pół godziny zerwie linie. Włączysz pracę na własne potrzeby? Uda się tylko z działającym obejściem. A gdy zatną się zawory szybkie, turbina się rozerwie. Zdążysz sprawdzić jedno urządzenie, więc popatrz na daty ostatnich prób. Czas zwolnił do 1×.", "Idzie burza! Włącz pracę na własne potrzeby i sprawdź zawór, którego najdłużej nikt nie próbował."),
            Gust::Told => pick("Idzie burza i za ok. pół godziny zerwie linie. Bez obejścia turbiny blok zgaśnie razem z siecią. Wyślij ekipę do zaworów szybkich turbiny, bo po utracie sieci muszą odciąć parę. Czas zwolnił do 1×.", "Idzie burza! Bez obejścia turbiny blok zgaśnie razem z siecią, ale sprawdź jeszcze zawory szybkie."),
            Gust::Freed(_) => "Zawór był zacięty, a ekipa go rozruszała. Teraz zadziała.",
            Gust::Fine(_) => "Próba udana: ten zawór działa. Na drugą próbę może nie starczyć czasu.",
            Gust::Alone => pick("Sieć zniknęła, miasto jest ciemne, a twój blok świeci. Turbina zasila tylko jego pompy, a reszta pary idzie obejściem do skraplacza. Nie zmniejszaj za bardzo mocy: przybywa ksenonu.", "Miasto jest ciemne, a twój blok zasila sam siebie. Nie zmniejszaj za bardzo mocy."),
            Gust::Lost if burst && !q.tried => "Sieć zniknęła, a zawory szybkie się zacięły. Para rozpędza turbinę, której nic nie hamuje.",
            Gust::Lost if q.tried && burst => "Zawory szybkie się zacięły i para rozpędza turbinę. Blok nie został na własnych potrzebach.",
            Gust::Lost if q.tried => "Blok nie został sam i zgasł. Dyżur skończy się za 10 minut.",
            Gust::Lost => pick("Sieć zniknęła, więc blok wyłączył się razem z nią. Pompy chłodzące rdzeń zasilają diesle. Dyżur skończy się za 10 minut.", "Blok wyłączył się razem z siecią. Rdzeń chłodzą pompy na diesle."),
            Gust::Wires => pick("Linie są całe, ale nikt nie daje w nie prądu. Możesz obudzić miasto. Najpierw podnieś moc zadaną, a potem przyłączaj dzielnice po jednej. Każda chce na początku dużo więcej prądu, a turbina nie może zwolnić.", "Linie są całe. Podnieś moc, a potem przyłączaj dzielnice po jednej."),
            Gust::Late => pick("Miasto ma już prąd z innej elektrowni. Połącz się z siecią przełącznikiem Sieć w panelu Sterowanie i wróć do pracy.", "Miasto ma prąd z innej elektrowni. Włącz Sieć w panelu Sterowanie."),
            Gust::Woken => "Całe miasto znowu świeci i obudził je twój blok. Teraz prowadź prąd za żółtą linią jak zwykle.",
        };
        let more = why.map_or(String::new(), |w| if news == Gust::Told { format!(" {} {}.", tr("Uwaga, teraz blok by nie przetrwał:"), tr(w.advice())) } else { format!(" {}", tr(w.text())) });
        self.message = Some((tr(t).to_string() + &more, 20.0));
        true
    }
}
