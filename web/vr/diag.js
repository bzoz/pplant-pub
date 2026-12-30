// Dopisek `?diagnoza` w adresie: karta graficzna, jej granice, tryb, pamiec, czasy i ostatnie klopoty na ekranie, do zrobienia zrzutu. Nic nie jest wysylane.
import { tier, faults, mobile } from './tier.js';
import { stats } from './forge.js';
import { tr } from './words.js';

const seen = [], ago = t => { const s = (Date.now() - t) / 1000; return s < 90 ? `${Math.round(s)} s` : s < 5400 ? `${Math.round(s / 60)} min` : `${Math.round(s / 3600)} h`; };
/** Zbiera bledy strony i kompilacji shaderow od samego poczatku. */
export function listen() {
  const was = console.error; console.error = (...a) => { seen.push(a.map(x => x?.stack ?? x?.message ?? String(x)).join(' ').replace(/\s+/g, ' ').slice(0, 260)); was(...a); };
  addEventListener('error', e => seen.push(`${e.message} ${e.filename?.split('/').at(-1) ?? ''}:${e.lineno ?? ''}`)); addEventListener('unhandledrejection', e => seen.push(String(e.reason?.message ?? e.reason)));
}
let limits = null;
function read(gl) {
  if (!gl || gl.isContextLost()) return limits; const g = k => gl.getParameter(gl[k]), has = gl.getSupportedExtensions() ?? [], p = gl.getShaderPrecisionFormat(gl.FRAGMENT_SHADER, gl.HIGH_FLOAT);
  return limits ??= [`tekstura ${g('MAX_TEXTURE_SIZE')}, bufor ${g('MAX_RENDERBUFFER_SIZE')}, jednostki ${g('MAX_TEXTURE_IMAGE_UNITS')}/${g('MAX_COMBINED_TEXTURE_IMAGE_UNITS')}/${g('MAX_VERTEX_TEXTURE_IMAGE_UNITS')}, uniformy ${g('MAX_VERTEX_UNIFORM_VECTORS')}/${g('MAX_FRAGMENT_UNIFORM_VECTORS')}, próbki ${g('MAX_SAMPLES')}, highp ${p?.precision ?? 0}`,
    ['EXT_color_buffer_float', 'EXT_color_buffer_half_float', 'OES_texture_float_linear', 'EXT_texture_filter_anisotropic', 'WEBGL_clip_cull_distance', 'KHR_parallel_shader_compile'].map(k => `${has.includes(k) ? '+' : '−'}${k.replace(/^[A-Z]+_/, '')}`).join(' ')];
}
/** Wiersze o widoku 3D: `gl` to obecny kontekst, a `more()` dodatki od widoku. W grze (`inside`) przegladarke i ekran opisuje juz jej wlasna diagnoza (web/index.html). */
export function lines(gl, inside, more) {
  const l = [], m = stats.gauge, t = stats.times, s = v => v === undefined ? '…' : `${(v / 1000).toFixed(1)} s`;
  if (!inside) l.push(navigator.userAgent.replace(/^Mozilla\/5\.0 /, ''), `${tr('ekran')} ${innerWidth}×${innerHeight} ×${devicePixelRatio.toFixed(2)}, RAM ${navigator.deviceMemory ?? '?'} GB, ${navigator.hardwareConcurrency ?? '?'} CPU${mobile ? ', mobile' : ''}`);
  l.push(`${tr('karta')}: ${stats.card || '?'}`, ...(read(gl) ?? [])); l.push(`${tr('tryb')}: ${tier.level} ${tr(tier.name)} (${tr(tier.why)}), ${tr('stan')}: ${tr(stats.state)}, ${tr('utraty')}: ${stats.lost}`);
  l.push(`${tr('czasy')}: ${tr('obrazy')} ${s(t.obrazy)}, ${tr('faktury')} ${s(t.faktury)}, ${tr('budowa')} ${s(t.budowa)}, ${tr('shadery')} ${s(t.shadery)}, ${tr('razem')} ${s(t.razem)}`);
  if (m && gl && !gl.isContextLost()) { l.push(`${tr('pamięć grafiki')}: ${m.total().toFixed(0)} MB, ${tr('najwięcej')} ${(m.now.peak / 1048576 + m.screen().bytes / 1048576).toFixed(0)} MB, ${tr('programy')} ${m.now.programs}, ${tr('sterownik')} ${s(m.now.wait)}`); for (const q of m.list().slice(0, 6)) l.push(`  ${q.mb.toFixed(1).padStart(5)} MB  ${q.n > 1 ? `${q.n}× ` : ''}${q.note}`); }
  l.push(...(more?.() ?? [])); const old = faults(), last = [...new Set(seen)].slice(-4); if (old.length || last.length) l.push(`${tr('kłopoty')}:`); for (const [at, s] of old.slice(-5)) l.push(`  ${ago(at)}: ${s}`); for (const s of last) l.push(`  ! ${s}`);
  return l;
}
/** Nakladka z danymi na stronie samego widoku; `gl()` daje obecny kontekst. */
export function show(gl, more) {
  const box = document.createElement('pre'); box.id = 'diagnoza'; document.body.append(box);
  const draw = () => { box.textContent = lines(gl(), false, more).join('\n'); }; draw(); setInterval(draw, 1000);
}
