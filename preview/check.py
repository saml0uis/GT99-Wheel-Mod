"""Check actual headless GT Auto output. No save or executable access required."""
import re
import sys
from pathlib import Path

def check_shop(root):
    for title, car, expected in [
        ("GT2", "gt2-hnsrn", ["prelude", "bbs", "gt3", "picture", "reset"]),
        ("GT3", "gt3-am0006", ["prelude", "bbs", "gt2"]),
        ("GT4", "gt4-hond0001", ["gt3", "bbs", "nsx"]),
    ]:
        log = (root / (title + ".log")).read_text(encoding="utf8", errors="replace")
        for action in ("credits 10000", "cars 1", "current " + car):
            assert f"expect {action}: yes" in log
        assert "Wheel preview cancelled. No transaction." in log
        assert "no wheel pictures" not in log
        previews = [x for x in log.splitlines() if x.startswith("PREVIEW ")]
        assert len(previews) >= len(expected) - expected.count("reset")
        assert all(x.startswith(f"PREVIEW {car} ") and x.endswith(" None") for x in previews), previews
        for name in ["original", "cancel"] + expected:
            assert (root / title / (name + ".png")).stat().st_size > 0
        print(title, car, len(previews), "successful previews and cancel")

def check_brakes(folder):
    trace = (folder / "fitted.log").read_text(encoding="utf8", errors="replace")
    rows = re.findall(r"^CALIPER (\d) centre=(.*?) steer=(.*?) camber=(.*?) stroke=(.*?) rotor=(.*?) fixed=(.*?) basis=(.*)$", trace, re.M)
    for wheel in "0123":
        poses = [r for r in rows if r[0] == wheel]
        assert len(poses) >= 3 and all(float(r[6]) == 0 for r in poses)
        assert len({r[5] for r in poses}) > 1
        assert len({r[4] for r in poses}) > 1
        # For one steering/camber angle there must only be one stationary basis.
        angles = {}
        for r in poses:
            assert angles.setdefault(r[2:4], r[7]) == r[7]
        if wheel in "01":
            assert len(set(angles.values())) > 1
    print("Stationary calipers follow suspension and front steer across",len(rows),"poses")

if __name__ == "__main__":
    if not __debug__ or len(sys.argv) not in (2, 3):
        sys.exit("python check.py CAPTURE_ROOT [COMPARE_OUTPUT]")
    check_shop(Path(sys.argv[1]))
    if len(sys.argv) > 2:
        check_brakes(Path(sys.argv[2]))
