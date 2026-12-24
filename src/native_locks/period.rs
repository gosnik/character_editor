//! Shapes from the resident turnarounds. Dimensions use the fitted skull radii.
use super::*;

impl Head {
    /// A high asymmetrical wave with a continuous bank of rolled ends.
    /// Keep the forehead set pinned while the lower roll follows the spring.
    pub(super) fn screen_wave(&self, parts: &mut [NativePart]) {
        let volume = 0.75 + 0.25 * self.width;
        for side in [-1., 1.] {
            for i in 0..13 {
                let u = i as f32 / 12.;
                let phase = 2.9 * u + 0.24 * side;
                self.lock(&mut parts[1 + (i / 2) % 3], 36, |t| {
                    let roll = ((t - 0.6) / 0.4).clamp(0., 1.);
                    let a = 0.09 + 1.53 * (t / 0.6).min(1.);
                    let wave = (TAU * 1.66 * t + phase).sin();
                    // Leave the outer brow clear below the swept forelock.
                    let temple = 0.18 * (1. - u).powi(5) * (1. - roll);
                    let angle = side * (1.15 + 2.00 * u + 0.085 * wave + 0.15 * roll + temple);
                    let arc = 1.55 * PI * roll;
                    let reach = a.sin() * (1.09 + self.width * (0.066 + 0.067 * wave))
                        + volume * (0.16 * arc.sin() - 0.14 * roll);
                    // Turn the last section up inside the roll, especially
                    // at the nape where a head tilt brings it to the collar.
                    let tip = ((roll - 0.42) / 0.58).clamp(0., 1.);
                    let y = a.cos() * (1. + 0.15 * self.width)
                        - 0.175 * (1. - arc.cos()) - 0.16 * roll
                        + (0.12 + 0.18 * u.powi(3)) * tip
                        + 0.045 * (4. * phase).cos() * t;
                    let root = (1. - t / 0.55).max(0.).powi(2);
                    let p = Vec3::new(angle.sin() * reach + 0.26 * root, y, angle.cos() * reach);
                    (p, volume * (0.16 + 0.089 * t) * (1. - 0.76 * t.powi(12)))
                });
            }
        }
        // Under-roll the front section to cover the ear without leaving
        // a hollow loop in the silhouette when the head turns.
        for side in [-1., 1.] {
            for i in 0..3 {
                self.lock(&mut parts[1 + i], 20, |t| {
                    let angle = side * (1.34 + i as f32 * 0.125 - 0.10 * t);
                    let r = 0.95 + 0.105 * (PI * t).sin();
                    let p = Vec3::new(angle.sin() * r, 0.15 - 0.68 * t, angle.cos() * r);
                    (p, 0.202 * (1. - 0.47 * t.powi(6)))
                });
            }
        }
        mark_free(parts, &[0; 3]);
        // Fan out from a right-hand part. The leading edge dips towards
        // the temple, flicks outward, then disappears behind the side roll.
        for i in 0..8 {
            let s = i as f32 / 7.;
            self.lock(&mut parts[1 + i / 3], 32, |t| {
                let arch = (PI * t).sin();
                let a = 0.36 - 1.76 * t - 0.11 * arch;
                let theta = 0.91 + 0.39 * t - 0.28 * arch - 0.48 * s;
                let mut p = scalp(a, theta) * (1.03 + 0.11 * arch * volume);
                p.x -= 0.22 * arch * t;
                p.y += 0.13 * (TAU * t).sin() * volume - 0.08 * (1. - s) * arch;
                p.z += (0.27 - 0.34 * s) * arch;
                let r = 0.167 * volume * (1. - 0.52 * (1. - t).powi(6) - 0.78 * t.powi(6));
                (p, r)
            });
        }
        for i in 0..5 {
            let s = i as f32 / 4.;
            self.lock(&mut parts[1 + i / 2], 22, |t| {
                let p = scalp(0.24 + 1.15 * t, 0.90 + 0.55 * t - 0.45 * s)
                    * (1.02 + 0.12 * volume * (PI * t).sin());
                (p, 0.126 * volume * (1. - 0.46 * (1. - t).powi(5)))
            });
        }
    }

    /// Sweep two banks of hair from an off-centre part into the pinned bun.
    /// The wider bank dips over the forehead before turning behind the ear.
    pub(super) fn cameo(&self, parts: &mut [NativePart]) {
        for side in [-1., 1.] {
            for i in 0..7 {
                let row = i as f32 / 6.;
                self.lock(&mut parts[1 + i % 3], 30, |t| {
                    let arc = (PI * t).sin();
                    let yaw = 0.34 * (1. - t) + side * (2.38 * t - 0.12 * (1. - row));
                    let root = 0.85 - 0.84 * row;
                    let drop = if side < 0. { 0.14 } else { 0.065 };
                    // The Full sweep already stands forward of the arch.
                    // Turn the lower rows up on Natural and Sleek without
                    // lifting either the part or the crown.
                    let clearance = if self.width < 1. {
                        (1. - self.width) * 1.55
                    } else {
                        (1.38 - self.width).max(0.)
                    };
                    let brow = (1. - ((t - 0.41) / 0.24).powi(2)).max(0.)
                        * (1. - row).powi(4) * clearance;
                    let theta = root + (1.79 - root) * t
                        + drop * (t * TAU).sin() - 0.16 * arc - self.brow_lift * brow;
                    let lift = (0.14 + 0.095 * row) * self.width * arc
                        + 0.044 * (TAU * t + 2.4 * row).sin() * arc;
                    let p = scalp(yaw, theta) * (1.04 + lift
                        - 0.22 * (1. - t).powi(12) - 0.27 * t.powi(6) - 0.19 * row.powi(4));
                    (p, (0.087 + 0.076 * arc) * (1. - 0.42 * t.powi(5)))
                });
            }
        }

        // Only the loose temple curls bend. Keep the part and bun rigid.
        let starts = std::array::from_fn(|i| parts[i + 1].positions.len());
        for (i, side) in [-1., 1., -1.].into_iter().enumerate() {
            let fine = i == 2;
            self.lock(&mut parts[1 + i], 34, |t| {
                let phase = (1.36 * t - 0.15) * TAU + if fine { 0.42 } else { 0. };
                let curl = 0.089 * t.sqrt();
                let x = 0.91 + 0.065 * t + curl * phase.sin() + if fine { 0.057 } else { 0. };
                let y = 0.43 - t * if side > 0. { 0.82 } else { 0.91 };
                let z = 0.51 + 0.18 * t + curl * phase.cos();
                let radius = if fine { 0.028 } else { 0.064 };
                (Vec3::new(side * x, y, z), radius * (1. - 0.97 * t.powi(2)))
            });
        }
        mark_free(parts, &starts);
    }

    /// A short set with a deep side part. Each lock travels over the crown
    /// and curls back under at the jaw, leaving the forehead roll pinned.
    pub(super) fn pin_curls(&self, parts: &mut [NativePart]) {
        let volume = 0.71 + 0.29 * self.width;
        for i in 0..26 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let u = (i / 2) as f32 / 12.;
            let a = side * (1.04 + 2.07 * u);
            let phase = i as f32 * 2.4;
            let lift = 0.125 * phase.cos() + 0.17 * (1. - u).powi(3);
            self.lock(&mut parts[1 + i % 3], 34, |t| {
                let sweep = (t / 0.62).min(1.);
                let turn = ((t - 0.62) / 0.38).max(0.);
                let theta = 0.13 + 1.55 * sweep;
                let roll = turn * TAU * (1.12 + 0.09 * phase.sin());
                let wave = (t * 4.8 * PI + 1.3 * phase.sin()).sin();
                let depth = theta.sin() * (1. + (0.18 + 0.115 * wave) * self.width)
                    + 0.145 * volume * roll.sin() + 0.17 * turn;
                let angle = a + side * (0.105 * wave + 0.33 * turn);
                // Pin the sleek set higher at the jaw so a head tilt
                // clears the coat shoulder. Keep the root and part fixed.
                let tuck = (1. - self.width).max(0.) * 0.32 * (turn * 3.).min(1.);
                let y = theta.cos() * (1. + 0.15 * self.width)
                    + lift * sweep - 0.205 * volume * (1. - roll.cos()) - 0.26 * turn + tuck;
                let p = Vec3::new(angle.sin() * depth + 0.24 * (1. - sweep).powi(2),
                    y, angle.cos() * depth);
                let radius = volume * (0.145 + 0.025 * phase.cos() + 0.03 * sweep)
                    * (1. - 0.94 * t.powi(8));
                (p, radius)
            });
        }
        mark_free(parts, &[0; 3]);
        // Pin the front sweep along an arch with the part on one side.
        // The inner strands start lower and finish higher at the temple.
        for i in 0..8 {
            let s = i as f32 / 7.;
            self.lock(&mut parts[1 + i % 3], 26, |t| {
                let a = PI * t;
                let crest = a.sin();
                let x = -0.26 + 0.57 * a.cos() + 0.24 * crest - 0.15 * s;
                let y = 0.60 + volume * (0.59 - 0.23 * s) * crest
                    + 0.11 * (TAU * t).sin() - 0.17 * t + 0.08 * s;
                let z = 0.63 - 0.62 * s + 0.32 * crest - 0.18 * t;
                let r = 0.181 * volume * (1. - 0.84 * t.powi(7) - 0.77 * (1. - t).powi(8));
                (Vec3::new(x, y, z), r)
            });
        }
        // Set small curls around the side rolls. Their loose tips turn
        // away from the cheek and finish inside the gathered locks.
        for i in 0..8 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let row = (i / 2) as f32;
            self.lock(&mut parts[1 + i % 3], 24, |t| {
                let a = TAU * (1.17 * t - 0.21);
                let radial = volume * (0.315 - 0.215 * t);
                let x = side * (1.03 + 0.18 * self.width + radial * a.cos());
                let pitch = 0.31 - 0.11 * (1. - self.width).max(0.);
                let y = 0.41 - pitch * row + 0.05 * side + radial * a.sin();
                let z = 0.21 + 0.30 * (PI * t).sin() - 0.058 * row;
                (Vec3::new(x, y, z), 0.116 * volume * (1. - 0.9 * t.powi(7)))
            });
        }
    }

    pub(super) fn temple(&self, parts: &mut [NativePart]) {
        // Brush the sides behind the ears, leaving a short wedge at the
        // temple. The lower rows stop at the ear instead of crossing it.
        for i in 0..24 {
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let s = (i / 2) as f32 / 11.;
            self.lock(&mut parts[1 + i % 3], 22, |t| {
                let a = sign * (0.76 + 0.68 * s + (2.64 - 0.68 * s) * t);
                let ear = (1. - ((a.abs() - 1.62) / 0.55).powi(2)).max(0.);
                let theta = 0.60 + s * (limit(a) - 0.72) + 0.13 * t
                    - 0.22 * (PI * t).sin()
                    - 0.32 * ear * s.powi(2);
                let swell = (PI * t).sin().max(0.).sqrt();
                let r = 0.098 + 0.019 * (s * 13.).cos();
                (
                    scalp(a, theta) * (0.895 + 0.10 * swell),
                    r * (0.8 + 0.2 * self.width) * (1. - 0.8 * t.powi(4)),
                )
            });
        }
        // The front breaks into shallow overlapping waves with a high
        // hairline and a small quiff. Let the part drift across the crown.
        for i in 0..15 {
            let s = i as f32 / 14.;
            self.lock(&mut parts[1 + i % 3], 24, |t| {
                let arch = (PI * t).sin().max(0.);
                let x = 0.76 - 1.67 * t + 0.13 * s;
                let z = 0.43 - 1.24 * s + arch * (0.37 + 0.06 * (6. * t + s * 5.).sin());
                let y = (1. - x * x - z * z).max(0.09).sqrt();
                let dir = Vec3::new(x, y, z).normalize();
                let p = dir * (0.923 + 0.095 * arch.sqrt())
                    + Vec3::Y * (0.115 * self.width * arch * (1. - s));
                (
                    p,
                    (0.109 + 0.026 * (s * 17.).cos())
                        * (0.84 + 0.16 * self.width)
                        * (1. - 0.88 * t.powi(5)),
                )
            });
        }
        for sign in [-1., 1.] {
            for i in 0..4 {
                let s = i as f32 / 3.;
                self.lock(&mut parts[1 + i % 3], 16, |t| {
                    // Brush the sideburn behind the outer brow before
                    // dropping the tip in front of the ear.
                    let a = sign * (0.65 + 0.26 * s + t * (0.63 - 0.13 * s)
                        + 0.22 * (PI * t).sin() * (1. - s));
                    let theta = 0.69 + (1.19 - 0.42 * s) * t;
                    (
                        scalp(a, theta) * (0.92 + 0.084 * (PI * t).sin() - 0.07 * s * t.powi(3)),
                        0.102 * (1. - 0.88 * t.powi(3)),
                    )
                });
            }
        }
    }

    /// Comb a few fine locks over an exposed crown. Each starts in the
    /// horseshoe above one ear and tapers into the opposite temple.
    pub(super) fn crown_wisps(&self, parts: &mut [NativePart], coords: &[[f32; 3]], faces: &[u32]) {
        self.receding(parts, false);
        // A bare crown makes even a small gap visible in profile. Sample the
        // actual skull in head space once, then fit each lock to its surface.
        let mut seen = vec![false; coords.len()];
        let mut crown = Vec::new();
        for &id in faces {
            let v = id as usize;
            if std::mem::replace(&mut seen[v], true) {
                continue;
            }
            let mut q = (Vec3::from(coords[v]) - self.center) / self.scale;
            q.x *= self.flip;
            if q.y > 0.19 && q.z.abs() < 0.85 && (0.8..1.25).contains(&q.length()) {
                crown.push(q);
            }
        }
        for i in 0..12 {
            let row = i as f32 / 11.;
            let phase = 2.4 * i as f32;
            self.lock(&mut parts[1 + i % 3], 24, |t| {
                let arch = (PI * t).sin().max(0.);
                let angle = 1.23 - (2.29 + 0.11 * phase.sin()) * t;
                let depth = 0.19 - 0.38 * row
                    + arch * (0.36 - 0.12 * row + 0.045 * phase.cos())
                    - 0.13 * t;
                let direction = Vec3::new(angle.sin(), angle.cos(), depth).normalize();
                let surface = crown.iter().fold(0.9_f32, |r, q| r.max(q.dot(direction)));
                let lift = 0.017 + 0.009 * phase.sin() + 0.013 * self.width;
                let radius = (0.029 + 0.007 * phase.cos())
                    * (0.66 + 0.34 * self.width)
                    * (1. - 0.94 * t.powi(4));
                (direction * (surface - 0.08 * (1. - arch).powi(3) + lift * arch), radius)
            });
        }
    }

    pub(super) fn receding(&self, parts: &mut [NativePart], tuft: bool) {
        // No cap. Overlap the temples behind the head and bury both ends.
        for i in 0..22 {
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let s = (i / 2) as f32 / 10.;
            self.lock(&mut parts[i % 4], 28, |t| {
                let a = sign * (1.31 - 0.23 * (s * PI).sin() + 0.44 * s * s + (2.1 - 0.41 * s) * t);
                let theta = 1.03 + s * (limit(a) - 1.16) + 0.07 * t - 0.16 * (PI * t).sin();
                let swell = (PI * t).sin().max(0.).powf(0.35);
                (
                    scalp(a, theta) * (0.79 + 0.25 * swell),
                    (0.019 + 0.113 * swell) * (0.78 + 0.22 * self.width),
                )
            });
        }
        if tuft {
            for i in 0..9 {
                let s = i as f32 / 8.;
                self.lock(&mut parts[1 + i % 3], 18, |t| {
                    let a = 0.4 - (1.39 + 0.18 * (s * 11.).sin()) * t + 0.48 * s;
                    let elevation = 0.78 - 0.34 * s - 0.41 * t + 0.17 * t * t;
                    (
                        scalp(a, elevation)
                            * (0.86 + 0.15 * t + (0.28 + 0.06 * s) * (PI * t).sin() * self.width),
                        0.103 * (1. - 0.97 * t.powi(3)),
                    )
                });
            }
        }
    }

    pub(super) fn textured(&self, parts: &mut [NativePart], flat: bool) {
        if flat {
            // A rounded square cross section with a level, lightly textured crown.
            for i in 0..54 {
                let ring = if i < 26 {
                    0.91
                } else if i < 44 {
                    0.62
                } else if i < 52 {
                    0.31
                } else {
                    0.07
                };
                let a = TAU * i as f32
                    / if i < 26 {
                        26.
                    } else if i < 44 {
                        18.
                    } else {
                        8.
                    };
                let (sn, cs) = a.sin_cos();
                let dir = Vec3::new(sn, 0., cs) / (sn.powi(4) + cs.powi(4)).sqrt().sqrt();
                self.lock(&mut parts[1 + i % 3], 14, |t| {
                    let w = TAU * (2.6 * t + i as f32 * 0.381);
                    let y = 0.31 + 0.24 * cs.max(0.);
                    let curl = Vec3::new(cs * w.sin(), 0.11 * w.cos(), -sn * w.sin());
                    let p = dir * ring * (0.70 + 0.26 * (t * 1.71).sin() + 0.014 * w.cos())
                        + 0.032 * curl
                        + Vec3::Y * (y + (0.90 + 0.27 * self.width - y) * t);
                    (p, 0.202 * (1. - 0.22 * t.powi(10) + 0.042 * w.cos()))
                });
            }
        } else {
            for (count, theta, offset) in [(1, 0., 0.), (6, 0.72, 0.), (7, 1.41, 1.32)] {
                for i in 0..count {
                    let a = offset
                        + i as f32
                            * if offset > 0. {
                                0.61
                            } else {
                                TAU / count as f32
                            };
                    let n = scalp(a, theta).normalize();
                    let x = Vec3::new(a.cos(), 0., -a.sin());
                    let y = n.cross(x);
                    self.lock(&mut parts[1 + i % 3], 40, |t| {
                        let (sn, cs) = (TAU * 3.4 * t).sin_cos();
                        let p = n * (0.98 + t * (0.27 + 0.16 * self.width))
                            + (x * sn + y * cs) * (0.218 - 0.201 * t * t);
                        (p, 0.105 * (1. - 0.65 * t.powi(12)))
                    });
                }
            }
        }
    }

    pub(super) fn lengths(&self, parts: &mut [NativePart], style: &str) {
        let twisted = style == "twists";
        let count = if twisted { 20 } else { 28 };
        for i in 0..count {
            let s = i as f32 / (count - 1) as f32;
            // The angled bob has a separate fringe. Turn its side panels
            // behind the brow while retaining the long forward points.
            let edge = match style {
                "mullet" => 1.75,
                "bevel" => 1.105,
                _ => 0.89,
            };
            let a = edge + (TAU - 2. * edge) * s;
            let phase = i as f32 * 2.4;
            let (depth, volume, wave, radius) = match style {
                "mullet" => (0.82 + 0.13 * phase.sin(), 0.23, 0.093, 0.139),
                "mane" => (1.05 + 0.27 * phase.sin(), 0.46, 0.157, 0.209),
                "straight" => (1.36 + 0.08 * phase.sin(), 0.14, 0.009, 0.157),
                "bevel" => (0.66 + 0.53 * a.cos(), 0.16, 0.018, 0.169),
                "locs" => (1.19 + 0.21 * phase.cos(), 0.23, 0.048, 0.113),
                _ => (0.51 + 0.21 * phase.cos(), 0.25, 0.033, 0.097),
            };
            for j in 0..if twisted { 2 } else { 1 } {
                self.lock(
                    &mut parts[1 + (i + j) % 3],
                    if twisted { 42 } else { 28 },
                    |t| {
                        let u = (t / 0.54).min(1.);
                        let v = ((t - 0.54) / 0.46).max(0.);
                        let theta = PI * 0.5 * u;
                        let (sn, cs) = (a + 0.19 * (1. - u) * a.sin()).sin_cos();
                        let curl = phase + t * TAU * 1.89;
                        let mut radial = theta.sin()
                            * (1. + volume * self.width * (0.52 + 0.48 * t))
                            + wave * curl.sin() * t.sqrt();
                        if style == "bevel" {
                            radial -= 0.25 * v.powi(3);
                        }
                        let lift = if style == "mane" { 0.32 } else { 0.095 };
                        let mut p = Vec3::new(
                            sn * radial,
                            theta.cos() * (1. + lift * self.width) - v * depth,
                            cs * radial,
                        );
                        let across = Vec3::new(cs, 0., -sn);
                        p += across * wave * curl.cos();
                        if twisted {
                            let (sin, cos) = (TAU * 4.5 * t + PI * j as f32).sin_cos();
                            p += 0.073 * (across * sin + p.normalize() * cos);
                        }
                        let taper = match style {
                            "locs" | "twists" | "bevel" => 0.32,
                            _ => 0.92,
                        };
                        (p, radius * (1. - taper * t.powi(9)))
                    },
                );
            }
        }
        mark_free(parts, &[0; 3]);
        match style {
            "mullet" => {
                // Stagger short feathered layers from the crown towards
                // the temples. The wisps turn up above the brows.
                for i in 0..24 {
                    let row = (i / 8) as f32;
                    let s = (i % 8) as f32 / 7.;
                    let phase = 2.4 * i as f32;
                    self.lock(&mut parts[1 + i % 3], 24, |t| {
                        let crest = (PI * t).sin();
                        // Lay the shorter rows across the seam of the longer
                        // fringe. Stacking their lift at the same angle left
                        // a window through to the lining above the forehead.
                        let a = (s - 0.5) * 2.6 + 0.12 * phase.sin()
                            + (0.16 * row - 0.30) * t;
                        let theta = 0.12 + t * (1.025 - 0.20 * row + 0.07 * phase.cos());
                        let mut p = scalp(a, theta) * (1. + 0.085 * self.width * crest);
                        // Comb each side out from an off-centre part, then
                        // turn the tips back up over the temples.
                        let side = if s < 0.58 { -1. } else { 1. };
                        let flick = t.powi(4);
                        p.x += side * (0.24 * flick - 0.11 * (PI * t).sin())
                            + 0.05 * phase.sin() * crest;
                        p.y += (0.035 * row + 0.035 * phase.sin()) * crest
                            + (0.018 + 0.28 * (s - 0.5).abs()) * t.powi(6);
                        p.z += (0.17 + 0.045 * phase.cos()) * t - 0.055 * flick;
                        (p, (0.135 + 0.025 * crest) * (1. - 0.94 * t.powi(4)))
                    });
                }
                for side in [-1., 1.] {
                    for i in 0..5 {
                        self.lock(&mut parts[1 + i % 3], 18, |t| {
                            let a = side * (0.88 + 0.12 * i as f32 + 0.39 * t);
                            let theta = 0.53 + t * (1.03 + 0.11 * (i as f32 * 2.3).sin());
                            let mut p = scalp(a, theta) * (1.04 + 0.085 * (PI * t).sin());
                            p.x += side * 0.12 * t.powi(4);
                            p.z -= 0.17 * t * t;
                            (p, 0.148 * (1. - 0.95 * t.powi(5)))
                        });
                    }
                }
            }
            "mane" => self.layered(parts, "mane"),
            "bevel" => self.bangs(parts),
            _ => {
                // Work the part into the front locks, covering the crown seam.
                for i in 0..12 {
                    let side = if i % 2 == 0 { 1. } else { -1. };
                    let s = (i / 2) as f32 / 5.;
                    self.lock(&mut parts[1 + i % 3], 22, |t| {
                        let sweep = if style == "straight" { 0. } else { -0.37 };
                        let a = sweep * (1. - t) + side * (1.22 * t - 0.04 * s);
                        let theta = 0.24 + 0.65 * s + (0.59 + 0.13 * s) * t * t;
                        let arch = (PI * t).sin();
                        let ripple = if style == "straight" {
                            0.
                        } else {
                            0.025 * (TAU * 3. * t + 8. * s).sin()
                        };
                        let p = scalp(a, theta)
                            * (1.02 + 0.12 * arch * self.width + ripple - 0.13 * t.powi(6));
                        (p, 0.124 * (1. - 0.88 * t.powi(5)))
                    });
                }
            }
        }
    }

    pub(super) fn dressed(&self, parts: &mut [NativePart], style: &str, brow_height: f32) {
        let high = style == "beehive";
        let wide = style == "gibson";
        let target = if high {
            Vec3::Y
        } else {
            Vec3::new(0., 0.09, -1.)
        };
        if wide {
            // The front roll covers the combed roots. Keep them above
            // the outer ends of rounded brows as the arch rises.
            self.comb_roots(parts, target, false, |a| {
                (0.12 + self.brow_lift) * ((a.cos() - 0.1) / 0.38).clamp(0., 1.)
            });
        } else {
            self.comb(parts, target, false, false);
        }
        if matches!(style, "slick" | "rolls") {
            // Tuck a narrow strand under the combed roots along the hairline.
            for side in [-1., 1.] {
                self.lock(&mut parts[1], 32, |t| {
                    let a = side * (2.08 * t - 0.09);
                    // Follow a raised arch without moving the part or the nape.
                    let arch = (1. - ((a.cos() - 0.70) / 0.28).powi(2)).max(0.);
                    let theta = limit(a) - 0.128 - 0.32 * brow_height * arch;
                    let p = scalp(a, theta) * (1.035 - 0.13 * t.powi(7));
                    (p, 0.098 * (1. - 0.8 * t.powi(8)))
                });
            }
        }
        if style == "slick" {
            return;
        }
        if style == "rolls" {
            // Each side winds inward around a rearward-sloping axis.
            for i in 0..18 {
                let side = if i % 2 == 0 { 1. } else { -1. };
                let s = (i / 2) as f32 / 8.;
                self.lock(&mut parts[1 + i % 3], 32, |t| {
                    let a = TAU * t * 1.32 - 0.76;
                    let r = (0.53 - 0.47 * t) * (0.74 + 0.26 * self.width);
                    let x = 0.54 + r * a.cos();
                    let y = 0.94 + r * a.sin() - 0.21 * s + 0.081 * side;
                    (
                        Vec3::new(side * x, y, 0.68 - 1.08 * s - 0.21 * t),
                        0.139 * (1. - 0.64 * t.powi(9)),
                    )
                });
            }
            return;
        }
        for i in 0..24 {
            let a = TAU * i as f32 / 24.;
            self.lock(&mut parts[1 + i % 3], 22, |t| {
                let arc = (PI * t).sin();
                let angle = a + if wide { 0.75 * t } else { 1.87 * t };
                let (sn, cs) = angle.sin_cos();
                let p = if wide {
                    // Root the roll above the brow instead of running its
                    // first rings through the arch at the temple.
                    let temple = ((a.cos() - 0.10) / 0.38).clamp(0., 1.);
                    let theta = (limit(a) - (0.22 + self.brow_lift) * temple) * (1. - t) + 0.12 * t;
                    scalp(angle, theta) * (0.92 + 0.43 * arc * self.width) + Vec3::Y * 0.27 * t
                } else {
                    Vec3::new(sn, 0., cs) * (0.82 * (1. - t) + 0.37 * arc)
                        + Vec3::Y * (0.42 + (0.76 + 0.41 * self.width) * t)
                };
                (p, 0.137 + 0.093 * arc)
            });
        }
        if wide {
            for i in 0..7 {
                self.lock(&mut parts[1 + i % 3], 26, |t| {
                    let a = t * TAU;
                    let r = 0.39 - 0.042 * i as f32;
                    (
                        Vec3::new(r * a.sin(), 1.24 + 0.038 * i as f32, r * a.cos() - 0.24),
                        0.114,
                    )
                });
            }
        }
    }

    /// Curls fan out from a high side tie, with a shorter bank over the crown.
    pub(super) fn disco_curls(&self, parts: &mut [NativePart]) {
        let tie = Vec3::new(0.65, 0.81, -0.23);
        self.comb(parts, tie, false, false);
        // Pin the wave above the brows. Leave two loose tendrils at
        // the opposite temple to balance the weight of the gathered hair.
        for i in 0..8 {
            let s = i as f32 / 7.;
            self.lock(&mut parts[1 + i % 3], 26, |t| {
                let arch = (PI * t).sin();
                let a = 0.55 - 1.85 * t;
                let theta = 0.62 + 0.67 * t - 0.39 * s + 0.15 * arch;
                let p = scalp(a, theta) * (1.04 + 0.12 * arch * self.width);
                (p, 0.138 * (1. - 0.81 * t.powi(6)))
            });
        }
        for i in 0..2 {
            self.lock(&mut parts[i + 1], 36, |t| {
                let (sn, cs) = (TAU * 1.88 * t + i as f32 * PI).sin_cos();
                let p = Vec3::new(
                    -0.96 - 0.25 * t + 0.076 * sn,
                    0.57 - (0.88 + 0.21 * i as f32) * t,
                    0.41 + 0.095 * cs,
                );
                (p, 0.060 * (1. - 0.91 * t.powi(4)))
            });
        }
        let starts = std::array::from_fn(|i| parts[i + 1].positions.len());
        for i in 0..21 {
            let phase = i as f32 * 2.4;
            let (sn, cs) = phase.sin_cos();
            let spread = if i < 14 { 0.42 } else { 0.19 };
            let drop = 1.50 + 0.25 * cs + 0.16 * (1.7 * phase).sin();
            self.lock(&mut parts[1 + i % 3], 44, |t| {
                let arc = (PI * t).sin();
                let flare = 1. - (1. - t).powi(4);
                let radius = (0.09 + 0.15 * arc) * self.width;
                let (bend, turn) = (phase + TAU * (2.65 + 0.43 * sn) * t).sin_cos();
                let ring = spread * flare * (0.72 + 0.28 * arc) * self.width;
                let point = tie + Vec3::new(
                    0.8 * flare + ring * cs + radius * bend,
                    (0.50 + 0.18 * sn) * arc - drop * t * t + radius * turn * 0.42,
                    -0.29 * flare + ring * sn + radius * turn,
                );
                (point, (0.088 + 0.036 * arc) * (1. - 0.91 * t.powi(8)))
            });
        }
        mark_free(parts, &starts);
    }

    pub(super) fn tail(&self, parts: &mut [NativePart], rope: bool) {
        let target = if rope {
            Vec3::new(0., 0.69, -0.73)
        } else {
            Vec3::new(0.86, 0.46, -0.23)
        };
        self.comb(parts, target, false, !rope);
        if !rope {
            self.bangs(parts);
        }
        let starts = std::array::from_fn(|i| parts[i + 1].positions.len());
        for i in 0..12 {
            let phase = i as f32 * TAU / 12.;
            self.lock(&mut parts[1 + i % 3], 36, |t| {
                let arc = (PI * t).sin();
                let mut p = target * 1.06;
                if rope {
                    let (sn, cs) = (TAU * 2.65 * t + PI * (i % 2) as f32).sin_cos();
                    p += Vec3::new(
                        0.137 * sn,
                        0.39 * arc - 1.89 * t * t,
                        -0.71 * (1. - (1. - t).powi(5)) + 0.137 * cs,
                    );
                    p += Vec3::new(phase.cos(), 0., phase.sin()) * 0.081;
                } else {
                    p += Vec3::new(
                        0.62 * (1. - (1. - t).powi(4)) + 0.11 * (TAU * t).sin(),
                        0.51 * arc - 1.61 * t * t,
                        -0.28 * t,
                    );
                    let angle = phase + 3.7 * t;
                    p += Vec3::new(angle.cos(), 0.43 * angle.sin(), angle.sin())
                        * (0.09 + 0.22 * arc * self.width);
                }
                (
                    p,
                    (0.101 + 0.057 * arc * self.width) * (1. - 0.91 * t.powi(7)),
                )
            });
        }
        mark_free(parts, &starts);
    }
}

impl Head {
    pub(super) fn tousled(&self, parts: &mut [NativePart]) {
        let lift = self.width;
        let bulk = 0.78 + 0.22 * lift;
        // Tuck the back into the nape. Offset neighbouring ridges so
        // the small waves break up the silhouette above each ear.
        for i in 0..22 {
            let s = i as f32 / 21.;
            let phase = 2.4 * i as f32;
            self.lock(&mut parts[1 + i % 3], 21, |t| {
                let a = 1.29 + (TAU - 2.58) * s + 0.16 * (7. * t + phase).sin() * lift;
                let theta = 0.26 + t * (limit(a) - 0.30);
                let wave = 0.055 * (10. * t + phase).sin();
                let p = scalp(a, theta) * (0.978 + wave * lift - 0.062 * t.powi(6));
                (p, bulk * (0.164 + 0.024 * phase.sin()) * (1. - 0.86 * t.powi(5)))
            });
        }
        // A wandering part and two banks of S waves. The leading lock
        // rises over the brow, falls forward and turns back at the temple.
        for side in [-1., 1.] {
            for i in 0..9 {
                let s = i as f32 / 8.;
                let part = -0.30 + 0.44 * s;
                let wide = side > 0.;
                self.lock(&mut parts[1 + (i + usize::from(wide)) % 3], 26, |t| {
                    let arch = (PI * t).sin().max(0.);
                    let wave = (7.7 * t + 2.7 * s + if wide { 0. } else { 1.35 }).sin();
                    let x = part + (side * 1.03 - part) * t;
                    let z = (0.75 - 1.44 * s + 0.048 * (19. * s + 4. * t).sin()) * (1. - 0.68 * t.powi(3));
                    let h = 1. - x * x - z * z - 0.16;
                    let y = (0.16 + 0.5 * (h + h.hypot(0.19))).sqrt();
                    let mut p = Vec3::new(x, y, z).normalize() * (0.95 + 0.10 * arch);
                    let overhang = (1. - s).powi(2);
                    p.y += lift * arch * (0.095 + 0.13 * wave + 0.056 * (19. * s + 5. * t).sin() + if wide { 0.055 } else { -0.008 });
                    p.z += lift * arch * overhang * (0.16 - 0.095 * wave);
                    p.y += overhang * (0.064 + 0.11 * t + 0.043 * (t * 13. + 1.6 * s).cos());
                    p.x += arch * (0.13 * wave - 0.14 * overhang);
                    p.x += side * lift * (0.075 * t + 0.055 * (9. * t + 4. * s).sin());
                    let r = (0.155 + 0.046 * (14. * s).cos()) * bulk;
                    (p, r * (0.64 + 0.49 * arch.sqrt()) * (1. - 0.72 * t.powi(6)))
                });
            }
            // Let a smaller curl peel away from each bank. The tips
            // turn back toward the hairline above the outer brow.
            for i in 0..2 {
                let s = i as f32;
                self.lock(&mut parts[2 + i], 23, |t| {
                    let a = 4.8 * t - 1.86 + s * 0.27;
                    let x = if side > 0. { 0.36 } else { 0.62 };
                    let radius = if side > 0. { 0.38 } else { 0.26 };
                    let x = side * (x + radius * a.sin() + 0.075 * s);
                    let y = 0.79 + (0.26 + 0.056 * lift) * a.cos() + 0.064 * s;
                    let z = 0.54 + 0.42 * (PI * t).sin() + 0.17 * t - 0.10 * s
                        - if side < 0. { 0.16 } else { 0. };
                    let r = (0.12 - 0.032 * s) * bulk * (1. - 0.96 * t.powi(3));
                    (Vec3::new(x, y, z), r)
                });
            }
            for i in 0..3 {
                let s = i as f32 / 2.;
                self.lock(&mut parts[1 + i], 20, |t| {
                    let a = side * (0.96 + 0.33 * s + 0.39 * t + 0.08 * (TAU * t).sin());
                    let mut p = scalp(a, 0.74 + (1.10 - 0.32 * s) * t);
                    p.x *= 1. + 0.12 * lift * (PI * t).sin() - 0.085 * t.powi(5);
                    (p, bulk * 0.15 * (1. - 0.94 * t.powi(4)))
                });
            }
        }
    }
}

impl Head {
    /// Short side brushed into the nape, with the opposite bank falling
    /// from the part in front of the ear. Only the hanging tips can swing.
    pub(super) fn undercut(&self, parts: &mut [NativePart]) {
        let volume = 0.78 + 0.22 * self.width;
        for i in 0..12 {
            let u = i as f32 / 11.;
            self.lock(&mut parts[1 + i % 3], 22, |t| {
                let arch = (PI * t).sin();
                let a = 0.51 + (2.81 + 0.46 * u) * t;
                let theta = 0.87 - 0.68 * u + t * (1.20 - 0.45 * u) - 0.40 * arch;
                let p = scalp(a, theta) * (0.89 + 0.103 * arch);
                (p, (0.115 + 0.018 * (u * 14.).cos()) * (1. - 0.84 * t.powi(5)))
            });
        }
        let starts = std::array::from_fn(|i| parts[i + 1].positions.len());
        for i in 0..19 {
            let u = i as f32 / 18.;
            let wave = (u * 17.).cos();
            self.lock(&mut parts[1 + i % 3], 36, |t| {
                let arch = (PI * t).sin().max(0.);
                let root = (1. - t).powi(4);
                let end = t.powi(5);
                // The part tracks back across the crown. Fan out the
                // leading ends and turn the longer points under the jaw.
                let a = 0.47 - (1.64 + 1.78 * u) * t - 0.39 * arch
                    + 0.073 * wave * end;
                let theta = 0.91 - 0.78 * u + (1.31 + 0.63 * u) * t
                    - 0.64 * arch + (0.11 * wave - 0.30 * (1. - u).powi(6)) * end;
                let mut p = scalp(a, theta) * (1.06 + 0.075 * self.width * arch - 0.19 * root);
                p.x -= (0.10 * arch + 0.11 * end) * (1. - u);
                p.z += (1. - u).powi(4) * (0.23 * arch + 0.13 * end);
                let radius = (0.166 + 0.018 * wave) * volume
                    * (1. - 0.96 * t.powi(6) - 0.45 * root);
                (p, radius)
            });
        }
        mark_free(parts, &starts);
    }
}

impl Head {
    /// A side part gathered behind the ear and plaited over the shoulder.
    pub(super) fn side_braid(&self, parts: &mut [NativePart], coords: &[[f32; 3]], faces: &[u32]) {
        let tie = Vec3::new(0.94, -0.28, -0.37);
        self.comb(parts, tie, false, true);
        let size = 0.79 + 0.21 * self.width;
        for side in [-1., 1.] {
            for i in 0..8 {
                let u = i as f32 / 7.;
                self.lock(&mut parts[1 + i % 3], 28, |t| {
                    let arch = (PI * t).sin();
                    let angle = -0.26 + (side * (1.39 + 1.35 * u) + 0.26) * t
                        + side * 0.24 * arch;
                    let theta = 0.86 - 0.71 * u + (0.89 + 0.71 * u) * t
                        - 0.51 * arch;
                    let mut p = scalp(angle, theta) * (0.96 + 0.17 * arch * size);
                    p.y += 0.083 * (TAU * t).sin() * (1. - u).powi(3);
                    p.z += (1. - u).powi(3) * arch * (0.21 + 0.06 * (t * 10.).sin());
                    p.x += side * 0.07 * arch * (t * 8. + u).sin();
                    (p, 0.154 * size * (1. - 0.91 * t.powi(5)))
                });
            }
            self.lock(&mut parts[3], 24, |t| {
                let a = side * (0.96 + 0.34 * t + 0.068 * (11. * t).sin());
                let mut p = scalp(a, 0.77 + 1.41 * t);
                p.x += side * (0.13 + 0.12 * (PI * t).sin());
                p.z += 0.15 * t;
                (p, 0.066 * (1. - 0.94 * t.powi(3)))
            });
        }

        // Sample the upper chest on the morphed body. Keep the last few
        // crossings and the tassel with the shirt during head turns.
        let target = self.center - Vec3::Y * (1.88 * self.scale.y);
        let chest = faces.iter().copied().filter(|&id| {
            let q = (Vec3::from(coords[id as usize]) - target) / self.scale;
            q.x.abs() < 0.24 && q.y.abs() < 0.26
        }).max_by(|&a, &b| coords[a as usize][2].total_cmp(&coords[b as usize][2]))
            .unwrap_or(881);
        let depth = ((coords[chest as usize][2] - self.center.z) / self.scale.z + 0.43)
            .clamp(1.40, 2.35);
        let starts = std::array::from_fn(|i| parts[i + 1].positions.len());
        for i in 0..3 {
            let part = &mut parts[i + 1];
            self.lock(part, 108, |t| {
                let u = (t / 0.84).min(1.);
                let end = ((t - 0.84) / 0.16).max(0.);
                let phase = i as f32 * TAU / 3.;
                let a = phase + TAU * 3.65 * u;
                let turn = (u / 0.59).min(1.);
                let arc = (PI * turn).sin();
                let reach = (turn * PI * 0.5).sin();
                let center = Vec3::new(
                    tie.x + 0.34 * arc - 0.18 * u + 0.04 * end,
                    tie.y - 0.83 * u - 0.97 * u * u - 0.41 * end,
                    tie.z + (depth - tie.z) * reach,
                );
                // A figure eight makes alternate strands cross in front.
                // Rotate its section from the nape into the hanging length.
                let width = size * (1. - 0.34 * u) * (1. - 0.76 * u.powi(14));
                let (sn, cs) = (turn * PI * 0.5).sin_cos();
                let offset = Vec3::X * (0.16 * a.cos())
                    + Vec3::new(0., cs, sn) * (0.098 * (2. * a).sin());
                let fan = (PI * end).sin();
                let p = center + offset * width
                    + Vec3::new(phase.cos(), 0., phase.sin()) * (0.062 * fan);
                let r = 0.135 * size * (1. - 0.31 * u - 0.24 * u.powi(12))
                    * (1. + 0.21 * fan - 0.94 * end.powi(4));
                (p, r)
            });
            for j in starts[i]..part.positions.len() {
                let t = ((part.uvs[j][1] - 0.08) / 0.34).clamp(0., 1.);
                let w = t * t * (3. - 2. * t);
                part.refs[j] = [881, chest, chest];
                part.ref_weights[j] = [1. - w, w, 0.];
            }
        }
        mark_free(parts, &starts);
    }
}
