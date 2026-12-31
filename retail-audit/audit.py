"""Gate 3 read-only evidence. Never starts a game, opens saves or writes files.

Use only on local, trusted developer folders. This is not an installer or a
preflight for writes. Python 3.10+ standard library, no project dependencies.
"""
import argparse
import hashlib
import json
import struct
import zipfile
from pathlib import Path

# GT99-Mod-Manager tools/gt99-compat/src/{main,compatibility}.rs, rc.2
BASE = "21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599"
LEGACY = "da07fb1e3885b6ce2d7cc4673a23c5380858280d7e209c559dcbc5108aa35d73"
FIRST = "bbe85e6d3f8ad5c840e618f5d1a484aea6bbfde85f355711d810f02091f1741c"
CURRENT = "c5809cd67deecc6734ea6511f76edf4ebd9979dadaba75f7b636dd8ade9c36d7"
ARCHIVE = "680752bb3c73b155f2f4830a51ee1c15388f9314b921c2e6dedb015464b6c721"
READERS = {
    LEGACY: ("GT99LAB RC8/9", "ea2a6445efccc196528dc7146465ccc8c8f9fcf6b71e0171b35820b425405732", "RC8"),
    FIRST: ("Events 1.0", "27b8a9d87451a618e43850b550cd73b1d54659f30132cb07222903e802df8d6d",
            "edfbee16a846f0eb68096bed5012db68bfebc7844f198286f5baa5c3025a981f"),
    CURRENT: ("Events 1.1", "f21c6025419517994bfe1bd6a0853f0c7e45e4ec2973c21c4c3e3590a7f58d8c", ARCHIVE)
}
CORE = {
    "game.ovf": "09912d22264c949dd9801c25cc0bfc4dd7844f618febcae572aea674bd5cea55",
    "index.ovi": "7220a4f50d1b3b964e5f4ca136caf1e86f6274c15afcbbcbd6c2c2e9a08df1fd"
}
MARKERS = (b"gtauto/wheels.rs", b"garage/wheels.rs", b"game/src/garage/file.rs",
           b"race_draw.rs", b"draw/src/wheels.rs", b"modfile/src/manifest.rs",
           b"No wheels are sold for this car.", b"Original wheels", b"GTLS")


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read(path, limit=70_000_000):
    with path.open("rb") as stream:
        data = stream.read(limit + 1)
    require(len(data) <= limit, f"{path.name} too large")
    return data


def summary(b):
    pe = struct.unpack_from("<I", b, 60)[0]
    require(b[:2] == b"MZ" and b[pe:pe+4] == b"PE\0\0", "Not a PE image")
    machine, count = struct.unpack_from("<HH", b, pe + 4)
    opt = pe + 24
    require(machine == 0x8664 and struct.unpack_from("<H", b, opt)[0] == 0x20B, "Expected AMD64 PE32+")
    first = opt + struct.unpack_from("<H", b, pe + 20)[0]
    names = [b[i:i+8].rstrip(b"\0").decode("ascii") for i in range(first, first+40*count, 40)]
    def directory(n):
        return any(struct.unpack_from("<II", b, opt + 112 + n*8))
    plain = b.replace(b"\\", b"/")
    found = [x.decode() for x in MARKERS if x in plain]
    return dict(bytes=len(b), sections=names, export_table=directory(0), debug_directory=directory(6),
                header_room_in_section_records=(struct.unpack_from("<I", b, opt + 60)[0] - first - count*40)//40,
                markers=found)


def inspect(root):
    b = read(root / "game.exe")
    fingerprint = digest(b)
    print("game.exe", fingerprint)
    if fingerprint == BASE:
        state = "stock"
    else:
        require(fingerprint in READERS, "unknown executable, stop")
        state, reader, token = READERS[fingerprint]
        home = root / "EVENTS/GT99LAB"
        require(digest(read(home / "game.093.original")) == BASE, "backup mismatch")
        require(digest(read(home / "Reader.exe", 1 << 20)) == reader, "reader mismatch")
        require(not (home / "Reader.exe.config").exists(), "unexpected reader config")
        header = "GT99LAB" if fingerprint == LEGACY else "GT99MANAGER"
        receipt = f"{header}/1 {fingerprint}\n{token}\n".encode()
        require(read(home / (fingerprint + ".installed"), 512) == receipt, "receipt mismatch")
    for name, expected in CORE.items():
        require(digest(read(root / "content/game" / name, 256 << 20)) == expected, f"{name} mismatch")
    print(state, "core OK", json.dumps(summary(b)))


def check_events(stock, package):
    # Hash the known maintainer recipe as a stream. No executable is generated.
    import io
    original = read(stock)
    require(digest(original) == BASE, "Events audit needs a verified stock reference")
    raw = read(package, 256 << 10)
    require(digest(raw) == ARCHIVE, "unrecognised Events archive")
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        manifest = json.loads(archive.read("manifest.json"))
        extension = archive.read("hooks.bin")
    require((manifest["original"], manifest["result"], manifest["reader"]) ==
            (BASE, CURRENT, READERS[CURRENT][1]), "unexpected manifest")
    result = hashlib.sha256()
    cursor = 0
    size = 0
    for start, encoded in sorted(manifest["writes"]):
        data = bytes.fromhex(encoded)
        require(cursor <= start and start + len(data) <= len(original), "invalid write range")
        result.update(memoryview(original)[cursor:start])
        result.update(data)
        size += len(data)
        cursor = start + len(data)
    result.update(memoryview(original)[cursor:])
    result.update(extension)
    require(result.hexdigest() == CURRENT, "event digest mismatch")
    print("Events 1.1 digest only", result.hexdigest(), dict(archive=len(raw),
          ranges=len(manifest["writes"]), covered=size, appended=len(extension),
          expected_size=len(original) + len(extension)))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("roots", type=Path, nargs="*")
    parser.add_argument("--events", type=Path, nargs=2, metavar=("STOCK_EXE", "EVENTS_ARCHIVE"))
    parser.add_argument("--lab", type=Path, help="report PE metadata of the separate developer build")
    args = parser.parse_args()
    if not (args.roots or args.events or args.lab):
        parser.error("provide a local game folder or a comparison input")
    try:
        for i, root in enumerate(args.roots, 1):
            print("Sample", i)
            inspect(root)
        if args.events:
            check_events(*args.events)
        if args.lab:
            print("lab only", json.dumps(summary(read(args.lab, 150 << 20))))
    except (ValueError, OSError, struct.error, zipfile.BadZipFile, KeyError) as error:
        raise SystemExit(f"Stopped: {error}")
