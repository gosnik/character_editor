//! Period shoes built from the same fitted lasts as everyday footwear.
use super::*;

const CUTS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "mary_jane_shoes",
        "Mary Janes",
        "loafers",
        "#782736",
        "#481421",
    ),
    ("go_go_boots", "Go-go boots", "loafers", "#fff8ed", "#dbc5a9"),
    ("tbar_shoes", "T-bar shoes", "loafers", "#292237", "#bb864e"),
    (
        "saddle_shoes",
        "Saddle shoes",
        "oxfords",
        "#fff2da",
        "#252539",
    ),
    (
        "spectator_shoes",
        "Spectators",
        "oxfords",
        "#ebddc5",
        "#683826",
    ),
];

pub fn supported(id: &str) -> bool {
    CUTS.iter().any(|c| c.0 == id)
}

pub(crate) fn block(id: &str) -> &str {
    CUTS.iter().find(|c| c.0 == id).map_or(id, |c| c.2)
}

pub(crate) fn register(schema: &mut Value) {
    for &(id, label, _, leather, accent) in CUTS {
        let options = schema["fields"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|field| field["id"] == "shoes")
            .unwrap()["choices"]
            .as_array_mut()
            .unwrap();
        options.push(json!({"id":id,"name":label}));
        schema["garments"].as_array_mut().unwrap().push(json!({
            "id":id,"slot":"feet","label":label,"color":leather,"color2":accent,
            "patterns":["nappa","patent","leather","solid"]
        }));
    }
}

pub(in crate::native_wardrobe) fn cut(bake: &Bake, id: &str) -> Option<Vec<Template>> {
    let source = block(id);
    let mut parts = bake.parts.get(source)?.clone();
    let strap = source == "loafers";
    if strap {
        parts.truncate(3); // replace the horsebit with a fitted strap
    }
    let boot = id == "go_go_boots";
    if boot {
        // Omit the loafer's apron piping underneath the new vamp.
        parts.remove(1);
    }
    for (i, part) in parts.iter_mut().enumerate() {
        part.name = format!("{id}_{i}");
        if id == "saddle_shoes" && i == 3 {
            part.material["color"] = json!("#ae5839");
        }
        if id == "saddle_shoes" && i == 2 {
            part.material["color"] = json!("#f4ead3");
        }
        if strap && i == if boot { 1 } else { 2 } {
            part.material["color"] = json!("#2e1d22");
        }
        for [x, y, z] in &mut part.positions {
            if boot {
                // Raise the waist of the sole, leaving the heel and ball
                // on the same contact plane. Shape the upper with it.
                let arch = (1. - ((*z - 0.43) / 0.41).powi(2)).max(0.);
                *y += 0.135 * arch * ((-7.60 - *y) / 0.56).clamp(0.,1.);
                let toe = ((*z - 1.) / 1.02).clamp(0.,1.);
                *x -= (*x - x.signum() * 2.19) * 0.13 * toe;
                *z += 0.09 * toe * toe;
                let rise = ((*y + 8.14) / 0.47).clamp(0.,1.);
                *y += 0.21 * rise * ((1.15 - *z) / 0.95).clamp(0.,1.);
            } else if strap {
                // A rounder toe and a low heel. Keep the sole glued to the upper.
                let toe = ((*z - 1.28) / 0.82).clamp(0., 1.);
                *x += (*x - x.signum() * 2.19) * 0.19 * toe;
                *z -= 0.092 * toe * toe;
                *y += 0.07 * toe * ((*y + 8.16) / 0.35).clamp(0., 1.);
            } else if id == "spectator_shoes" {
                let toe = ((*z - 1.34) / 0.82).clamp(0., 1.);
                *z += 0.15 * toe * toe;
                *x -= (*x - x.signum() * 2.19) * 0.12 * toe;
            }
        }
    }
    Some(parts)
}

fn detail(name: String, color: &str) -> NativePart {
    NativePart {
        name,
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: None,
        skin_weight_source_topology: None,
        material: json!({"name":"Leather trim","color":color,"studioAccent":true,"roughness":0.39,"doubleSided":true}),
    }
}

pub(in crate::native_wardrobe) fn finish(
    parts: &mut [NativePart],
    params: &Value,
) -> Vec<NativePart> {
    let Some(shoe) = parts
        .iter_mut()
        .find(|p| p.name.strip_suffix("_0").is_some_and(supported))
    else {
        return vec![];
    };
    let id = shoe.name.trim_end_matches("_0").to_owned();
    let Some(cut) = CUTS.iter().find(|c| c.0 == id) else {
        return vec![];
    };
    let trim = params["garmentStyles"][&id]["trimColor"]
        .as_str()
        .unwrap_or(cut.4);
    // Both archived uppers consist of 29 cross-sections of 36 vertices per foot.
    // Reject another block layout instead of attaching detail to unrelated faces.
    if [
        shoe.positions.len(),
        shoe.refs.len(),
        shoe.ref_weights.len(),
        shoe.uvs.len(),
    ]
    .iter()
    .any(|&n| n != 2 * 29 * 36)
    {
        return vec![];
    }
    if id == "go_go_boots" {
        return vec![];
    }
    if cut.2 == "loafers" {
        return straps(shoe, &id, trim);
    }
    // Transfer complete quads to the second leather, preserving the original
    // vertex anchors along the join rather than overlaying coincident panels.
    let mut overlay = shoe.clone();
    overlay.name = format!("{id}_4");
    overlay.material = detail(String::new(), trim).material;
    overlay.indices.clear();
    let mut keep = Vec::new();
    for quad in shoe.indices.chunks_exact(6) {
        let local = quad.iter().map(|&v| v as usize % (29 * 36)).min().unwrap();
        let row = local / 36;
        let accent = if id == "saddle_shoes" {
            (10..18).contains(&row)
        } else {
            !(5..20).contains(&row)
        };
        if accent {
            overlay.indices.extend_from_slice(quad)
        } else {
            keep.extend_from_slice(quad)
        }
    }
    shoe.indices = keep;
    knits::compact(shoe);
    knits::compact(&mut overlay);
    vec![overlay]
}

// Profile a raised, rolled strap along the actual fitted instep. Each row
// follows the same ankle/toe blend as its corresponding upper vertex.
fn ribbon(part: &mut NativePart, shoe: &NativePart, path: &[(usize, Vec3, Vec3, Vec3)]) {
    const N: u32 = 8;
    let start = part.positions.len() as u32;
    for (row, &(i, center, axis, normal)) in path.iter().enumerate() {
        for k in 0..N {
            let (s, c) = (std::f32::consts::TAU * k as f32 / N as f32).sin_cos();
            part.positions
                .push((center + axis * c + normal * s).to_array());
            part.uvs
                .push([k as f32 / N as f32, row as f32 / (path.len() - 1) as f32]);
            part.refs.push(shoe.refs[i]);
            part.ref_weights.push(shoe.ref_weights[i]);
            if row > 0 {
                let a = start + (row as u32 - 1) * N + k;
                let b = start + (row as u32 - 1) * N + (k + 1) % N;
                part.indices.extend([a, b, b + N, a, b + N, a + N]);
            }
        }
    }
    let last = start + (path.len() as u32 - 1) * N;
    for i in 1..N - 1 {
        part.indices.extend([
            start,
            start + i + 1,
            start + i,
            last,
            last + i,
            last + i + 1,
        ]);
    }
}

fn straps(shoe: &NativePart, id: &str, trim: &str) -> Vec<NativePart> {
    let mut leather = detail(format!("{id}_3"), trim);
    let mut brass = detail(format!("{id}_4"), "#ecbc64");
    brass.material["metalness"] = json!(0.72);
    for foot in 0..2 {
        let offset = foot * 29 * 36;
        let index = |row: usize, col: usize| offset + row * 36 + col;
        let pos = |row, col| Vec3::from(shoe.positions[index(row, col)]);
        // Follow the fitted vamp, including the slope down toward the toe.
        let row = 15;
        let mut path = Vec::new();
        for col in 0..=18 {
            let (s, c) = (std::f32::consts::PI * col as f32 / 18.).sin_cos();
            let normal = (Vec3::X * c + Vec3::Y * s) * 0.037;
            let center = pos(row, col) + normal * 0.84;
            path.push((index(row, col), center, Vec3::Z * 0.117, normal));
        }
        ribbon(&mut leather, shoe, &path);
        if id == "tbar_shoes" {
            let mut link = vec![];
            for j in row..=21 {
                let p = pos(j, 9) + Vec3::Y * 0.026;
                link.push((index(j, 9), p, Vec3::X * 0.087, Vec3::Y * 0.035));
            }
            ribbon(&mut leather, shoe, &link);
        }
        // A rounded brass fastening on the outside edge of each strap.
        let (i, p, _, n) = path[if foot == 0 { 3 } else { 15 }];
        let center = p + n * 1.2;
        let tangent = Vec3::Z.cross(n).normalize_or_zero();
        let pin: Vec<_> = (0..=6)
            .map(|j| {
                let angle = std::f32::consts::PI * (j as f32 + 0.15) / 6.3;
                let (s, c) = angle.sin_cos();
                (
                    i,
                    center + tangent * c * 0.097,
                    Vec3::Z * s * 0.097,
                    n * s * 1.52,
                )
            })
            .collect();
        ribbon(&mut brass, shoe, &pin);
    }
    vec![leather, brass]
}
