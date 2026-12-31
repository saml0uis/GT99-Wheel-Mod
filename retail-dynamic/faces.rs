// One copy of each picture across all games. Individual readers seek
// directly to the requested design. Only the native menu asks for all.
fn finish(root:&Path,out:&Path,host:&Volume,_:&Key,dbk:&Key,pics:&TexSet,mut classic:Gt2Classic){
    use std::io::{Seek,Write};
    let runtime=out.join("renderer");
    std::fs::create_dir(&runtime).unwrap();
    let mut f=std::io::BufWriter::new(std::fs::File::create_new(runtime.join("faces.bin")).unwrap());
    let n=pics.textures.len();
    let mut index=vec![0;n*16+4];
    index[..4].copy_from_slice(&(n as u32).to_le_bytes());
    f.write_all(&index).unwrap();
    let mut saved=BTreeMap::new();
    for (tex,row) in pics.textures.iter().zip(index[4..].chunks_exact_mut(16)){
        assert_eq!((tex.width,tex.height),(48,48));
        row[..8].copy_from_slice(tex.name.as_bytes());
        let mut rgba=Vec::with_capacity(9216);
        for y in 0..48{for x in 0..48{rgba.extend(pixel(tex,0,x,y));}}
        let (start,len)=saved.entry(sha256(&rgba)).or_insert_with(||{
            let pos=u32::try_from(f.stream_position().unwrap()).unwrap();
            let mut e=flate2::write::ZlibEncoder::new(Vec::new(),flate2::Compression::fast());
            e.write_all(&rgba).unwrap();
            let buf=e.finish().unwrap();
            f.write_all(&buf).unwrap();
            (pos,buf.len()as u32)
        });
        row[8..12].copy_from_slice(&start.to_le_bytes());row[12..].copy_from_slice(&len.to_le_bytes());
    }
    println!("{} face entries, {} unique, {} bytes",n,saved.len(),f.stream_position().unwrap());
    f.rewind().unwrap();f.write_all(&index).unwrap();f.flush().unwrap();
    // Only the native shop definition is mounted. No vehicle records.
    let dest=out.join("gt2");std::fs::create_dir(&dest).unwrap();
    let mut main=Contents::new();
    classic.id="gt2-classic-rims".into();
    let sk=key(&classic.id,Kind::Gt2Classic);assert!(host.find(&sk).is_none());
    main.insert(sk,stored(&encode_blocks(&classic).unwrap(),host.find(dbk).unwrap().kind_version,3).unwrap());
    let inst=ovol::io::Installer::begin(&dest,VolumeName::Gtl,ovol::io::Writer::Install,
        &LockNote{whole:true,ids:vec![]}).unwrap();
    inst.put("shop.ovf",&main).unwrap();inst.commit().unwrap();
}