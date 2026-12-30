//! Prosty mikser: petle o plynnej glosnosci i dzwieki jednorazowe.
//! Uzywa go i karta dzwiekowa, i nagrywarka filmow.

pub const SR: u32 = 48_000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Snd {
    Boom,
    Crack,
    Groan,
    Debris,
    Click,
    Tick,
}
pub const LOOPS: usize = 4;
pub const BOIL: usize = 0;
pub const HUM: usize = 1;
pub const STEAM: usize = 2;
pub const ALARM: usize = 3;

struct Voice {
    snd: usize,
    pos: f32,
    vol: f32,
    rate: f32,
}

pub struct Mixer {
    shots: Vec<Vec<f32>>,
    loops: Vec<Vec<f32>>,
    voices: Vec<Voice>,
    pos: [usize; LOOPS],
    vol: [f32; LOOPS],
    pub target: [f32; LOOPS],
}

/// Format jest zawsze taki sam: Vorbis, 48 kHz, mono.
fn ogg(bytes: &[u8]) -> Vec<f32> {
    let mut r = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(bytes)).expect("ogg");
    assert!(r.ident_hdr.audio_sample_rate == SR && r.ident_hdr.audio_channels == 1, "dzwiek ma byc 48 kHz mono");
    let mut out = vec![];
    while let Some(p) = r.read_dec_packet_itl().expect("ogg") {
        out.extend(p.iter().map(|&v| v as f32 / 32768.0));
    }
    // Ostatni blok bywa dopelniony cisza: prawdziwa dlugosc zapisano w pliku.
    if let Some(n) = r.get_last_absgp() { out.truncate(n as usize) }
    out
}

/// Kompresja przesuwa probki o wlos, wiec koniec petli dociagamy do poczatku na ostatnich 10 ms.
fn seamless(mut l: Vec<f32>) -> Vec<f32> {
    let (n, fade) = (l.len(), SR as usize / 100);
    let gap = l[0] - l[n - 1];
    for i in 0..fade { l[n - 1 - i] += gap * (1.0 - i as f32 / fade as f32) }
    l
}

macro_rules! snd {
    ($n:literal) => {
        ogg(include_bytes!(concat!(env!("DZWIEKI"), "/", $n, ".ogg")))
    };
}

impl Mixer {
    pub fn new() -> Self {
        Mixer {
            shots: vec![
                snd!("wybuch"), snd!("pekniecie"), snd!("jek_stali"), snd!("odlamki"), snd!("przycisk"),
                snd!("geiger"),
            ],
            loops: [snd!("wrzenie"), snd!("reaktor"), snd!("para"), snd!("alarm")].map(seamless).into(),
            voices: Vec::new(),
            pos: [0; LOOPS],
            vol: [0.0; LOOPS],
            target: [0.0; LOOPS],
        }
    }

    pub fn play(&mut self, s: Snd, vol: f32, rate: f32) {
        if self.voices.len() < 48 {
            self.voices.push(Voice { snd: s as usize, pos: 0.0, vol, rate });
        }
    }

    pub fn sample(&mut self) -> f32 {
        let mut out = 0.0;
        for k in 0..LOOPS {
            self.vol[k] += (self.target[k] - self.vol[k]) * 0.0002;
            let l = &self.loops[k];
            if !l.is_empty() {
                out += l[self.pos[k]] * self.vol[k];
                self.pos[k] = (self.pos[k] + 1) % l.len();
            }
        }
        let shots = &self.shots;
        self.voices.retain_mut(|v| {
            let s = &shots[v.snd];
            let i = v.pos as usize;
            if i + 1 >= s.len() {
                return false;
            }
            let f = v.pos.fract();
            out += (s[i] * (1.0 - f) + s[i + 1] * f) * v.vol;
            v.pos += v.rate;
            true
        });
        // Miekki ogranicznik zamiast trzaskow przy wybuchu.
        (out * 0.9).tanh()
    }
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dzwieki_slychac_i_petle_nie_trzaskaja() {
        let m = Mixer::new();
        for s in m.shots.iter().chain(&m.loops) {
            let top = s.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            assert!(s.len() > SR as usize / 3 && top > 0.05, "{} probek, szczyt {top}", s.len());
        }
        for l in &m.loops {
            // Nagrania maja wielokrotnosc 50 ms: dekoder nie zostawil ciszy na koncu.
            assert_eq!(l.len() % 2400, 0);
            // Skok na szwie nie wiekszy niz zwykly skok w srodku nagrania.
            let most = l.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
            assert!((l[0] - l[l.len() - 1]).abs() <= most * 1.1, "szew petli");
        }
    }
}
