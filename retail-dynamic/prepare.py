"""Build the dynamic adapter and a donor-only catalogue compiler."""
from pathlib import Path
import subprocess,sys
here=Path(__file__).resolve().parent
wd=Path(sys.argv[1]).resolve()
base=here.parent/'retail-rims'
prior=here.parent/'retail-imported'
subprocess.run([sys.executable,'-B',base/'prepare.py',wd],check=True)
def read(p):return p.read_text(encoding='utf8')
def emit(file,s):(wd/file).write_text(s,encoding='utf8')
s=read(wd/'stage.rs')
s=s[:s.index('    let mut changes')] +s[s.index('    assert!(normal.len()'):]
s=s[:s.index('    changes.insert(wk.clone()')]+'    finish(root,out,&host,&wk,&dbk,&pics,classic);\n    addresses\n}\n'+s[s.index('pub fn original'):]
s=s[:s.index('        if !label.starts_with("view/")')]+s[s.index('        db.wheel.push(DbWheel {',s.index('        if !label.starts_with("view/")')):]
helpers=s[:s.index('fn volume(')]
runtime=helpers+read(prior/'import.rs')+read(here/'runtime.rs')+read(here/'tyres.rs')+read(here/'detail.rs')
# Never copy a paint texture to create a small procedural carrier.
runtime=runtime.replace('ht.textures[0].clone()','blank()').replace('layer(original.clone(),','layer(blank(),')
i=runtime.index('fn lining(')
j=runtime.index('// Windows 0.9.3 only.')
guarded=runtime[i:j]
for signature in ('fn lining(', 'fn template(', 'fn imported('):
    k=guarded.index('{',guarded.index(signature))
    guarded=guarded[:k]+' -> Option<()> '+guarded[k:]
guarded=guarded.replace('.unwrap()', '?').replace('lining(hc, ht);','lining(hc, ht)?;').replace('panic!("not GT4")','return None')
guarded=guarded.replace('assert_eq!','same!').replace('assert!','require!')
guarded=guarded.replace('\n}', '\n    Some(())\n}')
runtime=runtime[:i]+'''
macro_rules! require {($cond:expr $(,)?)=>{ if !$cond {return None} }}
macro_rules! same {($a:expr,$b:expr $(,$message:literal)? $(,)?)=>{require!($a==$b)}}
'''+guarded+runtime[j:]
emit('render.rs',runtime+'\nfn blank()->Texture{Texture{name:String::new(),width:0,height:0,mips:false,pixels:Pixels::Rgba8(vec![])}}\n')
emit('stage.rs',s[:s.index('fn points(')]+s[s.index('fn pixel('):s.index('fn texel(')]+s[s.index('fn volume('):]+read(here/'faces.rs'))
c=read(wd/'compiler.rs')
def replace_span(s,start,stop,new):
    i=s.index(start)
    return s[:i]+new+s[s.index(stop,i):]
c=replace_span(c,' let mut output=flate2::',' let jobs:Vec',' let mut output=Writer::new(file);\n')
c=replace_span(c,'    for chunk in [record,bytes]','    count+=1;','    output.record(record,&bytes);\n')
c=replace_span(c,' output.write_all(&0u32',' println!("GT{title}: prepared',' output.finish();\n')
c=replace_span(c,'fn unpack(file:', '  let digest=if t<3',read(here/'blocks.rs'))
c=replace_span(c,' let mut bank=BTreeMap::new();',' fs::write(out.join("list.dat")','''
 let mut n=0;
 let mut files=BTreeMap::new();
 for v in &args[4..]{
   let file=Path::new(v).file_name().unwrap().to_str().unwrap();
   files.insert(file.as_bytes()[2]-b'0',file.to_string());
 }
 let mut records=BTreeMap::new();
 for (i,r) in data.iter().enumerate().filter(|(_,r)|r.title>0 && !r.mesh.is_empty()){
    let at=16+(i-1)*512;
    if r.title>=3{table[at+505]=1;n+=1;}
    let key=cardb::wheels::key_of(ids[i-1]).unwrap().to_string();
    records.insert(key,(r.title,serde_json::from_slice::<Vec<Block>>(&r.mesh).unwrap()));
 }
 let mut zip=flate2::write::ZlibEncoder::new(fs::File::create_new(out.join("renderer/index.bin")).unwrap(),flate2::Compression::fast());
 serde_json::to_writer(&mut zip,&(files,records)).unwrap();zip.finish().unwrap().sync_all().unwrap();
 println!("{real} designs, {n} in 3D");
''')
emit('compiler.rs',c)
a=read(wd/'Rims.asm').rstrip()
a=replace_span(a,' mov eax,[rdi+20484]', 'db (3728 -',' jmp retainBase\n')
a=a[:a.index('copyRim:')]+'end'

assert a.endswith('end')
extra=read(prior/'Extra.asm')
extra=extra.replace('; The caller supplies a separate table of checked imported car ids.','; Compatibility is checked on the current record by the renderer.')
extra=extra[:extra.index('padTo 192')]+extra[extra.index('padTo 192'):extra.index('padTo 320')].replace('call permits','call canPay')+extra[extra.index('padTo 320'):]
merged=extra[:extra.index('padTo 704')]+read(here/'Dynamic.asm').replace('; KEEP_SETUP',extra[extra.index('padTo 1216'):])
emit('Rims.asm',a[:-3].replace('stateBase equ wheelBase + 01000h','stateBase equ wheelBase + 02000h').replace('labelBase equ wheelBase + 02000h','labelBase equ wheelBase + 03000h')+merged+'\nend\n')

# Share the exact address function and title decoders with the shop. The
# renderer reads only the selected record. No independent wheel bank is built.
def span(a,b): return c[c.index(a):c.index(b,c.index(a))]
shared='\nmod facts;\nuse facts::{envelope,signature};\nuse ovol::models::records::origin::Origin;\n'
shared+=span('#[derive(Clone, Debug)]\npub struct Entry','// Cache metadata')
shared+=span('fn load_set(', '// Compile only validated')
shared+=span('fn hex(b:', 'fn extract(')+span('fn address(', 'fn integer(')
shared=shared.replace('["wheel", "car-files", "car-lod"]','["wheel", "car-files", "car-lod", "menu"]')
shared=shared.replace('if path.starts_with("wheel/")','if path.starts_with("wheel/") || path.starts_with("menu/wheel/")')
emit('render.rs',read(wd/'render.rs')+shared)
