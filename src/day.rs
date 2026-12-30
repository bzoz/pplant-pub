//! Pora dnia w widoku realistycznym: barwy nieba, slonce, ksiezyc i swiatla miasta wedlug zegara dyzuru.
//! Tylko do ogladania. Poza dyzurem jest zawsze ta sama noc, bo na niej najlepiej swieci reaktor.
//! Dlugosc dnia jest jak w polowie kwietnia: wschod o 6:00, zachod o 19:30.

use crate::shift::Shift;
use bytemuck::{Pod, Zeroable};

type C = [f32; 3];

/// Barwy jednej pory. Zapis jak w plikach obrazow, dopiero shader zamienia go na swiatlo.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tone {
    /// Niebo od gory po horyzont.
    sky: [C; 4],
    /// Chmury: cien u gory i przy horyzoncie, potem strona oswietlona tak samo.
    cloud: [C; 4],
    /// Swiatlo z nieba, juz liniowe: od horyzontu i z gory.
    dome: [C; 2],
    /// Barwa dali w dzien.
    tint: C,
    /// 0 noc, 1 pelny dzien.
    day: f32,
    /// Mgla przy ziemi.
    mist: f32,
}

const NIGHT: Tone = Tone {
    sky: [[0.030, 0.050, 0.105], [0.065, 0.165, 0.235], [0.225, 0.385, 0.395], [0.66, 0.50, 0.38]],
    cloud: [[0.055, 0.085, 0.150], [0.16, 0.26, 0.31], [0.14, 0.24, 0.32], [0.62, 0.52, 0.44]],
    dome: [[0.30, 0.27, 0.24], [0.07, 0.13, 0.19]],
    tint: [1.0; 3],
    day: 0.0,
    mist: 0.0,
};
const NOON: Tone = Tone {
    sky: [[0.10, 0.36, 0.64], [0.24, 0.53, 0.77], [0.50, 0.73, 0.86], [0.78, 0.88, 0.90]],
    cloud: [[0.46, 0.58, 0.72], [0.64, 0.73, 0.80], [0.92, 0.94, 0.95], [0.95, 0.96, 0.96]],
    dome: [[0.90, 0.93, 0.94], [0.52, 0.66, 0.80]],
    tint: [1.0; 3],
    day: 1.0,
    mist: 0.0,
};
/// Pory wedlug godziny; miedzy nimi barwy przechodza jednostajnie.
const TONES: [(f32, Tone); 11] = [
    (4.4, NIGHT),
    (5.3, Tone {
        sky: [[0.045, 0.080, 0.185], [0.115, 0.215, 0.355], [0.40, 0.46, 0.55], [0.92, 0.60, 0.46]],
        cloud: [[0.07, 0.10, 0.19], [0.24, 0.27, 0.38], [0.26, 0.28, 0.42], [0.95, 0.60, 0.48]],
        dome: [[0.42, 0.36, 0.36], [0.12, 0.18, 0.28]],
        tint: [0.80, 0.78, 0.95],
        day: 0.22,
        mist: 0.8,
    }),
    (6.1, Tone {
        sky: [[0.11, 0.21, 0.42], [0.28, 0.42, 0.60], [0.74, 0.66, 0.66], [1.0, 0.74, 0.48]],
        cloud: [[0.20, 0.25, 0.40], [0.50, 0.42, 0.50], [0.62, 0.50, 0.56], [1.0, 0.76, 0.56]],
        dome: [[0.85, 0.66, 0.52], [0.22, 0.32, 0.46]],
        tint: [1.0, 0.84, 0.76],
        day: 0.55,
        mist: 1.0,
    }),
    (7.2, Tone {
        sky: [[0.17, 0.35, 0.58], [0.40, 0.56, 0.70], [0.90, 0.78, 0.66], [1.0, 0.82, 0.56]],
        cloud: [[0.40, 0.45, 0.58], [0.76, 0.62, 0.60], [0.95, 0.86, 0.78], [1.0, 0.90, 0.72]],
        dome: [[0.95, 0.80, 0.62], [0.28, 0.40, 0.54]],
        tint: [1.0, 0.92, 0.78],
        day: 0.80,
        mist: 0.75,
    }),
    (9.5, NOON),
    (16.0, NOON),
    (18.0, Tone {
        sky: [[0.17, 0.31, 0.56], [0.36, 0.48, 0.64], [0.78, 0.70, 0.60], [1.0, 0.80, 0.50]],
        cloud: [[0.34, 0.36, 0.48], [0.62, 0.50, 0.48], [0.92, 0.80, 0.68], [1.0, 0.84, 0.60]],
        dome: [[0.85, 0.68, 0.48], [0.26, 0.36, 0.50]],
        tint: [1.0, 0.86, 0.68],
        day: 0.80,
        mist: 0.10,
    }),
    (19.0, Tone {
        sky: [[0.11, 0.15, 0.36], [0.33, 0.27, 0.47], [0.84, 0.46, 0.38], [1.0, 0.66, 0.28]],
        cloud: [[0.17, 0.15, 0.30], [0.46, 0.24, 0.33], [0.62, 0.32, 0.42], [1.0, 0.60, 0.32]],
        dome: [[0.95, 0.50, 0.28], [0.16, 0.18, 0.34]],
        tint: [1.0, 0.66, 0.58],
        day: 0.50,
        mist: 0.20,
    }),
    (19.6, Tone {
        sky: [[0.07, 0.09, 0.23], [0.19, 0.18, 0.37], [0.58, 0.34, 0.44], [0.98, 0.50, 0.30]],
        cloud: [[0.10, 0.10, 0.22], [0.30, 0.19, 0.32], [0.34, 0.21, 0.36], [0.96, 0.46, 0.36]],
        dome: [[0.55, 0.32, 0.26], [0.10, 0.13, 0.25]],
        tint: [0.90, 0.66, 0.78],
        day: 0.28,
        mist: 0.20,
    }),
    (20.3, Tone {
        sky: [[0.040, 0.060, 0.150], [0.090, 0.145, 0.280], [0.30, 0.32, 0.44], [0.78, 0.46, 0.38]],
        cloud: [[0.06, 0.08, 0.17], [0.19, 0.21, 0.32], [0.18, 0.20, 0.33], [0.72, 0.46, 0.42]],
        dome: [[0.34, 0.28, 0.27], [0.08, 0.13, 0.21]],
        tint: [0.90, 0.80, 1.0],
        day: 0.08,
        mist: 0.10,
    }),
    (21.2, NIGHT),
];

fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn blend(a: C, b: C, k: f32) -> C { std::array::from_fn(|n| mix(a[n], b[n], k)) }
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Tone {
    fn at(hour: f32) -> Self {
        let n = TONES.iter().rposition(|t| t.0 <= hour).unwrap_or(TONES.len() - 1);
        let ((h, a), (next, b)) = (TONES[n], TONES[(n + 1) % TONES.len()]);
        if a == b { return a }
        let k = (hour - h) / (next - h);
        Tone {
            sky: std::array::from_fn(|n| blend(a.sky[n], b.sky[n], k)),
            cloud: std::array::from_fn(|n| blend(a.cloud[n], b.cloud[n], k)),
            dome: std::array::from_fn(|n| blend(a.dome[n], b.dome[n], k)),
            tint: blend(a.tint, b.tint, k),
            day: mix(a.day, b.day, k),
            mist: mix(a.mist, b.mist, k),
        }
    }
}

/// Chwila dyzuru: godzina na zegarze i to, ile pradu chce wtedy miasto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    pub hour: f32,
    /// Zapotrzebowanie jako czesc pelnej mocy.
    pub want: f32,
    /// Ile sekund trwa juz dyzur: od tego zaleza chmury.
    pub gone: f32,
}

/// Wszystko, co o niebie wie shader. Kolejnosc jak na koncu `View` w view.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct Sky {
    /// Niebo od gory po horyzont. w kolejno: gwiazdy, ile chmur ubywa, mgla przy ziemi, dzien 0..1.
    sky: [[f32; 4]; 4],
    /// Chmury. w kolejno: skad na nie pada swiatlo (1 od horyzontu, -1 z gory), przesuniecie w pikselach, jasnosc latarni, od ilu zaczyna sie blask wybuchu.
    cloud: [[f32; 4]; 4],
    /// Swiatlo z nieba; w: czesc okien, w ktorych sie pali, i miekkosc, z jaka sie zapalaja.
    dome: [[f32; 4]; 2],
    /// Barwa dali w dzien; w: 1 na dyzurze.
    tint: [f32; 4],
    /// Slonce i ksiezyc: miejsce w pikselach sceny i kierunek, z ktorego swieca.
    place: [[f32; 4]; 2],
    /// Barwa ich smugi; w: ile widac tarczy.
    beam: [[f32; 4]; 2],
    /// Ich swiatlo na krawedziach i klebach pary; ostatnie to swiatlo rozproszone.
    key: [[f32; 4]; 3],
    /// Skad ono pada: slonce i ksiezyc.
    lean: [f32; 4],
}

/// Miejsce ciala na niebie. `u` od -1 (wschod z lewej) do 1 (zachod z prawej); u gory drugiej liczby jest zenit.
fn track(u: f32, ground: f32) -> [f32; 3] {
    let a = u * std::f32::consts::FRAC_PI_2;
    let low = ground - 96.0;
    [960.0 + 780.0 * a.sin(), low - a.cos() * (1.35 - 0.35 * a.cos()) * (low - 130.0), a.cos()]
}
/// Od -1 do 1 miedzy wschodem i zachodem, poza tym dalej.
fn turn(hour: f32, noon: f32, half: f32) -> f32 {
    ((hour - noon + 36.0).rem_euclid(24.0) - 12.0) / half
}

impl Day {
    pub fn of(s: &Shift, time: f64) -> Self {
        // Dyzur zaczyna sie o 18:00.
        Day { hour: ((18.0 + time / 3600.0) % 24.0) as f32, want: (s.demand(time) / s.full.max(1.0)) as f32, gone: time as f32 }
    }
    /// 0 w nocy, 1 w pelny dzien.
    pub fn bright(&self) -> f32 {
        Tone::at(self.hour).day
    }
    /// Niebo widziane przez okna hali: u gory i przy ziemi.
    pub fn pane(&self) -> [C; 2] {
        let t = Tone::at(self.hour);
        [blend(t.sky[0], t.sky[1], 0.7), blend(t.sky[2], t.sky[3], 0.35)].map(|c| c.map(|v| v * (0.62 + 0.38 * t.day)))
    }
    fn sun(&self) -> f32 { turn(self.hour, 12.75, 6.75) }
    fn moon(&self) -> f32 { turn(self.hour, 23.0, 6.25) }

    /// `ground`: wysokosc gruntu w pikselach sceny.
    pub fn sky(&self, ground: f32) -> Sky {
        let t = Tone::at(self.hour);
        let with = |c: C, w: f32| [c[0], c[1], c[2], w];
        let (sun, moon) = (track(self.sun(), ground), track(self.moon(), ground));
        // Kierunek liczony od srodka elektrowni.
        let aim = |p: [f32; 3]| {
            let d = [p[0] - 960.0, (p[1] - 0.8 * ground).min(-0.12 * ground)];
            let l = d[0].hypot(d[1]);
            [p[0], p[1], d[0] / l, d[1] / l]
        };
        let (from, to) = (aim(sun), aim(moon));
        let up = ease(-0.06, 0.12, sun[2]);
        let warm = 1.0 - ease(0.05, 0.60, sun[2]);
        let gold = blend([1.0, 0.95, 0.86], [1.0, 0.52, 0.22], warm);
        let dark = 1.0 - t.day;
        let shine = ease(0.0, 0.2, moon[2]) * dark * dark;
        // Okna: po zmroku tym wiecej, im wiecej pradu chce miasto.
        let dusk = 1.0 - ease(0.15, 0.62, t.day);
        let city = dusk * mix(0.09, 0.40, ease(0.60, 0.98, self.want));
        let silver = [0.36, 0.45, 0.50];
        Sky {
            sky: [with(t.sky[0], (1.0 - 2.2 * t.day).max(0.0)), with(t.sky[1], 0.05 * t.day), with(t.sky[2], t.mist), with(t.sky[3], t.day)],
            cloud: [with(t.cloud[0], 1.0 - 2.0 * ease(0.55, 0.9, t.day)), with(t.cloud[1], (0.02 * self.gone).rem_euclid(200_000.0)), with(t.cloud[2], 1.0 - ease(0.12, 0.40, t.day)), with(t.cloud[3], 1.0 + 3.0 * t.day)],
            dome: [with(t.dome[0], city), with(t.dome[1], 0.012)],
            tint: with(t.tint, 1.0),
            place: [from, to],
            beam: [with(gold.map(|c| c * 4.0 * up), up), with([0.75, 1.0, 1.15].map(|c| c * 1.5 * shine), shine.max(0.30 * ease(0.0, 0.2, moon[2]) * dark + 0.10 * ease(0.05, 0.3, moon[2])))],
            key: [with(gold.map(|c| c * mix(0.75, 1.35, warm) * up), 0.0), with(silver.map(|c| c * shine), 0.0), with(std::array::from_fn(|n| silver[n] * dark + t.day * (0.30 + 0.6 * t.dome[1][n] + 0.3 * t.dome[0][n])), 0.0)],
            lean: [from[2], from[3], to[2], to[3]].map(|v| 0.875 * v),
        }
    }
}
impl Sky {
    /// Ta sama noc co zawsze: ksiezyc stoi, a w miescie pali sie co piate okno.
    pub fn night() -> Self {
        let with = |c: C, w: f32| [c[0], c[1], c[2], w];
        let silver = [0.36, 0.45, 0.50, 0.0];
        let l = 0.62f32.hypot(0.78);
        Sky {
            sky: [with(NIGHT.sky[0], 1.0), with(NIGHT.sky[1], 0.0), with(NIGHT.sky[2], 0.0), with(NIGHT.sky[3], 0.0)],
            cloud: [with(NIGHT.cloud[0], 1.0), with(NIGHT.cloud[1], 0.0), with(NIGHT.cloud[2], 0.0), with(NIGHT.cloud[3], 1.0)],
            dome: [with(NIGHT.dome[0], 0.20), with(NIGHT.dome[1], 0.0)],
            tint: [1.0, 1.0, 1.0, 0.0],
            place: [[960.0, 1.0e5, 0.0, 1.0], [1500.0, 190.0, 0.62 / l, -0.78 / l]],
            beam: [[0.0; 4], [0.75 * 1.5, 1.0 * 1.5, 1.15 * 1.5, 1.0]],
            key: [[0.0; 4], silver, silver],
            lean: [0.0, 0.0, 0.45, -0.75],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duty(t: f64) -> Day { Day::of(&Shift::new(3, 1000.0), t) }

    /// Zegar nieba idzie razem z zegarem na ekranie.
    #[test]
    fn godzina_zgadza_sie_z_zegarem_dyzuru() {
        for t in [0.0, 3600.0, 21540.0, 28800.0, 50000.0, 86340.0] {
            let h = duty(t).hour;
            assert_eq!(format!("{:02}:{:02}", h as u32, (h.fract() * 60.0 + 0.01) as u32), Shift::clock(t));
        }
    }
    /// Przy czasie 600x klatka to 10 sekund dyzuru. Nic nie moze w niej przeskoczyc, takze o polnocy i na koncu doby.
    #[test]
    fn pory_przechodza_plynnie() {
        let parts = |s: &Sky| {
            // Miejsce na niebie liczy sie tylko wtedy, gdy cialo swieci.
            let key = |n: usize| std::array::from_fn::<f32, 6, _>(|k| s.key[n][k / 2] * s.lean[2 * n + k % 2]);
            let mut v: Vec<f32> = s.sky.iter().chain(&s.dome).chain(&s.beam).chain(&s.key).chain([&s.tint]).flatten().copied().collect();
            for (n, c) in s.cloud.iter().enumerate() { v.extend(&c[..3]); if n != 1 { v.push(c[3]) } }
            v.extend(key(0));
            v.extend(key(1));
            v
        };
        let mut most = 0.0f32;
        for n in 0..8640 {
            let at = |n: usize| { let mut d = duty(10.0 * n as f64); if n == 8640 { d.want = duty(86390.0).want } d.sky(1050.0) };
            let (a, b) = (at(n), at(n + 1));
            for (x, y) in parts(&a).iter().zip(parts(&b)) { most = most.max((x - y).abs()) }
            for k in 0..2 {
                let (p, q) = (a.place[k], b.place[k]);
                if a.beam[k][3] > 0.0 && b.beam[k][3] > 0.0 { assert!((p[0] - q[0]).hypot(p[1] - q[1]) < 2.0, "{n}: {p:?} {q:?}") }
            }
        }
        assert!(most < 0.03, "{most}");
    }
    /// Cztery pory z recenzji roznia sie od siebie, w dzien miasto nie swieci, a w nocy tak.
    #[test]
    fn pory_sie_roznia() {
        let at = |h: f64| duty(((h - 18.0) * 3600.0).rem_euclid(86400.0)).sky(1050.0);
        let four = [2.0, 7.0, 13.0, 19.0].map(at);
        for a in 0..4 {
            for b in 0..a {
                let far: f32 = (0..4).flat_map(|n| (0..3).map(move |k| (n, k))).map(|(n, k)| (four[a].sky[n][k] - four[b].sky[n][k]).abs()).sum();
                assert!(far > 1.0, "{a} {b}: {far}");
            }
        }
        let city = |s: &Sky| (s.dome[0][3], s.cloud[2][3]);
        assert_eq!(city(&four[2]), (0.0, 0.0));
        assert!(city(&four[0]).0 > 0.05 && city(&four[0]).1 == 1.0);
        // Wieczorem swieci sie wiecej niz w srodku nocy, bo miasto chce wiecej pradu.
        assert!(city(&at(20.5)).0 > 1.5 * city(&at(2.0)).0);
    }
    /// Poza dyzurem zostaje noc sprzed tej zmiany.
    #[test]
    fn bez_dyzuru_jest_stara_noc() {
        let s = Sky::night();
        assert_eq!((s.place[1][0], s.place[1][1], s.dome[0][3], s.sky[3][3], s.tint[3]), (1500.0, 190.0, 0.20, 0.0, 0.0));
    }
}
