"""Gotowe obrazy dla telefonu: faktury w jednym pliku i elektrownia dookola na wypadek, gdy przegladarka nie da grafiki 3D.

python tools/swiat/faktury.py [faktury] [obrot]   wymaga playwright, Pillow i Chrome; najpierw bash tools/web.sh vr

Na komputerze faktury liczy karta (makeDetail w look.js). Telefon dostaje je policzone: swiat/lekki/faktury.webp ma 14 wierszy,
a w kazdym cztery kanaly obok siebie jako odcienie szarosci. swiat/obrot to 24 obrazy BWR co 15 stopni.
"""
import base64
import io
import pathlib
import sys
import threading

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import vr
from PIL import Image
from playwright.sync_api import sync_playwright

OUT = ROOT / "web" / "vr" / "swiat"
N, TURNS = 256, 24
SHEET = """n => { const { renderer: r, shared } = window.diorama, gl = r.getContext(), t = r.properties.get(shared.uDetail.value).__webglTexture, w = shared.uDetail.value.image.width, level = Math.log2(w / n), f = gl.createFramebuffer(), out = [];
gl.bindFramebuffer(gl.FRAMEBUFFER, f); for (let l = 0; l < 14; l++) { const d = new Uint8Array(4 * n * n); gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, t, level, l); gl.readPixels(0, 0, n, n, gl.RGBA, gl.UNSIGNED_BYTE, d); let s = ''; for (let k = 0; k < d.length; k += 8192) s += String.fromCharCode(...d.subarray(k, k + 8192)); out.push(btoa(s)); }
gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.deleteFramebuffer(f); r.resetState(); return out; }"""
LOOK = """k => { const a = window.diorama.app, { orbit: o, camera: c, plant: p } = window.diorama; a.fixed = true; a.view.now = null; a.view.pull = null; c.clearViewOffset(); const s = p.size.clone().multiplyScalar(p.fit), t = k / %d * Math.PI * 2, d = s.length() * 1.45;
o.target.set(0, s.y * .30, 0); c.position.set(Math.sin(t) * d * .82, s.y * .30 + d * .46, Math.cos(t) * d * .82); o.minDistance = 0; o.maxDistance = 99; o.update(); }""" % TURNS

if __name__ == "__main__":
    what = sys.argv[1:] or ["faktury", "obrot"]
    server = vr.serve(0)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with sync_playwright() as p:
        browser = p.chromium.launch(channel="chrome", headless=True, args=["--use-angle=d3d11", "--enable-gpu", "--ignore-gpu-blocklist"])
        page = browser.new_page(viewport={"width": 720, "height": 900})
        page.goto(f"http://localhost:{server.server_address[1]}/vr/?n=0&pl&tryb=pelny&styl=zwykly&wnetrze=sale")
        page.wait_for_function("window.diorama?.stats.state === 'działa'", timeout=120000)
        if "faktury" in what:
            sheet = Image.new("L", (4 * N, 14 * N))
            for row, text in enumerate(page.evaluate(SHEET, N)):
                for k, channel in enumerate(Image.frombytes("RGBA", (N, N), base64.b64decode(text)).split()):
                    sheet.paste(channel, (k * N, row * N))
            sheet.save(OUT / "lekki" / "faktury.webp", quality=72, method=6)
        if "obrot" in what:
            (OUT / "obrot").mkdir(exist_ok=True)
            page.add_style_tag(content="#bok, #prawo, #ujecia, #karta { display: none !important; }")
            page.evaluate("window.diorama.app.all(true)")
            page.wait_for_timeout(4000)
            for k in range(TURNS):
                page.evaluate(LOOK, k)
                page.wait_for_timeout(350)
                Image.open(io.BytesIO(page.screenshot())).convert("RGB").save(OUT / "obrot" / f"{k:02}.webp", quality=68, method=6)
        browser.close()
    for f in [OUT / "lekki" / "faktury.webp", *sorted((OUT / "obrot").glob("*.webp"))]:
        print(f.name, f.stat().st_size)
