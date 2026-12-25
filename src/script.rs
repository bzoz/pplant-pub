//! Jezyk programow gracza: maly podzbior Pythona. Kazdy program, ktory tu dziala, znaczy to samo w Pythonie 3.
//! Tekst zamienia sie na liste prostych rozkazow, wiec petla, rekursja ani dlugie wyrazenie nie zajmuja stosu gry.
//! Rozkazy sa liczone: program bez konca zatrzymuje licznik, a nie zegar, i na kazdym komputerze w tym samym miejscu.

use crate::tr::tr;
use std::cmp::Ordering;
use std::sync::Arc;

/// Tyle rozkazow wolno wykonac w jednym wywolaniu.
pub const STEPS: usize = 10_000;
/// Najdluzszy program i najdluzszy napis [bajty].
pub const TEXT: usize = 8192;
const LONG: usize = 1000;
/// Ile ostatnich linii z `print` pamietamy i ile znakow kazdej.
pub const LINES: usize = 50;
const WIDE: usize = 200;
/// Zagniezdzenia: nawiasy, wciecia i wywolania funkcji.
const DEEP: usize = 30;
const BLOCKS: usize = 20;
const CALLS: usize = 100;

macro_rules! slips {
    ($($name:ident $say:literal $tip:literal)*) => {
        /// Rodzaje bledow: co jest zle i co zrobic.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Slip { $($name),* }
        impl Slip {
            pub const ALL: &'static [Slip] = &[$(Slip::$name),*];
            pub fn text(self) -> [&'static str; 2] {
                match self { $(Slip::$name => [$say, $tip]),* }
            }
        }
    };
}

slips! {
    TooLong "Program jest za długi" "Zmieści się 8192 znaków. Skróć go albo usuń komentarze."
    Char "Nieznany znak: {0}" "Usuń go i wpisz z klawiatury. Działania logiczne to and, or i not."
    List "Tu nie ma list ani słowników" "Zapamiętaj wartości w osobnych zmiennych."
    Mixed "Wcięcia są raz ze spacji, a raz z tabulatorów" "Rób wcięcia samymi spacjami, po cztery."
    Indent "Złe wcięcie" "Linie jednego bloku zaczynają się równo. Po dwukropku wcięcie jest o cztery spacje większe."
    Quote "Tekst nie ma końca" "Zamknij go w tej samej linii takim samym cudzysłowem."
    Escape "Nieznany znak po ukośniku: {0}" "Po ukośniku działa n, t, ukośnik i cudzysłów."
    Prefix "Litera przed cudzysłowem: {0}" "Napisz sam tekst, a liczby podaj po przecinku: print('moc', x)."
    Number "Źle zapisana liczba: {0}" "Liczba to same cyfry i ewentualnie kropka."
    Comma "Przecinek w złym miejscu" "Ułamek zapisuje się z kropką: 0.5. Dwie zmienne ustaw w dwóch liniach."
    Paren "Nawias nie ma pary" "Policz nawiasy: każdy otwarty musi być zamknięty."
    Value "Tu brakuje wartości" "Wpisz liczbę, zmienną albo działanie."
    Extra "Nie rozumiem tego miejsca: {0}" "Może brakuje znaku działania, przecinka albo nowej linii."
    Word "Tego słowa tu nie ma: {0}" "Działają: if, elif, else, while, for, def, return, global, break, continue i pass."
    Colon "Brakuje dwukropka" "Linia z if, elif, else, while, for i def kończy się dwukropkiem."
    Equals "Jeden znak = ustawia wartość" "Do porównania służą dwa: =="
    Target "Tego nie da się ustawić" "Po lewej stronie znaku = stoi jedna nazwa, na przykład x albo e.moc_zadana."
    Else "Słowo {0} nie ma swojego if" "Postaw je pod if, z takim samym wcięciem."
    Elif "Po else nie może być warunku" "Napisz elif zamiast else if."
    Inline "Słowo {0} nie działa w środku linii" "Zacznij od niego nową linię."
    For "Pętla for działa tylko z range" "Napisz na przykład: for i in range(10):"
    Loop "Słowo {0} działa tylko w pętli" "Wstaw je do środka while albo for."
    Outside "Słowo {0} działa tylko w funkcji" "Przenieś tę linię do środka def."
    Nested "Funkcja w środku funkcji" "Zacznij def od początku linii."
    Late "Linia global jest za późno: {0}" "Wpisz ją na samym początku funkcji."
    Named "Argumentu nie podaje się z nazwą ani wartością domyślną" "Wpisz same wartości, po przecinku i po kolei."
    Taken "Ta nazwa jest zajęta: {0}" "Wymyśl inną."
    Deep "Za dużo poziomów" "Podziel to na kilka prostszych linii albo na funkcje."
    Field "Elektrownia nie ma wskaźnika {0}" "Sprawdź nazwę na liście wskaźników."
    FieldNear "Elektrownia nie ma wskaźnika {0}" "Może chodziło o {1}?"
    Method "To nie jest funkcja: {0}" "Usuń nawiasy po tej nazwie."
    Unknown "Nieznana nazwa: {0}" "Sprawdź pisownię. Zmienna musi najpierw dostać wartość."
    UnknownNear "Nieznana nazwa: {0}" "Może chodziło o {1}?"
    Early "Zmienna {0} nie ma jeszcze wartości" "Ustaw ją wcześniej, na przykład na początku programu."
    Local "Zmienna {0} nie ma jeszcze wartości w tej funkcji" "Jeśli ma ją pamiętać między krokami, zacznij funkcję od: global {0}"
    Types "Tego nie da się policzyć: {0}" "Działania wymagają liczb. Tekst i liczbę wypiszesz razem: print('moc', x)."
    Missing "Tego nie da się policzyć: {0}" "None to brak wartości. Może ten reaktor nie ma takiego wskaźnika?"
    Bare "To jest funkcja, a nie jej wynik: {0}" "Dopisz nawiasy z argumentami."
    Args "Funkcja {0} dostała złą liczbę argumentów" "Powinno ich być: {1}."
    Zero "Dzielenie przez zero" "Sprawdź dzielnik przez if, zanim podzielisz."
    Big "Za duża liczba" "Sprawdź, czy wartość nie rośnie w każdym kroku."
    Huge "Za długi tekst" "Tekst może mieć najwyżej 1000 znaków."
    Step "Krok w range nie może być zerem" "Wpisz 1 albo -1."
    Endless "Program się nie kończy" "Jedno wywołanie ma 10 000 kroków. Sprawdź, czy pętla kiedyś się zatrzyma."
    Recursion "Funkcja {0} bez końca woła samą siebie" "Dodaj warunek, przy którym kończy się przez return."
    Absent "Ten reaktor nie ma czego ustawić: {0}" "Zapytaj najpierw: if {0} is not None:"
    Flag "Pompa działa albo stoi: {0}" "Ustaw True albo False."
    Place "Ekipa nie zna tego miejsca: {0}" "Możesz wpisać: {1}."
    PlaceNear "Ekipa nie zna tego miejsca: {0}" "Może chodziło o: {1}? Możesz wpisać: {2}."
    ReadOnly "Tego wskaźnika nie da się ustawić: {0}" "Program może ustawić {1}."
    NoStep "Brakuje funkcji krok" "Gra woła ją co sekundę. Napisz: def krok(e):"
    OneArg "Funkcja krok ma mieć jeden parametr" "Napisz: def krok(e):"
}

/// Blad w programie: linia, rodzaj i slowa do wstawienia w tekst.
#[derive(Clone, PartialEq, Debug)]
pub struct Fault {
    pub line: u32,
    pub slip: Slip,
    pub words: [String; 2],
}

impl Fault {
    pub fn new(line: u32, slip: Slip) -> Self {
        Fault { line, slip, words: Default::default() }
    }
    /// Co jest zle i rada, w jezyku gracza.
    pub fn text(&self) -> [String; 2] {
        // Drugie slowo moze miec ciag dalszy w nowej linii.
        let (one, two) = self.words[1].split_once('\n').unwrap_or((&self.words[1], ""));
        self.slip.text().map(|t| tr(t).replace("{0}", &self.words[0]).replace("{1}", one).replace("{2}", two))
    }
}

/// Blad bez linii; dopisuje ja ten, kto wie, gdzie jest.
struct Oops(Slip, String, String);
impl Oops {
    fn at(mut self, line: u32) -> Fault {
        if self.0 == Slip::Types && self.1.split(|c: char| !c.is_alphanumeric()).any(|w| w == "None") { self.0 = Slip::Missing }
        Fault { line, slip: self.0, words: [self.1, self.2] }
    }
}
fn oops<T>(s: Slip, word: impl Into<String>) -> Result<T, Oops> {
    Err(Oops(s, word.into(), String::new()))
}
fn bad<T>(line: u32, s: Slip, word: impl Into<String>) -> Result<T, Fault> {
    Err(Oops(s, word.into(), String::new()).at(line))
}

/// To, co program widzi po kropce: `e.poziom` albo `e.level`. Z `set` mozna to takze ustawic.
pub struct Field {
    pub names: [&'static str; 2],
    pub set: Option<Set>,
}
/// Co wolno wpisac: liczbe z zakresu, prawde albo falsz, albo jedno z miejsc z `Memory::places`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Set {
    Real(f64, f64),
    Flag,
    Place,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Own {
    Print,
    Min,
    Max,
    Abs,
    Round,
    Int,
    Float,
}
const OWN: [(&str, Own); 7] = [("print", Own::Print), ("min", Own::Min), ("max", Own::Max), ("abs", Own::Abs), ("round", Own::Round), ("int", Own::Int), ("float", Own::Float)];
/// Slowa Pythona, ktorych nie wolno uzyc jako nazwy.
const WORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except", "finally", "for",
    "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];
/// Te z nich dzialaja, ale tylko na poczatku linii.
const HERE: [&str; 11] = ["if", "elif", "else", "while", "for", "def", "return", "global", "break", "continue", "pass"];

#[derive(Clone, Debug)]
pub enum Value {
    /// Zmienna, ktora nic jeszcze nie dostala.
    Unset,
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(Arc<str>),
    Func(usize),
    Own(Own),
    /// Elektrownia, czyli argument funkcji `krok`.
    Plant,
    /// Petla for: nastepna liczba, ile ich zostalo i co ile.
    Range(i64, u64, i64),
}

impl Value {
    /// Liczba calkowita; prawda to 1, tak jak w Pythonie.
    fn int(&self) -> Option<i64> {
        match self { Value::Int(n) => Some(*n), Value::Bool(b) => Some(*b as i64), _ => None }
    }
    pub fn real(&self) -> Option<f64> {
        if let Value::Float(x) = self { Some(*x) } else { self.int().map(|n| n as f64) }
    }
    /// Czy to dokladnie ta sama wartosc.
    pub fn same(&self, b: &Value) -> bool {
        match (self, b) {
            (Value::Float(a), Value::Float(b)) => a.to_bits() == b.to_bits(),
            (Value::Text(a), Value::Text(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::None, Value::None) => true,
            _ => false,
        }
    }
    fn truth(&self) -> Result<bool, Oops> {
        Ok(match self {
            Value::Text(t) => !t.is_empty(),
            Value::Func(_) | Value::Own(_) => return oops(Slip::Bare, ""),
            Value::Plant => true,
            v => v.real().is_some_and(|x| x != 0.0),
        })
    }
    /// Tak wypisuje to `print`.
    fn text(&self) -> Option<String> {
        Some(match self {
            Value::None => "None".into(),
            Value::Bool(b) => if *b { "True" } else { "False" }.into(),
            Value::Int(n) => n.to_string(),
            Value::Float(x) => decimal(*x),
            Value::Text(t) => t.to_string(),
            _ => return None,
        })
    }
}

/// Ulamek zapisany tak jak w Pythonie: najkrotszy, ktory daje te sama liczbe.
fn decimal(x: f64) -> String {
    if x.is_nan() { return "nan".into() }
    if x.is_infinite() { return if x > 0.0 { "inf" } else { "-inf" }.into() }
    let mut e = format!("{x:e}");
    // Gdy dwa najkrotsze zapisy sa rownie blisko, Python bierze ten z parzysta cyfra na koncu.
    let long = e.split('e').next().map_or(0, |d| d.bytes().filter(u8::is_ascii_digit).count());
    let even = format!("{x:.*e}", long.max(1) - 1);
    if even.parse() == Ok(x) { e = even }
    let (digits, power) = e.split_once('e').unwrap_or((&e, "0"));
    let power: i32 = power.parse().unwrap_or(0);
    if !(-4..16).contains(&power) { return format!("{digits}e{}{:02}", if power < 0 { '-' } else { '+' }, power.abs()) }
    let places = (long as i32 - 1 - power).max(1) as usize;
    format!("{x:.places$}")
}

/// Porownanie dwoch liczb: calkowita z ulamkiem dokladnie, bez zaokraglania.
fn order(a: &Value, b: &Value) -> Option<Ordering> {
    match (a.int(), b.int()) {
        (Some(x), Some(y)) => Some(x.cmp(&y)),
        (None, Some(_)) => order(b, a).map(Ordering::reverse),
        (Some(x), None) => {
            let y = b.real()?;
            match (x as f64).partial_cmp(&y)? { Ordering::Equal => Some((x as i128).cmp(&(y as i128))), o => Some(o) }
        }
        (None, None) => a.real()?.partial_cmp(&b.real()?),
    }
}

// ---------------------------------------------------------------- slowa i znaki

#[derive(Clone, PartialEq, Debug)]
enum Tok {
    Name(String),
    Int(i64),
    Float(f64),
    Text(String),
    Sign(&'static str),
    /// Koniec linii, poczatek i koniec wciecia, koniec programu.
    Line,
    In,
    Out,
    End,
}

const SIGNS: [&str; 26] = [
    "**=", "//=", "**", "//", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "%=", "+", "-", "*", "/", "%", "<", ">", "=", "(", ")", ",", ":", ";",
];

/// Polskie litery i podobne do nich zwykle.
const POLISH: [(char, char); 9] = [('ą', 'a'), ('ć', 'c'), ('ę', 'e'), ('ł', 'l'), ('ń', 'n'), ('ó', 'o'), ('ś', 's'), ('ź', 'z'), ('ż', 'z')];

fn letter(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || POLISH.iter().any(|p| p.0 == c || p.0.to_uppercase().eq([c]))
}

/// Dzieli tekst na slowa i znaki, kazde z numerem linii.
fn lex(text: &str) -> Result<Vec<(Tok, u32)>, Fault> {
    let (mut out, mut tabs, mut kind, mut open) = (vec![], vec![0], None, vec![]);
    let mut line = 0;
    for raw in text.split('\n') {
        line += 1;
        let c: Vec<char> = raw.strip_suffix('\r').unwrap_or(raw).chars().collect();
        if let Some(q) = c.iter().find(|q| matches!(q, '\r' | '\0')) { return bad(line, Slip::Char, q.escape_default().to_string()) }
        let see = |i: usize| c.get(i).copied().unwrap_or('\n');
        let mut i = 0;
        if open.is_empty() {
            while matches!(see(i), ' ' | '\t') { i += 1 }
            if matches!(see(i), '\n' | '#') { continue }
            if c[..i].iter().any(|q| *kind.get_or_insert(*q) != *q) { return bad(line, Slip::Mixed, "") }
            if i > tabs[tabs.len() - 1] {
                tabs.push(i);
                out.push((Tok::In, line));
            }
            while i < tabs[tabs.len() - 1] {
                tabs.pop();
                out.push((Tok::Out, line));
            }
            if i != tabs[tabs.len() - 1] { return bad(line, Slip::Indent, "") }
        }
        while i < c.len() {
            let (from, q) = (i, c[i]);
            let word = |i: usize| c[from..i.min(c.len())].iter().collect::<String>();
            i += 1;
            let t = match q {
                ' ' | '\t' => continue,
                '#' => break,
                _ if letter(q) => {
                    while letter(see(i)) || see(i).is_ascii_digit() { i += 1 }
                    if matches!(see(i), '"' | '\'') { return bad(line, Slip::Prefix, word(i)) }
                    Tok::Name(word(i))
                }
                _ if q.is_ascii_digit() || q == '.' && see(i).is_ascii_digit() => {
                    let mut whole = q != '.';
                    while see(i).is_ascii_digit() || see(i) == '.' && whole {
                        whole &= see(i) != '.';
                        i += 1;
                    }
                    let sign = matches!(see(i + 1), '+' | '-') as usize;
                    if matches!(see(i), 'e' | 'E') && see(i + 1 + sign).is_ascii_digit() {
                        whole = false;
                        i += 1 + sign;
                        while see(i).is_ascii_digit() { i += 1 }
                    }
                    let w = word(i);
                    if letter(see(i)) || see(i) == '.' || whole && w.starts_with('0') && w.bytes().any(|b| b != b'0') { return bad(line, Slip::Number, word(i + 1)) }
                    if whole {
                        match w.parse() { Ok(n) => Tok::Int(n), Err(_) => return bad(line, Slip::Big, "") }
                    } else {
                        match w.parse() { Ok(x) => Tok::Float(x), Err(_) => return bad(line, Slip::Number, w) }
                    }
                }
                '"' | '\'' => {
                    let mut t = String::new();
                    loop {
                        i += 1;
                        t.push(match see(i - 1) {
                            '\n' => return bad(line, Slip::Quote, ""),
                            '\\' => {
                                i += 1;
                                match see(i - 1) {
                                    'n' => '\n',
                                    't' => '\t',
                                    z @ ('\\' | '\'' | '"') => z,
                                    '\n' => return bad(line, Slip::Quote, ""),
                                    z => return bad(line, Slip::Escape, z),
                                }
                            }
                            z if z == q => break,
                            z => z,
                        });
                    }
                    if t.len() > LONG { return bad(line, Slip::Huge, "") }
                    Tok::Text(t)
                }
                '[' | ']' | '{' | '}' => return bad(line, Slip::List, ""),
                '.' => Tok::Sign("."),
                _ => {
                    let Some(s) = SIGNS.into_iter().find(|s| s.chars().enumerate().all(|(n, z)| see(from + n) == z)) else { return bad(line, Slip::Char, q) };
                    i = from + s.len();
                    if s == "(" { open.push(line) }
                    if s == ")" && open.pop().is_none() { return bad(line, Slip::Paren, "") }
                    Tok::Sign(s)
                }
            };
            out.push((t, line));
        }
        if open.is_empty() { out.push((Tok::Line, line)) }
    }
    if let Some(n) = open.pop() { return bad(n, Slip::Paren, "") }
    for _ in 1..tabs.len() { out.push((Tok::Out, line)) }
    out.push((Tok::End, line));
    Ok(out)
}

// ---------------------------------------------------------------- tekst na rozkazy

#[derive(Clone, Copy, PartialEq, Debug)]
enum Two {
    Add,
    Sub,
    Mul,
    Div,
    Floor,
    Mod,
    Pow,
}
const TWO: [(&str, Two); 7] = [("+", Two::Add), ("-", Two::Sub), ("*", Two::Mul), ("/", Two::Div), ("//", Two::Floor), ("%", Two::Mod), ("**", Two::Pow)];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Test {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    /// `is None` i `is not None`.
    Is,
    IsNot,
}
const TEST: [(&str, Test); 6] = [("==", Test::Eq), ("!=", Test::Ne), ("<", Test::Lt), ("<=", Test::Le), (">", Test::Gt), (">=", Test::Ge)];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Op {
    Const(usize),
    Load(usize),
    Store(usize),
    /// Zmienna funkcji: odczyt i zapis.
    Local(usize),
    Keep(usize),
    /// Wskaznik elektrowni: odczyt i zapis.
    Get(usize),
    Put(usize),
    Two(Two),
    Minus,
    Plus,
    Not,
    Test(Test),
    /// Lancuch `a < b < c`: zostawia pod spodem b dla nastepnego porownania, a na koncu je usuwa.
    Span,
    Nip,
    Jump(usize),
    /// Skok, gdy nieprawda; warunek znika.
    Unless(usize),
    /// Skok, gdy wynik juz znany; wtedy wartosc zostaje.
    And(usize),
    Or(usize),
    Call(usize),
    Back,
    Drop,
    Range(usize),
    Next(usize),
}

#[derive(Debug)]
struct Func {
    name: String,
    line: u32,
    from: usize,
    params: usize,
    /// Nazwy parametrow i zmiennych tej funkcji.
    own: Vec<usize>,
}

/// Gotowy program. Nie zmienia sie w czasie pracy; to, co pamieta, jest w `Memory`.
#[derive(Debug)]
pub struct Code {
    ops: Vec<Op>,
    lines: Vec<u32>,
    consts: Vec<Value>,
    names: Vec<String>,
    funcs: Vec<Func>,
    fields: &'static [Field],
}

#[derive(Clone, Default, Debug)]
pub struct Memory {
    vars: Vec<Value>,
    /// Ostatnie linie z `print`.
    pub out: Vec<String>,
    /// Ile linii wypisal od poczatku.
    pub said: u64,
    /// Miejsca, do ktorych mozna wyslac ekipe.
    pub places: Vec<&'static str>,
}

#[derive(Default)]
struct Scope {
    own: Vec<usize>,
    shared: Vec<usize>,
    seen: Vec<usize>,
}
struct Loop {
    top: usize,
    exits: Vec<usize>,
    each: bool,
}

impl std::fmt::Debug for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.names[0])
    }
}

struct Maker {
    toks: Vec<(Tok, u32)>,
    at: usize,
    code: Code,
    scope: Option<Scope>,
    loops: Vec<Loop>,
    deep: usize,
    blocks: usize,
}

type Made<T = ()> = Result<T, Fault>;

/// Nazwa bez wielkich i polskich liter, do szukania podobnych.
fn plain(s: &str) -> Vec<char> {
    s.to_lowercase().chars().map(|c| POLISH.iter().find(|p| p.0 == c).map_or(c, |p| p.1)).collect()
}
/// Najbardziej podobna nazwa, jezeli rozni sie jedna albo dwiema literami.
fn near<'a>(word: &str, all: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let a = plain(word);
    if a.len() > 40 { return None }
    let far = |b: &str| {
        let b = plain(b);
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, x) in a.iter().enumerate() {
            let mut last = std::mem::replace(&mut row[0], i + 1);
            for (j, y) in b.iter().enumerate() {
                let new = (last + (x != y) as usize).min(row[j] + 1).min(row[j + 1] + 1);
                last = std::mem::replace(&mut row[j + 1], new);
            }
        }
        row[b.len()]
    };
    all.map(|b| (far(b), b)).filter(|m| m.0 <= 2.min((a.len() + 1) / 3)).min_by_key(|m| m.0).map(|m| m.1)
}

impl Maker {
    fn tok(&self) -> &Tok {
        &self.toks[self.at.min(self.toks.len() - 1)].0
    }
    fn line(&self) -> u32 {
        self.toks[self.at.min(self.toks.len() - 1)].1
    }
    fn peek(&self, n: usize) -> &Tok {
        self.toks.get(self.at + n).map_or(&Tok::End, |t| &t.0)
    }
    fn fail<T>(&self, s: Slip, word: impl Into<String>) -> Made<T> {
        bad(self.line(), s, word)
    }
    /// Ten znak nie pasuje w tym miejscu.
    fn odd<T>(&self) -> Made<T> {
        match self.tok().clone() {
            Tok::Line | Tok::End | Tok::In | Tok::Out => self.fail(Slip::Value, ""),
            Tok::Sign("=") => self.fail(Slip::Equals, ""),
            Tok::Sign(",") => self.fail(Slip::Comma, ""),
            Tok::Sign(s) => self.fail(Slip::Extra, s),
            Tok::Name(w) if WORDS.contains(&w.as_str()) => self.fail(if HERE.contains(&w.as_str()) { Slip::Inline } else { Slip::Word }, w),
            Tok::Name(w) => self.fail(Slip::Extra, w),
            Tok::Int(n) => self.fail(Slip::Extra, n.to_string()),
            Tok::Float(x) => self.fail(Slip::Extra, decimal(x)),
            Tok::Text(_) => self.fail(Slip::Extra, "'"),
        }
    }
    fn sign(&mut self, s: &str) -> bool {
        let hit = matches!(self.tok(), Tok::Sign(q) if *q == s);
        self.at += hit as usize;
        hit
    }
    fn word(&mut self, s: &str) -> bool {
        let hit = matches!(self.tok(), Tok::Name(q) if q == s);
        self.at += hit as usize;
        hit
    }
    /// Wlasna nazwa gracza.
    fn name(&mut self) -> Made<usize> {
        let w = match self.tok() { Tok::Name(w) if !WORDS.contains(&w.as_str()) => w.clone(), _ => return self.odd() };
        self.at += 1;
        Ok(self.number(&w))
    }
    fn number(&mut self, w: &str) -> usize {
        self.code.names.iter().position(|n| n == w).unwrap_or_else(|| {
            self.code.names.push(w.into());
            self.code.names.len() - 1
        })
    }
    fn emit(&mut self, op: Op) -> usize {
        self.code.lines.push(self.toks[self.at.saturating_sub(1)].1);
        self.code.ops.push(op);
        self.code.ops.len() - 1
    }
    /// Rozkaz, ktorego blad nalezy do linii z poczatkiem wyrazenia.
    fn emit_at(&mut self, line: u32, op: Op) {
        let n = self.emit(op);
        self.code.lines[n] = line;
    }
    fn constant(&mut self, v: Value) {
        self.code.consts.push(v);
        self.emit(Op::Const(self.code.consts.len() - 1));
    }
    /// Kieruje wczesniejszy skok w to miejsce.
    fn land(&mut self, n: usize) {
        let here = self.code.ops.len();
        match &mut self.code.ops[n] { Op::Jump(to) | Op::Unless(to) | Op::And(to) | Op::Or(to) | Op::Next(to) => *to = here, _ => {} }
    }
    fn load(&mut self, n: usize) {
        if let Some(s) = &mut self.scope { s.seen.push(n) }
        self.emit(Op::Load(n));
    }
    fn store(&mut self, n: usize) -> Made {
        if self.code.names[n] == "range" { return bad(self.toks[self.at.saturating_sub(1)].1, Slip::Taken, "range") }
        if let Some(s) = self.scope.as_mut().filter(|s| !s.shared.contains(&n) && !s.own.contains(&n)) { s.own.push(n) }
        self.emit(Op::Store(n));
        Ok(())
    }

    // --- wyrazenia, od najslabszego dzialania do najmocniejszego ---

    fn nest(&mut self, f: fn(&mut Self) -> Made) -> Made {
        self.deep += 1;
        if self.deep > DEEP { return self.fail(Slip::Deep, "") }
        f(self)?;
        self.deep -= 1;
        Ok(())
    }
    fn expr(&mut self) -> Made {
        self.nest(|m| {
            m.both()?;
            while m.word("or") {
                let j = m.emit(Op::Or(0));
                m.both()?;
                m.land(j);
            }
            Ok(())
        })
    }
    fn both(&mut self) -> Made {
        self.negated()?;
        while self.word("and") {
            let j = self.emit(Op::And(0));
            self.negated()?;
            self.land(j);
        }
        Ok(())
    }
    fn negated(&mut self) -> Made {
        if !self.word("not") { return self.compared() }
        self.nest(Self::negated)?;
        self.emit(Op::Not);
        Ok(())
    }
    fn test(&mut self) -> Made<Option<Test>> {
        if self.word("is") {
            let t = if self.word("not") { Test::IsNot } else { Test::Is };
            return if matches!(self.tok(), Tok::Name(w) if w == "None") { Ok(Some(t)) } else { self.fail(Slip::Word, "is") };
        }
        let t = TEST.into_iter().find(|t| matches!(self.tok(), Tok::Sign(s) if *s == t.0)).map(|t| t.1);
        self.at += t.is_some() as usize;
        Ok(t)
    }
    fn compared(&mut self) -> Made {
        let line = self.line();
        self.sum()?;
        let (mut next, mut outs) = (self.test()?, vec![]);
        while let Some(t) = next {
            self.sum()?;
            next = self.test()?;
            if next.is_some() { self.emit(Op::Span); }
            self.emit_at(line, Op::Test(t));
            if next.is_some() { outs.push(self.emit(Op::And(0))) }
        }
        if outs.is_empty() { return Ok(()) }
        let end = self.emit(Op::Jump(0));
        for j in outs { self.land(j) }
        self.emit(Op::Nip);
        self.land(end);
        Ok(())
    }
    fn left(&mut self, signs: &[&str], part: fn(&mut Self) -> Made) -> Made {
        let line = self.line();
        part(self)?;
        while let Some(s) = signs.iter().find(|s| matches!(self.tok(), Tok::Sign(q) if q == *s)) {
            self.at += 1;
            part(self)?;
            self.two(s, line);
        }
        Ok(())
    }
    fn two(&mut self, sign: &str, line: u32) {
        if let Some(t) = TWO.iter().find(|t| t.0 == sign) { self.emit_at(line, Op::Two(t.1)) }
    }
    fn sum(&mut self) -> Made {
        self.left(&["+", "-"], |m| m.left(&["*", "/", "//", "%"], Self::signed))
    }
    fn signed(&mut self) -> Made {
        let op = if self.sign("-") { Op::Minus } else if self.sign("+") { Op::Plus } else { return self.power() };
        self.nest(Self::signed)?;
        self.emit(op);
        Ok(())
    }
    fn power(&mut self) -> Made {
        let line = self.line();
        self.atom()?;
        loop {
            if self.sign("**") {
                self.nest(Self::signed)?;
                self.two("**", line);
                return Ok(());
            } else if self.sign("(") {
                let n = self.args()?;
                self.emit_at(line, Op::Call(n));
            } else if self.sign(".") {
                let n = self.field()?;
                self.emit_at(line, Op::Get(n));
            } else {
                return Ok(());
            }
        }
    }
    /// Argumenty az do zamykajacego nawiasu.
    fn args(&mut self) -> Made<usize> {
        let mut n = 0;
        while !self.sign(")") {
            if matches!((self.tok(), self.peek(1)), (Tok::Name(_), Tok::Sign("="))) { return self.fail(Slip::Named, "") }
            self.expr()?;
            n += 1;
            if !self.sign(",") && !matches!(self.tok(), Tok::Sign(")")) { return self.odd() }
        }
        Ok(n)
    }
    /// Nazwa po kropce.
    fn field(&mut self) -> Made<usize> {
        let w = match self.tok() { Tok::Name(w) => w.clone(), _ => return self.odd() };
        let Some(n) = self.code.fields.iter().position(|f| f.names.contains(&w.as_str())) else {
            let all = self.code.fields.iter().flat_map(|f| f.names);
            return Err(match near(&w, all) { Some(q) => Oops(Slip::FieldNear, w, q.into()), None => Oops(Slip::Field, w, String::new()) }.at(self.line()));
        };
        self.at += 1;
        if matches!(self.tok(), Tok::Sign("(")) { return self.fail(Slip::Method, w) }
        Ok(n)
    }
    fn atom(&mut self) -> Made {
        let t = self.tok().clone();
        self.at += 1;
        match t {
            Tok::Int(n) => self.constant(Value::Int(n)),
            Tok::Float(x) => self.constant(Value::Float(x)),
            Tok::Text(t) => self.constant(Value::Text(t.into())),
            Tok::Name(w) if w == "None" => self.constant(Value::None),
            Tok::Name(w) if w == "True" || w == "False" => self.constant(Value::Bool(w == "True")),
            Tok::Sign("(") => {
                self.expr()?;
                if !self.sign(")") { return self.odd() }
            }
            _ => {
                self.at -= 1;
                if matches!(t, Tok::Sign(")")) { return self.fail(Slip::Value, "") }
                let n = self.name()?;
                self.load(n);
            }
        }
        Ok(())
    }

    // --- linie ---

    fn colon(&mut self) -> Made {
        if self.sign(":") { return Ok(()) }
        match self.tok() { Tok::Line => self.fail(Slip::Colon, ""), _ => self.odd() }
    }
    /// Dwukropek i to, co po nim: wciete linie albo reszta tej samej.
    fn block(&mut self) -> Made {
        self.colon()?;
        if *self.tok() != Tok::Line { return self.simple() }
        self.at += 1;
        if *self.tok() != Tok::In { return self.fail(Slip::Indent, "") }
        self.at += 1;
        self.blocks += 1;
        if self.blocks > BLOCKS { return self.fail(Slip::Deep, "") }
        while *self.tok() != Tok::Out { self.statement()? }
        self.at += 1;
        self.blocks -= 1;
        Ok(())
    }
    fn statement(&mut self) -> Made {
        if self.word("if") {
            let mut ends = vec![];
            loop {
                self.expr()?;
                let skip = self.emit(Op::Unless(0));
                self.block()?;
                let more = matches!(self.tok(), Tok::Name(w) if w == "elif" || w == "else");
                if more { ends.push(self.emit(Op::Jump(0))) }
                self.land(skip);
                if self.word("elif") { continue }
                if self.word("else") {
                    if matches!(self.tok(), Tok::Name(w) if w == "if") { return self.fail(Slip::Elif, "") }
                    self.block()?;
                }
                break;
            }
            for j in ends { self.land(j) }
        } else if self.word("while") {
            let top = self.code.ops.len();
            self.expr()?;
            let exit = self.emit(Op::Unless(0));
            self.round(top, exit, false)?;
        } else if self.word("for") {
            let n = self.name()?;
            if !self.word("in") || !self.word("range") || !self.sign("(") { return self.fail(Slip::For, "") }
            let many = self.args()?;
            if !(1..=3).contains(&many) { return Err(Oops(Slip::Args, "range".into(), "1-3".into()).at(self.line())) }
            self.emit(Op::Range(many));
            let top = self.emit(Op::Next(0));
            self.store(n)?;
            self.round(top, top, true)?;
        } else if self.word("def") {
            self.function()?;
        } else {
            self.simple()?;
        }
        Ok(())
    }
    /// Wnetrze petli i skok na jej poczatek.
    fn round(&mut self, top: usize, exit: usize, each: bool) -> Made {
        self.loops.push(Loop { top, exits: vec![exit], each });
        self.block()?;
        self.emit(Op::Jump(top));
        for j in self.loops.pop().map_or(vec![], |l| l.exits) { self.land(j) }
        Ok(())
    }
    fn function(&mut self) -> Made {
        if self.scope.is_some() { return self.fail(Slip::Nested, "") }
        let line = self.line();
        let n = self.name()?;
        if !self.sign("(") { return self.fail(Slip::Extra, "def") }
        let mut own = vec![];
        while !self.sign(")") {
            let p = self.name()?;
            if own.contains(&p) || self.code.names[p] == "range" { return self.fail(Slip::Taken, self.code.names[p].clone()) }
            own.push(p);
            if matches!(self.tok(), Tok::Sign("=")) { return self.fail(Slip::Named, "") }
            if !self.sign(",") && !matches!(self.tok(), Tok::Sign(")")) { return self.odd() }
        }
        let over = self.emit(Op::Jump(0));
        let (from, params) = (self.code.ops.len(), own.len());
        // Wyjscie z petli dookola nie dotyczy srodka funkcji.
        let loops = std::mem::take(&mut self.loops);
        self.scope = Some(Scope { own, ..Default::default() });
        self.block()?;
        self.constant(Value::None);
        self.emit(Op::Back);
        self.loops = loops;
        let own = self.scope.take().map_or(vec![], |s| s.own);
        // Dopiero teraz wiadomo, ktore nazwy funkcja ustawia, czyli ktore sa jej wlasne.
        for op in &mut self.code.ops[from..] {
            let mine = |n: &usize| own.iter().position(|o| o == n);
            match op {
                Op::Load(n) => if let Some(k) = mine(n) { *op = Op::Local(k) },
                Op::Store(n) => if let Some(k) = mine(n) { *op = Op::Keep(k) },
                _ => {}
            }
        }
        self.land(over);
        self.code.funcs.push(Func { name: self.code.names[n].clone(), line, from, params, own });
        self.constant(Value::Func(self.code.funcs.len() - 1));
        self.store(n)
    }
    /// Linia bez dwukropka; kilka dzialan moze rozdzielac srednik.
    fn simple(&mut self) -> Made {
        loop {
            self.action()?;
            let more = self.sign(";");
            if *self.tok() == Tok::Line {
                self.at += 1;
                return Ok(());
            }
            if !more { return if matches!(self.tok(), Tok::Sign("=")) { self.fail(Slip::Target, "") } else { self.odd() } }
        }
    }
    fn action(&mut self) -> Made {
        let line = self.line();
        let w = match self.tok() {
            Tok::Name(w) => w.clone(),
            Tok::In => return self.fail(Slip::Indent, ""),
            _ => String::new(),
        };
        match w.as_str() {
            "pass" => { self.at += 1; return Ok(()) }
            "break" | "continue" => {
                self.at += 1;
                let Some((top, each)) = self.loops.last().map(|l| (l.top, l.each)) else { return bad(line, Slip::Loop, w) };
                if w == "continue" {
                    self.emit(Op::Jump(top));
                    return Ok(());
                }
                if each { self.emit(Op::Drop); }
                let j = self.emit(Op::Jump(0));
                if let Some(l) = self.loops.last_mut() { l.exits.push(j) }
                return Ok(());
            }
            "return" => {
                if self.scope.is_none() { return self.fail(Slip::Outside, w) }
                self.at += 1;
                if matches!(self.tok(), Tok::Line | Tok::Sign(";")) { self.constant(Value::None) } else { self.expr()? }
                self.emit(Op::Back);
                return Ok(());
            }
            "global" => {
                if self.scope.is_none() { return self.fail(Slip::Outside, w) }
                self.at += 1;
                loop {
                    let n = self.name()?;
                    let name = self.code.names[n].clone();
                    let Some(s) = &mut self.scope else { break };
                    if s.own.contains(&n) || s.seen.contains(&n) { return bad(line, Slip::Late, name) }
                    s.shared.push(n);
                    if !self.sign(",") { break }
                }
                return Ok(());
            }
            "else" | "elif" => return self.fail(Slip::Else, w),
            _ => {}
        }
        // Przypisanie poznaje sie po znaku za nazwa albo za wskaznikiem.
        let set = |t: &Tok| match t { Tok::Sign("=") => Some(""), Tok::Sign(s) => s.strip_suffix('=').filter(|s| TWO.iter().any(|t| t.0 == *s)), _ => None };
        let own = !w.is_empty() && !WORDS.contains(&w.as_str());
        if let Some(sign) = set(self.peek(1)).filter(|_| own) {
            let n = self.name()?;
            if !sign.is_empty() { self.load(n) }
            self.at += 1;
            self.expr()?;
            if !sign.is_empty() { self.two(sign, line) }
            return self.store(n);
        }
        if let Some(sign) = set(self.peek(3)).filter(|_| own && matches!((self.peek(1), self.peek(2)), (Tok::Sign("."), Tok::Name(_)))) {
            let n = self.name()?;
            self.at += 1;
            let f = self.field()?;
            if self.code.fields[f].set.is_none() {
                // Rada jest w tym samym jezyku co nazwa.
                let k = matches!(&self.toks[self.at - 1].0, Tok::Name(q) if q == self.code.fields[f].names[1]) as usize;
                let can: Vec<_> = self.code.fields.iter().filter(|q| q.set.is_some()).map(|q| q.names[k]).collect();
                return Err(Oops(Slip::ReadOnly, self.code.fields[f].names[k].into(), can.join(", ")).at(line));
            }
            if !sign.is_empty() {
                self.load(n);
                self.emit(Op::Get(f));
            }
            self.at += 1;
            self.expr()?;
            if !sign.is_empty() { self.two(sign, line) }
            self.load(n);
            self.emit(Op::Put(f));
            return Ok(());
        }
        self.expr()?;
        self.emit(Op::Drop);
        Ok(())
    }
}

impl Code {
    pub fn new(text: &str, fields: &'static [Field]) -> Result<Code, Fault> {
        if text.len() > TEXT { return bad(1, Slip::TooLong, "") }
        let code = Code { ops: vec![], lines: vec![], consts: vec![], names: vec![], funcs: vec![], fields };
        let mut m = Maker { toks: lex(text)?, at: 0, code, scope: None, loops: vec![], deep: 0, blocks: 0 };
        while *m.tok() != Tok::End { m.statement()? }
        m.constant(Value::None);
        m.emit(Op::Back);
        let c = m.code;
        // Nazwa, ktorej nikt nigdzie nie ustawia, to literowka: lepiej powiedziec od razu niz w srodku awarii.
        let mut known: Vec<bool> = c.names.iter().map(|n| OWN.iter().any(|o| o.0 == n)).collect();
        for op in &c.ops { if let Op::Store(n) = op { known[*n] = true } }
        for (op, line) in c.ops.iter().zip(&c.lines) {
            let Op::Load(n) = *op else { continue };
            if known[n] { continue }
            let all = (0..c.names.len()).filter(|&q| known[q]).map(|q| c.names[q].as_str()).chain(OWN.map(|o| o.0)).chain(["True", "False", "None"]);
            let word = c.names[n].clone();
            return Err(match near(&word, all) { Some(q) => Oops(Slip::UnknownNear, word, q.into()), None => Oops(Slip::Unknown, word, String::new()) }.at(*line));
        }
        Ok(c)
    }
    /// Czy gdziekolwiek ustawia ktorys wskaznik.
    pub fn steers(&self) -> bool {
        self.ops.iter().any(|o| matches!(o, Op::Put(_)))
    }
    /// Pamiec przed pierwszym uruchomieniem: same wbudowane funkcje.
    pub fn memory(&self) -> Memory {
        Memory { vars: self.names.iter().map(|n| OWN.iter().find(|o| o.0 == n).map_or(Value::Unset, |o| Value::Own(o.1))).collect(), ..Default::default() }
    }
    /// Funkcja o ktorejs z tych nazw: numer, liczba parametrow i linia.
    pub fn find(&self, m: &Memory, names: &[&str]) -> Option<(usize, usize, u32)> {
        names.iter().find_map(|w| match m.vars.get(self.names.iter().position(|n| n == w)?)? {
            Value::Func(f) => Some((*f, self.funcs[*f].params, self.funcs[*f].line)),
            _ => None,
        })
    }
    /// Wykonuje linie poza funkcjami.
    pub fn run(&self, m: &mut Memory) -> Result<(), Fault> {
        self.go(m, 0, vec![], vec![], &mut [])
    }
    /// Wola funkcje jednego argumentu i daje jej elektrownie. `seen` to wartosci wskaznikow.
    pub fn call(&self, m: &mut Memory, f: usize, seen: &mut [Value]) -> Result<(), Fault> {
        let q = &self.funcs[f];
        let mut stack = vec![Value::Plant];
        stack.resize(q.own.len().max(1), Value::Unset);
        self.go(m, q.from, stack, vec![(usize::MAX, 0, f)], seen)
    }

    fn show(&self, v: &Value) -> String {
        let cut = |s: &str| if s.chars().count() > 20 { s.chars().take(20).collect::<String>() + "…" } else { s.into() };
        match v {
            Value::Text(t) => format!("'{}'", cut(t)),
            Value::Func(f) => cut(&self.funcs[*f].name),
            Value::Own(o) => OWN.iter().find(|w| w.1 == *o).map_or("", |w| w.0).into(),
            Value::Plant => "e".into(),
            v => v.text().unwrap_or_default(),
        }
    }

    /// Wlasciwa praca. Ramka to powrot, poczatek zmiennych na stosie i numer funkcji.
    fn go(&self, m: &mut Memory, mut pc: usize, mut st: Vec<Value>, mut frames: Vec<(usize, usize, usize)>, seen: &mut [Value]) -> Result<(), Fault> {
        let mut left = STEPS;
        loop {
            let line = self.lines[pc];
            if left == 0 { return bad(line, Slip::Endless, "") }
            left -= 1;
            let op = self.ops[pc];
            pc += 1;
            self.turn(op, m, &mut pc, &mut st, &mut frames, seen, &mut left).map_err(|o| o.at(line))?;
            if pc == usize::MAX { return Ok(()) }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn turn(&self, op: Op, m: &mut Memory, pc: &mut usize, st: &mut Vec<Value>, frames: &mut Vec<(usize, usize, usize)>, seen: &mut [Value], left: &mut usize) -> Result<(), Oops> {
        let mut pop = || st.pop().unwrap_or(Value::None);
        let new = match op {
            Op::Const(n) => self.consts[n].clone(),
            Op::Load(n) => match &m.vars[n] { Value::Unset => return oops(Slip::Early, &self.names[n]), v => v.clone() },
            Op::Store(n) => { m.vars[n] = pop(); return Ok(()) }
            Op::Local(n) => {
                let (_, base, f) = frames[frames.len() - 1];
                match &st[base + n] { Value::Unset => return oops(Slip::Local, &self.names[self.funcs[f].own[n]]), v => v.clone() }
            }
            Op::Keep(n) => {
                let v = pop();
                st[frames[frames.len() - 1].1 + n] = v;
                return Ok(());
            }
            Op::Get(n) => match pop() { Value::Plant => seen.get(n).cloned().unwrap_or(Value::None), v => return oops(Slip::Types, format!("{}.{}", self.show(&v), self.fields[n].names[0])) },
            Op::Put(n) => {
                let (to, v) = (pop(), pop());
                let (field, name) = (&self.fields[n], format!("{}.{}", self.show(&to), self.fields[n].names[0]));
                let wrong = || oops(Slip::Types, format!("{name} = {}", self.show(&v)));
                if !matches!(to, Value::Plant) { return wrong() }
                if matches!(seen.get(n), Some(Value::None)) { return oops(Slip::Absent, name) }
                let new = match (field.set, &v) {
                    (Some(Set::Real(lo, hi)), v) => match v.real().filter(|x| !x.is_nan()) { Some(x) => Value::Float(x.clamp(lo, hi)), None => return wrong() },
                    (Some(Set::Flag), Value::Bool(b)) => Value::Bool(*b),
                    (Some(Set::Flag), v) => return oops(Slip::Flag, format!("{name} = {}", self.show(v))),
                    // Pusty tekst znaczy: nigdzie.
                    (Some(Set::Place), Value::Text(t)) if t.is_empty() || m.places.contains(&&**t) => v.clone(),
                    (Some(Set::Place), v) => {
                        let all = m.places.iter().map(|q| format!("\"{q}\"")).collect::<Vec<_>>().join(", ");
                        let close = if let Value::Text(t) = v { near(t, m.places.iter().copied()) } else { None };
                        return Err(match close {
                            Some(q) => Oops(Slip::PlaceNear, self.show(v), format!("{q}\n{all}")),
                            None => Oops(Slip::Place, self.show(v), all),
                        });
                    }
                    (None, _) => return wrong(),
                };
                if let Some(s) = seen.get_mut(n) { *s = new }
                return Ok(());
            }
            Op::Two(t) => {
                let (b, a) = (pop(), pop());
                two(t, &a, &b).or_else(|s| {
                    if s != Slip::Types { return oops(s, "") }
                    if matches!(a, Value::Func(_) | Value::Own(_)) { return oops(Slip::Bare, self.show(&a)) }
                    if matches!(b, Value::Func(_) | Value::Own(_)) { return oops(Slip::Bare, self.show(&b)) }
                    oops(s, format!("{} {} {}", self.show(&a), TWO[t as usize].0, self.show(&b)))
                })?
            }
            Op::Minus | Op::Plus => {
                let v = pop();
                match (op, v.int(), v.real()) {
                    (Op::Minus, Some(n), _) => Value::Int(n.checked_neg().map_or_else(|| oops(Slip::Big, ""), Ok)?),
                    (_, Some(n), _) => Value::Int(n),
                    (Op::Minus, _, Some(x)) => Value::Float(-x),
                    (_, _, Some(x)) => Value::Float(x),
                    _ => return oops(Slip::Types, format!("{}{}", if op == Op::Minus { "-" } else { "+" }, self.show(&v))),
                }
            }
            Op::Not => { let v = pop(); Value::Bool(!self.truth(&v)?) }
            Op::Test(t) => { let (b, a) = (pop(), pop()); Value::Bool(self.test(t, &a, &b)?) }
            Op::Span => {
                let (b, a) = (pop(), pop());
                st.extend([b.clone(), a]);
                b
            }
            Op::Nip => { let v = pop(); pop(); v }
            Op::Jump(to) => { *pc = to; return Ok(()) }
            Op::Unless(to) => {
                let v = pop();
                if !self.truth(&v)? { *pc = to }
                return Ok(());
            }
            Op::And(to) | Op::Or(to) => {
                let v = pop();
                if self.truth(&v)? == matches!(op, Op::And(_)) { return Ok(()) }
                *pc = to;
                v
            }
            Op::Drop => { pop(); return Ok(()) }
            Op::Range(n) => {
                let mut a = [0, 0, 1];
                for k in (0..n).rev() {
                    let v = pop();
                    let Some(x) = v.int() else { return oops(Slip::Types, format!("range({})", self.show(&v))) };
                    a[if n == 1 { 1 } else { k }] = x;
                }
                let [from, to, by] = a.map(|x| x as i128);
                if by == 0 { return oops(Slip::Step, "") }
                let many = if by > 0 { (to - from + by - 1) / by } else { (from - to - by - 1) / -by };
                Value::Range(a[0], many.clamp(0, u64::MAX as i128) as u64, a[2])
            }
            Op::Next(to) => {
                let Value::Range(now, many, by) = pop() else { return Ok(()) };
                if many == 0 { *pc = to; return Ok(()) }
                st.push(Value::Range(now.wrapping_add(by), many - 1, by));
                Value::Int(now)
            }
            Op::Call(n) => {
                let from = st.len() - n;
                match st[from - 1].clone() {
                    Value::Func(f) => {
                        let q = &self.funcs[f];
                        if q.params != n { return Err(Oops(Slip::Args, q.name.clone(), q.params.to_string())) }
                        if frames.len() >= CALLS { return oops(Slip::Recursion, &q.name) }
                        st.remove(from - 1);
                        st.resize(from - 1 + q.own.len(), Value::Unset);
                        // Zmienne funkcji tez kosztuja: inaczej rekursja z tysiacem zmiennych liczylaby sie dlugo.
                        *left = left.saturating_sub(q.own.len());
                        frames.push((*pc, from - 1, f));
                        *pc = q.from;
                        return Ok(());
                    }
                    Value::Own(o) => {
                        let args = st.split_off(from);
                        st.pop();
                        self.own(o, &args, m)?
                    }
                    v => return oops(Slip::Method, self.show(&v)),
                }
            }
            Op::Back => {
                let v = pop();
                let (to, base, _) = frames.pop().unwrap_or((usize::MAX, 0, 0));
                st.truncate(base);
                *pc = to;
                v
            }
        };
        st.push(new);
        Ok(())
    }

    fn truth(&self, v: &Value) -> Result<bool, Oops> {
        v.truth().map_err(|o| Oops(o.0, self.show(v), String::new()))
    }
    fn test(&self, t: Test, a: &Value, b: &Value) -> Result<bool, Oops> {
        use Value::*;
        for v in [a, b] { if matches!(v, Func(_) | Own(_)) { return oops(Slip::Bare, self.show(v)) } }
        let same = || match (a, b) { (Text(a), Text(b)) => a == b, (None, None) | (Plant, Plant) => true, _ => order(a, b) == Some(Ordering::Equal) };
        let o = match t {
            Test::Is => return Ok(matches!(a, None)),
            Test::IsNot => return Ok(!matches!(a, None)),
            Test::Eq => return Ok(same()),
            Test::Ne => return Ok(!same()),
            _ => match (a, b) {
                (Text(a), Text(b)) => Some(a.cmp(b)),
                _ if a.real().is_some() && b.real().is_some() => order(a, b),
                _ => return oops(Slip::Types, format!("{} {} {}", self.show(a), TEST[t as usize].0, self.show(b))),
            },
        };
        Ok(match t { Test::Lt => o == Some(Ordering::Less), Test::Gt => o == Some(Ordering::Greater), Test::Le => o.is_some_and(Ordering::is_le), _ => o.is_some_and(Ordering::is_ge) })
    }

    /// Funkcje wbudowane.
    fn own(&self, o: Own, a: &[Value], m: &mut Memory) -> Result<Value, Oops> {
        let name = OWN[o as usize].0;
        let show = || Oops(Slip::Types, format!("{name}({})", a.iter().take(3).map(|v| self.show(v)).collect::<Vec<_>>().join(", ")), String::new());
        let many = match o { Own::Print => 0..=usize::MAX, Own::Min | Own::Max => 2..=usize::MAX, Own::Round => 1..=2, _ => 1..=1 };
        if !many.contains(&a.len()) { return Err(Oops(Slip::Args, name.into(), match o { Own::Min | Own::Max => "2+", Own::Round => "1-2", _ => "1" }.into())) }
        for v in a { if matches!(v, Value::Func(_) | Value::Own(_)) { return oops(Slip::Bare, self.show(v)) } }
        Ok(match o {
            Own::Print => {
                let mut line = String::new();
                for (n, v) in a.iter().enumerate() {
                    let Some(t) = v.text() else { return Err(show()) };
                    if n > 0 { line.push(' ') }
                    if line.len() < 4 * WIDE { line += &t }
                }
                for t in line.split('\n') {
                    m.out.push(t.chars().take(WIDE).collect());
                    m.said += 1;
                }
                let old = m.out.len().saturating_sub(LINES);
                m.out.drain(..old);
                Value::None
            }
            Own::Min | Own::Max => {
                let mut best = &a[0];
                for v in &a[1..] { if self.test(if o == Own::Min { Test::Lt } else { Test::Gt }, v, best)? { best = v } }
                best.clone()
            }
            Own::Abs => match (a[0].int(), a[0].real()) {
                (Some(n), _) => Value::Int(n.checked_abs().map_or_else(|| oops(Slip::Big, ""), Ok)?),
                (_, Some(x)) => Value::Float(x.abs()),
                _ => return Err(show()),
            },
            Own::Float => match a[0].real() { Some(x) => Value::Float(x), None => return Err(show()) },
            Own::Int | Own::Round => {
                let Some(x) = a[0].real() else { return Err(show()) };
                let places = a.get(1).map(|v| v.int().filter(|n| *n >= 0).ok_or_else(show)).transpose()?;
                match (a[0].int(), places) {
                    (Some(n), _) => Value::Int(n),
                    _ if !x.is_finite() => return oops(Slip::Big, ""),
                    // Dokladne zaokraglenie dziesietne, polowki do parzystej: tak samo liczy Python.
                    (_, Some(n)) => Value::Float(format!("{x:.*}", n.min(323) as usize).parse().unwrap_or(x)),
                    _ => {
                        let y = if o == Own::Int { x.trunc() } else { x.round_ties_even() };
                        if y.abs() >= 9.2e18 { return oops(Slip::Big, "") }
                        Value::Int(y as i64)
                    }
                }
            }
        })
    }
}

/// Dzialanie na dwoch wartosciach, z reszta i zaokraglaniem jak w Pythonie.
fn two(t: Two, a: &Value, b: &Value) -> Result<Value, Slip> {
    if let (Value::Text(x), Value::Text(y), Two::Add) = (a, b, t) {
        if x.len() + y.len() > LONG { return Err(Slip::Huge) }
        return Ok(Value::Text((x.to_string() + y).into()));
    }
    let times = match (a, b) { (Value::Text(x), n) | (n, Value::Text(x)) if t == Two::Mul => n.int().map(|n| (x, n)), _ => None };
    if let Some((x, n)) = times {
        let n = n.max(0) as usize;
        if x.len().saturating_mul(n) > LONG { return Err(Slip::Huge) }
        return Ok(Value::Text(x.repeat(n).into()));
    }
    if let (Some(x), Some(y)) = (a.int(), b.int()) {
        let whole = |n: Option<i64>| n.map(Value::Int).ok_or(Slip::Big);
        if y == 0 && matches!(t, Two::Div | Two::Floor | Two::Mod) || x == 0 && y < 0 && t == Two::Pow { return Err(Slip::Zero) }
        return match t {
            Two::Add => whole(x.checked_add(y)),
            Two::Sub => whole(x.checked_sub(y)),
            Two::Mul => whole(x.checked_mul(y)),
            // Wieksze liczby zaokraglilyby sie dwa razy.
            Two::Div if x.unsigned_abs().max(y.unsigned_abs()) > 1 << 53 => Err(Slip::Big),
            Two::Div => Ok(Value::Float(x as f64 / y as f64)),
            Two::Floor => whole(x.checked_div(y).map(|q| q - (x % y != 0 && (x < 0) != (y < 0)) as i64)),
            Two::Mod => {
                let r = x.wrapping_rem(y);
                Ok(Value::Int(if r != 0 && (r < 0) != (y < 0) { r + y } else { r }))
            }
            Two::Pow if y < 0 => Ok(Value::Float((x as f64).powf(y as f64))),
            Two::Pow => whole(u32::try_from(y).ok().and_then(|y| x.checked_pow(y))),
        };
    }
    let (Some(x), Some(y)) = (a.real(), b.real()) else { return Err(Slip::Types) };
    if y == 0.0 && matches!(t, Two::Div | Two::Floor | Two::Mod) || x == 0.0 && y < 0.0 && t == Two::Pow { return Err(Slip::Zero) }
    // Reszta ma znak dzielnika, a iloraz jest do niej dopasowany.
    let split = || {
        let (mut rest, mut by) = (x % y, (x - x % y) / y);
        if rest == 0.0 { rest = 0.0f64.copysign(y) } else if (y < 0.0) != (rest < 0.0) { (rest, by) = (rest + y, by - 1.0) }
        let low = by.floor();
        (if by == 0.0 { 0.0f64.copysign(x / y) } else if by - low > 0.5 { low + 1.0 } else { low }, rest)
    };
    Ok(Value::Float(match t {
        Two::Add => x + y,
        Two::Sub => x - y,
        Two::Mul => x * y,
        Two::Div => x / y,
        Two::Floor => split().0,
        Two::Mod => split().1,
        Two::Pow => {
            if x < 0.0 && x.is_finite() && y.is_finite() && y != y.floor() { return Err(Slip::Types) }
            let z = x.powf(y);
            if z.is_infinite() && x.is_finite() && y.is_finite() { return Err(Slip::Big) }
            z
        }
    }))
}
