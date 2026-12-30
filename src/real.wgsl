// Widok realistyczny: te same ksztalty co na schemacie, ale zapisane do map w pikselach sceny.
// Kolor, zar, material (predkosc, rodzaj) i nachylenie powierzchni. Dolaczany za shape.wgsl.
// Materialy: 1 woda, 2 para, 3 stal, 4 wrzaca woda, 5 skraplacz, 7 beton, 8 woda w rurze (gradient), 9 uzwojenie,
// 10 krople, 11 puste wnetrze, 12 sciana hali, 13 lampa, 14 paliwo, 15 blekit Czerenkowa, 16 wirnik pompy,
// 17 lopatki turbiny, 18 zrodlo babelkow, 19 cien, 20 pret, 21 grafit, 22 tsunami,
// 31 zebrowana sciana statku, 32 folia, 33 ogniwa sloneczne, 34 radiator (pod koniec), 41-51 silnik statku (engine.wgsl).

struct Out {
    @location(0) col: vec4f,
    @location(1) glow: vec4f,
    @location(2) stuff: vec4f,
    @location(3) norm: vec4f,
};

// Zar materialu: od ciemnej czerwieni przez pomarancz do bieli.
fn ember(t: f32) -> vec3f {
    let k = clamp((t - 480.0) / 2200.0, 0.0, 1.0);
    let col = mix(mix(vec3f(1.0, 0.07, 0.01), vec3f(1.0, 0.36, 0.05), smoothstep(0.0, 0.3, k)), vec3f(1.0, 0.86, 0.62), smoothstep(0.25, 0.9, k));
    return col * (k * 2.4 + k * k * 9.0);
}
fn wash(k: f32) -> vec3f { return mix(vec3f(0.10, 0.40, 0.58), mix(vec3f(0.36, 0.36, 0.62), vec3f(0.74, 0.34, 0.30), smoothstep(0.58, 0.84, k)), smoothstep(0.04, 0.55, k)); }
// Woda: kilka tonow, ktore plyna i zawijaja sie.
fn liquid(q: vec2f, k: f32, px: vec2f) -> vec3f {
    let bend = vec2f(noise(q * 0.03 + fr.time * 0.11), noise(q * 0.03 + 9.0 - fr.time * 0.09)) * 26.0;
    let wave = noise((q + bend) * vec2f(0.045, 0.11) + vec2f(fr.time * 0.22, -fr.time * 0.16)) * 0.65 + noise((q - bend) * vec2f(0.15, 0.25) - vec2f(fr.time * 0.4, 0.0)) * 0.35;
    let tone = bands(clamp(wave * 1.25 - 0.1, 0.0, 1.0), 4.0, px);
    let c = wash(k);
    return mix(c * 0.38, c * 1.05, tone);
}

// Skroplona para na chlodnym betonie: krople, smugi, ktore splywaja, i film wody przy bocznych scianach. `wet` to ile jej osiadlo.
fn dew(q: vec2f, lo: vec2f, hi: vec2f, wet: f32) -> vec4f {
    let c = floor(q.x / 6.0);
    let h = hash(vec2f(c, 3.0));
    let g = hash(vec2f(c, 8.0));
    var k = 0.0;
    if (h < 0.8 * wet && abs(q.x - (c + 0.5) * 6.0) < 0.9) {
        // Kropla rusza, zbiera inne po drodze i przyspiesza.
        let part = fract(fr.time * (0.06 + 0.10 * g) + g * 7.0);
        let back = mix(lo.y, hi.y, part * part) - q.y;
        k = step(0.0, back) * max(1.0 - back / (30.0 + 110.0 * g), 0.0) * 0.42 + step(-1.0, back) * step(back, 3.0) * 0.55;
    }
    let cell = floor(q / 7.0);
    let e = vec2f(hash(cell + 11.0), hash(cell + 37.0));
    if (hash(cell + 71.0) < 0.30 * wet) { k = max(k, step(length(q / 7.0 - cell - 0.25 - 0.5 * e), 0.11 + 0.08 * e.x) * 0.26); }
    let side = min(q.x - lo.x, hi.x - q.x);
    if (side < 4.0) { k = max(k, wet * (0.22 + 0.45 * step(0.62, noise(vec2f(c, q.y * 0.10 - fr.time * 2.2))))); }
    // Mokry beton jest ciemniejszy.
    return vec4f(lin(vec3f(0.70, 0.84, 0.90)) * k, max(k, 0.25 * wet));
}

fn shade(i: V) -> Out {
    var o: Out;
    o.col = vec4f(0.0); o.glow = vec4f(0.0); o.stuff = vec4f(0.0); o.norm = vec4f(0.0);
    let k = u32(i.geo.x);
    let id = u32(i.mat.x);
    let a = i.box_.xy;
    let b = i.box_.zw;
    let px = floor(i.p);
    let w = (px + 0.5 - fr.org) / fr.zoom;      // jednostki rysunku
    let q = w;
    let t = fr.time;
    // Pochodne musza byc policzone, zanim cokolwiek sie rozgalezi.
    let boil = select(0.0, i.mat.y, id == 4u);
    let ripple = (0.7 + 3.0 * boil) * (sin(q.x * 0.11 + t * 2.1) + sin(q.x * 0.053 - t * 1.4) + (noise(vec2f(q.x * 0.21, t * 2.5)) - 0.5) * 3.0 * boil);
    let wave = select(0.0, ripple, id == 1u || id == 4u);
    let d0 = dist_to(i, wave);
    let slope = vec2f(dpdx(d0), dpdy(d0));
    if (k == 5u) {
        let e = clamp(1.0 - length(i.p - a) / i.geo.y, 0.0, 1.0);
        o.glow = vec4f(lin(i.col.rgb) * i.col.a * bands(e * e, 14.0, px), 0.0);
        return o;
    }
    let r = i.geo.y;
    let stroke = select(i.geo.z, 0.0, k == 10u);
    var d = d0;
    if (stroke > 0.0) { d = abs(d0 + stroke * 0.5) - stroke * 0.5; }
    d = torn(i, d);
    if (k == 11u) { d = max(d, -bitten(i, px + 0.5)); }
    if (d >= 0.0 || i.col.a <= 0.001) { discard; }
    let axis = b - a;
    let dir = axis / max(length(axis), 1.0e-3);
    // Wstega (alt.w): wzor liczony wzdluz rury, od jej poczatku, takze przez kolanka. alt.x to przebyta droga, alt.y numer rury.
    let ribbon = i.alt.w > 0.5;
    let pipe = k == 1u || k == 8u || k == 10u;
    let lane = along(i);
    let flow = select(vec2f(0.0), dir, k == 1u) * i.mat.w;
    let run = select(q - flow * 10.0, vec2f(lane.x / fr.zoom + i.alt.x - i.mat.w * 10.0, lane.y / fr.zoom + i.alt.y), ribbon);
    let whole = select(length(axis), abs(i.geo.w) * 1.5707963, k == 8u);
    let depth = clamp((w.y - i.alt.x) / max(i.alt.y - i.alt.x, 1.0), 0.0, 1.0);
    o.col = vec4f(lin(i.col.rgb) * i.col.a, i.col.a);

    if (id == 23u) {
        let f = fluid(i);
        if (f.r > 0.5) {
            var c = wash(f.b) * (0.30 + 1.25 * f.a);
            if (pipe) { let y = abs(lane.y) / (r * 0.5); c *= 1.12 - 0.42 * y * y; }
            c = mix(c, vec3f(0.80, 0.92, 0.95), f.g * 0.8);
            o.col = vec4f(lin(c), 1.0);
            o.stuff = vec4f(0.0, 0.0, 3.0, 1.0);
        } else {
            if (f.g < 0.004) { o.col = vec4f(0.0); return o; }
            // Rura nie jest komora dla gazu, wiec para jest w niej od razu barwa.
            // Barwa i ziarno sa bliskie tym, ktore daje gaz w naczyniu za przylaczem.
            let much = select(0.35 * f.g, 0.85 * f.g / (0.35 + 0.85 * f.g), i.alt.z > 0.5);
            let c = mix(vec3f(0.07, 0.09, 0.11), mix(vec3f(0.66, 0.73, 0.77), vec3f(0.80, 0.77, 0.70), 0.2 * f.b), much);
            o.col = vec4f(lin(c), 1.0);
            o.stuff = vec4f(0.0, 0.0, min(f.g * 1.1, 1.0), 1.0);
        }
        return o;
    }
    if ((id >= 41u && id <= 50u) || id == 55u) {
        let e = engine(i, px + 0.5, id);
        // Na czarnym niebie widac nawet bardzo slaby blask, wiec rzadki gaz konczy sie dalej.
        if (e.a <= select(0.003, 0.00005, id >= 50u)) { discard; }
        // Gaz tylko swieci: scianka dyszy za nim zostaje.
        if (id == 42u || id >= 50u) { o.col = vec4f(0.0); o.glow = vec4f(e.glow, 0.0); return o; }
        // Swiatlo dolicza sie pozniej, wiec wodor w zbiorniku jest tu ciemniejszy niz na schemacie.
        o.col = vec4f(lin(e.col) * select(vec3f(1.0), vec3f(0.78, 0.70, 0.60), id == 45u), 1.0);
        o.glow = vec4f(e.glow, 0.0);
        o.norm = vec4f(e.norm, 0.0, 1.0);
        o.stuff = vec4f(0.0, 0.0, 2.0, 1.0) * select(1.0, 0.0, id == 41u || id == 45u);
        return o;
    }
    if (id >= 51u && id <= 54u) {
        let e = wreck(i, px + 0.5, id);
        if (e.a <= 0.003) { discard; }
        o.col = vec4f(lin(e.col) * e.a, e.a);
        o.glow = vec4f(e.glow * e.a, 0.0);
        // Morze w przedziale to dla gazu woda; warstwa z przodu tylko barwi.
        if (id == 52u && i.mat.y < 0.5) { o.stuff = vec4f(0.0, 0.0, 3.0, 1.0); }
        return o;
    }
    if (id == 1u || id == 4u || id == 8u) {
        var h = i.mat.y;
        var b0 = 0.0;
        if (id == 8u) { h = mix(i.mat.y, i.mat.z, clamp(lane.x / max(whole, 1.0), 0.0, 1.0)); }
        if (id == 4u) { b0 = i.mat.y * 0.35 * (1.0 - depth); h = i.mat.z; }
        var c = liquid(run, h, px);
        if (!pipe && i.geo.w > 0.0 && i.p.y < i.geo.w + wave + 2.0) { c = vec3f(0.62, 0.92, 0.95); }
        if (pipe) {
            // Rura w przekroju: ciemniej przy sciankach.
            let y = abs(lane.y) / (r * 0.5);
            c *= 1.12 - 0.42 * bands(y * y, 4.0, px);
        }
        o.col = vec4f(lin(c), 1.0);
        o.stuff = vec4f(vec2f(0.0), 3.0 + b0, 1.0);
        return o;
    }
    if (id == 2u || id == 5u || id == 11u) {
        // Puste wnetrze: ciemna blacha z nitami, a pare doklada gaz.
        let c = abs(q % vec2f(34.0, 24.0));
        var tone = 0.35 + 0.25 * noise(q * vec2f(0.03, 0.3));
        if (c.x < 1.0 || c.y < 1.0) { tone = 0.1; }
        if (floor(c.y) == 3.0 && floor(c.x) % 8.0 == 4.0) { tone = 1.0; }
        var c1 = mix(vec3f(0.050, 0.064, 0.084), vec3f(0.135, 0.165, 0.185), bands(tone, 4.0, px));
        // Obudowa bezpieczenstwa: jasniejszy beton zamiast blachy.
        if (id == 11u && i.mat.y > 0.5) { c1 = mix(vec3f(0.16, 0.18, 0.18), vec3f(0.27, 0.29, 0.28), bands(tone * 0.6 + 0.4 * noise(q * 0.03), 4.0, px)); }
        o.col = vec4f(lin(c1), 1.0);
        var gas = 0.0;
        var v = vec2f(0.0);
        if (id == 2u) {
            gas = mix(0.16, 0.50, i.mat.y) * smoothstep(0.22, 0.78, fbm(run * select(vec2f(0.045, 0.06), vec2f(0.022, 0.09), ribbon) + select(vec2f(-t * 0.10, t * 0.16), vec2f(0.0, t * 0.10), ribbon))) * 1.9 + 0.06;
            gas *= i.col.a;
            v = select(vec2f(0.0), dir, k == 1u) * i.mat.z;
        }
        if (id == 5u) {
            gas = i.mat.y * (1.0 - 0.8 * depth) * smoothstep(0.25, 0.8, fbm(vec2f(q.x * 0.05, q.y * 0.04 - t * 0.6 * sign(i.mat.z + 0.001)))) * 1.3;
            v = vec2f(0.0, i.mat.z);
            // Para w obudowie: sama mgla, sciana za nia zostaje.
            if (i.mat.w == 1.0 && i.mat.z == 0.0) {
                // Gesta para zbiera sie pod sufitem i opada, im jest jej wiecej.
                let low = 1.75 * i.mat.y + 0.16 * (noise(vec2f(q.x * 0.013 + t * 0.03, t * 0.11)) - 0.5);
                gas = (0.05 + 0.72 * i.mat.y) * (0.30 + 1.05 * smoothstep(0.30, 0.72, fbm(q * vec2f(0.013, 0.021) + vec2f(t * 0.09, -t * 0.13)))) * (1.0 - smoothstep(low - 0.55, low, depth));
                v = vec2f(0.0005, 0.0);
                o.col = dew(q, (a - fr.org) / fr.zoom, (b - fr.org) / fr.zoom, i.col.r);
            }
        }
        o.stuff = vec4f(v, min(gas, 1.5), 1.0);
        return o;
    }
    if (id == 3u) {
        // mat.z: 1 to malowana blacha, na ktorej nie widac rdzy.
        let brush = noise(q * vec2f(0.06, 0.5)) * 0.10 + noise(q * vec2f(0.5, 0.06)) * 0.08;
        var c = i.col.rgb * (0.66 + brush + 0.13 * hash(px));
        // Plaskie blachy maja laczenia i nity, grube sciany takze zacieki rdzy.
        let thick = select(min(b.x - a.x, b.y - a.y), stroke, stroke > 0.0);
        if (!pipe && thick > 5.0) {
            // Reszta z dzielenia takze dla ujemnych wspolrzednych: `%` daje tam liczby ponizej zera, a wtedy cala blacha ciemnieje.
            let s = q - floor(q / 26.0) * 26.0;
            if (s.x < 1.0 || s.y < 1.0) { c *= 0.62; }
            let rust = fbm(q * vec2f(0.045, 0.03) + 3.0);
            c = mix(c, vec3f(0.46, 0.25, 0.14) * (0.7 + 0.5 * hash(px + 5.0)), step(0.62, rust + 0.08 * hash(px)) * 0.8 * (1.0 - i.mat.z));
        }
        var n = vec2f(0.0);
        if (k == 8u) {
            n = normalize(a - i.p + 1.0e-3) * lane.y * sign(i.geo.w) / (r * 0.5);
        } else if (k == 1u) {
            let y = lane.y / (r * 0.5);
            n = vec2f(-dir.y, dir.x) * y;
        } else if (stroke > 0.0) {
            n = slope * clamp((d0 + stroke * 0.5) / (stroke * 0.5), -1.0, 1.0);
        } else {
            n = slope * smoothstep(-4.0, 0.0, d);
        }
        c *= 1.0 - 0.30 * step(-1.0, select(d, abs(lane.y) - r * 0.5, ribbon));
        o.col = vec4f(lin(c), 1.0);
        o.norm = vec4f(n, 0.0, 1.0);
        o.stuff = vec4f(0.0, 0.0, 2.0, 1.0) * step(i.mat.y, 0.5);
        return o;
    }
    if (id == 7u) {
        let n = fbm(q * 0.06) * 0.30 + hash(px) * 0.14;
        let s = vec2f(q.x + floor(q.y / 40.0) * 31.0, q.y) % vec2f(64.0, 40.0);
        var c = i.col.rgb * (0.62 + n);
        if (s.x < 1.0 || s.y < 1.0) { c *= 0.70; }
        // Zacieki.
        c *= 1.0 - 0.22 * step(0.66, noise(q * vec2f(0.22, 0.022)));
        c *= 1.0 - 0.25 * step(-1.0, d);
        o.col = vec4f(lin(c), 1.0);
        var edge = slope * smoothstep(-3.0, 0.0, d);
        if (stroke > 0.0) { edge = slope * smoothstep(stroke * 0.5 - 4.0, stroke * 0.5, abs(d0 + stroke * 0.5)) * sign(d0 + stroke * 0.5); }
        if (k == 6u) { edge = vec2f((i.p.x - (a.x + b.x) * 0.5) / ((b.x - a.x) * 0.5), 0.0); }
        o.norm = vec4f(edge, 0.0, 1.0);
        o.stuff = vec4f(0.0, 0.0, 2.0, 1.0) * step(i.mat.y, 0.5);
        return o;
    }
    if (id == 9u) {
        let s = fract((q.x + q.y) / 8.0);
        o.col = vec4f(lin(mix(vec3f(0.40, 0.20, 0.09), vec3f(0.88, 0.54, 0.24), bands(smoothstep(0.0, 0.5, s) * smoothstep(1.0, 0.6, s), 4.0, px))), 1.0);
        o.stuff = vec4f(0.0, 0.0, 2.0, 1.0);
        return o;
    }
    if (id == 10u) {
        // Krople w chlodni: kazda kolumna spada we wlasnym tempie.
        let col = floor(px.x / 2.0);
        let v = 0.8 + 0.5 * hash(vec2f(col, 4.0));
        let y = q.y - i.mat.w * 10.0 * v;
        let drop = hash(vec2f(col, floor(y / 9.0)));
        let on = step(1.0 - i.mat.z * 0.75, drop) * step(fract(y / 9.0), 0.25 + 0.55 * drop);
        if (on < 0.5) { discard; }
        o.col = vec4f(lin(mix(wash(i.mat.y * (1.0 - depth)), vec3f(0.66, 0.90, 0.97), 0.45)) * 0.85, 0.85);
        return o;
    }
    if (id == 12u) {
        // Tylna sciana hali: lamperia, slupy, rury i szafy.
        let size = b - a;
        let at = i.p - a;
        let up = b.y - i.p.y;
        let bay = at.x % 92.0;
        var c = mix(vec3f(0.33, 0.35, 0.33), vec3f(0.38, 0.39, 0.36), step(0.5, noise(q * 0.09)));
        let tall = up % 168.0;
        if (tall < 74.0) { c = vec3f(0.13, 0.26, 0.24); }
        if (abs(tall - 74.0) < 1.0) { c = vec3f(0.07, 0.13, 0.13); }
        let cell = vec2f(floor(at.x / 92.0), floor(up / 168.0));
        let h = hash(cell + 3.0);
        let u = bay - 24.0;
        if (h < 0.45 && u >= 0.0 && u < 34.0 && tall < 44.0) {
            // Szafa sterownicza z lampkami.
            c = select(vec3f(0.23, 0.27, 0.28), vec3f(0.10, 0.12, 0.13), u < 1.0 || u >= 33.0 || tall >= 43.0 || abs(u - 17.0) < 1.0);
            if (tall > 20.0 && tall < 38.0 && floor(u) % 4.0 == 1.0 && floor(tall) % 4.0 < 1.0) {
                let l = floor(vec2f(u, tall) / 4.0);
                let on = hash(l + cell * 7.0 + floor(t * 1.5 + hash(l) * 9.0));
                c = vec3f(0.10, 0.11, 0.10);
                if (on > 0.35 && i.mat.y < 0.5) { o.glow = vec4f(select(vec3f(0.9, 0.16, 0.05), vec3f(0.12, 0.9, 0.28), on > 0.55) * 0.7, 0.0); }
            }
        } else if (h > 0.7 && abs(tall - 112.0) < 4.0) {
            c = mix(vec3f(0.48, 0.26, 0.14), vec3f(0.18, 0.10, 0.08), abs(tall - 113.0) / 5.0);
        }
        // Na dyzurze w scianie sa okna, wiec do hali wpada ta pora dnia, ktora jest na dworze.
        if (fr.p3 > 0.5 && h <= 0.7 && tall >= 88.0 && tall < 152.0 && bay >= 18.0 && bay < 84.0 && at.x < size.x - 6.0 && at.y > 24.0) {
            let g = vec2f((bay - 18.0) % 22.0, (tall - 88.0) % 32.0);
            if (g.x < 2.0 || g.y < 2.0 || bay >= 82.0 || tall >= 150.0) { c = vec3f(0.12, 0.14, 0.14) + 0.05 * hash(px); }
            else {
                // Szyba ma barwe nieba na tej wysokosci, a do srodka wpada swiatlo prawie biale.
                let sky = mix(fr.pane0.rgb, fr.pane1.rgb, smoothstep(0.05, 0.95, i.p.y / b.y));
                let dirt = 0.80 + 0.20 * noise(q * vec2f(0.05, 0.11) + 5.0) + 0.07 * step(0.86, fract((bay + tall * 0.8) / 70.0));
                c = sky * 0.25;
                o.glow = vec4f(lin(sky * dirt) * 0.80 + vec3f(0.02) * fr.p0, 0.0);
            }
        }
        if (bay < 9.0) { c = vec3f(0.27, 0.28, 0.27) * select(1.0, 0.6, bay < 1.0 || bay >= 8.0); }
        if (tall > 162.0) { c = vec3f(0.30, 0.31, 0.30) * select(1.0, 0.55, tall > 166.0 || tall < 163.0); }
        let rim = min(min(at.x, size.x - at.x), min(at.y, up));
        c *= (0.74 + 0.26 * smoothstep(0.0, 10.0, rim)) * (0.92 + 0.12 * hash(px)) - 0.12 * step(0.72, noise(q * vec2f(0.25, 0.03)));
        o.col = vec4f(lin(c * 0.92), 1.0);
        return o;
    }
    if (id == 22u) {
        // Tsunami: brudna woda z piana i porwanymi smieciami.
        let deep = clamp((i.p.y - i.alt.x) / max(i.alt.y - i.alt.x, 1.0), 0.0, 1.0);
        let run2 = q + vec2f(t * 150.0, 0.0) * (0.25 + 0.75 * i.mat.y);
        let n = noise(run2 * vec2f(0.03, 0.09)) * 0.6 + noise(run2 * vec2f(0.10, 0.22)) * 0.4;
        var c = mix(vec3f(0.12, 0.20, 0.22), vec3f(0.30, 0.38, 0.36), bands(n, 5.0, px)) * (1.15 - 0.45 * deep);
        let froth = fbm(run2 * vec2f(0.03, 0.12) + 7.0);
        if (froth > 0.74 - 0.36 * i.mat.y * (1.0 - 0.7 * deep) + 0.25 * deep) { c = vec3f(0.72, 0.80, 0.80) * (0.75 + 0.35 * hash(px)); }
        if (hash(floor(run2 / vec2f(9.0, 5.0)) + 3.0) > 0.993) { c = vec3f(0.16, 0.11, 0.07); }
        if (i.p.y < i.alt.x + 3.0) { c = vec3f(0.80, 0.88, 0.88); }
        o.col = vec4f(lin(c) * 0.9, 0.9);
        o.stuff = vec4f(0.0, 0.0, 3.0, 1.0);
        return o;
    }
    if (id == 13u) { o.glow = vec4f(lin(i.col.rgb) * i.mat.y, 0.0); o.col = vec4f(lin(i.col.rgb) * 0.7, 1.0); return o; }
    if (id == 14u) {
        // Kaseta paliwowa: y temperatura odslonietego paliwa, z ulamek mocy.
        let y = abs(i.p.x - (a.x + b.x) * 0.5) / max((b.x - a.x) * 0.5, 0.5);
        var c = vec3f(0.30, 0.35, 0.40) * (1.1 - 0.5 * y) * (0.85 + 0.25 * hash(px));
        if (abs(q.y % 22.0) < 1.5) { c *= 0.55; }
        let hot = i.mat.y * (0.94 + 0.12 * noise(q * 0.2 + t * 0.5));
        o.glow = vec4f(select(vec3f(0.0), ember(hot), i.mat.y > 500.0) + vec3f(0.05, 0.42, 1.0) * i.mat.z * 0.5, 0.0);
        o.col = vec4f(lin(c) * (1.0 - clamp((i.mat.y - 700.0) / 900.0, 0.0, 0.8)), 1.0);
        return o;
    }
    if (id == 15u) {
        // Blekit trzyma sie paliwa i slabnie z odlegloscia. `alt` to prostokat rdzenia.
        let near = max(sd_box(i.p, i.alt.xy, i.alt.zw, 2.0), 0.0);
        let g = 0.65 * exp(-near / (13.0 * i.mat.z)) + 0.20 * exp(-near / (48.0 * i.mat.z));
        let c = noise(q * vec2f(0.06, 0.10) + vec2f(t * 0.3, -t * 0.5));
        o.col = vec4f(0.0);
        o.glow = vec4f(vec3f(0.02, 0.34, 1.25) * i.mat.y * bands(g * (0.8 + 0.4 * c), 18.0, px), 0.0);
        return o;
    }
    if (id == 16u) {
        // Pompa: kolo z szescioma lopatkami w spiralnej obudowie.
        let z = i.p - a;
        let l = length(z) / r;
        // mat.z: ile w niej wody, mat.w: jej cieplo albo gestosc gazu.
        var c = mix(vec3f(0.07, 0.09, 0.11), vec3f(0.60, 0.67, 0.71), i.mat.w * (0.45 + 0.4 * noise(z * 0.2 + t)));
        if (i.mat.z > 0.5) { c = wash(i.mat.w) * (0.30 + 0.62 * noise(z * 0.2 + t)); }
        let turn = fract((atan2(z.y, z.x) / 6.2831853 - i.mat.y) * 6.0 + l * 0.55);
        if (l < 0.90 && turn < 0.34) { c = vec3f(0.56, 0.62, 0.66) * (0.75 + 0.9 * turn); }
        if (l < 0.26) { c = vec3f(0.80, 0.52, 0.20) * (1.15 - l * 1.6); }
        o.col = vec4f(lin(c), 1.0);
        o.stuff = vec4f(0.0, 0.0, 3.0, 1.0);
        return o;
    }
    if (id == 17u) {
        // Wience lopatek: z boku obrot widac jako ruch lopatek w pionie.
        var u = clamp((i.p.x - a.x) / (b.x - a.x), 0.0, 1.0);
        if (i.alt.z > 0.5) { u = 1.0 - u; }
        let y = i.p.y - (a.y + b.y) * 0.5;
        let reach = (b.y - a.y) * 0.5 * mix(r, 1.0, u) - 1.0;
        let stage = u * (b.x - a.x) % 16.0;
        if (stage < 4.0 || stage >= 12.0 || abs(y) > reach) { discard; }
        let g = asin(clamp(y / reach, -1.0, 1.0)) / 6.2832 * 14.0;
        let f = fract(g + i.mat.y * 14.0 + (stage - 8.0) * 0.05);
        let edge = select(1.0, 0.65, stage < 5.0 || stage >= 11.0);
        var c = mix(vec3f(0.16, 0.19, 0.23), vec3f(0.62, 0.70, 0.75), step(0.45, f)) * edge * (1.0 - 0.35 * abs(y) / reach);
        if (abs(y) > reach - 2.0) { c = vec3f(0.55, 0.62, 0.66) * edge; }
        o.col = vec4f(lin(c), 1.0);
        return o;
    }
    if (id == 18u) { o.col = vec4f(0.0); o.stuff = vec4f(0.0, i.mat.z, 3.0 + i.mat.y, 1.0); return o; }
    if (id == 19u) { let s = i.col.a * smoothstep(0.0, -4.0, select(d, abs(lane.y) - r * 0.5, ribbon)); o.col = vec4f(0.0, 0.0, 0.0, s); return o; }
    if (id == 20u) {
        // Pret pochlaniajacy: ukosne pasy, zeby bylo widac ruch.
        let s = step(0.5, fract((i.p.x - a.x + i.p.y - i.mat.y) / 9.0));
        let y = abs(i.p.x - (a.x + b.x) * 0.5) / max((b.x - a.x) * 0.5, 0.5);
        o.col = vec4f(lin(mix(vec3f(0.17, 0.15, 0.13), i.col.rgb, s) * (1.1 - 0.4 * y)), 1.0);
        return o;
    }
    if (id == 21u) {
        let s = vec2f(q.x + floor(q.y / 17.0) * 12.0, q.y) % vec2f(25.0, 17.0);
        var c = vec3f(0.17, 0.18, 0.20) * (0.75 + 0.5 * noise(q * 0.2) + 0.15 * hash(px));
        if (s.x < 1.0 || s.y < 1.0) { c *= 0.45; }
        o.col = vec4f(lin(c), 1.0);
        return o;
    }
    if (id >= 31u) { return ship(i, id, d0, d, slope, px); }
    return o;
}

// Czesci statku kosmicznego.
fn ship(i: V, id: u32, d0: f32, d: f32, slope: vec2f, px: vec2f) -> Out {
    var o: Out;
    o.glow = vec4f(0.0); o.stuff = vec4f(0.0); o.norm = vec4f(0.0);
    let a = i.box_.xy;
    let b = i.box_.zw;
    let at = floor(i.p - a) + 0.5;
    let size = b - a;
    var c = i.col.rgb;
    var n = vec2f(0.0);
    if (id == 31u) {
        // Tylna sciana przedzialu: aluminium frezowane w trojkaty, wiazki kabli i szafy z lampkami.
        let s = vec2f(44.0, 38.0);
        let e1 = abs(fract(at.y / s.y + 0.5) - 0.5) * s.y;
        let e2 = abs(fract(at.x / s.x + at.y / s.y * 0.5 + 0.5) - 0.5) * s.x * 0.87;
        let e3 = abs(fract(at.x / s.x - at.y / s.y * 0.5 + 0.5) - 0.5) * s.x * 0.87;
        let e = min(e1, min(e2, e3));
        c = vec3f(0.150, 0.178, 0.215) * (0.86 + 0.20 * noise(at * vec2f(0.05, 0.4)) + 0.10 * hash(px));
        if (e < 1.4) { c = vec3f(0.250, 0.285, 0.330) * (0.92 + 0.12 * hash(px)); }
        else if (e1 < 3.2 && fract(at.y / s.y + 0.5) > 0.5) { c *= 0.70; }
        if (max(e1, max(e2, e3)) < 3.5) { c = vec3f(0.30, 0.335, 0.375); }
        // Wiazki kabli.
        let run = abs(at.y - size.y * 0.115 - 1.5 * sin(at.x * 0.03));
        if (run < 5.0) { c = wire(u32(floor(run)) % 3u) * (0.8 + 0.25 * hash(px)); if (at.x % 64.0 < 3.0) { c = vec3f(0.34, 0.36, 0.38); } }
        // Szafy przy podlodze.
        let bay = floor(at.x / 104.0);
        let u = at.x - bay * 104.0 - 20.0;
        let up = size.y - at.y - 20.0;
        let h = hash(vec2f(bay, 5.0));
        let tall = 40.0 + 26.0 * hash(vec2f(bay, 9.0));
        if (h > 0.36 && u >= 0.0 && u < 60.0 && up < tall) {
            c = vec3f(0.205, 0.225, 0.250);
            if (u < 1.0 || u >= 59.0 || up > tall - 1.0 || abs(u - 30.0) < 0.6) { c = vec3f(0.085, 0.10, 0.12); }
            let l = floor(vec2f(u, up) / 4.0);
            if (up > 18.0 && up < 32.0 && floor(u) % 4.0 == 1.0 && floor(up) % 4.0 < 1.0 && abs(u - 30.0) < 26.0) {
                let on = hash(l + bay * 7.0 + floor(fr.time * 1.2 + hash(l) * 9.0));
                c = vec3f(0.08, 0.09, 0.10);
                if (on > 0.4 && i.mat.y < 0.5) { o.glow = vec4f(select(vec3f(0.12, 0.55, 0.95), vec3f(0.95, 0.60, 0.12), on > 0.82) * 0.6, 0.0); }
            }
        }
        let rim = min(min(at.x, size.x - at.x), min(at.y, size.y - at.y));
        c *= 0.62 + 0.38 * smoothstep(8.0, 34.0, rim);
        o.col = vec4f(lin(c), 1.0);
        return o;
    }
    if (id == 32u) {
        // Zlota folia: pognieciona w male plaszczyzny, kazda lapie swiatlo inaczej.
        let q = px + vec2f(noise(px * 0.11), noise(px * 0.11 + 40.0)) * 9.0;
        let cell = floor(q / vec2f(7.0, 6.0) + vec2f(0.0, 0.5 * floor(q.x / 7.0)));
        let f = vec2f(hash(cell), hash(cell + 19.0)) - 0.5;
        let shine = hash(cell + 7.0);
        c *= 0.42 + 0.55 * shine + 0.12 * hash(px);
        if (shine > 0.90) { c = mix(c, vec3f(1.0, 0.93, 0.74), 0.55); }
        let edge = select(smoothstep(-9.0, 0.0, d), clamp((d0 + i.geo.z * 0.5) / max(i.geo.z * 0.5, 1.0), -1.0, 1.0), i.geo.z > 0.0);
        n = slope * edge * 0.9 + f * 1.1;
        c *= 1.0 - 0.35 * step(-1.0, d);
    }
    if (id == 33u) {
        // Ogniwa: granatowe plytki, srebrne sciezki i odblask, ktory po nich wedruje.
        let g = at % vec2f(9.0, 12.0);
        let k = floor(at / vec2f(9.0, 12.0));
        c *= 0.62 + 0.30 * hash(k + i.mat.z * 5.0) + 0.06 * hash(px);
        let gloss = smoothstep(26.0, 0.0, abs(at.x + at.y * 0.55 + i.mat.z * 40.0 - 160.0 * fract(fr.time * 0.012) - 20.0));
        c = mix(c, vec3f(0.42, 0.56, 0.86), 0.45 * bands(gloss, 4.0, px));
        if (g.x < 1.0 || g.y < 1.0) { c = mix(c, vec3f(0.55, 0.60, 0.68), 0.45); }
        if (min(min(at.x, size.x - at.x), min(at.y, size.y - at.y)) < 2.0) { c = vec3f(0.60, 0.63, 0.66); }
        n = vec2f(-0.35, -0.25);
    }
    if (id == 34u) {
        // Radiator: bialy panel z rurkami; im mocniej pracuje reaktor, tym cieplejszy blisko kolektora.
        let g = at.x % 11.0;
        c *= 0.70 + 0.10 * noise(at * vec2f(0.4, 0.05)) + 0.06 * hash(px);
        if (g < 3.0) { c *= select(1.14, 0.80, g >= 2.0); }
        if (min(min(at.x, size.x - at.x), min(at.y, size.y - at.y)) < 2.0) { c = vec3f(0.50, 0.55, 0.62); }
        n = vec2f(select(0.0, (g - 1.0) * -0.5, g < 3.0) - 0.3, -0.25);
        if (g < 3.0) { o.glow = vec4f(vec3f(0.55, 0.10, 0.03) * i.mat.y * 0.16, 0.0); }
    }
    o.col = vec4f(lin(c), 1.0);
    o.norm = vec4f(n, 0.0, 1.0);
    return o;
}
fn wire(k: u32) -> vec3f { return select(select(vec3f(0.50, 0.26, 0.10), vec3f(0.42, 0.44, 0.46), k == 1u), vec3f(0.12, 0.13, 0.15), k == 2u); }

@fragment
fn fs(i: V) -> Out {
    var o = shade(i);
    // Rura nie jest przegroda: gaz przechodzi przed nia, a para w srodku to tylko barwa.
    if (i.alt.z > 1.5 && u32(i.mat.x) == 23u) {
        // Gaz zamkniety w wymienniku albo pusta rurka: dla pary obok to przegroda.
        if (o.col.a < 0.5) { o.col = vec4f(lin(vec3f(0.07, 0.09, 0.11)), 1.0); }
        if (o.stuff.z < 2.5) { o.stuff = vec4f(0.0, 0.0, 2.0, 1.0); }
    } else if (i.alt.z > 0.5 && i.alt.w > -0.5 && (i.geo.x < 1.5 || i.geo.x > 7.5) && i.geo.x < 10.5) {
        if (u32(i.mat.x) == 2u && o.col.a > 0.5) { o.col = vec4f(mix(o.col.rgb, lin(vec3f(0.66, 0.72, 0.76)), clamp(o.stuff.z, 0.0, 0.85)), 1.0); }
        o.stuff = vec4f(0.0);
    }
    // Przy brzegu wyrwy blacha jest osmalona.
    if (i.alt.w < -0.5) { o.col = vec4f(o.col.rgb * mix(0.22, 1.0, smoothstep(2.0, 70.0, rim(i) + 26.0 * (noise(i.p * 0.06) - 0.5))), o.col.a); }
    if (u32(i.geo.x) == 11u) {
        // Brzeg wyrwy: sadza, a przy samej krawedzi zar, ktory stygnie.
        let px = floor(i.p) + 0.5;
        let far = bitten(i, px) / fr.zoom;
        let soot = smoothstep(-10.0, 95.0, far - 55.0 * noise(px * 0.05) + 8.0 * hash(px));
        let warm = incandescent(i.mat.w * exp(-far / 30.0));
        o.col = vec4f(mix(o.col.rgb * mix(0.10, 1.0, soot), lin(warm.rgb), warm.a * 0.7), o.col.a);
        o.glow = vec4f(o.glow.rgb * soot + warm.rgb * warm.a * warm.a * 1.6, o.glow.a);
    }
    // Co zaslania, zaslania tez zar i nachylenie tego, co pod spodem.
    if (o.col.a >= 0.999) { o.glow.a = 1.0; o.norm.a = 1.0; }
    return o;
}
