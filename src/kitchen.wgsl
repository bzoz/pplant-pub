// Kuchnia za czajnikiem: kafelki, okno, polki, a pod spodem blat z szafkami. Wspolrzedne w pikselach sceny.
fn kitchen() -> bool { return view.sea < -0.5; }

fn inbox(q: vec2f, a: vec2f, b: vec2f) -> bool { return all(q >= a) && all(q < b); }
fn plate(q: vec2f, c: vec2f, r: f32) -> bool { return length(q - c) < r; }
// Deska: sloje wzdluz, jasniejsza gorna krawedz.
fn wood(q: vec2f, dark: vec3f, bright: vec3f, p: vec2i) -> vec3f {
    let v = vnoise(vec2f(q.x * 0.012, q.y * 0.23)) * 0.7 + vnoise(vec2f(q.x * 0.05, q.y * 0.6 + 9.0)) * 0.3;
    return lin(mix(dark, bright, bands(v, 5.0, p)));
}
// Walec oswietlony z lewej: garnki, sloiki, kubki.
fn round_(x: f32, half: f32) -> f32 { let u = x / half; return 0.62 + 0.42 * sqrt(max(1.0 - (u + 0.35) * (u + 0.35), 0.0)) - 0.12 * max(u, 0.0); }

fn pantry(p: vec2i, light: vec3f) -> vec3f {
    let g = view.ground;
    let q = vec2f(f32(p.x), f32(p.y) - g);          // y rosnie w dol, 0 to blat
    let warm = 0.72 + 0.28 * exp(-abs(q.x - 960.0) / 900.0);
    // --- sciana ---
    var col = lin(mix(vec3f(0.76, 0.68, 0.53), vec3f(0.86, 0.79, 0.65), bands(vnoise(q * 0.012), 4.0, p)));
    if (q.y > -470.0) {
        // Kafelki w cegielke, co ktoras niebieska.
        let row = floor(q.y / 58.0);
        let shift = select(0.0, 59.0, i32(row) % 2 != 0);
        let t = vec2f((q.x + shift) % 118.0, q.y - row * 58.0);
        let id = vec2f(floor((q.x + shift) / 118.0), row);
        let tone = hash(id + 3.0);
        col = lin(mix(vec3f(0.80, 0.83, 0.78), vec3f(0.89, 0.90, 0.84), bands(tone, 4.0, p)));
        if (tone > 0.86) { col = lin(vec3f(0.42, 0.62, 0.68)); }
        if (t.x > 6.0 && t.x < 44.0 && t.y > 7.0 && t.y < 11.0) { col *= 1.16; }
        if (t.y > 50.0 || t.x > 113.0) { col *= 0.80; }
        if (t.x < 3.0 || t.y < 3.0) { col = lin(vec3f(0.60, 0.58, 0.51)); }
    } else if (q.y > -486.0) { col = lin(vec3f(0.47, 0.32, 0.20)) * select(0.8, 1.2, q.y < -481.0); }
    col *= warm;

    // --- okno: za nim ta sama noc, co nad elektrownia ---
    let w = q - vec2f(1330.0, -880.0);
    if (inbox(w, vec2f(-26.0), vec2f(406.0, 366.0))) {
        col = wood(q.yx, vec3f(0.80, 0.78, 0.70), vec3f(0.93, 0.91, 0.84), p) * warm;
        if (inbox(w, vec2f(0.0), vec2f(380.0, 340.0)) && abs(w.x - 190.0) > 9.0 && abs(w.y - 128.0) > 7.0) {
            let k = bands(clamp(w.y / 340.0, 0.0, 1.0), 12.0, p);
            col = lin(mix(vec3f(0.05, 0.09, 0.19), vec3f(0.38, 0.42, 0.46), k));
            if (hash(floor(w / 3.0)) > 0.996 && w.y < 220.0) { col = lin(vec3f(0.7, 0.75, 0.75)); }
            if (plate(w, vec2f(292.0, 62.0), 27.0)) { col = lin(vec3f(0.90, 0.93, 0.82)); }
            // Daleko stoja chlodnie, bo do nich idzie cala ta nauka.
            for (var n = 0; n < 2; n++) {
                let c = w - vec2f(78.0 + 74.0 * f32(n), 304.0);
                let u = -c.y / 100.0;
                if (u > 0.0 && u < 1.0 && abs(c.x) < 28.0 - 17.0 * u + 9.0 * u * u) { col = lin(mix(vec3f(0.12, 0.17, 0.23), vec3f(0.27, 0.32, 0.36), step(c.x, -4.0))); }
                let puff = vnoise(vec2f(w.x * 0.05 + f32(n) * 9.0, w.y * 0.07 + view.time * 0.25));
                if (u > 1.0 && u < 1.8 && abs(c.x - 26.0 * (u - 1.0)) < 16.0 + 22.0 * (u - 1.0) && puff > 0.45) { col = lin(vec3f(0.40, 0.46, 0.51)); }
            }
            let roof = 300.0 + 12.0 * step(0.5, hash(vec2f(floor(w.x / 34.0), 2.0))) + 8.0 * hash(vec2f(floor(w.x / 34.0), 5.0));
            if (w.y > roof) {
                col = lin(vec3f(0.07, 0.09, 0.13));
                let c = vec2f(floor(w.x / 9.0), floor(w.y / 9.0));
                if (hash(c + 1.0) > 0.72 && fract(w.x / 9.0) < 0.5 && fract(w.y / 9.0) < 0.55) { col = lin(vec3f(0.95, 0.70, 0.34)); }
            }
            if (fract((w.x + w.y) / 330.0) < 0.07) { col += vec3f(0.02, 0.03, 0.035); }
        }
        // Zaslonki.
        let edge = min(w.x, 380.0 - w.x);
        let wave = 66.0 - 26.0 * smoothstep(60.0, 300.0, w.y) + 6.0 * sin(w.y * 0.03);
        if (w.y > -14.0 && w.y < 318.0 && edge < wave) {
            let fold = 0.78 + 0.22 * sin(edge * 0.42);
            let check = select(vec3f(0.80, 0.30, 0.24), vec3f(0.90, 0.82, 0.70), (i32(floor(edge / 11.0)) + i32(floor((w.y + 40.0) / 11.0))) % 2 == 0);
            col = lin(check) * bands(fold, 6.0, p) * warm;
        }
    }
    if (inbox(w, vec2f(-44.0, -36.0), vec2f(424.0, -24.0))) { col = lin(vec3f(0.42, 0.28, 0.17)); }
    if (inbox(w, vec2f(-40.0, 366.0), vec2f(420.0, 384.0))) { col = lin(vec3f(0.88, 0.85, 0.76)) * select(0.78, 1.0, w.y < 376.0) * warm; }
    // Bazylia na parapecie.
    let h = w - vec2f(310.0, 366.0);
    if (inbox(h, vec2f(-26.0, -40.0), vec2f(26.0, 0.0)) && abs(h.x) < 25.0 + h.y * 0.15) { col = lin(vec3f(0.74, 0.38, 0.22)) * round_(h.x, 26.0); }
    let leaf = length((h - vec2f(0.0, -62.0)) * vec2f(1.0, 1.25));
    if (leaf < 40.0 + 11.0 * vnoise(h * 0.22)) { col = lin(mix(vec3f(0.12, 0.27, 0.11), vec3f(0.40, 0.60, 0.24), bands(vnoise(h * 0.16 + 7.0), 4.0, p))); }

    // --- polki ze sloikami i kubkami po lewej ---
    for (var n = 0; n < 2; n++) {
        let s = q - vec2f(130.0, -606.0 - 205.0 * f32(n));
        if (inbox(s, vec2f(8.0, 16.0), vec2f(502.0, 34.0))) { col *= 0.66; }
        if (inbox(s, vec2f(0.0), vec2f(490.0, 17.0))) { col = wood(q, vec3f(0.40, 0.25, 0.14), vec3f(0.60, 0.40, 0.23), p) * select(0.8, 1.15, s.y < 5.0); }
        for (var m = 0; m < 2; m++) {
            let b = s - vec2f(70.0 + 350.0 * f32(m), 17.0);
            if ((abs(b.x) < 5.0 && b.y >= 0.0 && b.y < 40.0) || (b.y >= 0.0 && b.y < 5.0 && abs(b.x) < 12.0)) { col = lin(vec3f(0.17, 0.16, 0.16)); }
        }
        let slot = floor(s.x / 70.0);
        if (s.x > 0.0 && slot < 7.0 && s.y < 0.0) {
            let c = vec2f(s.x - slot * 70.0 - 35.0, s.y);
            let r = hash(vec2f(slot, f32(n) + 4.0));
            let jar = r > 0.36;
            let half = select(23.0, 25.0, jar);
            let tall = select(46.0, 78.0 + 34.0 * hash(vec2f(slot, 9.0)), jar);
            if (abs(c.x) < half && c.y > -tall) {
                if (jar) {
                    // Szklo, w srodku makaron, kasza albo herbata, na gorze zakretka.
                    let fill = tall * (0.35 + 0.45 * hash(vec2f(slot, f32(n))));
                    let kind = hash(vec2f(slot, f32(n) + 11.0));
                    var c0 = mix(vec3f(0.88, 0.70, 0.32), vec3f(0.55, 0.30, 0.16), step(0.4, kind));
                    c0 = mix(c0, vec3f(0.42, 0.50, 0.22), step(0.72, kind));
                    col = mix(col * 0.75, lin(vec3f(0.62, 0.75, 0.75)), 0.35);
                    if (-c.y < fill && abs(c.x) < half - 3.0) { col = lin(c0 * (0.8 + 0.3 * hash(floor(q / 4.0)))) * round_(c.x, half); }
                    if (abs(c.x + 14.0) < 2.5 && -c.y < tall - 20.0 && -c.y > 8.0) { col = lin(vec3f(0.93, 0.95, 0.92)); }
                    if (-c.y > tall - 13.0) { col = lin(vec3f(0.72, 0.27, 0.20)) * round_(c.x, half); }
                } else { col = lin(mix(vec3f(0.30, 0.52, 0.60), vec3f(0.92, 0.80, 0.55), step(0.18, r))) * round_(c.x, half); }
            }
            if (!jar) {
                let ear = length(c - vec2f(25.0, -24.0));
                if (c.x > 22.0 && ear > 7.0 && ear < 13.0) { col = lin(mix(vec3f(0.30, 0.52, 0.60), vec3f(0.92, 0.80, 0.55), step(0.18, r))) * 0.8; }
            }
        }
    }

    // --- drazek z chochla, lopatka i patelnia ---
    if (inbox(q, vec2f(1255.0, -430.0), vec2f(1800.0, -423.0))) { col = lin(vec3f(0.72, 0.73, 0.72)) * select(0.6, 1.2, q.y < -427.0); }
    for (var n = 0; n < 5; n++) {
        let c = q - vec2f(1310.0 + 105.0 * f32(n), -423.0);
        let long = 118.0 + 16.0 * f32((n * 3) % 4);
        if (n == 4) {
            if (abs(c.x) < 7.0 && c.y > 0.0 && c.y < 92.0) { col = lin(vec3f(0.16, 0.14, 0.14)); }
            let d = length(c - vec2f(0.0, 142.0));
            if (d < 58.0) { col = lin(vec3f(0.12, 0.12, 0.13)) * select(1.0, 2.2, d > 52.0) * (1.0 + 0.7 * step(c.x + c.y, 118.0) * step(d, 44.0)); }
            continue;
        }
        if (abs(c.x) < 4.0 && c.y > 0.0 && c.y < long) { col = select(lin(vec3f(0.70, 0.72, 0.72)), wood(q.yx, vec3f(0.46, 0.29, 0.16), vec3f(0.66, 0.45, 0.26), p), n % 2 == 1) * select(0.8, 1.2, c.x < 0.0); }
        let e = c - vec2f(0.0, long + 16.0);
        if (n == 0 && length(e * vec2f(1.0, 1.15)) < 25.0) { col = lin(vec3f(0.66, 0.68, 0.68)) * round_(e.x, 25.0); }
        if (n == 1 && abs(e.x) < 19.0 && abs(e.y) < 28.0) { col = wood(q.yx, vec3f(0.46, 0.29, 0.16), vec3f(0.66, 0.45, 0.26), p); if (abs(abs(e.x) - 6.0) < 2.5 && abs(e.y) < 18.0) { col *= 0.45; } }
        if (n == 2) { let f = length(e * vec2f(1.35, 0.85)); if (f < 27.0 && (abs(f - 24.0) < 3.0 || abs(abs(e.x) - 8.0) < 1.6 || abs(e.x) < 1.6)) { col = lin(vec3f(0.74, 0.76, 0.76)); } }
        if (n == 3 && length(e * vec2f(1.2, 0.85)) < 25.0) { col = wood(q.yx, vec3f(0.50, 0.32, 0.18), vec3f(0.70, 0.49, 0.29), p) * round_(e.x, 25.0); }
    }

    // --- na blacie: deska z chlebem po prawej, mlynek i puszka po lewej ---
    let d = q - vec2f(1560.0, 0.0);
    if (inbox(d, vec2f(-130.0, -16.0), vec2f(150.0, 0.0))) { col = wood(q, vec3f(0.55, 0.36, 0.20), vec3f(0.76, 0.55, 0.33), p); }
    let loaf = (d - vec2f(0.0, -16.0)) / vec2f(98.0, 66.0);
    if (d.y < -16.0 && length(loaf) < 1.0) {
        col = lin(mix(vec3f(0.44, 0.22, 0.09), vec3f(0.80, 0.52, 0.24), bands(clamp(-loaf.y * 0.9 - loaf.x * 0.2 + 0.2 * vnoise(d * 0.1), 0.0, 1.0), 5.0, p)));
        if (abs(fract((d.x + d.y * 0.5) / 46.0) - 0.5) < 0.07 && loaf.y < -0.45) { col = lin(vec3f(0.90, 0.74, 0.48)); }
    }
    let can = q - vec2f(300.0, 0.0);
    if (abs(can.x) < 48.0 && can.y > -128.0) {
        col = lin(vec3f(0.24, 0.42, 0.40)) * round_(can.x, 48.0);
        if (can.y > -92.0 && can.y < -38.0) { col = lin(vec3f(0.90, 0.84, 0.68)) * round_(can.x, 48.0); }
        if (can.y < -112.0) { col = lin(vec3f(0.75, 0.74, 0.70)) * round_(can.x, 48.0); }
        let tea = length((can - vec2f(0.0, -65.0)) * vec2f(0.6, 1.2) + vec2f(0.0, can.x * 0.2));
        if (tea < 14.0) { col = lin(vec3f(0.30, 0.45, 0.18)); }
    }
    let mill = q - vec2f(420.0, 0.0);
    if (mill.y > -108.0 && abs(mill.x) < 15.0 + 8.0 * cos(mill.y * 0.075)) { col = wood(q.yx, vec3f(0.30, 0.16, 0.08), vec3f(0.48, 0.28, 0.15), p) * round_(mill.x, 23.0); }
    if (length(mill - vec2f(0.0, -114.0)) < 9.0) { col = lin(vec3f(0.78, 0.74, 0.60)); }
    // Cien pod szafkami i przy blacie, a z czajnika bije swiatlo.
    col *= 0.62 + 0.38 * smoothstep(0.0, -70.0, q.y) * 1.0;
    return col * (0.62 + light * 0.30);
}

// Pod grunt wchodzi blat i fronty szafek.
fn counter(p: vec2i) -> vec3f {
    let q = vec2f(f32(p.x), f32(p.y) - view.ground);
    if (q.y < 46.0) {
        let c = wood(q, vec3f(0.44, 0.27, 0.15), vec3f(0.68, 0.46, 0.27), p);
        return c * select(select(0.85, 1.3, q.y < 7.0), 0.5, q.y > 39.0);
    }
    let wide = 384.0;
    let id = floor(q.x / wide);
    let c = vec2f(q.x - id * wide, q.y - 46.0);
    let shade = mix(0.55, 1.0, smoothstep(0.0, 34.0, c.y));
    let paint = lin(mix(vec3f(0.27, 0.42, 0.42), vec3f(0.33, 0.50, 0.48), bands(vnoise(q * vec2f(0.02, 0.006)), 4.0, p)));
    if (id == 2.0) {
        // Piekarnik pod czajnikiem: pokretla i szyba.
        var o = lin(vec3f(0.62, 0.63, 0.62)) * (0.9 + 0.1 * hash(vec2f(0.0, q.y)));
        for (var n = 0; n < 5; n++) {
            let k = length(c - vec2f(64.0 + 64.0 * f32(n), 40.0));
            if (k < 18.0) { o = lin(vec3f(0.14, 0.14, 0.15)) * select(1.0, 2.4, k > 14.0); }
            if (k < 13.0 && abs(c.x - 64.0 - 64.0 * f32(n)) < 2.0 && c.y < 40.0) { o = lin(vec3f(0.9, 0.9, 0.85)); }
        }
        if (inbox(c, vec2f(30.0, 84.0), vec2f(354.0, 98.0))) { o = lin(vec3f(0.80, 0.81, 0.80)) * select(0.6, 1.1, c.y < 91.0); }
        if (inbox(c, vec2f(34.0, 122.0), vec2f(350.0, 330.0))) {
            o = lin(vec3f(0.10, 0.09, 0.09)) + lin(vec3f(0.60, 0.30, 0.10)) * 0.5 * exp(-length((c - vec2f(192.0, 226.0)) / vec2f(150.0, 80.0)));
            if (abs(c.y - 232.0) < 2.0) { o = lin(vec3f(0.45, 0.42, 0.38)); }
            if (fract((c.x + c.y) / 260.0) < 0.10) { o += vec3f(0.03); }
        }
        if (c.x < 4.0 || c.x > wide - 4.0) { o *= 0.35; }
        return o * shade;
    }
    var f = paint;
    // Szuflada, pod nia drzwiczki z ramka.
    let low = c.y > 104.0;
    let a = select(vec2f(14.0, 12.0), vec2f(14.0, 114.0), low);
    let b = select(vec2f(wide - 14.0, 96.0), vec2f(wide - 14.0, 560.0), low);
    let e = min(min(c.x - a.x, b.x - c.x), min(c.y - a.y, b.y - c.y));
    if (e < 0.0) { f *= 0.62; } else if (e < 4.0) { f *= 1.35; } else if (abs(e - 34.0) < 3.0 && low) { f *= 0.66; }
    let knob = select(length((c - vec2f(192.0, 54.0)) * vec2f(0.28, 1.0)), length(c - vec2f(select(58.0, wide - 58.0, i32(id) % 2 == 0), 178.0)), low);
    if (knob < 9.0) { f = lin(vec3f(0.80, 0.66, 0.36)) * select(0.7, 1.2, knob < 6.0); }
    return f * shade;
}
