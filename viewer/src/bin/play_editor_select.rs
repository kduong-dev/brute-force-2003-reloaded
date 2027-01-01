//! The map editor's selection (#187, part 3 of the editor UX epic #519): select what's on the map
//! with the mouse, move it on the ground or in the air, turn it, copy and delete it, and undo and
//! redo it. Demo tooling, not the game (which has no editor): the keys, the look and the steps are
//! the demo's.
//!
//!  - **The tool** (`KEY`, V; play_editor.rs `TOOLS`, last on the toolbar; edit mode's only): with it
//!    open, or with no tool open, the thing under the mouse pointer is outlined (HOVER_LINE) and a
//!    click selects it (PICKED_LINE, with a ring on the ground under it; with no tool open the click
//!    opens the tool); a click on nothing lets it go, and so does closing the tool (Esc, V, its
//!    toolbar entry, another tool). What it picks (`pick`): what the tools placed (`Placements`:
//!    objects, scenery, NPCs, the turrets of #538 and #614; a root marked `PlacedId`, an NPC by its
//!    body) and the level's own objects (level_scene.rs `LevelObject` roots), by the drawn faces the
//!    pointer's ray meets first (play_editor_ray.rs `MeshRays`, Reloaded's own in place of
//!    bevy_picking's `MeshRayCast`, #839; not the collision), short of the terrain (`terrain_hit`). A
//!    stand under a turret, placed or the level's, picks its turret (`key_of`, `Things::pair`, #623).
//!    Only with a pointer
//!    (the cursor in the window, BF_TEST_POINTER, BF_EDITOR_DRAG): with none (BF_BACKGROUND) nothing
//!    is outlined at the crosshair.
//!  - **Moving** (`edit`, `dragged`): a drag (the left button held on it, past DRAG_START px) moves it
//!    with the pointer across the level plane through where it was grabbed; with Shift held as it
//!    starts, up and down. The arrows move it a step across the ground (left, right, away from the
//!    camera and back, along the world axis nearest the view's), Page Up / Page Down a step up and
//!    down, End onto the floor under it. A step is the grid's size, or NUDGE (Shift: NUDGE_FAST times
//!    it). One on the ground keeps its height over the ground as it moves across, the ground the floor
//!    under it a step up at most from its lowest point (`ground_of`: an NPC's a character's floor; a
//!    level object's never its own top, its lowest point its drawn box's foot, `Things::foot`), so it
//!    follows a slope up and goes down off a ledge, and End stands it on that floor; one in the air
//!    keeps its height. A loose object (a pickup, a gun, a grenade) lies down where it's let go on the
//!    ground and falls from where it's let go in the air (play_pickups.rs `PutDown`), as the object
//!    tool puts one (#116).
//!  - **Under the ground** (#769, the product owner's ask: a half-buried rock, a crate set into the
//!    floor): a placed piece of scenery, breakable, turret, stand or effect that stays (`Things::sinks`;
//!    not a hummer, whose drive's wheel rays would start inside the floor) taken down with Alt held (Page Down, Shift + the wheel, a Shift-drag, which reads
//!    Alt each frame) doesn't stop at the ground: it goes on by the same steps and grid, its lowest point
//!    under the floor under it, which stays its ground. Its listing keeps how deep (`Placement::sunk`,
//!    `Lie`), and its ground is looked for from where it would stand on it (`Things::base`), so its notes
//!    say "-0.40 m up", moved across it keeps its depth under the ground where it goes, End stands it
//!    on the floor it's set into, Page Down without Alt takes it no further down (nor up onto the
//!    ground) and Page Up brings it up by the step. A copy is set as deep where it's put, an undo or a
//!    redo puts the depth back, a map file saves it (play_editor_maps.rs `sunk`), and the map editor's
//!    ground sculpted under it takes it along, its depth kept (`reseat`). An NPC, a loose object, a
//!    light and a hummer keep to the ground with Alt as without, and a level's object has no stop to
//!    pass. Alt lifts the stop only going down: up, a piece under a low walkway stops on it as before.
//!  - **The level's own objects** (`Things::move_level`) move with their collision, their blocker and
//!    the faces shots meet (#553: `Arena::movable` at the level's placement, `Arena::move_object`),
//!    a breakable one's record too (play_scenery.rs `Scenery::moved`; its decals follow its model,
//!    play_fx.rs), as play_moving.rs `move_placed` moves one; a liquid's volume with it (#625: the
//!    arena's liquid queries read a moving liquid's copy, `Arena::liquid_tris`), so it's waded where it
//!    is. Not one that has broken (it stays where it broke). What the
//!    level keeps for it elsewhere goes with it (#624, play_editor_follow.rs `Follow`): a door's leaves
//!    (under its root; their faces are its collision's, opened where it is) and its own triggers (the
//!    plates in its doorway, its opening and closing sounds), the sounds that play at it, a console's
//!    or a wall panel's use point (play_usables.rs `Usables::level_moved`), and the lamps and effects
//!    hung on it. A deleted one is put PARK_DEPTH m under where it was, its collision and all of that
//!    with it, and hidden (nothing takes a level's object out of the arena): its undo brings it back as
//!    it was. What stays: the triggers that open a door from elsewhere (a level's trip plates, a
//!    console, a sound another trigger plays beside it), and a shot's holes in a non-breakable one (they
//!    float there once it's moved or deleted; a breakable's go with it, play_fx.rs `OnObject`, but a
//!    deleted one's don't come back with the undo).
//!  - **Placed pieces of scenery** (#622) move, turn and delete with their collision as a level
//!    object does: the scenery tool puts a piece's triangles in the arena under an object number of
//!    their own (`Arena::place`, past the level's objects), kept on its root with where it was put
//!    (play_editor.rs `InArena`), and a move makes them movable there and moves them
//!    (`move_collision`), a drag's frames too; a deletion takes them out of the arena for good
//!    (`Arena::take_out`), and its undo has the scenery tool make the piece again. Its ground is the
//!    floor under it but its own faces (`ground_of` with its number).
//!  - **Turrets** (#623), placed (#538, #614) and the level's, move, turn and delete with their stand as
//!    one: a level's turret with the stand the level puts at its position (`Things::level_stand`: e05,
//!    e16, m03_b, m08_b), moved as the turret is from where the level has it; a placed one with the stand
//!    put under it (`StandUnder`), which shares its pose. The turrets' systems read the root's place
//!    every frame, so the aim, the muzzles, the view of a take-over and the AI's rays go with it; the
//!    collision (`InArena` on a placed root, the level's number on a level's), the scenery record
//!    (its hits, blasts and break) and a placed turret's use point (`Usables::turret_moved`) are moved
//!    with it. A placed one deleted goes as a piece does, its records gone (`Arena::set_gone`) and its
//!    usable off the list (`Usables::remove_turret`), and its undo has the object tool make it again (a
//!    new `placed:<n>` name); a level's is put away and hidden as any level object, with its stand, and
//!    is alive no more while it's away (`turret_away`: its AI, lock and take-over leave it). A level's
//!    turret is copied as the object tool's of its type (with its stand: "Human turret on its stand";
//!    m03_b's two, of a type the tool has on no stand, can't be).
//!  - **Hummers** (#662): one the object tool put down (play_placed_vehicles.rs) moves and turns as a
//!    placed turret does, its collision and blocker with it (`InArena`); the drive takes it up where it
//!    is put (play_driving.rs `drive`) and its prompt reads its place from the arena. Deleted, its usable
//!    comes off the list (`Usables::remove_vehicle`), its records are gone and its collision out, and its
//!    undo has the object tool make it again (a new `vehicle:<n>` name). A level's hummer moves and
//!    deletes as before (#554) and is copied as the object tool's hummer (its "vehicles" group), not as
//!    the scenery tool's static piece, so a paste is drivable; it's listed as "Hummer" under "level:
//!    vehicles" with the entry's thumbnail. A hummer's duplicate goes its own length further than the
//!    rest's (`Things::clearance`), so the two collisions aren't one inside the other.
//!  - **Turning**: R turns it a step to the left (counter-clockwise seen from above), Shift+R to the
//!    right, the wheel over the world a step a notch (Shift + the wheel: up and down); a step is the
//!    angle snap's, else TURN_STEP (15 degrees), about the vertical through its origin.
//!  - **Snap** (G the grid, Shift+G the angle, or the panel's buttons, each in turn through GRIDS and
//!    ANGLES): a move puts its origin on the grid across (and up and down, when it moves that way), a
//!    turn leaves it turned a whole number of steps. The session's: a level switch keeps it.
//!  - **Copy, paste, duplicate, delete**: Ctrl+C copies it (what it is, its turn, and its height
//!    above the ground if it hangs in the air); Ctrl+V puts a copy where the pointer meets the
//!    ground, Ctrl+D one DUPLICATE_OFFSET to the right of it; the copy is made by the tool of its
//!    kind as a click of that tool makes one (`Asks`), and is selected once it's there. A level's
//!    pickup, gun or breakable is copied as the object tool's of its type, where the tool has one; a
//!    level's static scenery as the scenery tool's piece of its level and type (#622,
//!    `testscenery::is_piece`; turned as it is about the vertical, its origin on the ground as the tool
//!    puts one). Delete takes it off the map.
//!  - **Undo and redo** (Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z; the panel's buttons): the last UNDO_STEPS
//!    steps (`History`). A step: a move or turn, a deletion, a placing (by a tool's click, a paste or a
//!    duplicate), an NPC taken off by the NPC tool's Delete, the map editor's ground sculpted, made or
//!    taken away (#194, play_editor_ground.rs: its tool's Ctrl+Z and Ctrl+Y are these, and an edit waits
//!    for a stroke under way to end). A placed thing deleted is made again by its
//!    tool from its listing (`Placements`: what it is, where and turned how) under the number it had, so
//!    the steps before and after find it: made anew, as a click makes one (an NPC deleted dead comes
//!    back alive, a breakable whole at its full hit points). The edits wait in turn
//!    (`Selection::queue`) while a thing asked for is being made, and a paste is selected before the
//!    next, so an undo of many steps runs through them all and an edit after a paste is the pasted
//!    thing's. The map's history (a level switch starts it empty) and edit mode's: what play does (a
//!    pickup taken, a crate broken) isn't a step, and a step whose thing play took away is passed
//!    over, saying so.
//!  - **The panel** (the editor's screen's browser, #520's look): what's on the map that can be
//!    selected, by category ("placed" for the tools', then the level's by kind), a click on a row
//!    selecting it; the selected thing's name, place, turn and height above the ground (a level
//!    object's foot's over the floor under it); the grid, the angle and the undo's depth; and the
//!    buttons (their presses and the rows' clicks kept for it past `Update`: `panel_ops`). F puts the
//!    edit camera to look at it. The arrows and Page Up / Down are the tool's here (they move the
//!    thing), not the list's.
//!  - **The weapon option** (#629, play_gun_choice.rs): with an NPC selected, the panel's "Give a
//!    weapon..." button swaps its list for the gun list (the object tool's guns by class, "the type's own"
//!    first), a click on a row gives the NPC that gun in place of the one in its hand (its clip full, in
//!    its hand at once; `Things::give`) and goes back to the things, Back goes back with no change. The
//!    NPC's listing keeps the gun (`Thing::Npc::weapon`), so a copy or an undone deletion holds it, and
//!    the change is a step (`Step::Weapon`): Ctrl+Z puts the old gun back, Ctrl+Y the new again. A give
//!    that can't go in (a dead NPC; a gun the data lacks, with no clip or whose model doesn't load; a
//!    type's own the NPC hasn't: play_gun_choice.rs `can_give`) is said on the status bar and leaves no
//!    listing and no step; one that waits for the NPC's weapon switch to end is made when it has. A squad
//!    member isn't on the map in edit mode (play_editor.rs `bench`), so the squad tool gives a slot its gun.
//!  - **Its light** (#705, play_editor_indoor.rs): a placed piece of scenery, breakable or other object
//!    is lit as its level lights it, indoors (the map's indoor pair) or outdoors (its outdoor pair): the
//!    panel's "Light" button or M steps it on (as its level, indoor, outdoor), BF_EDITOR_EDIT's `light`
//!    sets it. A step (`Step::Light`), kept in its listing (`Thing`'s `light`: a copy, an undone deletion
//!    and the map file keep it). Not a level's own object (its light is its level's: a copy of it can
//!    be switched), an NPC, a light or an effect, which have none.
//!  - **How a door opens** (#1001, #725): a placed door or gate (bf/pieces.rs `Piece::open`) stays shut,
//!    stays open, opens for whoever walks up, or opens with its green or its red switch
//!    (play_placed_doors.rs `Opens`): the panel's "Door" button or `testscenery::DOOR_KEY` (C) goes to the
//!    next of the five, BF_EDITOR_EDIT's `door` sets one. The "Leaf" button, or C with Shift, has one half of
//!    its leaves open alone, for a door that has halves. The button after it ("Shuts again" or "Stays open"), or
//!    C with Alt, has one that opens in play stay open once it has. Each a step (`Step::Door`), kept in its listing
//!    (`Thing::Scenery`'s `door`: a copy, an undone deletion and the map file keep it), which the scenery
//!    tool makes it by. Not a level's own door (the door machinery's) or anything else.
//!  - **A door's switches** (#725, play_door_switches.rs) are things of their own here (`Key::Switch`): picked,
//!    moved, turned and deleted as a placed thing is, each on the list under its door. Where one hangs is
//!    its door's listing's, in the door's own frame, so it goes with the door however that is moved,
//!    turned, copied, deleted or brought back, and a step of a switch's is its door's settings before and
//!    after (`Step::Door`). It keeps its height over the ground moved across, as a light does. It isn't
//!    copied (a copy of its door has its own), and a door whose last switch is deleted stays shut.
//!  - **What can't be edited yet** (`Things::locked`): a level object that has broken; it's selected
//!    and looked at, and an edit says why it does nothing. A dead NPC is deleted and copied (as a live
//!    one) but not moved. A placed light (#189, play_editor_lights.rs) is picked by its bulb and edited
//!    as a placed breakable hung in the air is, but moved across it keeps its height over the ground under
//!    it, as the light tool puts it its height over the ground (`Class::Light`, #189's review), that
//!    ground the floor under its middle, not a roof's top just over it (`reach`, #189's second review);
//!    a paste past the lights a map takes is refused. The ground tool's pools (#186) are its own, not the
//!    selection's.
//!
//! Test hooks (play_testtools.rs `read_hooks`, timed on the controlled character's clock; edit mode
//! only, each as its key or button does): BF_EDITOR_EDIT=<s>,<edit>[,<values>][;...] (`Op::read`):
//! `select,<placed:n|switch:n[:back]|npc:n|level:i|h_name|name|pointer|none>` (`switch`: placed door `n`'s, the
//! one before it or the one behind it, #725), `move,<dx>,<dz>[,<dy>]`,
//! `moveto,<x>,<z>[,<height above the ground>]` (under 0 a placed piece or object is set that far into the
//! ground, #769; the rest go to 0), `nudge,<left|right|away|back|up|down>[,fast][,alt]` (`alt`: Alt
//! held, under the ground, #769), `drop`,
//! `turn,<deg>` (counter-clockwise from above), `turnto,<deg>`, `copy`, `paste[,<x>,<z>]`, `duplicate`,
//! `delete`, `undo[,<n>]`, `redo[,<n>]`, `snap,<grid m|off|next>[,<angle deg|off|next>]`, `look`,
//! `weapon,<weapon|own>` (the selected NPC given that gun, a label or hash as BF_TEST_WEAPON names one,
//! or its type's own again; #629), `weapons[,off]` (the gun list opens, or closes),
//! `light[,<level|indoor|outdoor>]` (#705: the selected piece's light, or the next one),
//! `door[,<shut|open|auto|green|red>]` (#725: how the selected door opens, or the next way),
//! `leaf[,<both|left|right>]` (the half of it that does, or the next) and `stays[,<on|off>]` (whether it stays
//! open once it has opened, or the other way).
//! BF_EDITOR_DRAG=<s>,<x0>,<y0>,<x1>,<y1>[,<secs>[,shift][,alt]]: the left button pressed at (x0, y0)
//! (0..1 across and down the window, BF_TEST_POINTER's), the pointer taken to (x1, y1) over `secs` s (0.5
//! by default, eased) and let go, Shift held if `shift`, Alt held all along if `alt` (#769).
//! BF_EDITOR_WHEEL=<s>,<notches>: the wheel over the world turned that way (up more than 0) that frame,
//! a step as a frame of the mouse's wheel is, with the keys held then (BF_TEST_KEYS' `shift` and `alt` due
//! at the same time: #769). BF_TOOLS_LOG prints each edit, what it did and the history's depth.

use std::collections::{HashSet, VecDeque};

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::render::primitives::Aabb;
use bf_viewer::bf::character::H_LIQUID_OBJECT;
use bf_viewer::bf::hash::h;
use bf_viewer::bf::turret::{HUMAN_TURRET_STAND, H_TURRET_OBJECT};
use bf_viewer::door_rig::Side;
use bf_viewer::level_scene::{LevelObject, Placed};

use super::*;
use super::door_switches::{setting_of, side_word, DoorSwitch};
use super::editor::{EditorMode, InArena, Now, PlacedId, Placement, Placements, Thing};
use super::editor_indoor::LightUse;
use super::editor_screen::{ListRow, ToolButton, ToolLists};
use super::placed_doors::{read_half, DoorSet, Opens, SwitchAt};
use super::placed_turrets::StandUnder;
use super::testscenery::DOOR_KEY;
use super::vehicles::HUMMER;
use super::testtools::{crosshair, ground_point, Catalogue, FreeCam, Hook, Kind, Panel, Script, Tools, AIR_MIN_HEIGHT, HANG_MARK, MARK_RING,
                       MESSAGE_TIME, PICK_RANGE, TURN_STEP};

/// What follows a level object the selection moves, turns or deletes (#624): its triggers, its use
/// point, its lamps and its effects (`follow::Follow`).
#[path = "play_editor_follow.rs"]
mod follow;

/// What the pointer's ray meets of what's drawn (#839): Reloaded's own ray at the meshes, in place of
/// bevy_picking's `MeshRayCast` (`ray::MeshRays`).
#[path = "play_editor_ray.rs"]
mod ray;

/// The selection's key (the tool registry's, play_editor.rs `TOOLS`): V, the selection tool's in the
/// common paint and layout programs (the demo's choice). Edit mode's only: in play it is the skill's.
pub(super) const KEY: KeyCode = KeyCode::KeyV;
/// The key that steps the selected piece's light on (#705, `Op::Light`), with the tool open: M (the
/// demo's; in play it's the debug's next surface, play.rs `next_surface`, which edit mode doesn't read).
const LIGHT_KEY: KeyCode = KeyCode::KeyM;
/// The letters of the selection's Ctrl shortcuts (copy, paste, duplicate, undo, redo) and the map
/// file's save (#188, play_editor_maps.rs: Ctrl+S): while one goes with Ctrl the edit camera doesn't fly
/// down on Ctrl (play_testtools.rs `fly`); and with Ctrl held the tool registry's keys (V, Y among them)
/// open nothing in edit mode (play_editor.rs `open_tools`).
pub(super) const CHORD_KEYS: [KeyCode; 6] = [KeyCode::KeyC, KeyCode::KeyV, KeyCode::KeyD, KeyCode::KeyZ, KeyCode::KeyY, KeyCode::KeyS];
/// How many steps the undo keeps (the ticket asks for 50 at least; the demo's).
const UNDO_STEPS: usize = 100;
/// The grid's sizes (m) G steps through, 0 off (the demo's).
const GRIDS: [f32; 6] = [0.0, 0.25, 0.5, 1.0, 2.0, 4.0];
/// The turn's steps (degrees) Shift+G steps through, 0 off (the demo's).
const ANGLES: [f32; 5] = [0.0, 5.0, 15.0, 45.0, 90.0];
/// An arrow key's (and Page Up / Down's) step with the grid off (m; the demo's).
const NUDGE: f32 = 0.1;
/// Shift's factor on that step (the demo's).
const NUDGE_FAST: f32 = 10.0;
/// How far (px) the pointer goes with the left button down on a thing before it's a drag, not a
/// click (the demo's).
const DRAG_START: f32 = 4.0;
/// A duplicate goes this far (m) to the right of the original as the camera sees it, or a grid step
/// if that's more (the demo's: in place it would hide in the original).
const DUPLICATE_OFFSET: f32 = 1.0;
/// The outline of what's under the pointer (the demo's: a faint white).
const HOVER_LINE: Color = Color::srgba(1.0, 1.0, 1.0, 0.55);
/// The outline of what's selected, and its ring on the ground: the tools' mark of a thing that
/// hangs where it's put (play_testtools.rs HANG_MARK, a yellow).
const PICKED_LINE: Color = HANG_MARK;
/// How much bigger than the thing's box (m) its outline is drawn, so its faces don't hide it (the
/// demo's).
const OUTLINE_GROW: f32 = 0.03;
/// F puts the edit camera this many times the thing's size (its box's diagonal) from it (the demo's).
const LOOK_SIZES: f32 = 2.0;
/// ... and at least this far (m; the demo's).
const LOOK_NEAREST: f32 = 4.0;
/// ... looking down at it this much (rad, about 26 degrees), the way the camera faced (the demo's).
const LOOK_PITCH: f32 = -0.45;
/// ... and this far (m) in front of a wall, a roof or the ground between it and the thing, as
/// play_editor.rs START_CLEAR keeps the start camera (the demo's).
const LOOK_CLEAR: f32 = 0.5;
/// How long (s, the hooks' clock, which runs under the world's freeze: play_editor_freeze.rs
/// `hooks_clock`, #192) the edits wait for a thing asked of a tool to be made (a piece of scenery waits
/// for its archive) before going on without it (the demo's).
const MAKE_WAIT: f32 = 30.0;
/// How far (m) above its resting height a thing must be to be in the air: AIR_MIN_HEIGHT, the
/// object tool's.
const ON_GROUND: f32 = AIR_MIN_HEIGHT;
/// How far (m) under its ground a thing's lowest point must be to be set into it (#769, `depth_under`):
/// half a centimetre, under the last place the notes give ("-0.01 m up"), so a rounding of the floor's
/// height isn't a depth. Reloaded's own (the game has no editor).
const SUNK_MIN: f32 = 0.005;
/// How far (m) under where it was a deleted level object is put, its collision with it, out of every
/// query's way (the demo's: deeper than any level goes; `Things::delete`).
const PARK_DEPTH: f32 = 1000.0;
/// How near a level's stand (`HUMAN_TURRET_STAND`) is to a turret-object's position to be the stand it's
/// on (m): the levels put each of their eight stands at its turret's exact position (e05, e16, m03_b's
/// two, m08_b's four: docs/play/turrets.md "The stand", #614), so the demo's 1 cm only allows for rounding.
const STAND_SLACK: f32 = 0.01;
/// Why a broken object isn't moved: it stays where it broke, as #553's `Arena::move_object` keeps it.
const BROKEN: &str = "it broke (it stays where it broke)";

/// A thing the selection can hold: one the tools placed, by its number in `Placements` (an NPC
/// too), a level's own object, by its place in `Level::objects` (`LevelObject`), or a switch of a door
/// the tools placed (#725, play_door_switches.rs), by its door's number and whether it's the one behind it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Key {
    Placed(u32),
    Level(u32),
    Switch { door: u32, back: bool },
}

impl Key {
    /// The placed door a switch is of (#725); else itself.
    fn door(self) -> Key {
        match self {
            Key::Switch { door, .. } => Key::Placed(door),
            key => key,
        }
    }
}

/// A placed thing for its tool to make (`Asks`): an undo of its deletion or a redo of its placing,
/// under the number it had (`same`: an NPC keeps its NPC number too), or a paste, under a number
/// `Placements::reserve` gave it (a new NPC number). Its tool makes it as a click makes one, at `at`
/// (its listing's: an object's lowest point, a piece's origin, an NPC's feet) turned `yaw`, in the
/// air (to drop, or hang) or on the ground.
#[derive(Clone, Debug)]
pub(super) struct Remake {
    pub(super) id: u32,
    pub(super) thing: Thing,
    pub(super) at: Vec3,
    pub(super) yaw: f32,
    pub(super) air: bool,
    pub(super) same: bool,
}

/// The map's changes to the level's own objects (#188: play_editor_maps.rs saves them with the map):
/// the objects the selection has moved (`Things::move_one`: a drag's frames, a nudge, a turn, an undo;
/// a deletion parks one, `Things::delete`) and those it has deleted (parked under the map and hidden;
/// an undo's `restore` takes one off). What a moved one is saved with is its root's pose then. A map's:
/// play_editor.rs `start_map` empties it. And the changes a map file asks for as it loads, made by
/// `load_edits`, and what came of them.
#[derive(Resource, Default)]
pub(super) struct LevelEdits {
    moved: std::collections::BTreeSet<u32>,
    deleted: std::collections::BTreeSet<u32>,
    wanted: Vec<LevelEdit>,
    /// how many of a map file's changes were made, and each other one (by its place in the level) and
    /// why it wasn't
    made: usize,
    failed: Vec<(u32, String)>,
}

/// A level object's change as a map file has it (#188): which object (its place in `Level::objects`,
/// with its type and its name to know it by: another level's object at that place isn't it) and its
/// pose, where it was moved (its root's place and turn), or None: deleted.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct LevelEdit {
    pub(super) index: u32,
    pub(super) kind: u32,
    pub(super) name: u32,
    pub(super) pose: Option<(Vec3, Quat)>,
}

impl LevelEdits {
    /// The level objects moved (a deleted one among them: a deletion parks it, `Things::delete`), in
    /// their order in the level.
    pub(super) fn moved(&self) -> impl Iterator<Item = u32> + '_ {
        self.moved.iter().copied()
    }

    /// The level objects deleted (parked under the map and hidden, not yet put back by an undo), in
    /// their order in the level: what a map file saves as `deleted` (#188, play_editor_maps.rs
    /// `gather`).
    pub(super) fn deleted(&self) -> impl Iterator<Item = u32> + '_ {
        self.deleted.iter().copied()
    }

    /// A map file's changes, to be made by `load_edits` (this frame's, in the maps' schedule).
    pub(super) fn ask(&mut self, edits: Vec<LevelEdit>) {
        self.wanted = edits;
        (self.made, self.failed) = (0, vec![]);
    }

    /// What came of them once made: how many were made, and each other one (its place in the level)
    /// and why it wasn't (taken): the load keeps those in the file (#188's review).
    pub(super) fn outcome(&mut self) -> Option<(usize, Vec<(u32, String)>)> {
        self.wanted.is_empty().then(|| (self.made, std::mem::take(&mut self.failed)))
    }
}

/// The selection's asks of the tools, each taken by the tool of its kind in the next frame's `Update`
/// (the NPC tool, the object tool; the scenery tool keeps its own until its list and piece are in):
/// the things to make (`Remake`), and the NPCs to take off the map (their `Npc::id`, as
/// BF_TEST_NPC_REMOVE takes one). And back from the tools: the things asked for that a tool gave up on,
/// by number and why (the scenery tool's piece the list hasn't, or whose archive couldn't be loaded),
/// which a map file's load counts as done instead of waiting LOAD_WAIT for them (#188's review,
/// play_editor_maps.rs; taken each frame there).
#[derive(Resource, Default)]
pub(super) struct Asks {
    pub(super) remake: Vec<Remake>,
    pub(super) remove_npcs: Vec<u32>,
    pub(super) unmade: Vec<(u32, String)>,
}

impl Asks {
    /// The things to make that `of` says are the caller's, taken.
    pub(super) fn take(&mut self, of: impl Fn(&Thing) -> bool) -> Vec<Remake> {
        let (mine, rest): (Vec<Remake>, Vec<Remake>) = std::mem::take(&mut self.remake).into_iter().partition(|r| of(&r.thing));
        self.remake = rest;
        mine
    }

    /// Nothing asked: what the edits wait for before the next (`Selection::queue`), so an NPC taken
    /// off and made again, or a thing made and then moved, each come in their own frame.
    fn empty(&self) -> bool {
        self.remake.is_empty() && self.remove_npcs.is_empty()
    }
}

/// How a placed thing lies where it's put (`Things::put`, a pose step's before and after): whether it
/// hangs in the air, and how far (m) under its ground its lowest point is set (#769, `Placement::sunk`:
/// Alt took it under; 0 on the ground or in the air, and for what doesn't sink, `Things::sinks`).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Lie {
    air: bool,
    sunk: f32,
}

impl Lie {
    /// Whether it lies as `other` does: in the air the same, and as deep within 1e-4 m, the tolerance of
    /// the pose's own "is there already" (`edit`'s `pose_step`: a depth worked out again from the same
    /// place differs from the listing's in its last bits, #769's review).
    fn same_as(&self, other: &Lie) -> bool {
        self.air == other.air && (self.sunk - other.sunk).abs() < 1e-4
    }

    /// The words a move's message ends its place with: ", in the air", ", 0.40 m under the ground"
    /// (#769), or none on the ground.
    fn words(&self) -> String {
        match (self.air, self.sunk > 0.0) {
            (true, _) => ", in the air".into(),
            (false, true) => format!(", {:.2} m under the ground", self.sunk),
            (false, false) => String::new(),
        }
    }
}

/// How far (m) a lowest point at `base` is under `ground`: its depth set into it (#769), none within
/// SUNK_MIN (the rounding's) or over it.
fn depth_under(ground: f32, base: f32) -> f32 {
    let d = ground - base;
    if d > SUNK_MIN { d } else { 0.0 }
}

/// The height the floor under a placed object or piece is looked for from (`Things::base`): its
/// lowest point, its listing's place, but a door's piece's its lift under it (#1001, `Thing::lift`: a
/// door's origin stands that far over its floor, and under it for a gate sunk into the ground), as
/// far up as it's set into the ground (#769, `Placement::sunk`: where it would stand on it).
fn listed_base(p: &Placement) -> f32 {
    p.at.y - p.stands()
}

/// The least a placed object's or piece's origin goes over the ground (m, `Things::rest`), its pose
/// at `y`: how far it's been taken up from its listing's place since, over a door's lift (#1001).
fn listed_rest(p: &Placement, y: f32) -> f32 {
    (y - p.at.y).max(0.0) + p.thing.lift()
}

/// What a move up or down keeps a thing to (`edit`'s steps, `dragged`, `drag_lie`): its origin's least
/// height over the ground (`Things::rest`; None, a level object's: no stop), whether it goes under the
/// ground with Alt (`Things::sinks`, #769) and how far it's set into it now (`Things::sunk`), and whether
/// it can hang in the air (a placed thing or a door's switch; a level object keeps its height over the
/// floor).
#[derive(Clone, Copy, Debug)]
struct UpDown {
    rest: Option<f32>,
    sinks: bool,
    sunk: f32,
    placed: bool,
}

impl UpDown {
    /// Where its origin goes taken up or down from `from` to `y` (on the grid already) over `ground`
    /// (the floor it's measured against), and how it lies there. A move down stops with its origin its
    /// least height over the ground (#187), but one that sinks with Alt held (`deep`, #769) goes on under
    /// it by the step; one set into the ground already isn't taken further down without Alt, nor brought
    /// up onto the ground (it stays where it is, or comes up by the step). Alt lifts the stop only going
    /// down (#769's review: taken up under a low walkway, the floor over it, it stops on it as without,
    /// not inside it). In the air once more than ON_GROUND over its stop (a placed one); set into the
    /// ground as far as its lowest point is under it (`depth_under`, one that sinks).
    fn to(&self, y: f32, from: f32, ground: f32, deep: bool) -> (f32, Lie) {
        let to = match self.rest {
            None => y,
            Some(_) if self.sinks && deep && y < from => y,
            Some(r) if self.sunk > 0.0 => y.max((ground + r).min(from)),
            Some(r) => y.max(ground + r),
        };
        let air = self.placed && self.rest.is_some_and(|r| to - ground > r + ON_GROUND);
        let sunk = if self.sinks { depth_under(ground, to - self.rest.unwrap_or(0.0)) } else { 0.0 };
        (to, Lie { air, sunk })
    }
}

/// An undoable step (`History`).
#[derive(Clone)]
enum Step {
    /// moved or turned: its pose (the root's Transform; an NPC's feet and facing) and how it lay (in
    /// the air or not, how far under the ground: `Lie`, #769), before and after
    Pose { key: Key, from: (Transform, Lie), to: (Transform, Lie) },
    /// put on the map (a tool's click, a paste, a duplicate): its listing while an undo has it off
    /// the map (what the redo makes it again from)
    Add { key: Key, record: Option<Placement> },
    /// taken off the map: a placed thing's listing (what the undo makes it again from), its pose
    /// (where a level object is put back), and whether a level turret's stand was shown when it went
    /// with it (the undo shows it again only then: one hidden at the deletion stays hidden, #623's
    /// review)
    Remove { key: Key, record: Option<Placement>, pose: Transform, stand: bool },
    /// an NPC given a gun (#629): the gun it had and the one it was given (a `Game::weapons` key; None
    /// is its type's own)
    Weapon { key: Key, from: Option<u32>, to: Option<u32> },
    /// the map editor's ground sculpted, made, made anew or taken away (#194, play_editor_ground.rs
    /// `Change`)
    Ground(super::editor_ground::Change),
    /// a placed piece's light switched (#705): the light it had and the one it was given
    Light { key: Key, from: LightUse, to: LightUse },
    /// how a placed door opens (#1001, #725), or, `key` a switch's, where the switch hangs: the door's
    /// settings as they were and as they are now
    Door { key: Key, from: DoorSet, to: DoorSet },
}

impl Step {
    /// The step in words, for the messages: a turn (turned where it stood), a move, a placing, a
    /// deletion, a weapon, the ground's (#194), a light's (#705), a door's (#1001), a switch's deletion or
    /// move (#725).
    fn word(&self) -> &'static str {
        match self {
            Step::Door { key: Key::Switch { back, .. }, to, .. } if to.switches[*back as usize] == SwitchAt::Off => "deletion",
            Step::Door { key: Key::Switch { .. }, .. } => "move",
            Step::Pose { from, to, .. } if from.0.translation.distance(to.0.translation) < 1e-4 && from.0.rotation.angle_between(to.0.rotation) > 1e-4 => "turn",
            Step::Pose { .. } => "move",
            Step::Add { .. } => "placing",
            Step::Remove { .. } => "deletion",
            Step::Weapon { .. } => "weapon",
            Step::Ground(c) => c.word(),
            Step::Light { .. } => "light",
            Step::Door { .. } => "door",
        }
    }
}

/// The steps done (`at` of them; the ones after are the redo's), at most UNDO_STEPS.
#[derive(Default)]
struct History {
    steps: Vec<Step>,
    at: usize,
}

impl History {
    /// A new step: the redo's are dropped, and the oldest past UNDO_STEPS.
    fn push(&mut self, step: Step) {
        self.steps.truncate(self.at);
        self.steps.push(step);
        if self.steps.len() > UNDO_STEPS {
            self.steps.remove(0);
        }
        self.at = self.steps.len();
    }

    /// "undo 3 / redo 1": how many steps each way.
    fn depth(&self) -> String {
        format!("undo {} / redo {}", self.at, self.steps.len() - self.at)
    }
}

/// The snap: the grid's size and the turn's step, as places in GRIDS and ANGLES (0: off).
#[derive(Clone, Copy, Default, Debug)]
struct Snap {
    grid: usize,
    angle: usize,
}

impl Snap {
    /// The grid's size (m), 0 off.
    fn grid(&self) -> f32 {
        GRIDS[self.grid]
    }

    /// The turn's step (rad), 0 off.
    fn angle(&self) -> f32 {
        ANGLES[self.angle].to_radians()
    }

    /// A turn key's or button's step (rad): the angle snap's, else TURN_STEP.
    fn turn(&self) -> f32 {
        if self.angle > 0 { self.angle() } else { TURN_STEP }
    }

    /// "grid 0.5 m  angle 15 deg", "grid off  angle off".
    fn words(&self) -> String {
        let grid = if self.grid > 0 { format!("{} m", self.grid()) } else { "off".into() };
        let angle = if self.angle > 0 { format!("{:.0} deg", ANGLES[self.angle]) } else { "off".into() };
        format!("grid {grid}  angle {angle}")
    }
}

/// `x` on a grid of `step` (0: as it is).
fn on_grid(x: f32, step: f32) -> f32 {
    if step > 0.0 { (x / step).round() * step } else { x }
}

/// The yaw of a pose (rad, about +Y; 0 faces -z, as the characters' and the tools' yaw): its
/// rotation's turn about the vertical (YXZ order: the turn first, so a turn about the vertical
/// before it adds to it exactly).
fn yaw_of(t: &Transform) -> f32 {
    t.rotation.to_euler(EulerRot::YXZ).0
}

/// A yaw (rad) in whole degrees as the panel and the messages give it: never "-0" (a turn undone
/// back to straight can leave a hair under zero).
fn degrees(yaw: f32) -> f32 {
    yaw.to_degrees().round() + 0.0
}

/// The world axis across the ground nearest `v` (along x or z, its sign kept): the arrows' and a
/// duplicate's way, so a step stays on the grid.
fn axis(v: Vec3) -> Vec3 {
    if v.x.abs() >= v.z.abs() { Vec3::X * v.x.signum() } else { Vec3::Z * v.z.signum() }
}

/// Corner `n` (0..8) of the box from -1 to 1 on each axis: bit 0 x, bit 1 y, bit 2 z set for +1.
fn corner(n: u32) -> Vec3 {
    let s = |bit: u32| if n & bit == 0 { -1.0 } else { 1.0 };
    Vec3::new(s(1), s(2), s(4))
}

/// How a thing keeps to the ground as it's moved, and what its ground is (`Things::class`; each
/// stands on the floor under it, `ground_of`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Class {
    /// an NPC: stood on the floor under where it's put (a character's floor)
    Npc,
    /// a ship with rooms (#1016, play_placed_ships.rs): stood on the ground under its middle as an NPC is, never in the air nor set into
    /// it. It leans on its legs from there, and its ramp is let down (play_ships.rs `settle`)
    Ship,
    /// a loose object (a pickup, a gun, a grenade; the level's too): lies on the floor under it, or
    /// falls from where it's put in the air
    Loose,
    /// a placed breakable (its box isn't the arena's), or an effect that stays (#691,
    /// play_editor_effects.rs: it has no box at all): on the floor under it, or hanging where it's put
    Hung,
    /// a placed light (#189, play_editor_lights.rs): it hangs where it's put, as a breakable in the air
    /// does, but moved across (a drag, a step, a move to a place, a copy beside it) it keeps its height
    /// over the ground under it, as the light tool puts it its height over the ground (#189's review: a
    /// light taken onto an 8 m hill went into it, one taken off it hung 10 m up); up and down it moves
    /// as a hung thing does, not under the ground. Its ground is the floor under its middle, not a
    /// roof's top a step over it (`reach`: #189's second review, a light hung just under a ceiling took
    /// the roof as its ground), so taken up it goes through a ceiling and the roof over it is its ground
    /// from there (`raised`). The ground sculpted under it leaves it where it is (it hangs: `reseat`);
    /// one put at the ground (AIR_MIN_HEIGHT or less up, the tool's 0 m) rides it, and moved across it
    /// goes up a step as a placed thing on the ground does
    Light,
    /// what has its collision in the arena (a level object; a placed piece of scenery, turret, stand or
    /// hummer; a door's switch, #725): it keeps its height over the floor under it, which is never its own
    /// (its faces are left out, a turret's stand's with them: `Arena::floor_below_except`, `Things::own`)
    Solid,
}

/// How placed thing `thing` keeps to the ground (`Class`): an NPC; a pickup, a gun or a grenade
/// loose; a breakable or an effect that stays (#691) hung; a light (#189) a light; a ship (#1016) a ship; a piece of
/// scenery, a turret, a stand or a hummer (#662) solid. A copy's too (Ctrl+D seats one so).
fn class_of(thing: &Thing) -> Class {
    match thing {
        Thing::Npc { .. } => Class::Npc,
        Thing::Object { kind: Kind::Ship(_), .. } => Class::Ship,
        Thing::Object { kind: Kind::Pickup(_) | Kind::Weapon(_) | Kind::Grenade(_), .. } => Class::Loose,
        Thing::Object { kind: Kind::Breakable(_) | Kind::Body(_) | Kind::Ale(_) | Kind::Effect(_), .. } => Class::Hung,
        Thing::Light(_) => Class::Light,
        _ => Class::Solid,
    }
}

/// Whether placed thing `thing` goes under the ground with Alt held (#769, `Things::sinks`): one that
/// hangs or is solid (a piece of scenery, a breakable, a turret, a stand, an effect that stays); not an
/// NPC, a loose object or a light, nor a hummer (#769's review: its drive casts its wheels' rays and
/// finds its contacts from its body down, play_vehicles.rs, which would start inside the floor). A map
/// file's load gives only these their depth (play_editor_maps.rs `load_things`).
pub(super) fn sinks(thing: &Thing) -> bool {
    matches!(class_of(thing), Class::Hung | Class::Solid) && !matches!(thing, Thing::Object { kind: Kind::Vehicle(_), .. })
}

/// The ground's height under (x, z) for a thing of `class`, the floor looked for from `base`
/// (`Things::base`: its lowest point, an NPC's feet, a light's middle): the highest floor no higher
/// than `reach` over that (`reach`: a step, but for a light; a character's floor for an NPC, a thing's
/// for the rest, as play.rs `floor_y` finds one; not the faces of the objects `own`, the thing's: its
/// own top isn't its ground, nor a turret's stand's, moved with it), so a roof, a floor or a ledge it's
/// on is its ground, and moved off one it goes down to the floor under it; where there's none so near,
/// the terrain under (x, z) (`terrain_y`: moved more than a step up a slope or a hill, or sunk into the
/// ground more than a step).
fn ground_of(class: Class, reach: f32, own: &[u32], x: f32, z: f32, base: f32) -> f32 {
    let body = if class == Class::Npc { world::Body::Character } else { world::Body::Thing };
    world::arena().and_then(|a| a.floor_below_except(x, z, base + reach, body, own)).map_or_else(|| terrain_y(x, z), |f| f.0)
}

/// How far over its base the floor under a thing is looked for (m), `ground_of`'s reach. A step
/// (STEP_UP) for all but a light, so what stands on a floor, a roof or a ledge goes up a step with it,
/// as a character walks up one. A light's base is its middle, and a roof's top a step over that, the
/// light hung just under a ceiling, isn't its ground (#189's second review: with a step's reach a light
/// 0.25 m under a ceiling 0.2 m thick was 0.45 m under its ground, End put it on the roof, a copy beside
/// it went into the roof and a move out from under it left it under the ground). So a light's ground is
/// the highest floor at or under its middle: no reach for one in the air (`air`), wherever it's asked;
/// for one at the ground (the tool's 0 m) the rounding's where it is (play_editor_lights.rs FLOOR_SLACK:
/// it's at its floor's height), and a step only where it's moved across (`across`), so it rides a step
/// as the rest do. No floor over a light is its ground then (its height over its ground is under 0 only
/// where there's no floor under it and the terrain is over it: the ground sculpted up over a hung one),
/// End drops it to the floor under it, a move or a copy keeps a hung one under its ceiling, and Page Up
/// takes it up through the roof (it's at the ground again within ON_GROUND over a floor it passes, the
/// ceiling's own face if that is one, and a step where it is would make the roof's top its ground
/// there). The price: a hung light rides no step, and moved across onto a ledge higher than its middle
/// it keeps to the floor it finds under that.
fn reach(class: Class, air: bool, across: bool) -> f32 {
    match (class, air, across) {
        (Class::Light, true, _) => 0.0,
        (Class::Light, false, false) => super::editor_lights::FLOOR_SLACK,
        _ => STEP_UP,
    }
}

/// Where the floor under a thing of `class` is looked for as it's taken `by` m up (down, under 0) from
/// where its base was (`base`; a step up or down, a drag up and down), for `reach` and `ground_of`:
/// whether it's taken as in the air, and its base then. Its base where it goes, in the air as it was
/// (`air`); but a light's (#189's second review) is its middle where that's higher, where it was or
/// where it's going (taken down it looks from where it was: with no step's reach, from where it's going
/// it would miss the floor it's taken down through), and on its way up it's taken as in the air whatever
/// its listing has, since it is once it's up: one at the ground dragged up to a ceiling would take the
/// roof's top for its ground from a step under it, and come to rest on the roof.
fn raised(class: Class, air: bool, base: f32, by: f32) -> (bool, f32) {
    if class == Class::Light { (air || by > 0.0, base + by.max(0.0)) } else { (air, base + by) }
}

/// The stand under level object `i` of `objects` (the level's placements), if `i` is a turret-object
/// on one (#614): the `HUMAN_TURRET_STAND` game object at its position (`STAND_SLACK`). None for any
/// other object and for a turret on none (the Shrike turrets'). `Things::level_stand`, #623.
fn stand_under(objects: &[bf_viewer::bf::level::Placement], i: usize) -> Option<usize> {
    let at = objects.get(i).filter(|o| o.tag == H_TURRET_OBJECT)?.transform.w_axis.truncate();
    objects.iter().position(|o| o.kind == HUMAN_TURRET_STAND && o.transform.w_axis.truncate().distance(at) < STAND_SLACK)
}

/// The turret-object on level object `s` of `objects`, if `s` is the stand under one (`stand_under`
/// the other way: the turret whose stand it is). `Things::pair`, #623.
fn turret_over(objects: &[bf_viewer::bf::level::Placement], s: usize) -> Option<usize> {
    let at = objects.get(s).filter(|o| o.kind == HUMAN_TURRET_STAND)?.transform.w_axis.truncate();
    objects.iter().position(|o| o.tag == H_TURRET_OBJECT && o.transform.w_axis.truncate().distance(at) < STAND_SLACK)
        .filter(|&t| stand_under(objects, t) == Some(s))
}

/// A placed thing's collision put at `to` with its root (#622), as `Things::move_level` puts a level
/// object's (#553): made movable where the arena put it (`InArena::rest`, `Arena::movable`; Ok again
/// once it is) and moved there (`Arena::move_object`).
fn move_collision(c: InArena, to: &Transform) {
    if let Some(a) = world::arena() {
        if a.movable(c.object, c.rest).is_ok() {
            a.move_object(c.object, to.compute_matrix());
        }
    }
}

/// The press of the left button on a thing in the world, before it's a drag: what it pressed, where
/// the pointer was (the view's -1..1), and whether Shift was held.
#[derive(Clone, Copy, Debug)]
struct Press {
    key: Key,
    at: Vec2,
    shift: bool,
}

/// A drag under way: what's dragged, its pose, whether it was in the air, the height the floor under
/// it is looked for from (`Things::base`), its origin's height over the ground and its least
/// (`Things::over`, `Things::rest`), and how far it was set into the ground (`Things::sunk`, #769), when
/// it started; the point grabbed (on the plane it's dragged across), up and down (`vertical`) or
/// across; where it is now, and whether Alt took it there (`deep`, #769: read each frame, so a drag let
/// go of Alt is back at the stop); and the settings of the door a switch is of (#725) as it started.
#[derive(Clone, Copy, Debug)]
struct Drag {
    key: Key,
    door: Option<DoorSet>,
    from: Transform,
    air: bool,
    base: f32,
    over: f32,
    rest: Option<f32>,
    sunk: f32,
    grab: Vec3,
    vertical: bool,
    now: Transform,
    deep: bool,
}

impl Drag {
    /// What its move up and down keeps to (`UpDown`), as it was when it started.
    fn up_down(&self, things: &Things) -> UpDown {
        UpDown { rest: self.rest, sinks: things.sinks(self.key), sunk: self.sunk, placed: !matches!(self.key, Key::Level(_)) }
    }

    /// The step it makes let go where it is now, lying so (`moved_step`).
    fn step(&self, things: &Things, lie: Lie) -> Step {
        moved_step(things, self.key, self.door, (self.from, Lie { air: self.air, sunk: self.sunk }), (self.now, lie))
    }
}

/// BF_EDITOR_DRAG's pointer: from and to (the view's -1..1), over `secs` s, `t` s of it gone, Shift,
/// and Alt held all along (#769). The selection's, and with the Ground tool open the ground tool's
/// (#186, play_editor_ground.rs: a stroke, a pool's drag or a click).
#[derive(Clone, Copy, Debug)]
pub(super) struct HookDrag {
    from: Vec2,
    to: Vec2,
    pub(super) secs: f32,
    pub(super) t: f32,
    shift: bool,
    alt: bool,
}

impl HookDrag {
    /// The drag a `Hook::EditorDrag` asks for: its places across and down the window (0..1, as
    /// BF_TEST_POINTER's) made the view's -1..1 (up positive), none of its time gone.
    pub(super) fn from_hook(from: Vec2, to: Vec2, secs: f32, shift: bool, alt: bool) -> Self {
        let ndc = |p: Vec2| Vec2::new(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0);
        HookDrag { from: ndc(from), to: ndc(to), secs, t: 0.0, shift, alt }
    }

    /// Where its pointer is `t` s in (eased in and out, as a hand moves).
    pub(super) fn pointer(&self) -> Vec2 {
        let k = if self.secs > 0.0 { (self.t / self.secs).clamp(0.0, 1.0) } else { 1.0 };
        self.from.lerp(self.to, k * k * (3.0 - 2.0 * k))
    }
}

/// What Ctrl+C copied: what it is, turned how, whether it hangs in the air and how high above the
/// ground its lowest point was (under 0: how far under it, set into it, #769).
#[derive(Clone, Debug)]
struct Clip {
    thing: Thing,
    yaw: f32,
    air: bool,
    height: f32,
}

impl Clip {
    /// How far under the ground its copy is set (#769): its height's under 0, for one that doesn't hang.
    fn sunk(&self) -> f32 {
        if self.air { 0.0 } else { (-self.height).max(0.0) }
    }
}

/// The selection's state (a map's but the snap: `start_map`).
#[derive(Resource, Default)]
pub(super) struct Selection {
    /// what's under the pointer, and what's selected
    hover: Option<Key>,
    picked: Option<Key>,
    /// the edits to do, in turn (they wait while a thing asked for is being made: `expected`)
    queue: VecDeque<Op>,
    /// the numbers of the things asked of the tools and not made yet (not new steps when they come),
    /// and until when (the hooks' clock: play_editor_freeze.rs `hooks_clock`, #192) they and the asks
    /// are waited for
    expected: HashSet<u32>,
    expect_until: f32,
    /// a paste to select once it's made
    select_made: Option<u32>,
    press: Option<Press>,
    drag: Option<Drag>,
    hook_drag: Option<HookDrag>,
    clip: Option<Clip>,
    snap: Snap,
    history: History,
    /// the listings as they were last frame (an NPC's where it stood): what the tools placed and the
    /// NPCs the NPC tool took off since are steps
    known: Vec<Placement>,
    /// the panel's rows' things, in the rows' order, and what they were made from (made again when
    /// that changes): the placed things still on the map, alive or dead, the level objects shown and the
    /// doors' switches with their doors' settings (#725)
    rows: Vec<Key>,
    rows_of: (Vec<(u32, Now)>, Vec<u32>, Vec<(Key, Opens)>),
    /// the numbers of the things a map file asked the tools for as it loaded (#188): not steps when
    /// they come (`Selection::loading`)
    quiet: HashSet<u32>,
}

/// The things on the map and what moves them: the listings, the NPCs, the breakables, Home's
/// shelf, the asks of the tools, the roots' Transforms, the level and its objects (each root's
/// Visibility: one hidden isn't on the map, a spawn-trigger's template or one deleted), its doors (a
/// door isn't copied as a piece of scenery) and usables (a placed turret's use point, #623, and a
/// level's console's or panel's, #624, moved with their object), what follows a level object it moves
/// (`follow::Follow`, #624: its triggers, lamps and effects), the turrets (a level's is alive no more
/// while it's deleted); what measures a thing's drawn box (`Things::bounds`: its outline, a level
/// object's foot); a placed thing's collision in the arena (`InArena`, #622); the placed doors' switches
/// and the scenery tool's list, which says what can open (#725); the map's name (a level's
/// static scenery is copied as its piece of the scenery tool's); the guns the weapon option gives
/// (#629, play_gun_choice.rs); and the map editor's ground (#194: its undo and redo are steps here).
#[derive(SystemParam)]
struct Things<'w, 's> {
    commands: Commands<'w, 's>,
    placements: ResMut<'w, Placements>,
    squad: ResMut<'w, Squad>,
    scenery: ResMut<'w, super::scenery::Scenery>,
    shelf: ResMut<'w, super::testpickups::Shelf>,
    asks: ResMut<'w, Asks>,
    transforms: Query<'w, 's, &'static mut Transform>,
    levels: Query<'w, 's, (Entity, &'static LevelObject, &'static Placed, &'static mut Visibility)>,
    map: Res<'w, MapLevel>,
    doors: Option<Res<'w, Doors>>,
    usables: Option<ResMut<'w, super::usables::Usables>>,
    turrets: Query<'w, 's, &'static mut super::turrets::Turret>,
    children: Query<'w, 's, &'static Children>,
    boxes: Query<'w, 's, (&'static GlobalTransform, &'static Aabb)>,
    globals: Query<'w, 's, &'static GlobalTransform>,
    stands: Query<'w, 's, (Entity, &'static StandUnder)>,
    ships: Query<'w, 's, &'static super::ships::Ship>,
    in_arena: Query<'w, 's, &'static InArena>,
    switches: Query<'w, 's, (Entity, &'static DoorSwitch)>,
    pieces: Res<'w, super::testscenery::Lists>,
    current: Option<Res<'w, CurrentMap>>,
    guns: ResMut<'w, super::gun_choice::Guns>,
    follow: follow::Follow<'w>,
    ground: ResMut<'w, super::editor_ground::Ground>,
    edits: ResMut<'w, LevelEdits>,
}

/// What finds the thing under the pointer.
#[derive(SystemParam)]
struct Picking<'w, 's> {
    rays: ray::MeshRays<'w, 's>,
    parents: Query<'w, 's, &'static ChildOf>,
    marks: Marks<'w, 's>,
}

/// What a root in the world says it is (`key_of`): a placed thing, a level's object, a stand under a placed
/// turret, or a switch of a placed door.
type Marks<'w, 's> = Query<'w, 's, (Option<&'static PlacedId>, Option<&'static LevelObject>, Option<&'static StandUnder>, Option<&'static DoorSwitch>)>;

/// The input the selection reads.
#[derive(SystemParam)]
struct Inputs<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    scroll: Res<'w, AccumulatedMouseScroll>,
    script: Res<'w, Script>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    mode: Res<'w, State<EditorMode>>,
}

/// The selection's schedule: after every update schedule (`Update`, `SpecialUpdate`, `TurretUpdate`,
/// `CashUpdate`) and before `PostUpdate` (bevy's `MainScheduleOrder`), so the frame's tool keys, free
/// camera and test hooks are in, and outside `Update`: bevy sorts a schedule from its whole graph, and
/// a system added to `Update` moved unrelated ones there (#187's first build: the order the view drew
/// the meshes in differed from main's, with the editor off; viewer/docs/testtools/captures.md, #145).
/// Here, the other schedules keep main's order to the system. The NPC, object and scenery tools
/// (`Update`) take its asks the next frame.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SelectUpdate;

/// The selection system's set, in `SelectUpdate`: a module whose systems work with what the selection did
/// (play_gun_choice.rs puts a gun in an NPC's hand the frame it was given, #629) is ordered against the
/// set, not the function (`select`'s parameters are private to this file).
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SelectSet;

/// The selection's systems, in `SelectUpdate`: each frame of a test session the selection, then the
/// loose things it moved put down (play_pickups.rs `put_down`, with the selection's commands in). Its
/// state anew with each map is play_editor.rs `start_map`'s (`start_map` here; a system of its own on
/// entering the map moved `OnEnter(Playing)`'s order the same way).
pub fn plugin(app: &mut App) {
    app.init_schedule(SelectUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_before(PostUpdate, SelectUpdate);
    app.init_resource::<Selection>().init_resource::<Asks>().init_resource::<LevelEdits>()
        .add_systems(SelectUpdate, (select.in_set(SelectSet).run_if(super::testtools::active), super::pickups::put_down_system().run_if(in_state(AppState::Playing))).chain());
}

impl Selection {
    /// A change of the map editor's ground done (#194, play_editor_ground.rs: a stroke ended, a ground
    /// made or taken away): a step, as the tools' placings are.
    pub(super) fn record_ground(&mut self, change: super::editor_ground::Change) {
        self.history.push(Step::Ground(change));
    }

    /// An undo (`redo` false) or a redo of `n` steps asked for by the ground tool's buttons or hook
    /// (#194): queued as the keys queue them, done by `select` next frame.
    pub(super) fn ask_undo(&mut self, redo: bool, n: usize) {
        self.queue.push_back(if redo { Op::Redo(n) } else { Op::Undo(n) });
    }

    /// Whether there's a step to undo, and to redo (the ground tool's buttons are lit by them, #194).
    pub(super) fn can_undo(&self) -> bool {
        self.history.at > 0
    }

    pub(super) fn can_redo(&self) -> bool {
        self.history.at < self.history.steps.len()
    }

    /// "undo 3 / redo 1": the history's depth, for the ground tool's messages (#194).
    pub(super) fn depth(&self) -> String {
        self.history.depth()
    }

    /// The things a map file asks the tools for as it loads (#188, play_editor_maps.rs): not steps of
    /// the history when they're made (the map as loaded is where its undo starts), and the asks waited
    /// for MAKE_WAIT s from `now` (the hooks' clock, as `expect_until` is: play_editor_freeze.rs
    /// `hooks_clock`, #192) before they'd be dropped.
    pub(super) fn loading(&mut self, ids: impl IntoIterator<Item = u32>, now: f32) {
        self.quiet.extend(ids);
        self.expect_until = self.expect_until.max(now + MAKE_WAIT);
    }

    /// A map file's load done (#188): a thing it asked for that never came isn't waited for any more,
    /// so a thing placed later under its number is a step as any other.
    pub(super) fn loaded(&mut self) {
        self.quiet.clear();
    }

    /// Whether thing `id` is asked of its tool by an edit of the selection's own (an undo, a redo, a paste)
    /// and not made yet: a map file's load waits for one it has seen taken off and that is coming back
    /// (play_editor_maps.rs `is_made`, #1045).
    pub(super) fn awaits(&self, id: u32) -> bool {
        self.expected.contains(&id)
    }
}

/// A map starts: nothing selected, copied, waited for or to do, no history, none of the level's objects
/// changed (#188); the snap stays (the session's). Called by play_editor.rs `start_map`.
pub(super) fn start_map(sel: &mut Selection, asks: &mut Asks, edits: &mut LevelEdits) {
    let snap = sel.snap;
    *sel = Selection { snap, ..default() };
    *asks = Asks::default();
    *edits = LevelEdits::default();
}

/// `reseat` as a system for the map editor's ground to add to its schedule (#194, play_editor_ground.rs
/// `GroundUpdate`: after its tool, before its arena and drawing; `Things` is this module's).
pub(super) fn reseat_system() -> bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::ScheduleSystem> {
    reseat.into_configs()
}

/// `load_edits` as a system for the map files' schedule (#188, play_editor_maps.rs `MapsUpdate`, after
/// its own system, which asks for the changes; `Things` is this module's).
pub(super) fn load_edits_system() -> bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::ScheduleSystem> {
    load_edits.into_configs()
}

/// A map file's changes to the level's objects made (#188, `LevelEdits::ask`), as the selection makes
/// them: each object moved first (`Things::put`, its collision, its stand and what follows it with it;
/// a loose one put down there), then each deleted (`Things::delete`: parked and hidden, a turret's stand
/// with it). One isn't changed, and says why, if the level has no object at its place, or one of
/// another type or name there (the file is another level's, or the level changed), or it can't be
/// (`Things::locked`). Not steps of the history: the loaded map is where it starts.
fn load_edits(mut things: Things, player: Res<Player>) {
    if things.edits.wanted.is_empty() {
        return;
    }
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let mut wanted = std::mem::take(&mut things.edits.wanted);
    wanted.sort_by_key(|e| e.pose.is_none());
    let (mut made, mut failed) = (0, vec![]);
    for e in wanted {
        let key = Key::Level(e.index);
        let what = format!("level object {} (h_{:08x})", e.index, e.kind);
        let result = match things.level(e.index) {
            None => Err("the level has no object there".to_string()),
            Some((_, p, _)) if p.kind != e.kind || p.name != e.name => {
                Err(format!("the level's object there is another (h_{:08x} named h_{:08x})", p.kind, p.name))
            }
            Some(_) => match e.pose {
                Some((at, turn)) => match things.pose(key) {
                    Some(was) => things.put(key, was, Transform { translation: at, rotation: turn, scale: was.scale }, Lie::default(), false),
                    None => Err("it's gone".into()),
                },
                None => things.delete(key).map(|_| ()),
            },
        };
        match result {
            Ok(()) => {
                made += 1;
                if log {
                    let how = e.pose.map_or("deleted".to_string(), |(at, turn)| format!("moved to {at:.2} turned {:.0} deg", yaw_of(&Transform::from_rotation(turn)).to_degrees()));
                    println!("t {:.2}: map file: {what} {how}", player.sim_time);
                }
            }
            Err(why) => failed.push((e.index, format!("{what}: {why}"))),
        }
    }
    things.edits.made = made;
    things.edits.failed = failed;
}

/// What stands on the map editor's ground kept on it as the ground moves (#194, play_editor_ground.rs:
/// a stroke's frame, an undo or a redo, a ground made anew), measured from the ground the arena still
/// has (`Ground::lifts`): each placed thing standing on it there (its base within STEP_UP of where the
/// ground was, `Things::base`; not one hung in the air) goes up or down as much as the ground under it
/// did, one set into it too (#769: its base is where it would stand, so it keeps its depth). An NPC's
/// feet are moved (`Player::position`, not a teleport, so a walk goes on), a loose object
/// is put down there again (`put`: `PutDown`) and a placed breakable moved with its record; the test
/// map's own loose things (its pickup grid, play_testmap.rs) are put down there again, each taken by its
/// lowest point while it rests (play_pickups.rs `Body::resting_base`: a tall pickup's origin is a metre
/// over it, and by its origin one was lifted only once the ground came within a step of that, a metre
/// too high, and left in the air when the ground went down; one still moving meets the ground by
/// itself). A placed piece of scenery or turret (with its stand) goes up or down with its collision,
/// as a move of the selection's takes it (`Things::put`: `move_collision`, #622, #623), by the ground
/// under its origin as `Op::Drop` seats it (a big piece across a slope that changes unevenly sinks
/// into one side and floats over the other: docs/editor.md, "What stands on it"); the rack's floating
/// guns and the dead stay.
fn reseat(mut things: Things,
          own: Query<(Entity, Option<&super::pickups::Body>), (With<Placed>, Without<PlacedId>, Without<LevelObject>, Without<super::pickups::Held>)>) {
    if !things.ground.changed() {
        return;
    }
    let ids: Vec<u32> = things.placements.list.iter().filter(|p| p.now == Now::Here).map(|p| p.id).collect();
    let mut placed = vec![];
    for id in ids {
        let key = Key::Placed(id);
        let dead = things.npc(id).is_some_and(|i| things.squad.0[i].dead);
        if dead || things.in_air(key) {
            continue;
        }
        let Some(pose) = things.pose(key) else { continue };
        let base = things.base(key, &pose);
        placed.push((key, pose, Vec3::new(pose.translation.x, base, pose.translation.z)));
    }
    // (a loose one by its lowest point, where it rests: a tall one's origin is a metre over the ground;
    // one still moving meets the ground by itself)
    let loose: Vec<(Entity, Vec3)> = own.iter().filter_map(|(e, body)| {
        let t = things.transforms.get(e).ok()?;
        let base = match body {
            Some(b) => b.resting_base(t)?,
            None => t.translation.y,
        };
        Some((e, Vec3::new(t.translation.x, base, t.translation.z)))
    }).collect();
    let points: Vec<Vec3> = placed.iter().map(|p| p.2).chain(loose.iter().map(|l| l.1)).collect();
    let lifts = things.ground.lifts(&points);
    let log = std::env::var("BF_GROUND_LOG").is_ok();
    for ((key, pose, _), d) in placed.iter().zip(&lifts) {
        let (Some(d), Key::Placed(id)) = (*d, *key) else { continue };
        let to = Transform { translation: pose.translation + Vec3::Y * d, ..*pose };
        if log {
            println!("ground: placed thing {id} kept on the ground: {:+.3} m", d);
        }
        if let Some(i) = things.npc(id) {
            let m = &mut things.squad.0[i];
            m.position.y += d;
            m.fall_from += d;
            things.placements.moved(id, to.translation, yaw_of(pose), false, 0.0);
            continue;
        }
        // (one set into the ground keeps its depth, #769)
        let lie = Lie { air: false, sunk: things.sunk(*key) };
        if let Err(why) = things.put(*key, *pose, to, lie, false) {
            println!("ground: placed thing {id} not kept on the ground: {why}");
        }
    }
    for ((e, _), d) in loose.iter().zip(&lifts[placed.len()..]) {
        let Some(d) = *d else { continue };
        if let Ok(mut t) = things.transforms.get_mut(*e) {
            t.translation.y += d;
        }
        things.commands.entity(*e).insert(super::pickups::PutDown { air: false });
    }
}

/// An edit, from a key, a button or BF_EDITOR_EDIT.
#[derive(Clone, Debug, PartialEq)]
enum Op {
    /// that thing selected (None: nothing)
    Select(Option<Key>),
    /// the NPC of that number selected
    SelectNpc(u32),
    /// the level object of that name selected (else the first of that type)
    SelectName(u32),
    /// what's under the pointer selected, as a click does
    SelectPointer,
    /// moved by (m, the world's axes)
    Move(Vec3),
    /// moved to x, z (on the ground, or that high above it; under 0, a placed piece or object set that
    /// far into it, #769)
    MoveTo(Vec2, Option<f32>),
    /// a step along the view's ground (x right, z away) or up (y); Shift's bigger one if the first flag
    /// (`fast`), and with Alt held if the second (`deep`, #769: down, a placed piece or object goes on
    /// under the ground)
    Nudge(Vec3, bool, bool),
    /// onto the ground
    Drop,
    /// turned by (rad, counter-clockwise from above), to, or a step (`Snap::turn`) either way (its sign)
    Turn(f32),
    TurnTo(f32),
    TurnStep(f32),
    Copy,
    /// a copy at x, z (None: where the pointer meets the ground)
    Paste(Option<Vec2>),
    Duplicate,
    Delete,
    Undo(usize),
    Redo(usize),
    /// the snap: the grid's size and the turn's step (Some(None): the next of GRIDS / ANGLES; 0: off),
    /// each if given
    Snap(Option<Option<f32>>, Option<Option<f32>>),
    /// the edit camera to look at it
    Look,
    /// the selected NPC given a gun (#629)
    Weapon(Wish),
    /// the gun list opened (true) or closed (false) for the selected NPC
    Guns(bool),
    /// the selected piece's light (#705): that one, or the next (`LightUse::next`)
    Light(Option<LightUse>),
    /// how the selected door opens (#1001, #725), or the selected switch's: that way, or the next
    /// (`Opens::next`)
    Door(Option<Opens>),
    /// the half of its leaves that opens (#725; None: both), or the next (`DoorSet::next_half`)
    Leaf(Option<Option<Side>>),
    /// whether it stays open once it has opened (#725), or the other way (`DoorSet::set_once`)
    Stays(Option<bool>),
}

/// The gun `Op::Weapon` gives: the type's own, a weapon by its key (a row of the gun list), or by a name
/// as BF_TEST_WEAPON gives one (BF_EDITOR_EDIT's `weapon,<name>`: a label or a hash), looked up as the
/// edit is done.
#[derive(Clone, Debug, PartialEq)]
enum Wish {
    Own,
    Key(u32),
    Name(String),
}

impl Op {
    /// The edits BF_EDITOR_EDIT's entry names (its word and values, see the module's notes); none (and
    /// a line saying so) for one it doesn't read.
    fn read(word: &str, args: &[String]) -> Vec<Op> {
        let num = |i: usize| args.get(i).and_then(|x| x.trim().parse::<f32>().ok());
        let count = || args.first().and_then(|x| x.trim().parse::<usize>().ok()).unwrap_or(1);
        let first = args.first().map(|a| a.trim().to_ascii_lowercase()).filter(|a| !a.is_empty());
        // (`off` is 0, a number its value, anything else the next)
        let snap = |i: usize| args.get(i).map(|x| match x.trim().to_ascii_lowercase().as_str() {
            "off" => Some(0.0),
            x => x.parse::<f32>().ok(),
        });
        let ops = match word {
            "select" => match args.first().map(|a| a.trim().to_ascii_lowercase()).as_deref() {
                Some("pointer") | None => vec![Op::SelectPointer],
                Some("none") => vec![Op::Select(None)],
                Some(a) => {
                    let (what, n) = a.split_once(':').unwrap_or(("", a));
                    let hex = n.strip_prefix("h_").and_then(|x| u32::from_str_radix(x, 16).ok());
                    // (a door's switch: "5", or "5:back" for the one behind it)
                    let (door, side) = n.split_once(':').unwrap_or((n, side_word(false)));
                    match (what, n.parse::<u32>().ok(), hex) {
                        ("switch", _, _) => door.parse::<u32>().ok().zip([false, true].into_iter().find(|&b| side_word(b) == side))
                            .map(|(door, back)| Op::Select(Some(Key::Switch { door, back }))).into_iter().collect(),
                        ("placed", Some(n), _) => vec![Op::Select(Some(Key::Placed(n)))],
                        ("level", Some(n), _) => vec![Op::Select(Some(Key::Level(n)))],
                        ("npc", Some(n), _) => vec![Op::SelectNpc(n)],
                        ("", _, Some(k)) => vec![Op::SelectName(k)],
                        ("", _, None) => vec![Op::SelectName(h(n))],
                        _ => vec![],
                    }
                }
            },
            "move" => num(0).zip(num(1)).map(|(x, z)| Op::Move(Vec3::new(x, num(2).unwrap_or(0.0), z))).into_iter().collect(),
            "moveto" => num(0).zip(num(1)).map(|(x, z)| Op::MoveTo(Vec2::new(x, z), num(2))).into_iter().collect(),
            "nudge" => {
                let word = |w: &str| args.iter().any(|a| a.trim().eq_ignore_ascii_case(w));
                let (fast, deep) = (word("fast"), word("alt"));
                let dir = match args.first().map(|a| a.trim().to_ascii_lowercase()).as_deref() {
                    Some("left") => Some(Vec3::NEG_X),
                    Some("right") => Some(Vec3::X),
                    Some("away" | "forward") => Some(Vec3::Z),
                    Some("back") => Some(Vec3::NEG_Z),
                    Some("up") => Some(Vec3::Y),
                    Some("down") => Some(Vec3::NEG_Y),
                    _ => None,
                };
                dir.map(|d| Op::Nudge(d, fast, deep)).into_iter().collect()
            }
            "drop" => vec![Op::Drop],
            "turn" => num(0).map(|d| Op::Turn(d.to_radians())).into_iter().collect(),
            "turnto" => num(0).map(|d| Op::TurnTo(d.to_radians())).into_iter().collect(),
            "copy" => vec![Op::Copy],
            "paste" => vec![Op::Paste(num(0).zip(num(1)).map(|(x, z)| Vec2::new(x, z)))],
            "duplicate" => vec![Op::Duplicate],
            "delete" => vec![Op::Delete],
            "undo" => vec![Op::Undo(count())],
            "redo" => vec![Op::Redo(count())],
            "snap" if !args.is_empty() => vec![Op::Snap(snap(0), snap(1))],
            "look" => vec![Op::Look],
            "weapon" => args.first().map(|a| a.trim()).filter(|a| !a.is_empty()).map(|a| {
                Op::Weapon(if ["own", "none", "default"].iter().any(|w| a.eq_ignore_ascii_case(w)) { Wish::Own } else { Wish::Name(a.to_string()) })
            }).into_iter().collect(),
            "weapons" => vec![Op::Guns(!args.first().is_some_and(|a| a.trim().eq_ignore_ascii_case("off")))],
            "light" => match args.first().map(|a| a.trim()).filter(|a| !a.is_empty()) {
                None => vec![Op::Light(None)],
                Some(a) => LightUse::of_word(a).map(|l| Op::Light(Some(l))).into_iter().collect(),
            },
            "door" => first.map_or_else(|| vec![Op::Door(None)], |w| Opens::read(&w).map(|o| Op::Door(Some(o))).into_iter().collect()),
            "leaf" => first.map_or_else(|| vec![Op::Leaf(None)], |w| read_half(&w).map(|h| Op::Leaf(Some(h))).into_iter().collect()),
            "stays" => match first.as_deref() {
                None => vec![Op::Stays(None)],
                Some("on") => vec![Op::Stays(Some(true))],
                Some("off") => vec![Op::Stays(Some(false))],
                _ => vec![],
            },
            _ => vec![],
        };
        if ops.is_empty() {
            println!("test tools: BF_EDITOR_EDIT: {word} {args:?}? (select, move, moveto, nudge, drop, turn, turnto, copy, paste, duplicate, delete, undo, redo, snap, look, weapon, weapons, \
                      light, door, leaf, stays)");
        }
        ops
    }
}

/// The thing a root in the world is, for the selection: a placed thing's root (`PlacedId`), a stand
/// under a placed turret (#614: its turret's), a level object's root (`LevelObject`) or a placed door's
/// switch (#725, `DoorSwitch`).
fn key_of(e: Entity, marks: &Marks) -> Option<Key> {
    match marks.get(e).ok()? {
        (Some(id), ..) => Some(Key::Placed(id.0)),
        (None, _, Some(under), _) => marks.get(under.0).ok().and_then(|m| m.0).map(|id| Key::Placed(id.0)),
        (None, Some(l), None, _) => Some(Key::Level(l.0)),
        (None, None, None, Some(s)) => Some(Key::Switch { door: s.door, back: s.back }),
        _ => None,
    }
}

/// The selectable thing a drawn mesh belongs to: the first root up its parents that is one
/// (`key_of`), within a dozen steps.
fn owner(mut e: Entity, parents: &Query<&ChildOf>, marks: &Marks) -> Option<Key> {
    for _ in 0..12 {
        if let Some(k) = key_of(e, marks) {
            return Some(k);
        }
        e = parents.get(e).ok()?.parent();
    }
    None
}

/// How far along the pointer's ray (from `origin` along unit `dir`) the terrain is, within
/// PICK_RANGE: the arena's terrain (`Arena::ray_terrain`; the flat floor's ground is its terrain),
/// else the flat test floor's plane. Things beyond it aren't picked.
fn terrain_hit(origin: Vec3, dir: Vec3) -> f32 {
    match world::arena() {
        Some(a) => a.ray_terrain(origin, dir, PICK_RANGE),
        None if dir.y < -1e-4 => Some((GROUND - origin.y) / dir.y).filter(|t| *t > 0.0),
        None => None,
    }
    .unwrap_or(PICK_RANGE)
}

/// The terrain's height at (x, z): the arena's terrain under it (looked for from far above), else
/// the flat test floor's. A thing's ground where there's no floor a step over its base (`ground_of`).
fn terrain_y(x: f32, z: f32) -> f32 {
    /// From how high (m) the terrain is looked for: above every level's (the demo's).
    const ABOVE: f32 = 2000.0;
    world::arena().and_then(|a| a.ray_terrain(Vec3::new(x, ABOVE, z), Vec3::NEG_Y, ABOVE * 2.0)).map_or(GROUND, |t| ABOVE - t)
}

impl Things<'_, '_> {
    /// The listing of placed thing `id`.
    fn listing(&self, id: u32) -> Option<&Placement> {
        self.placements.get(id)
    }

    /// Level object `i`: its root, its placement's marks, and whether it's shown (its root isn't
    /// hidden: a level object's root is a top entity, so that's what's drawn, as of this frame's edits).
    fn level(&self, i: u32) -> Option<(Entity, Placed, bool)> {
        self.levels.iter().find(|(_, l, _, _)| l.0 == i).map(|(e, _, p, v)| (e, *p, *v != Visibility::Hidden))
    }

    /// Level object `i` shown or hidden.
    fn show_level(&mut self, i: u32, shown: bool) {
        if let Some((_, _, _, mut v)) = self.levels.iter_mut().find(|(_, l, _, _)| l.0 == i) {
            *v = if shown { Visibility::Inherited } else { Visibility::Hidden };
        }
    }

    /// The root of a thing in the world (an NPC has none of its own: None).
    fn root(&self, key: Key) -> Option<Entity> {
        match key {
            Key::Placed(id) => self.listing(id).filter(|p| !matches!(p.thing, Thing::Npc { .. })).and_then(|p| p.entity),
            Key::Level(i) => self.level(i).map(|l| l.0),
            Key::Switch { door, back } => self.switches.iter().find(|(_, s)| (s.door, s.back) == (door, back)).map(|(e, _)| e),
        }
    }

    /// How much further than DUPLICATE_OFFSET the duplicate of `key` goes (m): a hummer's (#662, a level's or a placed one) longest
    /// side seen from above, its collision's box (`Vehicle::hull`: 5.85 m on the real one), so the copy is clear of it whichever way
    /// it's turned (a metre away the two collisions were one inside the other, and the one driven climbed onto the other). A ship's
    /// length for a ship (#1016). Nothing
    /// for anything else, as before. **The demo's own** (the game has no editor).
    fn clearance(&self, key: Key) -> f32 {
        if let Some(ship) = self.ship(key) {
            return ship.long();
        }
        let object = match key {
            Key::Level(i) => Some(i),
            Key::Placed(_) => self.root(key).and_then(|e| self.in_arena.get(e).ok()).map(|c| c.object),
            Key::Switch { .. } => None,
        };
        object.and_then(|o| self.usables.as_ref()?.vehicles().find(|v| v.object as u32 == o).map(|v| (v.hull.hi - v.hull.lo).xz().max_element()))
            .unwrap_or(0.0)
    }

    /// The NPC that placed thing `id` is (its place in `Squad`).
    fn npc(&self, id: u32) -> Option<usize> {
        let Some(Thing::Npc { id: n, .. }) = self.listing(id).map(|p| &p.thing) else { return None };
        self.squad.0.iter().position(|m| m.npc.is_some_and(|x| x.id == *n))
    }

    /// The ship that `key` is (#1016), if it is one.
    fn ship(&self, key: Key) -> Option<super::ship_kit::Model> {
        let Key::Placed(id) = key else { return None };
        self.listing(id).and_then(|p| super::placed_ships::ship_of(&p.thing))
    }

    /// What is wrong with the ground that ship `key` stands on (`ships::Stand::faults`), if anything is.
    fn fault(&self, key: Key) -> Option<String> {
        self.ship(key).and_then(|_| self.root(key)).and_then(|e| self.ships.get(e).ok()).and_then(|s| s.fault.clone())
    }

    /// The light of placed thing `key` (#705, play_editor_indoor.rs `LightUse`): a piece of scenery's or
    /// an object's but an effect's (which has no model of its own to light) and a ship's (#1016: its rooms have
    /// their own); None for the rest and for
    /// a level's own object.
    fn light_of(&self, key: Key) -> Option<LightUse> {
        let Key::Placed(id) = key else { return None };
        match self.listing(id).map(|p| &p.thing) {
            Some(Thing::Object { kind, .. }) if kind.is_effect() || kind.ship().is_some() => None,
            Some(t) => t.light(),
            None => None,
        }
    }

    /// Placed thing `key`'s light switched to `to` (#705): its listing's, which play_editor_indoor.rs
    /// `relight` draws it by from the next frame. Why not, if it's gone or has none.
    fn set_light(&mut self, key: Key, to: LightUse) -> Result<(), String> {
        match key {
            Key::Placed(id) if self.light_of(key).is_some() && self.placements.set_light(id, to) => Ok(()),
            Key::Placed(id) if self.listing(id).is_none() => Err("it's gone".into()),
            _ => Err("it has no light of its own".into()),
        }
    }

    /// How placed door `key` opens (#1001, #725), or the door that `key` is a switch of: Some for a piece of
    /// scenery that can open (`Lists::door`), None for anything else (a level's own door is the door
    /// machinery's).
    fn door_of(&self, key: Key) -> Option<DoorSet> {
        let Key::Placed(id) = key.door() else { return None };
        match self.listing(id).map(|p| &p.thing) {
            Some(Thing::Scenery { zone, kind, door, .. }) if self.pieces.door(zone, *kind).is_some() => Some(*door),
            _ => None,
        }
    }

    /// Whether the leaves of placed door `key` (or of the door it's a switch of) stand in two halves (#725,
    /// `DoorRig::halves`): one of them can open alone.
    fn halves(&self, key: Key) -> bool {
        let Key::Placed(id) = key.door() else { return false };
        match self.listing(id).map(|p| &p.thing) {
            Some(Thing::Scenery { zone, kind, .. }) => self.pieces.door(zone, *kind).and_then(|p| p.rig.as_ref()).is_some_and(|r| r.halves()),
            _ => false,
        }
    }

    /// Placed door `key` (or the door it's a switch of) set to open as `to` says (#1001, #725): its listing's,
    /// which play_testscenery.rs makes it by from the next frame, and play_door_switches.rs its switches. Why
    /// not, if it's gone.
    fn set_door(&mut self, key: Key, to: DoorSet) -> Result<(), String> {
        match key.door() {
            Key::Placed(id) if self.placements.set_door(id, to) => Ok(()),
            _ => Err("it's gone".into()),
        }
    }

    /// Whether placed door `id` has a switch before it and one behind it (#725): one that opens with a switch,
    /// but for those that were deleted. By its listing, as play_door_switches.rs `hang` puts them up: one just
    /// brought back is there a frame later.
    fn has_switches(&self, id: u32) -> [bool; 2] {
        let set = self.door_of(Key::Placed(id)).filter(|s| s.how.manual());
        [0, 1].map(|k| set.is_some_and(|s| s.switches[k] != SwitchAt::Off))
    }

    /// The gun placed thing `key` was given (#629): Some(Some(key)) a gun of a `Game::weapons` key,
    /// Some(None) its type's own, None for what isn't an NPC.
    fn gun_of(&self, key: Key) -> Option<Option<u32>> {
        let Key::Placed(id) = key else { return None };
        match self.listing(id).map(|p| &p.thing) {
            Some(Thing::Npc { weapon, .. }) => Some(*weapon),
            _ => None,
        }
    }

    /// Why NPC `key` can't be given a gun (#629), if it can't: a dead one's body isn't given one (its gun
    /// is a pickup it dropped).
    fn gun_refusal(&self, key: Key) -> Option<&'static str> {
        let Key::Placed(id) = key else { return None };
        self.npc(id).filter(|i| self.squad.0[*i].dead).map(|_| "a dead NPC's body isn't given one")
    }

    /// The label of the gun the NPC `key` is holding now (its body's, `Player::weapon`'s slot), if it
    /// has a body.
    fn held_gun(&self, key: Key) -> Option<String> {
        let Key::Placed(id) = key else { return None };
        let m = &self.squad.0[self.npc(id)?];
        m.loaded.as_ref().and_then(|l| l.weapons.get(m.weapon)).map(|w| w.def.label.clone())
    }

    /// NPC `key` given gun `gun` (#629; None: its type's own): its listing keeps it (an undo of its deletion
    /// or a copy holds it) and play_gun_choice.rs `give_guns` puts it in its hand this frame, after the
    /// selection's (or, if it's in the middle of a weapon switch, when that's done). Not a dead NPC's (its
    /// gun is dropped). The give is asked of `can_give` first, and nothing is kept (the listing, so no
    /// history step either: the caller's) unless it passes: the gun a hook names can lack a model that
    /// loads or a clip, and the selection can't wait for the give itself, which is made later in the frame.
    fn give(&mut self, key: Key, gun: Option<u32>, game: &Game) -> Result<(), String> {
        let Key::Placed(id) = key else { return Err("only an NPC holds one".into()) };
        let i = self.npc(id).ok_or("it's gone")?;
        let n = self.squad.0[i].npc.map(|n| n.id).ok_or("it's no NPC")?;
        if let Some(why) = self.gun_refusal(key) {
            return Err(why.into());
        }
        super::gun_choice::can_give(game, &self.squad.0[i], gun)?;
        self.placements.set_gun(n, gun);
        self.guns.give(super::gun_choice::Holder::Npc(n), gun);
        Ok(())
    }

    /// Whether it's on the map to be edited: a placed thing still here (an NPC alive or dead), a level
    /// object shown, a switch its door has (`has_switches`).
    fn here(&self, key: Key) -> bool {
        match key {
            Key::Switch { door, back } => self.here(Key::Placed(door)) && self.has_switches(door)[back as usize],
            Key::Placed(id) => self.listing(id).is_some_and(|p| p.now != Now::Gone)
                && (self.npc(id).is_some() || self.root(key).is_some_and(|e| self.transforms.contains(e))),
            Key::Level(i) => self.level(i).is_some_and(|l| l.2),
        }
    }

    /// Its pose now: its root's Transform (a root is a top entity: its Transform is the world's), an
    /// NPC's feet turned its yaw.
    fn pose(&self, key: Key) -> Option<Transform> {
        if let Key::Placed(id) = key {
            if let Some(i) = self.npc(id) {
                let m = &self.squad.0[i];
                return Some(Transform::from_translation(m.position + Vec3::Y * GROUND).with_rotation(Quat::from_rotation_y(m.yaw)));
            }
        }
        self.root(key).and_then(|e| self.transforms.get(e).ok()).copied()
    }

    /// How it keeps to the ground (`Class`): a level's pickup or gun loose, its other objects solid;
    /// a placed thing by what it is (`class_of`); a door's switch solid.
    fn class(&self, key: Key) -> Class {
        let loose = |tag: u32| tag == h("inventory-object") || tag == h("weapon-object");
        match key {
            Key::Level(i) if self.level(i).is_some_and(|l| loose(l.1.tag)) => Class::Loose,
            Key::Level(_) | Key::Switch { .. } => Class::Solid,
            Key::Placed(id) => self.listing(id).map_or(Class::Solid, |p| class_of(&p.thing)),
        }
    }

    /// The ground's height under (x, z) for it, the floor looked for from `base` (`Things::base`) with
    /// the reach of a thing moved across (`reach`: a step; none for a light in the air): where a move, a
    /// drag or a move to a place takes it, and where it is for all but a light at the ground
    /// (`ground_here`).
    fn ground(&self, key: Key, x: f32, z: f32, base: f32) -> f32 {
        self.ground_by(key, reach(self.class(key), self.in_air(key), true), x, z, base)
    }

    /// The ground's height under it where it is (`pose`): what its height is over, what End drops it
    /// to, where its ring is drawn. As `ground`, but a light's is the floor at or under its middle, in
    /// the air or not (`reach`: no step where it is).
    fn ground_here(&self, key: Key, pose: &Transform) -> f32 {
        let t = pose.translation;
        self.ground_by(key, reach(self.class(key), self.in_air(key), false), t.x, t.z, self.base(key, pose))
    }

    /// The ground's height under (x, z) for it taken `by` m up (down, under 0) from where its base was
    /// (`base`): a step up or down (`edit`), a drag up and down (`drag_ground`). The floor
    /// looked for from where `raised` says: where its base goes, a light's from its middle where that's
    /// higher and, on its way up, with no reach.
    fn ground_raised(&self, key: Key, x: f32, z: f32, base: f32, by: f32) -> f32 {
        let (air, base) = raised(self.class(key), self.in_air(key), base, by);
        self.ground_by(key, reach(self.class(key), air, false), x, z, base)
    }

    /// The ground's height under (x, z) for it, the floor looked for from `reach` over `base`:
    /// `ground_of` for its class, its own faces left out (`own`: a level object's, a turret's with its
    /// stand's; a placed piece's, turret's and stand's by the arena's numbers, `InArena`, #622, #623);
    /// the terrain for a placed thing that is solid with no collision in the arena (a piece with none).
    /// A door's switch's is where whoever uses it stands, before its panel (#725, `door_switches::STANDS`):
    /// under the panel itself may be the foot of the gate's post it hangs on, 0.36 m over the ground.
    fn ground_by(&self, key: Key, reach: f32, x: f32, z: f32, base: f32) -> f32 {
        let own = self.own(key);
        let out = self.pose(key).filter(|_| matches!(key, Key::Switch { .. })).map_or(Vec3::ZERO, |p| p.rotation * Vec3::Z * super::door_switches::STANDS);
        let (x, z) = (x + out.x, z + out.z);
        match (self.class(key), key) {
            (Class::Solid, Key::Placed(_)) if own.is_empty() => terrain_y(x, z),
            (class, _) => ground_of(class, reach, &own, x, z, base),
        }
    }

    /// The objects whose faces are its own, which `ground_of` leaves out: a level object's number, a
    /// turret's with its stand's (`level_stand`); a placed thing's arena numbers (`InArena` on its root
    /// and its stands': a piece's, #622; a turret's and its stand's, #623; a door's switch's, #725); none
    /// for the rest.
    fn own(&self, key: Key) -> Vec<u32> {
        match key {
            Key::Level(i) => std::iter::once(i).chain(self.level_stand(i)).collect(),
            Key::Placed(_) | Key::Switch { .. } => self.root(key).map_or(vec![], |e| {
                std::iter::once(e).chain(self.stands_of(e)).filter_map(|r| self.in_arena.get(r).ok()).map(|c| c.object).collect()
            }),
        }
    }

    /// The stands put down under the placed turret whose root is `root` (#614: the object tool's "Human
    /// turret on its stand", `StandUnder`): they share its pose (play_testtools.rs `place`), and move
    /// and go with it (#623).
    fn stands_of(&self, root: Entity) -> Vec<Entity> {
        self.stands.iter().filter(|(_, s)| s.0 == root).map(|(e, _)| e).collect()
    }

    /// The level's stand under level turret `i` (#614): e05, e16, m03_b and m08_b put each human turret
    /// on a base of its own, a `HUMAN_TURRET_STAND` game object at the turret-object's position
    /// (`STAND_SLACK`; turned as the turret on e05 and m08_b, unturned on e16 and m03_b). The selection
    /// moves, turns and deletes the two as one (#623). None for any other object, and for a turret with
    /// none (the Shrike turrets').
    fn level_stand(&self, i: u32) -> Option<u32> {
        stand_under(&self.map.0.as_ref()?.objects, i as usize).map(|s| s as u32)
    }

    /// What a pick of `key` selects: a level's stand under a turret that's on the map, its turret (the
    /// two move as one, #623, as a click on a placed stand picks its turret, `key_of`); else `key`.
    fn pair(&self, key: Key) -> Key {
        let Key::Level(s) = key else { return key };
        let Some(objects) = self.map.0.as_ref().map(|l| &l.objects) else { return key };
        turret_over(objects, s as usize).map(|t| t as u32).filter(|&t| self.here(Key::Level(t))).map_or(key, Key::Level)
    }

    /// Level turret `i` taken off the map (`away`: `delete`) or put back (`restore`), #623: while it's
    /// away it's alive no more (`Turret::alive`), so its AI, its slew, its lock, the contacts' list and a
    /// console's take-over leave it, as they leave a dead one, and nothing pays for it; back, it's alive
    /// again unless its hit points ran out (`Arena::is_dead`). Nothing for an object that isn't a turret.
    fn turret_away(&mut self, i: u32, away: bool) {
        let Some(e) = self.root(Key::Level(i)) else { return };
        if let Ok(mut t) = self.turrets.get_mut(e) {
            let dead = t.breakable.zip(world::arena()).is_some_and(|(b, a)| a.is_dead(b));
            t.alive = !away && !dead;
        }
    }

    /// The height the floor under it is looked for from: a placed object's or piece's lowest point
    /// (`listed_base`: its listing's place, moved with it, a door's its lift under it), as far up as
    /// it's set into the ground (#769, `Placement::sunk`: where it would stand on it, so the floor
    /// it's set into is still its ground however deep, not the one under that or the terrain); a level
    /// object's (but a pickup's or a gun's)
    /// the foot of its drawn box at `pose` (`Things::foot`; its origin if it has none drawn); else its
    /// origin (an NPC's feet, a loose object's, which lies low; a light's middle at `pose`, its lowest
    /// point, not its listing's, which a drag moves only as it ends: #189's review, its selection's "m
    /// up" off by what the drag had climbed).
    fn base(&self, key: Key, pose: &Transform) -> f32 {
        match (self.class(key), key) {
            (Class::Hung | Class::Solid, Key::Placed(id)) => self.listing(id).map_or(pose.translation.y, listed_base),
            (Class::Solid, Key::Level(_)) => self.foot(key, pose).unwrap_or(pose.translation.y),
            _ => pose.translation.y,
        }
    }

    /// How high its origin is over the ground under it now (m).
    fn over(&self, key: Key, pose: &Transform) -> f32 {
        pose.translation.y - self.ground_here(key, pose)
    }

    /// The least its origin goes over the ground (m), a move down's stop: a placed object's or piece's
    /// lift over its lowest point (`listed_rest`: a door's, #1001, under 0 for one sunk into the
    /// ground), which Alt takes it past, under the ground
    /// (#769: `sinks`); 0 for an NPC (its feet), a loose object (it's seated on the ground as it's put
    /// down, `PutDown`), a light (its middle is its lowest point) and a door's switch (its origin is at the
    /// foot of its wall, #725); none for a level object, which
    /// goes into the floor if it's moved down so (End stands it on the floor again: `Op::Drop`).
    fn rest(&self, key: Key, pose: &Transform) -> Option<f32> {
        match (self.class(key), key) {
            (Class::Hung | Class::Solid, Key::Placed(id)) => Some(self.listing(id).map_or(0.0, |p| listed_rest(p, pose.translation.y))),
            (Class::Solid, Key::Level(_)) => None,
            _ => Some(0.0),
        }
    }

    /// Whether Alt takes it under the ground (#769, the product owner's: a half-buried rock, a crate set
    /// into the floor): a placed thing that hangs or is solid but a hummer (`sinks`: a piece of scenery, a
    /// breakable, a turret, a stand, an effect that stays), whose stop (`rest`) it passes. Not an NPC, a
    /// loose object, a light or a hummer, which keep to the ground with Alt as without, nor a level's
    /// object, which has no stop.
    fn sinks(&self, key: Key) -> bool {
        match key {
            Key::Placed(id) => self.listing(id).is_some_and(|p| sinks(&p.thing)),
            Key::Level(_) | Key::Switch { .. } => false,
        }
    }

    /// How far (m) under its ground its lowest point is set (#769, its listing's `Placement::sunk`): 0
    /// for what doesn't sink (`sinks`).
    fn sunk(&self, key: Key) -> f32 {
        match key {
            Key::Placed(id) if self.sinks(key) => self.listing(id).map_or(0.0, |p| p.sunk),
            _ => 0.0,
        }
    }

    /// What a move up or down keeps it to at `pose` (`UpDown`): its stop, whether it sinks and how far
    /// it's set into the ground (#769).
    fn up_down(&self, key: Key, pose: &Transform) -> UpDown {
        UpDown { rest: self.rest(key, pose), sinks: self.sinks(key), sunk: self.sunk(key), placed: !matches!(key, Key::Level(_)) }
    }

    /// The bounds of its drawn meshes (their `Aabb`s) in its root's frame, as last drawn, a turret's
    /// stand's with its own (a placed one's, `StandUnder`; a level's, `level_stand`, #623): what its
    /// outline and its foot are measured from. None for an NPC (no root of its own) and one with
    /// nothing drawn.
    fn bounds(&self, key: Key) -> Option<(Vec3, Vec3)> {
        let root = self.root(key)?;
        let frame = self.globals.get(root).ok()?.affine().inverse();
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        let mut stack = vec![root];
        stack.extend(self.stands_of(root));
        if let Key::Level(i) = key {
            stack.extend(self.level_stand(i).and_then(|s| self.root(Key::Level(s))));
        }
        while let Some(e) = stack.pop() {
            if let Ok((g, b)) = self.boxes.get(e) {
                let (c, half) = (Vec3::from(b.center), Vec3::from(b.half_extents));
                for n in 0..8 {
                    let v = frame.transform_point3(g.transform_point(c + half * corner(n)));
                    (lo, hi) = (lo.min(v), hi.max(v));
                }
            }
            if let Ok(kids) = self.children.get(e) {
                stack.extend(kids.iter());
            }
        }
        (lo.x <= hi.x).then_some((lo, hi))
    }

    /// The height of the lowest corner of its drawn box (`bounds`) put at `pose`: a level object's
    /// foot, what it stands on the floor by (`base`).
    fn foot(&self, key: Key, pose: &Transform) -> Option<f32> {
        let (lo, hi) = self.bounds(key)?;
        (0..8).map(|n| pose.transform_point((lo + hi) * 0.5 + (hi - lo) * 0.5 * corner(n)).y).reduce(f32::min)
    }

    /// Whether it hangs in the air: a placed breakable, piece or turret as its listing has it. A loose
    /// object put in the air falls (it's never in the air for the edits), an NPC stands, and a level
    /// object and a door's switch keep their height over the floor under them.
    fn in_air(&self, key: Key) -> bool {
        match (self.class(key), key) {
            (Class::Hung | Class::Solid | Class::Light, Key::Placed(id)) => self.listing(id).is_some_and(|p| p.air),
            _ => false,
        }
    }

    /// The way it's turned (rad, about the vertical): a placed thing's listing's (an NPC's yaw), a
    /// level object's or a switch's root's.
    fn yaw(&self, key: Key, pose: &Transform) -> f32 {
        match key {
            Key::Placed(id) if self.npc(id).is_some() => yaw_of(pose),
            Key::Placed(id) => self.listing(id).map_or(yaw_of(pose), |p| p.yaw),
            Key::Level(_) | Key::Switch { .. } => yaw_of(pose),
        }
    }

    /// Why it can't be moved, turned or deleted, if it can't: what's gone; of the level's own objects, one
    /// that has broken (it stays where it broke, as #553's `Arena::move_object` keeps it). A door, a
    /// console and a wall panel are moved with what the level keeps for them (#624, `follow::Follow`), a
    /// liquid with its volume (#625). In a few words, what it is and what would stay behind (in
    /// brackets): they follow "can't move: " on one line of the panel's notes (`notes`).
    fn locked(&self, key: Key) -> Option<String> {
        match key {
            Key::Placed(id) => match self.listing(id) {
                None => Some("it's gone".into()),
                Some(p) if p.now == Now::Gone || !self.here(key) => Some("it's gone".into()),
                Some(_) => None,
            },
            Key::Switch { .. } => (!self.here(key)).then(|| "it's gone".into()),
            Key::Level(i) => {
                if self.level(i).is_none() {
                    return Some("it's gone".into());
                }
                world::arena().is_some_and(|a| a.breakable(i as usize).is_some_and(|b| a.is_broken(b))).then(|| BROKEN.into())
            }
        }
    }

    /// Level object `i` put at `to` with its collision, as play_moving.rs `move_placed` puts one
    /// (#553): made movable at its placement in the level (`Arena::movable`; one with no collision
    /// has its model moved alone, a liquid its volume too, #625) and moved (`Arena::move_object`), its record
    /// moved if it has hit points (`Scenery::moved`), its root put there, and what the level keeps for
    /// it elsewhere with it (#624, `follow::Follow`: a door's triggers, a console's use point, the
    /// lamps and effects hung on it; BF_TOOLS_LOG says what with `say`, not a drag's frame). A turret's
    /// stand (`level_stand`) with it, where the level has it from the turret (#623): its placement
    /// moved as the turret's is (`to` x the turret's placement's inverse x the stand's). The stand is
    /// looked at first, so a move that fails moves nothing (#623's review): one with no root (gone, as
    /// one that broke may be) is no stand, and the turret moves alone.
    fn move_level(&mut self, i: u32, to: Transform, say: bool) -> Result<(), String> {
        let rest = self.level_rest(i)?;
        let stand = match self.level_stand(i).filter(|&s| self.root(Key::Level(s)).is_some()) {
            Some(s) => Some((s, self.level_rest(s)?)),
            None => None,
        };
        self.move_one(i, rest, to, say)?;
        if let Some((s, stand)) = stand {
            let mut at = Transform::from_matrix(to.compute_matrix() * rest.inverse() * stand);
            at.scale = self.pose(Key::Level(s)).map_or(at.scale, |p| p.scale);
            self.move_one(s, stand, at, say)?;
        }
        Ok(())
    }

    /// Level object `i`'s placement in the level (its transform there).
    fn level_rest(&self, i: u32) -> Result<Mat4, String> {
        self.map.0.as_ref().and_then(|l| l.objects.get(i as usize)).map(|o| o.transform).ok_or_else(|| "it isn't the level's".to_string())
    }

    /// `move_level` of one level object, `rest` its placement in the level: what follows it moved as it
    /// is from there (`by`, its scale left out: `follow::rigid`). Nothing moves if its root is gone.
    fn move_one(&mut self, i: u32, rest: Mat4, to: Transform, say: bool) -> Result<(), String> {
        let e = self.root(Key::Level(i)).ok_or("it's gone")?;
        // (a change of the map's, saved with it: #188)
        self.edits.moved.insert(i);
        if let Some(a) = world::arena() {
            match a.movable(i, rest) {
                Ok(()) => {
                    a.move_object(i, to.compute_matrix());
                }
                Err(world::Unmovable::NoCollision) => {}
            }
            if let Some(b) = a.breakable(i as usize) {
                self.scenery.moved(b, to);
            }
        }
        if let Ok(mut t) = self.transforms.get_mut(e) {
            (t.translation, t.rotation) = (to.translation, to.rotation);
        }
        let by = Mat4::from_rotation_translation(to.rotation, to.translation) * follow::rigid(rest).inverse();
        self.follow.moved(i, by, &mut self.transforms, self.usables.as_deref_mut(), say);
        Ok(())
    }

    /// Puts it at `to` from `was` (in the air or not, set into the ground or not: `lie`): an NPC stood
    /// there facing its way, a level object moved with its collision (`move_level`, a turret's stand with
    /// it), a placed one's root moved with a turret's stands (they share its pose), the collision of each
    /// with it if the arena holds it (a piece's, a turret's, a stand's: `move_collision`, #622, #623) and
    /// a placed turret's use point (`Usables::turret_moved`); unless it's a drag's frame (`live`), a loose
    /// object put down there (`PutDown`: it lies there, or falls) and Home's shelf told, a placed
    /// breakable's, turret's or stand's record (and a breakable's box) moved (`Scenery::moved`), and its
    /// listing (`Placements::moved`) moved and turned as much as it was, with how far it's under the
    /// ground if it sinks (#769: `Things::sinks`; an NPC's: where it stands). A door's switch (#725) is put
    /// there by its door's listing, a drag's frames too (`setting_of`), and its root, which play_door_switches.rs
    /// `hang` takes the collision and the use point after.
    fn put(&mut self, key: Key, was: Transform, to: Transform, lie: Lie, live: bool) -> Result<(), String> {
        if let Some(why) = self.locked(key) {
            return Err(why);
        }
        let (loose, air) = (self.class(key) == Class::Loose, lie.air);
        let id = match key {
            Key::Switch { door, back } => {
                let (Some(at), Some(p)) = (self.pose(Key::Placed(door)), self.listing(door)) else { return Err("its door is gone".into()) };
                let (Some(mut set), stands) = (p.thing.door(), p.stands()) else { return Err("its door is gone".into()) };
                set.switches[back as usize] = setting_of(&at, stands, &to);
                self.placements.set_door(door, set);
                if let Some(mut t) = self.root(key).and_then(|e| self.transforms.get_mut(e).ok()) {
                    (t.translation, t.rotation) = (to.translation, to.rotation);
                }
                return Ok(());
            }
            Key::Level(i) => {
                self.move_level(i, to, !live)?;
                if let (false, true, Some(e)) = (live, loose, self.root(key)) {
                    self.commands.entity(e).insert(super::pickups::PutDown { air });
                }
                return Ok(());
            }
            Key::Placed(id) => id,
        };
        if let Some(i) = self.npc(id) {
            let m = &mut self.squad.0[i];
            if m.dead {
                return Err("a dead NPC's body isn't moved".into());
            }
            let yaw = yaw_of(&to);
            super::testtools::teleport(m, to.translation, yaw);
            m.face_yaw = Some(yaw);
            if let Some(n) = m.npc.as_mut() {
                n.face = yaw;
            }
            if !live {
                self.placements.moved(id, to.translation, yaw, false, 0.0);
            }
            return Ok(());
        }
        let e = self.root(key).ok_or("it's gone")?;
        let by = self.transforms.get(e).map_or(Vec3::ZERO, |t| to.translation - t.translation);
        // (the root and a turret's stands, each one's collision with it, a drag's frames too, as a level
        // object's: #622, #623)
        let roots: Vec<Entity> = std::iter::once(e).chain(self.stands_of(e)).collect();
        for &r in &roots {
            if let Ok(mut t) = self.transforms.get_mut(r) {
                (t.translation, t.rotation) = (to.translation, to.rotation);
            }
            if let Ok(&c) = self.in_arena.get(r) {
                move_collision(c, &to);
            }
        }
        // (a placed turret's use point with it, #623)
        if let (Ok(t), Some(u)) = (self.turrets.get(e), self.usables.as_mut()) {
            u.turret_moved(t.name, by);
        }
        if live {
            return Ok(());
        }
        match self.class(key) {
            Class::Loose => {
                self.commands.entity(e).insert(super::pickups::PutDown { air });
                self.shelf.moved(id, to, air);
            }
            // (a breakable's record, a turret's and its stands', #623: its hits, its blasts and its break
            // where it is)
            Class::Hung | Class::Solid => {
                for &r in &roots {
                    if let Some(b) = self.scenery.index_of(r) {
                        self.scenery.moved(b, to);
                    }
                }
            }
            Class::Npc | Class::Light | Class::Ship => {}
        }
        if let Some(p) = self.listing(id) {
            let (at, yaw) = (p.at + to.translation - was.translation, wrap_angle(p.yaw + yaw_of(&to) - yaw_of(&was)));
            let sunk = if self.sinks(key) { lie.sunk } else { 0.0 };
            self.placements.moved(id, at, yaw, air, sunk);
        }
        Ok(())
    }

    /// A placed thing's listing as it is now, what the undo of its deletion makes it again from: a
    /// loose object's place where it lies on the ground (it may have fallen or been knocked since it
    /// was put), an NPC's where it stands and the way it faces (it may have walked).
    fn record(&self, key: Key) -> Option<Placement> {
        let Key::Placed(id) = key else { return None };
        let mut p = self.listing(id)?.clone();
        let pose = self.pose(key)?;
        let t = pose.translation;
        match self.class(key) {
            Class::Npc => (p.at, p.yaw, p.air) = (t, yaw_of(&pose), false),
            Class::Loose => (p.at, p.air) = (Vec3::new(t.x, self.ground(key, t.x, t.z, t.y), t.z), false),
            Class::Hung | Class::Solid | Class::Light | Class::Ship => {}
        }
        Some(p)
    }

    /// Takes it off the map: an NPC by the NPC tool (`Asks::remove_npcs`), a placed object's or piece's
    /// root despawned with a turret's stands (a pickup off Home's shelf; a breakable's, turret's or
    /// stand's record off the breakables, `Scenery::take_off`, a turret's and a stand's gone as a
    /// destroyer-trigger takes one, `Arena::set_gone`; a piece's, turret's or stand's collision out of the
    /// arena, `Arena::take_out`; a turret's usable off the list, `Usables::remove_turret`) and struck off
    /// `Placements`; a level object put PARK_DEPTH m under where it is with its collision (`move_level`,
    /// a turret's stand with it) and hidden (a loose one's body is still then, play_pickups.rs `physics`
    /// skipping a hidden one, and its pickup spot follows it down there, out of every reach), a turret
    /// alive no more while it's away (`turret_away`). Its listing (a placed thing's, `record`), where
    /// it was, and whether a level turret's stand went with it shown (`Step::Remove::stand`: what
    /// `restore` shows again). A door goes with its switches, whose place its listing has (#725); one of
    /// those alone is its door's setting (`edit`).
    fn delete(&mut self, key: Key) -> Result<(Option<Placement>, Transform, bool), String> {
        if let Some(why) = self.locked(key) {
            return Err(why);
        }
        let pose = self.pose(key).ok_or("it's gone")?;
        let id = match key {
            Key::Level(i) => {
                let away = Transform { translation: pose.translation - Vec3::Y * PARK_DEPTH, ..pose };
                // (its stand shown now: one hidden, as one that broke, is left hidden by the undo)
                let stand = self.level_stand(i).and_then(|s| self.level(s)).is_some_and(|l| l.2);
                self.move_level(i, away, true)?;
                self.show_level(i, false);
                if let Some(s) = self.level_stand(i) {
                    self.show_level(s, false);
                }
                self.turret_away(i, true);
                self.edits.deleted.insert(i);
                return Ok((None, pose, stand));
            }
            Key::Switch { .. } => return Err("it goes with its door".into()),
            Key::Placed(id) => id,
        };
        let record = self.record(key).ok_or("it's gone")?;
        match &record.thing {
            Thing::Npc { id: n, .. } => self.asks.remove_npcs.push(*n),
            thing => {
                let e = self.root(key).ok_or("it's gone")?;
                if let Thing::Object { kind: Kind::Pickup(_), .. } = thing {
                    self.shelf.forget(id);
                }
                if let (Ok(t), Some(u)) = (self.turrets.get(e), self.usables.as_mut()) {
                    u.remove_turret(t.name);
                }
                // (a hummer's usable, by its arena number, #662: its undo makes a new one)
                if let (Thing::Object { kind: Kind::Vehicle(_), .. }, Ok(c), Some(u)) = (thing, self.in_arena.get(e), self.usables.as_mut()) {
                    u.remove_vehicle(c.object as usize);
                }
                // (the root and a turret's stands: each one's record off the scenery's list, a turret's, a
                // stand's and a hummer's gone (#623, #662), and its collision out of the arena (its undo puts new
                // ones in, #622))
                let gone = matches!(thing, Thing::Object { kind: Kind::Turret(_) | Kind::Stand(_) | Kind::OnStand(_) | Kind::Vehicle(_), .. });
                let arena = world::arena();
                for r in std::iter::once(e).chain(self.stands_of(e)) {
                    if let Some(b) = self.scenery.index_of(r) {
                        self.scenery.take_off(b);
                        if let Some(a) = arena.as_ref().filter(|_| gone) {
                            a.set_gone(b);
                        }
                    }
                    if let (Ok(c), Some(a)) = (self.in_arena.get(r), arena.as_ref()) {
                        a.take_out(c.object);
                    }
                    self.commands.entity(r).despawn();
                }
            }
        }
        self.placements.take(id);
        Ok((Some(record), pose, false))
    }

    /// A deleted level object put back where it was (`pose`): shown, its collision with it (a turret's
    /// stand with it, shown again if it was at the deletion, `stand`; and the turret alive again:
    /// `turret_away`), a loose one put down there (`PutDown`).
    fn restore(&mut self, i: u32, pose: Transform, stand: bool) -> Result<(), String> {
        let e = self.root(Key::Level(i)).ok_or("it's gone")?;
        self.move_level(i, pose, true)?;
        self.show_level(i, true);
        self.edits.deleted.remove(&i);
        if let Some(s) = self.level_stand(i).filter(|_| stand) {
            self.show_level(s, true);
        }
        self.turret_away(i, false);
        if self.class(Key::Level(i)) == Class::Loose {
            self.commands.entity(e).insert(super::pickups::PutDown { air: false });
        }
        Ok(())
    }

    /// Asks its tool to make a placed thing (see `Asks`) at `at` turned `yaw`: again, under its own
    /// number (`same`), or as a copy under the number given; set `sunk` m into the ground (#769: its
    /// listing told first, `Placements::sink_next`, so the tool that makes it at `at`, as it makes any,
    /// lists it so).
    fn remake(&mut self, id: u32, thing: &Thing, at: Vec3, yaw: f32, air: bool, sunk: f32, same: bool) {
        self.placements.sink_next(id, sunk);
        self.asks.remake.push(Remake { id, thing: thing.clone(), at, yaw, air, same });
    }

    /// What a copy of it is (`Clip`) and where its original's lowest point is (a door's piece's its
    /// lift under its origin, #1001): a
    /// placed thing's from its listing; a level object's pickup, gun or breakable as the object tool's
    /// entry of its type, if it has one, from its foot (`Things::base`), a hummer or a chopper as the object tool's
    /// (#662, #824: drivable or flyable, ahead of the scenery tool's static piece of it), and a turret the same way (#623:
    /// the object tool's "Human turret on its stand" for one on a stand, `level_stand`, with the
    /// turret's team); a level object that is static scenery (#622: `testscenery::is_piece`, not a door)
    /// as the scenery tool's piece of its level and type, from its origin, turned as it is about the
    /// vertical. A level object's copy keeps its placement's light-usage (#705: `LightUse::of_usage`).
    /// Else why not: what no tool makes.
    fn copy_of(&self, key: Key, catalogue: &Catalogue, game: &Game, pieces: &super::testscenery::Lists) -> Result<(Clip, Vec3), String> {
        let pose = self.pose(key).ok_or("it's gone")?;
        match key {
            Key::Switch { door, .. } => Err(format!("copy its door (placed {door}): the copy has its own")),
            Key::Placed(_) => {
                let r = self.record(key).filter(|_| self.here(key)).ok_or("it's gone")?;
                let low = r.at - Vec3::Y * r.thing.lift();
                // (one set into the ground keeps its depth, under 0: #769, `Clip::sunk`)
                let height = if r.air { (low.y - self.ground(key, low.x, low.z, low.y)).max(0.0) } else if r.sunk > 0.0 { -r.sunk } else { 0.0 };
                Ok((Clip { thing: r.thing, yaw: r.yaw, air: r.air, height }, low))
            }
            Key::Level(i) => {
                let (_, p, _) = self.level(i).ok_or("it's gone")?;
                let kind = match p.tag {
                    t if t == h("inventory-object") => Kind::Pickup(p.kind),
                    t if t == h("weapon-object") => Kind::Weapon(p.kind),
                    t if t == H_TURRET_OBJECT && self.level_stand(i).is_some() => Kind::OnStand(p.kind),
                    t if t == H_TURRET_OBJECT => Kind::Turret(p.kind),
                    _ if p.kind == HUMMER || super::placed_vehicles::is_chopper(p.kind) => Kind::Vehicle(p.kind),
                    _ => Kind::Breakable(p.kind),
                };
                // (a turret's team, the level's: its placement's item-alignment, #475)
                let team = self.root(key).and_then(|e| self.turrets.get(e).ok()).and_then(|t| u8::try_from(t.team).ok());
                // (#705: its light, its placement's light-usage)
                let placement = self.map.0.as_ref().and_then(|l| l.objects.get(i as usize));
                let light = LightUse::of_usage(placement.map_or(0, |o| o.light_usage));
                let t = pose.translation;
                if let Some(label) = super::testtools::object_label(catalogue, kind) {
                    let at = Vec3::new(t.x, self.base(key, &pose), t.z);
                    return Ok((Clip { thing: Thing::Object { label, kind, team, light }, yaw: yaw_of(&pose), air: false, height: 0.0 }, at));
                }
                // (a turret on a stand of a type the object tool pairs with none: m03_b's two, h_fb6e2a46;
                // the tool's "Human turret on its stand" is e05's type, #614)
                if matches!(kind, Kind::OnStand(_)) {
                    return Err(format!("no tool makes a {} on its stand (the object tool's is e05's turret)", level_label(game, catalogue, &p)));
                }
                // (static scenery: the scenery tool's piece, which it makes from its level's archive)
                let zone = self.current.as_ref().map_or(String::new(), |m| m.0.clone());
                let door = self.doors.as_ref().is_some_and(|d| d.list.iter().any(|s| s.door.object == i));
                let archetype = placement.and_then(|o| o.archetype);
                match archetype.filter(|_| !door && super::testscenery::is_piece(pieces, game, &zone, p.tag, p.kind)) {
                    // (a level's own doors are left out above: a piece copied from one of the others is
                    // shut; its lowest point its type's lift under its origin, #1001, once the list is in)
                    Some(archetype) => {
                        let lift = pieces.lift(&zone, p.kind);
                        let thing = Thing::Scenery { zone, kind: p.kind, archetype, light, door: DoorSet::default(), lift };
                        let low = t - Vec3::Y * thing.lift();
                        Ok((Clip { thing, yaw: yaw_of(&pose), air: false, height: 0.0 }, low))
                    }
                    None => Err(format!("no tool makes a {} (the object tool's are pickups, guns and breakables, the scenery tool's static scenery)",
                                        level_label(game, catalogue, &p))),
                }
            }
        }
    }
}

/// A level object's type in words: the object tool's name for a vehicle of its type ("Hummer", #662:
/// the hummer's display name, h_f29aa5e9, has no string, and `Game::weapons` holds its entry too,
/// named by its hash, `h_f624d98a`, as weapon.rs `parse_weapons` reads every objecttypes entry; the
/// selection had shown that), else its item's or weapon's name, else its type's display name
/// (`ObjectType::display`: e34's "console"), else the object tool's name for a breakable of its type
/// ("Supply crate", play_testtools.rs `object_label`), else its type's hash (most of the scenery has
/// no name).
fn level_label(game: &Game, catalogue: &Catalogue, p: &Placed) -> String {
    let display = || game.object_types.get(&p.kind).map(|t| t.display).filter(|d| *d != 0).and_then(|d| game.strings.get(&d).cloned());
    super::testtools::object_label(catalogue, Kind::Vehicle(p.kind))
        .or_else(|| game.items.get(&p.kind).map(|i| i.label.clone()).filter(|l| !l.is_empty()))
        .or_else(|| game.weapons.get(&p.kind).map(|w| w.label.clone()).filter(|l| !l.is_empty()))
        .or_else(display)
        .or_else(|| super::testtools::object_label(catalogue, Kind::Breakable(p.kind)))
        .unwrap_or_else(|| format!("h_{:08x}", p.kind))
}

/// A level object's category in the panel's list, by its element and type: a breakable is one that
/// breaks (`Game::breakable`: a debris list; most of the scenery has hit points and stays whole); a
/// hummer or a chopper is a vehicle (#662, #824, the object tool's group).
fn level_category(game: &Game, p: &Placed) -> &'static str {
    match p.tag {
        t if t == h("inventory-object") => "level: pickups",
        t if t == h("weapon-object") => "level: weapons",
        H_TURRET_OBJECT => "level: turrets",
        H_LIQUID_OBJECT => "level: liquids",
        _ if p.kind == HUMMER || super::placed_vehicles::is_chopper(p.kind) => "level: vehicles",
        _ if game.breakable(p.kind).is_some() => "level: breakables",
        _ => "level: scenery and objects",
    }
}

/// A thing's name for the panel, the messages and the logs: a placed object's label, a piece's level
/// and type, an NPC's number and type, a light's colour and range (#189); a level object's type in
/// words (`level_label`), its number and its name; a switch's colour, its door's number and which of the
/// two it is (#725).
fn name_of(key: Key, things: &Things, game: &Game, catalogue: &Catalogue) -> String {
    match key {
        Key::Placed(id) => match things.listing(id).map(|p| &p.thing) {
            Some(Thing::Object { label, .. }) => label.clone(),
            Some(Thing::Scenery { zone, kind, .. }) => format!("{zone} h_{kind:08x}"),
            Some(Thing::Npc { id: n, kind, .. }) => format!("NPC {n} ({})", game.type_label(*kind)),
            Some(Thing::Light(l)) => super::editor_lights::name(l),
            None => format!("placed {id}"),
        },
        Key::Level(i) => match things.level(i) {
            Some((_, p, _)) => format!("{} (level object {i}, h_{:08x})", level_label(game, catalogue, &p), p.name),
            None => format!("level object {i}"),
        },
        Key::Switch { door, back } => {
            let how = things.door_of(key).filter(|s| s.how.manual()).map_or(String::new(), |s| format!("{} ", s.how.word()));
            format!("{how}switch of {door} ({})", side_word(back))
        }
    }
}

/// A placed thing's row picture: an object's (the object tool's entry's thumbnail), a piece's (the
/// scenery tool's row's), an NPC type's, a light's colour's (#189).
fn placed_thumb(thing: &Thing, catalogue: &Catalogue, pieces: &super::testscenery::Lists) -> super::thumbs::Thumb {
    match thing {
        Thing::Object { kind, .. } => super::testtools::placed_object_thumb(catalogue, *kind),
        Thing::Scenery { zone, archetype, .. } => super::testscenery::piece_thumb(pieces, zone, *archetype),
        Thing::Npc { kind, .. } => super::thumbs::Thumb::Character(*kind),
        Thing::Light(l) => super::editor_lights::thumb_of(l),
    }
}

/// A level object's row picture: a pickup's, a gun's, a breakable's, a hummer's or a chopper's (#662, #824) as the object
/// tool's entry of its type has it, if one does; none for the rest (their models are the level's).
fn level_thumb(p: &Placed, catalogue: &Catalogue) -> super::thumbs::Thumb {
    let kind = match p.tag {
        t if t == h("inventory-object") => Kind::Pickup(p.kind),
        t if t == h("weapon-object") => Kind::Weapon(p.kind),
        _ if p.kind == HUMMER || super::placed_vehicles::is_chopper(p.kind) => Kind::Vehicle(p.kind),
        _ => Kind::Breakable(p.kind),
    };
    super::testtools::placed_object_thumb(catalogue, kind)
}

/// What the edits read and report through: the controlled character (the clock, the camera's
/// yaw), the game, the object tool's list, the scenery tool's (a level's static scenery is copied as
/// its piece, #622), the status bar, the tools (the open one, the edit camera), the pointer's ray,
/// and whether BF_TOOLS_LOG logs.
struct Cx<'a> {
    player: &'a Player,
    game: &'a Game,
    catalogue: &'a Catalogue,
    pieces: &'a super::testscenery::Lists,
    status: &'a mut UsePanel,
    tools: &'a mut Tools,
    origin: Vec3,
    dir: Vec3,
    log: bool,
}

impl Cx<'_> {
    /// A message on the status bar (and the log's line).
    fn say(&mut self, s: String) {
        if self.log {
            println!("t {:.2}: selection: {s}", self.player.sim_time);
        }
        self.status.message = Some((s, MESSAGE_TIME));
    }

    /// The edit camera's yaw (the controlled character's camera's with none).
    fn view_yaw(&self) -> f32 {
        self.tools.freecam.map_or(self.player.cam_yaw, |c| c.yaw)
    }
}

/// The selection each frame (see the module's notes). Out of edit mode it lets go of everything.
/// Else: the steps the tools took since last frame (placings, the NPC tool's removals); the hooks,
/// the panel's rows and buttons and the keys made into edits (`Selection::queue`); the pointer (a
/// hook's drag's); what's under it; a click and a drag; a paste selected once it's there; the edits
/// done in turn; the panel's list, note and buttons; and the outlines.
#[allow(clippy::too_many_arguments)]
fn select(mut sel: ResMut<Selection>, mut tools: ResMut<Tools>, player: Res<Player>, game: Res<GameData>, mut status: ResMut<UsePanel>,
          mut seam: ResMut<ToolLists>, time: Res<Time>, (catalogue, pieces): (Res<Catalogue>, Res<super::testscenery::Lists>), input: Inputs,
          mut things: Things, picking: Picking, mut gizmos: Gizmos) {
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let sel = &mut *sel;
    let hooks: Vec<Hook> = input.script.now.iter().filter(|h| matches!(h, Hook::EditorEdit(..) | Hook::EditorDrag { .. } | Hook::EditorWheel(_))).cloned().collect();
    if *input.mode.get() != EditorMode::Edit {
        for h in &hooks {
            println!("test tools: {h:?} ignored: the selection is edit mode's");
        }
        let_go(sel, &mut things);
        sel.hover = None;
        sel.known = known(&things);
        return;
    }
    tools_steps(sel, &things, &player, log);
    // (another tool open, or the tool closed: let go)
    let panel = tools.panel;
    if !matches!(panel, Panel::None | Panel::Select) || (panel == Panel::None && sel.picked.is_some() && sel.drag.is_none()) {
        if sel.picked.is_some() && log {
            println!("t {:.2}: selection: let go (the tool closed)", player.sim_time);
        }
        let_go(sel, &mut things);
    }
    let (mut hook_drag, mut hook_wheel): (Option<HookDrag>, f32) = (None, 0.0);
    for hook in hooks {
        match hook {
            Hook::EditorEdit(word, args) => sel.queue.extend(Op::read(&word, &args)),
            Hook::EditorDrag { from, to, secs, shift, alt } => hook_drag = Some(HookDrag::from_hook(from, to, secs, shift, alt)),
            Hook::EditorWheel(n) => hook_wheel += n,
            _ => {}
        }
    }
    // (#769: the wheel's hook is the wheel's, taken as it is only with the tool open on a thing)
    if hook_wheel != 0.0 && !(panel == Panel::Select && sel.picked.is_some() && sel.drag.is_none()) {
        println!("test tools: BF_EDITOR_WHEEL ({hook_wheel}) ignored: nothing selected with the selection open");
    }
    // the panel's requests: with the gun list open (#629) its rows and Back, else the things'
    if things.guns.open == Some(Panel::Select) {
        if let Some(g) = super::gun_choice::choose(&mut seam, Panel::Select, &mut things.guns, input.keys.just_pressed(KeyCode::Enter)) {
            sel.queue.push_back(Op::Weapon(g.map_or(Wish::Own, Wish::Key)));
        }
    } else {
        panel_ops(sel, &mut seam);
    }
    keys_ops(sel, &input, &tools, things.guns.open == Some(Panel::Select), hook_wheel);
    // the pointer: a hook's drag's, else the editor's (`Tools::pointer`)
    match (hook_drag, sel.hook_drag.as_mut()) {
        (Some(d), _) => sel.hook_drag = Some(d),
        // (on the editor's clock: a drag goes on under the world's freeze, #192)
        (None, Some(d)) => d.t += editor_dt(&time),
        (None, None) => {}
    }
    if let Some(d) = sel.hook_drag {
        tools.pointer = Some(d.pointer());
    }
    let (origin, dir) = crosshair(&player, &tools);
    // what's under the pointer, with the tool open or none, while nothing's dragged
    let active = matches!(tools.panel, Panel::None | Panel::Select);
    sel.hover = if active && sel.drag.is_none() && tools.pointer.is_some() { pick(origin, dir, &things, &picking) } else { None };
    let shift = input.keys.pressed(KeyCode::ShiftLeft) || input.keys.pressed(KeyCode::ShiftRight);
    let mut cx = Cx { player: &player, game: &game.0, catalogue: &catalogue, pieces: &pieces, status: &mut status, tools: &mut tools, origin, dir, log };
    // the mouse: a click selects (and opens the tool) or lets go; held on a thing past DRAG_START px it
    // drags it; let go, the drag is a step. A hook's drag presses as it starts and lets go at its end.
    let pointer = cx.tools.pointer.unwrap_or(Vec2::new(0.0, CROSSHAIR_UP));
    if active && (cx.tools.click || hook_drag.is_some()) {
        apply(Op::SelectPointer, sel, &mut things, &mut cx);
        match sel.hover {
            Some(k) => sel.press = Some(Press { key: k, at: pointer, shift: hook_drag.map_or(shift, |d| d.shift) }),
            None if hook_drag.is_some() => {
                println!("test tools: BF_EDITOR_DRAG: nothing under the pointer at its start");
                sel.hook_drag = None;
            }
            None => {}
        }
    }
    let held = sel.hook_drag.is_some() || (!super::background::on() && input.mouse.pressed(MouseButton::Left));
    if let (Some(p), None) = (sel.press, sel.drag) {
        let size = input.windows.single().map_or(Vec2::new(1280.0, 720.0), |w| Vec2::new(w.width(), w.height()));
        if !held {
            sel.press = None;
        } else if sel.hook_drag.is_some() || ((pointer - p.at) * size * 0.5).length() >= DRAG_START {
            start_drag(sel, &mut things, p, &mut cx);
        }
    }
    if let Some(d) = sel.drag {
        // (Alt held now, or all along a hook's drag: under the ground, #769)
        let deep = input.keys.pressed(KeyCode::AltLeft) || input.keys.pressed(KeyCode::AltRight) || sel.hook_drag.is_some_and(|h| h.alt);
        let to = dragged(&d, origin, dir, sel.snap, deep, &things);
        if to != d.now && things.put(d.key, d.now, to, Lie { air: d.air, sunk: d.sunk }, true).is_ok() {
            sel.drag = Some(Drag { now: to, deep, ..d });
        }
        if sel.hook_drag.map_or(!held, |h| h.t >= h.secs) {
            end_drag(sel, &mut things, &mut cx);
        }
    }
    if sel.hook_drag.is_some_and(|h| h.t >= h.secs || (sel.drag.is_none() && sel.press.is_none())) {
        sel.hook_drag = None;
    }
    // the edits, in turn: each waits while a thing asked of a tool is being made (MAKE_WAIT s at
    // most), a drag is on, or a stroke of the ground tool (#194: an undo never comes mid-stroke)
    if (!sel.expected.is_empty() || !things.asks.empty()) && super::editor_freeze::hooks_clock(&player) > sel.expect_until {
        println!("selection: placements {:?} not made in {MAKE_WAIT} s: going on without them", sel.expected);
        sel.expected.clear();
        *things.asks = Asks::default();
    }
    // (a paste or a thing an undo makes again, once it's made, is selected before the next edit, which
    // is the new thing's: `select_made`)
    select_made(sel, &things, &mut cx);
    let mut look = false;
    while sel.expected.is_empty() && things.asks.empty() && sel.drag.is_none() && sel.select_made.is_none() && !things.ground.stroking() {
        let Some(op) = sel.queue.pop_front() else { break };
        // (an undo or a redo of n steps, one at a time: as many as there are)
        let op = match op {
            Op::Undo(n) if n > 1 && sel.history.at > 1 => {
                sel.queue.push_front(Op::Undo(n - 1));
                Op::Undo(1)
            }
            Op::Redo(n) if n > 1 && sel.history.at + 1 < sel.history.steps.len() => {
                sel.queue.push_front(Op::Redo(n - 1));
                Op::Redo(1)
            }
            op => op,
        };
        if op == Op::Look {
            look = true;
            continue;
        }
        apply(op, sel, &mut things, &mut cx);
        if !sel.expected.is_empty() || !things.asks.empty() {
            sel.expect_until = super::editor_freeze::hooks_clock(&player) + MAKE_WAIT;
        }
    }
    // the selected thing gone (taken, broken, killed and gone, deleted): let go
    if let Some(k) = sel.picked.filter(|k| !things.here(*k)) {
        if log {
            println!("t {:.2}: selection: {k:?} is gone", player.sim_time);
        }
        let_go(sel, &mut things);
    }
    if look {
        look_at(sel, &things, &mut cx);
    }
    sel.known = known(&things);
    // (the gun list is for the NPC selected: another thing selected, or none, shuts it)
    if things.guns.open == Some(Panel::Select) && !sel.picked.is_some_and(|k| things.gun_of(k).is_some()) {
        things.guns.open = None;
    }
    publish(sel, &things, &game.0, (&catalogue, &pieces), &tools, &mut seam);
    outline(sel, &things, &mut gizmos);
}

/// A thing the selection asked a tool for (a paste, a duplicate, a deletion undone:
/// `Selection::select_made`) selected once it's made, and the tool opened; forgotten if it won't come
/// (no longer waited for, and not there). The edits after it wait for this (`select`), so an edit
/// queued behind a paste is the pasted thing's.
fn select_made(sel: &mut Selection, things: &Things, cx: &mut Cx) {
    let Some(id) = sel.select_made else { return };
    if things.here(Key::Placed(id)) {
        sel.select_made = None;
        sel.picked = Some(Key::Placed(id));
        cx.tools.panel = Panel::Select;
    } else if !sel.expected.contains(&id) {
        sel.select_made = None;
    }
}

/// The panel's requests made into edits (`Selection::queue`): a row clicked selects its thing, a
/// button pressed does its edit (`button_op`). The screen keeps them for this past `Update`, where it
/// drops every other tool's untaken ones (play_editor_screen.rs `ToolLists::drop_untaken`).
fn panel_ops(sel: &mut Selection, seam: &mut ToolLists) {
    let (want, press) = seam.of(Panel::Select).take();
    if let Some(k) = want.map(|a| a.row()).and_then(|i| sel.rows.get(i).copied()) {
        sel.queue.push_back(Op::Select(Some(k)));
    }
    sel.queue.extend(press.and_then(button_op));
}

/// The keys' edits (none while the editor's screen's search box types: it holds them back then):
/// with the tool open or none, Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z (with the ground tool's open too: its
/// steps are this history's, #194) and Ctrl+V; with it open, Ctrl+C,
/// Ctrl+D, the arrows, Page Up / Down, End, R, Delete, G, F, M (#705), C (#1001, a door's; with Shift its
/// leaf's and with Alt whether it stays open, #725) and the wheel over the world (the screen
/// takes it over a panel; BF_EDITOR_WHEEL's notches, `hook_wheel`, with it); none of those with the gun
/// list open (`gun_list`, #629: the list's keys are the browser's, and Enter there is
/// `gun_choice::choose`'s). Alt held with a move down (Page Down, Shift and the wheel) takes a placed
/// piece or object under the ground (#769, `Op::Nudge`).
fn keys_ops(sel: &mut Selection, input: &Inputs, tools: &Tools, gun_list: bool, hook_wheel: f32) {
    let keys = &input.keys;
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let alt = keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight);
    let open = tools.panel == Panel::Select;
    let mut add = |k: KeyCode, op: Op| {
        if keys.just_pressed(k) {
            sel.queue.push_back(op);
        }
    };
    if ctrl && matches!(tools.panel, Panel::None | Panel::Select | Panel::Ground | Panel::Lights) {
        add(KeyCode::KeyZ, if shift { Op::Redo(1) } else { Op::Undo(1) });
        add(KeyCode::KeyY, Op::Redo(1));
    }
    if ctrl && matches!(tools.panel, Panel::None | Panel::Select) {
        add(KeyCode::KeyV, Op::Paste(None));
        if open {
            add(KeyCode::KeyC, Op::Copy);
            add(KeyCode::KeyD, Op::Duplicate);
        }
    }
    if !open || ctrl || gun_list {
        return;
    }
    for (k, d) in [(KeyCode::ArrowLeft, Vec3::NEG_X), (KeyCode::ArrowRight, Vec3::X), (KeyCode::ArrowUp, Vec3::Z), (KeyCode::ArrowDown, Vec3::NEG_Z),
                   (KeyCode::PageUp, Vec3::Y), (KeyCode::PageDown, Vec3::NEG_Y)] {
        add(k, Op::Nudge(d, shift, alt));
    }
    add(KeyCode::End, Op::Drop);
    add(KeyCode::KeyR, Op::TurnStep(if shift { -1.0 } else { 1.0 }));
    add(KeyCode::Delete, Op::Delete);
    add(KeyCode::KeyG, if shift { Op::Snap(None, Some(None)) } else { Op::Snap(Some(None), None) });
    add(KeyCode::KeyF, Op::Look);
    add(LIGHT_KEY, Op::Light(None));
    add(DOOR_KEY, if alt { Op::Stays(None) } else if shift { Op::Leaf(None) } else { Op::Door(None) });
    let wheel = input.scroll.delta.y + hook_wheel;
    if wheel != 0.0 && sel.picked.is_some() && sel.drag.is_none() {
        sel.queue.push_back(if shift { Op::Nudge(Vec3::Y * wheel.signum(), false, alt) } else { Op::TurnStep(wheel.signum()) });
    }
}

/// The listings as they are now, each NPC's where it stands and facing its way (`Things::record`):
/// what an NPC the NPC tool takes off is made again from (`tools_steps`).
fn known(things: &Things) -> Vec<Placement> {
    things.placements.list.iter()
        .map(|p| if matches!(p.thing, Thing::Npc { .. }) { things.record(Key::Placed(p.id)).unwrap_or_else(|| p.clone()) } else { p.clone() })
        .collect()
}

/// The steps the tools took since last frame: a thing they placed (not one the selection asked
/// for, `Selection::expected`), an NPC the NPC tool took off (its Delete, BF_TEST_NPC_REMOVE). A thing
/// asked for, once listed, is waited for no more.
fn tools_steps(sel: &mut Selection, things: &Things, player: &Player, log: bool) {
    let now: HashSet<u32> = things.placements.list.iter().map(|p| p.id).collect();
    let was: HashSet<u32> = sel.known.iter().map(|p| p.id).collect();
    for p in things.placements.list.iter().filter(|p| !was.contains(&p.id)) {
        if sel.expected.remove(&p.id) || sel.quiet.remove(&p.id) {
            continue;
        }
        sel.history.push(Step::Add { key: Key::Placed(p.id), record: None });
        if log {
            println!("t {:.2}: selection: step {}: placing {} ({})", player.sim_time, sel.history.at, p.id, super::editor::describe(&p.thing));
        }
    }
    for p in std::mem::take(&mut sel.known).into_iter().filter(|p| !now.contains(&p.id) && matches!(p.thing, Thing::Npc { .. })) {
        let pose = Transform::from_translation(p.at).with_rotation(Quat::from_rotation_y(p.yaw));
        sel.history.push(Step::Remove { key: Key::Placed(p.id), record: Some(p), pose, stand: false });
        if log {
            println!("t {:.2}: selection: step {}: an NPC taken off by the NPC tool", player.sim_time, sel.history.at);
        }
    }
}

/// The step of a thing taken from one place to another, lying so at each (`Lie`): its pose's, but a door's
/// switch's (#725) is its door's settings, which say where it hangs, `was` before the move.
fn moved_step(things: &Things, key: Key, was: Option<DoorSet>, from: (Transform, Lie), to: (Transform, Lie)) -> Step {
    match (key, was, things.door_of(key)) {
        (Key::Switch { .. }, Some(from), Some(to)) => Step::Door { key, from, to },
        _ => Step::Pose { key, from, to },
    }
}

/// The selection let go: nothing selected or pressed; a drag under way ends where it is (as a
/// release does, in the air or not and under the ground or not as `drag_lie` has it).
fn let_go(sel: &mut Selection, things: &mut Things) {
    if let Some(d) = sel.drag.take() {
        if let Some(e) = things.root(d.key) {
            things.commands.entity(e).remove::<super::pickups::Held>();
        }
        let lie = drag_lie(&d, things);
        if things.put(d.key, d.from, d.now, lie, false).is_ok() && d.now != d.from {
            sel.history.push(d.step(things, lie));
        }
    }
    sel.picked = None;
    sel.press = None;
    sel.hook_drag = None;
}

/// The edit of option button `b` (`buttons`' order).
fn button_op(b: usize) -> Option<Op> {
    [Op::Undo(1), Op::Redo(1), Op::Copy, Op::Paste(None), Op::Duplicate, Op::Delete, Op::TurnStep(-1.0), Op::TurnStep(1.0), Op::Drop, Op::Look,
     Op::Snap(Some(None), None), Op::Snap(None, Some(None)), Op::Guns(true), Op::Light(None), Op::Door(None), Op::Leaf(None), Op::Stays(None)].get(b).cloned()
}

/// The option buttons (play_editor_screen.rs `ToolButton`), each naming its key: undo and redo (lit
/// while there's a step to take), copy, paste (lit with something copied), duplicate, delete, a turn
/// a step either way, onto the ground, look at it, the grid and the angle (lit while on), the gun
/// list of an NPC selected (#629: its button is always there, so the list below it stays the same size),
/// the selected piece's light (#705: `light`, None with no piece selected; lit while it's indoor or
/// outdoor), how a door opens (#1001, #725: `door`, None with none selected, lit unless it stays shut),
/// which half of its leaves does (`leaf`, None for one without halves, lit for one half alone) and whether it
/// stays open once it has opened (`door` too, lit if it does).
fn buttons(sel: &Selection, light: Option<LightUse>, door: Option<DoorSet>, leaf: Option<DoorSet>) -> Vec<ToolButton> {
    let b = |text: String, on: bool| ToolButton { text, on };
    let step = sel.snap.turn().to_degrees();
    let grid = if sel.snap.grid > 0 { format!("Grid: {} m (G)", sel.snap.grid()) } else { "Grid: off (G)".into() };
    let angle = if sel.snap.angle > 0 { format!("Angle: {:.0} (Shift+G)", ANGLES[sel.snap.angle]) } else { "Angle: off (Shift+G)".into() };
    vec![b("Undo (Ctrl+Z)".into(), sel.history.at > 0), b("Redo (Ctrl+Y)".into(), sel.history.at < sel.history.steps.len()),
         b("Copy (Ctrl+C)".into(), false), b("Paste (Ctrl+V)".into(), sel.clip.is_some()),
         b("Duplicate (Ctrl+D)".into(), false), b("Delete (Del)".into(), false),
         b(format!("Turn -{step:.0} (Shift+R)"), false), b(format!("Turn +{step:.0} (R)"), false),
         b("To the ground (End)".into(), false), b("Look at it (F)".into(), false),
         b(grid, sel.snap.grid > 0), b(angle, sel.snap.angle > 0), b("Give a weapon...".into(), false),
         b(light.map_or_else(|| "Light (M)".to_string(), |l| format!("Light: {} (M)", l.word())), light.is_some_and(|l| l != LightUse::Level)),
         super::testscenery::door_button(door), super::testscenery::leaf_button(leaf), super::testscenery::stays_button(door)]
}

/// The thing under the pointer's ray (from `origin` along unit `dir`), nearest first: a selectable
/// root's drawn mesh (`owner`; `ray::MeshRays`, the shown ones, met from the front, #839), or a living
/// placed NPC's body (play.rs `ray_body`: its skinned mesh's bounds are its bind pose's); none past the
/// terrain (`terrain_hit`). None at all for a `dir` that can't be made unit.
fn pick(origin: Vec3, dir: Vec3, things: &Things, picking: &Picking) -> Option<Key> {
    let far = terrain_hit(origin, dir) + 0.05;
    let unit = Dir3::new(dir).ok()?;
    let (parents, marks) = (&picking.parents, &picking.marks);
    let mesh = picking.rays.nearest(origin, *unit, far, |e| owner(e, parents, marks).is_some())
        .and_then(|(e, t)| owner(e, parents, marks).map(|k| (k, t)));
    let npc = things.placements.list.iter().filter_map(|p| {
        let m = &things.squad.0[things.npc(p.id)?];
        (!m.dead).then(|| ray_body(origin, dir, m, far)).flatten().map(|t| (Key::Placed(p.id), t))
    }).min_by(|a, b| a.1.total_cmp(&b.1));
    let key = match (mesh, npc) {
        (Some(m), Some(n)) => Some(if n.1 < m.1 { n.0 } else { m.0 }),
        (m, n) => m.or(n).map(|x| x.0),
    };
    // (a level's stand under its turret picks the turret: the pair, #623)
    key.map(|k| things.pair(k))
}

/// Does an edit (see `Op`), says what it did, and keeps it as a step.
fn apply(op: Op, sel: &mut Selection, things: &mut Things, cx: &mut Cx) {
    if cx.log {
        println!("t {:.2}: selection: edit {op:?}", cx.player.sim_time);
    }
    match op {
        Op::Select(k) => match k.filter(|k| things.here(*k)).map(|k| things.pair(k)) {
            Some(k) => {
                sel.picked = Some(k);
                cx.tools.panel = Panel::Select;
                let s = format!("Selected {}", name_of(k, things, cx.game, cx.catalogue));
                cx.say(s);
            }
            None => {
                sel.picked = None;
                if let Some(k) = k {
                    cx.say(format!("No {k:?} on the map to select"));
                }
            }
        },
        Op::SelectNpc(n) => {
            let k = things.placements.list.iter().find(|p| matches!(p.thing, Thing::Npc { id, .. } if id == n)).map(|p| Key::Placed(p.id));
            if k.is_none() {
                cx.say(format!("No NPC {n} on the map"));
            }
            apply(Op::Select(k), sel, things, cx);
        }
        Op::SelectName(name) => {
            let by = |f: &dyn Fn(&Placed) -> bool| things.levels.iter().filter(|(_, _, p, v)| **v != Visibility::Hidden && f(p)).map(|(_, l, _, _)| l.0).min();
            let k = by(&|p| p.name == name).or_else(|| by(&|p| p.kind == name)).map(Key::Level);
            if k.is_none() {
                cx.say(format!("No level object h_{name:08x} (by name or type) on the map"));
            }
            apply(Op::Select(k), sel, things, cx);
        }
        Op::SelectPointer => {
            sel.picked = sel.hover;
            match sel.hover {
                Some(k) => {
                    cx.tools.panel = Panel::Select;
                    let s = format!("Selected {}", name_of(k, things, cx.game, cx.catalogue));
                    cx.say(s);
                }
                None if cx.log => println!("t {:.2}: selection: nothing under the pointer", cx.player.sim_time),
                None => {}
            }
        }
        Op::Undo(_) | Op::Redo(_) => {
            let (done, verb, none) = if matches!(op, Op::Undo(_)) { (undo(sel, things, cx.game), "Undid", "Nothing to undo") } else { (redo(sel, things, cx.game), "Redid", "Nothing to redo") };
            match done {
                Some((Ok(word), left)) => {
                    after_step(sel, things, cx, left);
                    cx.say(format!("{verb} the {word} ({})", sel.history.depth()));
                }
                Some((Err(why), _)) => cx.say(format!("Passed over a step: {why} ({})", sel.history.depth())),
                None => cx.say(none.into()),
            }
        }
        Op::Snap(grid, angle) => {
            let place = |list: &[f32], now: usize, want: Option<f32>| match want {
                None => (now + 1) % list.len(),
                Some(v) => list.iter().position(|x| (x - v).abs() < 1e-3).unwrap_or(now),
            };
            if let Some(g) = grid {
                sel.snap.grid = place(&GRIDS, sel.snap.grid, g);
            }
            if let Some(a) = angle {
                sel.snap.angle = place(&ANGLES, sel.snap.angle, a);
            }
            cx.say(format!("Snap: {}", sel.snap.words()));
        }
        Op::Paste(at) => {
            let Some(clip) = sel.clip.clone() else {
                cx.say("Nothing copied".into());
                return;
            };
            let ground = match at {
                Some(xz) => Some(Vec3::new(xz.x, floor_y(xz.x, xz.y, cx.player.position.y + GROUND + 50.0, world::Body::Character), xz.y)),
                None => ground_point(cx.origin, cx.dir),
            };
            let Some(ground) = ground else {
                cx.say("Nothing under the pointer to paste on".into());
                return;
            };
            let what = super::editor::describe(&clip.thing);
            match paste(sel, things, cx.tools, &clip, ground + Vec3::Y * clip.height, "paste", &what) {
                Ok(()) => cx.say(format!("Pasted {what}")),
                Err(why) => cx.say(why),
            }
        }
        Op::Look => {}
        Op::Guns(false) => things.guns.open = None,
        _ => match sel.picked.filter(|k| things.here(*k)) {
            Some(k) => edit(op, k, sel, things, cx),
            None => cx.say("Nothing selected".into()),
        },
    }
}

/// An edit of the selected thing `k` (`apply`'s): a move, a turn, a drop, a copy, a duplicate or a
/// deletion.
fn edit(op: Op, k: Key, sel: &mut Selection, things: &mut Things, cx: &mut Cx) {
    let name = name_of(k, things, cx.game, cx.catalogue);
    let Some(from) = things.pose(k) else { return };
    let snap = sel.snap;
    let air = things.in_air(k);
    let (base, over, rest) = (things.base(k, &from), things.over(k, &from), things.rest(k, &from));
    let t = from.translation;
    // (a ship keeps to the ground as an NPC does, #1016)
    let npc = matches!(things.class(k), Class::Npc | Class::Ship);
    let light = things.class(k) == Class::Light;
    // (#769: whether it goes under the ground with Alt, and how far it's set into it now)
    let up_down = things.up_down(k, &from);
    let (sinks, sunk, placed) = (up_down.sinks, up_down.sunk, up_down.placed);
    let lie = Lie { air, sunk };
    let door = things.door_of(k);
    // where a move by `by` puts it: across, on the grid, at its height over the ground if it isn't in
    // the air or is a light (an NPC always on the floor), so one set into the ground as deep into it
    // where it goes (#769); up or down, on the grid too and not under its least height over the ground
    // (but with Alt, `deep`, under it for what sinks; one set into it no deeper without), in the air
    // once over that (a placed one)
    let moved = |things: &Things, by: Vec3, deep: bool| -> (Transform, Lie) {
        let mut to = from;
        to.translation += by;
        if by.x != 0.0 || by.z != 0.0 {
            to.translation.x = on_grid(to.translation.x, snap.grid());
            to.translation.z = on_grid(to.translation.z, snap.grid());
        }
        // (across, the ground where it goes; up or down, under where it's taken: `raised`, a light's
        // from its middle; but the ground where it is for one set into it or taken into it, #769: the
        // floor it's set into, `Things::base`, not the one under that its base is taken nearer)
        let p = to.translation;
        let set_in = sinks && (sunk > 0.0 || (deep && by.y < 0.0));
        let ground = if by.y == 0.0 || set_in { things.ground(k, p.x, p.z, base) } else { things.ground_raised(k, p.x, p.z, base, by.y) };
        if npc {
            to.translation.y = ground;
            return (to, Lie::default());
        }
        if by.y == 0.0 {
            if !air || light {
                to.translation.y = ground + over;
            }
            return (to, lie);
        }
        let (y, lie) = up_down.to(on_grid(to.translation.y, snap.grid()), t.y, ground, deep);
        to.translation.y = y;
        (to, lie)
    };
    // (a move or a turn that leaves it as it was, the grid's or the angle's, isn't a step)
    let pose_step = |sel: &mut Selection, things: &mut Things, cx: &mut Cx, to: (Transform, Lie), what: &str| {
        if let Some(why) = things.locked(k) {
            cx.say(format!("Can't move {name}: {why}"));
            return;
        }
        if to.0.translation.distance(from.translation) < 1e-4 && to.0.rotation.angle_between(from.rotation) < 1e-4 && to.1.same_as(&lie) {
            cx.say(format!("{name} is there already ({})", snap.words()));
            return;
        }
        match things.put(k, from, to.0, to.1, false) {
            Ok(()) => {
                sel.history.push(moved_step(things, k, door, (from, lie), to));
                let p = to.0.translation;
                let yaw = degrees(things.yaw(k, &to.0));
                cx.say(format!("{what} {name}: {:.2}, {:.2}, {:.2} turned {yaw:.0} deg{} ({})", p.x, p.y, p.z, to.1.words(), sel.history.depth()));
            }
            Err(why) => cx.say(format!("Can't move {name}: {why}")),
        }
    };
    match op {
        Op::Move(by) => pose_step(sel, things, cx, moved(things, by, false), "Moved"),
        Op::MoveTo(xz, height) => {
            let mut to = moved(things, Vec3::new(xz.x - t.x, 0.0, xz.y - t.z), false);
            if let (Some(up), false) = (height, npc) {
                let p = to.0.translation;
                let ground = things.ground(k, p.x, p.z, base);
                // (under 0, what sinks goes that far into the ground, #769; the rest to it)
                let up = if sinks { up } else { up.max(0.0) };
                to = (Transform { translation: Vec3::new(p.x, ground + rest.unwrap_or(0.0) + up, p.z), ..to.0 },
                      Lie { air: placed && up > ON_GROUND, sunk: if sinks { depth_under(0.0, up) } else { 0.0 } });
            }
            pose_step(sel, things, cx, to, "Moved");
        }
        Op::Nudge(d, fast, deep) => {
            let size = if snap.grid > 0 { snap.grid() } else { NUDGE } * if fast { NUDGE_FAST } else { 1.0 };
            // (across the ground along the world axes nearest the view's right and its way)
            let yaw = cx.view_yaw();
            let (right, away) = (axis(Vec3::new(yaw.cos(), 0.0, -yaw.sin())), axis(Vec3::new(-yaw.sin(), 0.0, -yaw.cos())));
            pose_step(sel, things, cx, moved(things, (right * d.x + away * d.z + Vec3::Y * d.y) * size, deep), "Moved");
        }
        Op::Drop => {
            // (a level object's foot on the floor under it: its origin's height over its foot kept; one
            // set into the ground stood on the floor it's set into, #769: `Things::base`)
            let lift = rest.unwrap_or(t.y - base);
            let mut to = from;
            to.translation.y = things.ground_here(k, &from) + lift;
            pose_step(sel, things, cx, (to, Lie::default()), "Dropped");
        }
        Op::Turn(_) | Op::TurnTo(_) | Op::TurnStep(_) => {
            let now = things.yaw(k, &from);
            let want = match op {
                Op::TurnTo(a) => a,
                Op::TurnStep(s) => now + s.signum() * snap.turn(),
                Op::Turn(a) => now + a,
                _ => now,
            };
            let want = if snap.angle > 0 { on_grid(want, snap.angle()) } else { want };
            let mut to = from;
            to.rotation = (Quat::from_rotation_y(wrap_angle(want - now)) * from.rotation).normalize();
            pose_step(sel, things, cx, (to, lie), "Turned");
        }
        Op::Copy | Op::Duplicate => {
            let (clip, at) = match things.copy_of(k, cx.catalogue, cx.game, cx.pieces) {
                Ok(c) => c,
                Err(why) => {
                    cx.say(format!("Can't copy {name}: {why}"));
                    return;
                }
            };
            if op == Op::Copy {
                sel.clip = Some(clip);
                cx.say(format!("Copied {name}"));
                return;
            }
            // (seated on the floor under it as a thing of the copy's kind is, `class_of`: a level
            // object's copy is a placed breakable or a loose object, which the original's top holds)
            let yaw = cx.view_yaw();
            // (a hummer's its own length further, in the grid's steps, so the two don't overlap: `Things::clearance`, #662)
            let step = DUPLICATE_OFFSET.max(snap.grid());
            let step = step * (1.0 + (things.clearance(k) / step).ceil());
            let mut at = at + axis(Vec3::new(yaw.cos(), 0.0, -yaw.sin())) * step;
            let class = class_of(&clip.thing);
            if !clip.air {
                // (one set into the ground as deep into it beside it, #769: the floor looked for from
                // where it would stand on it, as `Things::base` does)
                let sunk = clip.sunk();
                at.y = ground_of(class, reach(class, false, true), &[], at.x, at.z, at.y + sunk) - sunk;
            } else if class == Class::Light {
                // (a light's copy its height over the ground beside it, the floor looked for from its
                // middle, #189's reviews)
                at.y = ground_of(class, reach(class, true, true), &[], at.x, at.z, at.y) + clip.height;
            }
            match paste(sel, things, cx.tools, &clip, at, "duplicate", &name) {
                Ok(()) => cx.say(format!("Duplicated {name}")),
                Err(why) => cx.say(why),
            }
        }
        // a door's switch (#725): its door's setting, a step as that is. A door that opened with it alone
        // stays shut from here on
        Op::Delete if matches!(k, Key::Switch { .. }) => {
            let (Key::Switch { back, .. }, Some(was)) = (k, door) else { return };
            let mut to = was;
            to.switches[back as usize] = SwitchAt::Off;
            let last = to.switches == [SwitchAt::Off; 2];
            if last {
                to.how = Opens::Shut;
            }
            match things.set_door(k, to) {
                Ok(()) => {
                    sel.history.push(Step::Door { key: k, from: was, to });
                    sel.picked = None;
                    cx.say(format!("Deleted {name}{} (Ctrl+Z brings it back; {})", if last { ": its door stays shut now" } else { "" }, sel.history.depth()));
                }
                Err(why) => cx.say(format!("Can't delete {name}: {why}")),
            }
        }
        Op::Delete => match things.delete(k) {
            Ok((record, pose, stand)) => {
                sel.history.push(Step::Remove { key: k, record, pose, stand });
                sel.picked = None;
                cx.say(format!("Deleted {name} (Ctrl+Z brings it back; {})", sel.history.depth()));
            }
            Err(why) => cx.say(format!("Can't delete {name}: {why}")),
        },
        // the gun list for an NPC: it opens on the gun it was given, if one
        Op::Guns(_) => match (things.gun_of(k), things.gun_refusal(k)) {
            (Some(_), Some(why)) => cx.say(format!("Can't give {name} a weapon: {why}")),
            (Some(gun), None) => {
                things.guns.open(Panel::Select, gun);
                cx.say(format!("Pick {name}'s weapon"));
            }
            (None, _) => cx.say(format!("{name} is no NPC: select one to give it a weapon")),
        },
        // a gun for the NPC: a step, as a move is
        Op::Weapon(wish) => {
            let Some(was) = things.gun_of(k) else {
                cx.say(format!("{name} is no NPC: select one to give it a weapon"));
                return;
            };
            let to = match wish {
                Wish::Own => None,
                Wish::Key(g) => Some(g),
                Wish::Name(n) => match super::gun_choice::weapon_named(&cx.game.weapons, &n) {
                    Ok(g) => g,
                    Err(why) => {
                        cx.say(why);
                        return;
                    }
                },
            };
            let label = super::gun_choice::gun_label(&cx.game.weapons, to);
            if to == was {
                cx.say(format!("{name} holds {label} already"));
                return;
            }
            // (a step only for a give that was accepted: a gun that can't go in leaves no step and no listing)
            match things.give(k, to, cx.game) {
                Ok(()) => {
                    sel.history.push(Step::Weapon { key: k, from: was, to });
                    cx.say(format!("Gave {name} {label} ({})", sel.history.depth()));
                }
                Err(why) => cx.say(format!("Can't give {name} a weapon: {why}")),
            }
        }
        // its light (#705): a step, as a gun given is
        Op::Light(want) => {
            let was = match (k, things.light_of(k)) {
                (Key::Placed(_), Some(l)) => l,
                (Key::Level(_), _) => return cx.say(format!("{name} is the level's own: it's lit as its level lights it (a copy of it can be switched)")),
                _ => return cx.say(format!("{name} has no light of its own to switch (a piece of scenery or an object has)")),
            };
            let to = want.unwrap_or_else(|| was.next());
            if to == was {
                return cx.say(format!("{name} is lit {} already", to.words()));
            }
            match things.set_light(k, to) {
                Ok(()) => {
                    sel.history.push(Step::Light { key: k, from: was, to });
                    cx.say(format!("{name} now lit {} ({})", to.words(), sel.history.depth()));
                }
                Err(why) => cx.say(format!("Can't switch {name}'s light: {why}")),
            }
        }
        // how a door opens (#1001, #725), a switch's its door's: a step, as its light is
        Op::Door(_) | Op::Leaf(_) | Op::Stays(_) => {
            let name = name_of(k.door(), things, cx.game, cx.catalogue);
            let was = match (k, door) {
                (Key::Level(_), _) => return cx.say(format!("{name} is the level's own: place a door from the scenery list to set how it opens")),
                (_, Some(d)) => d,
                _ => return cx.say(format!("{name} can't open")),
            };
            let (to, says) = match op {
                Op::Door(want) => {
                    let to = was.opened(want.unwrap_or_else(|| was.how.next()));
                    (to, to.says())
                }
                Op::Stays(want) => match was.set_once(want) {
                    Ok(to) => (to, to.once_says().into()),
                    Err(why) => return cx.say(format!("{name} {why}")),
                },
                _ if !things.halves(k) => return cx.say(format!("{name} has no halves to open one of")),
                Op::Leaf(Some(half)) => (DoorSet { half, ..was }, DoorSet { half, ..was }.half_says().into()),
                _ => (was.next_half(), was.next_half().half_says().into()),
            };
            if to == was {
                return cx.say(format!("{name} {says} already"));
            }
            match things.set_door(k, to) {
                Ok(()) => {
                    sel.history.push(Step::Door { key: k.door(), from: was, to });
                    // (the switch selected went with the setting: its door)
                    if !things.here(k) {
                        sel.picked = Some(k.door());
                    }
                    cx.say(format!("{name} {says} ({})", sel.history.depth()));
                }
                Err(why) => cx.say(format!("Can't set {name}: {why}")),
            }
        }
        _ => {}
    }
}

/// A copy of `clip` made with its lowest point at `at` (an object's place, an NPC's feet; a door's
/// piece's origin is its lift over it, #1001) by its tool (`Asks`), under a number of its own, and
/// selected once it's there; a step.
/// Not with no number left for it (`Placements::reserve` gives none; for an NPC, no NPC number, which
/// its tool takes: `Tools::npcs_full`), nor a light past the most a map takes (#189,
/// play_editor_lights.rs `refusal`): no step then, and why (play_editor.rs `no_number`, #188's review,
/// for `verb` and `what`), which the caller says.
fn paste(sel: &mut Selection, things: &mut Things, tools: &Tools, clip: &Clip, at: Vec3, verb: &str, what: &str) -> Result<(), String> {
    if matches!(clip.thing, Thing::Npc { .. }) && tools.npcs_full() {
        return Err(super::editor::no_number(verb, what));
    }
    if let Some(why) = super::editor_lights::refusal(&clip.thing, &things.placements, verb) {
        return Err(why);
    }
    let Some(id) = things.placements.reserve() else { return Err(super::editor::no_number(verb, what)) };
    things.remake(id, &clip.thing, at + Vec3::Y * clip.thing.lift(), clip.yaw, clip.air, clip.sunk(), false);
    sel.expected.insert(id);
    sel.history.push(Step::Add { key: Key::Placed(id), record: None });
    sel.select_made = Some(id);
    Ok(())
}

/// What an undo or a redo did: the step's word, or why it couldn't be done (it's passed over); and
/// the thing it left on the map, to be selected (`after_step`).
type Undone = (Result<&'static str, String>, Option<Key>);

/// The last step undone: a move put back, a deletion undone (a placed thing made again by its tool
/// under its number, a level object put back), a placing taken off (its listing kept for the redo), a
/// gun given taken back, the ground as it was before (#194, `Ground::apply`). None with nothing to
/// undo.
fn undo(sel: &mut Selection, things: &mut Things, game: &Game) -> Option<Undone> {
    let at = sel.history.at.checked_sub(1)?;
    sel.history.at = at;
    let step = &mut sel.history.steps[at];
    let word = step.word();
    let (done, left) = match step {
        Step::Pose { key, from, .. } => (things.pose(*key).ok_or_else(|| "it's gone".to_string()).and_then(|now| things.put(*key, now, from.0, from.1, false)),
                                         Some(*key)),
        Step::Remove { key: Key::Level(i), pose, stand, .. } => (things.restore(*i, *pose, *stand), Some(Key::Level(*i))),
        Step::Remove { key, record: Some(r), .. } => {
            things.remake(r.id, &r.thing, r.at, r.yaw, r.air, r.sunk, true);
            sel.expected.insert(r.id);
            (Ok(()), Some(*key))
        }
        Step::Remove { .. } => (Err("nothing to make it again from".to_string()), None),
        Step::Add { key, record } => (things.delete(*key).map(|(r, _, _)| *record = r), None),
        Step::Weapon { key, from, .. } => (things.give(*key, *from, game), Some(*key)),
        Step::Ground(change) => (things.ground.apply(change, false), None),
        Step::Light { key, from, .. } => (things.set_light(*key, *from), Some(*key)),
        Step::Door { key, from, .. } => (things.set_door(*key, *from), Some(*key)),
    };
    if let (Step::Add { key, .. }, Ok(())) = (step, &done) {
        if sel.picked == Some(*key) {
            sel.picked = None;
        }
    }
    Some((done.map(|_| word).map_err(|why| format!("the {word} couldn't be undone: {why}")), left))
}

/// The next step done again: a move made again, a deletion again, a placing made again (by its tool,
/// under its number, from the listing its undo kept), a gun given again, the ground's change again
/// (#194). None with nothing to redo.
fn redo(sel: &mut Selection, things: &mut Things, game: &Game) -> Option<Undone> {
    let step = sel.history.steps.get_mut(sel.history.at)?;
    sel.history.at += 1;
    let word = step.word();
    let (done, left) = match step {
        Step::Pose { key, to, .. } => (things.pose(*key).ok_or_else(|| "it's gone".to_string()).and_then(|now| things.put(*key, now, to.0, to.1, false)),
                                       Some(*key)),
        Step::Remove { key, record, pose, stand } => (things.delete(*key).map(|(r, p, s)| (*record, *pose, *stand) = (r, p, s)), None),
        Step::Add { key, record } => match record.take() {
            Some(r) => {
                things.remake(r.id, &r.thing, r.at, r.yaw, r.air, r.sunk, true);
                sel.expected.insert(r.id);
                (Ok(()), Some(*key))
            }
            None => (Err("it was never taken off".to_string()), None),
        },
        Step::Weapon { key, to, .. } => (things.give(*key, *to, game), Some(*key)),
        Step::Ground(change) => (things.ground.apply(change, true), None),
        Step::Light { key, to, .. } => (things.set_light(*key, *to), Some(*key)),
        Step::Door { key, to, .. } => (things.set_door(*key, *to), Some(*key)),
    };
    if let (Step::Remove { key, .. }, Ok(())) = (step, &done) {
        if sel.picked == Some(*key) {
            sel.picked = None;
        }
    }
    Some((done.map(|_| word).map_err(|why| format!("the {word} couldn't be redone: {why}")), left))
}

/// After an undo or a redo, with the tool open: the thing it left on the map selected (one its tool
/// makes again once it's made, `Selection::select_made`), so what changed is outlined.
fn after_step(sel: &mut Selection, things: &Things, cx: &Cx, left: Option<Key>) {
    if cx.tools.panel != Panel::Select {
        return;
    }
    match left {
        Some(Key::Placed(id)) if sel.expected.contains(&id) => sel.select_made = Some(id),
        Some(k) if things.here(k) => sel.picked = Some(k),
        _ => {}
    }
}

/// A drag starts on what the button was pressed on (`Press`): if it can move, it's held (a loose
/// object's body left alone, play_pickups.rs `Held`), grabbed where the pointer's ray meets the plane
/// it's dragged across (level through its origin; up and down, upright facing the camera).
fn start_drag(sel: &mut Selection, things: &mut Things, p: Press, cx: &mut Cx) {
    sel.press = None;
    let Some(from) = things.pose(p.key) else { return };
    let dead = matches!(p.key, Key::Placed(id) if things.npc(id).is_some_and(|i| things.squad.0[i].dead));
    if let Some(why) = things.locked(p.key).or_else(|| dead.then(|| "a dead NPC's body isn't moved".into())) {
        let s = format!("Can't move {}: {why}", name_of(p.key, things, cx.game, cx.catalogue));
        cx.say(s);
        return;
    }
    let t = from.translation;
    let normal = if p.shift { Vec3::new(cx.dir.x, 0.0, cx.dir.z).normalize_or(Vec3::Z) } else { Vec3::Y };
    let Some(grab) = plane_hit(cx.origin, cx.dir, t, normal) else { return };
    if let Some(e) = things.root(p.key) {
        things.commands.entity(e).insert(super::pickups::Held);
    }
    let (air, base, over, rest) = (things.in_air(p.key), things.base(p.key, &from), things.over(p.key, &from), things.rest(p.key, &from));
    let door = things.door_of(p.key);
    sel.drag = Some(Drag { key: p.key, door, from, air, base, over, rest, sunk: things.sunk(p.key), grab, vertical: p.shift, now: from, deep: false });
    if cx.log {
        println!("t {:.2}: selection: drag of {:?} from {t:.2}{}", cx.player.sim_time, p.key, if p.shift { " (up and down)" } else { "" });
    }
}

/// Where the ray from `origin` along `dir` meets the plane through `at` facing `normal`, if ahead
/// and within PICK_RANGE.
fn plane_hit(origin: Vec3, dir: Vec3, at: Vec3, normal: Vec3) -> Option<Vec3> {
    let d = dir.dot(normal);
    if d.abs() < 1e-5 {
        return None;
    }
    let t = (at - origin).dot(normal) / d;
    (t > 0.0 && t < PICK_RANGE).then(|| origin + dir * t)
}

/// Where a drag has the thing now: across, by where the pointer's ray meets the level plane through
/// the grabbed point (its origin on the grid; at its height over the ground if it wasn't in the air or
/// is a light, `Class::Light`, an NPC on the floor; the floor looked for from where it was last frame,
/// so it follows a slope or a ramp up a step at a time and goes down off a ledge, as a character
/// walks; a light in the air's from its middle then, `reach`, so it stays under a ceiling it's
/// hung under; one set into the ground as deep into it, #769); up and down, by where it meets the
/// upright plane through it (on the grid, not under its least height over the ground there,
/// `drag_ground`: a light goes up through a ceiling; but with Alt held, `deep`, a placed piece or object
/// goes under it, and one set into it goes no deeper without: `UpDown`). Where the ray misses the
/// plane, where it last was.
fn dragged(d: &Drag, origin: Vec3, dir: Vec3, snap: Snap, deep: bool, things: &Things) -> Transform {
    let mut to = d.from;
    let t = d.from.translation;
    let npc = matches!(things.class(d.key), Class::Npc | Class::Ship);
    let light = things.class(d.key) == Class::Light;
    if d.vertical {
        let normal = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::Z);
        let Some(p) = plane_hit(origin, dir, d.grab, normal) else { return d.now };
        let y = on_grid(t.y + p.y - d.grab.y, snap.grid());
        let ground = drag_ground(d, y, deep, things);
        to.translation.y = if npc { ground } else { d.up_down(things).to(y, t.y, ground, deep).0 };
        return to;
    }
    let Some(p) = plane_hit(origin, dir, d.grab, Vec3::Y) else { return d.now };
    let (x, z) = (on_grid(t.x + p.x - d.grab.x, snap.grid()), on_grid(t.z + p.z - d.grab.z, snap.grid()));
    to.translation = Vec3::new(x, t.y, z);
    if npc || !d.air || light {
        let base = d.base + d.now.translation.y - t.y;
        to.translation.y = things.ground(d.key, x, z, base) + if npc { 0.0 } else { d.over };
    }
    to
}

/// A drag ends: the thing put where it was taken (its listing, a loose one put down, a breakable's
/// record and box, a level object's collision), let go of (`Held`), and the move a step if it moved.
fn end_drag(sel: &mut Selection, things: &mut Things, cx: &mut Cx) {
    let Some(d) = sel.drag.take() else { return };
    if let Some(e) = things.root(d.key) {
        things.commands.entity(e).remove::<super::pickups::Held>();
    }
    let p = d.now.translation;
    let lie = drag_lie(&d, things);
    let name = name_of(d.key, things, cx.game, cx.catalogue);
    match things.put(d.key, d.from, d.now, lie, false) {
        Ok(()) if d.now != d.from => {
            sel.history.push(d.step(things, lie));
            cx.say(format!("Moved {name}: {:.2}, {:.2}, {:.2}{} ({})", p.x, p.y, p.z, lie.words(), sel.history.depth()));
        }
        Ok(()) => {}
        Err(why) => cx.say(format!("Can't move {name}: {why}")),
    }
}

/// The ground a drag up and down keeps a thing over, dragged to `y` (`dragged`, `drag_lie`): the floor
/// under where it's taken, as a step up or down finds it (`Things::ground_raised`: `raised`); but for
/// one set into the ground, or a placed piece or object taken down with Alt (`deep`, #769), the floor
/// it started on (`Drag::over` under it), which it's set into however deep (the one under that, which
/// its base is taken nearer, isn't its ground).
fn drag_ground(d: &Drag, y: f32, deep: bool, things: &Things) -> f32 {
    let t = d.from.translation;
    if things.sinks(d.key) && (d.sunk > 0.0 || (deep && y < t.y)) {
        t.y - d.over
    } else {
        things.ground_raised(d.key, t.x, t.z, d.base, y - t.y)
    }
}

/// How a drag leaves the thing where it is now (`Lie`): a placed one dragged up and down in the air
/// once it's more than ON_GROUND over its least height over the ground there (`Things::rest`, over the
/// ground `dragged` kept it over: `drag_ground`), set into the ground as far as its lowest point is
/// under it if it sinks (#769, `UpDown`: as Alt had it, `Drag::deep`); else as it was (a drag across
/// keeps it so, as deep into the ground where it goes; a level object is never in the air nor set
/// into the ground).
fn drag_lie(d: &Drag, things: &Things) -> Lie {
    let p = d.now.translation;
    match (d.vertical, d.key) {
        (true, Key::Placed(_)) => d.up_down(things).to(p.y, d.from.translation.y, drag_ground(d, p.y, d.deep, things), d.deep).1,
        _ => Lie { air: d.air, sunk: d.sunk },
    }
}

/// The box round a thing, as a Transform of the unit cube: an NPC's body (BODY_RADIUS round,
/// BODY_HEIGHT up from its feet, turned its way); a root's drawn meshes (`Things::bounds`), turned
/// and placed as the root is now; OUTLINE_GROW bigger all round.
fn outline_box(key: Key, things: &Things) -> Option<Transform> {
    if let Key::Placed(id) = key {
        if let Some(i) = things.npc(id) {
            let m = &things.squad.0[i];
            let feet = m.body_at.filter(|_| m.dead).unwrap_or(m.position + Vec3::Y * GROUND);
            let size = Vec3::new(BODY_RADIUS * 2.0, BODY_HEIGHT, BODY_RADIUS * 2.0) + Vec3::splat(OUTLINE_GROW * 2.0);
            return Some(Transform { translation: feet + Vec3::Y * BODY_HEIGHT * 0.5, rotation: Quat::from_rotation_y(m.yaw), scale: size });
        }
    }
    let (lo, hi) = things.bounds(key)?;
    let pose = things.pose(key)?;
    let world = pose.mul_transform(Transform { translation: (lo + hi) * 0.5, rotation: Quat::IDENTITY, scale: hi - lo });
    Some(Transform { scale: world.scale.abs() + Vec3::splat(OUTLINE_GROW * 2.0), ..world })
}

/// F (`Op::Look`): the edit camera put LOOK_SIZES times the selected thing's size from its box's
/// middle (LOOK_NEAREST m at least), looking down at it LOOK_PITCH the way the camera faced, but
/// LOOK_CLEAR in front of what the arena has between (`Arena::ray`, from the box's edge: a thing in
/// a garage is looked at from under its roof).
fn look_at(sel: &Selection, things: &Things, cx: &mut Cx) {
    let Some(k) = sel.picked else {
        cx.say("Nothing selected".into());
        return;
    };
    let Some(b) = outline_box(k, things).or_else(|| things.pose(k).map(|p| Transform { scale: Vec3::ONE, ..p })) else { return };
    let look = FreeCam { pos: b.translation, yaw: cx.view_yaw(), pitch: LOOK_PITCH };
    let back = look.rotation() * Vec3::Z;
    let (edge, far) = (b.scale.length() * 0.5, (b.scale.length() * LOOK_SIZES).max(LOOK_NEAREST));
    let room = world::arena().and_then(|a| a.ray(b.translation + back * edge, back, far - edge)).map_or(far, |d| edge + (d - LOOK_CLEAR).max(0.0));
    cx.tools.freecam = Some(FreeCam { pos: b.translation + back * room, ..look });
    let s = format!("Looking at {}", name_of(k, things, cx.game, cx.catalogue));
    cx.say(s);
}

/// The outlines: what's under the pointer (faint, but not what's selected), what's selected, and
/// under it a ring on the ground, with a line down to it from one in the air.
fn outline(sel: &Selection, things: &Things, gizmos: &mut Gizmos) {
    if let Some(b) = sel.hover.filter(|k| Some(*k) != sel.picked).and_then(|k| outline_box(k, things)) {
        gizmos.cuboid(b, HOVER_LINE);
    }
    let Some(k) = sel.picked else { return };
    if let Some(b) = outline_box(k, things) {
        gizmos.cuboid(b, PICKED_LINE);
    }
    if let Some(pose) = things.pose(k) {
        let t = pose.translation;
        let g = Vec3::new(t.x, things.ground_here(k, &pose), t.z);
        let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        gizmos.circle(Isometry3d::new(g + Vec3::Y * 0.03, flat), MARK_RING, PICKED_LINE);
        if t.y - g.y > 0.3 {
            gizmos.line(t, g, PICKED_LINE);
        }
    }
}

/// The panel (the editor's screen's browser, while the tool is open): the things on the map as its
/// rows (the tools' under "placed", then the level's by kind, `level_category`), the selected one's
/// row picked, its note (what it is, where, turned how, on the ground or how high in the air, or why
/// it can't be moved; the snap and the undo) and the buttons. The list's keys are the tool's
/// (`ToolList::own_keys`): the arrows move the thing selected.
fn publish(sel: &mut Selection, things: &Things, game: &Game, (catalogue, pieces): (&Catalogue, &super::testscenery::Lists), tools: &Tools,
           seam: &mut ToolLists) {
    if !(tools.edit && tools.panel == Panel::Select) {
        return;
    }
    let placed: Vec<(u32, Now)> = things.placements.list.iter().filter(|p| p.now != Now::Gone).map(|p| (p.id, p.now)).collect();
    let shown: Vec<(u32, Placed)> = things.levels.iter().filter(|(_, _, _, v)| **v != Visibility::Hidden).map(|(_, l, p, _)| (l.0, *p)).collect();
    // the gun list open for the NPC selected (#629): its rows and a Back button in place of the things
    if things.guns.open == Some(Panel::Select) {
        let Some(k) = sel.picked else { return };
        let given = things.gun_of(k).map_or_else(|| "its own".to_string(), |g| super::gun_choice::gun_label(&game.weapons, g));
        let held = things.held_gun(k).map_or(String::new(), |h| format!(", holding {h}"));
        let lines = [name_of(k, things, game, catalogue), format!("gun: {given}{held}"), "a row gives it that gun".to_string()];
        super::gun_choice::show(seam, Panel::Select, &things.guns, lines.map(|l| super::editor_screen::note_line(&l)).join("\n"));
        return;
    }
    let tool = seam.of(Panel::Select);
    tool.own_keys = true;
    // (the doors' switches, each under its door, #725)
    let switches: Vec<(Key, Opens)> = placed.iter().filter_map(|&(id, _)| things.door_of(Key::Placed(id)).map(|s| (id, s.how)))
        .flat_map(|(door, how)| [false, true].into_iter().zip(things.has_switches(door)).filter(|s| s.1).map(move |(back, _)| (Key::Switch { door, back }, how)))
        .collect();
    let rows = |sel: &mut Selection| {
        let mut level: Vec<(&'static str, u32, Placed)> = shown.iter().map(|(i, p)| (level_category(game, p), *i, *p)).collect();
        level.sort_by_key(|x| (x.0, x.1));
        let of = |id: u32| switches.iter().map(|s| s.0).filter(move |k| k.door() == Key::Placed(id));
        sel.rows = placed.iter().flat_map(|&(id, _)| std::iter::once(Key::Placed(id)).chain(of(id))).chain(level.iter().map(|x| Key::Level(x.1))).collect();
        placed.iter().flat_map(|&(id, now)| {
            let thing = things.listing(id).map(|p| p.thing.clone());
            let own = ListRow { label: format!("{id}: {}", name_of(Key::Placed(id), things, game, catalogue)), category: "placed".into(),
                                detail: if now == Now::Dead { "dead".into() } else { String::new() },
                                keys: thing.as_ref().map_or(String::new(), super::editor::describe),
                                thumb: thing.as_ref().map_or_else(Default::default, |t| placed_thumb(t, catalogue, pieces)) };
            std::iter::once(own).chain(of(id).map(|k| ListRow { label: name_of(k, things, game, catalogue), category: "placed".into(), detail: String::new(),
                                                                keys: format!("door {id} panel button"), thumb: default() })).collect::<Vec<ListRow>>()
        }).chain(level.iter().map(|(cat, i, p)| ListRow { label: level_label(game, catalogue, p), category: cat.to_string(), detail: format!("#{i}"),
                                                          keys: format!("level:{i} h_{:08x} h_{:08x}", p.name, p.kind),
                                                          thumb: level_thumb(p, catalogue) }))
            .collect::<Vec<ListRow>>()
    };
    // (the rows made again in place, the search and scroll kept, when what's on the map changes)
    let of = (placed.clone(), shown.iter().map(|(i, _)| *i).collect::<Vec<u32>>(), switches.clone());
    if sel.rows_of != of {
        sel.rows_of = of;
        let made = rows(sel);
        if std::env::var("BF_TOOLS_LOG").is_ok() {
            let mut count: Vec<(String, usize)> = vec![];
            for r in &made {
                match count.iter_mut().find(|c| c.0 == r.category) {
                    Some(c) => c.1 += 1,
                    None => count.push((r.category.clone(), 1)),
                }
            }
            println!("selection: {} rows: {}", made.len(), count.iter().map(|(c, n)| format!("{c} {n}")).collect::<Vec<_>>().join(", "));
        }
        tool.rows_anew("select", made);
    } else {
        let n = sel.rows.len();
        tool.rows_of("select", n, || rows(sel));
    }
    tool.pick = sel.picked.and_then(|k| sel.rows.iter().position(|r| *r == k));
    let lines = match sel.picked.and_then(|k| things.pose(k).map(|p| (k, p))) {
        Some((k, pose)) => {
            let t = pose.translation;
            let air = match k {
                // (a level object's foot over the floor under it)
                Key::Level(_) => {
                    let foot = things.base(k, &pose);
                    format!("{:.2} m up", foot - things.ground(k, t.x, t.z, foot))
                }
                // (one set into the ground under 0, "-0.40 m up": #769)
                _ if things.in_air(k) || things.sunk(k) > 0.0 => format!("{:.2} m up", things.over(k, &pose) - things.rest(k, &pose).unwrap_or(0.0)),
                // (a door's switch, whose origin is at the foot of its wall, #725)
                Key::Switch { .. } if things.over(k, &pose).abs() > ON_GROUND => format!("{:.2} m up", things.over(k, &pose)),
                _ => "on the ground".into(),
            };
            let place = format!("{:.2}, {:.2}, {:.2}  {:.0} deg  {air}", t.x, t.y, t.z, degrees(things.yaw(k, &pose)));
            // (what is wrong with a ship's ground stays there while it's selected, #1016)
            let fault = || things.fault(k).unwrap_or_else(|| edits(&sel.snap, &sel.history));
            let last = things.locked(k).map_or_else(fault, |why| format!("can't move: {why}"));
            // (an NPC's name line says the gun it holds, #629; a door's how it opens, #1001, #725, and a
            // piece's its light where it isn't its level's, #705)
            let name = match things.held_gun(k) {
                Some(g) => format!("{}, {g}", name_of(k, things, game, catalogue)),
                None => {
                    let mut name = name_of(k, things, game, catalogue);
                    if let Some(door) = things.door_of(k).filter(|_| k == k.door()) {
                        name += &door.words();
                    }
                    if let Some(l) = things.light_of(k).filter(|&l| l != LightUse::Level) {
                        name += &format!(", {} light", l.word());
                    }
                    name
                }
            };
            [name, place, last]
        }
        None => [NOTHING[0].to_string(), NOTHING[1].to_string(), edits(&sel.snap, &sel.history)],
    };
    let light = sel.picked.and_then(|k| things.light_of(k));
    let door = sel.picked.and_then(|k| things.door_of(k));
    let leaf = door.filter(|_| sel.picked.is_some_and(|k| things.halves(k)));
    tool.show(buttons(sel, light, door, leaf), lines.map(|l| super::editor_screen::note_line(&l)).join("\n"));
}

/// The panel's notes with nothing selected, its first two lines (the third is `edits`): each fits
/// a line of the notes (`editor_screen::note_line`; the test `the_notes_fit`).
const NOTHING: [&str; 2] = ["nothing selected: click a thing to select it", "drag: move (Shift: up / down)   R: turn   Del: delete"];

/// The notes' last line for a thing that can be edited, and with nothing selected: the snap and the
/// undo's depth.
fn edits(snap: &Snap, history: &History) -> String {
    format!("{}   {}", snap.words(), history.depth())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A light's ground is the floor at or under its middle (#189's second review: a roof's top a step
    /// over a light hung under its ceiling was its ground): no reach for one in the air, the rounding's
    /// for one at the ground where it is, a step only for that one moved across (it rides a step); every
    /// other class a step. Taken up or down (`raised`), a light looks from its middle where that's
    /// higher, and on its way up as one in the air whatever its listing has (one at the ground dragged up
    /// to a ceiling isn't put on the roof); the rest from where their base goes, in the air as they were.
    #[test]
    fn a_lights_ground_is_the_floor_under_its_middle() {
        let slack = super::super::editor_lights::FLOOR_SLACK;
        assert!(slack > 0.0 && slack < ON_GROUND);
        assert_eq!((reach(Class::Light, true, false), reach(Class::Light, true, true)), (0.0, 0.0));
        assert_eq!((reach(Class::Light, false, false), reach(Class::Light, false, true)), (slack, STEP_UP));
        for class in [Class::Npc, Class::Ship, Class::Loose, Class::Hung, Class::Solid] {
            for air in [false, true] {
                assert_eq!((reach(class, air, false), reach(class, air, true)), (STEP_UP, STEP_UP), "{class:?}");
                assert_eq!((raised(class, air, 2.0, 0.5), raised(class, air, 2.0, -0.5), raised(class, air, 2.0, 0.0)), ((air, 2.5), (air, 1.5), (air, 2.0)),
                           "{class:?}");
            }
        }
        // (a light: up, from where it's going and in the air; down or across, from where it is, as it was)
        for air in [false, true] {
            assert_eq!(raised(Class::Light, air, 2.0, 0.5), (true, 2.5));
            assert_eq!((raised(Class::Light, air, 2.0, -0.5), raised(Class::Light, air, 2.0, 0.0)), ((air, 2.0), (air, 2.0)));
        }
        // (so one at the ground taken up 2 m to 0.25 m under a roof's top looks with no reach, from 2 m)
        let (air, base) = raised(Class::Light, false, 0.0, 2.0);
        assert_eq!(base + reach(Class::Light, air, false), 2.0);
    }

    /// The panel's notes keep to their three lines whole: with nothing selected, why a thing can't
    /// move, a far place turned and high, and the snap and a full history's depth
    /// (`editor_screen::note_line` would cut a longer one).
    #[test]
    fn the_notes_fit() {
        let mut history = History::default();
        for _ in 0..UNDO_STEPS + 5 {
            history.push(Step::Pose { key: Key::Placed(1), from: (Transform::IDENTITY, Lie::default()), to: (Transform::IDENTITY, Lie::default()) });
        }
        let mut lines: Vec<String> = NOTHING.iter().map(|l| l.to_string()).collect();
        lines.push(edits(&Snap { grid: 1, angle: ANGLES.len() - 1 }, &history));
        lines.push(format!("can't move: {BROKEN}"));
        for air in ["on the ground".to_string(), format!("{:.2} m up", -99.99)] {
            lines.push(format!("{:.2}, {:.2}, {:.2}  {:.0} deg  {air}", -999.99, -99.99, -999.99, -180.0));
        }
        for l in lines {
            assert_eq!(super::super::editor_screen::note_line(&l), l);
        }
    }

    /// A row clicked and a button pressed on the panel in a frame reach the selection (#187's tester:
    /// the screen, in `Update`, dropped what no tool had taken, before `select`, which runs after
    /// `Update`, could take it): the screen's drop keeps the selection's and drops another tool's, and
    /// `panel_ops` makes them its edits, once.
    #[test]
    fn a_press_reaches_the_selection() {
        use super::super::editor_screen::Ask;
        let mut lists = ToolLists::default();
        lists.of(Panel::Select).ask(Some(Ask::Click(1)), Some(5));
        lists.of(Panel::Objects).ask(Some(Ask::Click(0)), Some(0));
        lists.drop_untaken();
        assert_eq!(lists.of(Panel::Objects).take(), (None, None));
        let mut sel = Selection { rows: vec![Key::Placed(3), Key::Level(7)], ..default() };
        panel_ops(&mut sel, &mut lists);
        assert_eq!(sel.queue, [Op::Select(Some(Key::Level(7))), Op::Delete]);
        panel_ops(&mut sel, &mut lists);
        assert_eq!(sel.queue.len(), 2, "taken once");
    }

    /// A hook's values as `Op::read` takes them.
    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    /// BF_EDITOR_EDIT's words and values read as the edits they name; a word it doesn't know, or one
    /// missing its values, reads as none.
    #[test]
    fn the_hook_reads_its_edits() {
        assert_eq!(Op::read("select", &args(&["placed:3"])), vec![Op::Select(Some(Key::Placed(3)))]);
        assert_eq!(Op::read("select", &args(&["level:12"])), vec![Op::Select(Some(Key::Level(12)))]);
        assert_eq!(Op::read("select", &args(&["npc:2"])), vec![Op::SelectNpc(2)]);
        // (#725: a door's switches)
        for (word, back) in [("switch:4", false), ("switch:4:front", false), ("Switch:4:back", true)] {
            assert_eq!(Op::read("select", &args(&[word])), vec![Op::Select(Some(Key::Switch { door: 4, back }))]);
        }
        assert!(Op::read("select", &args(&["switch:4:side"])).is_empty() && Op::read("select", &args(&["switch"])) == [Op::SelectName(h("switch"))]);
        assert_eq!(Op::read("select", &args(&["h_0000002a"])), vec![Op::SelectName(42)]);
        assert_eq!(Op::read("select", &args(&["fv_hummer_0"])), vec![Op::SelectName(h("fv_hummer_0"))]);
        assert_eq!(Op::read("select", &args(&[])), vec![Op::SelectPointer]);
        assert_eq!(Op::read("select", &args(&["none"])), vec![Op::Select(None)]);
        assert_eq!(Op::read("move", &args(&["1", "-2"])), vec![Op::Move(Vec3::new(1.0, 0.0, -2.0))]);
        assert_eq!(Op::read("move", &args(&["1", "-2", "0.5"])), vec![Op::Move(Vec3::new(1.0, 0.5, -2.0))]);
        assert_eq!(Op::read("moveto", &args(&["4", "5", "2"])), vec![Op::MoveTo(Vec2::new(4.0, 5.0), Some(2.0))]);
        assert_eq!(Op::read("moveto", &args(&["4", "5", "-0.4"])), vec![Op::MoveTo(Vec2::new(4.0, 5.0), Some(-0.4))]);
        assert_eq!(Op::read("nudge", &args(&["up", "fast"])), vec![Op::Nudge(Vec3::Y, true, false)]);
        // (#769: Alt held with it)
        assert_eq!(Op::read("nudge", &args(&["down", "alt"])), vec![Op::Nudge(Vec3::NEG_Y, false, true)]);
        assert_eq!(Op::read("nudge", &args(&["down", "fast", "ALT"])), vec![Op::Nudge(Vec3::NEG_Y, true, true)]);
        assert_eq!(Op::read("turn", &args(&["90"])), vec![Op::Turn(std::f32::consts::FRAC_PI_2)]);
        assert_eq!(Op::read("undo", &args(&["60"])), vec![Op::Undo(60)]);
        assert_eq!(Op::read("redo", &args(&[])), vec![Op::Redo(1)]);
        assert_eq!(Op::read("snap", &args(&["0.5", "off"])), vec![Op::Snap(Some(Some(0.5)), Some(Some(0.0)))]);
        assert_eq!(Op::read("snap", &args(&["1"])), vec![Op::Snap(Some(Some(1.0)), None)]);
        assert_eq!(Op::read("snap", &args(&["next", "next"])), vec![Op::Snap(Some(None), Some(None))]);
        assert_eq!(Op::read("paste", &args(&["3", "4"])), vec![Op::Paste(Some(Vec2::new(3.0, 4.0)))]);
        assert_eq!(Op::read("paste", &args(&[])), vec![Op::Paste(None)]);
        assert_eq!(Op::read("weapon", &args(&["Jax-iC"])), vec![Op::Weapon(Wish::Name("Jax-iC".into()))]);
        assert_eq!(Op::read("weapon", &args(&["own"])), vec![Op::Weapon(Wish::Own)]);
        assert_eq!(Op::read("weapons", &args(&[])), vec![Op::Guns(true)]);
        assert_eq!(Op::read("weapons", &args(&["off"])), vec![Op::Guns(false)]);
        for (w, a) in [("move", vec!["1"]), ("fly", vec![]), ("nudge", vec!["sideways"]), ("turn", vec!["x"]), ("snap", vec![]), ("weapon", vec![])] {
            assert!(Op::read(w, &args(&a)).is_empty(), "{w} {a:?}");
        }
    }

    /// The history keeps UNDO_STEPS steps, the oldest dropped first, and a new step after an undo
    /// drops the steps the redo had.
    #[test]
    fn the_history_keeps_its_steps() {
        let pose = |x: f32| Step::Pose { key: Key::Placed(1), from: (Transform::from_xyz(x, 0.0, 0.0), Lie::default()),
                                         to: (Transform::from_xyz(x + 1.0, 0.0, 0.0), Lie::default()) };
        let mut h = History::default();
        for k in 0..UNDO_STEPS + 20 {
            h.push(pose(k as f32));
        }
        assert_eq!((h.steps.len(), h.at), (UNDO_STEPS, UNDO_STEPS));
        assert!(matches!(h.steps[0], Step::Pose { from, .. } if from.0.translation.x == 20.0), "the oldest went first");
        assert!(UNDO_STEPS >= 50, "the ticket asks for 50 at least");
        h.at -= 3;
        h.push(pose(-1.0));
        assert_eq!((h.steps.len(), h.at), (UNDO_STEPS - 2, UNDO_STEPS - 2), "the redo's three gave way to the new one");
        assert_eq!(h.depth(), format!("undo {} / redo 0", UNDO_STEPS - 2));
    }

    /// #1001: a door's piece stands its lift over the floor it's placed on (under it for a gate sunk
    /// into the ground), so its lowest point, where its ground is looked for, is under its origin by
    /// it (the depth Alt set it to added back), a move down stops it standing on the floor, its height
    /// over the floor the same as in its level, and Alt takes it on under; a piece of no lift as
    /// before, its origin its lowest point.
    #[test]
    fn a_door_s_lowest_point_is_its_lift_under_its_origin() {
        let listed = |lift: f32, y: f32, sunk: f32| {
            let mut p = Placements::default();
            p.sink_next(1, sunk);
            let thing = Thing::Scenery { zone: "m09_b".into(), kind: 0xE509_629F, archetype: 1, light: LightUse::Level, door: default(), lift: Some(lift) };
            p.add_as(1, thing, Vec3::new(0.0, y, 0.0), 0.0, false, None);
            p.get(1).expect("listed").clone()
        };
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        // on ground at 10: an iris 4.2 over it, a sunk palisade 0.89 under it, a wall on it
        for (lift, y) in [(4.2, 14.2), (-0.89, 9.11), (0.0, 10.0)] {
            let p = listed(lift, y, 0.0);
            assert!(near(listed_base(&p), 10.0) && near(listed_rest(&p, y), lift), "{lift}: {}", listed_base(&p));
            // moved up 2 m since its listing: its least height is as far over the ground, and more
            assert!(near(listed_rest(&p, y + 2.0), lift + 2.0));
            // Page Down to the ground stops it on it (its origin `lift` over), Alt goes under it
            let up = UpDown { rest: Some(listed_rest(&p, y)), sinks: true, sunk: 0.0, placed: true };
            let (stop, lie) = up.to(y - 1.0, y, 10.0, false);
            assert!(near(stop, y) && lie == Lie::default(), "{lift}: {stop}");
            let (under, lie) = up.to(y - 0.5, y, 10.0, true);
            assert!(near(under, y - 0.5) && near(lie.sunk, 0.5) && !lie.air, "{lift}: {under} {lie:?}");
            // set 0.5 in with Alt, its ground is still the floor
            assert!(near(listed_base(&listed(lift, y - 0.5, 0.5)), 10.0));
        }
    }

    /// A step's word: a turn where it stood, else a move; a placing; a deletion.
    #[test]
    fn a_step_says_what_it_was() {
        let a = Transform::from_xyz(1.0, 0.0, 0.0);
        let turned = a.with_rotation(Quat::from_rotation_y(0.5));
        let on = Lie::default();
        assert_eq!(Step::Pose { key: Key::Placed(1), from: (a, on), to: (turned, on) }.word(), "turn");
        assert_eq!(Step::Pose { key: Key::Placed(1), from: (a, on), to: (Transform::from_xyz(2.0, 0.0, 0.0), on) }.word(), "move");
        // (#769: taken into the ground where it stood is a move)
        let under = Transform::from_xyz(1.0, -0.4, 0.0);
        assert_eq!(Step::Pose { key: Key::Placed(1), from: (a, on), to: (under, Lie { air: false, sunk: 0.4 }) }.word(), "move");
        assert_eq!(Step::Add { key: Key::Level(3), record: None }.word(), "placing");
        assert_eq!(Step::Remove { key: Key::Level(3), record: None, pose: a, stand: false }.word(), "deletion");
        assert_eq!(Step::Weapon { key: Key::Placed(3), from: None, to: Some(7) }.word(), "weapon");
        // (#725: a door's setting, and its switch moved, and deleted; a switch's step is the door's settings)
        let (was, back) = (DoorSet::default().opened(Opens::Green), Key::Switch { door: 3, back: true });
        let hung = |at: SwitchAt| DoorSet { switches: [SwitchAt::Beside, at], ..was };
        assert_eq!(Step::Door { key: back.door(), from: DoorSet::default(), to: was }.word(), "door");
        assert_eq!(Step::Door { key: back, from: was, to: hung(SwitchAt::At { at: Vec3::X, yaw: 0.0 }) }.word(), "move");
        assert_eq!(Step::Door { key: back, from: was, to: hung(SwitchAt::Off) }.word(), "deletion");
        assert_eq!((back.door(), Key::Level(3).door()), (Key::Placed(3), Key::Level(3)));
    }

    /// The grid rounds to its step (off leaves it as it is); a pose's yaw is its turn about the
    /// vertical, and a turn about the vertical adds to it exactly whatever its other turns (a gun lying
    /// on its side); the arrows' way is the nearest world axis.
    #[test]
    fn the_snap_and_the_yaw() {
        assert_eq!(on_grid(1.26, 0.5), 1.5);
        assert_eq!(on_grid(-0.74, 0.5), -0.5);
        assert_eq!(on_grid(1.26, 0.0), 1.26);
        assert!((yaw_of(&Transform::from_rotation(Quat::from_rotation_y(0.7))) - 0.7).abs() < 1e-5);
        let side = Quat::from_rotation_y(0.7) * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_x(0.3);
        let (t, turned) = (Transform::from_rotation(side), Transform::from_rotation(Quat::from_rotation_y(0.4) * side));
        let by = wrap_angle(yaw_of(&turned) - yaw_of(&t));
        assert!((by - 0.4).abs() < 1e-4, "{by}");
        let s = Snap { grid: 2, angle: 2 };
        assert_eq!((s.grid(), s.angle().to_degrees().round(), s.turn().to_degrees().round()), (0.5, 15.0, 15.0));
        assert_eq!((format!("{:.0}", degrees(-1e-7)), format!("{:.0}", degrees(-0.4f32.to_radians()))), ("0".into(), "0".into()));
        assert_eq!(Snap::default().turn(), TURN_STEP);
        assert_eq!(axis(Vec3::new(0.8, 0.0, -0.6)), Vec3::X);
        assert_eq!(axis(Vec3::new(0.3, 0.0, -0.9)), Vec3::NEG_Z);
    }

    /// The hook's drag goes from its start to its end over its time, eased, and stays at the end.
    #[test]
    fn the_hook_drag_moves_the_pointer() {
        let mut d = HookDrag { from: Vec2::new(-0.5, 0.0), to: Vec2::new(0.5, 0.0), secs: 1.0, t: 0.0, shift: false, alt: false };
        assert_eq!(d.pointer(), d.from);
        d.t = 0.5;
        assert!(d.pointer().distance(Vec2::ZERO) < 1e-5);
        d.t = 2.0;
        assert_eq!(d.pointer(), d.to);
        // (the hook's window places, from the top left, made the view's: up positive)
        let w = HookDrag::from_hook(Vec2::ZERO, Vec2::new(1.0, 0.75), 1.0, false, false);
        assert_eq!((w.from, w.to, w.t), (Vec2::new(-1.0, 1.0), Vec2::new(1.0, -0.5), 0.0));
        // (Shift and Alt held all along it, #769)
        let held = HookDrag::from_hook(Vec2::ZERO, Vec2::ONE, 1.0, true, true);
        assert!(held.shift && held.alt && !w.alt);
    }

    /// #769: a move down stops where a placed piece's or object's lowest point meets the ground (its
    /// origin `rest` over it), as before; with Alt it goes on under it, set into it as deep as its
    /// lowest point is under it; one set into it goes no deeper without Alt, isn't popped up onto the
    /// ground, and rises by the step, in the air once over the stop. What doesn't sink (an NPC, a loose
    /// object, a light) stops with Alt as without; a level object has no stop either way.
    #[test]
    fn alt_takes_it_under_the_ground() {
        let (ground, rest) = (10.0, 0.3);
        let piece = UpDown { rest: Some(rest), sinks: true, sunk: 0.0, placed: true };
        // (on the ground at 10.3: Page Down to 9.8 stops at 10.3 without Alt, goes there with it)
        assert_eq!(piece.to(9.8, 10.3, ground, false), (10.3, Lie::default()));
        let (y, lie) = piece.to(9.8, 10.3, ground, true);
        assert_eq!(y, 9.8);
        assert!(!lie.air && (lie.sunk - 0.5).abs() < 1e-5, "{lie:?}");
        assert_eq!(lie.words(), ", 0.50 m under the ground");
        // (up with Alt as without, in the air past the stop)
        assert_eq!(piece.to(11.3, 10.3, ground, true), piece.to(11.3, 10.3, ground, false));
        assert!(piece.to(11.3, 10.3, ground, false).1.air);
        // (the review's: taken up with Alt under a low walkway, its floor at 12, it stops on it as
        // without, not inside it; Alt lifts the stop only going down)
        assert_eq!(piece.to(10.8, 10.3, 12.0, true), piece.to(10.8, 10.3, 12.0, false));
        assert_eq!(piece.to(10.8, 10.3, 12.0, true).0, 12.3);
        // (the review's: a depth worked out again in its last bits is as deep, "is there already")
        let deep = Lie { air: false, sunk: 0.4 };
        assert!(deep.same_as(&Lie { sunk: 0.4 + 1e-7, ..deep }) && deep.same_as(&deep));
        assert!(!deep.same_as(&Lie { sunk: 0.41, ..deep }) && !deep.same_as(&Lie { air: true, ..deep }));
        // (set 0.5 m in: no deeper without Alt, nor up onto the ground; up by the step, out and in the air)
        let sunk = UpDown { sunk: 0.5, ..piece };
        assert_eq!(sunk.to(9.3, 9.8, ground, false).0, 9.8);
        assert!((sunk.to(9.3, 9.8, ground, false).1.sunk - 0.5).abs() < 1e-5);
        assert_eq!(sunk.to(9.3, 9.8, ground, true).0, 9.3);
        let (y, lie) = sunk.to(10.3, 9.8, ground, false);
        assert_eq!((y, lie), (10.3, Lie::default()));
        assert!(sunk.to(10.8, 9.8, ground, false).1.air);
        // (an NPC's, a loose object's or a light's stop holds with Alt; a level object's none, never set in)
        let keeps = UpDown { rest: Some(0.0), sinks: false, sunk: 0.0, placed: true };
        assert_eq!(keeps.to(9.5, 10.0, ground, true), (10.0, Lie::default()));
        let level = UpDown { rest: None, sinks: false, sunk: 0.0, placed: false };
        assert_eq!(level.to(9.5, 10.0, ground, true), (9.5, Lie::default()));
        // (a rounding of the floor's height isn't a depth; a centimetre is)
        assert_eq!((depth_under(ground, ground - 0.001), depth_under(ground, ground + 1.0)), (0.0, 0.0));
        assert!((depth_under(ground, ground - 0.01) - 0.01).abs() < 1e-5);
        // (a copy keeps the depth its height gives, but one in the air)
        let rock = Thing::Scenery { zone: "e34".into(), kind: 3, archetype: 4, light: LightUse::Level, door: default(), lift: Some(0.0) };
        let npc = Thing::Npc { id: 1, kind: 2, team: 0, fight: false, follow: false, frozen: false, placement: None, weapon: None };
        assert!(sinks(&rock) && !sinks(&npc));
        // (nor a hummer, the review's: its drive's wheel rays would start inside the floor)
        let hummer = Thing::Object { label: "Hummer".into(), kind: Kind::Vehicle(HUMMER), team: None, light: LightUse::Level };
        assert!(!sinks(&hummer) && class_of(&hummer) == Class::Solid);
        // (nor a ship, #1016: it stands on its legs, on the ground as an NPC is)
        let ship = super::super::placed_ships::listed(super::super::ship_kit::Model::Atlas);
        assert!(!sinks(&ship) && class_of(&ship) == Class::Ship);
        let clip = |air: bool, height: f32| Clip { thing: rock.clone(), yaw: 0.0, air, height };
        assert_eq!((clip(false, -0.4).sunk(), clip(false, 0.0).sunk(), clip(true, 2.0).sunk()), (0.4, 0.0, 0.0));
    }

    /// The tools take only the asks of their kind, and the rest wait.
    #[test]
    fn each_tool_takes_its_own_asks() {
        let npc = Thing::Npc { id: 1, kind: 2, team: 0, fight: false, follow: false, frozen: false, placement: None, weapon: None };
        let piece = Thing::Scenery { zone: "e34".into(), kind: 3, archetype: 4, light: LightUse::Indoor, door: DoorSet::default().opened(Opens::Open), lift: Some(0.0) };
        let mut asks = Asks::default();
        assert!(asks.empty());
        for (id, thing) in [(1, npc), (2, piece)] {
            asks.remake.push(Remake { id, thing, at: Vec3::ZERO, yaw: 0.0, air: false, same: true });
        }
        let npcs = asks.take(|t| matches!(t, Thing::Npc { .. }));
        assert_eq!(npcs.iter().map(|r| r.id).collect::<Vec<_>>(), vec![1]);
        assert_eq!(asks.remake.iter().map(|r| r.id).collect::<Vec<_>>(), vec![2]);
        assert!(!asks.empty());
    }

    /// The buttons and their edits line up, one each.
    #[test]
    fn every_button_has_its_edit() {
        let b = buttons(&Selection::default(), None, None, None);
        assert_eq!(b.len(), 17);
        for (k, button) in b.iter().enumerate() {
            assert!(button_op(k).is_some(), "{}", button.text);
        }
        assert!(button_op(b.len()).is_none());
        assert_eq!(button_op(6), Some(Op::TurnStep(-1.0)));
        assert_eq!(button_op(12), Some(Op::Guns(true)));
        assert!(b[12].text.starts_with("Give a weapon"));
        // (#705: the light's, lit while a piece's isn't its level's)
        assert_eq!(button_op(13), Some(Op::Light(None)));
        assert_eq!((b[13].text.as_str(), b[13].on), ("Light (M)", false));
        let lit = buttons(&Selection::default(), Some(LightUse::Indoor), None, None);
        assert_eq!((lit[13].text.as_str(), lit[13].on), ("Light: indoor (M)", true));
        assert!(!buttons(&Selection::default(), Some(LightUse::Level), None, None)[13].on);
        // (#1001, #725: a door's, lit unless it stays shut, and its leaf's, lit for one half alone)
        assert_eq!((button_op(14), button_op(15)), (Some(Op::Door(None)), Some(Op::Leaf(None))));
        assert_eq!((b[14].text.as_str(), b[14].on, b[15].text.as_str(), b[15].on), ("Door (C)", false, "Leaf (Shift+C)", false));
        let mut door = DoorSet::default();
        for (word, on) in [("shut", false), ("open", true), ("auto", true), ("green", true), ("red", true)] {
            let b = buttons(&Selection::default(), None, Some(door), None);
            assert_eq!((b[14].text.clone(), b[14].on), (format!("Door: {word} (C)"), on));
            door = door.opened(door.how.next());
        }
        for (word, on) in [("both", false), ("left", true), ("right", true)] {
            let b = buttons(&Selection::default(), None, Some(door), Some(door));
            assert_eq!((b[15].text.clone(), b[15].on), (format!("Leaf: {word} (Shift+C)"), on));
            door = door.next_half();
        }
        // (#725: whether it shuts again, plain for a door that only stands shut or open)
        assert_eq!(button_op(16), Some(Op::Stays(None)));
        for how in Opens::ALL {
            for stays_open in [false, true] {
                let b = &buttons(&Selection::default(), None, Some(DoorSet { how, stays_open, ..default() }), None)[16];
                let says = if !how.works() { "Once open (Alt+C)" } else if stays_open { "Stays open (Alt+C)" } else { "Shuts again (Alt+C)" };
                assert_eq!((b.text.as_str(), b.on), (says, how.works() && stays_open), "{how:?}");
            }
        }
        assert_eq!((b[16].text.as_str(), b[16].on), ("Once open (Alt+C)", false));
        assert_eq!((Op::read("door", &[]), Op::read("leaf", &[])), (vec![Op::Door(None)], vec![Op::Leaf(None)]));
        assert_eq!(Op::read("door", &["Open".to_string()]), [Op::Door(Some(Opens::Open))]);
        assert_eq!(Op::read("door", &["shut".to_string()]), [Op::Door(Some(Opens::Shut))]);
        assert_eq!(Op::read("door", &["automatic".to_string()]), [Op::Door(Some(Opens::Automatic))]);
        assert_eq!((Op::read("leaf", &["Left".to_string()]), Op::read("leaf", &["both".to_string()])),
                   (vec![Op::Leaf(Some(Some(Side::Left)))], vec![Op::Leaf(Some(None))]));
        assert!(Op::read("door", &["ajar".to_string()]).is_empty() && Op::read("leaf", &["middle".to_string()]).is_empty());
        assert_eq!([Op::read("stays", &[]), Op::read("stays", &["On".to_string()]), Op::read("stays", &["off".to_string()])],
                   [None, Some(true), Some(false)].map(|to| vec![Op::Stays(to)]));
        assert!(Op::read("stays", &["open".to_string()]).is_empty());
        assert_eq!(Op::read("light", &[]), [Op::Light(None)]);
        assert_eq!(Op::read("light", &["Outdoor".to_string()]), [Op::Light(Some(LightUse::Outdoor))]);
        assert!(Op::read("light", &["sideways".to_string()]).is_empty());
        assert!(b[6].text.starts_with("Turn -") && b[7].text.starts_with("Turn +"));
    }

    /// A level placement for the stand tests: its element's tag, its type, where it stands and its yaw.
    fn placement(tag: u32, kind: u32, at: Vec3, yaw: f32) -> bf_viewer::bf::level::Placement {
        bf_viewer::bf::level::Placement { tag, name: 0, kind, archetype: None, transform: Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), at),
                                          radar_contact: 0, light_usage: 0, oriented: true, radius: -1.0, placed: false, alignment: -1, static_effects: vec![] }
    }

    /// #623: a level's turret and the stand at its position are a pair both ways, as e05 places them (the
    /// stand turned with the turret); a Shrike turret has no stand, a stand alone no turret, a stand 2 cm
    /// off isn't the turret's, and another object at the turret's position isn't its stand.
    #[test]
    fn a_level_turret_and_its_stand_are_a_pair() {
        let object = h("game-object");
        let objects = [
            placement(H_TURRET_OBJECT, 1, Vec3::new(42.21, 50.95, -58.90), 0.3),
            placement(object, HUMAN_TURRET_STAND, Vec3::new(42.21, 50.95, -58.90), 0.3),
            placement(H_TURRET_OBJECT, 2, Vec3::new(-291.22, 52.40, -153.44), 0.0),
            placement(object, HUMAN_TURRET_STAND, Vec3::new(10.0, 0.0, 10.0), 0.0),
            placement(H_TURRET_OBJECT, 1, Vec3::new(10.0, 0.0, 10.02), 0.0),
            placement(object, 3, Vec3::new(42.21, 50.95, -58.90), 0.0),
        ];
        assert_eq!((stand_under(&objects, 0), turret_over(&objects, 1)), (Some(1), Some(0)));
        assert_eq!((stand_under(&objects, 2), stand_under(&objects, 4)), (None, None));
        assert_eq!((turret_over(&objects, 3), turret_over(&objects, 5), turret_over(&objects, 0)), (None, None, None));
        assert_eq!((stand_under(&objects, 1), stand_under(&objects, 9)), (None, None));
    }
}
