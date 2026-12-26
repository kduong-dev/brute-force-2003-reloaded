//! The switches of the doors and gates the map editor puts down (#725, play_placed_doors.rs): a door set to open with a
//! switch (`Opens::Green`, `Opens::Red`) gets it put beside it by itself, one before the door and one behind it, as the
//! levels' big gates have one on each side. Reloaded's own, but for what a switch is and does, which is the levels':
//!
//!  - **The green one is the levels' wall panel** (`<world-button-object>`s of archetype h_ee4c83c9: e01, e16, e34, sdm_e34,
//!    the tutorial, m08_a and m08_b): "Hold [X] to activate panel.", held 0.5 s, for anyone (play_usables.rs `Usable::of_switch`).
//!    Its USE_OBJECT opens the door where a level's goes to the gate's triggers.
//!  - **The red one is m08_b's special-use panel** (placement h_1ccbf2eb, type h_effacfe2, beside its door at (-172, 77)): the
//!    same panel lit red under a cover, with reticule-action 6 and special action 1, System Bypass, which Hawk alone has
//!    (BYPASS): "Hold [X] to bypass  (Moderate).", and for another character "... to order Hawk to bypass ...". She walks up to
//!    it, its cover opens as she faces it (BEFORE_USE_OBJECT plays its clip COVER and the sound COVER_SOUND
//!    in m08_b: play_special_use.rs), and after 5 s of work it opens the door. It takes no other character's hand:
//!    without a Hawk in the squad its ring is red and it can't be used.
//!  - **Its lights**: the model has a red and a green one, and a clip, LIGHTS, that swaps them, which no level plays.
//!    Here the green one shows while the door is open or on its way. Reloaded's own.
//!  - **While its door is open or on its way a switch can't be used** (`Usables::offer`), and once it has shut both can be
//!    again. The cover shuts with the door, or as soon as Hawk leaves off. A door set to stay open (`DoorSet::stays_open`)
//!    leaves both so from its first use on: no prompt, the green light, and the red one's cover open.
//!
//! **Where it hangs** (`SwitchAt`): beside the door, at the place its archetype has (`DoorRig::switch`: the levels' own where they
//! have one there, else on the door's frame), and, for a door whose frame is too narrow for one, on the face of the wall
//! round it, looked for with nine rays (`on_wall`), as the levels' walls stand out from their doors by 0.14 to
//! 0.46 m; the Shrike gate's frame, which leans, has its face looked for in the same way (`on_frame`).
//! A made map's door may have no wall there, or a passage's side wall between: then it goes to the doorway's other side, or on
//! the side wall before the door (`beside`). With no wall at all it hangs in the air: the panel has no post. The map editor's selection
//! moves one like any other thing (play_editor_select.rs `Key::Switch`) and the door's listing keeps where, in the door's own frame,
//! so it goes with its door.
//!
//! **What there is of it on the map** (`DoorSwitch`): a root of its own with the model's parts, its collision under an object
//! number of its own (`InArena`), and its place on the list of usable objects. `hang` makes, moves and takes them off as the
//! doors' listings say, in edit mode and in play; `show` moves the red one's cover and lights. The models are built from
//! m08_b's archive, read on a thread with the first switch a map wants (0.5 s or so), and let go with the map.
//!
//! Its systems run in the placed doors' schedule (`placed_doors::PlacedDoorUpdate`). BF_DOOR_LOG=1 logs each switch as it's
//! put up, moved and used; BF_SPECIAL_LOG=1 the bypass.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Mutex;

use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::arena::physics_tris;
use bf_viewer::bf::level::{SpecialAction, LU_GEOSET};
use bf_viewer::bf::triggers::sig;
use bf_viewer::bf::weapon::hardpoint_part;
use bf_viewer::door_rig::{self, right_of, DoorRig, HangsOn, RigLeaf, SwitchPlace};
use bf_viewer::level_scene::{indoor_lit, indoor_material, object_parts, spawn_object_parts, Lamps, LevelLamps, LevelMaterial, ObjectPart};

use super::editor::{EditorMode, InArena, Placements};
use super::placed_doors::{Book, Opens, PlacedDoor, SwitchAt};
use super::usables::{Usable, Usables, BUTTON, USE_POINT};
use super::*;

/// The archive both panels are built from: m08_b has the two side by side, and it's the only level with the red one.
const ARCHIVE: &str = "m08_b";
/// The panels' archetypes, green and red.
const PANELS: [u32; 2] = [0xEE4C_83C9, 0xEFFA_CFE2];
/// What the prompt calls them: both types' display name, "panel" (h_148ec154 of common's strings).
const LABEL: (u32, &str) = (0x148E_C154, "panel");
/// The red one's special use, as m08_b's placement h_1ccbf2eb has it (levels-m08_b.xml): reticule-action 6, action 1 (Hawk's
/// System Bypass), 5 s, the high variant.
const BYPASS: SpecialAction = SpecialAction { action: super::special_use::SA_SYSTEM_BYPASS, time: 5.0, low: false };
/// The clip that opens the red one's cover (1.208 s: the cover turns 100 degrees up), which m08_b plays on the panel's
/// BEFORE_USE_OBJECT, and the clip that swaps its two lights, which nothing in the game plays.
const COVER: u32 = 0x0386_C5A7;
const LIGHTS: u32 = 0x1C06_9130;
/// The cover's sound in m08_b (sound-trigger h_e6b4c9fa on the cover's clip), and how far (m) it's heard in full and from where it isn't:
/// the sound's own in m08_b's library (its `falloff` and h_fd40e332), as the trigger's are -1. (e13's trigger of it has 7 and 15.)
pub(super) const COVER_SOUND: u32 = 0xF19D_E433;
const COVER_HEARD: (f32, f32) = (5.0, 15.0);
/// The panel's middle across it and over its origin (m): its mesh is 0.46 m to the left of it and 0.73 to the right, 1.13 to
/// 1.72 m up.
const MIDDLE: (f32, f32) = (0.13, 1.42);
/// Where across the panel, and how far over its middle (m), the wall behind it is looked for (`on_wall`): nine rays, in the middle and near
/// the edges.
const ACROSS: [f32; 3] = [0.0, -0.5, 0.5];
const HEIGHTS: [f32; 3] = [0.0, -0.25, 0.25];
/// How far (m) before and behind the place `DoorRig::switch` gives the wall is looked for: a wall up to 1.2 m thicker than the door's
/// frame each way or 0.5 m thinner. Reloaded's own (the levels' are 0.14 to 0.46 m out from their doors' middles, the
/// table's 0.22).
const WALL_FROM: f32 = 1.2;
const WALL_TO: f32 = 0.5;
/// How far a panel's origin stands out from its wall's face (m): the levels' hang with their backs 1.4 cm in the wall, 3 cm behind
/// their origins.
const PROUD: f32 = 0.03;
/// How unevenly (m) the wall may lie behind the panel from end to end for it to hang flat there, and how much nearer it may come at its foot
/// or its top than at its middle: a tunnel's wall, which is round (`on_wall`). Reloaded's own, as the rest down to CLIMB.
const FLAT: f32 = 0.2;
const LEANS: f32 = 0.4;
/// How far out from its panel (m) whoever uses it stands: the green one's use point is 0.55 m before it, the red one's 0.67.
pub(super) const STANDS: f32 = 0.6;
/// How much further from the doorway (m) than its own place a switch is tried on the wall round the door, on either side; and how much further
/// again on the other side, where its button is on the end by the door and would be half behind the door's frame.
const ALONG: [f32; 3] = [0.0, 0.6, 1.2];
const OTHER_SIDE: f32 = 0.25;
/// How far before a door (m) the walls at the sides of the way are tried for a switch that finds no place beside it (`side_wall`),
/// the nearest first; how far past the doorway's sides such a wall may stand, and how near the way's middle: a passage 2 m wide; and how
/// far off it may lead: 45 degrees.
const BEFORE: [f32; 3] = [1.5, 2.5, 4.0];
const SIDE_REACH: f32 = 1.5;
const SIDE_NEAR: f32 = 1.0;
const SIDE_TURNS: f32 = 1.0;
/// How far over or under the door's floor (m) the way's may be there: the panel hangs over that one.
const CLIMB: f32 = 1.0;
/// How far under the foot of a door's leaves (m) its floor is looked for (`doorstep`): the small gate's sill is 0.3 m under its leaf.
const FOOT: f32 = 1.5;
/// Two places closer than this (m, and as the sine of half the turn between them) are the same: a switch that hasn't moved is
/// left alone.
const SAME: f32 = 1e-4;

/// The two panels' models, on the map's book (`Book::models`): read as the first switch is wanted.
#[derive(Default)]
pub(super) enum Models {
    /// no switch wanted yet
    #[default]
    Unasked,
    /// ARCHIVE being read on a thread
    Reading(Mutex<Receiver<Result<Game, String>>>),
    /// green and red, `PANELS`' order
    Ready([Model; 2]),
    /// ARCHIVE couldn't be read: a switched door can't be opened on this map
    Missing,
}

/// A panel's model: its drawn parts, its collision, its button and use point (hardpoints BUTTON and USE_POINT), all in its
/// own frame, and its parts that clips move.
pub(super) struct Model {
    parts: Vec<ObjectPart>,
    tris: Vec<([Vec3; 3], u8)>,
    button: Vec3,
    reach: Vec3,
    moves: Vec<RigLeaf>,
}

impl Model {
    /// Archetype `arch`'s from `game` (ARCHIVE's, with its clips).
    fn of(game: &mut Game, arch: u32, assets: &mut PanelAssets, lamps: &Lamps, cache: &mut HashMap<u32, Handle<LevelMaterial>>) -> Option<Model> {
        let points = WeaponModel::load(game, arch).ok()?.hardpoints;
        let tris = physics_tris(game, arch).into_iter().map(|(t, _, m)| (t, m)).collect();
        let moves = door_rig::leaves(game, arch);
        let parts = object_parts(game, arch, &mut assets.meshes, &mut assets.materials, &mut assets.images, lamps, cache);
        // (a part's hardpoints are in its own frame: the red one's button is on its cover)
        let point = |name: u32| {
            let on = hardpoint_part(game, arch, name).and_then(|n| parts.iter().find(|p| p.name == n)).map_or(Transform::IDENTITY, |p| p.at);
            points.get(&name).map(|h| on.transform_point(h.point))
        };
        let (button, reach) = (point(BUTTON)?, point(USE_POINT)?);
        Some(Model { parts, tris, button, reach, moves })
    }
}

/// What the panels are built with.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct PanelAssets<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<LevelMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    buffers: ResMut<'w, Assets<ShaderStorageBuffer>>,
}

/// One of a placed door's switches, on its root.
#[derive(Component)]
pub(super) struct DoorSwitch {
    /// its door's number among the placed things, and whether it's the one behind the door
    pub(super) door: u32,
    pub(super) back: bool,
    red: bool,
    /// what it goes by on the list of usables (`name_of`)
    name: u32,
    /// its drawn parts that move, each with its clip's place in `Model::moves`
    moving: Vec<(Entity, usize)>,
    /// where its collision and its use point were last put (the selection moves its root by itself)
    stands: Transform,
    /// what its place was last worked out for: its door's place and how far that is over its floor, and its setting; and how many things
    /// had been placed on the map then (`hang`)
    hung: Option<(Transform, f32, SwitchAt)>,
    placed: u32,
    /// the red one's cover: whether Hawk has opened it, and seconds into its clip
    lifted: bool,
    cover: f32,
    /// whether its lights are swapped
    lit: bool,
}

/// What a switch goes by on the list of usables: the hash of `switch:<door>:front` or `:back`.
fn name_of(door: u32, back: bool) -> u32 {
    bf_viewer::bf::hash::h(&format!("switch:{door}:{}", side_word(back)))
}

/// Which of a door's two switches, in words.
pub(super) fn side_word(back: bool) -> &'static str {
    if back { "back" } else { "front" }
}

/// Where a switch at `at` of the frame of the door at `door`, its height over the floor the door stands on (`stands` under the door's
/// origin, `Placement::stands`), turned `yaw`, is in the world.
fn place_of(door: &Transform, stands: f32, at: Vec3, yaw: f32) -> Transform {
    Transform::from_translation(door.transform_point(at - Vec3::Y * stands)).with_rotation(door.rotation * Quat::from_rotation_y(yaw))
}

/// The setting that puts a door's switch where it is in the world, `place` (`place_of`'s other way round), to a tenth of a millimetre: what a
/// map file keeps of it reads back the same.
pub(super) fn setting_of(door: &Transform, stands: f32, place: &Transform) -> SwitchAt {
    let round = |x: f32| (x * 1e4).round() / 1e4;
    let back = door.rotation.inverse();
    let at = back * (place.translation - door.translation) + Vec3::Y * stands;
    SwitchAt::At { at: at.to_array().map(round).into(), yaw: round(wrap_angle((back * place.rotation).to_euler(EulerRot::YXZ).0)) }
}

/// A door that works, as `hang` puts up its switches: its place and how far that is over the floor it stands on (`Placement::stands`), its object
/// number in the arena, and its two switches, the one before it and the one behind it: whether they're red, and where each hangs. None for one
/// it doesn't have.
struct Hung<'a> {
    door: &'a PlacedDoor,
    place: &'a Transform,
    stands: f32,
    object: Option<u32>,
    red: bool,
    switches: [Option<SwitchAt>; 2],
}

impl Hung<'_> {
    /// Where its switch `back` hangs for the setting `at`, past the objects `past`, and that in words for the log: None if it's
    /// deleted.
    fn at(&self, arena: Option<&world::Arena>, back: bool, at: SwitchAt, past: &[u32]) -> Option<(Transform, &'static str)> {
        match at {
            SwitchAt::Off => None,
            SwitchAt::At { at, yaw } => Some((place_of(self.place, self.stands, at, yaw), "where it was put")),
            SwitchAt::Beside => {
                let (rig, own) = (&self.door.rig, self.door.rig.switch(self.door.arch, back));
                let stands = arena.map_or(self.stands, |a| doorstep(a, self.place, self.stands, rig, past));
                let there = place_of(self.place, stands, own.at, own.yaw);
                Some(arena.map_or((there, "beside it"), |a| {
                    let there = if own.on == HangsOn::Leaning { on_frame(a, &there, self.object, past) } else { there };
                    beside(&Way::of(a, self.place, stands, rig, &own, back, past), &there, own.on == HangsOn::Wall)
                }))
            }
        }
    }
}

/// How far a door's origin is over the floor its switches go by: `stands`, its listing's (`Placement::stands`), if there's a floor a step from
/// that height under its doorway or just before or behind it; else the lowest found there down to its leaves' foot (FOOT). A door
/// of a map file from before #1001 has no `lift`, and an iris' or a shutter's origin is 4 m over its floor. The listing's where there's
/// no floor at all.
fn doorstep(arena: &world::Arena, door: &Transform, stands: f32, rig: &DoorRig, past: &[u32]) -> f32 {
    let (lo, hi) = rig.doorway(None, stands);
    let (middle, y) = ((lo + hi) * 0.5, door.translation.y);
    let step = rig.front * ((hi - lo).dot(rig.front.abs()) * 0.5 + 1.0);
    let found: Vec<f32> = [0.0, 1.0, -1.0].iter().filter_map(|k| {
        let p = door.transform_point(Vec3::new(middle.x, 0.0, middle.z) + step * *k);
        arena.floor_below_except(p.x, p.z, y + middle.y, world::Body::Character, past)
    }).map(|f| y - f.0).filter(|&under| under <= FOOT - lo.y).collect();
    if found.iter().any(|under| (under - stands).abs() <= STEP_UP) {
        return stands;
    }
    found.into_iter().reduce(f32::max).unwrap_or(stands)
}

/// The way up to a door on one of its sides, for the switch there to find its place by (`beside`): in the world, at the height the
/// panel's middle has over the door's floor.
struct Way<'a> {
    arena: &'a world::Arena,
    /// the objects that are no wall to it: the doors that work, their switches, the vehicles and their wrecks
    past: &'a [u32],
    /// the doorway's middle, the way out of it on that side and what is on the right there (`door_rig::right_of`)
    middle: Vec3,
    out: Vec3,
    right: Vec3,
    /// how far (m) from its middle the doorway goes to each side and out, and how far out the switch's own place is
    half: f32,
    deep: f32,
    own: f32,
}

impl<'a> Way<'a> {
    /// The way before the door of `rig` at `door`, `stands` over its floor, or behind it (`back`), for the switch whose own place there
    /// is `own`.
    fn of(arena: &'a world::Arena, door: &Transform, stands: f32, rig: &DoorRig, own: &SwitchPlace, back: bool, past: &'a [u32]) -> Way<'a> {
        let out = if back { -rig.front } else { rig.front };
        let (lo, hi) = rig.doorway(None, stands);
        let (middle, size) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        Way { arena, past, middle: door.transform_point(Vec3::new(middle.x, own.at.y + MIDDLE.1 - stands, middle.z)), out: door.rotation * out,
              right: door.rotation * right_of(out), half: size.dot(right_of(out).abs()), deep: size.dot(out.abs()), own: (own.at - middle).dot(out) }
    }

    /// Whether nothing stands between two points.
    fn clear(&self, from: Vec3, to: Vec3) -> bool {
        let by = to - from;
        by.length() < SAME || self.arena.ray_wall(from, by.normalize(), by.length(), self.past).is_none()
    }

    /// Whether someone in the doorway gets to a panel at `there` with nothing between: straight out till he's level with where he
    /// stands to use it, and then across to that.
    fn reached(&self, there: &Transform) -> bool {
        let user = there.transform_point(Vec3::new(MIDDLE.0, MIDDLE.1, STANDS));
        let level = self.middle + self.out * (user - self.middle).dot(self.out).max(self.deep + STANDS);
        self.clear(self.middle + self.out * self.deep, level) && self.clear(level, user)
    }

    /// `there` on the doorway's other side: its panel as far to the left of the doorway's middle as it was to the right, and OTHER_SIDE more,
    /// facing the same way.
    fn mirrored(&self, there: &Transform) -> Transform {
        let panel = there.transform_point(Vec3::X * MIDDLE.0);
        Transform { translation: there.translation - self.right * (2.0 * (panel - self.middle).dot(self.right) + OTHER_SIDE), ..*there }
    }

    /// A panel on the wall at the side of the way (`side`: `right` or its other way), `before` m out from the door or from its switch's
    /// own place, turned as the wall is there, over the way's floor (CLIMB; its middle's: a tunnel's goes up to its sides): None with no
    /// floor there, or no wall near enough (SIDE_REACH, SIDE_NEAR) that goes along the way (SIDE_TURNS), is flat and can be reached.
    fn side_wall(&self, side: Vec3, before: f32) -> Option<Transform> {
        let from = self.middle + self.out * (self.deep.max(self.own) + before);
        let floor = self.middle.y - MIDDLE.1;
        let floor = self.arena.floor_below_except(from.x, from.z, floor + CLIMB, world::Body::Character, self.past).map(|f| f.0).filter(|&f| f >= floor - CLIMB)?;
        let from = Vec3 { y: floor + MIDDLE.1, ..from };
        if !self.clear(self.middle + self.out * self.deep, from) {
            return None;
        }
        let met = |out: f32| self.arena.ray_wall(from + self.out * out, side, self.half + SIDE_REACH, self.past);
        let [here, near, far] = ACROSS.map(met);
        let (here, off) = (here?, (far? - near?) / (ACROSS[2] - ACROSS[1]));
        if here < SIDE_NEAR || off.abs() > SIDE_TURNS {
            return None;
        }
        // (`off`: how much further off the wall is a metre further out)
        let face = (self.out * off - side).normalize();
        let turn = Quat::from_rotation_y(face.x.atan2(face.z));
        let there = Transform::from_translation(from + side * here - turn * Vec3::new(MIDDLE.0, MIDDLE.1, 0.0)).with_rotation(turn);
        let (hung, behind) = on_wall(self.arena, &there, self.past);
        (behind == Behind::Wall && self.reached(&hung)).then_some(hung)
    }
}

/// Where a door's switch hangs that nobody has moved, and that in words for the log: `there`, its own place beside the door (on the wall
/// round it if `wall`, else on the door's frame), unless a made map has something else there. Then the first of these that can be reached
/// from the doorway: the wall on the doorway's other side, that wall further along on either side (ALONG), the wall at the right and the left
/// of the way before the door, the edge of a wall beside the doorway, the air there; and its own place after all if there's none.
/// Reloaded's own: the levels' doors are all set in walls with room beside them.
fn beside(way: &Way, there: &Transform, wall: bool) -> (Transform, &'static str) {
    // (the hut's second hangs on its back wall, inside: it faces the doorway, and there's no way beyond it)
    if (there.rotation * Vec3::Z).dot(way.out) < -0.5 || (!wall && way.reached(there)) {
        return (*there, "on its frame");
    }
    let sides = [(*there, way.right, "on the wall beside it"), (way.mirrored(there), -way.right, "on the wall on its other side")];
    let mut found = vec![];
    for (t, further, says) in ALONG.iter().filter(|_| wall).flat_map(|&a| sides.map(|(t, further, says)| (t, further * a, says))) {
        let (t, behind) = on_wall(way.arena, &Transform { translation: t.translation + further, ..t }, way.past);
        if way.reached(&t) {
            if behind == Behind::Wall {
                return (t, says);
            }
            found.push((t, behind));
        }
    }
    if let Some(t) = BEFORE.iter().find_map(|&b| [way.right, -way.right].iter().find_map(|&s| way.side_wall(s, b))) {
        return (t, "on the wall at the side of the way");
    }
    match found.iter().find(|f| f.1 == Behind::Part).or(found.first()) {
        Some((t, Behind::Part)) => (*t, "partly on a wall"),
        Some((t, _)) => (*t, "in the air"),
        None if wall => (on_wall(way.arena, there, way.past).0, "out of reach"),
        None => (*there, "out of reach"),
    }
}

/// What is behind a panel (`on_wall`): a wall it lies flat on (FLAT), one behind a part of it or an uneven one, or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Behind {
    Wall,
    Part,
    Nothing,
}

/// `there` moved out or in, along the way the panel faces, to hang on the face of the wall found there, and what that is: the outermost of
/// what nine rays from in front meet (ACROSS, HEIGHTS, WALL_FROM, WALL_TO), past the objects `past` and the level's invisible walls, so that none
/// of the panel is in the wall. What stands out further than LEANS under or over the panel's middle is something before the wall, not the wall. `there`
/// itself where there's nothing.
fn on_wall(arena: &world::Arena, there: &Transform, past: &[u32]) -> (Transform, Behind) {
    let out = there.rotation * Vec3::Z;
    let met = |x: f32, y: f32| {
        let from = there.transform_point(Vec3::new(MIDDLE.0 + x, MIDDLE.1 + y, WALL_FROM));
        arena.ray_wall(from, -out, WALL_FROM + WALL_TO, past).unwrap_or(f32::MAX)
    };
    // (each row's nearest and furthest, the middle one first)
    let rows = HEIGHTS.map(|y| ACROSS.map(|x| met(x, y))).map(|r| r.iter().fold((f32::MAX, 0.0_f32), |(near, far), &d| (near.min(d), far.max(d))));
    let (wall, near) = (rows[0].0, rows.iter().map(|r| r.0).fold(f32::MAX, f32::min));
    if near == f32::MAX {
        return (*there, Behind::Nothing);
    }
    let leans = wall - near <= LEANS;
    let behind = if leans && rows[0].1 - wall <= FLAT { Behind::Wall } else { Behind::Part };
    let at = if leans || wall == f32::MAX { near } else { wall };
    (Transform { translation: there.translation + out * (WALL_FROM - at + PROUD), ..*there }, behind)
}

/// `there` moved out or in to the face of its door's own frame, which leans (`HangsOn::Leaning`): `on_wall`, with the door's object `own` no
/// longer among those it looks past.
fn on_frame(arena: &world::Arena, there: &Transform, own: Option<u32>, past: &[u32]) -> Transform {
    let others: Vec<u32> = past.iter().copied().filter(|&o| Some(o) != own).collect();
    on_wall(arena, there, &others).0
}

/// The uses of the switches this frame: their events taken out of the triggers' (no trigger of a level listens to them), a use
/// (USE_OBJECT) passed on to the door, and Hawk's hand on the red one (BEFORE_USE_OBJECT) opening its cover.
pub(super) fn uses(mut events: ResMut<triggers::TriggerEvents>, mut switches: Query<&mut DoorSwitch>, mut doors: Query<&mut PlacedDoor>, player: Res<Player>) {
    if events.0.is_empty() || switches.is_empty() {
        return;
    }
    let log = std::env::var("BF_DOOR_LOG").is_ok();
    events.0.retain(|e| {
        let Some(mut s) = switches.iter_mut().find(|s| s.name == e.from) else { return true };
        match e.signal {
            sig::USE_OBJECT => {
                if let Some(mut d) = doors.iter_mut().find(|d| d.id == s.door) {
                    d.used = true;
                }
            }
            sig::BEFORE_USE_OBJECT => s.lifted = true,
            _ => {}
        }
        if log {
            println!("t {:.2}: door {}'s {} switch ({}): {} from h_{:08x}", player.sim_time, s.door, if s.red { "red" } else { "green" }, side_word(s.back),
                     sig::name(e.signal), e.subject);
        }
        false
    });
}

/// The doors' switches made, moved and taken off as their listings say (see the module's notes). Where one hangs is worked out again when
/// its door has moved, and by turns, one switch a frame, when something has been placed on the map or, in edit mode, where a wall may be on
/// the move, always. Not in play: a gate that opens beside it, or a hummer that passes, doesn't take it along.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn hang(mut commands: Commands, mut books: Query<&mut Book>, doors: Query<(&PlacedDoor, &Transform, Option<&InArena>), Without<DoorSwitch>>,
                   mut switches: Query<(Entity, &mut DoorSwitch, &mut Transform, Option<&InArena>)>, placements: Res<Placements>,
                   usables: Option<ResMut<Usables>>, wrecks: Query<&super::vehicle_wreck::Wrecks>, game: Res<GameData>, map: Res<MapLevel>,
                   level_lamps: Option<Res<LevelLamps>>, mut indoor: ResMut<super::editor_indoor::Indoor>, mode: Res<State<EditorMode>>, mut assets: PanelAssets,
                   mut status: ResMut<UsePanel>) {
    if doors.is_empty() && switches.is_empty() {
        return;
    }
    let (Ok(mut book), Some(mut usables)) = (books.single_mut(), usables) else { return };
    let Book { models, turn, .. } = &mut *book;
    *turn = (*turn + 1) % switches.iter().len().max(1);
    let log = std::env::var("BF_DOOR_LOG").is_ok();
    let editing = *mode.get() == EditorMode::Edit;
    // what hangs where: each door's setting, for the switches it has and the ones it lacks
    let hung: Vec<Hung> = doors.iter().map(|(door, place, object)| {
        let listed = placements.get(door.id);
        let set = listed.and_then(|p| p.thing.door()).filter(|s| s.how.manual());
        Hung { door, place, stands: listed.map_or(0.0, |p| p.stands()), object: object.map(|a| a.object), red: set.is_some_and(|s| s.how == Opens::Red),
               switches: [0, 1].map(|k| set.map(|s| s.switches[k]).filter(|&s| s != SwitchAt::Off)) }
    }).collect();
    // (the wall isn't one of the doors' own switches, their doors, a vehicle or a hummer's wreck, which is an object of its own; a chopper
    // that bursts leaves nothing solid)
    let past: Vec<u32> = switches.iter().filter_map(|s| s.3.map(|a| a.object)).chain(hung.iter().filter_map(|h| h.object))
        .chain(usables.crafts().map(|v| v.object as u32)).chain(wrecks.iter().flat_map(|w| w.objects())).collect();
    let mut have = std::collections::HashSet::new();
    for (k, (e, mut s, mut at, own)) in switches.iter_mut().enumerate() {
        let wanted = hung.iter().find(|h| h.door.id == s.door && h.red == s.red).and_then(|h| Some((h, h.switches[s.back as usize]?)));
        let Some((h, setting)) = wanted.filter(|_| have.insert((s.door, s.back))) else {
            if let Some((a, own)) = world::arena().zip(own) {
                a.take_out(own.object);
            }
            usables.remove_switch(s.name);
            commands.entity(e).despawn();
            if log {
                println!("door {}'s {} switch ({}) taken off", s.door, if s.red { "red" } else { "green" }, side_word(s.back));
            }
            continue;
        };
        let arena = world::arena();
        let (of, placed) = ((*h.place, h.stands, setting), arena.as_ref().map_or(0, |a| a.objects()));
        if s.hung == Some(of) && !(k == *turn && (editing || s.placed != placed)) {
            continue;
        }
        (s.hung, s.placed) = (Some(of), placed);
        let Some((to, says)) = h.at(arena.as_deref(), s.back, setting, &past) else { continue };
        if same(&s.stands, &to) {
            continue;
        }
        if log {
            println!("door {}'s {} switch ({}) hangs {says}, at {:.2} facing {:.0} deg", s.door, if s.red { "red" } else { "green" }, side_word(s.back),
                     to.translation, yaw_deg(&to));
        }
        (s.stands, *at) = (to, to);
        if let Some((a, own)) = arena.zip(own) {
            move_collision(&a, own, &to);
        }
        if let Models::Ready(m) = &*models {
            usables.set_switch(usable(&s, &m[s.red as usize], &to, &game.0));
        }
    }
    let lacking: Vec<(&Hung, bool, SwitchAt)> = hung.iter().flat_map(|h| [false, true].into_iter().filter_map(move |back| Some((h, back, h.switches[back as usize]?))))
        .filter(|w| !have.contains(&(w.0.door.id, w.1))).collect();
    if lacking.is_empty() {
        return;
    }
    // the models, read with the first one wanted
    if matches!(models, Models::Unasked) {
        *models = read_models(&game.0);
    }
    if let Models::Reading(rx) = &*models {
        let got = match rx.lock().map(|r| r.try_recv()) {
            Ok(Ok(got)) => got,
            Ok(Err(TryRecvError::Empty)) => return,
            _ => Err("the loading thread stopped".into()),
        };
        // (lit as the map's other placed things are: play_placed_vehicles.rs, play_editor_indoor.rs)
        let lamps = match (map.0.as_ref(), level_lamps) {
            (Some(_), Some(l)) => Lamps { lamps: l.0.clone(), ..default() },
            _ => indoor.flat_lamps(&mut assets.buffers),
        };
        let mut cache = HashMap::new();
        let made = got.and_then(|mut g| {
            let [green, red] = PANELS.map(|a| Model::of(&mut g, a, &mut assets, &lamps, &mut cache).ok_or(format!("h_{a:08x} has no model with a button there")));
            Ok([green?, red?])
        });
        *models = match made {
            Ok(m) => Models::Ready(m),
            Err(e) => {
                eprintln!("placed doors: no switches: {ARCHIVE}: {e}");
                status.message = Some(("The doors' switches couldn't be loaded".into(), super::testtools::MESSAGE_TIME));
                Models::Missing
            }
        };
    }
    let Models::Ready(ready) = &*models else { return };
    // where each goes, and then their collision into the arena all at once (a map file's doors want theirs together): so none is a wall to
    // another either
    let arena = world::arena();
    let up: Vec<(&Hung, bool, Transform, &'static str)> = lacking.into_iter()
        .filter_map(|(h, back, setting)| h.at(arena.as_deref(), back, setting, &past).map(|(at, says)| (h, back, at, says))).collect();
    let solid: Vec<_> = up.iter().map(|(h, _, at, _)| (ready[h.red as usize].tris.as_slice(), at.compute_matrix())).collect();
    let objects = world::Arena::place_all(&solid, GROUND);
    let mut indoor_copies = HashMap::new();
    for ((h, back, at, says), object) in up.into_iter().zip(objects) {
        let (id, red) = (h.door.id, h.red);
        let model = &ready[red as usize];
        let root = commands.spawn((at, Visibility::default(), Name::new(format!("switch of door {id} ({})", side_word(back))))).id();
        let drawn = spawn_object_parts(&mut commands, &model.parts, root, |p| {
            if indoor_lit(LU_GEOSET, p.indoor) { indoor_material(&mut assets.materials, &mut indoor_copies, &p.material) } else { p.material.clone() }
        });
        let moving = drawn.iter().zip(&model.parts).filter_map(|(&e, p)| Some((e, model.moves.iter().position(|l| l.name == p.name)?))).collect();
        let s = DoorSwitch { door: id, back, red, name: name_of(id, back), moving, stands: at, hung: None, placed: 0, lifted: false, cover: 0.0, lit: false };
        if let Some(object) = object {
            commands.entity(root).insert(InArena { object, rest: at.compute_matrix() });
        }
        usables.set_switch(usable(&s, model, &at, &game.0));
        if log {
            println!("door {}'s {} switch ({}) put up {says}, at {:.2} facing {:.0} deg, button at {:.2}: usable h_{:08x}, object {object:?}, {} collision triangles", s.door,
                     if red { "red" } else { "green" }, side_word(back), at.translation, yaw_deg(&at), at.transform_point(model.button), s.name, model.tris.len());
        }
        commands.entity(root).insert(s);
    }
}

/// Starts the reading of ARCHIVE for the models: on a thread, or at once in a run made to repeat (`determinism::on`).
fn read_models(game: &Game) -> Models {
    let mut own = game.scenery_base();
    let read = move || own.load_moving_scenery(&data_dir(), ARCHIVE, &PANELS.into_iter().collect()).map(|_| own);
    let (tx, rx) = std::sync::mpsc::channel();
    if determinism::on() {
        let _ = tx.send(read());
    } else {
        std::thread::spawn(move || {
            let _ = tx.send(read());
        });
    }
    Models::Reading(Mutex::new(rx))
}

/// The usable of switch `s`, whose panel `model` hangs at `at`.
fn usable(s: &DoorSwitch, model: &Model, at: &Transform, game: &Game) -> Usable {
    let label = game.strings.get(&LABEL.0).map_or(LABEL.1, |l| l.as_str());
    Usable::of_switch(s.name, label, s.red.then_some(&BYPASS), at.transform_point(model.button), at.transform_point(model.reach))
}

/// The way a place faces, in degrees, for the log.
fn yaw_deg(at: &Transform) -> f32 {
    at.rotation.to_euler(EulerRot::YXZ).0.to_degrees()
}

/// Whether two places are the same (SAME). (Not by `angle_between`: its arc cosine makes 0.0005 rad of the turn between two equal rotations.)
fn same(a: &Transform, b: &Transform) -> bool {
    a.translation.distance(b.translation) < SAME && (a.rotation.conjugate() * b.rotation).xyz().length() < SAME
}

/// A switch's collision `own` moved to `to` (`Arena::movable`).
fn move_collision(arena: &world::Arena, own: &InArena, to: &Transform) {
    if arena.movable(own.object, own.rest).is_ok() {
        arena.move_object(own.object, to.compute_matrix());
    }
}

/// Each switch as its door stands (see the module's notes): whether it can be used, the red one's cover, open while Hawk works on it and till the
/// door has shut again, with its sound as it opens, and its lights.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(time: Res<Time>, books: Query<&Book>, mut switches: Query<(&mut DoorSwitch, &Transform)>, doors: Query<&PlacedDoor>,
                   mut parts: Query<&mut Transform, Without<DoorSwitch>>, usables: Option<ResMut<Usables>>, mut player: ResMut<Player>, squad: Res<Squad>,
                   game: Res<GameData>, cutscenes: Res<script::Cutscenes>) {
    let Some(Models::Ready(models)) = books.single().ok().map(|b| &b.models) else { return };
    let Some(mut usables) = usables else { return };
    let dt = frame_dt(&time);
    for (mut s, at) in &mut switches {
        let rest = doors.iter().find(|d| d.id == s.door).is_none_or(|d| d.at_rest());
        usables.offer(s.name, rest);
        if !s.red {
            continue;
        }
        // (left off, or given up without a word: the cover shuts once no use has the switch)
        let worked = std::iter::once(&*player).chain(squad.0.iter()).any(|u| u.special.as_ref().is_some_and(|x| x.linked() && x.object.name == s.name));
        s.lifted &= worked || !rest;
        let moves = &models[1].moves;
        let length = moves.iter().find(|l| l.clip == COVER).map_or(0.0, |l| l.duration);
        let was = s.cover;
        let to = if s.lifted { (was + dt).min(length) } else { (was - dt).max(0.0) };
        if to != was {
            if was == 0.0 && game.0.sounds.has(COVER_SOUND) {
                let ears = cutscenes.camera_at().or_else(turret_control::listener).or_else(vehicles::listener)
                    .unwrap_or(player.position + Vec3::Y * (GROUND + player.height.max(0.0)));
                let volume = game.0.sounds.params(COVER_SOUND).map_or(1.0, |p| p.volume)
                    * triggers::sounds::distance_gain(ears.distance(at.transform_point(models[1].button)), COVER_HEARD.0, COVER_HEARD.1);
                if volume > 0.0 {
                    player.sound_queue.push((COVER_SOUND, volume));
                }
            }
            s.cover = to;
            pose(&s, moves, COVER, to, &mut parts);
        }
        if s.lit == rest {
            s.lit = !rest;
            pose(&s, moves, LIGHTS, if s.lit { f32::INFINITY } else { 0.0 }, &mut parts);
        }
    }
}

/// Switch `s`'s parts that `clip` moves put where it has them `t` s in.
fn pose(s: &DoorSwitch, moves: &[RigLeaf], clip: u32, t: f32, parts: &mut Query<&mut Transform, Without<DoorSwitch>>) {
    for &(e, k) in s.moving.iter().filter(|m| moves[m.1].clip == clip) {
        if let Ok(mut tr) = parts.get_mut(e) {
            *tr = moves[k].pose(t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A switch's setting puts it back where it was, whatever way its door stands, and is the same again when it's read off once
    /// more (what a map file keeps).
    #[test]
    fn a_switch_s_setting_puts_it_back() {
        let door = Transform::from_xyz(12.5, 3.25, -40.0).with_rotation(Quat::from_rotation_y(2.4));
        let place = Transform::from_xyz(15.0, 2.0, -38.0).with_rotation(Quat::from_rotation_y(-3.0));
        let set = setting_of(&door, 1.33, &place);
        let SwitchAt::At { at, yaw } = set else { panic!("{set:?}") };
        let back = place_of(&door, 1.33, at, yaw);
        assert!(back.translation.distance(place.translation) < 2e-4 && back.rotation.angle_between(place.rotation) < 2e-3, "{back:?}");
        assert_eq!(setting_of(&door, 1.33, &back), set);
        // (at the door's floor: 0 up)
        let foot = Transform::from_xyz(12.5, 3.25 - 1.33, -40.0);
        assert!(matches!(setting_of(&door, 1.33, &foot), SwitchAt::At { at, .. } if at.abs().max_element() < 1e-4));
    }

    /// A switch that hasn't moved is the same whatever way it faces, so it's left alone.
    #[test]
    fn a_place_is_the_same_as_itself() {
        for i in 0..720 {
            let at = Transform::from_xyz(i as f32, 1.4, -0.3).with_rotation(Quat::from_rotation_y((i as f32 * 0.5).to_radians()) * Quat::from_rotation_y(0.3));
            assert!(same(&at, &at) && same(&at, &Transform { rotation: -at.rotation, ..at }), "{i}");
            assert!(!same(&at, &at.with_rotation(at.rotation * Quat::from_rotation_y(0.001))) && !same(&at, &at.with_translation(at.translation + Vec3::X * 0.001)), "{i}");
        }
    }

    /// A door's two switches have names of their own, and none is a turret's or a hummer's.
    #[test]
    fn each_switch_has_its_own_name() {
        let names = [name_of(1, false), name_of(1, true), name_of(2, false), super::super::placed_vehicles::name_of(1), super::super::placed_turrets::name_of(1)];
        assert_eq!(names.iter().collect::<std::collections::HashSet<_>>().len(), names.len());
    }

    /// An arena of upright walls 5 m high from `from` to `to`, (x, z) each, on a floor at 0.
    fn walls(of: &[([f32; 2], [f32; 2])]) -> world::Arena {
        of.iter().fold(world::Arena::flat(0.0), |a, (from, to)| {
            let p = |v: &[f32; 2], y: f32| Vec3::new(v[0], y, v[1]);
            a.with_piece(&[([p(from, -1.0), p(to, -1.0), p(to, 4.0)], 0u8), ([p(from, -1.0), p(to, 4.0), p(from, 4.0)], 0)], Mat4::IDENTITY).0
        })
    }

    /// Beside a door in a wall the switch hangs on the wall's face, 3 cm proud, whichever way the wall is thicker or thinner than the
    /// table has it; with nothing there, at the table's place. Its own door and another switch aren't walls to it.
    #[test]
    fn it_hangs_on_the_wall() {
        let there = Transform::from_xyz(2.42, 0.0, 0.22);
        assert_eq!(on_wall(&walls(&[]), &there, &[]), (there, Behind::Nothing));
        for z in [0.14, 0.46, 1.2, -0.2] {
            let a = walls(&[([-10.0, z], [10.0, z])]);
            let (hung, behind) = on_wall(&a, &there, &[]);
            assert!((hung.translation - Vec3::new(2.42, 0.0, z + PROUD)).length() < 1e-4 && behind == Behind::Wall, "{z}: {hung:?}");
            assert_eq!(on_wall(&a, &there, &[0]), (there, Behind::Nothing));
        }
        // (a pillar beside the door, under one end of the panel: it's hung clear of it)
        let (hung, behind) = on_wall(&walls(&[([-10.0, 0.2], [10.0, 0.2]), ([2.8, 0.6], [4.0, 0.6])]), &there, &[]);
        assert!((hung.translation.z - 0.63).abs() < 1e-4 && behind == Behind::Part, "{hung:?}");
        // (a wall too far behind isn't its door's)
        assert_eq!(on_wall(&walls(&[([-10.0, -1.0], [10.0, -1.0])]), &there, &[]), (there, Behind::Nothing));
        // (a wall that leans out at its foot, 0.8 m a metre, as a tunnel's does: the panel's foot is clear of it; and a crate 1.3 m high before a
        // wall, over whose edge it hangs)
        let slope = |z: f32, by: f32, top: f32| {
            let p = |x: f32, y: f32| Vec3::new(x, y, z - by * (y - MIDDLE.1));
            [([p(-10.0, -1.0), p(10.0, -1.0), p(10.0, top)], 0u8), ([p(-10.0, -1.0), p(10.0, top), p(-10.0, top)], 0)]
        };
        let (tunnel, _) = world::Arena::flat(0.0).with_piece(&slope(0.3, 0.8, 4.0), Mat4::IDENTITY);
        let (hung, behind) = on_wall(&tunnel, &there, &[]);
        assert!((hung.translation.z - (0.3 + 0.8 * 0.25 + PROUD)).abs() < 1e-3 && behind == Behind::Wall, "{hung:?}");
        let (crate_, _) = walls(&[([-10.0, 0.2], [10.0, 0.2])]).with_piece(&slope(1.0, 0.0, 1.3), Mat4::IDENTITY);
        let (hung, behind) = on_wall(&crate_, &there, &[]);
        assert!((hung.translation.z - (0.2 + PROUD)).abs() < 1e-3 && behind == Behind::Part, "{hung:?}");
    }

    /// On a frame that leans back as it goes up, 0.23 m a metre as the Shrike gate's does, the switch hangs on the face at its own height, its foot
    /// 3 cm off it, however deep the gate is sunk; not on another door before it.
    #[test]
    fn it_hangs_on_a_leaning_frame() {
        let there = Transform::from_xyz(3.6, 0.0, 8.48);
        let slab = |z: f32, by: f32| {
            let p = |x: f32, y: f32| Vec3::new(x, y, z - by * y);
            [([p(2.5, -3.0), p(5.0, -3.0), p(5.0, 7.0)], 0u8), ([p(2.5, -3.0), p(5.0, 7.0), p(2.5, 7.0)], 0)]
        };
        for sunk in [-0.29_f32, 0.0, 0.87, 1.6] {
            let (gate, own) = world::Arena::flat(-9.0).with_piece(&slab(8.68, 0.23), Mat4::from_translation(Vec3::NEG_Y * sunk));
            let (arena, other) = gate.with_piece(&slab(9.2, 0.0), Mat4::IDENTITY);
            let hung = on_frame(&arena, &there, Some(own), &[own, other]);
            let foot = 8.68 - 0.23 * (MIDDLE.1 - 0.25 + sunk) + PROUD;
            assert!((hung.translation - Vec3::new(3.6, 0.0, foot)).length() < 1e-3 && hung.rotation == there.rotation, "sunk {sunk}: {hung:?}, not {foot}");
            // (a door whose frame isn't looked at hangs it at the table's place)
            assert_eq!(on_wall(&arena, &there, &[own, other]), (there, Behind::Nothing));
        }
    }

    /// A door 3.2 m wide and 3.5 high in the plane z 0, one leaf that goes up.
    fn door() -> DoorRig {
        let shut = (Vec3::new(-1.6, 0.0, -0.1), Vec3::new(1.6, 3.5, 0.1));
        let motion = bf_viewer::level_scene::LeafMotion::Slide { axis: Vec3::Y, travel: 3.5, curve: vec![], interval: 0.0 };
        DoorRig { leaves: vec![RigLeaf { name: 1, closed: Transform::IDENTITY, motion, clip: 1, duration: 1.2, shut, own: shut, with: [true; 2] }],
                  front: Vec3::Z, right: Vec3::X, flat: false }
    }

    /// The floor a door's switches go by: its listing's height over it, a step off or not; the floor found under its leaves for an iris
    /// from a map file without the height, whose origin is its middle; and the listing's again for one that hangs over nothing.
    #[test]
    fn its_height_counts_from_the_floor_under_the_doorway() {
        let mut iris = door();
        (iris.leaves[0].shut.0.y, iris.leaves[0].shut.1.y) = (-4.4, 4.4);
        let floor = world::Arena::flat(0.0);
        let at = |y: f32| Transform::from_xyz(7.0, y, 3.0).with_rotation(Quat::from_rotation_y(0.4));
        assert_eq!(doorstep(&floor, &at(4.2), 4.2, &iris, &[]), 4.2);
        assert_eq!(doorstep(&floor, &at(4.2), 3.9, &iris, &[]), 3.9);
        assert!((doorstep(&floor, &at(4.2), 0.0, &iris, &[]) - 4.2).abs() < 1e-5);
        assert_eq!(doorstep(&floor, &at(9.0), 0.0, &iris, &[]), 0.0);
        assert_eq!(doorstep(&floor, &at(0.1), 0.0, &door(), &[]), 0.0);
        // (a crate in the doorway isn't its floor)
        let p = |x: f32, z: f32| Vec3::new(7.0 + x, 1.2, 3.0 + z);
        let (crate_, _) = world::Arena::flat(0.0).with_piece(&[([p(-0.5, -0.5), p(0.5, 0.5), p(0.5, -0.5)], 0), ([p(-0.5, -0.5), p(-0.5, 0.5), p(0.5, 0.5)], 0)], Mat4::IDENTITY);
        assert!((doorstep(&crate_, &at(4.2), 0.0, &iris, &[]) - 4.2).abs() < 1e-5);
    }

    /// Where the switch before (`back`: behind) a door at `at` hangs among `walls`, for a place on the wall round it (`wall`) or on its frame, and
    /// its panel's middle in the door's own frame.
    fn hung(walls: &world::Arena, at: Transform, back: bool, wall: bool) -> (Vec3, &'static str) {
        let (rig, turn) = (door(), if back { std::f32::consts::PI } else { 0.0 });
        let own = SwitchPlace { at: Quat::from_rotation_y(turn) * Vec3::new(2.42, 0.0, 0.22), yaw: turn, on: if wall { HangsOn::Wall } else { HangsOn::Frame } };
        let (t, says) = beside(&Way::of(walls, &at, 0.0, &rig, &own, back, &[]), &place_of(&at, 0.0, own.at, own.yaw), wall);
        (at.compute_affine().inverse().transform_point3(t.transform_point(Vec3::new(MIDDLE.0, MIDDLE.1, 0.0))), says)
    }

    /// A switch nobody has moved finds a wall to hang on where a made map has none beside the door, or has one in the way: on the doorway's
    /// other side, or at the side of the way before it; and where there's none it hangs where the levels have it, in the air.
    #[test]
    fn it_finds_a_wall_it_can_be_reached_on() {
        let near = |got: (Vec3, &'static str), at: [f32; 2], says: &str| {
            assert!((got.0 - Vec3::new(at[0], MIDDLE.1, at[1])).length() < 1e-3 && got.1 == says, "{got:?}, not {at:?} {says}");
        };
        let here = Transform::IDENTITY;
        // (as in a level: a wall round the door, 0.3 m out)
        let level = walls(&[([-9.0, 0.3], [-1.7, 0.3]), ([1.7, 0.3], [9.0, 0.3]), ([-9.0, -0.3], [-1.7, -0.3]), ([1.7, -0.3], [9.0, -0.3])]);
        near(hung(&level, here, false, true), [2.55, 0.33], "on the wall beside it");
        near(hung(&level, here, true, true), [-2.55, -0.33], "on the wall beside it");
        // (a wall on its left alone, 0.25 m further from the door; one on its right that begins 0.8 m past the doorway)
        near(hung(&walls(&[([-9.0, 0.3], [-1.7, 0.3])]), here, false, true), [-2.8, 0.33], "on the wall on its other side");
        near(hung(&walls(&[([2.4, 0.3], [9.0, 0.3])]), here, false, true), [3.15, 0.33], "on the wall beside it");
        // (across the end of a passage 4 m wide, whose walls go on past the door: 1.5 m before its switch's place on the right one; on the left one
        // where the right one has a gap)
        let passage = [([-2.0, -9.0], [-2.0, 9.0]), ([2.0, -9.0], [2.0, 9.0])];
        near(hung(&walls(&passage), here, false, true), [1.97, 1.72], "on the wall at the side of the way");
        near(hung(&walls(&passage), here, true, true), [-1.97, -1.72], "on the wall at the side of the way");
        near(hung(&walls(&passage), here, false, false), [1.97, 1.72], "on the wall at the side of the way");
        let gap = [passage[0], ([2.0, -9.0], [2.0, 1.0]), ([2.0, 2.2], [2.0, 9.0])];
        near(hung(&walls(&gap), here, false, true), [-1.97, 1.72], "on the wall at the side of the way");
        // (a passage that widens to the right, 0.3 m a metre: the panel is turned with its wall, 3 cm off it)
        let widens = [([2.0, 0.0], [4.7, 9.0]), ([-2.0, 0.0], [-2.0, 9.0])];
        let (at, says) = hung(&walls(&widens), here, false, true);
        let off = (at.x - 2.0 - 0.3 * at.z) / 1.09_f32.sqrt();
        assert!((off + PROUD).abs() < 1e-3 && (at.z - 1.72).abs() < 0.1 && says == "on the wall at the side of the way", "{at:?} {says}: {off}");
        // (before it a floor 0.6 m higher, which the panel hangs over)
        let floor = |y: f32| {
            let p = |x: f32, z: f32| Vec3::new(x, y, z);
            [([p(-2.0, 1.0), p(2.0, 9.0), p(2.0, 1.0)], 0u8), ([p(-2.0, 1.0), p(-2.0, 9.0), p(2.0, 9.0)], 0)]
        };
        let (at, says) = hung(&walls(&passage).with_piece(&floor(0.6), Mat4::IDENTITY).0, here, false, true);
        assert!((at - Vec3::new(1.97, MIDDLE.1 + 0.6, 1.72)).length() < 1e-3 && says == "on the wall at the side of the way", "{at:?} {says}");
        // (whichever way the door faces)
        let turned = Transform::from_xyz(30.0, 0.0, -7.0).with_rotation(Quat::from_rotation_y(0.7));
        let of = |p: [f32; 2]| { let v = turned.transform_point(Vec3::new(p[0], 0.0, p[1])); [v.x, v.z] };
        near(hung(&walls(&passage.map(|(a, b)| (of(a), of(b)))), turned, false, true), [1.97, 1.72], "on the wall at the side of the way");
        // (in the open, and by the end of a wall; on its frame unless that is behind something)
        near(hung(&walls(&[]), here, false, true), [2.55, 0.22], "in the air");
        near(hung(&walls(&[([1.7, 0.3], [2.6, 0.3])]), here, false, true), [2.55, 0.33], "partly on a wall");
        near(hung(&walls(&[]), here, false, false), [2.55, 0.22], "on its frame");
        near(hung(&walls(&[([1.8, -1.0], [1.8, 1.0]), ([-1.8, -1.0], [-1.8, 1.0])]), here, false, false), [2.55, 0.22], "out of reach");
    }
}
