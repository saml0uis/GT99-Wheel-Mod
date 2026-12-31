// Read-only survey of the recipient and explicitly supplied candidates.
fn inspect(a: &[String]) {
    assert!(a.len() >= 4);
    let host = volume(Path::new(&a[1]));
    let donor = volume(Path::new(&a[3]));
    let ck = key(&a[2], Kind::Car);
    let tk = key(&a[2], Kind::TexSet);
    let car = host.read_record::<Car>(&ck).unwrap().unwrap();
    for n in 0..car.visual.body.parts.len() {
        let inst = &car.visual.body.parts[n as usize];
        if !inst.name.contains("tread") && inst.name != "hub" {
            continue;
        }
        let mesh = &car.visual.body.meshes[inst.mesh as usize];
        let p = points(mesh);
        let mut spans: Vec<_> = p
            .iter()
            .map(|q| {
                (
                    (q[0] * 1000.).round() as i32,
                    (q[1].hypot(q[2]) * 1000.).round() as i32,
                )
            })
            .collect();
        spans.sort();
        spans.dedup();
        println!(
            "DETAIL {} {} {:?} {} {:?}",
            n,
            inst.name,
            inst.lod,
            p.len(),
            spans
        );
    }
    for src in &a[4..] {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut hc = host.read_record::<Car>(&ck).unwrap().unwrap();
            let mut ht = host.read_record::<TexSet>(&tk).unwrap().unwrap();
            let dc = donor
                .read_record::<Car>(&key(src, Kind::Car))
                .unwrap()
                .unwrap();
            let dt = donor
                .read_record::<TexSet>(&key(src, Kind::TexSet))
                .unwrap()
                .unwrap();
            let mut thumb = vec![];
            let original = hc.visual.body.parts.len();
            let _ = adapt(1, &mut thumb, original, &mut hc, &mut ht, &dc, &dt);
            let b: Vec<_> = thumb
                .chunks_exact(4)
                .filter(|q| q[3] > 15)
                .map(|q| q[1] as u32)
                .collect();
            println!(
                "LIGHT {} {} mean={} max={}",
                src,
                b.len(),
                b.iter().sum::<u32>() / b.len() as u32,
                b.iter().max().unwrap()
            );
        }))
        .is_ok()
        {
            println!("PASS {}", src)
        }
    }
}
