//! What stands in the troop ship's rooms (#983, `super`): the game's own props, and the ship's lamps.
//! Where each stands, its turn and its size are the design's (#983), Reloaded's own. The meshes, pictures and
//! collision surfaces are the game's, read from the player's files when the ship is parked
//! (`crate::ship_rooms::furniture`): from other levels' archives than the ship's own, as no level has them all. Between
//! them the rows name four first, the fewest that have every prop: m08_a, m08_b, mp8 and e16. Of an archetype's two
//! levels of detail a row has the mesh the design shows.
//!
//! The ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::{Vec2, Vec3};

use super::rooms::{Room, MAIN_DECK, OVER_JUMP, RAILINGS, UPPER_DECK};
use super::Ship;
use crate::ship_rooms::furniture::{Furniture, Kind, Prop, Stock};
use crate::ship_rooms::skin::Skin;
use crate::ship_rooms::walls::CLEAR;
use crate::ship_rooms::Lamp;
use crate::shapes::Paint;

/// A gun, held by its middle.
const fn gun(mesh: u32, archetype: u32, from: &'static [&'static str]) -> Kind {
    Kind { held: true, ..Kind::new("gun", mesh, archetype, from) }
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
/// The back room's console.
const TALL_CONSOLE: Kind = Kind::new("tall console", 0xF66F_2BB3, 0x08E8_2F12, &["e16", "e34"]);
/// The back room's power plant.
const POWER_PLANT: Kind = Kind::new("power plant", 0xE827_579C, 0x1644_F656, &["m08_a", "m08_b", "mp8"]);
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
/// a jump and a step reach there. On the upper deck that is 1.1 m, under its ceilings. On the main deck it is from the walkway
/// and the stairs too (`OVER_JUMP`), or, where the hull (`skin`) comes in over the lockers toward the nose, as high as it leaves
/// room for the wall, 2 m at least: from the deck itself 1.75 are reached, and more in a jump down a ship that leans.
fn fence(skin: &Skin, room: Room, at: Vec2) -> (f32, f32) {
    if room == Room::Upper {
        return (UPPER_DECK, UPPER_DECK + 1.5);
    }
    let least = MAIN_DECK + 2.0;
    let fits = |y: &f32| skin.near(*y, at.y, 0.1) > at.x.abs() + CLEAR;
    (MAIN_DECK, (0..=14).map(|k| least + (OVER_JUMP - least) * k as f32 / 14.0).take_while(fits).last().unwrap_or(least))
}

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
    // the back room: the power plant in its middle, a little smaller than in the design (0.36) and 20 cm farther back, against the rear
    // wall, for the two ways round it from the door, to the stairs and to the steps, which nobody fitted through in a ship that leans 6
    // degrees; the tall console; a panel each side of the door
    r.put(POWER_PLANT, Room::Main, (0.0, deck, 5.95), 0.0, 0.34);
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
    // (the chair is 15 cm nearer to its console than in the design, for the way between it and the table)
    r.put(CHAIR, Room::Upper, (1.15, up, 4.35), 0.0, 1.0);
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

/// Where the lamps hang: the top of each (x, y, z), its size, its room. The four over the crew room's aisle hang 1 m further
/// out than in the design, over the bunks and the stairs: they come down to 2.04 m over the deck, into the head of a man as
/// tall as Tex.
fn fixtures() -> Vec<(f32, f32, f32, f32, Room)> {
    let mut out = vec![];
    for s in [-1.0, 1.0] {
        let galleries = [-11.6, -8.2, -6.2].into_iter().chain(if s < 0.0 { vec![-1.65, 0.85] } else { vec![4.0] });
        out.extend(galleries.map(|z| (s * 2.6, 8.68, z, 0.8, Room::Main)));
        out.push((s * 0.9, 6.75, -16.2, 0.8, Room::Main));
        out.push((s * 0.55, 11.38, -8.3, 0.6, Room::Upper));
        out.extend([(0.9, -5.6, 11.39), (1.9, -1.6, 11.09), (1.9, 0.9, 11.09)].map(|(x, z, y)| (s * x, y, z, 0.6, Room::Upper)));
    }
    out.push((-1.2, 8.68, 4.6, 0.8, Room::Main));
    out
}

/// The ship's furniture put down in it, out of a stock of every kind in it (`props`), with the map on the crew room's table.
pub fn furnish(stock: &Stock, ship: &Ship) -> Furniture<Room> {
    let mut out = stock.furnish(&props(), ship.solid.iter().chain(&ship.blocker).map(|(t, _)| *t), |room, at| fence(&ship.skin, room, at));
    // (the screens' picture twice along the table)
    if stock.props.materials.has_material(SCREEN) {
        let (y, from) = (UPPER_DECK + 0.965, Vec3::new(0.0, UPPER_DECK + 2.0, 4.1));
        for z in [3.15, 4.1] {
            let corner = |x: f32, z: f32| Vec3::new(x, y, z);
            out.shapes.picture(Paint::plain((Room::Upper, SCREEN)), [corner(-1.1, z + 0.95), corner(-0.4, z + 0.95), corner(-0.4, z), corner(-1.1, z)], from);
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
/// The blue of the tall console, the design's.
const BLUE: [f32; 3] = [0.3, 0.6, 1.0];

/// The ship's lamps: where the design has them, a light by every row of fixtures and a few without one (the
/// hold's three, the glow of the consoles). How strongly each shines, and the reach of the one at the crew
/// room's back, is a fit: the design was drawn in a program whose lamps fall off otherwise, so each lamp was
/// photographed alone in the game from the design's twelve camera places, and these are the strengths (one for the
/// like ones) that together with `INDOOR` (bf_play's play_troop_ship.rs) come nearest to its pictures (least
/// squares over 22 x 14 blocks of each, people and props weighed down): the middle one of a picture's blocks is
/// then 0.7 to 1.1 times as bright as the design's. The design's cool lamp at the ramp's foot came out at
/// nothing and is left out.
pub fn lamps() -> Vec<Lamp<Room>> {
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
