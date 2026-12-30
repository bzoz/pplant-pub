// Interfejs na przezroczystym plotnie: przegladarka sklada go ze strona w sRGB, a gra miesza kolory liniowo.
@group(0) @binding(0) var pic: texture_2d<f32>;

@vertex
fn vs(@builtin(vertex_index) n: u32) -> @builtin(position) vec4f {
    return vec4f(f32(n & 1u) * 4.0 - 1.0, f32(n >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}
fn enc(c: vec3f) -> vec3f {
    return select(1.055 * pow(max(c, vec3f(0.0031308)), vec3f(1.0 / 2.4)) - 0.055, 12.92 * c, c <= vec3f(0.0031308));
}
fn dec(c: vec3f) -> vec3f {
    return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}
@fragment
fn fs(@builtin(position) q: vec4f) -> @location(0) vec4f {
    let c = textureLoad(pic, vec2i(q.xy), 0);
    if (c.a <= 0.0) { return vec4f(0.0); }
    let a = min(c.a, 1.0);
    return vec4f(dec(enc(min(c.rgb / a, vec3f(1.0))) * a), a);
}
