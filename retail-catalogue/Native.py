"""Offline GT Auto lab only. Run from an already provisioned, marked disposable fixture."""
from pathlib import Path
import ctypes, hashlib, json, os, re, shutil, struct, subprocess, sys, uuid

STOCK = "21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599"
MODULE = "31caf31cae70514119d96a8511b3a5a045f0c9cdffbf1f343bb7caf8d6ef5807"
digest = lambda data: hashlib.sha256(data).hexdigest()
def require(valid, message):
    if not valid:
        raise ValueError(message)

def table(pairs):
    data = bytearray(struct.pack("<I12x",len(pairs)))
    for address, row in pairs:
        require(row["family"]=="OEM" and row["source"]=="GT4","unsupported donor class")
        name = row["name"]
        maker = row["maker"].removeprefix("OEM / ")
        fields = (row["source"]+"  /  "+maker, name, "OEM   /   "+row["id"], "Preview only. No purchase.")
        entry = bytearray(struct.pack("<I",address))
        for s in fields:
            require(s.isprintable() and 0<len(s.encode())<=118,"bad wheel label")
            entry.extend(struct.pack("<I120s",len(s.encode()),s.encode()))
        data.extend(entry.ljust(512,b"\0"))
    return data

def lab_image(exe,labels):
    data=bytearray(exe.read_bytes())
    require(digest(data)==STOCK,"unrecognized executable")
    module=Path("Menu.obj").read_bytes()
    code=module[140:816]
    require(digest(code)==MODULE,"rebuild and review Menu.asm with the lab toolchain")
    # Retail 0.9.3 only. No file scanning, imported instructions, loadable DLL or writable code.
    pe=0x80
    def put(at,fmt,*args):struct.pack_into("<"+fmt,data,at,*args)
    def edit(at,before,after):
        require(len(before)==len(after) and data[at:at+len(before)]==before,"stock guard failed")
        data[at:at+len(after)]=after
    position=0x3673000
    edit(pe+6,b"\x09\0",b"\x0b\0")
    for i,(name,body,flags) in enumerate(((b".wheel",code,0x60000020),(b".wlabels",labels,0x40000040))):
        size=(len(body)+511)&~511
        header=struct.pack("<8sIIIIIIHHI",name,len(body),position+4096*i,size,len(data),0,0,0,0,flags)
        edit(0x2f0+40*i,bytes(40),header)
        data.extend(body.ljust(size,b"\0"))
        at=pe+28+4*i
        put(at,'I',struct.unpack_from("<I",data,at)[0]+size)
    require(len(labels)<4096,"too many labels")
    put(pe+80,"I",position+8192)
    for i,(rva,old) in enumerate(((0x111d178,"e853e6a001"),(0x111d187,"e884060200"),
                                  (0x111d196,"e845050200"),(0x111d1e4,"e8b71ca101"),
                                  (0x111d19b,"48b80000000000000080"),(0x111d14b,"e850d24d00"),
                                  (0x1ffc52f,"4e8d24ad00000000"))):
        op=0xe9 if i in (4,6) else 0xe8
        edit(rva-0xc00,bytes.fromhex(old),struct.pack("<Bi",op,position+96*i-rva-5).ljust(len(bytes.fromhex(old)),b"\x90"))
    put(pe+88,'I',0)
    c=ctypes.c_uint32()
    shadow=ctypes.c_uint32()
    require(ctypes.WinDLL("imagehlp").CheckSumMappedFile((ctypes.c_char*len(data)).from_buffer(data),len(data),ctypes.byref(shadow),ctypes.byref(c)),"checksum failed")
    put(pe+88,'I',c.value)
    return data

def checked(root,paths):
    for item in paths:
        require(item.resolve().is_relative_to(root) and item.stat().st_nlink==1,"unsafe fixture file "+str(item))

def render(keys):
    root=Path.cwd().resolve()
    app=root/"game"
    exe=app/"game.exe"
    if not (root/"WHEEL-LAB").is_file() or not (root/"work/WHEEL-LAB").is_file():
        raise ValueError("lab marker missing")
    source,car,script_hash,tool_hash,*hashes=Path("lab.txt").read_text(encoding="utf-8-sig").splitlines()
    require(re.fullmatch(r"gt2-[a-z0-9_-]+",car),"bad recipient")
    script=root/"native.txt"
    require(digest(script.read_bytes())==SCRIPT and digest(Path("stage.exe").read_bytes())==tool_hash,"unchecked tool/script")
    catalog={r["key"]:r for r in json.loads(Path("registry.json").read_text(encoding="utf-8-sig"))}
    require(len(set(keys))==len(keys)==2 and all(k in catalog and k.split("/")[-1]==catalog[k]["id"] for k in keys),"unknown or missing choice")
    base=app/"content/gt2/gt2"
    names=["base.ovf","classic.ovf","cars/"+car+".ovf","index.ovi"]
    old=[base/n for n in names]+[exe]
    new=[root/"work/gt2"/n for n in names]
    checked(root,old+new)
    expected=hashes+[STOCK]
    def original():return [digest(p.read_bytes()) for p in old]==expected
    require(original(),"changed fixture, restore first")
    dest=root/("native-"+uuid.uuid4().hex[:10])
    dest.mkdir()
    tool=subprocess.run([root/"stage.exe",base,car,source,*keys],capture_output=True,text=True)
    (dest/"fit.log").write_text(tool.stdout+tool.stderr)
    require(tool.returncode==0,"unsupported donor or geometry, no activation. See "+str(dest))
    matches=re.findall(r" <- (\S+) ([a-z]{2})(\d{3})--x spacing",tool.stdout)
    require(len(matches)==2 and [m[0] for m in matches]==[catalog[k]["id"] for k in keys],"different donors")
    pairs=[(("bb br du en fa oz ra sp yo".split().index(maker)<<28)|(int(n)<<16)|ord('x'),catalog[key]) for (_,maker,n),key in zip(matches,keys)]
    (dest/"labels.json").write_text(json.dumps(pairs,indent=2))
    patched=lab_image(exe,table(pairs))
    checked(root,new)
    def idle():
        procs=subprocess.check_output(["tasklist.exe","/FI","IMAGENAME eq game.exe","/FO","CSV","/NH"],creationflags=subprocess.CREATE_NO_WINDOW)
        require(b'"game.exe"' not in procs.lower(),"game running")
    idle()
    backups=root/("restore-"+dest.name)
    backups.mkdir()
    for p in old:shutil.copyfile(p,backups/p.name)
    require(original(),"fixture changed")
    try:
        for p,q in zip(new,old):
            shutil.copyfile(p,q)
            require(digest(p.read_bytes())==digest(q.read_bytes()),"invalid staged content")
        exe.write_bytes(patched)
        require(digest(exe.read_bytes())==digest(patched),"patch mismatch")
        print("lab build",digest(patched),dest,flush=True)
        env=dict(os.environ,LOCALAPPDATA=str(root/"local"),APPDATA=str(root/"roaming"),TEMP=str(root/"temp"),TMP=str(root/"temp"))
        with (dest/"console.log").open("wb") as log:
            game=subprocess.run([exe,"--headless",dest,"--size","1600x900","--quality","low","--test-garage",car+","+car,"--script",script,"--no-record"],cwd=app,env=env,stdout=log,stderr=subprocess.STDOUT,creationflags=subprocess.CREATE_NO_WINDOW)
        shutil.copyfile(app/"logs/game.log",dest/"game.log")
        require(game.returncode==0,"retail check failed")
    finally:
        failures=[]
        for p,h in zip(old,expected):
            try:
                src=backups/p.name
                require(digest(src.read_bytes())==h,"damaged rollback copy")
                shutil.copyfile(src,p)
            except Exception:failures.append(p)
        require(not failures and original(),"restore failed. Inspect "+str(backups))
        print("original content and executable restored")
    for p in old:
        (backups/p.name).unlink()
    backups.rmdir()
    return dest

SCRIPT="5e2ff24fb49cf0aa8486fc8d7856cdbd674248b6abaaae6bad248351673ce0a2"
if __name__=="__main__":
    lock=Path("WHEEL-LAB.lock")
    require(Path("WHEEL-LAB").is_file(),"not the disposable fixture")
    lock.touch(exist_ok=False)
    try:
        render(sys.argv[1:])
    finally:
        # Forced termination leaves this lock. Inspect backups before clearing.
        lock.unlink()