//! Programy gracza: jezyk zgodny z Pythonem, bezpieczne wykonanie, sterowanie moca i strona na ekranie.
use elektrownia::app::{App, Input, Key, Stroke};
use elektrownia::auto::{Act, Rule, Sensor};
use elektrownia::desk::Desk;
use elektrownia::pilot::{Pilot, Program, FIELDS, READY};
use elektrownia::plan::{Fuel, Kind, Plan};
use elektrownia::run::Run;
use elektrownia::script::{Code, Fault, Slip, Value, LINES, STEPS, TEXT};
use elektrownia::shift::{Place, Shift, DAY};
use std::sync::{Mutex, MutexGuard};

/// Jezyk jest wspolny dla calego procesu, wiec testy, ktore go zmieniaja albo czytaja, ida po kolei.
static TONGUE: Mutex<()> = Mutex::new(());
fn tongue() -> MutexGuard<'static, ()> {
    let g = TONGUE.lock().unwrap_or_else(|e| e.into_inner());
    elektrownia::tr::set_english(false);
    g
}
const POLISH: &str = "ąćęłńóśźżĄĆĘŁŃÓŚŹŻ";

/// Uruchamia program bez elektrowni: co wypisal i na czym stanal.
fn play(text: &str) -> (Vec<String>, Option<Fault>) {
    let code = match Code::new(text, &[]) { Ok(c) => c, Err(f) => return (vec![], Some(f)) };
    let mut m = code.memory();
    let end = code.run(&mut m).err();
    (m.out, end)
}

#[derive(serde::Deserialize)]
struct Real {
    program: String,
    out: String,
    line: u32,
}

/// Wyniki zapisal prawdziwy Python (`tools/python_wyniki.py`). Nasz jezyk moze odmowic, ale nie moze policzyc inaczej.
#[test]
fn zgadza_sie_z_pythonem() {
    let text = std::env::var("PROGRAMY").ok().map_or_else(|| include_str!("python.json").to_string(), |f| std::fs::read_to_string(f).unwrap());
    let all: Vec<Real> = serde_json::from_str(&text).unwrap();
    let (mut same, mut limits, mut wrong) = (0, 0, vec![]);
    for r in &all {
        let (out, end) = play(&r.program);
        // Granica 64 bitow, dlugosci tekstu i liczby krokow jest nasza.
        if end.as_ref().is_some_and(|f| matches!(f.slip, Slip::Big | Slip::Huge | Slip::Endless)) && r.line != end.as_ref().unwrap().line { limits += 1; continue }
        let real: Vec<&str> = r.out.lines().collect();
        let line = end.as_ref().map_or(0, |f| f.line);
        if out != real[real.len().saturating_sub(LINES)..] || line != r.line { wrong.push((r, out, end)) } else { same += 1 }
    }
    println!("zgodnych {same}, nasza granica {limits}, z {}", all.len());
    for (r, out, end) in wrong.iter().take(5) { println!("--- {}\n=== Python: {:?} linia {}\n=== tu: {out:?} {end:?}", r.program, r.out, r.line) }
    assert!(wrong.is_empty(), "{} programow z innym wynikiem", wrong.len());
    assert!(same > 250 && limits * 20 < all.len(), "{same} {limits}");
}

/// Kazdy rodzaj bledu: program i linia, ktora ma byc wskazana.
fn slips() -> Vec<(Slip, u32, String)> {
    use Slip::*;
    let long = "#".repeat(TEXT + 1);
    let deep = format!("x = {}1{}", "(".repeat(60), ")".repeat(60));
    let all = [
        (TooLong, 1, long.as_str()), (Char, 2, "x = 1\ny = x & 3"), (List, 1, "x = [1]"), (Mixed, 4, "if 1:\n    x = 1\nif 1:\n\tx = 2"),
        (Indent, 2, "x = 1\n  y = 2"), (Quote, 1, "x = 'a"), (Escape, 1, "x = '\\q'"), (Prefix, 1, "x = f'a'"), (Number, 1, "x = 12abc"),
        (Comma, 1, "x = 0,5"), (Paren, 1, "x = (1 + 2\ny = 3"), (Value, 1, "x ="), (Extra, 1, "x = 1 2"), (Word, 1, "import math"),
        (Colon, 1, "if 1\n    x = 1"), (Equals, 2, "x = 1\nif x = 1:\n    x = 2"), (Target, 1, "1 = 2"), (Else, 1, "else:\n    x = 1"),
        (Elif, 3, "if 1:\n    x = 1\nelse if 2:\n    x = 2"), (Inline, 1, "x = if 1"), (For, 1, "for i in 5:\n    pass"), (Loop, 1, "break"),
        (Outside, 1, "return 1"), (Nested, 2, "def f():\n    def g():\n        pass"), (Late, 4, "x = 1\ndef f():\n    x = 2\n    global x"),
        (Named, 1, "print(x=1)"), (Taken, 1, "range = 3"), (Deep, 1, deep.as_str()), (Field, 2, "def krok(e):\n    x = e.smok"),
        (FieldNear, 2, "def krok(e):\n    x = e.pozim"), (Method, 2, "def krok(e):\n    x = e.moc()"), (Unknown, 1, "x = kwiatek"),
        (UnknownNear, 2, "licznik = 0\nx = liczik"), (Early, 1, "x = y\ny = 1"), (Local, 3, "x = 0\ndef f():\n    x += 1\nf()"), (Types, 1, "x = 'a' + 1"),
        (Missing, 3, "def krok(e):\n    pass\nx = None > 5"),
        (Bare, 1, "x = print + 1"), (Args, 3, "def f(a):\n    return a\nf()"), (Zero, 2, "x = 0\ny = 1 / x"), (Big, 1, "x = 9 ** 99"),
        (Huge, 1, "x = 'a' * 2000"), (Step, 1, "for i in range(1, 5, 0):\n    pass"), (Endless, 1, "while True: pass"),
        (Recursion, 2, "def f():\n    return f()\nf()"), (ReadOnly, 2, "def krok(e):\n    e.poziom = 1"),
        (Absent, 2, "def krok(e):\n    e.bor_zadany = 900"), (Flag, 2, "def krok(e):\n    e.pompa_zasilajaca = 1"),
        (Place, 2, "def step(e):\n    e.crew = 'Kitchen'"), (PlaceNear, 3, "def krok(e):\n    e.ekipa = ''\n    e.ekipa = 'pompa chlodzaca'"), (NoStep, 1, "x = 1"), (OneArg, 1, "def krok():\n    pass"),
    ];
    all.map(|(s, n, t)| (s, n, t.to_string())).into()
}

#[test]
fn kazdy_blad_ma_linie_i_dwa_jezyki() {
    let _g = tongue();
    let all = slips();
    for s in Slip::ALL { assert!(all.iter().any(|a| a.0 == *s), "brak przykladu: {s:?}") }
    for (slip, line, text) in all {
        let flown = || { let mut r = go(&text); r.plant.run(1.01); r.plant.pilot.unwrap().fault };
        let f = Pilot::new(&text).fault.or_else(flown).unwrap_or_else(|| panic!("{slip:?} przeszedl"));
        assert_eq!((f.slip, f.line), (slip, line), "{text:.80}");
        elektrownia::tr::set_english(false);
        let pl = f.text();
        elektrownia::tr::set_english(true);
        let en = f.text();
        for (a, b) in pl.iter().zip(&en) {
            assert!(a != b && !a.is_empty() && (slip == Slip::PlaceNear || !b.contains(|c| POLISH.contains(c))) && !format!("{a}{b}").contains(['{', '}']), "{slip:?}: {a} / {b}");
        }
    }
    elektrownia::tr::set_english(true);
    for r in &READY { for t in [r.name, r.about] { assert!(elektrownia::tr::tr(t) != t, "{t}") } }
    elektrownia::tr::set_english(false);
}

/// Przy zlej nazwie miejsca blad wymienia te, ktore zna ekipa w tym reaktorze, w jezyku programu.
#[test]
fn blad_wymienia_miejsca_ekipy() {
    let _g = tongue();
    let tip = |f: Fuel, text: &str| {
        let plan = Plan { program: Some(Program { on: true, text: text.into(), own: None }), ..Plan::preset(f) };
        let mut r = Run::new(&plan.check(), &plan).unwrap();
        r.plant.run(1.01);
        r.plant.pilot.unwrap().fault.unwrap().text()[1].clone()
    };
    assert_eq!(tip(Fuel::Heavy, "def krok(e):\n    e.ekipa = 'Kuchnia'"), "Możesz wpisać: \"Czujnik poziomu wody\", \"Pompa chłodząca\", \"Rurki wytwornicy pary\", \"Prysznic stabilizatora\", \"Zbiornik moderatora\".");
    let near = tip(Fuel::Pebble, "def krok(e):\n    e.ekipa = 'dmuchawa'");
    assert!(near.contains("\"Dmuchawa helu\"") && !near.contains("Zbiornik"), "{near}");
    let near = tip(Fuel::Pwr, "def step(e):\n    e.crew = 'cooling pomp'");
    assert!(near.starts_with("Może chodziło o: Cooling pump? Możesz wpisać: \"Water level sensor\"") && near.contains("\"Boron solution valve\""), "{near}");
}

/// Program bez konca staje na liczniku krokow i nie zajmuje stosu gry: watek ma tylko 256 KB.
#[test]
fn petla_i_rekursja_bez_konca() {
    let run = || {
        for t in ["while True:\n    pass", "x = 1\nwhile x:\n    x += 1", "for i in range(10 ** 18):\n    print(i)", "while True:\n    print('a' * 999)"] {
            assert_eq!(play(t).1.unwrap().slip, Slip::Endless, "{t}");
        }
        for t in ["def f():\n    f()\nf()", "def f(n):\n    return g(n + 1)\ndef g(n):\n    return f(n)\nf(0)"] {
            assert_eq!(play(t).1.unwrap().slip, Slip::Recursion, "{t}");
        }
        for (a, b) in [("(", ")"), ("-", ""), ("not ", ""), ("2 ** ", ""), ("abs(", ")")] {
            for n in [25, 2000] {
                let end = play(&format!("x = {}1{}", a.repeat(n), b.repeat(n))).1;
                assert!(n < 30 || matches!(end.as_ref().unwrap().slip, Slip::Deep | Slip::TooLong), "{a} {n} {end:?}");
            }
        }
        let steps: String = (0..90).map(|n| format!("{}if 1:\n", " ".repeat(n))).collect();
        assert_eq!(play(&(steps + &" ".repeat(90) + "pass")).1.unwrap().slip, Slip::Deep);
        // Program dluzszy od granicy krokow w sumie, ale nie w jednym wywolaniu, dziala dalej.
        let code = Code::new("n = 0\ndef krok(e):\n    global n\n    for i in range(500):\n        n += 1", FIELDS).unwrap();
        let mut m = code.memory();
        code.run(&mut m).unwrap();
        let f = code.find(&m, &["krok"]).unwrap().0;
        for _ in 0..STEPS / 100 { code.call(&mut m, f, &mut []).unwrap() }
    };
    std::thread::Builder::new().stack_size(256 << 10).spawn(run).unwrap().join().unwrap();
}

/// Losowe liczby z jednego ziarna.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n.max(1)
    }
    fn pick<'a>(&mut self, v: &[&'a str]) -> &'a str {
        v[self.roll(v.len())]
    }
}

/// Dowolny tekst: albo dziala, albo jest blad z linia, ktora istnieje. Nigdy panika.
#[test]
fn smieci_nie_wywracaja_gry() {
    let bits = [
        "if", "elif", "else", "while", "for", "in", "range", "def", "return", "global", "break", "continue", "pass", "and", "or", "not", "is", "None", "True", "print", "min", "max", "abs", "round",
        "int", "float", "krok", "e", "x", "y", "e.moc", "e.moc_zadana", "e.scram", "(", "(", ")", ")", ",", ":", ":", ";", "=", "=", "==", "<", ">=", "+", "-", "*", "/", "//", "%", "**", "+=", "**=", ".", "[", "'a'", "\"", "\\",
        "0", "1", "-1", "0.5", "1e308", "9223372036854775807", "9" , "#", "\n", "\n", "\n    ", "\n    ", "\n        ", "\n\t", "\r", "\0", "ż", "漢", "\u{202e}", "🙂",
    ];
    let real: Vec<Real> = serde_json::from_str(include_str!("python.json")).unwrap();
    let good: Vec<&str> = real.iter().map(|r| r.program.as_str()).chain(texts().into_iter().flat_map(|(_, t)| t)).collect();
    let odd = [f64::NAN, f64::INFINITY, -0.0, 0.0, 1e-320, -1e300, 0.7];
    let mut d = Dice(7);
    let (mut fine, mut flown) = (0, 0);
    for n in 0..60_000 {
        let text: String = match n % 3 {
            0 => (0..d.roll(60)).map(|_| char::from_u32(d.roll(if n % 2 == 0 { 128 } else { 0x3000 }) as u32).unwrap_or('?')).collect(),
            1 => (0..d.roll(50)).map(|_| d.pick(&bits).to_string() + d.pick(&["", " "])).collect(),
            _ => {
                // Prawdziwy program z kilkoma skreslonymi, wstawionymi i powtorzonymi kawalkami.
                let mut c: Vec<char> = d.pick(&good).chars().collect();
                for _ in 0..1 + d.roll(4) {
                    let at = d.roll(c.len());
                    let end = (at + d.roll(8)).min(c.len());
                    match d.roll(3) { 0 => { c.drain(at..end); } 1 => { let t = d.pick(&bits); c.splice(at..end, t.chars()); } _ => { let t = c[at..end].to_vec(); c.splice(at..at, t); } }
                }
                c.into_iter().collect()
            }
        };
        let check = |f: Fault| assert!(f.line >= 1 && f.line as usize <= text.split('\n').count(), "{f:?}\n{text}");
        let code = match Code::new(&text, FIELDS) { Ok(c) => c, Err(f) => { check(f); continue } };
        let mut m = code.memory();
        if let Err(f) = code.run(&mut m) { check(f); continue }
        fine += 1;
        let Some((f, 1, _)) = code.find(&m, &["krok", "step"]) else { continue };
        for _ in 0..3 {
            let mut seen: Vec<Value> = FIELDS.iter().map(|_| Value::Float(odd[d.roll(odd.len())])).collect();
            flown += 1;
            match code.call(&mut m, f, &mut seen) {
                Ok(()) => assert!(seen[0].real().is_some()),
                Err(f) => { check(f); break }
            }
        }
    }
    println!("poprawnych {fine}, krokow {flown}");
    assert!(fine > 1_500 && flown > 100, "{fine} {flown}");
}

/// Teksty gotowych programow do wszystkich reaktorow, razem z dawnymi.
fn texts() -> Vec<(&'static str, [&'static str; 2])> {
    READY.iter().flat_map(|r| r.more.iter().chain([&r.text]).map(|t| (r.name, *t))).collect()
}

/// Polska i angielska wersja gotowego programu robia to samo.
#[test]
fn gotowe_programy_w_obu_jezykach() {
    let mut d = Dice(3);
    for (name, text) in texts() {
        let codes = text.map(|t| Code::new(t, FIELDS).unwrap());
        let mut mem = [0, 1].map(|n| { let mut m = codes[n].memory(); codes[n].run(&mut m).unwrap(); m });
        let step = [0, 1].map(|n| codes[n].find(&mem[n], &["krok", "step"]).unwrap().0);
        let mut target = Value::Float(1.0);
        for _ in 0..8000 {
            let seen: Vec<Value> = std::iter::once(target.clone()).chain((1..FIELDS.len()).map(|_| Value::Float(800.0 + d.roll(400) as f64))).collect();
            let got = [0, 1].map(|n| { let mut s = seen.clone(); codes[n].call(&mut mem[n], step[n], &mut s).unwrap(); s[0].real().unwrap() });
            assert_eq!(got[0].to_bits(), got[1].to_bits(), "{}", name);
            target = Value::Float(got[0]);
        }
        assert_eq!(mem[0].said, mem[1].said, "{}", name);
        assert!(text.iter().all(|t| !t.contains('\r')) && !text[1].contains(|c| POLISH.contains(c)));
    }
}

fn with(text: &str) -> Plan {
    Plan { program: Some(Program { on: true, text: text.into(), own: None }), ..Plan::preset(Fuel::Bwr) }
}
fn go(text: &str) -> Run {
    let plan = with(text);
    Run::new(&plan.check(), &plan).unwrap()
}

#[test]
fn stare_zapisy_bez_zmian() {
    for f in Fuel::ALL {
        let text = Plan::preset(f).save();
        assert!(!text.contains("program"), "{f:?}");
        let p = Plan::load(&text).unwrap();
        assert!(p.program.is_none() && p.save() == text);
    }
    let p = with(READY[2].text[0]);
    let q = Plan::load(&p.save()).unwrap();
    assert!(q.program == p.program && q.save() == p.save());
    // Wylaczony program zostaje w projekcie, ale nie siada za sterami.
    let off = Plan { program: p.program.map(|q| Program { on: false, ..q }), ..Plan::preset(Fuel::Bwr) };
    assert!(Run::new(&off.check(), &off).unwrap().plant.pilot.is_none());
}

#[test]
fn program_rusza_po_rozgrzewce_i_od_nowa_zapomina() {
    let mut r = go("n = 0\ndef krok(e):\n    global n\n    n += 1\n    print(n, e.moc / e.pelna_moc, e.czas)");
    let q = |r: &Run| r.plant.pilot.as_ref().unwrap().lines().to_vec();
    assert!(q(&r).is_empty());
    for _ in 0..2 {
        r.plant.run(3.6);
        let l = q(&r);
        let v: Vec<f64> = l[0].split(' ').map(|w| w.parse().unwrap()).collect();
        assert!(l.len() == 3 && v[0] == 1.0 && (v[1] - 1.0).abs() < 0.02 && v[2] == 1.01, "{l:?}");
        r.rewind();
        assert!(q(&r).is_empty());
    }
}

/// Regula SCRAM zatrzymuje reaktor, choc program co sekunde zada pelnej mocy.
#[test]
fn scram_wygrywa() {
    let mut r = go("def krok(e):\n    e.moc_zadana = 1\n    print(e.scram)");
    let p = &mut r.plant;
    p.run(2.0);
    assert!(p.scram.is_none());
    p.rules.push(Rule::new(Sensor::Level, true, 0.5, Act::Scram));
    p.run(120.0);
    assert!(p.scram.is_some() && p.rods > 0.99 && p.power() < 0.1 * p.spec.rated, "{:?} {} {}", p.scram, p.rods, p.power());
    let q = p.pilot.as_ref().unwrap();
    assert!(q.flies() && q.lines().last().unwrap() == "True");
}

/// Blad zatrzymuje program, a elektrownia pracuje dalej na ostatniej dobrej nastawie.
#[test]
fn blad_zatrzymuje_program_a_nie_elektrownie() {
    let mut r = go("n = 0\ndef krok(e):\n    global n\n    n += 1\n    e.moc_zadana = 0.8\n    if n == 3:\n        e.moc_zadana = 0.3\n        n = n / 0");
    let p = &mut r.plant;
    p.run(600.0);
    let q = p.pilot.as_ref().unwrap();
    assert_eq!(q.fault.as_ref().map(|f| (f.slip, f.line)), Some((Slip::Zero, 8)));
    assert!(p.target == 0.8 && p.scram.is_none() && (p.power() / p.spec.rated - 0.8).abs() < 0.05, "{} {}", p.target, p.power());
    assert_eq!(p.events.len(), 1, "{:?}", p.events);
    // Nastawa spoza zakresu jest przycinana.
    let mut r = go("def krok(e):\n    e.moc_zadana = 1e9");
    r.plant.target = 0.5;
    r.plant.run(1.5);
    assert_eq!(r.plant.target, 1.0);
}

/// Dyzur z gotowym programem „Szuka usterki”, az cos wypisze albo minie `hours`.
fn hunt(fuel: Fuel, fault: Place, from: f64, lang: usize, hours: f64, load: Option<Vec<f64>>) -> (f64, Vec<String>, u64, u64) {
    // W projekcie zawsze lezy tekst do BWR: wersje do tego reaktora wybiera gra.
    let plan = Plan { program: Some(Program { on: true, text: READY[2].text[lang].into(), own: None }), ..Plan::preset(fuel) };
    let mut r = Run::new(&plan.check(), &plan).unwrap();
    let mut s = Shift::new(5, r.plant.electric).fit(&r.plant.spec);
    (s.fault, s.from) = (fault, from);
    if let Some(load) = load { s.load = load }
    let p = &mut r.plant;
    while p.time < hours * 3600.0 && p.pilot.as_ref().unwrap().lines().is_empty() {
        p.step();
        s.step(p, 0.01);
    }
    let q = p.pilot.as_ref().unwrap();
    assert!(q.flies() && s.piloted && p.scram.is_none(), "{fuel:?} {fault:?}: {:?} {:?}", q.fault, p.scram);
    (p.time, q.lines().to_vec(), p.power().to_bits(), s.short.to_bits())
}
const FOUR: [Fuel; 4] = [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Pebble];

/// Gotowy program wskazuje kazda usterke w kazdym reaktorze i nazywa ja tak jak przycisk ekipy.
#[test]
fn program_wskazuje_kazda_usterke() {
    let _g = tongue();
    let jobs = Mutex::new(FOUR.into_iter().flat_map(|f| Place::faults(&Plan::preset(f).check().spec.unwrap()).into_iter().map(move |g| (f, g))).enumerate().collect::<Vec<_>>());
    let english = |t| { elektrownia::tr::set_english(true); let e = elektrownia::tr::tr(t); elektrownia::tr::set_english(false); e };
    let names: Vec<_> = jobs.lock().unwrap().iter().map(|(_, (_, g))| [g.name(), english(g.name())]).collect();
    assert_eq!(names.len(), 14);
    std::thread::scope(|t| for _ in 0..4 {
        t.spawn(|| loop {
            let Some((n, (f, g))) = jobs.lock().unwrap().pop() else { break };
            let (time, lines, ..) = hunt(f, g, 900.0, n % 2, 4.0, None);
            println!("{f:?} {g:?}: {:.2} h od poczatku usterki", time / 3600.0 - 0.25);
            assert_eq!(lines, [format!("{} {}", ["Wyślij ekipę:", "Send the crew:"][n % 2], names[n][n % 2])], "{f:?} {g:?}");
        });
    });
}

/// Bez usterki program milczy, choc miasto zmienia zdanie szybciej niz na prawdziwym dyzurze. Dwa razy wychodzi to samo.
#[test]
fn program_nie_oskarza_bez_usterki() {
    let load = vec![1.0, 0.8, 0.6, 0.8, 1.0, 1.0];
    std::thread::scope(|t| {
        for f in FOUR {
            let load = load.clone();
            t.spawn(move || {
                let (time, lines, ..) = hunt(f, Place::Cooling, 1e9, 0, 4.5, Some(load));
                assert!(lines.is_empty(), "{f:?} {} {lines:?}", time / 3600.0)
            });
        }
        t.spawn(|| assert_eq!(hunt(Fuel::Bwr, Place::Gauge, 1e9, 0, 0.5, None), hunt(Fuel::Bwr, Place::Gauge, 1e9, 0, 0.5, None)));
    });
}

/// Wskaznik ma te sama liczbe co pulpit, w obu jezykach. Gdzie go nie ma, jest None, a rachunek z nim konczy sie zrozumialym bledem.
#[test]
fn wskazniki_kazdego_reaktora() {
    let all = |f: Fuel, lang: usize| {
        let names: Vec<_> = FIELDS.iter().map(|q| format!("e.{}", q.names[lang])).collect();
        let text = format!("def krok(e):\n{}", names.iter().map(|n| format!("    print({n})\n")).collect::<String>());
        let plan = Plan { program: Some(Program { on: true, text, own: None }), ..Plan::preset(f) };
        let mut r = Run::new(&plan.check(), &plan).unwrap();
        r.plant.run(1.01);
        let out = r.plant.pilot.as_ref().unwrap().lines().to_vec();
        assert_eq!(out.len(), FIELDS.len());
        (out, r)
    };
    let pwr = ["stabilizator", "grzalki", "prysznic", "skazona_para"];
    for (f, own) in [(Fuel::Bwr, vec![]), (Fuel::Pwr, [&pwr[..], &["bor", "bor_zadany"]].concat()), (Fuel::Heavy, [&pwr[..], &["moderator", "temperatura_moderatora"]].concat()), (Fuel::Pebble, vec!["skazona_para", "hel"])] {
        let ((a, r), (b, _)) = (all(f, 0), all(f, 1));
        assert_eq!(a, b);
        for (n, q) in FIELDS.iter().enumerate().skip(16) {
            let name = q.names[0];
            let there = own.contains(&name) || name == "ekipa" || name.starts_with("pompa_") || name == "obieg" || name == "dawka" || name == "dawka_w_obudowie" && r.plant.spec.contained;
            assert_eq!(a[n] != "None", there, "{f:?} {name} {}", a[n]);
            assert_eq!(elektrownia::pilot::has(&r.plant, n), there);
        }
        let see = |name: &str| a[FIELDS.iter().position(|q| q.names[0] == name).unwrap()].parse::<f64>().unwrap();
        let p = &r.plant;
        let near = |name: &str, x: f64| assert!((see(name) - x).abs() < 0.01 * x.abs().max(0.1), "{f:?} {name} {} {x}", see(name));
        near("obieg", p.recirc);
        if p.spec.gas.is_some() { near("hel", p.bed.fill) } else if p.spec.primary.is_some() { near("stabilizator", p.primary.level) }
        if p.spec.heavy { near("moderator", p.bath.level); near("temperatura_moderatora", p.bath.t) }
        if own.contains(&"bor") { near("bor", p.boron); near("bor_zadany", p.boron_set) }
    }
    let mut r = go("def krok(e):\n    if e.hel is None:\n        print('brak')\n    if e.hel < 1:\n        pass");
    r.plant.run(1.01);
    let q = r.plant.pilot.as_ref().unwrap();
    assert_eq!((q.fault.as_ref().map(|f| (f.slip, f.line)), q.lines()), (Some((Slip::Missing, 4)), &["brak".to_string()][..]));
}

/// Program na dyzurze sam wysyla ekipe i dowiaduje sie, ze usterka naprawiona. Zajetej nie przekieruje, a po naprawie juz nie wysyla.
#[test]
fn program_wysyla_ekipe() {
    let texts = [
        "def krok(e):\n    if e.czas > 600 and e.ekipa == '' and not e.naprawione:\n        e.ekipa = 'Pompa chłodząca'\n    elif e.ekipa != '':\n        print(e.ekipa)\n        e.ekipa = 'Zawór obejścia turbiny'\n    if e.naprawione:\n        print('ok')",
        "def step(e):\n    if e.time > 600 and e.crew == '' and not e.repaired:\n        e.crew = 'Cooling pump'\n    elif e.crew != '':\n        print(e.crew)\n    if e.repaired:\n        print('ok')",
    ];
    for (text, name) in texts.into_iter().zip(["Pompa chłodząca", "Cooling pump"]) {
        let duty = |fault, from, hours: f64| {
            let mut r = go(text);
            let mut s = Shift::new(5, r.plant.electric);
            (s.fault, s.from) = (fault, from);
            let p = &mut r.plant;
            while p.time < hours * 3600.0 {
                p.step();
                s.step(p, 0.01);
            }
            let q = p.pilot.as_ref().unwrap();
            assert!(q.flies(), "{:?}", q.fault);
            (s.fixed, s.wrong, q.lines().to_vec(), p.events.iter().filter(|e| e.1 == "Program wysyła ekipę").count())
        };
        let (fixed, wrong, lines, sent) = duty(Place::Cooling, 300.0, 0.6);
        assert!(fixed.is_some_and(|t| t < 1810.0) && wrong == 0 && sent == 1 && lines.last().unwrap() == "ok", "{fixed:?} {wrong} {sent}");
        // Kto wysyla w kolko w zle miejsce, placi za kazda wyprawe.
        let (fixed, wrong, lines, sent) = duty(Place::Bypass, 1e9, 0.9);
        assert!(fixed.is_none() && wrong == 2 && sent >= 2 && lines.last().unwrap() == name, "{wrong} {sent} {:?}", lines.last());
    }
    // Poza dyzurem nikt nie slucha, a program leci dalej.
    let mut r = go("def krok(e):\n    print(e.ekipa == '', e.naprawione)\n    e.ekipa = 'Pompa zasilająca'");
    r.plant.run(3.01);
    assert_eq!(r.plant.pilot.as_ref().unwrap().lines().last().unwrap(), "True None");
}

/// Program rusza pompami i borem tak jak gracz, ale regula automatyki jest wazniejsza.
#[test]
fn program_rusza_pompami_i_borem() {
    use elektrownia::auto::{Act, Rule, Sensor};
    use elektrownia::plant::{Circle, Trip};
    // Samo czytanie niczego nie przejmuje.
    let mut r = go("def krok(e):\n    print(e.pompa_obiegowa, e.pompa_zasilajaca, e.pompa_chlodzaca)\n    e.pompa_zasilajaca = True");
    r.plant.run(2.01);
    let q = r.plant.pilot.as_ref().unwrap();
    assert!(q.lines().last().unwrap() == "True True True" && !q.spins(Circle::Feed));
    let mut r = go("def krok(e):\n    e.pompa_obiegowa = e.czas > 20");
    r.plant.run(10.0);
    assert!(r.plant.spins(Circle::Recirc) == Some(false) && r.plant.recirc < 0.1 && r.plant.pilot.as_ref().unwrap().spins(Circle::Recirc));
    r.plant.run(25.0);
    // Pompa puszczona przy pelnej nastawie wymiata pare z rdzenia i moc skacze: program przed tym nie chroni.
    assert!(r.plant.spins(Circle::Recirc) == Some(true) && r.plant.recirc > 0.9 && matches!(r.plant.scram, Some((Trip::Flux, _))));
    // Regula kaze pompie stac, wiec program jej nie wlaczy.
    let mut r = go("def krok(e):\n    e.pompa_obiegowa = True");
    r.plant.rules.push(Rule::new(Sensor::Flux, true, 0.05, Act::Stop(Circle::Recirc)));
    r.plant.run(20.0);
    assert!(r.plant.spins(Circle::Recirc) == Some(false) && r.plant.pilot.as_ref().unwrap().flies());
    // Bor: automat sie wylacza dopiero wtedy, gdy program cos zmienil.
    for (text, own) in [("def krok(e):\n    print(e.bor_zadany)", false), ("def krok(e):\n    e.bor_zadany = e.bor_zadany", false), ("def krok(e):\n    e.bor_zadany = 9999", true)] {
        let plan = Plan { program: Some(Program { on: true, text: text.into(), own: None }), ..Plan::preset(Fuel::Pwr) };
        let mut r = Run::new(&plan.check(), &plan).unwrap();
        r.plant.run(3.0);
        assert!(r.plant.boron_auto != own && r.plant.pilot.as_ref().unwrap().holds(elektrownia::pilot::ACID) == own && (r.plant.boron_set == 2500.0) == own, "{text}");
    }
}

/// Ukryta usterka nie wycieka: dwie elektrownie rozne tylko tym, czego pulpit nie pokazuje, wygladaja dla programu tak samo.
#[test]
fn program_nie_widzi_usterki() {
    for f in FOUR {
        let text = format!("def krok(e):\n{}", FIELDS.iter().map(|q| format!("    print(e.{})\n", q.names[0])).collect::<String>());
        let plan = Plan { program: Some(Program { on: true, text, own: None }), ..Plan::preset(f) };
        let mut r = Run::new(&plan.check(), &plan).unwrap();
        r.plant.run(0.5);
        let see = |change: fn(&mut elektrownia::plant::Plant)| {
            let mut p = r.plant.clone();
            change(&mut p);
            elektrownia::pilot::fly(&mut p);
            p.pilot.unwrap().lines().to_vec()
        };
        let sound = see(|_| ());
        assert!(sound == see(|p| (p.flaw.tube, p.flaw.spray, p.flaw.acid, p.flaw.blower) = (0.4, 0.5, 0.2, 0.5)) && sound == see(|p| (p.worn, p.seep) = (0.7, 0.3)), "{f:?}");
        // Klamiacy czujnik klamie takze programowi.
        assert!(sound != see(|p| p.drift = 1.0), "{f:?}");
    }
}

/// Dawny tekst gotowego programu to dalej gotowy program, a za sterami siada wersja do tego reaktora.
#[test]
fn dawny_program_dostaje_nowa_wersje() {
    let _g = tongue();
    let old = READY[2].more.last().unwrap();
    for (n, f) in FOUR.into_iter().enumerate() {
        let new = if n == 0 { READY[2].text } else { READY[2].more[n - 1] };
        for lang in [0, 1] {
            elektrownia::tr::set_english(lang == 1);
            let mut a = app("dawny", 1.0);
            a.open(Plan::load(&Plan { program: Some(Program { on: true, text: old[1 - lang].into(), own: Some("x = 1".into()) }), ..Plan::preset(f) }.save()).unwrap());
            a.start();
            a.coding();
            a.frame(&Input { mouse: AWAY, ..Default::default() }, 1920.0, 1080.0, 1.0 / 60.0);
            let q = a.sheet().unwrap();
            assert!(q.text == new[lang] && q.note.is_empty() && !a.run.as_ref().unwrap().paused, "{f:?} {q:?}");
            assert_eq!(a.plan.program.as_ref().unwrap().mine(), Some("x = 1"));
        }
    }
    elektrownia::tr::set_english(false);
}

const AWAY: [f32; 2] = [-1.0e6; 2];
fn app(name: &str, dpi: f32) -> App {
    let mut a = App::new();
    a.dpi = dpi;
    a.folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("elektrownia-program-{name}"));
    let _ = std::fs::remove_dir_all(&a.folder);
    a
}
fn click(a: &mut App, at: [f32; 2], [w, h]: [f32; 2], touch: bool) {
    a.frame(&Input { mouse: at, pressed: true, left: true, touch, ..Default::default() }, w, h, 1.0 / 60.0);
    a.frame(&Input { mouse: at, released: true, tap: touch, touch, ..Default::default() }, w, h, 1.0 / 60.0);
    a.frame(&Input { mouse: AWAY, ..Default::default() }, w, h, 1.0 / 60.0);
}
/// Srodek najwyzszego przycisku tej szerokosci; `x` to jego lewy brzeg, jezeli jest wazny.
fn button(a: &mut App, wide: f32, x: Option<f32>) -> Option<[f32; 2]> {
    let s = a.scale;
    let hit = |p: f32, q: f32| (p - q * s).abs() < 1.5;
    let all: Vec<[f32; 4]> = a.paint().shapes.iter().filter(|q| q.geo[0] == 0.0).map(|q| q.ab).collect();
    let r = all.iter().filter(|r| hit(r[2] - r[0], wide) && (hit(r[3] - r[1], 44.0) || hit(r[3] - r[1], 42.0)) && x.is_none_or(|x| hit(r[0], x))).min_by(|a, b| a[1].total_cmp(&b[1]))?;
    Some([(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0])
}
const SIZES: [(f32, f32, f32); 9] = [(1080.0, 2340.0, 3.0), (2340.0, 1080.0, 3.0), (1290.0, 2796.0, 3.0), (720.0, 1600.0, 2.0), (1600.0, 720.0, 2.0), (1334.0, 750.0, 2.0), (750.0, 1334.0, 2.0), (1920.0, 1080.0, 1.0), (2560.0, 1440.0, 1.0)];

/// Na kazdym ekranie cala strona daje sie przewinac, litery nie wychodza poza nia i nie nachodza na siebie.
#[test]
fn strona_miesci_sie_wszedzie() {
    let _g = tongue();
    let wide = "x = 5\ndef krok(e):\n    global x\n    x -= 1\n    print('moc', e.moc, 'reaktor', e.moc_reaktora, 'para', e.para, 'woda', e.woda, 'czas', e.czas)\n    e.moc_zadana = 0.123456789 + 0.123456789 * 0.123456789 + e.zapotrzebowanie / e.pelna_moc / x * x\n";
    for english in [false, true] {
        elektrownia::tr::set_english(english);
        for (w, h, dpi) in SIZES {
            let ready = READY[2].text[english as usize];
            // Dlugi kod raz jest pod polem tekstowym strony, a raz w edytorze gry; ostatni raz strona pyta o zastapienie wlasnego.
            for (text, run, field) in [(ready, true, false), (ready, false, true), (wide, true, true), (wide, true, false), (ready, false, false)] {
                let what = format!("{w}x{h} angielski {english} praca {run} pole {field} {:.12}", text);
                let mut a = app("strona", dpi);
                a.open(with(text));
                a.field = field;
                if run {
                    a.start();
                    a.run.as_mut().unwrap().plant.run(8.0);
                }
                a.coding();
                assert!(a.rules && a.program);
                // Raz z tabela Doby na probe, a raz w trakcie liczenia.
                if text == wide { a.contest(); if !field { hurry(&mut a) } }
                if text == ready && !run && !field {
                    a.set_program(Some(Program { on: true, text: text.into(), own: Some("x = ".into()) }));
                    for _ in 0..2 { a.frame(&Input { mouse: AWAY, touch: true, ..Default::default() }, w, h, 1.0 / 60.0); }
                    let said = a.sheet().unwrap();
                    assert!(a.hear(&serde_json::json!({ "text": format!("{} ", said.text), "marks": [0, 0] }).to_string()));
                    a.frame(&Input { mouse: AWAY, ..Default::default() }, w, h, 1.0 / 60.0);
                    assert!(a.sheet().unwrap().ask && a.sheet().unwrap().text == said.text, "{what}");
                }
                let phone = dpi > 1.0;
                let mut last = vec![];
                let mut pages = 0;
                loop {
                    a.frame(&Input { mouse: [w / 2.0, h / 2.0], wheel: if pages == 0 { 0.0 } else { -4.0 }, ..Default::default() }, w, h, 1.0 / 600.0);
                    if let Some((t, _)) = &a.message { panic!("{what}: {t}") }
                    // Pod strona jest rysunek elektrowni, zasloniety tlem strony.
                    let all = &a.paint().shapes;
                    let back = all.iter().rposition(|q| q.geo[..2] == [0.0; 2] && q.ab[2] - q.ab[0] > 0.6 * w && q.ab[3] - q.ab[1] > 0.6 * h).unwrap();
                    // Paski u gory i u dolu zaslaniaja przewijana tresc.
                    let bars: Vec<[f32; 4]> = all[back..].iter().filter(|q| q.geo[0] == 0.0 && q.ab[2] - q.ab[0] >= w && q.ab[3] - q.ab[1] < 0.4 * h).map(|q| q.ab).collect();
                    let top = bars.iter().filter(|r| r[1] <= 0.0).map(|r| r[3]).fold(0.0, f32::max);
                    let low = bars.iter().filter(|r| r[3] >= h).map(|r| r[1]).fold(h, f32::min);
                    assert!(top > 0.0 && (!phone || low < h), "{what}: {bars:?}");
                    let glyphs: Vec<[f32; 4]> = all[back..].iter().filter(|q| q.geo[0] == 2.0 && q.ab[1] >= top && q.ab[3] <= low).map(|q| q.ab).collect();
                    for (n, q) in glyphs.iter().enumerate() {
                        assert!(!phone || q[0] >= 0.0 && q[2] <= w, "{what}: litera poza ekranem {q:?}");
                        for r in &glyphs[n + 1..] {
                            let side = |n: usize| (q[n + 2].min(r[n + 2]) - q[n].max(r[n])).max(0.0);
                            let area = |r: &[f32; 4]| (r[2] - r[0]) * (r[3] - r[1]);
                            assert!(side(0) * side(1) < 0.6 * area(q).min(area(r)).max(6.0), "{what}: {q:?} na {r:?}");
                        }
                    }
                    pages += 1;
                    if glyphs == last || pages > 60 { break }
                    last = glyphs;
                }
                assert!((2..60).contains(&pages), "{what}: {pages}");
            }
        }
    }
    elektrownia::tr::set_english(false);
}

#[test]
fn przyciski_i_suwak() {
    let _g = tongue();
    for (w, h, dpi) in SIZES {
        let touch = dpi > 1.0;
        let z = [w, h];
        let mut a = app("przyciski", dpi);
        a.open(Plan::preset(Fuel::Bwr));
        a.start();
        a.frame(&Input { mouse: AWAY, ..Default::default() }, w, h, 1.0 / 60.0);
        if touch {
            // Panel Sterowanie, a w nim druga polowa przycisku stron.
            let at = [60.0 * a.scale, h - 30.0 * a.scale];
            click(&mut a, at, z, touch);
            // Dlugosc panelu jest znana dopiero po pierwszej klatce.
            a.frame(&Input { mouse: AWAY, ..Default::default() }, w, h, 1.0 / 60.0);
            for _ in 0..40 {
                if button(&mut a, 132.0, Some(154.0)).is_some_and(|b| b[1] < h - 90.0 * a.scale) { break }
                a.frame(&Input { mouse: [100.0 * a.scale, h / 2.0], wheel: -2.0, ..Default::default() }, w, h, 1.0 / 60.0);
            }
        } else {
            a.automation(true);
            a.frame(&Input { mouse: AWAY, ..Default::default() }, w, h, 1.0 / 60.0);
        }
        let b = button(&mut a, 132.0, touch.then_some(154.0)).unwrap_or_else(|| panic!("{w}x{h}: brak przycisku Program"));
        click(&mut a, b, z, touch);
        assert!(a.rules && a.program, "{w}x{h}: strona sie nie otworzyla");
        // Wlacznik jest na gorze strony, pod naglowkiem: szukamy go w dol.
        let x = 0.25 * w;
        let mut y = 100.0 * a.scale;
        while a.plan.program.is_none() && y < h - 80.0 * a.scale {
            click(&mut a, [x, y], z, touch);
            y += 20.0 * a.scale;
        }
        assert!(a.plan.program.as_ref().is_some_and(|p| p.on), "{w}x{h}: {:?}", a.plan.program);
        assert!(a.run.as_ref().unwrap().plant.pilot.is_some());
        while elektrownia::pilot::known(&a.plan.program.as_ref().unwrap().text) == Some(0) && y < h - 80.0 * a.scale {
            click(&mut a, [x, y], z, touch);
            y += 20.0 * a.scale;
        }
        assert_eq!(elektrownia::pilot::known(&a.plan.program.as_ref().unwrap().text), Some(1), "{w}x{h}");
        let b = button(&mut a, 110.0, None).unwrap();
        click(&mut a, b, z, touch);
        assert!(!a.rules && !a.program, "{w}x{h}: Zamknij");
    }
    // Reka na suwaku wylacza program i zostawia go w projekcie.
    let (z, mut a) = ([1920.0, 1080.0], app("suwak", 1.0));
    a.open(with(READY[1].text[0]));
    a.start();
    a.frame(&Input { mouse: AWAY, ..Default::default() }, z[0], z[1], 1.0 / 60.0);
    click(&mut a, [100.0, 596.0], z, false);
    let p = a.plan.program.clone().unwrap();
    assert!(!p.on && p.text == READY[1].text[0] && a.run.as_ref().unwrap().plant.pilot.is_none() && a.message.is_some());
    let t = a.run.as_ref().unwrap().plant.target;
    assert!((0.2..0.8).contains(&t), "{t}");
}

/// Przeskakuje w Dobie na probe do ostatnich sekund kazdej doby.
fn hurry(a: &mut App) {
    use elektrownia::contest::FROM;
    while let Some(c) = a.contest.as_mut().filter(|c| !c.over()) {
        for r in &mut c.races { r.plant.time = r.plant.time.max(if r.day.is_none() { FROM } else { DAY } - 0.05) }
        a.race();
    }
}

/// Doba na probe: czas w elektrowni stoi, liczenie da sie przerwac, wyniki innych prowadzacych czekaja w pliku, a zmiana projektu je uniewaznia.
#[test]
fn doba_na_probe_na_stronie() {
    use elektrownia::contest::{Who, WHO};
    let _g = tongue();
    let mut a = app("proba", 1.0);
    let idle = |a: &mut App| { a.frame(&Input { mouse: AWAY, ..Default::default() }, 1920.0, 1080.0, 1.0 / 60.0); };
    let time = |a: &App| a.run.as_ref().unwrap().plant.time;
    a.duty(3);
    a.set_program(Some(Program { on: true, text: READY[1].text[0].into(), own: None }));
    a.coding();
    idle(&mut a);
    a.contest();
    let now = time(&a);
    for _ in 0..5 { idle(&mut a) }
    let c = a.contest.as_ref().unwrap();
    // W gotowej elektrowni liczy sie tylko program gracza.
    assert!(time(&a) == now && c.races.len() == 1 && c.part() > 0.0 && c.score(Who::Model, 3) == Some(100) && c.score(Who::Mine, 3).is_none());
    // Na innej stronie elektrownia rusza, a doby licza sie dalej.
    a.automation(false);
    let was = a.contest.as_ref().unwrap().part();
    for _ in 0..3 { idle(&mut a) }
    assert!(time(&a) > now && a.contest.as_ref().unwrap().part() > was);
    a.message = None;
    hurry(&mut a);
    assert!(a.message.as_ref().is_some_and(|m| m.0.contains("policzona")) && a.contest.as_ref().unwrap().races.len() == 4);
    assert!(!a.run.as_ref().unwrap().shift.as_ref().unwrap().done && !a.folder.join("dyzur-wynik-programu.txt").exists());
    // Przycisk Zatrzymaj stoi na stronie.
    a.coding();
    idle(&mut a);
    a.contest();
    idle(&mut a);
    let b = button(&mut a, 130.0, None).unwrap();
    click(&mut a, b, [1920.0, 1080.0], false);
    assert!(a.contest.is_none());

    // We wlasnej elektrowni licza sie wszyscy, ale tylko raz.
    a.open(Plan { program: Some(Program { on: true, text: "def krok(e):\n    pass".into(), own: None }), ..Plan::preset(Fuel::Pwr) });
    let i = a.plan.items.iter_mut().find(|i| i.kind == elektrownia::plan::Kind::Tower).unwrap();
    i.size[0] += 10.0;
    a.check = a.plan.check();
    a.coding();
    idle(&mut a);
    a.contest();
    assert_eq!(a.contest.as_ref().unwrap().races.len(), 3);
    hurry(&mut a);
    let first = WHO.map(|w| a.contest.as_ref().unwrap().column(w).unwrap());
    assert!(first[0].len() == 5 && a.folder.join("proba.txt").exists());
    a.contest();
    let c = a.contest.as_ref().unwrap();
    assert!(c.races.len() == 1 && c.column(Who::Nobody).unwrap() == first[0] && c.column(Who::Model).unwrap() == first[2]);
    // Nowa regula automatyki to inna elektrownia.
    a.plan.rules = Some((Fuel::Pwr, vec![]));
    a.contest();
    assert_eq!(a.contest.as_ref().unwrap().races.len(), 3);
    // Tam, gdzie nie ma dyzuru, nie ma tez proby.
    a.open(Plan::preset(Fuel::Rbmk));
    a.contest();
    assert!(a.contest.is_none());
    let _ = std::fs::remove_dir_all(&a.folder);
}

/// Program, ktory tylko patrzy i pisze, zostawia wynik graczowi. O tym, ktory steruje, gra mowi od razu.
#[test]
fn patrzacy_program_nie_zabiera_wyniku() {
    let _g = tongue();
    let finish = |a: &mut App| {
        a.run.as_mut().unwrap().plant.run(2.0);
        a.frame(&Input { mouse: AWAY, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0);
        a.run.as_mut().unwrap().plant.time = DAY - 0.05;
        for _ in 0..3 { a.frame(&Input { mouse: AWAY, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0); }
        let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
        assert!(d.done);
        (d.piloted, d.score().to_string())
    };
    let read = |a: &App, f: &str| std::fs::read_to_string(a.folder.join(f)).ok();
    let mut a = app("patrzy", 1.0);
    for (text, moves) in [
        ("def krok(e):\n    print(e.proznia)\n    x = e.moc_zadana\n    e.moc_zadana = x", false), ("def krok(e):\n    if e.moc > 0:\n        print('ok')", false),
        ("def krok(e):\n    e.moc_zadana = 0.9", true), ("def krok(e):\n    if e.ekipa == '':\n        e.ekipa = 'Pompa zasilająca'", true),
    ] {
        let _ = std::fs::remove_dir_all(&a.folder);
        a.duty(3);
        a.set_program(Some(Program { on: true, text: text.into(), own: None }));
        // Nastepny dyzur zaczyna sie juz z programem.
        a.duty(3);
        assert_eq!(a.message.as_ref().unwrap().0.starts_with("Steruje program"), text.contains("e.moc_zadana =") || moves, "{text}");
        let (piloted, score) = finish(&mut a);
        assert_eq!(piloted, moves, "{text}");
        let (mine, own) = (read(&a, "dyzur.txt"), read(&a, "dyzur-wynik-programu.txt"));
        assert_eq!(if moves { (own, mine) } else { (mine, own) }, (Some(score), None), "{text}");
    }
    let _ = std::fs::remove_dir_all(&a.folder);
}

/// Wynik programu nie miesza sie z wynikami gracza, a program zostaje na nastepny dyzur.
#[test]
fn dyzur_programu_ma_osobny_zapis() {
    let _g = tongue();
    let mut a = app("dyzur", 1.0);
    std::fs::create_dir_all(&a.folder).unwrap();
    std::fs::write(a.folder.join("dyzur.txt"), "3").unwrap();
    a.duty(3);
    a.set_program(Some(Program { on: true, text: READY[0].text[0].into(), own: None }));
    a.run.as_mut().unwrap().plant.run(2.0);
    for _ in 0..3 { a.frame(&Input { mouse: AWAY, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0); }
    a.run.as_mut().unwrap().plant.time = DAY - 0.05;
    for _ in 0..3 { a.frame(&Input { mouse: AWAY, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0); }
    let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
    let read = |f: &str| std::fs::read_to_string(a.folder.join(f)).unwrap();
    assert!(d.done && d.piloted && read("dyzur.txt") == "3" && read("dyzur-wynik-programu.txt") == d.score().to_string());
    a.duty(4);
    assert!(a.run.as_ref().unwrap().plant.pilot.is_some());
    // Nowa elektrownia zaczyna bez programu.
    a.open(Plan::preset(Fuel::Bwr));
    a.start();
    a.duty(5);
    assert!(a.run.as_ref().unwrap().plant.pilot.is_none() && a.plan.program.is_none());
    let _ = std::fs::remove_dir_all(&a.folder);
}

fn key(k: Key) -> Stroke {
    Stroke { key: Some(k), ..Default::default() }
}
fn ctrl(k: Key) -> Stroke {
    Stroke { key: Some(k), ctrl: true, ..Default::default() }
}
fn shift(k: Key) -> Stroke {
    Stroke { key: Some(k), shift: true, ..Default::default() }
}
fn typed(t: &str) -> Vec<Stroke> {
    t.chars().map(|c| if c == '\n' { key(Key::Enter) } else { Stroke { key: (c == ' ').then_some(Key::Space), text: c.into(), ..Default::default() } }).collect()
}
/// Te same klawisze ida do edytora i do gry, a gra ma ich nie sluchac, gdy edytor pisze.
fn press(a: &mut App, [w, h]: [f32; 2], strokes: Vec<Stroke>) {
    a.frame(&Input { mouse: AWAY, keys: strokes.clone(), strokes, ..Default::default() }, w, h, 1.0 / 60.0);
    // Strona przewija sie do kursora w nastepnej klatce.
    a.frame(&Input { mouse: AWAY, ..Default::default() }, w, h, 1.0 / 60.0);
}
/// Punkt w kodzie: linia od zera i odleglosc od lewego brzegu kodu.
fn code_at(a: &App, line: usize, x: f32) -> [f32; 2] {
    let q = a.sheet().expect("kod na ekranie");
    [(q.paper[0]) * a.dpi + x * a.scale, (q.top + (line as f32 + 0.5) * q.row) * a.dpi]
}
/// Strona programu z tym tekstem i kursorem na koncu.
fn editor(name: &str, text: &str, [w, h]: [f32; 2], dpi: f32, run: bool) -> App {
    let mut a = app(name, dpi);
    a.open(with(text));
    if run { a.start() }
    a.coding();
    a.frame(&Input { mouse: AWAY, ..Default::default() }, w, h, 1.0 / 60.0);
    let at = code_at(&a, 0, 60.0);
    click(&mut a, at, [w, h], dpi > 1.0);
    assert!(a.writing());
    press(&mut a, [w, h], vec![ctrl(Key::End)]);
    a
}

#[test]
fn pisanie_wciecia_i_cofanie() {
    let mut d = Desk::new("");
    for t in ["def krok(e):", "\n", "if e.moc > 5:  # czy dużo?", "\n", "print(\"zażółć gęślą jaźń\")", "\n", "x = 1"] {
        if t == "\n" { d.enter() } else { for c in t.chars() { d.write(&c.to_string()) } }
    }
    let all = "def krok(e):\n    if e.moc > 5:  # czy dużo?\n        print(\"zażółć gęślą jaźń\")\n        x = 1";
    assert_eq!(d.text(), all);
    assert!(d.fault().is_none(), "{:?}", d.fault());
    // Dwukropek w komentarzu i w tekscie nie robi wciecia.
    for (row, want) in [("x = 1  # tak:", ""), ("    print(\"a:\")", "    "), ("while x < 5:", "    "), ("    # :", "    ")] {
        let mut d = Desk::new(row);
        d.end(false);
        d.enter();
        assert_eq!(d.text(), format!("{row}\n{want}"));
    }
    // Backspace w wcieciu cofa o caly poziom, a Shift+Tab robi to z kazdego miejsca linii.
    d.home(false);
    d.backspace();
    assert!(d.text().ends_with("\n    x = 1"));
    d.tab(false);
    d.end(false);
    d.tab(true);
    assert!(d.text().ends_with("\n    x = 1") && d.at() == d.text().len());
    // Cofanie idzie po slowach i wraca do pustego tekstu, a ponawianie z powrotem.
    let last = d.text().to_string();
    let mut n = 0;
    while !d.text().is_empty() { d.undo(); n += 1; assert!(n < 60) }
    assert!(n > 15, "{n}");
    for _ in 0..n { d.redo() }
    assert_eq!(d.text(), last);
    // Wciecie wielu linii; pusta zostaje pusta.
    let mut d = Desk::new("a = 1\n\nb = 2\nc = 3");
    d.go(2, false);
    d.go("a = 1\n\nb = 2\n".len(), true);
    d.tab(false);
    assert_eq!(d.text(), "    a = 1\n\n    b = 2\nc = 3");
    d.tab(true);
    assert_eq!(d.text(), "a = 1\n\nb = 2\nc = 3");
    // Wklejanie: koniec linii z Windows, tabulatory i znaki sterujace; za dlugi tekst nie wchodzi.
    d.all();
    d.paste("if 1:\r\n\tx = 'ż'\u{7}\r\n");
    assert_eq!(d.text(), "if 1:\n    x = 'ż'\n");
    d.paste(&"x".repeat(5 * TEXT));
    assert!(d.full && d.text() == "if 1:\n    x = 'ż'\n");
    // Przyciski nad klawiatura: Enter przeskakuje wstawiony dwukropek.
    let mut d = Desk::new("");
    d.insert("if |:");
    d.write("e.scram");
    d.enter();
    assert_eq!(d.text(), "if e.scram:\n    ");
}

/// Losowe ruchy w edytorze: kursor nie staje w srodku litery, a cofanie wraca do poczatku.
#[test]
fn losowe_pisanie() {
    let mut d = Dice(11);
    for n in 0..300 {
        let first = READY[n % 3].text[0];
        let mut q = Desk::new(first);
        for _ in 0..60 {
            let pick = d.roll(3) == 0;
            match d.roll(18) {
                0 => q.write(d.pick(&["a", "ą", "🙂", " ", "1", ":", "漢"])),
                1 => q.paste(d.pick(&["żółw\n  x", "\n\n", "1.5"])),
                2 => q.enter(),
                3 => q.tab(pick),
                4 => q.backspace(),
                5 => q.delete(),
                6 => q.left(pick),
                7 => q.right(pick),
                8 => q.home(pick),
                9 => q.end(pick),
                10 => q.undo(),
                11 => q.redo(),
                12 => q.turn(d.roll(100) as f64 / 99.0),
                13 => q.insert("if |:"),
                14 => { let [a, b] = q.marks(); let t = q.text().to_string(); q.sync(&t, [a, b], None) }
                15 => { let t: String = q.text().chars().filter(|c| *c != 'e' || d.roll(9) > 0).collect(); let len = t.encode_utf16().count(); q.sync(&t, [d.roll(len), d.roll(len)], Some(d.roll(len))) }
                16 => q.cut(),
                _ => { let at = d.roll(q.text().len()); if q.text().is_char_boundary(at) { q.go(at, pick) } }
            }
            assert!(q.text().is_char_boundary(q.at()) && q.text().is_char_boundary(q.from()));
        }
        let last = q.text().to_string();
        for _ in 0..100 { q.undo() }
        assert_eq!(q.text(), first);
        for _ in 0..100 { q.redo() }
        assert!(q.text() == last || q.text().len() > 0);
    }
}

/// Pisanie nie rusza gry ani programu, ktory steruje; dopiero przycisk uruchamia nowa wersje.
#[test]
fn edytor_ma_fokus() {
    let _g = tongue();
    let z = [1920.0, 1080.0];
    let text = "n = 0\ndef krok(e):\n    global n\n    n += 1\n    print(n)";
    let mut a = editor("fokus", text, z, 1.0, true);
    a.run.as_mut().unwrap().plant.run(5.5);
    let (speed, items) = (a.run.as_ref().unwrap().speed, a.plan.items.len());
    let said = |a: &App| a.run.as_ref().unwrap().plant.pilot.as_ref().unwrap().said();
    let was = said(&a);
    assert!(was >= 5);
    // Litery s, v, l, h, cyfry, spacja: kazda jest skrotem gry.
    press(&mut a, z, typed("\nif n > 4 svlhfr"));
    let r = a.run.as_ref().unwrap();
    // Czas stoi od pisania, a nie od spacji.
    assert!(r.paused && a.sheet().unwrap().note.contains("Czas stoi") && r.speed == speed && r.plant.scram.is_none() && !a.real && !elektrownia::tr::english());
    assert!(a.desk.text().ends_with("    print(n)\n    if n > 4 svlhfr"), "{}", a.desk.text());
    // Polskie litery z AltGr przychodza bez Ctrl.
    press(&mut a, z, "ąćęłńóśźż".chars().map(|c| Stroke { key: Some(Key::A), text: c.into(), ..Default::default() }).collect());
    assert!(a.desk.text().ends_with("svlhfrąćęłńóśźż"));
    // Blad jest widoczny, a stara wersja dalej liczy na tych samych zmiennych.
    let q = a.sheet().unwrap();
    assert!(q.line == 6 && q.note.contains("6"), "{q:?}");
    let p = a.plan.program.clone().unwrap();
    assert!(p.on && p.text == text && p.own.as_deref() == Some(a.desk.text()));
    assert!(a.check.program.as_ref().unwrap().text == text);
    a.run.as_mut().unwrap().plant.run(2.0);
    assert!(said(&a) >= was + 2 && a.run.as_ref().unwrap().plant.pilot.as_ref().unwrap().flies());
    // Z bledem nie da sie uruchomic.
    a.fly();
    assert!(a.message.is_some() && a.plan.program.as_ref().unwrap().text == text && said(&a) >= was + 2);
    // Zamkniecie strony nie gubi tekstu, zapis projektu tez nie.
    let draft = a.desk.text().to_string();
    press(&mut a, z, vec![key(Key::Escape)]);
    assert!(!a.writing() && a.rules, "pierwszy Escape oddaje klawiature");
    press(&mut a, z, vec![key(Key::Escape)]);
    assert!(!a.rules && !a.run.as_ref().unwrap().paused);
    a.coding();
    press(&mut a, z, vec![]);
    assert_eq!(a.desk.text(), draft);
    let plan = Plan::load(&a.plan.save()).unwrap();
    assert_eq!(plan.program.as_ref().unwrap().own.as_deref(), Some(&*draft));
    // Bez fokusu spacja znow zatrzymuje gre.
    press(&mut a, z, vec![key(Key::Space)]);
    assert!(a.run.as_ref().unwrap().paused && a.desk.text() == draft);
    // Poprawiony tekst rusza z czystymi zmiennymi.
    let at = code_at(&a, 0, 60.0);
    click(&mut a, at, z, false);
    press(&mut a, z, vec![ctrl(Key::End), shift(Key::Home), key(Key::Backspace)]);
    press(&mut a, z, typed("e.moc_zadana = 0.9"));
    assert!(a.sheet().unwrap().line == 0);
    a.fly();
    assert_eq!(said(&a), 0);
    let p = a.plan.program.as_ref().unwrap();
    assert!(p.on && p.text == a.desk.text() && p.own.is_none() && p.text.ends_with("\n    e.moc_zadana = 0.9"));
    // Schowek: zaznaczenie wychodzi na zewnatrz, a wklejony tekst przychodzi z klawiszem.
    press(&mut a, z, vec![ctrl(Key::A), ctrl(Key::C)]);
    assert_eq!(a.copied.take().as_deref(), Some(a.desk.text()));
    press(&mut a, z, vec![ctrl(Key::X), Stroke { key: Some(Key::V), text: "x = 1\r\n".into(), ctrl: true, shift: false }]);
    assert!(a.desk.text() == "x = 1\n" && a.copied.is_some());
    press(&mut a, z, vec![ctrl(Key::Z), ctrl(Key::Z)]);
    assert!(a.desk.text().ends_with("0.9"));
    assert_eq!(a.plan.items.len(), items);
}

/// Czas stoi od pierwszej zmiany tekstu do uruchomienia, cofniecia zmian albo zamkniecia strony. Pauza gracza zostaje.
#[test]
fn czas_stoi_gdy_gracz_pisze() {
    let _g = tongue();
    let z = [1920.0, 1080.0];
    let mut a = editor("czas", "def krok(e):\n    print(e.czas)", z, 1.0, true);
    a.run.as_mut().unwrap().speed = 60.0;
    // Czy czas idzie: kilka klatek bez niczego.
    let goes = |a: &mut App| {
        let was = a.run.as_ref().unwrap().plant.time;
        for _ in 0..3 { a.frame(&Input { mouse: AWAY, ..Default::default() }, z[0], z[1], 1.0 / 60.0); }
        let r = a.run.as_ref().unwrap();
        assert!(r.speed == 60.0 && r.paused == (r.plant.time == was));
        !r.paused
    };
    let note = |a: &App| a.sheet().unwrap().note.contains("Czas stoi");
    // Patrzenie, stukanie w kod i chodzenie kursorem niczego nie zatrzymuja.
    let at = code_at(&a, 0, 90.0);
    click(&mut a, at, z, false);
    press(&mut a, z, vec![key(Key::Down), key(Key::End), ctrl(Key::A), ctrl(Key::C), ctrl(Key::End)]);
    assert!(goes(&mut a) && !note(&a));
    press(&mut a, z, typed(" # a"));
    assert!(!goes(&mut a) && note(&a));
    a.fly();
    assert!(goes(&mut a) && !note(&a), "uruchomienie");
    press(&mut a, z, typed("b"));
    assert!(!goes(&mut a));
    press(&mut a, z, vec![key(Key::Backspace)]);
    assert!(goes(&mut a), "cofniecie");
    press(&mut a, z, typed("c"));
    assert!(!goes(&mut a));
    a.automation(true);
    assert!(goes(&mut a), "inna karta");
    // Porzucone zmiany czekaja, a patrzenie na nie nie zatrzymuje czasu.
    a.coding();
    assert!(goes(&mut a) && !note(&a));
    press(&mut a, z, vec![]);
    let at = code_at(&a, 0, 60.0);
    click(&mut a, at, z, false);
    press(&mut a, z, typed("d"));
    assert!(!goes(&mut a));
    a.choose(Some(1));
    assert!(goes(&mut a), "gotowy program");
    // Pauza gracza zostaje po uruchomieniu i po zamknieciu.
    a.replace();
    a.run.as_mut().unwrap().paused = true;
    press(&mut a, z, vec![]);
    let at = code_at(&a, 0, 60.0);
    click(&mut a, at, z, false);
    press(&mut a, z, typed("#"));
    assert!(!goes(&mut a) && !note(&a));
    a.fly();
    assert!(!goes(&mut a));
    press(&mut a, z, typed("#"));
    a.automation(false);
    assert!(!goes(&mut a));
}

/// Na stronach i w szufladach telefonu komunikat lezy na dole: przyciski u gory widac, a strone da sie doczytac do konca.
#[test]
fn komunikat_nie_zaslania_przyciskow() {
    let _g = tongue();
    for (w, h, dpi) in SIZES {
        for page in 0..5 {
            if dpi == 1.0 && page > 2 { continue }
            let mut a = app("komunikat", dpi);
            a.duty(3);
            let what = format!("{w}x{h} strona {page}");
            let still = Input { mouse: AWAY, ..Default::default() };
            a.frame(&still, w, h, 1.0 / 60.0);
            match page {
                0 => a.coding(),
                1 => a.automation(true),
                2 => a.menu = true,
                // Szuflady otwieraja przyciski na dolnym pasku.
                n => {
                    let at = [if n == 3 { 60.0 * a.scale } else { w - 60.0 * a.scale }, h - 30.0 * a.scale];
                    click(&mut a, at, [w, h], true)
                }
            }
            for _ in 0..3 { a.frame(&still, w, h, 1.0 / 600.0); }
            let text = a.message.clone().expect("komunikat").0;
            // Komunikat jest rysowany na koncu, wiec jego litery sa ostatnie.
            let n = text.chars().filter(|c| *c != ' ').count();
            let all: Vec<_> = a.paint().shapes.iter().map(|q| (q.geo[0], q.ab)).collect();
            let tail = &all[all.len() - n..];
            assert!(tail.iter().all(|q| q.0 == 2.0), "{what}");
            let (top, low) = (tail.iter().map(|q| q.1[1]).fold(h, f32::min), tail.iter().map(|q| q.1[3]).fold(0.0, f32::max));
            assert!(low < h && (page == 2 && dpi == 1.0 || top > 0.5 * h), "{what}: {top} {low}");
            if page < 2 {
                let shut = button(&mut a, 110.0, None).unwrap();
                assert!(shut[1] + 21.0 * a.scale < top, "{what}");
                click(&mut a, shut, [w, h], dpi > 1.0);
                assert!(!a.rules && a.message.is_some(), "{what}");
            }
        }
    }
}

/// W projekcie Backspace, Delete i Ctrl+Z z edytora nie dotykaja rysunku, a cofanie rysunku nie dotyka programu.
#[test]
fn edytor_nie_rusza_projektu() {
    let _g = tongue();
    let z = [1920.0, 1080.0];
    let mut a = editor("projekt", READY[0].text[0], z, 1.0, false);
    a.chosen = a.plan.first(Kind::Turbine).map(|i| i.id);
    let items = a.plan.items.clone();
    press(&mut a, z, typed("  # moje"));
    press(&mut a, z, vec![key(Key::Backspace), key(Key::Delete), key(Key::F), key(Key::R), key(Key::Space), ctrl(Key::Z)]);
    assert!(a.plan.items == items && a.run.is_none() && a.chosen.is_some());
    press(&mut a, z, typed("x"));
    let draft = a.desk.text().to_string();
    assert!(draft != READY[0].text[0]);
    // Usuniecie i cofniecie elementu juz bez edytora.
    a.automation(false);
    press(&mut a, z, vec![key(Key::Delete)]);
    assert!(a.plan.items.len() < items.len());
    press(&mut a, z, vec![ctrl(Key::Z)]);
    assert!(a.plan.items == items && a.plan.program.as_ref().unwrap().own.as_deref() == Some(&*draft));
}

#[test]
fn gotowy_staje_sie_wlasnym_i_wraca() {
    let _g = tongue();
    let z = [1920.0, 1080.0];
    let mut a = editor("wlasny", READY[1].text[0], z, 1.0, true);
    press(&mut a, z, typed(" # ja"));
    let mine = a.desk.text().to_string();
    assert!(a.plan.program.as_ref().unwrap().mine() == Some(&*mine) && mine != READY[1].text[0]);
    // Cofniecie do gotowego tekstu znaczy, ze wlasnego nie ma.
    press(&mut a, z, vec![ctrl(Key::Z); 4]);
    assert!(a.desk.text() == READY[1].text[0] && a.plan.program.as_ref().unwrap().mine().is_none());
    press(&mut a, z, vec![ctrl(Key::Y); 4]);
    assert_eq!(a.plan.program.as_ref().unwrap().mine(), Some(&*mine));
    // Gotowy steruje od razu, a wlasny czeka.
    a.choose(Some(2));
    let p = a.plan.program.clone().unwrap();
    assert!(p.on && p.text == READY[2].text[0] && p.own.as_deref() == Some(&*mine));
    // Zmiana gotowego skasowalaby wlasny: tekst stoi, a strona pyta.
    let at = code_at(&a, 0, 60.0);
    click(&mut a, at, z, false);
    press(&mut a, z, typed("x"));
    assert!(a.sheet().unwrap().ask && a.desk.text() == READY[2].text[0] && a.plan.program.as_ref() == Some(&p));
    a.choose(None);
    press(&mut a, z, vec![]);
    let q = a.plan.program.clone().unwrap();
    assert!(a.desk.text() == mine && q.text == mine && q.own.is_none() && !a.sheet().unwrap().ask);
    // Swiadome zastapienie: gotowy steruje dalej, a pisac mozna od razu.
    a.choose(Some(0));
    a.replace();
    let p = a.plan.program.clone().unwrap();
    assert!(p.mine().is_none() && p.text == READY[0].text[0]);
    // Zmiana jezyka zmienia gotowy program, a wlasnego nie rusza.
    elektrownia::tr::set_english(true);
    press(&mut a, z, vec![]);
    assert_eq!(a.desk.text(), READY[0].text[1]);
    let q = a.sheet().unwrap();
    assert!(q.note.is_empty() && q.names[3] == "Run from the start", "{q:?}");
    elektrownia::tr::set_english(false);
}

/// Projekt bez programu: pisanie zaczyna sie od pierwszego gotowego i niczego nie wlacza.
#[test]
fn pierwszy_wlasny_program() {
    let _g = tongue();
    let z = [1920.0, 1080.0];
    let mut a = app("pierwszy", 1.0);
    a.open(Plan::preset(Fuel::Bwr));
    a.start();
    a.coding();
    press(&mut a, z, vec![]);
    let at = code_at(&a, 0, 60.0);
    click(&mut a, at, z, false);
    assert!(a.plan.program.is_none(), "samo patrzenie nie zmienia projektu");
    press(&mut a, z, vec![ctrl(Key::End)]);
    press(&mut a, z, typed("x"));
    press(&mut a, z, typed("y"));
    let p = a.plan.program.clone().unwrap();
    assert!(!p.on && p.text == READY[0].text[0] && a.desk.text() == format!("{}xy", p.text) && p.own.as_deref() == Some(a.desk.text()));
    assert!(a.run.as_ref().unwrap().plant.pilot.is_none());
    // Wlacznik uruchamia to, co widac, wiec z bledem zostaje wylaczony.
    a.fly();
    assert!(!a.plan.program.as_ref().unwrap().on);
    press(&mut a, z, vec![key(Key::Backspace), key(Key::Backspace)]);
    a.fly();
    assert!(a.plan.program.as_ref().unwrap().on && a.run.as_ref().unwrap().plant.pilot.is_some());
}

/// Mysz zaznacza, a kursor nigdy nie wychodzi z ekranu, w pionie ani w poziomie.
#[test]
fn zaznaczanie_i_przewijanie() {
    let _g = tongue();
    let z = [1920.0, 1080.0];
    let text: String = (0..120).map(|n| format!("zmienna{n} = {n}\n")).collect();
    let mut a = editor("mysz", &text, z, 1.0, false);
    let shown = |a: &mut App, line: usize| {
        let y = code_at(a, line, 0.0)[1];
        assert!(y > 80.0 && y < 1070.0, "linia {line}: {y}");
    };
    shown(&mut a, 120);
    press(&mut a, z, vec![key(Key::PageUp)]);
    let line = |a: &App| a.desk.text()[..a.desk.at()].matches('\n').count();
    let n = line(&a);
    assert!((20..90).contains(&n), "{n}");
    shown(&mut a, n);
    press(&mut a, z, vec![ctrl(Key::Home)]);
    shown(&mut a, 0);
    // Shift ze strzalkami i samo Up na pierwszej linii.
    press(&mut a, z, vec![shift(Key::Down), shift(Key::Down), shift(Key::Right)]);
    assert_eq!(a.desk.picked(), "zmienna0 = 0\nzmienna1 = 1\nz");
    press(&mut a, z, vec![key(Key::Left), key(Key::Up)]);
    assert!(a.desk.at() == 0 && a.desk.picked().is_empty());
    // Przeciagniecie mysza od poczatku drugiej linii do trzeciej.
    let (from, to) = (code_at(&a, 1, 44.0), code_at(&a, 2, 44.0 + 200.0));
    a.frame(&Input { mouse: from, pressed: true, left: true, ..Default::default() }, z[0], z[1], 1.0 / 60.0);
    a.frame(&Input { mouse: to, left: true, ..Default::default() }, z[0], z[1], 1.0 / 60.0);
    a.frame(&Input { mouse: to, released: true, ..Default::default() }, z[0], z[1], 1.0 / 60.0);
    assert_eq!(a.desk.picked(), "zmienna1 = 1\nzmienna2 = 2");
    press(&mut a, z, typed("y"));
    assert!(a.desk.text().starts_with("zmienna0 = 0\ny\nzmienna3"));
    // Mysz trzymana pod dolnym brzegiem przewija strone.
    let from = code_at(&a, 3, 60.0);
    a.frame(&Input { mouse: from, pressed: true, left: true, ..Default::default() }, z[0], z[1], 1.0 / 60.0);
    for _ in 0..60 { a.frame(&Input { mouse: [from[0], z[1] - 2.0], left: true, ..Default::default() }, z[0], z[1], 1.0 / 60.0); }
    assert!(line(&a) > 60, "{}", line(&a));
    // Dluga linia: tekst przesuwa sie w bok, a jego litery nie wychodza z ramki.
    press(&mut a, z, vec![key(Key::Left)]);
    press(&mut a, z, typed(&"dlugie_slowo + ".repeat(20)));
    let right = |a: &mut App| {
        let (box_, s) = (a.sheet().unwrap().paper, a.scale);
        let row = code_at(a, line(a), 0.0)[1];
        let all: Vec<[f32; 4]> = a.paint().shapes.iter().filter(|q| q.geo[0] == 2.0 && (q.ab[1] - row).abs() < 12.0 * s && q.ab[0] > box_[0] + 40.0 * s && q.ab[0] < box_[0] + box_[2]).map(|q| q.ab).collect();
        assert!(all.iter().all(|r| r[2] <= box_[0] + box_[2]), "{all:?}");
        all.iter().map(|r| r[2]).fold(0.0, f32::max) - box_[0] - box_[2]
    };
    let gap = right(&mut a);
    assert!((-80.0..0.0).contains(&gap), "{gap}");
    press(&mut a, z, vec![key(Key::Home)]);
    assert!(right(&mut a) > -40.0);
}

/// Palec stuka w liczbe, a pod kodem pojawia sie suwak. Zmiana nie rusza programu, ktory steruje.
#[test]
fn liczba_pod_suwakiem() {
    let _g = tongue();
    for (text, at, high) in [("x = 0.5", 5, 1.0), ("e.moc_zadana = 1", 15, 1.0), ("x = 1", 5, 10.0), ("x = 60", 4, 200.0), ("x = 1.25", 6, 5.0), ("x = 3600", 8, 10_000.0)] {
        let mut d = Desk::new(text);
        d.go(at, false);
        let q = d.dial().unwrap_or_else(|| panic!("{text}"));
        assert!((q.high - high).abs() < 1e-9, "{text}: {q:?}");
        // W czasie ciagniecia zakres stoi, a calosc cofa sie jednym ruchem.
        for k in [0.0, 1.0, 0.25] { d.turn(k) }
        let v: f64 = d.text().rsplit(' ').next().unwrap().parse().unwrap();
        assert!((v - 0.25 * high).abs() < 0.51 && d.dial().unwrap().high == q.high, "{}", d.text());
        d.loose();
        d.undo();
        assert_eq!(d.text(), text);
    }
    for (text, at) in [("x1 = y", 2), ("x = 5  # 7", 10), ("x = 'a 7'", 8), ("x = 1.2.3", 6), ("e.moc", 4), ("", 0)] {
        let mut d = Desk::new(text);
        d.go(at, false);
        assert!(d.dial().is_none(), "{text}");
    }
    let (w, h) = (1080.0, 2340.0);
    let text = "def krok(e):\n    e.moc_zadana = 0.5\n";
    let mut a = editor("suwak-liczby", text, [w, h], 3.0, true);
    press(&mut a, [w, h], vec![key(Key::Up), key(Key::End)]);
    a.frame(&Input { mouse: AWAY, touch: true, ..Default::default() }, w, h, 1.0 / 60.0);
    let y = code_at(&a, 3, 0.0)[1] - 0.5 * 24.0 * a.scale + (10.0 + 12.0 + 22.0 + 24.0) * a.scale;
    let i = Input { mouse: [w * 0.3, y], pressed: true, left: true, touch: true, ..Default::default() };
    a.frame(&i, w, h, 1.0 / 60.0);
    a.frame(&Input { mouse: [w * 0.8, y], pressed: false, ..i.clone() }, w, h, 1.0 / 60.0);
    a.frame(&Input { mouse: [w * 0.8, y], released: true, touch: true, ..Default::default() }, w, h, 1.0 / 60.0);
    let v: f64 = a.desk.text().trim().rsplit(' ').next().unwrap().parse().unwrap();
    assert!((0.75..0.95).contains(&v), "{}", a.desk.text());
    let p = a.plan.program.as_ref().unwrap();
    assert!(p.text == text && p.own.as_deref() == Some(a.desk.text()));
}

/// Rozmowa z polem tekstowym strony: znaki po 16 bitow, wciecie, przyciski, suwak i odmowa.
#[test]
fn pole_tekstowe_strony() {
    let _g = tongue();
    let (w, h) = (1170.0, 2532.0);
    let mut a = app("pole", 3.0);
    a.field = true;
    a.open(with(READY[0].text[0]));
    a.start();
    assert!(a.sheet().is_none() && !a.hear(r#"{"text":"x","marks":[1,1]}"#));
    a.coding();
    let frame = |a: &mut App| { a.frame(&Input { mouse: AWAY, touch: true, ..Default::default() }, w, h, 1.0 / 60.0); };
    frame(&mut a);
    let q = a.sheet().unwrap();
    assert!(q.whole && q.text == READY[0].text[0] && q.names.len() == 4 && q.bits.iter().any(|b| b == "e.moc_zadana ="), "{q:?}");
    let say = |a: &mut App, text: &str, at: usize, more: &str| {
        let t = format!(r#"{{"text":{},"marks":[{at},{at}]{more}}}"#, serde_json::to_string(text).unwrap());
        assert!(a.hear(&t), "{t}");
        frame(a);
        a.sheet().unwrap()
    };
    // Emotka to dwa znaki po 16 bitow. Enter dostaje wciecie, a kursor staje za nim.
    let q = say(&mut a, "# 🙂ż\ndef krok(e):\n", 19, r#","enter":18"#);
    assert_eq!((q.text.as_str(), q.marks), ("# 🙂ż\ndef krok(e):\n    ", [23, 23]));
    let n = q.bits.iter().position(|b| b == "e.moc_zadana =").unwrap();
    let q = say(&mut a, &q.text, 23, &format!(r#","act":"{n}""#));
    let q = say(&mut a, &format!("{}1", q.text), q.marks[0] + 1, "");
    assert!(a.run.as_ref().unwrap().paused && q.note.contains("Czas stoi"));
    assert!(q.text.ends_with("    e.moc_zadana = 1") && q.line == 0 && q.dial.as_ref().unwrap().1 == 1.0, "{q:?}");
    // Suwak ciagniety przez kilka klatek cofa sie jednym ruchem.
    let q = say(&mut a, &q.text, q.marks[0], r#","dial":0.3"#);
    let q = say(&mut a, &q.text, q.marks[0], r#","dial":0.7"#);
    let q = say(&mut a, &q.text, q.marks[0], r#","act":"loose""#);
    let q = say(&mut a, &q.text, q.marks[0], r#","act":"undo""#);
    assert!(q.text.ends_with("e.moc_zadana = 1"), "{}", q.text);
    let q = say(&mut a, &q.text, q.marks[0], r#","dial":0.8"#);
    assert!(q.text.ends_with("= 0.8") && a.plan.program.as_ref().unwrap().text == READY[0].text[0]);
    let q = say(&mut a, &q.text, q.marks[0], r#","act":"fly""#);
    assert!(a.plan.program.as_ref().unwrap().text == q.text && a.run.as_ref().unwrap().plant.pilot.as_ref().unwrap().flies());
    assert!(!a.run.as_ref().unwrap().paused && !q.bits.iter().any(|b| b == "e.hel" || b == "e.bor") && q.bits.iter().any(|b| b == "e.obieg"));
    let q = say(&mut a, &format!("{}\n    if", q.text), 0, "");
    assert!(q.line == 4 && !q.note.is_empty());
    let undone = say(&mut a, &q.text, 0, r#","act":"undo""#);
    assert!(undone.text.len() < q.text.len());
    // Gotowy przy wlasnym: pole dostaje z powrotem stary tekst i pytanie.
    a.choose(Some(1));
    let q = say(&mut a, "x", 1, "");
    assert!(q.ask && q.text == READY[1].text[0]);
    assert!(!say(&mut a, &q.text, 0, r#","act":"mine""#).ask && a.desk.text().starts_with("# 🙂ż"));
}

/// Podgrzewacz i osuszacz: wskazniki i zawor sa tylko tam, gdzie sa te czesci. Gotowy program wskazuje ich usterki, a kilka linii wlasnego ratuje turbine bez ekipy.
#[test]
fn program_widzi_nowe_czesci() {
    let _g = tongue();
    let text = "def krok(e):\n    print(e.temperatura_wody, e.woda_w_podgrzewaczu, e.woda_w_parze, e.drgania, e.upust)";
    let plan = |text: &str| Plan { program: Some(Program { on: true, text: text.into(), own: None }), ..elektrownia::order::large() };
    let p = plan(text);
    let mut r = Run::new(&p.check(), &p).unwrap();
    r.plant.run(1.01);
    let q = &r.plant;
    let seen: Vec<String> = q.pilot.as_ref().unwrap().lines()[0].split(' ').map(str::to_string).collect();
    let n: Vec<f64> = seen[..4].iter().map(|t| t.parse().unwrap()).collect();
    assert!((n[0] - q.feed_temp).abs() < 0.5 && (n[1] - 20.0).abs() < 0.1 && (n[2] - 100.0 * q.dampness()).abs() < 0.2 && (n[3] - q.tremor()).abs() < 0.1 && seen[4] == "True", "{seen:?}");
    let mut old = go(text);
    old.plant.run(1.01);
    assert_eq!(old.plant.pilot.as_ref().unwrap().lines(), ["None None None None None"]);

    let hunt = |lang: usize, fault: Place| {
        let p = plan(READY[2].text[lang]);
        let mut r = Run::new(&p.check(), &p).unwrap();
        let mut s = Shift::new(5, r.plant.electric).fit(&r.plant.spec);
        (s.fault, s.from) = (fault, 900.0);
        while r.plant.time < 4.0 * 3600.0 && r.plant.pilot.as_ref().unwrap().lines().is_empty() { r.plant.step(); s.step(&mut r.plant, 0.01) }
        println!("{fault:?}: {:.2} h", r.plant.time / 3600.0 - 0.25);
        assert!(r.plant.wet.ruin.is_none());
        r.plant.pilot.as_ref().unwrap().lines().to_vec()
    };
    let guard = || {
        let p = plan("def krok(e):\n    if e.woda_w_podgrzewaczu > 60:\n        e.upust = False");
        let mut r = Run::new(&p.check(), &p).unwrap();
        r.plant.wet.tube = 1.0;
        r.plant.run(3.0 * 3600.0);
        assert!(!r.plant.bleed && r.plant.wet.shell == 1.0 && r.plant.wet.ruin.is_none() && r.plant.wet.hits < 0.01 && r.plant.electric > 1900.0, "{:?} {}", r.plant.wet, r.plant.electric);
    };
    std::thread::scope(|t| {
        t.spawn(|| assert_eq!(hunt(0, Place::Coil), ["Wyślij ekipę: Rurki podgrzewacza"]));
        t.spawn(|| assert_eq!(hunt(1, Place::Dryer), ["Send the crew: Turbine moisture separator"]));
        t.spawn(guard);
    });
}
