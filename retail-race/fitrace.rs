//! Disposable retail mesh-to-race experiment. Never writes to either input volume.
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
mod facts;
include!("probe.rs");
use ovol::models::records::{
    gt2_classic::{CARS_ID, Gt2Classic},
    gt2_rows::DbWheel,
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
fn atlas(thumb: &mut Vec<u8>, m: &mut Mesh, c: &Car, t: &TexSet, mat: u32) -> Vec<u8> {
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
        let (x0, w, h) = if j == big {
            (0, 40, 48)
        } else {
            assert!(
                (hi[0] - lo[0]) * (hi[1] - lo[1]) < 0.1,
                "two full UV domains"
            );
            (40, 8, 16)
        };
        let tex = &t.textures[tr.texture as usize];
        if j == big && thumb.is_empty() {
            for y in 0..48 {
                for x in 0..48 {
                    let q = [(x as f32 + 0.5) / 48., (y as f32 + 0.5) / 48.];
                    let col = texel(
                        tex,
                        (tr.palette + band) as usize,
                        std::array::from_fn(|a| lo[a] + q[a] * (hi[a] - lo[a])),
                    );
                    thumb.extend(col);
                }
            }
        }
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
// Small radial clearance within the original hub. Same scale for brake and rim.
const FACE_FRACTION: f32 = 0.98;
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
        let scale =
            radius * FACE_FRACTION / shape.iter().map(|p| p[1].hypot(p[2])).fold(0f32, f32::max);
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
        let mut disc_start = None;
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
                disc_start = Some(r.first);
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
        // A GT2 hub spins. Keep the donor rotor at its measured depth. A fixed
        // caliper needs a separate steer-only transform. No spinning pads.
        let first = disc_start.unwrap() as usize;
        brake.ranges.retain(|r| r.first as usize == first);
        brake.ranges[0].first = 0;
        brake.indices = match brake.indices {
            Indices::U16(v) => Indices::U16(v[first..first + 6].to_vec()),
            Indices::U32(v) => Indices::U32(v[first..first + 6].to_vec()),
        };
        inst.mesh = body.meshes.len() as u32;
        body.meshes.push(brake);
        body.parts.push(inst);
    }
}
// 48 visible rows plus a private control row. No stock wheel or setup bits are tags.
fn layer(mut tex: Texture, color: [u8; 4], selector: u32) -> Texture {
    tex.width = 48;
    tex.height = 49;
    tex.name = "preview layer".into();
    tex.mips = false;
    let mut pixels = color.repeat(48 * 49);
    pixels[9216..9220].copy_from_slice(b"GW5\0");
    pixels[9220..9224].copy_from_slice(&selector.to_le_bytes());
    tex.pixels = Pixels::Rgba8(pixels);
    tex
}
// Keep the original uniformly coloured GT2 lining except during donor previews.
fn lining(c: &mut Car, t: &mut TexSet) {
    let body = &mut c.visual.body;
    let mut count = 0;
    for inst in &mut body.parts {
        if inst.name != "lod0 tread" {
            continue;
        }
        count += 1;
        inst.name = "hub".into();
        let mut inner = body.meshes[inst.mesh as usize].clone();
        let uv = inner.uvs.as_mut().unwrap();
        let coord = uv[0];
        assert!(uv.iter().all(|q| *q == coord));
        for r in &mut inner.ranges {
            let mut m = body.materials[r.material as usize].clone();
            assert!(matches!(m.alpha,Alpha::Clip{cutoff} if cutoff>=0.5));
            let tr = m.texture.unwrap();
            let original = &t.textures[tr.texture as usize];
            let color = texel(original, (tr.palette + r.band) as usize, coord);
            for v in &m.variants {
                assert_eq!(
                    color,
                    texel(
                        &t.textures[v.texture as usize],
                        (v.palette + r.band) as usize,
                        coord
                    ),
                    "variant-dependent lining"
                );
            }
            let idx = t.textures.len() as u32;
            t.textures.push(layer(original.clone(), color, 0));
            m.texture = Some(TexRef {
                texture: idx,
                palette: 0,
            });
            m.variants.clear();
            m.light = None;
            m.sampler = Sampler::Nearest;
            r.band = 0;
            r.material = body.materials.len() as u32;
            body.materials.push(m);
        }
        // Read the transparent selector corner rather than a coloured spoke.
        uv.fill([47.5 / 48., 47.5 / 49.]);
        inst.mesh = body.meshes.len() as u32;
        body.meshes.push(inner);
    }
    assert_eq!(count, 4);
}
fn adapt(
    selector: u32,
    thumb: &mut Vec<u8>,
    original: usize,
    host: &mut Car,
    textures: &mut TexSet,
    donor: &Car,
    dt: &TexSet,
) -> Vec<u8> {
    let facts = donor
        .draw
        .as_ref()
        .filter(|d| d.title == DrawTitle::Gt4)
        .expect("not GT4");
    assert!(host.draw.is_none() && host.visual.wheels.len() == 4 && donor.visual.wheels.len() == 4);
    let set = &mut host.visual.body;
    let src = &donor.visual.body;
    let tex_id = textures.textures.len() as u32;
    textures
        .textures
        .push(layer(dt.textures[0].clone(), [0; 4], selector));
    let mut picture: Option<Vec<u8>> = None;
    for k in 0..4 {
        let w = host.visual.wheels.iter().find(|w| w.place == k).unwrap();
        let sw = donor.visual.wheels.iter().find(|w| w.place == k).unwrap();
        let mut hubs = set.parts.iter().take(original).filter(|p| {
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
        mat.double_sided = false;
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
        let scale = radius * FACE_FRACTION / lip;
        let cap = plane - 0.001;
        assert!(cap - (front - back) * scale > 0.);
        for p in &mut xyz {
            p[0] = cap + (p[0] - front) * scale;
            p[1] *= scale;
            p[2] *= scale;
        }
        mesh.positions = Positions::F32(xyz);
        println!(
            "mesh {} source={} vertices={} depth_mm={:.3} diameter_mm={:.3}",
            donor.id,
            rim.mesh,
            points(&mesh).len(),
            (front - back) * scale * 1000.,
            lip * scale * 2000.
        );
        let rgba = atlas(thumb, &mut mesh, donor, dt, set.materials.len() as u32);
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
    sheet
}
fn volume(path: &Path) -> Volume {
    let v = Volume::open(path).unwrap();
    assert!(v.rebuilt.is_none(), "refusing rebuilt index");
    v
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("--inspect") {
        return inspect(&a[1..]);
    }
    assert!(
        a.len() == 6,
        "host-volume host-id donor-volume first-key second-key"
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
    assert!(id.starts_with("gt2-") && a[4] != a[5]);
    let ck = key(id, Kind::Car);
    let tk = key(id, Kind::TexSet);
    let wk = key(GT2_WHEELS_ID, Kind::TexSet);
    let mut hc = host.read_record::<Car>(&ck).unwrap().unwrap();
    let mut ht = host.read_record::<TexSet>(&tk).unwrap().unwrap();
    assert_eq!(hc.id, *id);
    let mut pics = host.read_record::<TexSet>(&wk).unwrap().unwrap();
    let dbk = key(CARS_ID, Kind::Gt2Classic);
    let mut classic = host.read_record::<Gt2Classic>(&dbk).unwrap().unwrap();
    let db = classic.cars.as_mut().unwrap();
    let stock = cardb::wheels::sold(db);
    let num = cardb::ids::CarId::from_code(id.strip_prefix("gt2-").unwrap())
        .unwrap()
        .0;
    let spacing = db.wheel[cardb::build::car_row(db, num).unwrap().part_wheel as usize];
    let last = stock.last().unwrap().id;
    let wheels = hc.visual.wheels.clone();
    let original = hc.visual.body.parts.len();
    for (slot, identity) in a[4..].iter().enumerate() {
        let src = identity.rsplit('/').next().unwrap();
        assert!(src.starts_with("gt4-"));
        let dc = donor
            .read_record::<Car>(&key(src, Kind::Car))
            .expect("missing donor")
            .expect("damaged donor record");
        let dt = donor
            .read_record::<TexSet>(&key(src, Kind::TexSet))
            .expect("missing donor textures")
            .expect("damaged donor textures");
        assert_eq!(dc.id, src);
        let digest = facts::signature(&dc, &dt)
            .expect("invalid geometry")
            .iter()
            .map(|n| format!("{n:02x}"))
            .collect::<String>();
        assert_eq!(
            identity,
            &format!("retail2/4/0/{digest}/{src}"),
            "unrecognized or changed donor"
        );
        let start = hc.visual.body.meshes.len();
        let begin_parts = hc.visual.body.parts.len();
        let mut thumb = vec![];
        let mut tile = adapt(
            slot as u32 + 1,
            &mut thumb,
            original,
            &mut hc,
            &mut ht,
            &dc,
            &dt,
        );
        if std::env::var("RIM_TEST").as_deref() == Ok("rotor-only") {
            // Negative control. No change to any shop address, texture, brake or wheel transform.
            assert_eq!(hc.visual.body.parts.len(), begin_parts + 8);
            hc.visual.body.parts.drain(begin_parts..begin_parts + 4);
        }
        for m in &mut hc.visual.body.meshes[start..] {
            for uv in m.uvs.as_mut().unwrap() {
                uv[1] *= 48. / 49.;
            }
        }
        tile[9208..9212].copy_from_slice(b"GW5\0");
        tile[9212..].copy_from_slice(&(slot as u32 + 1).to_le_bytes());
        let (candidate, code) = (1..1000)
            .filter_map(|n| {
                let c = (last & 0xf0000000) | (n << 16) | u32::from(b'x');
                let code = cardb::wheels::key_of(c)?.to_string();
                (c > last
                    && !db.wheel.iter().any(|r| r.id == c)
                    && !pics.textures.iter().any(|t| t.name == code))
                .then_some((c, code))
            })
            .next()
            .expect("no free menu address");
        let mut tex = pics.textures[0].clone();
        assert_eq!((tex.width, tex.height), (48, 48));
        println!(
            "{} <- {} {} spacing normal={} rm={}",
            id, src, code, spacing.variant, spacing.variant_rm
        );
        assert_eq!(thumb.len(), 48 * 48 * 4);
        let preview_id = (candidate & !0xff) | u32::from(b'p');
        let preview_name = cardb::wheels::key_of(preview_id).unwrap().to_string();
        assert!(
            !db.wheel.iter().any(|r| r.id == preview_id)
                && !pics.textures.iter().any(|t| t.name == preview_name)
        );
        let mut icon = tex.clone();
        icon.name = preview_name;
        icon.pixels = Pixels::Rgba8(thumb);
        pics.textures.push(icon);
        tex.name = code;
        tex.pixels = Pixels::Rgba8(tile);
        pics.textures.push(tex);
        db.wheel.push(DbWheel {
            id: candidate,
            ..spacing
        });
    }
    // Only stage design keys from the freshly decoded, local picture index.
    let mut bank = std::fs::read("faces.dat").expect("run plates first");
    if let Ok(gt1) = std::fs::read("first.dat") {
        bank.extend(gt1);
    }
    let mut faces = BTreeMap::new();
    let mut bytes = &bank[..];
    while !bytes.is_empty() {
        let n = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        assert!((69..=300).contains(&n));
        let k = std::str::from_utf8(&bytes[4..4 + n]).unwrap();
        let (pixels, tail) = bytes[4 + n..].split_at(48 * 48 * 4);
        assert!(faces.insert(k, pixels).is_none());
        bytes = tail;
    }
    let first = (db.wheel.last().unwrap().id >> 16 & 4095) + 1;
    let mut free = (first..1000).flat_map(|n| {
        (b'a'..=b'z')
            .filter(|ch| *ch != b'x' && *ch != b'p')
            .map(move |ch| (last & 0xf0000000) | (n << 16) | u32::from(ch))
    });
    let list = std::fs::read_to_string("addresses.txt").unwrap();
    for label in list.lines() {
        let addr = free.next().expect("no address space");
        let code = cardb::wheels::key_of(addr).unwrap().to_string();
        assert!(
            addr & 0x1f00 == 0
                && db.wheel.iter().all(|r| r.id != addr)
                && pics.textures.iter().all(|t| t.name != code)
        );
        if !label.starts_with("view/") {
            let image = faces.get(label).expect("unknown design");
            assert!(&image[9208..9212] != b"GW5\0");
            let mut rgba = image.to_vec();
            if label.starts_with("retail2/3/") || label.starts_with("retail2/4/") {
                // Clear the old GT2 inner lining behind an open rim picture.
                // Reserve only empty corner pixels and never activate a mesh.
                assert_eq!((rgba[9211], rgba[9215]), (0, 0));
                rgba[9208..9212].copy_from_slice(b"GW5\0");
                rgba[9212..].copy_from_slice(&0xffffff_u32.to_le_bytes());
            }
            let mut tex = pics.textures[0].clone();
            tex.name = code;
            tex.pixels = Pixels::Rgba8(rgba);
            pics.textures.push(tex);
        }
        db.wheel.push(DbWheel {
            id: addr,
            ..spacing
        });
    }
    let after = cardb::wheels::sold(db);
    assert_eq!(&after[..stock.len()], stock);
    assert_eq!(after.len(), stock.len() + 2 + list.lines().count());
    for w in after {
        println!("address {} {}", w.id, cardb::wheels::key_of(w.id).unwrap());
    }

    lining(&mut hc, &mut ht);
    // The race sizes all hub parts by the last hub per axle. Leave the
    // recipient's own hub last and expose the intact outer tread's bounds.
    let set = &mut hc.visual.body;
    assert_eq!(
        set.parts[..original]
            .iter()
            .filter(|p| p.name == "lod0 tread outside")
            .count(),
        4
    );
    for i in 0..original {
        if set.parts[i].name == "lod0 tread outside" {
            set.parts[i].name = "lod0 tread shell".into();
        }
    }
    for w in &wheels {
        let at = |i: usize| {
            set.parts[i].name == "hub"
                && set.parts[i].lod.is_none()
                && (0..3).all(|a| (set.parts[i].origin[a] - w.centre[a] as f64).abs() < 1e-4)
        };
        let original_hub = (0..original).find(|&i| at(i)).unwrap();
        let last = (original..set.parts.len()).rfind(|&i| at(i)).unwrap();
        assert!(
            wheels
                .iter()
                .all(|w| !w.parts.contains(&(original_hub as u32)))
        );
        set.parts.swap(original_hub, last);
    }
    assert_eq!(wheels, hc.visual.wheels);
    let mut changes = BTreeMap::from([
        (ck.clone(), encode_blocks(&hc).unwrap()),
        (tk.clone(), encode_blocks(&ht).unwrap()),
        (wk.clone(), encode_blocks(&pics).unwrap()),
        (dbk.clone(), encode_blocks(&classic).unwrap()),
    ]);
    let mut files: BTreeMap<u32, Contents> = BTreeMap::new();
    for k in changes.keys() {
        files.entry(host.find(k).unwrap().file).or_default();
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
    assert!(changes.is_empty() && files.len() == 3);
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
        assert!(*path == "base.ovf" || *path == "classic.ovf" || *path == format!("cars/{id}.ovf"));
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
        if old.key != tk && old.key != ck && old.key != wk && old.key != dbk {
            let new = check.index.entry(&check.find(&old.key).unwrap());
            assert_eq!(old.sha_unpacked, new.sha_unpacked);
        }
    }
    assert_eq!(
        check
            .read_record::<Gt2Classic>(&dbk)
            .unwrap()
            .unwrap()
            .cars
            .unwrap()
            .wheel,
        classic.cars.unwrap().wheel
    );
    println!("checked {} keys", check.index.len());
}
