//! What stands in the troop ship's rooms (#983, `super`): the game's own props, by archetype and by a
//! level that has it, and the ship's lamps. Where each stands, its turn and its size are the
//! design's (#983), Reloaded's own; the meshes, pictures and collision are read from the player's
//! files. The rows are what #984's loader needs to put one down.
//!
//! The ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::Vec3;

use super::rooms::{Room, MAIN_DECK, RAILINGS, UPPER_DECK};

/// A prop of the game's: what it is (for the log), its archetype, and the level it is read from. Between
/// them the rows name four archives, the fewest that have every prop: m08_a, m08_b, mp8 and e16.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    pub name: &'static str,
    pub archetype: u32,
    pub level: &'static str,
    /// placed by the middle of its height, not by its foot: a gun, held by a rack
    pub held: bool,
}

/// A prop that stands on its foot.
const fn kind(name: &'static str, archetype: u32, level: &'static str) -> Kind {
    Kind { name, archetype, level, held: false }
}

/// A gun, held by its middle.
const fn gun(name: &'static str, archetype: u32, level: &'static str) -> Kind {
    Kind { name, archetype, level, held: true }
}

const LOCKERS: Kind = kind("lockers", 0x1367_6F62, "m08_a");
const CRATE: Kind = kind("crate", 0x09A6_856D, "m08_a");
const AMMO_BOX: Kind = kind("ammo box", 0xFACD_768A, "mp8");
const AMMO_CASE: Kind = kind("ammo case", 0x0C5B_D1B6, "mp8");
const BARREL: Kind = kind("barrel", 0x1454_3A3B, "m08_a");
const CASE: Kind = kind("case", 0xE957_126C, "m08_a");
const FUEL_CAN: Kind = kind("fuel can", 0xE995_BC09, "m08_a");
const GAS_CYLINDER: Kind = kind("gas cylinder", 0x055C_0D49, "m08_a");
const CHAIR: Kind = kind("chair", 0xFBAD_6FBA, "mp8");
const DESK: Kind = kind("desk", 0x0704_86EC, "m08_a");
const TALL_CONSOLE: Kind = kind("tall console", 0x08E8_2F12, "e16");
const POWER_PLANT: Kind = kind("power plant", 0x1644_F656, "m08_a");
const WALL_PANEL: Kind = kind("wall panel", 0x0C31_8D44, "m08_a");
const RAILING: Kind = kind("railing", 0xFAAE_AABD, "m08_a");
const CONSOLE: Kind = kind("console", 0xE044_CD5B, "m08_b");
const TABLE: Kind = kind("table", 0xE436_8BD6, "m08_b");
const BUNKS: Kind = kind("bunks", 0xF9A8_0070, "m08_a");
const LAMP: Kind = kind("lamp", 0xF601_00B4, "mp8");
/// The guns on the racks, from the front rack's nose end to the back one's tail end.
const FRONT_RACK: [Kind; 5] = [gun("gun", 0x1507_1C7E, "m08_a"), gun("gun", 0xF6F5_7453, "m08_a"), gun("gun", 0xED07_5125, "m08_a"), gun("gun", 0x0D68_849C, "m08_a"), gun("gun", 0x1BE3_72D2, "m08_a")];
const BACK_RACK: [Kind; 5] = [gun("gun", 0xEA4F_72A1, "m08_b"), gun("gun", 0xEB9C_563A, "m08_a"), gun("gun", 0xE85E_5A79, "m08_a"), gun("gun", 0x1016_78EC, "m08_b"), gun("gun", 0xF6F5_7453, "m08_a")];

/// One prop put down.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub kind: Kind,
    /// where the middle of its foot goes: of the box round its drawn mesh (its middle for a gun)
    pub at: Vec3,
    /// how far it is turned about the upright (degrees, counterclockwise from above)
    pub turn: f32,
    /// how far it is rolled about its own x axis first (degrees): a gun stood muzzle up, a lamp hung
    pub roll: f32,
    /// its size along its own axes, before the roll and the turn
    pub scale: Vec3,
    pub room: Room,
}

/// The rows of `props` as they are written down.
struct Rows(Vec<Prop>);

impl Rows {
    /// Adds one, standing.
    fn put(&mut self, kind: Kind, room: Room, (x, y, z): (f32, f32, f32), turn: f32, scale: f32) {
        self.0.push(Prop { kind, at: Vec3::new(x, y, z), turn, roll: 0.0, scale: Vec3::splat(scale), room });
    }
}

/// Every prop of the ship.
pub fn props() -> Vec<Prop> {
    let mut r = Rows(vec![]);
    let (deck, up) = (MAIN_DECK, UPPER_DECK);
    // the galleries: lockers, crates with ammunition, two gun racks a side, stores before the well
    for s in [-1.0, 1.0] {
        for z in [-12.55, -11.35, -8.6] {
            r.put(LOCKERS, Room::Main, (s * 3.95, deck, z), 0.0, 1.0);
        }
        r.put(CRATE, Room::Main, (s * 3.75, deck, -6.35), 0.0, 0.95);
        r.put(AMMO_BOX, Room::Main, (s * 3.75, deck + 1.42, -6.5), 80.0, 1.0);
        r.put(AMMO_CASE, Room::Main, (s * 3.75, deck + 1.42, -6.05), 95.0, 1.0);
        for (rack, middle) in [(FRONT_RACK, -10.0), (BACK_RACK, -7.5)] {
            for (k, kind) in rack.into_iter().enumerate() {
                r.0.push(Prop { kind, at: Vec3::new(s * 4.32, deck + 0.98, middle + (k as f32 - 2.0) * 0.26), turn: 0.0, roll: -90.0, scale: Vec3::ONE, room: Room::Main });
            }
        }
        r.put(if s < 0.0 { BARREL } else { FUEL_CAN }, Room::Main, (s * 4.1, deck, -4.9), 90.0, 1.0);
        r.put(if s < 0.0 { CASE } else { GAS_CYLINDER }, Room::Main, (s * 4.2, deck, -5.3), 0.0, 1.0);
    }
    r.put(BARREL, Room::Main, (2.35, deck, -4.3), 0.0, 1.0);
    r.put(BARREL, Room::Main, (2.35, deck, -3.75), 50.0, 1.0);
    // the gunner's room: two seats a side, the gunner's, the long desk across the nose, ammunition
    for z in [-14.95, -16.15] {
        r.put(CHAIR, Room::Main, (-3.27, deck, z), 0.0, 1.0);
        r.put(CHAIR, Room::Main, (3.27, deck, z), 180.0, 1.0);
    }
    r.put(CHAIR, Room::Main, (0.0, deck, -17.4), 90.0, 1.0);
    r.put(DESK, Room::Main, (0.0, deck, -18.62), 90.0, 1.0);
    for s in [-1.0, 1.0] {
        r.put(CRATE, Room::Main, (s * 2.2, deck, -17.75), 0.0, 0.5);
        r.put(AMMO_BOX, Room::Main, (s * 2.2, deck + 0.75, -17.75), 70.0 * s, 1.0);
    }
    // the back room: the power plant in its middle, the tall console, a panel each side of the door
    r.put(POWER_PLANT, Room::Main, (0.0, deck, 5.75), 0.0, 0.36);
    r.put(TALL_CONSOLE, Room::Main, (-3.45, deck, 6.3), 270.0, 1.0);
    r.put(WALL_PANEL, Room::Main, (1.36, deck + 1.2, 2.98), 0.0, 0.8);
    r.put(WALL_PANEL, Room::Hold, (-1.3, deck + 1.2, 2.71), 180.0, 0.8);
    // the cockpit: the pilot's seat and two rows of two behind it, five consoles under the windscreen
    r.put(CHAIR, Room::Upper, (0.0, up, -10.7), 90.0, 1.0);
    for (s, z) in [(-1.4, -9.15), (1.4, -9.15), (-1.4, -7.9), (1.4, -7.9)] {
        r.put(CHAIR, Room::Upper, (s, up, z), 90.0, 1.0);
    }
    for x in [-1.18, -0.59, 0.0, 0.59, 1.18] {
        r.put(CONSOLE, Room::Upper, (x, up + 0.02, -11.72), 90.0 - 6.0 * x, 0.62);
    }
    // the crew room: bunks to port, stations to starboard, the map table, lockers, the railings round the
    // stairs' opening
    for z in [-4.95, 0.6] {
        r.put(BUNKS, Room::Upper, (-2.12, up, z), 180.0, 0.93);
    }
    for z in [3.05, 4.35, 5.65] {
        r.put(CONSOLE, Room::Upper, (2.35, up, z), 0.0, 0.92);
    }
    r.put(CHAIR, Room::Upper, (1.0, up, 4.35), 0.0, 1.0);
    r.put(TABLE, Room::Upper, (-0.75, up, 4.1), 90.0, 0.72);
    r.put(LOCKERS, Room::Upper, (-2.4, up, 6.2), 0.0, 0.74);
    for (at, turn, long) in [((RAILINGS.0, up, -1.2), 0.0, 0.45), ((RAILINGS.0, up, 0.8), 0.0, 0.45), ((2.62, up, RAILINGS.1), 90.0, 0.36)] {
        r.put(RAILING, Room::Upper, at, turn, 1.0);
        r.0.last_mut().expect("the railing just put").scale = Vec3::new(0.6, 0.7, long);
    }
    // the lamps, hung from the ceilings
    for (x, y, z, scale, room) in fixtures() {
        r.0.push(Prop { kind: LAMP, at: Vec3::new(x, y, z), turn: 0.0, roll: 180.0, scale: Vec3::splat(scale), room });
    }
    r.0
}

/// Where the lamps hang: the top of each (x, y, z), its size, its room.
fn fixtures() -> Vec<(f32, f32, f32, f32, Room)> {
    let mut out = vec![];
    for s in [-1.0, 1.0] {
        let galleries = [-11.6, -8.2, -6.2].into_iter().chain(if s < 0.0 { vec![-1.65, 0.85] } else { vec![4.0] });
        out.extend(galleries.map(|z| (s * 2.6, 8.68, z, 0.8, Room::Main)));
        out.push((s * 0.9, 6.75, -16.2, 0.8, Room::Main));
        out.push((s * 0.55, 11.38, -8.3, 0.6, Room::Upper));
        out.extend([(-5.6, 11.39), (-1.6, 11.09), (0.9, 11.09)].map(|(z, y)| (s * 0.9, y, z, 0.6, Room::Upper)));
    }
    out.push((-1.2, 8.68, 4.6, 0.8, Room::Main));
    out
}

/// A lamp's light: where it shines from, its colour (linear light, 1 a texture as bright as it is, more for a
/// stronger one) and how far it reaches (m), falling off as the game's lamps do
/// (`level_scene::lamp_attenuation`).
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub at: Vec3,
    pub colour: [f32; 3],
    pub range: f32,
    pub room: Room,
}

/// The rooms' warm light, the cool light of the back room and the cockpit, the red of the gunner's console and
/// the blue of the tall one (linear): the design's four colours.
const WARM: [f32; 3] = [1.0, 0.9, 0.75];
const COOL: [f32; 3] = [0.6, 0.8, 1.0];
const RED: [f32; 3] = [1.0, 0.5, 0.3];
const BLUE: [f32; 3] = [0.3, 0.6, 1.0];

/// The ship's lamps: where the design has them, a light by every row of fixtures and a few without one (the
/// hold's three, the glow of the consoles). How strongly each shines, and the reach of the one at the crew
/// room's back, is a fit: the design was drawn in a program whose lamps fall off otherwise, so each lamp was
/// photographed alone in the game from the design's twelve camera places, and these are the strengths (one for the
/// like ones) that together with `INDOOR` (bf_play's play_troop_ship.rs) come nearest to its pictures (least
/// squares over 22 x 14 blocks of each, people and props weighed down): the middle one of a picture's blocks is
/// then 0.7 to 1.1 times as bright as the design's. The design's cool lamp at the ramp's foot came out at
/// nothing and is left out.
pub fn lamps() -> Vec<Lamp> {
    let mut out = vec![];
    let mut put = |room: Room, (x, y, z): (f32, f32, f32), colour: [f32; 3], strength: f32, range: f32| {
        out.push(Lamp { at: Vec3::new(x, y, z), colour: colour.map(|c| c * strength), range, room });
    };
    for z in [-10.5, -6.0, -1.0] {
        put(Room::Hold, (0.0, 7.8, z), WARM, 0.85, 7.0);
    }
    for s in [-1.0, 1.0] {
        for z in [-11.5, -7.0, -1.5, 1.2] {
            put(Room::Main, (s * 3.0, 7.6, z), WARM, 1.4, 6.5);
        }
    }
    put(Room::Main, (0.0, 6.2, -15.4), WARM, 1.2, 6.0);
    put(Room::Main, (0.0, 5.6, -17.9), RED, 0.5, 4.5);
    put(Room::Main, (-1.2, 7.6, 5.0), COOL, 1.0, 7.0);
    put(Room::Main, (2.6, 8.2, 5.0), WARM, 0.7, 6.0);
    put(Room::Main, (-2.7, 6.2, 3.6), BLUE, 1.8, 4.0);
    for z in [-5.2, -1.5, 2.0] {
        put(Room::Upper, (0.0, 10.9, z), WARM, 1.2, 5.5);
    }
    put(Room::Upper, (0.0, 10.7, -8.6), WARM, 0.9, 4.5);
    put(Room::Upper, (0.0, 10.0, -11.5), COOL, 0.8, 3.5);
    put(Room::Upper, (0.0, 10.5, 5.5), WARM, 1.8, 8.0);
    out
}
