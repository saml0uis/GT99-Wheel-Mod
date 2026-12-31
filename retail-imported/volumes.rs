
// One auxiliary volume per installed game. The actual files within the
// installed volume stay byte-for-byte intact. The unmodified reader does
// not ask for these extra subkeys on any normal drive.
const SUB:u32 = 1;
fn batch(out:&Path, root:&Path, t:usize,pics:&Stored,classic:Option<Stored>)->Vec<String>{
    let title=format!("gt{t}");
    let v=volume(&root.join("content").join(&title).join(&title));
    let dest=out.join(&title);
    std::fs::create_dir(&dest).unwrap();
    let mut main=Contents::new();
    let mut wk=key(GT2_WHEELS_ID,Kind::TexSet);
    wk.sub=SUB;
    assert!(v.find(&wk).is_none());
    main.insert(wk,Stored{bytes:pics.bytes.clone(),kind_version:pics.kind_version,unpacked:pics.unpacked,sha_unpacked:pics.sha_unpacked});
    if let Some(db)=classic{
        let sk=key("gt2-classic-rims",Kind::Gt2Classic);
        assert!(v.find(&sk).is_none());
        main.insert(sk,db);
    }
    let mut cars=std::collections::BTreeSet::new();
    for f in v.index.files(){
        if let Some(id)=f.path.strip_prefix("cars/").and_then(|s|s.strip_suffix(".ovf")){
            if id.starts_with(&format!("{title}-")) && id.len()<64 && id.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'-'||c==b'_'){cars.insert(id.to_string());}
        }
    }
    let ids=cars.into_iter().collect::<Vec<_>>();
    let inst=ovol::io::Installer::begin(&dest,VolumeName::Gtl,ovol::io::Writer::Install,
        &LockNote{whole:true,ids:vec![]}).unwrap();
    inst.put("rim.ovf",&main).unwrap();
    let mut count=0;
    let mut accepted=Vec::new();
    for (ix,group) in ids.chunks(32).enumerate(){
        let prepared=std::thread::scope(|s|{
            let jobs:Vec<_>=group.chunks(4).map(|g|s.spawn(||g.iter().filter_map(|id|{
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
                    let mut ck=key(id,Kind::Car);let mut tk=key(id,Kind::TexSet);
                    let mut c=v.read_record::<Car>(&ck)?.ok()?;
                    let mut tx=v.read_record::<TexSet>(&tk)?.ok()?;
                    let cv=v.find(&ck)?.kind_version;
                    let tv=v.find(&tk)?.kind_version;
                    if t==2 {template(&mut c,&mut tx);}
                    else {
                        if t==1 && c.spec.body.mass_kg.is_none(){return None;}
                        imported(&mut c,&mut tx);
                    }
                    ck.sub=SUB;tk.sub=SUB;
                    if v.find(&ck).is_some() || v.find(&tk).is_some(){return None;}
                    Some((ck,stored(&encode_blocks(&c).unwrap(),cv,3).unwrap(),tk,stored(&encode_blocks(&tx).unwrap(),tv,3).unwrap()))
                })).ok().flatten()
            }).collect::<Vec<_>>())).collect();
            jobs.into_iter().flat_map(|j|j.join().unwrap()).collect::<Vec<_>>()
        });
        let mut rows=Contents::new();
        for (ck,car,tk,tex) in prepared {
            accepted.push(ck.id.clone());rows.insert(ck,car);rows.insert(tk,tex);
        }
        count+=group.len();
        if !rows.is_empty(){ inst.put(&format!("visual-{ix:03}.ovf"),&rows).unwrap(); }
    }
    inst.commit().unwrap();
    let checked=volume(&dest.join("gtl"));
    accepted.retain(|id| {
        let mut k=key(id,Kind::Car);k.sub=SUB;
        matches!(checked.read_record::<Car>(&k),Some(Ok(_)))
    });
    println!("GT{t}: {} / {count} compatible car records",accepted.len());
    accepted
}

fn finish(root:&Path,out:&Path,host:&Volume,wk:&Key,dbk:&Key,pics:&TexSet,mut classic:Gt2Classic){
    let pictures=stored(&encode_blocks(pics).unwrap(),host.find(wk).unwrap().kind_version,3).unwrap();
    let mut accepted=vec![];
    classic.id="gt2-classic-rims".into();
    let db=stored(&encode_blocks(&classic).unwrap(),host.find(dbk).unwrap().kind_version,3).unwrap();
    for t in 1..=4{
        if !root.join(format!("content/gt{t}/gt{t}/index.ovi")).is_file(){continue}
        accepted.extend(batch(out,root,t,&pictures,if t==2{Some(Stored{bytes:db.bytes.clone(),kind_version:db.kind_version,unpacked:db.unpacked,sha_unpacked:db.sha_unpacked})}else{None}));
    }
    assert!(accepted.iter().any(|s|s.starts_with("gt2-")));
    accepted.sort();
    let mut allow=(accepted.len()as u32).to_le_bytes().to_vec();
    for id in &accepted{
        let mut item=[0u8;64];
        item[0]=id.len()as u8;
        item[1..1+id.len()].copy_from_slice(id.as_bytes());
        allow.extend(item);
    }
    std::fs::write(out.join("cars.dat"),allow).unwrap();
}
