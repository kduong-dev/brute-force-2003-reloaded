//! The first-person view (#268, #465, **demo-own**: Brute Force is third-person and has no first-person
//! camera, the follow camera of play_camera.rs stays the default and the faithful view). The product
//! owner's option, toggled in play with P: the camera sits at the controlled character's eyes and
//! turns with the aim the demo already has, and the character's whole body is drawn on its own clips,
//! the head and the neck left out of its meshes (`headless`: each skinned mesh cut where the skin's weight
//! on the head's bones reaches half, the cut closed with caps), so looking far down shows the feet below the
//! arms (viewer/docs/play/first-person.md). **The arms and the gun are the clips' own** (#482): the carry clips while
//! the character moves, the ready clips while it aims, fires, steps sideways or crouches, and every upper-body clip
//! (a reload, a switch, a throw, an item's use) as the third person plays it, with the lowering and the raising between
//! them (`Raise::lift`). The clips hold the gun at the hip, 0.4-0.6 m under the eyes and out of the picture, so both
//! arms and the gun are moved up into it **as one piece** (`raise`, in play.rs `step_player` after the clips, the
//! overlays and the aim and before the joints are written): one move of both shoulders, so the hands keep their
//! pose on the gun and the clips' motion reads as it is: ahead short of the shoulders showing, carried turned forward
//! about the shoulders, and up, sized in the clips playing (`Shift`, `offset_of`), carried and ready blended by the lift.
//! The off hand is put on a heavy gun's side handle where the clip has it near there (`off_hand_attach`, `on_handle`).
//! (#468's hand-placed holds and the arms' reach to them are gone, #482; #268's gun alone in front of the camera, #465.)
//!
//! **The eyes** (`FirstPerson::begin`): the head's `los` hardpoint as the character's step posed it, its
//! bob smoothed, its turn not taken, carried over the root by the heading the body turns to, on the root where
//! the collision has left it and kept off the walls (`raise`, `place_eyes`, `Raise::eye`). The follow camera's rig carries the camera
//! there with its boom run in to nothing (play_camera.rs `Eye`), so the view eases in and out by the
//! game's own ease, and the crosshair, the aim, the shots, the throws and the lock box see the camera
//! where the eyes are and change nothing of their own.
//!
//! **The rules** (the product owner's: "pick and document", #268):
//!  - P turns the view on and off. It acts in play, never in the map editor's edit mode (P is the
//!    scenery tool's there; on the test map the scenery menu opens on `\` in play, play_editor.rs
//!    `open_tools`), and not under a menu or a stopped clock.
//!  - The view is the demo's, not a character's: it stays through a squad hand-over (the new character is
//!    seen from its eyes, heading its own way) and a level switch.
//!  - **Suspended**, the game's own cameras showing, while a cutscene's camera is the view, the test
//!    tools' free camera is on, the character is dead (the death camera, or the follow camera on the
//!    body) or knocked down, or it isn't in the world. It resumes by itself after them, the camera
//!    easing back in.
//!  - The scope is the scope: scoping in takes the follow camera's scope view as it does (the body and
//!    the guns out of the picture, the field of view narrowed) and scoping out returns to the eyes.
//!  - The low-health blur (play_dof.rs) focuses on the crosshair's point in the view: its game focus,
//!    the hips' depth, is nothing from the eyes.
//!
//! **Not drawn into the body**: the camera is at the eyes, so the near plane is pulled in (`NEAR`) and the
//! body's fade by its cover of the screen, which flips between 1 and 0.5 with the pitch from inside it, is
//! held off. The body is out of the picture while the camera passes through it, from `BODY_OUT` m of the
//! eyes on the way in and out, and drawn again once the camera is at the eyes and the step has posed the arms, the
//! head cut out of the meshes. It casts its own shadow, without the head.
//!
//! **The shots** leave the muzzle of the gun in the hand as it is drawn, toward what the crosshair is on, as always,
//! so the tracer starts where the flash is; they leave the eye instead, at most 0.3 m along the crosshair's
//! ray as in the scope, when what the crosshair is on (a wall, the ground at the feet, a locked character) or
//! another character's body is nearer than the muzzle, which is 0.6-1.2 m ahead of the eye (`shot_origin`,
//! `body_ahead`, `Player::view_near`).
//!
//! **The pitch** may look down to 85 degrees in the view (play_camera.rs `pitch_limits`), not in the scope, and a
//! pitch the view leaves under the game's 60 is eased back up to it (`ease_pitch`). **The gait** keeps the body to
//! the aim as it moves (play.rs `step_player`, `fp_moves`).
//!
//! Test hooks: `BF_FIRST_PERSON=1` (or `body`) starts in the view; `BF_TEST_FIRST_PERSON=<s>[,<s>...]` presses
//! P at those times of the controlled character's clock; `BF_FIRST_PERSON_EYE_TIME` sets the eyes' smoothing;
//! `BF_FIRST_PERSON_SHIFT` the arms' move into the picture (`0` none: the clips' arms where they are, out of the
//! picture; or `<carried>,<ready>[,<behind>[,<ahead>[,<reach>[,<turn>[,<low>]]]]]`, `Shift`), `BF_FIRST_PERSON_READY=1` keeps the gun raised all
//! the time (the default carries it until the aim or a shot), `BF_FIRST_PERSON_HANDLE` how far in along a heavy gun's
//! side handle the off hand grips; `BF_FIRST_PERSON_HEADLESS=1` cuts the head out of the controlled character's
//! body in the third person too and `BF_FIRST_PERSON_OUT=<right>,<up>,<back>` moves the camera off the eyes (to
//! look at the cut and the arms from outside); `BF_FIRST_PERSON_LOG=1` prints each change of state, the
//! cut's triangles and twice a second the eyes, the gun's lift, the view's turn, the arms' move, the muzzle's place in
//! the picture and the arms (`BF_FIRST_PERSON_LOG=<s>`, a time under 0.5, logs them that often).

use std::collections::HashMap;

use bevy::render::mesh::{skinning::SkinnedMesh, Indices, VertexAttributeValues};
use bf_viewer::bf::hash::h;

use super::*;

/// P turns the view on and off in play. **Moves to the action layer with #456** (the input epic
/// #455: an action's binding, with the pad's): bound to the key directly for now, as the demo's
/// other keys are. In a test session P is also the scenery tool's registry key (play_editor.rs
/// `TOOLS`); there it opens in edit mode only, and in play on `\` (`editor::SCENERY_PLAY_KEY`).
pub const KEY: KeyCode = KeyCode::KeyP;

/// The near plane while the camera is at the eyes (m): the follow camera's is 0.1 (the levels'
/// clip-plane-near, play_camera.rs `NEAR`); the arms and the gun's stock come closer than that to
/// the eyes. The projection is reverse-z with no far plane, so a closer one costs no precision. The demo's
/// choice.
const NEAR: f32 = 0.03;

/// The eyes of a body with no head to take them from (no `los` hardpoint and no `Bip01 Head`; none of the
/// squad's): the game's head pivot (char+0x48c, the follow camera's own, `camera::pivot_with`: over the
/// character's root, its feet + the head bone's height measured at spawn) lifted this much (m). The pivot is
/// the head bone's origin, the base of the skull; the head's `los` hardpoint, h_0b51deb8, is 0.07 m over the
/// origin for Tex, 0.09 for Flint, 0.07 for Hawk (todo/268 leads 1.3). The demo's choice: the leads' number,
/// rounded.
const EYE_UP: f32 = 0.07;
/// How far short of a wall the eyes are kept (m): a ray from the root's column at the eyes' height toward
/// the eyes, and their distance from the column held to what it leaves less this (the pre-#126 scope eye's
/// guard, `camera_pose`'s EYE_CLEARANCE 0.25). The body's collision radius is 0.4 m, but the `los` eye
/// reaches 0.76 m ahead of it (Brutus's head) and more at a run (`raise`).
const EYE_CLEARANCE: f32 = 0.25;

/// How far along the crosshair's ray from the eye a shot leaves when something is nearer on it than the
/// gun's muzzle (m): as the scope's (`cam + ray * 0.3`, play.rs `step_player`).
const EYE_SHOT: f32 = 0.3;

/// The gun's clearance from a wall: how far its muzzle is ahead of the eyes along the camera's forward ray and
/// this much more (m) must fit in the room the ray leaves, else the arms and the gun are drawn back along it by the
/// difference, at most RETRACT_MAX (m), so the gun doesn't poke through (a wall nearer than the muzzle still is: the
/// shot then leaves the eye, `shot_origin`). It closes by RETRACT_TIME s; the arms and the gun go back together, on
/// top of their shift into the picture (`raise`). The demo's choice (#465's, kept for the clips' gun, #482).
const WALL_MARGIN: f32 = 0.06;
const RETRACT_MAX: f32 = 0.34;
const RETRACT_TIME: f32 = 0.05;
/// How far the wall test looks (m).
const WALL_LOOK: f32 = 3.0;

/// The view takes the body out of the picture while the camera is within this distance (m) of the
/// eyes on its way in and on its way out, before it is at them (the follow camera's own rule hides it
/// only 0.25 m from its pivot, and the camera would show the head's and the chest's insides for a frame
/// or two). The demo's choice.
const BODY_OUT: f32 = 1.0;
/// The view draws the body again once the camera is no farther than this behind the eyes along its boom (m,
/// `camera::boom_now`), or past them: the game's ease (FUN_00070090) comes in from 3-4 m in three frames at 15
/// fps and overshoots the eyes by a few centimetres on the last (the boom's distance under 0: 0.045-0.063 m from
/// Tex's 3.9-4.1, 0.055 from Brutus's 3.5, which taken as a distance put the arms out of the picture for the frame
/// after their first, #465's round 4). The demo's choice.
const ARRIVED: f32 = 0.05;

/// How far ahead of the eye another character's body is looked for when the shots' start is chosen (m): past any
/// muzzle's distance (0.6-1.2 m). The demo's choice.
const BODY_LOOK: f32 = 3.0;
/// How far toward what is nearer than the muzzle (a wall, another character's body) a shot that leaves the eye starts:
/// this share of the way to it, at most `EYE_SHOT`, so the start is on the eye's side with room to spare and not in
/// it (a wall at 0.2 m gets a start 0.1 m ahead of the eye). The demo's choice.
const ORIGIN_SHARE: f32 = 0.5;

/// How fast the view's turn of the body (`Raise::turn`) follows its goal, the gun's yaw in the ready pose (`ready_yaw`; 1/s,
/// a first-order low-pass): play.rs's own for the gun's yaw in the pose (`Player::muzzle_off`, 1 - exp(-8 dt)), so the body
/// turns as #465's view, whose gun was always raised, turned it. The eyes are carried by the turn (`eye_heading`).
const TURN_FOLLOW: f32 = 8.0;

/// The body view's eyes: the head's `los` point, in the model's space (the root node's frame, so the root's
/// own move, a jump's height and the body's turn are followed at once), through two first-order low-passes of
/// this time constant each (s): the head bone bobs 10-15 cm at a run and 42 cm at Brutus's dash (todo/268 leads
/// 4.2), which they bring to a few centimetres, a kneel's 0.4-0.5 m drop following in about a quarter of a
/// second. The demo's choice (BF_FIRST_PERSON_EYE_TIME sets it; 0 takes the head's place unsmoothed).
const BODY_EYE_TIME: f32 = 0.08;
/// How fast the arms' move into the picture, and the off hand's hold on a heavy gun's handle, come in and go out (the time
/// constant, s): a change of the clips' move (on top of their crossfade), a weapon pickup's whole-body clip, Kingman's
/// hand on its way to his hip holster, or the off hand coming onto the handle, blend over about three of these. The
/// demo's choice.
const IK_TIME: f32 = 0.08;
/// The most the raised arms and gun are turned about the eyes to the view's pitch (rad, `raise`): the third person's own
/// most for its spine's turn to the crosshair's pitch (play.rs `step_player`'s aim, `dpitch` clamped to 0.8).
const AIM_PITCH: f32 = 0.8;
/// The off hand is put on a heavy gun's side handle (`on_handle`) while its support point is within OFF_NEAR of the
/// handle's grip in the clips' pose (m), and not at all from OFF_FAR: the stances' clips leave Tex's support hand
/// 0.15-0.18 m short of the Minigun's handle and Brutus's on it, a reload's hand at the magazine, a throw's and a
/// hand swinging free far from it (BF_FIRST_PERSON_LOG's `handle`, the four characters on the test map). The demo's
/// choice (#465's, for the grip by the handle alone since #482).
const OFF_NEAR: f32 = 0.2;
/// How far the off hand's support point is from the handle's grip (m) when it isn't put on it at all, with OFF_NEAR above.
const OFF_FAR: f32 = 0.32;

/// The arms' move into the picture (`offset_of`, **the demo's choice**, #482, the product owner's "clip motion, shifted
/// up"): the clips hold the gun at the hip, its trigger hand's wrist 0.43-0.67 m under the eyes carried and 0.19-0.61
/// ready (Hawk's pistol, held up in front, 0.19), and level with the eyes' plane or behind it (Tex's 0.02-0.14 m behind
/// carried, Brutus's 0.3, the four characters' idles, walks, runs and dashes on the test map, BF_FIRST_PERSON_LOG with
/// BF_FIRST_PERSON_SHIFT=0 and BF_CAMERA_PITCH=0), so nothing of it is in the picture from the eyes (#468's lead's sheet).
/// Both shoulders are moved, so the arms, the hands and the gun move as one piece and the clips' motion is the clips':
///  - ahead as far as keeps both shoulders `behind` m behind the eyes' plane, at most `ahead` (m; never back): a shoulder
///    moved further shows at the picture's edge, floating off the body (its skin stretched from the chest; Tex's left
///    upper arm filled the picture's top left corner 0.1 m past it);
///  - carried, then turned forward and up about the shoulders (a pitch of both arms, as one, about the line across them)
///    until the gun hand's wrist is `reach` m ahead of the eyes' plane, at most `turn` (rad) and never past the barrel
///    pointing `low` (rad) under level (`stance_turn`): the carried hands hang under the shoulders, and only that brings
///    them out in front of the body without the shoulders. The ready gun points along the aim and stays so (no turn);
///  - up until the gun hand's wrist is `under` m under the eyes (by state: carried, ready; never down).
///
/// The turn is the stance's, sized in its carried idle; the rest is each clip's, sized in its own places (`Places`), so the
/// move is constant within a state and the clips' sway, lowering and raising read unchanged; the lift blends the carried
/// and the ready. The values are guesses tuned by eye on the four characters (BF_FIRST_PERSON_SHIFT=<carried>,<ready>
/// [,<behind>[,<ahead>[,<reach>[,<turn>[,<low>]]]]], the angles in degrees, sets them, `0` takes the move off).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shift {
    under: [f32; 2],
    behind: f32,
    ahead: f32,
    reach: f32,
    turn: f32,
    low: f32,
}

/// The move's sizes (`Shift`): the demo's choice, by eye on the four characters' idles, walks, runs, dashes, aims, shots,
/// reloads, switches and throws on the test map (the sheets of #482): with a smaller turn (25 degrees) and reach (0.25 m)
/// Brutus's carried walk and Hawk's carried idle left the picture; `ahead` lets Brutus's arms, whose shoulders are 0.36-0.65
/// m behind his eyes, come out in front of his chest (the others' are held by `behind`); the raised gun 0.2 m under the
/// eyes shows Brutus's and Flint's guns and Flint's arm, which 0.25 left at the picture's bottom edge; carried 0.25 m
/// under them and lowered by at least 3 degrees, Flint's rifle (its barrel 6.5 degrees under level in her carry, so hardly
/// turned) is in the picture walking, running and dashing, which 0.3 m and 6 degrees left a sliver of at its bottom edge.
const SHIFT: Shift = Shift { under: [0.25, 0.20], behind: 0.05, ahead: 0.5, reach: 0.3, turn: 0.6, low: 0.05 };

/// `SHIFT`, or BF_FIRST_PERSON_SHIFT's: `0` none (the clips' arms where they are), else `<carried>,<ready>[,<behind>
/// [,<ahead>[,<reach>[,<turn>[,<low>]]]]]` (m; the angles in degrees), what it leaves out `SHIFT`'s.
fn shift_from_env() -> Option<Shift> {
    let Ok(v) = std::env::var("BF_FIRST_PERSON_SHIFT") else { return Some(SHIFT) };
    if v.trim() == "0" {
        return None;
    }
    let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    let at = |i: usize, or: f32| n.get(i).copied().unwrap_or(or);
    Some(Shift {
        under: [at(0, SHIFT.under[0]), at(1, SHIFT.under[1])], behind: at(2, SHIFT.behind), ahead: at(3, SHIFT.ahead), reach: at(4, SHIFT.reach),
        turn: n.get(5).map_or(SHIFT.turn, |d| d.to_radians()), low: n.get(6).map_or(SHIFT.low, |d| d.to_radians()),
    })
}

/// One state's move of the arms into the picture (`offset_of`), in the model's space: turned forward by `turn` (rad, about
/// the model's x axis through the shoulders' middle: + pitches the hands ahead and up), then moved by `by`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Offset {
    turn: f32,
    by: Vec3,
}

impl Offset {
    /// This much of the move (0-1): the turn and the shift scaled alike.
    fn part(self, k: f32) -> Offset {
        Offset { turn: self.turn * k, by: self.by * k }
    }

    /// The move between two (`t` 0-1, linearly).
    fn lerp(self, to: Offset, t: f32) -> Offset {
        Offset { turn: self.turn + (to.turn - self.turn) * t, by: self.by.lerp(to.by, t) }
    }

    /// The move as a matrix in the model's space, about the shoulders' middle `pivot`.
    fn matrix(self, pivot: Vec3) -> Mat4 {
        Mat4::from_translation(pivot + self.by) * Mat4::from_rotation_x(self.turn) * Mat4::from_translation(-pivot)
    }
}

/// How far ahead of the head's `los` the body view's eyes go along the aim's heading as the aim looks down (m, by the
/// square of the sine of the pitch below level: under 1 cm at the default -0.2 rad, 0.15 m at 60 degrees, 0.20 m at the
/// body view's 85, `camera::BODY_PITCH_DOWN`). From the `los` itself, 0.1-0.2 m ahead of the hips, the chest is right under the
/// eyes and hides the legs (Hawk's collar and Tex's vest filled the lower half of the picture at 80 degrees); from further
/// ahead the feet are seen below the arms as a person looking down at them sees them, the head bent forward (from
/// about 80 degrees down, -1.4 rad; the torso stays behind the arms and the gun, and Brutus's legs under the picture's
/// edge: #465's tester, kept as it is by the product owner). The demo's choice.
const LOOK_DOWN_AHEAD: f32 = 0.2;

/// The log's interval (s of the controlled character's clock); BF_FIRST_PERSON_LOG=<s> with a time under it logs the body
/// view's arms that often instead (`log_every`).
const LOG_EVERY: f32 = 0.5;

/// The body view's log interval: BF_FIRST_PERSON_LOG's value when it is a time under `LOG_EVERY` (s), else LOG_EVERY.
fn log_every() -> f32 {
    std::env::var("BF_FIRST_PERSON_LOG").ok().and_then(|v| v.parse::<f32>().ok()).filter(|&t| t > 0.0 && t < LOG_EVERY).unwrap_or(LOG_EVERY)
}

/// The head's line-of-sight hardpoint, `los` (h_0b51deb8, recovered by hashing: todo/268 leads 1.3): a
/// point and a frame on every head part, in the head bone's frame, which the AI's field-of-view test
/// takes its look from (0x3d300). The squad's four have one.
const LOS: u32 = 0x0B51_DEB8;

/// The first-person view's state: whether it is asked for (the key, the hooks) and seen this frame, and the
/// body's head cut. The view's own state on the character is the character's (`Player::fp_body`, `Raise`): its
/// step poses it.
#[derive(Resource)]
pub struct FirstPerson {
    /// the view is asked for (P, BF_FIRST_PERSON)
    on: bool,
    /// this frame: the controlled character is seen from its eyes (`begin`)
    seen: bool,
    /// the view was turned off and the camera hasn't yet come out of the body (BODY_OUT)
    leaving: bool,
    /// whether the view keeps the character in its aimed stance all the time (`Player::fp_ready`; BF_FIRST_PERSON_READY=1
    /// turns that on: #468 left it off by default, the character carries its gun until it aims or fires)
    ready: bool,
    /// the hook's presses done (BF_TEST_FIRST_PERSON)
    presses: usize,
    /// the mesh cut (the head out of the body)
    headless: headless::Filter,
    /// test hook: BF_FIRST_PERSON_OUT=<right>,<up>,<back> - the camera that far from the eyes in its own frame (m),
    /// the arms still posed for the eyes: to look at the arms, the gun and the head's cut from outside
    out: Vec3,
}

/// BF_FIRST_PERSON_OUT's offset of the camera from the eyes (`FirstPerson::out`): none without it.
fn out_from_env() -> Vec3 {
    let v: Vec<f32> = std::env::var("BF_FIRST_PERSON_OUT").unwrap_or_default().split(',').filter_map(|x| x.trim().parse().ok()).collect();
    match v[..] {
        [x, y, z] => Vec3::new(x, y, z),
        _ => Vec3::ZERO,
    }
}

impl Default for FirstPerson {
    /// Off; `BF_FIRST_PERSON=1` (or `body`) turns it on.
    fn default() -> Self {
        let start = std::env::var("BF_FIRST_PERSON").ok().map(|v| v.trim().to_ascii_lowercase());
        FirstPerson {
            on: matches!(start.as_deref(), Some("1" | "body")), seen: false, leaving: false,
            ready: std::env::var("BF_FIRST_PERSON_READY").map_or(false, |v| v.trim() == "1"),
            presses: 0, headless: headless::Filter::default(), out: out_from_env(),
        }
    }
}

/// The plugin: the key, before the follow camera places the eyes; the head's cut and the view's state for the
/// character's next step, after the guns have been placed (`update_weapons`) and before the shots' effects
/// (`shot_fx`) are spawned on them (`headless::apply`); and the hook's count started again with each map
/// (`start_map`). The arms and the eyes are posed in the character's own step (play.rs `step_player`, `raise`).
pub fn plugin(app: &mut App) {
    let playing = in_state(AppState::Playing);
    app.init_resource::<FirstPerson>()
        .add_systems(OnEnter(AppState::Playing), start_map)
        .add_systems(Update, toggle.after(read_input).before(follow_camera).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))))
        .add_systems(Update, headless::apply.after(update_weapons).before(move_tracers).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))));
}

/// A map starts (a level, a switch, a restart: `OnEnter(AppState::Playing)`): the characters' clocks start again
/// from 0, so the hook's times (`BF_TEST_FIRST_PERSON`) count again.
fn start_map(mut fp: ResMut<FirstPerson>) {
    fp.presses = 0;
}

/// The times a hook names (`<s>,<s>...`), in order.
fn times(var: &str) -> Vec<f32> {
    std::env::var(var).ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default()
}

/// The key and the hook: P turns the view on and off. Not under a menu or a stopped clock (`paused`): the keys
/// of a menu are the menu's. Not in the map editor's edit mode (this system doesn't run there: P is the scenery
/// tool's).
fn toggle(keys: Res<ButtonInput<KeyCode>>, mut fp: ResMut<FirstPerson>, player: Res<Player>) {
    // (the hook: each time once, in the controlled character's clock, as BF_TEST_JUMP's. Not while paused: a
    // press that falls due then is made when the clock runs)
    if paused() {
        return;
    }
    let now = player.sim_time;
    let due = times("BF_TEST_FIRST_PERSON").iter().skip(fp.presses).take_while(|&&s| now >= s).count();
    fp.presses += due;
    let flips = due + keys.just_pressed(KEY) as usize;
    if flips % 2 == 1 {
        fp.on = !fp.on;
    }
    if flips > 0 && std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
        println!("t={:.2} first person: {}", now, if fp.on { "on" } else { "off" });
    }
}

/// Why the view can't be the character's eyes this frame, if it can't: the controlled character is
/// dead (the death camera, or the follow camera on the body), knocked down, not in the world or has no
/// body, a cutscene's camera or the test tools' free camera is the view (`blocked`).
fn suspended(p: &Player, blocked: bool) -> Option<&'static str> {
    if blocked {
        Some("another camera is the view")
    } else if p.stand_in || p.loaded.is_none() || p.absent {
        Some("no body in the world")
    } else if p.dead {
        Some("dead")
    } else if p.knock.is_some() {
        Some("knocked down")
    } else {
        None
    }
}

/// Whether the camera is within `BODY_OUT` of the eyes, or scoped: where the view takes the body out of the
/// picture on the camera's way in and out (`camera::hides_body_within`).
fn near_eyes(p: &Player) -> bool {
    camera::hides_body_within(p, BODY_OUT)
}

/// Whether the character's step raised the view's arms and placed its eyes this frame (`raise`, `Raise::at`): until
/// it has, the body isn't drawn (the view's first frame, a hand-over's before its step).
fn raised(p: &Player) -> bool {
    p.fp_body.as_ref().is_some_and(|r| r.at.is_some())
}

impl FirstPerson {
    /// The eyes this frame, if the controlled character is seen from them (before the follow camera places the
    /// camera): the view is on, nothing suspends it (`suspended`; `blocked`: another camera is the view) and the
    /// character has been posed. Sets `seen`. The eyes are the ones the character's step smoothed (`Raise::eye`, once it
    /// has placed them: `Raise::at`), placed on the root where the collision has left it (`place_eyes`: the step's root
    /// may be in a wall the collision then pushed it out of); the raw `los` point, placed the same way, the frames the
    /// step hasn't (the view's first, before its state is made); the pivot's for a head without one (`EYE_UP`).
    pub fn begin(&mut self, p: &Player, game: &Game, blocked: bool) -> Option<camera::Eye> {
        // (turned off: the body stays out of the picture until the camera is out of it)
        self.leaving = !self.on && (self.leaving || self.seen) && near_eyes(p);
        self.seen = false;
        let l = p.loaded.as_ref()?;
        if !self.on || suspended(p, blocked).is_some() || p.last_world.is_empty() {
            return None;
        }
        let root = p.position + Vec3::Y * (p.height + p.lift_now);
        let at = match p.fp_body.as_ref().filter(|r| r.at.is_some()) {
            Some(r) => r.eye.map_or_else(|| headless_eyes(p), |stages| place_eyes(p, l, root, root, stages[1], turn_yaw(p))),
            None => los_now(p, l).map_or_else(|| headless_eyes(p), |eye| place_eyes(p, l, root, root, eye, first_turn(p, l, game))),
        };
        self.seen = true;
        Some(camera::Eye { at: at + camera::aim_turn(p) * self.out })
    }

    /// Whether the view is asked for (P, the hook): a hand-over's cut then goes to the new character's eyes,
    /// facing its own heading (play.rs `squad_control`).
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Whether the controlled character is seen from its eyes this frame (the camera is at them).
    pub fn is_seen(&self) -> bool {
        self.seen
    }

    /// Whether the follow camera leaves the controlled character's body undrawn: its own rule
    /// (`camera::hides_body`: in the scope, or the camera at its near plane), widened to `BODY_OUT` in the view and
    /// while leaving it. The view draws it again once the camera has come in to the eyes (`ARRIVED`) and the step has
    /// raised its arms (`raised`), its head cut out of the meshes (`headless`), but for the scope.
    pub fn hides_body(&self, p: &Player) -> bool {
        if self.seen {
            p.zoom > 1.0 || (near_eyes(p) && (camera::boom_now(p) > ARRIVED || !raised(p)))
        } else if self.leaving {
            near_eyes(p)
        } else {
            camera::hides_body(p)
        }
    }

    /// The near plane the camera has this frame: `NEAR` at the eyes, else the follow camera's.
    pub fn near(&self) -> f32 {
        if self.seen { NEAR } else { PerspectiveProjection::default().near }
    }
}

/// The eyes of a body with no head to take them from (`Skeleton::of` finds none): the game's head pivot lifted
/// `EYE_UP`.
fn headless_eyes(p: &Player) -> Vec3 {
    camera::pivot_with(p, 1.0) + Vec3::Y * EYE_UP
}

/// The heading the eyes are carried over the root by (`raise`): the one the body turns to as the view keeps it (play.rs
/// `step_player`: standing and stepping sideways the aim's less `turn`, the view's turn of the body, `turn_yaw`; running
/// forward or back within 30 degrees of it), not the one it has. The camera turns with the aim at once and the body after
/// it at TURN_RATE (9 rad/s), and the head's `los`, 0.1-0.8 m ahead of the root, swung round the hips with the body's turn
/// under a camera that had already turned: Brutus's eyes slid a metre in three frames after a quarter turn of the mouse,
/// Tex's 0.3 m (#465 review). Carried so, they turn with the view and stay as the body catches up; they are off the head by
/// as much as the body is off that heading (a run's diagonal, the turn's catch-up), where the head is cut out of the
/// picture. Unarmed (no guns at all, as the step's `armed`), the aim's own.
fn eye_heading(p: &Player, l: &Loaded, turn: f32) -> f32 {
    p.cam_yaw - if l.weapons.is_empty() { 0.0 } else { turn }
}

/// The yaw in the stance's pose the body is turned by against the aim (play.rs `step_player`'s `off`: standing, the body
/// to the aim less it; stepping sideways, the root to it, the side clips' upper body turned back to the aim). Outside the
/// view the gun's (`Player::muzzle_off`, so the gun is on the crosshair). In the view its own (`Raise::turn`, `follow_turn`):
/// the gun's yaw in the ready pose of what the clips play (`ready_yaw`), raised or carried, so the body stands and steps as
/// with the gun raised (#465's view, which raised it always) and the gun going up or down turns nothing. The carried
/// gun's own yaw is no yaw to turn the body to: the carry clips hold it across the body (Brutus's Minigun 0.6-1.2 rad off,
/// `BF_HEADING_LOG`), which turned the shoulders away from the camera and the lowered gun into the picture's lower left
/// corner (#468). Nor is none: the side steps' clips (f_side_run, b_side_run) run along the root with the upper body
/// turned toward the view, and with the body square to the aim a carried strafe ran forward (Brutus 17 m ahead with left
/// held, #468's tester's strafe). Nor is the chest's: with the gun's yaw raised and the chest's carried, every raise and
/// lowering turned Brutus's body by 0.2 rad, his eyes, 0.77 m ahead of his root, sliding 0.15-0.25 m sideways, and his
/// carried side run's chest is square to his root (its head is turned to the view), so he still ran forward (the view
/// steps sideways in the ready pose now, play.rs `fp_side`).
pub fn turn_yaw(p: &Player) -> f32 {
    p.fp_body.as_ref().and_then(|r| r.turn).unwrap_or(p.muzzle_off)
}

/// How far the view's gun is to be raised (`Raise::lift`'s goal): 1 in the ready pose (`Player::ready_pose`: the aim, a
/// shot's 0.7 s hold, a skill holding the gun up, and in the view a side step or a side run, play.rs `fp_side`), in a special set (play.rs `special`, `Skill::special_motions`: Flint's
/// targeting, Tex's berserk; their clips are carried and aimed alike, the set's own ready script, so the step never takes
/// the ready pose in them, and Flint's rifle stayed lowered through her targeting, #468's review), with the berserk's two
/// guns, and kneeling and knelt (`Action::Crouching`, `Action::Crouched`: the crouch's clips are the ready pose's, the
/// demo's crouch idle the motion script's ready script `rp_crouch_idle` (play.rs `slot`; ms_tex.xml's, ms_brutus.xml's
/// crouch idle motion) and its walks and side steps carried and aimed alike (their ready scripts their own), which hold the
/// gun up at the chest in both hands: carried in the view, Tex's pistol hung under an open palm and his rifle's butt came
/// at the camera, #468's tester); 0 otherwise, the gun carried, and coming down as the character gets up (crouch2stand).
/// It blends the arms' move from the carried one to the ready one (`offset_of`) as the clips blend from the carry set to
/// the ready set, over the same times (#482).
fn lift_goal(p: &Player, l: &Loaded) -> f32 {
    let knelt = matches!(p.action, Action::Crouching | Action::Crouched);
    if p.ready_pose || p.second.is_some() || (p.skill.special_motions && l.clips.special.is_some()) || knelt { 1.0 } else { 0.0 }
}

/// The ready set's counterpart of clip `clip` in the stance `set` (`ready_yaw`): a carry clip's (the idle's, the walk's,
/// the run's, the back walk's and run's, a running side step's; the dash's the ready run, the ready sets having no dash),
/// any other clip itself (a ready clip, the side walks, which are the ready set's carried or not, the crouch's, a special
/// set's, a one-shot).
fn ready_of(set: &SlotClips, clip: usize) -> usize {
    let (c, r) = (&set.carry, &set.rp);
    let pairs = [(c.idle, r.idle), (c.walk, r.walk), (c.run, r.run), (c.sprint, r.sprint.or(r.run)), (c.walk_back, r.walk_back), (c.run_back, r.run_back)];
    pairs.into_iter().chain(set.side_run.into_iter().zip(set.rp_side_run))
        .find_map(|(from, to)| (from == Some(clip)).then_some(to).flatten())
        .unwrap_or(clip)
}

/// Whether clip `clip` is one of the stance's poses (`ready_yaw`): the stance set's locomotion, carried or ready (the
/// idles, the walks, the runs, the dash, the back walks and runs, the side walks and runs), the crouch's loops (its idle,
/// its walks, its side steps) and a special set's (`special`). Not a jump's clips, the crouch's way down and up
/// (stand2crouch, crouch2stand), a dodge, a dive or a slide: they swing the gun across the body, no pose to stand the body
/// by. Followed, kneeling and getting up turned the view's body 0.7-1.05 rad off the crouch idle's 0.02-0.08 (Tex 0.71
/// and 0.86 rad, Brutus 0.98 and 1.05, `BF_FIRST_PERSON_LOG`'s turn), its shoulders swung away under the eyes and the gun
/// was drawn 0.6-0.76 m in toward them and out of the picture at its left (#468's tester's crouch).
fn is_pose(set: &SlotClips, special: Option<&SpecialClips>, clip: usize) -> bool {
    let loco = |lo: &Locomotion| [lo.idle, lo.walk, lo.run, lo.sprint, lo.walk_back, lo.run_back];
    loco(&set.carry).into_iter().chain(loco(&set.rp))
        .chain([set.crouch_idle, set.cr_walk, set.cr_back_walk])
        .chain(set.rp_side).chain(set.cr_side).chain(set.side_run).chain(set.rp_side_run)
        .chain(special.into_iter().flat_map(|s| loco(&s.loco).into_iter().chain(s.side)))
        .any(|c| c == Some(clip))
}

/// The gun's yaw in the ready pose of what the character's clips play, as play.rs reads `Player::muzzle_off` (the barrel's,
/// 0 ahead along -z, positive to the left, in the model's space): each of the locomotion's layers (`Player::layers`) that
/// is one of the stance's poses (`is_pose`) its ready counterpart (`ready_of`) posed at the same share of its loop,
/// Kingman's arms swapped for his left-side gun as the step swaps them (play_mirror_arm.rs `MirrorArm::swap`), the yaws'
/// mean by the layers' weights. With none of them playing (a jump, kneeling, getting up, a dodge), the view's turn as this
/// body has it, kept; for a body without one yet (the view put up, or a hand-over made, in one of them), the stance's
/// ready idle at its start (`stand_in`), not the one-shot's: Brutus's view put up as he knelt took the kneel's gun yaw and
/// slid his eyes 0.48 m as the crouch idle came in (#468's review). The view's turn of the body (`turn_yaw`). None without
/// a gun in hand or a clip.
fn ready_yaw(p: &Player, l: &Loaded, game: &Game) -> Option<f32> {
    let w = l.weapons.get(p.weapon)?;
    let (bone, r, _) = w.in_hand?;
    let set = l.clips.slots.get(stance_of(l, p.weapon))?;
    let mirror = l.mirror_arm.as_ref().filter(|_| l.reach.is_some() && p.hand > 0.0);
    // (the clips to pose, their times and weights: the poses' ready counterparts at the same share of their loops)
    let mut posed: Vec<(usize, f32, f32)> = p.layers.iter()
        .filter(|x| x.weight > 0.0 && is_pose(set, l.clips.special.as_ref(), x.clip))
        .filter_map(|x| {
            let clip = ready_of(set, x.clip);
            let (from, to) = (l.model.anims.get(x.clip)?, l.model.anims.get(clip)?);
            Some((clip, x.time / from.duration.max(1e-3) * to.duration, x.weight))
        })
        .collect();
    if posed.is_empty() {
        if let Some(kept) = p.fp_body.as_ref().filter(|b| b.root == Some(l.root)).and_then(|b| b.turn) {
            return Some(kept);
        }
        posed.push((stand_in(p, l, set)?, 0.0, 1.0));
    }
    let (mut sin, mut cos) = (0.0f32, 0.0f32);
    for (clip, time, weight) in posed {
        let mut pose = l.model.pose(game, clip, time, None, 0.0);
        if let Some(arms) = mirror {
            let normal = arms.torso(&l.model, &pose);
            arms.swap(&l.model, &mut pose, normal, reach::ease(p.hand));
        }
        let d = l.model.world(&pose)[bone].transform_vector3(r * w.fire_dir);
        let yaw = (-d.x).atan2(-d.z);
        (sin, cos) = (sin + yaw.sin() * weight, cos + yaw.cos() * weight);
    }
    (sin.abs() + cos.abs() > 1e-6).then(|| sin.atan2(cos))
}

/// The pose a body without a view's turn stands by while none of the stance's poses plays (`ready_yaw`): the special set's
/// idle while one is in play (play.rs `special`: Flint's targeting, Tex's berserk), the crouch idle kneeling or knelt
/// (`Action::Crouching`, `Action::Crouched`), the stance's ready idle otherwise (getting up, a jump, a dodge, a dive), the
/// carry idle for a stance without one. None for a stance without an idle.
fn stand_in(p: &Player, l: &Loaded, set: &SlotClips) -> Option<usize> {
    let special = l.clips.special.as_ref().filter(|_| p.skill.special_motions).and_then(|s| s.loco.idle);
    let knelt = set.crouch_idle.filter(|_| matches!(p.action, Action::Crouching | Action::Crouched));
    special.or(knelt).or(set.rp.idle).or(set.carry.idle)
}

/// play.rs `step_player`, where it follows the gun's yaw in the stance's pose (`Player::muzzle_off`, `gun` this frame's
/// unfiltered): the view's own turn of the body (`Raise::turn`, `turn_yaw`) toward the ready pose's gun yaw (`ready_yaw`,
/// `gun` without one), at `TURN_FOLLOW`; at once for a new body. Nothing outside the view.
pub fn follow_turn(p: &mut Player, l: &Loaded, game: &Game, gun: f32, dt: f32) {
    if p.fp_body.is_none() {
        return;
    }
    let goal = ready_yaw(p, l, game).unwrap_or(gun);
    let Some(r) = p.fp_body.as_mut() else { return };
    let new = r.root != Some(l.root);
    r.turn = Some(match r.turn.filter(|_| !new) {
        Some(was) => wrap_angle(was + wrap_angle(goal - was) * (1.0 - (-TURN_FOLLOW * dt).exp())),
        None => goal,
    });
}

/// The view's turn before its state has one (`FirstPerson::begin` the frame before the character's step has run in the
/// view): as `follow_turn` will start it (`ready_yaw`, the gun's own yaw without one). The gun's yaw in the third person's
/// carried pose put Brutus's eyes 0.3 m off where his next frame had them (#468's review).
fn first_turn(p: &Player, l: &Loaded, game: &Game) -> f32 {
    ready_yaw(p, l, game).unwrap_or(p.muzzle_off)
}

/// Whether a shot in the view must wait for its gun to come up, and how long: the time left (s) until `Raise::lift` is 1 at
/// the ready in-time (`ready_times`), while the gun is lower and going up when the trigger is pulled (play.rs `step_player`,
/// which holds the round that long and latches the press, as its own raise from the ready timer, `raise`). The ready
/// timer's raise doesn't come within its 4 s, but the view lowers the gun after the shot's 0.7 s hold, and a second shot
/// inside the 4 s left the lowered gun's muzzle (#468's review). None outside the view, before the view's first step (its
/// lift starts at its goal), at a gun already up, for a gun that doesn't go up (no ready set: the lift's goal stays 0),
/// whose shot doesn't wait, and in the scope (`Player::zoom` over 1, where the body isn't drawn, `hides_body`) or going
/// into it (`Player::scope_level` up, its zoom not yet climbing: the ramp runs after the step): Flint's snap shot as the
/// scope came in waited 0.13 s for a gun not in the picture (#468's review), and a shot in the scope is the game's at once.
pub fn shot_wait(p: &Player, l: &Loaded) -> Option<f32> {
    if p.zoom > 1.0 || p.scope_level > 0 {
        return None;
    }
    let r = p.fp_body.as_ref().filter(|r| r.root == Some(l.root))?;
    let up = p.second.is_some() || (p.skill.special_motions && l.clips.special.is_some())
        || l.clips.slots.get(stance_of(l, p.weapon)).is_some_and(|s| s.rp.idle.is_some() && s.rp.run.is_some());
    (up && r.lift < 1.0).then(|| (1.0 - r.lift) * ready_times(p, l).0)
}

/// The eyes `at` kept off a wall (`EYE_CLEARANCE`): the way from the body's column (`from`'s x and z, a place outside the
/// walls: `place_eyes`) at the eyes' height to them, held short of what it meets. A wall between them and the column
/// brings them back toward it.
fn off_wall(from: Vec3, at: Vec3) -> Vec3 {
    let column = Vec3::new(from.x, at.y, from.z);
    let flat = at - column;
    let long = flat.length();
    if long <= 1e-3 {
        return at;
    }
    let room = ray_hit(column, flat / long, long + EYE_CLEARANCE).map_or(long, |t| (t - EYE_CLEARANCE).clamp(0.0, long));
    column + flat * (room / long)
}

/// Where the head's `los` point is in the model's space as the character's last pose left it (`Player::last_world`):
/// the view's eyes (`place_eyes`) for a frame the character's step hasn't placed them (`Raise::at`). None for a head
/// without the hardpoint.
fn los_now(p: &Player, l: &Loaded) -> Option<Vec3> {
    let &(bone, hp) = l.model.hardpoints.get(&LOS)?;
    Some(p.last_world.get(bone)?.transform_point3(hp.point))
}

/// The eyes in the world from their place in the model's space (`eye`) on the root node at `root`: carried over the
/// root by the heading the body turns to (`eye_heading`), not the one it has; moved ahead along the aim's heading as
/// the aim looks down, so the feet are seen past the chest (`LOOK_DOWN_AHEAD`); kept off a wall from the column of
/// `from` (`off_wall`), a place outside the walls: the root where the collision has left it (`FirstPerson::begin`), or
/// before the collision, in the step (`raise`), where it left the root last frame (`Player::prev_xz`). The step's root
/// has moved and not yet been pushed out of what it moved into: from in a pillar the wall test met nothing, and the
/// eyes were left in it (Tex running into one at a 15 fps step) or behind the head (Hawk backing into one, the neck's
/// cap in the picture, #465 test). The first frame once took the body's own heading and no wall test, and a body
/// turned away from the aim (Brutus at his spawn, his back to a wall) put the eyes 0.7 m behind him for two frames
/// (#465 review).
fn place_eyes(p: &Player, l: &Loaded, root: Vec3, from: Vec3, eye: Vec3, turn: f32) -> Vec3 {
    let down = (-p.cam_pitch).sin().max(0.0);
    let ahead = Vec3::new(-p.cam_yaw.sin(), 0.0, -p.cam_yaw.cos()) * (LOOK_DOWN_AHEAD * down * down);
    off_wall(from, root + Quat::from_rotation_y(eye_heading(p, l, turn)) * eye + ahead)
}

/// The smoothstep of x within 0..1.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How far along the crosshair's ray from the eye (`wray`, a unit vector in the world) the nearest other living
/// character's body is, if it is nearer than `ahead` (m, where a muzzle is along the ray): a body is the cylinder the
/// game's shots test in this demo (play.rs `ray_body`, BODY_RADIUS round and BODY_HEIGHT high on its feet). The demo's
/// rule: the raised guns' muzzles are 0.6-1.2 m ahead of the eye, where a third-person muzzle is at the hand by the body.
fn body_ahead(p: &Player, squad: &Squad, eye: Vec3, wray: Vec3, ahead: f32) -> Option<f32> {
    let me = p.who();
    squad.0.iter().filter(|u| !u.dead && !u.absent && !u.vaporised && u.loaded.is_some() && u.who() != me)
        .filter_map(|u| ray_body(eye, wray, u, ahead)).reduce(f32::min)
}

/// Where a shot of the controlled character's gun leaves in the first-person view (play.rs `step_player`): the muzzle of
/// the gun in the character's hand as drawn, `hand_muzzle` (in the world, as the third person has it, the tracer starting
/// where the flash is). That is 0.6-1.2 m ahead of the eye, though, so when what the crosshair is on (`target`, with
/// `cam` and `ray` the crosshair's ray), or another character's body (`Player::view_near`, from `body_ahead`), is
/// nearer along it than the muzzle is (a wall or a pillar between the eye and the muzzle, the ground at the feet) the
/// shot leaves the eye, at most `EYE_SHOT` ahead along the ray as it does in the scope (`ORIGIN_SHARE` of the way to
/// what is in the way), and passes nothing it should hit. `hand_muzzle` itself outside the view (`Player::view_near`
/// None).
pub fn shot_origin(p: &Player, hand_muzzle: Vec3, cam: Vec3, ray: Vec3, target: Vec3) -> Vec3 {
    let Some(near) = p.view_near else { return hand_muzzle };
    let (ahead, to) = ((hand_muzzle - cam).dot(ray), (target - cam).dot(ray).min(near));
    if to < ahead { cam + ray * EYE_SHOT.min(to.max(0.0) * ORIGIN_SHARE) } else { hand_muzzle }
}

/// The rotation of a rigid transform.
fn turn_of(m: &Mat4) -> Quat {
    m.to_scale_rotation_translation().1
}

/// The place of a transform.
fn place_of(m: &Mat4) -> Vec3 {
    m.w_axis.truncate()
}

/// How near an off hand is to holding a gun, as a pose has them (`off_grip`): its wrist's distance from the gun's line
/// from its trigger grip to its muzzle (m, for the log), and its support point's from the gun's FOREGRIP
/// (`HeldWeapon::foregrip`, the game's `off_hand_attach`), if the gun has one: a heavy gun's handle is held near it
/// (`OFF_NEAR`).
#[derive(Clone, Copy, Debug)]
struct OffGrip {
    line: f32,
    fore: Option<f32>,
}

/// How near the off hand (`hand`, its bone's place in the model's space; `support`, the point on it an item's
/// `off_hand_attach` goes to, its SUPPORT_HAND hardpoint, in its frame; its wrist without one) is to holding the gun
/// `w` placed at `gun` (model space): near its line, as a rifle's fore end and a pistol's two-handed grip are held
/// (0.0-0.18 m in the four characters' stances), or at its FOREGRIP, where the clips put the support hand (weapon.rs:
/// 2.7 cm off on average in Tex's carry clips). A heavy gun's FOREGRIP is a handle 0.42 m left of its barrel's line, so
/// the line alone left Tex's Minigun one-handed (#465).
fn off_grip(gun: &Mat4, w: &HeldWeapon, hand: &Mat4, support: Option<Vec3>) -> OffGrip {
    let line = reach::distance_to_segment(place_of(hand), gun.transform_point3(w.grip), gun.transform_point3(w.muzzle.point));
    let fore = w.foregrip.map(|f| hand.transform_point3(support.unwrap_or(Vec3::ZERO)).distance(gun.transform_point3(f.point)));
    OffGrip { line, fore }
}

/// The weapon-type (`WeaponDef::weapon_type`) of the heavy guns, the cannons and the Minigun (the RVG50 Minigun, the Therm
/// Sweeper, the Sweeper V, the Saryl-99, the Confed LZR-50, the A50 Bioreactive, the Jax-iC, the PU Cutter, the Rail CLVR:
/// every weapon-type 2 in the levels' objecttypes-*.xml): their FOREGRIP is a side handle 0.42-0.43 m left of the barrel's
/// line and 0.66 m ahead of the trigger grip (objects-*.xml, the hardpoint h_ea5e02f2), where a rifle's is on its fore end
/// 0.11 m under it.
const HANDLE_CLASS: i64 = 2;

/// Whether the off hand holds the gun `w` by its handle (`on_handle`): a heavy gun's (`HANDLE_CLASS`) with a FOREGRIP.
fn holds_handle(w: &HeldWeapon) -> bool {
    w.def.weapon_type == HANDLE_CLASS && w.foregrip.is_some()
}

/// How far the off hand is slid inward along a heavy gun's side handle from its FOREGRIP (m), toward the barrel's line.
/// The FOREGRIP is the handle's outer end, 0.42-0.43 m left of the barrel (the bar runs from the gun's body to it), so the
/// hand on it put the left fist and forearm well out to the side of the picture (the product owner's report, #468). The hand
/// grips the bar this far in instead, its turn the handle's, so the fist is nearer the middle and the gun's axis (#468's held
/// gun also moved in less for it). **The demo's choice, not in the game's data** (the game's `off_hand_attach` is the FOREGRIP
/// itself); the grip stays on the bar, which is as long as the FOREGRIP's offset. BF_FIRST_PERSON_HANDLE=<m> sets it (0
/// puts the hand on the FOREGRIP as the game's holder does; `Raise::handle`).
const HANDLE_INWARD: f32 = 0.2;

/// The point where the off hand holds the heavy gun `w`'s handle, in the gun's frame, and the handle's frame there: the
/// gun's FOREGRIP slid `inward` m along the bar toward the barrel's line (from its trigger grip to its muzzle), the
/// bar's direction being the FOREGRIP's offset from that line square to the barrel. A FOREGRIP on the line (no bar) stays.
fn handle_grip(w: &HeldWeapon, f: Hardpoint, inward: f32) -> Hardpoint {
    let barrel = (w.muzzle.point - w.grip).normalize_or(Vec3::NEG_Z);
    let off = f.point - w.grip;
    let side = off - barrel * off.dot(barrel);
    let bar = (-side).normalize_or_zero() * inward.min(side.length());
    Hardpoint { point: f.point + bar, rot: f.rot }
}

/// The off hand `hand` (its wrist's transform in the model's space) moved onto the handle of the heavy gun `w` placed at
/// `gun` (the gun's frame in the model's space): its support point (`support`, its SUPPORT_HAND hardpoint in its frame;
/// the wrist without one) on the gun's FOREGRIP, the game's `off_hand_attach`, where the item-in-hand holder (0x13da00)
/// puts the support hand and Tex's carry clips have it (2.7 cm off on average, weapon.rs), slid `inward` m along the bar
/// toward the barrel (`handle_grip`; `HANDLE_INWARD`, the demo's choice for #468), the hand's frame the handle's with a
/// support point and its turn kept without one. The stances' clips leave it 0.18 m short of the Minigun's handle, Tex's
/// fist in the air beside the gun, which read as one-handed (#465); a rifle's and a pistol's hold (`holds_handle` false) are
/// the clips' as they are.
fn on_handle(w: &HeldWeapon, gun: &Mat4, hand: Mat4, support: Option<Hardpoint>, inward: f32) -> Mat4 {
    match (w.foregrip.filter(|_| holds_handle(w)).map(|f| handle_grip(w, f, inward)), support) {
        (Some(f), Some(s)) => {
            let (r, t) = s.mount(&f);
            *gun * Mat4::from_rotation_translation(r, t).inverse()
        }
        (Some(f), None) => Mat4::from_translation(gun.transform_point3(f.point) - place_of(&hand)) * hand,
        _ => hand,
    }
}

/// The bones the body view poses, found by the Biped's names: the `los` point (its bone and the point in that bone's
/// frame; the head bone's origin for a head without the hardpoint) and the arms, if the model has them.
#[derive(Clone, Copy, Debug)]
struct Skeleton {
    los: (usize, Vec3),
    limbs: Option<Limbs>,
}

/// Both arms (`Bip01 R|L Clavicle`, `UpperArm`, `Forearm`, `Hand`, each forearm under its upper arm and each hand under
/// its forearm, as the Biped has them: play_reach.rs `Bones`, right then left) and the bone both clavicles hang from (the
/// eyes follow its move by the upper-body clips, `raise`).
#[derive(Clone, Copy, Debug)]
struct Limbs {
    arms: [reach::Bones; 2],
    torso: usize,
}

impl Skeleton {
    /// A model's bones for the body view; None without a `los` hardpoint or a `Bip01 Head`.
    fn of(model: &Character) -> Option<Skeleton> {
        let find = |name: &str| model.bones.iter().position(|&b| b == h(name));
        let los = model.hardpoints.get(&LOS).map(|&(bone, hp)| (bone, hp.point)).or_else(|| find("Bip01 Head").map(|b| (b, Vec3::ZERO)))?;
        let arm = |side: &str| -> Option<reach::Bones> {
            let [clavicle, upper, fore, hand] = ["Clavicle", "UpperArm", "Forearm", "Hand"].map(|n| find(&format!("Bip01 {side} {n}")));
            let (clavicle, upper, fore, hand) = (clavicle?, upper?, fore?, hand?);
            (model.parent[fore] == Some(upper) && model.parent[hand] == Some(fore)).then_some(reach::Bones { clavicle, upper, fore, hand })
        };
        let limbs = arm("R").zip(arm("L")).and_then(|(right, left)| Some(Limbs { arms: [right, left], torso: model.parent[right.clavicle]? }));
        Some(Skeleton { los, limbs })
    }
}

/// The body view's state on the controlled character (`Player::fp_body`, **demo-own**, #465): made by `headless::apply`
/// while the view draws the body, and used and moved on by the character's step (`raise`), which poses the arms and
/// places the eyes. None at any other time, and for every other character: a hand-over gives the new character a new
/// one (play.rs `squad_control`), which starts its filters from its own pose.
#[derive(Clone, Debug)]
pub struct Raise {
    /// the body it is for (its root entity) and its bones
    root: Option<Entity>,
    skeleton: Option<Skeleton>,
    /// the eyes' two low-passes (`BODY_EYE_TIME`), in the model's space: the second is the eyes
    eye: Option<[Vec3; 2]>,
    /// this frame's eyes in the world as the step placed them, which the arms are posed for, once it has (the camera
    /// goes to `eye` placed again on the root the collision leaves, `FirstPerson::begin`); cleared at each frame's end
    at: Option<Vec3>,
    /// the arms' move into the picture for the clips playing and the gun in hand now (`offset_of`: carried, ready; in the
    /// model's space, the clips' by their weights), eased (`IK_TIME`); and each clip's places as it is first met, by the
    /// clip and the gun's slot (`places_of`)
    pair: Option<[Offset; 2]>,
    places: HashMap<(usize, usize), Places>,
    /// how much of the move is on (0-1, eased by `IK_TIME`): none unarmed and through a weapon pickup's or a special
    /// use's whole-body clips, whose hands take hold of things in the world
    on: f32,
    /// each arm's share of the move (right, left; eased by `IK_TIME`): none while Kingman's hand is on its way to or from
    /// his hip holster (#410: his reach's, to the holster where it is)
    arms: [f32; 2],
    /// the off hand's hold on a heavy gun's handle (right, left; 0-1, eased by `IK_TIME`: `OFF_NEAR`)
    follow: [f32; 2],
    /// the arms' draw back from a wall (m, `WALL_MARGIN`)
    retract: f32,
    /// the move's sizes (`SHIFT`, or BF_FIRST_PERSON_SHIFT's, read as it is made, as the settings below); None: no move
    shift: Option<Shift>,
    /// `HANDLE_INWARD`, or BF_FIRST_PERSON_HANDLE's value
    handle: f32,
    /// the eyes' time constant (s): `BODY_EYE_TIME`, or BF_FIRST_PERSON_EYE_TIME's value
    eye_time: f32,
    /// how far the gun is raised, 0 carried to 1 ready: it follows its goal (`lift_goal`: the ready pose, a special set, the
    /// berserk's pair, the crouch) over the game's ready times in and out (`ready_times`, the motion set's blend of the
    /// clips, play.rs `fade`), linearly, as the clips blend from the carry set to the ready set, and blends the arms' move
    /// (`pair`, carried to ready) by its smoothstep. Moved first in each step, so the eyes' turn and the move read this frame's
    lift: f32,
    /// the view's turn of the body against the aim (`turn_yaw`, `follow_turn`: the gun's yaw in the ready pose, low-passed);
    /// None until the step has set it
    turn: Option<f32>,
    /// the log's next time
    log_at: f32,
}

impl Default for Raise {
    /// A body view's state before its first step, its settings from the hooks.
    fn default() -> Self {
        let number = |var: &str, default: f32| std::env::var(var).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(default);
        Raise {
            root: None, skeleton: None, eye: None, at: None, pair: None, places: HashMap::new(), on: 0.0, arms: [0.0; 2], follow: [0.0; 2],
            retract: 0.0, shift: shift_from_env(), handle: number("BF_FIRST_PERSON_HANDLE", HANDLE_INWARD),
            eye_time: number("BF_FIRST_PERSON_EYE_TIME", BODY_EYE_TIME), lift: 0.0, turn: None, log_at: 0.0,
        }
    }
}

/// How many times a clip is posed to size the move in it (`places_of`), evenly over the clip: its places averaged, so its
/// sway doesn't size it by one moment of it. The demo's choice.
const OFFSET_SAMPLES: usize = 4;

/// A clip's places that size the arms' move in it (`offset_of`): the eyes (the `los` point), the gun hand's wrist, both
/// shoulders (the upper arms' joints, right then left) and the way the gun in hand's barrel points (its `fire_dir`; zero
/// without one), in the model's space, each averaged over `OFFSET_SAMPLES` poses of it (`places_of`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Places {
    eye: Vec3,
    wrist: Vec3,
    shoulders: [Vec3; 2],
    barrel: Vec3,
}

impl Places {
    /// How far ahead of the eyes' plane the arms go (m, -z): as far as keeps both shoulders `Shift::behind` m behind it,
    /// at most `Shift::ahead`, never back.
    fn ahead(&self, s: &Shift) -> f32 {
        let behind = self.shoulders.iter().map(|x| x.z - self.eye.z).fold(f32::INFINITY, f32::min);
        -(behind - s.behind).clamp(0.0, s.ahead)
    }

    /// The shoulders' middle, the turn's pivot.
    fn pivot(&self) -> Vec3 {
        (self.shoulders[0] + self.shoulders[1]) / 2.0
    }

    /// Where the wrist goes by a turn (rad) about the pivot.
    fn wrist_by(&self, turn: f32) -> Vec3 {
        self.pivot() + Quat::from_rotation_x(turn) * (self.wrist - self.pivot())
    }
}

/// A clip's places (`Places`) for the gun in hand `held` (its mount: the bone, turn and place) in the hand `hand` (0 the
/// right, 1 the left; `sk`'s `los` point and arms). Once per clip and gun (`Raise::places`).
fn places_of(l: &Loaded, game: &Game, sk: &Skeleton, limbs: &Limbs, clip: usize, hand: usize, held: Option<(&HeldWeapon, (usize, Quat, Vec3))>) -> Places {
    let d = l.model.anims[clip].duration;
    let n = OFFSET_SAMPLES as f32;
    let mut at = Places { eye: Vec3::ZERO, wrist: Vec3::ZERO, shoulders: [Vec3::ZERO; 2], barrel: Vec3::ZERO };
    for i in 0..OFFSET_SAMPLES {
        let world = l.model.world(&l.model.pose(game, clip, d * i as f32 / n, None, 0.0));
        at.eye += world[sk.los.0].transform_point3(sk.los.1) / n;
        at.wrist += place_of(&world[limbs.arms[hand].hand]) / n;
        for h in 0..2 {
            at.shoulders[h] += place_of(&world[limbs.arms[h].upper]) / n;
        }
        if let Some((w, (bone, mr, mt))) = held {
            at.barrel += (world[bone] * Mat4::from_rotation_translation(mr, mt)).transform_vector3(w.fire_dir).normalize_or_zero();
        }
    }
    at.barrel = at.barrel.normalize_or_zero();
    at
}

/// A stance's turn of the carried arms (`Shift::reach`, `Shift::turn`, `Shift::low`, rad), sized in its carried idle's
/// places: the least that brings the gun hand's wrist `reach` ahead of the eyes' plane once the arms are as far ahead as
/// the shoulders let them (`Places::ahead`), at most `turn` and never so far that the barrel points less than `low` under
/// level (the turn pitches it up, and the carried gun stays lowered: Tex's Minigun, carried with its barrel 16 degrees
/// under level, was turned 27 degrees to bring his wrist out, its muzzle then 5 degrees over the view's middle and the gun
/// across the top of the picture; the stances' idles carry their barrels 6-35 degrees under level, the four characters'
/// own guns and the two Miniguns, BF_FIRST_PERSON_LOG's `barrel`). By steps of a sixtieth of
/// `turn`: the hands hang under the shoulders, so the turn brings them ahead the more the further it goes, within the
/// most. One for the stance, its walk's, run's and dash's as its idle's, so the gun's pitch doesn't change with the gait.
fn stance_turn(idle: &Places, s: &Shift) -> f32 {
    let ahead = idle.ahead(s);
    let lowered = |a: f32| idle.barrel == Vec3::ZERO || (Quat::from_rotation_x(a) * idle.barrel).y <= -s.low.sin();
    let mut turn = 0.0;
    for a in (0..=60).map(|i| s.turn * i as f32 / 60.0) {
        if !lowered(a) {
            break;
        }
        turn = a;
        if idle.eye.z - (idle.wrist_by(a).z + ahead) >= s.reach {
            break;
        }
    }
    turn
}

/// The arms' move in a clip (`Offset`; #482, the demo's), in the model's space (+y up, -z ahead), for the gun carried
/// (`state` 0, turned by the stance's `turn`, `stance_turn`) or ready (1, not turned): ahead as far as the shoulders let
/// it (`Places::ahead`), turned, then up until the gun hand's wrist is `Shift::under` m under the eyes, never down. Sized
/// in each playing clip's own places and blended by the clips' weights in the crossfade (`raise`), so the move is constant
/// within a state (the idle, the walk, the run, the dash, the kneel, each carried and ready) and the clips' own sway,
/// lowering and raising read as they are, while each state's gun is in the picture: a run's lean takes the head 0.15 m
/// lower than the idle's over the same hands (Tex), which a move sized in the idle alone put at the eyes' height.
fn offset_of(at: &Places, state: usize, turn: f32, s: &Shift) -> Offset {
    let turn = if state == 0 { turn } else { 0.0 };
    let up = (at.eye.y - s.under[state] - at.wrist_by(turn).y).max(0.0);
    Offset { turn, by: Vec3::new(0.0, up, at.ahead(s)) }
}

/// The body view's pass in the controlled character's step (play.rs `step_player`), after its clips, overlays, aim,
/// mirrored arm and reach have made `pose` and its root has moved, before the joints are written: so the shots, the
/// throws and the camera all see what is drawn. `base` is the pose as the locomotion blend left it, before the upper-body
/// clips (the switch, the reload, the item's use, the pickup, the throw, the alert, the skill's toggle). Only while the
/// body view is up (`Player::fp_body`).
///
///  - **The lift** first (`Raise::lift`): the gun goes up toward its goal (`lift_goal`: the ready pose, a special set, the
///    berserk's pair, the crouch) over the ready in-time and down over the out-time (`ready_times`), as the clips blend.
///  - **The eyes**: the head's `los` point (h_0b51deb8) where the locomotion's pose (`base`) has it, moved by as much as
///    the torso the clavicles hang from is moved in `pose` but not turned with it (the upper-body clips' turn of the neck
///    and of the torso doesn't swing the eyes; a lean takes them along), in the model's space, through two low-passes
///    (`BODY_EYE_TIME`), so the head's bob is smoothed and its turn not taken; a jump's height and the root's move are
///    the root node's, followed at once. Carried over the root by the heading the body turns to (`eye_heading`), not the
///    one it has, so its turn after the aim doesn't swing them round the hips. Moved
///    ahead along the aim's heading as the aim looks down (`LOOK_DOWN_AHEAD`), kept off a wall from the column where the
///    root was last pushed out of the walls (`Player::prev_xz`; `EYE_CLEARANCE`, `place_eyes`), as this step's root hasn't
///    been yet. The arms are posed for these eyes (`Raise::at`). The camera goes to the eyes placed again on the root
///    the collision leaves (`FirstPerson::begin`), so near a wall the gun is off its place by the collision's push.
///  - **The arms and the gun as the clips have them, moved up into the picture as one piece** (#482): both clavicles
///    turned and moved by the playing clips' move (`offset_of`, by their weights, carried to ready by the lift's
///    smoothstep, `Raise::pair`; the turn about the shoulders' middle as the pose has them), so the arms keep the clips'
///    pose, the hands their hold on the gun and the gun its place in the hand, and every clip's motion (the walk's and the
///    run's sway, the lowering and the raising, a reload, a switch, a throw) plays as the third person plays it. Turned
///    about the eyes to the view's pitch as the aim pose is on (`AIM_PITCH`, `Player::aim_weight`), as the third person
///    turns its spine. Eased out through a whole-body clip whose hands take hold of the world (a weapon pickup, a special
///    use), and from an arm on its way to or from Kingman's hip holster (his reach's). Drawn back along the camera's
///    forward ray by a wall nearer than the muzzle (`WALL_MARGIN`).
///  - **The off hand on a heavy gun's side handle** (`on_handle`, its grip `HANDLE_INWARD` in from the FOREGRIP) while the
///    clips have its support point near the FOREGRIP (`OFF_NEAR`, `OFF_FAR`), by two-bone IK (play_reach.rs `two_bone`)
///    from its shoulder with the elbow bent the clip's way, eased (`IK_TIME`): the stances' clips leave Tex's fist 0.15-0.18 m
///    short of the Minigun's handle, in the air beside the gun (#465). A reload's hand at the magazine, a throw's, a hand
///    swinging free are the clips'. A rifle's and a pistol's off hand are the clips' as they are.
pub fn raise(p: &mut Player, l: &Loaded, game: &Game, pose: &mut [(Quat, Vec3)], base: &[(Quat, Vec3)], dt: f32) {
    let Some(mut r) = p.fp_body.take() else { return };
    let fresh = r.root != Some(l.root);
    if fresh {
        // (the turn is `follow_turn`'s, set for this body before this pass)
        r = Raise { root: Some(l.root), skeleton: Skeleton::of(&l.model), turn: r.turn, ..Raise::default() };
    }
    // ---- how far the gun is raised (`lift_goal`: the ready pose, a special set, the berserk's two guns, the crouch), over
    // the game's ready times: the in-time as it goes up and the out-time as it comes down (`ready_times`, the clips' own
    // blend, play.rs `fade`); first, so the eyes' turn and the move read this frame's ----
    let goal = lift_goal(p, l);
    let (time_in, time_out) = ready_times(p, l);
    r.lift = if fresh { goal } else { r.lift + (goal - r.lift).clamp(-dt / time_out.max(1e-3), dt / time_in.max(1e-3)) };
    let model = Mat4::from_rotation_translation(Quat::from_rotation_y(p.yaw), p.position + Vec3::Y * (p.height + p.lift_now));
    let world = l.model.world(pose);
    let Some(sk) = r.skeleton else {
        // (no head to take the eyes from: the pivot's, and the arms as they are)
        r.at = Some(headless_eyes(p));
        p.fp_body = Some(r);
        return;
    };
    // ---- the eyes ----
    // (the head's place as the locomotion has it, moved by as much as the torso the clavicles hang from is moved from
    // there by the upper-body clips and the aim, but not turned with it: the clips' turn of the neck and the head (a
    // switch's look over the shoulder, a reload's down at the gun) and of the torso (a switch's reach to the back twists
    // it a quarter turn and more, which swung the eyes 0.3 m back over the shoulders, the collar and the neck's cap in
    // the picture) leave the eyes where the head is carried; a lean takes them with the chest)
    let wb = l.model.world(base);
    let raw = wb[sk.los.0].transform_point3(sk.los.1)
        + sk.limbs.map_or(Vec3::ZERO, |limbs| place_of(&world[limbs.torso]) - place_of(&wb[limbs.torso]));
    let ke = if r.eye_time <= 0.0 { 1.0 } else { 1.0 - (-dt / r.eye_time).exp() };
    let stages = r.eye.get_or_insert([raw; 2]);
    stages[0] += (raw - stages[0]) * ke;
    stages[1] += (stages[0] - stages[1]) * ke;
    let eye = stages[1];
    let bob = raw - eye;
    // (carried over the root by the heading the body turns to, not the one it has: the aim's, less the view's turn of the
    // body (`Raise::turn`); ahead as the aim looks down; off a wall from where the root was last pushed out of the walls,
    // as this step's root hasn't been yet: `place_eyes`. The camera goes to them again from the root the collision
    // leaves, `FirstPerson::begin`)
    let at = place_eyes(p, l, model.w_axis.truncate(), Vec3::new(p.prev_xz.x, 0.0, p.prev_xz.y), eye, r.turn.unwrap_or(p.muzzle_off));
    r.at = Some(at);
    let log = std::env::var("BF_FIRST_PERSON_LOG").is_ok() && (fresh || p.sim_time >= r.log_at);
    // ---- the arms ----
    let limbs = match sk.limbs {
        Some(limbs) if !l.weapon_dropped && !l.weapons.is_empty() => limbs,
        _ => {
            if log {
                r.log_at = p.sim_time + log_every();
                println!("t={:.2} first person body: eye {at:.3}, its bob smoothed {:.3} m, lift {:.2}, turn {:.3} rad, the arms as the clips have them", p.sim_time,
                         bob.length(), r.lift, r.turn.unwrap_or(p.muzzle_off));
            }
            (r.on, r.arms, r.follow, r.pair, r.retract) = (0.0, [0.0; 2], [0.0; 2], None, 0.0);
            p.fp_body = Some(r);
            return;
        }
    };
    let k = |tau: f32| if fresh { 1.0 } else if dt > 0.0 { 1.0 - (-dt / tau).exp() } else { 0.0 };
    // (which hand a bone is under: a gun's mount may be on a helper bone under the hand)
    let side_of = |bone: usize| -> Option<usize> {
        let mut b = Some(bone);
        while let Some(x) = b {
            if let Some(h) = (0..2).find(|&h| limbs.arms[h].hand == x) {
                return Some(h);
            }
            b = l.model.parent[x];
        }
        None
    };
    // (where on each hand an item is held by its `off_hand_attach`: the model's SUPPORT_HAND hardpoint, when it is on
    // that hand's bone; the wrist for a hand without it)
    let support_at = |h: usize| l.model.hardpoints.get(&weapon::SUPPORT_HAND).filter(|(b, _)| *b == limbs.arms[h].hand).map(|&(_, hp)| hp);
    let support = |h: usize| support_at(h).map(|hp| hp.point);
    // (Kingman's hand on its way to or from his hip holster, #410: his reach's, not the view's)
    let busy = |h: usize| l.reach.is_some() && p.reach.hand(h == 1).busy();
    // the gun in hand, its mount and the hand it is in (the right without one)
    let held = l.weapons.get(p.weapon).and_then(|w| w.in_hand.map(|m| (w, m)));
    let main = held.and_then(|(_, (bone, _, _))| side_of(bone));
    let hand = main.unwrap_or(0);
    // ---- the move: each playing clip's (sized in its places, `offset_of`; carried, turned by the stance's turn, sized in
    // its carried idle, `stance_turn`; a special set's in its own idle), by its weight in the crossfade, eased; by the
    // lift's smoothstep from the carried to the ready ----
    let mut pair = [Offset::default(); 2];
    // (for the log: the stance idle's barrel pitch, rad)
    let mut idle_barrel = None;
    if let Some(s) = r.shift {
        let mut places = |clip: usize| *r.places.entry((clip, p.weapon)).or_insert_with(|| places_of(l, game, &sk, &limbs, clip, hand, held));
        let special = l.clips.special.as_ref().filter(|_| p.skill.special_motions);
        let idle = match (special, l.clips.slots.get(stance_of(l, p.weapon))) {
            (Some(set), _) => set.loco.idle,
            (None, Some(set)) => set.carry.idle.or(set.rp.idle),
            (None, None) => None,
        };
        let idle = idle.map(&mut places);
        idle_barrel = idle.map(|at| at.barrel.y.clamp(-1.0, 1.0).asin());
        let turn = idle.map_or(0.0, |at| stance_turn(&at, &s));
        let total: f32 = p.layers.iter().map(|x| x.weight).sum();
        for layer in p.layers.iter().filter(|_| total > 0.0) {
            let at = places(layer.clip);
            for (i, x) in pair.iter_mut().enumerate() {
                let of = offset_of(&at, i, turn, &s).part(layer.weight / total);
                *x = Offset { turn: x.turn + of.turn, by: x.by + of.by };
            }
        }
    }
    let ks = k(IK_TIME);
    let pair = r.pair.map_or(pair, |was| [0, 1].map(|i| was[i].lerp(pair[i], ks)));
    r.pair = Some(pair);
    let whole = p.gun_use.is_some() || special_use::holds(p);
    r.on += (if whole { 0.0 } else { 1.0 } - r.on) * ks;
    for h in 0..2 {
        r.arms[h] += (if busy(h) { 0.0 } else { 1.0 } - r.arms[h]) * ks;
    }
    let offset = pair[0].lerp(pair[1], smooth(r.lift)).part(r.on);
    // (the turn's pivot: the shoulders' middle as the pose has them)
    let pivot = (place_of(&world[limbs.arms[0].upper]) + place_of(&world[limbs.arms[1].upper])) / 2.0;
    let turn = camera::aim_turn(p);
    let forward = turn * Vec3::NEG_Z;
    let gun = |w: &[Mat4], bone: usize, mr: Quat, mt: Vec3| w[bone] * Mat4::from_rotation_translation(mr, mt);
    // (the aim's pitch: while the third person turns the spine to the crosshair (play.rs `step_player`'s aim, by
    // `Player::aim_weight`), the arms and the gun are turned about the eyes, across the view, by what the barrel's pitch
    // leaves of the view's, at most AIM_PITCH, so the raised gun points where the crosshair is and keeps its place in the
    // picture; the view's body has no such bend of its spine, which carried the eyes forward and down, #465)
    let eye_m = model.inverse().transform_point3(at);
    let across = model.inverse().transform_vector3(turn * Vec3::X);
    let looks = model.inverse().transform_vector3(forward).y.clamp(-1.0, 1.0).asin();
    let pitch = held.filter(|_| p.aim_weight > 0.01).map_or(0.0, |(w, (bone, mr, mt))| {
        let barrel = offset.matrix(pivot).transform_vector3(gun(&world, bone, mr, mt).transform_vector3(w.fire_dir)).normalize_or_zero();
        (looks - barrel.y.clamp(-1.0, 1.0).asin()).clamp(-AIM_PITCH, AIM_PITCH) * p.aim_weight
    });
    let aimed = |share: f32| Mat4::from_translation(eye_m) * Mat4::from_axis_angle(across, pitch * share) * Mat4::from_translation(-eye_m);
    // (the wall: the arms and the gun drawn back along the camera's forward ray by what it leaves of the muzzle's reach
    // ahead of the eyes, in the model's space)
    let muzzle = held.map(|(w, (bone, mr, mt))| {
        (aimed(r.arms[hand]) * offset.part(r.arms[hand]).matrix(pivot)).transform_point3(gun(&world, bone, mr, mt).transform_point3(w.muzzle.point))
    });
    let ahead = muzzle.map_or(0.0, |m| (model.transform_point3(m) - at).dot(forward));
    let room = ray_hit(at, forward, WALL_LOOK).unwrap_or(WALL_LOOK);
    r.retract += ((ahead + WALL_MARGIN - room).clamp(0.0, RETRACT_MAX) - r.retract) * k(RETRACT_TIME);
    let back = model.inverse().transform_vector3(-forward) * r.retract;
    // (both clavicles turned and moved alike, each by its arm's share: the arm, the hand and what it holds go with it as
    // they are; in the clavicle's parent's frame, `m`, so the joint's local turn and place take it)
    for h in 0..2 {
        let o = offset.part(r.arms[h]);
        let clavicle = limbs.arms[h].clavicle;
        if let Some(above) = l.model.parent[clavicle] {
            let moved = Mat4::from_translation(back * r.arms[h]) * aimed(r.arms[h]) * o.matrix(pivot);
            let m = world[above].inverse() * moved * world[above];
            let (_, mr, _) = m.to_scale_rotation_translation();
            pose[clavicle] = ((mr * pose[clavicle].0).normalize(), m.transform_point3(pose[clavicle].1));
        }
    }
    // ---- the off hand on a heavy gun's side handle, where the clips have it near its FOREGRIP ----
    let drawn = l.model.world(pose);
    let mut follow = [0.0f32; 2];
    // (for the log: the off hand and its distances from holding the gun)
    let mut grip_seen: Option<(usize, OffGrip)> = None;
    if let (Some((w, (bone, mr, mt))), Some(gh)) = (held.filter(|(w, _)| holds_handle(w)), main) {
        let o = 1 - gh;
        if p.second.is_none() && !busy(o) {
            let near = off_grip(&gun(&drawn, bone, mr, mt), w, &drawn[limbs.arms[o].hand], support(o));
            grip_seen = Some((o, near));
            follow[o] = near.fore.map_or(0.0, |d| 1.0 - smooth((d - OFF_NEAR) / (OFF_FAR - OFF_NEAR)));
        }
    }
    for h in 0..2 {
        r.follow[h] += (follow[h] - r.follow[h]) * k(IK_TIME);
        if follow[h] == 0.0 && r.follow[h] < 0.01 {
            r.follow[h] = 0.0;
        }
        let Some((w, (bone, mr, mt))) = held.filter(|_| r.follow[h] > 0.0 && main == Some(1 - h)) else { continue };
        let arm = limbs.arms[h];
        let g = on_handle(w, &gun(&drawn, bone, mr, mt), drawn[arm.hand], support_at(h), r.handle);
        // (the elbow bent the clip's way: its bend square to the line from the shoulder to the wrist)
        let (s, e, wr) = (place_of(&drawn[arm.upper]), place_of(&drawn[arm.fore]), place_of(&drawn[arm.hand]));
        let line = (wr - s).normalize_or(Vec3::NEG_Y);
        let mut ik = pose.to_vec();
        reach::two_bone(&l.model, &mut ik, arm, place_of(&g), (e - s) - line * (e - s).dot(line));
        reach::set_world_rot(&l.model, &mut ik, arm.hand, turn_of(&g));
        let e = smooth(r.follow[h]);
        for b in [arm.upper, arm.fore, arm.hand] {
            pose[b].0 = pose[b].0.slerp(ik[b].0, e).normalize();
        }
    }
    // test hook: BF_FIRST_PERSON_LOG=1 - twice a second (and on the first step) the eyes, how much of the head's bob they
    // took out, the gun's lift, the view's turn, the arms' move (now, and the clips' carried and ready: the turn in
    // degrees and the shift), the aim's pitch, the wall's draw back, the muzzle's place in the picture, each arm's wrist and shoulder in the
    // camera's space (right, up, ahead as -z), and the off hand's distances from holding a heavy gun's handle, in the
    // clips' pose and as drawn
    if log {
        r.log_at = p.sim_time + log_every();
        let done = l.model.world(pose);
        let seen = Mat4::from_rotation_translation(turn, at).inverse() * model;
        let mut arms = String::new();
        for h in 0..2 {
            let arm = limbs.arms[h];
            arms += &format!(" | {}: share {:.2} handle {:.2}, wrist {:.3}, elbow {:.3}, shoulder {:.3}", ["right", "left"][h], r.arms[h], r.follow[h],
                             seen.transform_point3(place_of(&done[arm.hand])), seen.transform_point3(place_of(&done[arm.fore])),
                             seen.transform_point3(place_of(&done[arm.upper])));
        }
        let grip = grip_seen.zip(held).map_or(String::new(), |((o, g), (w, (bone, mr, mt)))| {
            let drawn = off_grip(&gun(&done, bone, mr, mt), w, &done[limbs.arms[o].hand], support(o));
            let fore = |f: Option<f32>| f.map_or("(none)".into(), |f| format!("{f:.3} m"));
            format!(" | the {} hand off its gun's line {:.3} m and its foregrip {} in the clips' pose, {:.3} m and {} as drawn", ["right", "left"][o], g.line,
                    fore(g.fore), drawn.line, fore(drawn.fore))
        });
        // (and where the gun in hand's muzzle is in the picture: degrees under the view's middle and right of it; the
        // picture's bottom edge is `FOV_Y`'s half, 27.7 degrees, under it)
        let muzzle = held.map_or(String::new(), |(w, (bone, mr, mt))| {
            let at = seen.transform_point3(gun(&done, bone, mr, mt).transform_point3(w.muzzle.point));
            format!(", the muzzle {:.1} degrees under the view's middle and {:.1} right of it", (-at.y).atan2(-at.z).to_degrees(), at.x.atan2(-at.z).to_degrees())
        });
        let shown = |o: Offset| format!("{:.1} deg {:.3}", o.turn.to_degrees(), o.by);
        println!("t={:.2} first person body: eye {at:.3}, its bob smoothed {:.3} m, lift {:.2}, turn {:.3} rad, move {} (carried {}, ready {}, on {:.2}), \
                  the stance idle's barrel {:.1} deg over level, aim pitch {:.1} deg, retract {:.3}{muzzle}{arms}{grip}",
                 p.sim_time, bob.length(), r.lift, r.turn.unwrap_or(p.muzzle_off), shown(offset), shown(pair[0]), shown(pair[1]), r.on,
                 idle_barrel.unwrap_or(0.0).to_degrees(), pitch.to_degrees(), r.retract);
    }
    p.fp_body = Some(r);
}

/// The body view's mesh cut: the head and the neck out of the controlled character's skinned meshes, the rest of the
/// body drawn (and casting its shadow) on its own clips. A triangle is the head's by its vertices' skin weights on the
/// head's bones (`head_bones`: Bip01 Head and every bone under it, the face's, the hair's and the helmet's, and Bip01
/// Neck and Neck1): the skin meshes are split by material, not by body part (todo/268 leads 3.1: Tex's and Flint's heads
/// are geosets of their own, Hawk's suit carries a tenth of her head, Brutus's head is three quarters of a geoset that is
/// also his belly and his legs), so the cut is the line on the skin where that weight is half (`HEAD_SHARE`): the
/// triangles the line crosses are clipped on it, and the cut's rim, found across the meshes by its places (a mesh's uv
/// seams copy vertices, and the rim of Brutus's and Hawk's necks runs through two meshes), is closed with a flat cap. The meshes are the character's own (`spawn_model` makes
/// each geoset's), cut in place, so the see-through copies and the refraction twins of play_stealth.rs, which share
/// their handles, are cut too, and put back whole when the view is left (or control passes).
mod headless {
    use std::collections::HashSet;

    use super::*;

    /// How much of a vertex's skin weight must be on the head's bones (`head_bones`) for it to be the head's: the line
    /// where the skin blends from the neck into the shoulders is cut halfway. The demo's choice.
    pub const HEAD_SHARE: f32 = 0.5;
    /// The grain places are matched at (m): the cut's rim is found as the edges of the kept triangles with no reverse
    /// among them (and not a border of the mesh as it was), joined by their places to this grain, so the copies a uv seam
    /// or a mesh's split makes of a vertex are one. The demo's choice: well under the meshes' detail.
    const PLACE_GRAIN: f32 = 1e-4;

    /// The bones whose skin is the head's, as a mask over the model's bones: `Bip01 Head` and all under it, `Bip01
    /// Neck` and `Bip01 Neck1` (Brutus's, between his neck and head). The neck's are the clavicles' parent on Tex's,
    /// Flint's and Hawk's skeletons; the skin they carry around the throat goes with the head, the shoulders' stays.
    pub fn head_bones(model: &Character) -> Vec<bool> {
        let find = |name: &str| model.bones.iter().position(|&b| b == h(name));
        let (head, necks) = (find("Bip01 Head"), [find("Bip01 Neck"), find("Bip01 Neck1")]);
        (0..model.bones.len()).map(|b| {
            if necks.contains(&Some(b)) {
                return true;
            }
            let mut x = Some(b);
            while let Some(y) = x {
                if Some(y) == head {
                    return true;
                }
                x = model.parent[y];
            }
            false
        }).collect()
    }

    /// A skinned mesh's arrays as `spawn_model` (scene.rs) makes a character's geosets: what the cut reads
    /// and writes.
    #[derive(Clone, Debug, Default)]
    pub struct Arrays {
        pub positions: Vec<[f32; 3]>,
        pub normals: Vec<[f32; 3]>,
        pub uvs: Vec<[f32; 2]>,
        pub joints: Vec<[u16; 4]>,
        pub weights: Vec<[f32; 4]>,
        pub indices: Vec<u32>,
    }

    impl Arrays {
        /// A mesh's arrays; None for a mesh that isn't a character's skinned geoset (a missing array or a
        /// kind the cut doesn't read).
        pub fn of(mesh: &Mesh) -> Option<Arrays> {
            let (Some(VertexAttributeValues::Float32x3(positions)), Some(VertexAttributeValues::Float32x3(normals)), Some(VertexAttributeValues::Float32x2(uvs)),
                 Some(VertexAttributeValues::Uint16x4(joints)), Some(VertexAttributeValues::Float32x4(weights)), Some(Indices::U32(indices))) =
                (mesh.attribute(Mesh::ATTRIBUTE_POSITION), mesh.attribute(Mesh::ATTRIBUTE_NORMAL), mesh.attribute(Mesh::ATTRIBUTE_UV_0),
                 mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX), mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT), mesh.indices())
            else { return None };
            Some(Arrays { positions: positions.clone(), normals: normals.clone(), uvs: uvs.clone(), joints: joints.clone(), weights: weights.clone(), indices: indices.clone() })
        }

        /// Replace a mesh's arrays with these.
        pub fn write(self, mesh: &mut Mesh) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, VertexAttributeValues::Float32x3(self.positions));
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, VertexAttributeValues::Float32x3(self.normals));
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, VertexAttributeValues::Float32x2(self.uvs));
            mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(self.joints));
            mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, VertexAttributeValues::Float32x4(self.weights));
            mesh.insert_indices(Indices::U32(self.indices));
        }

        /// A vertex of the given attributes appended; its index.
        pub fn push(&mut self, position: [f32; 3], normal: [f32; 3], uv: [f32; 2], joints: [u16; 4], weights: [f32; 4]) -> u32 {
            self.positions.push(position);
            self.normals.push(normal);
            self.uvs.push(uv);
            self.joints.push(joints);
            self.weights.push(weights);
            (self.positions.len() - 1) as u32
        }
    }

    /// How much of vertex `v`'s skin weight is on the bones `region` marks.
    fn share(a: &Arrays, v: usize, region: &[bool]) -> f32 {
        a.joints[v].iter().zip(a.weights[v]).filter(|(&j, _)| region.get(j as usize).copied().unwrap_or(false)).map(|(_, w)| w).sum()
    }

    /// The linear mix of two attribute arrays' values.
    fn mix<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
    }

    /// The four heaviest bones of some (bone, weight) pairs, summed by bone, heavier first (the lower bone first between
    /// equals, so the order is the same however the pairs came) and scaled to sum to 1; bone 0 whole if they weigh nothing.
    pub fn heaviest(pairs: impl Iterator<Item = (u16, f32)>) -> ([u16; 4], [f32; 4]) {
        let mut sum: Vec<(u16, f32)> = vec![];
        for (j, w) in pairs.filter(|&(_, w)| w > 0.0) {
            match sum.iter_mut().find(|(k, _)| *k == j) {
                Some(s) => s.1 += w,
                None => sum.push((j, w)),
            }
        }
        sum.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        sum.truncate(4);
        let total: f32 = sum.iter().map(|s| s.1).sum();
        let (mut joints, mut weights) = ([0u16; 4], [0f32; 4]);
        if total <= 0.0 {
            weights[0] = 1.0;
            return (joints, weights);
        }
        for (i, (j, w)) in sum.iter().enumerate() {
            (joints[i], weights[i]) = (*j, w / total);
        }
        (joints, weights)
    }

    /// The skin of a point `t` of the way from a vertex skinned (`ja`, `wa`) to one skinned (`jb`, `wb`): their weights
    /// mixed by bone (`heaviest`), so the cut's edge bends with the skin on both sides of it.
    pub fn mix_skin(ja: [u16; 4], wa: [f32; 4], jb: [u16; 4], wb: [f32; 4], t: f32) -> ([u16; 4], [f32; 4]) {
        heaviest(ja.into_iter().zip(wa).map(|(j, w)| (j, w * (1.0 - t))).chain(jb.into_iter().zip(wb).map(|(j, w)| (j, w * t))))
    }

    /// The uv of the cap: of a rim vertex in the cap's own mesh, the one nearest the median of their uvs (one on the skin
    /// the rim lies on, where a mean could fall between a seam's two sides and a single vertex's could be a dark seam's).
    fn middle_uv(uvs: &[[f32; 2]]) -> [f32; 2] {
        let median = |i: usize| {
            let mut x: Vec<f32> = uvs.iter().map(|u| u[i]).collect();
            x.sort_by(f32::total_cmp);
            x.get(x.len() / 2).copied().unwrap_or(0.0)
        };
        let mid = [median(0), median(1)];
        let far = |u: &[f32; 2]| (u[0] - mid[0]).powi(2) + (u[1] - mid[1]).powi(2);
        uvs.iter().min_by(|a, b| far(a).total_cmp(&far(b))).copied().unwrap_or(mid)
    }

    /// A place to the grain the rim is matched at (`PLACE_GRAIN`).
    type Key = [i32; 3];

    /// The place `p` to `PLACE_GRAIN`.
    fn key(p: [f32; 3]) -> Key {
        p.map(|x| (x / PLACE_GRAIN).round() as i32)
    }

    /// The body's skinned meshes with the head cut out, and the number of caps made. In each mesh a triangle with no
    /// vertex skinned less than `HEAD_SHARE` to `region` (the head's) is dropped, one with all of them under it kept as
    /// it is, and one the line crosses clipped on it: the polygon on the body's side, its new vertices where the share
    /// is `HEAD_SHARE` along the edges (one per edge, worked out from the end that comes first by place so a seam's two
    /// copies of an edge give the same point to the last bit; position, normal and uv mixed along the edge, the skin
    /// mixed by bone, `mix_skin`). Then the rim: the kept triangles' edges with no reverse among them, but for the
    /// borders the meshes had before, joined into loops by their places across all the meshes; each closed loop is
    /// capped by a fan from a hub at its centre against the loop's direction, so the body is closed: the cap goes in
    /// the mesh that has most of the loop's edges (the first such), its rim the loop's points copied there with their
    /// skin, flat (its normal the fan's) and of one colour (`middle_uv`), the hub skinned to the rim's four heaviest
    /// bones. Everything is walked in the meshes' and triangles' order, so the result is the same every run.
    pub fn cut(src: &[Arrays], region: &[bool]) -> (Vec<Arrays>, usize) {
        let mut out: Vec<Arrays> = vec![Arrays::default(); src.len()];
        // every directed edge of the meshes as they were, by place: the borders they had (an edge with no reverse)
        let mut was: HashSet<(Key, Key)> = HashSet::new();
        // the kept polygons' directed edges, in order: mesh, vertex, vertex (in `out`)
        let mut edges: Vec<(usize, u32, u32)> = vec![];
        for (m, a) in src.iter().enumerate() {
            let o = &mut out[m];
            // (below 0: the body's)
            let d: Vec<f32> = (0..a.positions.len()).map(|v| share(a, v, region) - HEAD_SHARE).collect();
            let mut kept: HashMap<u32, u32> = HashMap::new();
            let mut cross: HashMap<(u32, u32), u32> = HashMap::new();
            for t in a.indices.chunks_exact(3) {
                for i in 0..3 {
                    was.insert((key(a.positions[t[i] as usize]), key(a.positions[t[(i + 1) % 3] as usize])));
                }
                if t.iter().all(|&v| d[v as usize] >= 0.0) {
                    continue;
                }
                let mut poly: Vec<u32> = Vec::with_capacity(4);
                for i in 0..3 {
                    let (va, vb) = (t[i], t[(i + 1) % 3]);
                    let (da, db) = (d[va as usize], d[vb as usize]);
                    if da < 0.0 {
                        poly.push(*kept.entry(va).or_insert_with(|| {
                            let v = va as usize;
                            o.push(a.positions[v], a.normals[v], a.uvs[v], a.joints[v], a.weights[v])
                        }));
                    }
                    if (da < 0.0) != (db < 0.0) {
                        poly.push(*cross.entry((va.min(vb), va.max(vb))).or_insert_with(|| {
                            let (from, to) = if a.positions[va as usize] <= a.positions[vb as usize] { (va as usize, vb as usize) } else { (vb as usize, va as usize) };
                            let s = d[from] / (d[from] - d[to]);
                            let normal = Vec3::from(mix(a.normals[from], a.normals[to], s)).normalize_or(Vec3::Y).to_array();
                            let (joints, weights) = mix_skin(a.joints[from], a.weights[from], a.joints[to], a.weights[to], s);
                            o.push(mix(a.positions[from], a.positions[to], s), normal, mix(a.uvs[from], a.uvs[to], s), joints, weights)
                        }));
                    }
                }
                for k in 1..poly.len().saturating_sub(1) {
                    o.indices.extend([poly[0], poly[k], poly[k + 1]]);
                }
                for i in 0..poly.len() {
                    edges.push((m, poly[i], poly[(i + 1) % poly.len()]));
                }
            }
        }
        // the rim: kept edges with no reverse kept, that weren't a border before, once each, in order
        let place = |m: usize, v: u32| key(out[m].positions[v as usize]);
        let kept: HashSet<(Key, Key)> = edges.iter().map(|&(m, a, b)| (place(m, a), place(m, b))).collect();
        let mut taken: HashSet<(Key, Key)> = HashSet::new();
        // (from, to, mesh, the from vertex)
        let mut open: Vec<(Key, Key, usize, u32)> = vec![];
        for &(m, a, b) in &edges {
            let e = (place(m, a), place(m, b));
            let border = was.contains(&e) && !was.contains(&(e.1, e.0));
            if e.0 == e.1 || kept.contains(&(e.1, e.0)) || border || !taken.insert(e) {
                continue;
            }
            open.push((e.0, e.1, m, a));
        }
        // the loops: from each rim edge not yet walked, along the edge that starts where the last one ends
        let mut next: HashMap<Key, usize> = HashMap::new();
        for (i, e) in open.iter().enumerate() {
            next.entry(e.0).or_insert(i);
        }
        let mut walked = vec![false; open.len()];
        let mut loops: Vec<Vec<usize>> = vec![];
        for start in 0..open.len() {
            if walked[start] {
                continue;
            }
            walked[start] = true;
            let (mut chain, mut at) = (vec![start], start);
            let closed = loop {
                let Some(&n) = next.get(&open[at].1) else { break false };
                if n == start {
                    break true;
                }
                if walked[n] {
                    break false;
                }
                walked[n] = true;
                chain.push(n);
                at = n;
            };
            if closed && chain.len() >= 3 {
                loops.push(chain);
            }
        }
        // the caps
        for chain in &loops {
            let mut count = vec![0usize; out.len()];
            for &i in chain {
                count[open[i].2] += 1;
            }
            let m = (0..out.len()).rev().max_by_key(|&k| count[k]).unwrap_or(0);
            // (each rim point: its place and skin, and its uv where it is the cap's mesh's own)
            let rim: Vec<([f32; 3], [u16; 4], [f32; 4], Option<[f32; 2]>)> = chain.iter().map(|&i| {
                let (k, v) = (open[i].2, open[i].3 as usize);
                let o = &out[k];
                (o.positions[v], o.joints[v], o.weights[v], (k == m).then(|| o.uvs[v]))
            }).collect();
            let points: Vec<Vec3> = rim.iter().map(|r| Vec3::from(r.0)).collect();
            let n = points.len();
            let centre = points.iter().copied().sum::<Vec3>() / n as f32;
            // (the fan's own normal: each triangle from the next rim point to this one to the hub)
            let normal = (0..n).map(|k| {
                let (a, b) = (points[(k + 1) % n], points[k]);
                (b - a).cross(centre - a)
            }).sum::<Vec3>().normalize_or(Vec3::Y).to_array();
            let uvs: Vec<[f32; 2]> = rim.iter().filter_map(|r| r.3).collect();
            let uv = middle_uv(&uvs);
            let hub_skin = heaviest(rim.iter().flat_map(|r| r.1.into_iter().zip(r.2)));
            let o = &mut out[m];
            let ring: Vec<u32> = rim.iter().map(|r| o.push(r.0, normal, uv, r.1, r.2)).collect();
            let hub = o.push(centre.to_array(), normal, uv, hub_skin.0, hub_skin.1);
            for k in 0..ring.len() {
                o.indices.extend([ring[(k + 1) % ring.len()], ring[k], hub]);
            }
        }
        (out, loops.len())
    }

    /// The meshes cut and the meshes as they were, for putting them back.
    pub struct Filter {
        /// the body whose meshes are cut (its root entity)
        root: Option<Entity>,
        /// per cut mesh: its handle and the mesh before
        cut: Vec<(Handle<Mesh>, Mesh)>,
        /// BF_FIRST_PERSON_HEADLESS=1 (a test hook): the controlled character's head is cut out in the third person too,
        /// to look at the cut from outside
        always: bool,
    }

    impl Default for Filter {
        /// Nothing cut; the hook read.
        fn default() -> Self {
            Filter { root: None, cut: vec![], always: std::env::var("BF_FIRST_PERSON_HEADLESS").is_ok_and(|v| v.trim() == "1") }
        }
    }

    /// After the camera and the guns have been placed: the view's state for the next frame and its mesh cut. While the
    /// character is seen from its eyes and the camera is within `BODY_OUT` of them: the character keeps its `Raise` (its
    /// `at` cleared, for its next step to set), its aimed stance (`Player::fp_ready`; not while a cutscene holds or walks
    /// it: its script's start holds it some seconds before the cutscene's camera is the view, and the raised stance would
    /// show through them), the shots' rule for a body in the way (`Player::view_near`, `body_ahead`), and its meshes
    /// cut (`cut`); at any other time (the view off or suspended, control passed to another character, or a new body)
    /// none of them, the meshes put back whole. Every other character has none.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(mut fp: ResMut<FirstPerson>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, children: Query<&Children>,
                 skins: Query<&Mesh3d, With<SkinnedMesh>>, mut meshes: ResMut<Assets<Mesh>>) {
        let root = player.loaded.as_ref().map(|l| l.root);
        let body = fp.seen && near_eyes(&player);
        let wanted = if body || (fp.headless.always && !player.dead) { root } else { None };
        player.fp_ready = body && fp.ready && !player.held && player.script_walk.is_empty();
        if body {
            player.fp_body.get_or_insert_with(Raise::default).at = None;
        } else {
            player.fp_body = None;
        }
        for u in squad.0.iter_mut() {
            (u.fp_ready, u.view_near, u.fp_body) = (false, None, None);
        }
        // (and the shots' rule: they leave the eye when a wall or a body is nearer than the hand's muzzle)
        player.view_near = body.then(|| {
            let (eye, turn) = camera::view(&player);
            body_ahead(&player, &squad, eye, turn * camera::crosshair_local(&player), BODY_LOOK).unwrap_or(f32::INFINITY)
        });
        if fp.headless.root == wanted {
            return;
        }
        // (the body that was cut is whole again; a body that's gone leaves nothing to restore)
        if fp.headless.root.is_some() && std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
            println!("t={:.2} first person body: the head put back, the camera {:.3} m out from the eyes", player.sim_time, camera::boom_now(&player));
        }
        for (handle, original) in fp.headless.cut.drain(..) {
            if let Some(mesh) = meshes.get_mut(&handle) {
                *mesh = original;
            }
        }
        fp.headless.root = None;
        let (Some(root), Some(l)) = (wanted, player.loaded.as_ref()) else { return };
        // (each mesh once: the character's see-through copies share theirs)
        let mut handles: Vec<Handle<Mesh>> = vec![];
        for e in children.iter_descendants(root) {
            if let Ok(handle) = skins.get(e) {
                if !handles.contains(&handle.0) {
                    handles.push(handle.0.clone());
                }
            }
        }
        let mut src = vec![];
        let mut kept = vec![];
        for handle in handles {
            let Some(mesh) = meshes.get(&handle) else { continue };
            let Some(a) = Arrays::of(mesh) else { continue };
            src.push(a);
            kept.push((handle, mesh.clone()));
        }
        let (now, caps) = cut(&src, &head_bones(&l.model));
        let triangles = (now.iter().map(|a| a.indices.len() / 3).sum::<usize>(), src.iter().map(|a| a.indices.len() / 3).sum::<usize>());
        for ((handle, _), a) in kept.iter().zip(now) {
            if let Some(mesh) = meshes.get_mut(handle) {
                a.write(mesh);
            }
        }
        if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
            println!("t={:.2} first person body: {} triangles of {} after the head's cut and its {caps} caps, {} meshes, the camera {:.3} m out from \
                      the eyes", player.sim_time, triangles.0, triangles.1, kept.len(), camera::boom_now(&player));
        }
        fp.headless = Filter { root: Some(root), cut: kept, always: fp.headless.always };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A heavy gun's off hand is on its handle (`on_handle`): with the hand's SUPPORT_HAND, its support point lands on the
    /// gun's FOREGRIP slid `HANDLE_INWARD` along the bar toward the barrel (`handle_grip`) and its frame is the FOREGRIP's
    /// (the hand's turn from them, not from the clip); without one, its wrist is moved there with its turn kept; and a
    /// rifle's (weapon-type 1) or a gun with no FOREGRIP keeps the clip's.
    #[test]
    fn a_heavy_guns_off_hand_is_on_its_handle() {
        let gun_with = |weapon_type: i64, foregrip: Option<Hardpoint>| HeldWeapon {
            def: WeaponDef { weapon_type, ..default() }, stance: 0, entity: Entity::PLACEHOLDER, spinners: vec![], light: Entity::PLACEHOLDER,
            data_light: false, flash: Entity::PLACEHOLDER, muzzle: Hardpoint { point: Vec3::new(0.0, 0.05, -0.3), rot: Quat::IDENTITY }, shell: None,
            fire_dir: Vec3::NEG_Z, grip: Vec3::new(0.04, -0.05, 0.78), foregrip, left: false, in_hand: None, stow: [None; 3], second_hand: None, empty: false,
        };
        // (the Minigun's handle, 0.42 m left of its barrel, and Tex's left hand's support point)
        let fore = Hardpoint { point: Vec3::new(-0.416, 0.023, 0.123), rot: Quat::from_rotation_y(0.7) * Quat::from_rotation_x(-0.4) };
        let support = Hardpoint { point: Vec3::new(0.08, -0.02, 0.01), rot: Quat::from_rotation_z(1.2) };
        let gun = Mat4::from_rotation_translation(Quat::from_rotation_y(0.3), Vec3::new(0.2, 1.2, -0.4));
        let clip = Mat4::from_rotation_translation(Quat::from_rotation_x(0.5), Vec3::new(-0.3, 1.0, -0.6));
        let heavy = gun_with(HANDLE_CLASS, Some(fore));
        assert!(holds_handle(&heavy));
        // (the grip is `HANDLE_INWARD` in from the FOREGRIP, square to the barrel, toward its line: +x for this gun)
        let grip = handle_grip(&heavy, fore, HANDLE_INWARD);
        let (barrel, slid) = ((heavy.muzzle.point - heavy.grip).normalize(), grip.point - fore.point);
        assert!((slid.length() - HANDLE_INWARD).abs() < 1e-5 && slid.dot(barrel).abs() < 1e-5, "slid HANDLE_INWARD square to the barrel");
        let line = |p: Vec3| reach::distance_to_segment(p, heavy.grip, heavy.muzzle.point + barrel * 5.0);
        assert!((line(fore.point) - line(grip.point) - HANDLE_INWARD).abs() < 1e-3, "toward the barrel's line");
        assert_eq!(grip.rot, fore.rot, "its frame the handle's");
        assert_eq!(handle_grip(&heavy, fore, 0.0).point, fore.point, "none without the offset");
        assert!(line(handle_grip(&heavy, fore, 9.0).point) < 1e-3, "never past the barrel's line");
        let held = on_handle(&heavy, &gun, clip, Some(support), HANDLE_INWARD);
        assert!(held.transform_point3(support.point).distance(gun.transform_point3(grip.point)) < 1e-5, "the support point on the handle");
        let (_, hand_turn, _) = held.to_scale_rotation_translation();
        let (_, gun_turn, _) = gun.to_scale_rotation_translation();
        assert!((hand_turn * support.rot).angle_between(gun_turn * grip.rot) < 1e-4, "the hand's frame the handle's");
        let bare = on_handle(&heavy, &gun, clip, None, HANDLE_INWARD);
        assert!(place_of(&bare).distance(gun.transform_point3(grip.point)) < 1e-5, "the wrist on the handle");
        assert!(turn_of(&bare).angle_between(turn_of(&clip)) < 1e-5, "its turn kept");
        for other in [gun_with(1, Some(fore)), gun_with(HANDLE_CLASS, None)] {
            assert!(!holds_handle(&other));
            assert_eq!(on_handle(&other, &gun, clip, Some(support), HANDLE_INWARD), clip, "the clip's hold");
        }
    }

    /// The arms' move (`offset_of`): ahead until the nearer shoulder is `behind` behind the eyes, at most `ahead`, and up
    /// until the gun hand's wrist is `under` under them, never down (a wrist already high enough) nor back (a shoulder
    /// already near the eyes); carried, turned forward about the shoulders' middle until the wrist is `reach` ahead of the
    /// eyes, at most `turn` and short of the barrel pointing less than `low` under level (`stance_turn`), and ready never
    /// turned. The numbers are Tex's ready idle's on the test map (BF_FIRST_PERSON_LOG): his wrist 0.57 m under his eyes,
    /// his shoulders 0.29 and 0.16 m behind them.
    #[test]
    fn the_arms_move_up_and_ahead_short_of_the_shoulders() {
        let s = Shift { under: [0.3, 0.25], behind: 0.05, ahead: 0.3, reach: 0.3, turn: 0.6, low: 0.05 };
        let eye = Vec3::new(0.0, 2.0, -0.2);
        // (a barrel pointing ahead and 60 degrees down)
        let down = Vec3::new(0.0, -60f32.to_radians().sin(), -60f32.to_radians().cos());
        let at = Places {
            eye, wrist: Vec3::new(0.24, 1.43, -0.09), shoulders: [Vec3::new(0.22, 1.79, 0.09), Vec3::new(-0.22, 1.76, -0.04)], barrel: down,
        };
        let turn = stance_turn(&at, &s);
        let ready = offset_of(&at, 1, turn, &s);
        assert_eq!(ready.turn, 0.0, "the ready gun isn't turned");
        assert!((ready.by - Vec3::new(0.0, 0.32, -0.11)).length() < 1e-5, "up 0.32 and ahead 0.11: {ready:?}");
        // (carried: turned until the wrist is `reach` ahead of the eyes, its height then brought to `under`; this wrist
        // hangs 0.36 m from the shoulders' middle, so 0.3 m out is past `turn`, which then holds)
        assert!((turn - s.turn).abs() < 1e-6, "at most `turn`: {turn}");
        let s = Shift { reach: 0.2, turn: 1.0, ..s };
        let turn = stance_turn(&at, &s);
        let carried = offset_of(&at, 0, turn, &s);
        assert!(carried.turn > 0.0 && carried.turn < s.turn, "turned: {carried:?}");
        let moved = carried.matrix(at.pivot()).transform_point3(at.wrist);
        assert!(eye.z - moved.z >= s.reach - 1e-4 && eye.z - moved.z < s.reach + 0.01, "the wrist out to `reach`: {moved}");
        assert!((eye.y - moved.y - s.under[0]).abs() < 1e-4, "`under` the eyes: {moved}");
        // (a barrel 10 degrees under level is turned at most to `low` under it, short of the reach)
        let level = Places { barrel: Vec3::new(0.0, -10f32.to_radians().sin(), -10f32.to_radians().cos()), ..at };
        let low = stance_turn(&level, &s);
        let pitched = (Quat::from_rotation_x(low) * level.barrel).y.asin();
        assert!(low > 0.0 && low < turn && pitched <= -s.low && pitched > -s.low - 0.02, "lowered: {low} {pitched}");
        assert_eq!(stance_turn(&Places { barrel: Vec3::NEG_Z, ..at }, &s), 0.0, "a level barrel isn't turned");
        // (the wrist already high and out, a shoulder at the eyes' plane: no move; one far behind: at most `ahead`)
        let high = Places { wrist: Vec3::new(0.1, 1.85, -0.5), shoulders: [Vec3::new(0.1, 1.8, -0.2), at.shoulders[1]], ..at };
        assert_eq!(stance_turn(&high, &s), 0.0, "out already: no turn");
        assert_eq!(offset_of(&high, 0, 0.0, &s), Offset::default());
        let far = Places { shoulders: [Vec3::new(0.1, 1.8, 0.9), Vec3::new(-0.1, 1.8, 0.9)], ..high };
        assert!((offset_of(&far, 1, 0.0, &s).by.z + s.ahead).abs() < 1e-6, "at most `ahead`");
    }

    /// The view's turn follows the stance's poses alone (`is_pose`): the locomotion's clips carried and ready, the crouch's
    /// loops and a special set's; not the crouch's way down and up, a dodge, a dive or another clip (a jump's). The clip
    /// numbers are made up: a stance with its carry and ready idles and runs, its crouch and its side steps.
    #[test]
    fn the_turn_follows_the_stances_poses() {
        let loco = |idle, run| Locomotion { idle: Some(idle), run: Some(run), dodge_left: Some(90), dodge_right: Some(91), ..Default::default() };
        let set = SlotClips {
            carry: loco(1, 2), rp: loco(3, 4), stand2crouch: Some(5), crouch_idle: Some(6), crouch2stand: Some(7), cr_walk: Some(8),
            cr_side: [Some(9), None, None, None], rp_side: [Some(10), None, None, None], side_run: [Some(11), None, None, None],
            rp_side_run: [Some(12), None, None, None], dive: Some(13), ..Default::default()
        };
        let special = SpecialClips { loco: loco(20, 21), side: [Some(22), None, None, None], jump_launch: Some(23), ..Default::default() };
        for clip in [1, 2, 3, 4, 6, 8, 9, 10, 11, 12] {
            assert!(is_pose(&set, None, clip), "clip {clip}: one of the stance's poses");
        }
        for clip in [5, 7, 13, 90, 91, 23, 40] {
            assert!(!is_pose(&set, Some(&special), clip), "clip {clip}: no pose");
        }
        assert!(is_pose(&set, Some(&special), 20) && is_pose(&set, Some(&special), 22), "a special set's");
        assert!(!is_pose(&set, None, 20), "without the special set");
    }

    /// A tube up y from 0 to 2 (8 sides, 0.1 m across), a ring at y = 0, 1 and 2 with a uv seam (each ring's last vertex
    /// is its first again), its outward side counter-clockwise; the rings skinned 0 (the body's bone), 0.3 of the way to
    /// bone 1 (the head's) and all of it, so half the weight is on the head 2/7 of the way from the middle ring to the top:
    /// at y = 1 + 2/7. `split` puts the sides from 4 on in a second mesh (with its own copies of the rings).
    fn neck(split: bool) -> Vec<headless::Arrays> {
        let n = 8usize;
        let mut meshes = vec![headless::Arrays::default(); if split { 2 } else { 1 }];
        for (m, a) in meshes.iter_mut().enumerate() {
            for (y, head) in [(0.0f32, 0.0f32), (1.0, 0.3), (2.0, 1.0)] {
                for k in 0..=n {
                    let th = (k % n) as f32 / n as f32 * std::f32::consts::TAU;
                    a.positions.push([th.cos() * 0.1, y, th.sin() * 0.1]);
                    a.normals.push([th.cos(), 0.0, th.sin()]);
                    a.uvs.push([k as f32 / n as f32, y / 2.0]);
                    a.joints.push([0, 1, 0, 0]);
                    a.weights.push([1.0 - head, head, 0.0, 0.0]);
                }
            }
            for ring in 0..2u32 {
                for k in 0..n as u32 {
                    if split && (k >= 4) != (m == 1) {
                        continue;
                    }
                    let row = (n + 1) as u32;
                    let (a0, a1, b0, b1) = (ring * row + k, ring * row + k + 1, (ring + 1) * row + k, (ring + 1) * row + k + 1);
                    a.indices.extend([a0, b0, b1, a0, b1, a1]);
                }
            }
        }
        meshes
    }

    /// Every directed edge of some meshes' triangles, by place (to 1e-4 m), across them all.
    fn edges_of(meshes: &[headless::Arrays]) -> Vec<([i32; 3], [i32; 3])> {
        let key = |p: [f32; 3]| p.map(|x| (x * 1e4).round() as i32);
        let mut edges = vec![];
        for a in meshes {
            for t in a.indices.chunks_exact(3) {
                for i in 0..3 {
                    edges.push((key(a.positions[t[i] as usize]), key(a.positions[t[(i + 1) % 3] as usize])));
                }
            }
        }
        edges
    }

    /// The head's cut across a tube: nothing of it is left past the line where the head has half the weight, the cut is
    /// closed (every edge but the tube's own open bottom has its reverse, by place), the cap lies on the line, faces up
    /// (out of the body, toward the head that was) and is one fan of 16 triangles (the line crosses the 8 sides and the 8
    /// diagonals), and the cut's new points are skinned half to the head.
    #[test]
    fn the_head_is_cut_clean_and_capped() {
        let cut_y = 1.0 + 2.0 / 7.0;
        let (out, caps) = headless::cut(&neck(false), &[false, true]);
        assert_eq!(caps, 1);
        let a = &out[0];
        assert!(a.positions.iter().all(|p| p[1] <= cut_y + 1e-5), "nothing of the head");
        assert!(a.indices.iter().all(|&i| (i as usize) < a.positions.len()));
        let edges = edges_of(&out);
        let all: std::collections::HashSet<_> = edges.iter().copied().collect();
        assert!(edges.iter().filter(|(p, q)| p[1] != 0 || q[1] != 0).all(|(p, q)| all.contains(&(*q, *p))), "the cut is closed");
        let mut fan = 0;
        for t in a.indices.chunks_exact(3) {
            let p = |i: u32| Vec3::from(a.positions[i as usize]);
            if t.iter().all(|&i| (a.positions[i as usize][1] - cut_y).abs() < 1e-5) {
                let normal = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
                assert!(normal.y > 0.0, "the cap faces up");
                fan += 1;
            }
        }
        assert_eq!(fan, 16);
        // (a point on the line between the middle ring and the top: half its weight on bone 1)
        let on_line = (0..a.positions.len()).find(|&v| (a.positions[v][1] - cut_y).abs() < 1e-5).unwrap();
        let head: f32 = a.joints[on_line].iter().zip(a.weights[on_line]).filter(|(&j, _)| j == 1).map(|(_, w)| w).sum();
        assert!((head - 0.5).abs() < 1e-4, "half on the head: {head}");
    }

    /// The same neck in two meshes: the cut's rim runs through both, and its one cap, in one of them, still closes it.
    #[test]
    fn a_rim_across_two_meshes_is_capped_once() {
        let (out, caps) = headless::cut(&neck(true), &[false, true]);
        assert_eq!(caps, 1);
        let edges = edges_of(&out);
        let all: std::collections::HashSet<_> = edges.iter().copied().collect();
        assert!(edges.iter().filter(|(p, q)| p[1] != 0 || q[1] != 0).all(|(p, q)| all.contains(&(*q, *p))), "closed across the meshes");
        let fans: Vec<usize> = out.iter().map(|a| a.indices.chunks_exact(3)
            .filter(|t| t.iter().all(|&i| (a.positions[i as usize][1] - (1.0 + 2.0 / 7.0)).abs() < 1e-5)).count()).collect();
        assert_eq!(fans.iter().sum::<usize>(), 16);
        assert!(fans.contains(&16), "the whole cap in one mesh: {fans:?}");
    }

    /// A triangle wholly the head's goes, one wholly the body's stays as it was, and a mesh's own open border (a lone
    /// triangle's) gets no cap.
    #[test]
    fn the_cut_keeps_the_bodys_triangles() {
        let mut a = headless::Arrays::default();
        for (x, y, head) in [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 2.0, 1.0), (1.0, 2.0, 1.0), (0.0, 3.0, 1.0)] {
            a.push([x, y, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0], [0, 1, 0, 0], [1.0 - head, head, 0.0, 0.0]);
        }
        a.indices = vec![0, 1, 2, 3, 4, 5];
        let (out, caps) = headless::cut(&[a], &[false, true]);
        assert_eq!(out[0].indices, vec![0, 1, 2], "only the body's triangle, as it was");
        assert_eq!(out[0].positions.len(), 3);
        assert_eq!(caps, 0);
    }

    /// Two vertices' skins mixed: by bone, the four heaviest, heavier first, scaled to 1.
    #[test]
    fn skins_are_mixed_by_bone() {
        let (j, w) = headless::mix_skin([1, 2, 0, 0], [0.6, 0.4, 0.0, 0.0], [2, 3, 0, 0], [0.5, 0.5, 0.0, 0.0], 0.5);
        assert_eq!(j, [2, 1, 3, 0]);
        for (got, want) in w.iter().zip([0.45, 0.3, 0.25, 0.0]) {
            assert!((got - want).abs() < 1e-6, "{w:?}");
        }
        // (five bones: the lightest dropped, the rest scaled up to 1)
        let (j, w) = headless::heaviest([(5, 0.1), (4, 0.2), (3, 0.3), (2, 0.15), (1, 0.25)].into_iter());
        assert_eq!(j, [3, 1, 4, 2]);
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-6);
    }

    /// The hooks' times: `<s>,<s>...` read in order, what isn't a number left out.
    #[test]
    fn hook_times_are_read() {
        std::env::set_var("BF_FP_TEST_TIMES", "1.5, 3,x,4.25");
        assert_eq!(times("BF_FP_TEST_TIMES"), vec![1.5, 3.0, 4.25]);
        std::env::remove_var("BF_FP_TEST_TIMES");
        assert!(times("BF_FP_TEST_TIMES_NONE").is_empty());
    }
}
