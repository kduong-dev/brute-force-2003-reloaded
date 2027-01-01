//! Vehicles (#668, under the vehicles epic #552): the riders sit in the hummer where they can be seen. #561 put the squad's mates and a
//! friendly NPC in the hummer's three passengers' seats, standing and hidden; this draws them there, sat or kneeling, and throws them out
//! when the hummer rolls over.
//!
//! **What the real game does: nothing like it.** Its AI never rides anything (play_vehicle_riders.rs's notes), and no motion set has a
//! sitting MOTION or clip: none of the 109 `ms_*.xml` files' MOTION scripts names a sit, a seat, a ride, a chair or a bench
//! (todo/668-seated-riders/leads.md §1-§2). The hummer has no seat either: its cab is an empty box, its bed a floor between two side boxes
//! over the wheel wells (leads.md §3). **So every rule here is Reloaded's own**: the product owner's decisions of 2026-12-10 on the ticket,
//! the pose the leads built for them (leads.md §5), and since #984 the cab's seats (play_vehicle_cab.rs), on which its two sit:
//!  - **Who is drawn how** (`Posture`, made with the model: play.rs `spawn_unit`): a character with the Biped's plantigrade legs (`Bip01
//!    L/R Thigh`, `Calf` and `Foot`: the squad's four, the Confed marines, Kingman, a follower) **sits**; one with the digitigrade legs (a
//!    `Bip01 L/R HorseLink` bone, the Shrikes': the seated pose's two-bone bend doesn't fit a third segment) **kneels** in the bed in the game's
//!    own kneel, its crouch idle (`Sc_w1_rp_crouch_idle`), and sits in the cab, whose seats leave no floor to kneel on (its legs bent to the
//!    hock, the third segment and the foot as they stand); the hunter lord, the hounds and the Shadoon (`HIDDEN_SETS`, by their motion
//!    sets), and any model with neither leg, **stay hidden** (#561's state), but for the hunter lord at a chopper's sticks (`PILOT_SETS`,
//!    #985), where he sits as a Shrike does in the cab.
//!  - **The driver** is drawn at the wheel (#984: the cab's windows are see-through, and it was empty), his model alone: his place stays the
//!    one he is parked at beside the hummer (play_vehicles.rs `parks`), where the squad follows him and the triggers find him. **So is the pilot
//!    of a chopper** at its sticks (#985, play_cockpit.rs `seat_pilot`), who may be hundreds of metres away from it. What hits either of them
//!    finds him in his seat, as it finds a rider (`root`, play_vehicles.rs `met`: the product owner's decision of 2027-01-01).
//!  - **The seats** (play_vehicle_ai.rs `seat_local`): the cab's two face the hummer's front, on the seats its interior has; the bed's two
//!    are on its side boxes, facing the middle line, troop-truck style, the feet on the bed's floor between the boxes. A kneeler kneels on
//!    the bed's floor `BED_KNEEL_SIDE` from the middle line, facing the front. The transport's four cabin chairs face the cabin's middle
//!    (#973, play_chopper_board.rs `CHAIRS`, `facing` turning the model to each) but the pilot's, which faces the front.
//!  - **The pose on a chair** (`on_chair`: the cab's two seats, the pilot's and the transport's cabin chairs, #973) is play_vehicle_cab_pose.rs's: upright, the feet on the
//!    floor, the driver's hands on the wheel, the passenger's on its thighs and the pilot's on his sticks, each body measured so its head and
//!    knees are clear of the roof, the wheel and the dashboard. None of their guns is drawn there (`guns_away`: a rifle on a back is through
//!    the seat's, one in the hand in the dashboard); the passenger's are as it leans out of its window. Leant out it is where and as #679 had
//!    it, whatever its seat (`at_window`, `lean_out`); on the way it goes over from the one pose to the other (`between`).
//!  - **The bed's pose** (`pose`, in play.rs `step_player` after the face): the rider's own idle as play.rs picks it, with the gun down while
//!    it doesn't aim (the calm idle's arms: the ready idle aims the two bed riders' guns at each other across the bed, leads.md §5; since
//!    #679 a rider aims at what it fires at, its gun up and its upper body turned to it, `turn_hips` and `aim_limits` in the bed, and the
//!    front passenger leans out of its window, `lean_step`, `lean_pose`: play_vehicle_gunners.rs), and each leg bent by a
//!    two-bone IK (play_reach.rs `two_bone`, the hands' reach's) so its ankle is `FEET_AHEAD` ahead of its hip, half `SPLAY` out to its
//!    side, at the seat's floor plus the ankle's height over the sole in the standing idle (`Leg::sole`), the knee bent up and forward,
//!    the foot kept as the pose turned it (flat, as it stands). A kneeler plays its kneel (`before_step`: crouched at once, no
//!    stand-to-crouch), lifted by its own clip's lift as a kneel on foot is (play.rs `clip_lift`).
//!  - **The root** (`place`, from play_vehicle_riders.rs `seat` after the drive; for the transport's cabin chairs, play_chopper_board.rs
//!    `chair_seats` after the flight): the model takes the hummer's whole turn
//!    (`Vehicle::place`), not only its heading, so a seated body pitches and rolls with it over bumps and turns: a sitter's root is put so
//!    its posed pelvis bone is on the seat's hips point, turned to face the seat's way; a kneeler's so its floor (play.rs `GROUND` less
//!    the lift) is on the kneel's point. Its place (`Player::position`) is the seat's hips for a sitter, as #561 had it (so the shots
//!    aimed at the seat meet its body, play.rs `ray_body`), the kneel's point for a kneeler, and its heading the way it faces.
//!  - **Where it is seen and struck**: the AI aims at its posed pelvis and head (`points`, play_vehicle_ai.rs `watch`), and a shot
//!    that meets it finds its part on the body as drawn (play_damage.rs `model_root`, `root` here: `struck_bone` and the head's node,
//!    play_reticle.rs `head_point`). A hit starts no stun or knock-down in a seat (play_enemies.rs `damaged`: the clip would throw the
//!    body about with its pelvis pinned to the seat), as a mate's dodge isn't played there, and a friendly NPC's own motions are dropped
//!    as it boards (`boarded`).
//!  - **Getting in and out stay instant** (#561): the first seated step starts the pose with no blend from what it was doing
//!    (`boarded`); a body out of its seat stands at its door spot at once (play_vehicle_riders.rs `get_out`), its seat forgotten, drawn
//!    in that frame in the pose its last step drew before its legs were bent (`stand_up`: its idle). One dead in its seat still falls
//!    at a door, from its feet (#561: its ragdoll built there from that pose), and its guns leave its hands there, the frame after
//!    (play.rs `update_weapons`).
//!  - **Overturned** (`overturned`): once the hummer's up is `THROWN_TILT` degrees or more from the world's (the product owner's "past
//!    about 90 degrees": #635's flip, a roll), every rider is **thrown out** (play_vehicle_riders.rs `seat`): set down at its door spot as
//!    a ride's end sets it down, it goes limp there (`Thrown`: a ragdoll, play_ragdoll.rs, started at the hummer's speed at its seat and
//!    `THROW_OUT` away from the hull) for `DOWN_TIME`, then gets up where it lies over `GET_UP_TIME` (its lying pose blended into its
//!    idle: the demo's knock-down before #471 did this). Meanwhile it doesn't think, step, meet others or stand on a floor, isn't a
//!    target, a shot passes it (play.rs `ray_body`), and its controls are off (play_script.rs `blocks_input`); no hit starts a reaction,
//!    no hummer runs it over and nothing asks it to dodge or dive (play_vehicle_impacts.rs `run_over`, play_vehicle_ai.rs `reacts`, play.rs
//!    `update_player`); a blast or a blade finds its parts on its ragdoll (`lying_bone`, play_damage.rs), and a wreck or a righting that
//!    sets it down beyond the hull moves its ragdoll with it (`moved`). Dead meanwhile, its ragdoll goes on as the corpse's; dead while it
//!    gets up, its ragdoll is built from the pose drawn. Thrown past the edge of a map made with CREATE LEVEL (#674; a hummer the map
//!    editor put down, #662), over nothing, its place goes down with its body, it doesn't get up, and it dies under the floor as anyone
//!    gone over the edge (play_editor_edge.rs `place_thrown`). Nobody boards an overturned hummer (play_vehicle_riders.rs `board`). The
//!    controlled character thrown out of a passenger's seat ends the ride for everyone (play_vehicles.rs `control`'s `End::Body` for a
//!    rider put out of its seat).
//!
//! **Where it runs.** No system of its own (a system added to a schedule can reorder its others: docs/testtools/captures.md). The rider's
//! posture is made in play.rs `spawn_unit` (`Body::new`); the step's hooks are play.rs `step_player`'s (`before_step` at its start,
//! the calm idle, `lean_step` after its `upper_aim`, `turn_hips` and `aim_limits` in the aim, `lean_pose` after it, `pose` after the
//! face); the root is placed and the overturn read by play_vehicle_riders.rs `seat` (`place`,
//! `overturned`, `throw`), and a body out of its seat is stood up by it, by `all_out` and by play_vehicles.rs `control` (`stand_up`);
//! a thrown body is stepped by play.rs `update_player`'s bodies' loop (`tumble`, `corpse`) and held out of the rest there (`lying`).
//! play_vehicle_ai.rs `watch` reads `points`, play_damage.rs `model_root` reads `root`, play_vehicles.rs `hidden` reads `shown`,
//! play_vehicle_gunners.rs reads `leans`, `out_of_window` and `out_hold` (#679), and play.rs `weapon_fx` reads `guns_away` (#984).
//!
//! **Hooks.** None of its own: play_vehicle_riders.rs's (BF_TEST_VEHICLE_ENTER, BF_TEST_DRIVE, BF_TEST_ORDER, BF_TEST_NPC, BF_TEST_KILL),
//! BF_TEST_VEHICLE_ROLL (play_vehicle_wreck.rs: the ridden hummer onto its side, 90, or its roof, 180) for the throw, and BF_TEST_FREECAM
//! (play_testtools.rs) for a look at the seats from outside the ride's camera. BF_VEHICLE_LOG says how each rider is drawn as it boards
//! and who is thrown out, where and how fast; BF_RAGDOLL_LOG logs a thrown body's ragdoll as a corpse's. docs/play/vehicles.md, "The
//! riders sit in the hummer (#668)", has the recipes and what they showed; docs/squad/riding.md the rules.

use std::sync::OnceLock;

use bf_viewer::bf::hash::h;

use super::reach::{self, Bones};
use super::vehicle_ai::{self, SeatPoints};
use super::vehicle_cab_pose::{idles, Chair, Sit, Sitter};
use super::vehicle_riders::Seat;
use super::vehicles::Vehicle;
use super::*;

/// The motion sets (`MotionSet::name`, the `<motion-sequence name>`) whose characters ride hidden, as #561 left every rider: **the
/// product owner's decision** (#668, 2026-12-10) for the hunter lord (digitigrade, with no kneel clip: leads.md §6), the hounds (a
/// quadruped, which the skeleton alone would seat: its 25 bones have Biped-named legs, 0.32 / 0.27 m) and the Shadoon (127 bones, no
/// Biped legs; its head's set too).
const HIDDEN_SETS: [&str; 4] = ["hunter_lord", "hound", "shadoon", "shadoon_head"];
/// Which of them are drawn at a chopper's sticks all the same: **the product owner's decision** (#985, 2026-12-25) for the hunter lord, though
/// his tail, which the pose lays ahead of him as it does a robe (play_vehicle_cab_pose.rs `drape`), goes out through the canopy. The hounds and
/// the Shadoon stay hidden there too.
const PILOT_SETS: [&str; 1] = ["hunter_lord"];

/// How far apart a sitter's ankles are set across its hips (m; each `SPLAY / 2` out from its own hip joint): **the leads' figure**, the
/// standing idle's splay (leads.md §5, `sitpose.py`'s `splay`).
const SPLAY: f32 = 0.12;

/// The ankle's height over the sole when a model's standing idle gives none that makes sense (its lowest vertex isn't near its feet):
/// **the leads' fallback** (`sitpose.py`'s `sole_drop`), and the range a measured one is kept in (`SOLE_RANGE`).
const SOLE_FALLBACK: f32 = 0.08;
/// The range (m) a measured ankle height over the sole is kept in: the squad's are 0.08-0.13 (leads.md §5's renders); outside it the
/// model's lowest vertex isn't a sole (a robe's hem, a tail) and `SOLE_FALLBACK` is taken. **The demo's own** bounds.
const SOLE_RANGE: (f32, f32) = (0.02, 0.25);

/// How far (degrees) the hummer's up has to lean from the world's for its riders to be thrown out (`overturned`): **the product owner's
/// "past about 90 degrees"** (#668, 2026-12-10), taken 10 short of it so a hummer at rest on its side (its up level with the ground,
/// within a few degrees either way as its hull settles) throws them every time, where 90 itself would leave it to the settle.
/// #635's own overturn (play_vehicle_righting.rs `OVERTURNED`, the line for Y) is at 45.
const THROWN_TILT: f32 = 80.0;

/// How fast (m/s) a rider is thrown away from the hull, over the hummer's own speed at its seat (`throw`): **the demo's own**, a guess
/// (nothing in the game throws a character), enough to topple it outward rather than fold it up where it stands.
const THROW_OUT: f32 = 1.5;
/// How long (s) a thrown rider lies limp before it gets up, and how long its getting up takes (its lying pose blended into its idle,
/// smoothstep): **the demo's own**. The get-up's 0.45 s is the demo's knock-down's before #471 (`GET_UP_TIME`, commit ccf44339's parent);
/// its lying time (0.7 s there, for a hit) is doubled for a fall out of a hummer, a guess.
const DOWN_TIME: f32 = 1.5;
const GET_UP_TIME: f32 = 0.45;

/// How long (s) the hands of one sitting on a chair take to go from their place there to the clip's and back, as it starts and ends using a
/// medkit where it sits (`hands_step`): **Reloaded's own**, a guess.
pub(super) const HANDS_TIME: f32 = 0.25;

/// How long (s) the front passenger takes to lean out of its window as it aims, and to sit back in as it stops (#679, `lean_step`):
/// **the demo's own**, a guess (no seat in the game, play_vehicle_gunners.rs's notes): about a quick turn of the body.
const LEAN_TIME: f32 = 0.35;
/// Where the front passenger leans out of its window from (`at_window`): this share of the way from the hull's middle line to its right
/// side, and so far (m) back in; 0.77 m from the middle line, at the doors' middle and a seat's hips' height. **Its seat's own place until
/// #984** (half the way, as #558's guess for the driver; the 0.1 m in from the door the product owner's, #668), which moved the seat onto the
/// cab's own, nearer the middle line and further back. The lean, and what a leaning passenger can reach and see (`LEAN_OUT`, `OUT_SPINE`,
/// play_vehicle_gunners.rs `window_reach` and `pivot`), are fitted from here (#679), so it leans out where it did.
const WINDOW_SIDE: f32 = 0.5;
const WINDOW_IN: f32 = 0.1;
/// The floor a leaning passenger's feet are on (m over the model's origin, `lean_out`): the hull's own in the cab, 0.693 over x -1.30..1.30
/// and z -0.8..+0.2 (#668's leads §3), which #679's lean is made for. The floor the cab has since #984 is laid 1.7 cm over it
/// (play_vehicle_cab_design.rs `FLOOR`), and the soles of one leaning out are that far in the plate.
const LEAN_FLOOR: f32 = 0.693;
/// Where a front passenger leans out from whose clips hunch forward, from `at_window` (m, the hummer's frame), by the animation set its
/// clips come from (`MotionSet::anim_set`): `brutus`, the clips of Brutus's set and of every Feral's (ms_feral_colonist plays them: the Feral
/// Colonist, the Outcast and the two shamans, docs/character-types.md), 0.08 m down and 0.12 back. **A fit, Reloaded's own** (#668): it was
/// made for their seat in the bare cab, where their snouts came through the windshield's foot and the gun on Brutus's back through the roof
/// (docs/play/vehicles.md, "Brutus in the cab", has how it was measured), and #679's lean began there. How they sit in the cab's own seat is
/// measured on each body (#984, play_vehicle_cab_pose.rs `Sitter::hips`).
const LEAN_FIT: [(&str, Vec3); 1] = [("brutus", Vec3::new(0.0, -0.08, 0.12))];
/// How far the front passenger's hips go as it leans out (m, in the hummer's frame, at the full lean) from `at_window`: out toward its door
/// (+x) and up off the seat, so it kneels up facing the window with its feet still on the floor (`LEAN_FEET`). **Reloaded's own** (#679), a
/// fit to the hull: that place is 0.77 m from the middle line, the door's plane and the cab's collision walls 1.36 (the part dump,
/// todo/668-seated-riders/leads.md §3; bf_level's BF_ROUTE_PROBE across the cab at 1.8 to 2.2 m up met them at 1.34 and 1.38), the
/// window's sill 1.74 m up and its top 2.26: so the hips (1.12 m out, 1.6 up) and knees stay inside the door, and with the tip
/// (`LEAN_TILT`) the torso crosses the door's plane over the sill and the shoulders and head are out through the window's opening.
const LEAN_OUT: f32 = 0.35;
const LEAN_RISE: f32 = 0.45;
/// How far the leaning front passenger tips its spine out of the window (degrees, about its lowest spine bone, toward the way it faces:
/// the window), after its aim has turned the gun onto the target, its arms and head turned back by as much so they keep the aim's line
/// (`lean_pose`). **The demo's own** (#679), a guess: the neck about 0.5 m up the spine goes 0.4 m out, so the shoulders come out past the
/// door's plane and the gun's muzzle is clear of the cab (play_vehicle_gunners.rs `fires` holds its fire until it is).
const LEAN_TILT: f32 = 55.0;
/// How far out (0 to 1) a leaning front passenger is as the guns on its back are drawn again (`guns_away`): off its seat's back by then.
/// **Reloaded's own.**
const LEAN_OFF_BACK: f32 = 0.5;
/// Where a leaning front passenger's ankles go (`lean_out`): this far ahead of its hips (m), as it faces the window (#679): **Reloaded's
/// own**, under its hips, so its knees stay inside the door.
const LEAN_FEET: f32 = 0.1;
/// How far up its tipped spine a front passenger leant out of its window has its shoulders (m, from its hips), and how far from them its
/// gun's muzzle reaches toward its target (#679, `out_of_window`): **the demo's own**, fits to the muzzle BF_VEHICLE_LOG gave of Hawk
/// fully leant out on the drive-by (6.07 s), [2.24, 1.81, -0.41] in the hummer, her target's hips at [8.23, 0.65, -0.70] (6.9 m from her
/// shoulders, out to the side and 1.2 m below them): these put it at [2.23, 1.73, -0.45].
const OUT_SPINE: f32 = 0.45;
const OUT_REACH: f32 = 0.75;

/// The share of the turn to its target a bed rider's hips take as it aims (#679, `turn_hips`), the spine taking the rest (play.rs
/// `step_player`'s aim), and the most they take (degrees): **the demo's own**, so a seated body turns to a target behind it (the
/// ticket's "The upper body turns to the target, and the legs stay seated", #679) without the whole of it in the spine.
const HIPS_SHARE: f32 = 1.0 / 3.0;
const HIPS_MAX: f32 = 60.0;
/// How far (degrees) a bed rider's target may go round behind it before the turn takes the other way round (`turn_hips`): a target
/// straight behind would swing the body from one side to the other every frame it crossed the line. **The demo's own.**
const ROUND_FROM: f32 = 150.0;
/// How far (radians) the aim may turn a seated rider's spine (`aim_limits`): a bed rider's 2.2, with its hips' `HIPS_MAX` 3.25 (186
/// degrees: a target straight behind it, troop-truck style, #679); everyone else's the aim's 1.9 (play.rs `step_player`).
const BED_TWIST: f32 = 2.2;
/// The aim's own reach on foot (radians: the yaw over the spine, the pitch): play.rs `step_player`'s.
const AIM_YAW: f32 = 1.9;
const AIM_PITCH: f32 = 0.8;
/// How fast (radians a second) a seated rider's upper body, its hips and spine, turns round to a new aim (#679, `ease_aim`): the rate the
/// demo turns a standing body to its aim (play.rs `TURN_RATE`, 9), so a target switch from one side of the bed to the other, about 150
/// degrees, turns over about 0.3 s, four or five frames at the captures' 15 a second. **The demo's own**: a seated body has no feet to
/// take the turn, and the first build turned it in one frame (the tester's all-round fight: Flint's upper body went 100 to 150 degrees
/// round between two frames as her target changed, 4.53 to 4.60 s).
const AIM_TURN_RATE: f32 = super::TURN_RATE;
/// How far (degrees) a seated rider's upper body may be from its aim once its step's turn is done for its trigger to be let go
/// (`turning`): **the demo's own**, a guess, a few degrees, so the rounds of a gun still swinging round to a new target don't leave from
/// its side, while one that follows a target crossing it as the hummer drives by (the step's whole turn) fires on.
const ON_AIM: f32 = 5.0;
/// How far over its hips the eyes of a body that isn't measured are (m, `eyes`): one that rides hidden (a hound, a Shadoon, the hunter lord in
/// a hummer). **A guess**: a tall man's.
const UNSEEN_EYES: f32 = 0.85;

/// How a character is drawn in a vehicle's seat (see the module notes), made with its model (`Body::new`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Posture {
    /// sat on the seat, its Biped legs bent onto the seat's floor (`pose`)
    Sit([Leg; 2]),
    /// kneeling on the bed's floor, its crouch idle played (`before_step`); sat as the others are on a chair (`on_chair`)
    Kneel,
    /// sat at a chopper's sticks or in a ship, as a kneeler is on a chair, and not drawn in any seat of a hummer (`PILOT_SETS`)
    Pilot,
    /// not drawn: standing in the seat, hidden (#561's state)
    Hidden,
}

/// One of a sitter's legs: its bones, thigh to foot (`Bip01 L/R Thigh`, `Calf`, `Foot`; the thigh's joint is the hip, the foot's the
/// ankle), and how high its ankle is over its sole in the standing idle (`sole`, m: where the ankle goes over the seat's floor).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Leg {
    thigh: usize,
    calf: usize,
    foot: usize,
    sole: f32,
}

/// How a model is drawn in a seat (`Loaded::seated`): its posture, its pelvis bone (`Bip01 Pelvis`: what a sitter's root is placed by
/// and the AI aims at as its hips, `points`), its head bone (`Bip01 Head`, where it has one: the AI's head point), its clavicles
/// (`Bip01 L/R Clavicle`, where it has them: the arms a front passenger's lean turns back onto the aim, `lean_pose`, #679), where it leans
/// out from (`LEAN_FIT`, zero for most), and its measures for a chair (`on_chair`: #984, #985, play_vehicle_cab_pose.rs), taken as it first
/// sits on one (`before_step`: most who are spawned never do) and None for one that can't.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Body {
    pub(super) posture: Posture,
    pelvis: usize,
    head: Option<usize>,
    clavicles: [Option<usize>; 2],
    lean_fit: Vec3,
    chair: OnceLock<Option<Sitter>>,
}

impl Body {
    /// How `model` is drawn in a seat (see the module notes): hidden for a type whose motion set (`set`, its name) is one of
    /// `HIDDEN_SETS`, but at a chopper's sticks for one of `PILOT_SETS`, or with no `Bip01 Pelvis`; kneeling for one with digitigrade legs
    /// (a `HorseLink`) and a crouch idle (`crouch`, its first stance's: play.rs `SlotClips::crouch_idle`), hidden with none; sat for one
    /// with both Biped legs, each leg's sole measured on the standing idle (`idle`: the ankle's height over the idle's lowest skinned
    /// vertex, play.rs `lowest_vertex`, within `SOLE_RANGE`), with its fit out of the window by its animation set (`anim`, `LEAN_FIT`);
    /// hidden for anything else.
    pub(super) fn new(model: &Character, game: &Game, idle: Option<usize>, crouch: Option<usize>, set: Option<u32>, anim: Option<u32>) -> Body {
        let bone = |name: &str| model.bones.iter().position(|&b| b == h(name));
        let hidden = Body { posture: Posture::Hidden, pelvis: 0, head: None, clavicles: [None; 2], lean_fit: Vec3::ZERO, chair: OnceLock::new() };
        let Some(pelvis) = bone("Bip01 Pelvis") else { return hidden };
        let head = bone("Bip01 Head");
        let hidden = Body { pelvis, head, clavicles: [bone("Bip01 L Clavicle"), bone("Bip01 R Clavicle")], ..hidden };
        if let Some(name) = HIDDEN_SETS.iter().find(|&&n| set == Some(h(n))) {
            return if PILOT_SETS.contains(name) { Body { posture: Posture::Pilot, ..hidden } } else { hidden };
        }
        if bone("Bip01 L HorseLink").is_some() || bone("Bip01 R HorseLink").is_some() {
            return if crouch.is_some() { Body { posture: Posture::Kneel, ..hidden } } else { hidden };
        }
        let side = |s: &str| Some((bone(&format!("Bip01 {s} Thigh"))?, bone(&format!("Bip01 {s} Calf"))?, bone(&format!("Bip01 {s} Foot"))?));
        let (Some(left), Some(right)) = (side("L"), side("R")) else { return hidden };
        let world = model.world(&idle.map_or_else(|| model.bind_local(), |c| model.pose(game, c, 0.0, None, 0.0)));
        let lowest = super::lowest_vertex(model, &world);
        let leg = |(thigh, calf, foot): (usize, usize, usize)| {
            let sole = world.get(foot).map(|w| w.w_axis.y - lowest).filter(|s| (SOLE_RANGE.0..=SOLE_RANGE.1).contains(s)).unwrap_or(SOLE_FALLBACK);
            Leg { thigh, calf, foot, sole }
        };
        let lean_fit = anim.and_then(|a| LEAN_FIT.iter().find(|&&(n, _)| h(n) == a)).map_or(Vec3::ZERO, |&(_, f)| f);
        Body { posture: Posture::Sit([leg(left), leg(right)]), lean_fit, ..hidden }
    }

    /// Whether it is drawn in `seat`, if it can sit there (`before_step`).
    pub(super) fn drawn_in(&self, seat: Seat) -> bool {
        match self.posture {
            Posture::Sit(_) | Posture::Kneel => true,
            Posture::Pilot => matches!(seat, Seat::Pilot | Seat::Ship(..)),
            Posture::Hidden => false,
        }
    }

    /// Whether it kneels in `seat`, not sits: a kneeler in the bed.
    fn kneels(&self, seat: Seat) -> bool {
        self.posture == Posture::Kneel && !on_chair(seat)
    }

    /// Its measures for a chair (`before_step` has them taken before anything asks).
    fn sitter(&self) -> Option<&Sitter> {
        self.chair.get()?.as_ref()
    }

    /// Its legs as they are bent out of the window (`lean_out`): a sitter's own; for one that has none here, as it kneels in the bed
    /// (`Posture::Kneel`) or never leans (`Posture::Pilot`), those `sitter`, its measures for a chair, has, down to the hock.
    fn legs(&self, sitter: &Sitter) -> [Leg; 2] {
        match self.posture {
            Posture::Sit(legs) => legs,
            _ => sitter.legs().map(|(thigh, calf, foot, sole)| Leg { thigh, calf, foot, sole }),
        }
    }
}

/// Whether `seat` is a chair with a back: the cab's two, the chopper pilot's, the transport's cabin chairs (`Seat::Chair`) and every seat of a
/// ship (`Seat::Ship`), not the bed's side boxes.
fn on_chair(seat: Seat) -> bool {
    !matches!(seat, Seat::BackLeft | Seat::BackRight)
}

/// Where the hips of `seat` are in its vehicle's frame (a transport cabin chair's in the chair's own frame, `CHAIR_HIPS` over its floor, and
/// a ship's seat's in the seat's own, `bf_viewer::ship_rooms::seats`; play_vehicle_ai.rs `seat_local`); None for a hummer's until its ride's
/// first `watch` has its hull's box (`ride_frame`), which the pilot's doesn't depend on.
fn hips_of(seat: Seat) -> Option<Vec3> {
    if seat == Seat::Pilot {
        return Some(super::cockpit_design::HIPS);
    }
    if let Seat::Chair(_) = seat {
        // (#973: in the chair's own frame, as its `Chair` is: over its floor, `CHAIR_HIPS`)
        return Some(Vec3::new(0.0, super::chopper_board::CHAIR_HIPS, 0.0));
    }
    if let Seat::Ship(..) = seat {
        return Some(Vec3::Y * bf_viewer::ship_rooms::seats::HIPS.0);
    }
    vehicle_ai::ride_frame().map(|f| vehicle_ai::seat_local(seat, f.lo, f.hi, f.door_z).hips)
}

/// A rider drawn in its seat (`Player::seated`): set at each of its steps while it rides and its model can be drawn there
/// (`before_step`), its root placed after the drive (`place`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Seated {
    seat: Seat,
    /// it kneels (`Posture::Kneel`), not sits
    kneels: bool,
    /// where its model's root is drawn (the world's), as `place` last put it: None until a seated step has posed it (the frame it
    /// boards in, whose step ran before the boarding, is still drawn as #561's: hidden)
    root: Option<Mat4>,
    /// a sitter's pose as its last step drew it before its legs were bent (local, `pose`): its idle, what it stands in at its door
    /// the frame it gets out (`stand_up`)
    standing: Option<Vec<(Quat, Vec3)>>,
    /// how far a front passenger has leant out of its window, 0 sat to 1 out (#679, `lean_step`)
    lean: f32,
    /// how far the hands of one on a chair are from their place there toward the clip's, 0 to 1 (#984, `hands_step`)
    busy: f32,
    /// how long (s) the AI's front passenger stays leant out after its line out of the window was last clear (#679,
    /// play_vehicle_gunners.rs `think_front`, `out_hold`)
    hold: f32,
    /// which way round a bed rider's hips last turned to its target, -1 or 1 (0 not yet): kept while the target is behind it
    /// (`turn_hips`, `ROUND_FROM`)
    round: f32,
    /// the yaw its upper body's aim has turned round to (#679, `ease_aim`: radians from its model's front, a bed rider's the way round
    /// it turns, `way_round`): None until it aims, and again once its aim is off (`aim_off`)
    aim_yaw: Option<f32>,
}

/// The step of rider `p` begins (play.rs `step_player`, before anything reads its input): `Player::seated` set while it has a seat in the
/// hummer, a passenger's or since #984 the driver's, or since #985 the pilot's in a chopper (play_vehicle_riders.rs `in_seat`), and its
/// model is drawn there (`Body::drawn_in`; on a chair, measured for it: `Body::chair`, taken now if it never sat on one, from its
/// idles in `game`), its root kept from the last frame's `place` for the same seat, else cleared. A seated body does nothing that moves it
/// (its AI's goals are off, its controls cut: play_vehicle_riders.rs `still`, play_script.rs `blocks_input`): no jump, dodge or dive; a
/// sitter stands as far as the step is concerned (no action, its legs bent after the step), a kneeler is crouched at once, its kneel's clip
/// played without the stand-to-crouch (getting in is instant, #561). Nor does it sprint or walk (#679: a rider the player controls aims and
/// fires from its seat, its moves off), and a front passenger's lean and hold out of its window, a bed rider's way round and the turn of its
/// aim are kept for the same seat (`lean_step`, `out_hold`, `turn_hips`, `ease_aim`).
pub(super) fn before_step(p: &mut Player, l: &Loaded, game: &Game) {
    let seat = super::vehicle_riders::in_seat(p).filter(|&s| !p.dead && fits(p, l, game, s));
    // (#1002: whoever the player controls may look out of its own eyes there, in the bed too: `eyes`)
    if let Some(s) = seat.filter(|_| p.controlled) {
        l.seated.chair.get_or_init(|| measured(p, l, game, s));
    }
    let kneels = seat.is_some_and(|s| l.seated.kneels(s));
    let was = |seat: Seat| p.seated.as_ref().filter(|s| s.seat == seat);
    p.seated = seat.map(|seat| Seated { seat, kneels, root: was(seat).and_then(|s| s.root), standing: None, lean: was(seat).map_or(0.0, |s| s.lean),
                                        busy: was(seat).map_or(0.0, |s| s.busy), hold: was(seat).map_or(0.0, |s| s.hold),
                                        round: was(seat).map_or(0.0, |s| s.round), aim_yaw: was(seat).and_then(|s| s.aim_yaw) });
    if p.seated.is_none() {
        return;
    }
    (p.jump_pressed, p.dodge_pressed, p.jump_buffer, p.dive_from) = (false, false, 0.0, None);
    p.move_input = Vec2::ZERO;
    (p.sprint, p.walk) = (false, false);
    p.crouch_wanted = kneels;
    p.action = if kneels { Action::Crouched } else { Action::None };
}

/// Whether the body `l` of `p` is one that is drawn sitting in `seat`: its model is (`Body::drawn_in`), and on a chair it has the measures for one, taken now
/// if it never sat on any (`Body::chair`).
fn fits(p: &Player, l: &Loaded, game: &Game, seat: Seat) -> bool {
    l.seated.drawn_in(seat) && (!on_chair(seat) || l.seated.chair.get_or_init(|| measured(p, l, game, seat)).is_some())
}

/// Whether `p` can sit in `seat` and be seen there, as his next step would have him (`before_step`). The hounds and the Shadoon can't (`HIDDEN_SETS`): a ship's
/// seats are not for them, and she tells them so (play_ship_seats.rs).
pub(super) fn can_sit(p: &Player, game: &Game, seat: Seat) -> bool {
    p.loaded.as_ref().is_some_and(|l| fits(p, l, game, seat))
}

/// `p`'s body measured for the chair of its `seat` and any other (`Sitter::new`), which BF_CAB_LOG says: how long it took and what of it
/// isn't as the seat is.
fn measured(p: &Player, l: &Loaded, game: &Game, seat: Seat) -> Option<Sitter> {
    let began = std::time::Instant::now();
    let sitter = Sitter::new(&l.model, game, &idles(&l.clips));
    if super::interior::log() {
        println!("cab: {} measured for the {} seat in {:.1} ms: {}", unit_name(p), seat.name(), began.elapsed().as_secs_f32() * 1e3,
                 match (&sitter, Chair::of(seat)) {
                     (Some(s), Some(chair)) => s.told(&chair),
                     (Some(s), None) => format!("its eyes {:.3} from its hips", s.eyes()),
                     (None, _) => "it can't sit on a chair".into(),
                 });
    }
    sitter
}

/// Whether `p` is drawn seated this step (`before_step`): what keeps its gun down unless it aims or has just fired (play.rs
/// `step_player`'s `upper_aim`: the calm idle's arms, leads.md §5; since #679 a rider aims at what it fires at, play_vehicle_gunners.rs),
/// keeps its body where its seat turns it (the step's own turns are off) and its kneel the ready script's (`rp_crouch_idle`, not a level
/// character's calm crouch: the product owner's "the game's kneel", `Sc_w1_rp_crouch_idle`).
pub(super) fn seated(p: &Player) -> bool {
    p.seated.is_some()
}

/// The front passenger's lean out of its window for a step of `dt` s (#679, play.rs `step_player` after its `upper_aim`): toward out while
/// it aims (`aims`: its gun raised to a target or the player's aim), back in over the same `LEAN_TIME` once it doesn't. Nothing for any
/// other seat. BF_VEHICLE_LOG says as it starts to lean out and once it is sat back in.
pub(super) fn lean_step(p: &mut Player, aims: bool, dt: f32) {
    let Some(s) = p.seated.as_mut().filter(|s| s.seat == Seat::Front && !s.kneels) else { return };
    let was = s.lean;
    let step = dt / LEAN_TIME;
    s.lean = (s.lean + if aims { step } else { -step }).clamp(0.0, 1.0);
    let lean = s.lean;
    if std::env::var("BF_VEHICLE_LOG").is_ok() {
        if was == 0.0 && lean > 0.0 {
            println!("t {:.2}: {} leans out of the front passenger's window to aim (#679, over {LEAN_TIME} s)", p.sim_time, unit_name(p));
        } else if was > 0.0 && lean == 0.0 {
            println!("t {:.2}: {} is sat back in the front passenger's seat (#679)", p.sim_time, unit_name(p));
        }
    }
}

/// `w`, 0 to 1, eased at both ends (a smooth step).
pub(super) fn eased(w: f32) -> f32 {
    w * w * (3.0 - 2.0 * w)
}

/// How far `p` has leant out of the front passenger's window (`lean_step`), eased: 0 sat, 1 out; 0 for anyone else.
pub(super) fn leant(p: &Player) -> f32 {
    eased(p.seated.as_ref().map_or(0.0, |s| s.lean))
}

/// The hands of one sitting on a chair for a step of `dt` s (#984, play.rs `step_player` beside `lean_step`): toward the clip's while it
/// uses a medkit where it sits (`Player::using`: the clip has the medkit in the right one), back to the wheel or its thighs after, over
/// `HANDS_TIME`.
pub(super) fn hands_step(p: &mut Player, dt: f32) {
    let step = if p.using.is_some() { dt } else { -dt } / HANDS_TIME;
    if let Some(s) = p.seated.as_mut() {
        s.busy = (s.busy + step).clamp(0.0, 1.0);
    }
}

/// Which of `p`'s guns aren't drawn (#984, play.rs `weapon_fx`): those in its hands, and those stowed on it. Of one sitting on a chair
/// (`on_chair`), all of them: its hands are taken, and a gun on its back or its hip would be in the seat. The front passenger's
/// are drawn as it leans out of its window to aim: the one in its hand from the start, the others once it is off its seat's back
/// (`LEAN_OFF_BACK`). None of anyone else's, the bed's riders among them.
pub(super) fn guns_away(p: &Player) -> (bool, bool) {
    p.seated.as_ref().filter(|s| on_chair(s.seat)).map_or((false, false), |s| (s.lean <= 0.0, s.lean < LEAN_OFF_BACK))
}

/// The guns `m` had put away in its seat (`Player::guns_away`) drawn again, as it is out of it (`stand_up`, `throw`): in this frame, so one
/// dead in its seat lets go of them at the door (play.rs `update_weapons` drops those that are drawn).
fn draw_guns(m: &mut Player, visibility: &mut Query<&mut Visibility>) {
    let away = std::mem::take(&mut m.guns_away).which;
    for (i, w) in m.loaded.iter().flat_map(|l| l.weapons.iter().enumerate()) {
        if let (true, Ok(mut v)) = (away & (1 << i) != 0, visibility.get_mut(w.entity)) {
            *v = Visibility::Inherited;
        }
    }
}

/// Whether `p` leans out of its window to aim (`lean_step`): drawn sat (not kneeling) in the front passenger's seat (#679).
pub(super) fn leans(p: &Player) -> bool {
    p.seated.as_ref().is_some_and(|s| s.seat == Seat::Front && !s.kneels)
}

/// Where the front passenger's hips are before its window, from where its lean takes it out and up (#679; `WINDOW_SIDE`, `WINDOW_IN`), in the
/// frame of a hummer with hull `lo..hi` and its doors' middle at `door_z` along it.
pub(super) fn at_window(lo: Vec3, hi: Vec3, door_z: f32) -> Vec3 {
    let middle = (lo.x + hi.x) * 0.5;
    Vec3::new(middle + (hi.x - middle) * WINDOW_SIDE - WINDOW_IN, vehicle_ai::SEAT_HIPS, door_z)
}

/// Where the front passenger's gun's muzzle would be once it has leant out of its window to fire at `at` (#679, play_vehicle_gunners.rs
/// `think_front`: the AI leans out only when the line from there is clear), all in the hummer's frame: its `hips` before the window
/// (`at_window`) out and up by the lean (`LEAN_OUT`, `LEAN_RISE`), its shoulders `OUT_SPINE` up its spine tipped `LEAN_TILT` out of the
/// window (`lean_pose`), and the muzzle `OUT_REACH` from them toward `at`: outside the cab's side and over the window's sill for any target
/// within the window's reach (play_vehicle_gunners.rs `LEAN_ARC`).
pub(super) fn out_of_window(hips: Vec3, at: Vec3) -> Vec3 {
    let tilt = LEAN_TILT.to_radians();
    let shoulders = hips + Vec3::new(LEAN_OUT + OUT_SPINE * tilt.sin(), LEAN_RISE + OUT_SPINE * tilt.cos(), 0.0);
    shoulders + (at - shoulders).normalize_or_zero() * OUT_REACH
}

/// How long (s) the AI's front passenger stays leant out of its window after its line out was last clear (#679, play_vehicle_gunners.rs
/// `think_front`): 0 for anyone else, and once it has run out.
pub(super) fn out_hold(p: &Player) -> f32 {
    p.seated.as_ref().map_or(0.0, |s| s.hold)
}

/// Sets `p`'s `out_hold` to `s` seconds (play_vehicle_gunners.rs `think_front`: its `LEAN_HOLD` while its line out is clear, counted down
/// after). Nothing for one not drawn in a seat.
pub(super) fn set_out_hold(p: &mut Player, s: f32) {
    if let Some(seated) = p.seated.as_mut() {
        seated.hold = s;
    }
}

/// The front passenger's lean in its pose (#679, play.rs `step_player` after the aim): its spine's lowest bone (the arm chain's first,
/// `Loaded::arm_chain`) tipped `LEAN_TILT` toward the way it faces (the window, as `place` swivels it) by how far it has leant, and its
/// arms (each from its clavicle, `Body::clavicles`) and its head turned back by as much about the same axis; a model without them, the
/// bone its arms hang from (the chain's last). So its shoulders, arms, gun and head go out through the window, the gun still on the aim's
/// line and the head looking where it did, and what hangs on its back tips out with its spine (Hawk's rifle, stowed on `Bip01 Spine2`).
/// (Tipped before the aim, the first build's, the aim's pitch took the tip back out to bring the gun level: the passenger sat upright in
/// the window.)
pub(super) fn lean_pose(p: &Player, l: &Loaded, pose: &mut [(Quat, Vec3)]) {
    let w = leant(p);
    let Some(&spine) = l.arm_chain.first().filter(|_| w > 0.0) else { return };
    let tilt = LEAN_TILT.to_radians() * w;
    locomotion::turn(&l.model, pose, &[spine], Vec3::X, -tilt);
    let back: Vec<usize> = match (l.seated.clavicles, l.seated.head) {
        ([Some(left), Some(right)], Some(head)) => vec![left, right, head],
        _ => l.arm_chain.last().copied().into_iter().collect(),
    };
    for bone in back {
        locomotion::turn(&l.model, pose, &[bone], Vec3::X, tilt);
    }
}

/// A bed rider's hips turned toward the aim's target (#679, play.rs `step_player`'s aim, before its passes): `toward`, in the model's
/// frame, `weight` the aim's (`Player::aim_weight`). They take `HIPS_SHARE` of the turn to it, at most `HIPS_MAX`, the way round kept
/// past `ROUND_FROM` behind (`Seated::round`); its thighs are turned back by as much, so its legs keep their turn and the bend after
/// (`pose`) puts its feet on the bed's floor ahead of it as before. Nothing for a kneeler (its kneel's legs hang from its pelvis) or the
/// cab's seats (their targets are ahead of them or out of the window). Returns the hips' turn (radians, for the log).
pub(super) fn turn_hips(p: &mut Player, l: &Loaded, pose: &mut [(Quat, Vec3)], toward: Vec3, weight: f32) -> f32 {
    let (Some(s), Posture::Sit(legs)) = (p.seated.as_mut(), l.seated.posture) else { return 0.0 };
    if !matches!(s.seat, Seat::BackLeft | Seat::BackRight) {
        return 0.0;
    }
    let Some(pelvis) = l.model.world(pose).get(l.seated.pelvis).map(|w| w.w_axis.truncate()) else { return 0.0 };
    let d = toward - pelvis;
    if d.xz().length_squared() < 1e-4 {
        return 0.0;
    }
    let (rel, round) = way_round((-d.x).atan2(-d.z), s.round);
    s.round = round;
    let angle = (rel * HIPS_SHARE).clamp(-HIPS_MAX.to_radians(), HIPS_MAX.to_radians()) * weight;
    locomotion::turn(&l.model, pose, &[l.seated.pelvis], Vec3::Y, angle);
    for leg in legs {
        locomotion::turn(&l.model, pose, &[leg.thigh], Vec3::Y, -angle);
    }
    angle
}

/// A bed rider's turn to its target (`turn_hips`): `rel`, the target's yaw from its front (radians, -pi to pi), taken the way round it
/// last turned (`round`, -1 or 1; 0 for none yet) while the target is more than `ROUND_FROM` behind it on the other side (so past
/// straight behind it the turn goes on round, beyond pi, rather than swinging back), and the way round from now on.
fn way_round(rel: f32, round: f32) -> (f32, f32) {
    let behind = ROUND_FROM.to_radians();
    if rel.abs() > behind && round != 0.0 && rel.signum() != round {
        (rel + std::f32::consts::TAU * round, round)
    } else if rel.abs() > 1e-4 {
        (rel, rel.signum())
    } else {
        (rel, round)
    }
}

/// The aim's target `target` (in the model's frame: play.rs `step_player`'s aim, before the hips' turn and the spine's) as far round as
/// seated rider `p`'s upper body has turned to it (#679): the target's yaw from the model's front (a bed rider's the way round it turns,
/// `way_round`, which this keeps) eased from the yaw it had turned to (`Seated::aim_yaw`) by at most `AIM_TURN_RATE` x `dt`, and the
/// target turned about the model's upright by what is left of the turn, its distance and height kept. So the hips (`turn_hips`) and the
/// spine (the aim's passes) turn round to a new target over a few frames. The target as it is for anyone not seated, and on its aim's
/// first frame (the aim's weight eases that in). At once, the way round the other way too, for one in the bed seen from its own eyes
/// (`Player::fp_ready`, #1002: play_vehicle_eyes.rs `armed`), as the arms on foot are in that view: eased, its gun was out of the picture for
/// half a second as it aimed on round past straight behind it, and the pack on Hawk's back went by before her eyes.
pub(super) fn ease_aim(p: &mut Player, target: Vec3, dt: f32) -> Vec3 {
    let own_eyes = p.fp_ready;
    let Some(s) = p.seated.as_mut() else { return target };
    if target.xz().length_squared() < 1e-4 {
        return target;
    }
    let bed = matches!(s.seat, Seat::BackLeft | Seat::BackRight);
    let yaw = (-target.x).atan2(-target.z);
    let rel = if bed {
        let (rel, round) = way_round(yaw, s.round);
        s.round = round;
        rel
    } else {
        yaw
    };
    let step = AIM_TURN_RATE * dt;
    let eased = s.aim_yaw.filter(|_| !(bed && own_eyes)).map_or(rel, |was| if bed { was + (rel - was).clamp(-step, step) } else {
        super::wrap_angle(was + super::wrap_angle(rel - was).clamp(-step, step))
    });
    s.aim_yaw = Some(eased);
    Quat::from_rotation_y(eased - rel) * target
}

/// Whether seated rider `p`'s upper body is still turning round to its aim at `at` (in the world; play.rs `step_player`, before the
/// trigger's pull, its step `dt` s): the yaw it had turned to at its last step (`Seated::aim_yaw`, `ease_aim`) further from `at`'s, in
/// its model's frame as last placed (`root`), than this step's turn (`AIM_TURN_RATE` x `dt`) and `ON_AIM` together. Its trigger waits
/// meanwhile, so the first rounds after a target switch don't leave the side of a gun still on its way round (#679). False for anyone
/// not seated, for one not aiming yet (its aim starts on its target), and for one in the bed seen from its own eyes, who turns at once.
pub(super) fn turning(p: &Player, at: Vec3, dt: f32) -> bool {
    let Some(s) = p.seated.as_ref() else { return false };
    let (Some(yaw), Some(root)) = (s.aim_yaw, s.root) else { return false };
    let t = root.inverse().transform_point3(at);
    if t.xz().length_squared() < 1e-4 {
        return false;
    }
    let rel = (-t.x).atan2(-t.z);
    let bed = matches!(s.seat, Seat::BackLeft | Seat::BackRight);
    let off = if bed && p.fp_ready { 0.0 } else if bed { way_round(rel, s.round).0 - yaw } else { super::wrap_angle(rel - yaw) };
    off.abs() > AIM_TURN_RATE * dt + ON_AIM.to_radians()
}

/// Seated rider `p`'s aim is off (play.rs `step_player`: its weight down, or no gun to aim with): the yaw its upper body had turned to is
/// let go (`ease_aim`), so its next aim starts on its target, the aim's weight easing it in.
pub(super) fn aim_off(p: &mut Player) {
    if let Some(s) = p.seated.as_mut() {
        s.aim_yaw = None;
    }
}

/// How far the aim may turn rider `p`'s spine (radians: its yaw, its pitch; play.rs `step_player`): a bed rider's yaw `BED_TWIST`; the
/// aim's own otherwise (`AIM_YAW`, `AIM_PITCH`), the pitch the aim's own for everyone.
pub(super) fn aim_limits(p: &Player) -> (f32, f32) {
    let yaw = match p.seated.as_ref().map(|s| s.seat) {
        Some(Seat::BackLeft | Seat::BackRight) => BED_TWIST,
        _ => AIM_YAW,
    };
    (yaw, AIM_PITCH)
}

/// A rider just boarded (play_vehicle_riders.rs `board`), or a driver or a pilot (play_vehicles.rs `enter`): its clips dropped so its first
/// seated step starts its idle or kneel at full weight, no blend from the run it got in from (getting in is instant, #561), and nothing it
/// was doing goes on, its gun's hold up after a shot (#679) and a friendly NPC's own motions too (play_enemies.rs `stop`: a stun or
/// knock-down playing or due, a dodge; the review of #668 found a hit's stun played on the seated body, its pelvis pinned to the seat, a bed
/// rider flat out through the side), nor the arms the first-person view held up for him on foot (#1002: a seat has its own pose,
/// play_vehicle_eyes.rs).
pub(super) fn boarded(m: &mut Player) {
    (m.fp_body, m.fp_ready) = (None, false);
    m.layers.clear();
    m.action = Action::None;
    m.gait = Gait::Idle;
    super::enemies::stop(m);
    // (#679) nor the hold of its gun up after a shot fired on foot (play.rs `step_player`'s `aim_hold`, 0.7 s): it raised a seated
    // rider's gun before its fire was asked, and leant the front passenger out of its window at an enemy it had no line to (a second
    // run of #561's "shot at in a seat": Hawk's shot at 1.40, the boarding at 1.53, her lean out at 1.60 for one frame)
    m.aim_hold = 0.0;
}

/// How `m` is drawn in `seat`, for BF_VEHICLE_LOG's boarding line (play_vehicle_riders.rs `board`).
pub(super) fn drawn_as(m: &Player, seat: Seat) -> &'static str {
    match m.loaded.as_ref().map(|l| &l.seated).filter(|b| b.drawn_in(seat)) {
        Some(b) if b.kneels(seat) => "drawn kneeling from its next step (#668)",
        Some(_) => "drawn sat from its next step (#668)",
        None => "hidden (its model isn't drawn seated, #668)",
    }
}

/// The turn of a sitter's model in its vehicle's frame for `seat`: the cab's and the chopper's pilot face the front (the frame's -z, the
/// model's own forward), a transport cabin chair its own way in the cabin (#973, `CHAIRS`' yaw in the transport: `seat_local` puts it
/// there, and its own frame faces the way the chair does), and so does a ship's seat (#982, #983), the bed's left one turned to face +x (the
/// middle line, from its side box at -x) and the right one -x (the product owner's troop-truck seats, #668).
fn facing(seat: Seat) -> Quat {
    match seat {
        Seat::Driver | Seat::Front | Seat::Pilot => Quat::IDENTITY,
        // (an index past the design's chairs is no chair: straight ahead)
        Seat::Chair(i) => Quat::from_rotation_y(super::chopper_board::CHAIRS.get(i).map_or(0.0, |c| c.2).to_radians()),
        Seat::Ship(model, i) => Quat::from_rotation_y(model.seats().get(i).map_or(0.0, |s| s.facing())),
        Seat::BackLeft => Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
        Seat::BackRight => Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
    }
}

/// The seated pose (play.rs `step_player`, after the layers, the overlays, the aim and the face, before the joints are written): in the
/// bed a sitter's legs bent onto its floor (`bend`, the hips `BED_HIPS` over it), on a chair the whole body as the seat and what its hands
/// hold have it (#984, #985, play_vehicle_cab_pose.rs `Sitter::sit`); a front passenger's right out of its window (#679, `leant`) as
/// `lean_out` has it, and on the way there `between` the two. The pose before it is kept for its getting out (`stand_up`). Nothing for a
/// kneeler (its clip kneels) or one not seated.
pub(super) fn pose(p: &mut Player, l: &Loaded, pose: &mut [(Quat, Vec3)]) {
    let w = leant(p);
    let Some(s) = p.seated.as_mut().filter(|s| !s.kneels) else { return };
    s.standing = Some(pose.to_vec());
    let body = &l.seated;
    let Some(chair) = Chair::of(s.seat) else {
        if let Posture::Sit(legs) = body.posture {
            bend(&l.model, body.pelvis, &legs, vehicle_ai::BED_HIPS, vehicle_ai::FEET_AHEAD, Vec3::Y, pose);
        }
        return;
    };
    let (Some(sitter), Some(hips)) = (body.sitter(), hips_of(s.seat)) else { return };
    let legs = body.legs(sitter);
    if w >= 1.0 {
        lean_out(&l.model, body, &legs, pose);
        return;
    }
    let step = (w > 0.0).then(|| pose.to_vec());
    sitter.sit(&l.model, &Sit { chair, hips, hands: 1.0 - eased(s.busy) }, pose);
    if let Some(mut out) = step {
        lean_out(&l.model, body, &legs, &mut out);
        between(&l.model, body.pelvis, &legs, &out, w, pose);
    }
}

/// `pose` as a front passenger's right out of its window is (#679): its `legs` bent under its hips, which are `LEAN_RISE` higher over the
/// floor then (`LEAN_FLOOR`; `LEAN_FIT` lower), its ankles `LEAN_FEET` ahead and its knees toward the way it faces, the window (its hip to
/// ankle line near upright, the knee's pull up would find no side). All over the hips stays the step's: its aim, its spine tipped out
/// (`lean_pose`).
fn lean_out(model: &Character, body: &Body, legs: &[Leg; 2], pose: &mut [(Quat, Vec3)]) {
    let drop = vehicle_ai::SEAT_HIPS - LEAN_FLOOR + body.lean_fit.y + LEAN_RISE;
    bend(model, body.pelvis, legs, drop, LEAN_FEET, Vec3::NEG_Z, pose);
}

/// `pose`, a body sat in the cab, taken `w` of the way (0 to 1) to `out`, the same body right out of its window: every joint turned so far
/// from the one to the other, then its `legs` bent again so each ankle is so far along the straight line between its two places under the
/// hips (`pelvis`), which the hips' own way (`hips_at`) makes one along the cab's floor. (With the joints alone the feet went a quarter of a
/// metre through it half way.)
fn between(model: &Character, pelvis: usize, legs: &[Leg; 2], out: &[(Quat, Vec3)], w: f32, pose: &mut [(Quat, Vec3)]) {
    let ends = [model.world(pose), model.world(out)];
    for (now, out) in pose.iter_mut().zip(out) {
        now.0 = now.0.slerp(out.0, w);
    }
    let at = |world: &[Mat4], i: usize| world[i].w_axis.truncate();
    for leg in legs {
        // (its ankle from the hips, the way its knee is bent from the line to it, and its foot's turn, at either end)
        let [sat, out] = [0, 1].map(|end: usize| {
            let world = &ends[end];
            let (hip, knee, ankle) = (at(world, leg.thigh), at(world, leg.calf), at(world, leg.foot));
            (ankle - at(world, pelvis), (knee - hip.midpoint(ankle)).normalize_or_zero(), world[leg.foot].to_scale_rotation_translation().1)
        });
        let ankle = at(&model.world(pose), pelvis) + sat.0.lerp(out.0, w);
        reach::two_bone(model, pose, Bones { clavicle: pelvis, upper: leg.thigh, fore: leg.calf, hand: leg.foot }, ankle, sat.1.lerp(out.1, w));
        reach::set_world_rot(model, pose, leg.foot, sat.2.slerp(out.2, w));
    }
}

/// Rider `m` is out of its seat, set down at its door (play_vehicle_riders.rs `seat` and `all_out`, after `get_out`; play_vehicles.rs
/// `control` for the controlled one), not thrown (`throw`): its seat forgotten, and a sitter is drawn standing there at once, in the pose
/// its last step drew before its legs were bent (`Seated::standing`, its idle): its joints written and its `Player::last_world` made from
/// it. So the frame it gets out in shows it on its feet at the door (the first build drew it sat in the air there for that frame, its
/// root a standing body's), and one dead in its seat falls from its feet there, its ragdoll built from that pose, as #561's did. A
/// kneeler kneels there for that frame and gets up in its next step. The guns it had put away on a chair are on it again (`draw_guns`).
pub(super) fn stand_up(m: &mut Player, visibility: &mut Query<&mut Visibility>, transforms: &mut Query<&mut Transform>) {
    draw_guns(m, visibility);
    let Some(sat) = m.seated.take() else { return };
    if let Some(root) = sat.root.filter(|_| m.dead) {
        shoves_along(m, root.w_axis.truncate());
    }
    let Some(standing) = sat.standing else { return };
    let Some(l) = m.loaded.as_ref() else { return };
    m.last_world = l.model.world(&standing);
    super::apply_pose(l, &standing, transforms);
}

/// `m` was killed in its seat, its model drawn there with its root at `sat`, and is set down now somewhere else: the shoves asked of its ragdoll
/// (play_ragdoll.rs `death_shoves`) go with it, each on the side of the body that was hit. Left where it sat, 2 or 3 m from where the ragdoll is
/// built at a hummer's door, they turned it about like a lever that long. **Reloaded's own**: nobody rides in the game.
fn shoves_along(m: &mut Player, sat: Vec3) {
    let by = m.position + Vec3::Y * (m.height + m.lift_now) - sat;
    m.shoves.iter_mut().for_each(|s| s.point += by);
}

/// Bends `legs` in `pose` (the model's frame: up +y, forward -z) so each ankle is on a floor `drop` m under the pelvis bone's joint
/// (`pelvis`), at its sole's height over it (`Leg::sole`), `ahead` m ahead of its hip joint (`FEET_AHEAD` in the bed) and `SPLAY / 2` out to
/// its side: the leads' chair (leads.md §5). The thigh and the calf are turned by play_reach.rs `two_bone`, the knee bent toward `knee` (the
/// model's up in the bed, so up and forward); the foot keeps the turn the pose gave it in the model's frame (flat, as it stands), not its
/// calf's.
fn bend(model: &Character, pelvis: usize, legs: &[Leg; 2], drop: f32, ahead: f32, knee: Vec3, pose: &mut [(Quat, Vec3)]) {
    let world = model.world(pose);
    let Some(floor) = world.get(pelvis).map(|w| w.w_axis.y - drop) else { return };
    for (leg, side) in legs.iter().zip([-1.0f32, 1.0]) {
        let world = model.world(pose);
        let (Some(hip), Some(foot)) = (world.get(leg.thigh), world.get(leg.foot)) else { continue };
        let (hip, flat) = (hip.w_axis.truncate(), foot.to_scale_rotation_translation().1);
        let ankle = Vec3::new(hip.x + side * SPLAY * 0.5, floor + leg.sole, hip.z - ahead);
        reach::two_bone(model, pose, Bones { clavicle: pelvis, upper: leg.thigh, fore: leg.calf, hand: leg.foot }, ankle, knee);
        reach::set_world_rot(model, pose, leg.foot, flat);
    }
}

/// The hull that a hummer's seats are measured in (play_vehicle_ai.rs `seat_local`): its box and its doors' middle along it. A seat with a place
/// of its own, a chopper's or a ship's, asks nothing of it: `Hull::default()`.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hull {
    lo: Vec3,
    hi: Vec3,
    door_z: f32,
}

impl From<&Vehicle> for Hull {
    /// `v`'s.
    fn from(v: &Vehicle) -> Hull {
        Hull { lo: v.hull.lo, hi: v.hull.hi, door_z: v.door_z }
    }
}

/// Where a seated rider is put (`place`): its model's root (the world's), its feet (`Player::position` is `GROUND` over them) and its
/// heading.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub root: Mat4,
    pub feet: Vec3,
    pub yaw: f32,
}

/// Where sitter `body`'s hips are in `seat` of a vehicle with hull `lo..hi` and its doors' middle at `door_z` (its frame), `w` of the way out
/// of the hummer's front passenger's window (0 to 1). Sat: the seat's own (play_vehicle_ai.rs `seat_local`), on a chair a little off them
/// where its head needs it (#984, play_vehicle_cab_pose.rs `Sitter::hips`). Out (#679): `LEAN_OUT` toward its door and `LEAN_RISE` up from its
/// place before the window (`at_window`, `LEAN_FIT`). Straight from the one to the other on the way.
fn hips_at(body: &Body, seat: Seat, lo: Vec3, hi: Vec3, door_z: f32, w: f32) -> Vec3 {
    // (#973: a chair turned off the vehicle's front has the sitter's own shift (lower, further back) in its frame)
    let own = body.sitter().zip(Chair::of(seat)).map_or(Vec3::ZERO, |(s, chair)| facing(seat) * s.hips(&chair));
    let sat = vehicle_ai::seat_local(seat, lo, hi, door_z).hips + own;
    sat.lerp(at_window(lo, hi, door_z) + body.lean_fit + Vec3::new(LEAN_OUT, LEAN_RISE, 0.0), w)
}

/// Where `p`'s hips are in `seat` of the vehicle with `hull` (m, the vehicle's frame: `hips_at`; a kneeler's its kneel's own, over the floor it
/// kneels on), and where its eyes are from them as it looks ahead of itself (m, its own frame: as measured, play_vehicle_cab_pose.rs
/// `Sitter::eyes`, or `UNSEEN_EYES` for a body that isn't): for the first-person view (#1002, play_vehicle_eyes.rs).
pub(super) fn eyes(p: &Player, hull: impl Into<Hull>, seat: Seat) -> (Vec3, Vec3) {
    let Hull { lo, hi, door_z } = hull.into();
    let body = p.loaded.as_ref().map(|l| &l.seated).filter(|b| b.drawn_in(seat));
    let kneels = body.is_some_and(|b| b.kneels(seat));
    let hips = match body {
        Some(b) if kneels => {
            let up = p.last_world.get(b.pelvis).map_or(0.0, |w| w.w_axis.y + p.lift_now - GROUND);
            vehicle_ai::kneel_local(seat, lo, hi, door_z) + Vec3::Y * up
        }
        Some(b) => hips_at(b, seat, lo, hi, door_z, 0.0),
        None => vehicle_ai::seat_local(seat, lo, hi, door_z).hips,
    };
    (hips, body.and_then(|b| b.sitter()).map_or(Vec3::Y * UNSEEN_EYES, |s| s.eyes()))
}

/// Where the neck of `p` is at the height of its eyes (m, the frame of `v`), drawn in `seat` of it as its body is posed this step and as
/// `place` is about to stand it: over its head's joint by as much as they are in its own measure (play_vehicle_cab_pose.rs
/// `Sitter::eyes_over_joint`). For the first-person view of one that aims from its seat (#1002, play_vehicle_eyes.rs): it goes round with its
/// aim, and out of the window with a front passenger. None for one that isn't drawn there yet or isn't measured.
pub(super) fn neck(p: &Player, v: &Vehicle, seat: Seat) -> Option<Vec3> {
    let l = p.loaded.as_ref()?;
    let (s, sitter) = (p.seated.as_ref().filter(|s| s.seat == seat)?, l.seated.sitter()?);
    let joint = |i: usize| p.last_world.get(i).map(|w| w.w_axis.truncate());
    let (head, up) = (joint(l.seated.head?)?, Vec3::Y * sitter.eyes_over_joint().y);
    let (lo, hi, door_z) = (v.hull.lo, v.hull.hi, v.door_z);
    if s.kneels {
        return Some(vehicle_ai::kneel_local(seat, lo, hi, door_z) + Vec3::Y * (p.lift_now - GROUND) + head + up);
    }
    let w = leant(p);
    let turn = facing(seat) * Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2 * w);
    Some(hips_at(&l.seated, seat, lo, hi, door_z, w) + turn * (head - joint(l.seated.pelvis)?) + up)
}

/// Puts rider `m`, drawn seated in `seat` of the hummer, chopper or ship with `hull` placed at `place` (play_vehicle_riders.rs `seat`, after the
/// drive; play_cockpit.rs `seat_pilot`, after the flight; play_chopper_board.rs `chair_seats` for a transport's cabin chair; play_ship_seats.rs
/// `keep` for a ship's), where it is now: the model turned with the whole of it (its pitch and roll too) and the
/// seat's way, a sitter's posed pelvis bone (`Player::last_world`, this frame's step) on its hips' point there (`hips_at`), a kneeler's floor
/// on the kneel's point (play_vehicle_ai.rs `kneel_local`: its root `GROUND` less its lift over it, along the hummer's up). Its feet: under
/// its hips (`GROUND`, straight down, as #561's `body_feet`), or the kneel's point. Its heading: the way it faces, across the ground.
/// `Player::seated`'s root is set. None for one not drawn seated in that seat (hidden, or its boarding frame: #561's place stands). A front
/// passenger leaning out of its window (#679, `leant`) is swivelled to face it (the hummer's +x) by how far it has leant.
pub(super) fn place(m: &mut Player, hull: impl Into<Hull>, seat: Seat, place: Mat4) -> Option<Spot> {
    let Hull { lo, hi, door_z } = hull.into();
    let kneels = m.seated.as_ref().filter(|s| s.seat == seat)?.kneels;
    let w = leant(m);
    let l = m.loaded.as_ref()?;
    let turn = place.to_scale_rotation_translation().1;
    let (root, feet, faces) = if kneels {
        let at = place.transform_point3(vehicle_ai::kneel_local(seat, lo, hi, door_z));
        (Mat4::from_rotation_translation(turn, at + turn * Vec3::Y * (m.lift_now - GROUND)), at, turn)
    } else {
        let hips = place.transform_point3(hips_at(&l.seated, seat, lo, hi, door_z, w));
        let swivel = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2 * w);
        let r = (turn * facing(seat) * swivel).normalize();
        let pelvis = m.last_world.get(l.seated.pelvis)?.w_axis.truncate();
        (Mat4::from_rotation_translation(r, hips - r * pelvis), hips + Vec3::Y * GROUND, r)
    };
    if let Some(s) = m.seated.as_mut() {
        s.root = Some(root);
    }
    Some(Spot { root, feet, yaw: super::vehicles::heading_yaw(faces * Vec3::NEG_Z) })
}

/// Where `u`'s model is drawn while it sits in a seat of a hummer, a chopper or a ship, at its controls too (`Seated::root`, as `place` last
/// put it): play_damage.rs `model_root` takes it over the standing frame, so a shot finds its part on the body as drawn (`struck_bone`'s
/// surfaces and nearest part), and the head's node is where it is drawn (play_reticle.rs `head_point`). None for anyone else. (A chopper's pilot
/// was left out of it until 2027-01-01, while nothing could hit him in there.)
pub(super) fn root(u: &Player) -> Option<Mat4> {
    u.seated.as_ref().and_then(|s| s.root)
}

/// Whether `p` is drawn in its seat (placed seated at least once: `place`): what keeps a rider's body shown (play_vehicles.rs `hidden`,
/// play_vehicle_riders.rs `seat`), under a cutscene's camera too.
pub(super) fn shown(p: &Player) -> bool {
    root(p).is_some()
}

/// One sat in `seat`, its model drawn with its root at `root` (`shown`), for the unit tests of what a rider sees.
#[cfg(test)]
pub(super) fn drawn_at(seat: Seat, root: Mat4) -> Seated {
    Seated { seat, kneels: false, root: Some(root), standing: None, lean: 0.0, busy: 0.0, hold: 0.0, round: 0.0, aim_yaw: None }
}

/// The points the AI sees rider `m` at (play_vehicle_ai.rs `watch`): where it is drawn seated, its posed pelvis bone (the hips) and its
/// head bone (the head; the seat's own where the model has none), and its feet (a kneeler's floor, under its root; a sitter's the
/// seat's, `fallback`); `fallback`, the seat's own points (`seat_points`), for one not drawn seated. The seat's head is 0.65 m over its
/// hips, the posed head bone 0.59-0.80 (leads.md §5): the rays' slack round the points the AI aims at (play_vehicle_ai.rs `SEAT_END`) is
/// 0.10 m, so the posed bones are what its shots are aimed at.
pub(super) fn points(m: &Player, fallback: SeatPoints) -> SeatPoints {
    let (Some(s), Some(root), Some(l)) = (m.seated.as_ref(), root(m), m.loaded.as_ref()) else { return fallback };
    let at = |i: usize| m.last_world.get(i).map(|w| root.transform_point3(w.w_axis.truncate()));
    let Some(hips) = at(l.seated.pelvis) else { return fallback };
    let head = l.seated.head.and_then(at).unwrap_or(fallback.head);
    let feet = if s.kneels { root.transform_point3(Vec3::Y * (GROUND - m.lift_now)) } else { fallback.feet };
    SeatPoints { hips, head, feet }
}

/// Whether a hummer placed at `place` has rolled over far enough to throw its riders out (`THROWN_TILT`, the product owner's "past about
/// 90 degrees"): its up's height in the world under the tilt's cosine.
pub(super) fn overturned(place: Mat4) -> bool {
    place.transform_vector3(Vec3::Y).normalize_or_zero().y < THROWN_TILT.to_radians().cos()
}

/// The guns of a character's that aren't drawn while it sits on a chair (`Player::guns_away`, play.rs `weapon_fx`): what `guns_away`
/// last asked, and which of its weapons that hid (a bit each, `draw_guns`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Away {
    pub(super) now: (bool, bool),
    pub(super) which: u32,
}

/// A rider thrown out of an overturned hummer (`Player::thrown_out`, see the module notes): limp at the spot it was set down on, then
/// getting up where it lies.
pub(super) struct Thrown {
    /// the push it was thrown with (the world's, m/s): its ragdoll's start (`ragdoll::Start::Death`'s velocity)
    velocity: Vec3,
    /// its limp body, built at the next update after the throw (`tumble`), and the frame it is built in (its model's root, `throw`'s)
    ragdoll: Option<ragdoll::Ragdoll>,
    frame: Mat4,
    /// seconds since the ragdoll was built
    time: f32,
    /// whether its thud on the ground has sounded (play.rs `body_thud`)
    thud: bool,
    /// the pose it lay in as it began to get up (local, its root bone moved under where it now stands); None while it lies limp
    lying: Option<Vec<(Quat, Vec3)>>,
}

/// Rider `m`, just set down at its door spot out of an overturned hummer (play_vehicle_riders.rs `seat`, `get_out`), is thrown: at
/// `velocity` (the hummer's own at its seat, play_driving.rs `Car::velocity_at`) and `THROW_OUT` along `out` (across the ground, away from
/// the hull). It is drawn from now in the pose its last step drew (seated), set down on the ground there: its root at its heading, its
/// lowest skinned vertex in that pose (play.rs `lowest_vertex`: a sitter's soles, a kneeler's knee) on the spot's ground, so a sitter
/// lands sitting rather than in the air at a standing body's height (the first build's: its chair a standing body's 0.6 m up for the two
/// frames before its ragdoll fell). Its ragdoll is built there at the next update (`tumble`). Nothing it was doing goes on; the guns it had
/// put away in the cab are on it again (`draw_guns`).
pub(super) fn throw(m: &mut Player, velocity: Vec3, out: Vec3, visibility: &mut Query<&mut Visibility>, transforms: &mut Query<&mut Transform>) {
    draw_guns(m, visibility);
    let out = Vec3::new(out.x, 0.0, out.z).normalize_or_zero();
    let ground = m.position + Vec3::Y * GROUND;
    let lowest = m.loaded.as_ref().map_or(f32::MAX, |l| super::lowest_vertex(&l.model, &m.last_world));
    let up = if lowest == f32::MAX { m.height + m.lift_now - GROUND } else { -lowest };
    let frame = Mat4::from_rotation_translation(Quat::from_rotation_y(m.yaw), ground + Vec3::Y * up);
    if let Some(Ok(mut tr)) = m.loaded.as_ref().map(|l| transforms.get_mut(l.root)) {
        let (_, q, at) = frame.to_scale_rotation_translation();
        (tr.translation, tr.rotation) = (at, q);
    }
    m.thrown_out = Some(Thrown { velocity: velocity + out * THROW_OUT, ragdoll: None, frame, time: 0.0, thud: false, lying: None });
    m.seated = None;
    m.action = Action::None;
    m.crouch_wanted = false;
}

/// The push `m` was thrown with, for the log (`throw`).
pub(super) fn thrown_at(m: &Player) -> Option<Vec3> {
    m.thrown_out.as_ref().map(|t| t.velocity)
}

/// Whether `u` lies limp, thrown out of a hummer (`Thrown`, before it gets up), alive: play.rs keeps it out of the step, the AI, the
/// bodies that meet and stand on a floor, and the sight list's targets; a shot passes it (`ray_body`); its controls are off
/// (play_script.rs `blocks_input`). One dead is a corpse (`corpse`), as any dead body.
pub(super) fn lying(u: &Player) -> bool {
    !u.dead && u.thrown_out.as_ref().is_some_and(|t| t.lying.is_none())
}

/// A thrown body's ragdoll, while it has one: where its head is (play_reticle.rs `head_point`) and what takes up the ground
/// (play_vehicle_riders.rs `takes_up`).
pub(super) fn ragdoll(u: &Player) -> Option<&ragdoll::Ragdoll> {
    u.thrown_out.as_ref().and_then(|t| t.ragdoll.as_ref())
}

/// The same ragdoll while `u` lies limp by it, alive (`lying`), to change: a placed door that shuts on it (#725,
/// play_placed_doors.rs `lie_through`).
pub(super) fn limp(u: &mut Player) -> Option<&mut ragdoll::Ragdoll> {
    if !lying(u) {
        return None;
    }
    u.thrown_out.as_mut().and_then(|t| t.ragdoll.as_mut())
}

/// Bone `i`'s frame in the world as drawn while `u` lies limp (`lying`): its ragdoll's. What a blade's sweep, a blast and a liquid meet
/// of it (play_damage.rs `bone_frame`: its hit parts), as the crosshair's head reads its head (`ragdoll`). None for anyone else.
pub(super) fn lying_bone(u: &Player, i: usize) -> Option<Mat4> {
    ragdoll(u).filter(|_| lying(u)).and_then(|r| r.bone_frame(i))
}

/// `u`, lying limp, has been set down `by` (m, world) from where it lay, out of a hummer that landed on it or of a wreck's doors
/// (play_vehicle_wreck.rs `set_down`, #635's righting and the wreck): its ragdoll moved with it, as it is, so the move holds (its place
/// is its ragdoll's root each frame, `tumble`: the review of #668 found its place alone moved, put back under the hull the next frame,
/// where it would get up). Nothing for anyone else.
pub(super) fn moved(u: &mut Player, by: Vec3) {
    if !lying(u) {
        return;
    }
    let Some(t) = u.thrown_out.as_mut() else { return };
    match t.ragdoll.as_mut() {
        Some(r) => r.shift(by),
        // (thrown this frame: its ragdoll is built at the next update where the throw set it down, `Thrown::frame`)
        None => t.frame = Mat4::from_translation(by) * t.frame,
    }
}

/// `u` died thrown (play.rs `update_player`'s bodies' loop, `l` its model, `game` the data): it is a corpse now. Lying limp, its
/// ragdoll goes on as the corpse's, its body a thing's (the level's blockers let a corpse through, #298), and the thud it has made is
/// the corpse's (`Player::thud`: the review of #668 heard a second); dead before its ragdoll was built (in the frame it was thrown),
/// the corpse's is built where `throw` set it down, sat on the ground at its push, its root put there; getting up, None: the corpse's
/// is built as any death's, from the pose drawn (`tumble` keeps `Player::last_world` the blend's).
pub(super) fn corpse(u: &mut Player, l: &Loaded, game: &Game, transforms: &mut Query<&mut Transform>) -> Option<ragdoll::Ragdoll> {
    let t = u.thrown_out.take()?;
    if t.lying.is_some() {
        return None;
    }
    if let Some(r) = t.ragdoll {
        u.thud |= t.thud;
        return Some(r.as_body(world::Body::Thing));
    }
    if u.last_world.is_empty() {
        return None;
    }
    if let Ok(mut tr) = transforms.get_mut(l.root) {
        let (_, q, at) = t.frame.to_scale_rotation_translation();
        (tr.translation, tr.rotation) = (at, q);
    }
    let start = ragdoll::Start::Death { velocity: t.velocity };
    Some(ragdoll::Ragdoll::new(&l.model, &u.last_world, t.frame, &ragdoll::parts(game, u), start, u.position.y + GROUND))
}

/// A thrown body's frame (play.rs `update_player`'s bodies' loop, after the steps; `land` is its surface's landing sounds): its ragdoll
/// built the first time (from `Player::last_world` in the frame `throw` set it down in, its body the living's kind for the level's
/// blockers, `world::Mover::body`), stepped and drawn while it lies, its place (`Player::position`) kept over where its root lies (past the
/// edge of a map that ends at its ground, over nothing, going down with it: it doesn't get up there, and dies DEATH_DEPTH under the floor,
/// play_editor_edge.rs `place_thrown`), its thud sounded once; at `DOWN_TIME` it stands up there (its clips dropped, its lying pose kept under its new place), and over `GET_UP_TIME`
/// its joints, which its step has written again, are blended from that pose into the step's, `Player::last_world` kept the blend's (a
/// death meanwhile builds its ragdoll from the pose drawn, `corpse`); then it is done.
pub(super) fn tumble(u: &mut Player, l: &Loaded, game: &Game, dt: f32, transforms: &mut Query<&mut Transform>, land: &[u32]) {
    let Some(mut t) = u.thrown_out.take() else { return };
    let frame = |u: &Player| Mat4::from_rotation_translation(Quat::from_rotation_y(u.yaw), u.position + Vec3::Y * (u.height + u.lift_now));
    if t.ragdoll.is_none() {
        if u.last_world.is_empty() {
            return;
        }
        if let Ok(mut tr) = transforms.get_mut(l.root) {
            let (_, q, at) = t.frame.to_scale_rotation_translation();
            (tr.translation, tr.rotation) = (at, q);
        }
        let start = ragdoll::Start::Death { velocity: t.velocity };
        t.ragdoll = Some(ragdoll::Ragdoll::new(&l.model, &u.last_world, t.frame, &ragdoll::parts(game, u), start, u.position.y + GROUND)
            .as_body(world::Mover::of(u.controlled).body()));
    }
    let Some(r) = t.ragdoll.as_mut() else { return };
    t.time += dt;
    match t.lying.as_ref() {
        None => {
            // (control may pass to or from it while it lies: the blockers' kind follows)
            r.set_body(world::Mover::of(u.controlled).body());
            r.step(dt);
            super::apply_pose(l, &r.local_pose(), transforms);
            let mut at = None;
            super::body_thud(r, &mut t.thud, &mut at, land, &mut u.sound_queue, &mut u.rng);
            // (its place over its root, on the floor under it; past the edge of a map that ends at its ground, over nothing, going
            // down with its body instead, not getting up, and dead DEATH_DEPTH under the floor as anyone gone over the edge, its
            // ragdoll going on as the corpse's: #662's note on #674, play_editor_edge.rs `place_thrown`)
            let falling = super::editor_edge::place_thrown(world::arena().as_deref(), u, r.root(), r.floor_at_root(), game);
            if t.time >= DOWN_TIME && !falling {
                // up where it lies: its lying pose under the standing frame it is now at (the yaw it was set down facing)
                (u.height, u.vy, u.air_velocity, u.last_velocity) = (0.0, 0.0, Vec3::ZERO, Vec3::ZERO);
                u.layers.clear();
                (u.action, u.gait) = (Action::None, Gait::Idle);
                u.lift_now = l.lift;
                let mut lying = r.local_pose();
                let now = frame(u);
                if let Some(b) = l.model.parent.iter().position(|p| p.is_none()).filter(|&b| b < lying.len()) {
                    let m = now.inverse() * t.frame * Mat4::from_rotation_translation(lying[b].0, lying[b].1);
                    let (_, q, at) = m.to_scale_rotation_translation();
                    lying[b] = (q.normalize(), at);
                }
                if let Ok(mut tr) = transforms.get_mut(l.root) {
                    let (_, q, at) = now.to_scale_rotation_translation();
                    (tr.translation, tr.rotation) = (at, q);
                }
                super::apply_pose(l, &lying, transforms);
                u.last_world = l.model.world(&lying);
                t.lying = Some(lying);
            }
        }
        Some(lying) => {
            let w = ((t.time - DOWN_TIME) / GET_UP_TIME).clamp(0.0, 1.0);
            let w = w * w * (3.0 - 2.0 * w);
            // (the pose drawn, kept as its `last_world`: what a death meanwhile builds its ragdoll from, `corpse`; the step's own
            // standing pose popped the body upright for a frame: the review of #668)
            let mut drawn = lying.clone();
            for (i, (e, (q0, t0))) in l.joints.iter().zip(lying).enumerate() {
                if let Ok(mut tr) = transforms.get_mut(*e) {
                    let q1 = if q0.dot(tr.rotation) < 0.0 { -tr.rotation } else { tr.rotation };
                    tr.rotation = q0.slerp(q1, w);
                    tr.translation = t0.lerp(tr.translation, w);
                    drawn[i] = (tr.rotation, tr.translation);
                }
            }
            u.last_world = l.model.world(&drawn);
            if t.time >= DOWN_TIME + GET_UP_TIME {
                return;
            }
        }
    }
    u.thrown_out = Some(t);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test leg model, in the model's frame (up +y, forward -z): the pelvis (0) at the origin, each leg's thigh (1, 4) 0.1 m to its
    /// side and 0.05 down, its calf (2, 5) 0.45 under the thigh, its foot (3, 6) 0.42 under the calf, standing straight.
    fn legs() -> (Character, [Leg; 2], Vec<(Quat, Vec3)>) {
        let n = 7;
        let model = Character {
            bones: (0..n as u32).collect(), parent: vec![None, Some(0), Some(1), Some(2), Some(0), Some(4), Some(5)],
            bind_rows: vec![Mat3::IDENTITY; n], bind_pos: vec![Vec3::ZERO; n], parent_point: vec![Vec3::ZERO; n],
            child_point: vec![Vec3::ZERO; n], inverse_bind: vec![Mat4::IDENTITY; n], geosets: vec![], anims: vec![], face_anims: vec![],
            default_face: None, face: None, hardpoints: Default::default(), part_collision: vec![vec![]; n].into(), part_mass_centre: vec![None; n],
            part_spheres: vec![None; n], bounds: None,
        };
        let legs = [Leg { thigh: 1, calf: 2, foot: 3, sole: 0.08 }, Leg { thigh: 4, calf: 5, foot: 6, sole: 0.08 }];
        let pose = [Vec3::ZERO, Vec3::new(-0.1, -0.05, 0.0), Vec3::new(0.0, -0.45, 0.0), Vec3::new(0.0, -0.42, 0.0),
                    Vec3::new(0.1, -0.05, 0.0), Vec3::new(0.0, -0.45, 0.0), Vec3::new(0.0, -0.42, 0.0)]
            .map(|t| (Quat::IDENTITY, t)).to_vec();
        (model, legs, pose)
    }

    /// The chair (leads.md §5), on the bed's side box: each ankle `FEET_AHEAD` ahead of its hip, `SPLAY / 2` out, at its sole's height over
    /// a floor the bed's 0.461 m under the pelvis; the knee up and ahead of both, the thigh near level; the foot as flat as it stood; the
    /// pelvis and the hips where they were.
    #[test]
    fn a_sitter_puts_its_feet_on_the_floor_ahead() {
        let (model, legs, mut pose) = legs();
        let before = model.world(&pose);
        let drop = vehicle_ai::BED_HIPS;
        assert!((drop - 0.461).abs() < 1e-3, "{drop}");
        bend(&model, 0, &legs, drop, vehicle_ai::FEET_AHEAD, Vec3::Y, &mut pose);
        let world = model.world(&pose);
        let at = |i: usize| world[i].w_axis.truncate();
        for (leg, side) in legs.iter().zip([-1.0f32, 1.0]) {
            let (hip, knee, ankle) = (at(leg.thigh), at(leg.calf), at(leg.foot));
            assert!(hip.abs_diff_eq(before[leg.thigh].w_axis.truncate(), 1e-5), "the hip stays: {hip}");
            let want = Vec3::new(hip.x + side * SPLAY * 0.5, -drop + leg.sole, hip.z - vehicle_ai::FEET_AHEAD);
            assert!(ankle.abs_diff_eq(want, 1e-3), "the ankle at {ankle}, wanted {want}");
            assert!(knee.y > ankle.y && knee.z < hip.z && knee.y > hip.y - 0.2, "the knee up and ahead: {knee}");
            assert!((knee - hip).length() > 0.449 && (ankle - knee).length() > 0.419, "the bones keep their lengths");
            let foot = world[leg.foot].to_scale_rotation_translation().1;
            assert!(foot.angle_between(Quat::IDENTITY) < 1e-3, "the foot stays flat: {foot}");
        }
        assert!(at(0).abs_diff_eq(Vec3::ZERO, 1e-6));
    }

    /// The cab's riders and the chopper's pilot face the front (the model's -z); the bed's left one faces +x, the right one -x: each toward
    /// the middle line from its side box (play_vehicle_ai.rs `seat_local`: the left box at -x).
    #[test]
    fn the_bed_riders_face_each_other() {
        let forward = |s: Seat| facing(s) * Vec3::NEG_Z;
        assert!([Seat::Front, Seat::Driver, Seat::Pilot].iter().all(|&s| forward(s).abs_diff_eq(Vec3::NEG_Z, 1e-6)));
        assert!(forward(Seat::BackLeft).abs_diff_eq(Vec3::X, 1e-6), "{}", forward(Seat::BackLeft));
        assert!(forward(Seat::BackRight).abs_diff_eq(Vec3::NEG_X, 1e-6), "{}", forward(Seat::BackRight));
    }

    /// The riders are thrown out once the hummer's up leans `THROWN_TILT` (80 degrees) from the world's: on its side or its roof, not
    /// over a bump or a slope, nor tilted as far as #635's line for Y (45 degrees).
    #[test]
    fn a_hummer_on_its_side_throws_its_riders() {
        let rolled = |deg: f32| Mat4::from_rotation_translation(Quat::from_rotation_z(deg.to_radians()), Vec3::new(20.0, 16.9, -23.0));
        for deg in [0.0, 20.0, 45.0, 60.0, 79.0] {
            assert!(!overturned(rolled(deg)) && !overturned(rolled(-deg)), "{deg}");
        }
        for deg in [81.0, 90.0, 120.0, 180.0] {
            assert!(overturned(rolled(deg)) && overturned(rolled(-deg)), "{deg}");
        }
        let pitched = Mat4::from_rotation_translation(Quat::from_rotation_x(1.6), Vec3::ZERO);
        assert!(overturned(pitched), "on its nose");
    }

    /// Who kneels (#984): a kneeler in the bed's seats alone, sitting on a chair; a sitter nowhere.
    #[test]
    fn a_kneeler_sits_on_a_chair() {
        let body = |posture: Posture| Body { posture, pelvis: 0, head: None, clavicles: [None; 2], lean_fit: Vec3::ZERO, chair: OnceLock::new() };
        let kneeler = body(Posture::Kneel);
        assert_eq!([Seat::Driver, Seat::Front, Seat::Pilot, Seat::BackLeft, Seat::BackRight].map(|s| kneeler.kneels(s)), [false, false, false, true, true]);
        let (_, legs, _) = legs();
        assert!(!body(Posture::Sit(legs)).kneels(Seat::BackLeft));
    }

    /// The guns on a chair (#984, `guns_away`): none of the driver's, of the pilot's or of a sat front passenger's is drawn; leaning out, the
    /// one in its hand is from the start and those on its back once it is half way out. All of a bed rider's are, and of anyone's on foot.
    #[test]
    fn guns_are_put_away_on_a_chair() {
        let away = |seat: Seat, lean: f32| guns_away(&Player { seated: Some(sat(seat, lean)), ..Player::new(1) });
        assert_eq!([Seat::Driver, Seat::Pilot, Seat::Front].map(|s| away(s, 0.0)), [(true, true); 3]);
        assert_eq!((away(Seat::Front, 0.1), away(Seat::Front, 0.5)), ((false, true), (false, false)));
        assert_eq!((away(Seat::BackLeft, 0.0), guns_away(&Player::new(1))), ((false, false), (false, false)));
    }

    /// The hands of one on a chair (#984, `hands_step`): off the wheel or its thighs over `HANDS_TIME` as it uses a medkit, back after.
    #[test]
    fn hands_leave_their_place_for_a_medkit() {
        let mut p = Player { seated: Some(sat(Seat::Front, 0.0)), using: Some(0.0), ..Player::new(1) };
        let busy = |p: &Player| p.seated.as_ref().map(|s| s.busy);
        hands_step(&mut p, HANDS_TIME / 2.0);
        assert_eq!(busy(&p), Some(0.5));
        hands_step(&mut p, HANDS_TIME);
        assert_eq!(busy(&p), Some(1.0));
        p.using = None;
        hands_step(&mut p, HANDS_TIME);
        assert_eq!(busy(&p), Some(0.0));
    }

    /// Whoever is drawn in a seat has his parts there for what hits him (`root`, play_damage.rs `model_root`), at the controls as in a passenger's: a
    /// hummer's driver, and a chopper's pilot, whose place stays where he got in (#985). Not before his seat has placed him.
    #[test]
    fn whoever_is_drawn_in_a_seat_is_hit_there() {
        let at = Mat4::from_translation(Vec3::new(300.0, 80.0, -40.0));
        for seat in [Seat::Driver, Seat::Pilot, Seat::Front, Seat::BackLeft, Seat::Chair(1)] {
            let him = Player { seated: Some(Seated { root: Some(at), ..sat(seat, 0.0) }), ..Player::new(1) };
            assert!(shown(&him) && root(&him) == Some(at) && super::super::damage::model_root(&him) == at, "{seat:?}");
            let boarding = Player { seated: Some(sat(seat, 0.0)), ..Player::new(1) };
            assert!(!shown(&boarding) && root(&boarding).is_none(), "{seat:?}: not before his seat has placed him");
        }
    }

    /// What killed him in his seat is asked of his ragdoll on the same side of his body where he is set down: here at a door, 2.5 m out and on lower ground.
    #[test]
    fn a_shove_goes_with_who_was_killed_in_his_seat() {
        let sat = Vec3::new(10.0, 2.0, -5.0);
        let mut him = Player { dead: true, position: Vec3::new(12.5, 1.0, -5.0), ..Player::new(1) };
        ragdoll::death_shoves(&mut him, ragdoll::Target::Root, sat + Vec3::new(0.2, 0.3, 0.0), Vec3::NEG_X, 40.0, 1, 2.0);
        let hit = |p: &Player| p.shoves[0].point;
        let before = (hit(&him), him.shoves[0].dir);
        shoves_along(&mut him, sat);
        assert!((hit(&him) - him.position).distance(before.0 - sat) < 1e-5, "{:.3} by {:.3}", hit(&him), him.position);
        assert_eq!(him.shoves[0].dir, before.1, "the way it came from is the world's");
    }

    /// The product owner's list rides hidden by its motion sets' names: the hunter lord, the hounds and the Shadoon (the names' hashes are
    /// the sets' `<motion-sequence name>`s, read from the data: hunter_lord 12c18328, hound ffe47d97, shadoon 0e5d21d3, shadoon_head
    /// 115268fc). At a chopper's sticks and in the large ships the hunter lord is drawn (#985, #983), and no other of them: in the ships those are told
    /// that they can't sit (`can_sit`). Whoever isn't on the list is in every seat.
    #[test]
    fn the_hidden_sets_are_the_product_owners() {
        let hashes: Vec<u32> = HIDDEN_SETS.iter().map(|n| h(n)).collect();
        assert_eq!(hashes, vec![0x12c18328, 0xffe47d97, 0x0e5d21d3, 0x115268fc]);
        let (model, ..) = body_of("tex");
        let drawn = |set: &str| {
            let body = Body::new(&model, &Game::empty(default()), None, None, Some(h(set)), None);
            [Seat::Driver, Seat::Front, Seat::BackLeft, Seat::BackRight, Seat::Pilot, Seat::Ship(ship_kit::Model::Atlas, 0)].map(|s| body.drawn_in(s))
        };
        assert_eq!(drawn("hunter_lord"), [false, false, false, false, true, true]);
        assert!(["hound", "shadoon", "shadoon_head"].iter().all(|set| drawn(set) == [false; 6]));
        assert_eq!(drawn("tex"), [true; 6]);
    }

    /// A rider in `seat`, sat (not kneeling), leant out by `lean` (#679).
    fn sat(seat: Seat, lean: f32) -> Seated {
        Seated { seat, kneels: false, root: None, standing: None, lean, busy: 0.0, hold: 0.0, round: 0.0, aim_yaw: None }
    }

    /// A bed rider's turn to a target behind it (#679, `ROUND_FROM` 150 degrees): it takes the target's own side while the target is within
    /// 150 degrees of its front, and past that keeps the way round it last turned, going on beyond straight behind rather than swinging
    /// back.
    #[test]
    fn a_target_behind_a_bed_rider_keeps_its_way_round() {
        let tau = std::f32::consts::TAU;
        assert_eq!(way_round(0.5, 0.0), (0.5, 1.0), "its first turn sets the way round");
        assert_eq!(way_round(-0.5, 1.0), (-0.5, -1.0), "ahead of it, the target's own side");
        assert_eq!(way_round(2.5, -1.0), (2.5, 1.0), "143 degrees round: still the target's side");
        let (rel, round) = way_round(2.9, -1.0);
        assert!((rel - (2.9 - tau)).abs() < 1e-6 && round == -1.0, "166 degrees round on the other side: on round ({rel}, {round})");
        let (rel, round) = way_round(-2.9, 1.0);
        assert!((rel - (tau - 2.9)).abs() < 1e-6 && round == 1.0, "({rel}, {round})");
        assert_eq!(way_round(2.9, 1.0), (2.9, 1.0), "behind it on the side it turned to");
    }

    /// The aim's reach in a seat (#679): a bed rider's spine turns `BED_TWIST` (with its hips' 60 degrees a target straight behind it is in
    /// reach), the front passenger's and anyone's on foot the aim's own; the pitch is the aim's own for everyone.
    #[test]
    fn a_bed_rider_turns_further_than_one_on_foot() {
        let at = |seat: Option<Seat>| Player { seated: seat.map(|s| sat(s, 0.0)), ..Player::new(1) };
        assert_eq!(aim_limits(&at(Some(Seat::BackLeft))), (BED_TWIST, AIM_PITCH));
        assert_eq!(aim_limits(&at(Some(Seat::BackRight))), (BED_TWIST, AIM_PITCH));
        assert_eq!(aim_limits(&at(Some(Seat::Front))), (AIM_YAW, AIM_PITCH));
        assert_eq!(aim_limits(&at(None)), (AIM_YAW, AIM_PITCH));
        assert!(BED_TWIST + HIPS_MAX.to_radians() > std::f32::consts::PI, "a target straight behind is in reach");
    }

    /// The front passenger leans out over `LEAN_TIME` while it aims and sits back in over as long once it doesn't (#679, `lean_step`),
    /// eased (`leant`); a bed rider and a kneeler never lean.
    #[test]
    fn the_front_passenger_leans_out_to_aim_and_back_in_after() {
        let mut p = Player { seated: Some(sat(Seat::Front, 0.0)), ..Player::new(1) };
        let dt = LEAN_TIME / 4.0;
        lean_step(&mut p, true, dt);
        assert!((leant(&p) - 0.15625).abs() < 1e-5, "a quarter of the way, eased: {}", leant(&p));
        for _ in 0..5 {
            lean_step(&mut p, true, dt);
        }
        assert_eq!(leant(&p), 1.0, "out, and no further");
        for _ in 0..4 {
            lean_step(&mut p, false, dt);
        }
        assert!(leant(&p).abs() < 1e-6, "back in after as long: {}", leant(&p));
        let mut bed = Player { seated: Some(sat(Seat::BackRight, 0.0)), ..Player::new(1) };
        lean_step(&mut bed, true, LEAN_TIME);
        assert_eq!(leant(&bed), 0.0);
        let mut kneeler = Player { seated: Some(Seated { kneels: true, ..sat(Seat::Front, 0.0) }), ..Player::new(1) };
        lean_step(&mut kneeler, true, LEAN_TIME);
        assert_eq!(leant(&kneeler), 0.0);
    }

    /// The hull's box and its doors' middle as the levels' hummers have them (play_vehicle_ai.rs's tests, sdm_e10's).
    const HULL: (Vec3, Vec3) = (Vec3::new(-1.72, 0.01, -2.88), Vec3::new(1.73, 2.27, 2.97));
    const DOOR_Z: f32 = -0.42;

    /// The test leg model (`legs`) with the Biped's names, as `Body::new` makes it for a type whose clips are of animation set `anim`: its
    /// soles at `SOLE_FALLBACK`, there being no skin to measure.
    fn body_of(anim: &str) -> (Character, Body, [Leg; 2], Vec<(Quat, Vec3)>) {
        let (model, _, pose) = legs();
        let names = ["Pelvis", "L Thigh", "L Calf", "L Foot", "R Thigh", "R Calf", "R Foot"];
        let model = Character { bones: names.iter().map(|n| h(&format!("Bip01 {n}"))).collect(), ..model };
        let body = Body::new(&model, &Game::empty(default()), None, None, None, Some(h(anim)));
        let Posture::Sit(legs) = body.posture else { panic!("{body:?}") };
        (model, body, legs, pose)
    }

    /// **A front passenger leant out of its window is where #679 had it** (the numbers of main's 9ecbe231, before #984 moved its seat; the
    /// product owner approved the cab's seat for one sitting, not another lean): its hips 1.1175 m from the hull's middle, 1.6 up, at the
    /// doors' middle, and the soles under them on the hull's floor, 0.693 up; everyone on Brutus's clips, he and the Ferals, 0.08 m lower and
    /// 0.12 further back (`LEAN_FIT`), and nobody else. Its ankles are 0.1 ahead of its hip joints and 0.06 out from them, its knees toward
    /// the window, its feet flat; and all but its legs is as the step has it. Sat, it is on its seat, whoever it is.
    #[test]
    fn a_leaning_passenger_is_where_it_was_before_the_cab() {
        for (anim, down, back) in [("tex", 0.0f32, 0.0f32), ("brutus", 0.08, 0.12)] {
            let (model, body, legs, step) = body_of(anim);
            let at = hips_at(&body, Seat::Front, HULL.0, HULL.1, DOOR_Z, 1.0);
            assert!(at.abs_diff_eq(Vec3::new(1.1175, 1.6 - down, -0.42 + back), 1e-5), "{anim}: {at}");
            assert_eq!(hips_at(&body, Seat::Front, HULL.0, HULL.1, DOOR_Z, 0.0), vehicle_ai::seat_local(Seat::Front, HULL.0, HULL.1, DOOR_Z).hips);
            let mut pose = step.clone();
            lean_out(&model, &body, &legs, &mut pose);
            let world = model.world(&pose);
            let joint = |i: usize| world[i].w_axis.truncate();
            for (leg, side) in legs.iter().zip([-1.0f32, 1.0]) {
                let (hip, knee, ankle) = (joint(leg.thigh), joint(leg.calf), joint(leg.foot));
                assert!((at.y + ankle.y - 0.08 - 0.693).abs() < 1e-3, "{anim}: its sole at {}", at.y + ankle.y - 0.08);
                assert!((ankle - hip).xz().abs_diff_eq(Vec2::new(side * 0.06, -0.1), 1e-3), "{anim}: {hip} {ankle}");
                assert!(knee.z < hip.z.min(ankle.z) - 0.1, "{anim}: its knee toward the window: {hip} {knee} {ankle}");
                assert!(world[leg.foot].to_scale_rotation_translation().1.angle_between(Quat::IDENTITY) < 1e-3);
            }
            assert_eq!(pose[0], step[0]);
        }
    }

    /// On its way out (`between`, `hips_at`) a front passenger goes over from its seat's pose to the lean's: at either end it is that pose; the
    /// soles go straight from the seat's floor to the lean's, never under either, and its feet no further ahead or back than at an end.
    #[test]
    fn a_lean_takes_the_feet_along_the_floor() {
        let (model, body, legs, step) = body_of("tex");
        let (mut sat, mut out) = (step.clone(), step);
        bend(&model, 0, &legs, vehicle_ai::SEAT_HIPS - vehicle_ai::SEAT_FLOOR, 0.47, Vec3::Y, &mut sat);
        lean_out(&model, &body, &legs, &mut out);
        let on_the_way = |w: f32| {
            let mut pose = sat.clone();
            between(&model, 0, &legs, &out, w, &mut pose);
            pose
        };
        let same = |a: &[(Quat, Vec3)], b: &[(Quat, Vec3)]| a.iter().zip(b).all(|(a, b)| a.0.angle_between(b.0) < 2e-3 && a.1 == b.1);
        assert!(same(&on_the_way(0.0), &sat) && same(&on_the_way(1.0), &out));
        for k in 0..=20 {
            let w = k as f32 / 20.0;
            let world = model.world(&on_the_way(w));
            for leg in &legs {
                let ankle = world[leg.foot].w_axis.truncate();
                let sole = hips_at(&body, Seat::Front, HULL.0, HULL.1, DOOR_Z, w).y + ankle.y - leg.sole;
                assert!((sole - (vehicle_ai::SEAT_FLOOR * (1.0 - w) + LEAN_FLOOR * w)).abs() < 1e-3, "{w}: {sole}");
                assert!(ankle.z < -LEAN_FEET + 1e-3 && ankle.z > -0.47 - 1e-3, "{w}: {ankle}");
            }
        }
    }

    /// Where the front passenger's gun would be once leant out of its window (#679, `out_of_window`, what the AI's line out is tested
    /// from): its shoulders through the window's opening (past the cab's walls, 1.34 to 1.38 m from the middle line, between the sill
    /// 1.74 m up and the top 2.26), and the muzzle `OUT_REACH` from them toward the target, outside the cab, for a target straight out of
    /// the window, 79 degrees round toward the front or the back, 5 m up or 1 m down. Only a front passenger that sits leans (`leans`).
    #[test]
    fn the_front_passengers_gun_is_out_of_its_window_once_leant() {
        let hips = at_window(HULL.0, HULL.1, DOOR_Z);
        let tilt = LEAN_TILT.to_radians();
        let shoulders = hips + Vec3::new(LEAN_OUT + OUT_SPINE * tilt.sin(), LEAN_RISE + OUT_SPINE * tilt.cos(), 0.0);
        assert!(shoulders.x > 1.38 && shoulders.y > 1.74 && shoulders.y < 2.26, "{shoulders}");
        for (deg, up) in [(0.0f32, 0.0), (79.0, 0.0), (-79.0, 0.0), (0.0, 5.0), (79.0, 5.0), (-79.0, 5.0), (0.0, -1.0)] {
            let at = hips + Vec3::new(deg.to_radians().cos(), 0.0, -deg.to_radians().sin()) * 10.0 + Vec3::Y * up;
            let gun = out_of_window(hips, at);
            assert!(gun.x > 1.38, "{deg} degrees round, {up} m up: {gun}");
            assert!(((gun - shoulders).length() - OUT_REACH).abs() < 1e-5);
            assert!((gun - shoulders).normalize().dot((at - shoulders).normalize()) > 0.9999, "toward the target");
        }
        assert!(leans(&Player { seated: Some(sat(Seat::Front, 0.0)), ..Player::new(1) }));
        assert!(!leans(&Player { seated: Some(sat(Seat::BackLeft, 0.0)), ..Player::new(1) }));
        assert!(!leans(&Player { seated: Some(Seated { kneels: true, ..sat(Seat::Front, 0.0) }), ..Player::new(1) }));
        assert!(!leans(&Player::new(1)));
    }

    /// A seated rider's aim turns round to a new target at `AIM_TURN_RATE` (#679, `ease_aim`, `turning`): its first aim starts on its
    /// target; a switch from one side of a bed rider to the other (150 degrees, the way round through its front) turns over five steps
    /// at the captures' 15 a second, never more than the rate's turn in one, the target's distance and height kept, and its trigger waits
    /// (`turning`) until the step's turn brings it within `ON_AIM`. A front passenger's turns the short way across its back (the yaw
    /// wraps). The aim's end lets the turn go (`aim_off`); nothing for one not seated.
    #[test]
    fn a_seated_riders_aim_turns_round_at_its_rate() {
        let dt = 1.0 / 15.0;
        let at = |deg: f32| Vec3::new(-deg.to_radians().sin(), 0.3, -deg.to_radians().cos()) * 8.0;
        let yaw = |t: Vec3| (-t.x).atan2(-t.z);
        let mut p = Player { seated: Some(Seated { root: Some(Mat4::IDENTITY), ..sat(Seat::BackLeft, 0.0) }), ..Player::new(1) };
        assert!((ease_aim(&mut p, at(75.0), dt) - at(75.0)).length() < 1e-4, "the first aim starts on its target");
        assert!(!turning(&p, at(75.0), dt));
        assert!(turning(&p, at(-75.0), dt), "the switch: its trigger waits");
        let mut was = 75f32.to_radians();
        let mut steps = 0;
        while (was - (-75f32).to_radians()).abs() > 1e-4 {
            let eased = ease_aim(&mut p, at(-75.0), dt);
            assert!((eased.length() - at(-75.0).length()).abs() < 1e-3 && (eased.y - at(-75.0).y).abs() < 1e-4, "its distance and height");
            let now = yaw(eased);
            assert!((now - was).abs() <= AIM_TURN_RATE * dt + 1e-4, "step {steps}: {now} from {was}");
            (was, steps) = (now, steps + 1);
            if steps == 3 {
                assert!(turning(&p, at(-75.0), dt), "47 degrees left after three steps");
            }
            if steps == 4 {
                assert!(!turning(&p, at(-75.0), dt), "13 degrees left after four: the next step's turn brings it on");
            }
            assert!(steps < 10);
        }
        assert_eq!(steps, 5);
        aim_off(&mut p);
        assert!(!turning(&p, at(75.0), dt));
        assert!((ease_aim(&mut p, at(75.0), dt) - at(75.0)).length() < 1e-4, "after the aim's end, the next starts on its target");
        let mut front = Player { seated: Some(Seated { root: Some(Mat4::IDENTITY), ..sat(Seat::Front, 1.0) }), ..Player::new(1) };
        ease_aim(&mut front, at(170.0), dt);
        assert!((ease_aim(&mut front, at(-170.0), dt) - at(-170.0)).length() < 1e-3, "20 degrees across its back in one step");
        let mut walker = Player::new(1);
        assert_eq!(ease_aim(&mut walker, at(30.0), dt), at(30.0));
        assert!(!turning(&walker, at(-120.0), dt));
    }
}
