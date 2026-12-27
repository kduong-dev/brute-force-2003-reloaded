//! The map editor's invisible walls (#700, of the map creation epic #190): an upright panel put where
//! players shouldn't go, a platform's open side or a map's edge, which holds them and their vehicles, lets
//! everything else by and isn't drawn in play. Reloaded's own tooling (the game has no editor); how one
//! holds is the game's own invisible walls', the levels' blockers (src/arena/walls.rs;
//! viewer/docs/maps/blockers-and-hinters.md).
//!
//!  - **The tool**: the object tool's entry "Invisible wall", alone in its group, "barriers"
//!    (play_testtools.rs `Kind::Wall`). The wheel turns it as any object; its size is set by the tool's
//!    buttons, by `-` and `=` (shorter and longer), `,` and `.` (lower and higher), STEP m a press and
//!    BIG_STEP with Shift, and Shift + the wheel (its length); the next one has the last one's
//!    (`WallTool::next`). A click stands it on the floor under the pointer, the ground's or a placed
//!    piece's at any height, in the free camera too: an object placed there hangs where the camera's
//!    ray ends, which would leave a way under a wall, so the tool never hangs one. The selection takes
//!    one up (Page Up, a Shift-drag) for who wants that.
//!  - **A wall** (`Wall`, play_editor.rs `Thing::Wall`): its line's length and its height; its place is
//!    the middle of its foot, its line runs along its own x. Its thickness is the arena's
//!    (WALL_THICKNESS, 0.2 m), the same for every one, so there's nothing to set. In the arena it's a
//!    blocker of an object number of its own (`Arena::place_walls`, `InArena` on its root), put in and
//!    moved by its root's transform, whose scale is its size (`Wall::pose`).
//!  - **Its panel** (`WallPanel`): a see-through box in a colour no other mark of the editor has, with
//!    its edges drawn, in edit mode only, which the front end's LOAD LEVEL and TEST LEVEL open in too: play
//!    (F5, `--test`) shows nothing. The tool's copy at the pointer (`AtPointer`) is the same panel.
//!  - **What meets it** is what meets a level's blocker (#298): the characters, the squad's and the AI's,
//!    the AI's feelers, which turn a walker along it, the hummer's and the chopper's bodies. Not a shot,
//!    a sight line, the crosshair, a grenade, a ragdoll, a pickup or the camera.
//!  - **The selection** (play_editor_select.rs, #187) picks one by its panel, and with Alt held what's
//!    behind it; moves, turns, copies, pastes, deletes and undoes it as any placed piece, its collision
//!    with it; and sizes it (`Resize`, a step of the undo; its middle stays). Its ground is the floor
//!    under any part of its foot a step under it at most (`floor_under`), not its middle's alone, so one
//!    on a platform's edge stays up as it's moved over it. A duplicate goes on at its end, the two
//!    joined (`beside`).
//!  - **How many**: MAX_WALLS, apart from the placed things a map file may hold (play_editor_maps.rs
//!    MAX_PLACED): a map of 3,700 pieces has room for a few hundred walls.
//!  - **Saved** with the map (#188): a section of its own, `walls`, each by the two ends of its line, its
//!    foot's height and its own (`to_json`, `from_json`; viewer/docs/editor.md, "Invisible walls"). Two
//!    walls joined at a point have that point in the file, so they stay joined.
//!
//! Test hooks: BF_EDITOR_WALL=<s>,<length>[,<height>][;...] sets the next wall's size (m); BF_TEST_PLACE
//! places one as any object (`<s>,invisible wall,<x>,<z>[,<deg>]`); BF_EDITOR_EDIT's `size,<length>
//! [,<height>]` sizes the one selected (play_editor_select.rs). BF_TOOLS_LOG prints each one made.

use bevy::app::MainScheduleOrder;
use bevy::asset::RenderAssetUsages;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::pbr::NotShadowCaster;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bf_viewer::json::Value;

use super::*;
use super::editor::{no_number, InArena, PlacedId, Placements, Thing};
use super::editor_screen::ToolButton;
use super::editor_select::Asks;
use super::testtools::{Hook, Script, Tools, MESSAGE_TIME};

/// The object tool's entry's label, and what the messages call one. Reloaded's own.
pub(super) const LABEL: &str = "Invisible wall";
/// The object tool's group it's in, by itself (the ticket's "Barriers").
pub(super) const GROUP: &str = "barriers";
/// A wall's least and most length, and height (m), as the tool and the selection make it: the ticket's
/// (#700).
const LENGTHS: (f32, f32) = (1.0, 50.0);
const HEIGHTS: (f32, f32) = (1.0, 20.0);
/// The shortest a map file's wall may be (m): under the tool's least, as an outline of walls joined round a
/// floor has shorter ones at its corners (the first map's list, #900, has 32 from 0.56 m), and one left out
/// is a gap. Reloaded's own.
const FILE_LEAST: f32 = 0.1;
/// The size of the first wall the tool places in a session (m). Reloaded's own: 5 m is the second most
/// common height of the levels' own free-standing blockers (45 of the 195; 54 have 10 m), out of reach of
/// a jump from a crate or a rail (1.22 m up, play.rs `JUMP_SPEED`), and still a panel one sees over.
const FIRST: Wall = Wall { length: 4.0, height: 5.0 };
/// A key's, a button's or a notch's step in a wall's length and height (m), and Shift's. Reloaded's own.
const STEP: f32 = 0.5;
const BIG_STEP: f32 = 5.0;
/// The most walls a map has. Reloaded's own: over three times the few hundred the product owner's biggest
/// map needs, and a size at which the arena's faces (8 a wall) and the edit view's panels are still few
/// beside a level's.
pub(super) const MAX_WALLS: usize = 1024;
/// How far (m) a length read from a file may be from the one it was made with, over the least or the most
/// (`from_json`) or off a step (`stepped`): the file has the ends of a wall's line to the millimetre
/// (`Wall::ends`), so a wall of 50 m at an angle can read as 50.001.
const ROUNDING: f32 = 0.002;
/// How far apart (m) `floor_under` looks for a floor along a wall's foot, and into how many parts it cuts
/// the foot at most. Reloaded's own: under half the width of any platform's plank walk.
const FOOT_STEP: f32 = 0.5;
const FOOT_PARTS: usize = 40;
/// The panel's colour, a violet: the editor's other marks are yellow, white, light blue and orange. And how
/// see-through the panel is; its edges are drawn solid. The walls the pieces bring are shown in the same
/// (#1042, play_editor_piece_walls.rs). Reloaded's own.
pub(super) const COLOUR: [f32; 3] = [0.72, 0.36, 1.0];
pub(super) const PANEL_ALPHA: f32 = 0.22;
/// The keys that take a wall's length a step down and up, and its height: free in edit mode and in play.
const SHORTER: [KeyCode; 2] = [KeyCode::Minus, KeyCode::NumpadSubtract];
const LONGER: [KeyCode; 2] = [KeyCode::Equal, KeyCode::NumpadAdd];
const LOWER: KeyCode = KeyCode::Comma;
const HIGHER: KeyCode = KeyCode::Period;
/// The size's buttons, each with what it does: the object tool's after its copy's two turns
/// (`tool_button`), the selection's with a wall selected.
const SIZE_BUTTONS: [(&str, Resize); 4] = [("Length - (-)", Resize::Length(-STEP)), ("Length + (=)", Resize::Length(STEP)),
                                           ("Height - (,)", Resize::Height(-STEP)), ("Height + (.)", Resize::Height(STEP))];
/// How many of the object tool's buttons come before the size's: the copy's turn either way
/// (play_testtools.rs `copy_buttons`' first two).
const TURNS: usize = 2;
/// The tool's note's last line: the size's keys.
pub(super) const KEYS_NOTE: &str = "- = shorter, longer   , . lower, higher   Shift: 5 m";
/// The status bar's hints with the wall picked, in place of the object tool's, whose Shift and wheel is how
/// far off a hung one goes.
pub(super) const HINTS: &str = "click: place   wheel: turn   Shift+wheel: length   Esc: close";

/// An invisible wall's size (m): how long its line is and how high it stands. Its thickness is every
/// one's (WALL_THICKNESS).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Wall {
    pub(super) length: f32,
    pub(super) height: f32,
}

/// A change of a wall's size, from a key, a button, the wheel or a hook.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Resize {
    /// that much longer (shorter, under 0), onto a whole number of STEPs
    Length(f32),
    /// that much higher (lower, under 0), the same
    Height(f32),
    /// that long, and that high if it's given (BF_EDITOR_WALL's, BF_EDITOR_EDIT's `size`)
    To(f32, Option<f32>),
}

impl Resize {
    /// The size a hook's values name: the length, and the height if there's one. None if they aren't
    /// numbers.
    pub(super) fn read(args: &[String]) -> Option<Resize> {
        let num = |s: &String| s.trim().parse::<f32>().ok().filter(|x| x.is_finite());
        let length = num(args.first()?)?;
        match args.get(1).filter(|a| !a.trim().is_empty()) {
            Some(a) => Some(Resize::To(length, Some(num(a)?))),
            None => Some(Resize::To(length, None)),
        }
    }
}

/// `v` taken `by` m up or down onto a whole number of STEPs: a length between two (a wall's from a map
/// file) goes to the next one that way. One within ROUNDING of a step is on it, as a file's rounding leaves
/// it: a 4 m wall read back as 4.0008 m long goes to 3.5 at one press, not to 4 at the first.
fn stepped(v: f32, by: f32) -> f32 {
    let (to, near) = ((v + by) / STEP, ROUNDING / STEP);
    STEP * if by > 0.0 { (to + near).floor() } else { (to - near).ceil() }
}

/// Metres to the centimetre, with no zeros after: "4", "8.5", "12.37".
fn metres(v: f32) -> String {
    format!("{}", (v * 100.0).round() / 100.0)
}

impl Wall {
    /// It held to the least and most length and height, the least length `least`: the tool's, or a file's
    /// (FILE_LEAST).
    fn held(self, least: f32) -> Wall {
        Wall { length: self.length.clamp(least, LENGTHS.1), height: self.height.clamp(HEIGHTS.0, HEIGHTS.1) }
    }

    /// It resized, held to the least and most; one shorter than the tool's least (a map file's) stays as
    /// short as it is until it's made longer.
    pub(super) fn resized(self, by: Resize) -> Wall {
        match by {
            Resize::Length(d) => Wall { length: stepped(self.length, d), ..self },
            Resize::Height(d) => Wall { height: stepped(self.height, d), ..self },
            Resize::To(length, height) => Wall { length, height: height.unwrap_or(self.height) },
        }
        .held(LENGTHS.0.min(self.length))
    }

    /// Its root's transform with the middle of its foot at `at`, turned `yaw`: its size is the scale, of
    /// the unit box its panel and its collision are (`world::wall_size`).
    pub(super) fn pose(&self, at: Vec3, yaw: f32) -> Transform {
        Transform { translation: at, rotation: Quat::from_rotation_y(yaw), scale: world::wall_size(self.length, self.height) }
    }

    /// The two ends of its line (x, z) with its middle at `at`, turned `yaw`, to the millimetre: the map
    /// file's `from` and `to`. Read back (`from_json`) and worked out again they're the same, so a map
    /// saved again has the same walls: the middle and the turn an f32 holds are off by less than half a
    /// millimetre within 4 km of the map's middle.
    fn ends(&self, at: Vec3, yaw: f32) -> [Vec2; 2] {
        let (sin, cos) = f64::from(yaw).sin_cos();
        let half = f64::from(self.length) * 0.5;
        // (and never "-0")
        let mm = |v: f64| ((v * 1000.0).round() / 1000.0) as f32 + 0.0;
        [-half, half].map(|d| Vec2::new(mm(f64::from(at.x) + cos * d), mm(f64::from(at.z) - sin * d)))
    }

    /// "4 m long, 5 m high".
    pub(super) fn words(&self) -> String {
        format!("{} m long, {} m high", metres(self.length), metres(self.height))
    }
}

/// A wall's name in the selection's list, the messages and the logs: "Invisible wall 4 x 5 m", its length
/// and its height.
pub(super) fn name(w: &Wall) -> String {
    format!("{LABEL} {} x {} m", metres(w.length), metres(w.height))
}

/// How many walls the map has.
fn count(placements: &Placements) -> usize {
    placements.list.iter().filter(|p| matches!(p.thing, Thing::Wall(_))).count()
}

/// What the status bar and the console say when a wall isn't put on the map because it has MAX_WALLS
/// (`verb`: "place", "paste", "make").
fn full(verb: &str) -> String {
    format!("Can't {verb} an invisible wall: the map has {MAX_WALLS}, the most it takes")
}

/// Why a new `thing` can't be put on the map, if it's a wall and the map has MAX_WALLS already (`verb`: the
/// caller's): play_editor_select.rs `paste` asks before it numbers a copy, as of a light.
pub(super) fn refusal(thing: &Thing, placements: &Placements, verb: &str) -> Option<String> {
    (matches!(thing, Thing::Wall(_)) && count(placements) >= MAX_WALLS).then(|| full(verb))
}

/// The step in a wall's size this frame's keys ask for, if they do: `-` and `=` (the number pad's - and +)
/// its length, `,` and `.` its height, with Shift by BIG_STEP. The object tool's with the wall picked, the
/// selection's with one selected.
pub(super) fn size_keys(keys: &ButtonInput<KeyCode>) -> Option<Resize> {
    let step = if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) { BIG_STEP } else { STEP };
    if keys.any_just_pressed(SHORTER) {
        Some(Resize::Length(-step))
    } else if keys.any_just_pressed(LONGER) {
        Some(Resize::Length(step))
    } else if keys.just_pressed(LOWER) {
        Some(Resize::Height(-step))
    } else if keys.just_pressed(HIGHER) {
        Some(Resize::Height(step))
    } else {
        None
    }
}

/// The step in its length a notch of the wheel with Shift asks for (`wheel`: up more than 0).
pub(super) fn size_wheel(wheel: f32) -> Resize {
    Resize::Length(STEP * wheel.signum())
}

/// The size's buttons (SIZE_BUTTONS), for the object tool's panel and the selection's.
pub(super) fn size_buttons() -> impl Iterator<Item = ToolButton> {
    SIZE_BUTTONS.iter().map(|b| ToolButton { text: b.0.into(), on: false })
}

/// What the size's button `k` does (from 0, as `size_buttons` has them).
pub(super) fn size_button(k: usize) -> Option<Resize> {
    SIZE_BUTTONS.get(k).map(|b| b.1)
}

/// What the object tool's button `k` does to the next wall's size, with the wall picked: its buttons are
/// the copy's two turns (None: play_testtools.rs `copy_button`), then the size's.
pub(super) fn tool_button(k: usize) -> Option<Resize> {
    k.checked_sub(TURNS).and_then(size_button)
}

/// The object tool's buttons with the wall picked, from the copy's (`copy`: play_testtools.rs
/// `copy_buttons`, its turns kept; nearer and further are for what hangs in the air): see `tool_button`.
pub(super) fn tool_buttons(copy: Vec<ToolButton>) -> Vec<ToolButton> {
    copy.into_iter().take(TURNS).chain(size_buttons()).collect()
}

/// The floor a wall stands on with the middle of its foot at `at` (`at.y` its foot's height), turned
/// `yaw`: the one under its middle, as any placed thing's, where that's a step (STEP_UP) under its foot at
/// most; else the highest that near under the rest of its foot, looked for every FOOT_STEP m of its line
/// and at both of its faces. So a wall on a platform's edge, or an end of it past the corner, stands on the
/// platform and not on the ground far under its middle. `own`: its arena numbers, whose faces aren't its
/// floor. None with no floor that near under it: it hangs, or it's moved off what it stood on.
pub(super) fn floor_under(w: &Wall, yaw: f32, at: Vec3, own: &[u32]) -> Option<f32> {
    let arena = world::arena()?;
    let near = |x: f32, z: f32| {
        arena.floor_below_except(x, z, at.y + STEP_UP, world::Body::Thing, own).map(|f| f.0).filter(|y| *y >= at.y - STEP_UP)
    };
    near(at.x, at.z).or_else(|| foot(w, yaw, at).filter_map(|p| near(p.x, p.z)).reduce(f32::max))
}

/// The points of a wall's foot `floor_under` looks under: along its line from end to end, on the line and
/// at both of its faces.
fn foot(w: &Wall, yaw: f32, at: Vec3) -> impl Iterator<Item = Vec3> {
    let (size, turn) = (world::wall_size(w.length, w.height), Quat::from_rotation_y(yaw));
    let parts = ((size.x / FOOT_STEP).ceil() as usize).clamp(1, FOOT_PARTS);
    (0..=parts).flat_map(move |k| {
        let x = size.x * (k as f32 / parts as f32 - 0.5);
        [0.0, -0.5, 0.5].map(|side| at + turn * Vec3::new(x, 0.0, size.z * side))
    })
}

/// Where a duplicate's middle goes from its original's: its line's length on along it, so the two share an
/// end point and leave no gap between them, at the end nearer `right` (the camera's). A metre to the right,
/// as another duplicate goes, would leave the two one inside the other.
pub(super) fn beside(w: &Wall, yaw: f32, right: Vec3) -> Vec3 {
    let along = Quat::from_rotation_y(yaw) * Vec3::X * w.length;
    if along.dot(right) < 0.0 { -along } else { along }
}

/// Why a file's wall isn't one a map has, if it isn't (play_editor_maps.rs skips it and keeps it): its
/// length under FILE_LEAST or over the most, or its height past the least or the most (within ROUNDING).
fn check(w: &Wall) -> Result<(), String> {
    let within = |v: f32, (least, most): (f32, f32)| (least - ROUNDING..=most + ROUNDING).contains(&v);
    if !within(w.length, (FILE_LEAST, LENGTHS.1)) {
        return Err(format!("its ends are {} m apart, not {FILE_LEAST} to {}", metres(w.length), LENGTHS.1));
    }
    if !within(w.height, HEIGHTS) {
        return Err(format!("its height {} isn't {} to {} m", metres(w.height), HEIGHTS.0, HEIGHTS.1));
    }
    Ok(())
}

/// A wall as the map file's `walls` has it (viewer/docs/editor.md, "Invisible walls"): its number, the two
/// ends of its line (`Wall::ends`), the height of its foot and its own; `air` only where it hangs and `sunk`
/// only where it's set into the ground, so a wall that just stands has neither.
pub(super) fn to_json(id: u32, w: &Wall, at: Vec3, yaw: f32, air: bool, sunk: f32) -> Value {
    let [from, to] = w.ends(at, yaw).map(|p| Value::Array(vec![Value::f32(p.x), Value::f32(p.y)]));
    let mut m = vec![("id", Value::uint(id.into())), ("from", from), ("to", to), ("foot", Value::f32(at.y)), ("height", Value::f32(w.height))];
    if air {
        m.push(("air", Value::Bool(true)));
    }
    if sunk > 0.0 {
        m.push(("sunk", Value::f32(sunk)));
    }
    Value::object(m)
}

/// A wall read from its entry in the file (`to_json`): it, the middle of its foot and its turn, or why it
/// can't be. Its number, and whether it hangs or is set into the ground, are read as every entry's are
/// (play_editor_maps.rs `read_wall`).
pub(super) fn from_json(v: &Value) -> Result<(Wall, Vec3, f32), String> {
    let member = |key: &str| v.get(key).ok_or_else(|| format!("no {key}"));
    let number = |key: &str| member(key)?.as_f32().ok_or_else(|| format!("its {key} isn't a number"));
    let point = |key: &str| -> Result<[f64; 2], String> {
        let two: Option<Vec<f32>> = member(key)?.items().filter(|a| a.len() == 2).and_then(|a| a.iter().map(Value::as_f32).collect());
        two.map(|p| [p[0].into(), p[1].into()]).ok_or_else(|| format!("its {key} isn't two numbers"))
    };
    let (from, to) = (point("from")?, point("to")?);
    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
    let wall = Wall { length: dx.hypot(dz) as f32, height: number("height")? };
    let at = Vec3::new(((from[0] + to[0]) * 0.5) as f32, number("foot")?, ((from[1] + to[1]) * 0.5) as f32);
    check(&wall)?;
    // (its own x along the line from `from` to `to`: a turn of a about the vertical takes x to cos a, -sin a;
    // from 0, as a -0 would turn a line due west by -180 degrees, not 180)
    Ok((wall.held(FILE_LEAST), at, (0.0 - dz).atan2(dx) as f32))
}

/// The object tool's walls (play_testtools.rs `object_tool`, in `Update`) and what this module makes them
/// with: those to make this frame (the middle of each one's foot, and its turn), of the size `next`, the
/// session's; where the see-through copy goes while the wall is picked (None: no copy); and the panels'
/// looks, once made.
#[derive(Resource)]
pub(super) struct WallTool {
    pub(super) put: Vec<(Vec3, f32)>,
    pub(super) next: Wall,
    pub(super) pointer: Option<(Vec3, f32)>,
    looks: Option<Looks>,
}

impl Default for WallTool {
    /// Nothing to make, the next one FIRST's size.
    fn default() -> Self {
        WallTool { put: vec![], next: FIRST, pointer: None, looks: None }
    }
}

/// The panels' meshes, a box of 1 m each way standing on its origin (what a wall's root scales, as it does
/// the collision's: src/arena/walls.rs `sides`) and that box's twelve edges, and their materials: one of
/// each for every wall, so a few hundred of them are drawn together.
#[derive(Clone)]
struct Looks {
    panel: Handle<Mesh>,
    edges: Handle<Mesh>,
    glass: Handle<StandardMaterial>,
    line: Handle<StandardMaterial>,
}

impl Looks {
    /// The meshes and materials made.
    fn make(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Looks {
        let [r, g, b] = COLOUR;
        let unlit = |a: f32, alpha_mode: AlphaMode| StandardMaterial { base_color: Color::srgba(r, g, b, a), unlit: true, alpha_mode, ..default() };
        Looks {
            panel: meshes.add(Mesh::from(Cuboid::new(1.0, 1.0, 1.0)).translated_by(Vec3::Y * 0.5)),
            edges: meshes.add(edges()),
            glass: materials.add(unlit(PANEL_ALPHA, AlphaMode::Blend)),
            line: materials.add(unlit(1.0, AlphaMode::Opaque)),
        }
    }
}

/// The twelve edges of the panel's box as lines. (Its normals are only for the material's shader, which
/// takes a mesh with them; the lines are unlit.)
fn edges() -> Mesh {
    let corner = |k: u16| [if k & 1 == 0 { -0.5 } else { 0.5 }, if k & 2 == 0 { 0.0 } else { 1.0 }, if k & 4 == 0 { -0.5 } else { 0.5 }];
    // (each corner to those that differ from it along one axis, once)
    let lines: Vec<u16> = (0..8u16).flat_map(|k| [1, 2, 4].into_iter().filter(move |bit| k & bit == 0).flat_map(move |bit| [k, k | bit])).collect();
    Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, (0..8).map(corner).collect::<Vec<[f32; 3]>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 8])
        .with_inserted_indices(Indices::U16(lines))
}

/// A wall's panel, a child of its root (its edges are the panel's child): shown in edit mode alone.
#[derive(Component)]
struct WallPanel;

/// The tool's copy at the pointer: a panel of the next wall's size, on a root of its own.
#[derive(Component)]
struct AtPointer;

/// The panel and its edges put on `root` (`looks`), shown or not: its own entity.
fn spawn_panel(commands: &mut Commands, looks: &Looks, root: Entity, shown: Visibility) -> Entity {
    let panel = commands.spawn((Name::new("invisible wall panel"), Mesh3d(looks.panel.clone()), MeshMaterial3d(looks.glass.clone()), NotShadowCaster,
                                shown, ChildOf(root))).id();
    commands.spawn((Name::new("invisible wall edges"), Mesh3d(looks.edges.clone()), MeshMaterial3d(looks.line.clone()), NotShadowCaster, ChildOf(panel)));
    panel
}

/// The walls' schedule: after the staying effects' (`StaysUpdate`, after the lights', the map files', the
/// ground's and the selection's) and before `PostUpdate`, outside `Update` for the same reason as theirs (a
/// system added there moves the order of unrelated ones: play_editor_select.rs `SelectUpdate`). The object
/// tool's walls are this frame's, and the selection's asks (an undo, a redo, a paste) and a map file's are
/// made in the frame they're asked.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct WallsUpdate;

/// The walls' systems, in `WallsUpdate` each frame of a test session: those asked for made, then the panels
/// shown or hidden and the tool's copy at the pointer. Added after play_editor_effects.rs's (its schedule is
/// put after that one's).
pub fn plugin(app: &mut App) {
    app.init_schedule(WallsUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(super::editor_effects::StaysUpdate, WallsUpdate);
    app.init_resource::<WallTool>()
        .add_systems(WallsUpdate, (make.run_if(super::testtools::active), show.run_if(super::testtools::active)).chain());
}

/// Makes the walls asked for (see the module's notes): the object tool's (`WallTool::put`, each of the next
/// one's size and under a new number from `Placements::reserve`) and the selection's and a map file's
/// (`Asks::remake`, each under its own); BF_EDITOR_WALL's size first. Each is its root with its panel, its
/// collision in the arena, all of a frame's put in at once (`Arena::place_walls` copies the arena once), and
/// its listing. Past MAX_WALLS, or with no number left, one isn't made, saying so: on the status bar, or, an
/// asked one, on the console and to the map file's load (`Asks::unmade`), which keeps it in the file.
#[allow(clippy::too_many_arguments)]
fn make(mut commands: Commands, mut tool: ResMut<WallTool>, script: Res<Script>, mut asks: ResMut<Asks>, mut placements: ResMut<Placements>,
        mut status: ResMut<UsePanel>, tools: Res<Tools>, player: Res<Player>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    for hook in &script.now {
        let Hook::EditorWall(args) = hook else { continue };
        match Resize::read(args) {
            Some(to) => tool.next = tool.next.resized(to),
            None => println!("test tools: BF_EDITOR_WALL: {args:?}? (<s>,<length>[,<height>])"),
        }
    }
    let next = tool.next;
    // (what to make: its size, the middle of its foot, its turn, whether it hangs, and its number if it has one)
    let mut wanted: Vec<(Wall, Vec3, f32, bool, Option<u32>)> = std::mem::take(&mut tool.put).into_iter().map(|(at, yaw)| (next, at, yaw, false, None)).collect();
    for r in asks.take(|t| matches!(t, Thing::Wall(_))) {
        if let Thing::Wall(w) = r.thing {
            wanted.push((w, r.at, r.yaw, r.air, Some(r.id)));
        }
    }
    if wanted.is_empty() {
        return;
    }
    let mut left = MAX_WALLS.saturating_sub(count(&placements));
    let mut made = vec![];
    for (wall, at, yaw, air, id) in wanted {
        // (a new one takes the next number, an asked one keeps its own)
        let number = if left == 0 { Err(full(if id.is_some() { "make" } else { "place" })) } else { id.or_else(|| placements.reserve()).ok_or_else(|| no_number("place", LABEL)) };
        match (number, id) {
            (Ok(number), _) => {
                left -= 1;
                made.push((number, wall, at, yaw, air, id.is_none()));
            }
            // (said on the console too, as of a light: an undo's or a redo's would go without a word)
            (Err(why), Some(id)) => {
                println!("walls: wall {id} not made: {why}");
                asks.unmade.push((id, why));
            }
            (Err(why), None) => {
                println!("walls: {why}");
                status.message = Some((why, MESSAGE_TIME));
            }
        }
    }
    let poses: Vec<Transform> = made.iter().map(|m| m.1.pose(m.2, m.3)).collect();
    let rests: Vec<Mat4> = poses.iter().map(Transform::compute_matrix).collect();
    let began = std::time::Instant::now();
    let objects = world::Arena::place_walls(&rests, GROUND);
    let took = began.elapsed().as_secs_f32() * 1000.0;
    let looks = tool.looks.get_or_insert_with(|| Looks::make(&mut meshes, &mut materials)).clone();
    let shown = if tools.edit { Visibility::Inherited } else { Visibility::Hidden };
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    for ((((number, wall, at, yaw, air, new), pose), rest), object) in made.into_iter().zip(poses).zip(rests).zip(&objects) {
        let root = commands.spawn((Name::new(name(&wall)), pose, Visibility::default(), PlacedId(number), InArena { object: *object, rest })).id();
        let panel = spawn_panel(&mut commands, &looks, root, shown);
        commands.entity(panel).insert(WallPanel);
        placements.add_as(number, Thing::Wall(wall), at, yaw, air, Some(root));
        // (the selection says what its undo or paste did: play_editor_select.rs)
        if new {
            status.message = Some((format!("Placed {}", name(&wall)), MESSAGE_TIME));
        }
        if log {
            println!("t {:.2}: walls: made {number}, {}, at {at:.2}{} turned {:.0} deg (object {object})", player.sim_time, wall.words(),
                     if air { " (hangs)" } else { "" }, yaw.to_degrees());
        }
    }
    if log && !objects.is_empty() {
        println!("walls: {} put into the arena in {took:.1} ms", objects.len());
    }
}

/// The walls' panels shown in edit mode and hidden in play, where that changed; and the tool's copy at the
/// pointer (`AtPointer`): there while the wall is picked and the pointer is over a floor (in play too, with the
/// tool's menu open), of the next wall's size, gone otherwise.
#[allow(clippy::too_many_arguments)]
fn show(mut commands: Commands, tools: Res<Tools>, mut tool: ResMut<WallTool>, mut panels: Query<&mut Visibility, With<WallPanel>>,
        mut copies: Query<(Entity, &mut Transform), With<AtPointer>>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let want = if tools.edit { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut panels {
        if *v != want {
            *v = want;
        }
    }
    let pose = tool.pointer.map(|(at, yaw)| tool.next.pose(at, yaw));
    match (pose, copies.single_mut()) {
        (Some(pose), Ok((_, mut t))) => *t = pose,
        (Some(pose), Err(_)) => {
            let looks = tool.looks.get_or_insert_with(|| Looks::make(&mut meshes, &mut materials)).clone();
            let root = commands.spawn((Name::new("the next invisible wall"), AtPointer, pose, Visibility::default())).id();
            spawn_panel(&mut commands, &looks, root, Visibility::Inherited);
        }
        (None, _) => {
            for (e, _) in &copies {
                commands.entity(e).despawn();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wall `length` m long and 5 m high.
    fn wall(length: f32) -> Wall {
        Wall { length, height: 5.0 }
    }

    /// Whether two walls' places are the same to a millimetre and their turns to a ten-thousandth.
    fn alike(a: (Wall, Vec3, f32), b: (Wall, Vec3, f32)) -> bool {
        (a.0.length - b.0.length).abs() < 2e-3 && a.0.height == b.0.height && a.1.distance(b.1) < 1e-3 && wrap_angle(a.2 - b.2).abs() < 1e-3
    }

    /// The size steps by STEP or BIG_STEP on whole steps, one between two to the next that way, and is held
    /// to the ticket's 1-50 m and 1-20 m; a hook's sets it, held the same.
    #[test]
    fn the_size_steps_and_is_held() {
        let w = FIRST;
        assert_eq!(w.resized(Resize::Length(STEP)), Wall { length: 4.5, height: 5.0 });
        assert_eq!(w.resized(Resize::Length(-STEP)), Wall { length: 3.5, height: 5.0 });
        assert_eq!(w.resized(Resize::Length(BIG_STEP)), Wall { length: 9.0, height: 5.0 });
        assert_eq!(w.resized(Resize::Height(STEP)), Wall { length: 4.0, height: 5.5 });
        assert_eq!((wall(3.87).resized(Resize::Length(STEP)).length, wall(3.87).resized(Resize::Length(-STEP)).length), (4.0, 3.5));
        // (one read from a file, a hair off a step, goes a whole step)
        assert_eq!((wall(3.9999).resized(Resize::Length(STEP)).length, wall(4.0001).resized(Resize::Length(-STEP)).length), (4.5, 3.5));
        assert_eq!((wall(1.0).resized(Resize::Length(-STEP)).length, wall(48.0).resized(Resize::Length(BIG_STEP)).length), (1.0, 50.0));
        assert_eq!(w.resized(Resize::Height(-BIG_STEP)).height, 1.0);
        assert_eq!(Wall { height: 19.0, ..w }.resized(Resize::Height(BIG_STEP)).height, 20.0);
        // (a file's shorter one is made no longer by a step shorter or higher, and goes to the next step up)
        let short = wall(0.56);
        assert_eq!((short.resized(Resize::Length(-STEP)), short.resized(Resize::Height(STEP)).length), (short, 0.56));
        assert_eq!((short.resized(Resize::Length(STEP)).length, short.resized(Resize::Length(BIG_STEP)).length), (1.0, 5.5));
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(Resize::read(&args(&["12.5", "3"])), Some(Resize::To(12.5, Some(3.0))));
        assert_eq!(Resize::read(&args(&["12.5"])), Some(Resize::To(12.5, None)));
        assert_eq!(w.resized(Resize::To(12.5, None)), Wall { length: 12.5, height: 5.0 });
        assert_eq!(w.resized(Resize::To(120.0, Some(0.2))), Wall { length: 50.0, height: 1.0 });
        for bad in [vec![], vec!["long"], vec!["4", "high"], vec!["inf"]] {
            assert_eq!(Resize::read(&args(&bad)), None, "{bad:?}");
        }
        assert_eq!((w.words().as_str(), name(&wall(8.514_693)).as_str()), ("4 m long, 5 m high", "Invisible wall 8.51 x 5 m"));
    }

    /// The keys and the buttons name the same steps, one each, with Shift the big one; the tool's first two
    /// buttons stay the copy's turns.
    #[test]
    fn the_keys_and_the_buttons() {
        let pressed = |held: &[KeyCode], k: KeyCode| {
            let mut keys = ButtonInput::<KeyCode>::default();
            held.iter().for_each(|&h| keys.press(h));
            keys.clear();
            keys.press(k);
            size_keys(&keys)
        };
        let by_key = [KeyCode::Minus, KeyCode::Equal, KeyCode::Comma, KeyCode::Period].map(|k| pressed(&[], k));
        assert_eq!(by_key, std::array::from_fn(size_button));
        assert_eq!(pressed(&[KeyCode::ShiftLeft], KeyCode::Equal), Some(Resize::Length(BIG_STEP)));
        assert_eq!(pressed(&[KeyCode::ShiftRight], KeyCode::Comma), Some(Resize::Height(-BIG_STEP)));
        assert_eq!((pressed(&[], KeyCode::NumpadAdd), pressed(&[], KeyCode::KeyR)), (Some(Resize::Length(STEP)), None));
        assert_eq!((size_wheel(2.0), size_wheel(-1.0)), (Resize::Length(STEP), Resize::Length(-STEP)));
        let buttons = tool_buttons(super::super::testtools::copy_buttons());
        assert_eq!(buttons.len(), TURNS + SIZE_BUTTONS.len());
        assert!(buttons[0].text.starts_with("Turn -") && buttons[1].text.starts_with("Turn +") && buttons[2].text.starts_with("Length -"));
        assert_eq!((tool_button(0), tool_button(1), tool_button(2), tool_button(5), tool_button(6)),
                   (None, None, Some(Resize::Length(-STEP)), Some(Resize::Height(STEP)), None));
        // (each note's a line of the panel)
        for line in [KEYS_NOTE.to_string(), format!("turned -180 deg, {}", Wall { length: 49.55, height: 19.55 }.words()), name(&Wall { length: 49.55, height: 19.55 })] {
            assert_eq!(super::super::editor_screen::note_line(&line), line);
        }
    }

    /// The docs' two walls (viewer/docs/editor.md, "Invisible walls") read as the platform's side and end
    /// they say, joined at their corner, and are written back as they were.
    #[test]
    fn the_docs_walls_read() {
        let text = r#"[{ "id": 5, "from": [-46, 28], "to": [-40, 28], "foot": 29.2, "height": 5 },
                       { "id": 6, "from": [-40, 28], "to": [-40, 36.5], "foot": 29.2, "height": 5 }]"#;
        let list = bf_viewer::json::parse(text).unwrap();
        let read: Vec<_> = list.items().unwrap().iter().map(|v| from_json(v).unwrap()).collect();
        assert_eq!((read[0].0, read[0].1, read[0].2), (wall(6.0), Vec3::new(-43.0, 29.2, 28.0), 0.0));
        assert_eq!((read[1].0, read[1].1), (wall(8.5), Vec3::new(-40.0, 29.2, 32.25)));
        assert_eq!(read[0].0.ends(read[0].1, read[0].2)[1], read[1].0.ends(read[1].1, read[1].2)[0]);
        for (k, v) in list.items().unwrap().iter().enumerate() {
            assert_eq!(&to_json(5 + k as u32, &read[k].0, read[k].1, read[k].2, false, 0.0), v);
        }
        // (the panel and the collision by its pose: the corners of its foot where the file has its ends,
        // half its thickness past them)
        let corner = read[1].0.pose(read[1].1, read[1].2).transform_point(Vec3::new(0.5, 0.0, 0.0));
        assert!(corner.distance(Vec3::new(-40.0, 29.2, 36.5 + world::WALL_THICKNESS * 0.5)) < 1e-4, "{corner}");
    }

    /// A wall saved, read and saved again is the same text, whatever its place within 4 km, its turn and its
    /// length, and the wall read is the one saved to the millimetre: walls joined at a point stay so.
    #[test]
    fn a_saved_wall_reads_back() {
        let mut seed = 7u32;
        let mut random = |lo: f32, hi: f32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            lo + (hi - lo) * (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        for n in 0..4000 {
            let reach = [40.0, 400.0, 4000.0][n % 3];
            let w = Wall { length: random([1.0, 2.0][n % 2], 50.0), height: (random(2.0, 40.0)).round() * 0.5 };
            let (at, yaw) = (Vec3::new(random(-reach, reach), random(-60.0, 60.0), random(-reach, reach)), random(-3.2, 3.2));
            let (air, sunk) = (n % 5 == 0, if n % 5 == 1 { 0.25 } else { 0.0 });
            let first = to_json(9, &w, at, yaw, air, sunk);
            let read = from_json(&first).unwrap();
            assert!(alike(read, (w, at, yaw)), "{n}: {read:?} of {w:?} at {at} turned {yaw}");
            assert_eq!(to_json(9, &read.0, read.1, read.2, air, sunk), first, "{n}");
        }
        // (one a whole number of steps long is still on its step, though it reads a hair off it: a press takes it
        // to the next, either way)
        let mut off = 0;
        for n in 0..4000 {
            let w = wall(1.5 + STEP * (n % 97) as f32);
            let reach = [40.0, 400.0, 4000.0][n % 3];
            let read = from_json(&to_json(1, &w, Vec3::new(random(-reach, reach), 0.0, random(-reach, reach)), random(-3.2, 3.2), false, 0.0)).unwrap().0;
            off += usize::from((read.length - w.length).abs() > 5e-4);
            for by in [STEP, -STEP] {
                assert_eq!(read.resized(Resize::Length(by)).length, w.length + by, "{n}: read as {}", read.length);
            }
        }
        assert!(off > 500, "{off}");
        // (the longest at an angle, whose ends round apart, is still one)
        for k in 0..360 {
            let w = Wall { length: 50.0, height: 20.0 };
            let v = to_json(1, &w, Vec3::new(3.333, 0.0, -7.777), (k as f32).to_radians(), false, 0.0);
            assert!((from_json(&v).unwrap().0.length - 50.0).abs() < 2e-3, "{k}");
        }
        assert_eq!(bf_viewer::json::write(&to_json(1, &wall(4.0), Vec3::ZERO, 0.0, false, 0.0)).replace(['\n', ' '], ""),
                   r#"{"id":1,"from":[-2,0],"to":[2,0],"foot":0,"height":5}"#);
    }

    /// What isn't a wall is refused, saying why: a missing or mistyped member, ends too near or too far
    /// apart, a height over the most.
    #[test]
    fn a_wrong_wall_is_refused() {
        let read = |s: &str| from_json(&bf_viewer::json::parse(s).unwrap()).unwrap_err();
        assert_eq!(read(r#"{"to": [0, 0], "foot": 0, "height": 5}"#), "no from");
        assert_eq!(read(r#"{"from": [0, 0, 0], "to": [4, 0], "foot": 0, "height": 5}"#), "its from isn't two numbers");
        assert_eq!(read(r#"{"from": [0, 0], "to": [4, 0], "height": 5}"#), "no foot");
        assert_eq!(read(r#"{"from": [0, 0], "to": [4, 0], "foot": "low", "height": 5}"#), "its foot isn't a number");
        assert_eq!(read(r#"{"from": [0, 0], "to": [0.05, 0], "foot": 0, "height": 5}"#), "its ends are 0.05 m apart, not 0.1 to 50");
        assert_eq!(read(r#"{"from": [2, 3], "to": [2, 3], "foot": 0, "height": 5}"#), "its ends are 0 m apart, not 0.1 to 50");
        assert_eq!(read(r#"{"from": [0, 0], "to": [30, 40.01], "foot": 0, "height": 5}"#), "its ends are 50.01 m apart, not 0.1 to 50");
        assert_eq!(read(r#"{"from": [0, 0], "to": [4, 0], "foot": 0, "height": 21}"#), "its height 21 isn't 1 to 20 m");
        assert_eq!(read("7"), "no from");
    }

    /// Past MAX_WALLS a wall is refused, by the tool's words and by a paste's, and nothing else is.
    #[test]
    fn a_map_takes_so_many() {
        let mut placements = Placements::default();
        for id in 1..=MAX_WALLS as u32 {
            assert_eq!(refusal(&Thing::Wall(FIRST), &placements, "paste"), None);
            placements.add_as(id, Thing::Wall(FIRST), Vec3::ZERO, 0.0, false, None);
        }
        assert_eq!(refusal(&Thing::Wall(FIRST), &placements, "paste"), Some("Can't paste an invisible wall: the map has 1024, the most it takes".into()));
        let light = Thing::Light(super::super::editor_lights::Lamp { colour: [1.0; 3], intensity: 1.0, range: 9.0 });
        assert_eq!(refusal(&light, &placements, "paste"), None);
    }

    /// A duplicate is joined to its original at the end nearer the camera's right, whichever way the wall
    /// was drawn.
    #[test]
    fn a_duplicate_goes_on_at_its_end() {
        let w = wall(6.0);
        for (yaw, right) in [(0.3, Vec3::X), (0.3 + std::f32::consts::PI, Vec3::X), (-1.2, Vec3::NEG_Z), (2.0, Vec3::new(0.6, 0.0, 0.8))] {
            let by = beside(&w, yaw, right);
            assert!((by.length() - 6.0).abs() < 1e-4 && by.dot(right) > 0.0);
            let (a, b) = (w.ends(Vec3::ZERO, yaw), w.ends(by, yaw));
            assert!(a.iter().any(|p| b.iter().any(|q| p.distance(*q) < 2e-3)), "{a:?} {b:?}");
        }
    }

    /// The points looked under are the foot's: from end to end of the box, on the line and at both faces, no
    /// more than FOOT_STEP apart on a wall of up to 20 m.
    #[test]
    fn the_foot_is_looked_under() {
        let w = wall(4.0);
        let at = Vec3::new(10.0, 46.0, -3.0);
        let points: Vec<Vec3> = foot(&w, std::f32::consts::FRAC_PI_2, at).collect();
        assert!(points.iter().all(|p| p.y == 46.0 && (p.x - 10.0).abs() < 0.1001 && (p.z + 3.0).abs() < 2.1001));
        let along: Vec<f32> = points.iter().filter(|p| (p.x - 10.0).abs() < 1e-3).map(|p| p.z).collect();
        assert!((along[0] - along[along.len() - 1]).abs() > 4.199 && along.windows(2).all(|p| (p[0] - p[1]).abs() <= FOOT_STEP));
        assert_eq!(foot(&wall(50.0), 0.0, at).count(), 3 * (FOOT_PARTS + 1));
    }

    /// The edges' mesh is a box's twelve, the panel's box: a unit one standing on its origin.
    #[test]
    fn the_panel_is_a_unit_box() {
        let mesh = edges();
        let Some(Indices::U16(i)) = mesh.indices() else { panic!("indexed") };
        assert_eq!(i.len(), 24);
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        for l in i.chunks(2) {
            assert!((Vec3::from(at[l[0] as usize]).distance(Vec3::from(at[l[1] as usize])) - 1.0).abs() < 1e-6);
        }
        let (mut meshes, mut materials) = (Assets::<Mesh>::default(), Assets::<StandardMaterial>::default());
        let looks = Looks::make(&mut meshes, &mut materials);
        let panel = meshes.get(&looks.panel).unwrap().attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().to_vec();
        for (k, (lo, hi)) in [(-0.5, 0.5), (0.0, 1.0), (-0.5, 0.5)].into_iter().enumerate() {
            let all = || panel.iter().chain(at).map(|p| p[k]);
            assert_eq!((all().fold(f32::MAX, f32::min), all().fold(f32::MIN, f32::max)), (lo, hi));
        }
    }
}
