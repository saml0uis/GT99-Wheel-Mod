use ovol::{
    io::Volume,
    models::{
        container::{key::Key, kind::Kind},
        records::{
            car::Car,
            texture::{GT2_WHEELS_ID, Pixels, TexSet},
        },
    },
};
fn key(id: &str, kind: Kind) -> Key {
    Key {
        id: id.into(),
        kind: kind.tag(),
        sub: 0,
    }
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    for (folder, id) in [(&a[1], &a[2]), (&a[3], &a[4])] {
        let v = Volume::open(std::path::Path::new(folder)).unwrap();
        let c = v.read_record::<Car>(&key(id, Kind::Car)).unwrap().unwrap();
        let tex = v
            .read_record::<TexSet>(&key(id, Kind::TexSet))
            .unwrap()
            .unwrap();
        println!(
            "{} {:?} wheels={:?}",
            id,
            c.visual
                .body
                .parts
                .iter()
                .map(|p| &p.name)
                .take(30)
                .collect::<Vec<_>>(),
            c.visual.wheels[0]
        );
        for role in ["hub", "rim", "tire", "brake", "lod0 tread"] {
            if let Some(p) = c.visual.body.parts.iter().find(|p| p.name == role) {
                let m = &c.visual.body.meshes[p.mesh as usize];
                println!(
                    "{} {:?} ranges {} uv {:?} vertex colour {}",
                    role,
                    p,
                    m.ranges.len(),
                    m.uvs.as_ref().map(|v| &v[0..3]),
                    m.colors.is_some()
                );
                for d in m.ranges.iter().take(3) {
                    if role == "rim" {
                        let ids: Vec<usize> = match &m.indices {
                            ovol::models::records::mesh::Indices::U16(v) => {
                                v.iter().map(|a| *a as usize).collect()
                            }
                            ovol::models::records::mesh::Indices::U32(v) => {
                                v.iter().map(|a| *a as usize).collect()
                            }
                        };
                        let mut lo = [999.0f32; 2];
                        let mut hi = [-999.0f32; 2];
                        for &j in &ids[d.first as usize..][..d.count as usize] {
                            for k in 0..2 {
                                let x = m.uvs.as_ref().unwrap()[j][k];
                                lo[k] = lo[k].min(x);
                                hi[k] = hi[k].max(x)
                            }
                        }
                        println!("uv bounds {:?} {:?}", lo, hi);
                    }
                    let mat = &c.visual.body.materials[d.material as usize];
                    println!(
                        "{:?} {:?} {:?}, col {:?} rgba {:?} nvar {}",
                        d,
                        mat.texture,
                        mat.alpha,
                        mat.vertex_color,
                        mat.base_color,
                        mat.variants.len()
                    );
                    if let Some(tr) = mat.texture {
                        let t = &tex.textures[tr.texture as usize];
                        if let Pixels::Palette { palettes, .. } = &t.pixels {
                            if role == "rim" {
                                println!("pal {:?}", palettes[0]);
                            }
                        }
                        println!(
                            "{} {}x{} {}",
                            t.name,
                            t.width,
                            t.height,
                            match &t.pixels {
                                Pixels::Rgba8(_) => "rgba".to_string(),
                                Pixels::Bc { format, .. } => format!("{format:?}"),
                                Pixels::Palette { bits, palettes, .. } =>
                                    format!("{bits}bit x{}", palettes.len()),
                            }
                        )
                    }
                }
            }
        }
        if let Some(pic) = v.read_record::<TexSet>(&key(GT2_WHEELS_ID, Kind::TexSet)) {
            let pic = pic.unwrap();
            println!(
                "shop {} {:?}",
                pic.textures.len(),
                pic.textures
                    .iter()
                    .take(3)
                    .map(|t| (&t.name, std::mem::discriminant(&t.pixels)))
                    .collect::<Vec<_>>()
            );
        }
    }
}
