//! A continuous leather strap wraps over the collar. The barrels and lenses share a
//! rigid plane, independent of local folds in the scarf and shirt.
use super::*;

pub const ID: &str = "trail_goggles";
pub const LEATHER: &str = "#613723";
pub const BRASS: &str = "#e8ad52";
pub const GLASS: &str = "#285069";

pub(super) fn build(bib: &Bib, body: &NativePart, layered: bool, style: &Value) -> Vec<NativePart> {
    let mut strap = panel(
        format!("{ID}_0"),
        style["color"].as_str().unwrap_or(LEATHER),
        false,
    );
    let mut rim = panel(
        format!("{ID}_1"),
        style["color2"].as_str().unwrap_or(BRASS),
        true,
    );
    let mut lens = panel(
        format!("{ID}_2"),
        style["lensColor"].as_str().unwrap_or(GLASS),
        true,
    );
    rim.material["metallic"] = json!(0.55);
    lens.material["roughness"] = json!(0.16);
    let y = -1.60;
    let radius = 0.405;
    let half = 0.47;
    let local = |p: Vec3| (Vec3::from(bib.point(p)) - bib.center) / bib.unit;
    // Measure the entire footprint so the bridge clears a projecting knot.
    let mut back = 0.0_f32;
    for i in -8..=8 {
        for j in -4..=4 {
            let p = Vec3::new(i as f32 * 0.1, y + j as f32 * 0.1, 0.);
            back = back.max(local(p).z);
        }
    }
    back -= 0.10;
    let steps = if bib.low { 14 } else { 28 };
    // Revolve a section from its rear edge to the convex front. The
    // turned-in brass lip overlaps the perimeter of the glass.
    let lathe = |part: &mut NativePart, center: Vec3, rings: &[(f32, f32)]| {
        let mut prev = None;
        for &(r, depth) in rings {
            let start = part.positions.len() as u32;
            for j in 0..steps {
                let (sn, cs) = (TAU * j as f32 / steps as f32).sin_cos();
                let p = center + Vec3::new(cs * r, sn * r, depth);
                part.positions.push((bib.center + bib.unit * p).to_array());
                part.uvs.push([0.5 + cs * r, 0.5 + sn * r]);
                if let Some(a) = prev {
                    let k = (j + 1) % steps;
                    part.indices
                        .extend([a + j, a + k, start + j, a + k, start + k, start + j]);
                }
            }
            prev = Some(start);
        }
    };
    for side in [-1., 1.] {
        let center = Vec3::new(side * half, y, back);
        lathe(
            &mut strap,
            center,
            &[
                (0.002, 0.),
                (0.35, 0.),
                (radius, 0.048),
                (radius, 0.143),
                (0.36, 0.18),
            ],
        );
        lathe(
            &mut rim,
            center,
            &[
                (0.386, 0.097),
                (0.423, 0.127),
                (0.423, 0.218),
                (0.392, 0.256),
                (0.326, 0.256),
                (0.304, 0.22),
                (0.304, 0.15),
            ],
        );
        lathe(
            &mut lens,
            center,
            &[
                (0.337, 0.19),
                (0.302, 0.236),
                (0.22, 0.271),
                (0.107, 0.288),
                (0.002, 0.295),
            ],
        );
        let start = Vec3::new(side * 0.79, -0.47, 0.025);
        let end = center + Vec3::new(side * 0.254, 0.236, 0.075);
        bib.fold(&mut strap, 16, |t| {
            let mut p = start.lerp(end, t);
            // Blend from the fitted tab into the rigid leather barrel.
            let depth = local(Vec3::new(p.x, p.y, 0.)).z;
            p.z = (p.z - depth).max(0.025) * t + 0.035 * (1. - t);
            (p, Vec3::new(0.095, -side * 0.007, 0.), 0.034, 0.)
        });
        bib.bead(
            &mut rim,
            start + Vec3::new(-side * 0.006, -0.088, 0.06),
            Vec3::new(0.056, 0.056, 0.04),
        );
    }
    // Run a single band between the studded tabs, clearing the outer
    // collar on the way around the nape. Keep its cross-section flat.
    let (width, rear, seat) = bib.nape(body);
    let extra = if layered { 0.23 } else { 0. };
    let seat = seat + 0.18;
    let width = width + 0.20 + extra;
    let rear = rear - 0.22 - extra;
    let mid = (rear + 0.94) * 0.5;
    let path = |t: f32| {
        let side = t.signum();
        let u = t.abs();
        if u <= 1. {
            let (s, c) = (u * PI * 0.5).sin_cos();
            Vec3::new(side * width * s, seat, mid + (rear - mid) * c)
        } else {
            let a = Vec3::new(side * width, seat, mid);
            let b = Vec3::new(side * width, seat, 0.);
            let end = local(Vec3::new(side * 0.784, -0.56, 0.036));
            let b = b + Vec3::Z * (end.z * 0.86);
            let c = end + Vec3::new(side * 0.05, 0.49, 0.09);
            let k = u - 1.;
            a * (1. - k).powi(3)
                + b * (3. * k * (1. - k).powi(2))
                + c * (3. * k * k * (1. - k))
                + end * k.powi(3)
        }
    };
    let rings = if bib.low { 28 } else { 52 };
    let sides = if bib.low { 6 } else { 10 };
    let first = strap.positions.len() as u32;
    for i in 0..=rings {
        let t = 4. * i as f32 / rings as f32 - 2.;
        let tangent = (path(t + 0.001) - path(t - 0.001)).normalize_or_zero();
        let blend = (t.abs() - 1.).clamp(0., 1.);
        let wide = Vec3::Y.lerp(Vec3::X * t.signum(), blend);
        let normal = tangent.cross(wide).normalize_or_zero();
        let wide = normal.cross(tangent);
        for j in 0..sides {
            let (s, c) = (TAU * j as f32 / sides as f32).sin_cos();
            let p = path(t) + wide * (0.092 * c) + normal * (0.035 * s);
            strap.positions.push((bib.center + p * bib.unit).to_array());
            strap
                .uvs
                .push([i as f32 / rings as f32, j as f32 / sides as f32]);
            if i > 0 {
                let a = first + (i - 1) * sides;
                let k = (j + 1) % sides;
                strap.indices.extend([
                    a + j,
                    a + k,
                    a + j + sides,
                    a + k,
                    a + k + sides,
                    a + j + sides,
                ]);
            }
        }
    }
    // A raised saddle joins the two rims above the lens centres.
    let middle = Vec3::new(0., y + 0.06, back + 0.16);
    bib.fold(&mut rim, 10, |t| {
        let mut p = middle + Vec3::new((t - 0.5) * 0.26, 0.065 * (PI * t).sin(), 0.);
        p.z -= local(Vec3::new(p.x, p.y, 0.)).z;
        (p, Vec3::Y * 0.052, 0.054, 0.)
    });
    vec![strap, rim, lens]
}
