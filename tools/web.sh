#!/usr/bin/env bash
# Buduje wersje do przegladarki w target/web. Potrzebuje celu wasm32-unknown-unknown
# i wasm-bindgen w wersji z Cargo.lock.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/target/narzedzia/bin:$PATH"
# Strona jest publiczna, wiec gra dzwiekami z syntezy.
export ELEKTROWNIA_WOLNE_DZWIEKI=1
cargo build --release --locked --bin elektrownia --target wasm32-unknown-unknown
rm -rf target/web
wasm-bindgen --target web --no-typescript --out-dir target/web target/wasm32-unknown-unknown/release/elektrownia.wasm
cp web/* target/web/
cp LICENSE target/web/
ls -l target/web
