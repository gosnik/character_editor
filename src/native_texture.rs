//! Deterministic native fabric patterns. No browser canvas or generated web textures.
mod complexion;
mod fibre;
mod shirting;

pub(crate) const SHIRT_PRINTS: &[&str] = &[
    "tartan", "windowpane", "buffalo", "orbit", "sunburst", "paisley", "sprig", "hibiscus", "lozenge",
];

// Size of one procedural repeat in fitted garment space (decimetres).
pub fn print_pitch(pattern: &str) -> Option<f32> {
    Some(match pattern {
        "mosaic" => 1.03,
        "bouquet" => 1.26,
        "tartan" => 1.43,
        "windowpane" => 0.91,
        "buffalo" => 0.82,
        "orbit" => 1.27,
        "lozenge" => 1.74,
        "sunburst" => 1.34,
        "paisley" => 1.13,
        "sprig" => 0.88,
        "hibiscus" => 1.54,
        _ => return None,
    })
}

use crate::ara::rgb;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use serde_json::Value;

/// Two-colour floral repeat inspired by the small, hand-printed dresses in the
/// character references. A single tile repeats across the fitted fabric.
fn bouquet_print(x: u32, y: u32, base: [f32; 3], accent: [f32; 3]) -> [f32; 3] {
    let px = (x % 64) as f32;
    let py = (y % 64) as f32;
    let shade = |amount: f32| {
        std::array::from_fn(|k| (accent[k] * (1. - amount) + base[k] * amount) * 0.68)
    };
    let tint = |amount: f32| std::array::from_fn(|k| accent[k] * (1. - amount) + base[k] * amount);

    // Five fixed petal offsets avoid trigonometry in this per-pixel, cached pass.
    let flower = |cx: f32, cy: f32, scale: f32| {
        const PETALS: [(f32, f32); 5] = [
            (0., -8.),
            (7.6, -2.5),
            (4.7, 6.5),
            (-4.7, 6.5),
            (-7.6, -2.5),
        ];
        let radius = 5.6 * scale;
        let mut nearest = f32::MAX;
        for (ox, oy) in PETALS {
            let dx = px - (cx + ox * scale);
            let dy = py - (cy + oy * scale);
            nearest = nearest.min(dx * dx + dy * dy);
        }
        let core_x = px - cx;
        let core_y = py - cy;
        let core = core_x * core_x + core_y * core_y;
        if core < 10. * scale * scale {
            Some(shade(0.08))
        } else if nearest < radius * radius {
            Some(if nearest > (radius - 1.15).powi(2) {
                shade(0.20)
            } else {
                tint(0.07)
            })
        } else {
            None
        }
    };

    if let Some(colour) = flower(21., 21., 1.) {
        return colour;
    }
    if let Some(colour) = flower(47., 46., 0.62) {
        return colour;
    }

    // Diamond leaves and fine stems complete the bouquet without a third dye.
    let leaf = |cx: f32, cy: f32, width: f32, height: f32| {
        ((px - cx).abs() / width + (py - cy).abs() / height) < 1.
    };
    if leaf(38., 13., 5.5, 3.) || leaf(12., 41., 4.5, 2.6) || leaf(55., 30., 3.8, 2.2) {
        return shade(0.32);
    }
    let stem = (px - 29.).abs() < 0.8 && (py - 29.) < 14. && (py - 29.) > -3.;
    if stem || ((py - 39.).abs() < 0.75 && px > 38. && px < 48.) {
        return shade(0.12);
    }
    base
}

/// 1970s-style nested square repeat. Every edge uses the same 64px cell, so
/// the 256px texture has no repeat seam.
fn mosaic_print(x: u32, y: u32, base: [f32; 3], accent: [f32; 3]) -> [f32; 3] {
    let px = (x % 64) as f32 - 32.;
    let py = (y % 64) as f32 - 32.;
    let edge = px.abs().max(py.abs());
    let tint = |amount: f32| std::array::from_fn(|k| accent[k] * (1. - amount) + base[k] * amount);
    let shade = |amount: f32| {
        std::array::from_fn(|k| (accent[k] * (1. - amount) + base[k] * amount) * 0.72)
    };

    if edge < 25. {
        // Thick outlines keep the retro gold squares clear at Studio scale.
        if edge > 21. || (edge > 12. && edge < 15.) {
            shade(0.10)
        } else if edge > 15. {
            tint(0.16)
        } else if edge > 8. {
            base
        } else {
            tint(0.04)
        }
    } else if (px.abs() < 3. && py.abs() < 29.) || (py.abs() < 3. && px.abs() < 29.) {
        // Small joins make the repeat read as a mosaic, not isolated tiles.
        shade(0.34)
    } else {
        base
    }
}

fn native_print_color(
    pattern: &str,
    x: u32,
    y: u32,
    base: [f32; 3],
    accent: [f32; 3],
) -> Option<[f32; 3]> {
    match pattern {
        "bouquet" => Some(bouquet_print(x, y, base, accent)),
        "mosaic" => Some(mosaic_print(x, y, base, accent)),
        _ => shirting::print(pattern, x, y, base, accent),
    }
}

pub fn fabric_image(material: &Value) -> Image {
    if material["pattern"] == "studio_fibre" {
        return fibre::image(material);
    }
    if material["studioPanel"].is_string() {
        return crate::native_tailoring::image(material);
    }
    let pattern = material["pattern"].as_str().unwrap_or("solid");
    let primary = rgb(material["color"].as_str().unwrap_or("#6b7984"));
    let secondary = rgb(material["color2"].as_str().unwrap_or("#20262f"));
    // Upload one seamless tile instead of baking sixteen identical copies.
    let printed = print_pitch(pattern).is_some();
    let size = if printed { 64u32 } else { 256 };
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    let seed = pattern
        .bytes()
        .fold(2166136261u32, |s, b| s.wrapping_mul(16777619) ^ b as u32);
    for y in 0..size {
        for x in 0..size {
            let u = x as f32 / size as f32;
            let v = y as f32 / size as f32;
            let noise = |x: u32, y: u32| {
                let mut h = seed ^ (x.wrapping_mul(374761393)) ^ (y.wrapping_mul(668265263));
                h = (h ^ (h >> 13)).wrapping_mul(1274126177);
                ((h ^ (h >> 16)) & 65535) as f32 / 65535.
            };
            let weave = if (x + y) % 2 == 0 { 0.96 } else { 1.04 };
            let native_print = if printed { native_print_color(pattern, x, y, primary, secondary) } else { None };
            let a = match pattern {
                _ if printed => 0.,
                "solid" => 0.,
                "straw" => {
                    let row = y / 5;
                    let twist = ((x + (y % 5) * 2 + 5 * (row % 2)) % 10) as f32 / 10.;
                    0.045 + 0.075 * twist + if y % 5 == 0 { 0.14 } else { 0. }
                }
                "gingham" => 0.44 * ((x / 4) % 2 + (y / 4) % 2) as f32,
                "tweed" => {
                    let check = (x / 8 + y / 16) % 2;
                    let twill = if x / 4 % 2 == 0 { x + y } else { 255 - x + y };
                    0.08 + 0.22 * check as f32
                        + if twill % 4 < 2 { 0.20 } else { 0. }
                        + if x % 16 == 0 || y % 32 == 0 { 0.30 } else { 0. }
                }
                "felt" => noise(x, y) * 0.082,
                "canvas" => noise(x, y) * 0.065 + if (x + y) % 5 == 0 { 0.075 } else { 0. },
                "breton" => {
                    // Seven rows around the body and sleeves, with a plain
                    // yoke. The repeating tile starts below the neckline.
                    let row = (v * 10.).fract();
                    let yarn = ((u * 64.).fract() - 0.5).abs();
                    let stitch = 0.05 * (1. + ((v * 64. + yarn) * std::f32::consts::TAU).cos());
                    if (0.21..0.91).contains(&v) && (0.14..0.55).contains(&row) {
                        1. - stitch
                    } else {
                        stitch
                    }
                }
                "bands" => {
                    let edge = (v * 4.).fract();
                    if (0.36..0.69).contains(&edge) {
                        1.
                    } else if (0.74..0.77).contains(&edge) {
                        0.85
                    } else {
                        0.
                    }
                }
                "knit" | "rib" => {
                    let across = (u * 32.).fract();
                    let stitch = (v * 32. + (across - 0.5).abs() * 0.84).fract();
                    let valley = (across * std::f32::consts::TAU).cos();
                    let yarn = (stitch * std::f32::consts::TAU).cos();
                    let rib = if pattern == "rib" {
                        0.14 * (u * 16. * std::f32::consts::TAU).cos()
                    } else {
                        0.
                    };
                    (0.17 + 0.09 * valley + 0.11 * yarn + rib + noise(x, y) * 0.05).max(0.)
                }
                "pinstripe" | "suiting" | "stripe" | "stripes" => {
                    if x % 32 < 2 {
                        0.65
                    } else {
                        0.
                    }
                }
                "check" | "checks" | "plaid" => {
                    if (x / 24 + y / 24) % 2 == 0 {
                        0.7
                    } else {
                        0.05
                    }
                }
                "camo" | "camouflage" => {
                    let n = noise(x / 24, y / 24);
                    if n > 0.5 {
                        0.85
                    } else {
                        n * 0.6
                    }
                }
                "leather" => noise(x / 3, y / 3) * 0.22,
                "denim" => {
                    if (x + y) % 7 < 2 {
                        0.35
                    } else {
                        0.05
                    }
                }
                "kente" | "aso_oke" | "aso-oke" => {
                    let check = (x / 16 + y / 40) % 3;
                    if check == 0 {
                        0.95
                    } else if (x + y) % 24 < 7 {
                        0.5
                    } else {
                        0.03
                    }
                }
                "ankara" => {
                    if ((u * 8.).fract() - 0.5).powi(2) + ((v * 8.).fract() - 0.5).powi(2) < 0.09 {
                        0.9
                    } else {
                        0.05
                    }
                }
                "adire" => {
                    let w = ((u * 40.).sin() * (v * 34.).cos()).abs();
                    if w > 0.75 {
                        0.85
                    } else {
                        0.05
                    }
                }
                "khaki" | "linen" | "cotton" => noise(x, y) * 0.08,
                "tattered" => {
                    if noise(x / 16, y / 8) > 0.83 {
                        0.85
                    } else {
                        noise(x, y) * 0.1
                    }
                }
                _ => {
                    let rate = 3. + (seed % 13) as f32;
                    (((u * rate * std::f32::consts::TAU).sin()
                        * (v * (rate + 2.) * std::f32::consts::TAU).cos())
                        * 0.5
                        + 0.5)
                        * 0.65
                }
            };
            for k in 0..3 {
                let colour =
                    native_print.map_or(primary[k] * (1. - a) + secondary[k] * a, |c| c[k]);
                data.push((colour * 255. * weave).clamp(0., 255.) as u8);
            }
            data.push(255);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    image
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn shirt_tiles_are_distinct_with_the_same_dyes_and_respond_to_both() {
        let mut tiles = std::collections::HashSet::new();
        for &pattern in SHIRT_PRINTS {
            let render = |a: &str, b: &str| {
                fabric_image(&json!({"pattern": pattern, "color": a, "color2": b})).data.unwrap()
            };
            let original = render("#fddcbc", "#54336a");
            assert_ne!(original, render("#37c268", "#54336a"), "{pattern} primary");
            assert_ne!(original, render("#fddcbc", "#921144"), "{pattern} secondary");
            assert!(tiles.insert(original), "duplicate tile for {pattern}");
        }
    }

    #[test]
    fn patterns_and_colors_change_pixels_deterministically() {
        let a = json!({"pattern":"camo","color":"#4a6545","color2":"#192e1a"});
        let b = json!({"pattern":"kente","color":"#4a6545","color2":"#192e1a"});
        assert_eq!(fabric_image(&a).data, fabric_image(&a).data);
        assert_ne!(fabric_image(&a).data, fabric_image(&b).data);
    }
}

/// Recolors the imported two-tone pattern mask, preserving its authored design.
/// Only patterns without a prepared mask use the procedural fallback above.
pub fn recolor_pattern(root: &std::path::Path, material: &Value) -> Option<Image> {
    if material["studioPanel"].is_string() {
        return None;
    }
    let pattern = material["pattern"].as_str()?;
    if matches!(
        pattern,
        "knit"
            | "rib"
            | "bands"
            | "breton"
            | "studio_fibre"
            | "straw"
            | "felt"
            | "canvas"
            | "tweed"
            | "gingham"
    ) || print_pitch(pattern).is_some() {
        return None;
    }
    let image = image::open(
        root.join("textures")
            .join(format!("wardrobe_pattern_{pattern}.png")),
    )
    .ok()?
    .into_rgba8();
    let (width, height) = image.dimensions();
    let mut data = image.into_raw();
    let a = rgb(material["color"].as_str().unwrap_or("#ffffff"));
    let b = rgb(material["color2"].as_str().unwrap_or("#606060"));
    for pixel in data.chunks_exact_mut(4) {
        let luminance =
            (pixel[0] as f32 * 0.2126 + pixel[1] as f32 * 0.7152 + pixel[2] as f32 * 0.0722) / 255.;
        let blend = ((1. - luminance) / (1. - 96. / 255.)).clamp(0., 1.);
        for k in 0..3 {
            pixel[k] = ((a[k] * (1. - blend) + b[k] * blend) * 255.)
                .round()
                .clamp(0., 255.) as u8;
        }
    }
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    Some(image)
}

#[cfg(test)]
mod mask_tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn authored_patterns_keep_their_designs_and_accept_both_colors() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/native"));
        let a = json!({"pattern":"ankara_floral","color":"#cc3300","color2":"#1177bb"});
        let image = recolor_pattern(root, &a).expect("authored floral pattern missing");
        assert_ne!(image.data, fabric_image(&a).data);
        let mut b = a.clone();
        b["color2"] = json!("#223344");
        assert_ne!(image.data, recolor_pattern(root, &b).unwrap().data);
    }
}

/// Suppress photographic pores/weave while retaining authored color regions.
/// Used by preview and export; alpha coverage is deliberately unchanged.
pub fn soften_diffuse(image: &mut image::RgbaImage, strength: f32) {
    let strength = strength.clamp(0., 1.);
    if strength == 0. || !strength.is_finite() {
        return;
    }
    let sigma = (image.width().max(image.height()) as f32 / 256.).clamp(0.5, 12.);
    let broad = image::imageops::blur(image, sigma);
    for (pixel, blurred) in image.pixels_mut().zip(broad.pixels()) {
        for channel in 0..3 {
            pixel[channel] = (pixel[channel] as f32 * (1. - strength * 0.85)
                + blurred[channel] as f32 * strength * 0.85)
                .round() as u8;
        }
    }
}

/// Cartoon-mode texture pass, chosen by the material's `cartoonKind` (set in
/// `native_cartoon::soften_material`) and scaled by its `cartoonDetail`.
pub fn cartoon_texture(image: &mut image::RgbaImage, material: &Value) {
    // Imported cartoon garments can contain tiny UV islands (buckles, seams,
    // colour blocking) where the standard diffuse blur would destroy authored
    // detail.  This is deliberately an explicit boolean opt-in: malformed or
    // legacy values retain the established cartoon pass.
    if material["preserveCartoonTexture"].as_bool() == Some(true) {
        return;
    }
    let strength = material["cartoonDetail"].as_f64().unwrap_or(0.) as f32;
    let strength = if strength.is_finite() {
        strength.clamp(0., 1.)
    } else {
        0.
    };
    if strength == 0. {
        return;
    }
    match material["cartoonKind"].as_str() {
        Some("skin") => complexion::paint(image, material, strength),
        Some("eyes") => cartoon_eyes(image, strength, material),
        Some("brows") => solid_strands(image, strength, 1. / 64., Some(material)),
        Some("lashes") => solid_strands(image, strength, 1. / 60., None),
        // Painted stubble: the dots merge into one soft beard shade.
        Some("painted") => {
            solid_strands(image, strength, 1. / 120., None);
            let soft = broad_blur(image, image.width() as f32 / 200.);
            for (p, b) in image.pixels_mut().zip(soft.pixels()) {
                p[3] = (b[3] as f32 * (1. - 0.45 * strength)).round() as u8;
            }
        }
        _ => soften_diffuse(image, strength),
    }
}

/// Gaussian blur done at reduced resolution: wide radii stay cheap on 2K skins.
fn broad_blur(image: &image::RgbaImage, sigma: f32) -> image::RgbaImage {
    use image::imageops::{blur, resize, FilterType};
    let (w, h) = image.dimensions();
    let step = (sigma / 2.).floor().clamp(1., 16.) as u32;
    if step == 1 {
        return blur(image, sigma);
    }
    let small = resize(
        image,
        (w / step).max(1),
        (h / step).max(1),
        FilterType::Triangle,
    );
    resize(
        &blur(&small, sigma / step as f32),
        w,
        h,
        FilterType::Triangle,
    )
}

/// Flat, toy-like skin: keep only broad regional colour (lips, cheeks, nipples,
/// nails), lift the tone a little and drop the photographic contrast.
fn cartoon_skin(image: &mut image::RgbaImage, strength: f32) {
    let sigma = image.width().max(image.height()) as f32 / 110.;
    let broad = broad_blur(image, sigma);
    // The blurred channels are bytes. Evaluate the transfer curve once
    // per possible input rather than millions of times per portrait.
    let lift = 1. - 0.16 * strength;
    let curve: [f32; 256] = std::array::from_fn(|v| (v as f32 / 255.).powf(lift) * 255.);
    for (pixel, blurred) in image.pixels_mut().zip(broad.pixels()) {
        for c in 0..3 {
            let flat = curve[blurred[c] as usize];
            pixel[c] = (pixel[c] as f32 + (flat - pixel[c] as f32) * strength).round() as u8;
        }
    }
}

/// MakeHuman eye atlas: two eyeballs, irises at these UV centres (image space).
const IRIS_CENTRES: [[f32; 2]; 2] = [[0.289, 0.707], [0.705, 0.295]];
const IRIS_RADIUS: f32 = 0.11;
/// Keep the source sampling annulus fixed across size changes. Otherwise
/// enlarging the iris also pulls white sclera into the chosen eye colour.
fn cartoon_eyes(image: &mut image::RgbaImage, strength: f32, material: &Value) {
    let radius = match material["studioIrisSize"].as_str() {
        Some("small") => 0.108,
        Some("large") => 0.138,
        _ => 0.125,
    };
    let pupil_share = match material["studioPupil"].as_str() {
        Some("narrow") => 0.43,
        Some("wide") => 0.66,
        _ => 0.56,
    };
    let depth = material["studioIrisDepth"].as_str();
    let deep = depth == Some("deep");
    let luminous = depth == Some("luminous");
    let catchlight = material["studioCatchlight"].as_str();
    let (shine, key_size) = match material["studioEyeShine"].as_str() {
        Some("soft") => (0.66, 0.15),
        Some("bright") => (1.16, 0.215),
        _ => (1., 0.18),
    };
    let (w, h) = image.dimensions();
    let size = w.min(h) as f32;
    let mut iris = [0f32; 3];
    let mut count = 0f32;
    // Visit the two small sampling boxes in the same scanline order as
    // the atlas. Both colour sums and the count stay stable on old looks.
    let outer = IRIS_RADIUS * 0.85;
    let bounds = |centre: f32, extent: u32| {
        ((centre - outer) * extent as f32) as u32
            ..(((centre + outer) * extent as f32).ceil() as u32).min(extent)
    };
    for [cx, cy] in IRIS_CENTRES.into_iter().rev() {
        for y in bounds(cy, h) {
            let dy = y as f32 / h as f32 - cy;
            for x in bounds(cx, w) {
                let dx = x as f32 / w as f32 - cx;
                let d2 = dx * dx + dy * dy;
                if d2 > (IRIS_RADIUS * 0.5).powi(2) && d2 < outer * outer {
                    let p = image.get_pixel(x, y);
                    for c in 0..3 {
                        iris[c] += p[c] as f32;
                    }
                    count += 1.;
                }
            }
        }
    }
    let iris = iris.map(|c| c / count.max(1.));
    let aa = 1.5 / size;
    let edge = |d: f32, r: f32| ((r - d) / aa + 0.5).clamp(0., 1.);
    for (x, y, p) in image.enumerate_pixels_mut() {
        let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
        // The two painted islands sit on opposite sides of the atlas.
        // Their shading extents never reach the separating diagonal.
        let centre = IRIS_CENTRES[usize::from(u > v)];
        let x = (u - centre[0]) / radius;
        let y = (v - centre[1]) / radius;
        let r2 = x * x + y * y;
        // The full cartoon pass replaces the sclera outright. Preserve
        // the source alpha, including the unused cornea corner.
        if strength == 1. && r2 >= 1.65 * 1.65 {
            p.0[..3].copy_from_slice(&[244, 241, 234]);
            continue;
        }
        let mut colour = [244., 241., 234.];
        if r2 < 1.65 * 1.65 {
            let t = r2.sqrt();
            let lid = ((-y - 0.08) * 1.3).clamp(0., 1.) * ((1.65 - t) * 2.).clamp(0., 1.);
            for channel in &mut colour {
                *channel *= 1. - 0.19 * lid;
            }
            let disc = edge(t * radius, radius);
            if disc > 0. {
                let pupil = edge(t * radius, radius * pupil_share);
                let ring = ((t - 0.82) / 0.145).clamp(0., 1.);
                // Stretch the coloured band between pupil and limbal ring.
                // Broader strokes remain legible on a reduced mobile atlas.
                let radial = ((t - pupil_share) / (1. - pupil_share)).clamp(0., 1.);
                let band = (1. - ((radial - 0.41) / 0.55).powi(2)).max(0.);
                let angle = y.atan2(x);
                let fibres = (angle * 17. + t * 3.).sin() * 0.095
                    + (angle * 29. - t * 4.).sin() * 0.063;
                let light = (0.84 + 0.46 * y - 0.12 * x).clamp(0.33, 1.24);
                let shade = light * (1. - 0.68 * ring) * (1. + band * (0.13 + fibres));
                let crescent = band * (y + 0.16).clamp(0., 1.);
                // A soft cool reflection over the pupil gives the globe depth.
                // Keep the key near the centre so it survives a hooded lid.
                let sky = (1. - ((y + 0.37 + 0.24 * x * x) / 0.31).powi(2)).max(0.)
                    * (1. - t * t).max(0.) * shine;
                let reflection = |cx: f32, cy: f32, size: f32| {
                    edge(((x - cx).powi(2) + (y - cy).powi(2)).sqrt() * radius, size * radius)
                };
                let glint = match catchlight {
                    Some("window") => {
                        // A rounded rectangular softbox, tilted along the dome.
                        let (u, v) = (x + 0.29, y + 0.28);
                        let dx = (0.94 * u - 0.34 * v).abs() - key_size * 0.44;
                        let dy = (0.34 * u + 0.94 * v).abs() - key_size * 0.71;
                        let pane = edge(dx.max(0.).hypot(dy.max(0.)) * radius, key_size * 0.54 * radius);
                        let bounce = reflection(0.38, 0.33, key_size * 0.32);
                        pane * (0.92 - 0.46 * v) + bounce * 0.66
                    }
                    Some("twin") => {
                        reflection(-0.37, -0.24, key_size * 0.88)
                            + 0.9 * reflection(-0.08, -0.42, key_size * 0.44)
                            + 0.54 * reflection(0.32, 0.32, key_size * 0.32)
                    }
                    _ => reflection(-0.32, -0.26, key_size)
                        + 0.82 * reflection(0.36, 0.24, key_size * 0.48),
                };
                let glint = (glint * shine).min(1.);
                // The inner edge recedes under the pupil. A band of reflected
                // light gathers in the lower iris and fades before the dark rim.
                let (density, return_light, dome) = if deep || luminous {
                    let lower = (0.53 + 0.59 * y - 0.12 * x).clamp(0., 1.);
                    let inner = (radial * 4.5).clamp(0., 1.);
                    let rim = 1. - 0.46 * ring;
                    let arc = band * lower.powi(2) * (1. + fibres * 1.9);
                    if deep {
                        ((0.32 + lower * 0.32) * (0.65 + inner * 0.35) * rim, arc * 0.54, 0.69)
                    } else {
                        ((0.51 + lower * 0.49) * (0.55 + inner * 0.45) * rim, arc, 1.08)
                    }
                } else {
                    (1., 0., 1.)
                };
                for c in 0..3 {
                    let pigment = (iris[c] * shade + [32., 27., 18.][c] * crescent) * density
                        + (iris[c] * 0.22 + [28., 25., 15.][c]) * return_light;
                    let dark = [13., 11., 21.][c];
                    let glass = pigment + (dark - pigment) * pupil + [28., 36., 50.][c] * sky * dome;
                    colour[c] += (glass - colour[c]) * disc;
                    colour[c] += (255. - colour[c]) * glint;
                }
            }
        }
        for c in 0..3 {
            p[c] = (p[c] as f32 + (colour[c] - p[c] as f32) * strength).round() as u8;
        }
    }
}

/// Hair-strand cards (brows, lashes) become solid painted shapes: the alpha is
/// widened and hardened, the strands' colour flattened to its mean.
fn solid_strands(
    image: &mut image::RgbaImage,
    strength: f32,
    spread: f32,
    material: Option<&Value>,
) {
    let brushed = material.is_some_and(|m| matches!(m["studioBrowDensity"].as_str(), Some("brushed" | "plush")));
    let sigma = image.width().max(image.height()) as f32 * spread;
    let broad = broad_blur(image, sigma);
    let (mut sum, mut weight) = ([0f32; 3], 0f32);
    for p in image.pixels() {
        let a = p[3] as f32 / 255.;
        for c in 0..3 {
            sum[c] += p[c] as f32 * a;
        }
        weight += a;
    }
    let mut mean = sum.map(|c| c / weight.max(1.));
    let mut gain = 1.;
    // A fine pencil brow can have less than a third the peak coverage
    // of a full brow. Compensate after blurring, before alpha testing.
    // Facial-hair cards also use the strand pass and keep their own dye.
    if let Some(m) = material.filter(|m| m["studioBrowDensity"].is_string()) {
        let peak = broad.pixels().map(|p| p[3]).max().unwrap_or(0);
        let density = match m["studioBrowDensity"].as_str() {
            Some("fine") => 0.77,
            Some("full") => 1.95,
            Some("brushed") => 2.30,
            Some("plush") => 2.65,
            _ => 1.16,
        };
        gain = (148. / peak.max(1) as f32).clamp(1., 2.6) * density;
        if let Some(colour) = m["studioBrowColour"].as_str() {
            mean = rgb(colour).map(|v| 255. * v);
        }
    }
    for ((x, y, p), b) in image.enumerate_pixels_mut().zip(broad.pixels()) {
        // The blurred strand mass follows the authored arch on both UV islands.
        // Its vertical slope lights the crown and darkens the lower edge.
        // Retain a little of the source combing even at full cartoon strength.
        let mut ink = mean;
        if brushed && b[3] > 0 {
            let reach = (sigma * 1.6).max(1.) as u32;
            let above = broad.get_pixel(x, y.saturating_sub(reach))[3] as f32;
            let below = broad.get_pixel(x, (y + reach).min(broad.height() - 1))[3] as f32;
            let slope = (below - above) / (above + below + 18.);
            let fibre = (p[3] as f32 - b[3] as f32) / 255.;
            let light = 0.91 + 0.36 * slope + 0.21 * fibre;
            ink = mean.map(|c| (c * light + 18. * slope.max(0.)).clamp(0., 255.));
        }
        let a = gain * b[3] as f32 / 255.;
        let solid = ((a - 0.06) / 0.22).clamp(0., 1.);
        let solid = solid * solid * (3. - 2. * solid) * 255.;
        p[3] = (p[3] as f32 + (solid - p[3] as f32) * strength).round() as u8;
        for c in 0..3 {
            p[c] = (p[c] as f32 + (ink[c] - p[c] as f32) * strength).round() as u8;
        }
    }
}

#[cfg(test)]
mod cartoon_texture_tests {
    use super::*;
    #[test]
    fn photographic_detail_is_reduced_without_changing_alpha_or_disabled_pixels() {
        let mut texture = image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if (x + y) % 2 == 0 { 40 } else { 200 },
                80,
                120,
                (x * 16) as u8,
            ])
        });
        let original = texture.clone();
        soften_diffuse(&mut texture, 0.);
        assert_eq!(texture, original);
        soften_diffuse(&mut texture, 1.);
        for (pixel, before) in texture.pixels().zip(original.pixels()) {
            assert_eq!(pixel[3], before[3]);
            assert_eq!(pixel[1], 80);
            assert!(pixel[0] > 40 && pixel[0] < 200);
        }
    }

    #[test]
    fn cartoon_eyes_paint_a_large_dark_iris() {
        let mut eye = image::RgbaImage::from_pixel(256, 256, image::Rgba([170, 165, 160, 255]));
        let material = serde_json::json!({"cartoonDetail": 1.0, "cartoonKind": "eyes"});
        cartoon_texture(&mut eye, &material);
        // Inside the cartoon iris but outside the realistic one: now dark.
        let (x, y) = (((0.289 + 0.118) * 256.) as u32, (0.707 * 256.) as u32);
        assert!(eye.get_pixel(x, y)[0] < 120);
        // Far from both irises: flat white sclera.
        assert!(eye.get_pixel(2, 2)[0] > 230);
    }

    #[test]
    fn cartoon_strands_become_solid() {
        let mut brow = image::RgbaImage::from_fn(256, 256, |x, y| {
            let on = (80..176).contains(&y) && x % 3 == 0;
            image::Rgba([20, 20, 20, if on { 255 } else { 0 }])
        });
        let material = serde_json::json!({"cartoonDetail": 1.0, "cartoonKind": "brows"});
        cartoon_texture(&mut brow, &material);
        assert!(brow.get_pixel(126, 128)[3] > 200 && brow.get_pixel(127, 128)[3] > 200);
        assert_eq!(brow.get_pixel(128, 8)[3], 0);
    }

    #[test]
    fn preserve_cartoon_texture_keeps_authored_atlas_bytes_only_for_literal_true() {
        let atlas = image::RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([
                if (x + y) % 2 == 0 { 20 } else { 230 },
                if x % 2 == 0 { 220 } else { 30 },
                if y % 2 == 0 { 40 } else { 210 },
                (x * 16 + y) as u8,
            ])
        });
        let preserved_material = serde_json::json!({
            "cartoonDetail": 1.0,
            "preserveCartoonTexture": true,
        });
        let mut preserved = atlas.clone();
        cartoon_texture(&mut preserved, &preserved_material);
        assert_eq!(preserved, atlas);

        for material in [
            serde_json::json!({"cartoonDetail": 1.0}),
            serde_json::json!({"cartoonDetail": 1.0, "preserveCartoonTexture": false}),
            serde_json::json!({"cartoonDetail": 1.0, "preserveCartoonTexture": "true"}),
        ] {
            let mut softened = atlas.clone();
            cartoon_texture(&mut softened, &material);
            assert_ne!(softened, atlas);
            for (pixel, original) in softened.pixels().zip(atlas.pixels()) {
                assert_eq!(pixel[3], original[3]);
            }
        }
    }
}
