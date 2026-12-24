//! Native Ara skeleton construction, CPU skinning, and sampled-motion playback.
//!
//! The motion file is an *offline* artefact.  It contains normalized local
//! rotation deltas for the canonical game skeleton, so it is safe to apply to
//! the proportioned skeleton built from an individual character's joints.

#[cfg(test)]
use crate::native_character::SkinWeightSourceTopology;
use crate::{
    native_assets::{Array, NativeLibrary},
    native_character::NativePart,
};
use bevy::prelude::{Mat4, Quat, Vec3};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    io::Read,
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
};

#[derive(Clone, Debug)]
pub struct NativeBone {
    pub name: String,
    pub parent: Option<usize>,
    pub head: Vec3,
    pub tail: Vec3,
    /// World-space rest orientation.  Local Y follows the bone.
    pub rotation: Quat,
}

#[derive(Clone, Debug)]
struct SupportPoint {
    rest: Vec3,
    joints: [u16; 4],
    weights: [f32; 4],
}

/// A character-specific rig. Positions passed to [`NativeRig::skin_positions`]
/// are already in metres and grounded, as are the bone heads and tails.
#[derive(Clone, Debug)]
pub struct NativeRig {
    pub kind: String,
    pub rest_pose: String,
    pub bones: Vec<NativeBone>,
    base_joints: Vec<[u16; 4]>,
    base_weights: Vec<[f32; 4]>,
    // Scoped to this assembled character. The suit and its stitched detail
    // share one weight solve before conversion into the selected rest pose.
    suit_skin: HashMap<String, (Vec<[u16; 4]>, Vec<[f32; 4]>)>,
    bind_world: Vec<Mat4>,
    inverse_bind: Vec<Mat4>,
    bind_local_rotation: Vec<Quat>,
    bind_local_offset: Vec<Vec3>,
    /// Canonical T-pose world frames used as the UAL retarget reference.
    animation_reference_world: Vec<Quat>,
    /// A-pose to selected-rest-pose transforms, retained for parts assembled
    /// after the rig (garments and accessories included).
    rest_pose_transforms: Vec<Mat4>,
    /// Body-height factor for normalized root-motion samples.
    root_motion_scale: f32,
    /// Extra shoulder abduction (radians) added to every clip; see `arm_clearance`.
    arm_spread: f32,
    stride_clearance: f32,
    limit_kick: bool,
    rolled_denim: bool,
    long_coat: bool,
    glance_joints: Option<[usize; 3]>,
    knit_collar: Option<[usize; 3]>,
    blazer_hips: Option<[usize; 3]>,
    rolled_cuffs: bool,
    open_blouse: bool,
    cuff_bends: Option<[f32; 2]>,
    glance_hand_turn: Option<f32>,
    knit_front: Option<([usize; 2], f32)>,
    coat_spine: Option<[usize; 2]>,
    lapel_front: Option<([usize; 2], f32)>,
    bound_gauntlets: bool,
    coat_arms: [Option<[usize; 3]>; 2],
    fingertips: [Option<(usize, Vec3)>; 2],
    wide_legs: Option<[[usize; 5]; 2]>,
    torso: Option<[usize; 2]>,
    legs: [Option<[usize; 3]>; 2],
    soles: [Vec<SupportPoint>; 2],
    knees: Vec<SupportPoint>,
    motions: Arc<MotionBank>,
}

#[derive(Clone, Debug, Default)]
struct MotionBank {
    clips: BTreeMap<String, MotionClip>,
    t_clips: BTreeMap<String, MotionClip>,
    full_clips: BTreeMap<String, MotionClip>,
    full_t_clips: BTreeMap<String, MotionClip>,
    /// Imported libraries use their own 67-node naming convention and are
    /// retargeted at pose time through `animation_channel`.
    external_clips: BTreeMap<String, MotionClip>,
}
static MOTION_CACHE: OnceLock<Mutex<HashMap<PathBuf, Arc<MotionBank>>>> = OnceLock::new();

/// Importing a library can replace its cache while an embedded host remains
/// alive. Subsequent rig builds must not retain the old decoded bank.
pub(crate) fn invalidate_motion_cache(root: &std::path::Path) {
    if let Some(cache) = MOTION_CACHE.get() {
        cache.lock().unwrap().remove(root);
    }
}

#[derive(Clone, Debug)]
struct MotionClip {
    looped: bool,
    duration: f32,
    bones: Vec<String>,
    times: Vec<f32>,
    /// Frame-major normalized local rotation deltas, xyzw.
    rotations: Vec<Vec<[f32; 4]>>,
    /// Optional frame-major root translations in canonical metres.
    roots: Vec<[f32; 3]>,
    source: Option<String>,
    parents: Vec<Option<usize>>,
    bind_rotations: Vec<[f32; 4]>,
    translations: Vec<Vec<[f32; 3]>>,
    bind_translations: Vec<[f32; 3]>,
}

#[derive(Deserialize)]
struct MotionFile {
    #[serde(default)]
    clips: BTreeMap<String, MotionFileClip>,
    #[serde(default, alias = "tClips")]
    t_clips: BTreeMap<String, MotionFileClip>,
    #[serde(default, alias = "fullClips")]
    full_clips: BTreeMap<String, MotionFileClip>,
    #[serde(default, alias = "fullTClips")]
    full_t_clips: BTreeMap<String, MotionFileClip>,
}

#[derive(Deserialize)]
struct MotionFileClip {
    #[serde(default, alias = "loop")]
    looped: bool,
    duration: f32,
    bones: Vec<String>,
    times: Vec<f32>,
    #[serde(alias = "rot")]
    rotations: Vec<Vec<[f32; 4]>>,
    #[serde(default, alias = "root")]
    roots: Vec<[f32; 3]>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    parents: Vec<Option<usize>>,
    #[serde(default, alias = "bindRotations")]
    bind_rotations: Vec<[f32; 4]>,
    #[serde(default)]
    translations: Vec<Vec<[f32; 3]>>,
    #[serde(default, alias = "bindTranslations")]
    bind_translations: Vec<[f32; 3]>,
}

impl From<MotionFileClip> for MotionClip {
    fn from(value: MotionFileClip) -> Self {
        Self {
            looped: value.looped,
            duration: value.duration.max(0.0),
            bones: value.bones,
            times: value.times,
            rotations: value.rotations,
            roots: value.roots,
            source: value.source,
            parents: value.parents,
            bind_rotations: value.bind_rotations,
            translations: value.translations,
            bind_translations: value.bind_translations,
        }
    }
}

#[derive(Clone)]
struct BoneDef {
    name: String,
    parent: Option<String>,
    head: String,
    tail: Option<String>,
    mh: Vec<String>,
}

impl NativeRig {
    /// Builds a game, game-lite, or complete MakeHuman skeleton from the
    /// morphed base vertices. `coords` and `floor` use Ara's decimetre space.
    pub fn build(
        lib: &NativeLibrary,
        coords: &[[f32; 3]],
        floor: f32,
        params: &Value,
    ) -> Result<Self, String> {
        Self::build_with_toe_pivot_fit(lib, coords, floor, params, 0.)
    }

    pub fn build_with_toe_pivot_fit(
        lib: &NativeLibrary,
        coords: &[[f32; 3]],
        floor: f32,
        params: &Value,
        toe_pivot_fit_strength: f32,
    ) -> Result<Self, String> {
        let kind = string_param(params, "rig").unwrap_or("game");
        if kind == "none" {
            return Err("cannot build a NativeRig for rig=none".into());
        }
        let face = bool_param(params, "faceBones").unwrap_or(false);
        let rest_pose = string_param(params, "restPose").unwrap_or("A").to_owned();
        let source = source_bones(&lib.base.meta)?;
        let defs = if kind == "full" {
            full_defs(&source)
        } else {
            game_defs(&source, kind == "game", face)
        };
        if defs.is_empty() {
            return Err("selected rig has no bones".into());
        }

        let joint_indices = lib
            .base
            .meta
            .get("joints")
            .and_then(Value::as_object)
            .ok_or("base metadata has no joints map")?;
        let joint = |name: &str| -> Result<Vec3, String> {
            let indices = joint_indices
                .get(name)
                .and_then(Value::as_array)
                .ok_or_else(|| format!("joint {name:?} is missing"))?;
            if indices.is_empty() {
                return Err(format!("joint {name:?} has no vertices"));
            }
            let mut p = Vec3::ZERO;
            for index in indices {
                let index = index
                    .as_u64()
                    .ok_or_else(|| format!("joint {name:?} has a non-index"))?
                    as usize;
                p += Vec3::from(
                    *coords
                        .get(index)
                        .ok_or_else(|| format!("joint {name:?} references vertex {index}"))?,
                );
            }
            // Ara geometry is decimetres. The character root is grounded in metres.
            Ok(Vec3::new(
                p.x / indices.len() as f32,
                p.y / indices.len() as f32 - floor,
                p.z / indices.len() as f32,
            ) * 0.1)
        };

        let mut name_index = HashMap::new();
        for (index, def) in defs.iter().enumerate() {
            name_index.insert(def.name.as_str(), index);
        }
        let heads: Vec<Vec3> = defs
            .iter()
            .map(|d| joint(&d.head))
            .collect::<Result<_, _>>()?;
        let mut first_child = HashMap::<usize, usize>::new();
        for (index, def) in defs.iter().enumerate() {
            if let Some(parent) = def
                .parent
                .as_deref()
                .and_then(|p| name_index.get(p))
                .copied()
            {
                first_child.entry(parent).or_insert(index);
            }
        }
        // The reference uses these main branches for stable spine/hand frames.
        for (parent, child) in [
            ("Hips", "Spine"),
            ("Spine2", "Neck"),
            ("LeftHand", "LeftHandMiddle1"),
            ("RightHand", "RightHandMiddle1"),
            ("Head", "HeadTop_End"),
        ] {
            if let (Some(&p), Some(&c)) = (name_index.get(parent), name_index.get(child)) {
                first_child.insert(p, c);
            }
        }
        let mut bones: Vec<NativeBone> = Vec::with_capacity(defs.len());
        for (index, def) in defs.iter().enumerate() {
            let parent = def
                .parent
                .as_deref()
                .and_then(|p| name_index.get(p))
                .copied();
            let mut tail = if let Some(tail) = def.tail.as_deref() {
                joint(tail)?
            } else if let Some(&child) = first_child.get(&index) {
                heads[child]
            } else if let Some(parent) = parent {
                let direction = (heads[index] - heads[parent]).normalize_or_zero();
                heads[index] + direction * 0.03
            } else {
                heads[index] + Vec3::Y * 0.03
            };
            let mut direction = tail - heads[index];
            if direction.length_squared() < 1e-10 {
                direction = parent
                    .map(|p| bones[p].tail - bones[p].head)
                    .unwrap_or(Vec3::Y);
                tail = heads[index] + direction.normalize_or_zero() * 0.03;
            }
            bones.push(NativeBone {
                name: def.name.clone(),
                parent,
                head: heads[index],
                tail,
                rotation: bone_frame(direction),
            });
        }

        // Use the same MakeHuman landmark frame as the wardrobe baker, even
        // when the selected skeleton omits finger bones.
        if let Some(hand) = bones
            .iter()
            .position(|b| b.name == "RightHand" || b.name == "wrist.R")
        {
            let wrist = bones[hand].head;
            let index = joint("finger2-1.R____head").ok();
            let middle = joint("finger3-1.R____head").ok();
            let pinky = joint("finger5-1.R____head").ok();
            let thumb = joint("finger1-3.R____tail").ok();
            let (head, tail, rotation) =
                if let (Some(index), Some(middle), Some(pinky), Some(thumb)) =
                    (index, middle, pinky, thumb)
                {
                    let mut palm = (index - wrist).cross(pinky - wrist).normalize_or_zero();
                    if (thumb - wrist).dot(palm) < 0.0 {
                        palm = -palm;
                    }
                    let y = (index - pinky).normalize_or_zero();
                    let forward = (middle - wrist).normalize_or_zero();
                    let z = (forward - y * forward.dot(y)).normalize_or_zero();
                    let x = y.cross(z);
                    let mid = (index + pinky) * 0.5;
                    let head = mid + palm * 0.024 - forward * 0.012;
                    (
                        head,
                        head + y * 0.06,
                        Quat::from_mat3(&bevy::math::Mat3::from_cols(x, y, z)),
                    )
                } else {
                    let head = bones[hand].head + (bones[hand].tail - bones[hand].head) * 0.65;
                    (head, head + Vec3::Y * 0.03, bones[hand].rotation)
                };
            bones.push(NativeBone {
                name: "WeaponR".into(),
                parent: Some(hand),
                head,
                tail,
                rotation,
            });
        }
        let (base_joints, base_weights) = base_skin(lib, &source, &defs)?;
        if toe_pivot_fit_strength > 0. {
            refit_toe_pivots(
                lib,
                coords,
                floor,
                &mut bones,
                &base_joints,
                &base_weights,
                toe_pivot_fit_strength.clamp(0., 1.),
            )?;
        }
        let mut animation_reference_bones = bones.clone();
        apply_t_pose(&mut animation_reference_bones);
        let (animation_reference_bind, _, _, _) = bind_matrices(&animation_reference_bones);
        let animation_reference_world = animation_reference_bind
            .iter()
            .map(Quat::from_mat4)
            .collect();
        let rest_pose_transforms = if rest_pose.eq_ignore_ascii_case("T") {
            apply_t_pose(&mut bones)
        } else {
            vec![Mat4::IDENTITY; bones.len()]
        };
        let (bind_world, inverse_bind, bind_local_rotation, bind_local_offset) =
            bind_matrices(&bones);
        // Match Animator's `character.height / 1.8` scale.  `coords` are the
        // morphed, ungrounded base mesh in decimetres, while `floor` is in the
        // same space.
        let root_motion_scale =
            (coords.iter().map(|p| p[1]).fold(floor, f32::max) - floor) * 0.1 / 1.8;
        // Bind the endpoint to the last articulated phalanx. The lite
        // skeleton has a rigid hand and no individual finger joints.
        let fingertips = [
            ("finger3-3.R", "RightHandMiddle3", "RightHand", "wrist.R"),
            ("finger3-3.L", "LeftHandMiddle3", "LeftHand", "wrist.L"),
        ]
        .map(|(finger, game, hand, wrist)| {
            let index = [finger, game, hand, wrist]
                .iter()
                .find_map(|name| name_index.get(name).copied())?;
            let tip = joint(&format!("{finger}____tail")).ok()?;
            Some((index, rest_pose_transforms[index].transform_point3(tip)))
        });
        let legs = [
            [
                ["RightUpLeg", "upperleg01.R"],
                ["RightLeg", "lowerleg01.R"],
                ["RightFoot", "foot.R"],
            ],
            [
                ["LeftUpLeg", "upperleg01.L"],
                ["LeftLeg", "lowerleg01.L"],
                ["LeftFoot", "foot.L"],
            ],
        ]
        .map(|names| {
            let [hip, knee, ankle] =
                names.map(|pair| pair.iter().find_map(|n| name_index.get(n).copied()));
            Some([hip?, knee?, ankle?])
        });
        let motions = MotionBank::load(&lib.root)?;
        Ok(Self {
            kind: kind.to_owned(),
            rest_pose,
            bones,
            base_joints,
            base_weights,
            suit_skin: HashMap::new(),
            bind_world,
            inverse_bind,
            bind_local_rotation,
            bind_local_offset,
            animation_reference_world,
            rest_pose_transforms,
            root_motion_scale,
            arm_spread: 0.,
            stride_clearance: 0.,
            limit_kick: false,
            rolled_denim: false,
            long_coat: false,
            glance_joints: None,
            knit_collar: None,
            blazer_hips: None,
            rolled_cuffs: false,
            open_blouse: false,
            cuff_bends: None,
            glance_hand_turn: None,
            knit_front: None,
            coat_spine: None,
            lapel_front: None,
            bound_gauntlets: false,
            coat_arms: [None; 2],
            fingertips,
            wide_legs: None,
            torso: None,
            legs,
            soles: Default::default(),
            knees: Vec::new(),
            motions,
        })
    }

    /// Spreads the arms outward by `radians` in every sampled clip pose, for bodies
    /// wider than the realistic hm08 body the clips were retargeted against.
    pub fn set_arm_spread(&mut self, radians: f32) {
        self.arm_spread = radians.max(0.);
    }
    pub fn arm_spread(&self) -> f32 {
        self.arm_spread
    }

    /// Abducts each upper arm about the chest's forward axis, in place on local rotations.
    fn spread_arms(&self, locals: &mut [Quat]) {
        if self.arm_spread <= 0. {
            return;
        }
        let parents: Vec<_> = self.bones.iter().map(|b| b.parent).collect();
        let world = world_rotations(locals, &parents);
        for (i, bone) in self.bones.iter().enumerate() {
            // Forearms take part of the spread too, so bent-elbow swings (run,
            // cheer) carry the hands clear of a deeper belly.
            let sign = match bone.name.as_str() {
                "LeftArm" | "upperarm01.L" => 1.,
                "RightArm" | "upperarm01.R" => -1.,
                "LeftForeArm" | "lowerarm01.L" => FOREARM_SPREAD,
                "RightForeArm" | "lowerarm01.R" => -FOREARM_SPREAD,
                _ => continue,
            };
            let Some(parent) = bone.parent else { continue };
            // The body's forward axis (+Z at rest), carried along by the torso.
            let torso = world[parent] * Quat::from_mat4(&self.bind_world[parent]).inverse();
            let spread = Quat::from_axis_angle(torso * Vec3::Z, sign * self.arm_spread);
            locals[i] = (world[parent].inverse() * spread * world[parent] * locals[i]).normalize();
        }
    }

    fn transferred_weights(&self, part: &NativePart, vertex: usize) -> HashMap<u16, f32> {
        let refs = part.refs.get(vertex).copied();
        let factors = part
            .ref_weights
            .get(vertex)
            .copied()
            .unwrap_or([1.0, 0.0, 0.0]);
        let mut accumulated = HashMap::<u16, f32>::new();
        if let Some(refs) = refs {
            for (base, factor) in refs.into_iter().zip(factors) {
                if let (Some(js), Some(ws)) = (
                    self.base_joints.get(base as usize),
                    self.base_weights.get(base as usize),
                ) {
                    for influence in 0..4 {
                        *accumulated.entry(js[influence]).or_default() +=
                            ws[influence] * factor.max(0.0);
                    }
                }
            }
        }
        accumulated
    }

    // The visible insert under a buttoned blazer has no sleeves. If its
    // edges inherit the upper arm while the facing follows the chest, the
    // two layers trade places when the shoulder turns. Give both fronts
    // the same spine blend, retaining the neck, armhole and rear bindings.
    fn bind_knit_insert(&mut self, knit: &NativePart, blazer: &NativePart) {
        let bone = |names: [&str; 2]| self.bones.iter().position(|b| names.contains(&b.name.as_str()));
        let (Some(hip), Some(waist), Some(chest), Some(neck), Some(arm)) = (
            bone(["Hips", "spine05"]), bone(["Spine", "spine04"]), bone(["Spine2", "spine02"]),
            bone(["Neck", "neck01"]), bone(["RightArm", "upperarm01.R"]),
        ) else { return };
        let base = self.bones[waist].head.y;
        let height = self.bones[neck].head.y - base;
        let width = self.bones[arm].head.x.abs();
        if height < 0.001 || width < 0.001 { return; }

        let legs = [bone(["RightUpLeg", "upperleg01.R"]), bone(["LeftUpLeg", "upperleg01.L"])];
        if let [Some(right), Some(left)] = legs {
            self.blazer_hips = Some([hip, right, left]);
        }
        for (part, insert) in [(knit, true), (blazer, false)] {
            let (mut joints, mut weights) = self.skin_part(part);
            for (i, &[x, y, z]) in part.positions.iter().enumerate() {
                let t = (y - base) / height;
                let front = ((z - 0.026) / 0.05).clamp(0., 1.);
                let side = ((x.abs() - 0.07) / 0.045).clamp(0., 1.);
                let mut blend = front.max(side);
                if !insert {
                    let skirt = ((0.42 - t) / 0.32).clamp(0., 1.);
                    let span = width + (0.27 - width).max(0.) * skirt;
                    blend *= ((1.19 - x.abs() / span) / 0.38).clamp(0., 1.)
                        * ((z + 0.08) / 0.08).clamp(0., 1.);
                }
                if blend <= 0. { continue; }
                // Distribute the bend over the full jacket front instead
                // of folding it about the single narrow waist joint.
                let high = ((t + 0.18) / 0.94).clamp(0., 1.);
                let low = 1. - high;
                let mut mix = HashMap::new();
                for (joint, weight) in joints[i].into_iter().zip(weights[i]) {
                    *mix.entry(joint).or_default() += weight * (1. - blend);
                }
                let mut pelvis = blend * low;
                if let [Some(right), Some(left)] = legs {
                    // Blend through the centre seam as the legs alternate.
                    let step = 0.72 * ((self.bones[hip].head.y + 0.14 - y) / 0.22).clamp(0., 1.);
                    let side = (0.5 + x / 0.11).clamp(0., 1.);
                    *mix.entry(right as u16).or_default() += pelvis * step * (1. - side);
                    *mix.entry(left as u16).or_default() += pelvis * step * side;
                    pelvis *= 1. - step;
                }
                *mix.entry(hip as u16).or_default() += pelvis;
                *mix.entry(chest as u16).or_default() += blend * high;
                (joints[i], weights[i]) = top_four_stable(mix);
            }
            self.suit_skin.insert(part.name.clone(), (joints, weights));
        }
    }

    // The long coat's facing crosses an arm-weighted section of the chest.
    // Let the lapels turn with the tucked shirt. Fade back to the original
    // sleeve binding at the shoulder, keeping the back and cuffs untouched.
    fn bind_long_coat(&mut self, parts: &[NativePart]) {
        let Some(coat) = parts.iter().find(|p| p.name.strip_suffix("_0")
            .is_some_and(crate::native_wardrobe::outerwear::has_tails))
        else { return };
        let Some(shirt) = parts.iter().find(|p| p.name.strip_suffix("_0")
            .is_some_and(|id| !crate::native_wardrobe::short_shirt(id)))
        else { return };
        self.bound_gauntlets = parts.iter().any(|p| p.name == "glove_farm_0")
            && parts.iter().any(|p| p.name == "tailoring:guild_coat" && p.material["coatCut"].is_string());
        // Folded arms must clear the deeper of the lapel and the exposed shirt.
        if self.knit_front.is_none() {
            self.lapel_front = self.front_depth(shirt, Some(coat));
        }
        let joint = |names: [&str; 2]| self.bones.iter().position(|b| names.contains(&b.name.as_str()));
        self.coat_spine = joint(["Spine1", "spine03"])
            .zip(joint(["Spine2", "spine02"]))
            .map(|(mid, chest)| [mid, chest]);
        let [Some([right, ..]), Some([left, ..])] = self.arm_joints() else { return };
        let span = (self.bones[left].head.x - self.bones[right].head.x).abs() * 0.5;
        if span < 0.001 { return; }
        let (joints, mut weights) = self.skin_part(coat);
        for ((ids, mix), &[x, _, z]) in joints.iter().zip(&mut weights).zip(&coat.positions) {
            let front = ((z + 0.015) / 0.045).clamp(0., 1.);
            let centre = ((0.90 - x.abs() / span) / 0.36).clamp(0., 1.);
            if front * centre == 0. { continue; }
            for (&id, w) in ids.iter().zip(mix.iter_mut()) {
                if id as usize == left || id as usize == right {
                    *w *= 1. - 0.45 * front * centre;
                }
            }
            let sum: f32 = mix.iter().sum();
            if sum > 0. {
                for w in mix { *w /= sum; }
            }
        }
        // bind_suit_panels transfers these same weights to the embroidery.
        self.suit_skin.insert(coat.name.clone(), (joints, weights));
    }

    pub(crate) fn bind_suit_panels(&mut self, parts: &[NativePart]) {
        self.bind_long_coat(parts);
        let wearing = |id: &str| parts.iter().any(|part| part.name == id);
        let camp = wearing("open_cardigan_0") || wearing("engineer_coat_0");
        let crew = wearing("linen_overshirt_0") && wearing("crew_tee_0");
        let denim = wearing("festival_denim_0");
        if denim || crew || (camp && wearing("camp_shirt_1")) {
            self.fit_high_collar();
        }
        let inset = wearing("open_cardigan_1") || wearing("linen_overshirt_1");
        self.glance_hand_turn = if inset {
            // Keep the turning wrist inside the fitted sleeve during the glance.
            Some(0.40)
        } else if wearing("open_cardigan_0") || crew {
            Some(0.70)
        } else if denim || (camp && wearing("camp_shirt_1")) {
            // A full-length cuff leaves less room to turn the wrist.
            Some(0.40)
        } else {
            None
        };
        for shirt in parts.iter().filter(|part| {
            (camp && matches!(part.name.as_str(), "camp_shirt_0" | "camp_shirt_1"))
                || (crew && part.name == "crew_tee_0")
                || (denim && part.name == "tank_top_0")
        }) {
            // The tucked shirt stops before the armhole. Keep the shoulder
            // motion, but soften the upper arm's pull on the exposed chest.
            // Use the same falloff on the collar and cache before mapping trim.
            let (joints, mut weights) = self.skin_part(shirt);
            for (ids, mix) in joints.iter().zip(&mut weights) {
                for (&id, w) in ids.iter().zip(mix.iter_mut()) {
                    // The gesturing arm needs a little more follow-through
                    // on the wave and the hand-to-temple pose.
                    *w *= match self.bones[id as usize].name.as_str() {
                        "RightArm" | "upperarm01.R" => 0.55,
                        "LeftArm" | "upperarm01.L" => 0.515,
                        _ => 1.,
                    };
                }
                let sum: f32 = mix.iter().sum();
                if sum > 0. {
                    for w in mix { *w /= sum; }
                }
            }
            self.suit_skin.insert(shirt.name.clone(), (joints, weights));
        }
        for panel in parts {
            let Some(id) = panel.name.strip_prefix("tailoring:") else { continue };
            let shared = self.suit_skin.contains_key(&format!("{id}_0"));
            if !shared && crate::native_wardrobe::outerwear::block(id) != "suit_jacket" {
                continue;
            }
            let Some(shell) = parts.iter().find(|p| p.name.strip_suffix("_0") == Some(id)) else {
                continue;
            };
            if !shared && shell.material["fitSkinWeightSmoothingIterations"] != 1 {
                continue;
            }
            // A cropped panel lacks some of the shell's neighbours at its
            // edges. Smoothing the two independently pulls trim off the
            // sleeve in a bend. Recover the source using its unchanged
            // barycentric binding, resolving duplicates by fitted position.
            let key = |p: &NativePart, i: usize| (p.refs[i], p.ref_weights[i].map(f32::to_bits));
            let mut sources = HashMap::<_, Vec<usize>>::new();
            for i in 0..shell.refs.len() {
                sources.entry(key(shell, i)).or_default().push(i);
            }
            let skin = self.skin_part(shell);
            // Guild vest sleeves replace the original faces. After compaction
            // only the armhole still has a counterpart in the coat. Keep the
            // sleeve's own weights elsewhere, matching the seam to the coat.
            let inset = panel.material["coatCut"].is_string().then(|| self.skin_part(panel));
            let mapped: Option<Vec<_>> = (0..panel.refs.len()).map(|i| {
                let p = Vec3::from(panel.positions[i]);
                let Some(indices) = sources.get(&key(panel, i)) else {
                    return inset.as_ref().map(|(joints, weights)| (joints[i], weights[i]));
                };
                indices.iter().copied().min_by_key(|&j| {
                    p.distance_squared(Vec3::from(shell.positions[j])).to_bits()
                }).map(|j| (skin.0[j], skin.1[j]))
            }).collect();
            if let Some(mapped) = mapped {
                self.suit_skin.insert(panel.name.clone(), mapped.into_iter().unzip());
                self.suit_skin.insert(shell.name.clone(), skin);
            }
        }
    }

    /// Transfers base-mesh weights to a fitted part through its three
    /// barycentric base references. Parts with no references receive the root.
    pub fn skin_part(&self, part: &NativePart) -> (Vec<[u16; 4]>, Vec<[f32; 4]>) {
        // These imported waves are bound to the scalp even at the tips.
        // Blend into the chest across the nape so turns cannot sweep the
        // hanging section through the sleeves.
        if part.name == "custom:h002-c1-hair" {
            let bone = |names: [&str; 2]| self.bones.iter().position(|b| names.contains(&b.name.as_str()));
            if let (Some(head), Some(neck), Some(chest)) = (
                bone(["Head", "head"]), bone(["Neck", "neck01"]), bone(["Spine2", "spine02"]),
            ) {
                let top = self.bones[head].head.y;
                let span = (top - self.bones[neck].head.y).max(0.06);
                return part.positions.iter().map(|&[_, y, _]| {
                    let t = ((top + 0.035 - y) / (span + 0.045)).clamp(0., 1.);
                    let t = t * t * (3. - 2. * t);
                    ([head as u16, neck as u16, chest as u16, 0],
                     [(1. - t).powi(2), 2. * t * (1. - t), t * t, 0.])
                }).unzip();
            }
        }
        if let Some(skin) = self.suit_skin.get(&part.name)
            && skin.0.len() == part.positions.len()
        {
            return skin.clone();
        }
        if let Some(joint) = part.rigid_joint.as_deref() {
            let joint = self.rigid_joint_index(joint).unwrap_or(0) as u16;
            let mut joints = vec![[joint, 0, 0, 0]; part.positions.len()];
            let mut weights = vec![[1.0, 0.0, 0.0, 0.0]; part.positions.len()];
            // The rear ring of a utility pouch follows the skinned belt.
            // Keep the rest on the pelvis, including the hardware and tools.
            if part.name.strip_suffix("_0").is_some_and(crate::native_wardrobe::pouches::supported) {
                for range in part.material["strapVertices"].as_array().into_iter().flatten() {
                    let (Some(start), Some(length)) = (range[0].as_u64(), range[1].as_u64()) else {
                        continue;
                    };
                    let (start, length) = (start as usize, length as usize);
                    if start >= joints.len() { continue; }
                    let (ids, mix) = top_four(self.transferred_weights(part, start));
                    let end = start.saturating_add(length).min(joints.len());
                    joints[start..end].fill(ids);
                    weights[start..end].fill(mix);
                }
            }
            return (joints, weights);
        }
        // A split front can follow each thigh independently. Share the
        // same falloff between cloth and its raised stitching so a high
        // knee lifts the hem without pulling the waistband or the back.
        let panel = part.name.strip_prefix("tailoring:");
        let outer = panel.or_else(|| part.name.strip_suffix("_0"));
        let workcoat = outer.is_some_and(crate::native_wardrobe::outerwear::workcoat);
        let hem = outer
            .is_some_and(|id| crate::native_wardrobe::outerwear::open(id)
                && !crate::native_wardrobe::outerwear::cropped(id));
        let legs = if hem {
            [
                ["RightUpLeg", "upperleg01.R"],
                ["LeftUpLeg", "upperleg01.L"],
            ]
            .map(|names| {
                self.bones
                    .iter()
                    .position(|bone| names.contains(&bone.name.as_str()))
            })
        } else {
            [None; 2]
        };
        // A wide turned cuff reaches over the instep. Follow the shoe at
        // the front rim and fade back to the authored shin weights above
        // the ankle. Use the same field for any stitched panel at the hem.
        let insteps = if matches!(
            part.name.as_str(),
            "palazzo_pants_0" | "tailoring:palazzo_pants" | "dance_slacks_0" | "tailoring:dance_slacks"
            | "country_slacks_0" | "tailoring:country_slacks"
            | "pleat_pants_0" | "tailoring:pleat_pants"
        ) {
            [
                (["RightFoot", "foot.R"], ["RightLeg", "lowerleg01.R"]),
                (["LeftFoot", "foot.L"], ["LeftLeg", "lowerleg01.L"]),
            ]
            .map(|(names, knees)| {
                let foot = self
                    .bones
                    .iter()
                    .position(|b| names.contains(&b.name.as_str()))?;
                let ankle = self.bones[foot].head;
                let knee = self
                    .bones
                    .iter()
                    .find(|b| knees.contains(&b.name.as_str()))?
                    .head;
                Some((foot as u16, ankle, ankle.distance(knee).max(0.001)))
            })
        } else {
            [None; 2]
        };
        // A folded hood rests on the shoulders. Near the nape, the shell's
        // body references can include the lower face. Transfer that entire
        // subtree to the neck before truncating to four influences.
        let hood = crate::native_wardrobe::hoods::is_hood(&part.name);
        let collar = hood.then(|| {
            let head = self.bones.iter().position(|b| matches!(b.name.as_str(), "Head" | "head"))?;
            let neck = self.bones[head].parent?;
            let facial = (0..self.bones.len()).filter(|&bone| {
                std::iter::successors(Some(bone), |&i| self.bones[i].parent)
                    .take(self.bones.len()).any(|i| i == head)
            }).map(|i| i as u16).collect::<Vec<_>>();
            Some((neck as u16, facial))
        }).flatten();
        let mut joints = vec![[0; 4]; part.positions.len()];
        let mut weights = vec![[0.0; 4]; part.positions.len()];
        for vertex in 0..part.positions.len() {
            let mut accumulated = self.transferred_weights(part, vertex);
            if let Some((neck, facial)) = &collar {
                let moved: f32 = facial.iter().filter_map(|i| accumulated.remove(i)).sum();
                if moved > 0. {
                    *accumulated.entry(*neck).or_default() += moved;
                }
            }
            if hem {
                let [x, y, z] = part.positions[vertex];
                if let Some(leg) = legs[usize::from(x > 0.)] {
                    let z = if panel.is_some() { z - 0.0019 } else { z };
                    let lower = ((self.bones[leg].head.y + 0.115 - y) / 0.17).clamp(0., 1.);
                    let lift = if workcoat {
                        // The longer side panels sweep across the thigh at
                        // heel strike. Follow it around to the hip seam,
                        // fading the influence towards the centre back.
                        let drop = ((self.bones[leg].head.y + 0.13 - y) / 0.15).clamp(0., 1.);
                        let side = ((x.abs() - 0.035) / 0.09).clamp(0., 1.);
                        let wrap = ((z + 0.105) * 7.).clamp(0., 1.).max(side);
                        0.86 * drop * wrap
                    } else {
                        0.58 * lower * ((z - 0.015) * 9.).clamp(0., 1.)
                    };
                    if lift > 0. {
                        for weight in accumulated.values_mut() {
                            *weight *= 1. - lift;
                        }
                        *accumulated.entry(leg as u16).or_default() += lift;
                    }
                }
            }
            let p = Vec3::from(part.positions[vertex]);
            if let Some((foot, ankle, shin)) = insteps[usize::from(p.x > 0.)] {
                let offset = (p - ankle) / shin;
                let lower = ((0.53 - offset.y) / 0.35).clamp(0., 1.);
                let front = ((offset.z + 0.065) / 0.29).clamp(0., 1.);
                // Long hems need more of the ankle rotation than cropped
                // ones. Taper the extra influence out before the calf.
                let low_hem = ((0.16 - offset.y) / 0.13).clamp(0., 1.);
                let lift = (0.54 + 0.37 * low_hem) * lower * front;
                if lift > 0. {
                    for weight in accumulated.values_mut() {
                        *weight *= 1. - lift;
                    }
                    *accumulated.entry(foot).or_default() += lift;
                }
            }
            (joints[vertex], weights[vertex]) = top_four(accumulated);
        }
        if let Ok(vertices) = skin_weight_repair_vertices(part) {
            if !vertices.is_empty() {
                if let Ok((repaired_joints, repaired_weights)) =
                    repair_skin_weights(part, &joints, &weights, &vertices, self.bones.len())
                {
                    joints = repaired_joints;
                    weights = repaired_weights;
                }
            }
        }
        // This remains opt-in metadata on imported garments.  CustomGarment
        // validates it before a part is assembled; malformed ad-hoc runtime
        // parts retain the historical direct transfer rather than risking a
        // malformed topology allocation in this infallible render path.
        if let Ok(iterations) = skin_weight_smoothing_iterations(part) {
            if iterations > 0 {
                if let Ok((smoothed_joints, smoothed_weights)) =
                    smooth_skin_weights(part, &joints, &weights, iterations, self.bones.len())
                {
                    joints = smoothed_joints;
                    weights = smoothed_weights;
                }
            }
        }
        (joints, weights)
    }

    /// Applies the selected bind-pose conversion to a generated part. Call
    /// this before uploading the part; it is a no-op for the default A-pose.
    pub fn to_rest_pose(&self, part: &NativePart) -> NativePart {
        if self
            .rest_pose_transforms
            .iter()
            .all(|m| *m == Mat4::IDENTITY)
        {
            return part.clone();
        }
        let (joints, weights) = self.skin_part(part);
        let mut posed = part.clone();
        for (vertex, position) in posed.positions.iter_mut().enumerate() {
            let mut output = Vec3::ZERO;
            for influence in 0..4 {
                if let Some(transform) = self
                    .rest_pose_transforms
                    .get(joints[vertex][influence] as usize)
                {
                    output += transform.transform_point3(Vec3::from(*position))
                        * weights[vertex][influence];
                }
            }
            *position = output.to_array();
        }
        posed
    }

    pub fn inverse_bind_matrices(&self) -> &[Mat4] {
        &self.inverse_bind
    }
    pub fn bind_world_matrices(&self) -> &[Mat4] {
        &self.bind_world
    }
    pub fn clip_duration(&self, id: &str) -> Option<f32> {
        self.motions
            .external_clips
            .get(id)
            .or_else(|| self.motions.clips.get(id))
            .map(|clip| clip.duration)
    }
    pub fn clip_looped(&self, id: &str) -> Option<bool> {
        self.motions
            .external_clips
            .get(id)
            .or_else(|| self.motions.clips.get(id))
            .map(|clip| clip.looped)
    }
    /// IDs actually available for this asset root, including imported UAL clips.
    pub fn clip_ids(&self) -> Vec<String> {
        let mut ids: Vec<_> = self.motions.clips.keys().cloned().collect();
        ids.extend(self.motions.external_clips.keys().cloned());
        ids.sort();
        ids.dedup();
        ids
    }

    /// Evaluates the named sampled clip and returns mesh skin matrices. Missing
    /// clips deliberately return the bind pose, so a bad animation selection
    /// never invalidates generated character geometry.
    pub fn pose(&self, clip: &str, time: f32) -> Vec<Mat4> {
        self.sample_pose(clip, time, true).0
    }

    /// Sample a single cycle including its final root-motion key for export.
    pub fn pose_clamped(&self, clip: &str, time: f32) -> Vec<Mat4> {
        self.pose_for_export(clip, time).0
    }

    /// Include root displacement from stance fitting separately from travel.
    pub(crate) fn pose_for_export(&self, clip: &str, time: f32) -> (Vec<Mat4>, Vec3) {
        self.sample_pose(clip, time, false)
    }

    pub(crate) fn set_stride_clearance(&mut self, extra: f32, limit_kick: bool) {
        self.limit_kick = limit_kick;
        self.stride_clearance = extra;
        self.arm_spread += extra;
    }

    // A close swing grazes the leading thigh. Restrict the extra clearance
    // to locomotion so the raised hand stays clear of the head in a wave.
    pub(crate) fn fit_gloved_stride(&mut self) {
        self.stride_clearance = self.stride_clearance.max(0.105);
    }

    pub(crate) fn fit_high_collar(&mut self) {
        self.glance_joints = self.collar_joints();
    }

    fn collar_joints(&self) -> Option<[usize; 3]> {
        // Split-neck rigs need a different transfer.
        let head = self.bones.iter().position(|bone| bone.name == "Head")?;
        let neck = self.bones[head].parent?;
        if self.bones[neck].name != "Neck" { return None; }
        Some([self.bones[neck].parent?, neck, head])
    }

    // Ease the tilt more than the yaw to clear a high collar.
    fn clear_collar(&self, pose: &mut [Mat4], [chest, neck, head]: [usize; 3], kick: bool) {
        let rotation = |m: Mat4| m.to_scale_rotation_translation().1.normalize();
        let angle = rotation(pose[neck]).angle_between(rotation(pose[head])).abs();
        // During a kick, retain the original head motion on entry and
        // recovery. The chin only approaches the collar at deep flexion.
        let t = if kick {
            if angle <= 0.55 { return; }
            ((angle - 0.55) / 0.40).min(1.)
        } else {
            ((angle - 0.14) / 0.34).clamp(0., 1.)
        };
        let ease = t * t * (3. - 2. * t);
        let length = self.bones[head].head.distance(self.bones[neck].head);
        let lift = pose[chest].transform_vector3(Vec3::Y) * (0.14 * length * ease);
        self.move_branch(pose, neck, Mat4::from_translation(lift));
        for (parent, joint) in [(chest, neck), (neck, head)] {
            let base = rotation(pose[parent]);
            let current = rotation(pose[joint]);
            let local = (base.inverse() * current).to_scaled_axis();
            // Keep the lateral tilt and small turns: the raised hand must
            // still meet the side of the head. Ease only the largest yaw.
            let yaw = local.y.abs();
            let limit = 0.37;
            let eased = yaw.min(limit) + 0.105 * ((yaw - limit).max(0.) / 0.105).tanh();
            let turn = Vec3::new(local.x * 0.42, eased.copysign(local.y), local.z);
            let turn = if kick { local.lerp(turn, ease) } else { turn };
            let target = base * Quat::from_scaled_axis(turn);
            let delta = target * current.inverse();
            let pivot = pose[joint].transform_point3(self.bones[joint].head);
            let turn = Mat4::from_rotation_translation(delta, pivot - delta * pivot);
            self.move_branch(pose, joint, turn);
        }
    }

    pub(crate) fn fit_pushed_cuffs(&mut self, weight: f32) {
        // A fuller upper arm meets the exposed forearm sooner in a wave.
        let fullness = ((weight - 0.68) / 0.11).clamp(0., 1.);
        self.cuff_bends = Some([1.04 - 0.22 * fullness, 1.21 - 0.16 * fullness]);
    }

    pub(crate) fn fit_sleeves(&mut self, long: bool, rolled_cuffs: bool) {
        self.rolled_cuffs = rolled_cuffs;
        self.long_coat = long;
        self.coat_arms = self.arm_joints();
    }

    fn front_depth(&self, cloth: &NativePart, jacket: Option<&NativePart>) -> Option<([usize; 2], f32)> {
        let joint = |names: [&str; 2]| {
            self.bones.iter().position(|b| names.contains(&b.name.as_str()))
        };
        let (Some(root), Some(neck)) = (joint(["Spine", "spine04"]), joint(["Neck", "neck01"])) else {
            return None;
        };
        let origin = self.bones[root].head;
        let axis = self.bones[neck].head - origin;
        let height = axis.length();
        if height < 0.001 { return None; }
        let front = Vec3::X.cross(axis).normalize_or_zero();
        // Open coats expose the jumper through the centre. Include both
        // surfaces but exclude coat tails below the waist and raised collars.
        let depth = cloth.positions.iter()
            .chain(jacket.into_iter().flat_map(|part| &part.positions))
            .map(|p| Vec3::from(*p) - origin)
            .filter(|p| p.x.abs() < 0.35 * height && (jacket.is_none() || (-0.15..0.95).contains(&(p.y / height))))
            .map(|p| p.dot(front)).fold(0_f32, f32::max);
        Some(([root, neck], depth / height))
    }

    // Measure the sweater once in the neutral pose. Reuse its front depth
    // for folded-arm gestures instead of testing the garment mesh each frame.
    pub(crate) fn fit_pullover(&mut self, cloth: &NativePart, jacket: Option<&NativePart>) {
        self.open_blouse = cloth.name == "gallery_blouse_0";
        if matches!(cloth.name.as_str(), "scholar_knit_0" | "links_knit_0" | "cricket_knit_0") {
            self.knit_collar = self.collar_joints();
        }
        self.knit_front = self.front_depth(cloth, jacket);
        if let Some(shell) = jacket
            && shell.name.strip_suffix("_0").is_some_and(|id|
                crate::native_wardrobe::outerwear::block(id) == "suit_jacket")
        {
            self.bind_knit_insert(cloth, shell);
        }
    }

    pub(crate) fn fit_wide_legs(&mut self, rolled_denim: bool) {
        self.rolled_denim = rolled_denim;
        let [right, left] = self.arm_joints();
        let joint = |names: [&str; 2]| {
            self.bones
                .iter()
                .position(|b| names.contains(&b.name.as_str()))
        };
        let side = |arm: Option<[usize; 3]>, hip, knee| {
            let [a, e, w] = arm?;
            Some([a, e, w, joint(hip)?, joint(knee)?])
        };
        let right = side(
            right,
            ["RightUpLeg", "upperleg01.R"],
            ["RightLeg", "lowerleg01.R"],
        );
        let left = side(
            left,
            ["LeftUpLeg", "upperleg01.L"],
            ["LeftLeg", "lowerleg01.L"],
        );
        self.wide_legs = right.zip(left).map(|(r, l)| [r, l]);
        self.torso = joint(["Spine", "spine04"])
            .zip(joint(["Neck", "neck01"]))
            .map(|(root, neck)| [root, neck]);
    }

    fn arm_joints(&self) -> [Option<[usize; 3]>; 2] {
        // Resolve both arms once. Some rigs split the forearm into
        // twist bones, so use anatomical endpoints rather than parents.
        let joint = |names: [&str; 2]| {
            self.bones
                .iter()
                .position(|b| names.contains(&b.name.as_str()))
        };
        let arm = |a, e, w| Some([joint(a)?, joint(e)?, joint(w)?]);
        [
            arm(
                ["RightArm", "upperarm01.R"],
                ["RightForeArm", "lowerarm01.R"],
                ["RightHand", "wrist.R"],
            ),
            arm(
                ["LeftArm", "upperarm01.L"],
                ["LeftForeArm", "lowerarm01.L"],
                ["LeftHand", "wrist.L"],
            ),
        ]
    }

    fn sample_pose(&self, clip: &str, time: f32, wrap: bool) -> (Vec<Mat4>, Vec3) {
        let mut stance_shift = Vec3::ZERO;
        let mut pose = self.sample_unconstrained(clip, time, wrap);
        // The tired idle curls the chest far enough for the coat waist
        // to fold back over the exposed shirt. Ease only the deepest bend
        // in the middle of the back. Keep the hips and feet planted.
        if clip == "ual1:Idle_Tired_Loop"
            && let Some(([waist, _], _)) = self.lapel_front
            && let Some([mid, chest]) = self.coat_spine
        {
            let rotation = |i: usize| pose[i].to_scale_rotation_translation().1.normalize();
            let base = rotation(waist);
            let flex = (base.inverse() * rotation(chest)).to_scaled_axis().x;
            if flex > 0.70 {
                let excess = flex - 0.70;
                let arch = (excess - 0.08 * (excess / 0.08).tanh()).min(0.53);
                let pivot = pose[mid].transform_point3(self.bones[mid].head);
                let turn = Quat::from_axis_angle(base * Vec3::X, -arch);
                self.move_branch(&mut pose, mid, Mat4::from_rotation_translation(turn, pivot - turn * pivot));
            }
        }
        if clip == "jump" && let Some([hip, right, left]) = self.blazer_hips {
            // A deep squat closes the gap between the waist and thighs.
            // Roll the pelvis back over the planted legs. Keep the two leg
            // branches in world space, including the foot contact points.
            let rotation = |i: usize| pose[i].to_scale_rotation_translation().1.normalize();
            let base = rotation(hip);
            let bend = [right, left].map(|i| -(base.inverse() * rotation(i)).to_scaled_axis().x);
            let excess = (bend[0].min(bend[1]) - 0.78).max(0.);
            if excess > 0. {
                let amount = excess - 0.10 * (excess / 0.10).tanh();
                let turn = Quat::from_axis_angle(base * Vec3::X, -amount);
                let pivot = pose[hip].transform_point3(self.bones[hip].head);
                let change = Mat4::from_rotation_translation(turn, pivot - turn * pivot);
                self.move_branch(&mut pose, hip, change);
                let undo = change.inverse();
                for leg in [right, left] {
                    self.move_branch(&mut pose, leg, undo);
                }
            }
        }
        let collar = match clip {
            "ual1:Idle_LookAround_Loop" => self.glance_joints,
            "jump" | "ual1:Idle_Tired_Loop" | "ual1:Kick" | "ual2:OverhandThrow" if self.open_blouse => self.glance_joints,
            "ual1:Kick" => self.knit_collar,
            _ => None,
        };
        if let Some(joints) = collar {
            self.clear_collar(&mut pose, joints, clip == "ual1:Kick" && !self.open_blouse);
        }
        if clip == "ual1:Idle_LookAround_Loop"
            && let Some(turn_fraction) = self.glance_hand_turn
            && let Some(joints @ [_, _, hand]) = self.coat_arms[0]
        {
            // The deep fold of the forearm cuts through the turned cuff.
            // Keep the palm turning back towards the temple as the elbow opens.
            let original = pose[hand].to_scale_rotation_translation().1;
            self.ease_bend(&mut pose, joints, 0.92);
            let current = pose[hand].to_scale_rotation_translation().1;
            let turn = Quat::IDENTITY.slerp((original * current.inverse()).normalize(), turn_fraction);
            let pivot = pose[hand].transform_point3(self.bones[hand].head);
            self.move_branch(&mut pose, hand, Mat4::from_rotation_translation(turn, pivot - turn * pivot));
        }
        let bend = match clip {
            // A forearm cuff leaves skin close to the elbow crease.
            // Start easing the wave before it meets the upper sleeve.
            "wave" if self.rolled_cuffs => Some(self.cuff_bends.map_or(1.30, |[wave, _]| wave)),
            "wave" => Some(1.52),
            "run" if self.rolled_cuffs => Some(self.cuff_bends.map_or(1.21, |[_, run]| run)),
            _ => None,
        };
        if let Some(bend) = bend {
            // The T conversion flattens the upper sleeve against the elbow.
            // Begin easing earlier to keep the forearm out of the folded rim.
            let bend = if self.rolled_cuffs && self.rest_pose.eq_ignore_ascii_case("T") {
                bend - 0.19
            } else {
                bend
            };
            for joints in self
                .coat_arms
                .iter()
                .take(if clip == "wave" { 1 } else { 2 })
                .flatten()
            {
                self.ease_bend(&mut pose, *joints, bend);
            }
        }
        if self.rolled_cuffs && matches!(clip, "walk" | "walk_slouch" | "run") {
            self.clear_rolled_sleeves(&mut pose, clip);
        }
        if (self.stride_clearance > 0. || self.long_coat)
            && matches!(clip, "walk" | "run" | "walk_slouch")
        {
            self.clothed_stride(&mut pose, clip == "run");
        }
        // A folded shaft or exposed calf can reach the back of the thigh
        // at full flexion. Ease the knee before solving the planted foot.
        if self.rolled_denim && matches!(clip, "sit_idle" | "ual1:Sitting_Talking_Loop"
            | "pick_up" | "jump" | "ual1:Idle_Tired_Loop" | "ual1:Kick"
            | "ual2:OverhandThrow" | "ual2:Farm_PlantSeed") {
            stance_shift = self.clear_denim(&mut pose, clip);
        }
        if Self::uses_stance(clip) {
            self.fit_stance(&mut pose);
        }
        if let (Some(sides), Some(torso)) = (self.wide_legs, self.torso)
            && matches!(
                clip,
                "pick_up"
                    | "ual1:Idle_Tired_Loop"
                    | "ual1:Kick"
                    | "ual2:OverhandThrow"
                    | "ual2:Farm_PlantSeed"
            )
        {
            self.clear_folded_thighs(&mut pose, sides, torso, clip);
        }
        // Keep prop grips and rapid kicks out of the shoulder adjustment.
        if let Some(sides) = self.wide_legs
            && matches!(
                clip,
                "sit_idle"
                    | "ual1:Sitting_Talking_Loop"
                    | "pick_up"
                    | "jump"
                    | "laugh"
                    | "cry"
                    | "ual1:Drink"
                    | "ual1:Idle_Paper"
                    | "ual1:Idle_Tired_Loop"
                    | "ual1:Idle_LookAround_Loop"
                    | "ual2:Idle_FoldArms_Loop"
                    | "ual1:Walk_Formal_Loop"
                    | "ual1:PickUp_Table"
                    | "ual2:Farm_PlantSeed"
                    | "ual2:OverhandThrow"
            )
        {
            // A raised knee gathers the cloth. In the straight-arm
            // conversion the curled thumb sits closer to that fold.
            let clearance = match clip {
                // With a fitted coat the laughing pose crosses the waistband.
                "laugh" if self.coat_arms.iter().any(Option::is_some) => 0.98,
                "sit_idle" | "ual1:Sitting_Talking_Loop" if self.rest_pose.eq_ignore_ascii_case("T") => 0.87,
                "sit_idle" | "ual1:Sitting_Talking_Loop" | "ual2:Farm_PlantSeed" => 0.84,
                _ => 0.80,
            };
            if clip == "ual2:Idle_FoldArms_Loop" {
                // A folded hand crosses the opposite hip. Raise the whole
                // arm from its shoulder, keeping the authored elbow bend.
                for [arm, _, wrist, hip, knee] in sides {
                    let point = |i: usize| pose[i].transform_point3(self.bones[i].head);
                    let pivot = point(arm);
                    let reach = point(wrist) - pivot;
                    let height = point(hip).y + 0.95 * point(hip).distance(point(knee));
                    let lift = (height - point(wrist).y).max(0.);
                    if lift > 0. && let Some(axis) = reach.cross(Vec3::Y).try_normalize() {
                        let turn = Quat::from_axis_angle(axis, (lift / reach.length()).min(0.64));
                        self.move_branch(&mut pose, arm, Mat4::from_rotation_translation(turn, pivot - turn * pivot));
                    }
                }
            } else {
                self.clear_wide_legs(&mut pose, sides, clearance);
            }
        }
        // Reserve extra room for the shirt and lapels when the arms
        // cross the chest. Keep the original reach on throws and pickups.
        if let Some((torso, depth)) = self.lapel_front
            && matches!(clip, "cry" | "ual1:Idle_Paper" | "ual2:Idle_FoldArms_Loop")
        {
            self.clear_pullover(&mut pose, torso, depth, clip == "ual2:Idle_FoldArms_Loop");
            if clip == "ual2:Idle_FoldArms_Loop" {
                // Stack the broad sleeves with the left above the right.
                // Open each elbow towards the viewer so the fingers wrap
                // around the far cuff instead of passing through it.
                let turns = [Vec3::new(0., -0.39, -0.35), Vec3::new(0., 0.25, -0.48)];
                for (arm, bias) in self.coat_arms.iter().zip(turns) {
                    let Some([_, elbow, _]) = *arm else { continue };
                    let pivot = pose[elbow].transform_point3(self.bones[elbow].head);
                    let turn = Quat::from_scaled_axis(bias);
                    self.move_branch(&mut pose, elbow, Mat4::from_rotation_translation(turn, pivot - turn * pivot));
                }
            }
            if self.bound_gauntlets {
                self.clear_gauntlets(&mut pose, clip);
            }
        }
        if let Some((torso, depth)) = self.knit_front
            && ((self.open_blouse && clip == "jump_air") || matches!(clip, "cry" | "laugh" | "jump" | "ual1:Idle_Paper"
                | "ual1:Idle_Tired_Loop" | "ual1:Kick" | "ual2:OverhandThrow"
                | "ual2:Idle_FoldArms_Loop" | "push"
                | "pick_up" | "ual2:Farm_PlantSeed"))
        {
            let tucked = clip == "ual2:Idle_FoldArms_Loop" && self.rolled_cuffs && !self.open_blouse;
            let ease = if self.open_blouse && clip == "jump_air" { 0.08 } else { 0. };
            self.clear_pullover(&mut pose, torso, depth + ease, tucked);
            if self.open_blouse && clip == "ual2:Idle_FoldArms_Loop"
                && let Some([_, elbow, _]) = self.coat_arms[1]
            {
                // Stack the watch above the opposite wrist.
                let pivot = pose[elbow].transform_point3(self.bones[elbow].head);
                let turn = Quat::from_rotation_z(-0.16);
                self.move_branch(&mut pose, elbow, Mat4::from_rotation_translation(turn, pivot - turn * pivot));
            }
            // A turned-up cuff exposes the shin under the hanging sleeve
            // as the torso slumps. Leave a small gap on either side.
            if clip == "ual1:Idle_Tired_Loop" && self.limit_kick && !self.rolled_cuffs && self.wide_legs.is_none() {
                for (side, joints) in self.coat_arms.iter().enumerate() {
                    let Some([arm, _, _]) = *joints else { continue };
                    let pivot = pose[arm].transform_point3(self.bones[arm].head);
                    let turn = Quat::from_rotation_z(if side == 0 { -0.085 } else { 0.085 });
                    self.move_branch(&mut pose, arm, Mat4::from_rotation_translation(turn, pivot - turn * pivot));
                }
            }
            // With the wrists crossed low, turn the left palm outward
            // so the fingertips pass around the opposite sleeve. Wide
            // trousers already lift both wrists above this crossing.
            if clip == "ual2:Idle_FoldArms_Loop" && !tucked && self.wide_legs.is_none()
                && let Some([_, _, wrist]) = self.coat_arms[1]
            {
                let pivot = pose[wrist].transform_point3(self.bones[wrist].head);
                let turn = Quat::from_rotation_y(0.18);
                self.move_branch(&mut pose, wrist, Mat4::from_rotation_translation(turn, pivot - turn * pivot));
            }
            if clip == "cry" && let Some([hips, _, _]) = self.blazer_hips {
                self.clear_dropped_cuffs(&mut pose, hips);
            }
        }
        // Keep the curled fingertips above the raised collar while the
        // hand sweeps back from the temple.
        if clip == "ual1:Idle_LookAround_Loop" && self.knit_collar.is_some() && !self.rolled_cuffs
        {
            for &joints in self.coat_arms.iter().flatten() {
                self.ease_bend(&mut pose, joints, 2.01);
            }
        }
        // On a full sleeve a bent-back palm can enter the cuff. The hand
        // tip supplies the final point even on rigs without finger joints.
        if self.knit_front.is_some() && !self.rolled_cuffs && clip == "push" {
            for &[_, elbow, hand] in self.coat_arms.iter().flatten() {
                let limit = if self.blazer_hips.is_some() { 0.69 } else { 0.84 };
                self.ease_bend(&mut pose, [elbow, hand, hand], limit);
            }
        }
        // Folding a forearm can bring it through the opposite edge of a
        // rolled cuff even with ample torso clearance. Apply this after
        // the torso adjustment, which itself can deepen the bend.
        if self.knit_front.is_some() && self.rolled_cuffs
            && matches!(clip, "cry" | "laugh" | "jump" | "pick_up" | "cheer"
                | "ual1:Idle_Paper" | "ual1:Idle_Tired_Loop" | "ual1:Kick"
                | "ual1:Drink" | "ual1:Idle_LookAround_Loop" | "ual2:OverhandThrow"
                | "ual2:Farm_PlantSeed" | "push")
        {
            // The folded Gallery cuff sits closer to the upper arm.
            // Leave space for the forearm as the hand reaches the temple.
            let limit = if self.open_blouse && clip == "ual1:Idle_LookAround_Loop" {
                1.26
            } else {
                1.43
            };
            for &joints in self.coat_arms.iter().flatten() {
                self.ease_bend(&mut pose, joints, limit);
            }
        }
        if matches!(
            clip,
            "pick_up"
                | "cry"
                | "jump"
                | "ual1:Kick"
                | "ual1:Idle_Tired_Loop"
                | "ual2:OverhandThrow"
                | "ual2:Farm_PlantSeed"
        ) {
            self.clear_floor(&mut pose);
        }
        (pose, stance_shift)
    }

    pub(crate) fn needs_bare_feet(&self) -> bool {
        self.soles.iter().all(Vec::is_empty)
    }

    // Cache a sparse sole profile once from visible, fitted vertices. Each
    // cell keeps its lowest point, with a separate profile for each foot.
    // For a kneeling pose also sample the front of the trouser knees.
    pub(crate) fn add_supports(&mut self, part: &NativePart, knees: bool) {
        let mut profile = BTreeMap::new();
        for &index in &part.indices {
            let [x, y, z] = part.positions[index as usize];
            let mut keep = |face, along: f32, depth| {
                let cell = (
                    face,
                    (x / 0.030).floor() as i32,
                    (along / 0.015).floor() as i32,
                );
                let entry = profile.entry(cell).or_insert((depth, index));
                if depth < entry.0 {
                    *entry = (depth, index);
                }
            };
            if knees {
                if y <= 0.87 {
                    keep(0, y, -z);
                }
            } else if y <= 0.18 {
                // A fully flexed shoe can rest on the toe rather than
                // its sole. Include forward and rear edges as well.
                keep(0, z, y);
                keep(1, y, -z);
                keep(2, y, z);
            }
        }
        if profile.is_empty() {
            return;
        }
        // Bare feet only need the indexed sole samples. Avoid skinning
        // the entire body a second time to obtain these few weights.
        let skin = (part.name != "Body").then(|| self.skin_part(part));
        let indices: BTreeSet<_> = profile.into_values().map(|(_, index)| index).collect();
        for index in indices {
            let i = index as usize;
            let (joints, weights) = match &skin {
                Some((j, w)) => (j[i], w[i]),
                None => top_four(self.transferred_weights(part, i)),
            };
            let samples = if knees {
                &mut self.knees
            } else {
                &mut self.soles[usize::from(part.positions[i][0] > 0.)]
            };
            samples.push(SupportPoint {
                rest: part.positions[i].into(),
                joints,
                weights,
            });
        }
    }

    fn lowest(points: &[SupportPoint], pose: &[Mat4]) -> f32 {
        let mut lowest = 0_f32;
        for point in points {
            let mut y = 0.;
            for (joint, weight) in point.joints.into_iter().zip(point.weights) {
                if weight > 0. {
                    let m = &pose[joint as usize];
                    y += (m.x_axis.y * point.rest.x
                        + m.y_axis.y * point.rest.y
                        + m.z_axis.y * point.rest.z
                        + m.w_axis.y)
                        * weight;
                }
            }
            lowest = lowest.min(y);
        }
        lowest
    }

    // Preserve the authored jump and horizontal travel. Lift only frames
    // whose fitted soles or bent knees would pass through the floor.
    fn clear_floor(&self, pose: &mut [Mat4]) {
        let lowest = self
            .soles
            .iter()
            .chain([&self.knees])
            .map(|points| Self::lowest(points, pose))
            .fold(0., f32::min);
        if lowest < 0. {
            for matrix in pose {
                matrix.w_axis.y -= lowest;
            }
        }
    }

    fn uses_stance(clip: &str) -> bool {
        matches!(
            clip,
            "walk"
                | "walk_slouch"
                | "run"
                | "carry_walk"
                | "push"
                | "ual1:Walk_Formal_Loop"
                | "sit_idle"
                | "ual1:Sitting_Talking_Loop"
        )
    }

    // glTF interpolates local joint rotations, so two clear shoe poses
    // can still sweep through the ground. Only subdivide intervals with
    // a measured dip, keeping the original samples and clip duration.
    pub(crate) fn refine_stance_keys(
        &self,
        clip: &str,
        times: &mut Vec<f32>,
        frames: &mut Vec<Vec<Mat4>>,
    ) {
        if !Self::uses_stance(clip) || self.needs_bare_feet() {
            return;
        }
        let mut mid = vec![Mat4::IDENTITY; self.bones.len()];
        let mut i = 0;
        while i + 1 < times.len() {
            let (a, b) = (times[i], times[i + 1]);
            if b - a > 1. / 100. {
                let local = |frame: &[Mat4], j: usize| {
                    let world = frame[j] * self.bind_world[j];
                    self.bones[j]
                        .parent
                        .map_or(world, |p| (frame[p] * self.bind_world[p]).inverse() * world)
                };
                for (j, bone) in self.bones.iter().enumerate() {
                    let left = local(&frames[i], j);
                    let right = local(&frames[i + 1], j);
                    let rotation = Quat::from_mat4(&left)
                        .normalize()
                        .slerp(Quat::from_mat4(&right).normalize(), 0.5);
                    let origin = (left.w_axis + right.w_axis).truncate() * 0.5;
                    let transform = Mat4::from_rotation_translation(rotation, origin);
                    mid[j] = bone.parent.map_or(transform, |p| mid[p] * transform);
                }
                for (world, inverse) in mid.iter_mut().zip(&self.inverse_bind) {
                    *world *= *inverse;
                }
                if self
                    .soles
                    .iter()
                    .any(|points| Self::lowest(points, &mid) < -0.00125)
                {
                    let time = (a + b) * 0.5;
                    times.insert(i + 1, time);
                    // Correct the interpolated glTF pose itself. Resampling
                    // the source here can introduce an extra hip or knee
                    // key that was absent from the original exported arc.
                    self.ease_toe_roll(&mut mid);
                    self.fit_stance(&mut mid);
                    frames.insert(i + 1, mid.clone());
                    continue;
                }
            }
            i += 1;
        }
    }

    // At toe-off the leg can be nearly straight. A millimetre of
    // vertical ankle translation then demands a disproportionate knee
    // bend. Ease a pitched shoe around the ankle at the inserted sample.
    fn ease_toe_roll(&self, pose: &mut [Mat4]) {
        for (side, leg) in self.legs.iter().enumerate() {
            let Some([_, _, foot]) = *leg else { continue };
            let ankle = pose[foot].transform_point3(self.bones[foot].head);
            let forward = pose[foot].transform_vector3(Vec3::Z);
            if forward.y >= -0.25 {
                continue;
            }
            let mut lowest = Vec3::ZERO;
            for point in &self.soles[side] {
                let mut p = Vec3::ZERO;
                for (j, w) in point.joints.into_iter().zip(point.weights) {
                    if w > 0. {
                        p += pose[j as usize].transform_point3(point.rest) * w;
                    }
                }
                if p.y < lowest.y {
                    lowest = p;
                }
            }
            if lowest.y >= 0. {
                continue;
            }
            let arm = (lowest - ankle).cross(Vec3::Y);
            let distance = arm.length();
            if distance < 0.04 {
                continue;
            }
            let rotation = Quat::from_axis_angle(arm / distance, (-lowest.y / distance).min(0.065));
            self.move_branch(
                pose,
                foot,
                Mat4::from_rotation_translation(rotation, ankle - rotation * ankle),
            );
        }
    }

    fn clear_denim(&self, pose: &mut [Mat4], clip: &str) -> Vec3 {
        let mut shift = Vec3::ZERO;
        let mut legs = 0;
        for &leg in self.legs.iter().flatten() {
            let [upper, _, foot] = leg;
            let hip = pose[upper].transform_point3(self.bones[upper].head);
            let start = pose[foot];
            let ankle = start.transform_point3(self.bones[foot].head);
            self.ease_bend(pose, leg, if clip == "sit_idle" { 1.05 } else { 1.18 });
            if !matches!(clip, "sit_idle" | "ual1:Sitting_Talking_Loop" | "pick_up" | "ual2:Farm_PlantSeed") {
                continue;
            }
            legs += 1;
            let shifted = pose[foot].transform_point3(self.bones[foot].head);
            if shifted.distance_squared(ankle) < 1e-10 {
                continue;
            }
            // During a squat both feet are planted. Move the hips back
            // over them instead of sliding the boots across the floor.
            if clip == "pick_up" {
                shift += ankle - shifted;
            } else {
                // Seated and kneeling poses need independent ankle heights.
                let ray = shifted - hip;
                if let Some(dir) = Vec3::new(ray.x, 0., ray.z).try_normalize() {
                    let dy = ankle.y - hip.y;
                    let distance = (ray.length_squared() - dy * dy).max(0.).sqrt();
                    let target = dir * distance + Vec3::Y * dy;
                    if let Some(unit) = target.try_normalize() {
                        let turn = Quat::from_rotation_arc(ray.normalize(), unit);
                        self.move_branch(pose, upper, Mat4::from_rotation_translation(turn, hip - turn * hip));
                    }
                }
            }
            // Retain the original foot orientation after both rotations.
            let end = pose[foot];
            let delta = end.transform_point3(self.bones[foot].head) - ankle;
            self.move_branch(pose, foot, Mat4::from_translation(delta) * start * end.inverse());
        }
        if legs > 0 && clip == "pick_up" {
            shift /= legs as f32;
            for matrix in pose {
                matrix.w_axis += shift.extend(0.);
            }
        }
        shift
    }

    // Preserve the hip anchor and the travelling foot's horizontal track.
    // Bend the leg in its current plane and keep the ankle's world rotation.
    fn fit_stance(&self, pose: &mut [Mat4]) {
        for (side, leg) in self.legs.iter().enumerate() {
            let Some([upper, lower, foot]) = *leg else {
                continue;
            };
            let depth = -Self::lowest(&self.soles[side], pose);
            if depth <= 0. {
                continue;
            }
            let [hip, knee, ankle] =
                [upper, lower, foot].map(|i| pose[i].transform_point3(self.bones[i].head));
            let target = ankle + Vec3::Y * depth;
            let thigh = knee - hip;
            let shin = ankle - knee;
            let span = target - hip;
            let distance = span.length();
            if distance < 0.001 || thigh.length_squared() < 1e-6 || shin.length_squared() < 1e-6 {
                continue;
            }
            if distance <= (thigh.length() - shin.length()).abs()
                || distance > thigh.length() + shin.length()
            {
                continue;
            }
            let axis = span / distance;
            let reach = (thigh.length_squared() - shin.length_squared() + distance.powi(2))
                / (2. * distance);
            let height = (thigh.length_squared() - reach.powi(2)).max(0.).sqrt();
            // Near extension a tiny bend can point almost anywhere. Use
            // the shin's forward direction to stabilise the knee plane.
            let forward = (pose[lower] * self.bind_world[lower])
                .transform_vector3(Vec3::Z)
                .reject_from_normalized(axis)
                .normalize_or_zero();
            let bend = thigh.reject_from_normalized(axis);
            let hint = (thigh.length() * 0.065 - bend.dot(forward)).max(0.);
            let Some(pole) = (bend + forward * hint).try_normalize() else {
                continue;
            };
            let bent = axis * reach + pole * height;
            if bent.length_squared() < 1e-6 || (span - bent).length_squared() < 1e-6 {
                continue;
            }
            let a = Quat::from_rotation_arc(thigh.normalize(), bent.normalize());
            let b = Quat::from_rotation_arc(shin.normalize(), (span - bent).normalize());
            let turn = |r: Quat, p: Vec3| Mat4::from_rotation_translation(r, p - r * p);
            self.move_branch(pose, upper, turn(a, hip));
            self.move_branch(pose, lower, turn(b * a.inverse(), hip + bent));
            self.move_branch(pose, foot, turn(b.inverse(), target));
        }
    }

    // A deep fold can press the collar and upper arms through both knees.
    // Ease the lumbar bend without moving the feet, pelvis or root track.
    fn clear_folded_thighs(
        &self,
        pose: &mut [Mat4],
        sides: [[usize; 5]; 2],
        torso: [usize; 2],
        clip: &str,
    ) {
        let [base, neck] = torso.map(|i| pose[i].transform_point3(self.bones[i].head));
        let up = (neck - base).normalize_or_zero();
        let width = |slot: usize| {
            let [r, l] = sides.map(|j| self.bones[j[slot]].head);
            r.distance(l)
        };
        // Broad shoulders sweep farther through the fold while turning.
        // Scale the allowance by shoulder span relative to hip spacing.
        let broad = ((width(0) / width(3).max(0.001) - 1.25) * 1.8).clamp(0., 1.);
        let (axis, angle) = match clip {
            "pick_up" | "ual1:Idle_Tired_Loop" | "ual2:Farm_PlantSeed" | "ual2:OverhandThrow" => {
                let limit = if clip == "ual2:OverhandThrow" {
                    0.18 + 0.19 * broad
                } else if clip == "ual2:Farm_PlantSeed" {
                    0.42 + 0.19 * broad
                } else {
                    0.42
                };
                let bend = ((0.82 - up.y) / 0.49).clamp(0., 1.);
                (up.cross(Vec3::Y), limit * bend * bend * (3. - 2. * bend))
            }
            "ual1:Kick" => {
                // Let the torso lean away as the knee rises, avoiding a
                // sudden shoulder correction when the knee passes the hand.
                let [_, _, _, hip, knee] =
                    sides[0].map(|i| pose[i].transform_point3(self.bones[i].head));
                let other = sides[1][3];
                let lift = ((knee - hip).normalize_or_zero().y + 0.4).clamp(0., 1.);
                (
                    hip - pose[other].transform_point3(self.bones[other].head),
                    (0.19 + 0.24 * broad) * lift,
                )
            }
            _ => return,
        };
        if angle > 0.
            && let Some(axis) = axis.try_normalize()
        {
            let turn = Quat::from_axis_angle(axis, angle);
            self.move_branch(
                pose,
                torso[0],
                Mat4::from_rotation_translation(turn, base - turn * base),
            );
            if matches!(
                clip,
                "pick_up" | "ual2:Farm_PlantSeed" | "ual2:OverhandThrow"
            ) {
                for [arm, elbow, hand, _, _] in sides {
                    let wrist = pose[hand].transform_point3(self.bones[hand].head);
                    let target = base + turn.inverse() * (wrist - base);
                    self.restore_reach(pose, arm, elbow, hand, target);
                }
            }
        }
    }

    // Keep the wrist close to the authored reach when the chest rises.
    // Extend in the original elbow plane before pointing at the target.
    fn restore_reach(
        &self,
        pose: &mut [Mat4],
        arm: usize,
        elbow: usize,
        hand: usize,
        target: Vec3,
    ) {
        let [a, e, w] = [arm, elbow, hand].map(|i| pose[i].transform_point3(self.bones[i].head));
        let upper = e - a;
        let lower = w - e;
        let goal = target - a;
        let span = upper.length() * lower.length();
        if span < 1e-6 {
            return;
        }
        if goal.length_squared() > (w - a).length_squared()
            && let Some(axis) = lower.cross(upper).try_normalize()
        {
            let cos = (goal.length_squared() - upper.length_squared() - lower.length_squared())
                / (2. * span);
            let bend = upper.angle_between(lower);
            let delta = (bend - cos.clamp(-1., 0.98).acos()).max(0.);
            let extend = Quat::from_axis_angle(axis, delta);
            self.move_branch(
                pose,
                elbow,
                Mat4::from_rotation_translation(extend, e - extend * e),
            );
        }
        let reach = pose[hand].transform_point3(self.bones[hand].head) - a;
        if let (Some(from), Some(to)) = (reach.try_normalize(), goal.try_normalize()) {
            let aim = Quat::from_rotation_arc(from, to);
            self.move_branch(pose, arm, Mat4::from_rotation_translation(aim, a - aim * a));
        }
    }

    // Secondary gestures can bring a relaxed hand through a wide trouser
    // leg. Use the posed thigh as a capsule, so the clearance follows a
    // seated or crouching knee. Rotate the entire arm around the shoulder.
    fn clear_wide_legs(&self, pose: &mut [Mat4], sides: [[usize; 5]; 2], clearance: f32) {
        for (side, joints) in sides.iter().enumerate() {
            let [arm, _, hand, _, _] = *joints;
            let [shoulder, elbow, wrist, hip, knee] =
                joints.map(|i| pose[i].transform_point3(self.bones[i].head));
            let other = sides[1 - side][3];
            let across = hip - pose[other].transform_point3(self.bones[other].head);
            let thigh = knee - hip;
            let length = thigh.length();
            if length < 0.001 {
                continue;
            }
            let (digit, tip) = self.fingertips[side].unwrap_or_else(|| {
                let bone = &self.bones[hand];
                (hand, bone.head.lerp(bone.tail, 1.65))
            });
            let tip = pose[digit].transform_point3(tip);
            let mut angle = 0.0_f32;
            let mut turn_axis = Vec3::ZERO;
            for point in [
                elbow,
                elbow.lerp(wrist, 0.5),
                wrist,
                wrist.lerp(tip, 0.5),
                tip,
            ] {
                let t = ((point - hip).dot(thigh) / length.powi(2)).clamp(0., 1.);
                let offset = point - (hip + thigh * t);
                let radius = length * (clearance - 0.055 * t);
                let reach = point - shoulder;
                let overlap = (radius - offset.length()).max(0.);
                // Bias towards the outside of the leg when the hand is
                // buried, but let a hand crossing the belly move forward.
                let away = offset + across * 0.55;
                turn_axis += reach.cross(away) * overlap;
                angle = angle.max(overlap / reach.length().max(0.01));
            }
            if let Some(axis) = turn_axis.try_normalize() {
                let rotation = Quat::from_axis_angle(axis, 0.43 * (angle * 3.65).tanh());
                let turn =
                    Mat4::from_rotation_translation(rotation, shoulder - rotation * shoulder);
                self.move_branch(pose, arm, turn);
            }
        }
    }

    // Ease the final part of elbow or wrist flexion about a fixed pivot.
    // For a terminal hand use its tail instead of a child joint.
    fn ease_bend(&self, pose: &mut [Mat4], joints: [usize; 3], bend: f32) {
        let [a, b, c] = joints;
        let start = pose[a].transform_point3(self.bones[a].head);
        let pivot = pose[b].transform_point3(self.bones[b].head);
        let end = if b == c { self.bones[c].tail } else { self.bones[c].head };
        let upper = pivot - start;
        let lower = pose[c].transform_point3(end) - pivot;
        let axis = lower.cross(upper);
        let angle = axis.length().atan2(lower.dot(upper));

        if angle > bend
            && let Some(axis) = axis.try_normalize()
        {
            let target = bend + 0.19 * ((angle - bend) / 0.19).tanh();
            let rotation = Quat::from_axis_angle(axis, angle - target);
            let turn = Mat4::from_rotation_translation(rotation, pivot - rotation * pivot);
            self.move_branch(pose, joints[1], turn);
        }
    }

    // In a deep stoop the hanging hands can cross the opposite cuff.
    // Use the posed shoulder line so turning the spine does not introduce
    // an offset on the outside arm.
    fn clear_dropped_cuffs(&self, pose: &mut [Mat4], hips: usize) {
        let [Some(right), Some(left)] = self.coat_arms else { return };
        let [r, l] = [right[0], left[0]].map(|i| pose[i].transform_point3(self.bones[i].head));
        let across = (l - r).normalize_or_zero();
        let forward = pose[hips].transform_vector3(Vec3::Z).normalize_or_zero();
        for ([arm, _, wrist], pivot, outward) in [(right, r, -across), (left, l, across)] {
            // Keep the wrists apart, then carry the forearms in front
            // of the jacket hem as the sleeves drop past the waistband.
            for (axis, clearance, limit) in [(outward, 0.07, 0.12), (forward, 0.61, 0.23)] {
                let hand = pose[wrist].transform_point3(self.bones[wrist].head);
                let reach = (hand - pivot).normalize_or_zero();
                let gap = (clearance - reach.dot(axis)).max(0.);
                if gap > 0. && let Some(turn_axis) = reach.cross(axis).try_normalize() {
                    let turn = Quat::from_axis_angle(turn_axis, limit * (gap / 0.16).tanh());
                    self.move_branch(pose, arm, Mat4::from_rotation_translation(turn, pivot - turn * pivot));
                }
            }
        }
    }

    // Long vest sleeves and the fitted gauntlet meet at the wrist.
    // Work on the two branches only, never the mesh or the finger curls.
    fn clear_gauntlets(&self, pose: &mut [Mat4], clip: &str) {
        for (side, arm) in self.coat_arms.iter().enumerate() {
            let Some([_, elbow, wrist]) = *arm else { continue };
            let (joint, turn) = if clip == "cry" {
                // Open the tucked forearms just enough to bring the
                // fingertips in front of the lapels as the head drops.
                (elbow, Quat::from_rotation_y(if side == 0 { -0.16 } else { 0.16 }))
            } else {
                // In both clips the right palm turns into its cuff. Leave
                // the supporting hand and its grip exactly as authored.
                if side != 0 { continue; }
                // Ease the wrist toward the forearm while keeping the
                // elbows and the distance between the wrists unchanged.
                let rest = Quat::from_mat4(&pose[elbow]) * Quat::from_mat4(&pose[wrist]).inverse();
                let amount = if clip == "ual2:Idle_FoldArms_Loop" { 0.55 } else { 0.38 };
                (wrist, Quat::IDENTITY.slerp(rest.normalize(), amount))
            };
            let pivot = pose[joint].transform_point3(self.bones[joint].head);
            self.move_branch(pose, joint, Mat4::from_rotation_translation(turn, pivot - turn * pivot));
        }
    }

    fn clear_pullover(&self, pose: &mut [Mat4], torso: [usize; 2], depth: f32, tucked: bool) {
        let [base, neck] = torso.map(|i| pose[i].transform_point3(self.bones[i].head));
        let height = base.distance(neck).max(0.001);
        let up = (neck - base) / height;
        let lateral = pose[torso[0]].transform_vector3(Vec3::X);
        let front = lateral.cross(up).normalize_or_zero();
        let across = up.cross(front);
        for (side, joints) in self.coat_arms.iter().enumerate() {
            let Some([arm, elbow, wrist]) = *joints else { continue };
            // A stooped shoulder can put the upper arm across the side seam
            // even when the elbow is outside the torso. Keep a small outward
            // slant on the upper sleeve as the arm drops past the ribs.
            if self.rolled_cuffs && !tucked {
                let shoulder = pose[arm].transform_point3(self.bones[arm].head);
                let bend = pose[elbow].transform_point3(self.bones[elbow].head);
                let outward = across * if side == 0 { -1. } else { 1. };
                let direction = (bend - shoulder).normalize_or_zero();
                let lowered = (-direction.dot(up) * 1.75).clamp(0., 1.);
                let shortfall = (0.52 - direction.dot(outward)).max(0.);
                if let Some(axis) = direction.cross(outward).try_normalize() {
                    let angle = lowered * 0.48 * (shortfall / 0.30).tanh();
                    let rotation = Quat::from_axis_angle(axis, angle);
                    self.move_branch(pose, arm, Mat4::from_rotation_translation(
                        rotation, shoulder - rotation * shoulder));
                }
            }
            // Let the elbow lead. Then unfold the forearm only as far as
            // needed to keep the hand on the outside of the knitted front.
            for joint in [arm, elbow] {
                let pivot = pose[joint].transform_point3(self.bones[joint].head);
                let hand = pose[wrist].transform_point3(self.bones[wrist].head);
                let bend = pose[elbow].transform_point3(self.bones[elbow].head);
                let (digit, end) = self.fingertips[side].unwrap_or((wrist, self.bones[wrist].tail));
                let tip = pose[digit].transform_point3(end);
                let mut correction = Vec3::ZERO;
                let mut angle = 0_f32;
                for point in [bend, bend.lerp(hand, 0.5), hand, hand.lerp(tip, 0.6), tip] {
                    let q = (point - base) / height;
                    let y = q.dot(up);
                    let x = q.dot(across);
                    let (ease, taper) = if tucked { (0.17, 0.46) } else { (0.23, 0.38) };
                    let radius = depth + ease - taper * (y - 0.52).max(0.);
                    let delta = front * q.dot(front) + across * x;
                    let gap = (radius - delta.length()).max(0.)
                        * ((y + 0.38) * 5.).clamp(0., 1.) * ((1.16 - y) * 5.).clamp(0., 1.);
                    if gap <= 0. { continue; }
                    let reach = point - pivot;
                    if reach.length_squared() < 0.0001 { continue; }
                    let normal = (delta + front * 0.22).normalize_or_zero();
                    correction += reach.cross(normal) * gap;
                    angle = angle.max(gap * height / reach.length().max(0.1));
                }
                if let Some(axis) = correction.try_normalize() {
                    let cap = if joint == arm { 0.53 } else { 0.78 };
                    let rotation = Quat::from_axis_angle(axis, cap * (1.38 * angle / cap).tanh());
                    let turn = Mat4::from_rotation_translation(rotation, pivot - rotation * pivot);
                    self.move_branch(pose, joint, turn);
                }
            }
        }
    }

    // A rolled sleeve needs space between the elbow and ribcage as
    // the arm comes forward. Use the shoulder frame so a turning torso
    // doesn't change the clearance. Leave the outgoing swing alone.
    fn clear_rolled_sleeves(&self, pose: &mut [Mat4], clip: &str) {
        for (side, arm) in self.coat_arms.iter().enumerate() {
            let Some([i, elbow, wrist]) = *arm else {
                continue;
            };
            let bone = &self.bones[i];
            let sign = if side == 0 { -1. } else { 1. };
            let Some(parent) = bone.parent else { continue };
            let torso = Quat::from_mat4(&pose[parent]);
            let axis = torso.inverse() * pose[i].transform_vector3(bone.rotation * Vec3::Y);
            // A stooped torso brings the forearm inward across the waist.
            let clearance = if clip == "walk_slouch" { 0.595 } else { 0.555 };
            // The straight-arm bind places the inner arm closer to the
            // torso after retargeting. Allow for that loss of clearance.
            let bind_margin = if self.rest_pose.eq_ignore_ascii_case("T") {
                0.045
            } else {
                0.
            };
            let shortfall = clearance + bind_margin - sign * axis.x;
            if axis.y < -0.45 && shortfall > 0. {
                let extra = (shortfall / -axis.y).min(0.16);
                let rotation = Quat::from_axis_angle(torso * Vec3::Z, sign * extra);
                let pivot = pose[i].transform_point3(bone.head);
                self.move_branch(
                    pose,
                    i,
                    Mat4::from_rotation_translation(rotation, pivot - rotation * pivot),
                );
            }
            // The trailing forearm passes close to the hem during a
            // slouch. Rotate towards the outside in the arm's own plane.
            if matches!(clip, "run" | "walk_slouch") {
                let pivot = pose[elbow].transform_point3(self.bones[elbow].head);
                let hand = pose[wrist].transform_point3(self.bones[wrist].head);
                let outward = torso * Vec3::X * sign;
                let direction = (hand - pivot).normalize_or_zero();
                if let Some(axis) = direction.cross(outward).try_normalize() {
                    let extra = match clip {
                        "run" if self.rest_pose.eq_ignore_ascii_case("T") => 0.15,
                        "run" => 0.09,
                        _ => 0.075,
                    };
                    let rotation = Quat::from_axis_angle(axis, extra);
                    self.move_branch(
                        pose,
                        elbow,
                        Mat4::from_rotation_translation(rotation, pivot - rotation * pivot),
                    );
                }
            }
        }
    }

    // Retarget at sampling time so the exported channels and live preview
    // use the same arm swing and knee range. Other garments pay no pose cost.
    fn clothed_stride(&self, pose: &mut [Mat4], run: bool) {
        if self.stride_clearance == 0. {
            // Only the fingertips brush a straight coat tail. Swing from
            // the elbow to leave the collar, shoulders and stride alone.
            for (i, bone) in self.bones.iter().enumerate() {
                let sign = match bone.name.as_str() {
                    "LeftForeArm" | "lowerarm01.L" => 1.,
                    "RightForeArm" | "lowerarm01.R" => -1.,
                    _ => continue,
                };
                let Some(parent) = bone.parent else { continue };
                let direction =
                    pose[parent].transform_vector3(self.bones[parent].rotation * Vec3::Y);
                let trailing = (0.55 - 2.4 * direction.z).clamp(if run { 0. } else { 0.42 }, 1.);
                let rotation = Quat::from_rotation_z(sign * trailing * 0.18);
                let pivot = pose[i].transform_point3(bone.head);
                self.move_branch(
                    pose,
                    i,
                    Mat4::from_rotation_translation(rotation, pivot - rotation * pivot),
                );
            }
            return;
        }
        for (i, bone) in self.bones.iter().enumerate() {
            let mut adjusted_foot = None;
            let rotation = match bone.name.as_str() {
                "LeftArm" | "RightArm" | "upperarm01.L" | "upperarm01.R" => {
                    let sign = if matches!(bone.name.as_str(), "LeftArm" | "upperarm01.L") {
                        1.
                    } else {
                        -1.
                    };
                    // Only push the trailing hand out. Keep the lifted arm
                    // free to swing across the front of the chest.
                    let down = pose[i].transform_vector3(bone.rotation * Vec3::Y);
                    let trailing = (0.55 - 2.4 * down.z).clamp(if run { 0. } else { 0.42 }, 1.);
                    // Use the measured flare to clear wider skirts on the
                    // forward pass too, where the fingertips cross the hip.
                    let ease = (1. - trailing) * self.stride_clearance;
                    Quat::from_rotation_z(sign * (trailing * if run { 0.31 } else { 0.23 } + ease))
                }
                "LeftLeg" | "RightLeg" | "lowerleg01.L" | "lowerleg01.R" if run && self.limit_kick => {
                    let Some(parent) = bone.parent else { continue };
                    let current = Quat::from_mat4(&pose[i]);
                    let relative = current * Quat::from_mat4(&pose[parent]).inverse();
                    let swing = relative.to_scaled_axis();
                    let angle = swing.length();
                    if angle < 0.88 {
                        continue;
                    }
                    // Ease into a shorter kick. A planted foot must never
                    // be dragged by a cloth correction.
                    let Some(foot) = self.bones.iter().position(|b| {
                        b.parent == Some(i)
                            && matches!(
                                b.name.as_str(),
                                "LeftFoot" | "RightFoot" | "foot.L" | "foot.R"
                            )
                    }) else {
                        continue;
                    };
                    let ankle = pose[foot].transform_point3(self.bones[foot].head);
                    let lift = ((ankle.y - self.bones[foot].head.y) / 0.19).clamp(0., 1.);
                    if lift <= 0. {
                        continue;
                    }
                    adjusted_foot = Some(foot);
                    let target = 0.88 + 0.08 * ((angle - 0.88) / 0.08).tanh();
                    Quat::from_scaled_axis(swing * ((target / angle - 1.) * lift))
                }
                _ => continue,
            };
            let pivot = pose[i].transform_point3(bone.head);
            let turn = Mat4::from_rotation_translation(rotation, pivot - rotation * pivot);
            self.move_branch(pose, i, turn);
            if let Some(foot) = adjusted_foot {
                // Shortening the kick lowers the ankle. Limit toe-down pitch
                // by the air left beneath the sole, without moving the knee.
                let rest = self.bones[foot].head;
                let ankle = pose[foot].transform_point3(rest);
                let forward = pose[foot].transform_vector3(Vec3::Z);
                let toe_reach = 2.2 * rest.y.max(0.06);
                let limit = ((ankle.y - rest.y - 0.025) / toe_reach)
                    .clamp(0., 1.)
                    .asin();
                let correction = (-forward.y.clamp(-1., 1.).asin() - limit)
                    .clamp(0., rotation.to_scaled_axis().length());
                if correction > 0. {
                    let axis = forward.cross(Vec3::Y).normalize_or(-Vec3::X);
                    let rotation = Quat::from_axis_angle(axis, correction);
                    self.move_branch(
                        pose,
                        foot,
                        Mat4::from_rotation_translation(rotation, ankle - rotation * ankle),
                    );
                }
            }
        }
    }

    // Ordered skeletons include fingers and toes below their limb.
    fn move_branch(&self, pose: &mut [Mat4], root: usize, turn: Mat4) {
        for (j, m) in pose.iter_mut().enumerate().skip(root) {
            let mut k = j;
            while k > root {
                let Some(parent) = self.bones[k].parent else {
                    break;
                };
                k = parent;
            }
            if k == root {
                *m = turn * *m;
            }
        }
    }

    fn sample_unconstrained(&self, clip: &str, time: f32, wrap: bool) -> Vec<Mat4> {
        let bank = if self.kind == "full" && self.rest_pose.eq_ignore_ascii_case("T") {
            &self.motions.full_t_clips
        } else if self.kind == "full" {
            &self.motions.full_clips
        } else if self.rest_pose.eq_ignore_ascii_case("T") {
            &self.motions.t_clips
        } else {
            &self.motions.clips
        };
        let Some(clip) = self
            .motions
            .external_clips
            .get(clip)
            .or_else(|| bank.get(clip))
        else {
            return self.bind_pose();
        };
        if clip.times.is_empty() || clip.rotations.len() != clip.times.len() {
            return self.bind_pose();
        }
        let duration = clip.duration.max(*clip.times.last().unwrap_or(&0.0));
        let sample_time = if wrap && clip.looped && duration > 0.0 {
            time.rem_euclid(duration)
        } else {
            time.clamp(0.0, duration)
        };
        let upper = clip
            .times
            .partition_point(|t| *t <= sample_time)
            .min(clip.times.len() - 1);
        let lower = upper.saturating_sub(1);
        let span = (clip.times[upper] - clip.times[lower]).max(f32::EPSILON);
        let blend = if upper == lower {
            0.0
        } else {
            (sample_time - clip.times[lower]) / span
        };
        let by_name: HashMap<&str, usize> = clip
            .bones
            .iter()
            .enumerate()
            .map(|(i, n)| (n.as_str(), i))
            .collect();
        let root_offset =
            interpolate_vec3(&clip.roots, lower, upper, blend) * self.root_motion_scale;
        let mut local_rotation = self.bind_local_rotation.clone();
        if matches!(clip.source.as_deref(), Some("ual" | "meshy")) {
            return self.pose_calibrated(
                clip,
                lower,
                upper,
                blend,
                root_offset,
                clip.source.as_deref().expect("checked source"),
            );
        }
        for (index, bone) in self.bones.iter().enumerate() {
            let Some(&channel) = animation_channel(&self.kind, &bone.name, clip.source.as_deref())
                .and_then(|name| by_name.get(name.as_str()))
            else {
                continue;
            };
            let a = clip.rotations[lower]
                .get(channel)
                .copied()
                .unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let b = clip.rotations[upper].get(channel).copied().unwrap_or(a);
            let delta = quat(a).slerp(quat(b), blend);
            local_rotation[index] = self.bind_local_rotation[index] * delta;
        }
        self.spread_arms(&mut local_rotation);
        self.skin_matrices(&local_rotation, root_offset)
    }

    pub fn skin_positions(
        &self,
        positions: &[[f32; 3]],
        joints: &[[u16; 4]],
        weights: &[[f32; 4]],
        matrices: &[Mat4],
    ) -> Vec<[f32; 3]> {
        let mut result = Vec::with_capacity(positions.len());
        self.skin_positions_into(positions, joints, weights, matrices, &mut result);
        result
    }

    pub(crate) fn skin_positions_into(
        &self,
        positions: &[[f32; 3]],
        joints: &[[u16; 4]],
        weights: &[[f32; 4]],
        matrices: &[Mat4],
        result: &mut Vec<[f32; 3]>,
    ) {
        result.clear();
        result.extend(positions.iter().enumerate().map(|(vertex, position)| {
            let joints = joints.get(vertex).copied().unwrap_or([0; 4]);
            let weights = weights.get(vertex).copied().unwrap_or([1.0, 0.0, 0.0, 0.0]);
            let mut output = Vec3::ZERO;
            for (joint, weight) in joints.into_iter().zip(weights) {
                // Rigid attachments and sparse blends pad unused slots with zero.
                if weight != 0.0 && let Some(matrix) = matrices.get(joint as usize) {
                    output += matrix.transform_point3(Vec3::from(*position)) * weight;
                }
            }
            output.to_array()
        }));
    }

    fn bind_pose(&self) -> Vec<Mat4> {
        self.bind_world
            .iter()
            .zip(&self.inverse_bind)
            .map(|(world, inverse)| *world * *inverse)
            .collect()
    }
    fn rigid_joint_index(&self, requested: &str) -> Option<usize> {
        let aliases: &[&str] = match requested {
            "Head" | "head" => &["Head", "head"],
            "Hips" => &["Hips", "spine05", "root"],
            "WeaponR" => &["WeaponR"],
            "RightHand" | "wrist.R" => &["RightHand", "wrist.R"],
            "LeftHand" | "wrist.L" => &["LeftHand", "wrist.L"],
            "LeftForeArm" => &["LeftForeArm", "lowerarm02.L", "lowerarm01.L"],
            "Spine2" | "chest" | "Chest" | "spine02" => {
                &["Spine2", "spine02", "spine03", "spine04"]
            }
            "Spine" | "spine04" => &["Spine", "spine04", "spine03", "spine02"],
            other => &[other],
        };
        aliases
            .iter()
            .find_map(|name| self.bones.iter().position(|bone| bone.name == *name))
    }
    fn skin_matrices(&self, rotations: &[Quat], root_offset: Vec3) -> Vec<Mat4> {
        self.skin_matrices_with_offsets(rotations, &self.bind_local_offset, root_offset)
    }
    fn skin_matrices_with_offsets(
        &self,
        rotations: &[Quat],
        offsets: &[Vec3],
        root_offset: Vec3,
    ) -> Vec<Mat4> {
        let mut world = vec![Mat4::IDENTITY; self.bones.len()];
        for (index, bone) in self.bones.iter().enumerate() {
            let local = Mat4::from_rotation_translation(rotations[index], offsets[index]);
            world[index] = bone
                .parent
                .map(|parent| world[parent] * local)
                .unwrap_or_else(|| Mat4::from_translation(root_offset) * local);
        }
        world
            .into_iter()
            .zip(&self.inverse_bind)
            .map(|(world, inverse)| world * *inverse)
            .collect()
    }

    /// Transfers a source armature's world-space rest-relative rotation onto the canonical
    /// T-pose reference, then resolves it back into this rig's A/T local
    /// frames. This is the calibration step that prevents axis-flipped limbs.
    fn pose_calibrated(
        &self,
        clip: &MotionClip,
        lower: usize,
        upper: usize,
        blend: f32,
        root_offset: Vec3,
        source_kind: &str,
    ) -> Vec<Mat4> {
        if clip.parents.len() != clip.bones.len() || clip.bind_rotations.len() != clip.bones.len() {
            return self.bind_pose();
        }
        let mut source_local = Vec::with_capacity(clip.bones.len());
        for i in 0..clip.bones.len() {
            let a = clip.rotations[lower]
                .get(i)
                .copied()
                .unwrap_or([0., 0., 0., 1.]);
            let b = clip.rotations[upper].get(i).copied().unwrap_or(a);
            source_local.push(quat(clip.bind_rotations[i]) * quat(a).slerp(quat(b), blend));
        }
        let source_rest: Vec<_> = clip.bind_rotations.iter().copied().map(quat).collect();
        let source_world = world_rotations(&source_local, &clip.parents);
        let source_rest_world = world_rotations(&source_rest, &clip.parents);
        let by_name: HashMap<&str, usize> = clip
            .bones
            .iter()
            .enumerate()
            .map(|(i, n)| (n.as_str(), i))
            .collect();
        let mut offsets = self.bind_local_offset.clone();
        // A target bone with no UAL counterpart must follow its calibrated
        // parent with its own bind-local frame (eyes, breast secondary bones,
        // twist/end bones). Leaving it in bind *world* space counter-rotates
        // it whenever an ancestor moves.
        let mut desired = vec![Quat::IDENTITY; self.bones.len()];
        for i in 0..self.bones.len() {
            let inherited = self.bones[i]
                .parent
                .map(|p| desired[p] * self.bind_local_rotation[i])
                .unwrap_or(self.bind_local_rotation[i]);
            desired[i] = inherited;
            if let Some(source) =
                animation_channel(&self.kind, &self.bones[i].name, Some(source_kind))
                    .and_then(|n| by_name.get(n.as_str()).copied())
            {
                let delta = source_world[source] * source_rest_world[source].inverse();
                // UAL's clips are authored against its T-pose reference,
                // whereas Meshy's service skeleton is already in the A-pose
                // expected by the selected Ara rig. Applying Meshy deltas to
                // the T reference raises its arms before any animation key.
                let reference = if source_kind == "meshy" {
                    Quat::from_mat4(&self.bind_world[i])
                } else {
                    self.animation_reference_world[i]
                };
                desired[i] = (delta * reference).normalize();
                if clip.translations.len() == clip.times.len()
                    && clip.bind_translations.len() == clip.bones.len()
                {
                    // Translate only the channel's local deviation. Full
                    // source world-position deltas already include every
                    // ancestor's rotational sweep and would be added again
                    // by target hierarchy evaluation.
                    let a = Vec3::from(
                        *clip.translations[lower]
                            .get(source)
                            .unwrap_or(&clip.bind_translations[source]),
                    );
                    let b = Vec3::from(
                        *clip.translations[upper]
                            .get(source)
                            .unwrap_or(&clip.bind_translations[source]),
                    );
                    let source_parent = clip.parents[source]
                        .map(|p| source_world[p])
                        .unwrap_or(Quat::IDENTITY);
                    let world_delta = source_parent
                        * (a.lerp(b, blend) - Vec3::from(clip.bind_translations[source]))
                        * self.root_motion_scale;
                    let local_delta = self.bones[i]
                        .parent
                        .map(|p| desired[p].inverse() * world_delta)
                        .unwrap_or(world_delta);
                    offsets[i] += local_delta;
                }
            }
        }
        let mut locals = desired
            .iter()
            .enumerate()
            .map(|(i, &world)| {
                self.bones[i]
                    .parent
                    .map(|p| desired[p].inverse() * world)
                    .unwrap_or(world)
            })
            .collect::<Vec<_>>();
        self.spread_arms(&mut locals);
        self.skin_matrices_with_offsets(&locals, &offsets, root_offset)
    }
}

/// Share of the shoulder spread also applied at each elbow.
const FOREARM_SPREAD: f32 = 0.6;

/// How far (radians) the torso and hips reach outside a hanging arm: the largest
/// angle, seen from the shoulder joint, of any non-arm body vertex between upper
/// chest and hand height. Comparing it for a reshaped and the realistic body gives
/// the extra abduction the clips need to keep the arms clear (`set_arm_spread`).
pub fn arm_clearance(lib: &NativeLibrary, coords: &[[f32; 3]]) -> Result<f32, String> {
    let joints = lib.base.meta["joints"]
        .as_object()
        .ok_or("base metadata has no joints map")?;
    let joint = |name: &str| -> Result<Vec3, String> {
        let ids = joints
            .get(name)
            .and_then(Value::as_array)
            .filter(|ids| !ids.is_empty())
            .ok_or_else(|| format!("joint {name:?} is missing"))?;
        let mut p = Vec3::ZERO;
        for id in ids {
            let v = id.as_u64().ok_or("joint has a non-index")? as usize;
            p += Vec3::from(*coords.get(v).ok_or("joint index out of range")?);
        }
        Ok(p / ids.len() as f32)
    };
    let source = source_bones(&lib.base.meta)?;
    let arm = |name: &str| {
        let stem = name.split('.').next().unwrap_or("");
        [
            "clavicle",
            "shoulder",
            "upperarm",
            "lowerarm",
            "wrist",
            "metacarpal",
            "finger",
        ]
        .iter()
        .any(|p| stem.starts_with(p))
    };
    let offsets = array(&lib.base, "wOff")?.u32()?;
    let bones = array(&lib.base, "wBone")?.u8()?;
    let values = array(&lib.base, "wVal")?.f32()?;
    let surface: std::collections::BTreeSet<u32> = array(&lib.base, "faceVerts")?
        .u32()?
        .iter()
        .copied()
        .collect();
    let mut widest = f32::MIN;
    for side in ["L", "R"] {
        let shoulder = joint(&format!("upperarm01.{side}____head"))?;
        let length = shoulder.distance(joint(&format!("wrist.{side}____head"))?);
        for &v in &surface {
            let v = v as usize;
            let Some(&p) = coords.get(v) else { continue };
            let (from, to) = (offsets[v] as usize, offsets[v + 1] as usize);
            let arm_weight: f32 = (from..to)
                .filter(|&k| source.get(bones[k] as usize).is_some_and(|b| arm(&b.name)))
                .map(|k| values[k])
                .sum();
            if arm_weight > 0.05 || p[0] * shoulder.x <= 0. {
                continue;
            }
            let down = shoulder.y - p[1];
            if down < 0.25 * length || down > length {
                continue;
            }
            widest = widest.max((p[0].abs() - shoulder.x.abs()).atan2(down));
        }
    }
    Ok(if widest == f32::MIN { 0. } else { widest })
}

fn world_rotations(local: &[Quat], parents: &[Option<usize>]) -> Vec<Quat> {
    let mut world = vec![Quat::IDENTITY; local.len()];
    let mut done = vec![false; local.len()];
    for _ in 0..local.len() {
        for i in 0..local.len() {
            if done[i] {
                continue;
            }
            if let Some(p) = parents[i] {
                if p >= local.len() || !done[p] {
                    continue;
                }
                world[i] = world[p] * local[i];
            } else {
                world[i] = local[i];
            }
            done[i] = true;
        }
    }
    world
}

impl MotionBank {
    /// Decoding all game/full × A/T banks is substantial, so native rebuilds
    /// share one immutable bank per asset root.  Rigs only clone the Arc.
    fn load(root: &std::path::Path) -> Result<Arc<Self>, String> {
        let cache = MOTION_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(bank) = cache.lock().unwrap().get(root).cloned() {
            return Ok(bank);
        }
        let bank = Arc::new(Self::load_uncached(root)?);
        cache
            .lock()
            .unwrap()
            .insert(root.to_path_buf(), bank.clone());
        Ok(bank)
    }

    fn load_uncached(root: &std::path::Path) -> Result<Self, String> {
        let plain = root.join("motion.json");
        let compressed = root.join("motion.json.gz");
        let bytes = if plain.exists() {
            fs::read(plain).map_err(|e| format!("motion.json: {e}"))?
        } else if compressed.exists() {
            let mut d = flate2::read::GzDecoder::new(
                fs::File::open(compressed).map_err(|e| format!("motion.json.gz: {e}"))?,
            );
            let mut b = Vec::new();
            d.by_ref()
                // Four canonical banks (game/full × A/T) share this file.
                .take(512 * 1024 * 1024 + 1)
                .read_to_end(&mut b)
                .map_err(|e| format!("motion.json.gz: {e}"))?;
            b
        } else {
            return Err("native motion library is missing motion.json(.gz)".into());
        };
        if bytes.len() > 512 * 1024 * 1024 {
            return Err("motion data exceeds decompression limit".into());
        }
        let file: MotionFile =
            serde_json::from_slice(&bytes).map_err(|e| format!("native motion data: {e}"))?;
        Ok(Self {
            clips: file
                .clips
                .into_iter()
                .map(|(name, clip)| (name, clip.into()))
                .collect(),
            t_clips: file
                .t_clips
                .into_iter()
                .map(|(name, clip)| (name, clip.into()))
                .collect(),
            full_clips: file
                .full_clips
                .into_iter()
                .map(|(name, clip)| (name, clip.into()))
                .collect(),
            full_t_clips: file
                .full_t_clips
                .into_iter()
                .map(|(name, clip)| (name, clip.into()))
                .collect(),
            external_clips: load_external_clips(root)?,
        })
    }
}

fn bind_matrices(bones: &[NativeBone]) -> (Vec<Mat4>, Vec<Mat4>, Vec<Quat>, Vec<Vec3>) {
    let mut world = Vec::with_capacity(bones.len());
    let mut local_rot = Vec::with_capacity(bones.len());
    let mut local_offset = Vec::with_capacity(bones.len());
    for bone in bones {
        let (rotation, offset) = if let Some(parent) = bone.parent {
            (
                bones[parent].rotation.inverse() * bone.rotation,
                bones[parent].rotation.inverse() * (bone.head - bones[parent].head),
            )
        } else {
            (bone.rotation, bone.head)
        };
        local_rot.push(rotation);
        local_offset.push(offset);
        world.push(
            bone.parent
                .map(|p| world[p] * Mat4::from_rotation_translation(rotation, offset))
                .unwrap_or_else(|| Mat4::from_rotation_translation(rotation, offset)),
        );
    }
    let inverse = world.iter().map(|m| m.inverse()).collect();
    (world, inverse, local_rot, local_offset)
}

/// Mirrors Ara's A-pose to T-pose conversion. Each transform is world-space
/// and includes rotations accumulated from its ancestors, which is why skinning
/// a garment with the same transforms keeps it attached to the body.
fn apply_t_pose(bones: &mut [NativeBone]) -> Vec<Mat4> {
    let mut transforms = vec![Mat4::IDENTITY; bones.len()];
    for index in 0..bones.len() {
        let inherited = bones[index]
            .parent
            .map(|parent| transforms[parent])
            .unwrap_or(Mat4::IDENTITY);
        let side = t_pose_side(&bones[index].name);
        let transform = if side == 0.0 {
            inherited
        } else {
            let head = inherited.transform_point3(bones[index].head);
            let direction = inherited
                .transform_vector3(bones[index].tail - bones[index].head)
                .normalize_or_zero();
            let turn = Quat::from_rotation_arc(direction, Vec3::X * side);
            Mat4::from_translation(head)
                * Mat4::from_quat(turn)
                * Mat4::from_translation(-head)
                * inherited
        };
        transforms[index] = transform;
    }
    for (bone, transform) in bones.iter_mut().zip(&transforms) {
        bone.head = transform.transform_point3(bone.head);
        bone.tail = transform.transform_point3(bone.tail);
        bone.rotation = bone_frame(bone.tail - bone.head);
    }
    transforms
}

fn t_pose_side(name: &str) -> f32 {
    if matches!(name, "LeftArm" | "LeftForeArm" | "LeftHand")
        || matches!(
            name,
            "upperarm01.L" | "upperarm02.L" | "lowerarm01.L" | "lowerarm02.L" | "wrist.L"
        )
    {
        1.0
    } else if matches!(name, "RightArm" | "RightForeArm" | "RightHand")
        || matches!(
            name,
            "upperarm01.R" | "upperarm02.R" | "lowerarm01.R" | "lowerarm02.R" | "wrist.R"
        )
    {
        -1.0
    } else {
        0.0
    }
}

/// Each bank uses its skeleton's native channel names: Mixamo-style for game
/// rigs and MakeHuman names for full rigs.
fn animation_channel(_kind: &str, name: &str, source: Option<&str>) -> Option<String> {
    if source == Some("meshy") {
        return meshy_animation_channel(name);
    }
    if source != Some("ual") {
        return Some(name.into());
    }
    let left_side = name.starts_with("Left") || name.ends_with(".L");
    // Full MakeHuman finger chains map one-for-one; collapsing every segment
    // to UAL's first phalanx applies that rotation three times.
    if let Some(rest) = name.strip_prefix("finger") {
        let bytes = rest.as_bytes();
        if bytes.len() >= 3
            && bytes[1] == b'-'
            && (b'1'..=b'5').contains(&bytes[0])
            && (b'1'..=b'3').contains(&bytes[2])
        {
            let digit = match bytes[0] {
                b'1' => "thumb",
                b'2' => "index",
                b'3' => "middle",
                b'4' => "ring",
                _ => "pinky",
            };
            let side = if name.ends_with(".L") { "l" } else { "r" };
            return Some(format!("{digit}_0{}_{}", bytes[2] as char, side));
        }
    }
    if (name.starts_with("LeftHand") || name.starts_with("RightHand"))
        && ["Thumb", "Index", "Middle", "Ring", "Pinky"]
            .iter()
            .any(|part| name.contains(part))
    {
        let (digit, index) = if name.contains("Thumb") {
            ("thumb", 1)
        } else if name.contains("Index") {
            ("index", 1)
        } else if name.contains("Middle") {
            ("middle", 1)
        } else if name.contains("Ring") {
            ("ring", 1)
        } else if name.contains("Pinky") {
            ("pinky", 1)
        } else {
            return None;
        };
        let suffix = name
            .chars()
            .last()
            .and_then(|x| x.to_digit(10))
            .unwrap_or(index)
            .min(3);
        return Some(format!(
            "{digit}_0{}_{}",
            suffix,
            if left_side { "l" } else { "r" }
        ));
    }
    let mapped = match name {
        "Hips" | "spine05" => "pelvis",
        "root" => "root",
        "Spine" | "spine04" => "spine_01",
        "Spine1" | "spine03" => "spine_02",
        "Spine2" | "spine02" => "spine_03",
        "Neck" | "neck01" => "neck_01",
        "Head" | "head" => "Head",
        "LeftShoulder" | "clavicle.L" => "clavicle_l",
        "RightShoulder" | "clavicle.R" => "clavicle_r",
        "LeftArm" | "upperarm01.L" => "upperarm_l",
        "RightArm" | "upperarm01.R" => "upperarm_r",
        "LeftForeArm" | "lowerarm01.L" => "lowerarm_l",
        "RightForeArm" | "lowerarm01.R" => "lowerarm_r",
        "LeftHand" | "wrist.L" => "hand_l",
        "RightHand" | "wrist.R" => "hand_r",
        "LeftUpLeg" | "upperleg01.L" => "thigh_l",
        "RightUpLeg" | "upperleg01.R" => "thigh_r",
        "LeftLeg" | "lowerleg01.L" => "calf_l",
        "RightLeg" | "lowerleg01.R" => "calf_r",
        "LeftFoot" | "foot.L" => "foot_l",
        "RightFoot" | "foot.R" => "foot_r",
        "LeftToeBase" | "toe1-1.L" | "toe2-1.L" | "toe3-1.L" => "ball_l",
        "RightToeBase" | "toe1-1.R" | "toe2-1.R" | "toe3-1.R" => "ball_r",
        _ => return None,
    };
    Some(mapped.into())
}

/// Meshy's service rig intentionally has no finger chains. Finger targets use
/// the hand's single calibrated transform so they move with the source hand
/// once, rather than attempting to invent phalanx channels.
fn meshy_animation_channel(name: &str) -> Option<String> {
    if name.starts_with("finger") {
        return Some(
            if name.ends_with(".R") {
                "RightHand"
            } else {
                "LeftHand"
            }
            .into(),
        );
    }
    if name.starts_with("LeftHand") && name != "LeftHand" {
        return Some("LeftHand".into());
    }
    if name.starts_with("RightHand") && name != "RightHand" {
        return Some("RightHand".into());
    }
    let mapped = match name {
        "Hips" | "spine05" => "Hips",
        "Spine" | "spine04" => "Spine02",
        "Spine1" | "spine03" => "Spine01",
        "Spine2" | "spine02" => "Spine",
        "Neck" | "neck01" => "neck",
        "Head" | "head" => "Head",
        "LeftShoulder" | "clavicle.L" => "LeftShoulder",
        "RightShoulder" | "clavicle.R" => "RightShoulder",
        "LeftArm" | "upperarm01.L" => "LeftArm",
        "RightArm" | "upperarm01.R" => "RightArm",
        "LeftForeArm" | "lowerarm01.L" => "LeftForeArm",
        "RightForeArm" | "lowerarm01.R" => "RightForeArm",
        "LeftHand" | "wrist.L" => "LeftHand",
        "RightHand" | "wrist.R" => "RightHand",
        "LeftUpLeg" | "upperleg01.L" => "LeftUpLeg",
        "RightUpLeg" | "upperleg01.R" => "RightUpLeg",
        "LeftLeg" | "lowerleg01.L" => "LeftLeg",
        "RightLeg" | "lowerleg01.R" => "RightLeg",
        "LeftFoot" | "foot.L" => "LeftFoot",
        "RightFoot" | "foot.R" => "RightFoot",
        "LeftToeBase" | "toe1-1.L" => "LeftToeBase",
        "RightToeBase" | "toe1-1.R" => "RightToeBase",
        _ => return None,
    };
    Some(mapped.into())
}

fn load_external_clips(root: &std::path::Path) -> Result<BTreeMap<String, MotionClip>, String> {
    let path = root.join("animation_libraries.motion.json.gz");
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    let mut b = Vec::new();
    flate2::read::GzDecoder::new(
        fs::File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?,
    )
    .take(512 * 1024 * 1024 + 1)
    .read_to_end(&mut b)
    .map_err(|e| e.to_string())?;
    if b.len() > 512 * 1024 * 1024 {
        return Err("external animation data exceeds decompression limit".into());
    }
    let f: MotionFile =
        serde_json::from_slice(&b).map_err(|e| format!("external animation data: {e}"))?;
    Ok(f.clips.into_iter().map(|(n, c)| (n, c.into())).collect())
}

fn base_skin(
    lib: &NativeLibrary,
    source: &[SourceBone],
    defs: &[BoneDef],
) -> Result<(Vec<[u16; 4]>, Vec<[f32; 4]>), String> {
    let offsets = array(&lib.base, "wOff")?.u32()?;
    let source_bones = array(&lib.base, "wBone")?.u8()?;
    let values = array(&lib.base, "wVal")?.f32()?;
    if offsets.is_empty()
        || offsets.last().copied().unwrap() as usize != source_bones.len()
        || source_bones.len() != values.len()
    {
        return Err("base skin arrays have inconsistent lengths".into());
    }
    let target: HashMap<&str, usize> = defs
        .iter()
        .enumerate()
        .flat_map(|(i, d)| d.mh.iter().map(move |name| (name.as_str(), i)))
        .collect();
    let source_by_name: HashMap<&str, &SourceBone> = source
        .iter()
        .map(|bone| (bone.name.as_str(), bone))
        .collect();
    let mut mapped = Vec::with_capacity(source.len());
    for bone in source {
        let mut name = Some(bone.name.as_str());
        let mut index = 0;
        while let Some(current) = name {
            if let Some(&target) = target.get(current) {
                index = target;
                break;
            }
            name = source_by_name
                .get(current)
                .and_then(|bone| bone.parent.as_deref());
        }
        mapped.push(index as u16);
    }
    let mut joints = Vec::with_capacity(offsets.len() - 1);
    let mut weights = Vec::with_capacity(offsets.len() - 1);
    for vertex in 0..offsets.len() - 1 {
        let mut all = HashMap::new();
        for entry in offsets[vertex] as usize..offsets[vertex + 1] as usize {
            let source = *source_bones
                .get(entry)
                .ok_or("base skin index out of bounds")? as usize;
            *all.entry(*mapped.get(source).ok_or("base skin bone out of bounds")?)
                .or_insert(0.0) += values[entry];
        }
        let (j, w) = top_four(all);
        joints.push(j);
        weights.push(w);
    }
    Ok((joints, weights))
}

/// Repositions each visible toe pivot onto the Foot/ToeBase skin boundary.
/// Cartoon hm08 offsets move that boundary without updating the old helper
/// landmark, whereas UAL's `ball_*` channels rotate about this target pivot.
fn refit_toe_pivots(
    lib: &NativeLibrary,
    coords: &[[f32; 3]],
    floor: f32,
    bones: &mut [NativeBone],
    joints: &[[u16; 4]],
    weights: &[[f32; 4]],
    strength: f32,
) -> Result<(), String> {
    let faces = array(&lib.base, "faceVerts")?.u32()?;
    if faces.len() % 4 != 0 {
        return Err("base face topology is not quad-aligned".into());
    }
    let index = |names: &[&str], bones: &[NativeBone]| {
        bones
            .iter()
            .position(|bone| names.contains(&bone.name.as_str()))
    };
    for (foot_names, toe_names) in [
        (
            &["LeftFoot", "foot.L"][..],
            &["LeftToeBase", "toe1-1.L"][..],
        ),
        (
            &["RightFoot", "foot.R"][..],
            &["RightToeBase", "toe1-1.R"][..],
        ),
    ] {
        let (Some(foot), Some(toe)) = (index(foot_names, bones), index(toe_names, bones)) else {
            continue;
        };
        let mut sum = Vec3::ZERO;
        let mut count = 0_u32;
        for face in faces.chunks_exact(4) {
            for edge in face
                .iter()
                .copied()
                .zip(face.iter().copied().cycle().skip(1))
                .take(4)
            {
                let (a, b) = (edge.0 as usize, edge.1 as usize);
                if a >= coords.len() || b >= coords.len() || a >= joints.len() || b >= joints.len()
                {
                    continue;
                }
                let af = skin_weight(joints[a], weights[a], foot as u16);
                let at = skin_weight(joints[a], weights[a], toe as u16);
                let bf = skin_weight(joints[b], weights[b], foot as u16);
                let bt = skin_weight(joints[b], weights[b], toe as u16);
                if (af > 0.5 && bt > 0.5) || (bf > 0.5 && at > 0.5) {
                    sum += (Vec3::from(coords[a]) + Vec3::from(coords[b])) * 0.05
                        - Vec3::Y * (floor * 0.1);
                    count += 1;
                }
            }
        }
        if count > 0 {
            let pivot = bones[toe].head.lerp(sum / count as f32, strength);
            if pivot.is_finite() && pivot.distance(bones[toe].tail) > 0.015 {
                bones[foot].tail = pivot;
                bones[toe].head = pivot;
                let direction = bones[toe].tail - pivot;
                if direction.length_squared() > 1e-10 {
                    bones[toe].rotation = bone_frame(direction);
                }
                let direction = pivot - bones[foot].head;
                if direction.length_squared() > 1e-10 {
                    bones[foot].rotation = bone_frame(direction);
                }
            }
        }
    }
    Ok(())
}

fn skin_weight(joints: [u16; 4], weights: [f32; 4], wanted: u16) -> f32 {
    joints
        .into_iter()
        .zip(weights)
        .filter_map(|(joint, weight)| (joint == wanted).then_some(weight))
        .sum()
}

fn array<'a>(pack: &'a crate::native_assets::Pack, name: &str) -> Result<&'a Array, String> {
    pack.arrays
        .get(name)
        .ok_or_else(|| format!("base pack missing {name}"))
}

const MAX_SMOOTH_SKIN_VERTICES: usize = 100_000;
const MAX_SMOOTH_SKIN_INDICES: usize = 1_200_000;
const SKIN_WEIGHT_SMOOTH_BLEND: f32 = 0.35;

fn skin_weight_smoothing_iterations(part: &NativePart) -> Result<u8, &'static str> {
    let Some(value) = part.material.get("fitSkinWeightSmoothingIterations") else {
        return Ok(0);
    };
    let iterations = value
        .as_u64()
        .ok_or("fitSkinWeightSmoothingIterations must be an integer within 0..=8")?;
    if iterations > 8 {
        return Err("fitSkinWeightSmoothingIterations must be an integer within 0..=8");
    }
    Ok(iterations as u8)
}

const MAX_REPAIR_SKIN_VERTICES: usize = 4_096;
const REPAIR_SKIN_ITERATIONS: usize = 64;

/// Parses an explicit, bounded list of vertices whose transferred skin weights
/// are known to be wrong. Exact-position aliases are repaired together.
fn skin_weight_repair_vertices(part: &NativePart) -> Result<Vec<usize>, &'static str> {
    let Some(value) = part.material.get("fitSkinWeightRepairVertices") else {
        return Ok(Vec::new());
    };
    if skin_weight_smoothing_iterations(part)? != 0 {
        return Err(
            "fitSkinWeightRepairVertices cannot be combined with fitSkinWeightSmoothingIterations",
        );
    }
    let values = value
        .as_array()
        .ok_or("fitSkinWeightRepairVertices must be an array of vertex indices")?;
    if values.len() > MAX_REPAIR_SKIN_VERTICES {
        return Err("fitSkinWeightRepairVertices exceeds 4096 vertices");
    }
    let mut vertices = BTreeSet::new();
    for value in values {
        let vertex = value
            .as_u64()
            .ok_or("fitSkinWeightRepairVertices must contain integer vertex indices")?;
        let vertex = usize::try_from(vertex)
            .map_err(|_| "fitSkinWeightRepairVertices contains an out-of-range vertex index")?;
        if vertex >= part.positions.len() {
            return Err("fitSkinWeightRepairVertices contains an out-of-range vertex index");
        }
        if !vertices.insert(vertex) {
            return Err("fitSkinWeightRepairVertices contains duplicate vertex indices");
        }
    }
    Ok(vertices.into_iter().collect())
}

fn skin_weight_groups(
    positions: &[[f32; 3]],
    indices: &[u32],
) -> Result<(Vec<usize>, Vec<Vec<usize>>, Vec<BTreeSet<usize>>), &'static str> {
    if positions.is_empty()
        || positions.len() > MAX_SMOOTH_SKIN_VERTICES
        || indices.len() > MAX_SMOOTH_SKIN_INDICES
        || indices.len() % 3 != 0
        || indices
            .iter()
            .any(|&index| index as usize >= positions.len())
        || positions
            .iter()
            .any(|position| position.iter().any(|value| !value.is_finite()))
    {
        return Err("invalid skin-weight repair topology");
    }
    let key =
        |position: [f32; 3]| position.map(|value| if value == 0. { 0 } else { value.to_bits() });
    let mut group_by_position = BTreeMap::<[u32; 3], usize>::new();
    let mut vertex_groups = Vec::with_capacity(positions.len());
    let mut group_vertices = Vec::<Vec<usize>>::new();
    for (vertex, &position) in positions.iter().enumerate() {
        let next = group_vertices.len();
        let group = *group_by_position.entry(key(position)).or_insert_with(|| {
            group_vertices.push(Vec::new());
            next
        });
        group_vertices[group].push(vertex);
        vertex_groups.push(group);
    }
    let mut neighbours = vec![BTreeSet::<usize>::new(); group_vertices.len()];
    for triangle in indices.chunks_exact(3) {
        let groups = [
            vertex_groups[triangle[0] as usize],
            vertex_groups[triangle[1] as usize],
            vertex_groups[triangle[2] as usize],
        ];
        for (a, b) in [
            (groups[0], groups[1]),
            (groups[1], groups[2]),
            (groups[2], groups[0]),
        ] {
            if a != b {
                neighbours[a].insert(b);
                neighbours[b].insert(a);
            }
        }
    }
    Ok((vertex_groups, group_vertices, neighbours))
}

/// Harmonic inpainting for a deliberately marked bad skin-weight island. Only
/// marked groups are updated; all adjacent direct-transfer weights are fixed
/// Dirichlet boundary values.
fn repair_skin_weights(
    part: &NativePart,
    joints: &[[u16; 4]],
    weights: &[[f32; 4]],
    vertices: &[usize],
    bone_count: usize,
) -> Result<(Vec<[u16; 4]>, Vec<[f32; 4]>), &'static str> {
    let vertex_count = part.positions.len();
    if joints.len() != vertex_count || weights.len() != vertex_count {
        return Err("invalid skin-weight repair inputs");
    }
    let (topology_positions, topology_indices) = part
        .skin_weight_source_topology
        .as_deref()
        .map(|topology| (topology.positions.as_slice(), topology.indices.as_slice()))
        .unwrap_or((&part.positions, &part.indices));
    if topology_positions.len() != vertex_count
        || topology_positions
            .iter()
            .any(|position| position.iter().any(|value| !value.is_finite()))
    {
        return Err("invalid immutable skin-weight repair source positions");
    }
    let (vertex_groups, group_vertices, neighbours) =
        skin_weight_groups(topology_positions, topology_indices)?;
    let mut marked = vec![false; group_vertices.len()];
    for &vertex in vertices {
        let group = *vertex_groups
            .get(vertex)
            .ok_or("invalid skin-weight repair vertex")?;
        marked[group] = true;
    }
    // Every marked connected component must have an unmarked boundary.
    let mut visited = vec![false; marked.len()];
    for start in 0..marked.len() {
        if !marked[start] || visited[start] {
            continue;
        }
        let mut stack = vec![start];
        visited[start] = true;
        let mut has_boundary = false;
        while let Some(group) = stack.pop() {
            for &neighbour in &neighbours[group] {
                if marked[neighbour] {
                    if !visited[neighbour] {
                        visited[neighbour] = true;
                        stack.push(neighbour);
                    }
                } else {
                    has_boundary = true;
                }
            }
        }
        if !has_boundary {
            return Err("fitSkinWeightRepairVertices component has no unmarked boundary");
        }
    }
    let mut current = Vec::with_capacity(group_vertices.len());
    for group in &group_vertices {
        let mut accumulated = HashMap::<u16, f32>::new();
        for &vertex in group {
            for influence in 0..4 {
                let joint = joints[vertex][influence];
                let weight = weights[vertex][influence];
                if (joint as usize) < bone_count && weight.is_finite() && weight > 0. {
                    *accumulated.entry(joint).or_default() += weight;
                }
            }
        }
        current.push(top_four_stable(accumulated));
    }
    for _ in 0..REPAIR_SKIN_ITERATIONS {
        let mut next = current.clone();
        for (group, adjacent) in neighbours.iter().enumerate() {
            if !marked[group] || adjacent.is_empty() {
                continue;
            }
            let mut accumulated = HashMap::<u16, f32>::new();
            let scale = 1. / adjacent.len() as f32;
            for &neighbour in adjacent {
                for influence in 0..4 {
                    *accumulated
                        .entry(current[neighbour].0[influence])
                        .or_default() += current[neighbour].1[influence] * scale;
                }
            }
            next[group] = top_four_stable(accumulated);
        }
        current = next;
    }
    let mut output_joints = joints.to_vec();
    let mut output_weights = weights.to_vec();
    for (group, group_vertices) in group_vertices.iter().enumerate() {
        if marked[group] {
            for &vertex in group_vertices {
                output_joints[vertex] = current[group].0;
                output_weights[vertex] = current[group].1;
            }
        }
    }
    Ok((output_joints, output_weights))
}

/// Smooths transferred weights only across indexed mesh edges.  Equal source
/// positions are first welded into one group, so UV/seam aliases get an
/// identical result without changing a position, UV, index, or source ref.
fn smooth_skin_weights(
    part: &NativePart,
    joints: &[[u16; 4]],
    weights: &[[f32; 4]],
    iterations: u8,
    bone_count: usize,
) -> Result<(Vec<[u16; 4]>, Vec<[f32; 4]>), &'static str> {
    let vertex_count = part.positions.len();
    if vertex_count == 0
        || vertex_count > MAX_SMOOTH_SKIN_VERTICES
        || joints.len() != vertex_count
        || weights.len() != vertex_count
        || part.indices.len() > MAX_SMOOTH_SKIN_INDICES
        || part.indices.len() % 3 != 0
        || part
            .indices
            .iter()
            .any(|&index| index as usize >= vertex_count)
        || part
            .positions
            .iter()
            .any(|position| position.iter().any(|value| !value.is_finite()))
    {
        return Err("invalid skin-weight smoothing topology");
    }

    // Canonicalize signed zero so numerically identical authoring points weld.
    let key =
        |position: [f32; 3]| position.map(|value| if value == 0. { 0 } else { value.to_bits() });
    let mut group_by_position = BTreeMap::<[u32; 3], usize>::new();
    let mut vertex_groups = Vec::with_capacity(vertex_count);
    let mut group_vertices = Vec::<Vec<usize>>::new();
    for (vertex, &position) in part.positions.iter().enumerate() {
        let next = group_vertices.len();
        let group = *group_by_position.entry(key(position)).or_insert_with(|| {
            group_vertices.push(Vec::new());
            next
        });
        group_vertices[group].push(vertex);
        vertex_groups.push(group);
    }
    let mut neighbours = vec![BTreeSet::<usize>::new(); group_vertices.len()];
    for triangle in part.indices.chunks_exact(3) {
        let groups = [
            vertex_groups[triangle[0] as usize],
            vertex_groups[triangle[1] as usize],
            vertex_groups[triangle[2] as usize],
        ];
        for (a, b) in [
            (groups[0], groups[1]),
            (groups[1], groups[2]),
            (groups[2], groups[0]),
        ] {
            if a != b {
                neighbours[a].insert(b);
                neighbours[b].insert(a);
            }
        }
    }

    let mut current = Vec::with_capacity(group_vertices.len());
    for vertices in &group_vertices {
        let mut accumulated = HashMap::<u16, f32>::new();
        for &vertex in vertices {
            for influence in 0..4 {
                let joint = joints[vertex][influence];
                let weight = weights[vertex][influence];
                if (joint as usize) < bone_count && weight.is_finite() && weight > 0. {
                    *accumulated.entry(joint).or_default() += weight;
                }
            }
        }
        current.push(top_four_stable(accumulated));
    }
    for _ in 0..iterations {
        let mut next = current.clone();
        for (group, adjacent) in neighbours.iter().enumerate() {
            if adjacent.is_empty() {
                continue;
            }
            let mut accumulated = HashMap::<u16, f32>::new();
            for influence in 0..4 {
                *accumulated.entry(current[group].0[influence]).or_default() +=
                    current[group].1[influence] * (1. - SKIN_WEIGHT_SMOOTH_BLEND);
            }
            let neighbour_scale = SKIN_WEIGHT_SMOOTH_BLEND / adjacent.len() as f32;
            for &neighbour in adjacent {
                for influence in 0..4 {
                    *accumulated
                        .entry(current[neighbour].0[influence])
                        .or_default() += current[neighbour].1[influence] * neighbour_scale;
                }
            }
            next[group] = top_four_stable(accumulated);
        }
        current = next;
    }
    let mut output_joints = vec![[0; 4]; vertex_count];
    let mut output_weights = vec![[0.; 4]; vertex_count];
    for (group, vertices) in group_vertices.iter().enumerate() {
        for &vertex in vertices {
            output_joints[vertex] = current[group].0;
            output_weights[vertex] = current[group].1;
        }
    }
    Ok((output_joints, output_weights))
}

fn top_four(weights: HashMap<u16, f32>) -> ([u16; 4], [f32; 4]) {
    let mut entries: Vec<_> = weights.into_iter().filter(|(_, w)| *w > 0.0).collect();
    // Preserve the pre-existing direct-transfer tie behaviour for UV copies
    // with identical anchors.
    entries.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    normalize_top_four(entries)
}

/// Names the deterministic selection used by the smoother.  This delegates to
/// the pre-existing direct-transfer ordering so opt-in metadata cannot alter
/// the default path.
fn top_four_stable(weights: HashMap<u16, f32>) -> ([u16; 4], [f32; 4]) {
    top_four(weights)
}

fn normalize_top_four(entries: Vec<(u16, f32)>) -> ([u16; 4], [f32; 4]) {
    let mut joints = [0; 4];
    let mut values = [0.0; 4];
    for (i, (joint, weight)) in entries.into_iter().take(4).enumerate() {
        joints[i] = joint;
        values[i] = weight;
    }
    let sum: f32 = values.iter().sum();
    if sum > 0.0 {
        for weight in &mut values {
            *weight /= sum;
        }
    } else {
        values[0] = 1.0;
    }
    (joints, values)
}
fn quat(v: [f32; 4]) -> Quat {
    Quat::from_xyzw(v[0], v[1], v[2], v[3]).normalize()
}

#[cfg(test)]
mod skin_weight_tests {
    use super::*;
    use serde_json::json;

    fn part(positions: Vec<[f32; 3]>, indices: Vec<u32>) -> NativePart {
        NativePart {
            name: "smoothing-test".into(),
            uvs: vec![[0.; 2]; positions.len()],
            refs: vec![[0; 3]; positions.len()],
            ref_weights: vec![[1., 0., 0.]; positions.len()],
            rigid_joint: None,
            skin_weight_source_topology: None,
            material: json!({"fitSkinWeightSmoothingIterations": 1}),
            positions,
            indices,
        }
    }

    fn weights(primary: &[u16]) -> (Vec<[u16; 4]>, Vec<[f32; 4]>) {
        (
            primary.iter().map(|&joint| [joint, 0, 0, 0]).collect(),
            vec![[1., 0., 0., 0.]; primary.len()],
        )
    }

    fn repair_part(positions: Vec<[f32; 3]>, indices: Vec<u32>, repaired: &[usize]) -> NativePart {
        NativePart {
            name: "repair-test".into(),
            uvs: vec![[0.; 2]; positions.len()],
            refs: vec![[0; 3]; positions.len()],
            ref_weights: vec![[1., 0., 0.]; positions.len()],
            rigid_joint: None,
            skin_weight_source_topology: None,
            material: json!({"fitSkinWeightRepairVertices": repaired}),
            positions,
            indices,
        }
    }

    #[test]
    fn equal_weight_cutoff_is_stable_across_map_orders() {
        for rotation in 0..6 {
            let mut weights = HashMap::new();
            for offset in 0..6 {
                weights.insert(((offset + rotation) % 6 + 1) as u16, 1.);
            }
            assert_eq!(top_four_stable(weights), ([1, 2, 3, 4], [0.25; 4]));
        }
    }

    #[test]
    fn weight_priority_precedes_joint_id() {
        let weights = [(1, 1.), (2, 1.), (3, 1.), (4, 1.), (9, 4.)]
            .into_iter()
            .collect();
        let (joints, weights) = top_four(weights);
        assert_eq!(joints, [9, 1, 2, 3]);
        assert_eq!(weights, [4. / 7., 1. / 7., 1. / 7., 1. / 7.]);
    }

    #[test]
    fn skin_weight_smoothing_is_opt_in_and_welds_seam_aliases() {
        let part = part(
            vec![[0., 0., 0.], [0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
            vec![0, 2, 3, 1, 3, 2],
        );
        let (joints, weights) = weights(&[1, 2, 1, 1]);
        let (smoothed_joints, smoothed_weights) =
            smooth_skin_weights(&part, &joints, &weights, 1, 3).unwrap();
        assert_eq!(smoothed_joints[0], smoothed_joints[1]);
        assert_eq!(smoothed_weights[0], smoothed_weights[1]);
        assert_eq!(
            skin_weight_smoothing_iterations(&NativePart {
                material: json!({}),
                ..part.clone()
            })
            .unwrap(),
            0
        );
    }

    #[test]
    fn skin_weight_smoothing_reduces_an_isolated_anomaly_without_crossing_components() {
        let part = part(
            vec![
                [0., 0., 0.],
                [1., 0., 0.],
                [0., 1., 0.],
                [10., 0., 0.],
                [11., 0., 0.],
                [10., 1., 0.],
            ],
            vec![0, 1, 2, 3, 4, 5],
        );
        let (joints, weights) = weights(&[1, 0, 0, 2, 2, 2]);
        let (smoothed_joints, smoothed_weights) =
            smooth_skin_weights(&part, &joints, &weights, 1, 3).unwrap();
        let anomaly_weight = smoothed_joints[0]
            .iter()
            .zip(smoothed_weights[0])
            .find_map(|(&joint, weight)| (joint == 1).then_some(weight))
            .unwrap_or(0.);
        assert!(anomaly_weight > 0. && anomaly_weight < 1.);
        assert_eq!(smoothed_joints[3], [2, 0, 0, 0]);
        assert_eq!(smoothed_weights[3], [1., 0., 0., 0.]);
    }

    #[test]
    fn skin_weight_smoothing_is_normalized_finite_and_deterministic_at_ties() {
        let part = part(
            vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
            vec![0, 1, 2],
        );
        let (joints, weights) = weights(&[4, 2, 3]);
        let first = smooth_skin_weights(&part, &joints, &weights, 1, 5).unwrap();
        let second = smooth_skin_weights(&part, &joints, &weights, 1, 5).unwrap();
        assert_eq!(first, second);
        for weight in first.1 {
            assert!(weight.iter().all(|value| value.is_finite() && *value >= 0.));
            assert!((weight.iter().sum::<f32>() - 1.).abs() < 1e-6);
        }
    }

    #[test]
    fn skin_weight_repair_harmonically_fixes_an_island_and_welds_aliases() {
        // Vertices 1 and 2 are coincident UV aliases in a wrong-joint island;
        // their unmarked ring carries joint 2 and remains fixed.
        let part = repair_part(
            vec![
                [0., 0., 0.],
                [1., 0., 0.],
                [1., 0., 0.],
                [2., 0., 0.],
                [0., 1., 0.],
                [1., 1., 0.],
                [2., 1., 0.],
            ],
            vec![0, 1, 4, 1, 5, 4, 1, 3, 5, 3, 6, 5, 1, 2, 5],
            &[1],
        );
        let (joints, weights) = weights(&[2, 9, 9, 2, 2, 2, 2]);
        let vertices = skin_weight_repair_vertices(&part).unwrap();
        let (repaired_joints, repaired_weights) =
            repair_skin_weights(&part, &joints, &weights, &vertices, 10).unwrap();
        assert_eq!(repaired_joints[1], [2, 0, 0, 0]);
        assert_eq!(repaired_weights[1], [1., 0., 0., 0.]);
        assert_eq!(repaired_joints[1], repaired_joints[2]);
        assert_eq!(repaired_weights[1], repaired_weights[2]);
        assert_eq!(repaired_joints[0], joints[0]);
        assert_eq!(repaired_weights[0], weights[0]);
    }

    #[test]
    fn skin_weight_repair_uses_immutable_source_welds_after_fitting() {
        // Fitting can split authored UV aliases and collapse unrelated vertices
        // in the live position stream. Repair must still weld the former while
        // leaving the latter fixed as a Dirichlet boundary.
        let source_positions = vec![
            [0., 0., 0.],
            [1., 0., 0.],
            [1., 0., 0.],
            [2., 0., 0.],
            [0., 1., 0.],
            [1., 1., 0.],
            [2., 1., 0.],
        ];
        let mut part = repair_part(
            vec![
                [0., 0., 0.],
                [1., -0.25, 0.],
                [1., 0.25, 0.],
                [1., -0.25, 0.],
                [0., 1., 0.],
                [1., 1., 0.],
                [2., 1., 0.],
            ],
            vec![0, 1, 4, 1, 5, 4, 1, 3, 5, 3, 6, 5, 1, 2, 5],
            &[1],
        );
        part.skin_weight_source_topology = Some(std::sync::Arc::new(SkinWeightSourceTopology {
            positions: source_positions,
            indices: vec![0, 1, 4, 1, 5, 4, 1, 3, 5, 3, 6, 5, 1, 2, 5],
        }));
        let (joints, weights) = weights(&[2, 9, 9, 7, 2, 2, 2]);
        let vertices = skin_weight_repair_vertices(&part).unwrap();
        let (repaired_joints, repaired_weights) =
            repair_skin_weights(&part, &joints, &weights, &vertices, 10).unwrap();

        assert_eq!(repaired_joints[1], repaired_joints[2]);
        assert_eq!(repaired_weights[1], repaired_weights[2]);
        assert_eq!(repaired_joints[3], joints[3]);
        assert_eq!(repaired_weights[3], weights[3]);
    }

    #[test]
    fn skin_weight_repair_rejects_invalid_immutable_source_positions() {
        let mut part = repair_part(
            vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
            vec![0, 1, 2],
            &[0],
        );
        part.skin_weight_source_topology = Some(std::sync::Arc::new(SkinWeightSourceTopology {
            positions: vec![[0., 0., 0.]],
            indices: vec![0, 0, 0],
        }));
        let (joints, weights) = weights(&[1, 2, 2]);
        let vertices = skin_weight_repair_vertices(&part).unwrap();
        assert!(repair_skin_weights(&part, &joints, &weights, &vertices, 3).is_err());
    }

    #[test]
    fn skin_weight_repair_uses_source_topology_after_runtime_triangle_culling() {
        let source_positions = vec![
            [0., 0., 0.],
            [1., 0., 0.],
            [1., 0., 0.],
            [2., 0., 0.],
            [0., 1., 0.],
            [1., 1., 0.],
            [2., 1., 0.],
        ];
        let source_indices = vec![0, 1, 4, 1, 5, 4, 1, 3, 5, 3, 6, 5, 1, 2, 5];
        let mut part = repair_part(source_positions.clone(), source_indices.clone(), &[1]);
        // Occlusion leaves a degenerate runtime fragment with no unmarked
        // source-group boundary. The saved authoring topology still has one.
        part.indices = vec![1, 2, 1];
        part.skin_weight_source_topology = Some(std::sync::Arc::new(SkinWeightSourceTopology {
            positions: source_positions,
            indices: source_indices,
        }));
        let (joints, weights) = weights(&[2, 9, 9, 2, 2, 2, 2]);
        let vertices = skin_weight_repair_vertices(&part).unwrap();
        let (repaired_joints, repaired_weights) =
            repair_skin_weights(&part, &joints, &weights, &vertices, 10).unwrap();
        assert_eq!(repaired_joints[1], [2, 0, 0, 0]);
        assert_eq!(repaired_weights[1], [1., 0., 0., 0.]);
        assert_eq!(repaired_joints[1], repaired_joints[2]);
    }

    #[test]
    fn skin_weight_repair_is_absent_by_default_and_rejects_closed_components() {
        let plain = repair_part(
            vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
            vec![0, 1, 2],
            &[],
        );
        assert!(skin_weight_repair_vertices(&plain).unwrap().is_empty());
        let closed = repair_part(
            vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
            vec![0, 1, 2],
            &[0, 1, 2],
        );
        let (joints, weights) = weights(&[1, 1, 1]);
        let vertices = skin_weight_repair_vertices(&closed).unwrap();
        assert!(repair_skin_weights(&closed, &joints, &weights, &vertices, 2).is_err());
    }
}
fn interpolate_vec3(values: &[[f32; 3]], a: usize, b: usize, t: f32) -> Vec3 {
    let a = Vec3::from(values.get(a).copied().unwrap_or([0.0; 3]));
    let b = Vec3::from(values.get(b).copied().unwrap_or(a.to_array()));
    a.lerp(b, t)
}
fn bone_frame(direction: Vec3) -> Quat {
    let y = direction.normalize_or_zero();
    let reference = if y.z.abs() > 0.85 { Vec3::Y } else { Vec3::Z };
    let x = y.cross(reference).normalize_or_zero();
    let z = x.cross(y);
    Quat::from_mat3(&bevy::math::Mat3::from_cols(x, y, z))
}

#[derive(Clone)]
struct SourceBone {
    name: String,
    parent: Option<String>,
    head: String,
    tail: String,
}
fn source_bones(meta: &Value) -> Result<Vec<SourceBone>, String> {
    meta.get("bones")
        .and_then(Value::as_array)
        .ok_or("base metadata has no bones")?
        .iter()
        .map(|v| {
            Ok(SourceBone {
                name: v
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or("bone name missing")?
                    .to_owned(),
                parent: v.get("parent").and_then(Value::as_str).map(str::to_owned),
                head: v
                    .get("head")
                    .and_then(Value::as_str)
                    .ok_or("bone head missing")?
                    .to_owned(),
                tail: v
                    .get("tail")
                    .and_then(Value::as_str)
                    .ok_or("bone tail missing")?
                    .to_owned(),
            })
        })
        .collect()
}
fn full_defs(source: &[SourceBone]) -> Vec<BoneDef> {
    let mut remaining: HashMap<_, _> = source.iter().map(|b| (b.name.as_str(), b)).collect();
    let mut out = Vec::new();
    while !remaining.is_empty() {
        let ready: Vec<_> = remaining
            .values()
            .filter(|b| {
                b.parent
                    .as_deref()
                    .is_none_or(|p| !remaining.contains_key(p))
            })
            .map(|b| b.name.clone())
            .collect();
        if ready.is_empty() {
            break;
        }
        for name in ready {
            let b = remaining.remove(name.as_str()).unwrap();
            out.push(BoneDef {
                name: b.name.clone(),
                parent: b.parent.clone(),
                head: b.head.clone(),
                tail: Some(b.tail.clone()),
                mh: vec![b.name.clone()],
            });
        }
    }
    out
}
fn game_defs(source: &[SourceBone], fingers: bool, face: bool) -> Vec<BoneDef> {
    let all: Vec<_> = source.iter().map(|b| b.name.as_str()).collect();
    let mut out = Vec::new();
    let mut add =
        |name: &str, parent: Option<&str>, head: String, tail: Option<String>, mh: Vec<String>| {
            out.push(BoneDef {
                name: name.into(),
                parent: parent.map(str::to_owned),
                head,
                tail,
                mh,
            });
        };
    let h = |n: &str| format!("{n}____head");
    let t = |n: &str| format!("{n}____tail");
    add(
        "Hips",
        None,
        h("spine05"),
        None,
        vec!["root", "pelvis.L", "pelvis.R", "spine05"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
    );
    add(
        "Spine",
        Some("Hips"),
        h("spine04"),
        None,
        vec!["spine04".into()],
    );
    add(
        "Spine1",
        Some("Spine"),
        h("spine03"),
        None,
        vec!["spine03".into()],
    );
    add(
        "Spine2",
        Some("Spine1"),
        h("spine02"),
        None,
        vec!["spine02", "spine01"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
    );
    // Keep breast influences separate from the chest so the native secondary
    // motion layer can move them without disturbing the spine skinning.
    for (side, label) in [("L", "Left"), ("R", "Right")] {
        add(
            &format!("{label}Breast"),
            Some("Spine2"),
            h(&format!("breast.{side}")),
            Some(t(&format!("breast.{side}"))),
            vec![format!("breast.{side}")],
        );
    }
    add(
        "Neck",
        Some("Spine2"),
        h("neck01"),
        None,
        vec!["neck01", "neck02", "neck03"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
    );
    add(
        "Head",
        Some("Neck"),
        h("head"),
        None,
        all.iter()
            .filter(|n| {
                n.starts_with("head")
                    || n.starts_with("special")
                    || n.starts_with("oris")
                    || n.starts_with("levator")
                    || n.starts_with("risorius")
                    || n.starts_with("orbicularis")
                    || n.starts_with("oculi")
                    || n.starts_with("temporalis")
            })
            .map(|n| (*n).to_owned())
            .collect(),
    );
    add("HeadTop_End", Some("Head"), t("head"), None, vec![]);
    if face {
        add(
            "Jaw",
            Some("Head"),
            h("jaw"),
            Some(t("jaw")),
            all.iter()
                .filter(|n| n.starts_with("jaw") || n.starts_with("tongue"))
                .map(|n| (*n).to_owned())
                .collect(),
        );
        for (s, side) in [("L", "Left"), ("R", "Right")] {
            add(
                &format!("{side}Eye"),
                Some("Head"),
                h(&format!("eye.{s}")),
                Some(t(&format!("eye.{s}"))),
                vec![format!("eye.{s}")],
            );
        }
    }
    for (s, side) in [("L", "Left"), ("R", "Right")] {
        add(
            &format!("{side}Shoulder"),
            Some("Spine2"),
            h(&format!("clavicle.{s}")),
            None,
            vec![format!("clavicle.{s}")],
        );
        add(
            &format!("{side}Arm"),
            Some(&format!("{side}Shoulder")),
            h(&format!("upperarm01.{s}")),
            None,
            vec![
                format!("shoulder01.{s}"),
                format!("upperarm01.{s}"),
                format!("upperarm02.{s}"),
            ],
        );
        add(
            &format!("{side}ForeArm"),
            Some(&format!("{side}Arm")),
            h(&format!("lowerarm01.{s}")),
            None,
            vec![format!("lowerarm01.{s}"), format!("lowerarm02.{s}")],
        );
        add(
            &format!("{side}Hand"),
            Some(&format!("{side}ForeArm")),
            h(&format!("wrist.{s}")),
            if fingers {
                None
            } else {
                Some(t(&format!("finger3-1.{s}")))
            },
            vec![format!("wrist.{s}")],
        );
        if fingers {
            for (f, i) in [
                ("Thumb", 1),
                ("Index", 2),
                ("Middle", 3),
                ("Ring", 4),
                ("Pinky", 5),
            ] {
                let mut parent = format!("{side}Hand");
                for k in 1..=3 {
                    let name = format!("{side}Hand{f}{k}");
                    add(
                        &name,
                        Some(&parent),
                        h(&format!("finger{i}-{k}.{s}")),
                        None,
                        vec![format!("finger{i}-{k}.{s}")],
                    );
                    parent = name;
                }
                add(
                    &format!("{side}Hand{f}4"),
                    Some(&parent),
                    t(&format!("finger{i}-3.{s}")),
                    None,
                    vec![],
                );
            }
        }
        add(
            &format!("{side}UpLeg"),
            Some("Hips"),
            h(&format!("upperleg01.{s}")),
            None,
            vec![format!("upperleg01.{s}"), format!("upperleg02.{s}")],
        );
        add(
            &format!("{side}Leg"),
            Some(&format!("{side}UpLeg")),
            h(&format!("lowerleg01.{s}")),
            None,
            vec![format!("lowerleg01.{s}"), format!("lowerleg02.{s}")],
        );
        add(
            &format!("{side}Foot"),
            Some(&format!("{side}Leg")),
            h(&format!("foot.{s}")),
            None,
            vec![format!("foot.{s}")],
        );
        add(
            &format!("{side}ToeBase"),
            Some(&format!("{side}Foot")),
            t(&format!("foot.{s}")),
            None,
            all.iter()
                .filter(|n| n.starts_with("toe") && n.ends_with(s))
                .map(|n| (*n).to_owned())
                .collect(),
        );
        add(
            &format!("{side}Toe_End"),
            Some(&format!("{side}ToeBase")),
            t(&format!("toe3-3.{s}")),
            None,
            vec![],
        );
    }
    out
}
fn string_param<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).or_else(|| {
        value
            .get("rig")
            .and_then(|r| r.get(key))
            .and_then(Value::as_str)
    })
}
fn bool_param(value: &Value, key: &str) -> Option<bool> {
    value.get(key).and_then(Value::as_bool).or_else(|| {
        value
            .get("rig")
            .and_then(|r| r.get(key))
            .and_then(Value::as_bool)
    })
}

#[cfg(test)]
mod ual_tests {
    use super::animation_channel;
    #[test]
    fn full_rig_does_not_apply_a_ual_segment_twice() {
        assert_eq!(
            animation_channel("full", "upperarm01.L", Some("ual")).as_deref(),
            Some("upperarm_l")
        );
        assert_eq!(animation_channel("full", "upperarm02.L", Some("ual")), None);
        assert_eq!(
            animation_channel("full", "finger2-1.R", Some("ual")).as_deref(),
            Some("index_01_r")
        );
        assert_eq!(
            animation_channel("full", "finger2-3.R", Some("ual")).as_deref(),
            Some("index_03_r")
        );
    }

    #[test]
    fn meshy_spine_order_and_missing_fingers_follow_the_service_hierarchy() {
        assert_eq!(
            animation_channel("game", "Spine", Some("meshy")).as_deref(),
            Some("Spine02")
        );
        assert_eq!(
            animation_channel("full", "spine02", Some("meshy")).as_deref(),
            Some("Spine")
        );
        assert_eq!(
            animation_channel("full", "finger2-1.R", Some("meshy")).as_deref(),
            Some("RightHand")
        );
    }
}
