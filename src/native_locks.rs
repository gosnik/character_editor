//! Solid, swept locks fitted in a head-local frame on the morphed HM08 mesh.
use crate::{ara::multiply_colors, native_character::NativePart};
use bevy::prelude::Vec3;
use serde_json::{Value, json};
use std::f32::consts::{PI, TAU};

mod bobs;
mod collection;
mod period;
mod ribbons;

pub fn supports_ribbon(style: &str) -> bool {
    matches!(style, "pony" | "fringe" | "braid" | "pigtails" | "plaits" | "sidepony" | "disco" | "rope")
}

/// Existing catalogue IDs with a head-fitted cartoon cut.
pub const STOCK_STYLES: &[&str] = &["cornrows", "box_braids", "mohawk", "bob01", "bob02"];

pub const STYLES: &[(&str, &str)] = &[
    ("spirals", "Corkscrew bob"),
    ("ringlets", "Ringlets"),
    ("sweep", "Swept quiff"),
    ("bob", "Pageboy"),
    ("waves", "Long waves"),
    ("crop", "Coiled crop"),
    ("part", "Side part"),
    ("knot", "Top knot"),
    ("twins", "Double buns"),
    ("puffs", "Twin puffs"),
    ("chignon", "Chignon"),
    ("pony", "High pony"),
    ("braid", "Plait"),
    ("crown_rows", "Crown braids"),
    ("pigtails", "Pigtails"),
    ("plaits", "Twin plaits"),
    ("woven", "Braided bun"),
    ("fringe", "Fringe pony"),
    ("pomp", "Pompadour"),
    ("pixie", "Pixie"),
    ("feather", "Feathered"),
    ("curtains", "Curtains"),
    ("spikes", "Spikes"),
    ("halo", "Afro"),
    ("curls", "Curly top"),
    ("tousled", "Tousled waves"),
    ("finger", "Finger waves"),
    ("rim", "Horseshoe"),
    ("tuft", "Silver tuft"),
    ("wisps", "Crown wisps"),
    ("flat", "Flat top"),
    ("knots", "Bantu knots"),
    ("mullet", "Mullet"),
    ("mane", "Big waves"),
    ("straight", "Long straight"),
    ("bevel", "Angled bob"),
    ("locs", "Long locs"),
    ("twists", "Rope twists"),
    ("rolls", "Victory rolls"),
    ("gibson", "Gibson updo"),
    ("cameo", "Cameo updo"),
    ("beehive", "Beehive"),
    ("sidepony", "Side pony"),
    ("disco", "Disco curls"),
    ("rope", "Rope pony"),
    ("slick", "Slick back"),
    ("temple", "Tapered sweep"),
    ("pincurls", "Pin curl bob"),
    ("cascade", "Cascade curls"),
    ("screen", "Screen wave"),
    ("close_coils", "Close coils"),
    ("bowl", "Bowl cut"),
    ("undercut", "Side undercut"),
    ("sidebraid", "Side braid"),
    ("coilbun", "Curly updo"),
    ("scout", "Scout pony"),
    ("barrel", "Barrel curls"),
];

struct Head {
    center: Vec3,
    scale: Vec3,
    width: f32,
    flip: f32,
    sides: u32,
    front_arc: f32,
    brow_lift: f32,
}
impl Head {
    fn world(&self, mut p: Vec3) -> Vec3 {
        p.x *= self.flip;
        self.center + p * self.scale
    }

    // Carry the roots down the curvature of the forehead. Fade to zero at
    // the brow, ear, crest and free ends so a fringe keeps its eye clearance
    // and a high bun, ribbon or ponytail retains its attachment point.
    fn front_lock(&self, mut p: Vec3) -> Vec3 {
        if self.front_arc > 0. && p.z > 0.29 && p.y > 0.30 && p.y < 1.18 {
            let front = ((p.z - 0.29) * 2.).clamp(0., 1.);
            let height = ((p.y - 0.30) / 0.31).min((1.18 - p.y) / 0.42).clamp(0., 1.);
            let blend = front * height;
            let arc = self.front_arc * blend * blend * (3. - 2. * blend);
            let (sn, cs) = arc.sin_cos();
            (p.y, p.z) = (cs * p.y - sn * p.z, sn * p.y + cs * p.z);
        }
        self.world(p)
    }

    // Parallel transport the cross section to avoid flips at the crest of a curl.
    fn lock(&self, part: &mut NativePart, steps: u32, f: impl Fn(f32) -> (Vec3, f32)) {
        let steps = if self.sides == 6 {
            (steps * 2 / 3).max(12)
        } else {
            steps
        };
        let first = part.positions.len() as u32;
        let mut axis = Vec3::Z;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (center, radius) = f(t);
            let tangent =
                (f((t + 0.002).min(1.)).0 - f((t - 0.002).max(0.)).0).normalize_or(Vec3::Y);
            if axis.dot(tangent).abs() > 0.999 {
                axis = tangent.any_orthonormal_vector();
            }
            let binormal = tangent.cross(axis).normalize();
            axis = binormal.cross(tangent);
            for j in 0..self.sides {
                let u = j as f32 / self.sides as f32;
                let angle = u * TAU;
                let (sn, cs) = angle.sin_cos();
                let r = radius * (1. + 0.045 * (3. * angle + 4. * t).cos());
                vertex(
                    part,
                    self.front_lock(center + r * (axis * cs + binormal * sn)),
                    // Fold at both sides of the cylinder. The last triangle
                    // now samples its neighbours instead of the whole atlas.
                    [(2. * u - 1.).abs(), t],
                );
                if i > 0 {
                    let a = first + (i - 1) * self.sides + j;
                    let b = first + (i - 1) * self.sides + (j + 1) % self.sides;
                    part.indices
                        .extend([a, b, a + self.sides, b, b + self.sides, a + self.sides]);
                }
            }
        }
        let last = first + steps * self.sides;
        for j in 1..self.sides - 1 {
            part.indices.extend([
                first,
                first + j + 1,
                first + j,
                last,
                last + j,
                last + j + 1,
            ]);
        }
    }

    fn cap(
        &self, part: &mut NativePart, style: &str, coords: &[[f32; 3]], faces: &[u32],
        raised_arch: f32,
    ) {
        // The hairline descends at the temples and behind the ears.
        let n = 6 * self.sides;
        let rows = 14;
        // Fit the shell to the resident's forehead and crown. An ellipsoid
        // alone exposes strips of scalp under short curls on square heads.
        let mut envelope = vec![1_f32; (n * (rows + 1)) as usize];
        let edge = |a: f32| {
            let temple = (1. - ((a.cos() - 0.31) / 0.22).powi(2)).max(0.);
            // Seat the exposed roots of open styles below the swept locks.
            // Short fringes already cover this strip of forehead.
            let exposed = matches!(style, "cascade" | "barrel" | "pincurls" | "chignon" | "braid"
                | "knot" | "crown_rows" | "close_coils");
            let inset = if exposed { 0.105 } else { 0. };
            let hairline = limit(a) + 0.18 * temple * temple
                - (0.14 - self.front_arc - inset) * a.cos().max(0.).powi(3);
            if raised_arch > 0. {
                // On the coarse cap a long edge can cut across the raised
                // outer brow even when its two endpoints clear the skin.
                let arch = (1. - ((a.cos() - 0.57) / 0.31).powi(2)).max(0.);
                return hairline - raised_arch * arch * arch;
            }
            if matches!(style, "bob" | "waves" | "mane" | "bevel" | "chignon" | "braid" | "crop" | "sidebraid" | "coilbun" | "scout") {
                // Leave space for the brow tail under the parted side locks.
                let arch = (1. - ((a.cos() - 0.64) / 0.37).powi(2)).max(0.);
                return hairline - 0.18 * arch * arch;
            }
            if style == "rolls" {
                // Bridge the join between the tucked sweep and the roots
                // over each ear without lowering the front hairline.
                let side = (1. - (a.cos() / 0.56).powi(2)).max(0.);
                return hairline + 0.15 * side;
            }
            if style == "close_coils" {
                // Square the front edge and cut up around the ears. The
                // close sides are the fitted cap itself below the last row.
                let ear = (1. - (a.cos() / 0.44).powi(2)).max(0.);
                return hairline + 0.105 * a.cos().max(0.).powi(3) - 0.39 * ear;
            }
            if !matches!(style, "temple" | "undercut") {
                return hairline;
            }
            // Cut the fitted underlayer back above the pinna. The short
            // sweep exposes the ear where longer styles drape over it.
            let ear = (1. - ((a.cos() + 0.025) / 0.40).powi(2)).max(0.);
            let nape = if style == "undercut" { 0.19 * (-a.cos()).max(0.) } else { 0. };
            hairline - 0.405 * ear - nape
        };
        let mut seen = vec![false; coords.len()];
        for &id in faces {
            let v = id as usize;
            if std::mem::replace(&mut seen[v], true) {
                continue;
            }
            let mut q = (Vec3::from(coords[v]) - self.center) / self.scale;
            q.x *= self.flip;
            let radial = q.length();
            if !(1.005..1.22).contains(&radial) {
                continue;
            }
            let a = q.x.atan2(q.z).rem_euclid(TAU);
            let theta = (q.y / radial).clamp(-1., 1.).acos();
            let row = theta / edge(a) * rows as f32;
            if row > rows as f32 || (a.cos().abs() < 0.24 && theta > 1.36) {
                continue;
            }
            let col = a / TAU * n as f32;
            let scale = ((radial + 0.024) / 1.055).clamp(1., 1.13);
            for di in -1..=2 {
                let i = row.floor() as i32 + di;
                if !(1..rows as i32).contains(&i) {
                    continue;
                }
                for dj in -1..=2 {
                    let j = col.floor() as i32 + dj;
                    let fade = ((2. - (i as f32 - row).abs()) * 1.1).clamp(0., 1.)
                        * ((2. - (j as f32 - col).abs()) * 1.1).clamp(0., 1.);
                    let index = (i as u32 * n + j.rem_euclid(n as i32) as u32) as usize;
                    envelope[index] = envelope[index].max(1. + (scale - 1.) * fade);
                }
            }
        }
        for i in 0..=rows {
            for j in 0..n {
                let a = TAU * j as f32 / n as f32;
                let t = i as f32 / rows as f32;
                // Two tapered clipper lines in the close side. Shape the
                // four lips in angular space so both detail levels follow
                // the same temple, independently of the ear cutout.
                let clipped = style == "undercut" && (n / 6..=n * 3 / 10).contains(&j);
                let theta = if clipped && (9..=12).contains(&i) {
                    let along = (j - n / 6) as f32 / (n * 3 / 10 - n / 6) as f32;
                    // Keep the ends open a fraction to avoid collapsing
                    // the neighbouring cap triangles at either tip.
                    let width = 0.005 + 0.017 * (PI * along).sin().max(0.);
                    1.16 - 0.11 * along + 0.12 * ((i - 9) / 2) as f32
                        + if i % 2 == 0 { width } else { -width }
                } else {
                    edge(a) * t
                };
                let mut p = scalp(a, theta) * envelope[(i * n + j) as usize];
                if matches!(style, "cameo" | "chignon" | "scout") {
                    // The swept sides cover the upper ear, deliberately
                    // excluded from ordinary scalp sampling. Dome the
                    // lining locally without widening the forehead.
                    let side = (1. - ((a.cos() + 0.08) / 0.5).powi(2)).max(0.);
                    let root = (1. - ((theta - 1.53) / 0.44).powi(2)).max(0.);
                    p *= 1. + 0.082 * side * root;
                }
                if style == "rolls" {
                    let side = (1. - (a.cos() / 0.56).powi(2)).max(0.);
                    let root = (1. - ((theta - 1.55) / 0.45).powi(2)).max(0.);
                    p *= 1. + 0.066 * side * root;
                }
                if style == "flat" {
                    // Fill the transition between shaved sides and the high
                    // crown on broad heads while retaining the fitted edge.
                    let fade = ((1. - t) * 4.).min(1.) * (theta.sin() * 1.4).min(1.);
                    p *= 1. + 0.092 * fade;
                }
                if i == rows {
                    p *= 0.90;
                }
                vertex(
                    part,
                    self.world(p),
                    [(2. * j as f32 / n as f32 - 1.).abs(), t],
                );
                if clipped && j < n * 3 / 10 && matches!(i, 10 | 12) {
                    continue;
                }
                if i > 0 {
                    let a = (i - 1) * n + j;
                    let b = (i - 1) * n + (j + 1) % n;
                    if i > 1 {
                        part.indices.extend([a, a + n, b]);
                    }
                    part.indices.extend([b, a + n, b + n]);
                }
            }
        }
    }

    // A low side part fans into two lengths of corkscrews. Each curl
    // winds around its own descending axis rather than a shared centre.
    fn spirals(&self, parts: &mut [NativePart]) {
        for i in 0..44 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let u = (i / 2) as f32 / 21.;
            let a = side * (0.95 + u * 2.18);
            let phase = i as f32 * 2.39996;
            let (sn, cs) = a.sin_cos();
            let lift = 0.15 * phase.cos();
            let tip = -1.04 + 0.205 * phase.sin() + 0.21 * (1. - u).powi(4);
            self.lock(&mut parts[1 + i % 3], 46, |t| {
                let crown = (t / 0.55).min(1.);
                let fall = ((t - 0.55) / 0.45).max(0.);
                let angle = 0.08 + crown * 1.49;
                let spin = phase + side * TAU * ((1.6 + 0.46 * phase.cos()) * t + 2.13 * t * t);
                let curl =
                    (0.112 + 0.047 * (phase + 9. * t).cos()) * self.width * (t * 3.6).min(1.);
                let depth = angle.sin() * (1. + self.width * (0.26 + lift + 0.11 * fall))
                    + spin.cos() * curl;
                let y = angle.cos() * (1.02 + 0.15 * self.width + lift * 0.44)
                    + tip * fall
                    + 0.043 * spin.cos() * crown;
                let sweep = Vec3::new(cs, 0., -sn) * curl * spin.sin();
                let mut p = Vec3::new(sn * depth, y, cs * depth) + sweep;
                p.x -= 0.23 * (1. - crown).powi(2);
                let radius = (0.122 + 0.019 * phase.cos()) * (1. - 0.91 * t.powi(11));
                (p, radius)
            });
        }
        // A few loose spirals break up the edge of the main locks.
        for i in 0..12 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let angle = side * (0.91 + 0.38 * (i / 2) as f32);
            let (sn, cs) = angle.sin_cos();
            let phase = i as f32 * 2.41;
            self.lock(&mut parts[1 + i % 3], 32, |t| {
                let spin = phase + side * TAU * 2.82 * t;
                let radial = 1. + self.width * (0.51 * t.sqrt() + 0.13 * spin.sin());
                let height = 0.79 - (1.83 + 0.23 * phase.sin()) * t;
                let p = Vec3::new(sn * radial, height, cs * radial)
                    + Vec3::new(cs, 0., -sn) * 0.15 * spin.cos();
                (p, 0.053 * (1. - 0.9 * t.powi(6)))
            });
        }
        mark_free(parts, &[0; 3]);
        self.fringe(parts, true);
    }

    // A high side part, an inner curtain and a shorter tier of curls.
    // Flare at cheek level so the ends turn back in above the shoulders.
    fn cascade(&self, parts: &mut [NativePart], tuck: bool) {
        for i in 0..48 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let layer = i / 24;
            let u = ((i / 2 % 12) as f32 + 0.45 * layer as f32) / 11.5;
            let phase = i as f32 * 2.39996;
            let (sn, cs) = (side * (1.04 + 2.13 * u)).sin_cos();
            let outward = Vec3::new(sn, 0., cs);
            let across = Vec3::new(cs, 0., -sn);
            let outer = layer as f32;
            // Leave room for downward bounce where the inner tips sweep
            // over the shoulders. Keep the longer arc behind the neck.
            let shoulder = sn.powi(8) * (1. - outer);
            let length = 1.23 - 0.29 * outer + 0.151 * phase.sin()
                - 0.12 * (1. - u).powi(5)
                - 0.145 * shoulder;
            let bulk = 0.33 + 0.22 * outer + 0.075 * phase.cos();
            // A deep head turn sweeps the face-framing curls across the
            // opposite collar. Graduate their length from jaw to nape.
            let back = ((u - 0.26) / 0.28).clamp(0., 1.);
            let length = length.min(0.73 + 0.055 * phase.cos()
                + 0.72 * back * back * (3. - 2. * back));
            // Graduate the inner tier over the shoulder seam. The narrow
            // cut sweeps nearer the collar at the back of the neck.
            let sleek = (1. - self.width).max(0.) / 0.42;
            let yoke = (1. - ((u - 0.48) / 0.22).powi(2)).max(0.);
            let length = length - (1. - outer) * (0.16 * yoke + 0.14 * back * sleek);
            self.lock(&mut parts[1 + i % 3], 47, |t| {
                let arc = (t * PI).min(PI / 2.);
                let drop = (2. * t - 1.).max(0.);
                let turn = phase + side * TAU * (1.35 * t + (2.72 + 0.33 * phase.cos()) * t * t);
                // Bring both tiers out of the part before fanning out.
                // Keep the coils below the temple at their fitted width.
                let bloom = ((t - 0.04) / 0.36).clamp(0., 1.);
                let bloom = bloom * bloom * (3. - 2. * bloom);
                let spread = bulk * bloom + 0.18 * (PI * drop).sin();
                let coil = (0.12 + 0.052 * (phase + 7. * t).sin()) * self.width * arc.sin();
                let mut p = outward * (arc.sin() * (1. + spread * self.width) + coil * turn.cos())
                    + across * (coil * turn.sin());
                p.x += 0.31 * (1. - arc.sin()).powi(2);
                // Narrow volume can pull the inner coil across the brow tail.
                // Keep the temple open without widening the tips or crown.
                let temple = (1. - ((t - 0.44) / 0.21).powi(2)).max(0.);
                p.x += sn * (1. - self.width).max(0.) * 0.44 * temple * temple;
                p.y = arc.cos() * (0.89 + 0.035 * outer + 0.17 * bloom)
                    - length * drop + 0.038 * turn.sin() * arc.sin();
                // Let the coils clear the ear before the tuck and reserve
                // space for the hoops when the loose ends swing forward.
                let ear = (1. - ((t - 0.61) / 0.20).powi(2)).max(0.);
                let tips = ((t - 0.70) / 0.18).clamp(0., 1.);
                let face = (1. - ((u - 0.14) / 0.36).powi(2)).max(0.);
                let clearance = (0.16 + 0.21 * sleek) * ear
                    + (0.19 + 0.19 * sleek) * tips * tips * (3. - 2. * tips);
                p += outward * (face * clearance * (1. - 0.48 * outer));
                if tuck {
                    // Sweep the front curls behind the ear, pivoting around
                    // the skull so each coil keeps its cross section.
                    let f = ((t - 0.28) / 0.41).clamp(0., 1.);
                    let turn = 0.84 * side * (1. - u).powi(2) * f * f * (3. - 2. * f);
                    let (s, c) = turn.sin_cos();
                    (p.x, p.z) = (p.x * c + p.z * s, p.z * c - p.x * s);
                }
                let radius = (0.139 - 0.052 * outer + 0.018 * phase.sin())
                    * (1. - 0.94 * t.powi(9));
                (p, radius)
            });
        }
        mark_free(parts, &[0; 3]);

        // The asymmetric front wave is anchored above the brows. The
        // long side rises out of the part and folds back at the temple.
        for i in 0..7 {
            let long = i < 4;
            let k = if long { i } else { i - 4 } as f32;
            self.lock(&mut parts[1 + i % 3], 30, |t| {
                let wave = (PI * t).sin();
                let turn = 13. * t + k * 0.56;
                let angle = if long { 0.39 - 1.76 * t } else { 0.40 + 1.06 * t + 0.22 * wave };
                let theta = 0.74 - 0.15 * k + 1.24 * t;
                // Seat the roots under the lining and roll out over the brow.
                let root = 1. - (1. - t).powi(10);
                let mut p = scalp(angle, theta) * (0.81 + (0.19 + 0.096 * self.width) * root);
                if long {
                    let lift = (PI * t.powf(0.68)).sin();
                    p.y += (0.245 - 0.053 * k) * lift * (0.74 + 0.26 * self.width);
                    p.z += 0.065 * wave;
                    p.x -= 0.37 * wave;
                } else {
                    p.y += 0.09 * wave;
                }
                p.x += 0.08 * wave * turn.cos();
                p.z += 0.14 * wave * turn.sin();
                (p, (0.135 - 0.012 * k) * (1. - 0.95 * t.powi(5)))
            });
        }
    }

    fn curtain(&self, parts: &mut [NativePart], style: &str) {
        let curly = style == "ringlets";
        let bob = style == "bob";
        let count = if curly { 28 } else { 22 };
        for i in 0..count {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let s = (i / 2) as f32 / (count / 2 - 1) as f32;
            let a = side * (0.99 + s * 2.13);
            let phase = i as f32 * 2.39;
            let wave = if curly {
                0.149
            } else if bob {
                0.025
            } else {
                0.105
            };
            let turns = if curly {
                3.65
            } else if bob {
                0.6
            } else {
                1.45
            };
            let end = if bob { -0.79 } else { -1.21 };
            let volume = self.width * (if curly { 0.48 } else { 0.26 } + 0.065 * phase.cos());
            let tip = end + 0.19 * phase.sin() + 0.12 * (1. - s);
            self.lock(&mut parts[1 + i % 3], if curly { 42 } else { 25 }, |t| {
                let u = (t / 0.56).min(1.);
                let v = ((t - 0.56) / 0.44).max(0.);
                let theta = u * PI * 0.5;
                let angle = a + 0.15 * (1. - u) * side;
                let (sn, cs) = angle.sin_cos();
                let w = turns * TAU * t + phase;
                let bend = wave * t.sqrt();
                let radial = theta.sin() * (1. + volume * (0.55 + 0.45 * t)) + bend * w.cos()
                    - if bob { 0.24 * v * v } else { 0. };
                let y = theta.cos() * (1. + 0.18 * self.width) + tip * v + 0.05 * phase.cos();
                let mut p = Vec3::new(sn * radial, y, cs * radial);
                p += Vec3::new(cs, 0., -sn) * bend * w.sin();
                p.x -= 0.21 * (1. - u).powi(2);
                let r = if curly { 0.197 } else { 0.222 };
                (
                    p,
                    r * (0.85 + 0.15 * phase.cos()) * (1. - 0.87 * t.powi(10)),
                )
            });
        }
        if curly {
            // Looser strands define the silhouette and break up the larger masses.
            for i in 0..14 {
                let side = if i % 2 == 0 { 1. } else { -1. };
                let angle = side * (0.93 + (i / 2) as f32 * 0.34);
                let phase = i as f32 * 2.39;
                self.lock(&mut parts[1 + i % 3], 36, |t| {
                    let spin = phase + t * 16.;
                    let h = 0.56 - (1.63 + 0.25 * phase.sin()) * t;
                    let radial =
                        1. + self.width * (0.39 + t * 0.13) + 0.14 * spin.sin() - h.max(0.) * 0.54;
                    let (sn, cs) = angle.sin_cos();
                    let point = Vec3::new(sn * radial, h, cs * radial)
                        + Vec3::new(cs, 0., -sn) * 0.113 * spin.cos();
                    (point, 0.078 * (1. - 0.93 * t.powi(7)))
                });
            }
        }
        mark_free(parts, &[0; 3]);
        self.fringe(parts, curly);
    }

    fn fringe(&self, parts: &mut [NativePart], curly: bool) {
        // Shorter pieces sweep from the part across the forehead.
        for i in 0..6 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let k = (i / 2) as f32;
            self.lock(&mut parts[1 + i % 3], 24, |t| {
                let theta = 0.29 + k * 0.23 + t * (1.24 + 0.13 * k);
                let a = side * (0.16 + 1.23 * t);
                let mut p = scalp(a, theta) * (1. + 0.16 * self.width);
                p.x -= 0.18 * (1. - t);
                p.y += 0.09 * (TAU * t).sin();
                // Keep the lower sweep above the brow as it turns toward
                // the temple, without disturbing the part or the curl tip.
                if !curly {
                    p.y += 0.105 * k * (PI * t).sin().powi(2);
                }
                p.z += 0.065 * (t * 12. + k).sin();
                if curly {
                    p.x += 0.068 * (t * 13. + k).cos();
                }
                (p, (0.196 - 0.021 * k) * (1. - 0.96 * t.powi(5)))
            });
        }
    }

    fn rows(&self, parts: &mut [NativePart], style: &str) {
        let boxes = style != "cornrows";
        let temple = if style == "crown_rows" { 1.17 } else { 0.95 };
        // Follow meridians over the skull, with two offset strands for the weave.
        let count = if boxes { 20 } else { 11 };
        for i in 0..count {
            let s = i as f32 / (count - 1) as f32;
            let phase = 2.4 * i as f32;
            for strand in 0..2 {
                self.lock(
                    &mut parts[1 + (i + strand) % 3],
                    if boxes { 44 } else { 42 },
                    |t| {
                        let spin = TAU * 8. * t + PI * strand as f32;
                        let size = 0.84 + 0.16 * self.width;
                        let (mut p, across, normal, radius) = if boxes {
                            let a = if i % 2 == 0 { 1. } else { -1. }
                                * (temple + (3.11 - temple) * (i / 2) as f32 / 9.);
                            let u = (t / 0.53).min(1.);
                            let fall = ((t - 0.53) / 0.47).max(0.);
                            let (sn, cs) = a.sin_cos();
                            let mut p = scalp(a, 0.22 + 1.35 * u) * (1. + 0.10 * self.width);
                            // The crown rows fall in a graduated bob above the shoulders.
                            let drop = if style == "crown_rows" {
                                0.67 + 0.16 * (-cs).max(0.) + 0.075 * phase.sin()
                            } else {
                                1.27 + 0.2 * phase.sin()
                            };
                            p.y -= fall * drop;
                            p.x += sn * fall * 0.15 + 0.048 * (t * 9. + phase).sin();
                            p.z += 0.09 * fall * (phase + fall * 3.).sin();
                            (p, Vec3::new(cs, 0., -sn), Vec3::new(sn, 0., cs), 0.084)
                        } else {
                            let angle = (s - 0.5) * 2.69;
                            let (x, y) = angle.sin_cos();
                            let theta = 1.04 - 3.37 * t;
                            let (sn, cs) = theta.sin_cos();
                            let normal = Vec3::new(x, y * cs, y * sn);
                            let arc = (t * PI).sin();
                            let point = normal * (1. + 0.113 * arc.max(0.).powf(0.28));
                            (point, Vec3::new(y, -x * cs, -x * sn), normal, 0.087)
                        };
                        let r = radius * size * (1. - 0.74 * t.powi(12));
                        p += r * 0.48 * (across * spin.sin() + normal * spin.cos());
                        (p, r)
                    },
                );
            }
        }
    }

    fn crest(&self, parts: &mut [NativePart]) {
        // A narrow overlapping crest leaves shaved temples on either side.
        for i in 0..19 {
            let s = i as f32 / 18.;
            let theta = 1.03 - s * 3.39;
            let phase = i as f32 * 2.39;
            for j in 0..3 {
                self.lock(&mut parts[(i + j) % 4], 12, |t| {
                    let mut p = scalp(0., theta - 0.41 * t * t);
                    p *= 0.87 + self.width * t * (0.60 - 0.29 * s + 0.045 * phase.sin());
                    p.x += (j as f32 - 1.) * (0.115 - 0.08 * t) + 0.13 * t * t;
                    (p, 0.146 * (1. - 0.96 * t.powi(3)))
                });
            }
        }
    }

    fn tied(&self, parts: &mut [NativePart], style: &str, goggles: bool) {
        let twin = matches!(style, "puffs" | "twins" | "plaits" | "pigtails");
        let puff = style == "puffs";
        let target = match style {
            "puffs" | "twins" => Vec3::new(0.73, 0.68, -0.3),
            "pigtails" => Vec3::new(0.91, 0.38, -0.42),
            "plaits" => Vec3::new(0.81, -0.19, -0.63),
            "woven" => Vec3::new(0., 0.58, -0.83),
            "knot" => Vec3::new(0., 1., -0.16),
            "cameo" => Vec3::new(0., 0.39, -0.92),
            "chignon" => Vec3::new(0., 0.02, -1.),
            "braid" => Vec3::new(0., 0.33, -0.96),
            _ => Vec3::new(0., 0.76, -0.74),
        }
        .normalize();
        if style == "braid" || style == "cameo" {
            // Full locks and raised or dense brows need room at the
            // first ring. Keep the lift local to the outer arch.
            let tuck = if style == "braid" {
                0.19
            } else {
                (0.22 * (self.width - 1.)).max(self.brow_lift)
            };
            // Tuck only the gathered roots at the outer brow. Keep the
            // central hairline and the separate temple wisps in place.
            self.comb_roots(parts, target, twin, |a| {
                tuck * (1. - ((a.cos() - 0.70) / 0.26).powi(2)).max(0.)
            });
        } else {
            self.comb(parts, target, twin, style == "fringe");
        }
        let size = 0.73 + 0.27 * self.width;
        if matches!(style, "plaits" | "pigtails" | "woven") {
            self.gathered(parts, style, target, size);
        } else if matches!(style, "pony" | "braid" | "fringe") {
            if style == "fringe" {
                self.bangs(parts);
            }
            let starts = std::array::from_fn(|i| parts[i + 1].positions.len());
            let braid = style == "braid";
            // Wrap the gathering point in a darker double coil. Keeping the
            // tie in the cap mesh anchors it and avoids an extra material.
            let centre = if braid {
                Vec3::new(0., 0.30, -1.085)
            } else {
                Vec3::new(0., 0.895, -0.94)
            };
            let cross = if braid {
                Vec3::Z
            } else {
                Vec3::new(0., 0.96, 0.28)
            };
            let axis = Vec3::X.cross(cross);
            self.lock(&mut parts[0], 40, |t| {
                let (sn, cs) = (TAU * 2.04 * t).sin_cos();
                let point = centre
                    + (Vec3::X * cs + cross * sn) * size * if braid { 0.294 } else { 0.276 }
                    + axis * (t - 0.5) * 0.18;
                (point, 0.07 * size)
            });
            let count = if braid { 3 } else { 10 };
            for i in 0..count {
                let angle = TAU * i as f32 / count as f32;
                self.lock(&mut parts[1 + i % 3], if braid { 46 } else { 26 }, |t| {
                    let theta = angle + if braid { t * TAU * 2.6 } else { t * 2. };
                    let spread = if braid {
                        0.138 * (1. - 0.5 * t)
                    } else {
                        0.115 + 0.16 * (PI * t).sin() - 0.078 * t.powi(4)
                    };
                    let mut x = theta.cos() * spread * size + 0.14 * t * t;
                    if !braid {
                        x += 0.075 * (t * 6.4 + angle).sin() * t + 0.075 * (t * PI * 1.6).sin();
                    }
                    let y = if braid {
                        0.4 - 1.64 * t
                    } else {
                        0.83 + 0.33 * (PI * t).sin()
                            - (1.93 + 0.14 * (angle * 3.0).sin() + 0.08 * angle.cos()) * t * t
                    };
                    let z = if braid {
                        -1.01 - 0.21 * (PI * t).sin()
                    } else {
                        // Bow away from the rear strap as the pony drops.
                        // Keep both the tie and free tip at their original depth.
                        let clearance = if goggles { 0.39 * (PI * t).sin().powi(2) } else { 0. };
                        -0.78 - clearance - 0.84 * (t * PI * 0.73).sin() - 0.22 * t.powi(7)
                            + 0.07 * t * (angle + t * 5.).cos()
                    };
                    let radius = if braid {
                        0.167 * (1. - 0.85 * t.powi(4))
                    } else {
                        0.144 * (1. - 0.95 * t.powi(6))
                    };
                    (Vec3::new(x, y, z + spread * theta.sin()), radius * size)
                });
            }
            mark_free(parts, &starts);
        } else {
            for side in if twin { &[-1., 1.][..] } else { &[1.][..] } {
                let mut normal = target;
                normal.x *= side;
                let across = normal.cross(Vec3::Z).normalize_or(Vec3::X);
                let up = normal.cross(across);
                let radius = if puff {
                    0.54
                } else if twin {
                    0.32
                } else {
                    0.41
                };
                let count = if puff { 20 } else { 12 };
                for i in 0..count {
                    let angle = TAU * i as f32 / count as f32;
                    self.lock(&mut parts[1 + i % 3], 23, |t| {
                        let theta = angle + 1.92 * t;
                        let arc = (t * PI).sin();
                        let curl = if puff {
                            0.073 * (18. * t + angle * 3.).sin()
                        } else {
                            0.
                        };
                        let r = (radius * arc + curl) * size;
                        let center = normal * (0.92 + 1.63 * radius * size * t);
                        let p = center + r * (across * theta.cos() + up * theta.sin());
                        (
                            p,
                            (if puff { 0.205 } else { 0.134 }) * size * (1. - 0.42 * t.powi(6)),
                        )
                    });
                }
            }
        }
        if style == "cameo" {
            self.cameo(parts);
            return;
        }
        // Wisps at the temples break up the pulled-back hairline.
        for side in [-1., 1.] {
            self.lock(&mut parts[2], 20, |t| {
                let temple = if matches!(style, "fringe" | "braid") { 0.22 * (PI * t).sin() } else { 0. };
                let mut p = scalp(side * (0.43 + t * 0.75 + temple), 0.72 + 1.27 * t);
                p.x += side * (0.11 + 0.08 * (t * TAU).sin());
                p.z += 0.037 + 0.09 * t;
                (p, 0.094 * (1. - 0.97 * t.powi(3)))
            });
        }
    }

    // Stagger short, turning curls across the crown. Both ends return
    // through the fitted shell so changing volume never lifts the roots.
    fn close_coils(&self, parts: &mut [NativePart]) {
        let columns = (6 * self.sides) as usize;
        let rings = parts[0].positions.len() / columns - 1;
        for (row, count) in [1, 7, 13, 18, 22].into_iter().enumerate() {
            for i in 0..count {
                let phase = (i + row * 7) as f32 * 2.39996;
                let angle = TAU * (i as f32 + 0.37 * row as f32) / count as f32;
                let theta = 0.218 * row as f32 + 0.031 * phase.sin();
                let up = scalp(angle, theta).normalize();
                let across = Vec3::new(angle.cos(), 0., -angle.sin());
                let down = across.cross(up);
                // Sample a nearby fitted cap radius, without snapping curl
                // centres to the coarser rings of the mobile mesh.
                let column = ((angle / TAU * columns as f32).round() as usize) % columns;
                let ring = (theta / limit(angle) * rings as f32).round() as usize;
                let point = Vec3::from_array(parts[0].positions[ring * columns + column]);
                let root = ((point - self.center) / self.scale).length();
                let taper = 1. - 0.28 * (row as f32 / 4.).powi(4);
                let lift = (0.105 + 0.025 * phase.cos()) * self.width * taper;
                self.lock(&mut parts[1 + (i + row) % 3], 16, |t| {
                    let arch = (PI * t).sin().max(0.);
                    let turn = phase + TAU * 0.84 * t;
                    let curl = (across * turn.cos() + down * turn.sin()) * 0.083;
                    let p = up * (root - 0.066 + (0.066 + lift) * arch) + curl;
                    (p, taper * (0.046 + 0.04 * arch))
                });
            }
        }
    }

    fn short(&self, parts: &mut [NativePart], style: &str) {
        let coils = style == "crop";
        for i in 0..23 {
            let a = i as f32 * TAU / 23.;
            let phase = i as f32 * 2.39;
            // Tuck the quiff above the arch, leaving the ear coverage intact.
            let clearance = if coils { 0.36 } else { 0.28 };
            let arch = clearance * (1. - ((a.cos() - 0.54) / 0.35).powi(2)).max(0.);
            let height = limit(a) - 0.11 * (2. * a).cos() + 0.07 * phase.sin() - arch;
            self.lock(&mut parts[1 + i % 3], 20, |t| {
                let theta = 0.12 + (height - 0.12) * t;
                let wave = if coils {
                    0.087 * (t * 18. + phase).sin()
                } else {
                    0.
                };
                let angle = a - 0.63 * (1. - t) + wave;
                let mut p = scalp(angle, theta);
                p *= 1. + (0.025 + 0.035 * phase.sin() + wave) * self.width;
                if !coils {
                    p *= 1. - 0.135 * t.powi(9);
                }
                let r = if coils { 0.19 } else { 0.168 };
                (p, r * (1. - 0.95 * t.powi(7)))
            });
        }
        if coils {
            return;
        }
        // A fan with a common part. The front piece dips onto the forehead,
        // while the back pieces roll across the crown and tuck into the sides.
        for i in 0..7 {
            let s = i as f32 / 6.;
            self.lock(&mut parts[1 + i % 3], 24, |t| {
                let arch = (PI * t).sin();
                let a = -0.85 + t * (2.19 + 0.23 * s);
                let theta = 1.02 - 0.72 * s + 0.41 * t * t;
                let mut p = scalp(a, theta);
                if style == "sweep" {
                    p.y +=
                        self.width * (0.32 - 0.085 * s) * arch + 0.064 * (t * TAU + s * 3.).sin();
                    p.z += 0.105 * arch;
                    p.x += (0.21 - 0.35 * s) * arch;
                } else {
                    p.y += self.brow_lift * arch * (1. - s).powi(3)
                        + 0.12 * arch * self.width + 0.17 * t.powi(3) * (1. - s);
                    p.z += 0.06 * arch;
                    p.x -= 0.14 * (1. - t);
                }
                let r = (0.149 + 0.038 * (s * 9.).sin()) * (1. - 0.8 * t.powi(5));
                (p, r)
            });
        }
        // Side locks blend into the cheek line in front of the ears.
        for side in [-1., 1.] {
            self.lock(&mut parts[3], 17, |t| {
                let tuck = 0.26 * (PI * t).sin();
                let angle = side * (0.83 + 0.58 * t + tuck);
                let theta = 0.92 + t * 1.05;
                let mut p = scalp(angle, theta);
                p.x *= 1. - 0.14 * t * t;
                (p, 0.15 * (1. - 0.86 * t.powi(4)))
            });
        }
    }
}

fn mark_free(parts: &mut [NativePart], starts: &[usize; 3]) {
    for (part, start) in parts[1..].iter_mut().zip(starts) {
        part.material["studioFreeLocks"] = json!([start, part.positions.len()]);
    }
}

/// The Scout tail leaves the binding above the band and clears the
/// nape from behind. Only the swept roots belong to the scalp envelope.
pub(crate) fn scout_tail(part: &NativePart) -> Option<usize> {
    if !part.name.starts_with("hair:sculpt_scout_") { return None; }
    part.material["studioFreeLocks"][0].as_u64().map(|v| v as usize)
}

fn limit(a: f32) -> f32 {
    1.76 - 0.68 * a.cos() - 0.08 * (2. * a).cos()
}
fn scalp(a: f32, theta: f32) -> Vec3 {
    Vec3::new(theta.sin() * a.sin(), theta.cos(), theta.sin() * a.cos()) * 1.055
}
fn vertex(part: &mut NativePart, p: Vec3, uv: [f32; 2]) {
    part.positions.push(p.to_array());
    part.uvs.push(uv);
    // Crown weights bind every lock to the skull, including in reduced rigs.
    part.refs.push([881; 3]);
    part.ref_weights.push([1., 0., 0.]);
}
pub(super) fn build(coords: &[[f32; 3]], p: &Value, faces: &[u32], goggles: bool) -> Vec<NativePart> {
    let style = match p["hair"].as_str().unwrap_or("none") {
        "none" => match p["studioHair"].as_str() {
            Some(value) if STYLES.iter().any(|s| s.0 == value) => value,
            _ => return vec![],
        },
        stock if STOCK_STYLES.contains(&stock) => stock,
        _ => return vec![],
    };
    let point = |i: usize| Vec3::from_array(coords[i]);
    let front = point(237);
    let back = point(962);
    let top = point(881);
    let center = Vec3::new(
        top.x,
        point(11845).y + 0.14 * (top.y - point(11845).y),
        (front.z + back.z) * 0.5,
    );
    let height = p["modifiers"]["eyebrows/eyebrows-trans:down|up"]
        .as_f64().unwrap_or_default().clamp(0., 0.42) as f32;
    let mut brow_lift = height * 0.26;
    let plush = p["studioBrowDensity"] == "plush";
    if plush {
        // A rounded arch adds height of its own, even at the outer tip.
        match style {
            "cameo" | "plaits" | "pigtails" | "chignon" | "disco" | "pony" | "rolls"
            | "rope" | "slick" => brow_lift = 0.13 + 0.65 * brow_lift,
            "curtains" => brow_lift *= 1.65,
            _ => {}
        }
    }
    let head = Head {
        center,
        brow_lift,
        scale: Vec3::new(
            (point(7565).x - top.x).abs() * 1.04,
            top.y - center.y,
            front.z - center.z,
        ),
        // Receding cuts and the two single-shell bobs have authored edges.
        // Keep short fringes and the tapered sweep higher than open parts.
        front_arc: match style {
            "wisps" | "rim" | "tuft" | "mohawk" | "bob01" | "bob02" | "close_coils" | "bowl" | "undercut" => 0.,
            "barrel" | "scout" | "coilbun" | "temple" | "fringe" | "bevel" | "gibson" | "pomp" | "sidepony" | "sidebraid"
            | "beehive" | "flat" | "finger" | "sweep" | "part" => 0.,
            "pixie" | "cornrows" | "tousled" | "halo" | "crop" | "cameo"
            | "curtains" | "mane" | "disco" | "mullet" | "spikes" => 0.055,
            _ => 0.115,
        },
        width: match p["studioHairVolume"].as_str() {
            Some("sleek") => 0.58,
            Some("full") => 1.38,
            _ => 1.,
        },
        flip: if p["studioHairMirror"] == true {
            -1.
        } else {
            1.
        },
        sides: if p["detail"] == "low" || cfg!(any(target_os = "android", target_os = "ios")) {
            6
        } else {
            10
        },
    };
    // Stock presets can carry a separate dye (for example the violet
    // long bob). White is the neutral multiplier on an untinted proxy.
    let single_shell = matches!(style, "bob01" | "bob02");
    let color = p["hairTint"].as_str()
        .filter(|tint| single_shell && !tint.eq_ignore_ascii_case("#ffffff"))
        .or_else(|| p["hairColor"].as_str())
        .unwrap_or("#482919");
    // The tapered sweep leaves short roots exposed at the part and ears.
    // Keep them in the same hue as the dyed hair, including silver shades.
    let banded = p["hat"].as_str().is_some_and(crate::native_wardrobe::millinery::is_band);
    let tints: &[&str] = if single_shell {
        &["#ffffff"]
    } else if style == "wisps" {
        // All four groups are exposed locks, including the usual cap group.
        &["#ebe9e5", "#e1dfdf", "#ffffff", "#f2eee8"]
    } else if style == "curtains" && banded {
        // The ribbon presses the side locks level with the lining. Match
        // the exposed roots to the shaded lock instead of painting a dark
        // horizontal stripe through copper, blond or silver hair.
        &["#decbbf", "#dfccc0", "#ffffff", "#f2e2d5"]
    } else if matches!(style, "temple" | "tousled" | "undercut") {
        &["#c2c0bf", "#e1dfdf", "#ffffff", "#f2eee8"]
    } else {
        &["#916f60", "#dfccc0", "#ffffff", "#f2e2d5"]
    };
    // Cameo exposes a broad area of the lining at the temple. As the dye
    // approaches silver, fade the warm root shadow into a neutral shade.
    let cameo_root = if style == "cameo" {
        let light = crate::ara::rgb(color).into_iter().fold(1., f32::min);
        let blend = ((light - 0.35) / 0.40).clamp(0., 1.);
        let shade = |base: f32| (base + blend * (212. - base)).round() as u8;
        // Open bands flatten the roots into the swept locks. Soften the
        // contrast where the lining shows through under the rolled edge.
        let [r, g, b] = if banded { [200., 178., 164.] } else { [145., 111., 96.] };
        Some(format!("#{:02x}{:02x}{:02x}", shade(r), shade(g), shade(b)))
    } else {
        None
    };
    let mut parts: Vec<_> = tints
        .iter()
        .enumerate()
        .map(|(i, tint)| {
            let tint = if i == 0 { cameo_root.as_deref().unwrap_or(tint) } else { tint };
            let color = multiply_colors(color, tint);
            NativePart {
                name: format!("hair:sculpt_{style}_{i}"),
                positions: vec![],
                indices: vec![],
                uvs: vec![],
                refs: vec![],
                ref_weights: vec![],
                rigid_joint: None,
                skin_weight_source_topology: None,
                material: json!({"color":color,"roughness":0.61,"alpha":"opaque",
                    "pattern":"studio_fibre", "studioFibre":if i==0 && style!="wisps" {"cap"}else{"lock"},
                    "studioFinish":p["studioHairFinish"],"studioGroup":i,"studioReduced":head.sides==6}),
            }
        })
        .collect();
    if !single_shell && !matches!(style, "mohawk" | "rim" | "tuft" | "wisps") {
        let raised_arch = if style == "cascade"
            || (head.sides == 6 && plush && matches!(style, "cameo" | "curtains"))
        {
            height * 0.43
        } else {
            0.
        };
        head.cap(&mut parts[0], style, coords, faces, raised_arch);
    }
    match style {
        "bob01" | "bob02" => head.bob_shell(&mut parts[0], style == "bob02"),
        "tousled" => head.tousled(&mut parts),
        "temple" => head.temple(&mut parts),
        "pincurls" => head.pin_curls(&mut parts),
        "screen" => head.screen_wave(&mut parts),
        "mohawk" => head.crest(&mut parts),
        "cornrows" | "box_braids" | "crown_rows" => head.rows(&mut parts, style),
        "spirals" => head.spirals(&mut parts),
        "barrel" => head.barrel_curls(&mut parts, p["studioHairTuck"] == true),
        "cascade" => head.cascade(&mut parts, p["studioHairTuck"] == true),
        "ringlets" | "waves" | "bob" => head.curtain(&mut parts, style),
        "bowl" => head.bowl(&mut parts),
        "undercut" => head.undercut(&mut parts),
        "sidebraid" => head.side_braid(&mut parts, coords, faces),
        "coilbun" => head.curly_updo(&mut parts),
        "scout" => head.scout_pony(&mut parts),
        "close_coils" => head.close_coils(&mut parts),
        "part" | "sweep" | "crop" => head.short(&mut parts, style),
        "halo" | "curls" => head.coils(&mut parts, style == "halo"),
        "finger" => head.finger_waves(&mut parts),
        "pixie" | "feather" | "curtains" | "pomp" | "spikes" => head.layered(&mut parts, style),
        "wisps" => head.crown_wisps(&mut parts, coords, faces),
        "rim" | "tuft" => head.receding(&mut parts, style == "tuft"),
        "knots" | "flat" => head.textured(&mut parts, style == "flat"),
        "mullet" | "mane" | "straight" | "bevel" | "locs" | "twists" => {
            head.lengths(&mut parts, style)
        }
        "rolls" | "gibson" | "beehive" | "slick" => head.dressed(&mut parts, style, height),
        "disco" => head.disco_curls(&mut parts),
        "sidepony" | "rope" => head.tail(&mut parts, style == "rope"),
        _ => head.tied(&mut parts, style, goggles),
    }
    // A swept lock already has thickness. Stacking that thickness on the
    // comb's high guide made a second dome over the fitted scalp, especially
    // where a ribbon pinches the sides. Bring the crest back towards the
    // skull along its own radius, before fitting any headwear. Preserve the
    // lining, the rear bun, and the free ends below the temples.
    let compression = match style {
        "curtains" | "cameo" | "chignon" | "scout" => 0.73,
        "bob" | "bevel" => 0.68,
        "waves" => 0.57,
        "mane" => 0.40,
        "undercut" | "sidebraid" => 0.47,
        _ => 0.,
    };
    if compression > 0. {
        // Ease from the widest part of the bob into the crown instead
        // of making an abrupt shoulder above the ears.
        let start = if matches!(style, "bob" | "waves" | "bevel") { 0.04 } else { 0.29 };
        for part in &mut parts[1..] {
            let end = scout_tail(part).unwrap_or(part.positions.len());
            for point in &mut part.positions[..end] {
                let local = (Vec3::from(*point) - head.center) / head.scale;
                let rise = ((local.y - start) / (0.93 - start)).clamp(0., 1.);
                let r = local.length();
                if rise > 0. && r > 1.04 {
                    let blend = rise * rise * (3. - 2. * rise);
                    let inset = (r - 1.04) * compression * blend;
                    *point = (head.center + local * (1. - inset / r) * head.scale).to_array();
                }
            }
        }
    }
    if matches!(style, "box_braids" | "crown_rows") {
        mark_free(&mut parts, &[0; 3]);
    }
    if style == "crown_rows" {
        // Keep these rows fixed while the lengths move. Fan out from the
        // fitted hairline, interlacing two strands over each scalp section.
        for i in 0..9 {
            let a = (i as f32 - 4.) * 0.216;
            for strand in 0..2 {
                head.lock(&mut parts[1 + (i + strand) % 3], 24, |t| {
                    let phase = TAU * 4. * t + PI * strand as f32;
                    let theta = (limit(a) - 0.19) * (1. - t) + 0.16 * t;
                    let axis = scalp(a, theta);
                    let side = Vec3::new(a.cos(), 0., -a.sin());
                    let arch = (PI * t).sin().max(0.).sqrt();
                    let radius = 0.036 + 0.038 * arch;
                    let point = axis * (1.01 + 0.094 * arch + radius * 0.44 * phase.cos())
                        + side * (radius * 0.51 * phase.sin());
                    (point, radius)
                });
            }
        }
    }
    if supports_ribbon(style) && matches!(p["studioHairRibbon"].as_str(), Some("bow" | "scarf"))
        && matches!(p["hat"].as_str(), None | Some("none"))
    {
        parts.push(head.ribbon(style, p));
    }
    if head.flip < 0. {
        for part in &mut parts {
            for tri in part.indices.chunks_exact_mut(3) {
                tri.swap(0, 1);
            }
        }
    }
    parts
}

// Fitting needs the hanging strand ranges even for a still hairstyle.
// Disable their animation only after headwear and eyewear have been fitted.
pub(super) fn set_motion(parts: &mut [NativePart], p: &Value) {
    let gain = match p["studioHairMotion"].as_str() {
        Some("still") => 0.,
        Some("soft") => 0.48,
        _ => 1.,
    };
    for part in parts {
        if !part.material["studioFreeLocks"].is_array() { continue; }
        if gain == 0. {
            part.material
                .as_object_mut()
                .unwrap()
                .remove("studioFreeLocks");
        } else {
            // Only the short fabric tails move, through a fraction of the
            // displacement of the much longer ponytail or braid.
            let length = if part.material["studioAccent"] == true { 0.18 } else { 1. };
            part.material["studioFlex"] = json!(gain * length);
        }
    }
}

impl Head {
    fn comb(&self, parts: &mut [NativePart], target: Vec3, twin: bool, bangs: bool) {
        self.comb_roots(parts, target, twin, |a| {
            if bangs {
                0.15 * a.cos().max(0.)
            } else {
                // Sweep only the pair of exposed roots over the outer arches.
                // Keep the centre hairline and the ties in their original positions.
                self.brow_lift * (1. - ((a.cos() - 0.707) / 0.13).powi(2)).max(0.)
            }
        });
    }

    fn comb_roots(&self, parts: &mut [NativePart], target: Vec3, twin: bool, tuck: impl Fn(f32) -> f32) {
        // Comb the perimeter into one or two ties. Bring low styles over
        // the crown before descending to avoid a shortcut through the skull.
        for i in 0..28 {
            let a = TAU * (i as f32 + 0.5) / 28.;
            // Where a separate fringe covers the forehead, start the
            // gathered roots higher so they cannot pierce a broad brow.
            let start = scalp(a, limit(a) - tuck(a));
            let mut end = target;
            if twin {
                end.x *= a.sin().signum();
            }
            self.lock(&mut parts[1 + i % 3], 24, |t| {
                let arch = (PI * t).sin();
                let guide = Vec3::Y * (0.56 + 0.41 * a.cos()) + Vec3::X * 0.24 * a.sin();
                let mut point = (start.lerp(end, t) + guide * arch).normalize_or(Vec3::Y);
                // Start inside the cap. A visible cut end at every root makes
                // the hairline look like a comb, especially at the nape.
                point *= 1. + 0.11 * arch + 0.085 * t - 0.145 * (1. - t).powi(12);
                let radius = (0.082 + 0.087 * arch + 0.012 * t) * (0.82 + 0.18 * self.width);
                (point, radius)
            });
        }
    }
}

/// The portion below the shoulder is fitted as one section.
pub(crate) const BRAID_DROP: f32 = 0.48;

/// Fit the hanging plait as one piece before the local collision pass.
/// Offsetting individual strands against a lapel can undo the weave.
pub(super) fn drape_braid(parts: &mut [NativePart], body: &NativePart) -> Option<f32> {
    let start = |p: &NativePart| {
        if !p.name.starts_with("hair:sculpt_sidebraid_") { return None; }
        p.material["studioFreeLocks"][0].as_u64().map(|v| v as usize)
    };
    let mut inner = f32::INFINITY;
    let mut outer = f32::NEG_INFINITY;
    let mut bridge = f32::INFINITY;
    let mut base = f32::INFINITY;
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for part in parts.iter() {
        let Some(first) = start(part) else { continue };
        for (p, uv) in part.positions[first..].iter().zip(&part.uvs[first..]) {
            if uv[1] < 0.13 { base = base.min(p[1]); }
            if (0.19..=0.22).contains(&uv[1]) {
                inner = inner.min(p[0].abs());
                outer = outer.max(p[0].abs());
                bridge = bridge.min(p[1] + 0.26);
            }
            if uv[1] < BRAID_DROP { continue; }
            lo = lo.min(Vec3::from(*p));
            hi = hi.max(Vec3::from(*p));
        }
    }
    if !lo.is_finite() { return None; }

    // On longer necks, drop the bridge towards the worn shoulder.
    // The short-neck profile keeps the space required by a raised sleeve.
    let mut seam = f32::NEG_INFINITY;
    for part in parts.iter() {
        if part.name.starts_with("hair:") || part.name.starts_with("earrings:") { continue; }
        for &[x, y, _] in &part.positions {
            if x.signum() == hi.x.signum() && (inner..=outer).contains(&x.abs())
                && y < bridge
            {
                seam = seam.max(y);
            }
        }
    }
    let drop = if seam.is_finite() { ((bridge - seam - 0.65) * 1.7).clamp(0., 0.78) } else { 0. };
    lo.y -= drop;
    hi.y -= drop;

    // Positions here are decimetres. Reserve the lateral travel of the
    // moving tip and room for the raised seam of an open jacket.
    let mut front = f32::NEG_INFINITY;
    let mut ear = f32::NEG_INFINITY;
    for part in parts.iter().chain(std::iter::once(body)) {
        if part.name.starts_with("hair:") { continue; }
        let jewellery = part.name.starts_with("earrings:");
        for &[x, y, z] in &part.positions {
            if jewellery && x.signum() == hi.x.signum() { ear = ear.max(y); }
            if x >= lo.x - 0.26 && x <= hi.x + 0.26 && y >= lo.y - 0.18 && y <= hi.y + 0.12 {
                front = front.max(z);
            }
        }
    }
    let shift = (front + 0.20 - lo.z).clamp(0., 1.3);
    let lift = (ear + 0.10 - base).clamp(0., 0.70);
    for part in parts {
        let Some(first) = start(part) else { continue };
        for (p, uv) in part.positions[first..].iter_mut().zip(&part.uvs[first..]) {
            let fall = if ear.is_finite() { (uv[1] - 0.13) / 0.18 } else { (uv[1] - 0.035) / 0.175 };
            let fall = fall.clamp(0., 1.);
            p[1] -= drop * fall * fall * (3. - 2. * fall);
            let t = ((uv[1] - 0.19) / (BRAID_DROP - 0.19)).clamp(0., 1.);
            p[2] += shift * t * t * (3. - 2. * t);
            let tuck = ((uv[1] - 0.12) / 0.17).clamp(0., 1.);
            // Arc over the moving shoulder. Both ends of the arc meet
            // the head and chest guides with a continuous tangent.
            let shoulder = (1. - ((uv[1] - 0.21) / 0.21).powi(2)).max(0.);
            p[1] += lift * (1. - tuck * tuck * (3. - 2. * tuck)) + 0.26 * shoulder * shoulder;
        }
    }
    // Only protect the common section if its rearmost point clears
    // the body and every layer. Fall back to the collider on a capped fit.
    (front.is_finite() && lo.z + shift >= front + crate::native_hair::HAIR_CLEARANCE)
        .then_some(front)
}
