# strip custom sections from a wasm module (they are debug metadata, not
# executed bytes)
import sys
d = open(sys.argv[1], 'rb').read()
out = bytearray(d[:8])
pos = 8
while pos < len(d):
    start = pos
    sid = d[pos]; pos += 1
    size = 0; shift = 0
    while True:
        b = d[pos]; pos += 1
        size |= (b & 0x7f) << shift
        if not (b & 0x80): break
        shift += 7
    end = pos + size
    if sid != 0:
        out += d[start:end]
    pos = end
open(sys.argv[2], 'wb').write(bytes(out))
print(f"{sys.argv[2]}: {len(out)} bytes")
