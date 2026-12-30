// Widok realistyczny bez liczenia na karcie: zamiast symulacji gazu stoi para tam, gdzie mowi model, a zamiast
// sledzenia promieni swiatlo to rozmyty zar. Dolaczany za view.wgsl. Dla kart, ktorym pelny widok sie nie udaje.

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var ta: texture_2d<f32>;
@group(0) @binding(3) var tb: texture_2d<f32>;

struct FV { @builtin(position) at: vec4f, @location(0) uv: vec2f };
@vertex
fn full_vs(@builtin(vertex_index) v: u32) -> FV {
    let c = vec2f(f32((v << 1u) & 2u), f32(v & 2u));
    var o: FV;
    o.at = vec4f(c.x * 2.0 - 1.0, 1.0 - c.y * 2.0, 0.0, 1.0);
    o.uv = c;
    return o;
}

// Gaz: ta material, tb zrodla. x para (w wodzie babelki), y dym, z kurz, w zar.
@fragment
fn still_fs(i: FV) -> @location(0) vec4f {
    let m = textureLoad(ta, vec2i(i.at.xy), 0);
    if (i.at.y >= view.ground || solid(m)) { return vec4f(0.0); }
    let p = i.at.xy * 0.5;
    let n = vnoise(p * 0.11 + vec2f(view.time * 0.3, view.time * 0.9));
    if (water(m)) {
        let b = m.z - 3.0;
        let spot = smoothstep(1.0 - b * 1.1, 1.12 - b, vnoise(i.at.xy * 0.35 + vec2f(0.0, view.time * 14.0)) * 0.6 + n * 0.55);
        return vec4f(select(0.0, spot * (0.4 + 0.7 * b), b > 0.001), 0.0, 0.0, 0.0);
    }
    if (m.a > 0.5) { return vec4f(m.z * (0.75 + 0.5 * n), 0.0, 0.0, 0.0); }
    // Smuga nad zrodlem: im wyzej, tym szersza, rzadsza i bardziej zwiana.
    var q = vec4f(0.0);
    for (var k = 0; k < 10; k++) {
        let u = f32(k) / 9.0;
        let sway = (vnoise(vec2f(p.x * 0.02, p.y * 0.03 + view.time * 0.8)) - 0.5) * 60.0 * u;
        let at = p + vec2f(sway - 46.0 * u * u, 190.0 * u * u);
        q = max(q, textureSampleLevel(tb, samp, at / WORLD, 0.0) * (1.0 - u) * (1.0 - u));
    }
    return min(q * (0.35 + 1.1 * n), vec4f(2.0, 2.0, 1.5, 3.0));
}

// Swiecenie i zaslona w malej skali: ta zar, tb gaz.
@fragment
fn seed_fs(i: FV) -> @location(0) vec4f {
    var c = textureSampleLevel(ta, samp, i.uv, 0.0).rgb;
    c += flame(textureSampleLevel(tb, samp, i.uv, 0.0).w) * 0.6;
    return vec4f(min(c, vec3f(8.0)), 1.0);
}
@fragment
fn less_fs(i: FV) -> @location(0) vec4f {
    let h = 0.5 / vec2f(textureDimensions(ta));
    return 0.25 * (textureSampleLevel(ta, samp, i.uv + h * vec2f(-1.0, -1.0), 0.0) + textureSampleLevel(ta, samp, i.uv + h * vec2f(1.0, -1.0), 0.0)
        + textureSampleLevel(ta, samp, i.uv + h * vec2f(-1.0, 1.0), 0.0) + textureSampleLevel(ta, samp, i.uv + h * vec2f(1.0, 1.0), 0.0));
}
@fragment
fn more_fs(i: FV) -> @location(0) vec4f {
    let h = 1.0 / vec2f(textureDimensions(ta));
    let c = textureSampleLevel(ta, samp, i.uv + h * vec2f(-0.7, -0.7), 0.0) + textureSampleLevel(ta, samp, i.uv + h * vec2f(0.7, -0.7), 0.0)
        + textureSampleLevel(ta, samp, i.uv + h * vec2f(-0.7, 0.7), 0.0) + textureSampleLevel(ta, samp, i.uv + h * vec2f(0.7, 0.7), 0.0);
    return vec4f(c.rgb * 0.24, 1.0);
}

struct Two { @location(0) sum: vec4f, @location(1) dir: vec4f };
// Swiatlo nieba albo lampy pod sufitem, bez cieni.
fn above() -> vec3f {
    if (view.space > 0.5) { return vec3f(0.10, 0.09, 0.08); }
    if (view.sea > 0.5) { return vec3f(0.03, 0.09, 0.12); }
    if (view.sea < -0.5) { return vec3f(1.0, 0.82, 0.58) * 0.20; }
    return (view.dome0.rgb + view.dome1.rgb) * 0.16;
}
// ta rozmyty zar.
@fragment
fn soft_fs(i: FV) -> Two {
    let c = textureSampleLevel(ta, samp, i.uv, 0.0).rgb * 0.14;
    let h = 24.0 / SCENE;
    let gx = lum(textureSampleLevel(ta, samp, i.uv + vec2f(h.x, 0.0), 0.0).rgb) - lum(textureSampleLevel(ta, samp, i.uv - vec2f(h.x, 0.0), 0.0).rgb);
    let gy = lum(textureSampleLevel(ta, samp, i.uv + vec2f(0.0, h.y), 0.0).rgb) - lum(textureSampleLevel(ta, samp, i.uv - vec2f(0.0, h.y), 0.0).rgb);
    let up = above();
    let dir = vec2f(gx, gy) * 0.14 * 3.0 + vec2f(-0.1, -0.5) * lum(up);
    return Two(vec4f(c + up, 1.0), vec4f(dir / (lum(c + up) + length(dir) + 0.001), 0.0, 0.0));
}
