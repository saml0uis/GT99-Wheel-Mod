"""Private mechanical test archive only. Inputs are prebuilt, verified local code and notices."""
from pathlib import Path
import json,hashlib,sys,zipfile,shutil
manager,review=(Path(x).resolve() for x in sys.argv[1:])
docs=review/'Documentation'
import os,runpy
os.chdir(manager)
docs.mkdir()
shutil.copyfile(manager/'Guide.md',docs/'Guide.md')
runpy.run_path(str(manager/'Package.py'))['notices'](docs/'Notices')
shutil.copyfile(Path(__file__).with_name('Preview.md'),review/'README.md')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
with zipfile.ZipFile(review/'support/Rims-0.9.3.gtmod') as z:
 assert sorted(z.namelist())==['hooks.bin','manifest.json','wheel.wgsl']
 assert json.loads(z.read('manifest.json'))['renderer']==sha(review/'support/rims03.dll')
 assert json.loads(z.read('manifest.json'))['compiler']==sha(review/'support/rims.exe')
assert sha(review/'support/Events-0.9.3.gtmod')=='680752bb3c73b155f2f4830a51ee1c15388f9314b921c2e6dedb015464b6c721'
extra=docs/'Notices/Rim-dependencies.txt'
extra.write_text((review.parent/'Rim-dependencies.txt').read_text(encoding='utf8'),encoding='utf8')
notice=docs/'Provenance.md'
notice.write_text('Private addendum. The reviewed Rims package contains manager-only shop code, shader and a versioned manifest. The paired Windows DLL builds wheel draw data from the current records at runtime. The local compiler uses the OpenGTLegacy title converters and numbered design digests. It contains no artwork, game image or careers. The following describes the base manager.\n\n'+(manager/'Provenance.md').read_text(encoding='utf8'),encoding='utf8')
files={p.relative_to(review).as_posix():p for p in review.rglob('*') if p.is_file() and p!=docs/'Manifest.json'}
expected={'GT99 Mod Manager.exe','README.md','support/rims.exe','support/rims03.dll','support/gt99-compat.exe','support/Rims-0.9.3.gtmod',
          'support/Events-0.9.3.gtmod','support/measurements.zst','Documentation/Guide.md','Documentation/Provenance.md'}
expected.update('Documentation/Notices/'+n for n in ('Dependencies.txt','Rim-dependencies.txt','Rust-library.html','CC0-1.0.txt'))
for p in (manager/'Samples').rglob('*.yaml'):
 name=p.relative_to(manager).as_posix()
 assert sha(files[name])==sha(p),name
 expected.add(name)
assert set(files)==expected,set(files)^expected
assert sha(files['support/measurements.zst'])=='08d924ef487e003f9fe36ae4c3ea368b9658a4d822829e488991fe9c811bd235'
manifest=docs/'Manifest.json'
manifest.write_text(json.dumps({'version':'0.2.0-private.4','files':{n:[p.stat().st_size,sha(p)]for n,p in sorted(files.items())}},indent=1))
files["Documentation/Manifest.json"]=manifest
dest=review.parent/'GT99-Mod-Manager-Rims-0.2.0-private.4-win64.zip'
with zipfile.ZipFile(dest,'x') as z:
 for name,file in sorted(files.items()):
  z.writestr(zipfile.ZipInfo('GT99 Mod Manager/'+name,(2026,1,1,0,0,0)),file.read_bytes(),compress_type=zipfile.ZIP_DEFLATED,compresslevel=9)
with zipfile.ZipFile(dest) as z:assert z.testzip() is None
print(dest,sha(dest),dest.stat().st_size,sum(p.stat().st_size for p in files.values()))
dest.with_suffix('.zip.sha256').write_text(sha(dest)+'  '+dest.name+'\n')