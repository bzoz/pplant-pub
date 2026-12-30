"""Male wersje obrazkow swiata 3D dla telefonow: web/vr/swiat/lekki. Uruchomic po kazdej zmianie duzych.

python tools/swiat/lekkie.py  (potrzebny Pillow)
"""
import pathlib
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parents[2] / "web" / "vr" / "swiat"
SIZES = {"niebo-dzien": (2048, 535), "niebo-zmierzch": (2048, 535), "drzewa": (1536, 1024), "drzewa-n": (768, 512), "mapa": (1024, 1024), "trawa": (512, 512), "laka": (512, 512), "beton": (1024, 1024), "blacha": (1024, 1024), "asfalt": (768, 768), "grunt": (768, 768), "zwir": (768, 768)}
QUALITY = {"niebo-dzien": 90, "niebo-zmierzch": 90, "drzewa": 80}

if __name__ == "__main__":
    (HERE / "lekki").mkdir(exist_ok=True)
    for name, size in SIZES.items():
        i = Image.open(HERE / f"{name}.webp")
        # Kolor lisci pod przezroczystoscia zostaje, wiec kanaly zmniejsza sie osobno.
        i = Image.merge(i.mode, [c.resize(size, Image.LANCZOS) for c in i.split()])
        to = HERE / "lekki" / f"{name}.webp"
        i.save(to, quality=QUALITY.get(name, 80), method=6, exact=True)
        print(name, i.size, to.stat().st_size // 1024, "KB")
