"""Maintainer glue. Assemble the reviewed existing converters without user tooling."""
from pathlib import Path
import sys
here=Path(__file__).resolve().parent
out=Path(sys.argv[1]).resolve()
out.mkdir(exist_ok=True)
old=here.parent/'retail-shop'
views=here.parent/'retail-views'
def emit(name,text):
    (out/name).write_text(text,encoding='utf8')
def change(text,pairs):
    for a,b in pairs:
        assert text.count(a)==1,a
        text=text.replace(a,b)
    return text
def src(path):return path.read_text(encoding='utf8')
forms=src(old/'forms.rs').split('fn main()')[0]
plates=src(views/'plates.rs')
forms+=plates[plates.index('fn plate('):plates.index('fn main()')]
forms=change(forms,[('../retail-views/facts.rs','facts.rs'),
('fn plate(lib: &Library, e: &Entry) -> Res<Vec<u8>> {\n    let (c, t) = load_set(lib, e)?;', 'fn plate(e:&Entry,c:&Car,t:&TexSet)->Res<Vec<u8>> {'),
('fn scan() -> Library {','fn scan(title:usize, root:&std::path::Path) -> Library {'),
('for title in 1..=4 {','for title in title..=title {'),
('if (title == 1) != std::env::args().any(|a| a == "--first") {','if false {'),
('let path = cache_path(v, title);','let path = None;')])
forms=forms[:forms.index('    let root = std::env::var_os')] + forms[forms.index('    let mut lib = Library'):]
emit('facts.rs',src(views/'facts.rs'))
emit('compiler.rs',forms+src(here/'compiler.rs'))

stage=src(old/'stage.rs')
stage=change(stage,[('fn main() {','pub fn stage(root:&Path,out:&Path, slots:&[Option<super::Rim>])->Vec<u32> {'),
 ('let root = std::env::current_dir().unwrap();',''),
 ('let out = root.join("work");',''),
 ('assert!(out.join("WHEEL-LAB").is_file() && root.join("WHEEL-LAB").is_file());',''),
 ('game/content/gt2/gt2','content/gt2/gt2'),
 ('if std::env::args().any(|a| a == "--carriers") {','{'),
 ('std::fs::write("carriers.txt", active.join("\\n")).unwrap();','assert!(!active.is_empty());'),
 ('let px = faces.get(label).unwrap();','let px=&rim.face;'),
 ('println!("slot {slot} {addr}");',''),
 ('for w in after {','let addresses=after.iter().map(|w|w.id).collect::<Vec<_>>();for w in after {'),
 ('println!("address {} {}", w.id, cardb::wheels::key_of(w.id).unwrap());','let _=w;'),
 ('assert!(*path == "base.ovf" || *path == "classic.ovf" || path.starts_with("cars/"));','assert!(path.starts_with("cars/")|| *path=="base.ovf" || *path=="classic.ovf");')])
stage=stage[:stage.index('    // Only stage design keys')]+"""
    assert!(normal.len()==1 && stock.len()==180);
    let mut live=stock.len();
    for (slot,rim) in slots.iter().enumerate(){
        let addr=super::address(slot);
        assert!(addr>last && addr & 0x1f00==0 && db.wheel.len()<65535);
        let Some(rim)=rim else{
            db.wheel.push(DbWheel{id:0,..spacing});
            continue;
        };
        let label=&rim.key;
"""+stage[stage.index('        let code = cardb::wheels::key_of(addr)'):]
emit("stage.rs",stage.rstrip()[:-1]+'    addresses\n}\n')
# Fixed-size corner records are replaced with a pair of separately deduplicated
# pixel and vertex slices. The destination's remaining vertex cells start empty.
asm=change(src(old/'Shop.asm'),[("03673000h","037e3000h"),(""" mov esi,[rsi+rax*4]
 add rsi,r10
 mov ecx,2560
 rep movsq
 jmp retainBase""",""" jmp copyRim"""),("go 018400c1h\nend","""go 018400c1h
copyRim:
 ; Table contains four pixel/geometry/count triples.
 lea rax,[rax+rax*2]
 mov r11,rsi
 mov ecx,[r11+rax*4+8]
 cmp ecx,1023
 ja retainBase
 mov esi,[r11+rax*4]
 add rsi,r10
 mov ecx,1536
 rep movsq
 mov esi,[r11+rax*4+4]
 add rsi,r10
 mov ecx,[r11+rax*4+8]
 rep movsq
 jmp retainBase
end""")])
emit("Rims.asm",asm)

emit("numbers.txt",src(here/'numbers.txt'))
with (out/'stage.rs').open('a') as f:
    f.write("""
pub fn original(root:&Path) -> ovol::models::records::gt2_rows::CarRows {
    volume(&root.join("content/gt2/gt2")).read_record::<Gt2Classic>(&key(CARS_ID,Kind::Gt2Classic)).unwrap().unwrap().cars.unwrap()
}
""")
