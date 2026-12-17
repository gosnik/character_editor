//! Painterly colour zones on the shared hm08 face island. All distances
//! are in a 2048-unit reference atlas, including on reduced mobile skins.
use image::{imageops, RgbaImage};
use serde_json::Value;

fn falloff(x: f32, y: f32) -> f32 {
    let t = (1. - x * x - y * y).max(0.);
    t * t * (3. - 2. * t)
}

// The inner cheeks and palate occupy a separate island below the face.
// Leave a gutter around the fingertips just to its upper left. The lip
// opening is at the high-v edge and receives more light than the throat.
fn shade_mouth(image: &mut RgbaImage, strength: f32) {
    let (w, h) = image.dimensions();
    for v in h * 1756 / 2048..h * 2036 / 2048 {
        let y = (v as f32 + 0.5) * 2048. / h as f32;
        let left = if y < 1834. { 1572 } else { 1544 };
        let light = ((y - 1870.) / 158.).clamp(0., 1.);
        let tint = [0.35 + 0.29 * light, 0.19 + 0.21 * light, 0.25 + 0.19 * light];
        for u in w * left / 2048..w * 1904 / 2048 {
            let pixel = image.get_pixel_mut(u, v);
            for k in 0..3 {
                pixel[k] = (pixel[k] as f32 * (1. + strength * (tint[k] - 1.))).round() as u8;
            }
        }
    }
}

pub(super) fn paint(image: &mut RgbaImage, material: &Value, strength: f32) {
    let (w, h) = image.dimensions();
    if w < 32 || h < 32 {
        return super::cartoon_skin(image, strength);
    }
    // The atlas is rotated clockwise relative to the face. Preserve lip,
    // nostril and lid shading at a smaller blur radius than the surrounding skin.
    let u0 = w * 1650 / 2048;
    let v0 = h * 860 / 2048;
    let rw = w * 1928 / 2048 - u0;
    let rh = h * 1256 / 2048 - v0;
    let island = imageops::crop_imm(image, u0, v0, rw, rh).to_image();
    let detail = imageops::blur(&island, (w as f32 / 570.).max(0.5));
    super::cartoon_skin(image, strength);
    if material["studioCavity"] == true {
        shade_mouth(image, strength);
    }
    let blush = match material["studioFlush"].as_str() {
        Some("soft") => 0.,
        Some("rosy") => 1.12,
        Some("sun") => 1.1,
        _ => 0.73,
    };
    let lip = match material["studioLips"].as_str() {
        Some("rose") => [0.08, -0.28, -0.16],
        Some("berry") => [-0.09, -0.41, -0.14],
        Some("peach") => [0.14, -0.13, -0.22],
        _ => [0.035, -0.075, -0.055],
    };
    // Relative pigment and reflected light keep the underlying complexion
    // visible. Bare leaves existing skins unchanged.
    let lids = match material["studioLids"].as_str() {
        Some("sable") => Some(([-0.13, -0.24, -0.29], [0.08, 0.045, 0.025])),
        Some("copper") => Some(([0.03, -0.29, -0.42], [0.30, 0.125, 0.035])),
        Some("plum") => Some(([-0.25, -0.49, -0.13], [0.17, 0.055, 0.19])),
        Some("teal") => Some(([-0.54, -0.16, -0.08], [0.035, 0.19, 0.21])),
        _ => None,
    };
    let intensity = match material["studioLidIntensity"].as_str() {
        Some("sheer") => 0.34,
        Some("bold") => 1.,
        _ => 0.60,
    };
    let sun = material["studioFlush"] == "sun";
    for (i, j, p) in detail.enumerate_pixels() {
        let u = i + u0;
        let v = j + v0;
        let x = ((v as f32 + 0.5) * 2048. / h as f32 - 1058.).abs();
        let y = (u as f32 + 0.5) * 2048. / w as f32;
        let cheek = falloff((x - 94.) / 72., (y - 1772.) / 54.);
        let nose = falloff(x / 39., (y - 1790.) / 29.);
        let lip_area = falloff(x / 62., (y - 1857.) / 37.);
        let eyelid = falloff((x - 74.) / 61., (y - 1712.) / 34.);
        let definition = (lip_area * 0.82 + nose * 0.58 + eyelid * 0.34).min(1.);
        let tint = (cheek
            + 0.6 * nose
            + if sun {
                0.65 * falloff(x / 104., (y - 1758.) / 32.)
            } else {
                0.
            })
            * blush;
        if tint == 0. && definition == 0. {
            continue;
        }
        let skin = image.get_pixel_mut(u, v);
        let warm = if sun {
            [0.10, -0.055, -0.14]
        } else {
            [0.087, -0.10, -0.071]
        };
        let lip_mask = falloff(x / 51., (y - 1858. + 0.003 * x * x) / 23.);
        // Trace the upper lid in the rotated atlas. The centre of the
        // moving fold is higher than the corners, especially at the nose.
        let lid_colour = lids.filter(|_| eyelid > 0. && y < 1721.).map(|(dye, light)| {
            let across = (x - 69.) / 30.;
            let fold = y - 1706. - 9. * across * across + 2. * across;
            let wash = falloff((x - 73.) / 43., (fold + 3.) / 19.);
            let outer = falloff((x - 85.) / 26., (fold + 3.) / 13.);
            let sheen = falloff((x - 64.) / 23., (fold - 1.) / 8.);
            let edge = ((1721. - y) / 8.).min(1.);
            (dye, light, wash * edge, outer * edge, sheen * edge)
        });
        for k in 0..3 {
            let base = skin[k] as f32;
            // Match the lift applied to the surrounding skin before blending.
            let local = (p[k] as f32 / 255.).powf(1. - 0.16 * strength) * 255.;
            let colour = base + (local - base) * definition * strength;
            let mut change = warm[k] * tint + lip[k] * lip_mask;
            if let Some((dye, light, wash, outer, sheen)) = lid_colour {
                change += intensity * (dye[k] * wash - 0.14 * outer + light[k] * sheen);
            }
            skin[k] = (colour
                + change
                    * strength
                    * if change > 0. {
                        colour.min(1.6 * (255. - colour))
                    } else {
                        colour
                    })
            .round() as u8;
        }
    }
    let (count, opacity) = match material["studioFreckles"].as_str() {
        Some("light") => (21, 0.31),
        Some("full") => (48, 0.39),
        _ => return,
    };
    // Stable marks travel with the skin UVs through sculpting, animation and
    // level-of-detail changes. Draw in small boxes instead of scanning the atlas.
    let mut seed = 0x95afa33d_u32;
    let mut sample = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    let sx = w as f32 / 2048.;
    let sy = h as f32 / 2048.;
    for i in 0..count {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let offset = if i % 5 == 0 {
            sample() * 47.
        } else {
            46. + sample() * 84.
        };
        let cy = (1058. + side * offset) * sy;
        let cx = (1755. + offset * 0.12 + (sample() + sample() - 1.) * 31.) * sx;
        let r = 1.6 + sample().powi(2) * 2.4;
        let weight = strength * opacity * (0.64 + sample() * 0.36);
        let rx = (r * sx).max(0.75);
        let ry = (r * sy).max(0.75);
        for u in (cx - rx - 1.) as u32..((cx + rx + 1.) as u32).min(w) {
            for v in (cy - ry - 1.) as u32..((cy + ry + 1.) as u32).min(h) {
                let distance = ((u as f32 + 0.5 - cx) / rx).hypot((v as f32 + 0.5 - cy) / ry);
                let f = weight * ((1. - distance) * rx + 0.45).clamp(0., 1.);
                let p = image.get_pixel_mut(u, v);
                for k in 0..3 {
                    p[k] = (p[k] as f32 * (1. - [0.72, 1., 1.04][k] * f)).round() as u8;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;
    use serde_json::json;

    #[test]
    fn marks_follow_the_same_skin_region_at_mobile_and_desktop_sizes() {
        let mut samples = Vec::new();
        for size in [512, 1024] {
            let original = RgbaImage::from_pixel(size, size, Rgba([117, 74, 54, 209]));
            let mut plain = original.clone();
            paint(&mut plain, &json!({}), 1.);
            let mut marked = original;
            paint(
                &mut marked,
                &json!({"studioFreckles":"full","studioLips":"berry","studioFlush":"rosy"}),
                1.,
            );
            let mut changed = 0;
            for (x, y, p) in marked.enumerate_pixels() {
                let q = plain.get_pixel(x, y);
                assert_eq!(p[3], 209);
                if p != q {
                    let u = x * 2048 / size;
                    let v = y * 2048 / size;
                    assert!((1700..1890).contains(&u) && (884..1230).contains(&v));
                    changed += 1;
                }
            }
            assert!(changed > 200);
            // The centre of the lower lip must stay more saturated on dark skin.
            let at = |im: &RgbaImage| im.get_pixel(1858 * size / 2048, 1058 * size / 2048)[1];
            assert!(at(&marked) + 20 < at(&plain));
            samples.push(marked);
        }
        let smaller = imageops::resize(&samples[1], 512, 512, imageops::FilterType::Triangle);
        let mut error = 0.;
        for y in 230..300 {
            for x in 425..471 {
                error += samples[0].get_pixel(x, y)[1].abs_diff(smaller.get_pixel(x, y)[1]) as f32;
            }
        }
        assert!(error / (70. * 46.) < 2.);
    }
}
