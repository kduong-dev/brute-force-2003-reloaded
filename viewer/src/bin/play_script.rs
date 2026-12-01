//! The level's cutscenes (#222, the tutorial's step 3 of #28; viewer/docs/cutscenes.md): the
//! .gscr scripts (bf/gscr.rs) played as default.xbe's script player plays them, their cameras,
//! the letterbox and the holds on the characters. Written from the code (the addresses are in
//! the comments and in viewer/docs/code-map/cutscenes.md, "Cutscenes"); the HUD's fade is
//! play_hud_fade.rs (#380).
//!
//! The player. Every script of the level has its own player (FUN_00174180 registers one per
//! scripts/*.gscr at load, FUN_00174460). A script-trigger's OPERATE asks it to start
//! (FUN_00204ec0: its entry's `<script command>` 0 or 1 plays it from the start, 2 pauses, 3
//! resumes, 4 stops); the start itself happens in the player's next update (FUN_00174930 ->
//! FUN_00174b30), so two OPERATEs in one frame (the opening's two FIRST_UPDATEs, play_triggers.rs)
//! start it once. The start holds every character the script names (FUN_00174e10). Each update
//! advances its clock by the frame's milliseconds (FUN_00174270) and runs the events that are due,
//! in order; the running path animations follow (the list at +0x98); at `duration` it stops
//! (FUN_00174bd0), releasing the characters it held (FUN_00174e70). An event whose signal asks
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
//!  * 101 on a camera with 0: the view cuts to it (FUN_00173270: the view's +0x8c, its cut flag);
//!    with 1-3 on a camera or the script itself: back to the game's camera (FUN_00072f00: the
//!    follow camera snaps). Only in a mission (the world's +0xbec +0x18);
//!  * 119 on a character: the cutscene flags (0x17206d, the fields FUN_001753f0 reads): the hold
//!    (char+0x834 bit 0: its AI and its player's controls off, FUN_00129470), the scripted
//!    movement (bits 0 and 1, FUN_001294a0) or the release (FUN_001294c0); a held character is
//!    released when the script stops. The tutorial's 119s all hold;
//!  * 105 on a character: it walks to the listed world points, held (0x171f7a; a straight walk
//!    here, the ticket's stub);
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
//! START_PATH_ANIMATION moves its first entity (a camera here) along its second (a path) over its
//! `duration` (the event class at 0x392520: 0x275290 each frame): see `PathCurve`.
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
//!  * BF_SCRIPT_LOG=1: each script's start and end, every event as it runs (the camera cuts, the
//!    paths, the holds, the signals sent, the fades asked), the letterbox and the cutscene bit.
//!  * BF_NO_FADE=1 (play_mission.rs): no level start fade, and no script's 120 either.
//!  * BF_NO_SCRIPT_BODY=1 (#391): 104, 111, 113 and 115 are logged, not run (the A / B of a capture).
//!  * BF_SCRIPT_CAM=<s>,<x>,<y>,<z>,<yaw>,<pitch>[,<across>][;...] (#391): from sim second s the view
//!    is that camera of the test's own (degrees; 90 across without a seventh value), over the
//!    game's and the script's: `view`. BF_BODY_LOG=1 is play_script_body.rs's.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use bf_viewer::bf::gscr::{self, flags, EntityKind, EventKind, PathAnimation, Script, UserEvent};
use bf_viewer::bf::hash::h;
use bf_viewer::bf::triggers::sig;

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
        .add_systems(Update, view.after(update_hud).run_if(in_state(AppState::Playing)));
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
/// it too, bits 0 and 1), before it's in the world (`Player::absent`). A walk left over once the
/// script has let it go doesn't: its release clears both bits (FUN_00174e70, FUN_001294c0).
pub fn blocks_input(p: &Player) -> bool {
    in_cutscene() || p.held || p.absent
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
/// A scripted walker has reached its world point within this (m): a guess (the walk is the
/// ticket's stub, a straight line).
const WALK_ARRIVE: f32 = 0.6;
/// A scripted walker that hasn't come WALK_PROGRESS m closer to its point for WALK_STALL s is
/// taken as blocked and gives that point up (on to the next, or it stands): a guess, the straight
/// walk's stand-in for the brain's route round what's in its way (FUN_00171710). m09_a's startup
/// sends Brutus to cover_point413 through a wall.
const WALK_PROGRESS: f32 = 0.1;
const WALK_STALL: f32 = 1.0;

/// A 105's walk (play.rs `Player::script_walk`): the world points left, in turn, and for the
/// first the closest the walker has come and how long since it last came WALK_PROGRESS closer.
/// `mode` is the move mode the event's second value gives (FUN_000182c0 keeps it at brain+0x460,
/// which the AI's move FUN_0004d970 takes as its mode 0: 1 creeps, 2 walks, 3 runs, 4 dashes): 2 in
/// e34's, 3 in 41 of the game's 60 (m01_a's feral, the e-missions' squads), 4 in m03_a_end's.
#[derive(Clone, Debug)]
pub struct Walk {
    points: Vec<Vec3>,
    best: f32,
    stalled: f32,
    mode: i64,
}

impl Default for Walk {
    fn default() -> Walk {
        Walk { points: vec![], best: f32::INFINITY, stalled: 0.0, mode: WALK_MODE }
    }
}

/// The move mode of a 105 whose value says none (FUN_0004d970's mode 2: a walk).
const WALK_MODE: i64 = 2;

impl Walk {
    /// A walk to these points in this move mode.
    fn to(points: Vec<Vec3>, mode: i64) -> Walk {
        Walk { points, mode, ..Default::default() }
    }

    /// Whether it has no point left.
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// The point it is walking to now, None once it has none left.
    pub fn goal(&self) -> Option<Vec3> {
        self.points.first().copied()
    }

    /// The first point given up or reached: on to the next.
    fn next(&mut self) {
        self.points.remove(0);
        (self.best, self.stalled) = (f32::INFINITY, 0.0);
    }

    /// No walk.
    pub fn clear(&mut self) {
        *self = Walk::default();
    }
}

/// The cutscenes' state (see the module notes).
#[derive(Resource, Default)]
pub struct Cutscenes {
    /// the level's scripts by name hash (`Game::scripts`)
    scripts: HashMap<u32, Arc<Script>>,
    /// the scripts that have been started (one player each), in the order they first were
    players: Vec<Playing>,
    /// the level's camera-objects by name: where each is now (paths move them) and its horizontal
    /// FOV (degrees)
    cameras: HashMap<u32, (Mat4, f32)>,
    /// the level's paths by name
    paths: HashMap<u32, PathCurve>,
    /// the level's world points by name (105's): where, and their orientation if they have one
    points: HashMap<u32, (Vec3, Option<Quat>)>,
    /// the camera the view shows (the view's +0x8c), None the game's own
    shown: Option<u32>,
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
/// playing, a start asked (+0xa4), paused (+0x7c), its clock (ms, +0x88), the next event, its
/// running path animations (+0x98) and the characters it holds (its list at +0xc4).
struct Playing {
    script: u32,
    playing: bool,
    restart: bool,
    paused: bool,
    ms: i64,
    /// the clock in seconds, kept whole (the manager's own, FUN_00174270, turned into ms)
    secs: f64,
    next: usize,
    paths: Vec<Running>,
    held: Vec<u32>,
}

/// A START_PATH_ANIMATION under way: who moves (an entity name's hash), along which path, from
/// when (ms), its parameters.
struct Running {
    target: u32,
    path: u32,
    from: i64,
    anim: PathAnimation,
}

/// What the triggers ask of the cutscenes (play_triggers.rs pushes them; `step` does them).
pub enum Request {
    /// a script-trigger's OPERATE (FUN_00204ec0): its script (`script-name`), its entry's
    /// `<script command>` (0 / 1 play from the start, 2 pause, 3 resume, 4 stop), and the signal
    /// it came on (the level's start, FIRST_UPDATE, is skipped under BF_TEST_GOTO / BF_SCRIPT)
    Script { trigger: u32, script: u32, command: i64, signal: i64 },
    /// a letterbox-trigger's OPERATE (show) or STOP (hide), over that many seconds
    Letterbox { trigger: u32, show: bool, secs: f32 },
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

/// A map starts: the level's scripts, cameras, paths and points; the hooks read.
fn start(mut commands: Commands, game: Res<GameData>, map: Res<MapLevel>, current: Res<CurrentMap>) {
    CUTSCENE.store(false, Ordering::Relaxed);
    LEVEL_STARTED.store(false, Ordering::Relaxed);
    let mut cs = Cutscenes { log: std::env::var("BF_SCRIPT_LOG").is_ok(), bars_to: 0.0, test_cam: test_cams(), ..Default::default() };
    let hook = std::env::var("BF_SCRIPT").ok();
    cs.off = hook.as_deref().is_some_and(|v| matches!(v.trim(), "off" | "none" | "0"));
    cs.skip_start = !spawns_wait();
    if let Some(v) = hook.filter(|_| !cs.off) {
        let mut it = v.split(',').map(str::trim);
        let name = it.next().unwrap_or("");
        let at = it.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        cs.hook = Some((h(name), at, false));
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
    }
    if cs.log {
        cs.names = game.0.script_names.clone();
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

    /// The end screen's view (#226, FUN_001092e0 as the end screen opens): the view cut to the
    /// level camera `camera` (one of the level's end cameras, play_mission.rs picks it; None
    /// keeps the view) and the letterbox in at once (FUN_00073460 with 0 s).
    pub fn end_view(&mut self, camera: Option<u32>) {
        if let Some(c) = camera.filter(|c| self.cameras.contains_key(c)) {
            self.shown = Some(c);
        }
        self.letterbox(true, 0.0);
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
                let why = [(in_cutscene(), "the cutscene bit"), (player.held, "held"), (player.absent, "not in the world")]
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
            Request::Letterbox { trigger, show, secs } => {
                cs.letterbox(show, secs);
                if cs.log {
                    println!("t {:.2}: {}: the letterbox {} over {secs} s", cs.clock, cs.label(trigger), if show { "in" } else { "out" });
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
                        cs.players.push(Playing { script, playing: false, restart: false, paused: false, ms: 0, secs: 0.0, next: 0, paths: vec![], held: vec![] });
                        cs.players.len() - 1
                    }
                };
                let p = &mut cs.players[k];
                match command {
                    // play from the start: +0xa4, done by the update (FUN_00174930)
                    0 | 1 => p.restart = true,
                    2 => p.paused = true,
                    3 => p.paused = false,
                    _ => {
                        stop(cs, k, player, squad);
                        continue;
                    }
                }
                if cs.log {
                    let what = match command { 0 | 1 => "plays", 2 => "pauses", _ => "resumes" };
                    println!("t {:.2}: {by} {what} {}", cs.clock, cs.label(script));
                }
            }
        }
    }
}

/// Script `k`'s update (FUN_00174930): its start if asked (FUN_00174b30: the characters it names
/// held, FUN_00174e10), its clock on by the frame (not while paused), the events now due, its
/// paths, and its end at `duration` (FUN_00174bd0). True when it stopped after an event that asked
/// something of the world (`step`); `resumed`, it goes on from there (its start and clock done).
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
        (p.restart, p.playing, p.paused, p.ms, p.secs, p.next) = (false, true, false, 0, 0.0, 0);
        p.paths.clear();
        // every character it names that's in the world, held (FUN_00174e10 -> FUN_00174cd0; one
        // not in the world yet isn't bound to it)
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
    // the path animations under way (the list at +0x98: each one's update, 0x275290, until its end)
    let paths = std::mem::take(&mut cs.players[k].paths);
    let mut keep = vec![];
    for r in paths {
        let done = follow(cs, &r, now);
        if !done {
            keep.push(r);
        } else if cs.log {
            println!("t {:.2}: {}: {} reaches the end of {}", cs.clock, s.name, cs.label(r.target), cs.label(r.path));
        }
    }
    // (a path started by this frame's events is in the player's list already)
    let p = &mut cs.players[k];
    keep.append(&mut p.paths);
    p.paths = keep;
    if now >= (s.duration as f64 * 1000.0).round() as i64 {
        stop(cs, k, player, squad);
    }
    false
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
/// s: `held_step` ends a walk there.) Only the events that have begun: `ran` is how many.
fn end_pass(cs: &Cutscenes, script: u32, ran: usize, player: &mut Player, squad: &mut Squad) {
    let Some(s) = cs.scripts.get(&script) else { return };
    for ev in &s.events[..ran.min(s.events.len())] {
        let EventKind::User(u) = &ev.kind else { continue };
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
                        Some(d) => format!(": its walk is cut where it stands, {d:.1} m short of its point at {:.1} {:.1}", c.position.x, c.position.z),
                        None => ": its walk was done".to_string(),
                    });
                }
                c.script_walk.clear();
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
            // stops as the per-tick method that sets it again, 0x172494, stops being called)
            _ => {
                if cs.log && c.body.fire {
                    println!("t {:.2}: {} ends: {first}'s 111 lets go of the triggers", cs.clock, s.name);
                }
                c.body.fire = false;
            }
        }
    }
}

/// Script `k` stops (FUN_00174bd0): the events' end callbacks (`end_pass`), its paths dropped, the
/// characters it held released (FUN_00174e70: char+0x834 bits 0 and 1 cleared).
fn stop(cs: &mut Cutscenes, k: usize, player: &mut Player, squad: &mut Squad) {
    if cs.players[k].playing {
        end_pass(cs, cs.players[k].script, cs.players[k].next, player, squad);
    }
    let p = &mut cs.players[k];
    let was = p.playing;
    p.playing = false;
    p.restart = false;
    p.paths.clear();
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
/// with it, its player's controls back; another's goes on, the brain's goal (FUN_00171710) that
/// the release lets it pursue (until there or blocked, `held_step`).
fn let_go(u: &mut Player, controlled: bool) {
    u.held = false;
    if controlled {
        // (and its walk's stride: the controls set it again from the next frame)
        u.script_walk.clear();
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
            let movable = cs.cameras.contains_key(&name);
            if !movable || !cs.paths.contains_key(&path) {
                say(cs, format!("START_PATH_ANIMATION along {}: not run ({})", ev.entities.get(1).map_or("-", String::as_str),
                                if movable { "no such path on the level" } else { "only cameras are moved (#232)" }));
                return;
            }
            say(cs, format!("START_PATH_ANIMATION along {} over {:.3} s ({:.2}..{:.2}, flags {}{})", ev.entities[1], anim.duration, anim.start,
                            anim.stop, anim.flags, if anim.event_flags != 0 { ", by the keys' times" } else { "" }));
            let from = (ev.time as f64 * 1000.0).round() as i64;
            let r = Running { target: name, path, from, anim: anim.clone() };
            // its first step now (the event's update runs in the frame it starts)
            let now = cs.players[k].ms;
            if !follow(cs, &r, now) {
                cs.players[k].paths.push(r);
            }
        }
        EventKind::Other(kind, _) => say(cs, format!("event type {kind}: not run (#232)")),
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
                        say(cs, format!("101: the view cuts to it (FOV {:.0} across)", cs.cameras.get(&name).map_or(0.0, |c| c.1)));
                    } else if (own && (1..=3).contains(&arg)) || (arg == 1 && kind == EntityKind::Camera) {
                        // (the script's own 1-3, 0x1761b0; a camera's 1 hands it to the script's,
                        // 0x1732c0, whose 2 and 3 do nothing)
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
/// from those, v9 with v10 release it (FUN_001294c0), last. The others (v6 an entity flag, v2 /
/// v7 the character's FUN_001268b0, v8, v11 its brain reset) are logged. One not in the world
/// gets nothing (`unit`).
#[allow(clippy::too_many_arguments)]
fn flags_119(cs: &mut Cutscenes, k: usize, name: u32, u: &UserEvent, player: &mut Player, squad: &mut Squad,
             say: &dyn Fn(&Cutscenes, String)) {
    let v: Vec<bool> = (0..12).map(|i| u.int(i) != 0).collect();
    // (the scripted movement, v0 with v1, holds it as the hold does: its brain the script's, which
    // nothing moves here but a 105)
    let hold = (v[0] && !v[1]) || (v[9] && !v[10]) || (v[0] && v[1]);
    let free = v[9] && v[10];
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
            if free {
                let_go(u, controlled);
            }
            let what = match (hold, free) { (true, true) => "held, then released", (true, false) => "held", (false, true) => "released", _ => "on the list" };
            say(cs, format!("119: {what}{rest}"));
        }
        None => say(cs, "119: not in the world (its entity isn't bound): nothing".into()),
    }
}

/// CT_TOGGLE_WEAPON and CT_RELOAD_WEAPON (the CT_ name table 0x3c0360: the command handler
/// 0x122040's jump table 0x12276c, cases 9 and 17): two of the three commands the scripts' 100s
/// send (twenty uses: e34_startup, e40_start, E01_Startup, e05_start, e13_intro, e16_startup,
/// m09_c_intro). The third, CT_TOGGLE_CROUCH (15, 0x12247b: e34's Hawk at 16.39 and 20.69 s,
/// e13's), isn't run: the demo's squad AI sets the crouch every frame for a member the script
/// doesn't hold (e34's Hawk isn't held at 16.39 s: her copy comes after the script's start), so
/// the first toggle was lost and the second crouched her for the opening's last seconds.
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

/// 105 on a character (0x171f7a): it's handed to the script's movement and walks to the world
/// points listed after the ':' ("105, 4, 0, 1, 1, 0, 1:wpoint1380": one point), in turn: a
/// straight walk (`held_step`), the ticket's stub for the brain's goal (FUN_00171710). One not in
/// the world gets nothing (`unit`).
#[allow(clippy::too_many_arguments)]
fn walk_105(cs: &mut Cutscenes, k: usize, name: u32, u: &UserEvent, player: &mut Player, squad: &mut Squad,
            say: &dyn Fn(&Cutscenes, String)) {
    let list = u.raw.split(':').nth(1).unwrap_or("");
    let points: Vec<Vec3> = list.split_whitespace().filter_map(|p| cs.points.get(&h(p)).map(|q| q.0)).collect();
    if points.is_empty() {
        say(cs, format!("105: no world point in '{list}'"));
        return;
    }
    // (the event's second value: the move mode the brain's scripted walk goes in, brain+0x460)
    let mode = u.int(1);
    match unit(player, squad, name) {
        Some((u, _)) => {
            // (BF_SCRIPT_LOG: from where, and how far the last point is: the walk's length the end
            // pass cuts short or finds done)
            let (from, last) = (u.position, *points.last().unwrap_or(&u.position));
            u.script_walk = Walk::to(points, mode);
            u.held = true;
            hold_list(&mut cs.players[k], name);
            say(cs, format!("105: {} to {} from ({:.1}, {:.1}, {:.1}), {:.1} m from its last point", match mode { 1 | 2 => "walks", 3 => "runs", _ => "dashes" },
                            list.trim(), from.x, from.y, from.z, Vec2::new(last.x - from.x, last.z - from.z).length()));
        }
        None => say(cs, format!("105 to {}: not in the world (its entity isn't bound): nothing", list.trim())),
    }
}

/// A path animation's step at `now` (ms; 0x275290): its target (a camera) to the path's point and
/// turn for the time. Done (true) once `now` is past its end (it has been put at its end then).
fn follow(cs: &mut Cutscenes, r: &Running, now: i64) -> bool {
    let (Some(path), Some(cam)) = (cs.paths.get(&r.path), cs.cameras.get(&r.target)) else { return true };
    let a = &r.anim;
    let elapsed = (now - r.from).max(0);
    let dur = (a.duration as f64 * 1000.0).round() as i64;
    // the path's share now (0x275630): no stretch, its end; else the start plus the elapsed share
    let span = a.stop - a.start;
    let p = if span == 0.0 { 1.0 } else if dur <= 0 { a.stop } else { a.start + elapsed as f32 / dur as f32 * span };
    let mut m = cam.0;
    let (scale, mut rot, mut pos) = m.to_scale_rotation_translation();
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
    m = Mat4::from_scale_rotation_translation(scale, rot, pos);
    if let Some(c) = cs.cameras.get_mut(&r.target) {
        c.0 = m;
    }
    // (USE_SCRIPT_DURATION: until the script's end)
    a.flags & flags::USE_SCRIPT_DURATION == 0 && now >= r.from + dur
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
/// for the others, in place of their controls or AI; dt the frame's): nothing reaches it but a
/// script's walk (105), which takes it to each of its points in turn at a walk, facing the way,
/// giving a point up once it's stuck (WALK_STALL); at the last it stands.
pub fn held_step(m: &mut Player, dt: f32) {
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
    while let Some(&goal) = m.script_walk.points.first() {
        let to = Vec2::new(goal.x - m.position.x, goal.z - m.position.z);
        let d = to.length();
        let w = &mut m.script_walk;
        if d < w.best - WALK_PROGRESS {
            (w.best, w.stalled) = (d, 0.0);
        } else {
            w.stalled += dt;
        }
        if d > WALK_ARRIVE && w.stalled < WALK_STALL {
            let mode = w.mode;
            m.cam_yaw = (-to.x).atan2(-to.y);
            m.face_yaw = Some(m.cam_yaw);
            m.move_input = Vec2::new(0.0, 1.0);
            // (the move mode, FUN_0004d970: 1 and 2 on the stick at a walk, 3 a run, 4 a dash)
            (m.walk, m.sprint) = (mode < 3, mode >= 4);
            return;
        }
        let log = std::env::var("BF_SCRIPT_LOG").is_ok();
        if d > WALK_ARRIVE && log {
            println!("t {:.2}: a script's walk is stuck {d:.1} m short of its point: given up", m.sim_time);
        }
        w.next();
        // (the walk's arrival: the game ends the 105 here, its end callback, 0x1724f0: the tap's
        // MARKER hits at 21.8, 22.5 and 23.1 s of e34_startup)
        if m.script_walk.is_empty() && log {
            println!("t {:.2}: {}'s walk is done at ({:.1}, {:.1}, {:.1})", m.sim_time, unit_name(m), m.position.x, m.position.y, m.position.z);
        }
    }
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
    // (the way to look at a character the script's cameras don't, e.g. Tex's face in m01_a's 113s,
    // whose own camera rides him by an ATTACH_ENTITY the demo doesn't run yet, #392)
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
        p.script_walk = Walk::to(vec![Vec3::new(30.0, 0.0, 40.0)], 2);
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

    /// A 105's second value is its move mode (brain+0x460): 2 a walk, 3 a run, 4 a dash. `held_step`
    /// sets the stride from it.
    #[test]
    fn a_105_walks_at_the_pace_its_move_mode_gives() {
        let step = |mode: i64| {
            let mut p = walker(Vec3::ZERO);
            p.script_walk = Walk::to(vec![Vec3::new(0.0, 0.0, -20.0)], mode);
            held_step(&mut p, 1.0 / 60.0);
            (p.walk, p.sprint, p.move_input.y > 0.5)
        };
        assert_eq!(step(2), (true, false, true), "a walk");
        assert_eq!(step(3), (false, false, true), "a run");
        assert_eq!(step(4), (false, true, true), "a dash");
    }

    /// A held character's gun is aimed at a 115's point and its trigger held by a 111.
    #[test]
    fn a_held_character_aims_and_fires_for_its_script() {
        let mut p = walker(Vec3::ZERO);
        let at = Vec3::new(5.0, 1.0, -9.0);
        p.body.aim = Some(script_body::Seen { target: script_body::Target::At(at), point: Some(at) });
        p.body.fire = true;
        held_step(&mut p, 1.0 / 60.0);
        assert_eq!((p.ai_target, p.aim, p.fire), (Some(at), true, true));
        p.body = Default::default();
        held_step(&mut p, 1.0 / 60.0);
        assert_eq!((p.ai_target, p.aim, p.fire), (None, false, false));
    }
}
