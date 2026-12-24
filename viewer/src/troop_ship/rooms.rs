//! The troop ship's rooms (#983, `super`): their walls, floors, ceilings, ribs, stairs and steps as flat
//! faces, what of them holds a body, and the space they take up (where the game's own hull faces are cut
//! away). All of it is Reloaded's own: the game's ship has the hold at the ramp and nothing else inside.
//! The measures are the design's (#983's, approved by the product owner), and the walls and ceilings
//! that follow the hull take its shape from the player's own mesh (`Skin`).
//!
//! The ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use crate::ship_rooms::clip::Cell;
use crate::ship_rooms::skin::Skin;
use crate::ship_rooms::walls::{Loft, Look, Station, Walls, CELL_SLACK, CLEAR, HEADROOM, OUT_OF_REACH, OVERHANG};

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
/// How far from the middle (m) the walls round the hold are as the rooms beside it see them: the hold's own faces are at 1.78.
const HOLD_WALL: f32 = 1.92;
/// Where those walls end at the nose (z), over the ramp.
const HOLD_FRONT: f32 = -13.67;
/// Where they end at the back room (z): its side of the wall with the door.
const HOLD_BACK: f32 = 2.9;
/// The hold's own end wall (the game's, with the door in it).
pub(super) const HOLD_END: f32 = 2.77;
/// The door as it stands open: half its width, its foot and its top (the door's own in the game's
/// picture of it).
pub(super) const DOOR: (f32, f32, f32) = (0.77, 3.85, 7.81);

/// The stations along the ship (z) where the outline of the galleries beside the hold is taken from the hull (`Loft::main`).
const GALLERY: [f32; 16] = [-14.2, -13.5, -12.0, -10.5, -9.0, -7.5, -6.0, -5.2, -4.2, -3.45, -3.35, -2.2, -1.2, 0.0, 1.8, 2.8];
/// The same for the gunner's room in the nose.
const GUNNER: [f32; 5] = [-14.2, -15.5, -17.0, -18.5, -19.8];
/// The same for the back room.
const BACK: [f32; 7] = [2.8, 3.4, 3.5, 4.2, 5.5, 6.8, 6.9];
/// The same for the upper deck (`Loft::upper`).
const UPPER: [f32; 18] = [-12.05, -11.4, -10.4, -9.2, -8.0, -7.0, -6.1, -5.2, -4.0, -3.0, -2.2, -1.0, 0.5, 1.8, 3.4, 4.7, 6.0, 6.9];
/// The upper deck's ceiling (z, height): under the hull's roof, which is lowest over the middle of the crew room
/// (11.15, 5 cm over it) and comes down to the windscreen (`super::tests` checks it against the player's own hull).
const UPPER_CEILING: [(f32, f32); 6] = [(-12.05, 10.55), (-11.0, 10.93), (-10.0, 11.2), (-8.5, 11.4), (-4.2, 11.4), (-3.2, 11.1)];
/// The main deck's ribs (m): how deep into a room they stand at its walls, how wide they are along the ship and how deep their
/// beams come down from the ceiling.
const RIB: (f32, f32, f32) = (0.2, 0.22, 0.2);
/// The same of the upper deck's, whose beams stay over Tex's head.
const UPPER_RIB: (f32, f32, f32) = (0.12, 0.18, 0.06);
/// Where the galleries' ribs are (z).
const GALLERY_RIBS: [f32; 6] = [-13.4, -10.5, -7.5, -4.7, -1.7, 1.6];
/// Where the gunner's room has its one (z).
const GUNNER_RIB: f32 = -17.0;
/// Where the back room has its one (z).
const BACK_RIB: f32 = 5.4;
/// Where the upper deck's are (z).
const UPPER_RIBS: [f32; 4] = [-9.8, -4.0, -1.0, 2.0];

/// The left and the right side of the stairs to the upper deck (x).
const STAIRS: (f32, f32) = (1.97, 3.65);
/// Their foot on the main deck (z).
const STAIRS_FOOT: f32 = 5.7;
/// Their head on the upper deck (z).
const STAIRS_HEAD: f32 = -2.2;
/// How many treads they have.
const TREADS: usize = 19;
/// The opening over the stairs in the upper deck's floor: its two sides and its back edge (its front edge
/// is the stairs' head).
const OPENING: (f32, f32, f32) = (HOLD_WALL, 3.8, 1.8);
/// Where the railings round it stand on the upper deck: the one beside it (x) and the one behind it (z).
pub(super) const RAILINGS: (f32, f32) = (1.82, 1.86);
/// The two sides (x) of the steps up to the left walkway, over the leg's well, and down again.
const STEPS: (f32, f32) = (-3.5, -1.93);
/// How many there are on each side of the well.
const STEP_COUNT: usize = 5;
/// How deep and how high each is (m).
const STEP: (f32, f32) = (0.31, 0.28);
/// How far from the middle the last one ends (z, on either side of it).
const STEPS_TOP: f32 = 3.45;
/// Where the right gallery ends for people (z): the floor over the right leg's well goes on under the stairs, whose treads
/// come down to 2.3 m over it here, just over a head as high as Tex's.
const LEDGE_END: f32 = -0.4;
/// How high (y) a wall stands that nobody in the galleries or the back room gets over in a jump.
pub(super) const OVER_JUMP: f32 = MAIN_CEILING - OUT_OF_REACH;
/// Where the wall between the crew room and the cockpit is (z).
const BULKHEAD: f32 = -7.0;
/// Its doorway (m): half its width, and its height, which has its lintel as high as the crew room's ceiling.
const DOORWAY: (f32, f32) = (0.65, 2.3);
/// How high the front end of the cockpit's dash is (m): the foot of the windscreen.
const DASH_END: f32 = 9.5;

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
}

/// What the rooms' faces are drawn with: the space whose lamps light one, and its finish.
pub type Paint = (Room, Finish);
/// The rooms (`Rooms::of`).
pub type Rooms = Walls<Paint>;

/// How a face of `room` is made that is drawn in `finish`: from its front, and solid.
fn look(finish: Finish, room: Room) -> Look<Paint> {
    Look::new((room, finish))
}

/// How the walls of `room` are, strip by strip from the floor up: the hold's own walls' picture, strip `trim` the hull's trim's.
fn walls_of(room: Room, trim: usize) -> impl Fn(usize) -> Look<Paint> {
    move |i| look(if i == trim { Finish::Trim } else { Finish::Wall }, room).large()
}

impl Rooms {
    /// The rooms inside a hull of this skin.
    pub fn of(skin: &Skin) -> Rooms {
        let mut r = Rooms::default();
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

    /// The galleries along both sides of the hold: walls, floors, ceilings (open over the stairs), ribs and
    /// the bars the guns' racks stand on.
    fn galleries(&mut self, loft: &Loft) {
        let (room, wall, plate) = (Room::Main, look(Finish::Wall, Room::Main).large(), look(Finish::Plate, Room::Main));
        self.walls(loft, walls_of(room, 3));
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
            self.rib(loft, z, RIB, look(Finish::Dark, room), if z > STAIRS_HEAD && z < OPENING.2 { &beams[..1] } else { &beams });
        }
        // (the right one goes on under the stairs, `stairs`)
        self.hold_along(loft, -1.0, (GALLERY[0], GALLERY[GALLERY.len() - 1]), &GALLERY_RIBS, (RIB.0, RIB.1));
        self.hold_along(loft, 1.0, (GALLERY[0], LEDGE_END), &GALLERY_RIBS, (RIB.0, RIB.1));
        // two bars to a rack, two racks a side; people are kept off the guns, which reach in to 4.25, or one could come down
        // behind the bars in a jump
        for side in [1.0, -1.0] {
            for z in [-10.0, -7.5] {
                for y in [0.65, 1.25] {
                    self.slab(Vec3::new(side * 4.38, MAIN_DECK + y, z - 0.62), Vec3::new(side * 4.45, MAIN_DECK + y + 0.07, z + 0.62), look(Finish::Hazard, room));
                }
                let round = [(4.5, -0.64), (4.22, -0.64), (4.22, 0.64), (4.5, 0.64)].map(|(x, dz)| Vec3::new(side * x, MAIN_DECK, z + dz));
                round.windows(2).for_each(|w| self.hold(w[0], w[1], OVER_JUMP));
            }
        }
    }

    /// The walls round the hold as the galleries and the back room see them, with the frame of the open
    /// door; the wall is 0.14 m thick at the sides, 0.13 m at the door.
    fn round_the_hold(&mut self) {
        let wall = look(Finish::Wall, Room::Main).large();
        let trim = look(Finish::Trim, Room::Main);
        let hazard = look(Finish::Hazard, Room::Main);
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
        self.face(&[Vec3::new(-half, foot, HOLD_END - 0.05), Vec3::new(half, foot, HOLD_END - 0.05), Vec3::new(half, MAIN_DECK, HOLD_END + 0.02), Vec3::new(-half, MAIN_DECK, HOLD_END + 0.02)], Vec3::Y, look(Finish::Plate, Room::Main));
        // (the way through the door, out of the end wall)
        self.cells.push(Cell::of_box(Vec3::new(-half, foot + 0.01, HOLD_END - 0.1), Vec3::new(half, top, HOLD_BACK + 0.1)));
    }

    /// The gunner's room in the nose: narrower and lower than the galleries it opens from.
    fn gunners_room(&mut self, gallery: &Loft, loft: &Loft) {
        let (room, plate, wall) = (Room::Main, look(Finish::Plate, Room::Main), look(Finish::Wall, Room::Main).large());
        self.walls(loft, walls_of(room, 3));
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
        self.rib(loft, GUNNER_RIB, RIB, look(Finish::Dark, room), &[(1.0, 0.0), (-1.0, 0.0)]);
        for side in [1.0, -1.0] {
            self.hold_along(loft, side, (GUNNER[GUNNER.len() - 1], GUNNER[0]), &[GUNNER_RIB], (RIB.0, RIB.1));
        }
        self.end(&loft.0[loft.0.len() - 1], Vec3::Z, wall);
    }

    /// The back room behind the door: the raised floors' ends on both sides of the door, a level floor in
    /// front of it, the rear wall.
    fn back_room(&mut self, loft: &Loft) {
        let (room, plate, wall) = (Room::Main, look(Finish::Plate, Room::Main), look(Finish::Wall, Room::Main).large());
        self.walls(loft, walls_of(room, 3));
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
            self.face(&[Vec3::new(x, MAIN_DECK, HOLD_BACK), Vec3::new(x, MAIN_DECK, level), Vec3::new(x, OVER_WELL, loft.0[1].z), Vec3::new(x, OVER_WELL, HOLD_BACK)], Vec3::X * -side, look(Finish::Trim, room));
        }
        // (the left one's edge can be stepped off)
        let edge = |x: f32| [Vec3::new(x, OVER_WELL, HOLD_BACK), Vec3::new(x, OVER_WELL, level)];
        let (wall_side, room_side) = (edge(-HOLD_WALL), edge(OVERHANG - HOLD_WALL));
        self.face(&[wall_side[0], room_side[0], room_side[1], wall_side[1]], Vec3::Y, Look::unseen());
        self.rib(loft, BACK_RIB, RIB, look(Finish::Dark, room), &[(1.0, 0.0), (-1.0, 0.0)]);
        // (on the right as far as the stairs)
        self.hold_along(loft, -1.0, (BACK[0], BACK[BACK.len() - 1]), &[BACK_RIB], (RIB.0, RIB.1));
        self.hold_along(loft, 1.0, (STAIRS_FOOT, BACK[BACK.len() - 1]), &[BACK_RIB], (RIB.0, RIB.1));
        self.end(&loft.0[loft.0.len() - 1], Vec3::NEG_Z, wall);
    }

    /// The stairs from the back room up to the upper deck, along the hold's right side: treads with a
    /// painted edge, stringers, a rail on each side, and the edges of the opening they come up through. A
    /// body walks on a slope through the middles of the treads (the treads themselves would take it up
    /// 0.27 m at a time) and is held by the rails, and on the right by an upright wall inside the hull's.
    fn stairs(&mut self, gallery: &Loft, back: &Loft, upper: &Loft) {
        let (room, plate, hazard, trim) = (Room::Main, look(Finish::Plate, Room::Main).hollow(), look(Finish::Hazard, Room::Main).hollow(), look(Finish::Trim, Room::Main).hollow());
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
        self.face(&[(0.0, STAIRS_FOOT), (1.04, STAIRS_FOOT), (1.04, STAIRS_HEAD), (0.0, STAIRS_HEAD)].map(|(over, z)| Vec3::new(rail, line(z) + over, z)), Vec3::X, Look::people());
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
            self.face(&[a, a.with_y(a_top), b.with_y(b_top), b], Vec3::NEG_X, Look::people());
        }
        // (and across from its foot to the hull's wall, and where the ledge under the stairs gets too low, so that nobody gets
        // in between the two or in under them)
        let at = Vec3::new;
        self.hold(at(wall(STAIRS_FOOT).0, MAIN_DECK, STAIRS_FOOT), at(back.at(STAIRS_FOOT).upright().0, MAIN_DECK, STAIRS_FOOT), OVER_JUMP);
        self.hold(at(HOLD_WALL, OVER_WELL, LEDGE_END), at(gallery.at(LEDGE_END).upright().0, OVER_WELL, LEDGE_END), line(LEDGE_END));
        // the slope: half a tread up at the foot, level with the deck half a tread before the head; as wide as the
        // opening, so nothing falls past the rails beside it
        let (near, far, back) = OPENING;
        let top = STAIRS_HEAD + run / 2.0;
        self.face(&[Vec3::new(near, MAIN_DECK + rise / 2.0, STAIRS_FOOT), Vec3::new(far, MAIN_DECK + rise / 2.0, STAIRS_FOOT), Vec3::new(far, UPPER_DECK, top), Vec3::new(near, UPPER_DECK, top)], Vec3::Y, Look::unseen());
        self.face(&[Vec3::new(near, UPPER_DECK, top), Vec3::new(far, UPPER_DECK, top), Vec3::new(far, UPPER_DECK, STAIRS_HEAD), Vec3::new(near, UPPER_DECK, STAIRS_HEAD)], Vec3::Y, Look::unseen());
        // the opening's edges
        let (lo, hi) = (MAIN_CEILING, UPPER_DECK);
        let edge = look(Finish::Trim, room);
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
        self.hold(at(beside, hi, STAIRS_HEAD), at(beside, hi, behind), hi + 1.0);
        self.hold(at(beside, hi, behind), at(far + 0.1, hi, behind), hi + 1.0);
        // (the ends of the stairs' left rail, a cross piece each, the upper one over to the railing and the lower one as high as a
        // jump: on the very plane of a wall as thin as that a body meets neither of its faces (OVERHANG), and would get in at its
        // end)
        self.hold(at(rail - 0.1, MAIN_DECK, STAIRS_FOOT), at(rail + 0.1, MAIN_DECK, STAIRS_FOOT), OVER_JUMP);
        self.hold(at(beside, hi, STAIRS_HEAD), at(rail + 0.1, hi, STAIRS_HEAD), hi + 1.0);
    }

    /// The left gallery's steps up over the leg's well and down again, five a side with a painted edge; a
    /// body walks on a slope through their middles, as on the stairs. Between them and the hull's wall it can't get down:
    /// at the back there is less room than a body takes, and in front it would be shut in by the steps and the stores.
    fn walkway(&mut self, gallery: &Loft, back: &Loft) {
        let (room, plate, hazard) = (Room::Main, look(Finish::Plate, Room::Main).hollow(), look(Finish::Hazard, Room::Main).hollow());
        let ((left, right), (run, rise)) = (STEPS, STEP);
        let foot = STEPS_TOP + run * STEP_COUNT as f32;
        for way in [1.0, -1.0] {
            for k in 0..STEP_COUNT {
                let (z, y) = (STEPS_TOP + run * (STEP_COUNT - 1 - k) as f32, MAIN_DECK + rise * (k + 1) as f32);
                self.slab(Vec3::new(left, MAIN_DECK, way * z), Vec3::new(right, y, way * (z + run)), plate);
                self.slab(Vec3::new(left, y - 0.06, way * (z + run - 0.04)), Vec3::new(right, y + 0.004, way * (z + run + 0.005)), hazard);
            }
            self.slab(Vec3::new(left, OVER_WELL + 0.001, way * (STEPS_TOP - 0.1)), Vec3::new(right, OVER_WELL + 0.004, way * STEPS_TOP), hazard);
            self.slab(Vec3::new(left + 0.02, OVER_WELL, way * 3.4 - 0.03), Vec3::new(left + 0.08, OVER_WELL + 1.0, way * 3.4 + 0.03), look(Finish::Hazard, room));
            // (from the deck itself, half a step before the first: they are steep, and whoever jumped at them fast on a slow
            // machine came down more than a step under a slope that began half a step up)
            let slope = |x: f32| [Vec3::new(x, MAIN_DECK, way * (foot + run / 2.0)), Vec3::new(x, OVER_WELL, way * (STEPS_TOP + run / 2.0)), Vec3::new(x, OVER_WELL, way * (STEPS_TOP - 0.15))];
            // (on the right it ends over the wall the raised floor ends at beside the door)
            let (l, r) = (slope(left), slope(OVERHANG - HOLD_WALL));
            for k in 0..2 {
                self.face(&[l[k], r[k], r[k + 1], l[k + 1]], Vec3::Y, Look::unseen());
            }
            // (their two sides, which hold a body beside them where they are higher than its step)
            for (side, toward) in [(slope(left + OVERHANG), Vec3::NEG_X), (slope(-HOLD_WALL), Vec3::X)] {
                self.face(&[side[0], side[1], side[2], side[2].with_y(MAIN_DECK)], toward, Look::unseen());
            }
            // (along them, at the back as far as the tall console, `super::props`, which stands level with the stairs' foot, and
            // across to the hull at both ends, from a little inside that line: OVERHANG)
            let (loft, end) = if way > 0.0 { (back, STAIRS_FOOT) } else { (gallery, foot) };
            let at = |x: f32, z: f32| Vec3::new(x, MAIN_DECK, way * z);
            self.hold(at(left, STEPS_TOP), at(left, end), OVER_JUMP);
            for z in [STEPS_TOP, end] {
                self.hold(at(left + OVERHANG, z), at(-loft.at(way * z).upright().0, z), OVER_JUMP);
            }
        }
    }

    /// The upper deck: walls, ceiling, the floor open over the stairs, ribs, the rear wall, and the wall
    /// between the crew room and the cockpit with its doorway.
    fn upper_deck(&mut self, loft: &Loft) {
        let (room, plate, wall, hazard) = (Room::Upper, look(Finish::Plate, Room::Upper), look(Finish::Wall, Room::Upper).large(), look(Finish::Hazard, Room::Upper));
        self.walls(loft, walls_of(room, 2));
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
            self.rib(loft, z, UPPER_RIB, look(Finish::Dark, room), &[(1.0, 0.0), (-1.0, 0.0)]);
        }
        self.end(&loft.0[loft.0.len() - 1], Vec3::NEG_Z, wall);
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
            self.face(&[at(-1.0, w[0]), at(1.0, w[0]), at(1.0, w[1]), at(-1.0, w[1])], Vec3::Z, look(Finish::Wall, room));
        }
        for (a, b, finish) in std::iter::once((base, shelf, Finish::Trim)).chain((0..4).map(|k| (dash(k), dash(k + 1), Finish::Dark))) {
            let at = |side: f32, e: (f32, f32, f32)| Vec3::new(side * e.2, e.0, e.1);
            self.face(&[at(-1.0, a), at(1.0, a), at(1.0, b), at(-1.0, b)], Vec3::Y, look(finish, room));
        }
    }
}
