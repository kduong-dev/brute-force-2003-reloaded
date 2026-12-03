//! The first-person view (#268, #465, **demo-own**: Brute Force is third-person and has no first-person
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
//!  - **`body`** (#465): the character's whole body on its own clips, the head and the neck left out of its
//!    meshes (`headless`: each skinned mesh cut where the skin's weight on the head's bones reaches half, the
//!    cut closed with caps), so looking down shows the legs and the torso. A two-bone IK on each arm (`raise`,
//!    in play.rs `step_player` after the clips, the overlays and the aim and before the joints are written)
//!    brings the gun hand to a view-model place in the lower right of the picture (`HOLDS`), the gun aimed
//!    at the crosshair; the off hand follows its grip on the gun; the game's upper-body clips (a reload, a
//!    switch, a throw, an item's use, a pickup) play as an offset from that place, at half, so they keep their motion.
//!
//! **The eyes** (`FirstPerson::begin`): in the gun view the game's head pivot (char+0x48c, the follow
//! camera's own: over the root node, the feet + the head bone's height, x 0.7 kneeling, no bob) lifted and
//! moved ahead a little, kept off a wall (`Source::Pivot`); in the body view the head's `los` hardpoint as
//! the character's step posed it, its bob smoothed, its turn not taken (`Source::Body`, `raise`). The head's
//! `los` over the root node with its height low-passed (`Source::Los`) and the game's scope camera
//! (`Source::Scope`) are two more (BF_FIRST_PERSON_EYE). The follow camera's rig carries the camera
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
//! held off. Both bodies take the body out of the picture while the camera passes through it, from `BODY_OUT`
//! m of the eyes on the way in and out; in `body` it is drawn again once the camera is at the eyes and the arms
//! are raised, the head cut out of the meshes. No body shadow in `gun`: a hidden body casts none, and the
//! view-model's gun is kept out of the shadow pass. In `body` the body casts its own, without the head.
//!
//! **The shots** leave the view-model's muzzle in `gun` (`Player::view_muzzle`, play.rs `step_player`):
//! toward what the crosshair is on, as always, so the tracer starts where the flash is; in `body` the
//! muzzle of the raised gun in the hand. In both they leave the eye instead, at most 0.3 m along the
//! crosshair's ray as in the scope, when what the crosshair is on (a wall, the ground at the feet, a locked
//! character) or another character's body is nearer than the muzzle, which is 0.6-1.2 m ahead of the eye
//! (`shot_origin`, `body_ahead`, `Player::view_near`).
//!
//! Test hooks: `BF_FIRST_PERSON=gun|body` starts in the view; `BF_TEST_FIRST_PERSON=<s>[,<s>...]` presses
//! P at those times of the controlled character's clock and `BF_TEST_FIRST_PERSON_BODY=<s>[,<s>...]` F7;
//! `BF_FIRST_PERSON_EYE=pivot|los|scope|body` picks the eyes; `BF_FIRST_PERSON_FRAME` and `BF_FIRST_PERSON_AIM`
//! set the gun view's framing and the distance the guns are aimed at, `BF_FIRST_PERSON_HOLD` the body view's
//! holds, `BF_FIRST_PERSON_EYE_TIME` its eyes' smoothing, `BF_FIRST_PERSON_OVER` the clips' offset that hands a
//! raised arm to its clip and the share of it laid on the hold; `BF_FIRST_PERSON_IK=0` leaves the body view's arms as the clips have them,
//! `BF_FIRST_PERSON_READY=0` its stance as the character carries its gun; `BF_FIRST_PERSON_HEADLESS=1` cuts the head
//! out of the controlled character's body in the third person too and `BF_FIRST_PERSON_OUT=<right>,<up>,<back>` moves
//! the body view's camera off the eyes (to look at the cut and the raised arms from outside); `BF_FIRST_PERSON_LOG=1`
//! prints each change of state, each gun's fit, the cut's triangles and twice a second the eyes, the guns and the
//! hands (`BF_FIRST_PERSON_LOG=<s>`, a time under 0.5, logs the body view's arms that often).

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
/// The body of the view, `gun` or `body`, changed in play (and the view turned on). A key no other of
/// the demo's reads. (#456 as above.)
pub const BODY_KEY: KeyCode = KeyCode::F7;

/// The near plane while the camera is at the eyes (m): the follow camera's is 0.1 (the levels'
/// clip-plane-near, play_camera.rs `NEAR`); the view-model's stock and the raised arms come closer than
/// that to the eyes. The projection is reverse-z with no far plane, so a closer one costs no precision.
/// The demo's choice.
const NEAR: f32 = 0.03;

/// The eyes (`Source::Pivot`, the default of the gun view): the game's head pivot (char+0x48c, the follow
/// camera's own, `camera::pivot_with`: over the character's root, its feet + the head bone's height measured
/// at spawn, x 0.7 kneeling) with no bob and no turn of the head's, lifted EYE_UP and moved EYE_AHEAD along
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
/// at a run. The body view's eyes are kept off a wall the same way, from the root's column.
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
/// on swung up at every near wall). The demo's choice (BF_FIRST_PERSON_AIM overrides it), both bodies'.
const AIM_AT: f32 = 24.0;

/// The kick with a shot (`Player::recoil`, 1 at the shot and falling by exp(-16 t)): back toward the
/// camera, m, and the muzzle's rise, rad. The demo's choice (the third person's kick along the barrel
/// is 4 cm, play.rs `weapon_fx`, which the body view's gun in the hand keeps on top), both bodies'.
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
/// is: the shot then leaves the eye, `shot_origin`). It closes by RETRACT_TIME s. The demo's choice,
/// both bodies' (the body view's gun and the hands holding it are drawn back together).
const WALL_MARGIN: f32 = 0.06;
const RETRACT_MAX: f32 = 0.34;
const RETRACT_TIME: f32 = 0.05;
/// How far the wall test looks (m).
const WALL_LOOK: f32 = 3.0;

/// Both views take the body out of the picture while the camera is within this distance (m) of the
/// eyes on its way in and on its way out, before it is at them (the follow camera's own rule hides it
/// only 0.25 m from its pivot, and the camera would show the head's and the chest's insides for a frame
/// or two). The demo's choice.
const BODY_OUT: f32 = 1.0;
/// The body view draws the body again once the camera is this close to the eyes along its boom (m,
/// `camera::boom_now`): the game's ease (FUN_00070090) comes in from 3-4 m in three frames at 15 fps and
/// overshoots by a few centimetres on the last (0.045 m from Tex's 3.9). The demo's choice.
const ARRIVED: f32 = 0.05;

/// How long the glide lasts when the eyes' source changes (F7 between the bodies, s): the camera's place before it is
/// carried into the new one and the difference taken out by a smoothstep over this time, so the eyes don't jump
/// from one place to the other in a frame. The demo's choice.
const SWITCH_TIME: f32 = 0.5;
/// How far ahead of the eye another character's body is looked for when the shots' start is chosen (m): past any
/// muzzle's distance (0.6-1.2 m). The demo's choice.
const BODY_LOOK: f32 = 3.0;
/// How far toward what is nearer than the muzzle (a wall, another character's body) a shot that leaves the eye starts:
/// this share of the way to it, at most `EYE_SHOT`, so the start is on the eye's side with room to spare and not in
/// it (a wall at 0.2 m gets a start 0.1 m ahead of the eye). The demo's choice.
const ORIGIN_SHARE: f32 = 0.5;

/// How a class of gun is held up in the body view (`WeaponDef::weapon_type`: 0 a pistol, 1 a rifle, 2 a
/// cannon): where the gun's trigger grip goes in the camera's space (m: right, up, ahead as -z; a gun in the
/// left hand at its mirror) and how far its barrel is turned in toward the middle of the picture on top of its
/// aim at the crosshair's ray `AIM_AT` m out (degrees). The gun is the character's own at its own size, held by
/// its own hand in its mount (`HeldWeapon::in_hand`, the game's hardpoints); the place is the hand's goal for
/// the arm's IK (`raise`), so it must be in reach of the shoulders and leave the off hand its grip on a rifle's
/// fore end. **The demo's choice, a guess tuned by eye** on the four characters (BF_FIRST_PERSON_HOLD overrides
/// it, `<class>=<x>,<y>,<z>[,<toe>]`): the gun in the lower right of the picture, held close under the eye as a
/// shouldered gun is, nearer than the gun view's, whose guns are scaled to fit and held by no arm.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hold {
    grip: Vec3,
    toe: f32,
}

/// The holds by class (0 pistols, 1 rifles, 2 cannons), the demo's guesses above (the table in viewer/docs/play/first-person.md).
const HOLDS: [Hold; 3] = [
    Hold { grip: Vec3::new(0.15, -0.19, -0.40), toe: 5.0 },
    Hold { grip: Vec3::new(0.15, -0.21, -0.34), toe: 3.0 },
    Hold { grip: Vec3::new(0.19, -0.26, -0.36), toe: 3.0 },
];
/// The body view's eyes: the head's `los` point, in the model's space (the root node's frame, so the root's
/// own move, a jump's height and the body's turn are followed at once), through two first-order low-passes of
/// this time constant each (s): the head bone bobs 10-15 cm at a run and 42 cm at Brutus's dash (todo/268 leads
/// 4.2), which they bring to a few centimetres, a kneel's 0.4-0.5 m drop following in about a quarter of a
/// second. The demo's choice (BF_FIRST_PERSON_EYE_TIME sets it; 0 takes the head's place unsmoothed).
const BODY_EYE_TIME: f32 = 0.08;
/// The share of the head's bob that the eyes' smoothing took out (the raw `los` point less the smoothed one) that
/// the raised hands keep, of at most BOB_MAX of it (m): the arms hang from the shoulders, which bob with the body, so
/// the hands move with the stride in the picture while the camera stays steady (the body's own walk and run move the
/// gun; no procedural bob); a jump's crouch and its landing take the head 0.2-0.3 m from the smoothed eyes for a moment
/// (BF_FIRST_PERSON_LOG), which took the gun out of the picture. The demo's choice, a guess by eye.
const BOB_SHARE: f32 = 0.6;
/// The most of the head's bob the raised hands keep (m), with BOB_SHARE above. The demo's choice.
const BOB_MAX: f32 = 0.06;
/// How fast a hand's IK comes in and goes out (the time constant, s): a hand that takes up a gun, lets it go (a
/// Kingman reach to his hip, the berserk's end) or comes onto a gun's fore end blends between its clip's place and
/// the held one over about three of these. The demo's choice.
const IK_TIME: f32 = 0.08;
/// The off hand follows its grip on the gun (keeping its place on it, as the clip's pose has it, as the gun hand is
/// raised) while its wrist is within OFF_NEAR of the gun's line from its grip to its muzzle in that pose (m), and
/// not at all from OFF_FAR: a rifle's fore end held, a pistol's two-handed grip (the wrist is 0.0-0.18 m from the
/// line in the four characters' stances, Tex's big hand under the LZR-23's fore end the farthest: BF_FIRST_PERSON_LOG);
/// a hand hanging free, swinging a throw or reaching for a magazine is its clip's own. The demo's choice.
const OFF_NEAR: f32 = 0.2;
/// How far the off hand's wrist is from the gun's line (m) when it no longer follows its grip at all, with OFF_NEAR above.
const OFF_FAR: f32 = 0.32;
/// A raised hand is its clip's while the upper-body clips take it far from its stance's place: its IK's weight falls
/// from 1 where the clips' offset (the hand's place in the torso's frame, `over` less `base`) is OVER_NEAR (m) to none
/// at OVER_FAR. A shot's kick (a few cm), a reload (its farthest 0.19 m on Hawk's pistol, 0.26 on Flint's rifle, 0.29 on
/// Brutus's Feral Cutter, 0.36 on Tex's Minigun) and an item's use play on the raised gun; a switch's reach to the hip
/// or over the shoulder (0.4-0.93 m) and most throws' wind-up (0.5-0.7 m; Flint's 0.27 stays on the gun) would put the
/// hand over the head from there, so the arm goes the clip's way, out of the picture, and comes back up with the gun
/// (BF_FIRST_PERSON_LOG's `clips' offset`, the four characters on the test map). The demo's choice, tuned by eye after
/// 0.15/0.35 and 0.25/0.5 took the reloads off the gun (BF_FIRST_PERSON_OVER=<near>,<far> sets them).
const OVER_NEAR: f32 = 0.4;
/// The clips' offset (m) at which a raised hand is wholly its clip's, with OVER_NEAR above.
const OVER_FAR: f32 = 0.6;
/// The share of the clips' offset of a raised hand (`OVER_NEAR`: its move and its turn) laid on its hold. The hold is in
/// front of the eyes where the clips' stance has the gun at the hip, so a reload's lift and tilt of the gun toward the
/// chest (0.2-0.36 m, a quarter turn and more) took it out of the picture at its top or swung it into the camera (Brutus's
/// Feral Cutter's stock filled the upper right corner, Hawk's pistol left by the right edge, the move alone halved); at
/// half of both the guns stay in the picture and the tilt, the drop and the hand to the magazine read. The demo's choice,
/// by eye on the four characters' reloads (BF_FIRST_PERSON_OVER's third value).
const OVER_SHARE: f32 = 0.5;
/// The direction the elbows bend toward with the gun raised, in the torso's frame as the bind pose has it (+x
/// the character's right, +y up, -z ahead; play_reach.rs's convention): down and out, a little back, the right
/// arm's and its mirror. The demo's choice.
const POLES: [Vec3; 2] = [Vec3::new(0.55, -0.8, 0.25), Vec3::new(-0.55, -0.8, 0.25)];
/// How far from its shoulder a raised hand's wrist may be held, as a share of its arm's length (the upper arm and the
/// forearm as the pose has them): the gun hand's with its elbow bent, the off hand's all but straight on a rifle's fore
/// end (play_reach.rs's STRAIGHT is 0.97). A hold out of reach is moved in, the gun and both hands together, the least
/// way that brings both wrists within these (`within_reach`): the `los` eyes are 0.1-0.2 m ahead of Tex's, Flint's and
/// Hawk's shoulders and 0.6 m ahead of Brutus's (BF_FIRST_PERSON_LOG's shoulders, in the camera's space), and a rifle's
/// fore end is 0.2-0.3 m past its grip. The demo's choice.
const GUN_REACH: f32 = 0.9;
/// The off hand's reach as a share of its arm's length, all but straight, with GUN_REACH above.
const OFF_REACH: f32 = 0.97;
/// Dykstra's passes for the two hands' reach (`within_reach`): two balls' nearest common point to a few millimetres.
/// The demo's choice.
const REACH_PASSES: usize = 24;
/// How far back along the gun's barrel the off hand may slide from its place on the gun (m) where that place is out of
/// its reach (`slide_into_reach`), before the gun is moved in for it: a long gun's fore end is held nearer its
/// receiver (the LZR-23's off hand is 0.5 m ahead of the gun hand in Tex's clips), never nearer than OFF_GAP to the gun
/// hand's wrist along the barrel (a pistol's two-handed grip doesn't slide). The demo's choice.
const OFF_SLIDE: f32 = 0.2;
/// The nearest the off hand slides to the gun hand's wrist along the barrel (m), with OFF_SLIDE above.
const OFF_GAP: f32 = 0.15;
/// The gun hand's wrist is kept under a line below the eyes (`within_reach`): HAND_LOW (m) below them at the eyes'
/// plane, rising HAND_LOW_SLOPE m per m ahead, in the camera's space. A hand the reach brings back beside the eyes
/// (Brutus's: his eyes are 0.6 m ahead of his gun shoulder, so his hand comes to the eyes' plane) goes down out of the
/// picture with its gun, where it filled half of it; a hand held out ahead isn't moved (Tex's, Flint's and Hawk's at
/// their holds are under it). The demo's choice.
const HAND_LOW: f32 = 0.3;
/// How far the line under the eyes rises per m ahead (m), with HAND_LOW above.
const HAND_LOW_SLOPE: f32 = 0.3;
/// How fast a gun's move into reach follows what the shoulders ask (the time constant, s): the shoulders swing and
/// twist with a run's stride (Tex's left one 0.1 m to and fro), which moved the gun across the picture with it; eased,
/// the gun keeps the stride's mean place and the off hand falls a little short of the fore end at its ends. The
/// demo's choice.
const REACH_TIME: f32 = 0.3;

/// How far ahead of the head's `los` the body view's eyes go along the aim's heading as the aim looks down (m, by the
/// square of the sine of the pitch below level: under 1 cm at the default -0.2 rad, 0.15 m at 60 degrees, 0.20 m at the
/// body view's 85, `camera::BODY_PITCH_DOWN`). From the `los` itself, 0.1-0.2 m ahead of the hips, the chest is right under the
/// eyes and hides the legs (Hawk's collar and Tex's vest filled the lower half of the picture at 80 degrees); from further
/// ahead the chest, the belly and the legs are seen as a person looking down at them does, the head bent forward. The
/// demo's choice.
const LOOK_DOWN_AHEAD: f32 = 0.2;

/// The log's interval (s of the controlled character's clock); BF_FIRST_PERSON_LOG=<s> with a time under it logs the body
/// view's arms that often instead (`log_every`).
const LOG_EVERY: f32 = 0.5;

/// The body view's log interval: BF_FIRST_PERSON_LOG's value when it is a time under `LOG_EVERY` (s), else LOG_EVERY.
fn log_every() -> f32 {
    std::env::var("BF_FIRST_PERSON_LOG").ok().and_then(|v| v.parse::<f32>().ok()).filter(|&t| t > 0.0 && t < LOG_EVERY).unwrap_or(LOG_EVERY)
}

/// The body the view draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// the gun alone, procedurally moved
    Gun,
    /// the character's whole body without its head, its gun raised by its own arms
    Body,
}

impl Body {
    /// The hook's name for it (`BF_FIRST_PERSON`), and the log's.
    fn name(self) -> &'static str {
        match self {
            Body::Gun => "gun",
            Body::Body => "body",
        }
    }

    /// The other one (F7).
    fn other(self) -> Body {
        match self {
            Body::Gun => Body::Body,
            Body::Body => Body::Gun,
        }
    }
}

/// Where the eyes are taken from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    /// the game's head pivot, lifted and moved ahead a little: no bob (the default of the gun view)
    Pivot,
    /// the head's `los` hardpoint, the AI's eyes (`LOS`), its height low-passed over the root node
    Los,
    /// the game's own scope camera, 0.5 m behind a point 0.5 m over the hips (`camera::SCOPE_PIVOT`,
    /// `SCOPE_BOOM`; 0x12887f-0x128ebe: the one first-person-like view the game has)
    Scope,
    /// the default of the body view: the head's `los` point where the character's step posed it, smoothed and
    /// kept off a wall (`raise`, `Raise::at`)
    Body,
}

impl Source {
    /// BF_FIRST_PERSON_EYE=pivot|los|scope|body (a test hook: the leads' candidates B, A and C, todo/268
    /// leads 4.1, and the body view's); None leaves it to the body. The body view's arms are raised to its own
    /// eyes whatever the hook puts the camera at.
    fn from_env() -> Option<Source> {
        match std::env::var("BF_FIRST_PERSON_EYE").ok().map(|v| v.trim().to_ascii_lowercase()).as_deref() {
            Some("pivot") => Some(Source::Pivot),
            Some("los") => Some(Source::Los),
            Some("scope") => Some(Source::Scope),
            Some("body") => Some(Source::Body),
            _ => None,
        }
    }

    /// The eyes of a body: the head pivot for the gun alone, the head's `los` for the whole body.
    fn of(body: Body) -> Source {
        match body {
            Body::Gun => Source::Pivot,
            Body::Body => Source::Body,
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
/// the eyes' filter and the gun view-model's motion. The body view's own state is the character's
/// (`Player::fp_body`, `Raise`): its step poses it.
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
    /// the view was turned off and the camera hasn't yet come out of the body (BODY_OUT)
    leaving: bool,
    /// where the eyes are taken from, if a hook says (BF_FIRST_PERSON_EYE); else by the body (`Source::of`)
    source: Option<Source>,
    /// the character the eyes follow (its root entity), the crouch's share of the head's height eased
    /// (`Source::Pivot`) and the height over the feet of the `los` point (`Source::Los`) or the scope's
    /// pivot (`Source::Scope`), filtered: a clip's root height changes with the clip and a stride bobs it,
    /// but the feet's own height (a jump, a fall) is followed at once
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
    /// whether the body view keeps the character in its aimed stance (`Player::fp_ready`; BF_FIRST_PERSON_READY=0
    /// turns that off)
    ready: bool,
    /// the hooks' presses done, and the log's next time
    presses: (usize, usize),
    log_at: f32,
    /// the body view's mesh cut (the head out of the body)
    headless: headless::Filter,
    /// test hook: BF_FIRST_PERSON_OUT=<right>,<up>,<back> - the body view's camera that far from the eyes in its own
    /// frame (m), the arms still raised to the eyes: to look at the raised arms, the gun and the head's cut from outside
    out: Vec3,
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

/// `HOLDS`, with BF_FIRST_PERSON_HOLD's changes: `<class>=<x>,<y>,<z>[,<toe>][;...]`, each class 0-2 a grip in the
/// camera's space (right, up, ahead as -z) and the toe-in (degrees), for tuning the body view's holds without a build.
fn holds_from_env() -> [Hold; 3] {
    let mut holds = HOLDS;
    for entry in std::env::var("BF_FIRST_PERSON_HOLD").unwrap_or_default().split(';') {
        let Some((class, values)) = entry.split_once('=') else { continue };
        let v: Vec<f32> = values.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if let (Ok(c), [x, y, z, rest @ ..]) = (class.trim().parse::<usize>(), &v[..]) {
            if let Some(hold) = holds.get_mut(c) {
                *hold = Hold { grip: Vec3::new(*x, *y, *z), toe: rest.first().copied().unwrap_or(hold.toe) };
            }
        }
    }
    holds
}

/// `OVER_NEAR`, `OVER_FAR` and `OVER_SHARE`, or BF_FIRST_PERSON_OVER's `<near>,<far>[,<share>]` (m, m, a share), for
/// tuning without a build.
fn over_from_env() -> (f32, f32, f32) {
    let v: Vec<f32> = std::env::var("BF_FIRST_PERSON_OVER").unwrap_or_default().split(',').filter_map(|x| x.trim().parse().ok()).collect();
    match v[..] {
        [near, far] => (near, far, OVER_SHARE),
        [near, far, share] => (near, far, share),
        _ => (OVER_NEAR, OVER_FAR, OVER_SHARE),
    }
}

/// BF_FIRST_PERSON_OUT's offset of the body view's camera from the eyes (`FirstPerson::out`): none without it.
fn out_from_env() -> Vec3 {
    let v: Vec<f32> = std::env::var("BF_FIRST_PERSON_OUT").unwrap_or_default().split(',').filter_map(|x| x.trim().parse().ok()).collect();
    match v[..] {
        [x, y, z] => Vec3::new(x, y, z),
        _ => Vec3::ZERO,
    }
}

/// The distance the guns are aimed at along the crosshair's ray: `AIM_AT`, or BF_FIRST_PERSON_AIM's.
fn aim_at_from_env() -> f32 {
    std::env::var("BF_FIRST_PERSON_AIM").ok().and_then(|v| v.parse().ok()).unwrap_or(AIM_AT)
}

impl Default for FirstPerson {
    /// Off, the `gun` body; `BF_FIRST_PERSON=gun|body` turns it on in that body.
    fn default() -> Self {
        let start = std::env::var("BF_FIRST_PERSON").ok().map(|v| v.trim().to_ascii_lowercase());
        let body = if start.as_deref() == Some("body") { Body::Body } else { Body::Gun };
        FirstPerson {
            on: matches!(start.as_deref(), Some("gun" | "body")), body, seen: None, shown: false, leaving: false, source: Source::from_env(), owner: None, crouch: 1.0,
            head_y: 0.0, cut: false, unshadow: vec![], orphans: vec![], source_seen: None, switched: false, last_eye: None, glide: Vec3::ZERO, glide_time: SWITCH_TIME, holder: None, held: vec![], rig: None, los_ahead: 0.0, fits: HashMap::new(), phase: 0.0, last_aim: Vec2::ZERO, lag: Vec2::ZERO, dip: 0.0,
            raised: 0.0, rise: 1.0, retract: 0.0, frames: frames_from_env(), aim_at: aim_at_from_env(),
            ready: std::env::var("BF_FIRST_PERSON_READY").map_or(true, |v| v.trim() != "0"),
            presses: (0, 0), log_at: 0.0, headless: headless::Filter::default(), out: out_from_env(),
        }
    }
}

/// The plugin: the guns of a gone body let go (`reap`, in every mode), the keys, before the follow camera
/// places the eyes, the view-model, after the guns have been placed (`update_weapons`) and before the shots'
/// effects (`shot_fx`) are spawned on them, the body view's head cut and its state for the next step
/// (`headless::apply`, the same place), and the hooks' count started again with each map (`start_map`). The
/// body view's arms and eyes are posed in the character's own step (play.rs `step_player`, `raise`).
pub fn plugin(app: &mut App) {
    let playing = in_state(AppState::Playing);
    app.init_resource::<FirstPerson>()
        .add_systems(OnEnter(AppState::Playing), start_map)
        .add_systems(Update, reap.before(follow_camera).run_if(playing.clone()))
        .add_systems(Update, toggle.after(read_input).before(follow_camera).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))))
        .add_systems(Update, viewmodel.after(update_weapons).before(move_tracers).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))))
        .add_systems(Update, headless::apply.after(update_weapons).before(move_tracers).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))));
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

/// Whether the camera is within `BODY_OUT` of the eyes, or scoped: where both views take the body out of the
/// picture on the camera's way in and out (`camera::hides_body_within`).
fn near_eyes(p: &Player) -> bool {
    camera::hides_body_within(p, BODY_OUT)
}

/// Whether the character's step raised the body view's arms and placed its eyes this frame (`raise`, `Raise::at`):
/// until it has, the body view's body isn't drawn (the first frame after F7, a hand-over's before its step).
fn raised(p: &Player) -> bool {
    p.fp_body.as_ref().is_some_and(|r| r.at.is_some())
}

impl FirstPerson {
    /// The eyes this frame, if the controlled character is seen from them (before the follow camera
    /// places the camera): the view is on and nothing suspends it (`suspended`), and the character has
    /// been posed. `blocked`: another camera is the view. Sets `seen`; eases the crouch's share and
    /// filters the heights. When the eyes' place changes by a change of source (F7 between the bodies) the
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
        // (turned off: the body stays out of the picture until the camera is out of it)
        self.leaving = !self.on && (self.leaving || self.seen.is_some()) && near_eyes(p);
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
            (Source::Body, _) => {
                // the eyes the character's step put at its head's `los` this frame, smoothed and kept off a wall
                // (`raise`); the raw `los` point the frames the step hasn't (the body view's first, before its
                // state is made), the pivot's for a head without one
                let at = p.fp_body.as_ref().and_then(|r| r.at).or_else(|| los_now(p, l))
                    .unwrap_or_else(|| camera::pivot_with(p, self.crouch) + Vec3::Y * EYE_UP);
                self.seen = Some(self.body);
                return Some(camera::Eye { at: at + camera::aim_turn(p) * self.out });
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
    /// (`camera::hides_body`: in the scope, or the camera at its near plane), widened to `BODY_OUT` in both views
    /// and while leaving them. The body view draws it again once the camera has come in to the eyes (`ARRIVED`) and
    /// the step has raised its arms (`raised`), its head cut out of the meshes (`headless`), but for the scope.
    pub fn hides_body(&self, p: &Player) -> bool {
        match self.seen {
            Some(Body::Body) => p.zoom > 1.0 || (near_eyes(p) && (camera::boom_now(p).abs() > ARRIVED || !raised(p))),
            Some(Body::Gun) => near_eyes(p),
            None if self.leaving => near_eyes(p),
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

/// Where the head's `los` point is in the world as the character's last pose left it (`Player::last_world`): the body
/// view's eyes for a frame its step hasn't placed them (`Raise::at`). None for a head without the hardpoint.
fn los_now(p: &Player, l: &Loaded) -> Option<Vec3> {
    let &(bone, hp) = l.model.hardpoints.get(&LOS)?;
    let local = p.last_world.get(bone)?.transform_point3(hp.point);
    Some(Quat::from_rotation_y(p.yaw) * local + p.position + Vec3::Y * (p.height + p.lift_now))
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
/// rule: the view's muzzles are 0.6-1.2 m ahead of the eye, where a third-person muzzle is at the hand by the body.
fn body_ahead(p: &Player, squad: &Squad, eye: Vec3, wray: Vec3, ahead: f32) -> Option<f32> {
    let me = p.who();
    squad.0.iter().filter(|u| !u.dead && !u.absent && !u.vaporised && u.loaded.is_some() && u.who() != me)
        .filter_map(|u| ray_body(eye, wray, u, ahead)).reduce(f32::min)
}

/// Where a shot of the controlled character's gun in `hand` (0 the gun in hand, 1 the second hand's) leaves in the
/// first-person view (play.rs `step_player`): the gun view's view-model's muzzle, which the camera carries (the tracer
/// starts where the flash is; `Player::view_muzzle`, in the camera's space), or in the body view the muzzle of the gun the
/// character's arms hold up, `hand_muzzle` (in the world, as the third person has it). Either is 0.6-1.2 m ahead of the
/// eye, though, so when what the crosshair is on (`target`, with `cam` and `ray` the crosshair's ray), or another
/// character's body (`Player::view_near`, from `body_ahead`), is nearer along it than the muzzle is (a wall or a pillar
/// between the eye and the muzzle, the ground at the feet) the shot leaves the eye, at most `EYE_SHOT` ahead along the ray
/// as it does in the scope (`ORIGIN_SHARE` of the way to what is in the way), and passes nothing it should hit.
/// `hand_muzzle` itself outside the first-person view (`Player::view_near` None).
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

/// The rotation of a rigid transform.
fn turn_of(m: &Mat4) -> Quat {
    m.to_scale_rotation_translation().1
}

/// The place of a transform.
fn place_of(m: &Mat4) -> Vec3 {
    m.w_axis.truncate()
}

/// A gun's shape as its hold reads it (`hold_gun`): its trigger grip's point, its muzzle hardpoint and its barrel's
/// direction, all in its own frame (`HeldWeapon::grip`, `muzzle`, `fire_dir`: the game's hardpoints, weapon.rs).
#[derive(Clone, Copy, Debug)]
struct GunShape {
    grip: Vec3,
    muzzle: Hardpoint,
    barrel: Vec3,
}

impl GunShape {
    /// The shape of a character's gun.
    fn of(w: &HeldWeapon) -> GunShape {
        GunShape { grip: w.grip, muzzle: w.muzzle, barrel: w.fire_dir }
    }

    /// How far ahead of its grip along the barrel its muzzle is (m; at least 0.1).
    fn reach(&self) -> f32 {
        (self.muzzle.point - self.grip).dot(self.barrel).max(0.1)
    }
}

impl Hold {
    /// Where the hold puts the trigger grip in the camera's space for a gun in the hand on `side` (1 the right, -1 the
    /// left, at the mirror), drawn back by a shot's kick (`KICK_BACK`, `kick` the gun's `Player::recoil`) and the wall's
    /// `retract` (m).
    fn place(&self, side: f32, kick: f32, retract: f32) -> Vec3 {
        Vec3::new(self.grip.x * side, self.grip.y, self.grip.z + KICK_BACK * kick + retract)
    }
}

/// The body view's gun held up (`raise`), in the camera's space: its trigger grip at `grip` (a hold's place,
/// `Hold::place`, moved into the arms' reach by `within_reach`), its barrel aimed from where its muzzle is at the
/// crosshair's ray (`ray`, unit, in the camera's space) `aim_at` m out, turned in by `toe` (degrees about the camera's
/// up, the hold's toe across by the hand's side) and up by the kick (`KICK_UP`, `kick` the gun's `Player::recoil`),
/// upright by its muzzle hardpoint's up with no roll (`gun_turn`): the gun view's aim, the gun at its own size.
fn hold_gun(gun: &GunShape, grip: Vec3, toe: f32, kick: f32, ray: Vec3, aim_at: f32) -> Mat4 {
    let from = grip + Vec3::NEG_Z * gun.reach();
    let barrel = Quat::from_rotation_y(toe.to_radians()) * (ray * aim_at - from).normalize_or(Vec3::NEG_Z);
    let turn = Quat::from_rotation_x(KICK_UP * kick) * gun_turn(barrel, gun.barrel, gun.muzzle.rot * Vec3::Y);
    Mat4::from_rotation_translation(turn, grip - turn * gun.grip)
}

/// The off hand's hold on a raised gun as the reach reads it (`within_reach`, `slide_into_reach`), all in the model's
/// space: its wrist's goal on the gun where the clip has it, how far back along the barrel it may slide from there
/// (`OFF_SLIDE`, as a vector), its shoulder, its reach, and how much it holds the gun (0-1: its wrist near the gun's
/// line, `OFF_NEAR`).
#[derive(Clone, Copy, Debug)]
struct OffHold {
    goal: Vec3,
    slide: Vec3,
    shoulder: Vec3,
    reach: f32,
    share: f32,
}

/// The least shift (m) of a gun held up, both hands with it, that brings its hand's wrist goal `goal` within reach of
/// its shoulder (`gun`: the shoulder, the reach) and under the line below the eyes (`low`: the half-space `n . w <= c`
/// the wrist must be in, `HAND_LOW`) and, as far as the off hand's share says, the off hand's goal on it, slid back
/// along the barrel as far as it may, within reach of its own (`off`): the nearest point to no shift in all of them
/// (the shifts that bring a goal within a reach of a shoulder are a ball, those that bring some point of the off
/// hand's slide within reach of its shoulder a capsule, those under the line a half-space), by Dykstra's alternating
/// projections (`REACH_PASSES`), blended from the gun hand's own least shift by the share. No shift for goals in reach;
/// continuous in all its inputs, so the gun doesn't jump as the off hand's hold comes and goes.
fn within_reach(goal: Vec3, gun: (Vec3, f32), low: (Vec3, f32), off: Option<OffHold>) -> Vec3 {
    // (the nearest point to `d` within `reach` of the segment from `a` to `a + along`)
    let capsule = |d: Vec3, a: Vec3, along: Vec3, reach: f32| {
        let t = if along.length_squared() > 1e-12 { ((d - a).dot(along) / along.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        let centre = a + along * t;
        let v = d - centre;
        let long = v.length();
        if long > reach { centre + v * (reach / long) } else { d }
    };
    let arm = |d: Vec3| capsule(d, gun.0 - goal, Vec3::ZERO, gun.1);
    let (n, c) = (low.0, low.1 - low.0.dot(goal));
    let under = |d: Vec3| {
        let over = n.dot(d) - c;
        if over > 0.0 && n.length_squared() > 1e-12 { d - n * (over / n.length_squared()) } else { d }
    };
    let alone = dykstra(&[&arm, &under]);
    let Some(o) = off.filter(|o| o.share > 0.0) else { return alone };
    let other = |d: Vec3| capsule(d, o.shoulder - o.goal, -o.slide, o.reach);
    alone.lerp(dykstra(&[&arm, &under, &other]), o.share.min(1.0))
}

/// Dykstra's alternating projections (`REACH_PASSES` rounds) from no shift onto some convex sets, each given by its
/// projection: their common point nearest no shift, or near it.
fn dykstra(sets: &[&dyn Fn(Vec3) -> Vec3]) -> Vec3 {
    let mut x = Vec3::ZERO;
    let mut step = vec![Vec3::ZERO; sets.len()];
    for _ in 0..REACH_PASSES {
        for (project, step) in sets.iter().zip(step.iter_mut()) {
            let y = project(x + *step);
            *step = x + *step - y;
            x = y;
        }
    }
    x
}

/// How far along its slide (0-1, `OffHold::slide`) the off hand's goal on the gun must go to come within its reach:
/// none for a goal in reach, the least that brings it there, or, where no point of the slide is in reach, the one
/// nearest the shoulder (continuous across that edge).
fn slide_into_reach(off: &OffHold) -> f32 {
    let (w, u) = (off.goal - off.shoulder, off.slide);
    let uu = u.length_squared();
    if w.length() <= off.reach || uu < 1e-12 {
        return 0.0;
    }
    let nearest = (-w.dot(u) / uu).clamp(0.0, 1.0);
    if (w + u * nearest).length() > off.reach {
        return nearest;
    }
    let (b, c) = (w.dot(u), w.length_squared() - off.reach * off.reach);
    ((-b - (b * b - uu * c).max(0.0).sqrt()) / uu).clamp(0.0, nearest)
}

/// The bones the body view poses, found by the Biped's names: the `los` point (its bone and the point in that bone's
/// frame; the head bone's origin for a head without the hardpoint) and the arms, if the model has them.
#[derive(Clone, Copy, Debug)]
struct Skeleton {
    los: (usize, Vec3),
    limbs: Option<Limbs>,
}

/// Both arms for the IK (`Bip01 R|L Clavicle`, `UpperArm`, `Forearm`, `Hand`, each forearm under its upper arm and
/// each hand under its forearm, as the Biped has them: play_reach.rs `Bones`, right then left), the bone both clavicles
/// hang from and its rotation in the bind pose (model space): the elbows' poles are in its frame as the bind pose has it
/// (`POLES`), and the clips' offsets are taken in its frame.
#[derive(Clone, Copy, Debug)]
struct Limbs {
    arms: [reach::Bones; 2],
    torso: usize,
    torso_rest: Quat,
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
        let limbs = arm("R").zip(arm("L")).and_then(|(right, left)| {
            let torso = model.parent[right.clavicle]?;
            Some(Limbs { arms: [right, left], torso, torso_rest: turn_of(&model.world(&model.bind_local())[torso]) })
        });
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
    /// the eyes' two low-passes (`BODY_EYE_TIME`), in the model's space
    eye: Option<[Vec3; 2]>,
    /// this frame's eyes in the world, once the step has placed them (`FirstPerson::place` puts the camera there);
    /// cleared at each frame's end
    at: Option<Vec3>,
    /// each hand's IK weight (0 its clip's place, 1 the held one; right, left), and the off hand's on the gun
    weights: [f32; 2],
    follow: [f32; 2],
    /// each hand's held place in the camera's space as last set by a gun in it: a hand whose gun is out of it for a
    /// moment (a switch's drop to its grab, a weapon pickup's release to its grab) keeps it, and a hand letting go
    /// eases out from it
    last: [Option<Mat4>; 2],
    /// the guns' draw back from a wall (m)
    retract: f32,
    /// each gun's move into the arms' reach (`within_reach`, in the camera's space), eased (`REACH_TIME`)
    moved: [Option<Vec3>; 2],
    /// the holds (`HOLDS`, BF_FIRST_PERSON_HOLD), the eyes' time constant (BF_FIRST_PERSON_EYE_TIME), the aim's distance
    /// (BF_FIRST_PERSON_AIM) and whether the arms are posed (BF_FIRST_PERSON_IK=0: not), read as it is made
    holds: [Hold; 3],
    eye_time: f32,
    aim_at: f32,
    ik: bool,
    /// the clips' offset over which a raised hand is handed to its clip and the share of it laid on the hold (`OVER_NEAR`,
    /// `OVER_FAR`, `OVER_SHARE`; BF_FIRST_PERSON_OVER=<near>,<far>[,<share>])
    over: (f32, f32, f32),
    /// the log's next time
    log_at: f32,
}

impl Default for Raise {
    /// A body view's state before its first step, its settings from the hooks.
    fn default() -> Self {
        Raise {
            root: None, skeleton: None, eye: None, at: None, weights: [0.0; 2], follow: [0.0; 2], last: [None; 2], retract: 0.0, moved: [None; 2],
            holds: holds_from_env(), eye_time: std::env::var("BF_FIRST_PERSON_EYE_TIME").ok().and_then(|v| v.parse().ok()).unwrap_or(BODY_EYE_TIME),
            aim_at: aim_at_from_env(), ik: std::env::var("BF_FIRST_PERSON_IK").map_or(true, |v| v.trim() != "0"), over: over_from_env(), log_at: 0.0,
        }
    }
}

/// The body view's pass in the controlled character's step (play.rs `step_player`), after its clips, overlays, aim,
/// mirrored arm and reach have made `pose` and its root has moved, before the joints are written: so the shots, the
/// throws and the camera all see what is drawn. `base` is the pose as the locomotion blend left it and `over` with the
/// upper-body overlays laid on it (the switch, the reload, the item's use, the pickup, the throw, the alert, the skill's
/// toggle). Only while the body view is up (`Player::fp_body`).
///
///  - **The eyes**: the head's `los` point (h_0b51deb8) where the locomotion's pose (`base`) has it, moved by as much as
///    the torso the clavicles hang from is moved in `pose` but not turned with it (the upper-body clips' turn of the neck
///    and of the torso doesn't swing the eyes; a lean takes them along), in the model's space, through two low-passes
///    (`BODY_EYE_TIME`), so the head's bob is smoothed and its turn not taken; a jump's height and the root's move are
///    the root node's, followed at once. Moved
///    ahead along the aim's heading as the aim looks down (`LOOK_DOWN_AHEAD`), kept off a wall from the root's column
///    (`EYE_CLEARANCE`). The camera goes there (`Raise::at`).
///  - **The gun hand** to its hold (`HOLDS` by the gun's class, `hold_gun`): the hand that holds the gun in its mount
///    there, in the camera's space, the gun aimed at the crosshair's ray. A hold out of the arms' reach is moved in, the
///    least way that brings the gun hand's wrist within its shoulder's reach (`GUN_REACH`), under a line below the eyes
///    (`HAND_LOW`) and the off hand within its own (`OFF_REACH`, its grip slid back along the barrel up to `OFF_SLIDE`
///    first), eased (`REACH_TIME`; `within_reach`). Then the clips' offset from the stance (the hand's place and turn in
///    the torso's frame in `over` less in `base`, at `OVER_SHARE`) and `BOB_SHARE` of the head's bob the eyes took out,
///    at most `BOB_MAX`; an offset past `OVER_NEAR` hands the arm to its clip. Two-bone IK (play_reach.rs `two_bone`) with the elbow toward
///    its pole (`POLES`), the hand turned to hold the gun. The second hand's gun (Tex's berserk, a mirrored arm's) at the
///    mirror. A hand whose gun is out of it a moment (a switch, a pickup) keeps its last held place, the clip's offset
///    moving it; Kingman's hand on its way to and from his hip is his reach's.
///  - **The off hand** keeps its place on the gun (relative to the gun hand, as the pose had it, on the gun hand as it
///    is drawn), slid back along the barrel as far as it must to be in reach, while it is near the gun's line (`OFF_NEAR`,
///    `OFF_FAR`), else its clip's.
///  - Each hand's weight eases in and out (`IK_TIME`); the arm's bones are blended from the pose to the IK's.
pub fn raise(p: &mut Player, l: &Loaded, pose: &mut [(Quat, Vec3)], base: &[(Quat, Vec3)], over: &[(Quat, Vec3)], dt: f32) {
    let Some(mut r) = p.fp_body.take() else { return };
    let fresh = r.root != Some(l.root);
    if fresh {
        r = Raise { root: Some(l.root), skeleton: Skeleton::of(&l.model), ..Raise::default() };
    }
    let model = Mat4::from_rotation_translation(Quat::from_rotation_y(p.yaw), p.position + Vec3::Y * (p.height + p.lift_now));
    let world = l.model.world(pose);
    let Some(sk) = r.skeleton else {
        // (no head to take the eyes from: the pivot's, and the arms as they are)
        r.at = Some(camera::pivot_with(p, 1.0) + Vec3::Y * EYE_UP);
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
    // (ahead along the aim's heading as the aim looks down, so the legs are seen past the chest: `LOOK_DOWN_AHEAD`)
    let down = (-p.cam_pitch).sin().max(0.0);
    let mut at = model.transform_point3(eye) + Vec3::new(-p.cam_yaw.sin(), 0.0, -p.cam_yaw.cos()) * (LOOK_DOWN_AHEAD * down * down);
    // (kept off a wall: the way from the root's column at the eyes' height)
    let column = Vec3::new(model.w_axis.x, at.y, model.w_axis.z);
    let flat = at - column;
    let long = flat.length();
    if long > 1e-3 {
        let room = ray_hit(column, flat / long, long + EYE_CLEARANCE).map_or(long, |t| (t - EYE_CLEARANCE).clamp(0.0, long));
        at = column + flat * (room / long);
    }
    r.at = Some(at);
    let log = std::env::var("BF_FIRST_PERSON_LOG").is_ok() && (fresh || p.sim_time >= r.log_at);
    // ---- the arms ----
    let limbs = match sk.limbs {
        Some(limbs) if r.ik && !l.weapon_dropped && !l.weapons.is_empty() => limbs,
        _ => {
            if log {
                r.log_at = p.sim_time + log_every();
                println!("t={:.2} first person body: eye {at:.3}, its bob smoothed {:.3} m, no arms raised", p.sim_time, bob.length());
            }
            (r.weights, r.follow, r.last, r.moved) = ([0.0; 2], [0.0; 2], [None; 2], [None; 2]);
            p.fp_body = Some(r);
            return;
        }
    };
    let k = |tau: f32| if dt > 0.0 { 1.0 - (-dt / tau).exp() } else { 0.0 };
    let turn = camera::aim_turn(p);
    let cam = Mat4::from_rotation_translation(turn, at);
    let into = model.inverse() * cam;
    let ray = camera::crosshair_local(p);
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
    // (Kingman's hand on its way to or from his hip holster, #410: his reach's, not the view's)
    let busy = |h: usize| l.reach.is_some() && p.reach.hand(h == 1).busy();
    // the guns up, by hand: the gun in hand and the second hand's (Tex's berserk, a mirrored arm's), each as the
    // character holds it (Kingman's only once its own hand has it and the hand is still, play_reach.rs)
    let mut up: [Option<(usize, (usize, Quat, Vec3), f32)>; 2] = [None; 2];
    if p.holding {
        if let Some(w) = l.weapons.get(p.weapon).filter(|w| !w.empty && (l.reach.is_none() || hand_still(p, w, p.weapon))) {
            if let Some(h) = w.in_hand.and_then(|m| side_of(m.0)) {
                up[h] = Some((p.weapon, w.in_hand.unwrap_or_default(), p.recoil));
            }
        }
    }
    if let Some(s) = p.second {
        if let Some(w) = l.weapons.get(s.weapon).filter(|w| l.reach.is_none() || hand_still(p, w, s.weapon)) {
            if let Some((h, m)) = w.second_hand.and_then(|m| side_of(m.0).map(|h| (h, m))).filter(|(h, _)| up[*h].is_none()) {
                up[h] = Some((s.weapon, m, s.recoil));
            }
        }
    }
    // the hand the gun in hand is in, whether it is in it now or not
    let main = l.weapons.get(p.weapon).and_then(|w| w.in_hand).and_then(|m| side_of(m.0));
    let wo = l.model.world(over);
    // ---- each gun's place: its hold, moved into the arms' reach ----
    // (each arm's shoulder and reach in the pose)
    let shoulder = |h: usize| place_of(&world[limbs.arms[h].upper]);
    let length = |h: usize| {
        let arm = limbs.arms[h];
        shoulder(h).distance(place_of(&world[arm.fore])) + place_of(&world[arm.fore]).distance(place_of(&world[arm.hand]))
    };
    // (how far back along a gun's barrel the off hand's goal on it may slide, as a vector: `OFF_SLIDE`, keeping
    // `OFF_GAP` from the gun hand's wrist; `gun` the gun in the model's space)
    let slide_of = |gun: &Mat4, shape: &GunShape, hand_at: Vec3, goal: Vec3| {
        let barrel = gun.transform_vector3(shape.barrel).normalize_or(Vec3::NEG_Z);
        -barrel * OFF_SLIDE.min(((goal - hand_at).dot(barrel) - OFF_GAP).max(0.0))
    };
    // (per hand with a gun up: its shape, its mount under the hand as the pose has it, its grip's place in the camera's
    // space before the wall's retract, its toe and its kick; and how far it was moved into reach)
    let mut placed: [Option<(GunShape, Mat4, Vec3, f32, f32)>; 2] = [None; 2];
    let mut moved = [0.0f32; 2];
    for h in 0..2 {
        let Some((weapon, (bone, mr, mt), kick)) = up[h] else { continue };
        let side = if h == 0 { 1.0 } else { -1.0 };
        let w = &l.weapons[weapon];
        let (shape, hold) = (GunShape::of(w), r.holds[w.def.weapon_type.clamp(0, 2) as usize]);
        let mount = world[limbs.arms[h].hand].inverse() * world[bone] * Mat4::from_rotation_translation(mr, mt);
        let grip = hold.place(side, kick, 0.0);
        let gun = into * hold_gun(&shape, grip, hold.toe * side, kick, ray, r.aim_at);
        let held = gun * mount.inverse();
        // (the off hand, free of a gun of its own, holds this one as far as the stance's clip has it on the gun: its
        // wrist near the gun's line in `base`, and its place relative to the gun hand there)
        let o = 1 - h;
        let off = (up[o].is_none() && main != Some(o) && !busy(o)).then(|| {
            let line = wb[bone] * Mat4::from_rotation_translation(mr, mt);
            let wrist = place_of(&wb[limbs.arms[o].hand]);
            let d = reach::distance_to_segment(wrist, line.transform_point3(w.grip), line.transform_point3(w.muzzle.point));
            let goal = place_of(&(held * wb[limbs.arms[h].hand].inverse() * wb[limbs.arms[o].hand]));
            OffHold { goal, slide: slide_of(&gun, &shape, place_of(&held), goal), shoulder: shoulder(o), reach: OFF_REACH * length(o),
                      share: 1.0 - smooth((d - OFF_NEAR) / (OFF_FAR - OFF_NEAR)) }
        });
        // (the line under the eyes, in the model's space: `n . w <= c` with n the camera's (0, 1, HAND_LOW_SLOPE))
        let n = into.transform_vector3(Vec3::new(0.0, 1.0, HAND_LOW_SLOPE));
        let low = (n, n.dot(place_of(&into)) - HAND_LOW);
        let shift = into.inverse().transform_vector3(within_reach(place_of(&held), (shoulder(h), GUN_REACH * length(h)), low, off));
        let eased = match r.moved[h] {
            Some(was) if !fresh => was + (shift - was) * k(REACH_TIME),
            _ => shift,
        };
        (r.moved[h], moved[h]) = (Some(eased), eased.length());
        placed[h] = Some((shape, mount, grip + eased, hold.toe * side, kick));
    }
    // (the wall: the guns and the hands drawn back by what the camera's forward ray leaves of their length ahead of the
    // eyes)
    let room = ray_hit(at, turn * Vec3::NEG_Z, WALL_LOOK).unwrap_or(WALL_LOOK);
    let most = placed.iter().flatten().map(|(shape, _, grip, _, _)| -grip.z + shape.reach() + WALL_MARGIN - room).fold(0.0f32, f32::max);
    r.retract += (most.clamp(0.0, RETRACT_MAX) - r.retract) * k(RETRACT_TIME);
    // ---- each gun hand's goal ----
    let torso = turn_of(&world[limbs.torso]);
    let mut aim: [Option<Mat4>; 2] = [None; 2];
    let mut want = [0.0f32; 2];
    let mut offset = [0.0f32; 2];
    for h in 0..2 {
        let hand = limbs.arms[h].hand;
        let held = match placed[h] {
            Some((shape, mount, grip, toe, kick)) => {
                // (the hand that holds the gun there in its mount)
                let held = hold_gun(&shape, grip + Vec3::Z * r.retract, toe, kick, ray, r.aim_at) * mount.inverse();
                (r.last[h], want[h]) = (Some(held), 1.0);
                Some(held)
            }
            None if main == Some(h) && !busy(h) && r.last[h].is_some() => {
                want[h] = 1.0;
                r.last[h]
            }
            None if r.weights[h] > 0.0 => r.last[h],
            None => {
                (r.last[h], r.moved[h]) = (None, None);
                None
            }
        };
        let Some(held) = held else { continue };
        // the clips' offset from the stance, in the torso's frame (a reload, a switch, a throw, an item, a pickup), at
        // `OVER_SHARE`; one that takes the hand far from it hands the arm to the clip (`OVER_NEAR`, `OVER_FAR`)
        let rel = |w: &[Mat4]| w[limbs.torso].inverse() * w[hand];
        let (b, o) = (rel(&wb), rel(&wo));
        let shift = torso * (place_of(&o) - place_of(&b));
        let spin = Quat::IDENTITY.slerp(torso * (turn_of(&o) * turn_of(&b).inverse()) * torso.inverse(), r.over.2);
        offset[h] = shift.length();
        want[h] *= 1.0 - smooth((offset[h] - r.over.0) / (r.over.1 - r.over.0).max(1e-3));
        let m = into * held;
        aim[h] = Some(Mat4::from_rotation_translation((spin * turn_of(&m)).normalize(), place_of(&m) + shift * r.over.2 + bob.clamp_length_max(BOB_MAX) * BOB_SHARE));
    }
    // ---- the IK: the gun hands, each blended from the pose by its weight; then the off hand on the gun as drawn ----
    let pole = |h: usize| torso * limbs.torso_rest.inverse() * POLES[h];
    let blend = |pose: &mut [(Quat, Vec3)], ik: &[(Quat, Vec3)], arm: reach::Bones, e: f32| {
        if e > 0.0 {
            for b in [arm.upper, arm.fore, arm.hand] {
                pose[b].0 = pose[b].0.slerp(ik[b].0, e).normalize();
            }
        }
    };
    let mut ik = pose.to_vec();
    for h in 0..2 {
        r.weights[h] = if fresh { want[h] } else { r.weights[h] + (want[h] - r.weights[h]) * k(IK_TIME) };
        if want[h] == 0.0 && r.weights[h] < 0.01 {
            r.weights[h] = 0.0;
        }
        let Some(g) = aim[h] else { continue };
        reach::two_bone(&l.model, &mut ik, limbs.arms[h], place_of(&g), pole(h));
        reach::set_world_rot(&l.model, &mut ik, limbs.arms[h].hand, turn_of(&g));
        blend(pose, &ik, limbs.arms[h], smooth(r.weights[h]));
    }
    let mut off: [Option<Mat4>; 2] = [None; 2];
    let mut follow = [0.0f32; 2];
    if let Some((gh, (weapon, (bone, mr, mt), _))) = (0..2).find_map(|h| up[h].filter(|_| aim[h].is_some()).map(|u| (h, u))) {
        let o = 1 - gh;
        if aim[o].is_none() && !busy(o) {
            // (how near the gun's line the off hand's wrist is, in the pose: on a rifle's fore end or a pistol's grip)
            let w = &l.weapons[weapon];
            let gun = world[bone] * Mat4::from_rotation_translation(mr, mt);
            let wrist = place_of(&world[limbs.arms[o].hand]);
            let d = reach::distance_to_segment(wrist, gun.transform_point3(w.grip), gun.transform_point3(w.muzzle.point));
            follow[o] = 1.0 - smooth((d - OFF_NEAR) / (OFF_FAR - OFF_NEAR));
            if follow[o] > 0.0 || r.follow[o] > 0.0 {
                // (its place on the gun relative to the gun hand, as the pose had it, on the gun hand as it is drawn now,
                // slid back along the barrel as far as it must to be in reach)
                let on_gun = world[limbs.arms[gh].hand].inverse() * world[limbs.arms[o].hand];
                let drawn = l.model.world(pose);
                let g = drawn[limbs.arms[gh].hand] * on_gun;
                let gun = drawn[bone] * Mat4::from_rotation_translation(mr, mt);
                let hold = OffHold { goal: place_of(&g), slide: slide_of(&gun, &GunShape::of(w), place_of(&drawn[limbs.arms[gh].hand]), place_of(&g)),
                                     shoulder: shoulder(o), reach: OFF_REACH * length(o), share: 1.0 };
                let g = Mat4::from_translation(hold.slide * slide_into_reach(&hold)) * g;
                reach::two_bone(&l.model, &mut ik, limbs.arms[o], place_of(&g), pole(o));
                reach::set_world_rot(&l.model, &mut ik, limbs.arms[o].hand, turn_of(&g));
                off[o] = Some(g);
            }
        }
    }
    for h in 0..2 {
        r.follow[h] = if fresh { follow[h] } else { r.follow[h] + (follow[h] - r.follow[h]) * k(IK_TIME) };
        if follow[h] == 0.0 && r.follow[h] < 0.01 {
            r.follow[h] = 0.0;
        }
        if off[h].is_some() {
            blend(pose, &ik, limbs.arms[h], smooth(r.follow[h]));
        }
    }
    // test hook: BF_FIRST_PERSON_LOG=1 - twice a second (and on the first step) the eyes, how much of the head's bob
    // they took out, the wall's draw back, and each arm: its weights, its wrist and shoulder in the camera's space
    // (right, up, ahead as -z), how far short of its goal the wrist is (an arm that can't reach), its length
    if log {
        r.log_at = p.sim_time + log_every();
        let done = l.model.world(pose);
        let seen = (into.inverse()).to_owned();
        let mut arms = String::new();
        for h in 0..2 {
            let arm = limbs.arms[h];
            let wrist = place_of(&done[arm.hand]);
            let goal = aim[h].or(off[h]);
            let short = goal.map_or(0.0, |g| place_of(&g).distance(wrist));
            let length = place_of(&done[arm.upper]).distance(place_of(&done[arm.fore])) + place_of(&done[arm.fore]).distance(wrist);
            arms += &format!(" | {}: weight {:.2} follow {:.2}{} clips' offset {:.2} m, moved in {:.3} m, wrist {:.3} (the clip's {:.3}) short {:.3} m, elbow {:.3}, shoulder {:.3}, arm {:.2} m",
                             ["right", "left"][h], r.weights[h], r.follow[h], up[h].map_or(String::new(), |u| format!(" {}", l.weapons[u.0].def.label)), offset[h], moved[h],
                             seen.transform_point3(wrist), seen.transform_point3(place_of(&world[arm.hand])), short, seen.transform_point3(place_of(&done[arm.fore])),
                             seen.transform_point3(place_of(&done[arm.upper])), length);
        }
        println!("t={:.2} first person body: eye {at:.3}, its bob smoothed {:.3} m, retract {:.3}, the head's bone {:.3} and the torso's {:.3} in the camera's space{arms}",
                 p.sim_time, bob.length(), r.retract, seen.transform_point3(place_of(&done[sk.los.0])), seen.transform_point3(place_of(&done[limbs.torso])));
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

    /// After the camera and the guns have been placed: the body view's state for the next frame and its mesh cut. While
    /// the view draws the body and the camera is within `BODY_OUT` of the eyes: the character keeps its `Raise` (its
    /// `at` cleared, for its next step to set), its aimed stance (`Player::fp_ready`; not while a cutscene holds or walks
    /// it: its script's start holds it some seconds before the cutscene's camera is the view, and the raised stance would
    /// show through them), the shots' rule for a body in the way (`Player::view_near`, `body_ahead`), and its meshes
    /// cut (`cut`); at any other time (the other view, the view off or suspended, control passed to another character,
    /// or a new body) none of them, the meshes put back whole. Every other character has none.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(mut fp: ResMut<FirstPerson>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, children: Query<&Children>,
                 skins: Query<&Mesh3d, With<SkinnedMesh>>, mut meshes: ResMut<Assets<Mesh>>) {
        let root = player.loaded.as_ref().map(|l| l.root);
        let body = fp.seen == Some(Body::Body) && near_eyes(&player);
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
        // (and the shots' rule: in the body view they leave the eye when a wall or a body is nearer than the hand's
        // muzzle; the gun view's is `viewmodel`'s, and neither view leaves it set)
        if body {
            let (eye, turn) = camera::view(&player);
            let near = body_ahead(&player, &squad, eye, turn * camera::crosshair_local(&player), BODY_LOOK);
            player.view_near = Some(near.unwrap_or(f32::INFINITY));
        } else if !fp.shown {
            player.view_near = None;
        }
        if fp.headless.root == wanted {
            return;
        }
        // (the body that was cut is whole again; a body that's gone leaves nothing to restore)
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
            println!("first person body: {} triangles of {} after the head's cut and its {caps} caps, {} meshes", triangles.0, triangles.1, kept.len());
        }
        fp.headless = Filter { root: Some(root), cut: kept, always: fp.headless.always };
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

    /// The body view's held gun: its grip lands at the hold's place (mirrored for the left hand), its barrel aimed from
    /// its muzzle at the crosshair's ray `aim_at` out (no toe), and a kick draws it back toward the camera and tips its
    /// muzzle up.
    #[test]
    fn a_held_gun_is_at_its_hold_and_aimed_at_the_crosshair() {
        let gun = GunShape { grip: Vec3::new(0.0, -0.05, 0.1), muzzle: Hardpoint { point: Vec3::new(0.0, 0.0, -0.5), rot: Quat::IDENTITY }, barrel: Vec3::NEG_Z };
        let hold = Hold { grip: Vec3::new(0.15, -0.2, -0.35), toe: 0.0 };
        let ray = Vec3::new(0.0, 0.1, -1.0).normalize();
        for side in [1.0f32, -1.0] {
            let m = hold_gun(&gun, hold.place(side, 0.0, 0.0), hold.toe * side, 0.0, ray, 24.0);
            let grip = m.transform_point3(gun.grip);
            assert!((grip - Vec3::new(0.15 * side, -0.2, -0.35)).length() < 1e-5, "the grip at the hold");
            let muzzle_from = Vec3::new(0.15 * side, -0.2, -0.35 - gun.reach());
            let want = (ray * 24.0 - muzzle_from).normalize();
            assert!((m.transform_vector3(Vec3::NEG_Z) - want).length() < 1e-4, "the barrel at the crosshair's ray");
            assert!((m.transform_vector3(Vec3::X)).y.abs() < 1e-4, "no roll: the gun's right stays level");
        }
        let kicked = hold_gun(&gun, hold.place(1.0, 1.0, 0.0), hold.toe, 1.0, ray, 24.0);
        assert!((kicked.transform_point3(gun.grip).z - (-0.35 + KICK_BACK)).abs() < 1e-5, "drawn back by the kick");
        let (calm, up) = (hold_gun(&gun, hold.place(1.0, 0.0, 0.0), hold.toe, 0.0, ray, 24.0).transform_vector3(Vec3::NEG_Z), kicked.transform_vector3(Vec3::NEG_Z));
        assert!(up.y > calm.y, "the muzzle tips up");
        assert!((hold.place(1.0, 0.0, 0.1).z - (-0.25)).abs() < 1e-6, "drawn back by a wall");
    }

    /// A gun held out of reach comes in: a goal in reach of its shoulder isn't moved, one 1 m out from a shoulder whose
    /// reach is 0.6 m comes 0.4 m straight in, and with the off hand's goal out of its own reach as well both end within
    /// theirs, at the least shift that does it (here the off hand's alone, which leaves the gun hand in reach); an off
    /// hand with no hold on the gun (its share 0) doesn't count, and half a hold moves it half way between.
    #[test]
    fn a_hold_out_of_reach_comes_in() {
        // (no line to keep under)
        let free = (Vec3::Y, 10.0);
        assert_eq!(within_reach(Vec3::new(0.0, 0.0, -0.5), (Vec3::ZERO, 0.6), free, None), Vec3::ZERO);
        let alone = within_reach(Vec3::new(0.0, 0.0, -1.0), (Vec3::ZERO, 0.6), free, None);
        assert!((alone - Vec3::new(0.0, 0.0, 0.4)).length() < 1e-5);
        // (the off hand 0.3 m left of the gun hand, its shoulder 0.5 m left of the gun's)
        let (goal, off_goal) = (Vec3::new(0.0, 0.0, -1.0), Vec3::new(-0.3, 0.0, -1.0));
        let gun = (Vec3::ZERO, 0.6);
        let off = OffHold { goal: off_goal, slide: Vec3::ZERO, shoulder: Vec3::new(-0.5, 0.0, 0.0), reach: 0.5, share: 1.0 };
        let both = within_reach(goal, gun, free, Some(off));
        assert!((goal + both).distance(gun.0) <= 0.6 + 2e-3, "the gun hand in reach");
        assert!((off_goal + both).distance(off.shoulder) <= 0.5 + 2e-3, "the off hand in reach");
        let centre = off.shoulder - off_goal;
        let least = centre * (1.0 - 0.5 / centre.length());
        assert!(both.distance(least) < 5e-3, "the least shift: {both} for {least}");
        assert_eq!(within_reach(goal, gun, free, Some(OffHold { share: 0.0, ..off })), alone);
        let half = within_reach(goal, gun, free, Some(OffHold { share: 0.5, ..off }));
        assert!((half - (alone + both) * 0.5).length() < 1e-5);
        // (a slide back toward the shoulder: the off hand's goal slid in reach needs less of a move, and all of it when
        // the slide alone reaches)
        let slid = within_reach(goal, gun, free, Some(OffHold { slide: Vec3::new(0.0, 0.0, 0.3), ..off }));
        assert!(slid.length() < both.length() - 0.05, "less of a move with a slide: {slid}");
        let far = OffHold { slide: Vec3::new(0.0, 0.0, 0.8), ..off };
        assert!((within_reach(goal, gun, free, Some(far)) - alone).length() < 5e-3, "the slide reaches: the gun hand's move alone");
        // (a line 0.3 m under the eyes at their plane, rising 0.3 per m ahead: a goal in reach but above it goes down to
        // it, one under it isn't moved)
        let n = Vec3::new(0.0, 1.0, HAND_LOW_SLOPE);
        let low = (n, -HAND_LOW);
        let beside = within_reach(Vec3::new(0.2, -0.1, 0.0), (Vec3::new(0.1, 0.0, 0.6), 0.7), low, None);
        assert!(n.dot(Vec3::new(0.2, -0.1, 0.0) + beside) <= -HAND_LOW + 2e-3, "under the line: {beside}");
        assert!(beside.y < -0.15, "down out of the picture: {beside}");
        assert_eq!(within_reach(Vec3::new(0.15, -0.25, -0.35), (Vec3::new(0.2, -0.25, 0.2), 0.65), low, None), Vec3::ZERO);
    }

    /// The off hand's slide along the gun: none for a goal in reach, the least that brings it in reach (here 0.2 m of a
    /// 0.5 m slide toward the shoulder, 0.4 of it), and where nothing on the slide is in reach the point nearest the
    /// shoulder.
    #[test]
    fn the_off_hand_slides_to_its_reach() {
        let hold = OffHold { goal: Vec3::new(0.0, 0.0, -0.7), slide: Vec3::new(0.0, 0.0, 0.5), shoulder: Vec3::ZERO, reach: 0.5, share: 1.0 };
        assert_eq!(slide_into_reach(&OffHold { goal: Vec3::new(0.0, 0.0, -0.4), ..hold }), 0.0);
        assert!((slide_into_reach(&hold) - 0.4).abs() < 1e-5);
        let past = OffHold { goal: Vec3::new(0.8, 0.0, -0.3), ..hold };
        assert!((slide_into_reach(&past) - 0.6).abs() < 1e-5, "nearest the shoulder: {}", slide_into_reach(&past));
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
