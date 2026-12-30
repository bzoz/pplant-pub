"""Co w salach spaceru wisi w powietrzu: python tools/film/wisi.py [opcje] [sala ...]

Buduje sale z web/vr/wnetrza ta sama funkcja co gra i sprawdza, ktora czesc nie laczy sie z budynkiem. Nazwy sal to nazwy map
swiatla (maszynownia-3, basen, korytarz-b, kopula-3, sluza, rbmk, bwr, candu, kule, otwarty, maly, okret); bez nazw: wszystkie.
Wypieku nie potrzebuje, wiec mozna go puszczac po kazdej zmianie. Jedna sala trwa kilka sekund.

  WISI      czesc (albo kilka zlaczonych), ktorej nic nie laczy z posadzka, sciana ani stropem; `blisko` to najmniejsza szpara
  PRZESLO   rura albo belka, ktora idzie w poziomie dalej niz --przeslo metrow bez podpory (wolny koniec liczy sie podwojnie)
  PRZENIKA  os rury przebija cudza bryle (tylko z --przenika; przejscia przez sciany i stropy sie nie licza)

  --tol 0.015    jaka szpara w metrach to jeszcze styk
  --przeslo 6    dopuszczalne przeslo; 0 wylacza
  --przenika     takze przenikanie
  --zdaleka      sprawdza uproszczony ksztalt, ktory gra pokazuje z daleka: czy nie znikaja w nim liny i wsporniki (--tol 0.04)
  --zdjecia 24   zdjecie kazdego rodzaju (w: wisi, p: przeslo, na czerwono) do target/wisi i arkusz ze wszystkimi
  --json PLIK    wynik do pliku

Przy kazdej czesci jest miejsce w kodzie (plik:wiersz:kolumna), od samej bryly w gore. Napisy moga odstawac o 4 cm i niczego nie
trzymaja. Woda, drzwi i to, co powstaje dopiero w grze (`gotowe`, `zyj`), sie nie liczy. Konczy sie bledem, gdy cos wisi.
"""
import argparse, base64, functools, http.server, io, json, pathlib, sys, threading, time
from playwright.sync_api import sync_playwright
sys.stdout.reconfigure(encoding="utf-8")
T = pathlib.Path(__file__).resolve().parent; ROOT = T.parents[1]; OUT = ROOT / "target" / "wisi"
PAGE = '<!doctype html><script type="importmap">{"imports":{"three":"./lib/three.module.min.js"}}</script>'


class H(http.server.SimpleHTTPRequestHandler):
    extensions_map = {".js": "text/javascript", ".html": "text/html; charset=utf-8", "": "application/octet-stream"}

    def log_message(self, *_):
        pass


def licz(nazwy, tol=0.015, przeslo=6.0, przenika=False, zdjecia=0, zdaleka=False):
    http.server.ThreadingHTTPServer.request_queue_size = 256
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(H, directory=str(ROOT / "web")))
    threading.Thread(target=s.serve_forever, daemon=True).start()
    with sync_playwright() as p:
        b = p.chromium.launch(channel="chrome", args=["--use-angle=vulkan", "--ignore-gpu-blocklist"]); g = b.new_page(); g.set_default_timeout(300000)
        g.on("pageerror", lambda e: print("BLAD", str(e)[:400])); g.on("console", lambda m: print("konsola", m.text[:300]) if m.type == "error" else None)
        g.route("**/vr/pusta.html*", lambda r: r.fulfill(body=PAGE, content_type="text/html")); g.goto(f"http://127.0.0.1:{s.server_port}/vr/pusta.html?styl=zwykly&wnetrze=sale")
        jest = g.evaluate("import('./wnetrza/plan.js').then(m => Object.keys(m.mapy()))"); zle = [n for n in nazwy if n not in jest]
        if zle:
            sys.exit(f"nie ma sali {', '.join(zle)}; sa: {', '.join(jest)}")
        for n in nazwy or [q for q in jest if q != "zaslepka"]:
            t = time.time(); w = g.evaluate((T / "wisi.js").read_text("utf-8"), dict(nazwa=n, tol=tol, przesel=przeslo, przenika=przenika, zdjecia=zdjecia, zdaleka=zdaleka)); w["czas"] = time.time() - t; yield w
        b.close()


def arkusz(nazwa, zdj):
    from PIL import Image, ImageDraw
    d = OUT / nazwa; d.mkdir(parents=True, exist_ok=True); [q.unlink() for q in d.glob("*.jpg")]; l = []
    for k, u in zdj:
        i = Image.open(io.BytesIO(base64.b64decode(u.split(",")[1]))); i.save(d / f"{k}.jpg", quality=88); ImageDraw.Draw(i).text((6, 4), k, fill="yellow", stroke_width=2, stroke_fill="black", font_size=22); l.append(i)
    if l:
        w, h = l[0].size; k = 4; A = Image.new("RGB", (k * w, -(-len(l) // k) * h)); [A.paste(i, (n % k * w, n // k * h)) for n, i in enumerate(l)]; A.save(OUT / f"{nazwa}.jpg", quality=85); print("  zdjecia:", OUT / f"{nazwa}.jpg")


P = lambda v: "(" + ", ".join(f"{x:.2f}" for x in v) + ")"
if __name__ == "__main__":
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); a.add_argument("sale", nargs="*"); a.add_argument("--tol", type=float, default=0.015); a.add_argument("--przeslo", type=float, default=6.0); a.add_argument("--przenika", action="store_true"); a.add_argument("--zdjecia", type=int, nargs="?", const=24, default=0); a.add_argument("--zdaleka", action="store_true"); a.add_argument("--json"); o = a.parse_args(); razem = 0; wszystko = []
    for w in licz(o.sale, o.tol, o.przeslo, o.przenika, o.zdjecia, o.zdaleka):
        wszystko.append({k: v for k, v in w.items() if k != "zdj"}); razem += w["sztuk"]
        print(f"\n== {w['nazwa']}: {w['trojkatow'] // 1000} tys. trojkatow, {w['bryl']} bryl, wisi {w['sztuk']} w {len(w['wisi'])} rodzajach, dlugich przesel {len(w['przesla'])}" + (f", przenikan {len(w['ciecia'])}" if o.przenika else "") + f"  ({w['czas']:.1f} s)")
        for i, q in enumerate(w["wisi"], 1):
            m = [(x + y) / 2 for x, y in zip(q["lo"], q["hi"])]; r = [y - x for x, y in zip(q["lo"], q["hi"])]; b = q["blisko"]
            print(f"  WISI {i:2} {'napis ' if q.get('napis') else ''}{q['co']} w {P(m)} rozmiar {P(r)} bryl {q['bryl']}, " + (f"blisko {b['m'] * 100:.1f} cm: {b['co']}" if b else "nic w promieniu 8 m") + f"\n          {q['gdzie']}" + (f"\n          i jeszcze {len(q['tez'])} takich: " + " ".join(P(e) for e in q["tez"][:6]) + (" ..." if len(q["tez"]) > 6 else "") if q["tez"] else ""))
        for i, q in enumerate(w["przesla"], 1):
            print(f"  PRZESLO {i:2} {q['m']:.1f} m od {P(q['a'])} do {P(q['b'])}, promien {q['r']:.3f}, stykow {q['podpor']}\n          {q['gdzie']}")
        for q in w["ciecia"]:
            print(f"  PRZENIKA {q['ile']}x, np. w {P(q['p'])}, promien {q['r']:.3f}\n          {q['a']}\n          przez {q['b']}")
        if o.zdjecia:
            arkusz(w["nazwa"], w["zdj"])
    if o.json:
        pathlib.Path(o.json).write_text(json.dumps(wszystko, ensure_ascii=False), "utf-8")
    print(f"\nrazem wisi {razem}"); sys.exit(1 if razem else 0)
