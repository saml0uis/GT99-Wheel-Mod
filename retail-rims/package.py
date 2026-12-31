"""Build the manager-only rim package. No game image is read at package time."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo
import json,struct,sys
wd=Path(sys.argv[1])
obj=(wd/'Rims.obj').read_bytes()
name,_,_,size,off,_,_,reloc,_,_=struct.unpack_from('<8sIIIIIIHHI',obj,20)
assert name==b'.text$mn' and not reloc and 3750<size<=4096
code=obj[off:off+size]
pos=0x37e3000
edits=[]
def edit(at,data):edits.append((at,data.hex()))
for i,rva in enumerate((0x111d178,0x111d187,0x111d196,0x111d1e4,0x111d19b,0x111d14b,0x1ffc52f)):
    edit(rva-0xc00,struct.pack('<Bi',0xe9 if i in (4,6) else 0xe8,pos+96*i-rva-5).ljust((5,5,5,5,10,5,8)[i],b'\x90'))
for rva,start,length in ((0x18400ba,3728,7),(0x183fff0,800,7),(0x1839692,928,7),
    (0x1840b1d,1728,39),(0x1840c8c,1984,5),(0x1840cd3,2240,19),
    (0x1840df2,2496,19),(0x1840ff7,2752,7),(0x1841615,3008,7),
    (0x184127c,3264,7),(0x111d26f,3520,6)):
    edit(rva-0xc00,struct.pack('<Bi',0xe9,pos+start-rva-5).ljust(length,b'\x90'))
edit(0x2472fbd-0xc00,bytes.fromhex('49bc0100000003000000'))
def sha(path):return sha256(path.read_bytes()).hexdigest()
pkg=wd/'Rims-0.9.3.gtmod'
manifest=dict(format='gt99-manager/compatibility-1',id='gt99.manager.rims',version='0.2.0-private.1',
    target='windows-0.9.3',requires='gt2',capability='gtauto.rims/1',
    original='21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599',
    events='c5809cd67deecc6734ea6511f76edf4ebd9979dadaba75f7b636dd8ade9c36d7',
    compiler=sha(wd/'rims.exe'),writes=edits)
with ZipFile(pkg,'w') as z:
 for n,b in [('manifest.json',json.dumps(manifest,sort_keys=True).encode()),('hooks.bin',code),
             ('wheel.wgsl',(Path(__file__).resolve().parent.parent/'retail-shop/wheel.wgsl').read_bytes())]:
    z.writestr(ZipInfo(n,date_time=(2026,1,1,0,0,0)),b)
print(sha(pkg))