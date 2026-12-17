//! Front panels and wraparound sleeve trims share one masked texture.
//! Keep the sleeve strip separate from the chest projection so details
//! remain continuous around elbows even on bent or mirrored arms.
use super::*;
mod guild;
pub(super) use guild::Guild;

pub(super) const FRONT: u32 = 512;
pub(super) const TOTAL: u32 = 576;

impl Finish<'_> {
    pub(super) fn coat(&self, x: f32, y: f32) -> Option<Tint> {
        let a = x.abs();
        let stitch = |d: f32| (d * 52.).sin() > 0.;
        let dark = shade(self.base, 0.46);
        let pale = [0.97, 0.90, 0.77];
        let zip = |a: f32, y: f32| {
            if a < 0.032 {
                Some(if (y * 78.).sin() > 0. { pale } else { dark })
            } else if a < 0.093 {
                Some(dark)
            } else {
                None
            }
        };
        if outerwear::open(self.id) {
            let knit = self.id.ends_with("_cardigan")
                || self.id.ends_with("_hoodie");
            let cropped = outerwear::cropped(self.id);
            let edge = if cropped {
                outerwear::opening(self.id, y)
            } else {
                (if knit { 0.43 } else { 0.545 })
                    + 0.24 * ((y - 4.80) / 1.45).clamp(0., 1.)
                    + 0.085 * (1. - y / 1.6).clamp(0., 1.)
            };
            let band = a - edge;
            let campus = self.id == "campus_cardigan";
            let sailor = self.id == "marina_cardigan";
            let trail = self.id == "trail_shirt";
            // These crops share the open block, but their facings follow the
            // cut-specific opening curve rather than the stock centre band.
            // Keep all colour work derived from the garment trim/edge palette.
            if cropped {
                match self.id {
                    "pearl_cardigan" => {
                        // A narrow ribbed rose facing and a line of raised pearls.
                        if (0.58..5.06).contains(&y) && x < 0. {
                            let row = (y - 0.34).rem_euclid(0.61) - 0.305;
                            if let Some(pearl) = button(band - 0.104, row, 0.054, self.trim) {
                                return Some(shade(pearl, 1.08));
                            }
                        }
                        if (0.0..0.205).contains(&band) {
                            let rib = (band * 78.).cos();
                            return Some(if band > 0.172 {
                                shade(self.base, 0.50)
                            } else if rib > 0.50 {
                                shade(self.trim, 0.77)
                            } else {
                                shade(self.edge, 0.88 + 0.10 * (y * 31.).cos())
                            });
                        }
                        if y < 0.39 && band < 0.64 {
                            return Some(if (y * 42.).cos() > 0.18 {
                                shade(self.trim, 0.74)
                            } else {
                                shade(self.edge, 0.94)
                            });
                        }
                    }
                    "festival_denim" => {
                        // Twin rows of topstitching, brass snaps and a pair of
                        // pointed breast-pocket flaps on the washed front.
                        let seam = |d: f32| d.abs() < 0.024 || (d - 0.079).abs() < 0.018;
                        if x < 0. && (0.22..5.02).contains(&y) {
                            let row = (y - 0.36 + 0.46).rem_euclid(0.92) - 0.46;
                            if let Some(snap) = button(band - 0.14, row, 0.082, self.trim) {
                                return Some(snap);
                            }
                        }
                        let pocket = (a - 1.39).abs();
                        let flap = 3.42 + 0.42 * pocket;
                        if pocket < 0.43 && (flap..3.95).contains(&y) {
                            if let Some(snap) = button(pocket, y - 3.62, 0.058, self.trim) {
                                return Some(snap);
                            }
                            return Some(if y < flap + 0.035 { dark } else { shade(self.edge, 0.66) });
                        }
                        if seam(band - 0.25) || seam(y - 0.41) || seam(y - 4.02 + 0.12 * a)
                            || (pocket < 0.43 && seam(y - 2.65 - 0.33 * pocket)) {
                            return Some(if stitch(x + y) { self.trim } else { dark });
                        }
                        if band < 0.25 || y < 0.41 {
                            return Some(shade(self.base, 0.80));
                        }
                    }
                    "primrose_cardigan" => {
                        // Stems and tiny five-petal primroses sit just beyond
                        // the ribbed facing, so they remain clear of the opening.
                        if (0.0..0.19).contains(&band) {
                            return Some(if (band * 74.).cos() > 0.38 {
                                shade(self.trim, 0.63)
                            } else {
                                shade(self.edge, 0.94 + 0.08 * (y * 37.).cos())
                            });
                        }
                        let row = (y - 0.54).rem_euclid(0.72) - 0.36;
                        let sway = 0.06 * (y * 7.1).sin();
                        let blossom = (band - 0.34 - sway).hypot(row);
                        if (0.46..4.96).contains(&y) && blossom < 0.115 {
                            let petal =
                                ((band - 0.34 - sway) * 3.).sin() * (row * 3.).cos() > -0.15;
                            return Some(if blossom < 0.035 {
                                self.trim
                            } else if petal {
                                shade(self.trim, 0.78)
                            } else {
                                shade(self.edge, 1.17)
                            });
                        }
                        if (0.47..4.96).contains(&y)
                            && (band - 0.27 - 0.045 * (y * 7.1).sin()).abs() < 0.018
                        {
                            return Some(shade(self.trim, 0.52));
                        }
                        if y < 0.35 && band < 0.72 {
                            return Some(if (band * 48.).cos() > 0.2 {
                                shade(self.trim, 0.67)
                            } else {
                                self.edge
                            });
                        }
                    }
                    "petal_bolero" => {
                        // Gold piping traces the opening; the outer scallops are
                        // intentionally offset so the ivory edge reads as lace.
                        if (band - 0.047).abs() < 0.020 {
                            return Some(if (band - 0.047).abs() < 0.007 {
                                shade(self.trim, 1.12)
                            } else {
                                shade(self.trim, 0.58)
                            });
                        }
                        let scallop = band - 0.145 - 0.048 * (y * 9.2).cos();
                        if (0.52..5.12).contains(&y) && scallop.abs() < 0.024 {
                            return Some(shade(self.trim, 0.82));
                        }
                        if y < 0.54 && band < 0.81 {
                            let lace = (band * 32.).sin() + (y * 29.).cos();
                            return Some(if lace > 0.72 {
                                self.trim
                            } else {
                                shade(self.edge, 0.91)
                            });
                        }
                    }
                    "gala_bolero" => {
                        // Nested chevrons and sunbursts give the midnight bolero
                        // a formal Art Deco frame without introducing new hues.
                        if (band - 0.047).abs() < 0.023 {
                            return Some(if (band - 0.047).abs() < 0.008 {
                                shade(self.trim, 1.13)
                            } else {
                                shade(self.trim, 0.55)
                            });
                        }
                        let tier = (y - 0.52).rem_euclid(0.92) - 0.46;
                        let ray = (band - 0.34).abs() + tier.abs() * 0.68;
                        if (0.52..5.04).contains(&y) && ray < 0.075 {
                            return Some(if ray < 0.027 {
                                self.trim
                            } else {
                                shade(self.trim, 0.59)
                            });
                        }
                        if (0.72..4.95).contains(&y)
                            && (band - 0.55).abs() < 0.018
                            && tier.abs() < 0.30
                        {
                            return Some(shade(self.trim, 0.73));
                        }
                        if y < 0.43 && band < 0.84 {
                            let fan = (band - 0.43).abs() + y * 0.56;
                            if (fan - 0.29).abs() < 0.025 || (fan - 0.51).abs() < 0.018 {
                                return Some(shade(self.trim, 0.79));
                            }
                        }
                    }
                    _ => {}
                }
                // Crops use the bespoke facings above; do not fall through to
                // the stock open-coat buttons, pockets, or straight hem band.
                return None;
            }
            if self.id.ends_with("_hoodie") {
                if let Some(cord) = self.drawstring(x, y, 0.88) {
                    return Some(cord);
                }
                if (-0.045..0.128).contains(&band) {
                    return Some(if (band - 0.049).abs() < 0.029 {
                        if (y * 74.).sin() > 0. { pale } else { dark }
                    } else if band > 0.106 {
                        self.trim
                    } else {
                        shade(self.base, 0.58)
                    });
                }
                if self.id == "campus_hoodie" {
                    let chevron = y - 3.85 - 0.52 * (x - 1.04).abs();
                    if (0.61..1.48).contains(&x) && chevron.abs() < 0.17 {
                        return Some(if chevron.abs() < 0.05 {
                            pale
                        } else {
                            self.trim
                        });
                    }
                }
                if y < 0.64 {
                    let rib = 0.82 + 0.08 * (x * 87.).cos();
                    return Some(if y > 0.59 {
                        dark
                    } else {
                        shade(self.base, rib)
                    });
                }
                let welt = (y - 2.05 + 1.36 * (a - 1.06)).abs();
                if (0.78..1.39).contains(&a) && welt < 0.13 {
                    return Some(if welt < 0.042 { dark } else { self.edge });
                }
                return None;
            }
            // These occupational coats retain the long, straight OPEN front of
            // the field overshirt.  Their hardware sits inside that block rather
            // than changing its facing curve, which lets the art survive dyeing.
            match self.id {
                "engineer_coat" => {
                    // Enamel clip, photo and two ruled lines in a card sleeve.
                    let u = x + 1.19;
                    let v = y - 4.28;
                    let metal = [0.76, 0.81, 0.86];
                    if u.abs() < 0.047 && (0.27..0.51).contains(&v) {
                        return Some(if u > 0.012 { dark } else { metal });
                    }
                    if u.abs() < 0.22 && v.abs() < 0.32 {
                        return Some(if u.abs() > 0.197 || v.abs() > 0.297 {
                            dark
                        } else if v > 0.17 {
                            [0.24, 0.59, 0.84]
                        } else if u * u + (v - 0.066).powi(2) < 0.006
                            || ((v + 0.08) / 0.069).powi(2) + (u / 0.12).powi(2) < 1.
                        {
                            self.base
                        } else if (v + 0.21).abs() < 0.02 && u.abs() < 0.13 {
                            self.trim
                        } else {
                            [0.97, 0.98, 1.]
                        });
                    }
                    if x > 0. {
                        for (cx, top, ink) in [
                            (1.02, 4.72, self.trim),
                            (1.19, 4.87, [0.9, 0.25, 0.18]),
                            (1.35, 4.66, metal),
                        ] {
                            let dx = x - cx - 0.07 * (y - 4.3);
                            if dx.abs() < 0.055 && (4.24..top).contains(&y) {
                                return Some(if y > top - 0.07 {
                                    metal
                                } else if dx > 0.025 {
                                    shade(ink, 0.53)
                                } else {
                                    ink
                                });
                            }
                        }
                        if let Some(c) = self.pocket(x - 1.21, y - 4.25, 0.36, 0.68, false) {
                            return Some(c);
                        }
                    }
                    // Ring spanner and insulated driver above the hip pockets.
                    if x > 0. && (1.8..2.64).contains(&y) {
                        let dx = x - 1.13 + 0.17 * (y - 1.8);
                        let ring = dx.hypot(y - 2.46);
                        if (0.078..0.157).contains(&ring) || (dx.abs() < 0.065 && y < 2.38) {
                            return Some(if dx > 0.038 {
                                shade(metal, 0.61)
                            } else {
                                metal
                            });
                        }
                        if (x - 1.43).abs() < 0.078 && y < 2.33 {
                            return Some(if y < 2.09 { metal } else { self.trim });
                        }
                    }
                    if x < 0. {
                        let d = (x + 1.29).hypot(y - 1.94);
                        if d < 0.23 {
                            return Some(if d < 0.085 || d > 0.185 {
                                dark
                            } else {
                                self.trim
                            });
                        }
                    }
                }
                "clinic_coat" => {
                    // A pale ID with teal portrait stripe and a slim penlight
                    // make the breast pocket immediately legible as clinical.
                    let card_x = x + 0.86;
                    let card_y = y - 3.94;
                    if card_x.abs() < 0.145 && card_y.abs() < 0.245 {
                        return Some(if card_x.abs() > 0.124 || card_y.abs() > 0.221 {
                            shade(self.edge, 0.53)
                        } else if card_x < -0.040 {
                            self.trim
                        } else {
                            shade(pale, 1.04)
                        });
                    }
                    if (0.79..0.84).contains(&x) && (3.76..4.46).contains(&y) {
                        return Some(if y > 4.34 { pale } else { self.trim });
                    }
                    if (0.72..1.31).contains(&x) && (3.69..3.80).contains(&y) {
                        return Some(shade(self.edge, 0.62));
                    }
                }
                "studio_smock" => {
                    // Scattered opaque daubs are kept out of the centre opening;
                    // their differing shapes suggest layered paint, not dots.
                    let daub = |cx: f32, cy: f32, rx: f32, ry: f32, colour: Tint| {
                        (((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) < 1.).then_some(colour)
                    };
                    if let Some(c) = daub(-1.10, 3.94, 0.13, 0.075, self.trim)
                        .or_else(|| daub(1.17, 3.43, 0.085, 0.14, pale))
                        .or_else(|| daub(-0.73, 2.80, 0.11, 0.060, shade(self.trim, 0.56)))
                        .or_else(|| daub(1.31, 2.55, 0.065, 0.11, shade(pale, 0.76)))
                    {
                        return Some(c);
                    }
                    // Brush handles rise from the oversized right-hand pouch.
                    if (0.86..1.30).contains(&x) && (2.90..3.57).contains(&y) {
                        let brush = ((x - 0.91) / 0.13).round() * 0.13 + 0.91;
                        if (x - brush).abs() < 0.020 {
                            return Some(if y > 3.43 { pale } else { self.trim });
                        }
                    }
                }
                _ => {}
            }
            if self.id == "veranda_cardigan" {
                // Five horn buttons, with a bound horizontal slit opposite each.
                let d = (y - 0.72 + 0.46).rem_euclid(0.92) - 0.46;
                if (0.5..4.68).contains(&y) {
                    if x < 0. {
                        if let Some(b) = button(band - 0.119, d, 0.104, self.trim) {
                            return Some(b);
                        }
                    } else if (band - 0.119).abs() < 0.087 && d.abs() < 0.037 {
                        return Some(if d.abs() < 0.017 { dark } else { shade(self.base, 1.25) });
                    }
                }
                // Ribbed pocket lips with reinforced ends.
                let across = (a - 1.22).abs();
                if across < 0.45 && (1.86..2.06).contains(&y) {
                    return Some(if across > 0.406 && stitch(y) {
                        self.trim
                    } else {
                        shade(self.base, 0.79 + 0.16 * (a * 72.).cos())
                    });
                }
            } else if x < 0. && (0.38..5.21).contains(&y) {
                let d = (y - 0.18).rem_euclid(0.81) - 0.405;
                if let Some(b) =
                    button(band - 0.112, d, if knit { 0.091 } else { 0.066 }, self.trim)
                {
                    return Some(b);
                }
            }
            if self.id == "linen_overshirt" && y > 4.91 {
                let inside = outerwear::linen_collar(band, y);
                if inside >= 0. {
                    let seam = (inside - 0.042).abs() < 0.013;
                    return Some(if seam && stitch(y + 0.37 * band) {
                        shade(self.base, 1.44)
                    } else {
                        shade(self.base, 1.12 + 0.35 * inside.min(0.25))
                    });
                }
                if inside > -0.055 {
                    return Some(shade(self.base, 0.53 - 8. * inside));
                }
                if band < 0.17 {
                    return Some(shade(self.edge, 0.94));
                }
                return None;
            }
            if !knit && y > 4.91 {
                let fold = 0.18 + 0.42 * (y - 4.91);
                if band < fold && band > 0.06 * (6.25 - y) {
                    return Some(if (band - fold).abs() < 0.025 {
                        dark
                    } else {
                        shade(self.base, 1.2)
                    });
                }
            }
            if band < if knit { 0.245 } else { 0.174 } {
                if (band - 0.16).abs() < 0.014 && !knit && stitch(y) {
                    return Some(self.trim);
                }
                if (campus || sailor) && (band - 0.095).abs() < 0.036 {
                    return Some(self.trim);
                }
                return Some(if band > 0.199 {
                    dark
                } else {
                    shade(self.edge, 0.97 + 0.13 * (y * 65.).cos())
                });
            }
            if y < 0.38 && knit && !cropped {
                return Some(if (campus || sailor) && (y - 0.22).abs() < 0.045 {
                    self.trim
                } else {
                    shade(self.base, 0.82 + 0.14 * (x * 59.).cos())
                });
            }
            if sailor && (3.11..4.69).contains(&y) && (y - 3.11).rem_euclid(0.4) < 0.175 {
                return Some(self.trim);
            }
            if campus
                && x > 0.
                && (3.75..4.66).contains(&y)
                && ((x - 1.18).abs() - 0.37 * (y - 3.75)).abs() < 0.089
            {
                return Some(self.trim);
            }
            if knit && !sailor && !cropped {
                return self.pocket(a - 1.22, y - 1.97, 0.44, 1.04, false);
            }
            if !knit {
                match self.id {
                    "rally_jacket" => {
                        // Four flap pockets, with an inverted box pleat below
                        // the lower flaps and a double-stitched waist seam.
                        if (y - 2.34).abs() < 0.047 {
                            return Some(if stitch(a) { self.trim } else { dark });
                        }
                        if y > 3. {
                            return self.pocket(a - 1.25, y - 4.44, 0.39, 0.79, true);
                        }
                        if (0.63..1.54).contains(&y) && ((a - 1.33).abs() - 0.09).abs() < 0.021 {
                            return Some(dark);
                        }
                        return self.pocket(a - 1.33, y - 1.96, 0.48, 1.42, true);
                    }
                    "engineer_coat" => {
                        if (0.84..1.74).contains(&a)
                            && (0.61..1.78).contains(&y)
                            && (a - 1.39).abs() < 0.019
                        {
                            return Some(dark);
                        }
                        return self.pocket(a - 1.30, y - 1.82, 0.49, 1.37, false);
                    }
                    "clinic_coat" => {
                        if let Some(c) = self.pocket(a - 1.15, y - 1.91, 0.50, 1.12, false) {
                            return Some(c);
                        }
                        if let Some(c) = self.pocket(a - 1.09, y - 4.07, 0.38, 0.50, false) {
                            return Some(c);
                        }
                        return None;
                    }
                    "studio_smock" => {
                        if let Some(c) = self.pocket(a - 1.10, y - 3.28, 0.66, 1.38, true) {
                            return Some(c);
                        }
                        return None;
                    }
                    _ => {}
                }
                if trail && (y - 4.93 - 0.31 * (a - 1.26).abs()).abs() < 0.046 {
                    return Some(self.trim);
                }
                if x > 0. || self.id == "field_overshirt" || trail {
                    return self.pocket(
                        a - 1.23,
                        y - 4.34,
                        0.415,
                        0.81,
                        trail || self.id == "field_overshirt",
                    );
                }
            }
            return None;
        }
        if outerwear::fastened(self.id) {
            match self.id {
                "playground_hoodie" => {
                    if let Some(cord) = self.drawstring(x, y, 0.46) {
                        return Some(cord);
                    }
                    if y < 1.36 {
                        return Some(if y > 1.31 {
                            dark
                        } else {
                            shade(self.base, 0.81 + 0.09 * (x * 87.).cos())
                        });
                    }
                    // The sloped openings terminate at the horizontal pouch seam.
                    let side = 1.47 - 0.67 * (y - 1.91).max(0.);
                    if y < 2.98 && a < side {
                        let seam = (side - a).min(2.98 - y);
                        return Some(if seam < 0.033 {
                            dark
                        } else if seam < 0.11 && (1.91..2.89).contains(&y) {
                            self.edge
                        } else if seam < 0.15 && stitch(x + y) {
                            shade(self.base, 1.27)
                        } else {
                            shade(self.base, 1.08)
                        });
                    }
                    return None;
                }
                "arcade_anorak" => {
                    // Pink/teal paneling crosses the chest; the half zip begins
                    // at the high collar and ends well above the pouch seam.
                    if (4.68..5.94).contains(&y) && a < 0.044 {
                        return Some(if (y * 75.).sin() > 0.1 {
                            pale
                        } else {
                            self.edge
                        });
                    }
                    if (0.046..0.088).contains(&a) && (4.60..6.0).contains(&y) {
                        return Some(shade(self.edge, 0.54));
                    }
                    let block = y - 3.36 - 0.52 * x;
                    if block.abs() < 0.38 {
                        return Some(if block > 0.23 {
                            self.trim
                        } else {
                            shade(self.edge, 0.83)
                        });
                    }
                    if (block - 0.38).abs() < 0.050 {
                        return Some(pale);
                    }
                    let pouch = (y - 1.94 - 0.12 * a).abs();
                    if (0.25..1.62).contains(&a) && pouch < 0.063 {
                        return Some(if pouch < 0.022 {
                            shade(self.edge, 0.50)
                        } else {
                            self.trim
                        });
                    }
                    return None;
                }
                "summit_parka" => {
                    // Offset baffles wrap the lower and mid body; a storm
                    // placket and its zipper rise all the way to the collar.
                    if (0.46..5.86).contains(&y) && a < 0.062 {
                        return Some(if (y * 73.).sin() > 0.18 {
                            pale
                        } else {
                            self.trim
                        });
                    }
                    if (0.064..0.122).contains(&a) && y > 0.42 {
                        return Some(shade(self.edge, 0.57));
                    }
                    let baffle = (y - 0.86 - 0.038 * a * a).rem_euclid(0.57);
                    if (0.72..5.30).contains(&y) && baffle < 0.047 {
                        return Some(if baffle < 0.016 {
                            shade(self.edge, 0.54)
                        } else {
                            self.trim
                        });
                    }
                    if (0.34..1.65).contains(&a)
                        && (y - 1.88 - 0.13 * (a - 0.98).abs()).abs() < 0.050
                    {
                        return Some(shade(self.edge, 0.60));
                    }
                    if y > 5.02
                        && ((x + 0.34 + (6.3 - y) * 0.065).abs() < 0.019
                            || (x - 0.34 - (6.3 - y) * 0.065).abs() < 0.019)
                    {
                        return Some(self.trim);
                    }
                    return None;
                }
                "moto_jacket" => {
                    // Asymmetric zip, snapped stand collar, and a diagonal chest zip.
                    let diagonal = a - 0.10 - 0.20 * (y - 1.24);
                    if (1.20..5.57).contains(&y) && diagonal.abs() < 0.050 {
                        return Some(if diagonal.abs() < 0.015 {
                            pale
                        } else {
                            self.trim
                        });
                    }
                    if (5.38..5.82).contains(&y) && a < 0.62 {
                        return Some(self.trim);
                    }
                    if x > 0.47 && (y - 4.24 - 0.18 * x).abs() < 0.045 {
                        return Some(self.trim);
                    }
                    if (0.62..1.54).contains(&a) && (y - 2.08).abs() < 0.055 {
                        return Some(dark);
                    }
                    return None;
                }
                "fleece_jacket" => {
                    // A contrast yoke, rounded zip pockets, and a tall soft collar.
                    if (4.62..5.25).contains(&y) {
                        return Some(if y > 5.13 {
                            self.trim
                        } else {
                            shade(self.edge, 0.72)
                        });
                    }
                    if a < 0.045 && (1.06..5.82).contains(&y) {
                        return Some(if (y * 67.).sin() > 0. {
                            pale
                        } else {
                            self.trim
                        });
                    }
                    let pocket = (a - 1.02).hypot((y - 2.22) * 0.72);
                    if (0.44..0.58).contains(&pocket) && y < 2.68 {
                        return Some(self.trim);
                    }
                    return None;
                }
                _ => {}
            }
            let letter = self.id == "letter_jacket";
            if y > 1.04 && a < 0.123 {
                if letter {
                    let d = (y - 0.28).rem_euclid(0.70) - 0.35;
                    if let Some(c) = button(x, d, 0.078, self.trim) {
                        return Some(c);
                    }
                    return Some(if a > 0.096 {
                        dark
                    } else {
                        shade(self.base, 1.13)
                    });
                }
                if let Some(c) = zip(a, y) {
                    return Some(c);
                }
            }
            if y < 1.34 {
                if (y - 1.14).abs() < 0.037 || (y - 1.27).abs() < 0.025 {
                    return Some(self.trim);
                }
                return Some(shade(self.edge, 0.92 + 0.10 * (x * 77.).cos()));
            }
            let slash = (a - 0.78 - 0.37 * (y - 1.68)).abs();
            if (1.68..2.89).contains(&y) && slash < 0.105 {
                return Some(if slash > 0.072 { self.trim } else { dark });
            }
            match self.id {
                "letter_jacket" => {
                    // Chenille C with a double keyline.
                    let dx = x - 0.89;
                    let dy = y - 4.19;
                    let d = (dx * dx + 0.73 * dy * dy).sqrt();
                    if (0.17..0.48).contains(&d) && (dx < 0. || dy.abs() > 0.145) {
                        return Some(if d < 0.20 || d > 0.445 {
                            dark
                        } else if d < 0.24 || d > 0.398 {
                            self.trim
                        } else {
                            pale
                        });
                    }
                }
                "bomber_jacket" => {
                    if x > 0.45 && x < 1.47 && (y - 4.13 - 0.15 * x).abs() < 0.088 {
                        return zip((y - 4.13 - 0.15 * x).abs(), x);
                    }
                    let r = (x + 0.88).hypot(y - 4.13);
                    if r < 0.37 {
                        if r > 0.32 || (y - 4.16 + 0.42 * (x + 0.88).abs()).abs() < 0.075 {
                            return Some(self.trim);
                        }
                        return Some(self.edge);
                    }
                }
                "track_jacket" => {
                    let d = y - 3.74 - 0.15 * a;
                    if (0.0..1.38).contains(&d) {
                        return Some(if (0.41..0.74).contains(&d) {
                            pale
                        } else {
                            self.trim
                        });
                    }
                }
                _ => {
                    let v = y - 3.18 - 0.72 * a;
                    if v.abs() < 0.41 {
                        return Some(if v.abs() > 0.30 { pale } else { self.trim });
                    }
                    if v < -0.41 && y > 2.87 {
                        return Some(shade(self.base, 0.68));
                    }
                }
            }
            return None;
        }
        // The short tailoring block is deliberately shared by a number of
        // quite unlike jackets.  Give the named suits their own markings
        // before the stock blazer code supplies its broad lapel and buttons.
        // All of the colourwork comes from the finish palette, so a plain dye
        // still reads as cloth while contrast finishes retain their hardware.
        match self.id {
            "cropped_denim" => {
                // Short waistband, chest flaps, and copper studs distinguish this from the trucker.
                if y < 1.21 {
                    return Some(if y > 1.12 {
                        self.trim
                    } else {
                        shade(self.edge, 0.68)
                    });
                }
                if (3.67..4.31).contains(&y) && (0.62..1.56).contains(&a) {
                    let flap = (y - 3.70 - 0.13 * (a - 0.62)).abs();
                    if flap < 0.054 {
                        return Some(if flap < 0.018 { self.trim } else { dark });
                    }
                }
                if (y - 2.04).abs() < 0.045 && (0.64..1.67).contains(&a) {
                    return Some(self.trim);
                }
                return None;
            }
            "safari_jacket" => {
                // Four squared patch pockets and a belted waist make the linen cut unmistakable.
                if (2.56..2.69).contains(&y) && a < 1.72 {
                    return Some(self.trim);
                }
                for cy in [1.63, 4.03] {
                    if let Some(c) = self.pocket(a - 1.13, y - cy, 0.48, 0.58, true) {
                        return Some(c);
                    }
                }
                if a < 0.055 && (1.07..5.31).contains(&y) {
                    return Some(self.trim);
                }
                return None;
            }
            "hacking_jacket" => {
                // Two folded peaks rise above the slanted breast welt.
                let rise = y - 4.07 - 0.15 * (x - 1.);
                if (0.81..1.53).contains(&x) {
                    let peak = 0.32 - 1.12 * (x - 1.11).abs();
                    let fold = 0.26 - 1.25 * (x - 1.32).abs();
                    if rise > 0. && rise < peak.max(fold) {
                        return Some(if rise < fold { pale } else { [1., 0.98, 0.93] });
                    }
                    if (-0.105..0.03).contains(&rise) {
                        return Some(if rise > 0. { dark } else { self.edge });
                    }
                }
                let flap = y - 1.68 - 0.33 * (a - 0.86);
                if (0.75..1.73).contains(&a) && (-0.24..0.055).contains(&flap) {
                    return Some(if flap < -0.18 || flap > 0. {
                        dark
                    } else {
                        shade(self.base, 0.8)
                    });
                }
                if (-1.62..-0.92).contains(&x) && (flap - 0.43).abs() < 0.055 {
                    return Some(self.edge);
                }
            }
            "dinner_jacket" => {
                // A continuous, curved satin shawl rolls out from the collar
                // and back into the one-button waist; its narrow bright edge
                // keeps the tuxedo recognisable on very dark cloth.
                let shawl = a - (0.25 + 0.078 * (y - 2.25).powi(2));
                if (2.16..5.86).contains(&y) && shawl.abs() < 0.105 {
                    return Some(if shawl.abs() < 0.026 {
                        shade(self.trim, 1.10)
                    } else if shawl < 0. {
                        shade(self.edge, 0.60)
                    } else {
                        self.edge
                    });
                }
                if x < 0. && (y - 3.03).abs() < 0.19 {
                    if let Some(c) = button(x + 0.13, y - 3.03, 0.103, self.trim) {
                        return Some(c);
                    }
                }
                // Folded silk peeks out of the breast welt on the wearer's left.
                if x > 0.72 && x < 1.30 && (4.30..4.56).contains(&y) {
                    let fold = y - 4.34 - 0.22 * (x - 0.74);
                    return Some(if fold > 0.10 {
                        shade(self.base, 0.48)
                    } else if fold > 0.035 {
                        shade(self.edge, 1.22)
                    } else {
                        self.trim
                    });
                }
                if (0.69..1.58).contains(&a) && (y - 1.93).abs() < 0.046 {
                    return Some(shade(self.edge, 0.57));
                }
                return None;
            }
            "regatta_blazer" => {
                // Broad vertical boating stripes, interrupted at the lapel
                // so they remain visually woven into the cream ground.
                let stripe = (a + 0.13).rem_euclid(0.52);
                if a > 0.32 && stripe < 0.115 && !(y > 4.66 && a < 1.03) {
                    return Some(if stripe < 0.026 {
                        shade(self.edge, 0.50)
                    } else {
                        self.trim
                    });
                }
                let piping = (a - 0.38 - 0.19 * (y - 2.36)).abs();
                if (2.36..5.54).contains(&y) && piping < 0.027 {
                    return Some(shade(self.trim, 0.76));
                }
                if x > 0.70 && (3.79..4.44).contains(&y) {
                    let dx = x - 1.05;
                    let dy = y - 4.10;
                    let crest = dx.abs().max(dy.abs() * 0.82);
                    if crest < 0.23 {
                        return Some(if crest > 0.185 || (dx.abs() < 0.033 && dy > -0.11) {
                            self.trim
                        } else if dy > 0.035 {
                            shade(self.edge, 1.15)
                        } else {
                            shade(self.base, 0.66)
                        });
                    }
                }
                if let Some(c) = self.pocket(a - 1.12, y - 1.96, 0.49, 0.70, false) {
                    return Some(c);
                }
                return None;
            }
            "club_blazer" => {
                // A low, disciplined double-breasted grid of brass buttons.
                if (1.13..3.91).contains(&y) {
                    let row = (y - 1.25).rem_euclid(0.84) - 0.42;
                    for column in [0.43, 0.86] {
                        if let Some(c) = button(a - column, row, 0.095, self.trim) {
                            return Some(c);
                        }
                    }
                }
                let lapel = a - 0.35 - 0.175 * (y - 1.78);
                if (1.78..5.63).contains(&y) && lapel.abs() < 0.066 {
                    return Some(if lapel.abs() < 0.020 {
                        self.trim
                    } else {
                        self.edge
                    });
                }
                if (0.75..1.62).contains(&a) && (y - 2.02).abs() < 0.045 {
                    return Some(shade(self.edge, 0.48));
                }
                return None;
            }
            "mod_blazer" => {
                // The narrow, nearly straight 1960s lapels and high welt make
                // this read much sharper than the broad shared suit pattern.
                let lapel = a - 0.205 - 0.095 * (y - 2.48);
                if (2.48..5.67).contains(&y) && lapel.abs() < 0.043 {
                    return Some(if lapel.abs() < 0.014 {
                        self.trim
                    } else {
                        self.edge
                    });
                }
                if x > 0.63 && (4.46..4.58).contains(&y) && x < 1.27 {
                    return Some(if y > 4.535 {
                        shade(self.edge, 0.51)
                    } else {
                        self.trim
                    });
                }
                if x < 0. && (1.21..3.49).contains(&y) {
                    let row = (y - 1.34).rem_euclid(0.78) - 0.39;
                    if let Some(c) = button(x + 0.115, row, 0.073, self.trim) {
                        return Some(c);
                    }
                }
                return None;
            }
            "bellhop_jacket" => {
                // Three paired frogs form a bright, unmistakably ceremonial
                // closure, with a fitted dark centre shadow underneath.
                if (2.08..4.71).contains(&y) {
                    let row = (y - 2.21).rem_euclid(0.78) - 0.39;
                    if row.abs() < 0.105 && a < 0.57 {
                        let cord = (a - 0.32).abs().min((a - 0.08).abs());
                        return Some(if cord < 0.032 {
                            self.trim
                        } else if cord < 0.072 {
                            shade(self.edge, 0.60)
                        } else {
                            shade(self.base, 0.50)
                        });
                    }
                }
                if a < 0.030 && (1.76..4.78).contains(&y) {
                    return Some(shade(self.edge, 0.47));
                }
                if (0.70..1.58).contains(&a) && (y - 1.93).abs() < 0.050 {
                    return Some(self.trim);
                }
                return None;
            }
            _ => {}
        }
        let work = matches!(self.id, "yard_jacket" | "trucker_jacket");
        let guild = self.id == "guild_coat";
        let lab = self.id == "lab_coat";
        let double = self.id == "pea_coat";
        let duffle = self.id == "duffle_coat";
        if self.id == "rain_mac" {
            // Storm flap and wide belt retain the waterproof mac's spare silhouette.
            if (3.82..5.41).contains(&y) && a < 0.62 {
                return Some(if a < 0.10 {
                    self.trim
                } else {
                    shade(self.edge, 0.70)
                });
            }
            if (2.11..2.25).contains(&y) && a < 1.74 {
                return Some(self.trim);
            }
            if (0.72..1.69).contains(&a) && (y - 1.68).abs() < 0.050 {
                return Some(dark);
            }
        }
        if self.id == "field_coat" {
            // Cartridge bellows and a corduroy collar put utility ahead of formal lapels.
            if (5.00..5.38).contains(&y) && a < 1.42 {
                return Some(self.trim);
            }
            if let Some(c) = self.pocket(a - 1.12, y - 3.84, 0.56, 0.68, true) {
                return Some(c);
            }
            if let Some(c) = self.pocket(a - 1.18, y - 1.64, 0.62, 0.82, true) {
                return Some(c);
            }
        }
        if duffle && (1.12..4.8).contains(&y) && a < 0.78 {
            let d = (y - 0.39).rem_euclid(0.92) - 0.46;
            if (a - 0.54).hypot(d) < 0.16 {
                return Some(dark);
            }
            if a < 0.56 && d.abs() < 0.04 {
                return Some(pale);
            }
            if (x - 0.21 + d * 0.25).abs() < 0.08 && d.abs() < 0.23 {
                return Some(self.trim);
            }
        }
        if guild && y > 0.63 {
            let line = 0.5 + 0.24 * (y - 2.8).max(0.);
            let d = (a - line).abs();
            if d < 0.14 {
                return Some(
                    if d > 0.106 || ((y * 12.).sin() * 0.077 - a + line).abs() < 0.027 {
                        self.trim
                    } else {
                        dark
                    },
                );
            }
            if a < 0.5 && ((y - 1.29).abs() < 0.21 || (y - 2.01).abs() < 0.16) {
                return Some(self.trim);
            }
            if x > 0.59 {
                let r = (x - 0.99).hypot(y - 3.95);
                if (r - 0.32).abs() < 0.043
                    || r < 0.08
                    || (r < 0.34 && ((x - 0.99).abs() - (y - 3.95).abs()).abs() < 0.027)
                {
                    return Some(self.trim);
                }
            }
        }
        if double || self.id == "power_blazer" {
            let dx = a - if double { 0.63 } else { 0.41 };
            if (0.85..3.94).contains(&y) {
                let dy = (y - 0.81).rem_euclid(0.90) - 0.45;
                if let Some(c) = button(dx, dy, if double { 0.134 } else { 0.094 }, self.trim) {
                    return Some(c);
                }
            }
        }
        if work {
            let seam = (y - 4.83 - 0.19 * a).abs();
            if seam < 0.06 {
                return Some(if seam > 0.026 && stitch(x) {
                    self.trim
                } else {
                    self.edge
                });
            }
            if let Some(c) = self.pocket(a - 0.98, y - 4.49, 0.47, 0.91, true) {
                return Some(c);
            }
            if self.id == "yard_jacket" {
                if x > 0.4 && (2.88..3.39).contains(&y) && a < 1.51 {
                    return Some(if (x * 35.).sin() > 0.67 && y > 3.17 {
                        dark
                    } else {
                        self.trim
                    });
                }
                if let Some(c) = self.pocket(a - 1.01, y - 2.55, 0.58, 1.23, false) {
                    return Some(c);
                }
            } else {
                let d = (a - 0.42 - 0.16 * (y - 0.7)).abs();
                if y < 3.63 && d < 0.052 {
                    return Some(if d > 0.021 && stitch(y) {
                        self.trim
                    } else {
                        dark
                    });
                }
            }
        }
        if lab || self.id == "cord_jacket" || duffle {
            if lab && x > 0.56 && x < 1.44 {
                for i in 0..3 {
                    if (x - 0.8 - 0.16 * i as f32).abs() < 0.054
                        && y > 4.14
                        && y < 4.67 - 0.11 * i as f32
                    {
                        return Some(if i == 0 { self.trim } else { dark });
                    }
                }
                if let Some(c) = self.pocket(x - 1., y - 4.13, 0.43, 0.82, false) {
                    return Some(c);
                }
            }
            if let Some(c) = self.pocket(a - 1.05, y - 2.58, 0.57, 1.32, !lab) {
                return Some(c);
            }
        }
        let start = if double { 1.64 } else { 2.38 };
        let lapel = (y - start) * 0.216;
        let width = if matches!(
            self.id,
            "power_blazer" | "pea_coat" | "cord_jacket" | "hacking_jacket"
        ) {
            0.21
        } else {
            0.132
        };
        if (start..5.83).contains(&y) && a > lapel && a < lapel + (y - start) * width {
            let notch = (y - 5.03 + (a - 0.8) * 0.52).abs();
            if notch > 0.071 || a < lapel + 0.125 {
                return Some(if a - lapel < 0.035 {
                    self.trim
                } else {
                    self.edge
                });
            }
        }
        if !double && !duffle && !guild && y < 3.4 && y > 0.73 {
            let dy = (y - 0.6).rem_euclid(0.74) - 0.37;
            if let Some(c) = button(x, dy, 0.079, self.trim) {
                return Some(c);
            }
        }
        if a < 0.032 && y < 3.2 {
            return Some(dark);
        }
        None
    }

    fn drawstring(&self, x: f32, y: f32, eyelet: f32) -> Option<Tint> {
        let drop = 5.24 - y;
        let length = if x > 0. { 1.32 } else { 1.15 };
        let dx = x.abs() - eyelet + 0.08 * drop - 0.042 * (drop * 4.1).sin();
        let ring = dx.hypot(drop);
        if ring < 0.093 {
            return Some(if ring < 0.058 {
                shade(self.base, 0.28)
            } else {
                self.trim
            });
        }
        if (0.0..length).contains(&drop) && dx.abs() < 0.043 {
            return Some(if length - drop < 0.14 {
                shade(self.trim, 0.54)
            } else if dx > 0.021 {
                shade(self.base, 0.52)
            } else {
                self.trim
            });
        }
        None
    }

    pub(super) fn sleeve(&self, t: f32) -> Option<Tint> {
        let pale = [0.97, 0.90, 0.77];
        if outerwear::open(self.id) {
            // The sleeve tile wraps all the way around the arm. Repeated bands
            // here therefore read as cuffs or embroidered rings from every view.
            match self.id {
                "festival_denim" if t > 0.68 => {
                    return Some(if t < 0.72 || t > 0.96 { shade(self.base, 0.58) } else { self.edge });
                }
                "pearl_cardigan" if (0.72..0.93).contains(&t) => {
                    let rib = ((t - 0.72) * 92.).cos();
                    return Some(if rib > 0.44 {
                        shade(self.trim, 0.78)
                    } else if rib < -0.62 {
                        shade(self.edge, 0.73)
                    } else {
                        shade(self.base, 0.91)
                    });
                }
                "primrose_cardigan" if (0.26..0.82).contains(&t) => {
                    let flower = (t - 0.29).rem_euclid(0.18);
                    return Some(if flower < 0.042 || (0.085..0.113).contains(&flower) {
                        self.trim
                    } else if (0.046..0.064).contains(&flower) {
                        shade(self.edge, 1.15)
                    } else {
                        shade(self.trim, 0.49)
                    });
                }
                "petal_bolero" if (0.68..0.92).contains(&t) => {
                    let scallop = ((t - 0.68) * 35.).cos();
                    return Some(if scallop > 0.56 {
                        self.trim
                    } else if scallop > 0.18 {
                        shade(self.trim, 0.57)
                    } else {
                        shade(self.edge, 0.94)
                    });
                }
                "gala_bolero" if (0.45..0.90).contains(&t) => {
                    let tile = (t - 0.45).rem_euclid(0.15);
                    return Some(if tile < 0.018 || (tile - 0.075).abs() < 0.014 {
                        self.trim
                    } else if (tile - 0.037).abs() < 0.020 {
                        shade(self.trim, 0.60)
                    } else {
                        shade(self.edge, 0.82)
                    });
                }
                "courier_hoodie" if (0.24..0.91).contains(&t) => {
                    // Twin stitched lines around the folded join.
                    return Some(if (t - 0.35).abs() < 0.026 || (t - 0.78).abs() < 0.026 {
                        self.trim
                    } else {
                        shade(self.base, 0.74 + 0.06 * (t * 92.).cos())
                    });
                }
                "harbor_hoodie" if (0.28..0.81).contains(&t) => {
                    return Some(if (0.47..0.62).contains(&t) {
                        self.trim
                    } else {
                        self.edge
                    });
                }
                "lilac_hoodie" if (0.18..0.85).contains(&t) => {
                    return Some(if (0.32..0.69).contains(&t) {
                        self.edge
                    } else {
                        self.trim
                    });
                }
                "campus_hoodie" if (0.20..0.87).contains(&t) => {
                    return Some(if (0.45..0.61).contains(&t) {
                        pale
                    } else {
                        self.trim
                    });
                }
                "engineer_coat" if (0.61..0.93).contains(&t) => {
                    // Heavy navy cuff with a brass service tab and stitch line.
                    return Some(if (t - 0.78).abs() < 0.024 {
                        self.trim
                    } else if (t - 0.64).rem_euclid(0.072) < 0.013 {
                        shade(self.edge, 0.56)
                    } else {
                        shade(self.base, 0.67)
                    });
                }
                "clinic_coat" if (0.68..0.93).contains(&t) => {
                    return Some(if (t - 0.70).abs() < 0.026 {
                        self.trim
                    } else {
                        shade(pale, 1.03)
                    });
                }
                "studio_smock" if (0.55..0.93).contains(&t) => {
                    let splash = (t - 0.58).rem_euclid(0.115);
                    return Some(if splash < 0.031 {
                        self.trim
                    } else if (0.055..0.073).contains(&splash) {
                        pale
                    } else {
                        shade(self.base, 0.74)
                    });
                }
                _ => {}
            }
            if self.id == "campus_cardigan" && (0.16..0.28).contains(&t) && (t - 0.22).abs() > 0.015
            {
                return Some(self.trim);
            }
            if self.id == "marina_cardigan"
                && (0.12..0.35).contains(&t)
                && (t - 0.12).rem_euclid(0.14) < 0.067
            {
                return Some(self.trim);
            }
            return None;
        }
        // HIGH cuts never enter the open-sleeve branch above. Keep their
        // dedicated cuffs and paneling ahead of the shared fastened cuff.
        match self.id {
            "playground_hoodie" if t > 0.74 => {
                return Some(if ((t - 0.74) * 58.).cos() > 0.18 {
                    self.trim
                } else {
                    shade(self.edge, 0.70)
                });
            }
            "arcade_anorak" if (0.20..0.88).contains(&t) => {
                return Some(if (0.44..0.51).contains(&t) {
                    pale
                } else if t < 0.48 {
                    self.trim
                } else {
                    self.edge
                });
            }
            "summit_parka" if t > 0.31 => {
                let baffle = (t - 0.31).rem_euclid(0.13);
                return Some(if baffle < 0.018 {
                    shade(self.edge, 0.56)
                } else if t > 0.78 {
                    self.trim
                } else {
                    shade(self.base, 0.92)
                });
            }
            "moto_jacket" if t > 0.68 => {
                return Some(if (t - 0.76).abs() < 0.025 {
                    self.trim
                } else {
                    shade(self.edge, 0.72)
                });
            }
            "fleece_jacket" if t > 0.57 => {
                return Some(if (t - 0.66).rem_euclid(0.13) < 0.030 {
                    self.trim
                } else {
                    shade(self.base, 0.79)
                });
            }
            _ => {}
        }
        // Tailored short coats share the suit sleeve mesh, but retain small
        // cuff signatures so their identity carries around the arm as well.
        match self.id {
            "hacking_jacket" if (0.80..0.96).contains(&t) => {
                if (t - 0.81).rem_euclid(0.066) < 0.019 {
                    return Some(self.trim);
                }
            }
            "dinner_jacket" if t > 0.73 => {
                return Some(if (t - 0.77).abs() < 0.041 {
                    self.edge
                } else {
                    shade(self.trim, 0.62)
                });
            }
            "regatta_blazer" if (0.18..0.91).contains(&t) => {
                let stripe = (t + 0.04).rem_euclid(0.23);
                return Some(if stripe < 0.071 {
                    self.trim
                } else {
                    shade(self.base, 0.94)
                });
            }
            "club_blazer" if t > 0.70 => {
                return Some(if (t - 0.76).abs() < 0.025 || (t - 0.87).abs() < 0.018 {
                    self.trim
                } else {
                    shade(self.edge, 0.76)
                });
            }
            "mod_blazer" if t > 0.76 => {
                return Some(if (t - 0.80).abs() < 0.018 {
                    self.trim
                } else {
                    shade(self.edge, 0.84)
                });
            }
            "bellhop_jacket" if t > 0.61 => {
                let braid = (t - 0.65).rem_euclid(0.084);
                return Some(if braid < 0.019 || (0.040..0.053).contains(&braid) {
                    self.trim
                } else {
                    shade(self.edge, 0.73)
                });
            }
            _ => {}
        }
        if t > 0.84 {
            let d = (t - 0.84) * 6.25;
            if (d - 0.24).abs() < 0.067 || (d - 0.56).abs() < 0.064 {
                return Some(self.trim);
            }
            return Some(shade(self.edge, 0.9 + 0.12 * (d * 31.).cos()));
        }
        match self.id {
            "letter_jacket" => Some(self.trim),
            "track_jacket" if (0.14..0.43).contains(&t) => Some(if (0.23..0.31).contains(&t) {
                pale
            } else {
                self.trim
            }),
            "windbreaker" if (0.13..0.65).contains(&t) => {
                Some(if t > 0.56 { pale } else { self.trim })
            }
            "guild_coat" if t > 0.73 => Some(self.trim),
            "yard_jacket" if (0.51..0.58).contains(&t) => Some(self.trim),
            "cropped_denim" if t > 0.75 => Some(if (t - 0.83).abs() < 0.024 {
                self.trim
            } else {
                shade(self.edge, 0.80)
            }),
            "safari_jacket" if (0.61..0.91).contains(&t) => Some(if (t - 0.76).abs() < 0.030 {
                self.trim
            } else {
                shade(self.base, 0.78)
            }),
            "rain_mac" if (0.58..0.91).contains(&t) => Some(if (t - 0.76).abs() < 0.025 {
                self.trim
            } else {
                shade(self.edge, 0.79)
            }),
            "field_coat" if (0.64..0.93).contains(&t) => {
                Some(if (t - 0.79).rem_euclid(0.10) < 0.021 {
                    self.trim
                } else {
                    shade(self.base, 0.72)
                })
            }
            _ => None,
        }
    }
}

// Project along the arm in its neutral A pose, then follow the final cloth
// normals. The same mesh carries the chest and sleeve art in one draw.
pub(super) fn sleeves(panel: &mut NativePart, cloth: &mut NativePart, neutral: &[[f32; 3]], id: &str) {
    use bevy::prelude::Vec3;
    let extent = if outerwear::fastened(id) { 3.64 } else { 3.77 };
    let bound = outerwear::bound_cuffs(id);
    let progress = |i: usize| {
        let [x, y, z] = neutral[i];
        if bound {
            return z;
        }
        ((x.abs() - 1.92) * 0.55 + (5.1 - y) * 0.61 + (z - 0.22) * 0.50) / extent
    };
    // Varsity sleeves are opaque from shoulder to cuff. Give the panel
    // those faces outright so a flexed elbow cannot expose the red shell.
    // Shared armhole positions and bindings keep the seam welded in motion.
    let vest = panel.material["coatCut"].is_string();
    let inset = id == "letter_jacket" || vest;
    let mut normals = if inset { Vec::new() } else { vec![Vec3::ZERO; neutral.len()] };
    let mut mapped = vec![u32::MAX; neutral.len()];
    let rows = coverage(id, &panel.material);
    let uv = |i: usize| {
        [
            progress(i).clamp(0.008, 0.992),
            // Leave room for a smooth armhole binding inside the transferred
            // faces. Using triangle edges directly makes a sawtooth seam.
            (FRONT as f32 + if vest {
                6. + 52. * ((neutral[i][0].abs() - 1.68) / 0.59).clamp(0., 1.)
            } else { 32. }) / TOTAL as f32,
        ]
    };
    let mut keep = 0;
    for start in (0..cloth.indices.len()).step_by(3) {
        let ix = [0, 1, 2].map(|k| cloth.indices[start + k] as usize);
        let outside = if vest {
            ix.iter().all(|&i| neutral[i][0].abs() < 1.88)
                || ix.iter().any(|&i| neutral[i][1] < 1.85)
        } else {
            ix.iter().any(|&i| {
                neutral[i][0].abs() < (if bound { 2.12 } else { 1.94 }) || neutral[i][1] < 1.85
            })
        };
        if outside {
            if inset {
                cloth.indices.copy_within(start..start + 3, keep);
                keep += 3;
            }
            continue;
        }
        if !inset {
            let [a, b, c] = ix.map(|i| Vec3::from_array(cloth.positions[i]));
            let n = (b - a).cross(c - a);
            for i in ix {
                normals[i] += n;
            }
            if !touches_art(rows, ix.map(uv)) {
                continue;
            }
        }
        for i in ix {
            if mapped[i] == u32::MAX {
                mapped[i] = panel.positions.len() as u32;
                panel.positions.push(cloth.positions[i]);
                panel.uvs.push(uv(i));
                panel.refs.push(cloth.refs[i]);
                panel.ref_weights.push(cloth.ref_weights[i]);
            }
            panel.indices.push(mapped[i]);
        }
    }
    if inset {
        cloth.indices.truncate(keep);
        return;
    }
    // The returned fold has opposite winding to the sleeve tube. Place
    // the embroidered band on the outside of that folded surface.
    let lift = if bound { -0.021 } else { 0.021 };
    for (i, index) in mapped
        .into_iter()
        .enumerate()
        .filter(|(_, j)| *j != u32::MAX)
    {
        let p = &mut panel.positions[index as usize];
        *p = (Vec3::from_array(*p) + normals[i].normalize_or_zero() * lift).to_array();
    }
}
