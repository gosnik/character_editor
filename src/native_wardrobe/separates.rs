//! Lower-body cuts use the original blocks' skin bindings and occlusion.
//! Shape trousers around each leg in neutral space, skirts around both legs
//! in fitted space (native_tailoring::drape_skirt).
use super::*;

struct Cut {
    id: &'static str,
    label: &'static str,
    block: &'static str,
    fabric: &'static str,
    base: &'static str,
    accent: &'static str,
}
const fn design(
    id: &'static str,
    label: &'static str,
    block: &'static str,
    fabric: &'static str,
    base: &'static str,
    accent: &'static str,
) -> Cut {
    Cut {
        id,
        label,
        block,
        fabric,
        base,
        accent,
    }
}
const MIDI: &str = "pencil_skirt_midi";
const MAXI: &str = "pencil_skirt_maxi";
#[rustfmt::skip]
const CUTS:&[Cut]=&[
    design("country_slacks","Country trousers","trousers","tweed","#735747","#a48a76"),
    design("dance_slacks","Dance hall slacks","trousers","suiting","#302e3a","#c89a59"),
    design("plus_fours","Fairway plus fours","trousers","gingham","#876343","#edc889"),
    design("ledger_pants","Ledger trousers","trousers","suiting","#272632","#ad9260"),
    design("mill_pants","Mill trousers","trousers","linen","#60402d","#b69460"),
    design("pleat_pants","Box pleat trousers","trousers","suiting","#413b33","#d2bb8f"),
    design("news_pants","Newsboy shorts","cargo_shorts","suiting","#654630","#b49360"),
    design("ranch_jeans","Ranch jeans","trousers","denim","#273d56","#d9a458"),
    design("rail_jeans","Railway jeans","trousers","denim","#30547c","#edb369"),
    design("garden_pants","Garden cargos","fatigue_pants","workwear","#455846","#e5c089"),
    design("paint_pants","Painter trousers","trousers","linen","#d7bf94","#635346"),
    design("deck_shorts","Deck shorts","cargo_shorts","denim","#527ca0","#ffe6bb"),
    design("pastry_skirt","Pastry apron skirt",MIDI,"linen","#d98ea5","#fff0d8"),
    design("market_skirt","Market apron skirt",MIDI,"linen","#18777a","#bd8754"),
    design("cafe_skirt","Café scallop skirt",MIDI,"suiting","#192d55","#fff1d2"),
    design("kitchen_pants","Kitchen check trousers","trousers","gingham","#e2d6bf","#465253"),
    design("patrol_pants","Patrol trousers","trousers","suiting","#273550","#556584"),
    design("stove_jeans","Stovepipe jeans","trousers","denim","#293e65","#d49b57"),
    design("tux_pants","Evening trousers","trousers","suiting","#302e37","#141421"),
    design("rider_pants","Riding breeches","trousers","workwear","#874832","#4c291f"),
    design("station_pants","Station trousers","trousers","suiting","#1d355f","#d8aa48"),
    design("forge_pants","Forge work trousers","trousers","workwear","#2d312f","#875a3c"),
    design("regent_skirt","Carriage skirt",MAXI,"suiting","#343958","#716e8f"),
    design("matinee_skirt","Concert pleats",MIDI,"suiting","#303452","#535a81"),
    design("sundial_skirt","Saddle skirt",MIDI,"nappa","#744634","#ba8052"),
    design("lilac_skirt","Garden skirt",MIDI,"bouquet","#fff2db","#994681"),
    design("cameo_skirt","Bustle skirt",MAXI,"satin","#713451","#f2c787"),
    design("deco_skirt","Deco scallops",MIDI,"satin","#21656b","#ffe0a3"),
    design("orchard_skirt","Orchard gored skirt",MIDI,"linen","#344f47","#b6caa2"),
    design("promenade_skirt","Button-through skirt",MIDI,"linen","#4567a1","#ffdbab"),
    design("jive_skirt","Circle skirt",MIDI,"satin","#ffdf82","#fff5da"),
    design("mod_skirt","Mod mini",MIDI,"jersey","#314eac","#fff9df"),
    design("school_skirt","Box pleats",MIDI,"suiting","#253d64","#d5b689"),
    design("swing_skirt","Swing skirt",MIDI,"satin","#dc9336","#ffedbc"),
    design("aline_skirt","A-line skirt",MIDI,"denim","#3c6383","#d59d59"),
    design("petal_skirt","Petal skirt",MIDI,"linen","#aa4368","#ffc790"),
    design("walking_skirt","Walking skirt",MAXI,"suiting","#294a44","#a9bda4"),
    design("prairie_skirt","Prairie skirt",MAXI,"linen","#ab4e36","#f1d2a6"),
    design("trumpet_skirt","Trumpet skirt",MAXI,"satin","#583750","#cfa771"),
    design("folk_skirt","Folk skirt",MIDI,"linen","#227275","#f0b26a"),
    design("wrap_skirt","Wrap skirt",MIDI,"linen","#8b4f3d","#f4cf91"),
    design("kilt_skirt","Highland kilt",MIDI,"tweed","#314b43","#d5af65"),
    design("mermaid_skirt","Mermaid skirt",MAXI,"satin","#245c78","#b7dce1"),
    design("raindrop_skirt","Raindrop skirt",MIDI,"satin","#536a9e","#f5d7a1"),
    design("tulip_skirt","Tulip skirt",MIDI,"bouquet","#9c3f68","#ffd0aa"),
    design("tiered_skirt","Tiered skirt",MAXI,"linen","#735d9c","#f1c48b"),
    design("capri_pants","Riviera capris","trousers","suiting","#343144","#e9ab67"),
    design("pedal_pushers","Pedal pushers","trousers","denim","#2d6680","#efc78a"),
    design("culottes","Sail loft culottes","trousers","linen","#246763","#ffce93"),
    design("palazzo_pants","Gallery palazzos","trousers","linen","#b77023","#fff0bf"),
    design("barrel_jeans","Barrel jeans","trousers","denim","#325678","#e3ab72"),
    design("utility_cargos","Utility cargos","trousers","workwear","#73644f","#ddc591"),
    design("bell_bottoms","Bell bottoms","trousers","denim","#385580","#edba70"),
    design("sailor_pants","Sailor trousers","trousers","suiting","#263957","#e5b168"),
    design("field_pants","Field trousers","fatigue_pants","workwear","#625e37","#b2b688"),
    design("track_pants","Track pants","trousers","jersey","#653445","#e4bf9a"),
    design("bermuda","Bermuda shorts","cargo_shorts","khaki","#b98c55","#edc690"),
    design("court_shorts","Court shorts","cargo_shorts","jersey","#306c60","#eddbbc"),
];

pub(super) fn register(schema: &mut Value) {
    let choices = schema["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|f| f["id"] == "bottom")
        .unwrap()["choices"]
        .as_array_mut()
        .unwrap();
    for c in CUTS {
        choices.push(json!({"id":c.id,"name":c.label}));
    }
    for c in CUTS {
        let mut patterns = vec![c.fabric];
        if matches!(c.id, "dance_slacks" | "ledger_pants" | "tux_pants") {
            patterns.push("tweed");
        }
        if c.id.ends_with("_skirt") {
            patterns.extend(["bouquet", "mosaic"].into_iter().filter(|&p| p != c.fabric));
        }
        for p in ["linen", "denim", "suiting", "satin", "striped", "solid"] {
            if p != c.fabric {
                patterns.push(p);
            }
        }
        schema["garments"].as_array_mut().unwrap().push(json!({
            "id":c.id,"label":c.label,"slot":"bottom","patterns":patterns,"color":c.base,"color2":c.accent
        }));
    }
}

pub(super) fn block(id: &str) -> &str {
    CUTS.iter()
        .find(|c| c.id == id)
        .map_or_else(|| knits::block(id), |c| c.block)
}

pub(super) fn cut(bake: &Bake, id: &str) -> Option<Vec<Template>> {
    let Some(cut) = CUTS.iter().find(|c| c.id == id) else {
        return knits::cut(bake, id, false);
    };
    let skirt = matches!(cut.block, MIDI | MAXI);
    // These high-waisted skirts carry the waistband on the yoke itself.
    // The pencil block's separate low-rise strap would cut through it.
    let high = matches!(
        id,
        "regent_skirt" | "matinee_skirt" | "sundial_skirt" | "lilac_skirt"
    );
    let panels = if skirt && !high { 2 } else { 1 };
    let mut parts = bake.parts.get(cut.block)?.get(..panels)?.to_vec();
    for (i, part) in parts.iter_mut().enumerate() {
        part.name = format!("{id}_{i}");
        part.material = json!({"name":cut.label,"color":cut.base,"roughness":if cut.fabric=="satin"{0.45}else{0.86},"alpha":"opaque","doubleSided":true});
        if trouser(id)
            || fitted_leg(id)
            || matches!(
                id,
                "regent_skirt"
                    | "matinee_skirt"
                    | "sundial_skirt"
                    | "lilac_skirt"
                    | "pastry_skirt"
                    | "market_skirt"
                    | "cafe_skirt"
                    | "forge_pants"
                    | "station_pants"
                    | "kitchen_pants"
            )
        {
            part.material["defaultTrim"] = json!(cut.accent);
        }
        if skirt {
            continue;
        }
        for [x, y, z] in &mut part.positions {
            let down = (-*y).max(0.);
            let knee = ((down - 3.4) / 3.64).clamp(0., 1.);
            let thigh = (down / 1.45).min(1.);
            let cuff = ((down - 6.38) / 0.47).clamp(0., 1.);
            let axis = x.signum() * (0.93 + 0.178 * down);
            let center = 0.26 - 0.04 * down;
            let ease = match id {
                "country_slacks" => thigh * (0.075 + 0.12 * knee),
                "dance_slacks" => thigh * (0.10 + 0.17 * knee),
                "plus_fours" => {
                    thigh * (0.24 + 0.27 * (1. - ((down - 3.65) / 1.38).powi(2)).max(0.))
                }
                // Keep these work trousers clear of the leg without opening
                // out over the knee or pulling sharply back into the cuff.
                "ledger_pants" => 0.07 * thigh + 0.045 * knee,
                "mill_pants" => 0.11 * thigh * (1. - 0.18 * cuff),
                "news_pants" => 0.54 * thigh * (1. - ((down - 1.28) / 0.61).clamp(0., 1.)),
                "ranch_jeans" => 0.14 * thigh + 0.36 * knee.powi(2),
                "rail_jeans" => 0.24 * thigh + 0.11 * cuff,
                "garden_pants" => 0.14 * thigh + 0.20 * (1. - knee) * thigh,
                "paint_pants" => thigh * (0.19 + 0.06 * (down * 5.).sin()),
                "deck_shorts" => 0.22 * thigh + 0.08 * thigh.powi(2),
                "kitchen_pants" => 0.20 * thigh * (1. - 0.42 * cuff),
                "patrol_pants" => 0.02 * thigh,
                "tux_pants" => 0.04 * thigh + 0.03 * knee,
                "stove_jeans" => 0.02 * knee,
                "rider_pants" => 0.14 * thigh * (1. - ((down - 2.) / 1.6).clamp(0., 1.)),
                "station_pants" => 0.09 * thigh + 0.08 * knee,
                "forge_pants" => 0.16 * thigh + 0.12 * knee * (1. - cuff),
                "capri_pants" => 0.08 * thigh,
                "pedal_pushers" => (0.08 + 0.16 * knee) * thigh,
                "culottes" => thigh * (0.12 + 0.44 * (down / 5.65).powi(2) + 0.25 * knee),
                "palazzo_pants" => thigh * (0.18 + 0.46 * (down / 6.9).powi(2) + 0.48 * cuff),
                "barrel_jeans" => {
                    thigh * (0.15 + 0.52 * (1. - ((down - 3.74) / 3.03).powi(2)).max(0.))
                }
                "utility_cargos" => thigh * (0.32 + 0.09 * (down * 4.2).cos()),
                "bell_bottoms" => 0.06 * thigh + 1.16 * knee.powi(2),
                "sailor_pants" => 0.11 * thigh + 0.52 * knee,
                "field_pants" => thigh * (0.14 + 0.17 * (down * 1.24).sin().abs()) * (1. - cuff),
                "track_pants" => {
                    // Keep the leg continuous across the knee. Gather only
                    // the last few centimetres of jersey above the ankle rib.
                    let fold = ((down - 5.55) / 0.8).clamp(0., 1.);
                    thigh * (0.09 + 0.12 * knee + 0.038 * fold * (down * 8.).cos()) * (1. - cuff)
                }
                "bermuda" => 0.19 * thigh,
                _ => 0.32 * thigh.powi(2),
            };
            *x += (*x - axis) * ease;
            *z += (*z - center) * ease;
            *y -= match id {
                "bermuda" => 0.66 * thigh * thigh,
                "bell_bottoms" => 0.28 * knee,
                "field_pants" => 0.22 * cuff,
                _ => 0.,
            };
        }
    }
    Some(parts)
}

// Transfer whole ring strips to the trim material. Sharing the edge positions
// and bindings avoids a second overlapping surface or a gap during animation.
pub(super) fn hem(cloth: &mut NativePart, styles: &Value) -> Option<NativePart> {
    let id = cloth.name.strip_suffix("_0")?;
    let style = &styles[id];
    if !matches!(style["finish"].as_str(), Some("tailored" | "contrast")) {
        return None;
    }
    let bands: &[usize] = match id {
        "regent_skirt" => &[2, 4],
        "matinee_skirt" => &[0],
        "sundial_skirt" => &[1],
        "lilac_skirt" => &[0],
        "cameo_skirt" => &[0, 3, 5],
        "deco_skirt" => &[0, 2, 6],
        "orchard_skirt" => &[1],
        "promenade_skirt" => &[0, 1],
        "jive_skirt" => &[0, 3],
        "mod_skirt" => &[1, 2],
        "school_skirt" => &[2],
        "swing_skirt" => &[0, 2],
        "petal_skirt" => &[0],
        "walking_skirt" => &[1, 4],
        "prairie_skirt" => &[0, 8, 16],
        "trumpet_skirt" => &[0, 1],
        "folk_skirt" => &[1, 2, 4, 7],
        "wrap_skirt" => &[0, 2],
        "kilt_skirt" => &[1, 3],
        "mermaid_skirt" => &[0, 1, 3],
        "raindrop_skirt" => &[0, 2],
        "tulip_skirt" => &[1],
        "tiered_skirt" => &[0, 7, 15],
        "pastry_skirt" => &[0, 2],
        "market_skirt" => &[0, 1],
        "cafe_skirt" => &[0, 2],
        _ => return None,
    };
    const N: usize = crate::native_tailoring::SKIRT_RING;
    let rings = cloth.positions.len() / N;
    let mut trim = cloth.clone();
    trim.name = format!("{id}_hem");
    trim.indices.clear();
    let mut write = 0;
    for start in (0..cloth.indices.len()).step_by(3) {
        let triangle = &cloth.indices[start..start + 3];
        let lower = *triangle.iter().max().unwrap() as usize / N;
        if bands.contains(&(rings - 1 - lower)) {
            trim.indices.extend_from_slice(triangle);
        } else {
            cloth.indices.copy_within(start..start + 3, write);
            write += 3;
        }
    }
    cloth.indices.truncate(write);
    knits::compact(&mut trim);
    let cut = CUTS.iter().find(|c| c.id == id).unwrap();
    let color = style["trimColor"].as_str().unwrap_or(cut.accent);
    trim.material = json!({"name":"Hem binding","studioAccent":true,"color":color,"roughness":0.68,"alpha":"opaque","doubleSided":true});
    Some(trim)
}

// Follow the actual ankle and thigh rings. The baked turn-under can fold
// through a wider calf, especially as the ankle bends in a running pose.
pub(super) fn fit_cuffs(
    part: &mut NativePart,
    coords: &[[f32; 3]],
    normals: &[Vec3],
    neutral: &[[f32; 3]],
    rolled: bool,
) {
    let Some(id) = part.name.strip_suffix("_0") else {
        return;
    };
    if rolled || trouser(id) || fitted_leg(id) {
        // Ease the seat and waistband over fuller hips before fitting the shirt.
        for (p, r) in part.positions.iter_mut().zip(&part.refs) {
            let y = neutral[r[0] as usize][1];
            let radial = Vec3::new(p[0], 0., p[2] - 0.22).normalize_or_zero();
            *p = (Vec3::from(*p) + radial * 0.085 * ((y - 0.78) / 0.72).clamp(0., 1.)).to_array();
        }
    }
    let short = matches!(id, "cargo_shorts" | "deck_shorts" | "news_pants");
    if !short
        && !fitted_leg(id)
        && !matches!(
            id,
            "ledger_pants"
                | "mill_pants"
                | "pleat_pants"
                | "garden_pants"
                | "ranch_jeans"
                | "rail_jeans"
                | "paint_pants"
                | "kitchen_pants"
                | "station_pants"
                | "forge_pants"
        )
    {
        return;
    }
    let mut seen = BTreeSet::new();
    for (p, r) in part.positions.iter_mut().zip(&part.refs) {
        let v = r[0] as usize;
        let down = -neutral[v][1];
        let fade = if short {
            (down - 0.18) / 0.64
        } else {
            (down - 5.41) / 0.88
        };
        if fade <= 0. {
            continue;
        }
        let gap = if short {
            let puff = (1. - ((down - 0.92) / 0.56).powi(2)).max(0.);
            (0.11 + if id == "news_pants" { 0.12 * puff } else { 0. })
                * (neutral[v][0].abs() - 0.16).clamp(0.65, 1.)
        } else {
            0.16
        } - if seen.insert(v) { 0. } else { 0.045 };
        let fitted = Vec3::from(coords[v]) + normals[v] * gap;
        *p = Vec3::from(*p).lerp(fitted, fade.min(1.)).to_array();
    }
}

pub(crate) fn crop_length(id: &str) -> Option<f32> {
    match id {
        "plus_fours" => Some(5.65),
        "capri_pants" => Some(6.05),
        "pedal_pushers" => Some(5.65),
        "culottes" => Some(5.75),
        _ => None,
    }
}

pub(super) fn turned_length(id: &str) -> Option<f32> {
    match id {
        "country_slacks"
        | "dance_slacks"
        | "pleat_pants"
        | "ledger_pants"
        | "mill_pants"
        | "palazzo_pants"
        | "barrel_jeans"
        | "utility_cargos"
        | "bell_bottoms" => {
            Some(7.)
        }
        _ => crop_length(id),
    }
}

pub(crate) fn fitted_leg(id: &str) -> bool {
    matches!(
        id,
        "patrol_pants" | "stove_jeans" | "tux_pants" | "rider_pants" | "track_pants"
    )
}

pub(crate) fn trouser(id: &str) -> bool {
    turned_length(id).is_some()
}

// Cut after projecting the pocket artwork so the template's source indices
// remain stable. Each new fold shares its border vertex's skin influences.
pub(super) fn turn_cuffs(
    part: &mut NativePart,
    pattern: &[[f32; 3]],
    length: f32,
    loafers: bool,
) -> Result<(), String> {
    let soft_break = loafers && part.name == "country_slacks_0";
    if pattern.len() != part.positions.len() {
        return Err(format!("Missing trouser pattern for {}", part.name));
    }
    let mut edges = BTreeMap::new();
    part.indices = part
        .indices
        .chunks_exact(3)
        .filter(|tri| tri.iter().all(|&i| pattern[i as usize][1] > -length))
        .inspect(|t| {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                if [a, b]
                    .iter()
                    .all(|&i| pattern[i as usize][1] < -length + 0.65)
                {
                    edges.entry((a.min(b), a.max(b))).or_insert((a, b, 0)).2 += 1;
                }
            }
        })
        .flatten()
        .copied()
        .collect();
    let depth = match part.name.as_str() {
        "pedal_pushers_0" => 0.39,
        "capri_pants_0" => 0.23,
        "country_slacks_0" | "pleat_pants_0" => 0.31,
        "stove_jeans_0" => 0.25,
        "ledger_pants_0" => 0.27,
        "mill_pants_0" => 0.30,
        "ranch_jeans_0" if length < 6. => 0.26,
        "ranch_jeans_0" => 0.36,
        "dance_slacks_0" => 0.42,
        "bell_bottoms_0" => 0.27,
        "plus_fours_0" => 0.28,
        "palazzo_pants_0" => 0.36,
        "barrel_jeans_0" => 0.29,
        "utility_cargos_0" => 0.35,
        _ => 0.13,
    };
    for sign in [-1., 1.] {
        let rim: Vec<_> = edges
            .values()
            .filter(|&&(a, _, n)| n == 1 && sign * pattern[a as usize][0] > 0.)
            .map(|&(a, b, _)| (a, b))
            .collect();
        let mut prev: BTreeMap<_, _> = rim.iter().map(|&(a, _)| (a, a)).collect();
        if prev.len() < 8
            || prev.len() != rim.len()
            || rim.iter().any(|&(_, b)| !prev.contains_key(&b))
        {
            return Err(format!("Broken cuff on {}", part.name));
        }
        let center = rim
            .iter()
            .map(|&(a, _)| Vec3::from(part.positions[a as usize]))
            .sum::<Vec3>()
            / rim.len() as f32;
        let axis = Vec3::new(0.178 * sign, -1., -0.04).normalize();
        // Remove angular kinks where the cut crosses a diagonal between
        // courses. Average both neighbours before changing any positions.
        let mut smooth = BTreeMap::new();
        for &(a, b) in &rim {
            *smooth.entry(a).or_insert(Vec3::ZERO) += Vec3::from(part.positions[b as usize]);
            *smooth.entry(b).or_insert(Vec3::ZERO) += Vec3::from(part.positions[a as usize]);
        }
        for &(a, _) in &rim {
            let p = Vec3::from(part.positions[a as usize]).lerp(smooth[&a] * 0.5, 0.48);
            let level = (p - center).dot(axis);
            let drop = match part.name.as_str() {
                // The foot tips up into the front of a wide hem on heel
                // strike. Cut a swept opening while keeping the back long.
                "bell_bottoms_0" => {
                    let front = ((p.z - center.z - 0.12) / 0.94).clamp(0., 1.);
                    0.2 - 0.71 * front * front * (3. - 2. * front)
                }
                "ranch_jeans_0" | "mill_pants_0" | "ledger_pants_0" if length < 7. => 0.09,
                "pedal_pushers_0" => 0.095,
                "culottes_0" => 0.37,
                "country_slacks_0" if soft_break => {
                    // Let the back fall over the heel. The toe turns up
                    // towards the front of the cuff at heel strike.
                    let front = ((p.z - center.z + 0.44) / 1.28).clamp(0., 1.);
                    0.38 - 0.105 * front * front * (3. - 2. * front)
                }
                "country_slacks_0" => 0.26,
                _ => 0.2,
            };
            part.positions[a as usize] = (p + axis * (drop - level * 0.97)).to_array();
        }
        if soft_break {
            // The cloth buckles on the instep in two opposing diagonal
            // folds. Shape the existing shin courses without detaching
            // the rolled edge or changing their leg bindings.
            for (i, p) in part.positions.iter_mut().take(pattern.len()).enumerate() {
                if sign * pattern[i][0] <= 0. || prev.contains_key(&(i as u32)) {
                    continue;
                }
                let delta = Vec3::from(*p) - center;
                let up = -delta.dot(axis);
                if !(-0.1..1.95).contains(&up) {
                    continue;
                }
                let radial = (delta + axis * up).normalize_or_zero();
                let outside = sign * radial.x;
                let front = (0.5 + 0.5 * radial.z).clamp(0., 1.);
                let fold = |level: f32, span: f32| {
                    (1. - ((up - level) / span).powi(2)).max(0.).powi(2)
                };
                let lower = fold(0.32 + 0.26 * outside + 0.06 * sign, 0.52);
                let upper = fold(1.03 - 0.32 * outside, 0.56);
                let fullness = (0.13 + 0.105 * front) * lower + 0.125 * front * upper;
                *p = (Vec3::from(*p) + radial * fullness + axis * (0.14 * lower)).to_array();
            }
        }
        for (height, thickness) in [
            (0.03, 0.048),
            (0., 0.082),
            (-depth, 0.084),
            (-depth - 0.018, 0.029),
        ] {
            let mut next = BTreeMap::new();
            for &(a, _) in &rim {
                let i = a as usize;
                let delta = Vec3::from(part.positions[i]) - center;
                let radial = (delta - axis * delta.dot(axis)).normalize_or_zero();
                next.insert(a, part.positions.len() as u32);
                part.positions
                    .push((center + delta + axis * height + radial * thickness).to_array());
                part.refs.push(part.refs[i]);
                part.ref_weights.push(part.ref_weights[i]);
                part.uvs
                    .push([part.uvs[i][0], part.uvs[i][1] - height * 0.11]);
            }
            for &(a, b) in &rim {
                part.indices
                    .extend([prev[&b], prev[&a], next[&a], prev[&b], next[&a], next[&b]]);
            }
            prev = next;
        }
    }
    knits::compact(part);
    Ok(())
}

// Hang the cloth from the thigh instead of following every change in
// muscle diameter. Measure each leg separately in the fitted A pose.
pub(super) fn drape_legs(part: &mut NativePart, pattern: &[[f32; 3]], length: f32) {
    let wide = matches!(part.name.as_str(), "palazzo_pants_0" | "culottes_0");
    let flared = part.name == "bell_bottoms_0";
    let barrel = matches!(part.name.as_str(), "barrel_jeans_0" | "ranch_jeans_0");
    let cargo = part.name == "utility_cargos_0";
    let id = part.name.trim_end_matches("_0");
    let fitted = fitted_leg(id);
    let pressed = matches!(
        id,
        "country_slacks" | "dance_slacks" | "pleat_pants" | "patrol_pants" | "tux_pants"
    );
    let work_trouser = matches!(id, "ledger_pants" | "mill_pants");
    let gathered = part.name == "plus_fours_0";
    if !fitted && !wide && !flared && !barrel && !cargo && !pressed && !work_trouser && !gathered {
        return;
    }
    for side in [-1., 1.] {
        let section = |start: f32, end: f32| {
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = Vec3::splat(f32::NEG_INFINITY);
            for (&q, &p) in pattern.iter().zip(&part.positions) {
                if q[0] * side > 0. && (start..end).contains(&-q[1]) {
                    lo = lo.min(Vec3::from(p));
                    hi = hi.max(Vec3::from(p));
                }
            }
            ((lo + hi) * 0.5, (hi - lo) * 0.5)
        };
        let (thigh, hip) = section(1.7, 2.3);
        let (end, _) = section(length - 0.45, length);
        let (_, calf) = section(4.75, 5.45);
        if !thigh.is_finite() || !end.is_finite() || !calf.is_finite() {
            continue;
        }
        for (&q, p) in pattern.iter().zip(&mut part.positions) {
            if side * q[0] <= 0. || -q[1] < 1.9 || -q[1] > length {
                continue;
            }
            let down = -q[1];
            let height = ((thigh.y - p[1]) / (thigh.y - end.y).max(0.1)).clamp(0., 1.);
            let mut axis = thigh.lerp(end, height);
            axis.y = p[1];
            let delta = Vec3::from(*p) - axis;
            let ease = if fitted {
                match id {
                    "track_pants" => 1.02 - 0.20 * height,
                    "rider_pants" => 1. - 0.40 * (height * 2.3).min(1.),
                    "stove_jeans" => 0.88 - 0.18 * height,
                    "tux_pants" => 0.97 - 0.26 * height,
                    _ => 0.94 - 0.34 * height,
                }
            } else if id == "pleat_pants" {
                // Leave fullness below the doubled waist pleats, then
                // press a straight crease through the calf to the turn-up.
                1.06 - 0.22 * height + 0.035 * (1. - ((down - 6.3) / 0.42).powi(2)).max(0.)
            } else if id == "country_slacks" {
                1. - 0.15 * height
            } else if pressed {
                // A gentle taper and a small break just above the turn-up.
                1. - 0.21 * height + 0.05 * (1. - ((down - 6.25) / 0.38).powi(2)).max(0.)
            } else if work_trouser {
                // Let a straight work trouser hang from the thigh, with just
                // enough taper to sit cleanly over its turned hem.
                1.01 - 0.10 * height + 0.025 * (1. - ((down - 6.25) / 0.42).powi(2)).max(0.)
            } else if gathered {
                // Gather the knee into a fitted band at the upper calf.
                1.10 + 0.10 * height - 0.29 * height.powi(6)
            } else if flared {
                // Keep the knee close, then open the leg over the shoe.
                0.96 - 0.18 * height + 0.46 * ((down - 3.8) / 3.2).clamp(0., 1.).powi(2)
            } else if wide {
                1.05 + 0.055 * height
            } else if id == "ranch_jeans" {
                1.02 - 0.08 * height
            } else if barrel {
                1.07 - 0.35 * height.powi(3)
            } else {
                0.96 - 0.20 * height.powi(4) + 0.06 * (down * 7.1).cos()
            };
            let mut rx = hip.x.max(calf.x) * ease;
            let rz = hip.z.max(calf.z * 0.92) * ease;
            rx = rx.min(axis.x.abs() - 0.06);
            let r = (delta.x / rx.max(0.1)).hypot(delta.z / rz.max(0.1));
            let amount = ((down - 1.9) / 1.22).clamp(0., 1.)
                * if fitted {
                    // Return smoothly to the ankle opening fitted over the boot.
                    0.72 * ((6.26 - down) / 1.1).clamp(0., 1.)
                } else if pressed || work_trouser || gathered {
                    0.81
                } else if wide || flared {
                    0.92
                } else if barrel {
                    0.73
                } else {
                    0.60
                };
            // Keep the shin clearance fitted underneath the rolled denim.
            let mut scale = 1. + amount * (1. / r.max(0.53) - 1.);
            if id == "stove_jeans" && length < 7. {
                scale = scale.max(1. + 0.16 * ((down - 4.5) / 0.85).clamp(0., 1.));
            }
            if id == "ranch_jeans" {
                // The cuff exposes the upper calf as the knee flexes.
                scale = scale.max(1. + 0.08 * ((down - 3.8) / 0.85).clamp(0., 1.));
            }
            let mut offset = delta * scale;
            if id == "ranch_jeans" && length < 6. {
                // Draw the boot cut back in below the knee. Keep the depth
                // over the moving calf and taper only the side seams.
                let shin = ((down - 4.05) / 1.45).clamp(0., 1.);
                offset.x *= 1. - 0.16 * shin * shin * (3. - 2. * shin);
            }
            if work_trouser && length < 7. {
                // The boot shaft leans back towards the heel. Ease the rear
                // fold over its collar without flaring the front at the shin.
                let shaft = ((down - 4.75) / 0.96).clamp(0., 1.);
                offset = delta * scale.max(1. + 0.38 * shaft);
                offset.z -= 0.24 * shaft * (-offset.z * 1.7).clamp(0., 1.);
            }
            if id == "ranch_jeans" || (cargo && length < 6.) {
                // Gather the cloth behind the knee as it folds over the shin.
                let knee = (1. - ((down - 3.35) / 1.75).powi(2)).max(0.);
                let gather = if cargo { 0.14 } else { 0.32 };
                offset.z += gather * knee * (-offset.z).max(0.);
            }
            if pressed {
                let crease = (1. - (offset.x / rx.max(0.1)).abs() * 3.6).max(0.);
                offset.z *= 1. + 0.085 * crease * amount;
            } else if gathered {
                // The back of the knee folds against the exposed calf in a
                // stride. Keep the fullness on the front and sides there.
                let back = (-offset.z / rz.max(0.1)).clamp(0., 1.);
                let knee = (1. - ((down - 3.3) / 1.85).powi(2)).max(0.);
                offset.z *= 1. - 0.43 * back * knee;
                let folds = (10. * offset.z.atan2(offset.x)).cos();
                offset *= 1. + 0.036 * (1. + folds) * height.powi(3);
            }
            *p = (axis + offset).to_array();
        }
    }
}
