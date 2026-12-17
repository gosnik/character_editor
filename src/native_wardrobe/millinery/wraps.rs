//! Closed kerchief and folded wraps in the same head frame as fitted hats.
use super::{Design, Frame, NativePart, PI, Quat, TAU, Vec3, bead, loft, polar, vertex};

// A narrow rolled hem sits above the brows. Gathers run from the edge
// toward the tied end. The top ring closes over a single shared pole.
fn cloth(d: &Design, a: f32, t: f32) -> Vec3 {
    let wave = (PI * t).sin();
    let folds = match d.id {
        "kerchief_wrap" => 0.046 * (9. * a + 2. * t).cos() + 0.014,
        "twist_wrap" => 0.094 + 0.036 * (13. * t + a.sin() * 3.).cos(),
        _ => 0.052 + 0.055 * (7. * a - t * 4.).cos(),
    };
    let rise = 0.15 + 0.335 * a.cos() + 0.073 * a.sin();
    let back = (-a.cos() * 2.6).clamp(0., 1.);
    let rim = 0.966 + 0.06 * back * back * (3. - 2. * back);
    let r = (1. - t.powi(3)).sqrt() * (rim + wave * folds);
    polar(a, r, rise + (d.height - rise) * t)
}

// A tapered length of folded cloth. Vary both the cross section and
// centreline so the two pointed ends turn away from one another.
fn tie(m: &mut NativePart, f: &Frame, origin: Vec3, turn: Quat, side: f32) {
    let n = if f.sides < 48 { 8 } else { 14 };
    let rows = if f.sides < 48 { 8 } else { 13 };
    loft(m, f, n, rows, |i, a| {
        let t = i as f32 / (rows - 1) as f32;
        let w = (0.025 + 0.133 * (PI * t).sin().max(0.).sqrt()) * (1. - 0.66 * t.powi(6));
        let x = w * a.sin();
        let y = if side < 0. { 0.43 } else { 0.59 };
        origin
            + turn
                * Vec3::new(
                    side * (0.29 * t + 0.14 * t * t) + x,
                    y * t + 0.053 * (PI * t).sin(),
                    0.11 * (PI * t).sin()
                        + 0.042 * a.cos() * (1. - 0.8 * t)
                        + x * (2. * t).sin() * side,
                )
    });
}

pub(super) fn fit<'a>(
    d: &Design,
    f: &Frame,
    body: &NativePart,
    hair: impl Iterator<Item = &'a mut NativePart>,
    floor: f32,
    [shell, band, pin]: [&mut NativePart; 3],
) {
    // Fit the return of the hem to the outermost tucked lock or skin.
    // Neighbouring sectors share their minimum allowance so a curl that
    // crosses a sector boundary cannot poke through the adjoining fold.
    // Coarse hair triangles can bridge the rim without a vertex near it.
    // Keep more space under the longer chords of the reduced mesh.
    let mut slack = [if f.sides < 48 { 0.018_f32 } else { 0.12 }; 32];
    let mut measure = |part: &NativePart| {
        for &v in &part.positions {
            let p = (Vec3::from(v) - f.center) / f.size;
            if !(-0.4..0.95).contains(&p.y) {
                continue;
            }
            let a = p.x.atan2(p.z);
            let hem = cloth(d, a, 0.);
            if !(-0.12..0.46).contains(&(p.y - hem.y)) {
                continue;
            }
            let bucket = (32. * a / TAU).round() as i32;
            let gap = hem.x.hypot(hem.z) - p.x.hypot(p.z);
            let slot = &mut slack[bucket.rem_euclid(32) as usize];
            *slot = slot.min((gap - 0.029).max(0.));
        }
    };
    measure(body);
    for lock in hair {
        f.tuck(lock, floor, d);
        measure(lock);
    }
    let rows = if f.sides < 48 { 12 } else { 19 };
    loft(shell, f, f.sides, rows, |i, a| {
        let t = (i as f32 / rows as f32 * PI * 0.5).sin();
        cloth(d, a, t)
    });
    let end = shell.positions.len() as u32 - f.sides - 1;
    let pole = shell.positions.len() as u32;
    vertex(shell, f.at(Vec3::Y * d.height), [0.5, 1.]);
    for j in 0..f.sides {
        shell.indices.extend([end + j, end + j + 1, pole]);
    }

    let twist = d.id == "twist_wrap";
    let kerchief = d.id == "kerchief_wrap";
    let angle = if twist {
        0.
    } else if kerchief {
        0.50
    } else {
        -0.74
    };
    for layer in 0..if twist { 2 } else { 1 } {
        // The upper fold crosses over the first, revealing a wedge of
        // the contrasting fabric at the front.
        let m = if layer == 0 { &mut *band } else { &mut *shell };
        loft(m, f, f.sides, 7, |i, a| {
            let (s, r) = [
                (0., -0.008),
                (0., 0.015),
                (0.09, 0.044),
                (0.52, 0.068),
                (0.91, 0.043),
                (1., 0.014),
                (1., -0.008),
            ][i as usize];
            let t = if twist {
                let slope = if layer == 0 { 1. } else { -1. };
                0.18 + slope * 0.18 * a.sin() + s * 0.31
            } else if kerchief {
                s * 0.19
            } else {
                s * (0.30 + 0.14 * (a - angle).sin())
            };
            cloth(d, a, t) + polar(a, r + layer as f32 * 0.063, 0.)
        });
    }
    let turn = Quat::from_rotation_y(angle);
    let anchor = cloth(d, angle, if twist { 0.27 } else { 0.12 })
        + polar(angle, if twist { 0.13 } else { 0.06 }, 0.);
    if kerchief {
        for side in [-1., 1.] {
            tie(shell, f, anchor, turn, side);
        }
        bead(band, f, anchor, Vec3::new(0.14, 0.12, 0.11), turn);
    } else if !twist {
        for i in 0..8 {
            let a = TAU * i as f32 / 8.;
            let offset = Vec3::new(0.145 * a.cos(), 0.155 * a.sin(), 0.06);
            bead(
                band,
                f,
                anchor + turn * offset,
                Vec3::new(0.152, 0.093, 0.065),
                turn * Quat::from_rotation_z(a + 0.43),
            );
        }
    } else {
        bead(
            band,
            f,
            anchor,
            Vec3::new(0.115, 0.212, 0.09),
            turn * Quat::from_rotation_z(-0.26),
        );
    }
    bead(
        pin,
        f,
        anchor + turn * Vec3::Z * 0.104,
        Vec3::new(0.073, 0.082, 0.047),
        turn,
    );

    let limit = |i: usize| {
        slack[i % 32]
            .min(slack[(i + 1) % 32])
            .min(slack[(i + 31) % 32])
    };
    for part in [shell, band, pin] {
        for v in &mut part.positions {
            let p = (Vec3::from(*v) - f.center) / f.size;
            let a = p.x.atan2(p.z);
            let u = (a / TAU + 1.) * 32.;
            let i = u.floor() as usize;
            let gap = limit(i) + (limit(i + 1) - limit(i)) * u.fract();
            // The back hem crosses free locks below the tuck line. Keep
            // the full nape radius over moving ends between sampled vertices.
            let side = (1. + 1.8 * a.cos()).clamp(0., 1.);
            let gap = gap * side * side * (3. - 2. * side);
            let fade = (1. - (p.y - cloth(d, a, 0.).y) / 0.53).clamp(0., 1.);
            *v = f
                .at(p - polar(a, gap * fade * fade * (3. - 2. * fade), 0.))
                .to_array();
        }
    }
}
