"""Compile local catalogue keys to read-only controller views. No native model pointers."""
import json,struct,re,hashlib,collections
from pathlib import Path

def clean(s):
    return ' '.join(s.replace('’',"'").replace(chr(96),"'").split())

def faces():
    used={}
    for filename in ('first.dat','faces.dat'):
        b=Path(filename).read_bytes()
        i=0
        while i<len(b):
            n=struct.unpack_from('<I',b,i)[0]
            assert 69<=n<=300 and i+4+n+9216<=len(b)
            k=b[i+4:i+4+n].decode()
            i+=4+n
            assert k not in used
            used[k]=hashlib.sha256(b[i:i+9216]).digest()
            i+=9216
    return used

def read():
    return {r["key"]:r for f in ("first.json","registry.json") for r in json.loads(Path(f).read_text(encoding="utf-8-sig"))}

def group(r):
    if r["family"]=="GT2 shop":return "Native "+r["maker"].split("/")[-1].strip()
    if r["family"]=="Model":return "Code "+r["maker"].split("/")[-1].strip()
    return r["maker"].split("/")[-1].strip().replace("-"," ").title()

def initial(r):
    word=clean(r["name"]).upper()
    maker=group(r).upper()
    if word.startswith(maker+" "):word=word[len(maker):].strip()
    ch=word.lstrip("_")[0:1]
    return ch if ch and "A"<=ch<="Z" else "#"

def directory(rows):
    options={"view/oem":("OEM","All donor cars"),"view/model":("Sets","Independent model sets"),"view/shop":("Shop","Native GT2 shop")}
    for r in rows:
        tag=r["source"]
        m=group(r)
        if not m:continue
        label=m.replace("Native ","Shop ")
        options["view/"+tag+"/"+m]=(label,tag+" / "+m)
    for letter in "#ABCDEFGHIJKLMNOPQRSTUVWXYZ":options["view/"+letter]=(letter,"Find / "+letter)
    return options

def layout(catalog,keys):
    bank=faces()
    records=[]
    seen={}
    for r in catalog.values():
        key=r["key"]
        if key in keys or r["family"]=="GT2 shop":continue
        if key not in bank or r["maker"]=="Unknown OEM":continue
        if r["family"]=="OEM" and r["source"] in ("GT1","GT2"):
            sig=(r["source"],r["maker"],bank[key])
            if sig in seen:
                seen[sig].setdefault("shared",[]).append(key)
                continue
            seen[sig]=r
        records.append(r)
    records.sort(key=lambda r:(r["source"],r["family"]!="OEM",group(r),r["name"],r["key"]))
    dirs=directory(catalog.values())
    labels=[r["key"] for r in records]+list(dirs)
    assert len(labels)==len(set(labels)) and len(labels)<7000
    Path("addresses.txt").write_bytes(("\n".join(labels)+"\n").encode())
    return records, dirs

def build(catalog,keys,records,dirs,stage_log,dest):
    addresses=[(int(x),code) for x,code in re.findall(r"^address (\d+) (\S+)",stage_log,re.M)]
    native=len(addresses)-len(records)-len(dirs)-len(keys)
    assert native>0 and len(set(a for a,_ in addresses))==len(addresses)
    ids=[a for a,_ in addresses]
    assert ids==sorted(ids)
    stock=[dict(source="GT2",name=code.upper(),maker="Code / "+code[:2].upper(),family="GT2 shop",key=code,id=code) for _,code in addresses[:native]]
    data=[None]+stock+[catalog[k] for k in keys]+records
    first_dir=len(data)
    commands={k:first_dir+i for i,k in enumerate(dirs)}
    groups=[list(range(1,len(data)))]
    for game in ("GT1","GT2","GT3","GT4"):
        groups.append([i for i in groups[0] if data[i]["source"]==game])
    titles=["ALL","GT1","GT2","GT3","GT4"]
    views=[]
    def view(t,items,caption="",up=None):
        assert items
        v=dict(t=t,caption=caption,items=items,back=up)
        views.append(v)
        return len(views)-1
    def cells(indices):return [(i,None) for i in indices]
    tops=[view(t,cells(([0] if not t else [])+g)) for t,g in enumerate(groups)]
    def by_initial(t,base,indices):
        subsets=collections.defaultdict(list)
        for i in indices:subsets[initial(data[i])].append(i)
        results=[]
        for letter,subset in sorted(subsets.items()):
            target=view(t,cells(subset),"Find   /   "+letter,base)
            results.append((commands["view/"+letter],target))
        return view(t,results,"Model initial    /    Select",base)
    for t,indices in enumerate(groups):
        base=tops[t]
        makers=collections.defaultdict(list)
        for i in indices:makers[(data[i]["source"],group(data[i]))].append(i)
        entries=[]
        for family,k in (("OEM","view/oem"),("Model","view/model"),("GT2 shop","view/shop")):
            selected=[i for i in indices if data[i]["family"]==family]
            if selected:
                target=view(t,cells(selected),dirs[k][1],base)
                entries.append((commands[k],target))
                views[target]["letters"]=by_initial(t,target,selected)
        for (tag,m),rows in sorted(makers.items(),key=lambda x:(x[0][0],x[0][1].startswith("Code "),x[0][1])):
            target=view(t,cells(rows),tag+" / "+m,base)
            entries.append((commands["view/"+tag+"/"+m],target))
            views[target]["letters"]=by_initial(t,target,rows)
        views[base]["makers"]=view(t,entries,"Source or maker",base)
        views[base]["letters"]=by_initial(t,base,indices)
    # Same native allocation for the entire shop. A view consists of checked indices only.
    table=bytearray(16)
    def field(s,n):
        x=clean(s).encode()
        assert len(x)<=n
        return struct.pack("<I",len(x))+x.ljust(n,b"\0")
    for i in range(1,first_dir+len(dirs)):
        address=ids[i-1]
        if i<=native:
            text=("", "", "", "GT2 shop preview only")
        elif i<first_dir:
            r=data[i];title=r["source"]
            text=(title+" / "+group(r), r["name"][:54] or r["id"],r["family"]+" / "+r["id"],
                  "3D preview only" if r["key"] in keys else "Picture preview only")
        else:
            k=list(dirs)[i-first_dir]
            label,full=dirs[k]
            text=("Index",label,full,"A / Cross to filter")
        table.extend((struct.pack("<I",address)+b"".join(field(x,120) for x in text)).ljust(512,b"\0"))
    offsets=[]
    pos=len(table)
    for v in views:
        offsets.append(pos)
        pos+=128+8*len(v["items"])
    struct.pack_into("<4I",table,0,len(addresses),offsets[0],ids[first_dir-1],len(addresses)+1)
    for n,v in enumerate(views):
        t=v["t"];base=views[tops[t]]
        assert len(table)==offsets[n]
        title="  ".join("["+s+"]" if j==t else s for j,s in enumerate(titles)).encode()
        caption=clean(v["caption"]).upper().encode()
        assert len(title)<32 and len(caption)<=64
        table.extend(struct.pack("<8I32s64s",len(v["items"]),offsets[tops[(t-1)%5]],offsets[tops[(t+1)%5]],
                                 offsets[base["makers"]],offsets[v.get("letters",base["letters"])],
                                 offsets[v["back"]] if v["back"]!=None else 0,len(title),len(caption),title,caption))
        for idx,go in v["items"]:
            assert 0<=idx<=len(addresses)
            table.extend(struct.pack("<II",idx,0 if go==None else offsets[go]))
    print("views",len(views),"visible incl Original",[len(views[t]["items"]) for t in tops],"bytes",len(table),flush=True)
    (dest/"views.json").write_text(json.dumps(dict(views=views,commands=commands,rows=data),ensure_ascii=True))
    return table
