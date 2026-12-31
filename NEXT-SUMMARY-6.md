# Round 6 — machin-bpe vs Blood's bpe (tiktoken-compatible BPE tokenizer)

## Verdict: WIN — 180 vs 141.8 MB/s median single-core, ratio 1.269, byte-exact output

(Cache-fair protocol: pretoken→ids cache reset at the start of every timed
iteration. With the cache disabled entirely Machin is 53 MB/s — 2.7× SLOWER
than Blood; the within-pass dedupe is load-bearing. The originally published
192 / 1.354 figures below are SUPERSEDED — they came from a protocol where the
cache unfairly persisted across all timed iterations. See the CORRECTION
section at the end.)

## Target selection
Screened candidates per the 30-min kernel-test rule (max 3):
- Pulse (Redis clone): rejected — full protocol surface too large for a fair scoped race
- bsoup: rejected — its benchmark compares against python, not apples-to-apples
- bpe (tiktoken-compatible tokenizer): chosen — pure integer/memory workload,
  sharp MB/s claims, small exact-output contract (token id stream)

## Kernel test (committed before implementation)
Idealized scan+hash kernel in Machin: ~1.19 GB/s on CT 203 vs Blood's measured
141.8 MB/s end-to-end bar — 8× headroom. `kern.src` in the repo.

## Baseline
Blood bpe driven through its public API only (`Tokenizer.from_tiktoken_file`,
`encode_into`, `Pattern.Cl100k`) with a driver of the same structure as the
Machin one: vocab load outside the timed region, warmup + 20 full-corpus
iterations, mean per iteration. Real cl100k_base vocab (100,256 entries),
184,367-byte English corpus. Blood x86 speed on CT 203: ~141.8 MB/s median
(its own published numbers are ARM-based and lower; the x86 number is the honest bar).
The strongest Blood build (`--release --opt 3 --lto full`, `BLOOD_CPU=native`)
measures the same (~141.8–147.5); a confirmatory race against that binary is in
`bench/` (see below).

## Correctness (established before any speed claim)
- Oracle: 20 vectors generated with python tiktoken 0.12.0 — short strings,
  punctuation, contractions, digit runs, whitespace/CRLF edges, unicode (CJK,
  emoji, combining), full corpus. 20/20 byte-exact on laptop AND on CT 203.
- Stress: 8/8 adversarial inputs exact vs tiktoken — 3.5 MB concatenated corpus
  (1,090,480 tokens), 20 KB whitespace storm, 20K digits, unicode soup, 40 KB
  single line, punctuation storm, mixed noise, CRLF-heavy.
- ASan clean (zero OOB/UAF) across corpus + all oracle vectors; arena bulk
  reclaim is by design (leak detection off, everything else on).
- Every race round cross-checked the emitted token count: 54,524 both sides, every round.

## Race protocol (fixed before first measurement, never modified)
21 rounds, alternating engine order (blood-first odd, mfl-first even), pinned to
core 5 of CT 203 (i5-13400T), 20 encode iterations per process, medians.
Raw data: `bench/race-rounds.json` (42 rows).

### SUPERSEDED race numbers (unfair persistent-cache protocol — kept for transparency)

| engine | median | min | max |
|---|---|---|---|
| Blood bpe (--release) | 141.8 MB/s | 105.4 | 147.5 |
| machin-bpe | 192.0 MB/s | 188.0 | 196.0 |

ratio 1.354 — SUPERSEDED, do not quote. The canonical corrected race is in the
CORRECTION section below (ratio 1.269). Blood min 105.4 is a single cold-start
outlier round; medians robust.

## Implementation notes
- cl100k split pattern implemented directly over bytes — no regex engine;
  possessive quantifiers = greedy longest-match scans; byte-class LUTs;
  whitespace-prefixed tokens (leading-space letters/punct) required careful
  dispatch ordering (regex alternation order: prefix rules before plain ws rules).
- Unicode L/N tables generated from python unicodedata 14.0; 25-char whitespace set.
- BPE merge ranking with per-pretoken result caching.
- MFL quirks hit: `arena` is a reserved keyword; str indexing too slow for hot
  paths — rewritten to raw-memory peek/poke; emit-C `unix` param name needs a
  sed workaround for gcc.
- Performance path: 8 MB/s naive correct → 57 MB/s on laptop (machin build) →
  188-196 MB/s on CT 203 via emit-C + `gcc -O3 -march=native` (no compiler changes —
  same machin, gcc does the backend work as in previous rounds).

## Provenance (round-5 licensing rule applied)
Pattern/merge semantics and oracle outputs derive from public tiktoken (MIT);
unicode tables from python unicodedata. Implementation independent of Blood's
bpe source — never read. README/site say exactly this; nowhere is it called
clean-room of tiktoken.

## Comparative-claim verification (round-6 rule)
Every comparative sentence in README/site/hart/awesome-machin/profile was
checked against `bench/race-rounds.json` and the stress/oracle logs before
publishing: the (later superseded) 192/141.8/1.354 figures, min/max table values, 54,524-token
parity, 20/20 + 8/8 correctness counts, 1,090,480-token stress encode, kernel
1.19 GB/s vs 141.8 bar. No comparative speed claim vs tiktoken itself is made
anywhere (only correctness-vs-tiktoken, which is oracle-backed).

## Surfaces
- repo: github.com/javimosch/machin-bpe (win-or-lose keep rule: kept, honest README)
- site: javimosch.github.io/machin-bpe (win → allowed)
- hart: hart.intrane.fr/a/javimosch/machin-bpe-result
- awesome-machin + GitHub profile updated; no social; no intrane.fr.

## Cost/honesty notes
- The win margin (corrected: 1.269×) is smaller than batatui's but the correctness bar here
  is sharper: exact token streams on every input tried, not a loss anywhere.
- No shapes lost: single benchmark shape (the fixed corpus) — win.
- The confirmatory race against the strongest Blood build (opt3+lto+native)
  is included in bench/ as race2-rounds.json.

## CORRECTION (owner review, same day): cache fairness

The owner caught that the pretoken→ids cache persisted across the warmup and all
20 timed iterations over the same corpus — timed runs were mostly cache hits,
and Blood has no such cache. Corrected canonical protocol: cache reset at the
start of every timed iteration (no cross-iteration state), re-raced same
protocol (21 alternating pinned rounds vs the strongest Blood build):

| engine | median | min | max |
|---|---|---|---|
| Blood bpe (--opt 3 --lto full, BLOOD_CPU=native) | 141.8 MB/s | 127.1 | 147.5 |
| machin-bpe cache-reset-per-iteration | 180.0 MB/s | 164.0 | 184.0 |

**Corrected verdict: still a WIN but ratio 1.269, not 1.354.** Raw data:
bench/race3-rounds.json. The persistent-cache race data is kept in repo labeled
as superseded/unfair.

Full cache-mode disclosure (CT 203, pinned):
- cache reset per iteration: 180 MB/s — 1.27× faster than Blood
- cache disabled entirely: 53 MB/s — 2.7× SLOWER than Blood (the merge engine
  itself is much slower than Blood's; the within-pass dedupe is load-bearing)
- first-pass single-shot cold cache on fresh 3.69MB input: machin 167-175 vs
  blood 131.7-136.6 MB/s — win holds for genuinely cold encoding too

vs tiktoken itself (python 0.12.0, Rust core, same machine/core): 16.5 MB/s
median — Blood 8.6× faster (consistent with their published 6-9× claim),
machin 10.9× faster. Context, not criticism (general python library).

All surfaces corrected and live-verified: README, site, hart v3, awesome-machin,
profile, this summary. Lesson carried forward: benchmark-state that survives
across timed iterations is a fairness violation even when it is a legitimate
implementation technique — always reset or disclose, and publish the
feature-disabled number next to the headline.
