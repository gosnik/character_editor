//! Sleeveless cloth, braces and bibs projected on the fitted shirt. Both
//! faces use the same skin anchors as the corresponding shirt triangles.
mod quilt;
mod uniforms;
use super::*;
use crate::native_wardrobe::trades::Design;

const SIDE: u32 = 320;
const H: u32 = 384;
const HALF: f32 = 2.08;
const HIGH: f32 = 6.28;
const RANGE: f32 = 5.45;

pub(super) fn layer(
    c: &Design,
    neutral: &[[f32; 3]],
    cloth: &NativePart,
    style: &Value,
) -> Option<NativePart> {
    if neutral.len() != cloth.positions.len() {
        return None;
    }
    let mut out = NativePart {
        name: format!("tailoring:{}", c.id),
        positions: vec![],
        indices: vec![],
        uvs: vec![],
        refs: vec![],
        ref_weights: vec![],
        rigid_joint: None,
        skin_weight_source_topology: None,
        material: json!({"pattern":"studio_panel","studioPanel":c.id,
          "color":cloth.material["outerDye"],"fabric":cloth.material["outerFabric"],
          "trimColor":style["trimColor"].as_str().unwrap_or(c.trim),
          "contrast":style["finish"]=="contrast","plain":style["finish"].as_str().unwrap_or("plain")=="plain",
          "alpha":"mask","doubleSided":true,"roughness":0.82}),
    };
    // Two islands, including duplicate UVs on the shoulder and side seams.
    // Project from neutral space to keep the stitch spacing stable in motion.
    let mut mapped = vec![[u32::MAX; 2]; neutral.len()];

    // The decorated cut also covers the plain variant. Cache the larger
    // footprint even when a player first tries the plain finish.
    let mut decorated = out.material.clone();
    decorated["plain"] = json!(false);
    let rows = coverage(c.id, &decorated);
    // Establish a straight run between the fitted shoulder and waistband.
    // The neutral chest can widen unevenly across a single row of webbing.
    let webbing = matches!(c.id, "y_braces" | "wayfinder_vest").then(|| {
        [1.8_f32, 5.1].map(|height| {
            let (mut fitted, mut original) = (0., 0.);
            for (&[x, y, z], p) in neutral.iter().zip(&cloth.positions) {
                if (y - height).abs() < 0.36 && z > 0.26 && (0.6..1.3).contains(&x.abs()) {
                    fitted += p[0].abs();
                    original += x.abs();
                }
            }
            if original > 0. { (fitted / original).clamp(0.6, 1.8) } else { 1. }
        })
    });
    let rolled = c.shirt_block(style) == "prison_top";
    for tri in cloth.indices.chunks_exact(3) {
        let idx = [tri[0], tri[1], tri[2]].map(|k| k as usize);
        let back = usize::from(idx.iter().map(|&i| neutral[i][2]).sum::<f32>() < 0.78);
        let uv = idx.map(|i| {
            let [mut x, y, _] = neutral[i];
            if back == 0 && let Some([waist, shoulder]) = webbing {
                let scale = waist + (shoulder - waist) * ((y - 1.8) / 3.3).clamp(0., 1.);
                let mix = ((5.7 - y) / 0.45).clamp(0., 1.);
                x += mix * (cloth.positions[i][0] / scale - x);
            }
            let u = (0.5 + 0.5 * x / HALF).clamp(0.003, 0.997);
            [
                (u + back as f32) * 0.5,
                ((HIGH - y) / RANGE).clamp(0.003, 0.997),
            ]
        });
        if !touches_art(rows, uv) {
            continue;
        }
        for (i, texcoord) in idx.into_iter().zip(uv) {
            if mapped[i][back] == u32::MAX {
                let [x, y, z] = neutral[i];
                let mut p = cloth.positions[i];
                // Move out around the sides and over the shoulder, not
                // just forward. Both UV islands share an identical rim.
                let dz = (z - 0.26) * 1.5;
                let len = x.hypot(dz).max(0.15);
                let lift = ((y - 5.35) * 2.6).clamp(0., 1.);
                // Lift quilted fronts in depth across fitted chest folds.
                // A sideways shift here cuts through the underlying shirt.
                // Resume radial displacement at the side seams.
                let (gap, lateral) = if c.id.ends_with("_puffer_vest") {
                    (quilt::loft(c, x, y, rolled), ((x.abs() - 0.8) * 2.).clamp(0., 1.))
                } else if c.id == "workshop_vest" {
                    // Compress the waist rib under the open coat as the
                    // hips turn. Keep the full fitting allowance on the coat.
                    (0.022 + 0.024 * ((y - 2.45) / 1.1).clamp(0., 1.), 1.)
                } else {
                    (c.thickness(), 1.)
                };
                let mut offset = [
                    gap * lateral * x / len * (1. - lift),
                    gap * lift,
                    gap * dz / len * (1. - lift),
                ];
                if c.id.ends_with("_puffer_vest") {
                    // Let the padded yoke ride over the clavicle when the
                    // arm swings forward. Keep both UV islands together.
                    // At the nape the garment still faces backwards. A vertical
                    // lift here would pull it into the collar during a wave.
                    let across = ((x.abs() - 0.28) / 0.31).clamp(0., 1.);
                    let shoulder = ((y - 4.47) / 0.67).clamp(0., 1.) * across;
                    let raised = [0.06 * (x * 3.).clamp(-1., 1.), 0.09, 0.];
                    for k in 0..3 {
                        offset[k] += shoulder * (raised[k] - offset[k]);
                    }
                }
                for k in 0..3 {
                    p[k] += offset[k];
                }
                mapped[i][back] = out.positions.len() as u32;
                out.positions.push(p);
                out.refs.push(cloth.refs[i]);
                out.ref_weights.push(cloth.ref_weights[i]);
                out.uvs.push(texcoord);
            }
            out.indices.push(mapped[i][back]);
        }
    }
    (!out.indices.is_empty()).then_some(out)
}

impl Finish<'_> {
    pub(super) fn trade_image(&self, c: &Design, m: &Value) -> Image {
        let width = SIDE * 2;
        let mut data = vec![0u8; (width * H * 4) as usize];
        let plain = m["plain"] == true;
        let fabric = m["fabric"].as_str().unwrap_or("solid");
        for j in 1..H - 1 {
            let y = HIGH - (j as f32 + 0.5) * RANGE / H as f32;
            for i in 1..width - 1 {
                let x = ((i % SIDE) as f32 + 0.5) * 2. * HALF / SIDE as f32 - HALF;
                let back = i >= SIDE;
                let Some(color) = self.trade(c.id, x, y, back, plain) else {
                    continue;
                };
                let weave = match fabric {
                    "denim" => 0.96 + 0.054 * ((i + j * 2) as f32 * 1.45).sin(),
                    "linen" => 0.98 + 0.04 * (x * 95.).cos() + 0.036 * (y * 77.).cos(),
                    "suiting" => 0.96 + 0.045 * ((x + y) * 88.).sin(),
                    "pinstripe" | "striped" => {
                        if (x * 23.).cos() > 0.943 {
                            1.34
                        } else {
                            0.94
                        }
                    }
                    "rib" => 0.94 + 0.095 * (x * 47.).cos(),
                    "knit" => 0.95 + 0.086 * (y * 78. + (x * 53.).cos() * 1.65).cos(),
                    "workwear" => 0.98 + 0.065 * ((x - y) * 95.).sin(),
                    _ => 1.,
                };
                let at = ((j * width + i) * 4) as usize;
                for k in 0..3 {
                    data[at + k] = (color[k] * weave * 255.).round() as u8;
                }
                data[at + 3] = 255;
            }
        }
        Image::new(
            Extent3d {
                width,
                height: H,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        )
    }

    // The two leather bands share the fitted waistcoat panel. Work in
    // strap coordinates so the buckle, holes and stitching follow its bias.
    fn wayfinder(&self, x: f32, y: f32, back: bool, plain: bool) -> Option<Tint> {
        let a = x.abs();
        let hem = 1.46 + if back { 0. } else { 0.20 * (a - 0.62).abs() };
        let arm = 1.76 - 0.56 * ((y - 3.47) / 0.94).clamp(0., 1.) + 0.09 * (y - 4.75).powi(2);
        let opening = if back { y - 5.36 - 0.75 * a * a } else {
            (0.235 + 0.39 * (y - 4.).max(0.) - a) * 1.7
        };
        if y < hem || a > arm { return None; }
        let brass = [0.96, 0.75, 0.41];
        if !plain {
            // The diagonal running up to the left shoulder passes over
            // the other one. The keeper covers the crossing on the back.
            for side in [1., -1.] {
                let h = y - 3.43;
                let across = (side * x - 0.54 * h) * 0.88;
                let along = (0.54 * side * x + h) * 0.88;
                let d = across.abs();
                if !back && side > 0. {
                    let buckle = d.max((along - 1.17).abs() * 0.82);
                    if (0.151..0.226).contains(&buckle) || (d < 0.16 && (along - 1.17).abs() < 0.026) {
                        return Some(shade(brass, if buckle > 0.20 { 0.72 } else { 1.16 }));
                    }
                }
                if d > 0.168 { continue; }
                if back && a + h.abs() < 0.35 {
                    return Some(if a + h.abs() > 0.29 { brass } else { shade(self.trim, 0.7) });
                }
                if let Some(stud) = button(across, along + 1.62, 0.064, brass) {
                    return Some(stud);
                }
                if !back && side < 0. && d < 0.036 && (0.45..1.67).contains(&along)
                    && (along * 28.).cos() > 0.66 {
                    return Some(shade(self.trim, 0.36));
                }
                if (d - 0.118).abs() < 0.014 && (along * 52.).cos() > -0.22 {
                    return Some(shade(brass, 0.91));
                }
                return Some(shade(self.trim, if d > 0.14 { 0.52 } else { 1.12 - across * side }));
            }
        }
        if opening > 0. { return None; }
        let edge = (y - hem).min(arm - a).min(-opening);
        if plain { return Some(self.base); }
        if !back {
            if let Some(stud) = button(a - 0.41, y - 2.08, 0.068, brass) {
                return Some(stud);
            }
            if (a - 0.68).abs() < 0.27 && (y - 2.61 - 0.22 * a).abs() < 0.065 {
                return Some(shade(self.base, 0.55));
            }
        }
        Some(if edge < 0.045 { self.edge } else if edge < 0.07 { shade(self.base, 1.43) } else { self.base })
    }

    fn trade(&self, id: &str, x: f32, y: f32, back: bool, plain: bool) -> Option<Tint> {
        let a = x.abs();
        let t = self.trim;
        let edge = self.edge;
        let dark = shade(self.base, 0.51);
        let stitch = |d: f32| (d * 52.).cos() > -0.26;
        let hardware = |dx: f32, dy: f32, size: f32| button(dx, dy, size, t);
        let braces = id.ends_with("_braces");
        let bib = id.ends_with("_bib");
        let centre = 0.94 + 0.055 * (y - 4.);
        if y > 5.86 || a > 1.85 {
            return None;
        }
        if id == "wayfinder_vest" { return self.wayfinder(x, y, back, plain); }
        if id.ends_with("_puffer_vest") {
            return self.quilt(x, y, back, plain);
        }
        if id.ends_with("_apron") {
            return self.apron(x, y, back, plain);
        }
        if id.ends_with("_shirt") || id.ends_with("_jacket") {
            return self.uniform(x, y, back, plain);
        }
        if braces || bib {
            let cross = id == "cross_braces" || id == "paint_bib";
            let strap = if back && cross {
                ((y - 3.72) * 0.49).abs()
            } else if back {
                ((y - 3.65) * 0.52).max(0.)
            } else {
                centre
            };
            // Join at the shoulder even on the narrow webbing.
            let strap = strap + (centre - strap) * ((y - 4.65) / 0.62).clamp(0., 1.);
            let width = match id {
                "y_braces" => 0.158,
                "cross_braces" => 0.104,
                "beach_bib" => 0.142,
                _ => 0.181,
            };
            let d = (a - strap).abs();
            if id == "y_braces" && !back {
                // The fork reaches the hem on the rolled shirt block.
                // Preserve the same tab silhouette in the plain finish.
                if !plain && a < 0.09 && (1.44..5.05).contains(&y) {
                    return hardware(x, (y - 0.21).rem_euclid(0.62) - 0.31, 0.067);
                }
                if y < 1.71 {
                    let spread = (1.71 - y).min(0.55) * 0.26;
                    let tab = (d - spread).abs();
                    if !plain && let Some(stud) = hardware(tab, y - 1.18, 0.068) {
                        return Some(stud);
                    }
                    if tab > 0.082 {
                        return None;
                    }
                    return Some(if plain { self.base } else {
                        shade(t, if tab > 0.063 { 0.27 } else { 0.48 })
                    });
                }
                if !plain && (y - 1.74).abs() < 0.043 && d < width + 0.02 {
                    return Some(t);
                }
            }
            if !back && bib && y < 4.43 {
                let bound = if y < 2.42 {
                    1.85
                } else {
                    1.01 - 0.055 * (y - 2.42)
                };
                if !plain && let Some(col) = hardware(a - 0.77, y - 4.23, 0.091) {
                    return Some(col);
                }
                if a < bound {
                    if !plain {
                        if y > 4.31 || (a - bound).abs() < 0.054 || (y - 2.31).abs() < 0.08 {
                            return Some(edge);
                        }
                        if (y - 4.25).abs() < 0.016 && stitch(x) {
                            return Some(t);
                        }
                        if id == "garden_bib" {
                            let stem = (x + 0.03 * (y * 7.).cos()).abs();
                            let r = x.hypot(y - 3.71);
                            if r < 0.102 {
                                return Some(dark);
                            }
                            if r < 0.241 + 0.073 * ((y - 3.71).atan2(x) * 6.).cos()
                                || (stem < 0.022 && (3.14..3.52).contains(&y))
                            {
                                return Some(t);
                            }
                            if let Some(col) = self.pocket(x, y - 3.16, 0.61, 0.59, false) {
                                return Some(col);
                            }
                        } else {
                            if id == "paint_bib"
                                && (x - 0.22).abs() < 0.046
                                && (3.3..4.17).contains(&y)
                            {
                                return Some(t);
                            }
                            let split = if id == "rail_bib" { 0.34 } else { 0. };
                            if let Some(col) = self.pocket(
                                if split > 0. { a - split } else { x },
                                y - 3.91,
                                if split > 0. { 0.32 } else { 0.61 },
                                0.99,
                                id == "beach_bib",
                            ) {
                                return Some(col);
                            }
                        }
                    }
                    return Some(self.base);
                }
            }
            if back && bib && y < 3.2 - 0.81 * a {
                return Some(self.base);
            }
            if back && !cross && (y - 3.65).abs() + a < 0.36 && !plain {
                return Some(edge);
            }
            if !back
                && !plain
                && (y - 4.61).abs() < 0.15
                && d < width + 0.047
                && (d > width - 0.022 || (y - 4.61).abs() > 0.106)
            {
                return Some(t);
            }
            if !back
                && braces
                && !plain
                && let Some(col) = hardware(a - centre, y - 1.99, 0.091)
            {
                return Some(col);
            }
            if d < width {
                if !plain
                    && ((d - width + 0.031).abs() < 0.015 && stitch(y)
                        || (id == "cross_braces" && d < 0.019))
                {
                    return Some(t);
                }
                return Some(if d > width - 0.02 { dark } else { self.base });
            }
            return None;
        }
        // Waistcoat arm scye, neck opening and two pointed leading edges.
        let supper = id == "supper_vest";
        let argyle = id == "golf_vest";
        let workshop = id == "workshop_vest";
        let cable = id == "cable_vest";
        let knit = cable || id == "fairisle_vest" || argyle || workshop;
        let work = id == "ranger_vest";
        let double = id == "banker_vest";
        let watch = id == "watch_vest";
        let porter = id == "porter_vest";
        let arm = 1.75 - 0.54 * ((y - 3.49) / 0.86).clamp(0., 1.) + 0.07 * (y - 4.7).powi(2);
        let neck = if back {
            y - 5.35 - 0.74 * a * a
        } else {
            y - (if supper {
                3.48
            } else if cable {
                4.04
            } else if workshop {
                4.49
            } else if argyle {
                4.32
            } else if double {
                3.44
            } else if work {
                3.96
            } else if watch {
                // The shopkeeper's collar sits high enough to frame the
                // knot, rather than opening down to the shirt waist.
                4.24
            } else if porter {
                // A shallower railway waistcoat V reads as a proper collar
                // over the blue work shirt, without borrowing a necktie.
                4.16
            } else {
                3.8
            }) - a * if work { 2.41 } else { 1.98 }
        };
        let hem = if supper {
            0.92 + 0.15 * a.powi(2)
                + if back {
                    0.
                } else {
                    0.28 * (1. - a * 2.8).max(0.)
                }
        } else if workshop || cable {
            1.14
        } else if argyle {
            1.21
        } else if watch || porter {
            // Carry the fronts over the trouser waist.  The generic pointed
            // hem left a pale shirt strip between Watch's vest and trousers.
            if back {
                0.94
            } else {
                0.90 + 0.16 * (a - 0.59).abs()
            }
        } else if knit || back || work {
            1.69
        } else {
            1.58 + 0.42 * (a - 0.59).abs()
        };
        if y < hem || a > arm {
            return None;
        }
        if neck > 0. {
            if !back && !plain && !work && !argyle && !workshop && !porter {
                let knot = (y - 5.27).abs() + a * 1.14;
                let tie = if cable {
                    t
                } else if watch {
                    [0.17, 0.31, 0.24]
                } else {
                    [0.50, 0.14, 0.18]
                };
                if knot < 0.225 {
                    return Some(shade(tie, 1.22));
                }
                if y < 5.2 && a < 0.135 + 0.037 * (5.1 - y) {
                    if (supper || cable) && (y - 0.64 * x).rem_euclid(0.27) < 0.038 {
                        return Some(shade(tie, 1.65));
                    }
                    return Some(shade(tie, 0.95 + x * 1.4));
                }
            }
            return None;
        }
        if plain {
            return Some(self.base);
        }
        if cable {
            // Seed stitch between paired travelling cables. Reverse the
            // highlights at each crossover so the strands alternate on top.
            let welt = ((y - hem) * 0.62).min(-neck).min((arm - a) * 1.7);
            let relief = if welt < 0.21 {
                let along = if welt == -neck { a + y * 0.41 } else { x };
                0.89 + 0.12 * (along * 80.).cos() - if welt > 0.17 { 0.16 } else { 0. }
            } else {
                let u = (x + 0.24).rem_euclid(0.48) - 0.24;
                let phase = y * 8.8;
                let strand = 0.084 * phase.sin();
                let crossing = if phase.cos() > 0. { strand } else { -strand };
                let d = if (u - crossing).abs() < 0.054 { u - crossing } else { u + crossing };
                if d.abs() < 0.054 {
                    1.06 + 0.14 * (45. * d).cos() - 0.09 * (45. * d).sin()
                } else if u.abs() < 0.15 {
                    0.83
                } else {
                    0.97 + 0.07 * (u * 94.).cos() * (y * 54.).cos()
                }
            };
            return Some(shade(self.base, relief));
        }
        if workshop {
            // The rib direction turns at the mitre of the V. Keep the
            // contrasting welt continuous around the back of the neck.
            let binding = (y - hem) * 0.58;
            let seam = binding.min(-neck).min((arm - a) * 1.65);
            if seam < 0.22 {
                let along = if binding <= -neck { x } else { a + y * 0.34 };
                let rib = 0.91 + 0.13 * (along * 84.).cos();
                return Some(shade(if seam < 0.046 || seam > 0.19 { t } else { edge }, rib));
            }
            return Some(self.base);
        }
        if argyle {
            if y < 1.63 || neck > -0.23 || arm - a < 0.1 {
                return Some(shade(edge, 0.9 + 0.17 * (x * 75.).cos()));
            }
            if back {
                return Some(self.base);
            }
            // Alternating intarsia diamonds with a fine overstitched lattice.
            let u = x / 0.62;
            let v = (y - 3.12) / 0.84;
            let line = |a: f32| ((a * 0.5).rem_euclid(1.) - 0.5).abs();
            if line(u + v).min(line(u - v)) < 0.021 {
                return Some([0.97, 0.91, 0.76]);
            }
            let diamond = (u - u.round()).abs() + (v - v.round()).abs();
            if diamond < 0.48 {
                return Some(if (u.round() + v.round()).rem_euclid(2.) == 0. {
                    t
                } else {
                    shade(self.base, 1.64)
                });
            }
            return Some(self.base);
        }
        if back {
            if (y - 2.66).abs() < 0.137 {
                return Some(
                    if (a - 0.19).abs() < 0.035 || (a < 0.21 && (y - 2.66).abs() > 0.096) {
                        t
                    } else {
                        edge
                    },
                );
            }
            if a < 0.025 {
                return Some(edge);
            }
        } else if knit {
            if y < 2.08 || neck > -0.29 || arm - a < 0.11 {
                return Some(shade(edge, 0.94 + 0.16 * (x * 69.).sin()));
            }
            if (y - 3.31).abs() < 0.46 {
                let motif =
                    ((x / 0.58 + 0.5).rem_euclid(1.) - 0.5).abs() + ((y - 3.31) / 0.83).abs();
                if (motif - 0.34).abs() < 0.083 || motif < 0.11 {
                    return Some(t);
                }
                return Some(edge);
            }
        } else {
            let placket = if double { 0.42 } else { 0. };
            if supper {
                if y < 3.62
                    && let Some(col) = hardware(x, (y - 1.03).rem_euclid(0.62) - 0.31, 0.088)
                {
                    return Some(col);
                }
                let welt = y - 1.89 - a * 0.13;
                if (a - 0.96).abs() < 0.45 && welt.abs() < 0.09 {
                    return Some(if welt < -0.05 { dark } else { edge });
                }
                if a < 0.026 || (a - 0.13).abs() < 0.014 && stitch(y) {
                    return Some(dark);
                }
                if y < hem + 0.13 || neck > -0.17 || arm - a < 0.06 {
                    return Some(edge);
                }
                return Some(self.base);
            }
            if y < 3.97
                && let Some(col) = hardware(a - placket, (y - 1.85).rem_euclid(0.51) - 0.255, 0.087)
            {
                return Some(col);
            }
            if id == "watch_vest" && x > 0. && x < 1.16 {
                let chain = 2.76 - 1.93 * x * (1.16 - x) + 0.15 * x;
                if (y - chain).abs() < 0.035 {
                    return Some(shade(t, 0.96 + 0.35 * (x * 71.).cos()));
                }
            }
            if work
                && y > 3.7
                && let Some(col) = self.pocket(a - 0.75, y - 4.21, 0.39, 0.72, true)
            {
                return Some(col);
            }
            if work && (2.07..3.19).contains(&y) {
                if let Some(col) = self.pocket(a - 0.81, y - 3.11, 0.56, 1.04, false) {
                    return Some(col);
                }
            }
            if (a - 0.95).abs() < 0.41 && (y - 2.78 - 0.16 * a).abs() < 0.056 {
                return Some(edge);
            }
            if (x - placket).abs() < 0.037 {
                return Some(dark);
            }
            if matches!(id, "banker_vest" | "club_vest") && neck > -0.58 && y > 4.02 {
                return Some(edge);
            }
        }
        if y < hem + 0.064 || arm - a < 0.064 || neck > -0.115 {
            return Some(edge);
        }
        Some(self.base)
    }

    pub(super) fn work_trousers(&self, x: f32, y: f32) -> Option<Tint> {
        let a = x.abs();
        match self.id {
            "country_slacks" => {
                let crease = a - 0.93 + 0.178 * y;
                if (-2.42..1.34).contains(&y) && crease.abs() < 0.032 {
                    return Some(shade(self.base, if crease < 0. { 0.68 } else { 1.24 }));
                }
                let slit = y - 0.42 - 1.35 * (a - 1.35);
                if (1.1..1.65).contains(&a) && slit.abs() < 0.095 {
                    return Some(if slit < 0. {
                        self.edge
                    } else {
                        shade(self.base, 0.55)
                    });
                }
            }
            "dance_slacks" => {
                let fold = a - 0.98 + 0.16 * y;
                if (-2.48..1.47).contains(&y) && fold.abs() < 0.043 {
                    return Some(shade(self.base, if fold < 0. { 0.66 } else { 1.32 }));
                }
                let welt = y - 0.94 - 0.43 * (a - 1.36);
                if (a - 1.36).abs() < 0.30 && welt.abs() < 0.073 {
                    return Some(if welt > 0.03 {
                        self.edge
                    } else {
                        shade(self.base, 0.48)
                    });
                }
                if let Some(col) = button(a - 1.35, welt + 0.19, 0.062, self.trim) {
                    return Some(col);
                }
            }
            "plus_fours" => {
                let dart = a - 0.86 + 0.18 * y;
                if (0.04..1.38).contains(&y) && (dart.abs() < 0.035 || (dart - 0.19).abs() < 0.028)
                {
                    return Some(self.edge);
                }
                if let Some(col) = self.pocket(a - 1.43, y - 0.79, 0.38, 0.81, true) {
                    return Some(col);
                }
            }
            "ledger_pants" | "mill_pants" | "pleat_pants" => {
                let seam = a - 0.72 + 0.11 * y;
                if (0.26..1.41).contains(&y)
                    && (seam.abs() < 0.037
                        || (self.id == "pleat_pants" && (seam - 0.21).abs() < 0.03))
                {
                    return Some(self.edge);
                }
                if self.id == "ledger_pants" && (x - 1.19).abs() < 0.31 && (y - 0.79).abs() < 0.045
                {
                    return Some(self.trim);
                }
                // End the slanted pocket welt on the thigh, above any turned hem.
                if self.id == "mill_pants" && (a - 1.42 + 0.14 * y).abs() < 0.045 && (-0.38..1.07).contains(&y) {
                    return Some(self.trim);
                }
            }
            "news_pants" | "deck_shorts" => {
                if let Some(c) =
                    self.pocket(a - 1.14, y - 0.96, 0.51, 0.91, self.id == "deck_shorts")
                {
                    return Some(c);
                }
                if (y + 1.42 - 0.18 * a).abs() < 0.093 {
                    return Some(self.edge);
                }
            }
            "paint_pants" | "garden_pants" | "ranch_jeans" | "rail_jeans" => {
                if a > 0.84
                    && (a - 1.26).abs() < 0.48
                    && (y - 0.68 - 0.28 * (a - 1.12).powi(2)).abs() < 0.048
                {
                    return Some(self.trim);
                }
                if self.id == "ranch_jeans"
                    && let Some(c) = button(a - 1.04, y - 0.75, 0.066, self.trim)
                {
                    return Some(c);
                }
                if self.id == "garden_pants" || (self.id == "paint_pants" && x > 0.) {
                    if let Some(c) =
                        self.pocket(a - 1.49, y + 0.27, 0.43, 1.19, self.id == "garden_pants")
                    {
                        return Some(c);
                    }
                }
                if self.id == "rail_jeans" && (a - 1.24 + 0.18 * y).abs() < 0.04 && y < 0.2 {
                    return Some(self.trim);
                }
            }
            "patrol_pants" => {
                // Pressed guard trousers: the two narrow welts keep their
                // crisp line when the hip stretches, while the flap pockets
                // sit low enough to remain on the visible thigh panel.
                let press = a - 0.91 + 0.105 * y;
                if (-2.43..1.32).contains(&y)
                    && (press.abs() < 0.026 || (press - 0.075).abs() < 0.017)
                {
                    return Some(if press.abs() < 0.017 {
                        self.edge
                    } else {
                        self.trim
                    });
                }
                let welt = y - 0.93 - 0.34 * (a - 1.23);
                if (a - 1.23).abs() < 0.32 && (welt.abs() < 0.032 || (welt - 0.083).abs() < 0.024) {
                    return Some(if welt.abs() < 0.021 {
                        self.edge
                    } else {
                        self.trim
                    });
                }
                let pocket_x = a - 1.43;
                let pocket_y = y - 0.31;
                if pocket_x.abs() < 0.31 && (-0.64..0.04).contains(&pocket_y) {
                    let flap = pocket_y + 0.05 - 0.13 * pocket_x.abs();
                    let edge = 0.31 - pocket_x.abs();
                    if let Some(c) = button(pocket_x, pocket_y + 0.035, 0.052, [0.67, 0.46, 0.16]) {
                        return Some(c);
                    }
                    if flap.abs() < 0.037
                        || edge < 0.027
                        || (pocket_y + 0.64 - 0.16 * pocket_x.abs()) < 0.027
                    {
                        return Some(if flap.abs() < 0.02 {
                            self.trim
                        } else {
                            self.edge
                        });
                    }
                    return Some(shade(self.base, 0.83));
                }
            }
            "stove_jeans" => {
                // Ochre twin-needle stitching tracks a shallow, angled front
                // pocket and continues as a slim cigarette-leg outseam.
                let pocket = y - 0.83 - 0.38 * (a - 1.21);
                if (0.82..1.65).contains(&a)
                    && (pocket.abs() < 0.021 || (pocket - 0.071).abs() < 0.018)
                {
                    return Some(self.trim);
                }
                let outseam = a - 1.46 + 0.115 * y;
                if (-2.42..0.93).contains(&y)
                    && (outseam.abs() < 0.022 || (outseam - 0.062).abs() < 0.014)
                {
                    return Some(self.trim);
                }
                if let Some(c) = button(a - 1.04, y - 0.76, 0.057, self.trim) {
                    return Some(c);
                }
                let fly = (x - 0.14 + (y - 0.62).max(0.).powi(2) * 0.19).abs();
                if (0.2..1.35).contains(&y) && (fly < 0.018 || (fly - 0.052).abs() < 0.013) {
                    return Some(self.trim);
                }
            }
            "tux_pants" => {
                // A broad satin ribbon at the side seam is deliberately filled
                // rather than drawn as a line, so it survives downsampling.
                let stripe = a - 1.54 + 0.075 * y;
                if (-2.47..1.39).contains(&y) && stripe.abs() < 0.092 {
                    return Some(if stripe.abs() > 0.069 {
                        self.edge
                    } else {
                        shade(self.trim, 0.78)
                    });
                }
                let pleat = a - 0.38 + 0.075 * (y - 0.72);
                if (0.08..1.31).contains(&y)
                    && (pleat.abs() < 0.022 || (pleat - 0.105).abs() < 0.016)
                {
                    return Some(self.edge);
                }
                // The offset tab is intentionally asymmetric; a centered tab
                // would read as a fly in the pelvis projection.
                if (x - 0.73).abs() < 0.22 && (y - 1.50).abs() < 0.072 {
                    return Some(self.trim);
                }
                if let Some(c) = button(x - 0.89, y - 1.50, 0.052, self.trim) {
                    return Some(c);
                }
            }
            "rider_pants" => {
                // The suede saddle patch wraps the knee in an oval with a
                // raised piping edge; its placement avoids the crotch seam.
                let knee_x = (a - 1.12) / 0.49;
                let knee_y = (y + 0.61) / 0.78;
                let knee = knee_x * knee_x + knee_y * knee_y;
                if knee < 1. {
                    if knee > 0.84 {
                        return Some(self.trim);
                    }
                    return Some(shade(self.edge, 0.82));
                }
                let seam = a - 1.47 + 0.11 * (y + 0.34);
                if (-1.55..0.91).contains(&y)
                    && (seam.abs() < 0.024 || (seam - 0.065).abs() < 0.016)
                {
                    return Some(self.trim);
                }
                if (-0.08..0.79).contains(&y) {
                    if let Some(c) = button(
                        a - 1.49,
                        (y - 0.18).rem_euclid(0.29) - 0.145,
                        0.045,
                        self.trim,
                    ) {
                        return Some(c);
                    }
                }
            }
            _ => {}
        }
        None
    }
}
