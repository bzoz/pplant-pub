# Swiatlo we wnetrzach: bierze bryly prosto ze strony (te same, ktore zobaczy gracz), wypieka je w Blenderze i zapisuje mapy.
#   python wypiek.py [--probki 512] [sala ...]     bez nazw: wszystkie z web/vr/wnetrza/plan.js
# Potrzebuje: zbudowanej strony (tools/web.sh vr), Playwright z Chrome, numpy i PIL oraz Blendera 5.
import sys; sys.dont_write_bytecode = True
import json, os, pathlib, subprocess, base64, threading, functools, http.server, time
import numpy as np
from PIL import Image
from playwright.sync_api import sync_playwright
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parents[2]; TMP = ROOT / 'target' / 'wypiek'; OUT = ROOT / 'web/vr/wnetrza/swiatlo'; TMP.mkdir(parents=True, exist_ok=True); OUT.mkdir(exist_ok=True)
BLENDER = os.environ.get('BLENDER') or os.path.expandvars(r'%LOCALAPPDATA%\Programs\Blender\blender-5.3.1-windows-x64\blender.exe')
arg = sys.argv[1:]; N = int(arg.pop(arg.index('--probki') + 1)) if '--probki' in arg else 512; arg = [a for a in arg if a != '--probki']
class H(http.server.SimpleHTTPRequestHandler):
    extensions_map = {'.js': 'text/javascript', '.html': 'text/html; charset=utf-8', '': 'application/octet-stream'}
    def log_message(s, *a): pass
http.server.ThreadingHTTPServer.request_queue_size = 256; srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(H, directory=str(ROOT / 'web'))); threading.Thread(target=srv.serve_forever, daemon=True).start()
PAGE = '<!doctype html><script type="importmap">{"imports":{"three":"./lib/three.module.min.js"}}</script>'
JS = '''async nazwa => { const { mapy } = await import('./wnetrza/plan.js'), { bryla, suma } = await import('./wnetrza/pokoj.js'), q = mapy()[nazwa], mod = await import(`./wnetrza/${q.plik}.js`), { f, d } = bryla(mod[q.fn], q.o, q.o.siatka), D = f.dane(f.wys), join = (k, C) => { const l = ['stale', 'krata', 'napisy', 'szklo'].filter(n => D[n] && n !== 'szklo').map(n => D[n][k]), o = new C(l.reduce((a, b) => a + b.length, 0)); let i = 0; for (const a of l) { o.set(a, i); i += a.length; } return o; };
 const names = ['stale', 'krata', 'napisy'].filter(n => D[n]); let off = 0; const I = []; for (const n of names) { const a = Uint32Array.from(D[n].I, v => v + off); I.push(a); off += D[n].P.length / 3; } const all = new Uint32Array(I.reduce((a, b) => a + b.length, 0)); let i = 0; for (const a of I) { all.set(a, i); i += a.length; }
 const nor = names.map(n => f.kosze[n].N.slice(0, 4 * f.kosze[n].n)), NN = new Int8Array(nor.reduce((a, b) => a + b.length, 0)); i = 0; for (const a of nor) { NN.set(a, i); i += a.length; } const mesh = names.flatMap((n, j) => Array(D[n].Q.length).fill(j));
 const b64 = a => { const u = new Uint8Array(a.buffer, a.byteOffset, a.byteLength); let s = ''; for (let k = 0; k < u.length; k += 32768) s += String.fromCharCode(...u.subarray(k, k + 32768)); return btoa(s); };
 return { W: f.bok, H: f.wys, suma: suma(f), cele: d.cele ?? {}, P: b64(join('P', Float32Array)), L: b64(join('L', Float32Array)), T: b64(join('T', Uint8Array)), S: b64(join('S', Uint8Array)), Q: b64(join('Q', Uint8Array)), Z: b64(join('Z', Uint8Array)), N: b64(NN), I: b64(all), M: b64(Uint8Array.from(mesh)), lampy: f.lampy.map(l => [...l.p, ...l.n, ...l.u, l.w, l.h, l.moc, ...l.c]), zestawy: f.lampy.map(l => l.zestaw), platy: b64(Uint16Array.from(Array.from(f.cw, (w, i) => [f.cx[i], f.cy[i], w, f.ch[i]]).flat())) }; }'''
def wez(names):
    with sync_playwright() as p:
        b = p.chromium.launch(channel='chrome'); pg = b.new_page(); pg.on('pageerror', lambda e: print('BLAD', e)); pg.on('console', lambda m: print('  ', m.text) if m.type == 'error' else None)
        pg.route('**/vr/pusta.html*', lambda r: r.fulfill(body=PAGE, content_type='text/html')); pg.goto(f'http://127.0.0.1:{srv.server_port}/vr/pusta.html?styl=zwykly&wnetrze=sale'); all_ = pg.evaluate("import('./wnetrza/plan.js').then(m => Object.keys(m.mapy()))"); out = {}
        for n in names or all_: out[n] = pg.evaluate(JS, n)
        b.close(); return out
KIND = dict(P=np.float32, L=np.float32, T=np.uint8, S=np.uint8, Q=np.uint8, Z=np.uint8, N=np.int8, I=np.uint32, M=np.uint8)
busy = pathlib.Path(r'C:\Users\grzyb\projects\gpu_in_use') / f'elektrownia_{os.getpid()}.txt'
def wypal(naz, q):
    a = {k: np.frombuffer(base64.b64decode(q[k]), t) for k, t in KIND.items()}
    np.savez(TMP / f'{naz}.npz', W=q['W'], H=q['H'], lampy=np.array(q['lampy'], np.float32).reshape(-1, 15), zestawy=np.array(q['zestawy']), P=a['P'], L=a['L'], T=a['T'], S=a['S'], N=a['N'], I=a['I'], Q=a['Q'], Z=a['Z'], krata=a['M'] >= 1)
    r = subprocess.run([BLENDER, '--background', '--factory-startup', '--python', str(HERE / 'piecz.py'), '--', str(TMP / f'{naz}.npz'), str(TMP / f'{naz}-w.npz'), str(N)], capture_output=True, text=True, errors='replace'); print('\n'.join(l for l in r.stdout.splitlines() if 'WYPIEK' in l or 'Error' in l or 'Traceback' in l)); assert (TMP / f'{naz}-w.npz').exists(), r.stdout[-3000:] + r.stderr[-3000:]
def iskry(a): # pojedyncze punkty jasniejsze od wszystkich sasiadow to szum wypieku, a nie swiatlo
    for _ in range(2):
        l = a @ np.array([.3, .5, .2]); m = np.max([np.roll(l, (i, j), (0, 1)) for i in (-1, 0, 1) for j in (-1, 0, 1) if i or j], 0); s = np.sum([np.roll(l, (i, j), (0, 1)) for i in (-1, 0, 1) for j in (-1, 0, 1) if i or j], 0) / 8; z = (l > 1.25 * m) | (l > 3 * s) & (s > 1e-7); a = np.where(z[..., None], a * (np.maximum(s, 1e-9) / np.maximum(l, 1e-9))[..., None], a)
    return a
def lataj(naz, q): # maly plat rzadko trafia w srodki tekseli: puste dostaja srednia sasiadow z tego samego platu, inaczej brzegi listew i poreczy sa czarne. Tak samo zakryta czesc drobnego platu
    p = TMP / f'{naz}-w.npz'; w = dict(np.load(p)); jest = kryte = w.pop('_pokrycie') > 0; H_, W_ = jest.shape; nr = np.zeros((H_ + 2, W_ + 2), np.int32); drobne = np.zeros(nr.shape, bool); ciemne = sum(v.reshape(H_, W_, -1).max(2) for v in w.values()) <= 0
    for i, (x, y, a, b) in enumerate(np.frombuffer(base64.b64decode(q['platy']), np.uint16).reshape(-1, 4).tolist()): o = (slice(max(y, 1), y + b + 2), slice(max(x, 1), x + a + 2)); nr[o] = i + 1; drobne[o] = a * b <= 64
    nr[[0, -1]] = 0; nr[:, [0, -1]] = 0; kryte = np.pad(kryte, 1); jest = kryte & (nr > 0) & ~(np.pad(ciemne, 1) & drobne); w = {k: np.pad(v.reshape(H_, W_, -1), ((1, 1), (1, 1), (0, 0))) for k, v in w.items()}; y, x = np.nonzero((nr > 0) & ~jest)
    while len(y):
        s = {k: 0 for k in w}; ile = np.zeros(len(y), np.float32)
        for i, j in ((-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (-1, 1), (1, -1), (1, 1)): c = (y + i, x + j); m = (jest[c] & (nr[c] == nr[y, x])).astype(np.float32); ile += m; s = {k: s[k] + w[k][c] * m[:, None] for k in w}
        ok = ile > 0
        if not ok.any(): break
        for k in w: w[k][y[ok], x[ok]] = s[k][ok] / ile[ok, None]
        jest[y[ok], x[ok]] = True; y, x = y[~ok], x[~ok]
    z = ~np.isin(nr[y, x], np.unique(nr[kryte])); y, x = y[z], x[z]
    for k in w: w[k][y, x] = w[k][jest].mean(0) # plat cienszy niz teksel: srednie swiatlo sali
    np.savez(p, **{k: v[1:-1, 1:-1].squeeze() for k, v in w.items()})
def gladz(a, q): # reszta szumu znika w obrebie platu: sasiedzi o podobnej jasnosci sie usredniaja, a krawedzie cieni zostaja
    H_, W_ = a.shape[:2]; nr = np.zeros((H_, W_), np.int32)
    for i, (x, y, w, h) in enumerate(np.frombuffer(base64.b64decode(q['platy']), np.uint16).reshape(-1, 4)): nr[max(y - 1, 0):y + h + 1, max(x - 1, 0):x + w + 1] = i + 1
    lum = lambda a: a @ np.array([.3, .5, .2], np.float32); a = a.astype(np.float32)
    for prog, r in ((.16, 2), (.08, 2)):
        g = np.pad(a, ((r, r), (r, r), (0, 0))); n = np.pad(nr, r); s = np.zeros_like(a); W2 = np.zeros((H_, W_, 1), np.float32); l0 = lum(a)
        # Porownuje sie srednie 3x3, bo pojedynczy punkt sam jest szumem.
        m = np.pad(l0, 1, 'edge'); m = sum(m[1 + i:H_ + 1 + i, 1 + j:W_ + 1 + j] for i in (-1, 0, 1) for j in (-1, 0, 1)) / 9; mp = np.pad(m, r)
        for i in range(-r, r + 1):
            for j in range(-r, r + 1): c = (slice(r + i, r + i + H_), slice(r + j, r + j + W_)); w = np.exp(-((mp[c] - m) / (prog * (m + 1e-4))) ** 2 - (i * i + j * j) / (r * r)) * (n[c] == nr); s += g[c] * w[..., None]; W2 += w[..., None]
        a = np.where(W2 > 0, s / np.maximum(W2, 1e-9), a)
    return a
STYK = .55 # jak mocno ciemnieje mape styk z posadzka i katy: 0 wcale
def pakuj(naz, q):
    w = np.load(TMP / f'{naz}-w.npz'); cele = {'lampy': .42, 'awaryjne': .035, 'dzien': .16, 'basen': .5, **q['cele']}; lum = lambda a: a @ np.array([.3, .5, .2]); H_, W_ = q['H'], q['W']; res = {}
    styk = w['_styk'] if '_styk' in w.files else None; styk = 1 if styk is None else (1 - STYK * np.clip(1 - gladz(np.repeat(styk[..., None], 3, 2), q)[..., :1], 0, 1))
    for k in w.files:
        if k == '_styk': continue
        a = gladz(iskry(w[k]), q) * (styk if k != 'basen' else 1); l = lum(a); on = l > 1e-7; m = np.clip(l[on], 0, np.percentile(l[on], 97) if on.any() else 1).mean() if on.any() else 1; res[k] = a * (cele.get(k, .3) / max(m, 1e-9))
    A = res.get('lampy', np.zeros((H_, W_, 3), np.float32)); za = float(max(1.0, np.percentile(A, 99.9))); enc = lambda a, z: (np.sqrt(np.clip(a / z, 0, 1)) * 255 + .5).astype(np.uint8)
    Image.fromarray(enc(A, za)[::-1]).save(OUT / f'{naz}-a.webp', quality=88, method=6)
    # Druga mapa: trzy osobne swiatla jedno pod drugim, w polowie rozdzielczosci. Sklada je karta.
    B = [lum(res[k]) if k in res else np.zeros((H_, W_), np.float32) for k in ('awaryjne', 'dzien', 'basen')]; h2, w2 = H_ // 2, W_ // 2; B = [b[:h2 * 2, :w2 * 2].reshape(h2, 2, w2, 2).mean((1, 3)) for b in B]; zb = float(max(.2, np.percentile(np.stack(B), 99.9)))
    Image.fromarray(np.concatenate([enc(b, zb) for b in B])[::-1]).save(OUT / f'{naz}-b.webp', quality=84, method=6); l = lum(A); s = json.loads((OUT / 'spis.json').read_text()) if (OUT / 'spis.json').exists() else {}
    s[naz] = {'suma': q['suma'], 'zakres': [round(za, 3), round(zb, 3)], 'sred': round(float(l[l > 1e-6].mean()), 3)}; (OUT / 'spis.json').write_text(json.dumps(dict(sorted(s.items())), indent=0) + '\n', newline='\n'); print(naz, s[naz], *[f'{(OUT / f"{naz}-{k}.webp").stat().st_size // 1024} kB' for k in 'ab'])
if __name__ == '__main__':
    D = wez(arg)
    try:
        if busy.parent.exists(): busy.write_text('wypiek swiatla wnetrz elektrowni, kilka minut, okolo 3 GB VRAM\n')
        for n, q in D.items(): t = time.time(); print(n, q['W'], 'x', q['H'], len(base64.b64decode(q['I'])) // 12, 'trojkatow,', len(q['lampy']), 'lamp'); wypal(n, q); lataj(n, q); pakuj(n, q); print('  razem', round(time.time() - t), 's')
    finally: busy.unlink(missing_ok=True)
