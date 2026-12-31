"""Run from outside the source checkout against a dedicated disposable app folder."""
from pathlib import Path
import hashlib
import os
import re
import subprocess
import sys

def run(play, volume, out, donor, label, camera):
    env = os.environ.copy()
    env.update(RIM_VOLUME=str(volume), RIM_TRACE="1", GTL_CARLOOK_CAM=camera)
    env.pop("RIM_TARGET", None)
    if donor:
        env.update(RIM_TARGET="gt2-hnsrn", RIM_DONOR=donor)
    dest = out / label
    cmd = [play / "wheel-proof.exe", "--headless", dest, "--script", Path(__file__).resolve().with_name("drive.txt"),
           "--size", "1280x720", "--saves", play / "saves", "--no-record"]
    with (out / (label + ".log")).open("wb") as log:
        subprocess.run(cmd, cwd=play, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
    lines = (out / (label + ".log")).read_text(encoding="utf8",errors="replace").splitlines()
    rims = [l for l in lines if l.startswith("RIM ")]
    if donor:
        assert not any("fallback" in l for l in rims), rims
        assert {int(re.search(r"corner (\d)", l)[1]) for l in rims} == set(range(4)), rims
    else:
        assert not rims, rims
    trace = [l for l in lines if l.startswith("FIT ")]
    assert {l.split()[1] for l in trace} == set("0123"), trace
    front = [l for l in trace if l.startswith("FIT 0 ")]
    assert any(abs(float(re.search(r"steer=([\d.-]+)",l)[1])) > .05 for l in front)
    assert len({re.search(r"spin=([\d.-]+)",l)[1] for l in front}) > 1
    ticks = [l for l in (dest / "state-dump.txt").read_text().splitlines() if l.startswith("tick ")]
    shots = [hashlib.sha256((dest / (name+".png")).read_bytes()).hexdigest() for name in ("static","rolling","steer","coast")]
    print(label, len(trace), "poses", len(ticks), "ticks", ticks[-1])
    if donor and "RIM_MATCH" in env:
        # The paired model uses tyre-envelope scale even for its hub. Verify
        # this independently, then compare the unscaled rotation and centre.
        for line in trace:
            front_fit, race_fit = re.findall(r"TireFit \{ radius: ([\d.]+), width: ([\d.]+)", line)
            radial, axial = [float(b)/float(a) for a,b in zip(front_fit,race_fit)]
            actual = list(map(float,re.search(r"scale=\[([^\]]+)\]",line)[1].split(",")))
            assert len(actual)==3 and all(abs(x-y)<.00001 for x,y in zip(actual,[axial,radial,radial]))
    if "RIM_MATCH" in env:
        trace=[re.sub(r"scale=\[[^\]]+\]", "", l) for l in trace]
    return ticks,trace,shots

if __name__ == "__main__":
    if len(sys.argv) not in (5,6) or not __debug__:
        sys.exit("compare.py PLAY GT4_VOLUME NEW_OUTPUT_DIR DONOR_ID [side|low|front3q]")
    play, volume, out = (Path(a).resolve() for a in sys.argv[1:4])
    if not (play / "wheel-proof.exe").is_file() or (play / "game.exe").exists() or not (play / "WHEEL-LAB").exists():
        sys.exit("Use a marked disposable folder containing only the proof app and test content.")
    if not (volume / "index.ovi").is_file() or out.is_relative_to(volume):
        sys.exit("Provide a GT4 volume and an independent output folder.")
    out.mkdir(exist_ok=False)
    cam = sys.argv[5] if len(sys.argv) == 6 else "side"
    stock = run(play,volume,out,None,"stock",cam)
    fitted = run(play,volume,out,sys.argv[4],"fitted",cam)
    assert stock[:2] == fitted[:2], "state or wheel pose changed"
    assert all(a != b for a,b in zip(stock[2],fitted[2])), "unchanged picture"
    print("Identical simulation ticks and traced poses. Inspect the four image pairs for fit.")
