//! Secondary motion for the free ends of fitted locks. One spring per head;
//! the two deformation fields are computed only at fit/export time.
use crate::{native_character::NativePart, native_rig::NativeRig};
use bevy::prelude::{Mat4, Vec2, Vec3};

pub const CHANNELS: [&str; 2] = ["studioHairSway", "studioHairBounce"];
pub const STYLES: &[&str] = &[
    "ringlets",
    "spirals",
    "cascade",
    "barrel",
    "pincurls",
    "screen",
    "undercut",
    "sidebraid",
    "coilbun",
    "scout",
    "cameo",
    "curtains",
    "waves",
    "bob",
    "bob01",
    "bob02",
    "box_braids",
    "crown_rows",
    "pony",
    "braid",
    "pigtails",
    "fringe",
    "plaits",
    "sidepony",
    "disco",
    "rope",
    "mullet",
    "mane",
    "straight",
    "bevel",
    "locs",
    "twists",
];

#[derive(Debug, Default, Clone, Copy)]
pub struct Spring {
    previous: Option<Vec3>,
    offset: Vec2,
    speed: Vec2,
}

impl Spring {
    /// Preserve a bend across comparison, but measure subsequent travel from
    /// the new head. Different resident heights are not a physical impulse.
    pub fn reanchor(&mut self) {
        self.previous = None;
    }

    /// Observe a point behind the crown. Its velocity includes head rotation,
    /// translation and the resident's travel through town.
    pub fn advance(&mut self, head: Mat4, dt: f32) -> [f32; 2] {
        let tip = head.transform_point3(Vec3::new(0., 0.14, -0.16));
        if !tip.is_finite() || !dt.is_finite() || dt > 0.16 {
            *self = Self::default();
            return [0.; 2];
        }
        if dt <= 0. {
            return self.weights();
        }
        let Some(last) = self.previous.replace(tip) else {
            return self.weights();
        };
        let travel = tip - last;
        if travel.length_squared() > 0.36 {
            self.offset = Vec2::ZERO;
            self.speed = Vec2::ZERO;
            return [0.; 2];
        }
        let local = head.inverse().transform_vector3(travel);
        if !local.is_finite() {
            *self = Self::default();
            return [0.; 2];
        }
        // Travel is a displacement, not a force per frame. Apply it in
        // equal substeps for 12 Hz distant actors and full-rate portraits.
        let drive = Vec2::new(-local.x * 8., -local.y * 6. + local.z * 1.2);
        let steps = (dt * 120.).ceil().max(1.) as u32;
        let h = dt / steps as f32;
        for _ in 0..steps {
            self.offset += drive / steps as f32;
            self.speed -= (self.offset * 175. + self.speed * 13.) * h;
            self.offset = (self.offset + self.speed * h).clamp_length_max(1.);
        }
        self.weights()
    }
    pub fn weights(&self) -> [f32; 2] {
        self.offset.to_array()
    }
}

pub(crate) fn head_matrix(rig: &NativeRig, matrices: &[Mat4], index: usize) -> Mat4 {
    let bone = &rig.bones[index];
    matrices[index] * Mat4::from_rotation_translation(bone.rotation, bone.head)
}

/// Reconstruct a deterministic held pose from the preceding second of
/// animation. Only used by frame capture and explicit timeline seeks.
pub(crate) fn seek(rig: &NativeRig, clip: &str, end: f32, index: usize) -> Spring {
    let mut state = Spring::default();
    for frame in (0..=60).rev() {
        let time = end - frame as f32 / 60.;
        if time < 0. {
            continue;
        }
        let matrices = rig.pose(clip, time);
        let mut head = head_matrix(rig, &matrices, index);
        let root = rig.bones[0].head;
        let delta = matrices[0].transform_point3(root) - root;
        head.w_axis.x -= delta.x;
        head.w_axis.z -= delta.z;
        state.advance(head, 1. / 60.);
    }
    state
}

pub(crate) fn targets(part: &NativePart) -> crate::native_face::Targets {
    let Some(bounds) = part.material["studioFreeLocks"].as_array() else {
        return vec![];
    };
    let Some((style, _)) = part
        .name
        .strip_prefix("hair:sculpt_")
        .and_then(|s| s.rsplit_once('_'))
    else {
        return vec![];
    };
    let (base, reach) = match style {
        "pigtails" => (0.12, 0.063),
        "disco" => (0.18, 0.052),
        "sidepony" | "rope" => (0.15, 0.081),
        "mullet" => (0.53, 0.031),
        "mane" | "straight" | "locs" => (0.53, 0.049),
        "bevel" | "twists" => (0.57, 0.029),
        "plaits" => (0.09, 0.047),
        "pony" | "fringe" => (0.07, 0.108),
        "braid" => (0.10, 0.076),
        "ringlets" => (0.44, 0.057),
        "spirals" => (0.51, 0.041),
        "cascade" => (0.52, 0.036),
        "barrel" => (0.52, 0.024),
        "pincurls" => (0.62, 0.025),
        // The turned-in tips sit close to the eye sockets at full sway.
        "screen" => (0.55, 0.008),
        "undercut" => (0.61, 0.018),
        "sidebraid" => (0.31, 0.026),
        "coilbun" => (0.46, 0.013),
        "scout" => (0.25, 0.043),
        "cameo" => (0.29, 0.014),
        "curtains" => (0.64, 0.013),
        "waves" => (0.46, 0.055),
        "bob" => (0.56, 0.032),
        "bob01" => (0.60, 0.014),
        "bob02" => (0.58, 0.024),
        "box_braids" => (0.51, 0.052),
        "crown_rows" => (0.53, 0.032),
        _ => return vec![],
    };
    let [start, end] = bounds.as_slice() else {
        return vec![];
    };
    let start = start.as_u64().unwrap_or(u64::MAX) as usize;
    let end = end.as_u64().unwrap_or(0) as usize;
    if start >= end || end > part.positions.len() || part.positions.len() != part.uvs.len() {
        return vec![];
    }
    let mut side = vec![[0.; 3]; part.positions.len()];
    let mut lift = side.clone();
    let gain = part.material["studioFlex"].as_f64().unwrap_or(1.) as f32;
    let hat = part.material["studioHatLine"].as_f64();
    let hood = part.material["studioHoodLine"].as_f64();
    for i in start..end {
        // UV.v follows arc progress, even on mirrored and reduced meshes.
        // A quadratic falloff makes the tangent continuous at the anchor.
        let t = ((part.uvs[i][1] - base) / (1. - base)).clamp(0., 1.);
        // Anchor tucked hair, then ease into the ordinary swing below the brim.
        let free = hat.map_or(1., |line| {
            let u = ((line as f32 - part.positions[i][1] - 0.052) / 0.085).clamp(0., 1.);
            u * u * (3. - 2. * u)
        });
        // A folded hood supports the loose ends at the shoulders. Ease
        // lateral travel into the collar while keeping the vertical bounce.
        let slide = hood.map_or(1., |line| {
            let u = ((part.positions[i][1] - line as f32 - 0.035) / 0.085).clamp(0., 1.);
            0.48 + 0.52 * u * u * (3. - 2. * u)
        });
        let bend = t * t * reach * gain * free;
        side[i] = [bend * slide, 0., 0.];
        lift[i] = [0., bend * 0.58, -bend * 0.33];
    }
    vec![(0, side), (1, lift)]
}
