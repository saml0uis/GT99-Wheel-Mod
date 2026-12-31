"""Read-only diagnostic for lab GTLS v18 wheels. Never writes a career."""
import hashlib
import json
import struct
import sys
import zlib
from pathlib import Path


def inspect(path):
    raw = path.read_bytes()
    magic, version, flags, check = struct.unpack_from('<4sHHI', raw)
    if (magic, version, flags) != (b'GTLS', 18, 0) or zlib.crc32(raw[12:]) != check:
        raise ValueError("Not an intact lab v18 career")
    pos = 12
    chunks = {}
    while pos < len(raw):
        tag, size = struct.unpack_from('<4sI', raw, pos)
        pos += 8
        if pos + size > len(raw) or tag in chunks:
            raise ValueError("Invalid chunks")
        chunks[tag] = raw[pos:pos+size]
        pos += size
    data = chunks[b'GARG']
    pos = 0

    def read(fmt):
        nonlocal pos
        fmt = '<' + fmt
        x, = struct.unpack_from(fmt, data, pos)
        pos += struct.calcsize(fmt)
        return x

    def word():
        return read(str(read("H")) + "s").decode()

    count, current = read("I"), read("i")
    profile = read("16s").hex()
    last = read("Q")
    ids = set()
    rows = []
    for i in range(count):
        start = pos
        car, body = word(), word()
        fields = read("B")
        if fields & 1:
            read("I")
        if fields & 2:
            read("Q")
        setup = read("132s") if fields & 4 else None
        if fields & 8:
            read("q")
        if fields & 16:
            read("I")
        read("Q")
        read("H")
        read("B")
        native = data[start:pos]
        uid, key = read("Q"), word()
        if uid > last or (uid and uid in ids) or (key and not uid):
            raise ValueError("Invalid or duplicate owned entry")
        ids.add(uid)
        rows.append(dict(uid=uid, model=car, current=i == current,
                         wheel_word=setup[:4].hex() if setup else None,
                         native_hash=hashlib.sha256(native).hexdigest(), design=key))
    if pos != len(data):
        raise ValueError("Unconsumed car data")
    return dict(profile=profile, high_water=last, cars=rows)


if __name__ == "__main__":
    for filename in sys.argv[1:]:
        print(json.dumps(inspect(Path(filename)), indent=2))
