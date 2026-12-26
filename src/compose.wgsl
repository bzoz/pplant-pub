// Skladanie obrazu: tlo, material w swietle, gaz, poswiata i przeniesienie na ekran.
// Wszystko w liniowym HDR (1,0 = biel papieru). Dolaczany za view.wgsl.

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var tex_a: texture_2d<f32>;
@group(0) @binding(3) var tex_b: texture_2d<f32>;
@group(0) @binding(4) var tex_c: texture_2d<f32>;
@group(0) @binding(5) var tex_d: texture_2d<f32>;
@group(0) @binding(6) var tex_e: texture_2d<f32>;
@group(0) @binding(7) var tex_f: texture_2d<f32>;
@group(0) @binding(8) var tex_g: texture_2d<f32>;

struct FV { @builtin(position) at: vec4f, @location(0) uv: vec2f };
@vertex
fn full_vs(@builtin(vertex_index) v: u32) -> FV {
    let c = vec2f(f32((v << 1u) & 2u), f32(v & 2u));
    var o: FV;
    o.at = vec4f(c.x * 2.0 - 1.0, 1.0 - c.y * 2.0, 0.0, 1.0);
    o.uv = c;
    return o;
}

// Uporzadkowany raster 4x4: przejscia tonalne z malej liczby odcieni.
fn bayer(p: vec2i) -> f32 {
    let a = p & vec2i(1);
    let b = (p >> vec2u(1u)) & vec2i(1);
    let m = (a.x ^ a.y) * 8 + a.y * 4 + (b.x ^ b.y) * 2 + b.y;
    return (f32(m) + 0.5) / 16.0;
}
fn steps(v: f32, n: f32, p: vec2i) -> f32 { return floor(v * n + bayer(p)) / n; }
// Prawie ostre progi: raster tylko na waskiej granicy miedzy tonami.
fn bands(v: f32, n: f32, p: vec2i) -> f32 { return floor(v * n + 0.5 + (bayer(p) - 0.5) * 0.35) / n; }

// Swierki: kazdy w swoim pasku, poszarpany z bokow.
fn spruce(x: f32, up: f32, width: f32, tall: f32, seed: f32) -> bool {
    for (var k = -1; k <= 1; k++) {
        let t = floor(x / width) + f32(k);
        let h = tall * (0.45 + 0.75 * hash(vec2f(t, seed)));
        let cx = (t + 0.2 + 0.6 * hash(vec2f(t, seed + 1.0))) * width;
        let d = h - up;
        if (d > 0.0 && abs(x - cx) < d * 0.15 + (d % 7.0) * 0.55 + 0.6) { return true; }
    }
    return false;
}

// Noc nad elektrownia. Warstwy przesuwaja sie wolniej od swiata, dal jest jasniejsza.
fn backdrop(p: vec2i, light: vec3f) -> vec3f {
    let g = view.ground;
    let pan = 0.0;
    let f = vec2f(p);
    let y = f.y / g;
    let k = bands(clamp(y, 0.0, 1.0), 22.0, p);
    var col = mix(vec3f(0.030, 0.050, 0.105), vec3f(0.065, 0.165, 0.235), smoothstep(0.0, 0.5, k));
    col = mix(col, vec3f(0.225, 0.385, 0.395), smoothstep(0.4, 0.82, k));
    col = lin(mix(col, vec3f(0.66, 0.50, 0.38), smoothstep(0.72, 1.0, k) * 0.75));
    let star = hash(f + 0.5);
    if (star > 0.9985 && y < 0.6) { col += vec3f(0.30, 0.38, 0.42) * (1.0 - y / 0.6) * hash(f.yx) * (0.7 + 0.3 * sin(view.time * 2.0 + star * 9e4)); }

    let sx = f.x + floor(pan * 0.94);
    // Ksiezyc.
    let m = vec2f(sx - 1500.0 - floor(pan * 0.94) + pan * 0.94, f.y - 190.0);
    let md = length(m);
    if (md < 31.0) {
        let crater = vnoise(m * 0.13 + 40.0) * 0.7 + vnoise(m * 0.33 + 9.0) * 0.3;
        col = lin(mix(vec3f(0.62, 0.74, 0.72), vec3f(0.90, 0.95, 0.86), bands(clamp(crater * 1.3 + m.x * 0.010, 0.0, 1.0), 4.0, p)));
    } else { col += lin(vec3f(0.30, 0.42, 0.44)) * 0.35 * exp(-(md - 31.0) / 55.0); }
    // Pasma chmur, podswietlone od horyzontu i od wybuchu.
    let drift = floor(view.time * 1.2);
    let cp = vec2f((sx + drift) * 0.0042, f.y * 0.017);
    let c0 = fbm(cp + vec2f(3.0, 0.0));
    let cover = c0 - 0.50 - 0.22 * exp(-max(md - 20.0, 0.0) / 60.0) + 0.10 * smoothstep(0.1, 0.6, y) - 0.25 * smoothstep(0.78, 0.95, y);
    if (cover > 0.0) {
        let lower = fbm(cp + vec2f(3.0, 0.11));
        let lit = clamp((c0 - lower) * 4.5 + 0.35, 0.0, 1.0);
        let tone = bands(lit, 3.0, p);
        let dark = mix(vec3f(0.055, 0.085, 0.150), vec3f(0.16, 0.26, 0.31), y);
        let bright = mix(vec3f(0.14, 0.24, 0.32), vec3f(0.62, 0.52, 0.44), smoothstep(0.35, 0.85, y));
        col = mix(col, lin(mix(dark, bright, tone)), step(0.03, cover) * 0.5 + step(0.075, cover) * 0.4);
        col += light * lin(vec3f(0.42)) * tone * 0.16;
    }
    col += light * vec3f(0.014, 0.016, 0.018);

    // Dalekie wzgorza.
    let hx = f.x + floor(pan * 0.80);
    let hills = g - 96.0 - vnoise(vec2f(hx * 0.006, 3.0)) * 78.0 - vnoise(vec2f(hx * 0.031, 9.0)) * 14.0;
    if (f.y > hills) { col = lin(mix(vec3f(0.150, 0.265, 0.300), vec3f(0.27, 0.34, 0.33), bands(clamp((f.y - hills) / 130.0, 0.0, 1.0), 6.0, p))) + light * 0.05; }

    // Zaklady: hale, kominy, swiatelka.
    let ax = f.x + floor(pan * 0.42);
    let tile = floor(ax / 58.0);
    let ux = ax - tile * 58.0;
    let r1 = hash(vec2f(tile, 4.0));
    let up = g - f.y;
    let hall = 54.0 + 46.0 * r1 + select(0.0, 9.0 * step(0.5, fract(ux / 19.0)), r1 > 0.55);
    let pipe = r1 < 0.45 && abs(ux - 18.0 - 22.0 * r1) < 4.0 && up < 128.0 + 90.0 * hash(vec2f(tile, 8.0));
    if (up < hall || pipe) {
        col = lin(mix(vec3f(0.060, 0.105, 0.135), vec3f(0.120, 0.180, 0.190), smoothstep(90.0, 0.0, up) * 0.8)) + light * 0.06;
        if (pipe && up >= hall && fract(up / 34.0) < 0.35) { col = lin(vec3f(0.20, 0.12, 0.12)) + light * 0.06; }
        let w = floor(vec2f(ux / 6.0, up / 9.0));
        if (!pipe && up < hall - 9.0 && up > 34.0 && fract(ux / 6.0) < 0.6 && fract(up / 9.0) < 0.5 && hash(w + tile * 13.0) > 0.80 && hash(w.yx + tile * 7.0 + 3.0) >= view.dim) {
            col = lin(vec3f(0.86, 0.62, 0.30)) * 0.8;
        }
    }

    // Slupy wysokiego napiecia.
    let px = f.x + floor(pan * 0.28) + 60.0;
    let pt = floor(px / 330.0);
    let u = px - pt * 330.0 - 165.0;
    let mast = 176.0;
    let half = select(3.0 + (mast - up) * 0.10, 2.0, up > 118.0);
    var line = false;
    if (up < mast) {
        line = abs(abs(u) - half) < 1.0 || (up < 118.0 && abs(abs(u) - abs(fract(up / 24.0) * 2.0 - 1.0) * half) < 0.8);
        for (var i = 0; i < 3; i++) {
            let arm = 122.0 + f32(i) * 20.0;
            let reach = 30.0 - f32(i) * 6.0;
            line = line || (abs(u) < reach && abs(up - arm - (reach - abs(u)) * 0.15) < 1.0) || (abs(abs(u) - reach) < 1.0 && up < arm && up > arm - 6.0);
        }
    }
    for (var i = 0; i < 3; i++) {
        let arm = 116.0 + f32(i) * 20.0;
        let reach = 30.0 - f32(i) * 6.0;
        let span = 165.0 - abs(u);
        let sag = 26.0 * (1.0 - pow(span / (165.0 - reach), 2.0));
        line = line || (abs(u) > reach && abs(up - arm + sag) < 0.6);
    }
    if (line) { col = lin(vec3f(0.045, 0.080, 0.100)) + light * 0.05; }

    // Las tuz za ogrodzeniem.
    let wx = f.x + floor(pan * 0.12);
    if (spruce(wx + 400.0, up, 15.0, 66.0, 21.0) || up < 14.0) { col = lin(vec3f(0.046, 0.082, 0.090)) + light * vec3f(0.035, 0.045, 0.035); }
    if (spruce(wx + 900.0, up, 21.0, 46.0, 33.0) || up < 9.0) { col = lin(vec3f(0.026, 0.050, 0.056)) + light * vec3f(0.030, 0.040, 0.028); }
    // Ogrodzenie z drutem.
    let post = fract(f.x / 26.0) * 26.0;
    if (up < 21.0 && (post < 2.0 || (up > 3.0 && (abs(up - 19.0) < 0.6 || abs(up - 15.0) < 0.6 || (((f.x + up) % 5.0 < 1.0 || (f.x - up + 4000.0) % 5.0 < 1.0) && up < 13.0))))) {
        col = mix(col, lin(vec3f(0.14, 0.19, 0.19)) + light * 0.10, 0.6);
    }
    return col;
}

// Pod woda: swiatlo z gory, plywajace drobiny, lawice ryb i dno. Wszystko zostaje za rufa, blizsze szybciej.
fn deep(p: vec2i, light: vec3f) -> vec3f {
    let f = vec2f(p);
    let y = clamp(f.y / SCENE.y, 0.0, 1.0);
    let k = bands(clamp(y, 0.0, 1.0), 26.0, p);
    var col = mix(vec3f(0.090, 0.390, 0.470), vec3f(0.040, 0.185, 0.285), smoothstep(0.0, 0.45, k));
    col = mix(col, vec3f(0.018, 0.062, 0.120), smoothstep(0.35, 0.95, k));
    let slant = f.x + f.y * 0.42;
    let ray = vnoise(vec2f(slant * 0.0055, view.time * 0.06)) * 0.65 + vnoise(vec2f(slant * 0.019, 7.0 - view.time * 0.09)) * 0.35;
    col += vec3f(0.10, 0.22, 0.21) * bands(smoothstep(0.45, 0.85, ray), 5.0, p) * pow(1.0 - y, 1.7);
    // Lawice.
    let fx = vec2f(f.x - floor(view.sail * 0.22 - view.time * 9.0), f.y);
    let row = floor(fx.y / 17.0);
    let fx2 = vec2f(fx.x + 30.0 * hash(vec2f(row, 2.0)), fx.y);
    let cell = floor(fx2 / vec2f(30.0, 17.0));
    if (vnoise(cell * vec2f(0.11, 0.16) + 40.0) > 0.82 && hash(cell) > 0.5) {
        let at = fx2 - (cell + 0.5) * vec2f(30.0, 17.0) - (vec2f(hash(cell + 5.0), hash(cell + 8.0)) - 0.5) * vec2f(14.0, 9.0);
        let tail = at.x > 5.0 && at.x < 9.0 && abs(at.y) < (at.x - 4.0) * 0.7;
        if (length(at * vec2f(0.38, 1.0)) < 2.5 || tail) { col = mix(col, vec3f(0.42, 0.62, 0.66), 0.55); }
    }
    // Dno: dwa grzbiety.
    for (var n = 0; n < 2; n++) {
        let l = f32(n);
        let x = f.x - floor(view.sail * (0.10 + 0.16 * l));
        let top = SCENE.y - 165.0 + 95.0 * l - vnoise(vec2f(x * 0.0045, 3.0 + 9.0 * l)) * 150.0 - vnoise(vec2f(x * 0.026, 11.0 + l)) * 22.0;
        if (f.y > top) { col = mix(vec3f(0.024, 0.090, 0.140), vec3f(0.012, 0.045, 0.078), l) * (1.0 + 0.5 * bands(clamp(1.0 - (f.y - top) / 60.0, 0.0, 1.0), 4.0, p)); }
    }
    // Drobiny.
    for (var n = 0; n < 3; n++) {
        let l = f32(n);
        let size = 46.0 + 34.0 * l;
        let q = vec2f(f.x - view.sail * (0.35 + 0.35 * l), f.y - view.time * (3.0 + 2.0 * l));
        let c = floor(q / size);
        let at = q - (c + 0.15 + 0.7 * vec2f(hash(c + l * 7.0), hash(c + 3.0 + l * 7.0))) * size;
        if (hash(c + 19.0) > 0.45 && max(abs(at.x), abs(at.y)) < 0.8 + 0.5 * l) { col += vec3f(0.16, 0.24, 0.25) * (0.35 + 0.65 * hash(c + 2.0)) * (1.0 - 0.6 * y); }
    }
    return lin(col) + light * vec3f(0.020, 0.040, 0.045);
}

// Zdzbla trawy wystajace nad grunt.
fn grass(p: vec2i) -> f32 {
    let up = view.ground - f32(p.y);
    let h = floor(hash(vec2f(f32(p.x), 1.0)) * hash(vec2f(floor(f32(p.x) / 7.0), 2.0)) * 8.0);
    return step(up, h);
}
fn soil(p: vec2i, scorch: f32) -> vec3f {
    let f = vec2f(p);
    let deep = f.y - view.ground;
    let turf = 3.0 + floor(hash(vec2f(f.x, 1.0)) * 4.0);
    if (deep < turf) {
        let green = mix(vec3f(0.17, 0.27, 0.13), vec3f(0.38, 0.50, 0.20), bands(hash(f) * 0.6 + 0.4 - deep * 0.10, 4.0, p));
        return lin(mix(green, vec3f(0.09, 0.075, 0.070), scorch));
    }
    // Rura kanalizacyjna w przekroju podluznym.
    let pipe = deep - 42.0;
    if (abs(pipe) < 5.0) {
        let joint = f.x % 74.0 < 5.0;
        if (abs(pipe) < 4.0 || joint) { return lin(mix(vec3f(0.14, 0.12, 0.13), vec3f(0.42, 0.34, 0.29), bands(clamp(0.75 - (pipe + 5.0) / 11.0, 0.0, 1.0), 4.0, p)) * select(1.0, 1.2, joint)); }
    }
    let size = vec2f(0.085, 0.14);
    let stone = vnoise(f * size + 7.0);
    if (stone > 0.775) {
        let lit = stone - vnoise((f + vec2f(1.5, -2.5)) * size + 7.0);
        return lin(mix(vec3f(0.155, 0.140, 0.150), vec3f(0.40, 0.375, 0.36), bands(clamp(0.45 + lit * 5.0, 0.0, 1.0), 3.0, p)));
    }
    if (stone > 0.75) { return lin(vec3f(0.085, 0.060, 0.060)); }
    let layer = deep + 7.0 * vnoise(vec2f(f.x * 0.02, 5.0));
    let top = mix(vec3f(0.150, 0.100, 0.075), vec3f(0.270, 0.180, 0.120), step(9.0, layer));
    let v = bands(clamp(vnoise(f * vec2f(0.06, 0.16)) * 0.7 + hash(f) * 0.35, 0.0, 1.0), 4.0, p);
    return lin(mix(top * 0.62, mix(top, vec3f(0.33, 0.215, 0.145), step(26.0, layer)) * 1.08, v));
}


// a kolor, b zar, c gaz, d swiatlo, e kierunek swiatla, f material, g nachylenie
@fragment
fn compose_fs(i: FV) -> @location(0) vec4f {
    let p = vec2i(i.at.xy);
    let uv = i.at.xy / SCENE;
    let base = textureLoad(tex_a, p, 0);
    let glow = textureLoad(tex_b, p, 0).rgb;
    let gas = textureSampleLevel(tex_c, samp, uv, 0.0);
    var light = min(textureSampleLevel(tex_d, samp, uv, 0.0).rgb * 4.6, vec3f(7.0));
    // Tuz przy strumieniu silnika blacha nie ma swiecic jak neon.
    if (view.space > 0.5) { light /= 1.0 + 0.32 * max(lum(light) - 0.7, 0.0); }
    let dir = textureSampleLevel(tex_e, samp, uv, 0.0).xy;
    let m = textureLoad(tex_f, p, 0);
    let bump = textureLoad(tex_g, p, 0).xy;
    let air = max(light - 1.0, vec3f(0.0));
    let ground = i.at.y >= view.ground;
    let near = length(i.at.xy * 0.5 - view.blast);
    let scorch = step(0.0, view.since) * smoothstep(0.0, 0.4, max(view.since, 0.0)) * smoothstep(210.0, 40.0, near + 60.0 * hash(vec2f(p)));
    let wet = water(m);
    let moon = select(vec2f(0.45, -0.75), vec2f(-0.74, -0.47), view.space > 0.5);

    var col: vec3f;
    if (ground) { col = soil(p, scorch) * (0.42 + light * 0.9); }
    else if (view.space > 0.5) { col = space(p); }
    else if (view.sea > 0.5) { col = deep(p, min(air, vec3f(6.0))); }
    else { col = backdrop(p, min(air, vec3f(6.0))); }
    if (!ground && grass(p) > 0.0) {
        col = lin(mix(mix(vec3f(0.22, 0.33, 0.15), vec3f(0.42, 0.55, 0.23), hash(vec2f(p))), vec3f(0.06, 0.05, 0.05), scorch)) * (0.35 + light);
    }
    if (base.a > 0.0) {
        // Krawedz zwrocona do swiatla jest jasniejsza.
        let rim = max(dot(bump, dir), 0.0);
        let l = select(0.30, 0.42, wet) + light * (0.85 + 1.6 * rim) + vec3f(0.36, 0.45, 0.50) * dot(bump, moon) * 0.55;
        col = col * (1.0 - base.a) + base.rgb * max(l, vec3f(0.08));
    }
    col += glow;

    // Gaz: grubosc, kierunek powierzchni klebow i kilka odcieni.
    let s2 = vec4f(1.7, 3.0, 1.8, 0.0);
    let thick = dot(gas, s2);
    if (thick > 0.03 && !ground && !solid(m)) {
        let e = 1.0 / SCENE;
        let g1 = vec2f(
            dot(textureSampleLevel(tex_c, samp, uv - vec2f(4.0, 0.0) * e, 0.0) - textureSampleLevel(tex_c, samp, uv + vec2f(4.0, 0.0) * e, 0.0), s2),
            dot(textureSampleLevel(tex_c, samp, uv - vec2f(0.0, 4.0) * e, 0.0) - textureSampleLevel(tex_c, samp, uv + vec2f(0.0, 4.0) * e, 0.0), s2));
        let g2 = vec2f(
            dot(textureSampleLevel(tex_c, samp, uv - vec2f(14.0, 0.0) * e, 0.0) - textureSampleLevel(tex_c, samp, uv + vec2f(14.0, 0.0) * e, 0.0), s2),
            dot(textureSampleLevel(tex_c, samp, uv - vec2f(0.0, 14.0) * e, 0.0) - textureSampleLevel(tex_c, samp, uv + vec2f(0.0, 14.0) * e, 0.0), s2));
        let g = g1 * 0.5 + g2 * 0.6;
        let n = g / (length(g) + 1.1);
        let share = vec3f(gas.x * 1.7, gas.y * 3.0, gas.z * 1.8) / thick;
        let white = select(lin(vec3f(0.86, 0.90, 0.91)), lin(vec3f(0.62, 0.86, 0.90)), wet);
        let albedo = white * share.x + lin(vec3f(0.17, 0.155, 0.165)) * share.y + lin(vec3f(0.50, 0.42, 0.34)) * share.z;
        var l = light * (0.62 + 1.10 * dot(n, dir)) + vec3f(0.36, 0.45, 0.50) * (0.70 + 0.80 * dot(n, moon));
        if (wet) { l = min(l, vec3f(1.5)); }
        let bright = max(lum(max(l, vec3f(0.02))), 0.02);
        let tone = exp2(bands(log2(bright), 2.6, p));
        l = max(l, vec3f(0.02)) * tone / bright;
        let a = bands(1.0 - exp(-thick * select(1.5, 1.0, wet)), 7.0, p);
        let front = select(1.0, 0.72, base.a > 0.0);
        let heat = bands(gas.w * (1.0 + 0.35 * dot(n, vec2f(0.0, 1.0))), 7.0, p);
        col = mix(col, albedo * l * (1.0 - 0.7 * smoothstep(0.25, 0.8, heat)) + glow * 0.6, a * front * select(1.0, 0.6, wet)) + flame(heat) * (0.35 + 0.65 * a) * 0.8 * select(1.0, 0.45, base.a > 0.0);
    }
    return vec4f(col, 1.0);
}

@fragment
fn bright_fs(i: FV) -> @location(0) vec4f {
    let c = textureSample(tex_a, samp, i.uv).rgb;
    return vec4f(min(max(c - 0.85, vec3f(0.0)), vec3f(5.0)), 1.0);
}
@fragment
fn down_fs(i: FV) -> @location(0) vec4f {
    let h = 0.5 / vec2f(textureDimensions(tex_a));
    let c = textureSample(tex_a, samp, i.uv + h * vec2f(-1.0, -1.0)) + textureSample(tex_a, samp, i.uv + h * vec2f(1.0, -1.0))
        + textureSample(tex_a, samp, i.uv + h * vec2f(-1.0, 1.0)) + textureSample(tex_a, samp, i.uv + h * vec2f(1.0, 1.0));
    return c * 0.25;
}
@fragment
fn up_fs(i: FV) -> @location(0) vec4f {
    let h = 1.0 / vec2f(textureDimensions(tex_a));
    var c = textureSample(tex_a, samp, i.uv) * 4.0;
    for (var k = 0; k < 4; k++) {
        let s = vec2f(f32(k & 1) * 2.0 - 1.0, f32(k >> 1) * 2.0 - 1.0);
        c += textureSample(tex_a, samp, i.uv + h * s) * 1.0 + textureSample(tex_a, samp, i.uv + h * vec2f(s.x + s.y, s.x - s.y) * 0.5) * 2.0;
    }
    return vec4f(c.rgb / 16.0 * 0.85, 1.0);
}

fn shoulder(c: vec3f, top: f32) -> vec3f {
    // Kolano osobno dla kazdego kanalu: jasny ogien przechodzi w zolc, a nie w roz.
    let knee = top * 0.5;
    return select(knee + (top - knee) * (1.0 - exp(-(c - knee) / (top - knee))), c, c <= vec3f(knee));
}

// Za brzegiem sceny odbija sie w te i z powrotem waski pas przy krawedzi:
// u gory samo niebo nad ksiezycem, na dole ziemia, po bokach okolica.
fn fold(w: f32, size: f32, near: f32, far: f32) -> f32 {
    let out = max(-w, w - size);
    if (out <= 0.0) { return w; }
    let band = select(far, near, w < 0.0);
    let d = band - abs(out % (2.0 * band) - band);
    return select(size - d, d, w < 0.0);
}

// a obraz, b poswiata
@fragment
fn final_fs(i: FV) -> @location(0) vec4f {
    let rel = i.at.xy - view.field.xy;
    if (any(rel < vec2f(0.0)) || any(rel >= view.field.zw)) { return vec4f(0.0, 0.0, 0.0, 1.0); }
    var w = (i.at.xy - view.org) / view.scale;
    if (view.since >= 0.0 && view.since < 1.2) {
        // Fala uderzeniowa ugina obraz jak soczewka.
        let d = w - view.blast * 2.0;
        let r = length(d) + 0.01;
        let k = (r - 60.0 - 1240.0 * (1.0 - exp(-view.since * 1.9))) / 22.0;
        w -= d / r * k * exp(-k * k) * 22.0 * exp(-view.since * 2.4);
    }
    let out = max(max(-w, w - SCENE), vec2f(0.0));
    // Pod woda nie ma czego odbijac: za brzegiem obrazu morze ciagnie sie dalej.
    let open = view.sea + view.space > 0.5 && max(out.x, out.y) > 0.0;
    let far = floor(w);
    w = vec2f(fold(w.x, SCENE.x, 240.0, 240.0), fold(w.y, SCENE.y, 110.0, 260.0));
    // Piksele maja rowna wielkosc przy kazdym powiekszeniu: ostry srodek,
    // wygladzona tylko granica miedzy sasiadami.
    let t = w - 0.5;
    let uv = (floor(t) + 0.5 + clamp((fract(t) - 0.5) * max(view.scale, 1.0) + 0.5, vec2f(0.0), vec2f(1.0))) / SCENE;
    var col = textureSampleLevel(tex_a, samp, uv, 0.0).rgb + textureSampleLevel(tex_b, samp, w / SCENE, 0.0).rgb * 0.42;
    if (view.space > 0.5) {
        // Strumien z silnika siega dalej niz obraz, wiec przy prawym brzegu rozplywa sie w tle.
        let thin = select(smoothstep(SCENE.x - 260.0, SCENE.x - 4.0, far.x), 1.0, open);
        if (thin > 0.0) { col = mix(col, space(vec2i(far)), thin); }
    } else if (open) { col = deep(vec2i(far), vec3f(0.0)); }
    col *= exp(-max(out.x, out.y) / 1100.0);
    let q = rel / view.field.zw - 0.5;
    col *= 1.0 - dot(q, q) * 0.45;
    return vec4f(shoulder(col, view.top) * view.white, 1.0);
}
