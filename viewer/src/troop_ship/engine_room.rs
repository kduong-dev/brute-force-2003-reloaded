//! The troop ship's engine room (#983, `super`): the lower floor goes on behind the back room, as far as the hull lets it at the height
//! people walk at, and over that the room is open through both decks, with a balcony at the crew room's rear to look down from. Behind
//! its rear wall, over the belly that climbs there, it goes on into the tail boom: the bed of the main engine, which nobody gets
//! on. All of it is Reloaded's own (the product owner asked for a longer back room with the engine farther back, and for the balcony).
//!
//! The hull's skin steps in where it begins (`FRONT`): the biggest piece of the mesh ends there, and two others make it from there on,
//! the lower stern and, above it and farther back, the tail boom (`super::Hull`).
//!
//! The ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::rooms::{look, over_jump, walls_of, Finish, Paint, Room, Rooms, Section, BETWEEN, LOWER_DECK, REAR_OPENING, REAR_WALL, RIB, UPPER_DECK, UPRIGHT};
use crate::ship_rooms::clip::Cell;
use crate::ship_rooms::skin::{Skin, Stretches};
use crate::ship_rooms::walls::{Loft, Look, Station, CELL_SLACK};

/// Where it begins (z), and the back room and the crew room end: 0.1 in front of the biggest piece's stern plate, which leans from 7.0 at
/// the roof to 7.35 at the deck.
pub const FRONT: f32 = 6.9;
/// Its rear wall (z), 4 cm in front of the hull's: the lower stern's climbs from the floor's height, 2 m farther back, to 10.82 up under
/// the boom, and were its upper edge cut away with the room one would look in there from behind.
pub const REAR: f32 = 10.78;
/// The floor round the machines (m), a step over the lower floor: the belly climbs and gets narrower toward the tail. Here 3.1 m of it are
/// left each side of the middle in front and 2.7 at the rear wall; at the lower floor's height it would be 2.2 and 1.3.
pub(super) const DECK: f32 = LOWER_DECK + 0.25;
/// The lane up to the machines that is level with the lower floor: how far each side of the middle it reaches, as the belly comes up to
/// 3 cm under its corners there, and where it ends (z), 0.26 m in front of the power plant.
const LANE: (f32, f32) = (2.0, 9.45);
/// How far (m) the lower floor goes on under the higher one's edge: in a ship that leans, what is straight under a body at that edge is
/// 3 cm behind it, and he would find no floor there.
const UNDER: f32 = 0.05;
/// Where the wall between the crew room and the balcony ends (z), and the balcony begins: behind the biggest piece's roof, which is too
/// narrow for this room right at its end.
pub(super) const WALL: f32 = FRONT + REAR_WALL;
/// The balcony's edge (z): two people pass each other between its wall and its railing.
pub(super) const EDGE: f32 = 8.8;
/// The beam under that edge (m): how wide it is along the ship and how far it comes down under the balcony's underside.
const BEAM: (f32, f32) = (0.2, 0.2);
/// Where the balcony's railing stands (z).
pub(super) const RAILING: f32 = EDGE - 0.08;
/// The ceiling (y): 10 cm under the roof where that is lowest, over the balcony.
pub(super) const CEILING: f32 = 11.85;
/// The bed of the main engine in the tail boom: its height (y), and where it ends (z).
pub(super) const BED: (f32, f32) = (7.0, 14.1);

/// The mounts on both sides of the main engine, which its two ducts end in (`super::props`; they are torn off at their ends in the
/// game, so the last 0.75 m of each is out of sight in there): how far from the middle they begin, their top (y), and from where to where
/// they reach (z).
const MOUNTS: (f32, f32, (f32, f32)) = (2.4, 10.3, (11.7, 13.5));

/// The stations along the ship (z) where the outline is taken from the hull (`outline`).
const STATIONS: [f32; 7] = [FRONT, WALL, 7.7, EDGE, LANE.1, 9.8, REAR];
/// The same of the engine's bed.
const BED_STATIONS: [f32; 5] = [REAR, 11.5, 12.4, 13.3, BED.1];
/// At which heights (y), and how far inside the hull each: near it at the floor, where the room needs its width, about as far as the
/// galleries are from the knee up to the balcony, and over that as near as the upper deck. But for 9.8: the lower stern ends at 10.27
/// there, with the boom's side up to 13 cm behind its upper edge, and that has to be whole from half a metre under the edge on, or
/// one would look in over it from outside.
const HEIGHTS: [(f32, f32); 14] = [(DECK, 0.08), (DECK + 0.25, 0.15), (4.4, 0.25), (4.8, 0.25), (5.5, 0.25), (6.4, 0.25), (7.3, 0.25), (UPPER_DECK - BETWEEN.0, 0.25),
    (UPPER_DECK, 0.25), (9.1, 0.15), (9.8, 0.28), (10.5, 0.12), (11.2, 0.12), (CEILING, 0.12)];
/// How far inside the hull the walls round the engine's bed are.
const BED_CLEAR: f32 = 0.12;
/// Where its ribs are (z): one through the balcony, one by the machines.
const RIBS: [f32; 2] = [8.1, 9.9];
/// How wide the painted edges of its floors are (m).
const PAINT: f32 = 0.08;
/// The console along each of its side walls, under the balcony in front of the rib there, and the cabinet behind that. The hull bulges over
/// the floor, by 1.5 m at the height of a chest, and nobody gets out there (`hold_in`): they stand in that space, the desk's front where
/// people are held and the cabinet's in line with the rib's foot, so that the way past them is as wide as without them. (`super::props` has
/// the pieces.)
pub(super) const SIDE_CONSOLE: Section = Section { z: (6.98, 7.93), front: 3.28, desk: 0.18, foot: DECK, high: 1.91, ..UPRIGHT };
/// See `SIDE_CONSOLE`.
pub(super) const SIDE_CABINET: Section = Section { z: (8.28, 9.33), front: 2.93, foot: DECK, high: 1.91, ..UPRIGHT };
/// The consoles on the balcony, one on each side of the opening from the crew room: from where to where (x) each reaches. They are let into
/// the wall there.
pub(super) const BALCONY_CONSOLES: (f32, f32) = (2.11, 3.29);
/// What is open in that wall for the screen of one: between which heights over the deck, and how deep (m), a centimetre more than the
/// game's piece goes back there. The wall is 0.2 m thick.
const SCREENS: (f32, f32, f32) = (1.08, 2.01, 0.19);
/// How far (m) the desks under those stand out in front of the wall, no farther than the panels did that hung there before; and how high they
/// are over the deck.
pub(super) const BALCONY_DESK: (f32, f32) = (0.108, 0.81);

/// The floor's height at `at` (x, z) in it, on the lower deck.
pub(super) fn floor_at(at: Vec2) -> f32 {
    if at.x.abs() < LANE.0 && at.y < LANE.1 { LOWER_DECK } else { DECK }
}

/// A room's outlines at `stations`: at each of `heights` the walls so far inside the hull as it says there, the least within 0.3 m
/// along, and no farther out than `widest`.
fn outline(skin: &Skin, stations: &[f32], heights: &[(f32, f32)], widest: impl Fn(f32) -> f32) -> Loft {
    let at = |&z: &f32| Station { z, wall: heights.iter().map(|&(y, clear)| Vec2::new((skin.near(y, z, 0.3) - clear).min(widest(y)).max(0.2), y)).collect() };
    Loft(stations.iter().map(at).collect()).inside(skin)
}

/// The part of `loft` between two heights (y), each of them one of its corners', from `front` (z) on.
fn part(loft: &Loft, (low, high): (f32, f32), front: f32) -> Loft {
    let within = |s: &Station| Station { z: s.z, wall: s.wall.iter().copied().filter(|p| (low..=high).contains(&p.y)).collect() };
    Loft(loft.0.iter().filter(|s| s.z >= front).map(within).collect())
}

/// The heights of a station's corners.
fn corners(s: &Station) -> impl Iterator<Item = f32> + '_ {
    s.wall.iter().map(|p| p.y)
}

impl Rooms {
    /// The engine room behind the back room (`back`) and the crew room: its walls, floors and ceiling, the steps in to it from their
    /// outlines, the balcony, the bed of the main engine and what holds people.
    pub(super) fn engine_room(&mut self, skin: &Stretches, back: &Loft) {
        let loft = outline(skin.at(REAR), &STATIONS, &HEIGHTS, |_| f32::MAX);
        let (front, last) = (&loft.0[0], &loft.0[loft.0.len() - 1]);
        // (its corners at the room's own heights and no farther out: the one opens into the other)
        let over: Vec<(f32, f32)> = std::iter::once(BED.0).chain(corners(last).filter(|y| *y > BED.0)).map(|y| (y, BED_CLEAR)).collect();
        let bed = outline(skin.at(BED.1), &BED_STATIONS, &over, |y| last.half(y));
        let (room, plate, wall) = (Room::Main, look(Finish::Plate, Room::Main), look(Finish::Wall, Room::Main).large());
        // (its upper half begins at the balcony)
        let (lower, upper) = (part(&loft, (DECK, UPPER_DECK), FRONT), part(&loft, (UPPER_DECK, CEILING), WALL));
        for (part, trim) in [(&lower, 3), (&upper, 1), (&bed, 3)] {
            self.walls(part, walls_of(room, trim));
            for (a, b) in part.pairs() {
                [1.0, -1.0].into_iter().for_each(|side| self.cell(a, b, side, 0.0));
            }
        }
        for (a, b) in upper.pairs().chain(bed.pairs()) {
            [1.0, -1.0].into_iter().for_each(|side| self.strip(a, b, side, (0.0, None), true, wall));
        }
        for z in RIBS {
            self.rib(&loft, z, RIB, look(Finish::Dark, room), &[(1.0, 0.0), (-1.0, 0.0)]);
        }
        self.closed_off(&loft, &SIDE_CONSOLE, room);
        self.closed_off(&loft, &SIDE_CABINET, room);
        // the step in from the back room's outline under the balcony, and the rear side of the crew room's wall over it
        let ahead = &back.0[back.0.len() - 1];
        self.across(FRONT, (DECK, UPPER_DECK - BETWEEN.0), corners(front).chain(corners(ahead)), (|y| front.half(y), |y| ahead.half(y)), Vec3::NEG_Z, wall);
        let (half, high) = REAR_OPENING;
        self.balcony_wall(&upper.0[0], wall);
        self.cells.push(Cell::of_box(Vec3::new(-half, UPPER_DECK - CELL_SLACK, FRONT - CELL_SLACK), Vec3::new(half, UPPER_DECK + high, WALL + CELL_SLACK)));
        // the rear wall, open over the bed of the main engine
        self.across(REAR, (DECK, BED.0), corners(last), (|_| 0.0, |y| last.half(y)), Vec3::NEG_Z, wall);
        self.across(REAR, (BED.0, CEILING), corners(last), (|y| bed.0[0].half(y), |y| last.half(y)), Vec3::NEG_Z, wall);
        for (a, b) in bed.pairs() {
            for side in [1.0, -1.0] {
                self.strip(a, b, side, (0.0, None), false, plate);
            }
        }
        self.end(&bed.0[bed.0.len() - 1], Vec3::NEG_Z, wall);
        self.mounts(&bed);
        self.floors(&loft, ahead);
        self.balcony(&loft);
        self.hold_in(&loft, &upper, back);
    }

    /// The balcony's side of the wall to the crew room, as wide as the room is there (`s`), with the opening in its middle and, on each side
    /// of that, a niche for the screen of the console let into it: the game's piece lines all of it but the outer side.
    fn balcony_wall(&mut self, s: &Station, wall: Look<Paint>) {
        /// How far (m) the niche is off the piece where that lines it, so that the two never lie in one plane.
        const OFF: f32 = 0.005;
        let ((half, high), (from, to), (low, top, deep)) = (REAR_OPENING, BALCONY_CONSOLES, SCREENS);
        let ([low, top, lintel], out) = ([low, top, high].map(|y| UPPER_DECK + y), |y: f32| s.half(y));
        for (heights, inner, outer) in [((UPPER_DECK, low), half, None), ((low, top), half, Some(from)), ((low, top), to, None), ((top, lintel), half, None), ((lintel, CEILING), 0.0, None)] {
            self.across(WALL, heights, corners(s), (|_| inner, |y| outer.unwrap_or(out(y))), Vec3::Z, wall);
        }
        let ((desk, edge), trim) = (BALCONY_DESK, look(Finish::Trim, Room::Main));
        let (from, low, top) = (from - OFF, low - OFF, top + OFF);
        for side in [1.0, -1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, WALL + z);
            for (x, toward) in [(from, side), (to, -side)] {
                self.face(&[at(x, low, 0.0), at(x, low, -deep), at(x, top, -deep), at(x, top, 0.0)], Vec3::X * toward, trim);
            }
            for (y, toward) in [(low, Vec3::Y), (top, Vec3::NEG_Y)] {
                self.face(&[at(from, y, 0.0), at(to, y, 0.0), at(to, y, -deep), at(from, y, -deep)], toward, trim);
            }
            self.face(&[at(from, low, -deep), at(to, low, -deep), at(to, top, -deep), at(from, top, -deep)], Vec3::Z, trim);
            // (the desk's outer side, which the piece hasn't got either: it is half of a pair)
            for toward in [side, -side] {
                self.face(&[at(to, UPPER_DECK, 0.0), at(to, UPPER_DECK, desk), at(to, UPPER_DECK + edge, desk), at(to, low + OFF, 0.0)], Vec3::X * toward, trim);
            }
            // (the hull's own end is in this wall, and would stop a shot in front of the screen)
            let (a, b) = (at(from, low, -deep), at(to, top, CELL_SLACK));
            self.cells.push(Cell::of_box(a.min(b), a.max(b)));
        }
    }

    /// The floor: the lane up to the machines, level with the back room's, and the higher one on both sides of it and under
    /// the machines, a painted edge along the step between them. `ahead` is the back room's outline where it ends.
    fn floors(&mut self, loft: &Loft, ahead: &Station) {
        let (plate, trim, hazard) = (look(Finish::Plate, Room::Main), look(Finish::Trim, Room::Main), look(Finish::Hazard, Room::Main).hollow());
        let (half, end) = LANE;
        for (a, b) in loft.pairs() {
            for side in [1.0, -1.0] {
                self.strip(a, b, side, (if b.z <= end + 0.01 { half } else { 0.0 }, None), false, plate);
            }
        }
        let at = Vec3::new;
        self.cells.push(Cell::of_box(at(-half - CELL_SLACK, LOWER_DECK - CELL_SLACK, FRONT), at(half + CELL_SLACK, DECK, end + CELL_SLACK)));
        let (side, rear, out) = (half + UNDER, end + UNDER, ahead.floor().x);
        self.face(&[at(-side, LOWER_DECK, FRONT), at(side, LOWER_DECK, FRONT), at(side, LOWER_DECK, rear), at(-side, LOWER_DECK, rear)], Vec3::Y, plate);
        self.face(&[at(-out, LOWER_DECK, FRONT), at(out, LOWER_DECK, FRONT), at(out, LOWER_DECK, FRONT + UNDER), at(-out, LOWER_DECK, FRONT + UNDER)], Vec3::Y, plate);
        self.face(&[at(-half, LOWER_DECK, end), at(half, LOWER_DECK, end), at(half, DECK, end), at(-half, DECK, end)], Vec3::NEG_Z, trim);
        self.slab(at(-half, DECK + 0.001, end), at(half, DECK + 0.004, end + PAINT), hazard);
        self.across(FRONT, (LOWER_DECK, DECK), corners(ahead), (|_| half, |y| ahead.half(y)), Vec3::NEG_Z, trim);
        let wide = loft.0[0].floor().x;
        for side in [1.0, -1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
            self.face(&[at(half, LOWER_DECK, FRONT), at(half, LOWER_DECK, end), at(half, DECK, end), at(half, DECK, FRONT)], Vec3::X * -side, trim);
            self.slab(at(half, DECK + 0.001, FRONT), at(half + PAINT, DECK + 0.004, end + PAINT), hazard);
            self.slab(at(half, DECK + 0.001, FRONT), at(wide, DECK + 0.004, FRONT + PAINT), hazard);
        }
    }

    /// The main engine's mounts: a block on each side, from the wall in.
    fn mounts(&mut self, bed: &Loft) {
        let (trim, (inner, top, (from, to))) = (look(Finish::Trim, Room::Main), MOUNTS);
        let [front, back] = [from, to].map(|z| bed.at(z));
        for (s, out) in [(&front, Vec3::NEG_Z), (&back, Vec3::Z)] {
            self.across(s.z, (BED.0, top), corners(s), (|_| inner, |y| s.half(y)), out, trim);
        }
        for side in [1.0, -1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
            self.face(&[at(inner, BED.0, from), at(inner, BED.0, to), at(inner, top, to), at(inner, top, from)], Vec3::X * -side, trim);
            self.face(&[at(inner, top, from), at(front.half(top), top, from), at(back.half(top), top, to), at(inner, top, to)], Vec3::Y, trim);
        }
    }

    /// The balcony: its floor from the opening in the crew room's rear wall to its edge, as wide as the room, its underside over the
    /// ways below, and a beam under the edge. The railing on it is props of the game's (`super::props`).
    fn balcony(&mut self, loft: &Loft) {
        let (plate, wall, dark, hazard) = (look(Finish::Plate, Room::Main), look(Finish::Wall, Room::Main).large(), look(Finish::Dark, Room::Main), look(Finish::Hazard, Room::Main));
        let (under, (wide, deep)) = (UPPER_DECK - BETWEEN.0, BEAM);
        // (its two ends at a height and a place along the ship)
        let ends = |y: f32, z: f32| [-1.0, 1.0].map(|side| Vec3::new(side * loft.at(z).half(y), y, z));
        let between = |(y0, z0): (f32, f32), (y1, z1): (f32, f32)| { let ([a, b], [c, d]) = (ends(y0, z0), ends(y1, z1)); [a, b, d, c] };
        for w in STATIONS.windows(2).filter(|w| w[1] <= EDGE) {
            self.face(&between((UPPER_DECK, w[0].max(WALL)), (UPPER_DECK, w[1])), Vec3::Y, plate);
            self.face(&between((under, w[0]), (under, w[1])), Vec3::NEG_Y, wall);
        }
        let paint = UPPER_DECK - PAINT;
        for ((from, to), toward, look) in [(((under - deep, EDGE), (paint, EDGE)), Vec3::Z, dark), (((paint, EDGE), (UPPER_DECK, EDGE)), Vec3::Z, hazard),
                                           (((under - deep, EDGE - wide), (under, EDGE - wide)), Vec3::NEG_Z, dark), (((under - deep, EDGE - wide), (under - deep, EDGE)), Vec3::NEG_Y, dark)] {
            self.face(&between(from, to), toward, look);
        }
    }

    /// What holds people in it, upright as in the other rooms (`Walls::hold`): along its walls from the floor up, on the balcony along its
    /// own, wider ones (`upper`: the outlines from its floor on), at the railing, and in front of the engine's bed.
    fn hold_in(&mut self, loft: &Loft, upper: &Loft, back: &Loft) {
        let (at, rib) = (Vec3::new, (RIB.0, RIB.1));
        let (before, front) = (&back.0[back.0.len() - 2], loft.0[0].upright().0);
        let ((wide, top), narrow) = (upper.at(EDGE).upright(), loft.at(EDGE).upright().0);
        for side in [1.0, -1.0] {
            // (from the last wide place of the back room in to this room's walls)
            self.hold(at(side * before.upright().0, LOWER_DECK, before.z), at(side * front, LOWER_DECK, FRONT), over_jump(FRONT));
            // (behind the balcony's edge as far out as at the floor all the way up: whoever comes down there comes down in front of it)
            self.hold_within(loft, side, (FRONT, EDGE), &RIBS, rib, (f32::MAX, UPPER_DECK - BETWEEN.0));
            self.hold_along(loft, side, (EDGE, REAR), &RIBS, rib);
            self.hold_along(upper, side, (WALL, EDGE), &RIBS, rib);
            // (past the railing's ends, where a jump over it would come down outside the walls below)
            self.hold(at(side * wide, UPPER_DECK, EDGE), at(side * (narrow - 0.1), UPPER_DECK, EDGE), top);
        }
        let rail = upper.at(RAILING).upright().0;
        self.railing(at(-rail, UPPER_DECK, RAILING), at(rail, UPPER_DECK, RAILING), 1.0);
        let last = &loft.0[loft.0.len() - 1];
        self.across(REAR - 0.03, (DECK, CEILING), corners(last), (|_| 0.0, |y| last.half(y)), Vec3::NEG_Z, Look::people());
    }
}
