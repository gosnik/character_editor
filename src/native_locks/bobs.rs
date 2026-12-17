//! A continuous combed surface keeps the two short bobs to one draw.
//! The fringe ends above the brows, then drops beside the temples.
//! Shape the opening in skull space so the same sweep fits every face.
use super::*;

impl Head {
    pub(super) fn bob_shell(&self, part: &mut NativePart, long: bool) {
        let (n, rows) = if self.sides == 6 { (48, 12) } else { (80, 18) };
        let ease = |t: f32| {
            let x = t.clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let volume = self.width - 1.;
        // Start at the crown, then roll the last two rings inward
        // so the cut has thickness even from below.
        for i in 0..=rows + 2 {
            let t = i.min(rows) as f32 / rows as f32;
            for j in 0..n {
                let a = TAU * j as f32 / n as f32;
                let (sn, cs) = a.sin_cos();
                let sides = ease((0.68 - cs) / 0.32);
                let parting = if long { 0.15 } else { 0.12 };
                let front = cs.max(0.);
                let ridge = (a * 14. + 0.61 * (3. * a).sin()).cos();
                let fringe = if long {
                    0.635 + 0.285 * sn + 0.035 * (4. * a).cos()
                } else {
                    0.53 + 0.045 * sn - 0.044 * (5. * a).cos()
                };
                let line = if long {
                    -0.79 - 0.31 * cs + 0.048 * sn
                } else {
                    -0.49 - 0.16 * cs - 0.052 * (a * 4.).cos()
                };
                let end = fringe + (line - fringe) * sides + 0.024 * ridge;
                let crown = 1.22 + 0.10 * volume;
                // Continue the crown along its tangent at the temple. A
                // linear drop from the part would cut across the skull.
                let arc = t * ((end.max(0.) / crown).acos() - end.min(0.) / crown);
                let theta = arc.min(PI * 0.5);
                let y = crown * (theta.cos() - (arc - theta));
                let drop = ease((0.42 - y) / 1.31);
                let turn = if long { 0.155 * drop } else { 0.21 * drop };
                let groove = 0.043 * ridge + 0.018 * (a * 7.).cos();
                let radius = theta.sin() * (1.31 + 0.14 * volume + groove - turn);
                // Offset the crown and sweep the fibres diagonally from
                // the part, fading the twist before reaching the fringe.
                let sweep = if long { 0.57 } else { 0.22 };
                let angle =
                    a + (1. - t) * (sweep * front + 0.08 * sn) + 0.045 * sn * (TAU * t).sin();
                let mut p = Vec3::new(
                    radius * angle.sin() + parting * (1. - t).powi(2),
                    y,
                    radius * angle.cos(),
                );
                if i > rows {
                    let folded = i == rows + 2;
                    // Roll under at the nape, leaving a narrow return by
                    // the eyes where the tips must clear a moving lid.
                    let nape = ease((0.17 - cs) / 0.52);
                    let inside = if folded { 0.942 - 0.32 * nape } else { 0.973 };
                    p.x *= inside;
                    p.z *= inside;
                    p.y += if folded {
                        0.046 * sides + 0.15 * nape
                    } else {
                        -0.034
                    };
                }
                // Fold the strip at the centre seam. V follows the fall
                // below the crown, pinning the entire fringe to the head.
                vertex(
                    part,
                    self.world(p),
                    [
                        (2. * j as f32 / n as f32 - 1.).abs(),
                        t * (0.53 + 0.47 * sides),
                    ],
                );
                if i > 0 {
                    let a = (i - 1) * n + j;
                    let b = (i - 1) * n + (j + 1) % n;
                    if i > 1 {
                        part.indices.extend([a, a + n, b]);
                    }
                    part.indices.extend([b, a + n, b + n]);
                }
            }
        }
        // The far temple is seen from inside on a three-quarter turn.
        part.material["doubleSided"] = json!(true);
        part.material["studioFreeLocks"] = json!([0, part.positions.len()]);
    }
}

impl Head {
    /// A cropped bowl with a broken fringe, a shallow whorl just off
    /// centre, and a longer, tucked edge behind the ears.
    pub(super) fn bowl(&self, parts: &mut [NativePart]) {
        let count = 32;
        for i in 0..count {
            let a = TAU * (i as f32 + 0.25) / count as f32;
            let ripple = (7. * a + 0.5).sin();
            let side = ((0.82 - a.cos()) / 0.70).clamp(0., 1.);
            let back = (-a.cos()).max(0.);
            let end = 1.115
                + 0.042 * ripple
                + 0.045 * (3. * a).sin()
                + 0.32 * side * side * (3. - 2. * side)
                + 0.65 * back;
            let root = Vec3::new(-0.12, 0.89, -0.14);
            let tone = [2, 1, 2, 3, 2, 1, 3, 2][i % 8];
            self.lock(&mut parts[tone], 23, |t| {
                let arch = (PI * t).sin();
                let theta = t * end;
                let angle = a + 0.33 * (1. - t) + 0.045 * ripple * arch;
                let direction = scalp(angle, theta);
                // Start inside the fitted shell and roll the very tips back
                // in. Only the central sweep responds to the volume slider.
                let lift = (0.084 + 0.022 * ripple) * self.width * arch;
                let roll = 0.075 * t.powi(10);
                let point = (direction * (1.035 + lift - roll)).lerp(root, (1. - t).powi(4));
                let width =
                    (0.048 + 0.094 * theta.sin() + 0.009 * ripple) * (1. - 0.60 * t.powi(12));
                (point, width)
            });
        }
    }
}
