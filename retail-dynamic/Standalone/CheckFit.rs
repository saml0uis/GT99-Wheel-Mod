// Append to the generated renderer for a private test binary only.
// Its parent is a disposable RIMS installation. The argument is the
// read-only authoring content root. No decoded record is written.
fn main() {
    let home = root();
    assert_eq!(
        std::fs::read(home.join("test-only")).unwrap(),
        b"gt99-shop-proof"
    );
    let src = PathBuf::from(std::env::args_os().nth(1).expect("content root"));
    let code = u32::from_str_radix(&std::env::args().nth(2).expect("rim code"), 16).unwrap();
    let packets = payload(code).expect("catalogue");
    assert_eq!(packets.len(), 4);
    let donor = read_tyres(code).expect("3D donor");
    let mut volumes = BTreeMap::new();
    for id in std::io::stdin().lines().map(|r| r.unwrap()) {
        let g = title(&id).unwrap();
        let volume = volumes
            .entry(g.to_owned())
            .or_insert_with(|| Volume::open(&src.join(g).join(g)).unwrap());
        let car = volume
            .read_record::<Car>(&key(&id, Kind::Car))
            .unwrap()
            .unwrap();
        let ts = volume
            .read_record::<TexSet>(&key(&id, Kind::TexSet))
            .unwrap()
            .unwrap();
        let native = g == "gt2";
        let refused =
            native && cardb::wheels::refuses(cardb::ids::CarId::from_code(&id[4..]).unwrap().0);
        if fit(&mut car.clone(), &mut ts.clone(), 0, &[], None).is_none() {
            println!("{id} held");
            continue;
        }
        let mut runs = 0;
        for (day, night) in [(0, 0), (1, 0), (0, 1), (0, 3), (3, 0)] {
            if car.visual.night.is_none() && night != 0 {
                continue;
            }
            let mut c = car.clone();
            let mut t = ts.clone();
            // Emulate body attachments added BEFORE the wheel pass, in
            // one lighting set only, preserving the retail draw facts.
            for (is_night, n) in [(false, day), (true, night)] {
                for j in 0..n {
                    let set = if is_night {
                        c.visual.night.as_mut().unwrap()
                    } else {
                        &mut c.visual.body
                    };
                    let mut p = set.parts[0].clone();
                    p.name = format!("test-body-{j}");
                    set.parts.push(p);
                    if let Some(d) = c.draw.as_mut() {
                        let f = if is_night {
                            d.night.as_mut().unwrap()
                        } else {
                            &mut d.body
                        };
                        f.parts.push(f.parts[0].clone());
                    }
                }
            }
            fit(&mut c, &mut t, code, &packets, Some(&donor))
                .unwrap_or_else(|| panic!("{id} {day} {night}"));
            assert_eq!(
                (&c.spec, &c.tuning, &c.visual.lights),
                (&car.spec, &car.tuning, &car.visual.lights)
            );
            for (no, set) in std::iter::once(&c.visual.body)
                .chain(c.visual.night.iter())
                .enumerate()
            {
                assert_eq!(
                    set.parts
                        .iter()
                        .filter(|p| p.name.starts_with("test-body-"))
                        .count(),
                    [day, night][no]
                );
                if let Some(d) = &c.draw {
                    let f = if no == 0 {
                        &d.body
                    } else {
                        d.night.as_ref().unwrap()
                    };
                    assert_eq!(set.parts.len(), f.parts.len());
                }
                if !native && no == 1 && !set.parts.iter().any(|p| p.name == "rim") {
                    continue;
                }
                let mut used = std::collections::BTreeSet::new();
                for w in &c.visual.wheels {
                    let at = |p: &ovol::models::records::model::Instance| {
                        (0..3).all(|j| (p.origin[j] - f64::from(w.centre[j])).abs() < 0.001)
                    };
                    if native {
                        for l in 0..3 {
                            let p = set
                                .parts
                                .iter()
                                .filter(|p| at(p) && p.lod == Some(l) && p.name == "tread outside")
                                .count();
                            assert_eq!(p, 2, "{id} carrier and metal for each LOD");
                        }
                        continue;
                    }
                    let mut faces = 0;
                    for &i in &w.parts {
                        let p = &set.parts[i as usize];
                        if p.name != "rim" {
                            continue;
                        }
                        assert!(used.insert(i) && at(p), "{id} crossed corner {}", w.place);
                        let xyz = points(&set.meshes[p.mesh as usize]);
                        let radius = xyz.iter().map(|v| v[1].hypot(v[2])).fold(0., f32::max);
                        assert!(radius > 0.09 && radius < w.radius_m.unwrap(), "{id} lip");
                        faces += 1;
                    }
                    assert_eq!(faces, 1, "{id} rim count at corner {}", w.place);
                }
                if !native {
                    assert_eq!(
                        set.parts.iter().filter(|p| p.name == "rim").count(),
                        4,
                        "{id} untracked rim"
                    );
                }
            }
            runs += 1;
        }
        println!("{id} ok {runs} old_refusal={refused}");
    }
}
