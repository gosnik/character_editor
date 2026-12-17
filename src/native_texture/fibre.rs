//! Low-frequency clumps and finer ribbons following the fitted groom.
//! Coordinates come from each lock or jaw loft, never from screen space.
use super::*;
use std::f32::consts::TAU;

fn bump(x: f32) -> f32 {
    (1. - x * x).max(0.).powi(2)
}

pub(super) fn image(m: &Value) -> Image {
    let kind = m["studioFibre"].as_str().unwrap_or("lock");
    let dye = rgb(m["color"].as_str().unwrap_or("#462e25"));
    let finish = m["studioFinish"].as_str().unwrap_or("natural");
    let reduced = m["studioReduced"] == true;
    let size = if reduced { 64 } else { 128 };
    let mut bytes = Vec::with_capacity((size * size * 4) as usize);
    let seed = m["studioGroup"].as_u64().unwrap_or(0) as f32 * 1.764;
    let (contrast, gloss, silver) = match finish {
        "velvet" => (0.32, 0.10, 0.),
        "silk" => (0.76, 1.08, 0.),
        "pepper" => (0.64, 0.44, 0.52),
        _ => (0.57, 0.47, 0.),
    };
    for j in 0..size {
        let v = (j as f32 + 0.5) / size as f32;
        for i in 0..size {
            let u = (i as f32 + 0.5) / size as f32;
            // The moustache sweeps out from the philtrum. The beard falls
            // towards the chin, drawing the side locks inwards as it turns.
            let (s, t, groups) = match kind {
                "lip" => (v + 0.09 * (u * TAU * 2.).cos(), (u - 0.5).abs() * 2., 5.),
                "jaw" => (u + 0.045 * (1. - v) * (TAU * (u - 0.5)).sin(), v, 14.),
                "cap" => (u + 0.03 * (4. * v).sin(), v, 19.),
                _ => (u, v, 4.),
            };
            let phase = TAU * (groups * s + 0.09 * (7. * t + 2. * s + seed).sin()) + seed;
            let wave = (phase + 0.46 * (phase * 0.61).sin()).cos();
            let valley = ((1. - wave) * 0.5).powi(4);
            let streak = (phase * 2.31 + 1.2 * (t * 6. + seed).sin()).sin();
            let fibre = (phase * 3.61 + 0.6 * (t * 9. + 2. * s).cos()).cos();
            let tips = 1. - bump((1. - t) * 3.8);
            let root = bump(t * 3.);
            let crest = bump((t - 0.39 - 0.105 * (s * 5. + seed).sin()) * 5.4);
            let band = (0.5 + 0.5 * streak).powi(3);
            let detail = if reduced { 0. } else { 0.036 * fibre };
            let lift = 0.085 * wave - 0.18 * valley + 0.105 * band + detail;
            let tone = 0.99 + contrast * lift - 0.19 * root - 0.065 * (1. - tips);
            let shine = gloss * (crest * (0.16 + 0.15 * band) + 0.055 * band);
            let grey = silver * (0.5 + 0.5 * (phase * 1.71 + 0.6 * wave).cos()).powi(6);
            // Follow each lock from its root to the tip. Vary the dye line
            // across fibres and groups, leaving the fitted scalp untouched.
            let frost = if finish == "frost" && kind != "cap" {
                let start = 0.36 + 0.07 * wave + 0.045 * streak + 0.08 * seed.cos();
                let fade = ((t - start) / 0.38).clamp(0., 1.);
                fade * fade * (3. - 2. * fade) * (0.94 - 0.16 * valley)
            } else {
                0.
            };
            for c in 0..3 {
                let blond = [1., 0.82, 0.52][c];
                let base = (dye[c] + frost * (blond - dye[c])) * tone;
                let warm = [1., 0.88, 0.8][c];
                let value = base + (warm - base).max(0.) * shine + (0.83 - base).max(0.) * grey;
                bytes.push((value * 255.).round() as u8);
            }
            bytes.push(255);
        }
    }
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}
