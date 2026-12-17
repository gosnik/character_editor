//! Fit eyebrow cards over the enlarged hm08 sockets. The authored brow
//! curve and angle still come from the proxy. Relocate its support on the
//! forehead so the brow follows expressions without riding the upper lid.
use crate::native_character::NativePart;
use bevy::prelude::Vec3;

pub(super) fn fit(
    parts: &mut [NativePart],
    coords: &[[f32; 3]],
    faces: &[u32],
    amount: f32,
    height: f32,
    plush: bool,
    inner_lift: f32,
) {
    if amount <= 0. {
        return;
    }
    let Some(eyes) = parts.iter().find(|part| part.name == "Eyes") else {
        return;
    };
    let (lo, hi) = eyes
        .positions
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p[1]), hi.max(p[1]))
        });
    let radius = (hi - lo) * 0.5;
    if !(radius > 0. && radius.is_finite()) {
        return;
    }
    let Some(brow) = parts.iter_mut().find(|part| part.name == "Eyebrows") else {
        return;
    };
    // Scale with the fitted eyeball rather than the resident's height. Keep
    // the brow shape, asymmetry and deliberate vertical sculpt edits intact.
    // Long card triangles can cut through the convex outer brow even
    // when all corners clear it. Fit midpoints to that curvature too.
    crate::native_character::subdivide(brow);
    let crest = if plush {
        Some(round_arch(brow, radius * amount))
    } else {
        None
    };
    if inner_lift > 0. {
        // Raise the inner ends independently of the expression. Fade to
        // zero before the peak so the outer tilt still belongs to the cut.
        let mut bounds = [(f32::INFINITY, f32::NEG_INFINITY); 2];
        for &[x, _, _] in &brow.positions {
            let (lo, hi) = &mut bounds[usize::from(x > 0.)];
            *lo = lo.min(x.abs());
            *hi = hi.max(x.abs());
        }
        for [x, y, _] in &mut brow.positions {
            let (lo, hi) = bounds[usize::from(*x > 0.)];
            let t = ((x.abs() - lo) / ((hi - lo) * 0.64).max(1e-6)).clamp(0., 1.);
            *y += (1. - t * t * (3. - 2. * t)) * inner_lift * radius * amount;
        }
    }
    // The native sculpt moves the ridge and the lid together. Add
    // separation over the ridge so height stays legible at portrait scale.
    let lift = (0.43 + 0.28 * height.clamp(-0.42, 0.42)) * radius * amount;
    let (min, max) = brow
        .positions
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p[1] + lift), hi.max(p[1] + lift))
        });
    let mut triangles = Vec::new();
    for q in faces.chunks_exact(4) {
        if q.iter().all(|&i| coords[i as usize][1] < min)
            || q.iter().all(|&i| coords[i as usize][1] > max)
        {
            continue;
        }
        // Same diagonal as polygon_part, including the skin's seam vertices.
        for ids in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            let [a, b, c] = ids.map(|i| Vec3::from(coords[i as usize]));
            let ab = b - a;
            let ac = c - a;
            let det = ab.truncate().perp_dot(ac.truncate());
            if det.abs() > 1e-9 {
                triangles.push((ids, a, ab, ac, det));
            }
        }
    }
    let project = |x: f32, y: f32| {
        let mut best = None;
        for &(ids, a, ab, ac, det) in &triangles {
            let ap = Vec3::new(x, y, 0.).truncate() - a.truncate();
            let v = ap.perp_dot(ac.truncate()) / det;
            let w = ab.truncate().perp_dot(ap) / det;
            if v < 0. || w < 0. || v + w > 1. {
                continue;
            }
            let z = a.z + ab.z * v + ac.z * w;
            if best.is_none_or(|(old, _, _)| z > old) {
                best = Some((z, ids, [1. - v - w, v, w]));
            }
        }
        best
    };
    let gap = radius * 0.056;
    for (i, p) in brow.positions.iter_mut().enumerate() {
        let y = p[1] + lift;
        if let Some((z, ids, weights)) = project(p[0], y) {
            p[1] = y;
            let relief = crest.as_ref().map_or(0., |depth| depth[i]);
            p[2] += (z + gap - p[2]) * amount + relief;
            brow.refs[i] = ids;
            brow.ref_weights[i] = weights;
        }
    }
    // A chord over a convex temple can sink through the skin even when
    // both ends are fitted. Only lift edges that lose their clearance.
    let mut correction = vec![0_f32; brow.positions.len()];
    for tri in brow.indices.chunks_exact(3) {
        for k in 0..3 {
            let a = tri[k] as usize;
            let b = tri[(k + 1) % 3] as usize;
            let p = Vec3::from(brow.positions[a]);
            let q = Vec3::from(brow.positions[b]);
            if (p.z - q.z).abs() < gap {
                continue;
            }
            let mid = (p + q) * 0.5;
            if let Some((z, _, _)) = project(mid.x, mid.y) {
                let pad = (z + 0.72 * gap - mid.z).min(gap) * amount;
                correction[a] = correction[a].max(pad);
                correction[b] = correction[b].max(pad);
            }
        }
    }
    for (p, pad) in brow.positions.iter_mut().zip(correction) {
        p[2] += pad;
    }
}

// Follow the artist's arch instead of scaling the whole brow around a
// single pivot. Evaluate the upper and lower boundaries at each vertex
// before moving any points. The two islands can have different arches.
fn round_arch(brow: &mut NativePart, radius: f32) -> Vec<f32> {
    let mut sections: Vec<_> = brow.positions.iter().map(|p| (p[1], p[1])).collect();
    let mut order: Vec<_> = (0..sections.len()).collect();
    order.sort_unstable_by(|&a, &b| brow.positions[a][0].total_cmp(&brow.positions[b][0]));
    for tri in brow.indices.chunks_exact(3) {
        for k in 0..3 {
            let a = brow.positions[tri[k] as usize];
            let b = brow.positions[tri[(k + 1) % 3] as usize];
            let left = a[0].min(b[0]);
            let right = a[0].max(b[0]);
            let start = order.partition_point(|&i| brow.positions[i][0] < left);
            for &i in &order[start..] {
                let x = brow.positions[i][0];
                if x > right {
                    break;
                }
                let (low, high) = &mut sections[i];
                if a[0] == b[0] {
                    *low = low.min(a[1]).min(b[1]);
                    *high = high.max(a[1]).max(b[1]);
                } else {
                    let t = (x - a[0]) / (b[0] - a[0]);
                    let h = a[1] + (b[1] - a[1]) * t;
                    *low = low.min(h);
                    *high = high.max(h);
                }
            }
        }
    }
    // The outer tail lies on the steep turn of the temple. Return to
    // the original fit there so the crest does not lift clear in profile.
    let mut extent = [0_f32; 2];
    for &[x, _, _] in &brow.positions {
        let edge = &mut extent[usize::from(x > 0.)];
        *edge = edge.max(x.abs());
    }
    brow.positions
        .iter_mut()
        .zip(sections)
        .map(|(p, (low, high))| {
            let span = high - low;
            // Grow chiefly towards the forehead. Keep fine tails tapered
            // and leave the lower edge of the card above the socket.
            let t = (p[1] - low) / span.max(1e-6);
            let edge = extent[usize::from(p[0] > 0.)];
            let fade = ((edge - p[0].abs()) / (0.32 * edge).max(1e-6)).clamp(0., 1.);
            let width = span.min(0.40 * radius) * fade * fade * (3. - 2. * fade);
            p[1] += (t - 0.30) * width * 0.57;
            width * 0.15 * (4. * t * (1. - t))
        })
        .collect()
}
