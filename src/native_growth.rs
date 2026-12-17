//! Cartoon growth profiles for the youngest supported MakeHuman base.
//! Fit the wardrobe first. Apply one continuous map to the entire dressed
//! mesh and its source landmarks, then build the skeleton on those landmarks.
use crate::{ara::AraRecipe, native_character::NativePart, native_wardrobe::joint};
use serde_json::{Value, json};

struct Profile {
    floor: f32,
    height: f32,
    hip: f32,
    neck: f32,
    growth: f32,
}

impl Profile {
    // A rounded hinge keeps the derivative continuous at each change of
    // scale. Its slope is always in [0,1], so heights cannot invert.
    fn hinge(d: f32, radius: f32) -> f32 {
        if d <= -radius {
            0.
        } else if d >= radius {
            d
        } else {
            (d + radius).powi(2) / (4. * radius)
        }
    }

    fn head_scale(&self) -> f32 {
        1. - 0.06 * self.growth
    }

    fn y(&self, y: f32) -> f32 {
        let legs = 1. - 0.44 * self.growth;
        let torso = 1. - 0.26 * self.growth;
        self.floor
            + (y - self.floor) * legs
            + (torso - legs) * Self::hinge(y - self.hip, self.height * 0.055)
            + (self.head_scale() - torso) * Self::hinge(y - self.neck, self.height * 0.035)
    }

    fn map(&self, [x, y, z]: &mut [f32; 3]) {
        let t = (0.5 + (*y - self.neck) / (0.08 * self.height)).clamp(0., 1.);
        let head = t * t * (3. - 2. * t);
        let width = 1. - self.growth * (0.21 - 0.15 * head);
        // Shorten reach outside the chest. Fade out above the shoulders
        // so wide curls and the brim of a hat keep the same head scale.
        let reach = Self::hinge(x.abs() - self.height * 0.10, self.height * 0.04);
        *x = *x * width - x.signum() * reach * 0.13 * self.growth * (1. - head);
        *z *= width;
        *y = self.y(*y);
    }
}

pub(crate) fn active_profile(recipe: &AraRecipe) -> Option<&str> {
    if recipe.cartoon.enabled && recipe.cartoon.strength > 0.
        && recipe.params["age"].as_f64().unwrap_or(0.5) <= 0.211
    {
        recipe.params["studioGrowth"].as_str()
    } else {
        None
    }
}

pub(crate) fn apply(
    recipe: &AraRecipe,
    meta: &Value,
    coords: &mut [[f32; 3]],
    parts: &mut [NativePart],
    face_deltas: &mut [Vec<[f32; 3]>],
    floor: f32,
    top: f32,
) -> Result<f32, String> {
    let amount = match active_profile(recipe) {
        Some("preschool") => 1.,
        Some("school") => 0.63,
        Some("junior") => 0.32,
        _ => return Ok(top),
    };
    let growth = amount * recipe.cartoon.strength;
    let landmark = |id| {
        joint(meta, coords, id)
            .map(|v| v.y)
            .ok_or_else(|| format!("missing growth landmark {id}"))
    };
    let hip = (landmark("upperleg01.L____head")? + landmark("upperleg01.R____head")?) * 0.5;
    let neck = landmark("head____head")?;
    if !(floor < hip && hip < neck && neck < top) {
        return Err("invalid cartoon growth landmarks".into());
    }
    let shape = Profile {
        floor,
        height: top - floor,
        hip,
        neck,
        growth,
    };
    // In the short-neck profiles the tips of these bobs can meet the
    // raised shoulder on a head tilt. Shorten only the hanging sections,
    // leaving the fitted shell and the sweep above the eyes unchanged.
    let eye_line = parts
        .iter()
        .find(|part| part.name == "Eyes")
        .and_then(|eyes| {
            let mut heights = eyes.positions.iter().map(|v| v[1]);
            let first = heights.next()?;
            let (lo, hi) = heights.fold((first, first), |(lo, hi), y| (lo.min(y), hi.max(y)));
            Some(shape.y((lo + hi) * 0.5))
        });
    for part in parts {
        let short_locks = matches!(
            part.name.as_str(),
            "hair:sculpt_bob_1" | "hair:sculpt_bob_2" | "hair:sculpt_bob_3"
            | "hair:sculpt_curtains_1" | "hair:sculpt_curtains_2" | "hair:sculpt_curtains_3"
        );
        for point in &mut part.positions {
            shape.map(point);
            if short_locks && let Some(eye) = eye_line {
                let fall = Profile::hinge(eye - point[1] - 0.08, 0.08);
                point[1] += fall * (0.55 * growth).min(0.25);
            }
        }
        for key in ["studioHatLine", "studioHoodLine"] {
            // These two cached contact heights are in floor-relative metres.
            if let Some(h) = part.material[key].as_f64() {
                part.material[key] = json!((shape.y(floor + h as f32 * 10.) - floor) * 0.1);
            }
        }
        if let Some(flex) = part.material["studioFlex"].as_f64() {
            part.material["studioFlex"] = json!(flex as f32 * shape.head_scale());
        }
    }
    for point in coords {
        shape.map(point);
    }
    for v in face_deltas.iter_mut().flatten().flatten() {
        *v *= shape.head_scale();
    }
    Ok(shape.y(top))
}
