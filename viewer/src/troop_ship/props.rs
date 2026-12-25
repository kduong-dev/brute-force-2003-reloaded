//! What stands in the troop ship's rooms (#983, `super`): the game's own props, and the ship's lamps.
//! Where each stands, its turn and its size are the design's (#983), but in the engine room and on its balcony, which the
//! design hasn't got; all of it is Reloaded's own. The meshes, pictures and collision surfaces are the game's, read from the
//! player's files when the ship is parked (`crate::ship_rooms::furniture`): from other levels' archives than the ship's own, as
//! no level has them all. Between them the rows name four first, the fewest that have every prop: m08_a, m08_b, mp8 and e34. Of
//! an archetype's two levels of detail a row has the mesh the design shows.
//!
//! The ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::engine_room;
use super::rooms::{floor_at, over_jump, upper_ceiling, Room, COCKPIT_DECK, MAIN_DECK, RAILINGS, UPPER_DECK};
use super::Ship;
use crate::ship_rooms::furniture::{Furniture, Kind, Prop, Stock};
use crate::ship_rooms::skin::Stretches;
use crate::ship_rooms::walls::{CLEAR, OUT_OF_REACH, OVER_A_JUMP};
use crate::ship_rooms::Lamp;
use crate::shapes::Paint;

/// A prop that is held by its middle and stands on no deck.
const fn held(name: &'static str, mesh: u32, archetype: u32, from: &'static [&'static str]) -> Kind {
    Kind { held: true, ..Kind::new(name, mesh, archetype, from) }
}

/// A gun on a rack.
const fn gun(mesh: u32, archetype: u32, from: &'static [&'static str]) -> Kind {
    held("gun", mesh, archetype, from)
}

// The kinds of prop that stand in the rooms: each one's name in the log, its mesh, the archetype whose collision surface it has,
// and levels that have both, the one to read them from first (`every_archive_named_has_the_prop` looks in each). The names are the
// files' (hashes); which props they are is the design's.

/// The lockers in the galleries and the crew room.
const LOCKERS: Kind = Kind::new("lockers", 0x190A_6926, 0x1367_6F62, &["m08_a", "m08_b", "e34"]);
/// The crates with ammunition on them, in the galleries and, half as big, beside the gunner's desk.
const CRATE: Kind = Kind::new("crate", 0xE58F_83EB, 0x09A6_856D, &["m08_a", "m08_b", "e34"]);
/// An ammunition box, one on each crate.
const AMMO_BOX: Kind = Kind::new("ammo box", 0x06E7_2A50, 0xFACD_768A, &["mp8", "e05", "e10"]);
/// A smaller case beside it on the galleries' crates.
const AMMO_CASE: Kind = Kind::new("ammo case", 0x0251_4828, 0x0C5B_D1B6, &["mp8", "e16", "e34"]);
/// The barrels: among the left gallery's stores, and the two the right gallery ends at.
const BARREL: Kind = Kind::new("barrel", 0x0AAE_DFFB, 0x1454_3A3B, &["m08_a", "m08_b", "e16"]);
/// A case among the left gallery's stores.
const CASE: Kind = Kind::new("case", 0xE9BD_DF08, 0xE957_126C, &["m08_a", "m08_b", "e01"]);
/// A fuel can among the right gallery's.
const FUEL_CAN: Kind = Kind::new("fuel can", 0xEBD7_6686, 0xE995_BC09, &["m08_a", "mp8", "e16"]);
/// A gas cylinder beside it.
const GAS_CYLINDER: Kind = Kind::new("gas cylinder", 0xE319_E181, 0x055C_0D49, &["m08_a", "m08_b", "e16"]);
/// Every seat of the ship.
const CHAIR: Kind = Kind::new("chair", 0xEA6B_B2CC, 0xFBAD_6FBA, &["mp8", "e34"]);
/// The gunner's long desk.
const DESK: Kind = Kind::new("desk", 0xEEAA_513A, 0x0704_86EC, &["m08_a", "m08_b", "e05"]);
/// The engine room's console.
const TALL_CONSOLE: Kind = Kind::new("tall console", 0xF66F_2BB3, 0x08E8_2F12, &["e34", "e16"]);
/// The engine room's power plant.
const POWER_PLANT: Kind = Kind::new("power plant", 0xE827_579C, 0x1644_F656, &["m08_a", "m08_b", "mp8"]);
/// The power cells beside it.
const POWER_CELL: Kind = Kind::new("power cell", 0xF45A_2222, 0xE858_9E7E, &["e34", "m09_b", "m09_c"]);
/// The main engine over its bed: an armoured block of machinery. (Held, as nobody gets to it who would have to be kept off.)
const MAIN_ENGINE: Kind = held("main engine", 0x1ADF_D40A, 0x0D72_374D, &["m08_a", "m08_b", "m01_a"]);
/// The ribbed ducts through it into its mounts.
const DUCT: Kind = held("duct", 0xE82F_1EE1, 0xE057_F6B1, &["e34", "m09_b", "m09_c"]);
/// The panel on each side of the opening to the balcony, on that side: the wall panel with its lid off, a red screen in it. (Held: a
/// wall that kept people off one that stands would go down to the lower deck, `fence`, and there is the way to the stairs under it.)
const OPEN_PANEL: Kind = held("open panel", 0x094C_8421, 0x0DC7_5EE5, &["m08_b"]);
/// The panel on each side of the wall with the door.
const WALL_PANEL: Kind = Kind::new("wall panel", 0x1823_A46E, 0x0C31_8D44, &["m08_a"]);
/// The railings round the stairs' opening. Their archetype, h_faaeaabd, has no collision surface: what holds people there is a wall
/// of the rooms' (`Rooms::stairs`).
const RAILING: Kind = Kind { archetype: None, ..Kind::new("railing", 0xE4F3_B596, 0, &["m08_a", "m08_b", "e16"]) };
/// The consoles of the cockpit and the crew room.
const CONSOLE: Kind = Kind::new("console", 0xEE8B_B0BB, 0xE044_CD5B, &["m08_b"]);
/// The crew room's map table.
const TABLE: Kind = Kind::new("table", 0x1985_7058, 0xE436_8BD6, &["m08_b", "e10"]);
/// The crew room's bunks.
const BUNKS: Kind = Kind::new("bunks", 0x165A_3A7F, 0xF9A8_0070, &["m08_a", "e34"]);
/// The lamps' fixtures.
const LAMP: Kind = Kind::new("lamp", 0x15CA_3504, 0xF601_00B4, &["mp8", "e05"]);
/// The guns on a gallery's front rack, from its nose end to its tail end.
const FRONT_RACK: [Kind; 5] = [
    gun(0xE4E1_7885, 0x1507_1C7E, &["m08_a", "m08_b", "e34"]), gun(0xE239_8762, 0xF6F5_7453, &["m08_a", "m08_b", "e16"]),
    gun(0xECB9_F08A, 0xED07_5125, &["m08_a", "m08_b", "e16"]), gun(0xEA37_248C, 0x0D68_849C, &["m08_a", "m08_b", "e05"]),
    gun(0x0F64_01E4, 0x1BE3_72D2, &["m08_a", "m08_b", "mp8"]),
];
/// The guns on the rack behind it, the same way (its last one is of the front rack's kinds).
const BACK_RACK: [Kind; 5] = [
    gun(0x1AE6_F075, 0xEA4F_72A1, &["m08_b", "e34", "e05"]), gun(0xE525_74ED, 0xEB9C_563A, &["m08_a", "m08_b", "e16"]),
    gun(0xE5A4_D3C9, 0xE85E_5A79, &["m08_a", "m08_b", "mp8"]), gun(0xE67A_4D72, 0x1016_78EC, &["m08_b", "mp8", "e34"]), FRONT_RACK[1],
];

/// The material of the desk's and the consoles' screens (texture h_fb196ca1, a map in lines): one of the game's that
/// scroll and shine by themselves (`level_scene::LIQUID_LAYERS`). The crew room's table has it too: the design's.
const SCREEN: u32 = 0xF43E_3C80;

/// Between which heights (y) walls keep people off what stands in `room`, at a corner `at` (x, z) of it: from its deck to over what
/// a jump and a step reach there. From the deck itself that is OVER_A_JUMP, and on the upper deck less where its ceiling keeps a jump
/// lower, as the hull comes in over the cockpit's consoles. On the main deck it is from the walkway and the stairs too (`over_jump`),
/// and in the engine room from the balcony, up to the ceiling; or, where the hull (`skin`) comes in over the lockers toward the nose,
/// as high as it leaves room for the wall.
fn fence(skin: &Stretches, room: Room, at: Vec2) -> (f32, f32) {
    let foot = floor_at(room, at);
    let least = foot + OVER_A_JUMP;
    let most = match room {
        Room::Upper => return (foot, (upper_ceiling(at.y) - OUT_OF_REACH).clamp(foot + 1.5, least)),
        _ if at.y < engine_room::EDGE => over_jump(at.y),
        _ => engine_room::CEILING,
    };
    let fits = |y: &f32| skin.near(*y, at.y, 0.1) > at.x.abs() + CLEAR;
    (foot, (0..=20).map(|k| least + (most - least) * k as f32 / 20.0).take_while(fits).last().unwrap_or(least))
}

/// Where the crew room's table stands (x, z).
const TABLE_AT: Vec2 = Vec2::new(-1.0, 4.1);

/// The rows of `props` as they are written down.
struct Rows(Vec<Prop<Room>>);

impl Rows {
    /// Adds one, standing.
    fn put(&mut self, kind: Kind, room: Room, (x, y, z): (f32, f32, f32), turn: f32, scale: f32) {
        self.0.push(Prop { kind, at: Vec3::new(x, y, z), turn, roll: 0.0, scale: Vec3::splat(scale), room });
    }
}

/// Every prop of the ship.
pub fn props() -> Vec<Prop<Room>> {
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
    // the wall with the door: a panel each side of it
    r.put(WALL_PANEL, Room::Main, (1.36, deck + 1.2, 2.98), 0.0, 0.8);
    r.put(WALL_PANEL, Room::Hold, (-1.3, deck + 1.2, 2.71), 180.0, 0.8);
    // the engine room: the power plant against its rear wall, half as wide as in the game and flatter, on its left the tall console with
    // its screen to the room (a little smaller, to be no deeper than the others) and on its right two power cells, all of them in a row.
    // Farther out nothing may stand there: 0.8 to 0.9 m are left between their fronts and the balcony's edge for whoever jumps over its
    // railing. Over them the main engine on its bed, and railings in front of that and on the balcony
    let (engine, bed) = (engine_room::DECK, engine_room::BED.0);
    r.put(POWER_PLANT, Room::Main, (0.0, engine, 10.24), 0.0, 1.0);
    r.0.last_mut().expect("the plant just put").scale = Vec3::new(0.5, 0.42, 0.19);
    r.put(TALL_CONSOLE, Room::Main, (-2.1, engine, 10.19), 270.0, 0.97);
    for up in [0.0, 1.01] {
        r.put(POWER_CELL, Room::Main, (2.1, engine + up, 10.24), 0.0, 1.0);
    }
    r.put(MAIN_ENGINE, Room::Main, (0.0, bed + 1.45, 12.6), 0.0, 1.0);
    r.0.last_mut().expect("the engine just put").scale = Vec3::new(0.62, 0.79, 0.65);
    for y in [1.4, 2.5] {
        r.put(DUCT, Room::Main, (0.0, bed + y, 12.6), 0.0, 1.0);
        r.0.last_mut().expect("the duct just put").scale = Vec3::new(1.1, 0.55, 0.55);
    }
    for s in [-1.0, 1.0] {
        r.put(OPEN_PANEL, Room::Main, (s * 2.75, up + 1.6, engine_room::FRONT + 0.28), 0.0, 0.8);
    }
    // the cockpit: the pilot's seat and two rows of two behind it, five consoles under the windscreen
    let front = COCKPIT_DECK;
    r.put(CHAIR, Room::Upper, (0.0, front, -10.7), 90.0, 1.0);
    for (s, z) in [(-1.4, -9.15), (1.4, -9.15), (-1.4, -7.9), (1.4, -7.9)] {
        r.put(CHAIR, Room::Upper, (s, front, z), 90.0, 1.0);
    }
    for x in [-1.18, -0.59, 0.0, 0.59, 1.18] {
        r.put(CONSOLE, Room::Upper, (x, front + 0.02, -11.72), 90.0 - 6.0 * x, 0.62);
    }
    // the crew room: bunks to port, one in its higher front part, stations to starboard, the map table, lockers beside the opening to the
    // balcony, the railings round the stairs' opening
    r.put(BUNKS, Room::Upper, (-2.12, front, -5.2), 180.0, 0.93);
    r.put(BUNKS, Room::Upper, (-2.12, up, 0.6), 180.0, 0.93);
    for z in [3.3, 4.5, 5.7] {
        r.put(CONSOLE, Room::Upper, (2.35, up, z), 0.0, 0.92);
    }
    r.put(CHAIR, Room::Upper, (1.15, up, 4.5), 0.0, 1.0);
    r.put(TABLE, Room::Upper, (TABLE_AT.x, up, TABLE_AT.y), 90.0, 0.72);
    r.put(LOCKERS, Room::Upper, (-2.85, up, 6.2), 0.0, 0.74);
    // (their stretch along the ship, or across it: what they are in the game, 4.38 m)
    let mut railing = |room: Room, at: (f32, f32, f32), turn: f32, long: f32| {
        r.put(RAILING, room, at, turn, 1.0);
        r.0.last_mut().expect("the railing just put").scale = Vec3::new(0.6, 0.7, long);
    };
    for (at, turn, long) in [((RAILINGS.0, up, -0.4), 0.0, 0.45), ((RAILINGS.0, up, 1.6), 0.0, 0.45), ((2.62, up, RAILINGS.1), 90.0, 0.36)] {
        railing(Room::Upper, at, turn, long);
    }
    for x in [-2.7, -0.9, 0.9, 2.7] {
        railing(Room::Main, (x, up, engine_room::RAILING), 90.0, 0.41);
    }
    for x in [-1.75, 0.0, 1.75] {
        railing(Room::Main, (x, bed, engine_room::REAR + 0.1), 90.0, 0.4);
    }
    // the lamps, hung from the ceilings
    for (x, y, z, scale, room) in fixtures() {
        r.0.push(Prop { kind: LAMP, at: Vec3::new(x, y, z), turn: 0.0, roll: 180.0, scale: Vec3::splat(scale), room });
    }
    r.0
}

/// Where the lamps hang: the top of each (x, y, z), its size, its room. They come down 34 cm in the lower rooms and 25 in the upper ones,
/// into the head of the tallest (2.74 m), so none hangs over a way but where the ceiling is high enough: those of the crew
/// room's rear part hang over the bunks and the stairs, those over the walkway out at the hull, and those of its front part are let
/// into the ceiling, over which the roof has room for them.
fn fixtures() -> Vec<(f32, f32, f32, f32, Room)> {
    let mut out = vec![];
    for s in [-1.0, 1.0] {
        out.extend([-11.6, -8.2, -6.2].map(|z| (s * 2.6, 8.68, z, 0.8, Room::Main)));
        out.push((s * 0.9, 6.75, -16.2, 0.8, Room::Main));
        out.push((s * 0.55, 11.38, -8.3, 0.6, Room::Upper));
        out.extend([(0.9, -5.2, 11.84), (1.9, -1.0, 11.08), (1.9, 1.2, 11.26), (2.3, 4.6, 11.57)].map(|(x, z, y)| (s * x, y, z, 0.6, Room::Upper)));
        out.push((s * 2.2, 8.18, 7.4, 0.8, Room::Main));
        out.push((s * 2.0, 11.83, 7.8, 0.8, Room::Main));
    }
    out.extend([-1.65, 0.85].map(|z| (-3.8, 8.18, z, 0.8, Room::Main)));
    out.extend([(2.6, 4.0), (-1.2, 5.2)].map(|(x, z)| (x, 8.18, z, 0.8, Room::Main)));
    out
}

/// The ship's furniture put down in it, out of a stock of every kind in it (`props`), with the map on the crew room's table.
pub fn furnish(stock: &Stock, ship: &Ship) -> Furniture<Room> {
    let mut out = stock.furnish(&props(), ship.solid.iter().chain(&ship.blocker).map(|(t, _)| *t), |room, at| fence(&ship.skin, room, at));
    // (the screens' picture twice along the table)
    if stock.props.materials.has_material(SCREEN) {
        let (y, from) = (UPPER_DECK + 0.965, Vec3::new(0.0, UPPER_DECK + 2.0, TABLE_AT.y));
        for dz in [-0.95, 0.0] {
            let corner = |x: f32, z: f32| Vec3::new(TABLE_AT.x + x, y, TABLE_AT.y + dz + z);
            out.shapes.picture(Paint::plain((Room::Upper, SCREEN)), [corner(-0.35, 0.95), corner(0.35, 0.95), corner(0.35, 0.0), corner(-0.35, 0.0)], from);
        }
    }
    out
}

/// The rooms' warm light (linear), one of the design's four colours.
const WARM: [f32; 3] = [1.0, 0.9, 0.75];
/// The cool light of the back room and the cockpit, the design's.
const COOL: [f32; 3] = [0.6, 0.8, 1.0];
/// The red of the gunner's console, the design's.
const RED: [f32; 3] = [1.0, 0.5, 0.3];
/// The blue of the tall console, the design's, and of the power cells beside it.
const BLUE: [f32; 3] = [0.3, 0.6, 1.0];
/// The main engine's glow, warmer than the design's red. Reloaded's own.
const GLOW: [f32; 3] = [1.0, 0.42, 0.15];

/// The ship's lamps: where the design has them, a light by every row of fixtures and a few without one (the
/// hold's three, the glow of the consoles), as far under the ceilings as there. How strongly each shines, and the reach of the one at
/// the crew room's back, is a fit: the design was drawn in a program whose lamps fall off otherwise, so each lamp was
/// photographed alone in the game from the design's twelve camera places, and these are the strengths (one for the
/// like ones) that together with `INDOOR` (bf_play's play_troop_ship.rs) come nearest to its pictures (least
/// squares over 22 x 14 blocks of each, people and props weighed down): the middle one of a picture's blocks is
/// then 0.7 to 1.1 times as bright as the design's. The design's cool lamp at the ramp's foot came out at
/// nothing and is left out. The engine room's, which the design hasn't got, are set by eye, to be about as bright as the other rooms.
pub fn lamps() -> Vec<Lamp<Room>> {
    let mut out = vec![];
    let mut put = |room: Room, (x, y, z): (f32, f32, f32), colour: [f32; 3], strength: f32, range: f32| {
        out.push(Lamp { at: Vec3::new(x, y, z), colour: colour.map(|c| c * strength), range, room });
    };
    for (y, z) in [(7.8, -10.5), (7.8, -6.0), (7.3, -1.0)] {
        put(Room::Hold, (0.0, y, z), WARM, 0.85, 7.0);
    }
    for s in [-1.0, 1.0] {
        for (y, z) in [(7.6, -11.5), (7.6, -7.0), (7.1, -1.5), (7.1, 1.2)] {
            put(Room::Main, (s * 3.0, y, z), WARM, 1.4, 6.5);
        }
    }
    put(Room::Main, (0.0, 6.2, -15.4), WARM, 1.2, 6.0);
    put(Room::Main, (0.0, 5.6, -17.9), RED, 0.5, 4.5);
    put(Room::Main, (-1.2, 7.1, 5.0), COOL, 1.0, 7.0);
    put(Room::Main, (2.6, 7.7, 5.0), WARM, 0.7, 6.0);
    // (the engine room: two under the balcony and one over it, a cool one over the main engine and its glow on both sides low in front
    // of it, and the light of the tall console and of the power cells)
    for s in [-1.0, 1.0] {
        put(Room::Main, (s * 2.2, 7.3, 7.7), WARM, 0.8, 5.0);
        put(Room::Main, (s * 1.5, 7.9, 11.2), GLOW, 3.8, 4.2);
    }
    put(Room::Main, (0.0, 11.0, 8.4), WARM, 1.4, 6.5);
    put(Room::Main, (0.0, 11.3, 12.0), COOL, 0.7, 4.0);
    put(Room::Main, (-2.1, 6.0, 9.2), BLUE, 1.0, 3.2);
    put(Room::Main, (2.1, 5.0, 9.3), BLUE, 2.2, 2.6);
    for (y, z) in [(11.2, -5.2), (10.9, -1.5), (11.1, 2.0)] {
        put(Room::Upper, (0.0, y, z), WARM, 1.2, 5.5);
    }
    put(Room::Upper, (0.0, 10.7, -8.6), WARM, 0.9, 4.5);
    put(Room::Upper, (0.0, 10.0, -11.5), COOL, 0.8, 3.5);
    put(Room::Upper, (0.0, 11.0, 5.5), WARM, 1.8, 8.0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bf::character::Game;
    use crate::ship_rooms::furniture::kinds;

    /// Every archive a prop's row names has it, its mesh and its collision surface, so that a player whose first one can't be
    /// read has it from the next; and the first ones are four. Skipped without the game's data.
    #[test]
    fn every_archive_named_has_the_prop() {
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        if !dir.join("m08_a.tgz").is_file() {
            return;
        }
        let base = Game::load(&dir).expect("the game's data").scenery_base();
        for n in 0..3 {
            let named = kinds(&props()).into_iter().map(|k| Kind { from: k.from.get(n..=n).unwrap_or(k.from), ..k }).collect();
            let stock = Stock::read(&base, &dir, named);
            assert_eq!(stock.missing().collect::<Vec<_>>(), [], "the {n}. choices");
            assert!(n > 0 || stock.props.archives.len() == 4, "read from {}", stock.props.summary());
        }
    }
}
