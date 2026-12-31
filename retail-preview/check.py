"""Verify native screenshots, logs and entire restored content against the stock fixture.
Read-only. Requires Pillow on the developer machine for pixel comparisons.
"""
import hashlib
import sys
from pathlib import Path
from PIL import Image, ImageChops

STOCK = "21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599"


def sha(path):
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def files(folder):
    return {f.relative_to(folder): sha(f) for f in folder.rglob("*") if f.is_file()}


def require(test, message):
    if not test:
        raise ValueError(message)


def check(lab, reference):
    def frame(run, name):
        with Image.open(lab / run / (name + ".png")) as image:
            return image.convert("RGB")

    def delta(a, b, name):
        return ImageChops.difference(frame(a, name), frame(b, name))

    require(sha(lab / "game/game.exe") == sha(reference / "game.exe") == STOCK, "wrong executable")
    require(not list(lab.rglob("*.gtls*")), "unexpected career file")
    for run in ("original", "matched", "bare", "restored"):
        log = (lab / (run + "-game.log")).read_text(encoding="utf8")
        for phrase in ("screen GT Auto open", "expect credits 10000: yes", "game ended"):
            require(phrase in log, f"{run} missing {phrase}")
        require("--saves" not in log and "panic in thread" not in log, run)
    for name in ("first", "original", "highlight", "turn", "angle", "release", "factory", "exit"):
        require(delta("original", "restored", name).getbbox() is None, f"restore {name}")
    for name in ("original", "factory", "exit"):
        require(delta("matched", "bare", name).getbbox() is None, f"unselected mesh {name}")
        require(delta("matched", "original", name).crop((960, 300, 1560, 640)).getbbox() is None,
                f"factory panel {name}")
    for name in ("turn", "angle"):
        d = delta("matched", "bare", name)
        require(d.crop((0, 0, 960, d.height)).getbbox() is None, "different shop images")
        box = d.getbbox()
        require(box and box[0] >= 960 and box[2] < 1560, "turntable did not change")
        count = sum(1 for p in d.getdata() if p != (0, 0, 0))
        print(f"{name}: {count} changed pixels vs identical image without added geometry, box {box}")
    print("Verified stock executable, 8 identical restored frames, factory return, no test career")
    current = files(lab / "game/content")
    require(current == files(reference / "content"), "installation content mismatch")
    print(f"Verified all {len(current)} restored content files")


if __name__ == "__main__":
    check(Path(sys.argv[1]), Path(sys.argv[2]))
