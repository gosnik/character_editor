//! Knitwear overlays for the long uniform-shirt block.  The woven material
//! remains underneath; these marks provide collars, ribs and garment-specific
//! construction while following the projected front-panel coordinates.
use super::*;

impl Finish<'_> {
    pub(super) fn pullover(&self, x: f32, y: f32) -> Option<Tint> {
        let a = x.abs();
        let dark = shade(self.base, 0.52);
        let rib = |d: f32| shade(self.edge, 0.88 + 0.15 * (d * 67.).cos());
        let stitch = |d: f32| (d * 48.).sin() > 0.;
        let body = a < 1.58 && (1.29..5.91).contains(&y);

        // Each pullover is deliberately given a dense, low waist rib.  It
        // catches light independently of the textile and anchors the design
        // to the long-shirt block rather than reading as a printed top.
        if body && (1.30..1.91).contains(&y) {
            return Some(rib(x + y * 0.13));
        }

        match self.id {
            "sunset_knit" => {
                // Follow the round neckline with two fine welts. Narrow
                // raised ribs run down the centre and fan out at the bust.
                let neck = y - 5.22 - 0.72 * a * a;
                if a < 1.12 && neck > -0.23 {
                    return Some(if (-0.19..-0.14).contains(&neck) {
                        self.trim
                    } else {
                        rib(x + neck * x * 0.33)
                    });
                }
                if body {
                    let dart = (1. - ((y - 4.02) / 2.1).powi(2)).max(0.);
                    let u = (x / (1. + 0.12 * dart)).rem_euclid(0.15);
                    if u < 0.058 {
                        return Some(shade(self.base, 0.93 + 0.18 * (u * 56.).cos()));
                    }
                }
                return None;
            }
            "porch_knit" | "scholar_knit" => {
                // An ivory plaid shirt shows only through the deep V and at
                // its folded collar.  The tiny broken grid keeps it readable
                // at character-editor distance without overwhelming olive.
                let v = y - if self.id == "porch_knit" { 4.96 } else { 4.78 } - 0.89 * a;
                if a < 0.86 && v > 0. {
                    let plaid =
                        (x * 18.).rem_euclid(1.) < 0.055 || (y * 15.).rem_euclid(1.) < 0.048;
                    return Some(if plaid {
                        shade(self.edge, 0.61)
                    } else {
                        shade(self.trim, 1.08)
                    });
                }
                if (-0.19..0.02).contains(&v) && a < 1.03 {
                    return Some(if v > -0.04 { dark } else { rib(x) });
                }
                if body && (a - 1.42).abs() < 0.026 && (1.65..4.48).contains(&y) && stitch(y) {
                    return Some(shade(self.edge, 0.78));
                }
            }
            "links_knit" => {
                // Diamond fields stop below the polo collar.  Alternating
                // trim/edge centres preserve the argyle effect in both finish
                // modes, rather than introducing fixed golfing colours.
                if body && (1.67..4.83).contains(&y) && a < 1.38 {
                    let cell_x = (x / 0.68).rem_euclid(1.) - 0.5;
                    let cell_y = ((y - 3.23) / 0.75).rem_euclid(1.) - 0.5;
                    let diamond = cell_x.abs() + cell_y.abs();
                    if (diamond - 0.48).abs() < 0.040 {
                        return Some(self.trim);
                    }
                    if diamond < 0.38 {
                        return Some(
                            if ((x / 0.68).floor() as i32 + ((y - 3.23) / 0.75).floor() as i32) & 1
                                == 0
                            {
                                shade(self.edge, 1.12)
                            } else {
                                shade(self.base, 1.12)
                            },
                        );
                    }
                }
                // The polo collar is a two-piece turned collar with a short
                // button stand left visible under the V-shaped knit opening.
                let collar = (y - 5.31 + 0.31 * (a - 0.39).abs()).abs();
                if a < 1.02 && (5.06..5.62).contains(&y) && collar < 0.078 {
                    return Some(if collar < 0.022 {
                        dark
                    } else {
                        shade(self.trim, 1.05)
                    });
                }
                if a < 0.055 && (4.82..5.31).contains(&y) {
                    if let Some(c) =
                        button(x, (y - 4.87).rem_euclid(0.23) - 0.115, 0.042, self.edge)
                    {
                        return Some(c);
                    }
                    return Some(shade(self.trim, 0.84));
                }
            }
            "cricket_knit" => {
                // Twin contrast lines follow the V all the way down to the
                // chest, then reappear as the traditional striped waistband.
                let v = y - 4.86 - 0.78 * a;
                if a < 1.07 && (-0.115..0.070).contains(&v) {
                    return Some(if v > 0.020 || v < -0.072 {
                        self.trim
                    } else {
                        self.edge
                    });
                }
                if body && (1.91..2.19).contains(&y) {
                    let band = (y - 1.93).rem_euclid(0.118);
                    return Some(if band < 0.043 { self.trim } else { rib(x) });
                }
                let collar = (y - 5.36 + 0.34 * (a - 0.35).abs()).abs();
                if a < 0.96 && (5.12..5.66).contains(&y) && collar < 0.073 {
                    return Some(if collar < 0.022 {
                        dark
                    } else {
                        shade(self.trim, 1.12)
                    });
                }
            }
            "fjord_knit" => {
                // A compact Nordic yoke: stars are built from a central cross
                // and four diagonals, then framed by two fine pattern rings.
                if body && (4.42..5.42).contains(&y) && a < 1.48 {
                    let sx = (x / 0.43).rem_euclid(1.) - 0.5;
                    let sy = ((y - 4.91) / 0.36).rem_euclid(1.) - 0.5;
                    let star =
                        sx.abs().min(sy.abs()) < 0.045 || (sx.abs() - sy.abs()).abs() < 0.040;
                    if star && sx.abs() + sy.abs() < 0.57 {
                        return Some(self.trim);
                    }
                    if (y - 4.48).abs() < 0.034 || (y - 5.36).abs() < 0.034 {
                        return Some(shade(self.edge, 0.82));
                    }
                }
                if body && (a - 1.44).abs() < 0.030 && (1.71..4.27).contains(&y) {
                    return Some(rib(y));
                }
            }
            "harbour_knit" => {
                // Horizontal Breton stripes are supplied by the wrapping
                // textile pass.  Reserve this projected pass for shoulder
                // buttons, side rib and waistband so the chest stays clean.
                if (5.03..5.59).contains(&y) && (0.92..1.47).contains(&a) {
                    let row = (a - 0.98).rem_euclid(0.18) - 0.09;
                    if let Some(c) = button(row, y - 5.28, 0.056, self.trim) {
                        return Some(c);
                    }
                }
                if body && (a - 1.43).abs() < 0.027 && (1.62..5.21).contains(&y) {
                    return Some(rib(y));
                }
            }
            "campus_crew" => {
                // A ribbed crew neck with a triangular stretch insert and
                // twin rows of topstitching along the raglan seams.
                let neck = y - 5.61 - 0.52 * a * a;
                if a < 1.02 && neck > -0.04 {
                    return Some(if neck > 0.074 {
                        self.trim
                    } else if neck < 0. {
                        dark
                    } else {
                        rib(x)
                    });
                }
                let gusset = y - 4.96 - 1.55 * a;
                if a < 0.47 && gusset > 0. {
                    return Some(if gusset < 0.048 && stitch(y) {
                        shade(self.base, 1.52)
                    } else {
                        shade(self.base, 0.80 + 0.08 * (x * 71.).cos())
                    });
                }
                let seam = (a - 0.75 - 0.59 * (5.88 - y)).abs();
                if (4.36..5.9).contains(&y) && seam < 0.056 {
                    return Some(if seam < 0.017 { dark } else if stitch(y) {
                        shade(self.base, 1.31)
                    } else {
                        self.base
                    });
                }
            }
            "maple_knit" => {
                // Repeating cables run beneath a small maple-leaf yoke; the
                // central henley uses toggle-like broad, warm buttons.
                if body && (1.66..4.72).contains(&y) && a < 1.34 {
                    let lane = (a - 0.33).rem_euclid(0.48) - 0.24;
                    let twist = 0.080 * (y * 5.9).sin();
                    if (lane.abs() - twist.abs()).abs() < 0.037 {
                        return Some(shade(
                            self.base,
                            if lane * twist > 0. { 1.17 } else { 0.76 },
                        ));
                    }
                }
                if (4.53..5.10).contains(&y) && a < 0.92 {
                    let lx = a - 0.46;
                    let ly = y - 4.78;
                    if lx.abs() + ly.abs() * 0.86 < 0.19
                        || (lx.abs() < 0.052 && (ly + 0.17).abs() < 0.25)
                    {
                        return Some(self.trim);
                    }
                }
                if a < 0.105 && (4.35..5.17).contains(&y) {
                    if let Some(c) =
                        button(x, (y - 4.43).rem_euclid(0.29) - 0.145, 0.081, self.trim)
                    {
                        return Some(c);
                    }
                    return Some(if a > 0.071 {
                        dark
                    } else {
                        shade(self.base, 0.88)
                    });
                }
            }
            _ => return None,
        }
        None
    }
}
