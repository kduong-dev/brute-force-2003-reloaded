//! A level file (levels-<name>.xmb, loaded with `Game::load_level`): the terrain mesh, the
//! placed objects, the sky, fog and lighting colours, and the level's own cameras.
//!
//!  Terrain     mesh-name: a mesh of terrain vertices (see `character::TERRAIN_VERTEX`), one
//!              geoset per texture layer; the first is the ground, the others are blended over
//!              it by their material's "alpha" mask, one 128 px mask across the 8 x 8 blocks of
//!              32 m (x and z -128..128; mask v runs toward -z).
//!  objects     every element with an object type (h_ff8051ee) and a <transform> (3 x 3,
//!              then the position): game objects, weapon and inventory pickups, start points...
//!              The type's objecttypes entry names its mesh archetype; light-usage says whether
//!              it stands indoors (`Placement::light_usage`).
//!  sky         <object mesh-name> at <position>, <background-color>
//!  fog         h_1a467f02: <color> (0-255), start-distance, end-distance
//!  cameras     camera-object transforms (the level's flyby cameras); by name with their FOV,
//!              the cutscenes' cameras (`LevelCamera`), and the path-objects their scripts move
//!              them along (`LevelPath`, #222)
//!  lights      light-object, by its type's `light-type` (objecttypes `<light>`,
//!              `Game::light_types`): directional (3) or point (1); colour h_f08eb2f3 (0-1), a
//!              directional one shining down the transform's -z. h_e02aba1c puts a light in the
//!              indoor pair, h_1f416687 in the outdoor pair (`LevelLight`); an object takes the
//!              pair its light-usage says (`Placement::light_usage`, `Geoset::indoor`), its lamps
//!              too (`LevelLamp`). Ambient: Terrain <ambient>, <object-ambient>,
//!              <character-ambient>.
//!  collision   the terrain blocks' collision surfaces (Terrain > blocks h_051ac63e) and the
//!              invisible blockers (blocker h_051ac63e + transform, and its physics-id: a
//!              blocker or a hinter, which only the AI meets, #292), see bf::collision
//!  buttons     the usable objects, the placements with reticule-action 1: a wall panel
//!              (world-button-object, h_16f22d4b) that sends its signal (h_eaf8a35b, 14 on
//!              every one) when used, or a console (a game-object: 37 in the campaign, #262)
//!              that sends USE_OBJECT; and those with reticule-action 6, the special uses (four
//!              game-objects: e05's two, e13's and m08_b's panels, #145) with their action, time
//!              and variant (`SpecialAction`)
//!  triggers    every element built on the game's trigger base (routers, timers, calculators,
//!              spawn-triggers, detectors, anim-triggers ...), read by `bf::triggers` and run by
//!              bf_play's trigger runtime (play_triggers.rs). A gate's panels reach its
//!              anim-triggers through a router (see `Level::button_opens`).
//!  radar       each placement's radar-contact (h_1905f381, else its type's), and the
//!              radar-triggers (radar-contact N on their h_0b6b92ba objects); those that act at
//!              the level's start (signal 13) are applied as it loads (`RadarTrigger`)
//!  patrols     the patrol points (`<patrol-point>`, and `<patrol-first-point>` the head of a
//!              chain), linked forward and back, grouped by their iD (`PatrolPoint`): the AI's
//!              patrol routes (bf_play's play_brain.rs, #227)
//!  points      every world point, all kinds (`<world-point>`, `<cover-point>` ...), with its
//!              flags, radius and links (`WorldPoint`): the Move To cursor's snap (bf_play's
//!              play_squad_menu.rs, #319) and the routes' graph (#242); a cover point with its
//!              facing, cone and peek / crouch / dodge bits (`CoverPoint`: ATTACK_COVER, #384)
//!  effects     the effect objects (`<effect-object>`, object-type 17) with their own
//!              attributes: lifetime, distance from the camera, the object they're attached to
//!              (`EffectObject`); started where they're placed (ale_fx `spawn_placed_effects`,
//!              #258) unless a spawn-trigger takes them as its template (`spawn_templates`)

use std::collections::{HashMap, HashSet};

use bevy::math::{Mat4, Vec3};

use super::bxml::Element;
use super::character::{Game, Geoset, H_PHYSICS_NAME, H_RADAR_CONTACT, LT_DIRECTIONAL, LT_POINT, LT_SPOT, YELLOW_CONTACTS};
use super::hash::h;
use super::triggers;
use super::weapon;

/// Battle of Bulgar's terrain half-extent (8 blocks of 16 cells of 2 m); see `Level::terrain_half`.
pub const TERRAIN_HALF: f32 = 128.0;
/// The terrain grid the vertex decoder assumes (`character::TERRAIN_*`: 65 vertices a row, 2 m):
/// the level's own grid is undone from it, see `Level::load`.
const DECODED_ROW: f32 = 65.0;
const DECODED_CELL: f32 = 2.0;
const H_TYPE: u32 = 0xFF80_51EE;
const H_FOG: u32 = 0x1A46_7F02;
/// A terrain block's baked light: 16 x 16 cell values.
const H_BAKED_LIGHT: u32 = 0xE2D7_9BAD;
/// Terrain cell size in metres (1, 2 or 4).
const H_TERRAIN_CELL: u32 = 0xE023_CDC9;
/// A light-object's colour (h_f08eb2f3, 0-1: the light's +0xf0..+0xf8, by its placement's
/// parser 0x14e700-0x14e8b0).
const H_LIGHT_COLOR: u32 = 0xF08E_B2F3;
/// A light-object's h_e02aba1c: the light's +0x94 bit 1 (0x14e7b4), what puts it in the indoor
/// pair (`LevelLight::indoor`).
const H_LIGHT_INDOOR: u32 = 0xE02A_BA1C;
/// A light-object's h_1f416687: +0x94 bit 2 (0x14e7f0), the outdoor pair (`LevelLight::outdoor`).
const H_LIGHT_OUTDOOR: u32 = 0x1F41_6687;

pub struct Placement {
    /// the element's name hash (game-object, start-point, ...)
    pub tag: u32,
    /// the object's own name (what triggers refer to it by)
    pub name: u32,
    /// object type name
    pub kind: u32,
    /// its mesh archetype, if it has one
    pub archetype: Option<u32>,
    pub transform: Mat4,
    /// its radar-contact (`character::H_RADAR_CONTACT`, the object's +0x7a) as the level starts:
    /// its own attribute (the placement's handler 0x15646f -> FUN_0015b310), else its type's
    /// default (`ObjectType::radar_contact`), then the radar-triggers that act at the level's
    /// start (`Level::radar_triggers`). e34's five missile racks and three h_e8589e7e devices 4,
    /// its device h_00bc61ab 2 (as read live in #141); 0 on every squad deathmatch map
    pub radar_contact: u8,
    /// its light-usage (the object's +0x44; the LU_ names at 0x3bf954): LU_INDOOR, LU_OUTDOOR,
    /// LU_GEOSET (each triangle says, `collision::MATERIAL_INDOOR`), 0 (LU_NONE) without one.
    /// Every game-object has one (m09_c: 52 indoor, 7 outdoor, 124 by geoset). It picks the light
    /// pair the object is drawn with (0x9f3c0) and whether a character standing on it is indoors
    /// (FUN_0012dab0), which the indoor and outdoor sound-triggers follow
    pub light_usage: u8,
    /// it has an orientation of its own (a <transform>, or an <ORIENTATION> with its <position>):
    /// a direction-point does, a world-point (a <position> alone) doesn't. A warp-trigger puts
    /// what it moves at such a point's whole transform, else at its position only (FUN_00200480,
    /// the point's +0xc interface asked for one)
    pub oriented: bool,
    /// a point's h_e6564e8a (H_POINT_RADIUS, a world point's +0x20 by its attribute handler
    /// FUN_000ecdc0): the arrival radius a route's walk takes at it when it's over 0 (FUN_00026d80);
    /// -1 without one (the tutorial's world points: -1 765 times, 1 165 times, a few 0.3-0.6)
    pub radius: f32,
    /// an item object's h_1cb7d5f2 (name not recovered): set down and live, as if placed by a
    /// character (the item object's attribute handler 0x14a0a0 sets +0x1bc bit 1 and calls its
    /// item set's +0x10: for a Sentry the mine is armed, play_sentry.rs). True on the tutorial's
    /// three mines (`<h_1d1d4f05>` item spawns of the Sentry h_e5f1f063), false on its pickups
    pub placed: bool,
    /// an item object's `item-alignment` (0x14a0c4: +0x1c0, the team a mine counts as its own,
    /// the ALIGN_ numbers): 1 (the enemies') on the tutorial's mines, -1 on its pickups; -1
    /// without one
    pub alignment: i64,
    /// a game object's `<static-effects objects>` (h_1e6b3e1a, name by hashing): the effect
    /// objects it keeps pointers to, 8 at most (its +0x88 + 8 x n weak pointers, which the
    /// attribute handler 0x156390 resolves by name, FUN_000d6ac0). FUN_0015a1d0 stops each as the
    /// object leaves the world (FUN_001586a0). Every name listed in the game's data is an effect
    /// object linked back to its lister (117 by a type 1 link, 278 by a type 2); 50 type 2
    /// effects and one type 1 are in no list (all but two on holders that never go: 0 or 40 hp,
    /// no debris list). Empty for the other tags
    pub static_effects: Vec<u32>,
}

impl Placement {
    /// Whether the crosshair can ever turn yellow over the object: a YELLOW_CONTACTS is its radar-contact as
    /// the level starts, or one of the level's radar-triggers, `triggers`, has it to give (whether that one is
    /// enabled yet or not). The invisible blocker close round such an object counts as the object to the
    /// crosshair's ray (`Arena::colour_blockers`, #700). 36 of the 54 levels' 2573 objects with a blocker can turn
    /// it yellow, and the blockers of 28 of them count, the missile racks' among these.
    pub fn can_turn_yellow(&self, triggers: &[RadarTrigger]) -> bool {
        let gives = |t: &RadarTrigger| YELLOW_CONTACTS.contains(&t.contact) && t.objects.contains(&self.name);
        YELLOW_CONTACTS.contains(&self.radar_contact) || self.name != 0 && triggers.iter().any(gives)
    }
}

/// A level camera-object (`<camera-object name h_1435f288 h_19bc8fdf h_125978e4><transform>`,
/// its attribute handler 0x6cb90): what a cutscene script's CAMERA entity of that name is bound to
/// (FUN_00175090 finds it among the world's objects by its name hash), looking down its -z.
/// `half_fov` is h_1435f288, the horizontal half angle in degrees: the handler hands the camera
/// twice it (FUN_0006e450 takes the whole horizontal angle; the aspect is 4:3); 30-45 on the
/// tutorial's. `near` / `far`: h_19bc8fdf and h_125978e4 (0.005 and 500 on the tutorial's).
#[derive(Clone, Debug)]
pub struct LevelCamera {
    pub name: u32,
    /// its type (h_ff8051ee): `camera` for the scripts' cameras; END_CAMERA for the views the end
    /// screen picks from (FUN_001092e0)
    pub kind: u32,
    pub transform: Mat4,
    pub half_fov: f32,
    pub near: f32,
    pub far: f32,
}

/// The camera type the end screen cuts the view to: as the end screen opens, FUN_001092e0 picks
/// one of the level's camera-objects whose type's name (+0xc, +8) is h_ee3b0d8c at random (the
/// game's random state 0x46cfd8) and shows the world through it. The tutorial has one,
/// h_046b169f at (-12.8, 27.4, -5.6): take12's view of the base behind MISSION SUCCESSFUL, its
/// camera point (-12.82, -5.63) in the watch log from 359.6 s.
pub const END_CAMERA: u32 = 0xEE3B_0D8C;

/// A level path-object (`<path-object name><transform><points><points time><transform>..`, its
/// attribute handler 0x16cca0): what a script's MOTION_PATH entity of that name is bound to. Its
/// keys (time in s, the 3 x 3 and position in the path's own frame: `transform` places them) are
/// what a START_PATH_ANIMATION follows (play_script.rs).
#[derive(Clone, Debug)]
pub struct LevelPath {
    pub name: u32,
    pub transform: Mat4,
    pub keys: Vec<(f32, Mat4)>,
}

/// A patrol point of the level: a `<patrol-point>` (type patrol_point, h_efd397a1: the world
/// point factory FUN_000ee070 makes it with FUN_000ec180, vtable 0x39e608, kind 11 by its +0x3c
/// slot 0x1031c0) or a `<patrol-first-point>` (h_09528bf8, type patrol_first_point h_0eef0757:
/// FUN_000ec5a0, vtable 0x39eac0, kind 12, slot 0x1f88a0), the head of a chain. The world keeps
/// both kinds, and only them, in one list (world+0x1d0: the add by kind at 0xdab13, jump table
/// 0xdb374), which GOAL_PATROL's start walks (FUN_0002af70). The tutorial has two chains: iD 1, a
/// head at (18.8, 35.2) and ten points north to (52.2, 76.9); iD 2, a head by the base's gate at
/// (-37.7, 0.1) and thirteen points through the base to (-78.6, 47.6).
#[derive(Clone, Debug)]
pub struct PatrolPoint {
    pub name: u32,
    /// its `<position>`
    pub at: Vec3,
    /// a chain's head (kind 12), else a patrol point (kind 11)
    pub head: bool,
    /// `iD`: the low 12 bits of the object's +0x24 (the world point attribute handler
    /// FUN_000ecdc0, h_f3dd6750): the chain it belongs to. GOAL_PATROL takes the head whose iD is
    /// the nearest point's (FUN_0002af70 compares `(+0x24 ^ +0x24) & 0xfff`)
    pub group: i64,
    /// forward-object and backward-object (FUN_000eddd0: +0x3c / +0x44, the links of the chain;
    /// 0 none) and trigger-object (+0x4c: a trigger sent an event as a patroller reaches the point,
    /// FUN_00026940; none in the tutorial)
    pub forward: u32,
    pub backward: u32,
    pub trigger: u32,
    /// h_e6564e8a (+0x20, FUN_000ecdc0; -1 none, 0.3 at least when 0-0.25): the point's own
    /// arrival radius, which replaces the walk's when it's above 0 (FUN_00026d80). The tutorial's
    /// base chain has 1 on its four points by the gate, the rest -1
    pub radius: f32,
}

/// A world point of the level: any of its point elements (`<world-point>`, the AI's navigation
/// points, type h_f95afb93, 1015 on e34; `<cover-point>`, `<door-point>`, `<patrol-point>`,
/// `<progress-point>` ... 19 kinds in the game's levels, every one carrying the three flags
/// below and only they), as the world point factory FUN_000ee070 makes each (the plain world point
/// FUN_00059b60, which the others build on) and the world keeps every one, whatever its kind, in
/// its list at world+0x110 (FUN_000daa10's add for object type 14, OT_WPOINT: each kind's case
/// puts it there, some in a second list too). The Move To cursor snaps to them (#319,
/// play_squad_menu.rs, FUN_0004d630 on world+0x110); #242's routes walk their links.
#[derive(Clone, Debug)]
pub struct WorldPoint {
    pub name: u32,
    /// the element's type, h_ff8051ee (h_f95afb93 a plain world point, h_126f47a3 a cover point,
    /// h_efd397a1 a patrol point ...: FUN_000ee070's switch)
    pub kind: u32,
    /// its `<position>`
    pub at: Vec3,
    /// the object's +0x24 as the attribute handler FUN_000ecdc0 leaves it: `iD` in the low 12
    /// bits, h_09aeb0fa bit 13, h_0bb771a2 bit 14, h_1346678f bit 15 (FUN_00059b60 sets 14 and
    /// clears 12, 13 and 15 first; every point in the data has all three). Its upper half holds
    /// 0xffff from the constructor (+0x26), as #33 take08's reads show (ffff4000)
    pub flags: u32,
    /// h_e6564e8a (+0x20): its own arrival radius (-1 none; 0.3 at least when 0-0.25)
    pub radius: f32,
    /// h_e3439383 (+0x2c, FUN_0020d220): the points it links to, by name, one way each and in the
    /// data's order (the route graph, bf/nav.rs: the search walks a point's own list, +0x30)
    pub links: Vec<u32>,
    /// the object's +0x28 as the level leaves it: bit 2 (valid) from the constructor
    /// (FUN_00059b60 starts it at 4), and bit 4 (`WorldPoint::NO_SKIP`) when its h_ed6a7490 lists
    /// any object (the attribute handler FUN_000ecdc0 sets it when FUN_0001bb00, "is the list
    /// empty", says no, and keeps nothing else of the list). 175 of the tutorial's 1070 points
    /// have it, 27 of e34's 1286. The waypoint triggers change bit 2 at run time (bf/nav.rs)
    pub state: u32,
    /// a `<cover-point>`'s or `<hide-point>`'s own record (`CoverPoint`: #384 for the cover points, #453 for the
    /// hide points, which share its base); None for every other kind
    pub cover: Option<CoverPoint>,
}

/// A `<cover-point>`'s own record (#384; the object FUN_000ec070 makes: the oriented point's
/// constructor FUN_000ebdc0, then the cover point's vtable 0x39e658, whose attribute handler at
/// +0x14 is FUN_000edc40 over the oriented point's FUN_000ed030 and FUN_000ecfe0). ATTACK_COVER's
/// pick and update read it (bf_play's play_cover.rs). The tutorial has 56 cover points, e23 172,
/// sdm_e34 102.
///
/// A `<hide-point>` (#453: FUN_000ebf10, vtable 0x39e958) is the same oriented point (FUN_000ebdc0 and the
/// attribute handlers FUN_000ed030 / FUN_000ecfe0 for `ORIENTATION`, `fov-angle` and `fov-distance`) without
/// the cover bits: its `flags` is 0 and its `fov` is the data's as it is (its vtable +0x30 is the no-op 0x50b40,
/// where the cover point's 0xedc20 raises a value under 60 to 60). GOAL_HIDE's filter reads its facing and cone
/// like a cover point's (bf_play's play_hide.rs). 100 hide points over 16 levels (e34 15, e16 11, e23 7, e40 5);
/// e13 has none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoverPoint {
    /// `ORIENTATION` (h_0c3008e9, FUN_000ecfe0 -> FUN_000ee4d0): the nine numbers in the data's
    /// order at +0x38..+0x58, a 3x3 frame whose columns are the point's axes; the identity without
    /// one (FUN_000ebdc0). `facing` and `right` read it
    pub orientation: [f32; 9],
    /// `fov-angle` (+0x5c, FUN_000ed030): the whole angle of the cone the point faces (degrees),
    /// 100 without one (FUN_000ebdc0), held at 60 at least (the vtable's +0x30, 0xedc20: a value
    /// under 0x3a2220's 60 is set to 60; its caller isn't traced, read as the load's finish). The
    /// data's are 60 and 100
    pub fov: f32,
    /// `fov-distance` (+0x60, FUN_000ed030): 300 without one (FUN_000ebdc0) and in every point of
    /// the data; nothing of the cover code reads it
    pub fov_distance: f32,
    /// +0x64's bits 0-4 from FUN_000edc40 (`LEFT`, `RIGHT`, `CROUCH`, `CROUCH_FIRE`, `DODGE`);
    /// FUN_000ec070 starts the byte at 0x33 (bits 0, 1, 4 and 5 set), so a point that doesn't name
    /// one keeps left, right and the dodge on. Bit 5, set-valid, is `nav::Node::cover`, bit 6 (a
    /// short dodge used) `nav::Node::dodged`: run-time state, not the data's
    pub flags: u8,
}

impl CoverPoint {
    /// +0x64 bit 0, `enable-left` (0xff312bcf): ATTACK_COVER's peek may go to the point's left
    /// (FUN_00047b40).
    pub const LEFT: u8 = 1 << 0;
    /// +0x64 bit 1, `enable-right` (0x028fe724): its peek may go right (FUN_00047d40).
    pub const RIGHT: u8 = 1 << 1;
    /// +0x64 bit 2, h_18ed19af (name not recovered): ATTACK_COVER crouches at the point (its state
    /// 2, FUN_0002fd40 0x30124); with a type that has an MT_CROUCH motion and no `DODGE` it's a
    /// crouch point, whose peek is the pop-up (state 8). Read as "crouch here" by that use.
    pub const CROUCH: u8 = 1 << 2;
    /// +0x64 bit 3, h_f9f3561f (name not recovered): at a crouch point with the character in its
    /// crouch (char+0x1f8 = 6, MT_CROUCH), ATTACK_COVER's state 9: it stays crouched and fires
    /// (0x3015a). Read as "fire from the crouch" by that use.
    pub const CROUCH_FIRE: u8 = 1 << 3;
    /// +0x64 bit 4, `enable-dodge` (0xe49340c5): the peeks may be dodge motions (FUN_00047b40 /
    /// FUN_00047d40), and the point is no crouch point.
    pub const DODGE: u8 = 1 << 4;
    /// FUN_000ec070's start for the byte: bits 0, 1, 4 and 5 (`(b & 0xb3) | 0x33`, bit 5 being
    /// set-valid, kept in `nav::Node::cover`).
    const START: u8 = Self::LEFT | Self::RIGHT | Self::DODGE;
    /// FUN_000ebdc0's fov-angle and fov-distance (0x42c80000, 0x43960000).
    const FOV: f32 = 100.0;
    const FOV_DISTANCE: f32 = 300.0;
    /// 0xedc20's floor for fov-angle ([0x3a2220] = 60.0, and 0x42700000 written).
    const FOV_LEAST: f32 = 60.0;

    /// The point's facing (unit): the frame's third column negated, (-m[2], -m[5], -m[8])
    /// (FUN_00023140 reads +0x40, +0x4c, +0x58 negated; ATTACK_COVER's update sets the brain's
    /// look to it through FUN_0001fdd0, 0x2fea4). e23's h_157fd721, take06's cover point, faces
    /// (0.44, 0, 0.90): toward the road Tex stood on, 13 degrees off the line to him.
    pub fn facing(&self) -> Vec3 {
        let m = &self.orientation;
        Vec3::new(-m[2], -m[5], -m[8])
    }

    /// The point's right (FUN_0001fd10 on the frame: its first column, (m[0], m[3], m[6])), the
    /// facing turned a quarter clockwise seen from above (the world's y is up): the peek to the
    /// right steps along it, to the left against it (FUN_00047d40, FUN_00047b40).
    pub fn right(&self) -> Vec3 {
        let m = &self.orientation;
        Vec3::new(m[0], m[3], m[6])
    }
}

/// A `<cover-point>`'s element type (its h_ff8051ee), `nav::kind::COVER`'s.
const H_COVER_POINT: u32 = 0x126F_47A3;
/// The cover point's attributes (FUN_000edc40 and FUN_000ed030 compare these hashes; the names
/// are the data's): enable-left, enable-right, h_18ed19af, h_f9f3561f, enable-dodge, in bit
/// order, and fov-angle, fov-distance.
const H_COVER_BITS: [u32; 5] = [0xFF31_2BCF, 0x028F_E724, 0x18ED_19AF, 0xF9F3_561F, 0xE493_40C5];
const H_FOV_ANGLE: u32 = 0xFF3A_E2C4;
const H_FOV_DISTANCE: u32 = 0xF21A_1C0B;
/// The oriented point's `ORIENTATION` (0x0c3008e9, FUN_000ecfe0).
const H_ORIENTATION: u32 = 0x0C30_08E9;

/// A `<hide-point>`'s element type (its h_ff8051ee), `nav::kind::HIDE`'s (#453).
const H_HIDE_POINT: u32 = 0x1038_C10E;

/// The oriented point's three attributes of element `e` (FUN_000ecfe0 `ORIENTATION`, FUN_000ed030 `fov-angle` and
/// `fov-distance`) over the constructor FUN_000ebdc0's starts (the identity frame, 100, 300): the frame and the two
/// numbers as the data gives them, before any vtable's floor.
fn oriented(e: &Element) -> ([f32; 9], f32, f32) {
    let num = |k: u32, or: f32| e.attr(k).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(or);
    let o = floats(e.child(H_ORIENTATION));
    let orientation = if o.len() >= 9 { [o[0], o[1], o[2], o[3], o[4], o[5], o[6], o[7], o[8]] } else { [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
    (orientation, num(H_FOV_ANGLE, CoverPoint::FOV), num(H_FOV_DISTANCE, CoverPoint::FOV_DISTANCE))
}

/// A cover point's record from its element `e` (see `CoverPoint`): each attribute over the
/// constructors' starts.
fn cover_point(e: &Element) -> CoverPoint {
    let (orientation, fov, fov_distance) = oriented(e);
    let mut flags = CoverPoint::START;
    for (bit, &k) in H_COVER_BITS.iter().enumerate() {
        if let Some(v) = e.attr(k).and_then(|v| v.as_i64()) {
            flags = if v != 0 { flags | 1 << bit } else { flags & !(1 << bit) };
        }
    }
    CoverPoint { orientation, fov: fov.max(CoverPoint::FOV_LEAST), fov_distance, flags }
}

/// A hide point's record from its element `e` (#453, see `CoverPoint`): the oriented point's attributes with no
/// floor on the fov-angle and none of the cover bits.
fn hide_point(e: &Element) -> CoverPoint {
    let (orientation, fov, fov_distance) = oriented(e);
    CoverPoint { orientation, fov, fov_distance, flags: 0 }
}

impl WorldPoint {
    /// +0x28 bit 2: valid, a point the route search may expand (`nav::VALID`).
    pub const VALID: u32 = 1 << 2;
    /// +0x28 bit 4: set by a non-empty h_ed6a7490; a route's look-ahead skip is never taken
    /// through such a point (FUN_00026d80, `nav::NO_SKIP`).
    pub const NO_SKIP: u32 = 1 << 4;
    /// +0x24 bit 14: h_0bb771a2 (true on every point of the data but none).
    pub const BIT_14: u32 = 1 << 14;
    /// +0x24 bit 15: h_1346678f (true on a few: 8 of e34's 1015 world points, 18 of its cover
    /// points).
    pub const BIT_15: u32 = 1 << 15;
    /// +0x24 bit 13: h_09aeb0fa: FUN_00054ec0 adds 0.5 to the stealth score of a character whose own
    /// point has it (#389). True on 14 of e23's 1138 points and on many campaign levels' (e01 91, m05_c
    /// 241), on none of the tutorial's or e34's.
    pub const BIT_13: u32 = 1 << 13;
}

/// A world point's three flags and the 12 bits of its iD (FUN_000ecdc0, see `WorldPoint::flags`).
const H_POINT_BIT_14: u32 = 0x0BB7_71A2;
const H_POINT_BIT_13: u32 = 0x09AE_B0FA;
const H_POINT_BIT_15: u32 = 0x1346_678F;
/// A world point's links (FUN_000ecdc0's h_e3439383, read through FUN_0020d220 into +0x2c).
const H_POINT_LINKS: u32 = 0xE343_9383;
/// A world point's h_ed6a7490 (FUN_000ecdc0 compares 0xed6a7490): an object list whose only
/// trace is +0x28 bit 4 when it isn't empty (`WorldPoint::NO_SKIP`).
const H_POINT_NO_SKIP: u32 = 0xED6A_7490;

/// A placed effect object (`<effect-object h_ff8051ee=TYPE name lifetime h_0e528ccb ..>
/// <transform><parent Type parent>`): an object of an effect type (objecttypes `<effect>`,
/// `character::EffectType`) that runs from the level's start, as the world ticks every object it
/// holds (the effect object's tick 0x21b7a0). The tutorial has 34: 18 xfly, 7 xbfly, 3
/// slava-fuzz, the lava's lights and pools, and the three spawn-triggers' templates (the lava
/// jet, the farcast pads), which aren't in the world until spawned (`Level::spawn_templates`).
#[derive(Clone, Debug)]
pub struct EffectObject {
    pub name: u32,
    /// its effect type (h_ff8051ee)
    pub kind: u32,
    pub transform: Mat4,
    /// `lifetime` (h_0f85824e): the seconds it runs. The placement's handler (0x21c000) stores it
    /// at the object's +0xa4 over the type's max-life the object took first (0x21a1ca); the tick
    /// takes the object away once its age (+0xa8, the placement's h_f12204b2) reaches it, at its
    /// first tick for a 0 (0x21b8e0). FLT_MAX on 1146 of the 1453 placements no spawn-trigger
    /// takes, 7837787 (90 days) on 259, 0 on one (e01's exp_gasmain). None without one
    pub lifetime: Option<f32>,
    /// h_0e528ccb: how far in front of the camera a camera-attached one sits (the object's +0xac,
    /// 0x21c000; FUN_0021a700 reads it), over its type's h_f639899a. 0 on every placement of a
    /// camera-attached type. The placement's own h_1e40fd68 isn't read on loading: 0x21c000 only
    /// writes the object's flag out when it's saved, so the type's flag decides
    /// (`EffectType::camera`). None without one
    pub distance: Option<f32>,
    /// h_eec9dd8d, the placement's user parameter (0x21c000 stores it at the object's +0xb8: the
    /// value a restart takes, FUN_0021c500). It isn't what a placed object runs at: that is its
    /// type's h_0c88c46c, which the set-up gave it (`EffectType::user`, 0x21a1fc), and the
    /// placement's h_eec9dd8d is never written into the object's +0xbc. A **clone** of the
    /// placement (a spawn-trigger whose template another trigger names too, FUN_000da730) does
    /// run at it: its copy-from, 0x21a5d0, writes the template's +0xb8 into both +0xb8 and +0xbc,
    /// unclamped (#631). On every one of the 2467 placements (1 on 2341, 0 on 115, 0.3 / 0.5 / 0.6
    /// / 0.7 on eleven; every farcast pad's is 0 or 1). None without one
    pub user: Option<f32>,
    /// the object it's attached to by a `<parent Type="1" parent=NAME>` link (0 for none, or for
    /// the other link types): FUN_0015ed30 moves it with that object, and FUN_0021a700 takes it
    /// away once that object is gone (its link's object pointer cleared, the object's +0x10c bit
    /// 1 clear). e01's barrel fires sit on its breakable barrels so (118 placements have such a
    /// link)
    pub parent: u32,
    /// the object whose hardpoint it sits at, by a `<parent Type="2" parent=NAME>` link (0 for
    /// none): the torches and sconces (328 placements). FUN_0021a700 doesn't take such an effect
    /// away when its object is gone, but the object's own removal stops its static effects
    /// (FUN_0015a1d0, from FUN_001586a0): the emitters go and the particles out finish
    pub holder: u32,
    /// what its link finds at its first tick (`Link`): an object link that finds no object
    /// (the level's empty `parent=""`) cuts the effect off then (detaches it, FUN_0021a700; #327)
    pub link: Link,
}

/// light-usage LU_INDOOR (the LU_ name table 0x3bf954: LU_NONE 0, LU_INDOOR 1, LU_OUTDOOR 2,
/// LU_GEOSET 3).
pub const LU_INDOOR: u8 = 1;
/// light-usage LU_OUTDOOR.
pub const LU_OUTDOOR: u8 = 2;
/// light-usage LU_GEOSET: indoors where its triangles say so (`collision::MATERIAL_INDOOR`).
pub const LU_GEOSET: u8 = 3;

/// A radar-trigger (`<radar-trigger radar-contact=N h_e2145a6c=T h_12b33046=B>`): on
/// TRIG_ACT_OPERATE its action handler (0x207230) sets radar-contact N, with a time T, on each
/// object in its h_0b6b92ba list (FUN_0015b310 at 0x207321). Only those acting on the level's
/// start are run (`Level::load`); the others wait for the level's trigger runtime.
pub struct RadarTrigger {
    pub name: u32,
    /// `enabled` (+0x3d bit 0): a disabled one runs only the base actions (0x207236)
    pub enabled: bool,
    /// `radar-contact` (+0x40): the value it sets
    pub contact: u8,
    /// h_e2145a6c (+0x44): the time it gives the objects (s; the radar's blink, #160)
    pub time: f32,
    /// h_12b33046 (+0x48): with a 2 or a 3, a cue follows (FUN_00179d60; inferred to be a sound)
    pub cue: bool,
    /// its entries (h_031cd9f5 > base): (signal, action), the TRIG_SIG_ and TRIG_ACT_ enums
    pub on: Vec<(i64, i64)>,
    /// the objects it sets (h_0b6b92ba objects)
    pub objects: Vec<u32>,
}

/// TRIG_SIG_FIRST_UPDATE (the TRIG_SIG_ name table 0x3bef5c): every enabled trigger sends it to
/// itself once, at the level's start (FUN_001fe610 / FUN_001fe660).
pub const TRIG_SIG_FIRST_UPDATE: i64 = 13;
/// TRIG_ACT_OPERATE (the TRIG_ACT_ name table 0x3bed0c): what a radar-trigger sets its value on.
pub const TRIG_ACT_OPERATE: i64 = 1;

/// A directional light of the level: a light-object whose type's `light-type` is
/// LT_DIRECTIONAL (h_e1cac6f7, h_f5302dc6, h_157b3160, h_e8d6efe4 in the game's data; 146 + 15
/// placements). The game lights an object with two of them, a pair (FUN_000dcc10): its
/// light-usage picks the pair (the wrapper material's draw 0x9f3c0: LU_INDOOR the indoor one,
/// LU_OUTDOOR the outdoor one, LU_GEOSET each geoset's own flag), and a light belongs to the pair
/// its flags say, either or both (the tutorial's fill lights both). The three types' records are
/// alike field for field: nothing in them says key or fill.
#[derive(Clone, Copy, Debug)]
pub struct LevelLight {
    /// its type (h_ff8051ee) and its own name
    pub kind: u32,
    pub name: u32,
    pub color: [f32; 3],
    /// the way the light shines (world, unit length): minus the third column of its transform,
    /// which FUN_000dcc10 hands the shaders as the way toward the light (the matrix's bytes 8,
    /// 0x14 and 0x20)
    pub dir: Vec3,
    /// that column's length: the shaders take N.L against the column as it is (vertex program
    /// 0x19's `max(0, n . c16)`; FUN_000dcc10 copies it unnormalised), so a hand-made transform
    /// whose column is short lights that much less (e40's key 0.944, its outdoor fill 0.834; 34
    /// of the 161 placements are off by over 2%)
    pub strength: f32,
    /// h_e02aba1c: one of the indoor pair
    pub indoor: bool,
    /// h_1f416687: one of the outdoor pair
    pub outdoor: bool,
    /// its type's `enable-specular` (`Game::light_specular`): FUN_000dcc10 puts it in its pair's
    /// slot 0 (`file_slots`)
    pub specular: bool,
}

/// FUN_000dcc10's two slots for one pair, its lights in the order it meets them (0xdcc8e-0xdccf4):
/// a light whose type's +0x50 bit 3 is set (enable-specular, `LevelLight::specular`: the light
/// type copy 0x14e3d5) takes slot 0 if it's free, else slot 1; any other takes slot 1, moving
/// the one there to slot 0 if that's free; with both taken the rest are passed over. So a key
/// (enable-specular) and a fill give the key slot 0 whatever their order; two fills, the one met
/// second; one fill alone, slot 1 and slot 0 empty.
pub fn pair_slots_of<'a>(lights: impl Iterator<Item = &'a LevelLight>) -> [Option<&'a LevelLight>; 2] {
    let (mut slot0, mut slot1): (Option<&LevelLight>, Option<&LevelLight>) = (None, None);
    for l in lights {
        if l.specular {
            if slot0.is_none() {
                slot0 = Some(l);
            } else if slot1.is_none() {
                slot1 = Some(l);
            }
        } else if slot1.is_none() || slot0.is_none() {
            if slot1.is_some() {
                slot0 = slot1;
            }
            slot1 = Some(l);
        }
    }
    [slot0, slot1]
}

/// FUN_000dcc10's two slots for the indoor pair (`indoor`) or the outdoor one, [slot 0, slot 1],
/// from a level's directional lights in the level file's order (`Level::lights`). It walks the
/// world's directional list (+0x22c) from the front, and 0x14f2a0 puts each new directional light
/// at that list's front, so it meets the pair's lights last to first, slotting them by
/// `pair_slots_of`: a key (enable-specular) and a fill give the key slot 0 whichever the file
/// lists first (sdm_e34 and sdm_e13 list the key first, e40 and the tutorial second); two keys or
/// two fills, the file's second; one key alone, slot 0 (mp3); one fill alone, slot 1 with slot 0
/// empty.
pub fn file_slots(lights: &[LevelLight], indoor: bool) -> [Option<&LevelLight>; 2] {
    pair_slots_of(lights.iter().rev().filter(|l| if indoor { l.indoor } else { l.outdoor }))
}

impl LevelLight {
    /// Its colour as it lights a surface facing it: `color` x `strength` (0-1, gamma terms).
    pub fn lit_color(&self) -> [f32; 3] {
        self.color.map(|c| c * self.strength)
    }
}

/// A light-object's colour (h_f08eb2f3; white without one) and its pairs (h_e02aba1c the indoor,
/// h_1f416687 the outdoor), as `Level::load` reads every light-object's.
fn light_record(e: &Element) -> ([f32; 3], bool, bool) {
    let c = floats(e.child(H_LIGHT_COLOR));
    let color = if c.len() >= 3 { [c[0], c[1], c[2]] } else { [1.0; 3] };
    let flag = |k: u32| e.attr(k).and_then(|v| v.as_i64()).is_some_and(|v| v != 0);
    (color, flag(H_LIGHT_INDOOR), flag(H_LIGHT_OUTDOOR))
}

/// A directional light-object of type `kind` named `name` (its `light_record`), where `placed` puts
/// it: the way it shines and how strongly from its transform's third column (`LevelLight::dir`,
/// `strength`); `specular`, its type's enable-specular.
fn directional(kind: u32, name: u32, (color, indoor, outdoor): ([f32; 3], bool, bool), placed: Mat4, specular: bool) -> LevelLight {
    LevelLight {
        kind, name, color, indoor, outdoor, specular,
        dir: -placed.z_axis.truncate().normalize_or_zero(),
        strength: placed.z_axis.truncate().length(),
    }
}

/// A level file's directional lights, in the file's order, read as `Level::load` reads them, by
/// `types` (a light type's `light-type` and enable-specular: `Game::light_types`,
/// `Game::light_specular`), and its object ambient (`object_ambient_in`), without the rest of the
/// level: bf_play's map lighting copies a level's outdoor pair and ambient so (#704, its "as level"
/// presets). Only the lights placed by their own transform: every one of the game's 161
/// directional placements is (their `<parent>` is of type 0, decompiled/xml levels-*.xml); one hung
/// on a `<parent>` link is passed over here.
pub fn lighting_of(root: &Element, types: impl Fn(u32) -> Option<(i64, bool)>) -> (Vec<LevelLight>, [f32; 3]) {
    let all = root.walk();
    let lights = all.iter().filter(|e| e.name == h("light-object")).filter_map(|e| {
        let kind = hash(e, H_TYPE);
        let (light_type, specular) = types(kind)?;
        let hung = e.child(H_PARENT).and_then(|p| p.attr(h("Type")).and_then(|v| v.as_i64())).is_some_and(|t| t == PARENT_OBJECT || t == PARENT_HARDPOINT);
        if light_type != LT_DIRECTIONAL || hung {
            return None;
        }
        let placed = transform(&floats(e.child(h("transform"))))?;
        Some(directional(kind, hash(e, h("name")), light_record(e), placed, specular))
    }).collect();
    (lights, object_ambient_in(&all))
}

/// A level's object ambient (`<object-ambient>`, the first of the file's walk; a grey of 0.15 without
/// one): `Level::ambient`.
fn object_ambient_in(all: &[&Element]) -> [f32; 3] {
    let a = floats(all.iter().find(|e| e.name == h("object-ambient")).copied());
    if a.len() >= 3 { [a[0], a[1], a[2]] } else { [0.15; 3] }
}

/// A point light: a light-object whose type's `light-type` is LT_POINT (h_ea460e64, h_e81ba579,
/// h_087ae059, h_09020c30, h_f1557cc8, h_ff66877a: 1290 + 959 placements). Its place, colour
/// (0-1), the distance it reaches (`range`, m) and its `falloff` (an enum: 3 or 4 on every one;
/// unnamed in the schema). An object takes the lamps of its pair only: FUN_0009f0b0 gathers a
/// block's lamps from those with the light's +0x94 bit 2 (h_1f416687) for the outdoor pair, bit
/// 1 (h_e02aba1c) for the indoor one (its fourth argument, the pair 0x9f3c0 picked, 0x9f688); one
/// with neither lights nothing (32 on m09_c).
pub struct LevelLamp {
    /// its type (h_ff8051ee) and its own name
    pub kind: u32,
    pub name: u32,
    pub at: Vec3,
    pub color: [f32; 3],
    pub range: f32,
    pub falloff: i64,
    /// h_e02aba1c: lights what the indoor pair lights
    pub indoor: bool,
    /// h_1f416687: lights what the outdoor pair lights (characters, LU_OUTDOOR on 535 of the
    /// 542 placed ones)
    pub outdoor: bool,
    /// the placed object it hangs on by a `<parent>` link of type 1 or 2 (0 for none, or for a
    /// parent that isn't a placed object): the light-object's tick (0x14f1d0) takes it away once
    /// its link's object is gone (FUN_0015ed30 returns 1), so the lamp goes out with that object
    /// (`bf_play`'s play_lamps.rs). 15 lamps hang on a breakable one: the torches' glows (m01_a,
    /// m01_b, m05_b, m05_y, e05, m08_a) and m14_d's three
    pub parent: u32,
}

/// A light-object the demo doesn't draw: its type, its name and why.
pub struct OtherLight {
    pub kind: u32,
    pub name: u32,
    pub why: &'static str,
}

/// Why a light-object isn't drawn (`OtherLight`): an effect object's light. 373 point lights
/// (all 159 h_09020c30, 214 h_e81ba579) hang on an effect-object (`<parent Type="1">`, at its
/// origin): the effect types that carry one name its type (their h_f8c6a8b4) and an ALE
/// light-effect, which drives it (the light binds to its parent effect as it's made, 0x14f370 ->
/// FUN_0021c1c0, and FUN_0021d270 sets its colour from the light effect each update; their own
/// colour is 1 1 1 and range 10 on every one). The placed effect objects run their light-effect
/// as lights of their own (ale_fx `spawn_placed_effects`, #258), so these aren't drawn again.
/// They go as their effect object does (their tick, 0x14f1d0).
pub const EFFECT_LIGHT: &str = "its effect object's light (drawn by the effect's light-effect, #258)";
/// Why a light-object isn't drawn: a spot light (LT_SPOT; none in the game's data).
pub const SPOT_LIGHT: &str = "a spot light";
/// Why a light-object isn't drawn: its type isn't a light type the loaded objecttypes know.
pub const NO_LIGHT_TYPE: &str = "no light type of that name";
/// Why a light-object isn't drawn: its parent (`<parent Type="1">`) isn't among the level's
/// placements.
pub const NO_PARENT: &str = "its parent isn't placed";
/// Why a light-object isn't drawn: its `<parent>` link finds no object or hardpoint (`Link`), so
/// the game takes it away at its first tick (0x14f1d0, FUN_0015ed30 returns 1; #327).
pub const LINK_GONE: &str = "its link finds no object or hardpoint: taken away at its first tick";

/// An object the player uses with X (a placement with `reticule-action` 1, RACT_USE): a wall
/// panel (world-button-object) or a console (a plain game-object: 37 of the campaign's, in 14
/// zones, #262). Its name, placement and the event it sends when used. A panel sends its signal
/// h_eaf8a35b (+0x1b0) and data h_f1660a0d (+0x1b4; -1 when not given, its constructor
/// FUN_00162e90), through 0x163060 to its listeners; a console the game object's own use
/// (FUN_00158140, vtable +0x138 of the plain game-object vtables): USE_OBJECT (14) with data -1.
pub struct Button {
    pub name: u32,
    /// its object type (h_ee4c83c9 for the gate panels, h_08e82f12 for e34's consoles)
    pub kind: u32,
    pub transform: Mat4,
    pub signal: i64,
    /// h_f1660a0d: the event's data (-1 when not given)
    pub data: i64,
    /// a console (a game-object, whose use is FUN_00158140's), not a panel (a world-button-object,
    /// 0x163060's)
    pub console: bool,
    /// a special use's object (reticule-action 6, RACT_SPECIAL_USE: #145): its action, time and
    /// variant; None for a plain use (reticule-action 1)
    pub special: Option<SpecialAction>,
}

/// A special-use object's fields (#145; todo/145 leads §1.1): what a placement with
/// `reticule-action` 6 (RACT_SPECIAL_USE, the RACT_ table 0x3beb64) asks of its user. The game's
/// object reads them into +0x110, +0x114 and +0x71 bit 6 (the property trigger 0x20b730 sets the same
/// three, from h_06761f1c / h_ea199c91 / h_e8ce605a). The four placements in the data (e05's console
/// h_e2b59f15 and radar target h_0a86839d, e13's panel h_14908485, m08_b's panel h_1ccbf2eb) are all
/// action 1 with the high variant; e13's time is 120, the others' 5.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpecialAction {
    /// h_0b8f1337 (object +0x110): the SA_ action (the table 0x3bec64: 1 SYSTEM_BYPASS, 2
    /// BARRIER_BASH, 3 DISARM, 4 SILENT_KILL)
    pub action: i64,
    /// h_ed287bc6 (+0x114): the action's time in seconds, the countdown (FUN_00121860 copies it into
    /// the user's +0x584 / +0x588), and the prompt's difficulty word (FUN_000aa340)
    pub time: f32,
    /// h_0c3eae3f (+0x71 bit 6): the low variant (its user's MT 39 SPECIAL_USE_C_START and
    /// `bypass_idle_lo`); clear, the high one (MT 37, `bypass_idle_hi`)
    pub low: bool,
}

/// RACT_USE and RACT_SPECIAL_USE (the RACT_ table 0x3beb64): the `reticule-action` of a plain usable
/// object (#262) and of a special use's (#145).
const RACT_USE: i64 = 1;
const RACT_SPECIAL_USE: i64 = 6;
/// A special use's attributes on its placement (`SpecialAction`; names not recovered): the action
/// (h_0b8f1337), its time (h_ed287bc6) and the low variant (h_0c3eae3f).
const H_SPECIAL_ACTION: u32 = 0x0B8F_1337;
const H_SPECIAL_TIME: u32 = 0xED28_7BC6;
const H_SPECIAL_LOW: u32 = 0x0C3E_AE3F;
/// A special use's time when its placement doesn't give one: every type's default h_ea199c91 is 5
/// (objecttypes-*.xml; the four placements give theirs).
const SPECIAL_TIME_DEFAULT: f32 = 5.0;

/// What a plain game object's use sends (FUN_00158140: the event {14, iD 0, the user, data -1}
/// sent by FUN_001fe3d0): USE_OBJECT,
/// `bf::triggers::sig::USE_OBJECT`.
const CONSOLE_SIGNAL: i64 = triggers::sig::USE_OBJECT;

pub struct Level {
    /// terrain layers: geoset (positions in world space) and its mask texture (None: the ground)
    pub terrain: Vec<(Geoset, Option<u32>)>,
    pub objects: Vec<Placement>,
    /// sky mesh geosets and where they sit
    pub sky: Vec<Geoset>,
    pub sky_at: Vec3,
    /// how the sky turns (its `<rotation>` and angular-speed)
    pub sky_spin: SkySpin,
    pub background: [f32; 3],
    /// colour (0-1), start, end (m)
    pub fog: Option<([f32; 3], f32, f32)>,
    pub ambient: [f32; 3],
    pub cameras: Vec<Mat4>,
    /// collision: the terrain blocks' surfaces (world frame) and the invisible blockers
    /// (<blocker physics-id h_051ac63e=surface object-instance=owner><transform>): surface,
    /// placement, the placed object it belongs to (its name; 0 for none) and its physics-id (the
    /// PID_ kind its body's client data carries: BLOCKER_PID or HINTER_PID, #292). A breakable
    /// object's blocker goes with it (sdm_e34's missile rack h_128f3de2: blocker h_e1a3f88e,
    /// physics-id 4)
    pub terrain_collision: Vec<u32>,
    pub blockers: Vec<(u32, Mat4, u32, u8)>,
    /// directional lights (`LevelLight`), in the level file's order, and the terrain's ambient
    /// (`ambient` is the objects')
    pub lights: Vec<LevelLight>,
    /// point lights (`LevelLamp`), in the file's order
    pub lamps: Vec<LevelLamp>,
    /// the light-objects that aren't drawn, and why (`OtherLight`)
    pub other_lights: Vec<OtherLight>,
    pub terrain_ambient: [f32; 3],
    /// `<character-ambient>` (h_e36353c3, the level settings' +0x44, parser 0x198690): the skinned
    /// meshes' ambient, c15 (0xda19b), where the static meshes take `ambient` (c14). Read, not
    /// drawn: characters take `ambient` here
    pub character_ambient: [f32; 3],
    /// the follow camera archetype its players get (H_FOLLOW_CAMERA; 0 if the file names none):
    /// its far plane is `Game::follow_cameras`'
    pub follow_camera: u32,
    /// half the terrain's width (m): its grid is width blocks x 16 cells of h_e023cdc9 m,
    /// centred on the origin; the layer masks span it
    pub terrain_half: f32,
    /// the terrain's baked light (Terrain > blocks h_e2d79bad): blocks per side, cell size (m)
    /// and per block 16 x 16 cell values 0-255 (sunlit ~250, shadowed ~25)
    pub terrain_light: Option<(usize, f32, Vec<Vec<u8>>)>,
    pub buttons: Vec<Button>,
    /// every trigger of the level, in the file's order (`bf::triggers`)
    pub triggers: Vec<triggers::Trigger>,
    /// the level's radar-triggers (see `RadarTrigger`); those acting at its start have set
    /// `Placement::radar_contact` already
    pub radar_triggers: Vec<RadarTrigger>,
    /// the level's camera-objects by name (the cutscenes' cameras, `LevelCamera`; `cameras` has
    /// their transforms alone, for the level viewer)
    pub camera_objects: Vec<LevelCamera>,
    /// the level's path-objects (the cutscenes' camera paths, `LevelPath`)
    pub paths: Vec<LevelPath>,
    /// `<compiled max-score>`: the most cash the zone can pay, at BRUTAL (its parser 0x1982a0
    /// keeps it at the level record's +0x120; the tutorial's 11760 = (5000 + 1000 + 24 x 100) x
    /// 1.4). The end screen shows it at the difficulty played ("Cash $x / $5040" on STANDARD,
    /// take05 and take12). 0 when the file has none
    pub max_score: f32,
    /// the level's patrol points, both kinds, in the file's order (`PatrolPoint`)
    pub patrols: Vec<PatrolPoint>,
    /// every world point of the level, all kinds, in the file's order (`WorldPoint`)
    pub points: Vec<WorldPoint>,
    /// the level's effect objects, in the file's order (`EffectObject`; they're in `objects`
    /// too, with no mesh archetype)
    pub effect_objects: Vec<EffectObject>,
}

fn floats(e: Option<&Element>) -> Vec<f32> {
    e.and_then(|e| e.text.as_ref()).map(|t| t.floats()).unwrap_or_default()
}

/// A level file's fog element (`fog` h_1a467f02, which the game's level loader FUN_00198760 reads into
/// its level record's +0x64): its `<color>` (0-255) made 0-1, its start-distance and end-distance (m;
/// 50 and 200 where one is missing, the demo's: every level file has both). None without three colour
/// values. `Level::fog`, and `Level::fog_of` for a level file alone.
fn fog_element(f: &Element) -> Option<([f32; 3], f32, f32)> {
    let c = floats(f.child(h("color")));
    let d = |n: &str| f.attr(h(n)).and_then(|v| v.as_f32());
    (c.len() >= 3).then(|| ([c[0] / 255.0, c[1] / 255.0, c[2] / 255.0], d("start-distance").unwrap_or(50.0), d("end-distance").unwrap_or(200.0)))
}

/// The sky object's `angular-speed` (h_18180282, name recovered by hashing): radians per second
/// about x, y and z (the parser FUN_0018b5e0 keeps it at the object record's +0x1c).
const H_ANGULAR_SPEED: u32 = 0x1818_0282;

/// How a level's sky model turns: its `<sky><object>`'s `<rotation>` (the starting angles,
/// radians: `0 360 0` on e05, e40, m03 and the tutorial is 360 rad) and its `angular-speed`
/// (rad/s: e40's `0 0.004 0`, m09's `0.005 0 0.01`; 0 on most levels, sdm_e34 among them).
/// FUN_000d8d80 puts them at sky+0xe70.. and sky+0xe7c.. (FUN_000d43e0); every world step
/// FUN_00177ba0 adds dt x the speed to the angles and sets the model's frame to the identity
/// post-multiplied by the turns about x, y and z (FUN_00072010, FUN_000720d0, FUN_00073d80:
/// radians), about the sky object's `<position>`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkySpin {
    /// the angles at the level's start (`<rotation>`), radians about x, y, z
    pub start: Vec3,
    /// radians per second about x, y, z (`angular-speed`)
    pub speed: Vec3,
}

impl SkySpin {
    /// The sky's turn `t` seconds of game time into the level, as a rotation of the model about
    /// its origin. The helpers build the frame row by row: about y the rows become (c, 0, s),
    /// (0, 1, 0), (-s, 0, c), Bevy's `Mat3::from_rotation_y(a)` written out, and the same holds
    /// for x and z; so the frame is X(ax) Y(ay) Z(az) in Bevy's terms with its columns the
    /// model's axes (as the viewer reads a level `<transform>`, `transform`), or its transpose
    /// with its rows the axes (the analysis' reading, todo/sky-motion answer.md § 2.3). How the
    /// draw applies it isn't traced; the takes settle it: on e40's beach facing the sea (#73
    /// take20, #198 take06) the clouds drift screen-left, as the columns reading turns them, where
    /// the rows reading drifted them right at the same rate (#199's captures). The order of the
    /// three turns follows from the same reading: z's first, about the model's own axis. The
    /// angles grow without bound in the game (f32, never wrapped); here they're worked out in f64
    /// from the start wrapped to a turn, the same angle, so a 360-rad start keeps the rate exact
    /// at any frame rate.
    pub fn rotation(&self, t: f64) -> bevy::math::Quat {
        use bevy::math::Quat;
        let tau = std::f64::consts::TAU;
        let a = |start: f32, speed: f32| ((start as f64).rem_euclid(tau) + speed as f64 * t).rem_euclid(tau) as f32;
        let (x, y, z) = (a(self.start.x, self.speed.x), a(self.start.y, self.speed.y), a(self.start.z, self.speed.z));
        Quat::from_rotation_x(x) * Quat::from_rotation_y(y) * Quat::from_rotation_z(z)
    }
}

/// A `<Terrain>` element's grid: its blocks a side (`width`, 16 cells each; half of them either side
/// of the origin) and its cell size (h_e023cdc9, m). Battle of Bulgar's 8 and 2 m where it doesn't say.
fn terrain_grid(t: &Element) -> (f32, f32) {
    let blocks = t.attr(h("width")).and_then(|v| v.as_i64()).unwrap_or(8).max(1) as f32;
    let cell = t.attr(H_TERRAIN_CELL).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(2.0);
    (blocks, cell)
}

fn hash(e: &Element, name: u32) -> u32 {
    e.attr(name).and_then(|v| v.as_hash()).unwrap_or(0)
}

/// A blocker's `physics-id` (h_f15d9ab6, name recovered by hashing): the PID_ kind of its body's
/// client data, read by the blocker's attribute parser (FUN_00197e40) through the PID_ names
/// (FUN_00186320, the table at 0x3bea08: 4 PID_BLOCKER, 6 PID_HINTER, 8 PID_FLY_BLOCKER) into
/// the first word of the world's blocker record (0x44 bytes; its body at +0x3c), the kind the
/// sweep's broad phase tests (FUN_001525f0).
const H_PHYSICS_ID: u32 = 0xF15D_9AB6;
/// PID_BLOCKER (4): a blocker every character's sweep meets (FUN_0012cd10's filter, #292). 2768
/// of the 2952 blockers of the game's 54 levels.
pub const BLOCKER_PID: u8 = 4;
/// PID_HINTER (6): a blocker only the AI's characters meet. FUN_0012cd10 builds a character's
/// sweep filter (vtable 0x39dbbc) with the PID kinds 1, 3, 5, 6 and 7 left out (+0x10c = 0xea,
/// 0x12d113) and, for a character no player controls (the world's +0xbec vtable +0xc, its
/// +0x24's flag 2: FUN_00112800's test), takes kind 6 back in (0x12d16b) unless its brain's
/// +0x3c4 has bit 12 (set while its route jumps between world points, FUN_00026520 /
/// FUN_000267b0). The sweep's broad phase meets the world's blockers by that mask
/// (FUN_001525f0). 184 of the 2952: sdm_e13's band round its lava shore among them (#292).
pub const HINTER_PID: u8 = 6;

/// A world button, world-button-object (h_16f22d4b): a wall panel.
const H_WORLD_BUTTON: u32 = 0x16F2_2D4B;
/// A world button's signal (h_eaf8a35b, +0x1b0: 14, USE_OBJECT, on every one).
const H_BUTTON_SIGNAL: u32 = 0xEAF8_A35B;
/// A world button's data, sent with its signal (h_f1660a0d, +0x1b4: FUN_00162fc0).
const H_BUTTON_DATA: u32 = 0xF166_0A0D;
/// A trigger's entries list (`bf::triggers::H_ENTRIES`), for the radar-triggers.
const H_SIGNALS: u32 = triggers::H_ENTRIES;
/// A trigger's objects (`bf::triggers::H_OBJECTS`), for the radar-triggers.
const H_TRIGGER_OBJECTS: u32 = triggers::H_OBJECTS;
/// A camera-object's h_1435f288: its horizontal half angle of view in degrees (the attribute
/// handler 0x6cb90 passes twice it to FUN_0006e450, which takes the whole angle).
const H_CAMERA_HALF_FOV: u32 = 0x1435_F288;
/// A camera-object's h_19bc8fdf: its near plane (0x6cb90 -> FUN_0006ac90).
const H_CAMERA_NEAR: u32 = 0x19BC_8FDF;
/// A camera-object's h_125978e4: its far plane (0x6cb90, the view's +0x20).
const H_CAMERA_FAR: u32 = 0x1259_78E4;
/// The level file's h_e8eb1b7b: the follow camera archetype its players' characters get (the
/// level-file parser 0x198690 -> world+0xa74, which FUN_000da8f0 looks up for a character's
/// `follow_cam_%X`): `follow_camera` (h_0129ad29) on 35 levels, h_f727cfb9 on 12 (e06, e10,
/// m01_*, m05_*, mp4, sdm_e10), h_f4e63ed2 on m02_*, h_13de6c98 on m07_c and sdm_m07, h_eee6499f
/// on m14_c and m14_d (`Level::follow_camera`).
const H_FOLLOW_CAMERA: u32 = 0xE8EB_1B7B;
/// The patrol points' elements: `patrol-point` (h_ffcf1f13) and `patrol-first-point`
/// (h_09528bf8, names recovered by hashing; their types patrol_point h_efd397a1 and
/// patrol_first_point h_0eef0757 are the strings at 0x40ceac and 0x40ce98).
const H_PATROL_POINT: u32 = 0xFFCF_1F13;
const H_PATROL_HEAD: u32 = 0x0952_8BF8;
/// A world point's h_e6564e8a (+0x20, FUN_000ecdc0): its own arrival radius (-1 none).
const H_POINT_RADIUS: u32 = 0xE656_4E8A;
/// An item object's h_1cb7d5f2 (its attribute handler 0x14a0a0 at 0x14a0f7): placed and live
/// (`Placement::placed`).
const H_ITEM_PLACED: u32 = 0x1CB7_D5F2;
/// `effect-object` (h_ec0c86f6, name recovered by hashing): a placed effect object
/// (`EffectObject`).
const H_EFFECT_OBJECT: u32 = h("effect-object");
/// An effect object's `lifetime` (h_0f85824e, name recovered by hashing; 0x21c000 -> +0xa4).
const H_EFFECT_LIFETIME: u32 = h("lifetime");
/// An effect object's h_0e528ccb (0x21c000 -> +0xac): metres in front of the camera.
const H_EFFECT_DISTANCE: u32 = 0x0E52_8CCB;
/// An effect object's h_eec9dd8d (0x21c000 -> +0xb8): the placement's user parameter
/// (`EffectObject::user`). Not recovered by hashing; its role is the code's (the restart and the
/// clone's copy-from read the +0xb8 it lands in).
const H_EFFECT_PLACEMENT_USER: u32 = 0xEEC9_DD8D;
/// An object's `<parent Type parent>` link (h_1aa18c8c, name recovered by hashing; 0x21c000 hands
/// it to FUN_0015f0b0): `Type` 0 none, 1 an object, 2 a hardpoint of one (FUN_0015ed30).
const H_PARENT: u32 = h("parent");
/// A `<parent>` link to an object (FUN_0015ed30's type 1): FUN_0015f0b0 keeps the link's
/// `<transform>` as its offset (identity without one), and the update puts the object at its
/// parent's transform times that offset. A light-object's link sits so (`Level::load`); a type 2
/// link (a `<HARDPOINT name>` of the parent) moves it to that node, where its own transform
/// already has it (e05's light 1.5 m over its parent's origin), so it keeps that.
const PARENT_OBJECT: i64 = 1;
/// A `<parent>` link to a hardpoint of an object (FUN_0015ed30's type 2): the torches' and
/// sconces' flames and lamps sit on one.
const PARENT_HARDPOINT: i64 = 2;
/// A `<parent>` link's `<HARDPOINT name h_f8072e13>` child: the node's name and its index
/// (FUN_0015f0b0 copies them to the link's +0x40 and +0x44; the empty name and -1 without one).
const H_HARDPOINT: u32 = h("HARDPOINT");
/// The `<HARDPOINT>`'s index attribute (name not recovered): link +0x44.
const H_HARDPOINT_INDEX: u32 = 0xF807_2E13;

/// What a `<parent Type parent>` link finds when its object ticks for the first time
/// (FUN_0015ed30, which the light-object's tick 0x14f1d0 and FUN_0021a700 ask; #327). Decided
/// from the level's data at load, without the world's objects being made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// no link (`Type` 0 or no `<parent>`): FUN_0015ed30 returns 2, nothing happens.
    Free,
    /// a link whose object is among the level's and, for a hardpoint, whose archetype (or one
    /// of its parts) has a node of that name (returns 0: the child is put at the parent's
    /// transform). Looser than the game's test, which looks in the one model the link's index
    /// (+0x44, `h_f8072e13`) picks through the parent's vtable +0x34: a link the game fails
    /// for the index's model passes here if another part has the node. None fails here
    /// in the data, so none is known to differ.
    Held,
    /// a type 2 link whose object is named in the level but isn't a placed object with a model
    /// the demo reads (a character, an effect object ...): its hardpoint isn't checked, the
    /// link is taken to hold.
    Unchecked,
    /// a link of this type (1 or 2) whose object the game never finds (its pointer, link +4,
    /// stays 0): the parent name is empty (the level's `parent=""`), or no element of the level
    /// has it (FUN_000d6ac0 finds nothing). FUN_0015ed30 returns 1.
    NoObject(i64),
    /// a type 2 link whose hardpoint isn't in the parent's model, or that names none (the empty
    /// name and index -1, FUN_0015f0b0): FUN_0015ed30 returns 1 (FUN_00236e00 finds no node).
    NoHardpoint,
}

impl Link {
    /// Whether a light-object with this link is taken away at its first tick: 0x14f1d0 takes
    /// the light out whenever FUN_0015ed30 returns 1, whatever the link's type.
    pub fn light_gone(self) -> bool {
        matches!(self, Link::NoObject(_) | Link::NoHardpoint)
    }

    /// Whether an effect object with this link is cut off at its first tick: FUN_0021a700 acts
    /// on a return of 1 for an object link (type 1) only; a hardpoint link is never acted on
    /// (the code map's row for FUN_0021a700). What it does is **detach**, not remove: the
    /// effect's +0x10c bit 1 is set by its constructor (FUN_0021a310: `+0x10c = (+0x10c & 0xfb)
    /// | 2`) and nothing found on the placement path clears it, so the link goes to type 0 and
    /// FUN_0021c700 with AL 1 stops its emitters and its light, and the object lives on, empty.
    /// At the first tick no particle has been made yet, so the demo never starts the effect,
    /// which looks the same.
    pub fn effect_gone(self) -> bool {
        self == Link::NoObject(PARENT_OBJECT)
    }
}

/// `e`'s `<parent>` link as FUN_0015ed30 will find it (`Link`): `objects` are the level's placed
/// objects, `named` every name any element of the level carries (what FUN_000d6ac0 can find),
/// `nodes` the cache of each archetype's node names (`weapon::hardpoint_names`).
fn link_of(e: &Element, game: &Game, objects: &[Placement], named: &HashSet<u32>, nodes: &mut HashMap<u32, Option<HashSet<u32>>>) -> Link {
    let Some(p) = e.child(H_PARENT) else { return Link::Free };
    let kind = p.attr(h("Type")).and_then(|v| v.as_i64()).unwrap_or(0);
    if kind != PARENT_OBJECT && kind != PARENT_HARDPOINT {
        return Link::Free;
    }
    let name = hash(p, h("parent"));
    if name == 0 || name == h("") || !named.contains(&name) {
        return Link::NoObject(kind);
    }
    if kind == PARENT_OBJECT {
        return Link::Held;
    }
    let (node, index) = p.child(H_HARDPOINT).map_or((0, -1), |n| (hash(n, h("name")), n.attr(H_HARDPOINT_INDEX).and_then(|v| v.as_i64()).unwrap_or(-1)));
    if node == 0 || node == h("") || index == -1 {
        return Link::NoHardpoint;
    }
    let Some(arch) = objects.iter().find(|o| o.name == name).and_then(|o| o.archetype) else { return Link::Unchecked };
    match nodes.entry(arch).or_insert_with(|| weapon::hardpoint_names(game, arch)) {
        Some(names) if !names.contains(&node) => Link::NoHardpoint,
        Some(_) => Link::Held,
        None => Link::Unchecked,
    }
}

/// A level <transform>: the 3 x 3 rotation row by row (columns are the object's axes: the
/// level's cameras come out level and looking down -z), then the position.
pub fn transform(v: &[f32]) -> Option<Mat4> {
    (v.len() >= 12).then(|| {
        let c = |i: usize| Vec3::new(v[i], v[i + 3], v[i + 6]).extend(0.0);
        Mat4::from_cols(c(0), c(1), c(2), Vec3::new(v[9], v[10], v[11]).extend(1.0))
    })
}

impl Level {
    /// The terrain's baked light (0-1) at world (x, z), by one of 8 grid orientations
    /// (bit 0: x runs the other way, bit 1: z does, bit 2: rows and columns swap); see
    /// `TERRAIN_LIGHT_ORIENTATION`.
    pub fn baked_light(&self, x: f32, z: f32, orientation: u8) -> Option<f32> {
        let (blocks, cell, maps) = self.terrain_light.as_ref()?;
        let n = (blocks * 16) as i64;
        let mut cx = ((x + self.terrain_half) / cell).floor() as i64;
        let mut cz = ((z + self.terrain_half) / cell).floor() as i64;
        if !(0..n).contains(&cx) || !(0..n).contains(&cz) {
            return None;
        }
        if orientation & 1 != 0 { cx = n - 1 - cx; }
        if orientation & 2 != 0 { cz = n - 1 - cz; }
        if orientation & 4 != 0 { std::mem::swap(&mut cx, &mut cz); }
        let (bx, bz) = ((cx / 16) as usize, (cz / 16) as usize);
        let map = maps.get(bz * blocks + bx)?;
        map.get(((cz % 16) * 16 + cx % 16) as usize).map(|&v| v as f32 / 255.0)
    }

    /// A level's sky from its level file's elements (`all`): the `<sky><object mesh-name>`
    /// layers, where they sit (its `<position>`), the `<background-color>` and how it turns
    /// (`SkySpin`). No layers without a sky mesh (sdm_m07). The game reads the first `<object>`
    /// only (FUN_000d8d80); every level has one.
    pub fn sky_of(game: &Game, all: &[&Element]) -> (Vec<Geoset>, Vec3, [f32; 3], SkySpin) {
        let sky_el = all.iter().find(|e| e.name == h("sky"));
        let sky_obj = sky_el.and_then(|s| s.child(h("object")));
        // a mesh or an archetype (sdm_e34's is an archetype 3.2 km across)
        let sky = match sky_obj.map(|o| hash(o, h("mesh-name"))) {
            Some(m) if m != 0 => weapon::mesh_geosets(game, m).ok().filter(|g| !g.is_empty())
                .or_else(|| weapon::WeaponModel::load(game, m).ok().map(|w| w.parts.into_iter().flat_map(|p| p.geosets).collect()))
                .unwrap_or_default(),
            _ => vec![],
        };
        let p = floats(sky_obj.and_then(|o| o.child(h("position"))));
        let sky_at = if p.len() >= 3 { Vec3::new(p[0], p[1], p[2]) } else { Vec3::ZERO };
        let bg = floats(sky_el.and_then(|s| s.child(h("background-color"))));
        let background = if bg.len() >= 3 { [bg[0], bg[1], bg[2]] } else { [0.5, 0.6, 0.7] };
        let v3 = |name: u32| {
            let v = floats(sky_obj.and_then(|o| o.child(name)));
            if v.len() >= 3 { Vec3::new(v[0], v[1], v[2]) } else { Vec3::ZERO }
        };
        let spin = SkySpin { start: v3(h("rotation")), speed: v3(H_ANGULAR_SPEED) };
        (sky, sky_at, background, spin)
    }

    /// The sky of the level loaded last (`Game::load_level`), alone (see `sky_of`).
    pub fn load_sky(game: &Game) -> Result<(Vec<Geoset>, Vec3, [f32; 3], SkySpin), String> {
        let root = game.levels.last().ok_or("no level file loaded")?;
        Ok(Self::sky_of(game, &root.walk()))
    }

    /// The sky mesh a level file names (its `<sky><object mesh-name>`; 0: none), to list the
    /// levels that have a sky without loading them. 51 of the 54 level files name one; sdm_m07,
    /// m07_c and splash_screen have no `<object>` in their `<sky>`.
    pub fn sky_mesh(root: &Element) -> u32 {
        root.walk().into_iter().find(|e| e.name == h("sky")).and_then(|s| s.child(h("object"))).map_or(0, |o| hash(o, h("mesh-name")))
    }

    /// The fog a level file sets (`fog_element` of its h_1a467f02), to list the levels' fogs without
    /// loading them: the map editor's fog presets (bf_play's play_editor_fog.rs, #699). The same values
    /// `load` gives `Level::fog`.
    pub fn fog_of(root: &Element) -> Option<([f32; 3], f32, f32)> {
        root.walk().into_iter().find(|e| e.name == H_FOG).and_then(fog_element)
    }

    /// The terrain mesh's geosets of a level file's `<Terrain>` element `t` (`<Terrain mesh-name>`:
    /// the ground, then the layers its masks blend over it), their vertices on the level's own grid:
    /// what `load` draws and collides, and the map editor's paint lists (bf/grounds.rs, #195). Err
    /// when the mesh isn't loaded.
    ///
    /// The terrain vertex shader splits |short a| into row and column by a per-level constant (8 x
    /// blocks + 1: half the grid a side, `terrain_grid`) and scales them by the cell size
    /// (h_e023cdc9); the decoder used Battle of Bulgar's (65, 2 m), so the vertices are re-split.
    pub fn terrain_geosets(game: &Game, t: &Element) -> Result<Vec<Geoset>, String> {
        let mut geosets = weapon::mesh_geosets(game, hash(t, h("mesh-name")))?;
        let (blocks, cell) = terrain_grid(t);
        let row = 8.0 * blocks + 1.0;
        if (row, cell) != (DECODED_ROW, DECODED_CELL) {
            for g in &mut geosets {
                for p in &mut g.positions {
                    let a = (p[2].abs() / DECODED_CELL).round() * DECODED_ROW + (p[0].abs() / DECODED_CELL).round();
                    let (r, c) = ((a / row).floor(), a % row);
                    p[0] = p[0].signum() * c * cell;
                    p[2] = p[2].signum() * r * cell;
                }
            }
        }
        Ok(geosets)
    }

    /// The level loaded last (`Game::load_level`).
    pub fn load(game: &Game) -> Result<Self, String> {
        let root = game.levels.last().ok_or("no level file loaded")?;
        let all = root.walk();
        // terrain
        let mut terrain = vec![];
        let mut terrain_half = TERRAIN_HALF;
        if let Some(t) = all.iter().find(|e| e.name == h("Terrain")) {
            let (blocks, cell) = terrain_grid(t);
            terrain_half = 8.0 * blocks * cell;
            // (sdm_m07 names a terrain mesh that's on no disc archive: the map is all objects)
            let geosets = Self::terrain_geosets(game, t).unwrap_or_else(|e| {
                eprintln!("terrain: {e}; going on without it");
                vec![]
            });
            for (i, g) in geosets.into_iter().enumerate() {
                let mask = (i > 0).then(|| game.material_param_texture(g.material, h("alpha"))).flatten();
                terrain.push((g, mask));
            }
        }
        // placed objects
        let mut objects = vec![];
        for e in all.iter().filter(|e| e.attr(H_TYPE).is_some() && e.name != h("camera-object")) {
            // a <transform>, or (start points, ...) an <ORIENTATION> and a <position>
            let mut t = floats(e.child(h("transform")));
            let mut oriented = t.len() >= 12;
            if t.len() < 12 {
                let (o, p) = (floats(e.child(h("ORIENTATION"))), floats(e.child(h("position"))));
                if p.len() >= 3 {
                    oriented = o.len() >= 9;
                    t = if o.len() >= 9 { o[..9].to_vec() } else { vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
                    t.extend_from_slice(&p[..3]);
                }
            }
            let Some(m) = transform(&t) else { continue };
            let kind = hash(e, H_TYPE);
            let radar_contact = e.attr(H_RADAR_CONTACT).and_then(|v| v.as_i64()).map(|v| v.clamp(0, 255) as u8)
                .or_else(|| game.object_types.get(&kind).map(|t| t.radar_contact)).unwrap_or(0);
            let light_usage = e.attr(h("light-usage")).and_then(|v| v.as_i64()).map_or(0, |v| v.clamp(0, 255) as u8);
            objects.push(Placement { tag: e.name, name: hash(e, h("name")), kind, archetype: game.object_meshes.get(&kind).copied(), transform: m,
                                     radar_contact, light_usage, oriented,
                                     radius: e.attr(H_POINT_RADIUS).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(-1.0),
                                     placed: e.attr(H_ITEM_PLACED).and_then(|v| v.as_i64()).is_some_and(|v| v != 0),
                                     alignment: e.attr(h("item-alignment")).and_then(|v| v.as_i64()).unwrap_or(-1),
                                     static_effects: triggers::object_list(e, h("static-effects")) });
        }
        // the radar-triggers; those that operate on the level's start (an entry on
        // TRIG_SIG_FIRST_UPDATE with TRIG_ACT_OPERATE, enabled) set their objects' value now, in
        // the level file's order
        let flag = |e: &Element, k: u32| e.attr(k).and_then(|v| v.as_i64()).is_some_and(|v| v != 0);
        let radar_triggers: Vec<RadarTrigger> = all.iter().filter(|e| e.name == h("radar-trigger")).map(|e| RadarTrigger {
            name: hash(e, h("name")),
            enabled: flag(e, h("enabled")),
            contact: e.attr(h("radar-contact")).and_then(|v| v.as_i64()).map_or(0, |v| v.clamp(0, 255) as u8),
            time: e.attr(0xE214_5A6C).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(0.0),
            cue: flag(e, 0x12B3_3046),
            on: e.child(H_SIGNALS).map(|s| s.children_named(h("base")).filter_map(|b| {
                Some((b.attr(h("signal")).and_then(|v| v.as_i64())?, b.attr(h("action")).and_then(|v| v.as_i64()).unwrap_or(TRIG_ACT_OPERATE)))
            }).collect()).unwrap_or_default(),
            objects: triggers::object_list(e, H_TRIGGER_OBJECTS),
        }).collect();
        for t in radar_triggers.iter().filter(|t| t.enabled && t.on.contains(&(TRIG_SIG_FIRST_UPDATE, TRIG_ACT_OPERATE))) {
            for o in objects.iter_mut().filter(|o| o.name != 0 && t.objects.contains(&o.name)) {
                o.radar_contact = t.contact;
            }
        }
        let (sky, sky_at, background, sky_spin) = Self::sky_of(game, &all);
        // fog and ambient
        let fog = all.iter().find(|e| e.name == H_FOG).and_then(|f| fog_element(f));
        let ambient = object_ambient_in(&all);
        let cameras = all.iter().filter(|e| e.name == h("camera-object"))
            .filter_map(|c| transform(&floats(c.child(h("transform"))))).collect();
        // the cameras by name with their FOV, and the path-objects with their keys (#222)
        let number = |e: &Element, k: u32, or: f32| e.attr(k).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(or);
        let camera_objects = all.iter().filter(|e| e.name == h("camera-object")).filter_map(|c| Some(LevelCamera {
            name: hash(c, h("name")),
            kind: hash(c, H_TYPE),
            transform: transform(&floats(c.child(h("transform"))))?,
            half_fov: number(c, H_CAMERA_HALF_FOV, 35.0),
            near: number(c, H_CAMERA_NEAR, 0.005),
            far: number(c, H_CAMERA_FAR, 500.0),
        })).collect();
        let paths = all.iter().filter(|e| e.name == h("path-object")).filter_map(|p| Some(LevelPath {
            name: hash(p, h("name")),
            transform: transform(&floats(p.child(h("transform"))))?,
            keys: p.child(h("points")).map(|list| list.children_named(h("points")).filter_map(|k| {
                Some((number(k, h("time"), 0.0), transform(&floats(k.child(h("transform"))))?))
            }).collect()).unwrap_or_default(),
        })).collect();
        let surface = |e: &Element| hash(e, H_PHYSICS_NAME);
        let terrain_collision = all.iter().filter(|e| e.name == h("blocks")).map(|e| surface(e))
            .filter(|&n| n != 0 && n != h("")).collect();
        // (a blocker without a physics-id is a BLOCKER: the parse's default isn't traced, and
        // every blocker of the game's 54 levels has one, 4 or 6)
        let blockers = all.iter().filter(|e| e.name == h("blocker"))
            .filter_map(|e| Some((surface(e), transform(&floats(e.child(h("transform"))))?, hash(e, h("object-instance")),
                                  e.attr(H_PHYSICS_ID).and_then(|v| v.as_i64()).map_or(BLOCKER_PID, |k| k as u8))))
            .filter(|(n, _, _, _)| *n != 0 && *n != h("")).collect();
        // the light-objects, each by its type's light-type (`Game::light_types`)
        let (mut lights, mut lamps, mut other_lights) = (vec![], vec![], vec![]);
        // every name the level gives, what a link's parent name can find (FUN_000d6ac0), and the
        // links' hardpoint lookups' cache
        let named: HashSet<u32> = all.iter().map(|e| hash(e, h("name"))).filter(|&n| n != 0 && n != h("")).collect();
        let mut nodes = HashMap::new();
        for e in all.iter().filter(|e| e.name == h("light-object")) {
            let (kind, name) = (hash(e, H_TYPE), hash(e, h("name")));
            let other = |why| OtherLight { kind, name, why };
            // (a link that finds nothing takes the light away at its first tick, #327)
            if link_of(e, game, &objects, &named, &mut nodes).light_gone() {
                other_lights.push(other(LINK_GONE));
                continue;
            }
            let record = light_record(e);
            let (color, indoor, outdoor) = record;
            // where it sits: on a `<parent Type="1">` its parent's transform times the link's
            // offset (the `<parent>`'s own `<transform>`), else its own (PARENT_OBJECT)
            let parent = e.child(H_PARENT).filter(|p| p.attr(h("Type")).and_then(|v| v.as_i64()) == Some(PARENT_OBJECT))
                .map(|p| (hash(p, h("parent")), transform(&floats(p.child(h("transform")))).unwrap_or(Mat4::IDENTITY)))
                .filter(|(n, _)| *n != 0 && *n != h(""));
            let placed = match parent {
                Some((p, offset)) => match objects.iter().find(|o| o.name == p) {
                    // (an effect's light is the effect's to run: EFFECT_LIGHT)
                    Some(o) if o.tag == h("effect-object") => { other_lights.push(other(EFFECT_LIGHT)); continue; }
                    Some(o) => o.transform * offset,
                    None => { other_lights.push(other(NO_PARENT)); continue; }
                },
                None => match transform(&floats(e.child(h("transform")))) {
                    Some(m) => m,
                    None => continue,
                },
            };
            match game.light_types.get(&kind).copied() {
                Some(LT_DIRECTIONAL) => lights.push(directional(kind, name, record, placed, game.light_specular.contains(&kind))),
                Some(LT_POINT) => {
                    let num = |n: &str| e.attr(h(n)).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
                    // the placed object it hangs on, by either kind of link: the light-object's
                    // tick (0x14f1d0) removes it when FUN_0015ed30 says its link's object is gone
                    let holder = e.child(H_PARENT)
                        .filter(|p| matches!(p.attr(h("Type")).and_then(|v| v.as_i64()), Some(PARENT_OBJECT | PARENT_HARDPOINT)))
                        .map(|p| hash(p, h("parent")))
                        .filter(|&n| n != 0 && n != h("") && objects.iter().any(|o| o.name == n && o.tag != H_EFFECT_OBJECT))
                        .unwrap_or(0);
                    lamps.push(LevelLamp {
                        kind, name, color, indoor, outdoor,
                        at: placed.w_axis.truncate(),
                        range: num("range").unwrap_or(10.0),
                        falloff: num("falloff").map_or(3, |f| f as i64),
                        parent: holder,
                    });
                }
                Some(LT_SPOT) => other_lights.push(other(SPOT_LIGHT)),
                _ => other_lights.push(other(NO_LIGHT_TYPE)),
            }
        }
        let ca = floats(all.iter().find(|e| e.name == h("character-ambient")).copied());
        let character_ambient = if ca.len() >= 3 { [ca[0], ca[1], ca[2]] } else { ambient };
        let ta = floats(all.iter().find(|e| e.name == h("Terrain")).and_then(|t| t.child(h("ambient"))));
        let terrain_ambient = if ta.len() >= 3 { [ta[0], ta[1], ta[2]] } else { ambient };
        let terrain_light = all.iter().find(|e| e.name == h("Terrain")).map(|t| {
            let blocks = t.attr(h("width")).and_then(|v| v.as_i64()).unwrap_or(8).max(1) as usize;
            let cell = t.attr(H_TERRAIN_CELL).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(2.0);
            let maps = t.children_named(h("blocks")).map(|b| {
                b.child(H_BAKED_LIGHT).and_then(|e| e.text.as_ref()).map(|v| v.ints().into_iter().map(|i| i.clamp(0, 255) as u8).collect()).unwrap_or_default()
            }).collect();
            (blocks, cell, maps)
        });
        // no sky and a terrain mesh that's on no disc (sdm_m07's cavern): the background shows
        // through where the terrain should be, so let it be the fog's colour, not a bright sky's
        let background = match fog {
            Some((c, ..)) if sky.is_empty() && terrain.is_empty() && all.iter().any(|e| e.name == h("Terrain")) => c,
            _ => background,
        };
        // the usable objects: the placements with reticule-action 1, a world button's own signal
        // and data, a console's the game object's (`CONSOLE_SIGNAL`, data -1); and the special uses'
        // (reticule-action 6, #145), whose use ends in the same USE_OBJECT (0x122800 -> FUN_00158140)
        let ract = |e: &Element| e.attr(h("reticule-action")).and_then(|v| v.as_i64());
        let buttons = all.iter().filter(|e| (e.name == H_WORLD_BUTTON || e.name == h("game-object"))
            && matches!(ract(e), Some(RACT_USE) | Some(RACT_SPECIAL_USE)))
            .filter_map(|e| {
                let console = e.name != H_WORLD_BUTTON;
                let special = (ract(e) == Some(RACT_SPECIAL_USE)).then(|| SpecialAction {
                    action: e.attr(H_SPECIAL_ACTION).and_then(|v| v.as_i64()).unwrap_or(0),
                    time: e.attr(H_SPECIAL_TIME).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(SPECIAL_TIME_DEFAULT),
                    low: e.attr(H_SPECIAL_LOW).and_then(|v| v.as_i64()).unwrap_or(0) != 0,
                });
                Some(Button {
                    name: hash(e, h("name")),
                    kind: hash(e, H_TYPE),
                    transform: transform(&floats(e.child(h("transform"))))?,
                    signal: if console { CONSOLE_SIGNAL } else { e.attr(H_BUTTON_SIGNAL).and_then(|v| v.as_i64())? },
                    data: if console { -1 } else { e.attr(H_BUTTON_DATA).and_then(|v| v.as_f32()).map_or(-1, |v| v as i64) },
                    console,
                    special,
                })
            }).collect();
        let triggers = triggers::read(&all);
        let max_score = all.iter().find(|e| e.name == h("compiled")).and_then(|e| e.attr(h("max-score")))
            .and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(0.0);
        // the patrol points (#227): both kinds, by their attribute handler's names (FUN_000ecdc0,
        // FUN_000eddd0)
        let patrols = all.iter().filter(|e| e.name == H_PATROL_POINT || e.name == H_PATROL_HEAD).filter_map(|e| {
            let p = floats(e.child(h("position")));
            // (an empty link is the empty name's hash: none)
            let link = |k: u32| Some(hash(e, k)).filter(|&n| n != h("")).unwrap_or(0);
            Some(PatrolPoint {
                name: hash(e, h("name")),
                at: (p.len() >= 3).then(|| Vec3::new(p[0], p[1], p[2]))?,
                head: e.name == H_PATROL_HEAD,
                group: e.attr(h("iD")).and_then(|v| v.as_i64()).unwrap_or(0) & 0xfff,
                forward: link(h("forward-object")),
                backward: link(h("backward-object")),
                trigger: link(h("trigger-object")),
                radius: number(e, H_POINT_RADIUS, -1.0),
            })
        }).collect();
        // every world point (#319): the elements with a point's flag h_0bb771a2 and a position
        // (FUN_000ecdc0's attributes), whatever their kind
        let points = all.iter().filter(|e| e.attr(H_POINT_BIT_14).is_some()).filter_map(|e| {
            let p = floats(e.child(h("position")));
            let bit = |k: u32, b: u32| if e.attr(k).and_then(|v| v.as_i64()).is_some_and(|v| v != 0) { b } else { 0 };
            let id = e.attr(h("iD")).and_then(|v| v.as_i64()).unwrap_or(0) as u32 & 0xfff;
            let radius = number(e, H_POINT_RADIUS, -1.0);
            let kind = hash(e, H_TYPE);
            Some(WorldPoint {
                name: hash(e, h("name")),
                kind,
                at: (p.len() >= 3).then(|| Vec3::new(p[0], p[1], p[2]))?,
                flags: 0xffff_0000 | id | bit(H_POINT_BIT_13, WorldPoint::BIT_13) | bit(H_POINT_BIT_14, WorldPoint::BIT_14) | bit(H_POINT_BIT_15, WorldPoint::BIT_15),
                radius: if (0.0..0.25).contains(&radius) { 0.3 } else { radius },
                links: triggers::object_list(e, H_POINT_LINKS),
                state: WorldPoint::VALID | if triggers::object_list(e, H_POINT_NO_SKIP).is_empty() { 0 } else { WorldPoint::NO_SKIP },
                cover: match kind {
                    H_COVER_POINT => Some(cover_point(e)),
                    H_HIDE_POINT => Some(hide_point(e)),
                    _ => None,
                },
            })
        }).collect();
        // the effect objects with their own attributes (0x21c000) and their link (an empty
        // parent is the empty name's hash: none)
        let effect_objects = all.iter().filter(|e| e.name == H_EFFECT_OBJECT).filter_map(|e| {
            let link = |kind: i64| e.child(H_PARENT).filter(|p| p.attr(h("Type")).and_then(|v| v.as_i64()) == Some(kind))
                .map(|p| hash(p, h("parent"))).filter(|&n| n != h("")).unwrap_or(0);
            let num = |k: u32| e.attr(k).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32)));
            Some(EffectObject {
                name: hash(e, h("name")),
                kind: hash(e, H_TYPE),
                transform: transform(&floats(e.child(h("transform"))))?,
                lifetime: num(H_EFFECT_LIFETIME),
                distance: num(H_EFFECT_DISTANCE),
                user: num(H_EFFECT_PLACEMENT_USER),
                parent: link(PARENT_OBJECT),
                holder: link(PARENT_HARDPOINT),
                link: link_of(e, game, &objects, &named, &mut nodes),
            })
        }).collect();
        let follow_camera = hash(root, H_FOLLOW_CAMERA);
        Ok(Level { terrain, objects, sky, sky_at, sky_spin, background, fog, ambient, cameras, terrain_collision, blockers, lights, lamps, other_lights,
                   terrain_ambient, character_ambient, follow_camera, terrain_half, terrain_light, buttons, triggers, radar_triggers, camera_objects,
                   paths, max_score, patrols, points, effect_objects })
    }

    /// The directional lights FUN_000dcc10 puts in the indoor pair (`indoor`) or the outdoor one:
    /// those with the pair's flag (`LevelLight::indoor`, `outdoor`), two at most, in the level
    /// file's order (no level of the game has more than two in either pair). The objects'
    /// programs light the pair's two slots alike; which light takes which slot (`slots`) matters
    /// to the terrain's bump map and the lava's v0 only.
    pub fn pair(&self, indoor: bool) -> Vec<&LevelLight> {
        self.lights.iter().filter(|l| if indoor { l.indoor } else { l.outdoor }).take(2).collect()
    }

    /// FUN_000dcc10's two slots for the indoor pair (`indoor`) or the outdoor one, [slot 0, slot
    /// 1] (the shaders' c16 / c17 and c18 / c19), by its rule on the lights' types (`file_slots`,
    /// 0xdcc8e-0xdccf4). The outdoor pair's slot 0 lights the terrain's bump map
    /// (`level_scene::terrain_bump`) and gives the lava its v0 (`objects_key`).
    pub fn slots(&self, indoor: bool) -> [Option<&LevelLight>; 2] {
        file_slots(&self.lights, indoor)
    }

    /// The light FUN_000dcc10 puts in slot 0 of the outdoor pair (`slots`: the light-objects
    /// flagged h_1f416687, the analyst's "objects set"), whose colour it copies to the world's
    /// +0xba0 (0x41b478; through FUN_0009e9c0: the colour x max(0, 1 - type+0x4c x light+0x78),
    /// taken as 1 for the levels' steady lights): what BF_LavaMaterial hands its pixel shader as
    /// v0 (slot 24 from the draw context's +0xdc, FUN_000e6ef0 / FUN_00091fe0;
    /// todo/146-liquids answer-spec Q3). The same light lights the terrain's bump map. None:
    /// FUN_000dcc10 leaves 0x41b478 as it was (0 after boot, inferred).
    pub fn objects_key(&self) -> Option<&LevelLight> {
        self.slots(false)[0]
    }

    /// The placements the level's spawn-triggers take as their templates (h_1299668b): out of the
    /// world until spawned, as FUN_000dfe90 takes each out when its spawn-trigger links. A
    /// template is drawn, made solid or started only as a copy (play_triggers.rs `spawn_copy`).
    pub fn spawn_templates(&self) -> std::collections::HashSet<u32> {
        self.triggers.iter().filter_map(|t| match t.class {
            triggers::Class::Spawn { template, .. } => Some(template),
            _ => None,
        }).filter(|&n| n != 0).collect()
    }

    /// What using a button does to the level's animated objects, read from the data alone: (object
    /// name, clip, times) for each anim-trigger entry its signal reaches unchanged (the routers
    /// listening to the button, and on through the triggers they send to). The trigger runtime
    /// (play_triggers.rs) is what opens them; this is for the panel's prompt (play_usables.rs).
    /// A chain that changes the signal on the way (the tutorial gate's: the panel's sound-trigger,
    /// then its FINISHED) isn't followed.
    pub fn button_opens(&self, button: &Button) -> Vec<(u32, u32, i64)> {
        let mut todo: Vec<&triggers::Trigger> = self.triggers.iter().filter(|t| t.tag == h("router-trigger") && t.objects.contains(&button.name)).collect();
        let mut seen = vec![];
        let mut out = vec![];
        while let Some(t) = todo.pop() {
            if seen.contains(&t.name) {
                continue;
            }
            seen.push(t.name);
            for e in &t.entries {
                let clip = e.anim_clip();
                if e.signal == button.signal && clip != 0 {
                    out.extend(t.objects.iter().map(|&o| (o, clip, e.limit)));
                }
            }
            todo.extend(self.triggers.iter().filter(|n| t.targets.contains(&n.name)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A directional light of the outdoor pair named `name`, `specular` or not (the rest doesn't
    /// matter to the slots).
    fn light(name: u32, specular: bool) -> LevelLight {
        LevelLight { kind: 0, name, color: [1.0; 3], dir: Vec3::NEG_Y, strength: 1.0, indoor: false, outdoor: true, specular }
    }

    /// #700: what the crosshair can turn yellow over: an object with a radar-contact 2 or 4 of its own, or one a
    /// radar-trigger names with one of the two (e34's racks start at 0 and a trigger gives them their 4); not one
    /// given another contact, one no trigger names, or one without a name.
    #[test]
    fn what_a_radar_trigger_can_make_yellow() {
        let object = |name: u32, radar_contact: u8| Placement { tag: h("game-object"), name, kind: 0, archetype: None, transform: Mat4::IDENTITY, radar_contact,
            light_usage: 0, oriented: true, radius: -1.0, placed: false, alignment: -1, static_effects: vec![] };
        let trigger = |contact: u8, objects: &[u32]| RadarTrigger { name: 9, enabled: false, contact, time: 0.0, cue: false, on: vec![], objects: objects.to_vec() };
        let triggers = [trigger(4, &[1, 0]), trigger(3, &[2]), trigger(0, &[3]), trigger(2, &[3])];
        assert_eq!([1, 2, 3, 4, 0].map(|n| object(n, 0).can_turn_yellow(&triggers)), [true, false, true, false, false]);
        assert_eq!([0, 1, 2, 3, 4, 7].map(|c| object(4, c).can_turn_yellow(&triggers)), [false, false, true, false, true, false]);
    }

    /// FUN_000dcc10's slots (`pair_slots_of`), the lights in the order it meets them: a key light
    /// (enable-specular) takes slot 0 whichever comes first; of two fills the one met second; one
    /// fill alone leaves slot 0 empty.
    #[test]
    fn the_key_light_takes_slot_0() {
        let names = |s: [Option<&LevelLight>; 2]| s.map(|l| l.map(|l| l.name));
        let (key, fill, other) = (light(1, true), light(2, false), light(3, false));
        assert_eq!(names(pair_slots_of([&key, &fill].into_iter())), [Some(1), Some(2)]);
        assert_eq!(names(pair_slots_of([&fill, &key].into_iter())), [Some(1), Some(2)]);
        assert_eq!(names(pair_slots_of([&fill, &other].into_iter())), [Some(2), Some(3)]);
        assert_eq!(names(pair_slots_of([&fill].into_iter())), [None, Some(2)]);
    }

    /// The slots from the level file's order (`file_slots`), met last to first: a key light takes
    /// slot 0 whichever the file lists first (sdm_e34 and sdm_e13 list it first, e40 and the
    /// tutorial second: #288); of two fills the file's second (#271); a key alone slot 0 (mp3); a
    /// light of the other pair is passed over.
    #[test]
    fn the_file_is_met_last_to_first() {
        let names = |s: [Option<&LevelLight>; 2]| s.map(|l| l.map(|l| l.name));
        let (key, fill, other) = (light(1, true), light(2, false), light(3, false));
        assert_eq!(names(file_slots(&[key, fill], false)), [Some(1), Some(2)]);
        assert_eq!(names(file_slots(&[fill, key], false)), [Some(1), Some(2)]);
        assert_eq!(names(file_slots(&[fill, other], false)), [Some(3), Some(2)]);
        assert_eq!(names(file_slots(&[key], false)), [Some(1), None]);
        let indoor = LevelLight { indoor: true, outdoor: false, ..light(4, true) };
        assert_eq!(names(file_slots(&[key, indoor], false)), [Some(1), None]);
        assert_eq!(names(file_slots(&[key, indoor], true)), [Some(4), None]);
    }

    /// #327: what each link outcome takes away at the first tick. A light goes whenever the link
    /// finds nothing (no object, or no hardpoint), whatever its type (0x14f1d0); an effect only
    /// for an object link (type 1: FUN_0021a700), never for a hardpoint link, and nothing for a
    /// free or held one.
    #[test]
    fn a_link_that_finds_nothing_takes_a_light_and_an_object_effect_away() {
        use Link::*;
        for (link, light, effect) in [(Free, false, false), (Held, false, false), (Unchecked, false, false),
                                      (NoObject(PARENT_OBJECT), true, true), (NoObject(PARENT_HARDPOINT), true, false), (NoHardpoint, true, false)] {
            assert_eq!((link.light_gone(), link.effect_gone()), (light, effect), "{link:?}");
        }
    }
}
