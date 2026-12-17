//! A lowered hood follows the shaped shoulder line. Sample only the centre
//! back and neckline so shoulder pads, raised arms and cuffs cannot set its size.
use super::*;

pub(crate) fn hooded(id: &str) -> bool {
    matches!(
        id,
        "harbor_hoodie"
            | "lilac_hoodie"
            | "campus_hoodie"
            | "courier_hoodie"
            | "playground_hoodie"
            | "arcade_anorak"
            | "summit_parka"
    )
}

// The sewn forearms occupy part 1 on long-sleeved cuts.
fn hood_index(id: &str) -> &'static str {
    if outerwear::long_sleeves(id) { "2" } else { "1" }
}

pub(crate) fn is_hood(name: &str) -> bool {
    name.rsplit_once('_').is_some_and(|(id, index)| hooded(id) && index == hood_index(id))
}

pub(super) fn fold(shell: &NativePart) -> Option<NativePart> {
    let id = shell.name.strip_suffix("_0").filter(|id| hooded(id))?;
    let (volume, drop) = match id {
        "summit_parka" => (1.26, 2.4),
        "lilac_hoodie" => (0.88, 1.7),
        "campus_hoodie" => (1.12, 2.25),
        "arcade_anorak" => (0.82, 1.95),
        _ => (1., 2.1),
    };
    let neck = shell
        .positions
        .iter()
        .filter(|p| p[0].abs() < 1.24)
        .map(|p| p[1])
        .max_by(f32::total_cmp)?;
    let shoulder = neck - if outerwear::open(id) { 0.08 } else { 0.29 };
    let back = |down: f32| {
        shell
            .positions
            .iter()
            .filter(|p| p[0].abs() < 0.65 && (p[1] - shoulder + down).abs() < 0.32)
            .map(|p| p[2])
            .min_by(f32::total_cmp)
    };
    let nape = back(0.28)? - 0.22;
    let front = shell
        .positions
        .iter()
        .filter(|p| (p[0].abs() - 1.).abs() < 0.22 && (p[1] - shoulder + 0.81).abs() < 0.18)
        .map(|p| p[2])
        .max_by(f32::total_cmp)
        .unwrap_or(1.);
    let blade = back(1.63)?;
    let scale = (0.85 - 0.12 * nape).clamp(0.88, 1.22);
    let mut hood = NativePart {
        name: format!("{id}_{}", hood_index(id)),
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: None,
        skin_weight_source_topology: None,
        material: shell.material.clone(),
    };
    // Cross section of the rolled binding, hollow, slack fold and return.
    const PROFILE: [(f32, f32); 14] = [
        (-0.24, 0.03),
        (-0.13, -0.07),
        (0.06, -0.06),
        (0.18, 0.01),
        (0.17, 0.10),
        (0.09, 0.14),
        (0.15, 0.25),
        (0.31, 0.48),
        (0.35, 0.70),
        (0.25, 0.91),
        (0.09, 1.),
        (-0.07, 0.96),
        (-0.21, 0.70),
        (-0.28, 0.28),
    ];
    const STEPS: u32 = 36;
    let count = PROFILE.len() as u32;
    for i in 0..=STEPS {
        let u = i as f32 / STEPS as f32;
        let angle = (u - 0.5) * 4.68;
        let (side, rear) = angle.sin_cos();
        let hang = rear.max(0.).powi(2);
        let end = ((1. - (2. * u - 1.).abs()) * 6.).min(1.);
        let x = (1.43 * scale - 0.20 * (1. - end)) * side;
        let z = if rear > 0. {
            nape * rear - 0.30 * rear * (1. - hang)
        } else {
            -(front - 0.09) * rear / 0.696
        };
        let y = shoulder + 0.24 * end - 0.54 * hang - 0.77 * (1. - end);
        // Each section shares one shoulder binding. This keeps the rolled
        // edge together during a wave, even across the front opening.
        let target = Vec3::new(x * 0.73, y - 0.32 - 0.57 * hang, z);
        let anchor = shell
            .positions
            .iter()
            .enumerate()
            .min_by_key(|(_, p)| Vec3::from(**p).distance_squared(target).to_bits())?
            .0;
        for (j, (width, t)) in PROFILE.into_iter().enumerate() {
            let lining = if width < 0. { 0.29 } else { 1. };
            let radius = width * lining * volume * (0.43 + 0.57 * end);
            let depth = if outerwear::open(id) { 0.32 } else { 0.56 };
            let down = t * (depth + hang * (drop - depth));
            let drape = (blade - nape) * hang * ((down + 0.1) / 1.12).clamp(0., 1.);
            hood.positions.push([
                x * (1. - 0.15 * t * hang) + side * radius,
                y - down,
                z + drape - rear * radius,
            ]);
            hood.refs.push(shell.refs[anchor]);
            hood.ref_weights.push(shell.ref_weights[anchor]);
            hood.uvs.push([u, j as f32 / count as f32]);
            if i > 0 {
                let a = (i - 1) * count + j as u32;
                let b = (i - 1) * count + (j as u32 + 1) % count;
                hood.indices
                    .extend([a, a + count, b, b, a + count, b + count]);
            }
        }
    }
    for j in 1..count - 1 {
        let k = STEPS * count;
        hood.indices.extend([0, j, j + 1, k, k + j + 1, k + j]);
    }
    Some(hood)
}

/// Fit the lower locks against the outside of the folded hood. Its inner
/// surface is hollow, so nearest-triangle projection can tuck a tip inside
/// the lining. Supporting planes keep each section on the outside instead.
pub(crate) fn drape_locks(parts: &mut [NativePart], floor: f32) {
    let Some(hood) = parts
        .iter()
        .find(|p| is_hood(&p.name))
    else {
        return;
    };
    let top = hood
        .positions
        .iter()
        .map(|p| p[1])
        .fold(f32::NEG_INFINITY, f32::max);
    let low_lock = |p: &NativePart| {
        p.name.starts_with("hair:sculpt_")
            && p.material["studioFibre"] == "lock"
            && p.positions.iter().any(|v| v[1] < top + 0.48)
    };
    if !parts.iter().any(low_lock) {
        return;
    }
    let mut planes = Vec::with_capacity(73);
    for i in 0..24 {
        let (x, z) = (i as f32 * std::f32::consts::TAU / 24.).sin_cos();
        for lift in [0., 0.52, 1.45] {
            let n = Vec3::new(x, lift, z).normalize();
            let extent = hood
                .positions
                .iter()
                .map(|&p| Vec3::from(p).dot(n))
                .fold(f32::NEG_INFINITY, f32::max);
            planes.push((n, extent));
        }
    }
    planes.push((Vec3::Y, top));
    for part in parts.iter_mut().filter(|p| low_lock(p)) {
        // Head::lock emits contiguous rings. The UV progress resets at
        // each new root, including for mirrored and reduced-detail cuts.
        let sides = if part.material["studioReduced"] == true {
            6
        } else {
            10
        };
        if !part.positions.len().is_multiple_of(sides) || part.uvs.len() != part.positions.len() {
            continue;
        }
        part.material["studioHoodLine"] = json!((top - floor) * 0.1);
        // A folded hood sits behind the neck. Its convex hull extends
        // through the chest, where the side braid already follows the
        // front of the outfit. Only fit the fixed locks to the hood.
        let limit = if part.name.starts_with("hair:sculpt_sidebraid_") {
            part.material["studioFreeLocks"][0].as_u64().map(|n| n as usize)
        } else { None }.unwrap_or(part.positions.len());
        let mut start = 0;
        while start < limit {
            let mut end = start + sides;
            while end < part.positions.len() && part.uvs[end][1] > 0. {
                end += sides;
            }
            let lock = &mut part.positions[start..end];
            let mut bend = Vec3::ZERO;
            let gain = |t: f32| {
                let u = ((t - 0.49) / 0.45).clamp(0., 1.);
                u * u * (3. - 2. * u)
            };
            for (i, ring) in lock.chunks_exact(sides).enumerate() {
                let t = part.uvs[start + i * sides][1];
                if t < 0.59 || ring.iter().all(|v| v[1] >= top + 0.48) {
                    continue;
                }
                let center = ring.iter().map(|&p| Vec3::from(p)).sum::<Vec3>() / sides as f32;
                let &(n, extent) = planes
                    .iter()
                    .max_by(|(a, da), (b, db)| {
                        (a.dot(center) - da).total_cmp(&(b.dot(center) - db))
                    })
                    .unwrap();
                let inner = ring
                    .iter()
                    .map(|&p| n.dot(Vec3::from(p)))
                    .fold(f32::INFINITY, f32::min);
                let gap = 0.43 + extent - inner;
                let extra = (gap / gain(t) - bend.dot(n)).max(0.);
                bend += n * extra;
            }
            // Pitching the head during a slouch brings the rear tips down
            // against the folded lip. Ease those ends up as a unit, leaving
            // the fringe and the lengths in front of the ears untouched.
            let tip = lock[lock.len() - sides..]
                .iter()
                .map(|&p| Vec3::from(p))
                .sum::<Vec3>()
                / sides as f32;
            let rear = ((-tip.z - 0.8) / 0.9).clamp(0., 1.);
            let near = ((top + 0.87 - tip.y) / 0.55).clamp(0., 1.);
            bend.y += 0.23 * rear * near;
            if bend != Vec3::ZERO {
                let bend = bend.clamp_length_max(1.27);
                for (p, uv) in lock.iter_mut().zip(&part.uvs[start..end]) {
                    *p = (Vec3::from(*p) + bend * gain(uv[1])).to_array();
                }
            }
            start = end;
        }
    }
}
