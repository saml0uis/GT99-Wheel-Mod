"""Build the manager-only rim package. No game image is read at package time."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo
import json,struct,sys
wd=Path(sys.argv[1])
obj=(wd/'Rims.obj').read_bytes()
name,_,_,size,off,_,_,reloc,_,_=struct.unpack_from('<8sIIIIIIHHI',obj,20)
assert name==b'.text$mn' and not reloc and 5200<size<=8192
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
# Runtime checks and a wheel-only renderer use native decoded data.
for a,l,to in [(0x121cc3d,6,0),(0x113dbbd,6,96),(0x12d51a2,6,192),
               (0x12d5519,7,320),(0x12d55a7,9,368),(0x122c26c,12,480),
               (0x1313ca5,10,544),(0x11ded8d,11,608),(0x1fd64d5,9,800),
               (0x1ffc351,8,896),(0x1136692,12,1216)]:
    edit(a-0xc00,struct.pack('<Bi',233,pos+4096+to-a-5).ljust(l,b'\x90'))

# Only ClassicData::read uses this particular key. No stock OVF is rewritten.
edit(0x2dce66b-0x1a00,b'gt2-classic-rims')
# Display-only. Use the installed setup for the tile and garage card too.
display=[]
for a,to in [(0x113dff8,2304),(0x12f2ccc,2432)]:
    display.append((a-0xc00,struct.pack('<Bi',233,pos+4096+to-a-5).ljust(6,b'\x90').hex()))
def sha(path):return sha256(path.read_bytes()).hexdigest()
pkg=wd/'Rims-0.9.3.gtmod'
manifest=dict(format='gt99-manager/compatibility-1',id='gt99.manager.rims',version='0.2.0-rc.2',
    target='windows-0.9.3',requires='gt2',capability='gtauto.rims/3',
    original='21b71d34a7c3946bec9318a795dd2dc41867dbc88dd95f6ed786e3b9b989a599',
    events='c5809cd67deecc6734ea6511f76edf4ebd9979dadaba75f7b636dd8ade9c36d7',
    renderer=sha(wd/"rims03.dll"),compiler=sha(wd/'rims.exe'),writes=edits,display=display)
with ZipFile(pkg,'w') as z:
 for n,b in [('manifest.json',json.dumps(manifest,sort_keys=True).encode()),('hooks.bin',code),
             ('wheel.wgsl',(Path(__file__).resolve().parent.parent/'retail-shop/wheel.wgsl').read_bytes())]:
    z.writestr(ZipInfo(n,date_time=(2026,1,1,0,0,0)),b)
print(sha(pkg))