
use std::path::{Path,PathBuf};
use std::fs;
use serde_json::{Value,json};
use std::io::Read;

fn hex(b:&[u8])->String{ sha256(b).iter().map(|v|format!("{v:02x}")).collect() }
fn portable(k:&str)->String{hex(k.split('/').take(4).collect::<Vec<_>>().join("/").as_bytes())}

fn extract(lib:&Library,e:&Entry)->Res<Vec<u8>> {
 let (car,tex)=load_set(lib,e)?;
 let mut face=plate(e,&car,&tex)?;
 assert_eq!(face.len(),9216);
 if e.title>=3 {
   for corner in 0..4 {
     let (buf,n,_,_)=packet(&car,&tex,e.title,corner)?;
     let len=12288+n*8;
     face.extend_from_slice(&(len as u32).to_le_bytes());
     face.extend_from_slice(&buf[..len]);
   }
 }
 Ok(face)
}
fn compile_source(content:&Path,title:usize,file:&Path) {
 let now=std::time::Instant::now();
 let lib=scan(title,content);
 let mut output=flate2::write::ZlibEncoder::new(fs::File::create_new(file).unwrap(),flate2::Compression::fast());
 let jobs:Vec<_>=lib.rows.iter().filter(|e|e.kind!="Picture").collect();
 let mut count=0;
 for (n,batch) in jobs.chunks(64).enumerate(){
   let done=std::thread::scope(|s|{
    let pool:Vec<_>=batch.chunks(8).map(|sl|s.spawn(||sl.iter().map(|&e|{
      let rec=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||extract(&lib,e))).ok().and_then(Result::ok);
      (e,rec)
    }).collect::<Vec<_>>())).collect();
    pool.into_iter().flat_map(|h|h.join().unwrap()).collect::<Vec<_>>()
   });
   for (e,bytes) in done{
    let Some(bytes)=bytes else {continue};
    if e.maker.is_empty()||e.maker=="Unknown OEM"{continue}
    let record=serde_json::to_vec(&(e.title,e.kind,e.maker.as_str(),e.label.as_str(),e.code.as_str(),e.key.as_str())).unwrap();
    for chunk in [record,bytes]{output.write_all(&(chunk.len() as u32).to_le_bytes()).unwrap();output.write_all(&chunk).unwrap();}
    count+=1;
   }
   println!("GT{title}: checked {} / {} rim designs",((n+1)*64).min(jobs.len()),jobs.len());
 }
 output.write_all(&0u32.to_le_bytes()).unwrap();
 output.finish().unwrap().sync_all().unwrap();
 println!("GT{title}: prepared {count} in {:.2}s",now.elapsed().as_secs_f32());
}
fn main(){
 let args:Vec<_>=std::env::args_os().collect();
 if args[1]=="compile"{
  let t=args[3].to_str().unwrap().parse::<usize>().unwrap();assert!((1..=4).contains(&t));
  compile_source(Path::new(&args[2]),t,Path::new(&args[4]));
 }else{assemble(&args);}
}

mod stage;
use std::collections::BTreeSet;
struct Rim { key:String, name:String, maker:String, family:String, id:String, title:usize,face:Vec<u8>,mesh:Vec<u8> }
impl Rim{
 fn blank()->Self{Self{key:String::new(),name:String::new(),maker:String::new(),family:String::new(),id:String::new(),title:0,face:Vec::new(),mesh:Vec::new()}}
 fn initial(&self)->String{
 let n=self.name.trim().to_uppercase();
 let p=self.maker.to_uppercase()+" ";
 let c=n.strip_prefix(&p).unwrap_or(&n).trim_start_matches('_').chars().next().unwrap_or('#');
 if c.is_ascii_uppercase(){c.to_string()}else{"#".into()}
 }
}
fn address(slot:usize)->u32{
 assert!(slot<11880);
 0x80000000|(((slot as u32/12)+10)<<16)|(98+(slot as u32%12)*2)
}
fn integer(b:&[u8])->usize{u32::from_le_bytes(b[..4].try_into().unwrap())as usize}
fn word(v:usize)->[u8;4]{u32::try_from(v).unwrap().to_le_bytes()}
fn put(v:&mut[u8],off:usize,num:usize){v[off..off+4].copy_from_slice(&word(num))}
fn fixed(v:&mut[u8],at:usize,n:usize,s:&str){
 let mut b=s.len().min(n);while !s.is_char_boundary(b){b-=1;}
 put(v,at,b);v[at+4..at+4+b].copy_from_slice(&s.as_bytes()[..b]);
}
fn unpack(file:&Path,seq:&BTreeMap<&str,usize>,slots:&mut[Option<Rim>],title:usize){
 let mut stream=flate2::read::ZlibDecoder::new(std::io::BufReader::new(fs::File::open(file).unwrap()));
 let mut next=|limit:usize|{
   let mut n=[0;4];stream.read_exact(&mut n).unwrap();let n=integer(&n); assert!(n<=limit);
   let mut b=vec![0;n];stream.read_exact(&mut b).unwrap();b
 };
 let mut held=0;
 for _ in 0..16000{
  let buf=next(8192);if buf.is_empty(){break;}
  let (t,kind,maker,name,id,key):(usize,String,String,String,String,String)=serde_json::from_slice(&buf).unwrap();
  assert_eq!(t,title);
  let mut face=next(9216+20484*4);let mesh=face.split_off(9216);
  let digest=if t<3{hex(format!("{t}/{maker}/{}",hex(&face)).as_bytes())}else{portable(&key)};
  let Some(&slot)=seq.get(digest.as_str())else{held+=1;continue};
  if slots[slot].is_some(){continue}
  let stock=kind=="Stock";
  let m=if stock{maker.replace("-"," ").split_whitespace().map(|w|{let mut p=w.chars();format!("{}{}",p.next().unwrap().to_uppercase(),p.as_str().to_lowercase())}).collect::<Vec<_>>().join(" ")}else{format!("Code {}",maker.to_uppercase())};
  assert!(!m.is_empty() && m.len()<54 && key.starts_with(&format!("retail2/{t}/")));
  slots[slot]=Some(Rim{title:t,key,face,mesh,id,name,maker:m,family:if stock{"OEM".into()}else{"Model".into()}});
 }
 println!("GT{title}: {} compatible designs, {held} without a portable number",slots.iter().flatten().filter(|r|r.title==title).count());
}
#[derive(Default)]
struct View { t:usize, caption:String,back:usize,maker:usize,letter:usize,items:Vec<(usize,usize)> }
fn list(views:&mut Vec<View>,t:usize,back:usize,caption:&str,ids:&[usize])->usize{
 let index=views.len();
 views.push(View{t,back,caption:caption.to_owned(),items:ids.iter().map(|&x|(x,0)).collect(),..View::default()});index
}
fn letters(views:&mut Vec<View>,t:usize,back:usize,items:&[usize],data:&[&Rim],dirs:&BTreeMap<String,usize>)->usize{
 let mut groups=BTreeMap::<String,Vec<usize>>::new();
 for &i in items{groups.entry(data[i].initial()).or_default().push(i)}
 let view=list(views,t,back,"Model initial    /    Select",&[]);
 for (letter,g) in groups{
   let dst=list(views,t,back,&format!("Find / {letter}"),&g);
   views[view].items.push((dirs[&letter],dst));
 }
 view
}
fn assemble(args:&[std::ffi::OsString]){
 let root=Path::new(&args[2]);let out=Path::new(&args[3]);
 let seq=include_str!("numbers.txt").lines().enumerate().map(|(i,s)|(s,i)).collect::<BTreeMap<_,_>>();
 let mut slots=(0..seq.len()).map(|_|None).collect::<Vec<_>>();
 for v in &args[4..]{
   let path=Path::new(v);
   let title=path.file_name().unwrap().to_string_lossy().as_bytes()[2]-b'0';
   unpack(path,&seq,&mut slots,title as usize);
 }
 let real=slots.iter().flatten().count()+180;
 let mut options=BTreeMap::<String,(String,String)>::new();
 for (key,label,sub) in [("oem","OEM","All donor cars"),("sets","Sets","Independent rim designs"),("shop","Shop","Native GT2 shop")]{options.insert(key.into(),(label.into(),sub.into()));}
 for ch in "#ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars(){options.insert(ch.to_string(),(ch.to_string(),format!("Find / {ch}")));}
 let blank=Rim::blank();
 let native=cardb::wheels::sold(&stage::original(root)).into_iter().map(|w|{
    let k=cardb::wheels::key_of(w.id).unwrap();
    Rim{title:2,name:k.to_string().to_uppercase(),maker:format!("Native {}",k.maker.to_uppercase()),family:"GT2 shop".into(),..Rim::blank()}
 }).collect::<Vec<_>>();
 assert_eq!(native.len(),180);
 for r in native.iter().chain(slots.iter().flatten()){
   let id=format!("GT{} / {}",r.title,r.maker);
   options.insert(id.clone(),(r.maker.replace("Native ","Shop "),id));
 }
 let mut dirs=BTreeMap::new();
 for (k,(label,sub)) in options{
   let idx=real+1+dirs.len();dirs.insert(k.clone(),idx);
   slots.push(Some(Rim{key:format!("view/{k}"),name:label,id:sub,maker:"Index".into(),..Rim::blank()}))
 }
 let ids=stage::stage(root,out,&slots);
 let data=std::iter::once(&blank).chain(native.iter()).chain(slots.iter().flatten()).collect::<Vec<_>>();
 assert_eq!(data.len(),ids.len()+1);
 let mut views=vec![View::default()];
 let mut tops=vec![];
 let mut games=Vec::<String>::new();
 for title in 0..=4{
    let g=(1..=real).filter(|&i|title==0||data[i].title==title).collect::<Vec<_>>();
    if g.is_empty(){continue}
    let t=tops.len();games.push(if title==0{"ALL".to_string()}else{format!("GT{title}")});
    let top=list(&mut views,t,0,"",&g);tops.push(top);
    if title==0{views[top].items.insert(0,(0,0));}
    let menu=list(&mut views,t,top,"Source or maker",&[]);
    views[top].maker=menu;
    let mut by=BTreeMap::<(usize,bool,String),Vec<usize>>::new();
    for &i in &g{
        let r=data[i];
        let cat=match r.family.as_str(){"OEM"=>"oem","Model"=>"sets",_=>"shop"};
        by.entry((0,false,cat.into())).or_default().push(i);
        by.entry((r.title,r.maker.starts_with("Code "),format!("GT{} / {}",r.title,r.maker))).or_default().push(i);
    }
    for ((_,_,k),members) in by{
        let cmd=dirs[&k];
        let dst=list(&mut views,t,top,&data[cmd].id,&members);
        let x=letters(&mut views,t,dst,&members,&data,&dirs);views[dst].letter=x;
        views[menu].items.push((cmd,dst))
    }
    let x=letters(&mut views,t,top,&g,&data,&dirs);views[top].letter=x;
 }
 let mut table=vec![0u8;16+ids.len()*512];
 put(&mut table,0,ids.len());put(&mut table,8,ids[real]as usize);put(&mut table,12,ids.len()+1);
 for i in 1..data.len(){
    let at=16+(i-1)*512;put(&mut table,at,ids[i-1]as usize);
    table[at+504]=u8::from(i<=real);
    if i<=180{continue}
    let r=data[i];
    let fields=if i<=real{[format!("GT{} / {}",r.title,r.maker),r.name.clone(),format!("{} / {}",r.family,r.id),String::new()]}else{[r.maker.clone(),r.name.clone(),r.id.clone(),"A / Cross to filter".into()]};
    for (j,f) in fields.iter().enumerate(){fixed(&mut table,at+4+j*124,120,f)}
 }
 let mut pos=table.len();
 let mut offsets=vec![0usize];
 for view in &views[1..]{assert!(!view.items.is_empty());offsets.push(pos);pos+=128+8*view.items.len();}
 table.resize(pos,0);put(&mut table,4,offsets[tops[0]]);
 for (i,v) in views.iter().enumerate().skip(1){
    let at=offsets[i];let t=v.t;let top=&views[tops[t]];
    let prev=tops[(t+tops.len()-1)%tops.len()];let right=tops[(t+1)%tops.len()];
    let letter=if v.letter==0{top.letter}else{v.letter};
    for (j,n) in [v.items.len(),offsets[prev],offsets[right],offsets[top.maker],offsets[letter],offsets[v.back]].into_iter().enumerate(){put(&mut table,at+4*j,n)}
    let title=games.iter().enumerate().map(|(j,s)|if t==j{format!("[{s}]")}else{s.clone()}).collect::<Vec<_>>().join("  ");
    put(&mut table,at+24,title.len());table[at+32..at+32+title.len()].copy_from_slice(title.as_bytes());
    let cap=v.caption.to_uppercase();assert!(cap.len()<=64);put(&mut table,at+28,cap.len());table[at+64..at+64+cap.len()].copy_from_slice(cap.as_bytes());
    for (j,&(row,target)) in v.items.iter().enumerate(){put(&mut table,at+128+j*8,row);put(&mut table,at+132+j*8,offsets[target])}
 }
 let mut bank=BTreeMap::new();let mut n=0;
 for (i,r) in data.iter().enumerate().filter(|(_,r)|r.title>=3){
    let at=16+(i-1)*512;
    let base=table.len();put(&mut table,at+508,base);table[at+505]=1;
    table.resize(base+48,0);
    let mut b=r.mesh.as_slice();
    for c in 0..4{
      let len=integer(b);let packet=&b[4..4+len];b=&b[4+len..];
      assert!((12288+24*8..=12288+1023*8).contains(&len)&&(len-12288)%24==0);
      for (j,block) in [&packet[..12288],&packet[12288..]].into_iter().enumerate(){
        let ptr=*bank.entry(sha256(block)).or_insert_with(||{let p=table.len();table.extend_from_slice(block);p});
        put(&mut table,base+12*c+j*4,ptr);
      }
      put(&mut table,base+12*c+8,(len-12288)/8);
    }
    assert!(b.is_empty());n+=1;
 }
 println!("{real} designs, {n} in 3D, {} geometry bytes",table.len()-pos);
 fs::write(out.join("list.dat"),table).unwrap();
}
