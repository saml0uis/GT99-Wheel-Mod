from pathlib import Path
import os,hashlib,re,sys
root=Path(os.environ['CARGO_HOME'])/'registry'
lock=(Path(sys.argv[1])/'Cargo.lock').read_text(encoding='utf8')
names=set(tuple(line.split()[:2])for line in Path('deptree.txt').read_text(encoding='utf-8-sig').splitlines() if len(line.split())>=2 and ':\\' not in line)
seen={}
for name,v in sorted(names):
 id=name+'-'+v[1:]
 folder=next((root/'src').glob('index.crates.io-*/'+id))
 arch=root/'cache'/folder.parent.name/(id+'.crate')
 h=hashlib.sha256(arch.read_bytes()).hexdigest()
 assert h in lock,id
 files=[x for x in sorted(folder.iterdir())if x.is_file() and x.name.upper().startswith(('LICENSE','LICENCE','NOTICE','COPY'))]
 if name=='zstd-sys':files.append(folder/'zstd/LICENSE')
 assert files, id
 for f in files:seen.setdefault(f.read_text(encoding='utf8').strip(),[]).append(id+'/'+f.name)
Path('Rim-dependencies.txt').write_text('Rim compiler dependencies. OpenGTLegacy local components are CC0. Rust standard library and manager notices accompany this file.\n'+'\n'.join('\n'.join(v)+'\n'+k+'\n' for k,v in seen.items()),encoding='utf8')
print(len(names),len(seen))