//! Flat shapes cut by planes, for the troop ship's rooms (#983, `super`): the game's own faces that pass
//! through a room are cut where the room is, drawn ones and collision ones alike. Plain geometry,
//! Reloaded's own.

use bevy::math::{Vec2, Vec3};

/// Within this (m) of a plane a corner lies on it (`split`): well over the rounding of coordinates of
/// some tens of metres, well under anything drawn. Reloaded's own.
const ON: f32 = 1e-4;
/// A piece with less area than this (m2) is dropped (`less`): a sliver two cuts left, 1 cm by 1 cm.
/// Reloaded's own.
const SLIVER: f32 = 1e-4;

/// A corner of a shape that can be cut: where it is, and the corner part of the way to another.
pub trait Corner: Copy {
    /// Its place.
    fn at(&self) -> Vec3;
    /// The corner `share` of the way from this one to `to`.
    fn mix(&self, to: &Self, share: f32) -> Self;
}

impl Corner for Vec3 {
    fn at(&self) -> Vec3 {
        *self
    }

    fn mix(&self, to: &Self, share: f32) -> Self {
        self.lerp(*to, share)
    }
}

/// A corner of a drawn triangle: its place, its normal and its place on the texture (v down, as the
/// game's meshes have it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub at: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
}

impl Corner for Vertex {
    fn at(&self) -> Vec3 {
        self.at
    }

    fn mix(&self, to: &Self, share: f32) -> Self {
        Vertex { at: self.at.lerp(to.at, share), normal: self.normal.lerp(to.normal, share).normalize_or(self.normal), uv: self.uv.lerp(to.uv, share) }
    }
}

/// The side of a plane that `n` points away from: the points p with n . p <= d.
#[derive(Clone, Copy, Debug)]
pub struct Half {
    pub n: Vec3,
    pub d: f32,
}

/// A convex shape's area times its normal (Newell's sum, halved), by its winding.
pub fn area(shape: &[impl Corner]) -> Vec3 {
    (0..shape.len()).map(|k| shape[k].at().cross(shape[(k + 1) % shape.len()].at())).sum::<Vec3>() * 0.5
}

/// A convex shape as triangles, all from its first corner, wound as it is.
pub fn fan<C: Corner>(shape: &[C]) -> impl Iterator<Item = [C; 3]> + '_ {
    (1..shape.len().max(2) - 1).map(|k| [shape[0], shape[k], shape[k + 1]])
}

/// A convex shape cut along a plane: its part in `half` and its part outside, either empty when there is
/// none. One that lies in the plane counts as inside.
pub fn split<C: Corner>(shape: &[C], half: &Half) -> (Vec<C>, Vec<C>) {
    let over: Vec<f32> = shape.iter().map(|c| half.n.dot(c.at()) - half.d).map(|v| if v.abs() < ON { 0.0 } else { v }).collect();
    if over.iter().all(|&v| v <= 0.0) {
        return (shape.to_vec(), vec![]);
    }
    if over.iter().all(|&v| v >= 0.0) {
        return (vec![], shape.to_vec());
    }
    let (mut inside, mut outside) = (vec![], vec![]);
    for k in 0..shape.len() {
        let next = (k + 1) % shape.len();
        if over[k] <= 0.0 {
            inside.push(shape[k]);
        }
        if over[k] >= 0.0 {
            outside.push(shape[k]);
        }
        if over[k] * over[next] < 0.0 {
            let c = shape[k].mix(&shape[next], over[k] / (over[k] - over[next]));
            inside.push(c);
            outside.push(c);
        }
    }
    (inside, outside)
}

/// The part of a convex shape within every one of `halves` (empty when there is none).
pub fn within<C: Corner>(shape: &[C], halves: &[Half]) -> Vec<C> {
    let mut rest = shape.to_vec();
    for h in halves {
        rest = split(&rest, h).0;
        if rest.len() < 3 {
            return vec![];
        }
    }
    rest
}

/// A convex cell of space: the inside of its planes.
#[derive(Clone, Debug)]
pub struct Cell(pub Vec<Half>);

impl Cell {
    /// The cell that holds `points`, each of its planes facing one of `ways` and `slack` m outside the
    /// farthest point that way.
    pub fn round(points: &[Vec3], ways: &[Vec3], slack: f32) -> Cell {
        Cell(ways.iter().map(|w| w.normalize_or_zero()).filter(|n| *n != Vec3::ZERO)
            .map(|n| Half { n, d: points.iter().map(|p| n.dot(*p)).fold(f32::MIN, f32::max) + slack }).collect())
    }

    /// The box from `lo` to `hi`.
    pub fn of_box(lo: Vec3, hi: Vec3) -> Cell {
        Cell::round(&[lo, hi], &[Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z], 0.0)
    }

    /// Whether `p` is in it.
    pub fn holds(&self, p: Vec3) -> bool {
        self.0.iter().all(|h| h.n.dot(p) <= h.d)
    }
}

/// What is left of a convex shape outside `cell`: convex pieces, wound as it was. A shape that doesn't
/// pass through the cell comes back whole.
pub fn less<C: Corner>(shape: &[C], cell: &Cell) -> Vec<Vec<C>> {
    let mut left = vec![];
    let mut rest = shape.to_vec();
    for h in &cell.0 {
        let (inside, outside) = split(&rest, h);
        if inside.len() < 3 || area(&inside).length() < SLIVER {
            return vec![shape.to_vec()];
        }
        if outside.len() >= 3 && area(&outside).length() >= SLIVER {
            left.push(outside);
        }
        rest = inside;
    }
    left
}

/// What is left of a convex shape outside every one of `cells` (`less`, one cell after another).
pub fn less_all<C: Corner>(shape: &[C], cells: &[Cell]) -> Vec<Vec<C>> {
    cells.iter().fold(vec![shape.to_vec()], |pieces, cell| pieces.iter().flat_map(|p| less(p, cell)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square of side 2 in the plane z = 0, facing +z, round the origin.
    const SQUARE: [Vec3; 4] = [Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, -1.0, 0.0), Vec3::new(1.0, 1.0, 0.0), Vec3::new(-1.0, 1.0, 0.0)];

    /// A cut shares a shape between a plane's two sides, both still facing its way; one wholly on a side
    /// isn't touched, and one that lies in the plane counts as inside.
    #[test]
    fn a_plane_shares_a_shape() {
        let (inside, outside) = split(&SQUARE, &Half { n: Vec3::X, d: 0.5 });
        assert!((area(&inside).z - 3.0).abs() < 1e-5 && (area(&outside).z - 1.0).abs() < 1e-5);
        assert!(split(&SQUARE, &Half { n: Vec3::X, d: 2.0 }).1.is_empty());
        assert!(split(&SQUARE, &Half { n: Vec3::Z, d: 0.0 }).1.is_empty());
        assert_eq!(fan(&SQUARE).count(), 2);
    }

    /// A box in the middle of a square leaves a frame of the rest's area, all of it outside the box; a box
    /// beside it leaves it whole, corner for corner.
    #[test]
    fn a_cell_leaves_a_hole() {
        let hole = Cell::of_box(Vec3::new(-0.5, -0.25, -1.0), Vec3::new(0.5, 0.25, 1.0));
        let left = less(&SQUARE, &hole);
        assert!((left.iter().map(|p| area(p).z).sum::<f32>() - 3.5).abs() < 1e-5);
        for p in &left {
            let middle = p.iter().sum::<Vec3>() / p.len() as f32;
            assert!(!hole.holds(middle) && area(p).z > 0.0);
        }
        let beside = Cell::of_box(Vec3::new(3.0, -1.0, -1.0), Vec3::new(4.0, 1.0, 1.0));
        assert_eq!(less(&SQUARE, &beside), vec![SQUARE.to_vec()]);
        // two cells that overlap cut what they cover once
        let two = [hole, Cell::of_box(Vec3::new(0.0, -0.25, -1.0), Vec3::new(0.75, 0.25, 1.0))];
        assert!((less_all(&SQUARE, &two).iter().map(|p| area(p).z).sum::<f32>() - 3.375).abs() < 1e-5);
    }

    /// A cut goes through a drawn corner's normal and texture place as through its place.
    #[test]
    fn a_cut_keeps_the_texture_in_place() {
        let v = |x: f32, y: f32| Vertex { at: Vec3::new(x, y, 0.0), normal: Vec3::Z, uv: Vec2::new(x * 0.5, -y) };
        let (inside, _) = split(&[v(0.0, 0.0), v(4.0, 0.0), v(4.0, 2.0), v(0.0, 2.0)], &Half { n: Vec3::X, d: 1.0 });
        assert_eq!(inside.len(), 4);
        for c in inside {
            assert!((c.uv - Vec2::new(c.at.x * 0.5, -c.at.y)).length() < 1e-5 && c.normal == Vec3::Z);
        }
    }
}
