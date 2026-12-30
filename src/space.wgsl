// Tlo dla napedu statku kosmicznego: gwiazdy, Droga Mleczna, Mars i Fobos. Dolaczany do compose.wgsl.
// Wszystko w pikselach sceny. Slonce swieci z lewej z gory i troche od strony widza.

const SUN: vec3f = vec3f(-0.660, 0.415, 0.626);     // w prawo, w gore, do widza
const MARS: vec3f = vec3f(500.0, 1092.0, 505.0);    // srodek i promien
const POLE: vec3f = vec3f(-0.259, 0.9573, 0.128);    // polnoc na obrazie

const NIGHT: vec3f = vec3f(0.0008, 0.0007, 0.0011);

fn hash3(p: vec3f) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}
// Szum w przestrzeni razem z nachyleniem: x wartosc, yzw pochodna.
fn grain(x: vec3f) -> vec4f {
    let i = floor(x);
    let f = x - i;
    let u = f * f * (3.0 - 2.0 * f);
    let d = 6.0 * f * (1.0 - f);
    let a = hash3(i); let b = hash3(i + vec3f(1.0, 0.0, 0.0));
    let c = hash3(i + vec3f(0.0, 1.0, 0.0)); let e = hash3(i + vec3f(1.0, 1.0, 0.0));
    let g = hash3(i + vec3f(0.0, 0.0, 1.0)); let h = hash3(i + vec3f(1.0, 0.0, 1.0));
    let k = hash3(i + vec3f(0.0, 1.0, 1.0)); let l = hash3(i + 1.0);
    let k1 = b - a; let k2 = c - a; let k3 = g - a;
    let k4 = a - b - c + e; let k5 = a - c - g + k; let k6 = a - b - g + h;
    let k7 = b + c + g - a - e - h - k + l;
    return vec4f(a + k1 * u.x + k2 * u.y + k3 * u.z + k4 * u.x * u.y + k5 * u.y * u.z + k6 * u.z * u.x + k7 * u.x * u.y * u.z,
        d * vec3f(k1 + k4 * u.y + k6 * u.z + k7 * u.y * u.z, k2 + k5 * u.z + k4 * u.x + k7 * u.z * u.x, k3 + k6 * u.x + k5 * u.y + k7 * u.x * u.y));
}
// Gladki szum nieba. Liczby calkowite, zeby sasiednie kratki zawsze widzialy w rogu to samo.
fn knot(x: i32, y: i32) -> f32 {
    var h = (u32(x) * 0x9E3779B1u) ^ (u32(y) * 0x85EBCA77u);
    h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
    h = (h ^ (h >> 12u)) * 0x297A2D39u;
    return f32(h >> 8u) / 16777216.0;
}
fn mist(p: vec2f) -> f32 {
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let i = vec2i(floor(p));
    return mix(mix(knot(i.x, i.y), knot(i.x + 1, i.y), u.x), mix(knot(i.x, i.y + 1), knot(i.x + 1, i.y + 1), u.x), u.y);
}
fn clouds(at: vec2f, n: i32) -> f32 {
    var p = at;
    var sum = 0.0; var k = 0.5; var all = 0.0;
    for (var i = 0; i < n; i++) {
        sum += k * mist(p); all += k; k *= 0.5;
        p = vec2f(p.x * 1.7 - p.y * 1.2 + 13.7, p.x * 1.2 + p.y * 1.7 + 5.1);
    }
    return sum / all;
}
fn sq(v: f32) -> f32 { return v * v; }
fn globe(lon: f32, lat: f32) -> vec3f { return vec3f(sin(lon) * cos(lat), sin(lat), cos(lon) * cos(lat)); }

// Kratery: w kazdej kostce siatki jeden dolek z obwalowaniem. Zwraca nachylenie i glebokosc.
fn craters(q: vec3f, scale: f32, thin: f32) -> vec4f {
    let p = q * scale;
    let c0 = floor(p - 0.5);
    var o = vec4f(0.0);
    for (var k = 0; k < 8; k++) {
        let c = c0 + vec3f(f32(k & 1), f32((k >> 1) & 1), f32(k >> 2));
        let h = hash3(c + scale);
        if (h < thin) { continue; }
        let r = 0.10 + 0.34 * sq(sq(hash3(c + 31.0 + scale)));
        let v = p - c - 0.5 - 0.30 * (vec3f(hash3(c + 5.0), hash3(c + 11.0), hash3(c + 17.0)) - 0.5);
        let l = length(v);
        let d = l / r;
        if (d < 1.0) { o += vec4f(-smoothstep(1.0, 0.7, d), v / max(l, 1.0e-4) * 2.4 * d * smoothstep(1.0, 0.85, d)); }
        else if (d < 1.6) { o -= vec4f(0.0, v / l * sq(1.6 - d) * 2.4); }
    }
    return o;
}

fn mars(n: vec3f, p: vec2i) -> vec3f {
    // Uklad planety: obrot raz na trzy kwadranse. Na poczatku widac Tharsis i Valles Marineris.
    let east = normalize(vec3f(POLE.y, -POLE.x, 0.0));
    let front = cross(east, POLE);
    let turn = -1.55 - view.time * 0.0023;
    let spin = vec2f(cos(turn), sin(turn));
    let nb = vec3f(dot(n, east), dot(n, POLE), dot(n, front));
    let sb = vec3f(dot(SUN, east), dot(SUN, POLE), dot(SUN, front));
    let q = vec3f(nb.x * spin.x + nb.z * spin.y, nb.y, nb.z * spin.x - nb.x * spin.y);
    let sun = vec3f(sb.x * spin.x + sb.z * spin.y, sb.y, sb.z * spin.x - sb.x * spin.y);
    let day = dot(q, sun);
    // Jak nisko nad skrajem tarczy patrzymy.
    let slant = 1.0 - n.z;
    if (day < -0.13) { return NIGHT; }

    let o1 = grain(q * 2.3 + 4.0);
    let o2 = grain(q * 4.9 + 9.0 + o1.yzw * 0.35);
    let o3 = grain(q * 10.3 + 2.0 + o2.yzw * 0.25);
    let o4 = grain(q * 22.0 + 7.0 + o3.yzw * 0.20);
    let o5 = grain(q * 47.0 + 1.0);
    let o6 = grain(q * 98.0 + 5.0);
    // Pyl ukladaja wiatry, wiec plamy ciagna sie wzdluz rownoleznikow.
    let wind = grain(q * vec3f(9.0, 34.0, 9.0) + o2.x * 3.0);
    let rough = o1.x * 0.36 + o2.x * 0.27 + o3.x * 0.16 + o4.x * 0.11 + o5.x * 0.06 + wind.x * 0.04;
    let lat = asin(clamp(q.y, -1.0, 1.0));
    let lon = atan2(q.x, q.z);

    // Tharsis: jasna, wysoka wyzyna; poludnie ciemne i pelne kraterow, polnoc gladka.
    let rise = smoothstep(0.75, 0.15, distance(q, globe(-1.90, 0.05)));
    let maria = rough + 0.17 * exp(-sq((lat + 0.42) / 0.20)) + 0.13 * exp(-sq((lat - 0.72) / 0.16)) - 0.16 * rise - 0.06;
    let dark = smoothstep(0.50, 0.585, maria);
    let dust = smoothstep(0.32, 0.68, o2.x * 0.35 + o3.x * 0.25 + wind.x * 0.25 + o5.x * 0.15);
    var alb = mix(vec3f(0.60, 0.355, 0.225), vec3f(0.83, 0.575, 0.395), bands(dust, 5.0, p));
    alb = mix(alb, mix(vec3f(0.27, 0.185, 0.160), vec3f(0.43, 0.275, 0.205), o4.x * 0.6 + wind.x * 0.4), bands(dark, 5.0, p) * 0.90);
    alb *= 0.80 + 0.22 * o5.x + 0.18 * o6.x;
    var tilt = (o3.yzw * 0.5 + o4.yzw * 0.45 + o5.yzw * 0.5 + o6.yzw * 0.35) * (0.12 + 0.13 * smoothstep(0.2, -0.3, lat));

    let old = smoothstep(0.25, -0.15, lat + 0.25 * (o1.x - 0.5)) * (1.0 - rise);
    let pits = craters(q, 9.0, 0.30) * old + craters(q, 24.0, 0.25) * (0.25 + 0.75 * old);
    tilt += pits.yzw * 0.42;
    alb *= 1.0 + 0.16 * clamp(pits.x, -1.0, 0.0);

    // Wulkany: trzy na Tharsis w jednym rzedzie i dalej wielki Olympus.
    var peaks = array<vec4f, 4>(vec4f(globe(-1.823, 0.196), 0.066), vec4f(globe(-1.972, 0.014), 0.060), vec4f(globe(-2.103, -0.145), 0.070), vec4f(globe(-2.336, 0.325), 0.120));
    for (var k = 0; k < 4; k++) {
        let v = q - peaks[k].xyz;
        let l = length(v);
        let d = l / peaks[k].w;
        if (d < 1.25) {
            let bowl = smoothstep(0.23, 0.17, d);
            alb = mix(alb, vec3f(0.70, 0.40, 0.25) * (0.85 + 0.35 * o5.x), smoothstep(1.25, 0.3, d) * 0.6);
            alb *= 1.0 - 0.45 * bowl;
            // Zbocze, urwisko u podnoza i zapadniety szczyt.
            tilt += v / max(l, 1.0e-4) * (-0.42 * smoothstep(1.05, 0.9, d) - select(0.0, 1.1 * o4.x, k == 3) * smoothstep(0.12, 0.0, abs(d - 0.98)) + 1.9 * smoothstep(0.07, 0.0, abs(d - 0.20)));
        }
    }

    // Valles Marineris: labirynt na zachodzie, trzy rownolegle kaniony, a na wschodzie ujscie do chaosu.
    let x = lon + 1.24;
    if (abs(x) < 0.62) {
        let north = normalize(vec3f(0.0, 1.0, 0.0) - q * q.y);
        let bend = lat + 0.155 + 0.10 * x - 0.030 * sin(x * 7.0) - (o4.x - 0.5) * 0.030 - (o5.x - 0.5) * 0.028 - (o6.x - 0.5) * 0.010;
        let ends = smoothstep(0.62, 0.42, abs(x));
        let wide = (0.013 + 0.030 * exp(-sq((x - 0.02) / 0.13)) + 0.018 * smoothstep(0.25, 0.55, x)) * ends;
        for (var k = 0; k < 3; k++) {
            let off = select(select(0.0, 0.062, k == 1), -0.040, k == 2);
            let on = select(select(1.0, smoothstep(0.30, 0.18, abs(x + 0.02)), k == 1), smoothstep(0.24, 0.12, abs(x + 0.20)), k == 2);
            let w = select(wide, 0.017, k > 0) * on;
            if (w < 0.001) { continue; }
            let d = (bend - off) / w;
            let floor_ = smoothstep(1.15, 0.7, abs(d));
            alb = mix(alb, vec3f(0.34, 0.180, 0.125) * (0.7 + 0.8 * o5.x), floor_ * 0.75);
            tilt += north * sign(d) * (0.42 + 0.6 * o5.x) * smoothstep(0.60, 0.0, abs(abs(d) - 0.90));
        }
        // Noctis Labyrinthus.
        let maze = smoothstep(0.09, 0.0, min(abs(o5.x - 0.5), abs(o4.x - 0.52))) * smoothstep(0.17, 0.04, length(vec2f(x + 0.52, bend)));
        alb *= 1.0 - 0.5 * maze;
    }

    // Czapa: wiry ciemnych rowow i poszarpany brzeg.
    let cap = lat - 1.375 + (o3.x - 0.5) * 0.10 + (o4.x - 0.5) * 0.09;
    if (cap > -0.12) {
        let swirl = sin(lon * 3.0 + lat * 95.0 + o3.x * 3.0);
        let ice = max(smoothstep(-0.01, 0.015, cap), 0.5 * smoothstep(-0.12, -0.02, cap) * step(0.5, o5.x * 0.6 + o4.x * 0.4));
        alb = mix(alb, vec3f(0.86, 0.84, 0.82), ice * (1.0 - 0.45 * smoothstep(0.35, 0.9, swirl) * step(0.0, cap)));
    }

    let bump = normalize(q - (tilt - q * dot(tilt, q)));
    var lit = max(dot(bump, sun), 0.0) * smoothstep(-0.06, 0.16, day);
    // Cien w kanionach rozjasnia troche niebo.
    lit = max(pow(lit, 0.85), 0.13 * smoothstep(-0.02, 0.45, day));
    // Przy terminatorze swiatlo idzie przez pyl: robi sie czerwone.
    var col = lin(alb) * lit * mix(vec3f(1.0, 0.52, 0.34), vec3f(1.0, 0.97, 0.92), smoothstep(0.0, 0.35, day));

    // Chmury z lodu: nad wulkanami, przy czapie i poranne na skraju tarczy.
    let drift = q + vec3f(view.time * 0.0006, 0.0, 0.0);
    let c1 = grain(drift * vec3f(5.0, 11.0, 5.0) + 21.0);
    let c2 = grain(drift * vec3f(13.0, 34.0, 13.0) + 40.0 + c1.x * 2.0);
    let c3 = grain(drift * vec3f(34.0, 80.0, 34.0) + 60.0 + c2.x * 2.0);
    let veil = c1.x * 0.46 + c2.x * 0.32 + c3.x * 0.22;
    let calm = 0.66 - 0.13 * rise - 0.10 * smoothstep(0.75, 1.15, lat) - 0.13 * smoothstep(0.55, 0.95, slant);
    let cloud = smoothstep(calm, calm + 0.24, veil) * smoothstep(0.0, 0.3, day);
    col = mix(col, lin(vec3f(0.80, 0.78, 0.78)) * (0.25 + 0.75 * smoothstep(0.0, 0.6, day)), cloud * 0.55);

    // Atmosfera: zapylona poswiata, najgrubsza na skraju, blekitna tuz przy terminatorze.
    let air = pow(slant, 2.6) * smoothstep(-0.12, 0.35, day);
    col += lin(mix(vec3f(0.42, 0.50, 0.62), vec3f(0.86, 0.60, 0.44), smoothstep(0.0, 0.30, day))) * air * 0.42;
    // Kilka tonow zamiast plynnego przejscia, jak na calym obrazie.
    let bright = max(lum(col), 1.0e-4);
    let tone = exp2(bands(log2(bright), 2.7, p));
    return NIGHT + col * mix(1.0, tone / bright, 0.8) * 0.72;
}

// Fobos: kartofel z wielkim kraterem Stickney.
fn phobos(m: vec2f, p: vec2i) -> vec4f {
    let a = atan2(m.y, m.x);
    let r = 15.0 + 3.6 * cos(2.0 * a + 0.7) + 1.4 * sin(3.0 * a) + 0.9 * sin(5.0 * a + 1.0);
    let l = length(m);
    if (l > r) { return vec4f(0.0); }
    let e = m / r;
    var n = vec3f(e.x, -e.y, sqrt(max(1.0 - dot(e, e), 0.0)));
    for (var k = 0; k < 5; k++) {
        var pits = array<vec3f, 5>(vec3f(-7.0, 1.0, 5.5), vec3f(4.0, -6.0, 3.0), vec3f(2.0, 5.0, 2.6), vec3f(9.0, 1.0, 2.6), vec3f(-3.0, -8.0, 2.2));
        let c = pits[k];
        let d = (m - c.xy) / c.z;
        if (dot(d, d) < 1.0) { n += vec3f(-d.x, d.y, 0.0) * 1.1; }
    }
    let lit = max(dot(normalize(n), SUN), 0.0) * (0.8 + 0.3 * hash(vec2f(p)));
    return vec4f(lin(vec3f(0.60, 0.53, 0.47)) * bands(lit, 5.0, p) * 0.75 + 0.002, 1.0);
}

fn space(p: vec2i) -> vec3f {
    let f = vec2f(p);
    let m = vec2f(f.x - MARS.x, MARS.y - f.y) / MARS.z;
    let r = length(m);
    // Kazda gwiazda siedzi w jednym pikselu; cale niebo przesuwa sie co kilka sekund o jeden.
    let g = f + vec2f(floor(view.time * 0.35), 0.0);
    var col = vec3f(0.0018, 0.0022, 0.0042);

    // Fobos przelatuje przed nocna strona planety i dalej w prawo.
    let way = fract(view.time / 1500.0 + 0.44);
    let at = vec2f(-260.0 + 2500.0 * way, 1240.0 - 260.0 * way + 420.0 * sq(way - 0.5));
    let moon = phobos(f - at, p);
    if (moon.a > 0.5) { return moon.rgb; }
    if (r < 1.0) { return mars(vec3f(m, sqrt(1.0 - r * r)), p); }

    // Droga Mleczna: skosne pasmo z tysiecy slabych gwiazd, przeciete ciemnymi oblokami pylu.
    let along = dot(g - vec2f(1250.0, 250.0), vec2f(0.927, 0.375));
    let across = dot(g - vec2f(1250.0, 250.0), vec2f(-0.375, 0.927));
    var crowd = 0.0;
    if (abs(across) < 330.0) {
        let u = vec2f(along, across) * 0.0052;
        let warp = clouds(u * 0.9 + 3.0, 3) - 0.5;
        // Pasmo jest grubsze i jasniejsze przy srodku Galaktyki, ktory lezy z prawej.
        let bulge = exp(-sq((along - 330.0) / 420.0));
        let off = across + warp * 110.0;
        let disk = exp(-sq(off / (70.0 + 70.0 * bulge)));
        if (disk > 0.004) {
            // Wielka Szczelina biegnie srodkiem i rozgalezia sie w postrzepione odnogi.
            let rift = clouds(vec2f(u.x * 1.3 + 80.0 + warp * 1.5, u.y * 3.0 + warp * 2.0), 5);
            let dark = smoothstep(0.45, 0.70, rift + (0.08 + 0.12 * bulge) * exp(-sq((off - 10.0) / 38.0)));
            let puff = clouds(vec2f(u.x * 1.6 + 30.0 + warp, u.y * 1.9), 4);
            crowd = disk * (0.35 + 0.65 * bulge) * (0.35 + 0.9 * puff * sqrt(puff)) * (1.0 - 0.85 * dark);
            col += mix(vec3f(0.020, 0.028, 0.056), vec3f(0.082, 0.070, 0.074), smoothstep(0.05, 0.55, crowd)) * bands(crowd, 24.0, p) * (0.75 + 0.5 * hash(g + 201.0));
        }
    }
    let s = hash(g + 0.5);
    let odds = 0.0012 + 0.045 * crowd;
    if (s < odds) {
        let h = hash(g.yx + 7.0);
        let tint = mix(vec3f(1.0, 0.72, 0.50), vec3f(0.66, 0.80, 1.0), smoothstep(0.1, 0.6, hash(g + 91.0)));
        col += tint * (0.030 + 0.50 * sq(sq(h)) * (1.0 - 0.6 * crowd));
    }
    // Pojedyncze jasne gwiazdy z krzyzykiem.
    let cell = floor(g / 170.0);
    if (hash(cell + 3.0) > 0.62) {
        let d = abs(g - floor((cell + 0.1 + 0.8 * vec2f(hash(cell + 13.0), hash(cell + 29.0))) * 170.0));
        let far = max(d.x, d.y);
        if (min(d.x, d.y) < 0.5 && far < 3.5) { col += mix(vec3f(1.0, 0.82, 0.62), vec3f(0.70, 0.84, 1.0), hash(cell + 41.0)) * (0.35 + 0.65 * hash(cell + 47.0)) * exp(-far * 1.25); }
    }
    // Ziemia z Ksiezycem: niebieska kropka po prawej u gory.
    let home = floor(f - vec2f(1338.0, 236.0));
    if (max(abs(home.x), abs(home.y)) < 1.5) { col = vec3f(0.30, 0.55, 1.0) * select(0.35, 1.3, all(abs(home) < vec2f(0.5))); }
    if (all(home == vec2f(7.0, -4.0))) { col = vec3f(0.34, 0.33, 0.31); }

    // Cienka atmosfera wystaje za tarcze po stronie dnia.
    let edge = (r - 1.0) * MARS.z;
    if (edge < 26.0) {
        let day = smoothstep(-0.25, 0.45, dot(vec3f(m / r, 0.0), SUN));
        col += lin(vec3f(0.78, 0.50, 0.40)) * bands(exp(-edge / 6.0) * day, 12.0, p) * 0.38;
    }
    return col;
}
