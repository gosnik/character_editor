//! Smooth displacement across the whole shoe. Sole, upper and lace seams
//! can otherwise move in different directions at a toe or ankle joint.
use super::*;
pub(super) mod boots;
pub(super) mod socks;
pub mod period;
pub(crate) mod reduced;

// A dense local grid avoids per-vertex neighbourhood searches. The blocks
// for the two feet are well separated in the neutral A-pose.
const N: usize = 16;
const SPACING: f32 = 0.57; // decimetres

fn weights(p: Vec3) -> [(usize, f32); 8] {
    let q = ((p + Vec3::new(4., 10., 2.)) / SPACING).clamp(Vec3::ZERO, Vec3::splat((N - 2) as f32));
    let base = q.floor();
    let frac = q - base;
    let cell = base.as_uvec3();
    std::array::from_fn(|i| {
        let (dx, dy, dz) = (i & 1, (i >> 1) & 1, i >> 2);
        let w = |bit, t: f32| if bit == 0 { 1. - t } else { t };
        let index = cell.x as usize + dx + N * (cell.y as usize + dy + N * (cell.z as usize + dz));
        (index, w(dx, frac.x) * w(dy, frac.y) * w(dz, frac.z))
    })
}

pub(super) fn shape(parts: &mut [NativePart], original: &[Vec<[f32; 3]>]) {
    let mut grid = vec![(Vec3::ZERO, 0f32); N * N * N];
    for (part, source) in parts.iter().zip(original) {
        for (&p, &fitted) in source.iter().zip(&part.positions) {
            let p = Vec3::from(p);
            let delta = Vec3::from(fitted) - p;
            for (i, w) in weights(p) {
                grid[i].0 += w * delta;
                grid[i].1 += w;
            }
        }
    }
    for (delta, total) in &mut grid {
        if *total > 0. {
            *delta /= *total;
        }
    }
    for (part, source) in parts.iter_mut().zip(original) {
        for (&p, fitted) in source.iter().zip(&mut part.positions) {
            let p = Vec3::from(p);
            let delta = weights(p)
                .into_iter()
                .fold(Vec3::ZERO, |sum, (i, w)| sum + grid[i].0 * w);
            *fitted = (p + delta).to_array();
        }
    }
    fit_closed(parts, original);
    arch(parts, original);
}

// Restore the counter and throat after averaging. Apply the same smooth
// displacement to all components, including the sole, piping and laces.
fn fit_closed(parts: &mut [NativePart], original: &[Vec<[f32; 3]>]) {
    let Some(id) = parts.first().and_then(|p| p.name.strip_suffix("_0")) else {
        return;
    };
    let loafer = id == "loafers";
    let last = period::block(id);
    let (rear, width, instep) = match last {
        "loafers" | "oxfords" => (0.30, 0.27, 0.16),
        "heels" => (0.24, 0.19, 0.10),
        "sneakers" | "combat_boots" => (0.10, 0.085, 0.09),
        _ => return,
    };
    let oxford = last == "oxfords";
    let pump = last == "heels";
    let smooth = |x: f32| {
        let t = x.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    for (part, block) in parts.iter_mut().zip(original) {
        for (p, &[x, y, z]) in part.positions.iter_mut().zip(block) {
            let heel = smooth((0.64 - z) / 1.19);
            let forefoot = smooth((z - 0.72) / 1.08);
            // Keep the instep enclosed at the ball of the foot, without
            // changing the outline at the toe or the heel contact point.
            let waist = smooth(1. - (z - 0.78).abs() / 0.65);
            let width = width + if oxford { 0.11 * waist } else { 0. };
            if pump {
                p[1] -= 0.11 * waist * smooth((-7.82 - y) / 0.24);
            }
            let upper = smooth((y + 8.16) / 0.45);
            let center = 2.24 - 0.035 * z;
            p[0] += (x - x.signum() * center) * width * (1. - 0.65 * forefoot);
            p[2] -= rear * heel;
            p[1] += instep * upper * (1. - forefoot);
            if loafer {
                // Round the pointed last into a shorter, domed moccasin toe.
                // Work in block coordinates so the welt and apron stitching
                // follow the leather on both feet, independent of body size.
                let tip = smooth((z - 1.48) / 0.61);
                let crown = smooth((z - 0.99) / 0.64) * (1. - tip);
                let across = x.abs() - center;
                p[2] -= 0.22 * tip;
                p[0] += x.signum() * across * 0.18 * tip;
                p[1] += 0.13 * crown * smooth((y + 8.19) / 0.35)
                    + 0.065 * tip * smooth((-8.14 - y) / 0.21);
            }
        }
    }
}

// The archived pump block is flat. Its last section carries nine rings
// compressed to two millimetres. Once arch_feet raises the back of the
// fitted sole, lower the tip until it shares the toe's contact plane.
fn arch(parts: &mut [NativePart], original: &[Vec<[f32; 3]>]) {
    let Some(sole) = parts.iter().find(|p| p.name == "heels_2") else {
        return;
    };
    let mut floor = [f32::INFINITY; 2];
    for &[x, y, _] in &sole.positions {
        let side = usize::from(x > 0.);
        floor[side] = floor[side].min(y);
    }
    for (part, block) in parts.iter_mut().zip(original) {
        if part.name != "heels_3" {
            continue;
        }
        let low = block.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let high = block.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        if high - low < 1e-4 {
            continue;
        }
        for (p, &[x, y, _]) in part.positions.iter_mut().zip(block) {
            let t = ((high - y) / (high - low)).clamp(0., 1.);
            let ground = floor[usize::from(x > 0.)];
            if ground.is_finite() {
                p[1] = (p[1] + 0.085) * (1. - t) + ground * t;
                p[2] += 0.06 * t;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        ara::AraRecipe,
        native_character::{NativeCharacter, NativeLibrary},
    };
    use serde_json::json;

    #[test]
    fn period_trim_survives_fitting_on_both_feet() {
        let library =
            NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap();
        let mut recipe = AraRecipe::default();
        recipe.params["rig"] = json!("none");
        recipe.params["outfit"] = json!("none");
        recipe.cartoon.strength = 1.;
        for (id, trim) in [
            ("mary_jane_shoes", 3),
            ("tbar_shoes", 3),
            ("saddle_shoes", 4),
            ("spectator_shoes", 4),
            ("go_go_boots", 3),
        ] {
            recipe.params["shoes"] = json!(id);
            recipe.params["garmentStyles"][id]["trimColor"] = json!("#369bad");
            for cartoon in [false, true] {
                recipe.cartoon.enabled = cartoon;
                let model = NativeCharacter::build(&library, &recipe).unwrap();
                let sections = if id == "go_go_boots" { 4 } else { 5 };
                for index in 0..sections {
                    let name = format!("{id}_{index}");
                    let part = model
                        .parts
                        .iter()
                        .find(|p| p.name == name)
                        .unwrap_or_else(|| panic!("missing {name} with cartoon={cartoon}"));
                    let n = part.positions.len();
                    assert_eq!(
                        [part.refs.len(), part.ref_weights.len(), part.uvs.len()],
                        [n; 3]
                    );
                    assert!(part.positions.iter().flatten().all(|v| v.is_finite()));
                    assert!(part.indices.iter().all(|&i| (i as usize) < n));
                    for sign in [-1., 1.] {
                        assert!(
                            part.indices
                                .iter()
                                .any(|&i| part.positions[i as usize][0] * sign > 0.),
                            "{name} missing a side"
                        );
                    }
                    if index == trim {
                        assert_eq!(part.material["color"], "#369bad", "{name}");
                    }
                }
            }
        }
    }

    #[test]
    fn boot_height_follows_trouser_hem_and_recovers_after_a_change() {
        let library =
            NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap();
        let mut recipe = AraRecipe::default();
        recipe.cartoon.enabled = true;
        recipe.params["outfit"] = json!("none");
        recipe.params["shoes"] = json!("go_go_boots");
        let mut height = |bottom: &str, underwear: bool| {
            recipe.params["bottom"] = json!(bottom);
            recipe.params["underwear"] = json!(underwear);
            let model = NativeCharacter::build(&library, &recipe).unwrap();
            let shaft = model.parts.iter().find(|p| p.name == "go_go_boots_2").unwrap();
            let ys = || shaft.positions.iter().map(|p| p[1]);
            ys().fold(f32::NEG_INFINITY, f32::max) - ys().fold(f32::INFINITY, f32::min)
        };
        let full = height("none", false);
        assert!(height("stove_jeans", true) < full * 0.75);
        for bottom in ["none", "cargo_shorts", "mod_skirt"] {
            assert!((height(bottom, true) - full).abs() < full * 0.01, "{bottom}");
        }
    }

    #[test]
    fn both_pump_heels_reach_their_own_forefoot_plane() {
        let library =
            NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap();
        let mut recipe = AraRecipe::default();
        recipe.cartoon.enabled = true;
        recipe.cartoon.strength = 1.;
        recipe.params["rig"] = json!("none");
        recipe.params["outfit"] = json!("none");
        recipe.params["shoes"] = json!("heels");
        recipe.params["weight"] = json!(0.85);
        let model = NativeCharacter::build(&library, &recipe).unwrap();
        for left in [false, true] {
            let bounds = |name: &str| {
                let part = model.parts.iter().find(|p| p.name == name).unwrap();
                let mut lo = f32::INFINITY;
                let mut hi = f32::NEG_INFINITY;
                for &[x, y, z] in &part.positions {
                    assert!(x.is_finite() && y.is_finite() && z.is_finite());
                    if (x > 0.) == left {
                        lo = lo.min(y);
                        hi = hi.max(y);
                    }
                }
                (lo, hi)
            };
            let (sole, _) = bounds("heels_2");
            let (tip, seat) = bounds("heels_3");
            assert!((tip - sole).abs() < 0.001, "tip {tip} sole {sole}");
            assert!(seat - tip > 0.02, "collapsed heel {tip} to {seat}");
        }
    }
}
