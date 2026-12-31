"""Check actual retail captures. Pass the normal and rotor-only matched run directories.
Optional final argument for a pair of race.txt and unmodified game runs. Requires Pillow.
"""
from pathlib import Path
import sys
from PIL import Image, ImageChops

def log(folder):
    return (folder/"game.log").read_text().splitlines()

def model(folder):
    states = [s for s in (folder/"state-dump.txt").read_text().splitlines() if s.startswith("modern cars ")]
    assert len(states)==1
    return states[0]

def poses(folder):
    return [s.split("FL steer")[1].split("; car 1:")[0] for s in log(folder) if "FL steer" in s]

def axle(folder):
    s = next(s for s in log(folder) if "garage tires front" in s)
    return s.split("garage tires front")[1].split("; level max")[0]

def compare(left, right):
    assert model(left)==model(right), "physics state differs"
    assert poses(left)==poses(right) and len(poses(left))>=6, "player wheel pose differs"
    assert axle(left)==axle(right), "wheel sizes or centres differ"
    print("Matched simulation, front-left steering/spin and garage fit", axle(left))

def control(left,right):
    compare(left,right)
    assert (left/"labels.json").read_bytes()==(right/"labels.json").read_bytes()
    def diff(name):
        return ImageChops.difference(*[Image.open(root/(name+".png")).convert("RGB") for root in (left,right)])
    assert not diff("original").getbbox()
    for name in ("model","speed","steer"):
        d=diff(name)
        # Find separate changed column ranges without assuming wheel locations.
        xs=[x for x,c in enumerate(d.getprojection()[0]) if c]
        gap,x,y=max((b-a,a,b) for a,b in zip(xs,xs[1:]))
        assert gap>80
        print(name,d.getbbox(),sum(any(px) for px in d.getdata()),"pixels. Unchanged gap",x+1,y-1)
        if name=="model":
            assert xs[0]>d.width//2, "catalogue changed"

if __name__=="__main__":
    assert len(sys.argv) in (3,5)
    dirs=list(map(Path,sys.argv[1:]))
    control(*dirs[:2])
    if len(dirs)==4:
        compare(*dirs[2:])
