//! Sculpted collar accessories. The front folds follow the assembled shirt,
//! including its raised panels. No per-frame cloth solver or extra bones.
use super::*;
use std::f32::consts::{PI, TAU};

pub mod trail;

pub const PENDANT: &str = "fine_pendant";
pub const PENDANT_METAL: &str = "#d9a441";
pub const PENDANT_STONE: &str = "#fff0cc";
const STYLES: &[(&str, &str, &str, &str)] = &[
    (PENDANT, "Fine pendant", PENDANT_METAL, PENDANT_STONE),
    ("neck_farm", "Farm kerchief", "#c0332d", "#ffe5af"),
    ("neck_sailor", "Sailor scarf", "#193c75", "#fff1d5"),
    ("neck_bow", "Velvet bow tie", "#741d3f", "#e9af57"),
    ("neck_ribbon", "Ribbon bow", "#228984", "#f5c060"),
    ("neck_bolo", "Turquoise bolo", "#50291e", "#32ccc2"),
    ("neck_cravat", "Silk cravat", "#593472", "#f3ca71"),
];

pub fn supported(id: &str) -> bool {
    STYLES.iter().any(|s| s.0 == id)
}

pub fn selected(params: &Value) -> Option<&str> {
    params["accessories"]
        .as_array()?
        .iter()
        .rev()
        .filter_map(Value::as_str)
        .find(|id| supported(id))
}

pub(super) fn register(schema: &mut Value) {
    let choices = schema["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|f| f["id"] == "accessories")
        .unwrap()["choices"]
        .as_array_mut()
        .unwrap();
    choices.push(json!({"id":trail::ID,"name":"Trail goggles"}));
    // The stock pendant already has a catalogue entry and saved dye ID.
    for &(id, name, _, _) in STYLES {
        if id == PENDANT {
            continue;
        }
        choices.push(json!({"id":id,"name":name}));
    }
    schema["garments"].as_array_mut().unwrap().push(json!({
        "id":trail::ID,"label":"Trail goggles","slot":"acc","patterns":["solid"],
        "color":trail::LEATHER,"color2":trail::BRASS
    }));
    for &(id, label, color, trim) in STYLES {
        if id == PENDANT {
            continue;
        }
        schema["garments"].as_array_mut().unwrap().push(json!({
            "id":id,"label":label,"slot":"acc","patterns":["solid"],"color":color,"color2":trim
        }));
    }
}

// Project only the upper bib of the outfit. Span the shirt opening and
// soften abrupt steps at lapels instead of embossing them into the ribbon.
const W: usize = 25;
const H: usize = 25;
struct Bib {
    center: Vec3,
    unit: f32,
    z: [[f32; W]; H],
    low: bool,
    open_blouse: bool,
    pendant_knot: Option<f32>,
    junior_scarf: bool,
}

impl Bib {
    fn drape(&mut self, part: &NativePart) {
        for tri in part.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| {
                let p = (Vec3::from(part.positions[tri[i] as usize]) - self.center) / self.unit;
                Vec3::new(12. + 10. * p.x, 1. - 10. * p.y, p.z)
            });
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            if hi.y < 0. || lo.y > 24. || lo.x > 24. || hi.x < 0. || hi.z < 0. {
                continue;
            }
            // A raised collar lip can be almost edge-on. Rasterising just
            // the lattice centres misses these narrow triangles entirely.
            for (p, q) in [(a, b), (b, c), (c, a)] {
                let span = (q - p).truncate().length();
                let count = (span * 2.).ceil().clamp(1., 32.) as usize;
                for k in 0..count {
                    let edge = p.lerp(q, k as f32 / count as f32);
                    if (0.0..=24.).contains(&edge.x) && (0.0..=24.).contains(&edge.y) {
                        let sample = &mut self.z[edge.y.round() as usize][edge.x.round() as usize];
                        *sample = sample.max(edge.z);
                    }
                }
            }
            let u = b - a;
            let v = c - a;
            let det = u.truncate().perp_dot(v.truncate());
            if det.abs() < 1e-6 {
                continue;
            }
            for j in lo.y.ceil() as usize..=(hi.y as usize).min(H - 1) {
                for i in lo.x.ceil() as usize..=(hi.x as usize).min(W - 1) {
                    let q = Vec3::new(i as f32, j as f32, 0.) - a;
                    let s = q.truncate().perp_dot(v.truncate()) / det;
                    let t = u.truncate().perp_dot(q.truncate()) / det;
                    if s >= 0. && t >= 0. && s + t <= 1. {
                        self.z[j][i] = self.z[j][i].max(a.z + u.z * s + v.z * t);
                    }
                }
            }
        }
    }
    fn smooth(&mut self) {
        for _ in 0..3 {
            let old = self.z;
            for j in 0..H {
                for i in 0..W {
                    let l = old[j][i.saturating_sub(1)];
                    let r = old[j][(i + 1).min(W - 1)];
                    let a = old[j.saturating_sub(1)][i];
                    let b = old[(j + 1).min(H - 1)][i];
                    self.z[j][i] = old[j][i]
                        .max((l + r + a + b) * 0.25)
                        .max(l.max(r) - 0.055)
                        .max(a.max(b) - 0.14);
                }
            }
        }
    }
    fn point(&self, p: Vec3) -> [f32; 3] {
        let u = (12. + 10. * p.x).clamp(0., 23.999);
        let v = (1. - 10. * p.y).clamp(0., 23.999);
        let i = u as usize;
        let j = v as usize;
        let row = |k: usize| self.z[k][i] + (self.z[k][i + 1] - self.z[k][i]) * u.fract();
        let depth = row(j) + (row(j + 1) - row(j)) * v.fract();
        // Leave clearance for the shoulder lifting under the outer folds
        // while the central knot stays tied to the sternum.
        // A thin chain needs much less room than a folded scarf.
        let shoulder = (p.x.abs() / 0.7).min(1.);
        let lift = if let Some(knot) = self.pendant_knot {
            // Longer chains cross the moving shoulder below the collar.
            // Reserve clearance there without raising the central stone.
            let drape = ((-knot - 0.30) / 0.55).clamp(0., 1.);
            0.057 * shoulder - 0.103 + 0.19 * drape * shoulder.powi(2)
                + if self.open_blouse { 0.075 } else { 0. }
        } else {
            0.137 * shoulder
        };
        (self.center + (p + Vec3::Z * (depth + 0.085 + lift)) * self.unit).to_array()
    }

    // A sequence of elliptical cross sections. Each centre and half-width
    // vector is in the pattern plane. The last two values give thickness
    // and the depth of the longitudinal pleat.
    fn fold(
        &self,
        part: &mut NativePart,
        n: usize,
        pattern: impl Fn(f32) -> (Vec3, Vec3, f32, f32),
    ) {
        let steps = if self.low { (n / 2).max(4) } else { n };
        let sides = if self.low { 8 } else { 16 };
        let start = part.positions.len() as u32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (center, width, thickness, pleat) = pattern(t);
            for k in 0..sides {
                let (s, c) = (TAU * k as f32 / sides as f32).sin_cos();
                let p = center + width * c + Vec3::Z * (s * thickness + pleat * (TAU * c).cos());
                part.positions.push(self.point(p));
                part.uvs.push([t, k as f32 / sides as f32]);
                if i > 0 {
                    let a = start + (i - 1) as u32 * sides + k;
                    let b = start + (i - 1) as u32 * sides + (k + 1) % sides;
                    part.indices
                        .extend([a, b, a + sides, b, b + sides, a + sides]);
                }
            }
        }
        let end = start + steps as u32 * sides;
        for k in 1..sides - 1 {
            part.indices
                .extend([start, start + k + 1, start + k, end, end + k, end + k + 1]);
        }
    }
    fn nape(&self, body: &NativePart) -> (f32, f32, f32) {
        let local = |p: Vec3| (p - self.center) / self.unit;
        let mut width = 0.55f32;
        let mut back = -0.48f32;
        for tri in body.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| local(Vec3::from(body.positions[tri[k] as usize])));
            for (a, b) in [(a, b), (b, c), (c, a)] {
                if (a.y < 0.38) != (b.y < 0.38) {
                    let cut = a.lerp(b, (0.38 - a.y) / (b.y - a.y));
                    width = width.max(cut.x.abs());
                    back = back.min(cut.z);
                }
            }
        }
        // On a short, broad nape, lift the rear arc to clear the
        // trapezius. A longer neck lets the band settle toward the shirt.
        let rise = ((-back - 0.60) / 0.48).clamp(0., 1.);
        let seat = 0.355 + 0.175 * rise;
        (width.clamp(0.55, 1.), back.max(-1.65), seat)
    }

    // Follow both sides of the shirt up to a measured section through
    // the neck, then sweep round the nape. Keep the seam under the knot.
    fn wrap(
        &self,
        body: &NativePart,
        main: &mut NativePart,
        trim: &mut NativePart,
        knot: f32,
        cord_radius: Option<f32>,
    ) {
        let local = |p: Vec3| (p - self.center) / self.unit;
        let (width, back, seat) = self.nape(body);
        let seat = if self.open_blouse { seat + 0.09 } else { seat };
        // A raised hand passes close to the chain beside the nape in Look Around.
        let margin = if self.junior_scarf { 0.28 } else if self.pendant_knot.is_some() { 0.23 } else { 0.19 };
        let width = width + margin;
        let rear = back - if self.open_blouse { 0.31 } else { 0.21 };
        let middle = 0.5 * (rear + 0.94);
        let pos = |t: f32| {
            let side = t.signum();
            let a = t.abs();
            let front = |q: f32| {
                let p = if self.pendant_knot.is_some() {
                    // Roll smoothly from the sides of the neck onto the chest.
                    let (sn, cs) = (q * PI * 0.5).sin_cos();
                    let x = if knot < -0.5 { 0.55 * q + 0.45 * sn } else { sn };
                    Vec3::new(side * 0.73 * x, knot + (-0.12 - knot) * (1. - cs), 0.084)
                } else {
                    Vec3::new(side * q * 0.83, knot + (-0.18 - knot) * q.powf(1.3), 0.084)
                };
                local(Vec3::from(self.point(p)))
            };
            if a <= 1. {
                return front(a);
            }
            if a < 2. {
                let k = a - 1.;
                let start = front(1.);
                let p = start + Vec3::new(side * 0.12, 0.23, -0.23);
                let q = Vec3::new(side * width, seat, start.z * 0.69);
                let end = Vec3::new(side * width, seat, middle);
                return start * (1. - k).powi(3)
                    + 3. * p * k * (1. - k).powi(2)
                    + 3. * q * k * k * (1. - k)
                    + end * k.powi(3);
            }
            let (sin, cos) = ((a - 2.) * PI * 0.5).sin_cos();
            Vec3::new(side * width * cos, seat, middle + (rear - middle) * sin)
        };
        let steps = if self.low { 8 } else { 14 };
        let sides = if self.low { 8 } else { 12 };
        for is_trim in [false, true] {
            if cord_radius.is_some() && is_trim {
                continue;
            }
            let sides = if is_trim { 4 } else { sides };
            let panel = if is_trim { &mut *trim } else { &mut *main };
            let start = panel.positions.len() as u32;
            let rings = steps * 6;
            for i in 0..rings {
                let t = i as f32 / steps as f32 - 3.;
                let pt = pos(t);
                let dir = (pos(t + 0.01) - pos(t - 0.01)).normalize_or_zero();
                let normal = dir.cross(Vec3::Y).normalize_or_zero();
                let vertical = normal.cross(dir);
                // Fold the sides flat between a Junior's jaw and shoulders.
                // Keep the full scarf width across the chest and at the knot.
                let fold = if self.junior_scarf { ((t.abs() - 1.) * 2.).clamp(0., 1.) } else { 0. };
                let half = if let Some(radius) = cord_radius {
                    radius
                } else {
                    0.115 - 0.089 * fold + 0.063 * (1.3 - t.abs()).clamp(0., 1.)
                };
                for k in 0..sides {
                    let (sn, cs) = (TAU * k as f32 / sides as f32).sin_cos();
                    let (v, z) = if is_trim {
                        (-0.71 + 0.086 * cs, 0.043 + 0.012 * sn)
                    } else if let Some(radius) = cord_radius {
                        (cs, (radius + 0.001) * sn)
                    } else {
                        (cs, 0.062 * sn + 0.012 * (TAU * cs).cos())
                    };
                    let z = z * (1. - 0.52 * fold);
                    let mut p = pt + vertical * (v * half) + normal * z;
                    // Fit both edges of the broad V against the shirt, then
                    // blend back to the free loop where it leaves the shoulder.
                    if t.abs() < 1.3 {
                        let offset = Vec3::new(p.x, p.y, 0.092 + z);
                        let fitted = local(Vec3::from(self.point(offset)));
                        let follow = ((1.3 - t.abs()) / 0.31).clamp(0., 1.);
                        p.z += follow * (fitted.z - p.z);
                    }
                    panel
                        .positions
                        .push((self.center + p * self.unit).to_array());
                    panel
                        .uvs
                        .push([i as f32 / rings as f32, k as f32 / sides as f32]);
                    let a = start + i * sides;
                    let b = start + ((i + 1) % rings) * sides;
                    let j = (k + 1) % sides;
                    panel
                        .indices
                        .extend([a + k, a + j, b + k, a + j, b + j, b + k]);
                }
            }
        }
    }

    // The chain follows the outfit, but the stone and its raised metal
    // setting share one tangent plane so a lapel cannot distort the cut.
    fn pendant(&self, body: &NativePart, metal: &mut NativePart, stone: &mut NativePart, knot: f32) {
        self.wrap(body, metal, stone, knot, Some(0.018));
        metal.material["metalness"] = json!(0.63);
        metal.material["roughness"] = json!(0.29);
        stone.material["roughness"] = json!(0.21);
        self.bead(metal, Vec3::new(0., knot - 0.039, 0.111), Vec3::new(0.042, 0.068, 0.039));

        // Measure the slope at the bail and the lower edge. Using only the
        // midpoint depth would leave a gap above the gem on sloping shirts.
        let top = Vec3::from(self.point(Vec3::new(0., knot - 0.052, 0.111)));
        let base = Vec3::from(self.point(Vec3::new(0., knot - 0.378, 0.111)));
        let sides = if self.low { 8 } else { 14 };
        // Each ring specifies the fraction of the pear outline and its
        // depth. The gold rim closes behind the inset stone.
        for (part, rings) in [
            (metal, &[(0.01, -0.045), (0.88, -0.034), (1., 0.), (0.94, 0.045), (0.72, 0.045), (0.01, 0.)][..]),
            (stone, &[(0.74, 0.031), (0.74, 0.052), (0.48, 0.09), (0.01, 0.11)][..]),
        ] {
            let start = part.positions.len() as u32;
            for (i, &(scale, z)) in rings.iter().enumerate() {
                for j in 0..sides {
                    let (sn, cs) = (TAU * j as f32 / sides as f32).sin_cos();
                    let x = 0.119 * scale * sn * (1. - 0.38 * cs);
                    let y = 0.163 * scale * cs;
                    let seat = base.lerp(top, 0.5 + y / 0.326);
                    part.positions.push((seat + self.unit * Vec3::new(x, 0., z)).to_array());
                    part.uvs.push([0.5 + x, 0.5 + y]);
                    if i > 0 {
                        let row = start + (i as u32 - 1) * sides;
                        let a = row + j;
                        let b = row + (j + 1) % sides;
                        part.indices.extend([a, a + sides, b, b, a + sides, b + sides]);
                    }
                }
            }
            let end = start + (rings.len() as u32 - 1) * sides;
            for k in 1..sides - 1 {
                part.indices.extend([start, start + k, start + k + 1, end, end + k + 1, end + k]);
            }
        }
    }

    fn bead(&self, m: &mut NativePart, p: Vec3, r: Vec3) {
        self.fold(m, 10, |t| {
            let (s, c) = (PI * t).sin_cos();
            (
                p + Vec3::Y * (c * r.y),
                Vec3::X * r.x * s.max(0.006),
                r.z * s.max(0.006),
                0.,
            )
        });
    }
}

fn panel(name: String, dye: &str, trim: bool) -> NativePart {
    NativePart {
        name,
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: Some("Spine2".into()),
        skin_weight_source_topology: None,
        material: json!({"color":dye,"roughness":if trim{0.36}else{0.67},"alpha":"opaque","doubleSided":true}),
    }
}

pub(crate) fn build<'a>(
    meta: &Value,
    coords: &[[f32; 3]],
    body: &NativePart,
    parts: impl Iterator<Item = &'a NativePart>,
    recipe: &crate::ara::AraRecipe,
) -> Result<Vec<NativePart>, String> {
    let params = &recipe.params;
    let collar = selected(params).and_then(|id| STYLES.iter().copied().find(|s| s.0 == id));
    let trail = strings(params, "accessories").any(|id| id == trail::ID);
    if collar.is_none() && !trail {
        return Ok(vec![]);
    }
    let id = collar.map_or(trail::ID, |c| c.0);
    let center = joint(meta, coords, "neck01____head").ok_or("Missing collar landmark")?;
    let head = joint(meta, coords, "head____head").ok_or("Missing head landmark")?;
    let unit = (head.distance(center) / 1.5).clamp(0.62, 1.3);
    let style = &params["garmentStyles"][id];
    let mut bib = Bib {
        center,
        unit,
        z: [[0.; W]; H],
        junior_scarf: id == "neck_farm" && crate::native_growth::active_profile(recipe) == Some("junior"),
        open_blouse: false,
        pendant_knot: (id == PENDANT).then(|| match style["length"].as_str() {
            Some("short") => -0.30,
            Some("long") => -1.34,
            _ => -0.85,
        }),
        low: params["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios")),
    };
    bib.drape(body);
    for p in parts {
        bib.open_blouse |= id == PENDANT && p.material["openNeckline"] == true;
        bib.drape(p);
    }
    bib.smooth();
    let mut result = if let Some((id, _, base, accent)) = collar {
        collar_parts(&bib, body, id, style, base, accent)?
    } else {
        Vec::new()
    };
    if trail {
        for layer in &result {
            bib.drape(layer);
        }
        bib.pendant_knot = None;
        bib.smooth();
        result.extend(trail::build(&bib, body, !result.is_empty(), &params["garmentStyles"][trail::ID]));
    }
    Ok(result)
}

fn collar_parts(bib: &Bib, body: &NativePart, id: &str, style: &Value, base: &str, accent: &str) -> Result<Vec<NativePart>, String> {
    let mut main = panel(
        format!("{id}_0"),
        style["color"].as_str().unwrap_or(base),
        false,
    );
    let mut trim = panel(
        format!("{id}_1"),
        style["color2"].as_str().unwrap_or(accent),
        true,
    );
    if let Some(knot) = bib.pendant_knot {
        bib.pendant(body, &mut main, &mut trim, knot);
        return Ok(vec![main, trim]);
    }
    let bow = matches!(id, "neck_bow" | "neck_ribbon");
    let bolo = id == "neck_bolo";
    let knot = if bow {
        -0.52
    } else if bolo {
        -0.83
    } else {
        -0.63
    };
    if !bow {
        bib.wrap(body, &mut main, &mut trim, knot, bolo.then_some(0.029));
    }
    for side in [-1., 1.] {
        if bow {
            let ribbon = id == "neck_ribbon";
            bib.fold(&mut main, 16, |t| {
                let bulge = (PI * t).sin();
                let x = 0.055 + if ribbon { 0.74 * t } else { 0.62 * t };
                let w = 0.095 + 0.21 * t + 0.056 * bulge;
                (
                    Vec3::new(side * x, knot + 0.055 * t, 0.14 + 0.062 * bulge),
                    Vec3::Y * side * w,
                    0.055 + 0.048 * bulge,
                    0.034 * bulge,
                )
            });
            bib.fold(&mut trim, 8, |t| {
                let x = if ribbon { 0.79 } else { 0.67 };
                (
                    Vec3::new(side * x, knot + 0.055 + (2. * t - 1.) * 0.3, 0.14),
                    -Vec3::X * 0.018,
                    0.065,
                    0.,
                )
            });
            if !ribbon {
                continue;
            }
        }
        if id == "neck_cravat" {
            continue;
        }
        let length = match id {
            "neck_ribbon" => 1.05,
            "neck_sailor" => 1.29,
            "neck_bolo" => 0.96,
            _ => {
                if side < 0. {
                    0.96
                } else {
                    0.72
                }
            }
        };
        let tail = |t: f32| {
            let spread = match id {
                "neck_sailor" => 0.18,
                "neck_bolo" => 0.19,
                "neck_ribbon" => 0.43,
                _ => 0.54,
            };
            let x = side * (0.055 + spread * t + 0.052 * (PI * t).sin());
            let w = if bolo {
                0.024
            } else {
                0.105 + 0.077 * (t * PI * 0.72).sin()
            };
            let tip = if id == "neck_farm" {
                (1. - t.powi(4)).max(0.02)
            } else {
                1.
            };
            (
                Vec3::new(x, knot - length * t, 0.105 + 0.035 * (TAU * t).sin()),
                Vec3::new(w, side * w * 0.29, 0.) * tip,
                if bolo { 0.024 } else { 0.043 * tip },
                if bolo { 0. } else { 0.027 * tip },
            )
        };
        bib.fold(&mut main, 20, tail);
        if bolo {
            let (p, _, _, _) = tail(1.);
            bib.bead(&mut trim, p, Vec3::new(0.044, 0.088, 0.045));
        } else {
            for start in [0.73, 0.82] {
                bib.fold(&mut trim, 4, |t| {
                    let (p, w, h, f) = tail(start + 0.038 * t);
                    (p, w * 1.025, h + 0.014, f)
                });
            }
        }
    }
    if id == "neck_cravat" {
        for side in [-1., 1.] {
            bib.fold(&mut main, 20, |t| {
                let w = 0.17 + 0.15 * (PI * t * 0.85).sin();
                (
                    Vec3::new(
                        side * (0.15 - 0.29 * t),
                        knot - 1.09 * t,
                        0.108 + 0.053 * side,
                    ),
                    Vec3::new(w, -side * w * 0.55, 0.),
                    0.067,
                    0.032,
                )
            });
        }
        bib.bead(
            &mut trim,
            Vec3::new(0., knot - 0.42, 0.315),
            Vec3::new(0.095, 0.085, 0.055),
        );
    }
    let anchor = Vec3::new(0., knot, 0.22);
    bib.bead(&mut main, anchor, Vec3::new(0.204, 0.191, 0.151));
    if bolo {
        bib.bead(
            &mut trim,
            anchor + Vec3::Z * 0.094,
            Vec3::new(0.156, 0.169, 0.105),
        );
    } else {
        bib.fold(&mut trim, 10, |t| {
            let (s, c) = (PI * t).sin_cos();
            (
                anchor + Vec3::Y * c * 0.197,
                Vec3::X * s.max(0.01) * 0.068,
                s.max(0.01) * 0.163,
                0.,
            )
        });
    }
    Ok(vec![main, trim])
}
