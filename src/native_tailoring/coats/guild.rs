//! A split-front waistcoat with shirt sleeves cut into the same armholes.
//! The cross-body strap sits on the uppermost cloth panel.
use super::*;

pub(in crate::native_tailoring) struct Guild {
    shirt: Tint,
    plain: bool,
    strap: bool,
}

impl Guild {
    pub(in crate::native_tailoring) fn from_material(m: &Value) -> Option<Self> {
        let cut = m["coatCut"].as_str()?;
        Some(Self {
            shirt: rgb(m["shirtDye"].as_str().unwrap_or("#fff2d4")),
            plain: m["plain"] == true,
            strap: cut == "strap",
        })
    }

    pub(in crate::native_tailoring) fn sleeve(&self, f: &Finish, t: f32, row: u32) -> Tint {
        if row < 34 {
            return if !self.plain && (27..32).contains(&row) {
                f.trim
            } else if row >= 23 {
                shade(f.base, 0.51)
            } else {
                f.base
            };
        }
        let leather = [0.35, 0.19, 0.12];
        let shadow = 1. - 0.16 * (1. - t * 6.).max(0.);
        if self.plain {
            return shade(self.shirt, shadow);
        }
        if t > 0.84 {
            return if (t - 0.86).abs() < 0.014 || (t - 0.978).abs() < 0.012 {
                f.trim
            } else {
                shade(leather, 0.9 + 0.14 * (t * 97.).cos())
            };
        }
        let band = (t - 0.34).abs();
        if band < 0.052 {
            return if band > 0.036 { f.trim } else { leather };
        }
        let gather = (1. - (t - 0.75).abs() * 6.).max(0.);
        shade(
            self.shirt,
            shadow * (1. - 0.11 * gather * (1. + (t * 116.).cos())),
        )
    }

    pub(in crate::native_tailoring) fn front(&self, f: &Finish, x: f32, y: f32) -> Option<Tint> {
        if y < 0.68 {
            return None;
        }
        let a = x.abs();
        let leather = [0.35, 0.19, 0.12];
        let dark = shade(f.edge, 0.64);
        if self.strap && y > 1.38 {
            let d = (x - 0.68 * (y - 3.56)) * 0.827;
            let h = (y - 3.56 + 0.68 * x) * 0.827;
            if !self.plain {
                let buckle = d.abs().max((h - 0.88).abs() * 0.76);
                if (0.175..0.236).contains(&buckle) || (buckle < 0.18 && (h - 0.88).abs() < 0.024) {
                    return Some(shade(f.trim, if buckle > 0.21 { 0.67 } else { 1.12 }));
                }
                if let Some(stud) = button(d, h - 1.48, 0.065, f.trim) {
                    return Some(stud);
                }
                if d.abs() < 0.032 && (-0.66..0.42).contains(&h) && (h * 27.).cos() > 0.5 {
                    return Some(shade(leather, 0.34));
                }
                if (0.117..0.143).contains(&d.abs()) && (h * 44.).cos() > -0.5 {
                    return Some(f.trim);
                }
            }
            if d.abs() < 0.18 {
                return Some(shade(leather, if d.abs() > 0.15 { 0.56 } else { 1.08 - d }));
            }
        }
        // Shirt opening, turned lapels, embroidery and centre fastenings.
        let line = 0.08 + 0.36 * (y - 3.15).max(0.);
        let d = a - line;
        if d < 0. && y > 3.15 {
            return Some(shade(self.shirt, if d > -0.048 { 0.73 } else { 1. }));
        }
        if self.plain {
            return None;
        }
        if y > 2.6 && d.abs() < 0.245 {
            return Some(
                if d < 0.034 || d > 0.212 || ((y * 12.).sin() * 0.066 - d + 0.12).abs() < 0.023 {
                    f.trim
                } else {
                    dark
                },
            );
        }
        if a < 0.28 && (1.0..3.14).contains(&y) {
            let row = (y - 1.).rem_euclid(0.56) - 0.28;
            if let Some(rivet) = button(a - 0.20, row, 0.067, f.trim) {
                return Some(rivet);
            }
            if row.abs() < 0.055 {
                return Some(shade(f.trim, 0.8));
            }
        }
        if a < 0.03 && y < 2.6 {
            return Some(dark);
        }
        if !self.strap {
            let r = (x - 1.05).hypot(y - 3.84);
            if (r - 0.23).abs() < 0.032 || (x - 1.05).abs() + (y - 3.84).abs() < 0.145 {
                return Some(f.trim);
            }
        }
        None
    }
}
