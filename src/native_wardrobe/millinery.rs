//! Crown, rolled brim, band and trimmings in a fitted head frame.
//! Keep the selected hairstyle below the hat, including dangling locks.
use crate::native_character::NativePart;
use bevy::prelude::{Quat, Vec3};
use serde_json::{Value, json};
use std::f32::consts::{PI, TAU};

mod bands;
mod wraps;

struct Design {
    id: &'static str,
    label: &'static str,
    cloth: &'static str,
    band: &'static str,
    fabric: &'static str,
    brim: f32,
    drop: f32,
    height: f32,
}
const fn cut(
    id: &'static str,
    label: &'static str,
    cloth: &'static str,
    band: &'static str,
    fabric: &'static str,
    brim: f32,
    drop: f32,
    height: f32,
) -> Design {
    Design {
        id,
        label,
        cloth,
        band,
        fabric,
        brim,
        drop,
        height,
    }
}
#[rustfmt::skip]
const HATS: &[Design] = &[
    cut("kerchief_wrap", "Orchard kerchief", "#ba3b43", "#fff0c6", "canvas", 0., 0., 1.13),
    cut("rosette_wrap", "Garden rosette", "#27746c", "#ed9c70", "canvas", 0., 0., 1.23),
    cut("twist_wrap", "Crossover wrap", "#68416d", "#d38c55", "rib", 0., 0., 1.36),
    cut("sun_hat", "Harvest straw", "#edc171", "#a94733", "straw", 0.60, 0.18, 1.20),
    cut("cloche", "Jazz cloche", "#236d70", "#163644", "felt", 0.19, 0.22, 1.22),
    cut("newsboy_cap", "Newsboy", "#8c5b39", "#492f28", "tweed", 0.32, 0.06, 1.23),
    cut("flat_cap", "Flat cap", "#616c76", "#313943", "felt", 0.30, 0.08, 1.14),
    cut("boater", "Regatta boater", "#f4ce81", "#204678", "straw", 0.36, 0.01, 1.15),
    cut("bowler", "City bowler", "#493644", "#1b1e29", "felt", 0.20, -0.09, 1.38),
    cut("top_hat", "Opera top hat", "#313946", "#953c49", "felt", 0.24, -0.05, 1.70),
    cut("bucket_hat", "Angler bucket", "#718556", "#304b43", "canvas", 0.30, 0.29, 1.16),
    cut("peaked_cap", "Station cap", "#243b63", "#171e36", "canvas", 0.39, 0.12, 1.20),
    cut("toque", "Pastry chef", "#fff3d9", "#d2b896", "canvas", 0.018, 0., 1.68),
    cut("knit_cap", "Pom beanie", "#b4453f", "#782e37", "rib", 0.02, 0., 1.33),
    cut("alpine_hat", "Alpine felt", "#406751", "#803b35", "felt", 0.31, -0.06, 1.38),
];
#[rustfmt::skip]
const BANDS: &[Design] = &[
    cut("diner_bow", "Soda shop bow", "#c52d43", "#fff2d9", "canvas", 0., 0., 0.),
    cut("pantry_bow", "Pantry ribbon", "#a73d2d", "#f3b970", "canvas", 0., 0., 0.),
    cut("twist_band", "Twisted turban band", "#297377", "#8dd7bc", "rib", 0., 0., 0.),
    cut("pearl_band", "Pearl circlet", "#49365b", "#ffe5bb", "felt", 0., 0., 0.),
];
pub fn is_band(id: &str) -> bool {
    BANDS.iter().any(|d| d.id == id)
}
fn design(id: &str) -> Option<&'static Design> {
    HATS.iter().chain(BANDS).find(|h| h.id == id)
}
pub fn supported(id: &str) -> bool {
    design(id).is_some()
}
pub fn conflicts(id: &str) -> bool {
    matches!(
        id,
        "beret"
            | "cowboy_hat"
            | "gele"
            | "helmet"
            | "goggles"
            | "feather_headband"
            | "bead_headband"
            | "fila_cap"
            | "visor"
    )
}
pub(super) fn register(schema: &mut Value) {
    for d in HATS.iter().chain(BANDS) {
        let options = schema["fields"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|f| f["id"] == "hat")
            .unwrap()["choices"]
            .as_array_mut()
            .unwrap();
        options.push(json!({"id":d.id,"name":d.label}));
        let mut fabrics = vec![d.fabric];
        for f in ["felt", "straw", "tweed", "rib", "canvas", "solid"] {
            if f != d.fabric {
                fabrics.push(f);
            }
        }
        schema["garments"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":d.id,"slot":"hat","label":d.label,
           "color":d.cloth,"color2":d.band,"patterns":fabrics}));
    }
}

struct Frame {
    center: Vec3,
    size: Vec3,
    sides: u32,
}
impl Frame {
    fn new(coords: &[[f32; 3]], body: &NativePart, reduced: bool) -> Self {
        let point = |i: usize| Vec3::from(coords[i]);
        let top = point(881);
        let rise = (top.y - point(6785).y) * 0.57;
        let center = Vec3::new(top.x, top.y - rise, 0.5 * (point(237).z + point(962).z));
        let mut size = Vec3::new(
            (point(7565).x - top.x).abs(),
            rise,
            (point(237).z - center.z).abs(),
        );
        // Reserve space for the skull even on broad faces and asymmetric sculpts.
        let mut ease = 1.0f32;
        for &p in &body.positions {
            let v = (Vec3::from(p) - center) / size;
            if v.y < -0.13 {
                continue;
            }
            let r = v.x.hypot(v.z);
            ease = ease.max(r / (1. - 0.24 * v.y.max(0.).powi(3)));
        }
        size.x *= ease * 1.072;
        size.z *= ease * 1.072;
        Self {
            center,
            size,
            sides: if reduced { 36 } else { 64 },
        }
    }
    fn at(&self, p: Vec3) -> Vec3 {
        self.center + p * self.size
    }
    fn tuck(&self, hair: &mut NativePart, floor: f32, d: &Design) {
        // Coarse curls cross the edge between vertices. Tuck an extra
        // ring below that edge so the whole triangle clears the underside.
        let depth = match d.id {
            "cloche" | "bucket_hat" => 0.33,
            _ => 0.25,
        };
        // Keep the underlying hairline against the skull below a wrap.
        // Applying the loose-lock taper to the scalp exposes a bald strip
        // between the low edge and the bun on broad heads.
        let wrap_cap = matches!(d.id, "kerchief_wrap" | "rosette_wrap" | "twist_wrap")
            && hair.material["studioFibre"] == "cap"
            // The flat top already expands its underlayer into the shaved sides.
            && hair.name != "hair:sculpt_flat_0";
        for v in &mut hair.positions {
            let mut p = (Vec3::from(*v) - self.center) / self.size;
            let t = ((p.y + depth + 0.51) / 0.51).clamp(0., 1.);
            if t == 0. {
                continue;
            }
            let r = p.x.hypot(p.z);
            let envelope =
                0.925 - (if d.id == "alpine_hat" { 0.20 } else { 0.075 }) * p.y.clamp(0., 1.);
            let envelope = if wrap_cap {
                let back = (-p.z / r.max(0.01) * 2.6).clamp(0., 1.);
                let rear = back * back * (3. - 2. * back);
                let release = ((-p.y - 0.20) / 0.19).clamp(0., 1.);
                envelope + rear * (0.060 + 0.13 * release)
            } else {
                envelope
            };
            let scale = 1. - t * t * (3. - 2. * t) * (1. - (envelope / r.max(0.01)).min(1.));
            p.x *= scale;
            p.z *= scale;
            if p.y > 0. {
                p.y = 0.46 * (p.y / 0.46).tanh();
            }
            *v = self.at(p).to_array();
        }
        if hair.material["studioFreeLocks"].is_array() {
            hair.material["studioHatLine"] = json!((self.center.y - floor) * 0.1);
        }
    }
}
fn part(id: &str, index: usize, color: &str) -> NativePart {
    NativePart {
        name: format!("{id}_{index}"),
        positions: vec![],
        indices: vec![],
        refs: vec![],
        ref_weights: vec![],
        uvs: vec![],
        rigid_joint: Some("Head".into()),
        skin_weight_source_topology: None,
        material: json!({"color":color,"roughness":0.74,"doubleSided":true,"alpha":"opaque","studioAccent":true}),
    }
}
fn vertex(m: &mut NativePart, p: Vec3, uv: [f32; 2]) {
    m.positions.push(p.to_array());
    m.uvs.push(uv);
    m.refs.push([881; 3]);
    m.ref_weights.push([1., 0., 0.]);
}
// Rings run from the inside of the brim, around its rolled edge, then
// upwards to the crown. Repeat the UV seam without stretching the weave.
fn loft(m: &mut NativePart, f: &Frame, n: u32, rows: u32, sample: impl Fn(u32, f32) -> Vec3) {
    let start = m.positions.len() as u32;
    for i in 0..rows {
        for j in 0..=n {
            let u = j as f32 / n as f32;
            let a = TAU * (j % n) as f32 / n as f32;
            vertex(m, f.at(sample(i, a)), [u, i as f32 / (rows - 1) as f32]);
            if i > 0 && j > 0 {
                let k = start + i * (n + 1) + j;
                m.indices
                    .extend([k - n - 2, k - n - 1, k, k - n - 2, k, k - 1]);
            }
        }
    }
}
fn polar(a: f32, r: f32, h: f32) -> Vec3 {
    Vec3::new(r * a.sin(), h, r * a.cos())
}
fn bead(m: &mut NativePart, f: &Frame, c: Vec3, scale: Vec3, rotation: Quat) {
    let n = if f.sides < 48 { 8 } else { 12 };
    let start = m.positions.len() as u32;
    loft(m, f, n, 7, |i, a| {
        let v = PI * (i as f32 / 6. - 0.5) * 0.89;
        c + rotation * (polar(a, v.cos(), v.sin()) * scale)
    });
    let end = start + 6 * (n + 1);
    for j in 1..n - 1 {
        m.indices
            .extend([start, start + j + 1, start + j, end, end + j, end + j + 1]);
    }
}
fn brim(d: &Design, a: f32, t: f32) -> Vec3 {
    let front = a.cos().max(0.);
    let peak = matches!(d.id, "flat_cap" | "newsboy_cap" | "peaked_cap");
    let span = if peak {
        0.012 + d.brim * front.powi(3)
    } else {
        d.brim
    };
    let wave = match d.id {
        "sun_hat" => 0.078 * (3. * a + 0.4).sin() + 0.06 * front,
        "top_hat" | "bowler" | "alpine_hat" => 0.16 * a.sin().powi(2) - 0.085 * front,
        "cloche" => 0.09 * a.sin() + 0.06 * front,
        "bucket_hat" => 0.035 * (5. * a).sin() + 0.08 * front,
        _ => 0.,
    };
    let h = if peak {
        -d.drop * front * t
    } else {
        -d.drop * t + wave * t * t
    };
    polar(a, 1. + span * t, h)
}
fn crown(d: &Design, a: f32, t: f32) -> Vec3 {
    let dome = (1. - t.powi(3)).max(0.).sqrt();
    let front = a.cos().max(0.);
    let radius = match d.id {
        "top_hat" => 1. - 0.09 * (PI * t).sin() + 0.055 * t,
        "boater" | "bucket_hat" => 1. - 0.14 * t,
        "peaked_cap" => 1. + 0.18 * t,
        "toque" => 1. + 0.16 * (PI * t).sin() + 0.044 * (20. * a).cos() * t,
        "newsboy_cap" => dome + (PI * t).sin() * (0.22 + 0.04 * (8. * a).cos()),
        "flat_cap" => dome + (PI * t).sin() * 0.10,
        "alpine_hat" => 1. - 0.37 * t,
        "sun_hat" => 1. - 0.25 * t * t,
        "knit_cap" => dome + 0.014 * (24. * a).sin() * t,
        _ => dome,
    };
    let mut p = polar(a, radius, d.height * t);
    match d.id {
        "newsboy_cap" | "flat_cap" => {
            p.z += 0.115 * (PI * t).sin() - 0.18 * t * t;
            p.y -= front * 0.37 * (PI * t).sin();
        }
        "peaked_cap" => {
            p.y += 0.11 * front * t;
            p.z += 0.065 * t;
        }
        "knit_cap" => p.x -= 0.14 * t.powi(3),
        "alpine_hat" => p.y -= 0.18 * front * t,
        _ => {}
    }
    p
}
fn trim(d: &Design, f: &Frame, band: &mut NativePart, pin: &mut NativePart) {
    let angle = match d.id {
        "peaked_cap" => 0.,
        "alpine_hat" => -0.91,
        "cloche" => 0.52,
        _ => 0.53,
    };
    let knot = polar(angle, 1.05, 0.195);
    let side = Quat::from_rotation_y(angle);
    let at = |x, y, z| knot + side * Vec3::new(x, y, z);
    match d.id {
        "sun_hat" | "boater" | "top_hat" => {
            for sign in [-1., 1.] {
                bead(
                    band,
                    f,
                    at(0.15 * sign, 0.05, 0.012),
                    Vec3::new(0.172, 0.153, 0.063),
                    side * Quat::from_rotation_z(0.34 * sign),
                );
                bead(
                    band,
                    f,
                    at(0.080 * sign, -0.070, 0.051),
                    Vec3::new(0.072, 0.115, 0.027),
                    side * Quat::from_rotation_z(0.41 * sign),
                );
            }
            bead(
                pin,
                f,
                at(0., 0., 0.078),
                Vec3::new(0.064, 0.080, 0.044),
                side,
            );
        }
        "cloche" => {
            for j in 0..7 {
                let a = TAU * j as f32 / 7.;
                bead(
                    pin,
                    f,
                    at(0.118 * a.cos(), 0.18 * a.sin() + 0.05, 0.016),
                    Vec3::new(0.120, 0.076, 0.046),
                    side * Quat::from_rotation_z(a),
                );
            }
            bead(
                band,
                f,
                at(0., 0.05, 0.065),
                Vec3::new(0.079, 0.092, 0.06),
                side,
            );
        }
        "flat_cap" | "newsboy_cap" => {
            bead(
                pin,
                f,
                Vec3::new(0., d.height, -0.18),
                Vec3::new(0.075, 0.045, 0.075),
                Quat::IDENTITY,
            );
            for s in [-1., 1.] {
                bead(
                    pin,
                    f,
                    polar(s * 1.17, 1.028, 0.08),
                    Vec3::new(0.037, 0.056, 0.023),
                    Quat::from_rotation_y(s * 1.17),
                );
            }
        }
        "knit_cap" => {
            let p = Vec3::new(-0.14, d.height + 0.085, 0.);
            bead(pin, f, p, Vec3::new(0.185, 0.243, 0.176), Quat::IDENTITY);
            for j in 0..9 {
                bead(
                    pin,
                    f,
                    p + polar(j as f32 * TAU / 9., 0.129, 0.041 * (j as f32 * 2.).sin()),
                    Vec3::new(0.078, 0.118, 0.078),
                    Quat::IDENTITY,
                );
            }
        }
        "alpine_hat" => {
            for j in 0..3 {
                bead(
                    pin,
                    f,
                    at(0.065 * j as f32 - 0.03, 0.25, 0.018),
                    Vec3::new(0.046, 0.35 - 0.048 * j as f32, 0.022),
                    side * Quat::from_rotation_z(0.40 - j as f32 * 0.26),
                );
            }
        }
        "peaked_cap" => {
            // Braided cord swept across the front of the band.
            loft(pin, f, 8, 25, |i, a| {
                let angle = (i as f32 / 24. - 0.5) * 2.38;
                polar(
                    angle,
                    1.086 + 0.018 * a.cos(),
                    0.13 + 0.06 * angle * angle + 0.025 * a.sin(),
                )
            });
            bead(
                pin,
                f,
                at(0., 0.32, 0.062),
                Vec3::new(0.114, 0.141, 0.041),
                side,
            );
            for s in [-1., 1.] {
                bead(
                    pin,
                    f,
                    polar(1.18 * s, 1.075, 0.155),
                    Vec3::new(0.047, 0.06, 0.025),
                    Quat::from_rotation_y(1.18 * s),
                );
            }
        }
        "toque" => {
            for j in 0..12 {
                let a = TAU * j as f32 / 12.;
                bead(
                    pin,
                    f,
                    polar(a, 0.85, d.height * 0.85),
                    Vec3::new(0.27, 0.37, 0.33),
                    Quat::from_rotation_y(a),
                );
            }
        }
        _ => {
            for j in [-1., 1.] {
                bead(
                    pin,
                    f,
                    at(0.059 * j, 0., 0.),
                    Vec3::new(0.043, 0.058, 0.028),
                    side,
                );
            }
        }
    }
}
pub(crate) fn build<'a>(
    coords: &[[f32; 3]],
    body: &NativePart,
    p: &Value,
    hair: impl Iterator<Item = &'a mut NativePart>,
    floor: f32,
) -> Vec<NativePart> {
    let Some(d) = p["hat"].as_str().and_then(design) else {
        return vec![];
    };
    let f = Frame::new(
        coords,
        body,
        p["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios")),
    );

    let style = &p["garmentStyles"][d.id];
    let cloth = style["color"].as_str().unwrap_or(d.cloth);
    let ribbon = style["color2"].as_str().unwrap_or(d.band);
    let mut shell = part(d.id, 0, cloth);
    let mut band = part(d.id, 1, ribbon);
    let mut pin = part(
        d.id,
        2,
        match d.id {
            "cloche" => "#efad65",
            "knit_cap" => "#ffdda3",
            "toque" => cloth,
            "newsboy_cap" | "flat_cap" => ribbon,
            _ => "#dfa954",
        },
    );
    shell.material["studioAccent"] = json!(false);
    shell.material["color2"] = json!(ribbon);
    shell.material["pattern"] = json!(style["pattern"].as_str().unwrap_or(d.fabric));
    if is_band(d.id) {
        bands::fit(
            &f,
            body,
            hair,
            floor,
            d.id,
            [&mut shell, &mut band, &mut pin],
        );
        return vec![shell, band, pin];
    }
    if matches!(d.id, "kerchief_wrap" | "rosette_wrap" | "twist_wrap") {
        wraps::fit(d, &f, body, hair, floor, [&mut shell, &mut band, &mut pin]);
        return vec![shell, band, pin];
    }
    for part in hair {
        f.tuck(part, floor, d);
    }
    // Continuous underside, turned lip and top of the brim.
    loft(&mut shell, &f, f.sides, 9, |i, a| {
        let (t, h) = [
            (0., -0.046),
            (0.54, -0.046),
            (0.97, -0.046),
            (1., -0.033),
            (1.006, -0.015),
            (1., 0.),
            (0.96, 0.009),
            (0.52, 0.009),
            (0., 0.),
        ][i as usize];
        brim(d, a, t) + Vec3::Y * h
    });
    let rows = if f.sides < 48 { 9 } else { 15 };
    loft(&mut shell, &f, f.sides, rows + 3, |i, a| {
        let v = i.min(rows) as f32 / rows as f32;
        let mut pt = crown(d, a, 0.992 * v);
        if i > rows {
            let center = crown(d, 0., 1.);
            let mid = Vec3::new(
                center.x,
                d.height,
                if matches!(d.id, "newsboy_cap" | "flat_cap") {
                    -0.18
                } else {
                    0.
                },
            );
            let t = if i == rows + 1 { 0.078 } else { 0.82 };
            pt = pt.lerp(mid, t);
            pt.y += 0.024;
        }
        pt
    });
    let end = shell.positions.len() as u32 - f.sides - 1;
    let center = shell.positions[end as usize..]
        .iter()
        .take(f.sides as usize)
        .fold(Vec3::ZERO, |sum, &p| sum + Vec3::from(p))
        / f.sides as f32;
    let pole = shell.positions.len() as u32;
    vertex(&mut shell, center, [0.5, 1.]);
    for j in 0..f.sides {
        shell.indices.extend([end + j, end + j + 1, pole]);
    }
    let high = match d.id {
        "knit_cap" => 0.36,
        "peaked_cap" => 0.28,
        "toque" => 0.23,
        "newsboy_cap" | "flat_cap" => 0.12,
        _ => 0.21,
    };
    loft(&mut band, &f, f.sides, 6, |i, a| {
        let (t, r) = [
            (0., -0.012),
            (0.04, 0.018),
            (0.13, 0.026),
            (0.87, 0.026),
            (0.96, 0.018),
            (1., -0.012),
        ][i as usize];
        let mut pt = crown(d, a, high * t);
        if d.id == "flat_cap" || d.id == "newsboy_cap" {
            pt.y = high * t;
        }
        pt + polar(a, r, 0.032)
    });
    if !matches!(d.id, "toque" | "knit_cap" | "newsboy_cap" | "flat_cap") {
        loft(&mut band, &f, f.sides, 5, |i, a| {
            let (t, y) = [
                (0.965, -0.05),
                (1.01, -0.045),
                (1.022, -0.019),
                (1.009, 0.004),
                (0.966, 0.015),
            ][i as usize];
            brim(d, a, t) + Vec3::Y * y
        });
    }
    trim(d, &f, &mut band, &mut pin);
    vec![shell, band, pin]
}
