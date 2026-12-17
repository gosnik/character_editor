//! Tied fabric in head space. The knot and loops ride the gathering point,
//! while the ends use the same spring and motion controls as the hair.
use super::*;

impl Head {
    // A flattened, closed section gives the folds a lit edge on either side.
    fn tape(&self, part: &mut NativePart, rows: u32, sample: impl Fn(f32) -> (Vec3, Vec3, Vec3)) {
        let first = part.positions.len() as u32;
        let n = self.sides;
        let rows = if n == 6 { rows * 2 / 3 } else { rows };
        for i in 0..=rows {
            let t = i as f32 / rows as f32;
            let (center, across, normal) = sample(t);
            for j in 0..n {
                let u = j as f32 / n as f32;
                let (s, c) = (u * TAU).sin_cos();
                vertex(
                    part,
                    self.world(center + c * across + s * normal),
                    [(2. * u - 1.).abs(), t],
                );
                if i > 0 {
                    let a = first + (i - 1) * n + j;
                    let b = first + (i - 1) * n + (j + 1) % n;
                    part.indices.extend([a, b, a + n, b, b + n, a + n]);
                }
            }
        }
        let end = first + rows * n;
        for j in 1..n - 1 {
            part.indices
                .extend([first, first + j + 1, first + j, end, end + j, end + j + 1]);
        }
    }

    pub(super) fn ribbon(&self, style: &str, p: &Value) -> NativePart {
        let mut part = NativePart {
            name: format!("hair:sculpt_{style}_4"),
            positions: vec![],
            indices: vec![],
            refs: vec![],
            ref_weights: vec![],
            uvs: vec![],
            rigid_joint: Some("Head".into()),
            skin_weight_source_topology: None,
            material: json!({"color":p["studioRibbonColor"].as_str().unwrap_or("#b63449"),
                "roughness":0.46, "alpha":"opaque","doubleSided":true,"studioAccent":true}),
        };
        let twin = matches!(style, "pigtails" | "plaits");
        let scarf = p["studioHairRibbon"] == "scarf";
        let size = 0.73 + 0.27 * self.width;
        let mut knots = Vec::new();
        for &side in if twin { &[-1., 1.][..] } else { &[1.][..] } {
            // The tied styles place their roots on different sides of the
            // skull. Face the decoration out of the hair, above low braids.
            let (root, outward, across) = match style {
                "braid" => (Vec3::new(0., 0.30, -1.085), -Vec3::Z, Vec3::X),
                "plaits" => (
                    Vec3::new(side * 0.81, -0.19, -0.63).normalize() * 1.12,
                    Vec3::new(side * 0.99, 0.12, -0.12),
                    Vec3::new(side * 0.12, 0., 0.99),
                ),
                "pigtails" => (
                    Vec3::new(side * 0.91, 0.38, -0.42).normalize() * 1.12,
                    Vec3::new(side * 0.50, 0.59, 0.62),
                    Vec3::new(side * 0.76, -0.65, 0.),
                ),
                "disco" => (
                    Vec3::new(0.65, 0.81, -0.23),
                    Vec3::new(0.08, 0.82, 0.76),
                    Vec3::new(0.94, -0.09, 0.),
                ),
                "sidepony" => (
                    Vec3::new(0.86, 0.46, -0.23) * 1.06,
                    Vec3::new(0.54, 0.68, 0.53),
                    Vec3::new(0.78, -0.62, 0.),
                ),
                "rope" => (
                    Vec3::new(0., 0.69, -0.73) * 1.19,
                    Vec3::new(0., 0.98, -0.16),
                    Vec3::X,
                ),
                _ => (
                    Vec3::new(0., 0.895, -0.94),
                    Vec3::new(0., 0.96, 0.28),
                    Vec3::X,
                ),
            };
            let normal = outward.normalize();
            let x = across.normalize();
            let mut y = normal.cross(x).normalize();
            if y.y < 0. {
                y = -y;
            }
            let scale = match style {
                "sidepony" | "plaits" => 0.74,
                "pigtails" | "disco" => 0.87,
                _ => 1.,
            };
            let center = root
                + normal
                    * match style {
                        "braid" | "pony" | "fringe" => 0.34 * size,
                        "plaits" => 0.32 * size,
                        "pigtails" | "sidepony" | "disco" => 0.39 * size,
                        _ => 0.30 * size,
                    };
            let point = |u: f32, v: f32, w: f32| center + scale * (x * u + y * v + normal * w);
            // Wrap the middle of both loops with a rounded knot which
            // extends into the root even when the wearer selects Sleek.
            self.tape(&mut part, 12, |t| {
                let width = 0.107 + 0.035 * (PI * t).sin();
                (
                    point(0., (t - 0.5) * 0.26, -0.035),
                    x * width * scale,
                    normal * scale * 0.154,
                )
            });
            if !scarf {
                for sign in [-1., 1.] {
                    self.tape(&mut part, 20, |t| {
                        let arc = (PI * t).sin();
                        let u = sign * (0.04 + 0.49 * arc);
                        let v = 0.135 * arc + 0.043 * sign * arc;
                        let w = 0.024 + 0.095 * (TAU * t).sin();
                        let width = 0.040 + 0.143 * arc;
                        let tangent = (x * sign * 0.49 * (PI * t).cos()
                            + normal * 0.19 * (TAU * t).cos())
                        .normalize();
                        (
                            point(u, v, w),
                            scale * width * (y + normal * (t - 0.5) * 0.42),
                            scale * 0.022 * tangent.cross(y),
                        )
                    });
                }
            }
            knots.push((center, x, y, normal, scale));
        }
        let start = part.positions.len();
        for (center, x, y, normal, scale) in knots {
            for sign in [-1., 1.] {
                self.tape(&mut part, 15, |t| {
                    let arc = (PI * t).sin();
                    let (u, v) = if scarf {
                        (0.49 * t + 0.13 * arc, (0.28 + sign * 0.11) * t + 0.06 * arc)
                    } else {
                        (0.29 * t + 0.085 * arc, -(0.45 + sign * 0.074) * t)
                    };
                    let c = center
                        + scale * (x * sign * (0.04 + u) + y * v + normal * (0.03 + 0.10 * arc));
                    let width = if scarf {
                        0.037 + 0.115 * arc
                    } else {
                        0.048 + 0.064 * t
                    };
                    let across = if scarf {
                        y - x * 0.45 * sign
                    } else {
                        x + y * sign * 0.56
                    };
                    (
                        c,
                        scale * width * (across + normal * (4. * t).sin() * 0.46),
                        scale * normal * 0.018,
                    )
                });
            }
        }
        // Curve the inner ends of the loops around the skull instead
        // of letting the wide ribbon pass through a temple or an ear.
        for v in &mut part.positions {
            let local = (Vec3::from(*v) - self.center) / self.scale;
            let radius = local.length();
            let clearance = if style == "plaits" { 1.26 } else { 1.16 };
            if radius < clearance {
                *v = (self.center + self.scale * local * (clearance / radius)).to_array();
            }
        }
        part.material["studioFreeLocks"] = json!([start, part.positions.len()]);
        part
    }
}
