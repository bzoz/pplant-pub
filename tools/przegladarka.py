"""Czy przegladarka przyjmuje wszystko, co gra rysuje na karcie: python tools/przegladarka.py

Otwiera w Chrome gre z target/web (tools/web.sh) z ?diagnoza: elektrownie i kuchnie, w pelnym i w prostym widoku
realistycznym. Gra sama skleja i kompiluje wtedy wszystkie moduly, a strona zbiera kazda uwage przegladarki. Konczy sie
bledem przy pierwszej z nich albo gdy probka obrazu jest zla. Wersja na komputer tego nie sprawdza: jej kompilator
przyjmuje wiecej niz przegladarka.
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


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {".js": "text/javascript", ".wasm": "application/wasm", ".html": "text/html; charset=utf-8", "": "application/octet-stream"}

    def log_message(self, *_):
        pass


def check(browser, address, mode):
    page = browser.new_page(viewport={"width": 1280, "height": 800})
    page.goto(f"{address}?diagnoza={mode}")
    end = time.time() + 60
    faults, text = [], ""
    while time.time() < end and not faults and "obraz jest" not in text:
        time.sleep(0.5)
        faults = page.evaluate("grafika.errors.map(e => e.line)")
        text = page.evaluate("document.querySelector('#diagnoza pre')?.textContent || ''")
    if not faults and "obraz jest" not in text:
        faults = ["probka obrazu nie przyszla przez minute"]
    if not faults and "WebGPU |" not in text:
        faults = ["Chrome nie dal WebGPU"]
    print(f"{mode}: {'ZLE' if faults else 'dobrze'}")
    if faults:
        print("\n".join(faults), "\n---", text, sep="\n")
    page.close()
    return not faults


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=str(WEB)))
threading.Thread(target=server.serve_forever, daemon=True).start()
with sync_playwright() as p:
    chrome = p.chromium.launch(channel="chrome", args=["--enable-unsafe-webgpu"])
    fine = [check(chrome, f"http://127.0.0.1:{server.server_port}/", mode) for mode in ("pelny", "prosty", "czajnik", "czajnik-prosty")]
    chrome.close()
sys.exit(0 if all(fine) else 1)
