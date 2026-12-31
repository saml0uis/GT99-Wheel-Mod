struct Tyre {
    detail: Detail,
    mesh: Mesh,
    texture: Texture,
    material: ovol::models::records::material::Material,
    inner: Option<ovol::models::records::material::Material>,
    flange: Option<f32>,
    rim: f32,
    radius: f32,
    bead: f32,
    min_x: f32,
    max_x: f32,
}

fn axle_tyre(c: &Car, ts: &TexSet, corner: u8) -> Option<Tyre> {
    let set = &c.visual.body;
    let w = c.visual.wheels.iter().find(|x| x.place == corner)?;
    let part = |name: &str| {
        w.parts
            .iter()
            .filter_map(|&i| set.parts.get(i as usize))
            .find(|x| x.name == name)
    };
    let metal = points(set.meshes.get(part("rim")?.mesh as usize)?);
    let rim = metal.iter().map(|v| v[1].hypot(v[2])).fold(0., f32::max);
    let mut mesh = set.meshes.get(part("tire")?.mesh as usize)?.clone();
    let pos = points(&mesh);
    let min_x = pos.iter().map(|v| v[0]).fold(f32::INFINITY, f32::min);
    let max_x = pos.iter().map(|v| v[0]).fold(f32::NEG_INFINITY, f32::max);
    let radius = pos.iter().map(|v| v[1].hypot(v[2])).fold(0., f32::max);
    let bead = pos
        .iter()
        .filter(|v| v[0] > 0.)
        .map(|v| v[1].hypot(v[2]))
        .fold(f32::INFINITY, f32::min);
    require!(
        min_x < 0.
            && max_x > 0.
            && radius > rim * 0.95
            && rim > radius * 0.4
            && bead > radius * 0.35
            && bead < radius
    );
    let r = mesh.ranges.first()?.clone();
    let mat = set.materials.get(r.material as usize)?;
    let tr = mat.texture?;
    let src = ts.textures.get(tr.texture as usize)?;
    require!(
        src.width > 0
            && src.height > 0
            && src.width <= 512
            && src.height <= 512
            && mesh.uvs.is_some()
    );
    let mut bytes = vec![];
    for y in 0..src.height {
        for x in 0..src.width {
            let mut col = pixel(src, (tr.palette + r.band) as usize, x as usize, y as usize);
            col[3] = 255;
            bytes.extend(col);
        }
    }
    // GT3 places its rim datum at half width, 4 mm inboard of
    // the sidewall. Its plain black inner cap has its own range.
    // GT4 offsets the rim and tyre with separate radial and axial
    // scales. Recover the signed flange offset for this axle.
    let (flange, inner) = if c.id.starts_with("gt3-") {
        let back = set
            .materials
            .get(mesh.ranges.get(1)?.material as usize)?
            .clone();
        require!(mesh.ranges.len() == 2 && back.texture.is_none() && back.variants.is_empty());
        (None, Some(back))
    } else {
        let x = metal
            .iter()
            .filter(|v| v[1].hypot(v[2]) >= rim * 0.99)
            .map(|v| v[0])
            .fold(f32::NEG_INFINITY, f32::max);
        require!(x.is_finite());
        mesh.ranges.truncate(1);
        (Some((x - max_x) / rim), None)
    };
    mesh.extra.clear();
    let mut material = mat.clone();
    material.variants.clear();
    material.paint_slot = None;
    material.gs = None;
    material.alt = None;
    material.reflection = None;
    material.light = None;
    material.alpha = Alpha::Opaque;
    material.double_sided = true;
    mesh.positions = Positions::F32(pos);
    let mut texture = blank();
    texture.name = "fitted tyre".to_string();
    texture.width = src.width;
    texture.height = src.height;
    texture.pixels = Pixels::Rgba8(bytes);
    Some(Tyre {
        detail: highest(c, ts, corner)?,
        mesh,
        texture,
        material,
        inner,
        flange,
        rim,
        radius,
        bead,
        min_x,
        max_x,
    })
}
// A bounded process cache holds only the selected tyres and rims. An
// installed title is immutable for the duration of a game process.
use std::sync::Arc;
fn read_tyres(code: u32) -> Option<Arc<[Tyre]>> {
    static CACHE: OnceLock<Mutex<BTreeMap<u32, Arc<[Tyre]>>>> = OnceLock::new();
    let code = code & !0x1f00;
    let cache = CACHE.get_or_init(Default::default);
    if let Some(hit) = cache.lock().ok()?.get(&code) {
        return Some(hit.clone());
    }
    let (t, index) = designs()?.1.get(&design_name(code)?)?;
    let (id, independent) = origin(*t, code, index)?;
    let read = |showroom| {
        let (c, ts) = read_design(*t, id, independent, showroom)?;
        let tyres = (0..4)
            .map(|i| axle_tyre(&c, &ts, i))
            .collect::<Option<Vec<_>>>()?;
        #[cfg(probe)]
        eprintln!("selected {id} showroom={showroom} template {}", c.id);
        Some(tyres)
    };
    let tyres: Arc<[Tyre]> = read(true).or_else(|| read(false))?.into();
    let mut saved = cache.lock().ok()?;
    if saved.len() >= 8 {
        saved.clear()
    }
    saved.insert(code, tyres.clone());
    Some(tyres)
}

// Measure the selected native mesh, including showroom-only spokes.
// Seat the bead inside the shortest chord of the outer flange.
fn lip_profile(donor: &Tyre) -> Option<(f32, f32)> {
    let Positions::F32(vertices) = &donor.detail.mesh.positions else {
        return None;
    };
    let mut angles = Vec::new();
    let mut flange = f32::NEG_INFINITY;
    for &[x, y, z] in vertices {
        if y.hypot(z) >= donor.rim * 0.99 {
            angles.push(y.atan2(z));
            flange = flange.max(x);
        }
    }
    require!(flange.is_finite() && !angles.is_empty());
    angles.sort_unstable_by(f32::total_cmp);
    let seam = std::f32::consts::TAU + angles[0] - angles.last()?;
    let step = angles.windows(2).map(|p| p[1] - p[0]).fold(seam, f32::max);
    let seat = if step <= 1.1 {
        0.99 * (step * 0.5).cos() - 0.004
    } else {
        0.84
    };
    Some(((donor.detail.edge - flange) / donor.rim, seat))
}
fn fit_tyres(c: &mut Car, ts: &mut TexSet, tyres: &[Tyre]) -> Option<()> {
    let gt2 = c.id.starts_with("gt2-");
    let set = &mut c.visual.body;
    for w in &mut c.visual.wheels {
        let corner = w.place as usize;
        let donor = tyres.get(corner)?;
        let (depth, seat) = lip_profile(donor)?;
        let at = |p: &ovol::models::records::model::Instance| {
            (0..3).all(|i| (p.origin[i] as f32 - w.centre[i]).abs() < 0.001)
        };
        let part = |name: &str| {
            w.parts
                .iter()
                .copied()
                .map(|i| i as usize)
                .find(|&i| set.parts[i].name == name)
        };
        let (host, hub) = if gt2 {
            let host = set
                .parts
                .iter()
                .position(|p| p.name == "lod0 tread shell" && at(p))?;
            let hub = set.parts.iter().position(|p| {
                p.name == "hub" && at(p) && set.meshes[p.mesh as usize].name == "Geometry carrier"
            })?;
            (host, hub)
        } else {
            (part("tire").or_else(|| part("tyre"))?, part("hub")?)
        };
        let old = set.parts[host].mesh as usize;
        let carrier = set.parts[hub].mesh as usize;
        let original = points(set.meshes.get(old)?);
        let min_x = original.iter().map(|v| v[0]).fold(f32::INFINITY, f32::min);
        let max_x = original
            .iter()
            .map(|v| v[0])
            .fold(f32::NEG_INFINITY, f32::max);
        let outside = w
            .radius_m
            .unwrap_or_else(|| original.iter().map(|v| v[1].abs()).fold(0., f32::max));
        require!(min_x < 0. && max_x > 0. && outside > 0.1 && outside < 0.9);
        let lip = outside * (donor.rim / donor.radius).min(0.94);
        let opening = (outside * donor.bead / donor.radius).min(lip * seat);
        require!(opening > 0. && opening < outside && lip < outside);
        let mut m = donor.mesh.clone();
        let Positions::F32(pos) = &mut m.positions else {
            return None;
        };
        for p in pos {
            p[0] = min_x + (max_x - min_x) * (p[0] - donor.min_x) / (donor.max_x - donor.min_x);
            let d = p[1].hypot(p[2]);
            if d > 0. {
                let target = if d < donor.bead {
                    d * opening / donor.bead
                } else {
                    let f = (d - donor.bead) / (donor.radius - donor.bead);
                    opening + (outside - opening) * f
                };
                p[1] *= target / d;
                p[2] *= target / d;
            }
        }
        let mut mat = donor.material.clone();
        mat.texture = Some(TexRef {
            texture: ts.textures.len() as u32,
            palette: 0,
        });
        ts.textures.push(donor.texture.clone());
        let mut materials = vec![mat];
        if let Some(inner) = &donor.inner {
            let mut back = inner.clone();
            back.light = None;
            back.alt = None;
            back.reflection = None;
            back.paint_slot = None;
            back.base_color = [0., 0., 0., 1.];
            materials.push(back);
        }
        for (i, r) in m.ranges.iter_mut().enumerate() {
            r.material = (set.materials.len() + i) as u32;
            r.band = 0;
        }
        // Only the recipient draw program has valid state indices here.
        if let Some(draw) = c.draw.as_mut() {
            let f = &mut draw.body;
            let prior = set.meshes[old].ranges.first()?.material as usize;
            let mut facts = f.meshes.get(old)?.clone();
            let mut batch = facts.ranges.first()?.clone();
            batch.runs.truncate(1);
            facts.ranges.clear();
            for (r, material) in m.ranges.iter().zip(&mut materials) {
                batch.runs.first_mut()?.triangles = r.count / 3;
                facts.ranges.push(batch.clone());
                material.gs = set.materials.get(prior)?.gs.clone();
                let mut mf = f.materials.get(prior)?.clone();
                if material.texture.is_none() {
                    mf.texels = None
                }
                f.materials.push(mf);
            }
            f.meshes.push(facts);
        }
        let tire = set.meshes.len() as u32;
        set.materials.extend(materials);
        set.meshes.push(m);
        let Positions::F32(vertices) = &mut set.meshes[carrier].positions else {
            return None;
        };
        // Decode the shader's 0.98 radial and 1 mm axial insets.
        // Keep the native recess or projection, including on the rear axle.
        let seam = donor.flange.map_or(-0.004, |ratio| ratio * lip);
        for p in vertices {
            p[1] = lip / 0.98;
            p[0] = max_x + 0.001 + lip * depth + seam;
        }
        let metal = place_detail(
            set,
            ts,
            c.draw.as_mut(),
            carrier,
            donor,
            lip,
            max_x + lip * depth + seam,
        )?;
        if gt2 {
            let mut layers = Vec::new();
            // GT2 independently scales "hub" by the setup's rim code. Both
            // donor parts must use the tread transform at each actual LOD.
            let mut hidden = set.meshes[carrier].clone();
            hidden.positions = Positions::F32(vec![[0.; 3]; 3]);
            hidden.indices = Indices::U16(vec![0, 1, 2]);
            hidden.uvs = Some(vec![[0.; 2]; 3]);
            hidden.ranges[0].count = 3;
            let empty = set.meshes.len() as u32;
            set.meshes.push(hidden);
            let mut levels = 0;
            let mut carriers = 0;
            for p in &mut set.parts {
                if !at(p) {
                    continue;
                }
                if p.name == "hub" && p.lod.is_none() {
                    // Drop both native overlay surfaces for 3D only.
                    // Preserve part indices for all following panels.
                    p.mesh = empty;
                    continue;
                }
                if p.lod.is_none() || !(p.name.contains("tread") || p.name == "hub") {
                    continue;
                }
                let bit = 1u32.checked_shl(p.lod? as u32)?;
                if p.name == "hub" || p.name.ends_with(" outside") {
                    p.name = "tread outside".into();
                    p.mesh = carrier as u32;
                    carriers |= bit;
                    let mut native = p.clone();
                    native.mesh = metal;
                    layers.push(native);
                } else {
                    p.name = "tread".into();
                    p.mesh = tire;
                    levels |= bit;
                }
            }
            require!(levels & 1 != 0 && levels == carriers);
            set.parts.extend(layers);
        } else {
            set.parts[host].mesh = tire;
            // The last wheel part is the preview fan made by imported().
            // Replace it in place, leaving no extra face behind the rim.
            let fan = *w.parts.last()? as usize;
            require!(fan != hub && set.parts[fan].name == "hub");
            // Retail applies a 48x48 shop overlay to the top left of every
            // hub texture. This is native metal, with its own UVs throughout.
            set.parts[fan].name = "rim".into();
            set.parts[fan].mesh = metal;
            set.parts[fan].lod = None;
            set.parts[hub].lod = None;
            set.parts[host].lod = None;
        }
        #[cfg(probe)]
        eprintln!(
            "fit {} {} x {min_x} {max_x} radius {outside} opening {opening} lip {lip} seat {} depth {} seam {seam} texture {:02x?}",
            c.id,
            w.place,
            lip * seat,
            lip * depth,
            &sha256(&encode_blocks(&donor.texture).ok()?)[..6]
        );
    }
    Some(())
}
