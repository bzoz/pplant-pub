// Shadery stylu low-poly. Kazdy trojkat ma jedna, plaska normalna, a na nim lezy spokojna farba w kilku tonach. Barwy, niebo i woda sa z realistycznego
// widoku 2D (`src/real.wgsl`, `src/compose.wgsl`, `src/day.rs`).

/** Wymiany w cudzym shaderze; brak ktorejs to blad, bo cicho zostalby stary wyglad. */
export const zmien = (s, l) => l.reduce((s, [a, b]) => { if (!(a instanceof RegExp ? a.test(s) : s.includes(a))) throw new Error('lowpoly: w shaderze brak ' + String(a).slice(0, 60)); return s.replace(a, b); }, s);
/** Wspolne funkcje. Nazwy zaczynaja sie od `k`, zeby nie trafic w nazwy ze zwyklych shaderow. Szum jest zlozony z trojkatow, wiec kazda plama (rdza, chmura, kaluza, para) ma proste krawedzie, tak jak bryly. */
export const WSPOLNE = /* glsl */`
uniform float uPix, uRdza; uniform vec3 uNie[4], uChm[4], uKsC; uniform vec4 uKs;
vec3 klin(vec3 c) { return c * c * (c * .3 + .7); } // szybkie pow(c, 2.2)
float khash(vec2 p) { vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
// Wartosci w wezlach siatki trojkatow, a w srodku trojkata plaszczyzna.
float knoise(vec2 p) { vec2 q = p + (p.x + p.y) * .3660254, i = floor(q), f = q - i, e = f.x > f.y ? vec2(1., 0.) : vec2(0., 1.); float a = max(f.x, f.y), b = min(f.x, f.y); return khash(i) * (1. - a) + khash(i + e) * (a - b) + khash(i + 1.) * b; }
float kfbm2(vec2 p) { return knoise(p) * .72 + knoise(p * 2.3 + 17.) * .28; }
float kfbm(vec2 p) { return kfbm2(p * 1.2); }
// Progi z wygladzona krawedzia. Pochodna musi miec ciagly argument, wiec licza sie z samego szumu.
float kprog(float x) { float w = clamp(fwidth(x), 1e-4, .5); return floor(x) + smoothstep(1. - w, 1., fract(x)); }
float ktnij(float a, float v) { return clamp((v - a) / max(fwidth(v), 1e-5) + .5, 0., 1.); }
float kstopnie(float v, float n) { return kprog(v * n + .5) / n; }
// Szerokosc punktu ekranu na scianie, ale nie mniej niz t.
float kbok(vec2 w, float t) { return max(t, max(w.x, w.y) * 1.15); }
vec3 kniebo(float h) { return klin(mix(mix(mix(uNie[0], uNie[1], smoothstep(0., .5, h)), uNie[2], smoothstep(.4, .82, h)), uNie[3], smoothstep(.885, 1., h) * .62)) * .86; }
float kpion(vec3 d) { return 1. - clamp(asin(clamp(d.y, 0., 1.)) * 1.25, 0., 1.); }
`;
/** To samo bez nieba, dla sal. */
export const WSPOLNE_SALI = WSPOLNE.slice(WSPOLNE.indexOf('vec3 klin('), WSPOLNE.indexOf('vec3 kniebo'));

/** Plaska normalna trojkata z polozenia wzgledem oka, zeby z bliska nie brakowalo cyfr. `g`: normalna gladkiej bryly, ktora wskazuje, gdzie jest przod. */
export const PLASKA = /* glsl */`
vec3 plasko(vec3 e) { vec3 n = normalize(cross(dFdx(e), dFdy(e))); if (dot(n, e) > 0.) n = -n; vec3 a = abs(n); if (max(a.x, max(a.y, a.z)) > .9995) n = sign(n) * step(vec3(.9), a); return n; }`;
const PLASKO = PLASKA + /* glsl */`
// O ile scianka jest jasniejsza od gladkiej bryly w tym miejscu: swiatlo rozproszone idzie glownie z gory i od strony ksiezyca.
float scianka(vec3 n, vec3 g, vec3 k) { return clamp((.74 + .52 * dot(n, k)) / max(.74 + .52 * dot(g, k), .30), .5, 1.6) * (1. + .12 * sin(dot(n, vec3(9., 6., 11.)))); }`;

/** Niebo do odbic i mgly: sama barwa, bez chmur. Zastepuje zdjecie nieba. */
const HEAVEN = 'vec3 heaven(vec3 d, float lod) { return mix(kniebo(kpion(d)), klin(uChm[1]), .30) * uEnv.z; }';
export const swiatlo = LIGHT => WSPOLNE + zmien(LIGHT, [[/vec3 heaven\(vec3 d, float lod\) \{[\s\S]*?\n\}/, HEAVEN]]);

// ---- Bryly -------------------------------------------------------------------------------------------------------

/** Wierzcholki bryl: do zwyklego shadera dochodzi polozenie wzgledem oka, a lampy sa cieplejsze. */
export const wierzcholki = s => zmien(s, [['varying vec3 vP;', 'varying vec3 vE; varying vec3 vP;'], ['+ lamp.rgb * uLamps', '+ lamp.rgb * vec3(1.16, .98, .70) * uLamps'], ['vTint.rgb *= mix(1., .58, flown);', 'vE = P - vEye; vTint.rgb *= mix(1., .58, flown);']]);

export const bryla = (LIGHT, FINISH, DZIURY = '') => /* glsl */`
precision highp sampler2DArray;
uniform sampler2DArray uDetail; uniform vec3 uGlow, uFireC, uFlash; uniform vec4 uFire, uBurn; uniform vec2 uFireIn; uniform float uLamps, uUnit, uJasno; uniform sampler2D uMask; uniform vec4 uMaskA; uniform float uMaskZ;
varying vec3 vE, vP, vN; varying vec2 vUv; varying vec4 vTint, vBake, vSkin; varying vec3 vEye; varying float vCut;
${LIGHT}
${DZIURY}
${PLASKO}
uniform highp sampler2D uPosts; uniform vec4 uPostA, uKin[6]; uniform float uNight;
// Farba: duze, spokojne plamy w kilku tonach, o prostych krawedziach i bez ziarna.
float plamy(vec2 c) { return kprog((knoise(c / 52.) * .6 + knoise(c / 21. + 40.) * .4) * 5. + .5) / 5.; }
float zacieki(vec2 c) { return .6 * ktnij(.66, knoise(c * vec2(.17, .016))) + .4 * ktnij(.74, knoise(c * vec2(.40, .011) + 9.)); }
float rdzawe(vec2 c) { return knoise(c / 15. + 7.3) * .8 + knoise(c / 5.5 + 2.) * .2 + .30 * (knoise(c / 58. + 3.) - .5); }
vec3 rdza(vec3 col, float n, float ile) { return mix(col, klin(vec3(.47, .25, .14)) * mix(.72, 1.1, ktnij(ile + .035, n)), .86 * uRdza * ktnij(ile, n)); }
// Lampy pod okapem: rzad stozkow swiatla na scianie budynku, liczony wprost, bo wypiek w wierzcholkach by go rozmyl.
float okap(vec3 Q, vec3 N) {
  for (int i = 0; i < 6; i++) {
    vec4 k = uKin[i]; if (k.w <= 0.) break; float len, s, y = k.w - 27. - Q.y; if (y < -8. || Q.x < k.x - 9. || Q.x > k.y + 9. || abs(Q.z) > k.z + 9.) continue;
    if (abs(Q.z) > k.z - 3. && N.z * Q.z > 0.) { len = k.y - k.x; s = Q.x - k.x; } else if (Q.x < k.x + 3. && N.x < 0. || Q.x > k.y - 3. && N.x > 0.) { len = 2. * k.z; s = Q.z + k.z; } else continue;
    float p = len / max(1., floor(len / 92. + .5)), u = abs(mod(s, p) - p * .5); y = max(y, 0.); return smoothstep(1.25, .35, u / (13. + y * .62)) * (.18 + 1.5 / (1. + y * y / 1500.)) * exp(-y / 190.);
  } return 0.;
}
void main() {
  float cut = vCut;
#ifndef CLIPS
  if (vP.z > cut) discard;
#endif
  int tex = int(vSkin.z + .5); bool cap = !gl_FrontFacing && cut < 1e5;
  if (!cap && abs(cut - uMaskZ) < .5 && vEye.z > cut) { vec2 q = vEye.xy + (vP.xy - vEye.xy) * (cut - vEye.z) / min(vP.z - vEye.z, -.001); cap = textureLod(uMask, q * uMaskA.xy + uMaskA.zw, 0.).r > .99;
#ifdef OTWORY
    if (cap && dziura(vec3(q, cut))) cap = false;
#endif
  }
#ifdef OTWORY
  if (vSkin.w < 1.5 && dziura(cap ? vEye + (vP - vEye) * (cut - vEye.z) / min(vP.z - vEye.z, -.001) : vP)) discard;
#endif
  vec3 P = vP, F = plasko(vE), G = normalize(vN), N = F, col = vTint.rgb, amb = vBake.rgb; vec2 u = vUv; float metal = vSkin.y / 255., glow = vBake.a; if (dot(G, F) < 0.) G = -G;
  if (cap) { P = vEye + (vP - vEye) * (cut - vEye.z) / min(vP.z - vEye.z, -.001); N = vec3(0., 0., 1.); u = P.xy; }
  float s = kbok(fwidth(u), uPix); vec2 c = u; bool pion = abs(N.y) < .6; float n = plamy(c), zc = zacieki(c), rn = rdzawe(c), mk = ktnij(.56, kfbm2(c / 47.)), shine = 0., cien = 1.;
  if (cap) {
    // Czolo przekroju: beton w plytach, stal jak na rysunku: jasniejszy brzeg i ciemniejszy srodek.
    bool stal = !(tex == 1 || tex == 10 || tex == 11 || tex == 2 || tex == 8 || tex == 14 || tex == 15);
    if ((vSkin.w < 1.5 || !stal) && abs(cut - uMaskZ) < .5 && textureLod(uMask, P.xy * uMaskA.xy + uMaskA.zw, 0.).g > .5) stal = true;
    if (tex == 9) col = klin(vec3(.17, .18, .20));
    else if (stal) col = klin(vec3(.36, .40, .455)) * .92;
    else { col = klin(vec3(.55, .54, .505)) * (.62 + .42 * n); vec2 g = mod(c, vec2(56., 40.)); if (min(g.x, g.y) < 1.) col *= .8; }
    if (abs(cut - uMaskZ) < .5) { // Obrys: miejsce tuz przy brzegu materialu.
      vec2 e = vec2(max(s, 1.6), 0.); vec2 A = uMaskA.xy, B = uMaskA.zw; float l = textureLod(uMask, (P.xy - e) * A + B, 0.).r, r = textureLod(uMask, (P.xy + e) * A + B, 0.).r, t = textureLod(uMask, (P.xy + e.yx) * A + B, 0.).r, d = textureLod(uMask, (P.xy - e.yx) * A + B, 0.).r;
      if (min(t, l) < .5) col *= stal ? 1.9 : 1.3; else if (min(d, r) < .5) col *= stal ? 1.3 : .66;
    }
    amb = uFill * 1.25 + uLamps * vec3(.16, .125, .075); glow = 0.; metal = 0.;
  } else if (tex == 1) { // Beton: plyty, zacieki i plamy.
    col *= .66 + .50 * n; vec2 g = mod(c, vec2(128., 80.)); if (min(g.x, g.y) < max(1., s)) col *= s < 4. ? .78 : .9; if (pion) col *= 1. - .20 * zc; col = rdza(col, rn, .95);
  } else if (tex == 14) {
    // Wewnetrzna sciana hali: slupy, belki i zielona lamperia.
    float bay = mod(c.x, 92.), t = mod(c.y, 168.); col = klin(vec3(.47, .465, .43)) * (.66 + .46 * n); if (t < 74.) col = klin(vec3(.13, .29, .26)) * (.74 + .42 * n); else if (t < 78.) col = klin(vec3(.07, .13, .13));
    if (bay < 9.) col = klin(vec3(.36, .37, .345)) * (bay < 2. ? 1.3 : bay > 7. ? .62 : 1.); if (t > 160.) col = klin(vec3(.38, .39, .365)) * (t < 162. ? .58 : 1.); if (!pion) col = klin(vec3(.36, .37, .35)) * (.7 + .4 * n); else col *= 1. - .18 * zc;
  } else if (tex == 15) { // Wnetrze obudowy: ciemne blachy.
    vec2 q = vec2(136., 96.), g = mod(c, q), r = min(g, q - g); col = klin(mix(vec3(.19, .215, .225), vec3(.27, .29, .28), n) + uJasno * vec3(.07, .11, .18)) * (.92 + .16 * khash(floor(c / q))); if (min(r.x, r.y) < 1.5) col *= .62; col = rdza(col, rn, .92);
  } else if (tex == 2) { // Blacha trapezowa.
    float x = mod(c.x, 24.); if (pion) col *= (x < 5. ? .70 : x < 11. ? 1.14 : 1.) * (1. - .16 * zc); col *= .78 + .34 * n; if (abs(mod(c.y, 192.) - 96.) > 95.) col *= .66; col = rdza(col, rn, .91);
  } else if (tex == 3) { col *= .74 + .36 * n; if (mod(c.x, 104.) < 1.5) col *= .78; col = rdza(col, rn, .88); }
  else if (tex == 4) col = klin(mix(vec3(.17, .26, .12), vec3(.32, .43, .18), n)) * .8;
  else if (tex == 5) col *= .80 + .22 * n;
  else if (tex == 6) col *= .74 + .40 * n;
  else if (tex == 8) { col *= .76 + .36 * n; if (mod(c.x, 120.) < 1.5) col *= .8; col = rdza(col, rn, .90); }
  else if (tex == 9) { vec2 g = mod(c, 30.); if (min(g.x, g.y) < 1.5) col *= .55; }
  else if (tex == 10) { vec2 g = mod(c, 80.); col *= .74 + .38 * n; if (min(g.x, g.y) < 1.) col *= .82; if (!pion) shine = .5 * mk; }
  else if (tex == 11) { float y = floor(c.y / 8.); vec2 g = vec2(mod(c.x + 10. * mod(y, 2.), 20.), mod(c.y, 8.)); col *= .84 + .26 * khash(vec2(floor((c.x + 10. * mod(y, 2.)) / 20.), y)); if (min(g.x, g.y) < 1.2) col *= .68; }
  else if (tex == 12) col *= .72 + .45 * n;
  else if (vTint.a < .01) col *= .88 + .20 * n;
  // Slady przy ziemi i sadza po wybuchu.
  if (!cap && vSkin.w < 1.5 && pion) col *= 1. - .30 * smoothstep(30., 6., P.y);
  float dead = 0.; if (uBurn.w > 0.) { float q = distance(P * vec3(1., .85, 1.), vec3(uBurn.x, uBurn.y * .85, 0.)), k = kfbm(vec2(P.x + P.z * .7, P.y * .6) / 90.); q = uBurn.w * smoothstep(uBurn.z, uBurn.z * .30, q + (k - .5) * uBurn.z * .9); col *= mix(1., .16, q); metal *= 1. - q; amb *= 1. - .72 * q; dead = q; }
  // Tlo za urzadzeniami nie moze byc czarne, bo na schemacie tez nie jest: we wnetrzu zostaje zawsze troche swiatla z lamp.
  if (!cap && (tex == 14 || tex == 15 || vSkin.w > .5 && vSkin.w < 4.5)) amb = max(amb, uJasno * uLamps * vec3(.115, .12, .13) * (1. - dead));
  float on = uLamps * step(dead, .30); bool pane = vTint.a > .25 && vTint.a < .45, sheet = !cap && (pane || vSkin.x < 32. && tex == 0);
  if (!cap && vTint.a > .0 && vTint.a < .92) { if (pane && uEnv.w > .5) on = smoothstep(.55, .95, uLamps); col = pane ? mix(vec3(.010, .020, .026), col, on) : col * mix(.10, 1., on); }
  vec3 V = normalize(vEye - P); float nl = dot(N, uSun); if (!cap) amb *= scianka(N, G, normalize(uSun * vec3(1.2, .6, 1.2) + vec3(0., .55, 0.)));
  vec3 L = amb + uSunC * .3183 * max(nl, 0.) * (nl > 0. ? shade(P, N) : 0.);
#ifndef MOVING
  if (uNight > 0. && !cap && vSkin.w > 4.5 || vSkin.w < 1.5) { vec2 q = (P.xz / uUnit - uPostA.xy) * uPostA.zw; if (max(abs(q.x - .5), abs(q.y - .5)) < .5) { vec2 l = textureLod(uPosts, q, 0.).rg; L += vec3(2.0, 1.10, .46) * uNight * mix(l.g, l.r, clamp(N.y, 0., 1.)) * clamp(1.7 - P.y / uUnit * .13, 0., 1.) * .95; } }
  if (!cap && vSkin.w < .5 && pion) L += vec3(1.75, 1.18, .58) * uLamps * uNight * okap(P, N);
#endif
  vec3 o = col * L * mix(1., .80, metal);
  // Metal i mokra posadzka odbijaja niebo i lampy, ale jednym tonem na sciance, a nie jak lustro.
  if (metal > .2 || shine > 0. || sheet) { vec3 R = reflect(-V, N); float f = pow(1. - max(dot(N, V), 0.), 4.), open = clamp(dot(amb, vec3(1.1)), 0., 1.); o += room(R, sheet ? .02 : .45) * open * (sheet ? vec3(.10 + .6 * f) : metal > .2 ? (.06 + .24 * f) * metal * (.4 + col * 1.6) : vec3(.02 + .30 * f) * shine); }
  o += col * (1. - metal * .6) * uGlow * glow + col * uFlash * (.35 + .65 * max(N.y, 0.));
  if (uFire.w > 0.) { vec3 f = uFire.xyz - P; float r = length(f), q = max(1. - r / uFire.w, 0.) * step(length(P.xz - vec2(uFireIn.x, 0.)), uFireIn.y); o += (col + .06 * metal) * uFireC * q * q * (.25 + .75 * max(dot(N, f / max(r, 1.)), 0.)); }
  if (!cap) o += vTint.rgb * vTint.a * 5. * (vTint.a > .92 ? .30 + 1.25 * step(.5, kfbm2(c / 9.)) : on * on * (pane ? (.27 + .15 * step(.45, khash(floor(c / 14.)))) * step(2., mod(c.x, 28.)) * step(2., mod(c.y, 22.)) : 1.));
  gl_FragColor = vec4(veil(o, distance(vEye, P)), 1.);
  ${FINISH}
}`;

// ---- Bryly w telefonie ---------------------------------------------------------------------------------------------

/** Wierzcholki bryl telefonu (`soft.js`): zamiast polozenia idzie polozenie wzgledem oka, a lampy sa cieplejsze. */
export const wierzcholkiTelefonu = s => zmien(s, [['varying vec3 vP, vN, vEye;', 'uniform vec3 uFill; uniform float uJasno; varying vec3 vE, vN, vEye;'], ['vP = P; vN = N;', 'vN = N;'], ['vTint = vec4(pow(aTint.rgb, vec3(2.2)) * mix(1., .58, flown), aTint.a);', 'vTint = vec4(pow(aTint.rgb, vec3(2.2)), aTint.a); vTint.rgb *= mix(1., .58, flown);'], [' * uLamps, aLamp.a);', ' * vec3(1.16, .98, .70) * uLamps, aLamp.a);'], ['gl_Position =', `// Zadna sciana nie jest czarna: w srodku zostaje swiatlo z lamp, a pod spodem to, co odbija podloga.
  vBake.rgb = max(vBake.rgb, max(aSkin.z > 13.5 || aSkin.w > .5 && aSkin.w < 4.5 ? uJasno * uLamps * vec3(.115, .12, .13) : vec3(0.), uFill * .10 + uLamps * vec3(.055, .05, .042))); vE = P - vEye; gl_Position =`]]);
/** Barwy wpisane na stale przelicza strona, a nie karta w kazdym punkcie. */
const stale = s => s.replace(/klin\(vec3\(([\d.]+), ([\d.]+), ([\d.]+)\)\)/g, (_, ...c) => `vec3(${c.slice(0, 3).map(v => (v * v * (v * .3 + .7)).toFixed(5))})`);
/** Obrazek z szumem (`plamy` w `soft.js`): `k` wezlow siatki i `n` punktow na bok, z mniejszymi kopiami 0,17 MB. */
export const PLAMY = { k: 32, n: 256 };
/**
 * Te same farby co w `bryla`, bez ani jednej faktury. `FARBA` (stopien `faktury`) doklada plamy, fugi i rdze z jednego szumu; bez niej zostaje sama barwa scianki.
 * Lamperia, slupy i blachy w srodku budynkow sa zawsze, bo to po nich poznaje sie wnetrze.
 */
export const brylaTelefonu = (CIEN, DZIURY, FINISH) => stale(/* glsl */`
uniform vec3 uSun, uSunC, uFill, uGlow, uFireC, uFlash, uHaze, uGround; uniform vec4 uFire, uBurn, uVeil; uniform vec2 uFireIn; uniform float uLamps, uUnit, uJasno, uPix, uRdza;
varying vec3 vE, vN, vEye; varying vec2 vUv; varying vec4 vTint, vBake, vSkin; varying vec2 vCut;
${WSPOLNE_SALI}
#ifdef FARBA
uniform highp sampler2D uPosts; uniform vec4 uPostA; uniform float uNight;
bool fuga(vec2 g, float s) { return min(g.x, g.y) < s; }
// Dwa niezalezne szumy z siatki trojkatow, plamy farby i rdza, z jednego odczytu obrazka z soft.js.
uniform highp sampler2D uPlamy;
vec2 kszum2(vec2 p) { return texture2D(uPlamy, (p + (p.x + p.y) * .3660254) / ${PLAMY.k}. + .5 / ${PLAMY.n}.).rg; }
#endif
${CIEN}
${DZIURY}
void main() {
  float cut = vCut.x; vec3 P = vE + vEye; if (P.z > cut) discard;
  int tex = int(vSkin.z + .5); bool cap = !gl_FrontFacing && cut < 1e5; if (cap) P = vEye + vE * ((cut - vEye.z) / min(vE.z, -.001));
#ifdef OTWORY
  if (vSkin.w < 1.5 && dziura(P)) discard;
#endif
  // Plaska normalna jak plasko() na komputerze, ale bez dzielenia przez zero: trojkat widziany z boku nie ma pochodnych i zostaje przy samym swietle rozproszonym.
  vec3 N = cross(dFdx(vE), dFdy(vE)); N *= (dot(N, vE) > 0. ? -1. : 1.) * inversesqrt(max(dot(N, N), 1e-30)); vec3 G = dot(vN, N) < 0. ? -vN : vN, col = vTint.rgb, amb = vBake.rgb; vec2 u = vUv; float metal = vSkin.y / 255., glow = vBake.a, sun = vCut.y, shine = 0., n = .5;
  if (cap) { N = vec3(0., 0., 1.); u = P.xy; sun = 1.; } bool pion = abs(N.y) < .6;
#ifdef FARBA
  // Szerokosc krawedzi plam wynika z wielkosci punktu ekranu na scianie, wiec nie trzeba osobnych pochodnych szumu.
  vec2 fw = fwidth(u), los = kszum2(u / 30.); float px = max(fw.x, fw.y), s = max(px * 1.15, uPix); los.x = (.5 + (los.x - .5) * .75) * 5. + .5; n = (floor(los.x) + smoothstep(1. - clamp(px * .07, 1e-4, .5), 1., fract(los.x))) / 5.;
#endif
  if (cap) { // Czolo przekroju: beton albo stal, bez obrysu z komputera.
    if (tex == 9) col = klin(vec3(.17, .18, .20)); else if (tex == 1 || tex == 2 || tex == 8 || tex == 10 || tex == 11 || tex > 13) col = klin(vec3(.55, .54, .505)) * (.62 + .42 * n); else col = klin(vec3(.36, .40, .455)) * .92;
    amb = uFill * 1.25 + uLamps * vec3(.16, .125, .075); glow = 0.; metal = 0.;
  } else if (tex == 14) { // Wewnetrzna sciana hali: slupy, belki i zielona lamperia.
    float bay = mod(u.x, 92.), t = mod(u.y, 168.); col = klin(vec3(.47, .465, .43)) * (.66 + .46 * n); if (t < 74.) col = klin(vec3(.13, .29, .26)) * (.74 + .42 * n); else if (t < 78.) col = klin(vec3(.07, .13, .13));
    if (bay < 9.) col = klin(vec3(.36, .37, .345)) * (bay < 2. ? 1.3 : bay > 7. ? .62 : 1.); if (t > 160.) col = klin(vec3(.38, .39, .365)) * (t < 162. ? .58 : 1.); if (!pion) col = klin(vec3(.36, .37, .35)) * (.7 + .4 * n);
  } else if (tex == 15) { // Wnetrze obudowy: ciemne blachy.
    vec2 q = vec2(136., 96.), g = mod(u, q), r = min(g, q - g); col = klin(mix(vec3(.19, .215, .225), vec3(.27, .29, .28), n) + uJasno * vec3(.07, .11, .18)) * (.92 + .16 * khash(floor(u / q))); if (min(r.x, r.y) < 1.5) col *= .62;
  } else if (tex == 4) col = klin(mix(vec3(.17, .26, .12), vec3(.32, .43, .18), n)) * .8;
#ifdef FARBA
  else if (tex == 1) { col *= .66 + .50 * n; if (fuga(mod(u, vec2(128., 80.)), max(1., s))) col *= s < 4. ? .78 : .9; }
  else if (tex == 2) { float x = mod(u.x, 24.); if (pion) col *= x < 5. ? .70 : x < 11. ? 1.14 : 1.; col *= .78 + .34 * n; if (abs(mod(u.y, 192.) - 96.) > 95.) col *= .66; }
  else if (tex == 3) { col *= .74 + .36 * n; if (mod(u.x, 104.) < 1.5) col *= .78; }
  else if (tex == 8) { col *= .76 + .36 * n; if (mod(u.x, 120.) < 1.5) col *= .8; }
  else if (tex == 9) { if (fuga(mod(u, 30.), 1.5)) col *= .55; }
  else if (tex == 10) { col *= .74 + .38 * n; if (fuga(mod(u, 80.), 1.)) col *= .82; if (!pion) shine = .5 * step(3.3, los.x); }
  else if (tex == 11) { float y = floor(u.y / 8.), x = u.x + 10. * mod(y, 2.); col *= .84 + .26 * khash(vec2(floor(x / 20.), y)); if (fuga(vec2(mod(x, 20.), mod(u.y, 8.)), 1.2)) col *= .68; }
  else if (tex > 0) col *= .74 + .38 * n;
  if (!cap && (tex > 0 && tex < 4 || tex == 8 || tex == 15)) { float r = (los.y - (tex == 1 ? .955 : tex == 3 ? .915 : .935)) / max(px * .03, 1e-4); col = mix(col, klin(vec3(.47, .25, .14)) * mix(.72, 1.1, clamp(r * .5, 0., 1.)), .86 * uRdza * clamp(r + .5, 0., 1.)); }
#else
  else if (tex > 0) col *= .92;
#endif
  if (tex == 0 && !cap && vTint.a < .01) col *= .88 + .20 * n;
  // Slady przy ziemi i sadza po wybuchu.
  if (!cap && vSkin.w < 1.5 && pion) col *= 1. - .30 * smoothstep(30., 6., P.y);
  float dead = 0.; if (uBurn.w > 0.) { dead = uBurn.w * smoothstep(uBurn.z, uBurn.z * .30, distance(P * vec3(1., .85, 1.), vec3(uBurn.x, uBurn.y * .85, 0.)) + (knoise(vec2(P.x + P.z * .7, P.y * .6) / 75.) - .5) * uBurn.z * .7); col *= mix(1., .16, dead); metal *= 1. - dead; amb *= 1. - .72 * dead; }
  // O ile scianka jest jasniejsza od gladkiej bryly w tym miejscu, tak jak scianka() na komputerze, tylko bez dzielenia.
  if (!cap) amb *= (1. + .60 * dot(N - G, uSun * vec3(.92, .46, .92) + vec3(0., .42, 0.))) * (1. + .12 * sin(dot(N, vec3(9., 6., 11.))));
  float on = uLamps * step(dead, .30); bool pane = !cap && vTint.a > .25 && vTint.a < .45, sheet = !cap && (pane || vSkin.x < 32. && tex == 0); if (pane) on = smoothstep(.55, .95, uLamps);
  if (!cap && vTint.a > 0. && vTint.a < .92) col = pane ? mix(vec3(.010, .020, .026), col, on) : col * mix(.10, 1., on);
  float nl = max(dot(N, uSun), 0.);
#ifdef SHADE
  if (!cap && nl > 0.) sun = sunlit(P, N);
#endif
  vec3 L = amb + uSunC * .3183 * nl * sun + uGlow * glow * (1. - metal * .6) + uFlash * (.35 + .65 * max(N.y, 0.));
#ifdef FARBA
  if (uNight > 0.) if (!cap && (vSkin.w > 4.5 || vSkin.w < 1.5)) { vec2 q = (P.xz / uUnit - uPostA.xy) * uPostA.zw; if (max(abs(q.x - .5), abs(q.y - .5)) < .5) { vec2 l = textureLod(uPosts, q, 0.).rg; L += vec3(1.9, 1.04, .44) * uNight * mix(l.g, l.r, clamp(N.y, 0., 1.)) * clamp(1.7 - P.y / uUnit * .13, 0., 1.); } }
#endif
  vec3 o = col * L * mix(1., .80, metal);
  // Metal i mokra posadzka odbijaja niebo jednym tonem na sciance, a nie jak lustro.
  if (metal > .2 || shine > 0. || sheet) {
    float d = length(vE), v = max(-dot(N, vE) / d, 0.), y = 2. * v * N.y + vE.y / d, f = 1. - v; f *= f; f *= f; vec3 r = mix(uGround, uHaze * mix(vec3(1.), vec3(.24, .32, .52), sqrt(max(y, 0.))), sheet ? step(0., y) : smoothstep(-.5, .36, y));
    o += r * clamp(dot(amb, vec3(1.1)), 0., 1.) * (sheet ? vec3(.10 + .6 * f) : metal > .2 ? (.06 + .24 * f) * metal * (.4 + col * 1.6) : vec3((.02 + .30 * f) * shine));
  }
  if (uFire.w > 0.) { vec3 f = uFire.xyz - P; float r = length(f), q = max(1. - r / uFire.w, 0.) * step(length(P.xz - vec2(uFireIn.x, 0.)), uFireIn.y); o += (col + .06 * metal) * uFireC * q * q * (.25 + .75 * max(dot(N, f / max(r, 1.)), 0.)); }
  if (!cap && vTint.a > 0.) {
    // Lampa bez poswiaty z komputera musi byc ciepla sama, a nie biala.
    float e = vTint.a > .92 ? 5. * (.30 + 1.25 * step(.5, n)) : pane ? 5. * vTint.a * on * on : min(5. * vTint.a * on * on, 1.1);
#ifdef FARBA
    if (pane) e *= (.27 + .15 * step(.45, khash(floor(u / 14.)))) * step(2., mod(u.x, 28.)) * step(2., mod(u.y, 22.));
#else
    if (pane) e *= .30;
#endif
    o += vTint.rgb * e;
  }
  if (uVeil.w > 0.) o = mix(uVeil.rgb, o, exp(-length(vE) * uVeil.w));
  gl_FragColor = vec4(o, 1.);
  ${FINISH}
}`);

/** Niebo, ziemia i wykop na pierwsze stopnie telefonu, zanim dojdzie `teren`: te same barwy bez chmur, drog i kamieni. Wierzcholki sa z `soft.js`. */
export const prosto = {
  sky: FINISH => /* glsl */`uniform vec3 uHaze; uniform vec4 uVeil; uniform int uPlace; uniform vec3 uSun; varying vec3 vD;
${WSPOLNE}
void main() {
  vec3 d = normalize(vD), c; float up = max(d.y, 0.);
  if (uPlace == 1) c = mix(uVeil.rgb, vec3(.10, .42, .44), up * up); else if (uPlace == 2) c = vec3(.002, .003, .006) + vec3(1., .97, .90) * smoothstep(.9985, .9992, dot(d, uSun)) * 1.4; else c = mix(kniebo(kpion(d)), uHaze, exp(-up * 22.) * .55);
  gl_FragColor = vec4(c, 1.);
  ${FINISH}
}`,
  land: FINISH => /* glsl */`uniform vec4 uPit[4]; uniform float uDig, uUnit, uSmooth; uniform vec3 uSun, uSunC, uFill, uHaze; varying vec3 vP, vN, vEye;
${WSPOLNE_SALI}
void main() {
  vec3 D = vP * uUnit; if (uSmooth < .5) for (int i = 0; i < 4; i++) if (D.z > uDig && D.x > uPit[i].x && D.x < uPit[i].y && D.z < uPit[i].z && D.z > uPit[i].w) discard;
  float ton = clamp(length(vN) - 1., 0., 1.); vec3 N = normalize(vN), c = mix(klin(mix(vec3(.13, .20, .12), vec3(.32, .40, .19), .15 + .8 * ton)) * .85, klin(mix(vec3(.10, .17, .13), vec3(.24, .31, .19), .25 + .34 * ton)) * .95, smoothstep(170., 330., length(vP.xz)) * .85);
  gl_FragColor = vec4(mix(uHaze * .8, c * (uSunC * max(dot(N, uSun), 0.) * .3183 + uFill * (.80 + .20 * N.y)), exp(-distance(vP, vEye) / 3800.)), 1.);
  ${FINISH}
}`,
  pit: FINISH => /* glsl */`uniform vec4 uPit[4]; uniform float uDig, uUnit, uDeep; uniform vec3 uSun, uSunC, uFill; varying vec3 vP, vN;
${WSPOLNE_SALI}
void main() {
  vec3 D = vP * uUnit, N = normalize(vN), O = D - N * 2.; if (N.y < .5) for (int i = 0; i < 4; i++) if (O.z > uDig + 1. && O.x > uPit[i].x && O.x < uPit[i].y && O.z < uPit[i].z - .5 && O.z > uPit[i].w) discard;
  vec3 c = D.y > -7. && N.y < .5 ? klin(vec3(.15, .18, .09)) : klin(vec3(.24, .16, .11)); gl_FragColor = vec4(c * (uSunC * max(dot(N, uSun), 0.) * .3183 + uFill * (.55 + .75 * smoothstep(-uDeep, 0., D.y)) + vec3(.10, .07, .035)), 1.);
  ${FINISH}
}`,
};

// ---- Niebo i teren -----------------------------------------------------------------------------------------------

const NIEBO_CALE = /* glsl */`vec3 knieboCale(vec3 d) {
  float el = asin(clamp(d.y, -1., 1.)) * 57.2958, az = atan(d.z, d.x) * 57.2958; vec2 q = vec2(az, el); float h = 1. - clamp(q.y / 45.8, 0., 1.);
  vec3 c = kniebo(h); float top = smoothstep(62., 40., q.y);
  // Ksiezyc z poswiata, nad widokiem z tylu.
  vec2 m = (q - vec2(uKs.x, uKs.y)) * vec2(cos(q.y * .01745), 1.); float r = length(m); float star = step(.9984, khash(floor(q / .1))) * step(length(fract(q / .1) - .5), .42) * smoothstep(9., 24., q.y) * uStars; c += vec3(.55, .62, .60) * star * khash(floor(q / .1) + 5.);
  c += klin(vec3(.30, .42, .44)) * uKsC * exp(-r / 5.5) * .9; if (r < 1.55) c = mix(c, mix(klin(vec3(.62, .74, .72)), klin(vec3(.90, .95, .86)), kfbm(m * 1.9 + 4.)) * 1.5, uKsC.x);
  // Chmury: dlugie smugi, przy horyzoncie wezsze.
  vec2 p = vec2(q.x * .155 + uTime * .004, q.y * .62 + 3.); float n = kfbm(p) , l = kfbm(p + vec2(.35, .42)), a = (ktnij(.485, n) * .5 + ktnij(.53, n) * .4) * mix(1., .62, smoothstep(14., 34., q.y)) * top * smoothstep(-.4, 1.2, q.y);
  float tone = kstopnie(clamp((n - l) * 5. + .42, 0., 1.), 3.); vec3 dark = mix(uChm[0], uChm[1], smoothstep(.2, .95, h)), lit = mix(uChm[2], uChm[3], smoothstep(.45, .98, h)); a *= 1. - .82 * smoothstep(3.2, 1.2, r) * uKsC.x; return mix(c, klin(mix(dark, lit, tone)) + klin(vec3(.30, .42, .44)) * uKsC * exp(-r / 7.) * tone, a);
}`;
/** Niebo z 2D: ksiezyc z poswiata, gwiazdy i chmury jako kanciaste plamy o ostrym brzegu. */
export const niebo = FRAG => zmien(FRAG, [[/void main\(\) \{\s*vec3 d = normalize\(vD\), c;/, m => /* glsl */`${NIEBO_CALE}
${m}
  if (uPlace == 0) {
    c = knieboCale(d); c = mix(c, brim(d), exp(-max(d.y, 0.) * 22.) * .55); if (d.y < 0.) c = brim(d); c += uFlash * .022 * exp(-max(d.y, 0.) * 2.2); gl_FragColor = vec4(max(c, 0.), 1.);
#include <tonemapping_fragment>
#include <colorspace_fragment>
    return;
  }`]]);
/** Niebo telefonu (`soft.js`): te same barwy, ksiezyc i chmury, ale maly shader bez zdjecia. */
export const nieboTelefonu = FINISH => /* glsl */`uniform vec3 uHaze, uFlash; uniform float uStars, uTime; varying vec3 vD;
${WSPOLNE}
${NIEBO_CALE}
void main() { vec3 d = normalize(vD), c = mix(knieboCale(d), uHaze, exp(-max(d.y, 0.) * 22.) * .55); c = mix(uHaze, c, smoothstep(-.004, .004, d.y)) + uFlash * .022 * exp(-max(d.y, 0.) * 2.2); gl_FragColor = vec4(max(c, 0.), 1.);
  ${FINISH}
}`;

/** Trawa, droga i plac. Ten sam plan zakladu, ta sama mapa cienia i swiatlo latarni. */
export const ziemia = (HEAD, FINISH, REACH) => /* glsl */`${HEAD}
uniform sampler2D uMap, uPlan; uniform vec4 uPit[4]; uniform float uDig, uSize, uSmooth, uSheet; uniform vec4 uScorch; varying vec3 vP, vN, vEye;
float roadZ(float x) { float a = abs(x), k = smoothstep(170., 900., a); return 96. + k * (110. * sin(x / 720.) + 40. * sin(x / 310.)); }
void main() {
  vec3 D = vP * uUnit; if (uSmooth < .5) for (int i = 0; i < 4; i++) if (D.z > uDig && D.x > uPit[i].x && D.x < uPit[i].y && D.z < uPit[i].z && D.z > uPit[i].w) discard;
  vec3 V = vEye - vP; float d = length(V); vec3 N = normalize(vN); bool wall = abs(N.y) < .4; vec2 w0 = wall ? vec2(abs(N.x) > abs(N.z) ? vP.z : vP.x, vP.y) : vP.xz;
  float ton = clamp(length(vN) - 1., 0., 1.), s = kbok(fwidth(w0), .02); vec2 q0 = w0, q = wall ? vP.xz : q0;
  vec3 map = textureLod(uMap, vec2(.5) + vec2(q.x, -q.y) / ${(2 * REACH).toFixed(1)}, 0.).rgb; float far = length(q), wild = smoothstep(170., 330., far);
  // Trawa: jeden ton na trojkat; niesie go dlugosc normalnej.
  float n = kfbm2(q0 / .9), b = kfbm2(q / 14.), tone = clamp(.10 + .80 * ton + .10 * n, 0., 1.); vec3 grass = klin(mix(vec3(.13, .20, .12), vec3(.32, .40, .19), tone)) * (.50 + .75 * b);
  float lum = dot(map, vec3(.3, .55, .15)); vec3 col = mix(grass, klin(mix(vec3(.10, .17, .13), vec3(.24, .31, .19), clamp(lum * 7. + .34 * ton - .08, 0., 1.))) * .95, wild * .85); float shut = 1., wet = 0.;
  if (wall) col = mix(col * .62, klin(vec3(.27, .19, .13)) * .95, step(.68, n));
  float rz = q.y - roadZ(q.x), ar = abs(rz); vec2 u = q / uSize + .5; bool plan = uSmooth < .5 && u.x > 0. && u.x < 1. && u.y > 0. && u.y < 1.; vec3 p = plan ? textureLod(uPlan, u, max(0., log2(s / uSize) + uSheet)).rgb : vec3(0.);
  if (ar < 6. || p.r > .2) { // Asfalt: laty, pekniecia i kaluze.
    float k = kfbm(q / 1.9), c = kfbm2(q / 6.); vec3 a = klin(vec3(.225, .235, .25)) * (.62 + .5 * kprog(k * 4. + .5) / 4. + .085); wet = ktnij(.56, c) * (.55 + .45 * ktnij(.62, c)); a *= 1. - .35 * wet;
    float mark = max(step(abs(ar - 3.18), .09), step(ar, .09) * step(fract(q.x / 9.), .38)); col = mix(col, klin(vec3(.20, .18, .14)) * .9, step(ar, 4.4) * step(3.5, ar) + step(.10, p.r) * step(p.r, .5));
    if (ar < 3.5) col = mix(a, klin(vec3(.62, .62, .56)), mark * .8); if (p.r > .5) col = a; wet *= max(step(ar, 3.5), step(.5, p.r));
  }
  if (plan) {
    if (p.g > .5) { vec2 j = mod(q, 3.); float line = step(.5, p.r); vec3 c = klin(vec3(.46, .45, .42)) * (.69 + .42 * kfbm(q / 1.4)); if (min(j.x, j.y) < s) c *= .66; col = line > .5 ? mix(col, klin(vec3(.70, .69, .62)), .85) : c; wet = 0.; }
    shut = 1. - .62 * p.b; col *= 1. - .25 * p.b;
  }
  if (uScorch.w > 0.) { float r = length(q - uScorch.xy) + (n - .5) * 14.; col *= mix(1., .26, uScorch.w * smoothstep(uScorch.z, uScorch.z * .35, r)); }
  vec3 S = wall ? vP : vec3(q.x, vP.y, q.y); float lit = max(dot(N, uSun), 0.) * shade(S * uUnit, N * .5); vec3 lamp = local(S, N);
  vec3 o = col * (uSunC * lit * .3183 + uFill * (.80 + .20 * N.y) * shut + lamp * vec3(1.15, .84, .52) * 1.35);
  if (wet > 0.) { // Kaluza: niebo i rozmazane lampy.
    vec3 v = V / d; vec3 R = reflect(-v, normalize(vec3((knoise(q * 3.) - .5) * .05, 1., (knoise(q * 3. + 7.) - .5) * .05))); float f = .03 + .75 * pow(1. - max(v.y, 0.), 4.); o += (heaven(vec3(R.x, max(R.y, .03), R.z), 3.) * shut + lamp * vec3(.10, .065, .03)) * f * wet; }
  gl_FragColor = vec4(mist(o, -V, d), 1.);
  ${FINISH}
}`;

/** Sciana wykopu: gladka ziemia w warstwach, a w niej kamienie o prostych sciankach. */
export const wykop = (HEAD, FINISH) => /* glsl */`${HEAD}
uniform vec4 uPit[4]; uniform float uDig, uDeep; varying vec3 vP, vN, vEye; varying float vI;
// Komorka kamienia: odleglosc do brzegu, los i jasnosc scianki.
vec3 kkam(vec2 p) {
  vec2 i = floor(p), f = p - i, mg = vec2(0.), mr = vec2(0.); float m = 9.; for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { vec2 g = vec2(x, y), r = g + .15 + .7 * vec2(khash(i + g), khash(i + g + 31.)) - f; float d = dot(r, r); if (d < m) { m = d; mr = r; mg = g; } }
  float e = 9.; for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) { vec2 g = mg + vec2(x, y), r = g + .15 + .7 * vec2(khash(i + g), khash(i + g + 31.)) - f; if (dot(mr - r, mr - r) > 1e-5) e = min(e, dot(.5 * (mr + r), normalize(r - mr))); }
  float a = atan(-mr.y, -mr.x) + 6.2832 * khash(i + mg + 5.); return vec3(e, khash(i + mg + 77.), .5 + .5 * sin(floor(a * .6366 + 8.) * 1.5708 - 6.2832 * khash(i + mg + 5.) + .8));
}
void main() {
  vec3 D = vP * uUnit, N = normalize(vN), O = D - N * 2.;
  if (N.y < .5) for (int i = 0; i < 4; i++) if (O.z > uDig + 1. && O.x > uPit[i].x && O.x < uPit[i].y && O.z < uPit[i].z - .5 && O.z > uPit[i].w) discard;
  vec2 q = N.y > .5 ? D.xz : vec2(abs(N.x) > .5 ? D.z + 900. : D.x, D.y); vec2 c = q; float y = c.y, up = uDeep;
  vec3 col = klin(mix(mix(vec3(.170, .112, .083), vec3(.300, .200, .133), kfbm(c / 34.)), vec3(.36, .235, .155), step(.62, kfbm(c / vec2(60., 16.) + 3.)) * .7)) * .97;
  vec3 k = kkam(c / vec2(21., 14.)); float ok_ = step(k.y, .24), brzeg = .16 + .5 * k.y; col = mix(col, klin(vec3(.085, .060, .060)), ok_ * ktnij(brzeg - .05, k.x)); col = mix(col, klin(mix(vec3(.20, .185, .19), vec3(.44, .415, .40), k.z)), ok_ * ktnij(brzeg, k.x));
  if (N.y > .5) col *= .7;
  else if (y > -7.) col = mix(klin(vec3(.12, .10, .06)), klin(vec3(.17, .25, .11)), step(-4. - 3. * knoise(vec2(c.x / 5., 1.)), y)) * .95;
  if (N.z > .5 && abs(D.z - uDig) < 2.) {
    float in_ = 0.; for (int i = 0; i < 4; i++) in_ = max(in_, step(uPit[i].x + 8., c.x) * step(c.x, uPit[i].y - 8.) * step(uPit[i].w, uDig));
    if (in_ > 0. && y > -24.) { col = klin(vec3(.50, .48, .445)) * (.70 + .36 * kfbm(c / 15.)); if (y > -4. || y < -21.) col *= .6; if (abs(y + 13.) < 2. && mod(c.x, 24.) < 6.) col = klin(vec3(.40, .23, .13)); }
    else if (in_ > 0. && abs(mod(c.x, 104.) - 52.) < 9.) col = klin(vec3(.44, .42, .39)) * (.68 + .36 * kfbm(c / 15.)) * (abs(mod(c.x, 104.) - 52.) > 7. ? .6 : 1.);
  }
  float deep = smoothstep(-up, 0., y), lit = max(dot(N, uSun), 0.) * shade(D, N);
  gl_FragColor = vec4(col * (uSunC * lit * .3183 + uFill * (.55 + .75 * deep) + vec3(.10, .07, .035) + local(vP, N) * vec3(1., .8, .55) * .4), 1.);
  ${FINISH}
}`;

/** Drzewo z bryl: gatunek z `aKind` wybiera czesci wzorca (`aCzesc`: 0 pien, 1 swierk, 2 korona, 3 dalekie drzewo), a reszta zapada sie do punktu. */
export const drzewo = (EYE, cien = false) => /* glsl */`${cien ? 'uniform float uUnit; uniform mat4 uView;' : EYE}
attribute vec4 aTree, aKind; attribute float aCzesc; uniform vec4 uShape[8]; uniform vec3 uTint[8]; varying vec3 vTint, vE; varying float vH, vIn, vCz;
void main() {
  int k = int(aKind.x + .5), cz = int(aCzesc + .02); float a = aKind.w * 9.4 + aKind.y * 2., c = cos(a), s = sin(a), h = aTree.w; bool lisc = k > 3; vec3 p = position;
  if (cz == 3) p.y = p.y > .5 ? .98 : lisc ? .46 + .36 * p.y : .10;
  if (cz == 1 && lisc || cz == 2 && !lisc) p = vec3(0.); if (cz > 0) { p.xz *= uShape[k].x * (lisc ? .47 : .62) * (.9 + .2 * fract(aKind.w * 5.7 + .5)); if (k == 7) p.y = p.y * .9 - .16; } else if (k == 7) p *= .3;
  p.xz = mat2(c, s, -s, c) * p.xz; vCz = aCzesc; vH = p.y; vIn = aKind.z; vTint = uTint[k] * (.80 + .42 * fract(aKind.w * 7.3 + .5)) * mix(vec3(1.), vec3(1.12, 1.02, .82), fract(aKind.w * 3.1 + .7));
  vec3 P = aTree.xyz + p * h;${cien ? ' gl_Position = uView * vec4(P * uUnit, 1.);' : ' vP = P; vEye = eye(); vE = P - vEye; gl_Position = projectionMatrix * modelViewMatrix * vec4(P, 1.);'}
}`;
export const las = (HEAD, FINISH) => /* glsl */`
${HEAD}
varying vec3 vP, vEye, vTint, vE; varying float vH, vIn, vCz;
void main() {
  vec3 N = normalize(cross(dFdx(vE), dFdy(vE))), V = -vE; if (dot(N, V) < 0.) N = -N; float d = length(V), ton = fract(vCz + .001); vec3 col = vCz < .5 ? klin(vec3(.25, .19, .14)) : klin(mix(vec3(.10, .19, .13), vec3(.26, .37, .18), clamp(ton * 1.5 + .25 * (vTint.g - .7), 0., 1.))) * (.65 + .55 * vTint);
  float sh = shade(vP * uUnit, N), low = mix(1., mix(.45, 1., smoothstep(.05, .55, vH)), vIn);
  vec3 o = col * (uSunC * .3183 * (max(dot(N, uSun), 0.) * 1.2 + .10) * sh * low + uFill * (.66 + .54 * N.y + .18 * N.x) * low + local(vP, N) * vec3(1., .8, .5) * .55); gl_FragColor = vec4(mist(o, -V, d), 1.);
  ${FINISH}
}`;
/** Plot: ciemna siatka zamiast jasnej. */
export const plot = FRAG => zmien(FRAG, [['vec3(.34, .36, .36) * (', 'vec3(.045, .065, .070) * ('], ['gl_FragColor = vec4(o, a);', 'gl_FragColor = vec4(o, min(a * 1.2, .8));']]);

export const rzeka = (HEAD, FINISH) => /* glsl */`${HEAD}
uniform float uTime; varying vec3 vP, vEye;
void main() {
  vec3 V = vEye - vP; float d = length(V); vec2 c = vP.xz; float h = knoise(vec2(c.x / 5., c.y / 1.3) + uTime * vec2(.22, .10)) * .6 + knoise(vec2(c.x / 14., c.y / 3.6) - uTime * .13) * .4;
  vec3 v = V / d, R = reflect(-v, normalize(vec3((h - .5) * .10, 1., (h - .5) * .16))); R.y = abs(R.y); float f = .04 + .80 * pow(1. - max(v.y, 0.), 4.); vec3 back = mix(uGround * .4, heaven(R, 2.), smoothstep(.02, .16, R.y));
  vec3 o = klin(vec3(.07, .15, .18)) * (uFill * 1.4 + uSunC * .12) + back * f * (.8 + .5 * kstopnie(h, 5.)); if (h > .70) o += back * .22; gl_FragColor = vec4(mist(o, -V, d), 1.);
  ${FINISH}
}`;

/** Miasto: ciemne bloki i kwadratowe pomaranczowe okna. */
export const miasto = FRAG => zmien(FRAG, [['vec2 q = vW.xy / vec2(3.3, 2.9)', 'c = klin(vec3(.10, .17, .20)); vec2 q = vW.xy / vec2(5.2, 5.0)'], ['step(f.x, .29) * step(f.y, .27)', 'step(f.x, .27) * step(f.y, .27)'], ['step(h, .36)', 'step(h, .24)'], ['mix(vec3(1.5, .80, .28), vec3(.75, .92, 1.1), step(.88, fract(h * 53.)) * (1. - far))', 'vec3(1.35, .74, .24)']]);

// ---- Woda, para i rdzen ------------------------------------------------------------------------------------------

/** Barwa cieczy z 2D: zimna niebieska, letnia fioletowa, goraca ceglasta. */
export const ciepla = HEAD => zmien(HEAD, [[/vec3 heat\(float t\) \{[^\n]*\}/, `vec3 heat(float t) { float k = clamp(t, 0., 1.); return pow(mix(vec3(.10, .40, .58), mix(vec3(.36, .36, .62), vec3(.74, .34, .30), smoothstep(.58, .84, k)), smoothstep(.04, .55, k)), vec3(2.2)) * (1. - uJasno) + uJasno * pow(mix(mix(vec3(.118, .482, .878), vec3(.70, .38, .72), min(k * 2., 1.)), vec3(.98, .44, .30), max(k * 2. - 1., 0.)), vec3(2.2)); }`]]);

/** Plyn w rurze przecietej nozem: ciemniej przy sciankach, jasna kreska lustra. */
export const rura = (HEAD, LIGHT, FINISH) => zmien(/* glsl */`${HEAD}${LIGHT}
varying vec3 vP; varying vec4 vF; flat varying vec4 vT0; flat varying vec4 vT1; flat varying vec4 vT2; flat varying vec3 vK; flat varying vec3 vEye; flat varying vec2 vN;
void main() {
  float t = kbok(fwidth(vP.xy), uPix); 
  float s = vF.x, r = vF.z, y0 = clamp(vF.y, -r, r), len = vK.y, y = uFloor - vP.y, e_ = clamp(s, .01, len - .01), ph = vK.x, k = abs(y0) / r;
  bool wet = (e_ < vT1.z && y > vT1.w) || (e_ > len - vT2.x && y > vT2.y); float warm = mix(vT0.y, vT0.z, clamp(s / len, 0., 1.));
  vec3 wall = klin(vec3(.115, .14, .165)) * (.75 + .5 * (y0 / r * .5 + .5)), col = wall;
  if (vT2.z > .5 && wet) {
    vec3 w = heat(warm); float n = kfbm(vec2((s - ph) / 17., y0 / 7. + s * .002)), m = kfbm2(vec2((s - ph * .8) / 6., y0 / 4. + 5.));
    col = mix(w * mix(.34, .74, uJasno), w * mix(1.02, 1.22, uJasno), kstopnie(clamp((n - .5) * 2.2 + .54 + .55 * (m - .5), 0., 1.), 4.)) * (k > 1. - 2.4 / r ? .52 : k > .72 ? .82 : 1.) * (y0 / r > .45 && y0 / r < .62 ? 1.16 : 1.);
    float f = vT1.y; if (f > .01) { float e = texture2D(uNoise, vec2((s - ph) / 40., y0 / 40.)).b; col = mix(col, klin(vec3(.78, .84, .88)), step(1. - min(f * 1.4, .8), e + .05)); }
    float line = s < vT1.z ? y - vT1.w : y - vT2.y; if (line < t && line > 0.) col = mix(col, vec3(.7), .45);
  } else {
    float n = kfbm(vec2((s - ph) / 34., y0 / 12.)), a = clamp(vT0.w, 0., 1.1); vec3 fog = klin(mix(mix(vec3(.30, .355, .39), vec3(.70, .76, .78), kstopnie(clamp(n * 1.5 - .25, 0., 1.), 5.)), mix(vec3(.66, .58, .46), vec3(.86, .77, .60), uJasno), vT1.x * mix(.6, 1., uJasno))) * (k > .8 ? .72 : 1.);
    col = mix(wall, fog, clamp(kstopnie(a * (.45 + .8 * n), 7.), 0., .92));
  }
  gl_FragColor = vec4(col * mix(.52 + .24 * uLamps + uFill * .6, clamp(.52 + .24 * uLamps + uFill * .6, .85, 1.12), uJasno), 1.);
  ${FINISH}
}`, [['uniform sampler2D uSkyA', 'uniform float uLamps; uniform sampler2D uSkyA']]);

/** Woda i para w zbiornikach. Kolejnosc i przezroczystosc jak w zwyklym widoku, barwy i progi z 2D. */
/** `wprost`: telefon miesza przezroczystosc juz w barwach ekranu, wiec barwa przechodzi na ekran cala, a dopiero potem dostaje swoja gestosc. Inaczej rzadka para robi sie biala. */
export const zbiornik = (FRAG, wprost = false) => zmien(FRAG, [[/void main\(\) \{[\s\S]*$/, () => /* glsl */`void main() {
  if (!inside(vP) || vP.z > vC + .1 || abs(vP.x - vA.x) > vD.w) discard;
  vec2 q0 = vB.w > .5 ? vP.xz : vP.xy; float t = kbok(fwidth(q0), uPix); vec2 c = q0; vec3 V = normalize(vEye - vP), w = heat(vS.y), P = vB.w > .5 ? vec3(c.x, vP.y, c.y) : vec3(c, vP.z); vec4 o;
  vec2 k = max(abs(P.xy - uCore.xy) - uCore.zw, 0.); float near = kstopnie(exp(-length(k) / 34.), 9.) * vCher;
  float spot = vD.z < -.5 ? smoothstep(uCore.z * 2.6, uCore.z * .5, abs(P.x - uCore.x) + abs(P.z) * .6) : 1.;
  if (vB.w > .5) {
    float n = kfbm2(c / 17. + uTime * .16), b = vS.z * spot, f = .04 + .80 * pow(1. - abs(V.y), 4.); vec3 a = mix(w * .55, w * 1.25, kstopnie(n, 4.)) * (.4 + .4 * uJasno + uFill * .8) + room(reflect(-V, vec3(0., sign(V.y), 0.)), .2) * f + vec3(.05, .3, 1.) * near * .5;
    a = mix(a, klin(vec3(.80, .85, .88)), step(.62, n) * clamp(b * 1.3, 0., .7)); if (n > .70) a += .10; o = vec4(a * .85, .85); if (vC > 1e5) o *= mix(1., .34, min(abs(V.y) * 1.3, 1.)); // Z brzegu basenu widac przez wode stojaki.
  } else if (P.y < vL) {
    // Fale: dlugie, niskie smugi; pod sama tafla jasniej.
    float d = vL - P.y, n = kfbm(vec2(c.x / 19. + uTime * .05, c.y / 8. - uTime * (.10 + vS.z * .8) + sin(c.x / 31. + uTime * .3) * .5)) + .22 * (kfbm2(vec2(c.x / 6., c.y / 4. - uTime * .5)) - .5); vec3 a = mix(w * mix(.30, .72, uJasno), w * mix(.98, 1.16, uJasno), kstopnie(clamp((n - .5) * 2. + .42 + .35 * exp(-d / 26.), 0., 1.), 4.)); float al = .84;
    if (vS.z * spot > .01) { float up = uTime * .55, e = texture2D(uNoise, vec2(c.x / 62., c.y / 74. - up)).b, f = texture2D(uNoise, vec2(c.x / 34. + .4, c.y / 44. - up * 1.3)).b, rise = vD.z > .5 ? smoothstep(uCore.y - uCore.w, uCore.y + uCore.w, P.y) * smoothstep(uCore.z * 1.5, uCore.z * .9, abs(P.x - uCore.x)) : spot; if (max(e, f * .85) * rise * smoothstep(0., .5, vS.z) > .40) a = klin(vec3(.74, .82, .87)); }
    al *= .86; if (vD.z > .5) { al *= mix(1., .62, step(uCore.y + uCore.w, P.y) * step(abs(P.x - uCore.x), uCore.z * 1.02)); vec2 e = abs(P.xy - uCore.xy) - uCore.zw; // Prety i grzalki maja byc widoczne przez wode.
       float q = step(max(e.x, e.y), 0.); al *= 1. - .66 * q; near *= 1. - .7 * q; }
    if (d < t) a = mix(a, vec3(.75, .85, .9), .6); else if (d < 2. * t) a *= 1.4;
    float r = uFire.w > 0. ? max(1. - length(P - uFire.xyz) / uFire.w, 0.) * step(abs(P.x - uFireIn.x), uFireIn.y) : 0.;
    o = vec4(a * al * (1. - .75 * r * min(uFireC.r, 1.)) + vec3(.015, .17, .80) * near * .55 + uFireC * mix(w * 1.5, vec3(1., .7, .5), .35) * r * r * (.14 + .34 * n), al);
  } else {
    float n = kfbm(vec2(c.x / 38. + uTime * .05, c.y / 30. - uTime * .22)), a = clamp(vS.w, 0., 1.) * (.26 + .46 * kstopnie(clamp((n - .25) * 1.6, 0., 1.), 4.)); float q = vD.z > .5 && state(40).y > .01 ? smoothstep(700., 2300., state(40).z) : 0.; a *= 1. - .4 * q;
    o = vec4(mix(klin(mix(vec3(.74, .81, .84), vec3(.88, .79, .62), uJasno * smoothstep(.30, .55, vS.y))), vec3(.36, .13, .06), q) * a, a);
  }
  ${wprost ? 'float ge = max(o.a, .02); gl_FragColor = vec4(o.rgb / ge, 1.);' : 'gl_FragColor = o;'}
#include <tonemapping_fragment>
#include <colorspace_fragment>${wprost ? '\n  gl_FragColor = vec4(gl_FragColor.rgb * pow(ge, .75), o.a);' : ''}
}`]]);
export const rdzen = FRAG => zmien(FRAG, [['gl_FragColor = vec4(o + glow, 1.);', 'gl_FragColor = vec4(min((o + glow) * .8, vec3(.92)), 1.);']]);

/** Klab pary to bryla o plaskich sciankach (`klab` w teren.js). Rosnie u wylotu i zanika przez kurczenie sie, wiec nie ma ani mgielki, ani pikseli. */
export const paraRuch = VERT => zmien(VERT, [
  [/vec3 f = normalize\(eye - C\)[\s\S]*?vec3 P = C \+ [^\n]*/, `float a = 6.283 * aA.w + uTime * .08 * (aA.z - .5), co = cos(a), si = sin(a), zy = min(S, 1.1) * smoothstep(-.02, .10, t) * (1. - smoothstep(.45, 1., t + .16 * (aA.y - .5)));
  vec3 q_ = position; q_.xz = mat2(co, si, -si, co) * q_.xz; q_.xy = mat2(co, -si, si, co) * q_.xy; vec3 P = C + q_ * r * .86 * zy;`],
  ['vQ = position.xy;', 'vQ = q_.xy;'], ['if (S < .01)', 'if (S * zy < .01)'],
]);
export const para = FRAG => zmien(FRAG, [
  [/float d = length\(vQ\)[^;]*;/, 'vec3 e_ = vP - vEye;'], [/float a = smoothstep\(1\., \.25[^;]*;/, 'float a = 1.;'],
  [/vec3 N = normalize\(vec3\(vQ, \.7\)\); float l = [^;]*;/, 'vec3 N = normalize(cross(dFdx(e_), dFdy(e_))); if (dot(N, e_) > 0.) N = -N; float l = clamp(.46 + .40 * N.y - .16 * N.x + .10 * N.z + .08 * (vR.z - .5), 0., 1.);'],
  [/vec3 col = mix\(vec3\(\.20, \.25, \.34\)[^;]*;/, 'vec3 col = klin(mix(vec3(.46, .55, .58), vec3(.93, .96, .93), l) * (1. - .16 * vH)) * uAir;'],
]);
