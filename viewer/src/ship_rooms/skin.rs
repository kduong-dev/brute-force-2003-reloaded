//! How wide a ship is inside (#983, `super`): its drawn skin as a map of half widths, by height and length, made from the
//! player's own hull mesh each time the ship is built. Its rooms' walls and ceilings follow it (`super::walls::Loft`), so no
//! number of the game's shape is kept in the code. It is made for a hull about its middle plane (x 0): what stands off to one
//! side, a pod or an arm, needs another.

use bevy::math::Vec3;

/// The places along one side of the map: the first (m), the step and how many.
pub type Places = (f32, f32, usize);
/// A crossing nearer the middle than this (m) is no side of the ship: a face that touches the middle
/// plane. Reloaded's own.
const MIDDLE: f32 = 1e-3;

/// The skin's half widths: per length and height, how far a level ray from the ship's middle plane goes
/// across before it first meets the skin (`near`) and where it meets it last (`far`), each the lesser of
/// the two sides (the two differ by the hull's own unevenness, centimetres). 0 where a side has no skin.
/// The two are the same but where the hull folds inward: at the landing legs' wells, whose roofs are
/// inside its sides.
pub struct Skin {
    heights: Places,
    lengths: Places,
    near: Vec<f32>,
    far: Vec<f32>,
}

impl Skin {
    /// The map of a skin's triangles (x across, y up, z along) at these heights and lengths.
    pub fn of(tris: &[[Vec3; 3]], heights: Places, lengths: Places) -> Skin {
        let ((y0, dy, rows), (z0, dz, columns)) = (heights, lengths);
        let mut near = [vec![f32::MAX; rows * columns], vec![f32::MAX; rows * columns]];
        let mut far = [vec![0.0f32; rows * columns], vec![0.0f32; rows * columns]];
        for [a, b, c] in tris {
            // (a triangle seen edge on from the side has no width to give)
            let d = (b.y - a.y) * (c.z - a.z) - (c.y - a.y) * (b.z - a.z);
            if d.abs() < 1e-9 {
                continue;
            }
            // (the map's points under the triangle, those on its edges too)
            let span = |lo: f32, hi: f32, first: f32, step: f32, n: usize| {
                let (i, j) = (((lo - first) / step - 1e-3).ceil().max(0.0) as usize, ((hi - first) / step + 1e-3).floor());
                i..(j + 1.0).clamp(0.0, n as f32) as usize
            };
            for i in span(a.z.min(b.z).min(c.z), a.z.max(b.z).max(c.z), z0, dz, columns) {
                for j in span(a.y.min(b.y).min(c.y), a.y.max(b.y).max(c.y), y0, dy, rows) {
                    let (y, z) = (y0 + j as f32 * dy, z0 + i as f32 * dz);
                    let u = ((y - a.y) * (c.z - a.z) - (c.y - a.y) * (z - a.z)) / d;
                    let v = ((b.y - a.y) * (z - a.z) - (y - a.y) * (b.z - a.z)) / d;
                    let x = a.x + u * (b.x - a.x) + v * (c.x - a.x);
                    if u < -1e-4 || v < -1e-4 || u + v > 1.0001 || x.abs() < MIDDLE {
                        continue;
                    }
                    let (side, at) = ((x < 0.0) as usize, i * rows + j);
                    near[side][at] = near[side][at].min(x.abs());
                    far[side][at] = far[side][at].max(x.abs());
                }
            }
        }
        let least = |m: &[Vec<f32>; 2]| m[0].iter().zip(&m[1]).map(|(a, b)| if a.max(*b) == f32::MAX { 0.0 } else { a.min(*b) }).collect();
        Skin { heights, lengths, near: least(&near), far: least(&far) }
    }

    /// The same map of a stretch whose inner folds are cut away with the rooms: what is met last is all there is.
    pub fn whole(mut self) -> Skin {
        self.near.clone_from(&self.far);
        self
    }

    /// The last length it is made at (z).
    pub fn end(&self) -> f32 {
        let (z0, dz, columns) = self.lengths;
        z0 + dz * (columns - 1) as f32
    }

    /// The least of map `m` at height `y` over the lengths within `window` m of `z` (the two on either
    /// side of it at least; past an end of the map it is as at that end), read between two heights in proportion.
    /// 0 over it and under it.
    fn least(&self, m: &[f32], y: f32, z: f32, window: f32) -> f32 {
        let ((y0, dy, rows), (z0, dz, columns)) = (self.heights, self.lengths);
        let (row, z, most) = ((y - y0) / dy, z.clamp(z0, self.end()), (columns - 1) as f32);
        let (first, last) = (((z - window - z0) / dz + 1e-3).floor().max(0.0), ((z + window - z0) / dz - 1e-3).ceil().clamp(0.0, most));
        if row < 0.0 || row > (rows - 1) as f32 {
            return 0.0;
        }
        let j = (row as usize).min(rows - 2);
        let share = row - j as f32;
        (first.min(last) as usize..=last as usize).map(|i| m[i * rows + j] * (1.0 - share) + m[i * rows + j + 1] * share).fold(f32::MAX, f32::min)
    }

    /// The half width inside at height `y`, the least within `window` m of `z` along the ship: how far
    /// across nothing of the skin is met.
    pub fn near(&self, y: f32, z: f32, window: f32) -> f32 {
        self.least(&self.near, y, z, window)
    }

    /// The half width to the outer skin at height `y`, the least within `window` m of `z` along the ship,
    /// whatever folds inward before it (a leg's well).
    pub fn far(&self, y: f32, z: f32, window: f32) -> f32 {
        self.least(&self.far, y, z, window)
    }

    /// How high the hull is still `half` m wide on each side round `z` (`far`), looked for upward from
    /// `from`.
    pub fn top(&self, z: f32, half: f32, window: f32, from: f32) -> f32 {
        let (y0, dy, rows) = self.heights;
        let end = y0 + dy * (rows - 1) as f32;
        let mut y = from;
        while y + dy < end && self.far(y + dy, z, window) >= half {
            y += dy;
        }
        y
    }
}

/// How wide a ship is inside along its whole length, whose skin is no one piece of its mesh from end to end: a map for each
/// stretch of it, from the nose to the tail.
pub struct Stretches(pub Vec<Skin>);

impl Stretches {
    /// The map of the stretch that `z` is in: the first that reaches so far back, or the last.
    pub fn at(&self, z: f32) -> &Skin {
        self.0.iter().find(|s| z <= s.end()).unwrap_or(&self.0[self.0.len() - 1])
    }

    /// See `Skin::near`: in the stretch at `z`.
    pub fn near(&self, y: f32, z: f32, window: f32) -> f32 {
        self.at(z).near(y, z, window)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The map of a pipe: from 2.5 m up to 12.5, and from z -24 to 7.
    fn skin(tris: &[[Vec3; 3]]) -> Skin {
        Skin::of(tris, (2.5, 0.05, 201), (-24.0, 0.1, 311))
    }

    /// A pipe along the ship, from z -20 to 5, whose section is `section` (its corners on the right side
    /// from the bottom up, mirrored on the left).
    fn pipe(section: &[(f32, f32)]) -> Vec<[Vec3; 3]> {
        let at = |(x, y): (f32, f32), z: f32| Vec3::new(x, y, z);
        section.windows(2).flat_map(|w| [1.0, -1.0].map(|s| {
            let (p, q) = ((w[0].0 * s, w[0].1), (w[1].0 * s, w[1].1));
            [[at(p, -20.0), at(q, -20.0), at(q, 5.0)], [at(p, -20.0), at(q, 5.0), at(p, 5.0)]]
        })).flatten().collect()
    }

    /// The map gives a plain pipe's widths, and with a shorter fold inside it both the fold's and the
    /// outer side's; nothing past its ends.
    #[test]
    fn a_pipe_is_as_wide_as_it_is() {
        let mut tris = pipe(&[(3.0, 3.0), (5.0, 5.0), (5.0, 9.0), (1.0, 11.0)]);
        let map = skin(&tris);
        for (y, half) in [(3.5, 3.5), (4.52, 4.52), (7.0, 5.0), (10.0, 3.0), (10.51, 1.98)] {
            assert!((map.near(y, -6.0, 0.5) - half).abs() < 0.01 && (map.far(y, -6.03, 0.0) - half).abs() < 0.01, "at {y}");
        }
        assert_eq!(map.near(11.5, -6.0, 0.1), 0.0);
        assert_eq!(map.near(7.0, 6.0, 0.1), 0.0);
        assert_eq!(map.near(7.0, 9.0, 0.5), 0.0);
        assert!((map.top(-6.0, 3.0, 0.5, 5.0) - 10.0).abs() < 0.051);
        // (a well: a fold 2 m from the middle up to y 5)
        tris.extend(pipe(&[(2.0, 3.0), (2.0, 5.0)]));
        let skin = skin(&tris);
        assert!((skin.near(4.0, -6.0, 0.5) - 2.0).abs() < 0.01 && (skin.far(4.0, -6.0, 0.5) - 4.0).abs() < 0.01);
        assert!((skin.near(7.0, -6.0, 0.5) - 5.0).abs() < 0.01);
    }

    /// The lesser side counts: a hull whose left side is nearer gives the left's.
    #[test]
    fn the_nearer_side_counts() {
        let mut tris = pipe(&[(4.0, 3.0), (4.0, 9.0)]);
        tris.iter_mut().flatten().filter(|p| p.x < 0.0).for_each(|p| p.x = -3.7);
        assert!((skin(&tris).far(6.0, -6.0, 0.5) - 3.7).abs() < 0.01);
    }
}
