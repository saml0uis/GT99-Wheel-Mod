//! Split native textured brake batches by wheel-local geometry. Keep range indices
//! aligned with GT4's per-range drawing facts (zero counts on the other pass).
use ovol::models::records::mesh::{Indices, Mesh, Positions};
pub(super) fn split(m: &mut Mesh) -> Result<Mesh, String> {
    let Positions::F32(pts) = &m.positions else {
        return Err("brake needs decoded coordinates".into());
    };
    let mut stationary = m.clone();
    let mut discs = 0;
    let mut pads = 0;
    for (i, r) in m.ranges.iter_mut().enumerate() {
        if r.count != 6 {
            return Err("unsupported brake batch".into());
        }
        let mut lo = [f32::INFINITY; 2];
        let mut hi = [f32::NEG_INFINITY; 2];
        for j in r.first..r.first + r.count {
            let k = match &m.indices {
                Indices::U16(v) => v.get(j as usize).map(|&k| k as usize),
                Indices::U32(v) => v.get(j as usize).map(|&k| k as usize),
            }
            .ok_or("brake index")?;
            let p = pts.get(k).ok_or("brake vertex")?;
            for a in 0..2 {
                lo[a] = lo[a].min(p[a + 1]);
                hi[a] = hi[a].max(p[a + 1]);
            }
        }
        let centred = (0..2).all(|a| (hi[a] + lo[a]).abs() < 0.005 * (hi[a] - lo[a]));
        let off = (0..2).any(|a| lo[a] > 0. || hi[a] < 0.);
        if centred {
            stationary.ranges[i].count = 0;
            discs += 1;
        } else if off {
            r.count = 0;
            pads += 1;
        } else {
            return Err("ambiguous brake sprite".into());
        }
    }
    if discs != 1 || pads == 0 {
        return Err("no distinct rotor and caliper".into());
    }
    Ok(stationary)
}
