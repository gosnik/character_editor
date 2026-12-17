//! Fitted cornea normals and area-weighted surfaces with shared UV seams.
use crate::native_character::NativePart;
use bevy::prelude::Vec3;
use std::collections::HashMap;

pub fn surface_normals(part: &NativePart, positions: &[[f32; 3]]) -> Vec<[f32; 3]> {
    NormalGroups::new(part).evaluate(&part.indices, positions)
}

/// UV copies are determined by the fitted rest mesh. The same mapping
/// applies through all skin poses and morphs until a new mesh is built.
pub(crate) enum NormalGroups {
    Surface,
    Welded(Box<[u32]>),
    Cornea {
        poles: [[usize; 2]; 2],
        sides: Box<[bool]>,
    },
}

impl NormalGroups {
    pub(crate) fn new(part: &NativePart) -> Self {
        // The atlas sits on a recessed iris. Shade it through the smooth
        // outer dome without putting another transparent shell over the lids.
        // Choose the poles on the fitted mesh, before any head rotation.
        if part.name == "Eyes" && part.material["cartoonKind"] == "eyes" {
            let mut poles = [[None; 2]; 2];
            for &index in &part.indices {
                let i = index as usize;
                let [x, y, _] = part.positions[i];
                let [bottom, top] = &mut poles[usize::from(x > 0.)];
                if bottom.is_none_or(|j: usize| y < part.positions[j][1]) {
                    *bottom = Some(i);
                }
                if top.is_none_or(|j: usize| y > part.positions[j][1]) {
                    *top = Some(i);
                }
            }
            if let [[Some(a), Some(b)], [Some(c), Some(d)]] = poles
                && a != b && c != d
            {
                return Self::Cornea {
                    poles: [[a, b], [c, d]],
                    sides: part.positions.iter().map(|p| p[0] > 0.).collect(),
                };
            }
        }
        let smooth_custom = part.name.starts_with("custom:")
            && part.material["smoothUvSeams"].as_bool() == Some(true);
        if part.name != "Body" && !smooth_custom {
            return Self::Surface;
        }
        let mut canonical = HashMap::with_capacity(part.positions.len());
        let groups = (0..part.positions.len())
            .map(|index| {
                let (Some(reference), Some(weights)) =
                    (part.refs.get(index), part.ref_weights.get(index))
                else {
                    return index as u32;
                };
                let key = (
                    *reference,
                    weights.map(f32::to_bits),
                    part.positions[index].map(f32::to_bits),
                );
                *canonical.entry(key).or_insert(index as u32)
            })
            .collect();
        Self::Welded(groups)
    }

    pub(crate) fn evaluate(&self, indices: &[u32], positions: &[[f32; 3]]) -> Vec<[f32; 3]> {
        let mut sums = vec![[0.; 3]; positions.len()];
        self.write(indices, positions, &mut sums);
        sums
    }

    pub(crate) fn write(&self, indices: &[u32], positions: &[[f32; 3]], sums: &mut [[f32; 3]]) {
        let groups = match self {
            Self::Surface => None,
            Self::Welded(groups) => Some(groups),
            Self::Cornea { poles, sides } => {
                // The poles are outside the moving iris. Following their
                // posed midpoint keeps highlights stable through gaze shifts.
                let centres = poles.map(|[a, b]| {
                    (Vec3::from(positions[a]) + Vec3::from(positions[b])) * 0.5
                });
                for ((normal, &p), &side) in sums.iter_mut().zip(positions).zip(sides.iter()) {
                    *normal = (Vec3::from(p) - centres[usize::from(side)]).normalize_or_zero().to_array();
                }
                return;
            }
        };
        sums.fill([0.; 3]);
        for triangle in indices.chunks_exact(3) {
            let [a, b, c] = [
                triangle[0] as usize,
                triangle[1] as usize,
                triangle[2] as usize,
            ];
            let normal = (Vec3::from(positions[b]) - Vec3::from(positions[a]))
                .cross(Vec3::from(positions[c]) - Vec3::from(positions[a]));
            for index in [a, b, c] {
                let group = groups.map_or(index, |groups| groups[index] as usize);
                sums[group] = (Vec3::from(sums[group]) + normal).to_array();
            }
        }
        for value in sums.iter_mut() {
            *value = Vec3::from(*value).normalize_or_zero().to_array();
        }
        if let Some(groups) = groups {
            for (index, &group) in groups.iter().enumerate() {
                sums[index] = sums[group as usize];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uv_seam_part(name: &str, material: serde_json::Value) -> NativePart {
        NativePart {
            name: name.into(),
            positions: vec![
                [0., 0., 0.],
                [1., 0., 0.],
                [0., 1., 0.],
                [0., 0., 0.],
                [0., 0., 1.],
                [1., 0., 0.],
            ],
            // The duplicated origin belongs to two UV islands whose faces
            // meet at a right angle, so separate and welded normals differ.
            indices: vec![0, 1, 2, 3, 4, 5],
            uvs: vec![[0., 0.]; 6],
            refs: vec![[0; 3], [1; 3], [2; 3], [0; 3], [3; 3], [1; 3]],
            ref_weights: vec![[1., 0., 0.]; 6],
            rigid_joint: None,
            skin_weight_source_topology: None,
            material,
        }
    }

    #[test]
    fn cornea_follows_a_turned_head_and_each_moving_iris() {
        // After a quarter turn and translation, both eyes lie on the same
        // side of world X. The two centres must still follow their own poles.
        let mut part = uv_seam_part("Eyes", serde_json::json!({"cartoonKind": "eyes"}));
        let centres = [-Vec3::X * 2., Vec3::X * 2.];
        for (eye, centre) in part.positions.chunks_exact_mut(3).zip(centres) {
            eye.copy_from_slice(&[centre - Vec3::Y, centre + Vec3::Y, centre + Vec3::Z].map(|v| v.to_array()));
        }
        let groups = NormalGroups::new(&part);
        let turn = bevy::prelude::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let mut posed = part.positions.clone();
        for (i, p) in posed.iter_mut().enumerate() {
            let look = if i % 3 == 2 { Vec3::X * 0.16 } else { Vec3::ZERO };
            *p = (turn * (Vec3::from(*p) + look) + Vec3::splat(5.)).to_array();
        }
        let normals = groups.evaluate(&part.indices, &posed);
        for eye in normals.chunks_exact(3) {
            let expected = [-Vec3::Y, Vec3::Y, (Vec3::Z + Vec3::X * 0.16).normalize()];
            for (&normal, direction) in eye.iter().zip(expected) {
                assert!((Vec3::from(normal) - turn * direction).length() < 1.0e-5);
            }
        }
    }

    #[test]
    fn uv_seams_share_normals_without_welding_distinct_surfaces() {
        let mut part = uv_seam_part("Body", serde_json::json!({}));
        let normals = surface_normals(&part, &part.positions);
        assert_eq!(normals[0], normals[3]);
        assert_eq!(normals[1], normals[5]);
        assert!((Vec3::from(normals[0]) - Vec3::new(0., 1., 1.).normalize()).length() < 1e-6);
        part.refs[3] = [9; 3];
        let separate = surface_normals(&part, &part.positions);
        assert_ne!(separate[0], separate[3]);
    }

    #[test]
    fn opted_in_custom_garment_smooths_exactly_bound_uv_seams_without_mesh_changes() {
        let part = uv_seam_part("custom:boots", serde_json::json!({"smoothUvSeams": true}));
        let original_positions = part.positions.clone();
        let original_uvs = part.uvs.clone();
        let original_indices = part.indices.clone();

        let normals = surface_normals(&part, &part.positions);

        assert_eq!(normals[0], normals[3]);
        assert!(normals.iter().flatten().all(|value| value.is_finite()));
        assert_eq!(part.positions, original_positions);
        assert_eq!(part.uvs, original_uvs);
        assert_eq!(part.indices, original_indices);
    }

    #[test]
    fn opted_in_custom_garment_keeps_differently_bound_uv_seams_separate() {
        let mut part = uv_seam_part("custom:boots", serde_json::json!({"smoothUvSeams": true}));
        part.refs[3] = [9; 3];

        let normals = surface_normals(&part, &part.positions);

        assert_ne!(normals[0], normals[3]);
    }

    #[test]
    fn custom_uv_seam_smoothing_requires_a_literal_true_opt_in() {
        for material in [
            serde_json::json!({}),
            serde_json::json!({"smoothUvSeams": false}),
            serde_json::json!({"smoothUvSeams": "true"}),
        ] {
            let part = uv_seam_part("custom:boots", material);
            let normals = surface_normals(&part, &part.positions);
            assert_ne!(normals[0], normals[3]);
        }
        let part = uv_seam_part("boots", serde_json::json!({"smoothUvSeams": true}));
        let normals = surface_normals(&part, &part.positions);
        assert_ne!(normals[0], normals[3]);
    }
}
