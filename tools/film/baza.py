"""Serwer i Chrome (Vulkan: przy D3D11 pelna jakosc gubi obraz) dla filmu ze spaceru."""
import functools, http.server, threading, pathlib
WEB = pathlib.Path(__file__).resolve().parents[2] / "target" / "web"
class H(http.server.SimpleHTTPRequestHandler):
    extensions_map = {".js": "text/javascript", ".wasm": "application/wasm", ".html": "text/html; charset=utf-8", ".webp": "image/webp", ".css": "text/css", "": "application/octet-stream"}
    protocol_version = "HTTP/1.1"
    sink = None
    def log_message(self, *_): pass
    def do_POST(self):
        d = self.rfile.read(int(self.headers["Content-Length"])); H.sink(self.path, d)
        self.send_response(200); self.send_header("Content-Length", "0"); self.end_headers()
def serve():
    http.server.ThreadingHTTPServer.request_queue_size = 256
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(H, directory=str(WEB)))
    threading.Thread(target=s.serve_forever, daemon=True).start(); return s.server_port
def enter(p, port, w=1920, h=1080, extra=""):
    b = p.chromium.launch(channel="chrome", args=["--enable-gpu-rasterization", "--ignore-gpu-blocklist", "--force_high_performance_gpu", "--use-angle=vulkan", "--autoplay-policy=no-user-gesture-required"])
    page = b.new_page(viewport={"width": w, "height": h})
    page.on("pageerror", lambda e: print("BLAD", str(e)[:300])); page.on("console", lambda m: print("konsola", m.text[:300]) if m.type == "error" and "404" not in m.text else None)
    page.goto(f"http://127.0.0.1:{port}/vr/?n=1&pl{extra}")
    page.wait_for_function("window.diorama?.app?.plant?.layout", timeout=60000)
    names = page.evaluate("[diorama.app.plant.layout.fuel, diorama.app.plant.layout.name]")
    n = 1
    while names[0] != "pwr" and n < 9:
        n += 1; page.goto(f"http://127.0.0.1:{port}/vr/?n={n}&pl{extra}"); page.wait_for_function("window.diorama?.app?.plant?.layout", timeout=60000); names = page.evaluate("[diorama.app.plant.layout.fuel, diorama.app.plant.layout.name]")
    page.wait_for_function("document.querySelector('#stan').hidden", timeout=60000); print("n", n, names)
    page.click("#wejdz"); page.wait_for_function("diorama.app.walk?.on && !diorama.app.walk.wchodzi", timeout=90000)
    return b, page
