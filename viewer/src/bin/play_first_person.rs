//! The first-person view (#268, **demo-own**: Brute Force is third-person and has no first-person
//! camera, the follow camera of play_camera.rs stays the default and the faithful view). The product
//! owner's option, toggled in play with P: the camera sits at the controlled character's eyes and
//! turns with the aim the demo already has, in one of two bodies the owner can compare
//! (viewer/docs/play/first-person.md):
//!
//!  - **`gun`**: the body is out of the picture (hidden as the follow camera hides it close to the
//!    camera and in the scope, `FirstPerson::hides_body`) and the game's own gun model hangs in front of
//!    the camera in the lower right quarter of the picture (`FRAMES`: a place, a length and a toe-in for
//!    each class of gun, the gun scaled to its class's length), its barrel aimed at the crosshair's ray and
//!    moved by procedural motion only: a kick back and up with each shot, a bob while walking, a lag
//!    behind the turn, a dip for a reload and for what takes the hand off the gun (a switch, a throw, an
//!    item, a pickup), a rise as it comes into view, a draw back from a wall (`viewmodel`). No hand, no
//!    authored clip.
//!  - **`arms`**: the character's own third-person arms and gun with their real animations (the fire,
//!    reload, throw and switch clips), the head and the rest of the body left out of the picture (the
//!    forearms and hands are all that stay: `arms`, each arm cut across at the elbow and closed with a
//!    cap). The gun is kept raised in its ready pose whatever the character does (`Player::fp_ready`), and
//!    the camera is put where the gun hand's grip lands in the lower right of the picture (`Source::Hand`,
//!    `ARMS_GRIP`): from the head, or the game's own scope camera, the carried poses' hands and gun hang
//!    below or beside the picture.
//!
//! **The eyes** (`FirstPerson::begin`): in the gun view the game's head pivot (char+0x48c, the follow
//! camera's own: over the root node, the feet + the head bone's height, x 0.7 kneeling, no bob) lifted and
//! moved ahead a little, kept off a wall (`Source::Pivot`); in the arms view over the pelvis where the gun
//! hand's grip lands at `ARMS_GRIP` (`Source::Hand`). The head's `los` hardpoint (`Source::Los`) and the
//! game's scope camera (`Source::Scope`) are two more (BF_FIRST_PERSON_EYE). The follow camera's rig carries the camera
//! there with its boom run in to nothing (play_camera.rs `Eye`), so the view eases in and out by the
//! game's own ease, and the crosshair, the aim, the shots, the throws and the lock box see the camera
//! where the eyes are and change nothing of their own.
//!
//! **The rules** (the product owner's: "pick and document", #268):
//!  - P turns the view on and off, F7 changes the body (and turns the view on). They act in play,
//!    never in the map editor's edit mode (P is the scenery tool's there; on the test map the scenery
//!    menu opens on `\` in play, play_editor.rs `open_tools`), and not under a menu or a stopped clock.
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
//! held off. In `gun` the whole body is out of the picture (from `BODY_OUT` m of the head on the way in
//! and out); in `arms` the triangles the forearms and hands don't own are cut out of the meshes
//! (`arms`). No body shadow in `gun`: a hidden body casts none, and the view-model's gun is kept out of
//! the shadow pass. In `arms` the arms and the gun are the body's meshes and cast theirs as it does.
//!
//! **The shots** leave the view-model's muzzle in `gun` (`Player::view_muzzle`, play.rs `step_player`):
//! toward what the crosshair is on, as always, so the tracer starts where the flash is; in `arms` the
//! muzzle of the gun in the hand, as in the third person. In both they leave the eye instead, at most
//! 0.3 m along the crosshair's ray as in the scope, when what the crosshair is on (a wall, the ground at the
//! feet, a locked character) or another character's body is nearer than the muzzle, which is 0.8-1.2 m
//! ahead of the eye (`shot_origin`, `body_ahead`, `Player::view_near`).
//!
//! Test hooks: `BF_FIRST_PERSON=gun|arms` starts in the view; `BF_TEST_FIRST_PERSON=<s>[,<s>...]` presses
//! P at those times of the controlled character's clock and `BF_TEST_FIRST_PERSON_BODY=<s>[,<s>...]` F7;
//! `BF_FIRST_PERSON_EYE=pivot|los|scope|hand` and `BF_FIRST_PERSON_ARMS=clavicle|upper|forearm` pick the
//! eyes and the arms' cut; `BF_FIRST_PERSON_FRAME`, `BF_FIRST_PERSON_AIM` and `BF_FIRST_PERSON_ARMS_GRIP` set
//! the gun's framing, the distance it is aimed at and where the hand is framed, `BF_FIRST_PERSON_ARMS_HAND`
//! how fast the eyes follow it; `BF_FIRST_PERSON_READY=0` leaves the arms' gun as the character carries it; `BF_FIRST_PERSON_LOG=1` prints each change of state,
//! each gun's fit and the eyes and the gun twice a second.

use std::collections::HashMap;

use bevy::{
    pbr::NotShadowCaster,
    render::mesh::{skinning::SkinnedMesh, Indices, VertexAttributeValues},
};
use bf_viewer::bf::hash::h;
use bf_viewer::bf::weapon::WeaponModel;

use super::*;

/// P turns the view on and off in play. **Moves to the action layer with #456** (the input epic
/// #455: an action's binding, with the pad's): bound to the key directly for now, as the demo's
/// other keys are. In a test session P is also the scenery tool's registry key (play_editor.rs
/// `TOOLS`); there it opens in edit mode only, and in play on `\` (`editor::SCENERY_PLAY_KEY`).
pub const KEY: KeyCode = KeyCode::KeyP;
/// The body of the view, `gun` or `arms`, changed in play (and the view turned on). A key no other of
/// the demo's reads. (#456 as above.)
pub const BODY_KEY: KeyCode = KeyCode::F7;

/// The near plane while the camera is at the eyes (m): the follow camera's is 0.1 (the levels'
/// clip-plane-near, play_camera.rs `NEAR`); the view-model's stock and the arms come closer than that
/// to the eyes. The projection is reverse-z with no far plane, so a closer one costs no precision.
/// The demo's choice.
const NEAR: f32 = 0.03;

/// The eyes (`Source::Pivot`, the default): the game's head pivot (char+0x48c, the follow camera's
/// own, `camera::pivot_with`: over the character's root, its feet + the head bone's height measured at
/// spawn, x 0.7 kneeling) with no bob and no turn of the head's, lifted EYE_UP and moved EYE_AHEAD along
/// the aim's heading. The pivot is the head bone's origin, the base of the skull; the eyes are a little
/// over and ahead of it (the head's `los` hardpoint, h_0b51deb8, which only the AI reads, is 0.07 m over
/// the origin and 0.14 ahead for Tex, 0.09 and 0.12 for Flint, 0.07 and 0.11 for Hawk, 0.01 and 0.18 for
/// Brutus: todo/268 leads 1.3). The demo's choice: the leads' numbers for the three, rounded.
const EYE_UP: f32 = 0.07;
const EYE_AHEAD: f32 = 0.15;
/// How far short of a wall along the aim's heading the eyes are kept (m): a ray from the pivot's
/// along the heading, and the eyes' distance ahead held to what it leaves less this (the pre-#126
/// scope eye's guard, `camera_pose`'s EYE_CLEARANCE 0.25). The body's collision radius is 0.4 m, so
/// the pivot's own offset never meets it, but the `los` eye reaches 0.76 m (Brutus's head) and more
/// at a run.
const EYE_CLEARANCE: f32 = 0.25;
/// The time constant of the crouch's share of the head's height (s): the pivot goes to 0.7 of it with
/// a kneel at once, and the eyes take a quarter of a second to follow. The demo's choice.
const EYE_CROUCH_TIME: f32 = 0.10;
/// `Source::Los`: the eyes' height over the root node is the head's `los` hardpoint's, low-passed with
/// this time constant (s) so the stride's bob (10-15 cm at a run, 22 cm at Brutus's walk,
/// todo/268 leads 4.2) doesn't shake the camera; ahead of the root it is the idle's `los` and
/// the aim's heading, so the head's turn doesn't swing it. The demo's choice.
const LOS_FILTER: f32 = 0.10;

/// How a class of gun is held and drawn (`WeaponDef::weapon_type`: 0 a pistol, 1 a rifle, 2 a cannon): where
/// its grip is in the camera's space (m: right, up, ahead as -z), the length it is drawn at (m, from its
/// stock to its muzzle) and how far its barrel is turned in (degrees). A gun longer than its class's length
/// is scaled down to it, one shorter up to at most `SCALE_MAX` of its own size, so the Minigun (1.1 m and
/// a hand's width of receiver) and the Jax-iC (1.5 m) fill no more of the picture than a rifle does. The
/// demo's choice, **a guess tuned by eye** at the game's 55.4 degrees down (BF_FIRST_PERSON_FRAME overrides
/// it, `<class>=<x>,<y>,<z>,<length>,<toe>`): the gun in the lower right quarter of the picture, its long
/// axis running forward and a little inward to the crosshair, its barrel in view, a third of the
/// picture's height or less (todo/268 round 2: the first try drew the guns upright and large). The rifle's
/// grip started from the leads' offset, the grip of the game's own hold seen from its scope camera (about
/// 0.25 m right, 0.2-0.3 down, 0.5 ahead, todo/268 leads 4.4). The left hand's (Tex's second gun, the
/// Kingman class's left-side gun) is its mirror.
#[derive(Clone, Copy, Debug)]
struct Frame {
    grip: Vec3,
    length: f32,
    /// how far the barrel is turned in toward the middle of the picture on top of its aim at the crosshair
    /// (degrees): it shows the gun's side
    toe: f32,
}

const FRAMES: [Frame; 3] = [
    // (the pistols, seen from behind, are a grip and a slide: turned in they show a side)
    Frame { grip: Vec3::new(0.19, -0.10, -0.42), length: 0.44, toe: 14.0 },
    Frame { grip: Vec3::new(0.26, -0.12, -0.62), length: 0.72, toe: 6.0 },
    Frame { grip: Vec3::new(0.31, -0.17, -0.76), length: 0.80, toe: 10.0 },
];
/// How far a gun is scaled to its class's length (`Frame::length`): never below SCALE_MIN of its size or
/// above SCALE_MAX. The demo's choice.
const SCALE_MIN: f32 = 0.45;
const SCALE_MAX: f32 = 1.15;
/// The grip's move with the gun raised (a shot lately, the right mouse held, a skill holding the gun
/// up): in toward the middle and up, 3 cm each. The demo's choice.
const RAISED_SHIFT: Vec3 = Vec3::new(-0.03, 0.03, 0.0);
/// How far the crosshair's ray the barrel is aimed at (m): the gun points at where the ray is this far
/// from the eyes, so its long axis runs forward and inward to the crosshair (the muzzle is a few tens of
/// centimetres off the ray: the nearer the more it would toe in, and a gun aimed at what the crosshair is
/// on swung up at every near wall). The demo's choice (BF_FIRST_PERSON_AIM overrides it).
const AIM_AT: f32 = 24.0;

/// The kick with a shot (`Player::recoil`, 1 at the shot and falling by exp(-16 t)): back toward the
/// camera, m, and the muzzle's rise, rad. The demo's choice (the third person's kick along the barrel
/// is 4 cm, play.rs `weapon_fx`).
const KICK_BACK: f32 = 0.05;
const KICK_UP: f32 = 0.05;

/// The walk bob: it runs at BOB_HZ.0 + BOB_HZ.1 x the ground speed cycles a second (a cycle is two
/// steps: the squad's clips step 1.6-3 times a second at their run), its amplitude (m: across, up) up to
/// the ground speed BOB_FULL (m/s), 1.5 times that at a sprint. The demo's choice.
const BOB_HZ: (f32, f32) = (0.7, 0.12);
const BOB_AMPLITUDE: Vec2 = Vec2::new(0.008, 0.012);
const BOB_FULL: f32 = 6.0;
/// The breathing at rest: a slow rise and fall, m and Hz. The demo's choice.
const BREATH: (f32, f32) = (0.002, 0.4);
/// The lag behind the turn: the aim's rate of turn (rad/s) times LAG_PER_RATE (s) is how far the gun
/// stays behind it (rad), held to LAG_MAX, and closes by LAG_TIME (s); the same in metres across
/// (LAG_SHIFT m a radian). The demo's choice.
const LAG_PER_RATE: f32 = 0.018;
const LAG_MAX: f32 = 0.08;
const LAG_TIME: f32 = 0.07;
const LAG_SHIFT: f32 = 0.35;

/// The time constant of the raised share (s): the gun moves in toward the middle and up by `RAISED_SHIFT` over
/// about this long when it is raised (a shot lately, the right mouse, a skill). The demo's choice (a guess: it
/// reads as quick without a jump).
const RAISE_TIME: f32 = 0.12;
/// How far along the crosshair's ray from the eye a shot leaves when something is nearer on it than the
/// view-model's muzzle (m): as the scope's (`cam + ray * 0.3`, play.rs `step_player`).
const EYE_SHOT: f32 = 0.3;

/// The gun's dip when the hand is off it (a switch, a throw, an item's use, a pickup's, a skill's
/// toggle, no gun in hand between a switch's drop and grab): where it goes (m) and the muzzle's turn
/// down (rad), and how fast it gets there (the time constant, s). The demo's choice.
const DIP_SHIFT: Vec3 = Vec3::new(0.05, -0.36, 0.10);
const DIP_TURN: f32 = -0.30;
const DIP_TIME: f32 = 0.08;
/// A reload's dip, by the progress of the reload clip: down over RELOAD_DOWN s, held, up over the last
/// RELOAD_UP s; at its deepest the gun is lowered and tipped up and to the left, as the magazine is
/// changed (m and rad). The demo's choice (the clip's own length is the game's: `Loaded::reload_clips`).
const RELOAD_DOWN: f32 = 0.20;
const RELOAD_UP: f32 = 0.25;
const RELOAD_SHIFT: Vec3 = Vec3::new(-0.07, -0.27, 0.08);
const RELOAD_TIP: f32 = 0.30;
const RELOAD_ROLL: f32 = 0.55;
/// The gun comes up from below when the view takes it over (the camera's arrival at the eyes, the
/// end of the scope, a hand-over): over RISE_TIME s from RISE_FROM m low. The demo's choice.
const RISE_TIME: f32 = 0.22;
const RISE_FROM: f32 = 0.30;

/// The gun's clearance from a wall: its length ahead of the eyes and this much more (m) must fit in
/// the room the camera's forward ray leaves, else the gun is drawn back toward the camera by the
/// difference, at most RETRACT_MAX (m), so it doesn't poke through (a wall nearer than the muzzle still
/// is: the shot then leaves the eye, `shot_origin`). It closes by RETRACT_TIME s. The demo's choice.
const WALL_MARGIN: f32 = 0.06;
const RETRACT_MAX: f32 = 0.34;
const RETRACT_TIME: f32 = 0.05;
/// How far the wall test looks (m).
const WALL_LOOK: f32 = 3.0;

/// The gun view takes the body out of the picture while the camera is within this distance (m) of the
/// head on its way in and on its way out, before it is inside the body (the follow camera's own rule hides
/// it only 0.25 m from its pivot, and the camera would show the head's and the chest's insides for a frame
/// or two). The demo's choice.
const BODY_OUT: f32 = 1.0;

/// Where the gun hand's grip is in the camera's space in the arms view (m: right, up, ahead as -z; the
/// left hand's mirrored): `Source::Hand` puts the eyes where the grip of the gun in hand lands here. The demo's
/// choice, tuned by eye on the four characters
/// (BF_FIRST_PERSON_ARMS_GRIP=<x>,<y>,<z> overrides it): the hand in the lower right quarter of the
/// picture with the gun running ahead of it and the forearm coming in from the corner, its elbow behind
/// the camera.
const ARMS_GRIP: Vec3 = Vec3::new(0.19, -0.19, -0.56);
/// How fast the eyes' offset from the pelvis follows the gun hand (the time constant, s): the grip stays in its
/// place in the picture (`ARMS_GRIP`) through the aim's turns and the stance's changes, and a stride's bob, a
/// reload's dip or a throw's swing, which are quicker than this, show as the hand's own motion. The demo's choice,
/// by eye (BF_FIRST_PERSON_ARMS_HAND sets it).
const HAND_TIME: f32 = 0.30;
/// The fastest the eyes' offset from the pelvis follows the gun hand (m/s): a hand that reaches far from the ready
/// pose (a weapon pickup's stoop to the floor, a throw's swing) moves the picture no faster than this, so the
/// camera doesn't lurch with it and the arm is seen to reach. The demo's choice.
const HAND_RATE: f32 = 1.5;

/// How long the glide lasts when the eyes' source changes (F7 between the bodies, s): the camera's place before it is
/// carried into the new one and the difference taken out by a smoothstep over this time, so the eyes don't jump
/// from the head's height to the chest's (or back) in a frame: at 15 fps the first frame's step is a twentieth of
/// the way. The demo's choice.
const SWITCH_TIME: f32 = 0.5;
/// How far ahead of the eye another character's body is looked for when the shots' start is chosen (m): past any
/// muzzle's distance (0.8-1.2 m). The demo's choice.
const BODY_LOOK: f32 = 3.0;
/// How far toward what is nearer than the muzzle (a wall, another character's body) a shot that leaves the eye starts:
/// this share of the way to it, at most `EYE_SHOT`, so the start is on the eye's side with room to spare and not in
/// it (a wall at 0.2 m gets a start 0.1 m ahead of the eye). The demo's choice.
const ORIGIN_SHARE: f32 = 0.5;

/// The log's interval (s of the controlled character's clock).
const LOG_EVERY: f32 = 0.5;

/// The body the view draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// the gun alone, procedurally moved
    Gun,
    /// the character's own arms and gun, animated
    Arms,
}

impl Body {
    /// The hook's name for it (`BF_FIRST_PERSON`), and the log's.
    fn name(self) -> &'static str {
        match self {
            Body::Gun => "gun",
            Body::Arms => "arms",
        }
    }

    /// The other one (F7).
    fn other(self) -> Body {
        match self {
            Body::Gun => Body::Arms,
            Body::Arms => Body::Gun,
        }
    }
}

/// Where the eyes are taken from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// the game's head pivot, lifted and moved ahead a little: no bob (the default of the gun view)
    Pivot,
    /// the head's `los` hardpoint, the AI's eyes (`LOS`), its height low-passed
    Los,
    /// the game's own scope camera, 0.5 m behind a point 0.5 m over the hips (`camera::SCOPE_PIVOT`,
    /// `SCOPE_BOOM`; 0x12887f-0x128ebe: the one first-person-like view the game has): from the head the
    /// hands and the gun of the third person's poses are below the picture, from here they are in the
    /// lower right of it (todo/268 leads 4.3), but only in the poses that hold them out: the carried ones
    /// hang them by the hips
    Scope,
    /// the demo's own, the default of the arms view: the eyes where the gun hand's grip lands at
    /// `ARMS_GRIP` in the camera's space (`grip_now`), whatever the character's size, its gun's hold or the
    /// aim's pitch, so the forearms, hands and gun are in the lower part of the picture
    Hand,
}

impl Source {
    /// BF_FIRST_PERSON_EYE=pivot|los|scope|hand (a test hook: the leads' candidates B, A and C, todo/268
    /// leads 4.1, and the hand's); None leaves it to the body.
    fn from_env() -> Option<Source> {
        match std::env::var("BF_FIRST_PERSON_EYE").ok().map(|v| v.trim().to_ascii_lowercase()).as_deref() {
            Some("pivot") => Some(Source::Pivot),
            Some("los") => Some(Source::Los),
            Some("scope") => Some(Source::Scope),
            Some("hand") => Some(Source::Hand),
            _ => None,
        }
    }

    /// The eyes of a body: the head pivot for the gun alone, the gun hand's for the arms (from the head they
    /// are out of the picture).
    fn of(body: Body) -> Source {
        match body {
            Body::Gun => Source::Pivot,
            Body::Arms => Source::Hand,
        }
    }
}

/// The head's line-of-sight hardpoint, `los` (h_0b51deb8, recovered by hashing: todo/268 leads 1.3): a
/// point and a frame on every head part, in the head bone's frame, which the AI's field-of-view test
/// takes its look from (0x3d300). The squad's four have one.
const LOS: u32 = 0x0B51_DEB8;

/// A gun the view-model holds: its weapon entity (re-parented under the camera's rig), which weapon
/// of the character it is, which hand, and the meshes under it given `NotShadowCaster` for it (the
/// body that would cast the gun's shadow is hidden; a floating gun's shadow at the player's feet
/// isn't wanted), to take it off again when the gun goes back to the hand.
#[derive(Clone, Debug)]
struct Held {
    gun: Entity,
    weapon: usize,
    left: bool,
    unshadowed: Vec<Entity>,
}

/// A gun's size in its own frame (m): how far its model reaches ahead of its grip along the barrel
/// (its vertices' largest extent that way), which the wall test keeps clear of what's ahead of the
/// camera.
#[derive(Clone, Copy, Debug)]
struct Fit {
    reach: f32,
    /// how far its model reaches behind its grip along the barrel (its stock)
    back: f32,
    /// the gun's up in its own frame (a unit vector)
    up: Vec3,
}

impl Fit {
    /// The scale the gun is drawn at in `frame`: its class's length over its own (`Frame::length`).
    fn scale(&self, frame: &Frame) -> f32 {
        (frame.length / (self.reach + self.back).max(0.05)).clamp(SCALE_MIN, SCALE_MAX)
    }
}

/// The first-person view's state: what is asked for (the keys, the hooks), what is seen this frame,
/// the eyes' filter and the view-model's motion.
#[derive(Resource)]
pub struct FirstPerson {
    /// the view is asked for (P, BF_FIRST_PERSON)
    on: bool,
    /// the body it draws (F7, BF_FIRST_PERSON)
    body: Body,
    /// this frame: the controlled character is seen from its eyes, in this body (`begin`)
    seen: Option<Body>,
    /// the gun-alone view-model is up this frame (`settle`): the body hidden, the camera at the eyes
    /// and not scoped
    shown: bool,
    /// the view was turned off in the gun body and the camera hasn't yet come out of the body (BODY_OUT)
    leaving: bool,
    /// where the eyes are taken from, if a hook says (BF_FIRST_PERSON_EYE); else by the body (`Source::of`)
    source: Option<Source>,
    /// the character the eyes follow (its root entity), the crouch's share of the head's height eased
    /// (`Source::Pivot`) and the height over the feet of the `los` point (`Source::Los`), the scope's
    /// pivot (`Source::Scope`) or the pelvis (`Source::Hand`), filtered: a clip's root height changes with the
    /// clip and a stride bobs it, but the feet's own height (a jump, a fall) is followed at once
    owner: Option<Entity>,
    crouch: f32,
    head_y: f32,
    /// this frame's follow camera is about to be cut (a hand-over, a teleport: `Rig::cut`, which
    /// `camera::update` clears before the view-model is placed), so the aim's jump is no turn of the gun
    cut: bool,
    /// guns the view-model has let go that are still to be dealt with (`flush`): the meshes that were kept
    /// out of the shadow pass of those that go back to a hand, and the guns whose character is gone, which
    /// are despawned (they hang under the camera's rig, not under a body that would take them with it)
    unshadow: Vec<Entity>,
    orphans: Vec<Entity>,
    /// the eyes' source as of the last frame, and whether it changed this frame (`place`); the eyes' place last
    /// frame, the difference a change of source carries into the new place and how long it has been taken out
    /// (`begin`, `SWITCH_TIME`)
    source_seen: Option<Source>,
    switched: bool,
    last_eye: Option<Vec3>,
    glide: Vec3,
    glide_time: f32,
    /// the character whose guns the view-model holds (its root), and the guns held
    holder: Option<Entity>,
    held: Vec<Held>,
    /// the camera's view-model rig (a child of the camera: where the guns are placed in the
    /// camera's space)
    rig: Option<Entity>,
    /// how far ahead of the root node the idle's `los` point is (m, along the heading), for the owner
    los_ahead: f32,
    /// the guns' fits, by weapon definition
    fits: HashMap<u32, Fit>,
    /// the view-model's motion: the bob's phase, the aim's last place, the lag behind the turn (yaw,
    /// pitch), the dip (0 gun up, 1 down), the raised share, the rise from below (0 low, 1 up), the
    /// wall's push back (m)
    phase: f32,
    last_aim: Vec2,
    lag: Vec2,
    dip: f32,
    raised: f32,
    rise: f32,
    retract: f32,
    /// the gun frames (`FRAMES`, or BF_FIRST_PERSON_FRAME's) and the aim's distance (BF_FIRST_PERSON_AIM)
    frames: [Frame; 3],
    aim_at: f32,
    /// the arms view's grip place (`ARMS_GRIP`, or BF_FIRST_PERSON_ARMS_GRIP's) and whether it keeps the
    /// gun raised (`Player::fp_ready`; BF_FIRST_PERSON_READY=0 turns that off)
    arms_grip: Vec3,
    ready: bool,
    /// the offset of the eyes from the pelvis, in the aim's heading, that puts the gun hand's grip at
    /// `ARMS_GRIP`: filtered (`HAND_TIME`, BF_FIRST_PERSON_ARMS_HAND), and kept while no gun is in the hand (a
    /// weapon pickup's release to its grab); None until a gun has been framed
    hand: Option<Vec3>,
    hand_time: f32,
    /// the hooks' presses done, and the log's next time
    presses: (usize, usize),
    log_at: f32,
    /// the arms view's mesh filter
    arms: arms::Filter,
}

/// `FRAMES`, with BF_FIRST_PERSON_FRAME's changes: `<class>=<x>,<y>,<z>,<length>[,<toe>][;...]`, each class
/// 0-2 a grip (right, up, ahead as -z), the length it is drawn at and the toe-in (degrees), for tuning the
/// view-model's framing without a build.
fn frames_from_env() -> [Frame; 3] {
    let mut frames = FRAMES;
    for entry in std::env::var("BF_FIRST_PERSON_FRAME").unwrap_or_default().split(';') {
        let Some((class, values)) = entry.split_once('=') else { continue };
        let v: Vec<f32> = values.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if let (Ok(c), [x, y, z, length, rest @ ..]) = (class.trim().parse::<usize>(), &v[..]) {
            if let Some(f) = frames.get_mut(c) {
                *f = Frame { grip: Vec3::new(*x, *y, *z), length: *length, toe: rest.first().copied().unwrap_or(f.toe) };
            }
        }
    }
    frames
}

/// `ARMS_GRIP`, or BF_FIRST_PERSON_ARMS_GRIP's `<x>,<y>,<z>`.
fn arms_grip_from_env() -> Vec3 {
    let v: Vec<f32> = std::env::var("BF_FIRST_PERSON_ARMS_GRIP").unwrap_or_default().split(',').filter_map(|x| x.trim().parse().ok()).collect();
    match v[..] {
        [x, y, z] => Vec3::new(x, y, z),
        _ => ARMS_GRIP,
    }
}

impl Default for FirstPerson {
    /// Off, the `gun` body; `BF_FIRST_PERSON=gun|arms` turns it on in that body.
    fn default() -> Self {
        let start = std::env::var("BF_FIRST_PERSON").ok().map(|v| v.trim().to_ascii_lowercase());
        let body = if start.as_deref() == Some("arms") { Body::Arms } else { Body::Gun };
        FirstPerson {
            on: matches!(start.as_deref(), Some("gun" | "arms")), body, seen: None, shown: false, leaving: false, source: Source::from_env(), owner: None, crouch: 1.0,
            head_y: 0.0, cut: false, unshadow: vec![], orphans: vec![], source_seen: None, switched: false, last_eye: None, glide: Vec3::ZERO, glide_time: SWITCH_TIME, holder: None, held: vec![], rig: None, los_ahead: 0.0, fits: HashMap::new(), phase: 0.0, last_aim: Vec2::ZERO, lag: Vec2::ZERO, dip: 0.0,
            raised: 0.0, rise: 1.0, retract: 0.0, frames: frames_from_env(), aim_at: std::env::var("BF_FIRST_PERSON_AIM").ok().and_then(|v| v.parse().ok()).unwrap_or(AIM_AT),
            arms_grip: arms_grip_from_env(), ready: std::env::var("BF_FIRST_PERSON_READY").map_or(true, |v| v.trim() != "0"), hand: None,
            hand_time: std::env::var("BF_FIRST_PERSON_ARMS_HAND").ok().and_then(|v| v.parse().ok()).unwrap_or(HAND_TIME),
            presses: (0, 0), log_at: 0.0, arms: arms::Filter::default(),
        }
    }
}

/// The plugin: the guns of a gone body let go (`reap`, in every mode), the keys, before the follow camera
/// places the eyes, the view-model, after the guns have been placed (`update_weapons`) and before the shots'
/// effects (`shot_fx`) are spawned on them, the arms view's mesh cut (`arms::apply`, the same place), and the
/// hooks' count started again with each map (`start_map`).
pub fn plugin(app: &mut App) {
    let playing = in_state(AppState::Playing);
    app.init_resource::<FirstPerson>()
        .add_systems(OnEnter(AppState::Playing), start_map)
        .add_systems(Update, reap.before(follow_camera).run_if(playing.clone()))
        .add_systems(Update, toggle.after(read_input).before(follow_camera).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))))
        .add_systems(Update, viewmodel.after(update_weapons).before(move_tracers).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))))
        .add_systems(Update, arms::apply.after(update_weapons).before(move_tracers).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))));
}

/// The guns of a body that has gone go with it. The gun view-model's weapon entities hang under the camera's
/// rig, not under their character's body, so a body despawned from outside (the map editor's edit mode takes
/// the squad's bodies out of the world, a restart or a respawn makes new ones, a level's end clears the map)
/// would leave them in front of the camera. Runs in every mode, so the edit mode's camera has none.
fn reap(mut commands: Commands, mut fp: ResMut<FirstPerson>, bodies: Query<(), With<Transform>>) {
    fp.flush(&mut commands);
    let Some(holder) = fp.holder else { return };
    if bodies.contains(holder) {
        return;
    }
    for held in fp.held.drain(..) {
        if let Ok(mut gun) = commands.get_entity(held.gun) {
            gun.despawn();
        }
    }
    (fp.holder, fp.shown) = (None, false);
    if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
        println!("first person: the body the guns belonged to is gone, and they with it");
    }
}

/// A map starts (a level, a switch, a restart: `OnEnter(AppState::Playing)`): the characters' clocks start again
/// from 0, so the hooks' times (`BF_TEST_FIRST_PERSON`) count again and the log's next time is the first.
fn start_map(mut fp: ResMut<FirstPerson>) {
    (fp.presses, fp.log_at) = ((0, 0), 0.0);
}

/// The times a hook names (`<s>,<s>...`), in order.
fn times(var: &str) -> Vec<f32> {
    std::env::var(var).ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default()
}

/// The keys and the hooks: P turns the view on and off, F7 changes its body (and turns it on). Not
/// under a menu or a stopped clock (`paused`): the keys of a menu are the menu's. Not in the map
/// editor's edit mode (this system doesn't run there: P is the scenery tool's).
fn toggle(keys: Res<ButtonInput<KeyCode>>, mut fp: ResMut<FirstPerson>, player: Res<Player>) {
    let now = player.sim_time;
    // (the hooks: each time once, in the controlled character's clock, as BF_TEST_JUMP's. Not while paused: a
    // press that falls due then is made when the clock runs)
    let due = |at: &[f32], done: usize| if paused() { 0 } else { at.iter().skip(done).take_while(|&&s| now >= s).count() };
    let (on, body) = (times("BF_TEST_FIRST_PERSON"), times("BF_TEST_FIRST_PERSON_BODY"));
    let (turned, changed) = (due(&on, fp.presses.0), due(&body, fp.presses.1));
    fp.presses = (fp.presses.0 + turned, fp.presses.1 + changed);
    let mut flips = turned + keys.just_pressed(KEY) as usize;
    let mut swaps = changed + keys.just_pressed(BODY_KEY) as usize;
    if paused() {
        (flips, swaps) = (0, 0);
    }
    if flips % 2 == 1 {
        fp.on = !fp.on;
    }
    for _ in 0..swaps {
        fp.body = fp.body.other();
        fp.on = true;
    }
    if flips + swaps > 0 && std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
        println!("t={:.2} first person: {} ({})", now, if fp.on { "on" } else { "off" }, fp.body.name());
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

impl FirstPerson {
    /// The eyes this frame, if the controlled character is seen from them (before the follow camera
    /// places the camera): the view is on and nothing suspends it (`suspended`), and the character has
    /// been posed. `blocked`: another camera is the view. Sets `seen`; eases the crouch's share and
    /// filters the heights. When the eyes' place changes by a change of source (F7 between the bodies: the
    /// heights differ by 0.31 m, the places by about 0.8 m) or the arms view first has a grip to frame, the
    /// camera's place of last frame is carried into the new one and taken out over `SWITCH_TIME` by a
    /// smoothstep, so the view glides and doesn't jump. A new character's cut leaves none.
    pub fn begin(&mut self, p: &Player, game: &Game, blocked: bool, dt: f32) -> Option<camera::Eye> {
        let Some(mut eye) = self.place(p, game, blocked, dt) else {
            (self.glide, self.glide_time, self.last_eye, self.switched) = (Vec3::ZERO, SWITCH_TIME, None, false);
            return None;
        };
        if std::mem::take(&mut self.switched) {
            if let Some(last) = self.last_eye {
                (self.glide, self.glide_time) = (last - eye.at, 0.0);
            }
        }
        self.glide_time = (self.glide_time + dt).min(SWITCH_TIME);
        eye.at += self.glide * (1.0 - smooth(self.glide_time / SWITCH_TIME));
        self.last_eye = Some(eye.at);
        Some(eye)
    }

    /// The eyes' own place this frame (`begin` carries a change of source over it).
    fn place(&mut self, p: &Player, game: &Game, blocked: bool, dt: f32) -> Option<camera::Eye> {
        // (turned off from the gun body: the body stays out of the picture until the camera is out of it)
        self.leaving = !self.on && (self.leaving || self.seen == Some(Body::Gun)) && camera::hides_body_within(p, BODY_OUT);
        self.seen = None;
        self.cut = p.rig.cut;
        let l = p.loaded.as_ref()?;
        if !self.on || suspended(p, blocked).is_some() || p.last_world.is_empty() {
            (self.owner, self.source_seen) = (None, None);
            return None;
        }
        let heading = Vec3::new(-p.cam_yaw.sin(), 0.0, -p.cam_yaw.cos());
        let source = self.source.unwrap_or_else(|| Source::of(self.body));
        // (a new character's eyes, or the same character's from another source: what the filters kept is the
        // other source's, or none, so they start from where the eyes are now)
        let new_body = self.owner != Some(l.root);
        if new_body {
            // (a hand-over cuts the camera: no glide left over from an F7 a moment before)
            (self.glide, self.glide_time) = (Vec3::ZERO, SWITCH_TIME);
        }
        let changed = !new_body && self.source_seen.is_some_and(|s| s != source);
        let fresh = new_body || changed;
        (self.owner, self.source_seen, self.switched) = (Some(l.root), Some(source), changed);
        let k = if fresh { 1.0 } else { 1.0 - (-dt / EYE_CROUCH_TIME).exp() };
        // (the crouch's share, eased: a kneel's pivot is at CROUCH_PIVOT of the height at once)
        let crouch = if camera::crouched(p) { camera::CROUCH_PIVOT } else { 1.0 };
        self.crouch = if fresh { crouch } else { self.crouch + (crouch - self.crouch) * k };
        let (mut at, ahead) = match (source, l.model.hardpoints.get(&LOS)) {
            (Source::Scope, _) => {
                // the scope's rig (camera.rs `params`): over the hips and 0.5 m back along the aim, its height
                // over the feet filtered as the others' (a clip's root-height changes with the clip), kept off
                // a wall behind
                let (hips, feet) = (missile::root_point(p) + Vec3::Y * camera::SCOPE_PIVOT, camera::pivot_with(p, 0.0).y);
                self.head_y = if fresh { hips.y - feet } else { self.head_y + (hips.y - feet - self.head_y) * (1.0 - (-dt / LOS_FILTER).exp()) };
                let pivot = Vec3::new(hips.x, feet + self.head_y, hips.z);
                let back = camera::aim_turn(p) * Vec3::Z;
                let room = ray_hit(pivot, back, camera::SCOPE_BOOM + EYE_CLEARANCE).map_or(camera::SCOPE_BOOM, |t| t - EYE_CLEARANCE);
                self.seen = Some(self.body);
                return Some(camera::Eye { at: pivot + back * room.clamp(0.0, camera::SCOPE_BOOM) });
            }
            (Source::Hand, _) => {
                // the grip of the gun in hand where the pose has it now, put at `ARMS_GRIP` in the camera's space:
                // the eyes are over the pelvis by the difference, in the aim's heading, filtered (the pelvis's height
                // over the feet as the others', so a fall is followed at once). While no gun is in the hand (a weapon
                // pickup's release to its grab) the offset stays as it was, so the eyes don't jump to the head's
                if fresh {
                    self.hand = None;
                }
                let held = l.weapons.get(p.weapon).filter(|w| w.in_hand.is_some());
                let (hips, feet) = (missile::root_point(p), camera::pivot_with(p, 0.0).y);
                self.head_y = if fresh { hips.y - feet } else { self.head_y + (hips.y - feet - self.head_y) * (1.0 - (-dt / LOS_FILTER).exp()) };
                let (yaw, turn) = (Quat::from_rotation_y(p.cam_yaw), camera::aim_turn(p));
                if let Some(grip) = held.and_then(|w| grip_now(p, w)) {
                    let side = if held.is_some_and(|w| w.left) { -1.0 } else { 1.0 };
                    let at = Vec3::new(self.arms_grip.x * side, self.arms_grip.y, self.arms_grip.z);
                    let want = yaw.inverse() * (grip - hips - turn * at);
                    self.hand = Some(match self.hand {
                        Some(h) => h + ((want - h) * (1.0 - (-dt / self.hand_time).exp())).clamp_length_max(HAND_RATE * dt),
                        None => {
                            // (the first grip after the pivot's eyes, a gun taken into an empty hand: the camera
                            // glides to the hand's place, a new character's is cut to it)
                            self.switched |= !new_body;
                            want
                        }
                    });
                }
                let Some(hand) = self.hand else {
                    // (no gun in the hand and none framed before: the pivot's eyes)
                    self.seen = Some(self.body);
                    return Some(camera::Eye { at: camera::pivot_with(p, self.crouch) + Vec3::Y * EYE_UP });
                };
                let by = yaw * hand;
                // (the way across the ground kept clear of a wall)
                let flat = Vec3::new(by.x, 0.0, by.z);
                let long = flat.length();
                let scale = if long > 1e-3 { ray_hit(hips, flat / long, long + EYE_CLEARANCE).map_or(1.0, |t| ((t - EYE_CLEARANCE) / long).clamp(0.0, 1.0)) } else { 1.0 };
                self.seen = Some(self.body);
                return Some(camera::Eye { at: Vec3::new(hips.x + flat.x * scale, feet + self.head_y + by.y, hips.z + flat.z * scale) });
            }
            (Source::Los, Some(&(bone, hp))) => {
                // the `los` point over the root node, its height filtered and its place along the aim's
                // heading the idle's (the head swings and bobs, the eyes follow its height only)
                let local = p.last_world.get(bone)?.transform_point3(hp.point);
                if fresh {
                    self.los_ahead = -idle_point(l, game, bone, hp.point).z;
                }
                self.head_y = if fresh { local.y } else { self.head_y + (local.y - self.head_y) * (1.0 - (-dt / LOS_FILTER).exp()) };
                (p.position + Vec3::Y * (p.height + p.lift_now + self.head_y), self.los_ahead)
            }
            _ => (camera::pivot_with(p, self.crouch) + Vec3::Y * EYE_UP, EYE_AHEAD),
        };
        // (kept off a wall in the aim's way)
        let room = ray_hit(at, heading, ahead + EYE_CLEARANCE).map_or(ahead, |t| t - EYE_CLEARANCE).clamp(0.0, ahead);
        at += heading * room;
        self.seen = Some(self.body);
        Some(camera::Eye { at })
    }

    /// Whether the view is asked for (P, the hook): a hand-over's cut then goes to the new character's eyes,
    /// facing its own heading (play.rs `squad_control`).
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Whether the controlled character is seen from its eyes this frame (the camera is at them).
    pub fn is_seen(&self) -> bool {
        self.seen.is_some()
    }

    /// Whether the follow camera leaves the controlled character's body undrawn: its own rule
    /// (`camera::hides_body`: in the scope, or the camera at its near plane), except in the arms view,
    /// where the body stays (its arms: the rest is cut out of the mesh, `arms`) but for the scope.
    pub fn hides_body(&self, p: &Player) -> bool {
        match self.seen {
            Some(Body::Arms) => p.zoom > 1.0,
            Some(Body::Gun) => camera::hides_body_within(p, BODY_OUT),
            None if self.leaving => camera::hides_body_within(p, BODY_OUT),
            None => camera::hides_body(p),
        }
    }

    /// The near plane the camera has this frame: `NEAR` at the eyes, else the follow camera's.
    pub fn near(&self) -> f32 {
        if self.seen.is_some() { NEAR } else { PerspectiveProjection::default().near }
    }

    /// After the camera has been placed and before the guns are (play.rs `follow_camera`): whether the
    /// gun-alone view-model is up this frame. When it isn't, or it's another character's, the guns
    /// go back to their hands: every character's `weapon_dirty` set, which `weapon_fx` answers by
    /// placing each gun under its joint, and the muzzles cleared. The gun comes up from below when the
    /// view takes it over: the camera's arrival at the eyes, the end of the scope, a hand-over.
    pub fn settle(&mut self, player: &mut Player, squad: &mut Squad) {
        let up = self.seen == Some(Body::Gun) && camera::hides_body(player) && player.zoom <= 1.0
            && player.loaded.as_ref().is_some_and(|l| !l.weapon_dropped);
        let holder = player.loaded.as_ref().map(|l| l.root);
        let handed = self.holder.is_some() && self.holder != holder;
        if !self.held.is_empty() && (!up || self.holder != holder) {
            self.release(player, squad);
        }
        if up && (self.shown != up || handed) {
            self.rise = 0.0;
        }
        self.shown = up;
    }

    /// Every gun back to where its character carries it: the view-model let go. A gun no character carries
    /// any more (its body was replaced or taken out of the world with the gun held out of its skeleton: a
    /// hand-over to a squad built again, a round's start, a respawn) has nothing to go back to and is
    /// despawned (`flush`).
    fn release(&mut self, player: &mut Player, squad: &mut Squad) {
        let carried = |gun: Entity| std::iter::once(&*player).chain(squad.0.iter())
            .any(|u| u.loaded.as_ref().is_some_and(|l| l.weapons.iter().any(|w| w.entity == gun)));
        for held in self.held.drain(..) {
            if carried(held.gun) {
                self.unshadow.extend(held.unshadowed);
            } else {
                self.orphans.push(held.gun);
            }
        }
        for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
            u.weapon_dirty = true;
            u.view_muzzle = [None; 2];
            u.view_near = None;
        }
        self.holder = None;
        if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
            println!("first person: the guns back in their hands");
        }
    }

    /// What the view-model's release left for the world to do (it has no `Commands` of the systems that call
    /// it): the guns' meshes shadow again, and the guns that belong to no body are despawned.
    fn flush(&mut self, commands: &mut Commands) {
        for e in self.unshadow.drain(..) {
            if let Ok(mut c) = commands.get_entity(e) {
                c.remove::<NotShadowCaster>();
            }
        }
        for gun in self.orphans.drain(..) {
            if let Ok(mut c) = commands.get_entity(gun) {
                c.despawn();
            }
        }
    }

    /// The weapon entities the view-model holds in front of the camera: they are no descendants of their
    /// character's body, which what walks the body's parts (the vision modes' heat figures, play_vengar.rs)
    /// has to add.
    pub fn held_guns(&self) -> impl Iterator<Item = Entity> + '_ {
        self.held.iter().map(|h| h.gun)
    }

    /// Whether `gun` (a weapon entity) is held by the view-model: `weapon_fx` leaves it where the view
    /// puts it.
    pub fn holds(&self, gun: Entity) -> bool {
        self.held.iter().any(|h| h.gun == gun)
    }
}

/// Where a point of bone `bone` (its frame's `point`) is in a character's idle's first pose, in the
/// model's space (its -z ahead): the idle's `los` point, which the eyes' place ahead of the root node
/// is taken from (`Source::Los`). The bone's bind place without an idle.
fn idle_point(l: &Loaded, game: &Game, bone: usize, point: Vec3) -> Vec3 {
    let Some(idle) = l.clips.loco.idle.filter(|&c| c < l.model.anims.len()) else { return l.model.bind_pos[bone] + point };
    l.model.world(&l.model.pose(game, idle, 0.0, None, 0.0))[bone].transform_point3(point)
}

/// Where the grip of `w`, the gun in the character's hand, is in the world now, from the pose just posed
/// (`Player::last_world`): the place of the hand that holds it, which `Source::Hand` frames. The gun's mount in the
/// hand (`HeldWeapon::in_hand`) and its trigger grip's point (`grip`) are the game's. None while the gun isn't
/// in a hand.
fn grip_now(p: &Player, w: &HeldWeapon) -> Option<Vec3> {
    let (bone, rot, at) = w.in_hand?;
    let local = p.last_world.get(bone)?.transform_point3(rot * w.grip + at);
    Some(Quat::from_rotation_y(p.yaw) * local + p.position + Vec3::Y * (p.height + p.lift_now))
}

/// Where the grip of the gun in hand is in the camera's space this frame (right, up, ahead as -z): the log's check
/// of what `Source::Hand` frames.
fn grip_in_camera(p: &Player) -> Option<Vec3> {
    let l = p.loaded.as_ref()?;
    let world = grip_now(p, l.weapons.get(p.weapon)?)?;
    let (eye, turn) = camera::view(p);
    Some(turn.inverse() * (world - eye))
}

/// The camera-space rotation that turns a gun (its barrel along `barrel` in its own frame, its `up`
/// above it) so its barrel points along `aim` with no roll, about its grip: the gun's model frame to
/// the camera's. The gun's frame is (right, up, back) with back = -barrel and right = up x back.
fn gun_turn(aim: Vec3, barrel: Vec3, up: Vec3) -> Quat {
    let back = -barrel;
    let right = up.cross(back).normalize_or(Vec3::X);
    let up = back.cross(right);
    let own = Quat::from_mat3(&Mat3::from_cols(right, up, back));
    Transform::default().looking_to(aim, Vec3::Y).rotation * own.inverse()
}

/// The smoothstep of x within 0..1.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The reload's dip, 0..1, `t` s into a reload clip of `d` s: down over RELOAD_DOWN, up over the last
/// RELOAD_UP (a clip shorter than the two together dips and rises without a hold).
fn reload_dip(t: f32, d: f32) -> f32 {
    let (down, up) = (RELOAD_DOWN.min(d * 0.5), RELOAD_UP.min(d * 0.5));
    smooth(t / down) * (1.0 - smooth((t - (d - up)) / up))
}

/// A gun's fit (`Fit`): the model's extent ahead of its grip along its barrel, and which way is up in its
/// own frame: its muzzle hardpoint's +y (the barrel along -z). That holds for the squad's guns, the
/// Minigun's too; the grip's point isn't a guide to it, as it sits 4-5 cm to one side of the barrel's
/// line on every hand gun (the up the grip's offset gives is 21-26 degrees off the muzzle's, and the
/// guns drawn by the muzzle's are upright).
fn fit_of(game: &Game, def: &weapon::WeaponDef, muzzle: &Hardpoint, grip: Vec3, barrel: Vec3) -> Fit {
    // (a model that can't be read: a guess, a short rifle's 0.5 m about its grip)
    let Ok(model) = WeaponModel::load(game, def.archetype) else { return Fit { reach: 0.3, back: 0.2, up: Vec3::Y } };
    let (mut reach, mut back) = (0.0f32, 0.0f32);
    for part in &model.parts {
        for g in &part.geosets {
            for v in &g.positions {
                let at = part.rotation * Vec3::from(*v) + part.offset;
                let along = (at - grip).dot(barrel);
                (reach, back) = (reach.max(along), back.max(-along));
            }
        }
    }
    let up = muzzle.rot * Vec3::Y;
    if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
        println!("first person fit: {} (class {}) reach {reach:.3} m, back {back:.3} m, grip {grip:.3}, muzzle {:.3}, barrel {barrel:.3}, up {up:.3}",
                 def.label, def.weapon_type, muzzle.point);
    }
    Fit { reach, back, up }
}

/// The view-model's frame, after the guns have been placed in the hands (`update_weapons`): the guns
/// of the controlled character held under the camera's rig and moved. Only while the gun-alone view
/// is up (`FirstPerson::settle`).
#[allow(clippy::too_many_arguments)]
fn viewmodel(mut commands: Commands, time: Res<Time>, mut fp: ResMut<FirstPerson>, mut player: ResMut<Player>, game: Res<GameData>, squad: Res<Squad>,
             camera: Query<Entity, With<MainCamera>>, children: Query<&Children>, parents: Query<&ChildOf>,
             meshes: Query<(), (With<Mesh3d>, Without<NotShadowCaster>)>, mut transforms: Query<&mut Transform>, mut visibility: Query<&mut Visibility>) {
    fp.flush(&mut commands);
    if !fp.shown {
        return;
    }
    let dt = frame_dt(&time);
    let fp = &mut *fp;
    let p = &mut *player;
    let Some(l) = p.loaded.take() else { return };
    let (eye, turn) = camera::view(p);
    // the camera's rig, under it (made again after a level's switch)
    let Ok(cam) = camera.single() else {
        p.loaded = Some(l);
        return;
    };
    let rig = match fp.rig.filter(|&r| transforms.get(r).is_ok()) {
        Some(r) => r,
        None => {
            let r = commands.spawn((Transform::IDENTITY, Visibility::Inherited, Name::new("first-person view-model"), ChildOf(cam))).id();
            fp.rig = Some(r);
            r
        }
    };
    fp.holder = Some(l.root);
    // the guns: the one in hand and the second hand's (Tex's berserk), each as the character holds it
    // (Kingman's only once its own hand has it and the hand is still, play_reach.rs, #410)
    let mut wanted: Vec<(usize, bool)> = vec![];
    if p.holding && !l.weapon_dropped {
        if l.weapons.get(p.weapon).is_some_and(|w| w.in_hand.is_some() && (l.reach.is_none() || hand_still(p, w, p.weapon))) {
            wanted.push((p.weapon, l.weapons[p.weapon].left));
        }
    }
    if let Some(s) = p.second {
        if l.weapons.get(s.weapon).is_some_and(|w| w.second_hand.is_some() && (l.reach.is_none() || hand_still(p, w, s.weapon))) {
            // (the other hand's)
            let main_left = wanted.first().map_or(false, |x| x.1);
            wanted.push((s.weapon, !main_left));
        }
    }
    // a gun that's no longer wanted goes back (its character's guns are placed afresh next frame:
    // hidden until then), or isn't the slot's any more (a weapon pickup's: the gun it let go lies in the
    // world, where it stays as it is, and the slot's new one is held next)
    let current = |h: &Held| wanted.iter().any(|w| w.0 == h.weapon && l.weapons.get(w.0).is_some_and(|x| x.entity == h.gun));
    let gone: Vec<Held> = fp.held.iter().filter(|h| !current(h)).cloned().collect();
    if !gone.is_empty() {
        for held in &gone {
            if parents.get(held.gun).is_ok_and(|p| p.parent() == rig) {
                if let Ok(mut v) = visibility.get_mut(held.gun) {
                    *v = Visibility::Hidden;
                }
            }
            for &e in &held.unshadowed {
                if let Ok(mut c) = commands.get_entity(e) {
                    c.remove::<NotShadowCaster>();
                }
            }
        }
        fp.held.retain(|h| !gone.iter().any(|g| g.gun == h.gun));
        p.weapon_dirty = true;
    }
    for &(weapon, left) in &wanted {
        let Some(w) = l.weapons.get(weapon) else { continue };
        if fp.holds(w.entity) {
            continue;
        }
        // taken up: under the rig, shown, its meshes out of the shadow pass
        let mut unshadowed = vec![];
        for e in children.iter_descendants(w.entity) {
            if meshes.contains(e) {
                commands.entity(e).insert(NotShadowCaster);
                unshadowed.push(e);
            }
        }
        // (its transform is set below, at once: a deferred one here would put the gun at the camera for the frame)
        commands.entity(w.entity).insert(ChildOf(rig));
        if let Ok(mut v) = visibility.get_mut(w.entity) {
            *v = Visibility::Inherited;
        }
        fp.held.push(Held { gun: w.entity, weapon, left, unshadowed });
        if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
            println!("t={:.2} first person: {} held in the {} hand", p.sim_time, w.def.label, if left { "left" } else { "right" });
        }
    }
    // ---- the motion ----
    let aim = Vec2::new(p.cam_yaw, p.cam_pitch);
    let rate = if dt > 0.0 { Vec2::new(wrap_angle(aim.x - fp.last_aim.x), aim.y - fp.last_aim.y) / dt } else { Vec2::ZERO };
    fp.last_aim = aim;
    // (a hand-over or a cut: the aim jumps, no lag)
    let rate = if fp.cut { Vec2::ZERO } else { rate };
    let k = |tau: f32| 1.0 - (-dt / tau).exp();
    let lag_to = (rate * LAG_PER_RATE).clamp(Vec2::splat(-LAG_MAX), Vec2::splat(LAG_MAX));
    fp.lag += (lag_to - fp.lag) * k(LAG_TIME);
    // the walk's bob, by the ground speed (not in the air)
    let speed = if p.action.airborne() { 0.0 } else { Vec2::new(p.last_velocity.x, p.last_velocity.z).length() };
    fp.phase = (fp.phase + dt * std::f32::consts::TAU * (BOB_HZ.0 + BOB_HZ.1 * speed)) % (std::f32::consts::TAU * 64.0);
    let sprint = if p.gait == Gait::Sprint { 1.5 } else { 1.0 };
    let bob = (speed / BOB_FULL).min(1.0) * sprint;
    // the hand off the gun: a dip toward below, a reload's by its clip
    let busy = !p.holding || p.switching.is_some() || p.throwing.is_some() || p.using.is_some() || p.gun_use.is_some() || p.skill.toggling.is_some();
    fp.dip += ((busy as u8 as f32) - fp.dip) * k(DIP_TIME);
    let reload = p.reloading.as_ref().map_or(0.0, |r| {
        let d = l.reload_clips[stance_of(&l, r.weapon)].as_ref().map_or(RELOAD_TIME, |c| c.duration);
        reload_dip(r.time, d)
    });
    let up = p.fire_state.raised() || p.skill.raised > 0.0 || p.aim;
    fp.raised += ((up as u8 as f32) - fp.raised) * k(RAISE_TIME);
    fp.rise = (fp.rise + dt / RISE_TIME).min(1.0);
    let rise = 1.0 - smooth(fp.rise);
    // the barrel's aim: at the crosshair's ray `aim_at` m out
    let ray = camera::crosshair_local(p);
    // the wall: how much room the camera's forward ray leaves
    let forward = turn * Vec3::NEG_Z;
    let room = ray_hit(eye, forward, WALL_LOOK).unwrap_or(WALL_LOOK);
    let mut muzzles = [None; 2];
    let mut most = 0.0f32;
    let guns: Vec<(Held, f32)> = fp.held.iter().map(|h| (h.clone(), 0.0)).collect();
    for (held, _) in &guns {
        let Some(w) = l.weapons.get(held.weapon) else { continue };
        let fit = *fp.fits.entry(w.def.name).or_insert_with(|| fit_of(&game.0, &w.def, &w.muzzle, w.grip, w.fire_dir));
        let side = if held.left { -1.0 } else { 1.0 };
        let frame = fp.frames[w.def.weapon_type.clamp(0, 2) as usize];
        let size = fit.scale(&frame);
        let hand = Vec3::new(frame.grip.x * side, frame.grip.y, frame.grip.z);
        let ahead = -frame.grip.z + fit.reach * size;
        most = most.max(ahead + WALL_MARGIN - room);
        // the kick: this gun's (`Player::recoil`, the second hand's own)
        let kick = if held.weapon == p.weapon { p.recoil } else { p.second.map_or(0.0, |s| s.recoil) };
        let bobbed = Vec3::new((fp.phase).sin() * BOB_AMPLITUDE.x * bob * side, -(fp.phase * 2.0).cos().abs() * BOB_AMPLITUDE.y * bob, 0.0)
            + Vec3::Y * ((p.sim_time * std::f32::consts::TAU * BREATH.1).sin() * BREATH.0);
        let mut shift = hand + RAISED_SHIFT * Vec3::new(side, 1.0, 1.0) * fp.raised + bobbed;
        shift += Vec3::new(fp.lag.x * LAG_SHIFT, -fp.lag.y * LAG_SHIFT, 0.0);
        shift += Vec3::new(0.0, -RISE_FROM * rise, 0.0);
        shift += DIP_SHIFT * Vec3::new(side, 1.0, 1.0) * fp.dip + RELOAD_SHIFT * Vec3::new(side, 1.0, 1.0) * reload;
        shift.z += KICK_BACK * kick + fp.retract;
        // the barrel at the crosshair's ray as far off as it is on something, from where the muzzle is
        let target = ray * fp.aim_at;
        let from = shift + Vec3::NEG_Z * (fit.reach * size);
        let barrel = Quat::from_rotation_y(frame.toe.to_radians() * side) * (target - from).normalize_or(Vec3::NEG_Z);
        let mut turned = Quat::from_euler(EulerRot::YXZ, -fp.lag.x, -fp.lag.y, 0.0)
            * Quat::from_rotation_x(KICK_UP * kick + DIP_TURN * fp.dip + RELOAD_TIP * reload)
            * Quat::from_rotation_z(RELOAD_ROLL * reload * side);
        turned = turned * gun_turn(barrel, w.fire_dir, fit.up);
        let at = shift - turned * (w.grip * size);
        if let Ok(mut tr) = transforms.get_mut(held.gun) {
            *tr = Transform { translation: at, rotation: turned, scale: Vec3::splat(size) };
        }
        // (the muzzle's place in the camera's space, for the shots: `Player::view_muzzle`, hand 0
        // the gun in hand and 1 the second)
        let hand_ix = if held.weapon == p.weapon { 0 } else { 1 };
        muzzles[hand_ix] = Some(at + turned * (w.muzzle.point * size));
    }
    fp.retract += (most.clamp(0.0, RETRACT_MAX) - fp.retract) * k(RETRACT_TIME);
    // (another character's body in reach of the crosshair's ray: a shot from a muzzle beyond it leaves the eye instead,
    // `shot_origin`'s rule for a wall, so the body is hit and not passed)
    p.view_near = Some(body_ahead(p, &squad, eye, turn * ray, BODY_LOOK).unwrap_or(f32::INFINITY));
    p.view_muzzle = muzzles;
    if std::env::var("BF_FIRST_PERSON_LOG").is_ok() && p.sim_time >= fp.log_at {
        fp.log_at = p.sim_time + LOG_EVERY;
        println!("t={:.2} first person gun: eye {eye:.3} speed {speed:.2} dip {:.2} reload {reload:.2} kick {:.2} room {room:.2} retract {:.3} muzzles {:?}",
                 p.sim_time, fp.dip, p.recoil, fp.retract, muzzles);
    }
    p.loaded = Some(l);
}

/// A gun's place in the world as a loose gun is put there (the death's drop, a pickup's release): the gun the
/// view-model holds is drawn at a scale (`Fit::scale`), which a gun let go of in the world doesn't keep. A scale
/// within float error of 1 (a gun under a hand's joint) is left as it is.
pub fn unscaled(t: Transform) -> Transform {
    if (t.scale - Vec3::ONE).abs().max_element() > 1e-3 { t.with_scale(Vec3::ONE) } else { t }
}

/// How far along the crosshair's ray from the eye (`wray`, a unit vector in the world) the nearest other living
/// character's body is, if it is nearer than `ahead` (m, where a muzzle is along the ray): a body is the cylinder the
/// game's shots test in this demo (play.rs `ray_body`, BODY_RADIUS round and BODY_HEIGHT high on its feet). The demo's
/// rule: the view-model's muzzle is 0.5-1.2 m ahead of the eye, where a third-person muzzle is at the hand by the body.
fn body_ahead(p: &Player, squad: &Squad, eye: Vec3, wray: Vec3, ahead: f32) -> Option<f32> {
    let me = p.who();
    squad.0.iter().filter(|u| !u.dead && !u.absent && !u.vaporised && u.loaded.is_some() && u.who() != me)
        .filter_map(|u| ray_body(eye, wray, u, ahead)).reduce(f32::min)
}

/// Where a shot of the controlled character's gun in `hand` (0 the gun in hand, 1 the second hand's) leaves in the
/// first-person view (play.rs `step_player`): the gun view's view-model's muzzle, which the camera carries (the tracer
/// starts where the flash is; `Player::view_muzzle`, in the camera's space), or in the arms view the muzzle of the gun in
/// the character's hand, `hand_muzzle` (in the world, as the third person has it). Either is 0.8-1.2 m ahead of the eye,
/// though, so when what the crosshair is on (`target`, with `cam` and `ray` the crosshair's ray), or another character's
/// body (`Player::view_near`, from `body_ahead`), is nearer along it than the muzzle is (a wall or a pillar between the
/// eye and the muzzle, the ground at the feet) the shot leaves the eye, at most `EYE_SHOT` ahead along the ray as it
/// does in the scope (`ORIGIN_SHARE` of the way to what is in the way), and passes nothing it should hit. `hand_muzzle`
/// itself outside the first-person view (`Player::view_near` None).
pub fn shot_origin(p: &Player, hand: usize, hand_muzzle: Vec3, cam: Vec3, ray: Vec3, target: Vec3) -> Vec3 {
    let Some(near) = p.view_near else { return hand_muzzle };
    let muzzle = match p.view_muzzle.get(hand).copied().flatten() {
        Some(local) => {
            let (eye, turn) = camera::view(p);
            eye + turn * local
        }
        None => hand_muzzle,
    };
    let (ahead, to) = ((muzzle - cam).dot(ray), (target - cam).dot(ray).min(near));
    if to < ahead { cam + ray * EYE_SHOT.min(to.max(0.0) * ORIGIN_SHARE) } else { muzzle }
}

/// The arms view: the character's own arms and gun, the head and the rest of the body left out of the
/// mesh. Each skinned mesh of the body keeps the part of each arm beyond a plane across it, the cut
/// (`Cut`, at the elbow by default): the triangles whose vertices are skinned to the arm by at least half
/// (`ARMS_SHARE`) and lie beyond the plane whole, the ones the plane crosses clipped at it, and the cut
/// closed with a cap, so the arm ends in a clean flat end where the camera sees its elbow. The meshes are
/// the character's own (`spawn_model` makes each geoset's), cut in place, so the see-through copies and the
/// refraction twins of play_stealth.rs, which share their handles, are cut too, and put back whole when
/// the view is left (or control passes).
mod arms {
    use std::collections::HashSet;

    use super::*;

    /// How much of a vertex's skin weight must be on the arm's bones for it to be the arm's, and so how
    /// many of a triangle's vertices (all three) for it to be cut at all: the seam at the shoulder, where the
    /// skin blends into the torso's, is cut halfway. The demo's choice.
    pub const ARMS_SHARE: f32 = 0.5;

    /// How much of a vertex's skin weight must be on the cut bone's own subtree for it to be solidly the
    /// part's (the forearm's and under), not still blending with the joint's other side: the skin near an
    /// elbow carries weight to both bones and, when the elbow is bent, is pulled out into a pointed fin there
    /// (todo/268 round 2: Flint's and Tex's in the first-person arms), so the cut is made past the blend.
    /// The demo's choice.
    pub const SOLID_SHARE: f32 = 0.9;
    /// How far past the cut bone's origin the cutting plane is taken along the arm (m): to the farthest vertex
    /// still blending with the joint's other side and `SHIFT_MARGIN` more, but not less than `MIN_SHIFT`, which
    /// clears the elbow's bulge and the flare of a forearm's armour (Flint's vambraces, a wedge that widens to
    /// the elbow), nor more than `MAX_SHIFT`. The demo's choice.
    pub const MIN_SHIFT: f32 = 0.08;
    pub const MAX_SHIFT: f32 = 0.16;
    pub const SHIFT_MARGIN: f32 = 0.01;

    /// Where the arms are cut: the bone whose origin the cutting plane passes through, across the arm
    /// (BF_FIRST_PERSON_ARMS=clavicle|upper|forearm, a test hook). The leads' two cuts are the clavicle and
    /// the upper arm (todo/268 leads 3.1). Seen from the gun hand's eyes (`Source::Hand`) the upper arms
    /// hang beside the camera and fill a third of its width, so the default is the forearm: the forearms
    /// and hands, ending in the cap at the elbow, which is by or past the picture's lower corners.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Cut {
        /// the clavicle and all under it: the shoulders' caps too
        Clavicle,
        /// the upper arm and all under it: from the shoulder's joint down
        Upper,
        /// the forearm and all under it (the default): the forearms and hands
        Forearm,
    }

    impl Cut {
        /// The cut bone's name by the Biped's (`Bip01 R UpperArm`: play_mirror_arm.rs `ARM`), side to put in.
        fn bone(self) -> &'static str {
            match self {
                Cut::Clavicle => "Clavicle",
                Cut::Upper => "UpperArm",
                Cut::Forearm => "Forearm",
            }
        }

        /// The next bone along the arm, whose bind place gives the cut's axis from the cut bone's.
        fn below(self) -> &'static str {
            match self {
                Cut::Clavicle => "UpperArm",
                Cut::Upper => "Forearm",
                Cut::Forearm => "Hand",
            }
        }

        /// BF_FIRST_PERSON_ARMS=clavicle|upper|forearm: the cut a test run asks for; anything else, or none,
        /// is the default (the forearm).
        fn from_env() -> Cut {
            match std::env::var("BF_FIRST_PERSON_ARMS").ok().map(|v| v.trim().to_ascii_lowercase()).as_deref() {
                Some("clavicle") => Cut::Clavicle,
                Some("upper") => Cut::Upper,
                _ => Cut::Forearm,
            }
        }
    }

    /// The meshes cut and the meshes as they were, for putting them back.
    pub struct Filter {
        /// where the arms are cut
        cut_at: Cut,
        /// the body whose meshes are cut (its root entity)
        root: Option<Entity>,
        /// per cut mesh: its handle and the mesh before
        cut: Vec<(Handle<Mesh>, Mesh)>,
    }

    impl Default for Filter {
        fn default() -> Self {
            Filter { cut_at: Cut::from_env(), root: None, cut: vec![] }
        }
    }

    /// One arm's cut.
    pub struct Cutter {
        /// the bones of the whole arm: the clavicle and all under it (`joints` of a vertex index it)
        pub chain: Vec<bool>,
        /// the cutting plane: the cut bone's place in the bind pose (the mesh's own space), and the axis
        /// across it along the arm toward the hand (a unit vector: the mean of the directions of the bone
        /// before the joint and the one after it); what is beyond it stays
        pub point: Vec3,
        pub axis: Vec3,
        /// the cut bone: the new edge's vertices and the cap are skinned to it alone, so the end turns with
        /// the forearm
        pub bone: u16,
    }

    /// The cutters of a model's two arms for a cut, by the Biped's names; none for a side the model has no
    /// arm bones on.
    pub fn cutters(model: &Character, cut: Cut) -> Vec<Cutter> {
        ["R", "L"].iter().filter_map(|side| {
            let find = |name: &str| model.bones.iter().position(|&b| b == h(&format!("Bip01 {side} {name}")));
            let (clavicle, bone, below) = (find("Clavicle")?, find(cut.bone())?, find(cut.below())?);
            // (the plane across the joint halves the angle between the bone before it and the one after: a
            // plane across the one after alone would take a wedge of the one before, where the arm bends)
            let onward = (model.bind_pos[below] - model.bind_pos[bone]).try_normalize()?;
            let before = model.parent[bone].and_then(|p| (model.bind_pos[bone] - model.bind_pos[p]).try_normalize()).unwrap_or(onward);
            let axis = (before + onward).try_normalize().unwrap_or(onward);
            let under = |top: usize| -> Vec<bool> {
                (0..model.bones.len()).map(|mut b| loop {
                    if b == top {
                        break true;
                    }
                    match model.parent[b] {
                        Some(p) => b = p,
                        None => break false,
                    }
                }).collect()
            };
            let (chain, subtree) = (under(clavicle), under(bone));
            // (the plane moved along the arm past the farthest vertex still blending with the joint)
            let weight = |g: &bf_viewer::bf::character::Geoset, v: usize, mask: &[bool]| -> f32 {
                g.joints[v].iter().zip(g.weights[v]).filter(|(&j, _)| mask.get(j as usize).copied().unwrap_or(false)).map(|(_, w)| w).sum()
            };
            let origin = model.bind_pos[bone];
            let mut shift = 0.0f32;
            for g in &model.geosets {
                for v in 0..g.positions.len() {
                    let d = (Vec3::from(g.positions[v]) - origin).dot(axis);
                    if d > shift && weight(g, v, &chain) >= ARMS_SHARE && weight(g, v, &subtree) < SOLID_SHARE {
                        shift = d;
                    }
                }
            }
            let shift = (shift + SHIFT_MARGIN).clamp(MIN_SHIFT, MAX_SHIFT);
            Some(Cutter { chain, point: origin + axis * shift, axis, bone: bone as u16 })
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
        fn push(&mut self, position: [f32; 3], normal: [f32; 3], uv: [f32; 2], joints: [u16; 4], weights: [f32; 4]) -> u32 {
            self.positions.push(position);
            self.normals.push(normal);
            self.uvs.push(uv);
            self.joints.push(joints);
            self.weights.push(weights);
            (self.positions.len() - 1) as u32
        }
    }

    /// Both arms of a mesh, cut: each arm's triangles beyond its plane, clipped on it and capped.
    pub fn cut(src: &Arrays, cutters: &[Cutter]) -> Arrays {
        let mut out = Arrays::default();
        for cutter in cutters {
            clip(src, cutter, &mut out);
        }
        out
    }

    /// The mean of some uvs (the cap's: a texel in the middle of the skin the loop's vertices lie on, where one
    /// vertex's could be a dark seam's).
    fn mix_all(uvs: impl Iterator<Item = [f32; 2]>) -> [f32; 2] {
        let (sum, n) = uvs.fold(([0.0f32; 2], 0.0f32), |(s, n), uv| ([s[0] + uv[0], s[1] + uv[1]], n + 1.0));
        [sum[0] / n.max(1.0), sum[1] / n.max(1.0)]
    }

    /// The linear mix of two attribute arrays' values.
    fn mix<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
    }

    /// One arm's part of a mesh appended to `out`. A triangle with all three vertices skinned to the arm
    /// (`ARMS_SHARE`) is kept whole when its vertices are all beyond the plane (depth 0 or more along the axis
    /// from the cut bone), dropped when none is, and clipped when the plane crosses it: the polygon beyond the
    /// plane, its new vertices where the plane crosses the edges (one per edge, shared by both sides' triangles,
    /// their position, normal and uv mixed along the edge, skinned to the cut bone). The new edges form
    /// closed loops (each directed as its triangle's winding goes); each loop is closed by a fan from a hub at
    /// its centre in the reverse direction, so the cut is closed: the rim is the loop's own vertices (the arm's
    /// own texture and shading to its edge) and the hub's normal is back along the axis.
    fn clip(src: &Arrays, c: &Cutter, out: &mut Arrays) {
        let share = |v: usize| -> f32 {
            src.joints[v].iter().zip(src.weights[v]).filter(|(&j, _)| c.chain.get(j as usize).copied().unwrap_or(false)).map(|(_, w)| w).sum()
        };
        let depth = |v: u32| (Vec3::from(src.positions[v as usize]) - c.point).dot(c.axis);
        let skin = ([c.bone, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]);
        let mut kept: HashMap<u32, u32> = HashMap::new();
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        let mut ring: Vec<(u32, u32)> = vec![];
        for t in src.indices.chunks_exact(3) {
            if !t.iter().all(|&v| share(v as usize) >= ARMS_SHARE) {
                continue;
            }
            let d = [depth(t[0]), depth(t[1]), depth(t[2])];
            if d.iter().all(|&x| x < 0.0) {
                continue;
            }
            let (mut poly, mut exit, mut enter): (Vec<u32>, Option<u32>, Option<u32>) = (Vec::with_capacity(4), None, None);
            for i in 0..3 {
                let (a, b, da, db) = (t[i], t[(i + 1) % 3], d[i], d[(i + 1) % 3]);
                if da >= 0.0 {
                    let v = *kept.entry(a).or_insert_with(|| {
                        let a = a as usize;
                        out.push(src.positions[a], src.normals[a], src.uvs[a], src.joints[a], src.weights[a])
                    });
                    poly.push(v);
                }
                if (da >= 0.0) != (db >= 0.0) {
                    // (one vertex to an edge, from either side. Worked out from the end that comes first by place, so
                    // the copies a uv seam makes of an edge, their ends at the same places, make the same point to
                    // the last bit, which the cap's loop is closed by)
                    let x = *edges.entry((a.min(b), a.max(b))).or_insert_with(|| {
                        let (from, to) = if src.positions[a as usize] <= src.positions[b as usize] { (a, b) } else { (b, a) };
                        let t = depth(from) / (depth(from) - depth(to));
                        let (from, to) = (from as usize, to as usize);
                        let normal = Vec3::from(mix(src.normals[from], src.normals[to], t)).normalize_or(Vec3::Y).to_array();
                        out.push(mix(src.positions[from], src.positions[to], t), normal, mix(src.uvs[from], src.uvs[to], t), skin.0, skin.1)
                    });
                    poly.push(x);
                    if da >= 0.0 { exit = Some(x) } else { enter = Some(x) }
                }
            }
            if let (Some(e), Some(n)) = (exit, enter) {
                ring.push((e, n));
            }
            for k in 1..poly.len().saturating_sub(1) {
                out.indices.extend([poly[0], poly[k], poly[k + 1]]);
            }
        }
        // the cap: each closed loop of the new edges (joined by their places, a seam's two copies of a vertex
        // being one place), fanned from a hub at its centre against its direction
        fn place(out: &Arrays, v: u32) -> [u32; 3] {
            let p = out.positions[v as usize];
            [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()]
        }
        let mut stand: HashMap<[u32; 3], u32> = HashMap::new();
        let mut next: HashMap<[u32; 3], [u32; 3]> = HashMap::new();
        for &(a, b) in &ring {
            stand.entry(place(out, a)).or_insert(a);
            stand.entry(place(out, b)).or_insert(b);
            next.insert(place(out, a), place(out, b));
        }
        let mut done: HashSet<[u32; 3]> = HashSet::new();
        let normal = (-c.axis).to_array();
        for &(start, _) in &ring {
            let start = place(out, start);
            if done.contains(&start) {
                continue;
            }
            let mut chain = vec![start];
            let mut at = start;
            let closed = loop {
                done.insert(at);
                let Some(&n) = next.get(&at) else { break false };
                if n == start {
                    break true;
                }
                if done.contains(&n) || chain.len() > ring.len() {
                    break false;
                }
                chain.push(n);
                at = n;
            };
            if !closed || chain.len() < 3 {
                continue;
            }
            let rim: Vec<u32> = chain.iter().map(|k| stand[k]).collect();
            let uv = mix_all(rim.iter().map(|&v| out.uvs[v as usize]));
            let centre = rim.iter().map(|&v| Vec3::from(out.positions[v as usize])).sum::<Vec3>() / rim.len() as f32;
            let hub = out.push(centre.to_array(), normal, uv, skin.0, skin.1);
            for k in 0..rim.len() {
                out.indices.extend([rim[(k + 1) % rim.len()], rim[k], hub]);
            }
        }
    }

    /// Cut the body's meshes to the arms while the view is the arms', and put them back whole at any
    /// other time (the other view, the view off or suspended, control passed to another character,
    /// or a new body). Hides the guns that aren't in a hand (stowed on the back or the hips) in the
    /// arms view: they hang off the body that isn't drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(mut fp: ResMut<FirstPerson>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, children: Query<&Children>,
                 skins: Query<&Mesh3d, With<SkinnedMesh>>, mut meshes: ResMut<Assets<Mesh>>, mut visibility: Query<&mut Visibility>) {
        let root = player.loaded.as_ref().map(|l| l.root);
        let wanted = if fp.seen == Some(Body::Arms) { root } else { None };
        // (the gun kept up while the arms are the view: the controlled character's only, and not while a cutscene
        // holds it or walks it: its script's start holds it some seconds before the cutscene's camera is the view,
        // and the stance it was left in, the raised one, would show through them)
        player.fp_ready = wanted.is_some() && fp.ready && !player.held && player.script_walk.is_empty();
        for u in squad.0.iter_mut() {
            (u.fp_ready, u.view_near) = (false, None);
        }
        // (and the shots' rule: in the arms view they leave the eye when a wall or a body is nearer than the hand's muzzle;
        // the gun view's is `viewmodel`'s, and neither view leaves it set)
        if wanted.is_some() {
            let (eye, turn) = camera::view(&player);
            let near = body_ahead(&player, &squad, eye, turn * camera::crosshair_local(&player), BODY_LOOK);
            player.view_near = Some(near.unwrap_or(f32::INFINITY));
        } else if !fp.shown {
            player.view_near = None;
        }
        if fp.arms.root != wanted {
            // (the body that was cut is whole again, its stowed guns shown as `weapon_fx` places them;
            // a body that's gone leaves nothing to restore)
            if fp.arms.root.is_some() {
                for (handle, original) in fp.arms.cut.drain(..) {
                    if let Some(mesh) = meshes.get_mut(&handle) {
                        *mesh = original;
                    }
                }
                for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
                    u.weapon_dirty = true;
                }
            }
            fp.arms.root = None;
            if let (Some(root), Some(l)) = (wanted, player.loaded.as_ref()) {
                let cutters = cutters(&l.model, fp.arms.cut_at);
                let mut kept = (0, 0);
                for e in children.iter_descendants(root) {
                    let Ok(handle) = skins.get(e) else { continue };
                    // (a mesh the character's copies share is cut once)
                    if fp.arms.cut.iter().any(|(h, _)| *h == handle.0) {
                        continue;
                    }
                    let Some(mesh) = meshes.get_mut(&handle.0) else { continue };
                    let Some(src) = Arrays::of(mesh) else { continue };
                    let now = cut(&src, &cutters);
                    kept = (kept.0 + now.indices.len() / 3, kept.1 + src.indices.len() / 3);
                    fp.arms.cut.push((handle.0.clone(), mesh.clone()));
                    now.write(mesh);
                }
                fp.arms.root = Some(root);
                if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
                    println!("first person arms: {} triangles of {} after the cut and its caps, {} meshes", kept.0, kept.1, fp.arms.cut.len());
                }
            }
        }
        if fp.seen == Some(Body::Arms) && std::env::var("BF_FIRST_PERSON_LOG").is_ok() && player.sim_time >= fp.log_at {
            fp.log_at = player.sim_time + LOG_EVERY;
            let bone_at = |name: &str| -> Vec3 {
                let (Some(l), (eye, turn)) = (player.loaded.as_ref(), camera::view(&player)) else { return Vec3::ZERO };
                let Some(b) = l.model.bones.iter().position(|&b| b == h(name)) else { return Vec3::ZERO };
                let local = player.last_world[b].transform_point3(Vec3::ZERO);
                turn.inverse() * (Quat::from_rotation_y(player.yaw) * local + player.position + Vec3::Y * (player.height + player.lift_now) - eye)
            };
            println!("t={:.2} first person arms: grip in the camera's space {:.3}, eyes' offset from the pelvis {:.3}, R elbow {:.3} R hand {:.3} L elbow {:.3} L hand {:.3}", player.sim_time,
                     grip_in_camera(&player).unwrap_or(Vec3::ZERO), fp.hand.unwrap_or(Vec3::ZERO), bone_at("Bip01 R Forearm"), bone_at("Bip01 R Hand"), bone_at("Bip01 L Forearm"), bone_at("Bip01 L Hand"));
        }
        // the guns that hang on the body, not in a hand: out of the arms view (the body they hang from
        // isn't drawn); `weapon_fx` shows them again when it places them
        if fp.seen == Some(Body::Arms) {
            let Some(l) = player.loaded.as_ref() else { return };
            for (i, w) in l.weapons.iter().enumerate() {
                let in_hand = (i == player.weapon && player.holding) || player.second.is_some_and(|s| s.weapon == i);
                if !in_hand {
                    if let Ok(mut v) = visibility.get_mut(w.entity) {
                        *v = Visibility::Hidden;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reload's dip: nothing at the clip's start and end, all of it held between the ramps, and a
    /// clip shorter than the two ramps together dips and rises without a hold.
    #[test]
    fn the_reload_dips_and_comes_back() {
        assert_eq!(reload_dip(0.0, 1.5), 0.0);
        assert!(reload_dip(RELOAD_DOWN, 1.5) > 0.99);
        assert!(reload_dip(0.75, 1.5) > 0.99);
        assert!(reload_dip(1.5 - RELOAD_UP * 0.5, 1.5) < 0.6);
        assert_eq!(reload_dip(1.5, 1.5), 0.0);
        // (a 0.2 s clip: the ramps are halves of it)
        let short = [0.0, 0.05, 0.1, 0.15, 0.2].map(|t| reload_dip(t, 0.2));
        assert_eq!(short[0], 0.0);
        assert!(short[2] > 0.99 || short[1] > 0.4);
        assert_eq!(short[4], 0.0);
    }

    /// A gun is turned about its grip so its barrel points along the aim and its up stays in the
    /// vertical plane of the aim (no roll): an aim along -z is no turn, one pitched up 10 degrees points
    /// the barrel up 10 degrees and the up the same way back, and a gun whose barrel is along +z in its
    /// own frame (the pistols' hardpoints face the other way) is turned half way round to it.
    #[test]
    fn a_gun_is_turned_onto_its_aim_without_roll() {
        let level = gun_turn(Vec3::NEG_Z, Vec3::NEG_Z, Vec3::Y);
        assert!(level.angle_between(Quat::IDENTITY) < 1e-5);
        let aim = Quat::from_rotation_x(10f32.to_radians()) * Vec3::NEG_Z;
        let up = gun_turn(aim, Vec3::NEG_Z, Vec3::Y);
        assert!((up * Vec3::NEG_Z - aim).length() < 1e-5);
        assert!((up * Vec3::Y).x.abs() < 1e-5, "no roll");
        assert!((up * Vec3::Y).y > 0.98);
        let back = gun_turn(Vec3::NEG_Z, Vec3::Z, Vec3::Y);
        assert!((back * Vec3::Z - Vec3::NEG_Z).length() < 1e-5);
        assert!((back * Vec3::Y - Vec3::Y).length() < 1e-5);
        // (an aim sideways turns the barrel there with the up still up)
        let side = gun_turn(Vec3::X, Vec3::NEG_Z, Vec3::Y);
        assert!((side * Vec3::NEG_Z - Vec3::X).length() < 1e-5);
        assert!((side * Vec3::Y - Vec3::Y).length() < 1e-5);
    }

    /// A tube along x from -1 to 1 (8 sides, 0.1 m across), one ring at each end, all skinned to bone 1: every
    /// one of its 16 triangles crosses the plane at x = 0.
    fn tube() -> arms::Arrays {
        let n = 8usize;
        let mut a = arms::Arrays::default();
        // (each ring of n + 1 vertices: the last is the first again with a uv of 1, the seam a texture's wrap
        // makes in a mesh)
        for x in [-1.0f32, 1.0] {
            for k in 0..=n {
                let th = (k % n) as f32 / n as f32 * std::f32::consts::TAU;
                a.positions.push([x, th.cos() * 0.1, th.sin() * 0.1]);
                a.normals.push([0.0, th.cos(), th.sin()]);
                a.uvs.push([k as f32 / n as f32, (x + 1.0) / 2.0]);
                a.joints.push([1, 0, 0, 0]);
                a.weights.push([1.0, 0.0, 0.0, 0.0]);
            }
        }
        for k in 0..n {
            let (a0, a1, b0, b1) = (k as u32, (k + 1) as u32, (n + 1 + k) as u32, (n + 2 + k) as u32);
            // (the outward side faces the camera: counter-clockwise from outside)
            a.indices.extend([a0, a1, b1, a0, b1, b0]);
        }
        a
    }

    /// The arm's cut across a tube: nothing of it is left on the near side of the plane, the cut's new edge
    /// and its cap close each other (every edge in the plane has its reverse, by position), the cap faces
    /// back along the axis and is skinned to the cut bone, and the tube's far end stays as it was.
    #[test]
    fn the_arm_is_cut_clean_and_capped() {
        let src = tube();
        let cutter = arms::Cutter { chain: vec![false, true], point: Vec3::ZERO, axis: Vec3::X, bone: 1 };
        let out = arms::cut(&src, &[cutter]);
        assert!(out.positions.iter().all(|p| p[0] >= -1e-6), "all beyond the plane");
        assert!(out.indices.iter().all(|&i| (i as usize) < out.positions.len()));
        let key = |i: u32| { let p = out.positions[i as usize]; [(p[0] * 1e4).round() as i32, (p[1] * 1e4).round() as i32, (p[2] * 1e4).round() as i32] };
        let mut edges: std::collections::HashSet<([i32; 3], [i32; 3])> = std::collections::HashSet::new();
        for t in out.indices.chunks_exact(3) {
            for i in 0..3 {
                edges.insert((key(t[i]), key(t[(i + 1) % 3])));
            }
        }
        let flat: Vec<_> = edges.iter().filter(|(a, b)| a[0] == 0 && b[0] == 0).collect();
        assert!(flat.len() >= 32, "the cut has its 16 edges and the cap's 16 spokes");
        assert!(flat.iter().all(|(a, b)| edges.contains(&(*b, *a))), "every edge in the plane is met by its reverse: the cut is closed");
        // (the cap: its triangles lie in the plane, face back along the axis, and are skinned to bone 1 alone)
        let mut caps = 0;
        for t in out.indices.chunks_exact(3) {
            let p = |i: u32| Vec3::from(out.positions[i as usize]);
            if t.iter().all(|&i| out.positions[i as usize][0].abs() < 1e-6) {
                let normal = (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0]));
                assert!(normal.dot(Vec3::NEG_X) > 0.0, "the cap faces back along the axis");
                assert!(t.iter().all(|&i| out.joints[i as usize] == [1, 0, 0, 0] && out.weights[i as usize] == [1.0, 0.0, 0.0, 0.0]));
                caps += 1;
            }
        }
        assert_eq!(caps, 16, "a fan of one triangle a new edge");
        // (the far ring's 9 vertices, the seam's copy included, are the source's, the rest the 17 new on the
        // plane, one for each of the tube's 9 + 8 edges the plane crosses, and the cap's hub)
        assert_eq!(out.positions.iter().filter(|p| p[0] > 0.99).count(), 9);
        assert_eq!(out.positions.iter().filter(|p| p[0].abs() < 1e-6).count(), 17 + 1);
    }

    /// A triangle with a vertex mostly on the body (under ARMS_SHARE on the arm's bones) is dropped, a triangle
    /// wholly beyond the plane is kept as it is and one wholly before it is dropped.
    #[test]
    fn the_cut_keeps_the_arms_own_triangles() {
        let mut a = arms::Arrays::default();
        let mut vertex = |x: f32, y: f32, joint: u16| {
            a.positions.push([x, y, 0.0]);
            a.normals.push([0.0, 0.0, 1.0]);
            a.uvs.push([0.0, 0.0]);
            a.joints.push([joint, 0, 0, 0]);
            a.weights.push([1.0, 0.0, 0.0, 0.0]);
        };
        // 0-2 on the arm beyond the plane, 3 on the body beyond it, 4 and 5 on the arm before it
        for (x, y, joint) in [(1.0, 0.0, 1), (2.0, 0.0, 1), (1.5, 1.0, 1), (1.0, 1.0, 0), (-1.0, 0.0, 1), (-2.0, 0.0, 1)] {
            vertex(x, y, joint);
        }
        // (0 1 2) beyond and on the arm; (0 1 3) has the body's vertex; (4 5 4) is before the plane
        a.indices = vec![0, 1, 2, 0, 1, 3, 4, 5, 4];
        let cutter = arms::Cutter { chain: vec![false, true], point: Vec3::ZERO, axis: Vec3::X, bone: 1 };
        let out = arms::cut(&a, &[cutter]);
        assert_eq!(out.indices, vec![0, 1, 2], "only the first triangle is left, as it was");
        assert_eq!(out.positions.len(), 3);
    }

    /// A gun's drawn scale: its class's length over its own, held between SCALE_MIN and SCALE_MAX of it.
    #[test]
    fn a_gun_is_drawn_to_its_classs_length() {
        let frame = Frame { grip: Vec3::ZERO, length: 0.8, toe: 0.0 };
        let fit = |reach: f32, back: f32| Fit { reach, back, up: Vec3::Y };
        assert!((fit(0.6, 0.2).scale(&frame) - 1.0).abs() < 1e-6, "a gun of the class's length is drawn as it is");
        assert!((fit(1.1, 0.4).scale(&frame) - 0.8 / 1.5).abs() < 1e-6, "a longer one is scaled down to it");
        assert_eq!(fit(0.2, 0.1).scale(&frame), SCALE_MAX, "a tiny one is enlarged no further than SCALE_MAX");
        assert_eq!(fit(2.5, 0.5).scale(&frame), SCALE_MIN, "a huge one is reduced no further than SCALE_MIN");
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
