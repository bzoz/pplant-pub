// Okret z rozerwanym kadlubem: banka pary, morze w przedziale i woda, ktora wpada przez wyrwe. To samo na schemacie
// i w widoku realistycznym. Dolaczany za engine.wgsl. Materialy: 51 banka, 52 morze w kadlubie, 53 wodospad.

// Jak daleko od brzegu wyrwy lezy piksel [jednostki rysunku], minus w dziurze. alt.z to polowa jej szerokosci (minus: dziura
// od dolu), mat.w srodek, a alt.w wysokosc poszycia razem ze znacznikiem (shape.wgsl). Poza okretem nie ma wyrwy.
fn rim(i: V) -> f32 {
    if (i.alt.w > -0.5) { return 1.0e5; }
    let n = half_of(i.alt.w);
    var d = 1.0e5;
    if (abs(i.alt.z) > 0.5) {
        let wide = abs(i.alt.z);
        var v = (i.p - vec2f(i.mat.w, -i.alt.w - 1.0e5 - 4.0e5 * f32(n))) / wide;
        v.y = max(v.y * sign(i.alt.z), 0.0) / 0.9;
        let l = max(length(v), 1.0e-3);
        let u = v / l;
        let turn = atan2(u.y, u.x);
        // Poszarpany brzeg: duze zeby blachy i drobne miedzy nimi.
        let teeth = abs(fract(turn * 2.7 + 0.35 * noise(u * 3.0 + 5.0)) - 0.5) * 2.0;
        let edge = 0.94 + 0.17 * (teeth - 0.5) + 0.16 * (noise(u * 2.6 + 11.0) - 0.5) + 0.10 * (abs(fract(turn * 7.3) - 0.5) * 2.0 - 0.5);
        d = (l - edge) * wide * 0.8 / fr.zoom;
    }
    if (n > 0 && fr.rift.z > 0.0) { d = min(d, rift(i.p, n)); }
    return d;
}
// To samo dla przelomu, ktory idzie od grzbietu az po dno. Rufa konczy sie na jego prawym brzegu, a dziob na lewym.
fn rift(p: vec2f, n: i32) -> f32 {
    let c = chart(n);
    let k = fr.rift.w;
    let v = ((p - c.xy) / c.z - fr.rift.xy) / k;
    let s = select(1.0, -1.0, n == 2 || n == 4);
    let low = clamp(v.y / 756.0, -0.2, 1.1);
    let teeth = abs(fract(v.y * 0.0105 + 0.4 * noise(vec2f(v.y * 0.012, 3.0 + s)) + 0.3 * s) - 0.5) * 2.0;
    let edge = fr.rift.z / k * mix(1.0, 0.52, low) + 120.0 * (teeth - 0.5) + 150.0 * (noise(vec2f(v.y * 0.0075, 8.0 + s)) - 0.5) + 34.0 * (abs(fract(v.y * 0.037) - 0.5) * 2.0 - 0.5);
    var d = v.x * s - edge;
    // W garbie zostaja dziury po pokrywach wyrzutni, ktore juz pekly.
    let tube = round((1265.0 - v.x) / 230.0);
    if (tube < fr.bow.w && tube > -0.5 && v.y < 14.0) { d = min(d, abs(v.x - 1265.0 + 230.0 * tube) - 84.0 - 34.0 * (noise(vec2f(v.y * 0.06, tube * 5.0 + sign(v.x - 1265.0 + 230.0 * tube))) - 0.5)); }
    return d * k * c.z / fr.zoom;
}
fn torn(i: V, d: f32) -> f32 {
    if (i.alt.w > -0.5 || u32(i.geo.x) % 9u != 0u) { return d; }
    return max(d, -rim(i) * fr.zoom);
}

fn wreck(i: V, p: vec2f, id: u32) -> Part {
    var o: Part;
    o.col = i.col.rgb; o.a = i.col.a; o.glow = vec3f(0.0); o.norm = vec2f(0.0);
    let a = i.box_.xy;
    let b = i.box_.zw;
    let z = fr.zoom;
    let t = fr.time;
    let w = (p - fr.org) / z;               // jednostki rysunku
    if (id == 51u) {
        // Banka: brzeg z jezorow piany, w srodku klebi sie para, a na poczatku swieci zar.
        let v = (p - (a + b) * 0.5) / i.mat.z;
        let l = max(length(v), 1.0e-3);
        let u = v / l;
        let age = i.mat.y;
        let d = l / (0.82 + 0.20 * noise(u * 2.2 + vec2f(3.0, age * 2.0)) + 0.13 * noise(u * 6.0 + vec2f(age * 3.0, 8.0)) + 0.05 * noise(u * 17.0 + age * 5.0));
        if (d > 1.0) { o.a = 0.0; return o; }
        let coil = fbm(v * 3.2 + vec2f(age * 0.7, -age * 1.6) + 2.0 * fbm(v * 2.0 + age));
        let foam = smoothstep(0.70, 0.98, d);
        let shine = smoothstep(0.30, 0.0, length(v - vec2f(-0.36, -0.42))) * (1.0 - foam);
        o.col = mix(mix(vec3f(0.10, 0.34, 0.42), vec3f(0.74, 0.90, 0.92), smoothstep(0.30, 0.72, coil)), vec3f(0.92, 0.99, 1.0), max(foam, 0.5 * shine));
        o.col *= 0.80 + 0.35 * dot(u, vec2f(-0.35, -0.80)) * d;
        o.a = i.col.a * mix(0.50 + 0.42 * smoothstep(0.35, 0.7, coil), 0.96, foam);
        // Ponizej poszycia (alt.x) para wypelnia tylko przedzial reaktora: polowa szerokosci to alt.y.
        if (i.alt.y > 0.0 && p.y > i.alt.x) { o.a *= smoothstep(1.0, 0.72, abs(p.x - (a.x + b.x) * 0.5) / i.alt.y + 0.3 * (coil - 0.5)); }
        let hot = i.mat.w * smoothstep(0.95, 0.05, d + 0.45 * (coil - 0.5));
        let fire = mix(vec3f(0.95, 0.24, 0.04), vec3f(1.0, 0.80, 0.46), smoothstep(0.35, 0.9, hot));
        o.col = mix(o.col, fire, smoothstep(0.03, 0.45, hot));
        o.glow = fire * hot * hot * 5.0;
        return o;
    }
    if (id == 52u) {
        // Morze w przedziale. alt.x to jego lustro, mat.z jak bardzo sie kotluje, mat.y = 1: warstwa przed urzadzeniami.
        let rough = i.mat.z;
        let swell = (1.5 + 9.0 * rough) * (sin(w.x * 0.031 + t * 2.2) + 0.6 * sin(w.x * 0.067 - t * 3.1)) + 26.0 * rough * (noise(vec2f(w.x * 0.045, t * 2.6)) - 0.5);
        let deep = (p.y - i.alt.x) / z - swell;
        if (deep < 0.0) { o.a = 0.0; return o; }
        let q = w * 0.021;
        let c1 = noise(q + vec2f(t * 0.17, t * 0.11));
        let c2 = noise(q * 1.8 - vec2f(t * 0.13, -t * 0.19) + 7.0);
        let web = pow(1.0 - min(abs(c1 + c2 - 1.0) * 2.6, 1.0), 3.0);
        let front = i.mat.y > 0.5;
        o.col = i.col.rgb * mix(1.15, 0.45, smoothstep(0.0, 760.0, deep)) * (0.86 + 0.28 * noise(w * vec2f(0.012, 0.05) + vec2f(t * 0.2, 0.0)));
        o.col += vec3f(0.10, 0.17, 0.17) * web * select(1.0, 0.45, front) * exp(-deep / 330.0);
        // Piana na lustrze, a gdy woda wpada, takze kawalek pod nim.
        let froth = fbm(vec2f(w.x * 0.06, w.y * 0.09 - t * 1.7));
        if (deep < 3.0 + 44.0 * rough * froth) { o.col = mix(vec3f(0.62, 0.86, 0.88), vec3f(0.92, 0.99, 1.0), froth); o.a = max(o.a, 0.9); }
        return o;
    }
    if (id == 54u) {
        // Plonace paliwo stale: strumien ognia bije w gore wyrzutni. mat.y to sila, mat.z wlasny los.
        let size = b - a;
        let x = (p.x - (a.x + b.x) * 0.5) / size.x * 2.0;
        let y = (b.y - p.y) / size.y;
        let rush = w.y + t * 1150.0;
        let sway = 0.55 * (noise(vec2f(i.mat.z, rush * 0.011)) - 0.5) + 0.25 * (noise(vec2f(i.mat.z + 9.0, rush * 0.031)) - 0.5);
        let lick = fbm(vec2f(w.x * 0.045 + i.mat.z, rush * 0.013)) - 0.5;
        let hot = i.mat.y * (1.45 - 1.15 * abs(x + sway * y) - 0.55 * smoothstep(0.55, 1.0, y) + 1.25 * lick);
        if (hot < 0.12) { o.a = 0.0; return o; }
        let v = bands(clamp(hot * 0.72, 0.0, 1.0), 7.0, p);
        o.col = mix(mix(vec3f(0.62, 0.10, 0.02), vec3f(1.0, 0.46, 0.08), smoothstep(0.05, 0.40, v)), mix(vec3f(1.0, 0.84, 0.42), vec3f(1.0, 0.99, 0.92), smoothstep(0.62, 0.95, v)), smoothstep(0.30, 0.68, v));
        o.a = i.col.a * smoothstep(0.10, 0.34, hot);
        o.glow = o.col * o.col * v * v * 1.5;
        return o;
    }
    // Wodospad: smugi leca w strone mat.y, brzegi sa postrzepione. mat.z to sila.
    let size = b - a;
    let fall = w.y * i.mat.y - t * 690.0;
    let x = (p.x - a.x) / size.x - 0.5;
    let run = select(b.y - p.y, p.y - a.y, i.mat.y > 0.0) / max(size.y, 1.0);
    let fray = 0.30 * noise(vec2f(fall * 0.016, a.x / z * 0.1)) + 0.13 * noise(vec2f(fall * 0.05, 4.0 + b.x));
    let side = 1.0 - smoothstep(0.55, 1.0, abs(x) * 2.0 / (0.62 + fray + 0.18 * run));
    let streak = noise(vec2f(w.x * 0.13, fall * 0.011)) * 0.55 + noise(vec2f(w.x * 0.37, fall * 0.027)) * 0.45;
    // Gorny brzeg idzie po poszarpanej blasze, a dolny ginie w pianie.
    let lip = (p.y - a.y) / z - 60.0 * noise(vec2f(w.x * 0.035, 2.0));
    let foot = (b.y - p.y) / z - 26.0 * noise(vec2f(w.x * 0.06, t * 3.0));
    let ends = select((1.0 - smoothstep(0.45, 1.0, run + 0.3 * streak)), smoothstep(0.0, 16.0, lip) * smoothstep(0.0, 22.0, foot), i.mat.y > 0.0);
    o.a = i.col.a * i.mat.z * side * ends * smoothstep(0.16, 0.42, streak + 0.25 * i.mat.z);
    o.col = mix(i.col.rgb, vec3f(0.90, 0.98, 1.0), smoothstep(0.42, 0.74, streak + 0.12 * run));
    return o;
}
