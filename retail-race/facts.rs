use ovol::{
    format::{codec::encode_blocks, sha256},
    models::records::{
        car::Car,
        mesh::{Mesh, Positions},
        texture::TexSet,
    },
};
use std::collections::BTreeMap;
type Res<T> = Result<T, String>;
fn mesh_bounds(m: &Mesh) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    let mut add = |p: [f32; 3]| {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i])
        }
    };
    match &m.positions {
        Positions::F32(v) => v.iter().copied().for_each(add),
        Positions::Q16 {
            offset,
            scale,
            data,
        } => {
            for q in data {
                add(std::array::from_fn(|i| offset[i] + scale[i] * q[i] as f32));
            }
        }
    }
    (lo, hi)
}
fn role(name: &str) -> bool {
    matches!(
        name,
        "tyre" | "hub" | "rim" | "tire" | "brake" | "brake_glow"
    ) || name.contains("tread")
}
pub fn envelope(c: &Car, place: u8) -> Res<([f32; 3], f32, f32)> {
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
    let (t, r) = if c.id.starts_with("gt1-") {
        ("tyre", "tyre")
    } else if c.id.starts_with("gt2-") {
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
pub fn signature(c: &Car, t: &TexSet) -> Option<[u8; 32]> {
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
                        ent.insert(sha256(&encode_blocks(&tx).ok()?));
                    }
                    data.extend(hashes[&tr.texture]);
                    tr.texture = 0;
                }
                data.extend(encode_blocks(&mat).ok()?);
            }
            data.extend(encode_blocks(&m).ok()?);
            data.extend(i.variant.to_le_bytes());
            data.extend(encode_blocks(&i.linear).ok()?);
            data.extend(encode_blocks(&i.tint).ok()?);
        }
    }
    Some(sha256(&data))
}
