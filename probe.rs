//! List index rows and inspect just the selected car records. No output assets.
use ovol::io::Volume;
use ovol::models::{
    container::{key::Key, kind::Kind},
    records::{
        car::Car,
        mesh::{Indices, Positions},
        texture::{GT2_WHEELS_ID, TexSet},
    },
};
fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().expect("probe VOLUME [CAR ...]");
    let v = Volume::open(std::path::Path::new(&dir)).unwrap();
    assert!(v.rebuilt.is_none(), "requires intact index");
    let mut kinds = std::collections::BTreeMap::new();
    let mut headers = std::collections::BTreeMap::new();
    let mut input_names = std::collections::HashMap::new();
    for i in 0..v.index.len() {
        let r = v.index.row(i);
        if r.kind == Kind::Origin.tag() && v.index.id(r.id).contains("wheel") {
            let orig = v
                .read_record_row::<ovol::models::records::origin::Origin>(&r)
                .unwrap();
            input_names.insert(r.id, orig.inputs);
        }
    }
    let mut gttw = 0;
    let mut parsed = 0;
    let mut brands = 0;
    for i in 0..v.index.len() {
        let r = v.index.row(i);
        let id = v.index.id(r.id);
        *kinds.entry(Kind::from_tag(r.kind)).or_insert(0usize) += 1;
        if id.contains("wheel") {
            if r.kind == Kind::Origin.tag() {
                let orig = v
                    .read_record_row::<ovol::models::records::origin::Origin>(&r)
                    .unwrap();
                println!(
                    "{id} inputs {} {:?}",
                    orig.inputs.len(),
                    orig.inputs
                        .iter()
                        .take(6)
                        .map(|x| &x.name)
                        .collect::<Vec<_>>()
                );
                for x in orig.inputs {
                    println!("file {}", x.name);
                }
            } else if r.kind == Kind::Source.tag() {
                let buf = v
                    .unpacked(&Key {
                        id: id.into(),
                        kind: r.kind,
                        sub: r.sub,
                    })
                    .unwrap()
                    .unwrap();
                let name = &input_names[&r.id][r.sub as usize].name;
                let buf = if name.starts_with("GT4.VOL/wheel/") {
                    title_gt4::vol::unpack(&buf).unwrap()
                } else {
                    buf
                };
                if buf.starts_with(b"MDLS") {
                    use title_gt4::draw::{
                        mdls::Set,
                        walk::{Picks, model_draws},
                    };
                    let set = Set::new(buf.clone()).unwrap();
                    let n = set.m.models;
                    let valid = n > 0
                        && (0..n.min(4)).all(|j| {
                            model_draws(&set, j as usize, 0, &Picks::new())
                                .is_ok_and(|(d, _)| !d.is_empty())
                        });
                    if valid {
                        parsed += 1;
                        if name.ends_with('w') && name.contains("/menu/") {
                            brands += 1;
                        }
                    }
                    if !valid || std::env::var("WHEEL_DETAIL").is_ok_and(|q| name.ends_with(&q)) {
                        println!(
                            "{name} valid={valid} models={n} shapes={} tex={} face={:?}",
                            set.m.shapes.len(),
                            set.tex.len(),
                            set.picture(3, 0).map(|p| (p.w, p.h))
                        );
                    }
                } else if buf.starts_with(b"GTTW") {
                    use title_gt3::draw::{
                        files::{Model, Rd},
                        scene::all_draws,
                    };
                    match Model::parse(&Rd(&buf), 0x20) {
                        Ok(m) if !m.meshes.is_empty() && !all_draws(&m).is_empty() => {
                            gttw += 1;
                        }
                        _ => println!("unresolved GTTW {name}"),
                    }
                } else if buf.starts_with(b"CAR4") {
                    println!("car container {name}");
                }
                let tag = buf.iter().take(4).copied().collect::<Vec<_>>();
                *headers.entry(tag).or_insert(0usize) += 1;
            }
        }
    }
    println!(
        "GT3 walked={gttw} GT4 walked={parsed} menu_w={brands} header groups {} {:?}",
        headers.len(),
        headers.iter().take(12).collect::<Vec<_>>()
    );
    println!("{dir} {} files {:?}", v.index.files().len(), kinds);
    if let Some(t) = v.read_record::<TexSet>(&Key {
        id: GT2_WHEELS_ID.to_string(),
        kind: Kind::TexSet.tag(),
        sub: 0,
    }) {
        println!("shop textures {}", t.unwrap().textures.len());
    }
    for id in args {
        let key = Key {
            id,
            kind: Kind::Car.tag(),
            sub: 0,
        };
        let car = match v.read_record::<Car>(&key) {
            Some(Ok(c)) => c,
            Some(Err(e)) => {
                eprintln!("{}: {e:?}", key.id);
                continue;
            }
            None => {
                eprintln!("{}: absent from this volume", key.id);
                continue;
            }
        };
        println!(
            "{} {:.160} inputs={:.250}",
            car.id,
            format!("{:?}", car.description.names),
            format!("{:?}", car.draw.as_ref().and_then(|d| d.wheels.as_ref()))
        );
        let set = &car.visual.body;
        for w in &car.visual.wheels {
            println!("{} {:?} {:?}", w.place, w.centre, w.radius_m);
            for (i, p) in set.parts.iter().enumerate() {
                if !w.parts.contains(&(i as u32))
                    && !(p.name == "hub" && p.origin == w.centre.map(f64::from))
                {
                    continue;
                }
                let p = &set.parts[i as usize];
                let m = &set.meshes[p.mesh as usize];
                let pts = match &m.positions {
                    Positions::F32(a) => a.clone(),
                    Positions::Q16 {
                        offset,
                        scale,
                        data,
                    } => data
                        .iter()
                        .map(|v| std::array::from_fn(|k| offset[k] + scale[k] * v[k] as f32))
                        .collect(),
                };
                let mut a = f32::INFINITY;
                let mut b = -a;
                let mut radius = 0f32;
                for [x, y, z] in &pts {
                    a = a.min(*x);
                    b = b.max(*x);
                    radius = radius.max(y.hypot(*z));
                }
                let n = match &m.indices {
                    Indices::U16(v) => v.len(),
                    Indices::U32(v) => v.len(),
                } / 3;
                let facts = car
                    .draw
                    .as_ref()
                    .and_then(|d| d.body.parts.get(i as usize))
                    .map(|d| (d.role, d.source));
                println!(
                    " {i} {} {:?} lod={:?} m={} {}v {}t local x={a:.5}..{b:.5} r={radius:.5} o={:.4?} mat={:.3?}",
                    p.name,
                    facts,
                    p.lod,
                    p.mesh,
                    pts.len(),
                    n,
                    p.origin,
                    p.linear
                );
            }
        }
    }
}
