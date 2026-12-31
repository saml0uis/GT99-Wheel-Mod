//! Read-only wheel registry for one installed volume set. Metadata only after scan.
use super::*;
use crate::wheels::Hub;
use ovol::{
    format::{codec::encode_record, sha256},
    io::Volume,
    models::{container::key::Key, records::origin::Origin},
};
use std::{collections::BTreeMap, sync::OnceLock};

pub const FIRST: u32 = 0xf0000000; // Transient panel cache key only. Never stored as a setup word.
#[derive(Clone, Debug)]
enum Source {
    Car(String),
    Picture(String),
    Set(Key),
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub title: usize,
    pub label: String,
    pub maker: String,
    pub code: String,
    pub aliases: String,
    pub kind: &'static str,
    source: Source,
}
struct Library {
    vol: Vec<Option<Ovol>>,
    rows: Vec<Entry>,
    templates: BTreeMap<usize, (String, Option<Key>)>,
}
static LIB: OnceLock<Library> = OnceLock::new();
pub fn catalog() -> &'static [Entry] {
    &LIB.get_or_init(scan).rows
}
pub fn ready() -> bool {
    LIB.get().is_some()
}
pub fn background_rows() -> &'static [Entry] {
    if !ready() && !std::env::args_os().any(|a| a == "--headless") {
        return &[];
    }
    catalog()
}
pub fn warm() {
    std::thread::spawn(|| {
        catalog();
    });
}

type Res<T> = Result<T, String>;
fn read_car(o: &Ovol, id: &str) -> Res<Car> {
    read(o, id, Kind::Car, 0).map_err(|e| e.to_string())
}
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
fn role(name: &str) -> bool {
    matches!(name, "hub" | "rim" | "tire" | "brake" | "brake_glow") || name.contains("tread")
}
fn envelope(c: &Car, place: u8) -> Res<([f32; 3], f32, f32)> {
    let w = c
        .visual
        .wheels
        .iter()
        .find(|w| w.place == place)
        .ok_or("missing axle")?;
    let set = &c.visual.body;
    let get = |what: &str| {
        set.parts.iter().find(|i| {
            i.name == what && (0..3).all(|a| (i.origin[a] as f32 - w.centre[a]).abs() < 1e-3)
        })
    };
    let (t, r) = if c.id.starts_with("gt2-") {
        ("lod0 tread", "hub")
    } else {
        ("tire", "rim")
    };
    let tire = get(t).ok_or("no matching tyre")?;
    let rim = get(r).ok_or("no matching face")?;
    if set
        .meshes
        .get(rim.mesh as usize)
        .is_none_or(|m| m.ranges.is_empty())
    {
        return Err("empty rim".into());
    }
    let (lo, hi) = mesh_bounds(set.meshes.get(tire.mesh as usize).ok_or("bad tyre mesh")?);
    let rad = w.radius_m.unwrap_or(lo[1].abs().max(hi[1].abs()));
    let width = if let Some(inputs) = c.draw.as_ref().and_then(|d| d.wheels.as_ref()) {
        inputs.tire_width_m[place as usize / 2]
    } else if t == "tire" {
        -2. * lo[0]
    } else {
        hi[0] - lo[0]
    };
    if !rad.is_finite()
        || !width.is_finite()
        || rad <= 0.
        || width <= 0.
        || width > 2. * rad
        || !w.centre.iter().all(|x| x.is_finite())
    {
        return Err("invalid tyre envelope".into());
    }
    Ok((w.centre, rad, width))
}
fn signature(c: &Car, t: &TexSet) -> Option<[u8; 32]> {
    let set = &c.visual.body;
    let mut data = Vec::new();
    let mut hashes = BTreeMap::<u32, [u8; 32]>::new();
    for place in 0..4 {
        let (centre, r, w) = envelope(c, place).ok()?;
        data.extend(r.to_le_bytes());
        data.extend(w.to_le_bytes());
        for i in &set.parts {
            if !role(&i.name) || !(0..3).all(|j| (i.origin[j] as f32 - centre[j]).abs() < 1e-3) {
                continue;
            }
            let mut m = set.meshes.get(i.mesh as usize)?.clone();
            for range in &mut m.ranges {
                let mut mat = set.materials.get(range.material as usize)?.clone();
                range.material = 0;
                for tr in mat.texture.iter_mut().chain(mat.variants.iter_mut()) {
                    if let std::collections::btree_map::Entry::Vacant(ent) =
                        hashes.entry(tr.texture)
                    {
                        let mut tx = t.textures.get(tr.texture as usize)?.clone();
                        tx.name.clear();
                        ent.insert(sha256(&encode_record(&tx).ok()?));
                    }
                    data.extend(hashes[&tr.texture]);
                    tr.texture = 0;
                }
                data.extend(encode_record(&mat).ok()?);
            }
            data.extend(encode_record(&m).ok()?);
            data.extend(i.variant.to_le_bytes());
        }
    }
    Some(sha256(&data))
}
// Cache metadata and hashes only. Never use a cache entry to choose an asset path.
type Metadata = BTreeMap<String, ([u8; 32], String)>;
fn cache_path(v: &Volume, title: usize) -> Option<(std::path::PathBuf, [u8; 32])> {
    let mut bytes = std::fs::read(v.dir.join("index.ovi")).ok()?;
    bytes.extend(b"wheel-preview-v2");
    let name = format!("wheels-gt{title}.json");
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
fn inspect(v: &Volume, o: &Ovol, i: usize) -> Option<([u8; 32], String)> {
    let r = v.index.row(i);
    let id = v.index.id(r.id);
    let c = v.read_record_row::<Car>(&r).ok()?;
    if c.visual.wheels.len() != 4 || c.id != id {
        return None;
    }
    let t: TexSet = read(o, id, Kind::TexSet, 0).ok()?;
    let digest = signature(&c, &t)?;
    let name = c
        .description
        .names
        .iter()
        .find(|(k, _)| k.starts_with("en"))
        .or(c.description.names.first())
        .map_or(id, |p| p.1.as_str());
    Some((digest, name.to_owned()))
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
    for title in 2..=4 {
        let now = std::time::Instant::now();
        let Ok(o) = Ovol::open(&root.join(format!("gt{title}"))) else {
            continue;
        };
        let mut skip = 0;
        let mut same = 0;
        let mut counts = [0; 3];
        let mut add = |group: u8, digest: [u8; 32], entry: Entry| {
            if let Some(&at) = seen.get(&(title, group, digest)) {
                let prev = &mut lib.rows[at];
                prev.aliases
                    .push_str(&format!(" / {} {}", entry.code, entry.label));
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
                let Some((digest, name)) = metadata.get(id) else {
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
                        maker: "OEM".into(),
                        code: id.into(),
                        kind: "Stock",
                        source: Source::Car(id.into()),
                        aliases: String::new(),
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
                        source: Source::Set(k.clone()),
                        aliases: String::new(),
                    },
                );
            }
        }
        if title == 2
            && let Ok(hubs) = crate::wheels::gt2_wheels(&o)
        {
            for (name, h) in hubs {
                add(
                    2,
                    sha256(&h.rgba),
                    Entry {
                        title,
                        label: name.to_uppercase(),
                        maker: name.chars().take(2).collect::<String>().to_uppercase(),
                        code: name.clone(),
                        kind: "Picture",
                        source: Source::Picture(name),
                        aliases: String::new(),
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

thread_local! {static STATUS:std::cell::RefCell<(u32,Option<String>)>=const{std::cell::RefCell::new((0,None))};}
pub fn status(token: u32) -> Option<String> {
    STATUS.with_borrow(|(n, s)| if *n == token { s.clone() } else { None })
}
pub fn picture_volume() -> Option<&'static Ovol> {
    LIB.get()?.vol[2].as_ref()
}
fn load_set(lib: &Library, e: &Entry, recipient: &str) -> Res<(Car, TexSet, Option<Hub>)> {
    let o = lib.vol[e.title].as_ref().ok_or("Volume missing")?;
    let template = lib.templates.get(&e.title);
    let name = match &e.source {
        Source::Car(x) => x.as_str(),
        Source::Picture(_) if recipient.starts_with("gt2-") => recipient,
        _ => &template.ok_or("No source carrier")?.0,
    };
    let mut c = read_car(o, name)?;
    let mut hub = None;
    if let Source::Set(set) = &e.source {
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
            return Ok((c, drawing.textures, None));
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
                let b = super::super::conv::positions(&mesh.positions)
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
            return Ok((c, d.textures, None));
        }
    }
    if let Source::Picture(pic) = &e.source {
        hub = Some(
            crate::wheels::gt2_wheels(o)
                .map_err(|e| e.to_string())?
                .into_iter()
                .find(|(name, _)| name == pic)
                .ok_or("No picture")?
                .1,
        );
    }
    Ok((
        c,
        read(o, name, Kind::TexSet, 0).map_err(|e| e.to_string())?,
        hub,
    ))
}
fn fit(r: &mut dyn Renderer, o: &Ovol, id: &str, variant: u32, e: &Entry) -> Res<DrawableCar> {
    let host = read_car(o, id)?;
    let lib = LIB.get().ok_or("No catalogue")?;
    let (c, tex, hub) = load_set(lib, e, id)?;
    if hub.is_some() && id.starts_with("gt2-") {
        // Use the actual GT2 car and its original UVs for native hub pictures.
        let options = CarOptions {
            variant,
            hub,
            ..Default::default()
        };
        return super::load_car(r, o, id, &options).map_err(|e| e.to_string());
    }
    let set = &c.visual.body;
    let title = match e.title {
        2 => Title::Gt2,
        3 => Title::Gt3,
        _ => Title::Gt4,
    };
    let mut ready = Drawable::default();
    let mut cv = Conv::new(r, look_of(Some(title)), Some(&tex), true, false);
    cv.hub = hub;
    cv.paint_lighting = c.paint_lighting.as_ref().map(|p| p.body.as_slice());
    if let Some(d) = &c.draw
        && d.title == DrawTitle::Gt4
    {
        cv.facts = Some((&d.states, &d.body));
    }
    for j in 0..4 {
        let (at, radius, width) = envelope(&host, j)?;
        let (from, sr, sw) = envelope(&c, j)?;
        let sy = radius / sr;
        let sx = width / sw;
        let mut counts = [0; 3];
        for inst in &set.parts {
            if !role(&inst.name)
                || inst.name == "brake_glow"
                || inst.lod.is_some_and(|l| l != 0)
                || (0..3).any(|k| (inst.origin[k] as f32 - from[k]).abs() > 1e-3)
            {
                continue;
            }
            let m = set.meshes.get(inst.mesh as usize).ok_or("Bad wheel mesh")?;
            let (lo, hi) = mesh_bounds(m);
            if !(0..3).all(|a| lo[a].is_finite() && hi[a].is_finite() && lo[a] <= hi[a]) {
                return Err(format!("Invalid {} bounds", inst.name));
            }
            let mut p = inst.clone();
            p.origin = at.map(f64::from);
            let sign = if j % 2 == 0 { -1. } else { 1. };
            if p.linear != [[sign, 0., 0.], [0., 1., 0.], [0., 0., 1.]]
                && !(e.title == 3 && p.linear == [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]])
            {
                return Err("Unknown wheel axes".into());
            }
            p.linear = [[sign * sx, 0., 0.], [0., sy, 0.], [0., 0., sy]];
            cv.on_hub = p.name == "hub";
            let idx = match p.name.as_str() {
                "rim" | "hub" => 0,
                "brake" => 2,
                _ => 1,
            };
            if cv
                .place(
                    &set.materials,
                    (SPACE_BODY, p.mesh),
                    m,
                    &p,
                    p.variant,
                    None,
                    &mut ready,
                )
                .map_err(|e| e.to_string())?
                .is_some()
            {
                counts[idx] += 1;
            }
        }
        if counts[0] != 1 || counts[1] == 0 || counts[2] > 1 {
            return Err(format!("Incomplete wheel at corner {j}"));
        }
    }
    let opts = CarOptions {
        variant,
        hide: host
            .visual
            .body
            .parts
            .iter()
            .filter(|p| role(&p.name))
            .map(|p| p.name.clone())
            .collect(),
        ..Default::default()
    };
    let mut car = super::load_car(r, o, id, &opts).map_err(|e| e.to_string())?;
    // The studio places its floor at the lowest point of the visible model.
    // After hiding the original wheels that would be the sill of the car.
    let (lo, hi) = ready.bounds.ok_or("No fitted wheel bounds")?;
    let body = car.base.bounds.get_or_insert((lo, hi));
    for a in 0..3 {
        body.0[a] = body.0[a].min(lo[a]);
        body.1[a] = body.1[a].max(hi[a]);
    }
    let base = car.base.items.len();
    car.base.items.extend(ready.items);
    for mut pass in ready.passes {
        pass.item += base;
        car.base.passes.push(pass)
    }
    car.base.triangles += ready.triangles;
    Ok(car)
}
pub fn show(
    r: &mut dyn Renderer,
    o: &Ovol,
    id: &str,
    variant: u32,
    token: u32,
) -> Res<DrawableCar> {
    let e = catalog()
        .get((token - FIRST) as usize)
        .ok_or("Unknown preview")?;
    let result = fit(r, o, id, variant, e);
    let why = result
        .as_ref()
        .err()
        .map(|e| format!("Original shown: {e}"));
    eprintln!("PREVIEW {id} GT{} {} {:?}", e.title, e.code, why);
    STATUS.set((token, why));
    result
}
