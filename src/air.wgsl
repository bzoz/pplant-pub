// Gaz do ogladania: para, dym, kurz i ogien na siatce, a w wodzie babelki. Niczego nie oddaje
// do modelu elektrowni. Predkosc w komorkach na klatke 1/60 s, komorka to 2 x 2 piksele sceny.
// Dolaczany za view.wgsl.

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var ta: texture_2d<f32>;
@group(0) @binding(3) var tb: texture_2d<f32>;
@group(0) @binding(4) var tc: texture_2d<f32>;
@group(0) @binding(5) var matter: texture_2d<f32>;
@group(0) @binding(6) var out: texture_storage_2d<rgba16float, write>;
@group(0) @binding(7) var src: texture_2d<f32>;
// Zmiana okna: przesuniecie i skala, ktorymi z nowego obrazu trafia sie w stary (0..1).
@group(0) @binding(8) var<uniform> moved: vec4f;

fn speed_at(p: vec2f) -> vec2f { return textureSampleLevel(ta, samp, p / WORLD, 0.0).xy; }
fn cell(p: vec2i) -> vec2i { return clamp(p, vec2i(0), vec2i(W, H) - 1); }
fn stuff(p: vec2i) -> vec4f { return textureLoad(matter, clamp(p * 2 + 1, vec2i(0), vec2i(SCENE) - 1), 0); }
fn floor_y() -> f32 { return view.ground * 0.5; }
// Czolo fali uderzeniowej: szybkie na poczatku, potem zwalnia.
fn front(t: f32) -> f32 { return 30.0 + 620.0 * (1.0 - exp(-t * 1.9)); }

@compute @workgroup_size(8, 8)
fn curl(@builtin(global_invocation_id) id: vec3u) {
    let p = vec2i(id.xy);
    let l = textureLoad(ta, cell(p - vec2i(1, 0)), 0).y;
    let r = textureLoad(ta, cell(p + vec2i(1, 0)), 0).y;
    let u = textureLoad(ta, cell(p - vec2i(0, 1)), 0).x;
    let d = textureLoad(ta, cell(p + vec2i(0, 1)), 0).x;
    textureStore(out, p, vec4f(0.5 * ((r - l) - (d - u)), 0.0, 0.0, 0.0));
}

@compute @workgroup_size(8, 8)
fn force(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    let p = vec2f(c) + 0.5;
    let m = stuff(c);
    let s = textureLoad(src, c, 0);
    let sea = brine(m);
    let wet = water(m) || sea;
    var v = speed_at(p - speed_at(p) * view.dt) * (1.0 - select(0.006, 0.03, wet) * view.dt);
    let gas = textureSampleLevel(tc, samp, p / WORLD, 0.0);
    // Wzmocnienie wirow, zeby kleby sie zawijaly zamiast rozmywac.
    let h = 1.0 / WORLD;
    let w0 = textureLoad(tb, c, 0).x;
    let g = vec2f(
        abs(textureSampleLevel(tb, samp, (p + vec2f(1.5, 0.0)) * h, 0.0).x) - abs(textureSampleLevel(tb, samp, (p - vec2f(1.5, 0.0)) * h, 0.0).x),
        abs(textureSampleLevel(tb, samp, (p + vec2f(0.0, 1.5)) * h, 0.0).x) - abs(textureSampleLevel(tb, samp, (p - vec2f(0.0, 1.5)) * h, 0.0).x));
    let n = g / (length(g) + 0.02);
    v += clamp(vec2f(n.y, -n.x) * w0 * 0.22, vec2f(-1.5), vec2f(1.5)) * view.dt;
    // Goracy gaz idzie w gore, kurz siada, u gory wieje. Babelki w wodzie wznosza sie szybciej.
    // W kosmosie nic nie ciazy i nie wieje.
    if (view.space < 0.5) { v.y += (0.012 * gas.z - select(0.013, 0.05, wet) * min(gas.x, 1.2) - 0.05 * min(gas.w, 2.0) - 0.006 * gas.y) * view.dt; }
    // Okret opada, wiec to, co wisi w morzu, ucieka wzgledem niego w gore.
    if (sea) { v += (vec2f(view.wash.x, -view.sink.w) - v) * 0.03 * view.dt * min(gas.x + gas.z, 1.0); v.y -= 0.012 * gas.z * view.dt; }
    let open = m.a < 0.5 && !sea;
    if (open && view.space < 0.5) {
        let wind = 0.55 * smoothstep(floor_y(), 60.0, p.y);
        v.x += (wind - v.x) * 0.004 * view.dt * min(gas.x + gas.y + gas.z, 1.0);
    }
    // Srednie zawirowania: bez nich para szlaby w gore gladkim jezykiem.
    let q = p * 0.042 + vec2f(view.frame * 0.006, view.frame * 0.017);
    let psi = vnoise(q);
    let twist = vec2f(vnoise(q + vec2f(0.0, 0.15)) - psi, psi - vnoise(q + vec2f(0.15, 0.0)));
    v += twist * select(0.9, 0.5, wet) * min(gas.x + gas.y + gas.w, 1.0) * view.dt;
    // Przeplyw z modelu: w rurach i skraplaczu.
    if (m.a > 0.5 && dot(m.xy, m.xy) > 1.0e-6) { v = mix(v, m.xy * (0.75 + 0.5 * vnoise(p * 0.2 - m.xy * view.frame * 0.2)), 0.35 * min(view.dt, 1.0)); }
    var div = 0.0;
    if (s.a > 0.0) {
        v = mix(v, s.xy / s.a * (0.7 + 0.6 * vnoise(p * 0.3 + view.frame * 0.7)), min(s.a, 1.0));
        div = s.z;
    }
    if (view.since >= 0.0) {
        let d = p - view.blast;
        let r = length(d) + 0.01;
        let off = (r - front(view.since)) / 16.0;
        // Kwadrat wprost: `pow` z ujemnej liczby na niektorych kartach nie jest liczba.
        let band = exp(-off * off) * exp(-view.since * 2.6);
        v += d / r * band * 5.0 * view.dt;
    }
    var hard = 0.0;
    if (solid(m)) { v = vec2f(0.0); div = 0.0; hard = 1.0; }
    if (p.y >= floor_y() - 1.0) { v.y = min(v.y, 0.0); }
    textureStore(out, c, vec4f(clamp(v, vec2f(-30.0), vec2f(30.0)), div, hard));
}

@compute @workgroup_size(8, 8)
fn diverge(@builtin(global_invocation_id) id: vec3u) {
    let p = vec2i(id.xy);
    let l = textureLoad(ta, cell(p - vec2i(1, 0)), 0).x;
    let r = textureLoad(ta, cell(p + vec2i(1, 0)), 0).x;
    let u = textureLoad(ta, cell(p - vec2i(0, 1)), 0).y;
    let d = textureLoad(ta, cell(p + vec2i(0, 1)), 0).y;
    let me = textureLoad(ta, p, 0);
    textureStore(out, p, vec4f(0.5 * (r - l + d - u) - me.z, me.w, 0.0, 0.0));
}
// tb.y mowi, gdzie sa sciany: tam cisnienie bierzemy z wlasnej komorki, wiec gaz przez nie nie przejdzie.
fn pressure(p: vec2i, me: f32) -> f32 {
    if (f32(p.y) >= floor_y()) { return me; }
    if (p.x < 0 || p.y < 0 || p.x >= W) { return 0.0; }
    if (textureLoad(tb, p, 0).y > 0.5) { return me; }
    return textureLoad(ta, p, 0).x;
}
@compute @workgroup_size(8, 8)
fn relax(@builtin(global_invocation_id) id: vec3u) {
    let p = vec2i(id.xy);
    let me = textureLoad(ta, p, 0).x;
    let s = pressure(p - vec2i(1, 0), me) + pressure(p + vec2i(1, 0), me) + pressure(p - vec2i(0, 1), me) + pressure(p + vec2i(0, 1), me);
    textureStore(out, p, vec4f(0.25 * (s - textureLoad(tb, p, 0).x) * 0.9995, 0.0, 0.0, 0.0));
}
fn head(p: vec2i, me: f32) -> f32 {
    if (f32(p.y) >= floor_y()) { return me; }
    if (p.x < 0 || p.y < 0 || p.x >= W) { return 0.0; }
    if (textureLoad(ta, p, 0).w > 0.5) { return me; }
    return textureLoad(tb, p, 0).x;
}
@compute @workgroup_size(8, 8)
fn project(@builtin(global_invocation_id) id: vec3u) {
    let p = vec2i(id.xy);
    let v = textureLoad(ta, p, 0);
    let me = textureLoad(tb, p, 0).x;
    let g = 0.5 * vec2f(head(p + vec2i(1, 0), me) - head(p - vec2i(1, 0), me), head(p + vec2i(0, 1), me) - head(p - vec2i(0, 1), me));
    textureStore(out, p, vec4f((v.xy - g) * (1.0 - v.w), v.zw));
}

// Przenoszenie z poprawka MacCormacka: zostaja ostre krawedzie klebow.
@compute @workgroup_size(8, 8)
fn advect(@builtin(global_invocation_id) id: vec3u) {
    let p = (vec2f(id.xy) + 0.5) * 0.5;
    textureStore(out, id.xy, textureSampleLevel(tb, samp, (p - speed_at(p) * view.dt) / WORLD, 0.0));
}
@compute @workgroup_size(8, 8)
fn sharpen(@builtin(global_invocation_id) id: vec3u) {
    let p = (vec2f(id.xy) + 0.5) * 0.5;
    let v = speed_at(p) * view.dt;
    let back = (p - v) * 2.0;
    let q = textureLoad(tc, id.xy, 0) + 0.35 * (textureLoad(tb, id.xy, 0) - textureSampleLevel(tc, samp, (p + v) / WORLD, 0.0));
    let b = vec2i(floor(back - 0.5));
    let m = vec2i(SCENE) - 1;
    let q0 = textureLoad(tb, clamp(b, vec2i(0), m), 0);
    let q1 = textureLoad(tb, clamp(b + vec2i(1, 0), vec2i(0), m), 0);
    let q2 = textureLoad(tb, clamp(b + vec2i(0, 1), vec2i(0), m), 0);
    let q3 = textureLoad(tb, clamp(b + 1, vec2i(0), m), 0);
    textureStore(out, id.xy, clamp(q, min(min(q0, q1), min(q2, q3)), max(max(q0, q1), max(q2, q3))));
}

// Po zmianie przyblizenia gaz przechodzi na nowe okno, zamiast zbierac sie od nowa. Spoza starego okna nie ma czego wziac.
fn before(id: vec2u) -> vec4f {
    let q = (vec2f(id) + 0.5) / vec2f(textureDimensions(out)) * moved.z + moved.xy;
    let inside = all(q >= vec2f(0.0)) && all(q <= vec2f(1.0));
    return select(vec4f(0.0), textureSampleLevel(ta, samp, q, 0.0), inside);
}
@compute @workgroup_size(8, 8)
fn carry_gas(@builtin(global_invocation_id) id: vec3u) { textureStore(out, id.xy, before(id.xy)); }
@compute @workgroup_size(8, 8)
fn carry_speed(@builtin(global_invocation_id) id: vec3u) { textureStore(out, id.xy, before(id.xy) / moved.z); }
@compute @workgroup_size(8, 8)
fn keep(@builtin(global_invocation_id) id: vec3u) { textureStore(out, id.xy, textureLoad(ta, id.xy, 0)); }
@compute @workgroup_size(8, 8)
fn wipe(@builtin(global_invocation_id) id: vec3u) { textureStore(out, id.xy, vec4f(0.0)); }

// Zrodla, stygniecie i osiadanie. x para (w wodzie babelki), y dym, z kurz, w zar.
@compute @workgroup_size(8, 8)
fn react(@builtin(global_invocation_id) id: vec3u) {
    let at = vec2f(id.xy) + 0.5;
    let p = at * 0.5;
    let m = textureLoad(matter, id.xy, 0);
    if (at.y >= view.ground || solid(m)) { textureStore(out, id.xy, vec4f(0.0)); return; }
    var q = max(textureLoad(tb, id.xy, 0), vec4f(0.0));
    let dt = view.dt;
    let n = vnoise(p * 0.22 + vec2f(view.frame * 0.13, -view.frame * 0.07));
    let wet = water(m);
    if (wet) {
        // Babelki powstaja kepkami i po drodze sie skraplaja, jezeli woda jest chlodna.
        let b = m.z - 3.0;
        if (b > 0.001) {
            let spot = smoothstep(1.0 - b * 1.1, 1.12 - b, hash(floor(at / 2.0) + floor(view.frame * 0.25) * 7.0) * 0.6 + n * 0.55);
            q.x = max(q.x, spot * (0.4 + 0.7 * b));
        }
        // W chlodnej wodzie rzadka para ginie od razu, wiec mgla znad lustra jej nie zabiela.
        q.x *= 1.0 - select(0.030 + 0.12 * smoothstep(0.7, 0.1, q.x), 0.006, b > 0.001 || view.sea > 1.5) * min(dt, 1.0);
        q.y *= 1.0 - 0.08 * dt; q.z *= 1.0 - 0.08 * dt; q.w *= 1.0 - 0.2 * dt;
    } else if (m.a > 0.5 && m.z > 0.001) {
        // Mgla w obudowie (slad 0,0005 w predkosci) narasta powoli i nie zjada strumienia, ktory ja robi.
        let mist = m.x > 2.0e-4 && m.x < 9.0e-4;
        q.x = mix(q.x, m.z, select(0.07, select(0.026, 0.035, m.z > q.x), mist) * min(dt, 1.0));
    }
    if (brine(m)) {
        // Morze od razu gasi ogien, a z zaru i dymu zostaja babelki.
        q.x = min(q.x + (0.10 * q.w + 0.12 * q.y) * dt, 2.0);
        q.w *= 1.0 - 0.09 * dt; q.y *= 1.0 - 0.15 * dt;
    }
    let s = textureSampleLevel(src, samp, p / WORLD, 0.0);
    q = max(q, s * (0.55 + 0.9 * n));
    if (view.since >= 0.0) {
        // Fala idzie po gruncie i podrywa kurz.
        let x = abs(p.x - view.blast.x);
        let up = floor_y() - p.y;
        let wave = smoothstep(20.0, 0.0, abs(x - front(view.since) * 0.96)) * exp(-view.since * 1.5);
        if (m.a < 0.5) { q.z = max(q.z, wave * smoothstep(3.0 + 13.0 * n, 0.0, up) * 1.1); }
    }
    // Nierowne stygniecie: ciemne kleby z zylami ognia zamiast jednolitej plamy.
    let patch_ = 0.55 + 3.2 * smoothstep(0.42, 0.72, vnoise(p * 0.05 + vec2f(view.frame * 0.004, view.frame * 0.02)) * 0.7 + n * 0.3);
    let cool = q.w * (1.0 - exp(-(0.022 + 0.030 * q.w) * patch_ * dt)) + 0.003 * dt;
    q.y += min(cool, q.w) * 0.55 * smoothstep(0.1, 0.5, q.w);
    q.w = max(q.w - cool, 0.0);
    q.x *= 1.0 - (0.0035 + 0.006 * smoothstep(0.4, 0.0, q.x)) * dt;
    q.y *= 1.0 - 0.0040 * dt;
    q.z *= 1.0 - (0.0035 + 0.004 * smoothstep(0.4, 0.0, q.z)) * dt;
    let edge = min(min(p.x, WORLD.x - p.x), p.y);
    q *= 1.0 - 0.10 * smoothstep(12.0, 0.0, edge) * min(dt, 1.0);
    textureStore(out, id.xy, min(q, vec4f(2.0, 2.0, 1.5, 3.0)));
}
