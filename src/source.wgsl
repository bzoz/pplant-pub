// Zrodla gazu: kola wbite w siatke. Dolaczany za view.wgsl.
@group(0) @binding(0) var<uniform> view: View;

struct Emit {
    @location(0) place: vec4f,  // srodek, promien, rozpychanie
    @location(1) what: vec4f,   // para, dym, kurz, zar
    @location(2) push: vec4f,   // predkosc, sila
};
struct EV {
    @builtin(position) at: vec4f,
    @location(0) p: vec2f,
    @location(1) @interpolate(flat) place: vec4f,
    @location(2) @interpolate(flat) what: vec4f,
    @location(3) @interpolate(flat) push: vec4f,
};
struct Two { @location(0) what: vec4f, @location(1) push: vec4f };

@vertex
fn vs(@builtin(vertex_index) i: u32, e: Emit) -> EV {
    var o: EV;
    let c = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0;
    o.p = e.place.xy + c * (e.place.z + 1.0);
    let n = o.p / WORLD * 2.0 - 1.0;
    o.at = vec4f(n.x, -n.y, 0.0, 1.0);
    o.place = e.place; o.what = e.what; o.push = e.push;
    return o;
}
@fragment
fn fs(i: EV) -> Two {
    let l = length(i.p - i.place.xy) / i.place.z;
    if (l >= 1.0) { discard; }
    let rough = 0.55 + 0.9 * vnoise(i.p * 0.35 + vec2f(view.frame * 0.23, -view.frame * 0.31));
    let k = smoothstep(1.0, 0.45, l) * rough;
    let w = i.push.z * smoothstep(1.0, 0.6, l);
    // Rozpychanie idzie na wszystkie strony od srodka.
    return Two(i.what * k, vec4f(i.push.xy * w, i.place.w * k, w));
}
