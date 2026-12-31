"""Maintain the append-only, digest-only rim number registry. No artwork, names or game data are stored."""
import hashlib,json,zlib,struct,sys
from pathlib import Path
def h(data):return hashlib.sha256(data).hexdigest()
def signatures(path):
 b=zlib.decompress(path.read_bytes())
 offset=0
 while True:
  n=struct.unpack_from('<I',b,offset)[0]
  offset+=4
  if not n:break
  t,kind,maker,label,code,key=json.loads(b[offset:offset+n]);offset+=n
  n=struct.unpack_from('<I',b,offset)[0];offset+=4
  pid=f"{t}/{maker}/{h(b[offset:offset+9216])}" if t<3 else '/'.join(key.split('/')[:4])
  offset+=n
  yield key,h(pid.encode())
if __name__=='__main__':
 out=Path(__file__).with_name('numbers.txt')
 values=dict(item for name in sys.argv[2:] for item in signatures(Path(name)))
 ids=out.read_text().splitlines() if out.exists() else [values[x] for x in json.loads(Path(sys.argv[1]).read_text())['keys']]
 assert len(ids)==len(set(ids))
 ids+=sorted(set(values.values())-set(ids))
 print(len(ids),'stable rim addresses')
 out.write_bytes(('\n'.join(ids)+'\n').encode())