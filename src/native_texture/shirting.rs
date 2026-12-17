//! Compact, two-dye shirting repeats.  Every calculation is in one 64px cell
//! so the sampler can repeat the tile without a visible edge.

fn mix(a: [f32; 3], b: [f32; 3], amount: f32) -> [f32; 3] {
    std::array::from_fn(|c| a[c] * (1. - amount) + b[c] * amount)
}

pub(super) fn print(
    pattern: &str,
    x: u32,
    y: u32,
    base: [f32; 3],
    accent: [f32; 3],
) -> Option<[f32; 3]> {
    let (px, py) = ((x % 64) as f32, (y % 64) as f32);
    let shadow = |dye| mix(base, accent, dye).map(|v| v * 0.64);
    let result = match pattern {
        "tartan" => {
            let stripe = |p: u32| match p % 64 {
                0..=1 | 27..=28 | 35..=36 | 62..=63 => 0.86,
                8..=22 => 1.,
                42..=51 => 0.71,
                _ => 0.,
            };
            let (warp, weft) = (stripe(x), stripe(y));
            let crossing = if (x + y) % 4 < 2 { 0.62 } else { 0.38 };
            mix(base, accent, warp * crossing + weft * (1. - crossing))
        }
        "windowpane" => {
            let d = (x % 64).min(y % 64);
            if d < 3 {
                accent
            } else if d == 6 {
                shadow(0.58)
            } else if x % 64 == 34 || y % 64 == 34 {
                mix(base, accent, 0.44)
            } else {
                base
            }
        }
        "lozenge" => {
            // Four rounded frames share a dark ground. Alternating the centre
            // and rim dyes makes the diagonal legible even on a folded sleeve.
            let alternate = (x % 64 < 32) != (y % 64 < 32);
            let dx = ((x % 32) as f32 - 15.5).abs();
            let dy = ((y % 32) as f32 - 15.5).abs();
            let radius = (dx - 7.).max(0.).hypot((dy - 7.).max(0.));
            let ground = shadow(0.94);
            let ivory = mix(base, [1.; 3], 0.76);
            let (rim, centre) = if alternate { (base, ivory) } else { (ivory, base) };
            if radius > 7. {
                ground
            } else if radius > 2. {
                rim
            } else if dx.max(dy) > 6. {
                centre
            } else if alternate {
                accent
            } else {
                ground
            }
        }
        "sunburst" => {
            // Stagger the two flowers in each repeat.
            let (dx, dy) = if (px - 16.).abs() + (py - 16.).abs() < 21. {
                (px - 16., py - 16.)
            } else {
                (px - 48., py - 48.)
            };
            let r = dx.hypot(dy);
            let petals = (dy.atan2(dx) * 8.).cos();
            if r < 3.8 {
                shadow(0.98)
            } else if r < 5. {
                mix(base, accent, 0.18)
            } else if r < 11.6 + 3.6 * petals {
                accent
            } else if (px - 16.).hypot(py - 48.) < 3. || (px - 48.).hypot(py - 16.) < 3. {
                shadow(0.34)
            } else {
                base
            }
        }
        "orbit" => {
            // Alternating elliptical chains with a contrasting inset.
            let qx = px % 32. - 16.;
            let qy = py % 32. - 16.;
            let r = if (x / 32 + y / 32) % 2 == 0 {
                qx.hypot(qy * 0.62)
            } else {
                qy.hypot(qx * 0.62)
            };
            if r < 3. {
                shadow(0.94)
            } else if r < 5. {
                mix(base, accent, 0.14)
            } else if r < 8.6 {
                accent
            } else if r < 10. {
                shadow(0.89)
            } else {
                base
            }
        }
        "paisley" => {
            let flip = if x < 32 { 1. } else { -1. };
            let v = py * flip - 32. * flip;
            let u = (px % 32. - 16.) * flip;
            let curl = u - 6. * ((v + 6.) / 17.).powi(2);
            let r = (curl / (10. - 0.20 * v)).hypot((v + 2.) / 20.);
            if r > 0.81 && r < 1. {
                accent
            } else if r < 0.69 && r > 0.54 {
                mix(base, accent, 0.66)
            } else if u.hypot(v + 8.) < 3.
                || (u + 9.).hypot(v - 12.) < 2.7
                || (u + 6.).hypot(v - 18.) < 1.9
            {
                accent
            } else {
                base
            }
        }
        "sprig" => {
            // Staggered branches with a pair of lance-shaped leaves.
            let dx = (px + 16. + 32. * (y / 32 % 2) as f32) % 64. - 32.;
            let dy = py % 32. - 16.;
            let buds = (dx - 3.).hypot(dy + 8.).min((dx + 3.).hypot(dy + 6.));
            if buds < 1.6 {
                shadow(0.82)
            } else if buds < 4.1 {
                accent
            } else if (dx + 0.35 * dy).abs() < 1. && (-7.0..12.).contains(&dy) {
                shadow(0.55)
            } else if ((dx.abs() - 6.) * 0.55).hypot(dy + 0.53 * dx.abs() - 6.) < 2.6 {
                mix(base, accent, 0.64)
            } else {
                base
            }
        }
        "hibiscus" => {
            let (dx, dy) = if (px - 16.).abs() + (py - 16.).abs() < 23. {
                (px - 16., py - 16.)
            } else { (48. - px, 48. - py) };
            let r = dx.hypot(dy);
            let petal = (dy.atan2(dx) * 5. + r * 0.18).cos();
            let leaf = (px % 32. - 16.) * 0.57;
            let blade = py % 32. - 16. - leaf;
            if r < 2.6 {
                accent
            } else if r < 10.9 + 4.1 * petal {
                mix(base, accent, if petal < -0.58 || r < 4.3 { 0.45 } else { 0.9 })
            } else if (x / 32 + y / 32) % 2 == 1 && leaf.hypot(blade) < 7.8 {
                mix(base, accent, if blade.abs() < 1. { 0.10 } else { 0.54 })
            } else { base }
        }
        "buffalo" => {
            let density = ((x / 32) % 2 + (y / 32) % 2) as f32 * 0.5;
            mix(base, accent, density)
        }
        _ => return None,
    };
    Some(result)
}
