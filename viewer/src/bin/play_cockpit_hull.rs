//! Vehicles (#985, under the vehicles epic #552): the chopper's hull, as its cockpit is fitted into it and cut into it. play_cockpit_design.rs
//! says what stands where, play_cockpit.rs draws it.
//!
//! The game's chopper is an empty shell (mesh h_ed95837f, 2,088 triangles), its windows painted dark. The cockpit's walls, its arch, the
//! windows' frames and the side door follow that shell, so their places aren't in the program: they are measured on the player's own mesh
//! once it is read. `Section` is a cut across it, on which a line from the cabin's middle meets the hull; `framed` and `panes` read the
//! glass's own edges; and `split` cuts a box out of it, the side door's, in exactly the places its triangles have, with no crack round it
//! (`cut_points`).
//!
//! Everything is in the model's frame: x to its right, y up, z toward its tail (its nose is at -z), in metres.

use bf_viewer::bf::character::Geoset;

use super::interior_build::met;
use super::*;

/// How far (m) the cockpit's lining is set in from the hull (the design's).
pub(super) const GAP: f32 = 0.09;
/// How near (m) to a cutting plane a corner counts as on it.
const EDGE: f32 = 1.0e-5;
/// Two panes of the glass meet in a crease, and in a frame, where their normals are further apart than this (their dot product, 10 degrees:
/// the design's).
const CREASE: f32 = 0.985;

/// How far (m) the hull goes out within a degree at the notch beside the canopy (`Section::notch`), at the least. **A fit** to the mesh: it is
/// 0.10 to 0.67 there in every section it is cut at from z -5.35 back, and 0.08 at most on the way there from the glass's edge.
const STEP: f32 = 0.1;

/// Where the ways to the hull's nose begin (`Hull::shell`): the cabin's middle this far along it, from which the nose's end is seen too.
const NOSE: f32 = -8.0;
/// How far (m) from the cabin's middle the shell round it is at most: 2.58, measured on the mesh.
const REACH: f32 = 2.6;

/// The hull's triangles, each with whether it is the glass's.
pub(super) struct Hull(Vec<([Vec3; 3], bool)>);

impl Hull {
    /// The hull of `geosets`, whose glass is the geosets with material `glass`.
    pub(super) fn new(geosets: &[Geoset], glass: u32) -> Hull {
        Hull(geosets.iter().flat_map(|g| triangles(g).into_iter().map(move |t| (t, g.material == glass))).collect())
    }

    /// The glass's triangles.
    pub(super) fn glass(&self) -> Vec<[Vec3; 3]> {
        self.0.iter().filter(|t| t.1).map(|t| t.0).collect()
    }

    /// The glass's foremost and its rearmost point along the chopper; None without any.
    pub(super) fn ends(&self) -> Option<(f32, f32)> {
        self.glass().into_iter().flatten().map(|p| (p.z, p.z)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
    }

    /// The hull cut across at `z`.
    pub(super) fn section(&self, z: f32) -> Section {
        let lines = self.0.iter().filter_map(|(t, glass)| {
            // (the two edges that cross it: a corner right on it counts as past it, so a triangle has two or none)
            let mut met = (0..3).map(|i| (t[i], t[(i + 1) % 3])).filter(|(a, b)| (a.z < z) != (b.z < z))
                .map(|(a, b)| a.lerp(b, (z - a.z) / (b.z - a.z)).truncate());
            Some((met.next()?, met.next()?, *glass))
        }).collect();
        Section { z, lines }
    }

    /// Whether triangle `t` of the hull, or of what is cut from it, is of the shell round the cabin, as far back as `back`: whether its inner
    /// side is the first inner side on the way to it from the cabin's middle, at its own middle or by one of its corners. (What comes in
    /// through the shell from outside, as the guns' mounts do, hides nothing of it.)
    pub(super) fn shell(&self, t: &[Vec3; 3], back: f32) -> bool {
        let inner = |t: &[Vec3; 3], way: Vec3| (t[1] - t[0]).cross(t[2] - t[0]).dot(way) > 0.0;
        [Vec3::splat(1.0 / 3.0), Vec3::new(0.9, 0.05, 0.05), Vec3::new(0.05, 0.9, 0.05), Vec3::new(0.05, 0.05, 0.9)].iter().any(|share| {
            let at = t[0] * share.x + t[1] * share.y + t[2] * share.z;
            let from = middle(at.z.max(NOSE));
            let way = at - from;
            at.z < back && way.length() < REACH && inner(t, way)
                && !self.0.iter().any(|(o, _)| inner(o, way) && met(from, at, o).is_some_and(|k| k < 1.0 - 1.0e-3))
        })
    }
}

/// `g`'s triangles, by their corners.
pub(super) fn triangles(g: &Geoset) -> Vec<[Vec3; 3]> {
    g.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| g.positions.get(i as usize).map_or(Vec3::ZERO, |p| Vec3::from(*p)))).collect()
}

/// The hull cut across at one place along it (`Hull::section`): the lines its triangles leave there, x and y, each with whether it is the
/// glass's.
pub(super) struct Section {
    z: f32,
    lines: Vec<(Vec2, Vec2, bool)>,
}

/// The cabin's middle at `z`, which the lines to the hull go out from: 3.3 m up, and lower in the nose (the design's).
pub(super) fn middle(z: f32) -> Vec3 {
    Vec3::new(0.0, if z > -6.4 { 3.3 } else { 2.75 + (z + 6.4) * 0.72 }, z)
}

impl Section {
    /// The cabin's `middle` there.
    pub(super) fn middle(&self) -> Vec3 {
        middle(self.z)
    }

    /// How far from `from` along `way` the hull is first met, and whether on its glass.
    fn met(&self, from: Vec2, way: Vec2) -> Option<(f32, bool)> {
        self.lines.iter().filter_map(|&(a, b, glass)| {
            let line = b - a;
            let across = way.perp_dot(line);
            let (k, along) = ((a - from).perp_dot(line) / across, (a - from).perp_dot(way) / across);
            (across.abs() > 1.0e-9 && k > 1.0e-4 && (-EDGE..=1.0 + EDGE).contains(&along)).then_some((k, glass))
        }).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The hull at `angle` round the cabin's middle (degrees: 0 straight up, 90 to the right): how far out the lining goes, `GAP` in from it,
    /// and whether it is glass. (The game's hull is met all round. In the middle where one isn't.)
    fn out(&self, angle: f32) -> (f32, bool) {
        let (out, glass) = self.met(self.middle().truncate(), way(angle)).unwrap_or((GAP, false));
        (out - GAP, glass)
    }

    /// The point of the lining at `angle` (`out`).
    pub(super) fn at(&self, angle: f32) -> Vec3 {
        self.middle() + (way(angle) * self.out(angle).0).extend(0.0)
    }

    /// The same, but no further out than the lining is 3 degrees to either side: it cuts across the hull's creases.
    pub(super) fn lined(&self, angle: f32) -> Vec3 {
        let out = [-3.0, 0.0, 3.0].map(|by| self.out(angle + by).0).into_iter().fold(f32::MAX, f32::min);
        self.middle() + (way(angle) * out).extend(0.0)
    }

    /// The angle the glass comes down to there, to a whole degree past it; 0 where there is none.
    pub(super) fn glass_to(&self) -> f32 {
        (0..130).rev().map(|a| a as f32).find(|&a| self.out(a).1).map_or(0.0, |a| a + 1.0)
    }

    /// The angle just past the bottom of the notch beside the canopy, looked for from the angle `from` (the glass's edge) down to level: the
    /// first degree over which the hull goes out by more than `STEP`, from the body under the canopy to the pod beside it. None without one.
    pub(super) fn notch(&self, from: f32) -> Option<f32> {
        (from.ceil() as u32..90).map(|a| a as f32).find(|&a| self.out(a + 1.0).0 - self.out(a).0 > STEP).map(|a| a + 1.0)
    }

    /// The hull at `angle`, `short` of it.
    pub(super) fn short_of(&self, angle: f32, short: f32) -> Vec3 {
        self.middle() + (way(angle) * (self.out(angle).0 + GAP - short)).extend(0.0)
    }

    /// The hull just past the glass's edge, `short` of it.
    pub(super) fn under_glass(&self, short: f32) -> Vec3 {
        self.short_of(self.glass_to() + 1.0, short)
    }

    /// How far to each side the hull is at height `y`; 0 where there is none.
    pub(super) fn skin(&self, y: f32) -> f32 {
        self.met(Vec2::new(0.0, y), Vec2::X).map_or(0.0, |(out, _)| out)
    }

    /// How far to each side the lining is at height `y`.
    pub(super) fn half_width(&self, y: f32) -> f32 {
        (self.skin(y) - GAP).max(0.0)
    }
}

/// The way `angle` goes round the cabin's middle (`Section::out`).
pub(super) fn way(angle: f32) -> Vec2 {
    let (sin, cos) = angle.to_radians().sin_cos();
    Vec2::new(sin, cos)
}

/// The edges between the triangles of `glass`: each edge, and the triangles it's of. Two corners are the same to the centimetre: the
/// mesh's have a corner for each triangle's own normal.
fn edges(glass: &[[Vec3; 3]]) -> Vec<([Vec3; 2], Vec<usize>)> {
    let place = |p: Vec3| (p * 100.0).round().as_ivec3().to_array();
    let mut all: Vec<([[i32; 3]; 2], [Vec3; 2], Vec<usize>)> = vec![];
    for (n, t) in glass.iter().enumerate() {
        for i in 0..3 {
            let edge = [t[i], t[(i + 1) % 3]];
            let mut key = edge.map(place);
            key.sort_unstable();
            match all.iter_mut().find(|e| e.0 == key) {
                Some(e) => e.2.push(n),
                None => all.push((key, edge, vec![n])),
            }
        }
    }
    all.into_iter().map(|(_, edge, of)| (edge, of)).collect()
}

/// Whether the triangles `of` an edge of `glass` go on flat over it (`CREASE`), so that no frame is there; false at the glass's border.
fn flat(glass: &[[Vec3; 3]], of: &[usize]) -> bool {
    let normal = |t: &[Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
    matches!(of, [a, b] if normal(&glass[*a]).dot(normal(&glass[*b])).abs() > CREASE)
}

/// The edges of `glass` a frame goes along: its border's, and those it is creased at.
pub(super) fn framed(glass: &[[Vec3; 3]]) -> Vec<[Vec3; 2]> {
    edges(glass).into_iter().filter(|(_, of)| !flat(glass, of)).map(|(edge, _)| edge).collect()
}

/// The panes between the frames: the triangles of `glass` that go on flat into each other.
pub(super) fn panes(glass: &[[Vec3; 3]]) -> Vec<Vec<[Vec3; 3]>> {
    let mut pane: Vec<usize> = (0..glass.len()).collect();
    for (_, of) in edges(glass).iter().filter(|(_, of)| flat(glass, of)) {
        let (a, b) = (pane[of[0]], pane[of[1]]);
        pane.iter_mut().filter(|p| **p == b).for_each(|p| *p = a);
    }
    (0..glass.len()).filter(|n| pane.contains(n)).map(|n| glass.iter().zip(&pane).filter(|(_, p)| **p == n).map(|(t, _)| *t).collect()).collect()
}

/// A corner of a surface that is cut: its place, and the surface's normal and texture's place there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Corner {
    at: Vec3,
    normal: Vec3,
    uv: Vec2,
}

impl Corner {
    /// The corner `share` of the way to `to`.
    fn toward(self, to: Corner, share: f32) -> Corner {
        Corner { at: self.at.lerp(to.at, share), normal: self.normal.lerp(to.normal, share), uv: self.uv.lerp(to.uv, share) }
    }

    /// The corner at `p`, if `p` is on the way to `to` and at neither end of it (to `EDGE`).
    fn between(self, to: Corner, p: Vec3) -> Option<Corner> {
        let way = to.at - self.at;
        let share = (p - self.at).dot(way) / way.length_squared();
        let on = p.distance(self.at + way * share) < EDGE && share.min(1.0 - share) * way.length() > EDGE;
        on.then(|| Corner { at: p, ..self.toward(to, share) })
    }
}

/// The convex panel `p` cut by the box between `room`'s two corners: what of it is inside (nothing, or a panel), and the panels outside.
fn cut(mut p: Vec<Corner>, room: (Vec3, Vec3)) -> (Vec<Corner>, Vec<Vec<Corner>>) {
    let mut outside = vec![];
    for (axis, bound, side) in (0..3).flat_map(|a| [(a, room.0[a], 1.0), (a, room.1[a], -1.0)]) {
        // (how far each corner is in past this side of the box)
        let into: Vec<f32> = p.iter().map(|c| (c.at[axis] - bound) * side).collect();
        if into.iter().all(|d| *d <= EDGE) {
            outside.push(p);
            return (vec![], outside.into_iter().filter(|p| p.len() > 2).collect());
        }
        if into.iter().all(|d| *d >= -EDGE) {
            continue;
        }
        let (mut inner, mut outer) = (vec![], vec![]);
        for i in 0..p.len() {
            let j = (i + 1) % p.len();
            if into[i] >= 0.0 {
                inner.push(p[i]);
            }
            if into[i] <= 0.0 {
                outer.push(p[i]);
            }
            if into[i] * into[j] < 0.0 {
                // (from the outer corner to the inner one, whichever way round: a panel that shares the edge is cut at the same point)
                let (from, to) = if into[i] < into[j] { (i, j) } else { (j, i) };
                let met = p[from].toward(p[to], into[from] / (into[from] - into[to]));
                inner.push(met);
                outer.push(met);
            }
        }
        outside.push(outer);
        p = inner;
    }
    (p, outside.into_iter().filter(|p| p.len() > 2).collect())
}

/// A flat panel of ours cut by the box `room`: the part inside it, if there is one, and the parts outside.
pub(super) fn cut_panel(panel: &[Vec3], room: (Vec3, Vec3)) -> (Option<Vec<Vec3>>, Vec<Vec<Vec3>>) {
    let places = |p: Vec<Corner>| p.into_iter().map(|c| c.at).collect::<Vec<_>>();
    let (inside, outside) = cut(panel.iter().map(|&at| Corner { at, ..default() }).collect(), room);
    ((inside.len() > 2).then(|| places(inside)), outside.into_iter().map(places).collect())
}

/// Every corner of the pieces the box `room` cuts the triangles of `geosets` into, for `split` to break the triangles beside them at. Each of
/// the box's sides cuts a triangle right across (`cut`), so a neighbour that the box doesn't meet, or a piece cut off before, can have such a
/// corner on a side without having it as its own. The two are then drawn each by its own rounding, and a pixel between them can stay open: a
/// dot of what is behind in the shut door's outline.
pub(super) fn cut_points(geosets: &[Geoset], room: (Vec3, Vec3)) -> Vec<Vec3> {
    let mut points = vec![];
    for t in geosets.iter().flat_map(triangles) {
        let (inside, outside) = cut(t.map(|at| Corner { at, ..default() }).to_vec(), room);
        if inside.len() > 2 {
            for at in outside.iter().chain([&inside]).flatten().map(|c| c.at) {
                if !points.contains(&at) {
                    points.push(at);
                }
            }
        }
    }
    points
}

/// Triangle `t` broken at those of `points` that are on its sides, so that it has them as corners: the triangles it comes to. (Each break
/// hands on only the points after its own: the ones before it are on no side of `t`.)
fn broken(t: [Corner; 3], points: &[Vec3]) -> Vec<[Corner; 3]> {
    for (n, &p) in points.iter().enumerate() {
        for i in 0..3 {
            let [a, b, c] = [t[i], t[(i + 1) % 3], t[(i + 2) % 3]];
            if let Some(m) = a.between(b, p) {
                return [[a, m, c], [m, b, c]].into_iter().flat_map(|t| broken(t, &points[n + 1..])).collect();
            }
        }
    }
    vec![t]
}

/// Geoset `g` of the hull with the box `room` cut out of it: what is left, and what was inside; None where nothing changes of it. The triangles
/// the box doesn't meet are left as they are, corners and all, but for those with one of the cut's `points` (`cut_points`) on a side.
pub(super) fn split(g: &Geoset, room: (Vec3, Vec3), points: &[Vec3]) -> Option<(Geoset, Geoset)> {
    let corner = |i: u32| {
        let i = i as usize;
        Corner { at: g.positions.get(i).copied().unwrap_or_default().into(), normal: g.normals.get(i).copied().unwrap_or_default().into(),
                 uv: g.uvs.get(i).copied().unwrap_or_default().into() }
    };
    let bare = || Geoset { positions: vec![], normals: vec![], uvs: vec![], joints: vec![], weights: vec![], indices: vec![], material: g.material,
                           indoor: g.indoor, frames: vec![] };
    // (a panel, in triangles from its first corner)
    let add = |to: &mut Geoset, p: &[Corner]| {
        for t in (1..p.len() - 1).flat_map(|k| broken([p[0], p[k], p[k + 1]], points)) {
            let first = to.positions.len() as u32;
            to.positions.extend(t.iter().map(|c| c.at.to_array()));
            to.normals.extend(t.iter().map(|c| c.normal.to_array()));
            to.uvs.extend(t.iter().map(|c| c.uv.to_array()));
            to.indices.extend(first..first + 3);
        }
    };
    let (mut left, mut inside) = (Geoset { positions: g.positions.clone(), normals: g.normals.clone(), uvs: g.uvs.clone(), ..bare() }, bare());
    let mut changed = false;
    for t in g.indices.chunks_exact(3) {
        let own = [t[0], t[1], t[2]].map(corner);
        let (p, outside) = cut(own.to_vec(), room);
        if p.len() > 2 {
            add(&mut inside, &p);
            outside.iter().for_each(|p| add(&mut left, p));
        } else if broken(own, points).len() > 1 {
            add(&mut left, &own);
        } else {
            left.indices.extend(t);
            continue;
        }
        changed = true;
    }
    changed.then_some((left, inside))
}

/// The sides of the triangles `t` that none of them has the other way round, between the very same two corners: the rims of what they make, and
/// the cracks in it.
#[cfg(test)]
pub(super) fn open_sides(t: &[[Vec3; 3]]) -> std::collections::HashSet<[[u32; 3]; 2]> {
    // (-0 made 0)
    let bits = |p: Vec3| (p + Vec3::ZERO).to_array().map(f32::to_bits);
    let sides: std::collections::HashSet<_> = t.iter().flat_map(|t| [0, 1, 2].map(|i| [bits(t[i]), bits(t[(i + 1) % 3])])).collect();
    sides.iter().filter(|[a, b]| a != b && !sides.contains(&[*b, *a])).copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A geoset of flat triangles, each corner's texture's place its x and y and its normal +z.
    fn geoset(material: u32, t: &[[Vec3; 3]]) -> Geoset {
        let p: Vec<Vec3> = t.iter().flatten().copied().collect();
        Geoset { positions: p.iter().map(|p| p.to_array()).collect(), normals: vec![[0.0, 0.0, 1.0]; p.len()], uvs: p.iter().map(|p| [p.x, p.y]).collect(),
                 joints: vec![], weights: vec![], indices: (0..p.len() as u32).collect(), material, indoor: false, frames: vec![] }
    }

    /// A wall 10 m long, its end at z 0 from `a` to `b`.
    fn wall(a: Vec3, b: Vec3) -> [[Vec3; 3]; 2] {
        [[a, b - Vec3::Z * 10.0, b], [a, a - Vec3::Z * 10.0, b - Vec3::Z * 10.0]]
    }

    /// A square tube 4 m wide and 3 m high (its walls at x -2 and 2, y 2 and 5), from z -10 to 0, its right wall of glass (material 9),
    /// drawn from outside.
    fn tube() -> Vec<Geoset> {
        let v = Vec3::new;
        let (bl, br, tr, tl) = (v(-2.0, 2.0, 0.0), v(2.0, 2.0, 0.0), v(2.0, 5.0, 0.0), v(-2.0, 5.0, 0.0));
        vec![geoset(1, &[wall(bl, br), wall(tr, tl), wall(tl, bl)].concat()), geoset(9, &wall(br, tr))]
    }

    /// A cut across the hull (`Section`): the lining is `GAP` in from what the line meets, round the cabin's middle and level from it; the
    /// glass's lower edge is where the line down along it leaves it, to the next degree; the lining cuts a corner off.
    #[test]
    fn a_section_measures_the_hull() {
        let hull = Hull::new(&tube(), 9);
        let s = hull.section(-5.0);
        assert_eq!(s.middle(), Vec3::new(0.0, 3.3, -5.0));
        assert!(s.at(0.0).abs_diff_eq(Vec3::new(0.0, 5.0 - GAP, -5.0), 1e-5) && s.at(90.0).abs_diff_eq(Vec3::new(2.0 - GAP, 3.3, -5.0), 1e-5), "{}", s.at(90.0));
        assert!((s.half_width(2.5) - 2.0 + GAP).abs() < 1e-5);
        // (the right wall's foot is 1.3 under the middle and 2 out: at 123.02 degrees)
        assert_eq!(s.glass_to(), 124.0);
        assert!(s.under_glass(0.02).abs_diff_eq(s.at(125.0) + (way(125.0) * (GAP - 0.02)).extend(0.0), 1e-5), "{}", s.under_glass(0.02));
        // (at the top's corner, 49.6 degrees round, the wall 3 degrees on is nearer)
        assert!(s.lined(49.6).distance(s.middle()) < s.at(49.6).distance(s.middle()) - 0.05 && s.lined(90.0).abs_diff_eq(s.at(90.0), 0.01));
        // (none of it past its ends)
        assert_eq!(hull.section(1.0).at(0.0), hull.section(1.0).middle());
        assert_eq!(hull.section(1.0).half_width(3.0), 0.0);
        assert_eq!(hull.ends(), Some((-10.0, 0.0)));
        // (nor any notch in it)
        assert_eq!(s.notch(0.0), None);
    }

    /// The notch beside the canopy (`Section::notch`): the first whole degree past its bottom, here at 48.4 degrees round, looked for from
    /// the angle given on.
    #[test]
    fn a_section_finds_the_notch() {
        let v = |x: f32, y: f32| Vec3::new(x, y, 0.0);
        // (down the body's side to the notch, up over it and round the pod)
        let round = [v(0.0, 5.0), v(0.5, 5.0), v(0.9, 4.1), v(1.2, 4.5), v(2.0, 4.4), v(2.0, 2.0)];
        let hull = Hull::new(&[geoset(1, &round.windows(2).flat_map(|p| wall(p[0], p[1])).collect::<Vec<_>>())], 9);
        let s = hull.section(-5.0);
        assert_eq!((s.notch(0.0), s.notch(37.0), s.notch(49.0)), (Some(49.0), Some(49.0), None));
        assert!(s.at(48.0).x < 0.9 && s.at(49.0).x > 1.2 && s.lined(49.0).distance(s.middle()) < s.at(48.0).distance(s.middle()) + 0.02);
    }

    /// The shell round the cabin (`Hull::shell`): the tube's walls, the one behind something that comes in through it too; not what comes in,
    /// nor what is outside it.
    #[test]
    fn the_shell_is_what_is_round_the_cabin() {
        let v = Vec3::new;
        let to_left = |x: f32| [v(x, 2.5, -4.0), v(x, 4.5, -4.0), v(x, 3.5, -6.0)];
        let to_right = |x: f32| { let [a, b, c] = to_left(x); [a, c, b] };
        let n = |t: [Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).x;
        assert!(n(to_left(0.0)) < 0.0 && n(to_right(0.0)) > 0.0);
        // (a mount through the left wall, whose end has its outer side to the cabin, and a tank outside the right one, its two sides)
        let others = [to_right(-1.5), to_left(2.2), to_right(2.4)];
        let mut geosets = tube();
        geosets.push(geoset(1, &others));
        let hull = Hull::new(&geosets, 9);
        assert!(geosets[..2].iter().flat_map(triangles).all(|t| hull.shell(&t, 0.0)));
        assert!(!others.iter().any(|t| hull.shell(t, 0.0)) && !triangles(&geosets[0]).iter().any(|t| hull.shell(t, -11.0)));
    }

    /// The glass's frames and panes (`framed`, `panes`): a border all round and at a crease, none over the flat; the panes are what is
    /// between them.
    #[test]
    fn glass_is_framed_at_its_creases() {
        let v = Vec3::new;
        // (a flat square of two triangles, and one folded up from its right side)
        let glass = [[v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(1.0, 1.0, 0.0)], [v(0.0, 0.0, 0.0), v(1.0, 1.0, 0.0), v(0.0, 1.0, 0.0)],
                     [v(1.0, 0.0, 0.0), v(1.0, 1.0, 0.0), v(1.5, 0.5, 1.0)]];
        assert_eq!(framed(&glass).len(), 6);
        assert!(!framed(&glass).iter().any(|e| e.contains(&v(0.0, 0.0, 0.0)) && e.contains(&v(1.0, 1.0, 0.0))));
        assert_eq!(panes(&glass), vec![glass[..2].to_vec(), vec![glass[2]]]);
    }

    /// The area of `g`'s triangles.
    fn area(g: &Geoset) -> f32 {
        triangles(g).iter().map(|t| (t[1] - t[0]).cross(t[2] - t[0]).length() / 2.0).sum()
    }

    /// A box cut out of a geoset (`split`): the piece is what was in the box, the rest what is left, no more and no less; the texture and
    /// the normals go on over the cut; a triangle the box doesn't meet keeps its corners; and nothing is cut where nothing is in the box.
    #[test]
    fn a_box_is_cut_out_whole() {
        let v = Vec3::new;
        let g = geoset(3, &[[v(0.0, 0.0, 0.0), v(4.0, 0.0, 0.0), v(4.0, 4.0, 0.0)], [v(0.0, 0.0, 0.0), v(4.0, 4.0, 0.0), v(0.0, 4.0, 0.0)],
                            [v(9.0, 0.0, 0.0), v(9.5, 0.0, 0.0), v(9.0, 1.0, 0.0)]]);
        let room = (v(1.0, 1.0, f32::NEG_INFINITY), v(3.0, 2.0, f32::INFINITY));
        let cut = |g: &Geoset, room| split(g, room, &cut_points(std::slice::from_ref(g), room));
        let (left, inside) = cut(&g, room).expect("a piece");
        assert!((area(&inside) - 2.0).abs() < 1e-5 && (area(&left) + area(&inside) - area(&g)).abs() < 1e-4, "{} {}", area(&left), area(&inside));
        for (p, uv) in inside.positions.iter().zip(&inside.uvs).chain(left.positions.iter().zip(&left.uvs)) {
            assert!((p[0] - uv[0]).abs() < 1e-5 && (p[1] - uv[1]).abs() < 1e-5);
        }
        assert!(inside.positions.iter().all(|p| (1.0..=3.0).contains(&p[0]) && (1.0..=2.0).contains(&p[1])));
        assert!(inside.normals.iter().chain(&left.normals).all(|n| Vec3::from(*n).abs_diff_eq(Vec3::Z, 1e-6)));
        assert_eq!((inside.material, triangles(&left)[triangles(&left).len() - 1]), (3, triangles(&g)[2]));
        assert!(cut(&g, (v(20.0, 0.0, -1.0), v(21.0, 1.0, 1.0))).is_none());
        assert_eq!(cut_panel(&[v(0.0, 0.0, 0.0), v(4.0, 0.0, 0.0), v(4.0, 4.0, 0.0)], (v(5.0, 0.0, -1.0), v(6.0, 1.0, 1.0))).0, None);
    }

    /// The cut leaves no crack (`cut_points`): of a body closed all round nothing is open after it, the piece in its place; not between the
    /// pieces, nor beside a triangle the box doesn't meet, here of another geoset. Without the points there are cracks.
    #[test]
    fn a_cut_leaves_no_crack() {
        let v = Vec3::new;
        // (a tetrahedron, and a box in through the middle of its left face)
        let (p, q, r, s) = (v(-2.0, 0.0, 0.3), v(-2.2, 4.0, -0.2), v(-1.9, 1.5, -4.0), v(2.0, 1.0, -1.0));
        let body = [geoset(1, &[[p, q, r]]), geoset(2, &[[p, r, s], [q, p, s], [r, q, s]])];
        assert!(open_sides(&body.iter().flat_map(triangles).collect::<Vec<_>>()).is_empty());
        let room = (v(f32::NEG_INFINITY, 1.1, -2.0), v(-1.6, 2.3, -0.8));
        let open = |points: &[Vec3]| {
            let drawn = |g: &Geoset| split(g, room, points).map_or_else(|| triangles(g), |(left, inside)| [triangles(&left), triangles(&inside)].concat());
            open_sides(&body.iter().flat_map(drawn).collect::<Vec<_>>()).len()
        };
        let points = cut_points(&body, room);
        assert!(split(&body[1], room, &[]).is_none() && split(&body[1], room, &points).is_some_and(|(_, inside)| inside.indices.is_empty()));
        assert!(open(&[]) > 0 && open(&points) == 0, "{} {}", open(&[]), open(&points));
    }
}
