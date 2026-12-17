//! Fit the Studio jaw once against the resident's resting expression. Work
//! on the original hm08 indices so UV copies and fitted beards move together.
use bevy::prelude::Vec3;
use serde_json::Value;

struct Vertex {
    source: usize,
    rest: Vec3,
    jaw: Vec3,
    smile: Vec3,
    correction: Vec3,
    count: u32,
}

impl Vertex {
    fn add(&mut self, correction: Vec3) {
        self.correction += correction;
        self.count += 1;
    }
    fn apply(&mut self, rate: f32) {
        if self.count != 0 {
            self.jaw += self.correction * (rate / self.count as f32);
            self.correction = Vec3::ZERO;
            self.count = 0;
        }
    }
}

pub(super) fn fit(
    coords: &[[f32; 3]],
    faces: &[u32],
    names: &[String],
    deltas: &mut [Vec<[f32; 3]>],
    expression: &Value,
    strength: f32,
) {
    let index = |name: &str| names.iter().position(|n| n == name);
    let (Some(jaw), Some(lift), Some(smile)) =
        (index("jawOpen"), index("mouthUpperUp"), index("mouthSmile"))
    else {
        return;
    };
    let gain = |i: usize| super::native_face::expression_amplitude(expression, &names[i]);
    let (open, raise, grin) = (gain(jaw), gain(lift), gain(smile));
    if open < 0.01 {
        return;
    }
    let motion = |i: usize| Vec3::from(deltas[jaw][i]) * open + Vec3::from(deltas[lift][i]) * raise;
    // Keep only the moving neighbourhood in the iterative solve. Coordinates
    // are decimetres. Each quad uses the same diagonal as polygon_part.
    let mut map = vec![usize::MAX; coords.len()];
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    let mut edges = Vec::new();
    for quad in faces.chunks_exact(4) {
        if !quad
            .iter()
            .any(|&i| motion(i as usize).length_squared() > 1e-8)
        {
            continue;
        }
        let [a, b, c, d] = [quad[0], quad[1], quad[2], quad[3]].map(|idx| {
            let i = idx as usize;
            if map[i] == usize::MAX {
                map[i] = vertices.len();
                vertices.push(Vertex {
                    source: i,
                    rest: Vec3::from(coords[i]),
                    jaw: motion(i),
                    smile: Vec3::from(deltas[smile][i]) * grin,
                    correction: Vec3::ZERO,
                    count: 0,
                });
            }
            map[i]
        });
        for ids in [[a, b, c], [a, c, d]] {
            let [p, q, r] = ids.map(|i| vertices[i].rest);
            let cross = (q - p).cross(r - p);
            let area = cross.length();
            if area <= 1e-9 {
                continue;
            }
            triangles.push((ids, cross / area, area));
            for [i, j] in [[ids[0], ids[1]], [ids[1], ids[2]], [ids[2], ids[0]]] {
                edges.push((i.min(j), i.max(j)));
            }
        }
    }
    edges.sort_unstable();
    edges.dedup();
    // Cap the change in displacement relative to local edge length. This
    // preserves the jaw arc while keeping the closely spaced lip rings apart.
    let edges: Vec<_> = edges
        .into_iter()
        .map(|(a, b)| (a, b, 0.88 * vertices[a].rest.distance(vertices[b].rest)))
        .collect();
    for _ in 0..20 {
        for &(a, b, limit) in &edges {
            let diff = vertices[b].jaw - vertices[a].jaw;
            if diff.length_squared() > limit * limit {
                let shift = diff * (0.5 * (1. - limit / diff.length()));
                vertices[a].add(shift);
                vertices[b].add(-shift);
            }
        }
        for v in &mut vertices {
            v.apply(0.7);
        }
    }
    // A skinny triangle can still invert without stretching an edge.
    // Aim for 35% of the signed area at speech, laughter, yawn and
    // the two fully open export poses. Average simultaneous corrections
    // to avoid directional bias. The iteration cap keeps fitting bounded
    // even where inner lip folds prevent a perfect fit.
    for _ in 0..32 {
        let mut changed = false;
        for &(ids, normal, area) in &triangles {
            for (opening, smiling) in [(0.43, 0.), (0.63, 0.85), (0.72, 0.), (1., 0.), (1., 1.)] {
                let [a, b, c] = ids.map(|i| {
                    let v = &vertices[i];
                    v.rest + v.jaw * opening + v.smile * smiling
                });
                let deficit = 0.35 * area - (b - a).cross(c - a).dot(normal);
                if deficit <= 0. {
                    continue;
                }
                let grad = [b - c, c - a, a - b].map(|side| side.cross(normal));
                let norm = grad.iter().map(|g| g.length_squared()).sum::<f32>();
                if norm <= 1e-9 {
                    continue;
                }
                let scale = deficit / (opening * norm);
                for (i, g) in ids.into_iter().zip(grad) {
                    vertices[i].add(g * scale);
                }
                changed = true;
            }
        }
        if !changed {
            break;
        }
        for v in &mut vertices {
            v.apply(0.85);
        }
    }
    // Leave the authored smile, upper lip and baked rest expression intact.
    for v in vertices {
        let i = v.source;
        let base = Vec3::from(deltas[jaw][i]);
        let corrected = (v.jaw - Vec3::from(deltas[lift][i]) * raise) / open;
        deltas[jaw][i] = base.lerp(corrected, strength).to_array();
    }
}

/// Approximate light falling off inside the mouth. Use fitted rest depth,
/// so teeth keep their shading when the jaw or head turns. Identical packed
/// linear colours feed Studio and the exported glTF colour attribute.
pub(super) fn cavity_light(part: &super::native_character::NativePart) -> Option<Vec<[u8; 4]>> {
    let strength = part.material.get("studioCavity")?.as_f64()? as f32;
    let (front, rear) = match part.name.as_str() {
        "Teeth" => ([1., 1., 1.], [0.095, 0.043, 0.042]),
        "Tongue" => ([0.78, 0.63, 0.63], [0.22, 0.10, 0.13]),
        _ => return None,
    };
    let (min, max) = part
        .positions
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(min, max), p| {
            (min.min(p[2]), max.max(p[2]))
        });
    if max - min < 1e-6 {
        return None;
    }
    Some(
        part.positions
            .iter()
            .map(|p| {
                let t = ((max - p[2]) / ((max - min) * 0.48)).clamp(0., 1.);
                let fade = t * t * (3. - 2. * t);
                let mut rgba = [255; 4];
                for i in 0..3 {
                    let light = front[i] + (rear[i] - front[i]) * fade;
                    rgba[i] = (255. * (1. + strength * (light - 1.))).round() as u8;
                }
                rgba
            })
            .collect(),
    )
}
