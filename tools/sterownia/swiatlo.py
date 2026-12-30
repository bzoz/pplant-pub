# Swiatlo sterowni: bierze gotowa bryle z przegladarki, liczy je w Blenderze i zapisuje obok modulow web/vr/sterownia.
# Uzycie: python tools/sterownia/swiatlo.py rbmk [--bok 2048] [--probki 1024] [--blender sciezka]
# Potrzebne: playwright z Chrome, numpy, Pillow i Blender. Po kazdej zmianie bryly trzeba to powtorzyc: modul porownuje jej skrot.
import argparse, base64, functools, http.server, json, os, shutil, subprocess, tempfile, threading
import numpy as np
from PIL import Image
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); WEB = os.path.join(ROOT, 'web', 'vr'); OUT = os.path.join(WEB, 'sterownia')
LAMP, ROOM = 4.0, 16.0  # te same liczby co TOP w farba.js
FUEL = {'rbmk': 'rbmk', 'zachodnia': 'pwr', 'nowa': 'heavy', 'mala': 'test', 'okret': 'sub'}
MEAN = [0.605, 1, 1, 1, 0.70, 0.51, 0.27, 0.51, 0.60, 0.575]  # uMean w farba.js

class Quiet(http.server.SimpleHTTPRequestHandler):
    extensions_map = {'.js': 'text/javascript', '.html': 'text/html', '.webp': 'image/webp', '.json': 'application/json', '': 'application/octet-stream'}
    def log_message(self, *a): pass
    def do_GET(self):
        if self.path.split('?')[0] == '/pusta': b = b'<!doctype html><script type=importmap>{"imports":{"three":"/lib/three.module.min.js"}}</script>'; self.send_response(200); self.send_header('Content-Type', 'text/html'); self.send_header('Content-Length', str(len(b))); self.end_headers(); self.wfile.write(b)
        else: super().do_GET()
http.server.ThreadingHTTPServer.request_queue_size = 256

DUMP = '''async ([fuel, size]) => { const THREE = await import('three'), { sterownia } = await import('/sterownia.js'), s = await sterownia({ THREE, kind: fuel, quality: 'lite', bake: size }), d = s.hall.dump(), b = (a, T) => { const u = new Uint8Array(new T(a).buffer); let t = ''; for (let k = 0; k < u.length; k += 32768) t += String.fromCharCode(...u.subarray(k, k + 32768)); return btoa(t); };
  return { p: b(d.p, Float32Array), i: b(d.i, Uint32Array), l: b(d.l, Float32Array), c: b(d.c, Uint8Array), lit: d.lit, stamp: d.stamp, eye: s.room.EYE, power: s.room.BAKE ?? {}, charts: s.hall.mold.charts.map(c => [c.x, c.y, Math.round(c.sx * Math.max(c.w, 1e-6)) + 1, Math.round(c.sy * Math.max(c.h, 1e-6)) + 1]) }; }'''

def bryla(fuel, size):
    from playwright.sync_api import sync_playwright
    s = http.server.ThreadingHTTPServer(('127.0.0.1', 0), functools.partial(Quiet, directory=WEB)); threading.Thread(target=s.serve_forever, daemon=True).start()
    with sync_playwright() as p:
        b = p.chromium.launch(channel='chrome', headless=True); g = b.new_page(); g.on('pageerror', lambda e: print('BLAD', e)); g.goto(f'http://127.0.0.1:{s.server_port}/pusta?styl=zwykly&wnetrze=sale'); d = g.evaluate(DUMP, [fuel, size]); b.close()
    s.shutdown(); f = lambda k, t, n: np.frombuffer(base64.b64decode(d[k]), t).reshape(-1, n) if n > 1 else np.frombuffer(base64.b64decode(d[k]), t)
    return f('p', np.float32, 3), f('i', np.uint32, 1).astype(np.int64), f('l', np.float32, 2), f('c', np.uint8, 7), d

lin = lambda c: np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
def byte(a, top): return (np.sqrt(np.clip(a / top, 0, 1)) * 255 + 0.5).astype(np.uint8)
def cube(a, s):
    'Szesc scian w kolejnosci WebGL (+x -x +y -y +z -z) z obrazu dookola, z wygladzaniem 3x3.'
    h, w, _ = a.shape; n = 3; g = (np.arange(s * n) + 0.5) / (s * n) * 2 - 1; u, v = np.meshgrid(g, g); o = np.ones_like(u); out = []
    for x, y, z in ((o, -v, -u), (-o, -v, u), (u, o, v), (u, -o, -v), (u, -v, o), (-u, -v, -o)):
        # Blender: kamera patrzy wzdluz -z swiata three, srodek obrazu to kierunek patrzenia, dol obrazu jest pierwszym wierszem.
        r = np.sqrt(x * x + y * y + z * z); lon = np.arctan2(x, -z); lat = np.arcsin(y / r); px = np.clip(((lon / (2 * np.pi) + 0.5) * w).astype(int), 0, w - 1); py = np.clip(((lat / np.pi + 0.5) * h).astype(int), 0, h - 1); out.append(a[py, px].reshape(s, n, s, n, 3).mean((1, 3)))
    return np.concatenate(out, 1)

def main():
    q = argparse.ArgumentParser(); q.add_argument('sala'); q.add_argument('--bok', type=int, default=2048); q.add_argument('--probki', type=int, default=1024); q.add_argument('--blender', default=shutil.which('blender') or os.path.expanduser('~/tools/blender-4.2.3-windows-x64/blender.exe')); q.add_argument('--zostaw'); o = q.parse_args()
    p, i, l, c, d = bryla(FUEL[o.sala], o.bok); print('bryla', len(i) // 3, 'trojkatow, skrot', d['stamp'], flush=True); skin = np.asarray(Image.open(os.path.join(OUT, 'faktury.webp')).convert('RGB')) / 255.0; s = skin.shape[1]; mean = np.stack([lin(skin[k * s:(k + 1) * s]).reshape(-1, 3).mean(0) / MEAN[k] for k in range(len(skin) // s)])
    a = np.clip(lin(c[:, :3] / 255.0) * mean[c[:, 3]], 0, 0.92); t = o.zostaw or tempfile.mkdtemp(prefix='sterownia-'); os.makedirs(t, exist_ok=True); f = os.path.join(t, 'sala.npz'); np.savez(f, p=p, i=i, l=l, a=a, g=np.stack([c[:, 4], c[:, 6]], 1).astype(np.int32), r=c[:, 5], lit=d['lit'], eye=np.array(d['eye']))
    r = subprocess.run([o.blender, '-b', '-P', os.path.join(ROOT, 'tools', 'blender', 'sterownia.py'), '--', f, t, str(o.bok), str(o.probki)], capture_output=True, text=True, encoding='utf-8', errors='replace'); print('\n'.join(x for x in r.stdout.splitlines() if x.startswith(('MAPA', 'OBRAZ', 'URZADZENIE', 'Error', 'Traceback', '  File'))), r.stderr[-1500:])
    if r.returncode: raise SystemExit(r.returncode)
    zapisz(o.sala, t, d['stamp'], o.bok, d['power'], d['charts'])
    if not o.zostaw: shutil.rmtree(t)

def drobne(raw, clean, charts):
    'Siec odszumiajaca rozmazuje latki wezsze niz kilka punktow na sasiadow; te dostaja srednia z surowej mapy.'
    n = 0
    for x, y, w, h in charts:
        if min(w, h) > 9: continue
        a = raw[y:y + h, x:x + w]; ok = a.sum(2) > 1e-7; n += 1
        if not ok.any(): clean[y - 1:y + h + 1, x - 1:x + w + 1] = 0; continue
        mean = a[ok].mean(0); b = np.where(ok[..., None], a, mean); long = 0 if h >= w else 1; b = np.repeat(b.mean(1 - long, keepdims=True), b.shape[1 - long], 1 - long)
        for _ in range(2): p = np.pad(b, [(1, 1) if k == long else (0, 0) for k in range(3)], mode='edge'); b = (np.take(p, range(0, b.shape[long]), long) + np.take(p, range(1, b.shape[long] + 1), long) + np.take(p, range(2, b.shape[long] + 2), long)) / 3
        clean[y - 1:y + h + 1, x - 1:x + w + 1] = np.pad(b, ((1, 1), (1, 1), (0, 0)), mode='edge')
    print('drobnych latek', n, 'z', len(charts))

def zapisz(sala, t, stamp, size, power, charts):
    'Jasnosc obu swiatel jest dobrana tak, zeby zwykla plyta pulpitu miala `glowne` albo `awaryjne` z opisu sali.'
    for name, file, goal in (('glowne', 'swiatlo', power.get('main', 0.75)), ('awaryjne', 'awaria', power.get('spare', 0.10))):
        m = np.load(os.path.join(t, f'{name}.npy')); drobne(np.load(os.path.join(t, f'{name}-surowe.npy')), m, charts); full = m.sum(2) > 1e-7; g = m[full]; lum = g @ np.array([0.3, 0.6, 0.1]); k = goal / max(1e-9, np.percentile(lum, 70)); print(name, 'mnoznik', round(k, 4), 'p1/50/99', np.round(np.percentile(lum * k, [1, 50, 99]), 3))
        # Pierwszy wiersz obrazu Blendera to v = 0, a tekstura w WebGL jest wgrywana bez odwracania, wiec wiersze zostaja jak sa.
        Image.fromarray(byte(m * k, LAMP)).save(os.path.join(OUT, f'{sala}-{file}.webp'), quality=88, method=6); e = np.load(os.path.join(t, f'{name}-dookola.npy')) * k; Image.fromarray(byte(cube(e, 256), ROOM)).save(os.path.join(OUT, f"{sala}-{'odbicie' if file == 'swiatlo' else 'odbicie-awaria'}.webp"), quality=80, method=6)
    json.dump({'stamp': stamp, 'size': size}, open(os.path.join(OUT, f'{sala}.json'), 'w')); print('zapisane w', OUT)
if __name__ == '__main__': main()
