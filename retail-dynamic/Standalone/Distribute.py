"""The wheel repository owns the package. No game image or title data is used here."""
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
from hashlib import sha256
import sys,json
here=Path(__file__).resolve().parent
stage,out=map(Path,sys.argv[1:])
def sha(b):return sha256(b).hexdigest()
payload={"catalog.exe":(stage/"rims.exe").read_bytes(),"rims03.dll":(stage/"rims03.dll").read_bytes(),"profile.gtmod":(stage/"Rims-0.9.3.gtmod").read_bytes(),"manifest.json":(here/"manifest.json").read_bytes(),"README.md":(here/"USAGE.md").read_bytes()}
with ZipFile(stage/'Rims-0.9.3.gtmod') as p:
 assert set(p.namelist())=={'manifest.json','hooks.bin','wheel.wgsl'}
 assert sha(p.read('hooks.bin'))=='1a78adf998c24e23f99ea0ee15a9314cd55308390af64547940708a10106a8d0' and sha(p.read('wheel.wgsl'))=='75f97fa0ca11693843977802d2d9a7fd9d32c73e1fdda68543ab553309b6bb89'
 manifest=json.loads(p.read('manifest.json'))
 assert manifest['renderer']==sha(payload['rims03.dll']) and manifest['compiler']==sha(payload['catalog.exe'])
 assert manifest['version']==json.loads(payload['manifest.json'])['version']
for n in ['CC0-1.0.txt','Rim-dependencies.txt','Rust-library.html']:
 payload['Notices/'+n]=(here/'Notices'/n).read_bytes()
file=out/'GT99-Rims-0.2.0-rc.1.gtmod'
with ZipFile(file,'x') as z:
 for n,b in sorted(payload.items()):
  z.writestr(ZipInfo(n),b,compress_type=ZIP_DEFLATED,compresslevel=9)
with ZipFile(file) as z:
 assert z.testzip() is None and len(z.namelist())==len(payload)
 for n,v in payload.items():assert z.read(n)==v
digest=sha(file.read_bytes())
file.with_suffix('.gtmod.sha256').write_bytes((digest+'  '+file.name+'\n').encode())
print(file.name,file.stat().st_size,digest)
print("Compatibility profile",sha(payload['profile.gtmod']))
