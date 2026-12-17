//! Keep the waist, opening and piping intact. Only collapse vertical
//! midpoints where the fitted cloth and its skinning are locally linear.
use super::*;
use bevy::prelude::{Vec2, Vec3};

const WIDTH: usize = 73;
const HEIGHT: usize = 25;

pub(crate) fn reduce(part: &mut NativePart, rig: Option<&crate::native_rig::NativeRig>) {
    let Some(id) = part.name.strip_suffix("_1") else {
        return;
    };
    if !has_tails(id)
        || part
            .material
            .get("fitSkinWeightSmoothingIterations")
            .is_some()
    {
        return;
    }
    let n = WIDTH * HEIGHT;
    if part.positions.len() != n
        || part.refs.len() != n
        || part.ref_weights.len() != n
        || part.uvs.len() != n
        || part.indices.len() != (WIDTH - 1) * (HEIGHT - 1) * 6
    {
        return;
    }
    // A replacement block may have a different seam or winding.
    for (k, cell) in part.indices.chunks_exact(6).enumerate() {
        let a = (k + k / (WIDTH - 1)) as u32;
        let b = a + WIDTH as u32;
        if cell != [b, b + 1, a + 1, b, a + 1, a] {
            return;
        }
    }
    let skin = rig.map(|r| r.skin_part(part));
    let flat = |i: usize| {
        let rows = [i - WIDTH, i, i + WIDTH];
        let [a, b, c] = rows.map(|v| Vec3::from(part.positions[v]));
        let [u, v, w] = rows.map(|v| Vec2::from(part.uvs[v]));
        if b.distance_squared((a + c) * 0.5) > 0.0003_f32.powi(2)
            || v.distance_squared((u + w) * 0.5) > 1e-10
        {
            return false;
        }
        let Some((joints, weights)) = &skin else {
            return true;
        };
        // Bound the change in each joint's contribution even at full bend.
        rows.into_iter().all(|v| {
            joints[v].into_iter().all(|joint| {
                let [a, b, c] = rows.map(|k| {
                    joints[k]
                        .iter()
                        .position(|&j| j == joint)
                        .map_or(0., |r| weights[k][r])
                });
                (b - 0.5 * (a + c)).abs() < 0.002 && (a - c).abs() < 0.025
            })
        })
    };
    let mut faces = Vec::with_capacity(part.indices.len());
    for row in (1..HEIGHT - 1).step_by(2) {
        let mut skip = [false; WIDTH];
        for (col, value) in skip.iter_mut().enumerate().take(WIDTH - 1).skip(1) {
            *value = flat(row * WIDTH + col);
        }
        for col in 0..WIDTH - 1 {
            let m = (row * WIDTH + col) as u32;
            let t = m - WIDTH as u32;
            let b = m + WIDTH as u32;
            // Share the same decision on both sides of a column. Fan
            // the transition into the retained edge to avoid T junctions.
            match (skip[col], skip[col + 1]) {
                (true, true) => faces.extend([b, b + 1, t + 1, b, t + 1, t]),
                (true, false) => faces.extend([b, b + 1, m + 1, b, m + 1, t, t, m + 1, t + 1]),
                (false, true) => faces.extend([m, t + 1, t, b, b + 1, m, m, b + 1, t + 1]),
                (false, false) => {
                    faces.extend([m, m + 1, t + 1, m, t + 1, t, b, b + 1, m + 1, b, m + 1, m])
                }
            }
        }
    }
    if faces.len() < part.indices.len() {
        part.indices = faces;
        knits::compact(part);
    }
}
