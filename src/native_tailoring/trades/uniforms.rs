//! Uniform panels in neutral shirt coordinates. The two shoulder straps and
//! waist ties run continuously between the front and rear UV islands.
use super::*;

impl Finish<'_> {
    fn kerchief(&self, x: f32, y: f32) -> Option<Tint> {
        if self.hide_kerchief {
            return None;
        }
        let colour = if self.id == "inn_apron" {
            // The inn bib keeps its own dark-sage neckerchief; this is
            // deliberately separate from the brass embroidery and hardware.
            [0.24, 0.34, 0.25]
        } else {
            self.trim
        };
        let a = x.abs();
        let fold = y - 5.06 - 0.74 * a;
        if a < 0.79 && fold.abs() < 0.14 {
            return Some(shade(colour, 0.9 + fold * 1.9));
        }
        if (y - 5.07).abs() + a * 0.83 < 0.21 {
            return Some(shade(colour, 1.12 + x));
        }
        let drop = 5.05 - y;
        if drop > 0. && drop < 0.58 + x * 0.4 && (a - drop * 0.44).abs() < 0.12 {
            return Some(shade(colour, 0.79 + 0.34 * (x * 21.).sin()));
        }
        None
    }

    pub(super) fn apron(&self, x: f32, y: f32, back: bool, plain: bool) -> Option<Tint> {
        let a = x.abs();
        let smith = self.id == "forge_apron";
        let inn = self.id == "inn_apron";
        let bakery = self.id == "bakery_apron";
        let cafe = self.id == "cafe_apron";
        let flowers = self.id == "florist_apron";
        let strap = if inn {
            0.74
        } else if bakery {
            0.86
        } else if cafe {
            0.96
        } else if smith {
            0.7
        } else {
            0.82
        };
        let band = if inn {
            0.135
        } else if bakery {
            0.16
        } else if smith {
            0.10
        } else if cafe {
            0.21
        } else {
            0.13
        };
        let dy = y - 2.15;
        if !plain && !back && !flowers && !cafe && !bakery {
            if let Some(t) = self.kerchief(x, y) {
                return Some(t);
            }
        }
        if back && !smith && !inn && !plain {
            // Double-loop bow and hanging ties.
            if a + dy.abs() < 0.19 {
                return Some(shade(self.edge, 1.18));
            }
            if (a - 0.35).hypot(dy * 1.28) < 0.29 && dy.abs() < 0.11 + 0.32 * a {
                return Some(shade(self.base, 0.85 + dy * 0.65));
            }
            if dy < 0. && dy > -0.65 && (a + dy * 0.49).abs() < 0.13 {
                return Some(self.edge);
            }
        }
        if dy.abs() < 0.15 {
            return Some(if plain {
                self.base
            } else if dy.abs() > 0.115 {
                self.trim
            } else {
                self.edge
            });
        }
        if y < 2. {
            // The shirt tails overlap the skirt's first rings. Carry the
            // apron colour down to the tucked edge below the tie.
            if back || smith || inn || plain {
                return None;
            }
            let width = if bakery {
                1.03
            } else if flowers {
                1.08
            } else if cafe {
                0.88
            } else {
                0.97
            };
            return (a < width).then_some(if a > width - 0.044 {
                self.edge
            } else {
                self.base
            });
        }
        let path = if back && inn {
            ((y - 4.20) * 0.78).abs().min(strap)
        } else if back && !cafe {
            ((y - 3.98) * 0.69).abs().min(strap)
        } else {
            strap
        };
        let d = (a - path).abs();
        let upper = if inn {
            4.52 - 0.08 * (a * 7.).cos()
        } else if bakery {
            4.34 + 0.06 * (a * 13.).cos()
        } else if cafe {
            4.42 + 0.07 * (a * 21.).cos()
        } else if flowers {
            4.03 + 0.24 * x
        } else if smith {
            4.61
        } else {
            4.34 - 0.18 * (a * 3.).cos()
        };
        let width = strap + band + 0.44 * ((upper - y) / 1.65).clamp(0., 1.);
        if !back && y < upper && a < width {
            if plain {
                return Some(self.base);
            }
            if let Some(t) = button(a - strap, y - upper + 0.16, 0.081, self.trim) {
                return Some(t);
            }
            if upper - y < 0.065 || width - a < 0.05 {
                return Some(self.edge);
            }
            if (upper - y - 0.113).abs() < 0.016 && (x * 65.).cos() > -0.22 {
                return Some(self.trim);
            }
            if inn {
                // Rolled leather bib, side buckles, and a gold crossed
                // spoon-and-fork crest over the heart.
                if (a - 0.75).abs() < 0.085 && (y - 4.11).abs() < 0.075 {
                    if (a - 0.75).abs() < 0.040 && (y - 4.11).abs() < 0.038 {
                        return Some(shade(self.trim, 1.08));
                    }
                    return Some(self.edge);
                }
                // Rotate into the local axes of each utensil. Keep the
                // spaces between the fork tines wide enough for the atlas.
                let v = y - 3.52;
                for sign in [-1., 1.] {
                    let along = 0.72 * v + sign * 0.694 * x;
                    let across = (0.72 * x - sign * 0.694 * v).abs();
                    let handle =
                        (-0.69..0.40).contains(&along) && across < 0.043 + 0.04 * (-along).max(0.);
                    let tip = if sign < 0. {
                        (across / 0.157).hypot((along - 0.52) / 0.21) < 1.
                    } else {
                        (0.31..0.72).contains(&along)
                            && across < 0.168
                            && (along < 0.46 || across < 0.032 || across > 0.108)
                    };
                    if handle || tip {
                        return Some(shade(self.trim, 1.05 + 0.10 * v));
                    }
                }
                if (y - 2.79 - a * a * 0.36).abs() < 0.033 && a < 0.50 {
                    return Some(self.trim);
                }
                if y < 3.16 && (a - 0.62).abs() < 0.025 {
                    return Some(shade(self.edge, 0.82));
                }
            } else if bakery {
                // Floury ticking is intentionally uneven, with paired wheat
                // sprigs rather than the generic single apron motif.
                let stripe = ((x * 8.5 + 0.18 * (y - 3.2)).round() as i32).rem_euclid(3) == 0;
                for side in [-1., 1.] {
                    let stem = x - side * (0.39 + 0.13 * (3.60 - y));
                    let grain = (stem.abs() - 0.066).hypot((y - 3.52).rem_euclid(0.18) - 0.09);
                    if (3.05..3.92).contains(&y) && (stem.abs() < 0.018 || grain < 0.055) {
                        return Some(self.trim);
                    }
                }
                if stripe && y < 4.10 && a < width - 0.08 {
                    return Some(shade(self.base, 0.8));
                }
                if (y - 2.70).abs() < 0.028 && a < width - 0.10 {
                    return Some(self.edge);
                }
            } else if smith {
                // Leather tool loops, brass rivets and a pencil.
                if (x + 0.46).abs() < 0.055 && (3.32..4.11).contains(&y) {
                    return Some(self.trim);
                }
                if x < 0.
                    && let Some(t) = self.pocket(x + 0.46, y - 3.67, 0.38, 0.8, false)
                {
                    return Some(t);
                }
                if x > 0. && (y - 3.18).abs() < 0.2 && x < 0.95 {
                    let dx = (x - 0.12).rem_euclid(0.35);
                    if let Some(t) = button(dx - 0.055, y - 3.18, 0.05, self.trim) {
                        return Some(t);
                    }
                    return Some(shade(self.base, 0.95 - 0.31 * (18. * dx).cos()));
                }
            } else if flowers {
                for (cx, cy, r) in [(-0.33, 3.38, 0.18), (0.05, 3.52, 0.23), (0.41, 3.31, 0.17)] {
                    let (u, v) = (x - cx, y - cy);
                    let radius = u.hypot(v);
                    if radius < r * 0.34 {
                        return Some(self.edge);
                    }
                    if radius < r * (0.8 + 0.2 * (v.atan2(u) * 6.).cos()) {
                        return Some(self.trim);
                    }
                    if v < 0. && y > 2.73 && (u - 0.38 * cx * v).abs() < 0.027 {
                        return Some([0.16, 0.38, 0.21]);
                    }
                }
                if let Some(t) = self.pocket(x, y - 2.95, 0.71, 0.77, false) {
                    return Some(t);
                }
            } else if cafe {
                if (a - 0.72 + 0.075 * (4.3 - y)).abs() < 0.031 {
                    return Some(self.edge);
                }
                if let Some(t) = button(x, (y - 2.6).rem_euclid(0.48) - 0.24, 0.066, self.trim) {
                    return Some(t);
                }
            } else {
                // Embroidered wheat stalks.
                let u = a - 0.34 + 0.20 * (3.7 - y);
                if (2.73..3.67).contains(&y)
                    && (u.abs() < 0.022
                        || (y > 3.0
                            && (u.abs() - 0.089)
                                .hypot((y - u.abs() * 0.9).rem_euclid(0.19) - 0.095)
                                < 0.081))
                {
                    return Some(self.trim);
                }
            }
            return Some(self.base);
        }
        if d < band {
            return Some(if !plain && d > band - 0.035 {
                self.edge
            } else {
                self.base
            });
        }
        None
    }

    pub(super) fn uniform(&self, x: f32, y: f32, back: bool, plain: bool) -> Option<Tint> {
        let a = x.abs();
        let signal = self.id == "signal_shirt";
        let chef = self.id == "chef_jacket";
        let patrol = self.id == "patrol_shirt";
        let shoulder = ((y - 3.55) / 1.25).clamp(0., 1.);
        let width = 1.78 - shoulder * if signal { 0.60 } else { 0.31 };
        let neck = if back {
            5.44 + 0.68 * a * a
        } else if signal {
            3.87 + 1.88 * a
        } else {
            5.10 + 0.68 * a
        };
        if !back
            && chef
            && !plain
            && let Some(t) = self.kerchief(x, y)
        {
            return Some(t);
        }
        if y < 1.61 || y > neck || a > width {
            return None;
        }
        if plain {
            return Some(self.base);
        }
        if signal {
            let line = (a - 0.79 - 0.06 * (y - 4.)).abs();
            if (y - 2.54).abs() < 0.14 || (y - 3.05).abs() < 0.14 || (y > 3. && line < 0.126) {
                return Some(shade(self.trim, if line < 0.035 { 1.14 } else { 0.96 }));
            }
            if a > width - 0.064 || y > neck - 0.09 || (!back && a < 0.077) || y < 1.74 {
                return Some(self.edge);
            }
            if !back && let Some(t) = self.pocket(x - 0.69, y - 4.21, 0.39, 0.76, false) {
                return Some(t);
            }
            return Some(self.base);
        }
        if y > neck - 0.095 || y < 1.70 {
            return Some(self.edge);
        }
        if back {
            let seam = y - 4.36 - 0.12 * a;
            if seam.abs() < 0.03 {
                return Some(self.edge);
            }
            if !chef && (y - 2.37).abs() < 0.093 && a < 1.07 {
                if let Some(t) = button(a - 0.95, y - 2.37, 0.063, self.trim) {
                    return Some(t);
                }
                return Some(self.edge);
            }
            return Some(self.base);
        }
        if !chef && y > 5.14 - 0.22 * a && y < 5.39 - 0.22 * a && a > 0.79 {
            if let Some(t) = button(a - 0.94, y - 5.06, 0.073, self.trim) {
                return Some(t);
            }
            return Some(self.edge);
        }
        if patrol {
            if (a - 0.13).abs() < 0.024 {
                return Some(self.edge);
            }
            if let Some(t) = button(x, (y - 1.91).rem_euclid(0.57) - 0.28, 0.067, self.trim) {
                return Some(t);
            }
            if let Some(t) = self.pocket(a - 0.82, y - 3.98, 0.445, 0.87, true) {
                return Some(t);
            }
            let (u, v) = (x - 0.82, y - 4.46);
            if u.abs() < 0.257 && v < 0.25 && v > 0.77 * u.abs() - 0.31 {
                let r = u.hypot(v);
                if r < 0.115 + 0.064 * (v.atan2(u) * 5.).sin() {
                    return Some(self.edge);
                }
                return Some(shade(self.trim, 1. + v * 0.75));
            }
            if (x + 0.82).abs() < 0.34 && (y - 4.21).abs() < 0.068 {
                return Some(self.trim);
            }
        } else {
            let row = if chef { 0.49 } else { 0.43 + 0.092 * (y - 2.) };
            if (2.0..4.83).contains(&y) {
                if let Some(t) =
                    button(a - row, (y - 2.).rem_euclid(0.57) - 0.285, 0.092, self.trim)
                {
                    return Some(t);
                }
                if !chef
                    && a < row
                    && ((y - 2.).rem_euclid(0.57) - 0.285 + 0.12 * (row - a)).abs() < 0.033
                {
                    return Some(self.trim);
                }
            }
            if chef {
                if (x - 0.72).abs() < 0.047 && y < 4.92
                    || (y - 4.92).abs() < 0.042 && x < 0.73 && x > -0.73
                {
                    return Some(self.edge);
                }
                if let Some(t) = self.pocket(x + 1.04, y - 4.40, 0.315, 0.64, false) {
                    return Some(t);
                }
            } else if (a - row - 0.17).abs() < 0.034 {
                return Some(self.edge);
            }
        }
        Some(self.base)
    }
}
