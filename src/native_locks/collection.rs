//! Additional cuts in skull coordinates. All use the same cap and tint meshes.
use super::*;

impl Head {
    pub(super) fn bangs(&self, parts: &mut [NativePart]) {
        for i in 0..11 {
            let a = (i as f32 - 5.) * 0.155;
            // Group the ends into unequal sweeps over the brow arch.
            // Turn them back into the forehead so the flat closing faces
            // stay under the hair, including at mobile tessellation.
            let group = 8.2 * a + 0.65;
            let reach = 0.763 + 0.075 * a * a + 0.032 * group.cos()
                + 0.012 * (3.7 * a - 0.3).sin();
            self.lock(&mut parts[1 + i % 3], 18, |t| {
                let tip = ((t - 0.80) * 5.).clamp(0., 1.);
                let sweep = 0.32 * (1. - t) + 0.047 * group.sin() * t.powi(3);
                let point = scalp(a - sweep, 0.36 + t * reach - 0.048 * tip.powi(3));
                let roll = self.width * 0.098 * (PI * t).sin() - 0.084 * tip * tip;
                (point * (1. + roll), 0.132 * (1. - 0.86 * tip * tip))
            });
        }
    }

    pub(super) fn gathered(&self, parts: &mut [NativePart], style: &str, target: Vec3, size: f32) {
        if style == "woven" {
            // Three plaited ropes wind in a closed ring around a tucked centre.
            let up = target.cross(Vec3::X);
            for i in 0..3 {
                self.lock(&mut parts[1 + i], 96, |t| {
                    let a = TAU * t;
                    let phase = 4. * a + TAU * i as f32 / 3.;
                    let radial = Vec3::X * a.cos() + up * a.sin();
                    let r = 0.36 + 0.131 * phase.cos();
                    (
                        target * (1.39 + 0.098 * (phase * 2.).sin() * size) + radial * r * size,
                        0.128 * size,
                    )
                });
            }
            self.lock(&mut parts[2], 42, |t| {
                let a = TAU * 2. * t;
                (
                    target * (1.12 + 0.38 * t)
                        + (Vec3::X * a.cos() + up * a.sin()) * (0.22 - 0.2 * t) * size,
                    0.153 * size,
                )
            });
            return;
        }
        let starts = std::array::from_fn(|i| parts[i + 1].positions.len());
        let braided = style == "plaits";
        let count = if braided { 3 } else { 7 };
        for side in [-1., 1.] {
            let tie = Vec3::new(side * target.x, target.y, target.z) * 1.12;
            for i in 0..count {
                let phase = i as f32 * TAU / count as f32;
                self.lock(&mut parts[1 + i % 3], if braided { 44 } else { 24 }, |t| {
                    let arc = (PI * t).sin();
                    let (x, y, z, r) = if braided {
                        let a = phase + TAU * 2.45 * t;
                        let w = size * (1. - 0.52 * t);
                        (
                            0.19 * arc + 0.18 * t + 0.155 * w * a.cos(),
                            -1.19 * t,
                            0.46 * t * t + 0.082 * w * (2. * a).sin(),
                            0.136 * w * (1. - 0.91 * t.powi(12)),
                        )
                    } else {
                        let spread = (0.09 + 0.126 * arc) * size;
                        (
                            0.36 * t + 0.33 * arc + spread * (phase + 2. * t).cos(),
                            0.23 * arc - (1.21 + 0.1 * phase.cos()) * t * t,
                            -0.36 * t + spread * (phase + 2. * t).sin(),
                            0.139 * size * (1. - 0.97 * t.powi(5)),
                        )
                    };
                    (tie + Vec3::new(side * x, y, z), r)
                });
            }
        }
        mark_free(parts, &starts);
    }

    pub(super) fn coils(&self, parts: &mut [NativePart], halo: bool) {
        // Golden-angle distribution keeps the crown as dense as the perimeter.
        let count = if halo { 86 } else { 40 };
        for i in 0..count {
            let a = i as f32 * 2.399963;
            let u = (i as f32 + 0.5) / count as f32;
            let edge = if halo {
                // Lift the roots around the outer brow. The free ends
                // still fan outward with the player's volume setting.
                let arch = (1. - ((a.cos() - 0.61) / 0.43).powi(2)).max(0.);
                limit(a) - 0.08 - 0.29 * arch
            } else {
                0.97 - 0.2 * a.cos()
            };
            let theta = (1. - u * (1. - edge.cos())).acos();
            let n = scalp(a, theta).normalize();
            let across = Vec3::new(a.cos(), 0., -a.sin());
            let up = n.cross(across);
            let lift = if halo { 0.43 } else { 0.34 };
            let size = 0.76 + 0.24 * self.width;
            self.lock(&mut parts[1 + i % 3], 20, |t| {
                let phase = a + TAU * 1.43 * t;
                let r = if halo { 0.149 } else { 0.116 };
                let offset = (across * phase.cos() + up * phase.sin()) * r * size;
                let h = 0.96 + (lift * self.width + 0.06 * a.sin()) * (t * 2.16).sin();
                let mut point = n * h + offset;
                if halo && self.width > 1. {
                    // Fan the outer curls sideways without spreading the roots.
                    let fullness = (self.width - 1.) * (t * 2.16).sin();
                    point.x *= 1. + 0.63 * fullness;
                    point.y *= 1. - 0.18 * fullness;
                }
                (point, size * (r + 0.032) * (1. - 0.83 * t.powi(6)))
            });
        }
    }

    pub(super) fn finger_waves(&self, parts: &mut [NativePart]) {
        for side in [-1., 1.] {
            for i in 0..14 {
                let u = i as f32 / 13.;
                self.lock(&mut parts[1 + i % 3], 32, |t| {
                    let wave = (TAU * 2.05 * t + 1.3 * u).sin();
                    let a = side * (1.17 + 1.98 * u + 0.113 * wave) - 0.22 * (1. - t);
                    let theta = 0.11 + (1.83 + 0.45 * u) * t;
                    let mut p = scalp(a, theta);
                    p *= 1. + (0.058 + 0.047 * wave) * self.width;
                    p.x += side * 0.12 * t * t;
                    (p, 0.14 * (1. - 0.65 * t.powi(9)))
                });
            }
        }
        for i in 0..5 {
            let u = i as f32 / 4.;
            self.lock(&mut parts[1 + i % 3], 26, |t| {
                let theta = 1.005 - 0.615 * u + 0.092 * (TAU * 1.2 * t).sin()
                    - self.brow_lift * (1. - u).powi(3);
                (
                    scalp(-1.01 + 2.11 * t, theta) * 1.045,
                    0.133 * (1. - 0.76 * t.powi(6)),
                )
            });
        }
    }

    pub(super) fn layered(&self, parts: &mut [NativePart], style: &str) {
        let feather = style == "feather";
        let curtains = matches!(style, "curtains" | "mane");
        let mut starts = [0; 3];
        for i in 0..26 {
            if style == "curtains" && i == 2 {
                // Pin the two temple guards beside the eyebrows.
                starts = std::array::from_fn(|j| parts[j + 1].positions.len());
            }
            let side = if i % 2 == 0 { 1. } else { -1. };
            let u = (i / 2) as f32 / 12.;
            let a = 0.74 + 2.4 * u;
            let phase = i as f32 * 2.39;
            // Trim the two front sections of Spikes clear of a lifted brow.
            let fringe = match style {
                "spikes" => 0.24 * (1. - u * 6.).max(0.),
                "pomp" => 0.17 * (1. - u * 5.).max(0.),
                _ => 0.,
            };
            let edge = limit(a) + 0.1 * phase.sin() - fringe;
            self.lock(&mut parts[1 + i % 3], 24, |t| {
                let arch = (PI * t).sin();
                let spread = if feather { 0.64 } else { 0.34 };
                let theta = (edge + if feather { 0.33 } else { 0. }) * t;
                let mut p = scalp(side * (a - spread * (1. - t)), theta);
                p *= 1. + self.width * (0.11 * arch + 0.037 * phase.sin());
                if feather {
                    p.z -= 0.44 * t.powi(4);
                    p.x += side * 0.18 * t * t;
                    p.y -= 0.31 * t * t;
                } else if curtains {
                    p.x += side * 0.12 * arch;
                    p.y -= 0.21 * t * t;
                }
                (p, 0.155 * (1. - 0.96 * t.powi(5)))
            });
        }
        if style == "curtains" {
            // Only the lower side and back layers swing. The parted fringe
            // added below must stay fixed against the brow and hairline.
            mark_free(parts, &starts);
        }
        match style {
            "pomp" => {
                // Sweep the hair up and back through a rounded front roll.
                for i in 0..11 {
                    let x = (i as f32 - 5.) / 5.;
                    self.lock(&mut parts[1 + i % 3], 28, |t| {
                        let a = -0.26 + 2.69 * t;
                        let y = 0.64 + (0.87 - 0.33 * x * x) * self.width.sqrt() * a.sin();
                        let z = 0.32 + (0.71 - 0.25 * x * x) * a.cos()
                            - 0.27 * t
                            - 0.34 * (1. - t).powi(14);
                        (
                            Vec3::new(
                                0.79 * x * (1. - 0.32 * (1. - t).powi(12)) + 0.14 * (PI * t).sin(),
                                y,
                                z,
                            ),
                            0.191 * (1. - 0.95 * t.powi(4)),
                        )
                    });
                }
            }
            "spikes" => {
                for i in 0..29 {
                    let a = i as f32 * 2.399963;
                    let n = scalp(a, 0.95 * ((i + 1) as f32 / 29.).sqrt());
                    self.lock(&mut parts[1 + i % 3], 14, |t| {
                        let length = 0.41 + 0.19 * (a * 3.).sin();
                        let point = n * (0.9 + length * t * self.width)
                            + Vec3::new(0.17 * t * t, 0.18 * t, -0.16 * t * t);
                        (point, 0.215 * (1. - 0.987 * t.powf(1.4)))
                    });
                }
            }
            "pixie" => {
                for i in 0..11 {
                    let u = i as f32 / 10.;
                    self.lock(&mut parts[1 + i % 3], 20, |t| {
                        let a = -0.84 + 1.32 * u + 0.56 * t;
                        // Graduate the swept tips above the outer brow arch.
                        let lift = 0.17 * (1. - ((u - 0.76) / 0.25).powi(2)).max(0.);
                        let theta = 0.22 + t * (0.82 + 0.37 * u + 0.13 * (18. * u).sin() - lift);
                        (
                            scalp(a, theta) * (1. + 0.127 * self.width * (PI * t).sin()),
                            0.152 * (1. - 0.986 * t.powi(3)),
                        )
                    });
                }
            }
            _ => {
                for side in [-1., 1.] {
                    for i in 0..7 {
                        let u = i as f32 / 6.;
                        self.lock(&mut parts[1 + i % 3], 24, |t| {
                            let arch = (PI * t).sin();
                            let a = side * (0.07 + 0.98 * t.powf(1.24) + 0.57 * u * t);
                            // Follow the lifted outer brow with the lowest bank.
                            // Leave the part, crown and free ends where they were.
                            let brow = if style == "curtains" {
                                let arch = (1. - ((t - 0.39) / 0.30).powi(2)).max(0.);
                                self.brow_lift * arch * (1. - u).powi(2)
                                    * (1.47 - self.width).max(0.)
                            } else { 0. };
                            let theta = 0.82 - 0.78 * u + (0.85 + 0.78 * u) * t - brow;
                            let mut p =
                                scalp(a, theta) * (1. + self.width * (0.16 + 0.09 * u) * arch);
                            if feather {
                                p.z -= 0.58 * t * t;
                                p.y += 0.21 * arch;
                            } else {
                                // Turn the parted fringe back into the cheek locks.
                                // Keep the longer Mane layers on their wider arc.
                                let flare = if style == "curtains" {
                                    // Comb the bulky ends in towards the ear below
                                    // the ribbon, clear of the outer brow.
                                    let turn = ((t - 0.34) / 0.36).clamp(0., 1.);
                                    let outer = (1. - ((t - 0.52) / 0.22).powi(2)).max(0.);
                                    let arch = self.brow_lift * outer * (1. - u).powi(2)
                                        * (1. - self.width).max(0.);
                                    0.22 - 0.12 * turn * turn * (3. - 2. * turn) + arch
                                } else { 0.39 };
                                p.x += side * (flare * arch + 0.02 * t);
                                p.y -= 0.11 * t;
                            }
                            (p, 0.166 * (1. - 0.964 * t.powi(4)))
                        });
                    }
                }
            }
        }
    }
}

impl Head {
    /// Gather the swept sides into overlapping loops. The binding and
    /// crown stay pinned, with just the six temple ringlets free to move.
    pub(super) fn curly_updo(&self, parts: &mut [NativePart]) {
        let size = 0.76 + 0.24 * self.width;
        let axis = Vec3::new(0.06, 0.94, -0.34).normalize();
        let across = axis.cross(Vec3::Z).normalize();
        let front = across.cross(axis);
        let radial = |a: f32| across * a.cos() + front * a.sin();
        for i in 0..24 {
            let a = TAU * i as f32 / 24.;
            let phase = i as f32 * 2.4;
            let root = limit(a) - 0.17 * a.cos().max(0.) - 0.13 * a.sin().powi(4);
            self.lock(&mut parts[1 + i % 3], 24, |t| {
                let arc = (PI * t).sin();
                let curl = (16. * t + phase).sin();
                let angle = a + 0.47 * t + 0.073 * curl * arc;
                let dir = scalp(angle, root * (1. - t)) + axis * t;
                let p = dir.normalize() * (0.88 + 0.22 * t + (0.088 + 0.047 * curl) * arc);
                (p, size * (0.118 + 0.026 * curl + 0.035 * arc))
            });
        }
        // Wind the base braid into the same seat at every volume.
        for i in 0..3 {
            self.lock(&mut parts[1 + i], 72, |t| {
                let a = TAU * t;
                let phase = 5. * a + TAU * i as f32 / 3.;
                let p = axis * (1.075 + 0.066 * phase.cos())
                    + radial(a) * (0.40 + 0.043 * (2. * phase).sin()) * size;
                (p, 0.081 * size)
            });
        }
        // Stagger two tiers of turned curls, with the ends tucked back
        // into the centre. Vary each turn so the silhouette stays uneven.
        for i in 0..17 {
            let a = i as f32 * 2.39996;
            let inner = i >= 11;
            let spread = if inner { 0.17 } else { 0.42 };
            let height = if inner { 0.50 } else { 0.34 };
            self.lock(&mut parts[1 + i % 3], 28, |t| {
                let wave = TAU * 1.25 * t + a;
                let arch = (PI * t).sin();
                let angle = a + 1.01 * t + 0.25 * wave.cos();
                let radius = (0.12 + spread * arch + 0.07 * wave.sin()) * size;
                let rise = (height + 0.063 * (a * 3.).sin()) * size * arch;
                let p = axis * (0.99 + rise + 0.14 * t) + radial(angle) * radius;
                (p, (0.112 + 0.024 * wave.cos()) * size * (1. - 0.64 * t.powi(6)))
            });
        }
        // Small rolls break up the hairline between the two banks.
        for i in 0..9 {
            let u = i as f32 / 8.;
            self.lock(&mut parts[1 + i % 3], 18, |t| {
                let a = -1.08 + 1.93 * u + 0.26 * t;
                let arch = (PI * t).sin();
                let theta = 0.69 + 0.25 * arch + 0.065 * (17. * u + TAU * t).cos();
                let p = scalp(a, theta) * (0.95 + 0.113 * arch);
                (p, 0.102 * size * (1. - 0.83 * t.powi(4)))
            });
        }
        let starts = std::array::from_fn(|i| parts[i + 1].positions.len());
        for side in [-1., 1.] {
            for i in 0..3 {
                let u = i as f32 / 2.;
                self.lock(&mut parts[1 + i], 40, |t| {
                    let wave = TAU * (2.6 + u) * t + 2.1 * u + side;
                    let a = side * (0.88 + 0.42 * u + 0.27 * (PI * t).sin() + 0.14 * t);
                    let theta = 0.71 + (1.54 - 0.38 * u + 0.08 * side) * t;
                    let mut p = scalp(a, theta) * (1. - 0.16 * (1. - t).powi(12));
                    p.x += side * (0.085 + 0.065 * wave.cos() + 0.105 * t.powi(3));
                    p.z += 0.077 + 0.073 * wave.sin();
                    let r = (0.062 - 0.032 * t + 0.009 * wave.sin()) * size;
                    (p, r * (1. - 0.94 * t.powi(8)))
                });
            }
        }
        mark_free(parts, &starts);
    }
}

impl Head {
    /// A swept, off-centre part with turned cheek pieces. Leave the face
    /// framing fixed and give only the short pony a spring at the binding.
    pub(super) fn scout_pony(&self, parts: &mut [NativePart]) {
        let size = 0.80 + 0.20 * self.width;
        let tie = Vec3::new(-0.13, 0.94, -0.83);
        self.comb(parts, tie.normalize(), false, true);
        for side in [-1., 1.] {
            for i in 0..6 {
                let u = i as f32 / 5.;
                self.lock(&mut parts[1 + i % 3], 28, |t| {
                    let arc = (PI * t).sin();
                    let yaw = 0.18 * (1. - t) + side * (1.25 + 0.46 * u) * t;
                    let root = 0.78 - 0.53 * u;
                    let theta = root + (1.59 - root) * t - 0.13 * arc
                        + 0.085 * side * (TAU * t).sin();
                    let mut p = scalp(yaw, theta) * (0.94 + 0.23 * arc * size);
                    p.x += side * (0.13 + 0.14 * u) * t.powi(4);
                    p.y += (0.21 + 0.12 * u) * t.powi(7);
                    (p, 0.138 * size * (1. - 0.966 * t.powi(3)))
                });
            }
            for i in 0..3 {
                let u = i as f32 / 2.;
                self.lock(&mut parts[1 + i], 26, |t| {
                    let yaw = side * (0.89 + 0.24 * u + 0.26 * (PI * t).sin());
                    let mut p = scalp(yaw, 0.92 + (1.38 - 0.31 * u + 0.06 * side) * t);
                    p.x += side * (0.065 + 0.071 * (TAU * t).sin() + 0.115 * t.powi(5));
                    p.z += 0.095 * t;
                    (p, (0.105 - 0.026 * u) * size * (1. - 0.964 * t.powi(3)))
                });
            }
        }
        let cross = Vec3::new(0., 0.78, 0.63);
        self.lock(&mut parts[0], 36, |t| {
            let (sn, cs) = (TAU * 2. * t).sin_cos();
            (tie + (Vec3::X * cs + cross * sn) * 0.21 * size
                + Vec3::X.cross(cross) * (t - 0.5) * 0.15, 0.063 * size)
        });
        let starts = std::array::from_fn(|i| parts[i + 1].positions.len());
        for i in 0..12 {
            let a = i as f32 * TAU / 12.;
            self.lock(&mut parts[1 + i % 3], 32, |t| {
                let arc = (PI * t).sin();
                // Start narrow inside the tie, fan out after the binding,
                // then flick the tips back at different heights.
                let spread = (0.092 + 0.18 * arc * arc + 0.095 * t) * size;
                let wave = a + 1.65 * t;
                let bend = (3. * a + 0.6).sin();
                let flick = t.powi(5);
                let mut p = tie + Vec3::new(
                    -0.29 * arc - 0.57 * t - 0.12 * bend * flick,
                    0.315 * arc - (0.79 + 0.17 * bend) * t * t + 0.23 * flick,
                    0.09 - 0.59 * t - 0.19 * arc - (0.27 + 0.13 * a.cos()) * flick,
                );
                // Bury the cut ends under the gathered roots. The outer coil
                // alone leaves a ring of bright end caps visible in profile.
                p -= tie * (0.24 * (1. - t).powi(11));
                let turn = cross.lerp(Vec3::NEG_Z, t);
                p += spread * (Vec3::X * wave.cos() + turn * wave.sin());
                (p, (0.087 + 0.073 * arc) * size * (1. - 0.954 * t.powi(4)))
            });
        }
        mark_free(parts, &starts);
    }
}

impl Head {
    /// A deep side part over broad S waves. The turns widen towards the
    /// jaw before curling in at the hem. Keep the part pinned on head turns.
    pub(super) fn barrel_curls(&self, parts: &mut [NativePart], tuck: bool) {
        let size = 0.70 + 0.30 * self.width;
        for i in 0..36 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let outer = (i / 18) as f32;
            let u = ((i / 2 % 9) as f32 + 0.32 * outer) / 8.45;
            let phase = i as f32 * 2.39996;
            let a = side * (1.05 + 2.09 * u);
            let back = ((u - 0.24) / 0.32).clamp(0., 1.);
            // The inner tier swings across the collar when the head turns.
            // Graduate above the shoulder, keeping the outer hem intact.
            let shoulder = (1. - ((u - 0.44) / 0.33).powi(2)).max(0.);
            let trim = 0.135 * (1. - u).powi(5) + 0.235 * shoulder;
            let length = 1.02 + 0.31 * back - 0.13 * outer + 0.105 * phase.sin()
                - (1. - outer) * trim;
            let flare = 0.43 + 0.15 * outer + 0.048 * phase.cos();
            self.lock(&mut parts[1 + i % 3], 44, |t| {
                let arc = (PI * t).min(PI / 2.);
                let drop = (2. * t - 1.).max(0.);
                let gather = ((t - 0.26) / 0.38).clamp(0., 1.);
                let turn = if tuck { 0.70 * (1. - u).powi(2) } else { 0. };
                let angle = a + side * turn * gather * gather * (3. - 2. * gather);
                let (sn, cs) = angle.sin_cos();
                // Alternate the pitch so neighbouring tips separate into ringlets.
                let spring = t - 0.025 * t.powi(9);
                let wave = phase + side * (if i % 4 < 2 { 1. } else { -1. }) * TAU * (1.19 * spring
                    + (3.19 + 0.43 * phase.cos()) * spring * spring);
                let radius = (0.115 + 0.068 * outer + 0.032 * (phase + 9. * t).cos())
                    * size * arc.sin().powi(3);
                let reach = flare * (0.61 * arc.sin() + 0.42 * drop)
                    + 0.14 * (PI * drop).sin();
                // Let the inner tier clear the ear and occiput before the
                // spring starts. Fade this extra room out near the tips.
                let ear = (1. - ((t - 0.54) / 0.27).powi(2)).max(0.);
                // The inward half-turn of a large outer curl can pass
                // inside the small curls. Ease it out beside the pinna
                // without lifting the part or inflating the silhouette.
                let inward = ((1. - wave.cos()) * 0.5).powi(2);
                let clearance = (0.21 - 0.18 * outer
                    + 0.15 * outer * inward * sn.powi(4)) * ear;
                let spread = arc.sin() * (1. + size * reach) + clearance + radius * wave.cos();
                let mut p = Vec3::new(sn * spread, 0., cs * spread)
                    + Vec3::new(cs, 0., -sn) * (radius * wave.sin());
                p.x += 0.33 * (1. - arc.sin()).powi(2);
                p.y = arc.cos() * (0.945 + 0.065 * outer + 0.09 * arc.sin())
                    - length * drop + 0.068 * wave.sin() * arc.sin();
                let r = (0.155 - 0.060 * outer + 0.021 * phase.cos()) * size;
                // Narrow the curl in the last turn, then roll the tip inward.
                let tip = ((t - 0.80) / 0.20).clamp(0., 1.);
                let roll = 0.075 * outer * tip * tip;
                p.y += (0.17 - 0.045 * outer) * tip * tip;
                p.x -= sn * roll;
                p.z -= cs * roll;
                (p, r * (1. - 0.85 * t.powi(9)))
            });
        }
        mark_free(parts, &[0; 3]);
        // Lift the longer bank out of the part, then sweep it across the
        // forehead. The short bank curls back over the opposite temple.
        for i in 0..9 {
            let long = i < 5;
            let u = if long { i as f32 / 4. } else { (i - 5) as f32 / 3. };
            self.lock(&mut parts[1 + i % 3], 36, |t| {
                let arc = (PI * t).sin();
                let phase = TAU * (2.4 * t + 0.31 * u);
                let yaw = 0.34 + if long {
                    -1.78 * t - 0.21 * arc - 0.19 * u * (1. - t)
                } else {
                    1.12 * t + 0.14 * arc
                };
                let theta = 0.86 - 0.58 * u + (1.29 + 0.39 * u) * t;
                let reach = 0.82 + 0.20 * (1. - (1. - t).powi(9))
                    + (0.18 + 0.015 * u) * arc * size;
                let mut p = scalp(yaw, theta) * reach;
                p.y += if long {
                    (0.185 - 0.155 * u) * arc + 0.06 * (TAU * t).sin()
                        + 0.064 * arc * phase.cos()
                } else {
                    0.105 * arc
                };
                // Each bank follows a different wave. Turn the face-framing
                // lock toward the brow and let it coil outside the temple.
                let side = if long { -1. } else { 1. };
                let wave = TAU * (2.94 * t + 0.66 * u + if long { 0. } else { 0.33 });
                let loop_size = (0.162 - 0.076 * u) * arc;
                p.x += side * (0.30 * t * t + 0.115 * arc + loop_size * wave.sin());
                p.y += (0.091 * (1. - u) * (wave + 0.62).sin() + 0.029) * arc;
                p.z += loop_size * wave.cos() - 0.35 * t.powi(3);
                p.y -= (0.086 - 0.066 * u) * arc * (0.5 + 0.5 * wave.cos());
                (p, (0.093 - 0.013 * u) * size * (1. - 0.90 * t.powi(6)))
            });
        }
    }
}
