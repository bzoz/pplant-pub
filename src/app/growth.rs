//! Rozbudowa wlasnej elektrowni: co przechodzi z jednego zlecenia do nastepnego, wybor poczatku i obrazki „bylo i jest”.

use super::*;
use crate::order::{begin, blank, cost, extras, later, prior, Book};

/// Od czego gracz zaczyna zlecenie.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Start {
    /// Od wlasnej elektrowni z poprzedniego zlecenia.
    Own,
    Ready,
    Blank,
}

/// Elektrownia po odbiorze i dyzurze i ta, z ktorej urosla.
#[derive(Clone, PartialEq, Debug)]
pub struct Built {
    pub plan: Plan,
    pub from: Option<Plan>,
}
impl Built {
    fn save(&self) -> String {
        let line = |p: &Plan| serde_json::to_string(p).expect("json");
        std::iter::once(&self.plan).chain(&self.from).map(line).collect::<Vec<_>>().join("\n")
    }
    fn load(text: &str) -> Option<Built> {
        let mut all = text.lines().map(|l| Plan::load(l).ok());
        Some(Built { plan: all.next()??, from: all.next().flatten() })
    }
}

/// Projekt na obrazek: razem ze sprawdzeniem i pradem [MW].
pub(super) struct Sketch {
    plan: Plan,
    check: Check,
    mw: f64,
}
impl Sketch {
    fn new(mut plan: Plan) -> Self {
        // Basen, suwnica i plac zajelyby na obrazku wiecej miejsca niz elektrownia.
        plan.items.retain(|i| !crate::refuel::KINDS.contains(&i.kind));
        let check = plan.check();
        Sketch { mw: check.output().map_or(0.0, |o| o.mw), plan, check }
    }
}
/// Co widac na karcie zlecenia: z czego ma urosnac albo uroslo i co jest teraz.
pub(super) struct Page {
    was: Option<Sketch>,
    now: Option<Sketch>,
    ready: Sketch,
    /// Czy gracz ma juz rysunek tego zlecenia i czy ma elektrownie do rozbudowy.
    begun: bool,
    own: bool,
}

/// Zasada z karty zlecenia.
const LAST: &str = "Gdy zaliczysz to zlecenie jeszcze raz, do następnego przejdzie ostatnia zaliczona elektrownia, a nie najlepsza.";
/// Zasada z cennika rozbudowy.
pub(super) const TERMS: &str = "Płacisz tylko za to, co nowe albo powiększone. Przesuwanie nic nie kosztuje, a za części usunięte i zmniejszone nikt nie odda pieniędzy.";

fn same(a: &Plan, b: &Plan) -> bool {
    a.items == b.items && a.pipes == b.pipes && a.rules == b.rules && a.name == b.name
}

impl App {
    fn built_file(&self, n: usize) -> std::path::PathBuf {
        self.folder.join(ORDERS[n].done_file())
    }
    /// Elektrownia, z ktorej gracz rozbudowuje to zlecenie; pliku nie ma, gdy zaczal od gotowca albo pustej kartki.
    fn roots_file(&self, n: usize) -> std::path::PathBuf {
        self.folder.join(format!("zlecenie-{}-bylo.txt", ORDERS[n].slot + 1))
    }
    pub fn built(&self, n: usize) -> Option<Built> {
        Built::load(&store::read(&self.built_file(n))?)
    }
    /// Elektrownia gracza, od ktorej moze zaczac to zlecenie. Program czeka w niej wylaczony, zeby nowy wynik byl gracza.
    pub fn own(&self, n: usize) -> Option<Plan> {
        let p = self.built(prior(n)?)?.plan;
        let program = p.program.clone().map(|q| crate::pilot::Program { on: false, ..q });
        Some(Plan { name: blank(n).name, program, ..p })
    }
    pub(super) fn roots_of(&self, n: usize) -> Option<Plan> {
        prior(n)?;
        Plan::load(&store::read(&self.roots_file(n))?).ok()
    }
    /// Zapisuje projekt, ktory wlasnie zaliczyl zlecenie.
    pub(super) fn keep_built(&mut self, n: usize) {
        // Z dwoch blokow do obejrzenia zostaje pierwszy.
        let plan = self.twin.as_ref().filter(|_| self.block == 1).map_or(&self.plan, |t| &t.plan);
        let b = Built { plan: plan.clone(), from: self.roots.clone() };
        if let Err(e) = store::write(&self.built_file(n), &b.save()) { self.say(format!("{} {e}", tr("Nie udało się zapisać:"))) }
        self.album = None;
        // Po dyzurze menu otwiera sie na tej karcie: widac, jak elektrownia urosla.
        if self.offers(n) { (self.offer, self.scroll[2]) = (Some(n), 0.0) }
    }
    /// Czy na rysunku zlecenia jest praca gracza, a nie sam poczatek.
    pub(super) fn begun(&self, n: usize) -> bool {
        let Some(text) = store::read(&self.sheet_of(n, 0)) else { return false };
        // Dawny gotowiec byl pelnej wielkosci.
        let old = Plan { name: blank(n).name, ..Plan::ready(ORDERS[n].fuel) };
        Plan::load(&text).map_or(true, |p| ![Some(begin(n)), Some(old), self.roots_of(n)].iter().flatten().any(|q| same(&p, q)))
    }
    /// Zaczyna zlecenie od nowa w wybrany sposob. Poprzedni rysunek zostaje jako kopia na liscie projektow.
    pub fn set_out(&mut self, n: usize, start: Start) {
        self.put_by();
        let own = self.own(n).filter(|_| start == Start::Own);
        let mut left = false;
        if self.begun(n) {
            let text = store::read(&self.sheet_of(n, 0)).unwrap_or_default();
            let copy = format!("null\n{text}");
            left = !Plan::load(&text).is_ok_and(|p| p.items.is_empty());
            if left && !store::all(&self.folder).iter().any(|f| f.starts_with("kopia-") && store::read(&self.folder.join(f)).is_some_and(|t| t == copy)) { self.rescue_file(&text) }
        }
        let plan = own.clone().unwrap_or_else(|| if start == Start::Blank { blank(n) } else { begin(n) });
        let file = self.roots_file(n);
        let done = match &own { Some(p) => store::write(&file, &p.save()), None => { store::remove(&file); Ok(()) } };
        let grows = own.is_some();
        self.enter_order(n, plan, own);
        self.put_by();
        if let Err(e) = done { return self.say(format!("{} {e}", tr("Nie udało się zapisać:"))) }
        let mut t = if grows { format!("{} {} MW. {}", tr("To elektrownia z twojego poprzedniego zlecenia. Rozbuduj ją do"), num(ORDERS[n].mw, 0), tr("Płacisz tylko za to, co dobudujesz albo powiększysz.")) } else { self.terse(super::orders::TASK, super::orders::TASK_SHORT).to_string() };
        if left { t += &format!(" {}", tr("Poprzedni rysunek jest na liście Twoje projekty.")) }
        self.message = Some((t, 14.0));
    }
    /// Czy zlecenie ma wlasna strone z wyborem. Pozostale otwieraja sie od razu.
    pub fn offers(&self, n: usize) -> bool {
        prior(n).is_some() || later(n).is_some() && store::taken(&self.built_file(n))
    }
    /// Czyta z dysku obrazki na wszystkie karty, raz na otwarcie menu.
    pub(super) fn sketch(&mut self) {
        if self.album.is_some() { return }
        self.album = Some((0..ORDERS.len()).map(|n| {
            if !self.offers(n) { return None }
            let (now, own) = (self.built(n), self.own(n));
            let has = own.is_some();
            let was = match &now { Some(b) => b.from.clone(), None => own };
            Some(Page { was: was.map(Sketch::new), now: now.map(|b| Sketch::new(b.plan)), ready: Sketch::new(begin(n)), begun: self.begun(n), own: has })
        }).collect());
    }

    /// Rysuje projekt w ramce: stoi na jej dolnej krawedzi w podanej skali. `lit`: co podswietlic, bo jest nowe albo wieksze.
    fn picture(&self, k: &mut Ink, q: &Sketch, r: R, z: f32, lit: &[u32]) {
        let e = q.plan.extent();
        let org = [r[0] + r[2] / 2.0 - (e[0] + e[2]) / 2.0 * z, r[1] + r[3] - e[3] * z];
        for i in lit.iter().filter_map(|&id| q.plan.item(id)).filter(|i| !i.kind.fitting()) {
            let (b, d) = (i.bounds(), 5.0);
            k.p.rect(org[0] + (b[0] - d) * z, org[1] + (b[1] - d) * z, (b[2] - b[0] + 2.0 * d) * z, (b[3] - b[1] + 2.0 * d) * z, 8.0 * z, alpha(GREEN, 0.3));
        }
        Scene { p: k.p, plan: &q.plan, check: &q.check, run: None, hall: None, fluid: None, look: Look::Edit, org, zoom: z, ui: (1.1 * z).min(0.8 * self.scale), time: 0.0 }.draw_items();
    }
    /// Wspolna skala dla obrazkow w ramkach tej wielkosci, zeby bylo widac, ktora elektrownia jest wieksza.
    fn common(all: &[&Sketch], [w, h]: V2) -> f32 {
        all.iter().map(|q| { let e = q.plan.extent(); (w / (e[2] - e[0])).min(h / (e[3] - e[1])) }).fold(f32::MAX, f32::min)
    }
    fn arrow(k: &mut Ink, x: f32, y: f32, a: f32) {
        let s = k.s;
        k.p.line([x - a, y], [x + a, y], 3.0 * s, ACCENT);
        for d in [-1.0, 1.0] { k.p.line([x + a, y], [x + 0.35 * a, y + d * 0.6 * a], 3.0 * s, ACCENT) }
    }
    /// Obrazek na malej karcie zlecenia zamiast opisu: bylo i jest albo bylo i zamowiona moc.
    pub(super) fn strip_card(&self, k: &mut Ink, n: usize, r: R) -> bool {
        let Some(page) = self.album.as_ref().and_then(|a| a[n].as_ref()) else { return false };
        let s = self.scale;
        let gap = 30.0 * s;
        let half = (r[2] - gap) / 2.0;
        let (a, b) = ([r[0], r[1], half, r[3]], [r[0] + half + gap, r[1], half, r[3]]);
        let mid = [r[0] + half + gap / 2.0, r[1] + 0.62 * r[3]];
        match (&page.was, &page.now) {
            (Some(w), Some(q)) => {
                let z = Self::common(&[w, q], [half, r[3]]);
                self.picture(k, w, a, z, &[]);
                Self::arrow(k, mid[0], mid[1], 9.0 * s);
                self.picture(k, q, b, z, &[]);
            }
            (None, Some(q)) => self.picture(k, q, r, Self::common(&[q], [r[2], r[3]]), &[]),
            (Some(w), None) => {
                self.picture(k, w, a, Self::common(&[w], [half, r[3]]), &[]);
                Self::arrow(k, mid[0], mid[1], 9.0 * s);
                let t = format!("+{} MW", num(ORDERS[n].mw - w.mw, 0));
                let px = k.p.fitting(half, &t, 19.0 * s, Bold, 1);
                k.p.center(b[0] + half / 2.0, mid[1] + 0.36 * px, &t, px, Bold, ACCENT);
            }
            _ => return false,
        }
        true
    }

    /// Strona zlecenia: obrazki, zamowiona moc i od czego zaczac.
    pub(super) fn offer_page(&mut self, k: &mut Ink, w: f32, n: usize) {
        self.sketch();
        let (s, o) = (self.scale, &ORDERS[n]);
        let book = self.deals();
        let phone = self.small && self.upright;
        let wide = if self.small { w - 28.0 * s } else { (1640.0 * s).min(w - 340.0 * s) };
        let x = (w - wide) / 2.0;
        let mut go = None;
        if k.button([x, 142.0 * s, 210.0 * s, 44.0 * s], tr("Wszystkie zlecenia"), false) { go = Some(Go::Back) }
        // Na lezacym telefonie nazwa stoi obok przycisku, zeby wybor nie uciekl pod ekran.
        let (tx, ty) = if self.small && !phone { (x + 230.0 * s, 176.0 * s) } else { (x, 236.0 * s) };
        let px = k.p.fitting(wide - (tx - x), tr(o.name), 38.0 * s, Bold, 1);
        k.p.text(tx, ty, tr(o.name), px, Bold, LINE);
        if book.0[n] > 0 && !phone { k.p.right(x + wide, ty, &format!("{} {}", tr("Najlepszy wynik:"), book.0[n]), 19.0 * s, Bold, if book.done(n) { GREEN } else { ACCENT }) }
        let mut y = k.p.wrap(x, ty + 34.0 * s, wide, tr(o.about), 18.0 * s, hex(0xC5D4F0)) + 2.0 * s;
        // --- obrazki ---
        let Some(page) = self.album.as_ref().and_then(|a| a[n].as_ref()) else { return self.offer = None };
        let (was, now) = (page.was.as_ref(), page.now.as_ref());
        // Bez wlasnej elektrowni po lewej stoi gotowiec.
        let (left, name) = was.map_or((&page.ready, "Gotowy projekt"), |q| (q, "Było"));
        let gap = if phone { 34.0 } else { 70.0 } * s;
        let (bw, bh) = ((wide - gap) / 2.0, if phone { 220.0 } else if self.small { 180.0 } else { 500.0 } * s);
        let inner = |b: R| [b[0] + 14.0 * s, b[1] + 42.0 * s, b[2] - 28.0 * s, b[3] - 100.0 * s];
        let (a, b) = ([x, y, bw, bh], [x + bw + gap, y, bw, bh]);
        let all: Vec<&Sketch> = std::iter::once(left).chain(now).collect();
        let room = inner(a);
        let z = Self::common(&all, [room[2], room[3]]);
        let foot = |k: &mut Ink, b: R, name: &str, mw: f64, c: Col| {
            k.text(b[0] + 14.0 * s, b[1] + 28.0 * s, tr(name), 17.5, Medium, hex(0xB9C9E8));
            k.p.center(b[0] + b[2] / 2.0, b[1] + b[3] - 18.0 * s, &format!("{} MW", num(mw, 0)), if phone { 26.0 } else { 34.0 } * s, Bold, c);
        };
        for (r, on) in [(a, false), (b, true)] {
            k.p.rect(r[0], r[1], r[2], r[3], 12.0 * s, FIELD);
            k.p.frame(r[0], r[1], r[2], r[3], 12.0 * s, 2.0 * s, if on { if now.is_some() { GREEN } else { ACCENT } } else { hex(0x4A78C8) });
        }
        self.picture(k, left, inner(a), z, &[]);
        foot(k, a, name, left.mw, LINE);
        match now {
            Some(q) => {
                // Nowe i wieksze czesci sa podswietlone, ale tylko wtedy, gdy ta elektrownia z tamtej wyrosla.
                let lit: Vec<u32> = was.map_or(vec![], |w| extras(&w.plan, &q.plan).into_iter().filter(|e| e.1 > 0.0).map(|e| e.0).collect());
                self.picture(k, q, inner(b), z, &lit);
                foot(k, b, "Jest", q.mw, GREEN);
                if !lit.is_empty() { k.p.right(b[0] + b[2] - 14.0 * s, b[1] + 28.0 * s, tr("nowe i większe"), 17.5 * s, Medium, GREEN) }
            }
            None => {
                foot(k, b, "Zamówienie", o.mw, ACCENT);
                let r = inner(b);
                k.p.center(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0, &format!("+{} MW", num(o.mw - left.mw, 0)), if phone { 34.0 } else { 60.0 } * s, Bold, LINE);
                let t = tr("tyle musi przybyć");
                let px = k.p.fitting(r[2], t, 18.0 * s, Regular, 1);
                k.p.center(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 + 28.0 * s, t, px, Regular, hex(0xC5D4F0));
            }
        }
        Self::arrow(k, x + bw + gap / 2.0, y + bh / 2.0, if phone { 11.0 } else { 20.0 } * s);
        y += bh + 14.0 * s;
        if now.is_some() && self.solid {
            // Na stojacym telefonie ramka jest waska, wiec przycisk ma wlasny wiersz.
            let r = if phone { [x, y, wide, 46.0 * s] } else { [b[0] + b[2] - 154.0 * s, b[1] + b[3] - 52.0 * s, 140.0 * s, 40.0 * s] };
            if k.button(r, tr("Zobacz w 3D"), false) { go = Some(Go::Show) }
            if phone { y += 60.0 * s }
        }
        // --- co dalej ---
        let mln = |v: f64| format!("{} {}", num(v, 0), tr("mln zł"));
        let mut list: Vec<(Go, String, String)> = vec![];
        if let Some(m) = later(n).filter(|&m| now.is_some() && book.open(m)) {
            list.push((Go::Page(m), format!("{} {} MW", tr("Rozbuduj ją na"), num(ORDERS[m].mw, 0)), tr("Następne zlecenie zacznie się od tej elektrowni.").into()));
        }
        if page.begun { list.push((Go::On, tr("Wróć do rysunku").into(), tr("Twój projekt tego zlecenia czeka tak, jak go zostawiono.").into())) }
        if page.own { list.push((Go::From(Start::Own), tr(if now.is_some() { "Powtórz rozbudowę" } else { "Rozbuduj swoją elektrownię" }).into(), format!("{} {}.", tr("Płacisz tylko za to, co dobudujesz albo powiększysz. Możesz wydać"), mln(book.grow(n))))) }
        list.push((Go::From(Start::Ready), tr("Weź gotowy projekt").into(), format!("{} {} MW. {} {}.", tr("Gotowy blok daje"), num(page.ready.mw, 0), tr("Płacisz za całą elektrownię. Możesz wydać"), mln(book.budget(n)))));
        list.push((Go::From(Start::Blank), tr("Zacznij od pustej kartki").into(), format!("{} {}.", tr("Płacisz za całą elektrownię. Możesz wydać"), mln(book.budget(n)))));
        let cols = if phone { 1 } else if self.small { 2 } else { list.len() };
        let step = 14.0 * s;
        let cw = (wide + step) / cols as f32 - step;
        // Najdluzszy opis wyznacza wysokosc kart.
        let need = list.iter().map(|c| k.p.wrap(0.0, -1.0e5, cw - 40.0 * s, &c.2, 16.5 * s, LINE) + 1.0e5).fold(0.0, f32::max);
        let high = 58.0 * s + need;
        for (at, (act, title, text)) in list.iter().enumerate() {
            let r = [x + (at % cols) as f32 * (cw + step), y + (at / cols) as f32 * (high + step), cw, high];
            let over = k.over(r);
            k.p.rect(r[0], r[1], r[2], r[3], 12.0 * s, if over { hex(0x2A5DB4) } else { hex(0x17408A) });
            k.p.frame(r[0], r[1], r[2], r[3], 12.0 * s, 2.0 * s, if over { ACCENT } else if at == 0 { GREEN } else { hex(0x4A78C8) });
            let px = k.p.fitting(cw - 40.0 * s, title, 21.0 * s, Bold, 1);
            k.p.text(r[0] + 20.0 * s, r[1] + 36.0 * s, title, px, Bold, LINE);
            k.p.wrap(r[0] + 20.0 * s, r[1] + 64.0 * s, cw - 40.0 * s, text, 16.5 * s, hex(0xC5D4F0));
            if k.hit(r) { go = Some(*act) }
        }
        y += list.len().div_ceil(cols) as f32 * (high + step) + 22.0 * s;
        // --- zasady ---
        let mut say = |k: &mut Ink, t: &str| y = k.p.wrap(x, y, wide, t, 17.0 * s, hex(0xB9C9E8)) + 6.0 * s;
        if later(n).is_some() { say(k, tr(LAST)) }
        if let Some(m) = prior(n).filter(|_| !page.own) {
            say(k, &format!("{} {} MW. {}", tr("Zalicz jeszcze raz zlecenie na"), num(ORDERS[m].mw, 0), tr("Wtedy będziesz mógł rozbudować tamtą elektrownię, zamiast zaczynać od nowa.")));
        }
        self.tall[2] = y + 10.0 * s - if self.small { 130.0 } else { 72.0 } * s;
        let Some(go) = go else { return };
        self.scroll[2] = 0.0;
        match go {
            Go::Back => self.offer = None,
            Go::Page(m) => self.offer = Some(m),
            Go::Show => self.show_model(n),
            _ if !self.leave() => {}
            Go::On => self.take(n),
            Go::From(start) => self.set_out(n, start),
        }
    }
    /// Doplata do jednego elementu w rozbudowie [mln zl].
    pub(super) fn surcharge(&self, id: u32) -> Option<f64> {
        let was = self.roots.as_ref()?;
        extras(was, &self.plan).into_iter().find(|e| e.0 == id).map(|e| e.1)
    }
    /// Co zostanie w zeszycie po zaliczeniu: wartosc calej elektrowni i ile zostalo z budzetu bez premii [mln zl].
    pub(super) fn tally(&self, n: usize) -> (f64, f64) {
        let limit = if self.roots.is_some() { Book::default().grow(n) } else { Book::default().budget(n) };
        (cost(&self.plan) + self.twin.as_ref().map_or(0.0, |t| cost(&t.plan)), limit - self.bill().0)
    }
}

/// Co wybral gracz na stronie zlecenia.
#[derive(Clone, Copy)]
enum Go {
    Back,
    Page(usize),
    /// Widok 3D zaliczonej elektrowni.
    Show,
    /// Dalej na tym samym rysunku.
    On,
    From(Start),
}
