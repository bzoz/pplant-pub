"""Czy da sie chodzic po elektrowni: python tools/spacer.py [zrzuty] [numery elektrowni, domyslnie samo RBMK, czyli 2]

Otwiera w Chrome bez okna strone 3D z target/web/vr (tools/web.sh vr), wchodzi do srodka prawdziwym kliknieciem, idzie
klawiszami, wpada na sciane, przechodzi przez drzwi, odwiedza kazde miejsce z listy, mierzy klatke i liczbe wywolan,
a w nastawni wylacza reaktor dwoma kliknieciami. Jedna elektrownia trwa ok. pol minuty. Konczy sie bledem przy pierwszej uwadze konsoli
albo gdy cos nie dziala. `zrzuty` to katalog na obrazy.
Potrzebuje Chrome i biblioteki playwright (pip install playwright).
"""
import functools
import http.server
import pathlib
import sys
import threading
import time

from playwright.sync_api import sync_playwright

WEB = pathlib.Path(__file__).resolve().parent.parent / "target" / "web"
sys.stdout.reconfigure(encoding="utf-8")
OUT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
PLANTS = sys.argv[2:] or ["2"]
WALK = "diorama.app.walk"
# Ta uwaga nie jest bledem: wlasnych projektow nie ma na zwyklym serwerze.
CALM = ("404", "WEBGL_multi_draw")
COST = """async () => { const a = diorama.app, r = a.renderer, g = r.getContext(), q = new Uint8Array(4), wait = () => g.readPixels(0, 0, 1, 1, g.RGBA, g.UNSIGNED_BYTE, q), t = [];
  for (let i = 0; i < 9; i++) { await new Promise(requestAnimationFrame); wait(); const s = performance.now(); r.info.reset(); a.tick(1 / 60); wait(); t.push(performance.now() - s); }
  t.sort((x, y) => x - y); return [t[4], a.load.calls, a.load.triangles]; }"""
# Podchodzi do wylacznika od przodu pulpitu i patrzy na niego. Oddaje, czy sala go ma.
COME = """() => { const w = diorama.app.walk, q = w.pokoj.s?.hall.hits.find(q => q.act?.id === 'scram'); if (!q) return false; const [x, y, z] = q.place.o, n = q.place.z, h = Math.hypot(n[0], n[2]);
  w.p.set(x + n[0] / h * 1.1, w.p.y, z + n[2] / h * 1.1); w._pchnij(w.p); const a = x - w.p.x, b = z - w.p.z; w.yaw = Math.atan2(-a, -b); w.pitch = Math.atan2(y - w.p.y - 1.7, Math.hypot(a, b)); return true; }"""
# Gdzie na ekranie jest wylacznik `id`: srodek wszystkich punktow, w ktore trafia promien z kamery.
FIND = """async id => { const T = await import('three'), w = diorama.app.walk, r = new T.Raycaster(), f = diorama.app.field; let n = 0, a = 0, b = 0; r.far = 4;
  for (let y = -0.3; y < 0.3; y += 0.02) for (let x = -0.3; x < 0.3; x += 0.012) { r.setFromCamera(new T.Vector2(x, y), w.kamera); if (w.pokoj.s.pick(r)?.id === id) { n++; a += x; b += y; } }
  return n ? [f.x + (a / n + 1) / 2 * f.w, f.y + (1 - b / n) / 2 * f.h] : null; }"""


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {".js": "text/javascript", ".wasm": "application/wasm", ".html": "text/html; charset=utf-8", ".webp": "image/webp", ".css": "text/css", "": "application/octet-stream"}

    def log_message(self, *_):
        pass


bad = []


def check(name, good, more=""):
    print("ok  " if good else "ZLE ", name, more)
    if not good:
        bad.append(name)


def visit(browser, port, n):
    page = browser.new_page(viewport={"width": 1280, "height": 720})
    talk = []
    page.on("console", lambda m: talk.append(m.text[:300]) if m.type in ("error", "warning") and not any(c in m.text for c in CALM) else None)
    page.on("pageerror", lambda e: talk.append(str(e)[:300]))
    page.goto(f"http://127.0.0.1:{port}/vr/?n={n}&pl")
    page.wait_for_function("window.diorama?.app?.plant?.layout && document.querySelector('#stan').hidden", timeout=60000)
    kind = page.evaluate("diorama.app.plant.layout.fuel")
    start = time.time()
    page.click("#wejdz")
    page.wait_for_function(f"{WALK}?.on && !{WALK}.wchodzi", timeout=60000)
    check(f"{kind}: wejscie do srodka", True, f"{time.time() - start:.1f} s")
    at = lambda: page.evaluate(f"[{WALK}.tu, {WALK}.p.x, {WALK}.p.y, {WALK}.p.z]")

    def walk(seconds, key="KeyW"):
        page.keyboard.down(key)
        time.sleep(seconds)
        page.keyboard.up(key)

    a = at()
    walk(1.0)
    b = at()
    gone = ((a[1] - b[1]) ** 2 + (a[3] - b[3]) ** 2) ** 0.5
    check("klawisz W idzie", 0.8 < gone < 3.5, f"{gone:.2f} m")
    # Do sciany: po czterech sekundach biegu gracz stoi w miejscu i nadal jest na podlodze.
    page.evaluate(f"{WALK}.skocz('korytarz')")
    time.sleep(0.6)
    page.evaluate(f"{WALK}.yaw += 1.2")
    page.keyboard.down("ShiftLeft")
    walk(1.6)
    a = at()
    walk(0.6)
    page.keyboard.up("ShiftLeft")
    b = at()
    check("sciana zatrzymuje", b[0] != "korytarz" or abs(a[1] - b[1]) + abs(a[3] - b[3]) < 6, f"{b[0]}")
    worst = [0, 0, 0]
    for room, spot, *_ in page.evaluate(f"{WALK}.lista()"):
        page.evaluate(f"{WALK}.skocz('{room}', '{spot}')")
        time.sleep(0.55)
        cost = page.evaluate(COST)
        worst = [max(x, y) for x, y in zip(worst, cost)]
        if at()[0] != room:
            check(f"miejsce {room}/{spot}", False)
        if OUT:
            print(f"      {room}/{spot}: {cost[0]:.1f} ms, {cost[1]} wywolan, {cost[2] // 1000} tys. trojkatow")
            page.screenshot(path=str(OUT / f"{kind}-{room}-{spot}.jpg"), type="jpeg", quality=88)
    check("wszystkie miejsca z listy", worst[1] < 150, f"najgorzej {worst[0]:.1f} ms, {worst[1]} wywolan, {worst[2] // 1000} tys. trojkatow")
    page.evaluate(f"{WALK}.skocz('sterownia')")
    time.sleep(0.8)
    near = page.evaluate(COME)
    time.sleep(0.4)
    check("w nastawni jest wylacznik", near)
    down = lambda: page.evaluate("diorama.app.plant.S[16]") > 0.5
    lid = near and page.evaluate(FIND, "cover")
    if lid:
        page.mouse.click(*lid)
        time.sleep(0.6)
        check("klapka chroni wylacznik", not down())
    knob = near and page.evaluate(FIND, "scram")
    if knob:
        page.mouse.click(*knob)
        time.sleep(0.8)
    check("klikniecie wylacza reaktor", down())
    if OUT:
        page.screenshot(path=str(OUT / f"{kind}-wylacznik.jpg"), type="jpeg", quality=88)
    page.evaluate(f"{WALK}.wyjdz()")
    time.sleep(0.4)
    check("wyjscie na zewnatrz", not page.evaluate(f"{WALK}.on"))
    check("czysta konsola", not talk, "; ".join(talk[:3]))
    page.close()


http.server.ThreadingHTTPServer.request_queue_size = 256
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=str(WEB)))
threading.Thread(target=server.serve_forever, daemon=True).start()
if OUT:
    OUT.mkdir(parents=True, exist_ok=True)
with sync_playwright() as p:
    chrome = p.chromium.launch(channel="chrome", args=["--enable-gpu-rasterization", "--ignore-gpu-blocklist"])
    for n in PLANTS:
        visit(chrome, server.server_port, n)
    chrome.close()
sys.exit(1 if bad else 0)
