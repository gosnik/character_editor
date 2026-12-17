//! Loft groom silhouettes along the morphed HM08 jaw and upper lip.
//! Cross sections are specified in millimetres at a 168 mm cheek span.
use crate::native_character::NativePart;
use bevy::prelude::Vec3;
use serde_json::{Value, json};

#[derive(Clone, Copy)]
struct Knot {
    id: u32,
    center: Vec3,
    height: f32,
    depth: f32,
}

// Sample the same two facial anchors along both the silhouette and the
// overlaid locks. Blend the upper rim into the smile crease where it meets the lip.
fn bind(mesh: &mut NativePart, knots: &[Knot], style: &str, u: f32, fall: f32) {
    let at = u * (knots.len() - 1) as f32;
    let i = (at as usize).min(knots.len() - 2);
    let t = at - i as f32;
    let smile = if matches!(style, "goatee" | "balbo") {
        0.34 * (2. * u - 1.).abs() * (1. - 2. * fall).max(0.).powi(2)
    } else if style == "full" {
        let distance = ((2. * u - 1.).abs() - 0.25) * 4.;
        0.48 * (1. - distance * distance).max(0.).powi(2) * (1. - 2. * fall).max(0.).powi(2)
    } else {
        0.
    };
    let corner = if u < 0.5 { 5286 } else { 11892 };
    mesh.refs.push([knots[i].id, knots[i + 1].id, corner]);
    mesh.ref_weights
        .push([(1. - t) * (1. - smile), t * (1. - smile), smile]);
}

fn loft(
    name: &str,
    knots: &[Knot],
    color: &str,
    underside: f32,
    reduced: bool,
    width: f32,
) -> NativePart {
    let mut mesh = NativePart {
        name: format!("facialHair:sculpt_{name}"),
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: None,
        skin_weight_source_topology: None,
        material: json!({"color":color,"roughness":0.74,"alpha":"opaque","cartoonBeard":true}),
    };
    let jaw = underside > 0.;
    let sides: u32 = if reduced { 12 } else { 20 };
    let steps = if reduced { 4 } else { 7 };
    let end = (knots.len() - 1) * steps;
    for i in 0..=end {
        let k = (i / steps).min(knots.len() - 2);
        let t = (i - k * steps) as f32 / steps as f32;
        let a = knots[k];
        let b = knots[k + 1];
        let prev = knots[k.saturating_sub(1)];
        let next = knots[(k + 2).min(knots.len() - 1)];
        let v = (b.center - prev.center) * 0.5;
        let w = (next.center - a.center) * 0.5;
        let d = b.center - a.center;
        let c = 3. * d - 2. * v - w;
        let e = v + w - 2. * d;
        let center = a.center + t * (v + t * (c + t * e));
        let tangent = v + t * (2. * c + 3. * t * e);
        let front = tangent.cross(Vec3::Y).normalize_or_zero();
        let u = i as f32 / end as f32;
        let blend = t * t * (3. - 2. * t);
        let height = a.height + (b.height - a.height) * blend;
        let depth = a.depth + (b.depth - a.depth) * blend;
        for j in 0..sides {
            let angle = std::f32::consts::TAU * j as f32 / sides as f32;
            let (sin, cos) = angle.sin_cos();
            // Comb the cheek toward the chin. Fade relief at the lips,
            // where a scalloped edge makes speech look like clipping.
            let fall = 0.5 - 0.5 * cos;
            let spread = (u - 0.5) * 2.;
            let along = spread * (1. - 0.21 * fall) + 0.021 * (5. * fall + 8. * spread).sin();
            let wave = if jaw {
                (along * if name == "goatee" { 14. } else { 42. }).cos()
            } else {
                (cos * 7. + 2.6 * spread.abs()).cos()
            };
            let ridge = 1.
                + if jaw {
                    0.038 * wave * fall
                } else {
                    0.04 * wave
                };
            let wrap = underside * depth * (0.54 * (1. - cos) + 1.15 * (-sin).max(0.));
            let face = front * depth * sin;
            let mut point = center + (Vec3::Y * height * cos + face) * ridge - Vec3::Z * wrap;
            if jaw {
                // A flat-cut jaw holds its corners. Longer cuts draw the
                // tips in and split down the middle on a forked beard.
                let taper = match name {
                    "box" => 0.,
                    "taper" => 0.20,
                    "round" => 0.10,
                    "balbo" => 0.13,
                    _ => 0.05,
                };
                point.x *= 1. - taper * fall * fall;
                if !matches!(name, "goatee" | "balbo") {
                    // Fan the cheek into the temple. The loft's vertical
                    // sections would otherwise turn edge-on at the ear.
                    let temple = ((spread.abs() - 0.50) / 0.28).clamp(0., 1.);
                    let fan = temple * temple * (3. - 2. * temple);
                    point.z -= depth * fan * (0.48 - 0.53 * cos + width * (0.42 - 0.58 * cos));
                    point.x += spread.signum() * depth * fan * 0.22 * width;
                    // Soften the lower return into the neck without moving
                    // the top edge next to the mouth.
                    let jawline = (1. - ((spread.abs() - 0.53) / 0.25).powi(2)).max(0.);
                    point.z -= depth * jawline * fall * 0.30;
                    point.y -= height * jawline * fall * 0.26;
                }
                if name == "fork" {
                    point.y += height * fall * (0.88 - spread.abs() * 5.).max(0.).powi(2);
                }
            } else if name == "wing" {
                // The part runs down the philtrum. Broad overlapping ridges
                // sweep from either root towards the lifted outer tip.
                let lane = spread.abs();
                let comb = cos + 0.42 * (lane * std::f32::consts::PI).sin();
                let groove = (comb * 9. + 0.65 * lane).cos();
                let part = (1. - 6. * lane).max(0.).powi(2);
                point.z += depth * sin.max(0.) * (0.10 * groove - 0.36 * part);
                point.y += height * (0.16 * part - 0.11 * sin.max(0.) * lane);
            }
            mesh.positions.push(point.to_array());
            bind(&mut mesh, knots, name, u, fall);
            mesh.uvs.push([u, 0.5 - 0.5 * cos]);
            if i > 0 {
                let base = (i as u32 - 1) * sides;
                let l = base + j;
                let r = base + (j + 1) % sides;
                mesh.indices
                    .extend([l, r, l + sides, r, r + sides, l + sides]);
            }
        }
    }
    // The jaw turns sharply between the cheek and chin landmarks.
    // Blend neighbouring courses on the underside before adding locks.
    // Keep the mouth rim, temple and distinctive fork tips untouched.
    if jaw && !matches!(name, "goatee" | "balbo") {
        let shell = mesh.positions.clone();
        let ring = sides as usize;
        for i in steps..=end - steps {
            let lane = (2. * i as f32 / end as f32 - 1.).abs();
            let amount = ((0.33 - (lane - 0.48).abs()) * 7.).clamp(0., 1.);
            if amount == 0. {
                continue;
            }
            for j in 0..ring {
                let k = i * ring + j;
                let fall = mesh.uvs[k][1];
                let span = steps * ring;
                let edge = (Vec3::from(shell[k - span]) + Vec3::from(shell[k + span])) * 0.5;
                let half = (Vec3::from(shell[k - (steps / 2) * ring])
                    + Vec3::from(shell[k + (steps / 2) * ring]))
                    * 0.5;
                let smooth = edge * 0.42 + half * 0.58;
                mesh.positions[k] = Vec3::from(shell[k])
                    .lerp(smooth, amount * (fall * 1.8).min(1.))
                    .to_array();
            }
        }
    }
    for j in 1..sides - 1 {
        let last = end as u32 * sides;
        mesh.indices
            .extend([0, j + 1, j, last, last + j, last + j + 1]);
    }
    if jaw && !matches!(name, "crop" | "box") {
        locks(&mut mesh, knots, steps, sides, reduced, name);
    }
    mesh
}

pub(super) fn build(coords: &[[f32; 3]], p: &Value) -> Vec<NativePart> {
    let reduced = p["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios"));
    let mut parts = vec![];
    let color = p["beardColor"].as_str().unwrap_or("#39251b");
    let unit = (coords[11819][0] - coords[5208][0]).abs() / 168.;
    let length: f32 = match p["studioBeardLength"].as_str() {
        Some("short") => 0.72,
        Some("long") => 1.34,
        _ => 1.,
    };
    let beard = p["studioBeard"].as_str().unwrap_or("");
    let lip = p["studioMoustache"].as_str().unwrap_or("");
    // Each pair is the wearer's left/right landmark. Mirror the profile,
    // retaining separate attachments for asymmetric expressions.
    let mirrored = |profile: &[([u32; 2], f32, f32, f32, f32, f32)]| {
        let knot = |side: usize, i: usize| {
            let (ids, x, y, z, h, d) = profile[i];
            let id = ids[side];
            Knot {
                id,
                center: Vec3::from_array(coords[id as usize])
                    + unit * Vec3::new(if side == 0 { x } else { -x }, y, z),
                height: h * unit,
                depth: d * unit,
            }
        };
        (1..profile.len())
            .rev()
            .map(|i| knot(1, i))
            .chain((0..profile.len()).map(|i| knot(0, i)))
            .collect::<Vec<_>>()
    };
    if matches!(
        beard,
        "round" | "full" | "taper" | "crop" | "goatee" | "box" | "fork" | "balbo"
    ) {
        let (h, d) = match beard {
            "crop" => (21., 12.),
            "full" => (39., 28.),
            "taper" => (39., 25.),
            "box" => (32., 21.),
            "fork" => (48., 27.),
            "goatee" => (32., 18.),
            "balbo" => (30., 20.),
            _ => (35., 24.),
        };
        let h = h * length;
        let outer = match beard {
            "taper" => 0.84,
            "fork" | "box" => 1.06,
            _ => 0.98,
        };
        let full = if beard == "crop" { 0.35 } else { 1. };
        let mut profile = vec![
            ([5211, 5211], 0., 28. + 6. * full - h, 4., h, d),
            (
                [11825, 5215],
                2.,
                21. + 6. * full - h * outer,
                4.,
                h * outer,
                d,
            ),
        ];
        // Leave room for the moving lower lip on short chins. Move only
        // the top of each section, keeping the chosen length below the jaw.
        let lip_height = (coords[5072][1] - coords[5211][1]) / unit.max(f32::EPSILON);
        let relief = (28. + 6. * full + 22. - lip_height).clamp(0., 16.);
        for ((_, _, y, _, height, _), weight) in profile.iter_mut().zip([1., 0.8]) {
            let shift = relief * weight * 0.5;
            *y -= shift;
            *height -= shift;
        }
        if beard == "balbo" {
            // A disconnected chin beard with a short anchor below the lip.
            // Narrow the jaw wings to a point before the sideburns.
            profile.extend([
                ([11778, 5165], 1., 8. - 0.42 * h, 9., 0.74 * h, 18.),
                ([11782, 5169], 2., -2. - 0.32 * h, 9., 0.53 * h, 13.),
                ([11819, 5208], -4., -13., 4., 1.4, 1.5),
            ]);
        } else if beard == "goatee" {
            profile.push(([11778, 5165], -3., 3., 1., 1., 1.));
        } else {
            let side = match beard {
                "box" => (h * 1.04).min(41.),
                "taper" | "fork" => (h * 0.68).min(32.),
                _ => (h * 0.83).min(36.),
            };
            profile.extend([
                (
                    [11778, 5165],
                    4.,
                    26. + 8. * full - side,
                    4.,
                    side * 1.28,
                    d * 0.94,
                ),
                (
                    [11782, 5169],
                    4.,
                    18. + 6. * full - side,
                    1.,
                    side * 1.37,
                    d * 0.84,
                ),
                (
                    [11819, 5208],
                    4.,
                    21. - side * 0.95,
                    0.,
                    side * 1.31,
                    d * 0.64,
                ),
                ([11815, 5204], 4., -21., -5., 43., 13.),
                ([11854, 5246], 5., 5., 2., 36., 11.),
                ([11845, 5236], 3., 11., -1., 22., 8.),
                ([11845, 5236], -5., 30., -10., 7., 4.),
            ]);
        }
        if beard == "full" {
            // Bring the cheek up to the ends of the moustache. Grow the
            // upper rim only, preserving the player's chosen jaw length.
            for ((_, _, y, z, height, _), (rise, projection)) in profile.iter_mut().zip([
                (5., 2.),
                (10., 3.),
                (26., 5.),
                (24., 4.),
                (16., 2.),
                (6., 1.),
            ]) {
                *y += rise * 0.5;
                *height += rise * 0.5;
                *z += projection;
            }
        }
        parts.push(loft(
            beard,
            &mirrored(&profile),
            color,
            if matches!(beard, "goatee" | "balbo") { 0.65 } else { 1. },
            reduced,
            match p["studioSideburns"].as_str() {
                Some("fine") => -0.76,
                Some("broad") => 0.92,
                _ => 0.,
            },
        ));
    }
    if matches!(
        lip,
        "fine" | "chevron" | "sweep" | "curl" | "walrus" | "english" | "horseshoe" | "wing"
    ) {
        let (h, d) = match lip {
            "fine" => (4., 6.),
            "english" => (8., 11.),
            "horseshoe" => (10., 12.),
            "walrus" => (16., 17.),
            "curl" => (12., 15.),
            _ => (11., 13.),
        };
        let mut profile = vec![
            ([5072, 5072], 0., 0., 4., h * 0.59, d * 0.79),
            ([11688, 5073], 0., -1., 5., h, d),
            ([7132, 372], 1., -3., 5., h * 0.92, d * 0.83),
        ];
        if lip == "wing" {
            profile = vec![
                ([5072, 5072], 0., 3., 6., 3., 7.),
                ([11688, 5073], 1., 4., 8., 11., 15.),
                ([7132, 372], 1., 2., 9., 10., 14.),
                ([11892, 5286], -6., 0., 10., 7., 9.),
                ([11892, 5286], 3., 6., 8., 4., 5.),
                ([11892, 5286], 8., 14., 3., 0.7, 0.8),
            ];
        } else if lip == "sweep" {
            // Lift the wings above the smile and roll the ends back into
            // the cheek. The two outer sections follow the mouth corners.
            profile = vec![
                ([5072, 5072], 0., 3., 5., 5., 9.),
                ([11688, 5073], 0., 3., 6., 9., 13.),
                ([7132, 372], 0., 3., 8., 8., 12.),
                ([11892, 5286], -5., 3., 9., 5., 7.),
                ([11892, 5286], 1., 9., 5., 0.8, 1.),
            ];
        } else if lip == "english" {
            profile.extend([
                ([11892, 5286], -5., -1., 12., 5., 7.),
                ([11892, 5286], 14., 5., 10., 0.6, 0.6),
            ]);
        } else if lip == "horseshoe" {
            profile.extend([
                ([11892, 5286], -6., -9., 9., 10., 8.),
                ([11892, 5286], -3., -24., 7., 10., 6.),
                ([11892, 5286], -5., -34., 5., 3., 4.),
            ]);
        } else if lip == "curl" {
            profile.extend([
                ([11892, 5286], -5., -5., 10., 6., 7.),
                ([11892, 5286], 5., 7., 9., 3., 4.),
                ([11892, 5286], 3., 15., 8., 0.6, 0.6),
            ]);
        } else {
            let drop = if lip == "walrus" { 21. } else { 14. };
            profile.push(([11892, 5286], -6., -drop, 0., 1., 1.));
        }
        // Grow outward and upward from the lip line. Keep the thin tips
        // of the English and curled styles at their original landmarks.
        let fullness = match p["studioMoustacheFullness"].as_str() {
            Some("fine") => -0.34,
            Some("full") => 0.30,
            _ => 0.,
        };
        for (_, _, y, z, height, depth) in &mut profile {
            let amount = fullness * (*height / 5.0_f32).min(1.);
            *y += *height * amount * 0.70;
            *z += *depth * amount * 0.48;
            *height *= 1. + amount;
            *depth *= 1. + amount * 0.58;
        }
        parts.push(loft(lip, &mirrored(&profile), color, 0., reduced, 0.));
    }
    for part in &mut parts {
        let jaw = part.name.strip_prefix("facialHair:sculpt_") == Some(beard);
        part.material["pattern"] = json!("studio_fibre");
        part.material["studioFibre"] = json!(if jaw { "jaw" } else { "lip" });
        part.material["studioFinish"] = p["studioBeardFinish"].clone();
        part.material["studioReduced"] = json!(reduced);
    }
    parts
}

// Sweep tapered locks over the loft rather than attaching another rigid
// mesh to the head. Roots and tips share the underlying facial weights.
fn locks(
    mesh: &mut NativePart,
    knots: &[Knot],
    steps: usize,
    sides: u32,
    reduced: bool,
    style: &str,
) {
    let ring = sides as usize;
    let end = (knots.len() - 1) * steps;
    let (segments, around) = if reduced { (6, 6) } else { (10, 8) };
    let groups: i32 = match style { "goatee" => 2, "balbo" => 4, _ => 6 };
    for k in -groups..=groups {
        if k == 0 && style == "fork" {
            continue;
        }
        let lane = k as f32 / (groups as f32 + 0.35);
        let phase = (k as f32 * 2.39).sin();
        let base = mesh.positions.len() as u32;
        for i in 0..=segments {
            let t = i as f32 / segments as f32;
            let arc = (0.042 + 0.037 * phase + t * (0.41 - 0.028 * phase)) * sides as f32;
            let a = arc.floor() as usize;
            let sweep = lane * (0.735 - 0.176 * t * t) + 0.028 * (2. * phase + t * 4.).sin();
            let u = 0.5 + 0.5 * sweep;
            let s = u * end as f32;
            let idx = s.floor() as usize;
            let pos = |r: usize, j: usize| Vec3::from(mesh.positions[r * ring + j]);
            let row = |r| pos(r, a).lerp(pos(r, a + 1), arc.fract());
            let along = row(idx + 1) - row(idx);
            let origin = row(idx) + along * s.fract();
            let width = along.normalize_or_zero();
            let fall = pos(idx, a + 1) - pos(idx, a);
            let normal = fall.cross(width).normalize_or_zero();
            let taper = (std::f32::consts::PI * t).sin().max(0.).sqrt();
            let d = knots[idx / steps].depth;
            let radius = d * (0.48 + 0.055 * phase);
            let root = origin + normal * radius * (0.20 * t - 0.37)
                - Vec3::Y * radius * (0.37 + 0.28 * phase) * t.powi(4);
            let weight_fall = 0.5 - 0.5 * (std::f32::consts::TAU * arc / sides as f32).cos();
            for j in 0..around {
                let (sn, cs) = (std::f32::consts::TAU * j as f32 / around as f32).sin_cos();
                let point =
                    root + radius * (0.09 + taper) * (width * (1.11 * cs) + normal * 0.48 * sn);
                mesh.positions.push(point.to_array());
                bind(mesh, knots, style, u, weight_fall);
                mesh.uvs.push([u + 0.024 * cs, t]);
                if i > 0 {
                    let l = base + (i - 1) * around + j;
                    let r = base + (i - 1) * around + (j + 1) % around;
                    mesh.indices
                        .extend([l, r, l + around, r, r + around, l + around]);
                }
            }
        }
        let tip = base + segments * around;
        for j in 1..around - 1 {
            mesh.indices
                .extend([base, base + j + 1, base + j, tip, tip + j, tip + j + 1]);
        }
    }
}
