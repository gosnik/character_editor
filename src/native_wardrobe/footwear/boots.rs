//! Calf-height leather shafts on the rounded period last.
use super::*;
use std::f32::consts::TAU;

fn shell(upper: &NativePart, index: u8) -> NativePart {
    NativePart {
        name: format!("go_go_boots_{index}"),
        positions: vec![],
        uvs: vec![],
        indices: vec![],
        refs: vec![],
        ref_weights: vec![],
        material: upper.material.clone(),
        rigid_joint: None,
        skin_weight_source_topology: None,
    }
}

pub(in crate::native_wardrobe) fn fit(
    upper: &NativePart,
    meta: &Value,
    coords: &[[f32; 3]],
    regions: &[u8],
    faces: &[u32],
    hidden: &mut BTreeSet<u32>,
    params: &Value,
    hem: Option<f32>,
) -> Result<[NativePart; 2], String> {
    let mut leather = shell(upper, 2);
    let mut piping = shell(upper, 3);
    let trim = params["garmentStyles"]["go_go_boots"]["trimColor"]
        .as_str()
        .unwrap_or("#dbc5a9");
    piping.material = json!({"name":"Cuff piping","studioAccent":true,"color":trim,"roughness":0.39,"doubleSided":true});
    let low = params["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios"));
    let sides = if low { 16 } else { 28 };
    for side in ["L", "R"] {
        let locate = |name: &str| {
            let key = format!("{name}.{side}____head");
            joint(meta, coords, &key).ok_or_else(|| format!("Missing boot landmark {key}"))
        };
        let ankle = locate("foot")?;
        let knee = locate("lowerleg01")?;
        let height = knee.y - ankle.y;
        let sign = ankle.x.signum();
        let shin: Vec<_> = coords
            .iter()
            .zip(regions)
            .enumerate()
            .filter(|(_, (p, region))| **region == 8 && p[0] * sign > 0.)
            .map(|(i, (p, _))| (i as u32, Vec3::from(*p)))
            .collect();
        if height <= 0. || shin.is_empty() {
            return Err(format!("Missing lower leg for boot {side}"));
        }
        let foot: Vec<_> = upper
            .positions
            .iter()
            .enumerate()
            .filter(|(_, p)| p[0] * sign > 0.)
            .map(|(i, p)| (i, Vec3::from(*p)))
            .collect();
        let floor = foot.iter().map(|(_, p)| p.y).fold(f32::INFINITY, f32::min);
        let throat = foot
            .iter()
            .map(|(_, p)| p.y)
            .fold(f32::NEG_INFINITY, f32::max);
        let start = floor + 0.32 * (throat - floor);
        let full_height = ankle.y + 0.78 * height;
        let end = hem.map_or(full_height, |y| {
            (y - 0.15).max(throat + 0.55).min(full_height)
        });
        let covered = end < full_height;
        // Hide complete skin quads inside the closed foot and shaft.
        // Keep skin behind the folded rim even on the short trouser cut.
        let hide_to = if covered {
            end - 0.08
        } else {
            ankle.y + 0.36 * height
        };
        for (i, face) in faces.chunks_exact(4).enumerate() {
            if face.iter().all(|&v| {
                let j = v as usize;
                matches!(regions[j], 8 | 9) && coords[j][0] * sign > 0. && coords[j][1] < hide_to
            }) {
                hidden.insert(i as u32);
            }
        }
        // Sample the calf in overlapping slices. The same shaft follows the
        // player's calf and ankle sliders, including asymmetrical sculpts.
        let sample = |y: f32| {
            let h = y.clamp(ankle.y + 0.09 * height, ankle.y + 0.84 * height);
            let nearest = shin
                .iter()
                .map(|(_, p)| (p.y - h).abs())
                .fold(f32::INFINITY, f32::min);
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = Vec3::splat(f32::NEG_INFINITY);
            for &(_, p) in &shin {
                if (p.y - h).abs() < nearest + 0.073 * height {
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
            }
            let center = (lo + hi) * 0.5;
            let radii =
                (hi - lo) * 0.5 + Vec3::splat(0.095 + 0.063 * ((h - ankle.y) / height).min(0.7));
            (center, radii)
        };
        // Blend adjacent stations so individual rows of the body mesh
        // cannot leave horizontal ridges on the leather.
        let stations: [_; 9] = std::array::from_fn(|i| sample(ankle.y + height * i as f32 * 0.11));
        let section = |y: f32| {
            let h = ((y - ankle.y) / (0.11 * height)).clamp(0., 7.99);
            let i = h as usize;
            let (a, ra) = stations[i];
            let (b, rb) = stations[i + 1];
            (a.lerp(b, h.fract()), ra.lerp(rb, h.fract()))
        };
        let ring = |part: &mut NativePart, t: f32, offset: f32, first: bool| {
            let front = start + (end - start) * t;
            // Lower the back of the cuff so the thigh can fold over it.
            let slope = if covered {
                0.
            } else {
                0.24 * height * t.powi(3)
            };
            let (front_center, front_radius) = section(front);
            let (back_center, back_radius) = section(front - slope);
            let base = part.positions.len() as u32;
            for i in 0..sides {
                let u = i as f32 / sides as f32;
                let (sn, cs) = (TAU * u).sin_cos();
                let rear = ((0.65 - cs) / 1.24).clamp(0., 1.);
                let y = front - slope * rear;
                let center = front_center.lerp(back_center, rear);
                let radii = front_radius.lerp(back_radius, rear);
                let vamp = ((throat + 0.62 - y) / (throat + 0.62 - start)).clamp(0., 1.);
                let v = Vec3::new(
                    center.x + sn * (radii.x + offset + 0.027 * vamp),
                    y,
                    center.z + cs * (radii.z + offset) + 0.92 * vamp.powf(1.4) * cs.max(0.).powi(2)
                        - 0.24 * vamp * (-cs).max(0.),
                );
                let &(id, _) = shin
                    .iter()
                    .min_by(|a, b| a.1.distance_squared(v).total_cmp(&b.1.distance_squared(v)))
                    .unwrap();
                let blend = ((throat + 0.36 - y) / 0.58).clamp(0., 1.);
                let foot_ref = if blend > 0. {
                    let &(j, _) = foot
                        .iter()
                        .min_by(|a, b| a.1.distance_squared(v).total_cmp(&b.1.distance_squared(v)))
                        .unwrap();
                    upper.refs[j][0]
                } else {
                    id
                };
                part.positions.push(v.to_array());
                part.refs.push([id, foot_ref, id]);
                part.ref_weights.push([1. - blend, blend, 0.]);
                part.uvs.push([(2. * u - 1.).abs(), t]);
                if !first {
                    let a = base + i - sides;
                    let b = base + (i + 1) % sides - sides;
                    part.indices
                        .extend([a, b, b + sides, a, b + sides, a + sides]);
                }
            }
        };
        let rows = if covered {
            5
        } else if low {
            10
        } else {
            16
        };
        let base = leather.positions.len();
        for i in 0..=rows {
            let t = 0.96 * i as f32 / rows as f32;
            ring(&mut leather, t, 0., i == 0);
        }
        // Turn the cuff back inside the shaft and seat a contrast welt.
        for (t, dr) in [(0.985, 0.023), (1., 0.018), (1., -0.018), (0.968, -0.026)] {
            ring(&mut leather, t, dr, false);
        }
        ring(&mut piping, 0.945, 0.012, true);
        ring(&mut piping, 0.958, 0.022, false);
        ring(&mut piping, 0.974, 0.025, false);
        // Sew a raised welt down the outside seam. Share the shaft's
        // anchors so it flexes with the ankle and stays on the surface.
        let col = if sign > 0. { sides / 4 } else { 3 * sides / 4 };
        for row in 1..=rows {
            let k = base + (row * sides + col) as usize;
            let i = piping.positions.len() as u32;
            for dz in [-0.026, 0.026] {
                let [x, y, z] = leather.positions[k];
                piping.positions.push([x + sign * 0.012, y, z + dz]);
                piping.uvs.push(leather.uvs[k]);
                piping.refs.push(leather.refs[k]);
                piping.ref_weights.push(leather.ref_weights[k]);
            }
            if row > 1 {
                piping
                    .indices
                    .extend([i - 2, i - 1, i + 1, i - 2, i + 1, i]);
            }
        }
    }
    Ok([leather, piping])
}

// A narrow trouser opening needs room for the rolled boot cuff. Move the
// shell and its raised tailoring together, fading back to the calf.
pub(in crate::native_wardrobe) fn ease_hem(part: &mut NativePart, shaft: &NativePart) {
    for sign in [-1., 1.] {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        let top = shaft
            .positions
            .iter()
            .filter(|p| p[0] * sign > 0.)
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        for &p in &shaft.positions {
            if p[0] * sign > 0. && p[1] > top - 0.29 {
                lo = lo.min(Vec3::from(p));
                hi = hi.max(Vec3::from(p));
            }
        }
        let center = (hi + lo) * 0.5;
        let radius = (hi - lo) * 0.5 + Vec3::splat(0.15);
        for p in &mut part.positions {
            if p[0] * sign <= 0. || p[1] >= top + 0.64 {
                continue;
            }
            let u = (p[0] - center.x) / radius.x;
            let v = (p[2] - center.z) / radius.z;
            let r = u.hypot(v);
            if r > 0.001 && r < 1.1 {
                let fade = ((top + 0.64 - p[1]) / 0.54).clamp(0., 1.);
                let delta = (1.1 - r) * 0.87 * fade;
                p[0] += u / r * radius.x * delta;
                p[2] += v / r * radius.z * delta;
            }
        }
    }
}
