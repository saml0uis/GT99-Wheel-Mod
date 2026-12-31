"""Compose the private.2 compiler from the pinned GT2 and title converters."""
from pathlib import Path
import subprocess,sys
here=Path(__file__).resolve().parent
base=here.parent/'retail-rims'
wd=Path(sys.argv[1]).resolve()
subprocess.run([sys.executable,'-B',base/'prepare.py',wd],check=True)
def read(p):return p.read_text(encoding='utf8')
def write(name,s):(wd/name).write_text(s,encoding='utf8')
s=read(wd/'stage.rs')
s=s[:s.index('    let mut changes')] +s[s.index('    assert!(normal.len()'):]
s=s[:s.index('    changes.insert(wk.clone()')]+'    finish(root,out,&host,&wk,&dbk,&pics,classic);\n    addresses\n}\n'+s[s.index('pub fn original'):]
write('stage.rs',s+read(here/'import.rs')+read(here/'volumes.rs'))
a=read(wd/'Rims.asm').rstrip()
assert a.endswith('end')
write('Rims.asm',a[:-3].replace('stateBase equ wheelBase + 01000h','stateBase equ wheelBase + 02000h').replace('labelBase equ wheelBase + 02000h','labelBase equ wheelBase + 03000h')+read(here/'Extra.asm')+'\nend\n')
