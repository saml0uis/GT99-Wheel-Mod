// Windows 0.9.3 only. Compile with the same OVol model library and Rust layout
// as the decoded records, never an opaque/cross-version plug-in ABI.
use std::sync::{OnceLock,Mutex};
use std::time::Instant;
use std::io::{Read,Seek,SeekFrom};
use ovol::io::Ovol;
const _:()={
    assert!(size_of::<Car>()==0xd80 && std::mem::offset_of!(Car,id)==0x948);
    assert!(std::mem::offset_of!(Car,visual)==0x820 && std::mem::offset_of!(Car,draw)==0xab0);
    assert!(size_of::<TexSet>()==24 && size_of::<Texture>()==96 && size_of::<Mesh>()==232);
};
fn root()-> &'static Path {
    static ROOT:OnceLock<PathBuf>=OnceLock::new();
    ROOT.get_or_init(||std::env::current_exe().unwrap().parent().unwrap().to_owned())
}
fn title(s:&str)->Option<&str>{
    let (t,_)=s.split_once('-')?;
    matches!(t,"gt1"|"gt2"|"gt3"|"gt4").then_some(t)
}
fn fit_set(c:&mut Car,t:&mut TexSet)->Option<()>{
    require!(c.visual.wheels.len()==4 && !t.textures.is_empty());
    let mut corners=0u8;
    for w in &c.visual.wheels { require!(w.place<4);corners|=1<<w.place; }
    same!(corners,15);
    if c.id.starts_with("gt2-"){template(c,t)}
    else{
        if c.id.starts_with("gt1-"){require!(c.spec.body.mass_kg.is_some())}
        imported(c,t)
    }
}
// Only the requested car is read on a cold compatibility query. No recipient
// binaries or dimensions survive the query. Purchase repeats the stamp check.
fn eligible(id:&str)->bool{
    let Some(title)=title(id) else{return false};
    if title=="gt2" && cardb::ids::CarId::from_code(&id[4..]).is_none(){return false}
    let dir=root().join("content").join(title);
    let stamp=Ovol::stamp(&dir);
    static CHECKS:OnceLock<Mutex<BTreeMap<String,(String,bool)>>>=OnceLock::new();
    let checks=CHECKS.get_or_init(Default::default);
    if let Some((known,ok))=checks.lock().unwrap().get(id) && *known==stamp{return *ok;}
    let start=Instant::now();
    let ok=std::panic::catch_unwind(||->Option<()>{
        let v=Volume::open(&dir.join(title)).ok()?;
        if v.rebuilt.is_some(){return None}
        let mut car=v.read_record::<Car>(&key(id,Kind::Car))?.ok()?;
        let mut tex=v.read_record::<TexSet>(&key(id,Kind::TexSet))?.ok()?;
        if car.id!=id{return None;}
        fit(&mut car,&mut tex,0,&[],None)?;
        Some(())
    }).ok().flatten().is_some();
    if stamp!=Ovol::stamp(&dir){return false}
    let mut m=checks.lock().unwrap();
    if m.len()>=128 {m.clear()}
    m.insert(id.to_owned(),(stamp,ok));
    #[cfg(probe)]eprintln!("rim eligibility {id} {ok} {:?}",start.elapsed());
    ok
}
// One index, shared by all recipients. No donor model is opened while driving.
type Block=[u32;3];
type Designs=(BTreeMap<u8,String>,BTreeMap<String,(u8,Vec<Block>)>);
fn designs()->Option<&'static Designs>{
    static BANK:OnceLock<Option<Designs>>=OnceLock::new();
    BANK.get_or_init(||{
        let f=std::fs::File::open(root().join("RIMS/renderer/index.bin")).ok()?;
        let data:Designs=serde_json::from_reader(flate2::read::ZlibDecoder::new(f).take(8<<20)).ok()?;
        for (&t,name) in &data.0{
            if !(1..=4).contains(&t)||name.len()!=72||!name.starts_with(&format!("gt{t}-"))||!name.ends_with(".bin")||!name.as_bytes()[4..68].iter().all(u8::is_ascii_hexdigit){return None}
        }
        for (name,(t,b)) in &data.1{
            if name.len()!=8 || !name.is_ascii() || !data.0.contains_key(t) || b.len()!=if *t>2{9}else{1}{return None}
        }
        Some(data)
    }).as_ref()
}
fn open_blocks(t:u8)->Option<std::io::BufReader<std::fs::File>>{
    Some(std::io::BufReader::new(std::fs::File::open(root().join("RIMS/designs").join(designs()?.0.get(&t)?)).ok()?))
}
fn block(f:&mut std::io::BufReader<std::fs::File>,[pos,n,size]:Block,out:&mut[u8])->Option<()>{
    if n>16384 || size as usize!=out.len(){return None}
    f.seek(SeekFrom::Start(pos as _)).ok()?;
    let mut data=vec![0;n as usize]; f.read_exact(&mut data).ok()?;
    flate2::read::ZlibDecoder::new(&data[..]).read_exact(out).ok()
}
fn design_name(code:u32)->Option<String>{
    Some(cardb::wheels::key_of(code & !0x1f00)?.to_string())
}
fn picture(name:String,pixels:Vec<u8>)->Texture{
    Texture{name,width:48,height:48,mips:false,pixels:Pixels::Rgba8(pixels)}
}
fn pictures(code:u32)->Option<TexSet>{
    let lookup=designs()?;
    if code!=0 {
        let name=design_name(code)?;
        let Some((t,index))=lookup.1.get(&name) else{return native_pictures(code)};
        let mut rgba=vec![0;9216];
        if *t>=3 {rgba[9208..9212].copy_from_slice(b"GW5\0")}
        else{block(&mut open_blocks(*t)?,index[0],&mut rgba)?}
        return Some(TexSet{textures:vec![picture(name,rgba)]})
    }
    let mut menu=native_pictures(0)?;
    for &game in lookup.0.keys(){
        let mut f=open_blocks(game)?;
        for (key,(t,index)) in &lookup.1{
            if *t!=game{continue}
            let mut rgba=vec![0;9216];
            block(&mut f,index[0],&mut rgba)?;
            let mut name=key.clone();
            if game>=3{let last=name.pop()? as u8;name.push(last.checked_sub(1)? as char)}
            menu.textures.push(picture(name,rgba));
        }
    }
    Some(menu)
}
// A 3D design holds a colour block and a vertex block per corner. Read
// before changing the drawable and again before accepting any purchase.
fn payload(code:u32)->Option<Vec<Vec<u8>>>{
    let name=design_name(code)?;
    let Some((t,index))=designs()?.1.get(&name) else{
        if native_pictures(code)?.textures.is_empty(){return None}
        return Some(vec![])
    };
    let mut f=open_blocks(*t)?;
    block(&mut f,index[0],&mut [0;9216])?;
    if *t<3{return Some(vec![])}
    let mut corners=Vec::with_capacity(4);
    for slots in index[1..].chunks_exact(2){
        let n=slots[1][2]as usize;
        if !(24*8..=1023*8).contains(&n)||n%24!=0{return None}
        let mut buf=vec![0;12288+n];
        block(&mut f,slots[0],&mut buf[..12288])?;
        block(&mut f,slots[1],&mut buf[12288..])?;
        corners.push(buf);
    }
    Some(corners)
}
fn native_pictures(code:u32)->Option<TexSet>{
    let mut f=std::io::BufReader::new(std::fs::File::open(root().join("RIMS/renderer/faces.bin")).ok()?);
    let mut n=[0;4];
    f.read_exact(&mut n).ok()?;
    let n=u32::from_le_bytes(n) as usize;
    if !(180..=30000).contains(&n){return None}
    let mut index=vec![0;n*16]; f.read_exact(&mut index).ok()?;
    let name=if code!=0{Some(design_name(code)?)}else{None};
    let mut v=vec![];
    for entry in index.chunks_exact(16){
        if let Some(ref wanted)=name && wanted.as_bytes()!=&entry[..8]{continue}
        let off=u32::from_le_bytes(entry[8..12].try_into().ok()?);
        let len=u32::from_le_bytes(entry[12..].try_into().ok()?);
        if len>16384{return None}
        f.seek(SeekFrom::Start(off as _)).ok()?;
        let mut data=vec![0;len as usize]; f.read_exact(&mut data).ok()?;
        let mut pixels=vec![0;9216];
        flate2::read::ZlibDecoder::new(&data[..]).read_exact(&mut pixels).ok()?;
        v.push(Texture{name:std::str::from_utf8(&entry[..8]).ok()?.into(),width:48,height:48,mips:false,pixels:Pixels::Rgba8(pixels)});
        if code!=0{break}
    }
    Some(TexSet{textures:v})
}
#[unsafe(no_mangle)]
pub unsafe extern "system" fn rim_v3(op:usize,p:usize,q:usize,frame:usize)->u32{
    let start=Instant::now();
    let result=std::panic::catch_unwind(||->Option<()>{
        match op{
            1|2|4=>{
                if p==0 || !(5..=160).contains(&q){return None}
                let id=std::str::from_utf8(unsafe{std::slice::from_raw_parts(p as *const u8,q)}).ok()?;
                if op==4 && frame==0 {return Some(())}
                if !eligible(id){return None}
                if op==4{
                    let code=frame as u32;
                    // Before a debit, prepare the selected design on a throwaway
                    // recipient using the same day/night path as the race loader.
                    let corners=payload(code)?;
                    let tyres=if corners.is_empty(){None}else{Some(read_tyres(code)?)};
                    let t=title(id)?;
                    let dir=root().join("content").join(t);
                    let stamp=Ovol::stamp(&dir);
                    let v=Volume::open(&dir.join(t)).ok()?;
                    if v.rebuilt.is_some(){return None}
                    let mut car=v.read_record::<Car>(&key(id,Kind::Car))?.ok()?;
                    let mut tex=v.read_record::<TexSet>(&key(id,Kind::TexSet))?.ok()?;
                    if car.id!=id{return None}
                    fit(&mut car,&mut tex,code,&corners,tyres.as_deref())?;
                    if stamp!=Ovol::stamp(&dir){return None}
                }
                if op==2{
                    // draw::load_car has read both values and still owns them.
                    // Do not retain pointers or touch the garage or race spec.
                    if frame==0{return None}
                    let car=unsafe{&mut *((frame+0x12b0) as *mut Car)};
                    let ptr=(frame+0x110) as *mut TexSet;
                    if unsafe{ptr.cast::<isize>().read()}<0 || car.id!=id || car.visual.wheels.len()!=4{return None}
                    let code=unsafe{*((frame+0x558)as *const u32)};
                    let corners=payload(code)?;
                    let tyres=if !corners.is_empty(){
                        Some(read_tyres(code)?)
                    }else{None};
                    let tex=unsafe{&mut *ptr};
                    // Stage in memory until both sets and their common wheel
                    // table pass. No partial conversion on failure or unwind.
                    let mut pending=car.clone();
                    let mut textures=tex.clone();
                    fit(&mut pending,&mut textures,code,&corners,tyres.as_deref())?;
                    *car=pending;
                    *tex=textures;
                }
            },
            3=>{
                let faces=pictures(q as u32)?;
                unsafe{(p as *mut TexSet).write(faces)};
            },
            _=>return None,
        }
        Some(())
    }).ok().flatten().is_some();
    #[cfg(probe)] if op!=1 || start.elapsed().as_millis()>0 {eprintln!("rim operation {op} {result} {:?}",start.elapsed())}
    result as u32
}
// Retail has one Wheel::parts table for both lighting sets. A body-only
// attachment may have extended one of the sets before us. Keep the stock
// prefix intact and put all NEW wheel instances before that unequal tail.
// Instance/PartFacts stay paired. No mesh, material or donor is replicated.
fn align_added(c:&mut Car, before:usize, common:usize)->Option<()> {
    if before==common{return Some(())}
    let v=&mut c.visual;
    // A native GT2 setup assigns unlisted tread/hub layers by origin
    // and level. Only the recipient's original indices are shared there.
    if v.wheels.iter().all(|w| w.parts.iter().all(|&i| (i as usize)<common)){
        return Some(())
    }
    let n=v.body.parts.len().checked_sub(before)?;
    let offset=u32::try_from(before.checked_sub(common)?).ok()?;
    let mut seen=vec![false;n];
    for wheel in &mut v.wheels {
        for pi in &mut wheel.parts {
            if (*pi as usize)<common {continue}
            let j=(*pi as usize).checked_sub(before)?;
            let flag=seen.get_mut(j)?;
            require!(!*flag);
            *flag=true;
            *pi=pi.checked_sub(offset)?;
        }
    }
    require!(seen.iter().all(|&b|b));
    if let Some(d)=&mut c.draw {
        same!(d.body.parts.len(),v.body.parts.len());
        d.body.parts[common..].rotate_right(n);
    }
    v.body.parts[common..].rotate_right(n);
    Some(())
}
// The retail converter uses a matching night wheel directly. If the night
// set has body panels only (GT3), it remaps the adapted day wheel instead.
// Keep both original bodies, their materials, LODs and light tables separate.
fn fit(car:&mut Car,tex:&mut TexSet,code:u32,corners:&[Vec<u8>],tyres:Option<&[Tyre]>)->Option<()>{
    let separate=car.visual.night.as_ref().is_some_and(|n|
        n.parts.iter().any(|p|matches!(p.name.as_str(),"hub"|"rim"|"tyre")));
    if separate {
        let day=car.visual.body.parts.len();
        let night=car.visual.night.as_ref()?.parts.len();
        let common=day.min(night);
        let wheels=car.visual.wheels.clone();
        require!(wheels.iter().flat_map(|w|&w.parts).all(|&i|(i as usize)<common));
        let v=&mut car.visual;
        std::mem::swap(&mut v.body,v.night.as_mut()?);
        if let Some(d)=car.draw.as_mut() {
            std::mem::swap(&mut d.body,d.night.as_mut()?);
        }
        let result=bind_set(car,tex,code,corners,tyres).and_then(|_|align_added(car,night,common));
        let night_wheels=std::mem::replace(&mut car.visual.wheels,wheels);
        let v=&mut car.visual;
        std::mem::swap(&mut v.body,v.night.as_mut()?);
        if let Some(d)=car.draw.as_mut(){
            std::mem::swap(&mut d.body,d.night.as_mut()?);
        }
        result?;
        bind_set(car,tex,code,corners,tyres)?;
        align_added(car,day,common)?;
        require!(car.visual.wheels==night_wheels);
        // The native night remapper compares names, not corners. Check
        // each linked part against its actual position as well.
        for w in &car.visual.wheels {
            for &i in &w.parts {
                let a=car.visual.body.parts.get(i as usize)?;
                let b=car.visual.night.as_ref()?.parts.get(i as usize)?;
                same!(a.name,b.name);
                if i as usize>=common {
                    require!((0..3).all(|j|(a.origin[j]-b.origin[j]).abs()<0.001
                        && (a.origin[j]-f64::from(w.centre[j])).abs()<0.001));
                }
            }
        }
        return Some(())
    }
    bind_set(car,tex,code,corners,tyres)
}
fn bind_set(car:&mut Car,tex:&mut TexSet,code:u32,corners:&[Vec<u8>],tyres:Option<&[Tyre]>)->Option<()>{
    let start=tex.textures.len();
    fit_set(car,tex)?;
    if code==0{return Some(())}
    face_out(car)?;
    if corners.is_empty() && !car.id.starts_with("gt2-") {
        // Native GT2 overlays only paint its own hub surface.
        // Imported cars have a separate outside fan per wheel.
        // Bind only the 48 visible rows, keeping the control
        // row, original car paint, tread and all UVs intact.
        let face=pictures(code)?.textures.into_iter().next()?;
        let Pixels::Rgba8(pixels)=face.pixels else{return None};
        require!(pixels.len()==48*48*4);
        let mut count=0;
        for t in &mut tex.textures[start..] {
            if (t.width,t.height)!=(48,49) || t.name!="preview layer"{continue}
            let Pixels::Rgba8(dst)=&mut t.pixels else{return None};
            dst.get_mut(..pixels.len())?.copy_from_slice(&pixels);
            count+=1;
        }
        require!(count==4);
    } else if !corners.is_empty(){
        fit_tyres(car,tex,tyres?)?;
        for t in &mut tex.textures[start..]{
            if (t.width,t.height)!=(64,81) || !t.name.starts_with("carrier-"){continue}
            let Pixels::Rgba8(ref mut b)=t.pixels else{return None};
            let corner=b[20484] as usize;
            let packet=corners.get(corner)?;
            // The final three GT4 ranges are exactly two triangles each.
            // Leave every compressed rim triangle inactive. GT3 has no brake packet.
            if tyres?.get(corner)?.detail.brakes {
                let first=packet.len().checked_sub(18*8)?;
                require!(first>=12288);
                b[..12288].copy_from_slice(&packet[..12288]);
                b[first..packet.len()].copy_from_slice(&packet[first..]);
            }
        }
    }
    Some(())
}
