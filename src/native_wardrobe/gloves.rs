//! Keep the baked finger topology and replace its wrist return with a
//! shaped, two-dye cuff. The last ring shares the uncovered skin's anchors.
use super::*;

const STYLES: &[(&str, &str, &str, &str, &str)] = &[
    (
        "glove_patrol",
        "Patrol gloves",
        "#272530",
        "#ad905c",
        "nappa",
    ),
    (
        "glove_farm",
        "Harvest gauntlets",
        "#ba7437",
        "#ffe0a0",
        "leather",
    ),
    ("glove_gala", "Gala gloves", "#fff0d9", "#a74a62", "satin"),
];

pub fn supported(id: &str) -> bool {
    id == "gloves" || STYLES.iter().any(|s| s.0 == id)
}

pub fn selected(params: &Value) -> Option<&str> {
    strings(params, "accessories")
        .filter(|id| supported(id))
        .last()
}

pub(super) fn register(schema: &mut Value) {
    for &(id, name, color, accent, fabric) in STYLES {
        let field = schema["fields"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|f| f["id"] == "accessories")
            .unwrap();
        field["choices"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":id,"name":name}));
        schema["garments"].as_array_mut().unwrap().push(json!({
            "id":id,"label":name,"slot":"acc","patterns":[fabric],"color":color,"color2":accent
        }));
    }
}

// Distance along the forearm, relief above skin (dm), trim on the
// incoming strip. Ring zero is the edge of the original hand surface.
fn profile(id: &str) -> &'static [(f32, f32, bool)] {
    match id {
        "glove_patrol" => &[
            (-0.07, 0.042, false),
            (-0.055, 0.069, false),
            (-0.027, 0.069, true),
            (-0.014, 0.052, false),
            (0.078, 0.052, false),
            (0.096, 0.066, false),
            (0.124, 0.066, true),
            (0.143, 0.044, false),
        ],
        "glove_farm" => &[
            (-0.09, 0.052, false),
            (-0.042, 0.067, true),
            (0.015, 0.062, false),
            (0.21, 0.124, false),
            (0.238, 0.145, false),
            (0.296, 0.145, true),
            (0.304, 0.115, true),
        ],
        "glove_gala" => &[
            (-0.062, 0.031, false),
            (-0.044, 0.044, false),
            (0.006, 0.044, true),
            (0.033, 0.036, false),
            (0.131, 0.081, false),
            (0.152, 0.073, true),
        ],
        _ => &[
            (-0.05, 0.036, false),
            (-0.025, 0.05, true),
            (0.048, 0.05, true),
            (0.065, 0.036, true),
        ],
    }
}

fn vertex(m: &mut NativePart, p: Vec3, r: u32, uv: [f32; 2]) -> u32 {
    let index = m.positions.len() as u32;
    m.positions.push(p.to_array());
    m.refs.push([r; 3]);
    m.ref_weights.push([1., 0., 0.]);
    m.uvs.push(uv);
    index
}

pub(super) fn build(
    bake: &Bake,
    meta: &Value,
    coords: &[[f32; 3]],
    normals: &[Vec3],
    params: &Value,
    id: &str,
) -> Result<[NativePart; 2], String> {
    let src = bake
        .parts
        .get("gloves")
        .and_then(|p| p.first())
        .ok_or("missing glove block")?;
    let mut leather = NativePart {
        name: format!("{id}_0"),
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: None,
        skin_weight_source_topology: None,
        material: style(params, id, src.material.clone()),
    };
    let mut trim = leather.clone();
    trim.name = format!("{id}_1");
    let accent = leather.material["color2"].as_str().unwrap_or("#503626");
    trim.material = json!({"color":accent,"roughness":0.48,"alpha":"opaque","doubleSided":true});
    leather.material["roughness"] = json!(match id {
        "glove_farm" => 0.78,
        "glove_gala" => 0.46,
        _ => 0.56,
    });
    // The baked surface has one vertex per hand vertex, followed by a
    // duplicate of each wrist boundary vertex for the folded-in edge.
    let mut outer = BTreeMap::new();
    let mut rim = Vec::new();
    let thickness = match id {
        "glove_farm" => 0.022,
        "glove_gala" => 0.009,
        _ => 0.014,
    };
    for (i, &[r, b, c]) in src.refs.iter().enumerate() {
        if r != b || b != c || r as usize >= coords.len() || i >= src.uvs.len() {
            return Err("invalid hand surface binding".into());
        }
        if let Some(&index) = outer.get(&r) {
            rim.push(index);
        } else {
            if !rim.is_empty() {
                return Err("non-contiguous glove return".into());
            }
            let pos = Vec3::from(coords[r as usize]) + normals[r as usize] * thickness;
            outer.insert(r, vertex(&mut leather, pos, r, src.uvs[i]));
        }
    }
    let split = leather.positions.len() as u32;
    let mut edges = Vec::new();
    for t in src.indices.chunks_exact(3) {
        match t.iter().filter(|&&i| i >= split).count() {
            0 => leather.indices.extend_from_slice(t),
            1 => {
                let j = t.iter().position(|&i| i >= split).unwrap();
                edges.push((t[(j + 1) % 3], t[(j + 2) % 3]));
            }
            _ => {}
        }
    }
    if edges.len() != rim.len() || edges.len() < 12 {
        return Err("invalid glove rim".into());
    }
    // The long vest already has a bound shirt cuff. Tuck the flared
    // gauntlet underneath, preserving the wrist seam and finger anchors.
    let tucked = id == "glove_farm" && params["jacket"] == "guild_coat"
        && matches!(params["garmentStyles"]["guild_coat"]["coatCut"].as_str(), Some("vest" | "strap"));
    let rows = profile(id);
    let compact = params["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios"));
    let watch = strings(params, "accessories").any(wristwatch);
    for (side, sign) in [("L", 1.), ("R", -1.)] {
        let ring: Vec<_> = rim
            .iter()
            .copied()
            .filter(|&i| leather.positions[i as usize][0] * sign > 0.)
            .collect();
        if ring.len() < 6 {
            return Err("missing wrist loop".into());
        }
        let center = ring
            .iter()
            .map(|&i| Vec3::from(coords[leather.refs[i as usize][0] as usize]))
            .sum::<Vec3>()
            / ring.len() as f32;
        let wrist = joint(meta, coords, &format!("wrist.{side}____head")).ok_or("missing wrist")?;
        let axis = (center - wrist).normalize_or_zero();
        let tangent = axis.any_orthonormal_vector();
        let binormal = axis.cross(tangent);
        // The source wrist opening has a step in the forearm direction.
        // Smooth the projected loop only, preserving the last row against
        // the real wrist and its original weights.
        let mut circle = BTreeMap::new();
        for &i in &ring {
            let pos = Vec3::from(coords[leather.refs[i as usize][0] as usize]);
            circle.insert(i, (pos - center).reject_from_normalized(axis));
        }
        for _ in 0..3 {
            let old = circle.clone();
            for &(a, b) in &edges {
                if let Some(&v) = old.get(&a) {
                    let u = *old.get(&b).ok_or("crossed wrist edge")?;
                    *circle.get_mut(&a).unwrap() += (u - v) * 0.24;
                    *circle.get_mut(&b).unwrap() += (v - u) * 0.24;
                }
            }
        }
        let mut prev = BTreeMap::new();
        for &i in &ring {
            let r = leather.refs[i as usize][0];
            let p = Vec3::from(coords[r as usize]);
            let radial = circle[&i] * 1.08;
            let angle = binormal.dot(radial).atan2(tangent.dot(radial));
            let wave = if id == "glove_gala" {
                (angle * 6.).cos() * 0.045
            } else {
                0.
            };
            let dir = radial.normalize_or_zero();
            let mut samples = vec![(Vec3::from(leather.positions[i as usize]), false)];
            for (j, &(along, relief, accent)) in rows.iter().enumerate() {
                if compact && j > 0 && j + 1 < rows.len() && rows[j - 1].2 == accent && !accent {
                    continue;
                }
                let reach = if tucked {
                    along.min(0.) + along.max(0.) * 0.26
                } else if watch && sign > 0. {
                    along.min(0.) + along.max(0.) * 0.32
                } else {
                    along
                };
                let relief = if tucked { relief * 0.45 } else { relief };
                let scallop = wave * (along * 8.).clamp(0., 1.);
                samples.push((
                    center + radial + axis * (reach + scallop) + dir * relief,
                    accent,
                ));
            }
            samples.push((p, false));
            let mut strips = Vec::new();
            let mut last = (i, false);
            for (k, segment) in samples.windows(2).enumerate() {
                let accent = segment[1].1;
                let m = if accent { &mut trim } else { &mut leather };
                let uv = |n: usize| [angle / std::f32::consts::TAU, n as f32 * 0.06];
                let a = if last.1 == accent {
                    last.0
                } else {
                    vertex(m, segment[0].0, r, uv(k))
                };
                let b = vertex(m, segment[1].0, r, uv(k + 1));
                strips.push((a, b, accent));
                last = (b, accent);
            }
            prev.insert(i, strips);
        }
        for &(a, b) in &edges {
            let Some(left) = prev.get(&a) else { continue };
            let right = prev.get(&b).ok_or("crossed glove rim")?;
            for (&(u, v, accent), &(x, y, _)) in left.iter().zip(right) {
                let m = if accent { &mut trim } else { &mut leather };
                m.indices.extend([u, x, y, u, y, v]);
            }
        }
    }
    Ok([leather, trim])
}

fn wristwatch(id: &str) -> bool {
    matches!(id, "watch" | "watch_gold" | "watch_silver")
}

/// Move the complete band and face as one assembly. The stock wrist anchors
/// would otherwise bend the case through the new cuff during a wave.
pub(super) fn seat_watches(
    parts: &mut [NativePart],
    bake: &Bake,
    meta: &Value,
    neutral: &[[f32; 3]],
    faces: &[u32],
    coords: &[[f32; 3]],
    params: &Value,
) -> Result<(), String> {
    if !strings(params, "accessories").any(wristwatch) {
        return Ok(());
    }
    let arm = |points: &[[f32; 3]]| -> Result<_, String> {
        let wrist = joint(meta, points, "wrist.L____head").ok_or("missing wrist")?;
        let elbow = joint(meta, points, "lowerarm01.L____head").ok_or("missing elbow")?;
        Ok((wrist, (elbow - wrist).normalize(), elbow.distance(wrist)))
    };
    let (old_wrist, old_axis, old_length) = arm(neutral)?;
    let (wrist, axis, length) = arm(coords)?;
    let rotation = bevy::prelude::Quat::from_rotation_arc(old_axis, axis);
    // All three watches share the plain band's neutral centre.
    let band = &bake
        .parts
        .get("watch")
        .and_then(|p| p.first())
        .ok_or("missing watch band")?
        .positions;
    let pivot = band.iter().map(|&p| Vec3::from(p)).sum::<Vec3>() / band.len() as f32;
    let center = wrist + axis * (length * 0.29).max(0.80);
    // Select the forearm in neutral space so large builds cannot bring
    // a neighbouring thigh or the torso into the sample. The rig's helper
    // points are outside the skin vertex range.
    let surface_len = faces.iter().copied().max().unwrap_or_default() as usize + 1;
    let section: Vec<_> = coords
        .iter()
        .zip(neutral)
        .take(surface_len)
        .filter_map(|(&p, &q)| {
            let old = Vec3::from(q) - old_wrist;
            let proportion = old.dot(old_axis) / old_length;
            if !(0.08..0.55).contains(&proportion)
                || old.reject_from_normalized(old_axis).length() > 0.52
            {
                return None;
            }
            let delta = Vec3::from(p) - center;
            (delta.dot(axis).abs() < 0.29).then(|| delta.reject_from_normalized(axis))
        })
        .collect();
    if section.len() < 6 {
        return Err("missing forearm section for watch".into());
    }
    for part in parts {
        let Some((id, index)) = part.name.rsplit_once('_') else {
            continue;
        };
        if !wristwatch(id) {
            continue;
        }
        let src = bake
            .parts
            .get(id)
            .and_then(|v| v.get(index.parse::<usize>().ok()?))
            .ok_or("missing watch section")?;
        for (out, &v) in part.positions.iter_mut().zip(&src.positions) {
            let local = Vec3::from(v) - pivot;
            let axial = old_axis * old_axis.dot(local);
            let radial = rotation * (local - axial);
            let dir = radial.normalize_or_zero();
            let skin = section.iter().map(|p| p.dot(dir)).fold(0_f32, f32::max);
            // Preserve the shallow relief of the case rather than scaling
            // the thickness of every link with the circumference.
            let radius = skin + 0.018 + (radial.length() - 0.177) * 0.68;
            *out = (center + rotation * axial + dir * radius).to_array();
        }
        // The linked bands contain collapsed cap triangles. Their corners
        // move together under this rigid transform, so they never contribute.
        let mut end = 0;
        for at in (0..part.indices.len()).step_by(3) {
            let point = |i: usize| Vec3::from(part.positions[part.indices[at + i] as usize]);
            if (point(1) - point(0))
                .cross(point(2) - point(0))
                .length_squared()
                > 1e-18
            {
                part.indices.copy_within(at..at + 3, end);
                end += 3;
            }
        }
        part.indices.truncate(end);
        part.rigid_joint = Some("LeftForeArm".into());
    }
    Ok(())
}
