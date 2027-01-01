//! The outside of the Phoenix (#982, `super`): the wreck of e40 and e06 set level and made whole again, with the front hull and the
//! cockpit it lacks (`super::front`, `super::cockpit`), the troop ship's landing legs and row of ports on it, the housing of its guns
//! (`super::turret`), its rocket pods (`super::pods`) and the nozzles of its lift jets (`super::jets`). Every shape of the game's is taken from the player's own files when the ship is built; what is here is what is done
//! with it, to the design's numbers (#982's model, accepted by the product owner): how the wreck is turned, where it is cut, what is
//! mirrored, where a piece goes, and between which places our own plates close what the wreck has open.
//!
//! The wreck's mesh is 25 welded pieces, told apart by where they are, as the mesh names none:
//!
//!  - its tail, two engine pods and what is between them, is whole: it is drawn as it is;
//!  - what goes across the middle in front of that, the main body and the neck with its cross wing, is broken on the left: its right
//!    half is kept, and stands mirrored on the left too;
//!  - of what stands off to one side, the right one of each is kept and mirrored: the side pod, its arm, the panel out at its end (the
//!    wreck lacks the left one) and the one at the body's side.
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Mat3, Quat, Vec2, Vec3};
use bevy::transform::components::Transform;

use super::dress::{plated, wound, Dress, Plate};
use super::front::{self, BACK};
use super::{arm, braces, cockpit, jets, pods, turret};
use crate::bf::character::Geoset;
use crate::ship_rooms::clip::{area, fan, less_all, split, Cell, Half, Vertex};
use crate::ship_rooms::{pieces, sheets, triangles, Sheet, Triangle};

/// The wreck's right and its up as it lies (in its mesh's frame, both about): the ways its engine pods' sides and roofs face. The
/// third is made square to them.
const LIES: (Vec3, Vec3) = (Vec3::new(0.99, 0.135, -0.065), Vec3::new(-0.14, 0.82, -0.55));
/// How far the ship's middle is from the wreck mesh's origin, to its right (m): half way between its two engine pods, and between the
/// panels at its sides.
const MIDDLE: f32 = -0.2984;
/// How near to each other (m) two corners of the game's meshes are one here (`pieces`, in parts of a metre): the wreck's plates don't
/// meet to the millimetre.
const WELD: f32 = 100.0;
/// A piece of the wreck that reaches behind this (z) belongs to its tail.
const TAIL: f32 = 13.0;
/// The wreck's material with the hull's plates on it (texture h_f2f22203), which our own faces have too.
pub const PLATES: u32 = 0xF531_054D;
/// How many times a metre the picture repeats on those that close the wreck's body: about as on that. (On the front hull and the cockpit it
/// is finer, as on the engine boxes, `super::dress::plated`.)
const PLATE_SCALE: f32 = 0.22;

/// The side pods' fronts, which the wreck lacks: the intake of its right engine pod, the triangles of that before `z` INTAKE.0, made
/// as wide and as high as the pod's opening (m) and INTAKE.2 times as deep, with its least corner at INTAKE.3.
const INTAKE: (f32, Vec2, f32, Vec3) = (16.0, Vec2::new(3.55, 2.42), 0.7, Vec3::new(6.44, -0.81, -7.35));

/// Where the ground is (y) under the legs, 4 cm over the undersides of their pads and wheels, so that these are in the ground by less
/// than a hand's breadth, as the troop ship's are.
pub const GROUND: f32 = SOLES + 0.04;
/// How far over those a corner of a leg still belongs to what the ship stands on (m, `Hull::feet`), as the troop ship's.
const FOOT: f32 = 0.1;
/// The undersides of the legs' pads and wheels (y): 3.3 m under the front hull's belly, as high as the design has it.
pub const SOLES: f32 = -6.63;

/// What is taken from the troop ship's hull for this one, by the boxes that its welded pieces lie in: from corner to corner, on its
/// right side but for the nose leg, which stands nearly in the middle.
struct Part {
    boxes: &'static [(Vec3, Vec3)],
    /// the place in the troop ship (`from`) that goes to `to` in this one, and how large it is made along each axis
    from: Vec3,
    to: Vec3,
    scale: Vec3,
    /// whether its mirror image stands on the left too
    both: bool,
}

/// The landing legs: the troop ship's nose leg with its wheels, the wheels on one side of it once more on the other, and its skid leg,
/// smaller, on both sides under the body.
const LEGS: [Part; 3] = [
    Part { boxes: &[(Vec3::new(-0.6, -1.0, -17.8), Vec3::new(0.5, 2.7, -16.4))], from: Vec3::new(0.19, -0.98, -17.0), to: Vec3::new(0.0, SOLES, -9.6), scale: Vec3::ONE, both: false },
    Part { boxes: &[(Vec3::new(-0.6, -1.0, -17.8), Vec3::new(0.0, 0.3, -16.5))], from: Vec3::new(0.19, -0.98, -17.0), to: Vec3::new(0.0, SOLES, -9.6), scale: Vec3::new(-1.0, 1.0, 1.0), both: false },
    Part { boxes: &[(Vec3::new(3.1, -1.0, -1.6), Vec3::new(7.6, 5.05, 1.2)), (Vec3::new(5.9, -1.0, -4.7), Vec3::new(7.6, 0.0, 3.8))], from: Vec3::new(4.0, -0.94, -0.4), to: Vec3::new(4.15, SOLES, 10.2), scale: Vec3::splat(0.82), both: true },
];
/// The troop ship's material with the picture of two round ports on it (texture h_0340918c).
pub(super) const PORTS: u32 = 0xE8AF_0E7A;
/// Where a row of those is on the cockpit's side, under the rim: how far out (x), its lower and its upper edge (y), from where to where (z),
/// and how many times the picture is on it.
const PORTS_AT: (f32, (f32, f32), (f32, f32), f32) = (front::HALF + 0.01, (-2.75, -2.2), (-9.14, -6.673), 2.0);

/// The outside as it is put together: what is drawn, by the game's material, and the windows' glass. All of it is one sheet thick and
/// is to be drawn from both sides: the wreck is open where it broke, and our plates are seen from wherever they are.
pub struct Hull {
    /// the wreck's sheets, and behind them the troop ship's and the missile rack's
    pub sheets: Vec<Sheet>,
    /// where the troop ship's begin
    borrowed: usize,
    pub glass: Vec<[Vertex; 3]>,
}

/// What turns the wreck's mesh level (`LIES`).
fn level() -> Mat3 {
    let right = LIES.0.normalize();
    let up = LIES.1.reject_from_normalized(right).normalize();
    Mat3::from_cols(right, up, right.cross(up)).transpose()
}

/// What puts the wreck's mesh where it is in the ship: `level`, its middle in the ship's.
pub(super) fn set_level() -> Transform {
    Transform::from_translation(Vec3::NEG_X * MIDDLE).with_rotation(Quat::from_mat3(&level()))
}

/// A place of the ship as it lies in the wreck's mesh, for the made-up wreck of the tests.
#[cfg(test)]
pub(super) fn laid_down(at: Vec3) -> Vec3 {
    level().transpose() * (at + Vec3::X * MIDDLE)
}

/// One welded piece of a mesh, and the box round it.
pub(super) struct Piece {
    tris: Vec<Triangle>,
    lo: Vec3,
    hi: Vec3,
}

/// The mesh of `geosets` told apart in its welded pieces, the one with the most triangles first.
fn apart(geosets: &[Geoset]) -> Vec<Piece> {
    let tris = triangles(geosets);
    let of = pieces(&tris, WELD);
    let mut found = std::collections::BTreeMap::<usize, Vec<Triangle>>::new();
    for (t, p) in tris.into_iter().zip(of) {
        found.entry(p).or_default().push(t);
    }
    let mut out: Vec<Piece> = found.into_values().map(|tris| {
        let corners = || tris.iter().flat_map(|t| t.corners).map(|c| c.at);
        Piece { lo: corners().fold(Vec3::MAX, Vec3::min), hi: corners().fold(Vec3::MIN, Vec3::max), tris }
    }).collect();
    out.sort_by_key(|p| std::cmp::Reverse(p.tris.len()));
    out
}

impl Piece {
    /// The piece with every corner put where `place` puts it, its normals turned by `turn`.
    fn placed(self, place: impl Fn(Vec3) -> Vec3, turn: impl Fn(Vec3) -> Vec3) -> Piece {
        let tris: Vec<Triangle> = self.tris.into_iter().map(|t| Triangle { corners: t.corners.map(|c| Vertex { at: place(c.at), normal: turn(c.normal).normalize_or(Vec3::Y), uv: c.uv }), ..t }).collect();
        let corners = || tris.iter().flat_map(|t| t.corners).map(|c| c.at);
        Piece { lo: corners().fold(Vec3::MAX, Vec3::min), hi: corners().fold(Vec3::MIN, Vec3::max), tris }
    }

    /// Its corner nearest to `p`.
    pub(super) fn nearest(&self, p: Vec3) -> Vec3 {
        nearest(self.tris.iter().flat_map(|t| t.corners).map(|c| c.at), p)
    }

    /// The game's own face between these corners of it: the geoset it is on, and where each of them is on its picture. None where its
    /// triangles don't reach them all.
    pub(super) fn drawn<const N: usize>(&self, corners: [Vec3; N]) -> Option<(usize, [Vec2; N])> {
        let number = |c: &Vertex| corners.iter().position(|p| p.distance(c.at) < 1.0 / WELD);
        let (mut geoset, mut places) = (None, [None; N]);
        for t in &self.tris {
            let [Some(a), Some(b), Some(c)] = t.corners.each_ref().map(number) else { continue };
            if a != b && b != c && c != a {
                geoset.get_or_insert(t.geoset);
                for (i, corner) in [a, b, c].into_iter().zip(t.corners) {
                    places[i].get_or_insert(corner.uv);
                }
            }
        }
        geoset.filter(|_| places.iter().all(Option::is_some)).map(|g| (g, places.map(Option::unwrap_or_default)))
    }

    /// Whether all of it lies in the box.
    fn in_box(&self, (lo, hi): (Vec3, Vec3)) -> bool {
        self.lo.cmpge(lo).all() && self.hi.cmple(hi).all()
    }
}

/// The one of `places` nearest to `p`.
fn nearest(places: impl Iterator<Item = Vec3>, p: Vec3) -> Vec3 {
    places.min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))).unwrap_or(p)
}

/// A triangle's mirror image on the other side of the ship, wound to face as it does.
fn mirrored([a, b, c]: [Vertex; 3]) -> [Vertex; 3] {
    let other = |v: Vertex| Vertex { at: v.at * Vec3::new(-1.0, 1.0, 1.0), normal: v.normal * Vec3::new(-1.0, 1.0, 1.0), uv: v.uv };
    [other(a), other(c), other(b)]
}

/// A strip of triangles between two lines of corners that run the same way, each time by the shorter of the two sides it can go on by.
fn between(a: &[Vec3], b: &[Vec3]) -> Vec<[Vec3; 3]> {
    let (mut i, mut j, mut out) = (0, 0, vec![]);
    while i + 1 < a.len() || j + 1 < b.len() {
        let by_a = a.get(i + 1).map_or(f32::MAX, |p| p.distance(b[j]));
        let by_b = b.get(j + 1).map_or(f32::MAX, |p| p.distance(a[i]));
        if by_a <= by_b {
            out.push([a[i], a[i + 1], b[j]]);
            i += 1;
        } else {
            out.push([a[i], b[j + 1], b[j]]);
            j += 1;
        }
    }
    out
}

impl Hull {
    /// The outside out of the wreck's mesh, the troop ship's hull's and the missile rack's, cut where it passes through the ship's rooms
    /// (`rooms`: the space they take up). An error says what a mesh lacks: it isn't the one it is taken for.
    pub fn of(wreck: &[Geoset], troop_ship: &[Geoset], rack: &[Geoset], rooms: &[Cell]) -> Result<Hull, String> {
        let mut out = Hull { sheets: [sheets(wreck), sheets(troop_ship), sheets(rack)].concat(), borrowed: wreck.len(), glass: vec![] };
        let plates = wreck.iter().position(|g| g.material == PLATES).ok_or("the wreck has no hull plates")?;
        // the wreck, level
        let level = level();
        let found: Vec<Piece> = apart(wreck).into_iter().map(|p| p.placed(|at| level * at - Vec3::X * MIDDLE, |n| level * n)).collect();
        let of = |what: &str, wanted: &dyn Fn(&Piece) -> bool| found.iter().find(|p| wanted(p)).ok_or(format!("the wreck has no {what}"));
        // (the first of each is the biggest)
        let body = of("body", &|p| p.lo.x < 0.0 && p.hi.x > 0.0 && p.hi.z < TAIL && p.hi.z > 5.0)?;
        let neck = of("neck", &|p| p.lo.x < 0.0 && p.hi.x > 0.0 && p.hi.z < 5.0)?;
        let arm = of("arm", &|p| p.lo.x > 1.0 && p.hi.x < 7.0 && p.hi.z < 0.0)?;
        let pod = of("engine pod", &|p| p.lo.x > 1.0 && p.lo.z > TAIL - 1.0)?;
        let side_pod = of("side pod", &|p| p.lo.x > 5.0 && p.lo.x < 8.0 && p.hi.x > 9.0)?;
        let winglet = of("winglet", &|p| p.lo.x > 9.0 && p.hi.x > 12.0)?;
        for p in &found {
            for t in &p.tris {
                if p.hi.z > TAIL {
                    out.put(t.geoset, &t.corners, rooms, false);
                } else if p.hi.x > 0.0 {
                    let half = split(&t.corners, &Half { n: Vec3::NEG_X, d: 0.0 }).0;
                    out.put(t.geoset, &half, rooms, true);
                }
            }
        }
        let intake = out.intake(pod);
        // our own plates, between the wreck's own corners where they are to meet it
        let of = |p: &Piece, line: &[(f32, f32, f32)]| line.iter().map(|&c| p.nearest(Vec3::from(c))).collect::<Vec<_>>();
        let keel = between(&of(body, &[(3.3, -1.3, 0.8), (3.3, -2.2, 0.4), (2.4, -5.1, 4.4), (2.4, -5.2, 5.5), (1.7, -5.5, 6.8), (1.5, -5.5, 7.4)]),
            &of(body, &[(1.6, -1.8, 0.5), (2.3, -2.6, 2.5), (1.9, -3.8, 2.5), (1.9, -3.8, 3.7), (2.3, -4.4, 3.7), (2.3, -4.4, 5.5), (1.7, -4.4, 5.5), (1.4, -4.8, 5.7), (1.4, -4.9, 6.8), (1.5, -5.5, 7.4)]));
        let slot = between(&of(body, &[(3.3, -1.3, 0.8), (3.3, -2.2, 0.4), (3.7, -2.2, 4.8), (3.4, -2.3, 10.8), (2.6, -2.2, 12.4)]), &of(body, &[(3.0, -2.5, 0.8), (2.2, -2.6, 11.2), (2.6, -2.2, 12.0)]));
        let middle = |p: (f32, f32, f32), rest: Vec<Vec3>| [vec![Vec3::from(p)], rest].concat();
        let bulkhead = between(&middle((0.0, -0.72, 0.8), of(body, &[(2.6, -1.0, 0.8), (3.3, -1.3, 0.8)])), &middle((0.0, -1.25, 0.5), of(body, &[(1.0, -1.3, 0.5), (1.6, -1.8, 0.5)])));
        let wing = between(&of(neck, &[(1.24, -0.5, -0.2), (4.6, -1.4, -0.4), (4.5, -2.1, -0.4)]), &of(neck, &[(0.8, -1.0, 1.2), (2.1, -1.0, 1.2), (3.2, -1.7, 1.2), (4.3, -2.1, 0.9)]));
        for t in [keel, slot, bulkhead, wing].concat() {
            out.plate(plates, &t, rooms);
        }
        // the side pods' arms, and what holds the other pieces together
        let materials: Vec<u32> = wreck.iter().map(|g| g.material).collect();
        out.add(&materials, arm::completed(arm, neck, &materials), rooms);
        let four = |p: &Piece, line: [(f32, f32, f32); 4]| line.map(|c| p.nearest(Vec3::from(c)));
        let meets = braces::Meets {
            pod: four(side_pod, [(6.5, 1.6, -7.0), (10.0, 1.6, -7.0), (10.0, -0.8, -7.0), (6.4, -0.8, -7.0)]),
            front: [(6.5, 1.6, -7.2), (10.0, 1.6, -7.2), (10.0, -0.8, -7.2), (6.4, -0.8, -7.2)].map(|c| nearest(intake.iter().copied(), Vec3::from(c))),
            winglet: [four(winglet, [(10.5, 1.2, 0.5), (10.3, 1.3, -0.9), (10.3, 1.3, -4.5), (10.5, 1.2, -6.8)]), four(winglet, [(10.5, 0.9, 0.5), (10.3, 0.9, -0.9), (10.3, 0.9, -4.5), (10.5, 1.0, -6.8)])],
            flank: [(3.3, -1.3, 0.8), (3.3, -2.2, 0.4), (3.0, -2.5, 0.8)].map(|c| body.nearest(Vec3::from(c))),
        };
        out.add(&materials, braces::braces(&meets), rooms);
        for shape in skirt() {
            out.plate(plates, &shape, rooms);
        }
        // (the bed of the ramp goes on from the front hull's belly into the hold's. What lines it lies nearer under the floors than the rooms'
        // space reaches, `walls::CELL_SLACK`, and isn't cut by that)
        let holes: Vec<Cell> = std::iter::once(front::bed()).chain(rooms.iter().cloned()).collect();
        for shape in tube() {
            out.plate(plates, &shape, &holes);
        }
        out.plate(plates, &BACK, rooms);
        out.front(plates, &holes);
        out.add(&materials, front::lined(), &[]);
        out.cockpit(&materials, rooms);
        out.add(&materials, turret::housing(), rooms);
        out.add(&materials, pods::pod(), rooms);
        out.add(&materials, jets::nozzles(), rooms);
        for (geoset, shape) in pods::rockets(rack) {
            out.put(wreck.len() + troop_ship.len() + geoset, &shape, rooms, true);
        }
        out.borrow(troop_ship, rooms)?;
        Ok(out)
    }

    /// What the ship stands on: the corners of its legs at the undersides of their pads and wheels.
    pub fn feet(&self) -> Vec<Vec3> {
        self.sheets[self.borrowed..].iter().flat_map(|s| s.tris.iter().flatten()).map(|c| c.at).filter(|p| p.y < SOLES + FOOT).collect()
    }

    /// Every triangle of its sheets, all of which stop something.
    pub fn triangles(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        self.sheets.iter().flat_map(|s| &s.tris).map(|t| t.map(|c| c.at))
    }

    /// Adds a flat convex shape of the game's to sheet `sheet`, less what of it lies in `rooms`, and its mirror image where `both`.
    fn put(&mut self, sheet: usize, shape: &[Vertex], rooms: &[Cell], both: bool) {
        for t in less_all(shape, rooms).iter().flat_map(|s| fan(s).collect::<Vec<_>>()) {
            self.sheets[sheet].tris.push(t);
            if both {
                self.sheets[sheet].tris.push(mirrored(t));
            }
        }
    }

    /// Adds a flat plate of our own on the right side and its mirror image, less what of it lies in `rooms`.
    fn plate(&mut self, sheet: usize, shape: &[Vec3], rooms: &[Cell]) {
        let Some(n) = area(shape).try_normalize() else { return };
        self.put(sheet, &shape.iter().map(|&at| laid(at, n)).collect::<Vec<_>>(), rooms, true);
    }

    /// Adds plates of our own in the wreck's pictures (its `materials`, the first of our sheets), with their mirror images, less what of them
    /// lies in `rooms`. (A wreck without one of the pictures, as the tests' made-up one, has its hull plates there.)
    fn add(&mut self, materials: &[u32], plates: Vec<Plate>, rooms: &[Cell]) {
        let sheet = |dress: Dress| materials.iter().position(|&m| m == dress.material());
        for (dress, corners) in plates {
            self.put(sheet(dress).or(sheet(Dress::Plates)).unwrap_or(0), &corners, rooms, true);
        }
    }

    /// The side pods' fronts (`INTAKE`), out of the right engine pod. Where the corners of the right one are.
    fn intake(&mut self, pod: &Piece) -> Vec<Vec3> {
        let (end, size, deep, at) = INTAKE;
        let tris: Vec<&Triangle> = pod.tris.iter().filter(|t| t.corners.iter().all(|c| c.at.z < end)).collect();
        let corners = || tris.iter().flat_map(|t| t.corners).map(|c| c.at);
        let (lo, hi) = (corners().fold(Vec3::MAX, Vec3::min), corners().fold(Vec3::MIN, Vec3::max));
        let scale = Vec3::new(size.x / (hi.x - lo.x), size.y / (hi.y - lo.y), deep);
        let mut placed = vec![];
        for t in tris {
            let moved = t.corners.map(|c| Vertex { at: at + (c.at - lo) * scale, normal: (c.normal / scale).normalize_or(Vec3::Y), uv: c.uv });
            self.put(t.geoset, &moved, &[], true);
            placed.extend(moved.map(|c| c.at));
        }
        placed
    }

    /// The front hull (`super::front`), less what of it lies in `holes`: the rooms, and the bed of the ramp.
    fn front(&mut self, sheet: usize, holes: &[Cell]) {
        for (shape, toward) in front::faces() {
            let (corners, n) = wound(shape, |c| *c, toward);
            self.put(sheet, &corners.into_iter().map(|at| plated(at, n)).collect::<Vec<_>>(), holes, true);
        }
    }

    /// The cockpit's shell (`super::cockpit`) in the wreck's pictures, and its glass.
    fn cockpit(&mut self, materials: &[u32], rooms: &[Cell]) {
        self.add(materials, cockpit::shell(), rooms);
        for pane in cockpit::panes() {
            let n = area(&pane).normalize();
            for t in fan(&pane.map(|at| Vertex { at, normal: n, uv: Vec2::ZERO })) {
                self.glass.extend([t, mirrored(t)]);
            }
        }
    }

    /// The troop ship's landing legs and its row of ports, out of its hull's mesh.
    fn borrow(&mut self, geosets: &[Geoset], rooms: &[Cell]) -> Result<(), String> {
        let found = apart(geosets);
        for part in &LEGS {
            let wanted: Vec<&Piece> = found.iter().filter(|p| part.boxes.iter().any(|b| p.in_box(*b))).collect();
            if wanted.is_empty() {
                return Err("the troop ship has no legs".into());
            }
            for t in wanted.iter().flat_map(|p| &p.tris) {
                let mut corners = t.corners.map(|c| Vertex { at: part.to + (c.at - part.from) * part.scale, normal: (c.normal / part.scale).normalize_or(Vec3::Y), uv: c.uv });
                if part.scale.x < 0.0 {
                    corners.swap(1, 2);
                }
                self.put(self.borrowed + t.geoset, &corners, rooms, part.both);
            }
        }
        let ports = geosets.iter().position(|g| g.material == PORTS).ok_or("the troop ship has no ports")?;
        let (x, (low, high), (front, back), times) = PORTS_AT;
        let corner = |y: f32, z: f32, u: f32, v: f32| Vertex { at: Vec3::new(x, y, z), normal: Vec3::X, uv: Vec2::new(u, v) };
        // (the arches of the ports are upside down in the picture)
        let shape = [corner(high, back, 0.0, 1.0), corner(low, back, 0.0, 0.0), corner(low, front, times, 0.0), corner(high, front, times, 1.0)];
        self.put(self.borrowed + ports, &shape, &[], true);
        Ok(())
    }
}

/// A corner at `at` of a plate that faces `n`, its picture laid flat on the plane that lies nearest to, as our rooms' faces have
/// theirs (`ship_rooms::walls::Face::uv`).
fn laid(at: Vec3, n: Vec3) -> Vertex {
    let a = n.abs();
    let (u, v) = if a.x >= a.y && a.x >= a.z { (at.z, at.y) } else if a.y >= a.z { (at.x, at.z) } else { (at.x, at.y) };
    Vertex { at, normal: n, uv: Vec2::new(u, -v) * PLATE_SCALE }
}

/// A flat convex shape on the right side in the plane of the belly, and its mirror image, with the picture that the belly has there: the front hull's as
/// far as that goes, and behind it the hold's. For the plate under the ramp, which is a part of the belly while the ramp is shut.
pub(super) fn belly(shape: &[Vec3]) -> Vec<[Vertex; 3]> {
    let down = Vec3::NEG_Y;
    let (front, hold) = split(&wound(shape.to_vec(), |c| *c, down).0, &Half { n: Vec3::Z, d: front::REAR });
    let front: Vec<Vertex> = front.into_iter().map(|at| plated(at, down)).collect();
    let hold: Vec<Vertex> = hold.into_iter().map(|at| laid(at, down)).collect();
    fan(&front).chain(fan(&hold)).flat_map(|t| [t, mirrored(t)]).collect()
}

/// What closes the wreck's neck where it stood on the hull it lost, down to the front hull's roof, and a slope in front of it: flat
/// shapes on the right side.
fn skirt() -> Vec<Vec<Vec3>> {
    /// Where the neck's lower edge begins at the tail and where it ends (its own corners).
    const NECK: [Vec3; 2] = [Vec3::new(1.29, -0.04, 0.06), Vec3::new(1.3, 0.67, -5.17)];
    /// Its front edge: how far out it reaches in the middle, its height and where it is (z).
    const NOSE: (f32, f32, f32) = (0.28, 1.01, -5.86);
    /// A little under the front hull's roof (y).
    const ROOF: f32 = -0.12;
    let ([tail, front], (x, y, z)) = (NECK, NOSE);
    let at = Vec3::new;
    vec![
        vec![tail, front, at(1.3, ROOF, -5.17), at(1.29, ROOF, 0.06)],
        vec![at(0.0, y, z), at(x, y, z), at(0.55, ROOF, -6.9), at(0.0, ROOF, -6.9)],
        vec![at(x, y, z), front, at(1.3, ROOF, -5.5), at(0.55, ROOF, -6.9)],
        vec![front, at(1.3, ROOF, -5.17), at(1.3, ROOF, -5.5)],
    ]
}

/// The hold's outside between the wreck's keels, from the front hull's belly on: its underside, level with that belly, the edges cut
/// off along it, its sides, and its rear end, which goes up to the body; and in front of the body its sides once more, on up to the wreck's
/// deck, as one could look into the ship over them there: flat shapes on the right side.
fn tube() -> Vec<Vec<Vec3>> {
    /// Half its underside's width, half its own, and how much higher the lower edge of its sides is. The design's is 4 cm narrower and has
    /// more of its edges cut off (1.4, 1.6, 0.2): the corners of the hold's floor, which is lower here, would come out there.
    const WIDE: (f32, f32, f32) = (1.5, 1.64, 0.14);
    /// Where it begins and its underside ends (z).
    const LONG: (f32, f32) = (-0.15, 6.9);
    /// Where its rear end meets the body: how high (y) and where (z).
    const END: (f32, f32) = (-1.4, 8.0);
    /// How high its sides go in front of the body: up to there (y) from where it begins to the first place (z), and to the other, the body's
    /// front, down to there. The deck over them is 3 cm higher at the least.
    const UP: [(f32, f32); 2] = [(-0.8, 0.5), (-0.96, 0.8)];
    let ((under, half, edge), (front, back), (top, end), low) = (WIDE, LONG, END, front::BELLY);
    let at = Vec3::new;
    vec![
        vec![at(0.0, low, front), at(under, low, front), at(under, low, back), at(0.0, low, back)],
        vec![at(0.0, low, back), at(under, low, back), at(under, top, end), at(0.0, top, end)],
        vec![at(under, low, front), at(half, low + edge, front), at(half, low + edge, back), at(under, low, back)],
        vec![at(under, low, back), at(half, low + edge, back), at(half, top, end), at(under, top, end)],
        vec![at(half, low + edge, front), at(half, low + edge, back), at(half, top, end), at(half, top, front)],
        vec![at(half, top, front), at(half, top, UP[0].1), at(half, UP[0].0, UP[0].1), at(half, UP[0].0, front)],
        vec![at(half, top, UP[0].1), at(half, top, UP[1].1), at(half, UP[1].0, UP[1].1), at(half, UP[0].0, UP[0].1)],
    ]
}
