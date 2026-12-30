"""Widok 3D na tym komputerze: python tools/vr.py [port]

Wystawia target/web tylko pod adresem 127.0.0.1 i otwiera strone w przegladarce. Taki adres przegladarka uznaje
za bezpieczny, wiec w Chrome dziala WebXR: wystarczy wlaczone Virtual Desktop albo inny program OpenXR.
Pliki strony ida wprost z web/vr, wiec po zmianie wystarczy ja odswiezyc. Program z modelem buduje tools/web.sh vr.
Bez otwierania przegladarki: --cicho.
"""
import functools
import http.server
import json
import pathlib
import sys
import webbrowser

ROOT = pathlib.Path(__file__).resolve().parent.parent
BUILT = ROOT / "target" / "web"
SOURCE = ROOT / "web"
PLANS = ROOT / "projekty"
# Windows potrafi miec w rejestrze inne typy dla .js, a modul musi miec wlasciwy.
TYPES = {".js": "text/javascript", ".mjs": "text/javascript", ".wasm": "application/wasm", ".html": "text/html; charset=utf-8", ".ttf": "font/ttf", ".json": "application/json", ".glb": "model/gltf-binary", "": "application/octet-stream"}


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, **TYPES}

    def translate_path(self, path):
        built = pathlib.Path(super().translate_path(path))
        if path.split("?")[0].endswith("/"):
            built = built / "index.html"
        own = SOURCE / built.relative_to(BUILT)
        return str(own if own.is_file() else built)

    def do_GET(self):
        # Elektrownie, ktore gra na tym komputerze zapisala w katalogu projekty: projekty, kopie robocze, zaliczone zlecenia i rysunek z przycisku Widok 3D.
        if self.path.split("?")[0] != "/vr/projekty.json":
            return super().do_GET()
        files = sorted([*PLANS.glob("*.json"), *PLANS.glob("kopia-*.txt"), *PLANS.glob("zlecenie-*-zaliczone.txt"), *PLANS.glob("widok-3d.txt")])
        text = json.dumps([[f.name, f.read_text(encoding="utf-8", errors="replace")] for f in files]).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(text)))
        self.end_headers()
        self.wfile.write(text)

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def log_message(self, *args):
        pass


class Server(http.server.ThreadingHTTPServer):
    # Przegladarka pyta o kilkanascie modulow naraz, a domyslna kolejka ma piec miejsc.
    request_queue_size = 64


def serve(port):
    return Server(("127.0.0.1", port), functools.partial(Handler, directory=str(BUILT)))


if __name__ == "__main__":
    words = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not (BUILT / "vr" / "model_bg.wasm").is_file():
        sys.exit("Najpierw zbuduj model: bash tools/web.sh vr")
    port = int(words[0]) if words else 8093
    server = serve(port)
    where = f"http://localhost:{port}/vr/"
    print(f"Widok 3D: {where}\nCtrl+C konczy.")
    if "--cicho" not in sys.argv:
        webbrowser.open(where)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
