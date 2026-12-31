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

fn template(hc: &mut Car, ht: &mut TexSet) {
    let wheels = hc.visual.wheels.clone();
    assert!(wheels.len() == 4 && hc.draw.is_none());
    let original = hc.visual.body.parts.len();
    let set = &mut hc.visual.body;
    for w in &wheels {
        let mut p = set.parts[..original]
            .iter()
            .find(|p| {
                p.name == "hub" && (0..3).all(|i| (p.origin[i] - w.centre[i] as f64).abs() < 0.001)
            })
            .unwrap()
            .clone();
        let mut m = set.meshes[p.mesh as usize].clone();
        let pts = points(&m);
        let plane = pts[0][0];
        let radius = pts
            .iter()
            .map(|q| q[1].abs().max(q[2].abs()))
            .fold(0., f32::max);
        assert!(plane > 0. && radius > 0. && pts.iter().all(|q| (q[0] - plane).abs() < 1e-5));
        let mut tex = ht.textures[0].clone();
        tex.width = 64;
        tex.height = 81;
        tex.mips = false;
        tex.name = format!("carrier-{}", w.place);
        let mut pixels = vec![0u8; 64 * 81 * 4];
        pixels[20480..20484].copy_from_slice(b"GW7\0");
        pixels[20484] = w.place;
        tex.pixels = Pixels::Rgba8(pixels);
        let mut mat = set.materials[m.ranges[0].material as usize].clone();
        mat.texture = Some(TexRef {
            texture: ht.textures.len() as u32,
            palette: 0,
        });
        ht.textures.push(tex);
        mat.name = "Wheel".into();
        mat.variants.clear();
        mat.light = None;
        mat.alt = None;
        mat.reflection = None;
        mat.sampler = Sampler::Nearest;
        mat.wrap = [Wrap::Clamp; 2];
        mat.alpha = Alpha::Clip { cutoff: 0.16 };
        mat.double_sided = true;
        m.name = "Geometry carrier".into();
        // Reserve the bounded triangle list. Keep native plane and radius
        // in each vertex. A draw reads only the current design's payload.
        const N: u16 = 1023;
        m.positions = Positions::F32(vec![[plane, radius, 0.]; N as usize]);
        m.normals = None;
        m.colors = None;
        m.extra.clear();
        m.uvs = Some((0..N).map(|i| [i as f32, -73.]).collect());
        m.indices = Indices::U16((0..N).collect());
        m.ranges.truncate(1);
        m.ranges[0].first = 0;
        m.ranges[0].count = N as u32;
        m.ranges[0].band = 0;
        m.ranges[0].material = set.materials.len() as u32;
        set.materials.push(mat);
        p.mesh = set.meshes.len() as u32;
        set.meshes.push(m);
        set.parts.push(p);
    }
    lining(hc, ht);
    // The race sizes all hub parts by the last hub per axle. Leave the
    // recipient's own hub last and expose the intact outer tread's bounds.
    let set = &mut hc.visual.body;
    assert_eq!(
        set.parts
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
}
fn volume(path: &Path) -> Volume {
    let v = Volume::open(path).unwrap();
    assert!(v.rebuilt.is_none(), "refusing rebuilt index");
    v
}

fn main() {
    let root = std::env::current_dir().unwrap();
    let out = root.join("work");
    assert!(out.join("WHEEL-LAB").is_file() && root.join("WHEEL-LAB").is_file());
    let host = volume(&root.join("game/content/gt2/gt2"));
    let wk = key(GT2_WHEELS_ID, Kind::TexSet);
    let dbk = key(CARS_ID, Kind::Gt2Classic);
    let mut pics = host.read_record::<TexSet>(&wk).unwrap().unwrap();
    let mut classic = host.read_record::<Gt2Classic>(&dbk).unwrap().unwrap();
    let db = classic.cars.as_mut().unwrap();
    let stock = cardb::wheels::sold(db);
    let mut normal = BTreeMap::new();
    for w in &stock {
        let r = db.wheel[w.row as usize];
        *normal.entry((r.variant, r.variant_rm)).or_insert(0) += 1;
    }
    eprintln!("native spacing {:?}", normal);
    let last = stock.last().unwrap().id;
    let spacing = db.wheel[stock[0].row as usize];
    let mut changes = BTreeMap::new();
    let mut active = Vec::new();
    if std::env::args().any(|a| a == "--carriers") {
        for file in host.index.files() {
            let Some(id) = file
                .path
                .strip_prefix("cars/")
                .and_then(|p| p.strip_suffix(".ovf"))
            else {
                continue;
            };
            let ck = key(id, Kind::Car);
            let tk = key(id, Kind::TexSet);
            let Some(Ok(mut hc)) = host.read_record::<Car>(&ck) else {
                continue;
            };
            let Some(Ok(mut ht)) = host.read_record::<TexSet>(&tk) else {
                continue;
            };
            let Ok(_) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                template(&mut hc, &mut ht)
            })) else {
                eprintln!("unavailable {id}");
                continue;
            };
            active.push(id.to_string());
            changes.insert(ck, encode_blocks(&hc).unwrap());
            changes.insert(tk, encode_blocks(&ht).unwrap());
        }
        eprintln!("carriers {}", active.len());
        std::fs::write("carriers.txt", active.join("\n")).unwrap();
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

    let list = std::fs::read_to_string("allocation.txt").unwrap();
    let mut live = stock.len();
    for (slot, line) in list.lines().enumerate() {
        let (address, label) = line.split_once(' ').unwrap();
        let addr = address.parse::<u32>().unwrap();
        assert!(addr > last && addr & 0x1f00 == 0 && db.wheel.len() < 65535);
        if label == "-" {
            db.wheel.push(DbWheel { id: 0, ..spacing });
            continue;
        }
        let code = cardb::wheels::key_of(addr).unwrap().to_string();
        assert!(db.wheel.iter().all(|r| r.id != addr));
        if !label.starts_with("view/") {
            let px = faces.get(label).unwrap();
            let mut pic = pics.textures[0].clone();
            pic.name = code;
            pic.pixels = Pixels::Rgba8(px.to_vec());
            if label.starts_with("retail2/3/") || label.starts_with("retail2/4/") {
                let mut thumb = pic.clone();
                thumb.name = cardb::wheels::key_of(addr - 1).unwrap().to_string();
                pics.textures.push(thumb);
                let mut token = vec![0u8; 9216];
                token[9208..9212].copy_from_slice(b"GW5\0");
                token[9212..].copy_from_slice(&(live as u32).to_le_bytes());
                pic.pixels = Pixels::Rgba8(token);
            }
            pics.textures.push(pic);
        }
        db.wheel.push(DbWheel {
            id: addr,
            ..spacing
        });
        live += 1;
        println!("slot {slot} {addr}");
    }
    let after = cardb::wheels::sold(db);
    assert_eq!(&after[..stock.len()], stock);
    assert_eq!(after.len(), live);
    for w in after {
        println!("address {} {}", w.id, cardb::wheels::key_of(w.id).unwrap());
    }
    changes.insert(wk.clone(), encode_blocks(&pics).unwrap());
    changes.insert(dbk.clone(), encode_blocks(&classic).unwrap());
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

    assert!(changes.is_empty());
    active.push(GT2_WHEELS_ID.to_owned());
    let installer = ovol::io::Installer::begin(
        &out,
        VolumeName::Gt2,
        ovol::io::Writer::Install,
        &LockNote {
            whole: false,
            ids: active,
        },
    )
    .unwrap();
    for (n, rows) in files {
        let path = &host.index.files()[n as usize].path;
        assert!(*path == "base.ovf" || *path == "classic.ovf" || path.starts_with("cars/"));
        installer.put(path, &rows).unwrap();
    }
    installer.commit().unwrap();
    let check = volume(&out.join("gt2"));
    assert_eq!(host.index.len(), check.index.len());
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
    assert!(check.read_record::<TexSet>(&wk).unwrap().unwrap() == pics);
}
