//! Details on the button stand, yoke and pockets are independent of the
//! woven repeat so a fabric change leaves the construction visible.
use super::*;

pub(crate) fn trim(id: &str) -> Option<&'static str> {
    Some(match id {
        "lumber_shirt" => "#392934",
        "homestead_shirt" => "#f2dfb8",
        "cabin_shirt" => "#223e39",
        "ledger_shirt" => "#fdf5df",
        "harvest_blouse" => "#fff4da",
        "meadow_blouse" => "#824425",
        "solstice_shirt" => "#7d3324",
        "paisley_blouse" => "#f7c87c",
        "poet_shirt" => "#794e37",
        "soda_shirt" => "#ffe7bb",
        "court_polo" => "#fff1da",
        "field_polo" => "#444731",
        "beat_top" => "#aa672a",
        "terrace_shirt" => "#b0723b",
        "heirloom_blouse" => "#be9258",
        "plum_blouse" => "#efb455",
        "posy_blouse" => "#b54c3b",
        "island_shirt" => "#abe4d5",
        _ => return None,
    })
}

impl Finish<'_> {
    pub(super) fn shirt(&self, x: f32, y: f32) -> Option<Tint> {
        let a = x.abs();
        let dark = shade(self.base, 0.53);
        let welt = |d: f32| if d < 0.027 { dark } else { self.trim };
        let pearl = [0.99, 0.89, 0.72];
        let stitch = |d: f32| (d * 54.).sin() > 0.;
        let mut stop = 5.61;
        let mut pitch = 0.68;
        let mut width = 0.137;
        let mut stud = pearl;
        match self.id {
            "court_polo" | "field_polo" => {
                let court = self.id == "court_polo";
                let depth = if court { 4.43 } else { 4.17 };
                if a < 0.155 && (depth..5.58).contains(&y) {
                    if let Some(c) = button(x, (y - depth).rem_euclid(0.375) - 0.18, 0.063, pearl) {
                        return Some(c);
                    }
                    return Some(if a > 0.119 { dark } else { self.edge });
                }
                if court {
                    // Two tipped collar edges and an embroidered racquet.
                    let tip = y - 5.12 + 0.38 * a;
                    if (0.19..1.07).contains(&a) && (0.0..0.105).contains(&tip) {
                        return Some(if tip < 0.04 { dark } else { self.trim });
                    }
                    let (u, v) = (x - 0.87, y - 4.22);
                    let hoop = ((u - 0.42 * v) / 0.128).hypot(v / 0.17);
                    if (0.72..1.).contains(&hoop)
                        || (u - 0.42 * v).abs() < 0.036 && (-0.37..-0.13).contains(&v)
                    {
                        return Some(self.trim);
                    }
                } else {
                    if (0.47..1.31).contains(&x) && (y - 4.33).abs() < 0.055 {
                        return Some(welt((y - 4.33).abs()));
                    }
                    if let Some(c) = self.pocket(x - 0.89, y - 4.31, 0.435, 0.78, true) {
                        return Some(c);
                    }
                }
                return None;
            }
            "beat_top" => {
                // Fine rib channels, tipped collar and deep knitted welt.
                if y > 5.45 || y < 1.78 {
                    let stripe = (y - 1.52).rem_euclid(0.2);
                    return Some(if stripe < 0.036 { self.trim } else { self.edge });
                }
                return ((a * 28.).cos() > 0.74).then(|| shade(self.base, 0.81));
            }
            "terrace_shirt" => {
                let open = 0.46 * (y - 4.12);
                if a < open && y > 4.12 {
                    return Some(if a > open - 0.055 {
                        self.trim
                    } else {
                        self.edge
                    });
                }
                if x > 0.51 && x < 1.37 && (y - 4.14 - x * 0.11).abs() < 0.055 {
                    return Some(welt((y - 4.14 - x * 0.11).abs()));
                }
                stop = 4.2;
                pitch = 0.74;
                width = 0.10;
            }
            "heirloom_blouse" => {
                let bib = 4.24 + a * a * 0.75;
                if (y - bib).abs() < 0.075 + 0.031 * (a * 34.).cos() {
                    return Some(if stitch(a) { self.trim } else { pearl });
                }
                if y > bib && a > 0.13 && (a * 34.).cos() > 0.33 {
                    return Some(shade(self.base, 0.74));
                }
                if y > 5.57 && a < 0.70 {
                    return Some(if y < 5.65 { self.trim } else { self.edge });
                }
                pitch = 0.39;
                width = 0.094;
                stud = self.trim;
            }
            "plum_blouse" => {
                // Asymmetric cross-over with a piped edge and three side fasteners.
                let line = x - (5.11 - y) * 0.38;
                if (-0.11..0.095).contains(&line) && y > 1.74 {
                    return Some(if line.abs() < 0.046 { self.trim } else { dark });
                }
                if y > 4.94 && (x - (y - 5.11) * 0.53).abs() < 0.055 {
                    return Some(self.trim);
                }
                if (1.96..3.22).contains(&y) {
                    return button(
                        line + 0.20,
                        (y - 1.96).rem_euclid(0.42) - 0.21,
                        0.087,
                        self.trim,
                    );
                }
                return None;
            }
            "posy_blouse" => {
                let band = y - 4.86 - 0.39 * a * a;
                if band.abs() < 0.10 {
                    return Some(if band.abs() < 0.06 { self.trim } else { pearl });
                }
                if (0.18..0.49).contains(&a) && (4.30..4.88).contains(&y) && (a * 60.).sin() > 0.0 {
                    return Some(self.edge);
                }
                width = 0.105;
                pitch = 0.54;
                stud = self.trim;
            }
            "island_shirt" => {
                if let Some(c) = self.pocket(x - 0.9, y - 4.45, 0.47, 0.83, false) {
                    return Some(if (y - 4.41).abs() < 0.055 {
                        self.trim
                    } else {
                        c
                    });
                }
                let line = (y - 4.54 - a * 0.85).abs();
                if line < 0.079 && a > 0.10 {
                    return Some(if line < 0.04 { self.trim } else { dark });
                }
                stop = 4.68;
                width = 0.123;
                pitch = 0.72;
            }
            "lumber_shirt" => {
                if let Some(c) = self.pocket(a - 0.90, y - 4.52, 0.465, 0.88, true) {
                    return Some(c);
                }
                if (y - 4.95).abs() < 0.018 && stitch(x) {
                    return Some(self.trim);
                }
                width = 0.16;
                pitch = 0.78;
            }
            "homestead_shirt" => {
                // Scalloped western yoke, piped seams and two snap pockets.
                let scallop = y - 4.84 - 0.53 * (a - 0.92).abs();
                if scallop > -0.053 {
                    return Some(if scallop < 0. {
                        self.trim
                    } else if scallop < 0.04 {
                        dark
                    } else if scallop < 0.10 && stitch(a) {
                        pearl
                    } else {
                        self.edge
                    });
                }
                if let Some(c) = self.pocket(a - 0.90, y - 4.53, 0.456, 0.72, true) {
                    return Some(c);
                }
                pitch = 0.61;
            }
            "cabin_shirt" => {
                if let Some(c) = self.pocket(x - 0.91, y - 4.22, 0.45, 0.89, false) {
                    let pine = 0.28 - (4.04 - y) * 0.68;
                    if (3.58..4.04).contains(&y) && (x - 0.91).abs() < 0.26 - pine {
                        return Some(self.trim);
                    }
                    return Some(c);
                }
                stop = 4.95;
                pitch = 0.82;
            }
            "ledger_shirt" => {
                if x > 0.46 && x < 1.32 && (y - 4.12).abs() < 0.055 {
                    return Some(welt((y - 4.12).abs()));
                }
                if (0.68..0.74).contains(&x) && (4.15..4.53).contains(&y) {
                    return Some(if y > 4.46 { pearl } else { dark });
                }
                width = 0.092;
                pitch = 0.595;
                stud = self.trim;
            }
            "harvest_blouse" => {
                // Rounded double collar with a picot edge.
                let r = ((a - 0.54) / 0.58).hypot((y - 5.85) / 0.82);
                if r < 1. {
                    return Some(if r > 0.94 {
                        dark
                    } else if r > 0.87 && stitch(a) {
                        self.edge
                    } else {
                        self.trim
                    });
                }
                if a < 0.22 && y < 5.46 && y > 1.04 {
                    let lobes = (y * 28.).sin() * 0.036;
                    if a > 0.12 && a < 0.174 + lobes {
                        return Some(self.trim);
                    }
                }
                width = 0.122;
                stud = self.trim;
            }
            "meadow_blouse" => {
                let neckline = y - 5.03 - 0.48 * a * a;
                if neckline > -0.19 {
                    return Some(if neckline < -0.14 || neckline > -0.06 {
                        self.trim
                    } else if stitch(a) {
                        pearl
                    } else {
                        self.edge
                    });
                }
                let drop = (4.48 - y).abs() + a * 0.64;
                if drop < 0.53 {
                    return Some(if drop > 0.46 { self.trim } else { self.edge });
                }
                if a < 0.047 && (3.67..4.18).contains(&y) {
                    return Some(self.trim);
                }
                return button(x, y - 3.64, 0.106, pearl);
            }
            "solstice_shirt" => {
                // Long spear points frame the open placket.
                let fall = 5.91 - y;
                if (0.0..1.47).contains(&fall) {
                    let point = (a - 0.44 - 0.435 * fall).abs();
                    let span = 0.51 * (1. - fall / 1.47);
                    if point < span {
                        return Some(if span - point < 0.04 {
                            self.trim
                        } else {
                            self.edge
                        });
                    }
                }
                if (0.55..1.42).contains(&x) && (y - 4.11 - 0.1 * x).abs() < 0.049 {
                    return Some(self.trim);
                }
                stop = 4.65;
                pitch = 0.81;
            }
            "paisley_blouse" => {
                let knot = y - 5.19;
                if (a / 0.18).hypot(knot / 0.15) < 1. {
                    return Some(shade(self.trim, 0.82));
                }
                let loop_edge = ((a - 0.37) / 0.38).hypot((knot - 0.23 * a) / 0.205);
                if loop_edge < 1. {
                    return Some(if loop_edge > 0.82 {
                        self.edge
                    } else {
                        self.trim
                    });
                }
                let ribbon = (a + 0.28 * knot - 0.104).abs();
                if (-1.19..0.).contains(&knot) && ribbon < 0.116 && knot > -1.16 + 0.7 * ribbon {
                    return Some(if ribbon > 0.086 { self.edge } else { self.trim });
                }
                stop = 5.04;
                width = 0.088;
                stud = self.trim;
            }
            "poet_shirt" => {
                let depth = 5.74 - y;
                if (0.0..1.82).contains(&depth) {
                    let gap = 0.22 - 0.09 * depth;
                    let lacing = ((depth * 2.65).fract() - 0.5).abs() * 2. * gap;
                    if (a - lacing).abs() < 0.024 || (a - gap).abs() < 0.025 {
                        return Some(self.trim);
                    }
                    if a < gap {
                        return Some(self.edge);
                    }
                    let border = 0.91 - 0.18 * depth;
                    if a < border && (a - border).abs() < 0.058 {
                        return Some(dark);
                    }
                    if a < border && (a * 39.).cos() > 0.39 {
                        return Some(shade(self.base, 0.82));
                    }
                }
                return None;
            }
            "soda_shirt" => {
                let panel = (a - 0.82).abs();
                if panel < 0.32 {
                    if x > 0. && (y - 4.17).abs() < 0.05 {
                        return Some(self.edge);
                    }
                    return Some(if panel > 0.28 || (panel - 0.21).abs() < 0.017 {
                        self.edge
                    } else {
                        self.trim
                    });
                }
                pitch = 0.82;
                stud = self.trim;
            }
            _ => return None,
        }
        if a < width && (0.69..stop).contains(&y) {
            let row = (stop - y + 0.13).rem_euclid(pitch) - 0.5 * pitch;
            if let Some(c) = button(x, row, width * 0.59, stud) {
                return Some(c);
            }
            return Some(if a > width - 0.024 {
                dark
            } else if a > width - 0.042 && stitch(y) {
                self.trim
            } else {
                self.edge
            });
        }
        None
    }
}
