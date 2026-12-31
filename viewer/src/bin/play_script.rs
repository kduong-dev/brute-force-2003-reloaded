//! The level's cutscenes (#222, the tutorial's step 3 of #28; viewer/docs/cutscenes.md): the
//! .gscr scripts (bf/gscr.rs) played as default.xbe's script player plays them, their cameras,
//! the letterbox and the holds on the characters. Written from the code (the addresses are in
//! the comments and in viewer/docs/code-map/cutscenes.md, "Cutscenes"); the HUD's fade is
//! play_hud_fade.rs (#380).
//!
//! The player. Every script of the level has its own player (FUN_00174180 registers one per
//! scripts/*.gscr at load, FUN_00174460). A script-trigger's OPERATE asks it to start
//! (FUN_00204ec0: its entry's `<script command>` 0 plays it from the start, 1 plays it looped, 2
//! pauses, 3 resumes, 4 stops); the start itself happens in the player's next update (FUN_00174930 ->
//! FUN_00174b30), so two OPERATEs in one frame (the opening's two FIRST_UPDATEs, play_triggers.rs)
//! start it once. The start holds every character the script names that is in the world (FUN_00174e10:
//! the demo's rule until #517; the game's holds only the character a player drives, todo/443-looped-
//! scripts hold-answer.md, viewer/docs/cutscenes.md "The player"). Each update
//! advances its clock by the frame's milliseconds (FUN_00174270) and runs the events that are due,
//! in order; the running paths and attachments follow (the engine's running events, by type:
//! FUN_0024ec10 over engine+0x88..+0x8c); once its time is strictly past `duration` (0x24dec8) it
//! stops (FUN_00174bd0), releasing the characters it held (FUN_00174e70). A script played looped
//! (the engine's flag +0x56, #443) isn't stopped there: its engine stops and plays again from 0 in
//! that same tick (`lap`), until a command 4. An event whose signal asks
//! something of the world (a 103 to a spawn- or warp-trigger) has it done before the next event
//! (`step`'s passes), as the game's signals act at once.
//!
//! The events (`gscr::EventKind`). USER_EVENT goes to its entity's controller (FUN_00175090 binds
//! the entities by name: a MARKER "trig" to the level trigger, "script" to the script itself, a
//! CAMERA to the level's camera-object, a COMPOUND to the character or spawn copy, a MOTION_PATH
//! to the level's path-object; a spawn copy is bound as it appears, FUN_002096e0; one not in the
//! world isn't bound, and its events are lost):
//!  * 103 on a trigger: its signal straight to the trigger's handler, from iD 0, no subject, data
//!    -1 (0x1772b0);
//!  * 101 on a camera with 0: the view cuts to it (FUN_00173270: the view's +0x8c, its cut flag),
//!    and a second value that isn't -1 is the camera's vision mode from then on (the camera's
//!    +0xd8, #783: `Cutscenes::camera_mode`); with 1-3 on a camera or the script itself:
//!    back to the game's camera (FUN_00072f00: the follow camera snaps). Only in a mission (the
//!    world's +0xbec +0x18);
//!  * 119 on a character: the cutscene flags (0x17206d, the fields FUN_001753f0 reads): the hold
//!    (char+0x834 bit 0: its AI and its player's controls off, FUN_00129470), the scripted
//!    movement (bits 0 and 1, FUN_001294a0) or the release (FUN_001294c0); a held character is
//!    released when the script stops. The tutorial's 119s all hold. A hold switches the brain
//!    off, which **cuts a 105 walk still going** where the character stands (#500,
//!    play_script_walk.rs `cut`); the scripted movement and the release don't;
//!  * 105 on a character: it walks the listed world points as its brain's route, held (0x171f7a:
//!    the points copied into the route, no search, the brain's mode 7, FUN_00036010's goal; the
//!    squad's route walk on them, #337, play_script_walk.rs);
//!  * 100 on a character: a command to its command handler (0x1722cc: vtable +0x15c), the weapon
//!    switch or the reload (#281: the openings' guns in hand, `command_100`; the crouch's toggle
//!    is logged);
//!  * 122 / 123 on the script: the world's cutscene bit on / off (0x176227 / 0x176258: world+0xc50
//!    bit 4): while it's on no input reaches the game (no menu opens, FUN_0008c8c0; the player's
//!    character doesn't move), nobody takes damage (the damage handler 0x125600) and the squad's
//!    chatter is quiet (FUN_00140a60, not done here);
//!  * 120 on the script: a screen fade (0x1761e5 -> FUN_00069780: `dur` ms, to the colour or from
//!    it, black or the event's r g b), which replaces the fade under way, the level's start one
//!    included (#390; `ScriptFade`, started by play_mission.rs `script_fades`);
//!  * 104 on a character: a clip by name on its model (0x1721ca), 113 and 115: its look and aim
//!    targets (0x171e2d / 0x171eeb), 111: its triggers held (0x17230c): `clip_104`,
//!    `look_113_115`, `fire_111` hand them to the character (play_script_body.rs, #391);
//!  * every other code (110, 114, ...: #232) is logged, not run.
//! START_PATH_ANIMATION moves its first entity (a camera, a level object such as e40's dropship, a
//! trigger) along its second (a path) over its `duration` (the event class at 0x392520: 0x275290
//! each frame): see `PathCurve`. ATTACH_ENTITY (#392, the event class at 0x3926c8: its begin
//! 0x2768d0, its update 0x276a40 each frame) has its first entity ride its second: with
//! PARENT_CHILD where it stood against it as it began (its `offset` unread), else at the parent's
//! place plus the offset in world axes, turned as the parent or looking at its origin: e40's
//! spawn-triggers under the dropship, m01_a's camera before Tex's face, m09_b's behind its marine
//! (`attach_begin`, `attach_update`). Both find their entities each frame (`bind`: a camera-object,
//! a character, a level object, a trigger), run the paths before the attachments (the engine's
//! running events by type, FUN_00250840 / FUN_0024ec10), and leave everything where it is at their
//! end or the script's stop. A level object they move is drawn there
//! (`place_objects`) and heard there (a sound-trigger on it: `Triggers::object_moved`); a trigger
//! makes its copies there (`Triggers::set_transform`).
//!
//! The end of a script (#391, `end_pass`): the engine's stop calls each running USER_EVENT's end
//! callback (0x1724f0) in the event list's order (time order, the file's among equal times:
//! `gscr::Script::parse` sorts the events, and all 179 files are written that way), before the held
//! characters are released: a 105's walk is cut where the character stands, a 113 and a 115
//! release their targets, nothing is run again.
//!
//! The letterbox (the view's +0x78..+0x80, FUN_00073460 / FUN_000734b0, its step 0x733ee): the
//! letterbox-trigger's OPERATE brings the bars in over its show-duration, its STOP takes them out
//! over its hide-duration, linearly; at full they cover 145.83 / 1000 of the screen's height at the
//! top and at the bottom (FUN_00073110: the 3D view's viewport cropped; take03's frames at 26.0
//! and 26.8 s show the same picture under the bars, so bars over the full view are the same).
//!
//! The squad's farcast. A squad member a spawn-trigger spawns isn't in the world until then (its
//! template is taken out of it as the trigger links, FUN_000dfe90): `Player::absent` (play.rs
//! `player_at_start`), until `spawn_copy` (play_triggers.rs) brings it in. The tutorial's Tex comes
//! with the opening's farcast at 17.09 s (take03's watch log: clk 17102).
//!
//! Test hooks:
//!  * BF_SCRIPT=<name>[,<s>]: plays that script at that time (sim s, default 0), as a script-trigger
//!    would. Then (and with BF_TEST_GOTO) the level's start doesn't play its scripts (the opening,
//!    which would hold the player for its 26 s) and the squad is in the world from the start, as
//!    before #222. BF_SCRIPT=off: no script plays at all.
//!    The five levels whose opening script takes down a letterbox their own FIRST_UPDATE shows
//!    (e34, m05_b, m09_a, m09_b, m09_x, #571) start without the bars too: a letterbox-trigger's
//!    show on FIRST_UPDATE is dropped under these hooks (logged under BF_SCRIPT_LOG), so the HUD
//!    is up from the first frame; a show on any other signal, and every hide, work as before.
//!  * BF_SCRIPT_LOG=1: each script's start and end, every event as it runs (the camera cuts, the
//!    paths, the holds, the signals sent, the fades asked), the letterbox and the cutscene bit.
//!  * BF_NO_FADE=1 (play_mission.rs): no level start fade, and no script's 120 either.
//!  * BF_NO_SCRIPT_BODY=1 (#391): 104, 111, 113 and 115 are logged, not run (the A / B of a capture).
//!  * BF_SCRIPT_CAM=<s>,<x>,<y>,<z>,<yaw>,<pitch>[,<across>][;...] (#391): from sim second s the view
//!    is that camera of the test's own (degrees; 90 across without a seventh value), over the
//!    game's and the script's: `view`. BF_BODY_LOG=1 is play_script_body.rs's.
//!  * BF_SCRIPT_TRACK=<s> (#392): every s seconds of a script's clock, where each thing its paths
//!    and attachments move is (`track`: a path's target, an attachment's child and parent), the
//!    numbers the #232 takes' watch logs track.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use bf_viewer::bf::gscr::{self, flags, Attach, EntityKind, EventKind, PathAnimation, Script, UserEvent};
use bf_viewer::bf::hash::h;
use bf_viewer::bf::triggers::{act, sig, Trigger};
use bf_viewer::level_scene::Placed;

use super::script_walk::{self, Walk};
use super::triggers::Triggers;
use super::*;

/// The cutscenes' state, a new one per map (`start`); their frame is the trigger runtime's
/// (play_triggers.rs `run` calls `step` after the triggers' updates and what they asked of the
/// world, so a script a trigger starts plays its first events in that frame, and what its events
/// send reaches the triggers at once); the view (the camera, the bars, the HUD) after the follow
/// camera (`view`).
pub fn plugin(app: &mut App) {
    app.init_resource::<Cutscenes>()
        .add_systems(OnEnter(AppState::Playing), start.after(setup))
        .add_systems(OnExit(AppState::Playing), finish)
        .add_systems(Update, (view.after(update_hud), ride_characters.after(update_player).before(view), place_objects.after(ride_characters))
            .run_if(in_state(AppState::Playing)));
}

/// The attachments whose parent is a character, updated once more after the characters have
/// stepped this frame (play.rs `update_player`), so what rides one is where it is now, as in the
/// game: its world update ticks the objects (FUN_000d9840 at 0xd9d0b) before the script manager
/// (FUN_00174270 at 0xd9d18), and the triggers after (FUN_000d99d0 at 0xd9d20). The demo's
/// triggers' frame, where the scripts run (`step`), comes before the characters' step, and a camera
/// on a running character was put a frame behind him (m09_b's camera_startup_02 on its marine at
/// 5.5 m/s: 0.37 m at the capture's 15 frames a second, the marine 12% smaller in the shot than
/// take03's). The update (0x276a40) is the same function of where the two stand, so a second one in
/// a frame only brings the child up to date; its end is the first's to find.
fn ride_characters(mut cs: ResMut<Cutscenes>, mut tr: ResMut<Triggers>, player: Res<Player>, squad: Res<Squad>) {
    let cs = &mut *cs;
    for k in 0..cs.players.len() {
        if !cs.players[k].playing || cs.players[k].paused {
            continue;
        }
        let now = cs.players[k].ms;
        let mut running = std::mem::take(&mut cs.players[k].running);
        for r in &mut running {
            if let Running::Attach(run) = r {
                if matches!(bind(cs, &tr, &player, &squad, run.parent), Some(Bound::Unit(_))) {
                    attach_update(cs, &mut tr, &player, &squad, run, now);
                }
            }
        }
        // (no event begins here: the list is the one taken)
        cs.players[k].running = running;
    }
}

/// The level objects a script has moved (a path, an attachment: #392) drawn where they are now:
/// their models' roots (`level_scene::Placed`, by name) put at `Cutscenes::objects`' transforms,
/// after the triggers' frame (play_triggers.rs `run`, whose `script::step` moved them) and the
/// attachments on characters (`ride_characters`). Their collision (`arena`) stays where the level
/// places them: the demo's world collision is fixed.
fn place_objects(cs: Res<Cutscenes>, mut placed: Query<(&Placed, &mut Transform)>) {
    if cs.moved.is_empty() {
        return;
    }
    for (p, mut t) in &mut placed {
        if p.name != 0 && cs.moved.contains(&p.name) {
            if let Some(m) = cs.objects.get(&p.name) {
                let to = Transform::from_matrix(*m);
                if *t != to {
                    *t = to;
                }
            }
        }
    }
}

/// The world's cutscene bit (world+0xc50 bit 4: set by a script's 122, cleared by its 123,
/// 0x176227 / 0x176258). take03's watch log: 137456 from the level's start, 137440 at clk 26188
/// (the opening's 123 at 26.176 s). Read by the systems the game's readers stand for
/// (`in_cutscene`).
static CUTSCENE: AtomicBool = AtomicBool::new(false);

/// Whether a cutscene has the world (see CUTSCENE): no menu opens (FUN_0008c8c0 opens none of the
/// players' menus while the bit is set, the objectives menu among them), the player's controls
/// are off, nobody is hurt (the damage handler 0x125600's early exit).
pub fn in_cutscene() -> bool {
    CUTSCENE.load(Ordering::Relaxed)
}

/// Sets or clears the world's cutscene bit from outside a script (#226): the level's end sets it
/// as its fade starts (FUN_000e0410, world+0xc50 |= 0x10) and the end screen as it opens
/// (0x106ef0); a restart clears it (FUN_00089da0).
pub fn set_cutscene(on: bool) {
    CUTSCENE.store(on, Ordering::Relaxed);
}

/// Whether the player's controls don't reach `p` this frame: during a cutscene, while a script
/// holds it (char+0x834 bit 0, FUN_00129530 turns its player's control off; a 105's walk holds
/// it too, bits 0 and 1), before it's in the world (`Player::absent`), while the player runs a
/// turret (FUN_0008a560 cuts the pad's controller from the body and sets char+0x834 bit 4,
/// which FUN_00129530 applies as its player's control and its brain off: play_turret_control.rs,
/// #476), and while it is parked in a hummer (play_vehicles.rs, #554: the demo's own, as the turret's
/// take-over is the pattern) or rides in one of its passengers' seats (#561, play_vehicle_riders.rs `aboard`: A gets out and the
/// d-pad hands over, the rest is off), or lies limp, thrown out of a hummer that rolled over (#668, play_vehicle_seated.rs `lying`:
/// the demo's own, until it gets up). A walk left over once the script has let it go doesn't: its release clears both bits
/// (FUN_00174e70, FUN_001294c0).
pub fn blocks_input(p: &Player) -> bool {
    blocks_orders(p) || super::vehicle_riders::aboard(p) || super::vehicle_seated::lying(p) || super::chopper_board::moving()
}

/// `blocks_input` but for a body parked in a hummer: what keeps the Squad Command menu and the hand-over off the d-pad
/// (play_squad_menu.rs). A body in a hummer (#554) still gives its squad orders, and a tap's hand-over to a squad member
/// ends the ride (play_vehicles.rs `End::Body`); a cutscene, a script's hold, a body out of the world and a turret
/// the player runs stop them as they stop its controls, and so does its climb in or out of a chopper (#985: `finish_or_board` seats
/// or lets go whoever the player is when the climb ends, so nobody may take over in the middle of one).
pub fn blocks_orders(p: &Player) -> bool {
    super::chopper_board::moving_who(p.who()) || in_cutscene() || super::score_board::is_open() || p.held || p.absent || super::turret_control::connected()
}

/// Whether the level's start has run (play_triggers.rs `run`'s first frame: `level_started`);
/// cleared as a map starts and as it ends.
static LEVEL_STARTED: AtomicBool = AtomicBool::new(false);

/// The level's start has run: its first FIRST_UPDATEs are out (play_triggers.rs `run`).
pub fn level_started() {
    LEVEL_STARTED.store(true, Ordering::Relaxed);
}

/// Whether a squad member a spawn-trigger spawns waits out of the world until it does: yes at a
/// map's start, but not with BF_TEST_GOTO or BF_SCRIPT (whose runs don't play the level's start
/// scripts, which would spawn it: see the module notes), nor once the level's start has run (the
/// map editor's Shift+F5 brings a fresh squad to the map's start after the triggers that spawn it
/// may have fired, and a spent once-only spawn-trigger never fires again). play.rs
/// `player_at_start` and `squad_at_start` ask.
pub fn spawns_wait() -> bool {
    !LEVEL_STARTED.load(Ordering::Relaxed) && std::env::var("BF_TEST_GOTO").is_err() && std::env::var("BF_SCRIPT").is_err()
}

/// The letterbox's bars at full, in thousandths of the screen's height: 145.833 (FUN_00073110 at
/// 0x731d9: the 3D viewport's top is the amount x this, truncated, and its bottom 1000 less it).
const LETTERBOX_THOUSANDTHS: f32 = 145.833;
/// The screen's lines (the game's 640 x 480), which the viewport's thousandths are turned into.
const SCREEN_LINES: f32 = 480.0;

/// The lines the bars cover, (top, bottom), with the letterbox `amount` in (the view's +0x78):
/// FUN_00073110 truncates amount x 145.833 to whole thousandths, then the viewport's top
/// (480 x those x 0.001) and bottom (480 x (1000 - those) x 0.001) to whole lines (cvttss2si,
/// 0x731ea and 0x7326f), so at full the top bar is 69 lines and the bottom 70 (480 - 410), as
/// take03's 103 and 106 rows of 720 are (#380; #248's finding). The black is what the cropped
/// viewport leaves.
fn bar_lines(amount: f32) -> (f32, f32) {
    let t = (LETTERBOX_THOUSANDTHS * amount).trunc();
    ((SCREEN_LINES * t * 0.001).trunc(), SCREEN_LINES - (SCREEN_LINES * (1000.0 - t) * 0.001).trunc())
}
/// The longest the bars take to come or go (FUN_00073460 / FUN_000734b0 clamp the duration to
/// 0..10 s).
const LETTERBOX_MAX_TIME: f32 = 10.0;
/// The game's screen: its cameras' aspect is forced to 4:3 (the camera's attach 0x6ba30: view+0x28
/// = 0.75 x view+0x24), so a camera's horizontal FOV gives the vertical one the demo's projection
/// takes.
const SCREEN_ASPECT: f32 = 4.0 / 3.0;
/// The samples a path's curve is cut into per segment for its length (the spline's +8, 16, and
/// +0xc 1/16: FUN_0028c430, FUN_0028c750).
const CURVE_SAMPLES: usize = 16;
/// Where the curve's two made-up end points come from: the curve through the first two points
/// (each doubled) at 0.1, and through the last two at 0.9, mirrored about the end points
/// (FUN_0028c430: FUN_0028b860 with 0x3dcccccd / 0x3f666666): 0.064 of the end segment out.
const CURVE_END_IN: f32 = 0.1;
const CURVE_END_OUT: f32 = 0.9;

/// The cutscenes' state (see the module notes).
#[derive(Resource, Default)]
pub struct Cutscenes {
    /// the level's scripts by name hash (`Game::scripts`)
    scripts: HashMap<u32, Arc<Script>>,
    /// the scripts that have been started (one player each), in the order they first were
    players: Vec<Playing>,
    /// the level's camera-objects by name: where each is now (paths and attachments move them)
    /// and its horizontal FOV (degrees)
    cameras: HashMap<u32, (Mat4, f32)>,
    /// the level's objects a COMPOUND entity can be bound to (FUN_00175090: the world object of
    /// its name; not a character's placement, which is a character, nor a spawn-trigger's template,
    /// out of the world) by name: where each is now (a path or an attachment moves it: e40's
    /// `shrikedrop` and the vehicles, #392)
    objects: HashMap<u32, Mat4>,
    /// the objects a script has moved: `place_objects` draws them where `objects` has them
    moved: HashSet<u32>,
    /// BF_SCRIPT_TRACK=<s>: the interval (s of a script's clock) of the track log, 0 none; and the
    /// script clock (ms) each script last printed it at
    track: f32,
    tracked: HashMap<u32, i64>,
    /// the level's paths by name
    paths: HashMap<u32, PathCurve>,
    /// the level's world points by name (105's): where, and their orientation if they have one
    points: HashMap<u32, (Vec3, Option<Quat>)>,
    /// the camera the view shows (the view's +0x8c), None the game's own
    shown: Option<u32>,
    /// the vision mode each level camera keeps (the camera object's +0xd8, which the world draw
    /// reads from the camera it draws: FUN_000e81e0, 0xe81f2-0xe81f8): a 101 cut's second value when
    /// it isn't -1 (FUN_00173270, 0x1732ab; `cut_mode`), kept for the map, so a later cut to that
    /// camera with -1 would show it again (no script does). A camera no cut has given one has 0,
    /// the normal view. Of the game's 203 101s only m01_b_vengar's cut to camera_8
    /// (`101, 3, 0, 2`) gives one, 2: Brutus's roar in the Vengar view (#783)
    modes: HashMap<u32, u8>,
    /// the letterbox: how far in (0..1), where it's going, the time left to get there (the view's
    /// +0x78, +0x7c, +0x80)
    bars: f32,
    bars_to: f32,
    bars_left: f32,
    /// requests of its own this frame (BF_SCRIPT's start; the triggers' come through
    /// `Triggers::take_cutscene`)
    requests: Vec<Request>,
    /// the fades this frame's 120s asked, in the order they ran (`take_fades`: play_mission.rs
    /// `script_fades` starts them, each replacing the one before)
    fades: Vec<ScriptFade>,
    /// BF_SCRIPT_LOG
    log: bool,
    /// BF_SCRIPT=off: nothing plays
    off: bool,
    /// BF_TEST_GOTO or BF_SCRIPT: the level's start doesn't play its scripts
    skip_start: bool,
    /// BF_SCRIPT names a script one of the level's script-triggers plays on FIRST_UPDATE (the
    /// level's own opening, `opening_scripts`): the hook plays that opening, so the letterbox
    /// the level's start shows is kept (#571; its 103 is what takes the bars down)
    plays_opening: bool,
    /// BF_SCRIPT=<name>[,<s>]: the script, when, and whether it's been asked
    hook: Option<(u32, f32, bool)>,
    /// the script whose update this frame stopped after an event that asked something of the
    /// world (`step`), to go on from
    resume: Option<usize>,
    /// whether the player's controls were off last frame (`blocks_input`), for the log
    controls_off: Option<bool>,
    /// a mission (101's cuts need one: the world's +0xbec +0x18)
    mission: bool,
    /// the sim time, for the log
    clock: f32,
    /// names for the log
    names: HashMap<u32, String>,
    /// the models of squad members `view` hid while they weren't in the world, shown again as
    /// they come (the player's own is the follow camera's to show, play.rs `follow_camera`)
    hidden: Vec<Entity>,
    /// BF_SCRIPT_CAM's cameras, by time
    test_cam: Vec<TestCam>,
}

/// One BF_SCRIPT_CAM entry: from `at` (sim s) the view is this camera: where (world), its yaw and
/// pitch (radians: 0 looks down -Z, left and up positive) and its horizontal angle across (degrees).
#[derive(Clone, Copy, Debug)]
struct TestCam {
    at: f32,
    pos: Vec3,
    yaw: f32,
    pitch: f32,
    across: f32,
}

/// BF_SCRIPT_CAM=<s>,<x>,<y>,<z>,<yaw>,<pitch>[,<across>][;...]: the entries (yaw and pitch in
/// degrees; 90 across without a seventh value). A test hook for looking at what a script's
/// cameras don't show (#391).
fn test_cams() -> Vec<TestCam> {
    let Ok(v) = std::env::var("BF_SCRIPT_CAM") else { return vec![] };
    let mut out: Vec<TestCam> = v.split(';').filter(|e| !e.trim().is_empty()).filter_map(|e| {
        let f: Vec<f32> = e.split(',').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
        (f.len() >= 6).then(|| TestCam { at: f[0], pos: Vec3::new(f[1], f[2], f[3]), yaw: f[4].to_radians(), pitch: f[5].to_radians(), across: f.get(6).copied().unwrap_or(90.0) })
    }).collect();
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}

/// A script's player (the 0x130-byte object FUN_00174620 makes): the script, whether it's
/// playing, a start asked (+0xa4), paused (+0x7c), its time (`ms`: the engine's, +0x14, which a
/// lap sets back to 0; the player's own clock, +0x88, runs on across laps and the demo keeps none),
/// the next event, its engine's events under way (the paths and the attachments: the engine's
/// running vector, engine+0x88..+0x8c, FUN_0024ec10), the characters it holds (its list at +0xc4)
/// and its engine's loop flag.
struct Playing {
    script: u32,
    playing: bool,
    restart: bool,
    paused: bool,
    ms: i64,
    /// the clock in seconds, kept whole (the manager's own, FUN_00174270, turned into ms)
    secs: f64,
    next: usize,
    running: Vec<Running>,
    held: Vec<u32>,
    /// the engine's loop flag (engine+0x56, #443): a script-trigger's command 1 sets it, its command 0
    /// clears it (FUN_00204ec0 -> the engine's vtable +0x50, 0x24dc60: the byte argument is the whole
    /// setter), and the script marker's code 110 (0x1761b0) also writes it (not run here; no script
    /// of the data has one). While it is set, a script whose time goes past its length
    /// is not ended: `lap` stops the engine and plays it again from 0 in the same tick (0x24ded4),
    /// until a command 4 stops it (`stop`). A stop leaves the flag as it was (nothing reads it then);
    /// each play request sets it anew
    looped: bool,
    /// the laps done since the last play request: the log's count, and `ends`'s test of whether a stop
    /// finds the earlier laps' 111 timed entries alive (the engine keeps no count)
    laps: u32,
}

/// An event of the script engine under way: a START_PATH_ANIMATION (vtable 0x392520, its update
/// 0x275290) or an ATTACH_ENTITY (vtable 0x3926c8, its update 0x276a40). Each runs its update every
/// tick, in the order they began (`update`), until its end; the script's stop (FUN_00174bd0) drops
/// them all and puts nothing back.
enum Running {
    Path(PathRun),
    Attach(AttachRun),
}

/// A START_PATH_ANIMATION under way: who moves, along which path, from when (ms), its parameters.
struct PathRun {
    target: EntityRef,
    path: u32,
    from: i64,
    anim: PathAnimation,
}

/// An ATTACH_ENTITY under way (the running event's record, FUN_002767e0): its child (the event's
/// first entity, +0x3c) and parent (its second, +0x40); its end in ms of the script's clock (+0x1c;
/// None for USE_SCRIPT_DURATION's -1); with PARENT_CHILD the child's transform in its parent's frame
/// taken as it began (+0x80; None when either wasn't bound then: the demo's gap, where the game's
/// begin keeps one from the transform its entities keep, so the update moves nothing); its
/// parameters; whether a child that can't be moved here has been told.
struct AttachRun {
    child: EntityRef,
    parent: EntityRef,
    end: Option<i64>,
    rel: Option<Mat4>,
    attach: Attach,
    told: bool,
}

/// A script entity as an event names it: its type, whether it's a level trigger (a MARKER with the
/// template `trig`) and its name's hash. What it's bound to is looked up from this every tick
/// (`bind`), as the engine looks the event's entities up in its entity map every tick (FUN_0024ff60
/// in 0x2768d0 and 0x276a40, 0x275290): the map always has the entity (the engine's own, made at
/// the parse); what changes is its binding, a spawn's copy bound once it's made (FUN_00174fe0), a
/// character gone no longer.
#[derive(Clone, Copy, Debug)]
struct EntityRef {
    kind: EntityKind,
    trig: bool,
    name: u32,
}

impl EntityRef {
    /// The entity of script `s` named `name` (Unknown when the script doesn't list it).
    fn of(s: &Script, name: &str) -> EntityRef {
        let e = s.entity(name);
        EntityRef { kind: e.map_or(EntityKind::Unknown, |e| e.kind), trig: e.is_some_and(|e| e.template == "trig"), name: h(name) }
    }
}

/// What a script entity is bound to in the demo's world, where a path or an attachment reads and
/// writes its transform (FUN_00175090 binds them by name: a CAMERA to the level's camera-object, a
/// COMPOUND to the world object of its name, a MARKER `trig` to the level's trigger).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bound {
    /// a level camera-object (`Cutscenes::cameras`)
    Camera(u32),
    /// a character in the world, by the name the level's triggers know it by (`unit`)
    Unit(u32),
    /// a level object (a game-object: e40's `shrikedrop`, the vehicles; `Cutscenes::objects`)
    Object(u32),
    /// a level trigger with a transform (`Triggers::transform`)
    Trigger(u32),
}

/// What the triggers ask of the cutscenes (play_triggers.rs pushes them; `step` does them).
pub enum Request {
    /// a script-trigger's OPERATE (FUN_00204ec0): its script (`script-name`), its entry's
    /// `<script command>` (0 plays from the start, 1 plays it looped, 2 pause, 3 resume, 4 stop), and
    /// the signal it came on (the level's start, FIRST_UPDATE, is skipped under BF_TEST_GOTO / BF_SCRIPT)
    Script { trigger: u32, script: u32, command: i64, signal: i64 },
    /// a letterbox-trigger's OPERATE (show) or STOP (hide), over that many seconds, and the signal
    /// it came on (a show on the level's start, FIRST_UPDATE, is skipped with the opening it
    /// belongs to under BF_TEST_GOTO / BF_SCRIPT, #571)
    Letterbox { trigger: u32, show: bool, secs: f32, signal: i64 },
}

/// The screen fade a script's code 120 asks for (the script controller's case at 0x1761e5, which
/// calls FUN_00069780): the data is `120, 1, dur=<ms>, type=<n>, color=<0|1>, r=, g=, b=`
/// (FUN_001753f0 case 0x78 reads it with the format at 0x40c6b0). The twenty uses in the game's
/// 179 scripts: black from at a script's start (1.0 s; 2.0 s in e34, e13_intro and m07_a_start;
/// 1.505 s in e16), m09_b_startup's 1.0 s to red 191 0 0 and its `dur=0` (one second) from black,
/// M09_B_Whiteout's two half seconds of white, m14_c_shield_away's two seconds of white (to and
/// from), m14_d_kill_HL's one second to white, m05_c_ship_destruction's quarter second to white,
/// m03_kingman_intro's quarter second to black and back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScriptFade {
    /// the colour: the event's r g b when its `color` is not 0 (0x1761e5 hands FUN_00069780 a
    /// pointer to them, else to three zeros), each `& 0xff` as FUN_000694f0 packs the vertex colour
    pub colour: [u8; 3],
    /// to the colour (`type` not 0: FUN_00069780's ECX, the fade's +0xf4, which FUN_000694f0 tests
    /// against 0), else from it
    pub out: bool,
    /// its time in seconds: `dur` ms as the unsigned count 0x176770 turns into float x 0.001 (the
    /// constant at 0x3a4fe4). 0 stays 0 here: FUN_00069780 makes a time under 1.19e-7 one second
    /// (`Fade::start_colour`)
    pub secs: f32,
}

impl ScriptFade {
    /// The fade a code 120's data asks for (see `ScriptFade`).
    fn read(u: &UserEvent) -> ScriptFade {
        let int = |k: &str| u.keyed(k).unwrap_or(0);
        let channel = |k: &str| (int(k) & 0xff) as u8;
        let coloured = int("color") != 0;
        ScriptFade {
            colour: if coloured { [channel("r"), channel("g"), channel("b")] } else { [0; 3] },
            out: int("type") != 0,
            secs: int("dur") as i32 as u32 as f32 * 0.001,
        }
    }
}

/// The vision mode a 101 cut gives its camera (#783): the event's second value, the record's +0x10
/// (FUN_001753f0 case 0x65 reads `%d, %d` at 0x40c6e0 for a count of 3, `101, 3, a, b`, and only the
/// first for a count of 2; FUN_00173630 makes the record with +0x10 = -1). None for -1, which
/// FUN_00173270 doesn't write (0x17329d): 136 of the game's 137 cuts (`101, 3, 0, -1`) carry it,
/// m01_b_vengar's to camera_8 (`101, 3, 0, 2`) alone a mode. The world draw has branches for 2
/// (Vengar's) and 1 (the OrgSen's). Another value, which no script gives, is kept as 0 here:
/// Reloaded's own choice. The game would draw neither vision branch for 3 or more and skip mode
/// 0's tail too (FUN_000e81e0: 0xe877f, 0xe8830, 0xe8987 -> 0xe8ad6), while FUN_000d9f00 tests
/// only for a mode that isn't 0.
fn cut_mode(u: &UserEvent) -> Option<u8> {
    let v = if u.variant == 3 && u.args.len() > 1 { u.int(1) } else { -1 };
    (v != -1).then_some(match v {
        1 => 1,
        2 => 2,
        _ => 0,
    })
}

/// The scripts the level's script-triggers play on the level's start: the `script-name` of each
/// enabled script-trigger with an OPERATE entry on FIRST_UPDATE (FUN_00204ec0 plays its script;
/// the level's start sends FIRST_UPDATE to every script-trigger, play_triggers.rs `run`). These
/// are the levels' openings (e34_startup, m09_b_startup ...), skipped under `BF_TEST_GOTO` and
/// `BF_SCRIPT` (#222); `BF_SCRIPT` naming one plays it as the level would.
fn opening_scripts(triggers: &[Trigger]) -> HashSet<u32> {
    triggers.iter()
        .filter(|t| t.tag == h("script-trigger") && t.enabled && t.entries.iter().any(|e| e.signal == sig::FIRST_UPDATE && e.action == act::OPERATE))
        .filter_map(|t| t.element.attr(h("script-name")).and_then(|v| v.as_hash()))
        .collect()
}

/// A map starts: the level's scripts, cameras, paths and points; the hooks read.
fn start(mut commands: Commands, game: Res<GameData>, map: Res<MapLevel>, current: Res<CurrentMap>) {
    CUTSCENE.store(false, Ordering::Relaxed);
    LEVEL_STARTED.store(false, Ordering::Relaxed);
    let mut cs = Cutscenes { log: std::env::var("BF_SCRIPT_LOG").is_ok(), bars_to: 0.0, test_cam: test_cams(), ..Default::default() };
    // test hook (#392): BF_SCRIPT_TRACK=<s>, the track log's interval
    cs.track = std::env::var("BF_SCRIPT_TRACK").ok().and_then(|v| v.trim().parse::<f32>().ok()).filter(|s| *s > 0.0).unwrap_or(0.0);
    let hook = std::env::var("BF_SCRIPT").ok();
    cs.off = hook.as_deref().is_some_and(|v| matches!(v.trim(), "off" | "none" | "0"));
    cs.skip_start = !spawns_wait();
    if let Some(v) = hook.filter(|_| !cs.off) {
        let mut it = v.split(',').map(str::trim);
        let name = it.next().unwrap_or("");
        let at = it.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        cs.hook = Some((h(name), at, false));
    }
    // (#571: the level's own opening played by the hook keeps the letterbox its start shows)
    if let (Some((name, _, _)), Some(level)) = (cs.hook, map.0.as_ref()) {
        cs.plays_opening = opening_scripts(&level.triggers).contains(&name);
    }
    cs.mission = map.0.is_some() && !damage::multiplayer_map(&game.0, &current.0);
    if let Some(level) = map.0.as_ref() {
        // the map's own scripts (e01's are loaded too, with its archive's audio, after the map's:
        // `load_default_level`; a name in both is the map's, `Game::scripts`)
        cs.scripts = game.0.scripts.iter().filter(|(_, s)| s.level == current.0).map(|(k, s)| (*k, Arc::new(s.clone()))).collect();
        cs.cameras = level.camera_objects.iter().map(|c| (c.name, (c.transform, 2.0 * c.half_fov))).collect();
        cs.paths = level.paths.iter().map(|p| (p.name, PathCurve::new(p))).collect();
        cs.points = level.objects.iter().filter(|o| o.name != 0)
            .map(|o| (o.name, (o.transform.w_axis.truncate(), o.oriented.then(|| Quat::from_mat4(&o.transform))))).collect();
        // (a character's placement is a character, `unit`; a spawn-trigger's template is out of the
        // world until its copy is made, FUN_000dfe90)
        let templates = level.spawn_templates();
        cs.objects = level.objects.iter().filter(|o| o.name != 0 && o.tag != h("character-object") && !templates.contains(&o.name))
            .map(|o| (o.name, o.transform)).collect();
    }
    // (the names the logs print: BF_SCRIPT_TRACK's too)
    if cs.log || cs.track > 0.0 {
        cs.names = game.0.script_names.clone();
    }
    if cs.log {
        let mut names: Vec<&str> = cs.scripts.values().map(|s| s.name.as_str()).collect();
        names.sort();
        println!("cutscenes: {} scripts ({}), {} cameras, {} paths{}", names.len(), names.join(", "), cs.cameras.len(), cs.paths.len(),
                 if cs.off { "; BF_SCRIPT=off: none plays" } else if cs.skip_start { "; the level's start plays none (BF_TEST_GOTO / BF_SCRIPT)" } else { "" });
    }
    commands.insert_resource(cs);
    // the letterbox's two bars, over everything of the game's (but the menus)
    for top in [true, false] {
        let mut node = Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), height: Val::Percent(0.0), ..default() };
        if top { node.top = Val::Px(0.0); } else { node.bottom = Val::Px(0.0); }
        commands.spawn((node, BackgroundColor(Color::BLACK), GlobalZIndex(10), LetterboxBar { top }, Name::new("letterbox bar")));
    }
}

/// Leaving the map: the cutscene bit off and the level's start undone (the next map starts
/// without either; its squad is made, `begin_play`, before it starts).
fn finish() {
    CUTSCENE.store(false, Ordering::Relaxed);
    LEVEL_STARTED.store(false, Ordering::Relaxed);
}

/// One of the letterbox's two bars (`start`): the top one or the bottom one.
#[derive(Component)]
struct LetterboxBar {
    /// the top bar (its height is `bar_lines`' first value), else the bottom's
    top: bool,
}

impl Cutscenes {
    /// A name for the log.
    fn label(&self, n: u32) -> String {
        self.names.get(&n).cloned().unwrap_or_else(|| format!("h_{n:08x}"))
    }

    /// Where the shown cutscene camera is, if one is (the view's +0x8c): the sound's listener is
    /// there while it's shown (FUN_00178c10, play_sound_triggers.rs `listener`).
    pub fn camera_at(&self) -> Option<Vec3> {
        self.shown.and_then(|c| self.cameras.get(&c)).map(|c| c.0.w_axis.truncate())
    }

    /// Whether a cutscene camera is the view at `now` (the controlled character's clock), in place of
    /// the follow camera: one `view` puts there, a level camera shown or BF_SCRIPT_CAM's. The
    /// first-person view (#268, play_first_person.rs) leaves the view to it.
    pub fn camera_shown(&self, now: f32) -> bool {
        self.test_cam.iter().any(|c| c.at <= now) || self.shown.is_some_and(|c| self.cameras.contains_key(&c))
    }

    /// The vision mode of the level camera the view shows (`modes`: 0 unless a 101 cut gave it
    /// one), None while the view is the game's own camera, whose mode is the controlled
    /// character's (play_vision.rs `mode`). The world draw takes the mode from the camera it draws
    /// (FUN_000e81e0: its draw context's +0x8c, then that camera's +0xd8), so a cutscene's picture
    /// is in its camera's mode whatever the character's is, and the character's comes back with
    /// the game's camera (#783, play_vengar.rs `view_state`). BF_SCRIPT_CAM's cameras move the
    /// picture only: the mode stays the one of the camera the game shows.
    pub fn camera_mode(&self) -> Option<u8> {
        self.shown.filter(|c| self.cameras.contains_key(c)).map(|c| self.modes.get(&c).copied().unwrap_or(0))
    }

    /// The end screen's view (#226, FUN_001092e0 as the end screen opens): the view cut to the
    /// level camera `camera` (one of the level's end cameras, play_mission.rs picks it; None
    /// keeps the view) and the letterbox in at once (FUN_00073460 with 0 s).
    pub fn end_view(&mut self, camera: Option<u32>) {
        if let Some(c) = camera.filter(|c| self.cameras.contains_key(c)) {
            self.shown = Some(c);
        }
        self.letterbox(true, 0.0);
    }

    /// Whether a cutscene is up: the cutscene bit on (a script's 122), the letterbox in or going in,
    /// or a script's camera shown. The map editor's level end (`end_all`) only ends scripts then:
    /// a zone end fed by a detector with no use limit asks on every entry, so a request with no
    /// cutscene up stops nothing (the looping ambient scripts go on); one while a cutscene is up
    /// ends it, whichever it is (#616's review).
    pub fn is_up(&self) -> bool {
        in_cutscene() || self.bars_to > 0.0 || self.shown.is_some()
    }

    /// A level-over or zone end in the map editor's play mode (#616; the demo's own rule, the game
    /// has none: there the level ends and the cutscene with it): every script stops as its own
    /// stop does (`stop`: its events' ends, the characters it held let go, so the squad is free to
    /// move again), the letterbox goes out at once, the view back to the game's camera and the
    /// cutscene bit off. The exit scripts bring the bars in and hold the squad for the level's
    /// end (e05_farcast_out's trigger_letterbox250 is never stopped, m01_b_farcast_out's likewise),
    /// which in the editor, where the level goes on, would leave full bars and no HUD.
    pub fn end_all(&mut self, player: &mut Player, squad: &mut Squad) {
        for k in 0..self.players.len() {
            stop(self, k, player, squad);
        }
        self.resume = None;
        self.bars = 0.0;
        self.bars_to = 0.0;
        self.bars_left = 0.0;
        if self.shown.take().is_some() {
            player.rig.cut = true;
        }
        CUTSCENE.store(false, Ordering::Relaxed);
        if self.log {
            println!("t {:.2}: a level's end in the map editor: the scripts stopped, the squad let go, the letterbox out", self.clock);
        }
    }

    /// The letterbox going in (FUN_00073460: toward 1 over the show time, scaled by what's left)
    /// or out (FUN_000734b0: toward 0, scaled by what's in).
    fn letterbox(&mut self, show: bool, secs: f32) {
        let secs = secs.clamp(0.0, LETTERBOX_MAX_TIME);
        if show {
            self.bars_to = 1.0;
            self.bars_left = (1.0 - self.bars) * secs;
        } else {
            self.bars_to = 0.0;
            self.bars_left = self.bars * secs;
        }
    }

    /// How far the letterbox is in (the view's +0x78, 0 out to 1 full): the mission title card's
    /// place reads it (play_title.rs).
    pub fn bars(&self) -> f32 {
        self.bars
    }

    /// The fades the scripts' 120s asked for since the last call, in the order they ran: the
    /// screen fade's system (play_mission.rs `script_fades`) starts them, so the last of a frame's is the
    /// one under way, as the game's single slot (FUN_00069780 overwrites it) leaves it.
    pub fn take_fades(&mut self) -> Vec<ScriptFade> {
        std::mem::take(&mut self.fades)
    }

    /// The letterbox's step (0x733ee): linearly to its target, there at once once the time left
    /// is under the frame's.
    fn letterbox_step(&mut self, dt: f32) {
        if self.bars == self.bars_to {
            return;
        }
        if self.bars_left <= dt {
            self.bars = self.bars_to;
            self.bars_left = 0.0;
        } else {
            self.bars += (self.bars_to - self.bars) * dt / self.bars_left;
            self.bars_left -= dt;
        }
    }
}

/// The character a script's COMPOUND entity is bound to: the unit of the world by that name
/// (`Player::trigger_name`: the spawn copy's), with whether it's the controlled one. None for one
/// not in the world (`Player::absent`, a spawn's template): the game binds an entity only to an
/// object of its name in the world (FUN_00175090 at the level's load) or to a spawn's copy as
/// it's made (FUN_002096e0 -> FUN_00174fe0), so an event for one not yet there reaches no
/// controller and is lost (the V-squad's 105s at 0.259 s, before its marines' spawns at 7.57 s).
fn unit<'a>(player: &'a mut Player, squad: &'a mut Squad, name: u32) -> Option<(&'a mut Player, bool)> {
    if name == 0 {
        return None;
    }
    if player.trigger_name == name && !player.stand_in {
        return (!player.absent).then_some((player, true));
    }
    squad.0.iter_mut().find(|m| m.trigger_name == name && !m.absent).map(|m| (m, false))
}

/// Where the cutscenes' frame is (`step`): to begin, to go on after an event whose signal asked
/// something of the world (which play_triggers.rs `run` has done since), or done.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pass {
    First,
    Resume,
    Done,
}

/// The cutscenes' frame (from play_triggers.rs `run`, after the triggers' updates and what they
/// asked of the world): the requests, then each script's update (FUN_00174930), each followed by
/// the requests its events made (a 103 to a letterbox-trigger). A script's event whose signal
/// asks something of the world (a 103 to a spawn- or warp-trigger) ends the pass there
/// (Pass::Resume): `run` does it, then the next pass goes on from that script's next event, as
/// the game's signals act at once (a spawn's copy is bound to the scripts as it's made,
/// FUN_002096e0, for the events after it in the same frame).
pub(super) fn step(cs: &mut Cutscenes, tr: &mut Triggers, player: &mut Player, squad: &mut Squad, dt: f32, pass: Pass) -> Pass {
    let (from, resumed) = match (pass, cs.resume.take()) {
        (Pass::Resume, Some(k)) => (k, true),
        _ => {
            cs.clock = player.sim_time;
            // BF_SCRIPT_LOG: the player's controls going off or coming back (last frame's)
            let off = blocks_input(player);
            if cs.log && cs.controls_off != Some(off) {
                let why = [(in_cutscene(), "the cutscene bit"), (super::score_board::is_open(), "score board"), (player.held, "held"), (player.absent, "not in the world"),
                           (super::turret_control::connected(), "on a turret"), (super::vehicles::parks(player), "in a vehicle"),
                           (super::vehicle_riders::rides(player), "riding in a vehicle"),
                           (super::vehicle_seated::lying(player), "lying limp, thrown out of a vehicle")]
                    .iter().filter(|w| w.0).map(|w| w.1).collect::<Vec<_>>().join(", ");
                println!("t {:.2}: the player's controls {}", cs.clock, if off { format!("off ({why})") } else { "back".to_string() });
            }
            cs.controls_off = Some(off);
            // test hook: BF_SCRIPT=<name>[,<s>]
            if let Some((script, at, false)) = cs.hook {
                if cs.clock >= at {
                    cs.hook = Some((script, at, true));
                    cs.requests.push(Request::Script { trigger: 0, script, command: 0, signal: -1 });
                }
            }
            take_requests(cs, tr, player, squad);
            (0, false)
        }
    };
    for k in from..cs.players.len() {
        if update(cs, k, tr, player, squad, dt, resumed && k == from) {
            cs.resume = Some(k);
            return Pass::Resume;
        }
        take_requests(cs, tr, player, squad);
    }
    Pass::Done
}

/// A character a script holds, on its list (once) for its release at the end (FUN_00174dc0 ->
/// FUN_0005eab0: the list at +0xc4).
fn hold_list(p: &mut Playing, name: u32) {
    if !p.held.contains(&name) {
        p.held.push(name);
    }
}

/// The triggers' requests (see `Request`): a script to play, pause, resume or stop (its start
/// waits for its update this frame, FUN_00174930), the letterbox.
fn take_requests(cs: &mut Cutscenes, tr: &mut Triggers, player: &mut Player, squad: &mut Squad) {
    let mut list = std::mem::take(&mut cs.requests);
    list.extend(tr.take_cutscene());
    for r in list {
        match r {
            Request::Letterbox { trigger, show, secs, signal } => {
                // #571: e34, m05_b, m09_a, m09_b and m09_x show their letterbox on their own
                // FIRST_UPDATE and only the opening's 103 takes it down (the opening, skipped
                // here, is what would): the bars stay out, as the skipped opening leaves the view
                // (a BF_SCRIPT that plays the level's own opening keeps the show: the opening sends
                // only the hide, so without it the bars could never come in)
                if show && cs.skip_start && !cs.plays_opening && signal == sig::FIRST_UPDATE {
                    if cs.log {
                        println!("t {:.2}: {}: the letterbox stays out (its show on FIRST_UPDATE, the skipped opening's; BF_TEST_GOTO / BF_SCRIPT)", cs.clock, cs.label(trigger));
                    }
                    continue;
                }
                // (a hide that finds the bars out and staying so, as the openings' under the hooks
                // leave them, #571, is logged as that: it does nothing)
                let idle = !show && cs.bars == 0.0 && cs.bars_to == 0.0;
                cs.letterbox(show, secs);
                if cs.log {
                    if idle {
                        println!("t {:.2}: {}: the letterbox out over {secs} s: already out", cs.clock, cs.label(trigger));
                    } else {
                        println!("t {:.2}: {}: the letterbox {} over {secs} s", cs.clock, cs.label(trigger), if show { "in" } else { "out" });
                    }
                }
            }
            Request::Script { trigger, script, command, signal } => {
                let by = if trigger == 0 { "BF_SCRIPT".to_string() } else { cs.label(trigger) };
                if cs.off || (cs.skip_start && signal == sig::FIRST_UPDATE) {
                    if cs.log {
                        println!("t {:.2}: {by} asks for {}: not played ({})", cs.clock, cs.label(script),
                                 if cs.off { "BF_SCRIPT=off" } else { "the level's start, under BF_TEST_GOTO / BF_SCRIPT" });
                    }
                    continue;
                }
                if !cs.scripts.contains_key(&script) {
                    if cs.log {
                        println!("t {:.2}: {by}: no script {} on this level", cs.clock, cs.label(script));
                    }
                    continue;
                }
                let k = match cs.players.iter().position(|p| p.script == script) {
                    Some(k) => k,
                    None => {
                        cs.players.push(Playing { script, playing: false, restart: false, paused: false, ms: 0, secs: 0.0, next: 0, running: vec![], held: vec![],
                                                  looped: false, laps: 0 });
                        cs.players.len() - 1
                    }
                };
                let p = &mut cs.players[k];
                match command {
                    // play from the start: +0xa4, done by the update (FUN_00174930); the engine's loop
                    // flag set at once by the OPERATE (0x24dc60): 1 plays the script looped (#443), 0 once
                    0 | 1 => (p.restart, p.looped) = (true, command == 1),
                    2 => p.paused = true,
                    3 => p.paused = false,
                    _ => {
                        stop(cs, k, player, squad);
                        continue;
                    }
                }
                if cs.log {
                    let what = match command { 0 => "plays", 1 => "plays looped", 2 => "pauses", _ => "resumes" };
                    println!("t {:.2}: {by} {what} {}", cs.clock, cs.label(script));
                }
            }
        }
    }
}

/// Script `k`'s update (FUN_00174930): its start if asked (FUN_00174b30: the characters it names
/// held, FUN_00174e10), its clock on by the frame (not while paused), the events now due, its
/// paths, and its end once the clock is past `duration` (FUN_00174bd0; a looped script's lap
/// instead, `lap`, whose events at 0 follow at once). True when it stopped after an event that
/// asked something of the world (`step`); `resumed`, it goes on from there (its start and clock
/// done).
fn update(cs: &mut Cutscenes, k: usize, tr: &mut Triggers, player: &mut Player, squad: &mut Squad, dt: f32, resumed: bool) -> bool {
    let script = cs.players[k].script;
    if !resumed && !cs.players[k].restart && (!cs.players[k].playing || cs.players[k].paused) {
        return false;
    }
    let Some(s) = cs.scripts.get(&script).cloned() else { return false };
    if !resumed && cs.players[k].restart {
        // (a script played again while it plays ends its events first: the engine's reset, whose
        // callbacks aren't read, taken as the stop's)
        if cs.players[k].playing {
            end_pass(cs, script, cs.players[k].next, player, squad);
        }
        let held = std::mem::take(&mut cs.players[k].held);
        release(&held, player, squad);
        let p = &mut cs.players[k];
        (p.restart, p.playing, p.paused, p.ms, p.secs, p.next, p.laps) = (false, true, false, 0, 0.0, 0, 0);
        p.running.clear();
        cs.tracked.remove(&script);
        // every character it names that's in the world, held: the demo's rule until #517. The game's
        // (FUN_00174e10 -> FUN_00174cd0) holds only the one a player drives (todo/443-looped-scripts
        // hold-answer.md); one not in the world yet isn't bound to the script)
        let mut held: Vec<u32> = vec![];
        for e in s.entities.iter().filter(|e| e.kind == EntityKind::Compound) {
            if let Some((u, _)) = unit(player, squad, e.hash) {
                u.held = true;
                if !held.contains(&e.hash) {
                    held.push(e.hash);
                }
            }
        }
        if cs.log {
            println!("t {:.2}: {} starts ({:.3} s, {} events){}", cs.clock, s.name, s.duration, s.events.len(),
                     if held.is_empty() { String::new() } else { format!(": holds {}", held.iter().map(|&n| cs.label(n)).collect::<Vec<_>>().join(", ")) });
        }
        cs.players[k].held = held;
    }
    if !cs.players[k].playing || cs.players[k].paused {
        return false;
    }
    // the clock in whole ms (FUN_00174270 carries the fraction over)
    let p = &mut cs.players[k];
    if !resumed {
        p.secs += dt as f64;
        p.ms = (p.secs * 1000.0) as i64;
    }
    let now = p.ms;
    while let Some(ev) = s.events.get(cs.players[k].next) {
        if ((ev.time as f64) * 1000.0).round() as i64 > now {
            break;
        }
        cs.players[k].next += 1;
        event(cs, k, &s, ev, tr, player, squad);
        // (a spawn, a warp asked: done before the next event)
        if tr.has_acts() {
            return true;
        }
    }
    // the engine's events under way (each one's update, the path's 0x275290 and the attachment's
    // 0x276a40, until its end): the paths first, then the attachments, as the game's engine runs
    // them. Its advance (0x24ddc0, vtable 0x393ae0 +0x68) begins the due events (FUN_0024e860), which
    // keep its running events (engine+0x88..+0x8c) std::sorted by their type (FUN_00250840, the
    // comparator at 0x250ecf-0x250ed7: USER_EVENT 1, START_PATH_ANIMATION 6, ATTACH_ENTITY 8), and
    // FUN_0024ec10 updates them in that order. So the attachments read the ship after its path has
    // moved it that tick: take05/06's spawn-triggers ride at the dropship's own place less
    // (11.4-11.5, -25.0, -1.2) all the way, where a tick behind it (7 m/s) they'd be 11.7 in x. Within
    // a type the sort isn't stable; here they keep the order they began (no event of the data
    // depends on another of its type)
    let mut running = std::mem::take(&mut cs.players[k].running);
    let mut ended = vec![false; running.len()];
    for attachments in [false, true] {
        for (r, end) in running.iter_mut().zip(ended.iter_mut()) {
            match r {
                Running::Path(run) if !attachments => {
                    *end = follow(cs, tr, player, squad, run, now);
                    if *end && cs.log {
                        println!("t {:.2}: {}: {} reaches the end of {}", cs.clock, s.name, cs.label(run.target.name), cs.label(run.path));
                    }
                }
                Running::Attach(run) if attachments => {
                    *end = attach_update(cs, tr, player, squad, run, now);
                    if *end && cs.log {
                        println!("t {:.2}: {}: {}'s attachment to {} ends: it stays where it is", cs.clock, s.name, cs.label(run.child.name),
                                 cs.label(run.parent.name));
                    }
                }
                _ => {}
            }
        }
    }
    let mut keep: Vec<Running> = running.into_iter().zip(ended).filter(|(_, end)| !end).map(|(r, _)| r).collect();
    // (the events this frame began are among these, updated again here as the game's tick begins
    // its due events and then updates every running one, FUN_0024e860 / FUN_0024ec10; nothing is
    // pushed during the pass, so the list only takes the ones kept)
    let p = &mut cs.players[k];
    keep.append(&mut p.running);
    p.running = keep;
    track(cs, k, player, squad, tr, now);
    // the engine's end test (0x24dec8: `cmp ebp, [esi+0x10]` / `jbe`, the time must be strictly more than
    // the length, #443; the demo's was `>=`)
    // (the length is unsigned in the game; a negative one is taken as 0 here, so the lap's recursion below
    // can't run away: the time after a lap is 0, which isn't past a length of 0 or more)
    let length = ((s.duration as f64 * 1000.0).round() as i64).max(0);
    if now > length {
        if cs.players[k].looped {
            // (the loop flag set, 0x24decd: the engine stops and plays again from 0 in this same call,
            // and the player isn't told: its update goes on from the new time, `lap`)
            lap(cs, k, now, &s, player, squad);
            return update(cs, k, tr, player, squad, dt, true);
        }
        stop(cs, k, player, squad);
    }
    false
}

/// A looped script's lap (#443; the loop branch of the engine's advance, 0x24ded4-0x24dee4, taken when
/// its time `over` (ms) is strictly past the length with the loop flag set): **the engine's stop**
/// (vtable +0x5c, 0x24dd40) **and its play from 0** (+0x58, 0x24dc80, whose advance by 0 begins the
/// events at time 0 and updates the running ones at 0: the caller's `update` goes on at the new time,
/// in the same tick), and nothing of the player's:
///  * the stop calls every running USER_EVENT's end callback in the event list's order (FUN_0024ec90:
///    `ends`: a 105's walk cut where the character stands, a 113 and a 115 releasing their targets,
///    the new lap's events setting them again) and drops the running paths and attachments where they
///    are, nothing put back; the events pending are the whole list again (`next` 0), the time 0, so the
///    **overshoot is lost**: a lap lasts the length plus under one tick (todo/443 take01-take05: the
///    time at the loop was 5639-5677 ms for m01_brutus_idle's 5638 ms length, 5617-5710 for m05_a's
///    5613, 30059-30079 for m09_b's 30051; the laps by the app clock 5.64-5.68, 5.62-5.69 and 30.06-30.07
///    s apart, every lap with its 104 begun in the same tick);
///  * what a restart (FUN_00174b30) or a stop (FUN_00174bd0) does to the player isn't done: nobody is
///    held again or released (`held` and the characters' holds stay as they are: m01_a's Brutus stays
///    held at every lap, take01's +0x834), the rate and the pause stay, the timed entries (the 111's
///    fire, the 113 / 115's own lengths: #441, not done here) run on, and the player's clock keeps
///    counting (take01's `player_clock`). So a 111's fire request, which only its timed entry ends
///    in the game, isn't let go here, where the demo's `ends` does at a stop.
/// Only a script-trigger's command 4 ends a loop (`stop`); a command 0 plays it once more without the
/// flag, and a DISABLE of its script-trigger stops nothing.
fn lap(cs: &mut Cutscenes, k: usize, over: i64, s: &Script, player: &mut Player, squad: &mut Squad) {
    let script = cs.players[k].script;
    ends(cs, script, cs.players[k].next, player, squad, true);
    let p = &mut cs.players[k];
    (p.ms, p.secs, p.next) = (0, 0.0, 0);
    p.running.clear();
    p.laps += 1;
    cs.tracked.remove(&script);
    if cs.log {
        println!("t {:.2}: {} loops (lap {}: its time {over} ms is past its {:.0} ms length): it stops and plays again from 0", cs.clock, s.name,
                 cs.players[k].laps, s.duration as f64 * 1000.0);
    }
}

/// The end-of-script pass (#391): the engine's stop (FUN_00174bd0 -> its vtable +0x5c) calls the end
/// callback of every running USER_EVENT (0x1724f0, slot 4 of the COMPOUND controller's
/// IUserEventControl), in the event list's order, before the held characters are released: time
/// order, the file's among equal times (`Script::parse` sorts the events by time, stably, and the
/// game's 179 files are written in time order, so the list is the file's own). Every
/// USER_EVENT runs until the stop (the parser sets USE_SCRIPT_DURATION on a record with no
/// `duration`, which none has), so it is the burst the tap saw at the end of every script, whose
/// first 100 / 104 / 105 hits looked like "the 100 / 104 / 105 events run again". What the callback
/// does: **105** ends the scripted walk (FUN_00018330: the brain back to its earlier state, and a
/// request for the idle motion): a character whose walk hasn't arrived is cut where it stands, with
/// no snap to the walk's last point; **113** and **115** release their targets (FUN_0008f6a0 on
/// char+0x64c / +0x684); a 111, 100, 104, 119 and the other codes nothing. Nothing is run again. (The
/// walk's arrival ends it the same way mid-script, the tap's MARKER hits at 21.8, 22.5 and 23.1
/// s: play_script_walk.rs `step` ends a walk there.) Only the events that have begun: `ran` is how many.
/// At a script's stop or restart; a loop's lap is `ends` with `lapping`.
fn end_pass(cs: &Cutscenes, script: u32, ran: usize, player: &mut Player, squad: &mut Squad) {
    ends(cs, script, ran, player, squad, false);
}

/// The running events' end callbacks (`end_pass`): the engine's stop (0x24dd40 -> FUN_0024ec90), which
/// the script's stop, its restart and a loop's lap all do. `lapping`, at a lap (`lap`): a 111's fire
/// isn't let go. The game's callback does nothing for a 111: its fire request is set each tick by the
/// timed entry on the script's *player* (0x172490, until the event's `ms`), which only the player's
/// stop or restart frees (FUN_00174bd0, FUN_00174b30: the whole vector) and a lap leaves alone, so
/// m05_a's fire goes on across its laps (take03 / take04's outcasts). The demo, with no timed entries
/// yet (#441), holds the fire from the 111 until the stop, and a stop of a script that has lapped lets
/// go of the fire of **every** 111 of the script, not only of those begun in the lap it finds: the
/// entries of the laps before are alive too (a command 4 in the first 0.25 s of an m05_a lap, before
/// its 111s begin, still ends their fire).
fn ends(cs: &Cutscenes, script: u32, ran: usize, player: &mut Player, squad: &mut Squad, lapping: bool) {
    let Some(s) = cs.scripts.get(&script) else { return };
    let lapped = !lapping && cs.players.iter().any(|p| p.script == script && p.laps > 0);
    for (i, ev) in s.events.iter().enumerate() {
        let EventKind::User(u) = &ev.kind else { continue };
        // (only the events begun in this lap have an end to call, but a 111 of an earlier lap has its timed entry)
        if i >= ran && !(lapped && u.code == 111) {
            continue;
        }
        let first = ev.entities.first().map(String::as_str).unwrap_or("");
        if s.entity(first).is_none_or(|e| e.kind != EntityKind::Compound) || !matches!(u.code, 105 | 111 | 113 | 115) {
            continue;
        }
        let Some((c, _)) = unit(player, squad, h(first)) else { continue };
        match u.code {
            105 => {
                let short = c.script_walk.goal().map(|g| Vec2::new(g.x - c.position.x, g.z - c.position.z).length());
                if cs.log {
                    println!("t {:.2}: {} ends: {first}'s 105 ends{}", cs.clock, s.name, match short {
                        Some(d) => format!(": its walk is cut where it stands, {d:.1} m short of its last point at {:.1} {:.1}", c.position.x, c.position.z),
                        None => ": its walk was done".to_string(),
                    });
                }
                script_walk::stop(c);
            }
            113 => {
                if cs.log && c.body.look.is_some() {
                    println!("t {:.2}: {} ends: {first}'s 113 releases its look target", cs.clock, s.name);
                }
                c.body.look = None;
            }
            115 => {
                if cs.log && c.body.aim.is_some() {
                    println!("t {:.2}: {} ends: {first}'s 115 releases its aim target", cs.clock, s.name);
                }
                c.body.aim = None;
            }
            // (111: the game's callback does nothing: the request lives one weapon update, so the fire
            // stops as the per-tick method that sets it again, 0x172494, stops being called; a lap
            // doesn't stop that, see `ends`)
            _ if lapping => {}
            _ => {
                if cs.log && c.body.fire {
                    println!("t {:.2}: {} ends: {first}'s 111 lets go of the triggers", cs.clock, s.name);
                }
                c.body.fire = false;
            }
        }
    }
}

/// Script `k` stops (FUN_00174bd0): the events' end callbacks (`end_pass`), its paths and
/// attachments dropped where they are (nothing put back: an attached child stays where it was
/// last put, a path's target where its path left it), the characters it held released
/// (FUN_00174e70: char+0x834 bits 0 and 1 cleared).
fn stop(cs: &mut Cutscenes, k: usize, player: &mut Player, squad: &mut Squad) {
    if cs.players[k].playing {
        end_pass(cs, cs.players[k].script, cs.players[k].next, player, squad);
    }
    let p = &mut cs.players[k];
    let was = p.playing;
    p.playing = false;
    p.restart = false;
    p.running.clear();
    let held = std::mem::take(&mut p.held);
    let script = p.script;
    release(&held, player, squad);
    if cs.log && was {
        println!("t {:.2}: {} ends{}", cs.clock, cs.label(script),
                 if held.is_empty() { String::new() } else { format!(": releases {}", held.iter().map(|&n| cs.label(n)).collect::<Vec<_>>().join(", ")) });
    }
}

/// The characters a script held, released (FUN_00174e70: char+0x834 bits 0 and 1 cleared).
fn release(held: &[u32], player: &mut Player, squad: &mut Squad) {
    for &n in held {
        if let Some((u, controlled)) = unit(player, squad, n) {
            let_go(u, controlled);
        }
    }
}

/// One character let go (bits 0 and 1 cleared, FUN_00129530): the controlled one's walk ends
/// with it, its player's controls back; another's goes on, the brain's mode 7 (FUN_000182c0) that
/// the release lets it pursue (until there or stuck, play_script_walk.rs `step`).
fn let_go(u: &mut Player, controlled: bool) {
    u.held = false;
    if controlled {
        // (and its walk's stride: the controls set it again from the next frame)
        script_walk::stop(u);
        (u.move_input, u.walk) = (Vec2::ZERO, false);
    }
}

/// One event of script `s` (player `k`): see the module notes.
fn event(cs: &mut Cutscenes, k: usize, s: &Script, ev: &gscr::Event, tr: &mut Triggers, player: &mut Player, squad: &mut Squad) {
    let first = ev.entities.first().map(String::as_str).unwrap_or("");
    let entity = s.entity(first);
    let name = h(first);
    let say = |cs: &Cutscenes, what: String| {
        if cs.log {
            println!("t {:.2}: {} {:.3}: {first}: {what}", cs.clock, s.name, ev.time);
        }
    };
    match &ev.kind {
        EventKind::Path(anim) => {
            let path = ev.entities.get(1).map(|p| h(p)).unwrap_or(0);
            let target = EntityRef::of(s, first);
            // (a camera, a level object, a trigger: what the entity is bound to, #392; the game's
            // paths move cameras and, on 41 of the 154, vehicles and one damage plate: e40's `shrikedrop`)
            let bound = bind(cs, tr, player, squad, target);
            let why = match bound {
                _ if !cs.paths.contains_key(&path) => Some("no such path on the level"),
                Some(Bound::Unit(_)) => Some("a character isn't moved by a path here: none of the game's scripts does"),
                _ => None,
            };
            if let Some(why) = why {
                say(cs, format!("START_PATH_ANIMATION along {}: not run ({why})", ev.entities.get(1).map_or("-", String::as_str)));
                return;
            }
            // (a target not bound yet begins all the same and idles until it is: the path's begin,
            // 0x275250, tests no entity, and its update, 0x275290, looks the target up each tick,
            // 0x2752d6 / 0x27530d; m09's vehicles, spawn copies the demo doesn't make, idle for good)
            say(cs, format!("START_PATH_ANIMATION along {} over {:.3} s ({:.2}..{:.2}, flags {}{}){}", ev.entities[1], anim.duration, anim.start,
                            anim.stop, anim.flags, if anim.event_flags != 0 { ", by the keys' times" } else { "" },
                            match bound {
                                Some(Bound::Object(_)) => ": a level object",
                                Some(Bound::Trigger(_)) => ": a trigger",
                                None => ": its target isn't bound (a spawn's copy not made yet or one the demo doesn't make, an effect object): it idles until it is",
                                _ => "",
                            }));
            let from = (ev.time as f64 * 1000.0).round() as i64;
            let r = PathRun { target, path, from, anim: anim.clone() };
            // its first step now (the event's update runs in the frame it starts)
            let now = cs.players[k].ms;
            if !follow(cs, tr, player, squad, &r, now) {
                cs.players[k].running.push(Running::Path(r));
            }
        }
        EventKind::Attach(a) => attach_begin(cs, k, s, ev, a, tr, player, squad, &say),
        EventKind::Other(kind, _) => say(cs, format!("event type {kind}: not run")),
        EventKind::User(u) => {
            let kind = entity.map_or(EntityKind::Unknown, |e| e.kind);
            let template = entity.map_or("", |e| e.template.as_str());
            let own = kind == EntityKind::Marker && template == "script";
            match u.code {
                // 103: the signal straight to the trigger's handler (0x1772b0)
                103 if kind == EntityKind::Marker && template == "trig" => {
                    let signal = u.int(0);
                    say(cs, format!("103: {} to the trigger", sig::name(signal)));
                    if !tr.script_signal(name, signal) {
                        say(cs, "103: no such trigger on the level".into());
                    }
                }
                // 101: a cut to this camera (FUN_00173270), or back to the game's (FUN_00072f00)
                101 => {
                    let arg = u.int(0);
                    if !cs.mission {
                        say(cs, "101: not in a mission: no cut (the world's +0xbec +0x18)".into());
                    } else if arg == 0 && kind == EntityKind::Camera {
                        if !cs.cameras.contains_key(&name) {
                            // (no level camera of that name: the script's own copy stands in,
                            // its fovh taken as the whole horizontal angle: a guess)
                            if let Some(e) = entity {
                                let mut m = Mat4::from_mat3(e.orient);
                                m.w_axis = e.pos.extend(1.0);
                                cs.cameras.insert(name, (m, e.camera.map_or(70.0, |c| c.fovh)));
                            }
                        }
                        cs.shown = Some(name);
                        // (its second value, unless -1, the camera's vision mode from now on, #783)
                        let mode = cut_mode(u);
                        if let Some(m) = mode {
                            cs.modes.insert(name, m);
                        }
                        say(cs, format!("101: the view cuts to it (FOV {:.0} across){}", cs.cameras.get(&name).map_or(0.0, |c| c.1),
                                        mode.map_or(String::new(), |m| format!(", the camera's vision mode {m} (no fade)"))));
                    } else if (own && (1..=3).contains(&arg)) || (arg == 1 && kind == EntityKind::Camera) {
                        // (the script's own 1-3, 0x1761b0; a camera's 1 hands it to the script's,
                        // 0x1732c0, whose 2 and 3 do nothing. Neither reads a second value:
                        // m01_b_vengar's `101, 3, 3, 0` writes no mode, and the game's camera
                        // shows the controlled character's again, #783)
                        cs.shown = None;
                        // the follow camera snaps (the view's cut flag, +0xc8: play_camera.rs
                        // `Rig::cut`)
                        player.rig.cut = true;
                        say(cs, format!("101 {arg}: back to the game's camera"));
                    } else {
                        say(cs, format!("101 {arg}: nothing (a {kind:?})"));
                    }
                }
                122 if own => {
                    CUTSCENE.store(true, Ordering::Relaxed);
                    say(cs, "122: the cutscene bit on (no input, no damage, no menus)".into());
                }
                123 if own => {
                    CUTSCENE.store(false, Ordering::Relaxed);
                    say(cs, "123: the cutscene bit off".into());
                }
                // 120: a screen fade (0x1761e5 -> FUN_00069780), queued for play_mission.rs
                // `script_fades`, which starts it over whatever fade is under way
                120 if own => {
                    let f = ScriptFade::read(u);
                    cs.fades.push(f);
                    say(cs, format!("120: a fade {} {:?} over {} s{}", if f.out { "to" } else { "from" }, f.colour, f.secs,
                                    if f.secs > 1.192_092_9e-7 { "" } else { " (a time of 0 is one second)" }));
                }
                119 if kind == EntityKind::Compound => flags_119(cs, k, name, u, player, squad, &say),
                105 if kind == EntityKind::Compound => walk_105(cs, k, name, u, player, squad, &say),
                100 if kind == EntityKind::Compound => command_100(cs, name, u, player, squad, &say),
                // (BF_NO_SCRIPT_BODY=1: these four are logged only, as before #391: the A / B of a capture)
                104 | 111 | 113 | 115 if kind == EntityKind::Compound && std::env::var("BF_NO_SCRIPT_BODY").is_ok() => {
                    say(cs, format!("{} ({}): not run (BF_NO_SCRIPT_BODY)", u.code, u.raw));
                }
                104 if kind == EntityKind::Compound => clip_104(cs, name, u, player, squad, &say),
                113 | 115 if kind == EntityKind::Compound => look_113_115(cs, name, ev, u, player, squad, &say),
                111 if kind == EntityKind::Compound => fire_111(cs, name, u, player, squad, &say),
                // (the game's twenty are all on their script's own entity; the fade is the script
                // controller's case, 0x1761e5)
                120 => say(cs, format!("120 ({}): not on the script itself (a {kind:?}): not run", u.raw)),
                c => say(cs, format!("{c} ({}): not run (#232)", u.raw)),
            }
        }
    }
}

/// 119 on a character (0x17206d; its twelve fields as FUN_001753f0 stores them, v0..v11 in the
/// data's order). With v0 or v9 set (0x172121) it joins the script's list, released at its end
/// (FUN_00174dc0), then (0x17214b-0x17218e) v0 without v1, or v9 without v10, hold it
/// (FUN_00129470), else v0 with v1 hands it to the script's movement (FUN_001294a0); and apart
/// from those, v9 with v10 release it (FUN_001294c0), last. The hold (FUN_00129470) switches the
/// brain off, which **cuts a 105 walk under way** where the character stands (#500,
/// play_script_walk.rs `cut`); the hand-over doesn't, nor does a 119 that releases as well. The
/// others (v6 an entity flag, v2 / v7 the character's FUN_001268b0, v8, v11 its brain reset) are
/// logged. One not in the world gets nothing (`unit`).
#[allow(clippy::too_many_arguments)]
fn flags_119(cs: &mut Cutscenes, k: usize, name: u32, u: &UserEvent, player: &mut Player, squad: &mut Squad,
             say: &dyn Fn(&Cutscenes, String)) {
    let v: Vec<bool> = (0..12).map(|i| u.int(i) != 0).collect();
    // (the scripted movement, v0 with v1, holds it as the hold does: its brain the script's, which
    // nothing moves here but a 105)
    let hold = (v[0] && !v[1]) || (v[9] && !v[10]) || (v[0] && v[1]);
    let free = v[9] && v[10];
    // (FUN_00129470's own test, 0x17214b-0x172168: the brain off; v0 with v1 turns it on. Not when the
    // same 119 releases it, which comes last: FUN_001294c0 puts the brain back on in its mode 7 and the
    // walk goes on. No 119 of the data holds and releases at once)
    let cuts = ((v[0] && !v[1]) || (v[9] && !v[10])) && !free;
    let others: Vec<usize> = [2, 6, 7, 8, 11].into_iter().filter(|&i| v[i]).collect();
    let rest = if others.is_empty() { String::new() } else { format!("; v{others:?} not run") };
    if !(v[0] || v[9]) {
        say(cs, format!("119: no hold{rest}"));
        return;
    }
    match unit(player, squad, name) {
        Some((u, controlled)) => {
            hold_list(&mut cs.players[k], name);
            if hold {
                u.held = true;
            }
            // (a 105 walk under way is cut where the character stands; how far short of its last point
            // that leaves it is for the log, the tester's check)
            let cut = if cuts { script_walk::cut(u).map(|d| format!("; its 105 walk is cut where it stands at ({:.1}, {:.1}, {:.1}), {d:.1} m short of its last point", u.position.x, u.position.y, u.position.z)) } else { None };
            if free {
                let_go(u, controlled);
            }
            let what = match (hold, free) { (true, true) => "held, then released", (true, false) => "held", (false, true) => "released", _ => "on the list" };
            say(cs, format!("119: {what}{}{rest}", cut.unwrap_or_default()));
        }
        None => say(cs, "119: not in the world (its entity isn't bound): nothing".into()),
    }
}

/// CT_TOGGLE_WEAPON and CT_RELOAD_WEAPON (the CT_ name table 0x3c0360: the command handler
/// 0x122040's jump table 0x12276c, cases 9 and 17): two of the three commands the scripts' 100s
/// send (twenty uses: e34_startup, e40_start, E01_Startup, e05_start, e13_intro, e16_startup,
/// m09_c_intro). The third, CT_TOGGLE_CROUCH (15, 0x12247b: e34's Hawk at 16.39 and 20.69 s,
/// e13's), isn't run: the demo's squad AI sets the crouch every frame for a member the script
/// doesn't hold. The demo doesn't hold e34's Hawk at 16.39 s (her copy comes after the script's
/// start), where the game holds her from her spawn: her spawn-trigger h_ec509b25 has h_04d58c14,
/// which holds the copy as it's made (FUN_002096e0, 0x209804-0x209827; todo/443-looped-scripts
/// hold-answer.md). So the first toggle was lost and the second crouched her for the opening's
/// last seconds; the spawn's hold, once the demo reads it (#517), lets the two toggles run.
const CT_TOGGLE_WEAPON: i64 = 9;
const CT_RELOAD_WEAPON: i64 = 17;

/// 100 on a character (0x1722cc): its first value is a command for the character's command
/// handler (vtable +0x15c, 0x122040, with 0), as its player or its brain would send it:
///  * CT_TOGGLE_WEAPON (9; 0x12258c): the switch to its other weapon (play.rs `toggle_weapon`).
///    The openings switch guns this way: e34's Flint (13.06 s) and Tex (17.98 s), e40's Hawk,
///    Tex and Brutus (7.2-8.0 s), so a fresh start has Tex's LZR-50 / Jax-iC in hand (xemu's
///    reads at the first controllable frame, todo/196 notes, and take27 / take30's HUD);
///  * CT_RELOAD_WEAPON (17; 0x122069): with a gun in hand (FUN_0014d2e0: none between a switch's
///    put-away and its draw, `Player::holding`) and none in the second (FUN_0014d310), the clip
///    down a round when it isn't empty (0x12209a-0x1220c1), then the reload (FUN_00120d40,
///    play_ammo.rs): a full clip takes one round from the reserve, e40's Flint (11mm 40 -> 39) and
///    Tex (Sonic 200 -> 199: take30's "36 / 199"; xemu's read: types 1 and 3 at 39 and 199).
///
/// Any other command is logged (#232). One not in the world gets nothing (`unit`).
fn command_100(cs: &Cutscenes, name: u32, u: &UserEvent, player: &mut Player, squad: &mut Squad, say: &dyn Fn(&Cutscenes, String)) {
    let command = u.int(0);
    let Some((c, _)) = unit(player, squad, name) else {
        say(cs, format!("100 ({command}): not in the world (its entity isn't bound): nothing"));
        return;
    };
    match command {
        CT_TOGGLE_WEAPON => {
            let started = super::toggle_weapon(c);
            say(cs, format!("100: CT_TOGGLE_WEAPON: {}", if started { "the switch to its other weapon" } else { "busy, or one weapon: no switch" }));
        }
        CT_RELOAD_WEAPON => {
            let w = c.weapon;
            let reloads = c.holding && c.second.is_none();
            if reloads {
                if let Some(a) = c.ammo.get_mut(w).filter(|a| a[0] > 0) {
                    a[0] -= 1;
                }
                c.reload_wanted = true;
            }
            say(cs, format!("100: CT_RELOAD_WEAPON: {}", if reloads { "a round out of the clip, then the reload" }
                                                           else { "no gun in hand, or one in the second hand: nothing" }));
        }
        n => say(cs, format!("100 ({n}): not run (#232)")),
    }
}

/// 104 on a character (0x1721ca): the clip named by the event (a hash of `<Sc_w1_idle_cautious>`),
/// attached to its model with the transition and play rate the data gives (FUN_001171d0 ->
/// FUN_0023d240), played by its next step (play_script_body.rs `clip_step`); one still playing is
/// replaced. One not in the world gets nothing (`unit`: the data's 104 at 2.629 s on m01_a's Tex,
/// before his spawn at 6.543 s, got no hit in take02).
fn clip_104(cs: &Cutscenes, name: u32, u: &UserEvent, player: &mut Player, squad: &mut Squad, say: &dyn Fn(&Cutscenes, String)) {
    let Some(play) = u.clip() else {
        say(cs, format!("104: no clip name in '{}'", u.raw));
        return;
    };
    match unit(player, squad, name) {
        Some((c, _)) => {
            say(cs, format!("104: the clip {} (rate {}, eased in over {} s, mode {}; {} ms is no end)", play.name, play.rate, play.ease, play.mode, play.ms));
            c.body.clip = Some(script_body::Clip::new(play));
        }
        None => say(cs, format!("104 ({}): not in the world (its entity isn't bound): nothing", play.name)),
    }
}

/// 113 and 115 on a character (0x171e2d / 0x171eeb, FUN_001200d0 / FUN_001201b0): its look target
/// (113) or aim target (115) becomes the event's second entity: a character in the world (the point
/// its head was at, less its position, kept: the look point follows its position, FUN_0011fd90), or
/// any other object of the level (a barrel: its place). An entity not in the world is no object:
/// the setter then only clears the old target. The target stays until the script stops (the end
/// callback) or another event replaces it: the event's `ms` is not honoured. One not in the world
/// gets nothing (`unit`).
fn look_113_115(cs: &Cutscenes, name: u32, ev: &gscr::Event, u: &UserEvent, player: &mut Player, squad: &mut Squad, say: &dyn Fn(&Cutscenes, String)) {
    let aim = u.code == 115;
    let what = if aim { "115: aims at" } else { "113: looks at" };
    let second = ev.entities.get(1).map(String::as_str).unwrap_or("");
    let target_name = h(second);
    let target = match unit(player, squad, target_name) {
        Some((t, _)) => Some(script_body::Target::Unit { name: target_name, offset: script_body::head_offset(t) }),
        None => cs.points.get(&target_name).map(|(at, _)| script_body::Target::At(*at)),
    };
    match unit(player, squad, name) {
        Some((c, _)) => {
            let seen = target.map(|target| script_body::Seen { target, point: None });
            if aim {
                c.body.aim = seen;
            } else {
                c.body.look = seen;
            }
            let how = match target {
                Some(script_body::Target::Unit { offset, .. }) => format!("the character, its head {:.2} m up", offset.y),
                Some(script_body::Target::At(at)) => format!("the object, at {at:.1}, {:.1} m from it at {:.1}", at.distance(c.position), c.position),
                None => "nothing in the world: the old target is cleared".to_string(),
            };
            say(cs, format!("{what} {second}: {how} (for {} ms, which isn't an end: until the script stops or another event replaces it)",
                            u.look().map_or(0, |l| l.ms)));
        }
        None => say(cs, format!("{} {second}: not in the world (its entity isn't bound): nothing", if aim { "115" } else { "113" })),
    }
}

/// 111 on a character (0x17230c): with its first value set, both its guns' fire request is set
/// (weapon+0x224 bit 2, the bit CT_FIRE_WEAPON sets, 0x122630), and kept so (the request lives one
/// weapon update, FUN_0022f770, so the game's 0x172494 sets it again each tick, inferred): it fires
/// at its aim target (a 115's) until the script stops. (The second value, the event's ms, isn't an
/// end.) One not in the world gets nothing (`unit`).
fn fire_111(cs: &Cutscenes, name: u32, u: &UserEvent, player: &mut Player, squad: &mut Squad, say: &dyn Fn(&Cutscenes, String)) {
    let on = u.int(0) != 0;
    match unit(player, squad, name) {
        Some((c, _)) => {
            c.body.fire |= on;
            say(cs, format!("111: {}", if on { "both guns' fire request held, until the script stops" } else { "its first value is 0: no fire request" }));
        }
        None => say(cs, "111: not in the world (its entity isn't bound): nothing".into()),
    }
}

/// 105 on a character (0x171f7a): it's handed to the script's movement and walks the world
/// points listed after the ':' ("105, 4, 0, 1, 1, 0, 1:wpoint1380": one point), in turn, as the
/// brain's mode 7 does (#337, play_script_walk.rs): the points are its route (no search), walked by
/// the AI's route walk (FUN_00036010) at the move mode of the second value (brain+0x460: 1 creep, 2
/// walk, 3 run, 4 dash) with the character stage of the steering on for a third value of 1
/// (FUN_001716e0). A second 105 on a character whose walk is still under way keeps the first
/// (the demo's choice, see play_script_walk.rs: the game's 0x171f7a runs everything again except
/// FUN_000182c0's copy of the route, which it leaves alone on a brain already in mode 7, so its v1, v2
/// and v3 and a new callback triple (FUN_00171710) would take effect; no script of the data sends one,
/// the hold is marked again). One not in the world gets nothing (`unit`).
#[allow(clippy::too_many_arguments)]
fn walk_105(cs: &mut Cutscenes, k: usize, name: u32, u: &UserEvent, player: &mut Player, squad: &mut Squad,
            say: &dyn Fn(&Cutscenes, String)) {
    let list = u.raw.split(':').nth(1).unwrap_or("");
    let points: Vec<(u32, Vec3)> = list.split_whitespace().filter_map(|p| cs.points.get(&h(p)).map(|q| (h(p), q.0))).collect();
    if points.is_empty() {
        say(cs, format!("105: no world point in '{list}'"));
        return;
    }
    // (the event's second value: the move mode the brain's scripted walk goes in, brain+0x460; its
    // third FUN_001716e0's: the avoidance's character stage on)
    let (mode, avoid) = (u.int(1), u.int(2) != 0);
    match unit(player, squad, name) {
        Some((u, _)) => {
            // (BF_SCRIPT_LOG: from where, and how far the last point is: the walk's length the end
            // pass cuts short or finds done)
            let (from, last) = (u.position, points.last().map_or(u.position, |p| p.1));
            let under_way = !u.script_walk.is_empty();
            if !under_way {
                u.script_walk = Walk::to(points, mode, avoid);
            }
            u.held = true;
            hold_list(&mut cs.players[k], name);
            say(cs, format!("105: {} to {} from ({:.1}, {:.1}, {:.1}), {:.1} m from its last point{}", match mode { 1 | 2 => "walks", 3 => "runs", _ => "dashes" },
                            list.trim(), from.x, from.y, from.z, Vec2::new(last.x - from.x, last.z - from.z).length(),
                            if under_way { ": a walk is under way, which the demo's second 105 leaves as it is (FUN_000182c0 skips only the route's copy)" } else { "" }));
        }
        None => say(cs, format!("105 to {}: not in the world (its entity isn't bound): nothing", list.trim())),
    }
}

/// A path animation's step at `now` (ms; 0x275290): its target (a camera, a level object, a
/// trigger: `bind`) to the path's point and turn for the time. Done (true) once `now` is past its
/// end (it has been put at its end then). A target not bound this tick isn't moved (the game's
/// entity would move the transform it keeps; the demo keeps none), and the event runs on to its end.
fn follow(cs: &mut Cutscenes, tr: &mut Triggers, player: &Player, squad: &Squad, r: &PathRun, now: i64) -> bool {
    let a = &r.anim;
    let dur = (a.duration as f64 * 1000.0).round() as i64;
    // (USE_SCRIPT_DURATION: until the script's end)
    let done = a.flags & flags::USE_SCRIPT_DURATION == 0 && now >= r.from + dur;
    let Some(path) = cs.paths.get(&r.path) else { return true };
    let Some(b) = bind(cs, tr, player, squad, r.target) else { return done };
    let Some(m) = transform_of(cs, tr, player, squad, b) else { return done };
    let elapsed = (now - r.from).max(0);
    // the path's share now (0x275630): no stretch, its end; else the start plus the elapsed share
    let span = a.stop - a.start;
    let p = if span == 0.0 { 1.0 } else if dur <= 0 { a.stop } else { a.start + elapsed as f32 / dur as f32 * span };
    let (_, mut rot, mut pos) = m.to_scale_rotation_translation();
    if a.flags & flags::POSITION != 0 {
        let local = if a.event_flags != 0 { path.keyed(elapsed as f32) } else { path.at(p) };
        pos = path.frame.transform_point3(local + a.offset);
    }
    if a.flags & flags::ORIENTATION != 0 {
        rot = if a.flags & flags::LOOK_AT != 0 {
            // along the path (FUN_0028b000 from `up` and `front`: front = NEG_Z, as a camera looks)
            let ahead = path.frame.transform_vector3(path.at((p + 0.01).min(1.0)) - path.at((p - 0.01).max(0.0)));
            Transform::default().looking_to(ahead.normalize_or(Vec3::NEG_Z), gscr::axis(a.up)).rotation
        } else {
            let ms = if a.event_flags != 0 { elapsed as f32 } else { (p * path.span() as f32).trunc() };
            Quat::from_mat4(&path.frame) * path.turn(ms)
        };
    }
    put(cs, tr, b, Some(pos), Some(rot));
    done
}

/// What `e` is bound to now (see `Bound`), None when it's nothing the demo can move: a COMPOUND
/// whose spawn hasn't come or that is an effect object (the game binds those too, FUN_000deac0's
/// case 0x11 -> FUN_00172840: m09_b's bug swarms Bugs_0 and Bugs_1, spawn-triggers' copies of the
/// effect object h_027f38be, which the demo plays once at their triggers and can't move; the
/// vehicles a spawn-trigger makes, whose game-object copies `spawn_copy` doesn't make), a trigger
/// without a transform, a LIGHT (the demo's lamps don't move: the vehicles' point lights, logged).
fn bind(cs: &Cutscenes, tr: &Triggers, player: &Player, squad: &Squad, e: EntityRef) -> Option<Bound> {
    match e.kind {
        EntityKind::Camera => cs.cameras.contains_key(&e.name).then_some(Bound::Camera(e.name)),
        // (a character in the world first, a spawn's copy by its copy's name, FUN_002096e0 ->
        // FUN_00174fe0; else the level's object of that name)
        EntityKind::Compound if unit_ref(player, squad, e.name).is_some() => Some(Bound::Unit(e.name)),
        EntityKind::Compound => cs.objects.contains_key(&e.name).then_some(Bound::Object(e.name)),
        EntityKind::Marker if e.trig => tr.transform(e.name).map(|_| Bound::Trigger(e.name)),
        _ => None,
    }
}

/// The character a COMPOUND entity is bound to, as `unit` finds it, to read.
fn unit_ref<'a>(player: &'a Player, squad: &'a Squad, name: u32) -> Option<&'a Player> {
    if name == 0 {
        return None;
    }
    if player.trigger_name == name && !player.stand_in {
        return (!player.absent).then_some(player);
    }
    squad.0.iter().find(|m| m.trigger_name == name && !m.absent)
}

/// Where what `b` is bound to stands now: its transform (the entity object's position and 3x3,
/// vtable +0x14 / +0x18, 0x276ac7 / 0x276af9). A character's is its scene node, the root node at
/// its hips (the feet's x and z, the feet's height + the root-height of the clip last started:
/// `missile::root_point`), turned by its facing (the model looks down -Z at yaw 0). A COMPOUND
/// bound to a character answers through its controller's sub-object at +0x70 (vtable 0x39a67c, made
/// by FUN_000deac0's case 3 -> FUN_00171740; the engine's entity forwards to it), whose getters
/// 0x171b20 (position) and 0x171b70 (3x3) go through FUN_000120f0 to the character: its vtable +0xec
/// (0x112a10) gives the interface at char+0x1b4, whose slot 0 (0x112a50) gives the character back,
/// and then the character's own slot +0x40 (vtable 0x39ddd8), 0x10fda0: `[char+0x6c] + 0x14`, the
/// node's transform at the hips (its setters 0x171ac0 / 0x171af0, the slots +0x38 / +0x3c). take03's shot from
/// camera_startup_02, which looks at its marine's origin, is centred on his hips, and the
/// scripts' own copies of the characters stand there (m01_a's tex_1 at y 130.79, 1.10 m over the
/// demo's floor under its spawn-trigger), as the editor saved the same node.
fn transform_of(cs: &Cutscenes, tr: &Triggers, player: &Player, squad: &Squad, b: Bound) -> Option<Mat4> {
    match b {
        Bound::Camera(n) => cs.cameras.get(&n).map(|c| c.0),
        Bound::Object(n) => cs.objects.get(&n).copied(),
        Bound::Trigger(n) => tr.transform(n),
        Bound::Unit(n) => unit_ref(player, squad, n).map(|u| Mat4::from_rotation_translation(Quat::from_rotation_y(u.yaw), super::missile::root_point(u))),
    }
}

/// What `b` is bound to, moved: its position to `pos` and its turn to `rot` where they're given
/// (the entity object's setters, vtable +0xc and +0x10). A camera where the view takes it
/// (`view`), a level object where `place_objects` draws it and the sound-triggers hear it, a
/// trigger where its next copy is made (`Triggers::set_transform`). False for a character, which
/// no script of the game's moves so (none is a path's target or an attachment's child).
fn put(cs: &mut Cutscenes, tr: &mut Triggers, b: Bound, pos: Option<Vec3>, rot: Option<Quat>) -> bool {
    let set = |m: Mat4| {
        let (scale, r, p) = m.to_scale_rotation_translation();
        Mat4::from_scale_rotation_translation(scale, rot.unwrap_or(r), pos.unwrap_or(p))
    };
    match b {
        Bound::Camera(n) => {
            if let Some(c) = cs.cameras.get_mut(&n) {
                c.0 = set(c.0);
            }
        }
        Bound::Object(n) => {
            if let Some(o) = cs.objects.get_mut(&n) {
                *o = set(*o);
                let at = o.w_axis.truncate();
                cs.moved.insert(n);
                tr.object_moved(n, at);
            }
        }
        Bound::Trigger(n) => {
            if let Some(m) = tr.transform(n) {
                tr.set_transform(n, set(m));
            }
        }
        Bound::Unit(_) => return false,
    }
    true
}

/// FUN_0028b000, LOOK_AT's frame: its `front` axis along `d` and its `up` axis the world's Y made
/// square to it (`d` x (Y x `d`); within ~8 degrees of vertical, |dot| over 0.99, `d` x (Y x Z)
/// instead), a NEG_ axis taking its vector reversed, the third axis their cross product (X = Y x
/// Z, Y = Z x X, Z = X x Y). With the data's NEG_Z_AXIS front and Y_AXIS up this is a camera
/// looking along `d`, Y up. None for no direction or a front and an up on one axis.
fn look_frame(d: Vec3, front: i64, up: i64) -> Option<Quat> {
    let f = d.normalize_or_zero();
    let (fa, ua) = (front.rem_euclid(6), up.rem_euclid(6));
    if f == Vec3::ZERO || fa % 3 == ua % 3 {
        return None;
    }
    let reference = if f.dot(Vec3::Y).abs() <= 0.99 { Vec3::Y.cross(f) } else { Vec3::Y.cross(Vec3::Z) };
    let u = f.cross(reference).normalize_or_zero();
    let mut cols = [None; 3];
    cols[(fa % 3) as usize] = Some(if fa > 2 { -f } else { f });
    cols[(ua % 3) as usize] = Some(if ua > 2 { -u } else { u });
    let [x, y, z] = cols;
    let (x, y, z) = match (x, y, z) {
        (None, Some(y), Some(z)) => (y.cross(z), y, z),
        (Some(x), None, Some(z)) => (x, z.cross(x), z),
        (Some(x), Some(y), None) => (x, y, x.cross(y)),
        _ => return None,
    };
    Some(Quat::from_mat3(&Mat3::from_cols(x, y, z)).normalize())
}

/// An ATTACH_ENTITY begins (0x2768d0, the running event's slot 3): its end, the event's start
/// plus its `duration` (0x2768f0), none with USE_SCRIPT_DURATION; with PARENT_CHILD the child's
/// transform in its parent's frame from where both stand now, `inv(T_parent) x T_child`
/// (FUN_00061eb0, FUN_002338c0 at 0x2769e2-0x276a22), its `offset` not read: e40's spawn-triggers
/// keep where they stand under the dropship's placement, m01_a's FOV_camera_0 its place in front of
/// Tex's face. Without it nothing is kept. Then its first update, in the frame it begins (as a
/// path's, `follow`), and it joins the player's running events. One whose child or parent isn't
/// bound is begun all the same and idles until both are: the engine's entity map holds its own
/// entity object for every entity the script declares (made at the parse, FUN_0026db20 -> the
/// engine's vtable +0x8c 0x24e3c0; a COMPOUND's FUN_00271610, vtable 0x392400), which forwards its
/// getters and setters to the world object's IGeoTransformControl once the binding has put it at
/// entity+8 (0x24dba0 -> 0x2719d0; 0x270eb0 / 0x270ef0 through FUN_00271330 / FUN_002713d0, the
/// tests at 0x271355 / 0x2713d6) and otherwise keeps a transform of its own, the record's
/// `spatialprops`. So the game runs such an attachment on that kept transform, and a child bound
/// later (a spawn's copy, FUN_00174fe0) moves from its next update. (FUN_0024e860's test at
/// 0x24e8c2-0x24e8e4 is for an index with no entity at all, a DELETED one.) The demo keeps no
/// transform for an unbound entity: its PARENT_CHILD keeps nothing then, which no attachment of
/// the data shows (its unbound children are lights and effect objects the demo doesn't move, and
/// E16_Gunther_Run's `trigger_destroyer337`, h_faed6692, a destroyer-trigger with no `<transform>`,
/// levels-e16.xml 9862, so never bound).
#[allow(clippy::too_many_arguments)]
fn attach_begin(cs: &mut Cutscenes, k: usize, s: &Script, ev: &gscr::Event, a: &Attach, tr: &mut Triggers, player: &mut Player, squad: &mut Squad,
                say: &dyn Fn(&Cutscenes, String)) {
    let Some(parent_name) = ev.entities.get(1) else {
        say(cs, "ATTACH_ENTITY with no parent: not run".into());
        return;
    };
    let (child, parent) = (EntityRef::of(s, ev.entities.first().map(String::as_str).unwrap_or("")), EntityRef::of(s, parent_name));
    let from = (ev.time as f64 * 1000.0).round() as i64;
    let end = (a.flags & flags::USE_SCRIPT_DURATION == 0).then(|| from + (a.duration as f64 * 1000.0).round() as i64);
    let (cb, pb) = (bind(cs, tr, player, squad, child), bind(cs, tr, player, squad, parent));
    let rel = match (cb, pb) {
        (Some(c), Some(p)) if a.flags & flags::PARENT_CHILD != 0 => match (transform_of(cs, tr, player, squad, c), transform_of(cs, tr, player, squad, p)) {
            (Some(tc), Some(tp)) => Some(tp.inverse() * tc),
            _ => None,
        },
        _ => None,
    };
    let how = [("POSITION", flags::POSITION), ("ORIENTATION", flags::ORIENTATION), ("LOOK_AT", flags::LOOK_AT),
               ("ENTITY_RELATIVE", flags::ENTITY_RELATIVE), ("PARENT_CHILD", flags::PARENT_CHILD)]
        .iter().filter(|(_, f)| a.flags & f != 0).map(|(w, _)| *w).collect::<Vec<_>>().join(" + ");
    let until = end.map_or("to the script's stop".to_string(), |e| format!("to {:.3} s", e as f64 / 1000.0));
    let what = match (cb, pb) {
        (None, _) if child.kind == EntityKind::Light => "the child is a point light: the demo's lamps don't move (not done)".to_string(),
        // (with PARENT_CHILD nothing is kept from an unbound entity, the demo keeping no transform for
        // one, so that attachment never moves anything; the others wait for both to be bound)
        (None, _) if a.flags & flags::PARENT_CHILD != 0 => {
            "the child isn't bound (not in the world yet, or one the demo doesn't bind): it idles, and keeps nothing to place it by, so it never moves it"
                .to_string()
        }
        (None, _) => "the child isn't bound (not in the world yet, or one the demo doesn't bind): it idles until it is".to_string(),
        (_, None) if a.flags & flags::PARENT_CHILD != 0 => {
            format!("the parent {parent_name} isn't bound: it idles, and keeps nothing to place the child by, so it never moves it")
        }
        (_, None) => format!("the parent {parent_name} isn't bound: it idles until it is"),
        (Some(Bound::Unit(_)), _) => "the child is a character: not moved (none of the game's scripts attaches one)".to_string(),
        (Some(_), Some(_)) if a.flags & flags::PARENT_CHILD != 0 => match rel {
            Some(r) => {
                let (_, turn, at) = r.to_scale_rotation_translation();
                let (yaw, _, _) = turn.to_euler(EulerRot::YXZ);
                format!("kept at ({:.3}, {:.3}, {:.3}) in its parent's frame, turned {:.1} deg from it (where both stand now; the offset isn't read)",
                        at.x, at.y, at.z, yaw.to_degrees())
            }
            None => "no transform to keep".to_string(),
        },
        (Some(_), Some(_)) => format!("at its parent's place + ({:.3}, {:.3}, {:.3}){}", a.offset.x, a.offset.y, a.offset.z,
                                      if a.flags & flags::ENTITY_RELATIVE != 0 { " in the parent's frame" } else { " in world axes" }),
    };
    say(cs, format!("ATTACH_ENTITY to {parent_name} ({how}) {until}: {what}"));
    let mut run = AttachRun { child, parent, end, rel, attach: a.clone(), told: matches!(cb, Some(Bound::Unit(_))) };
    // its first update now (the event's update runs in the frame it begins)
    let now = cs.players[k].ms;
    if !attach_update(cs, tr, player, squad, &mut run, now) {
        cs.players[k].running.push(Running::Attach(run));
    }
}

/// An ATTACH_ENTITY's update (0x276a40, the running event's slot 5, every tick): both its entities
/// found again (0x276a8a / 0x276abc test only that the map has them: an entity not bound in the
/// world is the engine's own, on the transform it keeps; the demo skips the tick while either isn't
/// bound, see `attach_begin`) and its parent's transform read. With PARENT_CHILD the child goes to `T_parent x rel` (0x276bc2): its position
/// with POSITION, its turn with ORIENTATION. Without it, with POSITION its position is its
/// parent's plus `offset` in world axes (turned by the parent's 3x3 with ENTITY_RELATIVE,
/// 0x276c51); then with ORIENTATION its turn is the parent's (0x276cc6), else with LOOK_AT its
/// `front` axis looks along `parent.pos - (child.pos + offset)`: the child's own position, read
/// back through its getter after the POSITION above (EDI reloaded with the child's node at
/// 0x276c74 / 0x276cbb, its getter at 0x276d38, the difference 0x276d3b-0x276d93), then
/// FUN_0028b000; nothing when that is exactly 0 (the comparison with 0.0 at 0x3a4f88). With
/// POSITION that is -2 x `offset`, so m09_b's camera_startup_02 rides 2.7 m behind its marine
/// looking at his hips; without it the child turns toward its parent from where it stands, as
/// e16_failure's Final_cam, on its own path, turns after the chopper. True once the clock
/// reaches its end (0x276dff): the event is dropped and the child stays where it was last put.
fn attach_update(cs: &mut Cutscenes, tr: &mut Triggers, player: &Player, squad: &Squad, r: &mut AttachRun, now: i64) -> bool {
    let done = r.end.is_some_and(|e| now >= e);
    let (Some(c), Some(p)) = (bind(cs, tr, player, squad, r.child), bind(cs, tr, player, squad, r.parent)) else { return done };
    let Some(tp) = transform_of(cs, tr, player, squad, p) else { return done };
    let a = &r.attach;
    let (_, parent_turn, parent_at) = tp.to_scale_rotation_translation();
    let (pos, rot) = if a.flags & flags::PARENT_CHILD != 0 {
        let Some(rel) = r.rel else { return done };
        let (_, turn, at) = (tp * rel).to_scale_rotation_translation();
        ((a.flags & flags::POSITION != 0).then_some(at), (a.flags & flags::ORIENTATION != 0).then_some(turn))
    } else {
        let offset = if a.flags & flags::ENTITY_RELATIVE != 0 { parent_turn * a.offset } else { a.offset };
        let pos = (a.flags & flags::POSITION != 0).then_some(parent_at + offset);
        let rot = if a.flags & flags::ORIENTATION != 0 {
            Some(parent_turn)
        } else if a.flags & flags::LOOK_AT != 0 {
            // (the child's position as its getter gives it now: the one just put with POSITION)
            let child_at = pos.or_else(|| transform_of(cs, tr, player, squad, c).map(|m| m.w_axis.truncate()));
            child_at.and_then(|at| look_frame(parent_at - (at + offset), a.front, a.up))
        } else {
            None
        };
        (pos, rot)
    };
    if (pos.is_some() || rot.is_some()) && !put(cs, tr, c, pos, rot) && !r.told {
        r.told = true;
        if cs.log {
            println!("t {:.2}: {}'s attachment: a character isn't moved (none of the game's scripts attaches one)", cs.clock, cs.label(r.child.name));
        }
    }
    done
}

/// BF_SCRIPT_TRACK=<s> (#392): every s seconds of script `k`'s clock, where each thing its running
/// events move is: a path's target, an attachment's child and parent (world x y z and the yaw of
/// its -Z, degrees), as the #232 takes' watch logs track the dropship and its spawn-triggers.
fn track(cs: &mut Cutscenes, k: usize, player: &Player, squad: &Squad, tr: &Triggers, now: i64) {
    if cs.track <= 0.0 {
        return;
    }
    let script = cs.players[k].script;
    let step = (cs.track as f64 * 1000.0).round() as i64;
    if cs.tracked.get(&script).is_some_and(|&last| now - last < step) {
        return;
    }
    cs.tracked.insert(script, now);
    let mut seen: Vec<EntityRef> = vec![];
    for r in &cs.players[k].running {
        let refs = match r {
            Running::Path(p) => vec![p.target],
            Running::Attach(a) => vec![a.parent, a.child],
        };
        for e in refs {
            if !seen.iter().any(|x| x.name == e.name) {
                seen.push(e);
            }
        }
    }
    let name = cs.label(script);
    for e in seen {
        let place = bind(cs, tr, player, squad, e).and_then(|b| transform_of(cs, tr, player, squad, b));
        match place {
            Some(m) => {
                let (at, ahead) = (m.w_axis.truncate(), -m.z_axis.truncate());
                println!("track {:.3}: {name}: {} at ({:.2}, {:.2}, {:.2}) yaw {:.1}", now as f64 / 1000.0, cs.label(e.name), at.x, at.y, at.z,
                         (-ahead.x).atan2(-ahead.z).to_degrees());
            }
            None => println!("track {:.3}: {name}: {} not in the world", now as f64 / 1000.0, cs.label(e.name)),
        }
    }
}

/// A level path as the script player follows it (the path-object, 0x16cca0 / 0x16ce20):
///  * by a share of its length (a START_PATH_ANIMATION without event_flags): the CR spline the
///    path makes of its keys' positions (CV_CRSplinePath h_f28ddde7, FUN_0028c430): uniform
///    Catmull-Rom (FUN_0028b860) through them, with a made-up point before the first and after the
///    last (CURVE_END_IN / OUT), cut into CURVE_SAMPLES pieces a segment, and the point at a share
///    of its length is the one that far along those pieces (0x28d2e0: FUN_0028d480 between two
///    samples); 0 or less the first key, 1 or more the last;
///  * by the keys' own times (with event_flags, the path controller's +0x8c, FUN_001765a0): the
///    keyed spline FUN_0016c190 builds (the ends mirrored), Catmull-Rom between the two keys the
///    time falls between (FUN_0016c4d0, FUN_0016b5c0), the end keys outside them;
///  * its turn: the keys' rotations by their times (ms, +0x30), slerped between the two either
///    side (FUN_0016f080 with two keys; more keys, the game's own blend isn't read: slerp too),
///    the end keys outside; by a share p, the time p x (the last key's - the first's) (0x16cbf0,
///    FUN_00170f00), compared with the keys' own times as they are.
/// Positions are in the path's frame (`frame`, the path-object's transform).
struct PathCurve {
    frame: Mat4,
    /// the sampled curve: (the share of the length so far, the point)
    samples: Vec<(f32, Vec3)>,
    /// the keys (ms, position) and (ms, rotation)
    keys: Vec<(f32, Vec3)>,
    turns: Vec<(f32, Quat)>,
}

/// Catmull-Rom between `b` and `c` at `t` (FUN_0028b860, FUN_0016b5c0): 0.5 (2b + (c - a) t +
/// (2a - 5b + 4c - d) t^2 + (-a + 3b - 3c + d) t^3).
fn catmull_rom(a: Vec3, b: Vec3, c: Vec3, d: Vec3, t: f32) -> Vec3 {
    let (t2, t3) = (t * t, t * t * t);
    0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (-a + 3.0 * b - 3.0 * c + d) * t3)
}

impl PathCurve {
    /// The curve of a level path (see `PathCurve`). Key times are whole ms (0x16ce20 truncates
    /// time x 1000).
    fn new(p: &bf_viewer::bf::level::LevelPath) -> PathCurve {
        let keys: Vec<(f32, Vec3)> = p.keys.iter().map(|(t, m)| ((t * 1000.0).trunc(), m.w_axis.truncate())).collect();
        let turns: Vec<(f32, Quat)> = p.keys.iter().map(|(t, m)| ((t * 1000.0).trunc(), Quat::from_mat4(m).normalize())).collect();
        let pts: Vec<Vec3> = keys.iter().map(|k| k.1).collect();
        let mut samples = vec![];
        if pts.len() >= 2 {
            let n = pts.len();
            let mut q = Vec::with_capacity(n + 2);
            let first = catmull_rom(pts[0], pts[0], pts[1], pts[1], CURVE_END_IN);
            q.push(2.0 * pts[0] - first);
            q.extend_from_slice(&pts);
            let last = catmull_rom(pts[n - 2], pts[n - 2], pts[n - 1], pts[n - 1], CURVE_END_OUT);
            q.push(2.0 * pts[n - 1] - last);
            let mut total = 0.0;
            let mut prev = pts[0];
            samples.push((0.0, prev));
            for s in 1..n {
                for j in 1..=CURVE_SAMPLES {
                    let at = catmull_rom(q[s - 1], q[s], q[s + 1], q[s + 2], j as f32 / CURVE_SAMPLES as f32);
                    total += at.distance(prev);
                    samples.push((total, at));
                    prev = at;
                }
            }
            if total > 0.0 {
                for s in &mut samples {
                    s.0 /= total;
                }
            }
        } else if let Some(&only) = pts.first() {
            samples.push((0.0, only));
        }
        PathCurve { frame: p.transform, samples, keys, turns }
    }

    /// The point at share `p` of the curve's length (0x28d2e0).
    fn at(&self, p: f32) -> Vec3 {
        let Some(first) = self.samples.first() else { return Vec3::ZERO };
        if p <= 0.0 || self.samples.len() == 1 {
            return first.1;
        }
        let last = self.samples[self.samples.len() - 1];
        if p >= 1.0 {
            return last.1;
        }
        let i = self.samples.partition_point(|s| s.0 <= p).clamp(1, self.samples.len() - 1);
        let (a, b) = (self.samples[i - 1], self.samples[i]);
        let f = if b.0 > a.0 { (p - a.0) / (b.0 - a.0) } else { 0.0 };
        a.1.lerp(b.1, f)
    }

    /// The point at `ms` by the keys' own times (FUN_0016c4d0 over FUN_0016c190's keys: the ends
    /// mirrored, P0 - (P1 - P0) and Pn + (Pn - Pn-1)).
    fn keyed(&self, ms: f32) -> Vec3 {
        let n = self.keys.len();
        if n == 0 {
            return Vec3::ZERO;
        }
        if n == 1 || ms <= self.keys[0].0 {
            return self.keys[0].1;
        }
        if ms >= self.keys[n - 1].0 {
            return self.keys[n - 1].1;
        }
        let i = self.keys.partition_point(|k| k.0 <= ms).clamp(1, n - 1);
        let p = |j: isize| -> Vec3 {
            if j < 0 { 2.0 * self.keys[0].1 - self.keys[1].1 } else if j as usize >= n { 2.0 * self.keys[n - 1].1 - self.keys[n - 2].1 } else { self.keys[j as usize].1 }
        };
        let (t0, t1) = (self.keys[i - 1].0, self.keys[i].0);
        let t = if t1 > t0 { (ms - t0) / (t1 - t0) } else { 0.0 };
        let i = i as isize;
        catmull_rom(p(i - 2), p(i - 1), p(i), p(i + 1), t)
    }

    /// The keys' time span (ms): the last key's less the first's (FUN_00170f00).
    fn span(&self) -> f32 {
        match (self.turns.first(), self.turns.last()) {
            (Some(a), Some(b)) => b.0 - a.0,
            _ => 0.0,
        }
    }

    /// The turn at `ms` (FUN_0016f080; see `PathCurve`).
    fn turn(&self, ms: f32) -> Quat {
        let n = self.turns.len();
        if n == 0 {
            return Quat::IDENTITY;
        }
        if n == 1 || ms < self.turns[0].0 {
            return self.turns[0].1;
        }
        if ms > self.turns[n - 1].0 {
            return self.turns[n - 1].1;
        }
        let i = self.turns.partition_point(|k| k.0 <= ms).clamp(1, n - 1);
        let (a, b) = (self.turns[i - 1], self.turns[i]);
        let t = if b.0 > a.0 { (ms - a.0) / (b.0 - a.0) } else { 1.0 };
        a.1.slerp(b.1, t)
    }
}

/// A held or walking character's frame (from play.rs: `read_input` for the player, `update_player`
/// for the others, in place of their controls or AI; dt the frame's): nothing reaches it but what
/// the script gives its guns (a 115's aim, a 111's fire) and a 105's walk, which play_script_walk.rs
/// `step` makes after this (the route walk needs the level's graph, which `read_input` hasn't):
/// this zeroes the controls the walk's step then sets.
pub fn held_step(m: &mut Player) {
    (m.jump_pressed, m.dodge_pressed, m.switch_pressed, m.reload_pressed) = (false, false, false, false);
    (m.item_use, m.next_surface, m.fire, m.aim, m.throw_held, m.sprint) = (false, false, false, false, false, false);
    m.ai_target = None;
    // a script's 115 aims its gun at the target and its 111 holds the trigger (the aim and fire
    // requests the script sets on the guns, play_script_body.rs); with the world's cutscene bit
    // set (a script's 122) the weapon update throws every fire request away (FUN_0022efe0's
    // first branch: the test at 0x22efe6, the clear at 0x22f003; no script of the data has a 111
    // and a 122: m05_a's has no 122)
    if let Some(at) = m.body.aim.and_then(|s| s.point) {
        (m.ai_target, m.aim) = (Some(at), true);
    }
    m.fire = m.body.fire && !in_cutscene();
    m.move_input = Vec2::ZERO;
    m.walk = false;
}

/// The view (after the follow camera and the HUD): the letterbox's step and bars, the shown
/// cutscene camera in place of the follow camera, the squad members not yet in the world not
/// drawn. (The HUD fades with the bars in play_hud_fade.rs, from `Cutscenes::bars`.) In the map
/// editor's edit mode the camera, the HUD and the screen are the editor's (play_editor.rs): no
/// bars, no cutscene camera. The scripts run on meanwhile, as the triggers that start them do
/// (their pause in edit mode is #230's), so a cutscene under way when play comes back has the
/// view again.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn view(time: Res<Time>, mut cs: ResMut<Cutscenes>, player: Res<Player>, squad: Res<Squad>,
        mode: Option<Res<State<super::editor::EditorMode>>>,
        mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
        mut bars: Query<(&mut Node, &LetterboxBar)>,
        mut roots: Query<&mut Visibility, (Without<super::hud::HudRoot>, Without<LetterboxBar>, Without<MainCamera>)>) {
    let dt = frame_dt(&time);
    let editing = mode.is_some_and(|m| *m.get() == super::editor::EditorMode::Edit);
    cs.letterbox_step(dt);
    // (the bars' share is an eased ratio: one that isn't finite is 0 and logged once, #349)
    let (top_lines, bottom_lines) = if editing { (0.0, 0.0) } else { bar_lines(cs.bars) };
    for (mut n, bar) in &mut bars {
        let height = super::ui_guard::percent("a letterbox bar's height", (if bar.top { top_lines } else { bottom_lines }) / SCREEN_LINES * 100.0);
        if n.height != height {
            n.height = height;
        }
    }
    // BF_SCRIPT_CAM: a camera of the test's own over the game's and the script's, from its time on
    // (the way to look at what the script's cameras don't: e40's dropship from take06's plateau)
    let hooked = cs.test_cam.iter().rev().find(|c| c.at <= player.sim_time).copied().filter(|_| !editing);
    if let Some(c) = hooked {
        if let Ok((mut tr, mut projection)) = cam.single_mut() {
            *tr = Transform::from_translation(c.pos).with_rotation(Quat::from_euler(EulerRot::YXZ, c.yaw, c.pitch, 0.0));
            if let Projection::Perspective(pp) = projection.as_mut() {
                let fov = 2.0 * ((c.across.to_radians() * 0.5).tan() / SCREEN_ASPECT).atan();
                if (pp.fov - fov).abs() > 1e-4 {
                    pp.fov = fov;
                }
            }
        }
    } else if let Some((m, fov_across)) = cs.shown.filter(|_| !editing).and_then(|c| cs.cameras.get(&c)).copied() {
        if let Ok((mut tr, mut projection)) = cam.single_mut() {
            *tr = Transform::from_matrix(m);
            if let Projection::Perspective(pp) = projection.as_mut() {
                // the game's horizontal angle on its 4:3 screen, as the demo's vertical one
                let fov = 2.0 * ((fov_across.to_radians() * 0.5).tan() / SCREEN_ASPECT).atan();
                if (pp.fov - fov).abs() > 1e-4 {
                    pp.fov = fov;
                }
            }
        }
    }
    // the squad members not in the world yet aren't drawn; a member that has come is again (the
    // player's own model: the follow camera's, which shows it unless scoped)
    for u in std::iter::once(&*player).chain(squad.0.iter()) {
        let Some(l) = u.loaded.as_ref() else { continue };
        let Ok(mut v) = roots.get_mut(l.root) else { continue };
        if u.absent {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
            if !cs.hidden.contains(&l.root) {
                cs.hidden.push(l.root);
            }
        } else if let Some(i) = cs.hidden.iter().position(|&e| e == l.root) {
            cs.hidden.swap_remove(i);
            *v = Visibility::Inherited;
        }
    }
}

#[cfg(test)]
mod opening_tests {
    use super::*;
    use bf_viewer::bf::bxml::{Element, Value};
    use bf_viewer::bf::triggers::{Class, Entry};

    /// A trigger of element `tag` naming `script`, enabled or not, with entries (signal, action).
    fn trigger(tag: &str, script: &str, enabled: bool, entries: &[(i64, i64)]) -> Trigger {
        let entries = entries.iter().map(|&(signal, action)| Entry { kind: 0, signal, action, match_id: 0, disable_when_spent: false,
                                                                   limit: i64::from(i32::MAX), used: 0, extra: vec![] }).collect();
        let element = Element { attrs: vec![(h("script-name"), Value::Hash(h(script)))], ..Default::default() };
        Trigger { tag: h(tag), name: 1, enabled, disable_after_entry: false, disable_after_event: false, die_after_event: false, dead: false,
                  id: 0, entries, targets: vec![], objects: vec![], transform: None, class: Class::Other, element }
    }

    /// `BF_SCRIPT` names the level's opening when a script-trigger that's enabled plays it on
    /// FIRST_UPDATE; a script another signal plays, a disabled trigger's and a letterbox's don't
    /// count (#571: m05_b, m09_a, m09_b and m09_x openings only hide the letterbox their start shows).
    #[test]
    fn the_openings_are_the_scripts_played_on_the_levels_start() {
        let ts = [
            trigger("script-trigger", "m09_a_startup", true, &[(sig::FIRST_UPDATE, act::OPERATE)]),
            trigger("script-trigger", "later", true, &[(sig::USER_SIGNAL1, act::OPERATE)]),
            trigger("script-trigger", "off", false, &[(sig::FIRST_UPDATE, act::OPERATE)]),
            trigger("script-trigger", "stopped", true, &[(sig::FIRST_UPDATE, act::STOP)]),
            trigger("letterbox-trigger", "box", true, &[(sig::FIRST_UPDATE, act::OPERATE)]),
        ];
        let set = opening_scripts(&ts);
        assert_eq!(set, HashSet::from([h("m09_a_startup")]));
    }
}

#[cfg(test)]
mod camera_mode_tests {
    use super::*;

    /// A 101 cut's second value is its camera's vision mode unless it's -1 (FUN_00173270), and only
    /// a count of 3 has one (FUN_001753f0 case 0x65): m01_b_vengar's cut gives 2, the other cuts
    /// none (#783).
    #[test]
    fn a_cut_gives_its_camera_a_mode_unless_the_second_value_is_minus_one() {
        assert_eq!(cut_mode(&UserEvent::parse("101, 3, 0, 2")), Some(2));
        assert_eq!(cut_mode(&UserEvent::parse("101, 3, 0, -1")), None);
        assert_eq!(cut_mode(&UserEvent::parse("101, 3, 0, 1")), Some(1));
        assert_eq!(cut_mode(&UserEvent::parse("101, 3, 0, 0")), Some(0));
        assert_eq!(cut_mode(&UserEvent::parse("101, 2, 0")), None);
    }

    /// The view has the shown level camera's mode (0 unless a cut gave it one) and none of its own
    /// while the game's camera is the view: the camera keeps its mode after the hand-back (#783).
    #[test]
    fn the_shown_camera_has_its_own_mode_and_keeps_it() {
        let mut cs = Cutscenes::default();
        cs.cameras.insert(8, (Mat4::IDENTITY, 90.0));
        assert_eq!(cs.camera_mode(), None);
        cs.shown = Some(8);
        assert_eq!(cs.camera_mode(), Some(0));
        cs.modes.insert(8, 2);
        assert_eq!(cs.camera_mode(), Some(2));
        cs.shown = None;
        assert_eq!(cs.camera_mode(), None);
        cs.shown = Some(8);
        assert_eq!(cs.camera_mode(), Some(2));
        // (a name the level has no camera of shows nothing: `view` keeps the game's camera)
        cs.shown = Some(9);
        assert_eq!(cs.camera_mode(), None);
    }
}

#[cfg(test)]
mod bar_tests {
    use super::bar_lines;

    /// The bars cover 0 lines out and, at full, 69 at the top and 70 at the bottom (FUN_00073110's
    /// two truncations: 480 x 145 x 0.001 = 69.6 and 480 x 855 x 0.001 = 410.4).
    #[test]
    fn full_and_out() {
        assert_eq!(bar_lines(0.0), (0.0, 0.0));
        assert_eq!(bar_lines(1.0), (69.0, 70.0));
    }
}

#[cfg(test)]
mod fade_tests {
    use super::*;

    /// The fade a 120's data asks for (`ScriptFade::read`), for the game's own uses: black from
    /// (e34_startup's 2 s, e16_startup's 1.505 s), a colour only when `color` is 1 (m07_a_start's
    /// is black by its zeros; the red and the white to), `dur=0` left at 0 (the one second is
    /// `Fade::start_colour`'s, FUN_00069780's).
    #[test]
    fn a_120_asks_for_a_colour_a_way_and_a_time() {
        let read = |data: &str| ScriptFade::read(&UserEvent::parse(data));
        assert_eq!(read("120, 1, dur=2000, type=0, color=0, r=0, g=0, b=0"), ScriptFade { colour: [0; 3], out: false, secs: 2.0 });
        // (1505 x the constant 0.001f, rounded to a float: one unit in the last place off 1.505)
        assert!((read("120, 1, dur=1505, type=0, color=0, r=0, g=0, b=0").secs - 1.505).abs() < 1e-6);
        assert_eq!(read("120, 1, dur=1000, type=1, color=1, r=191, g=0, b=0"), ScriptFade { colour: [191, 0, 0], out: true, secs: 1.0 });
        assert_eq!(read("120, 1, dur=500, type=0, color=1, r=255, g=255, b=255"), ScriptFade { colour: [255; 3], out: false, secs: 0.5 });
        assert_eq!(read("120, 1, dur=250, type=1, color=0, r=0, g=0, b=0"), ScriptFade { colour: [0; 3], out: true, secs: 0.25 });
        assert_eq!(read("120, 1, dur=0, type=0, color=0, r=0, g=0, b=0").secs, 0.0);
        // (a colour that is given but not asked for is not used; 0x1761e5 tests the byte at +0x10)
        assert_eq!(read("120, 1, dur=1000, type=0, color=0, r=9, g=9, b=9").colour, [0; 3]);
        // (the channels are bytes, as FUN_000694f0 masks them)
        assert_eq!(read("120, 1, dur=1000, type=1, color=1, r=257, g=0, b=0").colour, [1, 0, 0]);
    }
}

#[cfg(test)]
mod body_tests {
    use super::*;

    /// A one-script level: `walker` (a COMPOUND) and `barrel`, with the events a test lists.
    fn level(events: &str) -> (Cutscenes, u32) {
        let entity = |name: &str| format!(r#"{{ entity_name = "{name}", type = COMPOUND, template_name = "NULL", template_id = 0,
            spatialprops = {{ pos = {{0, 0, 0}}, orient = {{ {{1,0,0}},{{0,1,0}},{{0,0,1}} }} }} }}"#);
        let src = format!("duration = 10.0;\nentities = {{ {}, {} }};\nevents = {{ {events} }};", entity("walker"), entity("barrel"));
        let s = Script::parse("test_script", &src).expect("the test script reads");
        let mut cs = Cutscenes::default();
        cs.scripts.insert(h("test_script"), Arc::new(s));
        (cs, h("test_script"))
    }

    /// A character the script names: in the world, at `at`.
    fn walker(at: Vec3) -> Player {
        let mut p = Player::new(0);
        p.trigger_name = h("walker");
        p.position = at;
        p
    }

    /// The end of a script (0x1724f0, in the event list's order): a 105 whose walk isn't done is cut where
    /// the character stands, with no snap to its last point; a 113 and a 115 let their targets go;
    /// a 111 lets the triggers go; a 104's clip is left to run its own length (nothing ends it).
    #[test]
    fn the_end_pass_cuts_a_walk_where_it_stands_and_releases_the_targets() {
        let clip = "104, 5, 0, <Sc_w1_idle_cautious>, 1.0, 1.0, 0, 11633, 0, 0.0, 1.0, 0";
        let (cs, script) = level(&format!(r#"{{0.0, USER_EVENT, {{"walker"}}, {{user_event_data = "105, 4, 0, 2, 1, 0, 1:wpoint1"}}}},
            {{1.0, USER_EVENT, {{"walker", "barrel"}}, {{user_event_data = "113, 2, 3000, <null>, <null>"}}}},
            {{1.0, USER_EVENT, {{"walker", "barrel"}}, {{user_event_data = "115, 2, 3000, <null>, <null>"}}}},
            {{1.0, USER_EVENT, {{"walker"}}, {{user_event_data = "111, 4, 1, 15000"}}}},
            {{2.0, USER_EVENT, {{"walker"}}, {{user_event_data = "{clip}"}}}}"#));
        let mut p = walker(Vec3::new(3.0, 0.0, 4.0));
        p.script_walk = Walk::to(vec![(h("wpoint1"), Vec3::new(30.0, 0.0, 40.0))], 2, true);
        let seen = Some(script_body::Seen { target: script_body::Target::At(Vec3::ONE), point: None });
        (p.body.look, p.body.aim, p.body.fire) = (seen, seen, true);
        p.body.clip = Some(script_body::Clip::new(UserEvent::parse(clip).clip().unwrap()));
        let mut squad = Squad::default();
        end_pass(&cs, script, 5, &mut p, &mut squad);
        assert!(p.script_walk.is_empty(), "the walk is over");
        assert_eq!(p.position, Vec3::new(3.0, 0.0, 4.0), "cut where it stands: no snap to the point");
        assert!(p.body.look.is_none() && p.body.aim.is_none() && !p.body.fire);
        assert!(p.body.clip.is_some(), "the 104's clip runs its own length");
    }

    /// A 119 on a squad member whose 105 walk is under way (#500; the data are the game's, m09_x_intro's and
    /// m09_x_level_over's): the hold, v0 without v1 (the intro's 8.0 and 10.0 s, which also have v9 without v10)
    /// or v9 without v10 alone (the level-over's 5.0 s), cuts the walk where the character stands and says how
    /// far short of its last point that is; the hand-over to the script's movement (v0 with v1, the intro's
    /// 12.0 s), a v9 with v10 release, a hold that releases in the same 119 (FUN_001294c0, last: the brain
    /// back on in its mode 7; no 119 of the data) and a 119 with neither v0 nor v9 leave the walk going.
    #[test]
    fn a_119_hold_cuts_a_walk_and_a_hand_over_does_not() {
        let cases = [
            ("119, 3, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1", true),
            ("119, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0", true),
            ("119, 3, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1", false),
            ("119, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0", false),
            ("119, 3, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0", false),
            ("119, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1", false),
        ];
        for (data, cuts) in cases {
            let mut cs = Cutscenes::default();
            cs.players.push(Playing { script: h("test_script"), playing: true, restart: false, paused: false, ms: 0, secs: 0.0, next: 0,
                                      running: vec![], held: vec![], looped: false, laps: 0 });
            let mut m = walker(Vec3::new(3.0, 0.0, 4.0));
            m.script_walk = Walk::to(vec![(h("wpoint1"), Vec3::new(3.0, 0.0, 44.0))], 3, true);
            m.layers.push(Layer { clip: 1, time: 0.0, weight: 1.0, once: false, rate: 1.0, fade: 0.2, script: false, in_place: false, kind: None, sway: None });
            let mut squad = Squad(vec![m]);
            let mut player = Player::new(0);
            let said = std::cell::RefCell::new(String::new());
            flags_119(&mut cs, 0, h("walker"), &UserEvent::parse(data), &mut player, &mut squad, &|_, what| *said.borrow_mut() = what);
            let m = &squad.0[0];
            assert_eq!(m.script_walk.is_empty(), cuts, "{data}: the walk is cut or not");
            assert_eq!(m.layers[0].in_place, cuts, "{data}: the clip goes in place when the walk is cut");
            assert!(!m.layers[0].script, "{data}: and is no 104's clip");
            assert_eq!(said.borrow().contains("its 105 walk is cut where it stands at (3.0, 0.0, 4.0), 40.0 m short"), cuts, "{data}: {}", said.borrow());
        }
    }

    /// Only the events that have run get their end callback (the engine ends the ones running): a
    /// script stopped early leaves the later events' effects alone.
    #[test]
    fn the_end_pass_ends_only_the_events_that_ran() {
        let (cs, script) = level(r#"{0.0, USER_EVENT, {"walker", "barrel"}, {user_event_data = "113, 2, 3000, <null>, <null>"}},
            {5.0, USER_EVENT, {"walker", "barrel"}, {user_event_data = "115, 2, 3000, <null>, <null>"}}"#);
        let mut p = walker(Vec3::ZERO);
        let seen = Some(script_body::Seen { target: script_body::Target::At(Vec3::ONE), point: None });
        (p.body.look, p.body.aim) = (seen, seen);
        let mut squad = Squad::default();
        end_pass(&cs, script, 1, &mut p, &mut squad);
        assert!(p.body.look.is_none(), "the 113 that ran is released");
        assert!(p.body.aim.is_some(), "the 115 that hadn't begun isn't");
    }

    /// A 105's second value is its move mode (brain+0x460): 1 creeps (the stick at 0.01: a stand), 2 a
    /// walk, 3 a run, 4 a dash. The route walk (play_script_walk.rs `step`) puts its move at the lower
    /// of the mode and the pace record's level, which climbs from a stand: after the ramp's 0.3 s and
    /// its 1.0 s steps (a walk, a run) the flags are the mode's.
    #[test]
    fn a_105_walks_at_the_pace_its_move_mode_gives() {
        let flags = |mode: i64| {
            let mut p = walker(Vec3::new(0.0, 0.0, 0.0));
            p.script_walk = Walk::to(vec![(h("far"), Vec3::new(0.0, 0.0, -200.0))], mode, true);
            let mut g = bf_viewer::bf::nav::Graph::new(&[]);
            for _ in 0..(5.0f32 * 60.0) as usize {
                held_step(&mut p);
                script_walk::step(&mut p, Some(&mut g), &[], 1.0 / 60.0);
                p.sim_time += 1.0 / 60.0;
            }
            (p.walk, p.sprint, p.move_input.length() > 0.1)
        };
        assert_eq!(flags(1), (false, false, false), "a creep: the stick's 0.01 is a stand");
        assert_eq!(flags(2), (true, false, true), "a walk");
        assert_eq!(flags(3), (false, false, true), "a run");
        assert_eq!(flags(4), (false, true, true), "a dash");
    }

    /// A held character's gun is aimed at a 115's point and its trigger held by a 111.
    #[test]
    fn a_held_character_aims_and_fires_for_its_script() {
        let mut p = walker(Vec3::ZERO);
        let at = Vec3::new(5.0, 1.0, -9.0);
        p.body.aim = Some(script_body::Seen { target: script_body::Target::At(at), point: Some(at) });
        p.body.fire = true;
        held_step(&mut p);
        assert_eq!((p.ai_target, p.aim, p.fire), (Some(at), true, true));
        p.body = Default::default();
        held_step(&mut p);
        assert_eq!((p.ai_target, p.aim, p.fire), (None, false, false));
    }
}

#[cfg(test)]
mod loop_tests {
    use super::*;

    /// A 0.5 s script `loop_test`: a character `walker` aiming (115) at a `barrel` at 0.0, firing (111) at
    /// 0.1 and looking (113) at 0.2 s, a camera `cam` sent along a path `path_x` (10 m over 0.4 s) at 0.0.
    /// The shapes of m05_a's outcasts (115, 111, a 15000 ms fire) and m09_b's bug path (a 30.000 s path
    /// in a 30.051 s script), the lengths made small. The 111 comes after the lap's start, as m05_a's
    /// (0.25-0.5 s): a lap that let go of the fire would show, the new lap's 111 not being due yet.
    const SRC: &str = r#"duration = 0.5;
entities = { { entity_name = "walker", type = COMPOUND, template_name = "NULL", template_id = 0 },
             { entity_name = "barrel", type = COMPOUND, template_name = "NULL", template_id = 0 },
             { entity_name = "cam", type = CAMERA, template_name = "NULL", template_id = 0 },
             { entity_name = "path_x", type = MOTION_PATH, template_name = "NULL", template_id = 0 } };
events = { {0.000000, USER_EVENT, {"walker", "barrel"}, {user_event_data = "115, 2, 3000, <null>, <null>"}},
           {0.000000, START_PATH_ANIMATION, {"cam", "path_x"}, {duration = 0.400000, start_percent = 0.000000, stop_percent = 1.000000, offset = {0.000000,0.000000,0.000000}, up = Y_AXIS, front = NEG_Z_AXIS, flags = POSITION}},
           {0.100000, USER_EVENT, {"walker"}, {user_event_data = "111, 4, 1, 15000"}},
           {0.200000, USER_EVENT, {"walker", "barrel"}, {user_event_data = "113, 2, 3000, <null>, <null>"}} };"#;

    /// The level of `SRC`: the script, the character in the world, the barrel's point, the camera and the path.
    fn level() -> (Cutscenes, Player) {
        let s = Script::parse("loop_test", SRC).expect("the test script reads");
        let mut cs = Cutscenes::default();
        cs.scripts.insert(h("loop_test"), Arc::new(s));
        cs.points.insert(h("barrel"), (Vec3::new(20.0, 1.0, 0.0), None));
        cs.cameras.insert(h("cam"), (Mat4::IDENTITY, 90.0));
        let keys = vec![(0.0, Mat4::IDENTITY), (1.0, Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0)))];
        cs.paths.insert(h("path_x"), PathCurve::new(&bf_viewer::bf::level::LevelPath { name: h("path_x"), transform: Mat4::IDENTITY, keys }));
        let mut walker = Player::new(0);
        walker.trigger_name = h("walker");
        (cs, walker)
    }

    /// A script-trigger's OPERATE on `loop_test` with this command, for the next frame.
    fn ask(cs: &mut Cutscenes, command: i64) {
        cs.requests.push(Request::Script { trigger: 0, script: h("loop_test"), command, signal: -1 });
    }

    /// One frame of the cutscenes (`step`, as play_triggers.rs `run` calls it) of 0.1 s: the clock of
    /// a script that began in an earlier frame is then on whole hundreds of ms (0.1 as an f32 summed as
    /// the player's clock does is never under the exact count).
    fn tick(cs: &mut Cutscenes, tr: &mut Triggers, player: &mut Player, squad: &mut Squad) {
        assert!(step(cs, tr, player, squad, 0.1, Pass::First) == Pass::Done, "nothing here asks something of the world");
    }

    /// Where the camera is along x.
    fn cam_x(cs: &Cutscenes) -> f32 {
        cs.cameras[&h("cam")].0.w_axis.x
    }

    /// Command 1 plays a script looped (the engine's flag, FUN_00204ec0 -> 0x24dc60) and its time must be
    /// strictly more than its length (0x24dec8) to end a lap: at 500 ms of 500 it goes on; at 600 the
    /// engine stops (the look target of the 113 released, the path dropped where it ended) and plays
    /// again from 0 in the same call: the camera is put at the path's start, the 115 sets its target
    /// again, the 111's fire and the hold are not let go, the overshoot (100 ms) is dropped (the next
    /// frame is 100 ms into the lap, not 200). Only a command 4 ends it: all let go.
    #[test]
    fn a_looped_script_laps_at_its_length_and_only_a_command_4_ends_it() {
        let (mut cs, mut walker) = level();
        let (mut tr, mut squad) = (Triggers::default(), Squad::default());
        ask(&mut cs, 1);
        for _ in 0..5 {
            tick(&mut cs, &mut tr, &mut walker, &mut squad);
        }
        let p = &cs.players[0];
        assert!(p.looped && p.playing, "played looped");
        assert_eq!((p.ms, p.laps), (500, 0), "500 ms of a 500 ms script is not past its length");
        assert!(walker.held && walker.body.aim.is_some() && walker.body.fire && walker.body.look.is_some(), "held, aiming, firing, looking");
        assert!((cam_x(&cs) - 10.0).abs() < 1e-3, "the path ended at its end at 400 ms: {}", cam_x(&cs));
        // 600 ms: the lap
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        let p = &cs.players[0];
        assert!(p.playing && p.looped, "still playing, still looped");
        assert_eq!((p.laps, p.ms, p.next), (1, 0, 2), "lap 1, back at 0 with the events at 0 begun (the 115, the path)");
        assert_eq!(p.running.len(), 1, "the path begun again");
        assert!(cam_x(&cs).abs() < 1e-3, "the target is at the path's start in the lap's own call: {}", cam_x(&cs));
        assert!(walker.body.look.is_none(), "the 113's end at the engine's stop released its look target; its next lap's 113 isn't due");
        assert!(walker.body.aim.is_some(), "the 115 begun again at 0");
        assert!(walker.body.fire, "a lap doesn't let go of the 111's fire (the new lap's 111 isn't due for 100 ms)");
        assert!(walker.held && cs.players[0].held == vec![h("walker")], "nobody is released or held again");
        // the next frame: 100 ms into the lap (the overshoot of the last one is gone)
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        assert_eq!(cs.players[0].ms, 100);
        assert!((cam_x(&cs) - 2.5).abs() < 0.05, "a quarter of the way: {}", cam_x(&cs));
        // 300 ms: the 113 of the lap
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        assert!(walker.body.look.is_some(), "the lap's 113 at 200 ms");
        // a second lap: 600 ms after the first
        for _ in 0..3 {
            tick(&mut cs, &mut tr, &mut walker, &mut squad);
        }
        assert_eq!((cs.players[0].laps, cs.players[0].ms), (2, 0), "lap 2 at 600 ms, as the first");
        assert!(walker.body.fire && cs.players[0].next == 2, "the fire of the laps before is on, this lap's 111 (at 100 ms) not begun");
        // a command 4 in that window: the stop frees the 111's timed entry of the earlier laps too, so the fire
        // ends though this lap's 111 hasn't begun; the characters let go, the events' targets released
        ask(&mut cs, 4);
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        let p = &cs.players[0];
        assert!(!p.playing && p.running.is_empty() && p.held.is_empty(), "stopped");
        assert!(!walker.held && walker.body.aim.is_none() && walker.body.look.is_none() && !walker.body.fire, "let go");
        for _ in 0..8 {
            tick(&mut cs, &mut tr, &mut walker, &mut squad);
        }
        assert_eq!(cs.players[0].laps, 2, "no more laps once stopped");
    }

    /// A looped script whose length is 0 or negative (the game compares the time to the length unsigned,
    /// so a negative one never ends; the demo reads it as 0, `update`) laps once a tick and no more: the
    /// time after a lap is 0, which isn't past a length of 0, so the lap's recursion can't run away.
    #[test]
    fn a_looped_script_of_no_length_laps_once_a_tick_and_cannot_run_away() {
        for duration in ["0.0", "-2.5"] {
            let src = format!("duration = {duration};
entities = {{ {{ entity_name = \"walker\", type = COMPOUND, template_name = \"NULL\", template_id = 0 }} }};
events = {{ }};");
            let mut cs = Cutscenes::default();
            cs.scripts.insert(h("loop_test"), Arc::new(Script::parse("loop_test", &src).expect("the test script reads")));
            let (mut tr, mut squad, mut walker) = (Triggers::default(), Squad::default(), Player::new(0));
            walker.trigger_name = h("walker");
            ask(&mut cs, 1);
            for _ in 0..3 {
                tick(&mut cs, &mut tr, &mut walker, &mut squad);
            }
            let p = &cs.players[0];
            assert!(p.playing && p.looped, "{duration}: still looping");
            assert_eq!((p.laps, p.ms), (3, 0), "{duration}: a lap a tick, back at 0 each time");
        }
    }

    /// A script played with command 0 ends at its length as it always did: the stop (the fire and the
    /// hold let go) at the first frame whose time is *past* it, 600 ms (`>=` stopped it at 500). Command 0
    /// on a looped script that plays clears the flag: it plays once more and ends.
    #[test]
    fn a_script_played_once_ends_past_its_length_and_command_0_clears_the_loop() {
        let (mut cs, mut walker) = level();
        let (mut tr, mut squad) = (Triggers::default(), Squad::default());
        ask(&mut cs, 0);
        for _ in 0..5 {
            tick(&mut cs, &mut tr, &mut walker, &mut squad);
        }
        assert!(cs.players[0].playing && !cs.players[0].looped && walker.held, "500 ms: still playing");
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        assert!(!cs.players[0].playing && !walker.held && !walker.body.fire && walker.body.aim.is_none(), "600 ms: ended, let go");
        assert_eq!(cs.players[0].laps, 0);
        // looped, then asked again with command 0 two frames in: the restart at the start of the next frame
        // (FUN_00174b30), the flag cleared by the OPERATE itself (0x24dc60 with 0): one more play, no lap
        ask(&mut cs, 1);
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        assert!(cs.players[0].looped && cs.players[0].playing);
        ask(&mut cs, 0);
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        assert!(!cs.players[0].looped && cs.players[0].playing && cs.players[0].ms == 100, "restarted from 0, not looped");
        for _ in 0..5 {
            tick(&mut cs, &mut tr, &mut walker, &mut squad);
        }
        assert!(!cs.players[0].playing && cs.players[0].laps == 0, "it ended, it didn't lap");
        // commands 2 and 3 leave the flag as it is
        ask(&mut cs, 1);
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        ask(&mut cs, 2);
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        ask(&mut cs, 3);
        tick(&mut cs, &mut tr, &mut walker, &mut squad);
        assert!(cs.players[0].looped);
    }
}

#[cfg(test)]
mod attach_tests {
    use super::*;

    /// A one-script level with the entities listed (name, its type's global, its template) and one
    /// ATTACH_ENTITY of `child` to `parent` at 0.1 s with `params`; its player under way at 100 ms.
    fn level(entities: &[(&str, &str, &str)], child: &str, parent: &str, params: &str) -> (Cutscenes, Arc<Script>) {
        let list: Vec<String> = entities.iter().map(|(name, kind, template)| format!(r#"{{ entity_name = "{name}", type = {kind}, template_name = "{template}",
            template_id = 0, spatialprops = {{ pos = {{0, 0, 0}}, orient = {{ {{1,0,0}},{{0,1,0}},{{0,0,1}} }} }} }}"#)).collect();
        let src = format!("duration = 60.0;\nentities = {{ {} }};\nevents = {{ {{0.100000, ATTACH_ENTITY, {{\"{child}\", \"{parent}\"}}, {{{params}}}}} }};",
                          list.join(", "));
        let s = Arc::new(Script::parse("attach_test", &src).expect("the test script reads"));
        let mut cs = Cutscenes::default();
        cs.scripts.insert(h("attach_test"), s.clone());
        cs.players.push(Playing { script: h("attach_test"), playing: true, restart: false, paused: false, ms: 100, secs: 0.1, next: 1, running: vec![],
                                  held: vec![], looped: false, laps: 0 });
        (cs, s)
    }

    /// The script's attachment begun at 100 ms (`attach_begin`, its first update with it).
    fn begin(cs: &mut Cutscenes, s: &Script, tr: &mut Triggers, player: &mut Player, squad: &mut Squad) {
        let EventKind::Attach(a) = &s.events[0].kind else { panic!("an ATTACH_ENTITY") };
        attach_begin(cs, 0, s, &s.events[0], a, tr, player, squad, &|_, _| {});
    }

    /// Its updates at `ms` (`attach_update`, as `update` runs them); true when they've ended.
    fn tick(cs: &mut Cutscenes, tr: &mut Triggers, player: &Player, squad: &Squad, ms: i64) -> bool {
        let mut running = std::mem::take(&mut cs.players[0].running);
        let mut ended = false;
        for r in &mut running {
            if let Running::Attach(a) = r {
                ended |= attach_update(cs, tr, player, squad, a, ms);
            }
        }
        cs.players[0].running = running;
        ended
    }

    /// e40's spawn-triggers on the dropship (PARENT_CHILD, 0x2768d0 / 0x276a40): the child keeps where
    /// it stood against its parent as the attachment began (the placements: the ship at yaw 91.0 at
    /// (214.81, 67.10, -34.08), trigger_spawn_enemyone at (226.34, 42.10, -33.97)), its `offset` (11.94,
    /// -24.60, -1.61) unread; the path's first key turns the ship to 97.6, carrying the child's world
    /// offset to (11.46, -25.00, -1.22), take05/06's tracked (11.5, -25.0, -1.2). (A camera stands
    /// for the trigger here: the math is the same.)
    #[test]
    fn parent_child_keeps_the_place_it_had_and_turns_with_the_parent() {
        let (mut cs, s) = level(&[("trigger_spawn_enemyone", "CAMERA", "NULL"), ("shrikedrop", "COMPOUND", "NULL")], "trigger_spawn_enemyone", "shrikedrop",
                                "duration = 10000.000000, offset = {11.936554,-24.599991,-1.613811}, up = Y_AXIS, front = NEG_Z_AXIS, \
                                 target_type = ROOT, flags = POSITION + ORIENTATION + PARENT_CHILD");
        let ship = Vec3::new(214.8116, 67.09985, -34.0796);
        cs.objects.insert(h("shrikedrop"), Mat4::from_rotation_translation(Quat::from_rotation_y(91.0f32.to_radians()), ship));
        let child = Mat4::from_rotation_translation(Quat::from_rotation_y(105.2f32.to_radians()), Vec3::new(226.3362, 42.0999, -33.97015));
        cs.cameras.insert(h("trigger_spawn_enemyone"), (child, 90.0));
        let (mut tr, mut player, mut squad) = (Triggers::default(), Player::new(0), Squad::default());
        begin(&mut cs, &s, &mut tr, &mut player, &mut squad);
        // (its first update, at the begin: nothing has moved)
        assert!((cs.cameras[&h("trigger_spawn_enemyone")].0.w_axis - child.w_axis).length() < 1e-3);
        // the path's first key: the ship turned to 97.6, then on along it
        let moved = ship + Vec3::new(-50.0, 3.0, 4.0);
        cs.objects.insert(h("shrikedrop"), Mat4::from_rotation_translation(Quat::from_rotation_y(97.6f32.to_radians()), moved));
        assert!(!tick(&mut cs, &mut tr, &player, &squad, 5000));
        let at = cs.cameras[&h("trigger_spawn_enemyone")].0;
        let offset = at.w_axis.truncate() - moved;
        assert!((offset - Vec3::new(11.461, -25.0, -1.216)).length() < 0.01, "the world offset {offset}");
        // (and turned by the ship's 6.6 degrees too: ORIENTATION)
        let ahead = -at.z_axis.truncate();
        assert!(((-ahead.x).atan2(-ahead.z).to_degrees() - 111.8).abs() < 0.05);
        // 10000 s: still running at the script's 60 s, its end; nothing ends it but the stop
        assert!(!tick(&mut cs, &mut tr, &player, &squad, 60_000));
    }

    /// m09_b's camera_startup_02 on its marine (POSITION + LOOK_AT, no PARENT_CHILD): the camera at
    /// the marine's origin (his root node, `missile::root_point`: 1.05 m over his feet for a model
    /// with no clip, as here) plus the offset in world axes, its -Z along -offset (FUN_0028b000:
    /// looking at that origin, Y up), wherever he runs and whichever way he faces; 6.5 s after it
    /// began it ends, and the camera stays where it was last put.
    #[test]
    fn look_at_rides_at_the_offset_in_world_axes_and_looks_at_the_origin() {
        let (mut cs, s) = level(&[("camera_startup_02", "CAMERA", "NULL"), ("m09_npc_confed_marine_3", "COMPOUND", "NULL")], "camera_startup_02",
                                "m09_npc_confed_marine_3",
                                "duration = 6.500000, offset = {-2.128784,0.580786,1.597473}, up = Y_AXIS, front = NEG_Z_AXIS, target_type = ROOT, \
                                 flags = POSITION + LOOK_AT");
        cs.cameras.insert(h("camera_startup_02"), (Mat4::from_translation(Vec3::new(-442.9, -8.4, 137.7)), 90.0));
        let (mut tr, mut squad) = (Triggers::default(), Squad::default());
        let mut marine = Player::new(0);
        marine.trigger_name = h("m09_npc_confed_marine_3");
        marine.position = Vec3::new(-440.8, -8.0 - GROUND, 136.1);
        marine.yaw = 1.0;
        begin(&mut cs, &s, &mut tr, &mut marine, &mut squad);
        let offset = Vec3::new(-2.128784, 0.580786, 1.597473);
        let check = |cs: &Cutscenes, feet: Vec3| {
            let m = cs.cameras[&h("camera_startup_02")].0;
            assert!((m.w_axis.truncate() - (feet - Vec3::Y * GROUND + offset)).length() < 1e-3);
            assert!((-m.z_axis.truncate()).dot(-offset.normalize()) > 0.9999, "it looks at his origin");
            assert!(m.y_axis.y > 0.97, "Y up");
        };
        check(&cs, Vec3::new(-440.8, -8.0, 136.1));
        // he runs on (his facing doesn't turn it: world axes)
        marine.position = Vec3::new(-426.9, -9.6 - GROUND, 128.8);
        marine.yaw = -2.0;
        assert!(!tick(&mut cs, &mut tr, &marine, &squad, 3000));
        check(&cs, Vec3::new(-426.9, -9.6, 128.8));
        // its end, 0.1 + 6.5 s: that update puts it once more, then it's dropped (`update`)
        assert!(tick(&mut cs, &mut tr, &marine, &squad, 6600));
        let last = cs.cameras[&h("camera_startup_02")].0;
        cs.players[0].running.clear();
        marine.position += Vec3::new(5.0, 0.0, -1.0);
        assert!(!tick(&mut cs, &mut tr, &marine, &squad, 7000));
        assert_eq!(cs.cameras[&h("camera_startup_02")].0, last, "left where it was");
    }

    /// e16_failure's Final_cam on its chopper (LOOK_AT alone, offset 0, 8 s): the camera isn't moved
    /// (no POSITION) and turns toward the chopper from where it stands, `parent.pos - (child.pos +
    /// offset)` (its own position read back, 0x276d38), so it pans after the chopper as it flies
    /// off; with no direction (the chopper at the camera's own place) it keeps its turn; it ends at
    /// 0.1 + 8 s.
    #[test]
    fn look_at_alone_turns_the_child_toward_its_parent_from_where_it_stands() {
        let (mut cs, s) = level(&[("Final_cam", "CAMERA", "NULL"), ("fv_chopper_nondestory_0", "COMPOUND", "NULL")], "Final_cam", "fv_chopper_nondestory_0",
                                "duration = 8.000000, offset = {0.000000,0.000000,0.000000}, up = Y_AXIS, front = NEG_Z_AXIS, target_type = ROOT, \
                                 flags = LOOK_AT");
        let cam_at = Vec3::new(10.0, 5.0, 0.0);
        cs.cameras.insert(h("Final_cam"), (Mat4::from_translation(cam_at), 90.0));
        let chopper = Vec3::new(30.0, 15.0, -20.0);
        cs.objects.insert(h("fv_chopper_nondestory_0"), Mat4::from_translation(chopper));
        let (mut tr, mut player, mut squad) = (Triggers::default(), Player::new(0), Squad::default());
        begin(&mut cs, &s, &mut tr, &mut player, &mut squad);
        let look = |cs: &Cutscenes| {
            let m = cs.cameras[&h("Final_cam")].0;
            (m.w_axis.truncate(), -m.z_axis.truncate())
        };
        let (at, ahead) = look(&cs);
        assert!((at - cam_at).length() < 1e-5, "not moved");
        assert!(ahead.dot((chopper - cam_at).normalize()) > 0.9999, "turned at the chopper");
        // the chopper flies off: the camera pans after it from where it stands
        let away = Vec3::new(-40.0, 25.0, -60.0);
        cs.objects.insert(h("fv_chopper_nondestory_0"), Mat4::from_translation(away));
        assert!(!tick(&mut cs, &mut tr, &player, &squad, 2000));
        let (at, ahead) = look(&cs);
        assert!((at - cam_at).length() < 1e-5 && ahead.dot((away - cam_at).normalize()) > 0.9999);
        // no direction: its turn kept
        cs.objects.insert(h("fv_chopper_nondestory_0"), Mat4::from_translation(cam_at));
        assert!(!tick(&mut cs, &mut tr, &player, &squad, 3000));
        assert!(look(&cs).1.dot((away - cam_at).normalize()) > 0.9999);
        assert!(tick(&mut cs, &mut tr, &player, &squad, 8100), "its end");
    }

    /// A path whose target isn't bound yet is begun all the same (the path's begin 0x275250 tests no
    /// entity) and idles; once its target is bound its update (0x275290) moves it: a camera that comes
    /// in after the begin, put at the path's point for the time.
    #[test]
    fn a_path_whose_target_isnt_bound_idles_until_it_is() {
        let src = r#"duration = 10.0;
entities = { { entity_name = "late_cam", type = CAMERA, template_name = "NULL", template_id = 0 },
             { entity_name = "path_x", type = MOTION_PATH, template_name = "NULL", template_id = 0 } };
events = { {0.000000, START_PATH_ANIMATION, {"late_cam", "path_x"}, {duration = 2.000000, start_percent = 0.000000, stop_percent = 1.000000, offset = {0.000000,0.000000,0.000000}, up = Y_AXIS, front = NEG_Z_AXIS, flags = POSITION}} };"#;
        let s = Script::parse("path_test", src).expect("the test script reads");
        let mut cs = Cutscenes::default();
        cs.players.push(Playing { script: h("path_test"), playing: true, restart: false, paused: false, ms: 0, secs: 0.0, next: 1, running: vec![],
                                  held: vec![], looped: false, laps: 0 });
        let keys = vec![(0.0, Mat4::IDENTITY), (1.0, Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0)))];
        cs.paths.insert(h("path_x"), PathCurve::new(&bf_viewer::bf::level::LevelPath { name: h("path_x"), transform: Mat4::IDENTITY, keys }));
        let (mut tr, mut player, mut squad) = (Triggers::default(), Player::new(0), Squad::default());
        event(&mut cs, 0, &s, &s.events[0], &mut tr, &mut player, &mut squad);
        assert_eq!(cs.players[0].running.len(), 1, "begun, idle");
        cs.cameras.insert(h("late_cam"), (Mat4::IDENTITY, 90.0));
        let running = std::mem::take(&mut cs.players[0].running);
        let Some(Running::Path(run)) = running.first() else { panic!("a path") };
        assert!(!follow(&mut cs, &mut tr, &player, &squad, run, 1000), "under way");
        let at = cs.cameras[&h("late_cam")].0.w_axis.truncate();
        assert!((at - Vec3::new(5.0, 0.0, 0.0)).length() < 0.05, "half way along it at 1 s of 2: {at}");
    }

    /// LOOK_AT alone with an offset: the direction is `parent.pos - (child.pos + offset)`, the offset
    /// added to where the child stands (0x276d3b-0x276d93), not to the parent's place, and the child
    /// isn't moved by it.
    #[test]
    fn look_at_alone_adds_the_offset_to_the_childs_own_place() {
        let (mut cs, s) = level(&[("cam", "CAMERA", "NULL"), ("target", "COMPOUND", "NULL")], "cam", "target",
                                "duration = 8.000000, offset = {0.000000,10.000000,0.000000}, up = Y_AXIS, front = NEG_Z_AXIS, target_type = ROOT, \
                                 flags = LOOK_AT");
        let cam_at = Vec3::new(0.0, 0.0, 0.0);
        cs.cameras.insert(h("cam"), (Mat4::from_translation(cam_at), 90.0));
        let target = Vec3::new(0.0, 0.0, -20.0);
        cs.objects.insert(h("target"), Mat4::from_translation(target));
        let (mut tr, mut player, mut squad) = (Triggers::default(), Player::new(0), Squad::default());
        begin(&mut cs, &s, &mut tr, &mut player, &mut squad);
        let m = cs.cameras[&h("cam")].0;
        let want = (target - (cam_at + Vec3::new(0.0, 10.0, 0.0))).normalize();
        assert!((m.w_axis.truncate() - cam_at).length() < 1e-5, "not moved");
        assert!((-m.z_axis.truncate()).dot(want) > 0.9999, "looking down 26.6 degrees, from 10 m over itself to the target");
        assert!((-m.z_axis.truncate()).dot((target - cam_at).normalize()) < 0.95, "not straight at the target");
    }

    /// An attachment whose child isn't bound yet is begun all the same and idles until it is (the
    /// engine's entity, made at the parse, runs on its own kept transform; a child bound later moves
    /// from its next update): a POSITION attachment's camera, put at its parent + offset once it
    /// comes into the world.
    #[test]
    fn an_attachment_whose_child_isnt_bound_idles_until_it_is() {
        let (mut cs, s) = level(&[("late_cam", "CAMERA", "NULL"), ("ship", "COMPOUND", "NULL")], "late_cam", "ship",
                                "duration = 10000.000000, offset = {0.000000,-25.000000,0.000000}, up = Y_AXIS, front = NEG_Z_AXIS, target_type = ROOT, \
                                 flags = POSITION");
        let ship = Vec3::new(50.0, 60.0, -20.0);
        cs.objects.insert(h("ship"), Mat4::from_translation(ship));
        let (mut tr, mut player, mut squad) = (Triggers::default(), Player::new(0), Squad::default());
        begin(&mut cs, &s, &mut tr, &mut player, &mut squad);
        assert_eq!(cs.players[0].running.len(), 1, "begun");
        assert!(!tick(&mut cs, &mut tr, &player, &squad, 1000), "idle, not ended");
        cs.cameras.insert(h("late_cam"), (Mat4::IDENTITY, 90.0));
        assert!(!tick(&mut cs, &mut tr, &player, &squad, 2000));
        assert!((cs.cameras[&h("late_cam")].0.w_axis.truncate() - (ship - Vec3::Y * 25.0)).length() < 1e-5, "put once bound");
    }

    /// m01_a's FOV_camera_0 on Tex (PARENT_CHILD at 8.105 s, 10000 s): the level's camera-object (80.36,
    /// 131.61, -101.06, looking along (-0.71, 0, 0.71)) against Tex at his spawn (the demo's floor
    /// there 129.69, facing (0.80, 0, -0.60): his root node 1.05 m up without a clip) is 0.896 m in
    /// front of his face and 0.87 m over his root, looking back at him; it stays so where his walk
    /// takes and turns him (direction_point4, facing +z).
    #[test]
    fn a_camera_rides_in_front_of_tex() {
        let (mut cs, s) = level(&[("FOV_camera_0", "CAMERA", "NULL"), ("tex_1", "COMPOUND", "NULL")], "FOV_camera_0", "tex_1",
                                "duration = 10000.000000, offset = {0.723587,0.814911,-0.528320}, up = Y_AXIS, front = NEG_Z_AXIS, target_type = ROOT, \
                                 flags = POSITION + ORIENTATION + PARENT_CHILD");
        let cam = Transform::from_translation(Vec3::new(80.35735, 131.6074, -101.0628)).looking_to(Vec3::new(-0.707108, 0.0, 0.707108), Vec3::Y);
        cs.cameras.insert(h("FOV_camera_0"), (cam.compute_matrix(), 90.0));
        let (mut tr, mut squad) = (Triggers::default(), Squad::default());
        let mut tex = Player::new(0);
        tex.trigger_name = h("tex_1");
        tex.position = Vec3::new(79.63376, 129.69 - GROUND, -100.5345);
        tex.yaw = (-0.802817f32).atan2(0.596225);
        begin(&mut cs, &s, &mut tr, &mut tex, &mut squad);
        let place = |cs: &Cutscenes, tex: &Player| {
            let m = cs.cameras[&h("FOV_camera_0")].0;
            let forward = Quat::from_rotation_y(tex.yaw) * Vec3::NEG_Z;
            let d = m.w_axis.truncate() - super::super::missile::root_point(tex);
            (d.dot(forward), d.y, (-m.z_axis.truncate()).dot(forward))
        };
        let (ahead, up, facing) = place(&cs, &tex);
        assert!((ahead - 0.896).abs() < 0.002 && (up - 0.867).abs() < 0.002 && facing < -0.98, "{ahead} {up} {facing}");
        tex.position = Vec3::new(82.26, 129.69 - GROUND, -93.38);
        tex.yaw = std::f32::consts::PI;
        assert!(!tick(&mut cs, &mut tr, &tex, &squad, 19_458));
        let (ahead, up, facing) = place(&cs, &tex);
        assert!((ahead - 0.896).abs() < 0.002 && (up - 0.867).abs() < 0.002 && facing < -0.98, "{ahead} {up} {facing}");
    }

    /// FUN_0028b000 with the data's NEG_Z_AXIS front and Y_AXIS up is a camera looking along the
    /// direction with Y up; straight up it takes world Z for the reference (|dot| over 0.99); a zero
    /// direction, or a front and an up on one axis, is none.
    #[test]
    fn the_look_at_frame() {
        let d = Vec3::new(2.128784, -0.580786, -1.597473);
        let q = look_frame(d, 5, 1).unwrap();
        let want = Transform::default().looking_to(d, Vec3::Y).rotation;
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            assert!((q * axis - want * axis).length() < 1e-5, "{axis}: {} against {}", q * axis, want * axis);
        }
        let up = look_frame(Vec3::Y, 5, 1).unwrap();
        assert!((up * Vec3::NEG_Z - Vec3::Y).length() < 1e-5, "its front along +Y");
        assert!((up * Vec3::Y - Vec3::NEG_Z).length() < 1e-5, "its up Y x (Y x Z) = -Z");
        assert!(look_frame(Vec3::ZERO, 5, 1).is_none() && look_frame(d, 2, 5).is_none());
        // (a +Z front: its Z along the direction)
        let z = look_frame(d, 2, 1).unwrap();
        assert!((z * Vec3::Z - d.normalize()).length() < 1e-5);
    }
}
