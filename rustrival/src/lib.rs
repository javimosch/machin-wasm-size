// rustrival — the Rust side of the six-workload wasm size duel. Implements the
// same kernel classes described in the public benchmark contract (the original
// crate is private): hand-written RFC 4180 CSV walk/fold, aho-corasick
// multi-needle scan, serde_json NDJSON record decoding, blake3 and sha2 over
// 4 MiB. Extern surface mirrors the machin module: (ptr, len) -> u64 payload.
use std::slice;

unsafe fn input<'a>(ptr: u32, len: u32) -> &'a [u8] {
    slice::from_raw_parts(ptr as *const u8, len as usize)
}

#[no_mangle]
pub extern "C" fn csv_count(ptr: u32, len: u32) -> u64 {
    let d = unsafe { input(ptr, len) };
    let mut rows = 0u64;
    let mut inq = false;
    let mut hasdata = false;
    let mut i = 0usize;
    while i < d.len() {
        let c = d[i];
        if inq {
            if c == b'"' {
                if i + 1 < d.len() && d[i + 1] == b'"' {
                    i += 1;
                } else {
                    inq = false;
                }
            }
        } else {
            if c == b'"' {
                inq = true;
            }
            if c == b'\n' {
                rows += 1;
                hasdata = false;
            } else if c != b'\r' {
                hasdata = true;
            }
        }
        i += 1;
    }
    if hasdata {
        rows += 1;
    }
    rows
}

#[no_mangle]
pub extern "C" fn csv_parse(ptr: u32, len: u32) -> u64 {
    let d = unsafe { input(ptr, len) };
    let mut h: u64 = 0xcbf29ce484222325;
    let mut inq = false;
    let mut i = 0usize;
    while i < d.len() {
        let mut c = d[i];
        let mut emit = true;
        if inq {
            if c == b'"' {
                if i + 1 < d.len() && d[i + 1] == b'"' {
                    i += 1;
                    c = b'"';
                } else {
                    inq = false;
                    emit = false;
                }
            }
        } else if c == b'"' {
            inq = true;
            emit = false;
        }
        if emit {
            h = (h ^ c as u64).wrapping_mul(1099511628211);
        }
        i += 1;
    }
    h
}

#[no_mangle]
pub extern "C" fn teddy(ptr: u32, len: u32) -> u64 {
    let d = unsafe { input(ptr, len) };
    let needles = [
        "the", "and", "ing", "his", "her", "was", "not", "for", "that", "with", "have", "from",
        "this", "they", "were", "one",
    ];
    let ac = aho_corasick::AhoCorasick::builder()
        .match_kind(aho_corasick::MatchKind::LeftmostLongest)
        .build(needles)
        .unwrap();
    ac.find_iter(d).count() as u64
}

#[no_mangle]
pub extern "C" fn json_ndjson(ptr: u32, len: u32) -> u64 {
    let d = unsafe { input(ptr, len) };
    let mut h: u64 = 0xcbf29ce484222325;
    let mut n = 0u64;
    for line in d.split(|&b| b == b'\n') {
        if line.is_empty() {
            continue;
        }
        // parse each line as a JSON value and fold any top-level numbers
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(line) {
            if let Some(obj) = v.as_object() {
                for (k, val) in obj {
                    for &b in k.as_bytes() {
                        h = (h ^ b as u64).wrapping_mul(1099511628211);
                    }
                    if let Some(x) = val.as_f64() {
                        h = (h ^ x.to_bits()).wrapping_mul(1099511628211);
                        n += 1;
                    }
                }
            }
        }
    }
    (h ^ n).wrapping_mul(1099511628211)
}

#[no_mangle]
pub extern "C" fn blake3_4mb(ptr: u32, len: u32) -> u64 {
    let d = unsafe { input(ptr, len) };
    let h = blake3::hash(d);
    u64::from_le_bytes(h.as_bytes()[..8].try_into().unwrap())
}

#[no_mangle]
pub extern "C" fn sha256_4mb(ptr: u32, len: u32) -> u64 {
    use sha2::Digest;
    let d = unsafe { input(ptr, len) };
    let h = sha2::Sha256::digest(d);
    u64::from_le_bytes(h[..8].try_into().unwrap())
}
