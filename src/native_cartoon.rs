//! Cartoon material softening (Cartoon hm08 mode). The cartoon shape itself is the
//! `cartoon_hm08/cartoon.pack` offsets applied in `native_character`.
use serde_json::{Value, json};

/// Shared choice labels and recipe values for the cartoon skin atlas.
pub type ColourOptions = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);
pub const FIBRE_FINISHES: &[(&str, &str)] = &[
    ("Natural","natural"), ("Velvet","velvet"), ("Silk","silk"), ("Salt & pepper","pepper"), ("Frost","frost"),
];
pub const BROW_OPTIONS: &[ColourOptions] = &[
    ("Brow fullness", "studioBrowDensity", &[
        ("Natural", "natural"), ("Fine", "fine"), ("Full", "full"),
        ("Brushed", "brushed"), ("Plush", "plush"),
    ]),
    ("Inner brow", "studioInnerBrow", &[
        ("Natural", "natural"), ("Soft", "soft"), ("Raised", "raised"),
    ]),
];
pub const COMPLEXION: &[ColourOptions] = &[
    (
        "Cheeks",
        "studioFlush",
        &[
            ("Natural", "natural"),
            ("Soft", "soft"),
            ("Rosy", "rosy"),
            ("Sun-kissed", "sun"),
        ],
    ),
    (
        "Freckles",
        "studioFreckles",
        &[("None", "none"), ("Light", "light"), ("Full", "full")],
    ),
    (
        "Lid colour",
        "studioLids",
        &[
            ("Bare", "bare"),
            ("Sable", "sable"),
            ("Copper", "copper"),
            ("Plum", "plum"),
            ("Teal", "teal"),
        ],
    ),
    (
        "Lid intensity",
        "studioLidIntensity",
        &[("Soft", "soft"), ("Sheer", "sheer"), ("Bold", "bold")],
    ),
    (
        "Lip tint",
        "studioLips",
        &[
            ("Natural", "natural"),
            ("Peach", "peach"),
            ("Rose", "rose"),
            ("Berry", "berry"),
        ],
    ),
];

/// The level stays in the recipe while the player tries a bare lid.
pub fn show_complexion_control(params: &Value, key: &str) -> bool {
    key != "studioLidIntensity" || params["studioLids"].as_str().is_some_and(|v| v != "bare")
}

/// Shared choice labels and recipe values for the cartoon eye atlas.
pub const EYE_OPTIONS: &[ColourOptions] = &[
    (
        "Iris size",
        "studioIrisSize",
        &[("Natural", "natural"), ("Small", "small"), ("Large", "large")],
    ),
    (
        "Pupil",
        "studioPupil",
        &[("Natural", "natural"), ("Narrow", "narrow"), ("Wide", "wide")],
    ),
    (
        "Eye shine",
        "studioEyeShine",
        &[("Natural", "natural"), ("Soft", "soft"), ("Bright", "bright")],
    ),
    (
        "Iris depth",
        "studioIrisDepth",
        &[("Natural", "natural"), ("Deep", "deep"), ("Luminous", "luminous")],
    ),
    (
        "Catchlight",
        "studioCatchlight",
        &[("Round", "round"), ("Window", "window"), ("Twin", "twin")],
    ),
];

/// Both full assembly and a portrait-only edit must bake identical materials.
pub(crate) fn portrait_material(name: &str, material: &mut Value, params: &Value) {
    if name == "Body" {
        material["studioCavity"] = json!(params["studioFace"] == true);
        for &(_, key, _) in COMPLEXION {
            if let Some(value) = params[key].as_str() {
                material[key] = json!(value);
            } else if let Some(map) = material.as_object_mut() {
                map.remove(key);
            }
        }
    } else if name == "Eyebrows" {
        material["studioBrowDensity"] =
            json!(params["studioBrowDensity"].as_str().unwrap_or("natural"));
        if let Some(dye) = params["studioBrowColour"].as_str() {
            material["studioBrowColour"] = json!(dye);
            material["color"] = json!("#ffffff");
        }
    } else if name == "Eyes" {
        for &(_, key, options) in EYE_OPTIONS {
            material[key] = json!(params[key].as_str().unwrap_or(options[0].1));
        }
    }
}

/// Cartoon look for one built part: which texture pass it gets (see
/// `native_texture::cartoon_texture`) and its softened material.
pub fn stylise_part(name: &str, material: &mut Value, strength: f32) {
    let kind = match name {
        "Body" => "skin",
        "Eyes" => "eyes",
        "Eyebrows" => "brows",
        "Eyelashes" => "lashes",
        "tattoo_stubble" => "painted",
        "Teeth" | "Tongue" => return,
        _ => "",
    };
    // Preserve the small, bright highlights on metal and polished stones.
    if material["studioJewellery"] == true {
        return;
    }
    if material["pattern"] == "studio_fibre" {
        material["roughness"] = json!(match material["studioFinish"].as_str() {
            Some("silk") => 0.41,
            Some("velvet") => 0.79,
            _ if material["studioFibre"] == "cap" => 0.75,
            _ => 0.60,
        });
        return;
    }
    if kind != "eyes" {
        soften_material(material, strength);
    }
    // Strand-card beards read as speckles at toy scale; their cards are made solid
    // like brows (a painted stubble layer underneath is added in `native_character`).
    let kind = if material["cartoonBeard"] == true {
        "brows"
    } else {
        kind
    };
    if !kind.is_empty() {
        material["cartoonDetail"] = json!(strength);
        material["cartoonKind"] = json!(kind);
    }
}

/// Gives skin, cloth and hair the low-specular response of the reference
/// sheets without changing eye and teeth materials, where a small highlight is
/// useful for readability.
pub fn soften_material(material: &mut Value, strength: f32) {
    let roughness = material["roughness"].as_f64().unwrap_or(0.7) as f32;
    let metallic = material["metalness"].as_f64().unwrap_or(0.) as f32;
    material["roughness"] = json!(roughness + (0.84 - roughness) * strength);
    material["metalness"] = json!(metallic * (1. - strength));
    if material["alpha"].as_str().unwrap_or("opaque") == "opaque" {
        material["cartoonDetail"] = json!(strength);
    }
    // Cartoon shading relies on broad lighting gradients rather than the
    // high-frequency photographic normal maps supplied by realistic outfits.
    material.as_object_mut().map(|object| {
        object.remove("normal");
        object.remove("normalMap");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn softening_drops_normal_maps_and_scales_with_strength() {
        let mut m = json!({"roughness": 0.4, "metalness": 0.5, "normal": "n.jpg"});
        soften_material(&mut m, 1.);
        assert_eq!(m["roughness"], json!(0.84f32));
        assert_eq!(m["metalness"], json!(0.0f32));
        assert!(m.get("normal").is_none());
        let mut half = json!({"roughness": 0.4});
        soften_material(&mut half, 0.5);
        assert!((half["roughness"].as_f64().unwrap() - 0.62).abs() < 1e-5);
    }
}
