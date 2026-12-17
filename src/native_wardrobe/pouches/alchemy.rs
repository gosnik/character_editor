use super::*;

// The long coat is cut over the shirt and its normal trouser belt.
// Fit the alchemist's strap to the outside of the finished coat instead.
// Measure at the waist only, excluding sleeves and the flared tails.
pub(super) fn over_coat(parts: &mut [NativePart]) {
    let Some(coat) = parts.iter().find(|p| p.name == "guild_coat_0") else {
        return;
    };
    let Some(belt) = parts
        .iter()
        .find(|p| p.name == "belt_0" && !p.positions.is_empty())
    else {
        return;
    };
    let (lo, hi) = belt.positions.iter().map(|&p| Vec3::from(p)).fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(a, b), p| (a.min(p), b.max(p)),
    );
    let center = 0.5 * (lo + hi);
    let half = hi - center;
    let mut extent = half;
    let mut back = half.z;
    for &v in &coat.positions {
        let p = Vec3::from(v) - center;
        if p.y.abs() < half.y + 0.18 && p.x.abs() < half.x * 1.37 {
            // A high, narrow sash sits above the expanding hip panels.
            if (0.10..0.40).contains(&p.y) {
                extent.x = extent.x.max(p.x.abs());
            }
            extent.z = extent.z.max(p.z);
            back = back.max(-p.z);
        }
    }
    for part in parts
        .iter_mut()
        .filter(|p| matches!(p.name.as_str(), "belt_0" | "belt_1"))
    {
        for v in &mut part.positions {
            let mut p = Vec3::from(*v) - center;
            p.y = p.y * 0.64 + 0.16;
            p.x *= (extent.x + 0.15) / half.x;
            p.z *= (if p.z > 0. {
                extent.z + 0.25
            } else {
                back + 0.12
            }) / half.z;
            *v = (center + p).to_array();
        }
    }
}

impl Frame {
    // Both sides have a belt-skinned hanger and two leather pieces.
    // All of the bottles share a single opaque jewel material.
    pub(super) fn alchemy(
        &self,
        leather: &mut NativePart,
        brass: &mut NativePart,
        glass: &mut NativePart,
        book: bool,
    ) {
        let hanger = Self {
            pitch: 0.,
            skirt: false,
            ..*self
        };
        hanger.shape(leather, [0., 0., 0.22], [0.46, 0.36, 0.46], 0., false);
        // Hang the spine closer to the buckle so the wide cuff
        // can swing past the outer corners at the end of a run cycle.
        let mut frame = *self;
        if book {
            frame.origin -= frame.right * (0.36 * frame.scale);
        }
        let pad = |m: &mut NativePart, p, d, a| frame.shape(m, p, d, a, false);
        let disk = |m: &mut NativePart, p, d| frame.shape(m, p, d, 0., true);
        if book {
            // Gilt page edges between leather boards, with a raised spine.
            pad(leather, [0., -0.46, 0.41], [0.88, 1.12, 0.18], 0.);
            pad(brass, [0., -0.46, 0.54], [0.82, 1.04, 0.19], 0.);
            pad(leather, [0., -0.46, 0.68], [0.89, 1.12, 0.14], 0.);
            pad(brass, [0.37, -0.46, 0.59], [0.095, 1.1, 0.35], 0.);
            for y in [-0.03, -0.89] {
                pad(brass, [0., y, 0.748], [0.78, 0.052, 0.042], 0.);
            }
            // A gold compass rose frames the inset cabochon.
            for i in 0..4 {
                let a = (i as f32 + 0.5) * TAU / 4.;
                pad(
                    brass,
                    [-0.18 * a.sin(), -0.46 + 0.18 * a.cos(), 0.755],
                    [0.40, 0.043, 0.045],
                    a,
                );
            }
            disk(brass, [0., -0.46, 0.76], [0.29, 0.29, 0.07]);
            disk(glass, [0., -0.46, 0.80], [0.205, 0.205, 0.10]);
        } else {
            // Two unequal drops on a riveted yoke. The necks enter the
            // yoke and the shoulders of the glass meet the crimped rims.
            pad(leather, [0., -0.14, 0.41], [0.94, 0.33, 0.19], -0.08);
            pad(leather, [0., -0.05, 0.52], [0.21, 0.43, 0.12], 0.);
            disk(brass, [0., -0.08, 0.59], [0.128, 0.128, 0.065]);
            for (x, y, r) in [(-0.25, -0.62, 0.235), (0.245, -0.85, 0.30)] {
                pad(
                    brass,
                    [x, (y + r - 0.11) * 0.5, 0.54],
                    [0.14, -y - r + 0.02, 0.14],
                    0.,
                );
                pad(brass, [x, -0.115, 0.54], [0.235, 0.13, 0.21], 0.);
                disk(glass, [x, y, 0.55], [2. * r, 2.13 * r, 1.62 * r]);
                pad(
                    brass,
                    [x, y + 0.85 * r, 0.55],
                    [1.26 * r, 0.115, 1.10 * r],
                    0.,
                );
                if !self.low {
                    pad(
                        brass,
                        [x, y - 0.12 * r, 0.55],
                        [2.04 * r, 0.038, 1.69 * r],
                        0.,
                    );
                    disk(
                        brass,
                        [x, y - 0.12 * r, 0.55 + 0.82 * r],
                        [0.09, 0.09, 0.052],
                    );
                }
            }
        }
    }
}
