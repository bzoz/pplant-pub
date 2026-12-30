// Drzwi do widoku 3D: gra wola te funkcje w kazdej klatce (src/bridge.rs). Sam swiat, z biblioteka i obrazami, wczytuje sie
// dopiero przy pierwszym wejsciu, wiec plaska gra startuje tak samo szybko jak bez niego.
const agent = navigator.userAgent, headset = /Quest|OculusBrowser|Pico/.test(agent);
const phone = !headset && (/Android|iPhone|iPad|Mobile/.test(agent) || /Macintosh/.test(agent) && navigator.maxTouchPoints > 1);
/** Ostatnie wiadomosci od gry. Swiat bierze je stad, gdy skonczy sie wczytywac. `game` to funkcje samej gry (web/index.html). */
const query = new URLSearchParams(location.search), apart = phone && !query.has('razem');
// Na telefonie widok 3D jest osobna strona (vr/): dwa obrazy z karty naraz to dla niej za duzo, a po dwoch awariach przegladarka zabiera
// grafike takze grze. `?razem` wlacza przelacznik w grze.
if (apart && query.has('3d')) location.replace(new URL('vr/', location.href));
const post = { json: null, state: null, meta: null, game: null, desk: null, wishes: [] }, said = new Float32Array(24);
let world = null, asked = false, failed = false, goggles = false;

// Tylko prawdziwe gogle: telefon wlozony w tekture nie ma czym celowac.
const look = async () => { try { goggles = !phone && !!await navigator.xr?.isSessionSupported('immersive-vr'); } catch { goggles = false; } };
look(); navigator.xr?.addEventListener?.('devicechange', look);

const wake = async () => {
  asked = true;
  // Slaby zasieg gubi czasem jeden plik, wiec zanim gra powie, ze sie nie udalo, probuje jeszcze dwa razy.
  for (let n = 1; !world; n++) try { const { Live } = await import('./vr/live.js'); world = new Live(document.querySelector('canvas'), post); } catch (e) {
    if (n < 3) { await new Promise(f => setTimeout(f, 700 * n)); continue; }
    console.error(e); asked = false; failed = true; return;
  }
};

window.bryla = {
  post,
  get world() { return world; },
  apart: () => apart,
  /** Bit 1: sa gogle, bit 2: telefon albo tablet, ktory ma malo pamieci grafiki, bit 3: gracz ma gogle na glowie, bit 4: swiat stoi i ma karte. */
  device: () => (goggles ? 1 : 0) | (phone ? 2 : 0) | (world?.xr?.mode ? 4 : 0) | (world?.whole ? 8 : 0),
  /** Mysz w pikselach plotna gry. Kolejnosc liczb w odpowiedzi opisuje `App::deep_hear`. */
  ask(x, y) {
    said.fill(0); if (failed) { failed = false; said[0] = -1; said[16] = 1; return said; }
    if (!asked) wake(); said[0] = 0.02; world?.ask(said, x, y); return said;
  },
  build(json) { post.json = json; },
  show(state, meta) { if (post.state?.length !== state.length) post.state = new Float32Array(state.length); post.state.set(state); post.meta = meta.slice(); world?.show(); },
  order(text) { world?.order(text); },
  panes: () => world?.panes(),
  /** Nastepny nacisk z nastawni i to, co jej klawisze maja teraz pokazac (src/app/reach.rs). */
  press: () => post.wishes.shift(),
  desk(text) { post.desk = text; world?.heard(); },
  /** Gracz patrzy na plaski rysunek; `press` mowi, ze gra chce teraz calej pamieci karty dla siebie. */
  rest(press) { world?.rest(press); },
};
