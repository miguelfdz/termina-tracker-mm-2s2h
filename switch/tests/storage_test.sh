#!/bin/bash
set -euo pipefail
fixtures=../tests/fixtures
tmp="$(mktemp -d)"
trap 'rm -r -- "$tmp"' EXIT
mkdir -p "$tmp/2ship/saves" "$tmp/renamed/config/saves" "$tmp/other"
touch "$tmp/2ship/2ship.nro"
cp "$fixtures/new-cycle.json" "$tmp/2ship/saves/file1.json"
cp "$fixtures/new-cycle-backup.json" "$tmp/2ship/saves/file1backup.json"
cp "$fixtures/owl.json" "$tmp/2ship/saves/file2.json"
printf '%s' '{corrupt JSON' > "$tmp/2ship/saves/file4.json"
printf '%s' '{"type":"2S2H_SAVE","version":8}' > "$tmp/renamed/config/saves/file3.json"
printf '%s' '{"type":"another-game","version":7}' > "$tmp/other/file1.json"
gcc -O1 -D_GNU_SOURCE -DWASM_RT_USE_MMAP=0 -DWASM_RT_MAX_CALL_STACK_DEPTH=4096 \
    -Ibuild -Ibuild/wabt -Inative native/storage.c tests/storage_test.c build/tracker.c \
    build/wabt/wasm-rt-{impl,mem-impl,exceptions-impl}.c -lm -o "$tmp/storage_test"
"$tmp/storage_test" "$tmp"
cmp "$fixtures/new-cycle.json" "$tmp/2ship/saves/file1.json"
cmp "$fixtures/new-cycle-backup.json" "$tmp/2ship/saves/file1backup.json"
cmp "$fixtures/owl.json" "$tmp/2ship/saves/file2.json"
