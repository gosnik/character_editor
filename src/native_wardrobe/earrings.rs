//! Build both earrings together from the fitted stud centres. The original
//! baked studs already track the hm08 earlobes through face and body edits.
use super::eyewear::tube;
use super::*;
use std::f32::consts::TAU;

const CUTS: &[(&str, &str)] = &[
    ("sun_hoops", "Sun hoops"),
    ("pearl_drop", "Pearl drop"),
    ("kite_drop", "Garnet kite"),
    ("star_studs", "Star studs"),
];

pub(super) fn register(schema: &mut Value) {
    for field in schema["fields"].as_array_mut().unwrap() {
        let choices: &[(&str, &str)] = match field["id"].as_str() {
            Some("earrings") => CUTS,
            Some("earringMetal") => &[("rose", "Rose gold"), ("bronze", "Bronze")],
            _ => continue,
        };
        field["choices"].as_array_mut().unwrap().extend(
            choices
                .iter()
                .map(|(id, name)| json!({"id":id,"name":name})),
        );
    }
}

pub(super) fn supported(id: &str) -> bool {
    CUTS.iter().any(|cut| cut.0 == id)
}

pub(super) fn alloy(params: &Value) -> &'static str {
    match params["earringMetal"].as_str() {
        Some("silver") => "#d9dbe0",
        Some("rose") => "#f3a68d",
        Some("bronze") => "#a96338",
        _ => "#e0b45a",
    }
}

// Use the native metalness key shared by the preview and GLB exporter.
fn piece(name: String, color: &str, metal: bool) -> NativePart {
    NativePart {
        name,
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: Some("Head".into()),
        skin_weight_source_topology: None,
        material: json!({"color":color, "alpha":"opaque", "studioJewellery":true,
            "metalness":if metal {0.32} else {0.04},
            "roughness":if metal {0.30} else {0.23}, "doubleSided":true}),
    }
}

fn bead(m: &mut NativePart, center: Vec3, radius: f32, sides: u32) {
    let rows = if sides == 6 { 5 } else { 8 };
    let profile: Vec<_> = (0..=rows)
        .map(|i| {
            let (s, c) = (0.04 + (TAU * 0.5 - 0.08) * i as f32 / rows as f32).sin_cos();
            (center + Vec3::Y * (radius * c), radius * s)
        })
        .collect();
    tube(sides, m, &profile, Vec3::Z, false);
}

pub(super) fn fit(parts: &mut Vec<NativePart>, params: &Value) -> Result<(), String> {
    let Some(id) = params["earrings"].as_str().filter(|id| supported(id)) else {
        return Ok(());
    };
    let mut anchors = parts
        .iter()
        .filter(|p| p.name.starts_with("earrings:studs_"))
        .map(|p| {
            p.positions.iter().copied().map(Vec3::from).sum::<Vec3>() / p.positions.len() as f32
        });
    let (Some(left), Some(right)) = (anchors.next(), anchors.next()) else {
        return Err("Missing fitted earlobe anchors".into());
    };
    let u = left.distance(right) * 0.5;
    if !u.is_finite() || u <= 0. {
        return Err("Invalid fitted earlobe span".into());
    }
    parts.retain(|p| !p.name.starts_with("earrings:studs_"));
    let low = params["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios"));
    let sides = if low { 6 } else { 10 };
    let mut metal = piece(format!("earrings:{id}_0"), alloy(params), true);
    let mut jewel = piece(
        format!("earrings:{id}_1"),
        if id == "kite_drop" {
            "#b22045"
        } else {
            "#fff0df"
        },
        false,
    );
    for anchor in [left, right] {
        let sign = anchor.x.signum();
        let forward = Vec3::new(0.45 * sign, 0., 0.893);
        let across = Vec3::new(0.893 * sign, 0., -0.45);
        let origin = anchor + forward * (0.041 * u);
        let at = |x: f32, down: f32| origin + u * (x * across - down * Vec3::Y);
        tube(
            sides,
            &mut metal,
            &[
                (anchor - forward * (0.023 * u), 0.017 * u),
                (origin, 0.017 * u),
            ],
            Vec3::Y,
            false,
        );
        bead(&mut metal, origin, 0.043 * u, sides);
        match id {
            "sun_hoops" => {
                // A fine upper wire broadens to a burnished crescent at the base.
                let n = if low { 20 } else { 36 };
                let rim: Vec<_> = (0..n)
                    .map(|i| {
                        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
                        let down = (1. - c) * 0.5;
                        (
                            at(0.187 * s, 0.412 * down),
                            u * (0.016 + 0.029 * down.powi(3)),
                        )
                    })
                    .collect();
                tube(sides, &mut metal, &rim, forward, true);
                for x in [-0.069, 0., 0.069] {
                    bead(&mut metal, at(x, 0.443 - x * x * 3.2), u * 0.028, sides);
                }
            }
            "star_studs" => {
                let star: Vec<_> = (0..10)
                    .map(|i| {
                        let (s, c) = (TAU * i as f32 / 10.).sin_cos();
                        let r = if i % 2 == 0 { 0.093 } else { 0.043 };
                        (at(r * s, -r * c), u * 0.019)
                    })
                    .collect();
                tube(sides, &mut metal, &star, forward, true);
            }
            "pearl_drop" => {
                tube(
                    sides,
                    &mut metal,
                    &[(origin, 0.016 * u), (at(0., 0.174), 0.012 * u)],
                    Vec3::Z,
                    false,
                );
                bead(&mut metal, at(0., 0.155), u * 0.041, sides);
                bead(&mut jewel, at(0., 0.244), u * 0.094, sides);
            }
            "kite_drop" => {
                let rim = [(0., 0.026), (0.13, 0.193), (0., 0.39), (-0.13, 0.193)]
                    .map(|(x, y)| (at(x, y), 0.018 * u));
                tube(sides, &mut metal, &rim, forward, true);
                let gem =
                    [(0.048, 0.011), (0.19, 0.115), (0.36, 0.008)].map(|(y, r)| (at(0., y), r * u));
                tube(6, &mut jewel, &gem, forward, false);
            }
            _ => unreachable!(),
        }
    }
    parts.push(metal);
    if !jewel.indices.is_empty() {
        parts.push(jewel);
    }
    Ok(())
}
