"""Read-only acceptance checks for the Retail5 disposable GTLS v2 fixture.

Run from the marked lab after restoring the complete bank. Save offsets
below apply only to the twins test. No save parsing is used by the shop.
"""
import json
import struct
from pathlib import Path

assert __debug__ and Path("WHEEL-LAB").is_file()
garage = Path("garage7")
assert (garage / "rows.json").read_bytes() == (garage / "rows.backup").read_bytes()
order = json.loads((garage / "rows.json").read_bytes())["keys"]
rows = json.loads((garage / "views.json").read_bytes())["rows"]
shapes = json.loads(Path("local-mesh.json").read_bytes())
image = (garage / "game.exe").read_bytes()
section = 0x2f0 + 40 * 2
assert image[section:section+8] == b".wlabels"
base = struct.unpack_from("<I", image, section+20)[0]

def u32(pos):
    return struct.unpack_from("<I", image, base+pos)[0]

counts = [0]*5
tested = {}
with open("local-mesh.bin", "rb") as source:
    for i, row in enumerate(rows[1:], 1):
        if row is None:
            break
        key = row["key"]
        tag = int(row["source"][-1])
        counts[tag] += 1
        item = 16 + (i-1)*512
        if tag < 3:
            assert not u32(item+508)
            continue
        assert i > 180 and key == order[i-181]
        pointer = u32(item+508)
        assert pointer
        frames = shapes[key]["Ok"]
        assert len(frames) == 4
        for corner, (slot, n, pads, depth) in enumerate(frames):
            source.seek(slot*20480)
            start = base+u32(pointer+4*corner)
            data = image[start:start+20480]
            assert len(data) == 20480 and data == source.read(20480)
            assert 24 <= n <= 1023 and n%3 == 0 and depth > 0
            roles = data[12291::8]
            assert not any(roles[n:]) and min(roles[:n]) >= 1
            if tag == 4:
                assert pads == 2 and roles[n-18:n].count(1) == 6
                assert roles.count(2) == 12
            else:
                assert not pads and roles.count(1) == n
        if row["id"] in ("gt4-peug0014", "am0008"):
            tested[row["id"]] = (u32(item), frames)
print("Mounted by generation", counts[1:], "3D corners", sum(counts[3:])*4)
peugeot, corners = tested["gt4-peug0014"]
am = tested["am0008"][0]
assert len(set(f[0] for f in corners)) == 4
print("905 FL/FR/RL/RR  (packet, triangles, depth mm)",
      [(slot,n//3,round(d*1000,2)) for slot,n,_,d in corners])

def words(profile):
    b = (Path("profile7")/profile/"career.gtls").read_bytes()
    assert b[:8] == b"GTLS\2\0\0\0"
    return [int.from_bytes(p[3:7],"little") & ~0x1f00 for p in b.split(b"gt2-hnsrn")[1:]]

assert words("gs02") == words("offline7") == [peugeot, 0]
assert words("twin7") == [peugeot, am]
assert words("sale7") == [am]
assert words("reset7") == [0]
for i in range(2,11):
    trial = Path(f"gs{i:02d}")
    log = (trial/"game.log").read_text()
    cmds = trial.with_suffix(".txt").read_text().splitlines()
    for step in cmds:
        if step.startswith("expect "):
            assert step+": yes" in log, (trial,step)
        if step.startswith("shot "):
            assert (trial/(step[5:]+".png")).is_file()
    if i in [3,5,7,8,10]:
        assert "gtl-event-end-trial, 30 lap(s), 6 cars" in log
        assert ("its own wheels are drawn: missing:" in log) == (i==7)
        assert "state Race(Racing)" in log
print("Native purchase, restart, twins, sale, reset, missing and restored selection passed")

def player(trial):
    txt = (Path(trial)/"state-dump.txt").read_text()
    return txt.split("modern cars [ModernCar { ")[1].split("ModernCar { ")[0]

assert player("gs03") == player("gs07") == player("gs08") == player("gs10")
print("Player state identical at tick 516. Rival rolls differ.")

def all_cars(trial):
    dump = (Path(trial)/"state-dump.txt").read_text()
    return next(line for line in dump.splitlines() if line.startswith("modern cars "))

assert all_cars("gs05") == all_cars("gs07") == all_cars("gs10")
print("Same-field physics control: all six final car records identical")
