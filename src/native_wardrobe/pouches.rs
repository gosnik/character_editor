//! Waist kits share the fitted belt. The bag, its hardware and the contents
//! are three rigid surfaces, independent of the number of stitched details.
mod alchemy;
use super::*;
use std::f32::consts::TAU;

const KITS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "pouch_seed",
        "Seed satchel",
        "#75412c",
        "#ffc561",
        "#76a64b",
    ),
    (
        "pouch_ledger",
        "Field journal",
        "#643721",
        "#efa64f",
        "#356463",
    ),
    (
        "pouch_baker",
        "Pastry purse",
        "#893744",
        "#ffce87",
        "#f8e8c6",
    ),
    (
        "pouch_tools",
        "Kitchen roll",
        "#54342b",
        "#d69753",
        "#c2cbd0",
    ),
    (
        "pouch_alchemy",
        "Alchemist belt",
        "#593324",
        "#edb657",
        "#39c9bc",
    ),
    (
        "pouch_compass",
        "Compass and map belt",
        "#593324",
        "#edb657",
        "#fff1c6",
    ),
    (
        "pouch_patrol",
        "Station belt",
        "#242321",
        "#c89b4b",
        "#e9e2cf",
    ),
];

pub fn supported(id: &str) -> bool {
    KITS.iter().any(|k| k.0 == id)
}
pub fn selected(params: &Value) -> Option<&str> {
    strings(params, "accessories")
        .filter(|s| *s == "belt" || supported(s))
        .last()
        .filter(|s| supported(s))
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
    for &(id, name, ..) in KITS {
        choices.push(json!({"id":id,"name":name}));
    }
    for &(id, label, color, color2, _) in KITS {
        schema["garments"].as_array_mut().unwrap().push(json!({"id":id,"label":label,"slot":"acc","patterns":["solid"],"color":color,"color2":color2}));
    }
}

fn part(id: &str, index: usize, color: &str) -> NativePart {
    NativePart {
        name: format!("{id}_{index}"),
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: Some("Hips".into()),
        skin_weight_source_topology: None,
        material: json!({"color":color,"roughness":if index==1 {0.38}else{0.71},"metallic":if index==1{0.38}else{0.},"alpha":"opaque","doubleSided":true}),
    }
}

#[derive(Clone, Copy)]
struct Frame {
    origin: Vec3,
    right: Vec3,
    front: Vec3,
    scale: f32,
    low: bool,
    pitch: f32,
    skirt: bool,
}
impl Frame {
    // Rounded rectangles lofted from back to front. The local X/Y axes
    // rotate together for tilted pencils, pages, leaves and utensils.
    fn shape(&self, m: &mut NativePart, at: [f32; 3], size: [f32; 3], angle: f32, round: bool) {
        let n = if self.low { 8 } else { 16 };
        let start = m.positions.len() as u32;
        let (s, c) = angle.sin_cos();
        let rings: &[(f32, f32)] = if self.low {
            &[(-1., 0.68), (0., 1.), (1., 0.82)]
        } else {
            &[
                (-1., 0.75),
                (-0.68, 0.96),
                (0., 1.),
                (0.68, 0.96),
                (1., 0.75),
            ]
        };
        let (sin, cos) = self.pitch.sin_cos();
        let axis = |q: f32| {
            if round {
                q
            } else {
                q.signum() * q.abs().powf(0.38)
            }
        };
        for (i, &(depth, r)) in rings.iter().enumerate() {
            for j in 0..n {
                let (a, b) = (TAU * (j as f32 + 0.5) / n as f32).sin_cos();
                let (u, v) = (axis(b) * size[0] * r * 0.5, axis(a) * size[1] * r * 0.5);
                let x = at[0] + c * u - s * v;
                let y = at[1] + s * u + c * v;
                let z = at[2] + size[2] * depth * 0.5;
                // The wider skirt sweeps up towards the base of a hanging
                // bag. Shorten the drop and lift it onto the waist strap.
                let (y, z) = if self.skirt {
                    (y * 0.80 + 0.12, z + 0.048)
                } else {
                    (y, z)
                };
                let pos = self.origin
                    + self.scale
                        * (self.right * x
                            + Vec3::Y * (y * cos + z * sin)
                            + self.front * (z * cos - y * sin));
                m.positions.push(pos.to_array());
                m.uvs.push([0.5 + b * 0.5, 0.5 + a * 0.5]);
                if i > 0 {
                    let base = start + (i as u32 - 1) * n;
                    let l = base + j;
                    let k = base + (j + 1) % n;
                    m.indices.extend([l, k, l + n, k, k + n, l + n]);
                }
            }
        }
        let end = start + (rings.len() as u32 - 1) * n;
        for j in 1..n - 1 {
            m.indices
                .extend([start, start + j + 1, start + j, end, end + j, end + j + 1]);
        }
    }
    fn kit(&self, id: &str, bag: &mut NativePart, trim: &mut NativePart, detail: &mut NativePart) {
        // Keep the hanger flat on the strap. Tilt the bag about the
        // hanger to follow the flare below the waist as the legs lift.
        let hanger = Self {
            pitch: 0.,
            skirt: false,
            ..*self
        };
        hanger.shape(bag, [0., 0., 0.22], [0.50, 0.36, 0.48], 0., false);
        // Only the rear ring is sewn to the strap. The rest moves with
        // the pelvis to avoid dragging the pocket into a lifting thigh.
        hanger.shape(trim, [0., 0.12, 0.43], [0.47, 0.058, 0.07], 0., false);

        let pad = |m: &mut NativePart, p, d, a| self.shape(m, p, d, a, false);
        let bead = |m: &mut NativePart, p, d, a| self.shape(m, p, d, a, true);
        let width = match id {
            "pouch_ledger" => 1.06,
            "pouch_tools" => 1.28,
            _ => 1.18,
        };
        pad(bag, [0., -0.49, 0.46], [width, 1.04, 0.49], 0.);
        pad(trim, [0., -0.85, 0.69], [width * 0.77, 0.036, 0.042], 0.);
        for side in [-1., 1.] {
            bead(
                trim,
                [side * width * 0.38, -0.18, 0.70],
                [0.096, 0.096, 0.06],
                0.,
            );
        }
        match id {
            "pouch_seed" => {
                // Two leaves on a narrow stalk over an ochre packet.
                pad(trim, [0., -0.31, 0.73], [0.72, 0.89, 0.065], -0.12);
                pad(detail, [0., -0.42, 0.78], [0.048, 0.43, 0.05], 0.12);
                for side in [-1., 1.] {
                    bead(
                        detail,
                        [side * 0.112, -0.27, 0.79],
                        [0.31, 0.16, 0.065],
                        side * 0.6,
                    );
                }
                pad(bag, [0., -0.036, 0.79], [0.61, 0.055, 0.038], -0.12);
            }
            "pouch_ledger" => {
                pad(detail, [-0.055, -0.25, 0.73], [0.80, 1.02, 0.14], 0.06);
                pad(trim, [-0.06, 0.16, 0.80], [0.61, 0.045, 0.046], 0.06);
                pad(bag, [0., -0.47, 0.82], [1.03, 0.28, 0.12], 0.);
                bead(trim, [0., -0.47, 0.905], [0.14, 0.14, 0.055], 0.);
                pad(trim, [0.415, -0.17, 0.75], [0.09, 0.91, 0.09], -0.08);
            }
            "pouch_baker" => {
                pad(bag, [0., -0.29, 0.72], [1.21, 0.52, 0.18], 0.);
                pad(trim, [0., -0.58, 0.81], [0.29, 0.37, 0.08], 0.);
                bead(detail, [0., -0.59, 0.86], [0.15, 0.15, 0.07], 0.);
                for i in -2..=2 {
                    bead(
                        detail,
                        [i as f32 * 0.19, -0.385, 0.816],
                        [0.198, 0.198, 0.056],
                        0.,
                    );
                }
                pad(detail, [0., -0.235, 0.82], [0.96, 0.15, 0.06], 0.);
            }
            _ => {
                // Spoon, narrow spatula and fork ride in three leather loops.
                for i in -1..=1 {
                    let x = i as f32 * 0.36;
                    pad(trim, [x, -0.38, 0.76], [0.09, 0.82, 0.085], 0.);
                    if i < 0 {
                        bead(detail, [x, 0.105, 0.76], [0.28, 0.405, 0.09], 0.);
                    } else if i == 0 {
                        pad(detail, [x, 0.085, 0.76], [0.23, 0.355, 0.07], 0.);
                    } else {
                        pad(detail, [x, -0.018, 0.76], [0.24, 0.15, 0.07], 0.);
                        for t in [-0.092, 0., 0.092] {
                            pad(detail, [x + t, 0.125, 0.76], [0.054, 0.26, 0.058], 0.);
                        }
                    }
                    pad(bag, [x, -0.44, 0.82], [0.29, 0.28, 0.14], 0.);
                    bead(trim, [x, -0.45, 0.915], [0.064, 0.064, 0.04], 0.);
                }
            }
        }
    }

    // Keep both hangers first in their respective halves of the leather
    // mesh. The dial, map folds and fasteners share the two accent draws.
    fn expedition(&self, leather: &mut NativePart, brass: &mut NativePart, paper: &mut NativePart, compass: bool) {
        let hanger = Self { pitch: 0., skirt: false, ..*self };
        hanger.shape(leather, [0., 0., 0.22], [0.42, 0.36, 0.46], 0., false);
        let pad = |m: &mut NativePart, p, d, a| self.shape(m, p, d, a, false);
        let disk = |m: &mut NativePart, p, d| self.shape(m, p, d, 0., true);
        if compass {
            // Swivel, crown and stepped bezel with a pale enamel face.
            pad(leather, [0., -0.16, 0.44], [0.23, 0.58, 0.18], 0.);
            disk(brass, [0., 0.025, 0.51], [0.13, 0.13, 0.08]);
            pad(brass, [0., -0.23, 0.54], [0.32, 0.18, 0.20], 0.);
            disk(brass, [0., -0.70, 0.57], [1.10, 1.10, 0.32]);
            disk(paper, [0., -0.70, 0.72], [0.93, 0.93, 0.075]);
            let ticks = if self.low { 4 } else { 12 };
            for i in 0..ticks {
                let a = TAU * i as f32 / ticks as f32;
                let major = i % (ticks / 4) == 0;
                pad(brass, [-0.35 * a.sin(), -0.70 + 0.35 * a.cos(), 0.758],
                    [0.047, if major { 0.15 } else { 0.07 }, 0.036], a);
            }
            pad(leather, [0., -0.70, 0.78], [0.095, 0.69, 0.05], -0.56);
            disk(brass, [0., -0.70, 0.82], [0.15, 0.15, 0.055]);
        } else {
            // Folded chart, flapped case and twin brass corner studs.
            pad(leather, [0., -0.47, 0.49], [1.02, 0.94, 0.43], 0.);
            for i in -1..=1 {
                let t = i as f32;
                pad(paper, [0.22*t, -0.07 - 0.04*t.abs(), 0.63], [0.29, 0.56, 0.12], -0.10*t);
            }
            pad(leather, [0., -0.32, 0.71], [1.04, 0.41, 0.16], 0.);
            pad(brass, [0., -0.47, 0.79], [0.22, 0.30, 0.073], 0.);
            for x in [-0.37, 0.37] {
                disk(brass, [x, -0.78, 0.69], [0.11, 0.11, 0.065]);
            }
        }
    }


    /// One half of the station belt. Both halves are appended to the same
    /// three surfaces; only each case's rear hanger is belt-skinned.
    fn patrol(
        &self,
        bag: &mut NativePart,
        trim: &mut NativePart,
        detail: &mut NativePart,
        notebook: bool,
    ) {
        let hanger = Self {
            pitch: 0.,
            skirt: false,
            ..*self
        };
        hanger.shape(bag, [0., 0., 0.22], [0.48, 0.34, 0.46], 0., false);
        let pad = |m: &mut NativePart, p, d, a| self.shape(m, p, d, a, false);
        let bead = |m: &mut NativePart, p, d, a| self.shape(m, p, d, a, true);

        // A pair of compact black leather utility cases. The slightly raised
        // flap and four brass rivets make the silhouette read at thumbnail
        // scale.
        pad(bag, [0., -0.46, 0.50], [0.82, 0.84, 0.46], 0.);
        pad(bag, [0., -0.20, 0.72], [0.72, 0.12, 0.13], 0.);
        pad(trim, [0., -0.62, 0.73], [0.70, 0.042, 0.050], 0.);
        for x in [-0.27, 0.27] {
            bead(trim, [x, -0.655, 0.72], [0.082, 0.082, 0.052], 0.);
            bead(trim, [x, -0.20, 0.72], [0.064, 0.064, 0.045], 0.);
        }
        // The right-hand case carries the pale incident notebook, peeking
        // above the flap so it stays distinct from the brass hardware.
        if notebook {
            pad(detail, [0.04, 0.04, 0.70], [0.47, 0.58, 0.075], 0.035);
            pad(trim, [0.04, -0.20, 0.76], [0.50, 0.035, 0.040], 0.035);
        }
    }
}

pub(crate) fn attach(parts: &mut Vec<NativePart>, params: &Value) {
    let Some((id, _, main, accent, contents)) =
        selected(params).and_then(|id| KITS.iter().copied().find(|k| k.0 == id))
    else {
        return;
    };
    let style = &params["garmentStyles"][id];
    let main = style["color"].as_str().unwrap_or(main);
    let accent = style["color2"].as_str().unwrap_or(accent);
    let over_coat = id == "pouch_alchemy" && parts.iter().any(|p| p.name == "guild_coat_0");
    if over_coat {
        alchemy::over_coat(parts);
    }
    let skirt = parts.iter().any(|p| p.name.ends_with("_skirt_0"));
    let Some(belt) = parts
        .iter_mut()
        .find(|p| p.name == "belt_0" && !p.positions.is_empty())
    else {
        return;
    };
    belt.material["color"] = json!(main);
    let (lo, hi) = belt.positions.iter().map(|&p| Vec3::from(p)).fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(a, b), p| (a.min(p), b.max(p)),
    );
    let mid = (lo + hi) * 0.5;
    // Use the actual strap surface, including the different corner profiles
    // of tucked shirts, dresses and waistcoats. Avoid jumping between rings.
    let scale = ((hi.x - lo.x) / 4.6).clamp(0.72, 1.16);
    let anchor_at = |side: f32| {
        let front = Vec3::new(side * 0.65, 0., 0.76).normalize();
        let offset = side * (hi.x - lo.x) * 0.337;
        belt.positions
            .iter()
            .copied()
            .map(Vec3::from)
            .enumerate()
            .filter(|(_, p)| p.z > mid.z)
            .min_by(|(_, a), (_, b)| {
                let cost = |p: &Vec3| {
                    (p.x - mid.x - offset).abs() + (p.y - mid.y).abs() - 0.4 * front.dot(*p - mid)
                };
                cost(a).total_cmp(&cost(b))
            })
            .map(|(index, origin)| (origin, (belt.refs[index], belt.ref_weights[index])))
    };
    let low = params["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios"));
    let mut bag = part(id, 0, main);
    let mut trim = part(id, 1, accent);
    let mut detail = part(id, 2, contents);
    if id == "pouch_alchemy" {
        detail.material["color"] = json!(style["trimColor"].as_str().unwrap_or(contents));
        detail.material["roughness"] = json!(0.19);
    }
    let sides: &[f32] = match id {
        "pouch_patrol" | "pouch_compass" | "pouch_alchemy" => &[-1., 1.],
        "pouch_seed" | "pouch_baker" => &[1.],
        _ => &[-1.],
    };
    let mut hangers = Vec::with_capacity(sides.len());
    for &side in sides {
        let Some((origin, anchor)) = anchor_at(side) else {
            return;
        };
        let front = Vec3::new(side * 0.65, 0., 0.76).normalize();
        let frame = Frame {
            skirt,
            pitch: if skirt { 0.54 } else { 0.34 },
            origin: origin + front * (0.012 * scale),
            right: Vec3::Y.cross(front),
            front,
            scale,
            low,
        };
        // Each case begins with the rear ring of its own hanger.
        hangers.push([bag.positions.len(), if low { 8 } else { 16 }]);
        if id == "pouch_alchemy" {
            frame.alchemy(&mut bag, &mut trim, &mut detail, side > 0.);
        } else if id == "pouch_compass" {
            frame.expedition(&mut bag, &mut trim, &mut detail, side > 0.);
        } else if id == "pouch_patrol" {
            frame.patrol(&mut bag, &mut trim, &mut detail, side > 0.);
        } else {
            frame.kit(id, &mut bag, &mut trim, &mut detail);
        }
        bag.refs.resize(bag.positions.len(), anchor.0);
        bag.ref_weights.resize(bag.positions.len(), anchor.1);
    }
    bag.material["strapVertices"] = json!(hangers);
    if let Some(buckle) = parts.iter_mut().find(|p| p.name == "belt_1") {
        buckle.material["color"] = json!(accent);
    }
    parts.extend([bag, trim, detail]);
}
