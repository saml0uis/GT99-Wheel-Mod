//! Disposable retail menu experiment. Never writes to either input volume.
//! Create new staged files only, under a marked lab, for offline deployment.
use ovol::{
    compression::stored,
    format::{codec::encode_blocks, sha256},
    io::Volume,
    models::{
        container::{
            entry::Stored,
            file::Contents,
            key::Key,
            kind::Kind,
            volume::{LockNote, VolumeName},
        },
        records::{
            car::Car,
            draw::{DrawTitle, PartRole},
            material::{Alpha, Sampler, Wrap},
            mesh::{Indices, Mesh, Positions},
            texture::{GT2_WHEELS_ID, Pixels, TexRef, TexSet, Texture},
        },
    },
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
fn key(id: &str, kind: Kind) -> Key {
    Key {
        id: id.into(),
        kind: kind.tag(),
        sub: 0,
    }
}
fn points(m: &Mesh) -> Vec<[f32; 3]> {
    match &m.positions {
        Positions::F32(v) => v.clone(),
        Positions::Q16 {
            offset,
            scale,
            data,
        } => data
            .iter()
            .map(|q| std::array::from_fn(|i| offset[i] + scale[i] * q[i] as f32))
            .collect(),
    }
}
fn pixel(t: &Texture, p: usize, x: usize, y: usize) -> [u8; 4] {
    let width = t.width as usize;
    match &t.pixels {
        Pixels::Palette {
            bits,
            indices,
            palettes,
        } => {
            let k = match bits {
                4 => (indices[y * width.div_ceil(2) + x / 2] >> (4 * (x % 2))) & 15,
                8 => indices[y * width + x],
                _ => panic!("unknown palette"),
            };
            palettes[p][k as usize]
        }
        Pixels::Rgba8(v) => v[4 * (y * width + x)..][..4].try_into().unwrap(),
        _ => panic!("unsupported compressed rim picture"),
    }
}
fn texel(t: &Texture, p: usize, uv: [f32; 2]) -> [u8; 4] {
    let at = |u: f32, n: u32| {
        assert!(u.is_finite() && n > 0);
        ((u.clamp(0., 1.) * n as f32) as usize).min(n as usize - 1)
    };
    pixel(t, p, at(uv[0], t.width), at(uv[1], t.height))
}
// All ranges source their original GT4 UVs. Give the widest UV domain the
// large square. Pack the small trim map into the remaining column.
fn atlas(m: &mut Mesh, c: &Car, t: &TexSet, mat: u32) -> Vec<u8> {
    let ids: Vec<usize> = match &m.indices {
        Indices::U16(v) => v.iter().map(|a| *a as usize).collect(),
        Indices::U32(v) => v.iter().map(|a| *a as usize).collect(),
    };
    let uv = m.uvs.as_mut().expect("missing rim UVs");
    let mut mapping = BTreeMap::new();
    let mut tiles = vec![];
    assert!((1..=2).contains(&m.ranges.len()));
    for (j, d) in m.ranges.iter().enumerate() {
        let mut lo = [f32::INFINITY; 2];
        let mut hi = [f32::NEG_INFINITY; 2];
        for &i in &ids[d.first as usize..][..d.count as usize] {
            for a in 0..2 {
                let x = uv[i][a];
                assert!(x.is_finite() && (-0.001..=1.001).contains(&x));
                lo[a] = lo[a].min(x);
                hi[a] = hi[a].max(x)
            }
            assert_eq!(
                *mapping.entry(i).or_insert(j),
                j,
                "shared multi-material UVs"
            );
        }
        let tr = c.visual.body.materials[d.material as usize]
            .texture
            .expect("textured rims only");
        tiles.push((lo, hi, tr, d.band));
    }
    let mut image = vec![0u8; 48 * 48 * 4];
    let big = tiles
        .iter()
        .position(|(l, h, _, _)| (h[0] - l[0]) * (h[1] - l[1]) > 0.5)
        .expect("no face map");
    for (j, (lo, hi, tr, band)) in tiles.iter().enumerate() {
        let (x0, w, h) = if tiles.len() == 1 {
            (0, 48, 48)
        } else if j == big {
            (0, 40, 48)
        } else {
            assert!(
                (hi[0] - lo[0]) * (hi[1] - lo[1]) < 0.1,
                "two full UV domains"
            );
            (40, 8, 16)
        };
        let tex = &t.textures[tr.texture as usize];
        for y in 0..h {
            for x in 0..w {
                let q = [(x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32];
                let mut col = texel(
                    tex,
                    (tr.palette + band) as usize,
                    std::array::from_fn(|a| lo[a] + q[a] * (hi[a] - lo[a])),
                );
                // Below the GT2 factory hub cutoff. Only the added mesh accepts these pixels.
                col[3] = if col[3] > 15 { 110 } else { 0 };
                let idx = 4 * (48 * y + x0 + x);
                image[idx..idx + 4].copy_from_slice(&col);
            }
        }
        for (&i, &which) in &mapping {
            if j == which {
                for a in 0..2 {
                    let span = hi[a] - lo[a];
                    assert!(span > 0.);
                    let p = (uv[i][a] - lo[a]) / span;
                    let size = [w, h][a] as f32;
                    uv[i][a] = ([x0, 0][a] as f32 + (p * size).clamp(0.5, size - 0.5)) / 48.;
                }
            }
        }
        m.ranges[j].material = mat;
        m.ranges[j].band = 0;
    }
    assert!(image.chunks_exact(4).filter(|v| v[3] != 0).count() > 60);
    image
}
// The GT2 internal tread samples a single palette index. Preserve that
// swatch on Original. Rebind its UV to the hub sheet corner so it clips
// out when the preview is selected. The outer sidewall is independent.
fn lining(c: &mut Car, t: &mut TexSet) {
    let body = &mut c.visual.body;
    let mut new_tex = BTreeMap::new();
    let mut new_mesh = BTreeMap::new();
    let mut count = 0;
    for inst in &mut body.parts {
        if inst.name != "lod0 tread" {
            continue;
        }
        count += 1;
        inst.name = "hub".into();
        let old = inst.mesh;
        if let Some(&replacement) = new_mesh.get(&old) {
            inst.mesh = replacement;
            continue;
        }
        let mut inner = body.meshes[old as usize].clone();
        let uv = inner.uvs.as_mut().unwrap();
        let coord = uv[0];
        assert!(uv.iter().all(|q| *q == coord));
        let mut newcoord = None;
        for r in &mut inner.ranges {
            let mut m = body.materials[r.material as usize].clone();
            assert!(matches!(m.alpha,Alpha::Clip{cutoff} if cutoff>=0.5));
            for tr in m.texture.iter_mut().chain(m.variants.iter_mut()) {
                let k = tr.texture;
                let w = t.textures[k as usize].width as usize;
                let h = t.textures[k as usize].height as usize;
                assert!(w >= 48 && h >= 48);
                tr.texture = *new_tex.entry(k).or_insert_with(|| {
                    let mut data = t.textures[k as usize].clone();
                    let Pixels::Palette {
                        bits: 8, indices, ..
                    } = &mut data.pixels
                    else {
                        panic!("expected GT2 folded atlas")
                    };
                    let at = (coord[1] * h as f32) as usize * w + (coord[0] * w as f32) as usize;
                    indices[47 * w + 47] = indices[at];
                    t.textures.push(data);
                    (t.textures.len() - 1) as u32
                });
                newcoord = Some([47.5 / w as f32, 47.5 / h as f32]);
            }
            r.material = body.materials.len() as u32;
            body.materials.push(m);
        }
        uv.fill(newcoord.unwrap());
        inst.mesh = body.meshes.len() as u32;
        new_mesh.insert(old, inst.mesh);
        body.meshes.push(inner);
    }
    assert_eq!(count, 4);
}
// Preserve actual GT4 brake sprite positions. The 8x32 margin is shared
// between front and rear, each gets one 8x8 rotor and two 4x4 caliper tiles.
fn brakes(c: &mut Car, d: &Car, t: &TexSet, pic: &mut [u8]) {
    let body = &mut c.visual.body;
    let src = &d.visual.body;
    let mut populated = BTreeMap::new();
    for w in &c.visual.wheels {
        let sw = d.visual.wheels.iter().find(|v| v.place == w.place).unwrap();
        let p = sw
            .parts
            .iter()
            .map(|&i| &src.parts[i as usize])
            .find(|p| p.name == "brake")
            .unwrap();
        let mut inst = body
            .parts
            .iter()
            .find(|p| {
                p.name == "hub"
                    && p.lod.is_none()
                    && (0..3).all(|a| (p.origin[a] - w.centre[a] as f64).abs() < 1e-4)
            })
            .unwrap()
            .clone();
        assert_eq!(inst.linear, p.linear);
        assert!((0..3).all(|a| (p.origin[a] - sw.centre[a] as f64).abs() < 1e-4));
        let original = points(&body.meshes[inst.mesh as usize]);
        let face = original[0][0];
        let radius = original
            .iter()
            .map(|p| p[1].abs().max(p[2].abs()))
            .fold(0f32, f32::max);
        let rim = sw
            .parts
            .iter()
            .map(|&i| &src.parts[i as usize])
            .find(|p| p.name == "rim")
            .unwrap();
        let shape = points(&src.meshes[rim.mesh as usize]);
        let scale = radius / shape.iter().map(|p| p[1].hypot(p[2])).fold(0f32, f32::max);
        let edge = shape.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
        let mut brake = src.meshes[p.mesh as usize].clone();
        let mut xyz = points(&brake);
        for p in &mut xyz {
            p[0] = face - 0.001 + (p[0] - edge) * scale;
            p[1] *= scale;
            p[2] *= scale;
            assert!(p.iter().all(|v| v.is_finite()) && p[0] < face && p[0] > -face);
        }
        let ids: Vec<usize> = match &brake.indices {
            Indices::U16(v) => v.iter().map(|a| *a as usize).collect(),
            Indices::U32(v) => v.iter().map(|a| *a as usize).collect(),
        };
        let uv = brake.uvs.as_mut().unwrap();
        let mut used = std::collections::BTreeSet::new();
        let mut disc = 0;
        let mut pad = 0;
        for r in &mut brake.ranges {
            assert_eq!(r.count, 6);
            let vertices = &ids[r.first as usize..][..6];
            let centred = (1..=2).all(|a| {
                let lo = vertices
                    .iter()
                    .map(|&i| xyz[i][a])
                    .fold(f32::INFINITY, f32::min);
                let hi = vertices
                    .iter()
                    .map(|&i| xyz[i][a])
                    .fold(f32::NEG_INFINITY, f32::max);
                (lo + hi).abs() < 0.005 * (hi - lo)
            });
            let y0 = 16 + 12 * (w.place as usize / 2);
            let (x0, y0, n) = if centred {
                disc += 1;
                (40, y0, 8)
            } else {
                pad += 1;
                (40 + (pad - 1) * 4, y0 + 8, 4)
            };
            let tr = src.materials[r.material as usize].texture.unwrap();
            let tex = &t.textures[tr.texture as usize];
            for y in 0..n {
                for x in 0..n {
                    let mut c = texel(
                        tex,
                        (tr.palette + r.band) as usize,
                        [(x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32],
                    );
                    c[3] = if c[3] > 15 { 110 } else { 0 };
                    let offset = 4 * ((y0 + y) * 48 + x0 + x);
                    if let Some(last) = populated.insert(offset, c) {
                        assert_eq!(last, c, "left/right brake mismatch");
                    }
                    pic[offset..offset + 4].copy_from_slice(&c);
                }
            }
            for i in vertices
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>()
            {
                assert!(used.insert(i));
                for a in 0..2 {
                    uv[i][a] = ([x0, y0][a] as f32
                        + (uv[i][a] * n as f32).clamp(0.5, n as f32 - 0.5))
                        / 48.;
                }
            }
            r.material = (body.materials.len() - 1) as u32;
            r.band = 0;
        }
        assert_eq!((disc, pad), (1, 2));
        brake.positions = Positions::F32(xyz);
        inst.mesh = body.meshes.len() as u32;
        body.meshes.push(brake);
        body.parts.push(inst);
    }
}
fn adapt(host: &mut Car, textures: &mut TexSet, donor: &Car, dt: &TexSet) -> Vec<u8> {
    let facts = donor
        .draw
        .as_ref()
        .filter(|d| d.title == DrawTitle::Gt4)
        .expect("not GT4");
    assert!(host.draw.is_none() && host.visual.wheels.len() == 4 && donor.visual.wheels.len() == 4);
    let set = &mut host.visual.body;
    let src = &donor.visual.body;
    let tex_id = textures.textures.len() as u32;
    let mut zero = dt.textures[0].clone();
    zero.name = "empty preview layer".into();
    zero.width = 48;
    zero.height = 48;
    zero.pixels = Pixels::Rgba8(vec![0; 48 * 48 * 4]);
    zero.mips = false;
    textures.textures.push(zero);
    let mut picture: Option<Vec<u8>> = None;
    for k in 0..4 {
        let w = host.visual.wheels.iter().find(|w| w.place == k).unwrap();
        let sw = donor.visual.wheels.iter().find(|w| w.place == k).unwrap();
        let mut hubs = set.parts.iter().filter(|p| {
            p.name == "hub" && (0..3).all(|a| (p.origin[a] - w.centre[a] as f64).abs() < 1e-4)
        });
        let mut inst = hubs.next().expect("no original hub").clone();
        assert!(hubs.next().is_none());
        let mut rims = sw.parts.iter().map(|&i| i as usize).filter(|&i| {
            facts.body.parts[i].role == PartRole::Rim && facts.body.parts[i].source == Some(4)
        });
        let rim = &src.parts[rims.next().expect("missing rim")];
        assert!(rims.next().is_none());
        let sign = if k % 2 == 0 { -1. } else { 1. };
        assert!(
            inst.linear == rim.linear
                && inst.linear == [[sign, 0., 0.], [0., 1., 0.], [0., 0., 1.]]
        );
        assert!((0..3).all(|a| (rim.origin[a] - sw.centre[a] as f64).abs() < 1e-4));
        let base = &set.meshes[inst.mesh as usize];
        let old = points(base);
        let plane = old[0][0];
        assert!(plane > 0. && old.iter().all(|p| (p[0] - plane).abs() < 1e-5));
        let radius = old
            .iter()
            .map(|p| p[1].abs().max(p[2].abs()))
            .fold(0f32, f32::max);
        let mut mat = set.materials[base.ranges[0].material as usize].clone();
        assert!(matches!(mat.alpha,Alpha::Clip{cutoff} if cutoff>=0.5));
        mat.name = "GT4 preview".into();
        mat.texture = Some(TexRef {
            texture: tex_id,
            palette: 0,
        });
        mat.variants.clear();
        mat.light = None;
        mat.alt = None;
        mat.reflection = None;
        mat.sampler = Sampler::Nearest;
        mat.wrap = [Wrap::Clamp; 2];
        mat.alpha = Alpha::Clip { cutoff: 0.2 };
        mat.double_sided = true;
        let mut mesh = src.meshes[rim.mesh as usize].clone();
        let mut xyz = points(&mesh);
        let mut lip = 0f32;
        let mut front = f32::NEG_INFINITY;
        let mut back = f32::INFINITY;
        for &[x, y, z] in &xyz {
            assert!([x, y, z].iter().all(|v| v.is_finite()));
            front = front.max(x);
            back = back.min(x);
            lip = lip.max(y.hypot(z))
        }
        assert!(radius > 0. && lip > 0. && back >= 0. && front > back);
        let scale = radius / lip;
        let cap = plane - 0.001;
        assert!(cap - (front - back) * scale > 0.);
        for p in &mut xyz {
            p[0] = cap + (p[0] - front) * scale;
            p[1] *= scale;
            p[2] *= scale;
        }
        mesh.positions = Positions::F32(xyz);
        let rgba = atlas(&mut mesh, donor, dt, set.materials.len() as u32);
        if let Some(prev) = &picture {
            assert_eq!(
                sha256(prev),
                sha256(&rgba),
                "axle-specific images unsupported"
            )
        } else {
            picture = Some(rgba);
        }
        let tris = mesh.ranges.iter().map(|d| d.count / 3).sum::<u32>();
        println!(
            "corner={k} centre={:?} radius={radius:.6} face={cap:.6} scale={scale:.6} triangles={tris}",
            w.centre
        );
        set.materials.push(mat);
        inst.mesh = set.meshes.len() as u32;
        set.meshes.push(mesh);
        set.parts.push(inst);
    }
    let mut sheet = picture.unwrap();
    brakes(host, donor, dt, &mut sheet);
    lining(host, textures);
    sheet
}
fn volume(path: &Path) -> Volume {
    let v = Volume::open(path).unwrap();
    assert!(v.rebuilt.is_none(), "refusing rebuilt index");
    v
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let image_only = a.get(6).is_some_and(|s| s == "--image-only");
    assert!(
        a.len() == 6 || (a.len() == 7 && image_only),
        "host-volume host-id donor-volume donor-id shop-code [--image-only]"
    );
    let root = std::env::current_dir().unwrap();
    assert!(root.join("WHEEL-LAB").is_file() && !root.join("game.exe").exists());
    let out = root.join("work");
    assert!(out.join("WHEEL-LAB").is_file() && !out.join("game.exe").exists());
    let host_path = PathBuf::from(&a[1]);
    let donor_path = PathBuf::from(&a[3]);
    for input in [&host_path, &donor_path] {
        assert_ne!(
            out.join("gt2").canonicalize().unwrap(),
            input.canonicalize().unwrap()
        )
    }
    let host = volume(&host_path);
    let donor = volume(&donor_path);
    let id = &a[2];
    let src = &a[4];
    assert!(id.starts_with("gt2-") && src.starts_with("gt4-"));
    let ck = key(id, Kind::Car);
    let tk = key(id, Kind::TexSet);
    let wk = key(GT2_WHEELS_ID, Kind::TexSet);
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
    assert_eq!(hc.id, *id);
    assert_eq!(dc.id, *src);
    let mut pics = host.read_record::<TexSet>(&wk).unwrap().unwrap();
    let slot = pics
        .textures
        .iter_mut()
        .find(|t| t.name == a[5])
        .expect("unknown wheel");
    assert_eq!((slot.width, slot.height), (48, 48));
    let wheels = hc.visual.wheels.clone();
    let image = adapt(&mut hc, &mut ht, &dc, &dt);
    println!(
        "{} <- {}, {} active image texels for {}",
        id,
        src,
        image.chunks_exact(4).filter(|px| px[3] > 0).count(),
        a[5]
    );
    slot.pixels = Pixels::Rgba8(image);
    assert_eq!(wheels, hc.visual.wheels);
    let mut changes = BTreeMap::from([
        (ck.clone(), encode_blocks(&hc).unwrap()),
        (tk.clone(), encode_blocks(&ht).unwrap()),
        (wk.clone(), encode_blocks(&pics).unwrap()),
    ]);
    let mut files: BTreeMap<u32, Contents> = BTreeMap::new();
    for k in changes.keys() {
        files.entry(host.find(k).unwrap().file).or_default();
    }
    if image_only {
        changes.remove(&ck);
        changes.remove(&tk);
        hc = host.read_record::<Car>(&ck).unwrap().unwrap();
        ht = host.read_record::<TexSet>(&tk).unwrap().unwrap();
        println!("Control: unchanged recipient model and texture table, identical shop image");
    }
    for i in 0..host.index.len() {
        let row = host.index.row(i);
        if let Some(rows) = files.get_mut(&row.file) {
            let read = host.read_row(&row).unwrap();
            let e = read.entry;
            let payload = if let Some(value) = changes.remove(&e.key) {
                stored(&value, e.kind_version, 3).unwrap()
            } else {
                Stored {
                    bytes: read.bytes,
                    kind_version: e.kind_version,
                    unpacked: e.unpacked,
                    sha_unpacked: e.sha_unpacked,
                }
            };
            rows.insert(e.key, payload);
        }
    }
    assert!(changes.is_empty() && files.len() == 2);
    let installer = ovol::io::Installer::begin(
        &out,
        VolumeName::Gt2,
        ovol::io::Writer::Install,
        &LockNote {
            whole: false,
            ids: vec![id.clone(), GT2_WHEELS_ID.into()],
        },
    )
    .unwrap();
    for (n, rows) in files {
        let path = &host.index.files()[n as usize].path;
        assert!(*path == "base.ovf" || *path == format!("cars/{id}.ovf"));
        println!("{path} {} bytes", installer.put(path, &rows).unwrap());
    }
    installer.commit().unwrap();
    let check = volume(&out.join("gt2"));
    assert!(check.read_record::<Car>(&ck).unwrap().unwrap() == hc);
    assert!(check.read_record::<TexSet>(&tk).unwrap().unwrap() == ht);
    assert!(check.read_record::<TexSet>(&wk).unwrap().unwrap() == pics);
    assert_eq!(host.index.len(), check.index.len());
    for i in 0..host.index.len() {
        let old = host.index.entry(&host.index.row(i));
        if old.key != tk && old.key != ck && old.key != wk {
            let new = check.index.entry(&check.find(&old.key).unwrap());
            assert_eq!(old.sha_unpacked, new.sha_unpacked);
        }
    }
    println!(
        "checked {} keys; image_only={image_only}",
        check.index.len()
    );
}
