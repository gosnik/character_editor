//! Embroidery and fastenings in the neutral block's front projection.
use super::*;

impl Finish<'_> {
    pub(super) fn bodice(&self, x: f32, y: f32) -> Option<Tint> {
        let a = x.abs();
        let t = self.trim;
        match self.id {
            "regent_blouse" => {
                // Pearl placket and paired pintucks terminating at a curved yoke.
                let yoke = y - 5.16 - 0.36 * a * a;
                if yoke > 0. {
                    return Some(if yoke < 0.045 || (yoke - 0.13).abs() < 0.018 {
                        t
                    } else {
                        self.edge
                    });
                }
                if a < 0.122 {
                    return button(x, (y - 0.19).rem_euclid(0.48) - 0.24, 0.073, t)
                        .or(Some(self.edge));
                }
                let seam = (a - 0.24 - 0.037 * (y - 2.)).rem_euclid(0.19);
                if (0.24..0.94).contains(&a) && seam < 0.067 {
                    return Some(if seam < 0.031 {
                        self.edge
                    } else {
                        shade(self.base, 1.16)
                    });
                }
            }
            "matinee_blouse" => {
                let collar = ((a - 0.61) / 0.60).hypot((y - 5.59 - 0.25 * a) / 0.98);
                if collar < 1. {
                    return Some(if collar > 0.93 { shade(t, 0.78) } else { t });
                }
                if a < 0.16 {
                    return button(
                        x,
                        (y - 0.29).rem_euclid(0.62) - 0.31,
                        0.093,
                        [0.92, 0.7, 0.35],
                    )
                    .or(Some(self.edge));
                }
            }
            "sundial_blouse" => {
                let notch = (a - 0.73).abs() + 0.39 * (5.72 - y);
                if notch < 0.49 && y > 4.74 {
                    return Some(if notch > 0.44 { self.edge } else { t });
                }
                if a < 0.125 {
                    return button(x, y.rem_euclid(0.54) - 0.27, 0.076, self.base)
                        .or(Some(self.trim));
                }
                if x > 0. {
                    let dx = (x - 0.89).abs();
                    let dy = y - 4.27;
                    if dx < 0.4 && dy < 0. && dy > -0.19 + 0.27 * dx {
                        return Some(t);
                    }
                }
            }
            "lilac_blouse" => {
                let arc = y - 4.18 - 1.14 * a * a;
                if arc.abs() < 0.064 || (arc + 0.12).abs() < 0.025 {
                    return Some(t);
                }
                if a < 0.12 && (3.12..4.03).contains(&y) {
                    return button(x, (y - 0.1).rem_euclid(0.37) - 0.185, 0.084, t);
                }
            }
            "cameo_blouse" => {
                let d = (x * 1.28).hypot(y - 4.92);
                if d < 0.29 {
                    return Some(if d > 0.22 {
                        shade(t, 0.75)
                    } else {
                        shade(t, 1.32 - 1.3 * d)
                    });
                }
                let bib = y - 4.08 - a * 0.87;
                if bib > 0. && a < 1.32 {
                    return Some(if bib < 0.065 || (a * 18.).cos() > 0.79 {
                        t
                    } else {
                        self.edge
                    });
                }
                if a < 0.12 {
                    return button(x, (y + 0.2).rem_euclid(0.44) - 0.22, 0.07, t)
                        .or(Some(self.edge));
                }
            }
            "deco_blouse" => {
                let v = y - 3.58 - a * 1.19;
                if (v.abs() < 0.047 || (v - 0.21).abs() < 0.026) && a < 1.46 {
                    return Some(t);
                }
                if a + 0.67 * (y - 3.23).abs() < 0.24 {
                    return Some(t);
                }
                if y < 3.16
                    && a < 1.42
                    && (a * 26.).cos() > 0.62
                    && y < 3.16 - 0.53 * (a * 5.).sin().abs()
                {
                    return Some(t);
                }
            }
            "orchard_blouse" => {
                let bow = (a - 0.28).hypot((y - 4.89 - a * 0.23) * 1.7);
                if bow < 0.28 {
                    return Some(shade(t, 0.77 + 0.49 * a));
                }
                if a < 0.13 {
                    return button(x, (y - 0.12).rem_euclid(0.53) - 0.265, 0.086, t)
                        .or(Some(self.edge));
                }
                if (a - 0.49).abs() < 0.024 && y < 4.52 {
                    return Some(self.edge);
                }
            }
            "promenade_blouse" => {
                if y < 4.86 && a < 0.15 {
                    return button(x, (y + 0.08).rem_euclid(0.61) - 0.305, 0.078, t)
                        .or(Some(self.edge));
                }
            }
            "jive_blouse" => {
                let neck = y - 4.79 + 0.56 * a - 0.88 * a * a;
                if neck > 0. && a < 1.42 {
                    return Some(if neck < 0.12 { self.edge } else { t });
                }
                if (a - 0.7 - 0.12 * (y - 3.5)).abs() < 0.038 {
                    return Some(self.edge);
                }
                if a < 0.16 {
                    return button(x, y - 4.55, 0.125, t);
                }
            }
            "mod_blouse" => {
                // A pair of pointed collar leaves with a narrow folded edge.
                let point = 4.74 + 1.22 * (a - 0.49).abs();
                if y > point && a < 1.17 && y < 5.78 - 0.23 * a {
                    return Some(if y - point < 0.045 { shade(t, 0.76) } else { t });
                }
                if (a - 1.13).abs() < 0.035 && y < 4.14 {
                    return Some(self.edge);
                }
                if a < 0.19 && (3.42..4.89).contains(&y) {
                    return button(x, (y - 0.09).rem_euclid(0.52) - 0.26, 0.081, t);
                }
            }
            _ => {}
        }
        None
    }
    pub(super) fn yoke(&self, x: f32, y: f32) -> Option<Tint> {
        let a = x.abs();
        if self.hide_waist_trim && y > 1.49 {
            return None;
        }
        match self.id {
            "regent_skirt" => {
                if (y - 1.91).abs() < 0.21 {
                    return button(a - 0.47, y - 1.91, 0.092, [0.91, 0.68, 0.39])
                        .or(Some(self.edge));
                }
                if y < 1.7 && (a - 0.48 - 0.18 * (1.7 - y)).abs() < 0.035 {
                    return Some(self.edge);
                }
            }
            "matinee_skirt" | "sundial_skirt" => {
                let dy = y - 1.84;
                let square = self.id == "sundial_skirt";
                let rim = if square {
                    (a - 0.06).max(dy.abs())
                } else {
                    x.hypot(dy)
                };
                if (0.181..0.271).contains(&rim) || (a < 0.21 && dy.abs() < 0.025) {
                    return Some(shade([0.97, 0.74, 0.37], 1. - dy));
                }
                if dy.abs() < 0.18 {
                    return Some(if dy.abs() > 0.133 && (x * 57.).cos() > 0. {
                        self.trim
                    } else {
                        shade(self.base, 0.55)
                    });
                }
                if square && dy < -0.18 && (a - 0.98 + 0.11 * dy).abs() < 0.024 {
                    return Some(self.trim);
                }
            }
            "lilac_skirt" => {
                let dy = y - 1.94;
                if dy.abs() < 0.11 {
                    return Some(shade(self.trim, 0.87 + 0.12 * (dy * 44.).cos()));
                }
                let loop_edge = (a - 0.35).hypot((dy - 0.23 * a) * 1.84);
                if loop_edge < 0.32 {
                    return Some(shade(self.trim, 0.74 + loop_edge));
                }
            }
            "deco_skirt" => {
                let tile = (x + 0.42).rem_euclid(0.84) - 0.42;
                let d = tile.abs() + 0.51 * (y - 0.51).abs();
                if (d - 0.37).abs() < 0.046 || d < 0.125 || (y - 1.5).abs() < 0.061 {
                    return Some(self.trim);
                }
            }
            "orchard_skirt" | "jive_skirt" => {
                let dx = (a - 0.84 - 0.18 * (1.9 - y)).abs();
                if dx < 0.04 && y < 1.91 {
                    return Some(self.edge);
                }
                if self.id == "jive_skirt" {
                    // Square clasp with rounded corners, a polished rim
                    // and a short tongue across the matching cloth sash.
                    let dy = (y - 1.98).abs();
                    let rim = (a - 0.17).max(0.).hypot((dy - 0.135).max(0.));
                    if rim < 0.095 && (rim > 0.033 || (x > -0.02 && dy < 0.02)) {
                        return Some(shade(self.trim, if y > 1.98 { 1.52 } else { 1.26 }));
                    }
                    if dy < 0.16 {
                        return Some(shade(self.trim, if dy < 0.128 { 1. } else { 0.74 }));
                    }
                }
            }
            "promenade_skirt" if a < 0.15 => {
                return button(x, (y + 0.08).rem_euclid(0.61) - 0.305, 0.087, self.trim)
                    .or(Some(if a > 0.117 { self.trim } else { self.edge }));
            }
            "cameo_skirt" => {
                let drape = y - 0.64 * (a - 1.67).powi(2);
                if drape.abs() < 0.061 || (drape - 0.23).abs() < 0.026 {
                    return Some(self.trim);
                }
            }
            "mod_skirt" => {
                // The short skirt compresses the projected texture vertically.
                let r = x.hypot((y - 1.86) * 0.62);
                if (r - 0.225).abs() < 0.066 {
                    return Some(shade(self.trim, if r < 0.19 { 0.74 } else { 1. }));
                }
                if r < 0.17 && y > 1.84 && y < 1.89 && x < 0. {
                    return Some(self.trim);
                }
                if (y - 1.86).abs() < 0.16 {
                    return Some(self.edge);
                }
                if (a - 1.22 + 0.096 * y).abs() < 0.035 {
                    return Some(self.edge);
                }
            }
            "pastry_skirt" | "market_skirt" | "cafe_skirt" => {
                let market = self.id == "market_skirt";
                let cafe = self.id == "cafe_skirt";
                let width = if market {
                    1.68
                } else if cafe {
                    1.42
                } else {
                    1.54
                };
                let hem = if cafe {
                    -1.32 + 0.11 * (x * 14.).cos()
                } else if market {
                    -1.55
                } else {
                    -1.16 + 0.36 * (a / width).powi(6)
                };
                let side = width - a - 0.12 * (2.6 - y).max(0.) / 5.;
                let d = side.min(y - hem);
                if d < 0. {
                    return None;
                }
                if d < 0.047 || (d - 0.14).abs() < 0.017 {
                    return Some(self.edge);
                }
                if !cafe {
                    let dx = (a - 0.71).abs();
                    let dy = y - if market { 0.54 } else { 0.31 };
                    let border = (0.46 - dx).min(dy + 0.95 - 0.68 * dx * dx);
                    if dy <= 0. && border >= 0. {
                        if border < 0.036 || dy > -0.083 {
                            return Some(self.edge);
                        }
                        return Some(shade(self.trim, 0.91));
                    }
                }
                let fold = 0.96 + 0.04 * (x * 16.).cos();
                return Some(shade(self.trim, fold));
            }
            _ => {}
        }
        None
    }
}
