//! The kinds of the game's props that more than one ship has in its rooms (#983, #982, `super::furniture`): each one's name in the
//! log, its mesh, the archetype whose collision surface it has, and levels that have both, the one to read them from first. The names
//! are the files' (hashes); which props they are is the ships' designs'. A ship's own rows are in its own module, as are the kinds that
//! it alone has.

use bevy::math::Vec3;

use super::furniture::Kind;

/// Two lockers over each other.
pub const LOCKERS: Kind = Kind::new("lockers", 0x190A_6926, 0x1367_6F62, &["m08_a", "m08_b", "e34"]);
/// A big square crate.
pub const CRATE: Kind = Kind::new("crate", 0xE58F_83EB, 0x09A6_856D, &["m08_a", "m08_b", "e34"]);
/// A steel barrel.
pub const BARREL: Kind = Kind::new("barrel", 0x0AAE_DFFB, 0x1454_3A3B, &["m08_a", "m08_b", "e16"]);
/// A red fuel can.
pub const FUEL_CAN: Kind = Kind::new("fuel can", 0xEBD7_6686, 0xE995_BC09, &["m08_a", "mp8", "e16"]);
/// A white gas cylinder.
pub const GAS_CYLINDER: Kind = Kind::new("gas cylinder", 0xE319_E181, 0x055C_0D49, &["m08_a", "m08_b", "e16"]);
/// Every seat of the ships.
pub const CHAIR: Kind = Kind::new("chair", 0xEA6B_B2CC, 0xFBAD_6FBA, &["mp8", "e34"]);
/// A console with a screen and keys.
pub const CONSOLE: Kind = Kind::new("console", 0xEE8B_B0BB, 0xE044_CD5B, &["m08_b"]);
/// Two bunks over each other.
pub const BUNKS: Kind = Kind::new("bunks", 0x165A_3A7F, 0xF9A8_0070, &["m08_a", "e34"]);
/// The lamps' fixtures.
pub const LAMP: Kind = Kind::new("lamp", 0x15CA_3504, 0xF601_00B4, &["mp8", "e05"]);
/// A panel on a wall.
pub const WALL_PANEL: Kind = Kind::new("wall panel", 0x1823_A46E, 0x0C31_8D44, &["m08_a"]);
/// The same with its lid off, a red screen in it.
pub const OPEN_PANEL: Kind = Kind::new("open panel", 0x094C_8421, 0x0DC7_5EE5, &["m08_b"]);
/// A wall of consoles, 4.7 m long, of which the ships have only sections (`section`). In its middle are two consoles side by side, each a desk
/// with its keys under a wide lit screen that lies back in a recess, and at each end is a cabinet: flat, a lit strip, a grating and a drum
/// over each other. Slats go up over all of it, as high as its levels' rooms.
pub const CONSOLE_WALL: Kind = Kind::new("console wall", 0x0D34_E840, 0x13D1_8D32, &["m08_a", "m08_b", "e16", "e23"]);
/// How far (m) from the console wall's middle its desks end, and its cabinets, in its own frame.
pub const DESKS_END: f32 = 1.18;
/// See `DESKS_END`.
pub const CABINETS_END: f32 = 2.35;
/// How high (m) the top of both is over its foot.
pub const CABINET: f32 = 2.01;

/// The console wall from `left` to `right` of its middle and as `high` as that over its foot, as far as it lies between two depths. In its
/// own frame its foot is at y 0.34, the desks' front at z 4.16, the wall's at 4.46 and the back of the recesses at 4.96; the box is a
/// centimetre larger.
pub const fn section((left, right): (f32, f32), high: f32, (front, back): (f32, f32)) -> Kind {
    CONSOLE_WALL.part(Vec3::new(left - 0.01, 0.33, front - 0.01), Vec3::new(right + 0.01, 0.35 + high, back + 0.01))
}

/// Its consoles from `left` to `right`, one of the two or both: their desks and what is let into the wall over them, without the cabinets
/// and the slats.
pub const fn consoles(left: f32, right: f32) -> Kind {
    section((left, right), CABINET, (4.16, 4.96))
}

impl Kind {
    /// The same placed by its middle, not by its foot: it stands on no deck of a room's, and nobody has to be kept off it.
    pub const fn held(self) -> Kind {
        Kind { held: true, ..self }
    }

    /// Only what of it is in the box from `lo` to `hi` of its mesh's own frame: a section of a wall, say.
    pub const fn part(self, lo: Vec3, hi: Vec3) -> Kind {
        Kind { part: Some((lo, hi)), ..self }
    }
}
