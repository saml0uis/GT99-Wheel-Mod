"""Read-only comparison of GT Auto normal/reversed lab captures against the same retail control."""
from pathlib import Path
from PIL import Image, ImageChops
import hashlib,json,sys

def frame(d,name):
    with Image.open(d/(name+".png")) as img:
        return img.convert("RGB")
def area(d,name,box=(966,300,1560,640)):
    return frame(d,name).crop(box)
def delta(a,b):
    return sum(1 for p in ImageChops.difference(a,b).getdata() if p!=(0,0,0))
def verify(reference,first,second):
    keys=[]
    for d in (first,second):
        pairs=json.loads((d/"labels.json").read_text())
        keys.append([row["key"] for _,row in pairs])
        log=(d/"game.log").read_text()
        assert "game ended" in log and "expect cars 2: yes" in log
        assert "garage: current car 1 " in log and log.count("expect credits 10000: yes")==2
        for name in ("original","native","native2","native3","reset","cancelled","twin"):
            n=delta(area(d,name),area(reference,name))
            assert n==0,(d,name,n)
        print(d.name,"controls matched")
        # The arrows return to the previous maker and then to the first custom entry.
        header=(368,281,925,330)
        assert delta(area(d,"choice1",header),area(d,"group",header))==0
        assert delta(area(d,"choice1",header),area(d,"makerback",header))>0
        assert delta(area(d,"choice2",header),area(d,"blocked",header))==0
        assert delta(area(d,"choice2",(960,650,1560,795)),area(d,"blocked",(960,650,1560,795)))==0
    assert keys[0]==keys[1][::-1] and len(set(keys[0]))==2
    for i,n in enumerate(("choice1","choice2")):
        a,b=area(first,n),area(second,n)
        diff=ImageChops.difference(a,b)
        print(n,delta(a,b),"different car pixels at",diff.getbbox())
        assert diff.getbbox()
        assert delta(area(first,n,(960,650,1560,795)),area(second,("choice2","choice1")[i],(960,650,1560,795)))==0
if __name__=="__main__":
    verify(*map(Path,sys.argv[1:]))
