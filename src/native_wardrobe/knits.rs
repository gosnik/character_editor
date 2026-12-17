//! Cut new garments from body-bound blocks. Reuse only the chosen panels,
//! retaining their hem coverage and sleeve bindings across body morphs.
use super::*;

struct Cut {
    id: &'static str,
    label: &'static str,
    block: &'static str,
    panels: usize,
    collar: Option<(&'static str, usize)>,
    dyes: [&'static str; 2],
    fabric: &'static str,
}

const CUTS: &[Cut] = &[
    Cut {
        id: "regent_blouse",
        label: "Pintuck blouse",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#863948", "#edc99d"],
        fabric: "satin",
    },
    Cut {
        id: "matinee_blouse",
        label: "Peter Pan blouse",
        block: "uniform_shirt",
        panels: 1,
        collar: None,
        dyes: ["#303452", "#fff4dc"],
        fabric: "linen",
    },
    Cut {
        id: "sundial_blouse",
        label: "Tile print shirt",
        block: "prison_top",
        panels: 2,
        collar: None,
        dyes: ["#fff1bd", "#ac592b"],
        fabric: "mosaic",
    },
    Cut {
        id: "lilac_blouse",
        label: "Garden shell",
        block: "tank_top",
        panels: 1,
        collar: None,
        dyes: ["#fff2db", "#994681"],
        fabric: "bouquet",
    },
    Cut {
        id: "cameo_blouse",
        label: "Cameo blouse",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#713451", "#f2c787"],
        fabric: "satin",
    },
    Cut {
        id: "deco_blouse",
        label: "Deco shell",
        block: "tank_top",
        panels: 1,
        collar: None,
        dyes: ["#21656b", "#ffe0a3"],
        fabric: "satin",
    },
    Cut {
        id: "orchard_blouse",
        label: "Buttercup blouse",
        block: "uniform_shirt",
        panels: 1,
        collar: Some(("camp_shirt", 1)),
        dyes: ["#f3c54e", "#fff0bb"],
        fabric: "linen",
    },
    Cut {
        id: "promenade_blouse",
        label: "Promenade shirt",
        block: "prison_top",
        panels: 3,
        collar: None,
        dyes: ["#4567a1", "#ffdbab"],
        fabric: "linen",
    },
    Cut {
        id: "jive_blouse",
        label: "Sweetheart blouse",
        block: "prison_top",
        panels: 3,
        collar: None,
        dyes: ["#ffdf82", "#fff5da"],
        fabric: "satin",
    },
    Cut {
        id: "mod_blouse",
        label: "Mod collar shell",
        block: "tank_top",
        panels: 1,
        collar: None,
        dyes: ["#314eac", "#fff9df"],
        fabric: "jersey",
    },
    Cut {
        id: "gallery_blouse",
        label: "Gallery blouse",
        block: "prison_top",
        panels: 3,
        collar: None,
        dyes: ["#7c2543", "#ce9765"],
        fabric: "linen",
    },
    Cut {
        id: "crew_tee",
        label: "Crew tee",
        block: "uniform_shirt",
        panels: 1,
        collar: None,
        dyes: ["#ebe2cd", "#c2a891"],
        fabric: "jersey",
    },
    Cut {
        id: "sunset_knit",
        label: "Sunset rib",
        block: "prison_top",
        panels: 2,
        collar: None,
        dyes: ["#ce6025", "#a33e1d"],
        fabric: "rib",
    },
    Cut {
        id: "porch_knit",
        label: "Garden club jumper",
        block: "prison_top",
        panels: 3,
        collar: None,
        dyes: ["#515039", "#383a28"],
        fabric: "knit",
    },
    Cut {
        id: "scholar_knit",
        label: "Sunday jumper",
        block: "uniform_shirt_long",
        panels: 1,
        collar: Some(("camp_shirt", 1)),
        dyes: ["#616046", "#464431"],
        fabric: "knit",
    },
    Cut {
        id: "links_knit",
        label: "Links pullover",
        block: "uniform_shirt_long",
        panels: 1,
        collar: Some(("prison_top", 2)),
        dyes: ["#bb8058", "#eed3a1"],
        fabric: "knit",
    },
    Cut {
        id: "cricket_knit",
        label: "Cricket jumper",
        block: "uniform_shirt_long",
        panels: 1,
        collar: Some(("camp_shirt", 1)),
        dyes: ["#f4e6c6", "#d2b68f"],
        fabric: "rib",
    },
    Cut {
        id: "fjord_knit",
        label: "Northern star",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#364664", "#688ba5"],
        fabric: "knit",
    },
    Cut {
        id: "harbour_knit",
        label: "Breton jumper",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#1f3658", "#ffeeca"],
        fabric: "breton",
    },
    Cut {
        id: "campus_crew",
        label: "Campus sweatshirt",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#303957", "#485170"],
        fabric: "jersey",
    },
    Cut {
        id: "maple_knit",
        label: "Maple cable",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#a64922", "#da8442"],
        fabric: "rib",
    },
    Cut {
        id: "fisher_knit",
        label: "Fisherman knit",
        block: "silk_blouse",
        panels: 1,
        collar: None,
        dyes: ["#e7c799", "#88533c"],
        fabric: "knit",
    },
    Cut {
        id: "roll_neck",
        label: "Roll neck",
        block: "techwear_jacket",
        panels: 1,
        collar: None,
        dyes: ["#5a4266", "#cc91a0"],
        fabric: "rib",
    },
    Cut {
        id: "ski_knit",
        label: "Ski jumper",
        block: "techwear_jacket",
        panels: 1,
        collar: None,
        dyes: ["#a72d42", "#ffdfbc"],
        fabric: "knit",
    },
    Cut {
        id: "argyle_vest",
        label: "Argyle vest",
        block: "tank_top",
        panels: 1,
        collar: None,
        dyes: ["#325769", "#8fb4b4"],
        fabric: "knit",
    },
    Cut {
        id: "cardigan",
        label: "Cardigan",
        block: "silk_blouse",
        panels: 1,
        collar: None,
        dyes: ["#397568", "#b4d898"],
        fabric: "rib",
    },
    Cut {
        id: "rugby_top",
        label: "Rugby shirt",
        block: "uniform_shirt_long",
        panels: 1,
        collar: Some(("camp_shirt", 1)),
        dyes: ["#213f61", "#f5dcb8"],
        fabric: "bands",
    },
    Cut {
        id: "polo_top",
        label: "Club polo",
        block: "uniform_shirt",
        panels: 1,
        collar: Some(("prison_top", 2)),
        dyes: ["#267982", "#acdacf"],
        fabric: "jersey",
    },
    Cut {
        id: "chore_shirt",
        label: "Chore shirt",
        block: "prison_top",
        panels: 3,
        collar: None,
        dyes: ["#3e618a", "#9fbacc"],
        fabric: "denim",
    },
    Cut {
        id: "henley",
        label: "Henley",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#a75337", "#edc881"],
        fabric: "rib",
    },
    Cut {
        id: "varsity_top",
        label: "Varsity tee",
        block: "oversized_tee",
        panels: 2,
        collar: None,
        dyes: ["#583751", "#c7775d"],
        fabric: "jersey",
    },
    Cut {
        id: "lumber_shirt",
        label: "Lumberjack flannel",
        block: "uniform_shirt_long",
        panels: 1,
        collar: Some(("camp_shirt", 1)),
        dyes: ["#b83539", "#282537"],
        fabric: "tartan",
    },
    Cut {
        id: "homestead_shirt",
        label: "Homestead western",
        block: "prison_top",
        panels: 3,
        collar: None,
        dyes: ["#336590", "#cfe5dc"],
        fabric: "windowpane",
    },
    Cut {
        id: "cabin_shirt",
        label: "Cabin camp shirt",
        block: "uniform_shirt",
        panels: 1,
        collar: Some(("prison_top", 2)),
        dyes: ["#2e4a38", "#abc995"],
        fabric: "buffalo",
    },
    Cut {
        id: "ledger_shirt",
        label: "City button-down",
        block: "uniform_shirt_long",
        panels: 1,
        collar: Some(("prison_top", 2)),
        dyes: ["#ecdcc0", "#78594e"],
        fabric: "windowpane",
    },
    Cut {
        id: "harvest_blouse",
        label: "Harvest gingham",
        block: "uniform_shirt",
        panels: 1,
        collar: None,
        dyes: ["#fff0d4", "#aa344f"],
        fabric: "buffalo",
    },
    Cut {
        id: "meadow_blouse",
        label: "Sunflower blouse",
        block: "prison_top",
        panels: 2,
        collar: None,
        dyes: ["#fff2d3", "#bc601e"],
        fabric: "sunburst",
    },
    Cut {
        id: "solstice_shirt",
        label: "Solstice disco shirt",
        block: "prison_top",
        panels: 3,
        collar: None,
        dyes: ["#e5832d", "#79302b"],
        fabric: "orbit",
    },
    Cut {
        id: "paisley_blouse",
        label: "Paisley bow blouse",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#723754", "#fac38a"],
        fabric: "paisley",
    },
    Cut {
        id: "poet_shirt",
        label: "Poet shirt",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#fff1d8", "#c29e79"],
        fabric: "solid",
    },
    Cut {
        id: "soda_shirt",
        label: "Bowling shirt",
        block: "uniform_shirt",
        panels: 1,
        collar: Some(("camp_shirt", 1)),
        dyes: ["#397f86", "#f8dfb0"],
        fabric: "solid",
    },
    Cut {
        id: "court_polo",
        label: "Racquet polo",
        block: "uniform_shirt",
        panels: 1,
        collar: Some(("camp_shirt", 1)),
        dyes: ["#df6553", "#ffd9a0"],
        fabric: "solid",
    },
    Cut {
        id: "field_polo",
        label: "Field polo",
        block: "uniform_shirt",
        panels: 1,
        collar: Some(("prison_top", 2)),
        dyes: ["#77785b", "#424831"],
        fabric: "solid",
    },
    Cut {
        id: "beat_top",
        label: "Beat club mock neck",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#e9b43d", "#975027"],
        fabric: "solid",
    },
    Cut {
        id: "terrace_shirt",
        label: "Terrace shirt",
        block: "uniform_shirt_long",
        panels: 1,
        collar: Some(("camp_shirt", 1)),
        dyes: ["#ffe6b3", "#a55f31"],
        fabric: "solid",
    },
    Cut {
        id: "heirloom_blouse",
        label: "Heirloom blouse",
        block: "uniform_shirt_long",
        panels: 1,
        collar: None,
        dyes: ["#f7eed7", "#b1875b"],
        fabric: "solid",
    },
    Cut {
        id: "plum_blouse",
        label: "Orchard wrap blouse",
        block: "prison_top",
        panels: 2,
        collar: None,
        dyes: ["#87284a", "#f1bd65"],
        fabric: "solid",
    },
    Cut {
        id: "posy_blouse",
        label: "Posy blouse",
        block: "uniform_shirt_long",
        panels: 1,
        collar: Some(("prison_top", 2)),
        dyes: ["#fff3d5", "#bf5744"],
        fabric: "sprig",
    },
    Cut {
        id: "island_shirt",
        label: "Island camp shirt",
        block: "uniform_shirt",
        panels: 1,
        collar: Some(("camp_shirt", 1)),
        dyes: ["#306fa9", "#bee6d5"],
        fabric: "hibiscus",
    },
];

pub(super) fn register(schema: &mut Value) {
    let choices = schema["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|f| f["id"] == "top")
        .unwrap()["choices"]
        .as_array_mut()
        .unwrap();
    for cut in CUTS {
        choices.push(json!({"id":cut.id,"name":cut.label}));
    }
    for cut in CUTS {
        let mut patterns = vec![cut.fabric];
        if super::is_bodice(cut.id) && !super::is_shirt(cut.id) {
            patterns.extend(["bouquet", "mosaic"].into_iter().filter(|&p| p != cut.fabric));
        }
        if crate::native_tailoring::shirting::trim(cut.id).is_some() {
            patterns.extend(crate::native_texture::SHIRT_PRINTS.iter().copied().filter(|&p| p != cut.fabric));
        }
        if cut.id == "crew_tee" {
            patterns.extend(["bands", "breton"]);
        }
        if cut.id.ends_with("_knit") && cut.fabric != "breton" {
            patterns.push("breton");
        }
        for pattern in ["knit", "rib", "jersey", "linen", "solid"] {
            if pattern != cut.fabric {
                patterns.push(pattern);
            }
        }
        schema["garments"].as_array_mut().unwrap().push(json!({
            "id":cut.id, "label":cut.label, "slot":"top", "patterns":patterns,
            "color":cut.dyes[0], "color2":cut.dyes[1]
        }));
    }
}

pub(super) fn block(id: &str) -> &str {
    if let Some(cut) = trades::design(id) {return cut.block;}
    CUTS.iter().find(|c| c.id == id).map_or(id, |c| c.block)
}

// Clone only the selected pieces. The mobile cache retains one copy of
// each source block regardless of the number of cuts that reference it.
pub(super) fn cut(bake: &Bake, id: &str, under_coat: bool) -> Option<Vec<Template>> {
    let source = bake.parts.get(block(id))?;
    let Some(cut) = CUTS.iter().find(|c| c.id == id) else {
        return Some(source.clone());
    };
    let mut pieces = source.get(..cut.panels)?.to_vec();
    if let Some((block, i)) = cut.collar {
        pieces.push(bake.parts.get(block)?.get(i)?.clone());
    }
    for (i, p) in pieces.iter_mut().enumerate() {
        p.name = format!("{id}_{i}");
        p.material = json!({"name":cut.label,"color":cut.dyes[0],"roughness":0.89,"metalness":0,"alpha":"opaque","doubleSided":true});
        if matches!(id, "regent_blouse" | "matinee_blouse" | "sundial_blouse" | "lilac_blouse") {
            p.material["defaultTrim"] = json!(cut.dyes[1]);
        }
        if i > 0 && matches!(id, "orchard_blouse" | "jive_blouse" | "sundial_blouse") {
            p.material["name"] = json!("Contrast rib");
            p.material["color"] = json!(cut.dyes[1]);
        }
        if let Some(trim) = super::pullover_trim(id).or_else(|| crate::native_tailoring::shirting::trim(id)) {
            p.material["defaultTrim"] = json!(trim);
            if i > 0 {
                p.material["name"] = json!("Contrast rib");
                p.material["color"] = json!(trim);
            }
        }
        if i > 0 && id == "varsity_top" {
            p.material["name"] = json!("Varsity rib");
        }
        if i > 0 && matches!(id, "polo_top" | "rugby_top" | "chore_shirt") {
            p.material["name"] = json!("Contrast rib");
            p.material["color"] = json!(if id == "chore_shirt" {
                "#284460"
            } else {
                "#f6e7c9"
            });
        }
        for [x, y, z] in &mut p.positions {
            let side = x.abs();
            // Work in neutral decimetres. Do not shorten the underlying
            // block where skin was removed by its occlusion mask.
            if i == 0 {
                let waist = (1. - ((*y - 2.4) / 1.7).abs()).max(0.);
                // Let knitted fabric pool above the waistband and cuffs.
                // Keep the neckline and the inside of the elbow on the block.
                let (blouse, sleeve) = match id {
                    "sunset_knit" => (0.046, 0.04),
                    "porch_knit" => (0.155, 0.06),
                    "scholar_knit" => (0.12, 0.045),
                    "links_knit" => (0.08, 0.07),
                    "cricket_knit" => (0.095, 0.11),
                    "fjord_knit" => (0.135, 0.24),
                    "harbour_knit" => (0.048, 0.04),
                    "campus_crew" => (0.112, 0.07),
                    "maple_knit" => (0.15, 0.28),
                    _ => (0., 0.),
                };
                if blouse > 0. {
                    let hem = if matches!(id, "porch_knit" | "sunset_knit") { 0. } else { ((2.7 - *y) / 1.12).clamp(0., 1.) * (2.55 - side).clamp(0., 1.) };
                    *y -= hem * 0.32;
                    *x *= 1. + hem * 0.048;
                    let along = (side - 1.91) * 0.64 + (4.95 - *y) * 0.77;
                    let gather = (1. - ((along - 2.4) / 1.6).powi(2)).max(0.)
                        * ((side - 2.05) / 0.82).clamp(0., 1.) * sleeve;
                    let outer = ((side - 1.91) * 0.77 + (*y - 4.95) * 0.64).max(0.);
                    *z += (*z - 0.18) * gather;
                    *x += x.signum() * outer * gather * 0.77;
                    *y += outer * gather * 0.64;
                }
                let ease = match id {
                    "lumber_shirt" => 0.11 * waist + 0.046,
                    "homestead_shirt" => 0.035 * waist,
                    "cabin_shirt" => 0.078 * waist + 0.065,
                    "ledger_shirt" => 0.023 * waist,
                    "harvest_blouse" => 0.08 * waist,
                    "meadow_blouse" => 0.075 * waist + 0.072 * (1.8 - *y).clamp(0.,1.),
                    "solstice_shirt" => 0.025 * waist,
                    "paisley_blouse" => 0.067 * waist + 0.031,
                    "poet_shirt" => 0.124 * waist + 0.037,
                    "soda_shirt" => 0.14 * (1. - ((*y - 1.82) / 2.8).abs()).max(0.),
                    "court_polo" => 0.046 * waist,
                    "field_polo" => 0.098 * waist,
                    "beat_top" => 0.028 * waist,
                    "terrace_shirt" => 0.054 * waist,
                    "heirloom_blouse" => 0.08 * waist,
                    "plum_blouse" => 0.032 * waist,
                    "posy_blouse" => 0.067 * waist,
                    "island_shirt" => 0.124 * waist,
                    "crew_tee" => 0.044 * waist,
                    _ if blouse > 0. => blouse * (0.74 * waist
                        + 0.55 * (1. - ((*y - 2.03) / 0.72).powi(2)).max(0.)),
                    "fisher_knit" => 0.092 * waist + 0.035,
                    "roll_neck" => 0.03 * waist,
                    "ski_knit" => 0.105 * waist,
                    "argyle_vest" => 0.055 + 0.053 * waist,
                    "cardigan" => 0.078 * waist + 0.14 * (2.35 - *y).clamp(0., 1.),
                    "rugby_top" => 0.064 * waist,
                    "polo_top" => 0.04 * waist,
                    "chore_shirt" => 0.065 * waist,
                    "gallery_blouse" => 0.034 * waist,
                    "varsity_top" => 0.06 * waist + 0.13 * (1.6 - *y).clamp(0., 1.),
                    _ => 0.,
                } * (2.6 - side).clamp(0., 1.);
                // A closed long coat holds loose shirting against the
                // chest. Limit the ease to that of a fitted button-down.
                let ease = if under_coat { ease.min(0.023 * waist) } else { ease };
                *x *= 1. + ease;
                *z += (*z - 0.32) * ease;
                if id == "cardigan" {
                    *y -= 0.16 * (2.3 - *y).clamp(0., 1.) * (2.5 - side).clamp(0., 1.);
                }
                if matches!(id, "fisher_knit" | "orchard_blouse") && side > 2.2 {
                    let puff = ((side - 2.2) * 1.4).sin().max(0.);
                    *z += (*z - 0.16) * 0.18 * puff;
                }
                if matches!(id, "regent_blouse" | "poet_shirt" | "paisley_blouse" | "posy_blouse" | "heirloom_blouse") {
                    // Bishop sleeve. Gather low, letting the cuff and the
                    // inside of the arm keep the block's skin clearance.
                    let along = (side - 1.91) * 0.64 + (4.95 - *y) * 0.77;
                    let (peak, amplitude) = match id {
                        "heirloom_blouse" => (1.11, 1.61),
                        "posy_blouse" => (2.42, 0.65),
                        "poet_shirt" => (1.95, 1.43),
                        "paisley_blouse" => (2.52, 0.89),
                        _ => (2.18, 1.),
                    };
                    let fullness = amplitude * (1. - ((along - peak) / 1.42).powi(2)).max(0.)
                        * ((side - 2.18) / 0.64).clamp(0., 1.);
                    let outer = ((side - 1.91) * 0.77 + (*y - 4.95) * 0.64).max(0.);
                    *x += x.signum() * outer * 0.24 * fullness;
                    *y += outer * 0.19 * fullness;
                    *z += (*z - 0.18) * 0.29 * fullness;
                }
                if matches!(id, "cameo_blouse" | "harvest_blouse") {
                    // Gather the upper sleeve into a puff above a narrow
                    // forearm. Preserve the inner seam against the ribs.
                    let along = (side - 1.91) * 0.64 + (4.95 - *y) * 0.77;
                    let puff = (1. - ((along - 0.58) / 0.91).powi(2)).max(0.)
                        * ((side - 1.63) / 0.6).clamp(0., 1.);
                    let radial = ((side - 1.91) * 0.77 + (*y - 4.95) * 0.64).max(0.);
                    *x += x.signum() * radial * 0.36 * puff;
                    *y += radial * 0.31 * puff;
                    *z += (*z - 0.14) * 0.37 * puff;
                }
                if id == "beat_top" && side < 1.12 {
                    let stand = ((*y - 5.64) * 1.86).clamp(0., 1.);
                    *y += 0.18 * stand;
                    *x *= 1. + 0.081 * stand;
                    *z += (*z - 0.18) * 0.14 * stand;
                }
                if matches!(id, "court_polo" | "field_polo" | "island_shirt") {
                    // Widen the outside seam without pulling the underarm in.
                    let edge = ((side - 1.95) * 1.3).clamp(0., 1.);
                    let ease = match id { "court_polo" => 0.06, "field_polo" => 0.14, _ => 0.22 };
                    *z += (*z - 0.17) * edge * ease;
                    *x += x.signum() * edge * ease * 0.51;
                }
                if id == "roll_neck" && side < 1.12 {
                    let roll = ((*y - 5.69) * 1.8).clamp(0., 1.);
                    *x *= 1. + 0.16 * roll;
                    *z += (*z - 0.2) * 0.16 * roll;
                    *y += 0.09 * roll;
                }
            } else if matches!(id, "jive_blouse" | "promenade_blouse" | "solstice_shirt" | "homestead_shirt" | "porch_knit") && i == 2 {
                *x *= if id == "solstice_shirt" { 1.28 } else { 1.14 };
                *y += 0.11;
                *z += (*z - 0.25) * 0.19;
            } else if cut.collar.is_some() && super::pullover_trim(id).is_some() {
                // Leave room for head tilt inside the stiff shirt collar.
                *x *= 1.18;
                *y += 0.095;
                *z += (*z - 0.25) * 0.32;
            } else if id == "terrace_shirt" {
                // A wide, downturned point framing the open neck.
                *x *= 1.27;
                *y += 0.12 - 0.18 * ((*z - 0.36) * 1.7).clamp(0., 1.);
                *z += (*z - 0.25) * 0.36;
            } else if cut.collar.is_some() && super::is_shirt(id) {
                *x *= 1.14;
                *y += 0.11;
                *z += (*z - 0.25) * 0.22;
            } else if cut.collar.is_some() {
                *z += 0.052;
                *y += 0.035;
            }
        }
    }
    Some(pieces)
}

/// A closed, long-sleeved jacket covers the shirt sleeves. Keep the full
/// placket, collar and lower hem visible through the opening. This mask uses
/// the authored coordinates so it is stable on raised arms and broad bodies.
pub(super) fn underneath_jacket(id: &str, parts: &mut [Template], open_coat: bool) {
    if block(id) == id
        && !(open_coat
            && matches!(
                id,
                "silk_blouse" | "uniform_shirt" | "uniform_shirt_long" | "camp_shirt" | "tank_top"
            ))
    {
        return;
    }
    for part in parts {
        let covered = |i: u32| {
            let [x, y, _] = part.positions[i as usize];
            let opening = 0.42 + 0.17 * (y - 3.6).max(0.);
            x.abs() > 1.83 || (y > 3.0 && x.abs() > opening)
        };
        let mut write = 0;
        for start in (0..part.indices.len()).step_by(3) {
            if !part.indices[start..start + 3].iter().copied().all(covered) {
                part.indices.copy_within(start..start + 3, write);
                write += 3;
            }
        }
        part.indices.truncate(write);
    }
}

pub(super) fn cut_part(part: &NativePart) -> bool {
    part.name
        .rsplit_once('_')
        .is_some_and(|(id, _)| block(id) != id)
}

// Preserve the original ordering through artwork placement. Afterwards
// discard masked vertices so the rig and GLB need only skin visible cloth.
pub(super) fn compact(part: &mut NativePart) {
    let mut remap = vec![u32::MAX; part.positions.len()];
    for &i in &part.indices {
        remap[i as usize] = 0;
    }
    let mut n = 0;
    for (i, index) in remap.iter_mut().enumerate() {
        if *index == u32::MAX {
            continue;
        }
        *index = n as u32;
        part.positions[n] = part.positions[i];
        part.refs[n] = part.refs[i];
        part.ref_weights[n] = part.ref_weights[i];
        part.uvs[n] = part.uvs[i];
        n += 1;
    }
    for i in &mut part.indices {
        *i = remap[*i as usize];
    }
    part.positions.truncate(n);
    part.refs.truncate(n);
    part.ref_weights.truncate(n);
    part.uvs.truncate(n);
}

// Heavy jersey bridges the chest and hangs down to the waistband. The fitted
// proxy otherwise follows each muscle independently, even through thick wool.
// Measure the front in the resident's own rest pose. Only lift cloth outwards,
// leaving the neck return, side seams and independently bound arms in place.
pub(super) fn drape_pullover(cloth: &mut NativePart, pattern: &[[f32; 3]]) {
    let mut waist = f32::NEG_INFINITY;
    let mut chest = f32::NEG_INFINITY;
    let mut span = 0f32;
    for (&[x, y, z], &[u, _, w]) in pattern.iter().zip(&cloth.positions) {
        if x.abs() > 1.38 || z < 0.68 {
            continue;
        }
        if (1.85..2.42).contains(&y) {
            waist = waist.max(w);
        } else if (3.35..4.78).contains(&y) {
            chest = chest.max(w);
            span = span.max(u.abs());
        }
    }
    if !waist.is_finite() || !chest.is_finite() || span < 0.1 {
        return;
    }
    for (&[x, y, z], [u, _, w]) in pattern.iter().zip(&mut cloth.positions) {
        if z < 0.43 || x.abs() > 1.86 {
            continue;
        }
        let edge = ((1.86 - x.abs()) / 0.72).clamp(0., 1.)
            * ((z - 0.43) / 0.50).clamp(0., 1.);
        let t = ((y - 1.69) / 2.41).clamp(0., 1.);
        let fall = ((5.43 - y) / 0.94).clamp(0., 1.);
        let crown = (0.08 * (t * std::f32::consts::PI).sin() + 0.06) * span;
        let desired = waist + (chest - waist) * t + crown - 0.31 * *u * *u / span;
        let gap = desired - *w;
        let lift = 0.5 * (gap + gap.hypot(span * 0.085));
        *w += lift * edge * edge * (3. - 2. * edge) * fall * fall * (3. - 2. * fall);
    }
}

// Give a turned cuff room for the heel of the hand, and allow the neck
// to tilt inside the collar. Apply this after the body-relative returns
// have been fitted, otherwise the opening pass erases the extra ease.
pub(super) fn ease_returns(part: &mut NativePart, neutral: &[[f32; 3]], normals: &[Vec3]) {
    let Some((id, section)) = part.name.rsplit_once('_') else { return };
    if id == "crew_tee" && section == "0" {
        // A standalone short sleeve needs ease over the turning upper arm.
        for (p, r) in part.positions.iter_mut().zip(&part.refs) {
            let i = r[0] as usize;
            let arm = ((neutral[i][0].abs() - 1.48) / 0.58).clamp(0., 1.);
            *p = (Vec3::from(*p) + normals[i] * (0.084 * arm)).to_array();
        }
    }
    if super::pullover_trim(id).is_none() { return; }
    let collar = (section == "1" && !matches!(id, "porch_knit" | "sunset_knit")) || section == "2";
    for (point, refs) in part.positions.iter_mut().zip(&part.refs) {
        let i = refs[0] as usize;
        let [x, y, _] = neutral[i];
        // Widen the sides of the neckline where the shoulder rolls under it.
        if collar || (section == "0" && y > 5.25 && x.abs() < 1.36) {
            let side = ((x.abs() - 0.42) / 0.4).clamp(0., 1.);
            point[0] += x.signum() * 0.065 * side * ((y - 5.25) / 0.32).clamp(0., 1.);
        }
        let lift = if collar {
            // The Links collar folds down over the chest. Keep its points
            // close to the shirt so a raised hand clears them.
            if id == "links_knit" {
                0.145 - 0.105 * ((neutral[i][2] - 0.35) / 0.45).clamp(0., 1.)
            } else { 0.145 }
        } else if section == "0" && y > 5.25 && x.abs() < 1.36 {
            0.105 * ((y - 5.25) / 0.32).clamp(0., 1.)
        } else if !matches!(id, "porch_knit" | "sunset_knit") && x.abs() > 3.36 {
            // Leave the wrist crease clear when a flat palm bends back.
            let end = ((x.abs() - 3.36) / 0.72).clamp(0., 1.);
            0.085 * end
        } else { continue };
        *point = (Vec3::from(*point) + normals[i] * lift).to_array();
    }
}
