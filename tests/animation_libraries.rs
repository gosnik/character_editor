use human_editor::{
    ara::AraRecipe, native_assets::NativeLibrary, native_character::NativeCharacter,
};
use serde_json::json;
use std::sync::Arc;
#[test]
fn ual_retarget_stays_finite_and_grounded_on_rig_variants() {
    let lib = Arc::new(
        NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap(),
    );
    for (kind, pose) in [
        ("game", "A"),
        ("game", "T"),
        ("game_lite", "A"),
        ("full", "A"),
        ("full", "T"),
    ] {
        let mut r = AraRecipe::default();
        r.params["rig"] = kind.into();
        r.params["restPose"] = pose.into();
        r.preview_clip = "ual1:Walk_Loop".into();
        let c = NativeCharacter::build(&lib, &r).unwrap();
        let rig = c.rig.unwrap();
        for clip in ["ual1:A_TPose", "ual1:Walk_Loop", "ual2:Bandage_Loop"] {
            for t in [0., 0.3] {
                assert!(rig.clip_duration(clip).is_some(), "missing {clip}");
                let skin = rig.pose(clip, t);
                assert!(skin.iter().all(|m| m.is_finite()), "{kind}/{pose} {clip}");
                let point = |n: &str| {
                    let i = rig.bones.iter().position(|b| b.name == n).unwrap();
                    (skin[i] * rig.bind_world_matrices()[i])
                        .transform_point3(bevy::prelude::Vec3::ZERO)
                };
                let head = point(if kind == "full" { "head" } else { "Head" });
                assert!(
                    head.y > 1.1 && head.y < 2.2,
                    "{kind}/{pose} {clip} head {head:?}"
                );
                let feet = [
                    point(if kind == "full" { "foot.L" } else { "LeftFoot" }),
                    point(if kind == "full" {
                        "foot.R"
                    } else {
                        "RightFoot"
                    }),
                ];
                assert!(
                    feet.iter().all(|p| p.y > -0.15 && p.y < 0.7),
                    "{kind}/{pose} {clip} feet {feet:?}"
                );
                if clip == "ual1:A_TPose" {
                    let left = point(if kind == "full" {
                        "wrist.L"
                    } else {
                        "LeftHand"
                    });
                    let right = point(if kind == "full" {
                        "wrist.R"
                    } else {
                        "RightHand"
                    });
                    let shoulder = point(if kind == "full" {
                        "upperarm01.L"
                    } else {
                        "LeftArm"
                    });
                    assert!(
                        (left.y - shoulder.y).abs() < 0.10,
                        "T-pose arm is not horizontal: {left:?}/{shoulder:?}"
                    );
                    assert!(
                        (left.x - right.x).abs() > 0.8 && (left.y - right.y).abs() < 0.15,
                        "{kind}/{pose} T-pose hands {left:?} {right:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn ual_root_motion_keeps_source_distance_and_export_preserves_vertical_motion() {
    use bevy::prelude::Vec3;
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native"));
    let lib = NativeLibrary::load(root).unwrap();
    let mut recipe = AraRecipe::default();
    recipe.export.clips = vec!["ual1:Walk_Loop".into()];
    recipe.export.root_motion = false;
    let character = NativeCharacter::build(&lib, &recipe).unwrap();
    let rig = character.rig.as_ref().unwrap();
    for (clip, distance) in [("ual1:Walk_Loop", 1.3), ("ual2:Walk_Fwd_Loop", 1.35)] {
        let duration = rig.clip_duration(clip).unwrap();
        let start = rig.pose_clamped(clip, 0.)[0].transform_point3(rig.bones[0].head);
        let end = rig.pose_clamped(clip, duration)[0].transform_point3(rig.bones[0].head);
        assert!(
            (end.z - start.z - distance * character.height / 1.8).abs() < 0.025,
            "wrong root displacement {clip}: {:?}",
            end - start
        );
    }
    let output = std::env::temp_dir().join(format!("ual-inplace-{}.glb", std::process::id()));
    human_editor::native_export::export_character(&character, &recipe, root, &output).unwrap();
    let document = gltf::Gltf::open(&output).unwrap();
    let blob = document.blob.as_deref().unwrap();
    let animation = document.animations().next().unwrap();
    let channel = animation
        .channels()
        .find(|c| {
            c.target().node().name() == Some("Hips")
                && c.target().property() == gltf::animation::Property::Translation
        })
        .expect("in-place export must retain pelvis bob");
    let reader = channel.reader(|_| Some(blob));
    let gltf::animation::util::ReadOutputs::Translations(values) = reader.read_outputs().unwrap()
    else {
        panic!("not translation")
    };
    let values: Vec<Vec3> = values.map(Vec3::from).collect();
    assert!(
        values
            .iter()
            .all(|p| (p.x - values[0].x).abs() < 1e-5 && (p.z - values[0].z).abs() < 1e-5)
    );
    assert!(
        values.iter().any(|p| (p.y - values[0].y).abs() > 0.005),
        "pelvis bob removed"
    );
    std::fs::remove_file(output).unwrap();
}

/// Exercise every installed motion through the same CPU skinning path used by
/// the runtime.  This deliberately aggregates failures rather than stopping
/// at the first bad frame: a retargeting error is often library-wide and the
/// report needs to identify its worst clips and affected mesh parts.
#[test]
fn cartoon_models_keep_finite_bounded_surface_deformation_for_every_clip() {
    #[derive(Clone, Copy)]
    struct Case {
        name: &'static str,
        gender: f64,
        outfit: &'static str,
        shoes: &'static str,
    }
    let cases = [
        Case {
            name: "female-bare",
            gender: 0.,
            outfit: "none",
            shoes: "none",
        },
        Case {
            name: "male-bare",
            gender: 1.,
            outfit: "none",
            shoes: "none",
        },
        Case {
            name: "female-street",
            gender: 0.,
            outfit: "set_street_tee_jeans",
            shoes: "shoes01",
        },
        Case {
            name: "male-street",
            gender: 1.,
            outfit: "set_street_tee_jeans",
            shoes: "shoes01",
        },
        Case {
            name: "female-suit",
            gender: 0.,
            outfit: "set_pantsuit",
            shoes: "shoes01",
        },
        Case {
            name: "male-suit",
            gender: 1.,
            outfit: "set_suit_tie",
            shoes: "shoes01",
        },
    ];
    let lib = Arc::new(
        NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap(),
    );
    let mut report = Vec::new();
    let mut failures = Vec::new();
    let mut detailed = Vec::new();
    for case in cases {
        let mut recipe = AraRecipe::default();
        recipe.cartoon.enabled = true;
        recipe.cartoon.strength = 1.;
        recipe.params["gender"] = json!(case.gender);
        recipe.params["outfit"] = json!(case.outfit);
        recipe.params["top"] = json!("none");
        recipe.params["bottom"] = json!("none");
        recipe.params["jacket"] = json!("none");
        recipe.params["shoes"] = json!(case.shoes);
        if case.outfit == "none" {
            recipe.params["underwear"] = json!(false);
            recipe.params["hair"] = json!("none");
        }
        let character = NativeCharacter::build(&lib, &recipe).unwrap();
        let rig = character.rig.as_ref().unwrap();
        let clips = rig.clip_ids();
        assert_eq!(
            clips.len(),
            337,
            "installed clip count changed; update audit coverage"
        );
        let bindings: Vec<_> = character
            .parts
            .iter()
            .map(|part| {
                (
                    rig.skin_part(part),
                    surface_edges(&part.positions, &part.indices),
                )
            })
            .collect();
        let mut worst = Vec::new();
        let mut worst_edge = (0_f32, String::new());
        for clip in clips {
            let duration = rig.clip_duration(&clip).unwrap();
            let mut clip_max = 0_f32;
            let mut clip_p99 = 0_f32;
            let mut clip_extent = 0_f32;
            let mut toe_hinge = 0_f32;
            let mut clip_worst = (0_f32, 0_f32, String::new(), (0_usize, 0_usize, 0_f32));
            for phase in (0..=16).map(|step| step as f32 / 16.) {
                let matrices = rig.pose_clamped(&clip, duration * phase);
                if !matrices.iter().all(|matrix| matrix.is_finite()) {
                    failures.push(format!(
                        "{}/{clip}@{phase}: non-finite skin matrix",
                        case.name
                    ));
                    continue;
                }
                // Root-motion clips can legitimately travel far through the
                // world.  Bound the skinned surface around the animated hips
                // instead, which catches an exploding local transform without
                // rejecting a long walk, sprint, or vault.
                let root = (matrices[0] * rig.bind_world_matrices()[0])
                    .transform_point3(bevy::prelude::Vec3::ZERO);
                for (part, ((joints, weights), edges)) in character.parts.iter().zip(&bindings) {
                    let posed = rig.skin_positions(&part.positions, joints, weights, &matrices);
                    if !posed
                        .iter()
                        .flatten()
                        .all(|coordinate| coordinate.is_finite())
                    {
                        failures.push(format!(
                            "{}/{clip}@{phase}/{}: non-finite vertex",
                            case.name, part.name
                        ));
                        continue;
                    }
                    clip_extent = clip_extent.max(
                        posed
                            .iter()
                            .map(|p| bevy::prelude::Vec3::from(*p).distance(root))
                            .fold(0_f32, f32::max),
                    );
                    let (max, p99, edge) = edge_stretch(&posed, edges);
                    clip_max = clip_max.max(max);
                    clip_p99 = clip_p99.max(p99);
                    if max > worst_edge.0 {
                        let (a, b, source_len) = edge;
                        worst_edge = (
                            max,
                            format!(
                                "{clip}@{phase}/{}, edge {a}-{b}, source={source_len:.4}m, endpoints={:?}/{:?}, weights={}/{}",
                                part.name,
                                part.positions[a],
                                part.positions[b],
                                joint_weights(rig, joints[a], weights[a]),
                                joint_weights(rig, joints[b], weights[b]),
                            ),
                        );
                    }
                    if max > clip_worst.0 {
                        clip_worst = (max, phase, part.name.clone(), edge);
                    }
                    if part.name == "Body" {
                        toe_hinge =
                            toe_hinge.max(toe_hinge_stretch(&posed, edges, joints, weights, rig));
                    }
                }
            }
            worst.push((clip_p99, clip_max, clip));
            if matches!(case.name, "female-bare" | "male-bare")
                && worst.last().unwrap().2 == "ual1:Crawl_Enter"
                && toe_hinge > 6.
            {
                failures.push(format!(
                    "{}/ual1:Crawl_Enter: Foot/ToeBase hinge stretch {toe_hinge:.2} exceeds 6×",
                    case.name,
                ));
            }
            let (_, phase, part, (a, b, source_len)) = clip_worst;
            detailed.push(json!({
                "case": case.name,
                "clip": worst.last().unwrap().2,
                "p99_stretch": clip_p99,
                "max_stretch": clip_max,
                "worst_edge": {"phase": phase, "part": part, "vertices": [a, b], "source_length_m": source_len},
                "toe_hinge_max_stretch": toe_hinge
            }));
            if clip_extent > 4. {
                failures.push(format!(
                    "{}/{}: surface reaches {clip_extent:.2} m from animated root",
                    case.name,
                    worst.last().unwrap().2
                ));
            }
        }
        worst.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| b.1.total_cmp(&a.1)));
        report.push(format!(
            "{}/{} clips worst p99/max stretch: {}; worst edge {:.2}x ({})",
            case.name,
            worst.len(),
            worst
                .iter()
                .take(8)
                .map(|(p99, max, clip)| format!("{clip}={p99:.2}/{max:.2}"))
                .collect::<Vec<_>>()
                .join(", "),
            worst_edge.0,
            worst_edge.1,
        ));
        // A 10 mm source edge excludes tiny UV/seam slivers. These broad
        // ceilings detect catastrophic regressions, not acceptable visual
        // quality: detailed reports and posed contact checks remain necessary.
        for (p99, max, clip) in worst {
            if p99 > 9. || max > 20. {
                failures.push(format!(
                    "{}/{clip}: edge stretch p99={p99:.2}, max={max:.2}",
                    case.name
                ));
            }
        }
    }
    let audit_dir = std::path::Path::new("/tmp/cartoon-animation-audit");
    std::fs::create_dir_all(audit_dir).unwrap();
    std::fs::write(
        audit_dir.join("sweep.json"),
        serde_json::to_vec_pretty(&detailed).unwrap(),
    )
    .unwrap();
    eprintln!("animation audit:\n{}", report.join("\n"));
    assert!(
        failures.is_empty(),
        "animation audit failures:\n{}\n{}",
        failures.join("\n"),
        report.join("\n")
    );
}

#[test]
fn cartoon_toe_pivot_fit_is_finite_across_strengths_and_rig_variants() {
    let lib = NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap();
    for (strength, rig_kind, pose) in [
        (0.01, "game", "A"),
        (0.5, "game", "T"),
        (1., "game_lite", "A"),
        (1., "full", "A"),
        (1., "full", "T"),
    ] {
        let mut recipe = AraRecipe::default();
        recipe.cartoon.enabled = true;
        recipe.cartoon.strength = strength;
        recipe.params["rig"] = json!(rig_kind);
        recipe.params["restPose"] = json!(pose);
        recipe.params["outfit"] = json!("none");
        recipe.params["underwear"] = json!(false);
        recipe.params["hair"] = json!("none");
        recipe.params["shoes"] = json!("none");
        let character = NativeCharacter::build(&lib, &recipe).unwrap();
        let rig = character.rig.unwrap();
        let matrices = rig.pose(
            "ual1:Crawl_Enter",
            rig.clip_duration("ual1:Crawl_Enter").unwrap() * 0.5,
        );
        assert!(
            matrices.iter().all(|matrix| matrix.is_finite()),
            "{strength}/{rig_kind}/{pose}"
        );
    }
}

#[test]
fn cartoon_toe_pivot_refit_moves_and_limits_the_actual_body_hinge() {
    let lib = NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap();
    for (gender, rig_kind, pose) in [
        (0., "game", "A"),
        (0., "game", "T"),
        (0., "full", "A"),
        (0., "full", "T"),
        (1., "game", "A"),
        (1., "game", "T"),
        (1., "full", "A"),
        (1., "full", "T"),
    ] {
        let recipe = |strength| {
            let mut recipe = AraRecipe::default();
            recipe.cartoon.enabled = true;
            recipe.cartoon.strength = strength;
            recipe.params["gender"] = json!(gender);
            recipe.params["rig"] = json!(rig_kind);
            recipe.params["restPose"] = json!(pose);
            recipe.params["outfit"] = json!("none");
            recipe.params["underwear"] = json!(false);
            recipe.params["hair"] = json!("none");
            recipe.params["shoes"] = json!("none");
            recipe
        };
        let natural = NativeCharacter::build(&lib, &recipe(0.)).unwrap();
        let cartoon = NativeCharacter::build(&lib, &recipe(1.)).unwrap();
        let natural_rig = natural.rig.unwrap();
        let rig = cartoon.rig.unwrap();
        let toe = if rig_kind == "full" {
            "toe1-1.R"
        } else {
            "RightToeBase"
        };
        let before = natural_rig
            .bones
            .iter()
            .find(|bone| bone.name == toe)
            .unwrap()
            .head;
        let after = rig.bones.iter().find(|bone| bone.name == toe).unwrap().head;
        assert!(
            before.distance(after) > 0.01,
            "{gender}/{rig_kind}/{pose}: pivot did not refit"
        );
        let body = cartoon
            .parts
            .iter()
            .find(|part| part.name == "Body")
            .unwrap();
        let (joints, weights) = rig.skin_part(body);
        let edges = surface_edges(&body.positions, &body.indices);
        let duration = rig.clip_duration("ual1:Crawl_Enter").unwrap();
        let mut hinge = 0_f32;
        for step in 0..=16 {
            let matrices = rig.pose_clamped("ual1:Crawl_Enter", duration * step as f32 / 16.);
            let posed = rig.skin_positions(&body.positions, &joints, &weights, &matrices);
            hinge = hinge.max(toe_hinge_stretch(&posed, &edges, &joints, &weights, &rig));
        }
        assert!(
            hinge > 0.,
            "{gender}/{rig_kind}/{pose}: no Foot/ToeBase boundary"
        );
        let cap = if rig_kind == "game" { 3. } else { 4. };
        assert!(
            hinge <= cap,
            "{gender}/{rig_kind}/{pose}: hinge stretch {hinge:.2}"
        );
    }
}

/// Unique triangle edges whose source length is at least 10 mm.  Measuring
/// source-space edges makes this insensitive to the cartoon body's scale.
fn surface_edges(positions: &[[f32; 3]], indices: &[u32]) -> Vec<(usize, usize, f32)> {
    use std::collections::BTreeSet;
    let mut seen = BTreeSet::new();
    for triangle in indices.chunks_exact(3) {
        for (a, b) in [
            (triangle[0], triangle[1]),
            (triangle[1], triangle[2]),
            (triangle[2], triangle[0]),
        ] {
            let (a, b) = (a as usize, b as usize);
            if a < positions.len() && b < positions.len() {
                seen.insert((a.min(b), a.max(b)));
            }
        }
    }
    seen.into_iter()
        .filter_map(|(a, b)| {
            let len = distance(positions[a], positions[b]);
            (len >= 0.01).then_some((a, b, len))
        })
        .collect()
}

fn edge_stretch(
    posed: &[[f32; 3]],
    edges: &[(usize, usize, f32)],
) -> (f32, f32, (usize, usize, f32)) {
    let mut ratios: Vec<f32> = edges
        .iter()
        .map(|&(a, b, len)| distance(posed[a], posed[b]) / len)
        .collect();
    if ratios.is_empty() {
        return (0., 0., (0, 0, 0.));
    }
    let (max_index, max) = ratios
        .iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    let index = ((ratios.len() - 1) as f32 * 0.99).floor() as usize;
    ratios.select_nth_unstable_by(index, |a, b| a.total_cmp(b));
    (max, ratios[index], edges[max_index])
}

/// The pivot correction is about the actual Foot/ToeBase boundary, rather
/// than arbitrary high-stretch cloth, fingers, or deep hip-flexion edges.
fn toe_hinge_stretch(
    posed: &[[f32; 3]],
    edges: &[(usize, usize, f32)],
    joints: &[[u16; 4]],
    weights: &[[f32; 4]],
    rig: &human_editor::native_rig::NativeRig,
) -> f32 {
    let is = |vertex: usize, names: &[&str]| {
        joints[vertex]
            .iter()
            .zip(&weights[vertex])
            .any(|(&joint, &weight)| {
                weight > 0.05 && names.contains(&rig.bones[joint as usize].name.as_str())
            })
    };
    edges
        .iter()
        .filter_map(|&(a, b, len)| {
            let boundary = (is(a, &["LeftFoot", "RightFoot", "foot.L", "foot.R"])
                && is(b, &["LeftToeBase", "RightToeBase", "toe1-1.L", "toe1-1.R"]))
                || (is(b, &["LeftFoot", "RightFoot", "foot.L", "foot.R"])
                    && is(a, &["LeftToeBase", "RightToeBase", "toe1-1.L", "toe1-1.R"]));
            boundary.then_some(distance(posed[a], posed[b]) / len)
        })
        .fold(0_f32, f32::max)
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn joint_weights(
    rig: &human_editor::native_rig::NativeRig,
    joints: [u16; 4],
    weights: [f32; 4],
) -> String {
    joints
        .into_iter()
        .zip(weights)
        .filter(|(_, weight)| *weight > 0.01)
        .map(|(joint, weight)| format!("{}:{weight:.2}", rig.bones[joint as usize].name))
        .collect::<Vec<_>>()
        .join(",")
}
