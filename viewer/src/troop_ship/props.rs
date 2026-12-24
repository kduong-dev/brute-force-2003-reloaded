//! What stands in the troop ship's rooms (#983, `super`): the game's own props, and the ship's lamps.
//! Where each stands, its turn and its size are the design's (#983), Reloaded's own. The meshes, pictures and
//! collision surfaces are the game's, read from the player's files when the ship is parked (`Stock`): from other
//! levels' archives than the ship's own, by the loader made for the hummer's cab (#984, bf/props.rs), as no level has
//! them all.
//!
//! The ship's frame: its mesh's own, x to the right, y up, z to the tail (the nose at -z), in metres.

use std::path::Path;

use bevy::math::{Mat4, Vec2, Vec3, Vec3Swizzles};

use super::rooms::{Room, MAIN_DECK, OVER_JUMP, RAILINGS, UPPER_DECK};
use super::HOLLOW_METAL;
use crate::bf::character::Game;
use crate::bf::props::{Props, Thing, Want};
use crate::level_scene::visible;
use crate::shapes::{bounds_of, Paint, Shapes};

/// A prop of the game's: a mesh, and the archetype whose collision surface it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    /// what it is, for the log
    pub name: &'static str,
    /// its drawn mesh (`<mesh name>`): of an archetype's two levels of detail the one the design shows
    pub mesh: u32,
    /// its archetype (`<archetype name>`), which has its collision surface; None for the one that has none in the game
    pub archetype: Option<u32>,
    /// the levels' archives that have it, the first choice first. Between them the rows name four first, the fewest
    /// that have every prop: m08_a, m08_b, mp8 and e16.
    pub from: &'static [&'static str],
    /// placed by the middle of its height, not by its foot: a gun, held by a rack
    pub held: bool,
}

impl Kind {
    /// What is read for it: its mesh, and its archetype's surface where it has one.
    fn things(&self) -> impl Iterator<Item = Thing> {
        std::iter::once(Thing::Mesh(self.mesh)).chain(self.archetype.map(Thing::Surface))
    }
}

/// A prop that stands on its foot.
const fn kind(name: &'static str, mesh: u32, archetype: u32, from: &'static [&'static str]) -> Kind {
    Kind { name, mesh, archetype: Some(archetype), from, held: false }
}

/// A gun, held by its middle.
const fn gun(mesh: u32, archetype: u32, from: &'static [&'static str]) -> Kind {
    Kind { held: true, ..kind("gun", mesh, archetype, from) }
}

const LOCKERS: Kind = kind("lockers", 0x190A_6926, 0x1367_6F62, &["m08_a", "m08_b", "e34"]);
const CRATE: Kind = kind("crate", 0xE58F_83EB, 0x09A6_856D, &["m08_a", "m08_b", "e34"]);
const AMMO_BOX: Kind = kind("ammo box", 0x06E7_2A50, 0xFACD_768A, &["mp8", "e05", "e10"]);
const AMMO_CASE: Kind = kind("ammo case", 0x0251_4828, 0x0C5B_D1B6, &["mp8", "e16", "e34"]);
const BARREL: Kind = kind("barrel", 0x0AAE_DFFB, 0x1454_3A3B, &["m08_a", "m08_b", "e16"]);
const CASE: Kind = kind("case", 0xE9BD_DF08, 0xE957_126C, &["m08_a", "m08_b", "e01"]);
const FUEL_CAN: Kind = kind("fuel can", 0xEBD7_6686, 0xE995_BC09, &["m08_a", "mp8", "e16"]);
const GAS_CYLINDER: Kind = kind("gas cylinder", 0xE319_E181, 0x055C_0D49, &["m08_a", "m08_b", "e16"]);
const CHAIR: Kind = kind("chair", 0xEA6B_B2CC, 0xFBAD_6FBA, &["mp8", "e34"]);
const DESK: Kind = kind("desk", 0xEEAA_513A, 0x0704_86EC, &["m08_a", "m08_b", "e05"]);
const TALL_CONSOLE: Kind = kind("tall console", 0xF66F_2BB3, 0x08E8_2F12, &["e16", "e34"]);
const POWER_PLANT: Kind = kind("power plant", 0xE827_579C, 0x1644_F656, &["m08_a", "m08_b", "mp8"]);
const WALL_PANEL: Kind = kind("wall panel", 0x1823_A46E, 0x0C31_8D44, &["m08_a"]);
/// (the archetype h_faaeaabd, without a collision surface: the walls that hold people there are `rooms::Rooms::stairs`')
const RAILING: Kind = Kind { archetype: None, ..kind("railing", 0xE4F3_B596, 0, &["m08_a", "m08_b", "e16"]) };
const CONSOLE: Kind = kind("console", 0xEE8B_B0BB, 0xE044_CD5B, &["m08_b"]);
const TABLE: Kind = kind("table", 0x1985_7058, 0xE436_8BD6, &["m08_b", "e10"]);
const BUNKS: Kind = kind("bunks", 0x165A_3A7F, 0xF9A8_0070, &["m08_a", "e34"]);
const LAMP: Kind = kind("lamp", 0x15CA_3504, 0xF601_00B4, &["mp8", "e05"]);
/// The guns on the racks, from the front rack's nose end to the back one's tail end.
const FRONT_RACK: [Kind; 5] = [
    gun(0xE4E1_7885, 0x1507_1C7E, &["m08_a", "m08_b", "e34"]), gun(0xE239_8762, 0xF6F5_7453, &["m08_a", "m08_b", "e16"]),
    gun(0xECB9_F08A, 0xED07_5125, &["m08_a", "m08_b", "e16"]), gun(0xEA37_248C, 0x0D68_849C, &["m08_a", "m08_b", "e05"]),
    gun(0x0F64_01E4, 0x1BE3_72D2, &["m08_a", "m08_b", "mp8"]),
];
const BACK_RACK: [Kind; 5] = [
    gun(0x1AE6_F075, 0xEA4F_72A1, &["m08_b", "e34", "e05"]), gun(0xE525_74ED, 0xEB9C_563A, &["m08_a", "m08_b", "e16"]),
    gun(0xE5A4_D3C9, 0xE85E_5A79, &["m08_a", "m08_b", "mp8"]), gun(0xE67A_4D72, 0x1016_78EC, &["m08_b", "mp8", "e34"]), FRONT_RACK[1],
];

/// How near (m) two props stand to each other for people to be kept out from between them (`fences`): a body's breadth
/// (0.8, bf_play's BODY_RADIUS twice) and a little. Reloaded's own.
const NO_WAY: f32 = 0.9;

/// The material of the desk's and the consoles' screens (texture h_fb196ca1, a map in lines): one of the game's that
/// scroll and shine by themselves (`level_scene::LIQUID_LAYERS`). The crew room's table has it too: the design's.
const SCREEN: u32 = 0xF43E_3C80;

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

impl Prop {
    /// The matrix that puts its mesh, whose drawn box is from `lo` to `hi`, where it stands.
    fn place(&self, (lo, hi): (Vec3, Vec3)) -> Mat4 {
        let middle = (lo + hi) / 2.0;
        let foot = if self.kind.held { middle } else { middle.with_y(lo.y) };
        Mat4::from_translation(self.at) * Mat4::from_rotation_y(self.turn.to_radians()) * Mat4::from_rotation_x(-self.roll.to_radians())
            * Mat4::from_scale(self.scale) * Mat4::from_translation(-foot)
    }
}

/// What a prop takes up of a deck: its room, and from where to where (x, z) what it stops reaches.
type Stand = (Room, Vec2, Vec2);

/// How high (y) the walls are that keep people off what stands in `room` at length `z`: over what a jump and a step reach there.
/// In the galleries and the back room that is from the walkway and the stairs too (`OVER_JUMP`); toward the nose, where the
/// hull comes down, from the deck (1.75 m over it), and on the upper deck under its ceilings (1.1 m).
fn fence_top(room: Room, z: f32) -> f32 {
    match room {
        Room::Upper => UPPER_DECK + 1.5,
        _ if z > -10.0 => OVER_JUMP,
        _ => MAIN_DECK + 2.0,
    }
}

/// The walls, for people alone, that keep them off what stands at `stands`. Whoever got on a chair or a bed of the upper deck
/// in a jump would have his head through the ceiling, and behind a gallery's crate, whose side can be walked up, there is no
/// room for a body to come down. Four upright ones round each, and round what is between two of them where nobody
/// gets through (NO_WAY), each met from both sides.
fn fences(stands: &[Stand]) -> Vec<[Vec3; 3]> {
    let between = |a: &Stand, b: &Stand| {
        // (from `hi` to `lo` along the axis they are apart on, and over what they share of the other)
        let (lo, hi) = (a.1.max(b.1), a.2.min(b.2));
        let (apart, shared) = (lo - hi, hi - lo);
        let near = |x: f32, y: f32| (0.0..NO_WAY).contains(&x) && y > 0.0;
        (a.0 == b.0 && (near(apart.x, shared.y) || near(apart.y, shared.x))).then(|| (a.0, lo.min(hi), lo.max(hi)))
    };
    let mut boxes = stands.to_vec();
    boxes.extend(stands.iter().enumerate().flat_map(|(k, a)| stands[..k].iter().filter_map(move |b| between(a, b))));
    // (what lies within another, as a crate's boxes do, needs none of its own)
    let mut round: Vec<Stand> = vec![];
    boxes.sort_by(|a, b| (b.2 - b.1).element_product().total_cmp(&(a.2 - a.1).element_product()));
    for b in boxes {
        if !round.iter().any(|r| r.0 == b.0 && r.1.cmple(b.1).all() && r.2.cmpge(b.2).all()) {
            round.push(b);
        }
    }
    round.into_iter().flat_map(|(room, lo, hi)| {
        let deck = if room == Room::Upper { UPPER_DECK } else { MAIN_DECK };
        let top = fence_top(room, (lo.y + hi.y) / 2.0);
        let corners = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
        (0..4).flat_map(move |k| {
            let [(a, b), (c, d)] = [deck, top].map(|y| (corners[k].extend(y).xzy(), corners[(k + 1) % 4].extend(y).xzy()));
            [[a, b, d], [a, d, c], [a, d, b], [a, c, d]]
        })
    }).collect()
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

/// Where the lamps hang: the top of each (x, y, z), its size, its room. The four over the crew room's aisle hang 1 m further
/// out than in the design, over the bunks and the stairs: they come down to 2.04 m over the deck, into the head of a man as tall as Tex.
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

/// Every kind of prop of the ship's, once.
fn kinds() -> Vec<Kind> {
    let mut out: Vec<Kind> = vec![];
    for p in props() {
        if !out.contains(&p.kind) {
            out.push(p.kind);
        }
    }
    out
}

/// The game's props as they are read (`read`): one of each kind, in its mesh's own frame.
pub struct Stock {
    /// their meshes and materials, what each stops, and what wasn't found
    pub props: Props,
}

impl Stock {
    /// Reads them all from the archives in `dir`, `base` as `Props::read` has it. Blocks for about half a second.
    pub fn read(base: &Game, dir: &Path) -> Stock {
        Stock::read_from(base, dir, |k| k.from)
    }

    /// `read`, each kind from the archives `from` names for it.
    fn read_from(base: &Game, dir: &Path, from: impl Fn(&Kind) -> &'static [&'static str]) -> Stock {
        let wants: Vec<Want> = kinds().iter().flat_map(|k| k.things().map(|thing| Want { thing, from: from(k) }).collect::<Vec<_>>()).collect();
        Stock { props: Props::read(base, dir, &wants) }
    }

    /// What none of the archives gave, by name, with why: the ship goes without it.
    pub fn missing(&self) -> impl Iterator<Item = (&'static str, &str)> {
        let name = |thing: Thing| kinds().into_iter().find(|k| k.things().any(|t| t == thing)).map_or("prop", |k| k.name);
        self.props.missing.iter().map(move |(thing, why)| (name(*thing), why.as_str()))
    }

    /// Puts them down (`props`).
    pub fn furnish(&self) -> Furniture {
        let (mut out, mut stands) = (Furniture::default(), vec![]);
        for p in props() {
            let Some(geosets) = self.props.meshes.get(&p.kind.mesh) else { continue };
            // (one that nobody could tell what it stops would be walked through)
            let Some(surface) = p.kind.archetype.map_or(Some(&[][..]), |a| self.props.surfaces.get(&a).map(|s| &s[..])) else { continue };
            let Some(bounds) = bounds_of(geosets, |_, _| true) else { continue };
            let at = p.place(bounds);
            // (a geoset whose material no level has isn't drawn, as on a level)
            for g in geosets.iter().filter(|g| visible(&self.props.materials, g)) {
                out.shapes.place(Paint::plain((p.room, g.material)), g, |_| true, at, false);
            }
            let first = out.solid.len();
            out.solid.extend(surface.iter().map(|(t, material)| (t.map(|c| at.transform_point3(c)), *material)));
            // (what hangs, and the guns, `rooms::Rooms::galleries`, stand nowhere)
            let corners = || out.solid[first..].iter().flat_map(|(t, _)| *t).map(|c| c.xz());
            if p.roll == 0.0 && out.solid.len() > first {
                stands.push((p.room, corners().fold(Vec2::MAX, Vec2::min), corners().fold(Vec2::MIN, Vec2::max)));
            }
            out.count += 1;
        }
        out.blocker = fences(&stands).into_iter().map(|t| (t, HOLLOW_METAL)).collect();
        // the map on the crew room's table, the screens' picture twice along it
        if self.props.materials.has_material(SCREEN) {
            let (y, from) = (UPPER_DECK + 0.965, Vec3::new(0.0, UPPER_DECK + 2.0, 4.1));
            for z in [3.15, 4.1] {
                let corner = |x: f32, z: f32| Vec3::new(x, y, z);
                out.shapes.picture(Paint::plain((Room::Upper, SCREEN)), [corner(-1.1, z + 0.95), corner(-0.4, z + 0.95), corner(-0.4, z), corner(-1.1, z)], from);
            }
        }
        out
    }
}

/// The ship's furniture as it stands, in the ship's frame.
#[derive(Default)]
pub struct Furniture {
    /// how many props there are
    pub count: usize,
    /// what is drawn of them: a part for each space and material of the game's
    pub shapes: Shapes<(Room, u32)>,
    /// what they stop: the game's own surfaces, with their world materials
    pub solid: Vec<([Vec3; 3], u8)>,
    /// what holds people alone (`fences`)
    pub blocker: Vec<([Vec3; 3], u8)>,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The box round a made-up mesh, off its own origin: 0.4 wide, 1 high and 2 long.
    const BOX: (Vec3, Vec3) = (Vec3::new(1.0, 0.5, -3.0), Vec3::new(1.4, 1.5, -1.0));

    /// A prop at a place of its own, one that stands or one held by its middle.
    fn prop(held: bool, turn: f32, roll: f32, scale: Vec3) -> Prop {
        Prop { kind: Kind { held, ..CRATE }, at: Vec3::new(3.0, 2.0, -5.0), turn, roll, scale, room: Room::Main }
    }

    /// The box round `points`, less than a tenth of a millimetre out of `want` (from `at`) or the test fails.
    fn boxed(points: impl Iterator<Item = Vec3>, at: Vec3, want: (Vec3, Vec3), what: &str) {
        let (lo, hi) = points.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p - at), hi.max(p - at)));
        assert!(lo.abs_diff_eq(want.0, 1e-4) && hi.abs_diff_eq(want.1, 1e-4), "{what}: from {lo:.3} to {hi:.3}, not {:.3} to {:.3}", want.0, want.1);
    }

    /// A prop stands on the middle of its foot, turned and sized; a lamp hangs there; a gun's middle is there and its
    /// muzzle, its mesh's -z end, is up.
    #[test]
    fn a_prop_stands_where_it_is_put() {
        let corners = || [BOX.0, BOX.1].into_iter().flat_map(|x| [BOX.0, BOX.1].into_iter().flat_map(move |y| [BOX.0, BOX.1].map(|z| Vec3::new(x.x, y.y, z.z))));
        let v = Vec3::new;
        for (what, p, lo, hi) in [
            ("standing", prop(false, 0.0, 0.0, Vec3::ONE), v(-0.2, 0.0, -1.0), v(0.2, 1.0, 1.0)),
            ("turned", prop(false, 90.0, 0.0, Vec3::ONE), v(-1.0, 0.0, -0.2), v(1.0, 1.0, 0.2)),
            ("sized and turned", prop(false, 90.0, 0.0, v(0.5, 2.0, 0.25)), v(-0.25, 0.0, -0.1), v(0.25, 2.0, 0.1)),
            ("hung", prop(false, 0.0, 180.0, Vec3::ONE), v(-0.2, -1.0, -1.0), v(0.2, 0.0, 1.0)),
            ("held", prop(true, 0.0, -90.0, Vec3::ONE), v(-0.2, -1.0, -0.5), v(0.2, 1.0, 0.5)),
        ] {
            let at = p.place(BOX);
            boxed(corners().map(|c| at.transform_point3(c)), p.at, (lo, hi), what);
        }
        let (gun, side) = (prop(true, 0.0, -90.0, Vec3::ONE), prop(false, 90.0, 0.0, Vec3::ONE));
        assert!(gun.place(BOX).transform_vector3(Vec3::NEG_Z).y > 0.999);
        // (counterclockwise seen from above: its right side goes to the nose)
        assert!(side.place(BOX).transform_vector3(Vec3::X).z < -0.999);
    }

    /// The walls that keep people off the props stand upright from the deck up, each met from both sides: round one of them;
    /// round two that nobody gets through between, and what is between them; not between two farther apart, nor in
    /// different rooms; and none round what lies within another.
    #[test]
    fn fences_stand_round_the_props() {
        let stand = |room: Room, x: f32, z: f32| (room, Vec2::new(x, z), Vec2::new(x + 1.0, z + 2.0));
        let (alone, near, far) = (stand(Room::Main, 0.0, 0.0), stand(Room::Main, 1.5, 0.5), stand(Room::Main, 2.0, 0.5));
        let walls = fences(&[alone]);
        boxed(walls.iter().flatten().copied(), Vec3::ZERO, (Vec3::new(0.0, MAIN_DECK, 0.0), Vec3::new(1.0, OVER_JUMP, 2.0)), "its fence");
        let faces: Vec<Vec3> = walls.iter().map(|t| (t[1] - t[0]).cross(t[2] - t[0]) / 2.0).collect();
        assert!(faces.iter().all(|n| n.y.abs() < 1e-4));
        for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            // (one side of each of the two walls across it)
            let want = 2.0 * (OVER_JUMP - MAIN_DECK) * if way.x == 0.0 { 1.0 } else { 2.0 };
            let area: f32 = faces.iter().map(|n| n.dot(way)).filter(|a| *a > 1e-4).sum();
            assert!((area - want).abs() < 1e-3, "{area:.3} m2 facing {way}, not {want:.3}");
        }
        let count = |stands: &[Stand]| fences(stands).len() / walls.len();
        assert_eq!([count(&[alone, near]), count(&[near, alone]), count(&[alone, far]), count(&[alone, (Room::Upper, near.1, near.2)])], [3, 3, 2, 2]);
        boxed(fences(&[alone, near])[2 * walls.len()..].iter().flatten().copied(), Vec3::ZERO, (Vec3::new(1.0, MAIN_DECK, 0.5), Vec3::new(1.5, OVER_JUMP, 2.0)), "what is between");
        assert_eq!(count(&[alone, (Room::Main, Vec2::splat(0.2), Vec2::splat(0.7))]), 1);
    }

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
            let stock = Stock::read_from(&base, &dir, |k| k.from.get(n..=n).unwrap_or(k.from));
            assert_eq!(stock.missing().collect::<Vec<_>>(), [], "the {n}. choices");
            assert!(n > 0 || stock.props.archives.len() == 4, "read from {}", stock.props.summary());
        }
    }
}
