//! Open optical frames in the character's fitted head space. Clear apertures
//! preserve eye highlights and blinks without a translucent sorting pass.
use super::*;
use std::f32::consts::TAU;

struct Frame {
    id: &'static str,
    label: &'static str,
    color: &'static str,
    metal: &'static str,
    // Width, height, corner exponent, rise and wire gauge in half-IPD units.
    size: [f32; 5],
}

#[rustfmt::skip]
const FRAMES: &[Frame] = &[
    Frame{id:"glasses_round",label:"Round wire",color:"#744522",metal:"#ebbd6d",size:[0.86,0.84,1.,-0.04,0.054]},
    Frame{id:"glasses_square",label:"Bookshop",color:"#37232a",metal:"#dda76d",size:[0.96,0.77,0.57,-0.05,0.101]},
    Frame{id:"glasses_reader",label:"Half readers",color:"#8c3031",metal:"#ffcb7b",size:[0.85,0.43,0.68,-0.44,0.061]},
    Frame{id:"glasses_wing",label:"Butterfly",color:"#8d234c",metal:"#ffd89f",size:[0.96,0.68,0.78,-0.05,0.081]},
    Frame{id:"glasses_brow",label:"Browline",color:"#172d3b",metal:"#c39859",size:[0.94,0.69,0.71,-0.04,0.047]},
    Frame{id:"glasses_octagon",label:"Apothecary",color:"#886135",metal:"#f0cd84",size:[0.87,0.81,1.,-0.04,0.062]},
    Frame{id:"glasses_oval",label:"Oval titanium",color:"#444566",metal:"#ccd5ed",size:[0.91,0.62,1.,-0.045,0.051]},
    Frame{id:"glasses_rect",label:"Draftsman",color:"#094946",metal:"#ace1cd",size:[0.91,0.55,0.46,-0.07,0.071]},
];

pub fn optical(id: &str) -> bool {
    FRAMES.iter().any(|f| f.id == id)
}
pub fn on_eyes(id: &str) -> bool {
    optical(id) || matches!(id, "sunglasses" | "sunglasses_sleek" | "aviators")
}

/// Accessory lists can come from hand-edited or imported recipes. Resolve
/// competing frames in selection order before the wardrobe sorts its IDs.
pub fn selected(params: &Value) -> Option<&str> {
    params
        .get("accessories")?
        .as_array()?
        .iter()
        .rev()
        .filter_map(Value::as_str)
        .find(|id| on_eyes(id))
}

pub(super) fn register(schema: &mut Value) {
    let choices = schema["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|f| f["id"] == "accessories")
        .unwrap()["choices"]
        .as_array_mut()
        .unwrap();
    for f in FRAMES {
        choices.push(json!({"id":f.id,"name":f.label}));
    }
    let garments = schema["garments"].as_array_mut().unwrap();
    for f in FRAMES {
        garments.push(json!({"id":f.id,"label":f.label,"slot":"acc","patterns":["solid"],"color":f.color,"color2":f.metal}));
    }
}

fn mesh(name: String, color: &str, metal: bool) -> NativePart {
    NativePart {
        name,
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: Some("Head".into()),
        skin_weight_source_topology: None,
        material: json!({"color":color,"roughness":if metal{0.27}else{0.39},"metallic":if metal{0.64}else{0.08},"alpha":"opaque","doubleSided":true}),
    }
}

// A continuous cross section through each corner avoids cracks when the
// character turns. Use a shared first ring for the seam of each closed rim.
pub(super) fn tube(sides: u32, m: &mut NativePart, path: &[(Vec3, f32)], axis: Vec3, closed: bool) {
    sweep(sides, m, path, axis, closed, 1.);
}

fn sweep(
    sides: u32,
    m: &mut NativePart,
    path: &[(Vec3, f32)],
    axis: Vec3,
    closed: bool,
    aspect: f32,
) {
    let start = m.positions.len() as u32;
    let len = path.len();
    for (i, &(p, r)) in path.iter().enumerate() {
        let prev = if i > 0 {
            i - 1
        } else if closed {
            len - 1
        } else {
            0
        };
        let next = if i + 1 < len {
            i + 1
        } else if closed {
            0
        } else {
            i
        };
        let dir = (path[next].0 - path[prev].0).normalize();
        let u = dir.cross(axis).normalize();
        let v = dir.cross(u);
        for j in 0..sides {
            let (s, c) = (TAU * j as f32 / sides as f32).sin_cos();
            m.positions
                .push((p + r * (u * c + v * (s * aspect))).to_array());
            m.uvs.push([i as f32 / len as f32, j as f32 / sides as f32]);
            if i + 1 < len || closed {
                let a = start + i as u32 * sides;
                let b = start + ((i + 1) % len) as u32 * sides;
                let k = (j + 1) % sides;
                m.indices.extend([a + j, a + k, b + j, a + k, b + k, b + j]);
            }
        }
    }
    if !closed {
        let end = start + (len as u32 - 1) * sides;
        for j in 1..sides - 1 {
            m.indices
                .extend([start, start + j + 1, start + j, end, end + j, end + j + 1]);
        }
    }
}

pub(crate) fn build(
    meta: &Value,
    coords: &[[f32; 3]],
    skin: &[[f32; 3]],
    params: &Value,
) -> Result<Vec<NativePart>, String> {
    let Some(f) = selected(params).and_then(|id| FRAMES.iter().find(|f| f.id == id)) else {
        return Ok(vec![]);
    };
    let compact = params["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios"));
    let sides = if compact { 6 } else { 8 };
    let landmark =
        |name| joint(meta, coords, name).ok_or_else(|| format!("Missing eyewear landmark {name}"));
    let l = landmark("eye.L____head")?;
    let r = landmark("eye.R____head")?;
    let mid = (l + r) * 0.5;
    let unit = (l.x - r.x).abs() * 0.5;
    if !unit.is_finite() || unit < 0.01 {
        return Err("Invalid eye spacing".into());
    }
    let [rx, ry, exponent, rise, gauge] = f.size;
    let rx = rx * 0.84;
    let ry = ry * 0.82;
    let gauge = gauge * 0.88;
    let center = 0.34 + rx;
    let local = |p: Vec3| (p - mid) / unit;
    // Cartoon eye tails are aim markers well beyond the cornea. Measure
    // the bridge on the actual facial surface, excluding rig helpers.
    let mut front = 0.55_f32;
    let mut ear = Vec3::new(2.1, 0., -0.92);
    for &p in skin {
        let mut q = local(Vec3::from(p));
        q.x = q.x.abs();
        if q.x < 0.42 && (q.y - rise - 0.14).abs() < 0.19 {
            front = front.max(q.z + gauge + 0.065);
        }
        if q.x > ear.x && q.x < 3.45 && q.y.abs() < 0.8 && (-2.2..0.22).contains(&q.z) {
            ear = q;
        }
    }
    let style = &params["garmentStyles"][f.id];
    let mut frame = mesh(
        format!("{}_0", f.id),
        style["color"].as_str().unwrap_or(f.color),
        false,
    );
    let mut trim = mesh(
        format!("{}_1", f.id),
        style["color2"].as_str().unwrap_or(f.metal),
        true,
    );
    let point = |x: f32, y: f32, z: f32| mid + unit * Vec3::new(x, y, z);
    let wrap = |x: f32| front - 0.062 * x * x;
    for side in [-1., 1.] {
        let outline = |t: f32| {
            let (s, c) = t.sin_cos();
            let power = |v: f32| v.signum() * v.abs().powf(exponent);
            let wing = if f.id == "glasses_wing" {
                c.max(0.).powi(3)
            } else {
                0.
            };
            let x = center + rx * power(c) + 0.21 * wing;
            let y = rise + ry * power(s) + 0.47 * wing;
            let width = gauge * (1. + wing * 0.49 + s * 0.10);
            // Tilt the lower rim forward over the rounded cheek.
            let tilt = (-y - 0.06).max(0.) * (1.15 - x).clamp(0., 1.) * 0.57;
            (point(side * x, y, wrap(x) + tilt), unit * width)
        };
        let polygon = f.id == "glasses_octagon";
        let count = if polygon {
            8
        } else if compact {
            32
        } else {
            48
        };
        let path: Vec<_> = (0..count)
            .map(|i| outline(TAU * (i as f32 + if polygon { 0.5 } else { 0. }) / count as f32))
            .collect();
        let brow = f.id == "glasses_brow";
        tube(
            sides,
            if brow { &mut trim } else { &mut frame },
            &path,
            Vec3::Z,
            true,
        );
        if brow {
            let top: Vec<_> = (0..=count / 2)
                .map(|i| {
                    let (p, _) = outline(TAU * i as f32 / count as f32);
                    (p, unit * 0.105)
                })
                .collect();
            tube(sides, &mut frame, &top, Vec3::Z, false);
        }
        let hinge = if polygon {
            (path[0].0 + path[count - 1].0) * 0.5
        } else {
            path[0].0
        };
        let pin = hinge + side * Vec3::X * unit * 0.07;
        let width = unit * gauge.max(0.055);
        let at = |x, y, z| point(side * x, y, z);
        let outer = ear.x.max(center + rx + 0.12);
        tube(
            sides,
            &mut frame,
            &[
                (hinge, width),
                (pin, width),
                (at(outer, 0.04, front * 0.44), width * 0.93),
                (at(outer, 0.10, ear.z + 0.36), width * 0.75),
                (at(outer - 0.08, 0.08, ear.z), width * 0.8),
                (at(outer - 0.22, -0.29, ear.z - 0.36), width),
                (at(outer - 0.25, -0.46, ear.z - 0.44), width * 0.64),
            ],
            Vec3::Y,
            false,
        );
        tube(
            sides,
            &mut trim,
            &[
                (pin - Vec3::Z * width, width * 1.15),
                (pin + Vec3::Z * width * 1.26, width * 1.15),
            ],
            Vec3::Y,
            false,
        );
    }
    let steps = if compact { 4 } else { 8 };
    let bridge: Vec<_> = (-steps..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let x = t * if f.id == "glasses_octagon" {
                0.42
            } else {
                0.365
            };
            (
                point(
                    x,
                    rise + 0.12 + 0.13 * (1. - t * t),
                    wrap(x) + 0.03 * (1. - t * t),
                ),
                unit * gauge.max(0.055) * 0.92,
            )
        })
        .collect();
    tube(
        sides,
        if matches!(f.id, "glasses_square" | "glasses_wing" | "glasses_rect") {
            &mut frame
        } else {
            &mut trim
        },
        &bridge,
        Vec3::Z,
        false,
    );
    Ok(vec![frame, trim])
}

// Forehead goggles sit above the hairstyle. Fit both lenses on a common
// tilted plane so a side part cannot push one lens ahead of the other.
pub(crate) fn goggles<'a>(
    meta: &Value,
    coords: &[[f32; 3]],
    hair: impl Iterator<Item = &'a NativePart>,
    skin: &[[f32; 3]],
    params: &Value,
) -> Result<[NativePart; 3], String> {
    let left = joint(meta, coords, "eye.L____head").ok_or("missing left eye")?;
    let right = joint(meta, coords, "eye.R____head").ok_or("missing right eye")?;
    let mid = (left + right) * 0.5;
    let u = (left.x - right.x).abs() * 0.5;
    if !u.is_finite() || u < 0.01 {
        return Err("Invalid eye spacing".into());
    }
    let local = |p: &[f32; 3]| (Vec3::from(*p) - mid) / u;
    let elevation = 2.81;
    let compact = params["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios"));
    let sides = if compact { 5 } else { 7 };
    let steps = if compact { 20 } else { 32 };
    // Fit a convex band around the hair at the height of the strap. The
    // head centre is behind the eye joints, especially on cartoon heads.
    let height = |z: f32| 2.02 + 0.25 * z;
    let mut planes: Vec<_> = (0..steps)
        .map(|i| {
            let (s, c) = (TAU * i as f32 / steps as f32).sin_cos();
            (s, c, 1.6_f32)
        })
        .collect();
    let mut forward = 0.6_f32;
    for q in skin
        .iter()
        .chain(hair.flat_map(|p| {
            // A high pony hangs outside the strap. Fit against the fixed
            // roots and lining, leaving the tail free to swing behind it.
            let tail = match p.material["studioFreeLocks"].as_array().map(Vec::as_slice) {
                Some([start, end]) if p.material["studioAccent"] != true
                    && (p.name.starts_with("hair:sculpt_fringe_")
                        || p.name.starts_with("hair:sculpt_pony_")) =>
                {
                    start.as_u64().zip(end.as_u64()).map(|(a, b)| a as usize..b as usize)
                }
                _ => None,
            };
            p.positions.iter().enumerate().filter_map(move |(i, point)| {
                (!tail.as_ref().is_some_and(|range| range.contains(&i))).then_some(point)
            })
        }))
        .map(local)
    {
        if (q.y - elevation).abs() < 0.87 && q.x.abs() < 2.14 {
            forward = forward.max(q.z + 0.59 * (q.y - elevation) + 0.115 * q.x * q.x);
        }
        if (q.y - height(q.z)).abs() < 0.49 {
            for (x, z, extent) in &mut planes {
                *extent = extent.max(*x * q.x + *z * (q.z + 1.35));
            }
        }
    }
    let depth = forward + 0.25;
    let dye = &params["garmentStyles"]["goggles"];
    let mut strap = mesh(
        "goggles_0".into(),
        dye["color"].as_str().unwrap_or("#42232a"),
        false,
    );
    let mut rim = mesh(
        "goggles_1".into(),
        dye["color2"].as_str().unwrap_or("#dbcec2"),
        true,
    );
    let mut glass = mesh(
        "goggles_2".into(),
        dye["lensColor"].as_str().unwrap_or("#452c35"),
        false,
    );
    glass.material["roughness"] = json!(0.12);
    let point = |x: f32, y: f32, z: f32| {
        mid + u * Vec3::new(x, elevation + y, depth - 0.59 * y - 0.115 * x * x + z)
    };
    let edge = |a: f32| {
        let (s, c) = a.sin_cos();
        // Round the corners and cut away the inner lower edge for the nose.
        let x = c.signum() * c.abs().powf(0.83);
        let y = s.signum() * s.abs().powf(0.79);
        (
            0.985 + 0.924 * x,
            0.565 * y - 0.085 * x + 0.34 * (-x).max(0.).powi(3),
        )
    };
    for side in [-1., 1.] {
        let lens = |a: f32, z: f32| {
            let (x, y) = edge(a);
            point(side * x, y, z)
        };
        // Leather eyecup and a fine inset metal lip share the strap and
        // hardware materials. All sections remain rigid on the head.
        for (part, z, r) in [(&mut strap, -0.094, 0.127), (&mut rim, 0.046, 0.064)] {
            let ring: Vec<_> = (0..steps)
                .map(|i| (lens(TAU * i as f32 / steps as f32, z), u * r))
                .collect();
            tube(sides, part, &ring, Vec3::Z, true);
        }
        let base = glass.positions.len() as u32;
        glass
            .positions
            .push(point(side * 0.985, 0., 0.149).to_array());
        glass.uvs.push([0.5; 2]);
        // Concentric rings give the tinted lens a domed reflection.
        let rings = if compact { 2 } else { 3 };
        for row in 1..=rings {
            let t = row as f32 / rings as f32;
            for i in 0..steps {
                let a = TAU * i as f32 / steps as f32;
                let (x, y) = edge(a);
                glass.positions.push(
                    point(
                        side * (0.985 + (x - 0.985) * t),
                        y * t,
                        0.149 - 0.12 * t * t,
                    )
                    .to_array(),
                );
                glass
                    .uvs
                    .push([0.5 + 0.5 * t * a.cos(), 0.5 + 0.5 * t * a.sin()]);
                let start = base + 1 + (row - 1) * steps;
                let (mut a, mut b) = (start + i, start + (i + 1) % steps);
                if side < 0. {
                    std::mem::swap(&mut a, &mut b);
                }
                if row == 1 {
                    glass.indices.extend([base, a, b]);
                } else {
                    glass
                        .indices
                        .extend([a - steps, a, b, a - steps, b, b - steps]);
                }
            }
        }
        let glint: Vec<_> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.;
                let a = 0.83 + 0.86 * t;
                let (x, y) = edge(a);
                (
                    point(side * (0.985 + (x - 0.985) * 0.71), y * 0.71, 0.107),
                    u * (0.008 + 0.018 * (1. - t)),
                )
            })
            .collect();
        tube(sides, &mut rim, &glint, Vec3::Z, false);
    }
    let (x, y) = edge(0.);
    let start = (point(x, y, -0.10) - mid) / u;
    let theta = start.x.atan2(start.z + 1.35);
    let band: Vec<_> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let (dx, dz) = (theta + (TAU - 2. * theta) * t).sin_cos();
            let radius = planes
                .iter()
                .map(|&(x, z, extent)| (extent + 0.15) / (x * dx + z * dz).max(0.001))
                .fold(f32::INFINITY, f32::min);
            let z = radius * dz - 1.35;
            let outside = Vec3::new(radius * dx, height(z), z);
            let anchor = Vec3::new(start.x.copysign(dx), start.y, start.z);
            let blend = (t.min(1. - t) * 21.).min(1.);
            (mid + u * anchor.lerp(outside, blend), u * 0.066)
        })
        .collect();
    sweep(sides, &mut strap, &band, Vec3::Y, false, 3.45);
    // Two sliding keepers wrap the strap at its temples. Orient their
    // cross sections in the same plane as the band, on either head size.
    let index = band.len() / 10;
    for index in [index, band.len() - 1 - index] {
        let (center, radius) = band[index];
        let along = (band[index + 1].0 - band[index - 1].0).normalize();
        let normal = along.cross(Vec3::Y).normalize();
        let across = along.cross(normal);
        let keeper: Vec<_> = (0..12)
            .map(|j| {
                let (s, c) = (TAU * j as f32 / 12.).sin_cos();
                (
                    center + radius * (normal * (1.12 * c) + across * (3.61 * s)),
                    0.027 * u,
                )
            })
            .collect();
        tube(5, &mut rim, &keeper, along, true);
    }
    tube(
        sides,
        &mut rim,
        &[
            (point(-0.15, 0.44, 0.04), 0.068 * u),
            (point(0., 0.50, 0.04), 0.070 * u),
            (point(0.15, 0.44, 0.04), 0.068 * u),
        ],
        Vec3::Z,
        false,
    );
    Ok([strap, rim, glass])
}
