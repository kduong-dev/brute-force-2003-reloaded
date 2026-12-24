//! Shapes of Reloaded's own, put together into few meshes (#984).
//!
//! What Reloaded adds to the game's models (the hummer's cab interior, play_vehicle_cab.rs) is built here in code from plain shapes,
//! boxes, bars, rings, flat panels, and from the game's own props (`Shapes::place`), all in one frame, the model's. Everything drawn
//! with one look goes into one mesh (`Part`), however many shapes that is, so an interior of a hundred shapes and twenty props costs
//! as many draws as it has looks. A look is whatever the caller tells materials apart by.
//!
//! Only one side of a flat panel is drawn (a level's material culls back faces unless it is two-sided), the side toward the point given
//! with it; a box's, a bar's and a ring's outer sides are. A panel's texture is laid flat on it from the side it faces most, `scale` repeats
//! a metre, or fills it as a picture does.

use bevy::asset::RenderAssetUsages;
use bevy::math::{Mat4, Vec2, Vec3};
use bevy::render::mesh::{Indices, Mesh, PrimitiveTopology};

use crate::bf::character::Geoset;

/// How often a bar's texture repeats a metre: the design's own default (#984).
const BAR_SCALE: f32 = 0.5;

/// What a shape is drawn with: the material it goes to and its own colour there (linear; white leaves the texture as it is).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint<L> {
    pub look: L,
    pub colour: [f32; 3],
}

impl<L> Paint<L> {
    /// A look's texture as it is.
    pub const fn plain(look: L) -> Self {
        Paint { look, colour: [1.0; 3] }
    }
}

/// Everything drawn with one look: a mesh's vertices (`mesh`), in the model's frame.
#[derive(Clone, Debug)]
pub struct Part<L> {
    pub look: L,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    /// each vertex's paint (`Paint::colour`), linear
    pub colours: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl<L> Part<L> {
    /// The part as a mesh; its colours are left out where every one is white.
    pub fn mesh(&self) -> Mesh {
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs.clone())
            .with_inserted_indices(Indices::U32(self.indices.clone()));
        if self.colours.iter().any(|c| *c != [1.0; 4]) {
            m.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colours.clone());
        }
        m
    }

    /// The part as its middle (its box's) and its mesh about it: how a see-through part is hung, as the renderer sorts those by where they
    /// hang.
    pub fn centred(&self) -> (Vec3, Mesh)
    where
        L: Clone,
    {
        let (lo, hi) = box_round(self.positions.iter().map(|p| Vec3::from(*p))).unwrap_or_default();
        let middle = (lo + hi) / 2.0;
        let mut about = self.clone();
        about.positions.iter_mut().for_each(|p| *p = (Vec3::from(*p) - middle).to_array());
        (middle, about.mesh())
    }
}

/// The box round `points` (its corners), None with none.
fn box_round(points: impl Iterator<Item = Vec3>) -> Option<(Vec3, Vec3)> {
    points.fold(None, |b, p| match b {
        None => Some((p, p)),
        Some((lo, hi)) => Some((lo.min(p), hi.max(p))),
    })
}

/// The shapes put together so far, a part a look, in the order the looks were first used.
#[derive(Clone, Debug)]
pub struct Shapes<L> {
    pub parts: Vec<Part<L>>,
}

impl<L> Default for Shapes<L> {
    fn default() -> Self {
        Shapes { parts: vec![] }
    }
}

/// The two axes a panel's texture is laid along, from its normal: the plane it faces most (z and y for one facing along x, x and z
/// along y, x and y along z), as the design's script lays them.
fn plane_axes(normal: Vec3) -> (usize, usize) {
    let n = normal.abs();
    if n.x >= n.y && n.x >= n.z { (2, 1) } else if n.y >= n.z { (0, 2) } else { (0, 1) }
}

impl<L: Copy + PartialEq> Shapes<L> {
    /// The part of `look`, made if it's the first shape with it.
    fn part(&mut self, look: L) -> &mut Part<L> {
        let i = self.parts.iter().position(|p| p.look == look).unwrap_or_else(|| {
            self.parts.push(Part { look, positions: vec![], normals: vec![], uvs: vec![], colours: vec![], indices: vec![] });
            self.parts.len() - 1
        });
        &mut self.parts[i]
    }

    /// A flat convex panel, its corners in order round it either way, drawn on the side that faces along `side`, with each corner's
    /// texture place from `uv` and its light from `lit`: the normal there, given the corner and the panel's own. Nothing for one with no
    /// area.
    fn panel(&mut self, paint: Paint<L>, corners: &[Vec3], side: Vec3, uv: impl Fn(usize, Vec3, Vec3) -> Vec2, lit: impl Fn(Vec3, Vec3) -> Vec3) {
        // (Newell's sum: right for a panel whose first three corners lie in a line)
        let normal = (0..corners.len()).map(|i| corners[i].cross(corners[(i + 1) % corners.len()])).sum::<Vec3>().normalize_or_zero();
        if normal == Vec3::ZERO {
            return;
        }
        let turned = normal.dot(side) < 0.0;
        let part = self.part(paint.look);
        let first = part.positions.len() as u32;
        let out = if turned { -normal } else { normal };
        for (i, c) in corners.iter().enumerate() {
            part.positions.push(c.to_array());
            part.normals.push(lit(*c, out).to_array());
            part.uvs.push(uv(i, *c, normal).to_array());
            part.colours.push([paint.colour[0], paint.colour[1], paint.colour[2], 1.0]);
        }
        for i in 1..corners.len() as u32 - 1 {
            part.indices.extend(if turned { [first, first + i + 1, first + i] } else { [first, first + i, first + i + 1] });
        }
    }

    /// A flat convex panel seen from `from`, its corners in order round it, its texture repeating `scale` times a metre (`plane_axes`).
    pub fn polygon(&mut self, paint: Paint<L>, corners: &[Vec3], from: Vec3, scale: f32) {
        self.curved(paint, corners, from, scale, |_, own| own);
    }

    /// A `polygon` that is a piece of a curved surface: `lit` gives the surface's normal at each corner (a unit long), from the corner and
    /// the panel's own normal, so that the light goes over from one panel to the next without an edge.
    pub fn curved(&mut self, paint: Paint<L>, corners: &[Vec3], from: Vec3, scale: f32, lit: impl Fn(Vec3, Vec3) -> Vec3) {
        let middle = corners.iter().sum::<Vec3>() / corners.len() as f32;
        self.panel(paint, corners, from - middle, |_, c, normal| {
            let (u, v) = plane_axes(normal);
            Vec2::new(c[u] * scale, -c[v] * scale)
        }, lit);
    }

    /// A `polygon` of four corners.
    pub fn quad(&mut self, paint: Paint<L>, corners: [Vec3; 4], from: Vec3, scale: f32) {
        self.polygon(paint, &corners, from, scale);
    }

    /// A flat panel seen from `from` that a texture fills once: its corners are the picture's bottom left, bottom right, top right and
    /// top left.
    pub fn picture(&mut self, paint: Paint<L>, corners: [Vec3; 4], from: Vec3) {
        const PLACES: [Vec2; 4] = [Vec2::new(0.0, 1.0), Vec2::new(1.0, 1.0), Vec2::new(1.0, 0.0), Vec2::new(0.0, 0.0)];
        let middle = corners.iter().sum::<Vec3>() / 4.0;
        self.panel(paint, &corners, from - middle, |i, _, _| PLACES[i], |_, own| own);
    }

    /// The closed solid of two four-cornered ends, `a` and `b`, whose corners go round the same way: six panels facing out.
    fn solid(&mut self, paint: Paint<L>, a: [Vec3; 4], b: [Vec3; 4], scale: f32) {
        let middle = (a.iter().sum::<Vec3>() + b.iter().sum::<Vec3>()) / 8.0;
        let sides = (0..4).map(|k| [a[k], a[(k + 1) % 4], b[(k + 1) % 4], b[k]]);
        for face in sides.chain([a, b]) {
            // (seen from far outside, away from the solid's middle)
            let out = face.iter().sum::<Vec3>() / 4.0 - middle;
            self.quad(paint, face, middle + out * 1.0e3, scale);
        }
    }

    /// A box between two opposite corners, its texture repeating `scale` times a metre.
    pub fn block(&mut self, paint: Paint<L>, a: Vec3, b: Vec3, scale: f32) {
        let (lo, hi) = (a.min(b), a.max(b));
        let end = |z: f32| [Vec3::new(lo.x, lo.y, z), Vec3::new(hi.x, lo.y, z), Vec3::new(hi.x, hi.y, z), Vec3::new(lo.x, hi.y, z)];
        self.solid(paint, end(lo.z), end(hi.z), scale);
    }

    /// A straight bar from `a` to `b`, `width` across (level) and `height` deep.
    pub fn bar(&mut self, paint: Paint<L>, a: Vec3, b: Vec3, width: f32, height: f32) {
        let [across, up] = bar_axes(a, b);
        let (s, u) = (across * width / 2.0, up * height / 2.0);
        let end = |p: Vec3| [p - s - u, p + s - u, p + s + u, p - s + u];
        self.solid(paint, end(a), end(b), BAR_SCALE);
    }

    /// The `n` points of a circle of radius `r` round `centre`, from `right` toward `up` (its plane's axes; `up` needn't be a unit long:
    /// a circle laid on a leaning panel).
    fn circle(centre: Vec3, r: f32, n: usize, right: Vec3, up: Vec3) -> impl Iterator<Item = Vec3> {
        (0..n).map(move |k| {
            let a = std::f32::consts::TAU * k as f32 / n as f32;
            centre + right * r * a.cos() + up * r * a.sin()
        })
    }

    /// A ring of `n` bars `width` thick round `centre`, in the plane of `right` and `up`.
    #[allow(clippy::too_many_arguments)]
    pub fn ring(&mut self, paint: Paint<L>, centre: Vec3, r: f32, n: usize, width: f32, right: Vec3, up: Vec3) {
        let p: Vec<Vec3> = Self::circle(centre, r, n, right, up).collect();
        for k in 0..n {
            self.bar(paint, p[k], p[(k + 1) % n], width, width);
        }
    }

    /// A round panel seen from `from`, in the plane of `right` and `up`; the texture's middle circle fills it (0.49 of the picture's
    /// width out from its middle, so its edge never shows).
    #[allow(clippy::too_many_arguments)]
    pub fn disc(&mut self, paint: Paint<L>, centre: Vec3, r: f32, n: usize, right: Vec3, up: Vec3, from: Vec3) {
        let p: Vec<Vec3> = Self::circle(centre, r, n, right, up).collect();
        self.panel(paint, &p, from - centre, |k, _, _| {
            let a = std::f32::consts::TAU * k as f32 / n as f32;
            Vec2::new(0.5 + 0.49 * a.cos(), 0.5 - 0.49 * a.sin())
        }, |_, own| own);
    }

    /// The triangles of `g` (a geoset of one of the game's meshes) that `keep` passes, by their three corners in the mesh's own frame,
    /// set down by `at`. Each is wound to face along its corners' normals, as a level's meshes are (`level_scene`); with `inside`, the
    /// other way: the back of a surface the game draws from one side only.
    pub fn place(&mut self, paint: Paint<L>, g: &Geoset, keep: impl Fn(&[Vec3; 3]) -> bool, at: Mat4, inside: bool) {
        let turn = at.inverse().transpose();
        let part = self.part(paint.look);
        // (only the corners the kept triangles use, each once)
        let mut moved: Vec<Option<u32>> = vec![None; g.positions.len()];
        for t in g.indices.chunks_exact(3) {
            let t = [t[0] as usize, t[1] as usize, t[2] as usize];
            if t.iter().any(|&i| i >= g.positions.len()) || !keep(&t.map(|i| Vec3::from(g.positions[i]))) {
                continue;
            }
            let mut corners = t.map(|i| {
                *moved[i].get_or_insert_with(|| {
                    let n = g.normals.get(i).map_or(Vec3::Y, |n| Vec3::from(*n));
                    let n = turn.transform_vector3(if inside { -n } else { n }).normalize_or(Vec3::Y);
                    part.positions.push(at.transform_point3(Vec3::from(g.positions[i])).to_array());
                    part.normals.push(n.to_array());
                    part.uvs.push(g.uvs.get(i).copied().unwrap_or_default());
                    part.colours.push([paint.colour[0], paint.colour[1], paint.colour[2], 1.0]);
                    part.positions.len() as u32 - 1
                })
            });
            let [a, b, c] = corners.map(|i| Vec3::from(part.positions[i as usize]));
            let n: Vec3 = corners.iter().map(|&i| Vec3::from(part.normals[i as usize])).sum();
            if (b - a).cross(c - a).dot(n) < 0.0 {
                corners.swap(1, 2);
            }
            part.indices.extend(corners);
        }
        // (nothing kept of the look's first shape: no part)
        self.parts.retain(|p| !p.indices.is_empty());
    }

    /// The box round everything put together so far (its corners), None with nothing.
    pub fn bounds(&self) -> Option<(Vec3, Vec3)> {
        box_round(self.parts.iter().flat_map(|p| &p.positions).map(|p| Vec3::from(*p)))
    }
}

/// The two axes across a bar from `a` to `b`: level, and square to both (an upright bar's level one is x).
pub fn bar_axes(a: Vec3, b: Vec3) -> [Vec3; 2] {
    let along = (b - a).normalize_or(Vec3::Z);
    let level = along.cross(Vec3::Y);
    let across = if level.length() > 0.05 { level.normalize() } else { Vec3::X };
    [across, across.cross(along).normalize()]
}

/// The box round a geoset's triangles that `keep` passes, over several geosets: where a prop's own middle and bottom are
/// (`standing`). None where nothing is kept.
pub fn bounds_of<'a>(geosets: impl IntoIterator<Item = &'a Geoset>, keep: impl Fn(&Geoset, &[Vec3; 3]) -> bool) -> Option<(Vec3, Vec3)> {
    let mut b: Option<(Vec3, Vec3)> = None;
    for g in geosets {
        for t in g.indices.chunks_exact(3) {
            let t = [t[0], t[1], t[2]].map(|i| g.positions.get(i as usize).map_or(Vec3::ZERO, |p| Vec3::from(*p)));
            if keep(g, &t) {
                let (lo, hi) = b.unwrap_or((t[0], t[0]));
                b = Some((t.iter().fold(lo, |m, p| m.min(*p)), t.iter().fold(hi, |m, p| m.max(*p))));
            }
        }
    }
    b
}

/// Where a prop of box `bounds` goes to stand at `at`: the middle of its bottom put there, turned by `yaw` degrees about the upright
/// (counter-clockwise from above) and `scale` times its size. With `lying` its middle, not its bottom, is put there.
pub fn standing(bounds: (Vec3, Vec3), at: Vec3, yaw: f32, scale: f32, lying: bool) -> Mat4 {
    let (lo, hi) = bounds;
    let middle = (lo + hi) / 2.0;
    let from = if lying { middle } else { Vec3::new(middle.x, lo.y, middle.z) };
    Mat4::from_translation(at) * Mat4::from_rotation_y(yaw.to_radians()) * Mat4::from_scale(Vec3::splat(scale)) * Mat4::from_translation(-from)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Paint<u8> = Paint { look: 1, colour: [0.5, 0.0, 0.0] };
    const WALL: Paint<u8> = Paint::plain(2);

    /// Each triangle's middle and the way it faces, by its winding.
    fn faces(p: &Part<u8>) -> Vec<(Vec3, Vec3)> {
        p.indices.chunks_exact(3).map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(p.positions[i as usize]));
            ((a + b + c) / 3.0, (b - a).cross(c - a).normalize())
        }).collect()
    }

    /// A panel is drawn on the side it's seen from, whichever way round its corners are given, and its normals point there.
    #[test]
    fn a_panel_faces_whoever_looks_at_it() {
        let floor = [Vec3::ZERO, Vec3::X, Vec3::new(1.0, 0.0, 1.0), Vec3::Z];
        let round = [floor[3], floor[2], floor[1], floor[0]];
        for corners in [floor, round] {
            for (from, side) in [(Vec3::Y * 2.0, Vec3::Y), (Vec3::Y * -2.0, Vec3::NEG_Y)] {
                let mut s = Shapes::default();
                s.quad(WALL, corners, from, 2.0);
                assert_eq!(s.parts[0].indices.len(), 6);
                for (_, n) in faces(&s.parts[0]) {
                    assert!(n.distance(side) < 1e-5, "{n}");
                }
                assert!(s.parts[0].normals.iter().all(|n| Vec3::from(*n).distance(side) < 1e-5));
            }
        }
        // (two repeats a metre along x and z)
        let mut s = Shapes::default();
        s.quad(WALL, floor, Vec3::Y, 2.0);
        assert_eq!(s.parts[0].uvs, vec![[0.0, 0.0], [2.0, 0.0], [2.0, -2.0], [0.0, -2.0]]);
        // (as a piece of a curved surface its light is bent, not the side it's drawn on; and any number of corners)
        let mut s = Shapes::default();
        s.curved(WALL, &floor[..3], Vec3::NEG_Y, 2.0, |c, own| (own + c).normalize());
        assert_eq!(faces(&s.parts[0]).iter().map(|f| f.1).collect::<Vec<_>>(), vec![Vec3::NEG_Y]);
        assert!(Vec3::from(s.parts[0].normals[1]).distance(Vec3::new(1.0, -1.0, 0.0).normalize()) < 1e-6);
    }

    /// A box's, a bar's and a ring's panels all face out, and shapes of one look share a part.
    #[test]
    fn solids_face_out() {
        let mut s = Shapes::default();
        s.block(RED, Vec3::new(1.0, 1.0, 1.0), Vec3::new(-1.0, 0.0, 2.0), 1.0);
        assert_eq!(faces(&s.parts[0]).len(), 12);
        for (at, n) in faces(&s.parts[0]) {
            assert!((at - Vec3::new(0.0, 0.5, 1.5)).dot(n) > 0.0, "{at} {n}");
        }
        assert_eq!(s.bounds(), Some((Vec3::new(-1.0, 0.0, 1.0), Vec3::new(1.0, 1.0, 2.0))));
        for (a, b) in [(Vec3::ZERO, Vec3::new(0.2, 1.0, 0.3)), (Vec3::ZERO, Vec3::Y), (Vec3::X, Vec3::ZERO)] {
            let mut s = Shapes::default();
            s.bar(RED, a, b, 0.1, 0.2);
            for (at, n) in faces(&s.parts[0]) {
                assert!((at - (a + b) / 2.0).dot(n) > 0.0, "{a} to {b}: {at} {n}");
            }
        }
        s.block(WALL, Vec3::ZERO, Vec3::ONE, 1.0);
        s.ring(RED, Vec3::ZERO, 1.0, 8, 0.1, Vec3::X, Vec3::Z);
        assert_eq!((s.parts.len(), s.parts[0].indices.len()), (2, 36 * 9));
        // (the red one's colour goes with its vertices, the plain one's mesh has none)
        assert!(s.parts[0].mesh().attribute(Mesh::ATTRIBUTE_COLOR).is_some() && s.parts[1].mesh().attribute(Mesh::ATTRIBUTE_COLOR).is_none());
    }

    /// A bar's width lies level and its depth square to it.
    #[test]
    fn a_bar_lies_level() {
        let mut s = Shapes::default();
        s.bar(RED, Vec3::ZERO, Vec3::Z * 2.0, 0.4, 0.1);
        assert_eq!(s.bounds(), Some((Vec3::new(-0.2, -0.05, 0.0), Vec3::new(0.2, 0.05, 2.0))));
    }

    /// A part about its middle (`Part::centred`): the box's middle, and the mesh moved by it, so that the two together are the part.
    #[test]
    fn a_part_hangs_about_its_middle() {
        let mut s = Shapes::default();
        s.block(RED, Vec3::new(1.0, 2.0, 3.0), Vec3::new(2.0, 4.0, 7.0), 1.0);
        let (at, mesh) = s.parts[0].centred();
        assert_eq!(at, Vec3::new(1.5, 3.0, 5.0));
        let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("no corners") };
        assert_eq!(box_round(p.iter().map(|p| Vec3::from(*p))), Some((Vec3::new(-0.5, -1.0, -2.0), Vec3::new(0.5, 1.0, 2.0))));
    }

    /// One geoset of two triangles, upright, facing +z.
    fn card() -> Geoset {
        Geoset { positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 4.0, 0.0], [0.0, 4.0, 0.0]], normals: vec![[0.0, 0.0, 1.0]; 4],
                 uvs: vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]], joints: vec![], weights: vec![],
                 indices: vec![0, 1, 2, 0, 3, 2], material: 7, indoor: false, frames: vec![] }
    }

    /// A prop stands on its bottom's middle, turned and scaled, faces the way its normals say (a card's two triangles are wound both
    /// ways), or its back with `inside`; triangles not kept leave no vertices behind.
    #[test]
    fn a_prop_stands_where_it_is_put() {
        let g = card();
        let b = bounds_of([&g], |_, _| true).unwrap();
        assert_eq!(b, (Vec3::ZERO, Vec3::new(2.0, 4.0, 0.0)));
        let at = standing(b, Vec3::new(5.0, 1.0, -3.0), 90.0, 0.5, false);
        let mut s = Shapes::default();
        s.place(WALL, &g, |_| true, at, false);
        // (a quarter turn: what faced +z faces +x)
        for (_, n) in faces(&s.parts[0]) {
            assert!(n.distance(Vec3::X) < 1e-5, "{n}");
        }
        let (lo, hi) = s.bounds().unwrap();
        assert!(lo.distance(Vec3::new(5.0, 1.0, -3.5)) < 1e-5 && hi.distance(Vec3::new(5.0, 3.0, -2.5)) < 1e-5, "{lo} {hi}");
        let mut back = Shapes::default();
        back.place(WALL, &g, |_| true, at, true);
        assert!(faces(&back.parts[0]).iter().all(|(_, n)| n.distance(Vec3::NEG_X) < 1e-5));
        // (lying: its middle where it's put)
        assert!(standing(b, Vec3::ZERO, 0.0, 1.0, true).transform_point3(Vec3::new(1.0, 2.0, 0.0)).length() < 1e-6);
        let mut half = Shapes::default();
        half.place(WALL, &g, |t| t.iter().any(|p| p.y == 0.0 && p.x > 0.0), Mat4::IDENTITY, false);
        assert_eq!((half.parts[0].positions.len(), half.parts[0].indices.len()), (3, 3));
        let mut none = Shapes::default();
        none.place(WALL, &g, |_| false, Mat4::IDENTITY, false);
        assert!(none.parts.is_empty());
    }
}
