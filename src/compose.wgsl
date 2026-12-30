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

fn day() -> f32 { return view.sky3.w; }
// Barwa dali: w nocy jedna, w dzien druga, a o swicie i zmierzchu cos pomiedzy.
fn far(night: vec3f, bright: vec3f) -> vec3f { return lin(mix(night, bright * view.tint.rgb, day())); }
// Mgla nad ziemia rano i wieczorem: gesta przy gruncie, u gory postrzepiona.
fn hazy(col: vec3f, x: f32, up: f32, much: f32) -> vec3f {
    let m = view.sky2.w * much;
    if (m <= 0.002) { return col; }
    let curl = vnoise(vec2f(x * 0.006 + view.time * 0.012, up * 0.022)) * 0.65 + vnoise(vec2f(x * 0.019 - view.time * 0.017, up * 0.05 + 7.0)) * 0.35;
    let k = m * exp(-max(up - 130.0 * curl, 0.0) / 46.0);
    return mix(col, lin(mix(view.sky2.rgb, view.sky3.rgb, 0.55)) * 0.86, min(k, 0.94));
}

// Latarnie przy drodze za ogrodzeniem: slup, lampa i stozek swiatla.
fn lamps(col: vec3f, x: f32, up: f32, on: f32) -> vec3f {
    let u = x - (floor(x / 126.0) + 0.5) * 126.0;
    var c = col;
    let sodium = vec3f(1.0, 0.56, 0.20);
    let d = vec2f(u - 9.0, up - 66.0);
    if (on > 0.0) {
        let cone = step(d.y, 0.0) * smoothstep(1.0, 0.55, abs(d.x) / (3.0 - d.y * 0.55)) * exp(d.y / 34.0);
        c += sodium * on * (0.16 * cone + 0.30 * exp(-length(d) / 9.0) + 0.05 * exp(-length(d) / 34.0));
    }
    if ((abs(u) < 1.0 && up < 68.0) || (abs(up - 68.0) < 1.0 && u > -1.0 && u < 11.0)) { c = far(vec3f(0.05, 0.08, 0.09), vec3f(0.40, 0.43, 0.44)); }
    if (abs(d.x) < 3.5 && abs(d.y) < 1.2) { c = mix(far(vec3f(0.10, 0.13, 0.14), vec3f(0.62, 0.64, 0.62)), sodium * 2.4, on); }
    return c;
}

// Niebo nad elektrownia: noc, a na dyzurze takze swit, dzien i zmierzch. Warstwy przesuwaja sie wolniej od swiata, dal jest jasniejsza.
fn backdrop(p: vec2i, light: vec3f) -> vec3f {
    let g = view.ground;
    let pan = 0.0;
    let f = vec2f(p);
    let y = f.y / g;
    let k = bands(clamp(y, 0.0, 1.0), 22.0, p);
    var col = mix(view.sky0.rgb, view.sky1.rgb, smoothstep(0.0, 0.5, k));
    col = mix(col, view.sky2.rgb, smoothstep(0.4, 0.82, k));
    col = lin(mix(col, view.sky3.rgb, smoothstep(0.72, 1.0, k) * 0.75));
    let star = hash(f + 0.5);
    if (star > 0.9985 && y < 0.6) { col += vec3f(0.30, 0.38, 0.42) * (1.0 - y / 0.6) * view.sky0.w * hash(f.yx) * (0.7 + 0.3 * sin(view.time * 2.0 + star * 9e4)); }

    let sx = f.x + floor(pan * 0.94);
    // Ksiezyc.
    let m = vec2f(sx - view.moon.x - floor(pan * 0.94) + pan * 0.94, f.y - view.moon.y);
    let md = length(m);
    let full = view.moonbeam.w;
    if (md < 31.0) {
        let crater = vnoise(m * 0.13 + 40.0) * 0.7 + vnoise(m * 0.33 + 9.0) * 0.3;
        let disc = lin(mix(vec3f(0.62, 0.74, 0.72), vec3f(0.90, 0.95, 0.86), bands(clamp(crater * 1.3 + m.x * 0.010, 0.0, 1.0), 4.0, p)));
        col = mix(col + disc * full * 0.4, disc, full);
    } else { col += lin(vec3f(0.30, 0.42, 0.44)) * 0.35 * full * full * exp(-(md - 31.0) / 55.0); }
    // Slonce: u gory male i biale, przy horyzoncie duze i pomaranczowe.
    let s = vec2f(sx, f.y) - view.sun.xy;
    let sd = length(s);
    let sol = view.sunbeam.w;
    let halo = exp(-max(sd - 20.0, 0.0) / 110.0);
    if (sol > 0.0) {
        let low = 1.0 - smoothstep(0.20, 0.72, 1.0 - view.sun.y / g);
        // Blekit wokol slonca bieleje, a przy horyzoncie zlocieje.
        let wide = mix(vec3f(0.42, 0.68, 0.86), view.sunkey.rgb * 0.75, low);
        col = mix(col, wide, sol * mix(0.55, 0.42, low) * bands(exp(-sd / 330.0), 14.0, p));
        col = mix(col, mix(vec3f(0.92, 0.97, 1.0), view.sunkey.rgb * 0.95, low), sol * 0.62 * bands(halo, 9.0, p));
        if (sd < 24.0 + 14.0 * low) { col = mix(col, view.sunbeam.rgb / 4.0 * mix(2.8, 1.85, sqrt(low)), sol); }
    }
    // Pasma chmur, podswietlone od horyzontu i od wybuchu.
    let drift = floor(view.time * 1.2 + view.cloud1.w);
    let cp = vec2f((sx + drift) * 0.0042, f.y * 0.017);
    let c0 = fbm(cp + vec2f(3.0, 0.0));
    let cover = c0 - 0.50 - 0.22 * exp(-max(md - 20.0, 0.0) / 60.0) + 0.10 * smoothstep(0.1, 0.6, y) - 0.25 * smoothstep(0.78, 0.95, y) - view.sky1.w - 0.20 * sol * halo;
    if (cover > 0.0) {
        let lower = fbm(cp + vec2f(3.0, 0.11 * view.cloud0.w));
        let lit = clamp((c0 - lower) * 4.5 + 0.35, 0.0, 1.0);
        let tone = bands(lit, 3.0, p);
        let dark = mix(view.cloud0.rgb, view.cloud1.rgb, y);
        let bright = mix(view.cloud2.rgb, view.cloud3.rgb, smoothstep(0.35, 0.85, y));
        col = mix(col, lin(mix(dark, bright, tone)), step(0.03, cover) * 0.5 + step(0.075, cover) * 0.4);
        // Brzeg chmury przed sloncem swieci.
        if (sol > 0.0) { col += view.sunkey.rgb * 0.45 * halo * tone * smoothstep(0.16, 0.03, cover); }
        col += light * lin(vec3f(0.42)) * tone * 0.16;
    }
    col += light * vec3f(0.014, 0.016, 0.018);

    // Dalekie wzgorza.
    let hx = f.x + floor(pan * 0.80);
    let hills = g - 96.0 - vnoise(vec2f(hx * 0.006, 3.0)) * 78.0 - vnoise(vec2f(hx * 0.031, 9.0)) * 14.0;
    if (f.y > hills) { 
        let slope = bands(clamp((f.y - hills) / 130.0, 0.0, 1.0), 6.0, p);
        col = far(mix(vec3f(0.150, 0.265, 0.300), vec3f(0.27, 0.34, 0.33), slope), mix(vec3f(0.33, 0.47, 0.50), vec3f(0.56, 0.68, 0.66), slope)) + light * 0.05;
        col = hazy(col, hx, g - f.y - 40.0, 0.8);
    }

    // Zaklady: hale, kominy, swiatelka.
    let ax = f.x + floor(pan * 0.42);
    let tile = floor(ax / 58.0);
    let ux = ax - tile * 58.0;
    let r1 = hash(vec2f(tile, 4.0));
    let up = g - f.y;
    let hall = 54.0 + 46.0 * r1 + select(0.0, 9.0 * step(0.5, fract(ux / 19.0)), r1 > 0.55);
    let pipe = r1 < 0.45 && abs(ux - 18.0 - 22.0 * r1) < 4.0 && up < 128.0 + 90.0 * hash(vec2f(tile, 8.0));
    if (up < hall || pipe) {
        let misty = smoothstep(90.0, 0.0, up) * 0.8;
        // W dzien kazdy dom ma swoja barwe, a kominy sa jasne.
        let own = select(mix(vec3f(0.60, 0.59, 0.56), select(vec3f(0.63, 0.49, 0.41), vec3f(0.46, 0.54, 0.58), r1 > 0.7), hash(vec2f(tile, 6.0))), vec3f(0.60, 0.61, 0.60), pipe && up >= hall);
        col = far(mix(vec3f(0.060, 0.105, 0.135), vec3f(0.120, 0.180, 0.190), misty), mix(own * (0.90 + 0.10 * step(ux, 40.0)), vec3f(0.62, 0.70, 0.71), misty * 0.6)) + light * 0.06;
        if (pipe && up >= hall && fract(up / 34.0) < 0.35) { col = far(vec3f(0.20, 0.12, 0.12), vec3f(0.72, 0.30, 0.25)) + light * 0.06; }
        let w = floor(vec2f(ux / 6.0, up / 9.0));
        if (!pipe && up < hall - 9.0 && up > 34.0 && fract(ux / 6.0) < 0.6 && fract(up / 9.0) < 0.5) {
            // Okna zapalaja sie po kolei, kazde o swojej porze.
            let on = hash(w + tile * 13.0) - 1.0 + view.dome0.w;
            col = mix(col, lin(vec3f(0.30, 0.39, 0.46) * view.tint.rgb), 0.75 * smoothstep(0.15, 0.6, day()));
            if (on > 0.0 && hash(w.yx + tile * 7.0 + 3.0) >= view.dim) { col = mix(col, lin(vec3f(0.86, 0.62, 0.30)) * 0.8, min(on / max(view.dome1.w, 1.0e-5), 1.0)); }
        }
        col = hazy(col, ax + 500.0, up - 10.0, 0.7);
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
    if (line) { col = far(vec3f(0.045, 0.080, 0.100), vec3f(0.30, 0.35, 0.37)) + light * 0.05; }

    // Las tuz za ogrodzeniem.
    let wx = f.x + floor(pan * 0.12);
    if (spruce(wx + 400.0, up, 15.0, 66.0, 21.0) || up < 14.0) {
        col = far(vec3f(0.046, 0.082, 0.090), vec3f(0.17, 0.31, 0.20) * (0.85 + 0.35 * smoothstep(10.0, 60.0, up))) + light * vec3f(0.035, 0.045, 0.035);
        col = hazy(col, wx + 900.0, up + 14.0, 0.55);
    }
    // Latarnie przy drodze. Zapalaja sie o zmierzchu, a gasna rano albo gdy miastu brakuje pradu.
    if (view.tint.w > 0.5 && up < 110.0) { col = lamps(col, wx, up, view.cloud2.w * (1.0 - view.dim)); }
    if (spruce(wx + 900.0, up, 21.0, 46.0, 33.0) || up < 9.0) { col = far(vec3f(0.026, 0.050, 0.056), vec3f(0.10, 0.22, 0.12) * (0.8 + 0.4 * smoothstep(5.0, 44.0, up))) + light * vec3f(0.030, 0.040, 0.028); }
    // Ogrodzenie z drutem.
    let post = fract(f.x / 26.0) * 26.0;
    if (up < 21.0 && (post < 2.0 || (up > 3.0 && (abs(up - 19.0) < 0.6 || abs(up - 15.0) < 0.6 || (((f.x + up) % 5.0 < 1.0 || (f.x - up + 4000.0) % 5.0 < 1.0) && up < 13.0))))) {
        col = mix(col, far(vec3f(0.14, 0.19, 0.19), vec3f(0.46, 0.49, 0.47)) + light * 0.10, 0.6);
    }
    return col;
}

// Dno, na ktore opada okret: wysokosc w pikselach sceny. Pochylone, bo okret opada rufa w dol, a obraz trzyma sie okretu.
fn bed_at(x: f32) -> f32 {
    let s = x - floor(view.sail);
    return view.ground - (x - SCENE.x * 0.5) * view.sink.z - 13.0 * vnoise(vec2f(s * 0.011, 4.0)) - 5.0 * vnoise(vec2f(s * 0.045, 9.0)) + 9.0;
}
fn bed(p: vec2i) -> vec3f {
    let f = vec2f(p);
    let s = vec2f(f.x - floor(view.sail), f.y + f.x * view.sink.z);
    let down = f.y - bed_at(f.x);
    // Zmarszczki piachu ciasniejsze w oddali, czyli przy gornym brzegu.
    let far = 1.0 / (1.0 + down * 0.035);
    let rib = vnoise(vec2f(s.x * 0.018, down * (0.05 + 0.30 * far))) * 0.6 + vnoise(vec2f(s.x * 0.07, down * (0.10 + 0.5 * far))) * 0.4;
    var c = mix(vec3f(0.115, 0.170, 0.180), vec3f(0.330, 0.375, 0.350), bands(clamp(rib * 1.2 - 0.1, 0.0, 1.0), 6.0, p));
    let stone = vnoise(s * vec2f(0.050, 0.085) + 21.0);
    if (stone > 0.83) { c = mix(vec3f(0.07, 0.105, 0.115), vec3f(0.30, 0.35, 0.35), bands(clamp(0.4 + 6.0 * (stone - vnoise((s + vec2f(1.5, -2.5)) * vec2f(0.050, 0.085) + 21.0)), 0.0, 1.0), 4.0, p)); }
    if (down < 2.0) { c *= 1.35; }
    return lin(c * mix(1.0, 0.45, smoothstep(0.0, 330.0, down)));
}

// Pod woda: swiatlo z gory, plywajace drobiny, lawice ryb i dno. Wszystko zostaje za rufa, blizsze szybciej.
fn deep(p: vec2i, light: vec3f) -> vec3f {
    // Gdy okret tonie, morze ucieka w gore i sie przechyla, a swiatla jest coraz mniej.
    let sunk = view.sea > 1.5;
    let c0 = SCENE * 0.5;
    var f = vec2f(p) - c0;
    f = vec2f(f.x - f.y * view.sink.z, f.y + f.x * view.sink.z) + c0;
    let dive = view.sink.x;
    let up = view.sink.y;
    // Tuz pod powierzchnia: nad falami jest nocne niebo.
    if (!sunk && view.sink.w > 0.0) {
        let x = f.x - floor(view.sail * 0.8);
        let top = floor(view.sink.w + 2.5 * sin(x * 0.045 + view.time * 0.7) + 1.8 * sin(x * 0.113 - view.time * 0.9));
        if (f.y < top) {
            let h = bands(clamp(1.0 - (top - f.y) / 190.0, 0.0, 1.0), 14.0, p);
            var sky = mix(vec3f(0.035, 0.070, 0.115), vec3f(0.150, 0.235, 0.270), h * h);
            let cloud = vnoise(vec2f((f.x + view.time * 1.5) * 0.008, f.y * 0.035)) * 0.7 + vnoise(vec2f((f.x + view.time * 1.5) * 0.024, f.y * 0.09)) * 0.3;
            sky = mix(sky, vec3f(0.225, 0.300, 0.330), 0.6 * bands(smoothstep(0.50, 0.78, cloud), 4.0, p));
            if (hash(f + 0.5) > 0.9985 && cloud < 0.5) { sky += 0.35; }
            return lin(sky) + light * vec3f(0.020, 0.024, 0.026);
        }
        if (f.y < top + 2.0) { return lin(vec3f(0.62, 0.78, 0.80)); }
        if (f.y < top + 5.0) { return lin(vec3f(0.24, 0.52, 0.58)); }
    }
    let y = clamp(f.y / SCENE.y, 0.0, 1.0);
    let k = bands(clamp(y, 0.0, 1.0), 26.0, p);
    var col = mix(vec3f(0.090, 0.390, 0.470), vec3f(0.040, 0.185, 0.285), smoothstep(0.0, 0.45, k));
    col = mix(col, vec3f(0.018, 0.062, 0.120), smoothstep(0.35, 0.95, k));
    col = mix(col, mix(vec3f(0.036, 0.150, 0.205), vec3f(0.012, 0.045, 0.080), smoothstep(0.0, 0.9, k)), 0.88 * dive);
    let slant = f.x + f.y * 0.42;
    let ray = vnoise(vec2f(slant * 0.0055, view.time * 0.06)) * 0.65 + vnoise(vec2f(slant * 0.019, 7.0 - view.time * 0.09)) * 0.35;
    col += vec3f(0.10, 0.22, 0.21) * bands(smoothstep(0.45, 0.85, ray), 5.0, p) * pow(1.0 - y, 1.7) * (1.0 - 0.80 * dive);
    // Lawice.
    let fx = vec2f(f.x - floor(view.sail * 0.22 - view.time * 9.0), f.y + floor(up * 0.35));
    let row = floor(fx.y / 17.0);
    let fx2 = vec2f(fx.x + 30.0 * hash(vec2f(row, 2.0)), fx.y);
    let cell = floor(fx2 / vec2f(30.0, 17.0));
    if (vnoise(cell * vec2f(0.11, 0.16) + 40.0) > 0.82 && hash(cell) > 0.5) {
        let at = fx2 - (cell + 0.5) * vec2f(30.0, 17.0) - (vec2f(hash(cell + 5.0), hash(cell + 8.0)) - 0.5) * vec2f(14.0, 9.0);
        let tail = at.x > 5.0 && at.x < 9.0 && abs(at.y) < (at.x - 4.0) * 0.7;
        if (length(at * vec2f(0.38, 1.0)) < 2.5 || tail) { col = mix(col, vec3f(0.42, 0.62, 0.66), 0.55 * (1.0 - 0.8 * dive)); }
    }
    // Dno: dwa grzbiety.
    for (var n = 0; n < 2; n++) {
        let l = f32(n);
        let x = f.x - floor(view.sail * (0.10 + 0.16 * l));
        let top = SCENE.y - 165.0 + 95.0 * l - dive * (150.0 + 90.0 * l) - vnoise(vec2f(x * 0.0045, 3.0 + 9.0 * l)) * 150.0 - vnoise(vec2f(x * 0.026, 11.0 + l)) * 22.0;
        if (f.y > top) { col = mix(vec3f(0.024, 0.090, 0.140), vec3f(0.012, 0.045, 0.078), l) * (1.0 + 0.5 * bands(clamp(1.0 - (f.y - top) / 60.0, 0.0, 1.0), 4.0, p)); }
    }
    // Drobiny.
    for (var n = 0; n < 3; n++) {
        let l = f32(n);
        let size = 46.0 + 34.0 * l;
        let q = vec2f(f.x - view.sail * (0.35 + 0.35 * l), f.y - view.time * (3.0 + 2.0 * l) + up * (0.4 + 0.3 * l));
        let c = floor(q / size);
        let at = q - (c + 0.15 + 0.7 * vec2f(hash(c + l * 7.0), hash(c + 3.0 + l * 7.0))) * size;
        if (hash(c + 19.0) > 0.45 && max(abs(at.x), abs(at.y)) < 0.8 + 0.5 * l) { col += vec3f(0.16, 0.24, 0.25) * (0.35 + 0.65 * hash(c + 2.0)) * (1.0 - 0.6 * y); }
    }
    if (sunk && f32(p.y) > bed_at(f32(p.x))) { return bed(p) * 0.6; }
    return lin(col) + light * vec3f(0.020, 0.040, 0.045);
}

// Babelki w otwartym morzu: gesta chmura to biala piana, a rzadka rozpada sie na osobne kolka z odblaskiem. x krycie, y jasnosc.
fn froth(f: vec2f, much: f32) -> vec2f {
    let mass = smoothstep(0.55, 1.5, much + 0.5 * (vnoise(f * 0.045 + vec2f(0.0, view.time * 1.3)) - 0.5));
    var o = vec2f(0.86 * mass, 0.55 + 0.45 * vnoise(f * 0.09 + vec2f(0.0, view.time * 2.4)));
    for (var n = 0; n < 3; n++) {
        let l = f32(n);
        let size = 11.0 + 8.0 * l;
        let q = f + vec2f(3.0 * sin(view.time * (2.0 + l) + f.y * 0.03) + 31.0 * l, view.time * (58.0 + 26.0 * l) + view.sink.y);
        let c = floor(q / size);
        let h = hash(c + 7.0 * l);
        if (hash(c + 40.0 + l) > 0.30 + 1.1 * much) { continue; }
        let r = size * (0.14 + 0.24 * h);
        let at = q - (c + 0.5) * size - (vec2f(hash(c + 3.0), hash(c + 5.0)) - 0.5) * (size - 2.0 * r);
        let d = length(at) - r;
        if (d > 0.0) { continue; }
        let lit = select(select(0.18, 0.75, d > -1.3), 1.0, length(at + r * 0.42) < 0.32 * r + 0.4);
        o = select(o, vec2f(max(o.x, lit * smoothstep(0.02, 0.15, much)), max(lit, 0.6)), lit > o.x * 0.8);
    }
    return o;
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


// Slonce i ksiezyc na powierzchni zwroconej w strone `n`.
fn from_sky(n: vec2f) -> vec3f {
    if (view.space > 0.5) { return vec3f(0.36, 0.45, 0.50) * dot(n, vec2f(-0.74, -0.47)); }
    return view.moonkey.rgb * dot(n, view.lean.zw) + view.sunkey.rgb * dot(n, view.lean.xy);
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
    // Za dnia i tak jest jasno, wiec niebo rozjasnia dopiero prawdziwy blask.
    let air = max(light - view.cloud3.w, vec3f(0.0));
    let sunk = view.sea > 1.5;
    // Pod okretem piach zaslania spod stepki.
    let mud = sunk && i.at.y > bed_at(i.at.x) + 10.0 + 7.0 * vnoise(vec2f((i.at.x - view.sail) * 0.03, 2.0));
    let ground = select(i.at.y >= view.ground, mud, sunk);
    let near = length(i.at.xy * 0.5 - view.blast);
    let scorch = step(0.0, view.since) * smoothstep(0.0, 0.4, max(view.since, 0.0)) * smoothstep(210.0, 40.0, near + 60.0 * hash(vec2f(p)));
    let wet = water(m);

    var col: vec3f;
    if (ground && kitchen()) { col = counter(p) * (0.55 + light * 0.5); }
    else if (sunk && i.at.y > bed_at(i.at.x)) { col = bed(p) * (0.55 + light * 0.9); }
    else if (ground) { col = soil(p, scorch) * (0.42 + 0.30 * day() + light * 0.9); }
    else if (view.space > 0.5) { col = space(p); }
    else if (view.sea > 0.5) { col = deep(p, min(air, vec3f(6.0))); }
    else if (kitchen()) { col = pantry(p, min(air, vec3f(6.0))); }
    else { col = backdrop(p, min(air, vec3f(6.0))); }
    if (!ground && !kitchen() && !sunk && grass(p) > 0.0) {
        col = lin(mix(mix(vec3f(0.22, 0.33, 0.15), vec3f(0.42, 0.55, 0.23), hash(vec2f(p))), vec3f(0.06, 0.05, 0.05), scorch)) * (0.35 + light);
    }
    if (base.a > 0.0 && !mud) {
        // Krawedz zwrocona do swiatla jest jasniejsza.
        let rim = max(dot(bump, dir), 0.0);
        let l = select(0.30, 0.42, wet) + 0.22 * view.ambient.rgb * day() + light * (0.85 + 1.6 * rim) + from_sky(bump) * 0.55;
        // O swicie i zachodzie wszystko lapie barwe nieba.
        col = col * (1.0 - base.a) + base.rgb * max(l, vec3f(0.08)) * mix(vec3f(1.0), view.tint.rgb, 0.8 * day());
    }
    if (!mud) { col += glow; }

    // Gaz: grubosc, kierunek powierzchni klebow i kilka odcieni.
    let s2 = vec4f(1.7, 3.0, 1.8, 0.0);
    let thick = dot(gas, s2);
    if (sunk && !ground && !solid(m)) {
        // Mul zasnuwa wszystko, a babelki lsnia w swietle z gory i w blasku zaru.
        let silt = bands(1.0 - exp(-2.6 * gas.z), 9.0, p);
        col = mix(col, lin(vec3f(0.30, 0.33, 0.30)) * (0.45 + light * 0.8), 0.93 * silt);
        let b = froth(i.at.xy, gas.x);
        col = mix(col, lin(vec3f(0.80, 0.95, 0.96)) * (vec3f(0.16, 0.20, 0.21) + min(light, vec3f(2.4)) * 0.62) * b.y * (1.25 - 0.6 * view.sink.x), b.x);
        col += flame(gas.w) * 0.8;
    } else if (thick > 0.03 && !ground && !solid(m)) {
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
        // Za dnia para jest i tak biala, wiec swiatla dostaje mniej: widac wtedy jej kleby.
        var l = light * (1.0 - 0.38 * day()) * (0.62 + 1.10 * dot(n, dir)) + view.ambient.rgb * 0.70 + 0.80 * from_sky(n);
        if (wet) { l = min(l, vec3f(1.5)); }
        let bright = max(lum(max(l, vec3f(0.02))), 0.02);
        let tone = exp2(bands(log2(bright), 2.6, p));
        l = max(l, vec3f(0.02)) * tone / bright;
        let a = bands(1.0 - exp(-thick * select(1.5, 1.0, wet)), 7.0, p);
        // Gesty strumien zaslania to, co za nim, i jest jasniejszy od mgly dookola.
        let jet = smoothstep(1.05, 1.7, gas.x) * select(1.0, 0.0, wet);
        let front = select(1.0, 0.72 + 0.22 * jet, base.a > 0.0);
        l += (0.10 + 0.25 * l) * jet;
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
