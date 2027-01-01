//! The game's ragdoll, for every character (#259): the bodies, joints, masses, damping, physics
//! step and pushes of the game's ragdoll as #280's study read them from default.xbe
//! (todo/280-ragdoll/answer.md, spec.md S1-S9; viewer/docs/code-map/README.md), on a small
//! rigid-body solver of the demo's own. It replaces the verlet point masses play.rs had (#94), and
//! #129's enemy-only branch of it.
//!
//!  - **Bodies** (FUN_00127290, FUN_00114010, FUN_00114d00, FUN_00114b80): one for each of the
//!    character's hit parts (its type's `<collision>` bones, `damage::hit_bones`: eleven on every
//!    biped), shaped by the part's collision surface (`Character::part_collision`) and turning
//!    about its mass centre (`Character::part_mass_centre`, where Ipion puts a body's core); a
//!    0.05 m ball for each ancestor of a hit part (pelvis, spines, neck, clavicles) and for the
//!    character's own node (the model's root, the root body char+0x500), which weighs and turns
//!    but meets nothing (FUN_00127290 turns its collision off and, unlike a hit part's, never back
//!    on: 0x1276a8-0x1276da). Masses: 9 kg for the root and for a body whose bone hangs from it
//!    (Bip01), 4.5 kg for the rest, 90 kg a biped; inertia isotropic, 0.5 and 0.25 x the mass
//!    (4.5 and 1.125 kg m^2).
//!  - **Joints** (FUN_00113120): one per body with its parent's, at the child bone's origin, hard,
//!    with the game's ranges by the child bone's name (`joint_limits`: knees and elbows one-way
//!    hinges, the hips, spine, head and shoulders within three ranges), about the parent bone's
//!    axes and the pose at death (the parent's body is the constraint's reference, its own frame
//!    the constraint's: FUN_002b9370, `Joint`); a bone not in its table (Bip01, the pelvis, the
//!    spine's base, the neck, the clavicles) is held rigid to its parent as it was at death, so
//!    the hips, the chest and the shoulders move as pieces. The solver takes each such rigid
//!    piece as one body (`Body`), its parts' masses summed.
//!  - **Bones without a body** (below the lowest hit part: feet, toes, hands, fingers, a Shrike's
//!    HorseLink; and every bone of the face, the hair and the props) are carried rigidly in their
//!    pose at death under their parent: the game disconnects the whole skeleton from the
//!    animation (node flag 0x20, FUN_00127160) and simulates the bodies alone. Bones keep their
//!    lengths: a bone with a body takes its body's turn and its place from its parent's frame.
//!  - **The start** (FUN_00127290): every body exactly on its bone at death (the hit parts are
//!    beamed to their bones, FUN_00169140), each given an impulse of 9 x the character's velocity
//!    at its centre (the 9 kg bodies start at that velocity, the 4.5 kg ones at twice it), which
//!    the build gives only to a character that moves. One that stood still is simulated from the
//!    build all the same (FUN_00114b80 puts each ball into the simulation at once,
//!    FUN_002b3c60): it starts to fall in the first frame. #259's version held such a body 0.2 s
//!    (a fit to the takes' frozen Shrikes, which hold their pose 0.35-0.45 s, a guess of #307's
//!    being their hit log's breakpoints stopping the machine); #366's take04, a Gas kill (no
//!    shove, the body left to itself), shows the bodies falling from the first sampled frame
//!    (mean 0.34 m/s a frame after the build, 0.47, 0.75, 0.97 ... as gravity gives), so the
//!    hold is gone. A death by a hit throws the body (below); one with the shove gate shut (a
//!    fall, a liquid, a Gas) just falls.
//!  - **The step** (Ipion): 66 steps a second whatever the frame rate, gravity 9.81, damping
//!    `v *= 1 - k dt` (0.95 a second linear, 0.5 angular, +0.1 once calm), contact with the level's
//!    faces (`Arena::faces_near`) with friction 4 and restitution 0.04: a body that lands stays.
//!    Bodies of one ragdoll don't meet each other, nor the living's capsules (spec S2.5). Every
//!    15-19 steps Ipion's movement check (FUN_002bb980, FUN_002be350) finds each body moving,
//!    calm or still by how far it went since its references, and freezes the ragdoll once all
//!    are still (`movement_check`, `CHECK_EVERY`). The leaves of a placed door that shut on it
//!    don't hold it (`Ragdoll::through`, #725, Reloaded's own).
//!  - **Pushes**: the world's queue of shoves for a ragdoll (FUN_000e00b0 `request`, which merges
//!    what is asked, walked a game frame at a time by FUN_000d9a20, `Ragdoll::walk`, each applied
//!    by FUN_00127c60, `Ragdoll::shove`): the CBT_DEAD handler's two requests for a death by a
//!    hit (FUN_00115f90: `death_shoves`, #307), a blast's on a corpse (the damage handler's,
//!    0x125853: `blast_corpse`) and the Vengar's charge (play_vengar.rs); a blast's own push on a
//!    corpse's root body (FUN_00224a90: `Ragdoll::blast`); a shot into a body on the ground, the
//!    demo's placeholder (`Ragdoll::shot`, spec S6.5). The Energy grenade's bolt on a corpse is a
//!    blast's own request (`grenade::blast_on_corpse`, #366); nothing living is pushed (#471).
//!
//! The solver (the demo's, not the game's: Ipion solves a ragdoll's joints together as one linear
//! system each step, FUN_002db0a0 / FUN_002db5a0): extended position-based dynamics (Müller et
//! al., "Detailed Rigid Body Simulation with Extended Position Based Dynamics", 2020), SUBSTEPS
//! substeps a step, each moving the bodies, holding the joints' ranges (the smallest turn back to
//! the stops, `solve_joint`) and points and the contacts by moving the bodies, then taking the
//! velocities from the moves and applying restitution and sliding friction. The game's isotropic
//! inertia makes every angular correction a plain turn (a rigid piece's is its parts' summed,
//! `Body::inv_inertia`). A crate was weighed
//! (rapier, avian): either would need the level's triangles mirrored into its own world and kept
//! in step with the doors and breakables the arena already tracks, for a dozen bodies a
//! character.
//!
//! Test hooks: `BF_RAGDOLL_LOG=1` prints a ragdoll's bodies (their parts, mass, inertia, contact
//! points, how high the lowest point is over the floor), joints (ranges, which way a bend takes
//! the limb) and start, then a line a frame for its first 3 s and every half second after (the
//! root body's place and speed, the fastest body and spin, how high the trunk is over the floor,
//! the worst joint gap, the contacts, how many bodies are calm and still, asleep), and each shove
//! and blast; `BF_RAGDOLL_DRAW=1` draws every ragdoll's bodies (their surfaces, the balls) and
//! joints.

use super::*;
use bf_viewer::arena::{convex_meet, Face};

/// The physics step (s): Ipion's delta_PSI_time, 1/66 s (0x3c783e10 at env+0xb4, set by its
/// environment constructor FUN_002b4780; no game code writes it). The world steps Ipion to the
/// game's time each update (FUN_00169e20 -> FUN_002b5440), so a body falls at 66 steps a second
/// whatever the frame rate.
const STEP: f32 = 1.0 / 66.0;
/// The most steps one frame runs (a frame after a load or a stall doesn't run seconds of
/// physics at once): the demo's.
const MAX_STEPS: u32 = 8;
/// Substeps of the solver per step: the demo's (Ipion's direct solve has none). 16 hold a 90 kg
/// body's joints to under a millimetre (BF_RAGDOLL_LOG's joint gap).
const SUBSTEPS: u32 = 16;
/// Gravity (m/s^2, down): the Ipion world's (0, -9.81, 0) (FUN_0016a250 at 0x16a4a7, over Ipion's
/// default), not the characters' own 18 (their capsule mover's, FUN_0012cd10, left at death).
const GRAVITY: f32 = 9.81;
/// The root's mass (kg), and every other body's (FUN_00127290: 0x40cbe8, 9.0; 4.5 for the rest).
/// The root is the character node's body (char+0x500) and any body whose bone hangs from that
/// node (Bip01): about 90 kg a biped.
const ROOT_MASS: f32 = 9.0;
const LIMB_MASS: f32 = 4.5;
/// Inertia per kg (m^2), isotropic: the root's 0.5 (0x40cbe4) and the others' 0.25
/// (FUN_00127290 sets the core's three inertia components to these, then scales them by the
/// mass it gives it: 4.5 and 1.125 kg m^2). So no body spins easily: a push at a point mostly
/// moves it.
const ROOT_INERTIA: f32 = 0.5;
const LIMB_INERTIA: f32 = 0.25;
/// Damping a second (FUN_00127290 into the cores: linear core+0x44 = 0.95, 0x40cbe0; angular
/// core+0x24..+0x2c = 0.5, 0x40cbdc), taken each step as `v *= 1 - k dt` (Ipion's FUN_002baa70;
/// `exp(-k dt)` from k dt 0.25 on, which a step never reaches): e^-0.95t and e^-0.5t.
const LINEAR_DAMPING: f32 = 0.95;
const ANGULAR_DAMPING: f32 = 0.5;
/// Once a body is calm (its core's movement state, core+0x64, above 1: `Ragdoll::movement_check`)
/// both dampings take this much more (FUN_002ba9b0: 1.05 and 0.6).
const CALM_DAMPING: f32 = 0.1;
/// Ipion's movement check: every this many steps a ragdoll's bodies are looked at (a simulation
/// unit's step, FUN_002be4c0, counts env+0x128 down and, at 0, resets it to 15 + 5 x a random
/// 0..1 and runs FUN_002be350: every 15-19 steps; the demo takes 17, a check every ~0.26 s) ...
const CHECK_EVERY: u32 = 17;
/// ... and each body is given a movement state (FUN_002bb980, a core's): calm when, since its
/// short reference, it has gone at most CALM_MOVE m (0.0001 m^2) and its far end at most ~7 mm
/// ((1 - (q . q0)^2) x 2 x r^2 at most CALM_ARC, r its radius, core+4), and still once calm for
/// more than CALM_TIME s (env+0x90, 0.3, FUN_002b4780's default); otherwise moving, its short
/// reference moved to where it is now ...
const CALM_MOVE: f32 = 0.01;
const CALM_ARC: f32 = 2.5e-5;
const CALM_TIME: f32 = 0.3;
/// ... and a moving body that hasn't gone more than LONG_MOVE m (0.01 m^2) nor its far end more
/// than ~0.28 m (LONG_ARC, 0.04) from its long reference in LONG_TIME s counts as still too. When
/// every body is still at a check, the ragdoll is frozen (FUN_002be350 -> FUN_002bb0e0: its
/// cores' speeds zeroed, out of the simulation) until a push revives it.
const LONG_MOVE: f32 = 0.1;
const LONG_ARC: f32 = 0.04;
const LONG_TIME: f32 = 4.0;
/// The start: each body takes an impulse of this x the character's velocity at its centre (its
/// core's position, core+0x12c: FUN_00127290, 0x40cbe8's 9 again, through FUN_002b3bc0), so the
/// 9 kg bodies start at the velocity and the 4.5 kg ones at twice it. Only when the velocity's
/// square is above 0 (FUN_00127290's test before the push): a character that stood still gets
/// none.
const START_IMPULSE: f32 = 9.0;
/// Under this speed (m/s) a character stood still as it died (the demo's: the walk cycle's root
/// leaves a standing body a few mm/s), so its ragdoll gets no start push.
const AT_REST: f32 = 0.05;
/// An ancestor's body: a ball this big (m) (FUN_00114b80 -> FUN_002cce90, Ipion's ball).
const BALL_RADIUS: f32 = 0.05;
/// Contact with the level: friction, the product of the two materials' (Ipion's manager,
/// 0x2bc0b0): a ragdoll body is of world-material 0 (friction 2: world-materials.xml
/// `<physical>` h_09b8b74d, FUN_001a3320; the body template's material, FUN_00114d00), the ground
/// 2 (3 on some: 6). The demo takes 4 everywhere: either way a body that touches stays put.
const FRICTION: f32 = 4.0;
/// ... and restitution, the product of the elasticities (0x2bc0e0): 0.2 x 0.2 (h_e74d9431 on
/// every material). Below a bounce of 2 g dt it's none (the solver's rule).
const RESTITUTION: f32 = 0.04;
/// How far round a body (m) the level's faces are gathered for its contacts each step, past
/// what it moves in the step: the demo's.
const CONTACT_MARGIN: f32 = 0.05;
/// How deep under a face (m) a point of a body may be and still be pushed out of it (deeper, it
/// went through: a thin wall's other side): the demo's.
const CONTACT_DEPTH: f32 = 0.3;
/// How far past a face's edge (m) a point over it still counts as over it (the seams between a
/// floor's triangles): the demo's.
const EDGE_SLACK: f32 = 0.02;
/// A point already under a face as a step starts is taken out of it at most this fast (m/s):
/// the demo's (Ipion recovers a penetration gradually; a Shrike's calf whose surface starts 3 cm
/// in the ground otherwise left it at several m/s, throwing the body up).
const RECOVERY_SPEED: f32 = 0.5;
/// The turn (rad) a joint's stop correction measures its angles' rates of change with, and the
/// most it turns a joint back in one substep: one far past its stops comes back over a few
/// substeps (a radian taken back in one 1/1056 s substep would leave the limb turning at
/// ~1000 rad/s). Both the demo's.
const RATE_STEP: f32 = 1e-3;
const MAX_STOP_TURN: f32 = 0.05;
/// A hit part's contact points: its surface's corners, at most this many (the ones furthest out
/// along 26 ways round it, when it has more): the demo's.
const MAX_POINTS: usize = 26;
/// FUN_00127c60's shove: every body but the one struck takes min(SHOVE_ALL x magnitude x factor,
/// SHOVE_ALL_CAP) N s along the shove (0x3c05f4, 0x3c05e8; only with a factor of 1 or more); the
/// one struck min(SHOVE_HIT x magnitude x factor, SHOVE_HIT_CAP) more at the point (0x3c05f0,
/// 0x3c05ec). #307's live read (take01-10) matched the sums of the bodies' momentum jumps to
/// these within the load below.
const SHOVE_ALL: f32 = 0.5;
const SHOVE_ALL_CAP: f32 = 75.0;
const SHOVE_HIT: f32 = 8.0;
const SHOVE_HIT_CAP: f32 = 300.0;
/// ... none while the root core's speed SQUARED is over this (m^2/s^2): the function opens with
/// `FUN_0010ff10(core + 0xac) <= 100.0`, and FUN_0010ff10 returns x^2 + y^2 + z^2, so a root
/// faster than 10 m/s (a hard throw) refuses the next request. (#280 read it as a speed of 100
/// m/s.) The world's walk drops a refused entry (FUN_000d9a20 0xd9bca-0xd9be3: the test of the
/// result jumps to the same removal as a shove that landed), so the up-kick behind a hard throw
/// is lost, not retried; take08's weak throw (root 7.6 m/s) takes its up-kick at once.
const SHOVE_TOP_SPEED_SQ: f32 = 100.0;
/// ... times L = (1 - w) x 0.4 + 0.6, w the world's load (world+0xc58, FUN_000d9090: a count of
/// the world's live objects and explosions, #151, which the demo doesn't keep). The seven takes'
/// momentum jumps give L = 0.86 to 0.97 (take01 0.86, take02 0.87, take09 0.89, take10 0.89,
/// take06 0.91, take07 0.92, take08 0.97): a fit of 0.9, w 0.25, to them.
const SHOVE_LOAD: f32 = 0.9;
/// ... and a shove of damage type 10 (DTYPE_EXPLOSION) has a factor of at least 3.
const EXPLOSION_TYPE: i64 = 10;
const EXPLOSION_FACTOR: f32 = 3.0;
/// The CBT_DEAD handler's up-kick (FUN_00115f90 -> FUN_000e00b0 at 0x116124): magnitude 1, type 0,
/// factor 36 (0x39dfa0), straight up (DAT_004a8cd0) on no body, so min(0.5 x 1 x 36, 75) = 18 N s
/// a body, about 3.2 m/s up for the whole of it (take08: +3.2 m/s mean in the frame after it).
/// Not in the air (movement mode 2 or 3) nor in the knock-down clip (motion type 25: the demo's
/// enemies in theirs aren't tested; the demo tests the air only).
const UP_KICK: f32 = 36.0;
/// The world update (FUN_000d9a20) that first walks a ragdoll's queue, counted from the one that
/// built it: the built bodies first show at the second sample of the takes' per-frame reads and
/// the first kick two samples later (take01, 02, 06, 07, 09, 10; take08's a sample later), the
/// up-kick the update after it.
const FIRST_WALK: u32 = 2;
/// A blast's push on a corpse's root body (FUN_00224a90): 1.5 (0x3bc6f0) x (1.2 - d / r)^2 x the
/// blast's damage N s, away from the blast, d the body's distance from it and r its radius, when
/// the weapon's push is 1 or more.
const BLAST_PUSH: f32 = 1.5;
const BLAST_REACH: f32 = 1.2;
/// A shot into a body on the ground (spec S6.5, the demo's placeholder: the code pushes corpses
/// through no path found; #129 take14 shows a small shift as a lying Heavy is killed): the part
/// struck is brought up to this speed (m/s) along the shot where it's struck, not past it (a
/// burst jolts a body, it doesn't drive it), and a shot that passes this close past its end
/// (m) still meets it.
const SHOT_SHOVE: f32 = 3.0;
const SHOT_REACH: f32 = 0.2;
/// The thud: the body's landing sound plays once, when its root comes this near (m) to the floor
/// under it (the demo's, as before).
const THUD_HEIGHT: f32 = 0.25;
/// Spine2's name hash: the chest, which with the root makes the trunk BF_RAGDOLL_LOG measures.
const SPINE2: u32 = 0x072A_54B5;

/// FUN_00113120's joint ranges (radians, about the joint's x, y and z: (least, most) each), by
/// the child bone's name hash; None for a bone not in its table, whose joint is rigid: its three
/// rotation axes get type 1 (0x1131e4), and type 1 is Ipion's fixed axis (the constraint
/// template's constructor FUN_002b8f20 sets the three translation axes, +0xd0..+0xd8, to 1 and the
/// rotation axes, +0xdc..+0xe4, to 0: a ball socket, so 1 holds, 0 is free; 2, limited, takes
/// the ranges at +0xf4 / +0x10c). #280's study read type 1 as free. The hashes are the ones in
/// its switch (0x113120-0x1137d5; the Biped names found by hashing, todo/129-shrikes answers Q6);
/// the eight unnamed cases (seven pairs, one bone) are other skeletons'. Zero is the pose at
/// death: the constraint's frames are made from the two bodies as they are (FUN_002b9370 takes
/// the point and the reference body's frame at the build), and every range holds 0, so no joint
/// starts past one. Which way an axis points isn't traced (the frame comes from the parent node): the
/// demo reads them in the child bone's own frame, x along the bone (the twist), y the main bend,
/// z the side bend (BF_RAGDOLL_LOG prints which way -y takes each limb).
fn joint_limits(bone: u32) -> Option<[(f32, f32); 3]> {
    let d = |a: f32, b: f32| (a.to_radians(), b.to_radians());
    let r = |x: (f32, f32), y: (f32, f32), z: (f32, f32)| Some([d(x.0, x.1), d(y.0, y.1), d(z.0, z.1)]);
    match bone {
        // Bip01 L / R Thigh: the hip
        0x1D1B_6AC1 | 0xF8AE_E8F8 => r((-45.0, 45.0), (-60.0, 110.0), (-20.0, 20.0)),
        // Bip01 L / R Calf: the knee, a hinge
        0x044F_3505 | 0x0E87_8ECD => r((0.0, 0.0), (-90.0, 0.0), (0.0, 0.0)),
        // Bip01 L / R HorseLink: a digitigrade leg's hock
        0xF5EC_631B | 0xF32E_5B7A => r((0.0, 0.0), (-30.0, 30.0), (-100.0, 25.0)),
        // Bip01 L / R Foot: the ankle
        0x1765_B430 | 0x1DAD_0FF8 => r((-40.0, 40.0), (-20.0, 40.0), (-10.0, 10.0)),
        // Bip01 Spine1, Spine2, Spine3
        0x1C23_050F | 0x072A_54B5 | 0x0E2D_6423 => r((-45.0, 45.0), (-45.0, 45.0), (-25.0, 25.0)),
        // Bip01 Neck1
        0x1D3F_CE6A => r((0.0, 0.0), (-15.0, 50.0), (-45.0, 45.0)),
        // Bip01 Head
        0xF6E2_E9F1 => r((-45.0, 45.0), (-45.0, 45.0), (-45.0, 45.0)),
        // Bip01 L / R UpperArm: the shoulder
        0xEAD6_D58E | 0xF1DE_18BE => r((-55.0, 55.0), (-40.0, 100.0), (-45.0, 80.0)),
        // Bip01 L / R Forearm: the elbow, a hinge
        0x1A3B_B0B0 | 0x1BA7_3AB3 => r((0.0, 0.0), (-100.0, 0.0), (0.0, 0.0)),
        // Bip01 L / R Hand: the wrist
        0x0578_41D8 | 0x0FB0_FA10 => r((-90.0, 90.0), (-70.0, 70.0), (-35.0, 35.0)),
        // the unnamed cases (other skeletons' bones)
        0x1FDA_09F8 | 0x04D2_C4C8 => r((-30.0, 30.0), (-60.0, 50.0), (-25.0, 40.0)),
        0x0240_627E | 0xE7F5_E047 => r((-30.0, 30.0), (-75.0, 65.0), (-30.0, 30.0)),
        0x108B_1FAD | 0x1117_95AE => r((0.0, 0.0), (-125.0, 0.0), (0.0, 0.0)),
        0xF06D_7F52 | 0xFAA5_C49A => r((0.0, 0.0), (-50.0, 40.0), (0.0, 0.0)),
        0xE8B8_3172 | 0xE270_8ABA => r((0.0, 0.0), (0.0, 90.0), (0.0, 0.0)),
        0xE347_FE67 | 0xE98F_45AF => r((0.0, 0.0), (-45.0, 55.0), (0.0, 0.0)),
        0xEB53_E377 => r((-90.0, 90.0), (-50.0, 15.0), (-45.0, 45.0)),
        0xFB2B_CE6D | 0xE022_9FD7 => r((-45.0, 45.0), (-65.0, 15.0), (-25.0, 25.0)),
        _ => None,
    }
}

/// The bones a character's ragdoll gives bodies to (FUN_00127290: its hit parts, char+0x4d8, from
/// its type's `<collision>` list; their ancestors get balls): `damage::hit_bones`' bones, the
/// squad's as an enemy's (#259: one rule for every character).
pub fn parts(game: &Game, u: &Player) -> Vec<u32> {
    damage::hit_bones(game, u).iter().map(|b| b.bone).collect()
}

/// The body a shove's point is on (FUN_000e00b0's ECX): none, the root body (char+0x500: what
/// a blast meets of a corpse, FUN_00224a90 at 0x224e41), or the hit part of a bone (its name hash).
///
/// `None` is a request with no body, and it stays so: a damage record whose builder names none
/// (a scenery area's, FUN_0021ade0; a damage plate's, FUN_001f8510; a bare deal's, FUN_00223160)
/// reaches the CBT_DEAD handler with body 0, because FUN_00115d50's store of the root
/// (char+0x500, 0x115e53-0x115e60) writes a 0 there: the root body isn't made until the ragdoll
/// is built, a frame after the death (#366: the death frames' reads show `root 0`, and take03 of
/// #307's trainer kill came out as one request merged with the up-kick, body 0). Such a request
/// merges with the up-kick (FUN_000e00b0: 0 == 0), and FUN_00127c60 gives a body-less request the
/// all-body share alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    None,
    Root,
    Bone(u32),
}

impl From<Option<u32>> for Target {
    /// A weapon hit's struck bone (`damage::Hit::bone`) as the body hit. The game's weapon
    /// records always name the body their ball or ray met (FUN_00224a90's gathering, a shot's
    /// contact, FUN_00115000), so a hit the demo found no part for (a body with no hit-part list)
    /// stands in with the root: the demo's, so that it throws as a part kill does. A record that
    /// really has no body is built as `Target::None` (`death_shoves`' callers for the scenery
    /// areas and the plates).
    fn from(bone: Option<u32>) -> Self {
        bone.map_or(Target::Root, Target::Bone)
    }
}

/// DTYPE_BIOREACTIVE, the damage type of the radiation barrels' clouds (the area's `Type` 3) and
/// of the bio weapons (default.xbe's table at 0x3bd9d0). The damage handler clears the
/// ragdoll-deaths byte 0x3c05f8 around a record of this type (0x1257a7, restored at 0x125823), so
/// FUN_00115d50 queues no ragdoll (0x115e13); the kill vaporises the body instead
/// (FUN_001252b0, called at 0x125816). #366's take02: no REQUEST, no BUILD, the body gone.
pub const BIOREACTIVE: i64 = 3;

/// A shove request (an entry of the world's ragdoll queue, FUN_000e00b0): the body struck, the
/// point and the way (not normalised: FUN_00127c60 does), its magnitude, damage type and factor.
/// Walked a game frame at a time from two updates after the build (`Ragdoll::walk`).
#[derive(Clone, Copy, Debug)]
pub struct Shove {
    pub target: Target,
    pub point: Vec3,
    pub dir: Vec3,
    pub magnitude: f32,
    pub kind: i64,
    pub factor: f32,
}

/// FUN_000e00b0: ask for a shove on a character's ragdoll (queued or built: the caller's), into
/// its entries of the world's queue `queue`. The first entry with a magnitude, if it's for the
/// same body, takes the request in (its point and way moved toward the new by the new's share of
/// the two magnitudes, their magnitudes and factors summed, the type of the larger); for another
/// body it's replaced only by a request at least five times stronger in both magnitude and
/// factor (the old x 5 at most the new, 0xe010c-0xe012e: the x87 compare is `old x 5 > new`
/// skipping it, so exactly five times replaces); otherwise the next entry is tried, and the request becomes a new one at the end. (An
/// entry with no magnitude, the bare one the death's build queue makes, takes the request over:
/// the demo's queue has none.) So a kill that names a body keeps its two requests as two entries
/// (#307's take01: the hit's, 80 x 4, and the up-kick's, 1 x 36), a kill whose record names none
/// (a scenery area's, a plate's: #366) has both on body 0 and they merge into one (take01 of
/// #366: 15.7 x 1.75 and 1 x 36 came out 16.705 x 37.75), and two blasts' for one body (a
/// corpse's root) add up.
pub fn request(queue: &mut Vec<Shove>, s: Shove) {
    for e in queue.iter_mut() {
        if e.magnitude != 0.0 {
            if e.target == s.target {
                let w = s.magnitude / (s.magnitude + e.magnitude);
                e.point = e.point.lerp(s.point, w);
                e.dir = e.dir.lerp(s.dir, w);
                if s.magnitude > e.magnitude {
                    e.kind = s.kind;
                }
                e.magnitude += s.magnitude;
                e.factor += s.factor;
                return;
            }
            if !(e.magnitude * 5.0 <= s.magnitude && e.factor * 5.0 <= s.factor) {
                continue;
            }
        }
        *e = s;
        return;
    }
    queue.push(s);
}

/// How a ragdoll starts: a death (the game's: the character's velocity, `START_IMPULSE`). The only
/// way the game has: nothing alive becomes a ragdoll (#471; the demo's old knock-down is gone). The
/// demo's one exception, its own, is a rider thrown out of a hummer that rolls over (#668,
/// play_vehicle_seated.rs `tumble`): started as a death is, at the velocity it was thrown with,
/// limp for a moment, then up again.
#[derive(Clone, Copy, Debug)]
pub enum Start {
    Death { velocity: Vec3 },
}

/// One of the game's ragdoll bodies (FUN_00127290's: a hit part or a ball), as the solver body
/// that carries it holds it.
#[derive(Clone, Debug)]
struct Part {
    /// its bone (None: the character's node, the model's own frame, for a model whose root bone
    /// is a hit part)
    bone: Option<usize>,
    /// its bone's frame in the solver body's frame
    rot: Quat,
    pos: Vec3,
    /// its own centre (its core's place) in the solver body's frame, and its mass: the start push
    /// and the shoves go to the game's bodies one by one
    centre: Vec3,
    mass: f32,
    /// a hit part (a surface: what a blast's ball and a shot meet), not a ball
    hit: bool,
}

/// A rigid body of the solver: one of the game's bodies, or a piece of them the game holds
/// rigidly together (FUN_00113120's rigid joints: the hips' node, Bip01, pelvis and spine's base;
/// the chest's Spine2, neck and clavicles), their masses summed about their common centre and
/// their inertias with them (each part's own, isotropic, and its offset's, isotropic in the mean:
/// 2/3 m r^2).
#[derive(Clone, Debug)]
struct Body {
    parts: Vec<Part>,
    /// world: its centre of mass, its turn (its first part's bone's), its velocity and spin
    x: Vec3,
    q: Quat,
    v: Vec3,
    w: Vec3,
    /// where it was at the substep's start
    x0: Vec3,
    q0: Quat,
    mass: f32,
    inv_mass: f32,
    inv_inertia: f32,
    /// its contact points from its centre in its frame (its hit parts' surfaces' corners; none for
    /// a piece of balls alone), each with how round it is (0 for a corner)
    points: Vec<(Vec3, f32)>,
    /// its hit parts' surfaces, what shots meet, and its balls (centre, radius) for
    /// BF_RAGDOLL_DRAW, from its centre in its frame
    tris: Vec<[Vec3; 3]>,
    balls: Vec<(Vec3, f32)>,
    /// how far its furthest point is from its centre (m): also its radius in the movement check
    /// (core+4, read as Ipion's radius of the core)
    reach: f32,
    /// the movement check's short and long references (place, turn, the step clock then) and its
    /// state: 1 moving, 2 calm, 3 still (`Ragdoll::movement_check`)
    short: (Vec3, Quat, f32),
    long: (Vec3, Quat, f32),
    state: u8,
}

impl Body {
    /// An impulse `j` (N s, world) at world point `at`.
    fn impulse(&mut self, at: Vec3, j: Vec3) {
        self.v += j * self.inv_mass;
        self.w += (at - self.x).cross(j) * self.inv_inertia;
    }

    /// Its frame (its centre and turn) in the world.
    fn frame(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.q, self.x)
    }

    /// The world place of a point given in its frame.
    fn at(&self, p: Vec3) -> Vec3 {
        self.x + self.q * p
    }
}

/// A joint between two bodies (FUN_00113120's, limited): at the child bone's origin, with the
/// child bone's ranges about the parent bone's axes. FUN_00113120 makes the parent bone's body
/// the constraint's reference object and the child's the attached one (0x127738-0x127750: EAX,
/// then ESI, the parent's body; EDI the child's), and FUN_002b9370 gives the reference side the
/// reference body's own frame (FUN_002b90a0 -> FUN_002b6aa0: identity in its space) at the child
/// bone's origin, the attached side the same frame as it was at the build: so the ranges are
/// about the parent bone's x, y and z at death, and zero is the pose at death.
#[derive(Clone, Debug)]
struct Joint {
    parent: usize,
    child: usize,
    /// the joint's point from each body's centre, in its frame
    at_parent: Vec3,
    at_child: Vec3,
    /// the constraint's frame in the parent body's frame: the parent bone's turn at death
    frame: Quat,
    /// the child body's turn in the parent body's frame at death: the angles' zero
    rest: Quat,
    /// FUN_00113120's ranges about the frame's x, y and z (`joint_limits`)
    limits: [(f32, f32); 3],
    /// the child's bone name hash (for the log)
    name: u32,
}

impl Joint {
    /// The child's turn since death in the joint's frame (the parent bone's axes), for bodies
    /// turned `a` (the parent) and `b` (the child).
    fn turn(&self, a: Quat, b: Quat) -> Quat {
        (self.frame.inverse() * (a.inverse() * b) * self.rest.inverse() * self.frame).normalize()
    }
}

/// A point of a body against a face of the level for this step: the plane it's kept in front of
/// (`n . p >= d - slack`, its radius taken in), and this substep's push along it.
#[derive(Clone, Copy, Debug)]
struct Contact {
    body: usize,
    point: Vec3,
    n: Vec3,
    d: f32,
    /// how far under the plane the point may still be (m): as deep as it was as the step began,
    /// less RECOVERY_SPEED's way out each substep
    slack: f32,
    lambda: f32,
    /// the point's speed along `n` before the substep (for its restitution)
    vn0: f32,
}

/// A character's ragdoll: its bodies and joints, and how each bone of its skeleton is posed from
/// them.
pub struct Ragdoll {
    bodies: Vec<Body>,
    joints: Vec<Joint>,
    /// per bone: its body and its part in it (None: carried in its pose at death under its
    /// parent)
    body_of: Vec<Option<(usize, usize)>>,
    /// per bone: its parent (the model's), and its transform under it at death (a root bone's:
    /// in the model's frame)
    parent: Vec<Option<usize>>,
    local: Vec<Mat4>,
    /// the model's frame at death (the character's node then): the pose is drawn relative to it
    frame: Mat4,
    /// the root body's frame at death (a root bone without a body rides on the root body)
    root_frame0: Mat4,
    /// each bone's frame in the world now
    posed: Vec<Mat4>,
    /// time owed to the steps (s)
    owed: f32,
    /// the floor (world height) where the level has no collision (the test map's flat floor
    /// without scenery): where the feet were at death
    floor: f32,
    /// whose body the level's queries are for (#298): a corpse's is a thing's, which the level's
    /// blockers and hinters don't hold (its bodies are PID_BONE, which Ipion's pair table at
    /// 0x3c01e8 keeps off them)
    body: world::Body,
    contacts: Vec<Contact>,
    /// the steps run (s), the movement check's clock, and the steps to its next check
    /// (`CHECK_EVERY`)
    clock: f32,
    countdown: u32,
    /// frozen: not simulated until something pushes it (`movement_check`)
    asleep: bool,
    /// the doors whose leaves it lies through (`Face::door`): a door the map editor placed doesn't stay
    /// open for the dead, and one that shuts on a body isn't met by any of it till it's out of the leaf
    /// (#725, play_placed_doors.rs `lie_through`). The leaf's faces came on round it at once, those on
    /// either side pushing out the parts of it in front of them: ten of the 14 types' doors threw a body
    /// that lay across the doorway 0.24 to 1.0 m up, its fastest part at 4 to 48 m/s (ragdoll.md, "A
    /// placed door's leaves").
    through: Vec<usize>,
    /// seconds since it started
    pub age: f32,
    /// the world's updates (FUN_000d9a20, `GAME_FRAME` long) walked since it was built, and the
    /// time owed to the next (s): `Ragdoll::walk`
    updates: u32,
    frame_clock: f32,
    /// the bone names, for the log
    names: Vec<u32>,
}

/// One of the game's bodies as the build makes it, before the rigid pieces are put together
/// (`Ragdoll::new`): its bone, its frame at death (world), its centre in that frame, its mass and
/// inertia, its contact points (that frame, with their roundness), surface and balls, the body it
/// hangs from and its joint's ranges (None: rigid).
struct Proto {
    bone: Option<usize>,
    frame: Mat4,
    com: Vec3,
    mass: f32,
    inertia: f32,
    points: Vec<(Vec3, f32)>,
    tris: Vec<[Vec3; 3]>,
    balls: Vec<(Vec3, f32)>,
    parent: usize,
    limits: Option<[(f32, f32); 3]>,
}

impl Ragdoll {
    /// A ragdoll from a character's pose at death: `world`, its bones' transforms in the model's
    /// frame (play.rs `Player::last_world`), the model drawn at `frame` (the character's node:
    /// its position raised by its height and the soles' lift, turned by its yaw), with bodies for
    /// the bones `parts` names (the hit parts, `parts`) and their ancestors, started by `start`.
    /// `floor`: the ground's height where the level has none. Bones without a body ride on their
    /// parent in their pose at death.
    pub fn new(model: &Character, world: &[Mat4], frame: Mat4, parts: &[u32], start: Start, floor: f32) -> Self {
        let n = model.bones.len().min(world.len());
        let parent: Vec<Option<usize>> = (0..n).map(|i| model.parent[i].filter(|&p| p < n)).collect();
        let at: Vec<Mat4> = world[..n].iter().map(|m| frame * *m).collect();
        // the hit parts (with a surface or not) and every bone above one
        let mut part = vec![false; n];
        for i in 0..n {
            part[i] = parts.contains(&model.bones[i]);
        }
        if !part.contains(&true) {
            // a type without a `<collision>` list has no hit parts and no ragdoll in the game; the
            // demo gives the bones with a collision surface bodies (else the root alone), so the
            // body still falls
            for i in 0..n {
                part[i] = model.part_collision.get(i).is_some_and(|s| !s.is_empty());
            }
            if !part.contains(&true) {
                if let Some(r) = (0..n).find(|&i| parent[i].is_none()) {
                    part[r] = true;
                }
            }
        }
        let mut bodied = vec![false; n];
        for i in 0..n {
            if part[i] {
                let mut k = Some(i);
                while let Some(j) = k.filter(|&j| !bodied[j]) {
                    bodied[j] = true;
                    k = parent[j];
                }
            }
        }
        // the game's bodies. First the character's node: the model's root bone above the hit
        // parts (every model here hangs its skeleton from one, at the model's origin: the
        // Shrikes' h_12688f2d), its ball the root body (char+0x500); a model whose root bone is a
        // hit part itself gets a ball of its own at the model's origin
        // (a ball meets nothing: FUN_00127290 clears its collision bits, +0x70 & 0x300, after
        // making it and never sets them again as it does a hit part's, 0x1276a8-0x1276da; it's
        // kept for BF_RAGDOLL_DRAW)
        let ball = |bone: Option<usize>, m: Mat4, mass: f32, inertia: f32, parent: usize, limits| Proto {
            bone, frame: m, com: Vec3::ZERO, mass, inertia: inertia * mass, points: vec![], tris: vec![],
            balls: vec![(Vec3::ZERO, BALL_RADIUS)], parent, limits,
        };
        let node = (0..n).filter(|&i| parent[i].is_none() && bodied[i]).collect::<Vec<_>>();
        let node = match node[..] {
            [r] if !part[r] => Some(r),
            _ => None,
        };
        let mut protos = vec![match node {
            Some(r) => ball(Some(r), at[r], ROOT_MASS, ROOT_INERTIA, 0, None),
            None => ball(None, frame, ROOT_MASS, ROOT_INERTIA, 0, None),
        }];
        let mut proto_of = vec![None; n];
        if let Some(r) = node {
            proto_of[r] = Some(0);
        }
        for i in (0..n).filter(|&i| bodied[i] && Some(i) != node) {
            // (a body whose bone hangs from the character's node is the root's weight too)
            let on_node = match node { Some(r) => parent[i] == Some(r), None => parent[i].is_none() };
            let (mass, inertia) = if on_node { (ROOT_MASS, ROOT_INERTIA) } else { (LIMB_MASS, LIMB_INERTIA) };
            let above = parent[i].and_then(|p| proto_of[p]).unwrap_or(0);
            // FUN_00113120's ranges about the pose at death; a bone not in its table held as it was
            let limits = joint_limits(model.bones[i]);
            let proto = match model.part_collision.get(i).filter(|s| part[i] && !s.is_empty()) {
                Some(s) => {
                    let corners = corners(s);
                    let com = model.part_mass_centre.get(i).copied().flatten()
                        .unwrap_or_else(|| corners.iter().sum::<Vec3>() / corners.len() as f32);
                    Proto { bone: Some(i), frame: at[i], com, mass, inertia: inertia * mass, points: corners.into_iter().map(|c| (c, 0.0)).collect(),
                            tris: s.clone(), balls: vec![], parent: above, limits }
                }
                None => ball(Some(i), at[i], mass, inertia, above, limits),
            };
            proto_of[i] = Some(protos.len());
            protos.push(proto);
        }
        // the rigid pieces: each body joined to the one it hangs from by a rigid joint is one
        // with it (a body's parent comes before it, so its piece is known)
        let mut piece = vec![0usize; protos.len()];
        let mut pieces: Vec<Vec<usize>> = vec![vec![0]];
        for k in 1..protos.len() {
            if protos[k].limits.is_none() {
                piece[k] = piece[protos[k].parent];
                pieces[piece[k]].push(k);
            } else {
                piece[k] = pieces.len();
                pieces.push(vec![k]);
            }
        }
        let centre = |p: &Proto| p.frame.transform_point3(p.com);
        let turn = |p: &Proto| Quat::from_mat4(&p.frame).normalize();
        let mut bodies = vec![];
        let mut body_of = vec![None; n];
        for (b, members) in pieces.iter().enumerate() {
            let mass: f32 = members.iter().map(|&k| protos[k].mass).sum();
            let x = members.iter().map(|&k| centre(&protos[k]) * protos[k].mass).sum::<Vec3>() / mass;
            let q = turn(&protos[members[0]]);
            let back = q.inverse();
            let inertia: f32 = members.iter().map(|&k| protos[k].inertia + 2.0 / 3.0 * protos[k].mass * centre(&protos[k]).distance_squared(x)).sum();
            // each part's points, surface and balls into the body's frame
            let into = |k: usize, p: Vec3| back * (protos[k].frame.transform_point3(p) - x);
            let mut body = Body { parts: vec![], x, q, v: Vec3::ZERO, w: Vec3::ZERO, x0: x, q0: q, mass, inv_mass: 1.0 / mass, inv_inertia: 1.0 / inertia,
                                  points: vec![], tris: vec![], balls: vec![], reach: 0.0, short: (x, q, 0.0), long: (x, q, 0.0), state: 1 };
            for &k in members {
                let p = &protos[k];
                if let Some(i) = p.bone {
                    body_of[i] = Some((b, body.parts.len()));
                }
                body.parts.push(Part { bone: p.bone, rot: (back * turn(p)).normalize(), pos: into(k, Vec3::ZERO), centre: into(k, p.com), mass: p.mass,
                                       hit: !p.tris.is_empty() });
                body.points.extend(p.points.iter().map(|&(c, r)| (into(k, c), r)));
                body.tris.extend(p.tris.iter().map(|t| t.map(|c| into(k, c))));
                body.balls.extend(p.balls.iter().map(|&(c, r)| (into(k, c), r)));
            }
            body.reach = body.points.iter().map(|(p, r)| p.length() + r).fold(0.0, f32::max);
            bodies.push(body);
        }
        // the joints between the pieces: each limited one, at its child bone's origin, its ranges
        // about its parent bone's axes (the reference body's frame, `Joint`)
        let mut joints = vec![];
        for (k, p) in protos.iter().enumerate() {
            let Some(limits) = p.limits.filter(|_| k > 0) else { continue };
            let (bp, bc) = (&bodies[piece[p.parent]], &bodies[piece[k]]);
            let anchor = p.frame.w_axis.truncate();
            joints.push(Joint { parent: piece[p.parent], child: piece[k], at_parent: bp.q.inverse() * (anchor - bp.x),
                                at_child: bc.q.inverse() * (anchor - bc.x), frame: (bp.q.inverse() * turn(&protos[p.parent])).normalize(),
                                rest: (bp.q.inverse() * bc.q).normalize(), limits, name: p.bone.map_or(0, |i| model.bones[i]) });
        }
        // the start: a moving character's push (9 x its velocity at each of the game's bodies'
        // centres); one that stood still gets none, and falls from the first frame (#366's take04)
        match start {
            Start::Death { velocity } if velocity.length() < AT_REST => {}
            Start::Death { velocity } => {
                for b in bodies.iter_mut() {
                    let centres: Vec<Vec3> = b.parts.iter().map(|p| b.at(p.centre)).collect();
                    for c in centres {
                        b.impulse(c, velocity * START_IMPULSE);
                    }
                }
            }
        }
        let local = (0..n).map(|i| match parent[i] {
            Some(p) => world[p].inverse() * world[i],
            None => world[i],
        }).collect();
        let root_frame0 = bodies[0].frame();
        let mut r = Ragdoll { bodies, joints, body_of, parent, local, frame, root_frame0, posed: vec![Mat4::IDENTITY; n], owed: 0.0, floor,
                              body: bf_viewer::arena::Body::Thing, contacts: vec![], clock: 0.0, countdown: CHECK_EVERY, asleep: false,
                              through: vec![], age: 0.0, updates: 0, frame_clock: 0.0, names: model.bones[..n].to_vec() };
        r.pose();
        if std::env::var("BF_RAGDOLL_LOG").is_ok() {
            r.log_build(start);
        }
        r
    }

    /// Run it on by `dt` s of game time: as many 66 Hz steps as are owed, then the bones posed.
    pub fn step(&mut self, dt: f32) {
        self.age += dt.max(0.0);
        if self.asleep || dt <= 0.0 {
            return;
        }
        self.owed += dt;
        let mut steps = 0;
        while self.owed >= STEP && steps < MAX_STEPS {
            self.owed -= STEP;
            self.psi();
            steps += 1;
            if self.asleep {
                self.owed = 0.0;
                break;
            }
        }
        self.owed = self.owed.min(STEP);
        self.pose();
    }

    /// The bones' transforms under their parents now (a root bone's in the model's frame at
    /// death), for play.rs `apply_pose`.
    pub fn local_pose(&self) -> Vec<(Quat, Vec3)> {
        let back = self.frame.inverse();
        (0..self.posed.len()).map(|i| {
            let m = match self.parent[i] {
                Some(p) => self.posed[p].inverse() * self.posed[i],
                None => back * self.posed[i],
            };
            let (_, q, t) = m.to_scale_rotation_translation();
            (q.normalize(), t)
        }).collect()
    }

    /// Where bone `i` is now (world).
    pub fn bone_world(&self, i: usize) -> Option<Vec3> {
        self.posed.get(i).map(|m| m.w_axis.truncate())
    }

    /// Bone `i`'s frame now (world): what a thrown rider's hit parts are posed by while it lies (#668, play_damage.rs `bone_frame`).
    pub fn bone_frame(&self, i: usize) -> Option<Mat4> {
        self.posed.get(i).copied()
    }

    /// Moves the whole ragdoll `by` (m, world) as it is: its pieces' places (and the movement check's references with them), their
    /// speeds and turns kept, the contacts of the last step dropped, the bones posed again. For a rider lying limp, thrown out of a
    /// hummer, that a righted hummer's landing or a wreck's doors set down beyond the hull (#668, play_vehicle_seated.rs `moved`): its
    /// place follows its ragdoll's root, so the ragdoll is what is moved. The model's frame at death stays: the root bones are drawn
    /// under it, moved with the pieces (`pose`, `local_pose`). The flat floor's fallback height moves with it.
    pub fn shift(&mut self, by: Vec3) {
        for b in &mut self.bodies {
            b.x += by;
            b.x0 += by;
            b.short.0 += by;
            b.long.0 += by;
        }
        self.floor += by.y;
        self.contacts.clear();
        self.pose();
    }

    /// Takes the whole ragdoll along with what it lies in, a large ship that has moved (#1043, play_ship_cargo.rs): each point of it to where `at` has it now,
    /// and all of it turned by `turn` about there. As `shift`, but its speeds turn with it, so it goes on falling and sliding in her as in a ship that stands,
    /// and one that has come to rest lies on where it lay. The model's frame at death goes along too, so `local_pose` is as it was: gives back that
    /// frame, where the model's root is to be drawn.
    pub fn carry(&mut self, turn: Quat, at: impl Fn(Vec3) -> Vec3) -> Transform {
        let root = self.root();
        for b in &mut self.bodies {
            for x in [&mut b.x, &mut b.x0, &mut b.short.0, &mut b.long.0] {
                *x = at(*x);
            }
            for q in [&mut b.q, &mut b.q0, &mut b.short.1, &mut b.long.1] {
                *q = (turn * *q).normalize();
            }
            (b.v, b.w) = (turn * b.v, turn * b.w);
        }
        for frame in [&mut self.frame, &mut self.root_frame0] {
            let (_, q, t) = frame.to_scale_rotation_translation();
            *frame = Mat4::from_rotation_translation((turn * q).normalize(), at(t));
        }
        self.floor += at(root).y - root.y;
        self.contacts.clear();
        self.pose();
        Transform::from_matrix(self.frame)
    }

    /// The root body's place now (the character node's, char+0x500): where the corpse is
    /// (0x1271a0 writes it into the character's node each step), which the death camera, the
    /// blood pool and the memory chip go by.
    pub fn root(&self) -> Vec3 {
        let b = &self.bodies[0];
        b.at(b.parts[0].centre)
    }

    /// Whether the root has come down to the floor under it (the thud: THUD_HEIGHT).
    pub fn landed(&self) -> bool {
        let r = self.root();
        r.y <= self.floor_under(r) + THUD_HEIGHT
    }

    /// The floor under `p` (world height): the level's, else the flat fallback; on a map that ends at
    /// the map editor's ground the void's far down where nothing is under it (#674, play_editor_edge.rs
    /// `void_under`: a body thrown over the edge, or dead in the fall there, made its thud in the air at
    /// the floor it died over), and on a ground with a hole cut in it (#692) over the void and deep under
    /// the ground, the ground's top a little under it.
    fn floor_under(&self, p: Vec3) -> f32 {
        let top = p.y + 0.5;
        world::arena().and_then(|a| a.floor_below(p.x, p.z, top, self.body).map(|f| f.0).or_else(|| super::editor_edge::void_under(&a, p.x, p.z, top)))
            .unwrap_or(self.floor)
    }

    /// The floor under the root (world height, `floor_under`): where a rider thrown out of a hummer stands up (#668,
    /// play_vehicle_seated.rs `tumble`).
    pub fn floor_at_root(&self) -> f32 {
        self.floor_under(self.root())
    }

    /// This ragdoll with its level queries made for `body`'s kind (#298): a living body's (`world::Mover::body`) for a rider thrown
    /// out of a hummer (#668, play_vehicle_seated.rs), which the level's blockers hold as they hold it on its feet, so it gets up on the
    /// side of them it fell on; a thing's again (the build's) once it is a corpse.
    pub fn as_body(mut self, body: world::Body) -> Self {
        self.body = body;
        self
    }

    /// `as_body` in place: a thrown rider's kind follows control passing to or from it while it lies (a player's body isn't held by
    /// the hinters, an AI's is).
    pub fn set_body(&mut self, body: world::Body) {
        self.body = body;
    }

    /// Whether any of it is in the box `b` of the frame `at` (world), by its hit parts' corners: a
    /// placed door's leaf (#725, play_placed_doors.rs `lie_through`).
    pub fn is_in(&self, at: &Mat4, b: (Vec3, Vec3)) -> bool {
        let corners: [Vec3; 8] = std::array::from_fn(|i| {
            let side = |bit: usize, k: usize| if i & bit == 0 { b.0[k] } else { b.1[k] };
            at.transform_point3(Vec3::new(side(1, 0), side(2, 1), side(4, 2)))
        });
        self.bodies.iter().any(|b| {
            let hull: Vec<Vec3> = b.points.iter().map(|&(p, _)| b.at(p)).collect();
            convex_meet(&hull, &corners)
        })
    }

    /// Whether it lies through the leaves of door `door` (its number for `Arena::set_door_open`).
    pub fn lies_through(&self, door: usize) -> bool {
        self.through.contains(&door)
    }

    /// Door `door`'s leaves hold it no more (`through`), or hold it again.
    pub fn set_through(&mut self, door: usize, through: bool) {
        self.through.retain(|&d| d != door);
        if through {
            self.through.push(door);
        }
    }

    /// The root core's velocity (char+0x500's body: the node's ball, the first part of the first
    /// piece): what FUN_00127c60 gates on.
    fn root_velocity(&self) -> Vec3 {
        let b = &self.bodies[0];
        b.v + b.w.cross(b.at(b.parts[0].centre) - b.x)
    }

    /// Each of the game's bodies' cores now: its place and velocity (world), the root's first.
    /// What the takes' per-frame reads log (core+0x12c and core+0xac), for `log_line`.
    fn cores(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        self.bodies.iter().flat_map(|b| b.parts.iter().map(move |p| {
            let c = b.at(p.centre);
            (c, b.v + b.w.cross(c - b.x))
        }))
    }

    /// FUN_000d9a20's walk of the world's queue (0xd9b54-0xd9c28) for this ragdoll's entries,
    /// run for `dt` s of game time: once a world update (`GAME_FRAME`, 30 a second), from the
    /// `FIRST_WALK`th since the build, it takes the queue's first entry, applies it and drops it
    /// whether it landed or not, and stops there when it landed with a factor over 0 (a factor of 0
    /// lets it go on to the next). So a death's two requests land a frame apart, the hit's
    /// first, and the up-kick lands only if the throw has slowed to 10 m/s. Called after the
    /// frame's `step`: a shove lands at the end of the frame its update falls in.
    pub fn walk(&mut self, queue: &mut Vec<Shove>, dt: f32) {
        self.frame_clock += dt.max(0.0);
        while self.frame_clock >= GAME_FRAME {
            self.frame_clock -= GAME_FRAME;
            self.updates += 1;
            if self.updates < FIRST_WALK {
                continue;
            }
            while !queue.is_empty() {
                let s = queue.remove(0);
                if self.shove(&s) && s.factor != 0.0 {
                    break;
                }
            }
        }
    }

    /// FUN_00127c60: a queued shove (`Shove`) on the built ragdoll, on each of the game's bodies.
    /// Whether it landed (the game's return: anything applied). Nothing with no magnitude or
    /// way, or while the root core's speed squared is over `SHOVE_TOP_SPEED_SQ`.
    pub fn shove(&mut self, s: &Shove) -> bool {
        let dir = s.dir.normalize_or_zero();
        let speed = self.root_velocity().length_squared();
        if s.magnitude <= 0.0 || dir == Vec3::ZERO || speed > SHOVE_TOP_SPEED_SQ {
            if s.magnitude > 0.0 && std::env::var("BF_RAGDOLL_LOG").is_ok() {
                println!("ragdoll shove refused: magnitude {:.1} type {} factor {:.1}: the root goes {:.2} m/s", s.magnitude, s.kind, s.factor, speed.sqrt());
            }
            return false;
        }
        let factor = if s.kind == EXPLOSION_TYPE && s.factor < EXPLOSION_FACTOR { EXPLOSION_FACTOR } else { s.factor };
        let all = if factor >= 1.0 { (SHOVE_ALL * s.magnitude * factor).min(SHOVE_ALL_CAP) * SHOVE_LOAD } else { 0.0 };
        let struck = match s.target {
            Target::None => None,
            Target::Root => Some((0, 0)),
            Target::Bone(b) => self.names.iter().position(|&x| x == b).and_then(|i| self.body_of.get(i).copied().flatten()),
        };
        let hit = (SHOVE_HIT * s.magnitude * if factor > 0.0 { factor } else { 1.0 }).min(SHOVE_HIT_CAP) * SHOVE_LOAD + all;
        for (bi, b) in self.bodies.iter_mut().enumerate() {
            for pi in 0..b.parts.len() {
                if struck == Some((bi, pi)) {
                    b.impulse(s.point, dir * hit);
                } else if all > 0.0 {
                    let c = b.at(b.parts[pi].centre);
                    b.impulse(c, dir * all);
                }
            }
        }
        self.wake();
        if std::env::var("BF_RAGDOLL_LOG").is_ok() {
            println!("ragdoll shove: magnitude {:.1} type {} factor {factor:.1} along {dir:.2}: {all:.1} N s on every body{}", s.magnitude, s.kind,
                     if struck.is_some() { format!(", {hit:.1} N s on the part struck") } else { String::new() });
        }
        all > 0.0 || struck.is_some()
    }

    /// FUN_00224a90's push of a blast (at `at`, radius `radius`, its damage `damage`) on a
    /// corpse: its root body, 1.5 x (1.2 - d / r)^2 x the damage N s away from the blast, d the
    /// root's distance from it (only within the radius). The caller checks the weapon's push.
    pub fn blast(&mut self, at: Vec3, radius: f32, damage: f32) {
        let root = self.root();
        let d = root.distance(at);
        if radius <= 0.0 || d >= radius || damage <= 0.0 {
            return;
        }
        let j = BLAST_PUSH * (BLAST_REACH - d / radius).powi(2) * damage;
        let away = (root - at).normalize_or(Vec3::Y);
        self.bodies[0].impulse(root, away * j);
        self.wake();
        if std::env::var("BF_RAGDOLL_LOG").is_ok() {
            println!("ragdoll blast at {d:.2} m of {radius:.1}: {j:.1} N s on the root along {away:.2}");
        }
    }

    /// A shot (world line from `origin` along unit `dir`, ending at `dist`) into the body: the
    /// first part it meets (its surface; a ball by its size) within SHOT_REACH past `dist` is
    /// brought up to SHOT_SHOVE m/s along the shot where it's struck (spec S6.5, the demo's), and
    /// the body wakes. Where it was struck (world), if it was.
    pub fn shot(&mut self, origin: Vec3, dir: Vec3, dist: f32) -> Option<Vec3> {
        let (t, i) = self.first_hit(origin, dir, dist + SHOT_REACH)?;
        let at = origin + dir * t;
        let b = &mut self.bodies[i];
        let r = at - b.x;
        let going = (b.v + b.w.cross(r)).dot(dir);
        let add = SHOT_SHOVE - going;
        if add > 0.0 {
            let k = b.inv_mass + b.inv_inertia * r.cross(dir).length_squared();
            b.impulse(at, dir * (add / k));
        }
        self.wake();
        Some(at)
    }

    /// Where the hit parts' bodies are now (world: their cores' places), the points a blast's
    /// ball meets the body by.
    pub fn hit_points(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.bodies.iter().flat_map(|b| b.parts.iter().filter(|p| p.hit).map(move |p| b.at(p.centre)))
    }

    /// The first part a line (from `origin` along unit `dir`, within `max`) meets: how far along,
    /// and the body (a hit part by its surface; the balls meet nothing, `Ragdoll::new`).
    pub fn first_hit(&self, origin: Vec3, dir: Vec3, max: f32) -> Option<(f32, usize)> {
        self.bodies.iter().enumerate().filter_map(|(i, b)| {
            let back = b.q.inverse();
            let (o, d) = (back * (origin - b.x), back * dir);
            ray_tris(&b.tris, o, d, max).filter(|&t| t > 0.0 && t <= max).map(|t| (t, i))
        }).min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Simulated again (a push, or a placed door's leaf it lay against that goes: #725): as Ipion
    /// revives a frozen unit (FUN_002bb1e0: every core moving) and as a push does to a core
    /// (FUN_002b3c60 -> FUN_002bb180), the movement check's references are timed from now (their
    /// places kept).
    pub fn wake(&mut self) {
        self.asleep = false;
        let now = self.clock;
        for b in self.bodies.iter_mut() {
            b.short.2 = now;
            b.long.2 = now;
            b.state = 1;
        }
    }

    /// One 66 Hz step (an Ipion PSI) in the current map's world (`psi_in`).
    fn psi(&mut self) {
        self.psi_in(world::arena().as_deref());
    }

    /// One 66 Hz step in `arena` (None: no collision but the flat fallback floor): the contacts for it,
    /// the substeps, the damping and the rest test.
    fn psi_in(&mut self, arena: Option<&world::Arena>) {
        self.find_contacts(arena);
        let h = STEP / SUBSTEPS as f32;
        for _ in 0..SUBSTEPS {
            for b in self.bodies.iter_mut() {
                b.x0 = b.x;
                b.q0 = b.q;
                // (a body of no mass is fixed: the tests' anchor)
                b.v.y -= if b.inv_mass > 0.0 { GRAVITY * h } else { 0.0 };
                b.x += b.v * h;
                b.q = (Quat::from_scaled_axis(b.w * h) * b.q).normalize();
            }
            for c in self.contacts.iter_mut() {
                let b = &self.bodies[c.body];
                let r = b.q0 * c.point;
                c.vn0 = c.n.dot(b.v + b.w.cross(r));
                c.lambda = 0.0;
                c.slack = (c.slack - RECOVERY_SPEED * h).max(0.0);
            }
            for k in 0..self.joints.len() {
                self.solve_joint(k);
            }
            for k in 0..self.contacts.len() {
                self.solve_contact(k);
            }
            for b in self.bodies.iter_mut() {
                b.v = (b.x - b.x0) / h;
                let dq = b.q * b.q0.inverse();
                let dq = if dq.w < 0.0 { -dq } else { dq };
                b.w = dq.to_scaled_axis() / h;
            }
            self.contact_velocities(h);
        }
        // Ipion's damping, once a step (FUN_002baa70), more once calm (FUN_002ba9b0)
        for b in self.bodies.iter_mut() {
            let calm = if b.state >= 2 { CALM_DAMPING } else { 0.0 };
            b.v *= 1.0 - (LINEAR_DAMPING + calm) * STEP;
            b.w *= 1.0 - (ANGULAR_DAMPING + calm) * STEP;
        }
        self.clock += STEP;
        self.countdown = self.countdown.saturating_sub(1);
        if self.countdown == 0 {
            self.countdown = CHECK_EVERY;
            self.movement_check();
        }
    }

    /// Ipion's movement check (FUN_002bb980 on each body, FUN_002be350 on the ragdoll): each
    /// body's state from how far it has gone and turned since its references (`CALM_MOVE`,
    /// `LONG_MOVE`); when every one is still, the ragdoll is frozen, its speeds zeroed.
    fn movement_check(&mut self) {
        let now = self.clock;
        // (how far a turn from `q0` took its far end, squared, as Ipion measures it)
        let arc = |q: Quat, q0: Quat, r: f32| {
            let d = q.dot(q0);
            (1.0 - d * d) * 2.0 * r * r
        };
        let mut still = true;
        for b in self.bodies.iter_mut() {
            b.state = if b.x.distance_squared(b.short.0) <= CALM_MOVE * CALM_MOVE && arc(b.q, b.short.1, b.reach) <= CALM_ARC {
                if now - b.short.2 <= CALM_TIME { 2 } else { 3 }
            } else {
                b.short = (b.x, b.q, now);
                if b.x.distance_squared(b.long.0) > LONG_MOVE * LONG_MOVE || arc(b.q, b.long.1, b.reach) > LONG_ARC {
                    b.long = (b.x, b.q, now);
                    1
                } else if now - b.long.2 > LONG_TIME {
                    3
                } else {
                    1
                }
            };
            still &= b.state == 3;
        }
        if still {
            self.asleep = true;
            for b in self.bodies.iter_mut() {
                b.v = Vec3::ZERO;
                b.w = Vec3::ZERO;
            }
        }
    }

    /// Joint `k` held: the child's turn brought within its ranges, then the two bodies' points
    /// brought together. The turn goes first: it turns each body about its own centre, which
    /// moves the joint's point, and the point's correction after it closes that again (the first
    /// round's order left the point open for the next substep). Each correction is shared by the
    /// bodies' inverse masses (and inertias:
    /// isotropic, so a turn's share is plain).
    fn solve_joint(&mut self, k: usize) {
        let j = &self.joints[k];
        let (a, b) = pair(&mut self.bodies, j.parent, j.child);
        // the child's turn since death, in the joint's frame, within the ranges: the smallest turn
        // that brings the angles past their stops back to them and leaves the others as they are
        // (to first order: each angle's rate of change with a small turn of the child about each
        // world axis), so a stop takes no energy out of nor puts any into the free axes' motion
        let l = j.limits;
        let now = angles(j.turn(a.q, b.q));
        let held = Vec3::new(now.x.clamp(l[0].0, l[0].1), now.y.clamp(l[1].0, l[1].1), now.z.clamp(l[2].0, l[2].1));
        let over = now - held;
        if over.length_squared() > 1e-12 {
            let cols = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| (angles(j.turn(a.q, Quat::from_scaled_axis(axis * RATE_STEP) * b.q)) - now) / RATE_STEP);
            let rows: Vec<(Vec3, f32)> = (0..3).filter(|&i| over[i].abs() > 1e-6).map(|i| (Vec3::new(cols[0][i], cols[1][i], cols[2][i]), over[i])).collect();
            // (phi = J^T (J J^T)^-1 (-over) over the angles past a stop)
            let n = rows.len();
            let mut g = [[0.0f32; 3]; 3];
            for r in 0..n {
                for c in 0..n {
                    g[r][c] = rows[r].0.dot(rows[c].0);
                }
            }
            let rhs: Vec<f32> = rows.iter().map(|r| -r.1).collect();
            let lam = solve_small(&g, &rhs, n);
            let phi = rows.iter().zip(&lam).fold(Vec3::ZERO, |s, (r, l)| s + r.0 * *l);
            // (a joint far past its stops comes back over a few substeps, not in one leap)
            let phi = phi.clamp_length_max(MAX_STOP_TURN);
            let total = a.inv_inertia + b.inv_inertia;
            if total > 0.0 && phi.is_finite() {
                b.q = turned(b.q, phi * (b.inv_inertia / total));
                a.q = turned(a.q, -phi * (a.inv_inertia / total));
            }
        }
        // the points together
        let (ra, rb) = (a.q * j.at_parent, b.q * j.at_child);
        let gap = (b.x + rb) - (a.x + ra);
        let len = gap.length();
        if len > 1e-7 {
            let n = gap / len;
            let (wa, wb) = (a.inv_mass + a.inv_inertia * ra.cross(n).length_squared(), b.inv_mass + b.inv_inertia * rb.cross(n).length_squared());
            let p = n * (len / (wa + wb));
            a.x += p * a.inv_mass;
            a.q = turned(a.q, ra.cross(p) * a.inv_inertia);
            b.x -= p * b.inv_mass;
            b.q = turned(b.q, -rb.cross(p) * b.inv_inertia);
        }
    }

    /// Contact `k` held: its point pushed out of the face's plane (its friction is the velocity
    /// pass's, `contact_velocities`: a sliding point's speed across the face taken away up to
    /// FRICTION x the push, as Ipion's contact solver works on speeds; a position-level grip held
    /// the flywheel-like bodies' turning back and slowed every fall).
    fn solve_contact(&mut self, k: usize) {
        let c = self.contacts[k];
        let b = &mut self.bodies[c.body];
        let r = b.q * c.point;
        let depth = c.d - c.slack - c.n.dot(b.x + r);
        if depth <= 0.0 {
            return;
        }
        let rn = r.cross(c.n);
        let push = depth / (b.inv_mass + b.inv_inertia * rn.length_squared());
        b.x += c.n * (push * b.inv_mass);
        b.q = turned(b.q, rn * (push * b.inv_inertia));
        self.contacts[k].lambda += push;
    }

    /// The contacts' velocity pass after a substep (XPBD's): a point pushed out of its face this
    /// substep leaves it at RESTITUTION x the speed it came in at (none below 2 g dt), whatever
    /// speed the push itself gave it, then friction: its speed across the face taken away, up to
    /// FRICTION x the substep's push as an impulse (so it holds where the push is enough, and
    /// slides slowing at 4 g where it isn't).
    fn contact_velocities(&mut self, h: f32) {
        for c in &self.contacts {
            if c.lambda <= 0.0 {
                continue;
            }
            let b = &mut self.bodies[c.body];
            let r = b.q * c.point;
            let at = b.x + r;
            let vn = c.n.dot(b.v + b.w.cross(r));
            let leave = if c.vn0 < -2.0 * GRAVITY * h { -RESTITUTION * c.vn0 } else { 0.0 };
            if (vn - leave).abs() > 1e-6 {
                let k = b.inv_mass + b.inv_inertia * r.cross(c.n).length_squared();
                b.impulse(at, c.n * ((leave - vn) / k));
            }
            let vp = b.v + b.w.cross(r);
            let vt = vp - c.n * c.n.dot(vp);
            let speed = vt.length();
            if speed > 1e-6 {
                let t = vt / speed;
                let k = b.inv_mass + b.inv_inertia * r.cross(t).length_squared();
                b.impulse(at, -t * (FRICTION * c.lambda / h).min(speed / k));
            }
        }
    }

    /// This step's contacts: each body's points against the level's faces round it that its
    /// kind of body meets (`Arena::faces_near`: a corpse's leaves the blockers and hinters out,
    /// #298; and those of a door it lies through, `through`), that the body is in front of, over
    /// which the point is and near or under (up to two faces a point, the nearest); where the level
    /// has no collision, the flat fallback floor.
    fn find_contacts(&mut self, arena: Option<&world::Arena>) {
        self.contacts.clear();
        let reach = |b: &Body| CONTACT_MARGIN + (b.v.length() + b.w.length() * b.reach) * STEP;
        // every body's box, and the faces round them all, once
        let boxes: Vec<(Vec3, Vec3)> = self.bodies.iter().map(|b| {
            let e = Vec3::splat(b.reach + reach(b));
            (b.x - e, b.x + e)
        }).collect();
        let mut faces: Vec<Face> = match arena {
            Some(a) => {
                let (lo, hi) = boxes.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), b| (l.min(b.0), h.max(b.1)));
                a.faces_near(lo, hi, self.body)
            }
            None => vec![],
        };
        if !self.through.is_empty() {
            faces.retain(|f| f.door.is_none_or(|d| !self.lies_through(d as usize)));
        }
        for (bi, b) in self.bodies.iter().enumerate() {
            let (lo, hi) = boxes[bi];
            let near: Vec<(Face, Vec3)> = faces.iter().filter(|f| {
                let (flo, fhi) = (f.v[0].min(f.v[1]).min(f.v[2]), f.v[0].max(f.v[1]).max(f.v[2]));
                !(flo.cmpgt(hi).any() || fhi.cmplt(lo).any())
            }).filter_map(|f| {
                // (the side the body is on: a face holds what's in front of it)
                let n = if f.two_sided && (b.x - f.v[0]).dot(f.n) < 0.0 { -f.n } else { f.n };
                ((b.x - f.v[0]).dot(n) > 0.0).then_some((*f, n))
            }).collect();
            let gap = reach(b);
            for &(point, radius) in &b.points {
                let p = b.at(point);
                let mut found: Vec<(f32, Vec3, f32)> = vec![];
                if arena.is_none() {
                    let s = p.y - radius - self.floor;
                    if s < gap {
                        found.push((s, Vec3::Y, self.floor + radius));
                    }
                }
                for (f, n) in &near {
                    let s = (p - f.v[0]).dot(*n) - radius;
                    if s >= gap || s <= -CONTACT_DEPTH {
                        continue;
                    }
                    let foot = p - *n * (p - f.v[0]).dot(*n);
                    if closest_on_triangle(foot, f.v).distance(foot) > EDGE_SLACK {
                        continue;
                    }
                    found.push((s, *n, n.dot(f.v[0]) + radius));
                }
                found.sort_by(|x, y| x.0.total_cmp(&y.0));
                let mut kept: Vec<Vec3> = vec![];
                for (s, n, d) in found {
                    if kept.len() >= 2 || kept.iter().any(|k| k.dot(n) > 0.99) {
                        continue;
                    }
                    kept.push(n);
                    // (a point already under the face comes out of it gradually: `slack`)
                    self.contacts.push(Contact { body: bi, point, n, d, slack: (-s).max(0.0), lambda: 0.0, vn0: 0.0 });
                }
            }
        }
    }

    /// Every bone's frame now: one with a body takes its part's turn, at its place under its
    /// parent (bones keep their lengths); one without rides on its parent as it was at death; a
    /// root without a body rides on the root body.
    fn pose(&mut self) {
        let carry = self.bodies[0].frame() * self.root_frame0.inverse();
        for i in 0..self.posed.len() {
            let above = match self.parent[i] {
                Some(p) => self.posed[p],
                None => carry * self.frame,
            };
            self.posed[i] = match self.body_of[i] {
                Some((b, p)) => {
                    let (body, part) = (&self.bodies[b], &self.bodies[b].parts[p]);
                    let origin = match self.parent[i] {
                        Some(_) => above.transform_point3(self.local[i].w_axis.truncate()),
                        None => body.at(part.pos),
                    };
                    Mat4::from_rotation_translation(body.q * part.rot, origin)
                }
                None => above * self.local[i],
            };
        }
    }

    /// BF_RAGDOLL_LOG at the build: its bodies, joints (with which way a turn about the joint's
    /// -y and -z takes the child body's centre: along the model's -z, its +x and up) and start.
    fn log_build(&self, start: Start) {
        let name = |b: Option<usize>| b.map_or("(the character's node)".to_string(), |i| bone_name(self.names[i]));
        let mass: f32 = self.bodies.iter().map(|b| b.mass).sum();
        let count: usize = self.bodies.iter().map(|b| b.parts.len()).sum();
        println!("ragdoll: {} bones, {count} of the game's bodies ({mass:.1} kg) in {} pieces, {} joints; {start:?}", self.posed.len(),
                 self.bodies.len(), self.joints.len());
        let (_, turn, _) = self.frame.to_scale_rotation_translation();
        let minus_z = turn * Vec3::NEG_Z;
        for b in &self.bodies {
            let parts: Vec<String> = b.parts.iter().map(|p| format!("{} {:.1} kg", name(p.bone), p.mass)).collect();
            let floor = self.floor_under(b.x);
            let low = b.points.iter().map(|&(p, r)| b.at(p).y - r - floor).reduce(f32::min)
                .map_or("no contact points".to_string(), |l| format!("lowest {l:.3} m over the floor"));
            println!("  body [{}]: {:.1} kg, inertia {:.3}, {} points, {} triangles, {} balls, at {:.2} ({low}), v {:.2}",
                     parts.join(", "), b.mass, 1.0 / b.inv_inertia, b.points.len(), b.tris.len(), b.balls.len(), b.x, b.v);
        }
        let plus_x = turn * Vec3::X;
        for j in &self.joints {
            let deg = |v: f32| v.to_degrees();
            let l = j.limits;
            // (where a small turn about the joint frame's axis takes the child's centre, round the
            // joint's point)
            let (a, c) = (&self.bodies[j.parent], &self.bodies[j.child]);
            let arm = c.x - a.at(j.at_parent);
            let way = |axis: Vec3| {
                let w = (a.q * j.frame * axis).cross(arm).normalize_or_zero();
                format!("{:.2} -z, {:.2} +x, {:.2} up", w.dot(minus_z), w.dot(plus_x), w.y)
            };
            println!("  joint {}: x {:.0}..{:.0} y {:.0}..{:.0} z {:.0}..{:.0}; -y takes the child {}; -z takes it {}", bone_name(j.name),
                     deg(l[0].0), deg(l[0].1), deg(l[1].0), deg(l[1].1), deg(l[2].0), deg(l[2].1), way(Vec3::NEG_Y), way(Vec3::NEG_Z));
        }
    }

    /// BF_RAGDOLL_LOG's line for this frame: the root body's place and speed, the game's bodies'
    /// mean speed and velocity and the highest core (#307: the numbers its takes' per-frame reads
    /// give), the fastest body and spin, the trunk's lowest point over the floor under it (the
    /// root's piece and the chest's), the worst joint gap, the contacts, how many bodies the last
    /// movement check found calm and still, asleep.
    pub fn log_line(&self, who: &str, since: f32) -> String {
        let chest = self.names.iter().position(|&b| b == SPINE2).and_then(|i| self.body_of[i]).map(|(b, _)| b);
        let trunk = [Some(0), chest].into_iter().flatten().map(|i| {
            let b = &self.bodies[i];
            b.points.iter().map(|&(p, r)| b.at(p).y - r).fold(f32::MAX, f32::min) - self.floor_under(b.x)
        }).fold(f32::MAX, f32::min);
        let gap = self.joints.iter().map(|j| {
            let (a, b) = (&self.bodies[j.parent], &self.bodies[j.child]);
            (b.at(j.at_child) - a.at(j.at_parent)).length()
        }).fold(0.0, f32::max);
        let label = |b: &Body| b.parts.first().map_or(String::new(), |p| p.bone.map_or("the node".to_string(), |i| bone_name(self.names[i])));
        let fastest = self.bodies.iter().max_by(|a, b| a.v.length().total_cmp(&b.v.length())).map_or((0.0, String::new()), |b| (b.v.length(), label(b)));
        let spin = self.bodies.iter().max_by(|a, b| a.w.length().total_cmp(&b.w.length())).map_or((0.0, String::new()), |b| (b.w.length(), label(b)));
        let calm = self.bodies.iter().filter(|b| b.state == 2).count();
        let still = self.bodies.iter().filter(|b| b.state == 3).count();
        // (the takes' per-frame reads of the cores, #307: the mean speed of the game's bodies and
        // the highest core, `cores`)
        let cores: Vec<(Vec3, Vec3)> = self.cores().collect();
        if std::env::var("BF_RAGDOLL_CORES").is_ok() {
            for (i, ((p, v), part)) in cores.iter().zip(self.bodies.iter().flat_map(|b| b.parts.iter())).enumerate() {
                println!("  core {i} {}: at {p:.2} v {v:.2}", part.bone.map_or("node".to_string(), |k| bone_name(self.names[k])));
            }
        }
        let mean = cores.iter().map(|c| c.1.length()).sum::<f32>() / cores.len().max(1) as f32;
        let mean_v = cores.iter().map(|c| c.1).sum::<Vec3>() / cores.len().max(1) as f32;
        let top = cores.iter().map(|c| c.0.y).fold(f32::MIN, f32::max);
        format!("ragdoll {who} t {since:.2}: root at {:.2} going {:.2} m/s ({:.2} up), mean core speed {mean:.2} m/s (mean velocity {mean_v:.2}), top core {top:.2}, fastest body {:.2} m/s ({}), fastest spin {:.2} rad/s ({}), trunk {trunk:.3} m over the floor (the floor under the root {:.2}), worst joint gap {:.4} m, {} contacts, {calm} calm and {still} still of {}{}",
                self.root(), self.root_velocity().length(), self.root_velocity().y, fastest.0, fastest.1, spin.0, spin.1, self.floor_under(self.root()), gap, self.contacts.len(),
                self.bodies.len(), if self.asleep { ", asleep" } else { "" })
    }

    /// The bodies and joints for BF_RAGDOLL_DRAW: each body's surface edges and balls (a cross
    /// their size), the root's in red, and each joint's point (a line from its parent body's
    /// centre).
    fn draw(&self, gizmos: &mut Gizmos) {
        for (i, b) in self.bodies.iter().enumerate() {
            let colour = if i == 0 { Color::srgb(1.0, 0.2, 0.2) } else { Color::srgb(0.2, 1.0, 0.4) };
            for &(c, r) in &b.balls {
                for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                    let d = b.q * axis * r.max(0.03);
                    gizmos.line(b.at(c) - d, b.at(c) + d, Color::srgb(1.0, 0.9, 0.2));
                }
            }
            for t in &b.tris {
                let [p, q, r] = t.map(|c| b.at(c));
                gizmos.line(p, q, colour);
                gizmos.line(q, r, colour);
                gizmos.line(r, p, colour);
            }
        }
        for j in &self.joints {
            let a = &self.bodies[j.parent];
            gizmos.line(a.x, a.at(j.at_parent), Color::srgb(0.3, 0.6, 1.0));
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, draw_ragdolls.after(update_player).run_if(in_state(AppState::Playing)))
        // (last: the follow camera and the death camera write the controlled character's visibility)
        .add_systems(Update, hide_vaporised.after(follow_camera).after(super::deathcam::death_cam).run_if(in_state(AppState::Playing)));
}

/// A vaporised body (`Player::vaporised`, a type-3 kill) isn't drawn: FUN_001252b0 takes it out
/// of the world at once for a squad member (character vtable +0xa0) and gives anyone else the
/// removal timer char+0x1a8 = -99, so the object goes at its next update (0x1255be-0x1255f1;
/// #147's leads, #366's take02: a green burst where he stood and no corpse). The demo's stand-in
/// for that removal: the model hidden. The effect and the carrier's blast that follow are
/// play_bio.rs's (#147).
fn hide_vaporised(player: Res<Player>, squad: Res<Squad>, mut vis: Query<&mut Visibility>) {
    for u in std::iter::once(&*player).chain(squad.0.iter()).filter(|u| u.vaporised) {
        if let Some(Ok(mut v)) = u.loaded.as_ref().map(|l| vis.get_mut(l.root)) {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
        }
    }
}

/// BF_RAGDOLL_DRAW=1: every ragdoll's bodies (green: a hit part's surface, yellow: a ball, red:
/// the root's piece) and joints (blue: from the parent body's centre to the joint).
fn draw_ragdolls(player: Res<Player>, squad: Res<Squad>, mut gizmos: Gizmos) {
    if std::env::var("BF_RAGDOLL_DRAW").is_err() {
        return;
    }
    for u in std::iter::once(&*player).chain(squad.0.iter()) {
        if let Some(r) = u.ragdoll.as_ref() {
            r.draw(&mut gizmos);
        }
    }
}

/// The CBT_DEAD handler's two shove requests for a hit that killed `u` (FUN_00115f90 case 0x4e,
/// FUN_000e00b0 at 0x11607a and 0x116124; #307's live read, take01-take10; #366's, which read the
/// records of the other kill paths), to the world's queue `u.shoves`:
///  * the hit's: magnitude 2 x the damage `damage` the hit dealt (the record's +8 after the
///    victim's factors, 0x125600 and FUN_002232d0: the whole of it, not what was left of the hit
///    points), its damage type `kind`, the record's push `push` (+0x54: a weapon's h_e39b994b,
///    a scenery area's `area_push`, 1.0 for a plate's) as the factor, at the point `at` (the
///    record's +0x30: the victim's root body's place) along the hit's way `dir` (+0x24) on the
///    body hit `target` (+0x20). A record that names no body (`Target::None`: a scenery area's, a
///    damage plate's, a bare deal's) keeps it: the request is body-less and the up-kick merges
///    into it (`request`), so the throw is the all-body share alone (see `Target`);
///  * the up-kick: magnitude 1, type 0, factor `UP_KICK`, up, on no body; not when `u` is in the
///    air (nor in the knock-down clip, which the demo doesn't test).
/// The handler asks for them only when the damage record's bit 3 (+0x5c & 8) is set. The record's
/// constructor sets it (FUN_00222f60) and the builders keep it but three: a fall's (FUN_0012b740,
/// 0x12b7f8) and a liquid's (0x2216f1) clear it, and a weapon blast's FUN_0022c4d0 gives each hit
/// the inverse of its hit descriptor's +0x58 bit 3 (0x22c78a-0x22c7a3), which FUN_00224510 copies
/// from its blast's flag 0x10 (0x224604), which FUN_0022bfc0 takes from the weapon type's byte
/// +0x201 (0x22c052): the Damage's h_0e373132, true on the Gas alone, the one whose share is dealt
/// every tick (x dt, FUN_00224770). So a Gas kill asks for nothing (#366's take04: flags 0xf3, no
/// REQUEST, the body collapses where it stood), nor does a fall's or a liquid's; those callers
/// don't call this. A type-3 kill (`BIOREACTIVE`) is vaporised, not ragdolled
/// (`Player::vaporised`): nothing is queued for it.
pub fn death_shoves(u: &mut Player, target: Target, at: Vec3, dir: Vec3, damage: f32, kind: i64, push: f32) {
    if u.vaporised {
        return;
    }
    let hit = Shove { target, point: at, dir, magnitude: 2.0 * damage, kind, factor: push };
    request(&mut u.shoves, hit);
    let up = !u.action.airborne();
    if up {
        request(&mut u.shoves, Shove { target: Target::None, point: u.position, dir: Vec3::Y, magnitude: 1.0, kind: 0, factor: UP_KICK });
    }
    if std::env::var("BF_RAGDOLL_LOG").is_ok() {
        println!("ragdoll {}: death shoves asked: magnitude {:.1} type {kind} factor {push:.1} at {at:.2} along {dir:.2} on {target:?}{}", unit_name(u),
                 hit.magnitude, if up { ", then the up-kick" } else { "" });
    }
}

/// The push a scenery damage area's record carries (FUN_0021ade0 at 0x21b165-0x21b186: +0x54 =
/// ((1 - w) x 0.4 + 0.6) x the area's h_ed582b3c, a float of the data: 2 on the barrels and racks,
/// 0 to 10 over all the levels' areas), the factor of the death's hit request: the world's load factor
/// of FUN_00127c60's shoves (`SHOVE_LOAD` here) times the area's own. #366's take01: the rack's
/// 2 came out 1.750 (w 0.313). Merged with the up-kick's 36 it hardly matters: the request's
/// factor is over 37 either way.
pub fn area_push(push: f32) -> f32 {
    SHOVE_LOAD * push
}

/// A blast's hit on `u` if it's a corpse with a ragdoll, when the blast meets the body: one of
/// its hit parts within the radius that `clear` says the blast sees (the game gathers a character
/// through a hit-part body in its ball with a clear ray from the blast's centre to that body,
/// FUN_002b3970, the same test as the living's). FUN_00224a90 takes the body hit to be the root
/// (0x224e41) and does two things:
///  * the damage goes through the character's damage handler as any hit does, and the handler
///    of a character whose ragdoll is queued or built asks for a shove (0x125853, FUN_000e00b0):
///    magnitude `damage` (what the blast would deal a living body: its record's +8 after the
///    victim's factors), type `kind`, factor 0, the root struck at the root's place, away from the
///    blast's centre `at`. A type of 10 raises the factor to 3 (`shove`), so every body is
///    pushed by min(0.5 x damage x 3, 75): take10's Frag, 44.6, threw the corpse's whole body list
///    at 15.5 m/s (#280 had the root alone);
///  * when the blast's weapon pushes (`push`, its bullet's h_e39b994b, 1 or more), a push of the
///    root by FUN_00224a90's own rule (`Ragdoll::blast`, by the blast's roll `damage_roll`).
#[allow(clippy::too_many_arguments)]
pub fn blast_corpse(u: &mut Player, at: Vec3, radius: f32, damage_roll: f32, push: f32, damage: f32, kind: i64, clear: impl Fn(Vec3) -> bool) {
    if !u.dead {
        return;
    }
    let Some(r) = u.ragdoll.as_mut() else { return };
    if !r.hit_points().any(|p| p.distance(at) <= radius && clear(p)) {
        return;
    }
    let root = r.root();
    if damage > 0.0 {
        let away = (root - at).normalize_or(Vec3::Y);
        request(&mut u.shoves, Shove { target: Target::Root, point: root, dir: away, magnitude: damage, kind, factor: 0.0 });
    }
    if push >= 1.0 {
        if let Some(r) = u.ragdoll.as_mut() {
            r.blast(at, radius, damage_roll);
        }
    }
}

/// The solution of the first `n` rows and columns of `g` x = `rhs` (n up to 3; Gaussian
/// elimination with partial pivoting): zeros where it's singular.
fn solve_small(g: &[[f32; 3]; 3], rhs: &[f32], n: usize) -> Vec<f32> {
    let mut m = [[0.0f32; 4]; 3];
    for r in 0..n {
        m[r][..n].copy_from_slice(&g[r][..n]);
        m[r][3] = rhs[r];
    }
    for c in 0..n {
        let p = (c..n).max_by(|&x, &y| m[x][c].abs().total_cmp(&m[y][c].abs())).unwrap_or(c);
        m.swap(c, p);
        if m[c][c].abs() < 1e-12 {
            return vec![0.0; n];
        }
        for r in 0..n {
            if r != c {
                let f = m[r][c] / m[c][c];
                for k in c..4 {
                    m[r][k] -= f * m[c][k];
                }
            }
        }
    }
    (0..n).map(|r| m[r][3] / m[r][r]).collect()
}

/// Two bodies of a slice at once (`a` and `b` differ).
fn pair(bodies: &mut [Body], a: usize, b: usize) -> (&mut Body, &mut Body) {
    if a < b {
        let (x, y) = bodies.split_at_mut(b);
        (&mut x[a], &mut y[0])
    } else {
        let (x, y) = bodies.split_at_mut(a);
        (&mut y[0], &mut x[b])
    }
}

/// `q` turned by the rotation vector `v` (world).
fn turned(q: Quat, v: Vec3) -> Quat {
    if v.length_squared() < 1e-18 {
        return q;
    }
    (Quat::from_scaled_axis(v) * q).normalize()
}

/// A relative turn's angles for FUN_00113120's ranges: its twist about x, then its swing's (the
/// rest, about an axis across x) parts about y and z, as a turn vector's.
fn angles(r: Quat) -> Vec3 {
    let r = if r.w < 0.0 { -r } else { r };
    let t = Quat::from_xyzw(r.x, 0.0, 0.0, r.w);
    let tl = t.length();
    let (twist, t) = if tl > 1e-6 {
        let t = t / tl;
        (2.0 * t.x.atan2(t.w), t)
    } else {
        (0.0, Quat::IDENTITY)
    };
    let s = r * t.inverse();
    let v = Vec3::new(s.x, s.y, s.z);
    let l = v.length();
    let swing = if l > 1e-9 { v * (2.0 * l.atan2(s.w) / l) } else { v * 2.0 };
    Vec3::new(twist, swing.y, swing.z)
}

/// The turn whose `angles` these are (the tests' poses).
#[cfg(test)]
fn from_angles(a: Vec3) -> Quat {
    Quat::from_scaled_axis(Vec3::new(0.0, a.y, a.z)) * Quat::from_rotation_x(a.x)
}

/// A hit part's contact points: its surface's corners, once each, at most MAX_POINTS (the
/// furthest out along 26 ways round it when it has more).
fn corners(tris: &[[Vec3; 3]]) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = vec![];
    for &c in tris.iter().flatten() {
        if !out.iter().any(|o| o.distance_squared(c) < 1e-6) {
            out.push(c);
        }
    }
    if out.len() <= MAX_POINTS {
        return out;
    }
    let centre = out.iter().sum::<Vec3>() / out.len() as f32;
    let mut kept: Vec<Vec3> = vec![];
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                let way = Vec3::new(x as f32, y as f32, z as f32);
                if way == Vec3::ZERO {
                    continue;
                }
                let best = out.iter().copied().max_by(|a, b| (*a - centre).dot(way).total_cmp(&(*b - centre).dot(way)));
                if let Some(b) = best.filter(|b| !kept.contains(b)) {
                    kept.push(b);
                }
            }
        }
    }
    kept
}

/// The point of triangle `v` nearest `p` (by its regions: corners, edges, face). The driven hummer's body contacts use it too
/// (play_driving.rs `Car::find_contacts`, #555).
pub(super) fn closest_on_triangle(p: Vec3, [a, b, c]: [Vec3; 3]) -> Vec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

/// Where a line (from `o` along `d`) first meets one of `tris`, either side, within `max`
/// (Moller-Trumbore).
fn ray_tris(tris: &[[Vec3; 3]], o: Vec3, d: Vec3, max: f32) -> Option<f32> {
    tris.iter().filter_map(|&[a, b, c]| {
        let (e1, e2) = (b - a, c - a);
        let p = d.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-12 {
            return None;
        }
        let s = o - a;
        let u = s.dot(p) / det;
        let q = s.cross(e1);
        let v = d.dot(q) / det;
        let t = e2.dot(q) / det;
        ((0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && (0.0..=max).contains(&t)).then_some(t)
    }).min_by(|a, b| a.total_cmp(b))
}

/// A bone's name for the log (the Biped's that FUN_00113120 and the hit parts name), else its hash.
fn bone_name(bone: u32) -> String {
    const NAMES: [&str; 31] = ["Bip01", "Bip01 Pelvis", "Bip01 Spine", "Bip01 Spine1", "Bip01 Spine2", "Bip01 Spine3", "Bip01 Neck",
        "Bip01 Neck1", "Bip01 Head", "Bip01 L Clavicle", "Bip01 R Clavicle", "Bip01 L UpperArm", "Bip01 R UpperArm", "Bip01 L Forearm",
        "Bip01 R Forearm", "Bip01 L Hand", "Bip01 R Hand", "Bip01 L Thigh", "Bip01 R Thigh", "Bip01 L Calf", "Bip01 R Calf",
        "Bip01 L Foot", "Bip01 R Foot", "Bip01 L HorseLink", "Bip01 R HorseLink", "Bip01 Tail", "Bip01 Tail1", "Bip01 Tail2",
        "Bip01 L Toe0", "Bip01 R Toe0", "Bip01 Ponytail1"];
    NAMES.iter().find(|n| bf_viewer::bf::hash::h(n) == bone).map_or_else(|| format!("h_{bone:08x}"), |n| n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::hash::h;

    /// FUN_00113120's switch hashes are the Biped names the table gives them.
    #[test]
    fn limit_names() {
        for (name, y) in [("Bip01 L Thigh", (-60.0, 110.0)), ("Bip01 R Calf", (-90.0, 0.0)), ("Bip01 L Forearm", (-100.0, 0.0)),
                          ("Bip01 Spine2", (-45.0, 45.0)), ("Bip01 Head", (-45.0, 45.0)), ("Bip01 R UpperArm", (-40.0, 100.0)),
                          ("Bip01 Neck1", (-15.0, 50.0)), ("Bip01 L HorseLink", (-30.0, 30.0))] {
            let l = joint_limits(h(name)).unwrap_or_else(|| panic!("{name}"));
            assert!((l[1].0.to_degrees() - y.0).abs() < 1e-3 && (l[1].1.to_degrees() - y.1).abs() < 1e-3, "{name}");
        }
        for rigid in ["Bip01", "Bip01 Pelvis", "Bip01 Spine", "Bip01 Neck", "Bip01 L Clavicle"] {
            assert!(joint_limits(h(rigid)).is_none(), "{rigid}");
        }
        assert_eq!(h("Bip01 Spine2"), SPINE2);
    }

    /// `angles` and `from_angles` undo each other within the ranges.
    #[test]
    fn angles_round_trip() {
        for a in [Vec3::new(0.3, -0.5, 0.2), Vec3::new(-0.7, 1.2, -0.3), Vec3::new(0.0, -1.5, 0.0), Vec3::new(0.5, 0.0, 1.0)] {
            let b = angles(from_angles(a));
            assert!((a - b).length() < 1e-4, "{a} {b}");
        }
    }

    /// A box body 0.4 x 0.1 x 0.1 m (its eight corners) at `x`, of `mass` (a limb's inertia).
    fn bar(x: Vec3, mass: f32) -> Body {
        let points = [-0.2f32, 0.2].iter().flat_map(|&a| [-0.05f32, 0.05].iter().flat_map(move |&b| [-0.05f32, 0.05].map(|c| (Vec3::new(a, b, c), 0.0))))
            .collect();
        Body { parts: vec![Part { bone: None, rot: Quat::IDENTITY, pos: Vec3::ZERO, centre: Vec3::ZERO, mass, hit: true }], x, q: Quat::IDENTITY, v: Vec3::ZERO,
               w: Vec3::ZERO, x0: x, q0: Quat::IDENTITY, mass, inv_mass: 1.0 / mass, inv_inertia: 1.0 / (LIMB_INERTIA * mass), points, tris: vec![],
               balls: vec![], reach: 0.21, short: (x, Quat::IDENTITY, 0.0), long: (x, Quat::IDENTITY, 0.0), state: 1 }
    }

    /// A ragdoll of these bodies and joints on the flat fallback floor at height 0 (each body's
    /// movement references where it is set up: `fresh`).
    fn test_ragdoll(bodies: Vec<Body>, joints: Vec<Joint>) -> Ragdoll {
        let mut r = Ragdoll { bodies, joints, body_of: vec![], parent: vec![], local: vec![], frame: Mat4::IDENTITY, root_frame0: Mat4::IDENTITY,
                              posed: vec![], owed: 0.0, floor: 0.0, body: bf_viewer::arena::Body::Thing, contacts: vec![], clock: 0.0,
                              countdown: CHECK_EVERY, asleep: false, through: vec![],
                              age: 0.0, updates: 0, frame_clock: 0.0, names: vec![] };
        fresh(&mut r);
        r
    }

    /// The movement check's references put where each body is now.
    fn fresh(r: &mut Ragdoll) {
        for b in r.bodies.iter_mut() {
            b.short = (b.x, b.q, r.clock);
            b.long = (b.x, b.q, r.clock);
        }
    }

    /// A joint of bars `parent` and `child` lying end to end along x, with these ranges.
    fn bar_joint(parent: usize, child: usize, limits: [(f32, f32); 3]) -> Joint {
        Joint { parent, child, at_parent: Vec3::new(0.2, 0.0, 0.0), at_child: Vec3::new(-0.2, 0.0, 0.0), frame: Quat::IDENTITY, rest: Quat::IDENTITY,
                limits, name: 0 }
    }

    /// A bar sticking out level from a fixed body, held there by its joint's range against
    /// gravity (it may turn up, not down), comes to rest at its stop within a second and is
    /// frozen within the next: the stop's correction doesn't open the joint's point, so the pair
    /// doesn't creep.
    #[test]
    fn rests_at_a_stop() {
        let mut anchor = bar(Vec3::new(-0.2, 5.0, 0.0), LIMB_MASS);
        anchor.inv_mass = 0.0;
        anchor.inv_inertia = 0.0;
        anchor.points.clear();
        let mut arm = bar(Vec3::new(0.2, 5.0, 0.0), LIMB_MASS);
        arm.points.clear();
        // (a turn of the arm about +z lifts its end: 0..1 radian, so gravity holds it at 0)
        let mut r = test_ragdoll(vec![anchor, arm], vec![bar_joint(0, 1, [(0.0, 0.0), (0.0, 0.0), (0.0, 1.0)])]);
        let mut frozen = None;
        for k in 0..132 {
            r.psi();
            if r.asleep && frozen.is_none() {
                frozen = Some(k as f32 * STEP);
            }
            if k == 66 {
                let b = &r.bodies[1];
                assert!(b.w.length() < 0.05 && b.v.length() < 0.02, "still moving after 1 s: v {:?} w {:?}", b.v, b.w);
            }
        }
        let b = &r.bodies[1];
        let tip = b.at(Vec3::new(0.2, 0.0, 0.0));
        assert!((tip.y - 5.0).abs() < 0.01 && b.at(Vec3::new(-0.2, 0.0, 0.0)).distance(Vec3::new(0.0, 5.0, 0.0)) < 0.002, "{tip} {:?}", b.x);
        assert!(frozen.is_some_and(|t| t < 1.5), "frozen at {frozen:?}");
    }

    /// Two joined bodies lying on a flat floor stay put, hold their joint and go to sleep.
    #[test]
    fn rests_on_the_floor() {
        let mut r = test_ragdoll(vec![bar(Vec3::new(0.0, 0.05, 0.0), LIMB_MASS), bar(Vec3::new(0.4, 0.05, 0.0), LIMB_MASS)],
                                 vec![bar_joint(0, 1, [(-1.0, 1.0); 3])]);
        for _ in 0..132 {
            r.psi();
        }
        for b in &r.bodies {
            assert!((b.x.y - 0.05).abs() < 0.005 && b.x.x.abs() < 0.45, "{:?}", b.x);
        }
        assert!(r.asleep);
    }

    /// A placed door's leaf, 0.26 m thick, that shuts on two joined bars lying across its doorway (#725):
    /// each bar has an end in it. Held by it they are thrown about, and lying through it (`set_through`)
    /// they stay where they lay and go to sleep. Let go of again (`set_through` off: it's out of the leaf),
    /// one pushed at the leaf is stopped by it.
    #[test]
    fn a_leaf_that_shuts_on_a_body_leaves_it_be() {
        // (the leaf: x -0.13 to 0.13, 4 m wide and 3 high)
        let leaf = (Vec3::new(-0.13, 0.0, -2.0), Vec3::new(0.13, 3.0, 2.0));
        let c = |i: usize| Vec3::new(if i & 1 == 0 { leaf.0.x } else { leaf.1.x }, if i & 2 == 0 { leaf.0.y } else { leaf.1.y }, if i & 4 == 0 { leaf.0.z } else { leaf.1.z });
        let shut = [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]].iter()
            .flat_map(|q| [([c(q[0]), c(q[1]), c(q[2])], 0u8), ([c(q[0]), c(q[2]), c(q[3])], 0)]).collect();
        let (arena, _, flags) = world::Arena::flat(0.0).with_door(&bf_viewer::arena::DoorTris { shut, ..default() }, Mat4::IDENTITY);
        let lying = || test_ragdoll(vec![bar(Vec3::new(-0.25, 0.05, 0.0), LIMB_MASS), bar(Vec3::new(0.15, 0.05, 0.0), LIMB_MASS)], vec![bar_joint(0, 1, [(-1.0, 1.0); 3])]);
        // the most either bar moves in 2 s
        let moved = |r: &mut Ragdoll| {
            let from: Vec<Vec3> = r.bodies.iter().map(|b| b.x).collect();
            (0..132).map(|_| {
                r.psi_in(Some(&arena));
                r.bodies.iter().zip(&from).map(|(b, f)| b.x.distance(*f)).fold(0.0, f32::max)
            }).fold(0.0, f32::max)
        };
        // (open: they lie still; shut round them and holding them: they don't)
        arena.set_door_open(flags[0], true);
        let mut r = lying();
        assert!(moved(&mut r) < 0.005 && r.asleep);
        arena.set_door_open(flags[0], false);
        let mut r = lying();
        assert!(moved(&mut r) > 0.1);
        let mut r = lying();
        assert!(r.is_in(&Mat4::IDENTITY, leaf) && !r.is_in(&Mat4::from_translation(Vec3::Z * 2.5), leaf));
        r.set_through(flags[0], true);
        assert!(r.lies_through(flags[0]) && !r.lies_through(flags[1]));
        assert!(moved(&mut r) < 0.005 && r.asleep, "{:?}", r.bodies[0].x);
        r.set_through(flags[0], false);
        assert!(!r.lies_through(flags[0]));
        // (out of the leaf, and flung at it)
        let mut flung = bar(Vec3::new(-0.6, 1.0, 0.0), LIMB_MASS);
        flung.v = Vec3::new(5.0, 0.0, 0.0);
        let mut r = test_ragdoll(vec![flung], vec![]);
        assert!(!r.is_in(&Mat4::IDENTITY, leaf));
        for _ in 0..132 {
            r.psi_in(Some(&arena));
            assert!(r.bodies[0].x.x < -0.1, "{:?}", r.bodies[0].x);
        }
    }

    /// Carried along by a ship that climbs and turns (#1043), a ragdoll falls, slides and comes to rest in her as its twin does in one that stands: each frame
    /// its bodies are where the twin's are in the ship's frame, its bones are posed alike under the model's root, one with a body, one that hangs from it and a
    /// root without one, and the model's root is where the ship has it. Asleep by the end, it is still carried.
    #[test]
    fn a_carried_body_falls_as_in_a_ship_that_stands() {
        let made = || {
            let mut r = test_ragdoll(vec![bar(Vec3::new(0.0, 1.5, 0.0), ROOT_MASS), bar(Vec3::new(0.4, 1.5, 0.0), LIMB_MASS)], vec![bar_joint(0, 1, [(-0.4, 0.4); 3])]);
            r.bodies[1].v = Vec3::new(1.0, 0.0, 2.0);
            (r.body_of, r.parent) = (vec![Some((0, 0)), None, None], vec![None, Some(0), None]);
            r.local = [Vec3::ZERO, Vec3::Y * 0.5, Vec3::X * 0.3].map(Mat4::from_translation).to_vec();
            (r.posed, r.frame, r.root_frame0) = (vec![Mat4::IDENTITY; 3], Mat4::from_translation(Vec3::Y * 1.4), r.bodies[0].frame());
            r
        };
        let (mut stands, mut flies) = (made(), made());
        // (the ship's frame at a time: she turns about a place 7 m off, goes along and climbs, level, as the floor under a test's ragdoll is)
        let ship = |t: f32| Transform::from_xyz(-6.0 + 9.0 * t, 1.3 * t, 4.0 - 3.0 * t).with_rotation(Quat::from_rotation_y(0.6 * t));
        let (start, dt) = (ship(0.0), 1.0 / 60.0);
        for k in 0..900 {
            let (was, now) = (ship(k as f32 * dt), ship((k + 1) as f32 * dt));
            stands.step(dt);
            flies.step(dt);
            let pose = flies.local_pose();
            let root = flies.carry(now.rotation * was.rotation.inverse(), |p| now.transform_point(was.compute_affine().inverse().transform_point3(p)));
            let back = |p: Vec3| start.transform_point(now.compute_affine().inverse().transform_point3(p));
            for (i, (a, b)) in stands.bodies.iter().zip(&flies.bodies).enumerate() {
                let (apart, turned) = (a.x.distance(back(b.x)), a.q.angle_between(start.rotation * now.rotation.inverse() * b.q));
                assert!(apart < 0.02 && turned < 0.05, "frame {k}, body {i}: {apart} m and {turned} rad from the twin's");
            }
            for (i, ((q, t), (q0, t0))) in flies.local_pose().into_iter().zip(pose).enumerate() {
                assert!(q.angle_between(q0) < 2e-3 && t.distance(t0) < 2e-3, "frame {k}, bone {i}: {t} under its root, {t0} before");
            }
            assert!(back(root.translation).distance(Vec3::Y * 1.4) < 0.01, "frame {k}: its root at {} of the ship", back(root.translation));
        }
        assert!(stands.asleep && flies.asleep, "both at rest");
    }

    /// A body sliding on the floor stops within a few centimetres (friction 4: 39 m/s^2).
    #[test]
    fn slides_to_a_stop() {
        let mut b = bar(Vec3::new(0.0, 0.05, 0.0), LIMB_MASS);
        b.v = Vec3::new(2.0, 0.0, 0.0);
        let mut r = test_ragdoll(vec![b], vec![]);
        for _ in 0..66 {
            r.psi();
        }
        let b = &r.bodies[0];
        assert!(b.x.x > 0.02 && b.x.x < 0.15 && b.v.length() < 0.01 && b.q.angle_between(Quat::IDENTITY) < 0.05, "{:?} {:?} {:?}", b.x, b.v, b.q);
    }

    /// A body lying on the floor set spinning about the vertical stops within a second: friction 4
    /// at its corners holds it.
    #[test]
    fn spin_stops() {
        let mut b = bar(Vec3::new(0.0, 0.05, 0.0), LIMB_MASS);
        b.w = Vec3::new(0.0, 3.0, 0.0);
        let mut r = test_ragdoll(vec![b], vec![]);
        for _ in 0..66 {
            r.psi();
        }
        let b = &r.bodies[0];
        assert!(b.w.length() < 0.05 && b.v.length() < 0.01, "{:?} {:?}", b.w, b.v);
    }

    /// Ipion's movement check (FUN_002bb980, FUN_002be350): a body that doesn't move is frozen at
    /// the second check (calm at the first, still once calm for more than 0.3 s); one that creeps
    /// 6 mm a check (more than 1 cm every second check, so never calm) is frozen once 4 s have
    /// passed within 10 cm; one going 2 cm a check never is.
    #[test]
    fn movement_check_rules() {
        let frozen_at = |step: f32| {
            let mut r = test_ragdoll(vec![bar(Vec3::new(0.0, 0.05, 0.0), LIMB_MASS)], vec![]);
            (1..60).find_map(|k| {
                r.clock = k as f32 * CHECK_EVERY as f32 * STEP;
                r.bodies[0].x.x += step;
                r.movement_check();
                r.asleep.then_some(r.clock)
            })
        };
        let t = frozen_at(0.0).expect("a still body is frozen");
        assert!((0.5..0.6).contains(&t), "still: frozen at {t}");
        let t = frozen_at(0.006).expect("a creeping body is frozen");
        assert!((4.0..4.6).contains(&t), "creeping: frozen at {t}");
        assert_eq!(frozen_at(0.02), None, "a moving body is frozen");
    }

    /// A body hanging in a corner of its ranges (its twist and side bend at their stops, pressed
    /// there by gravity) may slide along the stops to where it hangs lowest, but the stops make no
    /// energy (its energy falls every step, the damping's) and it comes to rest and is frozen.
    /// (The first stop correction, which rebuilt the turn from the clamped angles, made energy
    /// here and kept such a body creeping.)
    #[test]
    fn slides_along_its_stops() {
        let mut anchor = bar(Vec3::new(0.0, 5.0, 0.0), LIMB_MASS);
        anchor.inv_mass = 0.0;
        anchor.inv_inertia = 0.0;
        anchor.points.clear();
        let corner = from_angles(Vec3::new(0.5, 0.0, 0.5));
        let r0 = Vec3::new(-0.1, -0.1, 0.1);
        let mut head = bar(Vec3::ZERO, LIMB_MASS);
        head.points.clear();
        head.q = corner;
        head.x = Vec3::new(0.0, 5.0, 0.0) + corner * r0;
        let joint = Joint { parent: 0, child: 1, at_parent: Vec3::ZERO, at_child: -r0, frame: Quat::IDENTITY, rest: Quat::IDENTITY,
                            limits: [(-0.5, 0.5), (-1.0, 1.0), (-0.5, 0.5)], name: 0 };
        let mut r = test_ragdoll(vec![anchor, head], vec![joint]);
        let energy = |r: &Ragdoll| {
            let b = &r.bodies[1];
            0.5 * b.mass * b.v.length_squared() + 0.5 / b.inv_inertia * b.w.length_squared() + b.mass * GRAVITY * b.x.y
        };
        let mut last = energy(&r);
        let mut frozen = None;
        for k in 0..(66 * 12) {
            r.psi();
            let e = energy(&r);
            assert!(e <= last + 1e-4, "energy made at step {k}: {last} -> {e}");
            last = e;
            if r.asleep {
                frozen = Some(k as f32 * STEP);
                break;
            }
        }
        assert!(frozen.is_some(), "never frozen: {:?} {:?}", r.bodies[1].w, r.bodies[1].v);
    }

    /// A bar hung from a fixed point by one end swings with the period its mass and inertia give
    /// (2 pi sqrt((I + m r^2) / (m g r)): 2.42 s for the game's limb, I 1.125, m 4.5, r 0.2), so the
    /// solver adds no stiffness or drag of its own to a joint.
    #[test]
    fn pendulum_period() {
        let mut anchor = bar(Vec3::new(0.0, 5.0, 0.0), LIMB_MASS);
        anchor.inv_mass = 0.0;
        anchor.inv_inertia = 0.0;
        anchor.points.clear();
        let mut hung = bar(Vec3::new(0.0, 5.0 - 0.2, 0.0), LIMB_MASS);
        hung.points.clear();
        // (a swing of about 33 degrees about z, the bar pointing down from the anchor)
        let joint = Joint { parent: 0, child: 1, at_parent: Vec3::ZERO, at_child: Vec3::new(0.0, 0.2, 0.0), frame: Quat::IDENTITY, rest: Quat::IDENTITY,
                            limits: [(-3.0, 3.0); 3], name: 0 };
        let mut r = test_ragdoll(vec![anchor, hung], vec![joint]);
        r.bodies[1].w = Vec3::new(0.0, 0.0, 1.5);
        r.bodies[1].v = Vec3::new(1.5 * 0.2, 0.0, 0.0);
        // (no movement check: a swing that keeps within 0.1 m of where it was for 4 s counts as
        // still, LONG_MOVE, and this one would be frozen before its second period)
        r.countdown = u32::MAX;
        // the times the bar passes the bottom going the first way
        let mut crossings = vec![];
        let mut was = r.bodies[1].x.x;
        for k in 0..400 {
            r.psi();
            let x = r.bodies[1].x.x;
            if was < 0.0 && x >= 0.0 {
                crossings.push(k as f32 * STEP);
            }
            was = x;
        }
        assert!(crossings.len() >= 2, "{crossings:?}");
        let period = crossings[1] - crossings[0];
        assert!((period - 2.42).abs() < 0.1, "period {period}");
    }

    /// A body tipped onto an edge rocks with ever less energy (no bounce feeds it: its edges
    /// leave the floor at RESTITUTION of the speed they met it at), and is asleep within 6 s. (Its
    /// isotropic inertia, the game's 1.125 kg m^2 on a 0.1 m bar, is a flywheel's: an edge's knock
    /// takes little of its spin, so damping and the rest test end it.)
    #[test]
    fn rocking_dies_down() {
        let mut b = bar(Vec3::new(0.0, 0.1, 0.0), LIMB_MASS);
        b.q = Quat::from_rotation_x(0.6);
        b.w = Vec3::new(2.0, 0.0, 0.5);
        let mut r = test_ragdoll(vec![b], vec![]);
        let energy = |r: &Ragdoll| {
            let b = &r.bodies[0];
            0.5 * b.mass * b.v.length_squared() + 0.5 / b.inv_inertia * b.w.length_squared() + b.mass * GRAVITY * b.x.y
        };
        let mut last = energy(&r);
        for second in 0..6 {
            for _ in 0..66 {
                r.psi();
            }
            let e = energy(&r);
            assert!(r.asleep || e < last, "energy {e} after {} s, was {last}", second + 1);
            last = e;
        }
        assert!(r.asleep, "{:?} {:?}", r.bodies[0].w, r.bodies[0].v);
    }

    /// A shove request at the origin on `target` (the bar tests: the first part of the first body
    /// is the root).
    fn shove_of(target: Target, magnitude: f32, kind: i64, factor: f32, dir: Vec3) -> Shove {
        Shove { target, point: Vec3::ZERO, dir, magnitude, kind, factor }
    }

    /// FUN_000e00b0: a kill's two requests stay two entries (the up-kick's body, none, differs
    /// and is nowhere near five times the hit's), the hit's body keeps its place; a second request
    /// for the same body is blended into its entry (magnitudes and factors summed, point and way
    /// moved by the new one's share, the type of the larger); a request for another body replaces
    /// an entry only when it is at least five times its magnitude and its factor (exactly five
    /// times replaces it: the game's `old x 5 > new` skips an entry, 0xe010c-0xe012e).
    #[test]
    fn requests_merge_as_the_game_does() {
        let hit = Shove { point: Vec3::new(0.0, 1.0, 0.0), ..shove_of(Target::Bone(7), 80.0, 1, 4.0, Vec3::Z) };
        let up = shove_of(Target::None, 1.0, 0, UP_KICK, Vec3::Y);
        let mut q = vec![];
        request(&mut q, hit);
        request(&mut q, up);
        assert_eq!(q.len(), 2);
        assert_eq!(q[0].target, Target::Bone(7));
        assert_eq!(q[1].target, Target::None);
        // the same body again: 20 more of a blast's type 10, along x, at the origin
        let more = shove_of(Target::Bone(7), 20.0, 10, 4.0, Vec3::X);
        request(&mut q, more);
        assert_eq!(q.len(), 2);
        assert!((q[0].magnitude - 100.0).abs() < 1e-4 && (q[0].factor - 8.0).abs() < 1e-4, "{:?}", q[0]);
        assert_eq!(q[0].kind, 1, "the larger's type");
        // (a share of 20 / 100 of the way: the point's y 1 -> 0.8, the way z 1 -> 0.8 and x 0 -> 0.2)
        assert!((q[0].point.y - 0.8).abs() < 1e-4 && (q[0].dir.x - 0.2).abs() < 1e-4 && (q[0].dir.z - 0.8).abs() < 1e-4, "{:?}", q[0]);
        // a request for the root, over 5x the hit's magnitude and factor in both: replaces it...
        let mut q = vec![hit];
        request(&mut q, shove_of(Target::Root, 401.0, 10, 20.1, Vec3::X));
        assert_eq!(q.len(), 1);
        assert_eq!(q[0].target, Target::Root);
        // ... and so does exactly 5x in both (the game replaces at old x 5 <= new)...
        let mut q = vec![hit];
        request(&mut q, shove_of(Target::Root, 400.0, 10, 20.0, Vec3::X));
        assert_eq!(q.len(), 1);
        assert_eq!(q[0].target, Target::Root);
        // ... but not under 5x in either one: it becomes a second entry
        let mut q = vec![hit];
        request(&mut q, shove_of(Target::Root, 401.0, 10, 19.9, Vec3::X));
        assert_eq!(q.len(), 2);
        let mut q = vec![hit];
        request(&mut q, shove_of(Target::Root, 399.9, 10, 20.1, Vec3::X));
        assert_eq!(q.len(), 2);
    }

    /// A kill whose record names no body (#366: a scenery area's, a damage plate's, a bare deal's;
    /// FUN_00115d50's store of char+0x500 writes the 0 the ragdoll hasn't been built to change)
    /// asks for a body-less hit request, and the up-kick merges into it (0 == 0): ONE entry of
    /// magnitude 2m + 1, factor f + 36, its way moved 1 / (2m + 1) toward up; a kill that names a
    /// part keeps its two entries. Take01's rack kill (#366: 2 x 7.85 = 15.7, type 10, factor
    /// 1.75, way (-0.029, 0.320, 0.947)) came out as one request of 16.705, 37.75, (-0.027, 0.360,
    /// 0.890).
    #[test]
    fn a_kill_with_no_body_merges_with_the_up_kick() {
        let mut none = Player::new(0);
        death_shoves(&mut none, Target::None, Vec3::ZERO, Vec3::new(-0.029, 0.320, 0.947), 7.85, 10, 1.75);
        assert_eq!(none.shoves.len(), 1, "{:?}", none.shoves);
        let s = none.shoves[0];
        assert_eq!(s.target, Target::None);
        assert!((s.magnitude - 16.7).abs() < 1e-3 && (s.factor - 37.75).abs() < 1e-3 && s.kind == 10, "{s:?}");
        assert!((s.dir - Vec3::new(-0.027, 0.360, 0.890)).length() < 2e-3, "{:?}", s.dir);
        let mut part = Player::new(0);
        death_shoves(&mut part, Target::Bone(7), Vec3::ZERO, Vec3::X, 40.0, 1, 4.0);
        assert_eq!((part.shoves[0].target, part.shoves[1].target), (Target::Bone(7), Target::None));
        // a weapon hit the demo found no part for stands in with the root (`Target::from`)
        assert_eq!(Target::from(None), Target::Root);
        assert_eq!(Target::from(Some(7)), Target::Bone(7));
    }

    /// The merged body-less request throws every body alike (FUN_00127c60 returns after its loop
    /// for body 0): min(0.5 x 16.7 x 37.75, 75) x L, no part's extra share. A plate's kill (a zero
    /// way: FUN_001f8510) merges to straight up.
    #[test]
    fn a_body_less_request_gives_every_body_the_same() {
        let mut area = Player::new(0);
        death_shoves(&mut area, Target::None, Vec3::ZERO, Vec3::Z, 7.85, 10, 1.75);
        let mut r = bars(3, 0.0);
        assert!(r.shove(&area.shoves[0]));
        let way = area.shoves[0].dir.normalize();
        assert!(way.y > 0.0 && way.z > 0.99, "tilted a little toward up: {way}");
        for b in &r.bodies {
            assert!((b.v - way * (75.0 * SHOVE_LOAD / LIMB_MASS)).length() < 1e-3, "{:?}", b.v);
        }
        // a plate: 20 HP/s x 0.6 for a frame of 1/30 s is 0.4 HP: 2 x 0.4 + 1 = 1.8, factor 37
        let mut plate = Player::new(0);
        death_shoves(&mut plate, Target::None, Vec3::ZERO, Vec3::ZERO, 0.4, 5, 1.0);
        assert_eq!(plate.shoves.len(), 1);
        let s = plate.shoves[0];
        assert!((s.magnitude - 1.8).abs() < 1e-4 && (s.factor - 37.0).abs() < 1e-4 && s.dir.x == 0.0 && s.dir.z == 0.0 && s.dir.y > 0.0, "{s:?}");
        let mut r = bars(2, 0.0);
        assert!(r.shove(&s));
        for b in &r.bodies {
            assert!((b.v.y - 0.5 * 1.8 * 37.0 * SHOVE_LOAD / LIMB_MASS).abs() < 1e-3 && b.v.x == 0.0 && b.v.z == 0.0, "{:?}", b.v);
        }
    }

    /// A vaporised body (a type-3 kill, `Player::vaporised`) has no ragdoll queued and asks for
    /// nothing; the area's push is the world's load times the data's.
    #[test]
    fn a_vaporised_body_asks_for_nothing() {
        let mut u = Player::new(0);
        u.vaporised = true;
        death_shoves(&mut u, Target::None, Vec3::ZERO, Vec3::X, 11.2, BIOREACTIVE, area_push(2.0));
        assert!(u.shoves.is_empty());
        assert!((area_push(2.0) - 2.0 * SHOVE_LOAD).abs() < 1e-6);
    }

    /// Bars of the game's limb mass in a row, unjoined, `v` the first one's speed along x: a ragdoll
    /// for the shove tests (its root is the first bar's part).
    fn bars(n: usize, v: f32) -> Ragdoll {
        let mut bodies: Vec<Body> = (0..n).map(|k| bar(Vec3::new(0.0, 5.0 + k as f32, 0.0), LIMB_MASS)).collect();
        bodies[0].v = Vec3::new(v, 0.0, 0.0);
        test_ragdoll(bodies, vec![])
    }

    /// FUN_00127c60: every body but the one struck takes min(0.5 x magnitude x factor, 75) x L
    /// N s, the one struck min(8 x magnitude x factor, 300) x L more at its point; type 10 raises a
    /// factor under 3 to 3; a factor under 1 pushes only the one struck.
    #[test]
    fn a_shove_gives_each_body_its_share() {
        // the up-kick (magnitude 1 x factor 36): 18 L on each body, none struck
        let mut r = bars(3, 0.0);
        assert!(r.shove(&shove_of(Target::None, 1.0, 0, UP_KICK, Vec3::Y)));
        for b in &r.bodies {
            assert!((b.v.y - 18.0 * SHOVE_LOAD / LIMB_MASS).abs() < 1e-4, "{:?}", b.v);
        }
        // a rifle kill (80 x 4) on the root: every other body the 75 cap, the root that and 300 more
        let mut r = bars(3, 0.0);
        assert!(r.shove(&shove_of(Target::Root, 80.0, 1, 4.0, Vec3::X)));
        assert!((r.bodies[1].v.x - 75.0 * SHOVE_LOAD / LIMB_MASS).abs() < 1e-3);
        assert!((r.bodies[0].v.x - (75.0 + 300.0) * SHOVE_LOAD / LIMB_MASS).abs() < 1e-3, "{:?}", r.bodies[0].v);
        // a blast's factor 0 on a corpse (44.6, type 10) is a 3: 0.5 x 44.6 x 3 = 66.9 on the others,
        // and 300 (the cap of 8 x 44.6 x 3) more on the struck
        let mut r = bars(3, 0.0);
        assert!(r.shove(&shove_of(Target::Root, 44.6, 10, 0.0, Vec3::X)));
        assert!((r.bodies[2].v.x - 66.9 * SHOVE_LOAD / LIMB_MASS).abs() < 1e-3, "{:?}", r.bodies[2].v);
        assert!((r.bodies[0].v.x - (66.9 + 300.0) * SHOVE_LOAD / LIMB_MASS).abs() < 1e-3);
        // a blast of type 1 with factor 0 pushes the one struck alone, 8 x magnitude
        let mut r = bars(3, 0.0);
        assert!(r.shove(&shove_of(Target::Root, 10.0, 1, 0.0, Vec3::X)));
        assert!(r.bodies[1].v.length() < 1e-6 && (r.bodies[0].v.x - 80.0 * SHOVE_LOAD / LIMB_MASS).abs() < 1e-3);
    }

    /// The gate: no shove while the root core's speed SQUARED is over 100 (FUN_0010ff10 returns
    /// x^2 + y^2 + z^2), so 10 m/s lets one through and 10.1 doesn't, and a shove with no magnitude
    /// or no way does nothing.
    #[test]
    fn a_shove_waits_for_a_slow_root() {
        let up = shove_of(Target::None, 1.0, 0, UP_KICK, Vec3::Y);
        let mut slow = bars(2, 10.0);
        assert!(slow.shove(&up) && slow.bodies[1].v.y > 3.0);
        let mut fast = bars(2, 10.1);
        assert!(!fast.shove(&up) && fast.bodies[1].v == Vec3::ZERO);
        assert!(!bars(2, 0.0).shove(&shove_of(Target::None, 0.0, 0, 36.0, Vec3::Y)));
        assert!(!bars(2, 0.0).shove(&shove_of(Target::None, 1.0, 0, 36.0, Vec3::ZERO)));
    }

    /// FUN_000d9a20's walk: nothing for a ragdoll's first update, then one request a world update,
    /// the hit's first; a request the gate refuses is dropped, not retried (take01-02: a hard
    /// throw loses its up-kick), and one that lands with a factor of 0 lets the walk go on.
    #[test]
    fn the_queue_is_walked_a_frame_at_a_time() {
        let hit = shove_of(Target::Root, 80.0, 1, 4.0, Vec3::X);
        let up = shove_of(Target::None, 1.0, 0, UP_KICK, Vec3::Y);
        let mut r = bars(3, 0.0);
        let mut q = vec![hit, up];
        r.walk(&mut q, GAME_FRAME);
        assert_eq!(q.len(), 2, "the first update walks nothing");
        r.walk(&mut q, GAME_FRAME);
        assert_eq!(q.len(), 1, "the hit lands the second update");
        assert!(r.bodies[1].v.x > 10.0);
        // (the root is over 10 m/s now, the up-kick is refused and dropped)
        r.walk(&mut q, GAME_FRAME);
        assert!(q.is_empty() && r.bodies[1].v.y == 0.0, "{:?}", r.bodies[1].v);
        // a weak hit leaves the root slow: the up-kick lands the update after it
        let mut r = bars(3, 0.0);
        let mut q = vec![shove_of(Target::Root, 1.0, 1, 4.0, Vec3::X), up];
        r.walk(&mut q, 2.0 * GAME_FRAME + 0.001);
        assert_eq!(q.len(), 1);
        r.walk(&mut q, GAME_FRAME);
        assert!(q.is_empty() && r.bodies[1].v.y > 3.0, "{:?}", r.bodies[1].v);
        // a factor of 0 lands and the walk goes on to the next request in the same update
        let mut r = bars(3, 0.0);
        let mut q = vec![shove_of(Target::Root, 5.0, 1, 0.0, Vec3::X), up];
        r.walk(&mut q, 2.0 * GAME_FRAME + 0.001);
        assert!(q.is_empty() && r.bodies[1].v.y > 3.0);
    }

    /// A chain of four bodies dropped onto the floor with their joints at a limit comes to rest
    /// where it lands: no creep along the floor once down, asleep within 3 s.
    #[test]
    fn chain_settles() {
        let bodies = (0..4).map(|k| bar(Vec3::new(0.4 * k as f32, 0.6, 0.0), LIMB_MASS)).collect();
        // each joint may bend 0..60 degrees about z (down) and nothing else: the chain lands bent
        let limits = [(0.0, 0.0), (0.0, 0.0), (-1.05, 0.0)];
        let mut r = test_ragdoll(bodies, (0..3).map(|k| bar_joint(k, k + 1, limits)).collect());
        for b in r.bodies.iter_mut() {
            b.w = Vec3::new(0.0, 0.0, -1.5);
        }
        for _ in 0..66 {
            r.psi();
        }
        let landed: Vec<Vec3> = r.bodies.iter().map(|b| b.x).collect();
        for _ in 0..132 {
            r.psi();
        }
        for (b, l) in r.bodies.iter().zip(&landed) {
            assert!(b.x.distance(*l) < 0.03, "crept from {l} to {}", b.x);
        }
        assert!(r.asleep, "still moving after 3 s");
    }
}
