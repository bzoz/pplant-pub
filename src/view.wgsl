// Wspolne dla gazu, swiatla i skladania obrazu w widoku realistycznym.
struct View {
    field: vec4f,       // pole rysunku na ekranie: x, y, szerokosc, wysokosc
    org: vec2f,         // piksel ekranu, w ktorym lezy piksel (0,0) sceny
    scale: f32,         // pikseli ekranu na piksel sceny
    ground: f32,        // wysokosc gruntu w pikselach sceny
    blast: vec2f,       // srodek wybuchu w komorkach
    since: f32,         // sekundy od wybuchu, przedtem -1
    dt: f32,            // 1 = 1/60 s
    time: f32,
    frame: f32,
    white: f32,         // mnoznik bieli papieru
    top: f32,           // ile razy jasniej od bieli umie ekran
    space: f32,         // 0 na Ziemi, w kosmosie 1 i do tego ciag silnika 0..1
    dim: f32,           // jaka czesc okien w miescie zgasla
    sea: f32,           // 1 pod woda, 2 gdy okret tonie, -1 w kuchni
    sail: f32,          // przeplynieta droga w pikselach sceny
    sink: vec4f,        // tonacy okret: czesc drogi na dno, ile pikseli morza ucieklo w gore, przechyl, predkosc opadania w komorkach
    wash: vec4f,        // x: jak szybko okret zostawia morze za rufa [komorki na klatke]
    // Pora dnia (day.rs). Poza dyzurem to zawsze ta sama noc.
    sky0: vec4f,        // niebo od gory po horyzont; w: gwiazdy
    sky1: vec4f,        // w: ile chmur ubywa
    sky2: vec4f,        // w: mgla przy ziemi
    sky3: vec4f,        // w: dzien 0..1
    cloud0: vec4f,      // cien chmur u gory; w: skad na nie swieci, 1 od horyzontu, -1 z gory
    cloud1: vec4f,      // cien chmur przy horyzoncie; w: przesuniecie w pikselach
    cloud2: vec4f,      // oswietlona strona u gory; w: latarnie
    cloud3: vec4f,      // oswietlona strona przy horyzoncie; w: od jakiego swiatla zaczyna sie blask wybuchu
    dome0: vec4f,       // swiatlo nieba od horyzontu; w: czesc okien, w ktorych sie pali
    dome1: vec4f,       // swiatlo nieba z gory; w: jak miekko okna sie zapalaja
    tint: vec4f,        // barwa dali w dzien; w: 1 na dyzurze
    sun: vec4f,         // miejsce w pikselach sceny i kierunek smugi
    moon: vec4f,
    sunbeam: vec4f,     // barwa smugi; w: ile widac tarczy
    moonbeam: vec4f,
    sunkey: vec4f,      // swiatlo na krawedziach i w parze
    moonkey: vec4f,
    ambient: vec4f,     // swiatlo rozproszone w parze
    lean: vec4f,        // skad pada swiatlo slonca i ksiezyca
};
const W: i32 = 960;
const H: i32 = 672;
const WORLD: vec2f = vec2f(960.0, 672.0);
const SCENE: vec2f = vec2f(1920.0, 1344.0);

fn lin(c: vec3f) -> vec3f { return pow(c, vec3f(2.2)); }
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.25, 0.6, 0.15)); }
fn hash(p: vec2f) -> f32 {
    var q = fract(vec3f(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn vnoise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), u.x), mix(hash(i + vec2f(0.0, 1.0)), hash(i + vec2f(1.0, 1.0)), u.x), u.y);
}
fn fbm(p: vec2f) -> f32 {
    return vnoise(p) * 0.5 + vnoise(p * 2.1 + 17.0) * 0.27 + vnoise(p * 4.3 + 5.0) * 0.15 + vnoise(p * 8.9 + 31.0) * 0.08;
}
// Mapa materialu: xy narzucona predkosc, z rodzaj, a czy cos tu stoi.
// Rodzaj: 0..1,5 wnetrze z para o takiej gestosci, 2 sciana, od 3 woda z babelkami.
fn solid(m: vec4f) -> bool { return m.a > 0.5 && m.z > 1.6 && m.z < 2.5; }
fn water(m: vec4f) -> bool { return m.a > 0.5 && m.z >= 2.5; }
// Otwarte morze wokol tonacego okretu: tam, gdzie zwykle jest powietrze.
fn brine(m: vec4f) -> bool { return view.sea > 1.5 && m.a < 0.5; }

// Ogien: goraco 0..3 na ciemna czerwien, pomarancz, zolc i biel.
fn flame(h: f32) -> vec3f {
    let a = mix(vec3f(0.0), vec3f(0.55, 0.035, 0.004), smoothstep(0.12, 0.45, h));
    let b = mix(a, vec3f(2.0, 0.42, 0.03), smoothstep(0.4, 0.95, h));
    let c = mix(b, vec3f(4.2, 1.75, 0.28), smoothstep(0.9, 1.6, h));
    return mix(c, vec3f(8.0, 5.6, 3.2), smoothstep(1.5, 2.6, h));
}
