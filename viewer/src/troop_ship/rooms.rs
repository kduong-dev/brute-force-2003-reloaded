//! The troop ship's rooms (#983, `super`): their walls, floors, ceilings, ribs, stairs and steps as flat
//! faces, what of them holds a body, and the space they take up (where the game's own hull faces are cut
//! away). All of it is Reloaded's own: the game's ship has the hold at the ramp and nothing else inside.
//! The measures are the design's (#983's, approved by the product owner), and the walls and ceilings
//! that follow the hull take its shape from the player's own mesh (`Skin`).
//!
//! The ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::clip::{area, fan, Cell};
use super::skin::Skin;

/// The main deck's height (m): the hold's own floor is at 3.85.
pub const MAIN_DECK: f32 = 3.9;
/// The upper deck's height (m): 0.2 under the design's 9.0, so that a man as tall as Tex (2.23 m as he stands)
/// has his head under its ceiling, over which the hull's roof leaves no room (`UPPER_CEILING`).
pub const UPPER_DECK: f32 = 8.8;
/// The main deck's ceiling (m), 0.1 under the upper deck's floor. It comes down with the hull's roof at the
/// nose.
const MAIN_CEILING: f32 = 8.7;
/// How high the floor lies over the landing legs' wells (m), whose roofs reach 5.3 at the walls.
const OVER_WELL: f32 = 5.3;
/// The wells' half length along the ship (m): the floor is raised between -WELL and WELL.
const WELL: f32 = 3.42;
/// The outer faces of the walls round the hold (the hold's own are at 1.78), and where they end at the
/// nose and at the back room.
const HOLD_WALL: f32 = 1.92;
const HOLD_FRONT: f32 = -13.67;
const HOLD_BACK: f32 = 2.9;
/// The hold's own end wall (the game's, with the door in it).
pub(super) const HOLD_END: f32 = 2.77;
/// The door as it stands open: half its width, its foot and its top (the door's own in the game's
/// picture of it).
pub(super) const DOOR: (f32, f32, f32) = (0.77, 3.85, 7.81);

/// The stations along the ship (z) where each room's outline is taken from the hull: the galleries
/// beside the hold, the gunner's room in the nose, the back room, the upper deck.
const GALLERY: [f32; 16] = [-14.2, -13.5, -12.0, -10.5, -9.0, -7.5, -6.0, -5.2, -4.2, -3.45, -3.35, -2.2, -1.2, 0.0, 1.8, 2.8];
const GUNNER: [f32; 5] = [-14.2, -15.5, -17.0, -18.5, -19.8];
const BACK: [f32; 7] = [2.8, 3.4, 3.5, 4.2, 5.5, 6.8, 6.9];
const UPPER: [f32; 18] = [-12.05, -11.4, -10.4, -9.2, -8.0, -7.0, -6.1, -5.2, -4.0, -3.0, -2.2, -1.0, 0.5, 1.8, 3.4, 4.7, 6.0, 6.9];
/// The upper deck's ceiling (z, height): under the hull's roof, which is lowest over the middle of the crew room
/// (11.15, 5 cm over it) and comes down to the windscreen (`super::tests` checks it against the player's own hull).
const UPPER_CEILING: [(f32, f32); 6] = [(-12.05, 10.55), (-11.0, 10.93), (-10.0, 11.2), (-8.5, 11.4), (-4.2, 11.4), (-3.2, 11.1)];
/// The ribs: how deep into a room they stand at its walls, how wide they are along the ship and how deep their
/// beams come down from the ceiling, on the main deck and on the upper one (whose beams stay over Tex's head);
/// and where they are, by room.
const RIB: (f32, f32, f32) = (0.2, 0.22, 0.2);
const UPPER_RIB: (f32, f32, f32) = (0.12, 0.18, 0.06);
const GALLERY_RIBS: [f32; 6] = [-13.4, -10.5, -7.5, -4.7, -1.7, 1.6];
const GUNNER_RIB: f32 = -17.0;
const BACK_RIB: f32 = 5.4;
const UPPER_RIBS: [f32; 4] = [-9.8, -4.0, -1.0, 2.0];

/// The stairs to the upper deck: their left and right sides, their foot and their head (z), and how many
/// treads.
const STAIRS: (f32, f32) = (1.97, 3.65);
const STAIRS_FOOT: f32 = 5.7;
const STAIRS_HEAD: f32 = -2.2;
const TREADS: usize = 19;
/// The opening over the stairs in the upper deck's floor: its two sides and its back edge (its front edge
/// is the stairs' head).
const OPENING: (f32, f32, f32) = (HOLD_WALL, 3.8, 1.8);
/// Where the railings round it stand on the upper deck: the one beside it (x) and the one behind it (z).
pub(super) const RAILINGS: (f32, f32) = (1.82, 1.86);
/// The steps up to the left walkway and down again (over the leg's well): their two sides, how many, how
/// deep and how high each is, and where the last ends.
const STEPS: (f32, f32) = (-3.5, -1.93);
const STEP_COUNT: usize = 5;
const STEP: (f32, f32) = (0.31, 0.28);
const STEPS_TOP: f32 = 3.45;
/// How high over a floor and over the stairs (m) the walls that hold people are kept free of the hull's leaning one: a
/// body's 1.9 (bf_play's BODY_HEIGHT) and a little.
const HEADROOM: f32 = 2.0;
/// Where the right gallery ends for people (z): the floor over the right leg's well goes on under the stairs, whose treads
/// come down to 2.3 m over it here, just over a head as high as Tex's.
const LEDGE_END: f32 = -0.4;
/// How high (y) a wall stands that nobody in the galleries or the back room gets over, jump as he may: his feet come no nearer
/// to their ceiling than 2 m (his height and 0.1, bf_play's `under_rock`), and a step reaches 0.5 over them.
pub(super) const OVER_JUMP: f32 = MAIN_CEILING - 1.5;
/// The crew room's front wall and its doorway to the cockpit (half its width, its height: its lintel is as high
/// as the crew room's ceiling).
const BULKHEAD: f32 = -7.0;
const DOORWAY: (f32, f32) = (0.65, 2.3);
/// How high the front end of the cockpit's dash is (m): the foot of the windscreen.
const DASH_END: f32 = 9.5;

/// How far (m) an edge that people can step off reaches over the wall under it, in what holds them: who steps off
/// is then in front of that wall, where it holds him, and not on its very plane, where neither of its faces would
/// (`crate::arena`, PLANE_MARGIN: 1 cm) and he'd get in under the edge. More than a stride at 60 frames a second.
const OVERHANG: f32 = 0.1;

/// How far (m) every wall is kept from the hull's skin at least, wherever between two stations.
const CLEAR: f32 = 0.05;
/// How far (m) past a room's faces the space it takes up reaches: over the slack between two rooms' cells
/// and the hull's unevenness, less than the gap to the next room.
const CELL_SLACK: f32 = 0.02;

/// Which of the ship's lamps light a face (`super::props::lamps`). A lamp casts no shadow (none does in
/// the game), so each space has its own, or they would shine through the decks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Room {
    /// the game's own hold at the ramp
    Hold,
    /// the galleries beside it, the gunner's room and the back room
    Main,
    /// the crew room and the cockpit
    Upper,
}

/// What a face of ours is drawn with (bf_play's play_troop_ship.rs has the materials): the picture of the
/// hold's own walls, the one of the hull's trim, the walls' again but darker (Plate: the floors), or a
/// plain colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Finish {
    Wall,
    Trim,
    Plate,
    Dark,
    Hazard,
}

/// What a face stops: nothing (a rail, a tread), nothing itself but for an unseen face a little behind it (a riser,
/// `Rooms::floor`), people alone (as a level's blockers do, `Arena::place_with_blocker`), or all that meets
/// collision: people, shots, grenades, the camera.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stops {
    Nothing,
    Behind,
    People,
    All,
}

/// How a face is made: its finish, its room, how many times a metre its picture repeats, whether it is
/// drawn, and from both sides, and what it stops.
#[derive(Clone, Copy, Debug)]
struct Look {
    finish: Finish,
    room: Room,
    scale: f32,
    drawn: bool,
    both: bool,
    stops: Stops,
}

impl Look {
    /// Drawn from its front and solid, its picture twice a metre.
    fn new(finish: Finish, room: Room) -> Look {
        Look { finish, room, scale: 0.5, drawn: true, both: false, stops: Stops::All }
    }

    /// The big surfaces' picture, larger: 0.35 times a metre.
    fn large(self) -> Look {
        Look { scale: 0.35, ..self }
    }

    /// Drawn from both sides: a thin sheet between two places people can be in. Every other face is drawn from its
    /// front alone, as the levels' walls are: a quick turn takes the follow camera into a wall for some frames
    /// (its distance eases, bf_play's play_camera.rs), and from there it is seen through.
    fn sheet(self) -> Look {
        Look { both: true, ..self }
    }

    /// Drawn only: something else stands for it in the collision.
    fn drawn(self) -> Look {
        Look { stops: Stops::Nothing, ..self }
    }

    /// Drawn only, with an unseen face a little behind it in the collision.
    fn backed(self) -> Look {
        Look { stops: Stops::Behind, ..self }
    }

    /// Never drawn: what is met close by a drawn shape that would catch a body, in its place.
    fn unseen(room: Room) -> Look {
        Look { finish: Finish::Dark, room, scale: 0.0, drawn: false, both: false, stops: Stops::All }
    }

    /// Never drawn and met by people alone: what holds them where nothing drawn would, or not well.
    fn people(room: Room) -> Look {
        Look { stops: Stops::People, ..Look::unseen(room) }
    }
}

/// One flat face of ours: its corners (wound to face `normal`), its finish and room, the picture's
/// repeats a metre, whether it's drawn, and from both sides, and what it stops.
#[derive(Clone, Debug)]
pub struct Face {
    pub points: Vec<Vec3>,
    pub normal: Vec3,
    pub finish: Finish,
    pub room: Room,
    pub scale: f32,
    pub drawn: bool,
    pub both: bool,
    pub stops: Stops,
}

impl Face {
    /// Where point `p` of the face is on its picture: laid flat on the plane the face lies nearest to
    /// (v down, as the game's pictures are).
    pub fn uv(&self, p: Vec3) -> Vec2 {
        let n = self.normal.abs();
        let (u, v) = if n.x >= n.y && n.x >= n.z { (p.z, p.y) } else if n.y >= n.z { (p.x, p.z) } else { (p.x, p.y) };
        Vec2::new(u, -v) * self.scale
    }
}

/// A room's outline at one place along the ship (`z`): its wall on one side from the floor up, each point
/// (half width, height); the other side mirrors it. The first is the floor's height, the last the
/// ceiling's.
#[derive(Clone, Debug)]
struct Station {
    z: f32,
    wall: Vec<Vec2>,
}

impl Station {
    /// Corner `i` of the wall on `side` (1 the right, -1 the left).
    fn corner(&self, side: f32, i: usize) -> Vec3 {
        Vec3::new(side * self.wall[i].x, self.wall[i].y, self.z)
    }

    /// The floor's and the ceiling's height, and half their widths.
    fn floor(&self) -> Vec2 {
        self.wall[0]
    }

    fn ceiling(&self) -> Vec2 {
        self.wall[self.wall.len() - 1]
    }

    /// The point `x` across at the floor's (`up` false) or the ceiling's height.
    fn level(&self, x: f32, up: bool) -> Vec3 {
        Vec3::new(x, if up { self.ceiling().y } else { self.floor().y }, self.z)
    }

    /// Half the room's width at height `y`.
    fn half(&self, y: f32) -> f32 {
        let k = self.wall.windows(2).position(|w| y <= w[1].y).unwrap_or(self.wall.len() - 2);
        let (a, b) = (self.wall[k], self.wall[k + 1]);
        a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y).max(1e-6)).clamp(0.0, 1.0)
    }

    /// Where an upright wall beside the room's own holds people (`Rooms::hold_along`): how far out, the least the wall leaves
    /// from the floor to HEADROOM over it, and up to what height: to where the wall comes further in than that, or to the
    /// ceiling.
    fn upright(&self) -> (f32, f32) {
        let head = self.floor().y + HEADROOM;
        // (the wall is straight between its corners: it comes in the farthest at one, or at the head's height; under a raised
        // floor several lie at the floor's height, the last of them the wall's foot)
        let x = self.wall.windows(2).filter(|w| w[0].y < head && w[1].y > w[0].y).map(|w| w[0].x).fold(self.half(head), f32::min);
        let over = self.wall.windows(2).filter(|w| w[1].y > head).find(|w| w[1].x < x);
        (x, over.map_or(self.ceiling().y, |w| (w[0].y + (w[1].y - w[0].y) * ((w[0].x - x) / (w[0].x - w[1].x)).clamp(0.0, 1.0)).max(head)))
    }
}

/// A room as its outlines along the ship, in order, each wall between two of them flat.
struct Loft(Vec<Station>);

/// The main deck's floor at `z`: raised over the legs' wells.
fn main_floor(z: f32) -> f32 {
    if z.abs() < WELL { OVER_WELL } else { MAIN_DECK }
}

/// The upper deck's ceiling at `z` (`UPPER_CEILING`).
fn upper_ceiling(z: f32) -> f32 {
    let t = &UPPER_CEILING;
    let k = t.windows(2).position(|w| z <= w[1].0).unwrap_or(t.len() - 2);
    let (a, b) = (t[k], t[k + 1]);
    a.1 + (b.1 - a.1) * ((z - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

/// The face between corners `a` and `b` of one outline and `c` and `d` of the next, as it is drawn: two
/// triangles, split from its first corner to its third (`fan`). The shares of the four corners in the
/// point `s` along and `t` up it.
fn shares(s: f32, t: f32) -> [f32; 4] {
    if t <= s { [1.0 - s, s - t, t, 0.0] } else { [1.0 - t, 0.0, s, t - s] }
}

impl Loft {
    /// A room of the main deck: at each of `stations`, the walls 0.3 m inside the hull's outer skin (the
    /// least within half a metre along) and 0.1 m inside a leg's well, at most `widest` each side; close
    /// heights near the floor, where the hull bulges, then even ones to the ceiling (MAIN_CEILING or
    /// `ceiling`, or 0.3 m under where the hull is still `under` m wide each side).
    fn main(skin: &Skin, stations: &[f32], ceiling: f32, under: f32, widest: f32) -> Loft {
        let outline = |&z: &f32| {
            let top = (skin.top(z, under, 0.5, 5.0) - 0.3).min(ceiling);
            let heights = [0.0, 0.28, 0.5, 0.8].map(|h| MAIN_DECK + h).into_iter()
                .chain((0..4).map(|k| MAIN_DECK + 1.7 + (top - MAIN_DECK - 1.7) * k as f32 / 3.0));
            let wall = heights.map(|y| y.max(main_floor(z))).map(|y| {
                Vec2::new((skin.far(y, z, 0.5) - 0.3).min(skin.near(y, z, 0.1) - 0.1).min(widest).max(0.2), y)
            }).collect();
            Station { z, wall }
        };
        Loft(stations.iter().map(outline).collect()).inside(skin)
    }

    /// The upper deck: the walls 0.12 m inside the hull's outer skin (the least within 0.3 m along), 0.9 to
    /// 3.9 m from the middle, at six even heights up to its own ceiling.
    fn upper(skin: &Skin, stations: &[f32]) -> Loft {
        let outline = |&z: &f32| Station { z, wall: (0..6).map(|k| {
            let y = UPPER_DECK + (upper_ceiling(z) - UPPER_DECK) * k as f32 / 5.0;
            Vec2::new((skin.far(y, z, 0.3) - 0.12).clamp(0.9, 3.9), y)
        }).collect() };
        Loft(stations.iter().map(outline).collect()).inside(skin)
    }

    /// The room with its walls drawn in wherever one comes nearer the hull's skin than CLEAR between its
    /// stations (the hull steps in where a station doesn't stand: behind the cockpit's roof, at the back
    /// end of the legs' wells): the four corners of a face too far out come in by their share of it, a
    /// few times over.
    fn inside(mut self, skin: &Skin) -> Loft {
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
    fn pairs(&self) -> impl Iterator<Item = (&Station, &Station)> {
        self.0.windows(2).map(|w| (&w[0], &w[1]))
    }

    /// The outline at `z`, on the walls as they are drawn (between two stations, in proportion).
    fn at(&self, z: f32) -> Station {
        let up = self.0[0].z < self.0[1].z;
        let k = self.0.windows(2).position(|w| if up { z <= w[1].z } else { z >= w[1].z }).unwrap_or(self.0.len() - 2);
        let (a, b) = (&self.0[k], &self.0[k + 1]);
        let share = ((z - a.z) / (b.z - a.z)).clamp(0.0, 1.0);
        Station { z, wall: a.wall.iter().zip(&b.wall).map(|(p, q)| p.lerp(*q, share)).collect() }
    }
}

/// The rooms: their faces, and the convex cells of the space they take up.
pub struct Rooms {
    pub faces: Vec<Face>,
    pub cells: Vec<Cell>,
}

impl Rooms {
    /// The rooms inside a hull of this skin.
    pub fn of(skin: &Skin) -> Rooms {
        let mut r = Rooms { faces: vec![], cells: vec![] };
        let gallery = Loft::main(skin, &GALLERY, MAIN_CEILING, 2.0, 4.9);
        let gunner = Loft::main(skin, &GUNNER, 7.0, 1.5, 3.6);
        let back = Loft::main(skin, &BACK, MAIN_CEILING, 0.5, 4.9);
        let upper = Loft::upper(skin, &UPPER);
        r.galleries(&gallery);
        r.round_the_hold();
        r.gunners_room(&gallery, &gunner);
        r.back_room(&back);
        r.stairs(&gallery, &back, &upper);
        r.walkway(&gallery, &back);
        r.upper_deck(&upper);
        r.cockpit_front(skin, &upper);
        r
    }

    /// Adds a face with these corners, wound so that it faces `toward` (a direction it leans to), its
    /// first corner kept first so it is split the same way whichever way it faces. One with no area (a wall
    /// under a raised floor) is left out.
    fn face(&mut self, points: &[Vec3], toward: Vec3, look: Look) {
        let mut points = points.to_vec();
        let mut a = area(&points);
        if a.length() < 1e-5 {
            return;
        }
        if a.dot(toward) < 0.0 {
            points[1..].reverse();
            a = -a;
        }
        self.faces.push(Face { points, normal: a.normalize(), finish: look.finish, room: look.room, scale: look.scale, drawn: look.drawn, both: look.both, stops: look.stops });
    }

    /// Adds an upright wall that holds people alone, from `a` to `b` on a floor up to height `top`. What is to keep them from
    /// somewhere has to be upright, and higher than they jump: a fall isn't swept, and a body meets a face from the side of it
    /// its feet are on (`crate::arena`), so whoever jumped over a low wall, or out over the foot of one that leans out,
    /// would come down behind it.
    fn hold(&mut self, a: Vec3, b: Vec3, top: f32, room: Room) {
        self.face(&[a, b, b.with_y(top), a.with_y(top)], (b - a).cross(Vec3::Y), Look::people(room));
    }

    /// Adds the upright walls that hold people along the wall of a main deck room on `side`, between lengths `from` and `to`:
    /// at the least it leaves them there (`Station::upright`), and round its ribs (`ribs`, their z), their sides led out by a
    /// rib's depth so that one walking along the wall goes past and doesn't catch. The drawn walls alone wouldn't do: the
    /// hull bulges, so they lean out from their feet, over the legs' wells by 1.9 m.
    fn hold_along(&mut self, loft: &Loft, side: f32, (from, to): (f32, f32), ribs: &[f32]) {
        let (depth, half) = (RIB.0, RIB.1 / 2.0);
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
            self.face(&[a, b, b.with_y(b_top), a.with_y(a_top)], Vec3::X * -side, Look::people(Room::Main));
        }
    }

    /// Adds the six faces of the box from `a` to `b`, facing out.
    fn slab(&mut self, a: Vec3, b: Vec3, look: Look) {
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

    /// Adds a room's two walls: the strip at `trim` (counted from the floor) in the trim's picture.
    fn walls(&mut self, loft: &Loft, room: Room, trim: usize) {
        for (a, b) in loft.pairs() {
            for side in [1.0, -1.0] {
                for i in 0..a.wall.len() - 1 {
                    let finish = if i == trim { Finish::Trim } else { Finish::Wall };
                    self.face(&[a.corner(side, i), b.corner(side, i), b.corner(side, i + 1), a.corner(side, i + 1)], Vec3::X * -side, Look::new(finish, room).large());
                }
            }
        }
    }

    /// Adds a strip of a room's floor or ceiling (`up`) on `side` between two stations, from `from` to `to`
    /// m from the middle (None: to the wall).
    fn strip(&mut self, a: &Station, b: &Station, side: f32, (from, to): (f32, Option<f32>), up: bool, look: Look) {
        let edge = |s: &Station| to.unwrap_or(if up { s.ceiling().x } else { s.floor().x });
        self.face(&[a.level(side * from, up), a.level(side * edge(a), up), b.level(side * edge(b), up), b.level(side * from, up)],
                  if up { Vec3::NEG_Y } else { Vec3::Y }, look);
    }

    /// Adds a main deck room's floor on `side` between two stations, from `from` m from the middle to the wall.
    /// Between the two stations, 0.1 m apart, where it goes up onto the legs' wells, what is drawn is a riser as
    /// deep, on which nothing would hold a body: it isn't level, and the deck ends at its foot. What holds one there is
    /// the upper floor out to that foot, an upright wall under it, that much set back (OVERHANG), and the lower
    /// floor in to that wall.
    fn floor(&mut self, a: &Station, b: &Station, side: f32, from: f32, look: Look) {
        let (low, high) = if a.floor().y < b.floor().y { (a, b) } else { (b, a) };
        let (down, up) = (low.floor().y, high.floor().y);
        let unseen = Look::unseen(look.room);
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
    fn end(&mut self, s: &Station, toward: Vec3, room: Room) {
        for i in 0..s.wall.len() - 1 {
            self.face(&[s.corner(-1.0, i), s.corner(1.0, i), s.corner(1.0, i + 1), s.corner(-1.0, i + 1)], toward, Look::new(Finish::Wall, room).large());
        }
    }

    /// Adds the cell of a room's space on `side` between two stations, from `from` m from the middle to the
    /// wall.
    fn cell(&mut self, a: &Station, b: &Station, side: f32, from: f32) {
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
    /// by sides that lean out by its depth, so that one walking along the wall is led past it and doesn't catch.
    fn rib(&mut self, loft: &Loft, z: f32, (depth, width, beam): (f32, f32, f32), room: Room, beams: &[(f32, f32)]) {
        let dark = Look::new(Finish::Dark, room);
        let people = Look::people(room);
        let (a, b) = (loft.at(z - width / 2.0), loft.at(z + width / 2.0));
        let (before, after) = (loft.at(z - width / 2.0 - depth), loft.at(z + width / 2.0 + depth));
        let inner = |s: &Station, side: f32, i: usize| s.corner(side, i) - Vec3::X * side * depth;
        for side in [1.0, -1.0] {
            for i in 0..a.wall.len() - 1 {
                let into = Vec3::X * -side;
                for (s, out) in [(&a, Vec3::NEG_Z), (&b, Vec3::Z)] {
                    self.face(&[s.corner(side, i), inner(s, side, i), inner(s, side, i + 1), s.corner(side, i + 1)], out, dark);
                }
                let front = [inner(&a, side, i), inner(&b, side, i), inner(&b, side, i + 1), inner(&a, side, i + 1)];
                self.face(&front, into, dark);
                self.face(&[before.corner(side, i), inner(&a, side, i), inner(&a, side, i + 1), before.corner(side, i + 1)], into, people);
                self.face(&[inner(&b, side, i), after.corner(side, i), after.corner(side, i + 1), inner(&b, side, i + 1)], into, people);
            }
        }
        for &(side, from) in beams {
            let edge = |s: &Station| side * s.ceiling().x;
            let down = |s: &Station, x: f32| s.level(x, true) - Vec3::Y * beam;
            let x = side * from;
            for (s, out) in [(&a, Vec3::NEG_Z), (&b, Vec3::Z)] {
                self.face(&[s.level(x, true), s.level(edge(s), true), down(s, edge(s)), down(s, x)], out, dark);
            }
            let under = [down(&a, x), down(&a, edge(&a)), down(&b, edge(&b)), down(&b, x)];
            self.face(&under, Vec3::NEG_Y, dark);
            self.face(&[before.level(x, true), before.level(edge(&before), true), down(&a, edge(&a)), down(&a, x)], Vec3::NEG_Y, people);
            self.face(&[down(&b, x), down(&b, edge(&b)), after.level(edge(&after), true), after.level(x, true)], Vec3::NEG_Y, people);
        }
    }

    /// The galleries along both sides of the hold: walls, floors, ceilings (open over the stairs), ribs and
    /// the bars the guns' racks stand on.
    fn galleries(&mut self, loft: &Loft) {
        let (room, wall, plate) = (Room::Main, Look::new(Finish::Wall, Room::Main).large(), Look::new(Finish::Plate, Room::Main));
        self.walls(loft, room, 3);
        for (k, (a, b)) in loft.pairs().enumerate() {
            // (the first two stations are in front of the hold, where the two galleries meet)
            let from = if k == 0 { 0.0 } else { HOLD_WALL };
            for side in [1.0, -1.0] {
                self.floor(a, b, side, from, plate);
                self.cell(a, b, side, HOLD_WALL);
                if side > 0.0 && a.z >= STAIRS_HEAD - 0.01 && b.z <= OPENING.2 + 0.01 {
                    self.strip(a, b, side, (OPENING.1, None), true, wall);
                } else {
                    self.strip(a, b, side, (from, None), true, wall);
                }
            }
        }
        // (the passage in front of the hold, up to its front wall)
        let front = loft.at(HOLD_FRONT);
        self.cells.push(Cell::of_box(Vec3::new(-HOLD_WALL, MAIN_DECK - CELL_SLACK, loft.0[0].z), Vec3::new(HOLD_WALL, front.ceiling().y, HOLD_FRONT)));
        for z in GALLERY_RIBS {
            // (no beam across the stairs' opening)
            let from = if z > HOLD_FRONT { HOLD_WALL } else { 0.0 };
            let beams = [(-1.0, from), (1.0, from)];
            self.rib(loft, z, RIB, room, if z > STAIRS_HEAD && z < OPENING.2 { &beams[..1] } else { &beams });
        }
        // (the right one goes on under the stairs, `stairs`)
        self.hold_along(loft, -1.0, (GALLERY[0], GALLERY[GALLERY.len() - 1]), &GALLERY_RIBS);
        self.hold_along(loft, 1.0, (GALLERY[0], LEDGE_END), &GALLERY_RIBS);
        // two bars to a rack, two racks a side; people are kept off the guns, which reach in to 4.25, or one could come down
        // behind the bars in a jump
        for side in [1.0, -1.0] {
            for z in [-10.0, -7.5] {
                for y in [0.65, 1.25] {
                    self.slab(Vec3::new(side * 4.38, MAIN_DECK + y, z - 0.62), Vec3::new(side * 4.45, MAIN_DECK + y + 0.07, z + 0.62), Look::new(Finish::Hazard, room));
                }
                let round = [(4.5, -0.64), (4.22, -0.64), (4.22, 0.64), (4.5, 0.64)].map(|(x, dz)| Vec3::new(side * x, MAIN_DECK, z + dz));
                round.windows(2).for_each(|w| self.hold(w[0], w[1], OVER_JUMP, room));
            }
        }
    }

    /// The walls round the hold as the galleries and the back room see them, with the frame of the open
    /// door; the wall is 0.14 m thick at the sides, 0.13 m at the door.
    fn round_the_hold(&mut self) {
        let wall = Look::new(Finish::Wall, Room::Main).large();
        let trim = Look::new(Finish::Trim, Room::Main);
        let hazard = Look::new(Finish::Hazard, Room::Main);
        let (half, foot, top) = DOOR;
        for side in [1.0, -1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
            self.face(&[at(HOLD_WALL, MAIN_DECK, HOLD_FRONT), at(HOLD_WALL, MAIN_DECK, HOLD_BACK), at(HOLD_WALL, MAIN_CEILING, HOLD_BACK), at(HOLD_WALL, MAIN_CEILING, HOLD_FRONT)], Vec3::X * side, wall);
            self.face(&[at(half, foot, HOLD_BACK), at(HOLD_WALL, foot, HOLD_BACK), at(HOLD_WALL, top, HOLD_BACK), at(half, top, HOLD_BACK)], Vec3::Z, trim);
            self.face(&[at(half, foot, HOLD_END), at(half, foot, HOLD_BACK), at(half, top, HOLD_BACK), at(half, top, HOLD_END)], Vec3::X * -side, hazard);
        }
        self.face(&[Vec3::new(-HOLD_WALL, MAIN_DECK, HOLD_FRONT), Vec3::new(HOLD_WALL, MAIN_DECK, HOLD_FRONT), Vec3::new(HOLD_WALL, MAIN_CEILING, HOLD_FRONT), Vec3::new(-HOLD_WALL, MAIN_CEILING, HOLD_FRONT)], Vec3::NEG_Z, wall);
        self.face(&[Vec3::new(-HOLD_WALL, top, HOLD_BACK), Vec3::new(HOLD_WALL, top, HOLD_BACK), Vec3::new(HOLD_WALL, MAIN_CEILING, HOLD_BACK), Vec3::new(-HOLD_WALL, MAIN_CEILING, HOLD_BACK)], Vec3::Z, trim);
        self.face(&[Vec3::new(-half, top, HOLD_END), Vec3::new(half, top, HOLD_END), Vec3::new(half, top, HOLD_BACK), Vec3::new(-half, top, HOLD_BACK)], Vec3::NEG_Y, hazard);
        // (the sill: from the hold's floor, which ends at its end wall, up to the back room's, 5 cm higher)
        self.face(&[Vec3::new(-half, foot, HOLD_END - 0.05), Vec3::new(half, foot, HOLD_END - 0.05), Vec3::new(half, MAIN_DECK, HOLD_END + 0.02), Vec3::new(-half, MAIN_DECK, HOLD_END + 0.02)], Vec3::Y, Look::new(Finish::Plate, Room::Main));
        // (the way through the door, out of the end wall)
        self.cells.push(Cell::of_box(Vec3::new(-half, foot + 0.01, HOLD_END - 0.1), Vec3::new(half, top, HOLD_BACK + 0.1)));
    }

    /// The gunner's room in the nose: narrower and lower than the galleries it opens from.
    fn gunners_room(&mut self, gallery: &Loft, loft: &Loft) {
        let (room, plate, wall) = (Room::Main, Look::new(Finish::Plate, Room::Main), Look::new(Finish::Wall, Room::Main).large());
        self.walls(loft, room, 3);
        for (a, b) in loft.pairs() {
            for side in [1.0, -1.0] {
                self.floor(a, b, side, 0.0, plate);
                self.strip(a, b, side, (0.0, None), true, wall);
                self.cell(a, b, side, 0.0);
            }
        }
        // the step in from the galleries' outline to the room's, round its opening
        let (outer, inner) = (&gallery.0[0], &loft.0[0]);
        for side in [1.0, -1.0] {
            for i in 0..outer.wall.len() - 1 {
                self.face(&[inner.corner(side, i), outer.corner(side, i), outer.corner(side, i + 1), inner.corner(side, i + 1)], Vec3::Z, wall);
            }
            let last = outer.wall.len() - 1;
            self.face(&[inner.level(0.0, true), inner.corner(side, last), outer.corner(side, last), outer.level(0.0, true)], Vec3::Z, wall);
        }
        self.rib(loft, GUNNER_RIB, RIB, room, &[(1.0, 0.0), (-1.0, 0.0)]);
        for side in [1.0, -1.0] {
            self.hold_along(loft, side, (GUNNER[GUNNER.len() - 1], GUNNER[0]), &[GUNNER_RIB]);
        }
        self.end(&loft.0[loft.0.len() - 1], Vec3::Z, room);
    }

    /// The back room behind the door: the raised floors' ends on both sides of the door, a level floor in
    /// front of it, the rear wall.
    fn back_room(&mut self, loft: &Loft) {
        let (room, plate, wall) = (Room::Main, Look::new(Finish::Plate, Room::Main), Look::new(Finish::Wall, Room::Main).large());
        self.walls(loft, room, 3);
        for (k, (a, b)) in loft.pairs().enumerate() {
            // (the first two pairs are beside the door, their floor over the well)
            let from = if k < 2 { HOLD_WALL } else { 0.0 };
            for side in [1.0, -1.0] {
                self.floor(a, b, side, from, plate);
                self.strip(a, b, side, (0.0, None), true, wall);
                self.cell(a, b, side, from);
            }
        }
        let level = loft.0[2].z;
        self.face(&[Vec3::new(-HOLD_WALL, MAIN_DECK, HOLD_END + 0.01), Vec3::new(HOLD_WALL, MAIN_DECK, HOLD_END + 0.01), Vec3::new(HOLD_WALL, MAIN_DECK, level), Vec3::new(-HOLD_WALL, MAIN_DECK, level)], Vec3::Y, plate);
        self.cells.push(Cell::of_box(Vec3::new(-HOLD_WALL, MAIN_DECK - CELL_SLACK, HOLD_BACK), Vec3::new(HOLD_WALL, MAIN_CEILING, level)));
        for side in [1.0, -1.0] {
            let x = side * HOLD_WALL;
            self.face(&[Vec3::new(x, MAIN_DECK, HOLD_BACK), Vec3::new(x, MAIN_DECK, level), Vec3::new(x, OVER_WELL, loft.0[1].z), Vec3::new(x, OVER_WELL, HOLD_BACK)], Vec3::X * -side, Look::new(Finish::Trim, room));
        }
        // (the left one's edge can be stepped off)
        let edge = |x: f32| [Vec3::new(x, OVER_WELL, HOLD_BACK), Vec3::new(x, OVER_WELL, level)];
        let (wall_side, room_side) = (edge(-HOLD_WALL), edge(OVERHANG - HOLD_WALL));
        self.face(&[wall_side[0], room_side[0], room_side[1], wall_side[1]], Vec3::Y, Look::unseen(room));
        self.rib(loft, BACK_RIB, RIB, room, &[(1.0, 0.0), (-1.0, 0.0)]);
        // (on the right as far as the stairs)
        self.hold_along(loft, -1.0, (BACK[0], BACK[BACK.len() - 1]), &[BACK_RIB]);
        self.hold_along(loft, 1.0, (STAIRS_FOOT, BACK[BACK.len() - 1]), &[BACK_RIB]);
        self.end(&loft.0[loft.0.len() - 1], Vec3::NEG_Z, room);
    }

    /// The stairs from the back room up to the upper deck, along the hold's right side: treads with a
    /// painted edge, stringers, a rail on each side, and the edges of the opening they come up through. A
    /// body walks on a slope through the middles of the treads (the treads themselves would take it up
    /// 0.27 m at a time) and is held by the rails, and on the right by an upright wall inside the hull's.
    fn stairs(&mut self, gallery: &Loft, back: &Loft, upper: &Loft) {
        let (room, plate, hazard, trim) = (Room::Main, Look::new(Finish::Plate, Room::Main).drawn(), Look::new(Finish::Hazard, Room::Main).drawn(), Look::new(Finish::Trim, Room::Main).drawn());
        let (left, right) = STAIRS;
        let (rise, run) = ((UPPER_DECK - MAIN_DECK) / TREADS as f32, (STAIRS_FOOT - STAIRS_HEAD) / TREADS as f32);
        // the height of the line through the treads' edges
        let line = |z: f32| MAIN_DECK + (STAIRS_FOOT - z) * rise / run;
        for k in 0..TREADS {
            let (front, back, y) = (STAIRS_FOOT - run * k as f32, STAIRS_FOOT - run * (k + 1) as f32, MAIN_DECK + rise * (k + 1) as f32);
            self.slab(Vec3::new(left, y - 0.07, front + 0.03), Vec3::new(right, y, back), plate);
            self.slab(Vec3::new(left, y - 0.075, front + 0.035), Vec3::new(right, y + 0.004, front - 0.05), hazard);
        }
        for (x, deep) in [(left + 0.03, 0.4), (right, 0.1)] {
            let at = |y: f32, z: f32| Vec3::new(x, y, z);
            self.face(&[at(MAIN_DECK, STAIRS_FOOT), at(MAIN_DECK + 0.3, STAIRS_FOOT), at(UPPER_DECK, STAIRS_HEAD), at(UPPER_DECK - deep, STAIRS_HEAD), at(MAIN_DECK, STAIRS_FOOT - 0.05 - deep * 0.9)], Vec3::X, trim.sheet());
        }
        for x in [left + 0.06, right - 0.1] {
            // (the rail: a flat bar on its edge with a cap, and six posts)
            let at = |dx: f32, over: f32, z: f32| Vec3::new(x + dx, line(z) + over, z);
            self.face(&[at(0.0, 0.98, STAIRS_FOOT), at(0.0, 1.04, STAIRS_FOOT), at(0.0, 1.04, STAIRS_HEAD), at(0.0, 0.98, STAIRS_HEAD)], Vec3::X, hazard.sheet());
            self.face(&[at(-0.03, 1.04, STAIRS_FOOT), at(0.03, 1.04, STAIRS_FOOT), at(0.03, 1.04, STAIRS_HEAD), at(-0.03, 1.04, STAIRS_HEAD)], Vec3::Y, hazard.sheet());
            for k in 0..6 {
                let z = STAIRS_FOOT - 0.1 + (STAIRS_HEAD + 0.1 - (STAIRS_FOOT - 0.1)) * k as f32 / 5.0;
                self.slab(at(-0.025, 0.0, z - 0.025).with_y(line(z)), at(0.025, 0.0, z + 0.025).with_y(line(z) + 1.0), hazard);
            }
        }
        let (rail, right_rail) = (left + 0.06, right - 0.1);
        self.face(&[(0.0, STAIRS_FOOT), (1.04, STAIRS_FOOT), (1.04, STAIRS_HEAD), (0.0, STAIRS_HEAD)].map(|(over, z)| Vec3::new(rail, line(z) + over, z)), Vec3::X, Look::people(room));
        // (the hull's wall leans in over the stairs, and a body going up along it would have its head raised into it at every
        // step, which holds it (`Arena::clear`): what holds it on the right stands upright instead, by the rail, or
        // where the wall over the stairs or an upper rib comes nearer than that, from the slope to over the head; and on from
        // there to where the wall comes nearer still or to the ceiling, as whoever jumps down the stairs is high over them)
        let wall = |z: f32| {
            let (main, over) = (if z > GALLERY[GALLERY.len() - 1] { back.at(z) } else { gallery.at(z) }, upper.at(z));
            let rib = if UPPER_RIBS.iter().any(|r| (z - r).abs() < 0.4) { UPPER_RIB.0 } else { 0.0 };
            let half = |y: f32| if y >= UPPER_DECK { over.half(y) - rib } else { main.half(y) };
            let head = line(z) + HEADROOM;
            let x = (1..=8).map(|k| half(line(z) + HEADROOM * k as f32 / 8.0)).fold(right_rail, f32::min);
            let ceiling = if z <= OPENING.2 { over.ceiling().y } else { MAIN_CEILING };
            (x, (1..).map(|k| head + 0.1 * k as f32).take_while(|&y| y <= ceiling && half(y) >= x).last().unwrap_or(head))
        };
        for k in 0..TREADS {
            let [(a, a_top), (b, b_top)] = [k, k + 1].map(|k| STAIRS_FOOT - run * k as f32).map(|z| { let (x, top) = wall(z); (Vec3::new(x, line(z), z), top) });
            self.face(&[a, a.with_y(a_top), b.with_y(b_top), b], Vec3::NEG_X, Look::people(room));
        }
        // (and across from its foot to the hull's wall, and where the ledge under the stairs gets too low, so that nobody gets
        // in between the two or in under them)
        let at = Vec3::new;
        self.hold(at(wall(STAIRS_FOOT).0, MAIN_DECK, STAIRS_FOOT), at(back.at(STAIRS_FOOT).upright().0, MAIN_DECK, STAIRS_FOOT), OVER_JUMP, room);
        self.hold(at(HOLD_WALL, OVER_WELL, LEDGE_END), at(gallery.at(LEDGE_END).upright().0, OVER_WELL, LEDGE_END), line(LEDGE_END), room);
        // the slope: half a tread up at the foot, level with the deck half a tread before the head; as wide as the
        // opening, so nothing falls past the rails beside it
        let (near, far, back) = OPENING;
        let top = STAIRS_HEAD + run / 2.0;
        self.face(&[Vec3::new(near, MAIN_DECK + rise / 2.0, STAIRS_FOOT), Vec3::new(far, MAIN_DECK + rise / 2.0, STAIRS_FOOT), Vec3::new(far, UPPER_DECK, top), Vec3::new(near, UPPER_DECK, top)], Vec3::Y, Look::unseen(room));
        self.face(&[Vec3::new(near, UPPER_DECK, top), Vec3::new(far, UPPER_DECK, top), Vec3::new(far, UPPER_DECK, STAIRS_HEAD), Vec3::new(near, UPPER_DECK, STAIRS_HEAD)], Vec3::Y, Look::unseen(room));
        // the opening's edges
        let (lo, hi) = (MAIN_CEILING, UPPER_DECK);
        let edge = Look::new(Finish::Trim, room);
        let rim = |x: f32| [Vec3::new(x, lo, STAIRS_HEAD), Vec3::new(x, lo, back), Vec3::new(x, hi, back), Vec3::new(x, hi, STAIRS_HEAD)];
        self.face(&rim(near), Vec3::X, edge);
        self.face(&rim(far), Vec3::NEG_X, edge);
        let across = |y0: f32, z0: f32, z1: f32| [Vec3::new(near, y0, z0), Vec3::new(far, y0, z0), Vec3::new(far, hi, z1), Vec3::new(near, hi, z1)];
        self.face(&across(lo, STAIRS_HEAD, STAIRS_HEAD), Vec3::Z, edge);
        self.face(&across(lo, back, back), Vec3::NEG_Z, edge);
        self.cells.push(Cell::of_box(Vec3::new(near, lo - 0.05, STAIRS_HEAD), Vec3::new(far, hi + 0.05, back)));
        // the railings round the opening on the upper deck are props of the game's (`super::props`), which have no
        // collision of their own: a metre of wall where they stand
        let (beside, behind) = RAILINGS;
        self.hold(at(beside, hi, STAIRS_HEAD), at(beside, hi, behind), hi + 1.0, room);
        self.hold(at(beside, hi, behind), at(far + 0.1, hi, behind), hi + 1.0, room);
        // (the ends of the stairs' left rail, a cross piece each, the upper one over to the railing and the lower one as high as a
        // jump: on the very plane of a wall as thin as that a body meets neither of its faces (OVERHANG), and would get in at its
        // end)
        self.hold(at(rail - 0.1, MAIN_DECK, STAIRS_FOOT), at(rail + 0.1, MAIN_DECK, STAIRS_FOOT), OVER_JUMP, room);
        self.hold(at(beside, hi, STAIRS_HEAD), at(rail + 0.1, hi, STAIRS_HEAD), hi + 1.0, room);
    }

    /// The left gallery's steps up over the leg's well and down again, five a side with a painted edge; a
    /// body walks on a slope through their middles, as on the stairs. Between them and the hull's wall it can't get down:
    /// at the back there is less room than a body takes, and in front it would be shut in by the steps and the stores.
    fn walkway(&mut self, gallery: &Loft, back: &Loft) {
        let (room, plate, hazard) = (Room::Main, Look::new(Finish::Plate, Room::Main).drawn(), Look::new(Finish::Hazard, Room::Main).drawn());
        let ((left, right), (run, rise)) = (STEPS, STEP);
        let foot = STEPS_TOP + run * STEP_COUNT as f32;
        for way in [1.0, -1.0] {
            for k in 0..STEP_COUNT {
                let (z, y) = (STEPS_TOP + run * (STEP_COUNT - 1 - k) as f32, MAIN_DECK + rise * (k + 1) as f32);
                self.slab(Vec3::new(left, MAIN_DECK, way * z), Vec3::new(right, y, way * (z + run)), plate);
                self.slab(Vec3::new(left, y - 0.06, way * (z + run - 0.04)), Vec3::new(right, y + 0.004, way * (z + run + 0.005)), hazard);
            }
            self.slab(Vec3::new(left, OVER_WELL + 0.001, way * (STEPS_TOP - 0.1)), Vec3::new(right, OVER_WELL + 0.004, way * STEPS_TOP), hazard);
            self.slab(Vec3::new(left + 0.02, OVER_WELL, way * 3.4 - 0.03), Vec3::new(left + 0.08, OVER_WELL + 1.0, way * 3.4 + 0.03), Look::new(Finish::Hazard, room));
            // (from the deck itself, half a step before the first: they are steep, and whoever jumped at them fast on a slow
            // machine came down more than a step under a slope that began half a step up)
            let slope = |x: f32| [Vec3::new(x, MAIN_DECK, way * (foot + run / 2.0)), Vec3::new(x, OVER_WELL, way * (STEPS_TOP + run / 2.0)), Vec3::new(x, OVER_WELL, way * (STEPS_TOP - 0.15))];
            // (on the right it ends over the wall the raised floor ends at beside the door)
            let (l, r) = (slope(left), slope(OVERHANG - HOLD_WALL));
            for k in 0..2 {
                self.face(&[l[k], r[k], r[k + 1], l[k + 1]], Vec3::Y, Look::unseen(room));
            }
            // (their two sides, which hold a body beside them where they are higher than its step)
            for (side, toward) in [(slope(left + OVERHANG), Vec3::NEG_X), (slope(-HOLD_WALL), Vec3::X)] {
                self.face(&[side[0], side[1], side[2], side[2].with_y(MAIN_DECK)], toward, Look::unseen(room));
            }
            // (along them, at the back as far as the tall console, `super::props`, which stands level with the stairs' foot, and
            // across to the hull at both ends, from a little inside that line: OVERHANG)
            let (loft, end) = if way > 0.0 { (back, STAIRS_FOOT) } else { (gallery, foot) };
            let at = |x: f32, z: f32| Vec3::new(x, MAIN_DECK, way * z);
            self.hold(at(left, STEPS_TOP), at(left, end), OVER_JUMP, room);
            for z in [STEPS_TOP, end] {
                self.hold(at(left + OVERHANG, z), at(-loft.at(way * z).upright().0, z), OVER_JUMP, room);
            }
        }
    }

    /// The upper deck: walls, ceiling, the floor open over the stairs, ribs, the rear wall, and the wall
    /// between the crew room and the cockpit with its doorway.
    fn upper_deck(&mut self, loft: &Loft) {
        let (room, plate, wall, hazard) = (Room::Upper, Look::new(Finish::Plate, Room::Upper), Look::new(Finish::Wall, Room::Upper).large(), Look::new(Finish::Hazard, Room::Upper));
        self.walls(loft, room, 2);
        for (a, b) in loft.pairs() {
            for side in [1.0, -1.0] {
                self.strip(a, b, side, (0.0, None), true, wall);
                self.cell(a, b, side, 0.0);
                if side > 0.0 && a.z >= STAIRS_HEAD - 0.01 && b.z <= OPENING.2 + 0.01 {
                    self.strip(a, b, side, (0.0, Some(OPENING.0)), false, plate);
                    self.strip(a, b, side, (OPENING.1, None), false, plate);
                } else {
                    self.strip(a, b, side, (0.0, None), false, plate);
                }
            }
        }
        for z in UPPER_RIBS {
            self.rib(loft, z, UPPER_RIB, room, &[(1.0, 0.0), (-1.0, 0.0)]);
        }
        self.end(&loft.0[loft.0.len() - 1], Vec3::NEG_Z, room);
        // the wall with the doorway: each strip of its outline from the door's side out below the lintel, from the
        // middle out above it, the strip the lintel's height falls in cut there
        let s = loft.at(BULKHEAD);
        let (half, lintel) = (DOORWAY.0, UPPER_DECK + DOORWAY.1);
        let mut heights: Vec<f32> = s.wall.iter().map(|p| p.y).chain([lintel]).collect();
        heights.sort_by(f32::total_cmp);
        for w in heights.windows(2).filter(|w| w[1] - w[0] > 1e-4) {
            let from = if w[1] <= lintel + 1e-4 { half } else { 0.0 };
            for side in [1.0, -1.0] {
                let at = |x: f32, y: f32| Vec3::new(side * x, y, BULKHEAD);
                self.face(&[at(from, w[0]), at(s.half(w[0]), w[0]), at(s.half(w[1]), w[1]), at(from, w[1])], Vec3::Z, wall.sheet());
            }
        }
        let (thick, wide) = (0.12, 0.14);
        for side in [1.0, -1.0] {
            self.slab(Vec3::new(side * half, UPPER_DECK, BULKHEAD - thick), Vec3::new(side * (half + wide), lintel, BULKHEAD + thick), hazard);
        }
        self.slab(Vec3::new(-half - wide, lintel, BULKHEAD - thick), Vec3::new(half + wide, lintel + wide, BULKHEAD + thick), hazard);
    }

    /// The front of the cockpit: the base the pilot's consoles stand against, the shelf over it and the dash
    /// from there to the foot of the windscreen, in four strips, each as wide as the hull where it ends.
    fn cockpit_front(&mut self, skin: &Skin, loft: &Loft) {
        let room = Room::Upper;
        let s = &loft.0[0];
        // (the base's top, the shelf's front and the dash's strips: height, z, half width)
        let base = (UPPER_DECK + 0.6, s.z + 0.03, s.half(UPPER_DECK + 0.6));
        let edge = |y: f32, z: f32| (y, z, (skin.near(y, z, 0.05) - CLEAR).max(0.2));
        let shelf = edge(UPPER_DECK + 0.72, s.z - 0.35);
        let dash = |k: usize| edge(shelf.0 + (DASH_END - shelf.0) * k as f32 / 4.0, shelf.1 - 1.9 * k as f32 / 4.0);
        let mut heights: Vec<f32> = s.wall.iter().map(|p| p.y).filter(|&y| y < base.0).chain([base.0]).collect();
        heights.sort_by(f32::total_cmp);
        for w in heights.windows(2) {
            let at = |side: f32, y: f32| Vec3::new(side * s.half(y), y, base.1);
            self.face(&[at(-1.0, w[0]), at(1.0, w[0]), at(1.0, w[1]), at(-1.0, w[1])], Vec3::Z, Look::new(Finish::Wall, room));
        }
        for (a, b, finish) in std::iter::once((base, shelf, Finish::Trim)).chain((0..4).map(|k| (dash(k), dash(k + 1), Finish::Dark))) {
            let at = |side: f32, e: (f32, f32, f32)| Vec3::new(side * e.2, e.0, e.1);
            self.face(&[at(-1.0, a), at(1.0, a), at(1.0, b), at(-1.0, b)], Vec3::Y, Look::new(finish, room));
        }
    }

    /// The triangles of the faces that stop `what` (All or People), each with its twin facing the other way, as
    /// the game's collision surfaces have theirs (`crate::arena`'s notes): met from both sides.
    pub fn solid(&self, what: Stops) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        self.faces.iter().filter(move |f| f.stops == what).flat_map(|f| fan(&f.points).flat_map(|t| [t, [t[0], t[2], t[1]]]).collect::<Vec<_>>())
    }
}
