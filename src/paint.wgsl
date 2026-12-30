// Schemat z klockow i interfejs. Dolaczany za shape.wgsl.
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

// Materialy: 1 woda, 2 para, 3 stal, 4 wrzaca woda, 5 skraplacz, 7 beton, 8 woda w rurze (gradient), 9 uzwojenie, 10 krople
fn material(i: V) -> vec4f {
    let id = u32(i.mat.x);
    if (id == 23u) {
        let q = fluid(i);
        if (q.r > 0.5) {
            var c = mix(vec3f(0.12, 0.44, 0.82), heat(q.b), step(0.004, q.b)) * (0.42 + 1.1 * q.a);
            c = mix(c, vec3f(0.90, 0.95, 1.0), q.g);
            return vec4f(lin(c), 1.0);
        }
        return vec4f(lin(mix(vec3f(0.72, 0.82, 0.90), vec3f(1.0, 0.91, 0.77), q.b)), min(q.g * i.col.a, 1.0));
    }
    let w = (i.p - fr.org) / fr.zoom;
    if ((id >= 41u && id <= 50u) || id == 55u) {
        let e = engine(i, (floor(w / 2.5) + 0.5) * 2.5 * fr.zoom + fr.org, id);
        return vec4f(lin(e.col), e.a * i.col.a);
    }
    if (id >= 51u && id <= 54u) {
        let e = wreck(i, (floor(w / 2.5) + 0.5) * 2.5 * fr.zoom + fr.org, id);
        return vec4f(lin(e.col), e.a);
    }
    let axis = i.box_.zw - i.box_.xy;
    let dir = axis / max(length(axis), 1.0e-3);
    let flow = select(vec2f(0.0), dir, u32(i.geo.x) == 1u) * i.mat.w;
    // Piksele takie same jak w fluid.rs; tylko uzwojenie jest z duzych klockow. Wzor przeskakuje o cale piksele.
    let side = select(2.5, 10.0, id == 9u);
    let beat = i.mat.w * 10.0 / side;
    let c = floor(w / side);
    let m = c - floor(flow * 10.0 / side + 0.5);
    let h = hash(m + 17.0);
    let local = fract(w / side) * side * fr.zoom;
    let gap = clamp(min(min(local.x, local.y), min(side * fr.zoom - local.x, side * fr.zoom - local.y)), 0.0, 1.0);
    var c3 = i.col.rgb;
    var a = i.col.a;
    let up = c - vec2f(0.0, -floor(beat));
    if (id == 1u) { c3 = mix(vec3f(0.12, 0.44, 0.82), heat(i.mat.y), step(0.001, i.mat.y)); }
    if (id == 2u) { c3 = mix(vec3f(0.66, 0.78, 0.86), vec3f(1.0, 0.90, 0.75), i.mat.y); }
    if (id == 4u) {
        c3 = mix(vec3f(0.10, 0.40, 0.78), heat(i.mat.z), step(0.06, i.mat.z));
        let depth = clamp((w.y - i.alt.x) / max(i.alt.y - i.alt.x, 1.0), 0.0, 1.0);
        let rise = c + vec2f(0.0, floor(fr.time * 4.0 * (3.0 + 5.0 * hash(vec2f(c.x, 3.0)))));
        let b = step(hash(rise + 5.0), i.mat.y * (1.15 - depth));
        c3 = mix(c3, vec3f(0.82, 0.92, 1.0), b);
    }
    if (id == 5u) {
        let depth = clamp((w.y - i.alt.x) / max(i.alt.y - i.alt.x, 1.0), 0.0, 1.0);
        c3 = vec3f(0.55, 0.68, 0.80);
        // W chlodni para zaczyna sie nad zraszaczem i siega az do wylotu.
        let thin = select(0.75, 0.45, u32(i.geo.x) == 6u);
        a *= step(hash(up + 9.0), i.mat.y * (1.0 - thin * depth)) * step(w.y, select(1.0e9, i.alt.y, u32(i.geo.x) == 6u));
    }
    if (id == 8u) {
        let k = clamp(along(i).x / max(select(length(axis), abs(i.geo.w) * 1.5707963, u32(i.geo.x) == 8u), 1.0), 0.0, 1.0);
        c3 = heat(mix(i.mat.y, i.mat.z, k));
    }
    if (id == 10u) {
        a *= step(hash(c - vec2f(0.0, floor(beat)) + 31.0), i.mat.z);
        c3 = heat(i.mat.y * clamp(1.0 - (w.y - i.alt.x) / max(i.alt.y - i.alt.x, 1.0), 0.0, 1.0));
    }
    if (id == 9u) { c3 = mix(vec3f(0.88, 0.54, 0.24), vec3f(0.72, 0.40, 0.16), step(0.5, fract((c.x + c.y) * 0.5))); return vec4f(lin(c3) * gap, a); }
    if (id == 3u || id == 7u) { return vec4f(lin(c3), a); }
    return vec4f(lin(c3 * (0.78 + 0.40 * h)), a);
}

@fragment
fn fs(i: V) -> @location(0) vec4f {
    let k = u32(i.geo.x);
    let a = i.box_.xy;
    let b = i.box_.zw;
    let stroke = select(i.geo.z, 0.0, k == 10u);
    var cover = 1.0;
    var c = vec4f(lin(i.col.rgb), i.col.a);
    if (k == 2u) {
        cover = textureSampleLevel(atlas, samp, mix(i.alt.xy, i.alt.zw, (i.p - a) / (b - a)), 0.0).r;
        if (any(i.p < a) || any(i.p > b)) { cover = 0.0; }
        // Jasny tekst na ciemnym w liniowym mieszaniu chudnie: lekka korekta.
        cover = pow(cover, 0.85);
    } else if (k == 5u) {
        let e = clamp(1.0 - length(i.p - a) / i.geo.y, 0.0, 1.0);
        let g = e * e;
        // Swiatlo sie dodaje: a = 0.
        return vec4f(lin(i.col.rgb) * i.col.a * g * fr.white * (1.0 + fr.p0 * g), 0.0);
    } else {
        var d = dist_to(i, 0.0);
        if (stroke > 0.0) { d = abs(d + stroke * 0.5) - stroke * 0.5; }
        d = torn(i, d);
        cover = clamp(0.5 - d, 0.0, 1.0);
        if (i.mat.x > 0.5) { c = material(i); }
        if (k == 11u) {
            // Brzeg wyrwy: osmalony, a dopoki goracy, swieci. Te same duze piksele co w silniku.
            let s = 2.5 * fr.zoom;
            let far = bitten(i, (floor((i.p - fr.org) / s) + 0.5) * s + fr.org) / fr.zoom;
            if (far < 0.0) { discard; }
            let warm = incandescent(i.mat.w * exp(-far / 26.0));
            c = vec4f(mix(c.rgb * mix(0.25, 1.0, smoothstep(0.0, 60.0, far)), lin(warm.rgb), warm.a), c.a);
        }
    }
    let al = c.a * cover;
    if (al <= 0.001) { discard; }
    return vec4f(c.rgb * al * fr.white, al);
}
