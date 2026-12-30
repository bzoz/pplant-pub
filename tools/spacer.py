"""Czy da sie chodzic po elektrowni: python tools/spacer.py [zrzuty] [numery elektrowni, domyslnie samo RBMK, czyli 2]

Otwiera w Chrome bez okna strone 3D z target/web/vr (tools/web.sh vr), wchodzi do srodka prawdziwym kliknieciem, idzie
klawiszami, wpada na sciane, przechodzi przez drzwi, odwiedza kazde miejsce z listy, mierzy klatke i liczbe wywolan,
w nastawni sprawdza obwodki, podejscie do dalekiego przyrzadu i wylacza reaktor dwoma kliknieciami, a na koniec wywoluje burze
i (w RBMK) wybuch, gdy gracz jest w srodku. Jedna elektrownia trwa ok. minuty, a statek (8) jest pomijany, bo nie ma pomieszczen. Konczy sie bledem przy pierwszej uwadze konsoli
albo gdy cos nie dziala. `zrzuty` to katalog na obrazy.
Zmienna ANGLE=vulkan omija D3D11, ktory na karcie NVIDIA gubi czasem obraz przy wczytywaniu najwyzszej jakosci.
Potrzebuje Chrome i biblioteki playwright (pip install playwright).
"""
import functools
import http.server
import os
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
# Te uwagi nie sa bledem: wlasnych projektow nie ma na zwyklym serwerze, a sterownik pod Vulkanem gada o wydajnosci.
CALM = ("404", "WEBGL_multi_draw") + (("KHR_parallel_shader_compile", "GL Driver Message") if os.environ.get("ANGLE") else ())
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

# Najdalszy dzialajacy przyrzad, ktory widac z miejsca, gdzie stoi gracz: patrzy na niego i oddaje [odleglosc, x, y] na ekranie.
FAR = """() => { const w = diorama.app.walk, p = w.pokoj, V = w.p.constructor, l = []; if (!p.szukaj) return null; for (const q of p.s.hits) { if (q.wall || !q.act || q.live && !q.live()) continue; const o = w.p.clone(); o.y += 1.68; const d = new V(...q.place.at(0, 0, q.d / 2)).sub(o), L = d.length(); if (p.szukaj(o, d.normalize())?.q === q) l.push([L, q]); }
  l.sort((a, b) => b[0] - a[0]); if (!l.length) return null; const [L, q] = l[0], x = q.place.o[0] - w.p.x, z = q.place.o[2] - w.p.z; w.yaw = Math.atan2(-x, -z); w.pitch = Math.atan2(q.place.o[1] - 1.68, Math.hypot(x, z)); window.cel = q; return L; }"""
NEAR = "() => { const w = diorama.app.walk, o = cel.place.o; return Math.hypot(w.p.x - o[0], w.p.z - o[2]); }"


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
    page.goto(f"http://127.0.0.1:{port}/vr/?n={n}&pl&wnetrze=sale")
    page.wait_for_function("window.diorama?.app?.plant?.layout && document.querySelector('#stan').hidden", timeout=60000)
    kind = page.evaluate("diorama.app.plant.layout.fuel")
    if kind == "rocket":
        print("pominiete: statek nie ma pomieszczen, wiec nie ma tam spaceru")
        page.close()
        return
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
    rooms = {q[0] for q in page.evaluate(f"{WALK}.lista()")}
    corridor = "korytarz" if "korytarz" in rooms else at()[0]  # okret ma same sale
    # Do sciany: po czterech sekundach biegu gracz stoi w miejscu i nadal jest na podlodze.
    page.evaluate(f"{WALK}.skocz('{corridor}')")
    time.sleep(0.6)
    page.evaluate(f"{WALK}.yaw += 1.2")
    page.keyboard.down("ShiftLeft")
    walk(1.6)
    a = at()
    walk(0.6)
    page.keyboard.up("ShiftLeft")
    b = at()
    check("sciana zatrzymuje", b[0] != corridor or abs(a[1] - b[1]) + abs(a[3] - b[3]) < 6, f"{b[0]}")
    worst, slow = [0, 0, 0], ""
    for room, spot, *_ in page.evaluate(f"{WALK}.lista()"):
        page.evaluate(f"{WALK}.skocz('{room}', '{spot}')")
        time.sleep(0.55)
        cost = page.evaluate(COST)
        slow = f"{room}/{spot}" if cost[0] > worst[0] else slow
        worst = [max(x, y) for x, y in zip(worst, cost)]
        if at()[0] != room:
            check(f"miejsce {room}/{spot}", False)
        if OUT:
            print(f"      {room}/{spot}: {cost[0]:.1f} ms, {cost[1]} wywolan, {cost[2] // 1000} tys. trojkatow")
            page.screenshot(path=str(OUT / f"{kind}-{room}-{spot}.jpg"), type="jpeg", quality=88)
    check("wszystkie miejsca z listy", worst[1] < 150, f"najgorzej {worst[0]:.1f} ms ({slow}), {worst[1]} wywolan, {worst[2] // 1000} tys. trojkatow")
    page.evaluate(f"{WALK}.skocz('sterownia')")
    time.sleep(0.8)
    marks = lambda: page.evaluate(f"{WALK}.pokoj.s.hall.meshes.dziala.visible && {WALK}.pokoj.s.hall.meshes.dziala.geometry.instanceCount")
    check("obwodki po wejsciu do nastawni", marks() > 8, f"{marks()} przyrzadow")
    desks = [q[1] for q in page.evaluate(f"{WALK}.lista()") if q[0] == "sterownia"]
    check("pulpit reaktora i instruktora na liscie", {"reaktor", "instruktor"} <= set(desks))
    page.evaluate(f"{WALK}.skocz('sterownia', 'wejscie')")
    time.sleep(0.6)
    far = page.evaluate(FAR)
    time.sleep(0.3)
    page.evaluate(f"(() => {{ const f = diorama.app.field; {WALK}.tup(f.x + f.w / 2, f.y + f.h / 2); }})()")
    page.wait_for_function(f"!{WALK}.idzie && !{WALK}.patrzy", timeout=15000)
    left = page.evaluate(NEAR)
    check("stukniecie podprowadza do dalekiego przyrzadu", far > 3 and left < 1.4, f"z {far:.1f} m na {left:.1f} m")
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
    page.evaluate("diorama.app.again()")
    time.sleep(0.6)
    if page.evaluate("diorama.app.world.kind") == "land" and page.evaluate("diorama.app.plant.layout.faults?.length ?? 1"):
        storm(page, kind)
    if kind == "rbmk":
        blast(page, kind)
    if page.evaluate(f"{WALK}.on"):
        page.evaluate(f"{WALK}.wyjdz()")
    time.sleep(0.4)
    check("wyjscie na zewnatrz", not page.evaluate(f"{WALK}.on"))
    check("czysta konsola", not talk, "; ".join(talk[:3]))
    page.close()


def storm(page, kind):
    """Praca na wlasne potrzeby przynosi burze: chmury, deszcz i piorun, a Od nowa ja konczy."""
    page.evaluate("diorama.app.fault('island')")
    try:
        page.wait_for_function("diorama.app.world.storm?.v > 0.5", timeout=15000)
        time.sleep(3)
        check("burza przychodzi z praca na wlasne potrzeby", page.evaluate("diorama.app.world.storm.rain.visible"))
    except Exception:
        check("burza przychodzi z praca na wlasne potrzeby", False)
    page.evaluate("diorama.app.again()")
    time.sleep(5)
    check("Od nowa konczy burze", page.evaluate("diorama.app.world.storm.v") < 0.05)


def blast(page, kind):
    """Noc w Czarnobylu z nastawni: swiatlo slabnie, wychodzi karta z guzikiem, a Od nowa wszystko cofa."""
    page.evaluate(f"{WALK}.skocz('sterownia', 'reaktor')")
    time.sleep(0.8)
    page.evaluate("diorama.app.fault('night')")
    page.wait_for_function(f"{WALK}.wstrzas.od.wybuch !== undefined", timeout=60000)
    lamps = []
    for _ in range(16):
        lamps.append(page.evaluate(f"{WALK}.wstrzas.lampa"))
        time.sleep(0.25)
    check("wybuch gasi swiatlo w nastawni i wraca ono slabsze", min(lamps) < 0.35 and 0.3 < lamps[-1] < 0.95, f"najmniej {min(lamps):.2f}, potem {lamps[-1]:.2f}")
    page.wait_for_selector("#spacer .wiesc button", timeout=20000)
    if OUT:
        page.screenshot(path=str(OUT / f"{kind}-wybuch.jpg"), type="jpeg", quality=88)
    page.click("#spacer .wiesc button")
    time.sleep(1.5)
    check("karta o wybuchu prowadzi na zewnatrz", page.evaluate(f"!{WALK}.on || {WALK}.tu === 'teren'"))
    page.evaluate("diorama.app.again()")
    time.sleep(1)
    check("Od nowa cofa wybuch", page.evaluate(f"{WALK}.wstrzas.od.wybuch === undefined && diorama.app.plant.S[19] < 0.02"))


http.server.ThreadingHTTPServer.request_queue_size = 256
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=str(WEB)))
threading.Thread(target=server.serve_forever, daemon=True).start()
if OUT:
    OUT.mkdir(parents=True, exist_ok=True)
with sync_playwright() as p:
    chrome = p.chromium.launch(channel="chrome", args=["--enable-gpu-rasterization", "--ignore-gpu-blocklist"] + (["--use-angle=" + os.environ["ANGLE"]] if os.environ.get("ANGLE") else []))
    for n in PLANTS:
        visit(chrome, server.server_port, n)
    chrome.close()
sys.exit(1 if bad else 0)
