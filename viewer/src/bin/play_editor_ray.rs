//! The map editor's ray at what's drawn (#839; a child of play_editor_select.rs, whose `pick` asks
//! `MeshRays::nearest` for the drawn face the pointer meets first). Reloaded's own, in place of
//! bevy_picking's `MeshRayCast`: that one's triangle test is a copy of GPL-3.0 code (Scratchapixel's
//! `raytri.cpp`, #817's licence sweep, viewer/docs/release.md), which the selection's use of it put in
//! the exe. Nothing else in Reloaded used bevy_picking's mesh ray cast, and viewer/Cargo.toml now
//! leaves its feature (`bevy_mesh_picking_backend`) out, so none of it is built.
//!
//! It keeps the rules `MeshRayCast::cast_ray` followed as the selection called it (bevy_picking
//! 0.16.1 `mesh_picking/ray_cast/mod.rs`, with `MeshRayCastSettings::default()`,
//! `RayCastVisibility::Visible`, the selection's filter and its first hit), and in #839's comparison
//! it picked what that picked (1,649 selections on five maps, viewer/docs/editor.md "Verified"); where
//! it departs from it is listed below the rules:
//!  - **what it meets**: a drawn mesh (`Mesh3d`) with a box (`Aabb`: bevy's `calculate_bounds` gives
//!    none to one with `NoFrustumCulling`, such as ale_fx's particles' quads), shown in the hierarchy
//!    (`InheritedVisibility`), whose mesh is in `Assets<Mesh>`: a triangle list (Reloaded's one other
//!    kind, the lines along an invisible wall's edges, #700, has no faces to meet: its panel has) with
//!    float positions, indexed by U16 or U32 indices or not at all. A character's skinned
//!    meshes have `NoFrustumCulling` (scene.rs: their box would be the bind pose's), so neither this
//!    nor `cast_ray` meets them; an NPC is met by its body, in `pick` (play.rs `ray_body`).
//!  - **how**: by its box first (`Frame::box_entry`), then by each of its triangles (`front_hit`,
//!    Möller and Trumbore's test), from the front alone. A triangle seen from behind or edge on is
//!    passed through: `cast_ray` culls the back faces of a 3D mesh without `RayCastBackfaces`
//!    (`Backfaces::Cull`), and nothing in Reloaded has one. The front is the face bevy draws, its
//!    corners counter-clockwise as the ray sees them in the world (the mesh pipeline's
//!    `FrontFace::Ccw`).
//!  - **which**: the nearest hit within the caller's reach. The meshes are met nearest box first, and
//!    one whose box begins past the nearest hit so far isn't looked at, so of two hits as near the
//!    one whose box the ray enters first wins (as `cast_ray`'s stable sort kept the first of two as
//!    near; two boxes entered at once go by entity, where `cast_ray`'s order came from its threads).
//!    The filter (`keep`) is asked of each mesh whose box the ray meets, before its triangles.
//!
//! Where it departs from `cast_ray` (#839's review; bevy's test itself, `intersections.rs`, wasn't
//! read for this one):
//!  - a frame that mirrors: it meets the side bevy draws (below). No selectable mesh's frame mirrors
//!    (#839's count): the game's mirrored meshes have it in their vertices, and level_scene.rs
//!    `mesh_of` winds their triangles along their normals;
//!  - a face seen nearly edge on: its floor is the paper's (EPSILON), so a face `cast_ray` met nearly
//!    edge on can be passed through;
//!  - a hit has to be ahead of the ray's start (t > 0), where `cast_ray` took one at it (t ≥ 0);
//!  - an index list whose length isn't a multiple of 3: its whole triangles are tested, the one or two
//!    indices left over passed over;
//!  - a ray through a triangle's very edge: the rounding there may differ (u and w are compared with
//!    the determinant before anything is divided).
//!
//! The ray is taken into each mesh's frame (the inverse of its `GlobalTransform`), where its box and
//! its vertices are, rather than each vertex into the world: an affine map keeps where a point lies
//! along a line, so the `t` found there is the world's distance along the unit ray. For the test to be
//! the world's, a frame that mirrors (its determinant under 0) has each triangle's corners taken the
//! other way round, and the determinant's floor is the world's (`Frame::of`).

use bevy::ecs::system::SystemParam;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::primitives::Aabb;

use super::*;

/// The least determinant (`front_hit`'s, in the world) a triangle met from the front has: under it,
/// it's met edge on (the ray in or along its plane) or from behind. Möller and Trumbore's EPSILON,
/// the 0.000001 of their listing ("Fast, Minimum Storage Ray/Triangle Intersection", 1997). With
/// the unit ray the determinant is twice the triangle's area seen along it (m²), so this is a face
/// whose area across the ray is under half a square millimetre: none a pointer picks.
const EPSILON: f32 = 1e-6;

/// What the selection's ray meets (`nearest`): the drawn meshes, their boxes, places and whether
/// they're shown, and the meshes' vertices. `MeshRayCast`'s queries, of what Reloaded draws
/// (`Mesh3d`; it has no `Mesh2d` or `SimplifiedMesh`).
#[derive(SystemParam)]
pub(super) struct MeshRays<'w, 's> {
    meshes: Res<'w, Assets<Mesh>>,
    drawn: Query<'w, 's, (Entity, &'static Mesh3d, &'static Aabb, &'static GlobalTransform, &'static InheritedVisibility)>,
}

impl MeshRays<'_, '_> {
    /// The shown mesh the ray from `origin` along unit `dir` meets first from the front, of those
    /// `keep` lets through, no farther than `reach` (m): its entity and how far along (see the
    /// module's notes).
    pub(super) fn nearest(&self, origin: Vec3, dir: Vec3, reach: f32, keep: impl Fn(Entity) -> bool) -> Option<(Entity, f32)> {
        let shown = self.drawn.iter().filter(|(.., shown)| shown.get()).map(|(e, mesh, b, place, _)| (e, mesh, b, place));
        nearest(&self.meshes, shown, origin, dir, reach, keep)
    }
}

/// The nearest front hit of the ray from `origin` along unit `dir` on the meshes `drawn` (each its
/// entity, mesh, box and place), of those `keep` lets through, no farther than `reach`: its entity
/// and how far along. The boxes the ray meets within `reach` go nearest first (`MeshRays::nearest`'s
/// rules), each mesh's triangles looked at until a box begins past the nearest hit.
fn nearest<'a>(meshes: &Assets<Mesh>, drawn: impl Iterator<Item = (Entity, &'a Mesh3d, &'a Aabb, &'a GlobalTransform)>, origin: Vec3, dir: Vec3,
               reach: f32, keep: impl Fn(Entity) -> bool) -> Option<(Entity, f32)> {
    let mut met: Vec<(f32, Entity, Frame, &Mesh3d)> = drawn.filter_map(|(e, mesh, b, place)| {
        let frame = Frame::of(place, origin, dir)?;
        let near = frame.box_entry(b).filter(|&near| near <= reach)?;
        Some((near, e, frame, mesh))
    }).collect();
    // (the entity settles a tie, so the order is the same however the sort goes about it)
    met.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut best: Option<(Entity, f32)> = None;
    for (near, e, frame, mesh) in met {
        let within = best.map_or(reach, |(_, t)| t);
        if near > within {
            break;
        }
        if !keep(e) {
            continue;
        }
        let Some(mesh) = meshes.get(&mesh.0) else { continue };
        if let Some(t) = frame.mesh_hit(mesh, within) {
            if best.is_none_or(|(_, b)| t < b) {
                best = Some((e, t));
            }
        }
    }
    best
}

/// The ray in a mesh's frame (`Frame::of`): its start and its direction there (the direction not
/// made unit again, so a `t` there is the world's), the determinant's floor there, and whether the
/// frame mirrors.
#[derive(Clone, Copy, Debug)]
struct Frame {
    origin: Vec3,
    dir: Vec3,
    floor: f32,
    mirrors: bool,
}

impl Frame {
    /// The ray from `origin` along `dir` in the frame of a mesh placed at `place`. A determinant there
    /// is the world's over the frame's (`front_hit`: the triple product of three vectors grows by the
    /// determinant of the map they go through), so EPSILON's floor is divided by the frame's; one that
    /// mirrors turns a triangle's corners round as the world sees them. None for a frame that can't be
    /// undone (a scale of 0, or one so small that its inverse isn't a finite f32): with no frame to
    /// take the ray into, its mesh isn't tested at all, and `nearest` passes it over.
    fn of(place: &GlobalTransform, origin: Vec3, dir: Vec3) -> Option<Frame> {
        let to_world = place.affine();
        let det = to_world.matrix3.determinant();
        if det == 0.0 {
            return None;
        }
        let back = to_world.inverse();
        back.is_finite().then(|| Frame { origin: back.transform_point3(origin), dir: back.transform_vector3(dir), floor: EPSILON / det.abs(), mirrors: det < 0.0 })
    }

    /// How far along the ray it enters box `b` (in this frame: an `Aabb` is its mesh's), 0 if it starts
    /// inside: the slabs' test, each axis's pair of planes cutting the ray where it's between them, the
    /// box where it's between all three pairs. None if it misses the box or the box is behind it.
    fn box_entry(&self, b: &Aabb) -> Option<f32> {
        let (lo, hi) = (Vec3::from(b.min()), Vec3::from(b.max()));
        let (mut enter, mut leave) = (0.0f32, f32::INFINITY);
        for k in 0..3 {
            let (o, d) = (self.origin[k], self.dir[k]);
            if d == 0.0 {
                // (along the slab: in it all the way, or never)
                if !(lo[k] <= o && o <= hi[k]) {
                    return None;
                }
            } else {
                let (a, b) = ((lo[k] - o) / d, (hi[k] - o) / d);
                enter = enter.max(a.min(b));
                leave = leave.min(a.max(b));
            }
        }
        (enter <= leave).then_some(enter)
    }

    /// The nearest of `mesh`'s triangles the ray meets from the front (`front_hit`), no farther than
    /// `within`: how far along. None for a mesh with none, one that isn't a triangle list or one
    /// without float positions; a triangle whose index is past the vertices is passed over.
    fn mesh_hit(&self, mesh: &Mesh, within: f32) -> Option<f32> {
        if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
            return None;
        }
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
        match mesh.indices() {
            Some(Indices::U16(i)) => self.nearest_of(at, i.chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]), within),
            Some(Indices::U32(i)) => self.nearest_of(at, i.chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]), within),
            // (not indexed: each three vertices a triangle)
            None => self.nearest_of(at, (0..at.len() / 3).map(|n| [3 * n, 3 * n + 1, 3 * n + 2]), within),
        }
    }

    /// The nearest of the triangles `tris` (each its three corners' places in `at`) the ray meets from
    /// the front, no farther than `within`.
    fn nearest_of(&self, at: &[[f32; 3]], tris: impl Iterator<Item = [usize; 3]>, within: f32) -> Option<f32> {
        let mut best: Option<f32> = None;
        for [a, b, c] in tris {
            let (Some(&a), Some(&b), Some(&c)) = (at.get(a), at.get(b), at.get(c)) else { continue };
            // (a frame that mirrors turns the corners round in the world: taken the other way)
            let corners = if self.mirrors { [a, c, b] } else { [a, b, c] }.map(Vec3::from);
            if let Some(t) = front_hit(self.origin, self.dir, corners, self.floor) {
                if t <= best.unwrap_or(within) {
                    best = Some(t);
                }
            }
        }
        best
    }
}

/// How far along the ray from `origin` along `dir` it meets triangle `v` from the front, ahead of its
/// start: Möller and Trumbore's test with back faces culled (Tomas Möller and Ben Trumbore, "Fast,
/// Minimum Storage Ray/Triangle Intersection", journal of graphics tools 2(1), 1997, its culling
/// branch). A point of the triangle is v0 + u e1 + w e2 (the edges e1 = v1 - v0 and e2 = v2 - v0;
/// u, w ≥ 0 and u + w ≤ 1), and it's on the ray where origin + t dir is that point, three equations
/// in t, u and w whose matrix's columns are -dir, e1 and e2. Cramer's rule solves them with triple
/// products: with p = dir × e2, s = origin - v0 and q = s × e1, the determinant is e1 · p, and t, u
/// and w are e2 · q, s · p and dir · q over it. The determinant is also -dir · (e1 × e2), so it's over
/// 0 where the ray meets the face its corners go counter-clockwise round, bevy's front; at `floor` or
/// under (EPSILON, `Frame::of`) the triangle is met edge on or from behind, and passed through. Then
/// u and w are checked against the determinant before it divides anything, as the paper's culling
/// branch does, and t is divided last. Its edges and corners are its own (u or w at 0, u + w at 1).
/// Every test is written so that a NaN fails it.
fn front_hit(origin: Vec3, dir: Vec3, v: [Vec3; 3], floor: f32) -> Option<f32> {
    let (e1, e2) = (v[1] - v[0], v[2] - v[0]);
    let p = dir.cross(e2);
    let det = e1.dot(p);
    if !(det > floor) {
        return None;
    }
    let s = origin - v[0];
    let u = s.dot(p);
    if !(0.0 <= u && u <= det) {
        return None;
    }
    let q = s.cross(e1);
    let w = dir.dot(q);
    if !(0.0 <= w && u + w <= det) {
        return None;
    }
    let t = e2.dot(q) / det;
    (t > 0.0).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::RenderAssetUsages;

    /// The triangle of the tests: in the plane z = 0, its corners counter-clockwise seen from +z (its
    /// front faces +z).
    const TRI: [Vec3; 3] = [Vec3::ZERO, Vec3::X, Vec3::Y];

    /// `front_hit` with the world's floor (a frame that doesn't scale).
    fn hit(origin: Vec3, dir: Vec3) -> Option<f32> {
        front_hit(origin, dir, TRI, EPSILON)
    }

    /// A ray down onto the triangle's middle meets it 5 m on; one beside it misses.
    #[test]
    fn a_hit_and_a_miss() {
        assert_eq!(hit(Vec3::new(0.25, 0.25, 5.0), Vec3::NEG_Z), Some(5.0));
        assert_eq!(hit(Vec3::new(0.75, 0.75, 5.0), Vec3::NEG_Z), None);
        assert_eq!(hit(Vec3::new(-0.01, 0.5, 5.0), Vec3::NEG_Z), None);
        // (aslant, from the front: (0.25, 0.25, 0) reached from 3 m up and 4 m across, 5 m on)
        let from = Vec3::new(0.25 - 4.0, 0.25, 3.0);
        let t = hit(from, (Vec3::new(0.25, 0.25, 0.0) - from).normalize()).unwrap();
        assert!((t - 5.0).abs() < 1e-5, "{t}");
    }

    /// An edge and a corner are the triangle's: the ray down through the middle of each edge and onto
    /// each corner meets it.
    #[test]
    fn its_edges_and_corners_are_met() {
        for at in [Vec3::new(0.5, 0.0, 5.0), Vec3::new(0.0, 0.5, 5.0), Vec3::new(0.5, 0.5, 5.0), Vec3::new(0.0, 0.0, 5.0), Vec3::new(1.0, 0.0, 5.0),
                   Vec3::new(0.0, 1.0, 5.0)] {
            assert_eq!(hit(at, Vec3::NEG_Z), Some(5.0), "{at}");
        }
        // (just past the long edge: a miss)
        assert_eq!(hit(Vec3::new(0.5, 0.5001, 5.0), Vec3::NEG_Z), None);
    }

    /// A ray along the triangle's plane meets nothing, over it or in it; nor does one a hair off it,
    /// edge on under EPSILON.
    #[test]
    fn a_ray_along_its_plane_misses() {
        assert_eq!(hit(Vec3::new(0.25, 0.25, 1.0), Vec3::X), None);
        assert_eq!(hit(Vec3::new(-1.0, 0.25, 0.0), Vec3::X), None);
        assert_eq!(hit(Vec3::new(-1.0, 0.25, 1e-8), Vec3::new(1.0, 0.0, -1e-8).normalize()), None);
    }

    /// The triangle behind the ray's start isn't met, nor its back from either side.
    #[test]
    fn behind_and_back_faces_are_passed() {
        // (behind: going down, from under it)
        assert_eq!(hit(Vec3::new(0.25, 0.25, -5.0), Vec3::NEG_Z), None);
        // (its back, from under it going up, and from over it going up and away)
        assert_eq!(hit(Vec3::new(0.25, 0.25, -5.0), Vec3::Z), None);
        assert_eq!(hit(Vec3::new(0.25, 0.25, 5.0), Vec3::Z), None);
        // (its corners the other way round: its front is under it)
        assert_eq!(front_hit(Vec3::new(0.25, 0.25, -5.0), Vec3::Z, [TRI[0], TRI[2], TRI[1]], EPSILON), Some(5.0));
    }

    /// The square of the tests (2 m, centred on the origin in the plane z = 0, facing +z), as two
    /// triangles: U16 indices, U32 indices, or none (each three vertices a triangle).
    fn square(indices: Option<Indices>) -> Mesh {
        let [a, b, c, d] = [[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0f32]];
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        match indices {
            Some(i) => mesh.with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![a, b, c, d]).with_inserted_indices(i),
            None => mesh.with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![a, b, c, a, c, d]),
        }
    }

    /// The square's box.
    fn square_box() -> Aabb {
        Aabb::from_min_max(Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, 1.0, 0.0))
    }

    /// The meshes of a test: each its entity, mesh, box and place, made from (mesh, place) pairs.
    fn drawn(meshes: &mut Assets<Mesh>, list: Vec<(Mesh, Transform)>) -> Vec<(Entity, Mesh3d, Aabb, GlobalTransform)> {
        list.into_iter().enumerate().map(|(n, (mesh, place))| (Entity::from_raw(n as u32 + 1), Mesh3d(meshes.add(mesh)), square_box(), GlobalTransform::from(place)))
            .collect()
    }

    /// `nearest` over test meshes `list`.
    fn nearest_in(meshes: &Assets<Mesh>, list: &[(Entity, Mesh3d, Aabb, GlobalTransform)], origin: Vec3, dir: Vec3, reach: f32,
                  keep: impl Fn(Entity) -> bool) -> Option<(Entity, f32)> {
        nearest(meshes, list.iter().map(|(e, m, b, g)| (*e, m, b, g)), origin, dir, reach, keep)
    }

    /// The square, indexed by U16 or U32 indices or not at all, is met alike, by each of its triangles;
    /// a triangle with an index past the vertices is passed over, and an index list with one or two
    /// indices over its whole triangles has those triangles met.
    #[test]
    fn every_index_format_is_met() {
        let mut meshes = Assets::<Mesh>::default();
        for indices in [Some(Indices::U16(vec![0, 1, 2, 0, 2, 3])), Some(Indices::U32(vec![0, 1, 2, 0, 2, 3])), None] {
            let list = drawn(&mut meshes, vec![(square(indices.clone()), Transform::IDENTITY)]);
            for (x, y) in [(0.5, -0.5), (-0.5, 0.5), (0.0, 0.0)] {
                assert_eq!(nearest_in(&meshes, &list, Vec3::new(x, y, 4.0), Vec3::NEG_Z, 100.0, |_| true), Some((list[0].0, 4.0)), "{indices:?} {x} {y}");
            }
            assert_eq!(nearest_in(&meshes, &list, Vec3::new(1.5, 0.0, 4.0), Vec3::NEG_Z, 100.0, |_| true), None);
        }
        // (an index past the vertices: that triangle passed over, the other still met)
        let list = drawn(&mut meshes, vec![(square(Some(Indices::U16(vec![0, 1, 9, 0, 2, 3]))), Transform::IDENTITY)]);
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(0.5, -0.5, 4.0), Vec3::NEG_Z, 100.0, |_| true), None);
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(-0.5, 0.5, 4.0), Vec3::NEG_Z, 100.0, |_| true), Some((list[0].0, 4.0)));
        // (seven indices: the two whole triangles met, the one left over passed over)
        let list = drawn(&mut meshes, vec![(square(Some(Indices::U32(vec![0, 1, 2, 0, 2, 3, 0]))), Transform::IDENTITY)]);
        for (x, y) in [(0.5, -0.5), (-0.5, 0.5)] {
            assert_eq!(nearest_in(&meshes, &list, Vec3::new(x, y, 4.0), Vec3::NEG_Z, 100.0, |_| true), Some((list[0].0, 4.0)), "{x} {y}");
        }
    }

    /// Of two squares on the ray the nearer is met, whichever comes first; with the nearer left out by
    /// the filter, the farther; with the reach short of both, neither; behind the start, neither.
    #[test]
    fn the_nearest_of_two_meshes() {
        let mut meshes = Assets::<Mesh>::default();
        let at = |z: f32| Transform::from_xyz(0.0, 0.0, z);
        let square16 = || square(Some(Indices::U16(vec![0, 1, 2, 0, 2, 3])));
        let list = drawn(&mut meshes, vec![(square16(), at(0.0)), (square16(), at(2.0))]);
        let (far, near) = (list[0].0, list[1].0);
        let from = Vec3::new(0.2, 0.3, 10.0);
        assert_eq!(nearest_in(&meshes, &list, from, Vec3::NEG_Z, 100.0, |_| true), Some((near, 8.0)));
        let flipped: Vec<_> = list.iter().rev().cloned().collect();
        assert_eq!(nearest_in(&meshes, &flipped, from, Vec3::NEG_Z, 100.0, |_| true), Some((near, 8.0)));
        assert_eq!(nearest_in(&meshes, &list, from, Vec3::NEG_Z, 100.0, |e| e != near), Some((far, 10.0)));
        assert_eq!(nearest_in(&meshes, &list, from, Vec3::NEG_Z, 7.5, |_| true), None);
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(0.2, 0.3, -1.0), Vec3::NEG_Z, 100.0, |_| true), None);
        // (the near one's box entered first, its mesh turned to face away: the far one, through it)
        let away = at(2.0).with_rotation(Quat::from_rotation_x(std::f32::consts::PI));
        let list = drawn(&mut meshes, vec![(square16(), at(0.0)), (square16(), away)]);
        assert_eq!(nearest_in(&meshes, &list, from, Vec3::NEG_Z, 100.0, |_| true), Some((list[0].0, 10.0)));
    }

    /// A mesh is met where its place puts it: moved, turned and scaled, the distance is the world's;
    /// one that mirrors is met from the side its triangles face in the world (the side bevy draws); one
    /// scaled to nothing, and one whose box the ray misses (its triangles outside it), aren't met.
    #[test]
    fn a_mesh_is_met_where_it_is_placed() {
        let mut meshes = Assets::<Mesh>::default();
        let square16 = || square(Some(Indices::U32(vec![0, 1, 2, 0, 2, 3])));
        // (stood up facing +x at x = 3, three times its size: 6 m across)
        let place = Transform::from_xyz(3.0, 1.0, 0.0).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)).with_scale(Vec3::splat(3.0));
        let list = drawn(&mut meshes, vec![(square16(), place)]);
        let (e, t) = nearest_in(&meshes, &list, Vec3::new(10.0, 3.5, 2.5), Vec3::NEG_X, 100.0, |_| true).unwrap();
        assert_eq!(e, list[0].0);
        assert!((t - 7.0).abs() < 1e-5, "{t}");
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(10.0, 4.5, 0.0), Vec3::NEG_X, 100.0, |_| true), None);
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(-10.0, 1.0, 0.0), Vec3::X, 100.0, |_| true), None);
        // (mirrored through x: its corners go round the other way in the world, so it faces -z there, met
        // from under it and not over it; mirrored through z, its own plane, its corners are where they
        // were, met from over it as before)
        let list = drawn(&mut meshes, vec![(square16(), Transform::from_scale(Vec3::new(-1.0, 1.0, 1.0)))]);
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(0.2, 0.3, 4.0), Vec3::NEG_Z, 100.0, |_| true), None);
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(0.2, 0.3, -4.0), Vec3::Z, 100.0, |_| true), Some((list[0].0, 4.0)));
        let list = drawn(&mut meshes, vec![(square16(), Transform::from_scale(Vec3::new(1.0, 1.0, -1.0)))]);
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(0.2, 0.3, 4.0), Vec3::NEG_Z, 100.0, |_| true), Some((list[0].0, 4.0)));
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(0.2, 0.3, -4.0), Vec3::Z, 100.0, |_| true), None);
        let list = drawn(&mut meshes, vec![(square16(), Transform::from_scale(Vec3::new(1.0, 0.0, 1.0)))]);
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(0.0, 0.0, 4.0), Vec3::NEG_Z, 100.0, |_| true), None);
        // (a box that doesn't hold its mesh: its triangles out of it aren't looked at)
        let mut list = drawn(&mut meshes, vec![(square16(), Transform::IDENTITY)]);
        list[0].2 = Aabb::from_min_max(Vec3::new(-1.0, -1.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(0.5, 0.5, 4.0), Vec3::NEG_Z, 100.0, |_| true), None);
        assert_eq!(nearest_in(&meshes, &list, Vec3::new(-0.5, -0.5, 4.0), Vec3::NEG_Z, 100.0, |_| true), Some((list[0].0, 4.0)));
    }

    /// The box's test: entered ahead, entered at once from inside, missed beside it and behind it, and
    /// met along a face's plane by a ray inside its slab.
    #[test]
    fn the_box_test() {
        let frame = |origin: Vec3, dir: Vec3| Frame::of(&GlobalTransform::IDENTITY, origin, dir).unwrap();
        let b = Aabb::from_min_max(Vec3::splat(-1.0), Vec3::splat(1.0));
        assert_eq!(frame(Vec3::new(0.0, 0.0, 5.0), Vec3::NEG_Z).box_entry(&b), Some(4.0));
        assert_eq!(frame(Vec3::ZERO, Vec3::NEG_Z).box_entry(&b), Some(0.0));
        assert_eq!(frame(Vec3::new(2.0, 0.0, 5.0), Vec3::NEG_Z).box_entry(&b), None);
        assert_eq!(frame(Vec3::new(0.0, 0.0, 5.0), Vec3::Z).box_entry(&b), None);
        assert_eq!(frame(Vec3::new(1.0, 0.0, 5.0), Vec3::NEG_Z).box_entry(&b), Some(4.0));
        // (a flat box, a square's: met across its plane)
        assert_eq!(frame(Vec3::new(0.5, 0.5, 5.0), Vec3::NEG_Z).box_entry(&square_box()), Some(5.0));
    }

    /// `MeshRays` in a world: a hidden mesh isn't met (the next one behind it is), nor one without a
    /// box; the filter is the caller's.
    #[test]
    fn only_the_shown_meshes_are_met() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mesh = meshes.add(square(Some(Indices::U16(vec![0, 1, 2, 0, 2, 3]))));
        world.insert_resource(meshes);
        let at = |z: f32| GlobalTransform::from(Transform::from_xyz(0.0, 0.0, z));
        let back = world.spawn((Mesh3d(mesh.clone()), square_box(), at(0.0), InheritedVisibility::VISIBLE)).id();
        let hidden = world.spawn((Mesh3d(mesh.clone()), square_box(), at(1.0), InheritedVisibility::HIDDEN)).id();
        let unboxed = world.spawn((Mesh3d(mesh.clone()), at(2.0), InheritedVisibility::VISIBLE)).id();
        assert_ne!(hidden, unboxed);
        let ask = move |keep: Option<Entity>| move |rays: MeshRays| rays.nearest(Vec3::new(0.2, 0.3, 10.0), Vec3::NEG_Z, 100.0, |e| keep.is_none_or(|k| k == e));
        assert_eq!(world.run_system_once(ask(None)).unwrap(), Some((back, 10.0)));
        assert_eq!(world.run_system_once(ask(Some(hidden))).unwrap(), None);
        let front = world.spawn((Mesh3d(mesh), square_box(), at(3.0), InheritedVisibility::VISIBLE)).id();
        assert_eq!(world.run_system_once(ask(None)).unwrap(), Some((front, 7.0)));
        assert_eq!(world.run_system_once(ask(Some(back))).unwrap(), Some((back, 10.0)));
    }
}
