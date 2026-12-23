#!/usr/bin/env bash
# Buduje wersje do przegladarki w target/web. Potrzebuje celu wasm32-unknown-unknown
# i wasm-bindgen w wersji z Cargo.lock.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/target/narzedzia/bin:$PATH"
# Prywatne dzwieki, jezeli sa, trafiaja tylko do srodka pliku .wasm, nigdy jako osobne pliki.
cargo build --release --locked --bin elektrownia --target wasm32-unknown-unknown
rm -rf target/web
wasm-bindgen --target web --no-typescript --out-dir target/web target/wasm32-unknown-unknown/release/elektrownia.wasm
cp web/* target/web/
cp LICENSE target/web/
if [ -d assets/elevenlabs ] && [ -z "${ELEKTROWNIA_WOLNE_DZWIEKI+x}" ]; then cp docs/dzwieki-w-programach.md target/web/LICENCJA-DZWIEKOW.md; fi
ls -l target/web
