//! Body-bound dress blocks. Only the neutral cut and body mask are cached.
//! Shoulder clearance and sleeve shape follow each resident's body.
use super::*;

pub(super) struct Pattern {
    pub(super) cloth: Template,
    pub(super) hidden: Vec<u32>,
}

fn validate(cloth: &Template, vertices: usize) -> Result<(), String> {
    let len = cloth.positions.len();
    if cloth.indices.len() % 6 != 0
        || cloth.refs.len() != len
        || cloth.weights.len() != len
        || cloth.uvs.len() != len
        || cloth.refs.iter().any(|r| r[0] as usize >= vertices)
        || cloth
            .indices
            .chunks_exact(6)
            .any(|q| q[0] != q[3] || q[2] != q[4])
    {
        return Err(format!("Invalid body-bound dress block {}", cloth.name));
    }
    Ok(())
}

fn mask(faces: &[u32], covered: &BTreeSet<[u32; 4]>) -> Vec<u32> {
    faces
        .chunks_exact(4)
        .enumerate()
        .filter_map(|(i, q)| covered.contains(q).then_some(i as u32))
        .collect()
}

// The rolled shirt's mask leaves skin under the open placket. Cover
// only complete chest quads under the buttoned bodice.
pub(super) fn placket(
    cloth: &Template,
    neutral: &[[f32; 3]],
    faces: &[u32],
) -> Result<Vec<u32>, String> {
    validate(cloth, neutral.len())?;
    let chest = cloth
        .indices
        .chunks_exact(6)
        .map(|cell| [cell[0], cell[1], cell[2], cell[5]].map(|i| cloth.refs[i as usize][0]))
        .filter(|q| neutral[q[0] as usize][1] > 4.45)
        .collect();
    Ok(mask(faces, &chest))
}

// These cuts have the same topology as the body beneath them. The extra
// row around each opening reuses the outside row's refs for a turned edge.
// Re-form the edge on the morphed surface so both rows move with the skin
// instead of carrying a neutral shoulder's tangential offset into the pose.
pub(super) fn fit_openings(
    part: &mut NativePart,
    coords: &[[f32; 3]],
    normals: &[Vec3],
    neutral: &[[f32; 3]],
) {
    let Some(id) = part.name.strip_suffix("_0") else {
        return;
    };
    let mut first = std::collections::HashMap::new();
    let mut edge = vec![0.0_f32; part.positions.len()];
    let mut turned = vec![false; part.positions.len()];
    for (i, r) in part.refs.iter().enumerate() {
        let [x, y, _] = neutral[r[0] as usize];
        if y < 3.0 && x.abs() < 3.2 {
            continue;
        }
        if (3.25..4.35).contains(&y) && (1.14..1.8).contains(&x.abs()) {
            edge[i] = 1.;
        }
        if let Some(outer) = first.insert(r[0], i) {
            turned[i] = true;
            edge[i] = 1.;
            edge[outer] = 1.;
        }
    }
    for amount in [1., 0.78, 0.36] {
        let prev = edge.clone();
        for tri in part.indices.chunks_exact(3) {
            if tri.iter().any(|&i| prev[i as usize] > 0.) {
                for &i in tri {
                    edge[i as usize] = edge[i as usize].max(amount);
                }
            }
        }
    }
    let sleeveless = knits::block(id) == "tank_top";
    for (i, p) in part.positions.iter_mut().enumerate() {
        if edge[i] == 0. {
            continue;
        }
        let v = part.refs[i][0] as usize;
        let [x, y, _] = neutral[v];
        let underarm = (1. - ((y - 3.78) / 0.72).powi(2)).max(0.)
            * (1. - ((x.abs() - 1.44) / 0.39).powi(2)).max(0.);
        let gap = if turned[i] {
            0.022
        } else {
            0.062 - (if sleeveless { 0.028 } else { 0.043 }) * underarm
        };
        let fitted = Vec3::from(coords[v]) + normals[v] * gap;
        *p = Vec3::from(*p).lerp(fitted, edge[i]).to_array();
    }
    let wide_strap = matches!(id, "lilac_blouse" | "mod_blouse");
    let mod_shell = id == "mod_blouse";
    // Finish the visible neck and wrist returns of the quilted shirt.
    if id.ends_with("_puffer_vest") || matches!(id, "promenade_blouse" | "gallery_blouse") {
        round_openings(part, &turned, neutral, normals);
    }
    if part.name == "gallery_blouse_0" {
        // Set the yoke against the shoulder. A loose ridge here folds
        // back into the neck when the throwing arm comes overhead.
        for (p, r) in part.positions.iter_mut().zip(&part.refs) {
            let [x, y, z] = neutral[r[0] as usize];
            let falloff = ((x.abs() - 0.98) / 0.29).powi(2)
                + ((z + 0.06) / 0.25).powi(2);
            p[1] -= 0.027 * ((y - 5.25) / 0.40).clamp(0., 1.) * (1. - falloff).max(0.);
        }
    }
    if sleeveless {
        round_openings(part, &turned, neutral, normals);
        // Avoid bunching the strap against the neck when waving.
        for (p, r) in part.positions.iter_mut().zip(&part.refs) {
            let y = neutral[r[0] as usize][1];
            let shoulder = ((y - 5.27) / 0.39).clamp(0., 1.);
            if wide_strap {
                p[1] -= 0.052 * shoulder;
                // Keep the return clear of the shoulder blade as it rotates.
                if mod_shell {
                    let back = ((0.12 - neutral[r[0] as usize][2]) / 0.42).clamp(0., 1.);
                    let ease = back * ((y - 4.1) / 0.7).clamp(0., 1.);
                    p[0] += 0.12 * ease * (p[0] / 0.75).clamp(-1., 1.);
                    p[2] -= 0.05 * ease;
                }
                let outward = normals[r[0] as usize];
                *p = (Vec3::from(*p) + outward * 0.023 * ((y - 3.12) / 0.58).clamp(0., 1.))
                    .to_array();
            } else {
                p[1] -= 0.022 * shoulder;
            }
        }
    }
}

pub(super) enum Opening {
    Scoop,
    High,
    Revere,
    Gallery,
}

// Keep the source quad winding and its body references together when
// lowering the armhole. The skin mask is derived from the retained faces.
pub(super) fn cut_opening(
    mut cloth: Template,
    neutral: &[[f32; 3]],
    faces: &[u32],
    opening: Opening,
) -> Result<Pattern, String> {
    validate(&cloth, neutral.len())?;
    let mut covered = BTreeSet::new();
    let mut boundary = BTreeSet::new();
    let mut write = 0;
    for i in (0..cloth.indices.len()).step_by(6) {
        let cell = &cloth.indices[i..i + 6];
        let refs = [cell[0], cell[1], cell[2], cell[5]].map(|k| cloth.refs[k as usize][0]);
        // Original facings repeat their anchor across the narrow strip.
        if refs[0] == refs[1] || refs[0] == refs[3] {
            continue;
        }
        let centre = refs
            .iter()
            .map(|&v| Vec3::from(neutral[v as usize]))
            .sum::<Vec3>()
            * 0.25;
        if matches!(opening, Opening::Revere | Opening::Gallery) {
            // Cut the V and leave the original rolled sleeves intact.
            let point = if matches!(opening, Opening::Gallery) { 4.63 } else { 4.71 };
            if centre.z > 0.48 && centre.x.abs() < (centre.y - point) * 0.52 {
                continue;
            }
        } else {
            // Lower the side seam in a U, tapering to the strap at the shoulder.
            let depth = if centre.z < 0.23 { 0.64 } else { 1.0 };
            let side = (centre.z - 0.23) / depth;
            // The closed shirt also contains sleeves beyond the armhole.
            if matches!(opening, Opening::High) && centre.x.abs() > 1.77 {
                continue;
            }
            let strap = if centre.y > 5.25 { 1.22 } else { 1.07 };
            if centre.x.abs() > strap && centre.y > 3.29 + 1.08 * side * side {
                continue;
            }
        }
        for (a, b) in [
            (cell[0], cell[1]),
            (cell[1], cell[2]),
            (cell[2], cell[5]),
            (cell[5], cell[0]),
        ] {
            if !boundary.remove(&(b, a)) {
                boundary.insert((a, b));
            }
        }
        covered.insert(refs);
        cloth.indices.copy_within(i..i + 6, write);
        write += 6;
    }
    cloth.indices.truncate(write);
    let count = cloth
        .indices
        .iter()
        .copied()
        .max()
        .ok_or("Empty bodice block")? as usize
        + 1;
    cloth.positions.truncate(count);
    cloth.refs.truncate(count);
    cloth.weights.truncate(count);
    cloth.uvs.truncate(count);
    let mut inside = BTreeMap::new();
    for &(a, _) in &boundary {
        let i = a as usize;
        let v = cloth.refs[i][0] as usize;
        if inside.insert(a, cloth.positions.len() as u32).is_some() {
            return Err("Pinched bodice boundary".into());
        }
        cloth.positions.push(
            Vec3::from(cloth.positions[i])
                .lerp(neutral[v].into(), 0.8)
                .to_array(),
        );
        cloth.refs.push(cloth.refs[i]);
        cloth.weights.push(cloth.weights[i]);
        cloth.uvs.push(cloth.uvs[i]);
    }
    for (a, b) in boundary {
        let inner_b = *inside.get(&b).ok_or("Unclosed bodice boundary")?;
        cloth
            .indices
            .extend_from_slice(&[b, a, inside[&a], b, inside[&a], inner_b]);
    }
    Ok(Pattern {
        cloth,
        hidden: mask(faces, &covered),
    })
}

// Relax the staircase at the edge of the quad grid. Move the folded row
// and the outer row together and blend their joint anchors along the seam.
fn round_openings(part: &mut NativePart, turned: &[bool], neutral: &[[f32; 3]], normals: &[Vec3]) {
    let mut ring = vec![[usize::MAX; 2]; turned.len()];
    let mut pairs = Vec::new();
    for cell in part.indices.chunks_exact(6) {
        let [b, a, inner_a, inner_b] = [cell[0], cell[1], cell[2], cell[5]].map(|i| i as usize);
        if !turned[inner_a] || !turned[inner_b] || turned[a] || turned[b] {
            continue;
        }
        ring[a][1] = b;
        ring[b][0] = a;
        ring[inner_a][1] = inner_b;
        ring[inner_b][0] = inner_a;
        pairs.extend([a, inner_a]);
    }
    let refs = part.refs.clone();
    let fitted = part.positions.clone();
    let mut points = fitted.clone();
    // The exposed neckline and armholes follow the stepped body grid.
    // Relax its exposed upper rim more than the folded underarm seam.
    let open_front = matches!(
        part.name.as_str(),
        "deco_blouse_0" | "mod_blouse_0" | "promenade_blouse_0" | "gallery_blouse_0"
    );
    for step in 0..if open_front { 6 } else { 2 } {
        points.copy_from_slice(&part.positions);
        for &i in &pairs {
            let [a, b] = ring[i];
            if a == usize::MAX || b == usize::MAX {
                continue;
            }
            let [_, y, z] = neutral[refs[i][0] as usize];
            // The back of the strap is close to the scapula on a wave.
            // Keep the original fitted seam there and at the nape.
            let upper = open_front && y > 4.22 && z > 0.42;
            if step >= 2 && !upper {
                continue;
            }
            let centre = Vec3::from(points[i]);
            let mean = (Vec3::from(points[a]) + Vec3::from(points[b])) * 0.5;
            let n = normals[refs[i][0] as usize];
            let move_by = (mean - centre) * 0.51;
            let mut target = centre + move_by - n * move_by.dot(n);
            if step == 0 {
                part.refs[i] = [refs[i][0], refs[a][0], refs[b][0]];
                part.ref_weights[i] = if upper {
                    [0.44, 0.28, 0.28]
                } else {
                    [0.64, 0.18, 0.18]
                };
                let y = neutral[refs[i][0] as usize][1];
                target += n * if upper { 0.065 } else { 0.057 };
                target.y += 0.066 * ((y - 5.25) / 0.4).clamp(0., 1.);
            }
            // Keep part of the original fit at the rim. Smoothing the
            // entire distance can pull the inside fold through the chest.
            if step == 1 && !upper {
                target = Vec3::from(fitted[i]).lerp(target, 0.65);
            }
            part.positions[i] = target.to_array();
        }
    }
}

// Fit the yoke over a tucked shirt. Its baked front follows the low rise of
// a pencil skirt, which cuts diagonally through the higher blouse hem.
pub(super) fn tuck(parts: &mut [NativePart], neutral: &[[f32; 3]]) {
    const N: usize = crate::native_tailoring::SKIRT_RING;
    let Some(top) = parts.iter().find(|p| p.name.ends_with("_blouse_0")) else {
        return;
    };
    let Some(skirt) = parts.iter().find(|p| p.name.ends_with("_skirt_0")) else {
        return;
    };
    if skirt.positions.len() < 7 * N {
        return;
    }
    let waist = skirt.positions[..N].iter().map(|p| p[1]).sum::<f32>() / N as f32;
    let hip = skirt.positions[6 * N..7 * N]
        .iter()
        .map(|p| p[1])
        .sum::<f32>()
        / N as f32;
    // A long cuff can sit at the same height as the skirt waist.
    // Exclude sleeves by their original body anchor, before posing.
    let shirt: Vec<_> = top
        .positions
        .iter()
        .zip(&top.refs)
        .filter(|(_, r)| neutral[r[0] as usize][0].abs() < 2.28)
        .map(|(&p, _)| p)
        .filter(|p| p[1] < waist + 0.55 && p[1] > hip - 0.6)
        .collect();
    if shirt.is_empty() || hip >= waist {
        return;
    }
    let skirt = parts
        .iter_mut()
        .find(|p| p.name.ends_with("_skirt_0"))
        .unwrap();
    for (row, ring) in skirt.positions.chunks_exact_mut(N).take(6).enumerate() {
        let t = row as f32;
        let y = waist + 0.14 + (hip - waist - 0.14) * t / 6.;
        for p in ring {
            let radius = p[0].hypot(p[2] - 0.27).max(0.01);
            let (sin, cos) = (-p[0] / radius, (0.27 - p[2]) / radius);
            // Support in the radial direction includes nearby folds
            // even where the blouse and skirt have different tessellation.
            let proj = |q: &[f32; 3]| -sin * q[0] - cos * (q[2] - 0.27);
            let reach = shirt
                .iter()
                .map(|q| proj(q) - 0.64 * ((q[1] - y).abs() - 0.14).max(0.))
                .fold(0_f32, f32::max);
            let r = (radius + 0.78 * (p[1] - y).max(0.)).max(reach + 0.125);
            *p = [-sin * r, y, 0.27 - cos * r];
        }
    }
    // The long tips of the rolled shirt reach below the yoke. Give the
    // front folds space as each knee drives forward on a run.
    if matches!(skirt.name.as_str(), "sundial_skirt_0" | "promenade_skirt_0" | "jive_skirt_0") {
        for (row, ring) in skirt
            .positions
            .chunks_exact_mut(N)
            .enumerate()
            .take(10)
            .skip(4)
        {
            let rise = (1. - ((row as f32 - 6.5) / 3.5).abs()).max(0.);
            for p in ring {
                p[2] += 0.19 * rise * ((p[2] - 0.27) / 0.8).clamp(0., 1.);
            }
        }
    }
}

/// Drape a pair of notched revers over the fitted shirt. Keep the original
/// cloth anchors even where the V has cut away the centre of the pattern.
pub(super) fn lapels(
    parts: &mut [NativePart],
    pattern: &[[f32; 3]],
    source: &Template,
    params: &Value,
    id: &str,
) {
    use bevy::prelude::Vec2;
    let camp = !matches!(id, "promenade_blouse" | "gallery_blouse");
    let suffix = if camp { "_1" } else { "_2" };
    let Some(collar) = parts.iter().position(|p| p.name.strip_suffix(suffix) == Some(id)) else {
        return;
    };
    let Some(top) = parts.iter().find(|p| p.name.strip_suffix("_0") == Some(id)) else {
        return;
    };
    let mut leaves = Vec::new();
    let triangles: Vec<_> = source
        .indices
        .chunks_exact(6)
        .filter(|cell| {
            let [a, b, d] = [cell[0], cell[1], cell[5]].map(|i| source.refs[i as usize][0]);
            a != b && a != d
        })
        .flat_map(|cell| cell.chunks_exact(3))
        .filter_map(|tri| {
            let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            if ids.iter().any(|&i| i >= pattern.len()) {
                return None;
            }
            let [a, b, c] = ids.map(|i| Vec3::from(pattern[i]));
            if a.z < 0.45 || a.y < 4.12 || a.x.abs() > 1.6 {
                return None;
            }
            let u = (b - a).truncate();
            let v = (c - a).truncate();
            let det = u.perp_dot(v);
            (det.abs() > 1.0e-6).then_some((ids, a.truncate(), u, v, det))
        })
        .collect();
    if triangles.is_empty() {
        return;
    }
    let low = params["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios"));
    let steps = if low { 2 } else { 4 };
    let columns = if low { 4 } else { 8 };
    // Height, fold line, outer cut. Two short returns form the notch.
    // Cut the two leaves on the bias, keeping the shirt print and dye.
    let tile = top.material["pattern"].as_str()
        .and_then(crate::native_texture::print_pitch).unwrap_or(3.);
    let stations = if camp {
        // A broad, tapered leaf with a free point below the neck band.
        [
            (4.98, 0.65, 0.69),
            (5.10, 0.44, 0.73),
            (5.32, 0.12, 0.79),
            (5.40, 0.065, 0.81),
            (5.51, 0.17, 0.83),
            (5.66, 0.305, 0.77),
            (5.81, 0.405, 0.56),
        ]
    } else if id == "gallery_blouse" {
        // The pendant sits between the revers. Leave a V down to the
        // first fastened button and flare the free points outwards.
        [
            (4.57, 0.015, 0.065),
            (4.68, 0.21, 0.45),
            (4.98, 0.37, 1.14),
            (5.12, 0.45, 0.90),
            (5.29, 0.53, 1.16),
            (5.54, 0.57, 0.95),
            (5.70, 0.62, 0.76),
        ]
    } else {
        [
            (4.55, 0.002, 0.055),
            (4.83, 0.055, 0.51),
            (5.08, 0.14, 1.04),
            (5.17, 0.18, 0.73),
            (5.32, 0.235, 1.02),
            (5.57, 0.31, 0.84),
            (5.65, 0.38, 0.68),
        ]
    };
    for side in [-1., 1.] {
        for row in 0..=(stations.len() - 1) * steps {
            let index = (row / steps).min(stations.len() - 2);
            let f = (row - index * steps) as f32 / steps as f32;
            let (y0, a0, b0) = stations[index];
            let (y1, a1, b1) = stations[index + 1];
            let y = y0 + (y1 - y0) * f;
            let inner = a0 + (a1 - a0) * f;
            let outer = b0 + (b1 - b0) * f;
            for j in 0..=columns {
                let w = j as f32 / columns as f32;
                let xy = Vec2::new(side * (inner + (outer - inner) * w), y);
                let mut best = f32::INFINITY;
                let mut anchor = ([0usize; 3], [0f32; 3]);
                for &(ids, a, u, v, det) in &triangles {
                    let q = xy - a;
                    let b = q.perp_dot(v) / det;
                    let c = u.perp_dot(q) / det;
                    let bary = Vec3::new(1. - b - c, b, c).max(Vec3::ZERO);
                    let bary = bary / bary.element_sum();
                    let distance = (a + u * bary.y + v * bary.z).distance_squared(xy);
                    if distance < best {
                        best = distance;
                        anchor = (ids, bary.to_array());
                        if distance < 1.0e-10 {
                            break;
                        }
                    }
                }
                let (ids, weights) = anchor;
                let mut point = Vec3::ZERO;
                for k in 0..3 {
                    point += Vec3::from(top.positions[ids[k]]) * weights[k];
                }
                let fullness = (outer - inner).min(0.55) / 0.55;
                let roll = 0.12 * (1. - w).powi(2) + 0.05 * (w * std::f32::consts::PI).sin();
                // Turn up the upper edge to meet the standing collar.
                let rise = ((y - 5.10) / 0.55).clamp(0., 1.).powi(2);
                if camp {
                    // Fold over the padded yoke and return to the shirt at the neck.
                    // Raise the fold across the sloped shoulder. A depth
                    // offset alone pushes the upper edge back into the yoke.
                    let pad = if id.ends_with("_puffer_vest") { 0.345 } else { 0.215 };
                    // Ease the inner seam down to the neck band. Leave
                    // the free tip and the outer edge above the vest.
                    let station = row as f32 / steps as f32;
                    let seam = ((station - 1.35) / 1.5).clamp(0., 1.) * (1. - w).powi(2);
                    let depth = pad + fullness * roll + 0.025 * rise;
                    point.y += (0.31 - 0.275 * seam) * (station / 2.25).min(1.);
                    point.z += depth + (0.04 - depth) * seam;
                } else if id == "gallery_blouse" {
                    // Fold a pointed two-piece collar over the open placket.
                    point.y += 0.15 * rise;
                    point.z += 0.095 + 0.10 * w + fullness * roll + 0.205 * rise;
                } else {
                    point.y += 0.12 * rise;
                    point.z += 0.055 + fullness * roll + 0.105 * rise;
                }
                leaves.push((
                    point.to_array(),
                    ids.map(|i| top.refs[i][0]),
                    weights,
                    if camp {
                        let scale = std::f32::consts::FRAC_1_SQRT_2 / tile;
                        [(xy.x.abs() + y) * scale, (xy.x.abs() - y) * scale]
                    } else {
                        [xy.x, y]
                    },
                ));
            }
        }
    }
    let part = &mut parts[collar];
    if id == "gallery_blouse" {
        // Match the chain’s chest anchor so the outer shoulder cannot
        // pull a pointed lapel through the pendant during a head turn.
        part.rigid_joint = Some("Spine2".into());
        if let Some(color) = part.material["color"].as_str() {
            part.material["color"] = json!(crate::ara::multiply_colors(color, "#d3c1cc"));
        }
    }
    if camp || id == "gallery_blouse" {
        // Replace the imported open-neck collar on an exposed fitted shirt.
        // The work coat keeps its own narrower insert inside the lapels.
        part.indices.clear();
        part.positions.clear();
        part.refs.clear();
        part.ref_weights.clear();
        part.uvs.clear();
    } else {
        // Tuck the two pointed front ends of the band into the fold.
        for [x, _, z] in &mut part.positions {
            if *z > 0. {
                *x += x.signum() * (0.48 - x.abs()).max(0.) * 0.76;
            }
        }
    }
    part.material["doubleSided"] = json!(true);
    let start = part.positions.len();
    let width = columns + 1;
    let half = leaves.len() / 2;
    for (i, (p, refs, weights, uv)) in leaves.into_iter().enumerate() {
        part.positions.push(p);
        part.refs.push(refs);
        part.ref_weights.push(weights);
        part.uvs.push(uv);
        if i % half >= width && i % width != 0 {
            let [a, b, c, d] = [i - width - 1, i - width, i, i - 1].map(|j| (start + j) as u32);
            if i < half {
                part.indices.extend([a, d, c, a, c, b]);
            } else {
                part.indices.extend([a, b, c, a, c, d]);
            }
        }
    }
}
