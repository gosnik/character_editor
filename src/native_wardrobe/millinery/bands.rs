//! Open headwear. The wrap rises from the nape to the front hairline.
//! Only the locks crossing that strip are tucked, leaving the crown free.
use super::{Frame, NativePart, bead, loft, polar, vertex};
use bevy::prelude::{Quat, Vec3};
use serde_json::json;
use std::f32::consts::{PI, TAU};

fn line(a: f32) -> f32 {
    0.24 + 0.46 * a.cos()
}

fn nape(a: f32) -> f32 {
    // Start easing over the ear, before the widest part of the skull.
    // A late transition can press the cap through a child's temple.
    let back = ((0.22 - a.cos()) * 1.9).clamp(0., 1.);
    0.055 * back * back * (3. - 2. * back)
}

fn wrap(a: f32, dy: f32, dr: f32) -> Vec3 {
    let h = line(a) + dy;
    polar(
        a,
        0.964 + nape(a) - 0.20 * h.max(0.).powi(3) + dr,
        h,
    )
}

pub(super) fn fit<'a>(
    f: &Frame,
    body: &NativePart,
    hair: impl Iterator<Item = &'a mut NativePart>,
    floor: f32,
    id: &str,
    [cloth, trim, gold]: [&mut NativePart; 3],
) {
    let size = match id {
        "pearl_band" => 0.065,
        "twist_band" => 0.19,
        "pantry_bow" => 0.145,
        _ => 0.105,
    };
    let mut slack = [0.11_f32; 32];
    // Measure the space behind the ribbon around the temples. The body
    // and hair share a radial envelope, including the return at the rim.
    let mut measure = |positions: &[[f32; 3]]| {
        for &v in positions {
            let p = (Vec3::from(v) - f.center) / f.size;
            if p.y < -0.7 || p.y > 1.2 {
                continue;
            }
            let a = p.x.atan2(p.z);
            let dy = p.y - line(a);
            if dy.abs() > size + 0.12 {
                continue;
            }
            let bucket = (a * 32. / TAU).round() as i32;
            let rim = wrap(a, dy, -0.026);
            let gap = rim.x.hypot(rim.z) - p.x.hypot(p.z);
            let slot = &mut slack[bucket.rem_euclid(32) as usize];
            *slot = slot.min((gap - 0.015).max(0.));
        }
    };
    measure(&body.positions);
    for locks in hair {
        let cap = locks.material["studioFibre"] == "cap";
        let cameo = !cap && locks.name.starts_with("hair:sculpt_cameo_");
        let layered = !cap && (locks.name.starts_with("hair:sculpt_curtains_")
            || locks.name.starts_with("hair:sculpt_cameo_"));
        // On the reduced mesh a broad wave can span the rolled hem
        // between two rings. Reserve room behind the ears for that chord.
        let broad_wave = f.sides < 48 && !cap && locks.name.starts_with("hair:sculpt_mane_");
        let tail = crate::native_locks::scout_tail(locks);
        let end = tail.unwrap_or(locks.positions.len());
        for v in &mut locks.positions[..end] {
            let mut p = (Vec3::from(*v) - f.center) / f.size;
            let a = p.x.atan2(p.z);
            let height = p.y - line(a);
            let dy = height.abs();
            // Give the swept layers a longer transition at the nape. A
            // sudden release makes the entire back flare at one height.
            // Keep the forehead and the ribbon contact strip unchanged.
            let back = if layered { ((0.65 - a.cos()) / 0.65).clamp(0., 1.) } else { 0. };
            let back = back * back * (3. - 2. * back);
            let t = if height > 0. {
                ((size + 1.4 - dy) / 1.02).clamp(0., 1.)
            } else {
                ((size + 0.82 + 0.30 * back - dy) / (0.52 + 0.50 * back)).clamp(0., 1.)
            };
            let r = p.x.hypot(p.z);
            // Keep depth between neighbouring locks instead of projecting
            // every curl onto the same cylinder. Release the crown gradually.
            let release = ((height - size - 0.12) / 0.72).clamp(0., 1.);
            // Let the tucked locks use the same extra room as the band.
            // Otherwise its underside presses the roots through the scalp.
            // Release the updo lining below the rolled hem. Otherwise
            // the compression carries down to the top of the ear, which
            // can poke through a swept-back style in three-quarter view.
            let below = if cap && matches!(locks.name.as_str(), "hair:sculpt_cameo_0" | "hair:sculpt_chignon_0" | "hair:sculpt_scout_0") {
                ((-height - size - 0.095) / 0.22).clamp(0., 1.)
            } else {
                0.
            };
            let ear = below * below * (3. - 2. * below) * a.sin().powi(4);
            let ease = if broad_wave { 0.32 } else { 1. };
            // Let the lock ridges emerge above the lining just below the
            // rolled hem, rather than disappearing behind the smooth cap.
            let below_band = ((-height - size - 0.065) / 0.42).clamp(0., 1.);
            let ridge = 0.085 * back * below_band * below_band * (3. - 2. * below_band);
            // Below the ribbon the swept locks should cover their lining.
            // Let the ridges round out over the ear as the band releases,
            // leaving the edge in contact and the part untouched.
            let temple = if cameo {
                let free = ((-height - size - 0.04) / 0.24).clamp(0., 1.);
                0.11 * free * free * (3. - 2. * free) * a.sin().powi(4)
            } else { 0. };
            let limit = 0.924 + ridge + temple + ease * nape(a) - 0.20 * p.y.clamp(0., 1.).powi(3)
                + 0.22 * release * release * (3. - 2. * release) + 0.055 * ear;
            let excess = (r - limit + 0.14).max(0.);
            // The cap is a fitted surface. Only loose fibres need the
            // extra compression that separates overlapping locks.
            let allowed = if cap {
                r.min(limit)
            } else {
                r - excess * excess / (excess + 0.14)
            };
            if t > 0. && r > allowed {
                let factor = 1. - t * t * (3. - 2. * t) * (1. - allowed / r);
                p.x *= factor;
                p.z *= factor;
                *v = f.at(p).to_array();
            }
        }
        measure(&locks.positions[..end]);
        if tail.is_none() && locks.material["studioFreeLocks"].is_array() {
            locks.material["studioHatLine"] = json!((f.center.y - floor) * 0.1);
        }
    }

    // The rolled edges return inside the band. The wider turban folds
    // feed into a gathered centre instead of crossing through one another.
    let twist = id == "twist_band";
    let width = |a: f32| {
        if twist {
            size * (1. - 0.55 * a.cos().max(0.).powi(14))
        } else {
            size
        }
    };
    let profile = [
        (-1., -0.026),
        (-1., 0.),
        (-0.9, 0.018),
        (-0.6, 0.03),
        (-0.28, 0.017),
        (0., 0.037),
        (0.28, 0.017),
        (0.6, 0.03),
        (0.9, 0.018),
        (1., 0.),
        (1., -0.026),
        (-1., -0.026),
    ];
    loft(cloth, f, f.sides, profile.len() as u32, |i, a| {
        let (t, dr) = profile[i as usize];
        wrap(a, width(a) * t, dr)
    });
    for side in [-1., 1.] {
        loft(trim, f, f.sides, 3, |i, a| {
            let t = if twist {
                0.51 + 0.26 * (a * 2.).sin() * side
            } else {
                0.86
            };
            wrap(
                a,
                side * (width(a) * t + (i as f32 - 1.) * 0.012),
                if i == 1 { 0.039 } else { 0.029 },
            )
        });
    }
    match id {
        "pearl_band" => {
            // Use faceted spacers, with fewer pearls at distance.
            let count = if f.sides < 48 { 5 } else { 8 };
            let step = 1.36 / count as f32;
            for i in -count..=count {
                let a = i as f32 * step;
                let radius = 0.057 - a.abs() * 0.012;
                pearl(
                    trim,
                    f,
                    wrap(a, 0., 0.052),
                    radius,
                    if count == 5 { 6 } else { 9 },
                );
                if i < count {
                    pearl(gold, f, wrap(a + 0.5 * step, 0., 0.045), 0.022, 5);
                }
            }
        }
        "twist_band" => {
            let c = wrap(0., 0., 0.043);
            for side in [-1., 1.] {
                bead(
                    cloth,
                    f,
                    c + Vec3::X * side * 0.06,
                    Vec3::new(0.115, 0.18, 0.086),
                    Quat::from_rotation_z(side * -0.53),
                );
            }
            bead(
                gold,
                f,
                c + Vec3::Z * 0.073,
                Vec3::new(0.075, 0.096, 0.033),
                Quat::IDENTITY,
            );
            bead(
                trim,
                f,
                c + Vec3::Z * 0.096,
                Vec3::new(0.048, 0.066, 0.031),
                Quat::IDENTITY,
            );
        }
        _ => bow(f, id == "pantry_bow", cloth, trim, gold),
    }
    // Keep a continuous contour and carry the trim with its backing.
    let ease = |i: usize| {
        slack[i % 32]
            .min(slack[(i + 31) % 32])
            .min(slack[(i + 1) % 32])
    };
    for part in [cloth, trim, gold] {
        for v in &mut part.positions {
            let p = (Vec3::from(*v) - f.center) / f.size;
            let a = p.x.atan2(p.z);
            let u = (a / TAU + 1.) * 32.;
            let i = u.floor() as usize;
            let amount = (ease(i) + u.fract() * (ease(i + 1) - ease(i))) * a.sin().powi(2);
            *v = f.at(p - polar(a, amount, 0.)).to_array();
        }
    }
}

fn pearl(part: &mut NativePart, f: &Frame, c: Vec3, r: f32, n: u32) {
    let start = part.positions.len() as u32;
    let rows = if n > 6 { 5 } else { 3 };
    loft(part, f, n, rows, |i, a| {
        let v = (i as f32 / (rows - 1) as f32 - 0.5) * PI * 0.78;
        c + polar(a, v.cos(), v.sin()) * r
    });
    let end = start + (rows - 1) * (n + 1);
    for j in 1..n - 1 {
        part.indices
            .extend([start, start + j + 1, start + j, end, end + j, end + j + 1]);
    }
}

fn bow(
    f: &Frame,
    side: bool,
    cloth: &mut NativePart,
    trim: &mut NativePart,
    gold: &mut NativePart,
) {
    let a = if side { 0.67 } else { -0.10 };
    let c = wrap(a, 0.055, 0.083);
    let rotate =
        Quat::from_rotation_y(a * 0.82) * Quat::from_rotation_z(if side { -0.39 } else { 0.08 });
    let n = if f.sides < 48 { 12 } else { 22 };
    for sign in [-1., 1.] {
        // A folded ribbon, pinched into the knot and rolled at the far end.
        let loop_point = |u: f32, v: f32| {
            let w = 0.045 + 0.115 * u;
            let y = 0.29 * u + w * v + 0.035 * (PI * u).sin();
            let x = 0.046 + 0.415 * u - 0.065 * u * v;
            let z = 0.035 + 0.052 * (PI * u).sin() + 0.023 * (TAU * v).cos() * (1. - u);
            Vec3::new(sign * x, y, z)
        };
        loft(cloth, f, n, 7, |i, theta| {
            let v = i as f32 / 3. - 1.;
            let u = 0.5 - 0.5 * theta.cos();
            c + rotate * (loop_point(u, v) + Vec3::Z * (0.072 * theta.sin()))
        });
        for edge in [-1., 1.] {
            loft(trim, f, n, 2, |i, theta| {
                let u = 0.5 - 0.5 * theta.cos();
                c + rotate
                    * (loop_point(u, edge * (1. - i as f32 * 0.115))
                        + Vec3::Z * (0.072 * theta.sin())
                        + Vec3::Y * (edge * 0.004))
            });
        }
        if !side {
            // Place spots directly on the front arc of the folded ribbon.
            let front = |u: f32, v: f32| {
                let depth = 0.144 * (u * (1. - u)).sqrt();
                c + rotate * (loop_point(u, v) + Vec3::Z * (depth + 0.009))
            };
            for (u, v) in [
                (0.34, 0.),
                (0.54, 0.44),
                (0.58, -0.45),
                (0.76, 0.),
                (0.88, 0.54),
                (0.90, -0.54),
            ] {
                let first = trim.positions.len() as u32;
                let count = if f.sides < 48 { 6 } else { 9 };
                vertex(trim, f.at(front(u, v)), [0.5, 0.5]);
                for j in 0..count {
                    let (y, x) = (TAU * j as f32 / count as f32).sin_cos();
                    vertex(
                        trim,
                        f.at(front(u + sign * 0.049 * x, v + 0.17 * y)),
                        [x * 0.5 + 0.5, y * 0.5 + 0.5],
                    );
                    trim.indices
                        .extend([first, first + 1 + j, first + 1 + (j + 1) % count]);
                }
            }
        }
        // The free ends fall to either side with a V cut at each tip.
        loft(cloth, f, 8, 8, |i, theta| {
            let v = theta.cos();
            let t = i as f32 / 7.;
            let u = t * (1. - 0.21 * (1. - v.abs()) * t.powi(3));
            c + rotate
                * Vec3::new(
                    sign * (0.025 + 0.42 * u),
                    0.023 - 0.125 * u + (0.036 + 0.067 * u) * v,
                    0.055 + 0.017 * theta.sin() - 0.032 * (PI * u).sin(),
                )
        });
    }
    bead(
        trim,
        f,
        c + Vec3::Z * 0.052,
        Vec3::new(0.118, 0.138, 0.092),
        rotate,
    );
    bead(
        gold,
        f,
        c + Vec3::Z * 0.132,
        Vec3::new(0.048, 0.061, 0.031),
        rotate,
    );
}
