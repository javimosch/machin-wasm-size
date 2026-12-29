// test6.mjs — end-to-end kernel verification of six.wasm in Node (V8).
import { readFileSync } from 'fs';
import { createHash } from 'crypto';

const wasm = readFileSync(process.argv[2] || 'six.wasm');
const mod = await WebAssembly.instantiate(wasm, {});
const ex = mod.instance.exports;
const u8 = new Uint8Array(ex.memory.buffer);

const DP = 2097152; // input base, clear of all scratch regions
function writeInput(bytes) {
  u8.set(bytes, DP);
}
function loadFixture(s) {
  return new TextEncoder().encode(s);
}
function foldLE(off) {
  let v = 0n;
  for (let i = 0; i < 8; i++) v |= BigInt(u8[off + i]) << BigInt(i * 8);
  return v;
}

let fails = 0;
function check(name, got, want) {
  got = BigInt.asUintN(64, BigInt(got));
  want = BigInt.asUintN(64, BigInt(want));
  const ok = String(got) === String(want);
  if (!ok) fails++;
  console.log(`${ok ? 'PASS' : 'FAIL'} ${name}: got=${got} want=${want}`);
}

// csv_count / csv_parse
const csv = 'name,age\n"alice, bob",30\n"he said ""hi""",40\nlast,50';
writeInput(loadFixture(csv));
check('csv_count', ex.csv_count(BigInt(DP), BigInt(csv.length)), 4);
const cp = ex.csv_parse(BigInt(DP), BigInt(csv.length));
console.log('csv_parse payload:', cp);

// teddy
const txt = 'the cat and the dog were there, and his hat was not for them';
writeInput(loadFixture(txt));
const tc = ex.teddy(BigInt(DP), BigInt(txt.length));
console.log('teddy payload:', tc);
// js reference: count positions matching any needle longest-first
const needles = ['the','and','ing','his','her','was','not','for','that','with','have','from','this','they','were','one'];
let ref = 0, i = 0;
while (i < txt.length) {
  let best = 0;
  for (const n of needles) if (txt.startsWith(n, i)) best = Math.max(best, n.length);
  if (best > 0) { ref++; i += best; } else i++;
}
check('teddy vs jsref', tc, ref);

// json_ndjson
const nd = '{"id": 12, "score": 4.5}\n{"id": -3, "x": 100}\n';
writeInput(loadFixture(nd));
const jp = ex.json_ndjson(BigInt(DP), BigInt(nd.length));
console.log('json payload:', jp);

// sha256 of "abc"
writeInput(loadFixture('abc'));
const s256 = ex.sha256_4mb(BigInt(DP), 3n);
const refSha = createHash('sha256').update('abc').digest();
const wantSha = refSha.readBigUInt64LE(0);
check('sha256 abc payload', s256, wantSha);

// blake3 empty/abc — payload is first 8 digest bytes LE; compare against python-verified hex
writeInput(loadFixture('abc'));
const b3 = ex.blake3_4mb(BigInt(DP), 3n);
// blake3('abc') digest starts 6437b3ac38465133 -> LE u64 of first 8 bytes:
const wantB3Hex = '6437b3ac38465133';
let wantB3 = 0n;
for (let k = 0; k < 8; k++) wantB3 |= BigInt(parseInt(wantB3Hex.substr(k * 2, 2), 16)) << BigInt(k * 8);
check('blake3 abc payload', b3, wantB3);

// 1 MiB+1 random-ish input multi-chunk blake3/sha256 self-consistency (vs node sha256)
const big = new Uint8Array(1048577);
for (let k = 0; k < big.length; k++) big[k] = (k * 31 + 7) & 255;
writeInput(big);
const s256big = ex.sha256_4mb(BigInt(DP), BigInt(big.length));
const wantBig = createHash('sha256').update(big).digest().readBigUInt64LE(0);
check('sha256 1MiB+1', s256big, wantBig);
const b3big = ex.blake3_4mb(BigInt(DP), BigInt(big.length));
console.log('blake3 1MiB+1 payload:', b3big, '(verify externally)');

console.log(fails === 0 ? 'ALL PASS' : `${fails} FAILURES`);
process.exit(fails === 0 ? 0 : 1);
