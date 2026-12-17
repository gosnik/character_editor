//! Stitched channels follow the same neutral-space field as the cloth loft.
//! Keep the front and rear islands coincident at shared shirt anchors.
use super::*;

fn channels(id: &str, x: f32, y: f32) -> (f32, Option<f32>) {
    let a = x.abs();
    let h = y - 1.75;
    match id {
        "alpine_puffer_vest" => ((h - a * 0.47) / 0.72, None),
        "orchard_puffer_vest" => ((h + x) / 0.86, Some((h - x) / 0.86)),
        "tide_puffer_vest" => ((a + 0.055 * (3. * h).sin()) / 0.51, None),
        _ => ((h - 0.038 * a * a) / 0.68, None),
    }
}

fn seam(id: &str, x: f32, y: f32) -> f32 {
    let (u, v) = channels(id, x, y);
    let distance = |t: f32| (t - t.round()).abs();
    distance(u).min(v.map_or(1., distance))
}

pub(super) fn loft(c: &Design, x: f32, y: f32, rolled: bool) -> f32 {
    let crown = (seam(c.id, x, y) * std::f32::consts::PI).sin();
    let body = ((y - 1.56) * 4.).clamp(0., 1.)
        * ((5.78 - y) * 1.8).clamp(0., 1.)
        * ((1.88 - x.abs()) * 2.1).clamp(0., 1.);
    // Keep the closed diamond and chevron seams above the rolled shirt's placket.
    let fill = if rolled && matches!(c.id, "orchard_puffer_vest" | "alpine_puffer_vest") {
        0.69
    } else {
        0.34
    };
    0.046 + (c.thickness() - 0.046) * body * (fill + (1. - fill) * crown)
}

impl Finish<'_> {
    pub(super) fn quilt(&self, x: f32, y: f32, back: bool, plain: bool) -> Option<Tint> {
        let a = x.abs();
        let orchard = self.id == "orchard_puffer_vest";
        let tide = self.id == "tide_puffer_vest";
        let alpine = self.id == "alpine_puffer_vest";
        // Curve the side slit up over the moving hip.
        // A deeper side arch keeps the low diamond hem clear of
        // the fold above the Mill trouser waistband on a full stride.
        let slit = if orchard {
            let t = ((a - 0.55) / 0.58).clamp(0., 1.);
            0.84 * t * t * (3. - 2. * t)
        } else {
            0.56 * ((a - 0.59) / 0.54).clamp(0., 1.)
        };
        let hem = y
            - slit
            - if tide {
                1.94
            } else if orchard {
                1.51
            } else {
                1.62
            };
        // Scoop the armhole towards the shoulder without notching the
        // badge or the outer corner of the pocket.
        let inset = ((y - 4.19) / 0.59).clamp(0., 1.);
        let shoulder = ((y - 4.92) / 0.68).clamp(0., 1.);
        let arm = 1.18 + 0.55 * ((3.60 - y) / 0.66).clamp(0., 1.)
            - 0.26 * inset * inset * (3. - 2. * inset)
            + (if orchard { 0.05 } else { 0.14 }) * shoulder
            - a;
        let roll = ((y - 4.45) / 1.36).clamp(0., 1.);
        let opening = if back {
            0.
        } else if orchard {
            0.72 * roll
        } else if alpine {
            0.45 * roll * roll
        } else if tide {
            0.27 + 0.48 * roll
        } else {
            0.28 + 0.035 * (y - 3.45).powi(2) + 0.24 * roll
        };
        let zip = a - opening;
        let neckline = (if back { 5.53 } else { 5.13 }) + 0.96 * a * a - y;
        if zip < 0. || hem < 0. || arm < 0. || neckline < 0. {
            return None;
        }
        let dark = shade(self.base, 0.46);
        let welt = shade(self.edge, 0.82);
        let d = seam(self.id, x, y);
        let quilt = shade(
            self.base,
            0.75 + 0.33 * (d * std::f32::consts::PI).sin().sqrt(),
        );
        if plain {
            return Some(quilt);
        }
        if arm < 0.076 || neckline < 0.079 || hem < 0.135 {
            return Some(if hem < 0.033 || arm < 0.023 {
                dark
            } else {
                welt
            });
        }
        if !back {
            // The left placket carries the slider and the opposite one a facing.
            if zip < 0.127 {
                if orchard {
                    if let Some(dot) = button(
                        zip - 0.065,
                        (y - 1.87).rem_euclid(0.72) - 0.36,
                        0.059,
                        self.trim,
                    ) {
                        return Some(dot);
                    }
                } else {
                    if x > 0. && (y - 4.33).abs() < 0.17 && zip < 0.093 {
                        return Some(if (y - 4.27).abs() < 0.046 && zip < 0.05 {
                            dark
                        } else {
                            self.trim
                        });
                    }
                    if zip < 0.042 && (y * 63.).cos() > -0.32 {
                        return Some(self.trim);
                    }
                }
                return Some(if zip < 0.068 { dark } else { welt });
            }
            if orchard || tide {
                if let Some(patch) = self.pocket(
                    a - 0.82,
                    y - 3.40,
                    0.30,
                    if tide { 0.77 } else { 1.04 },
                    orchard,
                ) {
                    return Some(patch);
                }
            } else {
                let diagonal = a - 1.14 - 0.47 * (y - 2.74);
                if (2.29..3.19).contains(&y) && diagonal.abs() < 0.096 {
                    return Some(if diagonal.abs() < 0.029 {
                        dark
                    } else if diagonal > 0. {
                        self.edge
                    } else {
                        shade(self.base, 1.18)
                    });
                }
            }
            // Small compass patch with a two-tone needle.
            let dx = x - 0.80;
            let dy = y - 4.31;
            let radius = dx.hypot(dy);
            if radius < 0.204 {
                return Some(
                    if radius > 0.17 || (dx - 0.37 * dy).abs() + 0.42 * dy.abs() < 0.061 {
                        self.trim
                    } else {
                        dark
                    },
                );
            }
        }
        let yoke = if alpine {
            y - 3.79 - a * 0.47
        } else {
            y - 4.94 + 0.08 * a
        };
        if (alpine && (0.0..0.31).contains(&yoke)) || (tide && yoke > 0.0) {
            return Some(self.trim);
        }
        if yoke.abs() < 0.038 || (alpine && (yoke + 0.13).abs() < 0.032) {
            return Some(welt);
        }
        if d < 0.028 {
            return Some(dark);
        }
        Some(quilt)
    }
}
