//! Body-bound coats. The source panels supply the bindings and occlusion;
//! only the chosen cut is copied into the current character.
use super::*;
pub(crate) mod reduced;

const HIGH: &str = "techwear_jacket";
const SHORT: &str = "suit_jacket";
const OPEN: &str = "oversized_tee";
const LONG: &str = "overcoat";

struct Coat {
    id: &'static str,
    label: &'static str,
    block: &'static str,
    fabric: &'static str,
    base: &'static str,
    trim: &'static str,
    ease: f32,
    sleeve: f32,
    hem: f32,
}

#[rustfmt::skip]
const COATS:&[Coat]=&[
    Coat{id:"letter_jacket",label:"Varsity jacket",block:HIGH,fabric:"jersey",base:"#9b2539",trim:"#f8e1b9",ease:0.092,sleeve:0.075,hem:0.02},
    Coat{id:"bomber_jacket",label:"Flight jacket",block:HIGH,fabric:"nappa",base:"#274c90",trim:"#94bfec",ease:0.16,sleeve:0.32,hem:0.12},
    Coat{id:"track_jacket",label:"Track jacket",block:HIGH,fabric:"jersey",base:"#1e3656",trim:"#c73146",ease:0.053,sleeve:0.11,hem:0.32},
    Coat{id:"windbreaker",label:"Windbreaker",block:HIGH,fabric:"techwear",base:"#ce397d",trim:"#26c3ba",ease:0.138,sleeve:0.36,hem:0.06},
    Coat{id:"moto_jacket",label:"Moto jacket",block:HIGH,fabric:"nappa",base:"#252a32",trim:"#d9a34d",ease:0.072,sleeve:0.11,hem:-0.08},
    Coat{id:"fleece_jacket",label:"Fleece jacket",block:HIGH,fabric:"knit",base:"#6c394f",trim:"#f1c878",ease:0.172,sleeve:0.34,hem:0.16},
    Coat{id:"trucker_jacket",label:"Denim jacket",block:SHORT,fabric:"denim",base:"#4875a2",trim:"#f5c27b",ease:0.04,sleeve:0.087,hem:-0.62},
    Coat{id:"cropped_denim",label:"Cropped denim jacket",block:SHORT,fabric:"denim",base:"#365f91",trim:"#efb96b",ease:0.028,sleeve:0.065,hem:-1.08},
    Coat{id:"safari_jacket",label:"Safari jacket",block:SHORT,fabric:"linen",base:"#b58b4c",trim:"#4c6040",ease:0.103,sleeve:0.13,hem:-0.14},
    Coat{id:"cord_jacket",label:"Corduroy jacket",block:SHORT,fabric:"rib",base:"#996136",trim:"#edb177",ease:0.056,sleeve:0.125,hem:-0.29},
    Coat{id:"dinner_jacket",label:"Midnight dinner jacket",block:SHORT,fabric:"suiting",base:"#222540",trim:"#0e1023",ease:-0.012,sleeve:0.054,hem:0.06},
    Coat{id:"regatta_blazer",label:"Boating blazer",block:SHORT,fabric:"linen",base:"#fff1ce",trim:"#223959",ease:0.038,sleeve:0.097,hem:-0.30},
    Coat{id:"club_blazer",label:"Club blazer",block:SHORT,fabric:"suiting",base:"#1e3458",trim:"#e8ba61",ease:0.082,sleeve:0.09,hem:0.13},
    Coat{id:"hacking_jacket",label:"Country tweed",block:SHORT,fabric:"tweed",base:"#84604c",trim:"#50302a",ease:0.054,sleeve:0.078,hem:-0.08},
    Coat{id:"mod_blazer",label:"Carnaby blazer",block:SHORT,fabric:"suiting",base:"#65334e",trim:"#ddb8a8",ease:-0.025,sleeve:0.048,hem:-0.57},
    Coat{id:"bellhop_jacket",label:"Hotel jacket",block:SHORT,fabric:"suiting",base:"#a82033",trim:"#edbf62",ease:0.007,sleeve:0.12,hem:-0.86},
    Coat{id:"power_blazer",label:"Peak blazer",block:SHORT,fabric:"suiting",base:"#9a285a",trim:"#edbc8d",ease:-0.028,sleeve:0.065,hem:-0.13},
    Coat{id:"yard_jacket",label:"Workshop jacket",block:SHORT,fabric:"workwear",base:"#3a566b",trim:"#e6ad48",ease:0.095,sleeve:0.165,hem:0.25},
    Coat{id:"pea_coat",label:"Peacoat",block:LONG,fabric:"suiting",base:"#1c3b50",trim:"#dca65e",ease:0.084,sleeve:0.14,hem:-2.04},
    Coat{id:"lab_coat",label:"Lab coat",block:LONG,fabric:"linen",base:"#dedfe5",trim:"#4b8c99",ease:0.034,sleeve:0.02,hem:-0.43},
    Coat{id:"duffle_coat",label:"Duffle coat",block:LONG,fabric:"workwear",base:"#bb5c27",trim:"#f7dcb6",ease:0.12,sleeve:0.19,hem:-1.18},
    Coat{id:"guild_coat",label:"Alchemist coat",block:LONG,fabric:"damask",base:"#45364b",trim:"#d4a050",ease:0.025,sleeve:0.11,hem:0.51},
    Coat{id:"rain_mac",label:"Rain mac",block:LONG,fabric:"solid",base:"#d7a52f",trim:"#315d71",ease:0.142,sleeve:0.23,hem:-0.76},
    Coat{id:"field_coat",label:"Field coat",block:LONG,fabric:"tweed",base:"#59634a",trim:"#d5b777",ease:0.108,sleeve:0.16,hem:-0.33},
    Coat{id:"pearl_cardigan",label:"Pearl cardigan",block:OPEN,fabric:"rib",base:"#a84c63",trim:"#ffe2b9",ease:0.032,sleeve:0.025,hem:0.},
    Coat{id:"festival_denim",label:"Festival denim jacket",block:OPEN,fabric:"denim",base:"#355d92",trim:"#ebbd73",ease:0.043,sleeve:0.16,hem:0.},
    Coat{id:"primrose_cardigan",label:"Primrose cardigan",block:OPEN,fabric:"knit",base:"#816597",trim:"#ffdd8c",ease:0.055,sleeve:0.14,hem:0.},
    Coat{id:"petal_bolero",label:"Petal bolero",block:OPEN,fabric:"linen",base:"#f9ebcc",trim:"#c68638",ease:0.044,sleeve:0.23,hem:0.},
    Coat{id:"gala_bolero",label:"Gala bolero",block:OPEN,fabric:"damask",base:"#202845",trim:"#e8b752",ease:0.025,sleeve:0.064,hem:0.},
    Coat{id:"open_cardigan",label:"Fireside cardigan",block:OPEN,fabric:"rib",base:"#26315c",trim:"#daa657",ease:0.066,sleeve:0.16,hem:-0.65},
    Coat{id:"linen_overshirt",label:"Linen overshirt",block:OPEN,fabric:"linen",base:"#a75742",trim:"#ebbb95",ease:0.048,sleeve:0.07,hem:-0.39},
    Coat{id:"field_overshirt",label:"Survey shirt",block:OPEN,fabric:"workwear",base:"#506649",trim:"#daaf74",ease:0.083,sleeve:0.09,hem:-0.19},
    Coat{id:"marina_cardigan",label:"Marina knit",block:OPEN,fabric:"knit",base:"#226475",trim:"#fff0ce",ease:0.078,sleeve:0.21,hem:-1.00},
    Coat{id:"campus_cardigan",label:"College cardigan",block:OPEN,fabric:"jersey",base:"#70253d",trim:"#ebc382",ease:0.12,sleeve:0.22,hem:-0.51},
    Coat{id:"trail_shirt",label:"Trail overshirt",block:OPEN,fabric:"denim",base:"#30527b",trim:"#f3c683",ease:0.018,sleeve:0.08,hem:-0.76},
    Coat{id:"veranda_cardigan",label:"Veranda cardigan",block:OPEN,fabric:"knit",base:"#23637a",trim:"#874326",ease:0.047,sleeve:0.074,hem:-0.47},
    Coat{id:"rally_jacket",label:"Rally jacket",block:OPEN,fabric:"linen",base:"#c28242",trim:"#75452c",ease:0.047,sleeve:0.074,hem:-0.47},
    Coat{id:"engineer_coat",label:"Engineer’s coat",block:OPEN,fabric:"workwear",base:"#263453",trim:"#dda453",ease:0.047,sleeve:0.074,hem:0.34},
    Coat{id:"clinic_coat",label:"Clinic coat",block:OPEN,fabric:"linen",base:"#c5e2da",trim:"#287276",ease:0.038,sleeve:0.045,hem:0.52},
    Coat{id:"studio_smock",label:"Painter’s smock",block:OPEN,fabric:"denim",base:"#354570",trim:"#e58d57",ease:0.118,sleeve:0.21,hem:0.11},
    Coat{id:"harbor_hoodie",label:"Harbour zip hoodie",block:OPEN,fabric:"jersey",base:"#243662",trim:"#ffe7c3",ease:0.103,sleeve:0.19,hem:-0.29},
    Coat{id:"lilac_hoodie",label:"Lilac crop hoodie",block:OPEN,fabric:"knit",base:"#af8cd9",trim:"#fff5ea",ease:0.077,sleeve:0.25,hem:-1.16},
    Coat{id:"courier_hoodie",label:"Courier zip hoodie",block:OPEN,fabric:"jersey",base:"#304d99",trim:"#e9edff",ease:0.057,sleeve:0.082,hem:-0.42},
    Coat{id:"campus_hoodie",label:"Varsity zip hoodie",block:OPEN,fabric:"jersey",base:"#116057",trim:"#ffbc51",ease:0.139,sleeve:0.30,hem:-0.59},
    Coat{id:"playground_hoodie",label:"Playground pullover",block:HIGH,fabric:"jersey",base:"#87213a",trim:"#fff4de",ease:0.119,sleeve:0.24,hem:0.15},
    Coat{id:"arcade_anorak",label:"Arcade half zip",block:HIGH,fabric:"solid",base:"#ed5692",trim:"#30cbbd",ease:0.15,sleeve:0.33,hem:0.04},
    Coat{id:"summit_parka",label:"Summit parka",block:HIGH,fabric:"solid",base:"#dc7822",trim:"#23435c",ease:0.184,sleeve:0.39,hem:0.32},
];

fn design(id: &str) -> Option<&'static Coat> {
    COATS.iter().find(|cut| cut.id == id)
}
pub(crate) fn open(id: &str) -> bool {
    design(id).is_some_and(|coat| coat.block == OPEN)
}
pub(crate) fn bound_cuffs(id: &str) -> bool {
    cropped(id) || (open(id) && hoods::hooded(id))
}
pub(crate) fn cropped(id: &str) -> bool {
    matches!(
        id,
        "festival_denim" | "pearl_cardigan" | "primrose_cardigan" | "petal_bolero" | "gala_bolero"
    )
}

// The seam and its embroidered edge share a pattern-space curve. Leave
// room for the dress waist and let the bolero sweep up around the bust.
pub(crate) fn opening(id: &str, y: f32) -> f32 {
    let roll = ((y - 4.8) / 1.45).clamp(0., 1.);
    let scoop = (1. - y / 2.8).clamp(0., 1.).powi(2);
    match id {
        "pearl_cardigan" => 0.36 + 0.38 * roll + 0.12 * scoop,
        "festival_denim" => 0.62 + 0.26 * roll + 0.08 * scoop,
        "primrose_cardigan" => 0.46 + 0.23 * roll + 0.25 * scoop,
        "petal_bolero" => 0.56 + 0.24 * roll + 0.65 * scoop,
        _ => 0.49 + 0.37 * roll + 0.48 * scoop,
    }
}
pub(crate) fn has_tails(id: &str) -> bool {
    design(id).is_some_and(|coat| coat.block == LONG)
}
pub(crate) fn fastened(id: &str) -> bool {
    design(id).is_some_and(|coat| coat.block == HIGH)
}
pub(crate) fn trim(id: &str) -> Option<&'static str> {
    design(id).map(|c| c.trim)
}
pub(crate) fn block(id: &str) -> &str {
    design(id).map_or_else(|| separates::block(id), |c| c.block)
}
pub(super) fn register(schema: &mut Value) {
    let choices = schema["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|f| f["id"] == "jacket")
        .unwrap()["choices"]
        .as_array_mut()
        .unwrap();
    for c in COATS {
        choices.push(json!({"id":c.id,"name":c.label}));
    }
    for c in COATS {
        let mut patterns = vec![c.fabric];
        if matches!(c.id, "linen_overshirt" | "field_overshirt" | "trail_shirt") {
            patterns.extend(["tartan", "windowpane", "buffalo"]);
        }
        for p in ["suiting", "denim", "linen", "leather", "rib", "solid"] {
            if p != c.fabric {
                patterns.push(p);
            }
        }
        let dye = match c.id {
            "pearl_cardigan" => "#bd6376",
            "festival_denim" => "#a6cbed",
            "primrose_cardigan" => "#a08ab4",
            "petal_bolero" => "#eadabc",
            "gala_bolero" => "#384566",
            "veranda_cardigan" => "#397a8b",
            "open_cardigan" => "#415183",
            "marina_cardigan" => "#487c85",
            "yard_jacket" => "#566878",
            "hacking_jacket" => "#b39575",
            "engineer_coat" => "#37486a",
            "clinic_coat" => "#a7cec8",
            "studio_smock" => "#54668c",
            "duffle_coat" => "#d17b44",
            "guild_coat" => "#635167",
            "windbreaker" => "#e45092",
            id if hoods::hooded(id) => c.base,
            _ => c.trim,
        };
        schema["garments"].as_array_mut().unwrap().push(json!({
            "id":c.id,"label":c.label,"slot":"jacket","patterns":patterns,"color":c.base,"color2":dye
        }));
    }
}

// Signed distance across the turned points, in the same pattern space
// for the fitted cloth and the printed seam. Positive is inside the fold.
pub(crate) fn linen_collar(band: f32, y: f32) -> f32 {
    let rise = y - 5.68;
    let inner = 0.39 - 0.65 * rise;
    let outer = 0.39 + 0.34 * rise;
    (band - inner).min(outer - band).min(6.36 - y + 0.20 * band)
}

pub(super) fn cut(bake: &Bake, id: &str, inset_sleeves: bool) -> Option<Vec<Template>> {
    let Some(c) = design(id) else {
        return separates::cut(bake, id);
    };
    // The original last piece on both lapelled blocks is the suit's
    // button set. New fastenings are placed on the garment's own front.
    let mut parts = bake
        .parts
        .get(c.block)?
        .get(..if c.block == LONG { 3 } else { 1 })?
        .to_vec();
    for (i, p) in parts.iter_mut().enumerate() {
        p.name = format!("{id}_{i}");
        p.material = json!({"name":c.label,"color":c.base,"roughness":if c.fabric=="nappa"{0.48}else{0.82},"alpha":"opaque","doubleSided":true});
        for [x, y, z] in &mut p.positions {
            let side = x.abs();
            let body = (2.45 - side).clamp(0., 1.);
            let waist = (1. - ((*y - 2.3) / 2.8).abs()).max(0.);
            let rib = if c.block == HIGH {
                ((*y - 0.86) * 2.1).clamp(0., 1.)
            } else {
                1.
            };
            let ease = c.ease * waist * body * rib;
            *x *= 1. + ease;
            *z += (*z - 0.29) * ease;
            if c.block == OPEN {
                *y -= c.hem * ((1.75 - *y) / 2.45).clamp(0., 1.);
                let fullness = 1. + c.sleeve * (side - 1.8).clamp(0., 1.);
                *z = 0.14 + (*z - 0.14) * fullness;
                continue;
            }
            if c.block == LONG && i > 0 {
                // Tail panels include their own bound edging. Transform both
                // around the same seam, keeping the attachment row fixed.
                let down = ((0.55 - *y) / 4.84).clamp(0., 1.);
                *y -= c.hem * down;
                let flare = match id {
                    "guild_coat" => 0.28 * down * down,
                    "duffle_coat" => 0.125 * down,
                    "lab_coat" => 0.08 * down,
                    _ => 0.043 * down,
                };
                *x *= 1. + flare;
                *z += (*z - 0.2) * flare;
                continue;
            }
            if c.block != LONG {
                let drop = ((2.4 - *y) / if c.block == HIGH { 1.57 } else { 2.59 }).clamp(0., 1.);
                *y -= c.hem * drop * body;
            }
            // Vary the shoulder line without moving the cuff or the lapel seam.
            if matches!(id, "club_blazer" | "mod_blazer" | "bellhop_jacket") {
                let shoulder = (1. - ((side - 1.81) / 0.91).powi(2)).max(0.)
                    * ((*y - 4.45) / 1.02).clamp(0., 1.);
                let (lift, span) = match id {
                    "club_blazer" => (0.15, 0.12),
                    "mod_blazer" => (0.07, -0.042),
                    _ => (0.21, 0.06),
                };
                *y += shoulder * lift;
                *x += shoulder * span * x.signum();
            }
            if id == "power_blazer" {
                let shoulder =
                    (1. - ((side - 1.75) / 0.83).abs()).max(0.) * ((*y - 4.7) / 1.12).clamp(0., 1.);
                *y += 0.27 * shoulder;
                *x += x.signum() * 0.155 * shoulder;
            }
            if c.block == HIGH {
                let collar = ((*y - 5.79) / 0.5).clamp(0., 1.) * (1.43 - side).clamp(0., 1.);
                *y += collar
                    * match id {
                        "letter_jacket" | "playground_hoodie" | "arcade_anorak" => -0.29,
                        "track_jacket" => -0.09,
                        "windbreaker" => -0.04,
                        _ => -0.14,
                    };
                *z += (*z - 0.23) * collar * 0.78;
                *x *= 1. + collar * 0.49;
            }
            // Inflate around the sloping arm axis instead of the origin.
            let puff =
                c.sleeve * ((side - 2.1) * 1.6).clamp(0., 1.) * ((4.35 - side) * 2.5).clamp(0., 1.);
            *z += (*z - (0.16 + 1.04 * (side - 2.96).max(0.))) * puff;
            let normal = (*y - (7.36 - 1.16 * side)) * puff * 0.46;
            *y += normal;
            *x += normal * x.signum();
        }
    }
    if inset_sleeves {
        // The folded outer sleeve overlaps a slimmer inset. Keep its
        // forearm anchors so elbow flexion and wrist turns remain independent
        // of the upper sleeve. The cut follows the slanted upper arm.
        let mut inset = bake.parts.get("uniform_shirt_long")?.first()?.clone();
        inset.name = format!("{id}_1");
        inset.material = parts[0].material.clone();
        inset.indices = inset.indices.chunks_exact(3).filter(|tri| {
            tri.iter().any(|&i| {
                let [x, y, _] = inset.positions[i as usize];
                x.abs() > 2.02 && (x.abs() - 2.81) * 0.65 - (y - 3.79) * 0.75 > -0.84
            })
        }).flatten().copied().collect();
        parts.push(inset);
    }
    Some(parts)
}

pub(crate) fn long_sleeves(id: &str) -> bool {
    matches!(id, "engineer_coat" | "clinic_coat" | "rally_jacket" | "veranda_cardigan" | "festival_denim" | "courier_hoodie")
}

pub(crate) fn workcoat(id: &str) -> bool {
    long_sleeves(id) || id == "studio_smock"
}

// Discard the covered region only in the assembled garment. Preserve
// attached skirts and tunic tails that extend below the jacket.
pub(crate) fn covered_by_open_front([x, y, z]: [f32; 3], short: bool) -> bool {
    if short {
        // Leave a full skirt-facing edge and taper the exposed shirt to
        // the opening above it, clear of the moving underside of each arm.
        let scoop = ((3.05 - y) / 0.98).clamp(0., 1.);
        let edge = 0.86 + 0.44 * scoop + 0.32 * (y - 4.2).max(0.);
        return (y > 2.05 || x.abs() > 2.1) && (z < 0.22 || x.abs() > edge);
    }
    y > 0.1 && (z < 0.20 || x.abs() > 1.07 + 0.17 * (y - 4.2).max(0.))
}

// The long coat only exposes a narrow V. End the shirt just behind
// its lapels so that the upper arm cannot carry a hidden shoulder or
// rear collar through the facing. The closed waist covers the lower
// placket, even when the torso folds. Cut in the neutral shirt block
// before fitting the body and finding the visible layer clearance.
pub(super) fn tuck_behind_lapels(parts: &mut Vec<Template>) {
    for panel in parts.iter_mut() {
        panel.indices = panel.indices.chunks_exact(3).filter(|tri| {
            tri.iter().all(|&i| {
                let [x, y, z] = panel.positions[i as usize];
                y >= 3.25 && z > 0.62 && x.abs() < 0.66 + 0.10 * (y - 3.9)
            })
        }).flatten().copied().collect();
    }
    parts.retain(|p| !p.indices.is_empty());
}

pub(super) fn under_shell(parts: &mut Vec<Template>, closed: bool, open: bool, short: bool, workcoat: bool, camp: bool) {
    if closed && parts.iter().all(|p| p.positions.iter().all(|v| v[1] > 0.)) {
        parts.clear();
        return;
    }
    for part in parts.iter_mut() {
        // Lay the ends of the separate camp collar inside the lapels.
        if workcoat && camp && part.name.ends_with("_1") {
            for p in &mut part.positions {
                p[0] *= if part.name == "workshop_vest_1" { 0.69 } else { 0.81 };
            }
        }
        let covered = |i: u32| {
            let [x, y, z] = part.positions[i as usize];
            if workcoat && y > 1.3 && x.abs() > 0.8 + 0.16 * (y - 4.45).max(0.) {
                return true;
            }
            if open {
                return covered_by_open_front([x, y, z], short);
            }
            if y < 0.92 {
                return false;
            }
            closed || z < 0.28 || x.abs() > 0.31 + 0.19 * (y - 2.25).max(0.)
        };
        let mut write = 0;
        for start in (0..part.indices.len()).step_by(3) {
            if !part.indices[start..start + 3].iter().copied().all(covered) {
                part.indices.copy_within(start..start + 3, write);
                write += 3;
            }
        }
        part.indices.truncate(write);
        if write > 0 {
            part.material["studioTucked"] = json!(true);
        }
    }
    parts.retain(|p| !p.indices.is_empty());
}

// Thigh and pelvis anchors move by different amounts on exaggerated bodies.
// Recover the cut's lower edge from the fitted band's mean height, fading
// to the existing fit above the hips. Keep each vertex's motion binding.
pub(super) fn level_hems(parts: &mut [NativePart], bake: &Bake) {
    for part in parts {
        let Some(cut) = part.name.strip_suffix("_0").and_then(design) else {
            continue;
        };
        if matches!(cut.block, LONG | OPEN) {
            continue;
        }
        let Some(block) = bake.parts.get(cut.block).and_then(|p| p.first()) else {
            continue;
        };
        let edge = if cut.block == HIGH { 0.8 } else { -0.24 };
        let mut sum = 0.;
        let mut count = 0;
        for (p, q) in part.positions.iter().zip(&block.positions) {
            if q[1] < edge + 0.18 {
                sum += p[1] - (q[1] - edge);
                count += 1;
            }
        }
        if count == 0 {
            continue;
        }
        let base = sum / count as f32;
        for (p, q) in part.positions.iter_mut().zip(&block.positions) {
            // The wrist rib can be as low as the hem. Keep it centred on
            // the forearm when widening the track jacket around the hips.
            if cut.id == "track_jacket" && q[0].abs() > 2.45 {
                continue;
            }
            let d = q[1] - edge;
            let blend = (1. - d / 1.24).clamp(0., 1.);
            p[1] += (base + d * 0.94 - p[1]) * blend;
            // Shape the leading edges after levelling the waist so the
            // curved fronts survive both short and long torso adjustments.
            if matches!(cut.id, "dinner_jacket" | "regatta_blazer" | "mod_blazer") {
                let reach = if cut.id == "mod_blazer" { 0.54 } else { 0.91 };
                let round = (1. - q[0].abs() / reach).max(0.).powi(2);
                let height = match cut.id {
                    "regatta_blazer" => 0.26,
                    "mod_blazer" => 0.19,
                    _ => 0.47,
                };
                p[1] += height * round * blend * (q[2] - 0.24).clamp(0., 1.);
            }
            // Allow for the waist of the trousers under a level band. The
            // longer track jacket closes lower down across the hips.
            let width = match cut.id {
                "track_jacket" => 0.29,
                "playground_hoodie" | "arcade_anorak" | "summit_parka" => 0.185,
                "yard_jacket" => 0.10,
                _ if cut.block == HIGH => 0.103,
                _ => 0.064,
            };
            let rise = if cut.id == "track_jacket" { 2.3 } else { 1.70 };
            let spread = width * (1. - d / rise).clamp(0., 1.);
            p[0] *= 1. + spread;
            p[2] *= 1. + spread;
            if cut.id == "track_jacket" && q[2] > 0. {
                // The front hem rides up as the thigh folds into a sprint.
                p[1] += 0.32 * blend * q[2].clamp(0., 1.);
            }
        }
    }
}

// The long block is an open 73-column sheet with 25 rows and a separate
// six-sided cord. Refit the tail after layer separation, which otherwise
// pushes the hem onto individual knees. Follow both legs through the back
// vent and keep each front edge with its own leg.
pub(super) fn drape(parts: &mut [NativePart], layers: &[u8], styles: &Value) -> Result<(), String> {
    use std::f32::consts::TAU;
    const N: usize = 73;
    const ROWS: usize = 25;
    let Some(index) = parts.iter().position(|p| {
        p.name
            .strip_suffix("_1")
            .and_then(design)
            .is_some_and(|c| c.block == LONG)
    }) else {
        return Ok(());
    };
    let Some(cut) = parts[index].name.strip_suffix("_1").and_then(design) else {
        return Ok(());
    };
    let (before, tail_and_edge) = parts.split_at_mut(index);
    let Some((tail, rest)) = tail_and_edge.split_first_mut() else {
        return Ok(());
    };
    let Some((edge, others)) = rest.split_first_mut() else {
        return Ok(());
    };
    if tail.positions.len() != N * ROWS
        || edge.positions.len() != (N + 2 * ROWS) * 6
        || [&*tail, &*edge]
            .iter()
            .any(|p| p.refs.len() != p.positions.len() || p.ref_weights.len() != p.positions.len())
    {
        return Err(format!("Invalid coat panels or bindings for {}", cut.id));
    }
    let top = &tail.positions[..N];
    let y = top.iter().map(|p| p[1]).sum::<f32>() / N as f32;
    let end = tail.positions[(ROWS - 1) * N..]
        .iter()
        .map(|p| p[1])
        .sum::<f32>()
        / N as f32;
    let h = y - end;
    let w = top.iter().map(|p| p[0].abs()).fold(0., f32::max);
    if w <= 0. || h <= 0. {
        return Ok(());
    }
    let mut width = w;
    let mut front = 0.71 * w;
    let mut back = 0.83 * w;
    // Use the fitted inner garment, including a flared skirt if present.
    for (k, part) in before
        .iter()
        .chain(std::iter::once(&*tail))
        .chain(std::iter::once(&*edge))
        .chain(others.iter())
        .enumerate()
    {
        if !matches!(layers[k], 1 | 2) {
            continue;
        }
        for &[x, py, z] in &part.positions {
            if py > end - 0.12 && py < y + 0.08 {
                width = width.max(x.abs() + 0.10);
                front = front.max(z + 0.13);
                back = back.max(-z + 0.13);
            }
        }
    }
    let anchors: Vec<_> = tail
        .refs
        .chunks_exact(N)
        .map(|r| [r[18][0], r[54][0]])
        .collect();
    let (flare, gap) = match cut.id {
        "guild_coat" => (0.22, 0.54),
        "lab_coat" => (0.085, 0.31),
        "duffle_coat" => (0.12, 0.14),
        _ => (0.045, 0.11),
    };
    for i in 1..ROWS {
        let t = i as f32 / (ROWS - 1) as f32;
        let fall = (t * 3.7).min(1.);
        let row = ((i as f32 * h / (h - cut.hem).max(0.5)).round() as usize).min(ROWS - 1);
        for j in 0..N {
            let v = i * N + j;
            let u = j as f32 / (N - 1) as f32;
            let a = TAU * u + (0.012 + gap * t.powf(1.4)) * (1. - 2. * u);
            let (s, c) = a.sin_cos();
            let fold = 0.038 * (a * 9.).cos() * t * t;
            let fullness = 1. + flare * t + fold;
            let radius = w + (width - w) * t.sqrt();
            let point = Vec3::new(
                radius * fullness * s,
                y - h * t,
                if c > 0. {
                    front * fullness * c.sqrt()
                } else {
                    -back * fullness * (-c).sqrt()
                },
            );
            let original = Vec3::from_array(tail.positions[v]);
            let mut p = original.lerp(point, fall);
            p.y = point.y;
            tail.positions[v] = p.to_array();
            let bias = ((TAU * u).sin() * 1.65).clamp(-1., 1.);
            let side = if u < 0.25 {
                1.
            } else if u > 0.75 {
                0.
            } else {
                0.5 + 0.25 * bias * (3. - bias * bias)
            };
            let blend = (t * 2.4).min(1.);
            tail.refs[v] = [anchors[row][0], anchors[row][1], tail.refs[v][0]];
            tail.ref_weights[v] = [side * blend, (1. - side) * blend, 1. - blend];
        }
    }
    for ring in 0..N + 2 * ROWS {
        let (anchor, axis) = if ring < N {
            let a = TAU * ring as f32 / (N - 1) as f32;
            ((ROWS - 1) * N + ring, Vec3::new(a.sin(), 0., a.cos()))
        } else {
            let n = ring - N;
            ((n % ROWS) * N + if n < ROWS { 0 } else { N - 1 }, Vec3::X)
        };
        let cross = if ring < N { Vec3::Y } else { Vec3::Z };
        for k in 0..6 {
            let i = ring * 6 + k;
            let (s, c) = (TAU * k as f32 / 6.).sin_cos();
            let radius = if cut.id == "guild_coat" { 0.054 } else { 0.029 };
            edge.positions[i] = (Vec3::from_array(tail.positions[anchor])
                + radius * (axis * c + cross * s))
                .to_array();
            edge.refs[i] = tail.refs[anchor];
            edge.ref_weights[i] = tail.ref_weights[anchor];
        }
    }
    if matches!(
        styles[cut.id]["finish"].as_str(),
        Some("tailored" | "contrast")
    ) {
        let tint = styles[cut.id]["trimColor"].as_str().unwrap_or(cut.trim);
        edge.material = json!({"name":"Bound coat edge","color":tint,"studioAccent":true,"doubleSided":true,"roughness":0.64,"alpha":"opaque"});
    }
    Ok(())
}
