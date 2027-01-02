"""Wrap a .gtmod unchanged, with its checksum, in a deterministic download ZIP."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_STORED
import sys

def sign(path):
    text = sha256(path.read_bytes()).hexdigest()+'  '+path.name+'\n'
    path.with_suffix(path.suffix+'.sha256').write_bytes(text.encode('ascii'))

if __name__=='__main__':
    source=Path(sys.argv[1])
    if source.suffix!='.gtmod' or not source.is_file():raise SystemExit('Choose a built .gtmod')
    out=source.with_suffix('.zip')
    if out.exists():raise FileExistsError(out)
    with ZipFile(source) as package:assert package.testzip() is None
    sign(source)
    with ZipFile(out,'x') as z:
        for p in [source,source.with_suffix('.gtmod.sha256')]:
            z.writestr(ZipInfo(p.name),p.read_bytes(),compress_type=ZIP_STORED)
    sign(out)
    print(out)
