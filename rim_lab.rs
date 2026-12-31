//! Disposable rendering experiment. Nothing is written to an OVol or a car setup.
use super::*;
use ovol::models::{container::key::Key, records::mesh::Positions};

pub(super) fn preview(r: &mut dyn Renderer, id: &str, opts: &CarOptions, car: &mut DrawableCar) {
    if !id.starts_with("gt2-")
        || opts.hub.is_some()
        || std::env::var("RIM_TARGET").as_deref() != Ok(id)
    {
        return;
    }
    if let Err(e) = fit(r, car) {
        eprintln!("RIM stock fallback: {e}");
    }
}

fn fit(r: &mut dyn Renderer, car: &mut DrawableCar) -> Result<(), String> {
    let src = std::env::var("RIM_DONOR").map_err(|_| "missing donor")?;
    if !src.starts_with("gt4-") || car.wheels.len() != 4 {
        return Err("requires GT4 donor and four GT2 wheels".into());
    }
    let dir = std::env::var_os("RIM_VOLUME").ok_or("missing GT4 volume path")?;
    let v = ovol::io::Volume::open(std::path::Path::new(&dir)).map_err(|e| e.to_string())?;
    if v.rebuilt.is_some() {
        return Err("invalid index".into());
    }
    let key = |k: Kind| Key {
        id: src.clone(),
        kind: k.tag(),
        sub: 0,
    };
    let donor = v
        .read_record::<Car>(&key(Kind::Car))
        .ok_or("missing car")?
        .map_err(|e| format!("{e:?}"))?;
    let tex = v
        .read_record::<TexSet>(&key(Kind::TexSet))
        .ok_or("missing textures")?
        .map_err(|e| format!("{e:?}"))?;
    let facts = donor
        .draw
        .as_ref()
        .filter(|d| d.title == DrawTitle::Gt4)
        .ok_or("no GT4 draw facts")?;
    if std::env::var_os("RIM_MATCH").is_some() {
        return matched(r, car, &donor, &tex);
    }
    let body = &donor.visual.body;
    let mut pending = Vec::new();
    for corner in 0..4 {
        let host = car
            .wheels
            .iter()
            .find(|w| w.place == corner)
            .ok_or("missing corner")?;
        // GT2 Wheel.parts names a tread. Hubs use the race renderer's centre match instead.
        let mut hubs = car.parts.iter().filter_map(|p| {
            let k = p.item?;
            let t = car.base.items.get(k)?.transform;
            (p.name == HUB_PART && (0..3).all(|j| (t[3][j] - host.centre[j]).abs() < 1e-3))
                .then_some((p, k, t))
        });
        let (hub, k, t) = hubs.next().ok_or("no hub")?;
        if hubs.next().is_some() || pending.iter().any(|(i, _, _)| *i == k) {
            return Err("ambiguous hub".into());
        }
        let (lo, hi) = hub.bounds.ok_or("missing hub bounds")?;
        let plane = hi[0];
        let radius = hi[1].abs().max(lo[1].abs());
        if !(plane > 0. && radius > 0. && (hi[0] - lo[0]).abs() < 1e-5) {
            return Err("unexpected hub profile".into());
        }
        let w = donor
            .visual
            .wheels
            .iter()
            .find(|w| w.place == corner)
            .ok_or("missing donor corner")?;
        let mut rims = w.parts.iter().filter_map(|&i| {
            let f = facts.body.parts.get(i as usize)?;
            if f.role == PartRole::Rim && f.source == Some(4) {
                body.parts.get(i as usize)
            } else {
                None
            }
        });
        let inst = rims.next().ok_or("no slot 4 rim")?;
        if rims.next().is_some() {
            return Err("multi-part rim".into());
        }
        // The title importer already bakes a +X facing rim for both sides. Refuse other frames.
        let sign = if corner % 2 == 0 { -1. } else { 1. };
        if inst.linear != [[sign, 0., 0.], [0., 1., 0.], [0., 0., 1.]]
            || (0..3).any(|i| (inst.origin[i] - f64::from(w.centre[i])).abs() > 1e-4)
        {
            return Err("unsupported donor axes".into());
        }
        let mut mesh = body
            .meshes
            .get(inst.mesh as usize)
            .ok_or("missing rim mesh")?
            .clone();
        let mut points = match mesh.positions {
            Positions::F32(pts) => pts,
            Positions::Q16 {
                offset,
                scale,
                data,
            } => data
                .iter()
                .map(|q| std::array::from_fn(|j| offset[j] + scale[j] * f32::from(q[j])))
                .collect(),
        };
        let pts = &mut points;
        let mut left = f32::INFINITY;
        let mut right = -left;
        let mut lip = 0f32;
        for &[x, y, z] in pts.iter() {
            if ![x, y, z].iter().all(|q| q.is_finite()) {
                return Err("invalid vertices".into());
            }
            left = left.min(x);
            right = right.max(x);
            lip = lip.max(y.hypot(z));
        }
        // Isotropic scale keeps normals correct. Stay entirely on the outer side of the axle.
        if !(lip > 0. && right > left && left >= 0.) {
            return Err("bad rim envelope".into());
        }
        let s = radius / lip;
        let inner = plane - (right - left) * s;
        if inner <= 0. {
            return Err("too deep for this hub".into());
        }
        for p in pts {
            p[0] = plane + (p[0] - right) * s;
            p[1] *= s;
            p[2] *= s;
        }
        mesh.positions = Positions::F32(points);
        let mut cv = Conv::new(r, look_of(Some(Title::Gt4)), Some(&tex), true, true);
        cv.facts = Some((&facts.states, &facts.body));
        let mut scratch = Drawable::default();
        let n = cv
            .place(
                &body.materials,
                (SPACE_BODY, inst.mesh),
                &mesh,
                inst,
                inst.variant,
                None,
                &mut scratch,
            )
            .map_err(|e| format!("{e:?}"))?
            .ok_or("empty draw")?;
        let mut item = scratch.items[n];
        item.transform = t;
        eprintln!(
            "RIM {src} corner {corner} centre={:?} scale={s:.5} hub={radius:.6} x={inner:.6}..{plane:.6} triangles={}",
            host.centre, scratch.triangles
        );
        pending.push((k, item, scratch));
    }
    // Keep the GT2 hub fitting bounds: garage_tires uses them for the live race rescale.
    for (k, item, scratch) in pending {
        car.base.items[k] = item;
        car.base.passes.retain(|p| p.item != k);
        car.base.variants.retain(|v| v.item != k);
        for mut p in scratch.passes {
            p.item = k;
            car.base.passes.push(p);
        }
    }
    Ok(())
}

// Reuse the native hub, tread and outside-tread draw slots. Build a replacement
// for every selected LOD before changing a single item. Bounds remain GT2 fit data.
fn matched(
    r: &mut dyn Renderer,
    car: &mut DrawableCar,
    donor: &Car,
    tex: &TexSet,
) -> Result<(), String> {
    let facts = donor.draw.as_ref().ok_or("no draw facts")?;
    let inputs = facts.wheels.as_ref().ok_or("no donor profile")?;
    let set = &donor.visual.body;
    let mut changes = Vec::new();
    for corner in 0..4u8 {
        let host = car
            .wheels
            .iter()
            .find(|w| w.place == corner)
            .ok_or("missing corner")?;
        let wheel = donor
            .visual
            .wheels
            .iter()
            .find(|w| w.place == corner)
            .ok_or("missing donor")?;
        let slots: Vec<_> = car
            .parts
            .iter()
            .filter_map(|p| {
                let k = p.item?;
                let t = car.base.items.get(k)?.transform;
                if (0..3).any(|j| (t[3][j] - host.centre[j]).abs() > 1e-3) {
                    return None;
                }
                let role = if p.name == "hub" {
                    PartRole::Rim
                } else if p.name.contains("tread") && p.name.contains("outside") {
                    PartRole::Brake
                } else if p.name.contains("tread") {
                    PartRole::Tire
                } else {
                    return None;
                };
                Some((k, role, p))
            })
            .collect();
        let (_, _, tire) = slots
            .iter()
            .find(|(_, role, p)| *role == PartRole::Tire && p.level == Some(0))
            .ok_or("no tread")?;
        let (lo, hi) = tire.bounds.ok_or("no tyre bounds")?;
        let radius = lo[1].abs().max(hi[1].abs());
        let width = hi[0] - lo[0];
        let axle = (corner / 2) as usize;
        let sr = radius / inputs.tire_radius_m[axle];
        let sx = width / inputs.tire_width_m[axle];
        if ![sr, sx].iter().all(|v| v.is_finite() && *v > 0.) {
            return Err("bad scale".into());
        }
        for role in [PartRole::Rim, PartRole::Tire, PartRole::Brake] {
            let indices: Vec<_> = slots
                .iter()
                .filter(|(_, what, _)| *what == role)
                .map(|s| s.0)
                .collect();
            if indices.is_empty() || (role == PartRole::Rim && indices.len() != 1) {
                return Err("unpaired GT2 slots".into());
            }
            let mut parts = wheel.parts.iter().filter_map(|&i| {
                let f = facts.body.parts.get(i as usize)?;
                if f.role == role && (role != PartRole::Rim || f.source == Some(4)) {
                    set.parts.get(i as usize)
                } else {
                    None
                }
            });
            let inst = parts.next().ok_or("missing donor part")?;
            let sign = if corner % 2 == 0 { -1. } else { 1. };
            if parts.next().is_some()
                || inst.linear != [[sign, 0., 0.], [0., 1., 0.], [0., 0., 1.]]
                || (0..3).any(|i| (inst.origin[i] - f64::from(wheel.centre[i])).abs() > 1e-4)
            {
                return Err("multiple or off-axis parts".into());
            }
            let mut mesh = set
                .meshes
                .get(inst.mesh as usize)
                .ok_or("missing mesh")?
                .clone();
            let mut points = match mesh.positions {
                Positions::F32(v) => v,
                Positions::Q16 {
                    offset,
                    scale,
                    data,
                } => data
                    .iter()
                    .map(|q| std::array::from_fn(|j| offset[j] + scale[j] * f32::from(q[j])))
                    .collect(),
            };
            for p in &mut points {
                p[0] *= sx;
                p[1] *= sr;
                p[2] *= sr;
            }
            mesh.positions = Positions::F32(points);
            if let Some(normals) = &mut mesh.normals {
                for n in normals {
                    let v = [n[0] / sx, n[1] / sr, n[2] / sr];
                    let len = v[0].hypot(v[1]).hypot(v[2]);
                    if len > 0. {
                        *n = v.map(|x| x / len);
                    }
                }
            }
            let mut cv = Conv::new(r, look_of(Some(Title::Gt4)), Some(tex), true, true);
            cv.facts = Some((&facts.states, &facts.body));
            let mut temp = Drawable::default();
            let n = cv
                .place(
                    &set.materials,
                    (SPACE_BODY, inst.mesh),
                    &mesh,
                    inst,
                    inst.variant,
                    None,
                    &mut temp,
                )
                .map_err(|e| format!("{e:?}"))?
                .ok_or("empty draw")?;
            changes.push((indices, role, temp.items[n], temp.passes));
        }
        eprintln!(
            "RIM {} corner {corner} matched tyre={radius:.6} width={width:.6} rim={:.6}",
            donor.id,
            inputs.rim_radius_m[axle] * sr
        );
    }
    for (slots, role, item, passes) in changes {
        for k in slots {
            car.base.items[k] = engine_render::DrawItem {
                transform: car.base.items[k].transform,
                ..item
            };
            car.base.variants.retain(|v| v.item != k);
            car.base.passes.retain(|p| p.item != k);
            for mut p in passes.iter().cloned() {
                p.item = k;
                car.base.passes.push(p)
            }
            if let Some(p) = car.parts.iter_mut().find(|p| p.item == Some(k)) {
                match role {
                    PartRole::Rim => p.name = "paired hub".into(),
                    PartRole::Brake => p.name = "brake tread outside".into(),
                    _ => {}
                }
            }
        }
    }
    Ok(())
}
