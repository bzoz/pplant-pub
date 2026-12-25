//! Programy gracza: jezyk zgodny z Pythonem, bezpieczne wykonanie, sterowanie moca i strona na ekranie.
use elektrownia::app::{App, Input};
use elektrownia::auto::{Act, Rule, Sensor};
use elektrownia::pilot::{Pilot, Program, FIELDS, READY};
use elektrownia::plan::{Fuel, Plan};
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
        (Bare, 1, "x = print + 1"), (Args, 3, "def f(a):\n    return a\nf()"), (Zero, 2, "x = 0\ny = 1 / x"), (Big, 1, "x = 9 ** 99"),
        (Huge, 1, "x = 'a' * 2000"), (Step, 1, "for i in range(1, 5, 0):\n    pass"), (Endless, 1, "while True: pass"),
        (Recursion, 2, "def f():\n    return f()\nf()"), (ReadOnly, 2, "def krok(e):\n    e.poziom = 1"), (NoStep, 1, "x = 1"), (OneArg, 1, "def krok():\n    pass"),
    ];
    all.map(|(s, n, t)| (s, n, t.to_string())).into()
}

#[test]
fn kazdy_blad_ma_linie_i_dwa_jezyki() {
    let _g = tongue();
    let all = slips();
    for s in Slip::ALL { assert!(all.iter().any(|a| a.0 == *s), "brak przykladu: {s:?}") }
    for (slip, line, text) in all {
        let f = Pilot::new(&text).fault.unwrap_or_else(|| panic!("{slip:?} przeszedl"));
        assert_eq!((f.slip, f.line), (slip, line), "{text:.80}");
        elektrownia::tr::set_english(false);
        let pl = f.text();
        elektrownia::tr::set_english(true);
        let en = f.text();
        for (a, b) in pl.iter().zip(&en) {
            assert!(a != b && !a.is_empty() && !b.contains(|c| POLISH.contains(c)) && !format!("{a}{b}").contains(['{', '}']), "{slip:?}: {a} / {b}");
        }
    }
    elektrownia::tr::set_english(true);
    for r in &READY { for t in [r.name, r.about] { assert!(elektrownia::tr::tr(t) != t, "{t}") } }
    elektrownia::tr::set_english(false);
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
    let good: Vec<&str> = real.iter().map(|r| r.program.as_str()).chain(READY.iter().flat_map(|r| r.text)).collect();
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

/// Polska i angielska wersja gotowego programu robia to samo.
#[test]
fn gotowe_programy_w_obu_jezykach() {
    let mut d = Dice(3);
    for r in &READY {
        let codes = r.text.map(|t| Code::new(t, FIELDS).unwrap());
        let mut mem = [0, 1].map(|n| { let mut m = codes[n].memory(); codes[n].run(&mut m).unwrap(); m });
        let step = [0, 1].map(|n| codes[n].find(&mem[n], &["krok", "step"]).unwrap().0);
        let mut target = Value::Float(1.0);
        for _ in 0..8000 {
            let seen: Vec<Value> = std::iter::once(target.clone()).chain((1..FIELDS.len()).map(|_| Value::Float(800.0 + d.roll(400) as f64))).collect();
            let got = [0, 1].map(|n| { let mut s = seen.clone(); codes[n].call(&mut mem[n], step[n], &mut s).unwrap(); s[0].real().unwrap() });
            assert_eq!(got[0].to_bits(), got[1].to_bits(), "{}", r.name);
            target = Value::Float(got[0]);
        }
        assert_eq!(mem[0].said, mem[1].said, "{}", r.name);
        assert!(r.text.iter().all(|t| !t.contains('\r')) && !r.text[1].contains(|c| POLISH.contains(c)));
    }
}

fn with(text: &str) -> Plan {
    Plan { program: Some(Program { on: true, text: text.into() }), ..Plan::preset(Fuel::Bwr) }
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

/// Ten sam dyzur daje dwa razy to samo, a program z kursu znajduje kazda usterke i nie myli sie bez niej.
#[test]
fn dyzur_z_programem() {
    let duty = |fault: Place, from: f64, lang: usize, hours: f64| {
        let mut r = go(READY[2].text[lang]);
        let mut s = Shift::new(5, r.plant.electric);
        (s.fault, s.from) = (fault, from);
        let p = &mut r.plant;
        while p.time < hours * 3600.0 && p.pilot.as_ref().unwrap().lines().is_empty() {
            p.step();
            s.step(p, 0.01);
        }
        let q = p.pilot.as_ref().unwrap();
        assert!(q.flies() && s.piloted && p.scram.is_none());
        (p.time, q.lines().to_vec(), p.power().to_bits(), s.short.to_bits())
    };
    let words = [["czujnik poziomu wody", "water level sensor"], ["zawór obejścia turbiny", "turbine bypass valve"], ["pompa chłodząca", "cooling pump"]];
    std::thread::scope(|t| {
        for (n, f) in Place::FAULTS.into_iter().enumerate() {
            t.spawn(move || {
                let (time, lines, ..) = duty(f, 900.0, n % 2, 8.0);
                println!("{f:?}: {:.2} h {lines:?}", time / 3600.0);
                let word = words.iter().position(|w| lines.first().is_some_and(|l| l.contains(w[n % 2])));
                assert_eq!(word, Some([Place::Gauge, Place::Bypass, Place::Cooling].iter().position(|p| *p == f).unwrap()), "{f:?}: {lines:?}");
            });
        }
        t.spawn(move || {
            let (a, b) = (duty(Place::Gauge, 1e9, 0, 1.0), duty(Place::Gauge, 1e9, 0, 1.0));
            assert!(a == b && a.1.is_empty(), "{a:?} {b:?}");
        });
    });
}

const AWAY: [f32; 2] = [-1.0e6; 2];
fn app(name: &str, dpi: f32) -> App {
    let mut a = App::new();
    a.dpi = dpi;
    a.folder = std::env::temp_dir().join(format!("elektrownia-program-{name}"));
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
            for (text, run) in [(READY[2].text[english as usize], true), (READY[2].text[english as usize], false), (wide, true)] {
                let what = format!("{w}x{h} angielski {english} praca {run} {:.12}", text);
                let mut a = app("strona", dpi);
                a.open(with(text));
                if run {
                    a.start();
                    a.run.as_mut().unwrap().plant.run(8.0);
                }
                a.coding();
                assert!(a.rules && a.program);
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

/// Wynik programu nie miesza sie z wynikami gracza, a program zostaje na nastepny dyzur.
#[test]
fn dyzur_programu_bez_zapisu() {
    let _g = tongue();
    let mut a = app("dyzur", 1.0);
    a.duty(3);
    a.set_program(Some(Program { on: true, text: READY[0].text[0].into() }));
    a.run.as_mut().unwrap().plant.run(2.0);
    for _ in 0..3 { a.frame(&Input { mouse: AWAY, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0); }
    a.run.as_mut().unwrap().plant.time = DAY - 0.05;
    for _ in 0..3 { a.frame(&Input { mouse: AWAY, ..Default::default() }, 1600.0, 900.0, 1.0 / 60.0); }
    let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
    assert!(d.done && d.piloted && !a.folder.join("dyzur.txt").exists());
    a.duty(4);
    assert!(a.run.as_ref().unwrap().plant.pilot.is_some());
    // Nowa elektrownia zaczyna bez programu.
    a.open(Plan::preset(Fuel::Bwr));
    a.start();
    a.duty(5);
    assert!(a.run.as_ref().unwrap().plant.pilot.is_none() && a.plan.program.is_none());
    let _ = std::fs::remove_dir_all(&a.folder);
}
