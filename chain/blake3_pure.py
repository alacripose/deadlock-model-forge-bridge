"""BLAKE3, pure Python, carried with the family.

The family computes BLAKE3 on every register, block, receipt and ledger row. This module
is the family's own copy: no package install, no wheel, no network, no hosted runner
package. The algorithm is the public BLAKE3 specification; the known test vectors and the
gate's own digests hold it to the same bytes as the `blake3` package.
"""
from __future__ import annotations

import struct

IV = [0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
      0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19]
MSG_PERMUTATION = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8]
CHUNK_START = 1
CHUNK_END = 2
PARENT = 4
ROOT = 8
MASK = 0xFFFFFFFF


def _rotr(x, n):
    return ((x >> n) | (x << (32 - n))) & MASK


def _g(s, a, b, c, d, mx, my):
    s[a] = (s[a] + s[b] + mx) & MASK
    s[d] = _rotr(s[d] ^ s[a], 16)
    s[c] = (s[c] + s[d]) & MASK
    s[b] = _rotr(s[b] ^ s[c], 12)
    s[a] = (s[a] + s[b] + my) & MASK
    s[d] = _rotr(s[d] ^ s[a], 8)
    s[c] = (s[c] + s[d]) & MASK
    s[b] = _rotr(s[b] ^ s[c], 7)


def _round(s, m):
    _g(s, 0, 4, 8, 12, m[0], m[1])
    _g(s, 1, 5, 9, 13, m[2], m[3])
    _g(s, 2, 6, 10, 14, m[4], m[5])
    _g(s, 3, 7, 11, 15, m[6], m[7])
    _g(s, 0, 5, 10, 15, m[8], m[9])
    _g(s, 1, 6, 11, 12, m[10], m[11])
    _g(s, 2, 7, 8, 13, m[12], m[13])
    _g(s, 3, 4, 9, 14, m[14], m[15])


def _words(block):
    return list(struct.unpack("<16I", block.ljust(64, b"\0")))


def _compress(cv, block, counter, block_len, flags):
    s = list(cv) + IV[:4] + [counter & MASK, (counter >> 32) & MASK, block_len, flags]
    m = block
    for _ in range(7):
        _round(s, m)
        m = [m[MSG_PERMUTATION[i]] for i in range(16)]
    for i in range(8):
        s[i] ^= s[i + 8]
        s[i + 8] ^= cv[i]
    return s


def _chunk_cv(data, counter):
    cv = list(IV)
    blocks = [data[i:i + 64] for i in range(0, len(data), 64)] or [b""]
    for i, block in enumerate(blocks):
        flags = (CHUNK_START if i == 0 else 0) | (CHUNK_END if i == len(blocks) - 1 else 0)
        s = _compress(cv, _words(block), counter, len(block), flags)
        cv = s[:8]
    return cv


def _chunk_root(data):
    cv = list(IV)
    blocks = [data[i:i + 64] for i in range(0, len(data), 64)] or [b""]
    last = len(blocks) - 1
    for i, block in enumerate(blocks):
        flags = ((CHUNK_START if i == 0 else 0) | (CHUNK_END if i == last else 0)
                 | (ROOT if i == last else 0))
        s = _compress(cv, _words(block), 0, len(block), flags)
        cv = s[:8]
    return s[:8]


def _parent_cv(left, right, root=False):
    s = _compress(IV, left + right, 0, 64, PARENT | (ROOT if root else 0))
    return s[:8]


def _pack(words):
    return struct.pack("<8I", *words)


class Digest(bytes):
    """The value the `blake3` package returns: bytes that also answer hexdigest()."""

    def hexdigest(self):
        return self.hex()

    def digest(self):
        return bytes(self)


class Hasher:
    """The streaming half of the `blake3` package API: `hasher.update(...)` then `hexdigest()`."""

    def __init__(self):
        self._buffer = bytearray()

    def update(self, data):
        if isinstance(data, str):
            data = data.encode("utf-8")
        self._buffer.extend(data)
        return self

    def hexdigest(self):
        return Digest(_hash(bytes(self._buffer))).hexdigest()

    def digest(self):
        return Digest(_hash(bytes(self._buffer)))


def blake3(data=None):
    """Return the 32-byte BLAKE3 digest of bytes or text, or a streaming Hasher when called bare."""
    if data is None:
        return Hasher()
    return Digest(_hash(data))


def _hash(data):
    if isinstance(data, str):
        data = data.encode("utf-8")
    if len(data) <= 1024:
        return _pack(_chunk_root(data))
    cvs = [_chunk_cv(data[i:i + 1024], index)
           for index, i in enumerate(range(0, len(data), 1024))]
    # BLAKE3's tree is left-full: merge adjacent pairs from the left and carry
    # an odd last chunk up unchanged. A right-aligned merge gives wrong bytes.
    while len(cvs) > 2:
        merged = [_parent_cv(cvs[i], cvs[i + 1])
                  for i in range(0, len(cvs) - 1, 2)]
        if len(cvs) % 2:
            merged.append(cvs[-1])
        cvs = merged
    return _pack(_parent_cv(cvs[0], cvs[1], root=True))


if __name__ == "__main__":
    import sys
    for path in sys.argv[1:]:
        with open(path, "rb") as handle:
            print(f"blake3:{blake3(handle.read()).hex()}  {path}")
