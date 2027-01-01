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
//! The off hand is put on a heavy gun's side handle, last of all, where the clips have it near there (`off_hand_attach`, `handle_hold`,
//! #977, #1010).
//! (#468's hand-placed holds and the arms' reach to them are gone, #482; #268's gun alone in front of the camera, #465.)
//!
//! **The eyes** (`FirstPerson::begin`): the head's `los` hardpoint as the character's step posed it, its
//! bob smoothed, its turn not taken, carried over the root by the heading the body turns to, on the root where
//! the collision has left it and kept off the walls (`raise`, `place_eyes`, `Raise::eye`); the deathmatch Hunter Lord's arms and gun
//! go up and down with them as he runs and dashes, and with the gun up on the move are held where it stands raised, a little of
//! his stride's sway left in them (`hunter_lord`, `dash_share`, `gun_up_moves`, `raise`, #977), and the Shrike Heavy's go up and down with them
//! as he runs and dashes with a cannon (`runs_with_bar`, `run_share`, #1010). The follow camera's rig carries the camera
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
//!  - The First-Person View setting (OPTIONS' Gameplay tab, `Settings::first_person`, #510; off) is the view
//!    the demo starts in, and a change of it sets the view at once (`toggle`, in the first frame of play after
//!    it). P switches the view in play and leaves the setting alone: the setting is the start, not the state.
//!    `BF_FIRST_PERSON` decides the start over it.
//!  - **Suspended**, the game's own cameras showing, while a cutscene's camera is the view, the test
//!    tools' free camera is on, the player runs a turret (its view, play_turret_control.rs, #476), the
//!    character is dead (the death camera, or the follow camera on the body), or it isn't in the
//!    world. It resumes by itself after them, the camera easing back in.
//!  - **In a vehicle's seat** (#1002) the view is from the eyes of the body in the seat (`begin_seat`, play_vehicle_eyes.rs), and goes there and back
//!    to the ones on foot at once. The head is cut out there too; the arms are the seat's own.
//!  - The scope is the scope: scoping in takes the follow camera's scope view as it does (the body and
//!    the guns out of the picture, the field of view narrowed) and scoping out returns to the eyes.
//!  - The low-health blur (play_dof.rs) focuses on the crosshair's point in the view: its game focus,
//!    the hips' depth, is nothing from the eyes.
//!
//! **Not drawn into the body**: the camera is at the eyes, so the near plane is pulled in (`NEAR`) and the
//! body's fade by its cover of the screen, which flips between 1 and 0.5 with the pitch from inside it, is
//! held off. The body is out of the picture while the camera passes through it, from `BODY_OUT` m of the
//! eyes on the way in and out, and drawn again once the camera is at the eyes and the step has posed the arms, the
//! head cut out of the meshes. **Its shadow keeps the head** (#497): the parts the cut changed cast none, and a whole
//! copy of each, on the same joints, is drawn in the shadow pass alone (`ShadowCopy`, `SHADOW_LAYER`).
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
//! Test hooks: `BF_FIRST_PERSON=1` (or `body`) starts in the view (any other value starts out of it), over the
//! setting; `BF_TEST_FIRST_PERSON=<s>[,<s>...]` presses
//! P at those times of the controlled character's clock; `BF_FIRST_PERSON_EYE_TIME` sets the eyes' smoothing;
//! `BF_FIRST_PERSON_SHIFT` the arms' move into the picture (`0` none: the clips' arms where they are, out of the
//! picture; or `<carried>,<ready>[,<behind>[,<ahead>[,<reach>[,<turn>[,<low>[,<side>[,<steep>[,<steep turn>[,<side min>
//! [,<muzzle>]]]]]]]]]]`, twelve fields, the angles in degrees, `Shift`), `BF_FIRST_PERSON_READY=1` keeps the gun raised all
//! the time (the default carries it until the aim or a shot), `BF_FIRST_PERSON_HANDLE` how far in along a heavy gun's
//! side handle the off hand grips; `BF_FIRST_PERSON_HEADLESS=1` cuts the head out of the controlled character's
//! body in the third person too (its shadow whole, as in the view) and `BF_FIRST_PERSON_OUT=<right>,<up>,<back>` moves
//! the camera off the eyes (to look at the cut and the arms from outside); `BF_FIRST_PERSON_LOG=1` prints each change of
//! state, the cut's triangles and its shadow copies, and twice a second the eyes (and how far up the deathmatch Hunter Lord's
//! arms go with them, `dash_share`), the gun's lift, the view's turn, the arms' move, the muzzle's place in the
//! picture and the arms (`BF_FIRST_PERSON_LOG=<s>`, a time under 0.5, logs them that often).

use std::collections::HashMap;

use bevy::render::mesh::{skinning::SkinnedMesh, Indices, VertexAttributeValues};
use bevy::render::view::{NoFrustumCulling, RenderLayers};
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
pub(super) const NEAR: f32 = 0.03;

/// The eyes of a body with no head to take them from (no `los` hardpoint and no `Bip01 Head`; none of the
/// squad's): the game's head pivot (char+0x48c, the follow camera's own, `camera::pivot_with`: over the
/// character's root, its feet + the head bone's height measured at spawn) lifted this much (m). The pivot is
/// the head bone's origin, the base of the skull; the head's `los` hardpoint, h_0b51deb8, is 0.07 m over the
/// origin for Tex, 0.09 for Flint, 0.07 for Hawk (todo/268 leads 1.3). The demo's choice: the leads' number,
/// rounded.
pub(super) const EYE_UP: f32 = 0.07;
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
/// How far up the deathmatch Hunter Lord's arms and gun go, over the eyes' lag taken back, while he runs or dashes on his dash's
/// clip (m, `raise`, #977). His clip throws his head up and down by 0.29 m in every step, which the eyes smooth out and his
/// arms, posed by it, kept, so his Minigun went through the bottom of the picture. With the lag taken back alone the gun was
/// over 1% of the picture in 76% of the dash's frames; with this, in 84%. Reloaded's own, a fit (#977, the flat map).
const DASH_ARMS_LIFT: f32 = 0.02;
/// How far down the Hunter Lord's off arm's shoulder goes while his arms go with the eyes (m, `raise`, #977), its hand kept
/// where it is: kept at its height from his head, as his gun arm's is, his left shoulder plate, level with the eyes and over
/// them in the dash clip, filled up to a quarter of the picture once a stride. Reloaded's own, a fit to the hold every character
/// had (his body over at most 14% of it at 0.2, 26% at 0 and 17% at 0.1; the flat map's recipe, #977). His own hold brings that
/// shoulder toward the handle after it (`take_hold`), and the plate stays out of the picture without this too: 5% at 0, 0.1 and 0.2
/// alike, and within 0.2 points of it through a reload and a medkit on the run (a throw wasn't measured).
const DASH_OFF_DROP: f32 = 0.2;
/// How much lower his arms and gun go again as he runs and dashes looking down (m, `look_down`, `raise`, #977): the eyes look down on
/// the Minigun he carries under them, and kept as near them at every look it and his left arm covered up to 68% of the picture 0.9 rad
/// down and 48% on average as he moved, where 0.2.1, its camera this much higher over him as he ran (#935), had 76% and 35%, and he
/// stands with 56%. Reloaded's own, a fit: with it they cover 30% on average and at most 39% once he is under way, and at no look down
/// more than on 0.2.1 (the flat map at 0.35, 0.5, 0.7, 0.9 and 1.05 rad).
const DASH_DOWN_DROP: f32 = 0.12;
/// The looks down (rad under level) from which `DASH_DOWN_DROP` comes in and at which the whole of it is on (`look_down`): none in the
/// looks a run is mostly made with, its gun's place left as it is there, and all of it where the gun itself fills the picture.
/// Reloaded's own, a fit with it (0.35 rad down up to 28% is covered so, 32% with all of it only at 0.9, and 34% was on 0.2.1).
const DASH_DOWN: [f32; 2] = [0.2, 0.6];
/// How far down the Shrike Heavy's arms and gun go, under the eyes' lag taken back, while he runs or dashes with a heavy gun held by its handle
/// (m, `raise`, `run_share`, #1010). His run's clip throws his gun 0.33 m up and down under the smoothed eyes. With his fist out at the bar's end
/// (`SHRIKE_HOLD`) his wrist is on the view's middle line, 0.2 m ahead of the eyes, and it went from 0.20 m under them to 0.12 over: once a stride
/// his forearm passed right in front of the camera. Looking 0.45 rad down with the Minigun the two covered 41% of the picture on average and 86%
/// at most, where 0.2.1, whose hand was against the gun's side 0.2 m further right, had 19 and 50. Reloaded's own, a fit (the flat map, 0.5 rad up
/// to 0.9 down): with the lag taken back and this, 13 and 35 there, and 4 and 10 looking level (8 and 19), the gun low in the picture in
/// every frame; 0.1 m has it at the picture's edge and 0.2 out of it.
const RUN_ARMS_DROP: f32 = 0.05;
/// How much lower they go again as he runs and dashes looking down (m, `look_down`, `raise`, #1010), as the Hunter Lord's do (`DASH_DOWN_DROP`),
/// for the eyes look down on the gun and the arm over it. Reloaded's own, a fit with the one above: looking 0.9 rad down the two cover 26% of
/// the picture on average as he runs and 45% at most (33 and 74 on 0.2.1), and 29 and 43 as he dashes (68 and 84).
const RUN_DOWN_DROP: f32 = 0.2;
/// How much of his clips' own sway is left in the Hunter Lord's arms and gun while they are held on the move with the gun up (0-1, `raise`,
/// `gun_up_moves`, #977): the product owner's "little movement", in time with his steps as it is the clips' own. Reloaded's own, chosen
/// by eye: unheld, the muzzle goes 294 px up and down in the 1280 px picture and 104 across in every stride of his gun-up run; with
/// this, 17 and 6, and up to 24 and 32 in the side steps, whose clips swing it further.
const GUN_UP_SWAY: f32 = 0.07;
/// How far under a parked ship's ceilings every character's eyes are kept (m, play_ships.rs `eyes_under_ceiling`, #983): over twice
/// the 0.044 m from the camera to its near plane's corners (`NEAR`, the picture 55.4 degrees high at 16:9). Reloaded's own.
pub(super) const OVERHEAD_CLEAR: f32 = 0.10;
/// How fast the arms' move into the picture, and the off hand's hold on a heavy gun's handle, come in and go out (the time
/// constant, s): a change of the clips' move (on top of their crossfade), a weapon pickup's whole-body clip, Kingman's
/// hand on its way to his hip holster, or the off hand coming onto the handle, blend over about three of these. The
/// demo's choice.
const IK_TIME: f32 = 0.08;
/// The most the raised arms and gun are turned about the eyes to aim (rad, `raise`, `aim_pitch`): the third person's own
/// most for its spine's turn to the crosshair's pitch (play.rs `step_player`'s aim, `dpitch` clamped to 0.8).
const AIM_PITCH: f32 = 0.8;
/// The most the arms and gun are turned about the eyes' column to aim across the view (rad, either way; `raise`,
/// `aim_yaw`). The view carries the arms with the eyes and turns them to the clips' heading (`CARRY_MAX`, `LAG_MAX`), so the
/// aim's own turn across is what the playing clip's barrel is off that heading (its sway in the loop) and the toe-in to the
/// crosshair's ray `AIM_AT` m out: 0.1-1.3 degrees in Tex's aimed walk and his hip-fire run, up to 2.5 in his aimed side
/// step, 0.3-0.5 knelt, his and Brutus's (#484's third round, BF_FIRST_PERSON_LOG's `aim ... across`). Not the 41-45 degrees
/// the crouch's way down swings the clips' gun across the body (the crouch's hold holds the arms through it, `Raise::keep`,
/// and the arms it lets show were swung round the eyes). A guess (the demo's choice): twice the most measured.
const AIM_YAW: f32 = 0.09;
/// How far along the crosshair's ray the raised gun is aimed (m, `aim_pitch`): its barrel points at where the ray is this
/// far from the eyes, so it runs forward and up to the crosshair (the muzzle is a few tens of centimetres off the ray: the
/// nearer the point the more it would toe in, and a gun aimed at what the crosshair is on swung up at every near wall).
/// #468's value, a guess fitted by eye (the demo's choice); #482 aimed it along the view's own axis, 6 degrees under the
/// crosshair's ray (#484).
const AIM_AT: f32 = 24.0;
/// How far ahead of the eyes' plane a ready gun hand's wrist must be for `Shift::side_min` to be off (m, `offset_of`): at
/// the plane or behind it the whole minimum, none from here on, smoothly between. A guess, fitted by eye (the demo's
/// choice): Hawk's raised pistol, its wrist 0.29-0.37 m ahead of the eyes, is held in front of her as the clips hold it.
const SIDE_FADE: f32 = 0.2;
/// How far off the view's middle across (rad, either way) the gun's muzzle may be once the arms are moved (`offset_of`):
/// past it, and ahead of the eyes' plane, the arms go in across the view until it is there, at most MUZZLE_IN. Brutus's
/// carry clips hold his guns pointing 39-46 degrees left of the view (the picture's edge is 43 degrees out): #482 moved his
/// arms ahead along his body's heading, 9 degrees right of the view (his ready idle's gun yaw), which took them 0.05-0.07 m
/// right; moved ahead along the view's own (#484), his second gun's muzzle was past the edge and the gun out of the picture
/// but for his hand (BF_FIRST_PERSON_LOG's `muzzle`). A guess, fitted by eye (the demo's choice): the other stances'
/// carried muzzles are 30 degrees out or less.
const MUZZLE_EDGE: f32 = 0.6;
/// The most the arms go in across the view for `MUZZLE_EDGE` (m): a gun pointing far off to the side is left there rather
/// than its hand brought across the face. A guess, fitted by eye (the demo's choice).
const MUZZLE_IN: f32 = 0.15;
/// How far behind the eyes' plane the shoulders' middle, once moved, may be for the arms' move in across the view (toward the
/// off hand's side: `Shift::side`, `MUZZLE_EDGE`) to be held back while it is over the eyes' height (`SHOULDERS_OVER`; m,
/// `offset_of`): wholly at `Shift::behind` (where the move ahead leaves the nearer shoulder) or nearer, not at all from this,
/// smoothly between. A body facing along the view with its shoulders over its eyes, bent forward under the head, has them
/// brought up beside the eyes by the move ahead, and Brutus's shell, on his upper back and over his shoulders, with them:
/// his crouch walk's shoulders' middle comes to 0.075 m behind the plane and 0.18 m over the eyes, and its move in across
/// (0.09 m, his wrist 0.34 m out) brought the shell's right side over the picture's right third for two or three frames of
/// each stride, where #482, not moved across, left a sliver of it at the edge (#484's crouch walk). A body turned off the view
/// (the side runs, the back runs) or holding a raised heavy gun keeps its shoulders' middle 0.18-0.32 m behind the plane,
/// and its move. A guess, fitted by eye (the demo's choice).
const SHOULDERS_NEAR: f32 = 0.15;
/// How far over the eyes' height the shoulders' middle, once moved, must be for `SHOULDERS_NEAR` to hold the move in across
/// back wholly (m): not at all at the eyes' height or under it, smoothly between. Under the eyes the shoulders are under
/// the picture (Kingman's, Flint's, Tex's and Hawk's guns moved in, their shoulders 0.1-0.4 m under the eyes). A guess,
/// fitted by eye (the demo's choice).
const SHOULDERS_OVER: f32 = 0.1;
/// How far past its bound an arm's drawn shoulder or elbow goes before it is wholly re-posed from its own shoulder (m,
/// `raise`'s arm guard): the guard comes in smoothly over this. A guess, fitted by eye (the demo's choice).
const GUARD_RAMP: f32 = 0.05;
/// How near the eyes the off arm's elbow as moved may be before the arm is re-posed from its own shoulder (m, `raise`'s
/// arm guard), while it is no more than GUARD_BEHIND m behind the eyes' plane: Brutus's left elbow in his back run, 0.33 m
/// from his eyes at their plane, brought his forearm, 0.2 m thick, across the left half of the picture (#484). A guess.
const GUARD_NEAR: f32 = 0.35;
/// How far behind the eyes' plane the off arm's elbow is still beside the face for GUARD_NEAR (m): further back, its forearm
/// comes forward from behind the camera's edge and under it (the raised idles' elbows, 0.1-0.4 m behind). A guess.
const GUARD_BEHIND: f32 = 0.1;
/// The most the arms are carried round the root's column with the eyes (rad, `raise`): the eyes go from the body's heading
/// to the one it turns to (`eye_heading`; the body follows at TURN_RATE, 9 rad/s), and the arms with them, so the clips'
/// arms are under the eyes as the clips have them while the body catches up. A run at a slant keeps the body up to 30
/// degrees off the aim (play.rs `SIDE_FROM`, a back run's `BACK_FROM`), a side run's start turns it 75-95 degrees in 3-4
/// frames, which swung #482's arms across the picture (the reviewer's strafe starts, #484). Carried further, the shoulders
/// part from the torso: past this (a quick half turn) the arms trail the eyes until the body catches up. A guess, fitted by
/// eye (the demo's choice).
const CARRY_MAX: f32 = 0.8;
/// The fastest the arms' carry round the root's column changes (rad/s, `raise`, `Raise::carry`): twice the body's turn
/// rate (play.rs `TURN_RATE`, 9 rad/s), so the carry keeps up with the body turning under the view and with the view
/// turning as fast again, and its flip from one side to the other as the aim passes half a turn off the body (2 x
/// CARRY_MAX) is a swing of 0.09 s, at any frame rate, where #484's second round eased it by `IK_TIME` per step and then
/// dropped the last 0.8 rad of it in one (#484's review). A guess (the demo's choice).
const CARRY_RATE: f32 = 18.0;
/// The most the arms are turned about the eyes' column to the clips' heading (rad, `raise`'s `lag`, `clips_heading`): the
/// view's turn of the body follows the clips' gun at `TURN_FOLLOW` and a side run's start turns that gun 75-95 degrees off
/// the root in 2-3 frames, so the gun pointed 27-36 degrees off the view and swung across the picture for 0.3-0.4 s, the
/// arms crossing it (the four characters' strafe starts, #484's sheets). A quarter turn meets a side run's start from
/// standing whole; going from one side run straight into the other turns the clips' heading half a turn, met by a quarter
/// of it. A guess, fitted by eye (the demo's choice).
const LAG_MAX: f32 = std::f32::consts::FRAC_PI_2;
/// How far the eyes may lag the head (m: `raise`'s `bob`, what the eyes' low-passes, `BODY_EYE_TIME`, leave of its move)
/// for the arms held through the crouch's way down or up (`Raise::kept`), or through a weapon pickup (`Raise::hold`), to be
/// let go once its clips are over (`let_go`): held whole while the lag is this or more, let go by its smoothstep under it,
/// eased by `IK_TIME` at the quickest. The crossfade from the way down into the crouch's idle brings the head back up
/// 0.17-0.25 m in 0.2 s, the eyes lag it by 0.28 m (Brutus) and 0.19 m (Tex), and the arms, which the torso carries, rose
/// about as much in the picture (the gun hand's wrist at the eyes' height, 0.25 m over its place in the idle): let go with
/// the clips' weight, the upper arm came over the eyes for two frames (#484's kneels; #482 had it too). A guess, fitted by
/// eye (the demo's choice): the eyes lag 0.085 m two frames later, where the crouch's own arms read as they settle.
const KEEP_LAG: f32 = 0.15;
/// The longest the arms are held after the crouch's way down or up, or a pickup, is over (s, `KEEP_LAG`, `let_go`): let go
/// at least linearly over this, so the bob of a crouch walk straight after it doesn't keep them. A guess, fitted by eye
/// (the demo's choice).
const KEEP_OUT: f32 = 0.5;
/// The off hand is put on a heavy gun's side handle (`on_bar`) while its support point is within OFF_NEAR of the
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
/// Both shoulders are moved, so the arms, the hands and the gun move as one piece and the clips' motion is the clips'.
/// **In the view's frame** (#484: from the eyes, -z along the view's heading, +x to its right; `Places::seen`), which a side
/// step's root is turned 75-95 degrees off (its clips run along the root, the upper body turned back to the view), so #482's
/// move in the model's frame pushed the arms across the picture there:
///  - ahead as far as keeps both shoulders `behind` m behind the eyes' plane, at most `ahead` (m): a shoulder further ahead
///    shows at the picture's edge, floating off the body (its skin stretched from the chest; Tex's left upper arm filled
///    the picture's top left corner 0.1 m past it); and on, past that, until the gun's muzzle is `muzzle` m ahead of the
///    plane, at most `ahead` (#484: Brutus's ready side run right holds his gun at his hip, its muzzle 0.19 m ahead of the
///    eyes, his left shoulder at their plane, and #482's move left the picture empty). An arm whose shoulder goes past the
///    plane is re-posed from its own shoulder to its moved hand (`raise`'s arm guard);
///  - in across the view until the gun hand's wrist is no further than `side` m out to its own side of the eyes: Brutus's
///    raised heavy guns, his wrist 0.36-0.40 m right, were mostly off the picture's right edge, and a side run's held 0.5-0.9
///    m out (#484); and, the gun ready, out until that wrist is `side_min` m out at the eyes' plane or behind it (none from
///    `SIDE_FADE` ahead of it): Tex's ready side run right holds his rifle under his eyes, the wrist 0.08 m right of them
///    and 0.15 m behind, and its rear filled up to 45% of the picture end-on (#484); and on in until the muzzle is no more
///    than `MUZZLE_EDGE` off the view's middle, at most `MUZZLE_IN` more (#484: Brutus's carried guns);
///  - carried, then turned forward and up about the shoulders (a pitch of both arms, as one, about the view's across
///    axis through the shoulders' middle) until the gun hand's wrist is `reach` m ahead of the eyes' plane, at most
///    `turn` (rad), and on until the barrel points no more than `steep` (rad) under level, at most `steep_turn`; never
///    past the barrel pointing `low` (rad) under level (`stance_turn`): the carried hands hang under the shoulders, and
///    only that brings them out in front of the body without the shoulders. The ready gun points along the aim and stays
///    so (no turn);
///  - up until the gun hand's wrist is `under` m under the eyes (by state: carried, ready; never down).
///
/// The turn is the stance's, sized in its carried idle; the rest is each clip's, sized in its own places (`Places`), so the
/// move is constant within a state and the clips' sway, lowering and raising read unchanged; the lift blends the carried
/// and the ready. The values are guesses tuned by eye on the four characters (BF_FIRST_PERSON_SHIFT=<carried>,<ready>
/// [,<behind>[,<ahead>[,<reach>[,<turn>[,<low>[,<side>[,<steep>[,<steep turn>[,<side min>[,<muzzle>]]]]]]]]]], the angles in
/// degrees, sets them, `0` takes the move off).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shift {
    under: [f32; 2],
    behind: f32,
    ahead: f32,
    side: f32,
    reach: f32,
    turn: f32,
    low: f32,
    steep: f32,
    steep_turn: f32,
    side_min: f32,
    muzzle: f32,
}

/// The move's sizes (`Shift`): the demo's choice, by eye on the four characters' idles, walks, runs, dashes, aims, shots,
/// reloads, switches and throws on the test map (the sheets of #482): with a smaller turn (25 degrees) and reach (0.25 m)
/// Brutus's carried walk and Hawk's carried idle left the picture; `ahead` lets Brutus's arms, whose shoulders are 0.36-0.65
/// m behind his eyes, come out in front of his chest (the others' are held by `behind`); the raised gun 0.2 m under the
/// eyes shows Brutus's and Flint's guns and Flint's arm, which 0.25 left at the picture's bottom edge; carried 0.25 m
/// under them and lowered by at least 3 degrees, Flint's rifle (its barrel 6.5 degrees under level in her carry, so hardly
/// turned) is in the picture walking, running and dashing, which 0.3 m and 6 degrees left a sliver of at its bottom edge.
/// `side` (#484) is Tex's raised rifle's own wrist, 0.24 m right of his eyes (BF_FIRST_PERSON_LOG on the test map), so his,
/// Flint's and Hawk's guns stay where #482 had them and Brutus's heavy guns come in; `steep` and `steep_turn` (#484) bring
/// Kingman's carried pistol, its barrel 73 degrees under level at his hip (BF_FIRST_PERSON_LOG's `the stance idle's
/// barrel`), up in front of him, where #482's 34 degrees at most left it pointing 40 degrees down and under the picture;
/// the other stances' carried barrels, 6-35 degrees under level, are past `steep` once turned to their reach. `side_min`
/// (#484) is Tex's ready run's own wrist, 0.156 m right of his eyes and 0.15 m behind their plane, the nearest of the four
/// characters' ready idles, walks and runs at the plane (Hawk's pistol is held ahead of it; #484's measure of each clip's
/// places from the eyes); `muzzle` (#484) is short of every stance's own muzzle once moved (0.45-0.8 m ahead, the four
/// characters' idles, walks, runs, dashes and back runs, carried and ready), so only a clip holding the gun further back is
/// moved for it.
const SHIFT: Shift = Shift {
    under: [0.25, 0.20], behind: 0.05, ahead: 0.5, side: 0.25, reach: 0.3, turn: 0.6, low: 0.05, steep: 0.35, steep_turn: 1.2,
    side_min: 0.15, muzzle: 0.4,
};

/// `SHIFT`, or BF_FIRST_PERSON_SHIFT's: `0` none (the clips' arms where they are), else `<carried>,<ready>[,<behind>
/// [,<ahead>[,<reach>[,<turn>[,<low>[,<side>[,<steep>[,<steep turn>[,<side min>[,<muzzle>]]]]]]]]]]` (m; the angles in
/// degrees). Each field is read by its place: one left out, empty, not a finite number or under 0 is `SHIFT`'s (#484: a
/// bad field once dropped out and moved the ones after it down a place, and a negative `ahead` panicked in its clamp).
fn shift_from_env() -> Option<Shift> {
    let Ok(v) = std::env::var("BF_FIRST_PERSON_SHIFT") else { return Some(SHIFT) };
    if v.trim() == "0" {
        return None;
    }
    Some(shift_of(&v))
}

/// BF_FIRST_PERSON_SHIFT's fields over `SHIFT` (`shift_from_env`).
fn shift_of(v: &str) -> Shift {
    let n: Vec<Option<f32>> = v.split(',').map(|x| x.trim().parse::<f32>().ok().filter(|f| f.is_finite() && *f >= 0.0)).collect();
    let at = |i: usize, or: f32| n.get(i).copied().flatten().unwrap_or(or);
    let angle = |i: usize, or: f32| n.get(i).copied().flatten().map_or(or, f32::to_radians);
    Shift {
        under: [at(0, SHIFT.under[0]), at(1, SHIFT.under[1])], behind: at(2, SHIFT.behind), ahead: at(3, SHIFT.ahead), reach: at(4, SHIFT.reach),
        turn: angle(5, SHIFT.turn), low: angle(6, SHIFT.low), side: at(7, SHIFT.side), steep: angle(8, SHIFT.steep), steep_turn: angle(9, SHIFT.steep_turn),
        side_min: at(10, SHIFT.side_min), muzzle: at(11, SHIFT.muzzle),
    }
}

/// One state's move of the arms into the picture (`offset_of`), in the view's frame (`Places::seen`: -z the view's heading,
/// +x to its right, +y up): turned forward by `turn` (rad, about the view's across axis through the shoulders' middle: +
/// pitches the hands ahead and up), then moved by `by`.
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

    /// The move as a matrix in the model's space, about the shoulders' middle `pivot`, for the view's frame `frame` there (its
    /// turn from the model's: the view's heading about +y).
    fn matrix(self, pivot: Vec3, frame: Quat) -> Mat4 {
        Mat4::from_translation(pivot + frame * self.by) * Mat4::from_quat(frame * Quat::from_rotation_x(self.turn) * frame.inverse())
            * Mat4::from_translation(-pivot)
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
pub(super) const LOS: u32 = 0x0B51_DEB8;

/// The render layer of the body view's shadow copies (`ShadowCopy`, #497): one no camera has (the follow camera
/// draws layer 0, every entity's without a `RenderLayers`; the Vengar view's heat camera play_vengar.rs's HEAT_LAYER,
/// 1), and the directional lights are given it beside their own the first time copies are made, and keep it
/// (`headless::light_copies`).
/// Bevy 0.16.1 casts into a directional light's shadow what shares a layer with it (bevy_pbr
/// `check_dir_light_mesh_visibility`) and lights with it the views that share one (`prepare_lights`), so the
/// lights light what they did and cast the copies too, and no view draws them. The demo's.
const SHADOW_LAYER: usize = 2;

/// Marks a whole copy of a part of the body view's body (#497): the part's mesh as it was before the head's cut, on
/// the part's skin (its `SkinnedMesh`: the body's own joints, so the copy is posed with the drawn body in the same
/// frame) and with its material (a cloak's fade, which play_stealth.rs makes on the material, fades its shadow as
/// it would the part's), under the part (so hidden with it: the scope, the camera's way through the body) and on
/// `SHADOW_LAYER` alone, so it is drawn in the shadow pass and in no view. The systems that copy or restyle a body's
/// parts pass over it (play_stealth.rs's depth and warm-up copies, its fade and its refraction twins, play_powerups.rs's
/// shells, play_vengar.rs's heat figures, the cut itself); play.rs's `lamp_characters` lights its material, the part's.
#[derive(Component)]
pub struct ShadowCopy;

/// The first-person view's state: whether it is asked for (the key, the hooks) and seen this frame, and the
/// body's head cut. The view's own state on the character is the character's (`Player::fp_body`, `Raise`): its
/// step poses it.
#[derive(Resource)]
pub struct FirstPerson {
    /// the view is asked for (P, BF_FIRST_PERSON, the First-Person View setting)
    on: bool,
    /// the First-Person View setting as `toggle` last saw it (OPTIONS' Gameplay tab, #510): a change of
    /// it sets `on` to it, in the first frame of play after it
    setting: bool,
    /// this frame: the controlled character is seen from its eyes (`begin`)
    seen: bool,
    /// this frame the eyes are those of a body in a vehicle's seat (`begin_seat`, #1002): where they are in the world and the vehicle's
    /// heading, as the follow camera found them
    seat: Option<(Vec3, f32)>,
    /// whose eyes those were as of the last frame aboard, and which way they looked (yaw and pitch, radians): what `step_out` goes on from in
    /// the first frame on foot, and lets go of in any case
    sat: Option<(Who, Vec2)>,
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

impl FromWorld for FirstPerson {
    /// As the First-Person View setting says (`Settings::first_person`, #510: off by default, the
    /// demo's own); `BF_FIRST_PERSON` decides the start over it when it is set: `1` (or `body`) is on,
    /// any other value off. The settings are put in the world before this plugin (play.rs `main`).
    fn from_world(world: &mut World) -> Self {
        let setting = world.get_resource::<Settings>().is_some_and(|s| s.first_person);
        let start = std::env::var("BF_FIRST_PERSON").ok().map(|v| v.trim().to_ascii_lowercase());
        FirstPerson {
            on: start.as_deref().map_or(setting, |v| matches!(v, "1" | "body")), setting, seen: false, seat: None, sat: None, leaving: false,
            ready: std::env::var("BF_FIRST_PERSON_READY").map_or(false, |v| v.trim() == "1"),
            presses: 0, headless: headless::Filter::default(), out: out_from_env(),
        }
    }
}

/// The plugin: the key, before the follow camera places the eyes; the head's cut and the view's state for the
/// character's next step, after the guns have been placed (`update_weapons`) and before the shots' effects
/// (`shot_fx`) are spawned on them (`headless::apply`); and the hook's count started again with each map
/// (`start_map`). The arms and the eyes are posed in the character's own step (play.rs `step_player`, `raise`).
/// `headless::apply`'s commands (its shadow copies, #497) are made at a sync point `Update` has already (the next
/// one after it runs; at each sync point bevy_ecs 0.16.1 applies the commands of every system that ran before it), not
/// one of their own before `move_tracers` (`before_ignore_deferred`): bevy places sync points by how many lie before a
/// system (`AutoInsertApplyDeferredPass`), and one more there would move `move_tracers` and the systems after it in
/// `Update`'s order, and the frames with them (#240, viewer/docs/testtools/captures.md). The ignored edge doesn't drop
/// that sync point, though: bevy_ecs 0.16.1 passes it on to the edge's target, to be made after it
/// (auto_insert_apply_deferred.rs), and the order is unchanged only because `move_tracers` makes commands of its own
/// (play.rs), so it had one after it already. `BF_SCHEDULE_DUMP=1` gives every schedule's order as main's.
pub fn plugin(app: &mut App) {
    let playing = in_state(AppState::Playing);
    app.init_resource::<FirstPerson>()
        .add_systems(OnEnter(AppState::Playing), start_map)
        .add_systems(Update, toggle.after(read_input).before(follow_camera).run_if(playing.clone()).run_if(not(in_state(editor::EditorMode::Edit))))
        .add_systems(Update, headless::apply.after(update_weapons).before_ignore_deferred(move_tracers).run_if(playing.clone())
            .run_if(not(in_state(editor::EditorMode::Edit))));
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
/// tool's). The First-Person View setting sets the view when it changes (OPTIONS' Gameplay tab, #510), first, so
/// a change made under a menu is in force when it closes; P leaves the setting alone.
fn toggle(keys: Res<ButtonInput<KeyCode>>, mut fp: ResMut<FirstPerson>, player: Res<Player>, settings: Res<Settings>) {
    if settings.first_person != fp.setting {
        (fp.setting, fp.on) = (settings.first_person, settings.first_person);
        if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
            println!("t={:.2} first person: {} (the setting)", player.sim_time, if fp.on { "on" } else { "off" });
        }
    }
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
/// dead (the death camera, or the follow camera on the body), not in the world or has no
/// body, a cutscene's camera or the test tools' free camera is the view (`blocked`).
fn suspended(p: &Player, blocked: bool) -> Option<&'static str> {
    if blocked {
        Some("another camera is the view")
    } else if p.stand_in || p.loaded.is_none() || p.absent {
        Some("no body in the world")
    } else if p.dead {
        Some("dead")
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
        (self.seen, self.seat) = (false, None);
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

    /// `begin` for the controlled character aboard the vehicle of `ride` (#1002, play_vehicle_eyes.rs): its eyes in its seat, where the last
    /// frame's drive left the vehicle, which the view goes to at once (play_vehicles.rs `control` cuts the camera on every frame of a ride).
    /// None as `begin`'s is, and for one in no seat. For one that only looks round, it is where its follow camera is kept: the picture is
    /// play_vehicle_camera.rs `place_view`'s, after the drive. In a seat of a ship (#983), which is no vehicle's ride, they are what
    /// play_ship_seats.rs `seen` has, and the picture its `view`'s. Sets `Player::fp_seat`.
    pub(super) fn begin_seat(&mut self, p: &mut Player, ride: Option<&vehicles::Session>, blocked: bool) -> Option<camera::Eye> {
        let was = self.seat.take().map(|(_, heading)| heading);
        (self.seen, self.sat, self.leaving, p.fp_seat) = (false, None, false, false);
        if !self.on || suspended(p, blocked).is_some() {
            return None;
        }
        let (eye, heading, look) = match ship_seats::seen(p) {
            Some(seen) => seen,
            None => {
                let ride = ride.filter(|s| !s.ending)?;
                let (eye, heading) = vehicle_eyes::seated(ride, p, was)?;
                (eye, heading, vehicle_eyes::looking(ride, p, heading))
            }
        };
        (self.seen, self.seat, self.sat) = (true, Some((eye, heading)), Some((p.who(), look)));
        p.fp_seat = true;
        Some(camera::Eye { at: eye + camera::aim_turn(p) * self.out })
    }

    /// The first frame on foot again of a character that was seen from its eyes in the seat of `ride`'s vehicle (#1002): it looks on the way it
    /// looked from there, with its body turned there, at rest. The exit itself (play_vehicles.rs `Exit`) faces the body out and looks back at
    /// the vehicle, which is for the follow camera's picture: from the eyes that was the hull close up, with the gun swinging past for three
    /// frames as the body came round to it. Nothing for one that isn't seen from its eyes on foot (`suspended`: it is dead), nor for a new body
    /// in its place, which faces as its start point has it: that one's ride went with the old map or round (None), or has ended because the
    /// body is another (`Session::same_body`). One who gets up from a seat in a ship has had no ride (play_ship_seats.rs `got_up`).
    pub(super) fn step_out(&mut self, p: &mut Player, ride: Option<&vehicles::Session>, blocked: bool) {
        p.fp_seat = false;
        let up = ship_seats::got_up(p);
        let look = self.sat.take().filter(|s| s.0 == p.who() && (up || ride.is_some_and(vehicles::Session::same_body)));
        let Some((_, look)) = look.filter(|_| self.on && suspended(p, blocked).is_none()) else { return };
        (p.cam_yaw, p.cam_pitch) = (look.x, look.y);
        if let Some(yaw) = p.loaded.as_ref().map(|l| eye_heading(p, l, turn_yaw(p))) {
            p.yaw = yaw;
        }
    }

    /// Where the eyes in the vehicle's seat are this frame, and the vehicle's heading, as `begin_seat` found them; None on foot, and in the
    /// third person.
    pub(super) fn in_seat(&self) -> Option<(Vec3, f32)> {
        self.seat
    }

    /// BF_FIRST_PERSON_OUT's offset of the camera from the eyes (`out`).
    pub(super) fn out(&self) -> Vec3 {
        self.out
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
    /// raised its arms (`raised`), its head cut out of the meshes (`headless`), but for the scope. In a vehicle's seat (`begin_seat`) it has
    /// no way in to come, and no arms to raise.
    pub fn hides_body(&self, p: &Player) -> bool {
        if self.seat.is_some() {
            p.zoom > 1.0
        } else if self.seen {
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
/// the ready set, over the same times (#482), and the crouch's hold from where the arms were last drawn to the stance
/// idle's raised place (`ready_place`, #484's review). `special`: the character's motion set has a special set
/// (`Clips::special`).
fn lift_goal(p: &Player, special: bool) -> f32 {
    let knelt = matches!(p.action, Action::Crouching | Action::Crouched);
    if gun_asked(p, special) || knelt { 1.0 } else { 0.0 }
}

/// Whether the gun is asked up (`lift_goal` but for the crouch's own raise): the ready pose (`Player::ready_pose`: the aim, a
/// shot's 0.7 s hold, a skill holding the gun up, a side step), a special set in play (`special`: the motion set has one,
/// `Clips::special`), the berserk's two guns. Getting up (`Action::Rising`) the gun stays raised for it, and the crouch's
/// hold at the stance idle's raised place (#484's review: Tex's shots as he knelt left his rifle held carried, 37 degrees
/// left of the view's middle, the tracers coming in from the picture's edge).
fn gun_asked(p: &Player, special: bool) -> bool {
    p.ready_pose || p.second.is_some() || (p.skill.special_motions && special)
}

/// Whether one of the step's upper-body clips is moving the arms (play.rs `step_player`'s overlays: a reload, a weapon switch,
/// a throw, an item's use, a Power Blade swing, a skill's toggle; a weapon pickup has its own hold, `Raise::hold`): through the
/// crouch's way down and up its arms are let go to it from the held shoulders (`Raise::free`; #484's review: Brutus's reload
/// pressed as he knelt wasn't drawn for 0.7 s, the arms held as they were).
fn arms_overlay(p: &Player) -> bool {
    p.reloading.is_some() || p.switching.is_some() || p.throwing.is_some() || p.using.is_some() || p.blade.is_some()
        || p.skill.toggling.is_some()
}

/// How much of the arms the step's upper-body clip has (0-1): a reload's, a throw's or an item's use by the weight it lies over the body with,
/// fading in and out (play.rs `overlay_weight`), any other of `arms_overlay`'s wholly. For the off hand on a heavy gun's handle in a hold of
/// the character's own (`raise`, #977).
fn overlaid(p: &Player, l: &Loaded) -> f32 {
    let (clip, t) = match (&p.reloading, &p.throwing, p.using) {
        (Some(r), ..) => (&l.reload_clips[stance_of(l, r.weapon)], r.time),
        (_, Some(t), _) => (if t.place { &l.place_clips[t.slot] } else { &l.throw_clips[t.slot] }, t.time),
        (.., Some(t)) => (&if p.use_face { &l.face_clips } else { &l.use_clips }[stance_of(l, p.weapon)], t),
        _ => return if arms_overlay(p) { 1.0 } else { 0.0 },
    };
    clip.as_ref().map_or(0.0, |c| overlay_weight(c, t, (FADE, FADE)))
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

/// The clips' heading (`raise`'s `lag`): `ready_yaw`'s yaw with each playing pose's ready counterpart's barrel averaged over
/// its loop (`places`, `places_of`'s, cached), not posed at the same share of it, so the gun's sway within a loop is left to
/// the clips. The view's turn of the body (`Raise::turn`) follows `ready_yaw` at `TURN_FOLLOW` and is this heading, on the
/// whole, in a pose held: the arms are turned by what it is off it, the turn's catch-up at a change of clips. None in none
/// of the stance's poses (a jump, kneeling, getting up, a dodge: the view's turn is kept there) or without a gun.
fn clips_heading(p: &Player, l: &Loaded, set: &SlotClips, places: &mut impl FnMut(usize, Option<f32>) -> Places) -> Option<f32> {
    let (mut sin, mut cos) = (0.0f32, 0.0f32);
    for x in p.layers.iter().filter(|x| x.weight > 0.0 && is_pose(set, l.clips.special.as_ref(), x.clip)) {
        let barrel = places(ready_of(set, x.clip), None).barrel;
        if barrel != Vec3::ZERO {
            let yaw = (-barrel.x).atan2(-barrel.z);
            (sin, cos) = (sin + yaw.sin() * x.weight, cos + yaw.cos() * x.weight);
        }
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
/// the ready in-time (`ready_times`, `raise_left`; through the crouch's way down and up its hold goes to the raised place
/// with the lift, `held_up`, #484's review), while the gun is lower and going up when the trigger is pulled (play.rs
/// `step_player`, which holds the round that long and latches the press, as its own raise from the ready timer, `raise`). The ready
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
    if up { raise_left(r, ready_times(p, l).0) } else { None }
}

/// The time left (s) until the view's gun is raised (`shot_wait`): the lift's share still to go at the ready in-time
/// `time_in`; None at a gun already up.
fn raise_left(r: &Raise, time_in: f32) -> Option<f32> {
    (r.lift < 1.0).then(|| (1.0 - r.lift) * time_in)
}

/// How far the crouch's hold is at the stance idle's raised place (`ready_place`) rather than where the arms were last drawn
/// (0-1, `raise`): the lift's smoothstep, so the held gun goes up as the drawn one does (a shot, the aim, the kneel's own
/// raise, `lift_goal`) over the game's ready in-time and down over its out-time, and a shot, which waits for the lift
/// (`shot_wait`), leaves from the raised place. #484's second round raised the hold for a shot or the aim alone, and a
/// plain kneel held Tex's rifle carried, its muzzle 37 degrees left of the view's middle, until the hold let go 0.7 s
/// after the kneel began (the tester's reload pressed as he knelt with the LZR-23, which has none; #484's review); before
/// it, a knelt shot left from the gun held carried.
fn held_up(r: &Raise) -> f32 {
    smooth(r.lift)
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
/// (#465 review). And held under the ceilings of a parked ship, where there is one (#983).
fn place_eyes(p: &Player, l: &Loaded, root: Vec3, from: Vec3, eye: Vec3, turn: f32) -> Vec3 {
    let down = (-p.cam_pitch).sin().max(0.0);
    let ahead = aim_way(p) * (LOOK_DOWN_AHEAD * down * down);
    let eyes = off_wall(from, root + Quat::from_rotation_y(eye_heading(p, l, turn)) * eye + ahead);
    ships::eyes_under_ceiling(from.xz(), eyes, p.position.y + GROUND + p.height)
}

/// The aim's heading over the ground (a unit vector).
fn aim_way(p: &Player) -> Vec3 {
    Vec3::new(-p.cam_yaw.sin(), 0.0, -p.cam_yaw.cos())
}

/// The weight (0-1) of `run` among the clips playing: the clip the deathmatch Hunter Lord runs on under a player and
/// dashes on (`Clips::dash_run`: his motion set's alone, None for every other character), so his arms go with the eyes as it
/// comes in and out, the same from the run into the dash (`raise`, #977).
fn dash_share(layers: &[Layer], run: Option<(usize, f32)>) -> f32 {
    run.map_or(0.0, |(clip, _)| layers.iter().filter(|x| x.clip == clip).map(|x| x.weight).sum::<f32>().min(1.0))
}

/// Whether `l` is the deathmatch Hunter Lord, for the view's rules that are his alone (#977): his arms and gun up and down with the eyes as he
/// runs and dashes with any gun (`dash_share`; the Shrike Heavy's do with a cannon, `runs_with_bar`) and held as he moves with the gun up
/// (`gun_up_moves`), and his run's heading coming in by the poses' share with any gun, where anyone else's does with a cannon only
/// (`heading_eased`). Told by `Clips::dash_run`, a flag of how he moves and not his
/// name: only his motion set has that run (ms_dm_hunter_lord, both his characters'; play_speed.rs `dash_run`), and the rules answer to that
/// set's clips. A type given the run later would take them all: look at it in the view first.
fn hunter_lord(l: &Loaded) -> bool {
    l.clips.dash_run.is_some()
}

/// The weight (0-1) among the clips playing of the deathmatch Hunter Lord's moves with the gun up, standing (`raise`'s hold, #977): his
/// ready set's walk and run (one clip), its back walk and run and its side steps, which a diagonal run or dash plays too, the gun up in
/// the view (play.rs `fp_side`). Their torso swings his arms up to the eyes and round the body once a stride. None for every other
/// character (`hunter_lord`).
fn gun_up_moves(p: &Player, l: &Loaded, set: &SlotClips) -> f32 {
    if !hunter_lord(l) {
        return 0.0;
    }
    let up = [set.rp.walk, set.rp.run, set.rp.walk_back, set.rp.run_back];
    p.layers.iter().filter(|x| up.iter().chain(&set.rp_side).any(|&c| c == Some(x.clip))).map(|x| x.weight).sum::<f32>().min(1.0)
}

/// Whether `l`'s arms and gun go up and down with the eyes as he runs and dashes with the gun `gun` in hand (`run_share`, `raise`, #1010): the
/// Shrike Heavy's with a heavy gun's handle in his off hand. Told as his hold is, by his flesh (`handle_hold`), and by not being the Hunter Lord,
/// whose own rule goes with any gun (`dash_share`). With any other gun his arms are the clips' in it, as they were, and so are the other seven's
/// with a cannon: their fists are out on the bar too, but nothing of theirs passes the eyes on the run.
fn runs_with_bar(l: &Loaded, gun: Option<&HeldWeapon>) -> bool {
    l.flesh == fx::SHRIKE && !hunter_lord(l) && gun.is_some_and(holds_handle)
}

/// The weight (0-1) among the clips playing of the stances' runs ahead, gun up and down, and dashes (`raise`, `Raise::bar_run`, #1010): either
/// gun's, so it stays through a switch on the run. A diagonal, a side step and a run back are other clips, and none of it.
fn run_share(p: &Player, l: &Loaded) -> f32 {
    let runs = |clip: usize| l.clips.slots.iter().any(|set| [set.carry.run, set.rp.run, set.carry.sprint].contains(&Some(clip)));
    p.layers.iter().filter(|x| runs(x.clip)).map(|x| x.weight).sum::<f32>().min(1.0)
}

/// How far the view looks down for the arms that go with the eyes on the run (0-1, `DASH_DOWN`'s smoothstep of the aim's pitch; `raise`): the
/// Hunter Lord's (#977) and the Shrike Heavy's with a cannon (#1010).
fn look_down(p: &Player) -> f32 {
    smooth((-p.cam_pitch - DASH_DOWN[0]) / (DASH_DOWN[1] - DASH_DOWN[0]))
}

/// Whether the run's heading comes in by the stance's poses' share of the clips playing (`posed_share`, `raise`'s `lag`) and not whole at its
/// first step: for the deathmatch Hunter Lord (#977), and for anyone with a heavy gun's handle in hand (#1010). The ferals, the shamans and the
/// Shrike Heavy stand on a general idle too, none of the stance's poses (play_idle_pick.rs), and a run begun at a slant or back took the
/// ferals' and the shamans' gun hand 72 to 86 cm in one step of 60 a second, the off hand on the bar with it; now it goes 18 to 29. The
/// Heavy's goes 31 to 43 either way: his gun comes up in that same step, in 0.01 s (`ready_times`). Tex's and Brutus's idles are the
/// stance's, so nothing changes as they start. With their other guns the others' heading still comes in whole.
fn heading_eased(l: &Loaded, gun: Option<&HeldWeapon>) -> bool {
    hunter_lord(l) || gun.is_some_and(holds_handle)
}

/// The stance's poses' share (0-1, `is_pose`) of the clips playing: the deathmatch Hunter Lord's heading comes in by it, and anyone's with a
/// cannon (`heading_eased`; `raise`'s `lag`, #977, #1010).
fn posed_share(p: &Player, l: &Loaded, set: &SlotClips) -> f32 {
    let total: f32 = p.layers.iter().map(|x| x.weight).sum();
    let posed: f32 = p.layers.iter().filter(|x| is_pose(set, l.clips.special.as_ref(), x.clip)).map(|x| x.weight).sum();
    (posed / total.max(1e-3)).clamp(0.0, 1.0)
}

/// Both clavicles, and so the arms and what they hold, moved by `by` (m, in the model's space, each in its parent's frame):
/// the deathmatch Hunter Lord's arms up and down with the eyes (`raise`, #977), and the Shrike Heavy's with a cannon (#1010).
fn shift_arms(model: &Character, pose: &mut [(Quat, Vec3)], limbs: &Limbs, by: Vec3) {
    let world = model.world(pose);
    for arm in limbs.arms {
        if let Some(above) = model.parent[arm.clavicle] {
            pose[arm.clavicle].1 += world[above].inverse().transform_vector3(by);
        }
    }
}

/// An arm's shoulder lowered by `drop` (m, down in the model's space), its hand left where it is and turned as it was, the
/// elbow bent the way it was (`reach::two_bone`): the deathmatch Hunter Lord's off arm as he runs and dashes (`raise`,
/// `DASH_OFF_DROP`, #977).
fn lower_shoulder(model: &Character, pose: &mut [(Quat, Vec3)], arm: reach::Bones, drop: f32) {
    let Some(above) = model.parent[arm.clavicle] else { return };
    let was = model.world(pose);
    pose[arm.clavicle].1 += was[above].inverse().transform_vector3(Vec3::NEG_Y * drop);
    let [s, e, w] = [arm.upper, arm.fore, arm.hand].map(|b| place_of(&was[b]));
    let line = (w - s).normalize_or(Vec3::NEG_Y);
    reach::two_bone(model, pose, arm, w, (e - s) - line * (e - s).dot(line));
    reach::set_world_rot(model, pose, arm.hand, turn_of(&was[arm.hand]));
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

impl OffGrip {
    /// How far the hand is on a heavy gun's handle there (0-1): wholly within `OFF_NEAR` of its FOREGRIP, not at all from `OFF_FAR`. `held` is
    /// how much of its way off the gun a hold of the arms keeps from being drawn (0-1; `raise`).
    fn on_it(&self, held: f32) -> f32 {
        self.fore.map_or(0.0, |d| 1.0 - smooth((d * (1.0 - held) - OFF_NEAR) / (OFF_FAR - OFF_NEAR)))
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
/// toward the barrel (`handle_grip`; `HandleHold::inward`), the hand's frame the handle's with a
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

/// How a character's off hand holds a heavy gun's side handle in the view (`handle_hold`; #977, #1010): one place on the gun, with the gun up and
/// down, put there last of all, on the gun as everything else has left it (`raise`), so hand and gun move as one. Reloaded's own, as the view is.
///
/// The FOREGRIP is the bar's outer end, 0.42-0.43 m left of the barrel's line, and the bar is free from 0.05 to 0.10 m in from it (the end of
/// its mesh) to 0.25 to 0.35, where the gun's body begins (the nine cannons' meshes, cut across the bar: the Minigun and the Therm Sweeper
/// 0.07-0.28, the Sweeper V 0.07-0.25, the Saryl-99 0.10-0.31, the Confed LZR-50 0.08-0.26, the A50 Bioreactive 0.06-0.30, the Jax-iC
/// 0.07-0.33, the PU Cutter 0.06-0.35, the Rail CLVR 0.05-0.27). #468 had everyone's hand 0.2 m in, to bring the fist nearer the picture's
/// middle; but a hand is up to 0.26 m further in than its support point, so most of theirs were against the gun's side, past the bar, and the
/// arm, drawn from its own shoulder, was up to 0.29 m too short to get there (#977's survey). The holds below are where the characters' own
/// clips have the hand (#1010), 0.1 to 0.2 m further out to the left, as the product owner accepted.
#[derive(Clone, Copy, Debug)]
struct HandleHold {
    /// how far in along the bar from the FOREGRIP its support point is (m): 0 is the FOREGRIP itself, the game's `off_hand_attach`.
    /// BF_FIRST_PERSON_HANDLE=<m> sets it for everyone (`Raise::handle`)
    inward: f32,
    /// how far the hand is moved from there toward the bar, before the roll (m: ahead along the barrel, and up; `on_bar`)
    toward: Vec2,
    /// how far it is rolled back round the bar from the handle's frame (rad; `on_bar`): its wrist, over the bar in the clips, back and down
    roll: f32,
    /// the most of its length the arm is stretched to (0-1): the shoulder comes straight toward the hand by what it lacks at that (`take_hold`)
    stretch: f32,
    /// the way the elbow bends, in parts out to the off hand's side and down; None for the way it is bent already, as the clips, the move and
    /// the holds before this one have the arm
    elbow: Option<Vec2>,
}

/// Everyone's hold but the Shrikes' and Tex's (#1010): Brutus, the ferals and the shamans. Their clips have the hand's support point on the
/// FOREGRIP and its frame the FOREGRIP's, standing and firing (0.5 to 1.8 cm in along the bar, 1 to 10 degrees off; measured on all nine
/// cannons), so it is 1 cm in, unrolled, and the elbow bent as it is. At the FOREGRIP itself Brutus's palm would be 3.5 cm off the Saryl-99's
/// bar, which begins the furthest in; 1 cm in it is 2.5. The wrist is 2 to 10 degrees off their clips' as they fire, and rolled as
/// the Shrikes' it would be 50 to 54, for 1 to 5 points less of the picture. The shoulder comes ahead by what the arm lacks at nine tenths of
/// its length, as theirs.
const CANNON_HOLD: HandleHold = HandleHold { inward: 0.01, toward: Vec2::ZERO, roll: 0.0, stretch: 0.9, elbow: None };

/// Tex's hold (#1010). His clips have the bar in his palm 0.10 to 0.19 m in from the FOREGRIP, the hand rolled 20 to 32 degrees back round it.
/// His hand is 1 to 12 cm further in than its support point, where the others' are 8 to 26, so 0.1 m in puts his fist on the same part of the bar.
/// The roll is the Shrikes': his forearm comes up to the gun from lower than in his clips, and so rolled the wrist is 43 degrees off theirs
/// as he fires (86 unrolled), the picture no fuller. His clips also have the point 1 to 8 cm behind the FOREGRIP and 5 to 13 under it, the palm
/// on the bar; on the FOREGRIP's line the palm was 2 cm off it, and standing with the PU Cutter his fingers went less than half way round. 2 cm
/// back and 1.5 down, the palm is within 0.4 cm of all nine bars and the fingers right round them.
const TEX_HOLD: HandleHold = HandleHold { inward: 0.1, toward: Vec2::new(-0.02, -0.015), roll: 0.785, ..CANNON_HOLD };

/// The Shrikes' hold: the Hunter Lord's (#977: the product owner saw his hand hovering by the handle) and the Shrike Heavy's (#1010). 0.2 m in
/// along the bar, as #468 had it, the Hunter Lord's palm, 0.12 to 0.24 m further in than its support point, was against the gun's side, past the
/// free part of the bar, and his arm (0.71 m) was 0.19 to 0.27 m too short for it, so the hand hung short of the bar, before it and under it.
/// So it is on the FOREGRIP, which his clips have it 0.5 to 6 cm from, and the shoulder comes ahead by what the arm lacks at nine tenths of its
/// length (0.8 to 0.96 in his clips): 0.13 to 0.23 m as he fires, up to 0.28 looking up (0.36 with the gun down), none as he stands with the gun
/// down and looks level. The roll and the elbow are for the picture: with his wrist over the bar, as in his clips, the forearm came down on it
/// from the eyes' height, across the view (his arm and the Minigun over 34% of it as he fires; 28% so, and 25% with the hand off the bar), and
/// the wrist was bent 35 to 60 degrees off his clips' (11 to 16 so). The palm and the fingers are on the bar at any roll up to 60 degrees. By
/// eye on the Minigun and the PU Cutter. The Heavy's clips have the hand on the FOREGRIP too (within 2 cm and 1 degree), and his forearm
/// crossed the view the same way: his arm and the Minigun cover 27% of the picture as he fires (60% as #468 had it, 42% unrolled) and 14%
/// knelt (24% unrolled).
const SHRIKE_HOLD: HandleHold = HandleHold { inward: 0.0, roll: 0.785, elbow: Some(Vec2::ONE), ..CANNON_HOLD };

/// The middle of a heavy gun's bar from the line through its FOREGRIP square to the barrel (m: ahead along the barrel, and up), which the hand
/// is rolled about (`on_bar`): 0.026 to 0.033 ahead and 0.016 to 0.047 under it in the meshes of five of them (the Minigun, the Saryl-99, the
/// Confed LZR-50, the Therm Sweeper and the PU Cutter), measured 0.17 m in from the FOREGRIP.
const BAR_MIDDLE: Vec2 = Vec2::new(0.03, -0.035);

/// How `l` holds a heavy gun's handle: the Shrikes told by their flesh (`fx::SHRIKE`: of the nine who carry a cannon the Hunter Lord's two
/// characters' and the Shrike Heavy's; the others' is human), Tex by his model's SECOND_HAND, which no other has (`Loaded::mirror_arm`), and
/// everyone else. Given a cannon by a test hook, anyone holds it so.
fn handle_hold(l: &Loaded) -> HandleHold {
    if l.flesh == fx::SHRIKE {
        SHRIKE_HOLD
    } else if l.model.hardpoints.contains_key(&weapon::SECOND_HAND) {
        TEX_HOLD
    } else {
        CANNON_HOLD
    }
}

/// The off hand `hand` on the bar of the heavy gun `w` by its character's `hold` (`handle_hold`): where `on_handle` puts it, `inward` in from
/// the FOREGRIP, moved `toward` the bar and then rolled back about the bar's middle (`BAR_MIDDLE`). The other arguments are `on_handle`'s, and
/// any other gun's hand is left where it is, as there.
fn on_bar(w: &HeldWeapon, gun: &Mat4, hand: Mat4, support: Option<Hardpoint>, hold: &HandleHold) -> Mat4 {
    let at = on_handle(w, gun, hand, support, hold.inward);
    let Some(f) = w.foregrip.filter(|_| holds_handle(w)) else { return at };
    let barrel = (w.muzzle.point - w.grip).normalize_or(Vec3::NEG_Z);
    let side = (f.point - w.grip).reject_from_normalized(barrel).normalize_or_zero();
    let up = barrel.cross(side);
    let middle = gun.transform_point3(f.point + barrel * BAR_MIDDLE.x + up * BAR_MIDDLE.y);
    let toward = gun.transform_vector3(barrel * hold.toward.x + up * hold.toward.y);
    let round = Quat::from_scaled_axis(gun.transform_vector3(-side) * hold.roll);
    Mat4::from_translation(middle) * Mat4::from_quat(round) * Mat4::from_translation(toward - middle) * at
}

/// The way the elbow of `arm` is bent in `world` (the bones in the model's space): off the line from its shoulder to its wrist, square to it.
fn elbow_bend(world: &[Mat4], arm: reach::Bones) -> Vec3 {
    let [s, e, w] = [arm.upper, arm.fore, arm.hand].map(|b| place_of(&world[b]));
    (e - s).reject_from_normalized((w - s).normalize_or(Vec3::NEG_Y))
}

/// Puts the hand of `arm` where `to` has it, in the model's space, turned so: its shoulder brought straight toward it by what the arm lacks at
/// `stretch` of its length, the elbow bent toward `hang` (`reach::two_bone`). `HandleHold`'s arm (`raise`, #977).
fn take_hold(model: &Character, pose: &mut [(Quat, Vec3)], arm: reach::Bones, to: &Mat4, stretch: f32, hang: Vec3) {
    let Some(above) = model.parent[arm.clavicle] else { return };
    let was = model.world(pose);
    let [s, e, w] = [arm.upper, arm.fore, arm.hand].map(|b| place_of(&was[b]));
    let way = place_of(to) - s;
    let short = (way.length() - (s.distance(e) + e.distance(w)) * stretch).max(0.0);
    pose[arm.clavicle].1 += was[above].inverse().transform_vector3(way.normalize_or_zero() * short);
    reach::two_bone(model, pose, arm, place_of(to), hang);
    reach::set_world_rot(model, pose, arm.hand, turn_of(to));
}

/// The off arm on a bar `was` (`Raise::gripped`) moved the share `t` of the way to `now`: its clavicle in the view and each joint under it.
fn gripped_toward(was: &Gripped, now: &Gripped, t: f32) -> Gripped {
    let mix = |a: (Quat, Vec3), b: (Quat, Vec3)| (a.0.slerp(b.0, t).normalize(), a.1.lerp(b.1, t));
    let place = |m: &Mat4| (turn_of(m), place_of(m));
    let (turn, at) = mix(place(&was.0), place(&now.0));
    (Mat4::from_rotation_translation(turn, at), [0, 1, 2].map(|i| mix(was.1[i], now.1[i])))
}

/// The off arm as its hold has it on a heavy gun's bar (`Raise::gripped`): its clavicle from the eyes in the view's frame, as `Kept` has them,
/// and the upper arm's, the forearm's and the hand's local turn and place.
type Gripped = (Mat4, [(Quat, Vec3); 3]);

/// The bones the body view poses, found by the Biped's names: the `los` point (its bone and the point in that bone's
/// frame; the head bone's origin for a head without the hardpoint) and the arms, if the model has them.
#[derive(Clone, Copy, Debug)]
struct Skeleton {
    los: (usize, Vec3),
    limbs: Option<Limbs>,
}

/// Both arms (`Bip01 R|L Clavicle`, `UpperArm`, `Forearm`, `Hand`, each upper arm under its clavicle, each forearm under its
/// upper arm and each hand under its forearm, as the Biped has them: play_reach.rs `Bones`, right then left) and the bone
/// both clavicles hang from (the eyes follow its move by the upper-body clips, `raise`).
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
            // (a chain: the arm's joints from the hand up end at the clavicle, `arm_joints`, #484's review)
            let chain = model.parent[upper] == Some(clavicle) && model.parent[fore] == Some(upper) && model.parent[hand] == Some(fore);
            chain.then_some(reach::Bones { clavicle, upper, fore, hand })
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
    /// view's frame, the clips' by their weights), eased (`IK_TIME`); and each looping clip's places as it is first met, by
    /// the clip, the gun (its entity: #482 keyed them by its slot, and a gun picked up into it kept the old gun's turn,
    /// #484) and whether Kingman's arms are swapped for his left-side gun (`places_of`)
    pair: Option<[Offset; 2]>,
    places: HashMap<(usize, Entity, bool), Places>,
    /// how much of the move is on (0-1, eased by `IK_TIME`): none unarmed and through a special use's whole-body clips,
    /// whose hands take hold of things in the world
    on: f32,
    /// how much the arms are held as the locomotion poses them, with the eyes, through a weapon pickup's whole-body clip
    /// (0-1: up eased by `IK_TIME`, and after it let go as the eyes catch up with the head, `let_go`; `raise`, #484): its
    /// hands go down to the gun on the floor and back, under the picture, which #482 left empty for 0.9 s
    hold: f32,
    /// the arms' joints as the clips, the overlays and the aim posed them in this step, before the view moved them (the
    /// bone and its local turn and place): `headless::apply` puts them back on a frame the body is seen from outside (a
    /// cut to another camera), whose step moved them for the eyes (#484)
    restore: Vec<(usize, (Quat, Vec3))>,
    /// the arms as drawn in the last step outside the crouch's way down and up (`Kept`), and how much they are held so
    /// through it (0-1: up with those clips' weight, smoothed, and after them let go as the eyes catch up with the head,
    /// `let_go`; `raise`, #484). The deathmatch Hunter Lord's moves with the gun up count with the crouch's way (`gun_up_moves`, #977):
    /// in them the arms are none once the hold has them wholly at the raised place, and from the start for a view that begins in one
    kept: Option<Kept>,
    keep: f32,
    /// the stance idle's raised place that hold goes to with the lift (`held_up`, `ready_place`), eased by `IK_TIME` toward
    /// the idle it is taken from (`stand_in`) as that changes in the hold: as Tex got up from a kneel firing and knelt
    /// again (a jump pressed knelt, the crouch still held) the ready idle's place became the crouch idle's in one step, his
    /// muzzle from 13.5 to 7.5 degrees right of the view's middle (#484's review). None out of the hold
    raised: Option<Kept>,
    /// how far that hold has let the arms' joints under the clavicles go to an upper-body clip (0-1, eased by `IK_TIME`;
    /// `arms_overlay`): a reload, a switch or a throw as the character kneels plays from the held shoulders (#484's review)
    free: f32,
    /// the arms' carry round the root's column with the eyes and their turn to the clips' heading as last drawn (rad,
    /// `raise`'s `carry` and `lag`): a carry that jumps by more than `CARRY_MAX` in a step (it flips from one side to the
    /// other as the aim passes half a turn off the body) is eased over by `IK_TIME`, and the turn eased out by it while none
    /// of the stance's poses plays (a jump, the crouch's way, a dodge), where it dropped to none in one step (#484's review)
    carry: f32,
    lag: f32,
    /// the pose as drawn in this step (the bones in the model's space, the arms moved for the eyes; `keep_drawn`): the gun's
    /// muzzle for the lock box and the AI (play_reticle.rs `muzzle`), and the Power Blade's effects, are where it is drawn;
    /// `Player::last_world` is the game's pose, the corpse's and the hit parts' (#484)
    drawn: Vec<Mat4>,
    /// each arm's share of the move (right, left; eased by `IK_TIME`): none while Kingman's hand is on its way to or from
    /// his hip holster (#410: his reach's, to the holster where it is)
    arms: [f32; 2],
    /// each arm's guard (right, left; 0-1, eased by `IK_TIME`; `raise`, #484): how much it is drawn from its own shoulder,
    /// its hand put where the move puts it, for a shoulder past the eyes' plane or an elbow up in the picture
    ik: [f32; 2],
    /// the off hand's hold on a heavy gun's handle (right, left; 0-1, eased by `IK_TIME`: `OffGrip::on_it`, as the clips have the hand, or as the
    /// arms' hold keeps it, `Raise::keep`)
    follow: [f32; 2],
    /// the off arm as its hold last had it on a bar (`handle_hold`, `take_hold`). The hand comes off the bar from there when a
    /// pickup lets the gun out of the other in one step (play_weapon_pickups.rs `release`, #977) and when the clips take it off (#1010). None
    /// with the hand off it
    gripped: Option<Gripped>,
    /// how much the gun in hand is one the arms go up and down with the eyes with on the run (0-1, eased by `IK_TIME`; `runs_with_bar`, #1010):
    /// a cannon the Shrike Heavy switches to or from on the run, or lets go, doesn't move his arms at once
    bar_run: f32,
    /// the arms' draw back from a wall (m, `WALL_MARGIN`)
    retract: f32,
    /// the move's sizes (`SHIFT`, or BF_FIRST_PERSON_SHIFT's, read as it is made, as the settings below); None: no move
    shift: Option<Shift>,
    /// BF_FIRST_PERSON_HANDLE's value; None without it: the character's own (`HandleHold::inward`)
    handle: Option<f32>,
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
            root: None, skeleton: None, eye: None, at: None, pair: None, places: HashMap::new(), on: 0.0, hold: 0.0, kept: None, keep: 0.0, raised: None,
            free: 0.0, carry: 0.0, lag: 0.0, restore: vec![],
            drawn: vec![], arms: [0.0; 2], ik: [0.0; 2], follow: [0.0; 2], gripped: None, bar_run: 0.0, retract: 0.0, shift: shift_from_env(),
            handle: std::env::var("BF_FIRST_PERSON_HANDLE").ok().and_then(|v| v.trim().parse().ok()), eye_time: number("BF_FIRST_PERSON_EYE_TIME", BODY_EYE_TIME), lift: 0.0,
            turn: None, log_at: 0.0,
        }
    }
}

/// The arms as drawn in a step (`Raise::kept`; `raise`'s hold through the crouch's way down and up, #484): each arm's
/// clavicle from the eyes in the view's frame (-z the view's heading, +x to its right, +y up; right, then left), and the
/// joints under it down to the hand by their local turn and place, so the arms and the gun in hand can be put back where
/// they were in the picture. For the raised place (`ready_place`) also the gun in hand: the arm it is in (0 the right, 1
/// the left) and its muzzle and the way its barrel points in that hand's frame, which `raise` finds in the view's frame
/// from the arm's own clavicle and joints (`gun_seen`) and turns to the crosshair's ray as it turns the raised arms
/// (`aim_turn`); none for the arms as last drawn, which keep the turn they were drawn with.
#[derive(Clone, Debug)]
struct Kept {
    clavicles: [Mat4; 2],
    joints: Vec<(usize, (Quat, Vec3))>,
    gun: Option<(usize, Vec3, Vec3)>,
}

impl Kept {
    /// These arms eased toward `to` by `t` (0-1; `Raise::raised`): each clavicle's frame and each joint's local turn slerped
    /// and its place lerped, as a crossfade of clips blends them; a joint only `to` has is `to`'s, and the gun is `to`'s (in
    /// its hand's frame: where the eased arms hold it is `gun_seen`'s).
    fn toward(&self, to: &Kept, t: f32) -> Kept {
        let frame = |a: &Mat4, b: &Mat4| {
            let ((_, qa, pa), (_, qb, pb)) = (a.to_scale_rotation_translation(), b.to_scale_rotation_translation());
            Mat4::from_rotation_translation(qa.slerp(qb, t).normalize(), pa.lerp(pb, t))
        };
        let joints = to.joints.iter().map(|&(b, (q, at))| match self.joints.iter().find(|j| j.0 == b) {
            Some(&(_, (was, from))) => (b, (was.slerp(q, t).normalize(), from.lerp(at, t))),
            None => (b, (q, at)),
        }).collect();
        Kept { clavicles: [0, 1].map(|h| frame(&self.clavicles[h], &to.clavicles[h])), joints, gun: to.gun }
    }

    /// The gun in hand's muzzle and the way its barrel points in the view's frame, as these arms hold it: its hand's frame
    /// from its clavicle's down through its joints (`Character::world`'s chain). An eased place's own (`toward`), so the
    /// barrel `raise` turns to the crosshair's ray is the one it draws: with the muzzle and the barrel eased on their own,
    /// it was 1.8 degrees right of the ray and 1.2 over it as Tex's place went from the ready idle's to the crouch idle's
    /// (#484's third round). None without a gun, or with a joint of its arm missing.
    fn gun_seen(&self, model: &Character, limbs: &Limbs) -> Option<(Vec3, Vec3)> {
        let (h, muzzle, fire) = self.gun?;
        let arm = limbs.arms[h];
        let mut chain = vec![];
        let mut b = Some(arm.hand);
        while let Some(x) = b.filter(|&x| x != arm.clavicle) {
            chain.push(x);
            b = model.parent[x];
        }
        let mut m = self.clavicles[h];
        for x in chain.into_iter().rev() {
            let &(_, (q, t)) = self.joints.iter().find(|j| j.0 == x)?;
            m *= Mat4::from_rotation_translation(q, t);
        }
        Some((m.transform_point3(muzzle), m.transform_vector3(fire).normalize_or_zero()))
    }
}

/// The joints of both arms in `pose` from each hand up to its clavicle, the clavicle left out (`Kept::joints`): the bone and
/// its local turn and place.
fn arm_joints(model: &Character, limbs: &Limbs, pose: &[(Quat, Vec3)]) -> Vec<(usize, (Quat, Vec3))> {
    let mut joints = vec![];
    for arm in limbs.arms {
        let mut b = Some(arm.hand);
        while let Some(x) = b.filter(|&x| x != arm.clavicle) {
            joints.push((x, pose[x]));
            b = model.parent[x];
        }
    }
    joints
}

/// The arms where a stance's idle, `clip` (`stand_in`: the crouch idle kneeling, the ready idle getting up), draws them raised
/// (`Kept`, from its eyes in the view's frame; `raise`'s crouch hold as the gun goes up, `held_up`): posed at its start,
/// Kingman's arms swapped for his left-side gun as the step swaps them (`mirror`), and placed by `raised_in`. #484's review:
/// Tex's shots as he knelt, held as last drawn, left his rifle carried 37 degrees left of the view's middle and their tracers
/// came in from the picture's edge; Brutus's gun 26 degrees left; Flint's and Hawk's casings came out at the picture's left
/// in the scope. #468 raised it.
#[allow(clippy::too_many_arguments)]
fn ready_place(l: &Loaded, game: &Game, sk: &Skeleton, limbs: &Limbs, clip: usize, at: &Places, hand: usize,
               held: Option<(&HeldWeapon, (usize, Quat, Vec3))>, mirror: Option<&mirror_arm::MirrorArm>, shift: Option<&Shift>) -> Kept {
    let mut pose = l.model.pose(game, clip, 0.0, None, 0.0);
    if let Some(arms) = mirror {
        let normal = arms.torso(&l.model, &pose);
        arms.swap(&l.model, &mut pose, normal, 1.0);
    }
    let gun = held.map(|(w, (bone, mr, mt))| (bone, Mat4::from_rotation_translation(mr, mt), w.muzzle.point, w.fire_dir));
    raised_in(&l.model, pose, sk, limbs, at, hand, gun, shift)
}

/// `ready_place`'s arms in the idle's `pose` (the bones' local turns and places): seen from its eyes along its gun's heading
/// (`at`'s barrel, the clip's places averaged over it: the view's turn of the body stands the body so in it,
/// `clips_heading`), and moved by its ready move (`offset_of`, none without `shift`), as `raise` draws that clip playing,
/// its arm guard too; with the gun in hand's muzzle and barrel (`gun`: its bone, its mount on it, its muzzle point and
/// fire direction in its own frame; `Kept::gun`, in the frame of `hand`'s hand). The view's pitch and the aim's turn are
/// `raise`'s to add.
#[allow(clippy::too_many_arguments)]
fn raised_in(model: &Character, mut pose: Vec<(Quat, Vec3)>, sk: &Skeleton, limbs: &Limbs, at: &Places, hand: usize,
             gun: Option<(usize, Mat4, Vec3, Vec3)>, shift: Option<&Shift>) -> Kept {
    let world = model.world(&pose);
    let eye = world[sk.los.0].transform_point3(sk.los.1);
    let yaw = if at.barrel == Vec3::ZERO { 0.0 } else { (-at.barrel.x).atan2(-at.barrel.z) };
    let frame = Quat::from_rotation_y(yaw);
    let offset = shift.map_or(Offset::default(), |s| offset_of(&at.seen(yaw), 1, 0.0, hand, s));
    let pivot = (place_of(&world[limbs.arms[0].upper]) + place_of(&world[limbs.arms[1].upper])) / 2.0;
    let eyes = Mat4::from_translation(eye) * Mat4::from_quat(frame);
    let moved = offset.matrix(pivot, frame);
    let seen = eyes.inverse() * moved;
    // (in the hand's frame: the guard puts the hand back where the move has it, `reach::two_bone` and its turn)
    let gun = gun.map(|(bone, mount, muzzle, fire)| {
        let g = world[limbs.arms[hand].hand].inverse() * world[bone] * mount;
        (hand, g.transform_point3(muzzle), g.transform_vector3(fire))
    });
    // (the arm guard, as `raise` draws the raised arms: an arm whose moved shoulder is past the eyes' plane, whose elbow
    // comes up over the line 45 degrees under level from the eyes, or, the off arm, whose elbow is beside the face, is drawn
    // from its own shoulder, unmoved, by its share past the bound (`GUARD_RAMP`), its hand where the move puts it by two-bone
    // IK, the elbow bent the moved arm's way. Without it Flint's left upper arm stood at the picture's left edge for the
    // hold's 0.6 s at her knelt shots, which the guard keeps out of the picture once the hold lets go; #484's review)
    let mut clavicles = [0, 1].map(|h| seen * world[limbs.arms[h].clavicle]);
    for (h, clavicle) in clavicles.iter_mut().enumerate() {
        let arm = limbs.arms[h];
        let p = |b: usize| seen.transform_point3(place_of(&world[b]));
        let beside = if h == hand { f32::NEG_INFINITY } else { (GUARD_NEAR - p(arm.fore).length()).min(GUARD_BEHIND - p(arm.fore).z) };
        let past = (-p(arm.upper).z).max(p(arm.fore).y - p(arm.fore).z).max(beside);
        let g = smooth(past / GUARD_RAMP);
        let Some(above) = model.parent[arm.clavicle].filter(|_| g > 0.0) else { continue };
        let hand_at = moved * world[arm.hand];
        let [s, e, w] = [arm.upper, arm.fore, arm.hand].map(|b| moved.transform_point3(place_of(&world[b])));
        let line = (w - s).normalize_or(Vec3::NEG_Y);
        let m = world[above].inverse() * moved * world[above];
        let (_, mr, _) = m.to_scale_rotation_translation();
        let was = pose[arm.clavicle];
        pose[arm.clavicle] = ((mr * was.0).normalize().slerp(was.0, g).normalize(), m.transform_point3(was.1).lerp(was.1, g));
        reach::two_bone(model, &mut pose, arm, place_of(&hand_at), (e - s) - line * (e - s).dot(line));
        reach::set_world_rot(model, &mut pose, arm.hand, turn_of(&hand_at));
        *clavicle = eyes.inverse() * model.world(&pose)[arm.clavicle];
    }
    Kept { clavicles, joints: arm_joints(model, limbs, &pose), gun }
}

/// How many times a clip is posed to size the move in it (`places_of`), evenly over the clip: its places averaged, so its
/// sway doesn't size it by one moment of it. The demo's choice. A one-shot (the kneel's way down and up, a jump's) is posed
/// once instead, at the time it plays (`raise`, #484): its places averaged over the clip are where neither its start nor its
/// end has the arms, and Brutus's kneel had his arm across the picture as a dark slab and then his gun's stock filling it.
const OFFSET_SAMPLES: usize = 4;

/// A clip's places that size the arms' move in it (`offset_of`): the eyes (the `los` point), the gun hand's wrist, both
/// shoulders (the upper arms' joints, right then left), the way the gun in hand's barrel points (its `fire_dir`) and its
/// muzzle (both zero without a gun), in the model's space, each averaged over `OFFSET_SAMPLES` poses of it (`places_of`);
/// or from the eyes in the view's frame (`seen`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Places {
    eye: Vec3,
    wrist: Vec3,
    shoulders: [Vec3; 2],
    barrel: Vec3,
    muzzle: Vec3,
}

impl Places {
    /// The places in the view's frame, its heading `yaw` in the clip's space (rad about +y, as a body's yaw): from the eyes,
    /// turned so that the view looks along -z, its right is +x and up +y (#484).
    fn seen(&self, yaw: f32) -> Places {
        let q = Quat::from_rotation_y(-yaw);
        let from_eyes = |v: Vec3| q * (v - self.eye);
        let muzzle = if self.barrel == Vec3::ZERO { Vec3::ZERO } else { from_eyes(self.muzzle) };
        Places { eye: Vec3::ZERO, wrist: from_eyes(self.wrist), shoulders: self.shoulders.map(from_eyes), barrel: q * self.barrel, muzzle }
    }

    /// How far ahead of the eyes' plane the arms go (m, -z): as far as keeps both shoulders `Shift::behind` m behind it, at
    /// most `Shift::ahead`, never back (an arm whose shoulder is past the plane is re-posed from that shoulder, `raise`'s arm
    /// guard: #484 moved them all back there first, and Brutus's ready side run right lost its gun behind the eyes).
    fn ahead(&self, s: &Shift) -> f32 {
        let behind = self.shoulders.iter().map(|x| x.z - self.eye.z).fold(f32::INFINITY, f32::min);
        -(behind - s.behind).clamp(0.0, s.ahead)
    }

    /// How far the arms go across the view (m, +x right) for the gun hand `hand` (0 the right, 1 the left), its wrist `depth`
    /// m ahead of the eyes' plane once moved: in until that wrist is no further than `Shift::side` out to its own side of the
    /// eyes; and, `ready`, out until it is `Shift::side_min` out, the whole way at the plane or behind it, less ahead of it
    /// and not at all from `SIDE_FADE` ahead (#484).
    fn inward(&self, hand: usize, s: &Shift, ready: bool, depth: f32) -> f32 {
        let out = if hand == 0 { self.wrist.x - self.eye.x } else { self.eye.x - self.wrist.x };
        let fade = if ready { 1.0 - smooth(depth / SIDE_FADE) } else { 0.0 };
        let by = -(out - s.side).max(0.0) + (s.side_min - out).max(0.0) * fade;
        if hand == 0 { by } else { -by }
    }

    /// The shoulders' middle, the turn's pivot.
    fn pivot(&self) -> Vec3 {
        (self.shoulders[0] + self.shoulders[1]) / 2.0
    }

    /// Where the wrist goes by a turn (rad) about the pivot.
    fn wrist_by(&self, turn: f32) -> Vec3 {
        self.pivot() + Quat::from_rotation_x(turn) * (self.wrist - self.pivot())
    }

    /// Where the muzzle goes by a turn (rad) about the pivot (the eyes' place without a gun).
    fn muzzle_by(&self, turn: f32) -> Vec3 {
        if self.barrel == Vec3::ZERO {
            return self.eye;
        }
        self.pivot() + Quat::from_rotation_x(turn) * (self.muzzle - self.pivot())
    }

    /// The barrel's pitch over level after a turn (rad; 0 without a gun).
    fn barrel_by(&self, turn: f32) -> f32 {
        (Quat::from_rotation_x(turn) * self.barrel).y.clamp(-1.0, 1.0).asin()
    }

    /// Whether a turn (rad) leaves the barrel pointing at least `Shift::low` under level: the carried gun stays lowered. A
    /// clip without a gun has no such bound.
    fn lowered(&self, turn: f32, s: &Shift) -> bool {
        self.barrel == Vec3::ZERO || self.barrel_by(turn) <= -s.low
    }
}

/// How many steps the carried arms' turn is sized by (`stance_turn`, `offset_of`): over `Shift::steep_turn`, so a step is
/// a hundredth of a radian with `SHIFT`'s, #482's sixtieth of its 0.6 rad.
const TURN_STEPS: usize = 120;

/// A clip's places (`Places`) for the gun in hand `held` (its mount: the bone, turn and place) in the hand `hand` (0 the
/// right, 1 the left; `sk`'s `los` point and arms): averaged over the clip (`OFFSET_SAMPLES`), or at `time` alone (a
/// one-shot, `raise`). `mirror`: Kingman's arms swapped for his left-side gun as the step swaps them, all the way
/// (play_mirror_arm.rs `MirrorArm::swap`; `ready_yaw` too): his left hand then carries, swings and raises it as the clips
/// have his right do it, where #482 sized it in the clips' own pose, the gun's hand hanging empty (#484).
#[allow(clippy::too_many_arguments)]
fn places_of(l: &Loaded, game: &Game, sk: &Skeleton, limbs: &Limbs, clip: usize, time: Option<f32>, hand: usize,
             held: Option<(&HeldWeapon, (usize, Quat, Vec3))>, mirror: Option<&mirror_arm::MirrorArm>) -> Places {
    let d = l.model.anims[clip].duration;
    let times: Vec<f32> = match time {
        Some(t) => vec![t.clamp(0.0, d)],
        None => (0..OFFSET_SAMPLES).map(|i| d * i as f32 / OFFSET_SAMPLES as f32).collect(),
    };
    let n = times.len() as f32;
    let mut at = Places { eye: Vec3::ZERO, wrist: Vec3::ZERO, shoulders: [Vec3::ZERO; 2], barrel: Vec3::ZERO, muzzle: Vec3::ZERO };
    for t in times {
        let mut pose = l.model.pose(game, clip, t, None, 0.0);
        if let Some(arms) = mirror {
            let normal = arms.torso(&l.model, &pose);
            arms.swap(&l.model, &mut pose, normal, 1.0);
        }
        let world = l.model.world(&pose);
        at.eye += world[sk.los.0].transform_point3(sk.los.1) / n;
        at.wrist += place_of(&world[limbs.arms[hand].hand]) / n;
        for h in 0..2 {
            at.shoulders[h] += place_of(&world[limbs.arms[h].upper]) / n;
        }
        if let Some((w, (bone, mr, mt))) = held {
            let g = world[bone] * Mat4::from_rotation_translation(mr, mt);
            at.barrel += g.transform_vector3(w.fire_dir).normalize_or_zero();
            at.muzzle += g.transform_point3(w.muzzle.point) / n;
        }
    }
    at.barrel = at.barrel.normalize_or_zero();
    at
}

/// A stance's turn of the carried arms (rad), sized in its carried idle's places: the least that brings the gun hand's
/// wrist `Shift::reach` ahead of the eyes' plane once the arms are as far ahead as the shoulders let them (`Places::ahead`),
/// at most `Shift::turn`, and on until the barrel points no more than `Shift::steep` under level, at most
/// `Shift::steep_turn` (#484: Kingman's pistol, carried 73 degrees down at his hip, was left pointing 40 degrees down, under
/// the picture, at #482's most); never so far that the barrel points less than `Shift::low` under level (the turn pitches
/// it up, and the carried gun stays lowered: Tex's Minigun, carried with its barrel 16 degrees under level, was turned 27
/// degrees to bring his wrist out, its muzzle then 5 degrees over the view's middle and the gun across the top of the
/// picture; the stances' idles carry their barrels 6-35 degrees under level, the four characters' own guns and the two
/// Miniguns, BF_FIRST_PERSON_LOG's `barrel`). By `TURN_STEPS` steps: the hands hang under the shoulders, so the turn brings
/// them ahead the more the further it goes, within the most. One for the stance, its walk's, run's and dash's as its
/// idle's (each short of its own barrel's bound, `offset_of`), so the gun's pitch doesn't change with the gait.
fn stance_turn(idle: &Places, s: &Shift) -> f32 {
    let ahead = idle.ahead(s);
    let most = s.turn.max(s.steep_turn);
    let mut turn = 0.0;
    for a in (0..=TURN_STEPS).map(|i| most * i as f32 / TURN_STEPS as f32) {
        if !idle.lowered(a, s) {
            break;
        }
        turn = a;
        let reached = a >= s.turn - 1e-4 || idle.eye.z - (idle.wrist_by(a).z + ahead) >= s.reach;
        let steep = idle.barrel != Vec3::ZERO && idle.barrel_by(a) < -s.steep;
        if reached && !steep {
            break;
        }
    }
    turn
}

/// The arms' move in a clip (`Offset`; #482, the demo's), in the view's frame (`Places::seen`: +y up, -z ahead, +x right),
/// for the gun carried (`state` 0, turned by the stance's `turn`, `stance_turn`, at most as far as keeps this clip's own
/// barrel `Shift::low` under level: a back run's gun, held higher than the idle's, was turned up across the picture, #484)
/// or ready (1, not turned): ahead as far as the shoulders let it (`Places::ahead`) and on until the muzzle is
/// `Shift::muzzle` ahead of the eyes' plane, in across the view as far as the gun hand's wrist is out past `Shift::side`,
/// and out, ready, to `Shift::side_min` (`Places::inward`, the hand `hand`), and in on until the muzzle is no more than
/// `MUZZLE_EDGE` off the view's middle (at most `MUZZLE_IN` more), turned, then up until that wrist is
/// `Shift::under` m under the eyes, never down. Sized in each playing clip's own places and blended by the clips' weights in
/// the crossfade (`raise`), so the move is constant within a state (the idle, the walk, the run, the dash, the kneel, each
/// carried and ready) and the clips' own sway, lowering and raising read as they are, while each state's gun is in the
/// picture: a run's lean takes the head 0.15 m lower than the idle's over the same hands (Tex), which a move sized in the
/// idle alone put at the eyes' height.
fn offset_of(at: &Places, state: usize, turn: f32, hand: usize, s: &Shift) -> Offset {
    let turn = if state == 0 {
        (0..=TURN_STEPS).map(|i| turn * i as f32 / TURN_STEPS as f32).take_while(|&a| at.lowered(a, s)).last().unwrap_or(0.0)
    } else {
        0.0
    };
    let up = (at.eye.y - s.under[state] - at.wrist_by(turn).y).max(0.0);
    // (ahead: the shoulders' bound, and on until the muzzle is `Shift::muzzle` ahead of the eyes' plane, at most
    // `Shift::ahead`; then across, by the wrist's place ahead of the plane once moved)
    let short = if at.barrel == Vec3::ZERO { 0.0 } else { s.muzzle - (at.eye.z - at.muzzle_by(turn).z) };
    let z = at.ahead(s).min(-short).max(-s.ahead);
    let depth = at.eye.z - (at.wrist_by(turn).z + z);
    let x = at.inward(hand, s, state == 1, depth);
    // (the muzzle as moved, from the eyes: in until it is within MUZZLE_EDGE of the middle, if it is ahead of them)
    let m = at.muzzle_by(turn) - at.eye + Vec3::new(x, up, z);
    let x = if at.barrel == Vec3::ZERO || m.z >= 0.0 {
        x
    } else {
        let room = MUZZLE_EDGE.tan() * -m.z;
        x + (-room - m.x).clamp(0.0, MUZZLE_IN) - (m.x - room).clamp(0.0, MUZZLE_IN)
    };
    // (in across, toward the off hand's side, held back as the shoulders' middle once moved comes up beside the eyes: near
    // their plane and over their height, SHOULDERS_NEAR, SHOULDERS_OVER)
    let mid = at.pivot() - at.eye + Vec3::new(0.0, up, z);
    let beside = (1.0 - smooth((mid.z - s.behind) / (SHOULDERS_NEAR - s.behind).max(1e-3))) * smooth(mid.y / SHOULDERS_OVER);
    let x = if (hand == 0 && x < 0.0) || (hand == 1 && x > 0.0) { x * (1.0 - beside) } else { x };
    Offset { turn, by: Vec3::new(x, up, z) }
}

/// The turn about `across` (a unit axis, level) through `eyes` that points a barrel (its muzzle at `muzzle`, pointing `dir`)
/// at `target` (rad, + up; `raise`, the crosshair's ray `AIM_AT` m out), at most `AIM_PITCH` either way: the muzzle moves with
/// the turn, so it is found again from where the last one left it, three times (the second leaves under 0.01 degrees).
fn aim_pitch(eyes: Vec3, across: Vec3, muzzle: Vec3, dir: Vec3, target: Vec3) -> f32 {
    // (a direction's pitch about the axis: its angle from the level line square to it, in the plane square to it)
    let level = Vec3::Y.cross(across).normalize_or_zero();
    let up = across.cross(level);
    let pitch = |v: Vec3| v.dot(up).atan2(v.dot(level));
    if level == Vec3::ZERO || dir.length_squared() < 1e-12 {
        return 0.0;
    }
    let mut a = 0.0f32;
    for _ in 0..3 {
        let q = Quat::from_axis_angle(across, a);
        let at = eyes + q * (muzzle - eyes);
        a = wrap_angle(a + pitch(target - at) - pitch(q * dir)).clamp(-AIM_PITCH, AIM_PITCH);
    }
    a
}

/// The turn about the vertical through `eyes` that points a barrel (its muzzle at `muzzle`, pointing `dir`) at `target`
/// across the view (rad, + to the left, as play.rs reads a yaw), at most `most` either way (`AIM_YAW` for the view's own
/// turn, `aim_turn`; half a turn for what the barrel needs, `raise`'s take-back of the spine's turn): as `aim_pitch`, the
/// muzzle moves with the turn, so it is found again from where the last one left it, three times. 0 for a barrel pointing
/// straight up or down.
fn aim_yaw(eyes: Vec3, muzzle: Vec3, dir: Vec3, target: Vec3, most: f32) -> f32 {
    let yaw = |v: Vec3| (-v.x).atan2(-v.z);
    if dir.x * dir.x + dir.z * dir.z < 1e-12 {
        return 0.0;
    }
    let mut a = 0.0f32;
    for _ in 0..3 {
        let q = Quat::from_rotation_y(a);
        let at = eyes + q * (muzzle - eyes);
        a = wrap_angle(a + yaw(target - at) - yaw(q * dir)).clamp(-most, most);
    }
    a
}

/// The aim's turn of the arms and the gun about the eyes (`raise`): first about their vertical until the barrel points at
/// `target` across the view (`aim_yaw`), then about `across` (the view's right, level) until it points at it up and down
/// (`aim_pitch`); (yaw, pitch), rad. The third person turns the spine for both (play.rs `step_player`'s aim); the view takes
/// that turn back off the arms it draws (`Player::aim_turned`) and turns them so instead, which keeps the gun where the
/// clips hold it in the picture (#484's review).
fn aim_turn(eyes: Vec3, across: Vec3, muzzle: Vec3, dir: Vec3, target: Vec3) -> (f32, f32) {
    let yaw = aim_yaw(eyes, muzzle, dir, target, AIM_YAW);
    let q = Quat::from_rotation_y(yaw);
    (yaw, aim_pitch(eyes, across, eyes + q * (muzzle - eyes), q * dir, target))
}

/// The turn `aim_turn` gives (or a share of it, `raise`) in the model's space: about the vertical through `eyes` by `yaw`,
/// then about `across` through them by `pitch`.
fn turned_at(eyes: Vec3, across: Vec3, yaw: f32, pitch: f32) -> Mat4 {
    Mat4::from_translation(eyes) * Mat4::from_axis_angle(across, pitch) * Mat4::from_rotation_y(yaw) * Mat4::from_translation(-eyes)
}

/// How much of the aim's turn of the spine `raise` takes back off the arms it draws (rad, about +y): the spine was turned by
/// `turned` (play.rs `step_player`'s aim, `Player::aim_turned`, at the aim's `weight`) of the `need` the clips' gun has to
/// turn by to point at the crosshair; the view turns the arms by `view` itself (the carry round the root's column and the
/// turn to the clips' heading, `carry` + `lag`) and aims them by at most `AIM_YAW` more (`aim_yaw`). So what the barrel
/// needs past that, at the aim's weight, stays in the spine and the rest is taken back: all of it where the view's turn has
/// the clips' gun within AIM_YAW of the crosshair (the stance's poses, as #484's third round had it), and where it doesn't
/// (a jump, a dodge, the crouch's way down and up, the view swung quicker than the body turns) the spine keeps the gun on
/// the crosshair, as the third person's does. Taken back whole there, Tex's rifle was 14 degrees off the crosshair's ray in
/// a jump and 32 after a dodge (#484's third review, which proposed the bound). Never more than the spine turned, nor the
/// other way, but for what the view turns the arms itself (`view`), which the spine's keep undoes where the view's own aim
/// is at its bound: none with neither turn made (a need far past the view's turn, a lock close by aimed at from the muzzle
/// beside it, took 106 degrees back of the spine's 0.4, #484's fourth review; held to the spine's turn alone, the view's
/// carry of 7.7-9.6 degrees left the barrel 2.8-4.2 degrees off the crosshair's ray in Tex's fired dodge and as Tex, Brutus
/// and Flint rose from a kneel firing, where the take-back went 2.9-5.2 degrees past it, #484's fifth round).
fn aim_taken(turned: f32, need: f32, weight: f32, view: f32) -> f32 {
    let past = need - need.clamp(view - AIM_YAW, view + AIM_YAW);
    (turned - past * weight).clamp(turned.min(0.0) - view.abs(), turned.max(0.0) + view.abs())
}

/// A hold's next share (0-1: `Raise::hold`, `Raise::keep`; `raise`, #484) once what holds the arms is over: let go as the eyes
/// catch up with the head, held whole while they lag it (`bob`, m) by `KEEP_LAG` or more and by its smoothstep under that, at
/// least at the pace of `KEEP_OUT` (linearly), and never quicker than eased by `IK_TIME` (`k`, this step's share of it): let
/// go by the lag alone, a hold whose end found the eyes caught up went in one step.
fn let_go(was: f32, bob: f32, dt: f32, k: f32) -> f32 {
    let next = (was - dt / KEEP_OUT).min(smooth(bob / KEEP_LAG)).max(was * (1.0 - k));
    if next < 1e-3 { 0.0 } else { next }
}

/// The pose drawn this step, for what is placed on it (`Raise::drawn`): play.rs `step_player` hands it over once the joints
/// are written (`world`, the bones in the model's space). Only while the body view is up.
pub fn keep_drawn(p: &mut Player, world: &[Mat4]) {
    if let Some(r) = p.fp_body.as_mut() {
        r.drawn.clear();
        r.drawn.extend_from_slice(world);
    }
}

/// The bones as drawn (model space): the body view's pose, its arms moved for the eyes (`Raise::drawn`), while it is up;
/// the game's otherwise (`Player::last_world`, the corpse's and the hit parts' pose, #484). For what is placed on the drawn
/// body: the gun's muzzle (play_reticle.rs `muzzle`) and the Power Blade's effects.
pub fn drawn_world(p: &Player) -> &[Mat4] {
    p.fp_body.as_ref().filter(|r| r.drawn.len() == p.last_world.len()).map_or(&p.last_world, |r| &r.drawn)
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
///  - **The deathmatch Hunter Lord's arms up and down with the eyes** (#977, `dash_share`): his dash's clip, which a
///    player's Hunter Lord runs and dashes on, throws his head 0.29 m in every step. The eyes smooth that out, so both
///    arms take back as much as the eyes lag the head (and go `DASH_ARMS_LIFT` up), which keeps his Minigun in the
///    picture; his off arm's shoulder goes `DASH_OFF_DROP` lower, its hand kept where it is (`lower_shoulder`), so its
///    plate doesn't flash into it. As the view looks down on them they go up to `DASH_DOWN_DROP` lower (`look_down`). With the gun
///    up the torso of his clips swings the arms up to the eyes and round the body once a stride, walking, running, backing off and
///    stepping sideways: the clips' weight (`gun_up_moves`) holds them as the crouch's way does, below.
///  - **The arms and the gun as the clips have them, moved up into the picture as one piece** (#482): both clavicles
///    turned and moved by the playing clips' move, in the view's frame (`offset_of`: each clip's sized in its places seen
///    from its eyes, `Places::seen`, by their weights, carried to ready by the lift's smoothstep, `Raise::pair`; the turn
///    about the shoulders' middle as the pose has them; #484; a dodge's or a dive's roll not across the view), so the arms
///    keep the clips' pose, the hands their hold on the gun and the gun its place in the hand, and every clip's motion
///    (the walk's and the run's sway, the lowering and the raising, a reload, a switch, a throw) plays as the third person
///    plays it. The aim's turn of the spine
///    (`Player::aim_turned`) taken back off them as far as the view turns them itself (`aim_taken`, the barrel's need
///    measured again from the arms it places, `aim_yaw`); carried round the root's column with the eyes (`CARRY_MAX`,
///    `CARRY_RATE`, `Raise::carry`) and turned about the eyes' column to the clips' heading (`clips_heading`, `LAG_MAX`,
///    `Raise::lag`), so the body turning under the view doesn't swing them across the picture (#484). Turned about the
///    eyes until the barrel points at the crosshair's ray (with a lock too) as the aim pose is on, across the view and then
///    up and down (`aim_turn`, `AIM_AT`, `AIM_YAW`, `Player::aim_weight`), as the third person turns its spine, and by the
///    view's own pitch outside it (the raised gun up and down, the carried gun up only), at most `AIM_PITCH`. None of it through a
///    special use's whole-body clips, whose hands take hold of the world (`Raise::on`), nor for an arm on its way to or
///    from Kingman's hip holster (his reach's, `Raise::arms`). Drawn back along the camera's forward ray by a wall nearer
///    than the muzzle (`WALL_MARGIN`).
///  - **The arm guard** (`Raise::ik`, #484): an arm whose moved shoulder is past the eyes' plane, or whose elbow comes up
///    in the picture or beside the face (`GUARD_NEAR`, `GUARD_BEHIND`), is drawn from its own shoulder, unmoved, its hand
///    put where the move puts it by two-bone IK (play_reach.rs `two_bone`).
///  - **The holds** (#484): through a weapon pickup's whole-body clip the arms as the locomotion poses them, carried with
///    the eyes (`Raise::hold`); through the crouch's way down and up from where they were last drawn to the stance idle's
///    raised place as the lift goes up (`Raise::kept`, `Raise::keep`, `held_up`, `ready_place`, `Raise::raised`; its own
///    barrel turned to the crosshair's ray by the aim's weight, `aim_turn`, and by the view's pitch outside it), an
///    upper-body clip's arms let go to it from the held shoulders (`Raise::free`); each let go after its clips as the eyes
///    catch up with the head (`let_go`). The deathmatch Hunter Lord's arms are held so while he moves with the gun up
///    (`gun_up_moves`, #977), at the raised place at once in a view that begins there and until they are let go, with
///    `GUN_UP_SWAY` of his clips' own sway left in them.
///  - **The Shrike Heavy's arms up and down with the eyes with a cannon** (#1010, `runs_with_bar`, `run_share`): as he runs and dashes both
///    take back as much as the eyes lag the head and go `RUN_ARMS_DROP` lower, up to `RUN_DOWN_DROP` more as the view looks down, in the
///    same step as the Hunter Lord's.
///  - The arms' joints as the step posed them, before the view moved them, are kept (`Raise::restore`) for
///    `headless::apply` to put back on a frame the body is seen from outside; play.rs keeps the game's pose as the
///    character's last (`Player::last_world`) and the drawn one apart (`keep_drawn`, `drawn_world`).
///  - **The off hand on a heavy gun's side handle** (`handle_hold`, `on_bar`), after everything else (#977, #1010), while the
///    clips have its support point near the FOREGRIP (`OFF_NEAR`, `OFF_FAR`), by two-bone IK (play_reach.rs `two_bone`), its
///    shoulder brought toward the bar by what the arm lacks (`take_hold`), eased (`IK_TIME`): the stances' clips leave Tex's fist
///    0.15-0.18 m short of the Minigun's handle, in the air beside the gun (#465). A reload's hand at the magazine, a throw's, a hand
///    swinging free are the clips', and it comes off from where it last was on the bar (`Raise::gripped`). A rifle's and a pistol's
///    off hand are the clips' as they are.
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
    let goal = lift_goal(p, l.clips.special.is_some());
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
            (r.on, r.hold, r.arms, r.ik, r.follow, r.pair, r.retract) = (0.0, 0.0, [0.0; 2], [0.0; 2], [0.0; 2], None, 0.0);
            (r.kept, r.keep, r.raised, r.free, r.carry, r.lag, r.gripped, r.bar_run) = (None, 0.0, None, 0.0, 0.0, 0.0, None, 0.0);
            r.restore.clear();
            p.fp_body = Some(r);
            return;
        }
    };
    let k = |tau: f32| if fresh { 1.0 } else if dt > 0.0 { 1.0 - (-dt / tau).exp() } else { 0.0 };
    let ks = k(IK_TIME);
    // (the arms' joints as the game poses them, put back by `headless::apply` if the body is seen from outside this frame)
    r.restore.clear();
    r.restore.extend(limbs.arms.iter().flat_map(|a| [a.clavicle, a.upper, a.fore, a.hand]).map(|b| (b, pose[b])));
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
    // ---- a weapon pickup: the arms held as the locomotion poses them, carried by the torso's move less what the eyes lag
    // the head by, so with the eyes (`Raise::hold`, #484): the gun in hand stays in the picture as the body bends for the
    // new one and comes up with it. Carried with the head, they were off the eyes by the lag, 0.16-0.3 m as the body went
    // down and came up, and the old gun and then the new one came across the top of the picture for four or five frames
    // each (Tex's and Brutus's pickups). Let go as the eyes catch up (`let_go`) ----
    let picking = p.gun_use.as_ref().is_some_and(|u| u.overlay().is_some());
    r.hold = if picking { r.hold + (1.0 - r.hold) * ks } else { let_go(r.hold, bob.length(), dt, ks) };
    let world = if r.hold > 0.0 {
        let by = Mat4::from_translation(place_of(&world[limbs.torso]) - place_of(&wb[limbs.torso]) - bob);
        let mix = |a: (Quat, Vec3), b: (Quat, Vec3), t: f32| (a.0.slerp(b.0, t).normalize(), a.1.lerp(b.1, t));
        for arm in limbs.arms {
            if let Some(above) = l.model.parent[arm.clavicle] {
                let (_, q, t) = (world[above].inverse() * by * wb[arm.clavicle]).to_scale_rotation_translation();
                pose[arm.clavicle] = mix(pose[arm.clavicle], (q, t), r.hold);
            }
            for b in [arm.upper, arm.fore, arm.hand] {
                pose[b] = mix(pose[b], base[b], r.hold);
            }
        }
        l.model.world(pose)
    } else {
        world
    };
    // ---- the move, in the view's frame: each playing clip's (sized in its places seen from its eyes, `offset_of`; carried,
    // turned by the stance's turn, sized in its carried idle, `stance_turn`; a special set's in its own idle), by its weight in
    // the crossfade, eased; by the lift's smoothstep from the carried to the ready ----
    // (the view's heading in the model's space; and the arms carried about the root's column by as much as the eyes are,
    // from the body's heading to the one it turns to, `eye_heading`, at most CARRY_MAX: so the clips' arms are under the
    // eyes as the clips have them while the body catches up with a turn, at a side run's start, and running at a slant)
    let turned = r.turn.unwrap_or(p.muzzle_off);
    let view_yaw = wrap_angle(p.cam_yaw - p.yaw);
    // (no quicker than CARRY_RATE, so a flip from one side to the other as the aim passes half a turn off the body swings
    // over, `Raise::carry`)
    let want = wrap_angle(eye_heading(p, l, turned) - p.yaw).clamp(-CARRY_MAX, CARRY_MAX);
    let room = CARRY_RATE * dt;
    let carry = if fresh { want } else { r.carry + (want - r.carry).clamp(-room, room) };
    r.carry = carry;
    let frame = Quat::from_rotation_y(view_yaw);
    let eye_m = model.inverse().transform_point3(at);
    // (Kingman's arms swapped for his left-side gun, as the step swaps them: `places_of`)
    let mirror = l.mirror_arm.as_ref().filter(|_| l.reach.is_some() && p.hand > 0.5);
    let mut pair = [Offset::default(); 2];
    // (for the log: the stance idle's barrel pitch, rad)
    let mut idle_barrel = None;
    // (how far the view's turn of the body is off the clips' heading, `clips_heading`: the arms are turned by it about the
    // eyes' column, at most LAG_MAX, so the clips' gun points along the view on the whole as the turn catches up with it;
    // with none of the stance's poses playing it is eased out by IK_TIME, `Raise::lag`)
    let mut lag = r.lag * (1.0 - ks);
    if let Some(s) = r.shift {
        let gun_id = held.map_or(Entity::PLACEHOLDER, |(w, _)| w.entity);
        let mut places = |clip: usize, time: Option<f32>| match time {
            Some(t) => places_of(l, game, &sk, &limbs, clip, Some(t), hand, held, mirror),
            None => *r.places.entry((clip, gun_id, mirror.is_some())).or_insert_with(|| places_of(l, game, &sk, &limbs, clip, None, hand, held, mirror)),
        };
        let special = l.clips.special.as_ref().filter(|_| p.skill.special_motions);
        let stance = l.clips.slots.get(stance_of(l, p.weapon));
        let idle = match (special, stance) {
            (Some(set), _) => set.loco.idle,
            (None, Some(set)) => set.carry.idle.or(set.rp.idle),
            (None, None) => None,
        };
        let idle = idle.map(|clip| places(clip, None));
        idle_barrel = idle.map(|at| at.barrel_by(0.0));
        let turn = idle.map_or(0.0, |at| stance_turn(&at.seen(0.0), &s));
        if let Some(set) = stance {
            if let Some(heading) = clips_heading(p, l, set, &mut places) {
                let to = wrap_angle(turned - heading).clamp(-LAG_MAX, LAG_MAX);
                // (the deathmatch Hunter Lord stands on his general idle, none of the stance's poses (play_idle_pick.rs),
                // so his run's heading came in whole at its first step and turned his arms 32 degrees in it: for him it
                // comes in by the poses' share of the blend, #977, and for anyone with a cannon, #1010)
                lag = if heading_eased(l, held.map(|(w, _)| w)) { lag + wrap_angle(to - lag) * posed_share(p, l, set) } else { to };
            }
        }
        let total: f32 = p.layers.iter().map(|x| x.weight).sum();
        // (the view's heading in the clips' space, the arms carried and turned to the clips' heading)
        let seen_yaw = wrap_angle(view_yaw - carry - lag);
        // (a dodge's or a dive's roll, play.rs `Action::Dodge` and `Action::Dive`: not moved across the view, as main's move,
        // #482's, moves no clip. Sized at the roll's own time, its gun hand swung out to the side took the arms 0.10-0.20 m
        // in across, Brutus's right shoulder up beside his eyes behind their plane, where the arm guard leaves it, and his
        // shoulder plate filled half the picture to all of it for ten frames of his dodge, fired or not; #484's fourth review)
        // (the dodge's clips are both stances': a roll keeps the one it began with through a switch, #934)
        let roll = |clip: usize| l.clips.slots.iter().flat_map(|set| [set.carry.dodge_left, set.carry.dodge_right])
            .chain([stance.and_then(|set| set.dive)]).any(|c| c == Some(clip));
        for layer in p.layers.iter().filter(|_| total > 0.0) {
            let at = places(layer.clip, layer.once.then_some(layer.time)).seen(seen_yaw);
            for (i, x) in pair.iter_mut().enumerate() {
                let mut of = offset_of(&at, i, turn, hand, &s).part(layer.weight / total);
                if roll(layer.clip) {
                    of.by.x = 0.0;
                }
                *x = Offset { turn: x.turn + of.turn, by: x.by + of.by };
            }
        }
    }
    r.lag = lag;
    let pair = r.pair.map_or(pair, |was| [0, 1].map(|i| was[i].lerp(pair[i], ks)));
    r.pair = Some(pair);
    // (a whole-body chain: a special use's, or the Phase's teleport, #206)
    let whole = special_use::holds(p) || phase::holds(p);
    r.on += (if whole { 0.0 } else { 1.0 } - r.on) * ks;
    for h in 0..2 {
        r.arms[h] += (if busy(h) { 0.0 } else { 1.0 } - r.arms[h]) * ks;
    }
    let offset = pair[0].lerp(pair[1], smooth(r.lift)).part(r.on);
    // ---- the aim's turn of the spine (play.rs `step_player`'s aim, `Player::aim_turned`) taken back off the arms, as it
    // moved the torso the clavicles hang from (`unaim_of`), as far as the view turns them itself (`aim_taken`): it carries
    // them with the eyes and turns them to the clips' heading (`carry`, `lag`) and aims them about the eyes (`aim_turn`, at
    // most AIM_YAW). Turned by both, the barrel was off the crosshair's ray by the carry, 6-10 degrees either way, and the
    // gun slid 12 degrees across the picture as a knelt burst began or the hold let go (#484's review); taken back whole,
    // it was off by what the clips' gun is off the view's heading past AIM_YAW where the carry and the turn don't follow the
    // clips (a jump, a dodge, the crouch's way down and up: Tex's rifle 14 degrees off in a jump, 32 after a dodge, side-on
    // across the picture; #484's third review). The game's pose keeps the turn (`Player::last_world`); the arms the
    // pickup's hold puts back are the locomotion's, which never had it ----
    // (the torso's move as the spine's turn by `by` is taken back: its turn and its shift)
    let unaim_of = |by: f32| {
        if by.abs() <= 1e-5 {
            return (Quat::IDENTITY, Vec3::ZERO);
        }
        let mut unturned = pose.to_vec();
        locomotion::turn(&l.model, &mut unturned, &l.arm_chain, Vec3::Y, -by);
        let (_, q, t) = (l.model.world(&unturned)[limbs.torso] * world[limbs.torso].inverse()).to_scale_rotation_translation();
        (q, t)
    };
    // (each arm by its share of the move: the aim's turn taken back by `unaim` (as far as the arms are the pose's and not the
    // pickup's hold), carried about the root's column with the eyes and then about the eyes' column to the clips' heading,
    // and moved: about the shoulders' middle as the pose has them, carried)
    let to_heading = |share: f32| Mat4::from_translation(eye_m) * Mat4::from_rotation_y(lag * share) * Mat4::from_translation(-eye_m);
    let posed = 1.0 - r.hold;
    let shoulders = (place_of(&world[limbs.arms[0].upper]) + place_of(&world[limbs.arms[1].upper])) / 2.0;
    let placed_by = |(q, t): (Quat, Vec3), h: usize| {
        let unaimed = |share: f32| Mat4::from_rotation_translation(Quat::IDENTITY.slerp(q, share), t * share);
        let carried = to_heading(r.on * r.arms[h]) * Mat4::from_rotation_y(carry * r.on * r.arms[h]) * unaimed(r.on * r.arms[h] * posed);
        let pivot = (to_heading(r.on) * Mat4::from_rotation_y(carry * r.on) * unaimed(r.on * posed)).transform_point3(shoulders);
        offset.part(r.arms[h]).matrix(pivot, frame) * carried
    };
    let turn = camera::aim_turn(p);
    let forward = turn * Vec3::NEG_Z;
    let gun = |w: &[Mat4], bone: usize, mr: Quat, mt: Vec3| w[bone] * Mat4::from_rotation_translation(mr, mt);
    // (the aim: while the third person turns the spine to the crosshair (play.rs `step_player`'s aim, by `Player::aim_weight`),
    // the arms and the gun are turned about the eyes until the barrel points at the crosshair's ray AIM_AT m out, across the
    // view (at most AIM_YAW: what the clip's barrel is off the heading the arms are turned to) and then up and down (at most
    // AIM_PITCH; `aim_turn`), so the raised gun points where the crosshair is and keeps its place in the picture; the
    // view's body has no such bend of its spine, which carried the eyes forward and down, #465. #482 turned it to the view's
    // own axis, 6 degrees under the crosshair's ray, #484. And outside the aim turned by the view's own pitch, at most
    // AIM_PITCH, so the gun keeps its place in the picture: raised (the lift's smoothstep: a side step, the shot's hold, the
    // kneel) looking up or down, where left level it came 11 degrees up into the middle of the picture with the view 0.2 rad
    // down and #468's raised gun stayed at its bottom; carried looking up only, where the shoulders the move raises over the
    // eyes filled the picture's top with Brutus's shoulder plates as he ran looking 1 rad up (#484), and looking down the
    // carried gun stays where the body holds it, the feet under it (the product owner's look, #465))
    let across = model.inverse().transform_vector3(turn * Vec3::X);
    // (the crosshair's ray with a lock too, as #468's and #484's third round: aimed at the lock's own point (`Player::lock_aim`,
    // where the third person's guns and the shots aim; #484's fourth round), an enemy 0.9-1.3 m off put it nearer than the
    // muzzle and the gun swung 50-95 degrees across the picture, its side filling it, 8 degrees at 2 m (#484's fourth
    // review). Along the line from the eyes through the lock, AIM_AT m out, it is the ray's with the crosshair on the enemy,
    // but the lock is the point the last frame's ray met (play.rs `update_player`): as the lock came the barrel was 7.3
    // degrees off the ray with the enemy 1.1 m off and 2.2 at 1.3, against the ray's 0.7 and 0.6, and the muzzle stepped
    // twice as far; #484's fifth round)
    let aim_at = model.inverse().transform_point3(at + turn * camera::crosshair_local(p) * AIM_AT);
    // (how far the clips' gun has to turn to point at the crosshair: the aim's two passes turned the spine by `aim_turned`,
    // at the aim's weight, of the first pass's whole turn `aim_residual` (at most 1.9 rad; past it, a dodge's roll, the
    // second pass turns the rest), so about `aim_turned` with the aim whole and `aim_residual` with none. Then measured by
    // the view itself, the arms placed with what that leaves of the spine's turn (`aim_yaw`, unbounded): the third person
    // aims from its pose at where the crosshair's ray meets the world, the view from the arms it moves at the ray AIM_AT m
    // out, and the two were 1-2 degrees apart where the view's own turn is at its bound (Tex's and Flint's jumps, Brutus's
    // dodge, the crouch's way down: #484's fourth round). The arms are placed again where that moves what the spine keeps)
    let view_turn = carry + lag;
    let guess = aim_taken(p.aim_turned, p.aim_turned + (1.0 - p.aim_weight) * p.aim_residual, p.aim_weight, view_turn);
    let (mut taken, mut unaim) = (guess, unaim_of(guess));
    if let Some((w, (bone, mr, mt))) = held.filter(|_| p.aim_weight > 0.01) {
        let g = placed_by(unaim, hand) * gun(&world, bone, mr, mt);
        let short = aim_yaw(eye_m, g.transform_point3(w.muzzle.point), g.transform_vector3(w.fire_dir), aim_at, std::f32::consts::PI);
        // (what the arm in hand was turned by: the spine's turn less its share of what was taken back, and its share of the
        // view's turn)
        let share = r.on * r.arms[hand];
        let need = short + p.aim_turned - guess * share * posed + view_turn * share;
        let fixed = aim_taken(p.aim_turned, need, p.aim_weight, view_turn);
        if (fixed - guess).abs() > 1e-5 {
            (taken, unaim) = (fixed, unaim_of(fixed));
        }
    }
    let placed = |h: usize| placed_by(unaim, h);
    let (across_aim, aim) = held.filter(|_| p.aim_weight > 0.01).map_or((0.0, 0.0), |(w, (bone, mr, mt))| {
        let g = placed(hand) * gun(&world, bone, mr, mt);
        aim_turn(eye_m, across, g.transform_point3(w.muzzle.point), g.transform_vector3(w.fire_dir), aim_at)
    });
    let view_pitch = forward.y.clamp(-1.0, 1.0).asin().clamp(-AIM_PITCH, AIM_PITCH);
    let follow_pitch = if view_pitch > 0.0 { view_pitch } else { view_pitch * smooth(r.lift) };
    let yaw = across_aim * p.aim_weight;
    let pitch = aim * p.aim_weight + follow_pitch * (1.0 - p.aim_weight);
    let aimed = |share: f32| turned_at(eye_m, across, yaw * share, pitch * share);
    // (the wall: the arms and the gun drawn back along the camera's forward ray by what it leaves of the muzzle's reach
    // ahead of the eyes, in the model's space)
    // (each arm's share of the pitch and of the draw back: its own, `Raise::arms`, and none through a special use's whole-body
    // clips, `Raise::on`, as for the move: their hands hold things in the world, #484's review)
    let share = [0, 1].map(|h| r.on * r.arms[h]);
    let muzzle = held.map(|(w, (bone, mr, mt))| {
        (aimed(share[hand]) * placed(hand)).transform_point3(gun(&world, bone, mr, mt).transform_point3(w.muzzle.point))
    });
    let ahead = muzzle.map_or(0.0, |m| (model.transform_point3(m) - at).dot(forward));
    let room = ray_hit(at, forward, WALL_LOOK).unwrap_or(WALL_LOOK);
    r.retract += ((ahead + WALL_MARGIN - room).clamp(0.0, RETRACT_MAX) - r.retract) * k(RETRACT_TIME);
    let back = model.inverse().transform_vector3(-forward) * r.retract;
    // (both clavicles carried, turned and moved alike, each by its arm's share: the arm, the hand and what it holds go with
    // it as they are)
    let moved = [0, 1].map(|h| Mat4::from_translation(back * share[h]) * aimed(share[h]) * placed(h));
    // (the arm guard, #484: an arm whose shoulder as moved is past the eyes' plane along the view's heading, or whose elbow
    // comes up over the line 45 degrees under level from the eyes, is drawn from its own shoulder, unmoved, its hand put
    // where the move puts it by two-bone IK (`reach::two_bone`, the elbow bent the moved arm's way): its hand keeps its hold
    // on the gun while the arm comes up into the picture from below. The move is sized in the clips' places with both
    // shoulders behind the plane, and a side run, whose root is turned 75-95 degrees off the view, has one shoulder at the
    // plane: the move raised it over the eyes and its arm hung down across the picture (Flint's left in her side run
    // right, Brutus's in his back run), and #484's first round moved both arms back there instead, which took Brutus's gun
    // out of the picture behind his eyes. Past its bound by GUARD_RAMP the arm is wholly its own shoulder's, eased by IK_TIME)
    let heading = frame * Vec3::NEG_Z;
    let mut guard = [0.0f32; 2];
    for (h, g) in guard.iter_mut().enumerate() {
        let arm = limbs.arms[h];
        let ahead_of = |b: usize| (moved[h].transform_point3(place_of(&world[b])) - eye_m).dot(heading);
        let over = |b: usize| moved[h].transform_point3(place_of(&world[b])).y - eye_m.y;
        // (the off arm's elbow beside the face: nearer the eyes than GUARD_NEAR, and not behind their plane by more than
        // GUARD_BEHIND)
        let beside = if h == hand {
            f32::NEG_INFINITY
        } else {
            let e = moved[h].transform_point3(place_of(&world[arm.fore])) - eye_m;
            (GUARD_NEAR - e.length()).min(ahead_of(arm.fore) + GUARD_BEHIND)
        };
        let past = ahead_of(arm.upper).max(ahead_of(arm.fore) + over(arm.fore)).max(beside);
        *g = smooth(past / GUARD_RAMP) * r.arms[h] * r.on;
    }
    for h in 0..2 {
        r.ik[h] += (guard[h] - r.ik[h]) * ks;
        if guard[h] == 0.0 && r.ik[h] < 0.01 {
            r.ik[h] = 0.0;
        }
    }
    // (in the clavicle's parent's frame, `m`, so the joint's local turn and place take it; a guarded arm's toward its own)
    for (h, moved) in moved.iter().enumerate() {
        let clavicle = limbs.arms[h].clavicle;
        if let Some(above) = l.model.parent[clavicle] {
            let m = world[above].inverse() * *moved * world[above];
            let (_, mr, _) = m.to_scale_rotation_translation();
            let was = pose[clavicle];
            let to = ((mr * was.0).normalize(), m.transform_point3(was.1));
            pose[clavicle] = (to.0.slerp(was.0, r.ik[h]).normalize(), to.1.lerp(was.1, r.ik[h]));
        }
    }
    for h in (0..2).filter(|&h| r.ik[h] > 0.0) {
        let arm = limbs.arms[h];
        let hand_at = moved[h] * world[arm.hand];
        let [s, e, w] = [arm.upper, arm.fore, arm.hand].map(|b| moved[h].transform_point3(place_of(&world[b])));
        let line = (w - s).normalize_or(Vec3::NEG_Y);
        reach::two_bone(&l.model, pose, arm, place_of(&hand_at), (e - s) - line * (e - s).dot(line));
        reach::set_world_rot(&l.model, pose, arm.hand, turn_of(&hand_at));
    }
    // ---- how near the off hand is to a heavy gun's side handle, for its hold on it, last of all below, and the log: as the clips and the arms'
    // move have the two, and not as the guard has drawn them: an arm too short for the gun falls short of it from its own shoulder, the further
    // the higher the view looks, and the Hunter Lord's hand was up to 10 cm from the FOREGRIP in the picture so, where on the bar it is 3.5, #977
    let grip_seen: Option<(usize, OffGrip)> = held.filter(|(w, _)| holds_handle(w)).zip(main).and_then(|((w, (bone, mr, mt)), gh)| {
        let o = 1 - gh;
        let near = || off_grip(&(moved[gh] * gun(&world, bone, mr, mt)), w, &(moved[o] * world[limbs.arms[o].hand]), support(o));
        (p.second.is_none() && !busy(o)).then(|| (o, near()))
    });
    // ---- the deathmatch Hunter Lord's arms and gun up and down with the eyes as he runs and dashes (#977): his dash's
    // clip throws his head up and down by 0.29 m in every step, which the eyes smooth out and his arms, posed by it, kept,
    // so his Minigun went up and down through the bottom of the picture (#935 put the camera 0.12 m higher instead). By
    // the clip's weight (`dash_share`), both clavicles take back as much as the eyes lag the head, up and down, and go
    // `DASH_ARMS_LIFT` up, moved as one after the turns and the guard, so the gun stays in his hand as they have it (his off
    // hand goes on its handle after this, last of all, below); the pickup's hold has taken the whole of the lag off already.
    // And his off arm's shoulder goes lower, its hand kept where it is: kept at its height from his head, as his gun arm's is,
    // his left shoulder plate, level with the eyes and over them in this clip, filled up to a quarter of the picture once a
    // stride before he had that hold (`DASH_OFF_DROP`). Looking down on them they go lower, or the gun and that arm fill the
    // picture (`DASH_DOWN_DROP`) ----
    let steady = dash_share(&p.layers, l.clips.dash_run) * (1.0 - r.hold);
    // (and the Shrike Heavy's, as he runs and dashes with a cannon (`runs_with_bar`, `run_share`, #1010), whose clip took his forearm up past the
    // camera once a stride with the hand on the bar: a little under where the eyes' lag taken back has them (`RUN_ARMS_DROP`), and lower
    // looking down (`RUN_DOWN_DROP`). His shoulder plate stays out of the picture without the other's lower shoulder)
    r.bar_run += (if runs_with_bar(l, held.map(|(w, _)| w)) { 1.0 } else { 0.0 } - r.bar_run) * ks;
    let on_bar_run = r.bar_run * run_share(p, l) * (1.0 - r.hold);
    let up_with_eyes = (DASH_ARMS_LIFT - DASH_DOWN_DROP * look_down(p) - bob.y) * steady
        - (RUN_ARMS_DROP + RUN_DOWN_DROP * look_down(p) + bob.y) * on_bar_run;
    if steady > 0.0 {
        lower_shoulder(&l.model, pose, limbs.arms[1 - hand], DASH_OFF_DROP * steady);
    }
    if steady > 0.0 || on_bar_run > 0.0 {
        shift_arms(&l.model, pose, &limbs, Vec3::Y * up_with_eyes);
    }
    // ---- the crouch's way down and up (stand2crouch, crouch2stand, none of the stance's poses: `is_pose`): the arms held in
    // the picture as they were drawn in the last step before it (`Raise::kept`), coming in with its clips' weight, smoothed,
    // and let go after them as the eyes catch up with the head (`KEEP_LAG`, `KEEP_OUT`; #484). Their clips swing the gun down
    // and across the body as the head goes down and comes up, and drawn so, Brutus's was out of the picture for 0.3-0.45 s
    // of each, his forearm across it as he came down and his gun's stock filling it as he got up (the tester's kneel, #482);
    // #468 held the gun in the picture through them. Held at the stance idle's raised place instead as the lift goes up
    // (`held_up`, `ready_place`: a shot, the aim, the kneel's own raise; the raised arms' guard in it), eased from one idle's
    // place to the other's as the idle it is taken from changes (`Raise::raised`), turned as the raised arms are, its own
    // barrel to the crosshair's ray by the aim's weight and to the view's pitch outside it (the clips' turn, `yaw` and
    // `pitch`, is found for the clips' gun, swung down and across the body: it turned Brutus's held gun 6-12 degrees up, its
    // muzzle 15 over the picture's middle), and an upper-body clip's arms let go to it from the held shoulders (`Raise::free`:
    // a reload, a switch, a throw; #484's review) ----
    let set = l.clips.slots.get(stance_of(l, p.weapon));
    // (and so are the deathmatch Hunter Lord's while he moves with the gun up, `gun_up_moves`, whose clips' torso swings them up to
    // the eyes: once a stride they covered 94% of the picture as he fired on the run and 96% in a side step, and 86% still when moved
    // with the eyes as in his dash. In three things his hold is not the crouch's, #977. A view that begins in the middle of such a move
    // (P, a respawn, a hand-over, another camera's end) has no arms drawn before it to hold, and holds them at the raised place at once.
    // Once they are wholly there the arms drawn before the hold are dropped, so as the gun comes down they stay at the raised place, turned
    // with the view, until the hold lets them go to the clips' own: the old ones are where the view looked as the hold began, and with the
    // view turned 0.8 rad since, up or down, going back to them took the gun over 69% and 75% of the picture. And a little of the
    // clips' sway is left in them, `GUN_UP_SWAY`)
    let moving = set.map_or(0.0, |set| gun_up_moves(p, l, set));
    let way_share = set.map_or(0.0, |set| {
        let way = |clip: usize| Some(clip) == set.stand2crouch || Some(clip) == set.crouch2stand;
        (p.layers.iter().filter(|x| way(x.clip)).map(|x| x.weight).sum::<f32>() + moving).min(1.0)
    });
    let view = Mat4::from_translation(eye_m) * Mat4::from_rotation_y(view_yaw);
    let done = l.model.world(pose);
    r.keep = if way_share > 0.0 && (r.kept.is_some() || r.keep > 0.0 || moving > 0.0) {
        r.keep.max(smooth(way_share))
    } else {
        let_go(r.keep, bob.length(), dt, ks)
    };
    r.free += (if arms_overlay(p) { 1.0 } else { 0.0 } - r.free) * ks;
    if moving > 0.99 && held_up(&r) >= 1.0 && r.keep > 0.999 {
        r.kept = None;
    }
    let up = if r.kept.is_some() { held_up(&r) } else { 1.0 };
    let place = set.and_then(|set| stand_in(p, l, set)).filter(|_| r.keep > 0.0 && up > 0.0).map(|clip| {
        let gun_id = held.map_or(Entity::PLACEHOLDER, |(w, _)| w.entity);
        let at = *r.places.entry((clip, gun_id, mirror.is_some()))
            .or_insert_with(|| places_of(l, game, &sk, &limbs, clip, None, hand, held, mirror));
        ready_place(l, game, &sk, &limbs, clip, &at, hand, held, mirror, r.shift.as_ref())
    });
    r.raised = match (place, r.raised.take()) {
        (Some(to), Some(was)) => Some(was.toward(&to, ks)),
        (to, _) => to,
    };
    let raised = r.raised.as_ref();
    // (for the log: the raised arms' aim across and pitch, rad)
    let mut held_aim = (0.0, 0.0);
    if r.keep > 0.0 && (r.kept.is_some() || raised.is_some()) {
        let kept = r.kept.as_ref();
        // (how much they are held: his less a little on the move)
        let by = r.keep * (1.0 - GUN_UP_SWAY * smooth(moving));
        let mix = |a: (Quat, Vec3), b: (Quat, Vec3), t: f32| (a.0.slerp(b.0, t).normalize(), a.1.lerp(b.1, t));
        let gun_at = raised.and_then(|at| at.gun_seen(&l.model, &limbs));
        let (yaw, aim) = gun_at.filter(|_| p.aim_weight > 0.01)
            .map_or((0.0, 0.0), |(m, d)| aim_turn(eye_m, across, view.transform_point3(m), view.transform_vector3(d), aim_at));
        let follow = if kept.is_some() { follow_pitch } else { view_pitch };
        held_aim = (yaw * p.aim_weight, aim * p.aim_weight + follow * (1.0 - p.aim_weight));
        let pitched = turned_at(eye_m, across, held_aim.0, held_aim.1) * view;
        for h in 0..2 {
            let clavicle = limbs.arms[h].clavicle;
            if let Some(above) = l.model.parent[clavicle] {
                let local = |m: Mat4| {
                    let (_, q, t) = (done[above].inverse() * m).to_scale_rotation_translation();
                    (q, t)
                };
                let from = kept.map_or(pose[clavicle], |kept| local(view * kept.clavicles[h]));
                let to = raised.map_or(from, |at| mix(from, local(pitched * at.clavicles[h]), up));
                pose[clavicle] = mix(pose[clavicle], to, by);
            }
        }
        let joints = by * (1.0 - r.free);
        let joint = |at: Option<&Kept>, b: usize| at.and_then(|at| at.joints.iter().find(|j| j.0 == b)).map(|j| j.1);
        for (b, own) in arm_joints(&l.model, &limbs, pose) {
            let from = joint(kept, b).unwrap_or(own);
            let to = joint(raised, b).map_or(from, |at| mix(from, at, up));
            pose[b] = mix(pose[b], to, joints);
        }
    } else {
        r.keep = 0.0;
    }
    if r.keep <= 0.0 && way_share <= 0.0 {
        r.kept = Some(Kept { clavicles: [0, 1].map(|h| view.inverse() * done[limbs.arms[h].clavicle]), joints: arm_joints(&l.model, &limbs, pose), gun: None });
    }
    // ---- the off hand on a heavy gun's handle by its character's hold (`handle_hold`; the deathmatch Hunter Lord's alone in #977, everyone's
    // since #1010), last of all, as the holds above put the arms' joints back without it: on the gun where they, the move with the eyes and the
    // sway leave it. It is on while the clips have the hand near the FOREGRIP (`grip_seen`, `OffGrip::on_it`), or the arms' hold keeps them from
    // going where they have it: a side step's clip swings the Hunter Lord's 0.3 m off the gun. A jump's has it up to 0.65 m off, and it goes with
    // that. An upper-body clip has it as far as it has the arms (`overlaid`): a reload takes it off the bar and brings it back, and as it fades
    // out over a side step the hold keeps the hand there. With no bar to hold it comes off from where it last was on one (`Raise::gripped`), and
    // so it does from a bar the clips take it off (`along`): the hold goes with the bar as far as they have the hand on it. As a run to the left
    // began, the cannon swung ahead and out to the right with the hold still going after it, and the shoulder, brought up to half a metre
    // toward it, came past the eyes and covered a quarter of the picture for a tenth of a second (the Colonist, Brutus and Tex, #1010). The
    // deathmatch Hunter Lord's goes with the bar all the way, as #977 left him ----
    let o = 1 - hand;
    let there = grip_seen.map_or(0.0, |(_, clips)| clips.on_it(r.keep * (1.0 - overlaid(p, l))));
    r.follow[hand] = 0.0;
    r.follow[o] += (there - r.follow[o]) * ks;
    if there == 0.0 && r.follow[o] < 0.01 {
        r.follow[o] = 0.0;
    }
    let (arm, e) = (limbs.arms[o], smooth(r.follow[o]));
    let joints = [arm.upper, arm.fore, arm.hand];
    if let Some((w, (bone, mr, mt))) = held.filter(|(w, _)| holds_handle(w) && main.is_some()) {
        let own = handle_hold(l);
        let hold = HandleHold { inward: r.handle.unwrap_or(own.inward), ..own };
        let now = l.model.world(pose);
        let to = on_bar(w, &gun(&now, bone, mr, mt), now[arm.hand], support_at(o), &hold);
        let hang = hold.elbow.map_or_else(|| elbow_bend(&now, arm), |way| if o == 1 { -across } else { across } * way.x + Vec3::NEG_Y * way.y);
        let mut on = pose.to_vec();
        take_hold(&l.model, &mut on, arm, &to, hold.stretch, hang);
        let on_it = (view.inverse() * l.model.world(&on)[arm.clavicle], joints.map(|b| on[b]));
        let along = if hunter_lord(l) { 1.0 } else { there / there.max(r.follow[o]).max(1e-6) };
        r.gripped = Some(match r.gripped {
            Some(was) if along < 1.0 => gripped_toward(&was, &on_it, along),
            _ => on_it,
        });
    }
    r.gripped = r.gripped.filter(|_| e > 0.0);
    if let (Some((clavicle, on)), Some(above)) = (r.gripped, l.model.parent[arm.clavicle]) {
        let mix = |a: (Quat, Vec3), b: (Quat, Vec3)| (a.0.slerp(b.0, e).normalize(), a.1.lerp(b.1, e));
        let (_, q, at) = (done[above].inverse() * view * clavicle).to_scale_rotation_translation();
        pose[arm.clavicle] = mix(pose[arm.clavicle], (q, at));
        for (b, to) in joints.into_iter().zip(on) {
            pose[b] = mix(pose[b], to);
        }
    }
    // test hook: BF_FIRST_PERSON_LOG=1 - twice a second (and on the first step) the eyes, how much of the head's bob they
    // took out (and how far the deathmatch Hunter Lord's arms, or the Shrike Heavy's with a cannon, go up for it, and how
    // far down the Hunter Lord's off arm's shoulder is: `steady`, `on_bar_run`), the gun's lift, the view's turn, the arms'
    // move (now, and the clips' carried and ready: the turn in degrees and the shift in the view's frame, right, up and
    // back), how far the arms are carried round the root's column and turned about the eyes' to the clips' heading, the
    // pickup's hold and the crouch's (and how far the crouch's is at the raised place, `held_up`, and has let the joints go
    // to an upper-body clip, `Raise::free`), the aim's turn across and its pitch with the spine's turn taken back and the
    // whole of it (`aim_taken`) and the raised arms' own while they are held there (`Raise::raised`), the wall's draw back
    // and each arm's guard (right, left), the muzzle's place in the picture and how far its barrel is off the crosshair's
    // ray and off the line to where it is aimed, each arm's wrist and shoulder in the camera's space (right, up, ahead as
    // -z), and the off hand's distances from holding a heavy gun's handle, in the clips' pose (`grip_seen`) and as drawn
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
        // picture's bottom edge is `FOV_Y`'s half, 27.7 degrees, under it; and its barrel's way off the crosshair's ray,
        // degrees right of it and over it, and off the line from the muzzle to where the aim points it (`aim_at`: the ray
        // AIM_AT m out), which leaves out its toe-in to that point, a degree or so with the muzzle far right)
        let muzzle = held.map_or(String::new(), |(w, (bone, mr, mt))| {
            let g = gun(&done, bone, mr, mt);
            let (at, d, ray) = (seen.transform_point3(g.transform_point3(w.muzzle.point)), seen.transform_vector3(g.transform_vector3(w.fire_dir)),
                                camera::crosshair_local(p));
            let line = seen.transform_point3(aim_at) - at;
            let (right, over) = (|v: Vec3| v.x.atan2(-v.z).to_degrees(), |v: Vec3| v.y.atan2(Vec2::new(v.x, v.z).length()).to_degrees());
            format!(", the muzzle {:.1} degrees under the view's middle and {:.1} right of it, its barrel {:.1} right of the crosshair's ray and {:.1} over it \
                     ({:.1} and {:.1} off the line to where it is aimed)",
                    (-at.y).atan2(-at.z).to_degrees(), at.x.atan2(-at.z).to_degrees(), right(d) - right(ray), over(d) - over(ray),
                    wrap_angle((right(d) - right(line)).to_radians()).to_degrees(), over(d) - over(line))
        });
        let shown = |o: Offset| format!("{:.1} deg {:.3}", o.turn.to_degrees(), o.by);
        let arm_note = if steady > 0.0 || on_bar_run > 0.0 {
            format!(", the arms {up_with_eyes:.3} m up with the eyes, the off shoulder {:.3} down", DASH_OFF_DROP * steady)
        } else {
            String::new()
        };
        println!("t={:.2} first person body: eye {at:.3}{arm_note}, its bob smoothed {:.3} m, lift {:.2}, turn {:.3} rad, move {} (carried {}, ready {}, on {:.2}), \
                  carried {:.1} deg and {:.1} to the clips' heading, hold {:.2} and {:.2} ({:.2} at the raised place, {:.2} let go to the clips), the stance idle's \
                  barrel {:.1} deg over level, aim {:.1} deg across and {:.1} pitch (the spine's {:.1} taken back of {:.1}; the raised arms' {:.1} and {:.1}), \
                  retract {:.3}, \
                  the arms' guard {:.2} {:.2}{muzzle}{arms}{grip}",
                 p.sim_time, bob.length(), r.lift, r.turn.unwrap_or(p.muzzle_off), shown(offset), shown(pair[0]), shown(pair[1]), r.on,
                 (carry * r.on).to_degrees(), (lag * r.on).to_degrees(), r.hold, r.keep, if r.raised.is_some() { up } else { 0.0 }, r.free,
                 idle_barrel.unwrap_or(0.0).to_degrees(), yaw.to_degrees(), pitch.to_degrees(), taken.to_degrees(), p.aim_turned.to_degrees(), held_aim.0.to_degrees(),
                 held_aim.1.to_degrees(), r.retract, r.ik[0], r.ik[1]);
    }
    p.fp_body = Some(r);
}

/// What the cut leaves of a body, for a test of what one sees of oneself (play_vehicle_cab_fit.rs, #1002).
#[cfg(test)]
pub(super) use headless::beheaded;

/// The body view's mesh cut: the head and the neck out of the controlled character's skinned meshes, the rest of the
/// body drawn on its own clips. A triangle is the head's by its vertices' skin weights on the
/// head's bones (`head_bones`: Bip01 Head and every bone under it, the face's, the hair's and the helmet's, and Bip01
/// Neck and Neck1): the skin meshes are split by material, not by body part (todo/268 leads 3.1: Tex's and Flint's heads
/// are geosets of their own, Hawk's suit carries a tenth of her head, Brutus's head is three quarters of a geoset that is
/// also his belly and his legs), so the cut is the line on the skin where that weight is half (`HEAD_SHARE`): the
/// triangles the line crosses are clipped on it, and the cut's rim, found across the meshes by its places (a mesh's uv
/// seams copy vertices, and the rim of Brutus's and Hawk's necks runs through two meshes), is closed with a flat cap. The meshes are the character's own (`spawn_model` makes
/// each geoset's), cut in place, so the see-through copies and the refraction twins of play_stealth.rs, which share
/// their handles, are cut too, and put back whole when the view is left (or control passes).
///
/// **The shadow keeps the head** (#497; before it the cut body cast its own, headless). While the cut holds, each part
/// whose mesh it changed (`touches`) casts none (`NotShadowCaster`) and a whole copy of it casts the part's (`ShadowCopy`:
/// the mesh as it was, the part's skin and material, on `SHADOW_LAYER`, which the directional lights are given and no
/// camera has, `light_copies`); a part the cut left as it was casts its own. So the shadow is the drawn pose's, the
/// whole body's (with the view's move of the arms and the gun, not the third person's pose): the copy's skin is the
/// part's, the same joints, written by the same step.
/// Of bevy 0.16.1's ways to put a mesh in the shadow and not in the picture, this one, as:
///  - render layers alone don't do it: what the camera draws and what the light casts are the same mesh, and the camera
///    must draw the cut one;
///  - a material that discards the head in the picture but not in the shadow pass would need a material of its own on
///    the body, where play_stealth.rs's fades, play_vengar.rs's heat figures and play_powerups.rs's shells all work on
///    the parts' standard ones, a mark of the head on every vertex, and its prepass would cut the shadow too (the shadow
///    pass is a depth prepass from the light, with no flag of its own in the shader); and the neck would be left open;
///  - the copy is drawn in the shadow pass alone and the cut part in the picture alone, so each mesh is skinned once in
///    each pass it is in, as the cut part alone was in both before. What is done twice is bevy's joint palette: it keeps one
///    for each skinned entity (bevy_pbr 0.16.1 `extract_skins`), so a copy adds the skeleton's matrices again each frame,
///    for the parts the cut changes only.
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

    /// Whether the head's cut changes mesh `a`: a vertex of one of its triangles is the head's (`HEAD_SHARE` or more of its
    /// weight on `region`, the test `cut` makes). `cut` drops or clips every triangle with such a vertex and keeps every
    /// other as it was, so a mesh without one comes out of it the same shape (its vertices in another order) and casts
    /// the shadow it cast (#497: no copy for it).
    pub fn touches(a: &Arrays, region: &[bool]) -> bool {
        a.indices.iter().any(|&v| share(a, v as usize, region) - HEAD_SHARE >= 0.0)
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

    /// The triangles of `model`'s skin with the head cut out (`cut`), its bones as `world` has them (the model's frame): what a body in a
    /// vehicle's seat can see of itself (#1002: play_vehicle_cab_fit.rs's test).
    #[cfg(test)]
    pub fn beheaded(model: &Character, world: &[Mat4]) -> Vec<[Vec3; 3]> {
        let src: Vec<Arrays> = model.geosets.iter().map(|g| Arrays { positions: g.positions.clone(), normals: g.normals.clone(), uvs: g.uvs.clone(),
                                                                    joints: g.joints.clone(), weights: g.weights.clone(), indices: g.indices.clone() }).collect();
        let skin: Vec<Mat4> = world.iter().zip(&model.inverse_bind).map(|(w, ib)| *w * *ib).collect();
        cut(&src, &head_bones(model)).0.iter().flat_map(|a| {
            let at: Vec<Vec3> = (0..a.positions.len()).map(|v| {
                a.joints[v].iter().zip(a.weights[v]).filter(|(_, w)| *w > 0.0)
                    .filter_map(|(&j, w)| skin.get(j as usize).map(|m| m.transform_point3(Vec3::from(a.positions[v])) * w)).sum()
            }).collect();
            a.indices.chunks_exact(3).map(|t| [at[t[0] as usize], at[t[1] as usize], at[t[2] as usize]]).collect::<Vec<_>>()
        }).collect()
    }

    /// The meshes cut and the meshes as they were, for putting them back; the parts that cast no shadow meanwhile and
    /// their whole copies that cast it (#497).
    pub struct Filter {
        /// the body whose meshes are cut (its root entity)
        root: Option<Entity>,
        /// per cut mesh: its handle and the mesh before
        cut: Vec<(Handle<Mesh>, Mesh)>,
        /// the parts whose meshes the cut changed (`touches`), given `NotShadowCaster` while it holds
        no_shadow: Vec<Entity>,
        /// their whole copies (`ShadowCopy`), which cast the shadow in their place
        copies: Vec<Entity>,
        /// it was made while the body cast no shadow at all, at a chopper's sticks (#985, play_cockpit.rs `shade_pilot`), so with no copies:
        /// made again once he is out of there (#1002), or his shadow on the ground would have no head
        bare: bool,
        /// BF_FIRST_PERSON_HEADLESS=1 (a test hook): the controlled character's head is cut out in the third person too,
        /// to look at the cut from outside
        always: bool,
    }

    impl Default for Filter {
        /// Nothing cut; the hook read.
        fn default() -> Self {
            Filter { root: None, cut: vec![], no_shadow: vec![], copies: vec![], bare: false, always: std::env::var("BF_FIRST_PERSON_HEADLESS").is_ok_and(|v| v.trim() == "1") }
        }
    }

    /// Every directional light that hasn't it is given the copies' layer (`SHADOW_LAYER`) beside its own (called as the
    /// copies are made, and each frame they exist for a light made since), so the one that casts the characters' shadows
    /// (level_scene.rs `spawn_lighting`, play.rs `test_floor`; the Vengar view turns its shadows off and on again,
    /// play_vengar.rs `vision_lights`, and leaves its layers alone) casts the copies. Given once to each light and left on
    /// it: no view has the layer, so the light lights the views it lit, and casts nothing more once the copies are gone.
    /// Directional lights only, as no point or spot light casts shadows today
    /// (level_scene.rs `lamp_light`, play.rs's and the effects' lights: `shadows_enabled` off); one that did would get no
    /// shadow of the cut parts at all (they cast none, and the copies aren't on its layer).
    fn light_copies(commands: &mut Commands, lights: &Query<(Entity, Option<&RenderLayers>), With<DirectionalLight>>) {
        let copies = RenderLayers::layer(SHADOW_LAYER);
        for (e, layers) in lights {
            let layers = layers.cloned().unwrap_or_default();
            if !layers.intersects(&copies) {
                commands.entity(e).try_insert(layers.with(SHADOW_LAYER));
            }
        }
    }

    /// After the camera and the guns have been placed: the view's state for the next frame and its mesh cut. While the
    /// character is seen from its eyes and the camera is within `BODY_OUT` of them: the character keeps its `Raise` (its
    /// `at` cleared, for its next step to set), its aimed stance (`Player::fp_ready`; not while a cutscene holds or walks
    /// it: its script's start holds it some seconds before the cutscene's camera is the view, and the raised stance would
    /// show through them), the shots' rule for a body in the way (`Player::view_near`, `body_ahead`), and its meshes
    /// cut (`cut`) with its shadow whole (the parts the cut changed cast none, their whole copies cast it: `ShadowCopy`,
    /// #497); at any other time (the view off or suspended, control passed to another character, or a new body)
    /// none of them, the meshes put back whole and casting their own shadow, the copies gone, and the arms the step moved
    /// for the eyes put back as the game posed them (`Raise::restore`; not on a body its ragdoll poses), so a cut to
    /// another camera, which shows the body from outside at once, has no frame of them (#484). In a vehicle's seat (`begin_seat`, #1002) the
    /// meshes are cut the same way and nothing else is done: the seat has its own pose (play_vehicle_seated.rs), and the shots of one who
    /// fires from there leave the gun in its hand. The copies and the parts'
    /// flags are commands, made at `Update`'s next sync point (`plugin`), before the frame is drawn: the frame the cut is
    /// made in draws the cut meshes with the copies' shadow, and the frame it ends in the whole ones with theirs.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(mut commands: Commands, mut fp: ResMut<FirstPerson>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
                 children: Query<&Children>, skins: Query<&Mesh3d, (With<SkinnedMesh>, Without<ShadowCopy>)>,
                 parts: Query<(&Mesh3d, &SkinnedMesh, Option<&MeshMaterial3d<StandardMaterial>>, Option<&vengar::Heated>),
                              (Without<NotShadowCaster>, Without<ShadowCopy>)>,
                 lights: Query<(Entity, Option<&RenderLayers>), With<DirectionalLight>>, mut meshes: ResMut<Assets<Mesh>>,
                 mut joints: Query<&mut Transform>) {
        let root = player.loaded.as_ref().map(|l| l.root);
        let body = fp.seen && fp.seat.is_none() && near_eyes(&player);
        let wanted = if body || fp.seat.is_some() || (fp.headless.always && !player.dead) { root } else { None };
        let at_the_sticks = vehicle_riders::in_seat(&player) == Some(vehicle_riders::Seat::Pilot);
        let armed = fp.seat.is_some() && vehicle_riders::in_seat(&player).is_some_and(vehicle_eyes::armed);
        player.fp_ready = (body && fp.ready || armed) && !player.held && player.script_walk.is_empty();
        if body {
            player.fp_body.get_or_insert_with(Raise::default).at = None;
        } else if let Some(r) = player.fp_body.take() {
            if let Some(l) = player.loaded.as_ref().filter(|l| player.ragdoll.is_none() && r.root == Some(l.root)) {
                for &(bone, (q, t)) in &r.restore {
                    if let Some(mut tr) = l.joints.get(bone).and_then(|&e| joints.get_mut(e).ok()) {
                        (tr.rotation, tr.translation) = (q, t);
                    }
                }
            }
        }
        for u in squad.0.iter_mut() {
            (u.fp_ready, u.fp_seat, u.view_near, u.fp_body) = (false, false, None, None);
        }
        // (and the shots' rule: they leave the eye when a wall or a body is nearer than the hand's muzzle)
        player.view_near = body.then(|| {
            let (eye, turn) = camera::view(&player);
            body_ahead(&player, &squad, eye, turn * camera::crosshair_local(&player), BODY_LOOK).unwrap_or(f32::INFINITY)
        });
        if fp.headless.root == wanted && (at_the_sticks || !fp.headless.bare) {
            if !fp.headless.copies.is_empty() {
                light_copies(&mut commands, &lights);
            }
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
        // (and its shadow its own again: the copies gone, the parts casting. The part's mesh is given it again as well:
        // bevy_pbr 0.16.1's `extract_meshes_for_gpu_building` takes a mesh's flags again only when one of its listed
        // components changes, which NotShadowCaster's removal isn't, and the mesh put back marks its `Mesh3d` changed a
        // frame late (bevy_render's `mark_3d_meshes_as_changed_if_their_assets_changed` reads the asset events before
        // they are sent that frame), so a part that hadn't moved would cast nothing for the frame the head comes back)
        for e in fp.headless.copies.drain(..) {
            commands.entity(e).try_despawn();
        }
        for e in fp.headless.no_shadow.drain(..) {
            let mut part = commands.entity(e);
            part.try_remove::<NotShadowCaster>();
            if let Ok(mesh) = skins.get(e) {
                part.try_insert(mesh.clone());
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
        let region = head_bones(&l.model);
        let (now, caps) = cut(&src, &region);
        let triangles = (now.iter().map(|a| a.indices.len() / 3).sum::<usize>(), src.iter().map(|a| a.indices.len() / 3).sum::<usize>());
        for ((handle, _), a) in kept.iter().zip(now) {
            if let Some(mesh) = meshes.get_mut(handle) {
                a.write(mesh);
            }
        }
        // the shadow (#497): each part the cut changed casts none, and its whole copy casts its shadow. The parts are the
        // body's skinned meshes that cast (play_stealth.rs's depth copies and refraction twins and play_powerups.rs's
        // shells share their meshes but cast none), each copy under its part with the part's own material (play_vengar.rs's
        // heat figures keep it aside meanwhile, `Heated`) and one mesh as it was for all the parts that share one
        let touched: Vec<bool> = src.iter().map(|a| touches(a, &region)).collect();
        let mut whole: Vec<Option<Handle<Mesh>>> = vec![None; kept.len()];
        let (mut no_shadow, mut copies) = (vec![], vec![]);
        for e in children.iter_descendants(root) {
            let Ok((mesh, skin, own, heated)) = parts.get(e) else { continue };
            let Some(i) = kept.iter().position(|(h, _)| *h == mesh.0).filter(|&i| touched[i]) else { continue };
            let Some(material) = own.map(|m| m.0.clone()).or_else(|| heated.map(|h| h.0.clone())) else { continue };
            let full = whole[i].get_or_insert_with(|| meshes.add(kept[i].1.clone())).clone();
            copies.push(commands.spawn((ShadowCopy, Mesh3d(full), MeshMaterial3d(material), skin.clone(), NoFrustumCulling, RenderLayers::layer(SHADOW_LAYER),
                                        Transform::IDENTITY, Visibility::Inherited, ChildOf(e))).id());
            commands.entity(e).try_insert(NotShadowCaster);
            no_shadow.push(e);
        }
        if !copies.is_empty() {
            light_copies(&mut commands, &lights);
        }
        if std::env::var("BF_FIRST_PERSON_LOG").is_ok() {
            println!("t={:.2} first person body: {} triangles of {} after the head's cut and its {caps} caps, {} meshes, {} of them changed and cast by \
                      {} whole copies, the camera {:.3} m out from the eyes", player.sim_time, triangles.0, triangles.1, kept.len(),
                     touched.iter().filter(|&&t| t).count(), copies.len(), camera::boom_now(&player));
        }
        fp.headless = Filter { root: Some(root), cut: kept, no_shadow, copies, bare: at_the_sticks, always: fp.headless.always };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #977: the Hunter Lord's off arm's shoulder goes down by the drop (`lower_shoulder`), the whole arm from its clavicle, while
    /// the hand stays where it was and turned as it was.
    #[test]
    fn a_lowered_shoulder_keeps_its_hand() {
        let (model, arm) = one_arm();
        let mut pose = model.bind_local();
        let was = model.world(&pose);
        lower_shoulder(&model, &mut pose, arm, 0.1);
        let now = model.world(&pose);
        assert!((place_of(&now[3]) - place_of(&was[3]) - Vec3::NEG_Y * 0.1).length() < 1e-4, "the shoulder down: {}", place_of(&now[3]));
        assert!(place_of(&now[5]).distance(place_of(&was[5])) < 1e-3, "the hand where it was: {}", place_of(&now[5]));
        assert!(turn_of(&now[5]).angle_between(turn_of(&was[5])) < 1e-3, "and turned as it was");
    }

    /// A model that is one arm, and its bones: the root, a torso 1 m up, a clavicle 0.1 m right of it, the upper arm 0.15 m on, the forearm
    /// 0.3 m down and the hand 0.3 m ahead of that.
    fn one_arm() -> (Character, reach::Bones) {
        let at = [Vec3::ZERO, Vec3::Y, Vec3::X * 0.1, Vec3::X * 0.15, Vec3::NEG_Y * 0.3, Vec3::NEG_Z * 0.3];
        let model = Character {
            bones: (0..6).collect(), parent: (0..6usize).map(|i| i.checked_sub(1)).collect(), bind_rows: vec![Mat3::IDENTITY; 6], bind_pos: vec![Vec3::ZERO; 6],
            parent_point: at.to_vec(), child_point: vec![Vec3::ZERO; 6], inverse_bind: vec![Mat4::IDENTITY; 6], geosets: vec![], anims: vec![], face_anims: vec![],
            default_face: None, face: None, hardpoints: Default::default(), part_collision: vec![vec![]; 6].into(), part_mass_centre: vec![None; 6],
            part_spheres: vec![None; 6], bounds: None,
        };
        (model, reach::Bones { clavicle: 2, upper: 3, fore: 4, hand: 5 })
    }

    /// #977: an arm takes hold where it is put (`take_hold`), its hand there and turned so: one that reaches with its shoulder where it was, one
    /// too short for it at the stretch it is let with its shoulder straight nearer by what it lacks, and no more; its elbow bent the way told, the
    /// way it was bent already among them (`elbow_bend`, #1010).
    #[test]
    fn an_arm_takes_hold_with_its_shoulder_brought_to_it() {
        let (model, arm) = one_arm();
        // (the shoulder at (0.25, 1, 0), 0.6 m of arm under it)
        let was = model.bind_local();
        let place = |pose: &[(Quat, Vec3)], b: usize| place_of(&model.world(pose)[b]);
        let (shoulder, turned) = (place(&was, arm.upper), Quat::from_rotation_z(0.4));
        // (its elbow under the shoulder and behind the hand: down and back off the line between the two)
        let own = elbow_bend(&model.world(&was), arm);
        assert!(own.distance(Vec3::new(0.0, -0.15, 0.15)) < 1e-5, "bent {own}");
        for (way, lacks) in [(Vec3::new(0.1, -0.2, -0.35), 0.0), (Vec3::new(-0.2, 0.1, -0.8), 0.8307 - 0.54)] {
            for hang in [Vec3::X, Vec3::NEG_X + Vec3::NEG_Y, own] {
                let mut pose = was.clone();
                take_hold(&model, &mut pose, arm, &Mat4::from_rotation_translation(turned, shoulder + way), 0.9, hang);
                let [s, e, w] = [arm.upper, arm.fore, arm.hand].map(|b| place(&pose, b));
                assert!(w.distance(shoulder + way) < 1e-3, "the hand where it is put: {w}");
                assert!(turn_of(&model.world(&pose)[arm.hand]).angle_between(turned) < 1e-3, "and turned so");
                assert!((s - shoulder).distance(way.normalize() * lacks) < 1e-3, "the shoulder {} from where it was, {lacks} m short", s - shoulder);
                // (the elbow's way off the line from the shoulder to the hand)
                let line = (w - s).normalize();
                let off = |v: Vec3| v.reject_from_normalized(line).normalize();
                assert!(off(e - s).dot(off(hang)) > 0.999, "the elbow {}, not {}", off(e - s), off(hang));
            }
        }
    }

    /// A heavy gun's off hand is on its handle (`on_handle`): with the hand's SUPPORT_HAND, its support point lands on the
    /// gun's FOREGRIP slid so far in along the bar toward the barrel (`handle_grip`) and its frame is the FOREGRIP's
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
        // (the grip is 0.2 m in from the FOREGRIP, square to the barrel, toward its line: +x for this gun)
        let inward = 0.2;
        let grip = handle_grip(&heavy, fore, inward);
        let (barrel, slid) = ((heavy.muzzle.point - heavy.grip).normalize(), grip.point - fore.point);
        assert!((slid.length() - inward).abs() < 1e-5 && slid.dot(barrel).abs() < 1e-5, "slid so far square to the barrel");
        let line = |p: Vec3| reach::distance_to_segment(p, heavy.grip, heavy.muzzle.point + barrel * 5.0);
        assert!((line(fore.point) - line(grip.point) - inward).abs() < 1e-3, "toward the barrel's line");
        assert_eq!(grip.rot, fore.rot, "its frame the handle's");
        assert_eq!(handle_grip(&heavy, fore, 0.0).point, fore.point, "none without the offset");
        assert!(line(handle_grip(&heavy, fore, 9.0).point) < 1e-3, "never past the barrel's line");
        let held = on_handle(&heavy, &gun, clip, Some(support), inward);
        assert!(held.transform_point3(support.point).distance(gun.transform_point3(grip.point)) < 1e-5, "the support point on the handle");
        let (_, hand_turn, _) = held.to_scale_rotation_translation();
        let (_, gun_turn, _) = gun.to_scale_rotation_translation();
        assert!((hand_turn * support.rot).angle_between(gun_turn * grip.rot) < 1e-4, "the hand's frame the handle's");
        let bare = on_handle(&heavy, &gun, clip, None, inward);
        assert!(place_of(&bare).distance(gun.transform_point3(grip.point)) < 1e-5, "the wrist on the handle");
        assert!(turn_of(&bare).angle_between(turn_of(&clip)) < 1e-5, "its turn kept");
        for other in [gun_with(1, Some(fore)), gun_with(HANDLE_CLASS, None)] {
            assert!(!holds_handle(&other));
            assert_eq!(on_handle(&other, &gun, clip, Some(support), inward), clip, "the clip's hold");
            assert_eq!(on_bar(&other, &gun, clip, Some(support), &TEX_HOLD), clip, "in a hold rolled round the bar too");
        }
        // (a hold, `on_bar`, #977: unrolled the support point is on the FOREGRIP itself; rolled, the hand has gone about the bar's
        // middle, its place along the bar and off that middle kept, and its wrist, over the bar, back toward the eyes and down)
        let hold = |hold: HandleHold| gun.inverse() * on_bar(&heavy, &gun, clip, Some(support), &hold);
        let held = |roll: f32| hold(HandleHold { roll, ..SHRIKE_HOLD });
        let (was, now) = (held(0.0), held(0.6));
        assert!(was.transform_point3(support.point).distance(fore.point) < 1e-5, "the support point on the FOREGRIP");
        let side = (fore.point - heavy.grip).reject_from_normalized(barrel).normalize();
        // (moved toward the bar, #1010: back and down in the gun's frame, its turn kept)
        let closer = hold(HandleHold { toward: Vec2::new(-0.02, -0.015), roll: 0.0, ..SHRIKE_HOLD });
        let by = closer.transform_point3(support.point) - fore.point;
        assert!(by.distance(barrel * -0.02 + barrel.cross(side) * -0.015) < 1e-5 && turn_of(&closer).angle_between(turn_of(&was)) < 1e-3, "moved by {by}");
        let middle = fore.point + barrel * BAR_MIDDLE.x + barrel.cross(side) * BAR_MIDDLE.y;
        let round = now * was.inverse();
        assert!(round.transform_point3(middle).distance(middle) < 1e-5 && round.transform_vector3(side).distance(side) < 1e-5, "about the bar's middle");
        let over = round.transform_vector3(barrel.cross(side));
        assert!(over.distance(barrel.cross(side) * 0.6f32.cos() - barrel * 0.6f32.sin()) < 1e-5, "what is over the bar goes back and down: {over}");
    }

    /// The arms' move (`offset_of`): ahead until the nearer shoulder is `behind` behind the eyes, at most `ahead`, back as
    /// far as puts one already past that there (at most `ahead`), and up until the gun hand's wrist is `under` under them,
    /// never down (a wrist already high enough); carried, turned forward about the shoulders' middle until the wrist is
    /// `reach` ahead of the eyes, at most `turn` and short of the barrel pointing less than `low` under level
    /// (`stance_turn`), and ready never turned. The numbers are Tex's ready idle's on the test map (BF_FIRST_PERSON_LOG):
    /// his wrist 0.57 m under his eyes, his shoulders 0.29 and 0.16 m behind them.
    #[test]
    fn the_arms_move_up_and_ahead_short_of_the_shoulders() {
        // (`steep` past what the turns here leave of the barrel's pitch: `a_steep_barrel_is_turned_up_in_front` has it)
        let s = Shift {
            under: [0.3, 0.25], behind: 0.05, ahead: 0.3, side: 0.25, reach: 0.3, turn: 0.6, low: 0.05, steep: 0.6, steep_turn: 1.2, side_min: 0.15,
            muzzle: 0.4,
        };
        let eye = Vec3::new(0.0, 2.0, -0.2);
        // (a barrel pointing ahead and 60 degrees down, its muzzle 0.7 m ahead of the eyes, past `muzzle`)
        let down = Vec3::new(0.0, -60f32.to_radians().sin(), -60f32.to_radians().cos());
        let at = Places {
            eye, wrist: Vec3::new(0.24, 1.43, -0.09), shoulders: [Vec3::new(0.22, 1.79, 0.09), Vec3::new(-0.22, 1.76, -0.04)], barrel: down,
            muzzle: Vec3::new(0.24, 1.0, -0.9),
        };
        let turn = stance_turn(&at, &s);
        let ready = offset_of(&at, 1, turn, 0, &s);
        assert_eq!(ready.turn, 0.0, "the ready gun isn't turned");
        assert!((ready.by - Vec3::new(0.0, 0.32, -0.11)).length() < 1e-5, "up 0.32 and ahead 0.11: {ready:?}");
        // (carried: turned until the wrist is `reach` ahead of the eyes, its height then brought to `under`; this wrist
        // hangs 0.36 m from the shoulders' middle, so 0.3 m out is past `turn`, which then holds)
        assert!((turn - s.turn).abs() < 1e-4, "at most `turn`: {turn}");
        let s = Shift { reach: 0.2, turn: 1.0, ..s };
        let turn = stance_turn(&at, &s);
        let carried = offset_of(&at, 0, turn, 0, &s);
        assert!(carried.turn > 0.0 && carried.turn < s.turn, "turned: {carried:?}");
        let moved = carried.matrix(at.pivot(), Quat::IDENTITY).transform_point3(at.wrist);
        assert!(eye.z - moved.z >= s.reach - 1e-4 && eye.z - moved.z < s.reach + 0.01, "the wrist out to `reach`: {moved}");
        assert!((eye.y - moved.y - s.under[0]).abs() < 1e-4, "`under` the eyes: {moved}");
        // (a barrel 10 degrees under level is turned at most to `low` under it, short of the reach)
        let level = Places { barrel: Vec3::new(0.0, -10f32.to_radians().sin(), -10f32.to_radians().cos()), ..at };
        let low = stance_turn(&level, &s);
        let pitched = level.barrel_by(low);
        assert!(low > 0.0 && low < turn && pitched <= -s.low && pitched > -s.low - 0.02, "lowered: {low} {pitched}");
        assert_eq!(stance_turn(&Places { barrel: Vec3::NEG_Z, ..at }, &s), 0.0, "a level barrel isn't turned");
        // (another clip of the stance whose barrel is held higher is turned only as far as its own barrel allows)
        assert!(level.barrel_by(offset_of(&level, 0, turn, 0, &s).turn) <= -s.low + 1e-6, "each clip short of its own barrel's bound");
        // (the wrist already high and out, a shoulder at the eyes' plane: no turn and not moved back (`raise`'s arm guard
        // re-poses that arm); one far behind: at most `ahead`; one far ahead: not back either)
        let high = Places { wrist: Vec3::new(0.1, 1.85, -0.5), shoulders: [Vec3::new(0.1, 1.8, -0.2), at.shoulders[1]], barrel: level.barrel, ..at };
        assert_eq!(stance_turn(&high, &s), 0.0, "out already: no turn");
        assert!(offset_of(&high, 0, 0.0, 0, &s).by.length() < 1e-6, "not moved: {:?}", offset_of(&high, 0, 0.0, 0, &s));
        let far = Places { shoulders: [Vec3::new(0.1, 1.8, 0.9), Vec3::new(-0.1, 1.8, 0.9)], ..high };
        assert!((offset_of(&far, 1, 0.0, 0, &s).by.z + s.ahead).abs() < 1e-6, "at most `ahead`");
        let past = Places { shoulders: [Vec3::new(0.1, 1.8, -1.0), Vec3::new(-0.1, 1.8, -0.9)], ..high };
        assert_eq!(offset_of(&past, 1, 0.0, 0, &s).by.z, 0.0, "never back");
    }

    /// A gun held far back (Brutus's ready side run right: its muzzle 0.19 m ahead of the eyes, his left shoulder at their
    /// plane) is moved ahead past the shoulders' bound until its muzzle is `Shift::muzzle` ahead of the eyes, at most
    /// `Shift::ahead`; one whose muzzle is past that already isn't; nor is a clip without a gun.
    #[test]
    fn a_gun_held_far_back_comes_out_to_the_muzzles_reach() {
        let s = SHIFT;
        // (in the view's frame, Brutus's ready side run right, about: #484's measure of its places from the eyes)
        let at = Places {
            eye: Vec3::ZERO, wrist: Vec3::new(-0.07, -0.44, 0.53), shoulders: [Vec3::new(-0.21, -0.01, 0.62), Vec3::new(-0.44, 0.07, -0.03)],
            barrel: Vec3::NEG_Z, muzzle: Vec3::new(-0.2, -0.33, -0.19),
        };
        let by = offset_of(&at, 1, 0.0, 0, &s).by;
        assert!((by.z + (s.muzzle - 0.19)).abs() < 1e-5, "ahead to the muzzle's reach: {by}");
        // (and its wrist, under the eyes and behind their plane, out to `side_min` right of them)
        assert!((by.x - (s.side_min + 0.07)).abs() < 1e-5, "out to `side_min`: {by}");
        let far = Places { muzzle: Vec3::new(-0.2, -0.33, -2.0), ..at };
        assert_eq!(offset_of(&far, 1, 0.0, 0, &s).by.z, 0.0, "out already");
        assert!((-offset_of(&Places { muzzle: Vec3::new(0.0, 0.0, 5.0), ..at }, 1, 0.0, 0, &s).by.z - s.ahead).abs() < 1e-6, "at most `ahead`");
        assert_eq!(offset_of(&Places { barrel: Vec3::ZERO, muzzle: Vec3::ZERO, ..at }, 1, 0.0, 0, &s).by.z, 0.0, "no gun, no reach");
    }

    /// A gun whose muzzle is past `MUZZLE_EDGE` off the view's middle once moved (Brutus's carried guns, 39-46 degrees left of
    /// the view) is moved in across the view until it is at the edge, at most `MUZZLE_IN`; one within it, or behind the
    /// eyes' plane, isn't.
    #[test]
    fn a_muzzle_past_the_edge_is_brought_in() {
        let s = SHIFT;
        // (Brutus's carried idle seen from his eyes, about: #484's measure of its places; moved 0.29 m ahead by his shoulders)
        let at = Places {
            eye: Vec3::ZERO, wrist: Vec3::new(0.13, -0.46, 0.32), shoulders: [Vec3::new(0.18, 0.05, 0.57), Vec3::new(-0.47, 0.01, 0.34)],
            barrel: Vec3::new(-0.66, 0.0, -0.75).normalize(), muzzle: Vec3::new(-0.38, -0.53, -0.12),
        };
        let moved = |at: &Places| {
            let by = offset_of(at, 0, 0.0, 0, &s).by;
            (by, at.muzzle + by)
        };
        let (by, m) = moved(&at);
        assert!((m.x.atan2(-m.z) + MUZZLE_EDGE).abs() < 1e-4, "at the edge: {m} by {by}");
        let (by, m) = moved(&Places { muzzle: Vec3::new(0.38, -0.53, -0.12), ..at });
        assert!((m.x.atan2(-m.z) - MUZZLE_EDGE).abs() < 1e-4, "the other way alike: {m} by {by}");
        assert!((moved(&Places { muzzle: Vec3::new(-0.8, -0.53, -0.12), ..at }).0.x - MUZZLE_IN).abs() < 1e-6, "at most `MUZZLE_IN`");
        assert_eq!(moved(&Places { muzzle: Vec3::new(-0.1, -0.53, -0.12), ..at }).0.x, 0.0, "within the edge");
        assert_eq!(moved(&Places { muzzle: Vec3::new(-0.46, -0.53, 0.6), ..at }).0.x, 0.0, "behind the eyes");
    }

    /// The move in across the view is held back where it brings the shoulders' middle up beside the eyes (`SHOULDERS_NEAR`,
    /// `SHOULDERS_OVER`): Brutus's crouch walk, bent forward under his head, its shoulders over his eyes; not with the
    /// shoulders under the eyes, nor with the body turned off the view (a back run's), whose middle stays behind.
    #[test]
    fn the_move_in_across_is_held_back_beside_the_eyes() {
        let s = SHIFT;
        // (Brutus's crouch walk seen from his eyes, ready: #484's measure of its places; the wrist 0.34 m out, 0.09 past `side`)
        let walk = Places {
            eye: Vec3::ZERO, wrist: Vec3::new(0.342, -0.305, 0.565), shoulders: [Vec3::new(0.309, 0.082, 0.548), Vec3::new(-0.356, 0.071, 0.499)],
            barrel: Vec3::new(0.2, -0.1, -1.0).normalize(), muzzle: Vec3::new(0.216, -0.214, -0.162),
        };
        let x = offset_of(&walk, 1, 0.0, 0, &s).by.x;
        assert!(x < 0.0 && x > -0.02, "mostly held back: {x}");
        // (its shoulders under the eyes: the whole move in, to `side`)
        let low = Places { shoulders: walk.shoulders.map(|v| v - Vec3::Y * 0.4), ..walk };
        let x = offset_of(&low, 1, 0.0, 0, &s).by.x;
        assert!((x + (0.342 - s.side)).abs() < 1e-4, "under the eyes, moved in: {x}");
        // (Brutus's back run right, turned off the view, his right shoulder ahead and the left far behind, the wrist 0.87 m out:
        // the middle stays 0.29 m behind the plane, and the whole move in, to `side`)
        let turned = Places {
            wrist: Vec3::new(0.866, -0.408, 0.169), shoulders: [Vec3::new(0.529, 0.062, 0.126), Vec3::new(0.064, -0.157, 0.603)],
            barrel: Vec3::new(0.3, -0.1, -1.0).normalize(), muzzle: Vec3::new(0.702, -0.377, -0.556), ..walk
        };
        let x = offset_of(&turned, 1, 0.0, 0, &s).by.x;
        assert!((x + (0.866 - s.side)).abs() < 1e-4, "turned off the view, moved in: {x}");
        // (the left hand's alike, from the left; and a move out, toward the gun hand's side, is never held back)
        let mirror = |p: &Places| Places {
            wrist: p.wrist * Vec3::new(-1.0, 1.0, 1.0), shoulders: [p.shoulders[1], p.shoulders[0]].map(|v| v * Vec3::new(-1.0, 1.0, 1.0)),
            barrel: p.barrel * Vec3::new(-1.0, 1.0, 1.0), muzzle: p.muzzle * Vec3::new(-1.0, 1.0, 1.0), ..*p
        };
        let x = offset_of(&mirror(&walk), 1, 0.0, 1, &s).by.x;
        assert!(x > 0.0 && x < 0.02, "the left hand's held back alike: {x}");
        let near = Places { wrist: Vec3::new(0.05, -0.305, 0.565), ..walk };
        let x = offset_of(&near, 1, 0.0, 0, &s).by.x;
        assert!((x - (s.side_min - 0.05)).abs() < 1e-4, "out to `side_min`, not held back: {x}");
    }

    /// A hold is let go as the eyes catch up with the head (`let_go`): whole while they lag it by `KEEP_LAG` or more, less the
    /// pace of `KEEP_OUT`; eased by `IK_TIME` at the quickest, when they have caught up; however the eyes lag, under a step
    /// of that pace once `KEEP_OUT` is over, and gone a few eased steps later.
    #[test]
    fn a_hold_is_let_go_as_the_eyes_catch_up() {
        let (dt, k) = (1.0 / 15.0, 1.0 - (-(1.0f32 / 15.0) / IK_TIME).exp());
        let lagging = let_go(1.0, KEEP_LAG, dt, k);
        assert!((lagging - (1.0 - dt / KEEP_OUT)).abs() < 1e-6, "lagging: only the pace of KEEP_OUT, {lagging}");
        let caught = let_go(1.0, 0.0, dt, k);
        assert!((caught - (1.0 - k)).abs() < 1e-6, "caught up: eased, not dropped, {caught}");
        let mut hold = 1.0;
        let steps = (KEEP_OUT / dt).ceil() as usize;
        for _ in 0..steps {
            hold = let_go(hold, 1.0, dt, k);
        }
        assert!(hold <= dt / KEEP_OUT, "KEEP_OUT over: {hold}");
        for _ in 0..6 {
            hold = let_go(hold, 1.0, dt, k);
        }
        assert_eq!(hold, 0.0, "gone");
    }

    /// A carried barrel pointing steeply down (Kingman's pistol at his hip, 73 degrees under level) is turned on past the
    /// reach until it points no more than `steep` under level, at most `steep_turn`; never past `low`.
    #[test]
    fn a_steep_barrel_is_turned_up_in_front() {
        let s = SHIFT;
        let steep = |deg: f32| Vec3::new(0.0, -deg.to_radians().sin(), -deg.to_radians().cos());
        // (Kingman's carried idle, about: the wrist hanging 0.58 m under the shoulders)
        let at = Places {
            eye: Vec3::new(0.0, 1.9, -0.3), wrist: Vec3::new(0.25, 1.05, 0.0), shoulders: [Vec3::new(0.2, 1.6, 0.05), Vec3::new(-0.2, 1.6, 0.05)],
            barrel: steep(73.0), muzzle: Vec3::new(0.25, 0.9, -0.1),
        };
        let turn = stance_turn(&at, &s);
        let pitched = at.barrel_by(turn);
        assert!(turn > s.turn, "past `turn`: {turn}");
        assert!(pitched >= -s.steep - 0.011 && pitched < -s.low, "`steep` under level at most: {}", pitched.to_degrees());
        // (straight down: at most `steep_turn`)
        assert!((stance_turn(&Places { barrel: steep(89.0), ..at }, &s) - s.steep_turn).abs() < 1e-4, "at most `steep_turn`");
        // (a barrel within `steep` once turned to the reach is turned as before)
        let rifle = Places { barrel: steep(12.0), ..at };
        assert!(stance_turn(&rifle, &s) <= s.turn + 1e-4);
    }

    /// The places seen from the eyes in the view's frame (`Places::seen`): a body whose root is turned a quarter left of the
    /// view (a side run's) has its right side ahead of the eyes in it; and the gun hand's wrist out past `side` is brought
    /// in to it across the view (`Places::inward`), the right hand's from the right and the left's from the left, never out.
    #[test]
    fn the_move_is_sized_in_the_views_frame() {
        let s = SHIFT;
        let at = Places {
            eye: Vec3::new(0.0, 1.8, -0.2), wrist: Vec3::new(0.3, 1.3, 0.1), shoulders: [Vec3::new(0.2, 1.55, 0.0), Vec3::new(-0.2, 1.55, 0.0)],
            barrel: Vec3::X, muzzle: Vec3::new(1.0, 1.4, 0.1),
        };
        // (the view a quarter right of the root, its heading yaw -pi/2: the model's +x is ahead in it)
        let seen = at.seen(-std::f32::consts::FRAC_PI_2);
        assert!(seen.eye == Vec3::ZERO);
        assert!((seen.wrist - Vec3::new(0.3, -0.5, -0.3)).length() < 1e-5, "the wrist ahead and to the right: {}", seen.wrist);
        assert!((seen.barrel - Vec3::NEG_Z).length() < 1e-5, "the barrel along the view");
        assert!((seen.shoulders[0] - Vec3::new(0.2, -0.25, -0.2)).length() < 1e-5, "the right shoulder ahead: {}", seen.shoulders[0]);
        assert!((seen.muzzle - Vec3::new(0.3, -0.4, -1.0)).length() < 1e-5, "the muzzle ahead: {}", seen.muzzle);
        // (in across the view to `side`; the left hand's mirrored; carried, never out)
        assert!((seen.inward(0, &s, false, 0.0) + (0.3 - s.side)).abs() < 1e-5);
        assert_eq!(Places { wrist: Vec3::new(0.1, -0.5, -0.3), ..seen }.inward(0, &s, false, 0.0), 0.0, "within `side`: not moved");
        assert!((Places { wrist: Vec3::new(-0.4, -0.5, -0.3), ..seen }.inward(1, &s, false, 0.0) - (0.4 - s.side)).abs() < 1e-5);
        assert_eq!(Places { wrist: Vec3::new(0.4, -0.5, -0.3), ..seen }.inward(1, &s, false, 0.0), 0.0, "a left hand on the right isn't moved out");
        // (ready, a wrist at the eyes' plane or behind it is moved out to `side_min`, its own way; none from SIDE_FADE ahead)
        let under = Places { wrist: Vec3::new(0.05, -0.2, 0.1), ..seen };
        assert!((under.inward(0, &s, true, -0.1) - (s.side_min - 0.05)).abs() < 1e-5, "out to `side_min`");
        assert!((Places { wrist: Vec3::new(-0.05, -0.2, 0.1), ..seen }.inward(1, &s, true, 0.0) + (s.side_min - 0.05)).abs() < 1e-5, "the left out left");
        assert_eq!(under.inward(0, &s, true, SIDE_FADE), 0.0, "held ahead: as the clips hold it");
        let half = under.inward(0, &s, true, SIDE_FADE / 2.0);
        assert!((half - (s.side_min - 0.05) / 2.0).abs() < 1e-5, "halfway: {half}");
        // (the move's matrix in the model's space takes its shift in the view's frame: back along the view's heading)
        let frame = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        let m = Offset { turn: 0.0, by: Vec3::new(0.0, 0.0, 0.1) }.matrix(Vec3::ZERO, frame);
        assert!((m.transform_point3(Vec3::ZERO) - Vec3::new(-0.1, 0.0, 0.0)).length() < 1e-5, "back along the view: -x in the model");
        // (and its turn is about the view's across axis, which is the model's z here: the hands go up and ahead along +x)
        let turned = Offset { turn: 0.5, by: Vec3::ZERO }.matrix(Vec3::ZERO, frame).transform_point3(Vec3::new(0.0, -1.0, 0.0));
        assert!(turned.x > 0.4 && turned.z.abs() < 1e-5, "turned ahead in the view: {turned}");
    }

    /// The raised gun is turned about the eyes until its barrel points at the target (`aim_pitch`): from its muzzle, as the
    /// turn moves it, to within a hundredth of a degree; at most `AIM_PITCH`.
    #[test]
    fn the_raised_gun_aims_at_the_crosshairs_ray() {
        let eyes = Vec3::new(0.0, 1.8, -0.3);
        // (the crosshair's ray 6 degrees over the view's axis, and the muzzle under and right of the eyes)
        let ray = Vec3::new(0.0, 6f32.to_radians().sin(), -6f32.to_radians().cos());
        let target = eyes + ray * AIM_AT;
        let (muzzle, dir) = (eyes + Vec3::new(0.2, -0.15, -0.8), Vec3::new(0.0, -0.05, -1.0).normalize());
        let a = aim_pitch(eyes, Vec3::X, muzzle, dir, target);
        let q = Quat::from_axis_angle(Vec3::X, a);
        let (at, d) = (eyes + q * (muzzle - eyes), q * dir);
        let want = target - at;
        // (the barrel's pitch is the line's to the target, its yaw is its own)
        let pitch = |v: Vec3| v.y.atan2(-v.z);
        assert!((pitch(d) - pitch(want)).abs() < 1e-4, "at the target: {} against {}", pitch(d).to_degrees(), pitch(want).to_degrees());
        assert!(a > 6f32.to_radians(), "up past the ray's own 6 degrees from a barrel pointing down: {}", a.to_degrees());
        // (a target far over: at most AIM_PITCH)
        assert!((aim_pitch(eyes, Vec3::X, muzzle, dir, eyes + Vec3::new(0.0, 50.0, -1.0)) - AIM_PITCH).abs() < 1e-6);
    }

    /// The raised gun is turned about the eyes' column until its barrel points at the target across the view (`aim_yaw`,
    /// `aim_turn`), and then up to it: from a muzzle right of the eyes the barrel toes in to the crosshair's ray, within a
    /// hundredth of a degree; at most `AIM_YAW` across (the crouch's way down swings the clips' gun 41-45 degrees off).
    #[test]
    fn the_raised_gun_aims_across_at_the_crosshairs_ray() {
        let eyes = Vec3::new(0.0, 1.8, -0.3);
        let target = eyes + Vec3::NEG_Z * AIM_AT;
        // (the muzzle right of and under the eyes, the barrel 2 degrees left of the view's heading and pointing down a little)
        let (muzzle, dir) = (eyes + Vec3::new(0.25, -0.15, -0.8), Quat::from_rotation_y(2f32.to_radians()) * Vec3::new(0.0, -0.05, -1.0).normalize());
        let (yaw, pitch) = aim_turn(eyes, Vec3::X, muzzle, dir, target);
        let m = turned_at(eyes, Vec3::X, yaw, pitch);
        let (at, d) = (m.transform_point3(muzzle), m.transform_vector3(dir));
        let want = (target - at).normalize();
        let across = |v: Vec3| (-v.x).atan2(-v.z);
        assert!((across(d) - across(want)).abs() < 1e-4, "across: {} against {}", across(d).to_degrees(), across(want).to_degrees());
        assert!((d.y - want.y).abs() < 1e-3, "and up and down: {} against {}", d.y, want.y);
        assert!(across(d) > 0.0 && across(d) < 1f32.to_radians(), "toed in to the left, a little: {}", across(d).to_degrees());
        // (a gun swung far off across: at most AIM_YAW)
        let swung = Quat::from_rotation_y(-0.75) * Vec3::NEG_Z;
        assert!((aim_yaw(eyes, muzzle, swung, target, AIM_YAW) - AIM_YAW).abs() < 1e-6);
        // (and what it needs, unbounded: about the 0.75 rad it was swung by, and then on the target from where the turn
        // takes the muzzle)
        let need = aim_yaw(eyes, muzzle, swung, target, std::f32::consts::PI);
        let q = Quat::from_rotation_y(need);
        let (at, d) = (eyes + q * (muzzle - eyes), q * swung);
        assert!((need - 0.75).abs() < 2f32.to_radians(), "about the swing: {}", need.to_degrees());
        assert!((across(d) - across(target - at)).abs() < 1e-3, "on the target: {} against {}", across(d).to_degrees(), across(target - at).to_degrees());
    }

    /// The aim's turn of the spine is taken back off the drawn arms only as far as the view turns them itself (`aim_taken`):
    /// all of it where the barrel's need is within AIM_YAW of the view's own turn (the stance's poses), and the rest kept in
    /// the spine where it isn't (a jump's or a dodge's gun swung far off the view's heading: #484's third review), so the
    /// view's own aim is at its bound and the barrel on the crosshair; at the aim's weight. Never more than the spine turned,
    /// nor the other way, past what the view turns the arms itself (#484's fourth and fifth reviews).
    #[test]
    fn the_spine_keeps_what_the_view_cannot_turn() {
        // (a stance pose: the spine turned 0.3 rad, the view carries the arms 0.27: all of it taken back)
        assert_eq!(aim_taken(0.3, 0.3, 1.0, 0.27), 0.3);
        // (a jump: the clips' gun 0.4 rad off, the view turns by none of it: the spine keeps all but AIM_YAW)
        let taken = aim_taken(0.4, 0.4, 1.0, 0.0);
        assert!((taken - AIM_YAW).abs() < 1e-6, "{taken}");
        assert!(((0.4 - taken) + AIM_YAW - 0.4).abs() < 1e-6, "kept, and the view's own aim: the whole need");
        // (the other way, past the carry: the view's turn and its aim's bound left to the view)
        let taken = aim_taken(-2.5, -2.5, 1.0, -0.1);
        assert!((taken - (-0.1 - AIM_YAW)).abs() < 1e-6, "{taken}");
        // (half aimed: the spine turned half the need, and keeps half of what is past the bound)
        let taken = aim_taken(0.2, 0.4, 0.5, 0.0);
        assert!((taken - (0.2 - 0.5 * (0.4 - AIM_YAW))).abs() < 1e-6, "{taken}");
        // (never more than the spine turned, nor the other way, past what the view turns the arms itself: none with
        // neither turn made, none of a turn the other way with no view turn, the view's turn at most past the spine's)
        assert_eq!(aim_taken(0.0, 1.8, 1.0, 0.0), 0.0);
        assert_eq!(aim_taken(-0.007, -1.85, 1.0, 0.0), 0.0);
        let taken = aim_taken(0.05, -0.3, 1.0, 0.1);
        assert!((taken - 0.15).abs() < 1e-6, "{taken}");
        // (Flint rising from a kneel firing, #484's fifth round: her spine turned 0.1 degrees, the view carries her arms 9.6
        // and its own aim, at its bound, turns 5.2 back; the spine keeps the rest, its own 0.1 and 5.1 taken the other way)
        let (turned, view) = ((-0.1f32).to_radians(), 9.6f32.to_radians());
        let taken = aim_taken(turned, view - 2.0 * AIM_YAW, 1.0, view);
        assert!((taken - (turned + AIM_YAW)).abs() < 1e-6 && taken > 0.08, "{taken}");
    }

    /// The gun is asked up by the ready pose, a second gun or a special set in play, and the lift goes up kneeling too
    /// (`gun_asked`, `lift_goal`; getting up only for a shot or the aim); the crouch's hold is at the stance idle's raised
    /// place as far as the lift is up (`held_up`), and a shot waits until it is wholly there (`raise_left`): from the arms
    /// held as last drawn the whole in-time, halfway half of it, raised none (#484's review: knelt shots left from the gun
    /// held carried, and before it from the clips' gun swung across the body).
    #[test]
    fn a_knelt_shot_waits_for_the_raised_hold() {
        let mut p = Player::new(3);
        assert!(!gun_asked(&p, true), "carried");
        p.ready_pose = true;
        assert!(gun_asked(&p, false), "the ready pose");
        p.ready_pose = false;
        p.skill.special_motions = true;
        assert!(gun_asked(&p, true) && !gun_asked(&p, false), "a special set in play, with a set to play");
        p.skill.special_motions = false;
        assert_eq!(lift_goal(&p, false), 0.0, "standing, carried");
        for action in [Action::Crouching, Action::Crouched] {
            p.action = action;
            assert_eq!(lift_goal(&p, false), 1.0, "kneeling: {action:?}");
        }
        p.action = Action::Rising;
        assert_eq!(lift_goal(&p, false), 0.0, "getting up, the gun not asked");
        p.ready_pose = true;
        assert_eq!(lift_goal(&p, false), 1.0, "getting up with a shot");
        let time_in = 0.3;
        let mut r = Raise { keep: 1.0, ..Raise::default() };
        for (lift, wait) in [(0.0, Some(0.3)), (0.5, Some(0.15)), (1.0, None)] {
            r.lift = lift;
            let left = raise_left(&r, time_in);
            assert!(left.zip(wait).map_or(left == wait, |(a, b)| (a - b).abs() < 1e-6), "lift {lift}: {left:?}");
            assert_eq!(held_up(&r) == 1.0, left.is_none(), "the shot leaves once the hold is at the raised place: lift {lift}");
        }
    }

    /// A body of the Biped's bones for `raised_in`: the root, the torso 1.45 m up, the head over it with its `los` point
    /// 0.35 m over the torso and 0.1 m ahead, each clavicle 0.05 m out from the torso and each shoulder 0.15 m further, the
    /// forearm 0.28 m under the shoulder and the hand 0.28 m ahead of the elbow; its pose, the bones unturned.
    fn biped() -> (Character, Skeleton, Limbs, Vec<(Quat, Vec3)>) {
        let parent = vec![None, Some(0), Some(1), Some(1), Some(3), Some(4), Some(5), Some(1), Some(7), Some(8), Some(9)];
        let n = parent.len();
        let model = Character {
            bones: (0..n as u32).collect(), parent, bind_rows: vec![Mat3::IDENTITY; n], bind_pos: vec![Vec3::ZERO; n],
            parent_point: vec![Vec3::ZERO; n], child_point: vec![Vec3::ZERO; n], inverse_bind: vec![Mat4::IDENTITY; n], geosets: vec![],
            anims: vec![], face_anims: vec![], default_face: None, face: None, hardpoints: Default::default(), part_collision: vec![vec![]; n].into(),
            part_mass_centre: vec![None; n], part_spheres: vec![None; n], bounds: None,
        };
        let limbs = Limbs {
            arms: [reach::Bones { clavicle: 3, upper: 4, fore: 5, hand: 6 }, reach::Bones { clavicle: 7, upper: 8, fore: 9, hand: 10 }],
            torso: 1,
        };
        let sk = Skeleton { los: (2, Vec3::new(0.0, 0.15, -0.1)), limbs: Some(limbs) };
        let pose = [
            Vec3::ZERO, Vec3::new(0.0, 1.45, 0.0), Vec3::new(0.0, 0.2, 0.0),
            Vec3::new(0.05, 0.0, 0.0), Vec3::new(0.15, 0.0, 0.0), Vec3::new(0.0, -0.28, 0.0), Vec3::new(0.0, 0.0, -0.28),
            Vec3::new(-0.05, 0.0, 0.0), Vec3::new(-0.15, 0.0, 0.0), Vec3::new(0.0, -0.28, 0.0), Vec3::new(0.0, 0.0, -0.28),
        ].map(|t| (Quat::IDENTITY, t)).to_vec();
        (model, sk, limbs, pose)
    }

    /// The stance idle's raised place (`ready_place`'s `raised_in`) is seen along the idle's gun: a gun its clip holds 0.6 rad
    /// left of the body's heading points along the view's heading there (as the arms hold it, `Kept::gun_seen`), ahead of
    /// the eyes and under them, the right shoulder right of the left (the view is turned off the body by the gun's yaw, so
    /// not on either side of its middle); and an eased place goes from one idle's to the other's (`Kept::toward`), the gun
    /// where its arms have it.
    /// #484's review: Tex's knelt shots left from his rifle held as last drawn, carried 37 degrees left of the view's middle.
    #[test]
    fn the_raised_place_is_seen_along_its_gun() {
        let (model, sk, limbs, pose) = biped();
        let world = model.world(&pose);
        let mount = Mat4::from_rotation_y(0.6);
        let (muzzle, fire) = (Vec3::new(0.0, 0.0, -0.6), Vec3::NEG_Z);
        let g = world[6] * mount;
        let at = Places {
            eye: world[2].transform_point3(sk.los.1), wrist: place_of(&world[6]), shoulders: [place_of(&world[4]), place_of(&world[8])],
            barrel: g.transform_vector3(fire).normalize(), muzzle: g.transform_point3(muzzle),
        };
        let kept = raised_in(&model, pose.clone(), &sk, &limbs, &at, 0, Some((6, mount, muzzle, fire)), Some(&SHIFT));
        let (m, d) = kept.gun_seen(&model, &limbs).expect("the gun in hand");
        assert!((-d.x).atan2(-d.z).abs() < 1e-4, "along the view: {:.2} degrees off", (-d.x).atan2(-d.z).to_degrees());
        assert!(m.z < -0.3 && m.y < 0.0, "ahead of the eyes and under them: {m}");
        assert!(place_of(&kept.clavicles[0]).x > place_of(&kept.clavicles[1]).x + 0.05, "the right shoulder right of the left");
        assert_eq!(kept.joints.len(), 6, "the arms' joints from each hand to its upper arm");
        // (eased from another idle's place: halfway between, and `to`'s whole; the gun where the eased arms hold it)
        let other = Kept { clavicles: kept.clavicles.map(|c| Mat4::from_translation(Vec3::new(0.0, 0.1, 0.0)) * c), ..kept.clone() };
        let half = kept.toward(&other, 0.5);
        assert!((place_of(&half.clavicles[0]) - place_of(&kept.clavicles[0]) - Vec3::new(0.0, 0.05, 0.0)).length() < 1e-5);
        assert!((half.gun_seen(&model, &limbs).unwrap().0 - (m + Vec3::Y * 0.05)).length() < 1e-5);
        assert!((place_of(&kept.toward(&other, 1.0).clavicles[1]) - place_of(&other.clavicles[1])).length() < 1e-5);
        // (the arm's elbow bent: the gun goes with the hand)
        let bent = Quat::from_rotation_x(-0.4);
        let mut elbow = kept.clone();
        elbow.joints.iter_mut().filter(|j| j.0 == 5).for_each(|j| j.1 .0 = bent * j.1 .0);
        let (m2, d2) = elbow.gun_seen(&model, &limbs).unwrap();
        let joint = |b: usize| kept.joints.iter().find(|j| j.0 == b).unwrap().1;
        let (upper, fore) = (joint(4), joint(5));
        let fore = elbow.clavicles[0] * Mat4::from_rotation_translation(upper.0, upper.1) * Mat4::from_translation(fore.1);
        let pivot = place_of(&fore);
        let turn = Quat::from_mat4(&fore) * bent * Quat::from_mat4(&fore).inverse();
        assert!((m2 - (pivot + turn * (m - pivot))).length() < 1e-4, "turned about the elbow: {m2} against {m}");
        assert!((d2 - turn * d).length() < 1e-4);
    }

    /// BF_FIRST_PERSON_SHIFT's fields by their places: one left out, empty, not a number, not finite or negative is `SHIFT`'s,
    /// and the ones after it keep theirs; the angles in degrees.
    #[test]
    fn the_shift_hook_reads_each_field_by_its_place() {
        let s = shift_of("0.3,,x,-1,NaN,10,inf,0.2");
        assert_eq!(s.under, [0.3, SHIFT.under[1]]);
        assert_eq!((s.behind, s.ahead, s.reach), (SHIFT.behind, SHIFT.ahead, SHIFT.reach));
        assert!((s.turn - 10f32.to_radians()).abs() < 1e-6);
        assert_eq!(s.low, SHIFT.low);
        assert_eq!(s.side, 0.2);
        assert_eq!((s.steep, s.steep_turn), (SHIFT.steep, SHIFT.steep_turn));
        assert_eq!(shift_of(""), SHIFT);
        let s = shift_of("0.3,0.2,0.05,0.5,0.3,34,3,0.25,20,69,0.1,0.6");
        assert!((s.steep_turn - 69f32.to_radians()).abs() < 1e-6);
        assert_eq!((s.side_min, s.muzzle), (0.1, 0.6));
        // (a negative `ahead` is `SHIFT`'s: the move's clamp has its bounds in order)
        let at = Places {
            eye: Vec3::ZERO, wrist: Vec3::new(0.2, -0.5, 0.0), shoulders: [Vec3::new(0.2, -0.2, 0.3); 2], barrel: Vec3::NEG_Z, muzzle: Vec3::new(0.2, -0.4, -0.5),
        };
        let _ = offset_of(&at, 0, 0.0, 0, &shift_of("0.25,0.2,0.05,-0.5"));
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

    /// The meshes the cut changes are the ones `touches` finds (#497: each part of one casts its shadow by a whole copy):
    /// the neck's, and both of its meshes when it is split; a mesh with no vertex of the head's in a triangle (one of the
    /// head's that no triangle uses doesn't count) comes out of the cut as the same triangles, uncapped, and isn't one; a
    /// vertex at exactly half its weight on the head is the head's, as the cut takes it.
    #[test]
    fn the_meshes_the_cut_changes_are_touched() {
        let region = [false, true];
        // (a mesh's triangles by their places, each from its least corner, its winding kept, in order)
        let triangles = |a: &headless::Arrays| -> Vec<[[i32; 3]; 3]> {
            let key = |v: u32| a.positions[v as usize].map(|x| (x * 1e4).round() as i32);
            let mut all: Vec<[[i32; 3]; 3]> = a.indices.chunks_exact(3).map(|t| {
                let mut c = [key(t[0]), key(t[1]), key(t[2])];
                let least = (0..3).min_by_key(|&i| c[i]).unwrap_or(0);
                c.rotate_left(least);
                c
            }).collect();
            all.sort();
            all
        };
        for meshes in [neck(false), neck(true)] {
            let (out, _) = headless::cut(&meshes, &region);
            for (a, o) in meshes.iter().zip(&out) {
                assert!(headless::touches(a, &region));
                assert_ne!(triangles(a), triangles(o));
            }
        }
        // (two triangles of the body's bone, a corner 0.4 the head's, and a vertex wholly the head's in no triangle)
        let mut body = headless::Arrays::default();
        for (x, y, head) in [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (1.0, 1.0, 0.4), (5.0, 5.0, 1.0)] {
            body.push([x, y, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0], [0, 1, 0, 0], [1.0 - head, head, 0.0, 0.0]);
        }
        body.indices = vec![0, 1, 2, 2, 1, 3];
        assert!(!headless::touches(&body, &region));
        let (out, caps) = headless::cut(std::slice::from_ref(&body), &region);
        assert_eq!(caps, 0);
        assert_eq!(triangles(&out[0]), triangles(&body), "the same triangles");
        body.weights[3] = [0.5, 0.5, 0.0, 0.0];
        assert!(headless::touches(&body, &region), "half is the head's");
        let (out, _) = headless::cut(std::slice::from_ref(&body), &region);
        assert_ne!(triangles(&out[0]), triangles(&body));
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

    /// A body of no model and no guns, facing `yaw`: all that the view from a seat asks of one (`a_look_from_a_seat_stays_with_its_body`,
    /// `a_gunners_view_stays_on_its_aim_while_its_orders_are_blocked`).
    fn standing(character: usize, yaw: f32) -> Player {
        let model = Character { bones: vec![], parent: vec![], bind_rows: vec![], bind_pos: vec![], parent_point: vec![], child_point: vec![],
                                inverse_bind: vec![], geosets: vec![], anims: vec![], face_anims: vec![], default_face: None, face: None,
                                hardpoints: default(), part_collision: default(), part_mass_centre: vec![], part_spheres: vec![], bounds: None };
        let seated = vehicle_seated::Body::new(&model, &Game::empty(default()), None, None, None, None);
        let body = Loaded { index: 0, kind: 0, flesh: 0, root: Entity::PLACEHOLDER, joints: vec![], model, clips: default(), aim_chain: vec![], arm_chain: vec![],
                            arm_aim: None, mirror_arm: None, holsters: None, reach: None, feet: [0, 0], lift: 0.0, weapon_dropped: false, crouch_lift: default(),
                            foot_rest: [0.0; 2], foot_range: default(), footstep_type: 0, jump_sound: 0, ready_pc: (0.0, 0.0), ready_npc: (0.0, 0.0),
                            weapons: vec![], switch_clips: [None, None], reload_clips: [None, None], use_clips: [None, None], face_clips: [None, None],
                            throw_clips: [None, None], place_clips: [None, None], alert_clips: [None, None], throw_hand: None, skill_clips: default(),
                            pose_clips: [None, None], eat_clips: [None, None, None], special_clips: default(), blade_clips: default(), motions: default(), seated };
        Player { loaded: Some(body), yaw, cam_yaw: yaw, ..Player::new(character) }
    }

    /// A hummer of the levels' size with its front at `heading` (radians), for the view from its seats.
    fn hummer(heading: f32) -> vehicles::Vehicle {
        let hull = vehicles::Hull { lo: Vec3::new(-1.72, 0.01, -2.88), hi: Vec3::new(1.73, 2.27, 2.97) };
        vehicles::Vehicle { name: 0, object: u32::MAX as usize, arch: vehicles::HUMMER, rest: Mat4::from_rotation_translation(Quat::from_rotation_y(heading), Vec3::new(20.0, 16.9, -23.0)),
                            hull, drawn: hull, solid: [].into(), door_z: -0.42, rig: None, wreck: None }
    }

    /// **One who shoots from its seat keeps the view of its aim while its orders are blocked** (#1002: a squad deathmatch's round-end banner,
    /// the score board), as on foot: from the front passenger's seat and from both in the bed its eyes stay where they were, it looks as far
    /// round and as far up as it aimed, and that turns with the hummer, as before; its controls don't reach it (play_vehicle_gunners.rs
    /// `gunner`), but the picture stays its own (`own_view`). In the third person that is the ride's chase view then (`chase_view`), as #679
    /// had it. Blocked here by a script's hold, which is the body's own (`Player::held`): the cutscene bit, which the banner sets, and the
    /// score board are the process's. Uses a character number (26) no other test does, as the riders are the process's.
    #[test]
    fn a_gunners_view_stays_on_its_aim_while_its_orders_are_blocked() {
        use vehicle_gunners::{chase_view, gunner, own_view};
        use vehicle_riders::Seat;
        use vehicles::{Craft, Session};
        const HEADING: f32 = 0.5;
        const TURN: f32 = 0.3;
        // (the aim from the hummer's front: 69 degrees round to the right, 11 up)
        const AIM: Vec2 = Vec2::new(-1.2, 0.2);
        for seat in [Seat::Front, Seat::BackLeft, Seat::BackRight] {
            let mut p = Player { controlled: true, seated: Some(vehicle_seated::drawn_at(seat, Mat4::IDENTITY)), cam_pitch: AIM.y, ..standing(26, HEADING + AIM.x) };
            let mut fp = FirstPerson::from_world(&mut World::new());
            vehicle_riders::with_rider(p.who(), seat, || {
                // (a frame of the view with the hummer's front at `heading`: where the eyes are from the hummer's middle, in its own frame, and
                // which way it looks from its front)
                let mut frame = |on: bool, held: bool, heading: f32| {
                    (fp.on, p.held) = (on, held);
                    let ride = Session::of(hummer(heading), Craft::Hummer, Who::Squad(25));
                    let eye = fp.begin_seat(&mut p, Some(&ride), false).map(|e| ride.vehicle.rest.inverse().transform_point3(e.at));
                    let look = fp.sat.map(|(_, look)| look - Vec2::X * heading);
                    (eye.zip(look), gunner(&p), own_view(&p), chase_view(&p))
                };
                let Some((at, look)) = frame(true, false, HEADING).0 else { panic!("{seat:?}: no view") };
                assert!(look.abs_diff_eq(AIM, 1e-5), "{seat:?}: looks {look}, not {AIM}");
                for heading in [HEADING, HEADING, HEADING + TURN] {
                    let (seen, orders, own, chase) = frame(true, true, heading);
                    let Some((eye, look)) = seen else { panic!("{seat:?}: no view with its orders blocked") };
                    assert!(eye.abs_diff_eq(at, 1e-4) && look.abs_diff_eq(AIM, 1e-5), "{seat:?}, blocked: from {eye} looking {look}, not {at} and {AIM}");
                    assert!(!orders && own && !chase, "{seat:?}, blocked: its orders {orders}, its own view {own}, the chase's {chase}");
                }
                let (seen, orders, own, chase) = frame(false, true, HEADING);
                assert!(seen.is_none() && !orders && !own && chase, "{seat:?}, blocked in the third person: its own view {own}, the chase's {chase}");
            });
            // (and nothing of it is left on foot)
            p.fp_seat = true;
            fp.step_out(&mut p, None, false);
            assert!(!p.fp_seat);
        }
    }

    /// Out of a vehicle's seat a body looks on the way it looked from there, once (#1002, `begin_seat`, `step_out`): got out, in a wreck, or
    /// thrown out of an overturned hummer, whose ride has no end yet in that frame. No other body does, but faces as it was put down: a new
    /// one of the same character's, whose ride is gone, with the map or with squad deathmatch's round, or ends because the body is another
    /// (the round on a map with choppers and no hummer), or a mate; nor one in the third person. Uses character numbers (24, 25) no other
    /// test does, as the riders are the process's.
    #[test]
    fn a_look_from_a_seat_stays_with_its_body() {
        use vehicles::{Craft, End, Session};
        const HEADING: f32 = 0.5;
        const START: f32 = 2.0;
        // (one frame looking ahead from the front passenger's seat, one after half a second of the stick to the right; and in the next `who` is
        // on foot, at a start point, the ride as it is by then, `ride`: which way that one looks and faces)
        let on_foot = |on: bool, who: usize, ride: Option<Option<End>>| {
            let mut fp = FirstPerson::from_world(&mut World::new());
            fp.on = on;
            let (mut p, mut s) = (standing(24, 0.0), Session::of(hummer(HEADING), Craft::Hummer, Who::Squad(25)));
            vehicle_riders::with_rider(p.who(), vehicle_riders::Seat::Front, || {
                assert_eq!(fp.begin_seat(&mut p, Some(&s), false).is_some(), on);
                s.chase.eyes.swing(vehicle_riders::Seat::Front, Vec2::X, Vec2::ZERO, true, 0.5, 0.0, 1.0);
                assert_eq!(fp.begin_seat(&mut p, Some(&s), false).is_some(), on);
            });
            assert_eq!(fp.in_seat().map(|(_, heading)| heading), on.then_some(HEADING));
            let mut next = standing(who, START);
            s.end = ride.flatten();
            fp.step_out(&mut next, ride.map(|_| &s), false);
            let looks = (next.cam_yaw, next.yaw);
            // (and no longer in the frame after that)
            let mut later = standing(24, START);
            fp.step_out(&mut later, Some(&s), false);
            assert_eq!((later.cam_yaw, later.yaw), (START, START));
            looks
        };
        for end in [Some(End::Button), Some(End::Wrecked), Some(End::Gone), None] {
            let (view, body) = on_foot(true, 24, Some(end));
            let seen = HEADING - vehicle_camera::STICK_TURN * 0.5;
            assert!((view - seen).abs() < 1e-5 && (body - seen).abs() < 1e-5, "{end:?}: looks {view} and faces {body}, not {seen}");
        }
        for (why, on, who, ride) in [("the ride is gone", true, 24, None), ("the body is another", true, 24, Some(Some(End::Body))),
                                     ("a mate", true, 25, Some(Some(End::Button))), ("the third person", false, 24, Some(Some(End::Button)))] {
            assert_eq!(on_foot(on, who, ride), (START, START), "{why}");
        }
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
