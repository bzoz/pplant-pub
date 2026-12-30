//! Shadery, ktore przyjmie takze przegladarka. Naga na komputerze jest poblazliwa: przyjmuje wyrazenia, za ktore Chrome
//! odrzuca caly modul, a wtedy widok realistyczny na stronie jest czarny. Ostatnie slowo ma tools/przegladarka.py.

use std::path::Path;

/// Slowa zarezerwowane w WGSL: naga czesc z nich przepuszcza jako nazwy.
const RESERVED: &str = "NULL Self abstract active alignas alignof as asm asm_fragment async attribute auto await become cast catch class co_await co_return co_yield coherent column_major common compile compile_fragment concept const_cast consteval constexpr constinit crate debugger decltype delete demote demote_to_helper do dynamic_cast enum explicit export extends extern external fallthrough filter final finally friend from fxgroup get goto groupshared highp impl implements import inline instanceof interface layout lowp macro macro_rules match mediump meta mod module move mut mutable namespace new nil noexcept noinline nointerpolation non_coherent noncoherent noperspective null nullptr of operator package packoffset parameter pass patch pixelfragment precise precision premerge priv protected pub public readonly ref regardless register reinterpret_cast require resource restrict self set shared sizeof smooth snorm static static_assert static_cast std subroutine super target template this thread_local throw trait try type typedef typeid typename typeof union unless unorm unsafe unsized use using varying virtual volatile wgsl where with writeonly yield";
/// Typy, po ktorych `<` otwiera liste, a nie porownuje.
const GENERIC: [&str; 9] = ["vec2", "vec3", "vec4", "array", "ptr", "var", "bitcast", "atomic", "mat"];

fn tokens(text: &str) -> Vec<(usize, String)> {
    let mut out = vec![];
    for (n, line) in text.lines().enumerate() {
        let c: Vec<char> = line.split("//").next().unwrap().chars().collect();
        let mut i = 0;
        while i < c.len() {
            let from = i;
            if c[i].is_whitespace() { i += 1; continue }
            if c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()) {
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '.' || "+-".contains(c[i]) && "eE".contains(c[i - 1]) && c[from..i].iter().all(|d| *d != 'x')) { i += 1 }
            } else if c[i].is_alphanumeric() || c[i] == '_' {
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1 }
            } else {
                let two: String = c[i..(i + 2).min(c.len())].iter().collect();
                i += if ["&&", "||", "<<", ">>", "==", "!=", "<=", ">=", "->", "+=", "-=", "*=", "/=", "++", "--"].contains(&two.as_str()) { 2 } else { 1 };
            }
            out.push((n + 1, c[from..i].iter().collect()));
        }
    }
    out
}

/// Kolejne miejsca, w ktorych przegladarka zada nawiasow albo innej nazwy.
fn faults(text: &str) -> Vec<String> {
    let t = tokens(text);
    let mut bad = vec![];
    // Dwuargumentowe dzialania wyrazenia na kazdym poziomie nawiasow.
    let mut levels: Vec<Vec<String>> = vec![vec![]];
    let mut templates = 0;
    let check = |ops: &[String], line: usize, bad: &mut Vec<String>| {
        let has = |set: &[&str]| ops.iter().any(|o| set.contains(&o.as_str()));
        let mut fault = |what: &str| bad.push(format!("{line}: {what}: {}", ops.join(" ")));
        if has(&["&&"]) && has(&["||"]) { fault("&& i || bez nawiasow") }
        for o in ["&", "|", "^"] { if has(&[o]) && ops.iter().any(|x| x != o) { fault("dzialanie na bitach obok innego bez nawiasow") } }
        let shifts = ops.iter().filter(|o| ["<<", ">>"].contains(&o.as_str())).count();
        if shifts > 1 || shifts == 1 && has(&["+", "-", "*", "/", "%"]) { fault("przesuniecie bitow obok innego dzialania bez nawiasow") }
        if ops.split(|o| o == "&&" || o == "||").any(|s| s.iter().filter(|o| ["<", ">", "<=", ">=", "==", "!="].contains(&o.as_str())).count() > 1) { fault("porownanie wyniku porownania bez nawiasow") }
    };
    for (k, (line, w)) in t.iter().enumerate() {
        let before = if k > 0 { t[k - 1].1.as_str() } else { "" };
        let value = before == ")" || before == "]" || before.chars().next().is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.' && before.len() > 1) && !["return", "case", "else"].contains(&before);
        if ["let", "var", "const", "fn", "struct", "override"].contains(&before) || t.get(k + 1).is_some_and(|n| n.1 == ":") && before != "case" {
            if RESERVED.split(' ').any(|r| r == w) { bad.push(format!("{line}: zarezerwowana nazwa {w}")) }
        }
        match w.as_str() {
            "(" | "[" => levels.push(vec![]),
            ")" | "]" => { if let Some(ops) = levels.pop() { check(&ops, *line, &mut bad) } if levels.is_empty() { levels.push(vec![]) } }
            "," | ";" | "{" | "}" | "=" | ":" | "+=" | "-=" | "*=" | "/=" | "->" => if templates == 0 { check(&std::mem::take(levels.last_mut().unwrap()), *line, &mut bad) },
            "<" if GENERIC.iter().any(|g| before == *g || before.starts_with("mat") && before.contains('x') && before.len() == 6 || before.starts_with("texture_")) => templates += 1,
            ">" if templates > 0 => templates -= 1,
            ">>" if templates > 1 => templates -= 2,
            "&&" | "||" | "&" | "|" | "^" | "<<" | ">>" | "+" | "-" | "*" | "/" | "%" | "<" | ">" | "<=" | ">=" | "==" | "!=" if value => levels.last_mut().unwrap().push(w.clone()),
            _ => {}
        }
    }
    bad
}

#[test]
fn browser_accepts_shaders() {
    let mut all = vec![];
    for f in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap().flatten() {
        if f.path().extension().is_none_or(|e| e != "wgsl") { continue }
        let text = std::fs::read_to_string(f.path()).unwrap();
        all.extend(faults(&text).into_iter().map(|b| format!("{}:{b}", f.file_name().to_string_lossy())));
    }
    assert!(all.is_empty(), "przegladarka tego nie przyjmie:\n{}", all.join("\n"));
}

#[test]
fn known_faults_are_caught() {
    // Tak wygladal blad, przez ktory widok realistyczny na stronie byl czarny.
    let old = "if (abs(b.x) < 5.0 && b.y >= 0.0 && b.y < 40.0 || b.y >= 0.0 && b.y < 5.0 && abs(b.x) < 12.0) { col = c; }";
    let wrong = [old, "let a = 1u << n + 2u;", "let a = b + c >> 1u;", "if (x & 1 == 0) { }", "let a = b & c | d;", "let a = b < c == d;", "let from = 1.0;", "fn f(ref: f32) {}"];
    for w in wrong { assert!(!faults(w).is_empty(), "{w}") }
    let fine = [
        "if ((a < b && c < d) || (e < f && g)) { }", "let a = 1u << (n + 2u);", "let a = f32(1u << (2u * n));", "if ((x & 1) == 0) { }", "let a = b & c & d;",
        "var m = array<f32, 16>(0., 8.);", "let a = b < c && d > e;", "let v = vec2<f32>(a - b, -c);", "let a = -b * -c;", "let x = 1.0e-3 + 2.0;", "return -a && b;",
    ];
    for f in fine { assert_eq!(faults(f), Vec::<String>::new(), "{f}") }
}
