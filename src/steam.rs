//! Woda i para na linii nasycenia: tablica (cisnienia w barach) i interpolacja w ln p.
//! Kolumny: p, T [C], vf, vg [m3/kg], hf, hg [kJ/kg], sf, sg [kJ/kg/K].

const TAB: [[f64; 8]; 22] = [
    [0.01, 6.97, 0.0010001, 129.18, 29.3, 2513.7, 0.1059, 8.9749],
    [0.05, 32.87, 0.0010053, 28.185, 137.75, 2560.7, 0.4762, 8.3938],
    [0.1, 45.81, 0.0010103, 14.670, 191.81, 2583.9, 0.6492, 8.1489],
    [0.2, 60.06, 0.0010172, 7.648, 251.42, 2608.9, 0.8320, 7.9072],
    [0.5, 81.32, 0.0010299, 3.240, 340.54, 2645.2, 1.0912, 7.5930],
    [1.0, 99.61, 0.0010432, 1.6939, 417.50, 2674.9, 1.3028, 7.3589],
    [2.0, 120.21, 0.0010605, 0.88568, 504.70, 2706.2, 1.5302, 7.1269],
    [5.0, 151.83, 0.0010925, 0.37480, 640.09, 2748.1, 1.8606, 6.8207],
    [10.0, 179.88, 0.0011272, 0.19436, 762.52, 2777.1, 2.1381, 6.5850],
    [20.0, 212.38, 0.0011767, 0.099585, 908.50, 2798.3, 2.4468, 6.3390],
    [30.0, 233.85, 0.0012167, 0.066664, 1008.3, 2803.2, 2.6455, 6.1856],
    [40.0, 250.35, 0.0012526, 0.049776, 1087.5, 2800.8, 2.7966, 6.0696],
    [50.0, 263.94, 0.0012864, 0.039446, 1154.6, 2794.2, 2.9207, 5.9737],
    [60.0, 275.58, 0.0013193, 0.032448, 1213.9, 2784.6, 3.0274, 5.8901],
    [70.0, 285.83, 0.0013519, 0.027378, 1267.7, 2772.6, 3.1220, 5.8146],
    [80.0, 295.01, 0.0013847, 0.023526, 1317.3, 2758.7, 3.2077, 5.7448],
    [100.0, 311.00, 0.0014526, 0.018030, 1408.1, 2725.5, 3.3603, 5.6159],
    [120.0, 324.68, 0.0015263, 0.014264, 1491.5, 2685.6, 3.4965, 5.4941],
    [150.0, 342.16, 0.0016572, 0.010338, 1610.2, 2610.7, 3.6844, 5.3108],
    [180.0, 356.99, 0.0018403, 0.0074990, 1732.1, 2509.8, 3.8718, 5.1061],
    [200.0, 365.75, 0.0020378, 0.0058620, 1827.2, 2412.3, 4.0146, 4.9299],
    [220.0, 373.71, 0.0027504, 0.0035770, 2021.9, 2164.2, 4.3109, 4.5308],
];

/// Stan nasycenia. Cisnienie w barach, energie w kJ/kg.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Sat {
    pub p: f64,
    pub t: f64,
    pub vf: f64,
    pub vg: f64,
    pub hf: f64,
    pub hg: f64,
    pub sf: f64,
    pub sg: f64,
}

impl Sat {
    pub fn uf(&self) -> f64 {
        self.hf - 100.0 * self.p * self.vf
    }
    pub fn ug(&self) -> f64 {
        self.hg - 100.0 * self.p * self.vg
    }
}

fn mix(a: &[f64; 8], b: &[f64; 8], k: f64, p: f64) -> Sat {
    let l = |i: usize| a[i] + (b[i] - a[i]) * k;
    // Objetosc pary zmienia sie jak potega cisnienia.
    let vg = (a[3].ln() + (b[3].ln() - a[3].ln()) * k).exp();
    Sat { p, t: l(1), vf: l(2), vg, hf: l(4), hg: l(5), sf: l(6), sg: l(7) }
}

/// Gesta siatka rowna w ln p i druga rowna w temperaturze: odczyt bez logarytmow i szukania.
const N: usize = 4096;
struct Grid {
    p: Vec<Sat>,
    t: Vec<Sat>,
}
fn grid() -> &'static Grid {
    static G: std::sync::OnceLock<Grid> = std::sync::OnceLock::new();
    G.get_or_init(|| {
        let (a, b) = (TAB[0][0].ln(), (TAB[21][0] / TAB[0][0]).ln());
        let (c, d) = (TAB[0][1], TAB[21][1] - TAB[0][1]);
        Grid {
            p: (0..=N).map(|i| exact_p((a + b * i as f64 / N as f64).exp())).collect(),
            t: (0..=N).map(|i| exact_t(c + d * i as f64 / N as f64)).collect(),
        }
    })
}
fn between(a: &Sat, b: &Sat, k: f64) -> Sat {
    let l = |x: f64, y: f64| x + (y - x) * k;
    Sat { p: l(a.p, b.p), t: l(a.t, b.t), vf: l(a.vf, b.vf), vg: l(a.vg, b.vg), hf: l(a.hf, b.hf), hg: l(a.hg, b.hg), sf: l(a.sf, b.sf), sg: l(a.sg, b.sg) }
}
fn read(g: &[Sat], x: f64) -> Sat {
    let x = x.clamp(0.0, 1.0) * N as f64;
    let i = (x as usize).min(N - 1);
    between(&g[i], &g[i + 1], x - i as f64)
}

pub fn at_p(p: f64) -> Sat {
    let p = p.clamp(TAB[0][0], TAB[21][0]);
    Sat { p, ..read(&grid().p, (p / TAB[0][0]).ln() / (TAB[21][0] / TAB[0][0]).ln()) }
}

pub fn at_t(t: f64) -> Sat {
    let t = t.clamp(TAB[0][1], TAB[21][1]);
    Sat { t, ..read(&grid().t, (t - TAB[0][1]) / (TAB[21][1] - TAB[0][1])) }
}

fn exact_p(p: f64) -> Sat {
    let p = p.clamp(TAB[0][0], TAB[21][0]);
    let i = TAB.iter().rposition(|r| r[0] <= p).unwrap().min(20);
    let (a, b) = (&TAB[i], &TAB[i + 1]);
    mix(a, b, (p / a[0]).ln() / (b[0] / a[0]).ln(), p)
}

fn exact_t(t: f64) -> Sat {
    let t = t.clamp(TAB[0][1], TAB[21][1]);
    let i = TAB.iter().rposition(|r| r[1] <= t).unwrap().min(20);
    let (a, b) = (&TAB[i], &TAB[i + 1]);
    let k = (t - a[1]) / (b[1] - a[1]);
    mix(a, b, k, a[0] * (b[0] / a[0]).powf(k))
}

/// Stan zamknietego naczynia o znanej masie, energii i objetosci (woda i para w rownowadze).
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct State {
    pub p: f64,
    pub t: f64,
    /// Udzial masowy pary.
    pub x: f64,
    pub sat: Sat,
}

/// Stala gazowa pary [bar m3/(kg K)].
const GAS: f64 = 0.004615;

/// `m` kg, `u` kJ, `v` m3.
pub fn solve(m: f64, u: f64, v: f64) -> State {
    let (vs, us) = (v / m.max(1e-6), u / m.max(1e-6));
    let quality = |s: &Sat| (vs - s.vf) / (s.vg - s.vf);
    let over = |s: &Sat| s.uf() + quality(s) * (s.ug() - s.uf()) > us;
    // Najpierw odcinek siatki, potem polowienie w jego srodku.
    let g = &grid().p;
    let (mut a, mut b) = (0, N);
    while b - a > 1 {
        let m = (a + b) / 2;
        if over(&g[m]) { b = m } else { a = m }
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..24 {
        let m = 0.5 * (lo + hi);
        if over(&between(&g[a], &g[b], m)) { hi = m } else { lo = m }
    }
    let s = between(&g[a], &g[b], 0.5 * (lo + hi));
    let x = quality(&s);
    if x > 1.0 {
        // Para przegrzana: rozwiazanie dla suchej pary z ciepla wlasciwego.
        // Gesta para zajmuje mniej miejsca niz gaz doskonaly: przy nasyceniu tyle, ile mowi tablica, a z temperatura ta roznica znika.
        let mut p = s.p;
        let mut t = s.t;
        for _ in 0..20 {
            let g = at_p(p);
            let sat = g.t + 273.15;
            let dense = 1.0 - g.p * g.vg / (GAS * sat);
            // Gesta para potrzebuje tez wiecej ciepla na stopien. Dobrane do tablic przy 10, 70, 100 i 150 bar.
            t = g.t + ((us - g.ug()) / (1.7 + 8.4 * dense * dense)).max(0.0);
            let hot = t + 273.15;
            let z = 1.0 - dense * (sat / hot).powi(5);
            p = 0.5 * p + 0.5 * (z * GAS * hot / vs).max(0.01);
        }
        return State { p, t, x: 1.0, sat: at_p(p) };
    }
    if x < 0.0 {
        // Naczynie pelne wody: prawie niescisliwe.
        return State { p: (s.p + 2.0e4 * (s.vf / vs - 1.0)).min(600.0), t: s.t, x: 0.0, sat: s };
    }
    State { p: s.p, t: s.t, x, sat: s }
}

/// Entalpia po rozprezeniu izentropowym suchej pary z `p1` do `p2`.
pub fn expand(p1: f64, p2: f64) -> f64 {
    let (a, b) = (at_p(p1), at_p(p2.min(p1)));
    let x = ((a.sg - b.sf) / (b.sg - b.sf)).clamp(0.0, 1.0);
    b.hf + x * (b.hg - b.hf)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stan_odtwarza_mieszanine() {
        for p in [0.12, 1.0, 30.0, 70.7, 86.0] {
            let s = at_p(p);
            for x in [0.001, 0.05, 0.6] {
                let v = s.vf + x * (s.vg - s.vf);
                let u = s.uf() + x * (s.ug() - s.uf());
                let r = solve(1000.0, u * 1000.0, v * 1000.0);
                assert!((r.p / p - 1.0).abs() < 1e-3 && (r.x - x).abs() < 1e-3, "{p} {x} {r:?}");
            }
        }
        assert!((at_t(287.8).p - 72.0).abs() < 1.0);
        // Gdy znika ostatnia kropla, cisnienie nie skacze.
        for p in [1.0, 10.0, 70.0, 102.0, 150.0] {
            let s = at_p(p);
            let r = solve(1000.0, (s.ug() + 0.5) * 1000.0, s.vg * 1000.0);
            assert!((r.p / p - 1.0).abs() < 0.01 && (r.t - s.t).abs() < 1.5, "{p} {r:?}");
        }
        // Para przegrzana z tablic parowych: cisnienie, energia i objetosc.
        for (p, u, v) in [(10.0, 2957.9, 0.3066), (70.0, 3073.0, 0.04816), (100.0, 3047.0, 0.03281), (100.0, 2832.4, 0.02641), (150.0, 2996.6, 0.02080)] {
            let r = solve(1000.0, u * 1000.0, v * 1000.0);
            println!("{p}: {r:?}");
            assert!((r.p / p - 1.0).abs() < 0.08, "{p} {r:?}");
        }
        // Siatka nie psuje tablicy.
        for i in 0..500 {
            let p = 0.01 * 21999.0f64.powf(i as f64 / 499.0);
            let (a, b) = (at_p(p), exact_p(p));
            for (x, y) in [(a.t, b.t), (a.vf, b.vf), (a.vg, b.vg), (a.hf, b.hf), (a.hg, b.hg), (a.sf, b.sf), (a.sg, b.sg), (at_t(b.t).p, b.p)] {
                assert!((x / y - 1.0).abs() < 5e-4, "{p}: {x} {y}");
            }
        }
    }
}
