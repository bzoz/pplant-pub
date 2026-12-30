#!/usr/bin/env bash
# Buduje wersje do przegladarki w target/web: gre i widok 3D w target/web/vr. Potrzebuje celu wasm32-unknown-unknown
# i wasm-bindgen w wersji z Cargo.lock. Sam widok 3D buduje `tools/web.sh vr`:
# gra uruchomiona potem z target/release sama go znajdzie, a ELEKTROWNIA_WIDOK=target/web/vr wbudowuje go w program.
# Przed kazdym wydaniem: `python tools/przegladarka.py` sprawdza w Chrome, czy przegladarka przyjmuje wszystkie shadery z target/web.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/target/narzedzia/bin:$PATH"
out=target/wasm32-unknown-unknown/release
view() {
  rm -rf target/web/vr
  mkdir -p target/web/vr/font
  wasm-bindgen --target web --no-typescript --out-dir target/web/vr --out-name model "$out/vr.wasm"
  cp -r web/vr/. target/web/vr/
  cp assets/font/Barlow-Medium.ttf assets/font/Barlow-SemiBold.ttf assets/font/OFL.txt target/web/vr/font/
}
if [ "${1:-}" = vr ]; then
  cargo build --release --locked -j "${CARGO_BUILD_JOBS:-8}" --bin vr --target wasm32-unknown-unknown
  view
  ls -l target/web/vr
  exit
fi
# Prywatne dzwieki, jezeli sa, trafiaja tylko do srodka pliku .wasm, nigdy jako osobne pliki.
cargo build --release --locked --bin elektrownia --bin vr --target wasm32-unknown-unknown
rm -rf target/web
wasm-bindgen --target web --no-typescript --out-dir target/web "$out/elektrownia.wasm"
cp web/index.html web/bryla.js target/web/
view
cp LICENSE target/web/
if [ -d assets/elevenlabs ] && [ -z "${ELEKTROWNIA_WOLNE_DZWIEKI+x}" ]; then cp docs/dzwieki-w-programach.md target/web/LICENCJA-DZWIEKOW.md; fi
ls -l target/web target/web/vr
