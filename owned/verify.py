"""Read the disposable GT Auto evidence folder. No game or save writes."""
import re
import sys
from pathlib import Path
from read_career import inspect

root = Path(sys.argv[1])


def log(name):
    text = (root / (name + ".log")).read_text(encoding="utf-8-sig")
    assert "game: game ended" in text and ": no\n" not in text, name
    return text


def saved(case, suffix=""):
    return inspect(root / "cases" / case / "saves" / ("career.gtls" + suffix))


def ticks(name):
    return [s for s in (root / name / "state-dump.txt").read_text(
        encoding="utf8").splitlines() if re.match(r"tick \d+ ", s)]


paid = inspect(root / "paid.gtls")
a, b = paid["cars"]
assert a["native_hash"] == b["native_hash"] and a["uid"] != b["uid"]
assert not a["design"] and b["design"].endswith("/gt4-hond0001") and b["current"]
assert "expect credits 10000: yes" in log("purchase")
assert log("purchase").count("ORDER paid=2000 balance=8000") == 1
assert "expect credits 8000: yes" in log("reopen")
assert f'current=true uid={a["uid"]} ' in log("stock-drive")
assert "MOUNT player" not in log("stock-drive")
assert "sort power " in (root / "sold" / "state-dump.txt").read_text(encoding="utf8")
before, after = saved("twins", ".bak"), saved("twins")
assert paid["profile"] == before["profile"] == after["profile"]
assert before["cars"] == [b] and after["cars"] == [dict(b, design="")]
assert "ORDER paid=0 balance=24700" in log("reset")
assert "ORDER refused Save failed. Nothing charged." in log("read-only")
assert "expect credits 10000: yes" in log("read-only")
assert not (root / "cases/nowrite/saves/career.gtls").exists()
print("OK: independent twins, purchase, switch, sort, sale, restore and refused save")

assert paid == saved("missing")
assert "MOUNT player" not in log("missing-drive")
assert "PREVIEW gt2-hnsrn GT4 gt4-hond0001 None" in log("restore-source")
motion = ticks("fitted-drive")
assert len(motion) == 233 and motion == ticks("missing-drive")
assert "layers=16" in log("fitted-drive")
assert "fixed=true spin=0 steer=0.260" in log("fitted-drive")
assert "mixed field: " + ",".join([a["model"]] * 5) in log("duel")
assert "MOUNT player" in log("duel") and "FIELD gt2-hnsrn" in log("duel")
assert all("custom=false" in s for s in log("duel").splitlines() if s.startswith("FIELD "))
print("OK: missing source, restored fit, 233 equal ticks, static caliper spin, five stock AI")

native = saved("native")
assert native["profile"] != paid["profile"]
car, = native["cars"]
word = int.from_bytes(bytes.fromhex(car["wheel_word"]), "little")
assert not car["design"] and word & ~(31 << 8) == 65651
assert "native=Some(65651)" in log("native-reopen")
assert "MOUNT player gt3-am0006" in log("vantage-drive")
assert "MOUNT player gt4-hond0001" in log("prelude-drive")
assert "PREVIEW gt4-hond0001 GT2 bb001--s None" in log("picture4")
assert "GT Auto" in log("check") and "expect cars 4: yes" in log("check")
print("OK: native GT2 setup, GT3 and GT4 mounts, cross-title picture, launcher")

assert "ORDER paid=2000 balance=8000" in log("final")
assert "PREVIEW gt2-hnsrn GT4 gt4-hond0001 None" in log("final-reopen")
assert "PREVIEW gt4-hond0001 GT3 bbw001_s None" in log("final-gt3")
assert "PREVIEW gt3-am0006 GT2 bb001--s None" in log("final-picture")
assert "PREVIEW gt3-am0006 GT4 bbs_001w None" in log("paired")
assert "ORDER paid=2000 balance=8000" in log("paired")
print("OK: final source checks, repeat purchase and restart, paired GT4 set")
