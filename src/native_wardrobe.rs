//! Native runtime for the offline-baked Ara procedural wardrobe.
//!
//! The baker records each procedural mesh in its neutral body pose plus three
//! body references per vertex.  Reconstructing from those references keeps
//! garments attached to every MakeHuman morph without invoking Node or Ara.
mod earrings;
pub mod eyewear;
pub mod millinery;
pub mod neckwear;
pub mod pouches;
pub mod gloves;
pub mod footwear;
mod knits;
mod bodices;
pub(crate) mod trades;
pub(crate) mod outerwear;
pub(crate) mod hoods;
pub(crate) mod overshirts;
pub(crate) mod separates;

// All fitted parts share the same built-in defaults. Library-dependent
// animation and garment imports are resolved separately by the host.
static SCHEMA: std::sync::LazyLock<Value> = std::sync::LazyLock::new(crate::ara::native_catalog);

/// Coats whose lower sleeves have a separate, fitted wrist opening.
pub fn adjustable_sleeves(id: &str) -> bool {
    outerwear::long_sleeves(id) || short_sleeve_option(id)
}

/// These cuts originally ended at the upper arm. A missing sleeve setting
/// must keep that silhouette when an existing outfit is reconstructed.
pub fn short_sleeve_option(id: &str) -> bool {
    matches!(id, "open_cardigan" | "linen_overshirt")
}

pub(crate) fn inset_sleeves(params: &Value, id: &str) -> bool {
    outerwear::long_sleeves(id) || (short_sleeve_option(id)
        && matches!(params["garmentStyles"][id]["sleeves"].as_str(), Some("pushed" | "full")))
}

pub(crate) fn pushed_sleeves(params: &Value, id: &str) -> bool {
    adjustable_sleeves(id) && params["garmentStyles"][id]["sleeves"] == "pushed"
}

pub(crate) fn uses_knitwear_panel(id: &str) -> bool {
    knits::block(id) != id
}

// Set ID, display name, independent top and bottom IDs.
const DRESSES: &[(&str, &str, &str, &str)] = &[
    ("regent_dress", "Regent walk", "regent_blouse", "regent_skirt"),
    ("matinee_dress", "Matinee", "matinee_blouse", "matinee_skirt"),
    ("sundial_dress", "Sundial", "sundial_blouse", "sundial_skirt"),
    ("lilac_dress", "Lilac garden", "lilac_blouse", "lilac_skirt"),
    ("cameo_dress", "Cameo evening", "cameo_blouse", "cameo_skirt"),
    ("deco_dress", "Jazz club", "deco_blouse", "deco_skirt"),
    ("orchard_dress", "Orchard tea", "orchard_blouse", "orchard_skirt"),
    ("promenade_dress", "Promenade", "promenade_blouse", "promenade_skirt"),
    ("jive_dress", "Lemon swing", "jive_blouse", "jive_skirt"),
    ("mod_dress", "Mod club", "mod_blouse", "mod_skirt"),
];

pub(crate) fn pullover_trim(id: &str) -> Option<&'static str> {
    Some(match id {
        "sunset_knit" => "#a33e1d",
        "scholar_knit" | "porch_knit" => "#f4ebd9",
        "links_knit" => "#fff4d9",
        "cricket_knit" => "#243853",
        "fjord_knit" => "#f6f1dc",
        "harbour_knit" => "#cf944e",
        "campus_crew" => "#fff5e5",
        "maple_knit" => "#ffc073",
        _ => return None,
    })
}

pub(crate) fn is_shirt(id: &str) -> bool {
    pullover_trim(id).is_some() || crate::native_tailoring::shirting::trim(id).is_some()
}

pub(crate) fn short_shirt(id: &str) -> bool {
    knits::block(id) != "uniform_shirt_long"
}

pub(crate) fn is_bodice(id: &str) -> bool {
    is_shirt(id)
        || trades::design(id).is_some() || DRESSES.iter().any(|&(_, _, top, _)| top == id)
}

pub(crate) fn register_cuts(schema: &mut Value) {
    knits::register(schema);
    separates::register(schema);
    trades::register(schema);
    outerwear::register(schema);
    earrings::register(schema);
    eyewear::register(schema);
    neckwear::register(schema);
    pouches::register(schema);
    gloves::register(schema);
    millinery::register(schema);
    footwear::period::register(schema);
    for &(id, label, top, bottom) in DRESSES {
        let choices = schema["fields"].as_array_mut().unwrap().iter_mut()
            .find(|f| f["id"] == "outfit").unwrap()["choices"].as_array_mut().unwrap();
        choices.push(json!({"id":id,"name":format!("{label} dress")}));
        schema["outfit_sets"].as_array_mut().unwrap().push(json!({
            "id":id,"label":label,"top":top,"bottom":bottom,"paired":true
        }));
    }
    schema["garments"].as_array_mut().unwrap().push(json!({
        "id":"combat_boots", "slot":"feet", "label":"Combat boots",
        "color":"#44342b", "color2":"#75563a", "patterns":["nappa","leather","workwear","solid"]
    }));
}
use crate::{
    native_assets::NativeLibrary,
    native_character::{NativePart, SkinWeightSourceTopology},
    native_fit::BodyDeformation,
};
use bevy::prelude::{Mat3, Vec3};
use flate2::read::GzDecoder;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
};

#[derive(Default, Debug)]
pub struct Wardrobe {
    pub parts: Vec<NativePart>,
    /// Occluded quad indices in the original body topology, with an intact skin rim.
    pub hidden_faces: Vec<u32>,
    pub hides_hair: bool,
}

/// Transports authored stock-clothing offsets through a cartoon body field.
/// Invalid legacy bindings retain their established static-offset result.
fn adapt_cartoon_clothing_offsets(
    parts: &mut [NativePart],
    adaptive_clothing: &[bool],
    coords: &[[f32; 3]],
    deformation: &BodyDeformation,
) -> usize {
    let mut adapted = 0;
    for (part, &is_clothing) in parts.iter_mut().zip(adaptive_clothing) {
        if !is_clothing || part.rigid_joint.is_some() {
            continue;
        }
        for index in 0..part.positions.len() {
            let Some(refs) = part.refs.get(index).copied() else {
                continue;
            };
            let Some(weights) = part.ref_weights.get(index).copied() else {
                continue;
            };
            // Legacy proxy fitting accepts unusual bindings. Do not reject a
            // valid legacy garment merely because adaptive transport cannot
            // establish a stable local frame for it.
            if !weights
                .iter()
                .all(|weight| weight.is_finite() && *weight >= 0.)
            {
                continue;
            }
            let mut anchor = Vec3::ZERO;
            let mut valid = true;
            for (&reference, &weight) in refs.iter().zip(weights.iter()) {
                let Some(point) = coords.get(reference as usize) else {
                    valid = false;
                    break;
                };
                anchor += Vec3::from(*point) * weight;
            }
            if !valid || !anchor.is_finite() {
                continue;
            }
            let offset = Vec3::from(part.positions[index]) - anchor;
            let Ok(offset) = deformation.transform_offset(refs, weights, offset) else {
                continue;
            };
            let position = anchor + offset;
            if position.is_finite() {
                part.positions[index] = position.to_array();
                adapted += 1;
            }
        }
    }
    adapted
}

fn is_adaptive_stock_clothing(id: &str, slot: Option<&str>) -> bool {
    id != "briefs" && matches!(slot, Some("top" | "jacket" | "bottom" | "feet"))
}

#[derive(Deserialize)]
struct Bake {
    #[serde(skip)]
    sleeveless: OnceLock<Result<bodices::Pattern, String>>,
    #[serde(skip)]
    high_neck: OnceLock<Result<bodices::Pattern, String>>,
    #[serde(skip)]
    promenade: OnceLock<Result<bodices::Pattern, String>>,
    #[serde(skip)]
    gallery: OnceLock<Result<bodices::Pattern, String>>,
    #[serde(skip)]
    buttoned: OnceLock<Result<Vec<u32>, String>>,
    parts: std::collections::BTreeMap<String, Vec<Template>>,
    #[serde(default)]
    #[serde(rename = "sets")]
    _sets: std::collections::BTreeMap<String, Vec<String>>,
    #[serde(default)]
    hidden_faces: std::collections::BTreeMap<String, Vec<u32>>,
}
#[derive(Clone, Deserialize)]
struct Template {
    name: String,
    positions: Vec<[f32; 3]>,
    indices: Vec<u32>,
    uvs: Vec<[f32; 2]>,
    refs: Vec<[u32; 3]>,
    weights: Vec<[f32; 3]>,
    #[serde(default)]
    rigid_joint: Option<String>,
    skin_weight_source_topology: Option<SkinWeightSourceTopology>,
    material: Value,
}

/// Maps an authored neutral attachment frame into its morphed counterpart.
/// Rigid props must use one transform for the whole mesh: moving each vertex
/// through its nearest body references bends a weapon or bag before skinning.
struct RigidTransform {
    neutral_head: Vec3,
    current_head: Vec3,
    neutral_axes: Mat3,
    current_axes: Mat3,
}
impl RigidTransform {
    fn point(&self, point: [f32; 3]) -> [f32; 3] {
        (self.current_head
            + self.current_axes
                * self.neutral_axes.transpose()
                * (Vec3::from(point) - self.neutral_head))
            .to_array()
    }
}
pub(crate) fn joint(meta: &Value, coords: &[[f32; 3]], name: &str) -> Option<Vec3> {
    let indices = meta.get("joints")?.get(name)?.as_array()?;
    if indices.is_empty() {
        return None;
    }
    let mut sum = Vec3::ZERO;
    for index in indices {
        sum += Vec3::from(*coords.get(index.as_u64()? as usize)?);
    }
    Some(sum / indices.len() as f32)
}
fn weapon_frame(meta: &Value, coords: &[[f32; 3]], side: &str) -> Option<(Vec3, Mat3)> {
    let wrist = joint(meta, coords, &format!("wrist.{side}____head"))?;
    let index = joint(meta, coords, &format!("finger2-1.{side}____head"))?;
    let middle = joint(meta, coords, &format!("finger3-1.{side}____head"))?;
    let pinky = joint(meta, coords, &format!("finger5-1.{side}____head"))?;
    let thumb = joint(meta, coords, &format!("finger1-3.{side}____tail"))?;
    let mut palm = (index - wrist).cross(pinky - wrist).normalize_or_zero();
    if (thumb - wrist).dot(palm) < 0. {
        palm = -palm;
    }
    let y = (index - pinky).normalize_or_zero();
    let forward = (middle - wrist).normalize_or_zero();
    let z = (forward - y * forward.dot(y)).normalize_or_zero();
    let x = y.cross(z);
    let mid = (index + pinky) * 0.5;
    Some((mid + palm * 0.24 - forward * 0.12, Mat3::from_cols(x, y, z)))
}
fn rigid_transform(
    meta: &Value,
    neutral: &[[f32; 3]],
    coords: &[[f32; 3]],
    joint_name: Option<&str>,
) -> Option<RigidTransform> {
    let (neutral_head, neutral_axes, current_head, current_axes) = match joint_name? {
        "WeaponR" => {
            let (nh, na) = weapon_frame(meta, neutral, "R")?;
            let (ch, ca) = weapon_frame(meta, coords, "R")?;
            (nh, na, ch, ca)
        }
        "LeftHand" => {
            let (nh, na) = weapon_frame(meta, neutral, "L")?;
            let (ch, ca) = weapon_frame(meta, coords, "L")?;
            (nh, na, ch, ca)
        }
        "Spine2" => {
            let nh = joint(meta, neutral, "spine02")?;
            let ch = joint(meta, coords, "spine02")?;
            (nh, Mat3::IDENTITY, ch, Mat3::IDENTITY)
        }
        _ => return None,
    };
    Some(RigidTransform {
        neutral_head,
        current_head,
        neutral_axes,
        current_axes,
    })
}

// Validate once, before publishing a shared bake. Both the inner-shirt
// mask and the layer separator index into these triangles during fitting.
fn decode_bake(bytes: &[u8], body_vertices: usize) -> Result<Bake, String> {
    let bake: Bake = serde_json::from_slice(bytes).map_err(|e| format!("wardrobe JSON: {e}"))?;
    for part in bake.parts.values().flatten() {
        if part.refs.iter().flatten().any(|&r| r as usize >= body_vertices) {
            return Err(format!("Out-of-range wardrobe binding for {}", part.name));
        }
        if part.indices.len() % 3 != 0
            || part
                .indices
                .iter()
                .any(|&i| i as usize >= part.positions.len())
        {
            return Err(format!(
                "Invalid wardrobe triangle indices for {}",
                part.name
            ));
        }
    }
    // Projected panels need one binding per vertex. Other stock parts
    // (for example rigid props) can legitimately have no skin bindings.
    for (id, parts) in &bake.parts {
        if trades::uses_block(id) || id == "trousers" {
            for part in parts {
                if part.refs.len() != part.positions.len() || part.weights.len() != part.positions.len() {
                    return Err(format!("Missing wardrobe bindings for {}", part.name));
                }
            }
        }
    }
    Ok(bake)
}

fn baked(lib: &NativeLibrary) -> Result<Arc<Bake>, String> {
    static CACHE: OnceLock<Mutex<BTreeMap<PathBuf, Arc<Bake>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));
    if let Some(found) = cache
        .lock()
        .map_err(|_| "wardrobe cache poisoned")?
        .get(&lib.root)
        .cloned()
    {
        return Ok(found);
    }
    let bytes = fs::read(lib.root.join("wardrobe.json.gz"))
        .map_err(|e| format!("wardrobe.json.gz: {e}"))?;
    let mut gz = GzDecoder::new(&bytes[..]);
    let mut text = Vec::new();
    gz.by_ref()
        .take(128 * 1024 * 1024 + 1)
        .read_to_end(&mut text)
        .map_err(|e| format!("wardrobe gzip: {e}"))?;
    if text.len() > 128 * 1024 * 1024 {
        return Err("wardrobe exceeds decompression limit".into());
    }
    let body_vertices = lib.base.arrays.get("positions")
        .ok_or("base positions missing")?.f32()?.len() / 3;
    let parsed = Arc::new(decode_bake(&text, body_vertices)?);
    let mut cache = cache.lock().map_err(|_| "wardrobe cache poisoned")?;
    // Bound retained template libraries when a host swaps asset roots.
    if cache.len() >= 2 && !cache.contains_key(&lib.root) {
        if let Some(key) = cache.keys().next().cloned() {
            cache.remove(&key);
        }
    }
    cache.insert(lib.root.clone(), parsed.clone());
    Ok(parsed)
}
fn s<'a>(p: &'a Value, key: &str) -> Option<&'a str> {
    p.get(key)
        .and_then(Value::as_str)
        .filter(|x| !x.is_empty() && *x != "none")
}
fn strings<'a>(p: &'a Value, key: &str) -> impl Iterator<Item = &'a str> {
    p.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|x| !x.is_empty() && *x != "none")
}
fn style(p: &Value, id: &str, mut material: Value) -> Value {
    let schema = &*SCHEMA;
    let defaults = schema["garments"]
        .as_array()
        .and_then(|a| a.iter().find(|g| g["id"] == id));
    let mut overrides = serde_json::Map::new();
    if let Some(def) = defaults {
        if def["patterns"].as_array().is_some_and(|a| !a.is_empty()) {
            for key in ["color", "color2"] {
                if def[key].is_string() {
                    overrides.insert(key.into(), def[key].clone());
                }
            }
            overrides.insert("pattern".into(), def["patterns"][0].clone());
        }
    }
    if let Some(user) = p["garmentStyles"][id].as_object() {
        for (k, v) in user {
            overrides.insert(k.clone(), v.clone());
        }
    }
    let owned = Value::Object(overrides);
    let o = &owned;
    // The varsity neck rib matches the jersey until a trim dye is chosen.
    if id == "varsity_top" && material["name"] == "Varsity rib" && o["trimColor"].is_string() {
        material["name"] = json!("Contrast rib");
    }
    if crate::native_tailoring::accent(id, &mut material, o) {
        return material;
    }
    let Some(m) = material.as_object_mut() else {
        return material;
    };
    if let Some(c) = o.get("color").and_then(Value::as_str) {
        m.insert("color".into(), json!(c));
    }
    if let Some(c) = o.get("color2").and_then(Value::as_str) {
        m.insert("color2".into(), json!(c));
    }
    // The renderer consumes this explicit selector to pick a baked reusable
    // fabric mask; it is never merely a saved UI value.
    if let Some(pattern) = o.get("pattern").and_then(Value::as_str) {
        m.insert("pattern".into(), json!(pattern));
        if matches!(pattern, "knit" | "rib" | "bands" | "breton") || crate::native_texture::print_pitch(pattern).is_some() {
            m.remove("map");
            m.remove("normalMap");
            return material;
        }
        m.insert(
            "map".into(),
            json!(format!("textures/wardrobe_pattern_{pattern}.png")),
        );
        m.insert(
            "normalMap".into(),
            json!(format!("textures/wardrobe_pattern_{pattern}_n.png")),
        );
    }
    material
}

/// Smooth-enough body normals for moving the tiny clearance on fitted cloth.
/// The garment bake's direct references identify vertices copied from the body
/// surface; their authored displacement is chiefly an outward normal offset.
fn body_normals(coords: &[[f32; 3]], faces: &[u32]) -> Vec<Vec3> {
    let mut normals = vec![Vec3::ZERO; coords.len()];
    for face in faces.chunks_exact(4) {
        let Some((&a, &b, &c, &d)) = face
            .first()
            .zip(face.get(1))
            .zip(face.get(2))
            .zip(face.get(3))
            .map(|(((a, b), c), d)| (a, b, c, d))
        else {
            continue;
        };
        let (Some(a), Some(b), Some(c), Some(d)) = (
            coords.get(a as usize),
            coords.get(b as usize),
            coords.get(c as usize),
            coords.get(d as usize),
        ) else {
            continue;
        };
        // Both triangles contribute so warped quads retain the local surface
        // orientation rather than borrowing one arbitrary diagonal.
        let a = Vec3::from(*a);
        let b = Vec3::from(*b);
        let c = Vec3::from(*c);
        let d = Vec3::from(*d);
        let n = (b - a).cross(c - a) + (c - a).cross(d - a);
        for &vertex in face {
            if let Some(total) = normals.get_mut(vertex as usize) {
                *total += n;
            }
        }
    }
    normals.into_iter().map(Vec3::normalize_or_zero).collect()
}

fn is_shell_vertex(t: &Template, id: &str, vertex: usize) -> bool {
    // This correction is for the body-derived briefs shell. Proxy-based
    // clothing also has direct refs, but its offsets encode authored fitting
    // geometry and must retain their existing deformation behavior.
    if id != "briefs" {
        return false;
    }
    let Some([reference, duplicate_a, duplicate_b]) = t.refs.get(vertex).copied() else {
        return false;
    };
    let exact_ref = reference == duplicate_a
        && reference == duplicate_b
        && t.weights.get(vertex).copied() == Some([1., 0., 0.]);
    exact_ref
}
fn instantiate(
    t: Template,
    coords: &[[f32; 3]],
    neutral: &[[f32; 3]],
    current_normals: &[Vec3],
    params: &Value,
    id: &str,
    rigid_transform: Option<&RigidTransform>,
) -> NativePart {
    // `buildShell` emits each body reference first for the outer brief surface,
    // then again for its hem/inner ring.  Rebuild these two surfaces directly
    // from the morphed body instead of carrying the baked boundary smoothing.
    let mut seen_brief_refs = BTreeSet::new();
    let positions = t
        .positions
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if let Some(transform) = rigid_transform {
                return transform.point(*p);
            }
            let r = t.refs.get(i).copied().unwrap_or([0; 3]);
            let w = t.weights.get(i).copied().unwrap_or([1., 0., 0.]);
            let mut now = [0.; 3];
            let mut old = [0.; 3];
            for k in 0..3 {
                if let (Some(a), Some(b)) = (coords.get(r[k] as usize), neutral.get(r[k] as usize))
                {
                    for d in 0..3 {
                        now[d] += a[d] * w[k];
                        old[d] += b[d] * w[k];
                    }
                }
            }
            let reference = r[0] as usize;
            // Rebuild the body-bound brief shell directly on the morphed body.
            // Its neutral boundary smoothing can point through wide female
            // hips, whereas the current surface normal supplies a stable fit.
            if is_shell_vertex(&t, id, i) {
                let current_normal = current_normals
                    .get(reference)
                    .copied()
                    .unwrap_or(Vec3::ZERO);
                let clearance = if seen_brief_refs.insert(r[0]) {
                    0.03
                } else {
                    0.0045
                };
                return (Vec3::from(now) + current_normal * clearance).to_array();
            }
            [
                now[0] + p[0] - old[0],
                now[1] + p[1] - old[1],
                now[2] + p[2] - old[2],
            ]
        })
        .collect();
    let mut material = t.material;
    if id.starts_with("hair:") {
        material["color"] = params["hairColor"].clone();
        let texture = if id.ends_with("buzz") {
            "hair_card"
        } else if id.ends_with("mohawk") {
            "hair_spike"
        } else {
            "hair_braid"
        };
        material["map"] = json!(format!("textures/look_{texture}.png"));
        material["alpha"] = json!("mask");
    }
    if id.starts_with("facialHair:") {
        material["color"] = params["beardColor"].clone();
        material["map"] = json!("textures/look_hair_card.png");
        material["alpha"] = json!("mask");
        material["cartoonBeard"] = json!(true);
    }
    if id.starts_with("earrings:") {
        material["color"] = json!(earrings::alloy(params));
    }
    let mut material = style(params, id, material);
    if let Some(cut) = trades::design(id) {
        trades::shirt(cut, &mut material, &params["garmentStyles"][id]);
    }
    NativePart {
        name: t.name,
        positions,
        indices: t.indices,
        uvs: t.uvs,
        refs: t.refs,
        ref_weights: t.weights,
        rigid_joint: t.rigid_joint,
        skin_weight_source_topology: None,
        material,
    }
}

/// Clearance (decimetres) an outer clothing layer keeps above the layer beneath.
const LAYER_GAP: f32 = 0.02;

/// Keeps tops outside bottoms and jackets outside both. Each garment carries its
/// authored offset from the neutral body unchanged, so where a morph widens the body
/// a lot (cartoon hips, heavy weight) an inner layer can end up outside the outer one.
/// Height above the body is measured along the body normal at each vertex's first
/// reference; an outer vertex is lifted to clear the highest inner vertex on the same
/// or a neighbouring body vertex.
fn separate_layers(
    parts: &mut [NativePart],
    layers: &[u8],
    coords: &[[f32; 3]],
    normals: &[Vec3],
    faces: &[u32],
) {
    let mut neighbours = vec![Vec::new(); coords.len()];
    for face in faces.chunks_exact(4) {
        for k in 0..4 {
            let (a, b) = (face[k] as usize, face[(k + 1) % 4] as usize);
            neighbours[a].push(b);
            neighbours[b].push(a);
        }
    }
    let height = |part: &NativePart, i: usize| -> Option<(usize, Vec3, f32)> {
        let r = part.refs.get(i)?;
        let w = part.ref_weights.get(i).copied().unwrap_or([1., 0., 0.]);
        let (mut base, mut normal) = (Vec3::ZERO, Vec3::ZERO);
        for k in 0..3 {
            base += Vec3::from(*coords.get(r[k] as usize)?) * w[k];
            normal += *normals.get(r[k] as usize)? * w[k];
        }
        let normal = normal.try_normalize()?;
        Some((
            r[0] as usize,
            normal,
            (Vec3::from(part.positions[i]) - base).dot(normal),
        ))
    };
    let tucked_shirt = parts.iter().any(|p| p.material["studioTucked"] == true
        && p.name.strip_suffix("_0").is_some_and(|id| !short_shirt(id)));
    let long_open = parts.iter().any(|p| p.name.strip_suffix("_0")
        .is_some_and(|id| outerwear::open(id) && !outerwear::cropped(id)));
    for outer in 2..=3u8 {
        let mut inner = vec![f32::NEG_INFINITY; coords.len()];
        for (part, _) in parts
            .iter()
            .zip(layers)
            .filter(|(_, l)| (1..outer).contains(*l))
        {
            // Below the yoke a full skirt blends both legs, with the same
            // first reference around an entire ring. Its radius is not
            // clearance at that one hip. Fit the jacket over the actual
            // skirt surface in overshirts::fit instead.
            if outer == 3 && long_open && part.name.ends_with("_skirt_0") {
                continue;
            }
            // The fitted shirt carries the outer cloth after projection.
            // Reserve its maximum lift before settling a jacket over it.
            let thickness = part.name.strip_suffix("_0").map_or(0., |id| {
                if is_shirt(id) { 0.046 }
                else { trades::design(id).map_or(0., trades::Design::thickness) }
            });
            // Hidden sleeve vertices must not inflate the jacket.
            let visible = (outer == 3
                && (part.material["studioTucked"] == true || knits::cut_part(part)))
            .then(|| {
                let mut mask = vec![false; part.positions.len()];
                for &i in &part.indices {
                    mask[i as usize] = true;
                }
                mask
            });
            for i in 0..part.positions.len() {
                if visible.as_ref().is_some_and(|mask| !mask[i]) {
                    continue;
                }
                if let Some((v, _, h)) = height(part, i) {
                    inner[v] = inner[v].max(h + thickness);
                }
            }
        }
        for _ in 0..2 {
            let grown: Vec<f32> = (0..coords.len())
                .map(|v| neighbours[v].iter().fold(inner[v], |m, &n| m.max(inner[n])))
                .collect();
            inner = grown;
        }
        for (part, _) in parts.iter_mut().zip(layers).filter(|(_, l)| **l == outer) {
            let high = part
                .name
                .strip_suffix("_0")
                .is_some_and(|id| outerwear::fastened(id) || outerwear::open(id));
            let inset = part.name.strip_suffix("_1").is_some_and(adjustable_sleeves);
            // The long coat spans the shirt placket and its raised trim.
            // Leave another 5 mm over the fitted insert during arm swings.
            let gap = if tucked_shirt && part.name.strip_suffix("_0").is_some_and(outerwear::has_tails) {
                LAYER_GAP + 0.05
            } else {
                LAYER_GAP
            };
            for i in 0..part.positions.len() {
                if let Some((v, n, h)) = height(part, i) {
                    let mut need = inner[v] + gap;
                    // Keep the turned-in wrist and neck edges outside the
                    // skin using the fitted reference, even on a broad neck.
                    if inset {
                        need = need.max(0.14);
                    } else if high {
                        need = need.max(0.105);
                    }
                    if need.is_finite() && h < need {
                        part.positions[i] =
                            (Vec3::from(part.positions[i]) + n * (need - h)).to_array();
                    }
                }
            }
        }
    }
}

/// Tattoos are independent, body-bound surface meshes.  The original uses a
/// texture painter; retaining the selected skin faces here makes the overlay
/// follow every morph and lets the host shade it with the requested ink.
pub(crate) fn tattoo_part(
    lib: &NativeLibrary,
    coords: &[[f32; 3]],
    id: &str,
    ink: &str,
) -> Result<Option<NativePart>, String> {
    let masks: Value = serde_json::from_slice(
        &fs::read(lib.root.join("look_masks.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let Some(selected) = masks[id].as_array() else {
        return Ok(None);
    };
    let faces = lib
        .base
        .arrays
        .get("faceVerts")
        .ok_or("missing faces")?
        .u32()?;
    let face_uv = lib
        .base
        .arrays
        .get("faceUVs")
        .ok_or("missing UV faces")?
        .u32()?;
    let uvs = lib.base.arrays.get("uvs").ok_or("missing UVs")?.f32()?;
    let mut normals = vec![bevy::prelude::Vec3::ZERO; coords.len()];
    for q in faces.chunks_exact(4) {
        let a = bevy::prelude::Vec3::from(coords[q[0] as usize]);
        let b = bevy::prelude::Vec3::from(coords[q[1] as usize]);
        let c = bevy::prelude::Vec3::from(coords[q[2] as usize]);
        let n = (b - a).cross(c - a);
        for v in q {
            normals[*v as usize] += n;
        }
    }
    let mut part = NativePart {
        name: format!("tattoo_{id}"),
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: None,
        skin_weight_source_topology: None,
        material: json!({"name":id,"color":ink,"roughness":0.75,"alpha":"blend","doubleSided":false,"map":format!("textures/look_{id}.png")}),
    };
    for f in selected {
        let f = f.as_u64().ok_or("invalid look mask face")? as usize;
        let q = faces
            .get(f * 4..f * 4 + 4)
            .ok_or("look face out of bounds")?;
        let start = part.positions.len() as u32;
        for k in 0..4 {
            let v = q[k] as usize;
            let p = bevy::prelude::Vec3::from(coords[v]) + normals[v].normalize_or_zero() * 0.004;
            part.positions.push(p.to_array());
            let uv = face_uv[f * 4 + k] as usize;
            part.uvs.push([uvs[uv * 2], 1. - uvs[uv * 2 + 1]]);
            part.refs.push([v as u32; 3]);
            part.ref_weights.push([1., 0., 0.]);
        }
        part.indices
            .extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    }
    Ok(Some(part))
}

/// Compact native bicycle for the riding selection.  Its frame is deliberately
/// separate from body-bound wardrobe data: it is a scene prop, not clothing.
fn bicycle(coords: &[[f32; 3]]) -> NativePart {
    use bevy::prelude::Vec3;
    let floor = coords.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
    let top = coords
        .iter()
        .map(|p| p[1])
        .fold(f32::NEG_INFINITY, f32::max);
    let scale = (top - floor) / 17.5;
    let mut part = NativePart {
        name: "Bicycle".into(),
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: None,
        skin_weight_source_topology: None,
        material: json!({"name":"Bicycle","color":"#242b35","roughness":0.5,"metalness":0.65,"doubleSided":true}),
    };
    for center_z in [-4.6, 5.1] {
        let start = part.positions.len() as u32;
        for i in 0..32 {
            let a = i as f32 * std::f32::consts::TAU / 32.;
            for j in 0..8 {
                let b = j as f32 * std::f32::consts::TAU / 8.;
                let r = 3.3 + 0.18 * b.cos();
                part.positions.push([
                    0.18 * b.sin() * scale,
                    floor + (3.5 + r * a.cos()) * scale,
                    (center_z + r * a.sin()) * scale,
                ]);
            }
        }
        for i in 0..32 {
            for j in 0..8 {
                let a = start + i * 8 + j;
                let b = start + ((i + 1) % 32) * 8 + j;
                let c = start + ((i + 1) % 32) * 8 + (j + 1) % 8;
                let d = start + i * 8 + (j + 1) % 8;
                part.indices.extend([a, b, c, a, c, d]);
            }
        }
    }
    let point = |y: f32, z: f32| Vec3::new(0., floor + y * scale, z * scale);
    let rear = point(3.5, -4.6);
    let front = point(3.5, 5.1);
    let crank = point(3.3, 0.);
    let seat = point(8.4, -1.);
    let stem = point(8., 3.7);
    let mut tube = |a: Vec3, b: Vec3, r: f32| {
        let axis = (b - a).normalize_or_zero();
        let x = axis.any_orthonormal_vector();
        let z = axis.cross(x);
        let start = part.positions.len() as u32;
        for p in [a, b] {
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::TAU / 8.;
                part.positions
                    .push((p + (x * angle.cos() + z * angle.sin()) * r * scale).to_array());
            }
        }
        for i in 0..8 {
            let n = (i + 1) % 8;
            part.indices.extend([
                start + i,
                start + n,
                start + 8 + n,
                start + i,
                start + 8 + n,
                start + 8 + i,
            ]);
        }
    };
    for (a, b) in [
        (rear, crank),
        (rear, seat),
        (crank, seat),
        (seat, stem),
        (crank, stem),
        (stem, front),
    ] {
        tube(a, b, 0.10);
    }
    tube(
        seat - Vec3::Z * 0.6 * scale,
        seat + Vec3::Z * 0.8 * scale,
        0.35,
    );
    tube(
        stem + Vec3::Y * 0.4 * scale - Vec3::X * 2.2 * scale,
        stem + Vec3::Y * 0.4 * scale + Vec3::X * 2.2 * scale,
        0.12,
    );
    tube(
        crank - Vec3::X * 1.2 * scale,
        crank + Vec3::X * 1.2 * scale,
        0.1,
    );
    let n = part.positions.len();
    part.uvs = vec![[0., 0.]; n];
    part.refs = vec![[0; 3]; n];
    part.ref_weights = vec![[1., 0., 0.]; n];
    part
}

pub fn build_wardrobe(
    lib: &NativeLibrary,
    coords: &[[f32; 3]],
    params: &Value,
) -> Result<Wardrobe, String> {
    build_wardrobe_with_deformation(lib, coords, params, None)
}

pub fn build_wardrobe_with_deformation(
    lib: &NativeLibrary,
    coords: &[[f32; 3]],
    params: &Value,
    deformation: Option<&BodyDeformation>,
) -> Result<Wardrobe, String> {
    let bake = baked(lib)?;
    let raw = lib
        .base
        .arrays
        .get("positions")
        .ok_or("base positions missing")?
        .f32()?;
    if raw.len() % 3 != 0 {
        return Err("base positions malformed".into());
    }
    let neutral: Vec<[f32; 3]> = raw.chunks_exact(3).map(|x| [x[0], x[1], x[2]]).collect();
    if coords.len() != neutral.len() {
        return Err(format!(
            "wardrobe body has {} vertices; expected {}",
            coords.len(),
            neutral.len()
        ));
    }
    let faces = lib
        .base
        .arrays
        .get("faceVerts")
        .ok_or("base faces missing")?
        .u32()?;
    let current_normals = body_normals(coords, faces);
    let schema = &*SCHEMA;
    let mut effective = params.clone();
    let set = schema["outfit_sets"]
        .as_array()
        .and_then(|a| a.iter().find(|v| v["id"] == params["outfit"]));
    let mut chosen: BTreeSet<String> = BTreeSet::new();
    if let Some(set) = set {
        for key in ["top", "jacket", "bottom"] {
            if let Some(id) = set[key].as_str().filter(|s| *s != "none") {
                chosen.insert(id.into());
            }
        }
        if let Some(style) = params["garmentStyles"][set["id"].as_str().unwrap()].as_object() {
            for key in [
                if set["jacket"].is_string() {
                    "jacket"
                } else {
                    "top"
                },
                "bottom",
            ] {
                if let Some(id) = set[key].as_str() {
                    let mut overrides = Value::Object(style.clone());
                    if let Some(local) = params["garmentStyles"][id].as_object() {
                        for (k, v) in local {
                            overrides[k] = v.clone();
                        }
                    }
                    effective["garmentStyles"][id] = overrides;
                }
            }
        }
        if set["paired"] == true {
            for key in ["top", "bottom"] {
                let id = set[key].as_str().unwrap();
                if effective["garmentStyles"][id]["finish"].is_null() {
                    effective["garmentStyles"][id]["finish"] = json!("tailored");
                }
            }
        }
    } else if s(params, "outfit").is_none() {
        for key in ["top", "bottom", "jacket"] {
            if let Some(x) = s(params, key) {
                chosen.insert(x.into());
            }
        }
    }
    for key in ["shoes", "hat"] {
        if let Some(x) = s(params, key) {
            chosen.insert(x.into());
        }
    }
    let fitted_hat = params["hat"].as_str().is_some_and(millinery::supported);
    let frame = eyewear::selected(params);
    let neck = neckwear::selected(params);
    let has_neckwear = neck.is_some();
    chosen.extend(
        strings(params, "accessories")
            .filter(|id| !fitted_hat || !millinery::conflicts(id))
            .filter(|id| !eyewear::on_eyes(id) || Some(*id) == frame)
            .filter(|id| *id != neckwear::trail::ID && !neckwear::supported(id) && !gloves::supported(id))
            .map(|id| if pouches::supported(id) { "belt" } else { id })
            .map(str::to_owned),
    );
    let years = if params["age"].as_f64().unwrap_or(0.5) < 0.5 {
        11. + (params["age"].as_f64().unwrap_or(0.5) - 0.1875) / 0.3125 * 14.
    } else {
        25. + (params["age"].as_f64().unwrap_or(0.5) - 0.5) * 130.
    };
    if params["underwear"] == true || years < 18. {
        chosen.insert("briefs".into());
    }
    if years < 18.
        && params["gender"].as_f64().unwrap_or(1.) < 0.5
        && s(params, "outfit").is_none()
        && s(params, "top").is_none()
    {
        chosen.insert("tank_top".into());
    }
    if let Some(x) = s(params, "hair") {
        chosen.insert(format!("hair:{x}"));
    }
    if let Some(x) = s(params, "facialHair") {
        chosen.insert(format!("facialHair:{x}"));
    }
    if let Some(x) = s(params, "earrings") {
        let block = if earrings::supported(x) { "studs" } else { x };
        chosen.insert(format!("earrings:{block}"));
    }
    if let Some(x) = s(params, "weapon") {
        chosen.insert(format!("weapon:{x}"));
    }
    if let Some(x) = s(params, "carry") {
        // Ara's backpack is a worn garment, not a prop held in the left hand.
        // `buildCarry("backpack")` is intentionally empty.
        chosen.insert(if x == "backpack" {
            "backpack".into()
        } else {
            format!("carry:{x}")
        });
    }
    let mut out = Wardrobe::default();
    let mut hidden = BTreeSet::new();
    let slots: BTreeMap<&str, &str> = schema["garments"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|g| Some((g["id"].as_str()?, g["slot"].as_str()?)))
        .collect();
    // Clothing layer of each part, for `separate_layers`.
    let mut layers = vec![];
    let mut adaptive_clothing = vec![];
    let mut shoes = None;
    let shell = chosen
        .iter()
        .find(|id| outerwear::trim(id).is_some())
        .map(|id| outerwear::fastened(id));
    let open = chosen.iter().any(|id| outerwear::open(id));
    let turned_collar = chosen.contains("open_cardigan") || chosen.contains("engineer_coat");
    let linen = chosen.contains("linen_overshirt");
    let festival = chosen.contains("festival_denim");
    let pushed = chosen.iter().any(|id| pushed_sleeves(params, id));
    let workcoat = chosen.iter().any(|id| outerwear::workcoat(id));
    let long_coat = chosen.iter().any(|id| outerwear::has_tails(id));
    let short = chosen.iter().any(|id| outerwear::cropped(id));
    let layered_knit = chosen.iter().any(|id| pullover_trim(id).is_some())
        && chosen.iter().any(|id| outerwear::block(id) == "suit_jacket");
    let stock_suit = chosen.contains("suit_jacket");
    let covered = stock_suit || chosen.contains("overcoat");
    // A matched dress uses the raised skirt yoke instead of the
    // pencil skirt's separate strap. Keep that strap on loose separates.
    let dress_yoke = [
        ("heirloom_blouse", "walking_skirt"),
        ("orchard_blouse", "orchard_skirt"),
        ("jive_blouse", "jive_skirt"),
        ("mod_blouse", "mod_skirt"),
        ("promenade_blouse", "promenade_skirt"),
    ].into_iter().find_map(|(top, skirt)| {
        (chosen.contains(top) && chosen.contains(skirt)).then_some(skirt)
    });
    // Turn up trousers over high shoes. Use the same hem for the skin
    // mask, leg silhouette and folded edge, including in town exports.
    let shoe_hem = if chosen.contains("sneakers") {
        ["stove_jeans", "barrel_jeans", "track_pants", "utility_cargos", "country_slacks"]
            .into_iter()
            .find(|id| chosen.contains(*id))
            .map(|id| (id, 6.45))
    } else if chosen.contains("combat_boots") {
        ["ranch_jeans", "ledger_pants", "mill_pants", "utility_cargos"]
            .into_iter()
            .find(|id| chosen.contains(*id))
            .map(|id| (id, if matches!(id, "ranch_jeans" | "utility_cargos") { 5.65 } else { 6.25 }))
    } else {
        None
    };
    let ankle = |id: &str| shoe_hem.filter(|(name, _)| *name == id).map(|(_, h)| h);
    let mut fitted_pattern = None;
    let exposed = shell.is_none() && !covered && params["studioOpenCoat"] != true;
    // Use the same block for the mesh, body mask, collar and projected outer
    // panel. A mask from the original shirt can hide an exposed forearm.
    let block_for = |id: &str| trades::design(id)
        .map(|c| c.shirt_block(&effective["garmentStyles"][id]));
    for id in chosen {
        let block = block_for(&id).unwrap_or_else(|| outerwear::block(&id));
        let camp = trades::design(&id).is_some_and(|c| c.camp_collar(&effective["garmentStyles"][&id]));
        let templates = if let Some(cut) = trades::design(&id) {
            trades::cut(&bake, cut, block, camp)
        } else if footwear::period::supported(&id) {
            footwear::period::cut(&bake, &id)
        } else if id == "combat_boots" {
            // The baked boot asset supplies shafts only. Match their lower
            // edge to a complete laced upper, sole and instep on the same rig.
            let mut boots = bake
                .parts
                .get("sneakers")
                .ok_or("missing shoe block")?
                .clone();
            let shafts = bake.parts.get("boots").ok_or("missing boot shafts")?;
            boots.extend(shafts.iter().cloned());
            for (i, p) in boots.iter_mut().enumerate() {
                p.name = format!("combat_boots_{i}");
                if p.material["name"] == "Boot shafts" {
                    // Flare the cuff around the tapering shin. The original
                    // block turns inward at its upper edge, under the calf.
                    for [x, y, z] in &mut p.positions {
                        let t = ((*y + 6.8) / 0.96).clamp(0., 1.);
                        let axis = x.signum() * (2.16 - 0.21 * t);
                        *x += (*x - axis) * (0.08 + 0.52 * t * t);
                        *z += (*z + 0.03) * (0.08 + 0.61 * t * t);
                        let ankle = ((-6.66 - *y) / 0.44).clamp(0., 1.);
                        *x += (*x - axis) * 0.27 * ankle;
                        *z += (*z + 0.03) * 0.28 * ankle;
                        *y -= 0.34 * ankle;
                    }
                }
                let accent = match p.material["name"].as_str() {
                    Some("Sneaker midsole") => Some("#362e29"),
                    Some("Sneaker outsole") => Some("#201e1e"),
                    Some("Sneaker laces") => Some("#bf9052"),
                    _ => None,
                };
                if let Some(dye) = accent {
                    p.material["color"] = json!(dye);
                }
            }
            for block in ["sneakers", "boots"] {
                if let Some(mask) = bake.hidden_faces.get(block) {
                    hidden.extend(mask.iter().copied());
                }
            }
            Some(boots)
        } else if long_coat && !short_shirt(&id) {
            knits::cut(&bake, &id, true)
        } else {
            outerwear::cut(&bake, &id, inset_sleeves(params, &id))
        };
        let gallery = id == "gallery_blouse"
            && effective["garmentStyles"][&id]["neckline"] == "open"
            && matches!(neck, None | Some(neckwear::PENDANT));
        let lapels = exposed && (gallery || (!has_neckwear && id == "promenade_blouse"));
        let recut = lapels || (exposed && is_bodice(&id) && knits::block(&id) == "tank_top");
        if let Some(mut parts) = templates {
            if dress_yoke == Some(id.as_str()) {
                parts.truncate(1);
            }
            // The rolled work shirt carries a separate raised collar. A tied
            // scarf or bow replaces it, keeping the sleeves and shirt intact.
            // Lay the separate collar flat under neckwear and coats.
            if (!exposed || has_neckwear) && (is_shirt(&id) || id == "promenade_blouse") {
                parts.truncate(if knits::block(&id) == "prison_top" { 2 } else { 1 });
            }
            if has_neckwear && camp {
                parts.truncate(1);
            } else if (has_neckwear || workcoat) && block == "prison_top" && trades::design(&id).is_some() {
                parts.truncate(2);
            }
            if recut {
                // The Mod collar needs cloth across the upper chest. Cut
                // its armholes from the closed shirt and cache its own mask.
                let high = id == "mod_blouse";
                // The Gallery waist differs from the Promenade pattern.
                // Do not let the first cut loaded determine the other's fit.
                let (cache, opening) = if gallery {
                    (&bake.gallery, bodices::Opening::Gallery)
                } else if lapels {
                    (&bake.promenade, bodices::Opening::Revere)
                } else if high {
                    (&bake.high_neck, bodices::Opening::High)
                } else {
                    (&bake.sleeveless, bodices::Opening::Scoop)
                };
                let pattern = cache.get_or_init(|| {
                    let source = if high {
                        bake.parts.get("uniform_shirt").and_then(|v| v.first())
                            .ok_or("Missing high-neck block")?
                    } else {
                        &parts[0]
                    };
                    bodices::cut_opening(source.clone(), &neutral, faces, opening)
                }).as_ref().map_err(Clone::clone)?;
                let mut cut = pattern.cloth.clone();
                cut.name = parts[0].name.clone();
                cut.material = parts[0].material.clone();
                parts[0] = cut;
                hidden.extend(pattern.hidden.iter().copied());
                fitted_pattern = Some((id.clone(), &pattern.cloth.positions));
            }
            if id == "heels" && deformation.is_some() {
                for part in &mut parts {
                    for [x, y, z] in &mut part.positions {
                        let rear = ((1.31 - *z) / 1.22).clamp(0., 1.);
                        let instep = (1. - ((*z - 0.83) / 0.96).abs()).max(0.);
                        *x += (*x - 2.22 * x.signum()) * (0.26 * rear + 0.31 * instep);
                        *z -= 0.12 * rear;
                        *y += (*y + 8.13).max(0.) * (0.36 * rear + 0.21 * instep);
                    }
                }
            }
            // The open bolero still exposes the buttoned front. Cache the
            // complete block before clipping its sleeves to the jacket.
            if !recut && (exposed || (open && short && id == "jive_blouse"))
                && is_bodice(&id) && block == "prison_top" {
                let chest = bake.buttoned.get_or_init(|| bodices::placket(&parts[0], &neutral, faces))
                    .as_ref().map_err(Clone::clone)?;
                hidden.extend(chest.iter().copied());
            }
            if let Some(closed) = shell
                && slots.get(id.as_str()) == Some(&"top")
            {
                let fitted_camp = id == "camp_shirt" && turned_collar;
                let fitted_crew = id == "crew_tee" && (linen || festival);
                outerwear::under_shell(&mut parts, closed, open, short, workcoat || fitted_camp || fitted_crew, camp || id == "camp_shirt");
                if long_coat && !short_shirt(&id) {
                    outerwear::tuck_behind_lapels(&mut parts);
                }
                let fitted_tank = id == "tank_top" && festival;
                if fitted_camp || fitted_crew || fitted_tank {
                    // Leave the outer garment to cover the back of the neck.
                    // The crew tee sits farther under the shoulder than the
                    // turned shirt. Tuck that corner behind the lapel.
                    for top in parts.iter_mut().filter(|p| matches!(p.name.as_str(), "camp_shirt_0" | "crew_tee_0" | "tank_top_0")) {
                        top.indices = top.indices.chunks_exact(3).filter(|tri| {
                            tri.iter().all(|&i| {
                                let [x, y, z] = top.positions[i as usize];
                                // The narrow tank straps lie under the denim
                                // shoulder. End them inside the front facing.
                                if fitted_tank && y > 3.52 && x.abs() > 0.62 {
                                    return false;
                                }
                                let back = if (fitted_crew || fitted_tank) && x.abs() > 0.65 { 0.68 } else { 0.42 };
                                y < 4.5 || z > back
                            })
                        }).flatten().copied().collect();
                    }
                }
                // Only the V between the lapels is visible above the
                // fastening. Leave a seam allowance behind the button.
                if layered_knit && pullover_trim(&id).is_some() {
                    for part in &mut parts {
                        part.indices = part.indices.chunks_exact(3)
                            .filter(|tri| tri.iter().any(|&i| part.positions[i as usize][1] > 3.45))
                            .flatten().copied().collect();
                    }
                    parts.retain(|p| !p.indices.is_empty());
                }
            } else if covered || params["studioOpenCoat"] == true {
                knits::underneath_jacket(&id, &mut parts, params["studioOpenCoat"] == true);
                parts.retain(|p| !p.indices.is_empty());
            }
            let layer = match slots.get(id.as_str()).copied() {
                Some("bottom") => 1,
                Some("top") => 2,
                Some("jacket") => 3,
                _ => 0,
            };
            let adaptive = is_adaptive_stock_clothing(id.as_str(), slots.get(id.as_str()).copied());
            layers.extend(std::iter::repeat_n(layer, parts.len()));
            adaptive_clothing.extend(std::iter::repeat_n(adaptive, parts.len()));
            let start = out.parts.len();
            if deformation.is_some() && slots.get(id.as_str()) == Some(&"feet") {
                shoes = Some((
                    start,
                    parts
                        .iter()
                        .map(|t| t.positions.clone())
                        .collect::<Vec<_>>(),
                ));
            }
            out.parts.extend(parts.into_iter().map(|t| {
                let transform =
                    rigid_transform(&lib.base.meta, &neutral, coords, t.rigid_joint.as_deref());
                instantiate(
                    t,
                    coords,
                    &neutral,
                    &current_normals,
                    &effective,
                    &id,
                    transform.as_ref(),
                )
            }));
            if inset_sleeves(params, &id) {
                knits::compact(&mut out.parts[start + 1]);
                // Only inherit the long shirt mask on the arm, never on
                // the split front or at the neckline.
                if let Some(mask) = bake.hidden_faces.get("uniform_shirt_long") {
                    for &face in mask {
                        let at = face as usize * 4;
                        let quad = faces.get(at..at + 4).ok_or_else(|| format!("Invalid sleeve mask for {id}"))?;
                        if quad.iter().all(|&i| {
                            let [x,y,z] = neutral[i as usize];
                            // Distance up the neutral forearm from the wrist.
                            // Keep a margin of skin on the inside of the roll.
                            let reach = (4.18 - x.abs()) * 0.55 + (y - 2.52) * 0.48
                                + (1.60 - z) * 0.68;
                            x.abs() > 1.76 && (!pushed || reach > 0.94)
                        }) {
                            hidden.insert(face);
                        }
                    }
                }
            }
            // Opt adaptive stock clothing into the same bounded visible-body
            // clearance pass used by imported clothing.  The wardrobe builder
            // consumes this request after it constructs a current-body
            // collider below; keeping it on the material leaves neutral
            // construction and non-cartoon garments unchanged.
            if adaptive && deformation.is_some() {
                for part in &mut out.parts[start..] {
                    // These baked seams transfer abruptly between limb bones.
                    // Keep the repair specific to the affected cartoon garments.
                    if matches!(outerwear::block(&id), "suit_jacket" | "baggy_jeans") {
                        part.material["fitSkinWeightSmoothingIterations"] = json!(1);
                    }
                    part.material["cartoonStockClothing"] = json!(true);
                    // Narrow armholes need room to move when the upper arm
                    // rotates away from the torso. Leave room under jackets.
                    let ease = if (is_bodice(&id) && exposed)
                        || inset_sleeves(params, &id)
                        || (id == "tank_top" && festival)
                    {
                        9.0
                    } else {
                        3.0
                    };
                    part.material["fitClearanceMm"] = json!(ease);
                    part.material["fitMaxCorrectionMm"] = json!(40.0);
                }
            }
        }
        if id.ends_with("_skirt") && separates::block(&id) != id {
            // The baked pencil mask only hides skin close to its original
            // surface. Cull enclosed pelvis and proximal thigh quads under
            // the closed yoke, leaving a full rim at waist and hem. Work in
            // neutral body space so the mask follows the same anatomical
            // landmarks across sizes and never includes the hanging hands.
            for (index, quad) in faces.chunks_exact(4).enumerate() {
                if quad.iter().all(|&v| {
                    let [x, y, _] = neutral[v as usize];
                    x.abs() < 2.04 && (-1.67..1.43).contains(&y)
                }) {
                    hidden.insert(index as u32);
                }
            }
        }
        if !recut && let Some(v) = bake.hidden_faces.get(footwear::period::block(block)) {
            if let Some(length) = ankle(&id).or_else(|| separates::crop_length(&id)) {
                // Keep both calves and a margin inside the turned cuff.
                for &face in v {
                    let start = face as usize * 4;
                    let quad = faces.get(start..start + 4).ok_or_else(|| format!("Invalid hidden face for {id}"))?;
                    if quad.iter().all(|&i| -neutral[i as usize][1] < length - 0.08) {
                        hidden.insert(face);
                    }
                }
            } else if open && matches!(slots.get(id.as_str()), Some(&"top" | &"jacket")) {
                // Expose the inner shirt down the centre. Its original
                // sleeve mask must stop at the new elbow-length cuff.
                if v.iter().any(|&face| face as usize >= faces.len() / 4) {
                    return Err(format!("Invalid hidden face for {id}"));
                }
                hidden.extend(v.iter().copied().filter(|&face| {
                    faces[face as usize * 4..face as usize * 4 + 4]
                        .iter()
                        .all(|&i| {
                            let [x, y, z] = neutral[i as usize];
                            overshirts::beneath_sleeve(x, y)
                                && (!outerwear::open(&id) || if short {
                                    y > 2.45 && (z < 0.23 || x.abs() > 0.91)
                                } else {
                                    z < 0.23 || x.abs() > 0.91 || y < 0.1
                                })
                        })
                }));
            } else {
                hidden.extend(v.iter().copied());
            }
        }
        out.hides_hair |= matches!(
            id.as_str(),
            "keffiyeh" | "gele" | "helmet" | "beret" | "cowboy_hat" | "baseball_cap"
        );
    }
    if let Some(deformation) = deformation {
        adapt_cartoon_clothing_offsets(&mut out.parts, &adaptive_clothing, coords, deformation);
    }
    // The silhouette is part of the cut even when the cartoon field is off.
    for part in &mut out.parts {
        if deformation.is_some() || part.name.ends_with("_skirt_0") {
            crate::native_tailoring::drape_skirt(part, coords);
        }
    }
    // Stock clothing is fitted before character assembly has produced its
    // renderable Body part.  Build the complete current body collider here so
    // adaptive cartoon proxy panels receive the same bounded 3 mm clearance
    // as opted-in imported clothing.  This deliberately uses all base faces:
    // wardrobe occlusion is resolved later and must not make hidden anatomy
    // unavailable to the fit pass.
    if deformation.is_some() {
        let mut body_indices = Vec::with_capacity(faces.len() / 4 * 6);
        for quad in faces.chunks_exact(4) {
            body_indices.extend([quad[0], quad[1], quad[2]]);
            if quad[3] != quad[2] {
                body_indices.extend([quad[0], quad[2], quad[3]]);
            }
        }
        let body = NativePart {
            name: "Body".into(),
            positions: coords.to_vec(),
            indices: body_indices,
            uvs: vec![],
            refs: vec![],
            ref_weights: vec![],
            rigid_joint: None,
            skin_weight_source_topology: None,
            material: json!({}),
        };
        for part in &mut out.parts {
            if part.material["cartoonStockClothing"] == true {
                // The skirt silhouette must go through the same final body
                // clearance as the rest of the garment.
                crate::native_cloth::fit_custom_clothing_clearance(part, &body)?;
            }
        }
    }
    if let Some((start, originals)) = shoes {
        footwear::shape(&mut out.parts[start..start + originals.len()], &originals);
    }
    if exposed {
        for part in &mut out.parts {
            if part.name.strip_suffix("_0").is_some_and(is_bodice)
                || (part.name == "gallery_blouse_0" && fitted_pattern.is_some())
            {
                bodices::fit_openings(part, coords, &current_normals, &neutral);
            }
            knits::ease_returns(part, &neutral, &current_normals);
            if part.name == "gallery_blouse_0"
                && let Some((_, pattern)) = &fitted_pattern
            {
                // Span the front between the placket and side seams. The
                // collar and tailoring are projected onto this surface next.
                part.material["openNeckline"] = json!(true);
                knits::drape_pullover(part, pattern);
            }
            if part.name == "gallery_blouse_1" && fitted_pattern.is_some() {
                // The turn-up consists of six rings per sleeve. Draw each
                // towards its own centre to keep the fold close to the arm.
                for ring in part.positions.chunks_exact_mut(20) {
                    let center = ring.iter().map(|&p| Vec3::from(p)).sum::<Vec3>() / 20.;
                    for p in ring {
                        *p = Vec3::from(*p).lerp(center, 0.12).to_array();
                    }
                }
            }
            if let Some(id) = part.name.strip_suffix("_0").filter(|id| pullover_trim(id).is_some()) {
                let pattern = &bake.parts[knits::block(id)][0].positions;
                knits::drape_pullover(part, pattern);
            }
        }
    }
    for part in &mut out.parts {
        let rolled = part.name.strip_suffix("_0").and_then(ankle);
        separates::fit_cuffs(part, coords, &current_normals, &neutral, rolled.is_some());
        if layered_knit && let Some(id) = part.name.strip_suffix("_0") {
            if outerwear::block(id) == "suit_jacket" {
                // Let the lower front fall over the trouser waistband.
                for (p, q) in part.positions.iter_mut().zip(&bake.parts["suit_jacket"][0].positions) {
                    let hem = ((3.3 - q[1]) / 2.35).clamp(0., 1.)
                        * ((2.5 - q[0].abs()) / 0.5).clamp(0., 1.)
                        * (q[2] / 0.72).clamp(0., 1.);
                    p[2] += 0.31 * hem + 0.08 * ((5.6 - q[1]) / 1.8).clamp(0., 1.)
                        * ((2.5 - q[0].abs()) / 0.55).clamp(0., 1.) * (q[2] / 0.72).clamp(0., 1.);
                    // The back panel follows the belt over the pelvis.
                    let back = ((-q[2] - 0.15) / 0.55).clamp(0., 1.)
                        * ((3.55 - q[1]) / 1.35).clamp(0., 1.)
                        * ((2.48 - q[0].abs()) / 0.62).clamp(0., 1.);
                    p[2] -= 0.11 * back;
                    p[0] += 0.14 * hem * (q[0] / 1.2).clamp(-1., 1.);
                }
            } else if pullover_trim(id).is_some() {
                // Keep the turned edge clear of the side of the neck.
                for (point, refs) in part.positions.iter_mut().zip(&part.refs) {
                    let i = refs[0] as usize;
                    let [x, y, _] = neutral[i];
                    let edge = ((y - 5.2) / 0.43).clamp(0., 1.) * ((1.4 - x.abs()) / 0.4).clamp(0., 1.);
                    *point = (Vec3::from(*point) + current_normals[i] * (0.045 * edge)).to_array();
                }
            }
        }
        if part.name == "club_blazer_0" {
            // Allow for the embroidered return on the inside of the cuff.
            // Fit it to the forearm before the sleeve band is projected.
            for (point, refs) in part.positions.iter_mut().zip(&part.refs) {
                let i = refs[0] as usize;
                let cuff = ((neutral[i][0].abs() - 3.25) / 0.55).clamp(0., 1.);
                *point = (Vec3::from(*point) + current_normals[i] * (0.036 * cuff)).to_array();
            }
        }
        if let Some(length) = part.name.strip_suffix("_0").and_then(|id| {
            rolled.or_else(|| if separates::fitted_leg(id) { Some(7.) } else { separates::turned_length(id) })
        }) {
            separates::drape_legs(part, &bake.parts["trousers"][0].positions, length);
        }
    }
    // Tuck the dress blouses into a raised skirt waist. Swap the two
    // collision layers only while fitting the yoke. A belt or an outer
    // garment still uses the original top and bottom slot assignments.
    let tucked = out.parts.iter().any(|p| matches!(p.name.as_str(),
        "regent_blouse_0" | "matinee_blouse_0" | "sundial_blouse_0" | "lilac_blouse_0"))
        && out.parts.iter().any(|p| matches!(p.name.as_str(),
            "regent_skirt_0" | "matinee_skirt_0" | "sundial_skirt_0" | "lilac_skirt_0"));
    let tucked = tucked || dress_yoke.is_some();
    if tucked {
        // Keep the underwear inside both layers. It also uses the bottom slot.
        let order: Vec<_> = layers.iter().zip(&out.parts).map(|(&layer, part)| match layer {
            1 if part.name.ends_with("_skirt_0") => 2,
            2 => 1,
            _ => layer,
        }).collect();
        separate_layers(&mut out.parts, &order, coords, &current_normals, faces);
        bodices::tuck(&mut out.parts, &neutral);
    } else {
        separate_layers(&mut out.parts, &layers, coords, &current_normals, faces);
    }
    if layered_knit && let Some(trousers) = out.parts.iter_mut().find(|p| p.name == "trousers_0") {
        // The buttoned front lifts clear of the belt in a deep squat.
        // Turn the concealed centre of the waistband up and in to cover
        // the opening without lifting the coat in the layer fit above.
        let waist = trousers.positions.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        for [x, y, z] in &mut trousers.positions {
            let rise = (*y - waist + 1.4).clamp(0., 1.)
                * ((1.35 - x.abs()) / 0.65).clamp(0., 1.) * (*z / 0.82).clamp(0., 1.);
            *y += 0.76 * rise;
            *z -= 0.76 * rise;
        }
    }
    overshirts::cinch(&mut out.parts, &layers, &bake, &neutral, tucked);
    let belted_yoke = tucked && !layers.contains(&3) && out.parts.iter().any(|p| p.name == "belt_0");
    outerwear::level_hems(&mut out.parts, &bake);
    outerwear::drape(&mut out.parts, &layers, &effective["garmentStyles"])?;
    // Lay stripes across the fitted rest pose. The neutral garment can
    // change height unevenly across the chest and hips. Skinning then keeps
    // this projection attached throughout the animation.
    for part in &mut out.parts {
        if let Some(tile) = part.material["pattern"].as_str().and_then(crate::native_texture::print_pitch) {
            // The archived blocks share vertices across UV islands. A large
            // motif would smear across the join. Mirror around the sides
            // instead, keeping uninterrupted repeat spacing across the front.
            let skirt = part.name.ends_with("_skirt_0");
            part.uvs = part.positions.iter().enumerate().map(|(i, &[x, y, z])| {
                let u = if skirt {
                    // Use the ring before its folds, so a pleat actually
                    // conceals part of a flower rather than stretching it.
                    let ring = crate::native_tailoring::SKIRT_RING;
                    let phase = (i % ring) as f32 / ring as f32;
                    let angle = std::f32::consts::TAU * phase;
                    let (sin, cos) = angle.sin_cos();
                    // The free folds use sqrt(abs(cos)) for depth. Compensate
                    // for the wider side panels without moving the print seam.
                    let free = ((i / ring) as f32 - 5.).clamp(0., 4.) * 0.25;
                    let z = cos.abs() + free * (cos.abs().sqrt() - cos.abs());
                    -sin.atan2(z) * (6. / std::f32::consts::PI)
                } else {
                    let side = x.atan2((z - 0.23).abs() + 0.07);
                    (0.69 * x + 0.63 * side) / tile
                };
                [u + 0.5, -y / tile]
            }).collect();
        }
        if matches!(part.material["pattern"].as_str(), Some("bands" | "breton")) && !part.positions.is_empty() {
            let (lo, hi) = part
                .positions
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(p[1]), hi.max(p[1]))
                });
            let height = (hi - lo).max(0.001);
            part.uvs = part
                .positions
                .iter()
                .map(|&[x, y, _]| [0.5 + x / (height * 3.), 0.08 + 0.75 * (hi - y) / height])
                .collect();
        }
    }
    let opened = overshirts::fit(&mut out.parts, &bake, params, pushed)?;
    if let Some((id, pattern)) = fitted_pattern.as_ref()
        .filter(|(id, _)| matches!(id.as_str(), "promenade_blouse" | "gallery_blouse"))
    {
        bodices::lapels(&mut out.parts, pattern, &bake.parts["prison_top"][0], params, id);
    }
    if exposed && !has_neckwear
        && let Some(id) = out.parts.iter().find_map(|part| {
            let cut = trades::design(part.name.strip_suffix("_1")?)?;
            cut.camp_collar(&effective["garmentStyles"][cut.id]).then_some(cut.id)
        })
    {
        let source = &bake.parts["uniform_shirt"][0];
        bodices::lapels(&mut out.parts, &source.positions, source, params, id);
    }
    if turned_collar {
        overshirts::camp_collar(&mut out.parts, params);
    }
    // Project artwork only after the garment has reached its final fitted shape.
    // The vest exposes the shirt on both arms. Use the fitted top's dye,
    // including a top supplied by a paired outfit with no explicit override.
    let shirt_dye = out.parts.iter().zip(&layers)
        .find(|(p, layer)| **layer == 2 && p.name.ends_with("_0"))
        .and_then(|(p, _)| p.material["color"].as_str())
        .unwrap_or("#fff2d4").to_owned();
    let mut panels: Vec<_> = out
        .parts
        .iter_mut()
        .filter_map(|part| {
            let name = part.name.clone();
            let id = name.strip_suffix("_0")?;
            // These two panels carry only the sewn belt and buckle.
            if belted_yoke && matches!(id, "matinee_skirt" | "lilac_skirt") {
                return None;
            }
            let template = bake.parts.get(block_for(id).unwrap_or_else(|| outerwear::block(id)))?.first()?;
            let mut panel = crate::native_tailoring::panel(
                id,
                if outerwear::open(id) {
                    opened.as_deref()?
                } else if let Some((_, pattern)) = fitted_pattern.as_ref().filter(|(name, _)| name == id) {
                    pattern
                } else {
                    &template.positions
                },
                part,
                &effective["garmentStyles"][id],
            )?;
            if s(params, "detail") == Some("low") || cfg!(any(target_os = "android", target_os = "ios")) {
                let original = panel.indices.len();
                crate::native_tailoring::trim_transparent(&mut panel);
                if panel.indices.is_empty() {
                    return None;
                }
                if panel.indices.len() < original {
                    knits::compact(&mut panel);
                }
            }
            if panel.material["coatCut"].is_string() {
                panel.material["shirtDye"] = json!(shirt_dye);
            }
            if id == "letter_jacket" || panel.material["coatCut"].is_string() {
                // The coloured sleeves now belong to the tailoring mesh.
                knits::compact(part);
            }
            // Set this after generating the shared coverage mask, so taking
            // off a scarf can always restore the original embroidery.
            if has_neckwear && matches!(id, "chef_jacket" | "forge_apron" | "inn_apron" | "pastry_apron") {
                panel.material["hideKerchief"] = json!(true);
            }
            if belted_yoke && id.ends_with("_skirt") {
                panel.material["hideWaistTrim"] = json!(true);
            }
            Some(panel)
        })
        .collect();
    if covered || shell.is_some() || fitted_pattern.is_some() {
        for (part, layer) in out.parts.iter_mut().zip(&layers) {
            if knits::cut_part(part) || (shell.is_some() && *layer == 2) {
                knits::compact(part);
            }
        }
    }
    let loafers = out.parts.iter().any(|part| part.name == "loafers_0");
    for part in &mut out.parts {
        if let Some(length) = part.name.strip_suffix("_0").and_then(|id| ankle(id).or_else(|| separates::turned_length(id))) {
            separates::turn_cuffs(part, &bake.parts["trousers"][0].positions, length, loafers)?;
        }
    }
    let hems: Vec<_> = out
        .parts
        .iter_mut()
        .filter_map(|part| separates::hem(part, &effective["garmentStyles"]))
        .collect();
    if let Some(upper) = out.parts.iter().find(|p| p.name == "go_go_boots_0") {
        // Measure the trouser opening after the cuff has been turned.
        // Skirts and shorts leave the complete shaft visible.
        let hem = out.parts.iter().filter(|part| {
            part.name.strip_suffix("_0").is_some_and(|id| {
                slots.get(id) == Some(&"bottom") && id != "briefs" && !id.contains("skirt")
            })
        }).flat_map(|part| part.indices.iter().map(|&i| part.positions[i as usize][1]))
            .reduce(f32::min);
        let shafts = footwear::boots::fit(
            upper, &lib.base.meta, coords, lib.base.arrays["regions"].u8()?,
            faces, &mut hidden, &effective, hem,
        )?;
        if let Some(hem) = hem.filter(|&y| shafts[0].positions.iter().any(|p| p[1] > y - 0.08)) {
            for part in out.parts.iter_mut().chain(panels.iter_mut()) {
                let id = part.name.strip_prefix("tailoring:").or_else(|| part.name.strip_suffix("_0"));
                if id.is_some_and(|id| slots.get(id) == Some(&"bottom") && id != "briefs" && !id.contains("skirt"))
                    && part.positions.iter().any(|p| p[1] < hem + 0.8) {
                    footwear::boots::ease_hem(part, &shafts[0]);
                }
            }
        }
        out.parts.extend(shafts);
    }
    let shoe_trim = footwear::period::finish(&mut out.parts, &effective);
    if loafers && let Some(color) = effective["garmentStyles"]["loafers"]["sockColor"].as_str() {
        out.parts.push(footwear::socks::fit(
            &neutral, coords, faces, &current_normals, &mut hidden, color,
        ));
    }
    if let Some(hood) = out.parts.iter().find_map(hoods::fold) {
        out.parts.push(hood);
    }
    let gloves = gloves::selected(params);
    if gloves.is_some() || (exposed && out.parts.iter().any(|p| p.name == "gallery_blouse_0")) {
        gloves::seat_watches(&mut out.parts, &bake, &lib.base.meta, &neutral, faces, coords, params)?;
    }
    if let Some(id) = gloves {
        out.parts.extend(gloves::build(&bake, &lib.base.meta, coords, &current_normals, params, id)?);
        hidden.extend(bake.hidden_faces.get("gloves").ok_or("missing glove mask")?.iter().copied());
    }
    out.parts.extend(shoe_trim);
    out.parts.extend(hems);
    out.parts.extend(panels);
    if s(params, "facialHair").is_some_and(|s| s == "stubble" || s == "mustache_stubble") {
        if let Some(part) = tattoo_part(
            lib,
            coords,
            "stubble",
            s(params, "beardColor").unwrap_or("#241a13"),
        )? {
            out.parts.push(part);
        }
    }
    if s(params, "hair") == Some("buzz") {
        if let Some(part) = tattoo_part(
            lib,
            coords,
            "buzz_scalp",
            s(params, "hairColor").unwrap_or("#2a1e16"),
        )? {
            out.parts.push(part);
        }
    }
    let ink = s(params, "tattooInk").unwrap_or("#1c2128");
    for id in strings(params, "tattoos").filter(|_| years >= 18.) {
        if let Some(part) = tattoo_part(lib, coords, id, ink)? {
            out.parts.push(part)
        }
    }
    if s(params, "vehicle") == Some("bicycle") {
        out.parts.push(bicycle(coords));
    }
    if let Some(closed) = shell.or(stock_suit.then_some(false)) {
        // The stock masks leave the sides of the ribcage visible under
        // roomy sleeves. Keep the V, wrists, neck and lower hem exposed.
        for (index, quad) in faces.chunks_exact(4).enumerate() {
            if quad.iter().all(|&v| {
                let [x, y, z] = neutral[v as usize];
                (1.65..5.48).contains(&y)
                    && (!short || y > 2.45)
                    && if open {
                        overshirts::beneath_sleeve(x, y)
                    } else {
                        x.abs() < 3.42
                    }
                    && (closed || x.abs() > 0.88 || z < 0.12)
            }) {
                hidden.insert(index as u32);
            }
        }
    }
    // Keep a one-face rim of skin beneath garment edges. Garments are offset
    // from the body surface, so deleting skin right up to an open hem leaves
    // a visible slit between the two meshes, even with an exact coverage mask.
    let mut exposed_vertices = BTreeSet::new();
    for (index, face) in faces.chunks_exact(4).enumerate() {
        if !hidden.contains(&(index as u32)) {
            exposed_vertices.extend(face.iter().copied());
        }
    }
    hidden.retain(|&index| {
        faces
            .get(index as usize * 4..index as usize * 4 + 4)
            .is_some_and(|face| face.iter().all(|vertex| !exposed_vertices.contains(vertex)))
    });
    earrings::fit(&mut out.parts, params)?;
    out.hidden_faces = hidden.into_iter().collect();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ara::AraRecipe,
        native_character::NativeCharacter,
        native_morph::apply_targets,
    };

    #[test]
    fn wardrobe_ids_resolve_to_one_design() {
        let catalog = crate::ara::native_catalog();
        for list in ["garments", "outfit_sets"] {
            let mut ids = BTreeSet::new();
            for item in catalog[list].as_array().unwrap() {
                let id = item["id"].as_str().unwrap();
                assert!(ids.insert(id), "duplicate {list} id {id}");
            }
        }
        for field in catalog["fields"].as_array().unwrap() {
            let mut ids = BTreeSet::new();
            if let Some(choices) = field["choices"].as_array() {
                for item in choices {
                    if let Some(id) = item["id"].as_str() {
                        assert!(ids.insert(id), "duplicate {} choice {id}", field["id"]);
                    }
                }
            }
        }
        let mut panels = BTreeSet::new();
        use crate::native_tailoring::{TOPS, BOTTOMS, JACKETS};
        for id in TOPS.iter().chain(BOTTOMS).chain(JACKETS) {
            assert!(panels.insert(id), "duplicate tailoring panel {id}");
        }
    }

    #[test]
    fn briefs_stay_outside_the_female_body_at_their_direct_references() {
        let lib =
            NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap();
        let mut recipe = AraRecipe::default();
        recipe.params["gender"] = json!(0.0);
        for key in [
            "outfit", "top", "bottom", "jacket", "shoes", "hat", "carry", "weapon",
        ] {
            recipe.params[key] = json!("none");
        }
        recipe.params["accessories"] = json!([]);
        recipe.params["underwear"] = json!(true);
        let coords = apply_targets(&lib, &recipe.params).unwrap();
        let wardrobe = build_wardrobe(&lib, &coords, &recipe.params).unwrap();
        let briefs = wardrobe
            .parts
            .iter()
            .find(|part| part.name == "briefs_0")
            .expect("female wardrobe includes briefs");
        let normals = body_normals(&coords, lib.base.arrays["faceVerts"].u32().unwrap());
        let mut seen_references = BTreeSet::new();
        for (position, reference) in briefs.positions.iter().zip(&briefs.refs) {
            assert_eq!(reference[0], reference[1]);
            assert_eq!(reference[1], reference[2]);
            let body = Vec3::from(coords[reference[0] as usize]);
            let clearance = (Vec3::from(*position) - body).dot(normals[reference[0] as usize]);
            let required = if seen_references.insert(reference[0]) {
                0.03
            } else {
                0.0045
            };
            assert!(
                clearance >= required - 0.000_1,
                "brief vertex {} must remain outside its female body reference ({clearance}, expected {required})",
                reference[0]
            );
        }
    }

    #[test]
    fn gallery_neckline_transitions_keep_accessories_and_pattern_caches_isolated() {
        let lib =
            NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap();
        let mut recipe = AraRecipe::default();
        for key in ["outfit", "bottom", "jacket", "shoes", "hat", "carry", "weapon"] {
            recipe.params[key] = json!("none");
        }
        recipe.params["top"] = json!("gallery_blouse");

        let build = |recipe: &AraRecipe| {
            let character = NativeCharacter::build(&lib, recipe).unwrap();
            for part in &character.parts {
                assert!(
                    !part.positions.is_empty(),
                    "{} must retain mesh positions",
                    part.name
                );
                assert!(
                    !part.indices.is_empty() && part.indices.len() % 3 == 0,
                    "{} must retain complete triangles",
                    part.name
                );
                assert_eq!(part.uvs.len(), part.positions.len(), "{} has mismatched UVs", part.name);
                assert!(
                    part.refs.is_empty() || part.refs.len() == part.positions.len(),
                    "{} has mismatched references",
                    part.name
                );
                assert!(
                    part.ref_weights.is_empty() || part.ref_weights.len() == part.positions.len(),
                    "{} has mismatched weights",
                    part.name
                );
                assert!(
                    part.positions.iter().flatten().all(|coordinate| coordinate.is_finite()),
                    "{} contains a non-finite position",
                    part.name
                );
                assert!(
                    part.indices.iter().all(|&index| (index as usize) < part.positions.len()),
                    "{} contains an out-of-range index",
                    part.name
                );
            }
            character
        };
        let has = |character: &NativeCharacter, name: &str| {
            character.parts.iter().any(|part| part.name == name)
        };
        let open_gallery = |character: &NativeCharacter| {
            character.parts.iter().any(|part| {
                part.name == "gallery_blouse_0" && part.material["openNeckline"] == true
            })
        };

        recipe.params["garmentStyles"]["gallery_blouse"]["neckline"] = json!("open");
        recipe.params["accessories"] = json!(["fine_pendant", "watch"]);
        let gallery_open = build(&recipe);
        assert!(open_gallery(&gallery_open));
        assert!(has(&gallery_open, "fine_pendant_0"));
        assert!(has(&gallery_open, "watch_0"));

        recipe.params["garmentStyles"]["gallery_blouse"]["neckline"] = json!("classic");
        recipe.params["accessories"] = json!([]);
        let gallery_classic = build(&recipe);
        assert!(!open_gallery(&gallery_classic));
        assert!(!has(&gallery_classic, "fine_pendant_0"));
        assert!(!has(&gallery_classic, "watch_0"));

        recipe.params["garmentStyles"]["gallery_blouse"]["neckline"] = json!("open");
        recipe.params["accessories"] = json!(["neck_sailor", "watch"]);
        let gallery_scarf = build(&recipe);
        assert!(!open_gallery(&gallery_scarf));
        assert!(has(&gallery_scarf, "neck_sailor_0"));
        assert!(has(&gallery_scarf, "watch_0"));

        recipe.params["accessories"] = json!(["fine_pendant", "watch"]);
        recipe.params["jacket"] = json!("suit_jacket");
        let gallery_covered = build(&recipe);
        assert!(!open_gallery(&gallery_covered));
        assert!(has(&gallery_covered, "fine_pendant_0"));
        assert!(has(&gallery_covered, "watch_0"));

        recipe.params["jacket"] = json!("none");
        let gallery_reopened = build(&recipe);
        assert!(open_gallery(&gallery_reopened));
        assert!(has(&gallery_reopened, "fine_pendant_0"));
        assert!(has(&gallery_reopened, "watch_0"));

        recipe.params["top"] = json!("promenade_blouse");
        recipe.params["accessories"] = json!([]);
        let promenade = build(&recipe);
        assert!(has(&promenade, "promenade_blouse_0"));
        assert!(!open_gallery(&promenade));

        recipe.params["top"] = json!("gallery_blouse");
        recipe.params["accessories"] = json!(["fine_pendant", "watch"]);
        let gallery_after_promenade = build(&recipe);
        assert!(open_gallery(&gallery_after_promenade));
        assert!(has(&gallery_after_promenade, "fine_pendant_0"));
        assert!(has(&gallery_after_promenade, "watch_0"));
    }
    #[test]
    fn proxy_garment_keeps_authored_fitting_displacements() {
        let lib =
            NativeLibrary::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native")).unwrap();
        let mut recipe = AraRecipe::default();
        recipe.params["gender"] = json!(0.0);
        recipe.params["weight"] = json!(0.85);
        let coords = apply_targets(&lib, &recipe.params).unwrap();
        let neutral: Vec<[f32; 3]> = lib.base.arrays["positions"]
            .f32()
            .unwrap()
            .chunks_exact(3)
            .map(|v| [v[0], v[1], v[2]])
            .collect();
        let faces = lib.base.arrays["faceVerts"].u32().unwrap();
        let normals = body_normals(&coords, faces);
        let templates = baked(&lib).unwrap();
        let mut direct_refs = 0;
        for template in &templates.parts["suit_jacket"] {
            let part = instantiate(
                template.clone(),
                &coords,
                &neutral,
                &normals,
                &recipe.params,
                "suit_jacket",
                None,
            );
            for (index, position) in part.positions.iter().enumerate() {
                let refs = template.refs[index];
                let weights = template.weights[index];
                direct_refs += usize::from(refs[0] == refs[1] && refs[1] == refs[2]);
                let mut now = Vec3::ZERO;
                let mut old = Vec3::ZERO;
                for k in 0..3 {
                    now += Vec3::from(coords[refs[k] as usize]) * weights[k];
                    old += Vec3::from(neutral[refs[k] as usize]) * weights[k];
                }
                let expected = now + Vec3::from(template.positions[index]) - old;
                assert!(
                    Vec3::from(*position).abs_diff_eq(expected, 1e-5),
                    "proxy fitting offset changed at {index}"
                );
            }
        }
        assert!(
            direct_refs > 100,
            "fixture must exercise proxy direct references"
        );
    }

    #[test]
    fn invalid_inner_shirt_triangles_are_rejected_before_fitting() {
        let mut bake = json!({"parts":{"shirt":[{
            "name":"shirt_0","positions":[[0,0,0],[0,1,0],[1,0,0]],
            "indices":[0,1,2], "uvs":[], "refs":[], "weights":[], "material":{}
        }]}});
        assert!(decode_bake(bake.to_string().as_bytes(), 3).is_ok());
        for indices in [json!([0, 1]), json!([0, 1, 999])] {
            bake["parts"]["shirt"][0]["indices"] = indices;
            let err = decode_bake(bake.to_string().as_bytes(), 3).err().unwrap();
            assert!(err.contains("shirt_0"), "{err}");
        }
    }

    #[test]
    fn reject_stale_trouser_bindings_before_fitting_cuffs() {
        let bake = json!({"parts":{"trousers":[{
            "name":"trousers_0","positions":[[0,0,0]],
            "indices":[], "uvs":[], "refs":[[3,0,0]], "weights":[[1,0,0]], "material":{}
        }]}});
        let err = decode_bake(bake.to_string().as_bytes(), 3).err().unwrap();
        assert!(err.contains("binding for trousers_0"), "{err}");
    }

    #[test]
    fn reject_incomplete_bindings_before_projecting_a_vest() {
        let bake = json!({"parts":{"uniform_shirt":[{
            "name":"uniform_shirt_0","positions":[[0,0,0],[0,1,0],[1,0,0]],
            "indices":[0,1,2], "uvs":[], "refs":[[0,0,0]], "weights":[], "material":{}
        }]}});
        let err = decode_bake(bake.to_string().as_bytes(), 3).err().unwrap();
        assert!(err.contains("bindings for uniform_shirt_0"), "{err}");
    }

    fn test_part(position: [f32; 3], weights: [f32; 3]) -> NativePart {
        NativePart {
            name: "test".into(),
            positions: vec![position],
            indices: vec![],
            uvs: vec![],
            refs: vec![[0, 1, 2]],
            ref_weights: vec![weights],
            rigid_joint: None,
            skin_weight_source_topology: None,
            material: json!({}),
        }
    }

    #[test]
    fn cartoon_clothing_transports_offsets_but_skips_non_clothing_parts() {
        let neutral = vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
        let current = vec![[0., 0., 0.], [2., 0., 0.], [0., 3., 0.]];
        let field = BodyDeformation::new(&neutral, &current, &[0, 1, 2, 2], &[1, 1, 1]).unwrap();
        let offset = Vec3::new(0.5, 0.1, 0.);
        let expected = field
            .transform_offset([0, 1, 2], [1., 0., 0.], offset)
            .unwrap();
        let mut parts = vec![
            test_part(offset.to_array(), [1., 0., 0.]),
            test_part(offset.to_array(), [1., 0., 0.]),
        ];
        assert_eq!(
            adapt_cartoon_clothing_offsets(&mut parts, &[true, false], &current, &field),
            1
        );
        assert!(Vec3::from(parts[0].positions[0]).abs_diff_eq(expected, 1e-5));
        assert_eq!(parts[1].positions[0], offset.to_array());
    }

    #[test]
    fn cartoon_clothing_keeps_legacy_position_for_negative_stock_weights() {
        let neutral = vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
        let current = vec![[0., 0., 0.], [2., 0., 0.], [0., 3., 0.]];
        let field = BodyDeformation::new(&neutral, &current, &[0, 1, 2, 2], &[1, 1, 1]).unwrap();
        let position = [0.5, 0.1, 0.];
        let mut parts = vec![test_part(position, [1.1, -0.1, 0.])];
        assert_eq!(
            adapt_cartoon_clothing_offsets(&mut parts, &[true], &current, &field),
            0
        );
        assert_eq!(parts[0].positions[0], position);
    }

    #[test]
    fn briefs_are_explicitly_excluded_from_cartoon_offset_transport() {
        assert!(!is_adaptive_stock_clothing("briefs", Some("bottom")));
        let neutral = vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
        let current = vec![[0., 0., 0.], [2., 0., 0.], [0., 3., 0.]];
        let field = BodyDeformation::new(&neutral, &current, &[0, 1, 2, 2], &[1, 1, 1]).unwrap();
        let original = [0.03, 0.01, 0.02];
        let mut shell = vec![test_part(original, [1., 0., 0.])];
        assert_eq!(
            adapt_cartoon_clothing_offsets(&mut shell, &[false], &current, &field),
            0
        );
        assert_eq!(shell[0].positions[0], original);
    }

    #[test]
    fn layer_clearance_runs_after_adaptive_offsets() {
        let neutral = vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
        let current = vec![[0., 0., 0.], [2., 0., 0.], [0., 3., 0.]];
        let field = BodyDeformation::new(&neutral, &current, &[0, 1, 2, 2], &[1, 1, 1]).unwrap();
        let mut parts = vec![
            test_part([0., 0., 0.01], [1., 0., 0.]),
            test_part([0., 0., 0.011], [1., 0., 0.]),
            test_part([0., 0., 0.012], [1., 0., 0.]),
        ];
        adapt_cartoon_clothing_offsets(&mut parts, &[true, true, true], &current, &field);
        separate_layers(
            &mut parts,
            &[1, 2, 3],
            &current,
            &[Vec3::Z; 3],
            &[0, 1, 2, 2],
        );
        assert!(parts[1].positions[0][2] >= parts[0].positions[0][2] + LAYER_GAP - 1e-6);
        assert!(parts[2].positions[0][2] >= parts[1].positions[0][2] + LAYER_GAP - 1e-6);
    }
}
