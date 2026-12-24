//! The walls, floors and ceilings of a ship's rooms (#983, `super`): flat faces of our own, how each is drawn and what it
//! stops, and the outlines along a hull that give a room its shape. How many rooms a ship has, where and how high they are is
//! its own module's (the troop ship's: `crate::troop_ship::rooms`).
//!
//! What is drawn isn't always what people should meet: a body is moved level and swept at the height of its feet, its fall isn't
//! swept, and every character has the same one whatever his size (bf_play's play.rs). So stairs and steps are walked on
//! slopes that nobody sees, and whatever keeps people from somewhere is an upright wall higher than they jump (`Walls::hold`).

use bevy::math::{Vec2, Vec3};

use super::body;
use super::clip::{area, fan, Cell};
use super::skin::Skin;

/// How high over a floor and over stairs (m) the walls that hold people are kept free of the hull's leaning one: 2 m, as high as a
/// body is and as far as it stays under a ceiling in a jump.
pub const HEADROOM: f32 = body::HEIGHT + body::HEAD_ROOM;
/// How much higher than a jump gets on level ground (m) the walls are that nobody is to get over, for a ship that leans. The ceiling
/// is higher then over the middle of a body than over the wall it is at, the wall's top lower, and a body that has risen under
/// the ceiling flies on toward where that comes down: 7 cm all together at 6 degrees for a run's jump, and 10 at 7.8. Reloaded's own.
const LEAN_ROOM: f32 = 0.1;
/// How far under a room's ceiling (m) the top of a wall can be that nobody there gets over, jump as he may: his feet come no
/// nearer to the ceiling than HEADROOM (bf_play's `under_rock`), a step reaches `body::STEP_UP` over them, and LEAN_ROOM is over.
pub const OUT_OF_REACH: f32 = HEADROOM - body::STEP_UP - LEAN_ROOM;
/// How far (m) an edge that people can step off reaches over the wall under it, in what holds them: who steps off
/// is then in front of that wall, where it holds him, and not on its very plane, where neither of its faces would
/// (`crate::arena`, PLANE_MARGIN: 1 cm) and he'd get in under the edge.
pub const OVERHANG: f32 = 0.1;
/// How far (m) every wall is kept from the hull's skin at least, wherever between two stations.
pub const CLEAR: f32 = 0.05;
/// How far (m) past a room's faces the space it takes up reaches: over the slack between two rooms' cells
/// and the hull's unevenness, less than the gap to the next room.
pub const CELL_SLACK: f32 = 0.02;

/// What a face stops: nothing (a rail, a tread), nothing itself but for an unseen face a little behind it (a riser,
/// `Walls::floor`), people alone (as a level's blockers do, `Arena::place_with_blocker`), or all that meets
/// collision: people, shots, grenades, the camera.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stops {
    Nothing,
    Behind,
    People,
    All,
}

/// How a face is made: what it is drawn with (`L`: whatever a ship tells its pictures and its lights apart by; None for one that
/// is never drawn), how many times a metre its picture repeats, whether it is drawn from both sides, and what it stops.
#[derive(Clone, Copy, Debug)]
pub struct Look<L> {
    pub drawn: Option<L>,
    pub scale: f32,
    pub both: bool,
    pub stops: Stops,
}

impl<L> Look<L> {
    /// Drawn from its front and solid, its picture twice a metre.
    pub fn new(with: L) -> Look<L> {
        Look { drawn: Some(with), scale: 0.5, both: false, stops: Stops::All }
    }

    /// The big surfaces' picture, larger: 0.35 times a metre.
    pub fn large(self) -> Look<L> {
        Look { scale: 0.35, ..self }
    }

    /// Drawn from both sides: a thin sheet between two places people can be in. Every other face is drawn from its
    /// front alone, as the levels' walls are: a quick turn takes the follow camera into a wall for some frames
    /// (its distance eases, bf_play's play_camera.rs), and from there it is seen through.
    pub fn sheet(self) -> Look<L> {
        Look { both: true, ..self }
    }

    /// Drawn only: something else stands for it in the collision.
    pub fn hollow(self) -> Look<L> {
        Look { stops: Stops::Nothing, ..self }
    }

    /// Drawn only, with an unseen face a little behind it in the collision.
    pub fn backed(self) -> Look<L> {
        Look { stops: Stops::Behind, ..self }
    }

    /// Never drawn: what is met close by a drawn shape that would catch a body, in its place.
    pub fn unseen() -> Look<L> {
        Look { drawn: None, scale: 0.0, both: false, stops: Stops::All }
    }

    /// Never drawn and met by people alone: what holds them where nothing drawn would, or not well.
    pub fn people() -> Look<L> {
        Look { stops: Stops::People, ..Look::unseen() }
    }
}

/// One flat face of ours: its corners (wound to face `normal`) and how it is made.
#[derive(Clone, Debug)]
pub struct Face<L> {
    pub points: Vec<Vec3>,
    pub normal: Vec3,
    pub look: Look<L>,
}

impl<L> Face<L> {
    /// Where point `p` of the face is on its picture: laid flat on the plane the face lies nearest to
    /// (v down, as the game's pictures are).
    pub fn uv(&self, p: Vec3) -> Vec2 {
        let n = self.normal.abs();
        let (u, v) = if n.x >= n.y && n.x >= n.z { (p.z, p.y) } else if n.y >= n.z { (p.x, p.z) } else { (p.x, p.y) };
        Vec2::new(u, -v) * self.look.scale
    }
}

/// A room's outline at one place along the ship (`z`): its wall on one side from the floor up, each point
/// (half width, height); the other side mirrors it. The first is the floor's height, the last the
/// ceiling's.
#[derive(Clone, Debug)]
pub struct Station {
    pub z: f32,
    pub wall: Vec<Vec2>,
}

impl Station {
    /// Corner `i` of the wall on `side` (1 the right, -1 the left).
    pub fn corner(&self, side: f32, i: usize) -> Vec3 {
        Vec3::new(side * self.wall[i].x, self.wall[i].y, self.z)
    }

    /// The floor's and the ceiling's height, and half their widths.
    pub fn floor(&self) -> Vec2 {
        self.wall[0]
    }

    /// See `floor`.
    pub fn ceiling(&self) -> Vec2 {
        self.wall[self.wall.len() - 1]
    }

    /// The point `x` across at the floor's (`up` false) or the ceiling's height.
    pub fn level(&self, x: f32, up: bool) -> Vec3 {
        Vec3::new(x, if up { self.ceiling().y } else { self.floor().y }, self.z)
    }

    /// Half the room's width at height `y`.
    pub fn half(&self, y: f32) -> f32 {
        let k = self.wall.windows(2).position(|w| y <= w[1].y).unwrap_or(self.wall.len() - 2);
        let (a, b) = (self.wall[k], self.wall[k + 1]);
        a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y).max(1e-6)).clamp(0.0, 1.0)
    }

    /// Where an upright wall beside the room's own holds people (`Walls::hold_along`): how far out, the least the wall leaves
    /// from the floor to HEADROOM over it, and up to what height: to where the wall comes further in than that, or to the
    /// ceiling.
    pub fn upright(&self) -> (f32, f32) {
        let head = self.floor().y + HEADROOM;
        // (the wall is straight between its corners: it comes in the farthest at one, or at the head's height; under a raised
        // floor several lie at the floor's height, the last of them the wall's foot)
        let x = self.wall.windows(2).filter(|w| w[0].y < head && w[1].y > w[0].y).map(|w| w[0].x).fold(self.half(head), f32::min);
        let over = self.wall.windows(2).filter(|w| w[1].y > head).find(|w| w[1].x < x);
        (x, over.map_or(self.ceiling().y, |w| (w[0].y + (w[1].y - w[0].y) * ((w[0].x - x) / (w[0].x - w[1].x)).clamp(0.0, 1.0)).max(head)))
    }
}

/// A room as its outlines along the ship, in order, each wall between two of them flat.
pub struct Loft(pub Vec<Station>);

/// The face between corners `a` and `b` of one outline and `c` and `d` of the next, as it is drawn: two
/// triangles, split from its first corner to its third (`fan`). The shares of the four corners in the
/// point `s` along and `t` up it.
fn shares(s: f32, t: f32) -> [f32; 4] {
    if t <= s { [1.0 - s, s - t, t, 0.0] } else { [1.0 - t, 0.0, s, t - s] }
}

impl Loft {
    /// The room with its walls drawn in wherever one comes nearer the hull's skin than CLEAR between its
    /// stations (the hull steps in where a station doesn't stand: behind the cockpit's roof, at the back
    /// end of the legs' wells): the four corners of a face too far out come in by their share of it, a
    /// few times over.
    pub fn inside(mut self, skin: &Skin) -> Loft {
        /// How many parts each side of a face is looked at in.
        const ALONG: usize = 16;
        for _ in 0..40 {
            let mut moved = false;
            for k in 0..self.0.len() - 1 {
                for i in 0..self.0[k].wall.len() - 1 {
                    for (s, t) in (0..=ALONG).flat_map(|s| (0..=ALONG).map(move |t| (s as f32 / ALONG as f32, t as f32 / ALONG as f32))) {
                        let corners = [(k, i), (k + 1, i), (k + 1, i + 1), (k, i + 1)];
                        let shares = shares(s, t);
                        let p = corners.iter().zip(shares).map(|(&(k, i), w)| self.0[k].wall[i].extend(self.0[k].z) * w).sum::<Vec3>();
                        let over = p.x - (skin.near(p.y, p.z, 0.0) - CLEAR);
                        if over > 1e-3 {
                            moved = true;
                            let all = shares.iter().map(|w| w * w).sum::<f32>();
                            for (&(k, i), w) in corners.iter().zip(shares) {
                                let x = &mut self.0[k].wall[i].x;
                                *x = (*x - over * w / all).max(0.2);
                            }
                        }
                    }
                }
            }
            if !moved {
                break;
            }
        }
        self
    }

    /// The stations two by two.
    pub fn pairs(&self) -> impl Iterator<Item = (&Station, &Station)> {
        self.0.windows(2).map(|w| (&w[0], &w[1]))
    }

    /// The outline at `z`, on the walls as they are drawn (between two stations, in proportion).
    pub fn at(&self, z: f32) -> Station {
        let up = self.0[0].z < self.0[1].z;
        let k = self.0.windows(2).position(|w| if up { z <= w[1].z } else { z >= w[1].z }).unwrap_or(self.0.len() - 2);
        let (a, b) = (&self.0[k], &self.0[k + 1]);
        let share = ((z - a.z) / (b.z - a.z)).clamp(0.0, 1.0);
        Station { z, wall: a.wall.iter().zip(&b.wall).map(|(p, q)| p.lerp(*q, share)).collect() }
    }
}

/// The rooms of a ship as they are put together: their faces, and the convex cells of the space they take up, where the game's own
/// faces are cut away (`super::clip::less_all`).
pub struct Walls<L> {
    pub faces: Vec<Face<L>>,
    pub cells: Vec<Cell>,
}

impl<L> Default for Walls<L> {
    fn default() -> Self {
        Walls { faces: vec![], cells: vec![] }
    }
}

impl<L: Copy> Walls<L> {
    /// Adds a face with these corners, wound so that it faces `toward` (a direction it leans to), its
    /// first corner kept first so it is split the same way whichever way it faces. One with no area (a wall
    /// under a raised floor) is left out.
    pub fn face(&mut self, points: &[Vec3], toward: Vec3, look: Look<L>) {
        let mut points = points.to_vec();
        let mut a = area(&points);
        if a.length() < 1e-5 {
            return;
        }
        if a.dot(toward) < 0.0 {
            points[1..].reverse();
            a = -a;
        }
        self.faces.push(Face { points, normal: a.normalize(), look });
    }

    /// Adds an upright wall that holds people alone, from `a` to `b` on a floor up to height `top`. What is to keep them from
    /// somewhere has to be upright, and higher than they jump: a fall isn't swept, and a body meets a face from the side of it
    /// its feet are on (`crate::arena`), so whoever jumped over a low wall, or out over the foot of one that leans out,
    /// would come down behind it.
    pub fn hold(&mut self, a: Vec3, b: Vec3, top: f32) {
        self.face(&[a, b, b.with_y(top), a.with_y(top)], (b - a).cross(Vec3::Y), Look::people());
    }

    /// Adds the upright walls that hold people along the wall of a room on `side`, between lengths `from` and `to`: at the
    /// least it leaves them there (`Station::upright`), and round its ribs (`ribs`, their z, each `depth` into the room and
    /// `width` along it), their sides led out by a rib's depth so that one walking along the wall goes past and doesn't
    /// catch. The drawn walls alone wouldn't do where a hull bulges and they lean out from their feet (over the troop
    /// ship's legs' wells by 1.9 m).
    pub fn hold_along(&mut self, loft: &Loft, side: f32, (from, to): (f32, f32), ribs: &[f32], (depth, width): (f32, f32)) {
        let half = width / 2.0;
        let rib = |z: f32| ribs.iter().map(|r| (half + depth - (z - r).abs()).clamp(0.0, depth)).fold(0.0, f32::max);
        let corners = ribs.iter().flat_map(|r| [r - half - depth, r - half, r + half, r + half + depth]);
        let mut along: Vec<f32> = loft.0.iter().map(|s| s.z).chain(corners).filter(|z| (from..to).contains(z)).chain([from, to]).collect();
        along.sort_by(f32::total_cmp);
        for w in along.windows(2) {
            let [(a, a_top), (b, b_top)] = [w[0], w[1]].map(|z| {
                let s = loft.at(z);
                let (x, top) = s.upright();
                (Vec3::new(side * (x - rib(z)), s.floor().y, z), top)
            });
            self.face(&[a, b, b.with_y(b_top), a.with_y(a_top)], Vec3::X * -side, Look::people());
        }
    }

    /// Adds the six faces of the box from `a` to `b`, facing out.
    pub fn slab(&mut self, a: Vec3, b: Vec3, look: Look<L>) {
        let (lo, hi) = (a.min(b), a.max(b));
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            // (the two other axes, and the box's four corners round the axis at each end of it)
            let (u, v) = (Vec3::new(axis.z, axis.x, axis.y), Vec3::new(axis.y, axis.z, axis.x));
            for (end, out) in [(lo, -axis), (hi, axis)] {
                let foot = end * axis + lo * (Vec3::ONE - axis);
                let (du, dv) = ((hi - lo) * u, (hi - lo) * v);
                self.face(&[foot, foot + du, foot + du + dv, foot + dv], out, look);
            }
        }
    }

    /// Adds a room's two walls, strip `i` of them (counted from the floor) with the look `look` gives it.
    pub fn walls(&mut self, loft: &Loft, look: impl Fn(usize) -> Look<L>) {
        for (a, b) in loft.pairs() {
            for side in [1.0, -1.0] {
                for i in 0..a.wall.len() - 1 {
                    self.face(&[a.corner(side, i), b.corner(side, i), b.corner(side, i + 1), a.corner(side, i + 1)], Vec3::X * -side, look(i));
                }
            }
        }
    }

    /// Adds a strip of a room's floor or ceiling (`up`) on `side` between two stations, from `from` to `to`
    /// m from the middle (None: to the wall).
    pub fn strip(&mut self, a: &Station, b: &Station, side: f32, (from, to): (f32, Option<f32>), up: bool, look: Look<L>) {
        let edge = |s: &Station| to.unwrap_or(if up { s.ceiling().x } else { s.floor().x });
        self.face(&[a.level(side * from, up), a.level(side * edge(a), up), b.level(side * edge(b), up), b.level(side * from, up)],
                  if up { Vec3::NEG_Y } else { Vec3::Y }, look);
    }

    /// Adds a room's floor on `side` between two stations, from `from` m from the middle to the wall. Between two stations
    /// 0.1 m apart where it goes up by more than a step (onto the troop ship's legs' wells), what is drawn is a riser as
    /// deep, on which nothing would hold a body: it isn't level, and the deck ends at its foot. What holds one there is
    /// the upper floor out to that foot, an upright wall under it, that much set back (OVERHANG), and the lower
    /// floor in to that wall.
    pub fn floor(&mut self, a: &Station, b: &Station, side: f32, from: f32, look: Look<L>) {
        let (low, high) = if a.floor().y < b.floor().y { (a, b) } else { (b, a) };
        let (down, up) = (low.floor().y, high.floor().y);
        let unseen = Look::unseen();
        let at = |s: &Station, x: f32, y: f32| Vec3::new(side * x, y, s.z);
        if up - down < 0.01 {
            return self.strip(a, b, side, (from, None), false, look);
        }
        self.strip(a, b, side, (from, None), false, look.backed());
        // (the lower floor and the upright wall are as wide as the riser's foot, and the gap between that wall and the riser
        // at its end is closed: grenades got out there)
        let (edge, foot, corner) = (at(low, low.half(down), down), at(high, low.half(down), down), at(high, high.half(up), up));
        self.face(&[at(low, from, up), at(low, low.half(up), up), corner, at(high, from, up)], Vec3::Y, unseen);
        self.face(&[at(low, from, down), edge, foot, at(high, from, down)], Vec3::Y, unseen);
        self.face(&[at(high, from, down), foot, corner, at(high, from, up)], Vec3::Z * (low.z - high.z), unseen);
        self.face(&[edge, foot, corner], Vec3::X * -side, unseen);
    }

    /// Adds the wall across a room at station `s`, facing `toward`.
    pub fn end(&mut self, s: &Station, toward: Vec3, look: Look<L>) {
        for i in 0..s.wall.len() - 1 {
            self.face(&[s.corner(-1.0, i), s.corner(1.0, i), s.corner(1.0, i + 1), s.corner(-1.0, i + 1)], toward, look);
        }
    }

    /// Adds the cell of a room's space on `side` between two stations, from `from` m from the middle to the
    /// wall.
    pub fn cell(&mut self, a: &Station, b: &Station, side: f32, from: f32) {
        let mut points: Vec<Vec3> = [a, b].iter().flat_map(|s| (0..s.wall.len()).map(|i| s.corner(side, i))).collect();
        points.extend([a, b].iter().flat_map(|s| [s.level(side * from, false), s.level(side * from, true)]));
        let mut ways = vec![Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z];
        let mut way = |corners: &[Vec3], toward: Vec3| {
            let n = area(corners);
            ways.push(if n.dot(toward) < 0.0 { -n } else { n });
        };
        for i in 0..a.wall.len() - 1 {
            way(&[a.corner(side, i), b.corner(side, i), b.corner(side, i + 1), a.corner(side, i + 1)], Vec3::X * side);
        }
        way(&[a.level(0.0, true), a.level(1.0, true), b.level(1.0, true), b.level(0.0, true)], Vec3::Y);
        way(&[a.level(0.0, false), a.level(1.0, false), b.level(1.0, false), b.level(0.0, false)], Vec3::NEG_Y);
        self.cells.push(Cell::round(&points, &ways, CELL_SLACK));
    }

    /// Adds a rib round a room at `z`, `width` along the ship and `depth` into the room: up both walls, and
    /// across the ceiling, `beam` deep, on each side `beams` names, from how far from the middle. People are held
    /// by sides that lean out by its depth, so that one walking along the wall is led past it and doesn't catch; where an
    /// upright wall holds them they don't come to it (`hold_along`).
    pub fn rib(&mut self, loft: &Loft, z: f32, (depth, width, beam): (f32, f32, f32), look: Look<L>, beams: &[(f32, f32)]) {
        let people = Look::people();
        let (a, b) = (loft.at(z - width / 2.0), loft.at(z + width / 2.0));
        let (before, after) = (loft.at(z - width / 2.0 - depth), loft.at(z + width / 2.0 + depth));
        let inner = |s: &Station, side: f32, i: usize| s.corner(side, i) - Vec3::X * side * depth;
        for side in [1.0, -1.0] {
            for i in 0..a.wall.len() - 1 {
                let into = Vec3::X * -side;
                for (s, out) in [(&a, Vec3::NEG_Z), (&b, Vec3::Z)] {
                    self.face(&[s.corner(side, i), inner(s, side, i), inner(s, side, i + 1), s.corner(side, i + 1)], out, look);
                }
                let front = [inner(&a, side, i), inner(&b, side, i), inner(&b, side, i + 1), inner(&a, side, i + 1)];
                self.face(&front, into, look);
                self.face(&[before.corner(side, i), inner(&a, side, i), inner(&a, side, i + 1), before.corner(side, i + 1)], into, people);
                self.face(&[inner(&b, side, i), after.corner(side, i), after.corner(side, i + 1), inner(&b, side, i + 1)], into, people);
            }
        }
        for &(side, from) in beams {
            let edge = |s: &Station| side * s.ceiling().x;
            let down = |s: &Station, x: f32| s.level(x, true) - Vec3::Y * beam;
            let x = side * from;
            for (s, out) in [(&a, Vec3::NEG_Z), (&b, Vec3::Z)] {
                self.face(&[s.level(x, true), s.level(edge(s), true), down(s, edge(s)), down(s, x)], out, look);
            }
            let under = [down(&a, x), down(&a, edge(&a)), down(&b, edge(&b)), down(&b, x)];
            self.face(&under, Vec3::NEG_Y, look);
            self.face(&[before.level(x, true), before.level(edge(&before), true), down(&a, edge(&a)), down(&a, x)], Vec3::NEG_Y, people);
            self.face(&[down(&b, x), down(&b, edge(&b)), after.level(edge(&after), true), after.level(x, true)], Vec3::NEG_Y, people);
        }
    }

    /// The triangles of the faces that stop `what` (All or People), each with its twin facing the other way, as
    /// the game's collision surfaces have theirs (`crate::arena`'s notes): met from both sides.
    pub fn solid(&self, what: Stops) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        self.faces.iter().filter(move |f| f.look.stops == what).flat_map(|f| fan(&f.points).flat_map(|t| [t, [t[0], t[2], t[1]]]).collect::<Vec<_>>())
    }
}
