//! Obsluga paliwa: przyciski suwnicy, licznik neutronow, rady i komunikaty. Kamera i klikanie w rysunek sa w `refuel.rs`.

use super::*;
use crate::hall::*;
use crate::lesson::To;

const WARN: Col = hex(0xF0A23A);
/// Przycisk, ktory otwiera obsluge paliwa, i ten, ktory z niej wraca.
pub(crate) const FUEL: &str = "Wymiana paliwa";
pub(crate) const LEAVE: &str = "Sterowanie elektrownią";
const VIEWS: [&str; 5] = ["Za hakiem", "Całość", "Reaktor", "Basen", "Plac"];
/// Przyciski na telefonie.
const ROW: f32 = 46.0;

fn years(days: f64) -> String {
    if days < 365.0 { span(days) } else { format!("{} {}", num(days / 365.0, 1), tr("lat")) }
}
fn tone(k: f64, limit: f64) -> Col {
    if k >= 1.0 { RED } else if k >= limit { WARN } else { GREEN }
}

#[derive(Clone, Copy, PartialEq)]
enum Do {
    Leave,
    Grab,
    Open,
    Close,
    Order,
    Cask,
    Boron,
    Later,
    View(usize),
}

impl App {
    pub fn in_hall(&self) -> bool {
        self.run.as_ref().and_then(|r| r.hall.as_ref()).is_some_and(|h| h.inside)
    }
    /// Przelacza panele miedzy elektrownia a obsluga paliwa. Rysunek zostaje ten sam, tylko kamera podjezdza.
    pub fn enter(&mut self, on: bool) {
        let Some(h) = self.run.as_mut().and_then(|r| r.hall.as_mut()) else { return };
        h.inside = on;
        self.glide = GLIDE;
        self.drawer = None;
        self.rules = false;
        self.breaking = false;
        self.fit = true;
        self.bay = 0;
        self.message = None;
    }

    /// Nastepny ruch, o ktory prosi lekcja.
    pub(crate) fn next(&self) -> To {
        let Some(Goal::Crane(_, to)) = self.lesson.as_ref().and_then(|l| l.step()).map(|s| &s.goal) else { return To::Wait };
        let Some((h, p)) = self.run.as_ref().and_then(|r| Some((r.hall.as_ref()?, &r.plant))) else { return To::Wait };
        match to(h, p) {
            // Hak juz jedzie i na koncu sam zrobi swoje.
            To::Spot(s) if h.busy.is_some() || h.then && h.goal.is_some_and(|g| g.0 == Some(s)) => To::Wait,
            To::Press(_) if h.busy.is_some() => To::Wait,
            t => t,
        }
    }
    /// Miejsce, ktore lekcja teraz podswietla.
    pub fn target(&self) -> Option<Spot> {
        if self.menu || !self.in_hall() || self.lesson.as_ref()?.step()?.goal.trouble(self).is_some() { return None }
        match self.next() { To::Spot(s) => Some(s), _ => None }
    }
    /// Czy hak juz tam jedzie, wiec nastepne klikniecie chwyci albo pusci.
    pub(super) fn again_there(&self) -> bool {
        self.target().is_some_and(|s| self.run.as_ref().and_then(|r| r.hall.as_ref()?.goal).is_some_and(|g| g.0 == Some(s)))
    }
    pub(super) fn target_name(&self) -> &'static str {
        let (Some(q), Some(h)) = (self.target(), self.run.as_ref().and_then(|r| r.hall.as_ref())) else { return "" };
        let carry = h.load.is_some();
        match q {
            Spot::Stack if carry => "Reaktor",
            Spot::Stack => h.part().map_or("Reaktor", |p| p.name()),
            Spot::Rest(_) if carry => "Miejsce na odłożone części",
            Spot::Rest(n) => h.parts[n].name(),
            Spot::Core(_) => if carry { "Puste miejsce w rdzeniu" } else { "Kaseta w rdzeniu" },
            Spot::Rack(n) if carry => if n < SAFE { "Stojak z borem" } else { "Gęsty stojak" },
            Spot::Rack(n) => if h.racks[n].is_some_and(|r| r.fresh()) { "Świeża kaseta" } else { "Zużyta kaseta" },
            Spot::Truck(_) => "Świeża kaseta",
            Spot::Cell(_) => if carry { "Miejsce w pojemniku" } else { "Zużyta kaseta" },
            Spot::Pit => "Pojemnik",
            Spot::Pad(_) => "Miejsce na placu",
        }
    }

    /// Wiadomosci z hali: odmowa dzwigu, blysk, zalanie szybu.
    pub(super) fn bulletin(&mut self) {
        let Some(r) = &mut self.run else { return };
        // Zniszczony reaktor jest wazniejszy od paliwa w basenie.
        let gone = !r.plant.whole();
        let Some(h) = &mut r.hall else { return };
        let news = std::mem::take(&mut h.news);
        if !h.inside { return }
        if gone { return self.enter(false) }
        for n in news {
            let t = match n {
                News::Refused(t) => t,
                News::Flash => "Błysk! Reakcja ruszyła poza reaktorem. Odsuń ostatnią kasetę albo wlej bor.",
                News::Calm => "Reakcja zgasła. Teraz odstaw kasety dalej od siebie.",
                News::Broke => "Świeże kasety popękały od wrzenia i wypuszczają gazy do hali",
                News::Flooded => "Szyb jest zalany, a brama do basenu otwarta",
                News::Drained => "Woda z szybu odpompowana",
                News::Arrived => "Przyjechały cztery świeże kasety",
                News::Took | News::Put => continue,
            };
            // W lekcji przebieg opisuje karta, a zostaja tylko odmowy.
            if self.lesson.is_some() && !matches!(n, News::Refused(_)) { continue }
            self.message = Some((tr(t).into(), if matches!(n, News::Refused(_) | News::Flash) { 7.0 } else { 4.0 }));
        }
    }

    /// Klawisze suwnicy. Zwraca, czy klawisz nalezal do niej.
    pub(super) fn steer(&mut self, key: Key) -> bool {
        let Some(h) = self.run.as_mut().and_then(|r| r.hall.as_mut()) else { return false };
        match key {
            Key::Left => h.hop(-1.0),
            Key::Right => h.hop(1.0),
            Key::Up => { let x = h.at[0]; let y = h.site.rail[2]; h.aim(None, [x, y]) }
            Key::Down | Key::Space | Key::Enter => h.press(),
            Key::Escape => h.goal = None,
            // Te klawisze naleza do widoku elektrowni.
            Key::S | Key::V | Key::F | Key::R | Key::Z | Key::Y | Key::Delete | Key::Backspace => {}
            _ => return false,
        }
        true
    }

    /// Gdzie jest przekroj, a gdzie na malym ekranie przyciski.
    pub(super) fn stage(&self, w: f32, h: f32) -> (R, R) {
        let s = self.scale;
        let f = self.field(w, h);
        if !self.small { return ([f[0], f[1], f[2], f[3]], [0.0; 4]) }
        if self.upright {
            let low = (118.0 + 3.0 * ROW) * s;
            let top = self.lesson.as_ref().map_or(f[1], |l| (l.card[1] + l.card[3]).clamp(f[1], f[1] + f[3] * 0.6));
            return ([f[0], top, f[2], (f[1] + f[3] - low - top).max(60.0 * s)], [f[0], f[1] + f[3] - low, f[2], low]);
        }
        let side = 330.0 * s * self.slim(w);
        let right = self.lesson.as_ref().map_or(w, |l| l.card[0]);
        ([side, f[1], (right - side).max(60.0 * s), f[3]], [0.0, f[1], side, f[3]])
    }

    /// Czesc przekroju, ktorej nie zaslania karta lekcji. Na telefonie przekroj sam ja omija.
    pub(super) fn clean(&self, w: f32, h: f32) -> R {
        let a = self.stage(w, h).0;
        match &self.lesson { Some(l) if !self.small && l.card[2] > 0.0 => [a[0], a[1], l.card[0] - 12.0 * self.scale - a[0], a[3]], _ => a }
    }
    /// Przyciski, ktore maja teraz sens: nazwa, co robi i czy jest wyrozniony.
    fn orders_of(&self) -> Vec<(&'static str, Do, bool)> {
        let Some((r, h)) = self.run.as_ref().and_then(|r| Some((r, r.hall.as_ref()?))) else { return vec![] };
        let mut v = vec![];
        if !h.parts.is_empty() || !h.online {
            v.push(if r.plant.outage { ("Zamknij reaktor", Do::Close, h.blocked(&r.plant).is_none() && h.changed > 0) } else { ("Otwórz reaktor", Do::Open, false) });
        }
        v.push(("Zamów świeże kasety", Do::Order, false));
        v.push(("Zabierz pojemnik", Do::Cask, false));
        v.push(("Wlej bor do basenu", Do::Boron, h.live || h.pool.k > 1.0));
        v.push((if r.plant.outage { "Rok później" } else { "Miesiąc pracy" }, Do::Later, false));
        v
    }
    fn carry_out(&mut self, act: Do) {
        let taught = self.lesson.is_some();
        let Some(r) = &mut self.run else { return };
        let Some(h) = &mut r.hall else { return };
        if taught && matches!(act, Do::Grab | Do::Boron | Do::Cask) { r.paused = false }
        let said = match act {
            Do::Leave => return self.enter(false),
            Do::View(n) => { self.bay = n; self.deep_look(); return }
            Do::Grab => return h.press(),
            Do::Open => {
                // Wylaczenie i pierwsza minuta stygniecia mieszcza sie w jednym przycisku.
                if r.plant.scram.is_none() { r.plant.trip(Trip::Manual); r.plant.run(60.0) }
                if r.open_up() { "Reaktor wyłączony i ostudzony. Zdejmij z niego części, jedna po drugiej." } else { "Teraz nie da się otworzyć reaktora" }
            }
            Do::Close => match h.blocked(&r.plant) {
                Some(t) => t,
                None => {
                    r.close_up();
                    self.enter(false);
                    "Reaktor zamknięty, gotowy do rozruchu"
                }
            },
            Do::Order => if h.order() { return } else { "Najpierw rozładuj kasety, które już przyjechały" },
            Do::Cask if h.load.is_some() => "Najpierw odłóż to, co wisi na haku",
            Do::Cask if h.pit.is_none_or(|c| c.count() == 0) => "Pojemnik jest pusty. Włóż do niego najstarsze kasety z basenu.",
            Do::Cask => { h.aim(Some(Spot::Pit), [0.0; 2]); h.then = true; return }
            Do::Boron => { h.dose_boron(); "Bor łapie neutrony w całym basenie. Filtry usuną go, gdy będzie bezpiecznie." }
            Do::Later if h.live => "Najpierw zgaś reakcję",
            Do::Later if r.plant.outage => { h.grow(365.0); h.days += 365.0; "Minął rok. Paliwo w basenie ostygło, a elektrownia stała." }
            Do::Later if !r.plant.steady() => "Miesiąc można przeskoczyć tylko przy spokojnej pracy z automatem",
            Do::Later => if r.month() { "Minął miesiąc pracy" } else { "Paliwo się kończy: pręty są już wysunięte" },
        };
        // Lekcja sama mowi, co dalej, wiec zostaja tylko odmowy.
        let done = self.run.as_ref().is_some_and(|r| match act { Do::Open => r.plant.outage, Do::Close => !r.plant.outage, Do::Boron => true, _ => false });
        if taught && done { return }
        self.message = Some((tr(said).into(), 5.0));
    }

    /// Miernik mnozenia: skala od 0,7 do 1,05 z granica przepisow i kreska, za ktora reakcja sama sie podtrzymuje.
    fn meter(k: &mut Ink, x: f32, y: f32, wide: f32, name: &str, v: f64, limit: f64, big: bool) {
        let s = k.s;
        k.text(x, y, tr(name), 17.5, Medium, k.l.sub);
        k.p.right(x + wide, y, &num(v, 3), if big { 28.0 } else { 20.0 } * s, Bold, tone(v, limit));
        let (by, tall) = (y + 14.0 * s, 10.0 * s);
        let at = |v: f64| x + wide * ((v - 0.7) / 0.35).clamp(0.0, 1.0) as f32;
        k.p.rect(x, by, wide, tall, tall / 2.0, k.l.edge);
        k.p.rect(x, by, at(v) - x, tall, tall / 2.0, tone(v, limit));
        for (v, c) in [(limit, WARN), (1.0, RED)] { k.p.rect(at(v) - 1.5 * s, by - 4.0 * s, 3.0 * s, tall + 8.0 * s, 0.0, c) }
    }
    fn advice(&self) -> &'static str {
        let Some((r, h)) = self.run.as_ref().and_then(|r| Some((r, r.hall.as_ref()?))) else { return "" };
        let p = &r.plant;
        if h.live { return "To wypadek krytyczny: kasety stoją tak blisko, że reakcja sama się podtrzymuje. Niebieski błysk, wrzenie, promieniowanie. Woda osłania ludzi, ale paliwo się niszczy. Odsuń kasetę albo wlej bor. W 1999 roku w Tokaimurze robotnicy wlali do zbiornika za dużo uranu i dwóch z nich zmarło." }
        if h.pool.k >= 1.0 || h.heart.k >= 1.0 { return "Mnożenie przekroczyło 1. Każde rozszczepienie wywołuje więcej niż jedno następne, więc za chwilę będzie błysk. Zabierz kasetę!" }
        if h.pool.k >= LIMIT { return "Za blisko granicy. Przepisy każą trzymać mnożenie poniżej 0,95. Odstaw świeżą kasetę dalej: puste miejsce między kasetami albo płyta boru wystarczy." }
        match h.load {
            Some(Load::Fuel(r)) if r.fresh() => return "Świeża kaseta ma najwięcej uranu-235. Dwie obok siebie są jeszcze bezpieczne, trzy już nie. Stawiaj je w stojaku z borem albo z przerwami i słuchaj licznika.",
            Some(Load::Fuel(_)) => return "Zużyta kaseta zabiłaby człowieka w kilka minut, dlatego cały czas zostaje pod wodą. Odłóż ją do basenu. Najstarsze, już chłodne, mogą iść do pojemnika.",
            Some(Load::Cask(_)) => return "Pojemnik stoi potem na placu i chłodzi go samo powietrze, bez pomp i bez prądu. Może tak stać dziesiątki lat.",
            Some(Load::Part(n)) => return h.parts[n].about(),
            None => {}
        }
        if h.stored() + 3 >= h.room() { return "Basen jest prawie pełny. Włóż cztery najstarsze kasety do pojemnika i wywieź go na plac." }
        if h.online { return "Ten reaktor wymienia paliwo w czasie pracy. Wyjmij kasetę z kanału, odłóż ją do basenu i wstaw świeżą. Kanał dochodzi do mocy przez kwadrans, więc przyspiesz czas." }
        if !p.outage && self.dock.is_some() { return "Na morzu nikt nie wymienia paliwa. Tak wygląda stocznia: przedział reaktora stoi w suchym doku, a obok jest basen. Naciśnij Otwórz reaktor, a okręt zawinie do doku." }
        if !p.outage { return "Reaktor pracuje. Możesz rozładować świeże paliwo do basenu albo wywieźć stare w pojemniku. Żeby wymienić paliwo w rdzeniu, otwórz reaktor." }
        if let Some(q) = h.part().filter(|_| h.changed == 0) { return q.about() }
        if h.gaps() > 0 { return "W rdzeniu jest puste miejsce. Weź z basenu świeżą kasetę i wstaw ją tam." }
        if h.changed == 0 { return "Rdzeń jest odsłonięty. Zabierz najciemniejsze kasety do basenu, a na ich miejsce wstaw zielone. Zwykle wymienia się jedną trzecią." }
        if h.gone > 0 { return "Możesz wymieniać dalej albo złożyć reaktor: odstaw części w odwrotnej kolejności." }
        "Reaktor jest złożony. Zamknij go i zrób rozruch."
    }

    /// Duzy ekran: przyciski po lewej, liczby i rada po prawej.
    pub(super) fn hall_panels(&mut self, k: &mut Ink, w: f32, h: f32) {
        let s = self.scale;
        let mut act = None;
        let grabs = self.run.as_ref().and_then(|r| r.hall.as_ref()).is_some_and(|h| h.load.is_some());
        let mut y = 104.0 * s;
        k.text(28.0 * s, y + 10.0 * s, tr(if self.dock.is_some() { "Stocznia, suchy dok" } else { FUEL }), 21.0, Bold, k.l.text);
        y += 34.0 * s;
        let mut row = |k: &mut Ink, t: &str, on: bool, tall: f32, a: Do| {
            let r = [14.0 * s, y, 272.0 * s, tall * s];
            if k.button(r, tr(t), on) { act = Some(a) }
            y += (tall + 8.0) * s;
        };
        row(k, LEAVE, false, 44.0, Do::Leave);
        row(k, if grabs { "Puść" } else { "Chwyć" }, true, 58.0, Do::Grab);
        for (t, a, on) in self.orders_of() { row(k, t, on, 44.0, a) }
        y += 26.0 * s;
        k.text(28.0 * s, y, tr("Widok"), 17.0, Medium, k.l.sub);
        for (n, t) in VIEWS.into_iter().enumerate() {
            let r = [(14.0 + 138.0 * (n % 2) as f32) * s, y + (14.0 + 48.0 * (n / 2) as f32) * s, 134.0 * s, 42.0 * s];
            if k.button(r, "", self.bay == n) { act = Some(Do::View(n)) }
            k.p.center(r[0] + r[2] / 2.0, r[1] + 27.0 * s, tr(t), 18.0 * s, Medium, if self.bay == n { INK } else { k.l.text });
        }
        y += 188.0 * s;
        k.p.wrap(28.0 * s, y, 250.0 * s, tr("Kliknij miejsce, a hak tam pojedzie. Drugie kliknięcie chwyta albo puszcza. Działają też strzałki i spacja."), 16.5 * s, k.l.sub);

        let Some((r, q)) = self.run.as_ref().and_then(|r| Some((r, r.hall.as_ref()?))) else { return };
        let (x, wide) = (w - 344.0 * s, 318.0 * s);
        let mut y = 124.0 * s;
        k.text(x, y, tr("Mnożenie neutronów"), 21.0, Bold, k.l.text);
        y += 44.0 * s;
        Self::meter(k, x, y, wide, "W basenie", q.pool.k, LIMIT, true);
        y += 66.0 * s;
        if r.plant.outage {
            Self::meter(k, x, y, wide, "W rdzeniu", q.heart.k, 1.0 / (1.0 - crate::plant::MARGIN), false);
            y += 60.0 * s;
        }
        for (name, v, c) in Self::facts(r, q) {
            k.text(x, y, tr(name), 18.5, Medium, k.l.text);
            k.p.right(x + wide, y, &v, 19.0 * s, Bold, c.unwrap_or(k.l.text));
            y += 36.0 * s;
        }
        y += 24.0 * s;
        k.text(x, y, tr("Co się dzieje"), 21.0, Bold, k.l.text);
        y = k.p.wrap(x, y + 32.0 * s, wide, tr(self.advice()), 18.0 * s, hex(0xC9D5EA)) + 20.0 * s;
        k.text(x, y, tr("Skąd ta liczba?"), 19.0, Bold, ACCENT);
        let y = k.p.wrap(x, y + 30.0 * s, wide, tr("Mnożenie mówi, ile nowych rozszczepień wywołuje średnio jedno. Zależy od tego, jak świeże są kasety, jak blisko stoją i co jest między nimi. Woda je spowalnia, ale też łapie, więc już jedno puste miejsce prawie rozdziela sąsiadów."), 17.0 * s, k.l.text);
        if y < h - 90.0 * s { k.p.wrap(x, y + 6.0 * s, wide, tr("W żadnym basenie elektrowni do takiego wypadku nie doszło. Pilnują tego płyty boru, przerwy i obliczenia przed każdym ruchem."), 16.5 * s, k.l.sub); }
        if let Some(a) = act.filter(|_| !self.menu) { self.carry_out(a) }
    }
    fn facts(r: &Run, h: &Hall) -> Vec<(&'static str, String, Option<Col>)> {
        let mut v = vec![("Dawka w hali", super::sievert(h.dose), Some(RED).filter(|_| h.dose > 50.0))];
        if r.plant.outage {
            v.push(("Postój", format!("{} {}", num(h.days, 1), tr("doby")), None));
            v.push(("Wymienione kasety", h.changed.to_string(), None));
        } else {
            let (p, u) = watts(r.plant.power());
            v.push(("Moc reaktora", format!("{p} {u}"), None));
        }
        v.push(("Kasety w basenie", format!("{} / {}", h.stored(), h.room()), Some(WARN).filter(|_| h.stored() + 3 > h.room())));
        if let Some(c) = h.pit.filter(|c| c.count() > 0) { v.push(("Ciepło w pojemniku", format!("{} / {} kW/t", num(c.heat(h.span()), 1), num(COOL, 0)), Some(RED).filter(|_| c.heat(h.span()) > COOL))) }
        v.push(("Pojemniki na placu", h.casks().to_string(), None));
        v
    }

    /// Telefon: licznik, rada i przyciski pod przekrojem albo obok niego.
    pub(super) fn hall_pocket(&mut self, k: &mut Ink, w: f32, h: f32) {
        let (_, a) = self.stage(w, h);
        let s = self.scale;
        k.p.rect(a[0], a[1], a[2], a[3], 0.0, k.l.panel);
        let (x, wide) = (a[0] + 12.0 * s, a[2] - 24.0 * s);
        let mut act = None;
        {
            let Some((r, q)) = self.run.as_ref().and_then(|r| Some((r, r.hall.as_ref()?))) else { return };
            Self::meter(k, x, a[1] + 26.0 * s, wide, "Mnożenie w basenie", q.pool.k, LIMIT, false);
            let mut t = format!("{} {} / {}", tr("Kasety w basenie"), q.stored(), q.room());
            if r.plant.outage { t = format!("{t}   {} {}", tr("W rdzeniu"), num(q.heart.k, 3)) }
            if let Some(c) = q.pit.filter(|c| c.count() > 0) { t = format!("{t}   {} kW/t", num(c.heat(q.span()), 1)) }
            let px = (16.0 * s * (wide / k.p.width(&t, 16.0 * s, Medium)).min(1.0)).floor() / s;
            k.text(x, a[1] + 72.0 * s, &t, px, Medium, k.l.sub);
        }
        let mut list = self.orders_of();
        for (n, t) in VIEWS.into_iter().enumerate() { list.push((t, Do::View(n), self.bay == n)) }
        let cols = if a[2] > 400.0 * s { 3 } else { 2 };
        let one = (wide - (cols - 1) as f32 * 6.0 * s) / cols as f32;
        let top = a[1] + 90.0 * s;
        // Na lezacym telefonie jest mniej miejsca w pionie, wiec rzedy sa nizsze.
        let each = ((a[3] - 98.0 * s) / list.len().div_ceil(cols) as f32).min(ROW * s);
        for (n, (t, a, on)) in list.into_iter().enumerate() {
            let r = [x + (n % cols) as f32 * (one + 6.0 * s), top + (n / cols) as f32 * each, one, each - 6.0 * s];
            // Nazwy widokow powtarzaja sie na rysunku, a lekcja wskazuje rysunek.
            let point = k.point;
            if matches!(a, Do::View(_)) { k.point = "" }
            if k.button(r, tr(t), on) { act = Some(a) }
            k.point = point;
        }
        if let Some(a) = act.filter(|_| !self.menu) { self.carry_out(a) }
    }
    pub(super) fn hall_bar(&mut self, k: &mut Ink, r: [R; 2]) {
        let grabs = self.run.as_ref().and_then(|r| r.hall.as_ref()).is_some_and(|h| h.load.is_some());
        let back = k.button(r[0], tr(LEAVE), false);
        let grab = k.button(r[1], tr(if grabs { "Puść" } else { "Chwyć" }), true);
        if back { self.carry_out(Do::Leave) } else if grab { self.carry_out(Do::Grab) }
    }
}

pub(super) fn tag(p: &mut Paint, at: V2, t: &str, s: f32, c: Col, area: R) {
    let wide = p.width(t, 16.0 * s, Medium) + 20.0 * s;
    let x = at[0].min(area[0] + area[2] - wide - 6.0 * s).max(area[0] + 6.0 * s);
    let y = (at[1] - 30.0 * s).clamp(area[1] + 4.0 * s, area[1] + area[3] - 34.0 * s);
    p.rect(x, y, wide, 30.0 * s, 6.0 * s, alpha(INK, 0.94));
    p.frame(x, y, wide, 30.0 * s, 6.0 * s, 1.5 * s, alpha(c, 0.6));
    p.text(x + 10.0 * s, y + 20.5 * s, t, 16.0 * s, Medium, c);
}
/// Co wiadomo o tym, co stoi w tym miejscu.
pub(super) fn describe(h: &Hall, p: &Plant, q: Spot) -> String {
    let fuel = |r: &Rod| {
        if r.fresh() { return format!("{}{}", tr("Świeża kaseta"), if r.broken { tr(", rozszczelniona") } else { "" }) }
        format!("{}: {} MWd/kg, {} {}, {} kW/t{}", tr("Zużyta kaseta"), num(r.burn, 0), years(r.age), tr("poza rdzeniem"), num(r.heat(h.span()), 1), if r.broken { tr(", rozszczelniona") } else { "" })
    };
    if h.load.is_some() {
        return tr(match q { Spot::Rack(n) if n < SAFE => "Stojak z płytami boru", Spot::Rack(_) => "Gęsty stojak, bez boru", Spot::Core(_) => "Puste miejsce w rdzeniu", Spot::Cell(_) => "Miejsce w pojemniku", Spot::Pad(_) => "Miejsce na placu", _ => "Tu stanie ta część" }).into();
    }
    match q {
        Spot::Stack | Spot::Rest(_) => tr(if let Spot::Rest(n) = q { h.parts[n] } else { h.parts[h.gone] }.name()).into(),
        Spot::Core(n) => format!("{}: {} MWd/kg", tr("Kaseta w rdzeniu"), num(p.oldest(n), 0)),
        Spot::Rack(n) => h.racks[n].as_ref().map_or(String::new(), fuel),
        Spot::Cell(n) => h.pit.and_then(|c| c.rods[n]).as_ref().map_or(String::new(), fuel),
        Spot::Truck(_) => tr("Świeża kaseta").into(),
        Spot::Pit => tr("Zamknij pojemnik i wywieź go na plac").into(),
        Spot::Pad(_) => tr("Pojemnik na placu").into(),
    }
}
