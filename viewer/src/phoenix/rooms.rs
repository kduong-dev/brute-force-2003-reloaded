//! The Phoenix's rooms (#982, `super`): the cabin over the ramp, inside the front hull (`super::front`), the cockpit before that
//! (`super::cockpit`), and behind them the hold, in the belly between the wreck's keels and, over that, in the wreck's own body. Flat
//! faces of Reloaded's own, as the troop ship's rooms are (`crate::troop_ship::rooms`): the wreck has nothing inside.
//!
//! The measures are the design's (#982's model, accepted by the product owner) but where whoever walks through needs a little more,
//! which the model's makers couldn't try:
//!
//!  - the floors are 8 cm lower, at the lower edge of the lining, and the ceiling of the way into the hold goes up with the wreck's
//!    deck over it (`WAY_IN`), for the Hunter Lord's 2.36 m;
//!  - the opening for the ramp goes on 0.3 m farther toward the tail (`super::front::OPENING`), for his head on the ramp;
//!  - whoever looks over the pilots' shoulders stands two steps up, and the third one is at the seats' backs, not half a metre behind
//!    them: on it the tall ones' heads would be in the ceiling.
//!
//! What holds people is a wall of its own wherever the drawn ones lean, stand out or have an edge (`Walls::hold`).
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::cockpit::{post, strips, Line, GLASS, OUTWARD, POST, RIM_SCALE};
use super::front::{self, BED, BELLY, HALF, JOINT, OPENING, OUTLINE, ROOF};
use super::ramp::PISTON;
use crate::ship_rooms::clip::{less_all, Cell};
use crate::ship_rooms::walls::{Flight, Loft, Look, Station, Walls, CELL_SLACK, OVER_A_JUMP};

/// How far inside the front hull (m) its lining is, and half of that: how far its corners are moved along the sides they are at.
const LINING: (f32, f32) = (0.1, 0.05);
/// The floor's height (y) in the cabin and the hold: the lining's lower edge.
pub const DECK: f32 = BELLY + LINING.0;
/// The two steps up from the cabin (`Flight`): where the upper floor ends (z), how many they are and how deep (m): so deep that whoever runs
/// at them in a capture's steps, half a metre each, isn't more than a step under them after the first.
const STEPS: (f32, usize, f32) = (-7.7, 2, 0.35);
/// How high (y) they take one: behind the pilots' seats, 2.4 m under the ceiling.
pub const STANDING: f32 = -2.6;
/// The cockpit's floor (y), another step up, which the seats and the consoles stand on. Nobody gets onto it.
pub const COCKPIT_DECK: f32 = -2.3;
/// Where that begins (z): at the backs of the seats.
pub const COCKPIT: f32 = -8.25;
/// The cockpit's walls inside, 5 cm inside of the windows' glass, from its floor to its ceiling, which is the cabin's. The design's.
pub const PIT: Line = Line { out: (GLASS.out.0 - 0.05, GLASS.out.1 - 0.05), high: (COCKPIT_DECK, ROOF - LINING.0), rear: JOINT };
/// How far from the middle its side walls are (x): the cabin is wider over its floor.
pub const PIT_SIDE: f32 = HALF + PIT.out.1;
/// The cabin's rear wall (z).
pub const REAR: f32 = -0.2;
/// The way through that into the hold: half its width (m), and where the hold opens to the sides (z).
pub const WAY_IN: (f32, f32) = (1.5, 3.55);
/// Its ceiling (y), at its sides and in its middle: a hand's breadth under the wreck's deck, which is lowest over its front end (-0.74 in
/// the middle and -0.90 at 1.4 m from it, at z 0.8) and slopes away to both sides so.
const WAY_IN_CEILING: (f32, f32) = (-0.96, -0.79);
/// The hold's rear wall (z), and its ceiling behind the way in (y).
pub const HOLD: (f32, f32) = (6.7, 0.15);
/// The shelves along both its sides there, over walls as far apart as the way in's: how far out they reach (x) and how high they are.
pub const SHELF: (f32, f32) = (2.9, -1.05);
/// How far out people get in the hold at the most (m from the middle), on the left and on the right: past the panels on the left wall
/// and the painted edges, which would catch them.
const HELD: (f32, f32) = (1.36, 1.42);
/// The shut door in the hold's rear wall, as if the engine room lay behind it: from where to where (x) its frame reaches, over the left half
/// of the wall. The product owner's wish; the place is Reloaded's own.
pub const DOOR: (f32, f32) = (-1.48, -0.02);
/// The wall of consoles beside it (the product owner's wish; Reloaded's own places): one bay let into the rear wall, from where to where
/// (x), and two round the corner along the right wall, from where (z) to the rear one and how far from the middle their front is (x).
pub const REAR_BAY: (f32, f32) = (0.04, 1.2);
/// See `REAR_BAY`.
pub const SIDE_BAYS: (f32, f32) = (4.5, 1.19);
/// What is open in the front of a bay, over its desk: between which heights over the floor, and how deep (m) the recess is with its screen.
pub const SCREENS: (f32, f32, f32) = (1.08, 2.01, 0.3);
/// The rails round the ramp's opening: how far outside it they stand (m), their heights over the floor, and how thick they are.
const RAILS: (f32, [f32; 2], f32) = (0.04, [0.5, 1.0], 0.045);
/// How far (m) paint is over what it is on.
const PAINT: f32 = 0.004;
/// How many times a metre the walls' picture, 128 points wide, is on those round the cockpit's windows: who sits there has them 1.3 m before his eyes, and
/// at the 0.35 of the other big surfaces (`Look::large`) they were a blur to him. Reloaded's own, by eye.
const NEAR: f32 = 1.0;
/// Where the pilots sit: how far from the middle (x), and the middle of the seats' feet (z).
pub const PILOTS: (f32, f32) = (0.95, -8.7);

/// The ship's rooms by what lights them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Room {
    /// the ship's own lamps (`super::props::lamps`): the whole inside, which is open from end to end
    Inside,
}

/// What a face of ours is drawn with (bf_play's play_phoenix.rs has the materials): the pictures of the troop ship's hull that the
/// design has for the walls, the trim and the floors, or a plain colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Finish {
    Wall,
    Trim,
    /// the trim's picture as dark as the game has it: the posts between the windows, which have it outside too
    Post,
    Plate,
    Dark,
    Hazard,
    Red,
}

/// What the faces are drawn with: what lights one, and its finish.
pub type Paint = (Room, Finish);
/// The rooms (`Rooms::build`).
pub type Rooms = Walls<Paint>;

/// How a face inside is made that is drawn in `finish`: from its front, and solid.
fn look(finish: Finish) -> Look<Paint> {
    Look::new((Room::Inside, finish))
}

/// The floor's height at `z`, but for the two steps.
pub fn floor_at(z: f32) -> f32 {
    match z {
        z if z < COCKPIT => COCKPIT_DECK,
        z if z < STEPS.0 => STANDING,
        _ => DECK,
    }
}

/// The cabin's lining at `z`: the hull's outline (`front::OUTLINE`), LINING inside it.
pub(super) fn lining(z: f32) -> Station {
    let ([roof, top, foot, belly], (d, half)) = (OUTLINE, LINING);
    Station { z, wall: vec![belly + Vec2::new(-half, d), foot + Vec2::new(-d, half), top - Vec2::new(d, half), roof - Vec2::new(half, d)] }
}

/// The cockpit's outlines, from the joint on: at the two ends of its side and at the front, all from the cabin's floor on (its own is higher,
/// `floor_at`).
fn pit() -> Loft {
    let [_, front, side, rear] = PIT.corners(DECK);
    Loft([rear, side, front].map(|p| Station { z: p.z, wall: vec![p.truncate(), Vec2::new(p.x, PIT.high.1)] }).to_vec())
}

/// The way in's outline at `z`.
pub(super) fn way_in(z: f32) -> Station {
    let (half, (side, middle)) = (WAY_IN.0, WAY_IN_CEILING);
    Station { z, wall: vec![Vec2::new(half, DECK), Vec2::new(half, side), Vec2::new(0.0, middle)] }
}

/// The mirror image of a place on the other side of the ship.
fn mirrored(p: Vec3) -> Vec3 {
    p.with_x(-p.x)
}

impl Rooms {
    /// The rooms: their faces, what holds people in them, and the space they take up of the wreck.
    pub fn build() -> Rooms {
        let mut r = Rooms::default();
        let (cabin, way, cockpit) = (Loft([REAR, JOINT].map(lining).to_vec()), Loft([REAR, WAY_IN.1].map(way_in).to_vec()), pit());
        r.cabin(&cabin, &way);
        r.ramps_opening();
        r.walls_of_the_cockpit(&cockpit);
        r.steps(&cockpit);
        r.cockpit(&cockpit);
        r.fittings();
        r.way_in(&way);
        r.hold_behind(&way);
        r
    }

    /// Adds a face on the right side of the ship and its mirror image on the left.
    fn pair(&mut self, points: &[Vec3], toward: Vec3, look: Look<Paint>) {
        self.face(points, toward, look);
        self.face(&points.iter().copied().map(mirrored).collect::<Vec<_>>(), mirrored(toward), look);
    }

    /// The same of a bar.
    fn bars(&mut self, a: Vec3, b: Vec3, size: (f32, f32), look: Look<Paint>) {
        self.bar(a, b, size, look);
        self.bar(mirrored(a), mirrored(b), size, look);
    }

    /// The same of what holds people: an upright wall from `a` to `b` on the floor that nobody gets over in a jump.
    fn holds(&mut self, a: Vec3, b: Vec3) {
        self.hold(a, b, a.y + OVER_A_JUMP);
        self.hold(mirrored(a), mirrored(b), a.y + OVER_A_JUMP);
    }

    /// The front hull's lining from the cabin's rear wall to the cockpit, the wall round the way into the hold, and the cabin's floor round
    /// the ramp's opening.
    fn cabin(&mut self, loft: &Loft, way: &Loft) {
        let (wall, plate) = (look(Finish::Wall).large(), look(Finish::Plate));
        for (a, b) in loft.pairs() {
            // (what the wreck has in there: roots of its arms and of its neck)
            for side in [1.0, -1.0] {
                self.cell(a, b, side, 0.0);
            }
            let last = a.wall.len() - 1;
            let sides = (0..last).map(|i| ([a.corner(1.0, i), b.corner(1.0, i), b.corner(1.0, i + 1), a.corner(1.0, i + 1)], Vec3::NEG_X));
            let ceiling = [a.level(0.0, true), a.corner(1.0, last), b.corner(1.0, last), b.level(0.0, true)];
            for (points, toward) in sides.chain([(ceiling, Vec3::NEG_Y)]) {
                self.pair(&points, toward, wall);
            }
        }
        let (rear, end) = (&loft.0[0], &loft.0[loft.0.len() - 1]);
        for shape in less_all(&[rear.level(0.0, false), rear.corner(1.0, 0), end.corner(1.0, 0), end.level(0.0, false)], &[front::opening()]) {
            self.pair(&shape, Vec3::Y, plate);
        }
        let (door, heights) = (&way.0[0], rear.wall.iter().chain(&way.0[0].wall).map(|p| p.y));
        self.across(REAR, (DECK, rear.ceiling().y), heights, (|y| over_the_way(door, y), |y| rear.half(y)), Vec3::NEG_Z, wall);
        // (the lining leans out from its foot: people are held upright over that, and in the cockpit 5 cm before its walls; between the two the
        // way narrows beside the first seats)
        let (wide, narrow, bend) = (rear.floor().x, PIT_SIDE - 0.05, JOINT + 0.3);
        for side in [1.0, -1.0] {
            self.hold_along(loft, side, (bend, REAR), &[], (0.0, 0.0));
            for ((x0, z0), (x1, z1)) in [((wide, bend), (narrow, JOINT)), ((narrow, JOINT), (narrow, COCKPIT))] {
                self.hold(Vec3::new(side * x0, DECK, z0), Vec3::new(side * x1, DECK, z1), STANDING + OVER_A_JUMP);
            }
        }
    }

    /// The cockpit's walls and ceiling round its band of windows, with the frame of that and the inner parts of its posts, and what is left at
    /// the joint between its outline and the cabin's.
    fn walls_of_the_cockpit(&mut self, loft: &Loft) {
        let (wall, dark) = (Look { scale: NEAR, ..look(Finish::Wall) }, look(Finish::Dark));
        let ((low, high), ceiling, steps) = (GLASS.high, PIT.high.1, flight());
        let [middle, front, side, rear] = PIT.corners(0.0);
        // its sides and its cut corners, under the windows and over them: from place to place along it (z), with the lowest floor there. The walls
        // go no farther down than that, as the hull's underside rises from under the steps on
        for (from, to, floor) in [(rear.z, steps.foot(), DECK), (steps.foot(), COCKPIT, DECK + steps.rise()), (COCKPIT, side.z, COCKPIT_DECK), (side.z, front.z, COCKPIT_DECK)] {
            let [a, b] = [from, to].map(|z| { let half = loft.at(z).half(ceiling); Station { z, wall: vec![Vec2::new(half, floor), Vec2::new(half, ceiling)] } });
            for side in [1.0, -1.0] {
                self.cell(&a, &b, side, 0.0);
            }
            let [a, b] = [a, b].map(|s| s.corner(1.0, 0));
            for (y0, y1) in [(floor, low), (high, ceiling)] {
                self.pair(&[a.with_y(y0), b.with_y(y0), b.with_y(y1), a.with_y(y1)], Vec3::NEG_X, wall);
            }
        }
        for (y0, y1) in [(COCKPIT_DECK, low), (high, ceiling)] {
            self.pair(&[middle.with_y(y0), front.with_y(y0), front.with_y(y1), middle.with_y(y1)], Vec3::Z, wall);
        }
        self.pair(&[&PIT.corners(ceiling)[..], &[Vec3::new(0.0, ceiling, rear.z)]].concat(), Vec3::NEG_Y, wall);
        // the frame, from the walls out to the glass, and the wall behind it
        let hole = Line { rear: GLASS.rear, ..PIT };
        for (y, toward) in [(low, Vec3::Y), (high, Vec3::NEG_Y)] {
            for piece in strips(hole.corners(y), GLASS.corners(y)) {
                self.pair(&piece, toward, dark);
            }
        }
        let [inner, outer] = [hole, GLASS].map(|l| l.corners(0.0)[3]);
        self.pair(&[inner.with_y(low), outer.with_y(low), outer.with_y(high), inner.with_y(high)], Vec3::NEG_Z, dark);
        self.pair(&[inner.with_y(low), rear.with_y(low), rear.with_y(high), inner.with_y(high)], Vec3::NEG_X, wall);
        // (the posts from the glass on in; what of them is before it is outside, `super::cockpit::shell`)
        let panel = Look { scale: RIM_SCALE, ..look(Finish::Post) };
        for k in [1, 2] {
            let [out, end] = [POST.1[1], POST.1[2]].map(|out| post(k, out, 0.0));
            let mut face = |a: Vec3, b: Vec3, toward: Vec3| self.pair(&[a.with_y(low), b.with_y(low), b.with_y(high), a.with_y(high)], toward, panel);
            face(end[0], end[1], -OUTWARD[k - 1]);
            face(end[1], end[2], -OUTWARD[k]);
            face(out[0], end[0], out[0] - out[1]);
            face(out[2], end[2], out[2] - out[1]);
        }
        // the joint: the cabin is wider than the cockpit but for its floor's edge and its corners under the ceiling. Its walls are the cabin's
        let wall = look(Finish::Wall).large();
        let [belly, foot, top, roof] = [0, 1, 2, 3].map(|i| lining(JOINT).corner(1.0, i));
        let over = roof.lerp(top, (PIT_SIDE - roof.x) / (top.x - roof.x));
        self.pair(&[belly, foot, top, over], Vec3::Z, wall);
        self.pair(&[over, over.with_y(ceiling), roof], Vec3::NEG_Z, wall);
    }

    /// The opening in the cabin's floor that the ramp goes up through: its sides through the floor down to the bed in the belly
    /// (`super::front::lined`), a painted edge, rails on both sides and behind it, and the posts that the ramp's pistons hang from. In front one
    /// comes up into the cabin.
    fn ramps_opening(&mut self) {
        let ((half, front, back), (off, heights, thick), (_, _, ledge, under)) = (OPENING, RAILS, BED);
        let (trim, hazard) = (look(Finish::Trim), look(Finish::Hazard).hollow());
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        self.pair(&[at(half, ledge, front), at(half, ledge, back), at(half, DECK, back), at(half, DECK, front)], Vec3::NEG_X, trim);
        // (behind the ramp's hinge down to the belly; at its other end down to the ceiling of the bed, which goes on under the floor there)
        self.face(&[at(-half, BELLY, front), at(half, BELLY, front), at(half, DECK, front), at(-half, DECK, front)], Vec3::Z, look(Finish::Dark));
        self.face(&[at(-half, under, back), at(half, under, back), at(half, DECK, back), at(-half, DECK, back)], Vec3::NEG_Z, look(Finish::Hazard));
        let (edge, paint) = (half + 1.5 * off, DECK + PAINT);
        self.pair(&[at(half, paint, front), at(edge, paint, front), at(edge, paint, back + 1.5 * off), at(half, paint, back + 1.5 * off)], Vec3::Y, hazard);
        self.face(&[at(-half, paint, back), at(half, paint, back), at(half, paint, back + 1.5 * off), at(-half, paint, back + 1.5 * off)], Vec3::Y, hazard);
        let (rail, first, last) = (half + off, front + 0.06, back + off);
        for y in heights.map(|h| DECK + h) {
            self.bars(at(rail, y, first), at(rail, y, last), (thick, thick), hazard);
            self.bar(at(-rail, y, last), at(rail, y, last), (thick, thick), hazard);
        }
        for k in 0..4 {
            let z = first + (last - first) * k as f32 / 3.0;
            self.bars(at(rail, DECK, z), at(rail, DECK + heights[1] + thick / 2.0, z), (thick, thick), hazard);
        }
        // (the posts are 9 by 12 cm, on a foot, and go up to 10 cm over the pin that a piston is on. The design's)
        let (_, pin, z) = PISTON.0;
        for side in [1.0, -1.0] {
            self.slab(at(side * 0.835, DECK, z - 0.06), at(side * 0.925, pin + 0.1, z + 0.06), hazard);
            self.slab(at(side * 0.815, DECK, z - 0.1), at(side * 0.945, DECK + 0.03, z + 0.1), look(Finish::Dark).hollow());
        }
        // (what holds people is a wall just outside the opening, so that whoever is on the ramp keeps clear of it; and a piece across
        // at its front end, as nobody is held by a wall whose very plane he is on, crate::arena's PLANE_MARGIN. Its rear corners are cut
        // off: it is met from both sides, and whoever slid along the rear to a square corner was stopped by the end of the side's wall
        // as if from within the opening, before he was round it)
        let (hold, cut) = (half + 0.01, 0.2);
        self.holds(at(hold, DECK, front), at(hold, DECK, last - cut));
        self.holds(at(hold, DECK, last - cut), at(hold - cut, DECK, last));
        self.holds(at(hold, DECK, front), at(hold + 0.1, DECK, front));
        self.hold(at(cut - hold, DECK, last), at(hold - cut, DECK, last), DECK + OVER_A_JUMP);
    }

    /// The cabin's floor on to the two steps, those, and the floor they lead to, behind the pilots' seats. A body walks on a slope through the
    /// steps' middles (`Flight::slope`).
    fn steps(&mut self, loft: &Loft) {
        let (plate, hazard, steps) = (look(Finish::Plate), look(Finish::Hazard).hollow(), flight());
        self.floor_between(loft, DECK, (steps.foot(), JOINT), plate);
        for k in 0..steps.count {
            let (low, high) = (steps.low + steps.rise() * k as f32, steps.low + steps.rise() * (k + 1) as f32);
            let front = steps.foot() - steps.run * k as f32;
            self.riser(loft, front, (low, high), hazard);
            self.floor_between(loft, high, (front - steps.run, front), plate.hollow());
        }
        self.floor_between(loft, STANDING, (COCKPIT, steps.top), plate);
        let [left, right] = [steps.x.0, steps.x.1].map(|x| steps.slope(x));
        for k in 0..2 {
            self.face(&[left[k], right[k], right[k + 1], left[k + 1]], Vec3::Y, Look::unseen());
        }
    }

    /// Adds the front of a step across the room at `z`, seen from the cabin, between two heights.
    fn riser(&mut self, loft: &Loft, z: f32, heights: (f32, f32), look: Look<Paint>) {
        let s = loft.at(z);
        self.across(z, heights, s.wall.iter().map(|p| p.y), (|_| 0.0, |y| s.half(y)), Vec3::Z, look);
    }

    /// Adds a floor at height `y` from side to side of a room between two places along it.
    fn floor_between(&mut self, loft: &Loft, y: f32, (from, to): (f32, f32), look: Look<Paint>) {
        let [a, b] = [from, to].map(|z| Vec3::new(loft.at(z).half(y), y, z));
        self.pair(&[a.with_x(0.0), a, b, b.with_x(0.0)], Vec3::Y, look);
    }

    /// The cockpit's floor and the step up to it, where people are held behind the seats.
    fn cockpit(&mut self, loft: &Loft) {
        self.riser(loft, COCKPIT, (STANDING, COCKPIT_DECK), look(Finish::Hazard));
        let [middle, front, side, _] = PIT.corners(COCKPIT_DECK);
        self.pair(&[middle, front, side, side.with_z(COCKPIT), middle.with_z(COCKPIT)], Vec3::Y, look(Finish::Plate));
        self.hold(Vec3::new(-PIT_SIDE, STANDING, COCKPIT), Vec3::new(PIT_SIDE, STANDING, COCKPIT), STANDING + OVER_A_JUMP);
    }

    /// What the pilots fly it by: a stick and two pedals each, the switches between them and over their heads.
    fn fittings(&mut self) {
        /// The panel between them: half its width, its front and its rear end (z), and its height over the floor (m).
        const PANEL: (f32, f32, f32, f32) = (0.32, -9.4, -8.3, 0.5);
        /// The one over their heads, on the ceiling: half its width, its front and its rear end (z), and how far it comes down (m). So flat that
        /// whoever stands behind the seats looks out under it: with its switches (2 cm more) it is out of Tex's level view in first person,
        /// whose eyes are 0.30 m under the ceiling there and take in 27 degrees upward. At 0.22 it covered the top third of that.
        const OVERHEAD: (f32, f32, f32, f32) = (0.45, -8.4, -8.06, 0.05);
        let [trim, dark, hazard, red] = [Finish::Trim, Finish::Dark, Finish::Hazard, Finish::Red].map(look);
        let (x, at) = (PILOTS.0, |x: f32, y: f32, z: f32| Vec3::new(x, COCKPIT_DECK + y, z));
        self.bars(at(x, 0.0, -9.32), at(x, 0.5, -9.12), (0.05, 0.05), dark.hollow());
        self.bars(at(x, 0.46, -9.12), at(x, 0.6, -9.12), (0.1, 0.1), dark.hollow());
        for dx in [-0.16, 0.16] {
            self.bars(at(x + dx, 0.0, -9.5), at(x + dx, 0.16, -9.6), (0.13, 0.02), hazard.hollow());
        }
        let (half, front, back, high) = PANEL;
        self.slab(at(-half, 0.0, front), at(half, high, back), trim);
        for (row, k) in (0..4).flat_map(|row| (0..3).map(move |k| (row, k))) {
            let (x, z) = (-0.2 + 0.16 * k as f32, front + 0.2 + 0.16 * row as f32);
            self.slab(at(x, high, z), at(x + 0.07, high + 0.03, z + 0.07), [hazard, red, dark][(row + k) % 3].hollow());
        }
        self.bars(at(0.1, high, -8.45), at(0.1, high + 0.22, -8.5), (0.03, 0.03), dark.hollow());
        self.bars(at(0.1, high + 0.2, -8.5), at(0.1, high + 0.27, -8.5), (0.07, 0.08), red.hollow());
        let ((half, front, back, high), ceiling) = (OVERHEAD, PIT.high.1);
        let low = ceiling - high;
        self.slab(Vec3::new(-half, low, front), Vec3::new(half, ceiling, back), dark);
        for (row, k) in (0..2).flat_map(|row| (0..6).map(move |k| (row, k))) {
            let (x, z) = (-0.42 + 0.15 * k as f32, front + 0.05 + 0.16 * row as f32);
            self.slab(Vec3::new(x, low - 0.02, z), Vec3::new(x + 0.08, low, z + 0.08), hazard.hollow());
        }
    }

    /// The way from the cabin into the hold, and the floor on through that.
    fn way_in(&mut self, way: &Loft) {
        let (a, b) = (&way.0[0], &way.0[1]);
        let (wall, hazard) = (look(Finish::Wall).large(), look(Finish::Hazard).hollow());
        self.walls(way, |_| wall);
        self.pair(&[a.level(0.0, false), a.corner(1.0, 0), a.corner(1.0, 0).with_z(HOLD.0), a.level(0.0, false).with_z(HOLD.0)], Vec3::Y, look(Finish::Plate));
        for side in [1.0, -1.0] {
            self.cell(a, b, side, 0.0);
        }
        // its painted frames: on the cabin's wall round it, and at its other end along the ceiling's edge and up the walls
        let (post, thick) = (0.08, 0.06);
        self.bars(a.corner(1.0, 0) + Vec3::new(post / 2.0, 0.0, -thick / 2.0), a.corner(1.0, 1) + Vec3::new(post / 2.0, post, -thick / 2.0), (post, thick), hazard);
        for (s, z) in [(a, -thick / 2.0), (b, thick / 2.0)] {
            let up = Vec3::new(0.0, post / 2.0, z);
            self.bars(s.corner(1.0, 1) + up, s.corner(1.0, 2) + up, (thick, post), hazard);
        }
        let band = |z: f32, y: f32| Vec3::new(b.wall[0].x - PAINT, y, b.z + z);
        self.pair(&[band(-0.05, DECK), band(0.05, DECK), band(0.05, b.wall[1].y), band(-0.05, b.wall[1].y)], Vec3::NEG_X, hazard);
        let sill = |x: f32, z: f32| Vec3::new(x, DECK + PAINT, REAR + z);
        self.pair(&[sill(0.0, -0.06), sill(WAY_IN.0, -0.06), sill(WAY_IN.0, 0.06), sill(0.0, 0.06)], Vec3::Y, hazard);
        // (people are held a little off the walls, from one end of the hold to the other)
        for (side, x, wall) in [(-1.0, HELD.0, a.wall[0].x), (1.0, HELD.1, a.wall[0].x)] {
            let at = |x: f32, z: f32| Vec3::new(side * x, DECK, z);
            self.hold(at(x, REAR), at(x, HOLD.0), DECK + OVER_A_JUMP);
            self.hold(at(x, REAR), at(wall, REAR), DECK + OVER_A_JUMP);
        }
    }

    /// The hold behind the way in: its walls with the shelves over them, its ceiling, its rear wall, and the wall over the way in; and
    /// what the consoles and the door at its back need of it.
    fn hold_behind(&mut self, way: &Loft) {
        let (door, (half, front), (back, ceiling), (out, shelf)) = (&way.0[1], WAY_IN, HOLD, SHELF);
        let (wall, trim, plate) = (look(Finish::Wall).large(), look(Finish::Trim).large(), look(Finish::Plate));
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        self.pair(&[at(half, DECK, front), at(half, DECK, back), at(half, shelf, back), at(half, shelf, front)], Vec3::NEG_X, wall);
        self.pair(&[at(half, shelf, front), at(out, shelf, front), at(out, shelf, back), at(half, shelf, back)], Vec3::Y, plate);
        self.pair(&[at(out, shelf, front), at(out, shelf, back), at(out, ceiling, back), at(out, ceiling, front)], Vec3::NEG_X, trim);
        self.pair(&[at(0.0, ceiling, front), at(out, ceiling, front), at(out, ceiling, back), at(0.0, ceiling, back)], Vec3::NEG_Y, wall);
        self.across(front, (shelf, ceiling), door.wall.iter().map(|p| p.y), (|y| over_the_way(door, y), |_| out), Vec3::Z, wall);
        self.across(back, (shelf, ceiling), std::iter::empty(), (|_| 0.0, |_| out), Vec3::NEG_Z, wall);
        // the rear wall under the shelves' height, but for the recess of the console in it
        let ((left, right), (low, high, deep)) = (REAR_BAY, SCREENS);
        let recess = |slack: Vec3| Cell::of_box(at(left, DECK + low, back) - slack, at(right, DECK + high, back + deep) + slack);
        for shape in less_all(&[at(-half, DECK, back), at(half, DECK, back), at(half, shelf, back), at(-half, shelf, back)], &[recess(Vec3::Z * CELL_SLACK)]) {
            self.face(&shape, Vec3::NEG_Z, wall);
        }
        self.cells.push(recess(Vec3::splat(CELL_SLACK)));
        // the post between that console and the door, and the end of its recess behind that (the hull goes up there under it); a board over
        // the two along the right wall, level with the shelf, and their near end
        let ((near, face), post, over) = (SIDE_BAYS, 0.06, DECK + high);
        self.slab(at(left - post, DECK, back - 0.2), at(left, over + 0.04, back), trim);
        self.slab(at(left - post, DECK + low - 0.04, back), at(left, over + 0.04, back + deep), trim);
        self.slab(at(face, over, near - post), at(half, shelf, back), trim);
        self.slab(at(face, DECK, near - post), at(half, over, near), trim);
        // a painted stripe on the floor before the door
        let stripe = |x: f32, z: f32| at(x, DECK + PAINT, back + z);
        self.face(&[stripe(DOOR.0, -0.38), stripe(DOOR.1, -0.38), stripe(DOOR.1, -0.3), stripe(DOOR.0, -0.3)], Vec3::Y, look(Finish::Hazard).hollow());
        self.bars(at(half + 0.02, shelf + 0.03, front), at(half + 0.02, shelf + 0.03, back), (0.06, 0.1), look(Finish::Hazard).hollow());
        for (x, low, high) in [(half, DECK, shelf), (out, shelf, ceiling)] {
            self.cells.push(Cell::of_box(at(-x, low, front) - CELL_SLACK, at(x, high, back) + CELL_SLACK));
        }
    }
}

/// Half the width of the way in's outline `s` at height `y`, none over its ceiling: where the wall round it begins.
fn over_the_way(s: &Station, y: f32) -> f32 {
    if y >= s.ceiling().y { 0.0 } else { s.half(y) }
}

/// The two steps up from the cabin, from side to side of the cockpit: people are held inside of that.
fn flight() -> Flight {
    let ((top, count, run), side) = (STEPS, PIT_SIDE);
    Flight { x: (-side, side), top, way: 1.0, low: DECK, high: STANDING, count, run }
}
