//! Read-only wheel registry for one installed volume set. Metadata only after scan.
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
mod facts;
use facts::signature;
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
    for title in 2..=4 {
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

fn main() {
    let lib = scan();
    let result:Vec<_>=lib.rows.iter().map(|x|{
let kind=if x.kind=="Stock"{"OEM"}else if x.kind=="Picture"{"GT2 shop"}else{"Model"};
let maker=if kind=="OEM"{if x.maker.is_empty(){"Unknown OEM".to_owned()}else{format!("OEM / {}",x.maker)}}else{format!("Code / {}",x.maker)};
serde_json::json!({"source":format!("GT{}",x.title),"family":kind,"maker":maker,"id":x.code,"name":x.label,"key":x.key,"aliases":x.aliases})
}).collect();
    println!("{}", serde_json::to_string(&result).unwrap());
}
