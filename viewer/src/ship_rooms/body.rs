//! A character's body as bf_play moves it, which a ship's rooms are built round and checked with (#983, `super`): the same for
//! every character whatever his size, standing or crouching. The numbers are those of bf_play's play.rs, which the library can't
//! reach, so they stand here a second time: a test of play_troop_ship.rs's (`the_rooms_are_built_for_this_body`) fails when the two
//! are no longer the same.

/// How far it reaches round its middle (m): play.rs BODY_RADIUS.
pub const RADIUS: f32 = 0.4;
/// How high it is over its feet (m): play.rs BODY_HEIGHT.
pub const HEIGHT: f32 = 1.9;
/// How far up it steps without a jump (m), which is also how far over its feet the walls begin that hold it: play.rs STEP_UP.
pub const STEP_UP: f32 = 0.5;
/// How far under a ceiling its top stays in a jump (m): play.rs HEAD_ROOM (`under_rock`).
pub const HEAD_ROOM: f32 = 0.1;
/// How far a floor can be from its middle and still hold it up (m): play.rs LEDGE_GRACE of its radius.
pub const LEDGE: f32 = 0.32;
/// How far under its feet such a floor can be (m): play.rs GRACE_DROP.
pub const LEDGE_DROP: f32 = 0.1;
/// How fast it leaves the ground in a jump (m/s): play.rs JUMP_TAKE_OFF.
pub const TAKE_OFF: f32 = 6.7;
/// What pulls it down in the air (m/s2): play.rs GRAVITY.
pub const GRAVITY: f32 = 18.0;
