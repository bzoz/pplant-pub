// Silnik jadrowy statku: te same czesci na schemacie i w widoku realistycznym. Dolaczany za shape.wgsl.
// Materialy: 41 dysza, 42 gaz z dyszy, 43 rdzen z kanalami, 44 beben z borem, 45 ciekly wodor w zbiorniku,
// 46 wirnik pompy albo turbiny, 47 tarcza, 48 reflektor.
struct Part {
    col: vec3f,     // barwa na ekranie, 0..1
    a: f32,         // krycie
    glow: vec3f,    // wlasne swiatlo
    norm: vec2f,    // nachylenie powierzchni
};

const THROAT: f32 = 0.17;
const SKIRT: f32 = 0.56;
// Polowa wysokosci dyszy wzgledem polowy ramki: komora, gardziel i dzwon. To samo w scene_rocket.rs.
fn bell(u: f32) -> f32 {
    if (u < THROAT) { return mix(0.46, 0.10, smoothstep(0.03, THROAT, u)); }
    let w = min((u - THROAT) / (1.0 - THROAT), 1.0);
    let v = w * w * 1.07 / (w + 0.07);
    return 0.10 + 0.83 * (1.75 * v - 0.75 * v * v);
}
// Barwa ciala rozgrzanego do t kelwinow i to, jak mocno swieci.
fn incandescent(t: f32) -> vec4f {
    let k = clamp((t - 750.0) / 2150.0, 0.0, 1.0);
    let c = mix(mix(vec3f(0.62, 0.07, 0.02), vec3f(1.0, 0.36, 0.06), smoothstep(0.05, 0.42, k)), mix(vec3f(1.0, 0.68, 0.26), vec3f(1.0, 0.93, 0.76), smoothstep(0.72, 1.0, k)), smoothstep(0.36, 0.76, k));
    return vec4f(c, smoothstep(0.0, 0.25, k) * (0.25 + 0.75 * k));
}

fn engine(i: V, p: vec2f, id: u32) -> Part {
    var o: Part;
    o.col = i.col.rgb; o.a = 1.0; o.glow = vec3f(0.0); o.norm = vec2f(0.0);
    let a = i.box_.xy;
    let b = i.box_.zw;
    let size = max(b - a, vec2f(1.0));
    let mid = (a + b) * 0.5;
    let z = fr.zoom;
    let t = fr.time;
    let w = (p - fr.org) / z;               // jednostki rysunku
    let at = (p - a) / size;
    let grain = hash(floor(p));

    if (id == 41u) {
        // Scianka dyszy: goraca wykladzina, kanaly z zimnym wodorem i plaszcz, a dalej cienka spodnica z wegla.
        let u = select(at.x, 1.0 - at.x, i.mat.y > 0.5);
        let half = size.y * 0.5;
        let y = p.y - mid.y;
        let h = bell(u) * half;
        let s = (bell(u + 0.004) - bell(u - 0.004)) * half / (0.008 * size.x);
        let d = (abs(y) - h) / sqrt(1.0 + s * s) / z;
        let hot = i.mat.z;
        let side = vec2f(select(-s, s, i.mat.y > 0.5), sign(y)) / sqrt(1.0 + s * s);
        let band = min(abs(u - 0.33), abs(u - 0.45)) * size.x / z;
        let ring = vec2f((u - SKIRT) * size.x / z, abs(y) / z - bell(SKIRT) * half / z - 11.0);
        if (d < 0.0) {
            // W glebi widac druga polowe dzwonu: rurki biegna wzdluz scianki.
            let f = asin(clamp(y / max(h, 1.0), -1.0, 1.0));
            let tube = abs(fract(f * 7.0) - 0.5) * 2.0;
            let near = exp(-max(u - THROAT, 0.0) * 5.0);
            o.col = mix(vec3f(0.085, 0.095, 0.115), vec3f(0.20, 0.215, 0.24), 0.75 * tube) * (0.35 + 0.65 * cos(f)) * mix(1.0, 0.72, smoothstep(SKIRT - 0.02, SKIRT + 0.06, u));
            // Ku krawedzi widac juz czern kosmosu.
            o.col = o.col * (1.0 + hot * near) * mix(1.0, 0.45, smoothstep(0.5, 1.0, u)) + vec3f(0.42, 0.15, 0.06) * hot * near * 0.6;
            o.glow = vec3f(0.85, 0.24, 0.05) * hot * hot * near * 0.22;
            return o;
        }
        if (length(ring) < 11.0) {
            // Kolektor: pierscien, z ktorego wodor wchodzi w scianke.
            let r = length(ring);
            o.col = select(vec3f(0.60, 0.65, 0.70), mix(vec3f(0.10, 0.36, 0.72), vec3f(0.42, 0.72, 0.95), noise(w * 0.35 + vec2f(i.mat.w * 0.3, 0.0))), r < 6.5) * (1.05 - 0.05 * r);
            if (r < 6.5 && i.mat.w == 0.0) { o.col = vec3f(0.07, 0.09, 0.12); }
            o.norm = ring / 11.0 * vec2f(1.0, sign(y)) * smoothstep(6.5, 11.0, r);
            return o;
        }
        if (u > SKIRT) {
            if (d > 4.5) { o.a = 0.0; return o; }
            o.col = vec3f(0.17, 0.165, 0.175) * (0.8 + 0.35 * noise(w * vec2f(0.5, 0.1)) + 0.15 * grain);
            let warm = incandescent(500.0 + 1250.0 * hot * (1.25 - u) * 1.6);
            o.col = mix(o.col, warm.rgb, warm.a * 0.9);
            o.glow = warm.rgb * warm.a * 0.8;
            o.norm = side;
            return o;
        }
        if (d > 11.0) {
            if (d < 16.5 && band < 4.0) { o.col = vec3f(0.62, 0.67, 0.72) * (0.8 + 0.2 * grain); o.norm = side; return o; }
            o.a = 0.0;
            return o;
        }
        if (d < 2.4) {
            let warm = incandescent(500.0 + 900.0 * hot);
            o.col = mix(vec3f(0.62, 0.38, 0.24), warm.rgb, 0.7 * hot);
            o.glow = warm.rgb * warm.a * 0.35;
            return o;
        }
        if (d < 8.0) {
            // Wodor plynie od kolektora w strone rdzenia.
            let run = noise(vec2f(w.x * 0.16 + i.mat.w * select(1.0, -1.0, i.mat.y > 0.5), d * 0.5));
            o.col = select(vec3f(0.07, 0.10, 0.14), mix(vec3f(0.10, 0.34, 0.72), vec3f(0.55, 0.82, 1.0), smoothstep(0.35, 0.8, run)), i.mat.w > 0.0) * (1.1 - 0.12 * abs(d - 5.2));
            return o;
        }
        o.col = vec3f(0.56, 0.61, 0.66) * (0.78 + 0.18 * noise(w * vec2f(0.4, 0.05)) + 0.10 * grain);
        o.norm = side;
        return o;
    }

    if (id == 42u) {
        // Gaz: w komorze bialy od zaru, w dzwonie rozpreza sie i stygnie, a za wylotem rozchodzi sie szeroko w prozni.
        // col: polowa wysokosci dyszy; alt.x i alt.y: jej poczatek i koniec; mat: przeplyw, temperatura [K], droga.
        let half = i.col.r;
        let long_ = abs(i.alt.y - i.alt.x);
        let u = (p.x - i.alt.x) / (i.alt.y - i.alt.x);
        let y = p.y - mid.y;
        let much = i.mat.y;
        let far = max(u - 1.0, 0.0);
        let open = 0.40 + 0.60 * smoothstep(0.02, 0.6, much);
        var r = bell(clamp(u, 0.0, 1.0));
        if (u > 1.0) { r = 0.93 + 0.83 * open * (far + 0.35 * far * far); }
        let v = y / (half * r);
        if (abs(v) > 1.0 && u <= 1.0) { o.a = 0.0; return o; }
        let thin = pow(0.10 / max(r, 0.10), 2.0);                 // gestosc wzgledem gardzieli
        let cool = pow(thin, 0.30);                               // rozprezony gaz stygnie
        let shape = mix(1.0 - 0.35 * v * v * smoothstep(THROAT, 0.6, u), exp(-2.6 * v * v), smoothstep(0.0, 0.5, far)) * exp(-far * 1.5);
        // Smugi ida wzdluz linii pradu.
        let run = log(1.0 + max(u, 0.0) * 3.0) * 4.2 - i.mat.w;
        let streak = 0.60 * noise(vec2f(run * 2.2, v * 9.0 + 31.0)) + 0.40 * noise(vec2f(run * 5.0, v * 23.0 + 5.0));
        let hot = clamp(i.mat.z / 2700.0, 0.0, 1.15);
        let chamber = incandescent(i.mat.z * mix(1.0, 0.80, smoothstep(0.05, 0.30, u)));
        // Dalej swieca juz tylko atomy, ktore lacza sie z powrotem w czasteczki.
        let tint = mix(vec3f(1.0, 0.60, 0.42), mix(vec3f(0.94, 0.42, 0.72), vec3f(0.42, 0.48, 1.0), smoothstep(0.9, 2.0, u)), smoothstep(0.16, 0.85, u));
        let c = mix(tint, chamber.rgb, smoothstep(0.40, 0.10, u));
        let press = 0.35 + 0.65 * sqrt(clamp(much, 0.0, 1.2));
        var k = shape * press * mix(cool, 1.0, smoothstep(0.32, 0.12, u)) * (0.62 + 0.75 * streak * smoothstep(0.1, 0.5, u) + 0.35 * smoothstep(0.3, 0.1, u));
        // Tuz za krawedzia dyszy brzeg strumienia jest ostry, a dalej sie rozmywa.
        // Na koncu ramki gasnie do zera, zeby nie bylo widac jej brzegu.
        let last = select(p.x - a.x, b.x - p.x, i.alt.y > i.alt.x);
        let brim = smoothstep(1.0 + 0.5 * smoothstep(0.0, 0.7, far), mix(0.96, 0.6, smoothstep(0.0, 0.5, far)), abs(v))
            * smoothstep(0.0, 0.45 * long_, last) * smoothstep(1.0, 0.75, abs(y) / (size.y * 0.5));
        k *= mix(1.0, brim, step(1.0, u));
        k *= smoothstep(0.12, 0.75, hot) * smoothstep(0.0, 0.03, much);
        // Brzeg strumienia w dzwonie jest gesciejszy: gaz slizga sie po sciance.
        k += 0.16 * much * hot * smoothstep(0.80, 0.98, abs(v)) * smoothstep(0.25, 0.6, u) * smoothstep(0.35, 0.0, far) * mix(1.0, brim, step(1.0, u));
        // Chlodny wodor przy dochladzaniu to tylko blada mgielka.
        let mist = mix(1.0, brim, step(1.0, u)) * smoothstep(0.0, 0.05, much) * (1.0 - smoothstep(0.35, 0.8, hot)) * shape * (0.10 + 0.28 * streak) * pow(thin, 0.18);
        o.col = mix(c, vec3f(0.62, 0.74, 0.90), mist / max(k + mist, 1.0e-4));
        o.a = clamp(k + mist, 0.0, 1.0);
        o.glow = c * k * mix(1.0, 0.75, smoothstep(0.30, 0.08, u)) * hot + vec3f(0.30, 0.38, 0.52) * mist * 0.6;
        return o;
    }

    if (id == 43u) {
        // Grafitowe prety paliwowe leza wzdluz osi, a wodor plynie w kanalach na prawo i grzeje sie po drodze.
        // mat: temperatury trzech czesci [K]; alt.x droga gazu, alt.y pekniecia, alt.w stopiona czesc (0..0,49).
        let n = max(round(size.y / z / 21.0), 1.0);
        let row = at.y * n;
        let q = fract(row);
        let x = at.x * 3.0 - 0.5;
        var k = select(mix(i.mat.y, i.mat.z, x), mix(i.mat.z, i.mat.w, x - 1.0), x > 1.0);
        k = clamp(k, 20.0, 3400.0) * (0.97 + 0.05 * noise(vec2f(w.x * 0.06, floor(row) * 7.0 + t * 0.4)));
        let warm = incandescent(k);
        var c = vec3f(0.145, 0.150, 0.165) * (0.75 + 0.45 * noise(w * vec2f(0.12, 0.9)) + 0.15 * grain);
        // Zlacza odcinkow paliwa.
        if (fract(w.x / 36.0 + 0.37 * floor(row)) < 0.03) { c *= 0.6; }
        c = mix(c, warm.rgb, warm.a);
        var g = warm.rgb * warm.a * warm.a * 0.32;
        // Trzy kanaly w kazdym precie; plynace zageszczenia pokazuja kierunek.
        let lane = fract(q * 3.0);
        if (abs(lane - 0.5) < 0.17) {
            let bead = smoothstep(0.52, 0.78, noise(vec2f(w.x * 0.11 - i.alt.x * 1.1, floor(row * 3.0) * 5.3)));
            let gas = incandescent(k * 0.93);
            let cold = mix(vec3f(0.05, 0.06, 0.08), vec3f(0.42, 0.66, 0.92), bead * step(0.001, i.alt.x));
            c = mix(cold, mix(gas.rgb * 0.62, vec3f(1.0, 0.95, 0.82), bead), warm.a);
            g = mix(vec3f(0.0), gas.rgb * (0.1 + 0.8 * bead) * warm.a, warm.a);
        }
        if (q < 0.06 || q > 0.94) { c *= 0.35; g *= 0.25; }
        // Pekniecia idace w poprzek pretow.
        if (i.alt.y > 0.002) {
            let v = noise(w * vec2f(0.10, 0.05) + 3.0) + 0.5 * noise(w * vec2f(0.31, 0.24));
            if (abs(v - 0.75) < 0.012 + 0.05 * min(i.alt.y * 3.0, 1.0) && hash(floor(w / 26.0) + 5.0) < 0.25 + 2.5 * i.alt.y) { c = vec3f(0.03); g = warm.rgb * 0.6 * step(0.5, grain); }
        }
        let slag = i.alt.w / 0.49;
        if (slag > 0.0) {
            // Stopione paliwo splywa z pradem gazu w strone gardzieli.
            let v = noise(vec2f(w.x * 0.040 - t * 0.35, w.y * 0.065)) * 0.65 + noise(vec2f(w.x * 0.11 - t * 0.8, w.y * 0.13)) * 0.35;
            let limit = 0.80 - 0.62 * sqrt(slag) * (0.55 + 0.55 * at.x);
            if (v > limit) {
                let m = incandescent(2750.0);
                let e = smoothstep(limit, limit + 0.12, v);
                c = mix(vec3f(0.35, 0.07, 0.02), m.rgb, e); g = mix(vec3f(0.8, 0.14, 0.02), m.rgb * 2.6, e);
            }
        }
        o.col = c; o.glow = g;
        return o;
    }

    if (id == 44u) {
        // Beben: lezacy walec z berylu z plyta boru na jednej trzeciej obwodu. mat: kat [stopnie], strona rdzenia (1 na dole), zaciety.
        let s = clamp((p.y - mid.y) / (size.y * 0.5), -1.0, 1.0) * i.mat.z;
        let f = degrees(acos(s));                                  // 0 patrzy na rdzen, 180 od rdzenia
        let e = abs(f - i.mat.y);
        let round_ = sqrt(max(1.0 - s * s, 0.0));
        var c = vec3f(0.60, 0.66, 0.64) * (0.85 + 0.12 * noise(w * vec2f(0.05, 0.9)) + 0.08 * grain);
        if (e < 62.0) {
            c = vec3f(0.125, 0.115, 0.135) * (0.9 + 0.3 * grain);
            // Zolte pasy na borze, zeby obrot rzucal sie w oczy.
            if (fract((w.x + f * 0.22) / 22.0) < 0.36) { c = vec3f(0.80, 0.58, 0.12); }
        } else if (e < 67.0) { c = vec3f(0.30, 0.32, 0.33); }
        c *= 0.42 + 0.72 * round_;
        let end = min(p.x - a.x, b.x - p.x) / z;
        if (end < 7.0) { c = select(vec3f(0.52, 0.56, 0.60), vec3f(0.85, 0.22, 0.16), i.mat.w > 0.5) * (0.42 + 0.72 * round_); if (end > 5.8) { c *= 0.5; } }
        o.col = c;
        o.norm = vec2f(0.0, (p.y - mid.y) / (size.y * 0.5));
        return o;
    }

    if (id == 45u) {
        // Ciekly wodor. mat: ile go zostalo, czy ciag przyciska go do dna, przeplyw; alt.x: po ktorej stronie jest odplyw (1 z prawej).
        let left = clamp(i.mat.y, 0.0, 1.0);
        let hold = i.mat.z;
        let side = i.alt.x;
        let half = size * 0.5 / z;
        let q = (p - mid) / z;
        // Pod ciagiem lustro stoi w poprzek zbiornika, a bez niego w srodku plywa pecherz pary.
        let sway = (1.0 - hold) * 6.0 * sin(t * 0.8 + q.y * 0.02) + 0.8 * sin(q.y * 0.10 + t * 2.3) + 0.6 * sin(q.y * 0.23 - t * 1.7);
        let plane = q.x * side - (half.x - 2.0 * half.x * left) - sway;
        let ax = half * sqrt(max(1.0 - left, 0.0)) * vec2f(1.0, 1.0) * (1.0 + 0.03 * vec2f(sin(t * 0.6), sin(t * 0.6 + 2.0)));
        let ball = (length(q / max(ax, vec2f(1.0))) - 1.0) * min(ax.x, ax.y);
        let d = mix(ball, plane, smoothstep(0.0, 1.0, hold));
        let lit = 0.72 + 0.28 * smoothstep(half.y, -half.y, q.y);
        // Przegrody tlumiace kolysanie.
        let ring = abs(abs(fract(q.x / 88.0) - 0.5) * 88.0 - 44.0);
        let baffle = ring < 1.4 && abs(q.y) > half.y - 26.0;
        if (d > 0.0 && left > 0.0) {
            let n = noise(w * vec2f(0.022, 0.040) + vec2f(t * 0.05, -t * 0.03)) * 0.6 + noise(w * vec2f(0.07, 0.11) - vec2f(side * i.mat.w * 0.5, t * 0.05)) * 0.4;
            var c = mix(vec3f(0.15, 0.41, 0.72), vec3f(0.25, 0.55, 0.85), smoothstep(0.1, 0.9, n)) * lit;
            // Wodor stale lekko wrze przy scianach.
            let cell = floor(w / 5.0 + vec2f(side * t * 3.0 * hold, 0.0));
            if (hash(cell) > 0.985 && length(fract(w / 5.0 + vec2f(side * t * 3.0 * hold, 0.0)) - 0.5) < 0.34) { c = vec3f(0.80, 0.93, 1.0); }
            if (d < 3.2) { c = vec3f(0.80, 0.94, 1.0); }
            else if (d < 9.0) { c = mix(c, vec3f(0.62, 0.86, 1.0), 0.35); }
            if (baffle) { c *= 0.62; }
            o.col = c;
            return o;
        }
        let fog = noise(w * vec2f(0.03, 0.05) + vec2f(t * 0.10, t * 0.04)) * 0.6 + noise(w * 0.09 - t * 0.12) * 0.4;
        o.col = mix(vec3f(0.055, 0.085, 0.13), vec3f(0.17, 0.25, 0.34), fog) * (0.7 + 0.4 * lit);
        if (baffle) { o.col = vec3f(0.34, 0.39, 0.45); }
        return o;
    }

    if (id == 46u) {
        // Wirnik od czola. mat: kat, 0 pompa albo 1 turbina, ile w nim cieczy lub gazu.
        let r = i.geo.y;
        let v = p - a;
        let l = length(v) / r;
        let ang = atan2(v.y, v.x) / 6.2831853;
        let gas = i.mat.z > 0.5;
        let blade = fract((ang - i.mat.y) * select(6.0, 18.0, gas) + l * select(0.75, 0.25, gas));
        var c = select(vec3f(0.07, 0.10, 0.14), select(mix(vec3f(0.10, 0.36, 0.74), vec3f(0.42, 0.72, 0.98), noise(v * 0.25 + t)), mix(vec3f(0.42, 0.50, 0.60), vec3f(0.72, 0.80, 0.88), noise(v * 0.25 + t)), gas), i.mat.w > 0.05);
        if (l > select(0.30, 0.52, gas) && l < 0.94 && blade < select(0.30, 0.55, gas)) { c = select(vec3f(0.72, 0.78, 0.84), vec3f(0.80, 0.64, 0.42), gas) * (0.55 + 1.1 * blade); }
        if (l < select(0.30, 0.52, gas)) { c = select(vec3f(0.60, 0.65, 0.70), vec3f(0.52, 0.42, 0.32), gas) * (1.15 - 0.9 * l); }
        if (l < 0.14) { c = vec3f(0.86, 0.88, 0.90); }
        o.col = c;
        return o;
    }

    if (id == 47u) {
        // Tarcza: na przemian ciezki wolfram na promieniowanie gamma i lekki wodorek litu na neutrony.
        let layer = at.x * 5.0;
        let k = u32(layer);
        let edge = fract(layer);
        o.col = select(vec3f(0.66, 0.68, 0.62), vec3f(0.27, 0.28, 0.32), k == 0u || k == 2u || k == 4u) * (0.82 + 0.22 * noise(w * vec2f(0.7, 0.05)) + 0.10 * grain);
        if (edge < 0.07) { o.col *= 0.45; }
        let bolt = abs(fract(w.y / 46.0) - 0.5) * 46.0;
        if (bolt < 2.0 && (at.x < 0.16 || at.x > 0.84)) { o.col = vec3f(0.62, 0.66, 0.70); }
        let y = min(p.y - a.y, b.y - p.y) / z;
        if (y < 6.0) { o.col = vec3f(0.50, 0.54, 0.58) * (0.85 + 0.2 * grain); o.norm = vec2f(0.0, sign(p.y - mid.y)); }
        return o;
    }

    // 48: beryl z kanalami, ktorymi plynie wodor. mat: temperatura [K], droga gazu.
    let block_ = vec2f(fract(w.x / 45.0), fract((w.y - mid.y) / 37.0));
    o.col = vec3f(0.40, 0.45, 0.46) * (0.80 + 0.22 * noise(w * vec2f(0.05, 0.4)) + 0.10 * grain);
    if (block_.x < 0.025 || block_.y < 0.03) { o.col *= 0.55; }
    let warm = incandescent(i.mat.y + 100.0);
    o.col = mix(o.col, warm.rgb, warm.a * 0.6);
    o.glow = warm.rgb * warm.a * 0.3;
    if (abs(block_.y - 0.52) < 0.075) {
        let bead = smoothstep(0.5, 0.75, noise(vec2f(w.x * 0.10 + i.mat.z * 0.9, floor((w.y - mid.y) / 37.0) * 4.1)));
        o.col = mix(vec3f(0.09, 0.12, 0.16), vec3f(0.50, 0.74, 0.95), bead * step(0.001, i.mat.z));
    }
    return o;
}
