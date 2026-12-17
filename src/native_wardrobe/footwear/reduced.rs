//! Reduce complete swept rings after fitting. The sole profile and period
//! straps have already sampled the original last. Keep every material rim
//! and use source vertices (including their UVs and skin references) verbatim.
use super::*;

// Distances here are metres, after the conversion to the game rig.
const UPPER_ERROR: f32 = 0.0016;
const TRIM_ERROR: f32 = 0.0014;

pub(crate) fn reduce(part: &mut NativePart, rig: Option<&crate::native_rig::NativeRig>) {
    let Some((shoe, _)) = part.name.rsplit_once('_') else {
        return;
    };
    if !matches!(
        period::block(shoe),
        "oxfords" | "loafers" | "sneakers" | "heels" | "combat_boots"
    ) {
        return;
    }
    let n = part.positions.len();
    if part.refs.len() != n || part.ref_weights.len() != n || part.uvs.len() != n {
        return;
    }
    let skin = rig.map(|rig| rig.skin_part(part));
    let mut faces = part.indices.as_slice();
    let mut output = Vec::with_capacity(faces.len());
    // A material can contain many independent tubes of differing widths.
    // If a section isn't built exclusively from these rings (e.g. capped
    // straps), leave the entire section alone.
    while !faces.is_empty() {
        let Some(&end) = faces.get(5) else { return };
        let start = faces[0];
        let Some(width @ 4..=36) = end.checked_sub(start) else {
            return;
        };
        let mut last = start;
        let mut anchor = start;
        let mut rows = 0;
        while faces.first() == Some(&last) {
            let Some(row) = faces.get(..6 * width as usize) else {
                return;
            };
            if last as usize + 2 * width as usize > n {
                return;
            }
            for (column, quad) in row.chunks_exact(6).enumerate() {
                let a = last + column as u32;
                let b = last + (column as u32 + 1) % width;
                if quad != [a, b, b + width, a, b + width, a + width] {
                    return;
                }
            }
            faces = &faces[row.len()..];
            last += width;
            rows += 1;
            // A two-row chord may replace the middle ring only if every
            // column stays close to its fitted point. Never skip neighbours.
            if rows == 1
                && faces.first() == Some(&last)
                && last as usize + 2 * width as usize <= n
                && flat_ring(&part.positions, last as usize, width as usize)
                && skin.as_ref().is_none_or(|(joints, weights)| {
                    smooth_weights(joints, weights, last as usize, width as usize)
                })
            {
                continue;
            }
            for k in 0..width {
                let next = (k + 1) % width;
                output.extend_from_slice(&[
                    anchor + k,
                    anchor + next,
                    last + next,
                    anchor + k,
                    last + next,
                    last + k,
                ]);
            }
            anchor = last;
            rows = 0;
        }
    }
    if output.len() < part.indices.len() {
        part.indices = output;
        knits::compact(part);
    }
}

fn flat_ring(points: &[[f32; 3]], row: usize, width: usize) -> bool {
    let tolerance = if width == 36 { UPPER_ERROR } else { TRIM_ERROR };
    (row..row + width).all(|i| {
        let a = Vec3::from(points[i - width]);
        let b = Vec3::from(points[i]);
        let c = Vec3::from(points[i + width]);
        b.distance_squared((a + c) * 0.5) <= tolerance * tolerance && (b - a).dot(c - b) > 0.
    })
}

// A smooth leather panel can still flex sharply at the toe or ankle.
// Check joint influences by ID, since their ranking changes along a row.
fn smooth_weights(joints: &[[u16; 4]], weights: &[[f32; 4]], row: usize, width: usize) -> bool {
    (row..row + width).all(|i| {
        let rows = [i - width, i, i + width];
        rows.into_iter().all(|v| {
            joints[v].into_iter().all(|joint| {
                let [a, b, c] = rows.map(|r| {
                    joints[r]
                        .iter()
                        .position(|&j| j == joint)
                        .map_or(0., |k| weights[r][k])
                });
                (b - 0.5 * (a + c)).abs() < 0.025
            })
        })
    })
}
