//! The troop ship's rooms (#983, `super`): their walls, floors, ceilings, ribs, stairs and steps as flat
//! faces, what of them holds a body, and the space they take up (where the game's own hull faces are cut
//! away). All of it is Reloaded's own: the game's ship has the hold at the ramp and nothing else inside.
//! The measures are the design's (#983's, approved by the product owner) but for what they asked for when they had
//! walked through the ship: half a metre more height in the crew room, steps down from the door of the hold, and behind
//! the back room an engine room with a balcony (`super::engine_room`). The walls and ceilings that follow the hull take
//! its shape from the player's own mesh (`Skin`).
//!
//! The ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::engine_room;
use crate::ship_rooms::clip::Cell;
use crate::ship_rooms::skin::{Skin, Stretches};
use crate::ship_rooms::walls::{Flight, Loft, Look, Station, Walls, CELL_SLACK, CLEAR, HEADROOM, OUT_OF_REACH, OVERHANG, OVER_A_JUMP, PAINT};

/// The main deck's height (m): of the galleries, the gunner's room and the landing behind the door. The hold's own floor is at 3.85.
pub const MAIN_DECK: f32 = 3.9;
/// The lower floor's (m): the back room's and, up to its machines, the engine room's, three steps under the door. As low as the
/// hull's belly lets it be with both the stairs and the walkway's steps on it: under the stairs' outer edge at their foot the skin
/// is at 3.50, and 10 cm lower the floor would end 60 cm nearer the middle there.
pub const LOWER_DECK: f32 = 3.5;
/// The upper deck's height (m): the crew room's and the balcony's floor. 2.8 m under the crew room's ceiling where the hull's roof
/// is lowest over it (`UPPER_CEILING`), so that the tallest of the game's people, the Seer Priest (2.74 m), has his head clear of it.
pub const UPPER_DECK: f32 = 8.3;
/// The same of its front part (m), the cockpit's floor and the crew room's up to DECK_STEP: the roof is higher over that, and the
/// hold under it stays as high as it was.
pub const COCKPIT_DECK: f32 = 8.8;
/// Where the upper deck steps up toward the nose (z), and the ceilings under it with it: over the top of the hold's slope, where its
/// landing begins (-3.26).
pub const DECK_STEP: f32 = -3.35;
/// The three steps there: how deep each is (m).
const DECK_STEPS: (usize, f32) = (3, 0.3);
/// How far under the upper deck's floor (m) the main deck's ceiling is, and how much farther the hold's.
pub(super) const BETWEEN: (f32, f32) = (0.1, 0.04);
/// How high the floor lies over the landing legs' wells (m), whose roofs reach 5.3 at the walls.
pub const OVER_WELL: f32 = 5.3;
/// The wells' half length along the ship (m): the floor is raised between -WELL and WELL.
const WELL: f32 = 3.42;
/// How far from the middle (m) the walls round the hold are as the rooms beside it see them: the hold's own faces are at 1.78.
const HOLD_WALL: f32 = 1.92;
/// Where those walls end at the nose (z), over the ramp.
const HOLD_FRONT: f32 = -13.67;
/// Where they end at the back room (z): its side of the wall with the door.
pub(super) const HOLD_BACK: f32 = 2.9;
/// The hold's own end wall (the game's, with the door in it).
pub(super) const HOLD_END: f32 = 2.77;
/// The door as it stands open: half its width, its foot and its top (the door's own in the game's
/// picture of it).
pub(super) const DOOR: (f32, f32, f32) = (0.77, 3.85, 7.81);

/// The stations along the ship (z) where the outline of the galleries beside the hold is taken from the hull (`Loft::main`).
const GALLERY: [f32; 17] = [-14.2, -13.5, -12.0, -10.5, -9.0, -7.5, -6.0, -5.2, -4.2, -3.45, -3.35, -2.4, -1.4, 0.0, 1.3, 2.6, 2.8];
/// The same for the gunner's room in the nose, up to its end wall.
const GUNNER: [f32; 5] = [-14.2, -15.5, -17.0, -18.5, NOSE];
/// Where that wall is (z).
pub(super) const NOSE: f32 = -19.8;
/// The same for the back room, up to where the hull narrows (`engine_room::FRONT`).
const BACK: [f32; 7] = [2.8, 3.4, 3.5, 4.2, 5.5, 6.4, engine_room::FRONT];
/// The same for the upper deck (`Loft::upper`).
const UPPER: [f32; 21] = [-12.05, -11.4, -10.4, -9.2, -8.0, -7.0, -6.1, -5.2, -4.4, DECK_STEP - DECK_STEPS.1, DECK_STEP - 0.1, DECK_STEP, -2.4, LOWEST.0, STAIRS_HEAD, LOWEST.1, 1.0, 2.6, 4.0, 5.5, engine_room::FRONT];
/// Between which two places along the ship (z) its roof is lowest: 11.15 to 11.18 from -1.8 to -1.2, over the crew room's middle.
const LOWEST: (f32, f32) = (-1.75, -0.75);
/// The upper deck's ceiling (z, height): under the hull's roof, which comes down to the windscreen and is lowest over the crew room's
/// middle (LOWEST), 5 cm over it. In front of that it is as high over the higher floor, and behind it climbs with the roof to the
/// balcony (`super::tests` checks it against the player's own hull).
const UPPER_CEILING: [(f32, f32); 9] = [(-12.05, 10.55), (-11.0, 10.93), (-10.0, 11.2), (-8.5, 11.4), (BULKHEAD, 11.6), (-3.2, 11.65), (LOWEST.0, 11.1), (LOWEST.1, 11.1), (engine_room::FRONT, 11.8)];
/// The main deck's ribs (m): how deep into a room they stand at its walls, how wide they are along the ship and how deep their
/// beams come down from the ceiling.
pub(super) const RIB: (f32, f32, f32) = (0.2, 0.22, 0.2);
/// The same of the galleries' ribs over the walkway where it goes over the well, 2.9 m under its ceiling.
const WELL_RIB: (f32, f32, f32) = (0.2, 0.22, 0.05);
/// The same of the upper deck's.
const UPPER_RIB: (f32, f32, f32) = (0.12, 0.18, 0.06);
/// Where the galleries' ribs are (z).
const GALLERY_RIBS: [f32; 6] = [-13.4, -10.5, -7.5, -4.7, -1.7, 1.6];
/// Where the gunner's room has its one (z).
const GUNNER_RIB: f32 = -17.0;
/// Where the back room has its one (z): between the foot of the walkway's steps and of the stairs, and the end of its wall.
const BACK_RIB: f32 = 5.95;
/// Where the upper deck's are (z): none under the lowest of the roof, where their beams would come down to a tall head.
const UPPER_RIBS: [f32; 4] = [-9.8, -3.9, 2.2, 5.0];

/// The left and the right side of the stairs to the upper deck (x).
const STAIRS: (f32, f32) = (1.97, 3.65);
/// Their foot on the lower floor (z). The flight lies as the design has it, 32 degrees steep and just over the edge of the well behind
/// it (5.31 at z 3.42); it begins and ends lower, with the two floors.
const STAIRS_FOOT: f32 = 6.35;
/// Their head on the upper deck (z).
const STAIRS_HEAD: f32 = -1.4;
/// How many treads they have.
const TREADS: usize = 19;
/// How fast (m a metre) what holds people on the stairs' right side comes in toward their foot, where the lower floor is narrower than
/// they are: whoever comes down along it is led in, and doesn't stop at a corner.
const LEAD_IN: f32 = 0.25;
/// The opening over the stairs in the upper deck's floor: its two sides and its back edge (its front edge
/// is the stairs' head).
const OPENING: (f32, f32, f32) = (HOLD_WALL, 3.8, 2.6);
/// Where the railings round it stand on the upper deck: the one beside it (x) and the one behind it (z).
pub(super) const RAILINGS: (f32, f32) = (1.82, 2.66);
/// The landing at the door, as high as the main deck and as wide as the hold's walls are apart: where its three steps down to the
/// lower floor begin (z), how many they are and how deep each is (m). It ends 1.3 m behind the door, so that nobody has to stop in that.
const LANDING: (f32, usize, f32) = (3.9, 3, 0.3);
/// The two sides (x) of the steps up to the left walkway, over the leg's well, and down again.
const STEPS: (f32, f32) = (-3.5, -1.93);
/// How many there are toward the nose, and how deep each is (m): the design's, 0.28 m high.
const STEPS_FRONT: (usize, f32) = (5, 0.31);
/// The same toward the tail, down to the lower floor: 0.26 m high, a little less steep.
const STEPS_BACK: (usize, f32) = (7, 0.3);
/// How far from the middle the highest of each begins (z, on either side of it).
const STEPS_TOP: f32 = 3.45;
/// Where the right gallery ends for people (z): the floor over the right leg's well goes on under the stairs, whose treads
/// come down to 2.3 m over it here, just over a head as high as Tex's.
const LEDGE_END: f32 = -0.4;
/// How far out from the middle people get on that ledge at the most (x). At its front the hull is wider and its wall runs at a slant,
/// which led whoever was pressed into it in a jump off the ledge's edge: he stepped up on that and was led off again, for good. Now he
/// comes to rest 0.3 m behind it. The way up onto the ledge is between this and the barrels (`super::props`).
const LEDGE_SIDE: f32 = 4.2;
/// How far over that ledge's floor (m) what stops people under its front edge reaches. Whoever is in over an edge with his feet just a
/// step under the floor, at the top of his jump, has it farther than that over them a few frames later where the ship's nose is down and the
/// floor rises before him: he fell through it, to the ground under the ship. A dash up 6 degrees loses 9 cm that way at the most.
const LEDGE_SILL: f32 = 0.15;
/// Where the wall between the crew room and the cockpit is (z).
pub(super) const BULKHEAD: f32 = -7.0;
/// Its doorway (m): half its width, and its height, with its frame up to the ceiling.
const DOORWAY: (f32, f32) = (0.65, 2.65);
/// The opening in the crew room's rear wall, to the balcony (m): the same.
pub(super) const REAR_OPENING: (f32, f32) = (1.9, 2.95);
/// How thick (m) that wall is.
pub(super) const REAR_WALL: f32 = 0.2;
/// How high the front end of the cockpit's dash is (m): the foot of the windscreen.
const DASH_END: f32 = 9.5;
/// The beam across the hold where its ceiling steps down (m): how wide it is along the ship and how far it comes down under the
/// lower part.
const HOLD_BEAM: (f32, f32) = (0.24, 0.2);
/// Where it ends (z), and the step in the ceiling is: in every ceiling of the main deck, 5 cm in front of the edge the deck over it
/// steps down at.
pub(super) const HOLD_STEP: f32 = DECK_STEP - 0.05;

/// A section of the game's console wall that stands along both side walls of a room, or something else with its back to one of them
/// (`super::props` puts the pieces there), and what closes it off to the hull's wall behind it, which leans, bulges or runs at a slant
/// (`Rooms::closed_off`). Where they stand is Reloaded's own.
#[derive(Clone, Copy, Debug)]
pub(super) struct Section {
    /// from where to where it reaches along the ship (z)
    pub z: (f32, f32),
    /// how far from the middle (x) the front of its wall is
    pub front: f32,
    /// how far (m) its desks stand out in front of that; 0 for a cabinet, which is flat
    pub desk: f32,
    /// the deck it stands on (y), and how high it is (m)
    pub foot: f32,
    pub high: f32,
    /// how far (m) its top leans back to the wall, and over how much of its height, and how deep what is let into it is: of the bunks' back
    pub lip: (f32, f32),
    pub recess: f32,
}

/// One that is upright and flat from its foot to its top, as all but the bunks are.
pub(super) const UPRIGHT: Section = Section { z: (0.0, 0.0), front: 0.0, desk: 0.0, foot: 0.0, high: 0.0, lip: (0.0, 0.0), recess: 0.0 };

/// The galleries' cabinet, between the lockers behind the front rib: against the hull's wall, which is upright there up to 2.7 m over the
/// deck, as high as the cabinet is.
pub(super) const GALLERY_CABINET: Section = Section { z: (-10.34, -9.17), front: 4.82, foot: MAIN_DECK, high: 2.75, ..UPRIGHT };
/// The cockpit's consoles beside the passengers' seats, three quarters as big as in the game: higher ones would have to stand nearer the
/// seats, as the hull leans in over them. Nobody gets between them and the seats, nor did he before they stood there (`super::props`).
pub(super) const COCKPIT_CONSOLES: Section = Section { z: (-9.42, -7.72), front: 2.6, desk: 0.13, foot: COCKPIT_DECK, high: 1.45, ..UPRIGHT };
/// The back of the two lockers in front in each gallery. The wall leans in over them toward the nose, where their tops reach into it, and is up
/// to 0.38 m behind them lower down.
pub(super) const LOCKERS_BACK: Section = Section { z: (-13.05, -10.85), front: 4.52, foot: MAIN_DECK, high: 2.72, ..UPRIGHT };
/// The same of the crew room's, in its corner beside the opening to the balcony: their top is at the wall, which is 0.14 m behind their foot.
pub(super) const CREW_LOCKERS_BACK: Section = Section { z: (6.1, 6.81), front: 3.764, foot: UPPER_DECK, high: 2.01, ..UPRIGHT };
/// The panel that the crew room's bunks have at their back, those on its higher floor and those on the lower one: as in the game its top leans
/// back to the wall, and meets it at its front end. The hull leans in over them, so that it is 0.5 to 1.2 m behind the panel's foot, and in
/// front it runs at a slant, 0.4 m farther out at the bunks' rear end. What is let into the panel, its lights, goes back 9 cm.
pub(super) const BUNKS_BACK: [Section; 2] = [
    Section { z: (-6.84, -3.56), front: 2.704, desk: 0.0, foot: COCKPIT_DECK, high: 1.704, lip: (0.216, 0.122), recess: 0.091 },
    Section { z: (-1.09, 2.19), front: 3.404, desk: 0.0, foot: UPPER_DECK, high: 1.704, lip: (0.216, 0.122), recess: 0.091 },
];
/// The cabinets beside the doorway between the cockpit and the crew room, and those behind the gunner's desk: from where to where they reach
/// on each side of the middle (x), and how high they are (m).
pub(super) const DOORWAY_CABINETS: ((f32, f32), f32) = ((0.85, 2.02), 2.01);
/// See `DOORWAY_CABINETS`.
pub(super) const GUNNER_CABINETS: ((f32, f32), f32) = ((1.03, 1.97), 1.61);
/// How thick (m) the boards are that such a cabinet is mounted on, and those that close a section off.
pub(super) const BOARD: f32 = 0.05;

/// Which of the ship's lamps light a face (`super::props::lamps`). A lamp casts no shadow (none does in
/// the game), so each space has its own, or they would shine through the decks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Room {
    /// the game's own hold at the ramp
    Hold,
    /// the galleries beside it, the gunner's room, the back room and the engine room with its balcony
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

/// The main deck's floor at `z` beside the hold and behind it: raised over the legs' wells, and lower behind them.
fn main_floor(z: f32) -> f32 {
    match z {
        z if z.abs() < WELL => OVER_WELL,
        z if z > 0.0 => LOWER_DECK,
        _ => MAIN_DECK,
    }
}

/// The upper deck's floor at `z`, but for the steps between its two parts.
pub(super) fn upper_floor(z: f32) -> f32 {
    if z < HOLD_STEP { COCKPIT_DECK } else { UPPER_DECK }
}

/// The main deck's ceiling at `z`, under the upper deck's floor: it steps down where the higher part of that ends. It comes down with
/// the hull's roof at the nose.
fn main_ceiling(z: f32) -> f32 {
    upper_floor(z) - BETWEEN.0
}

/// The hold's ceiling in front of its step (`HOLD_STEP`) and behind it: under the upper deck, and over its door (7.81). The game's
/// own is at 9.42.
pub(super) fn hold_ceilings() -> [f32; 2] {
    [COCKPIT_DECK, UPPER_DECK].map(|floor| floor - BETWEEN.0 - BETWEEN.1)
}

/// How high (y) a wall stands at `z` that nobody in the galleries or the back room gets over in a jump.
pub(super) fn over_jump(z: f32) -> f32 {
    main_ceiling(z) - OUT_OF_REACH
}

/// The upper deck's ceiling at `z` (`UPPER_CEILING`).
pub(super) fn upper_ceiling(z: f32) -> f32 {
    let t = &UPPER_CEILING;
    let k = t.windows(2).position(|w| z <= w[1].0).unwrap_or(t.len() - 2);
    let (a, b) = (t[k], t[k + 1]);
    a.1 + (b.1 - a.1) * ((z - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
}

/// The floor on which what is at `at` (x, z) stands, in the upper deck's rooms or the lower ones.
pub(super) fn floor_at(room: Room, at: Vec2) -> f32 {
    match room {
        Room::Upper => upper_floor(at.y),
        _ if at.y >= engine_room::FRONT => engine_room::floor_at(at),
        _ if at.x.abs() < HOLD_WALL && at.y < LANDING.0 => MAIN_DECK,
        _ => main_floor(at.y),
    }
}

impl Loft {
    /// A room of the main deck: at each of `stations`, the walls 0.3 m inside the hull's outer skin (the
    /// least within half a metre along) and 0.1 m inside a leg's well, at most `widest` each side; close
    /// heights near the floor (`low`), where the hull bulges, then even ones to the ceiling (the main deck's or
    /// `ceiling`, or 0.3 m under where the hull is still `under` m wide each side). Under the main deck's height only
    /// the 0.1 m: the belly is there, and the room needs its width.
    fn main(skin: &Skin, stations: &[f32], low: [f32; 4], ceiling: f32, under: f32, widest: f32) -> Loft {
        /// Where the even heights begin (y).
        const EVEN: f32 = MAIN_DECK + 1.7;
        let outline = |&z: &f32| {
            let top = (skin.top(z, under, 0.5, 5.0) - 0.3).min(ceiling).min(main_ceiling(z));
            let heights = low.into_iter().chain((0..4).map(|k| EVEN + (top - EVEN) * k as f32 / 3.0));
            let wall = heights.map(|y| y.max(main_floor(z))).map(|y| {
                let (outer, inner) = (if y < MAIN_DECK { f32::MAX } else { skin.far(y, z, 0.5) - 0.3 }, skin.near(y, z, 0.1) - 0.1);
                Vec2::new(outer.min(inner).min(widest).max(0.2), y)
            }).collect();
            Station { z, wall }
        };
        Loft(stations.iter().map(outline).collect()).inside(skin)
    }

    /// The upper deck: the walls 0.12 m inside the hull's outer skin (the least within 0.3 m along), 0.9 to
    /// 3.9 m from the middle, at the lower part's floor and at six even heights from the higher part's up to its own ceiling.
    fn upper(skin: &Skin, stations: &[f32]) -> Loft {
        let outline = |&z: &f32| {
            let even = (0..6).map(|k| COCKPIT_DECK + (upper_ceiling(z) - COCKPIT_DECK) * k as f32 / 5.0);
            Station { z, wall: std::iter::once(upper_floor(z)).chain(even).map(|y| Vec2::new((skin.far(y, z, 0.3) - 0.12).clamp(0.9, 3.9), y)).collect() }
        };
        Loft(stations.iter().map(outline).collect()).inside(skin)
    }
}

/// What the rooms' faces are drawn with: the space whose lamps light one, and its finish.
pub type Paint = (Room, Finish);
/// The rooms (`Rooms::of`).
pub type Rooms = Walls<Paint>;

/// How a face of `room` is made that is drawn in `finish`: from its front, and solid.
pub(super) fn look(finish: Finish, room: Room) -> Look<Paint> {
    Look::new((room, finish))
}

/// How the walls of `room` are, strip by strip from the floor up: the hold's own walls' picture, strip `trim` the hull's trim's.
pub(super) fn walls_of(room: Room, trim: usize) -> impl Fn(usize) -> Look<Paint> {
    move |i| look(if i == trim { Finish::Trim } else { Finish::Wall }, room).large()
}

impl Rooms {
    /// The rooms inside a hull of this skin (`Ship::build` has its three stretches).
    pub fn of(skin: &Stretches) -> Rooms {
        let (mut r, hull) = (Rooms::default(), skin.at(0.0));
        let gallery = Loft::main(hull, &GALLERY, [0.0, 0.28, 0.5, 0.8].map(|h| MAIN_DECK + h), f32::MAX, 2.0, 4.9);
        let gunner = Loft::main(hull, &GUNNER, [0.0, 0.28, 0.5, 0.8].map(|h| MAIN_DECK + h), 7.0, 1.5, 3.6);
        let back = Loft::main(hull, &BACK, [0.0, 0.25, 0.7, 1.2].map(|h| LOWER_DECK + h), f32::MAX, 0.5, 4.9);
        let upper = Loft::upper(hull, &UPPER);
        r.galleries(&gallery);
        r.round_the_hold();
        r.gunners_room(&gallery, &gunner);
        r.back_room(&back);
        r.stairs(&gallery, &back, &upper);
        r.walkway(&gallery, &back);
        r.upper_deck(&upper);
        r.cockpit_front(hull, &upper);
        r.engine_room(skin, &back);
        r
    }

    /// The galleries along both sides of the hold: walls, floors, ceilings (open over the stairs), ribs and
    /// what their cabinets stand in.
    fn galleries(&mut self, loft: &Loft) {
        let (room, wall, plate) = (Room::Main, look(Finish::Wall, Room::Main).large(), look(Finish::Plate, Room::Main));
        self.walls(loft, walls_of(room, 3));
        for (k, (a, b)) in loft.pairs().enumerate() {
            // (the first two stations are in front of the hold, where the two galleries meet)
            let from = if k == 0 { 0.0 } else { HOLD_WALL };
            for side in [1.0, -1.0] {
                self.floor(a, b, side, from, plate);
                self.cell(a, b, side, HOLD_WALL);
                self.over_the_stairs(a, b, side, from, true, wall);
            }
        }
        // (the passage in front of the hold, up to its front wall)
        let front = loft.at(HOLD_FRONT);
        self.cells.push(Cell::of_box(Vec3::new(-HOLD_WALL, MAIN_DECK - CELL_SLACK, loft.0[0].z), Vec3::new(HOLD_WALL, front.ceiling().y, HOLD_FRONT)));
        for z in GALLERY_RIBS {
            // (no beam across the stairs' opening)
            let from = if z > HOLD_FRONT { HOLD_WALL } else { 0.0 };
            let beams = [(-1.0, from), (1.0, from)];
            self.rib(loft, z, if z.abs() < WELL { WELL_RIB } else { RIB }, look(Finish::Dark, room), if z > STAIRS_HEAD && z < OPENING.2 { &beams[..1] } else { &beams });
        }
        // (the right one goes on under the stairs, `stairs`. Over its well the left one is no wider than its steps: the hull is, by 1.3 m
        // at both ends of the raised floor, and a jump pressed a body into the corner between its wall there and the one across that
        // floor's end, `walkway`, where the two held it)
        for (side, end, out) in [(-1.0, GALLERY[GALLERY.len() - 1], -STEPS.0), (1.0, LEDGE_END, LEDGE_SIDE)] {
            self.hold_along(loft, side, (GALLERY[0], -STEPS_TOP), &GALLERY_RIBS, (RIB.0, RIB.1));
            self.hold_within(loft, side, (-STEPS_TOP, end), &GALLERY_RIBS, (RIB.0, RIB.1), (out, f32::MAX));
        }
        for s in [GALLERY_CABINET, LOCKERS_BACK] {
            self.closed_off(loft, &s, room);
        }
    }

    /// `closed_off` for what stands on `side` of a room alone.
    fn closed_off_on(&mut self, side: f32, loft: &Loft, s: &Section, room: Room) {
        let mut both = Rooms::default();
        both.closed_off(loft, s, room);
        self.faces.extend(both.faces.into_iter().filter(|f| f.points[0].x * side > 0.0));
    }

    /// Adds what closes a section of the console wall off to the walls behind it, on both sides of a room: a board at each of its ends,
    /// its front edge along the desk and the keys on it, one over it, and behind a cabinet one that it is mounted on. The same behind
    /// whatever else has its back to the wall. (The one behind the bunks stops what passes between the beds: their own surface has no panel.)
    pub(super) fn closed_off(&mut self, loft: &Loft, s: &Section, room: Room) {
        /// How high a desk of it is and where its keys end, as shares of its height: 0.81 and 1.08 of 2.01 m.
        const DESK: (f32, f32) = (0.403, 0.537);
        /// How far (m) the one over it goes on into the wall, which isn't straight between the two ends.
        const INTO: f32 = 0.03;
        let (look, top) = (look(Finish::Trim, room), s.foot + s.high);
        let [desk, keys] = [DESK.0, DESK.1].map(|share| s.foot + s.high * share);
        let lip = top - s.lip.1;
        let front = |y: f32| s.front - s.desk * ((keys - y) / (keys - desk)).clamp(0.0, 1.0) + s.lip.0 * ((y - lip) / s.lip.1.max(1e-3)).clamp(0.0, 1.0);
        let ends = (s.z.0 - BOARD, s.z.1 + BOARD);
        for (from, to) in [(ends.0, s.z.0), (s.z.1, ends.1)] {
            for (z, toward) in [(from, Vec3::NEG_Z), (to, Vec3::Z)] {
                let wall = loft.at(z);
                self.across(z, (s.foot, top), wall.wall.iter().map(|p| p.y).chain([desk, keys, lip]), (front, |y| wall.half(y).max(front(y))), toward, look);
            }
        }
        // (their front edges, and the whole front of a cabinet, or what is behind the recess in one)
        let fronts = if s.desk > 0.0 || s.recess > 0.0 { vec![(ends.0, s.z.0), (s.z.1, ends.1)] } else { vec![ends] };
        let strips = fronts.into_iter().flat_map(|along| [(s.foot, desk), (desk, keys), (keys, lip), (lip, top)].map(|y| (along, y, 0.0)));
        for ((from, to), (low, high), behind) in strips.chain((s.recess > 0.0).then_some((s.z, (s.foot, lip), s.recess))) {
            for side in [1.0, -1.0] {
                let at = |y: f32, z: f32| Vec3::new(side * (front(y) + behind), y, z);
                self.face(&[at(low, from), at(low, to), at(high, to), at(high, from)], Vec3::X * -side, look);
            }
        }
        let back = |z: f32| loft.at(z).half(top).max(front(top)) + INTO;
        for side in [1.0, -1.0] {
            let at = |x: f32, z: f32| Vec3::new(side * x, top, z);
            // (its underside too: over a desk there is a recess, and without the game's piece all of it is open)
            for toward in [Vec3::Y, Vec3::NEG_Y] {
                self.face(&[at(front(top), ends.0), at(front(top), ends.1), at(back(ends.1), ends.1), at(back(ends.0), ends.0)], toward, look);
            }
        }
    }

    /// Adds the board that a cabinet is mounted on, on a wall across the ship at `z` that faces `way` (1 to the tail, -1 to the nose), on
    /// `side` of the middle.
    fn board(&mut self, ((from, to), high): ((f32, f32), f32), (z, way): (f32, f32), side: f32, foot: f32, room: Room) {
        // (a hair off the wall, which can be seen from behind)
        let at = |x: f32, y: f32, out: f32| Vec3::new(side * x, foot + y, z + way * out);
        self.slab(at(from, 0.0, PAINT), at(to, high, BOARD), look(Finish::Trim, room));
    }

    /// Adds the strip of a deck's ceiling (`up`) or floor on `side` between two stations, from `from` m from the middle to the wall,
    /// but for the opening the stairs go up through.
    fn over_the_stairs(&mut self, a: &Station, b: &Station, side: f32, from: f32, up: bool, look: Look<Paint>) {
        let beside = side > 0.0 && a.z >= STAIRS_HEAD - 0.01 && b.z <= OPENING.2 + 0.01;
        if beside {
            if from < OPENING.0 {
                self.strip(a, b, side, (from, Some(OPENING.0)), up, look);
            }
            self.strip(a, b, side, (OPENING.1, None), up, look);
        } else {
            self.strip(a, b, side, (from, None), up, look);
        }
    }

    /// The walls round the hold as the galleries and the back room see them, with the frame of the open
    /// door; the wall is 0.14 m thick at the sides, 0.13 m at the door. In it, the beam where its ceiling steps down.
    fn round_the_hold(&mut self) {
        let wall = look(Finish::Wall, Room::Main).large();
        let trim = look(Finish::Trim, Room::Main);
        let hazard = look(Finish::Hazard, Room::Main);
        let (half, foot, top) = DOOR;
        // (as high as the ceiling beside it: it steps down between two of the galleries' stations)
        let (step, high, low) = ([DECK_STEP - 0.1, DECK_STEP], main_ceiling(HOLD_FRONT), main_ceiling(HOLD_BACK));
        for side in [1.0, -1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
            self.face(&[at(HOLD_WALL, MAIN_DECK, HOLD_FRONT), at(HOLD_WALL, MAIN_DECK, step[0]), at(HOLD_WALL, high, step[0]), at(HOLD_WALL, high, HOLD_FRONT)], Vec3::X * side, wall);
            self.face(&[at(HOLD_WALL, MAIN_DECK, step[0]), at(HOLD_WALL, MAIN_DECK, step[1]), at(HOLD_WALL, low, step[1]), at(HOLD_WALL, high, step[0])], Vec3::X * side, wall);
            self.face(&[at(HOLD_WALL, MAIN_DECK, step[1]), at(HOLD_WALL, MAIN_DECK, HOLD_BACK), at(HOLD_WALL, low, HOLD_BACK), at(HOLD_WALL, low, step[1])], Vec3::X * side, wall);
            self.face(&[at(half, foot, HOLD_BACK), at(HOLD_WALL, foot, HOLD_BACK), at(HOLD_WALL, top, HOLD_BACK), at(half, top, HOLD_BACK)], Vec3::Z, trim);
            self.face(&[at(half, foot, HOLD_END), at(half, foot, HOLD_BACK), at(half, top, HOLD_BACK), at(half, top, HOLD_END)], Vec3::X * -side, hazard);
        }
        self.face(&[Vec3::new(-HOLD_WALL, MAIN_DECK, HOLD_FRONT), Vec3::new(HOLD_WALL, MAIN_DECK, HOLD_FRONT), Vec3::new(HOLD_WALL, high, HOLD_FRONT), Vec3::new(-HOLD_WALL, high, HOLD_FRONT)], Vec3::NEG_Z, wall);
        self.face(&[Vec3::new(-HOLD_WALL, top, HOLD_BACK), Vec3::new(HOLD_WALL, top, HOLD_BACK), Vec3::new(HOLD_WALL, low, HOLD_BACK), Vec3::new(-HOLD_WALL, low, HOLD_BACK)], Vec3::Z, trim);
        self.face(&[Vec3::new(-half, top, HOLD_END), Vec3::new(half, top, HOLD_END), Vec3::new(half, top, HOLD_BACK), Vec3::new(-half, top, HOLD_BACK)], Vec3::NEG_Y, hazard);
        // (the sill: from the hold's floor, which ends at its end wall, up to the landing, 5 cm higher)
        self.face(&[Vec3::new(-half, foot, HOLD_END - 0.05), Vec3::new(half, foot, HOLD_END - 0.05), Vec3::new(half, MAIN_DECK, HOLD_END + 0.02), Vec3::new(-half, MAIN_DECK, HOLD_END + 0.02)], Vec3::Y, look(Finish::Plate, Room::Main));
        // (the way through the door, out of the end wall)
        self.cells.push(Cell::of_box(Vec3::new(-half, foot + 0.01, HOLD_END - 0.1), Vec3::new(half, top, HOLD_BACK + 0.1)));
        // (the hold's walls are at 1.78: its ends go a little into them)
        let ([over, under], (wide, deep)) = (hold_ceilings(), HOLD_BEAM);
        self.slab(Vec3::new(-1.79, under - deep, HOLD_STEP - wide), Vec3::new(1.79, over + 0.01, HOLD_STEP), look(Finish::Dark, Room::Hold));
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
        let last = &loft.0[loft.0.len() - 1];
        self.end(last, Vec3::Z, wall);
        for side in [1.0, -1.0] {
            self.board(GUNNER_CABINETS, (last.z, 1.0), side, MAIN_DECK, room);
        }
    }

    /// The back room behind the door: the raised floors' ends on both sides of the door, the landing in front of it with its steps
    /// down, and a level floor behind them, as far as the engine room.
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
        self.cells.push(Cell::of_box(Vec3::new(-HOLD_WALL, LOWER_DECK - CELL_SLACK, HOLD_BACK), Vec3::new(HOLD_WALL, main_ceiling(level), level)));
        let steps = Flight { x: (-HOLD_WALL, HOLD_WALL), top: LANDING.0, way: 1.0, low: LOWER_DECK, high: MAIN_DECK, count: LANDING.1, run: LANDING.2 };
        self.face(&[Vec3::new(-HOLD_WALL, MAIN_DECK, HOLD_END + 0.01), Vec3::new(HOLD_WALL, MAIN_DECK, HOLD_END + 0.01), Vec3::new(HOLD_WALL, MAIN_DECK, steps.top), Vec3::new(-HOLD_WALL, MAIN_DECK, steps.top)], Vec3::Y, plate);
        self.flight(&steps, plate.hollow(), look(Finish::Hazard, room).hollow());
        let [left, right] = [-HOLD_WALL, HOLD_WALL].map(|x| steps.slope(x));
        for k in 0..2 {
            self.face(&[left[k], right[k], right[k + 1], left[k + 1]], Vec3::Y, Look::unseen());
        }
        for side in [1.0, -1.0] {
            let x = side * HOLD_WALL;
            self.face(&[Vec3::new(x, MAIN_DECK, HOLD_BACK), Vec3::new(x, MAIN_DECK, level), Vec3::new(x, OVER_WELL, loft.0[1].z), Vec3::new(x, OVER_WELL, HOLD_BACK)], Vec3::X * -side, look(Finish::Trim, room));
        }
        // (the landing's side under the stairs, and what stops there under its steps; the walkway's steps close the other)
        let side = |y: f32, z: f32| Vec3::new(HOLD_WALL, y, z);
        self.face(&[side(LOWER_DECK, level), side(LOWER_DECK, steps.top), side(MAIN_DECK, steps.top), side(MAIN_DECK, level)], Vec3::X, look(Finish::Trim, room));
        self.face(&[side(LOWER_DECK, steps.top), right[0], right[1], side(MAIN_DECK, steps.top)], Vec3::X, Look::unseen());
        // (the left one's edge can be stepped off)
        let edge = |x: f32| [Vec3::new(x, OVER_WELL, HOLD_BACK), Vec3::new(x, OVER_WELL, level)];
        let (wall_side, room_side) = (edge(-HOLD_WALL), edge(OVERHANG - HOLD_WALL));
        self.face(&[wall_side[0], room_side[0], room_side[1], wall_side[1]], Vec3::Y, Look::unseen());
        self.rib(loft, BACK_RIB, RIB, look(Finish::Dark, room), &[(1.0, 0.0), (-1.0, 0.0)]);
        // (on the left as wide as the walkway over the well, `galleries`; on the right from the stairs on; from the last of its stations
        // but one the engine room's lead in to its narrower ones)
        let end = BACK[BACK.len() - 2];
        self.hold_within(loft, -1.0, (BACK[0], STEPS_TOP), &[BACK_RIB], (RIB.0, RIB.1), (-STEPS.0, f32::MAX));
        self.hold_along(loft, -1.0, (STEPS_TOP, end), &[BACK_RIB], (RIB.0, RIB.1));
        self.hold_along(loft, 1.0, (STAIRS_FOOT, end), &[BACK_RIB], (RIB.0, RIB.1));
    }

    /// The stairs from the back room up to the upper deck, along the hold's right side: treads with a
    /// painted edge, stringers, a rail on each side, and the edges of the opening they come up through. A
    /// body walks on a slope through the middles of the treads (the treads themselves would take it up
    /// 0.25 m at a time) and is held by the rails, and on the right by an upright wall inside the hull's.
    fn stairs(&mut self, gallery: &Loft, back: &Loft, upper: &Loft) {
        let (room, plate, hazard, trim) = (Room::Main, look(Finish::Plate, Room::Main).hollow(), look(Finish::Hazard, Room::Main).hollow(), look(Finish::Trim, Room::Main).hollow());
        let (left, right) = STAIRS;
        let (rise, run) = ((UPPER_DECK - LOWER_DECK) / TREADS as f32, (STAIRS_FOOT - STAIRS_HEAD) / TREADS as f32);
        // the height of the line through the treads' edges
        let line = |z: f32| LOWER_DECK + (STAIRS_FOOT - z) * rise / run;
        for k in 0..TREADS {
            let (front, back, y) = (STAIRS_FOOT - run * k as f32, STAIRS_FOOT - run * (k + 1) as f32, LOWER_DECK + rise * (k + 1) as f32);
            self.slab(Vec3::new(left, y - 0.07, front + 0.03), Vec3::new(right, y, back), plate);
            self.slab(Vec3::new(left - PAINT, y - 0.075, front + 0.035), Vec3::new(right + PAINT, y + 0.004, front - 0.05), hazard);
        }
        // (the right one ends a little over the floor: the belly is right under it)
        for (x, deep, foot) in [(left + 0.03, 0.4, LOWER_DECK), (right, 0.1, LOWER_DECK + 0.12)] {
            let at = |y: f32, z: f32| Vec3::new(x, y, z);
            let under = STAIRS_FOOT - 0.05 - deep * 0.9 - (foot - LOWER_DECK) * run / rise;
            self.face(&[at(foot, STAIRS_FOOT), at(LOWER_DECK + 0.3, STAIRS_FOOT), at(UPPER_DECK, STAIRS_HEAD), at(UPPER_DECK - deep, STAIRS_HEAD), at(foot, under)], Vec3::X, trim.sheet());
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
            // (toward the foot it leads in to where the lower floor's own wall holds them, which is nearer the middle)
            let x = x.min(back.at(STAIRS_FOOT).upright().0 + (STAIRS_FOOT - z) * LEAD_IN);
            let ceiling = if z <= OPENING.2 { over.ceiling().y } else { main_ceiling(z) };
            (x, (1..).map(|k| head + 0.1 * k as f32).take_while(|&y| y <= ceiling && half(y) >= x).last().unwrap_or(head))
        };
        for k in 0..TREADS {
            let [(a, a_top), (b, b_top)] = [k, k + 1].map(|k| STAIRS_FOOT - run * k as f32).map(|z| { let (x, top) = wall(z); (Vec3::new(x, line(z), z), top) });
            self.face(&[a, a.with_y(a_top), b.with_y(b_top), b], Vec3::NEG_X, Look::people());
        }
        // (and across where the ledge under the stairs gets too low, so that nobody gets in under them)
        let at = Vec3::new;
        self.hold(at(HOLD_WALL, OVER_WELL, LEDGE_END), at(gallery.at(LEDGE_END).upright().0, OVER_WELL, LEDGE_END), line(LEDGE_END));
        // (its front edge at the hull is closed off, past where people get on it, as beside the walkway's steps on the left)
        let front = -STEPS_TOP;
        self.hold(at(LEDGE_SIDE - OVERHANG, MAIN_DECK, front), at(gallery.at(front).upright().0, MAIN_DECK, front), over_jump(front));
        // (over the upright wall under the edge, `Walls::floor`)
        self.hold(at(HOLD_WALL, OVER_WELL - LEDGE_SILL, front + OVERHANG), at(LEDGE_SIDE, OVER_WELL - LEDGE_SILL, front + OVERHANG), OVER_WELL + LEDGE_SILL);
        // the slope: half a tread up at the foot, level with the deck half a tread before the head; as wide as the
        // opening, so nothing falls past the rails beside it
        let (near, far, back) = OPENING;
        let top = STAIRS_HEAD + run / 2.0;
        self.face(&[Vec3::new(near, LOWER_DECK + rise / 2.0, STAIRS_FOOT), Vec3::new(far, LOWER_DECK + rise / 2.0, STAIRS_FOOT), Vec3::new(far, UPPER_DECK, top), Vec3::new(near, UPPER_DECK, top)], Vec3::Y, Look::unseen());
        self.face(&[Vec3::new(near, UPPER_DECK, top), Vec3::new(far, UPPER_DECK, top), Vec3::new(far, UPPER_DECK, STAIRS_HEAD), Vec3::new(near, UPPER_DECK, STAIRS_HEAD)], Vec3::Y, Look::unseen());
        // the opening's edges
        let (lo, hi) = (main_ceiling(back), UPPER_DECK);
        let edge = look(Finish::Trim, room);
        let rim = |x: f32| [Vec3::new(x, lo, STAIRS_HEAD), Vec3::new(x, lo, back), Vec3::new(x, hi, back), Vec3::new(x, hi, STAIRS_HEAD)];
        self.face(&rim(near), Vec3::X, edge);
        self.face(&rim(far), Vec3::NEG_X, edge);
        let across = |y0: f32, z0: f32, z1: f32| [Vec3::new(near, y0, z0), Vec3::new(far, y0, z0), Vec3::new(far, hi, z1), Vec3::new(near, hi, z1)];
        self.face(&across(lo, STAIRS_HEAD, STAIRS_HEAD), Vec3::Z, edge);
        self.face(&across(lo, back, back), Vec3::NEG_Z, edge);
        self.cells.push(Cell::of_box(Vec3::new(near, lo - 0.05, STAIRS_HEAD), Vec3::new(far, hi + 0.05, back)));
        // the railings round the opening on the upper deck are props of the game's (`super::props`), which have no
        // collision of their own: a wall where they stand. They are 1 m high, but nobody gets over them: the ceiling leaves his
        // feet 0.8 to 1.1 m of a jump there, and whoever came down on top of one would have his head in it
        let (beside, behind) = RAILINGS;
        self.hold(at(beside, hi, STAIRS_HEAD), at(beside, hi, behind), hi + OVER_A_JUMP);
        self.hold(at(beside, hi, behind), at(upper.at(behind).upright().0, hi, behind), hi + OVER_A_JUMP);
        // (the ends of the stairs' left rail, a cross piece each, the upper one over to the railing and the lower one as high as a
        // jump: on the very plane of a wall as thin as that a body meets neither of its faces (OVERHANG), and would get in at its
        // end)
        self.hold(at(rail - 0.1, LOWER_DECK, STAIRS_FOOT), at(rail + 0.1, LOWER_DECK, STAIRS_FOOT), over_jump(STAIRS_FOOT));
        self.hold(at(beside, hi, STAIRS_HEAD), at(rail + 0.1, hi, STAIRS_HEAD), hi + OVER_A_JUMP);
    }

    /// The left gallery's steps up over the leg's well and down again, with a painted edge: five in front, and seven down to the lower
    /// floor behind. A body walks on a slope through their middles, as on the stairs. Between them and the hull's wall it can't get down:
    /// at the back there is less room than a body takes, and in front it would be shut in by the steps and the stores.
    fn walkway(&mut self, gallery: &Loft, back: &Loft) {
        let (room, plate, hazard) = (Room::Main, look(Finish::Plate, Room::Main).hollow(), look(Finish::Hazard, Room::Main).hollow());
        let left = STEPS.0;
        for (way, low, (count, run), loft) in [(1.0, LOWER_DECK, STEPS_BACK, back), (-1.0, MAIN_DECK, STEPS_FRONT, gallery)] {
            let steps = Flight { x: STEPS, top: way * STEPS_TOP, way, low, high: OVER_WELL, count, run };
            self.flight(&steps, plate, hazard);
            self.slab(Vec3::new(left + 0.02, OVER_WELL, way * 3.4 - 0.03), Vec3::new(left + 0.08, OVER_WELL + 1.0, way * 3.4 + 0.03), look(Finish::Hazard, room));
            // (on the right the slope ends over the wall the raised floor ends at beside the door)
            let (l, r) = (steps.slope(left), steps.slope(OVERHANG - HOLD_WALL));
            for k in 0..2 {
                self.face(&[l[k], r[k], r[k + 1], l[k + 1]], Vec3::Y, Look::unseen());
            }
            // (their two sides, which hold a body beside them where they are higher than its step)
            for (side, toward) in [(steps.slope(left + OVERHANG), Vec3::NEG_X), (steps.slope(-HOLD_WALL), Vec3::X)] {
                self.face(&[side[0], side[1], side[2], side[2].with_y(low)], toward, Look::unseen());
            }
            // (along them, and across to the hull at both ends, from a little inside that line: OVERHANG; there from the room's own
            // floor up, as the hull comes in under a raised one)
            let (top, foot) = (steps.top, steps.foot());
            self.hold(Vec3::new(left, low, top), Vec3::new(left, low, foot), over_jump(top));
            for s in [top, foot].map(|z| loft.at(z)) {
                self.hold(Vec3::new(left + OVERHANG, low, s.z), Vec3::new(-s.upright().0, low.max(s.floor().y), s.z), over_jump(s.z));
            }
        }
    }

    /// The upper deck: walls, ceiling, its floor in two heights with the steps between them, open over the stairs, ribs, the wall
    /// between the crew room and the cockpit with its doorway, and the rear wall with the opening to the balcony.
    fn upper_deck(&mut self, loft: &Loft) {
        let (room, plate, wall, hazard) = (Room::Upper, look(Finish::Plate, Room::Upper), look(Finish::Wall, Room::Upper).large(), look(Finish::Hazard, Room::Upper));
        self.walls(loft, walls_of(room, 3));
        let (count, run) = DECK_STEPS;
        let wide = loft.at(DECK_STEP).floor().x;
        let steps = Flight { x: (-wide, wide), top: DECK_STEP - run, way: 1.0, low: UPPER_DECK, high: COCKPIT_DECK, count, run };
        for (a, b) in loft.pairs() {
            for side in [1.0, -1.0] {
                self.strip(a, b, side, (0.0, None), true, wall);
                self.cell(a, b, side, 0.0);
                // (the highest of the steps is level with the front's floor and in its place)
                if b.z <= steps.top + 0.01 || a.z >= DECK_STEP - 0.01 {
                    self.over_the_stairs(a, b, side, 0.0, false, plate);
                }
            }
        }
        self.flight(&steps, plate.hollow(), hazard.hollow());
        let [left, right] = [-wide, wide].map(|x| steps.slope(x));
        for k in 0..2 {
            self.face(&[left[k], right[k], right[k + 1], left[k + 1]], Vec3::Y, Look::unseen());
        }
        for z in UPPER_RIBS {
            self.rib(loft, z, UPPER_RIB, look(Finish::Dark, room), &[(1.0, 0.0), (-1.0, 0.0)]);
        }
        // (people are held upright along the crew room's walls, which lean in over them: a jump would raise a head into them)
        self.hold_along(loft, -1.0, (BULKHEAD, engine_room::FRONT), &UPPER_RIBS, (UPPER_RIB.0, UPPER_RIB.1));
        self.hold_along(loft, 1.0, (BULKHEAD, STAIRS_HEAD), &UPPER_RIBS, (UPPER_RIB.0, UPPER_RIB.1));
        self.hold_along(loft, 1.0, (OPENING.2, engine_room::FRONT), &UPPER_RIBS, (UPPER_RIB.0, UPPER_RIB.1));
        let (cockpit, rear) = (&loft.at(BULKHEAD), &loft.0[loft.0.len() - 1]);
        self.with_a_doorway(cockpit, BULKHEAD, COCKPIT_DECK, DOORWAY, Vec3::Z, wall.sheet());
        self.frame(BULKHEAD, COCKPIT_DECK, DOORWAY, 0.12, hazard);
        // (a cabinet on each side of it in the cockpit, and in the crew room on the right, as the bunks are on the left)
        for (way, side) in [(-1.0, 1.0), (-1.0, -1.0), (1.0, 1.0)] {
            self.board(DOORWAY_CABINETS, (BULKHEAD, way), side, COCKPIT_DECK, room);
        }
        self.closed_off(loft, &COCKPIT_CONSOLES, room);
        for s in BUNKS_BACK.iter().chain([&CREW_LOCKERS_BACK]) {
            self.closed_off_on(-1.0, loft, s, room);
        }
        // (between those and that wall it is 0.7 m wide, too narrow for a body, and a jump pressed one in: people are kept out)
        let Section { z: (_, end), front, desk, .. } = COCKPIT_CONSOLES;
        for side in [1.0, -1.0] {
            let at = |z: f32| Vec3::new(side * (front - desk), COCKPIT_DECK, z);
            self.hold(at(end), at(BULKHEAD), upper_ceiling(BULKHEAD) - OUT_OF_REACH);
        }
        // (the rear wall's other side is the engine room's)
        self.with_a_doorway(rear, rear.z, UPPER_DECK, REAR_OPENING, Vec3::NEG_Z, wall);
        self.frame(rear.z + REAR_WALL / 2.0, UPPER_DECK, REAR_OPENING, REAR_WALL / 2.0 + 0.05, hazard);
        let (x, z) = (REAR_OPENING.0, rear.z);
        self.face(&[Vec3::new(-x, UPPER_DECK, z), Vec3::new(x, UPPER_DECK, z), Vec3::new(x, UPPER_DECK, z + REAR_WALL), Vec3::new(-x, UPPER_DECK, z + REAR_WALL)], Vec3::Y, plate);
    }

    /// Adds the wall across a room at `z`, as wide as its outline `s` there and from the deck at `floor` (y) to its ceiling, with a
    /// doorway in its middle: `half` wide each side and `high`.
    fn with_a_doorway(&mut self, s: &Station, z: f32, floor: f32, (half, high): (f32, f32), toward: Vec3, look: Look<Paint>) {
        let (lintel, corners) = (floor + high, || s.wall.iter().map(|p| p.y));
        self.across(z, (floor, lintel), corners(), (|_| half, |y| s.half(y)), toward, look);
        self.across(z, (lintel, s.ceiling().y), corners(), (|_| 0.0, |y| s.half(y)), toward, look);
    }

    /// Adds the frame round such a doorway, `thick` to each side of `z`.
    fn frame(&mut self, z: f32, floor: f32, (half, high): (f32, f32), thick: f32, look: Look<Paint>) {
        /// How wide it is round the opening (m).
        const WIDE: f32 = 0.14;
        let (lintel, at) = (floor + high, |x: f32, y: f32, dz: f32| Vec3::new(x, y, z + dz));
        for side in [1.0, -1.0] {
            self.slab(at(side * half, floor, -thick), at(side * (half + WIDE), lintel, thick), look);
        }
        self.slab(at(-half - WIDE, lintel, -thick), at(half + WIDE, lintel + WIDE, thick), look);
    }

    /// The front of the cockpit: the base the pilot's consoles stand against, the shelf over it and the dash
    /// from there to the foot of the windscreen, in four strips, each as wide as the hull where it ends.
    fn cockpit_front(&mut self, skin: &Skin, loft: &Loft) {
        let room = Room::Upper;
        let s = &loft.0[0];
        // (the base's top, the shelf's front and the dash's strips: height, z, half width)
        let base = (COCKPIT_DECK + 0.6, s.z + 0.03, s.half(COCKPIT_DECK + 0.6));
        let edge = |y: f32, z: f32| (y, z, (skin.near(y, z, 0.05) - CLEAR).max(0.2));
        let shelf = edge(COCKPIT_DECK + 0.72, s.z - 0.35);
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
