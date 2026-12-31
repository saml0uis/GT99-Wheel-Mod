"""Offline GT Auto lab only. Run from an already provisioned, marked disposable fixture."""
from pathlib import Path
import ctypes, hashlib, json, os, re, shutil, struct, subprocess, sys, uuid

STOCK = "21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599"
MODULE = "17bdfa2e0d972ea8d31c61c9e3a72ad929ba9c5a3d9c62e9df56005b9c024af3"
digest = lambda data: hashlib.sha256(data).hexdigest()
def require(valid, message):
    if not valid:
        raise ValueError(message)

sys.path.insert(0,str(Path(__file__).resolve().parent.parent/"retail-views"))
import index, bank_guard
def lab_image(exe,labels):
    data=bytearray(exe.read_bytes())
    require(digest(data)==STOCK,"unrecognized executable")
    module=Path("Shop.obj").read_bytes()
    code=module[140:3891]
    require(digest(code)==MODULE,"rebuild and review Shop.asm with the lab toolchain")
    # Retail 0.9.3 only. No file scanning, imported instructions, loadable DLL or writable code.
    pe=0x80
    def put(at,fmt,*args):struct.pack_into("<"+fmt,data,at,*args)
    def edit(at,before,after):
        require(len(before)==len(after) and data[at:at+len(before)]==before,"stock guard failed")
        data[at:at+len(after)]=after
    # Retail Rgba8Unorm. Extend binding 1 (sampled texture) to vertex reads.
    edit(0x2472fbd-0xc00,bytes.fromhex('49bc0100000002000000'),bytes.fromhex('49bc0100000003000000'))
    start=0x30d4799-0 # .rdata file offset replaced by PE conversion below
    start=next(raw+start-rva for n in range(9) for size,rva,bs,raw in [struct.unpack_from('<4I',data,0x188+40*n+8)] if rva<=start<rva+bs)
    wg=bytes(data[start:start+0x526c])
    require(wg.startswith(b'// engine-render:') and wg.count(b'    return o;')==1,'mesh shader changed')
    body=Path(__file__).with_name("wheel.wgsl").read_bytes()
    shader=re.sub(rb'//[^\n]*',b'',wg.replace(b'    return o;',body+b'    return o;'))
    require(len(shader)<=len(wg),'shader overflow')
    edit(start,wg,shader.ljust(len(wg)))
    position=0x3673000
    # Optional lab chase camera. Heading in turns/4096, offsets in metres Q16.
    # Preserve the live view target, lens, layout, road and simulation.
    if os.getenv("WHEEL_SIDE","0")=="1":
        edit(0x15e80d7-0xc00,bytes.fromhex("8dac18000800000f44e9"),
             b"\x8d\xa9"+struct.pack("<i",1160)+b"\x90"*4)
        angle=0x15e841b
        start=position+len(code)
        edit(angle-0xc00,bytes.fromhex("c744244800000000660fd644244c"),
             struct.pack("<Bi",0xe9,start-angle-5)+b"\x90"*9)
        for off,meters in [(0x48,0),(0x4c,0.88),(0x50,4.35)]:
            code+=struct.pack("<4Bi",0xc7,0x44,0x24,off,round(meters*65536))
        code+=struct.pack("<Bi",0xe9,angle+14-position-len(code)-5)
    edit(pe+6,b"\x09\0",b"\x0c\0")
    state=bytes(labels[4:8])+bytes(12)
    hint=b"Game    X Maker    Y A-Z"
    labels.extend(hint)
    for i,(name,body,flags) in enumerate(((b".wheel",code,0x60000020),(b".wview",state,0xc0000040),(b".wlabels",labels,0x40000040))):
        size=(len(body)+511)&~511
        header=struct.pack("<8sIIIIIIHHI",name,len(body),position+4096*i,size,len(data),0,0,0,0,flags)
        edit(0x2f0+40*i,bytes(40),header)
        data.extend(body.ljust(size,b"\0"))
        at=pe+28+4*min(i,1)
        put(at,'I',struct.unpack_from("<I",data,at)[0]+size)
    require(0<len(labels)<240000000,"too many labels")
    put(pe+80,"I",position+8192+((len(labels)+4095)&~4095))
    for i,(rva,old) in enumerate(((0x111d178,"e853e6a001"),(0x111d187,"e884060200"),
                                  (0x111d196,"e845050200"),(0x111d1e4,"e8b71ca101"),
                                  (0x111d19b,"48b80000000000000080"),(0x111d14b,"e850d24d00"),
                                  (0x1ffc52f,"4e8d24ad00000000"))):
        op=0xe9 if i in (4,6) else 0xe8
        edit(rva-0xc00,bytes.fromhex(old),struct.pack("<Bi",op,position+96*i-rva-5).ljust(len(bytes.fromhex(old)),b"\x90"))
    controls=[(0x18400ba,3728,"4889b1a8000000"),
        (0x183fff0,800,"488bb008030000"),(0x1839692,928,"4d8b8e08030000"),
        (0x1840b1d,1728,"488d0561115b01488944242048c74424380000000048c74424300100000048c744242806000000"),
        (0x1840c8c,1984,"0f11442420"),(0x1840cd3,2240,"488d450148898424b0010000498b8508030000"),
        (0x1840df2,2496,"498b7f08488d143f4c8d1c52498b8508030000"),
        (0x1840ff7,2752,"49039d00030000"),(0x1841615,3008,"498b8508030000"),
        (0x184127c,3264,"83b98000000000"),(0x111d26f,3520,"89be80000000")]
    for rva,start,hexbytes in controls:
        old=bytes.fromhex(hexbytes)
        edit(rva-0xc00,old,struct.pack("<Bi",0xe9,position+start-rva-5).ljust(len(old),b"\x90"))
    edit(0x183d73a-0xc00,bytes.fromhex("488d053f455b01"),b"\x48\x8d\x05"+struct.pack("<i",position+8192+len(labels)-len(hint)-0x183d741))
    edit(0x183d74e-0xc00,struct.pack("<I",5),struct.pack("<I",len(hint)))
    put(pe+88,'I',0)
    c=ctypes.c_uint32()
    shadow=ctypes.c_uint32()
    require(ctypes.WinDLL("imagehlp").CheckSumMappedFile((ctypes.c_char*len(data)).from_buffer(data),len(data),ctypes.byref(shadow),ctypes.byref(c)),"checksum failed")
    put(pe+88,'I',c.value)
    return data

def inventory(source,root,dest):
    # Seal the existing local derivative against its exact source installation.
    # Use per-file metadata to distinguish removal from unknown replacement.
    facts=json.loads(Path("views-cache.json").read_bytes())
    cfg=dest/"donors.json"
    if not cfg.exists():
        bank_guard.verify(source)
        meta={}
        for g in ("gt1","gt2","gt3","gt4"):
            d=source/g/g
            meta[g]={p.relative_to(d).as_posix():[p.stat().st_size,p.stat().st_mtime_ns] for p in d.rglob("*.ovf")}
        meta["local"]={k:bank_guard.sha(Path(k)) for k in ["local-mesh.json","local-mesh.bin","views-cache.json"]}
        cfg.write_text(json.dumps(meta))
    meta=json.loads(cfg.read_bytes())
    for name,check in meta["local"].items():
        require(bank_guard.sha(Path(name))==check,"changed geometry cache "+name)
    for name,check in facts.items():
        if isinstance(check,str):
            require(bank_guard.sha(Path(name))==check,"changed catalogue "+name)
    disabled=set()
    missing=set()
    for g in ("gt1","gt2","gt3","gt4"):
        d=source/g/g
        if not (d/"index.ovi").is_file() or digest((d/"index.ovi").read_bytes()+b"retail-meta-v3-bulk")!=facts[g][0]:
            disabled.add(g)
            continue
        for name,stats in meta[g].items():
            path=d/name
            if path.is_file() and [path.stat().st_size,path.stat().st_mtime_ns]==stats:continue
            if name.startswith('cars/') and not path.exists():
                missing.add(path.stem)
            else:
                disabled.add(g)
    require('gt2' not in disabled, "GT2 inventory needs rebuilding")
    if missing:
        # Independent rim models use a car as their conversion carrier.
        disabled.update(k.split("-")[0]+"-sets" for k in missing)
    return disabled,missing

# Private fixture only. Rows in the ledger can be retired but never reassigned.
def ledger(dest,keys):
    path=dest/'rows.json'
    mirror=dest/'rows.backup'
    if path.exists() or mirror.exists():
        require(path.read_bytes()==mirror.read_bytes(),"row history damaged")
        old=json.loads(path.read_bytes())
        require(old.get("version")==1,"incompatible ledger")
        order=old["keys"]
        require(old.get("sha256")==digest(json.dumps(order).encode()),"changed allocation")
        require(len(order)==len(set(order)),"duplicate row")
    else:
        require(not (dest/"game.exe").exists() and not any(dest.rglob("*.gtls")) and not any((dest.parent/"profile7").rglob("*.gtls")),"missing ledger")
        order=[]
    known=set(order)
    order+= [x for x in keys if x not in known]
    require(len(order)<11500,"out of stable wheel addresses")
    raw=json.dumps(dict(version=1,keys=order,sha256=digest(json.dumps(order).encode())),indent=1).encode()
    for file in [mirror,path]:
        tmp=file.with_suffix('.tmp7')
        tmp.write_bytes(raw)
        tmp.replace(file)
    return order

def address(i):
    # Above the last retail shop number, no bolt or spacing bits.
    return 0x80000000 | ((i//12+10)<<16) | (98+(i%12)*2)

def prepare(root,dest,absent):
    require((root/"WHEEL-LAB").is_file() and (root/"work/WHEEL-LAB").is_file(),"no lab")
    exe=root/"game/game.exe"
    require(digest(exe.read_bytes())==STOCK,"unknown retail")
    source=Path(Path("lab.txt").read_text(encoding="utf-8-sig").splitlines()[0]).parents[1]
    disabled,missing=inventory(source,root,dest)
    absent=absent|missing
    require(digest(Path('stage7.exe').read_bytes())=="b131a473eb2bda3b95de2da7a8c75ff727af435cfe4f82968b74915ddcb820fb","unverified tool")
    catalog=index.read()
    shapes=json.loads(Path("local-mesh.json").read_bytes())
    exists={k:v for k,v in catalog.items() if not (v["family"]=="Model" and v["source"].lower()+"-sets" in disabled) and v['source'].lower() not in disabled and v["id"] not in absent and (v['source'] not in ('GT3','GT4') or 'Ok' in shapes.get(k,{}))}
    records,dirs=index.layout(exists,[])
    available={r['key']:r for r in records}
    require(len(available)==len(records),"duplicate choices")
    order=ledger(dest,available)
    records=[available[k] for k in order if k in available]
    cells=[k if k in available else "-" for k in order]+list(dirs)
    Path("allocation.txt").write_text("".join(f"{address(i)} {k}\n" for i,k in enumerate(cells)),encoding='utf8')
    capture=subprocess.run([root/"stage7.exe"],stdout=subprocess.PIPE,text=True,check=True)
    table=index.build(exists,[],records,dirs,capture.stdout,dest)
    native=struct.unpack_from("<I",table)[0]-len(records)-len(dirs)
    require(native>0,"no original shop")
    path=Path('local-mesh.bin')
    size=20480
    require(path.stat().st_size%size==0,"mesh bank incomplete")
    packets=path.read_bytes()
    # Diagnostic build only. Recolour the calipers and a sector of the disc.
    # The vertex data and all transforms stay byte-identical to normal.
    diagnostic=os.environ.get('WHEEL_BRAKE_PROBE')=='1'
    if diagnostic: print("LAB ONLY: brake motion colours enabled")
    data=bytearray()
    used={}
    def use(slot):
        require(0<=slot<len(packets)//size,"packet outside bank")
        if slot not in used:
            used[slot]=len(data)
            frame=bytearray(packets[slot*size:(slot+1)*size])
            if diagnostic and 2 in frame[12291::8]:
                for y in range(24,48):
                    for x in range(48,64):
                        i=(64*y+x)*4
                        if y>=40:
                            frame[i:i+4]=bytes((255,0,255,255))
                        elif x>=56 and y<32:
                            frame[i:i+4]=bytes((0,255,0,255))
                        else:
                            frame[i:i+4]=bytes((0,0,0,255))
            data.extend(frame)
        return used[slot]
    for i in range(native+len(records)):
        base=16+i*512
        table[base+504]=1
        if i<native:continue
        r=records[i-native]
        if r['source'] not in ('GT3','GT4'):continue
        table[base+505]=1
        struct.pack_into("<I",table,base+508,len(table))
        a=shapes[r["key"]]["Ok"]
        require(len(a)==4,"missing corner")
        offsets=[use(z[0]) for z in a]
        require(all(0<=p<=len(data)-size for p in offsets),"bad donor offset")
        table.extend(struct.pack("<4I",*offsets))
    cursor=16+struct.unpack_from("<I",table)[0]*512
    # Offsets are absolute within the read-only catalogue section.
    start=len(table)
    for i in range(native,native+len(records)):
        ofs=struct.unpack_from("<I",table,16+i*512+508)[0]
        if ofs:
            require(cursor<ofs<=start-16,"invalid address table")
            for j in range(ofs,ofs+16,4):
                struct.pack_into("<I",table,j,start+struct.unpack_from("<I",table,j)[0])
    table.extend(data)
    print("inactive titles",sorted(disabled),"missing keys",len(absent),"data",len(data))
    print(len(records),"custom,",len(order)-len(available),"retired",flush=True)
    image=lab_image(exe,table)
    tmp=dest/"image.tmp"
    tmp.write_bytes(image)
    print("validated private test image",digest(image),flush=True)
    tmp.replace(dest/"game.exe")

if __name__=="__main__":
    root=Path.cwd().resolve()
    dest=root/"garage7"
    require((root/"WHEEL-LAB").is_file(),"not the test clone")
    dest.mkdir(exist_ok=True)
    require(dest.resolve().parent==root,"unexpected path")
    lock=dest/"session.lock"
    lock.touch(exist_ok=False)
    # stage7 commits its own OVol transaction. Keep its three changed files
    # and the row metadata together if subsequent validation fails.
    snapshot=dest/"mount.pending"
    try:
        require(not snapshot.exists(),"restore the interrupted lab mount before retrying")
        snapshot.mkdir()
        targets=[root/"work/gt2"/f for f in ("base.ovf","classic.ovf","index.ovi")]
        targets.extend(dest/f for f in ("rows.json","rows.backup","views.json","donors.json"))
        prior=[p for p in targets if p.exists()]
        for p in prior:
            shutil.copy2(p,snapshot/p.name)
        try:
            prepare(root,dest,set(sys.argv[1:]))
        except BaseException:
            for p in targets:
                if p in prior:
                    shutil.copy2(snapshot/p.name,p)
                elif p.exists():
                    p.unlink()
            for p in prior:
                (snapshot/p.name).unlink()
            snapshot.rmdir()
            raise
        for p in prior:
            (snapshot/p.name).unlink()
        snapshot.rmdir()
    finally:
        lock.unlink()