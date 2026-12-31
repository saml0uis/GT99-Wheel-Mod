"""Apply Gate 2 to a clean isolated Gate 1 snapshot."""
from pathlib import Path
import json
here = Path(__file__).resolve().parent

def stage(src, base=None):
    base = base or src
    changes = {}
    for file, edits in json.loads((here/'edits.json').read_text(encoding='utf8')).items():
        text = (base/file).read_text(encoding='utf8')
        for old,new,count in edits:
            if text.count(old)!=count:
                raise ValueError((file,old,text.count(old)))
            text = text.replace(old,new)
        changes[src/file] = text
    for path, text in changes.items():
        if not path.is_file() or path.read_text(encoding='utf8') != text:
            path.write_text(text,encoding='utf8')
    for target in ('systems/game/src/garage/owner.rs','systems/menu/src/gtauto/order.rs'):
        data = (here/Path(target).name).read_bytes()
        if not (src/target).is_file() or (src/target).read_bytes()!=data:
            (src/target).write_bytes(data)
