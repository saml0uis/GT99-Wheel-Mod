from pathlib import Path
import json,sys,hashlib
from PIL import Image,ImageChops
sample,sets,reference=map(Path,sys.argv[1:])
def crop(d,name,bounds=(966,300,1560,640)):
 with Image.open(d/(name+'.png')) as im:return im.convert("RGB").crop(bounds)
def delta(im1,im2):
 diff=ImageChops.difference(im1,im2)
 return sum(v!=(0,0,0) for v in diff.getdata()),diff.getbbox()
for name in ('original','native','native2','native3','reset','honda','letters','cancelled','twin'):
    assert delta(crop(sample,name),crop(reference,name))[0]==0,name
for name in ('gt1','gt1next','gt2','gt3','mesh2','gt4-model','maker-filter','results'):
    count,rect=delta(crop(sample,name),crop(reference,name))
    print(name,count,rect)
    assert count>0 and rect[1]>=130 and rect[3]<=296,name
for folder in (sample,sets):
    log=(folder/"game.log").read_text()
    assert "game ended" in log and "PadConnected(0)" in log
    assert "expect cars 2: yes" in log and "garage: current car 1 " in log
    assert log.count("expect credits 10000: yes")==2
    data=json.loads((folder/"views.json").read_text())
    views=data["views"]
    assert [j for j,k in views[0]["items"]]==list(range(len(data["rows"])))
    for view in views:
        for row,target in view["items"]:
            if target is None:
                assert row<len(data["rows"])
                if view["t"] and row:
                    assert data["rows"][row]["source"]=="GT"+str(view["t"])
            else:
                assert 0<=target<len(views) and views[target]["t"]==view["t"]
    print(folder,len(views),"views; controls passed")
    assert delta(crop(folder,"original",(960,648,1560,795)),crop(folder,"twin",(960,648,1560,795)))[0]==0
assert delta(crop(sample,'mesh2',(960,648,1560,795)),crop(sample,'blocked',(960,648,1560,795)))[0]==0
for folder,a,b in ((sample,"gt1","gt1next"),(sets,"bbw","bbw-second")):
    assert delta(crop(folder,a,(960,648,1560,795)),crop(folder,b,(960,648,1560,795)))[0]>0
