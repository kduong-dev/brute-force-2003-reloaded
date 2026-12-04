//! The first-person view (#268, #465, **demo-own**: Brute Force is third-person and has no first-person
//! camera, the follow camera of play_camera.rs stays the default and the faithful view). The product
//! owner's option, toggled in play with P: the camera sits at the controlled character's eyes and
//! turns with the aim the demo already has, and the character's whole body is drawn on its own clips,
//! the head and the neck left out of its meshes (`headless`: each skinned mesh cut where the skin's weight
//! on the head's bones reaches half, the cut closed with caps), so looking far down shows the feet below the
//! raised arms (viewer/docs/play/first-person.md). A two-bone IK on each arm (`raise`, in play.rs `step_player`
//! after the clips, the overlays and the aim and before the joints are written) brings the gun hand to a
//! place in the lower right of the picture, the gun aimed at the crosshair while the character aims, fires,
//! steps sideways or crouches (`HOLDS`) and carried lower otherwise, its barrel tipped down and swinging with the stride
//! (`LOWERED`, `Raise::lift`, #468); the off hand follows its grip on the gun (on a rifle's fore end, a pistol's grip; a heavy gun's side handle, its `off_hand_attach`,
//! `on_handle`, let go in its reload and kept under the eyes then, `keep_low`); the
//! game's upper-body clips (a reload, a switch, a throw, an item's use, a pickup) play as an offset from
//! that place, at half, so they keep their motion. (#268's other body, the gun alone in front of the camera
//! on procedural motion, is gone, #465: the product owner kept this one.)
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
//! eyes on the way in and out, and drawn again once the camera is at the eyes and the arms are raised, the
//! head cut out of the meshes. It casts its own shadow, without the head.
//!
//! **The shots** leave the muzzle of the raised gun in the hand, toward what the crosshair is on, as always,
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
//! P at those times of the controlled character's clock; `BF_FIRST_PERSON_HOLD` sets the holds,
//! `BF_FIRST_PERSON_AIM` the distance the guns are aimed at, `BF_FIRST_PERSON_EYE_TIME` the eyes' smoothing,
//! `BF_FIRST_PERSON_OVER` the clips' offset that hands a raised arm to its clip and the share of it laid on the
//! hold; `BF_FIRST_PERSON_IK=0` leaves the arms as the clips have them, `BF_FIRST_PERSON_READY=1` keeps the gun raised
//! all the time (the default carries it lowered until the aim or a shot, `LOWERED`), `BF_FIRST_PERSON_LOWER` sets the lowered
//! holds, `BF_FIRST_PERSON_LOWLINE` the line under the eyes the carried gun's hand keeps under (`HAND_LOW_CARRIED`),
//! `BF_FIRST_PERSON_SWING` the share of the carry clips' swing laid on the carried gun (`SWING_SHARE`; 0 none),
//! `BF_FIRST_PERSON_HANDLE` how far in along a heavy gun's side handle the off hand grips; `BF_FIRST_PERSON_HEADLESS=1` cuts the head out of the controlled character's
//! body in the third person too and `BF_FIRST_PERSON_OUT=<right>,<up>,<back>` moves the camera off the eyes (to
//! look at the cut and the raised arms from outside); `BF_FIRST_PERSON_LOG=1` prints each change of state, the
//! cut's triangles and twice a second the eyes, the gun's lift, the view's turn, the swing, the muzzle's place in the
//! picture and the arms (`BF_FIRST_PERSON_LOG=<s>`, a time under 0.5, logs them that often).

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
/// clip-plane-near, play_camera.rs `NEAR`); the raised arms and the gun's stock come closer than that to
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

/// How far the crosshair's ray the barrel is aimed at (m): the gun points at where the ray is this far
/// from the eyes, so its long axis runs forward and inward to the crosshair (the muzzle is a few tens of
/// centimetres off the ray: the nearer the more it would toe in, and a gun aimed at what the crosshair is
/// on swung up at every near wall). The demo's choice (BF_FIRST_PERSON_AIM overrides it).
const AIM_AT: f32 = 24.0;

/// The kick with a shot (`Player::recoil`, 1 at the shot and falling by exp(-16 t)): the held gun drawn back
/// toward the camera, m, and its muzzle's rise, rad (`Hold::place`, `hold_gun`). The demo's choice (the third
/// person's kick along the barrel is 4 cm, play.rs `weapon_fx`, which the gun in the hand keeps on top).
const KICK_BACK: f32 = 0.05;
const KICK_UP: f32 = 0.05;

/// How far along the crosshair's ray from the eye a shot leaves when something is nearer on it than the
/// raised gun's muzzle (m): as the scope's (`cam + ray * 0.3`, play.rs `step_player`).
const EYE_SHOT: f32 = 0.3;

/// The gun's clearance from a wall: its length ahead of the eyes and this much more (m) must fit in
/// the room the camera's forward ray leaves, else the gun is drawn back toward the camera by the
/// difference, at most RETRACT_MAX (m), so it doesn't poke through (a wall nearer than the muzzle still
/// is: the shot then leaves the eye, `shot_origin`). It closes by RETRACT_TIME s; the gun and the hands
/// holding it are drawn back together. The demo's choice.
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

/// How a class of gun is held up in the body view (`WeaponDef::weapon_type`: 0 a pistol, 1 a rifle, 2 a
/// cannon): where the gun's trigger grip goes in the camera's space (m: right, up, ahead as -z; a gun in the
/// left hand at its mirror) and how far its barrel is turned in toward the middle of the picture on top of its
/// aim at the crosshair's ray `AIM_AT` m out (degrees). The gun is the character's own at its own size, held by
/// its own hand in its mount (`HeldWeapon::in_hand`, the game's hardpoints); the place is the hand's goal for
/// the arm's IK (`raise`), so it must be in reach of the shoulders and leave the off hand its grip on a rifle's
/// fore end. **The demo's choice, a guess tuned by eye** on the four characters (BF_FIRST_PERSON_HOLD overrides
/// it, `<class>=<x>,<y>,<z>[,<toe>]`): the gun in the lower right of the picture, held close under the eye as a
/// shouldered gun is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hold {
    grip: Vec3,
    toe: f32,
    /// how far the barrel is tipped down from its aim (degrees about the camera's right): 0 for the raised holds, which
    /// aim at the crosshair; the lowered holds carry the gun angled down (`LOWERED`)
    pitch: f32,
}

impl Hold {
    /// The hold `t` of the way from `self` to `to` (the grip, the toe and the pitch each linearly): the lowered hold
    /// to the raised one as the ready pose comes in (`Raise::lift`).
    fn lerp(&self, to: &Hold, t: f32) -> Hold {
        Hold { grip: self.grip.lerp(to.grip, t), toe: self.toe + (to.toe - self.toe) * t, pitch: self.pitch + (to.pitch - self.pitch) * t }
    }
}

/// The raised holds by class (0 pistols, 1 rifles, 2 the heavy guns), the demo's guesses above (the table in
/// viewer/docs/play/first-person.md), the gun aimed (`Raise::lift` 1). The heavy guns' isn't reached: the reach moves the gun in
/// for the off hand on its side handle (`on_handle`, its grip `HANDLE_INWARD` in from the handle's end: 0.5-0.8 m standing,
/// Tex's 0.52 and Brutus's 0.69 raised, 0.53-0.56 and 0.77 carried, `BF_FIRST_PERSON_LOG`'s `moved in`), its grip near
/// the eyes' plane, while the hand holds it.
const HOLDS: [Hold; 3] = [
    Hold { grip: Vec3::new(0.15, -0.19, -0.40), toe: 5.0, pitch: 0.0 },
    Hold { grip: Vec3::new(0.15, -0.21, -0.34), toe: 3.0, pitch: 0.0 },
    Hold { grip: Vec3::new(0.19, -0.26, -0.36), toe: 3.0, pitch: 0.0 },
];

/// The holds by class while the gun is carried (`Raise::lift` 0: not aiming, not within `aim_hold` of a shot, not stepping
/// sideways, not held up by a skill or a special set, `lift_goal`): the barrel tipped down from its aim, so the gun stays in
/// the lower right of the picture angled at the ground, both hands on a rifle or a heavy gun and one on a pistol
/// (`PISTOL_CLASS`). What shows the gun lowered is the barrel's angle and the carry clips' swing (`SWING_SHARE`); the arms'
/// reach keeps the gun hand under a line beneath the eyes either way, higher while the gun is carried (`HAND_LOW_CARRIED`
/// against the raised `HAND_LOW`). The grips are not lower than the raised holds': the gun went out of the picture at the
/// bottom edge when they were (Tex's Minigun at 0.30 under the eyes). A heavy gun's is its raised hold: not tipped down
/// (Brutus's, whose eyes are 0.6 m ahead of his shoulders, went out of the picture's bottom edge at 3 degrees; Tex's showed
/// at 8), and not higher either: its arms' reach moves it in 0.5-0.8 m, and a grip 0.05 m over the raised one lifted Tex's
/// Minigun 4 cm in the 0.2 s it went down after an aim, the reach's ease (`REACH_TIME`) letting it sag back over the next
/// second (#468's tester). **The place and the angle are the demo's choice, a guess tuned by eye** on the four characters
/// (#468; BF_FIRST_PERSON_LOWER overrides it like BF_FIRST_PERSON_HOLD).
const LOWERED: [Hold; 3] = [
    Hold { grip: Vec3::new(0.15, -0.22, -0.38), toe: 5.0, pitch: 12.0 },
    Hold { grip: Vec3::new(0.15, -0.22, -0.34), toe: 3.0, pitch: 12.0 },
    Hold { grip: Vec3::new(0.19, -0.26, -0.36), toe: 3.0, pitch: 0.0 },
];

/// The share of the carry clips' swing laid on the lowered hold: each looping clip's hands, their place and turn in the
/// torso's frame at the clip's time less their mean over its cycle (`SwingTable`: what the walk's and the run's carry clips
/// add to the stance, the arms' swing and bob), by the clips' weights in the blend, so a lowered gun moves with the stride;
/// the whole swing (1.0) brought a running Tex's Minigun 0.3 m across the picture and up to the camera, so it is laid at 0.4.
/// The demo's choice, by eye.
const SWING_SHARE: f32 = 0.4;

/// The most a loop's swing moves a lowered gun (m) and turns it (radians), at `SWING_SHARE`: a clip whose hands go further
/// off their mean has its swing scaled down to these at its peak (`SwingTable::peak`), its shape kept. Tex's and Flint's
/// runs swing their guns 0.021-0.026 m and 0.05 rad at the most, Brutus's 0.064 m and 0.11 rad and Hawk's one-handed
/// pistol 0.072 m and 0.15 rad (BF_FIRST_PERSON_LOG's `swing`, the test map), which took the front of Brutus's carried
/// Minigun 15 degrees up and down the picture's lower edge at a run against Tex's 6 (the log's muzzle; #468's tester).
/// Tex's and Flint's peaks are under them. The demo's choice.
const SWING_MAX: (f32, f32) = (0.03, 0.06);

/// How many times a looping clip's hands are read over its cycle for its swing (`SwingTable`), evenly; a run's cycle is
/// 0.6-0.8 s, so about 20-25 ms apart, read between them linearly. The demo's choice.
const SWING_SAMPLES: usize = 32;

/// How fast the view's turn of the body (`Raise::turn`) follows its goal, the gun's yaw in the ready pose (`ready_yaw`; 1/s,
/// a first-order low-pass): play.rs's own for the gun's yaw in the pose (`Player::muzzle_off`, 1 - exp(-8 dt)), so the body
/// turns as #465's view, whose gun was always raised, turned it. The eyes are carried by the turn (`eye_heading`).
const TURN_FOLLOW: f32 = 8.0;

/// The weapon-type of the pistols (`WeaponDef::weapon_type` 0: the LZR-10, the Foley 356 Tact, the Kman Auto): carried, they
/// are held in the gun hand alone, as the carry clips hold them (Hawk's hangs at her side), and the off hand joins the
/// gun as it goes up (`Raise::lift`) into the ready clips' two-handed grip. Tex's carry clips leave his left hand 0.18 m
/// from his Foley's line, inside `OFF_NEAR`, and the view held it there as on the gun, an open palm over a pistol the reach
/// drew in 0.2 m and down to the picture's bottom edge (#468's tester).
const PISTOL_CLASS: i64 = 0;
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
/// `HAND_LOW` for the gun carried lowered (m), blended to `HAND_LOW` as the gun goes up (`Raise::lift`; not on the way
/// down to the crouch, where the gun goes up with this line kept, `line_share`). The raised line keeps a hand the reach
/// brings back beside the eyes out of the picture; a carried gun is meant to sit low in the picture, and under that
/// line Brutus's Minigun (his eyes 0.6 m ahead of his shoulders) was pinned 0.35 m under the eyes and out of the
/// picture's bottom edge, standing and walking (#468, the product owner: it should sit higher). The demo's choice, by
/// eye (BF_FIRST_PERSON_LOWLINE=<m> sets it).
const HAND_LOW_CARRIED: f32 = 0.2;
/// How far the line under the eyes rises per m ahead (m), with HAND_LOW above.
const HAND_LOW_SLOPE: f32 = 0.3;
/// How fast a gun's move into reach follows what the shoulders ask (the time constant, s): the shoulders swing and
/// twist with a run's stride (Tex's left one 0.1 m to and fro), which moved the gun across the picture with it; eased,
/// the gun keeps the stride's mean place and the off hand falls a little short of the fore end at its ends. Not past
/// an arm's whole length: the gun is moved in at once as far as that takes (`raise`). The demo's choice.
const REACH_TIME: f32 = 0.3;

/// How far ahead of the head's `los` the body view's eyes go along the aim's heading as the aim looks down (m, by the
/// square of the sine of the pitch below level: under 1 cm at the default -0.2 rad, 0.15 m at 60 degrees, 0.20 m at the
/// body view's 85, `camera::BODY_PITCH_DOWN`). From the `los` itself, 0.1-0.2 m ahead of the hips, the chest is right under the
/// eyes and hides the legs (Hawk's collar and Tex's vest filled the lower half of the picture at 80 degrees); from further
/// ahead the feet are seen below the raised arms as a person looking down at them sees them, the head bent forward (from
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
    /// the arms still raised to the eyes: to look at the raised arms, the gun and the head's cut from outside
    out: Vec3,
}

/// `HOLDS`, with BF_FIRST_PERSON_HOLD's changes: `<class>=<x>,<y>,<z>[,<toe>][;...]`, each class 0-2 a grip in the
/// camera's space (right, up, ahead as -z) and the toe-in (degrees), for tuning the holds without a build.
fn holds_from_env() -> [Hold; 3] {
    holds_from(HOLDS, "BF_FIRST_PERSON_HOLD")
}

/// `LOWERED`, with BF_FIRST_PERSON_LOWER's changes (`<class>=<x>,<y>,<z>[,<toe>[,<pitch>]][;...]`, as BF_FIRST_PERSON_HOLD).
fn lowered_from_env() -> [Hold; 3] {
    holds_from(LOWERED, "BF_FIRST_PERSON_LOWER")
}

/// `from` with the changes the variable `var` makes: `<class>=<x>,<y>,<z>[,<toe>[,<pitch>]]` entries joined by `;`.
fn holds_from(from: [Hold; 3], var: &str) -> [Hold; 3] {
    let mut holds = from;
    for entry in std::env::var(var).unwrap_or_default().split(';') {
        let Some((class, values)) = entry.split_once('=') else { continue };
        let v: Vec<f32> = values.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if let (Ok(c), [x, y, z, rest @ ..]) = (class.trim().parse::<usize>(), &v[..]) {
            if let Some(hold) = holds.get_mut(c) {
                *hold = Hold { grip: Vec3::new(*x, *y, *z), toe: rest.first().copied().unwrap_or(hold.toe), pitch: rest.get(1).copied().unwrap_or(hold.pitch) };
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

/// BF_FIRST_PERSON_OUT's offset of the camera from the eyes (`FirstPerson::out`): none without it.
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
/// On the way down the line under the eyes stays the carried one (`line_share`).
fn lift_goal(p: &Player, l: &Loaded) -> f32 {
    let knelt = matches!(p.action, Action::Crouching | Action::Crouched);
    if p.ready_pose || p.second.is_some() || (p.skill.special_motions && l.clips.special.is_some()) || knelt { 1.0 } else { 0.0 }
}

/// How far the gun hand's line under the eyes is the raised one (`HAND_LOW`) and not the carried one
/// (`HAND_LOW_CARRIED`), `lift` the lift's smoothstep and `action` the character's: the lift's, but none on the way
/// down to the crouch (`Action::Crouching`, stand2crouch), where the gun is raised (`lift_goal`). The kneel takes the
/// shoulders down and back, behind the eyes, which follow the drop late (`BODY_EYE_TIME`), and the raised line pinned
/// the hand the reach brings back there 0.09 m lower than the carried one, the shoulders the same: Brutus's Minigun
/// 9.8-20.5 degrees under the view's middle and half out of the picture's bottom for half a second (#468's tester),
/// 8.6-13 under the carried line. Carried through the kneel instead, his Bower 20's barrel, tipped down, sank under his
/// claw at the picture's bottom (11.9-15.9), where raised it stays in the picture (1.0-3.5 under the carried line,
/// 3.3-10 under the raised). The line goes down to the raised one as the crouch idle comes in, eased by the reach
/// (`REACH_TIME`); Tex's crouch is the same under either. The demo's choice (BF_FIRST_PERSON_LOG's muzzle and wrists,
/// `BF_TEST_CROUCH`).
fn line_share(action: Action, lift: f32) -> f32 {
    if matches!(action, Action::Crouching) { 0.0 } else { lift }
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
/// the gun the character's arms hold up, `hand_muzzle` (in the world, as the third person has it, the tracer starting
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
/// up, the hold's toe across by the hand's side) and down by `pitch` (degrees, the lowered holds') and up by the kick (`KICK_UP`, `kick` the gun's `Player::recoil`),
/// upright by its muzzle hardpoint's up with no roll (`gun_turn`), at its own size.
fn hold_gun(gun: &GunShape, grip: Vec3, toe: f32, pitch: f32, kick: f32, ray: Vec3, aim_at: f32) -> Mat4 {
    let from = grip + Vec3::NEG_Z * gun.reach();
    let barrel = Quat::from_rotation_x(-pitch.to_radians()) * Quat::from_rotation_y(toe.to_radians()) * (ray * aim_at - from).normalize_or(Vec3::NEG_Z);
    let turn = Quat::from_rotation_x(KICK_UP * kick) * gun_turn(barrel, gun.barrel, gun.muzzle.rot * Vec3::Y);
    Mat4::from_rotation_translation(turn, grip - turn * gun.grip)
}

/// How near an off hand is to holding a gun, as a pose has them (`off_grip`): its wrist's distance from the gun's line
/// from its trigger grip to its muzzle (m), and its support point's from the gun's FOREGRIP (`HeldWeapon::foregrip`,
/// the game's `off_hand_attach`), if the gun has one.
#[derive(Clone, Copy, Debug)]
struct OffGrip {
    line: f32,
    fore: Option<f32>,
}

impl OffGrip {
    /// The nearer of the two (m): the off hand holds the gun near either, `OFF_NEAR`.
    fn min(&self) -> f32 {
        self.fore.map_or(self.line, |f| f.min(self.line))
    }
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
/// grips the bar this far in instead, its turn the handle's, so the fist is nearer the middle and the gun's axis and the reach
/// moves the gun in less for it. **The demo's choice, not in the game's data** (the game's `off_hand_attach` is the FOREGRIP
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

/// Keeps the wrist of `arm` under the line beneath the eyes that the gun hand keeps under (`HAND_LOW`, rising
/// `HAND_LOW_SLOPE` per m ahead) while it is ahead of them: a wrist above the line is moved square to it, onto it, by
/// two-bone IK in the plane the arm bends in now, the hand's turn kept. `seen` takes the model's space to the camera's.
/// The move grows from nothing as the wrist crosses the line (the IK to the wrist's own place in its own plane leaves
/// the arm as it is), so it needs no ease. For the off hand let go of a heavy gun's handle in its reload (`raise`).
fn keep_low(model: &Character, pose: &mut [(Quat, Vec3)], arm: reach::Bones, seen: &Mat4) {
    let world = model.world(pose);
    let (shoulder, elbow, wrist) = (place_of(&world[arm.upper]), place_of(&world[arm.fore]), place_of(&world[arm.hand]));
    let at = seen.transform_point3(wrist);
    let n = Vec3::new(0.0, 1.0, HAND_LOW_SLOPE);
    let over = n.dot(at) + HAND_LOW;
    if at.z >= 0.0 || over <= 0.0 {
        return;
    }
    let goal = seen.inverse().transform_point3(at - n * (over / n.length_squared()));
    let along = (wrist - shoulder).normalize_or_zero();
    let bend = (elbow - shoulder) - along * (elbow - shoulder).dot(along);
    let turn = turn_of(&world[arm.hand]);
    reach::two_bone(model, pose, arm, goal, bend);
    reach::set_world_rot(model, pose, arm.hand, turn);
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
    /// the eyes' two low-passes (`BODY_EYE_TIME`), in the model's space: the second is the eyes
    eye: Option<[Vec3; 2]>,
    /// this frame's eyes in the world as the step placed them, which the arms are raised for, once it has (the camera
    /// goes to `eye` placed again on the root the collision leaves, `FirstPerson::begin`); cleared at each frame's end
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
    /// each gun's move into the arms' reach (`within_reach`, in the camera's space), eased (`REACH_TIME`), then as far as
    /// it must at once for both wrists to be within their arms' whole length
    moved: [Option<Vec3>; 2],
    /// the raised holds (`HOLDS`, BF_FIRST_PERSON_HOLD), read as it is made, as the settings below
    holds: [Hold; 3],
    /// the lowered holds (`LOWERED`, BF_FIRST_PERSON_LOWER)
    lowered: [Hold; 3],
    /// `HAND_LOW_CARRIED`, or BF_FIRST_PERSON_LOWLINE's value
    low_line: f32,
    /// `SWING_SHARE`, or BF_FIRST_PERSON_SWING's value
    swing: f32,
    /// `HANDLE_INWARD`, or BF_FIRST_PERSON_HANDLE's value
    handle: f32,
    /// the eyes' time constant (s): `BODY_EYE_TIME`, or BF_FIRST_PERSON_EYE_TIME's value
    eye_time: f32,
    /// how far ahead along the crosshair's ray the guns are aimed (m): `aim_at_from_env`, BF_FIRST_PERSON_AIM
    aim_at: f32,
    /// whether the arms are posed (BF_FIRST_PERSON_IK=0: not, the clips' arms as they are)
    ik: bool,
    /// the clips' offset over which a raised hand is handed to its clip and the share of it laid on the hold (`OVER_NEAR`,
    /// `OVER_FAR`, `OVER_SHARE`; BF_FIRST_PERSON_OVER=<near>,<far>[,<share>])
    over: (f32, f32, f32),
    /// how far the gun is raised, 0 carried (`LOWERED`) to 1 aimed (`HOLDS`): it follows its goal (`lift_goal`: the ready
    /// pose, a special set, the berserk's pair, the crouch) over the game's ready times in and out (`ready_times`, the motion set's
    /// blend of the clips, play.rs `fade`), linearly, the holds blended by its smoothstep. Moved first in each step, so
    /// the eyes, the holds and the swing all read this frame's
    lift: f32,
    /// the view's turn of the body against the aim (`turn_yaw`, `follow_turn`: the gun's yaw in the ready pose, low-passed);
    /// None until the step has set it
    turn: Option<f32>,
    /// the looping clips' hands over their cycles, by clip, made as each clip is first seen carried (`SwingTable`)
    swings: HashMap<usize, SwingTable>,
    /// the log's next time
    log_at: f32,
}

impl Default for Raise {
    /// A body view's state before its first step, its settings from the hooks.
    fn default() -> Self {
        let number = |var: &str, default: f32| std::env::var(var).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(default);
        Raise {
            root: None, skeleton: None, eye: None, at: None, weights: [0.0; 2], follow: [0.0; 2], last: [None; 2], retract: 0.0, moved: [None; 2],
            holds: holds_from_env(), lowered: lowered_from_env(), low_line: number("BF_FIRST_PERSON_LOWLINE", HAND_LOW_CARRIED),
            swing: number("BF_FIRST_PERSON_SWING", SWING_SHARE), handle: number("BF_FIRST_PERSON_HANDLE", HANDLE_INWARD),
            eye_time: number("BF_FIRST_PERSON_EYE_TIME", BODY_EYE_TIME), aim_at: aim_at_from_env(),
            ik: std::env::var("BF_FIRST_PERSON_IK").map_or(true, |v| v.trim() != "0"), over: over_from_env(), lift: 0.0, turn: None,
            swings: HashMap::new(), log_at: 0.0,
        }
    }
}

/// A looping clip's hands over its cycle, for the carry clips' swing (`SWING_SHARE`): each hand's place and turn in the
/// frame of the bone the clavicles hang from, read `SWING_SAMPLES` times evenly over the clip, right then left, and their
/// means over the cycle. A loop's swing is the hands' way off their mean at its time (`at`): the walk's and the run's arms'
/// swing and bob, nothing for a still loop (an idle, the crouch's), and none for the one-shots (a crouch's or a jump's
/// transition, a landing) whose hands go from one stance's place to another's. Taken from a running mean of the pose
/// instead, a change of stance was a swing until the mean caught up: the crouch turned Tex's lowered LZR-23 across the
/// picture, its stock at the camera, for a second (#468's tester), and the mean set to the pose while the gun went up
/// dropped a stride's swing in one frame (#468's review).
#[derive(Clone, Debug)]
struct SwingTable {
    /// each hand's place and turn in the torso's frame at `SWING_SAMPLES` even times over the cycle, right then left
    samples: [Vec<(Vec3, Quat)>; 2],
    /// each hand's mean place and turn over the cycle
    mean: [(Vec3, Quat); 2],
    /// each hand's farthest way off its mean over the cycle: its place's (m) and its turn's (radians), for `SWING_MAX`
    peak: [(f32, f32); 2],
}

impl SwingTable {
    /// The table of clip `clip`, its hands read in the torso's frame (`limbs`) as `Character::pose` poses it.
    fn of(l: &Loaded, game: &Game, limbs: &Limbs, clip: usize) -> SwingTable {
        let duration = l.model.anims.get(clip).map_or(1.0, |a| a.duration.max(1e-3));
        let mut samples: [Vec<(Vec3, Quat)>; 2] = [Vec::with_capacity(SWING_SAMPLES), Vec::with_capacity(SWING_SAMPLES)];
        for k in 0..SWING_SAMPLES {
            let world = l.model.world(&l.model.pose(game, clip, duration * k as f32 / SWING_SAMPLES as f32, None, 0.0));
            for (h, s) in samples.iter_mut().enumerate() {
                let rel = world[limbs.torso].inverse() * world[limbs.arms[h].hand];
                s.push((place_of(&rel), turn_of(&rel)));
            }
        }
        SwingTable::from_samples(samples)
    }

    /// A table from its samples (each hand's, evenly over the cycle), its means taken: the places' average, and the turns'
    /// (summed on one side of the sphere, normalised: they are near one another); and each hand's peak off them.
    fn from_samples(samples: [Vec<(Vec3, Quat)>; 2]) -> SwingTable {
        let mean = [0, 1].map(|h| {
            let s = &samples[h];
            let Some(&(_, first)) = s.first() else { return (Vec3::ZERO, Quat::IDENTITY) };
            let at = s.iter().map(|x| x.0).sum::<Vec3>() / s.len() as f32;
            let sum = s.iter().fold(Vec4::ZERO, |acc, x| acc + if x.1.dot(first) < 0.0 { -Vec4::from(x.1) } else { Vec4::from(x.1) });
            (at, Quat::from_vec4(sum).normalize())
        });
        let peak = [0, 1].map(|h| {
            samples[h].iter().fold((0.0f32, 0.0f32), |(at, turn), x| (at.max(x.0.distance(mean[h].0)), turn.max(x.1.angle_between(mean[h].1))))
        });
        SwingTable { samples, mean, peak }
    }

    /// Hand `h`'s way off its mean `t` s into a clip of `duration` s: its place less the mean's and its turn from the mean's
    /// (on the near side, w >= 0), in the torso's frame, read linearly between the samples round the loop.
    fn at(&self, h: usize, t: f32, duration: f32) -> (Vec3, Quat) {
        let s = &self.samples[h];
        if s.is_empty() {
            return (Vec3::ZERO, Quat::IDENTITY);
        }
        let x = (t / duration.max(1e-3)).rem_euclid(1.0) * s.len() as f32;
        let (i, f) = ((x.floor() as usize).min(s.len() - 1), x.fract());
        let (a, b) = (s[i], s[(i + 1) % s.len()]);
        let turn = a.1.slerp(b.1, f) * self.mean[h].1.inverse();
        (a.0.lerp(b.0, f) - self.mean[h].0, if turn.w < 0.0 { -turn } else { turn })
    }
}

/// The body view's pass in the controlled character's step (play.rs `step_player`), after its clips, overlays, aim,
/// mirrored arm and reach have made `pose` and its root has moved, before the joints are written: so the shots, the
/// throws and the camera all see what is drawn. `base` is the pose as the locomotion blend left it and `over` with the
/// upper-body overlays laid on it (the switch, the reload, the item's use, the pickup, the throw, the alert, the skill's
/// toggle). Only while the body view is up (`Player::fp_body`).
///
///  - **The lift** first (`Raise::lift`): the gun goes up toward its goal (`lift_goal`: the ready pose, a special set, the
///    berserk's pair, the crouch) over the ready in-time and down over the out-time (`ready_times`), so the eyes' turn, the holds and
///    the swing all read this frame's.
///  - **The eyes**: the head's `los` point (h_0b51deb8) where the locomotion's pose (`base`) has it, moved by as much as
///    the torso the clavicles hang from is moved in `pose` but not turned with it (the upper-body clips' turn of the neck
///    and of the torso doesn't swing the eyes; a lean takes them along), in the model's space, through two low-passes
///    (`BODY_EYE_TIME`), so the head's bob is smoothed and its turn not taken; a jump's height and the root's move are
///    the root node's, followed at once. Carried over the root by the heading the body turns to (`eye_heading`), not the
///    one it has, so its turn after the aim doesn't swing them round the hips. Moved
///    ahead along the aim's heading as the aim looks down (`LOOK_DOWN_AHEAD`), kept off a wall from the column where the
///    root was last pushed out of the walls (`Player::prev_xz`; `EYE_CLEARANCE`, `place_eyes`), as this step's root hasn't
///    been yet. The arms are raised for these eyes (`Raise::at`). The camera goes to the eyes placed again on the root
///    the collision leaves (`FirstPerson::begin`), so near a wall the gun is off its hold by the collision's push.
///  - **The gun hand** to its hold (`LOWERED` carried to `HOLDS` raised by the gun's class, by the lift's smoothstep,
///    `hold_gun`): the hand that holds the gun in its mount there, in the camera's space, the gun aimed at the
///    crosshair's ray, a carried one's barrel tipped down and swung by the carry clips' hands (`SwingTable`,
///    `SWING_SHARE`, at most `SWING_MAX`; none on all fours). A hold out of the arms' reach is moved in, the least way
///    that brings the gun hand's wrist within its shoulder's reach (`GUN_REACH`), under a line below the eyes
///    (`HAND_LOW`, `HAND_LOW_CARRIED` carried) and the off hand within its own (`OFF_REACH`, its grip slid back along
///    the barrel up to `OFF_SLIDE` first), eased (`REACH_TIME`; `within_reach`), and at once as far as it must for both
///    wrists to be within their arms' whole length. Then the clips' offset from the stance (the hand's place and turn in
///    the torso's frame in `over` less in `base`, at `OVER_SHARE`) and `BOB_SHARE` of the head's bob the eyes took out,
///    at most `BOB_MAX`; an offset past `OVER_NEAR` hands the arm to its clip. Two-bone IK (play_reach.rs `two_bone`) with the elbow toward
///    its pole (`POLES`), the hand turned to hold the gun. The second hand's gun (Tex's berserk, a mirrored arm's) at the
///    mirror. A hand whose gun is out of it a moment (a switch, a pickup) keeps its last held place, the clip's offset
///    moving it; Kingman's hand on its way to and from his hip is his reach's.
///  - **The off hand** keeps its place on the gun (relative to the gun hand, as the pose had it, on the gun hand as it
///    is drawn), slid back along the barrel as far as it must to be in reach, while it is near the gun's line (`OFF_NEAR`,
///    `OFF_FAR`), else its clip's. A heavy gun's is on its handle (`on_handle`), as far as the clips have it near there
///    now (a reload lets go; raised, as the ready clips have it near there); let go in a reload, it is kept under the
///    line beneath the eyes (`keep_low`). A pistol's joins it as far as the gun is raised (`PISTOL_CLASS`).
///  - Each hand's weight eases in and out (`IK_TIME`); the arm's bones are blended from the pose to the IK's.
pub fn raise(p: &mut Player, l: &Loaded, game: &Game, pose: &mut [(Quat, Vec3)], base: &[(Quat, Vec3)], over: &[(Quat, Vec3)], dt: f32) {
    let Some(mut r) = p.fp_body.take() else { return };
    let fresh = r.root != Some(l.root);
    if fresh {
        // (the turn is `follow_turn`'s, set for this body before this pass)
        r = Raise { root: Some(l.root), skeleton: Skeleton::of(&l.model), turn: r.turn, ..Raise::default() };
    }
    // ---- how far the gun is raised (`lift_goal`: the ready pose, a special set, the berserk's two guns, the crouch), over
    // the game's ready times: the in-time as it goes up and the out-time as it comes down (`ready_times`, the clips' own
    // blend, play.rs `fade`); first, so the eyes, the holds and the swing read this frame's, and with or without the arms ----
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
        Some(limbs) if r.ik && !l.weapon_dropped && !l.weapons.is_empty() => limbs,
        _ => {
            if log {
                r.log_at = p.sim_time + log_every();
                println!("t={:.2} first person body: eye {at:.3}, its bob smoothed {:.3} m, lift {:.2}, turn {:.3} rad, no arms raised", p.sim_time, bob.length(),
                         r.lift, r.turn.unwrap_or(p.muzzle_off));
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
    // (where on each hand an item is held by its `off_hand_attach`: the model's SUPPORT_HAND hardpoint, when it is on
    // that hand's bone; the wrist for a hand without it)
    let support_at = |h: usize| l.model.hardpoints.get(&weapon::SUPPORT_HAND).filter(|(b, _)| *b == limbs.arms[h].hand).map(|&(_, hp)| hp);
    let support = |h: usize| support_at(h).map(|hp| hp.point);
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
    // (each hand's offset by the upper-body clips from its stance's place, in the torso's frame: `over` less `base`)
    let clips_offset = |h: usize| {
        let rel = |w: &[Mat4]| w[limbs.torso].inverse() * w[limbs.arms[h].hand];
        place_of(&rel(&wo)).distance(place_of(&rel(&wb)))
    };
    // ---- the carry clips' swing, per hand: each looping clip's hands at its time less their mean over its cycle
    // (`SwingTable`), by the clips' weights in the blend (`Player::layers`, which made `base`), as far as the gun is lowered
    // (`SWING_SHARE`); a one-shot's none, so a change of stance or of clips (a crouch, a jump, the ready set's fade) is no
    // swing. Laid on the gun before it is moved into the arms' reach, so the reach counts it (a run's start swung Tex's gun
    // beyond his left arm's) ----
    let torso = turn_of(&world[limbs.torso]);
    // (none on all fours: the dash's clip is no swing of a carried gun, the lowered hold as it is; and Kingman's fades out
    // as his arms are swapped for his left-side gun, play_mirror_arm.rs `MirrorArm::swap`: the tables' hands are the clips')
    let swapped = if l.mirror_arm.is_some() && l.reach.is_some() { reach::ease(p.hand) } else { 0.0 };
    let carried = if p.on_all_fours { 0.0 } else { (1.0 - smooth(r.lift)) * r.swing * (1.0 - swapped) };
    let mut swing_model = [Vec3::ZERO; 2];
    let mut swing_cam = [Vec3::ZERO; 2];
    let mut swing_spin = [Quat::IDENTITY; 2];
    let total: f32 = p.layers.iter().map(|x| x.weight).sum();
    if carried > 0.0 && total > 0.0 {
        // (by hand: the place, and the turn as a rotation vector, both in the torso's frame; each loop's scaled down to
        // `SWING_MAX` at its peak at the full share, so its shape is kept)
        let fit = |peak: f32, most: f32| if peak * r.swing > most { most / (peak * r.swing) } else { 1.0 };
        let mut sum = [(Vec3::ZERO, Vec3::ZERO); 2];
        for layer in p.layers.iter().filter(|x| !x.once) {
            let Some(duration) = l.model.anims.get(layer.clip).map(|a| a.duration) else { continue };
            let table = r.swings.entry(layer.clip).or_insert_with(|| SwingTable::of(l, game, &limbs, layer.clip));
            for (h, s) in sum.iter_mut().enumerate() {
                let (at, turn) = table.at(h, layer.time, duration);
                let (peak, share) = (table.peak[h], layer.weight / total);
                s.0 += at * (fit(peak.0, SWING_MAX.0) * share);
                s.1 += turn.to_scaled_axis() * (fit(peak.1, SWING_MAX.1) * share);
            }
        }
        for h in 0..2 {
            swing_model[h] = (torso * (sum[h].0 * carried)).clamp_length_max(SWING_MAX.0);
            swing_cam[h] = into.inverse().transform_vector3(swing_model[h]);
            swing_spin[h] = torso * Quat::from_scaled_axis((sum[h].1 * carried).clamp_length_max(SWING_MAX.1)) * torso.inverse();
        }
    }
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
    // (how much the off hand `o` holds the gun `w`, its grip `d` m from it in the clips' pose (`off_grip`): from `OFF_NEAR`
    // to `OFF_FAR`. A carried heavy gun's handle held unless an upper-body clip takes the hand off it (`clips_offset`: a
    // reload's hand to the magazine lets go): Brutus's dash on all fours and the carry clips' swing of the off arm put his
    // claw on the ground and off the Minigun's handle, the gun held by nothing in the middle of the picture (#468's tester).
    // Raised, as the ready clips have it, as #465's view held it: their side runs swing Brutus's left arm free of the gun
    // (1 m off it), his left shoulder behind the eyes, and held on the handle it pulled the gun out of the picture at its
    // lower right. A pistol's as far as the gun is raised, carried in the gun hand alone (`PISTOL_CLASS`))
    let lift = smooth(r.lift);
    let hold_share = |w: &HeldWeapon, d: f32, o: usize| {
        let d = if holds_handle(w) { d.min(clips_offset(o)) + (d - d.min(clips_offset(o))) * lift } else { d };
        (1.0 - smooth((d - OFF_NEAR) / (OFF_FAR - OFF_NEAR))) * if w.def.weapon_type == PISTOL_CLASS { lift } else { 1.0 }
    };
    // (the head's bob the hands keep, in the model's space: `BOB_SHARE` of what the eyes' smoothing took out, at most
    // `BOB_MAX`)
    let bob_kept = bob.clamp_length_max(BOB_MAX) * BOB_SHARE;
    // (per hand with a gun up: its shape, its mount under the hand as the pose has it, its grip's place in the camera's
    // space before the wall's retract, its toe, its pitch and its kick; and how far it was moved into reach)
    let mut placed: [Option<(GunShape, Mat4, Vec3, f32, f32, f32)>; 2] = [None; 2];
    let mut moved = [0.0f32; 2];
    for h in 0..2 {
        let Some((weapon, (bone, mr, mt), kick)) = up[h] else { continue };
        let side = if h == 0 { 1.0 } else { -1.0 };
        let w = &l.weapons[weapon];
        let class = w.def.weapon_type.clamp(0, 2) as usize;
        let (shape, hold) = (GunShape::of(w), r.lowered[class].lerp(&r.holds[class], lift));
        let mount = world[limbs.arms[h].hand].inverse() * world[bone] * Mat4::from_rotation_translation(mr, mt);
        let grip = hold.place(side, kick, 0.0);
        let gun = Mat4::from_translation(swing_model[h]) * into * hold_gun(&shape, grip, hold.toe * side, hold.pitch, kick, ray, r.aim_at);
        let held = gun * mount.inverse();
        // (the off hand, free of a gun of its own, holds this one as far as the stance's clip has it on the gun: near
        // the gun's line or its foregrip in `base` (`off_grip`), and its place relative to the gun hand there; `hold_share`.
        // A heavy gun's handle as far as the clips have it there now, in the pose: the gun is moved in 0.5-0.8 m for the
        // handle, and a reload's tilt of it from there, its grip beside the eyes, took the Minigun out of the picture for
        // the second the clip's hand is at the magazine; let go, the gun goes back out to its hold, `REACH_TIME`)
        let o = 1 - h;
        let off = (up[o].is_none() && main != Some(o) && !busy(o)).then(|| {
            let wh = if holds_handle(w) { &world } else { &wb };
            let d = off_grip(&(wh[bone] * Mat4::from_rotation_translation(mr, mt)), w, &wh[limbs.arms[o].hand], support(o)).min();
            // (a heavy gun's by its handle, which doesn't slide: the gun is moved in for it, `on_handle`)
            let goal = place_of(&on_handle(w, &gun, held * wb[limbs.arms[h].hand].inverse() * wb[limbs.arms[o].hand], support_at(o), r.handle));
            let slide = if holds_handle(w) { Vec3::ZERO } else { slide_of(&gun, &shape, place_of(&held), goal) };
            OffHold { goal, slide, shoulder: shoulder(o), reach: OFF_REACH * length(o), share: hold_share(w, d, o) }
        });
        // (the line under the eyes, in the model's space: `n . w <= c` with n the camera's (0, 1, HAND_LOW_SLOPE))
        let n = into.transform_vector3(Vec3::new(0.0, 1.0, HAND_LOW_SLOPE));
        let hand_low = r.low_line + (HAND_LOW - r.low_line) * line_share(p.action, lift);
        let low = (n, n.dot(place_of(&into)) - hand_low);
        let shift = into.inverse().transform_vector3(within_reach(place_of(&held), (shoulder(h), GUN_REACH * length(h)), low, off));
        let eased = match r.moved[h] {
            Some(was) if !fresh => was + (shift - was) * k(REACH_TIME),
            _ => shift,
        };
        // (and from there at once as far as it must for both wrists to be within their arms' whole length, the head's bob
        // the hands keep (`BOB_SHARE`, below) counted: the ease let Tex's left arm fall 0.07-0.09 m short of his Minigun's
        // handle for a quarter of a second as his run's lean took his shoulders back, #468's tester. No line under the eyes
        // here: that one is the ease's)
        let reached = into.transform_vector3(eased) + bob_kept;
        let whole = off.map(|x| OffHold { goal: x.goal + reached, reach: length(o), ..x });
        let eased = eased + into.inverse().transform_vector3(within_reach(place_of(&held) + reached, (shoulder(h), length(h)), (Vec3::ZERO, 0.0), whole));
        (r.moved[h], moved[h]) = (Some(eased), eased.length());
        placed[h] = Some((shape, mount, grip + eased + swing_cam[h], hold.toe * side, hold.pitch, kick));
    }
    // (the wall: the guns and the hands drawn back by what the camera's forward ray leaves of their length ahead of the
    // eyes)
    let room = ray_hit(at, turn * Vec3::NEG_Z, WALL_LOOK).unwrap_or(WALL_LOOK);
    let most = placed.iter().flatten().map(|(shape, _, grip, _, _, _)| -grip.z + shape.reach() + WALL_MARGIN - room).fold(0.0f32, f32::max);
    r.retract += (most.clamp(0.0, RETRACT_MAX) - r.retract) * k(RETRACT_TIME);
    // ---- each gun hand's goal ----
    let mut aim: [Option<Mat4>; 2] = [None; 2];
    let mut want = [0.0f32; 2];
    let mut offset = [0.0f32; 2];
    for h in 0..2 {
        let hand = limbs.arms[h].hand;
        let held = match placed[h] {
            Some((shape, mount, grip, toe, pitch, kick)) => {
                // (the hand that holds the gun there in its mount)
                let held = hold_gun(&shape, grip + Vec3::Z * r.retract, toe, pitch, kick, ray, r.aim_at) * mount.inverse();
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
        let spin = swing_spin[h] * Quat::IDENTITY.slerp(torso * (turn_of(&o) * turn_of(&b).inverse()) * torso.inverse(), r.over.2);
        offset[h] = shift.length();
        want[h] *= 1.0 - smooth((offset[h] - r.over.0) / (r.over.1 - r.over.0).max(1e-3));
        let m = into * held;
        aim[h] = Some(Mat4::from_rotation_translation((spin * turn_of(&m)).normalize(), place_of(&m) + shift * r.over.2 + bob_kept));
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
    // (for the log: the off hand's distances from holding the gun, and the gun: its index and its mount)
    let mut grip_seen: Option<(usize, OffGrip, usize, (usize, Quat, Vec3))> = None;
    if let Some((gh, (weapon, (bone, mr, mt), _))) = (0..2).find_map(|h| up[h].filter(|_| aim[h].is_some()).map(|u| (h, u))) {
        let o = 1 - gh;
        if aim[o].is_none() && !busy(o) {
            // (how near the off hand is to holding the gun, in the pose: on a rifle's fore end, a pistol's grip or a heavy
            // gun's side handle, `off_grip`; `hold_share`)
            let w = &l.weapons[weapon];
            let near = off_grip(&(world[bone] * Mat4::from_rotation_translation(mr, mt)), w, &world[limbs.arms[o].hand], support(o));
            grip_seen = Some((o, near, weapon, (bone, mr, mt)));
            follow[o] = hold_share(w, near.min(), o);
            if follow[o] > 0.0 || r.follow[o] > 0.0 {
                // (its place on the gun relative to the gun hand, as the pose had it, on the gun hand as it is drawn now,
                // slid back along the barrel as far as it must to be in reach)
                let on_gun = world[limbs.arms[gh].hand].inverse() * world[limbs.arms[o].hand];
                let drawn = l.model.world(pose);
                let gun = drawn[bone] * Mat4::from_rotation_translation(mr, mt);
                // (a heavy gun's by its handle, `on_handle`)
                let g = on_handle(w, &gun, drawn[limbs.arms[gh].hand] * on_gun, support_at(o), r.handle);
                let slide = if holds_handle(w) { Vec3::ZERO } else { slide_of(&gun, &GunShape::of(w), place_of(&drawn[limbs.arms[gh].hand]), place_of(&g)) };
                let hold = OffHold { goal: place_of(&g), slide, shoulder: shoulder(o), reach: OFF_REACH * length(o), share: 1.0 };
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
    // (a heavy gun's reload lets go of its handle (the hold read from the pose, above) and the off hand goes its clip's
    // way: Brutus's to his chest, which is under his eyes (they are 0.6 m ahead of his shoulders), so his claw filled the
    // upper left of the picture for two frames of his Minigun's reload; kept under the line beneath the eyes, as a gun
    // hand is: `keep_low`)
    if let Some(&(o, _, weapon, _)) = grip_seen.as_ref() {
        if p.reloading.is_some() && holds_handle(&l.weapons[weapon]) {
            keep_low(&l.model, pose, limbs.arms[o], &into.inverse());
        }
    }
    // test hook: BF_FIRST_PERSON_LOG=1 - twice a second (and on the first step) the eyes, how much of the head's bob
    // they took out, the gun's lift, the view's turn, the swing, the wall's draw back, the muzzle's place in the picture,
    // and each arm: its weights, its wrist and shoulder in the camera's space (right, up, ahead as -z), how far short of
    // its goal the wrist is (an arm that can't reach), its length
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
        // (and as drawn: a heavy gun's handle held, `on_handle`)
        let grip = grip_seen.map_or(String::new(), |(o, g, weapon, (bone, mr, mt))| {
            let w = &l.weapons[weapon];
            let drawn = off_grip(&(done[bone] * Mat4::from_rotation_translation(mr, mt)), w, &done[limbs.arms[o].hand], support(o));
            let fore = |f: Option<f32>| f.map_or("(none)".into(), |f| format!("{f:.3} m"));
            format!(" | the {} hand off its gun's line {:.3} m and its foregrip {} in the clips' pose, {:.3} m and {} as drawn", ["right", "left"][o], g.line,
                    fore(g.fore), drawn.line, fore(drawn.fore))
        });
        // (and where the gun in hand's muzzle is in the picture: degrees under the view's middle and right of it; the
        // picture's bottom edge is `FOV_Y`'s half, 27.7 degrees, under it)
        let muzzle = main.and_then(|h| up[h]).map_or(String::new(), |(weapon, (bone, mr, mt), _)| {
            let at = seen.transform_point3((done[bone] * Mat4::from_rotation_translation(mr, mt)).transform_point3(l.weapons[weapon].muzzle.point));
            format!(", the muzzle {:.1} degrees under the view's middle and {:.1} right of it", (-at.y).atan2(-at.z).to_degrees(), at.x.atan2(-at.z).to_degrees())
        });
        println!("t={:.2} first person body: eye {at:.3}, its bob smoothed {:.3} m, lift {:.2}, turn {:.3} rad, swing {:.3} m {:.3} rad, retract {:.3}, the head's bone {:.3} and the torso's {:.3} in the camera's space{muzzle}{arms}{grip}",
                 p.sim_time, bob.length(), r.lift, r.turn.unwrap_or(p.muzzle_off), swing_model[main.unwrap_or(0)].length(), swing_spin[main.unwrap_or(0)].angle_between(Quat::IDENTITY), r.retract,
                 seen.transform_point3(place_of(&done[sk.los.0])), seen.transform_point3(place_of(&done[limbs.torso])));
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
        let hold = Hold { grip: Vec3::new(0.15, -0.2, -0.35), toe: 0.0, pitch: 0.0 };
        let ray = Vec3::new(0.0, 0.1, -1.0).normalize();
        for side in [1.0f32, -1.0] {
            let m = hold_gun(&gun, hold.place(side, 0.0, 0.0), hold.toe * side, 0.0, 0.0, ray, 24.0);
            let grip = m.transform_point3(gun.grip);
            assert!((grip - Vec3::new(0.15 * side, -0.2, -0.35)).length() < 1e-5, "the grip at the hold");
            let muzzle_from = Vec3::new(0.15 * side, -0.2, -0.35 - gun.reach());
            let want = (ray * 24.0 - muzzle_from).normalize();
            assert!((m.transform_vector3(Vec3::NEG_Z) - want).length() < 1e-4, "the barrel at the crosshair's ray");
            assert!((m.transform_vector3(Vec3::X)).y.abs() < 1e-4, "no roll: the gun's right stays level");
        }
        let kicked = hold_gun(&gun, hold.place(1.0, 1.0, 0.0), hold.toe, 0.0, 1.0, ray, 24.0);
        assert!((kicked.transform_point3(gun.grip).z - (-0.35 + KICK_BACK)).abs() < 1e-5, "drawn back by the kick");
        let (calm, up) = (hold_gun(&gun, hold.place(1.0, 0.0, 0.0), hold.toe, 0.0, 0.0, ray, 24.0).transform_vector3(Vec3::NEG_Z), kicked.transform_vector3(Vec3::NEG_Z));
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

    /// A looping clip's swing (`SwingTable`) is its hands' way off their mean over the cycle: at a sample its place less
    /// the mean and its turn from the mean's, between two samples half way, past the clip's end round the loop; a still
    /// hand has none. Its peak is the farthest of them (`SWING_MAX`). The right hand goes round a circle 0.1 m across in the
    /// torso's frame, turning 0.2 rad to and fro about y; the left is still.
    #[test]
    fn a_loops_swing_is_its_hands_off_their_mean() {
        let n = 8;
        let right: Vec<(Vec3, Quat)> = (0..n).map(|k| {
            let a = std::f32::consts::TAU * k as f32 / n as f32;
            (Vec3::new(0.3 + 0.1 * a.cos(), 1.0 + 0.1 * a.sin(), -0.2), Quat::from_rotation_y(0.2 * a.sin()) * Quat::from_rotation_x(0.5))
        }).collect();
        let left = vec![(Vec3::new(-0.3, 1.0, -0.2), Quat::from_rotation_z(0.4)); n];
        let table = SwingTable::from_samples([right.clone(), left]);
        let centre = Vec3::new(0.3, 1.0, -0.2);
        assert!(table.mean[0].0.distance(centre) < 1e-5, "the mean place: {}", table.mean[0].0);
        assert!(table.mean[0].1.angle_between(Quat::from_rotation_x(0.5)) < 1e-4, "the mean turn");
        let (at, turn) = table.at(0, 0.0, 2.0);
        assert!(at.distance(Vec3::new(0.1, 0.0, 0.0)) < 1e-5 && turn.angle_between(Quat::IDENTITY) < 1e-4, "the first sample");
        // (the samples are 0.25 s apart in a 2 s clip)
        let (at, _) = table.at(0, 0.125, 2.0);
        assert!(at.distance((right[0].0 + right[1].0) * 0.5 - centre) < 1e-5, "half way between two");
        let (at, turn) = table.at(0, 2.5, 2.0);
        assert!(at.distance(Vec3::new(0.0, 0.1, 0.0)) < 1e-5, "round the loop: {at}");
        assert!((turn.angle_between(Quat::IDENTITY) - 0.2).abs() < 1e-3 && turn.w >= 0.0, "its turn from the mean's");
        let (at, turn) = table.at(1, 0.7, 2.0);
        assert!(at.length() < 1e-6 && turn.angle_between(Quat::IDENTITY) < 1e-4, "a still hand: no swing");
        assert!((table.peak[0].0 - 0.1).abs() < 1e-5 && (table.peak[0].1 - 0.2).abs() < 1e-3, "its peak: {:?}", table.peak[0]);
        assert!(table.peak[1].0 < 1e-6 && table.peak[1].1 < 1e-4, "a still hand's peak: none");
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

    /// The line under the eyes is the lift's, but the carried one on the way down to the crouch (`line_share`), and the
    /// lift's again once knelt or up.
    #[test]
    fn the_kneel_keeps_the_carried_line() {
        assert_eq!(line_share(Action::Crouching, 1.0), 0.0, "kneeling: the carried line");
        assert_eq!(line_share(Action::Crouched, 1.0), 1.0, "knelt: the raised line");
        assert_eq!(line_share(Action::None, 0.5), 0.5, "standing: the lift's share");
        assert_eq!(line_share(Action::Rising, 0.25), 0.25, "getting up: the lift's share");
    }

    /// A free hand above the line under the eyes and ahead of them (`keep_low`) comes down onto the line, its elbow bent
    /// the way it was and its hand turned as it was; one under the line or behind the eyes isn't moved, and one just over
    /// the line moves by as little. The arm: a right arm reaching ahead and up from a shoulder at (0.25, 1.4, 0), its
    /// elbow bent down, its wrist at (0.25, 1.55, -0.55); the eyes looking along -z.
    #[test]
    fn a_free_hand_is_kept_under_the_eyes() {
        let n = 6;
        let model = Character {
            bones: (0..n as u32).collect(), parent: vec![None, Some(0), Some(1), Some(2), Some(3), Some(4)],
            bind_rows: vec![Mat3::IDENTITY; n], bind_pos: vec![Vec3::ZERO; n], parent_point: vec![Vec3::ZERO; n],
            child_point: vec![Vec3::ZERO; n], inverse_bind: vec![Mat4::IDENTITY; n], geosets: vec![], anims: vec![], face_anims: vec![],
            default_face: None, face: None, hardpoints: Default::default(), part_collision: vec![vec![]; n], part_mass_centre: vec![None; n],
            part_spheres: vec![None; n], bounds: None,
        };
        let arm = reach::Bones { clavicle: 2, upper: 3, fore: 4, hand: 5 };
        let pose = [Vec3::ZERO, Vec3::Y, Vec3::new(0.05, 0.4, 0.0), Vec3::new(0.2, 0.0, 0.0), Vec3::new(0.05, -0.05, -0.28), Vec3::new(-0.05, 0.2, -0.27)]
            .map(|t| (Quat::IDENTITY, t)).to_vec();
        let line = Vec3::new(0.0, 1.0, HAND_LOW_SLOPE);
        let kept = |eye: Vec3| {
            let mut posed = pose.clone();
            keep_low(&model, &mut posed, arm, &Mat4::from_translation(-eye));
            posed
        };
        // (the eyes 0.05 m over the wrist: it is 0.085 over the line, and comes down onto it)
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let (before, after) = (model.world(&pose), model.world(&kept(eye)));
        let wrist = place_of(&after[5]) - eye;
        assert!((line.dot(wrist) + HAND_LOW).abs() < 1e-3, "on the line: {wrist}");
        assert!(wrist.y < place_of(&before[5]).y - eye.y - 0.05, "down: {wrist}");
        assert!(turn_of(&after[5]).angle_between(turn_of(&before[5])) < 1e-4, "the hand's turn kept");
        let below = |w: &[Mat4]| {
            let (s, e, h) = (place_of(&w[3]), place_of(&w[4]), place_of(&w[5]));
            let along = (h - s).normalize();
            ((e - s) - along * (e - s).dot(along)).y
        };
        assert!(below(&before) < 0.0 && below(&after) < 0.0, "the elbow still bent down");
        // (under the line: the eyes 0.45 m over the wrist; behind the eyes: they 0.8 m ahead of the shoulder)
        assert_eq!(kept(Vec3::new(0.0, 2.0, 0.0)), pose);
        assert_eq!(kept(Vec3::new(0.0, 1.6, -0.8)), pose);
        // (just over the line, 1 mm: every bone moves a little)
        let edge = place_of(&before[5]).y + HAND_LOW - HAND_LOW_SLOPE * 0.55 - 0.001;
        let nudged = model.world(&kept(Vec3::new(0.0, edge, 0.0)));
        for b in 3..6 {
            assert!(place_of(&nudged[b]).distance(place_of(&before[b])) < 5e-3, "bone {b} moved {}", place_of(&nudged[b]).distance(place_of(&before[b])));
        }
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
