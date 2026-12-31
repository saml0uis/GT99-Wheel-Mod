"""Disposable build metadata. Fail closed on stale bank or changed install."""
from pathlib import Path
import hashlib,json,os,subprocess

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def snapshot(content):
    facts={}
    for title in ("gt1","gt2","gt3","gt4"):
        volume=content/title/title
        index=(volume/"index.ovi").read_bytes()
        prefix=hashlib.sha256(index+b"retail-meta-v3-bulk").digest()
        recorded=json.loads(Path("retail-oem-"+title+".json").read_bytes())[0]
        if bytes(recorded)!=prefix:
            raise ValueError("Install index changed for "+title+". Rebuild the local faces.")
        stat=hashlib.sha256()
        for f in sorted(volume.rglob("*.ovf")):
            s=f.stat()
            stat.update(json.dumps([f.relative_to(volume).as_posix(),s.st_size,s.st_mtime_ns]).encode())
        facts[title]=[prefix.hex(),stat.hexdigest()]
    for local in ("first.json","first.dat","faces.dat","registry.json"):
        facts[local]=sha(Path(local))
    return facts

def seal(content):
    Path("views-cache.json").write_text(json.dumps(snapshot(content),indent=2))

def verify(content):
    if snapshot(content)!=json.loads(Path("views-cache.json").read_bytes()):
        raise ValueError("Local wheel inputs changed. Rebuild the index before capturing.")

if __name__=="__main__":
    if not Path("WHEEL-LAB").is_file():
        raise ValueError("Disposable build only")
    root=Path(os.environ["WHEEL_CONTENT"]).resolve()
    for args in [["--first"],["--later"]]:
        subprocess.run([Path.cwd()/"plates.exe",*args],check=True)
    seal(root)
