//! Vehicles (#985, #973): getting in and out of the attack chopper and the transport as the design has it
//! (todo/chopper-interior/anim/, todo/973-transport-interior/anim/), with the game's own countdown ring over the move.
//!
//! **The attack chopper (#985).** On foot, walking at the foot of its steps on its left side (`STEP_START`) boards it when the
//! body moves toward the way up them (within 60 degrees of it): `chop_in` plays (3.10 s: up the steps onto the sill, down onto the turned seat, the seat swung to the controls), the body
//! animated by `chopper_move.rs`, the side door opening on its arms and the seat sliding back and turning with the move's
//! formulas, and the game's countdown ring (the widget of play_special_use.rs: h_05626ad2 and h_079bdeb6, at the HUD's own
//! place) counting the move down. At its end the pilot is at the sticks (play_vehicles.rs `enter`, which parks the body
//! where he started). E landed plays `chop_out` (3.60 s: the seat swung back and turned, up from it, down the steps) and the
//! ride is left at once: through the move's closing wait (`close`, 0.8 s) the steps fold away and the side door shuts while the
//! body, its stand pose sliding back, eases from the foot of the steps to the ground clear of the hull's collision (`chopper_rest`),
//! where it is let go.
//! The steps' reach is entered from outside it (`Board::near`): the body let go at the foot stands in the reach facing the steps,
//! and its first step as it turns to walk away goes into them, so it boards again only once it has left the reach.
//! While a move plays the body is left out of the on-foot collision and floor loop (play.rs `units`, `moving_who`): its place is
//! the animation's. A chopper hanging clear of the ground (#824) keeps the prompt
//! and goes in at once (there are no steps to climb). **Cut to the climbs and the seat** (the product owner's choice): the
//! design's walks to and from the steps, through the aisle and out of the door are left out.
//!
//! **The transport (#973, a slice of it).** Its passenger doors are the game model's own parts (the boxes the design cut
//! from the model: 30 triangles on the left, 35 on the right, of the model's parts), opened at the start: they slide 2.5 m
//! along the hull. Walking up to a door offers "Hold [X] to close the door." ("to
//! open the door." when shut) and toggles it. Inside, a ladder of our own (the design's place and size: rails x +-0.24,
//! rungs every 0.3 m from the cabin floor CF up to the cockpit floor FL) and the four cabin chairs (the design's places) are
//! drawn. A placed transport's collision leaves the model's two sliding doors' shells out (play_placed_vehicles.rs
//! `TRANSPORT_DOOR_SHELLS`), so both doorways are open to walk through and the cabin, the forward compartment and the ladder
//! can be walked to. Standing at the ladder's foot in the cabin (`LADDER_REACH` and `LADDER_ZONE_Z`: behind the doorway's
//! middle, so the door's own hold keeps its place at the doorway), the transport's usable offers "Hold [X] to climb."; its
//! hold starts `trans_in` (5.40 s: 4 s up the ladder, onto the pilot's seat at the controls) with the ring over it, and only
//! then is the transport flown. The squad's mates near its hull board its four cabin chairs with the player
//! (nearest first, up to four, as a hummer's riders: `board_chairs`), sit on them drawn by play_vehicle_seated.rs's chair pose while he flies
//! it (`chair_seats`, the chairs' `Seat::Chair`s; they sit still, not a gunner's seat), and get out with him at its hull's exit spots when
//! the ride ends (`vehicle_riders::all_out`), or before it by vehicle_riders.rs `out_of_turn` (dead, out of the world, a script's hold or
//! walk, or ordered to MOVE_OUT: the reasons a hummer's rider gets out for, bar the car's).
//! E landed plays `trans_out` (5.20 s: the seat swung back and turned, up from it, down the ladder); the body is set down on the
//! ground just outside the left door
//! where that spot has ground level with the hull's bottom and room for a body (else at the ride's own exit spot, `exit_among`'s)
//! and the camera is given the nearest heading with its whole boom clear of the hull (`clear_follow_yaw`: straight behind the body is into
//! the transport's collision, which the follow camera's wall test meets from within, a close-up). **Not done:** the rest of #973's interior
//! (the walls, floor, cockpit and hatch of play_interior.rs).
//!
//! **Where it runs.** `step` is called from play.rs `step_player` after `vehicle_seated::pose`: while a move plays it
//! replaces the pose and places the root at the animated root (so the camera and the drawn body follow it), with the
//! body's input off (play_script.rs `blocks_input`). `finish_or_board`, `chair_seats`, `part_motion`, `door_prompt` and `ring_hud` run
//! in `CockpitUpdate` (after the ride's controls and the frame's steps, before the cockpit's own systems): they finish a move, board at the
//! chopper's steps (the transport's mates into its chairs), keep the transport's sitters on its chairs where it is now (putting out any
//! that died, left the world, a script took or that were ordered to Move To), move the door and
//! seat nodes (the cockpit's `cockpit door`, `cockpit seat`), cut and slide the transport's doors, draw the ladder, steps and chairs, and
//! update the ring. `play_vehicles.rs` calls `ladder_ride` (the transport's hold's take-over) and `begin_out` (the get-out).
//!
//! **Hooks.** BF_BOARD_LOG=1: each move's start and end, the transport's door cut, each door toggle, who boards its chairs and stays out.

use std::sync::Mutex;

use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};

use bf_viewer::level_scene::LevelMaterial;

use super::chopper_move::{self as mv, Kind, Move, Rig, CF, LZ, SEAT_Z};
use super::cockpit_design::SEAT as COCKPIT_SEAT;
use super::driving::{root_of, Roots};
use super::editor_indoor::OwnLook;
use super::fonts::{record_text, Across, RecordText, BODY12};
use super::hud::{at, flipped, texture, HudImages, HudRoot};
use super::usables::Usables;
use super::vehicles::{heading_yaw, name_of, Craft, Exit, Vehicle, VehicleControl};
use super::*;
use brain::Mode;

/// The ring's own numbers (play_special_use.rs `RING_BASE` ... `LABEL_COLOUR`: the game's widget, the same place).
const RING_BASE: u32 = 0x0562_6AD2;
const RING_FILL: u32 = 0x079B_DEB6;
const RING_AT: Vec2 = Vec2::new(52.0, 219.0);
const RING_SIZE: f32 = 64.0;
const LABEL_AT: Vec2 = Vec2::new(84.0, 209.0);
const LABEL_COLOUR: [u8; 3] = [0xC0, 0xD7, 0xFF];
const LABEL_WORD: &str = "climb";

/// The foot of the attack chopper's steps in its frame (moves.py `csteps`: the first hold, (-3.25, 0, ZZ)): walking at it, on
/// foot, boards (`chop_in` starts there). The hull's wing and gear keep a body about 1.2 m from the foot, so `STEP_RADIUS` is
/// wider than a step's length.
const STEP_START: Vec3 = Vec3::new(-3.25, 0.0, mv::ZZ);
const STEP_RADIUS: f32 = 1.6;
/// Across the foot of the steps, the way up them: the ground under their top tread (x STEP_A[0]) at their z, what "moving
/// toward the steps" is measured along.
const STEP_UP_AT: Vec3 = Vec3::new(mv::STEP_A[0], 0.0, mv::ZZ);
/// The transport's ladder's foot in its frame (the first hold of moves.py `ladder`), and how near the prompt is offered.
const LADDER_FOOT: Vec3 = Vec3::new(0.0, CF, LZ + 0.42);
/// How near the ladder's foot the climb prompt is offered (**Reloaded's own**): 1.8 m, the forward compartment and the forward
/// half of the cabin at the ladder, inside the hull alone (the doorways are open to walk through, so a body stands at the
/// ladder's foot itself); behind the doorway's middle (`LADDER_ZONE_Z`) so the door's own toggle keeps its place at the doorway.
pub(super) const LADDER_REACH: f32 = 1.8;
pub(super) const LADDER_ZONE_Z: f32 = -2.0;
/// The transport's passenger doors in its frame: the boxes the design cut (left x -1.74..-1.21, right 1.21..1.74, y -1.9..0.89,
/// z -3.0..-0.27), with a centimetre or two of margin. Both slide 2.5 m to the tail to open.
const DOOR_BOX: [[Vec3; 2]; 2] = [
    [Vec3::new(-1.77, -1.93, -2.99), Vec3::new(-1.18, 0.92, -0.24)],
    [Vec3::new(1.18, -1.93, -3.03), Vec3::new(1.77, 0.92, -0.28)],
];
const DOOR_SLIDE: f32 = 2.5;
const DOOR_TIME: f32 = 0.8;
const DOOR_CENTRE: [Vec3; 2] = [Vec3::new(-1.475, -0.505, -1.615), Vec3::new(1.475, -0.505, -1.63)];
const DOOR_NEAR: f32 = 1.8;
const DOOR_HOLD: f32 = 0.3;
const DOOR_PROMPT_OPEN: &str = "to open the door.";
const DOOR_PROMPT_SHUT: &str = "to close the door.";
/// The transport's four cabin chairs (973 chopint.py: x +-1.08, z 0.55 and 1.55 on the cabin floor CF, turned in to the middle): x, z and
/// the way the sitter faces (yaw degrees in the transport's frame, 0 the nose).
pub(super) const CHAIRS: [(f32, f32, f32); 4] = [(-1.08, 0.55, -90.0), (-1.08, 1.55, -90.0), (1.08, 0.55, 90.0), (1.08, 1.55, 90.0)];
/// Where a body sits on a chair: its hips' joint this high over the cabin floor (the pad top is 0.49 over CF, as in `chairs_mesh`, and the
/// chopper seat's sitter's hips 0.13 over the pad: play_chopper_move.rs `Sit`'s FL + 0.62); `Seat::Chair`'s `seat_local`, `CHAIR_HIPS`.
pub(super) const CHAIR_HIPS: f32 = 0.62;

fn log() -> bool { std::env::var("BF_BOARD_LOG").is_ok() }


/// What a door is doing: `want` open or shut, sliding `open` 0..1 (opened at the start: 1).
#[derive(Clone)]
struct DoorSet {
    name: u32,
    root: Option<Entity>,
    want: [bool; 2],
    open: [f32; 2],
    cut_tried: bool,
    cut: bool,
    nodes: [Option<Entity>; 2],
}

impl DoorSet {
    fn new(name: u32, root: Option<Entity>) -> DoorSet {
        DoorSet { name, root, want: [true, true], open: [1.0, 1.0], cut_tried: false, cut: false, nodes: [None; 2] }
    }
}

static DOORS: Mutex<Vec<DoorSet>> = Mutex::new(Vec::new());

/// Where the transport's ladder's foot is, in the world, for the usable's reach (play_usables.rs `Usable::in_front`).
pub(super) fn ladder_foot(v: &Vehicle) -> Vec3 { v.place().transform_point3(LADDER_FOOT) }

/// The transport's ladder ride: starts `trans_in` (the prompt's hold has completed), true when started. False for every
/// other chopper (the hanging chopper's prompt still enters at once, play_vehicles.rs `enter`).
pub(super) fn ladder_ride(v: &Vehicle, player: &mut Player) -> bool {
    if v.arch != super::chopper::TRANSPORT {
        return false;
    }
    let feet = player.position + Vec3::Y * GROUND;
    begin(Kind::TransportIn, v, player, feet, player.yaw, None, 0.0, log());
    player.use_held = false;
    true
}

/// A move's state (its own copy of the vehicle, so it goes on where the vehicle is) and where the body goes when it is done.
#[derive(Clone)]
struct Active {
    kind: Kind,
    vehicle: Vehicle,
    who: Who,
    /// the body's sim time when the move started (t = 0)
    started: f32,
    total: f32,
    /// entry: where the body's feet stood (where it is parked once in); exit: the spot the body is set down on
    home: Vec3,
    /// entry: the facing it had; exit: the exit's yaw (radians)
    yaw: f32,
    /// exit of an attack chopper: the ground beside the foot of the steps the closing wait eases the body to and `finish` lets it go
    /// on (`chopper_rest`); None: no such ground found, the wait holds the foot and the body is let go at the ride's exit spot, `home`
    rest: Option<Vec3>,
    log: bool,
}

static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);

/// The last frame a move gave: what the parts and the ring draw from. Cleared when the move ends.
#[derive(Clone)]
struct Seen {
    kind: Kind,
    object: u32,
    seat: (f32, f32),
    door_out: f32,
    door_swing: f32,
    steps: f32,
    t: f32,
    total: f32,
    yaw_deg: f32,
}

static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

/// The rigs made so far, by who (their model's skeleton is the same through a map).
static RIGS: Mutex<Vec<(Who, Rig)>> = Mutex::new(Vec::new());

fn with_rig<R>(who: Who, model: &Character, game: &Game, f: impl FnOnce(&Rig) -> R) -> Option<R> {
    let mut rigs = RIGS.lock().ok()?;
    if let Some(i) = rigs.iter().position(|(w, _)| *w == who) {
        return Some(f(&rigs[i].1));
    }
    let rig = Rig::new(model, game)?;
    rigs.push((who, rig));
    let i = rigs.len() - 1;
    Some(f(&rigs[i].1))
}

/// Whether a move plays (play_script.rs `blocks_input`: the body's controls are off while it does).
pub fn moving() -> bool {
    ACTIVE.lock().is_ok_and(|a| a.is_some())
}

/// Whether `who` is the body a move plays for: its place is the move's, not the on-foot collision's (play.rs `units`).
pub(super) fn moving_who(who: Who) -> bool {
    ACTIVE.lock().is_ok_and(|a| a.as_ref().is_some_and(|a| a.who == who))
}

fn world_yaw_deg(place: Mat4) -> f32 { heading_yaw(place.transform_vector3(Vec3::NEG_Z)).to_degrees() }

/// Starts a move for `player`. The body's clips are dropped; the next step draws its first frame.
fn begin(kind: Kind, v: &Vehicle, player: &mut Player, home: Vec3, yaw: f32, rest: Option<Vec3>, skip: f32, log: bool) {
    let total = Move::new(kind).total;
    let now = player.sim_time;
    if log {
        println!("t {now:.2}: {} (h_{:08x}): {kind:?} starts, {:.2} s{}", name_of(v.name), v.name, total - skip,
                 if kind.out() { ", E" } else { "" });
    }
    if let Ok(mut a) = ACTIVE.lock() {
        *a = Some(Active { kind, vehicle: v.clone(), who: player.who(), started: now, total, home, yaw, rest, log });
    }
    player.layers.clear();
    player.action = Action::None;
    player.height = 0.0;
    player.vy = 0.0;
    player.lift_now = 0.0;
    player.last_velocity = Vec3::ZERO;
}

/// The get-out: E landed in a chopper (`exit` is the spot `control` would set the body down on; a transport's move sets the body down at
/// `OUTSIDE_LEFT_DOOR` where that spot has ground and room, else at `exit`, and a chopper's at `exit`). True when the move plays and the
/// ride is left to it (`control` calls `leave` with no exit: the body's way out is the move).
pub(super) fn begin_out(v: &Vehicle, exit: Exit, player: &mut Player, log: bool) -> bool {
    let transport = v.arch == super::chopper::TRANSPORT;
    let kind = if transport { Kind::TransportOut } else { Kind::ChopperOut };
    // (#973: the transport's climb down ends at the ladder's foot in the cabin, so the body is set down on the ground just outside the
    // left door, where there is ground level with the hull's bottom and room for a body on it: else at the ride's own exit spot, `exit`,
    // which `exit_among` found ground and room for)
    let place = v.place();
    let (feet, yaw, look) = if transport {
        let mut p = place.transform_point3(OUTSIDE_LEFT_DOOR);
        // (#973: the feet on the ground under the spot, measured from the hull's bottom: the frame's own height there is none: the doorway's
        // sill is the cabin floor, 0.37 m over the ground outside; `Arena::clear`: a body's room there, as the ride's spots ask)
        let bottom = place.transform_point3(Vec3::new(0.0, v.hull.lo.y, 0.0));
        let floor = world::arena().and_then(|a| {
            let (y, _) = a.floor_below_except(p.x, p.z, bottom.y + 1.0, world::Body::Player, &[v.object as u32])?;
            let room = (y - bottom.y).abs() <= 1.0 && a.clear(Vec2::new(p.x, p.z), BODY_RADIUS, y, y + BODY_HEIGHT, STEP_UP, world::Mover::Player);
            room.then_some(y)
        });
        match floor {
            Some(y) => {
                p.y = y;
                let door = place.transform_point3(DOOR_CENTRE[0]);
                let out = Vec2::new(p.x - door.x, p.z - door.z);
                // (the body faces out from the left door; the camera's heading is chosen when the body is set down, `finish`)
                let yaw = (-out.x).atan2(-out.y);
                (p, yaw, yaw)
            }
            None => (exit.feet, exit.yaw, exit.look),
        }
    } else {
        (exit.feet, exit.yaw, exit.look)
    };
    // (#985: the attack chopper's exit ends on the ground clear of the hull beside the foot of its steps, `chopper_rest`: the design's
    // foot is inside the hull's collision, its wing and gear)
    let rest = if transport { None } else { chopper_rest(v, place) };
    // (the camera's heading is its own: without this it keeps the seat's and ends pressed at the body)
    player.cam_yaw = look;
    if transport {
        // (the body goes out through the left door: should it be shut, it opens first)
        if let Ok(mut doors) = DOORS.lock() {
            if let Some(s) = doors.iter_mut().find(|s| s.name == v.name) {
                if !s.want[0] {
                    s.want[0] = true;
                    if log || self::log() {
                        println!("t {:.2}: transport {} door left: opening", player.sim_time, name_of(v.name));
                    }
                }
            }
        }
    }
    begin(kind, v, player, feet, yaw, rest, 0.0, log);
    true
}

/// Where the body is set down after `trans_out`: the ground straight out from the left door, in the transport's frame (the design's
/// last walk ended at (-1.0, CF, -1.0), in the doorway; the walk is cut), where it has ground level with the hull's bottom and room
/// for a body; else the ride's own exit spot (`begin_out`).
const OUTSIDE_LEFT_DOOR: Vec3 = Vec3::new(-2.7, 0.0, -1.0);

/// How far out from the foot of the attack chopper's steps (`STEP_START`) its exit's rest is looked for, along the chopper's -x (the way
/// off them), in metres (Reloaded's own: the hull's wing and gear reach about 1.2 m past the foot there).
const REST_REACH: f32 = 2.5;
/// The step (m) of that search.
const REST_STEP: f32 = 0.05;
/// How far (m) the body must be able to step on out from the rest spot along the chopper's -x: a clear spot in a pocket of the hull's
/// collision, closed in on every side (between its skid and gear), is no place to let it go.
const REST_OPEN: f32 = 0.6;

/// The ground clear of the hull beside the foot of the attack chopper's steps, in the world: where the exit's closing wait eases the body
/// to and `finish` lets it go. The design's foot is inside the hull's collision (its wing and gear), which threw a body let go there
/// 1.17 m in one frame. The first spot along the chopper's -x from the foot (`REST_REACH`, in `REST_STEP` steps) with the ground level
/// with the foot's (within 0.3 m: a chopper on its gear) where a standing body fits (`Arena::clear`, as the transport's spot outside
/// its door asks) and can walk on out (`REST_OPEN`, `Arena::move_body`: not the pocket between the skid and the gear). None where there
/// is none: the wait then holds the foot and the body is let go at the ride's exit spot (`exit`).
fn chopper_rest(v: &Vehicle, place: Mat4) -> Option<Vec3> {
    let a = world::arena()?;
    let foot = place.transform_point3(STEP_START);
    let object = v.object as u32;
    let ground = |x: f32, z: f32| a.floor_below_except(x, z, foot.y + 0.5, world::Body::Player, &[object]).map(|f| f.0);
    let y0 = ground(foot.x, foot.z)?;
    if (y0 - foot.y).abs() > 0.3 {
        return None;
    }
    let out = Vec2::new(-place.x_axis.x, -place.x_axis.z).normalize_or_zero();
    let mut d = REST_STEP;
    while d <= REST_REACH + 1e-4 {
        let p = place.transform_point3(Vec3::new(STEP_START.x - d, 0.0, STEP_START.z));
        if let Some(y) = ground(p.x, p.z).filter(|y| (y - y0).abs() <= 0.3) {
            let at = Vec2::new(p.x, p.z);
            let on = at + out * REST_OPEN;
            let who = world::Mover::Player;
            if a.clear(at, BODY_RADIUS, y, y + BODY_HEIGHT, STEP_UP, who)
                && a.move_body(at, on, BODY_RADIUS, y, y + BODY_HEIGHT, STEP_UP, None, who).distance(on) < 0.02 {
                return Some(Vec3::new(p.x, y, p.z));
            }
        }
        d += REST_STEP;
    }
    None
}

/// The move's pose for `p` this frame (play.rs `step_player`, after `vehicle_seated::pose`): replaces `pose` and places the
/// root at the animated root, or returns false when no move plays for `p`.
pub(super) fn step(p: &mut Player, model: &Character, game: &Game, pose: &mut Vec<(Quat, Vec3)>) -> bool {
    let active = ACTIVE.lock().ok().and_then(|a| a.clone());
    let Some(a) = active.filter(|a| a.who == p.who()) else { return false };
    let t = (p.sim_time - a.started).clamp(0.0, a.total);
    let move_ = Move::new(a.kind);
    let place = a.vehicle.place();
    let frame = with_rig(p.who(), model, game, |rig| move_.frame(rig, model, game, t));
    let Some(mut f) = frame else { return false };
    // (#985) the exit's closing wait: the body eases from the foot of the steps back to the clear ground beside them (`rest`), where
    // `finish` lets it go: the foot is inside the hull's collision (its wing and gear), which threw a body let go there out 1.17 m in
    // one frame
    if let (Kind::ChopperOut, Some(rest), Some((close0, close_t))) = (a.kind, a.rest, move_.closing()) {
        if t > close0 {
            let to = place.inverse().transform_point3(rest) - Vec3::new(STEP_START.x, 0.0, STEP_START.z);
            f.root_pos += to * mv::ease((t - close0) / close_t);
        }
    }
    let root_world = place.transform_point3(f.root_pos);
    let yaw_deg = world_yaw_deg(place) + f.root_yaw;
    *pose = f.local;
    p.position = root_world;
    p.yaw = yaw_deg.to_radians();
    p.height = 0.0;
    p.lift_now = 0.0;
    p.vy = 0.0;
    p.air_velocity = Vec3::ZERO;
    p.last_velocity = Vec3::ZERO;
    p.action = Action::None;
    p.action_left = 0.0;
    p.layers.clear();
    if let Ok(mut s) = SEEN.lock() {
        *s = Some(Seen { kind: a.kind, object: a.vehicle.object as u32, seat: f.seat, door_out: f.door_out,
                         door_swing: f.door_swing, steps: f.steps, t, total: a.total, yaw_deg });
    }
    true
}

/// Ends the move and puts the body where it leaves off: the entry's parked spot, or the exit's rest.
fn finish(a: &Active, player: &mut Player, seen: Option<Seen>, game: &Game) {
    let now = player.sim_time;
    if log() || a.log {
        println!("t {now:.2}: {} (h_{:08x}): {:?} done, {:.2} s", name_of(a.vehicle.name), a.vehicle.name, a.kind, a.total);
    }
    if a.kind.out() {
        match a.kind {
            Kind::ChopperOut => {
                // (the closing wait's last frame: the steps folded and the side door shut; the body is let go on the ground clear of the
                // hull beside the steps' foot (`rest`: `teleport`, a standing start, as a ride's end, the foot being inside the hull's
                // collision), facing as the wait's last frame did; no rest: at the ride's exit spot, `home`, as a hummer's rider's)
                let (feet, yaw) = match a.rest {
                    Some(rest) => (rest, seen.as_ref().map_or(a.yaw, |s| s.yaw_deg.to_radians())),
                    None => (a.home, a.yaw),
                };
                super::testtools::teleport(player, feet, yaw);
                super::liquids::put_down(player);
                if log() || a.log {
                    let at = player.position + Vec3::Y * GROUND;
                    println!("t {now:.2}: {} (h_{:08x}): the body set down at {at:.2} facing {:.1} degrees, the camera yaw {:.1}", name_of(a.vehicle.name),
                             a.vehicle.name, player.yaw.to_degrees(), player.cam_yaw.to_degrees());
                }
            }
            _ => {
                // (out through the open door onto the ground just outside it: `teleport`, a standing start. Set down by its position alone,
                // the body's last ground position still the animated frame's in the doorway, the hull's collision moved it back there the
                // same frame)
                super::testtools::teleport(player, a.home, a.yaw);
                super::liquids::put_down(player);
                // (the camera's heading: the nearest to the way the body faces with its whole boom clear of the hull; straight behind
                // the body is into the transport's collision, which the follow camera's wall test meets from within: a 0.4 m close-up)
                player.cam_yaw = super::clear_follow_yaw(player, game, a.yaw);
                if log() || a.log {
                    let feet = player.position + Vec3::Y * GROUND;
                    println!("t {now:.2}: {} (h_{:08x}): the body set down at {feet:.2} facing {:.1} degrees, the camera yaw {:.1}", name_of(a.vehicle.name),
                             a.vehicle.name, a.yaw.to_degrees(), player.cam_yaw.to_degrees());
                }
            }
        }
    } else {
        // (the body is parked where it was on foot before the climb; `enter` reads it from here)
        player.position = a.home - Vec3::Y * GROUND;
        player.yaw = a.yaw;
    }
    player.height = 0.0;
    player.vy = 0.0;
    player.lift_now = 0.0;
    player.last_velocity = Vec3::ZERO;
    player.layers.clear();
    player.action = Action::None;
}

#[derive(Resource, Default)]
pub(super) struct Board {
    hold: f32,
    target: Option<(u32, usize)>,
    latch: bool,
    /// whether the player was within an attack chopper's steps' reach last frame (the trigger is entered from outside the reach)
    near: bool,
}

/// The move systems in `CockpitUpdate`: before the cockpit's own (`fit`).
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Board>()
        .add_systems(OnEnter(AppState::Playing), reset)
        // (the prompt is drawn by play_hints.rs `draw` in Update: set it after the targets, before the draw)
        .add_systems(Update, door_prompt.after(super::weapon_pickups::use_target).before(super::triggers::hints::prompt_set)
            .run_if(in_state(AppState::Playing)))
        .add_systems(super::cockpit::CockpitUpdate, (finish_or_board, chair_seats, part_motion, ring_hud).chain()
            .before(super::cockpit::fit).run_if(in_state(AppState::Playing)));
}

/// A map starts: no move, no doors, no rigs kept from the last one (`ACTIVE` would otherwise block the body's controls on the next map).
fn reset(mut board: ResMut<Board>) {
    *board = Board::default();
    if let Ok(mut a) = ACTIVE.lock() { *a = None; }
    if let Ok(mut s) = SEEN.lock() { *s = None; }
    if let Ok(mut d) = DOORS.lock() { d.clear(); }
    if let Ok(mut r) = RIGS.lock() { r.clear(); }
}

#[allow(clippy::too_many_arguments)]
fn finish_or_board(mut ctl: ResMut<VehicleControl>, usables: Option<Res<Usables>>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
                   mut vis: Query<&mut Visibility>, game: Res<GameData>, mut board: ResMut<Board>) {
    let active = ACTIVE.lock().ok().and_then(|a| a.clone());
    if let Some(a) = active {
        let t = player.sim_time - a.started;
        let lost = player.dead || player.absent || a.vehicle.gone() || a.vehicle.wrecked();
        if lost || t >= a.total {
            let seen = SEEN.lock().ok().and_then(|s| s.clone());
            if let Ok(mut x) = ACTIVE.lock() { *x = None; }
            if let Ok(mut x) = SEEN.lock() { *x = None; }
            if lost {
                // (the body stays where its feet last stood on the ground: its home spot)
                player.position = a.home - Vec3::Y * GROUND;
                player.yaw = a.yaw;
                player.layers.clear();
                player.action = Action::None;
                return;
            }
            finish(&a, &mut player, seen, &game.0);
            if !a.kind.out() {
                let body = player.loaded.as_ref().map(|l| l.root);
                super::vehicles::enter(&mut ctl, a.vehicle.clone(), Craft::Chopper, &mut player, &mut squad, &mut vis, body, "the climb in", log() || a.log);
                // (#973: the transport's squad passengers into its cabin chairs, once the player is at its controls)
                if a.vehicle.arch == super::chopper::TRANSPORT && ctl.session.as_ref().is_some_and(|s| s.craft == Craft::Chopper && s.vehicle.object == a.vehicle.object) {
                    board_chairs(&a.vehicle, &mut player, &mut squad, &mut vis, log() || a.log);
                }
            }
        }
        return;
    }
    // (walking at an attack chopper's steps boards it; the steps' reach is entered from outside it: a body let go at the foot after the
    // climb out stands in the reach facing the steps, and its first step as it turns to walk away goes along that facing, into them: it
    // boards again only once it has left the reach)
    let Some(usables) = usables else { return };
    let feet = player.position + Vec3::Y * GROUND;
    let reach = |v: &Vehicle| at_steps(v.place(), feet);
    let near = usables.choppers().filter(|v| v.arch != super::chopper::TRANSPORT).any(|v| reach(v));
    let armed = !std::mem::replace(&mut board.near, near);
    if !armed || ctl.session.is_some() || player.dead || player.absent || player.loaded.is_none() || script::blocks_input(&player)
        || player.scope >= 0.5 || player.height.abs() > 0.02 {
        return;
    }
    let vel = Vec2::new(player.last_velocity.x, player.last_velocity.z);
    if vel.length() < 0.35 {
        return;
    }
    for v in usables.choppers().filter(|v| v.arch != super::chopper::TRANSPORT && !v.hanging() && v.usable() && !v.rolling()) {
        if !reach(v) {
            continue;
        }
        let place = v.place();
        let up = place.transform_point3(STEP_UP_AT);
        // (aimed at the steps: within 60 degrees of the way up them; running along the side past them does not board)
        let toward = Vec2::new(up.x - feet.x, up.z - feet.z);
        if toward.length() < 0.01 || vel.dot(toward) < 0.5 * vel.length() * toward.length() {
            continue;
        }
        let kind = Kind::ChopperIn;
        let player_now = &mut *player;
        let Some(l) = player_now.loaded.as_ref() else { continue };
        let Some(f0) = with_rig(player_now.who(), &l.model, &game.0, |rig| Move::new(kind).frame(rig, &l.model, &game.0, 0.0)) else { continue };
        let root_world = place.transform_point3(f0.root_pos);
        let yaw_deg = world_yaw_deg(place) + f0.root_yaw;
        let (home, yaw) = (feet, player_now.yaw);
        // (from its first frame: the body is where the move starts)
        player_now.position = root_world;
        player_now.yaw = yaw_deg.to_radians();
        begin(kind, v, player_now, home, yaw, None, 0.0, log());
        return;
    }
}

/// The squad's mates near the transport board its four cabin chairs with the player (up to four, nearest first), as a hummer's riders
/// board it (#561, vehicle_riders::board): the squad's own mates in FOLLOW or WINGMAN, alive, free and within reach of its hull (nearest
/// first, slot order on a tie); a dead mate's chair is nobody else's. Each is set on its chair at once, hidden for that frame, and drawn
/// sitting from its next step (play_vehicle_seated.rs), kept there by `chair_seats`. BF_BOARD_LOG says who boards and who stays out.
fn board_chairs(v: &Vehicle, player: &mut Player, squad: &mut Squad, vis: &mut Query<&mut Visibility>, log: bool) {
    let place = v.place();
    let now = player.sim_time;
    let name = name_of(v.name);
    let near = |m: &Player| v.approach(place, m.position).1;
    let mut mates: Vec<(f32, usize)> = vec![];
    for (i, m) in squad.0.iter().enumerate().filter(|(_, m)| super::vehicle_riders::mate(m) && m.who() != player.who()) {
        let why = if m.dead { Some("dead".to_string()) }
            else if m.absent { Some("not in the world yet".to_string()) }
            else if !matches!(m.command.mode, Mode::Follow | Mode::Wingman) { Some(format!("in {} (only FOLLOW and WINGMAN board)", m.command.mode.name())) }
            else if !super::vehicle_riders::free(m) { Some("held, frozen, in the air, using something or thrown out".to_string()) }
            else { super::vehicle_riders::out_of_reach(v, place, m) };
        match why {
            None => mates.push((near(m), i)),
            Some(why) if log => println!("t {now:.2}: {} stays out of {name}'s cabin: {why}", unit_name(m)),
            Some(_) => {}
        }
    }
    mates.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (n, &(_, i)) in mates.iter().enumerate() {
        if n >= CHAIRS.len() {
            if log {
                println!("t {now:.2}: {} stays out of {name}'s cabin: no chair left", unit_name(&squad.0[i]));
            }
            continue;
        }
        let seat = super::vehicle_riders::Seat::Chair(n);
        let m = &mut squad.0[i];
        if log {
            println!("t {now:.2}: {} boards {name} into a {} seat, {:.1} m from the hull; health {:.1} of {:.1}, mode {}", unit_name(m), seat.name(), near(m),
                     m.health, m.max_health, m.command.mode.name());
        }
        super::vehicle_riders::get_in(m, v, place, seat, vis);
        super::vehicle_riders::add_rider(m.who(), seat);
    }
}

/// The transport's cabin chairs kept while the player flies it (`CockpitUpdate`, after the frame's steps and the flight): each mate boarded
/// into a chair (`board_chairs`) is set on its chair where the transport is now and drawn sitting there, as a hummer's riders are by
/// vehicle_riders.rs `seat` (which keeps the hummer's own). A sitter that dies, is taken out of the world, is taken by a script's hold or
/// walk, or (not the player) is ordered to Move To gets out at once through vehicle_riders.rs `out_of_turn`, as a hummer's rider does. One
/// whose model has no pose for a chair stays hidden.
fn chair_seats(ctl: Res<VehicleControl>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut vis: Query<&mut Visibility>,
               mut transforms: Query<&mut Transform>) {
    let list: Vec<(Who, super::vehicle_riders::Seat)> = super::vehicle_riders::riders().into_iter()
        .filter(|(_, s)| matches!(s, super::vehicle_riders::Seat::Chair(_))).collect();
    if list.is_empty() {
        return;
    }
    let Some(v) = ctl.piloted().cloned() else { return };
    let log = std::env::var("BF_VEHICLE_LOG").is_ok();
    let me = player.who();
    // (the player's hidden body parked on foot, its feet, as `vehicle_riders::seat`'s `beside`: for a spot with no ground at all, `get_out`;
    // and its parked spot itself goes to `out_of_turn` as `all_out`'s, which counts it as taken beside that)
    let beside = player.position + Vec3::Y * GROUND;
    let place = v.place();
    for (who, seat) in list {
        // (the reasons a hummer's rider gets out with, bar the car's: dead, out of the world, a script's hold or walk, ordered to Move To)
        let why = unit_mut(&mut player, &mut squad, who).and_then(|(m, _)| super::vehicle_riders::out_reason(m, who == me, false));
        if let Some(why) = why {
            super::vehicle_riders::out_of_turn(&v, seat, who, why, None, false, false, None, beside, ctl.parked(), &mut player, &mut squad,
                                               &mut vis, &mut transforms, log);
            continue;
        }
        let Some((m, _)) = unit_mut(&mut player, &mut squad, who) else { continue };
        let Some(spot) = super::vehicle_seated::place(m, &v, seat, place) else {
            if let Some(Ok(mut b)) = m.loaded.as_ref().map(|l| vis.get_mut(l.root)) {
                if *b != Visibility::Hidden {
                    *b = Visibility::Hidden;
                }
            }
            continue;
        };
        let cam_yaw = m.cam_yaw;
        super::testtools::teleport(m, spot.feet, spot.yaw);
        m.cam_yaw = cam_yaw;
        if let Some(Ok(mut b)) = m.loaded.as_ref().map(|l| vis.get_mut(l.root)) {
            if *b != Visibility::Inherited {
                *b = Visibility::Inherited;
            }
        }
        if let Some(Ok(mut tr)) = m.loaded.as_ref().map(|l| transforms.get_mut(l.root)) {
            let (_, q, at) = spot.root.to_scale_rotation_translation();
            (tr.translation, tr.rotation) = (at, q);
        }
    }
}

/// A box's triangles sorted to the transport's two doors: left and right index lists.
fn door_tris(placed: &[Vec3], indices: &[u32]) -> [Vec<u32>; 2] {
    let mut out: [Vec<u32>; 2] = [vec![], vec![]];
    for t in indices.chunks_exact(3) {
        for side in 0..2 {
            let [lo, hi] = DOOR_BOX[side];
            if t.iter().all(|&i| { let p = placed[i as usize]; p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y && p.z >= lo.z && p.z <= hi.z }) {
                out[side].extend_from_slice(t);
                break;
            }
        }
    }
    out
}

/// A mesh with only `tris` of `m`'s own triangles drawn.
fn submesh(m: &Mesh, tris: &[u32]) -> Option<Mesh> {
    let positions = m.attribute(Mesh::ATTRIBUTE_POSITION)?;
    if !matches!(positions, VertexAttributeValues::Float32x3(_)) {
        return None;
    }
    let mut out = Mesh::new(PrimitiveTopology::TriangleList, default());
    out.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions.clone());
    if let Some(n) = m.attribute(Mesh::ATTRIBUTE_NORMAL) {
        out.insert_attribute(Mesh::ATTRIBUTE_NORMAL, n.clone());
    }
    if let Some(u) = m.attribute(Mesh::ATTRIBUTE_UV_0) {
        out.insert_attribute(Mesh::ATTRIBUTE_UV_0, u.clone());
    }
    out.insert_indices(Indices::U32(tris.to_vec()));
    Some(out)
}

/// A mesh of flat-coloured boxes of our own (the ladder, the chairs, the chopper's steps), both sides drawn.
#[derive(Default)]
struct Boxes {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    idx: Vec<u32>,
}

impl Boxes {
    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, n: Vec3) {
        let i = self.pos.len() as u32;
        for p in [a, b, c, d] {
            self.pos.push(p.into());
            self.nrm.push(n.into());
        }
        self.idx.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        // (the other side)
        self.idx.extend([i, i + 2, i + 1, i, i + 3, i + 2]);
    }
    /// A box at `c` with half-extents the three vectors `ax`, `ay`, `az` (their directions its faces' normals).
    fn axes(&mut self, c: Vec3, ax: Vec3, ay: Vec3, az: Vec3) {
        let v = |x: f32, y: f32, z: f32| c + ax * x + ay * y + az * z;
        let nx = ax.normalize_or_zero();
        let ny = ay.normalize_or_zero();
        let nz = az.normalize_or_zero();
        self.quad(v(1.0, -1.0, -1.0), v(1.0, -1.0, 1.0), v(1.0, 1.0, 1.0), v(1.0, 1.0, -1.0), nx);
        self.quad(v(-1.0, -1.0, -1.0), v(-1.0, 1.0, -1.0), v(-1.0, 1.0, 1.0), v(-1.0, -1.0, 1.0), -nx);
        self.quad(v(-1.0, 1.0, -1.0), v(1.0, 1.0, -1.0), v(1.0, 1.0, 1.0), v(-1.0, 1.0, 1.0), ny);
        self.quad(v(-1.0, -1.0, -1.0), v(-1.0, -1.0, 1.0), v(1.0, -1.0, 1.0), v(1.0, -1.0, -1.0), -ny);
        self.quad(v(-1.0, -1.0, 1.0), v(-1.0, 1.0, 1.0), v(1.0, 1.0, 1.0), v(1.0, -1.0, 1.0), nz);
        self.quad(v(-1.0, -1.0, -1.0), v(1.0, -1.0, -1.0), v(1.0, 1.0, -1.0), v(-1.0, 1.0, -1.0), -nz);
    }
    fn mesh(&self) -> Mesh {
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, default());
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos.clone());
        m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.nrm.clone());
        m.insert_indices(Indices::U32(self.idx.clone()));
        m
    }
}

fn plain(colour: [f32; 3], roughness: f32) -> StandardMaterial {
    StandardMaterial { base_color: Color::srgb(colour[0], colour[1], colour[2]), perceptual_roughness: roughness, reflectance: 0.2,
                       double_sided: true, cull_mode: None, ..default() }
}

/// The transport's ladder: rails x +-0.24 from the cabin floor CF to just over the cockpit floor, rungs every 0.3 m (973 chopint.py).
fn ladder_mesh() -> Mesh {
    let mut b = Boxes::default();
    let top = mv::FL + 0.04;
    for sd in [-1.0f32, 1.0] {
        b.axes(Vec3::new(sd * 0.24, (CF + top) / 2.0, LZ), Vec3::X * 0.025, Vec3::Y * ((top - CF) / 2.0), Vec3::Z * 0.03);
    }
    let mut y = -1.6;
    while y < 2.45 {
        b.axes(Vec3::new(0.0, y, LZ), Vec3::X * 0.24, Vec3::Y * 0.02, Vec3::Z * 0.02);
        y += 0.3;
    }
    b.mesh()
}

/// The transport's four cabin chairs: a pad, a back turned in to the middle, and a post to the floor.
fn chairs_mesh() -> Mesh {
    let mut b = Boxes::default();
    for (x, z, yaw) in CHAIRS {
        let r = Quat::from_rotation_y(yaw.to_radians());
        let f = r * Vec3::NEG_Z;
        let (ax, az) = (r * Vec3::X, r * Vec3::Z);
        let c = Vec3::new(x, CF + 0.45, z);
        b.axes(c, ax * 0.24, Vec3::Y * 0.04, az * 0.24);
        b.axes(c - f * 0.22 + Vec3::Y * 0.30, ax * 0.24, Vec3::Y * 0.30, az * 0.04);
        b.axes(Vec3::new(x, CF + 0.22, z), ax * 0.05, Vec3::Y * 0.22, az * 0.05);
    }
    b.mesh()
}

/// The attack chopper's steps, relative to their top corner (`STEP_TOP`): seven treads from the sill down to the skid, and a rail
/// each side (moves.py `csteps`, chopint.py `steps`).
fn steps_mesh() -> Mesh {
    let mut b = Boxes::default();
    let a = Vec3::new(mv::STEP_A[0], mv::STEP_A[1], 0.0);
    let e = Vec3::new(mv::STEP_B[0], mv::STEP_B[1], 0.0);
    let top = Vec3::new(mv::STEP_A[0], mv::STEP_A[1], mv::ZZ);
    for k in 0..7 {
        let f = k as f32 / 6.0;
        let p = a.lerp(e, f);
        b.axes(Vec3::new(p.x - 0.05, p.y - 0.03, mv::ZZ) - top, Vec3::X * 0.17, Vec3::Y * 0.025, Vec3::Z * 0.29);
    }
    let slope = (mv::STEP_A[0] - mv::STEP_B[0]) / (mv::STEP_A[1] - mv::STEP_B[1]);
    for sd in [-1.0f32, 1.0] {
        let lo = 0.95f32;
        let hi = mv::STEP_A[1];
        let p0 = Vec3::new(mv::STEP_A[0] + (lo - hi) * slope, lo, mv::ZZ + sd * 0.29);
        let p1 = Vec3::new(mv::STEP_A[0], hi, mv::ZZ + sd * 0.29);
        let mid = (p0 + p1) / 2.0 - top;
        let d = p1 - p0;
        let half = d.length() / 2.0;
        let along = d.normalize();
        let across = Vec3::new(-along.y, along.x, 0.0);
        b.axes(mid, along * half, across * 0.03, Vec3::Z * 0.02);
    }
    b.mesh()
}

/// On the transport's door nodes: 0 the left, 1 the right.
#[derive(Component)]
struct TransportDoor;
/// The attack chopper's steps node (ours, under the chopper root that `root` is).
#[derive(Component)]
struct CockpitSteps { root: Entity }
/// The transport's ladder and chairs (ours, under the transport root that `root` is).
#[derive(Component)]
struct TransportDecor { root: Entity }

type PartQuery<'w, 's> = Query<'w, 's, (&'static Mesh3d, Option<&'static MeshMaterial3d<LevelMaterial>>, Option<&'static OwnLook>)>;

fn find_node(children: &Query<&Children>, names: &Query<(Entity, &Name)>, root: Entity, name: &str) -> Option<Entity> {
    let mut stack = vec![root];
    while let Some(e) = stack.pop() {
        if let Ok(c) = children.get(e) {
            for &k in c {
                if names.get(k).is_ok_and(|(_, n)| n.as_str() == name) {
                    return Some(k);
                }
                stack.push(k);
            }
        }
    }
    None
}

/// Moves the attack chopper's door and seat nodes and our steps, cuts and slides the transport's doors and hangs its ladder and
/// chairs. Every part is put where the design has it when no move plays.
#[allow(clippy::too_many_arguments)]
fn part_motion(mut commands: Commands, time: Res<Time>, usables: Option<Res<Usables>>, roots: Roots, player: Option<Res<Player>>,
               children: Query<&Children>, names: Query<(Entity, &Name)>, mut transforms: Query<&mut Transform>, parts_q: PartQuery,
               steps_q: Query<(Entity, &CockpitSteps)>, decor_q: Query<&TransportDecor>,
               mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let seen = SEEN.lock().ok().and_then(|s| s.clone());
    let dt = frame_dt(&time);
    let Some(usables) = usables else { return };
    // ---- the attack choppers: cockpit door, seat, steps
    for v in usables.choppers().filter(|v| v.arch != super::chopper::TRANSPORT) {
        let Some(root) = root_of(&roots, v.object as u32) else { continue };
        let live = seen.as_ref().filter(|s| s.object == v.object as u32 && !s.kind.transport() && s.t < s.total);
        if let Some(e) = find_node(&children, &names, root, "cockpit door") {
            if let Ok(mut tr) = transforms.get_mut(e) {
                let m = live.map_or(Mat4::IDENTITY, |s| mv::door_transform(s.door_out, s.door_swing));
                *tr = Transform::from_matrix(m);
            }
        }
        if let Some(e) = find_node(&children, &names, root, "cockpit seat") {
            if let Ok(mut tr) = transforms.get_mut(e) {
                let (z, a) = live.map_or((SEAT_Z, 0.0), |s| s.seat);
                *tr = Transform::from_translation(COCKPIT_SEAT + Vec3::new(0.0, 0.0, z - SEAT_Z))
                    .with_rotation(Quat::from_rotation_y(a.to_radians()));
            }
        }
        if !steps_q.iter().any(|(_, s)| s.root == root) {
            let mesh = meshes.add(steps_mesh());
            let mat = mats.add(plain([0.55, 0.44, 0.10], 0.75));
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(mat), Transform::from_translation(Vec3::new(mv::STEP_A[0], mv::STEP_A[1], mv::ZZ)).with_scale(Vec3::new(0.02, 0.02, 1.0)),
                            NotShadowCaster, Name::new("chopper steps"), CockpitSteps { root }, ChildOf(root)));
        }
        let s = live.map_or(0.02, |s| s.steps);
        for (e, mark) in &steps_q {
            if mark.root == root {
                if let Ok(mut tr) = transforms.get_mut(e) {
                    tr.translation = Vec3::new(mv::STEP_A[0], mv::STEP_A[1], mv::ZZ);
                    tr.rotation = Quat::IDENTITY;
                    tr.scale = Vec3::new(s, s, 1.0);
                }
            }
        }
    }

    // ---- the transports: their own doors, the ladder and the chairs
    for v in usables.choppers().filter(|v| v.arch == super::chopper::TRANSPORT) {
        let Some(root) = root_of(&roots, v.object as u32) else { continue };
        let mut state = {
            let mut doors = match DOORS.lock() {
                Ok(d) => d,
                Err(_) => continue,
            };
            let i = match doors.iter().position(|s| s.name == v.name) {
                Some(i) => i,
                None => { doors.push(DoorSet::new(v.name, Some(root))); doors.len() - 1 }
            };
            let gone = doors[i].nodes[0].is_some_and(|e| transforms.get(e).is_err());
            if doors[i].root != Some(root) || gone {
                doors[i] = DoorSet::new(v.name, Some(root));
            }
            doors[i].clone()
        };
        if !state.cut && !state.cut_tried && children.get(root).is_ok() {
            // cut the doors out of the hull's own parts
            let kids: Vec<Entity> = children.get(root).map(|c| c.iter().collect()).unwrap_or_default();
            let nodes = [
                commands.spawn((Transform::IDENTITY, Visibility::default(), Name::new("transport door left"), TransportDoor, ChildOf(root))).id(),
                commands.spawn((Transform::IDENTITY, Visibility::default(), Name::new("transport door right"), TransportDoor, ChildOf(root))).id(),
            ];
            let mut pieces: Vec<(usize, Handle<Mesh>, Transform, Option<MeshMaterial3d<LevelMaterial>>, Option<OwnLook>)> = vec![];
            let (mut left, mut right) = (0usize, 0usize);
            for child in kids {
                if transforms.get(child).is_err() {
                    continue;
                }
                let Ok((mesh_h, material, own)) = parts_q.get(child) else { continue };
                let Ok(at) = transforms.get(child).map(|t| *t) else { continue };
                let Some(m) = meshes.get(&mesh_h.0).cloned() else { continue };
                let Some(VertexAttributeValues::Float32x3(pos)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { continue };
                let idx: Vec<u32> = match m.indices() {
                    Some(Indices::U32(v)) => v.to_vec(),
                    Some(Indices::U16(v)) => v.iter().map(|&x| x as u32).collect(),
                    _ => (0..pos.len() as u32).collect(),
                };
                let place = at.compute_matrix();
                let placed: Vec<Vec3> = pos.iter().map(|p| place.transform_point3(Vec3::from(*p))).collect();
                let [l, r] = door_tris(&placed, &idx);
                if l.is_empty() && r.is_empty() {
                    continue;
                }
                for (side, tris) in [(0usize, &l), (1usize, &r)] {
                    if tris.is_empty() {
                        continue;
                    }
                    let Some(piece) = submesh(&m, tris) else { continue };
                    let handle = meshes.add(piece);
                    pieces.push((side, handle, at, material.cloned(), own.cloned()));
                    if side == 0 { left += tris.len() / 3; } else { right += tris.len() / 3; }
                }
                // (what stays: the part's other triangles, drawn under the root as it was)
                let rest: Vec<u32> = idx.chunks_exact(3).filter(|t| !l.contains(&t[0]) && !r.contains(&t[0])).flatten().copied().collect();
                if !rest.is_empty() {
                    if let Some(rest_mesh) = submesh(&m, &rest) {
                        let e = commands.spawn((Mesh3d(meshes.add(rest_mesh)), at, ChildOf(root))).id();
                        if let Some(mat) = material {
                            commands.entity(e).insert(mat.clone());
                        }
                        if let Some(own) = own {
                            commands.entity(e).insert(own.clone());
                        }
                    }
                }
                commands.entity(child).insert(Visibility::Hidden);
            }
            for (side, handle, at, material, own) in pieces {
                let e = commands.spawn((Mesh3d(handle), at, ChildOf(nodes[side]))).id();
                if let Some(mat) = material {
                    commands.entity(e).insert(mat);
                }
                if let Some(own) = own {
                    commands.entity(e).insert(own);
                }
            }
            state.nodes = [Some(nodes[0]), Some(nodes[1])];
            state.cut = left > 0 || right > 0;
            state.cut_tried = true;
            if log() {
                println!("t {:.2}: transport {} (h_{:08x}): doors cut from its model: {left} triangles left, {right} right", player.as_ref().map_or(0.0, |p| p.sim_time), name_of(v.name), v.name);
            }
        }
        for i in 0..2 {
            let target = if state.want[i] { 1.0 } else { 0.0 };
            let step = dt / DOOR_TIME;
            state.open[i] = if state.open[i] < target { (state.open[i] + step).min(target) } else { (state.open[i] - step).max(target) };
        }
        for i in 0..2 {
            if let Some(e) = state.nodes[i] {
                if let Ok(mut tr) = transforms.get_mut(e) {
                    let o = state.open[i];
                    let e = o * o * (3.0 - 2.0 * o);
                    tr.translation = Vec3::new(0.0, 0.0, DOOR_SLIDE * e);
                }
            }
        }
        if !decor_q.iter().any(|d| d.root == root) {
            let m_mat = mats.add(plain([0.42, 0.43, 0.45], 0.6));
            let c_mat = mats.add(plain([0.07, 0.07, 0.08], 0.85));
            commands.spawn((Mesh3d(meshes.add(ladder_mesh())), MeshMaterial3d(m_mat), Transform::IDENTITY, NotShadowCaster, TransportDecor { root }, ChildOf(root)));
            commands.spawn((Mesh3d(meshes.add(chairs_mesh())), MeshMaterial3d(c_mat), Transform::IDENTITY, NotShadowCaster, ChildOf(root)));
        }
        if let Ok(mut doors) = DOORS.lock() {
            if let Some(s) = doors.iter_mut().find(|s| s.name == v.name) {
                *s = state;
            }
        }
    }
}

/// The same step trigger for boarding and its hint, including the climb's 0.7 m allowance for uneven ground.
fn at_steps(place: Mat4, feet: Vec3) -> bool {
    let start = place.transform_point3(STEP_START);
    Vec2::new(feet.x - start.x, feet.z - start.z).length() <= STEP_RADIUS && (feet.y - start.y).abs() <= 0.7
}

/// Reloaded's directions for boarding without a button. Once inside the trigger a fresh approach is needed.
fn boarding_hint(panel: &mut UsePanel, inside: bool) {
    if panel.prompt.is_none() && panel.target.is_none() {
        let text = if inside { "Back away, then walk toward the steps." } else { "Walk to the steps on the chopper's left to board." };
        panel.prompt = Some(Prompt::Special { glyph: false, text: text.into() });
    }
}

/// The prompt at a transport's passenger door and the hold that opens or closes it. With no door in reach, a grounded
/// attack chopper offers directions in the old vehicle prompt's reach. The climb itself takes no hold or target ring.
fn door_prompt(usables: Option<Res<Usables>>, ctl: Res<VehicleControl>, player: Res<Player>, time: Res<Time>, mut board: ResMut<Board>, mut use_panel: ResMut<UsePanel>) {
    let reset = |b: &mut Board| { b.hold = 0.0; b.target = None; };
    if player.dead || player.loaded.is_none() || player.absent || ctl.session.is_some() || script::blocks_input(&player) || player.scope >= 0.5 {
        reset(&mut board);
        return;
    }
    let Some(usables) = usables else { reset(&mut board); return };
    let feet = player.position + Vec3::Y * GROUND;
    let mut best: Option<(u32, usize, f32, Vec3)> = None;
    for v in usables.choppers().filter(|v| v.arch == super::chopper::TRANSPORT && v.usable() && !v.rolling() && !v.hanging()) {
        let place = v.place();
        for side in 0..2 {
            let w = place.transform_point3(DOOR_CENTRE[side]);
            let d = Vec2::new(w.x - feet.x, w.z - feet.z).length();
            if d <= DOOR_NEAR && (w.y - player.position.y).abs() <= 2.6 && best.is_none_or(|b| d < b.2) {
                best = Some((v.name, side, d, w));
            }
        }
    }
    let Some((name, side, _, at)) = best else {
        reset(&mut board);
        for v in usables.choppers().filter(|v| v.arch != super::chopper::TRANSPORT) {
            let place = v.place();
            if v.reach(place, player.position, false).is_some() && v.usable() && !v.rolling() && !v.hanging() && v.exit_anywhere().is_some() {
                boarding_hint(&mut use_panel, board.near && at_steps(place, feet));
                break;
            }
        }
        return;
    };
    let want_open = DOORS.lock().ok().and_then(|d| d.iter().find(|s| s.name == name).map(|s| s.want[side])).unwrap_or(true);
    let text = if want_open { DOOR_PROMPT_SHUT } else { DOOR_PROMPT_OPEN };
    let ours = match &use_panel.prompt {
        None => {
            use_panel.prompt = Some(Prompt::Special { glyph: true, text: text.to_string() });
            use_panel.target = Some(at);
            use_panel.ring.colour = RingColour::Usable;
            true
        }
        Some(Prompt::Special { text: t, .. }) => t == text && use_panel.target == Some(at),
        _ => false,
    };
    if !ours {
        reset(&mut board);
        return;
    }
    let down = player.use_held && super::skills::lets_act(&player);
    if !down {
        board.hold = 0.0;
        board.latch = false;
        return;
    }
    if board.latch {
        return;
    }
    if board.target != Some((name, side)) {
        board.target = Some((name, side));
        board.hold = 0.0;
    }
    board.hold += frame_dt(&time);
    use_panel.held = board.hold.min(DOOR_HOLD);
    if board.hold < DOOR_HOLD {
        return;
    }
    board.latch = true;
    board.hold = 0.0;
    if let Ok(mut doors) = DOORS.lock() {
        if let Some(s) = doors.iter_mut().find(|s| s.name == name) {
            s.want[side] = !s.want[side];
            if log() {
                println!("t {:.2}: transport {} door {}: {}", player.sim_time, name_of(name), if side == 0 { "left" } else { "right" },
                         if s.want[side] { "opening" } else { "closing" });
            }
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum RingPart { Slot, Fill, Label }

#[derive(Default)]
struct RingHud {
    texels: Option<(u32, u32, Vec<u8>)>,
    image: Option<(Handle<Image>, usize)>,
}

/// The game's countdown ring over a move (play_special_use.rs `ring_hud`: the base ring h_05626ad2, the fill h_079bdeb6 lit
/// where its grey is at least the time gone, and the action word in the body font; here one ring, the player's move).
#[allow(clippy::too_many_arguments)]
fn ring_hud(mut commands: Commands, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>, mut cache: ResMut<HudImages>, mut hud: Local<RingHud>,
            mut parts: Query<(Entity, &RingPart, &mut Visibility)>, mut nodes: Query<&mut ImageNode>, mut texts: Query<&mut RecordText>, off: Res<super::hud::HudOff>) {
    if off.0 {
        return;
    }
    let seen = SEEN.lock().ok().and_then(|s| s.clone()).filter(|s| s.t < s.total);
    // (made at the first move, and made again on a map after the last one's HUD was despawned: `parts` empty)
    if parts.is_empty() {
        let Some(_) = seen.as_ref() else { return };
        let base = texture(&mut game.0, &mut images, &mut cache, RING_BASE);
        hud.texels = game.0.texture_rgba(RING_FILL);
        let window = commands.spawn((HudRoot, Name::new("chopper move ring"), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0),
                                                                                       height: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() })).id();
        let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(window))).id();
        let shadow = Color::srgb_u8(10, 10, 10).with_alpha(1.0 - 0.5f32.powf(2.2));
        commands.spawn((RingPart::Slot, ChildOf(screen), Visibility::Hidden, at(RING_AT.x, RING_AT.y, RING_SIZE, RING_SIZE), flipped(base.unwrap_or_default())));
        commands.spawn((RingPart::Fill, ChildOf(screen), Visibility::Hidden, at(RING_AT.x, RING_AT.y, RING_SIZE, RING_SIZE), flipped(Handle::default())));
        commands.spawn((RingPart::Label, ChildOf(screen), Visibility::Hidden, record_text("", LABEL_AT.x, LABEL_AT.y, &BODY12,
                        vec![Color::srgb_u8(LABEL_COLOUR[0], LABEL_COLOUR[1], LABEL_COLOUR[2])], Some(shadow), Across::Centre)));
        hud.image = None;
        return;
    }
    for (e, part, mut vis) in &mut parts {
        let want = if seen.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        let Some(s) = seen.as_ref() else { continue };
        match *part {
            RingPart::Fill => {
                let Some((w, h, px)) = hud.texels.clone() else { continue };
                let cut = (s.t / s.total.max(1e-4)).clamp(0.0, 1.0) * 255.0;
                let lit = px.chunks_exact(4).filter(|p| p[3] > 0 && p[0] as f32 >= cut).count();
                if hud.image.as_ref().is_some_and(|f| f.1 == lit) {
                    continue;
                }
                let texels: Vec<u8> = px.chunks_exact(4).flat_map(|p| if p[3] > 0 && p[0] as f32 >= cut { [255, 255, 255, p[3]] } else { [0, 0, 0, 0] }).collect();
                let image = Image::new(bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                                       bevy::render::render_resource::TextureDimension::D2, texels,
                                       bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default());
                let handle = match hud.image.take() {
                    Some((h, _)) => {
                        if let Some(img) = images.get_mut(&h) {
                            *img = image;
                        }
                        h
                    }
                    None => images.add(image),
                };
                if let Ok(mut node) = nodes.get_mut(e) {
                    node.image = handle.clone();
                }
                hud.image = Some((handle, lit));
            }
            RingPart::Label => {
                if let Ok(mut t) = texts.get_mut(e) {
                    if t.text != LABEL_WORD {
                        t.text = LABEL_WORD.to_string();
                    }
                }
            }
            RingPart::Slot => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hint follows the steps on a turned craft and leaves a real use prompt or target alone.
    #[test]
    fn boarding_directions_follow_the_steps_without_claiming_use() {
        let place = Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let foot = place.transform_point3(STEP_START);
        let mut panel = UsePanel::default();
        boarding_hint(&mut panel, at_steps(place, foot + Vec3::Z * (STEP_RADIUS + 0.1)));
        assert!(matches!(&panel.prompt, Some(Prompt::Special { glyph: false, text }) if text.contains("left")));
        assert!(panel.target.is_none());
        let first = panel.prompt.clone();
        boarding_hint(&mut panel, true);
        assert_eq!(panel.prompt, first);
        panel.prompt = None;
        panel.target = Some(foot);
        boarding_hint(&mut panel, true);
        assert!(panel.prompt.is_none());
        panel.target = None;
        boarding_hint(&mut panel, at_steps(place, foot));
        assert!(matches!(&panel.prompt, Some(Prompt::Special { glyph: false, text }) if text.starts_with("Back away")));
    }

    #[test]
    fn the_door_boxes_and_parts_are_the_designs() {
        // (the design's ladder rails are at x +-0.24, its four chairs in the cabin)
        assert_eq!(CHAIRS.len(), 4);
        for (x, z, _) in CHAIRS {
            assert!(x.abs() > 1.0 && x.abs() < 1.2 && z > 0.4 && z < 1.7);
        }
        for side in 0..2 {
            let [lo, hi] = DOOR_BOX[side];
            assert!(lo.x < hi.x && lo.y < hi.y && lo.z < hi.z);
            assert!(lo.x.abs() > 1.0 && hi.x.abs() < 1.8);
        }
        // (a triangle of the left door's box is the left door's; the mirrored one the right's)
        let tri = |x: f32| vec![Vec3::new(x, -1.0, -1.5), Vec3::new(x, 0.0, -1.5), Vec3::new(x, 0.0, -1.0)];
        let placed: Vec<Vec3> = [tri(-1.5), tri(1.5)].concat();
        let idx: Vec<u32> = (0..6).collect();
        let [l, r] = door_tris(&placed, &idx);
        assert_eq!((l.len(), r.len()), (3, 3));
        assert!(l.iter().all(|&i| i < 3) && r.iter().all(|&i| i >= 3));
    }

    #[test]
    fn a_cabin_chair_has_its_seat_and_its_chair() {
        // (#973: a mate boarded into a cabin chair sits on its pad over the cabin floor, its feet on the floor, and has the chair pose: the
        // seat's points in the transport's frame follow the design's chairs, and `Chair::of` gives a chair, in the chair's own frame)
        let (lo, hi) = (Vec3::new(-5.94, -2.27, -8.44), Vec3::new(5.94, 5.12, 11.53));
        for (i, &(x, z, _)) in CHAIRS.iter().enumerate() {
            let seat = super::vehicle_riders::Seat::Chair(i);
            let p = super::vehicle_ai::seat_local(seat, lo, hi, 0.0);
            assert_eq!(p.hips, Vec3::new(x, CF + CHAIR_HIPS, z));
            assert_eq!(p.feet, Vec3::new(x, CF, z));
            assert!(p.head.y > p.hips.y + 0.5 && p.head.y < p.hips.y + 0.8, "its head over its hips as a seat's");
            assert!(super::vehicle_cab_pose::Chair::of(seat).is_some());
        }
    }

    #[test]
    fn our_meshes_are_closed_boxes() {
        for m in [ladder_mesh(), chairs_mesh(), steps_mesh()] {
            let Some(VertexAttributeValues::Float32x3(_)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("positions") };
            let Some(VertexAttributeValues::Float32x3(n)) = m.attribute(Mesh::ATTRIBUTE_NORMAL) else { panic!("normals") };
            assert!(!n.is_empty());
            assert!(!n.iter().any(|v| Vec3::from(*v).length() < 0.9), "a face has no normal");
        }
    }
}
