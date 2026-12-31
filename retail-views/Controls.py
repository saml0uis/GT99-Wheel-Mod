"""Offline GT Auto lab only. Run from an already provisioned, marked disposable fixture."""
from pathlib import Path
import ctypes, hashlib, json, os, re, shutil, struct, subprocess, sys, uuid

STOCK = "21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599"
MODULE = "a54427d8465ba5a3bba048bdde1eb65efcaa5c38cf20ac440d3161395328901b"
digest = lambda data: hashlib.sha256(data).hexdigest()
def require(valid, message):
    if not valid:
        raise ValueError(message)

import views, bank_guard
def lab_image(exe,labels):
    data=bytearray(exe.read_bytes())
    require(digest(data)==STOCK,"unrecognized executable")
    module=Path("Views.obj").read_bytes()
    code=module[140:3693]
    require(digest(code)==MODULE,"rebuild and review Views.asm with the lab toolchain")
    # Retail 0.9.3 only. No file scanning, imported instructions, loadable DLL or writable code.
    pe=0x80
    def put(at,fmt,*args):struct.pack_into("<"+fmt,data,at,*args)
    def edit(at,before,after):
        require(len(before)==len(after) and data[at:at+len(before)]==before,"stock guard failed")
        data[at:at+len(after)]=after
    position=0x3673000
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
    require(0<len(labels)<8000000,"too many labels")
    put(pe+80,"I",position+8192+((len(labels)+4095)&~4095))
    for i,(rva,old) in enumerate(((0x111d178,"e853e6a001"),(0x111d187,"e884060200"),
                                  (0x111d196,"e845050200"),(0x111d1e4,"e8b71ca101"),
                                  (0x111d19b,"48b80000000000000080"),(0x111d14b,"e850d24d00"),
                                  (0x1ffc52f,"4e8d24ad00000000"))):
        op=0xe9 if i in (4,6) else 0xe8
        edit(rva-0xc00,bytes.fromhex(old),struct.pack("<Bi",op,position+96*i-rva-5).ljust(len(bytes.fromhex(old)),b"\x90"))
    controls=[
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
    bank_guard.verify(Path(source).parents[1])
    script=Path(__file__).with_name('sets.txt' if os.environ.get('RIM_CHECK_SETS')=='1' else 'controls.txt')
    require(digest(script.read_bytes())==SCRIPT[script.name] and digest(Path("mount.exe").read_bytes())=="808959268a914bc2bf1a6b3564eb479d38b251d526ba0c715a457461aae55e78","unchecked tool/script")
    catalog=views.read()
    records,dirs=views.layout(catalog,keys)
    require(len(set(keys))==len(keys)==2 and all(k in catalog and k.split("/")[-1]==catalog[k]["id"] for k in keys),"unknown or missing choice")
    base=app/"content/gt2/gt2"
    names=["base.ovf","classic.ovf","cars/"+car+".ovf","index.ovi"]
    old=[base/n for n in names]+[exe]
    new=[root/"work/gt2"/n for n in names]
    checked(root,old+new)
    expected=hashes+[STOCK]
    def original():return [digest(p.read_bytes()) for p in old]==expected
    require(original(),"changed fixture, restore first")
    dest=root/("shop-"+uuid.uuid4().hex[:10])
    dest.mkdir()
    tool=subprocess.run([root/"mount.exe",base,car,source,*keys],capture_output=True,text=True)
    (dest/"fit.log").write_text(tool.stdout+tool.stderr)
    require(tool.returncode==0,"unsupported donor or geometry, no activation. See "+str(dest))
    matches=re.findall(r" <- (\S+) ([a-z]{2})(\d{3})--x spacing",tool.stdout)
    require(len(matches)==2 and [m[0] for m in matches]==[catalog[k]["id"] for k in keys],"different donors")
    pairs=[(("bb br du en fa oz ra sp yo".split().index(maker)<<28)|(int(n)<<16)|ord('x'),catalog[key]) for (_,maker,n),key in zip(matches,keys)]
    (dest/"labels.json").write_text(json.dumps(pairs,indent=2))
    patched=lab_image(exe,views.build(catalog,keys,records,dirs,tool.stdout,dest))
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

SCRIPT={"controls.txt":"a315f0209a483de6d6aa5b2b81f4ff7de4d450e0739ee216f3f8d060c91df280","sets.txt":"151f8bd3c4f1f1bb67b2a96341a974c85a9dda50315b467afdfd84bd7388a162"}
if __name__=="__main__":
    lock=Path("WHEEL-LAB.lock")
    require(Path("WHEEL-LAB").is_file(),"not the disposable fixture")
    lock.touch(exist_ok=False)
    try:
        render(sys.argv[1:])
    finally:
        # Forced termination leaves this lock. Inspect backups before clearing.
        lock.unlink()