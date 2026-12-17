//! Fit a closed eyelid to each hm08 opening. The generic blink unit has
//! roughly fixed travel, but the aperture varies with head and expression.
//! All fitting happens once. The six-channel player still uses one blink.
use crate::native_character::{NativeCharacter, NativePart};
use bevy::prelude::{Vec2, Vec3};

// hm08 inner and outer canthus, upper margin, lower margin, upper centre.
const EYES: [[usize; 5]; 2] = [[7795, 11716, 6784, 7761, 6785], [1103, 5101, 0, 1069, 1]];
struct Lid {
    inner: Vec3,
    outer: Vec3,
    height: f32,
    bottom: f32,
    top: f32,
    anchor: u32,
}
impl Lid {
    fn width(&self) -> f32 {
        (self.outer.x - self.inner.x).abs()
    }
    fn s(&self, x: f32) -> f32 {
        (x - self.inner.x) / (self.outer.x - self.inner.x)
    }
    fn seam(&self, s: f32) -> f32 {
        let arch = 4. * s * (1. - s);
        let corners = self.inner.lerp(self.outer, s).y;
        let middle = self.bottom + 0.26 * self.height;
        corners + arch * (middle - (self.inner.y + self.outer.y) * 0.5)
    }
    fn open(&self, s: f32) -> f32 {
        let arch = (4. * s * (1. - s)).max(0.).powf(0.57);
        self.inner.lerp(self.outer, s).y + arch * (self.top - (self.inner.y + self.outer.y) * 0.5)
    }
}

pub(super) fn fit(c: &mut NativeCharacter, coords: &[[f32; 3]], floor: f32) {
    let point = |i: usize| (Vec3::from(coords[i]) - Vec3::Y * floor) * 0.1;
    let lids = EYES.map(|[a, b, u, l, m]| {
        let top = point(u).y.max(point(m).y);
        let bottom = point(l).y;
        Lid {
            inner: point(a),
            outer: point(b),
            height: top - bottom,
            bottom,
            top,
            anchor: m as u32,
        }
    });
    if lids.iter().any(|l| l.width() < 0.01 || l.height < 0.005) {
        return;
    }
    // On broad heads the lateral sclera can poke through the temple
    // even at rest. Roll the outer edge behind the canthus, leaving
    // the iris and the visible central portion of the globe untouched.
    let Some(eyes) = c.parts.iter_mut().find(|p| p.name == "Eyes") else {
        return;
    };
    for p in &mut eyes.positions {
        let lid = &lids[usize::from(p[0] < 0.)];
        let edge = smooth((lid.s(p[0]) - 0.89) / 0.25);
        let front = smooth((p[2] - lid.outer.z + 0.5 * lid.width()) / (0.35 * lid.width()));
        p[2] -= 0.105 * lid.width() * edge * front;
        // The rear half of the globe can also emerge through a narrow
        // temple in profile. Compress only the excess beyond the corner.
        // The visible socket and its margin keep their authored positions.
        let excess = (lid.s(p[0]) - 1.04).max(0.);
        p[0] -= (lid.outer.x - lid.inner.x) * excess * excess / (0.10 + excess);
    }
    let Some(body) = c.parts.iter().find(|p| p.name == "Body") else {
        return;
    };
    let Some(eyes) = c.parts.iter().find(|p| p.name == "Eyes") else {
        return;
    };
    // Identify each unit from its actual motion rather than relying on a
    // particular convention for the name of the actor's left eye.
    for lid in &lids {
        let Some((idx, name)) = c.face_names.iter().enumerate().find(|(i, n)| {
            n.starts_with("eyeBlink") && c.face_deltas[*i][lid.anchor as usize][1] < -0.001
        }) else {
            return;
        };
        let amplitude = crate::native_face::blink_amplitude(c, name);
        if amplitude < 0.01 {
            return;
        }
        let delta = &mut c.face_deltas[idx];
        let travel = -delta[lid.anchor as usize][1] * amplitude;
        for (i, d) in delta.iter_mut().enumerate() {
            let p = point(i);
            let s = lid.s(p.x);
            if !(-0.12..1.12).contains(&s) || (p.z - lid.inner.z).abs() > lid.width() * 0.45 {
                continue;
            }
            let mut motion = Vec3::from(*d) * amplitude;
            let closure = (-motion.y / travel).clamp(0., 1.);
            let u = s.clamp(0., 1.);
            if closure > 0.01 {
                // Retain the crease, straighten the margin and remove the
                // exaggerated forward roll of the generic closed lid.
                let target = lid.seam(u) - 0.065 * lid.height;
                let edge = smooth((closure - 0.38) / 0.46);
                motion.y =
                    (motion.y * (0.81 * lid.height / travel)) * (1. - edge) + (target - p.y) * edge;
                // Allow for the highest point of the iris as the gaze
                // swings under a wide or surprised upper lid.
                let arc = 4. * u * (1. - u);
                motion.z = motion.z * 0.52 + 0.04 * lid.width() * arc * smooth(closure / 0.35);
                motion.x *= 0.22;
            } else if p.y < lid.top && p.y > lid.bottom - lid.width() * 0.55 {
                // The lower lid rises a little to meet the upper one.
                let across = (4. * u * (1. - u)).max(0.).sqrt();
                let near = (1. - ((p.y - lid.bottom) / (0.49 * lid.width())).powi(2)).max(0.);
                let surface =
                    smooth((p.z - lid.inner.z + 0.19 * lid.width()) / (0.22 * lid.width()));
                let amount = across * near * near * surface;
                motion.y += (0.34 * lid.height + 0.012 * lid.width()) * amount;
                motion.z += 0.10 * lid.width() * amount;
            }
            *d = (motion / amplitude).to_array();
        }
    }
    let Some(index) = c.parts.iter().position(|p| {
        p.name == "Eyelashes"
            && p.material["name"]
                .as_str()
                .is_some_and(|n| n.starts_with("cartoon_eyelashes"))
    }) else {
        return;
    };
    let blink = crate::native_face::offsets(c, body, 0);
    let feminine = c.recipe.params["gender"].as_f64().unwrap_or(1.) < 0.5;
    let mut lash = c.parts[index].clone();
    lash.positions.clear();
    lash.refs.clear();
    lash.ref_weights.clear();
    lash.indices.clear();
    lash.uvs.clear();
    for lid in &lids {
        let open = surface(lid, body, eyes, None);
        let shut = surface(lid, body, eyes, Some(&blink));
        ribbon(lid, &mut lash, &mut c.lash_blink, &open, &shut, feminine);
    }
    c.parts[index] = lash;
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
type Triangle = (Vec3, Vec3, Vec3, f32);
fn surface(
    lid: &Lid,
    body: &NativePart,
    eyes: &NativePart,
    blink: Option<&[[f32; 3]]>,
) -> Vec<Triangle> {
    let mut triangles = Vec::new();
    for (part, offset) in [(body, blink), (eyes, None)] {
        for tri in part.indices.chunks_exact(3) {
            let at = |i: u32| {
                Vec3::from(part.positions[i as usize])
                    + offset.map_or(Vec3::ZERO, |d| Vec3::from(d[i as usize]))
            };
            let a = at(tri[0]);
            if !(-0.5..1.5).contains(&lid.s(a.x))
                || (a.y - lid.bottom).abs() > 1.3 * lid.width()
                || a.z < lid.inner.z - lid.width()
            {
                continue;
            }
            let ab = at(tri[1]) - a;
            let ac = at(tri[2]) - a;
            let det = ab.truncate().perp_dot(ac.truncate());
            if det.abs() > 1e-12 {
                triangles.push((a, ab, ac, 1. / det));
            }
        }
    }
    triangles
}
fn depth(triangles: &[Triangle], p: Vec2, fallback: f32) -> f32 {
    let mut z = f32::NEG_INFINITY;
    for &(a, ab, ac, inv) in triangles {
        let q = p - a.truncate();
        let v = q.perp_dot(ac.truncate()) * inv;
        let w = ab.truncate().perp_dot(q) * inv;
        if v >= 0. && w >= 0. && v + w <= 1. {
            z = z.max(a.z + ab.z * v + ac.z * w);
        }
    }
    if z.is_finite() { z } else { fallback }
}
fn ribbon(
    lid: &Lid,
    lash: &mut NativePart,
    blink: &mut Vec<[f32; 3]>,
    open: &[Triangle],
    shut: &[Triangle],
    feminine: bool,
) {
    let width = lid.width();
    const N: u32 = 28;
    for i in 0..=N + 3 {
        let s = (i.min(N) as f32 / N as f32) * 0.96 + 0.025;
        let flick = i.saturating_sub(N) as f32 / 3.;
        let root = lid.inner.lerp(lid.outer, s);
        let x = root.x + root.x.signum() * width * flick * if feminine { 0.12 } else { 0.065 };
        let thick = width
            * (if feminine { 0.105 } else { 0.070 })
            * (0.52 + 0.48 * s)
            * smooth(s * 8.)
            * (1. - 0.97 * flick);
        let k = lash.positions.len() as u32;
        for side in [-0.43, 0.57] {
            let pos = |triangles: &[Triangle], y: f32| {
                let p = Vec2::new(x, y + side * thick + flick * width * 0.065);
                let z = depth(triangles, p, root.z) + width * 0.032;
                p.extend(z)
            };
            let start = pos(open, lid.open(s));
            let end = pos(shut, lid.seam(s));
            lash.positions.push(start.to_array());
            blink.push((end - start).to_array());
            lash.refs.push([lid.anchor; 3]);
            lash.ref_weights.push([1., 0., 0.]);
            lash.uvs.push([s, side + 0.43]);
        }
        if i > 0 {
            let mut indices = [k - 2, k, k + 1, k - 2, k + 1, k - 1];
            if root.x < 0. {
                indices.reverse();
            }
            lash.indices.extend(indices);
        }
    }
}
