// Wspolne dla schematu (paint.wgsl) i widoku realistycznego (real.wgsl): jeden prostokat na ksztalt,
// ksztalt liczony w pikselu z odleglosci do krawedzi.
struct Frame {
    screen: vec2f,
    org: vec2f,      // piksel, w ktorym lezy punkt (0,0) swiata
    zoom: f32,       // pikseli na jednostke swiata (20 jednostek = 1 m)
    time: f32,
    p3: f32,
    white: f32,      // mnoznik bieli papieru (HDR)
    srgb: f32,       // 1: wyjscie koduje sRGB samo
    p0: f32, p1: f32, p2: f32,  // w widoku realistycznym p3 mowi, czy hala ma okna, a p0, ile jest dnia
    rift: vec4f,     // przelom kadluba okretu: srodek, grzbiet, polowa szerokosci i skala [jednostki rysunku]
    bow: vec4f,      // czesc dziobowa: przechyl, o ile odplynela i opadla, a w w ile wyrzutni juz peklo
    mini: vec4f,     // maly rysunek okretu: piksel punktu (0,0) i pikseli na jednostke
    pane0: vec4f,    // niebo za oknami hali: u gory i przy ziemi
    pane1: vec4f,
};
@group(0) @binding(0) var<uniform> fr: Frame;

struct In {
    @location(0) box_: vec4f,   // a, b
    @location(1) geo: vec4f,    // rodzaj, promien/szerokosc, obrys, kreska
    @location(2) col: vec4f,
    @location(3) alt: vec4f,    // drugi kolor, uv albo trzeci punkt
    @location(4) mat: vec4f,    // material, v1, v2, faza przeplywu
};
struct V {
    @builtin(position) at: vec4f,
    @location(0) p: vec2f,
    @location(1) @interpolate(flat) box_: vec4f,
    @location(2) @interpolate(flat) geo: vec4f,
    @location(3) @interpolate(flat) col: vec4f,
    @location(4) @interpolate(flat) alt: vec4f,
    @location(5) @interpolate(flat) mat: vec4f,
};

// Znacznik przelamanego okretu w alt.w, zapisanym jako -(y + 1e5 + 4e5 * n): n = 1 rufa, 2 dziob, a 3 i 4 to samo na malym rysunku.
fn half_of(w: f32) -> i32 { return select(0, i32(floor(-w / 4.0e5)), w < -0.5); }
fn chart(n: i32) -> vec3f { if (n > 2) { return fr.mini.xyz; } return vec3f(fr.org, fr.zoom); }

@vertex
fn vs(@builtin(vertex_index) i: u32, q: In) -> V {
    var lo = min(q.box_.xy, q.box_.zw);
    var hi = max(q.box_.xy, q.box_.zw);
    let k = u32(q.geo.x);
    if (k == 1u) { lo -= q.geo.y; hi += q.geo.y; }
    if (k == 3u) { lo = min(lo, q.alt.xy); hi = max(hi, q.alt.xy); lo -= q.geo.z; hi += q.geo.z; }
    if (k == 8u) { let e = abs(q.geo.w) + q.geo.y * 0.5; lo = q.box_.xy - e; hi = q.box_.xy + e; }
    if (k == 10u) { lo -= q.geo.y + abs(q.alt.y); hi += q.geo.y + abs(q.alt.y); }
    if (k == 5u || k == 7u) { lo = q.box_.xy - q.geo.y; hi = q.box_.xy + q.geo.y; }
    lo -= 1.5; hi += 1.5;
    let c = vec2f(f32(i & 1u), f32(i >> 1u));
    var o: V;
    o.p = mix(lo, hi, c);
    // Dziob odchyla sie od reszty: kazda kolumna opada tym bardziej, im dalej lezy od przelomu. Ksztalt liczy sie jak przedtem.
    var at = o.p;
    let part = half_of(q.alt.w);
    if (part == 2 || part == 4) {
        let c = chart(part);
        at += vec2f(-fr.bow.y, fr.bow.z - ((at.x - c.x) / c.z - fr.rift.x) * fr.bow.x) * c.z;
    }
    let n = at / fr.screen * 2.0 - 1.0;
    o.at = vec4f(n.x, -n.y, 0.0, 1.0);
    o.box_ = q.box_; o.geo = q.geo; o.col = q.col; o.alt = q.alt; o.mat = q.mat;
    return o;
}

fn lin(c: vec3f) -> vec3f {
    let v = max(c, vec3f(0.0));
    return select(pow((v + 0.055) / 1.055, vec3f(2.4)), v / 12.92, v < vec3f(0.04045));
}
fn hash(p: vec2f) -> f32 {
    var q = fract(vec3f(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), u.x), mix(hash(i + vec2f(0.0, 1.0)), hash(i + 1.0), u.x), u.y);
}
fn fbm(p: vec2f) -> f32 { return noise(p) * 0.55 + noise(p * 2.1 + 7.0) * 0.3 + noise(p * 4.3 + 3.0) * 0.15; }
fn bayer(p: vec2f) -> f32 {
    let q = vec2u(vec2i(p)) & vec2u(3u);
    var m = array<f32, 16>(0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.);
    return (m[q.y * 4u + q.x] + 0.5) / 16.0;
}
fn bands(v: f32, n: f32, p: vec2f) -> f32 { return floor(clamp(v, 0.0, 0.999) * n + (bayer(p) - 0.5) * 0.5 + 0.25) / max(n - 1.0, 1.0); }

fn sd_box(p: vec2f, a: vec2f, b: vec2f, r: f32) -> f32 {
    let c = (a + b) * 0.5;
    let q = abs(p - c) - (b - a) * 0.5 + r;
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}
fn cross2(a: vec2f, b: vec2f) -> f32 { return a.x * b.y - a.y * b.x; }
fn sd_tri(p: vec2f, a: vec2f, b: vec2f, c: vec2f) -> f32 {
    let e0 = b - a; let e1 = c - b; let e2 = a - c;
    let v0 = p - a; let v1 = p - b; let v2 = p - c;
    let q0 = v0 - e0 * clamp(dot(v0, e0) / dot(e0, e0), 0.0, 1.0);
    let q1 = v1 - e1 * clamp(dot(v1, e1) / dot(e1, e1), 0.0, 1.0);
    let q2 = v2 - e2 * clamp(dot(v2, e2) / dot(e2, e2), 0.0, 1.0);
    let s = sign(cross2(e0, e2));
    let d = min(min(vec2f(dot(q0, q0), s * cross2(v0, e0)), vec2f(dot(q1, q1), s * cross2(v1, e1))), vec2f(dot(q2, q2), s * cross2(v2, e2)));
    return -sqrt(d.x) * sign(d.y);
}

// Barwa wody i pary. t: 0 zimna, 1 goraca.
fn heat(t: f32) -> vec3f {
    let k = clamp(t, 0.0, 1.0) * 2.0;
    return mix(mix(vec3f(0.118, 0.482, 0.878), vec3f(0.604, 0.357, 0.816), min(k, 1.0)), vec3f(1.0, 0.478, 0.235), max(k - 1.0, 0.0));
}

// Miejsce w rurze: x wzdluz osi liczone od poczatku odcinka, y w poprzek (piksele). Kolanko (rodzaj 8) to cwiartka
// pierscienia: srodek, kierunek wejscia i promien osi ze znakiem skretu, wiec wzor idzie przez nie bez zerwania.
fn along(i: V) -> vec2f {
    let a = i.box_.xy;
    if (u32(i.geo.x) == 8u) {
        let d = i.box_.zw;
        let turn = sign(i.geo.w);
        let from_ = vec2f(d.y, -d.x) * turn;
        let v = i.p - a;
        return vec2f(atan2(dot(v, d), dot(v, from_)) * abs(i.geo.w), (abs(i.geo.w) - length(v)) * turn);
    }
    let v = i.box_.zw - a;
    let u = v / max(length(v), 1.0e-3);
    return vec2f(dot(i.p - a, u), cross2(u, i.p - a));
}

// O ile dalej lezy zaokraglona sciana: s to odleglosc od rogu wzdluz sciany dlugosci side. Minus w promieniu: ksztalt lezy
// po drugiej stronie sciany, wiec ona go skraca.
fn bite(s: f32, side: f32, r: f32) -> f32 {
    let q = abs(r);
    let h = clamp(q - min(s, side - s), 0.0, q);
    return (q - sqrt(max(q * q - h * h, 0.0))) * sign(r);
}

// Wyrwa po wybuchu w prostokacie rodzaju 11: jak daleko jest od jej brzegu to, co zostalo; ponizej zera nie ma juz nic.
// alt: srodek, pionowa polos i ziarno, a geo.w: ile razy pozioma polos jest wieksza.
fn bitten(i: V, p: vec2f) -> f32 {
    let v = (p - i.alt.xy) / vec2f(i.geo.w, 1.0) / i.alt.z;
    let l = length(v);
    let way = v / max(l, 1.0e-3);
    let k = (atan2(way.y, way.x) / 6.2831853 + 0.5) * 31.0;
    let tooth = 1.0 - abs(2.0 * fract(k) - 1.0);
    let edge = 0.95 + 0.15 * tooth * hash(vec2f(floor(k) + 3.0, i.alt.w * 10.0)) + 0.07 * (noise(way * 5.0 + 20.0) - 0.5) + 0.03 * (noise(way * 26.0 + 60.0) - 0.5);
    return (l - edge) * i.alt.z;
}

// Odleglosc od krawedzi ksztaltu, ujemna w srodku. `wave` faluje lustro wody.
fn dist_to(i: V, wave: f32) -> f32 {
    let k = u32(i.geo.x);
    let a = i.box_.xy;
    let b = i.box_.zw;
    let r = i.geo.y;
    var d = 0.0;
    if (k == 0u || k == 11u) {
        d = sd_box(i.p, a, b, min(r, min(b.x - a.x, b.y - a.y) * 0.5));
        // Lustro wody: wszystko nad geo.w jest wyciete.
        if (k == 0u && i.geo.w > 0.0) { d = max(d, i.geo.w + wave - i.p.y); }
    }
    if (k == 1u) {
        let v = b - a;
        let len = max(length(v), 1.0e-3);
        let u = v / len;
        let q = i.p - a;
        let x = dot(q, u);
        let y = abs(cross2(u, q));
        d = max(y - r * 0.5, abs(x - len * 0.5) - len * 0.5);
        if (i.geo.w > 0.0) { d = max(d, abs(fract(x / i.geo.w) - 0.5) * i.geo.w - i.geo.w * 0.28); }
    }
    if (k == 3u) { d = sd_tri(i.p, a, b, i.alt.xy); }
    if (k == 4u) {
        // Turbina: trapez, z lewej wysokosc r (ulamek), z prawej pelna.
        var u = clamp((i.p.x - a.x) / (b.x - a.x), 0.0, 1.0);
        if (i.alt.z > 0.5) { u = 1.0 - u; }
        let half = (b.y - a.y) * 0.5 * mix(r, 1.0, u);
        let slope = (b.y - a.y) * 0.5 * (1.0 - r) / (b.x - a.x);
        d = max((abs(i.p.y - (a.y + b.y) * 0.5) - half) / sqrt(1.0 + slope * slope), max(a.x - i.p.x, i.p.x - b.x));
    }
    if (k == 6u) {
        // Chlodnia: hiperboloida.
        let v = clamp((i.p.y - a.y) / (b.y - a.y), 0.0, 1.0);
        let z = (v - 0.32) / 0.68;
        let half = (b.x - a.x) * 0.5 * (0.62 + 0.38 * z * z);
        d = max((abs(i.p.x - (a.x + b.x) * 0.5) - half) * 0.95, max(a.y - i.p.y, i.p.y - b.y));
    }
    if (k == 7u) { d = length(i.p - a) - r; }
    if (k == 8u) {
        let q = along(i);
        let end = abs(i.geo.w) * 1.5707963;
        d = max(abs(q.y) - r * 0.5, max(-q.x, q.x - end));
    }
    if (k == 10u) {
        // Otwor rury w scianie naczynia: konczy sie rowno z jej wewnetrzna strona. geo.z to odleglosc osi od rogu, geo.w bok
        // sciany, alt.y promien rogu, a alt.w = 2 znaczy, ze naczynie lezy na poczatku odcinka.
        let v = b - a;
        let len = max(length(v), 1.0e-3);
        let u = v / len;
        let back = i.alt.w > 1.5;
        let x = dot(i.p - a, u);
        let y = cross2(u, i.p - a);
        let s = i.geo.z + select(y, -y, back);
        d = max(abs(y) - r * 0.5, max(select(-x, x - len, back), select(x, len - x, back) - len - bite(s, i.geo.w, i.alt.y) + bite(i.geo.z, i.geo.w, i.alt.y)));
    }
    if (k == 9u) {
        // Kadlub okretu: dziob to pol elipsy dlugosci r, rufa zweza sie na dlugosci geo.w do polowy wysokosci alt.x.
        let half = (b.y - a.y) * 0.5;
        let y = i.p.y - (a.y + b.y) * 0.5;
        let nose = a.x + r - i.p.x;
        let s = 1.0 - (b.x - i.p.x) / max(i.geo.w, 1.0e-3);
        d = abs(y) - half;
        if (nose > 0.0) {
            let k1 = length(vec2f(nose / r, y / half));
            let k2 = length(vec2f(nose / (r * r), y / (half * half)));
            d = k1 * (k1 - 1.0) / max(k2, 1.0e-9);
        } else if (s > 0.0) {
            let fall = (half - i.alt.x) * pow(s, 0.8);
            d = max((abs(y) - half + fall * s) / sqrt(1.0 + pow(1.8 * fall / i.geo.w, 2.0)), i.p.x - b.x);
        }
        // Garb nad rakietami to sama gorna polowa.
        if (i.alt.y > 0.5) { d = max(d, y); }
    }
    return d;
}

// Woda i para z procesora (fluid.rs): kazdy piksel swiata ma swoj piksel w obrazie. mat: miejsce w obrazie i bok
// piksela na rysunku; w naczyniu alt.xy to jego rog, a w rurze (alt.w) alt.x to przebyta droga.
@group(0) @binding(3) var sheet: texture_2d<f32>;
fn fluid(i: V) -> vec4f {
    let cell = i.mat.w;
    var at = floor((i.p - i.alt.xy) / (cell * fr.zoom));
    if (i.alt.w > 0.5) {
        // Piksele rury leza na siatce rysunku, takze w kolankach.
        var j = i;
        j.p = (floor((i.p - fr.org) / (cell * fr.zoom)) + 0.5) * cell * fr.zoom + fr.org;
        let l = along(j) / fr.zoom;
        let wide = i.geo.y / fr.zoom;
        let rows = max(round(wide / cell), 1.0);
        at = vec2f((l.x + i.alt.x) / cell, clamp(floor((l.y / wide + 0.5) * rows), 0.0, rows - 1.0));
    }
    return textureLoad(sheet, vec2i(floor(i.mat.yz + max(at, vec2f(0.0)))), 0);
}
