// Silnik jadrowy statku: te same czesci na schemacie i w widoku realistycznym. Dolaczany za shape.wgsl.
// Materialy: 41 dysza, 42 gaz z dyszy, 43 rdzen z kanalami, 44 beben z borem, 45 ciekly wodor w zbiorniku,
// 46 wirnik pompy albo turbiny, 47 tarcza, 48 reflektor, 49 odlatujacy kawalek, 50 gaz i iskry po wybuchu,
// 51 wodor, ktory ucieka w proznie.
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

// Kawalek rozerwanego silnika, liczony we wlasnym ukladzie, wiec wzor obraca sie razem z nim.
// mat: rodzaj, temperatura [K], ziarno; alt: obrot walca [stopnie], powiekszenie, -, przechyl do swiatla.
// Rodzaje: 0 pret paliwa, 1 beben, 2 poszycie z folia, 3 radiator, 4 rura, 5 tylna sciana, 6 beryl, 7 zastygajaca bryla,
// 8 dziura po odlamku.
fn chunk(i: V, p: vec2f) -> Part {
    var o: Part;
    o.col = vec3f(0.0); o.a = 0.0; o.glow = vec3f(0.0); o.norm = vec2f(0.0);
    let kind = u32(i.mat.y);
    let heat_ = i.mat.z;
    let seed = i.mat.w;
    let axis = i.box_.zw - i.box_.xy;
    let u = axis / max(length(axis), 1.0e-3);
    let side = vec2f(-u.y, u.x);
    let z = fr.zoom * max(i.alt.y, 0.05);
    let size = vec2f(length(axis), i.geo.y) / z;                     // jednostki rysunku
    let q = vec2f(dot(p - i.box_.xy, u), dot(p - i.box_.xy, side)) / z;
    let v = q.y / (size.y * 0.5);
    let l = q + seed * 911.0;
    let grain = hash(floor(l * 0.9));
    if (abs(v) > 1.0 || q.x < 0.0 || q.x > size.x) { return o; }
    // Jak daleko do postrzepionej krawedzi.
    var rim = 0.0;
    var n = vec2f(q.x / size.x * 2.0 - 1.0, v);
    if (kind >= 5u) {
        let far = select(max(abs(n.x), abs(n.y)) * 0.62 + length(n) * 0.38, length(n), kind == 7u);
        let way = n / max(length(n), 1.0e-3);
        let rough = select(0.55 * noise(way * 2.3 + seed * 57.0) + 0.18 * noise(way * 7.0 + seed * 91.0), 0.34 * noise(way * 1.7 + seed * 57.0), kind == 7u);
        rim = (1.0 - rough - far) * min(size.x, size.y) * 0.5;
    } else {
        let bite_ = min(select(9.0, 20.0, kind == 2u || kind == 3u), 0.36 * size.x);
        let cut = vec2f(noise(vec2f(v * 2.4 + seed * 37.0, 1.0)) * 0.75 + 0.25 * noise(vec2f(v * 9.0 + seed * 37.0, 5.0)), noise(vec2f(v * 2.4 + seed * 53.0, 9.0)) * 0.75 + 0.25 * noise(vec2f(v * 9.0 + seed * 37.0, 15.0)));
        // Beben i radiator sa ulamane tylko z jednej strony.
        rim = min(q.x - bite_ * cut.x * select(1.0, 0.0, kind == 1u), size.x - q.x - bite_ * cut.y);
    }
    if (rim < 0.0) { return o; }
    o.a = 1.0;
    let round_ = sqrt(max(1.0 - v * v, 0.0));
    var c = vec3f(0.5);
    var hot = heat_;
    var shine = 1.0;
    if (kind == 0u) {
        // Szesciokatny pret z grafitu: trzy widoczne sciany i kanaly na wodor. W srodku stygnie najdluzej.
        c = vec3f(0.155, 0.160, 0.175) * (0.75 + 0.45 * noise(l * vec2f(0.12, 0.9)) + 0.18 * grain) * select(0.62, select(1.0, 1.45, v < -0.45), v < 0.45);
        if (abs(fract((v + 1.0) * 1.5) - 0.5) < 0.12) { c *= 0.5; }
        hot = heat_ * (1.03 - 0.16 * v * v) * (0.90 + 0.14 * noise(l * 0.14));
        o.norm = side * select(0.8, select(0.0, -0.8, v < -0.45), v < 0.45);
        shine = 1.5;
    } else if (kind == 1u) {
        // Beben: plyta boru z zoltymi pasami na jednej trzeciej obwodu.
        let f = abs(fract((degrees(asin(v)) + i.alt.x) / 360.0) - 0.5) * 360.0;
        c = vec3f(0.60, 0.66, 0.64) * (0.82 + 0.14 * noise(l * vec2f(0.05, 0.9)) + 0.08 * grain);
        if (f < 62.0) { c = vec3f(0.125, 0.115, 0.135) * (0.9 + 0.3 * grain); if (fract((q.x + f * 0.22) / 22.0) < 0.36) { c = vec3f(0.80, 0.58, 0.12); } }
        if (q.x < 7.0) { c = vec3f(0.52, 0.56, 0.60) * select(1.0, 0.5, q.x > 5.8); }
        c *= (0.42 + 0.72 * round_) * mix(0.35, 1.0, smoothstep(0.0, 40.0, rim + 14.0 * noise(l * 0.1)));
        hot = heat_ * mix(1.0, 1.5, exp(-rim / 14.0));
        o.norm = side * v;
    } else if (kind == 2u) {
        // Poszycie: z jednej strony zlota folia, z drugiej blacha.
        let cell = floor(l / vec2f(6.0, 5.0) + 3.0 * noise(l * 0.1));
        if (v * select(1.0, -1.0, i.alt.w > 0.0) < -0.1) { c = vec3f(0.84, 0.60, 0.24) * (0.42 + 0.75 * hash(cell)); if (hash(cell) > 0.88) { c = vec3f(1.0, 0.92, 0.72); } }
        else { c = vec3f(0.55, 0.60, 0.66) * (0.75 + 0.25 * grain); if (abs(fract(q.x / 13.0) - 0.5) < 0.05 && abs(v - 0.5) < 0.2) { c *= 0.5; } }
        c *= mix(0.20, 1.0, smoothstep(0.0, 22.0, rim + 12.0 * noise(l * 0.16) - 5.0));
        hot = heat_ * exp(-rim / 26.0);
        o.norm = side * i.alt.w * 0.9;
    } else if (kind == 3u) {
        let g = fract(q.x / 11.0) * 11.0;
        c = vec3f(0.44, 0.49, 0.56) * (0.80 + 0.15 * noise(l * vec2f(0.4, 0.05)) + 0.08 * grain);
        if (g < 3.0) { c *= select(1.16, 0.78, g >= 2.0); }
        if (abs(abs(v) - 0.02) < 0.02 || abs(v) > 0.97) { c = vec3f(0.24, 0.28, 0.33); }
        if (v > 0.90) { c = vec3f(0.56, 0.60, 0.64) * (1.25 - 6.0 * abs(v - 0.95)); }
        c *= mix(0.16, 1.0, smoothstep(0.0, 70.0, rim + 40.0 * noise(l * 0.05) - 10.0));
        hot = 0.0;
        o.norm = vec2f(-0.3, -0.25) + side * i.alt.w;
    } else if (kind == 4u) {
        c = vec3f(0.56, 0.61, 0.66) * (0.40 + 0.70 * round_) * (0.85 + 0.2 * grain);
        if (rim < 4.0 && abs(v) < 0.78) { c = vec3f(0.05, 0.06, 0.08); }
        if (abs(q.x - 0.5 * size.x) < 3.0) { c *= 1.25; }
        hot = heat_ * exp(-rim / 20.0);
        o.norm = side * v;
    } else if (kind == 5u) {
        // Ta sama zebrowana sciana co w przedziale.
        let s = vec2f(44.0, 38.0);
        let e1 = abs(fract(l.y / s.y + 0.5) - 0.5) * s.y;
        let e2 = abs(fract(l.x / s.x + l.y / s.y * 0.5 + 0.5) - 0.5) * s.x * 0.87;
        let e3 = abs(fract(l.x / s.x - l.y / s.y * 0.5 + 0.5) - 0.5) * s.x * 0.87;
        c = vec3f(0.215, 0.250, 0.300) * (0.85 + 0.25 * grain);
        if (min(e1, min(e2, e3)) < 1.6) { c = vec3f(0.36, 0.41, 0.47); }
        c *= mix(0.25, 1.0, smoothstep(0.0, 16.0, rim + 9.0 * noise(l * 0.12) - 3.0));
        hot = heat_ * exp(-rim / 9.0);
        o.norm = side * i.alt.w * 0.9;
    } else if (kind == 6u) {
        c = vec3f(0.42, 0.47, 0.48) * (0.74 + 0.30 * noise(l * vec2f(0.07, 0.3)) + 0.12 * grain) * select(0.74, 1.12, n.y * 1.3 < n.x * 0.5 - 0.1);
        if (abs(fract(q.y / 17.0 + 0.5) - 0.5) * 17.0 < 2.6) { c = vec3f(0.12, 0.16, 0.20); }
        hot = heat_ * (0.75 + 0.35 * noise(l * 0.07));
        o.norm = n * 0.5;
    } else if (kind == 8u) {
        c = vec3f(0.012, 0.014, 0.022);
        if (rim < 1.6) { c = select(vec3f(0.62, 0.66, 0.72), vec3f(0.16, 0.17, 0.19), dot(n, vec2f(-0.7, -0.7)) > 0.0); }
        hot = 0.0;
    } else {
        // Zastygle paliwo: gruba skorupa, ktora peka i dopoki jest goraca, swieci przez szpary.
        let crust = noise(l * 0.13) * 0.6 + noise(l * 0.31) * 0.4;
        let crack = smoothstep(0.075, 0.0, abs(crust - 0.5));
        c = mix(vec3f(0.115, 0.105, 0.110), vec3f(0.235, 0.215, 0.205), smoothstep(0.35, 0.8, noise(l * 0.22 + 7.0))) * (0.8 + 0.3 * grain) * (1.0 - 0.6 * crack);
        if (dot(n, vec2f(-0.7, -0.7)) > 0.35 && noise(l * 0.4) > 0.66) { c = vec3f(0.42, 0.42, 0.44); }
        hot = heat_ * mix(0.80, 1.04, crack);
        o.norm = n * 0.9;
        shine = 1.7;
    }
    let warm = incandescent(hot);
    o.col = mix(c, warm.rgb, warm.a);
    o.glow = warm.rgb * warm.a * warm.a * shine;
    return o;
}

// Wzor splywajacego paliwa.
fn melt(w: vec2f, ooze: f32) -> f32 {
    return noise(vec2f(w.x * 0.040 - ooze * 0.35, w.y * 0.065)) * 0.65 + noise(vec2f(w.x * 0.11 - ooze * 0.8, w.y * 0.13)) * 0.35;
}

// Iskry: w ukladzie predkosci kazda stoi w miejscu, wiec obraz tylko sie rozciaga. `cell` to odstep iskier [jednostki/s].
fn sparks(d: vec2f, t: f32, cell: f32, reach: f32, quick: f32, size: f32, seed: f32) -> vec4f {
    let base = floor(d / (t * cell));
    var sum = vec4f(0.0);
    for (var n = 0; n < 9; n++) {
        let c = base + vec2f(f32(n % 3) - 1.0, f32(n / 3) - 1.0);
        let h = vec2f(hash(c + seed), hash(c.yx + seed + 47.0));
        let go = (c + 0.1 + 0.8 * h) * cell;
        let fast = length(go);
        let luck = hash(c + seed + 11.0);
        if (luck > exp(-2.2 * fast * fast / (reach * reach)) * 0.85) { continue; }
        let way = go / max(fast, 1.0e-3);
        let e = d - go * t;
        // Szybka iskra zostawia na obrazie kreske.
        let tail = min(min(fast * 0.03, 0.8 * cell * t), 34.0);
        let a = dot(e, way);
        let far = length(vec2f(max(max(a, -tail - a), 0.0), dot(e, vec2f(-way.y, way.x))));
        let own = size * (0.6 + 0.8 * h.y);
        let k = smoothstep(own, own * 0.35, far) * mix(1.0, 0.25, clamp(-a / max(tail, 1.0), 0.0, 1.0));
        let warm = incandescent(pow(4.0e-11 + 1.6e-10 * quick * t * (0.35 + 1.6 * h.x), -0.3333));
        sum += vec4f(warm.rgb * warm.a, warm.a) * k;
    }
    return sum;
}

// Jak `noise`, ale bez szwow. Kompilator liczy ten sam wezel siatki na dwa sposoby i gdy `hash` wypadnie tuz przy zerze,
// z jednej strony wychodzi 0, a z drugiej prawie 1. Tu oba konce znacza to samo. Na gladkim gazie taki szew widac.
fn veil(p: vec2f) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let h = abs(2.0 * vec4f(hash(i), hash(i + vec2f(1.0, 0.0)), hash(i + vec2f(0.0, 1.0)), hash(i + 1.0)) - 1.0);
    return mix(mix(h.x, h.y, u.x), mix(h.z, h.w, u.x), u.y);
}

// Rozgrzany gaz po wybuchu: rozpreza sie w proznie, wiec szybko rzednie, a najszybsze czastki sa na brzegu.
// mat: sekundy od wybuchu, strona rufy razy sila; alt.xy: srodek.
fn cloud(i: V, p: vec2f) -> Part {
    var o: Part;
    o.col = vec3f(0.0); o.a = 0.0; o.glow = vec3f(0.0); o.norm = vec2f(0.0);
    let t = max(i.mat.y, 0.004);
    let d = (p - i.alt.xy) / fr.zoom;
    let way = d / max(length(d), 1.0e-3);
    let age = t + 0.045;
    // Przod statku zaslania tarcza: tam gazu jest malo.
    let aft = smoothstep(-0.95, 0.1, way.x * sign(i.mat.z));
    let force = abs(i.mat.z);
    let w = length(d) / (age * force * mix(1050.0, 2300.0, aft));
    var g = vec3f(0.0);
    if (w < 1.6) {
        let ray = veil(way * 4.0 + 31.0) * 0.45 + veil(way * 11.0 + 7.0) * 0.35 + veil(way * 27.0 + 3.0) * 0.20;
        let lump = veil(d / age * 0.0034 + 13.0) * 0.6 + veil(d / age * 0.0095 + 40.0) * 0.4;
        let dens = exp(-4.2 * w * w) * mix(1.0, 0.25 + 1.7 * ray * ray * 1.6, smoothstep(0.04, 0.35, w)) * mix(1.0, 0.25 + 1.5 * lump, smoothstep(0.05, 0.3, w));
        let fade = exp(-t * 4.4) + 0.10 * exp(-t * 1.3);
        let k = w + 0.75 * t;
        let c = mix(mix(vec3f(1.0, 0.93, 0.78), vec3f(1.0, 0.56, 0.18), smoothstep(0.05, 0.42, k)), mix(vec3f(0.86, 0.30, 0.42), vec3f(0.36, 0.40, 1.0), smoothstep(0.75, 1.3, k)), smoothstep(0.38, 0.85, k));
        g = c * dens * fade * force * mix(5.5, 1.5, smoothstep(0.0, 0.5, w));
    }
    // Trzy roje: szybkie iskry gasna od razu, a najwolniejsze jeszcze dlugo wisza przy wraku.
    var s = sparks(d, t, 52.0, 820.0 * force, 5.0, 2.0, 3.0);
    s += sparks(d, t, 22.0, 300.0 * force, 1.5, 2.2, 71.0);
    if (t > 0.8) { s += sparks(d, t, 6.5, 52.0, 0.30, 1.7, 133.0); }
    let all = g + s.rgb * 1.5;
    o.a = clamp(max(all.r, max(all.g, all.b)), 0.0, 1.0);
    o.col = min(all / max(o.a, 1.0e-3), vec3f(1.0));
    o.glow = all;
    return o;
}

// Wodor z dziurawej albo urwanej rury: w prozni rozchodzi sie wachlarzem po prostych i zaraz rzednie.
// mat: kierunek, sila, zasieg; alt.xy: wylot.
fn plume(i: V, p: vec2f) -> Part {
    var o: Part;
    o.norm = vec2f(0.0);
    let d = (p - i.alt.xy) / fr.zoom;
    let r = length(d);
    let dir = vec2f(cos(i.mat.y), sin(i.mat.y));
    let ang = atan2(cross2(dir, d), dot(dir, d));
    let wide = exp(-ang * ang / (0.34 * 0.34)) + 0.42 * exp(-ang * ang / (0.85 * 0.85));
    let far = log(1.0 + r / 30.0);
    let streak = 0.55 * veil(vec2f(ang * 11.0 + 40.0, far * 2.6 - fr.time * 4.2)) + 0.45 * veil(vec2f(ang * 29.0 + 90.0, far * 5.0 - fr.time * 7.5));
    var k = i.mat.z * wide * (0.18 + 1.25 * streak * streak * 1.5) / (1.0 + pow(r / 85.0, 1.6)) * smoothstep(i.mat.w, 0.45 * i.mat.w, r) * smoothstep(1.9, 1.3, abs(ang)) * smoothstep(0.0, 5.0, r);
    // Bez ostrej granicy tam, gdzie gazu juz prawie nie ma.
    k = k * k / (k + 0.05);
    o.col = mix(vec3f(0.62, 0.78, 0.98), vec3f(0.94, 0.98, 1.0), clamp(k, 0.0, 1.0));
    o.a = clamp(1.1 * k, 0.0, 0.92);
    o.glow = o.col * k * 0.85;
    return o;
}

// Ciekly wodor bez ciagu: baniek jest wiele i kazda warstwa plynie po swojemu, wiec gdy sie zejda, lacza sie, a potem dziela.
// Banka nie wychodzi ze swojej kratki, wiec wystarczy jedna kratka na warstwe (petla po sasiadach kompiluje sie minutami).
// Oddaje odleglosc od brzegu, miejsce na bance (srodek w zerze, brzeg w jedynce) i jej promien.
fn blob(q: vec2f, l: f32, cell: f32, grow: f32, many: f32, seed: f32) -> vec4f {
    var at = q + vec2f(cos(l * 2.1 + 0.6), sin(l * 2.1 + 0.6)) * fr.time * (1.5 + 0.9 * l) + seed + l * 37.0;
    let row = floor(at.y / cell);
    at.x += cell * hash(vec2f(row, seed + l * 7.0));
    let c = vec2f(floor(at.x / cell), row);
    let h = vec3f(hash(c + seed + l * 5.0), hash(c.yx + 19.0 + l * 11.0), hash(c + 53.0 + seed + l * 3.0));
    let r = cell * min(0.46 * grow * sqrt(0.3 + 0.7 * h.x), 0.47);
    let roam = 0.95 * (0.5 * cell - r) * vec2f(sin(fr.time * (0.07 + 0.10 * h.x) + 40.0 * h.y), cos(fr.time * (0.06 + 0.10 * h.y) + 40.0 * h.x));
    let v = at - (c + 0.5) * cell - roam;
    return vec4f(select(1.0e4, length(v) - r, h.z < many), v / max(r, 1.0), r);
}
fn soft(a: f32, b: f32) -> f32 {
    let k = max(10.0 - abs(a - b), 0.0) / 10.0;
    return min(a, b) - k * k * 2.5;
}
fn bubbles(q: vec2f, grow: f32, many: f32, seed: f32) -> vec4f {
    let a = blob(q, 0.0, 190.0, grow, many, seed);
    let b = blob(q, 1.0, 124.0, grow, many, seed);
    let c = blob(q, 2.0, 80.0, grow, many, seed);
    let e = blob(q, 3.0, 50.0, grow, many, seed);
    let f = blob(q, 4.0, 29.0, grow, many, seed);
    var best = a; var d = a.x;
    d = soft(d, b.x); if (b.x < best.x) { best = b; }
    d = soft(d, c.x); if (c.x < best.x) { best = c; }
    d = soft(d, e.x); if (e.x < best.x) { best = e; }
    d = soft(d, f.x); if (f.x < best.x) { best = f; }
    return vec4f(d, best.yzw);
}

fn engine(i: V, p: vec2f, id: u32) -> Part {
    if (id == 55u) { return plume(i, p); }
    if (id == 49u) { return chunk(i, p); }
    if (id == 50u) { return cloud(i, p); }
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
            // Kolektor: pierscien, z ktorego wodor wchodzi w scianke. Ma srednice rury, ktora do niego dochodzi: 16 i 3 scianki.
            let r = length(ring);
            o.col = select(vec3f(0.60, 0.65, 0.70), mix(vec3f(0.10, 0.36, 0.72), vec3f(0.42, 0.72, 0.95), noise(w * 0.35 + vec2f(i.mat.w * 0.3, 0.0))), r < 8.0) * (1.05 - 0.05 * r);
            if (r < 8.0 && i.mat.w == 0.0) { o.col = vec3f(0.07, 0.09, 0.12); }
            o.norm = ring / 11.0 * vec2f(1.0, sign(y)) * smoothstep(8.0, 11.0, r);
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
        // mat: temperatury trzech czesci [K]; alt.x droga gazu, alt.y pekniecia i w calosciach droga stopionego paliwa, alt.w stopiona czesc (0..0,49).
        let cracks = fract(i.alt.y);
        let ooze = floor(i.alt.y) / 64.0;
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
        if (cracks > 0.002) {
            let v = noise(w * vec2f(0.10, 0.05) + 3.0) + 0.5 * noise(w * vec2f(0.31, 0.24));
            if (abs(v - 0.75) < 0.012 + 0.05 * min(cracks * 3.0, 1.0) && hash(floor(w / 26.0) + 5.0) < 0.25 + 2.5 * cracks) { c = vec3f(0.03); g = warm.rgb * 0.6 * step(0.5, grain) * smoothstep(0.0, 0.2, warm.a); }
        }
        let slag = i.alt.w / 0.49;
        if (slag > 0.0) {
            // Stopione paliwo splywa z pradem gazu w strone gardzieli. Zimne stoi w miejscu jako ciemne bryly.
            let v = melt(w, ooze);
            let limit = 0.80 - 0.62 * sqrt(slag) * (0.55 + 0.55 * at.x);
            if (v > limit) {
                let e = smoothstep(limit, limit + 0.12, v);
                let relief = clamp((v - melt(w + 2.5, ooze)) * 5.0, -1.0, 1.0);
                var crust = mix(vec3f(0.115, 0.105, 0.110), vec3f(0.255, 0.235, 0.225), noise(w * 0.11 + 9.0)) * (0.80 + 0.25 * grain) * (0.85 - 0.75 * relief);
                if (noise(w * 0.19) > 0.70 && relief < -0.1) { crust = vec3f(0.44, 0.43, 0.44); }
                crust *= 0.45 + 0.55 * e;
                // Swieci tylko tak, jak kaze temperatura; brzeg stygnie pierwszy.
                let m = incandescent(k * mix(0.80, 1.03, e));
                c = mix(crust, m.rgb, m.a);
                g = m.rgb * m.a * m.a * mix(0.8, 2.6, e);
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
        // Ciekly wodor. mat: ile go zostalo, czy ciag przyciska go do dna, przeplyw; alt.x: po ktorej stronie jest odplyw (1 z prawej),
        // alt.y i alt.z: wielkosc baniek pary i kropel cieczy, tak dobrana, zeby zgadzala sie ilosc wodoru.
        let left = clamp(i.mat.y, 0.0, 1.0);
        let hold = i.mat.z;
        let side = i.alt.x;
        let half = size * 0.5 / z;
        let q = (p - mid) / z;
        // Pod ciagiem lustro stoi w poprzek zbiornika, a bez niego w cieczy plywaja banki pary albo, gdy jest jej malo, krople w parze.
        let sway = (1.0 - hold) * 6.0 * sin(t * 0.8 + q.y * 0.02) + 0.8 * sin(q.y * 0.10 + t * 2.3) + 0.6 * sin(q.y * 0.23 - t * 1.7);
        let plane = q.x * side - (half.x - 2.0 * half.x * left) - sway;
        let loose = smoothstep(1.0, 0.0, hold);
        var d = plane;
        var spot = vec4f(0.0);
        let wall = -sd_box(p, a, b, i.geo.y) / z;
        // Sciany sa zawsze mokre.
        let film = min(5.0, 90.0 * left) * loose;
        if (loose > 0.0) {
            let few = smoothstep(0.42, 0.28, left);
            var ball = 0.0;
            if (few < 1.0) { spot = bubbles(q, i.alt.y, 0.30 + 0.70 * smoothstep(0.0, 0.5, 1.0 - left), 0.0); ball = spot.x; }
            if (few > 0.0) {
                let drop_ = bubbles(q, i.alt.z, 0.30 + 0.70 * smoothstep(0.0, 0.5, left), 300.0);
                ball = mix(ball, -drop_.x, few);
                if (few > 0.5) { spot = drop_; }
            }
            // Slaby ciag najpierw rozdziela banki i krople, a potem ustawia lustro.
            // Dalej od brzegu banki odleglosc skacze miedzy kratkami, wiec tam jest obcieta.
            let much = pow(1.0 - loose, 1.6);
            d = mix(clamp(ball, -4.0, 4.0), clamp(plane, -120.0, 120.0), much);
            // Tam, gdzie ciecz zalala banke, wraca prawdziwa odleglosc, zeby jasny brzeg byl waski.
            if (d > 0.0) { d = select(d / max(much, 0.35), max(d, ball), ball > 0.0); }
            d = max(d, film - wall);
        }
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
            if (d < 2.6) { c = vec3f(0.80, 0.94, 1.0); }
            else if (d < 7.0) { c = mix(c, vec3f(0.62, 0.86, 1.0), 0.35); }
            // Kropla blyszczy od strony swiatla.
            if (left < 0.35 && loose > 0.5 && spot.w > 7.0 && length(spot.yz + vec2f(0.36, 0.42)) < 0.17) { c = vec3f(0.93, 0.98, 1.0); }
            if (baffle) { c *= 0.62; }
            o.col = c;
            return o;
        }
        let fog = noise(w * vec2f(0.03, 0.05) + vec2f(t * 0.10, t * 0.04)) * 0.6 + noise(w * 0.09 - t * 0.12) * 0.4;
        o.col = mix(vec3f(0.055, 0.085, 0.13), vec3f(0.17, 0.25, 0.34), fog) * (0.7 + 0.4 * lit);
        if (baffle) { o.col = vec3f(0.34, 0.39, 0.45); }
        // Banka: jasniejszy sierp przy brzegu i odblask.
        if (left >= 0.35 && loose > 0.7 && spot.w > 5.0) {
            let e = dot(spot.yz, spot.yz);
            let own = smoothstep(0.7, 1.0, loose);
            o.col += vec3f(0.10, 0.19, 0.27) * smoothstep(0.35, 1.0, e) * smoothstep(1.35, 1.0, e) * (0.55 + 0.45 * dot(spot.yz, vec2f(0.6, 0.7))) * own;
            if (length((spot.yz + vec2f(0.42, 0.46)) * vec2f(1.0, 1.35)) < 0.15) { o.col = mix(o.col, vec3f(0.86, 0.95, 1.0), 0.9 * own); }
        }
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
