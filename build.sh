#!/usr/bin/env bash
set -euo pipefail
MACHIN="${MACHIN:-machin}"
"$MACHIN" encode sha256.src blake3.src kernels.src exports.src > six.mfl
"$MACHIN" build --target wasm-freestanding six.mfl -o six.o
zig cc -target wasm32-freestanding six.o -o six.wasm -Wl,--no-entry \
  -Wl,--export=csv_count -Wl,--export=csv_parse -Wl,--export=teddy \
  -Wl,--export=json_ndjson -Wl,--export=blake3_4mb -Wl,--export=sha256_4mb \
  -Wl,--initial-memory=8388608
python3 tools/strip-custom.py six.wasm six-stripped.wasm
echo "built six.wasm (+ six-stripped.wasm)"
