"""Film ze spaceru po PWR: python tools/film/kreci.py podglad|film. Wynik w target/film: klatki co 3 s albo obraz.h264 i dzwiek.f32 (48 kHz, stereo)."""
import sys, json, time, pathlib, subprocess, shutil
sys.stdout.reconfigure(encoding="utf-8")
from playwright.sync_api import sync_playwright
import baza
T = pathlib.Path(__file__).resolve().parent; D = T.parents[1] / "target" / "film"; D.mkdir(parents=True, exist_ok=True); film = sys.argv[1] == "film"; Z = D / "klatki"; shutil.rmtree(Z, ignore_errors=True); Z.mkdir()
raw = open(D / "obraz.h264", "wb") if film else None
def sink(p, d):
    if p == "/film": raw.write(d)
    elif p == "/dzwiek": (D / "dzwiek.f32").write_bytes(d)
    else: (Z / (p.split("/")[-1] + ".jpg")).write_bytes(d)
baza.H.sink = sink; port = baza.serve(); t = time.time()
w, h = (1920, 1080) if film else (640, 360)
with sync_playwright() as p:
    b, page = baza.enter(p, port, w, h); print("wejscie", round(time.time() - t, 1))
    print(page.evaluate("diorama.app.renderer.getContext().getParameter(37446)")); page.set_default_timeout(900000)
    o = dict(fps=60 if film else 30, w=w, h=h, ostrosc=2 if film else 1, dzwiek=film, film=film, co=0 if film else 3, max=330, trasa=(T / "trasa.js").read_text("utf-8"))
    q = page.evaluate((T / "spacer_film.js").read_text("utf-8"), o); print(q["sekund"], "s filmu,", round(time.time() - t, 1), "s pracy"); print("\n".join(q["raport"])); b.close()
if raw: raw.close()
