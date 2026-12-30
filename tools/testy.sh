#!/usr/bin/env bash
# Wszystkie testy: jedna kompilacja, a potem kazdy program z testami naraz.
# tools/testy.sh            wszystko
# tools/testy.sh samouczek  tylko programy o tej nazwie (elektrownia, samouczek, losowe, dyzur)
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
build=$(cargo test --release --no-run 2>&1) || { echo "$build" | grep -E '^(error|warning)|-->' ; echo "$build" | tail -40; exit 1; }
# Ten test mierzy czekanie na odbior, ktory liczy sie tyle prawdziwego czasu na klatke. Obok innych testow wychodzi za dlugo.
alone=w_lekcjach_o_miescie_nie_czeka_sie_dlugo; last=
out=$(mktemp -d); pids=(); names=()
while read -r exe; do
  exe=$(tr '\\' / <<<"$exe"); name=$(basename "$exe" | sed 's/-[0-9a-f]*\(\.exe\)\?$//')
  [ -n "${1:-}" ] && [ "$name" != "$1" ] && continue
  n=${#names[@]}; names+=("$name")
  skip=(); [ "$name" = samouczek ] && { last=$exe; skip=(--skip "$alone"); }
  "$exe" "${skip[@]}" >"$out/$n" 2>&1 & pids+=($!)
done < <(sed -n 's/.*Executable .*(\(.*\))$/\1/p' <<<"$build")
bad=0
for n in "${!pids[@]}"; do
  wait "${pids[$n]}" || { bad=1; echo "=== ${names[$n]}"; grep -A6 -E 'panicked' "$out/$n" | head -80; grep -E '^    [a-z_:]+$' "$out/$n" | sort -u; }
  echo "${names[$n]}: $(grep 'test result' "$out/$n")"
done
if [ -n "$last" ]; then
  "$last" --exact "$alone" >"$out/sam" 2>&1 || { bad=1; grep -A6 panicked "$out/sam"; }
  grep -q '1 passed' "$out/sam" || { bad=1; echo "nie ma testu $alone"; }
  echo "samouczek, osobno: $(grep 'test result' "$out/sam")"
fi
rm -r "$out"
exit $bad
