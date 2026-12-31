// A shop slot identifies the donor, even when several designs reduce to
// exactly the same thumbnail and packet. Never use the thumbnail as an ID.
type Origins = BTreeMap<u32, (String, bool, Vec<Block>)>;
fn origin(t: u8, code: u32, blocks: &[Block]) -> Option<(&'static str, bool)> {
    static THREE: OnceLock<Option<Origins>> = OnceLock::new();
    static FOUR: OnceLock<Option<Origins>> = OnceLock::new();
    let map = match t {
        3 => &THREE,
        4 => &FOUR,
        _ => return None,
    }
    .get_or_init(|| {
        let mut f = open_blocks(t)?;
        let end = f.seek(SeekFrom::End(-4)).ok()?;
        let mut offset = [0; 4];
        f.read_exact(&mut offset).ok()?;
        let start = u32::from_le_bytes(offset) as u64;
        if start < 4 || start >= end {
            return None;
        }
        f.seek(SeekFrom::Start(start)).ok()?;
        let rows: Vec<(Vec<u8>, Vec<Block>)> = serde_json::from_reader(
            flate2::read::ZlibDecoder::new(f.take(end - start)).take(32 << 20),
        )
        .ok()?;
        let slots = include_str!("numbers.txt")
            .lines()
            .enumerate()
            .map(|(i, s)| (s, i))
            .collect::<BTreeMap<_, _>>();
        let mut out = Origins::new();
        for (record, idx) in rows {
            let (title, kind, _, _, id, key): (u8, String, String, String, String, String) =
                serde_json::from_slice(&record).ok()?;
            if title != t || id.len() > 160 || !key.starts_with(&format!("retail2/{t}/")) {
                continue;
            }
            let Some(&slot) = slots.get(portable(&key).as_str()) else {
                continue;
            };
            let independent = match kind.as_str() {
                "Stock" if id.starts_with(&format!("gt{t}-")) => false,
                "Model" => true,
                _ => continue,
            };
            out.entry(address(slot)).or_insert((id, independent, idx));
        }
        Some(out)
    })
    .as_ref()?;
    let (id, independent, idx) = map.get(&(code & !0x1f00))?;
    require!(idx == blocks);
    Some((id, *independent))
}

// Only read the selected wheel's source. Reuse the installed title converter
// used by the catalogue (GT3 draw LOD 0 and GT4 wheel model draws at LOD 0).
fn read_design(t: u8, id: &str, independent: bool, showroom: bool) -> Option<(Car, TexSet)> {
    let tag = format!("gt{t}");
    let folder = root().join("content").join(&tag);
    if !independent && !showroom {
        let v = Volume::open(&folder.join(&tag)).ok()?;
        if v.rebuilt.is_some() {
            return None;
        }
        let c = v.read_record::<Car>(&key(id, Kind::Car))?.ok()?;
        require!(c.id == id);
        return Some((c, v.read_record::<TexSet>(&key(id, Kind::TexSet))?.ok()?));
    }
    type Sources = (BTreeMap<String, Key>, String, Key);
    static GT3: OnceLock<Option<Sources>> = OnceLock::new();
    static GT4: OnceLock<Option<Sources>> = OnceLock::new();
    let lock = match t {
        3 => &GT3,
        4 => &GT4,
        _ => return None,
    };
    let n = t as usize;
    let (files, base, source) = lock
        .get_or_init(|| {
            let v = Volume::open(&folder.join(&tag)).ok()?;
            if v.rebuilt.is_some() {
                return None;
            }
            let files = sources(&v, n);
            for i in 0..v.index.len() {
                let row = v.index.row(i);
                if row.kind != Kind::Car.tag() {
                    continue;
                }
                let name = v.index.id(row.id);
                let Some((_, code)) = name.split_once('-') else {
                    continue;
                };
                let path = if n == 3 {
                    format!("cars/day/{code}")
                } else {
                    format!("car/lod/{code}")
                };
                let Some(k) = files.get(&path).cloned() else {
                    continue;
                };
                return Some((files, name.into(), k));
            }
            None
        })
        .as_ref()?;
    // Stock wheels use the original car's own axle and tyre records.
    // Only loose wheel designs use the catalogue's carrier.
    let (base, source, name) = if independent {
        (base.as_str(), source, id)
    } else {
        let name = id.strip_prefix(&format!("gt{t}-"))?;
        let path = if n == 3 {
            format!("cars/day/{name}")
        } else {
            format!("car/lod/{name}")
        };
        (id, files.get(&path)?, name)
    };
    let path = match (n, showroom) {
        (3, true) => format!("menu/wheel/{name}"),
        (4, true) => format!("wheel/menu/{name}"),
        (3, false) => format!("wheel/{name}"),
        _ => format!("wheel/lod/{name}"),
    };
    #[cfg(probe)]
    eprintln!("request {path} on {base}");
    let mut vol = (0..5).map(|_| None).collect::<Vec<_>>();
    vol[n] = Some(Ovol::open(&folder).ok()?);
    let lib = Library {
        vol,
        rows: vec![],
        templates: BTreeMap::from([(n, (base.to_string(), Some(source.clone())))]),
    };
    let e = Entry {
        title: n,
        code: id.into(),
        kind: "Model",
        model: Some(files.get(&path)?.clone()),
        key: String::new(),
        aliases: String::new(),
        maker: String::new(),
        label: String::new(),
    };
    let value = load_set(&lib, &e);
    #[cfg(probe)]
    if let Err(e) = &value {
        eprintln!("decode {path} {e}");
    }
    value.ok()
}

use ovol::models::records::{
    car::MeshSet,
    draw::{DrawFacts, MaterialFacts, MeshFacts, NativeState, RangeFacts},
    material::Material,
};
struct Detail {
    mesh: Mesh,
    layers: Vec<(Material, Texture, Option<(MaterialFacts, RangeFacts)>)>,
    states: Vec<NativeState>,
    edge: f32,
    brakes: bool,
}

fn highest(c: &Car, ts: &TexSet, corner: u8) -> Option<Detail> {
    let set = &c.visual.body;
    let w = c.visual.wheels.iter().find(|w| w.place == corner)?;
    let p = w
        .parts
        .iter()
        .filter_map(|&i| set.parts.get(i as usize))
        .filter(|p| p.name == "rim")
        .min_by_key(|p| p.lod.unwrap_or(0))?;
    let mut mesh = set.meshes.get(p.mesh as usize)?.clone();
    let xyz = points(&mesh);
    let edge = xyz.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
    let mut layers = vec![];
    let mut states = vec![];
    // A GT3 reflection-only pass duplicates the same triangles. Only
    // submit surfaces with colour, keeping all their original indices.
    let passes = std::mem::take(&mut mesh.ranges);
    for (i, r) in passes.into_iter().enumerate() {
        let mut mat = set.materials.get(r.material as usize)?.clone();
        let Some(tr) = mat.texture else { continue };
        let tx = ts.textures.get(tr.texture as usize)?.clone();
        let facts = if let Some(d) = &c.draw {
            let mf = d.body.materials.get(r.material as usize)?.clone();
            let mut range = d.body.meshes.get(p.mesh as usize)?.ranges.get(i)?.clone();
            for run in &mut range.runs {
                let state = d.states.get(run.state as usize)?.clone();
                run.state = states.len() as u32;
                states.push(state);
            }
            Some((mf, range))
        } else {
            None
        };
        mat.variants.clear();
        mat.paint_slot = None;
        mat.alt = None;
        mat.reflection = None;
        mat.light = None;
        mat.double_sided = true;
        mat.sampler = Sampler::Smooth;
        layers.push((mat, tx, facts));
        mesh.ranges.push(r);
    }
    require!(!layers.is_empty() && mesh.uvs.is_some() && edge.is_finite());
    mesh.positions = Positions::F32(xyz);
    Some(Detail {
        mesh,
        layers,
        states,
        edge,
        brakes: c.draw.is_some(),
    })
}

// Native positions and UVs, native per-range alpha and full textures. The
// old shader packet is used only for the disc and stationary calipers.
fn place_detail(
    set: &mut MeshSet,
    ts: &mut TexSet,
    draw: Option<&mut DrawFacts>,
    carrier: usize,
    donor: &Tyre,
    lip: f32,
    plane: f32,
) -> Option<u32> {
    let detail = &donor.detail;
    let mut m = detail.mesh.clone();
    let Positions::F32(xyz) = &mut m.positions else {
        return None;
    };
    let scale = lip / donor.rim;
    for p in xyz {
        p[0] = plane + (p[0] - detail.edge) * scale;
        p[1] *= scale;
        p[2] *= scale;
    }
    let mut draw = draw;
    let mut facts = MeshFacts {
        ranges: vec![],
        face_keys: None,
    };
    let first = if let Some(d) = draw.as_mut() {
        let i = d.states.len() as u32;
        d.states.extend(detail.states.iter().cloned());
        i
    } else {
        0
    };
    for (r, (src, tx, native)) in m.ranges.iter_mut().zip(&detail.layers) {
        let mut mat = src.clone();
        let tr = mat.texture.as_mut()?;
        tr.texture = ts.textures.len() as u32;
        ts.textures.push(tx.clone());
        if let Some(d) = draw.as_mut() {
            let (mf, rf) = if let Some((mf, rf)) = native {
                let mut rf = rf.clone();
                for run in &mut rf.runs {
                    run.state += first;
                }
                (mf.clone(), rf)
            } else {
                let f = &d.body;
                let mut rf = f.meshes.get(carrier)?.ranges.first()?.clone();
                rf.runs.truncate(1);
                rf.runs.first_mut()?.triangles = r.count / 3;
                (
                    f.materials
                        .get(set.meshes[carrier].ranges.first()?.material as usize)?
                        .clone(),
                    rf,
                )
            };
            d.body.materials.push(mf);
            facts.ranges.push(rf);
        } else {
            mat.gs = None;
        }
        r.material = set.materials.len() as u32;
        set.materials.push(mat);
    }
    if let Some(d) = draw {
        d.body.meshes.push(facts)
    }
    let idx = set.meshes.len() as u32;
    set.meshes.push(m);
    Some(idx)
}

// The menu draws the stored transforms. A translated twin still points
// inward on the left. Give it the same outward basis the race computes.
// Do not mirror parts which already point out or change axle positions.
fn face_out(c: &mut Car) -> Option<()> {
    let set = &mut c.visual.body;
    for w in &c.visual.wheels {
        let axis = if w.place % 2 == 0 { -1.0 } else { 1.0 };
        for &i in &w.parts {
            let p = set.parts.get_mut(i as usize)?;
            if matches!(
                p.name.as_str(),
                "hub" | "tyre" | "tire" | "brake" | "brake_glow"
            ) && p.linear[0][0] * axis < 0.
            {
                for column in &mut p.linear {
                    column[0] *= -1.;
                }
            }
        }
    }
    Some(())
}
