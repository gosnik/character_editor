use human_editor::{
    ara::{AraRecipe, native_catalog},
    native_assets::NativeLibrary,
    native_character::NativeCharacter,
    wardrobe::{WardrobeProfile, test_profile},
};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

fn library() -> NativeLibrary {
    NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap()
}

fn cartoon_base(gender: f64) -> AraRecipe {
    let mut recipe = AraRecipe::default();
    recipe.cartoon.enabled = true;
    recipe.cartoon.strength = 1.;
    recipe.params["gender"] = json!(gender);
    recipe.params["rig"] = json!("none");
    for key in ["outfit", "top", "bottom", "jacket", "shoes", "hair"] {
        recipe.params[key] = json!("none");
    }
    recipe
}

#[test]
fn every_adaptive_stock_garment_builds_for_both_cartoon_sexes() {
    let lib = library();
    let catalog = native_catalog();
    let garments = catalog["garments"].as_array().unwrap();
    let selectable: BTreeMap<_, BTreeSet<_>> = catalog["fields"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|field| {
            let parameter = field["id"].as_str()?;
            let choices = field["choices"]
                .as_array()?
                .iter()
                .filter_map(|choice| choice["id"].as_str())
                .collect();
            Some((parameter, choices))
        })
        .collect();
    let mut tested = 0;
    for gender in [0., 1.] {
        for garment in garments {
            let id = garment["id"].as_str().unwrap();
            let parameter = match garment["slot"].as_str() {
                Some("top") => Some("top"),
                Some("jacket") => Some("jacket"),
                Some("bottom") if id != "briefs" => Some("bottom"),
                Some("feet") => Some("shoes"),
                _ => None,
            };
            let Some(parameter) = parameter else { continue };
            if !selectable
                .get(parameter)
                .is_some_and(|choices| choices.contains(id))
            {
                continue;
            }
            let mut recipe = cartoon_base(gender);
            recipe.params[parameter] = json!(id);
            let character = NativeCharacter::build(&lib, &recipe)
                .unwrap_or_else(|error| panic!("{id} failed for gender {gender}: {error}"));
            // Native shoes have numbered pieces like other separates.
            // Proxy shoes keep the shared name assigned by add_proxy.
            let prefix = format!("{id}_");
            let selected = character.parts.iter().any(|part| {
                !part.indices.is_empty()
                    && (part.name == id
                        || part.name.starts_with(&prefix)
                        || (parameter == "shoes" && part.name == "Shoes"))
            });
            assert!(selected, "{id} was not assembled for gender {gender}");
            assert!(
                character
                    .parts
                    .iter()
                    .flat_map(|part| part.positions.iter().flatten())
                    .all(|value| value.is_finite()),
                "{id} produced non-finite geometry for gender {gender}"
            );
            tested += 1;
        }
    }
    assert!(
        tested > 0,
        "no selectable adaptive stock garments were tested"
    );
}

#[test]
fn cartoon_stock_suits_keep_rest_contacts_low_after_clearance() {
    let lib = library();
    for (gender, outfit) in [(0., "set_pantsuit"), (1., "set_suit_tie")] {
        let profile = WardrobeProfile {
            version: 1,
            name: outfit.into(),
            params: json!({"outfit": outfit}),
            custom_garments: vec![],
        };
        let mut base = cartoon_base(gender);
        base.params["rig"] = json!("game");
        let report = test_profile(
            &lib,
            &profile,
            &[(outfit.into(), base)],
            &["walk".into()],
            1,
        )
        .unwrap();
        let poses = report["cases"][0]["poses"].as_array().unwrap();
        let contacts = |clip: &str| {
            poses.iter().find(|pose| pose["clip"] == clip).unwrap()["body_cloth_intersections"]
                .as_u64()
                .unwrap()
        };
        assert!(contacts("rest") <= 10, "{outfit} rest contacts regressed");
        assert!(contacts("walk") <= 130, "{outfit} walk contacts regressed");
    }
}
