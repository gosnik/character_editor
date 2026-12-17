//! Small facial rig shared by the native Studio preview and game characters.
//! Project the expression units once at fitting time. Only face-bearing parts
//! need morph buffers, and the game can drive them independently of locomotion.
use crate::native_character::{NativeCharacter, NativePart};
use bevy::prelude::Vec3;
use std::collections::BTreeMap;

pub const CHANNELS: [&str; 6] = [
    "studioBlink",
    "studioJaw",
    "studioSmile",
    "studioBrow",
    "studioLookX",
    "studioLookY",
];
pub type Weights = [f32; CHANNELS.len()];
pub type Targets = Vec<(usize, Vec<[f32; 3]>)>;

pub(crate) fn needed(name: &str) -> bool {
    matches!(
        name,
        "eyeBlinkLeft" | "eyeBlinkRight" | "jawOpen" | "mouthSmile" | "browInnerUp"
    )
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Reading is deliberately a sequence of held looks, full-line sweeps, and
// brisk carriage returns. Keeping the pattern below the horizon makes it read
// as following paper rather than looking around the room.
fn reading_gaze(time: f64) -> [f32; 2] {
    const LINE: f32 = 1.6;
    const LEFT: f32 = -0.50;
    const RIGHT: f32 = 0.52;
    let phase = time.rem_euclid(3. * f64::from(LINE));
    let line = (phase / f64::from(LINE)) as usize;
    let local = (phase - line as f64 * f64::from(LINE)) as f32;
    let y = [-0.88, -0.98, -0.91];
    let next_y = y[(line + 1) % y.len()];
    if local < 0.18 {
        [LEFT, y[line]]
    } else if local < 1.28 {
        let amount = smooth((local - 0.18) / 1.10);
        [LEFT + (RIGHT - LEFT) * amount, y[line]]
    } else if local < 1.48 {
        [RIGHT, y[line]]
    } else {
        // A short, eased return also lands on the next lower line.
        let amount = smooth((local - 1.48) / 0.12);
        [
            RIGHT + (LEFT - RIGHT) * amount,
            y[line] + (next_y - y[line]) * amount,
        ]
    }
}

pub fn sample(time: f64, clip: &str) -> Weights {
    // Stagger the blink intervals and close the lids faster than they open.
    let phase = time.rem_euclid(13.7) as f32;
    let oscillate = |rate: f64| (time * rate).sin() as f32;
    let mut blink: f32 = 0.;
    for start in [2.05, 5.86, 6.18, 10.92] {
        let dt = phase - start;
        blink = blink.max(smooth(dt / 0.068) * (1. - smooth((dt - 0.09) / 0.126)));
    }
    let mut gaze = [0., 0.];
    for (start, end, x, y) in [
        (1.1, 1.95, 0.67, 0.14),
        (4.25, 5.82, -0.84, -0.32),
        (8.35, 9.8, 0.48, -0.6),
        (10.95, 12.5, -0.43, 0.4),
    ] {
        let amount = smooth((phase - start) / 0.11) * smooth((end - phase) / 0.13);
        gaze[0] += amount * x;
        gaze[1] += amount * y;
    }
    let mut jaw = 0.;
    let mut smile = 0.;
    let mut brow = 0.;
    match clip {
        "sleep" => {
            blink = 1.;
            gaze = [0., 0.];
        }
        "talk" | "ual1:Sitting_Talking_Loop" => {
            jaw = 0.43 * oscillate(10.6).abs() * (0.65 + 0.35 * oscillate(3.6));
            brow = 0.24 * oscillate(3.7).max(0.);
        }
        "laugh" => {
            // Vary the depth of successive laughs as the breath runs out.
            let breath = 0.88 + 0.12 * oscillate(3.1);
            jaw = (0.45 + 0.18 * oscillate(16.)) * breath;
            smile = 0.85;
            // Let the lids narrow with the cheek lift, keeping full blinks intact.
            blink = blink.max(0.13 + 0.20 * jaw);
            brow = 0.15;
        }
        "wave" | "cheer" => {
            smile = 0.78;
            brow = 0.33;
        }
        "cry" => {
            brow = 0.8;
            jaw = 0.08;
        }
        "ual1:Idle_Paper" | "read" => gaze = reading_gaze(time),
        _ => {}
    }
    [blink, jaw, smile, brow, gaze[0], gaze[1]]
}

/// Actions that follow the body clock, independent of the resident's idle
/// blink phase. Gameplay can compress a motion or play it while walking.
#[derive(Clone, Copy)]
pub enum Gesture {
    Yawn,
    Wake,
    Eat,
    Drink,
}

impl Gesture {
    pub fn apply(self, pose: &mut Weights, progress: f32) {
        let u = progress.clamp(0., 1.);
        let pulse =
            |a: f32, b: f32, c: f32, d: f32| smooth((u - a) / (b - a)) * smooth((d - u) / (d - c));
        let (lids, jaw, brow) = match self {
            Self::Yawn => {
                let breath = pulse(0.05, 0.39, 0.51, 0.91);
                (pulse(0.14, 0.35, 0.56, 0.88), 0.72 * breath, 0.48 * breath)
            }
            Self::Wake => {
                // Open under the covers, then blink once before standing.
                let open = smooth((u - 0.09) / 0.32);
                let blink = pulse(0.49, 0.54, 0.56, 0.69);
                (
                    1. - open.min(1. - blink),
                    0.11 * pulse(0.14, 0.32, 0.41, 0.61),
                    0.32 * pulse(0.13, 0.44, 0.61, 0.95),
                )
            }
            Self::Eat => {
                let bite = pulse(0.04, 0.19, 0.22, 0.32);
                let chew = 0.25 * pulse(0.32, 0.42, 0.44, 0.53)
                    + 0.18 * pulse(0.53, 0.62, 0.64, 0.74)
                    + 0.11 * pulse(0.74, 0.82, 0.84, 0.94);
                (0.19 * bite, 0.52 * bite + chew, 0.18 * bite)
            }
            Self::Drink => {
                let sip = pulse(0.16, 0.31, 0.64, 0.79);
                let swallow = pulse(0.50, 0.58, 0.60, 0.71);
                (
                    0.28 * sip + 0.57 * swallow,
                    0.14 * sip * (1. - swallow),
                    0.14 * sip,
                )
            }
        };
        pose[0] = pose[0].max(lids);
        pose[1] = pose[1].max(jaw);
        pose[3] = pose[3].max(brow);
    }
}

fn expression(c: &NativeCharacter) -> &'static serde_json::Value {
    static EXPRESSIONS: std::sync::LazyLock<serde_json::Value> =
        std::sync::LazyLock::new(|| crate::ara::native_catalog()["expression_weights"].take());
    &EXPRESSIONS[c.recipe.params["expression"].as_str().unwrap_or("neutral")]
}
pub(super) fn blink_amplitude(c: &NativeCharacter, unit: &str) -> f32 {
    (1.31 - expression(c)[unit].as_f64().unwrap_or_default() as f32).max(0.)
}

pub(crate) fn targets(c: &NativeCharacter, part: &NativePart) -> Targets {
    if c.recipe.params["studioFace"] != true || c.recipe.params["faceShapes"] != true {
        return Vec::new();
    }
    if part.name == "Eyes" {
        let mood = expression(c);
        let wide = ["eyeWideLeft", "eyeWideRight"]
            .map(|key| mood[key].as_f64().unwrap_or_default() as f32);
        return eye_targets(
            part,
            c.recipe.cartoon.enabled && c.recipe.cartoon.strength >= 0.5,
            wide[0].max(wide[1]),
        );
    }
    if part.name == "Eyelashes" && !c.lash_blink.is_empty() {
        return vec![(0, c.lash_blink.clone())];
    }
    let beard = part.material["cartoonBeard"] == true
        || part.name == "tattoo_stubble"
        || c.recipe.custom_garments.iter().any(|g| {
            g.slot == crate::wardrobe_assets::GarmentSlot::Beard
                && part.name.strip_prefix("custom:") == Some(g.id.as_str())
        });
    let channels: &[usize] = match part.name.as_str() {
        "Body" => &[0, 1, 2, 3],
        "Eyelashes" => &[0],
        "Eyebrows" => &[3],
        "Teeth" | "Tongue" => &[1],
        _ if beard => &[1, 2],
        _ => return Vec::new(),
    };
    let mut targets = Vec::new();
    for &channel in channels {
        let offsets = offsets(c, part, channel);
        if offsets.iter().flatten().any(|v| v.abs() > 1e-7) {
            targets.push((channel, offsets));
        }
    }
    targets
}

pub(super) fn expression_amplitude(expression: &serde_json::Value, unit: &str) -> f32 {
    let base = expression[unit].as_f64().unwrap_or_default() as f32;
    let gain = if unit == "mouthUpperUp" { 0.6 } else { 1. };
    gain * (1. - base).max(0.)
}

pub(super) fn offsets(c: &NativeCharacter, part: &NativePart, channel: usize) -> Vec<[f32; 3]> {
    let expression = expression(c);
    let units: &[&str] = match channel {
        0 => &["eyeBlinkLeft", "eyeBlinkRight"],
        1 => &["jawOpen", "mouthUpperUp"],
        2 => &["mouthSmile"],
        _ => &["browInnerUp"],
    };
    // The chosen resting expression is already baked into the vertices.
    let weights = units
        .iter()
        .map(|&unit| {
            // The generic half-blink calibration leaves a visible slit on
            // enlarged eyes. Close the remaining gap without folding the lid.
            let amplitude = match unit {
                "eyeBlinkLeft" | "eyeBlinkRight" => blink_amplitude(c, unit),
                _ => expression_amplitude(expression, unit),
            };
            (unit.to_string(), amplitude)
        })
        .collect::<BTreeMap<_, _>>();
    c.face_offsets(part, &weights)
}

// Small-angle rotation around each eyeball's own centre, not the head pivot.
// The tangential displacement keeps the two pupils moving together.
fn eye_targets(part: &NativePart, cartoon: bool, wide: f32) -> Targets {
    let mut bounds = [(Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)); 2];
    for &p in &part.positions {
        let (lo, hi) = &mut bounds[usize::from(p[0] > 0.)];
        *lo = lo.min(Vec3::from(p));
        *hi = hi.max(Vec3::from(p));
    }
    let mut x = Vec::new();
    let mut y = Vec::new();
    // When a lid lifts clear of the cornea, hold the exposed rim still
    // on both eyes. Using one envelope keeps asymmetric looks aligned.
    let exposed = smooth((wide - 0.26) / 0.14);
    for &p in &part.positions {
        let (lo, hi) = bounds[usize::from(p[0] > 0.)];
        let radius = Vec3::from(p) - (lo + hi) * 0.5;
        // The enlarged hm08 eye is flatter than a sphere. Fade rotation
        // into the buried sclera so its outer edge stays inside the skull.
        // Fade depth sooner than lateral travel. On wide-open eyes the
        // sclera can otherwise push through the lid during diagonal looks.
        let (gain, depth) = if cartoon {
            let r = radius.truncate().length() / (0.5 * (hi.x - lo.x)).max(1e-5);
            let rim = smooth((r - 0.19) / 0.30) * exposed;
            let remaining = 1. - exposed;
            (
                1. - (smooth((r - 0.42) / 0.27) * remaining + rim),
                1. - (smooth((r - 0.33) / 0.27) * remaining + rim),
            )
        } else {
            (1., 1.)
        };
        let falloff = Vec3::new(gain, gain, depth);
        x.push((Vec3::Y.cross(radius) * (0.16 * falloff)).to_array());
        y.push((radius.cross(Vec3::X) * (0.10 * falloff)).to_array());
    }
    vec![(4, x), (5, y)]
}

pub(crate) fn pose<'a, const N: usize>(
    part: &'a NativePart,
    targets: &Targets,
    weights: [f32; N],
) -> std::borrow::Cow<'a, [[f32; 3]]> {
    let mut positions = std::borrow::Cow::Borrowed(part.positions.as_slice());
    for (channel, offsets) in targets {
        let weight = weights[*channel];
        if weight != 0. {
            for (p, delta) in positions.to_mut().iter_mut().zip(offsets) {
                for axis in 0..3 {
                    p[axis] += delta[axis] * weight;
                }
            }
        }
    }
    positions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facial_clock_preserves_subframe_changes_after_long_uptime() {
        let week = 7. * 24. * 3600.;
        let start = sample(week, "laugh");
        let next = sample(week + 1. / 60., "laugh");
        assert!((next[1] - start[1]).abs() > 0.001);
        for t in [0., 1.5, 2.13, week] {
            let asleep = sample(t, "sleep");
            assert_eq!(asleep[0], 1.);
            assert_eq!(&asleep[4..], &[0., 0.]);
            assert_eq!(sample(t, "walk")[0], sample(t, "talk")[0]);
        }
    }

    #[test]
    fn paper_reading_scans_downward_lines_without_changing_blinks() {
        assert_eq!(sample(0.73, "ual1:Idle_Paper"), sample(0.73, "read"));

        // Left and right holds bracket an eased left-to-right line scan.
        let left_hold = sample(0.10, "read");
        let scan = sample(0.73, "read");
        let right_hold = sample(1.36, "read");
        assert_eq!(left_hold[4], -0.50);
        assert_eq!(right_hold[4], 0.52);
        assert!(scan[4] > left_hold[4] && scan[4] < right_hold[4]);
        assert!(left_hold[5] <= -0.85 && scan[5] <= -0.85 && right_hold[5] <= -0.85);

        // The return is much shorter than a scan and drops onto the next line.
        let return_midpoint = sample(1.54, "read");
        let next_line_hold = sample(1.70, "read");
        assert!(return_midpoint[4] < right_hold[4]);
        assert_eq!(next_line_hold[4], -0.50);
        assert_eq!(next_line_hold[5], -0.98);

        // Reading only replaces gaze: its existing idle blink clock is exact.
        for time in [0., 2.05, 2.118, 2.208, 5.86, 6.18, 10.92] {
            assert_eq!(sample(time, "read")[0], sample(time, "walk")[0]);
        }
    }

    #[test]
    fn paper_reading_keeps_moving_after_long_uptime() {
        let week = 7. * 24. * 3600.;
        let first = sample(week + 0.40, "read");
        let next = sample(week + 0.40 + 1. / 60., "read");
        assert_eq!(CHANNELS.len(), 6);
        assert!((next[4] - first[4]).abs() > 0.001);
        assert!(first[5] <= -0.85 && next[5] <= -0.85);
    }
}
