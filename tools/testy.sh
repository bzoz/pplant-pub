#!/usr/bin/env bash
# Wszystkie testy: jedna kompilacja, a potem kazdy program z testami naraz.
# tools/testy.sh            wszystko
# tools/testy.sh samouczek  tylko programy o tej nazwie (elektrownia, samouczek, losowe, dyzur)
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
build=$(cargo test --release --no-run 2>&1) || { echo "$build" | grep -E '^(error|warning)|-->' ; echo "$build" | tail -40; exit 1; }
out=$(mktemp -d); pids=(); names=()
while read -r exe; do
  exe=$(tr '\\' / <<<"$exe"); name=$(basename "$exe" | sed 's/-[0-9a-f]*\(\.exe\)\?$//')
  [ -n "${1:-}" ] && [ "$name" != "$1" ] && continue
  n=${#names[@]}; names+=("$name")
  "$exe" >"$out/$n" 2>&1 & pids+=($!)
done < <(sed -n 's/.*Executable .*(\(.*\))$/\1/p' <<<"$build")
bad=0
for n in "${!pids[@]}"; do
  wait "${pids[$n]}" || { bad=1; echo "=== ${names[$n]}"; grep -A6 -E 'panicked' "$out/$n" | head -80; grep -E '^    [a-z_:]+$' "$out/$n" | sort -u; }
  echo "${names[$n]}: $(grep 'test result' "$out/$n")"
done
rm -r "$out"
exit $bad
