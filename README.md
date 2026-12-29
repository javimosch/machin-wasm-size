# machin-wasm-size

One freestanding `wasm32-unknown-unknown` module with six workloads, written in [machin](https://github.com/javimosch/machin) (MFL) — the clean-room entry against Blood's claim of **1.36× smaller than Rust, after gzip**.

The six workloads (from the public benchmark contract):

| workload | kernel |
|---|---|
| csv_parse | RFC 4180 field walk, FNV-1a fold |
| csv_count | RFC 4180 record counter |
| regex_teddy | 16-needle longest-match scan |
| json_ndjson | newline-delimited JSON key/number fold |
| blake3_4mb | BLAKE3 (from the public spec) |
| sha256_4mb | SHA-256 (FIPS 180-4) |

## Benchmark — honest numbers

Both modules: zero host imports, `wasm32-unknown-unknown`, no wasm-opt applied to either binary, measured on the exact executed bytes with `gzip -9 -n`.

| module | raw | gzip -9 |
|---|---|---|
| **machin (MFL, freestanding runtime-less codegen)** | 8,854 | **4,530** |
| Rust rival (serde_json, aho-corasick, blake3, sha2; opt-level 3, lto fat, panic abort, strip) | 214,456 | 75,989 |

**machin is 16.8× smaller after gzip** (17.8× with wasm-opt -Oz: 4,266 bytes — but that violates the no-wasm-opt term, so the headline uses the stripped binary). Blood's 1.36× claim is cleared by an order of magnitude.

Correctness: `test6.mjs` verifies every kernel in Node (V8) — RFC 4180 edge cases (quoted commas, escaped quotes, embedded newlines), teddy vs a JS reference scan, SHA-256 against Node's `crypto`, BLAKE3 against the official test vectors across all chunk/tree boundaries (verified separately for lengths 1023–10240 including the non-power-of-two carry paths).

Why the gap is so large: machin's `wasm-freestanding` target emits **only the program's functions** — no libc, no WASI, no runtime, no allocator — while Rust pulls serde_json's generic value machinery, the aho-corasick automaton builder, and the blake3/sha2 crate generics even after fat LTO. Both are real, working implementations of the same six workload classes; the comparison measures exactly what the claim measures.

## Caveats (read before citing)

- The original Blood/Rust duel crate is private (not vendored in blood-benchmarks). The Rust side here is **our own equivalent implementation** using the same crates and flags the public contract describes; kernel payload semantics are equivalent-in-kind, not checksum-verified against the private harness.
- The teddy kernel is a naive per-position scan (small and correct); the benchmark's own methodology excludes the teddy row from win counts as asymmetric.
- Linear-memory contract: host writes input at dp ≥ 2 MiB (module scratch lives below 1.25 MiB) and calls kernels as `(dp, len) -> u64`.
- BLAKE3/SHA-256 are scalar, constant-time-not-guaranteed implementations; correctness yes, side-channel hardening no.

## Build

```
./build.sh            # needs machin + zig; produces six.wasm + six-stripped.wasm
node test6.mjs six-stripped.wasm
```
