// Swiatlo 2D: kaskady radiancji. Rdzen, ogien, lampy i niebo swieca naprawde, sciany i dym
// rzucaja cien. Dolaczany za view.wgsl.

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var matter: texture_2d<f32>;
@group(0) @binding(3) var glow: texture_2d<f32>;
@group(0) @binding(4) var gas: texture_2d<f32>;
@group(0) @binding(6) var out: texture_storage_2d<rgba16float, write>;
@group(0) @binding(7) var out_dir: texture_storage_2d<rgba16float, write>;
@group(0) @binding(8) var medium: texture_2d<f32>;
@group(0) @binding(9) var<storage, read_write> rays: array<vec4f>;

const PROBES: vec2u = vec2u(480u, 336u);
const SLOT: u32 = 645120u;

// Odbite swiatlo ognia ma byc pomaranczowe: czysta czerwien barwila pare na rozowo.
fn warm(c: vec3f) -> vec3f { return max(c, vec3f(0.0, 0.40, 0.11) * c.r); }

// Osrodek: rgb swiecenie, a pochlanianie na komorke.
@compute @workgroup_size(8, 8)
fn fog(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    let p = vec2f(c) + 0.5;
    var a = 0.0;
    var e = vec3f(0.0);
    for (var k = 0; k < 4; k++) {
        let q = c * 2 + vec2i(k & 1, k >> 1);
        let m = textureLoad(matter, q, 0);
        let hard = f32(solid(m));
        a += 0.25 * (hard * 0.22 + f32(water(m)) * 0.010);
        e += 0.25 * textureLoad(glow, q, 0).rgb * 0.16;
    }
    if (p.y * 2.0 >= view.ground) { a = 0.30; }
    let g = textureSampleLevel(gas, samp, p / WORLD, 0.0);
    a += g.x * 0.020 + g.y * 0.09 + g.z * 0.05;
    e = warm(e + flame(g.w) * 0.10);
    if (view.since >= 0.0 && view.since < 0.5) {
        let r = length(p - view.blast);
        e += vec3f(1.0, 0.82, 0.58) * 2.6 * smoothstep(46.0, 0.0, r) * exp(-view.since * 11.0);
    }
    textureStore(out, id.xy, vec4f(e, a));
}
@compute @workgroup_size(8, 8)
fn mip(@builtin(global_invocation_id) id: vec3u) {
    let s = vec2f(textureDimensions(medium));
    textureStore(out, id.xy, textureSampleLevel(medium, samp, (vec2f(id.xy) + 0.5) * 2.0 / s, 0.0));
}

fn sky(d: vec2f) -> vec3f {
    if (view.space > 0.5) {
        // Ostre Slonce z lewej i czerwonawe odbicie od Marsa z dolu.
        return vec3f(1.55, 1.45, 1.30) * pow(max(dot(d, vec2f(-0.846, -0.532)), 0.0), 24.0) * 1.5
            + vec3f(0.30, 0.135, 0.075) * smoothstep(0.1, 1.0, dot(d, vec2f(-0.35, 0.937))) + vec3f(0.012, 0.016, 0.028);
    }
    if (view.sea > 0.5) { return vec3f(0.05, 0.17, 0.22) * smoothstep(0.3, -1.0, d.y) * 1.6; }
    // W kuchni swieci lampa pod sufitem.
    if (view.sea < -0.5) { return vec3f(1.0, 0.82, 0.58) * smoothstep(0.25, -1.0, d.y) * 0.75; }
    if (d.y > 0.06) { return vec3f(0.0); }
    let up = clamp(-d.y, 0.0, 1.0);
    return mix(view.dome0.rgb, view.dome1.rgb, smoothstep(0.0, 0.7, up))
        + view.moonbeam.rgb * pow(max(dot(d, view.moon.zw), 0.0), 40.0) + view.sunbeam.rgb * pow(max(dot(d, view.sun.zw), 0.0), 40.0);
}

fn cascade(k: u32, n: u32) {
    let size = PROBES >> vec2u(n);
    let dirs = 4u << (2u * n);
    if (k >= size.x * size.y * dirs) { return; }
    let d = k % dirs;
    let probe = vec2u(k / dirs % size.x, k / dirs / size.x);
    let at = (vec2f(probe) + 0.5) * f32(2u << n);
    let ang = (f32(d) + 0.5) / f32(dirs) * 6.2831853;
    let dir = vec2f(cos(ang), sin(ang));
    let t1 = 3.0 * f32(1u << (2u * n));
    let t0 = select(0.0, t1 * 0.25, n > 0u);
    let level = max(f32(n) - 1.0, 0.0);
    let h = exp2(level);
    var rad = vec3f(0.0);
    var tr = 1.0;
    for (var t = t0 + 0.5 * h; t < t1; t += h) {
        let p = at + dir * t;
        if (p.x < 0.0 || p.y < 0.0 || p.x > WORLD.x) { break; }
        if (p.y > WORLD.y) { if (view.space < 0.5) { tr = 0.0; } break; }
        let m = textureSampleLevel(medium, samp, p / WORLD, level);
        rad += tr * m.rgb * h;
        tr *= exp(-m.a * h);
        if (tr < 0.01) { tr = 0.0; break; }
    }
    if (tr > 0.0) {
        if (n == 4u) {
            rad += tr * sky(dir);
        } else {
            let up = n + 1u;
            let us = PROBES >> vec2u(up);
            let q = at / f32(2u << up) - 0.5;
            let b = floor(q);
            let f = q - b;
            var far = vec3f(0.0);
            for (var c = 0; c < 4; c++) {
                let o = vec2i(c & 1, c >> 1);
                let w = select(1.0 - f.x, f.x, o.x == 1) * select(1.0 - f.y, f.y, o.y == 1);
                let u = vec2u(clamp(vec2i(b) + o, vec2i(0), vec2i(us) - 1));
                let i = up * SLOT + (u.y * us.x + u.x) * dirs * 4u + d * 4u;
                far += w * 0.25 * (rays[i] + rays[i + 1u] + rays[i + 2u] + rays[i + 3u]).rgb;
            }
            rad += tr * far;
        }
    }
    rays[n * SLOT + k] = vec4f(rad, tr);
}
@compute @workgroup_size(64) fn cast4(@builtin(global_invocation_id) id: vec3u) { cascade(id.x, 4u); }
@compute @workgroup_size(64) fn cast3(@builtin(global_invocation_id) id: vec3u) { cascade(id.x, 3u); }
@compute @workgroup_size(64) fn cast2(@builtin(global_invocation_id) id: vec3u) { cascade(id.x, 2u); }
@compute @workgroup_size(64) fn cast1(@builtin(global_invocation_id) id: vec3u) { cascade(id.x, 1u); }
@compute @workgroup_size(64) fn cast0(@builtin(global_invocation_id) id: vec3u) { cascade(id.x, 0u); }

// Srednia jasnosc i kierunek, z ktorego przychodzi najwiecej swiatla.
@compute @workgroup_size(8, 8)
fn gather(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= PROBES.x || id.y >= PROBES.y) { return; }
    var sum = vec3f(0.0);
    var dir = vec2f(0.0);
    for (var d = 0u; d < 4u; d++) {
        let r = rays[(id.y * PROBES.x + id.x) * 4u + d].rgb;
        let ang = (f32(d) + 0.5) * 1.5707963;
        sum += r * 0.25;
        dir += vec2f(cos(ang), sin(ang)) * lum(r) * 0.25;
    }
    textureStore(out, id.xy, vec4f(sum, 1.0));
    textureStore(out_dir, id.xy, vec4f(dir / (lum(sum) + 0.001), 0.0, 0.0));
}
