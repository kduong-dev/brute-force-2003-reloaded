//! What stands in the Phoenix's rooms (#982, `super`): the game's own props, and the ship's lamps. Where each stands, its turn
//! and its size are the design's (#982's model), but for what people need to get past it (`props`); Reloaded's own. The meshes,
//! pictures and collision surfaces are the game's, read from the player's files when the ship is parked
//! (`crate::ship_rooms::furniture`), from other levels' archives than the one played.
//!
//! Nothing that can be picked up in the game stands in it as decoration (the product owner's rule): the design's guns, ammunition boxes
//! and medical kit are left out, and where its gun racks were there are two of the game's wall panels.
//!
//! Three things are otherwise than in the design by the product owner's wish: all the seats face the nose, and at the back of the hold,
//! where its bunks, lockers and generator stood, there are a shut door and a wall of consoles, as if the engine room lay behind it. Those
//! three stand farther forward for that, in the way into the hold.
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::rooms::{floor_at, Room, COCKPIT_DECK, DECK, DOOR, HOLD, PILOTS, REAR_BAY, SHELF, SIDE_BAYS, WAY_IN};
use super::Ship;
use crate::ship_rooms::furniture::{Furniture, Kind, Prop, Stock};
use crate::ship_rooms::kinds::{consoles, BARREL, BUNKS, CHAIR, CONSOLE, CRATE, DESKS_END, FUEL_CAN, GAS_CYLINDER, LAMP, LOCKERS, OPEN_PANEL, WALL_PANEL};
use crate::ship_rooms::seats::Seat;
use crate::ship_rooms::walls::OVER_A_JUMP;
use crate::ship_rooms::Lamp;

/// The generator in the hold, a prop that no other ship has.
const GENERATOR: Kind = Kind::new("generator", 0x1EBA_EB37, 0x1BFA_AF0D, &["e34"]);
/// The crate on the left shelf, twice as long as the others.
const LONG_CRATE: Kind = Kind::new("long crate", 0xE7C5_0F42, 0xFA4D_FF79, &["m08_a", "m08_b", "mp8"]).held();
/// The frame of the shut door at the back of the hold: one of the game's sliding doors (h_09f42ad8), whose leaves are pieces of their own
/// (`LEAVES`).
const DOOR_FRAME: Kind = Kind::new("door frame", 0x1C3D_F194, 0x101B_103B, &["m08_a", "e16", "e10"]);
/// That door's two leaves, shut: where the middle of the foot of each is from that of the frame's, in the game's size (m; the door's joints,
/// on which the game moves them apart). They overlap by a hand's breadth along the line they meet at.
pub const LEAVES: [(Kind, Vec3); 2] = [
    (Kind::new("left leaf", 0xF38F_F5C2, 0x1E92_0BFB, DOOR_FRAME.from), Vec3::new(-0.600, 0.176, -0.007)),
    (Kind::new("right leaf", 0xF0EF_82A8, 0x019A_7E3D, DOOR_FRAME.from), Vec3::new(0.801, 0.166, -0.007)),
];
/// The lamp over the door.
const WALL_LAMP: Kind = Kind::new("wall lamp", 0x1F6E_C4C0, 0xE40F_6198, &["m08_a", "e05", "mp8"]).held();
/// The ramp's switch (#1043): the middle of the lit square on the panel on the hold's left wall, which shows what the ramp does. Measured on the
/// game's mesh as it is put down (`super::tests`).
pub const SWITCH: Vec3 = Vec3::new(-1.454, -1.784, 4.155);
/// The upper edge of the four consoles before the pilots' seats and between them, which the pilots look out over: how high it is (y) and where (z).
/// Measured on the game's mesh as it is put down, which a test here does again.
pub const CONSOLE_TOPS: (f32, f32) = (-1.225, -9.999);
/// How deep the consoles of the game's console wall are put down against the game's: their desks 18 cm in front of our wall, their recess
/// 30 cm behind it.
const SHALLOW: f32 = 0.6;
/// How far (m) the middle of their depth is behind the front of the wall then.
const BEHIND: f32 = (4.56 - 4.46) * SHALLOW;

/// The ship's seats, all its chairs: the pilot's first, the left one of the two in the cockpit, and the copilot's beside it; then three a side in
/// the cabin, one behind the other. They all face the nose, 1.45 m from back to back in the cabin, for the knees. The pilots have their pedals
/// before their toes, and the front two in the cabin the step up to the cockpit.
pub const SEATS: [Seat; 8] = [
    Seat::new("pilot", (-PILOTS.0, COCKPIT_DECK, PILOTS.1), 90.0).toes(0.68),
    Seat::new("copilot", (PILOTS.0, COCKPIT_DECK, PILOTS.1), 90.0).toes(0.68),
    Seat::new("cabin, front left", (-2.2, DECK, -6.1), 90.0).toes(0.78),
    Seat::new("cabin, front right", (2.2, DECK, -6.1), 90.0).toes(0.78),
    Seat::new("cabin, middle left", (-2.2, DECK, -4.65), 90.0),
    Seat::new("cabin, middle right", (2.2, DECK, -4.65), 90.0),
    Seat::new("cabin, rear left", (-2.2, DECK, -3.2), 90.0),
    Seat::new("cabin, rear right", (2.2, DECK, -3.2), 90.0),
];

/// The rows of `props` as they are written down.
struct Rows(Vec<Prop<Room>>);

impl Rows {
    /// Adds one, standing.
    fn put(&mut self, kind: Kind, at: (f32, f32, f32), turn: f32, scale: f32) {
        self.sized(kind, at, turn, Vec3::splat(scale));
    }

    /// The same with a size along each of its own axes.
    fn sized(&mut self, kind: Kind, (x, y, z): (f32, f32, f32), turn: f32, scale: Vec3) {
        self.0.push(Prop { kind, at: Vec3::new(x, y, z), turn, roll: 0.0, scale, room: Room::Inside });
    }
}

/// Every prop of the ship. Between what stands along a side of the cabin and the rails round the ramp's opening, and in the way into the hold
/// between the bunks on the left and what is on the right, there is a metre for people: the seats stand 15 cm farther out than in the design
/// for that, the crates at the cabin's back are a little smaller and the bunks narrower. Before the door and the consoles at the back of the
/// hold the floor is free from wall to wall.
pub fn props() -> Vec<Prop<Room>> {
    let mut r = Rows(vec![]);
    // the seats
    for s in &SEATS {
        r.put(CHAIR, s.at.into(), s.turn, 1.0);
    }
    // the cabin: behind the seats lockers and a crate; a fuel can between the lockers and the last seat on the right
    for s in [1.0, -1.0] {
        r.put(LOCKERS, (s * 2.14, DECK, -1.85), 0.0, 0.62);
        r.put(CRATE, (s * 2.14, DECK, -0.75), 0.0, 0.44);
    }
    r.put(FUEL_CAN, (2.25, DECK, -2.47), 0.0, 0.9);
    // the cockpit: six consoles in front of the pilots' seats, the outer ones turned in. The four others stand right at the wall under the windows, a fifth
    // of a metre further from the seats than in the design: so their tops are at the foot of every pilot's view, and the big ones' knees have room
    for s in [1.0, -1.0] {
        for (x, z, turn) in [(PILOTS.0, -9.86, 0.0), (0.31, -9.86, 0.0), (1.57, -9.62, 12.0)] {
            r.put(CONSOLE, (s * x, COCKPIT_DECK, z), 90.0 - s * turn, 0.62);
        }
    }
    // the way into the hold: bunks along the left wall; on the right a gas cylinder, two barrels with a panel over them, lockers and a
    // generator; a fuel can behind the bunks
    r.sized(BUNKS, (-1.07, DECK, 1.85), 180.0, Vec3::new(0.6, 1.0, 1.0));
    r.put(FUEL_CAN, (-1.2, DECK, 3.85), 90.0, 1.0);
    r.put(GAS_CYLINDER, (1.3, DECK, 0.45), 0.0, 1.0);
    r.put(BARREL, (1.13, DECK, 1.0), 0.0, 1.0);
    r.put(BARREL, (1.13, DECK, 1.62), 40.0, 1.0);
    r.put(LOCKERS, (1.08, DECK, 2.36), 0.0, 0.7);
    r.put(GENERATOR, (0.98, DECK, 3.52), 90.0, 0.8);
    let (wall, up) = (WAY_IN.0 - 0.05, DECK + 1.4);
    r.put(WALL_PANEL.held(), (wall, up, 1.3), -90.0, 0.8);
    // the hold: two panels on the left wall, crates on the shelves
    r.put(WALL_PANEL.held(), (-wall, up, 4.5), 90.0, 0.8);
    r.put(OPEN_PANEL.held(), (-wall, up, 5.7), 90.0, 0.75);
    // (on a shelf nobody gets to one: placed by the middle, half their height over it)
    for z in [4.5, 5.8] {
        r.put(CRATE.held(), (2.2, SHELF.1 + 0.463, z), 90.0, 0.62);
    }
    r.put(LONG_CRATE, (-2.2, SHELF.1 + 0.463, 5.2), 90.0, 0.62);
    // at its back the door, 2.39 m high, its sill in the floor and half its frame's depth in the wall, a lamp over it, and the consoles
    let back = HOLD.0;
    let (sill, size) = (Vec3::new((DOOR.0 + DOOR.1) / 2.0, DECK - 0.073, back), Vec3::new((DOOR.1 - DOOR.0) / 4.1, 0.56, 0.36));
    r.sized(DOOR_FRAME, sill.into(), 0.0, size);
    for (leaf, at) in LEAVES {
        r.sized(leaf, (sill + at * size).into(), 0.0, size);
    }
    r.put(WALL_LAMP, ((DOOR.0 + DOOR.1) / 2.0, -0.55, back - 0.12), 180.0, 0.6);
    let ((left, right), (near, face)) = (REAR_BAY, SIDE_BAYS);
    r.sized(consoles(0.0, DESKS_END), ((left + right) / 2.0, DECK, back + BEHIND), 0.0, Vec3::new((right - left) / DESKS_END, 1.0, SHALLOW));
    r.sized(consoles(-DESKS_END, DESKS_END), (face + BEHIND, DECK, (near + back) / 2.0), 90.0, Vec3::new((back - near) / (2.0 * DESKS_END), 1.0, SHALLOW));
    for (x, y, z, turn, scale) in fixtures() {
        r.0.push(Prop { kind: LAMP, at: Vec3::new(x, y, z), turn, roll: 180.0, scale: Vec3::splat(scale), room: Room::Inside });
    }
    r.0
}

/// Where the lamps hang: the top of each (x, y, z), its turn and its size. The cabin's come down to 2.75 m over the floor, over the head of
/// the tallest (2.74 m); the design has the foremost pair 0.45 m farther to the nose, over the steps, where the Hunter Lord's head would be
/// in them. Those of the way into the hold come down to 2.05, out over what stands and hangs at its sides.
fn fixtures() -> Vec<(f32, f32, f32, f32, f32)> {
    let mut out = vec![];
    for s in [1.0, -1.0] {
        out.extend([-2.5, -4.9, -6.6].map(|z| (s * 1.6, -0.2, z, 0.0, 0.6)));
        out.extend([0.9, 2.4].map(|z| (s * 1.3, -0.92, z, 90.0, 0.5)));
    }
    out.extend([4.4, 5.9].map(|z| (0.0, 0.15, z, 0.0, 0.8)));
    out
}

/// Between which heights (y) walls keep people off what stands at a corner `at` (x, z) of it: from its floor to over a jump.
fn fence(at: Vec2) -> (f32, f32) {
    let floor = floor_at(at.y);
    (floor, floor + OVER_A_JUMP)
}

/// The ship's furniture put down in it, out of a stock of every kind in it (`props`).
pub fn furnish(stock: &Stock, ship: &Ship) -> Furniture<Room> {
    stock.furnish(&props(), ship.solid.iter().chain(&ship.blocker).map(|(t, _)| *t), |_, at| fence(at))
}

/// The rooms' warm light (linear), the design's.
const WARM: [f32; 3] = [1.0, 0.9, 0.75];
/// The cool light over the pilots and of their consoles, the design's.
const COOL: [f32; 3] = [0.7, 0.85, 1.0];

/// The ship's lamps: where the design has them, as far under the ceilings, and one more by the consoles at the back of the hold, whose light
/// it is. Their strengths against each other are the design's; altogether they are a fit to its pictures (bf_play's play_phoenix.rs
/// `INDOOR`).
pub fn lamps() -> Vec<Lamp<Room>> {
    let mut out = vec![];
    let mut put = |(x, y, z): (f32, f32, f32), colour: [f32; 3], strength: f32, range: f32| {
        out.push(Lamp { at: Vec3::new(x, y, z), colour: colour.map(|c| c * strength), range, room: Room::Inside });
    };
    for x in [1.6, -1.6] {
        put((x, -0.5, -2.5), WARM, 0.22, 6.0);
        put((x, -0.5, -5.0), WARM, 0.24, 6.0);
    }
    put((0.0, -0.5, -6.8), WARM, 0.26, 6.0);
    put((0.0, -0.5, -0.8), WARM, 0.2, 5.0);
    put((0.0, -1.0, 1.6), WARM, 0.22, 5.0);
    put((0.0, -0.1, 5.1), WARM, 0.33, 6.5);
    put((0.0, -0.7, -8.3), COOL, 0.13, 4.0);
    put((0.0, -1.9, -9.2), COOL, 0.07, 2.5);
    put((0.62, -1.9, 6.2), COOL, 0.13, 2.5);
    out
}
