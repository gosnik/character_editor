//! Fitted knit between the loafer opening and the lower calf.
use super::*;

pub(in crate::native_wardrobe) fn fit(
    neutral: &[[f32; 3]],
    coords: &[[f32; 3]],
    faces: &[u32],
    normals: &[Vec3],
    hidden: &mut BTreeSet<u32>,
    color: &str,
) -> NativePart {
    let mut part = NativePart {
        name: "dress_socks_0".into(),
        positions: vec![],
        uvs: vec![],
        indices: vec![],
        refs: vec![],
        ref_weights: vec![],
        material: json!({"color":color,"color2":crate::ara::multiply_colors(color, "#999999"),"pattern":"rib","roughness":0.86,"doubleSided":true}),
        rigid_joint: None,
        skin_weight_source_topology: None,
    };
    // Select courses on the neutral mesh, so changes to height and calf
    // width keep exactly the same footprint and skin weights.
    let mut vertices = BTreeMap::new();
    let mut edges = BTreeSet::new();
    for (index, face) in faces.chunks_exact(4).enumerate() {
        let high = face
            .iter()
            .map(|&v| neutral[v as usize][1])
            .fold(f32::NEG_INFINITY, f32::max);
        if !(-7.8..-6.7).contains(&high) {
            continue;
        }
        hidden.insert(index as u32);
        let [a, b, c, d] = [0, 1, 2, 3].map(|k| {
            let source = face[k];
            *vertices.entry(source).or_insert_with(|| {
                let i = source as usize;
                let [x, y, z] = neutral[i];
                let id = part.positions.len() as u32;
                part.positions
                    .push((Vec3::from(coords[i]) + normals[i] * 0.015).to_array());
                part.refs.push([source; 3]);
                part.ref_weights.push([1., 0., 0.]);
                part.uvs.push([x.abs() * 0.79 + z * 0.42, y * 0.65]);
                id
            })
        });
        part.indices.extend([a, b, c]);
        if c != d {
            part.indices.extend([a, c, d]);
        }
        for (u, v) in [(a, b), (b, c), (c, d), (d, a)] {
            if u != v && !edges.remove(&(v, u)) {
                edges.insert((u, v));
            }
        }
    }
    // Roll the upper edge back into the calf. The other open edge ends
    // inside the shoe and needs no extra geometry.
    edges.retain(|&(u, v)| {
        [u, v]
            .iter()
            .all(|&id| neutral[part.refs[id as usize][0] as usize][1] > -7.45)
    });
    let mut ring = BTreeMap::new();
    for &(u, v) in &edges {
        for id in [u, v] {
            ring.entry(id).or_insert_with(|| {
                let i = id as usize;
                let n = normals[part.refs[i][0] as usize];
                let p = Vec3::from(part.positions[i]);
                let start = part.positions.len() as u32;
                for (rise, relief) in [(0.025, 0.015), (0.14, 0.015), (0.16, -0.030)] {
                    part.positions
                        .push((p + n * relief + Vec3::Y * rise).to_array());
                    part.refs.push(part.refs[i]);
                    part.ref_weights.push(part.ref_weights[i]);
                    let [u, v] = part.uvs[i];
                    part.uvs.push([u, v + rise * 0.65]);
                }
                start
            });
        }
    }
    for (u, v) in edges {
        let (mut a, mut b) = (u, v);
        for k in 0..3 {
            let (c, d) = (ring[&u] + k, ring[&v] + k);
            part.indices.extend([b, a, c, b, c, d]);
            (a, b) = (c, d);
        }
    }
    part
}
