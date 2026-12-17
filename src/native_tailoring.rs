//! Tailoring artwork is placed in neutral garment space, then bound to the
//! fitted front panel. The original cloth UVs and repeating weave stay intact.
mod coats;
mod dresses;
mod pullovers;
pub(crate) mod shirting;
mod trades;
use crate::native_wardrobe::outerwear;
use crate::{ara::rgb, native_character::NativePart};
use bevy::{
    asset::RenderAssetUsages,
    prelude::Image,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use serde_json::{Value, json};

pub const TOPS: &[&str] = &[
    "pastry_apron",
    "florist_apron",
    "cafe_apron",
    "forge_apron",
    "inn_apron",
    "bakery_apron",
    "chef_jacket",
    "steward_jacket",
    "patrol_shirt",
    "signal_shirt",
    "watch_vest",
    "porter_vest",
    "supper_vest",
    "workshop_vest",
    "cable_vest",
    "golf_vest",
    "banker_vest",
    "club_vest",
    "wayfinder_vest",
    "ranger_vest",
    "fairisle_vest",
    "orange_puffer_vest",
    "alpine_puffer_vest",
    "orchard_puffer_vest",
    "tide_puffer_vest",
    "y_braces",
    "cross_braces",
    "rail_bib",
    "garden_bib",
    "paint_bib",
    "beach_bib",
    "regent_blouse",
    "matinee_blouse",
    "sundial_blouse",
    "lilac_blouse",
    "cameo_blouse",
    "deco_blouse",
    "orchard_blouse",
    "promenade_blouse",
    "jive_blouse",
    "mod_blouse",
    "gallery_blouse",
    "crew_tee",
    "sunset_knit",
    "porch_knit",
    "scholar_knit",
    "links_knit",
    "cricket_knit",
    "fjord_knit",
    "harbour_knit",
    "campus_crew",
    "maple_knit",
    "fisher_knit",
    "roll_neck",
    "ski_knit",
    "argyle_vest",
    "cardigan",
    "rugby_top",
    "polo_top",
    "chore_shirt",
    "henley",
    "varsity_top",
    "camp_shirt",
    "silk_blouse",
    "fatigue_shirt",
    "uniform_shirt",
    "uniform_shirt_long",
    "techwear_jacket",
    "tunic",
    "long_tunic",
    "ankara_gown",
    "peplum_top",
    "oversized_tee",
    "tank_top",
    "thobe",
    "lumber_shirt",
    "homestead_shirt",
    "cabin_shirt",
    "ledger_shirt",
    "harvest_blouse",
    "meadow_blouse",
    "solstice_shirt",
    "paisley_blouse",
    "poet_shirt",
    "soda_shirt",
    "court_polo",
    "field_polo",
    "beat_top",
    "terrace_shirt",
    "heirloom_blouse",
    "plum_blouse",
    "posy_blouse",
    "island_shirt",
];
pub const JACKETS: &[&str] = &[
    "suit_jacket",
    "overcoat",
    "letter_jacket",
    "bomber_jacket",
    "track_jacket",
    "windbreaker",
    "moto_jacket",
    "fleece_jacket",
    "trucker_jacket",
    "cropped_denim",
    "safari_jacket",
    "cord_jacket",
    "dinner_jacket",
    "regatta_blazer",
    "club_blazer",
    "hacking_jacket",
    "mod_blazer",
    "bellhop_jacket",
    "power_blazer",
    "yard_jacket",
    "pea_coat",
    "lab_coat",
    "duffle_coat",
    "guild_coat",
    "rain_mac",
    "field_coat",
    "pearl_cardigan",
    "festival_denim",
    "primrose_cardigan",
    "petal_bolero",
    "gala_bolero",
    "open_cardigan",
    "linen_overshirt",
    "field_overshirt",
    "rally_jacket",
    "veranda_cardigan",
    "marina_cardigan",
    "campus_cardigan",
    "trail_shirt",
    "harbor_hoodie",
    "lilac_hoodie",
    "campus_hoodie",
    "courier_hoodie",
    "playground_hoodie",
    "arcade_anorak",
    "summit_parka",
    "engineer_coat",
    "clinic_coat",
    "studio_smock",
];
pub const BOTTOMS: &[&str] = &[
    "country_slacks",
    "dance_slacks",
    "plus_fours",
    "ledger_pants",
    "mill_pants",
    "pleat_pants",
    "news_pants",
    "ranch_jeans",
    "rail_jeans",
    "garden_pants",
    "paint_pants",
    "deck_shorts",
    "pastry_skirt",
    "market_skirt",
    "cafe_skirt",
    "kitchen_pants",
    "station_pants",
    "forge_pants",
    "regent_skirt",
    "matinee_skirt",
    "sundial_skirt",
    "lilac_skirt",
    "cameo_skirt",
    "deco_skirt",
    "orchard_skirt",
    "promenade_skirt",
    "jive_skirt",
    "mod_skirt",
    "trousers",
    "uniform_trousers",
    "suit_trousers",
    "techwear_pants",
    "fatigue_pants",
    "cargo_shorts",
    "baggy_jeans",
    "pencil_skirt_midi",
    "pencil_skirt_maxi",
    "school_skirt",
    "swing_skirt",
    "aline_skirt",
    "petal_skirt",
    "walking_skirt",
    "prairie_skirt",
    "trumpet_skirt",
    "folk_skirt",
    "wrap_skirt",
    "kilt_skirt",
    "mermaid_skirt",
    "raindrop_skirt",
    "tulip_skirt",
    "tiered_skirt",
    "capri_pants",
    "pedal_pushers",
    "culottes",
    "palazzo_pants",
    "barrel_jeans",
    "utility_cargos",
    "bell_bottoms",
    "sailor_pants",
    "field_pants",
    "track_pants",
    "bermuda",
    "court_shorts",
    "patrol_pants",
    "stove_jeans",
    "tux_pants",
    "rider_pants",
];
pub fn supported(id: &str) -> bool {
    TOPS.contains(&id) || JACKETS.contains(&id) || BOTTOMS.contains(&id)
}

/// The template's hardware, tabs and soles have their own surface response.
/// Applying the base fabric here would e.g. turn brass into striped cotton.
pub(crate) fn accent(id: &str, material: &mut Value, style: &Value) -> bool {
    let name = material["name"].as_str().unwrap_or("");
    let metal = matches!(
        name,
        "Suit buttons" | "Overcoat buttons" | "Horsebit" | "Thobe buttons" | "Sheriff star badge"
    );
    let fixed = matches!(
        name,
        "Heel soles"
            | "Sneaker midsole"
            | "Sneaker outsole"
            | "Loafer sole"
            | "Oxford sole"
            | "Slide soles"
            | "Shirt backing"
            | "Pearls"
    );
    let trim = matches!(
        name,
        "Contrast rib"
            | "Epaulettes"
            | "Straps"
            | "Tee rib"
            | "Jeans topstitch"
            | "Suit trousers creases"
            | "Sneaker laces"
            | "Oxford laces"
            | "Pocket stitching"
            | "Uniform pocket flaps"
            | "Uniform shirt buttons"
            | "Sheriff uniform epaulettes"
            | "Trouser gold side stripes"
    );
    if !(fixed || trim || metal) {
        return false;
    }
    if !fixed && let Some(color) = style["trimColor"].as_str() {
        material["color"] = json!(color);
    } else if trim && material["color"] == "#ffffff" && supported(id) {
        material["color"] = json!("#e7cf9d");
    }
    material["studioAccent"] = json!(true);
    true
}

// Sample the design once. The coarse mask builds the full panel and
// the finer mask removes transparent margins on small figures.
struct Coverage {
    coarse: [u64; 64],
    fine: [u128; 128],
}

fn coverage(id: &str, material: &Value) -> &'static Coverage {
    use std::sync::OnceLock;
    const COUNT: usize = TOPS.len() + JACKETS.len() + BOTTOMS.len();
    // The vest and strap cover different parts of the atlas. Keep all four
    // variants independent of whichever cut happened to render first.
    static MASKS: [OnceLock<Coverage>; COUNT + 4] = [const { OnceLock::new() }; COUNT + 4];
    let index = TOPS
        .iter()
        .chain(JACKETS)
        .chain(BOTTOMS)
        .position(|&name| name == id)
        .unwrap();
    let index = match material["coatCut"].as_str() {
        Some("vest") => COUNT + usize::from(material["plain"] == true),
        Some("strap") => COUNT + 2 + usize::from(material["plain"] == true),
        _ => index,
    };
    MASKS[index].get_or_init(|| {
        let mask = image(material);
        let width = mask.width() as usize;
        let height = mask.height() as usize;
        let mut rows = Coverage {
            coarse: [0; 64],
            fine: [0; 128],
        };
        for (i, pixel) in mask.data.as_ref().unwrap().chunks_exact(4).enumerate() {
            if pixel[3] != 0 {
                rows.fine[i / width * 128 / height] |= 1u128 << (i % width * 128 / width);
                rows.coarse[i / width * 64 / height] |= 1u64 << (i % width * 64 / width);
            }
        }
        rows
    })
}

fn touches_art(rows: &Coverage, uv: [[f32; 2]; 3]) -> bool {
    // Expand by a texel for filtered samples at tile boundaries.
    let bounds = |axis: usize| {
        let values = uv.map(|v| v[axis] * 64.);
        let min = values.into_iter().fold(64., f32::min);
        let max = values.into_iter().fold(0., f32::max);
        (
            ((min - 0.17) as usize).min(63),
            ((max + 0.17) as usize).min(63),
        )
    };
    let (left, right) = bounds(0);
    let (low, high) = bounds(1);
    let columns = (u64::MAX << left) & (u64::MAX >> (63 - right));
    rows.coarse[low..=high].iter().any(|r| r & columns != 0)
}

// On small figures keep the cloth silhouette and the full atlas. Remove
// transparent triangles from the extra smoothing ring before skinning.
// Use the original unmasked design so scarves and belts cannot affect
// which triangles get cached for the next outfit.
pub(crate) fn trim_transparent(panel: &mut NativePart) {
    let Some(id) = panel.material["studioPanel"].as_str() else {
        return;
    };
    // Only suit fronts get their smoothed weights copied from the
    // complete shell by bind_suit_panels. Other smoothed pieces (e.g.
    // baggy jeans) need the original neighbours for weight transfer.
    if crate::native_wardrobe::trades::design(id).is_some()
        || (panel.material["fitSkinWeightSmoothingIterations"].is_number()
            && outerwear::block(id) != "suit_jacket")
    {
        return;
    }
    let rows = &coverage(id, &panel.material).fine;
    let mut write = 0;
    for start in (0..panel.indices.len()).step_by(3) {
        let bounds = |axis: usize| {
            let mut lo = 128f32;
            let mut hi = 0f32;
            for &i in &panel.indices[start..start + 3] {
                let x = panel.uvs[i as usize][axis] * 128.;
                lo = lo.min(x);
                hi = hi.max(x);
            }
            // The smallest atlas is 384 pixels wide. Half a cell leaves
            // at least 1.5 texels of padding for bilinear sampling.
            (((lo - 0.5) as usize).min(127), ((hi + 0.5) as usize).min(127))
        };
        let (left, right) = bounds(0);
        let (top, bottom) = bounds(1);
        let columns = (u128::MAX << left) & (u128::MAX >> (127 - right));
        if rows[top..=bottom].iter().any(|r| r & columns != 0) {
            panel.indices.copy_within(start..start + 3, write);
            write += 3;
        }
    }
    panel.indices.truncate(write);
}

pub(crate) fn panel(
    id: &str,
    neutral: &[[f32; 3]],
    cloth: &mut NativePart,
    style: &Value,
) -> Option<NativePart> {
    if let Some(cut) = crate::native_wardrobe::trades::design(id) {
        return trades::layer(cut, neutral, cloth, style);
    }
    let vest = id == "guild_coat" && matches!(style["coatCut"].as_str(), Some("vest" | "strap"));
    let plain = !matches!(style["finish"].as_str(), Some("tailored" | "contrast"));
    if !supported(id)
        || (plain && !vest)
        || neutral.len() != cloth.positions.len()
    {
        return None;
    }
    let coat = outerwear::trim(id);
    let bottom = BOTTOMS.contains(&id);
    let (half, top, height) = if bottom {
        (2.65, 2.7, 5.3)
    } else {
        (2.25, 6.4, 6.4)
    };
    let apron = matches!(id, "pastry_skirt" | "market_skirt" | "cafe_skirt");
    let mut panel = NativePart {
        name: format!("tailoring:{id}"),
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: None,
        skin_weight_source_topology: None,
        material: json!({"pattern":"studio_panel","studioPanel":id,"color":cloth.material["color"],
            "trimColor":style["trimColor"].as_str().or(cloth.material["defaultTrim"].as_str()).or(coat).unwrap_or("#e7cf9d"),
            "contrast":style["finish"]=="contrast","alpha":"mask","roughness":0.72,"doubleSided":true}),
    };
    if vest {
        panel.material["coatCut"] = style["coatCut"].clone();
        panel.material["plain"] = json!(plain);
    }
    if let Some(iterations) = cloth.material.get("fitSkinWeightSmoothingIterations") {
        panel.material["fitSkinWeightSmoothingIterations"] = iterations.clone();
    }
    // Fit one affine projection to the chest or pelvis. Per-vertex neutral
    // UVs stretch through the uneven displacement used to clear the body.
    let (mut xx, mut xn, mut yy, mut yn, mut fy, mut ny, mut count) = (0., 0., 0., 0., 0., 0., 0.);
    for (&[x, y, z], &[u, v, _]) in neutral.iter().zip(&cloth.positions) {
        if z < 0.45 || x.abs() > 1.48 || !(top - height..top).contains(&y) {
            continue;
        }
        xx += u * u;
        xn += u * x;
        yy += v * v;
        yn += v * y;
        fy += v;
        ny += y;
        count += 1.;
    }
    let variance = count * yy - fy * fy;
    if xx < 0.001 || variance < 0.001 {
        return None;
    }
    let sx = xn / xx;
    let sy = (count * yn - fy * ny) / variance;
    let oy = (ny - sy * fy) / count;
    let front = if coat.is_some() {
        coats::FRONT as f32 / coats::TOTAL as f32
    } else {
        1.
    };
    let open = outerwear::open(id);
    let uvs: Vec<_> = cloth
        .positions
        .iter()
        .enumerate()
        .map(|(i, p)| {
            // Place the apron from waist to hem along the skirt rings. The
            // folded skirt is much longer than the ordinary hip projection.
            let (x, y) = if apron {
                let angle = std::f32::consts::TAU * (i % SKIRT_RING) as f32 / SKIRT_RING as f32;
                let row = (i / SKIRT_RING) as f32 / (cloth.positions.len() / SKIRT_RING - 1) as f32;
                (-angle.sin() * 2.55, 2.62 - 5.15 * row)
            } else if id == "rider_pants" {
                // The saddle insert belongs at the knee, below the pelvis
                // projection. Follow the leg axis outwards in the A pose.
                let [x, y, _] = neutral[i];
                (x - x.signum() * (-y).max(0.) * 0.12, 0.91 + 0.40 * y)
            } else if open {
                (neutral[i][0], neutral[i][1])
            } else {
                (p[0] * sx, p[1] * sy + oy)
            };
            [
                (0.5 + 0.5 * x / half).clamp(0., 1.),
                ((top - y) / height).clamp(0., 1.) * front,
            ]
        })
        .collect();
    let rows = coverage(id, &panel.material);
    let mut active = vec![false; neutral.len()];
    for tri in cloth.indices.chunks_exact(3) {
        let idx = [tri[0], tri[1], tri[2]].map(|i| i as usize);
        if (coat.is_none() || idx.iter().all(|&i| neutral[i][0].abs() < 2.12))
            && idx.map(|i| neutral[i][2]).iter().sum::<f32>() >= 3. * 0.36
            && touches_art(rows, idx.map(|i| uvs[i]))
        {
            for i in idx {
                active[i] = true;
            }
        }
    }
    let mut mapped = vec![u32::MAX; neutral.len()];
    for tri in cloth.indices.chunks_exact(3) {
        // Keep one adjacent ring so normals and one-step skin smoothing
        // see all neighbours at each vertex carrying visible artwork.
        if !tri.iter().any(|&i| active[i as usize]) {
            continue;
        }
        for &i in tri {
            let i = i as usize;
            if mapped[i] == u32::MAX {
                let mut p = cloth.positions[i];
                // Two millimetres above the fitted cloth, below outer layers.
                p[2] += 0.019;

                mapped[i] = panel.positions.len() as u32;
                panel.positions.push(p);
                panel.refs.push(cloth.refs[i]);
                panel.ref_weights.push(cloth.ref_weights[i]);
                panel.uvs.push(uvs[i]);
            }
            panel.indices.push(mapped[i]);
        }
    }
    if coat.is_some() {
        coats::sleeves(&mut panel, cloth, neutral, id);
    }
    (!panel.indices.is_empty()).then_some(panel)
}

type Tint = [f32; 3];
fn shade(c: Tint, k: f32) -> Tint {
    c.map(|v| v * k)
}
fn button(x: f32, y: f32, r: f32, trim: Tint) -> Option<Tint> {
    let d = (x * x + y * y) / (r * r);
    if d < 1. {
        Some(shade(
            trim,
            if d > 0.75 {
                0.52
            } else if (x / r + 0.3).powi(2) + (y / r - 0.35).powi(2) < 0.08 {
                1.65
            } else {
                1.08 + y / r * 0.25
            },
        ))
    } else if x * x + (y + 0.022).powi(2) < r * r * 1.16 {
        Some(shade(trim, 0.34))
    } else {
        None
    }
}

struct Finish<'a> {
    id: &'a str,
    base: Tint,
    trim: Tint,
    edge: Tint,
    hide_kerchief: bool,
    hide_waist_trim: bool,
}
impl Finish<'_> {
    fn pocket(&self, x: f32, y: f32, width: f32, depth: f32, flap: bool) -> Option<Tint> {
        let side = width - x.abs();
        let hem = y + depth - 0.24 * x.abs();
        if side < 0. || hem < 0. || y > 0. {
            return None;
        }
        if flap {
            if let Some(dot) = button(x, y + 0.104, 0.052, self.trim) {
                return Some(dot);
            }
            let line = y + 0.22 - 0.16 * x.abs();
            if line > 0. {
                return Some(shade(self.edge, if line < 0.025 { 0.64 } else { 1.08 }));
            }
            if line > -0.035 {
                return Some(shade(self.base, 0.48));
            }
        } else if y > -0.065 {
            return Some(self.edge);
        }
        let d = side.min(hem);
        if d < 0.025 {
            return Some(shade(self.base, 0.53));
        }
        if d < 0.043 && ((x.abs() + y) * 14.).fract().abs() < 0.65 {
            return Some(self.trim);
        }
        Some(shade(self.base, 0.87 + side * 0.25))
    }
    fn knitwear(&self, x: f32, y: f32) -> Option<Tint> {
        let ax = x.abs();
        let rib = |d: f32| shade(self.edge, 0.96 + 0.14 * (d * 69.).cos());
        let diamond = |x: f32, y: f32| {
            ((x + 0.5).rem_euclid(1.) - 0.5).abs() + ((y + 0.5).rem_euclid(1.) - 0.5).abs()
        };
        let stitch = |t: f32| (t * 55.).sin() > 0.;
        match self.id {
            "crew_tee" => {
                let arc = y - 5.64 - 0.54 * ax * ax;
                if ax < 1.03 && arc > 0. {
                    return Some(if arc < 0.026 && stitch(x) {
                        self.trim
                    } else {
                        shade(self.base, 0.92 + 0.065 * (x * 69.).cos())
                    });
                }
                if (y - 1.94).abs() < 0.017 && stitch(x) {
                    return Some(self.edge);
                }
                if x > 0.54 && x < 1.33 && (y - 4.28).abs() < 0.02 {
                    return Some(self.edge);
                }
            }
            "ski_knit" => {
                let d = (y - 4.35).abs();
                if d < 0.57 {
                    let a = diamond(x / 0.61, (y - 4.35) / 0.79);
                    if (a - 0.32).abs() < 0.09 || a < 0.095 || (d - 0.48).abs() < 0.04 {
                        return Some(self.trim);
                    }
                    if d < 0.4 {
                        return Some(self.edge);
                    }
                }
                if (y - 1.53).abs() < 0.13 {
                    return Some(rib(x));
                }
            }
            "fisher_knit" => {
                if (1.16..1.48).contains(&y) {
                    return Some(rib(x));
                }
                if (1.48..5.35).contains(&y) && ax < 1.32 {
                    let dx = (ax - 0.26).min(1.3 - ax);
                    let twist = (y * 6.9).sin() * 0.125;
                    if (dx.abs() - twist.abs()).abs() < 0.048 {
                        return Some(shade(self.base, if dx * twist > 0. { 1.14 } else { 0.78 }));
                    }
                    if (ax - 0.62).abs() < 0.045 || (ax - 0.74).abs() < 0.045 {
                        return Some(rib(y));
                    }
                }
            }
            "roll_neck" => {
                if (4.4..5.04).contains(&y) {
                    let d = (y - 4.72).abs();
                    return Some(if d < 0.06 || (d - 0.265).abs() < 0.04 {
                        self.trim
                    } else {
                        rib(x)
                    });
                }
                if (1.06..1.38).contains(&y) {
                    return Some(rib(x));
                }
            }
            "argyle_vest" => {
                if (1.52..1.82).contains(&y) {
                    return Some(rib(x));
                }
                if (1.82..4.99).contains(&y) && ax < 1.39 {
                    let a = diamond(x / 1.14, (y - 3.46) / 1.43);
                    if (diamond(x / 1.14 + 0.5, (y - 3.46) / 1.43) - 0.5).abs() < 0.026 && stitch(x)
                    {
                        return Some(self.trim);
                    }
                    return Some(if a < 0.49 {
                        self.edge
                    } else {
                        shade(self.base, 1.16)
                    });
                }
            }
            "cardigan" => {
                let opening = ((y - 3.78) * 0.45).max(0.);
                if ax < opening {
                    return Some(shade(self.trim, 0.94));
                }
                if ax < opening + 0.14 {
                    if y < 3.79 && y > 1.1 {
                        if let Some(c) =
                            button(x, (y - 1.25).rem_euclid(0.58) - 0.29, 0.084, self.trim)
                        {
                            return Some(c);
                        }
                    }
                    return Some(rib(y));
                }
                if let Some(c) = self.pocket(ax - 0.91, y - 2.49, 0.47, 0.84, false) {
                    return Some(c);
                }
            }
            "rugby_top" | "polo_top" | "henley" => {
                let rugby = self.id == "rugby_top";
                let end = if self.id == "henley" { 3.93 } else { 4.51 };
                if ax < 0.145 && (end..5.95).contains(&y) {
                    if let Some(c) = button(x, (y - end).rem_euclid(0.38) - 0.19, 0.057, self.trim)
                    {
                        return Some(c);
                    }
                    return Some(if ax > 0.106 && stitch(y) {
                        self.trim
                    } else {
                        self.edge
                    });
                }
                if rugby {
                    let badge = ((x - 0.95) * 3.9).powi(2) + ((y - 4.37) * 3.4).powi(2);
                    if badge < 1. {
                        return Some(if badge > 0.62 || (x - 0.95).abs() < 0.04 {
                            self.trim
                        } else {
                            self.edge
                        });
                    }
                } else if self.id == "polo_top" {
                    let crest = ((x - 0.81) / 0.21)
                        .abs()
                        .max((y - 4.37).abs() * 3.8 + 0.41 * (x - 0.81).abs());
                    if crest < 1. {
                        return Some(if crest > 0.76 || (y - 4.35 + x - 0.81).abs() < 0.05 {
                            self.trim
                        } else {
                            self.edge
                        });
                    }
                } else if let Some(c) = self.pocket(x - 0.82, y - 4.38, 0.38, 0.72, false) {
                    return Some(c);
                }
            }
            "gallery_blouse" => {
                let top = 5.14 + 0.94 * ax;
                if (y - top).abs() < 0.049 && ax < 0.68 {
                    return Some(self.edge);
                }
                if ax < 0.115 && y < 5.22 {
                    if let Some(c) = button(x, (y - 1.37).rem_euclid(0.78) - 0.39, 0.088, self.trim)
                    {
                        return Some(c);
                    }
                    return Some(if ax > 0.088 {
                        self.edge
                    } else {
                        shade(self.base, 1.08)
                    });
                }
                if x > 0.52 && x < 1.24 && (y - 4.05 - 0.12 * x).abs() < 0.032 {
                    return Some(self.edge);
                }
            }
            "chore_shirt" => {
                if ax < 0.13 && y < 5.5 && y > 1.11 {
                    if let Some(c) =
                        button(x, (y - 1.18).rem_euclid(0.69) - 0.345, 0.067, self.trim)
                    {
                        return Some(c);
                    }
                    return Some(if ax > 0.087 && stitch(y) {
                        self.trim
                    } else {
                        self.edge
                    });
                }
                if let Some(c) = self.pocket(ax - 0.92, y - 4.63, 0.54, 0.98, true) {
                    return Some(c);
                }
                if let Some(c) = self.pocket(ax - 0.97, y - 2.58, 0.63, 1.06, false) {
                    return Some(c);
                }
            }
            "varsity_top" => {
                // Appliqué double chevron with a stitched keyline.
                let d = y - 3.02 - 0.58 * ax;
                if ax < 1.55 && (0.0..1.01).contains(&d) {
                    let band = d.rem_euclid(0.56);
                    if band < 0.4 {
                        return Some(if band < 0.075 || band > 0.32 {
                            self.trim
                        } else {
                            self.edge
                        });
                    }
                }
                if (y - 2.7).abs() < 0.032 && ax < 0.66 && stitch(x) {
                    return Some(self.trim);
                }
            }
            _ => {}
        }
        None
    }

    fn upper(&self, x: f32, y: f32) -> Option<Tint> {
        let ax = x.abs();
        let jacket = JACKETS.contains(&self.id);
        if jacket {
            // Notched lapels, breast welt and hip pockets.
            let inner = (y - 2.33) * 0.235;
            if (2.33..5.78).contains(&y) && ax > inner && ax < inner + (y - 2.33) * 0.135 {
                let notch = (y - 5.07 + (ax - 0.8) * 0.36).abs();
                if notch > 0.05 || ax < inner + 0.11 {
                    return Some(if ax - inner < 0.035 {
                        self.trim
                    } else {
                        self.edge
                    });
                }
            }
            if x > 0.57 && x < 1.36 && (y - 3.94 - x * 0.14).abs() < 0.061 {
                return Some(self.edge);
            }
            if (0.6..1.63).contains(&ax) && (y - 1.81 - ax * 0.12).abs() < 0.093 {
                return Some(if y > 1.81 + ax * 0.12 {
                    self.edge
                } else {
                    shade(self.edge, 0.69)
                });
            }
            if (0.32..2.56).contains(&y) && ax < 0.04 {
                return Some(shade(self.base, 0.62));
            }
            return None;
        }
        let woven = matches!(
            self.id,
            "tunic" | "long_tunic" | "ankara_gown" | "peplum_top" | "thobe"
        );
        let casual = matches!(self.id, "tank_top" | "oversized_tee");
        if woven {
            let band = if self.id == "peplum_top" { 2.69 } else { 2.36 };
            let d = (y - band).abs();
            if d < 0.12 {
                return Some(if d > 0.08 || (x * 16.).sin().abs() < 0.28 {
                    self.trim
                } else {
                    self.edge
                });
            }
            let seam = (ax - (y - 4.03) * 0.56).abs();
            if (4.03..5.63).contains(&y) && seam < 0.12 {
                return Some(if seam > 0.08 { self.trim } else { self.edge });
            }
            if (2.65..4.09).contains(&y) && ax < 0.105 {
                return Some(self.edge);
            }
            return None;
        }
        if casual {
            if (3.5..3.56).contains(&y) {
                return Some(self.trim);
            }
            if (3.66..3.84).contains(&y) {
                return Some(self.edge);
            }
            if self.id == "oversized_tee" {
                return self.pocket(x - 0.83, y - 4.17, 0.35, 0.78, false);
            }
            return None;
        }
        let utility = matches!(
            self.id,
            "fatigue_shirt" | "uniform_shirt" | "uniform_shirt_long" | "techwear_jacket"
        );
        let blouse = self.id == "silk_blouse";
        let start = if utility { 5.64 } else { 5.08 };
        if y > start - 0.55 && y < 5.78 {
            let line = 0.56 + (y - 5.1) * 0.8;
            if ax > 0.035 && ax < line && ax > (y - start + 0.15) * 0.95 && y > 5.15 - 0.74 * ax {
                return Some(if y < 5.20 - 0.74 * ax {
                    self.trim
                } else {
                    self.edge
                });
            }
        }
        if (1.18..start).contains(&y) && ax < 0.16 {
            let dy = (start - y + 0.11).rem_euclid(0.63) - 0.315;
            if let Some(c) = button(x, dy, if blouse { 0.06 } else { 0.078 }, self.trim) {
                return Some(c);
            }
            if ax < 0.124 {
                return Some(if ax > 0.102 {
                    shade(self.base, 0.54)
                } else {
                    self.edge
                });
            }
        }
        if utility || (!blouse && x > 0.) {
            return self.pocket(ax - 0.91, y - 4.33, 0.435, 0.85, utility);
        }
        None
    }
    fn lower(&self, x: f32, y: f32) -> Option<Tint> {
        let ax = x.abs();
        if let Some(art) = self.work_trousers(x, y) {
            return Some(art);
        }
        let skirt = self.id.starts_with("pencil") || self.id.ends_with("_skirt");
        // The upper third of a skirt is a fitted yoke. Keep details in this
        // region so they don't stretch across the free folds below it.
        match self.id {
            "regent_skirt" | "matinee_skirt" | "sundial_skirt" | "lilac_skirt" => {
                return self.yoke(x, y);
            }
            "pastry_skirt" | "market_skirt" | "cafe_skirt" => return self.yoke(x, y),
            "deco_skirt" | "jive_skirt" | "mod_skirt" | "cameo_skirt" | "orchard_skirt"
            | "promenade_skirt" => {
                if let Some(c) = self.yoke(x, y) {
                    return Some(c);
                }
            }
            "aline_skirt" | "prairie_skirt" => {
                let a_line = self.id == "aline_skirt";
                if ax < 0.15 && (-2.45..2.28).contains(&y) {
                    let dy = (y + 0.08).rem_euclid(0.61) - 0.305;
                    if let Some(c) = button(x, dy, 0.087, self.trim) {
                        return Some(c);
                    }
                    return Some(if ax > 0.113 { self.trim } else { self.edge });
                }
                if a_line && y < 1.61 {
                    return self.pocket(ax - 1.03, y - 1.41, 0.48, 0.89, false);
                }
            }
            "school_skirt" | "walking_skirt" => {
                let offset = if self.id == "school_skirt" {
                    0.89
                } else {
                    0.47 + 0.17 * (2. - y)
                };
                if (0.36..2.24).contains(&y) {
                    if let Some(c) = button(
                        ax - offset,
                        (y - 0.06).rem_euclid(0.69) - 0.345,
                        0.079,
                        self.trim,
                    ) {
                        return Some(c);
                    }
                    if (ax - offset).abs() < 0.038 {
                        return Some(self.edge);
                    }
                }
            }
            "swing_skirt" | "trumpet_skirt" => {
                let d = (y - 1.55 - 0.26 * ax).abs();
                if d < 0.162 {
                    return Some(if d > 0.123 { self.trim } else { self.edge });
                }
                if let Some(c) = button(x, y - 1.56, 0.139, self.trim) {
                    return Some(c);
                }
            }
            "petal_skirt" | "folk_skirt" => {
                let dy = y - 1.35;
                let dx = (x + 0.34).rem_euclid(0.68) - 0.34;
                let r = dx.hypot(dy);
                if r < 0.077 {
                    return Some(self.edge);
                }
                if r < 0.19 + 0.075 * (dy.atan2(dx) * 6.).cos() {
                    return Some(self.trim);
                }
                if (dy.abs() - 0.32).abs() < 0.034 {
                    return Some(self.edge);
                }
            }
            "wrap_skirt" => {
                let seam = y - 1.12 + 0.64 * x;
                if seam.abs() < 0.052 && (-2.05..1.94).contains(&y) {
                    return Some(if seam.abs() < 0.022 {
                        self.edge
                    } else {
                        self.trim
                    });
                }
                if y > 1.47 && x > 0.18 {
                    if let Some(c) = button(x - 0.64, y - 1.75, 0.096, self.trim) {
                        return Some(c);
                    }
                }
            }
            "kilt_skirt" => {
                let pleat = (x * 2.65).rem_euclid(0.46) - 0.23;
                if y < 1.78 && pleat.abs() < 0.026 {
                    return Some(self.edge);
                }
                if (-0.18..0.18).contains(&y) && ax < 1.28 {
                    return Some(self.trim);
                }
                if y > 0.02 && y < 0.40 && ax < 0.16 {
                    return Some(self.edge);
                }
            }
            "mermaid_skirt" => {
                let seam = (x * 3.0).rem_euclid(0.72) - 0.36;
                if y < -1.0 && (seam.abs() - 0.027 - 0.018 * (-y - 1.)).abs() < 0.026 {
                    return Some(self.trim);
                }
                if (-0.85..-0.48).contains(&y) && ax < 0.13 {
                    return Some(self.edge);
                }
            }
            "raindrop_skirt" => {
                let dx = (x + 0.22).rem_euclid(0.44) - 0.22;
                let dy = (y - 0.18).rem_euclid(0.59) - 0.295;
                let drop = (dx / 0.11).powi(2) + ((dy + 0.055) / 0.18).powi(2);
                if drop < 0.50 && dy < 0.10 {
                    return Some(self.trim);
                }
                if drop < 0.22 && dy < -0.01 {
                    return Some(self.edge);
                }
            }
            "tulip_skirt" => {
                let scallop = (x * 2.4).sin().abs();
                let seam = y + 1.18 + 0.38 * scallop;
                if seam.abs() < 0.052 {
                    return Some(if seam.abs() < 0.023 {
                        self.edge
                    } else {
                        self.trim
                    });
                }
                if y > 1.42 && ax < 0.18 {
                    return Some(self.trim);
                }
            }
            "tiered_skirt" => {
                let tier = (y + 2.3).rem_euclid(0.92);
                if tier < 0.055 && ax < 1.72 {
                    return Some(self.edge);
                }
                if tier < 0.13 && ax < 1.72 {
                    return Some(self.trim);
                }
                if (x * 5.0 + y * 1.7).sin() > 0.94 && tier < 0.26 {
                    return Some(self.edge);
                }
            }
            "capri_pants" => {
                // Welt pockets with a brass button and narrow piping.
                let d = y - 0.87 - 0.29 * (ax - 1.);
                if (ax - 1.08).abs() < 0.45 && d.abs() < 0.076 {
                    return Some(if d.abs() < 0.04 { self.edge } else { self.trim });
                }
                if let Some(c) = button(ax - 1.08, d + 0.17, 0.068, self.trim) {
                    return Some(c);
                }
            }
            "pedal_pushers" | "barrel_jeans" => {
                let barrel = self.id == "barrel_jeans";
                let curve = (ax - 1.56).hypot(y - 1.39);
                if (0.55..1.6).contains(&ax) && y < 1.39 {
                    if (curve - 0.83).abs() < 0.025 || (curve - 0.91).abs() < 0.018 {
                        return Some(self.trim);
                    }
                    if let Some(c) = button(ax - 0.76, y - 1.24, 0.055, self.trim) {
                        return Some(c);
                    }
                }
                if x > 0. && (x - 1.21).abs() < 0.24 && (y - 0.99).abs() < 0.05 {
                    return Some(self.edge);
                }
                if barrel
                    && (-2.2..0.52).contains(&y)
                    && (ax - 1.5 + 0.44 * (y + 1.).sin()).abs() < 0.028
                {
                    return Some(self.trim);
                }
            }
            "culottes" | "palazzo_pants" => {
                let wide = self.id == "palazzo_pants";
                if (0.31..1.42).contains(&y) && !wide {
                    if let Some(c) = button(
                        ax - 0.72 - 0.15 * y,
                        (y - 0.31).rem_euclid(0.51) - 0.255,
                        0.086,
                        self.trim,
                    ) {
                        return Some(c);
                    }
                }
                let fold = ax - (if wide { 0.68 } else { 1.14 }) - 0.13 * (1.4 - y);
                if (-1.92..1.4).contains(&y)
                    && (fold.abs() < 0.043 || (wide && (fold - 0.24).abs() < 0.031))
                {
                    return Some(shade(self.base, if fold < 0. { 0.64 } else { 1.25 }));
                }
            }
            "utility_cargos" => {
                let side = ax - 1.41 + 0.13 * y;
                if (-1.34..-0.51).contains(&y) && (side.abs() - 0.11).abs() < 0.035 {
                    return Some(self.trim);
                }
                if let Some(c) = self.pocket(side, y + 0.21, 0.53, 1.31, true) {
                    return Some(c);
                }
            }
            "sailor_pants" => {
                let offset = 0.62 + 0.18 * y;
                if (-0.42..1.56).contains(&y) {
                    if let Some(c) = button(
                        ax - offset,
                        (y + 0.38).rem_euclid(0.62) - 0.31,
                        0.11,
                        self.trim,
                    ) {
                        return Some(c);
                    }
                    if (ax - offset - 0.17).abs() < 0.032 {
                        return Some(self.edge);
                    }
                }
            }
            "bell_bottoms" | "field_pants" | "bermuda" => {
                let field = self.id == "field_pants";
                let center = if field { 1.48 } else { 1.05 };
                let top = if field { -0.36 } else { 1.06 };
                if let Some(c) = self.pocket(
                    ax - center,
                    y - top,
                    0.51,
                    if field { 1.32 } else { 0.91 },
                    field || self.id == "bermuda",
                ) {
                    return Some(c);
                }
            }
            "court_shorts" | "track_pants" => {
                // Turn the racing stripes out towards the side seam.
                let line = 1.43 - 0.16 * y
                    + if self.id == "track_pants" {
                        0.93 * (-y - 0.28).max(0.).powi(2)
                    } else {
                        0.
                    };
                if (ax - line).abs() < 0.062 || (ax - line + 0.18).abs() < 0.034 {
                    return Some(self.trim);
                }
                if self.id == "court_shorts" && (y + 1.18 - 0.11 * ax).abs() < 0.082 {
                    return Some(self.edge);
                }
                if (0.54..1.52).contains(&y) && (ax - 0.09 - 0.06 * (6. * y).cos()).abs() < 0.037 {
                    return Some(self.trim);
                }
            }
            "kitchen_pants" | "station_pants" => {
                let station = self.id == "station_pants";
                let seam = y - 1.12 + 0.58 * (ax - 1.);
                if (0.87..1.56).contains(&ax) && seam.abs() < 0.05 {
                    return Some(if station { self.trim } else { self.edge });
                }
                if station && (ax - 1.17).abs() < 0.097 && (y - 1.5).abs() < 0.25 {
                    return Some(self.edge);
                }
            }
            "forge_pants" => {
                let pocket_x = ax - 1.08;
                let pocket_y = y - 0.54;
                if (-0.86..0.0).contains(&pocket_y) && pocket_x.abs() < 0.48 {
                    let edge = 0.48 - pocket_x.abs();
                    let hem = pocket_y + 0.86 - 0.18 * pocket_x.abs();
                    if edge < 0.035 || hem < 0.035 || pocket_y > -0.075 {
                        return Some(shade(self.edge, 0.56));
                    }
                    return Some(shade(self.trim, 0.78));
                }
            }
            _ => {}
        }
        let waist = if skirt {
            2.31
        } else if self.id == "suit_trousers" {
            1.39
        } else {
            1.51
        };
        let dy = y - waist;
        if dy.abs() < 0.115 {
            if ax < 0.23 && (ax > 0.18 || dy.abs() > 0.077) {
                return Some(self.trim);
            }
            if (ax - 0.72).abs() < 0.075 || (ax - 1.57).abs() < 0.075 {
                return Some(shade(self.base, 1.22));
            }
            return Some(if dy.abs() > 0.09 {
                shade(self.edge, 0.55)
            } else {
                self.edge
            });
        }
        let slash = (ax - 1.02 + dy * 0.67).abs();
        if !crate::native_wardrobe::separates::trouser(self.id)
            && !matches!(
                self.id,
                "sailor_pants" | "track_pants" | "court_shorts" | "bermuda" | "bell_bottoms"
            )
            && (-1.04..-0.17).contains(&dy)
            && slash < 0.052
        {
            return Some(if slash < 0.023 { self.trim } else { self.edge });
        }
        if !skirt
            && (-1.35..-0.14).contains(&dy)
            && (x - 0.135 + (dy + 0.95).min(0.).powi(2)).abs() < 0.019
        {
            return Some(shade(self.base, 0.58));
        }
        if matches!(self.id, "fatigue_pants" | "techwear_pants" | "cargo_shorts") {
            return self.pocket(ax - 1.52, y + 0.29, 0.535, 0.93, true);
        }
        None
    }
}

pub(crate) fn image(m: &Value) -> Image {
    let id = m["studioPanel"].as_str().unwrap_or("");
    let coat = outerwear::trim(id);
    let bottom = BOTTOMS.contains(&id);
    let base = rgb(m["color"].as_str().unwrap_or("#52637a"));
    let trim = rgb(m["trimColor"].as_str().unwrap_or("#e7cf9d"));
    let contrast = m["contrast"] == true;
    let finish = Finish {
        hide_kerchief: m["hideKerchief"] == true,
        hide_waist_trim: m["hideWaistTrim"] == true,
        id,
        base,
        trim,
        edge: if contrast { trim } else { shade(base, 0.74) },
    };
    if let Some(cut) = crate::native_wardrobe::trades::design(id) {
        return finish.trade_image(cut, m);
    }
    let guild = coats::Guild::from_material(m);
    let knitwear = crate::native_wardrobe::uses_knitwear_panel(id);
    let bodice = crate::native_wardrobe::is_bodice(id);
    let pullover = crate::native_wardrobe::pullover_trim(id).is_some();
    let shirt = shirting::trim(id).is_some();
    let width = 384;
    let height = if bottom {
        384
    } else if coat.is_some() {
        coats::TOTAL
    } else {
        512
    };
    let mut pixels = vec![0; (width * height * 4) as usize];
    for j in 1..height - 1 {
        for i in 1..width - 1 {
            let x = (i as f32 / width as f32 - 0.5) * if bottom { 5.3 } else { 4.5 };
            let c = if coat.is_some() {
                if j > coats::FRONT + 1 {
                    let t = i as f32 / width as f32;
                    match guild.as_ref() {
                        Some(cut) => Some(cut.sleeve(&finish, t, j - coats::FRONT)),
                        None => finish.sleeve(t),
                    }
                } else if j >= coats::FRONT - 1 {
                    None
                } else {
                    let y = 6.4 - 6.4 * j as f32 / coats::FRONT as f32;
                    match guild.as_ref() {
                        Some(cut) => cut.front(&finish, x, y),
                        None => finish.coat(x, y),
                    }
                }
            } else if bottom {
                finish.lower(x, 2.7 - 5.3 * j as f32 / height as f32)
            } else {
                let y = 6.4 - 6.4 * j as f32 / height as f32;
                if pullover {
                    finish.pullover(x, y)
                } else if shirt {
                    finish.shirt(x, y)
                } else if bodice {
                    finish.bodice(x, y)
                } else if knitwear {
                    finish.knitwear(x, y)
                } else {
                    finish.upper(x, y)
                }
            };
            if let Some(c) = c {
                let at = ((j * width + i) * 4) as usize;
                for k in 0..3 {
                    pixels[at + k] = (c[k] * 255.).round() as u8
                }
                pixels[at + 3] = 255;
            }
        }
    }
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}
pub(super) const SKIRT_RING: usize = 56;

/// The baked pencil skirts consist of 56-point circumferential rings. Below
/// the hips the original proxy hugs each leg separately, folding the centre
/// inward and exposing the shins. Reconstruct a shared skirt envelope while
/// retaining the fitted waistband, UVs and animation bindings.
pub(crate) fn drape_skirt(part: &mut NativePart, coords: &[[f32; 3]]) {
    const N: usize = SKIRT_RING;
    let Some(id) = part.name.strip_suffix("_0") else {
        return;
    };
    let maxi = match id {
        "regent_skirt" => true,
        "matinee_skirt" | "sundial_skirt" | "lilac_skirt" => false,
        "pencil_skirt_maxi" | "walking_skirt" | "prairie_skirt" | "trumpet_skirt"
        | "cameo_skirt" | "mermaid_skirt" | "tiered_skirt" => true,
        "pencil_skirt_midi" | "school_skirt" | "swing_skirt" | "aline_skirt" | "petal_skirt"
        | "folk_skirt" | "deco_skirt" | "orchard_skirt" | "promenade_skirt" | "jive_skirt"
        | "mod_skirt" | "pastry_skirt" | "market_skirt" | "cafe_skirt" | "wrap_skirt"
        | "kilt_skirt" | "raindrop_skirt" | "tulip_skirt" => false,
        _ => return,
    };
    if part.positions.len() != N * if maxi { 35 } else { 25 } {
        return;
    }
    let rings = part.positions.len() / N;
    let ring_y = |i: usize| {
        part.positions[i * N..(i + 1) * N]
            .iter()
            .map(|p| p[1])
            .sum::<f32>()
            / N as f32
    };
    let hip = ring_y(8);
    let end = ring_y(rings - 1);
    let length = (hip - end)
        * match id {
            "regent_skirt" => 0.84,
            "matinee_skirt" => 1.28,
            "sundial_skirt" => 1.22,
            "lilac_skirt" => 1.31,
            "cameo_skirt" => 0.82,
            "deco_skirt" => 0.94,
            "orchard_skirt" => 1.24,
            "promenade_skirt" => 1.06,
            "jive_skirt" => 1.16,
            "mod_skirt" => 0.78,
            "swing_skirt" => 1.18,
            "school_skirt" => 0.83,
            "petal_skirt" => 0.91,
            "folk_skirt" => 1.26,
            "wrap_skirt" => 1.04,
            "kilt_skirt" => 1.08,
            "mermaid_skirt" => 0.88,
            "raindrop_skirt" => 1.13,
            "tulip_skirt" => 0.94,
            "tiered_skirt" => 0.84,
            "pastry_skirt" => 0.98,
            "market_skirt" => 1.01,
            "cafe_skirt" => 0.95,
            // Leave room for the toe to turn up beneath long hems.
            "walking_skirt" => 0.83,
            "trumpet_skirt" => 0.84,
            "prairie_skirt" => 0.815,
            _ if maxi => 0.91,
            _ => 1.,
        };
    let hip_width = part.positions[7 * N..12 * N]
        .iter()
        .map(|p| p[0].abs())
        .fold(0., f32::max);
    if length <= 0. || hip_width <= 0. {
        return;
    }
    let mut width = hip_width;
    // Fit the envelope around both calves, excluding hands above the thigh.
    for &[x, y, _] in coords {
        if (hip - length - 0.15..hip - length * 0.40).contains(&y) && x.abs() < hip_width * 1.28 {
            width = width.max(x.abs() + hip_width * 0.09);
        }
    }
    // Calf depth varies independently from hip width. The rear half of
    // the cross section follows z = centre - depth * (1 - (x/r)^2)^0.25.
    // Solve for the depth that clears both calves, including between rings.
    let mut rear = 0.56 * hip_width;
    for &[x, y, z] in coords {
        if (hip - length - 0.25..hip - length * 0.42).contains(&y) && x.abs() < width * 0.96 {
            let cross = (1. - (x / width).powi(2)).sqrt().sqrt();
            rear = rear.max((hip_width * 0.11 - z + 0.12) / cross);
        }
    }
    rear = rear.min(hip_width * 1.08);
    // The fuller cuts start opening above the hip. Interpolate height
    // independently of width so a short skirt cannot bunch adjacent rows
    // at the bottom of the original fitted yoke.
    let full = !id.starts_with("pencil");
    let first = if full { 5 } else { 8 };
    let start = ring_y(first);
    // Keep the seat round until the fabric falls below the hips. The earlier
    // envelope narrowed to calf depth while still crossing the pelvis.
    let seat = part.positions[4 * N..9 * N]
        .iter()
        .map(|p| -p[2])
        .fold(0., f32::max);
    let anchors: Vec<_> = (0..rings)
        .map(|i| [part.refs[i * N + N / 4][0], part.refs[i * N + 3 * N / 4][0]])
        .collect();
    for (i, ring) in part
        .positions
        .chunks_exact_mut(N)
        .enumerate()
        .skip(first + 1)
    {
        let t = (i - first) as f32 / (rings - first - 1) as f32;
        let blend = ((i - first) as f32 / if full { 4. } else { 6. }).min(1.);
        let radius = hip_width + (width - hip_width) * (t * 1.9).min(1.);
        for (j, p) in ring.iter_mut().enumerate() {
            let angle = std::f32::consts::TAU * j as f32 / N as f32;
            let (s, c) = angle.sin_cos();
            let mut depth = hip_width * (0.61 - 0.10 * t);
            if c > 0. {
                depth += (rear - depth).max(0.) * (t * 2.).min(1.);
            }
            if full && c > 0. {
                let padding = (1. - ((t - 0.28) / 0.31).clamp(0., 1.))
                    * (seat + 0.20 * hip_width - depth).max(0.);
                depth += padding;
            }
            if full && i >= 8 {
                // A ring that switches directly between the two calves
                // tears across the stride. Blend smoothly through the centre
                // and anchor each outside edge at its actual fitted height.
                let y = start - (start - hip + length) * t;
                let row = (8. + (hip - y) / (hip - end) * (rings - 9) as f32)
                    .round()
                    .clamp(8., (rings - 1) as f32) as usize;
                let [left, right] = anchors[row];
                let v = i * N + j;
                let along = ((i - 7) as f32 / 5.).min(1.);
                let bias = (s * 1.68).clamp(-1., 1.);
                let l = 0.5 + 0.25 * bias * (3. - bias * bias);
                part.refs[v] = [left, right, part.refs[v][0]];
                part.ref_weights[v] = [l * along, (1. - l) * along, 1. - along];
            }
            // Resolve at least four vertices per pleat and only expand
            // outward from the leg clearance envelope.
            let wave = |n: f32| 0.5 - 0.5 * (angle * n).cos();
            let (flare, drop) = match id {
                "regent_skirt" => (0.33 * t + 0.12 * t * t + 0.23 * t.sqrt() * wave(8.).powi(2), 0.),
                "matinee_skirt" => (0.24 * t + 0.27 * t.sqrt() * wave(12.), 0.),
                "sundial_skirt" => (0.37 * t + 0.044 * t * wave(6.), 0.),
                "lilac_skirt" => (t * (0.42 + 0.165 * wave(9.)), 0.04 * t * t * wave(9.)),
                "cameo_skirt" => (t * (0.25 + 0.19 * wave(10.) + 0.24 * c.max(0.)), 0.),
                "deco_skirt" => (t * (0.15 + 0.12 * wave(12.)), 0.13 * t * t * wave(12.)),
                "orchard_skirt" => (0.42 * t + 0.19 * wave(8.) * t.sqrt(), 0.),
                "promenade_skirt" => (0.3 * t + 0.22 * wave(10.) * t * t, 0.),
                "jive_skirt" => (t * (0.64 + 0.31 * wave(11.)), 0.06 * t * wave(11.)),
                "mod_skirt" => (0.53 * t + 0.08 * wave(6.) * t, 0.),
                "school_skirt" => (0.19 * t + 0.21 * wave(14.) * t.sqrt(), 0.),
                "swing_skirt" => (t * (0.51 + 0.22 * wave(9.)), 0.037 * wave(9.) * t),
                "aline_skirt" => (0.26 * t, 0.),
                "petal_skirt" => (0.31 * t + 0.15 * wave(7.) * t, 0.12 * t * t * wave(7.)),
                // Open the walking skirt into deep gores without moving the
                // fitted waist or reducing the clearance around the calves.
                "walking_skirt" => (
                    0.32 * t + 0.36 * t * t + 0.29 * wave(8.).powi(2) * t + 0.13 * c.max(0.) * t,
                    0.,
                ),
                "prairie_skirt" => {
                    let tier = (t * 3.25).fract();
                    // Gather the upper tier close to the hips. Let the
                    // lower two tiers flare once clear of swinging hands.
                    let gather = (0.30 + 1.18 * t).min(1.);
                    (
                        gather * (0.43 * t + 0.14 * t * wave(11.) + 0.105 * tier * tier),
                        0.,
                    )
                }
                "trumpet_skirt" => {
                    let r = ((t - 0.52) / 0.48).max(0.).powi(2);
                    (r * (0.57 + 0.12 * wave(10.)), 0.)
                }
                "folk_skirt" => (t.sqrt() * (0.36 + 0.15 * wave(12.)), 0.),
                "wrap_skirt" => (t * (0.29 + 0.10 * wave(5.)) + 0.10 * t * s.max(0.), 0.),
                "kilt_skirt" => (0.23 * t + 0.24 * wave(8.) * (0.36 + 0.64 * t), 0.),
                "mermaid_skirt" => {
                    let tail = ((t - 0.50) / 0.50).max(0.).powi(2);
                    (0.12 * t + tail * (0.66 + 0.16 * wave(7.)), 0.)
                }
                "raindrop_skirt" => (t * (0.34 + 0.13 * wave(11.).powi(2)), 0.07 * t * wave(11.)),
                "tulip_skirt" => (
                    0.27 * t + 0.17 * t * wave(5.).powi(2),
                    0.10 * t * t * wave(5.),
                ),
                "tiered_skirt" => {
                    let tier = (t * 3.0).fract();
                    (t * (0.31 + 0.19 * wave(10.)) + 0.13 * tier * tier, 0.)
                }
                "pastry_skirt" => (t * (0.45 + 0.22 * wave(14.)), 0.035 * t * wave(14.)),
                "market_skirt" => (0.28 * t + 0.12 * wave(9.) * t.sqrt(), 0.),
                "cafe_skirt" => (0.34 * t + 0.09 * wave(10.) * t, 0.025 * t * wave(10.)),
                _ => (0., 0.),
            };
            if c > 0. {
                // Rear kick clearance. The scallops extend below the row
                // used for shin weights, so their peaks need extra depth.
                let kick = match id {
                    "matinee_skirt" | "regent_skirt" => 0.25,
                    "deco_skirt" | "tulip_skirt" => 0.32,
                    "mod_skirt" | "aline_skirt" => 0.18,
                    "school_skirt" | "promenade_skirt" | "market_skirt" => 0.11,
                    "wrap_skirt" | "kilt_skirt" | "raindrop_skirt" => 0.16,
                    _ => 0.,
                };
                depth += hip_width * kick * t * t;
            }
            let target = [
                -(radius + hip_width * flare) * s,
                start - (start - hip + length) * t - length * drop,
                hip_width * (0.11 - 0.06 * t)
                    - (depth + hip_width * flare) * c.signum() * c.abs().sqrt(),
            ];
            for k in 0..3 {
                let weight = if full && k == 1 { 1. } else { blend };
                p[k] += (target[k] - p[k]) * weight;
            }
        }
    }
}
