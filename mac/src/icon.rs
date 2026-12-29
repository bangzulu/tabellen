//! Triangeln i menyraden ritas i koden, så appen inte behöver några bildfiler.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

/// RGBA-pixlar för en triangel med rundade hörn, kantutjämnad. `stroke` = None ger fylld triangel.
pub fn triangle(size: u32, color: [u8; 3], stroke: Option<f32>) -> Vec<u8> {
    let s = size as f32;
    let m = s * 0.08;
    let outer = [
        (s / 2.0, m + s * 0.02),
        (m, s - m - s * 0.04),
        (s - m, s - m - s * 0.04),
    ];
    let inner = stroke.map(|w| shrink(outer, w));
    const SS: u32 = 4; // översampling per axel
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let mut hits = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let px = x as f32 + (sx as f32 + 0.5) / SS as f32;
                    let py = y as f32 + (sy as f32 + 0.5) / SS as f32;
                    let inside =
                        contains(outer, px, py) && !inner.is_some_and(|t| contains(t, px, py));
                    hits += inside as u32;
                }
            }
            let a = (hits * 255 / (SS * SS)) as u8;
            out.extend_from_slice(&[color[0], color[1], color[2], a]);
        }
    }
    out
}

fn contains(t: [(f32, f32); 3], x: f32, y: f32) -> bool {
    let e =
        |(ax, ay): (f32, f32), (bx, by): (f32, f32)| (bx - ax) * (y - ay) - (by - ay) * (x - ax);
    let (d1, d2, d3) = (e(t[0], t[1]), e(t[1], t[2]), e(t[2], t[0]));
    (d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0) || (d1 <= 0.0 && d2 <= 0.0 && d3 <= 0.0)
}

/// Krymper triangeln mot inskrivna cirkelns mitt så att kanten blir `w` pixlar bred.
fn shrink(t: [(f32, f32); 3], w: f32) -> [(f32, f32); 3] {
    let len =
        |(ax, ay): (f32, f32), (bx, by): (f32, f32)| ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
    let (a, b, c) = (len(t[1], t[2]), len(t[2], t[0]), len(t[0], t[1]));
    let p = a + b + c;
    let cx = (a * t[0].0 + b * t[1].0 + c * t[2].0) / p;
    let cy = (a * t[0].1 + b * t[1].1 + c * t[2].1) / p;
    let area =
        ((t[1].0 - t[0].0) * (t[2].1 - t[0].1) - (t[2].0 - t[0].0) * (t[1].1 - t[0].1)).abs() / 2.0;
    let r = 2.0 * area / p;
    let k = ((r - w) / r).max(0.0);
    t.map(|(x, y)| (cx + (x - cx) * k, cy + (y - cy) * k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filled_and_outline() {
        let f = triangle(36, [242, 140, 0], None);
        let o = triangle(36, [0, 0, 0], Some(3.5));
        assert_eq!(f.len(), 36 * 36 * 4);
        let alpha = |v: &Vec<u8>, x: usize, y: usize| v[(y * 36 + x) * 4 + 3];
        assert_eq!(alpha(&f, 18, 22), 255); // mitten fylld
        assert_eq!(alpha(&o, 18, 22), 0); // mitten tom i konturen
        assert_eq!(alpha(&f, 1, 1), 0); // hörnet utanför
    }
}
