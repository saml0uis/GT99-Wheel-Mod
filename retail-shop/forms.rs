//! Private 48x48 face cache builder. Only for the marked retail lab. Never distribute the bank.
use ovol::{
    io::Ovol,
    models::{
        container::kind::Kind,
        records::{
            car::Car,
            texture::{GT2_WHEELS_ID, TexSet},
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
#[path = "../retail-views/facts.rs"]
mod facts;
use facts::envelope;
use facts::signature;
use ovol::models::records::{
    mesh::{Indices, Mesh, Positions},
    texture::{Pixels, Texture},
};
use ovol::{
    format::{codec::encode_blocks, sha256},
    io::Volume,
    models::{container::key::Key, records::origin::Origin},
};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Entry {
    pub title: usize,
    pub label: String,
    pub maker: String,
    pub code: String,
    pub aliases: String,
    pub key: String,
    model: Option<Key>,
    pub kind: &'static str,
}
struct Library {
    vol: Vec<Option<Ovol>>,
    rows: Vec<Entry>,
    templates: BTreeMap<usize, (String, Option<Key>)>,
}
type Res<T> = Result<T, String>;
fn raw(o: &Ovol, k: &Key) -> Res<Vec<u8>> {
    o.unpacked(k)
        .ok_or("source missing")?
        .map_err(|e| e.to_string())
}
fn sources(v: &Volume, title: usize) -> BTreeMap<String, Key> {
    let mut out = BTreeMap::new();
    let idx = &v.index;
    for i in 0..idx.len() {
        let r = idx.row(i);
        let id = idx.id(r.id);
        if r.kind != Kind::Origin.tag()
            || !id.contains("-disc-")
            || !["wheel", "car-files", "car-lod"]
                .iter()
                .any(|s| id.ends_with(s))
        {
            continue;
        }
        if let Ok(origin) = v.read_record_row::<Origin>(&r) {
            for (j, input) in origin.inputs.iter().enumerate() {
                let path = input.name.strip_prefix("GT4.VOL/").unwrap_or(&input.name);
                if path.starts_with("wheel/")
                    || path.starts_with(if title == 3 { "cars/day/" } else { "car/lod/" })
                {
                    out.insert(
                        path.to_string(),
                        Key {
                            id: id.into(),
                            kind: Kind::Source.tag(),
                            sub: j as u32,
                        },
                    );
                }
            }
        }
    }
    out
}
// Cache metadata and hashes only. Never use a cache entry to choose an asset path.
type Metadata = BTreeMap<String, ([u8; 32], String, String)>;
fn cache_path(v: &Volume, title: usize) -> Option<(std::path::PathBuf, [u8; 32])> {
    let mut bytes = std::fs::read(v.dir.join("index.ovi")).ok()?;
    bytes.extend(b"retail-meta-v3-bulk");
    let name = format!("retail-oem-gt{title}.json");
    Some((
        std::env::current_exe().ok()?.parent()?.join(name),
        sha256(&bytes),
    ))
}
fn read_metadata(path: &Option<(std::path::PathBuf, [u8; 32])>) -> Metadata {
    if let Some((file, key)) = path
        && file.metadata().is_ok_and(|m| m.len() < 4_000_000)
        && let Ok(b) = std::fs::read(file)
        && let Ok((k, v)) = serde_json::from_slice::<([u8; 32], Metadata)>(&b)
        && &k == key
    {
        return v;
    }
    Metadata::new()
}
fn save_metadata(path: &Option<(std::path::PathBuf, [u8; 32])>, rows: &Metadata) {
    if let Some((file, key)) = path
        && let Ok(bytes) = serde_json::to_vec(&(key, rows))
    {
        use std::io::Write;
        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        if let Ok(mut f) = std::fs::File::create_new(&tmp) {
            if f.write_all(&bytes).and_then(|_| f.sync_all()).is_ok() {
                drop(f);
                let _ = std::fs::rename(&tmp, file);
            }
        }
    }
}
fn inspect(v: &Volume, o: &Ovol, i: usize) -> Option<([u8; 32], String, String)> {
    let r = v.index.row(i);
    let id = v.index.id(r.id);
    let c = v.read_record_row::<Car>(&r).ok()?;
    if c.visual.wheels.len() != 4 || c.id != id {
        return None;
    }
    let t: TexSet = o.read_record(&key(id, Kind::TexSet))?.ok()?;
    let digest = signature(&c, &t)?;
    let name = c
        .description
        .names
        .iter()
        .find(|(k, _)| k.starts_with("en"))
        .or(c.description.names.first())
        .map_or(id, |p| p.1.as_str());
    Some((
        digest,
        name.to_owned(),
        c.description.maker.clone().unwrap_or_default(),
    ))
}

fn scan() -> Library {
    let root = std::env::var_os("WHEEL_CONTENT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::current_exe()
                .unwrap()
                .parent()
                .unwrap()
                .join("content")
        });
    let mut lib = Library {
        vol: (0..5).map(|_| None).collect(),
        rows: vec![],
        templates: BTreeMap::new(),
    };
    let mut seen = BTreeMap::<(usize, u8, [u8; 32]), usize>::new();
    for title in 1..=4 {
        if (title == 1) != std::env::args().any(|a| a == "--first") {
            continue;
        }
        let now = std::time::Instant::now();
        let Ok(o) = Ovol::open(&root.join(format!("gt{title}"))) else {
            continue;
        };
        let mut skip = 0;
        let mut same = 0;
        let mut counts = [0; 3];
        let mut add = |group: u8, digest: [u8; 32], mut entry: Entry| {
            let hash = digest
                .iter()
                .map(|n| format!("{n:02x}"))
                .collect::<String>();
            entry.key = format!("retail2/{title}/{group}/{hash}/{}", entry.code);
            if let Some(&at) = seen.get(&(title, group, digest)) {
                let prev = &mut lib.rows[at];
                prev.aliases.push_str(&format!(
                    " / {} {} {}",
                    entry.maker, entry.code, entry.label
                ));
                same += 1;
            } else {
                seen.insert((title, group, digest), lib.rows.len());
                lib.rows.push(entry);
                counts[group as usize] += 1;
            }
        };
        for (_, v) in &o.volumes {
            if v.rebuilt.is_some() {
                continue;
            }
            let files = sources(v, title);
            let path = cache_path(v, title);
            let mut metadata = read_metadata(&path);
            let before = metadata.len();
            let todo = (0..v.index.len())
                .filter(|&i| {
                    let r = v.index.row(i);
                    r.kind == Kind::Car.tag() && !metadata.contains_key(v.index.id(r.id))
                })
                .collect::<Vec<_>>();
            if todo.is_empty() && before == 0 {
                continue;
            }
            std::thread::scope(|scope| {
                let mut handles = vec![];
                for chunk in todo.chunks(todo.len().div_ceil(4).max(1)) {
                    let source = &o;
                    handles.push(scope.spawn(move || {
                        chunk
                            .iter()
                            .filter_map(|&i| {
                                inspect(v, source, i)
                                    .map(|entry| (v.index.id(v.index.row(i).id).to_owned(), entry))
                            })
                            .collect::<Metadata>()
                    }));
                }
                for h in handles {
                    if let Ok(m) = h.join() {
                        metadata.extend(m);
                    }
                }
            });
            eprintln!(
                "WHEEL GT{title} reused={before} inspected={} valid={}",
                todo.len(),
                metadata.len()
            );
            if before != metadata.len() {
                save_metadata(&path, &metadata)
            }
            for i in 0..v.index.len() {
                let r = v.index.row(i);
                if r.kind != Kind::Car.tag() {
                    continue;
                }
                let id = v.index.id(r.id);
                let Some((digest, name, maker)) = metadata.get(id) else {
                    skip += 1;
                    continue;
                };
                let digest = *digest;
                let code = id.split_once('-').map_or(id, |p| p.1);
                let path = if title == 3 {
                    format!("cars/day/{code}")
                } else {
                    format!("car/lod/{code}")
                };
                let template = files.get(&path).cloned();
                if title == 2 || template.is_some() {
                    lib.templates
                        .entry(title)
                        .or_insert_with(|| (id.into(), template));
                }

                add(
                    0,
                    digest,
                    Entry {
                        title,
                        label: name.replace('`', "'"),
                        maker: maker.clone(),
                        code: id.into(),
                        kind: "Stock",
                        model: None,
                        aliases: String::new(),
                        key: String::new(),
                    },
                );
            }
            if !lib.templates.contains_key(&title) {
                continue;
            }
            for (path, k) in &files {
                let prefix = if title == 4 { "wheel/lod/" } else { "wheel/" };
                let Some(code) = path.strip_prefix(prefix) else {
                    continue;
                };
                let Ok(bytes) = raw(&o, k) else {
                    skip += 1;
                    continue;
                };
                let mut digest = bytes.clone();
                let valid = if title == 4 {
                    let Some(menu) = files.get(&format!("wheel/menu/{code}")) else {
                        skip += 1;
                        continue;
                    };
                    let Ok(m) = raw(&o, menu) else {
                        skip += 1;
                        continue;
                    };
                    digest.extend(&m);
                    [&bytes, &m].iter().all(|b| {
                        use title_gt4::draw::{
                            mdls::Set,
                            walk::{Picks, model_draws},
                        };
                        let Ok(set) = title_gt4::vol::unpack(b).and_then(Set::new) else {
                            return false;
                        };
                        set.m.models > 0
                            && (0..set.m.models.min(4)).all(|j| {
                                model_draws(&set, j as usize, 0, &Picks::new())
                                    .is_ok_and(|(x, _)| !x.is_empty())
                            })
                    })
                } else {
                    use title_gt3::draw::{
                        files::{Model, Rd},
                        scene::all_draws,
                    };
                    bytes.starts_with(b"GTTW")
                        && Model::parse(&Rd(&bytes), 32).is_ok_and(|m| !all_draws(&m).is_empty())
                };
                if !valid {
                    skip += 1;
                    continue;
                }
                let prefix = code
                    .trim_start_matches('_')
                    .split(|x: char| x.is_ascii_digit())
                    .next()
                    .unwrap_or("")
                    .trim_end_matches('_')
                    .to_uppercase();
                let maker = if prefix.is_empty() {
                    "Unknown".into()
                } else {
                    prefix
                };
                add(
                    1,
                    sha256(&digest),
                    Entry {
                        title,
                        label: code.to_uppercase(),
                        maker,
                        code: code.into(),
                        kind: "Model",
                        model: Some(k.clone()),
                        aliases: String::new(),
                        key: String::new(),
                    },
                );
            }
        }
        if title == 2
            && let Some(Ok(hubs)) = o.read_record::<TexSet>(&key(GT2_WHEELS_ID, Kind::TexSet))
        {
            for h in hubs.textures {
                let name = h.name.clone();
                let mut h = h;
                h.name.clear();
                add(
                    2,
                    sha256(&encode_blocks(&h).expect("picture")),
                    Entry {
                        title,
                        label: name.to_uppercase(),
                        maker: name.chars().take(2).collect::<String>().to_uppercase(),
                        code: name.clone(),
                        kind: "Picture",
                        model: None,
                        aliases: String::new(),
                        key: String::new(),
                    },
                );
            }
        }
        eprintln!(
            "WHEEL GT{title} OEM/models/pictures={counts:?} duplicate={same} unavailable={skip} template={:?} {:?}",
            lib.templates.get(&title).map(|x| &x.0),
            now.elapsed()
        );
        lib.vol[title] = Some(o);
    }
    lib.rows
        .sort_by_key(|e| (e.title, e.maker == "OEM", e.maker.clone(), e.label.clone()));
    lib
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
fn load_set(lib: &Library, e: &Entry) -> Res<(Car, TexSet)> {
    let o = lib.vol[e.title].as_ref().ok_or("Volume missing")?;
    let template = lib.templates.get(&e.title);
    let name = if e.model.is_some() {
        &template.ok_or("missing carrier")?.0
    } else {
        &e.code
    };
    let mut c = o
        .read_record::<Car>(&key(name, Kind::Car))
        .ok_or("no car")?
        .map_err(|e| e.to_string())?;
    if let Some(set) = &e.model {
        let bytes = raw(o, set)?;
        let mut day = raw(
            o,
            template
                .and_then(|(_, k)| k.as_ref())
                .ok_or("No source model")?,
        )?;
        if e.title == 4 {
            use title_gt4::draw::{
                car::{CarRows, car},
                view::Axle,
            };
            let input = c
                .draw
                .as_ref()
                .and_then(|d| d.wheels.as_ref())
                .ok_or("No GT4 profile")?;
            let axle = |i: usize| Axle {
                z: input.axle_z_m[i],
                x: input.half_tread_m[i],
                inset: input.hub_inset_m[i],
                radius: input.tire_radius_m[i],
                width: input.tire_width_m[i],
                rim_radius: input.rim_radius_m[i],
            };
            let rows = CarRows {
                axles: Some((axle(0), axle(1))),
                ride: input.ride_height_m,
                ..Default::default()
            };
            let unpack = |b: &[u8]| title_gt4::vol::unpack(b).map_err(|e| e.to_string());
            day = unpack(&day)?;
            if day.len() < 56 || !day.starts_with(b"CAR4") {
                return Err("Invalid CAR4".into());
            }
            let rim = unpack(&bytes)?;
            let pos = day.len().next_multiple_of(16);
            day.resize(pos, 0);
            day.extend(rim);
            let size = day.len() as u32;
            day[8..12].copy_from_slice(&size.to_le_bytes());
            day[32..36].copy_from_slice(&(pos as u32).to_le_bytes());
            let drawing = car(&day, None, &rows).map_err(|e| e.to_string())?;
            c.visual = drawing.visual;
            c.draw = Some(drawing.draw);
            c.paint_lighting = drawing.paint_lighting;
            return Ok((c, drawing.textures));
        } else {
            use title_gt3::draw::{
                car::assemble,
                files::{CarFile, Model, Rd},
                view::{self, Axle, Hull},
            };
            if day.starts_with(&[0x1f, 0x8b]) {
                day = title_gt3::vol::inflate(&day).map_err(|e| e.to_string())?.0;
            }
            let mut file = CarFile::parse(&day).map_err(|e| e.to_string())?;
            file.wheel = Model::parse(&Rd(&bytes), 32).map_err(|e| e.to_string())?;
            let axle = |corner| -> Res<Axle> {
                let (xyz, radius, width) = envelope(&c, corner)?;
                let w = c
                    .visual
                    .wheels
                    .iter()
                    .find(|w| w.place == corner)
                    .ok_or("No wheel")?;
                let mesh = w
                    .parts
                    .iter()
                    .filter_map(|&j| c.visual.body.parts.get(j as usize))
                    .find(|p| p.name == "tire")
                    .and_then(|p| c.visual.body.meshes.get(p.mesh as usize))
                    .ok_or("No GT3 tyre opening")?;
                // The smallest nonzero radius on the outward sidewall is b
                // in view::tire. Ignore the inboard closure and its centre.
                let b = points(mesh)
                    .iter()
                    .filter(|p| p[0] > 0.)
                    .map(|p| p[1].hypot(p[2]))
                    .fold(f32::INFINITY, f32::min);
                let rim_radius = (b - 0.25 * radius) / 0.75;
                if !(0.0..radius).contains(&rim_radius) {
                    return Err("Invalid GT3 seat".into());
                }
                Ok(Axle {
                    z: xyz[2],
                    x: xyz[0].abs(),
                    inset: 0.,
                    radius,
                    rim_radius,
                    width,
                })
            };
            let v = view::build(&file, view::DAY, Some((axle(0)?, axle(2)?)), Hull::Out)
                .map_err(|e| e.to_string())?;
            let d = assemble(&[v], &[]).map_err(|e| e.to_string())?;
            c.visual = d.visual;
            c.paint_lighting = d.paint_lighting;
            c.draw = None;
            return Ok((c, d.textures));
        }
    }

    let t = o
        .read_record::<TexSet>(&key(name, Kind::TexSet))
        .ok_or("no pictures")?
        .map_err(|e| e.to_string())?;
    if signature(&c, &t).is_none_or(|d| {
        !e.key
            .contains(&d.iter().map(|n| format!("{n:02x}")).collect::<String>())
    }) {
        return Err("stale source".into());
    }
    Ok((c, t))
}
// Compile only validated donor render packets from installed records. No geometry in source.
use std::io::Write;
const SIZE: usize = 64 * 80 * 4;
fn ids(m: &Mesh) -> Vec<usize> {
    match &m.indices {
        Indices::U16(x) => x.iter().map(|i| *i as usize).collect(),
        Indices::U32(x) => x.iter().map(|i| *i as usize).collect(),
    }
}
fn packet(c: &Car, t: &TexSet, title: usize, k: u8) -> Res<(Vec<u8>, usize, usize, f32)> {
    let w = c
        .visual
        .wheels
        .iter()
        .find(|w| w.place == k)
        .ok_or("corner")?;
    let set = &c.visual.body;
    let part = |name: &str| {
        w.parts
            .iter()
            .map(|&i| &set.parts[i as usize])
            .find(|p| p.name == name)
    };
    let rim = part("rim").ok_or("rim")?;
    let mesh = &set.meshes[rim.mesh as usize];
    let pts = points(mesh);
    let lip = pts.iter().map(|p| p[1].hypot(p[2])).fold(0., f32::max);
    let edge = pts.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
    let depth = edge - pts.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
    if !(0.01..1.).contains(&lip) || depth < 0.0001 || depth > lip {
        return Err("flat or deep".into());
    }
    let mut image = vec![0u8; SIZE];
    let mut n = 0usize;
    let mut pads = 0;
    let mut discs = 0;
    for name in ["rim", "brake"] {
        let brake = name == "brake";
        let Some(node) = part(name) else {
            if title == 4 {
                return Err("missing brakes".into());
            }
            continue;
        };
        if !(0..3).all(|i| (node.origin[i] - w.centre[i] as f64).abs() < 0.001)
            || node.linear != rim.linear
        {
            return Err("pose".into());
        }
        let m = &set.meshes[node.mesh as usize];
        let idx = ids(m);
        let xyz = points(m);
        let uv = m.uvs.as_ref().ok_or("uv")?;
        let mut ranges = vec![];
        for r in &m.ranges {
            let mat = &set.materials[r.material as usize];
            let Some(tr) = mat.texture else { continue }; // GT3 reflection passes have no colour texture
            let tri = &idx[r.first as usize..][..r.count as usize];
            let bounds = |j: usize| {
                tri.iter()
                    .map(|&i| uv[i][j])
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), x| {
                        (a.min(x), b.max(x))
                    })
            };
            let (u, v) = (bounds(0), bounds(1));
            ranges.push((r, tr, tri, u, v));
        }
        ranges.sort_by(|a, b| {
            let area = |q: (f32, f32), p: (f32, f32)| (q.1 - q.0) * (p.1 - p.0);
            area(b.3, b.4).total_cmp(&area(a.3, a.4))
        });
        if (!brake && !(1..=2).contains(&ranges.len())) || (brake && ranges.len() != 3) {
            return Err("passes".into());
        }
        for (j, (r, tr, tri, u, v)) in ranges.into_iter().enumerate() {
            let tex = &t.textures[tr.texture as usize];
            let mut pad = false;
            let (x, y, a, b) = if !brake {
                if j == 0 {
                    (0, 0, 48, 48)
                } else {
                    (48, 0, 16, 24)
                }
            } else {
                if tri.len() != 6 {
                    return Err("brake topology".into());
                }
                let centre = (1..=2).all(|l| {
                    let low = tri.iter().map(|&i| xyz[i][l]).fold(f32::INFINITY, f32::min);
                    let high = tri
                        .iter()
                        .map(|&i| xyz[i][l])
                        .fold(f32::NEG_INFINITY, f32::max);
                    (high + low).abs() < (high - low) * 0.005
                });
                if centre {
                    discs += 1;
                    (48, 24, 16, 16)
                } else {
                    pad = true;
                    pads += 1;
                    if pads > 2 {
                        return Err("pad count".into());
                    }
                    (48 + 8 * (pads - 1), 40, 8, 8)
                }
            };
            if [u, v]
                .iter()
                .any(|(lo, hi)| !lo.is_finite() || !hi.is_finite() || hi - lo > 6.)
            {
                return Err("uv bounds".into());
            }
            let mat = &set.materials[r.material as usize];
            for py in 0..b {
                for px in 0..a {
                    let xy = std::array::from_fn(|l| {
                        let (lo, hi) = [u, v][l];
                        let val = lo + (hi - lo) * ([px, py][l] as f32 + 0.5) / [a, b][l] as f32;
                        if matches!(mat.wrap[l], ovol::models::records::material::Wrap::Repeat) {
                            val.rem_euclid(1.)
                        } else {
                            val.clamp(0., 1.)
                        }
                    });
                    let col = texel(tex, (tr.palette + r.band) as usize, xy);
                    let at = ((y + py) * 64 + x + px) * 4;
                    image[at..at + 4].copy_from_slice(&col);
                }
            }
            for &i in tri {
                let p = xyz[i];
                let z = (edge - p[0]) / lip;
                if !(-0.01..=1.).contains(&z) || p.iter().any(|x| !x.is_finite()) || n >= 1023 {
                    return Err("mesh bounds".into());
                }
                let q = |x: f32| (x.clamp(0., 1.) * 255.).round() as u8;
                let coord = |l: usize| {
                    let (lo, hi) = [u, v][l];
                    let t = ((uv[i][l] - lo) / (hi - lo).max(1e-8)).clamp(0., 1.);
                    let width = [a, b][l] as f32;
                    ([x, y][l] as f32 + (t * width).clamp(0.5, width - 0.5)) / 64.
                };
                let offset = 64 * 48 * 4 + n * 8;
                image[offset..offset + 8].copy_from_slice(&[
                    q(z),
                    q(p[1] / lip * 0.5 + 0.5),
                    q(p[2] / lip * 0.5 + 0.5),
                    if pad { 2 } else { 1 },
                    q(coord(0)),
                    q(coord(1)),
                    0,
                    255,
                ]);
                n += 1;
            }
        }
    }
    if title == 4 && (pads != 2 || discs != 1) {
        return Err("brake roles".into());
    }
    if n < 24 || n % 3 != 0 {
        return Err("no triangles".into());
    }
    Ok((image, n, pads, depth))
}
fn main() {
    assert!(std::path::Path::new("WHEEL-LAB").is_file());
    let lib = scan();
    let mut bank = std::io::BufWriter::new(std::fs::File::create("local-mesh.bin").unwrap());
    let mut map = BTreeMap::new();
    let mut index = BTreeMap::new();
    for e in lib.rows.iter().filter(|e| e.title >= 3) {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Res<_> {
            let (c, t) = load_set(&lib, e)?;
            let mut frames = vec![];
            for k in 0..4 {
                let (buf, n, pad, d) = packet(&c, &t, e.title, k)?;
                let hash = sha256(&buf);
                let next = map.len();
                let slot = *map.entry(hash).or_insert_with(|| {
                    bank.write_all(&buf).unwrap();
                    next
                });
                frames.push((slot, n, pad, d));
            }
            Ok(frames)
        }))
        .unwrap_or_else(|_| Err("invalid source".into()));
        index.insert(e.key.clone(), r);
    }
    bank.flush().unwrap();
    std::fs::write("local-mesh.json", serde_json::to_vec(&index).unwrap()).unwrap();
    eprintln!("{} packets", map.len());
}
