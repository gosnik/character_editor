//! Split the fitted centre seam of the roomy tee block into two bound
//! fronts. Keep the underlying garment independent of the outer layer.
use super::*;

// The inside of the upper arm is covered further down than the outside.
// Taper across the neutral shoulder-to-elbow axis so raising a hand
// doesn't reveal a missing patch of skin inside the turned cuff.
pub(crate) fn beneath_sleeve(x: f32, y: f32) -> bool {
    let outside = ((x.abs() + 0.72 * y - 5.15) / 0.55).clamp(0., 1.);
    x.abs() < 2.74 - 0.86 * outside || (y > 4.65 && x.abs() < 2.75) || y > 5.36
}

fn copy_vertex(cloth: &mut NativePart, neutral: &mut Vec<[f32; 3]>, i: usize) -> u32 {
    let v = cloth.positions.len() as u32;
    cloth.positions.push(cloth.positions[i]);
    cloth.uvs.push(cloth.uvs[i]);
    cloth.refs.push(cloth.refs[i]);
    cloth.ref_weights.push(cloth.ref_weights[i]);
    neutral.push(neutral[i]);
    v
}

// Return the oriented, unpaired edges. Both ends of the original shirt
// sleeve are open. After shortening it, only the elbow end is stitched.
fn boundary(indices: &[u32], keep: impl Fn(u32) -> bool) -> BTreeMap<u32, u32> {
    let mut edges = BTreeMap::new();
    for t in indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if !keep(a) && !keep(b) { continue; }
            let key = (a.min(b), a.max(b));
            if edges.remove(&key).is_none() {
                edges.insert(key, (a, b));
            }
        }
    }
    edges.into_values().collect()
}

fn ordered_loop(edges: &BTreeMap<u32, u32>, start: u32) -> Result<Vec<u32>, String> {
    let mut ring = vec![start];
    while ring.len() <= edges.len() {
        let next = *edges
            .get(ring.last().unwrap())
            .ok_or("Open workcoat seam")?;
        if next == start {
            return Ok(ring);
        }
        ring.push(next);
    }
    Err("Broken workcoat loop".into())
}

fn join_sleeves(
    shell: &mut NativePart,
    sleeve: &mut NativePart,
    upper: &BTreeMap<u32, u32>,
    pushed: bool,
) -> Result<(), String> {
    let ends = boundary(&sleeve.indices, |_| true);
    let mut distance = vec![usize::MAX; sleeve.positions.len()];
    for sign in [-1., 1.] {
        let start = ends
            .keys()
            .copied()
            .max_by(|&a, &b| {
                (sign * sleeve.positions[a as usize][0])
                    .total_cmp(&(sign * sleeve.positions[b as usize][0]))
            })
            .ok_or("Missing sleeve opening")?;
        for v in ordered_loop(&ends, start)? {
            distance[v as usize] = 0;
        }
    }
    for row in 1..=10 {
        for t in sleeve.indices.chunks_exact(3) {
            if t.iter().any(|&i| distance[i as usize] == row - 1) {
                for &i in t {
                    distance[i as usize] = distance[i as usize].min(row);
                }
            }
        }
    }
    work_cuffs(sleeve, &distance, pushed);
    let first = if pushed { 4 } else { 0 };
    // Remove the hidden overlap. The lower edge now lies one course
    // below the elbow and the upper one ends just above the crease.
    sleeve.indices = sleeve
        .indices
        .chunks_exact(3)
        .filter(|tri| tri.iter().all(|&i| (first..=10).contains(&distance[i as usize])))
        .flatten()
        .copied()
        .collect();
    let lower = boundary(&sleeve.indices, |_| true);

    for sign in [-1., 1.] {
        let a = upper
            .keys()
            .copied()
            .find(|&i| shell.positions[i as usize][0] * sign > 0.)
            .ok_or("Missing coat arm opening")?;
        let b = lower
            .keys()
            .copied()
            .find(|&i| distance[i as usize] == 10 && sleeve.positions[i as usize][0] * sign > 0.)
            .ok_or("Missing elbow seam")?;
        let arm = ordered_loop(upper, a)?;
        let mut forearm = ordered_loop(&lower, b)?;
        forearm.reverse();
        let mut top = Vec::new();
        for &v in &arm {
            let i = v as usize;
            top.push(sleeve.positions.len() as u32);
            sleeve.positions.push(shell.positions[i]);
            sleeve.refs.push(shell.refs[i]);
            sleeve.ref_weights.push(shell.ref_weights[i]);
            sleeve.uvs.push(shell.uvs[i]);
        }
        // Match stitch counts by radial offset from each ring's centre.
        // Carry the exact shoulder bindings across the material boundary.
        let point = |i: u32| Vec3::from(sleeve.positions[i as usize]);
        let center =
            |ring: &[u32]| ring.iter().map(|&i| point(i)).sum::<Vec3>() / ring.len() as f32;
        let (u, l) = (center(&top), center(&forearm));
        let cost = |i: usize, j: usize| {
            let a = point(top[i % top.len()]) - u;
            let b = point(forearm[j % forearm.len()]) - l;
            a.distance_squared(b)
        };
        let start = (0..forearm.len())
            .min_by_key(|&j| cost(0, j).to_bits())
            .unwrap();
        let seam = sleeve.indices.len();
        let (mut i, mut j) = (0, 0);
        while i < top.len() || j < forearm.len() {
            let a = top[i % top.len()];
            let b = forearm[(start + j) % forearm.len()];
            if j == forearm.len()
                || (i < top.len() && cost(i + 1, start + j) < cost(i, start + j + 1))
            {
                i += 1;
                sleeve.indices.extend([a, b, top[i % top.len()]]);
            } else {
                j += 1;
                sleeve
                    .indices
                    .extend([a, b, forearm[(start + j) % forearm.len()]]);
            }
        }
        // Ease the join between the bell and the narrower forearm.
        // Average both sides together, retaining the exact same joint
        // weights and positions on the two copies of the seam.
        let mut sums = vec![(Vec3::ZERO, 0u32); top.len()];
        let mut slots = vec![usize::MAX; shell.positions.len()];
        for (i, &v) in arm.iter().enumerate() {
            slots[v as usize] = i;
        }
        for (part, triangles, upper_side) in [
            (&*shell, shell.indices.as_slice(), true),
            (&*sleeve, &sleeve.indices[seam..], false),
        ] {
            for t in triangles.chunks_exact(3) {
                for &v in t {
                    let index = if upper_side {
                        slots[v as usize]
                    } else {
                        v.wrapping_sub(top[0]) as usize
                    };
                    if let Some((sum, n)) = sums.get_mut(index) {
                        for &other in t {
                            if other != v {
                                *sum += Vec3::from(part.positions[other as usize]);
                                *n += 1;
                            }
                        }
                    }
                }
            }
        }
        for ((&a, &b), (sum, n)) in arm.iter().zip(&top).zip(sums) {
            let original = Vec3::from(shell.positions[a as usize]);
            let p = original.lerp(sum / n.max(1) as f32, 0.82).to_array();
            sleeve.positions[b as usize] = p;
            shell.positions[a as usize] = p;
        }
    }
    knits::compact(sleeve);
    Ok(())
}

// Shape the existing courses of the long shirt into a turned cuff. Work in
// fitted space so the fold follows wrist thickness as well as arm length.
// Each course retains its original elbow/wrist weights and fabric UVs.
fn work_cuffs(sleeve: &mut NativePart, distance: &[usize], pushed: bool) {
    for sign in [-1., 1.] {
        let mut centers = [Vec3::ZERO; 8];
        let mut counts = [0; 8];
        for (&p, &row) in sleeve.positions.iter().zip(distance) {
            if row < centers.len() && p[0] * sign > 0. {
                centers[row] += Vec3::from(p);
                counts[row] += 1;
            }
        }
        if counts.iter().any(|&n| n < 6) {
            continue;
        }
        for (center, count) in centers.iter_mut().zip(counts) {
            *center /= count as f32;
        }
        let axis = (centers[7] - centers[0]).normalize_or_zero();
        // Inner return, rounded lip, broad double layer, then the
        // gathered cloth behind it. Ease a second crease into the elbow.
        let shape = if pushed {
            // Use the forearm courses and their original bindings. Move
            // the return up inside the lip, keeping the wrist free.
            [
                (0., 0.), (0., 0.), (0., 0.), (0., 0.),
                (0.37, 0.01), (-0.08, 0.14), (0.08, 0.16), (-0.04, 0.02),
            ]
        } else {
            [
                (0., 0.),
                (0.02, 0.10),
                (0.08, 0.17),
                (0.04, 0.16),
                (-0.11, 0.135),
                (-0.22, 0.004),
                (0., 0.062),
                (0., 0.015),
            ]
        };
        for (p, &row) in sleeve.positions.iter_mut().zip(distance) {
            if row >= shape.len() || p[0] * sign <= 0. {
                continue;
            }
            let delta = Vec3::from(*p) - centers[row];
            let radial = (delta - axis * delta.dot(axis)).normalize_or_zero();
            let (rise, depth) = shape[row];
            *p = (Vec3::from(*p) + axis * rise + radial * depth).to_array();
        }
    }
}

// Build the fold from the actual border of each sleeve. The turnback
// shares the sleeve's surface weights all the way around the elbow.
fn turnbacks(
    cloth: &mut NativePart,
    neutral: &mut Vec<[f32; 3]>,
    thick: bool,
    bound: bool,
    inset: bool,
) -> BTreeMap<u32, u32> {
    let mut openings = BTreeMap::new();
    // A sleeve with an inset needs only a narrow seam above the elbow.
    // The bare-arm cuts retain their roomy turned edge.

    let mut edges = BTreeMap::new();
    for t in cloth.indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if [a, b].iter().all(|&i| neutral[i as usize][0].abs() > 2.23) {
                let entry = edges.entry((a.min(b), a.max(b))).or_insert((a, b, 0));
                entry.2 += 1;
            }
        }
    }
    for sign in [-1., 1.] {
        let border: Vec<_> = edges
            .values()
            .filter(|&&(a, _, n)| n == 1 && neutral[a as usize][0] * sign > 0.)
            .map(|&(a, b, _)| (a, b))
            .collect();
        if border.len() < 6 {
            continue;
        }
        let center = border
            .iter()
            .map(|&(a, _)| Vec3::from(cloth.positions[a as usize]))
            .sum::<Vec3>()
            / border.len() as f32;
        let axis = Vec3::new(0.63 * sign, -0.74, 0.22).normalize();
        // Bring the inside of the fold above the elbow crease and
        // taper the bell of the source sleeve towards the upper arm.
        for (p, q) in cloth.positions.iter_mut().zip(&*neutral) {
            let side = q[0] * sign;
            if side < 2.02 {
                continue;
            }
            let reach = (side - 2.81) * 0.65 - (q[1] - 3.79) * 0.75;
            let t = ((reach + 1.32) / 1.32).clamp(0., 1.) * ((side - 2.02) * 3.0).clamp(0., 1.);
            let delta = Vec3::from(*p) - center;
            let radial = delta - axis * delta.dot(axis);
            // The source tee balloons immediately behind its narrow hem.
            // Blend that ridge into the fitted lower sleeve on work coats.
            let taper = if inset {
                let shoulder = ((reach + 1.72) / 1.35).clamp(0., 1.);
                let bell = (-reach / 0.12).clamp(0., 1.);
                0.115 + 0.42 * shoulder * bell
            } else {
                0.045
            };
            let lift = (0.16 + 0.26 * q[2].max(0.)) * t * t;
            *p = (center + delta - radial * taper * t - axis * lift
                + Vec3::new(sign * 0.045, 0., 0.23) * t * t
                + Vec3::Z * t * 0.108)
                .to_array();
        }
        if inset {
            // The inset will be sewn directly to this border.
            openings.extend(border);
            continue;
        }
        let center = center - axis * 0.16 + Vec3::new(sign * 0.045, 0., 0.338);
        let radius = if thick { 0.095 } else { 0.076 };
        let mut previous: BTreeMap<_, _> = border.iter().map(|&(a, _)| (a, a)).collect();
        if border.iter().any(|&(_, b)| !previous.contains_key(&b)) {
            continue;
        }
        for (lift, depth) in [(0.04, 0.72), (-0.018, 1.), (-0.22, 0.92), (-0.28, 0.22)] {
            let mut ring = BTreeMap::new();
            for &(a, _) in &border {
                let i = a as usize;
                let delta = Vec3::from(cloth.positions[i]) - center;
                let normal = (delta - axis * delta.dot(axis)).normalize_or_zero();
                let v = copy_vertex(cloth, neutral, i);
                cloth.positions[v as usize] =
                    (center + delta + normal * radius * depth + axis * lift).to_array();
                if bound {
                    // Beyond the chest projection the pattern's third axis
                    // stores distance across the folded cuff. Ring coordinates
                    // keep narrow embroidery parallel to the turned edge.
                    neutral[v as usize] = [sign * 2.5, 3., (0.04 - lift) / 0.32];
                } else {
                    neutral[v as usize][0] += sign * lift;
                }
                ring.insert(a, v);
            }
            for &(a, b) in &border {
                cloth.indices.extend([
                    previous[&b],
                    previous[&a],
                    ring[&a],
                    previous[&b],
                    ring[&a],
                    ring[&b],
                ]);
            }
            previous = ring;
        }
    }
    openings
}

pub(super) fn fit(
    parts: &mut [NativePart],
    bake: &Bake,
    params: &Value,
    pushed: bool,
) -> Result<Option<Vec<[f32; 3]>>, String> {
    let t_pose = s(params, "restPose").is_some_and(|pose| pose.eq_ignore_ascii_case("T"));
    // Both polos use the uniform shirt block. Smooth the exposed rib under
    // the separate collar before fitting any outer layer against it.
    if let Some(polo) = parts.iter_mut().find(|p| matches!(p.name.as_str(), "court_polo_0" | "field_polo_0"))
        && let Some(block) = bake.parts.get("uniform_shirt").and_then(|parts| parts.first())
        && block.positions.len() == polo.positions.len()
    {
        shape_neckline(polo, &block.positions, Neckline::Polo);
    }
    let Some(index) = parts
        .iter()
        .position(|p| p.name.strip_suffix("_0").is_some_and(outerwear::open))
    else {
        return Ok(None);
    };
    let id = parts[index].name.trim_end_matches("_0").to_owned();
    let short = outerwear::cropped(&id);
    let camp = matches!(id.as_str(), "open_cardigan" | "engineer_coat") && parts.iter().any(|p| p.name == "camp_shirt_1");
    let crew = matches!(id.as_str(), "linen_overshirt" | "festival_denim") && parts.iter().any(|p| p.name == "crew_tee_0");
    let raised_thigh = id == "linen_overshirt"
        && parts.iter().any(|p| matches!(p.name.as_str(), "ranch_jeans_0" | "country_slacks_0"));
    let fitted_seat = (id == "open_cardigan" && parts.iter().any(|p| p.name == "ranch_jeans_0"))
        || (id == "linen_overshirt" && parts.iter().any(|p| p.name == "country_slacks_0"));
    let work = outerwear::workcoat(&id);
    let inset = super::adjustable_sleeves(&id)
        && parts.iter().any(|p| p.name.strip_suffix("_1") == Some(id.as_str()));
    let rows = if short { 8 } else { 16 };
    let mut yoke = parts
        .iter()
        .find(|p| p.name.ends_with("_skirt_0"))
        .and_then(|p| p.positions.get(..rows * crate::native_tailoring::SKIRT_RING))
        .unwrap_or_default()
        .to_vec();
    // Fit both open fronts to the finished strap.
    if belted_front(&id)
        && let Some(strap) = parts.iter().find(|p| p.name == "belt_0")
    {
        yoke.extend_from_slice(&strap.positions);
    }
    let cloth = &mut parts[index];
    let knit = id.ends_with("_cardigan") || hoods::hooded(&id);
    let over_skirt = short && knit && !yoke.is_empty();
    let mut neutral = bake
        .parts
        .get(outerwear::block(&id))
        .and_then(|v| v.first())
        .ok_or("Missing overshirt block")?
        .positions
        .clone();
    let count = neutral.len();
    if count == 0
        || cloth.indices.len() % 3 != 0
        || cloth.indices.iter().any(|&i| i as usize >= count)
        || [
            cloth.positions.len(),
            cloth.refs.len(),
            cloth.ref_weights.len(),
            cloth.uvs.len(),
        ]
        .iter()
        .any(|&n| n != count)
    {
        return Err(format!("Invalid overshirt bindings for {id}"));
    }
    let mut seam = BTreeMap::new();
    for i in 0..count {
        let [x, _, z] = neutral[i];
        if x.abs() < 0.0001 && z > 0.35 {
            let other = copy_vertex(cloth, &mut neutral, i);
            seam.insert(i as u32, other);
            neutral[i][0] = 0.0001;
            neutral[other as usize][0] = -0.0001;
        }
    }
    if seam.is_empty() {
        return Err("Missing front seam in overshirt block".into());
    }
    for tri in cloth.indices.chunks_exact_mut(3) {
        if tri.iter().any(|&i| neutral[i as usize][0] < -0.0001) {
            for i in tri {
                if let Some(&other) = seam.get(i) {
                    *i = other;
                }
            }
        }
    }
    // Lifting the arm into a T bind compresses the sleeve root between
    // the upper arm and spine weights. Add seam ease before skinning.
    let side_cut = if t_pose { 0.615 } else { 0.512 };
    let chest_ease = match (t_pose, knit) {
        (true, true) => 0.55,
        (true, false) => 0.51,
        _ => 0.32,
    };
    let mut waist = 0.;
    let mut height = 0.;
    let mut n = 0;
    for (p, q) in cloth.positions.iter().zip(&neutral) {
        if q[1] < -0.56 {
            waist = f32::max(waist, p[0].abs());
            height += p[1] - q[1];
            n += 1;
        }
    }
    if n == 0 {
        return Err("Missing overshirt hem".into());
    }
    let scale = (waist / 2.1).clamp(0.7, 1.8);
    height /= n as f32;
    // Cut on whole horizontal courses. Moving a long hem to the waist
    // would leave it bound to the thighs during a stride.
    let (cut, rise, arch) = match id.as_str() {
        "pearl_cardigan" => (0.805, 0.1, 0.08),
        "festival_denim" => (1.415, 0.16, 0.09),
        "primrose_cardigan" => (1.11, 0.18, 0.2),
        "petal_bolero" => (1.415, 0.46, 0.57),
        "gala_bolero" => (1.415, 0.28, 0.34),
        _ => (0., 0., 0.),
    };
    if short {
        cloth.indices = cloth
            .indices
            .chunks_exact(3)
            .filter(|tri| tri.iter().all(|&i| neutral[i as usize][1] >= cut))
            .flatten()
            .copied()
            .collect();
    }
    for (p, q) in cloth.positions.iter_mut().zip(&mut neutral) {
        let [x, y, z] = *q;
        // Straight side seams over the waist, tapering into the underarm.
        let waist = (1. - ((y - 1.92) / 2.24).powi(2)).max(0.) * (2.48 - x.abs()).clamp(0., 1.);
        if short {
            // Fit the waist over the blouse, without a long coat's seat ease.
            let arm = ((y - 2.25) / 0.88).clamp(0., 1.);
            p[0] *= 1. + (0.015 + 0.175 * arm) * waist * (x.abs() / 1.35).clamp(0., 1.);
        } else {
            p[0] *= 1. + 0.19 * waist * (x.abs() / 1.35).clamp(0., 1.);
        }
        // Cut a curved armscye into the side seam. The block's straight
        // ribs otherwise fill the space that the inner arm swings through.
        let underarm = ((x.abs() - 0.93) / 0.68).clamp(0., 1.)
            * ((2.13 - x.abs()) / 0.35).clamp(0., 1.)
            * (1. - ((y - 3.63) / 1.66).powi(4)).max(0.);
        p[0] -= x.signum()
            * side_cut
            * scale
            * underarm
            * if short {
                ((y - 1.83) / 1.03).clamp(0., 1.)
            } else {
                1.
            };
        if over_skirt {
            // Raise the inside front of the sleeve over the waistband.
            // The back of the sleeve needs the original room at the elbow.
            let gusset = ((x.abs() - 1.36) / 0.37).clamp(0., 1.)
                * ((2.92 - x.abs()) / 0.64).clamp(0., 1.)
                * (1. - ((y - 3.67) / 1.08).powi(2)).max(0.);
            p[1] += 0.30 * gusset * ((z + 0.12) / 0.58).clamp(0., 1.);
        }
        // Leave room for the base of the neck when one shoulder rises.
        let neck =
            ((y - 5.45) / 0.41).clamp(0., 1.) * (1. - ((x.abs() - 0.85) / 0.62).powi(2)).max(0.);
        p[0] += x.signum() * 0.14 * neck;
        if short {
            let shoulder = ((y - 5.27) / 0.43).clamp(0., 1.) * (1.45 - x.abs()).clamp(0., 1.);
            p[1] += 0.105 * shoulder;
        }
        // Allow room across the upper chest where the side seam
        // transitions into the front of the sleeve.
        let chest = (1. - ((x.abs() - 1.6) / 0.75).powi(2)).max(0.)
            * (1. - ((y - 5.1) / 0.9).powi(2)).max(0.)
            * z.clamp(0., 1.);
        p[0] += x.signum() * chest_ease * chest;
        if crew {
            // The tee's rib band travels with the shoulder. Lift the open
            // yoke above it and turn the front away from the clavicle.
            let neck = ((y - 5.03) / 0.63).clamp(0., 1.) * ((1.96 - x.abs()) / 0.93).clamp(0., 1.);
            // Add width over the tucked tee corner as the shoulder rotates
            // toward the chin. Preserve the depth at the centre opening.
            let shoulder = ((x.abs() - 0.65) / 0.35).clamp(0., 1.);
            let rear = ((0.65 - z) / 0.48).clamp(0., 1.);
            p[1] += (0.32 - 0.16 * rear) * neck;
            p[2] += (0.81 - 0.12 * shoulder) * neck * ((z + 0.10) / 0.48).clamp(0., 1.);
            let clavicle = (1. - ((z - 0.42) / 0.47).powi(2)).max(0.);
            p[0] += x.signum() * (0.12 + 0.13 * shoulder) * neck * clavicle;
        }
        if camp {
            let neck = ((y - 4.95) / 0.53).clamp(0., 1.) * ((1.48 - x.abs()) / 0.5).clamp(0., 1.);
            p[1] += 0.12 * neck;
            p[0] += x.signum() * (if work { 0.055 } else { -0.075 }) * neck * ((z - 0.05) / 0.5).clamp(0., 1.);
            p[2] += 0.55 * neck * ((z + 0.05) / 0.42).clamp(0., 1.);
        }
        if work {
            p[0] += x.signum() * 0.20 * chest;
            p[1] += 0.12 * chest;
            // Roll only the neckline over the shirt collar. Keep the
            // lower facing close to the shirt during an arm swing.
            let collar = ((y - 5.04) / 0.48).clamp(0., 1.)
                * ((1.1 - x.abs()) / 0.58).clamp(0., 1.)
                * ((z - 0.28) / 0.4).clamp(0., 1.);
            // A floating front corner leaves space for the tucked shirt
            // when a high knee tips the coat away from the waist.
            let facing = ((2.45 - y) / 0.99).clamp(0., 1.) * ((y + 0.75) / 1.5).clamp(0., 1.)
                * ((1.45 - x.abs()) / 0.77).clamp(0., 1.) * (z - 0.5).clamp(0., 1.);
            p[2] += 0.24 * facing;
            if belted_front(&id) && !yoke.is_empty() {
                // Leave space below the belt as the hip tips the shorter
                // front panel inward at the start of the stride.
                // The narrower knit opening crosses the buckle at heel
                // strike. Ease the hanging front only, clear of the arms.
                let ease = if id == "veranda_cardigan" {
                    let corner = ((x.abs() - 0.56) / 0.70).clamp(0., 1.);
                    (0.53 + 0.29 * corner) * ((z - 0.18) / 0.85).clamp(0., 1.)
                        * (2.65 - x.abs()).clamp(0., 1.)
                } else {
                    0.16 * (z - 0.33).clamp(0., 1.) * (2.38 - x.abs()).clamp(0., 1.)
                };
                p[2] += ease * ((2.35 - y) / 1.2).clamp(0., 1.);
            }
            p[2] += 0.25 * collar;
            p[1] += 0.13 * collar;
        }
        if short {
            // The open shoulder rotates toward the chest at heel strike.
            let ease = if id == "primrose_cardigan" {
                0.17
            } else {
                0.115
            };
            p[0] += x.signum() * ease * chest;
        }
        // Let the back yoke follow a raised shoulder blade.
        let shoulder = ((y - 4.58) / 0.62).clamp(0., 1.)
            * ((0.23 - z) / 0.49).clamp(0., 1.)
            * (1. - ((x.abs() - 1.54) / 1.04).powi(2)).max(0.);
        if id == "festival_denim" {
            // Add room over the sleeve head as the upper arm turns inward
            // against the shoulder during the hand-to-temple gesture.
            let neck = ((y - 4.84) / 0.51).clamp(0., 1.)
                * (1. - ((x.abs() - 1.2) / 0.96).powi(2)).max(0.);
            let sleeve_head = ((y - 4.1) / 0.64).clamp(0., 1.)
                * ((x.abs() - 1.24) / 0.53).clamp(0., 1.);
            p[0] += x.signum() * (0.24 * neck + 0.15 * sleeve_head);
            p[1] -= 0.08 * neck;
        }
        p[2] -= 0.11 * shoulder;
        p[1] += 0.07 * shoulder;
        let edge = (1. - (y + 0.72) / 1.6).clamp(0., 1.);
        p[1] += (height + y - p[1]) * edge;
        if work && z < 0. {
            // Shape a walking vent at centre back. The two sides follow
            // opposite thighs while this short arch hangs from the pelvis.
            let back = (-z / 0.8).clamp(0., 1.) * ((1.8 - y) / 1.8).clamp(0., 1.);
            let arch = (1. - (x / 0.87).abs()).max(0.);
            p[1] += 0.87 * arch * ((0.75 - y) / 1.52).clamp(0., 1.) * back;
            p[2] -= (0.14 + 0.16 * arch) * back;
        }
        let front = ((z - 0.35) * 1.9).clamp(0., 1.);
        if short && x.abs() < 2.12 {
            let bottom = ((3.9 - y) / (3.9 - cut)).clamp(0., 1.);
            let corner = front * (1. - x.abs() / 1.18).max(0.).powi(2);
            let level = ((cut + 0.81 - y) / 0.81).clamp(0., 1.);
            p[1] += (height + y - p[1]) * level * 0.64;
            // Shape the front hem over the raised skirt as the knee comes up.
            let skirt_rise = if over_skirt {
                0.68 * ((z + 0.32) / 0.88).clamp(0., 1.) * bottom
            } else {
                0.
            };
            p[1] += (rise + arch * corner * bottom + skirt_rise) * bottom;
            q[1] = (y - cut) * 6.32 / (5.6 - cut);
        }
        let spread = (1. - x.abs() / 1.95).max(0.) * front;
        if spread == 0. {
            continue;
        }
        let collar = ((y - 4.08) / 1.45).clamp(0., 1.);
        let half = if knit { 0.43 } else { 0.545 };
        let shift = spread
            * if short {
                outerwear::opening(&id, q[1])
            } else {
                half + 0.24 * collar + 0.085 * edge
            };
        let roll = (1. - x.abs() / 0.33).max(0.);
        let mut opening = shift * scale;
        if short {
            let neck = ((y - 3.86) / 1.35).clamp(0., 1.);
            // A broader shirt can already push the seam apart. Limit the
            // inward roll against the actual clearance over a narrow shirt.
            let reduction = 0.74 * neck * (1. - x.abs() / 1.14).max(0.) * front;
            let reveal = if id == "festival_denim" { 0.37 } else { 0.18 };
            let room = p[0] * x.signum() + opening - reveal * front;
            opening -= reduction.min(room.max(0.));
        }
        p[0] += x.signum() * opening;
        p[2] += scale * (0.072 + roll * (0.065 + 0.14 * collar)) * front;
        // Project the button band in pattern space before body deformation.
        q[0] = x + x.signum() * shift;
        if !short {
            q[1] = y + 0.72;
            if id == "linen_overshirt" && q[1] > 5.4 {
                // Raise the fold off the placket and ease it back into the yoke.
                let band = q[0].abs() - half - 0.24 * collar;
                let inside = outerwear::linen_collar(band, q[1]);
                let fold = ((inside + 0.115) / 0.23).clamp(0., 1.) * front;
                p[2] += 0.115 * fold;
                p[1] -= 0.075 * fold * (6.35 - q[1]).clamp(0., 1.);
            }
        }
    }
    if short {
        // Keep pattern coordinates in the same original-index order as
        // the compacted cloth for the subsequent tailoring projection.
        let mut used = vec![false; neutral.len()];
        for &i in &cloth.indices {
            used[i as usize] = true;
        }
        neutral = neutral
            .into_iter()
            .zip(used)
            .filter_map(|(q, keep)| keep.then_some(q))
            .collect();
        knits::compact(cloth);
    }
    // Ease the hem over the trouser seat. Measure from the actual lower
    // edge so a cropped knit gets the same clearance as the longer shirts.
    let hem = cloth
        .positions
        .iter()
        .map(|p| p[1])
        .fold(f32::INFINITY, f32::min);
    // At a fuller waist the shirt rises with the pelvis while the open
    // front hangs from the chest. Leave the fronts room to slide past
    // the raised thigh, tapering this allowance toward the side seams.
    let abdomen = params["modifiers"]["stomach/stomach-pregnant"].as_f64().unwrap_or(0.) as f32;
    let ease = (abdomen * 0.85).clamp(0., 0.38);
    for p in &mut cloth.positions {
        if ease > 0. && !short {
            let front = ((p[2] - 0.5) / 1.15).clamp(0., 1.);
            let lower = ((hem + 3.25 - p[1]) / 1.65).clamp(0., 1.);
            let allowance = ease * lower * front;
            if id == "linen_overshirt" {
                // The rolled placket already sits forward of the shirt.
                // Let it open sideways while the cloth above the moving
                // thigh takes more of the depth, softening the waist fold.
                let band = ((1.55 - p[0].abs()) / 0.85).clamp(0., 1.);
                let hip = ((hem + 1.7 - p[1]) / 0.65).clamp(0., 1.);
                p[0] += p[0].signum() * allowance * band * 0.72;
                p[2] += allowance * (1. + 0.32 * hip - 0.94 * band);
            } else {
                p[2] += allowance;
            }
        }
        let flare = ((hem + 2.85 - p[1]) / 2.3).clamp(0., 1.);
        if flare > 0. {
            let outward = Vec3::new(p[0], 0., p[2] - 0.25).normalize_or_zero();
            // Let the lower front edge skim over the raised trouser thigh.
            if raised_thigh {
                p[2] += 0.16 * outward.z.max(0.) * flare * flare;
            }
            // At toe-off the back of the trouser leg sweeps into the side
            // seam. Raise the rear edge above the fold, tapering to the waist.
            if fitted_seat {
                let rear = (-outward.z * 2.).clamp(0., 1.);
                p[1] += 0.18 * rear * flare * flare;
            }
            *p = (Vec3::from(*p) + outward * (if short { 0.055 } else if work { 0.24 } else { 0.12 }) * flare).to_array();
        }
    }
    // The raised waistband and its embroidery can stand proud of the
    // original garment proxy. Fit only the lower edge of the jacket to
    // the assembled skirt, tapering off above the first course.
    if !yoke.is_empty() {
        let top = yoke.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        // A long hem swings with each thigh while the skirt bridges the
        // stride. Reserve extra room over the seat for that relative motion.
        let clearance = if short { 0.099 } else if belted_front(&id) { 0.28 } else { 0.215 };
        let limit = if short { 0.46 } else { 1.65 };
        for p in &mut cloth.positions {
            if p[1] > top + 0.52 {
                continue;
            }
            let radial = Vec3::new(p[0], 0., p[2] - 0.25);
            let dir = radial.normalize_or_zero();
            let mut lift = 0f32;
            for &[x, y, z] in &yoke {
                let depth = (x - p[0]) * dir.x + (z - p[2]) * dir.z;
                let gap = ((y - p[1]).abs() - 0.16).max(0.);
                lift = lift.max(depth + clearance - 0.87 * gap);
            }
            *p = (Vec3::from(*p) + dir * lift.min(limit)).to_array();
        }
    }
    if id == "courier_hoodie" {
        // Leave room for the back of the neck as the shoulders turn.
        for (v, &[x, y, z]) in cloth.positions.iter_mut().zip(&neutral) {
            v[2] -= 0.067 * ((y - 4.35) / 0.85).clamp(0., 1.) *
                (1.45 - x.abs()).clamp(0., 1.) * ((0.12 - z) / 0.45).clamp(0., 1.);
        }
    }
    if crew || camp || id == "courier_hoodie" {
        shape_neckline(cloth, &neutral, if knit { Neckline::Knit } else { Neckline::Woven });
    }
    let sleeve_start = neutral.len();
    let bound = outerwear::bound_cuffs(&id);
    let openings = turnbacks(cloth, &mut neutral, knit, bound, inset);
    if bound {
        for q in &mut neutral[..sleeve_start] {
            if q[0].abs() >= 2.12 {
                q[2] = 0.;
            }
        }
    }
    if inset {
        let (front, rest) = parts.split_at_mut(index + 1);
        let sleeve = rest
            .iter_mut()
            .find(|p| p.name.strip_suffix("_1") == Some(id.as_str()))
            .ok_or("Missing workcoat sleeve")?;
        join_sleeves(&mut front[index], sleeve, &openings, pushed)?;
    }
    if matches!(id.as_str(), "linen_overshirt" | "courier_hoodie" | "veranda_cardigan")
        && let Some(tee) = parts.iter_mut().find(|part| part.name == "crew_tee_0")
        && let Some(block) = bake.parts.get("uniform_shirt").and_then(|parts| parts.first())
        && block.positions.len() == tee.positions.len()
    {
        // The shoulder cut terminates behind the lapel. Smooth the visible
        // rib and its cut ends before projecting the topstitching.
        shape_neckline(tee, &block.positions, Neckline::Crew);
    }
    Ok(Some(neutral))
}

// A raised yoke flares towards the hips. Fit the top, middle and bottom
// of the leather independently so the top edge stays against the waist.
fn cinch_yoke(parts: &mut [NativePart], block: &[Template]) {
    const N: usize = crate::native_tailoring::SKIRT_RING;
    let Some(index) = parts.iter().position(|p| p.name.ends_with("_skirt_0")) else {
        return;
    };
    let (left, rest) = parts.split_at_mut(index);
    let (skirt, right) = rest.split_first_mut().unwrap();
    let Some(rows) = skirt.positions.get(..4 * N) else {
        return;
    };
    let cy = rows[N][1];
    let pitch = (rows[0][1] - cy).max(0.001);
    let directions: [[f32; 2]; 4 * N] = std::array::from_fn(|i| {
        let [x, _, z] = rows[i];
        let length = x.hypot(z - 0.27).max(0.001);
        [x / length, (z - 0.27) / length]
    });
    // Project each ring onto the strap direction, then interpolate the
    // support between rings. This also accounts for asymmetrical folds.
    let reach = |row: f32, dx: f32, dz: f32| {
        let i = (row as usize).min(2);
        let extent = |index: usize| {
            rows[index * N..(index + 1) * N].iter()
                .map(|p| p[0] * dx + (p[2] - 0.27) * dz)
                .fold(0_f32, f32::max)
        };
        let a = extent(i);
        a + (extent(i + 1) - a) * (row - i as f32)
    };
    let front = 0.27 + reach(1., 0., 1.);
    for src in block {
        let Some(part) = left.iter_mut().chain(right.iter_mut()).find(|p| p.name == src.name) else {
            continue;
        };
        for (i, (v, &[x, y, z])) in part.positions.iter_mut().zip(&src.positions).enumerate() {
            let h = cy + (y - 1.57) * 1.15;
            *v = if src.name == "belt_0" {
                let u = x / 1.81;
                let w = (z - 0.39) / 1.23;
                let len = u.hypot(w).max(0.01);
                let (dx, dz) = (u / len, w / len);
                // The stock belt sits lower and picks up upper-leg motion.
                // Follow the nearest yoke anchor through the stride instead.
                let level = ((rows[0][1] - h) / pitch).clamp(0., 3.);
                let row = level.round() as usize;
                let aligned = |j: usize| directions[j][0] * dx + directions[j][1] * dz;
                let anchor = (row * N..(row + 1) * N)
                    .max_by(|&a, &b| aligned(a).total_cmp(&aligned(b))).unwrap();
                part.refs[i] = skirt.refs[anchor];
                part.ref_weights[i] = skirt.ref_weights[anchor];
                // The stock strap runs up the outside and back down the
                // lining. Keep 3.5 mm of leather even at the centre back.
                let outer = i < src.positions.len() / 2;
                let r = reach(level, dx, dz) + if outer { 0.123 } else { 0.088 };
                [dx * r, h, 0.27 + dz * r]
            } else {
                [x * 1.18, h, front + 0.158 + (z - 1.57)]
            };
        }
        if src.name == "belt_1" {
            part.material["color"] = json!("#d7a54f");
            part.material["metallic"] = json!(0.62);
        }
    }
}

// Fit the belt to the dressed waist. Retain the stock strap's thickness,
// buckle relief and pelvis bindings while levelling its top and bottom.
pub(super) fn cinch(parts: &mut [NativePart], layers: &[u8], bake: &Bake, neutral: &[[f32; 3]], tucked: bool) {
    // The standalone tank and knit vest share the sleeveless dress block.
    // Their hems also need to tuck behind a selected belt and buckle.
    let fitted_waist =
        |id: &str| id == "gallery_blouse" || super::is_bodice(id) || knits::block(id) == "tank_top";
    // These open fronts leave the centre of the waistband exposed.
    // Shape the belt around the inner clothes before draping the open front.
    let fitted = parts.iter().any(|p| p.name.strip_suffix("_0").is_some_and(belted_front));
    if (layers.contains(&3) && !fitted)
        || !parts
            .iter()
            .any(|p| p.name.strip_suffix("_0").is_some_and(fitted_waist))
    {
        return;
    }
    let Some(belt) = parts
        .iter()
        .find(|p| p.name == "belt_0" && !p.positions.is_empty())
    else {
        return;
    };
    let Some(block) = bake.parts.get("belt") else {
        return;
    };
    if tucked {
        return cinch_yoke(parts, block);
    }
    let cy = belt.positions.iter().map(|v| v[1]).sum::<f32>() / belt.positions.len() as f32;
    let (mut width, mut back, mut front) = (0f32, f32::INFINITY, f32::NEG_INFINITY);
    for (cloth, &layer) in parts.iter_mut().zip(layers) {
        if !matches!(layer, 1 | 2) {
            continue;
        }
        for (i, v) in cloth.positions.iter_mut().enumerate() {
            // A long sleeve can cross the belt in the fitting pose. Its
            // wrist must neither set the waist radius nor tuck into it.
            if layer == 2 && neutral[cloth.refs[i][0] as usize][0].abs() > 2.28 {
                continue;
            }
            if layer == 2 && v[1] < cy + 0.35 {
                v[1] = cy + 0.35 - (cy + 0.35 - v[1]).min(1.2) * 0.4;
            }
            if (v[1] - cy).abs() < 0.33 {
                width = width.max(v[0].abs());
                back = back.min(v[2]);
                front = front.max(v[2]);
            }
        }
    }
    if width == 0. || front <= back {
        return;
    }
    let mid = (front + back) * 0.5;
    // On the standalone sleeveless cuts the waistband sits above the
    // shirt hem at the back. Seat the strap over that seam, above the hip
    // flare, without moving the tucked cloth or the pelvis bindings.
    let sleeveless = parts
        .iter()
        .any(|part| matches!(part.name.as_str(), "tank_top_0" | "argyle_vest_0"));
    // A wider waistband and the tucked Gallery blouse meet at the
    // side seams. Allow room there as the pelvis turns under the shirt.
    let gallery = parts.iter().any(|p| p.name == "gallery_blouse_0")
        && parts.iter().any(|p| p.name == "palazzo_pants_0");
    // The raised tailoring panels move with the shirt across the
    // waistband. Leave the same clearance as the tucked Gallery set.
    let supper = parts.iter().any(|p| p.name == "supper_vest_0");
    // The plain trouser block sits closer to the hips than the
    // turned cuts, which also have a raised waistband.
    let slim = supper && !parts.iter().any(|p| p.name.strip_suffix("_0")
        .is_some_and(super::separates::trouser));
    // The trade bibs carry raised panels with the same hip clearance
    // requirement as the Supper club vest. Include the panels at the side.
    let apron = parts.iter().any(|p| matches!(p.name.as_str(),
        "cable_vest_0" | "rail_bib_0" | "ranger_vest_0" | "wayfinder_vest_0" | "inn_apron_0" | "pastry_apron_0" | "patrol_shirt_0"));
    // The raised denim bib swings across the strap on a running
    // stride. Carry the same 4 mm clearance through to the buckle.
    let bib_ease = if parts.iter().any(|p| p.name == "rail_bib_0") { 0.04 } else { 0. };
    let dance = parts.iter().any(|p| p.name == "dance_slacks_0");
    let aline = parts.iter().any(|p| p.name == "aline_skirt_0");
    let fitted_pair = fitted || gallery || parts.iter().any(|p| p.name == "utility_cargos_0") || supper || apron || parts.iter().any(|p| matches!(p.name.as_str(), "sunset_knit_0" | "golf_vest_0" | "solstice_shirt_0" | "meadow_blouse_0" | "terrace_shirt_0" | "ledger_shirt_0"));
    // On a high pastry yoke the original waist can land on the moving
    // flare. Keep the strap above it, leaving the tuck line unchanged.
    let rise = if sleeveless {
        0.09
    } else if parts.iter().any(|p| p.name == "pastry_apron_0") {
        parts.iter().find(|p| p.name == "pastry_skirt_0")
            .map(|p| p.positions.iter().map(|v| v[1]).fold(cy, f32::max))
            .map_or(0., |top| (top - cy - 0.88).clamp(0., 0.36))
    } else {
        0.
    };
    for src in block {
        let Some(part) = parts.iter_mut().find(|p| p.name == src.name) else {
            continue;
        };
        for (v, &[x, y, z]) in part.positions.iter_mut().zip(&src.positions) {
            let h = cy + rise + (y - 1.57) * 1.15;
            *v = if src.name == "belt_0" {
                let u = x / 1.81;
                let w = (z - 0.39) / 1.23;
                let len = u.hypot(w).max(0.01);
                let power = if fitted_pair { 0.73 } else { 0.84 };
                let axis = |q: f32| q.signum() * (q.abs() / len).powf(power);
                // The trouser sides follow the upper legs through a stride.
                // Flare the lower rear edge by up to 6 mm, tapering to zero
                // at the top of the strap and towards the fixed buckle.
                let flare = if sleeveless || fitted_pair {
                    0.06 * ((1.77 - y) / 0.4).clamp(0., 1.)
                        * ((0.42 - axis(w)) / 0.48).clamp(0., 1.)
                } else {
                    0.
                };
                let allowance = if fitted_pair {
                    // Give the hip another 2.5 mm at heel strike without
                    // opening up the buckle or centre back.
                    0.13 + 0.025 * axis(u).powi(2)
                } else {
                    0.085
                };
                // Clear the longer waistcoat hem at the hips and back.
                // Take in only the side seam on slim trousers. The front
                // corners of the vest still swing out during a run.
                let hem = if supper || apron {
                    let side = if slim { (1. - 3. * axis(w).abs()).max(0.) } else { 0. };
                    (0.055 - 0.025 * side) * (1. - axis(w).max(0.).powi(4))
                } else {
                    0.
                };
                // The back pleats swing out as the trailing leg extends.
                // Add room behind the waistband without moving the buckle.
                let rear = if dance { 0.045 * (-axis(w)).max(0.) } else { 0. };
                // The A-line front rises diagonally with the leading leg.
                // Ease the corners without moving the centre under the buckle.
                let corner = if aline {
                    0.095 * (axis(u).abs() * axis(w).max(0.) * 2.).min(1.)
                } else {
                    0.
                };
                let ease = corner + rear + allowance + (len - 1.).clamp(-0.055, 0.035) + flare + hem + bib_ease;
                [
                    axis(u) * (width + ease),
                    h,
                    mid + axis(w) * (front - mid + ease),
                ]
            } else {
                [
                    x * 1.18,
                    h,
                    front + bib_ease + (if fitted_pair { 0.165 } else { 0.12 }) + (z - 1.57),
                ]
            };
        }
        if src.name == "belt_1" {
            part.material["color"] = json!("#d7a54f");
            part.material["metallic"] = json!(0.62);
        }
    }
}

// Two turned points replace the standing collar where it would pass
// through the cardigan. Measure the V after fitting the inner shirt.
pub(super) fn camp_collar(parts: &mut [NativePart], params: &Value) {
    let Some(index) = parts.iter().position(|p| p.name == "camp_shirt_1") else {
        return;
    };
    let Some(shirt) = parts.iter_mut().find(|p| p.name == "camp_shirt_0") else {
        return;
    };
    let Some([_, y, z]) = shirt
        .indices
        .iter()
        .map(|&i| shirt.positions[i as usize])
        .filter(|p| p[0].abs() < 0.075 && p[2] > 0.)
        .max_by(|a, b| a[1].total_cmp(&b[1]))
    else {
        return;
    };
    let compact = params["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios"));
    let steps = 4;
    let cols = if compact { 4 } else { 7 };
    // Wider facets on the compact fold cut further inside its arc.
    // Allow for that chord so the trim stays under the turned edge.
    let roll = if compact { 0.078 } else { 0.068 };
    let stations = [
        (0.035, 0.47, 0.50),
        (0.18, 0.155, 0.58),
        (0.35, 0.30, 0.67),
        (0.53, 0.46, 0.715),
        (0.715, 0.60, 0.775),
    ];
    let nearest = |target: Vec3| {
        let distance = |p: &[f32; 3]| Vec3::from(*p).distance_squared(target);
        let i = shirt
            .indices
            .iter()
            .map(|&j| (j as usize, &shirt.positions[j as usize]))
            .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))
            .unwrap()
            .0;
        shirt.refs[i][0]
    };
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for side in [-1., 1.] {
        let refs = [
            nearest(Vec3::new(0., y, z)),
            nearest(Vec3::new(side * 0.43, y + 0.36, z - 0.10)),
            nearest(Vec3::new(side * 0.45, y + 0.08, z - 0.05)),
        ];
        for row in 0..=(stations.len() - 1) * steps {
            let i = (row / steps).min(stations.len() - 2);
            let t = (row - i * steps) as f32 / steps as f32;
            let (h0, a0, b0) = stations[i];
            let (h1, a1, b1) = stations[i + 1];
            let h = h0 + (h1 - h0) * t;
            let a = a0 + (a1 - a0) * t;
            let b = b0 + (b1 - b0) * t;
            for col in 0..=cols {
                let w = col as f32 / cols as f32;
                let x = a + (b - a) * w;
                let fold = roll * (w * std::f32::consts::PI).sin() + 0.045 * (1. - w);
                let p = [
                    side * x,
                    y + h,
                    z + 0.185 - 0.20 * h + fold - 0.50 * (h - 0.5).max(0.),
                ];
                let rise = (h / 0.63).clamp(0., 1.);
                let outer = (x / 0.65).min(1.);
                let weights = [(1. - rise) * (1. - outer), rise, (1. - rise) * outer];
                let c = vertices.len() as u32;
                vertices.push((p, refs, weights, [side * x, h]));
                if row > 0 && col > 0 {
                    let a = c - cols as u32 - 2;
                    if side > 0. {
                        indices.extend([a, a + 1, c, a, c, c - 1]);
                    } else {
                        indices.extend([a, c, a + 1, a, c - 1, c]);
                    }
                }
            }
        }
    }
    // Ease the shirt front under the folded points, keeping both
    // layers clear of the chest when the shoulders rotate forward.
    for p in &mut shirt.positions {
        let h = (p[1] - y + 1.25).clamp(0., 1.);
        let front = (p[2] / 0.68).clamp(0., 1.);
        let height = p[1] - y;
        // The shirt needs a return behind the placket when viewed in profile.
        let wing = ((p[0].abs() - 0.78) / 0.58).clamp(0., 1.)
            * ((0.38 - height) / 0.6).clamp(0., 1.)
            * ((height + 2.5) / 0.85).clamp(0., 1.);
        let chest = ((-height - 0.97) / 0.4).clamp(0., 1.);
        p[0] += p[0].signum() * (-0.045 + 0.32 * chest) * wing;
        let ease = ((p[0].abs() - 0.51) / 0.33).clamp(0., 1.) * ((0.14 - height) / 0.28).clamp(0., 1.);
        let room = (z - 0.24 * height - p[2] - 0.035 + 0.065 * ease).max(0.);
        p[2] += (h * front * (0.16 + 0.05 * ease)).min(room) - 0.012 * wing * (1. - chest);
        // Unroll the shoulder under the cardigan. The upper edge of
        // the original stand turns back towards the neck here.
        let shoulder =
            ((height + 0.42) / 0.78).clamp(0., 1.) * ((p[0].abs() - 0.32) / 0.44).clamp(0., 1.);
        p[1] += 0.06 * shoulder;
        p[2] += shoulder * (z - 0.24 * height - 0.10 - p[2]).max(0.) * 0.67;
        // Round the side of the yoke where the chest turns into the
        // armhole. Keep the free collar point clear above it.
        let side = ((p[0].abs() - 0.68) / 0.19).clamp(0., 1.);
        p[2] += 0.075 * side * (1. - ((height - 0.12) / 0.42).powi(2)).max(0.);
    }
    // Drop the rear shoulder seam clear of the base of the neck when
    // the wearer tilts toward the raised elbow.
    let narrow = (-params["modifiers"]["torso/torso-scale-horiz"].as_f64().unwrap_or(0.) as f32)
        .clamp(0., 1.);
    // Apply the same change on both sides of the sewn armhole.
    for shell in parts.iter_mut().filter(|p| matches!(p.name.as_str(), "open_cardigan_0" | "engineer_coat_0")
        || (narrow > 0. && matches!(p.name.as_str(), "open_cardigan_1" | "engineer_coat_1")))
    {
        for [x, py, depth] in &mut shell.positions {
            let high = ((*py - y - 0.115) / 0.50).clamp(0., 1.);
            let rear = ((0.85 - *depth) / 0.55).clamp(0., 1.);
            *py -= 0.12 * high * rear * ((2.8 - x.abs()) / 0.5).clamp(0., 1.);
            if narrow > 0. {
                // Take up the front roll as the shoulder pivot moves inward.
                // The outer yoke must clear the swinging arm as well as the
                // collar points. Ease the rear seam down under a tilted neck.
                let across = ((2.75 - x.abs()) / 0.8).clamp(0., 1.);
                let chest = ((*py - y + 1.75) / 1.0).clamp(0., 1.);
                let front = ((*depth - 0.3) / 0.5).clamp(0., 1.);
                *depth -= 0.175 * narrow * front * chest * across;
                *py -= 0.105 * narrow * rear * across * ((*py - y + 0.75) / 0.8).clamp(0., 1.);
            }
        }
    }
    let collar = &mut parts[index];
    collar.material["doubleSided"] = json!(true);
    collar.indices = indices;
    collar.positions.clear();
    collar.refs.clear();
    collar.ref_weights.clear();
    collar.uvs.clear();
    for (p, refs, weights, uv) in vertices {
        collar.positions.push(p);
        collar.refs.push(refs);
        collar.ref_weights.push(weights);
        collar.uvs.push(uv);
    }
}

fn belted_front(id: &str) -> bool {
    matches!(id, "rally_jacket" | "veranda_cardigan")
}

#[derive(Clone, Copy)]
enum Neckline {
    Crew,
    Polo,
    Knit,
    Woven,
}

// The yoke is fitted to individual shoulder landmarks. Fair the free
// edge along its own seam to avoid a stepped silhouette at the neck.
// Preserve the original UVs, surface references and vertex budget.
fn shape_neckline(cloth: &mut NativePart, neutral: &[[f32; 3]], cut: Neckline) {
    let (start, height, width) = match cut {
        Neckline::Crew | Neckline::Polo => (5.16, 0.54, 1.24),
        _ => (5.4, 0.68, 1.56),
    };
    // Keep both neighbours at the ends of the seam, without sorting
    // every triangle on the torso and sleeves into the edge map.
    let neckline = |i: u32| {
        let [x, y, _] = neutral[i as usize];
        y >= start && x.abs() <= width
    };
    let edges = boundary(&cloth.indices, neckline);
    let previous: BTreeMap<_, _> = edges.iter().map(|(&a, &b)| (b, a)).collect();
    let seam: Vec<_> = edges.iter().filter_map(|(&a, &b)| {
        if !neckline(a) { return None; }
        let prev = *previous.get(&a)?;
        let [x, y, z] = neutral[a as usize];
        let mut turn = ((y - start) / height).clamp(0., 1.);
        if matches!(cut, Neckline::Polo) {
            // Keep the back rim on its shoulder bindings under the collar.
            turn *= ((z - 0.15) / 0.43).clamp(0., 1.);
        } else if !matches!(cut, Neckline::Crew) {
            let front = ((z + 0.08) / 0.78).clamp(0., 1.);
            let p = &mut cloth.positions[a as usize];
            let knit = matches!(cut, Neckline::Knit);
            p[0] -= x.signum() * turn * front * if knit { 0.15 } else { 0.085 };
            p[1] += turn * front * if knit { 0.105 } else { 0.09 };
            p[2] += 0.11 * turn * front;
        }
        Some((prev as usize, a as usize, b as usize, turn))
    }).collect();

    let mut fair = vec![Vec3::ZERO; seam.len()];
    for _ in 0..8 {
        for (v, &(a, i, b, turn)) in fair.iter_mut().zip(&seam) {
            let mid = (Vec3::from(cloth.positions[a]) + Vec3::from(cloth.positions[b])) * 0.5;
            *v = Vec3::from(cloth.positions[i]).lerp(mid, 0.55 * turn);
        }
        for (v, &(_, i, _, _)) in fair.iter().zip(&seam) {
            cloth.positions[i] = v.to_array();
        }
    }
}
