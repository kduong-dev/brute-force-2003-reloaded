//! Turrets 2 (#476): the player takes a turret over. There is no seat and no gunner: a
//! turret-trigger's OPERATE for the character the player controls (0x200f50, play_triggers.rs
//! `operate_turret`) runs FUN_0008a560(slot, turret), which keeps the body, cuts the pad's
//! controller from it (its controls and its brain off) and gives the player slot a turret
//! controller (vtable 0x3944f4) with a view of its own, a `turret_camera` (FUN_00145060). The
//! controller's update (0x144fc0, then the gunner update FUN_0022a7c0) runs every frame until one
//! of three things ends the session, and FUN_0008a560(slot, 0) gives the body back. Sources:
//! todo/233-campaign-turrets/leads2.md §1, §2, §6.1 and §8, spec2.md §1-§3 and §6 (#145's takes
//! 01, 04, 05, 13 and 14 in todo/145-hawk-actions), rest_pose.md §5.2 and §9, #233's takes 10-18,
//! 33 and 36 (a take named alone below is #233's), and the code map's rows cited;
//! docs/play/turrets.md has the checks.
//!
//!  - **Who** (`take`): the turret-trigger's subject must be the character the player controls
//!    (its player slot, 0x8cf60). On e05 that's the end of a controlled Hawk's System Bypass at
//!    the console h_e2b59f15 (its USE_OBJECT through the router to the turret-trigger h_fceb51ee,
//!    play_special_use.rs); an ordered Hawk's use reaches the trigger too and gives nobody the
//!    turret (#145 take13), nor do a cancel or a death in the countdown, which send no USE_OBJECT.
//!    The take-over comes the frame after the countdown runs out, as the triggers take the event
//!    (#145 take01: the cut 0.14 s after the countdown's zero, 0.07 s after the use's end).
//!  - **The take-over** (FUN_0008a560, 0x22acf0): the body is kept (slot+0x18) where it stands,
//!    its controls off (`connected`: play_script.rs `blocks_input`, so no press, prompt, item,
//!    skill or squad pick reaches it: the d-pad hands nothing over, take36) and its brain off (the
//!    demo runs none on the controlled character); it plays its use's end clip out and stands
//!    (#145 take01: SPECIAL_USE_END, idle from 12.487 s, not a step). Its follow camera is cut
//!    every frame meanwhile, as an uncontrolled character's is (FUN_000702a0 at 0x70548), and the
//!    demo's first-person view is suspended as under another camera (play.rs `follow_camera`'s
//!    `blocked`). The turret's team is kept to give back (controller+0x34), its countdown set to
//!    3.0 and its view's zoom to 1.0.
//!  - **The view** (`place_view`): a new follow camera on the turret (`camera::follow_object`, with
//!    0x22a610's five values), so its first frame is a cut: no fade, no flash, no sound (spec2 §2).
//!    The pivot 1.0 m over the turret's root, the boom (0, 0.5, 0.86) x 2.0 m in the frame of
//!    muzzle 0's clean aim (`Turrets::aim`, FUN_0001d0c0's frame): 1.0 m above the pitch hinge and
//!    1.72 m behind it, looking along the barrels and turning with them; `turret_camera`'s 60
//!    degrees across the 4:3 picture (`Game::follow_camera_fovs`), divided by the zoom
//!    (FUN_0006c720). The wall test leaves the turret's own collision out (0x6efb0). On e05 at rest
//!    the eye is at (43.830, 52.760, -59.470) looking along (-0.943, 0, 0.332), level
//!    (rest_pose.md §9; take10's live read 43.821, 52.761, -59.496 with the yaw hinge 0.9 degrees
//!    off rest).
//!  - **The HUD**: the character's goes with the controlled character (spec2 §3: the bars, the
//!    radar, the item and weapon boxes, the prompt and the reticles, from the cut's frame to the
//!    frame back): every `HudRoot` hidden (`hud::HudHidden::turret`), and back whole on the first
//!    frame back. A hit on the body shows nothing meanwhile (take11: no bar, no shake), nor does
//!    its low health blur the view: the turret's camera runs no screen-effect block, its target
//!    not being a character (0x71335; play_dof.rs). The turret's own HUD is play_turret_hud.rs's
//!    (#478), kept in the session (`Session::hud`) and drawn until it ends.
//!  - **The end** (`control`, in the controller's order): the turret gone from the world (0x144fc0:
//!    its controller finds no item and is deleted, and its destructor 0x144f20 gives the body back,
//!    FUN_0008a560(slot, 0) at 0x144f32): a destroyed turret breaks the frame after its death
//!    (play_scenery.rs) and the session ends with it, as it would for a destroyer-trigger's taking
//!    it away (`Arena::is_gone`; none names a turret on e05), the controller's 3.0 s countdown for
//!    a dead turret (0x22a89c) running out never (unfilmed); the body dead (0x22aa42, at once:
//!    take12's hooks have it and FUN_0008a560(slot, 0) at the death's own clock); A, VB_JUMP 36, on
//!    the press (0x22ac91; #145 take14's hook 0x8a560(0) from 0x22ac96 before the release): an A
//!    held since before the take-over does nothing (take16), a tap 0.34 s after the cut ends it at
//!    once (take17). The pad's A alone (`Triggers::pad_press`): on the keyboard it is E, the use key,
//!    on its press (#826, the product owner's decision, as E gets out of the hummer and the chopper;
//!    Space, VB_JUMP's key, did before), not under the free camera or the editor's flight, whose up E
//!    is (`driving::Blocks::flying`); an E held through the take-over (a placed turret's hold of it)
//!    does nothing, as take16's A, and an E held on out of the session arms no use until it is let
//!    go (play_usables.rs `Usables::hold_over`, play_weapon_pickups.rs `Guns::hold_over`), so it
//!    doesn't take a placed turret straight over again nor pick up a gun lying in front of the
//!    body; E's key repeat is no press (`vehicles::GetOut::key`); Y, VB 10, by a body without
//!    System Bypass (0x22ac59: the turret destroys itself
//!    and lets go in that frame, below). The turret is left with its team back (+0x1c0 =
//!    controller+0x34). The body's camera, cut every frame while it was left, starts from its boom's
//!    full length and eases in (spec2 §6: "snaps, then eases"). Leaving the map ends the session
//!    with it (`leave_map`).
//!  - **Y** (#479, play_turret_reprogram.rs has the cases, the banner and the numbers; `control` reads
//!    the press): a body with System Bypass whose team isn't the turret's kept team reprograms it
//!    (the kept team becomes the body's, the controls die, the countdown runs 2.8 s, the banner crosses
//!    the screen, the HUD's controls fade out); with the kept team already the body's it is a plain
//!    disconnect (0.5 s, no banner); a body without System Bypass destroys the turret (ten times its
//!    hit points, in the frame of the press: the death, its payment and the release come with it). The
//!    countdown's end is the same `End::Countdown` as a dead turret's.
//!
//! Under the pause the session stands as the rest does (the gunner update takes dt as 0, and no
//! press is read under a menu, E's neither: `vehicles::GetOut::key`): the A that closes the pause menu leaves the player on the turret,
//! RT and Y in it do nothing, and the clock stands (take13-15); BACK's objectives stand it too
//! (take33).
//!
//! The aim and the fire (#477) are play_turret_gun.rs's: the session's `gun` (the turret's weapon,
//! taken at the take-over and given back at the end) and its `zoom`, which the gunner update moves
//! with the trigger. The sound system hears from the view while a session runs (`listener`, set
//! by `place_view`: FUN_00178c10 gives a camera whose target isn't a character the camera's own
//! transform), so the turret's shots, 86 m from e05's console, are heard.
//!
//! The turret's own AI (#480, play_turret_ai.rs) is off while a session runs (the take-over clears
//! `TurretAim::ai`; the AI drops its target and aim point) and back on at the end, with its timers at 0
//! (0x22acf0) and its weapon taken from what the session gave back.
//!
//! Not here: the squad's doings meanwhile, and what a reprogrammed turret then does to the enemies (the
//! turret AI of #480 and #540 runs it on the team the release leaves, unchecked against the game: take48's
//! 17 shots from one turret hit nothing, todo/233 spec479 §8 Q4). Nor
//! what still keys to the body (docs/play/turrets.md, "Readers that key to the body"): the blasts'
//! and effects' shakes measure from the body's camera and the body; the systems in Update after
//! `follow_camera` see the body's camera, which `place_view` replaces later in the frame
//! (`TurretControl::slot_view` is the view they are to read). A body the cover rule had faded
//! keeps that alpha while it's left, its camera's forced cut skipping `step_alpha` (play_camera.rs
//! `update`); it shows again only from the frame after the session ends (the flag lags a frame), as no body is faded while the
//! turret's view is the picture (#648, play_stealth.rs `fade_bodies`): e05's Hawk isn't faded at the console, nor is Tex at m09_b's h_1b2a7b46 (#481: opaque
//! before the take-over and after the A), so a faded body being left stays untested.
//!
//! A turret the map editor placed (#538, play_placed_turrets.rs) has no console and no turret-trigger: its
//! take-over is the demo's own, X held on its usable (play_usables.rs `Usable::of_turret`, the prompt "Hold
//! [X] to activate Turret."), which `control` takes from `Usables::take_turrets` and asks as a
//! turret-trigger's OPERATE is asked (`take`, the same refusals).
//!
//! Test hooks (the HUD's are play_turret_hud.rs's): BF_TEST_TURRET_TAKE=<s>,<turret> has the player take
//! the turret of that object name (`h_17ffb9f3` or the hex alone: the names the turret logs print; or
//! `placed:<n>`, the n-th turret the map editor placed) over at
//! that sim time, once, as a turret-trigger's OPERATE would (`take`, with its refusals), for a map whose
//! turret-triggers the demo can't reach (m03_b's turrets have none: #543's session on an instant-ray
//! turret); BF_TURRET_LOG=1 logs each take-over (the turret, the eye, the look and the field of
//! view of its first frame) and each end (why, after how long), =2 the view every frame;
//! BF_TRIGGER_LOG=1 shows the turret-trigger's OPERATE and whom it gives the turret. The session's
//! ends come from the hooks there are: BF_TEST_VB=36,<s>[,<hold s>] presses the pad's A at that time
//! (play_hints.rs; held, a press button counts its first frame only, as the pad's mode 1 does, so
//! a hold across the cut is take16's A held), BF_TEST_KEYS=<s>,e[,<hold s>] on the test map E (#826,
//! play_testtools.rs), BF_TEST_DIE=<s> kills the body (play.rs),
//! BF_TEST_HIT=<s>,<s> with BF_TEST_HIT_NEAR=<x>,<z> at the turret destroys it (play_scenery.rs:
//! each hit 50 BALLISTIC x 0.5, two take e05's 50 hit points). BF_TEST_HURT with BF_DOF_LOG=1
//! shows the body's low health leaving the view unblurred.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use super::turret_gun::GunState;
use super::turret_hud;
use super::turret_reprogram::{self as reprogram, Banner};
use super::turrets::{Turret, TurretAim, TurretHinges, TurretUpdate, TurretWeapon, Turrets};
use super::*;

/// The `turret_camera` archetype (0xe5cadbd0, the name the turret controller's view is made of:
/// controller+0x30, FUN_00145060; recovered by hashing, leads2 §14): common's objecttypes line 735,
/// a `<follow-camera>` with fov 60, clip-plane-near 0.1 and far 250.
const TURRET_CAMERA: u32 = 0xE5CA_DBD0;
/// `turret_camera`'s fov (degrees across the 4:3 picture) where the data has none: the archetype's
/// 60 (`Game::follow_camera_fovs` reads it).
const TURRET_FOV: f32 = 60.0;
/// `turret_camera`'s clip-plane-near (h_04570f05): 0.1 m, the levels' follow cameras' too.
const TURRET_NEAR: f32 = 0.1;
/// The view's pivot over the turret's root (0x22a610: its vtable +0x40 frame's +0x24 plus
/// [0x3a4f78] = 1.0 on y): on the human turret's model the pitch hinge itself. A turret the map
/// editor placed (#538) has its take-over's use point there too (play_placed_turrets.rs).
pub(super) const PIVOT_UP: f32 = 1.0;
/// The view's boom direction in the aim frame (0x22a610: 0, 0x3f000000, 0x3f5c28f6): 30 degrees
/// above straight back (+z back). Not unit: FUN_000702a0 puts the camera at the distance times it.
const BOOM_DIR: Vec3 = Vec3::new(0.0, 0.5, 0.86);
/// The view's boom distance (0x22a610: 0x40000000). #145 take01's bolt tracks put the camera 1.02 m
/// over the muzzle line, the full boom (leads2 §1.3).
const BOOM_DISTANCE: f32 = 2.0;
/// The controller's countdown at the take-over (0x22acf0: controller+0x3c = 3.0), which runs for a
/// dead turret (and a reprogram, #479) and ends the session at 0 (0x22a89c).
const COUNTDOWN: f32 = 3.0;
/// VB_JUMP, the A button (FUN_0022a7c0: not 0 on the pad gives FUN_0008a560(slot, 0) at 0x22ac91;
/// `a-button vb="36"` mode 1, a press edge, in common/game-options-en.xml). Read on the pad alone
/// since #826 (`Triggers::pad_press`): its key, Space, no longer lets the turret go; E does.
const VB_JUMP: i64 = 36;
/// FUN_0001d0c0's switch of the up hint: a direction whose y is more than this (cos 10 degrees,
/// 0.9848) up or down takes world z as its up instead of world y.
const UP_SWITCH: f32 = 0.9848;
/// The game's picture is 4:3: tan(half the field down) = this x tan(half the field across).
const ACROSS_TO_DOWN: f32 = 0.75;

/// Whether the player runs a turret (the player slot's controller is a turret controller, its
/// controlled character none: slot+0x10 = 0). Read where the body's controls are cut
/// (play_script.rs `blocks_input`) and by the triggers (a turret-trigger's subject is then no
/// player's). Set by `control`; cleared by it at the end and as a map is left (`leave_map`).
static CONNECTED: AtomicBool = AtomicBool::new(false);

/// Whether the player runs a turret (see CONNECTED).
pub fn connected() -> bool {
    CONNECTED.load(Ordering::Relaxed)
}

/// The sound system's listener while the player runs a turret: the turret's view's eye as
/// `place_view` last placed it. FUN_00178c10 gives a camera whose target isn't a character (the
/// turret's: 0x22a610's view) the camera's own transform (FUN_0003d730) and leaves its indoors flag
/// as it was, as for a cutscene's camera. None while no session runs or before its view is placed.
static LISTENER: Mutex<Option<Vec3>> = Mutex::new(None);

/// Where the sound system hears from while the player runs a turret (see LISTENER): play.rs
/// `play_sounds`, play_sound_triggers.rs `listener` and play_effects.rs's effect sounds take it
/// over the body's place (#477: the turret's muzzle sound, h_f06a5d1b, carries 80 m, and e05's body
/// stands 86 m from its turret).
pub fn listener() -> Option<Vec3> {
    LISTENER.lock().ok().and_then(|l| *l)
}

/// The listener set (`place_view`) or cleared (a session's end, `leave_map`).
fn set_listener(at: Option<Vec3>) {
    if let Ok(mut l) = LISTENER.lock() {
        if *l != at {
            *l = at;
        }
    }
}

/// Leaving the map (play.rs `end_play`: a level's end, a restart, a quit): the session ends with
/// it, so none goes on into the next map, and the HUD's turret flag is cleared for that map's
/// first frame (the slot's teardown 0x8a1b0 releases the controller and gives the body back,
/// 0x8a1f1). No team is given back: the turret goes with the map.
pub fn leave_map(ctl: &mut TurretControl, hidden: &mut hud::HudHidden) {
    if let Some(s) = ctl.session.take() {
        if std::env::var("BF_TURRET_LOG").is_ok() {
            println!("turret h_{:08x} left with the map", s.name);
        }
    }
    hidden.turret = false;
    CONNECTED.store(false, Ordering::Relaxed);
    set_listener(None);
}

/// The player's session on a turret: the turret controller's state (0x48 bytes, vtable 0x3944f4;
/// leads2 §1.4), its view, the turret's weapon meanwhile (#477), its HUD (#478) and its banner
/// (#479: Y, play_turret_reprogram.rs).
pub(super) struct Session {
    /// the turret's model root (the `Turret` entity): the controller's item (+0xc / +0x10)
    pub turret: Entity,
    /// its place in `Level::objects` (its collision, which its view's wall test leaves out)
    pub object: usize,
    /// its object's name (the log)
    pub name: u32,
    /// the body the player comes back to (slot+0x18), by its root: a hand-over's new controlled
    /// character isn't it (`End::Body`)
    body: Option<Entity>,
    /// controller+0x34: the team the turret is left on (its team at the take-over, 0x22acf0; Y's
    /// reprogram changes it to the body's, 0x22abe3: play_turret_reprogram.rs)
    pub kept_team: i64,
    /// controller+0x3c: the countdown (COUNTDOWN), run while the turret is dead or reprogramming (Y
    /// sets it to 2.8, or 0.5 for a turret that is the squad's already)
    pub countdown: f32,
    /// controller+0x40 bit 0: reprogramming (Y accepted, 0x22abea and 0x22ac2f): the controls are dead
    /// and the countdown runs out the session (play_turret_gun.rs `gunner`, `control`)
    pub reprogramming: bool,
    /// the HUD root's second child, the banner "REPROGRAMMING TURRET" (+0x3c; started by Y's reprogram)
    pub banner: Banner,
    /// controller+0x38: the view's zoom, 1.0 to 3.0: 1.0 from the take-over, then the gunner's auto
    /// zoom (play_turret_gun.rs)
    pub zoom: f32,
    /// the turret's weapon through the session (play_turret_gun.rs): taken from the turret at the
    /// take-over and given back at the end
    pub gun: GunState,
    /// the turret's HUD (play_turret_hud.rs: the controls widget FUN_000ca4e0, made by the controller's
    /// HUD root FUN_0022aec0 at the take-over): its fade, the sticks the gunner gives its rings and
    /// the nodes
    pub hud: turret_hud::State,
    /// the view: the `turret_camera` follow camera (a new one, cut on its first frame)
    view: camera::Rig,
    /// the sim time of the take-over (the log)
    since: f32,
    /// the view has been placed (its first frame is logged with BF_TURRET_LOG)
    placed: bool,
}

impl Session {
    /// The turret's view as `place_view` last placed it: its eye and its turn (-z ahead), before
    /// the PostUpdate shake. What the picture is drawn from while the session runs
    /// (`TurretControl::slot_view`) and where the sounds are heard from (`listener`).
    pub fn view(&self) -> (Vec3, Quat) {
        (self.view.at, self.view.turn)
    }
}

/// The player slot's turret controller (`Session`): None while the player is on a character.
#[derive(Resource, Default)]
pub(super) struct TurretControl {
    pub session: Option<Session>,
}

impl TurretControl {
    /// The player slot's view (FUN_0008b790): the turret's while a session runs and its view has
    /// been placed (the third case, the view whose target is the slot's item), else the follow
    /// camera's on the controlled character (`camera::view`). Nothing reads it yet: the turret's
    /// shots leave along its barrels, not along a ray from the view (play_turret_gun.rs); it is for
    /// the readers that still key to the body (docs/play/turrets.md, "Readers that key to the
    /// body") and the turret's HUD (#478).
    #[allow(dead_code)]
    pub fn slot_view(&self, p: &Player) -> (Vec3, Quat) {
        self.session.as_ref().filter(|s| s.placed).map_or_else(|| camera::view(p), Session::view)
    }
}

/// The take-over: the turret controller's update and the take-overs the triggers asked for, after
/// the turrets' find and pay and before the gunner (play_turret_gun.rs) and the slew; the view
/// after the turrets are posed (play_turrets.rs: a schedule of its own, so the other schedules keep
/// main's order; nothing runs here until a turret is taken).
pub fn plugin(app: &mut App) {
    app.init_resource::<TurretControl>()
        .add_systems(TurretUpdate, control.after(turrets::pay_rewards).before(turrets::slew_turrets).run_if(in_state(AppState::Playing)))
        .add_systems(TurretUpdate, place_view.after(turrets::pose_turrets).run_if(in_state(AppState::Playing)));
}

/// What ends a session, in the order the controller's update finds them (0x144fc0, then
/// FUN_0022a7c0), for the log.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    /// the controlled character isn't the body any more: a hand-over by something else
    /// (FUN_0008a720 leaves the item first, 0x8a745; the squad's picks are blocked meanwhile, so
    /// none is known to come here: a guard). A restart ends the session in `leave_map`
    Body,
    /// the turret has left the world: 0x144fc0 finds no item, 0x144f20 at 0x144f32. Its break
    /// despawns it (play_scenery.rs); a destroyer-trigger only hides it, alive, and marks its
    /// breakable gone (`Arena::is_gone`, play_triggers.rs), which is read as `Turrets::targets`
    /// reads it (no destroyer names a turret on e05: code only)
    Gone,
    /// the controller's countdown ran out on a dead or reprogramming turret (0x22a89c)
    Countdown,
    /// the body died (0x22aa42)
    Dead,
    /// A was pressed (0x22ac91), or E on the keyboard (#826)
    Button,
    /// Y was pressed by a body without System Bypass (0x22ac59-0x22ac6d): the turret is dealt 10 x its
    /// hit points, dies, pays and lets the player go in the one frame (play_turret_reprogram.rs)
    SelfDestruct,
}

/// What the take-over and the end read and set on a turret: its object, its hinges, its wanted
/// angles and AI, and its weapon's kept state.
type ControlQuery<'w, 's> = Query<'w, 's, (Entity, &'static mut Turret, &'static TurretHinges, &'static mut TurretAim, &'static mut TurretWeapon)>;

/// What the controller's update reads in one frame (0x144fc0, then FUN_0022a7c0's cases 1 to 3 in
/// order), for `decide`: plain values, so the order the game's checks come in is unit-tested.
#[derive(Clone, Copy, Debug)]
struct Frame {
    /// the controlled character isn't the body the session kept (`End::Body`)
    body_gone: bool,
    /// the turret has left the world (`End::Gone`): no entity, or taken out by a destroyer-trigger (`gone`)
    turret_gone: bool,
    /// the turret is alive (+0x37c bit 0)
    alive: bool,
    /// the controller's reprogramming bit (+0x40 bit 0)
    reprogramming: bool,
    /// the controller's countdown (+0x3c) before this frame's step
    countdown: f32,
    /// the frame's time (0 under a pause)
    dt: f32,
    /// the body is dead (+0x70 bit 0)
    body_dead: bool,
    /// Y was pressed this frame (VB 10's press edge), and the case it would be (the body's System
    /// Bypass, the kept team and the body's team: `reprogram::case`); None: not pressed
    y: Option<reprogram::Case>,
    /// A was pressed this frame (VB_JUMP's press edge on the pad), or E on the keyboard (#826: `vehicles::GetOut::key`)
    a: bool,
    /// the self-destruct has something to hurt (`reprogram::can_hurt`)
    can_hurt: bool,
}

/// What the frame comes to (`decide`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Verdict {
    /// the controller's countdown after the frame's step: it runs only for a dead or a
    /// reprogramming turret. Y's own countdown (`reprogram::start`) is set after it, in the frame
    /// of the press, as the game's 0x22abf2 comes after the call's start
    countdown: f32,
    /// Y was taken (case 3 ran and it was pressed) and which case it was. Its effects (the reprogram's
    /// and the plain disconnect's `reprogram::start`) are applied before the end, as the game's Y
    /// comes before its A: a frame with both reprograms and then lets go
    y: Option<reprogram::Case>,
    /// Y asked for the self-destruct of a turret with nothing to hurt (`reprogram::can_hurt`): it
    /// did nothing, and the session goes on
    refused: bool,
    /// what ends the session this frame, if anything
    end: Option<End>,
}

/// The controller's frame, in the game's order: the body gone from the slot (0x144fc0, 0x8a745), the
/// turret gone from the world (0x144fc0), then FUN_0022a7c0: the countdown of a dead or reprogramming
/// turret, ending at under 0 (case 1, 0x22a89c); the dead body (case 2, 0x22aa42); then, for a living
/// turret not being reprogrammed (case 3's gate, read before Y's effects), Y (0x22ab7d) and then A
/// (0x22ac78) in the one pass, A not an else of Y: A comes after Y's reprogram (which only sets the
/// bit and the countdown) and so lets go at once, but not after a self-destruct, whose end is the
/// frame's one. Each frame ends in at most one `End`, so the end's work (the self-destruct's
/// damage and payment) is done once.
fn decide(f: Frame) -> Verdict {
    let mut v = Verdict { countdown: f.countdown, y: None, refused: false, end: None };
    if f.body_gone {
        v.end = Some(End::Body);
        return v;
    }
    if f.turret_gone {
        v.end = Some(End::Gone);
        return v;
    }
    let controls = f.alive && !f.reprogramming;
    if !f.alive || f.reprogramming {
        v.countdown -= f.dt;
        if v.countdown < 0.0 {
            v.end = Some(End::Countdown);
        }
    }
    if v.end.is_none() && f.body_dead {
        v.end = Some(End::Dead);
    }
    if v.end.is_none() && controls {
        match f.y {
            Some(reprogram::Case::SelfDestruct) if !f.can_hurt => v.refused = true,
            Some(case) => {
                v.y = Some(case);
                if case == reprogram::Case::SelfDestruct {
                    v.end = Some(End::SelfDestruct);
                }
            }
            None => {}
        }
        if f.a && v.end.is_none() {
            v.end = Some(End::Button);
        }
    }
    v
}

/// The turret controller's update (0x144fc0, FUN_0022a7c0's cases 1 and 2, Y and A) and the
/// take-overs: the session's end first (`End`), then the turret-triggers' requests (`take`); while a
/// session runs, the body's camera cut and the HUD hidden. The time steps with the game's (dt 0
/// under a pause). The rest of the gunner update, the aim and the fire, is play_turret_gun.rs's.
///
/// **Y and A** (#479, 0x22ab7d-0x22ac91): the frame's checks and their order are `decide`'s (unit-tested):
/// case 3's gate, a living turret that isn't being reprogrammed, is read once, then Y (VB 10: the reprogram,
/// the plain disconnect or the self-destruct, play_turret_reprogram.rs) and A, in that order and in the one
/// call, as the game's. The reprogram's effects are applied before the end, so a frame with both presses
/// reprograms and lets go at once. The self-destruct's damage, payment and the release happen here, in the
/// frame of the press. In the game the aim, the zoom and the fire request of that same frame run before Y;
/// here Y and A come before the gunner (play_turret_gun.rs), so the frame of Y reads no stick: a difference
/// of one frame of aim, and of a shot pressed in the very frame of Y, which the controls dead from the next
/// frame on make nothing of.
#[allow(clippy::too_many_arguments)]
pub(super) fn control(mut ctl: ResMut<TurretControl>, tr: Option<ResMut<triggers::Triggers>>, mut player: ResMut<Player>, time: Res<Time>,
                      mut list: ControlQuery, mut hidden: ResMut<hud::HudHidden>, game: Res<GameData>,
                      mut hud: Query<&mut Visibility, Or<(With<hud::HudRoot>, With<Hud>)>>, mut tested: Local<bool>,
                      mut scenery: ResMut<super::scenery::Scenery>, mut campaign: ResMut<flags::Campaign>,
                      mut usables: Option<ResMut<super::usables::Usables>>, mut get_out: super::vehicles::GetOut, blocks: super::driving::Blocks,
                      mut guns: Option<ResMut<super::weapon_pickups::Guns>>) {
    let dt = frame_dt(&time);
    let log = std::env::var("BF_TURRET_LOG").is_ok();
    let now = player.sim_time;
    let body = player.loaded.as_ref().map(|l| l.root);
    // (the pad's A, or E on the keyboard, #826: not under the free camera or the editor's flight, whose up E is)
    // (E's read every frame, its key events with it: `GetOut::key`)
    let e = get_out.key(paused());
    let pressed = tr.as_ref().is_some_and(|t| t.pad_press(VB_JUMP)) || (e && !blocks.flying());
    let pressed_y = tr.as_ref().is_some_and(|t| t.button(reprogram::VB_Y));
    // the session's update
    if let Some(s) = ctl.session.as_mut() {
        // (the facts, then what the game's checks make of them: `decide`)
        let turret = list.get(s.turret).ok().map(|(_, t, ..)| *t);
        let body_team = player.team as i64;
        let frame = Frame {
            body_gone: body != s.body,
            turret_gone: turret.is_none_or(|t| gone(&t)),
            alive: turret.is_some_and(|t| t.alive),
            reprogramming: s.reprogramming,
            countdown: s.countdown,
            dt,
            body_dead: player.dead,
            y: pressed_y.then(|| reprogram::case_of(&player, s.kept_team)),
            a: pressed,
            can_hurt: turret.is_some_and(|t| reprogram::can_hurt(&scenery, &t)),
        };
        let verdict = decide(frame);
        s.countdown = verdict.countdown;
        if verdict.refused {
            // (a guard, not a case of the game's: every turret has what the self-destruct hurts)
            println!("t {now:.2}: turret h_{:08x} Y: the body can't bypass but the turret has nothing to hurt (no breakable in the scenery's list): Y does nothing, the player stays", s.name);
        }
        if let Some(case) = verdict.y {
            if log {
                println!("t {now:.2}: turret h_{:08x} Y: {}", s.name, match case {
                    reprogram::Case::Reprogram => format!("reprogramming, the kept team {} -> {body_team} (the body's), {} s, the banner (0x22abc7)",
                                                          s.kept_team, reprogram::REPROGRAM_TIME),
                    reprogram::Case::Plain => format!("the kept team {} is the body's: a plain disconnect, {} s, no banner (0x22ac2f)",
                                                      s.kept_team, reprogram::PLAIN_TIME),
                    reprogram::Case::SelfDestruct => "the body can't bypass: the turret destroys itself (0x22ac59)".to_string(),
                });
            }
            // (the reprogram's and the plain disconnect's effects, before the end: Y comes before A)
            reprogram::start(s, case, body_team);
        }
        let end = verdict.end;
        if let Some(why) = end {
            let s = ctl.session.take().expect("a session");
            // (the self-destruct's damage, then the turret's death: in the call that lets go, 0x22ac6d)
            if why == End::SelfDestruct {
                if let Ok((_, mut t, ..)) = list.get_mut(s.turret) {
                    let hp_before = scenery.hit_points(t.breakable.unwrap_or(usize::MAX));
                    let dealt = reprogram::self_destruct(&mut scenery, &mut campaign, &game.0, &player, &mut t);
                    if log {
                        println!("t {now:.2}: turret h_{:08x} self-destruct: {} hit points, {} dealt (NORMAL, no attacker), {}", s.name,
                                 hp_before.map_or("no".to_string(), |h| format!("{h:.1}")), dealt.map_or("nothing".to_string(), |d| format!("{d:.1}")),
                                 if t.alive { "still alive" } else { "dead, its reward paid" });
                    }
                }
            }
            // (the turret is left on the kept team, its own AI on, its weapon's accuracy cap back
            // at the record's max: 0x22acf0's other half)
            if let Ok((_, mut t, _, mut aim, mut w)) = list.get_mut(s.turret) {
                if t.team != s.kept_team {
                    t.team = s.kept_team;
                }
                aim.ai = true;
                s.gun.leave(&mut w, game.0.weapons.get(&t.kind), now);
            }
            CONNECTED.store(false, Ordering::Relaxed);
            set_listener(None);
            // (#826: the use button held as the session ends, the E that let the turret go among them, arms no use until it is let
            // go: held on past the use's hold it would take a placed turret straight over again, or, #826's review, swap the body's gun
            // for one lying in front of it, the take-over's own press having armed the pickup's hold all through the session)
            if let Some(u) = usables.as_mut() {
                u.hold_over();
            }
            if let Some(g) = guns.as_mut() {
                g.hold_over();
            }
            hidden.turret = false;
            show_hud(&mut hud, !hidden.editor);
            if log {
                println!("t {now:.2}: turret h_{:08x} left after {:.2} s: {}", s.name, now - s.since, match why {
                    End::Body => "the controlled character is another",
                    End::Gone => "the turret is gone (0x144fc0)",
                    End::Countdown => "the countdown ran out (0x22a89c)",
                    End::Dead => "the body is dead (0x22aa42)",
                    End::Button => "A / E (0x22ac91; E is Reloaded's own, #826)",
                    End::SelfDestruct => "Y: the turret destroyed itself (0x22ac6d)",
                });
            }
        }
    }
    // the take-overs (FUN_0008a560 from 0x20108b)
    if let Some(mut tr) = tr {
        for r in tr.take_turrets() {
            take(&mut ctl, &r, &mut list, &player, &game.0, body, log);
        }
    }
    // the take-overs of the turrets the map editor placed (#538), whose usable the player held X on
    // (play_usables.rs): asked as a turret-trigger's are
    if let Some(usables) = usables.as_mut() {
        for turret in usables.take_turrets() {
            take(&mut ctl, &triggers::TurretTake { trigger: 0, turret, subject: 0 }, &mut list, &player, &game.0, body, log);
        }
    }
    // BF_TEST_TURRET_TAKE: the take-over a turret-trigger would ask for, at the hook's time, once
    if !*tested {
        if let Some((_, turret)) = test_take().filter(|&(at, _)| now >= at) {
            *tested = true;
            take(&mut ctl, &triggers::TurretTake { trigger: 0, turret, subject: 0 }, &mut list, &player, &game.0, body, log);
        }
    }
    if ctl.session.is_none() {
        return;
    }
    CONNECTED.store(true, Ordering::Relaxed);
    // the body's camera is an uncontrolled character's: cut every frame (0x70548), so it's on its
    // full boom when the player comes back to it
    player.rig.cut = true;
    // the HUD that is a character's: none (a HUD root made meanwhile too)
    if !hidden.turret {
        hidden.turret = true;
    }
    show_hud(&mut hud, false);
}

/// A turret-trigger's take-over (`TurretTake`): FUN_0008a560(slot, turret) and 0x22acf0: the
/// turret's AI off, its wanted angles read from its hinges (FUN_00234f00: it starts where it
/// points), its weapon's state taken on (`GunState::take`: the accuracy's cap the scoped one).
/// Refused for a turret that isn't in the world (0x200ff1: the trigger's object handle null; here
/// no entity, or `gone`) and while the player runs one (the trigger's controller test; the subject
/// is then no player's anyway). One already dead is refused too, **the demo's choice**: no check for
/// it is known in 0x200f50 or FUN_0008a560; the game's dead turret is out of the world by the next
/// tick (0x22a450's row), where 0x200ff1 refuses it, while the demo keeps a dead turret's entity
/// until its break.
fn take(ctl: &mut TurretControl, r: &triggers::TurretTake, list: &mut ControlQuery, player: &Player, game: &Game, body: Option<Entity>, log: bool) {
    let now = player.sim_time;
    let Some((e, mut t, hinges, mut aim, w)) = list.iter_mut().find(|(_, t, ..)| t.name == r.turret && !gone(t)) else {
        if log {
            println!("t {now:.2}: turret-trigger h_{:08x}: no turret h_{:08x} in the world, nothing", r.trigger, r.turret);
        }
        return;
    };
    if ctl.session.is_some() || !t.alive {
        if log {
            println!("t {now:.2}: turret-trigger h_{:08x}: turret h_{:08x} {}, nothing", r.trigger, r.turret,
                     if t.alive { "is run already" } else { "is dead" });
        }
        return;
    }
    aim.ai = false;
    aim.yaw = hinges.yaw;
    aim.pitch = hinges.pitch;
    // (BF_TEST_TURRET_TEAM: the turret is on that team as it's taken, to see line 2 hidden)
    if let Some(team) = turret_hud::test_team().filter(|&team| team != t.team) {
        println!("t {now:.2}: turret h_{:08x} put on team {team} for the test (BF_TEST_TURRET_TEAM), it was {}", t.name, t.team);
        t.team = team;
    }
    let gun = GunState::take(&w, game.weapons.get(&t.kind), t.object, now);
    let hud = turret_hud::State::new(turret_hud::second_hidden(player, t.team));
    ctl.session = Some(Session { turret: e, object: t.object, name: t.name, body, kept_team: t.team, countdown: COUNTDOWN, reprogramming: false,
                                 banner: Banner::default(), zoom: 1.0, gun, hud, view: camera::Rig::default(), since: now, placed: false });
    if log {
        let recovery = game.weapons.get(&t.kind).map_or(0.0, |d| d.shots.accuracy[4]);
        println!("t {now:.2}: the player takes turret h_{:08x} over (turret-trigger h_{:08x}, subject h_{:08x}); its team {} kept; its muzzle {}, accuracy {:.2}, hinges {:.3} {:.3}",
                 t.name, r.trigger, r.subject, t.team, w.muzzle, w.accuracy_at(now, recovery), hinges.yaw.to_degrees(), hinges.pitch.to_degrees());
    }
}

/// BF_TEST_TURRET_TAKE=<s>,<turret> (see the module notes): the sim time at which the player takes the turret
/// named `<turret>` over, as a turret-trigger's OPERATE would ask (`take`: the same refusals), and the turret's
/// object name. None when the hook is not set or does not read.
fn test_take() -> Option<(f32, u32)> {
    parse_test_take(&std::env::var("BF_TEST_TURRET_TAKE").ok()?)
}

/// `test_take`'s reading of the hook's value: the time, a comma, then the turret's name as the logs print it
/// (`h_17ffb9f3`) or as bare hex (`17ffb9f3`), or `placed:<n>`, the n-th turret the map editor placed (#538,
/// play_placed_turrets.rs `name_of`: the name its log prints, the string hashed). None when either part does
/// not read.
fn parse_test_take(v: &str) -> Option<(f32, u32)> {
    let (at, name) = v.split_once(',')?;
    let name = name.trim();
    let at = at.trim().parse().ok()?;
    if name.starts_with("placed:") {
        return Some((at, bf_viewer::bf::hash::h(name)));
    }
    let name = name.strip_prefix("h_").unwrap_or(name);
    Some((at, u32::from_str_radix(name, 16).ok()?))
}

/// Whether turret `t` has been taken out of the world while its entity stays: a destroyer-trigger
/// hides the object, alive, and marks its breakable gone (`Arena::is_gone`, play_triggers.rs), as
/// `Turrets::targets` reads it. The game's object is gone then, its handle null: the controller's
/// update finds no item (0x144fc0) and a turret-trigger finds no object (0x200ff1). A broken
/// turret's entity is despawned instead (play_scenery.rs). The turret's own AI (play_turret_ai.rs) runs
/// nothing for such a turret either.
pub(super) fn gone(t: &Turret) -> bool {
    t.breakable.zip(world::arena()).is_some_and(|(b, a)| a.is_gone(b))
}

/// Every HUD root (and the help line) shown or hidden, each written only when it changes.
fn show_hud(hud: &mut Query<&mut Visibility, Or<(With<hud::HudRoot>, With<Hud>)>>, show: bool) {
    let want = if show { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in hud.iter_mut() {
        if *v != want {
            *v = want;
        }
    }
}

/// FUN_0001d0c0: the frame a direction `d` makes, as 0x22a610 builds the turret view's aim frame
/// from muzzle 0's aim: its z column -d (the camera looks along d), x = up x z, y = z x x, the up
/// hint world y, or world z for a direction within 10 degrees of straight up or down (UP_SWITCH).
fn aim_frame(d: Vec3) -> Quat {
    let d = d.normalize_or(Vec3::NEG_Z);
    let up = if d.y.abs() > UP_SWITCH { Vec3::Z } else { Vec3::Y };
    let z = -d;
    let x = up.cross(z).normalize();
    let y = z.cross(x).normalize();
    Quat::from_mat3(&Mat3::from_cols(x, y, z))
}

/// The turret's view, after the controller's update: its follow camera (`camera::follow_object`)
/// on 0x22a610's values: the pivot PIVOT_UP over the root, the frame of muzzle 0's clean aim
/// (`Turrets::aim`; the turret's own +z without a muzzle), the boom BOOM_DIR x BOOM_DISTANCE, the
/// turret's collision left out of its wall test. It's the picture while a session runs, in place
/// of the body's camera (play.rs `follow_camera`): FUN_0008b790's third case, the view whose target
/// is the slot's item. Not over a cutscene's camera, the test tools' free camera or the editor's
/// flight, which have the view over the follow camera too. Field of view: `turret_camera`'s across
/// the 4:3 picture, divided by the zoom (FUN_0006c720), as a vertical field (the demo's: play.rs
/// `FOV_Y`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn place_view(mut ctl: ResMut<TurretControl>, time: Res<Time>, turrets: Res<Turrets>, game: Res<GameData>, player: Res<Player>,
              list: Query<(&Turret, &TurretHinges, &Transform)>,
              mut cam: Query<(&mut Transform, &mut Projection), (With<MainCamera>, Without<Turret>)>,
              cutscenes: Res<script::Cutscenes>, tools: Res<testtools::Tools>, editor: Res<editor::Editor>) {
    let Some(s) = ctl.session.as_mut() else { return };
    let Ok((t, hinges, tr)) = list.get(s.turret) else { return };
    let dt = frame_dt(&time);
    let pivot = tr.translation + Vec3::Y * PIVOT_UP;
    let d = turrets.aim(t, *hinges, tr).unwrap_or(tr.rotation * Vec3::Z);
    let first = !s.placed;
    camera::follow_object(&mut s.view, pivot, aim_frame(d), BOOM_DIR * BOOM_DISTANCE, dt, Some(s.object));
    s.placed = true;
    let (at, turn) = s.view();
    set_listener(Some(at));
    let across = game.0.follow_camera_fovs.get(&TURRET_CAMERA).copied().unwrap_or(TURRET_FOV).to_radians();
    let fov = 2.0 * (ACROSS_TO_DOWN * (across * 0.5).tan() / s.zoom.max(1.0)).atan();
    let log = std::env::var("BF_TURRET_LOG").ok();
    if log.as_deref() == Some("2") || (first && log.is_some()) {
        let (distance, wall) = s.view.boom();
        let look = turn * Vec3::NEG_Z;
        println!("t {:.2}: turret h_{:08x} view{}: eye {at:.3}, look {look:.3}, pivot {pivot:.3}, boom {distance:.3} ({wall:?}), {:.2} degrees across, \
                  {:.2} down", player.sim_time, s.name, if first { " (cut)" } else { "" },
                 (2.0 * ((fov * 0.5).tan() / ACROSS_TO_DOWN).atan()).to_degrees(), fov.to_degrees());
    }
    if cutscenes.camera_shown(player.sim_time) || tools.freecam.is_some() || editor.flying() {
        return;
    }
    let Ok((mut tr, mut projection)) = cam.single_mut() else { return };
    *tr = Transform::from_translation(at).with_rotation(turn);
    if let Projection::Perspective(pp) = projection.as_mut() {
        if (pp.fov - fov).abs() > 1e-4 {
            pp.fov = fov;
        }
        if pp.near != TURRET_NEAR {
            pp.near = TURRET_NEAR;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FUN_0001d0c0's frame looks along the direction (-z ahead), level with y up for a level one,
    /// and its axes are bevy's `looking_to`'s (x = up x back, y = back x x).
    #[test]
    fn aim_frame_looks_along_the_direction() {
        let d = Vec3::new(-0.943, 0.0, 0.332).normalize();
        let q = aim_frame(d);
        assert!((q * Vec3::NEG_Z - d).length() < 1e-5);
        assert!((q * Vec3::Y - Vec3::Y).length() < 1e-5);
        let bevy = Transform::default().looking_to(d, Vec3::Y).rotation;
        assert!(q.angle_between(bevy) < 1e-4);
        // (straight down: world z is the up hint)
        let q = aim_frame(Vec3::NEG_Y);
        assert!((q * Vec3::NEG_Z - Vec3::NEG_Y).length() < 1e-5);
        assert!(q.is_finite());
    }

    /// 0x22a610's pose on e05's turret at rest (rest_pose.md §9): the boom in the aim frame puts the
    /// eye 1.0 m over the pivot and 1.72 m behind it, at (43.830, 52.760, -59.470), with
    /// `turret_camera`'s 60 degrees across 46.83 down on the 4:3 picture.
    #[test]
    fn e05_rest_view() {
        let root = Vec3::new(42.20804, 50.76033, -58.8993);
        let d = Vec3::new(-0.943223, 0.0, 0.332161);
        let eye = root + Vec3::Y * PIVOT_UP + aim_frame(d) * (BOOM_DIR * BOOM_DISTANCE);
        assert!((eye - Vec3::new(43.830, 52.760, -59.470)).length() < 0.005, "{eye}");
        let down = 2.0 * (ACROSS_TO_DOWN * (TURRET_FOV.to_radians() * 0.5).tan()).atan();
        assert!((down.to_degrees() - 46.83).abs() < 0.01, "{}", down.to_degrees());
    }

    /// A living turret nobody has done anything to, with the body's team 0 against its kept team 1 (the
    /// reprogram case): the base the tests below change.
    fn calm() -> Frame {
        Frame { body_gone: false, turret_gone: false, alive: true, reprogramming: false, countdown: COUNTDOWN, dt: 1.0 / 30.0, body_dead: false,
                y: None, a: false, can_hurt: true }
    }

    /// Nothing pressed ends nothing, and a living turret's countdown doesn't run (it stays 3.0).
    #[test]
    fn a_calm_frame_ends_nothing() {
        let v = decide(calm());
        assert_eq!(v, Verdict { countdown: COUNTDOWN, y: None, refused: false, end: None });
    }

    /// Y with System Bypass on a turret not yet the body's (0x22abc7): case 3 takes it, the session goes
    /// on, and the countdown is the frame's own (3.0 untouched: the reprogram's 2.8 is set after it, by
    /// `reprogram::start`).
    #[test]
    fn y_reprograms_and_the_session_goes_on() {
        let v = decide(Frame { y: Some(reprogram::Case::Reprogram), ..calm() });
        assert_eq!((v.y, v.end, v.refused, v.countdown), (Some(reprogram::Case::Reprogram), None, false, COUNTDOWN));
        // the next frame: the bit is set, so the countdown runs and the controls (Y, A) are dead
        let next = Frame { reprogramming: true, countdown: reprogram::REPROGRAM_TIME, y: Some(reprogram::Case::Plain), a: true, ..calm() };
        let v = decide(next);
        assert_eq!((v.y, v.end), (None, None));
        assert!((v.countdown - (reprogram::REPROGRAM_TIME - 1.0 / 30.0)).abs() < 1e-6);
    }

    /// How many frames of `f`'s `dt` the countdown takes to end the session: the call that finds it under 0
    /// counts, as the frame that releases does.
    fn frames_to_end(mut f: Frame) -> usize {
        for n in 1..1000 {
            let v = decide(f);
            if let Some(end) = v.end {
                assert_eq!(end, End::Countdown);
                return n;
            }
            f.countdown = v.countdown;
        }
        panic!("the countdown never ended");
    }

    /// A reprogram's countdown ends the session at under 0 (case 1, 0x22a89c), not at 0, and never before
    /// 2.8 s of the frames' time: 84 frames of 1/30 leave it at about 0 and the 85th (2.83 s) ends it as the
    /// 30 Hz capture shows, 42 frames of 1/15 are 2.8 s (the 15 fps capture's release, 2.80 s after the
    /// press), the float's rounding giving the frame either side. The plain disconnect's 0.5 s: 15 or 16
    /// frames of 1/30, 8 of 1/15 (take45's 0.509 s; the capture's 0.53 s).
    #[test]
    fn the_countdown_ends_at_under_zero() {
        let reprogramming = |countdown, dt| Frame { reprogramming: true, countdown, dt, ..calm() };
        assert!((84..=85).contains(&frames_to_end(reprogramming(reprogram::REPROGRAM_TIME, 1.0 / 30.0))));
        assert!((42..=43).contains(&frames_to_end(reprogramming(reprogram::REPROGRAM_TIME, 1.0 / 15.0))));
        assert!((15..=16).contains(&frames_to_end(reprogramming(reprogram::PLAIN_TIME, 1.0 / 30.0))));
        assert_eq!(frames_to_end(reprogramming(reprogram::PLAIN_TIME, 1.0 / 15.0)), 8);
    }

    /// Y and A in one frame (0x22ab7d, then 0x22ac78 in the same pass): Y's reprogram is taken first and
    /// A then lets go at once, the kept team already the body's (`reprogram::started`), the end block's
    /// `Button`. The game's order; not filmed.
    #[test]
    fn y_and_a_in_one_frame_reprogram_then_let_go() {
        let v = decide(Frame { y: Some(reprogram::Case::Reprogram), a: true, ..calm() });
        assert_eq!((v.y, v.end), (Some(reprogram::Case::Reprogram), Some(End::Button)));
        let st = reprogram::started(reprogram::Case::Reprogram, 1, 0).expect("a reprogram");
        assert_eq!(st.kept_team, 0);
        // (the plain disconnect and A: the same, with the kept team as it was)
        let v = decide(Frame { y: Some(reprogram::Case::Plain), a: true, ..calm() });
        assert_eq!((v.y, v.end), (Some(reprogram::Case::Plain), Some(End::Button)));
    }

    /// A alone ends the session (0x22ac91) and Y changes nothing of it.
    #[test]
    fn a_alone_lets_go() {
        let v = decide(Frame { a: true, ..calm() });
        assert_eq!((v.y, v.end), (None, Some(End::Button)));
    }

    /// The self-destruct (0x22ac59-0x22ac6d) ends the session with `SelfDestruct`, once, whether or
    /// not A is pressed with it: A, tested after Y, doesn't add a second end, so the damage and the
    /// payment the end block does come once. (That a turret pays once is `turrets::die`'s guard.)
    #[test]
    fn a_self_destruct_ends_the_frame_once_whatever_a_does() {
        for a in [false, true] {
            let v = decide(Frame { y: Some(reprogram::Case::SelfDestruct), a, ..calm() });
            assert_eq!((v.y, v.end, v.refused), (Some(reprogram::Case::SelfDestruct), Some(End::SelfDestruct), false), "a {a}");
        }
    }

    /// A self-destruct with nothing to hurt does nothing: the session isn't ended by a Y that destroyed
    /// nothing (a guard; the log says so). A still lets go.
    #[test]
    fn a_self_destruct_with_nothing_to_hurt_goes_on() {
        let v = decide(Frame { y: Some(reprogram::Case::SelfDestruct), can_hurt: false, ..calm() });
        assert_eq!((v.y, v.end, v.refused), (None, None, true));
        let v = decide(Frame { y: Some(reprogram::Case::SelfDestruct), can_hurt: false, a: true, ..calm() });
        assert_eq!((v.y, v.end, v.refused), (None, Some(End::Button), true));
    }

    /// A dead turret (0x22a86a: its HUD fading) runs the countdown too and its controls are dead: Y and A
    /// do nothing, and under 0 the session ends.
    #[test]
    fn a_dead_turrets_controls_are_dead() {
        let dead = Frame { alive: false, y: Some(reprogram::Case::SelfDestruct), a: true, ..calm() };
        let v = decide(dead);
        assert_eq!((v.y, v.end, v.refused), (None, None, false));
        assert!(v.countdown < COUNTDOWN);
        let v = decide(Frame { countdown: 0.01, ..dead });
        assert_eq!(v.end, Some(End::Countdown));
    }

    /// The order the game's checks come in: the body gone from the slot, then the turret gone from
    /// the world, then the countdown (case 1), the dead body (case 2), and last Y and A (case 3): each
    /// beats the ones after it in one frame.
    #[test]
    fn the_ends_come_in_the_games_order() {
        let all = Frame { body_gone: true, turret_gone: true, reprogramming: true, countdown: -1.0, body_dead: true,
                          y: Some(reprogram::Case::SelfDestruct), a: true, ..calm() };
        assert_eq!(decide(all).end, Some(End::Body));
        assert_eq!(decide(Frame { body_gone: false, ..all }).end, Some(End::Gone));
        assert_eq!(decide(Frame { body_gone: false, turret_gone: false, ..all }).end, Some(End::Countdown));
        assert_eq!(decide(Frame { body_gone: false, turret_gone: false, countdown: 5.0, ..all }).end, Some(End::Dead));
        // (the body dead on a living, unreprogrammed turret: no Y or A is read at all)
        let v = decide(Frame { reprogramming: false, body_gone: false, turret_gone: false, ..all });
        assert_eq!((v.end, v.y), (Some(End::Dead), None));
    }

    /// BF_TEST_TURRET_TAKE's value: a time, a comma and the turret's name as the logs print it or as bare
    /// hex; anything else reads as nothing.
    #[test]
    fn the_take_hook_reads_a_time_and_a_turret_name() {
        assert_eq!(parse_test_take("2.5,h_17ffb9f3"), Some((2.5, 0x17ff_b9f3)));
        assert_eq!(parse_test_take(" 3 , 1ef88965 "), Some((3.0, 0x1ef8_8965)));
        assert_eq!(parse_test_take("2.5"), None);
        assert_eq!(parse_test_take("x,h_17ffb9f3"), None);
        assert_eq!(parse_test_take("2.5,h_zz"), None);
    }

    /// `placed:<n>` is the n-th turret the map editor placed, named by the hash of that text
    /// (play_placed_turrets.rs `name_of` hashes the same string).
    #[test]
    fn the_take_hook_names_a_placed_turret() {
        assert_eq!(parse_test_take("1.5,placed:0"), Some((1.5, bf_viewer::bf::hash::h("placed:0"))));
        assert_eq!(parse_test_take(" 2 , placed:3 "), Some((2.0, bf_viewer::bf::hash::h("placed:3"))));
        assert_ne!(parse_test_take("1,placed:0"), parse_test_take("1,placed:1"));
        assert_eq!(parse_test_take("x,placed:0"), None);
    }
}
