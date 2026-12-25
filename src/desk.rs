//! Tekst programu w edytorze: pisanie, zaznaczanie, wciecia, cofanie i liczba pod suwakiem. Bez rysowania.

use crate::pilot::Pilot;
use crate::script::{Fault, TEXT};
use std::ops::Range;

/// Tyle zmian da sie cofnac.
const PAST: usize = 300;
/// Szerokosc wciecia.
const TAB: usize = 4;
/// Dluzszy tekst i tak nie ruszy, wiec edytor go nie przyjmuje [bajty].
const ROOM: usize = 4 * TEXT;

/// Kolejne zmiany tego samego rodzaju cofaja sie razem.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Way {
    #[default]
    Once,
    Typing,
    Erasing,
    Turning,
}

/// Liczba, w ktorej stoi kursor, i zakres jej suwaka.
#[derive(Clone, PartialEq, Debug)]
pub struct Dial {
    pub range: Range<usize>,
    pub value: f64,
    pub high: f64,
    places: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Desk {
    text: String,
    /// Kursor i drugi koniec zaznaczenia [bajty].
    at: usize,
    from: usize,
    past: Vec<(String, usize, usize)>,
    next: Vec<(String, usize, usize)>,
    way: Way,
    fault: Option<Fault>,
    held: Option<Dial>,
    /// Miejsce w wierszu, ktore pamieta chodzenie w gore i w dol [px].
    pub column: Option<f32>,
    /// Tekst sie nie zmiescil.
    pub full: bool,
}

impl Desk {
    pub fn new(text: &str) -> Self {
        Desk { text: text.into(), fault: Pilot::new(text).fault, ..Default::default() }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn at(&self) -> usize {
        self.at
    }
    pub fn from(&self) -> usize {
        self.from
    }
    /// Blad widoczny bez elektrowni.
    pub fn fault(&self) -> Option<&Fault> {
        self.fault.as_ref()
    }
    /// Zaznaczony kawalek.
    pub fn span(&self) -> Range<usize> {
        self.at.min(self.from)..self.at.max(self.from)
    }
    pub fn picked(&self) -> &str {
        &self.text[self.span()]
    }
    fn row(&self, at: usize) -> Range<usize> {
        self.text[..at].rfind('\n').map_or(0, |n| n + 1)..self.text[at..].find('\n').map_or(self.text.len(), |n| at + n)
    }

    /// Kazda zmiana tekstu przechodzi tedy.
    fn put(&mut self, r: Range<usize>, new: &str, way: Way) {
        if self.text.len() - r.len() + new.len() > ROOM {
            self.full = true;
            return;
        }
        if self.text[r.clone()] != *new {
            if way == Way::Once || way != self.way {
                self.past.push((self.text.clone(), self.at, self.from));
                if self.past.len() > PAST { self.past.remove(0); }
            }
            self.way = way;
            self.next.clear();
            self.text.replace_range(r.clone(), new);
            self.fault = Pilot::new(&self.text).fault;
        }
        self.at = r.start + new.len();
        self.from = self.at;
        self.column = None;
    }
    pub fn go(&mut self, to: usize, pick: bool) {
        self.at = to;
        if !pick { self.from = to }
        self.way = Way::Once;
        self.column = None;
    }

    // --- pisanie ---
    pub fn write(&mut self, t: &str) {
        let t: String = t.chars().filter(|c| !c.is_control()).collect();
        if t.is_empty() { return }
        // Cofanie idzie slowo po slowie.
        if t.trim().is_empty() || self.at != self.from { self.way = Way::Once }
        self.put(self.span(), &t, Way::Typing);
    }
    pub fn paste(&mut self, t: &str) {
        let t: String = t.replace("\r\n", "\n").replace('\r', "\n").replace('\t', "    ").chars().filter(|c| *c == '\n' || !c.is_control()).collect();
        if !t.is_empty() { self.put(self.span(), &t, Way::Once) }
    }
    /// Kawalek z przycisku; `|` to miejsce na kursor.
    pub fn insert(&mut self, t: &str) {
        let at = self.span().start + t.find('|').unwrap_or(t.len());
        self.put(self.span(), &t.replace('|', ""), Way::Once);
        self.go(at.min(self.text.len()), false);
    }
    pub fn cut(&mut self) {
        self.put(self.span(), "", Way::Once);
    }
    /// Nowa linia z wcieciem; po dwukropku glebszym. `rest` to miejsce, od ktorego zaczyna sie dalszy ciag wiersza.
    /// Zwraca, ile znakow zza kursora przechodzi przed nowa linie, i sam wstawiany tekst.
    fn turn_line(&self, at: usize, rest: usize) -> (usize, String) {
        let row = &self.text[self.row(at).start..at];
        let tail = &self.text[rest..self.row(rest).end];
        // Przyciski wstawiaja kursor przed dwukropkiem albo nawiasem, wiec Enter go przeskakuje.
        let tail = if matches!(tail, ":" | ")") && !row.trim().is_empty() { tail } else { "" };
        let code = format!("{}{tail}", &row[..note(row)]);
        let deep = if code.trim_end().ends_with(':') { TAB } else { 0 };
        let blank = &row[..row.len() - row.trim_start().len()];
        (tail.len(), format!("{tail}\n{blank}{}", " ".repeat(deep)))
    }
    pub fn enter(&mut self) {
        let r = self.span();
        let (skip, new) = self.turn_line(r.start, r.end);
        self.put(r.start..r.end + skip, &new, Way::Once);
    }
    pub fn tab(&mut self, back: bool) {
        let r = self.span();
        let first = self.row(r.start);
        if !back && !self.picked().contains('\n') {
            let col = self.text[first.start..r.start].chars().count();
            return self.put(r, &" ".repeat(TAB - col % TAB), Way::Once);
        }
        // Zaznaczenie konczace sie na poczatku wiersza tego wiersza nie obejmuje.
        let last = if r.len() > 0 && self.text[..r.end].ends_with('\n') { r.end - 1 } else { r.end };
        let block = first.start..self.row(last).end;
        let gone = |t: &str| t.len() - t.trim_start_matches(' ').len();
        let new: Vec<String> = self.text[block.clone()].split('\n').map(|t| if back { t[gone(t).min(TAB)..].into() } else if t.trim().is_empty() { t.into() } else { " ".repeat(TAB) + t }).collect();
        let (new, start) = (new.join("\n"), block.start);
        let less = block.len().saturating_sub(new.len());
        let many = r.len() > 0;
        self.put(block, &new, Way::Once);
        if many { (self.from, self.at) = (start, start + new.len()) } else { self.go((r.start - less.min(r.start)).max(start), false) }
    }
    pub fn backspace(&mut self) {
        let mut r = self.span();
        if r.is_empty() {
            let before = &self.text[self.row(self.at).start..self.at];
            let step = if !before.is_empty() && before.bytes().all(|b| b == b' ') { (before.len() - 1) % TAB + 1 } else { self.text[..self.at].chars().next_back().map_or(0, char::len_utf8) };
            r.start -= step;
        }
        self.put(r, "", Way::Erasing);
    }
    pub fn delete(&mut self) {
        let mut r = self.span();
        if r.is_empty() { r.end += self.text[r.end..].chars().next().map_or(0, char::len_utf8) }
        self.put(r, "", Way::Erasing);
    }
    pub fn undo(&mut self) {
        if let Some(p) = self.past.pop() { let old = self.swap(p); self.next.push(old) }
    }
    pub fn redo(&mut self) {
        if let Some(p) = self.next.pop() { let old = self.swap(p); self.past.push(old) }
    }
    fn swap(&mut self, (text, at, from): (String, usize, usize)) -> (String, usize, usize) {
        let old = (std::mem::replace(&mut self.text, text), self.at, self.from);
        self.go(at, false);
        self.from = from;
        self.fault = Pilot::new(&self.text).fault;
        old
    }

    // --- chodzenie ---
    pub fn left(&mut self, pick: bool) {
        let r = self.span();
        let to = if !pick && !r.is_empty() { r.start } else { self.at - self.text[..self.at].chars().next_back().map_or(0, char::len_utf8) };
        self.go(to, pick);
    }
    pub fn right(&mut self, pick: bool) {
        let r = self.span();
        let to = if !pick && !r.is_empty() { r.end } else { self.at + self.text[self.at..].chars().next().map_or(0, char::len_utf8) };
        self.go(to, pick);
    }
    /// Najpierw za wciecie, a stamtad na sam poczatek.
    pub fn home(&mut self, pick: bool) {
        let r = self.row(self.at);
        let row = &self.text[r.clone()];
        let code = r.start + row.len() - row.trim_start().len();
        self.go(if self.at == code { r.start } else { code }, pick);
    }
    pub fn end(&mut self, pick: bool) {
        self.go(self.row(self.at).end, pick);
    }
    pub fn all(&mut self) {
        self.go(0, false);
        self.go(self.text.len(), true);
    }

    // --- pole tekstowe w przegladarce liczy znaki po 16 bitow ---
    /// Pole ma nowy tekst i zaznaczenie. `enter` to miejsce wlasnie wstawionej nowej linii.
    pub fn sync(&mut self, text: &str, [from, at]: [usize; 2], enter: Option<usize>) {
        if text != self.text {
            let same = |a: &mut dyn Iterator<Item = (char, char)>| a.take_while(|(a, b)| a == b).map(|c| c.0.len_utf8()).sum::<usize>();
            let start = same(&mut self.text.chars().zip(text.chars()));
            let end = same(&mut self.text[start..].chars().rev().zip(text[start..].chars().rev()));
            let (r, new) = (start..self.text.len() - end, &text[start..text.len() - end]);
            if !new.is_empty() && new.trim().is_empty() { self.way = Way::Once }
            self.put(r, new, if new.is_empty() { Way::Erasing } else { Way::Typing });
        }
        if self.text != text { return }
        let old = self.way;
        self.go(wide(text, at), false);
        self.from = wide(text, from);
        self.way = old;
        let Some(pos) = enter.map(|n| wide(text, n)).filter(|&n| text[n..].starts_with('\n')) else { return };
        let (skip, new) = self.turn_line(pos, pos + 1);
        // To, co gracz zdazyl napisac za nowa linia, zostaje przed kursorem.
        let more = self.at.saturating_sub(pos + 1 + skip);
        self.put(pos..pos + 1 + skip, &new, Way::Typing);
        (self.at, self.from) = (self.at + more, self.at + more);
    }
    /// Poczatek i koniec zaznaczenia dla tego pola.
    pub fn marks(&self) -> [usize; 2] {
        let r = self.span();
        [r.start, r.end].map(|n| self.text[..n].encode_utf16().count())
    }

    // --- liczba pod suwakiem ---
    pub fn dial(&self) -> Option<Dial> {
        let r = self.row(self.at);
        let (row, at) = (&self.text[r.clone()], self.at - r.start);
        let part = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
        let start = row[..at].rfind(|c| !part(c)).map_or(0, |n| n + row[n..].chars().next().map_or(1, char::len_utf8));
        let end = row[at..].find(|c| !part(c)).map_or(row.len(), |n| at + n);
        let word = &row[start..end];
        if !word.starts_with(|c: char| c.is_ascii_digit()) || !word.bytes().all(|b| b.is_ascii_digit() || b == b'.') || start >= note(row) || quoted(&row[..start]) { return None }
        let value: f64 = word.parse().ok()?;
        let mut places = word.find('.').map_or(0, |n| word.len() - n - 1).min(6);
        // Nastawa mocy jest ulamkiem, choc wpisana jako 1.
        let share = ["e.moc_zadana", "e.target"].iter().any(|t| row.trim_start().starts_with(t));
        let high = if value <= 1.0 && (share || word.contains('.')) {
            places = places.max(2);
            1.0
        } else {
            let want = (2.0 * value).max(if places == 0 { 10.0 } else { 1.0 });
            let ten = 10f64.powf(want.log10().floor());
            [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * ten).find(|h| *h >= want * 0.999_999)?
        };
        let new = Dial { range: r.start + start..r.start + end, value, high, places };
        // W czasie ciagniecia zakres sie nie zmienia.
        Some(self.held.clone().filter(|h| h.range == new.range && h.value == new.value).unwrap_or(new))
    }
    /// Suwak liczby: `k` od 0 do 1, skok to dwusetna czesc zakresu.
    pub fn turn(&mut self, k: f64) {
        let Some(mut d) = self.dial() else { return };
        let v = (k.clamp(0.0, 1.0) * 200.0).round() / 200.0 * d.high;
        let mut t = format!("{v:.*}", d.places);
        while t.contains('.') && t.ends_with('0') && !t.ends_with(".0") { t.pop(); }
        d.value = t.parse().unwrap_or(d.value);
        let start = d.range.start;
        self.put(d.range, &t, Way::Turning);
        d.range = start..start + t.len();
        self.held = Some(d);
    }
    /// Suwak puszczony: zakres liczy sie od nowa.
    pub fn loose(&mut self) {
        if self.held.take().is_some() { self.way = Way::Once }
    }
}

/// Miejsce [bajty] po tylu szesnastobitowych znakach.
fn wide(text: &str, n: usize) -> usize {
    let mut seen = 0;
    text.char_indices().find(|(_, c)| { seen += c.len_utf16(); seen > n }).map_or(text.len(), |c| c.0)
}
/// Czy koniec wiersza jest w srodku tekstu w cudzyslowie.
fn quoted(row: &str) -> bool {
    open(row).0.is_some()
}
/// Gdzie w wierszu zaczyna sie komentarz; bez komentarza na koncu wiersza.
pub fn note(row: &str) -> usize {
    open(row).1
}
fn open(row: &str) -> (Option<char>, usize) {
    let (mut quote, mut skip) = (None, false);
    for (n, c) in row.char_indices() {
        if std::mem::take(&mut skip) { continue }
        match quote {
            None if c == '#' => return (None, n),
            None if c == '"' || c == '\'' => quote = Some(c),
            Some(_) if c == '\\' => skip = true,
            Some(q) if q == c => quote = None,
            _ => {}
        }
    }
    (quote, row.len())
}
