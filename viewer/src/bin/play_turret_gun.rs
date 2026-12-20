//! Turrets 3 (#477): aiming and firing a turret the player has taken over (play_turret_control.rs).
//! From the gunner update FUN_0022a7c0, the pad's stick reading (FUN_001f3250, FUN_001f29c0,
//! FUN_001f3400, FUN_001f2cf0), the turret's update 0x22a1f0 and its weapon's fire loop
//! (FUN_0022ee30, FUN_0022f2a0, FUN_0022f0e0 through 0x22a700, FUN_0022f5e0, FUN_0022f170,
//! FUN_0022bac0). Sources: todo/233-campaign-turrets/leads2.md §2-§4 and §11, spec2.md §4-§5, #233's
//! takes 25-38 (made with calibrated sticks) and #145's take01 (fresh ones), and the code map's rows
//! cited; docs/play/turrets.md has the checks.
//!
//!  - **The sticks** (`Pad`): each read as the pad device reads it (FUN_001f3250): its word (the
//!    push x 32767) as (word + 0.5) / 32767.5, y negated (up is negative from there on); its
//!    extremes kept since the pad was opened and its dead zone sized by them (FUN_001f29c0: 0.24,
//!    x 1.2, 1.4, 1.6 or 1.8 with one to four directions not yet pushed half way), and applied
//!    radially with the rest rescaled (FUN_001f3400): a 0.25 push reads 0.013, a 0.5 one 0.342.
//!    The trigger is its byte / 255 (FUN_001f2cf0), no dead zone. The game's pad has kept its
//!    extremes since it was opened; the demo's starts calibrated (BF_TEST_STICK_FRESH for one never
//!    moved, as #145's take01 was).
//!  - **The aim** (`gunner`, FUN_0022a7c0): x = the right stick's x + the left's, y = the right's y
//!    + the left's, each held to +-1 and cubed; the wanted yaw loses x^3 x dt / zoom (FUN_0022a5c0:
//!    wrapped to +-pi, no stop) and the wanted pitch gains y^3 x the aim-invert sign x dt / zoom
//!    (FUN_0022a530: wrapped, then held to the pitch hinge's range, 19.8 degrees up and 23.33 down
//!    on the human turret). So a full push asks 1 rad (57.3 degrees) a second over the zoom, and
//!    the hinges follow at their slew caps (play_turrets.rs `slew_turrets`: 45 degrees a second on
//!    the human turret's yaw, 90 on its pitch), lagging a full push and catching up after it.
//!  - **The zoom** (the type's `enable-auto-zoom`, all four): the trigger t pulls the view's zoom
//!    toward 2 t^2 + 1, rising t^3 a second (1 a second to 3.0 at a full pull: 60 degrees across
//!    to 21.79), falling 1 a second with t at most 0.1, 0.5 with it held, never under 1.0. The aim
//!    is divided by it (18.7 degrees a second at 3.0, take31).
//!  - **The fire**: t over 0.4 sets the turret's fire request and puts the turret on the player's
//!    team (+0x1c0); the turret's update makes the request the weapon's fire flag after its weapon
//!    has run (0x22a30e), so the shot comes a frame after the pull (take28). The weapon's fire loop
//!    is the hand guns' (play_shots.rs `FireState`, in 30 Hz game frames): the cooldown set to 1 /
//!    the scoped rate, the turret being "scoped" while a player runs it (0x22a700): 12 a second,
//!    taken to whole frames a shot every 0.1 s (take28: 42 shots over the held trigger, one at the
//!    pull). The accuracy (start 80, FUN_0022d330; the scoped cap 100 while a player runs it,
//!    regained 1 a second while the gun rests, frozen while it fires: take28's 90.63) turns the
//!    shots by its spread (0.03 degrees a point under 100, the bonus 0 with no holder).
//!  - **The muzzles**: each shot leaves from the weapon's muzzle index (+0x1fc), which then moves on
//!    (FUN_0022f5e0), so the two barrels alternate. A new turret's index is 0 (FUN_0022d330,
//!    0x22d501): its first shot leaves from h_f9eed613, on the right as the view sees it. The takes'
//!    turret starts on the left, at 1. Why is an inference: #233's memory snapshots read `muz 1 cd
//!    -0.002 acc 80` on it before anyone took it, where the constructor zeroes the index and the
//!    cooldown both (0x22d501, 0x22d407), and only a shot sets a cooldown that FUN_0022ec90 can
//!    count below 0; so its own AI had most likely fired once before them (no take shows it). The
//!    demo keeps the code's 0. The muzzle effect (the weapon's h_fd88830d,
//!    laser_muz_turret_green and light_muz_laser on the human turret) plays at the muzzle the index
//!    moved to (FUN_0022f170: every shot, its rate and its effect rate being equal, FUN_0022b6d0's
//!    +0x224 bit 0x40), riding the gun, with the effect type's sound there (h_f06a5d1b, heard by
//!    its library distances from the turret's view, play_turret_control.rs `listener`).
//!  - **The shots**: a bolt each (FUN_0022bac0, play_bolts.rs `launch`): from the muzzle along the
//!    barrel turned by the spread (the turret gives a player's weapon no aim point, 0x22a2e8), at
//!    the bullet's speed for its range (100 m/s, 100 m), its roll the Damage's min to max (5 to 10,
//!    LASER) with no holder's factors (FUN_0022c940), hitting as every bolt does. **Hits are the
//!    code's, unconfirmed: no take films one.** The game's shooter is the turret itself (+0x48 the
//!    weapon object, no holder) with the player's slot (+0x6c, through the controller); the demo's
//!    shooters are characters, so the body stands in (`Launcher::turret`): its bolts never meet the
//!    body (a bolt skips its shooter), and a character it hits turns on the body
//!    (`brain::attacked`; the turret's own AI's bolts name no one: play_turret_ai.rs). Nothing else
//!    names the body as the attacker (#492): a
//!    character it kills has no killer (`Player::killer` None: no killer's line, no death noise,
//!    its award another's, pale) and an object it breaks keeps none (play_scenery.rs), as
//!    FUN_00157070 drops an attacker that isn't a character (0x15707d-0x15709f). Nor does the
//!    body's side count for the damage (#494): FUN_0004b9c0, which FUN_0022c4d0 asks for the own
//!    side's x0.7, wants two characters, so a squad mate or another friend it hits takes the
//!    whole roll (`damage::Hit::share`).
//!  - **An instant ray's shots** (#543: bullet-type 4, the S_BEAM_EFFECT; m03_b's two turrets, `rate-of-fire`
//!    10): the weapon's shot is an instant ray (FUN_0022f1d0's case 4, FUN_002317e0) from the same muzzle
//!    along the same line, over the bullet's range, instead of a bolt (`fires_rays`, `TurretRay`): what it
//!    meets is dealt in the frame of the shot (play_turret_ray.rs), with the same shooter rules as a bolt's
//!    (the body standing in, no killer, no own-side share: `Strike::turret`) and the same muzzle effect and
//!    sound. Bullet-type 1 (the name table's RAY_DO_NOT_USE) makes nothing in the game: no turret has one.
//!
//! The shots, the zoom and the aim run only while the turret lives and isn't being reprogrammed
//! (FUN_0022a7c0's case 3), and not under a menu or a stopped clock (the session stands then:
//! play_turret_control.rs).
//!
//! The weapon's own fire sound (#566, `fire_voice`, play_weapon_voice.rs): 0x22de10's second half, once a round,
//! one entry of the type's h_e33f08b8 at random, the weapon's one voice cut by the next shot. m03_b's, m09's
//! and m14's turrets have lists; e05's h_01f4cb8d is in no sound library, so its turrets play nothing
//! of it. (FUN_002326e0, which the code map had read as this, is the pad's rumble.)
//!
//! Not here: the view kick of a shot (FUN_0006bdd0 with
//! `recoil-per-shot` x 0.16: 0 on every turret),
//! the enemies woken while the turret isn't on the player's team (FUN_002299b0), and the
//! AI's reactions to the shots that pass them (play.rs reads the characters' shots: these aren't any).
//! The turret's own AI (#480, play_turret_ai.rs) runs this weapon's loop too (`fire_frames`, with the
//! AI's mode: unscoped, no shooter), the player's session only when it holds the turret. The turret's HUD (#478, play_turret_hud.rs) takes
//! the aim's x^3 and y^3 as the sticks its rings follow, written here as 0x22acbd writes them, and
//! the demo's mouse as a stick push of the same turn rate (`hud_target`), averaged over the last 50 ms
//! of frames so a screen faster than the mouse's reports doesn't stall the rings (`MouseRate`).
//!
//! Test hooks (times are the controlled character's sim time, s): BF_TEST_RSTICK=<s>,<x>,<y>[,<hold
//! s>][;...] pushes the right stick to (x, y) (right and up positive, -1..1, as the rig's `rstick`)
//! from each time for its hold (1 s without one), BF_TEST_LSTICK the left; BF_TEST_RT=<s>,<pull>[,<hold
//! s>][;...] pulls the right trigger (0..1); BF_TEST_MOUSE=<s>,<dx>,<dy>[,<hold s>][;...] moves the
//! mouse dx, dy pixels (right and down positive) every frame from each time for its hold (1 s without
//! one), as a captured mouse's motion, for the aim and the HUD's rings; an entry that doesn't read is
//! skipped with a warning; BF_TEST_MOUSE_EVERY=<n> delivers that move once in n frames, n times over (a
//! mouse that reports less often than the frames come: a 125 Hz one under a 200 Hz screen);
//! BF_TEST_MOUSE_WINDOW=<s> the seconds the rings' mouse rate is averaged over, 0 for each frame's own
//! pixels as before the window (50 ms, `MOUSE_WINDOW`, without it); BF_TEST_STICK_FRESH=1 starts the
//! sticks never moved (the dead zone 0.432 until pushed), =0 as without it. BF_TURRET_LOG=1 logs the
//! team change and each shot (its muzzle, the cooldown, the accuracy); =2 the gunner every frame (the
//! controls as read, the wanted angles, the zoom). In play: the mouse turns the wanted angles as it
//! turns the aim (0.004 rad a pixel over the zoom), WASD is the left stick at a full push, the left
//! button the trigger at a full pull, and a game pad's sticks and right trigger are read raw, as Bevy
//! keeps them (no dead zone of Bevy's under the game's; a value moves once the pad's has moved 0.01,
//! Bevy's change threshold).

use bf_viewer::level_scene::ModelPart;

use super::bolts::{self, BoltState, Launcher};
use super::shots::{self, FireState};
use super::turret_control::TurretControl;
use super::turret_ray;
use super::turrets::{self, Turret, TurretAim, TurretHinges, TurretUpdate, TurretWeapon, Turrets};
use super::*;

/// FUN_001f3250's scale of a stick's word to the device's float: (word + 0.5) / 32767.5.
const STICK_WORD: f32 = 32767.5;
/// A stick's word at a full push (an i16's 32767): the push x this, as the rig's virtual pad sends
/// `rstick` values.
const STICK_MAX: f32 = 32767.0;
/// A stick's base dead zone (0x4071b8, FUN_001f3250's argument to FUN_001f29c0).
const DEAD_ZONE: f32 = 0.24;
/// FUN_001f29c0: the dead zone's factor grows by this for each direction the stick hasn't reached
/// REACHED in yet (1.2 with one, up to 1.8 with all four).
const DEAD_ZONE_GROWTH: f32 = 0.2;
/// FUN_001f29c0: how far along a direction counts as reached (its extremes against 0.5).
const REACHED: f32 = 0.5;
/// FUN_001f2cf0: an analogue button's or a trigger's byte times this (1/255) is its value.
const TRIGGER_BYTE: f32 = 0.003_921_569;
/// FUN_0022a7c0: a trigger past this (0x3a51fc, 0.4) fires. #233's take32: 92 of 255 didn't, 102 did.
const FIRE_PAST: f32 = 0.4;
/// FUN_0022a7c0: with the trigger at most this (0x3a4ff0) a zoom over its target falls by dt, else
/// by ZOOM_FALL_HELD x dt.
const ZOOM_LET_GO: f32 = 0.1;
/// FUN_0022a7c0: the share of dt a zoom over its target falls by with the trigger past ZOOM_LET_GO.
const ZOOM_FALL_HELD: f32 = 0.5;
/// The kind an effect object's sound is asked for with (FUN_00179250's third argument: FUN_0021abe0
/// pushes 5 at 0x21ad26); for BF_SOUND_LOG. The same number as play.rs's KIND_SPLASH, on purpose:
/// FUN_00221af0 pushes 5 for a splash too. A spawn-trigger's effect copy's sounds are asked for with
/// it as well (play_effects.rs `start_effects`, #782).
pub(super) const KIND_EFFECT: u8 = 5;
/// The clip a turret's fire loop sees: its weapon's `ammo-count` is -1, a clip FUN_0022fe00 never
/// takes a round from (play_shots.rs `Trigger::clip` counts down from this).
const ENDLESS_CLIP: i64 = i64::MAX / 2;

/// One stick's extremes since the pad was opened (FUN_001f29c0's tracker: the device's +0xc4 for the
/// left stick, +0xd4 for the right): the largest and smallest x and y of its device floats (y up
/// negative).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tracker {
    max_x: f32,
    min_x: f32,
    max_y: f32,
    min_y: f32,
}

impl Tracker {
    /// A stick never moved: its extremes 0 (the opened pad's; not read live, todo/233 shotlist2 A3),
    /// the dead zone 0.432.
    const FRESH: Tracker = Tracker { max_x: 0.0, min_x: 0.0, max_y: 0.0, min_y: 0.0 };
    /// A stick pushed to its four ends, the dead zone 0.24: #233's takes 25-38 were made so (their
    /// notes: "calibrated sticks").
    const CALIBRATED: Tracker = Tracker { max_x: 1.0, min_x: -1.0, max_y: 1.0, min_y: -1.0 };

    /// The stick at the device's floats `v`, read: its extremes kept, its dead zone sized by the
    /// directions not yet reached (FUN_001f29c0), and applied (FUN_001f3400, `dead_zone`).
    fn read(&mut self, v: Vec2) -> Vec2 {
        self.max_x = self.max_x.max(v.x);
        self.min_x = self.min_x.min(v.x);
        self.max_y = self.max_y.max(v.y);
        self.min_y = self.min_y.min(v.y);
        let short = [self.max_x < REACHED, self.min_x > -REACHED, self.max_y < REACHED, self.min_y > -REACHED];
        let d = DEAD_ZONE * (1.0 + DEAD_ZONE_GROWTH * short.iter().filter(|&&s| s).count() as f32);
        dead_zone(v, d)
    }
}

/// A stick pushed to `v` (right and up positive, -1..1) as the pad device's floats (FUN_001f3250):
/// its words (`STICK_MAX` x the push, an i16) as (word + 0.5) / 32767.5, y negated.
fn device(v: Vec2) -> Vec2 {
    let word = |a: f32| (a.clamp(-1.0, 1.0) * STICK_MAX).round();
    Vec2::new((word(v.x) + 0.5) / STICK_WORD, -(word(v.y) + 0.5) / STICK_WORD)
}

/// FUN_001f3400: a radial dead zone `d` with the rest rescaled: a stick at most `d` from the middle
/// reads (0, 0), else its length L becomes (L - d) / (1 - d), its direction kept.
fn dead_zone(v: Vec2, d: f32) -> Vec2 {
    let l2 = v.length_squared();
    if l2 <= d * d {
        return Vec2::ZERO;
    }
    let l = l2.sqrt();
    v * ((l - d) / (1.0 - d) / l)
}

/// A trigger pulled `t` (0..1) as VB_FIRE reads it: its byte (t x 255) x TRIGGER_BYTE (FUN_001f2cf0).
fn trigger_value(t: f32) -> f32 {
    (t.clamp(0.0, 1.0) * 255.0).round() * TRIGGER_BYTE
}

/// One push of a test hook (BF_TEST_LSTICK, BF_TEST_RSTICK, BF_TEST_RT, BF_TEST_MOUSE): from `at` (the
/// controlled character's sim time, s) for `hold` s, the stick at `v` (the trigger's pull in x; the
/// mouse's move in pixels a frame).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Push {
    at: f32,
    hold: f32,
    v: Vec2,
}

/// The pushes of hook `var`: `<s>,<x>[,<y>][,<hold s>]` entries split by `;`, `values` numbers to a
/// push (2 for a stick, 1 for the trigger), the hold 1 s without one. An entry that doesn't read
/// (a word, too few numbers or too many) is skipped with a warning; an empty one (a `;` at the
/// end) quietly.
fn pushes(var: &str, values: usize) -> Vec<Push> {
    let Ok(v) = std::env::var(var) else { return vec![] };
    v.split(';').filter(|e| !e.trim().is_empty()).filter_map(|e| {
        let push = (|| {
            let n: Vec<f32> = e.split(',').map(|x| x.trim().parse::<f32>().ok()).collect::<Option<Vec<f32>>>()?;
            if n.len() < 1 + values || n.len() > 2 + values {
                return None;
            }
            let y = if values > 1 { n[2] } else { 0.0 };
            Some(Push { at: n[0], hold: n.get(1 + values).copied().unwrap_or(1.0), v: Vec2::new(n[1], y) })
        })();
        if push.is_none() {
            warn!("{var}: {e:?} isn't <s>,{}[,<hold s>]; skipped", if values > 1 { "<x>,<y>" } else { "<pull>" });
        }
        push
    }).collect()
}

/// How far apart two sim times may be and still be the same frame's: the sim clock adds 1/15 s a
/// frame in f32, so 44.4 + 1.2 s can come out as 45.59998 (a 1.2 s hold then ran 19 frames, not 18).
const HOOK_SLACK: f32 = 1e-3;

/// What the pushes of `list` hold at sim time `now` (their sum).
fn held(list: &[Push], now: f32) -> Vec2 {
    list.iter().filter(|p| now >= p.at - HOOK_SLACK && now - p.at < p.hold - HOOK_SLACK).map(|p| p.v).sum()
}

/// The player's pad as the turret reads it: the two sticks' trackers (FUN_001f29c0), kept for the
/// run as the game keeps them from the pad's opening, and the test hooks' pushes.
#[derive(Resource)]
pub(super) struct Pad {
    left: Tracker,
    right: Tracker,
    /// BF_TEST_LSTICK's, BF_TEST_RSTICK's, BF_TEST_RT's and BF_TEST_MOUSE's pushes
    hooks: [Vec<Push>; 4],
    /// BF_TEST_MOUSE_EVERY: the hook's move comes once in this many frames, that many times over
    /// (1, every frame, without it)
    mouse_every: u32,
    /// the frames the gunner has read the controls for, which BF_TEST_MOUSE_EVERY counts
    ticks: u32,
}

impl Default for Pad {
    /// Calibrated sticks (`Tracker::CALIBRATED`), or fresh ones with BF_TEST_STICK_FRESH set to
    /// anything but 0; the hooks read once.
    fn default() -> Self {
        let fresh = std::env::var("BF_TEST_STICK_FRESH").is_ok_and(|v| v.trim() != "0");
        let t = if fresh { Tracker::FRESH } else { Tracker::CALIBRATED };
        let every = std::env::var("BF_TEST_MOUSE_EVERY").ok().and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(1).max(1);
        Pad { left: t, right: t, hooks: [pushes("BF_TEST_LSTICK", 2), pushes("BF_TEST_RSTICK", 2), pushes("BF_TEST_RT", 1), pushes("BF_TEST_MOUSE", 2)],
              mouse_every: every, ticks: 0 }
    }
}

impl Pad {
    /// What the right stick and the mouse turn a view that only looks round by (a driven hummer's look-around: play_vehicle_camera.rs
    /// `place_view`, #556), from the controls `gunner` reads: the right stick as the pad reads it (its tracker's dead zone, FUN_001f29c0 and
    /// FUN_001f3400; the device's floats, so down is positive) and the mouse's move in pixels (a captured mouse's, or
    /// BF_TEST_MOUSE's). BF_TEST_RSTICK, BF_TEST_MOUSE and a pad's right stick give them; the left stick and WASD are not read here.
    pub(super) fn look(&mut self, now: f32, keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>, motion: &AccumulatedMouseMotion,
                       captured: bool, pads: &Query<&Gamepad>) -> (Vec2, Vec2) {
        let c = controls(self, now, keys, mouse, motion, captured, captured, pads);
        self.ticks = self.ticks.wrapping_add(1);
        (self.right.read(device(c.right)), c.mouse)
    }

    /// What a driven hummer's pedals and steering read from the pad (play_driving.rs, #555): the left stick as the pad reads it
    /// (its tracker's dead zone, FUN_001f29c0 and FUN_001f3400; the device's floats, so its x is right positive) and the right and
    /// left triggers' pulls (0..1). BF_TEST_LSTICK and BF_TEST_RT give the stick and the right trigger, a pad all three; the
    /// keys are play_driving.rs's own (WASD), not read here.
    pub(super) fn drive(&mut self, now: f32, pads: &Query<&Gamepad>) -> (Vec2, f32, f32) {
        let mut left = held(&self.hooks[0], now);
        let mut right_trigger = held(&self.hooks[2], now).x;
        let mut left_trigger = 0.0f32;
        // (a pad's raw values, as `controls` reads them)
        if let Some(g) = pads.iter().next() {
            let raw = |a: GamepadAxis| g.get_unclamped(a).unwrap_or(0.0);
            left += Vec2::new(raw(GamepadAxis::LeftStickX), raw(GamepadAxis::LeftStickY));
            right_trigger = right_trigger.max(g.get_unclamped(GamepadButton::RightTrigger2).unwrap_or(0.0));
            left_trigger = left_trigger.max(g.get_unclamped(GamepadButton::LeftTrigger2).unwrap_or(0.0));
        }
        (self.left.read(device(left.clamp(Vec2::NEG_ONE, Vec2::ONE))), right_trigger.clamp(0.0, 1.0), left_trigger.clamp(0.0, 1.0))
    }
}

/// What the player's controls push this frame, before the pad reads them: the sticks (right and up
/// positive, -1..1), the trigger (0..1), and the mouse's move (px, the demo's own control).
#[derive(Clone, Copy, Debug, Default)]
struct Controls {
    left: Vec2,
    right: Vec2,
    trigger: f32,
    mouse: Vec2,
}

/// The weapon object's state through a session (the turret's weapon: play_shots.rs's fire loop on
/// it), made at the take-over from what the turret kept (`TurretWeapon`) and given back at the end.
pub(super) struct GunState {
    /// the fire loop's state: its accuracy (+0x1dc) and its random numbers
    fire: FireState,
    /// the cooldown (+0x218)
    cooldown: f32,
    /// the muzzle effect's timer (+0x21c): FUN_0022ec90 counts it down, FUN_0022f170 adds 1 / the
    /// rate for each effect it starts (it gates nothing with the rates equal, as on all four types)
    effect_timer: f32,
    /// the weapon's fire flag (+0x224 bit 2): the turret's request, set after its weapon has run
    /// (0x22a30e), for the next frame's fire loop
    flag: bool,
    /// the turret's fire request (+0x37c bit 2) this frame
    request: bool,
    /// the muzzle the next shot leaves from (+0x1fc)
    muzzle: usize,
    /// game time not yet run in 30 Hz frames (shots::TICK)
    clock: f32,
    /// the effects' seeds (the demo's)
    seed: u32,
    /// the shots fired this session (the log)
    shots: u32,
    /// the mouse's recent frames, for the HUD's rings (`MouseRate`: the demo's, no part of the weapon)
    mouse: MouseRate,
}

impl GunState {
    /// A weapon state from what the turret kept (`TurretWeapon`) at sim time `now`: the turret's
    /// muzzle index, its cooldown and its accuracy as it stands (`TurretWeapon::accuracy_at`). The
    /// player's session takes it at the take-over (the scoped cap, 100, lets the accuracy rise: 0x22acf0),
    /// the turret's own AI at its start and when a session gives the turret back (play_turret_ai.rs:
    /// the cap it holds the accuracy to is the record's, `TurretWeapon::cap`).
    pub fn take(w: &TurretWeapon, def: Option<&WeaponDef>, object: usize, now: f32) -> GunState {
        let mut fire = FireState::default();
        if let Some(d) = def {
            fire.set_accuracy(0, w.accuracy_at(now, d.shots.accuracy[4]));
        }
        GunState { fire, cooldown: w.cooldown, effect_timer: 0.0, flag: false, request: false, muzzle: w.muzzle, clock: 0.0,
                   seed: (object as u32).wrapping_mul(0x9E37_79B9) | 1, shots: 0, mouse: MouseRate::with_window(test_window()) }
    }

    /// The weapon state given back to the turret at the end, at sim time `now` (0x22acf0): its muzzle
    /// index and cooldown, and its accuracy held to the record's min..max with the cap back at the
    /// max (90).
    pub fn leave(&self, w: &mut TurretWeapon, def: Option<&WeaponDef>, now: f32) {
        w.muzzle = self.muzzle;
        w.cooldown = self.cooldown;
        if let Some(d) = def {
            let [min, max, ..] = d.shots.accuracy;
            let a = self.fire.accuracy(0).unwrap_or(w.accuracy);
            w.accuracy = a.max(min).min(max);
            w.cap = max;
        }
        w.at = now;
    }

    /// The weapon's state written into the turret's record after a frame of its own AI's loop
    /// (play_turret_ai.rs): the muzzle index, the cooldown and the accuracy, as of sim time `now`.
    /// The cap and the min are the record's own (`TurretWeapon::cap`); a take-over reads the record.
    pub fn keep(&self, w: &mut TurretWeapon, now: f32) {
        w.muzzle = self.muzzle;
        w.cooldown = self.cooldown;
        if let Some(a) = self.fire.accuracy(0) {
            w.accuracy = a;
        }
        w.at = now;
    }

    /// The turret's fire request for this frame and the weapon's fire flag with it (+0x37c bit 2 and
    /// +0x224 bit 2): what the turret's update ends on (0x22a30e-0x22a338), so the weapon's next frame
    /// fires if its cooldown is out. The player's session sets only the request, and the loop makes
    /// the flag of it at each frame's end; the turret's own AI sets both (its decision is made after
    /// its weapon has run, so the flag waiting for the next frame is what the game's update leaves).
    pub fn set_fire(&mut self, on: bool) {
        self.request = on;
        self.flag = on;
    }

    /// The weapon's cooldown (+0x218, s; below 0 once it has run out), for the log.
    pub fn cooldown(&self) -> f32 {
        self.cooldown
    }

    /// The muzzle the next shot leaves from (+0x1fc), for the log.
    pub fn muzzle(&self) -> usize {
        self.muzzle
    }

    /// The accuracy (+0x1dc), for the log.
    pub fn accuracy(&self) -> f32 {
        self.fire.accuracy(0).unwrap_or(0.0)
    }

    /// The accuracy held to at most `cap` (+0x1e0): FUN_00222b30 and FUN_00222c10 hold it to the
    /// weapon object's own cap after each change, which for a turret nobody runs is its
    /// constructor's 80 (`TurretWeapon::cap`), where `FireState` holds it to the data's max. The
    /// regain only ever raises it (a shot's recoil lowers it: 0 on the four turret types), so holding
    /// it here after each frame is the same as holding it inside the loop.
    pub fn hold_accuracy(&mut self, cap: f32) {
        if self.fire.accuracy(0).is_some_and(|a| a > cap) {
            self.fire.set_accuracy(0, cap);
        }
    }
}

/// The gunner, in the turrets' schedule after the take-over (play_turret_control.rs `control`) and
/// before the slew (play_turrets.rs).
pub fn plugin(app: &mut App) {
    app.init_resource::<Pad>()
        .add_systems(TurretUpdate, gunner.after(super::turret_control::control).before(turrets::slew_turrets).run_if(in_state(AppState::Playing)));
}

/// The player's controls this frame (see `Controls`): the hooks', the keys' (WASD the left stick at a
/// full push), a game pad's sticks and right trigger, and the mouse's move and left button while
/// it's captured (`was` too the frame before: the click that captures it doesn't fire, as in play);
/// BF_TEST_MOUSE's move is the mouse's whether it's captured or not.
fn controls(pad: &Pad, now: f32, keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>, motion: &AccumulatedMouseMotion,
            captured: bool, was: bool, pads: &Query<&Gamepad>) -> Controls {
    if super::score_board::is_open() {
        return Controls::default();
    }
    let mut left = held(&pad.hooks[0], now);
    let mut right = held(&pad.hooks[1], now);
    let mut trigger = held(&pad.hooks[2], now).x;
    for (key, d) in [(KeyCode::KeyD, Vec2::X), (KeyCode::KeyA, Vec2::NEG_X), (KeyCode::KeyW, Vec2::Y), (KeyCode::KeyS, Vec2::NEG_Y)] {
        if keys.pressed(key) {
            left += d;
        }
    }
    // (a pad's values as Bevy keeps them, the raw ones, unclamped: bevy_input 0.16.1 stores each
    // axis's and button's raw value, gamepad.rs:1618 and :1640, and its 0.05 dead zone and rescale
    // shape only the change events it sends, so they don't stack under the game's 0.24. What it
    // still does is its 0.01 change threshold, gamepad.rs:1279: a stored value moves when the
    // pad's has moved that far from it)
    if let Some(g) = pads.iter().next() {
        let raw = |a: GamepadAxis| g.get_unclamped(a).unwrap_or(0.0);
        left += Vec2::new(raw(GamepadAxis::LeftStickX), raw(GamepadAxis::LeftStickY));
        right += Vec2::new(raw(GamepadAxis::RightStickX), raw(GamepadAxis::RightStickY));
        trigger = trigger.max(g.get_unclamped(GamepadButton::RightTrigger2).unwrap_or(0.0));
    }
    if captured && was && mouse.pressed(MouseButton::Left) {
        trigger = 1.0;
    }
    // (BF_TEST_MOUSE_EVERY: the hook's move in one frame of n, n times over, the others none)
    let hook = held(&pad.hooks[3], now);
    let hook = match pad.mouse_every {
        0 | 1 => hook,
        n if pad.ticks % n == 0 => hook * n as f32,
        _ => Vec2::ZERO,
    };
    let mouse = hook + if captured { motion.delta } else { Vec2::ZERO };
    Controls { left: left.clamp(Vec2::NEG_ONE, Vec2::ONE), right: right.clamp(Vec2::NEG_ONE, Vec2::ONE), trigger: trigger.clamp(0.0, 1.0), mouse }
}

/// How long a run of frames the mouse's turn rate is averaged over for the HUD's rings, in seconds.
/// **The demo's own choice**, the game having no mouse. A frame has the mouse's pixels since the one
/// before it, and on a screen faster than the mouse reports many frames have none: a mouse reports
/// 125 times a second (8 ms apart; a better one 500 or 1000) and a 200 Hz screen draws every 5 ms. The
/// rings chase their target at a fixed 2.0 a second each way (FUN_000cade0), so each frame with no
/// move would take the push back to rest and undo the frame that moved: the rings followed at about
/// three quarters of the mouse's speed at 144 Hz and hardly moved at 240 (`BF_TEST_MOUSE_EVERY`
/// makes the case; the figures are in docs/play/turrets.md). 50 ms spans several reports of a 125 Hz
/// mouse and at least 3 frames at 60 Hz, and is short against the 0.5 s the rings take to run to a
/// full push. A frame of 50 ms or more (the captures' 66.7 ms) is its own window, so the push there is
/// the frame's, as it was.
const MOUSE_WINDOW: f32 = 0.05;

/// BF_TEST_MOUSE_WINDOW=<s>: the window `MouseRate` averages over in seconds in place of
/// `MOUSE_WINDOW`; 0 is each frame's own pixels, as the rings took them before the window, so one
/// build shows what the window fixes (docs/play/turrets.md). The demo's own hook.
fn test_window() -> f32 {
    std::env::var("BF_TEST_MOUSE_WINDOW").ok().and_then(|v| v.trim().parse::<f32>().ok()).filter(|w| *w >= 0.0).unwrap_or(MOUSE_WINDOW)
}

/// The mouse's turn rate as the HUD's rings see it: the last frames' mouse pixels and times, the
/// newest frames whose times reach the window (`MOUSE_WINDOW`; the newest alone when it is longer than
/// that by itself). One is kept for a session (`GunState`), so it starts empty at each take-over.
pub(super) struct MouseRate {
    /// (the mouse's move in pixels, the frame's time in seconds), the oldest first
    frames: std::collections::VecDeque<(Vec2, f32)>,
    /// the window in seconds: `MOUSE_WINDOW`, or BF_TEST_MOUSE_WINDOW's (`test_window`)
    window: f32,
}

impl Default for MouseRate {
    /// Empty, over the `MOUSE_WINDOW`.
    fn default() -> Self {
        MouseRate::with_window(MOUSE_WINDOW)
    }
}

impl MouseRate {
    /// Empty, over `window` seconds.
    pub(super) fn with_window(window: f32) -> MouseRate {
        MouseRate { frames: std::collections::VecDeque::new(), window }
    }

    /// Takes in this frame's `pixels` over its `dt` s and gives the average pixels a second over the
    /// window: the sum of the moves over the sum of the times, so the same turn rate however the
    /// frames and the mouse's reports fall against each other. Exactly ZERO when no frame in the
    /// window moved, which `hud_target` takes as the mouse being still.
    pub(super) fn add(&mut self, pixels: Vec2, dt: f32) -> Vec2 {
        self.frames.push_back((pixels, dt));
        // (the oldest frames go while the ones after them still reach the window)
        while self.frames.len() > 1 && self.frames.iter().skip(1).map(|f| f.1).sum::<f32>() >= self.window {
            self.frames.pop_front();
        }
        let moved: Vec2 = self.frames.iter().map(|f| f.0).sum();
        if moved == Vec2::ZERO {
            return Vec2::ZERO;
        }
        moved / self.frames.iter().map(|f| f.1).sum::<f32>()
    }
}

/// The sticks the turret HUD's rings follow (play_turret_hud.rs): the game writes the aim's cubed
/// values at 0x22acbd, `x` and `y` (the pad's, in -1..1) with `y` times the aim-invert `sign`.
/// **The mouse is the demo's own input**, which the game's HUD has no value for: it turns the wanted
/// angles by its pixels x `turn` (radians a pixel, `Settings::mouse_turn`) over the zoom where a
/// stick turns them by its cubed value x dt over the zoom, so a mouse turning at `rate` pixels a
/// second (`MouseRate`) is a stick push of `rate` x `turn` in those cubed units, the same turn rate.
/// It is added to the pad's and the sum held to a full push; with the mouse still (`rate` ZERO) the
/// target is the pad's, as the game's, to the bit.
pub(super) fn hud_target(x: f32, y: f32, sign: f32, rate: Vec2, turn: f32) -> Vec2 {
    if rate == Vec2::ZERO {
        return Vec2::new(x, y * sign);
    }
    let push = rate * turn;
    Vec2::new((x + push.x).clamp(-1.0, 1.0), (y + push.y).clamp(-1.0, 1.0) * sign)
}

/// The gunner update (FUN_0022a7c0's case 3) and the turret's weapon (0x22a1f0's FUN_0022ee30 and
/// its fire flag), for the turret the player runs: the controls read, the wanted angles moved, the
/// zoom, the fire request and the team, then the weapon's 30 Hz frames (the loop over
/// `shots::TICK` at the end: the effect timer, play_shots.rs's fire loop, a bolt from the muzzle
/// for each shot and the effect at the next). The slew that follows the wanted angles is
/// play_turrets.rs's, after this.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn gunner(mut commands: Commands, mut ctl: ResMut<TurretControl>, mut pad: ResMut<Pad>, time: Res<Time>,
          (keys, mouse, motion, windows, pads): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>, Res<AccumulatedMouseMotion>,
                                                 Query<&Window, With<PrimaryWindow>>, Query<&Gamepad>),
          settings: Res<Settings>, turrets: Res<Turrets>, mut game: ResMut<GameData>,
          mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>, (mut images, mut materials): (ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
          (mut chance, mut bolt_state, mut voices): (ResMut<GameRandom>, ResMut<BoltState>, ResMut<weapon_voice::WeaponVoices>), mut player: ResMut<Player>,
          mut list: Query<(&mut Turret, &TurretHinges, &Transform, &mut TurretAim, &Children)>, parts: Query<&ModelPart>,
          mut was_captured: Local<bool>) {
    let captured = windows.single().is_ok_and(|w| w.cursor_options.grab_mode != CursorGrabMode::None);
    let was = std::mem::replace(&mut *was_captured, captured);
    let Some(s) = ctl.session.as_mut() else { return };
    // (under a menu or a stopped clock the session stands: no control is read, nothing runs)
    let dt = frame_dt(&time);
    if paused() || dt <= 0.0 {
        return;
    }
    let Ok((mut t, hinges, tr, mut aim, children)) = list.get_mut(s.turret) else { return };
    // (case 3 only for a living turret not being reprogrammed: 0x22a8c4. The turret's HUD takes the
    // sticks as 0 then: the targets start 0 at 0x22a8ac and only the control case sets them)
    if !t.alive || s.reprogramming {
        s.hud.target = Vec2::ZERO;
        return;
    }
    let (Some(ty), Some(def)) = (game.0.turret_types.get(&t.kind).cloned(), game.0.weapons.get(&t.kind).cloned()) else { return };
    let now = player.sim_time;
    let log = std::env::var("BF_TURRET_LOG").ok();
    let c = controls(&pad, now, &keys, &mouse, &motion, captured, was, &pads);
    pad.ticks = pad.ticks.wrapping_add(1);
    // the pad's virtual buttons: VB_STRAFE_AXIS 2 and VB_MOVE_AXIS 1 the left stick, VB_TURN_AXIS 3
    // and VB_LOOK_AXIS 4 the right (up negative), VB_FIRE 5 the trigger
    let left = pad.left.read(device(c.left));
    let right = pad.right.read(device(c.right));
    let pull = trigger_value(c.trigger);
    // the aim, over the view's zoom as it was drawn (FUN_0006c6f0)
    let zoom = s.zoom.max(1.0);
    let x = (right.x + left.x).clamp(-1.0, 1.0).powi(3);
    let y = (right.y + left.y).clamp(-1.0, 1.0).powi(3);
    let sign = pause_menu::AimInvert(settings.profile.aim_invert).sign();
    // the turret HUD's rings follow these (0x22acbd: x^3 and y^3 x the aim-invert sign, the values the
    // wanted angles turn by, play_turret_hud.rs) and, the demo's own, the mouse's turn as a stick push
    // of the same turn rate, averaged over the last 50 ms of frames (the game has no mouse; with the
    // mouse still this is the game's target)
    let rate = s.gun.mouse.add(c.mouse, dt);
    s.hud.target = hud_target(x, y, sign, rate, settings.mouse_turn());
    let (lo, hi) = turrets.pitch_range(&t).unwrap_or((-std::f32::consts::PI, std::f32::consts::PI));
    let pitch_to = |p: f32| turrets::wrap(p).max(lo).min(hi);
    aim.yaw = turrets::wrap(aim.yaw - x * dt / zoom);
    aim.pitch = pitch_to(aim.pitch + y * sign * dt / zoom);
    // (the mouse, the demo's: its x turns the wanted yaw as play's aim turns, its y the wanted pitch,
    // down looking down, INVERTED the other way; the radians a pixel are play's, 0.004 times the
    // Mouse Sensitivity setting, `Settings::mouse_turn`, #510)
    if c.mouse != Vec2::ZERO {
        let turn = settings.mouse_turn();
        aim.yaw = turrets::wrap(aim.yaw - c.mouse.x * turn / zoom);
        aim.pitch = pitch_to(aim.pitch + c.mouse.y * turn * sign / zoom);
    }
    // the auto zoom: toward 2 t^2 + 1, up at t^3 a second (held at the target), down at 1 a second
    // let go or 0.5 held, never under 1.0
    if ty.auto_zoom {
        let target = 2.0 * pull * pull + 1.0;
        if s.zoom < target {
            s.zoom = (s.zoom + pull * pull * pull * dt).min(target);
        } else if s.zoom > target {
            s.zoom = (s.zoom - if pull <= ZOOM_LET_GO { dt } else { ZOOM_FALL_HELD * dt }).max(1.0);
        }
    }
    // the fire request, and the turret on the player's team (+0x1c0; its pairs rebuilt)
    s.gun.request = pull > FIRE_PAST;
    if s.gun.request && t.team != player.team as i64 {
        if log.is_some() {
            println!("t {now:.2}: turret h_{:08x} goes to the player's team {} (it was {})", t.name, player.team, t.team);
        }
        t.team = player.team as i64;
    }
    if log.as_deref() == Some("2") {
        println!("t {now:.2}: turret h_{:08x} gunner: sticks {:.3} {:.3} read {:.3} {:.3}, trigger {pull:.3}{}, wanted yaw {:.3} pitch {:.3} (hinges {:.3} {:.3}), zoom {:.3}",
                 t.name, c.left, c.right, left, right, if s.gun.request { " (fire)" } else { "" }, aim.yaw.to_degrees(), aim.pitch.to_degrees(),
                 hinges.yaw.to_degrees(), hinges.pitch.to_degrees(), s.zoom);
    }
    // the weapon, a 30 Hz game frame at a time (the turret's update after the gunner's: its muzzles
    // where the hinges are before this frame's slew)
    let root = s.turret;
    let part = |name: Option<u32>| name.and_then(|n| children.iter().find(|&e| parts.get(e).is_ok_and(|p| p.0 == n))).unwrap_or(root);
    // (the bolts' shooter is the operator's body, standing in for the turret, #492)
    let mode = Mode { scoped: true, owner: Some(player.who()), human: true };
    fire_frames(&mut s.gun, &def, mode, None, dt, now, (&*t, *hinges, tr), &turrets, &part,
                (&mut commands, &mut game.0, ale.as_deref_mut(), &mut images, &mut materials, &mut chance, &mut bolt_state), &mut player, &mut voices, log.is_some());
}

/// Whether a turret weapon `def` makes its shots as bolts: bullet-type 0 or 3 (FUN_0022f1d0's cases 0 and
/// 3, which call FUN_0022bac0: play_bolts.rs). e05's, m08_b's, e16's, m09's and m14's turrets are type 0.
pub(super) fn makes_bolts(def: &WeaponDef) -> bool {
    matches!(def.shots.bullet_type, 0 | 3)
}

/// Whether it makes them as instant rays: bullet-type 4, the S_BEAM_EFFECT (FUN_0022f1d0's case 4, which
/// calls FUN_002317e0: play_turret_ray.rs). m03_b's two turrets' weapon (`rate-of-fire` 10) is the only
/// turret weapon in the data that is. **Type 1, the name table's RAY_DO_NOT_USE, is no ray**: the dispatch
/// has no case for it (it returns "no shot made" and the fire loop sets only the cooldown), so a turret
/// weapon of type 1 would fire nothing, no flash and no sound either (no turret has one).
pub(super) fn fires_rays(def: &WeaponDef) -> bool {
    def.shots.bullet_type == 4
}

/// Whether the demo makes the shots of a turret weapon `def`, as bolts or as instant rays
/// (`makes_bolts`, `fires_rays`). The turret's own AI runs its weapon step only for such a weapon
/// (play_turret_ai.rs). A weapon of another bullet type (1, 2 and 5: no turret's has one) isn't made
/// by the demo's turret code (the game makes nothing of type 1 either; types 2 and 5 have cases there,
/// FUN_0022fb50 and FUN_0022f9b0); a player's session on one still runs `fire_frames` (the muzzle effect
/// and its sound, no shot: logged), as #477 left it.
pub(super) fn makes_shots(def: &WeaponDef) -> bool {
    makes_bolts(def) || fires_rays(def)
}

/// How a turret's weapon is run for a frame (`fire_frames`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Mode {
    /// the weapon's "scoped" (the turret's vtable +0x15c, 0x22a700: it has a controller): the scoped
    /// rate and cap, 12 a second with a player on the turret, `rate-of-fire` (4) on its own
    pub scoped: bool,
    /// the shooter of its bolts (`Launcher::owner`): the body of the player running the turret,
    /// standing in for the turret where the demo needs a character (#492), or none for the turret's
    /// own AI
    pub owner: Option<Who>,
    /// whether the controlled character is the shooter (`Launcher::human`)
    pub human: bool,
}

/// The aim point a turret on its own AI has given its weapon (FUN_0022dc60 from 0x22a2db: the
/// target's node, copied into the weapon's +0x1ec..+0x1f4 with the aim bit +0x224 bit 0 and the
/// target's handle at +0x360) and what the weapon reads of that target when it turns its aim
/// (FUN_0022e5b0, `AimAt::direction`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct AimAt {
    /// the aim point: the target's node (vtable +0x40's +0x24..+0x2c; `missile::root_point`)
    pub point: Vec3,
    /// the target's velocity (a character's +0x710..+0x718: its displacement over the frame's time)
    pub velocity: Vec3,
}

impl AimAt {
    /// The way a shot leaves a muzzle at `from` (FUN_0022e5b0, run for each muzzle from FUN_0022e4c0
    /// before the accuracy's turn): from the muzzle to the aim point, and for a bullet that isn't type
    /// 1 or 4 (an instant ray's flight needs no lead) with a target moving faster than 0.01 m/s
    /// (the velocity's square over 0.0001) the aim point is led by the target's velocity times the
    /// distance over the bullet's speed (`def.bullet_speed`, type+0x38), the distance being the
    /// muzzle's to the point as it was. Then unit length (the game leaves a vector shorter than
    /// 0.0045 m, 2e-5 squared, alone: None here, so the shot keeps the barrel's way).
    pub fn direction(&self, from: Vec3, def: &WeaponDef) -> Option<Vec3> {
        let mut to = self.point - from;
        if !matches!(def.shots.bullet_type, 1 | 4) && self.velocity.length_squared() > 0.0001 {
            to += self.velocity * (to.length() / def.bullet_speed);
        }
        (to.length_squared() >= 2e-5).then(|| to.normalize())
    }
}

/// The world handles a turret's shots and their effects are made with: the commands, the game's data,
/// the ALE effects, the images and materials, the game's random numbers and the bolts' state.
pub(super) type Spawn<'a, 'w, 's> = (&'a mut Commands<'w, 's>, &'a mut Game, Option<&'a mut bf_viewer::ale_fx::AleAssets>, &'a mut Assets<Image>,
                                     &'a mut Assets<StandardMaterial>, &'a mut GameRandom, &'a mut BoltState);

/// A turret's weapon over `dt`, a 30 Hz game frame at a time: the weapon update the turret's update
/// 0x22a1f0 starts with (FUN_0022ee30), that is the effect timer, play_shots.rs's fire loop on the
/// fire flag `g.flag`, a bolt or an instant ray (`TurretRay`, bullet-type 4) from the muzzle for each
/// shot and the muzzle effect at the next. The
/// player's session and the turret's own AI run it alike (the turret object is the weapon): `mode` says
/// whose shots they are, and `aim` is the aim point the AI has given its weapon, if any (the barrels'
/// way without one, as a player's weapon has). `turret` is the turret, its hinges and its place as they
/// are before this frame's slew; `part` finds the gun part a muzzle effect rides on. `log` is
/// BF_TURRET_LOG: each shot is logged.
#[allow(clippy::too_many_arguments)]
pub(super) fn fire_frames(g: &mut GunState, def: &WeaponDef, mode: Mode, aim: Option<AimAt>, dt: f32, now: f32,
                          turret: (&Turret, TurretHinges, &Transform), turrets: &Turrets, part: &dyn Fn(Option<u32>) -> Entity, spawn: Spawn,
                          player: &mut Player, voices: &mut weapon_voice::WeaponVoices, log: bool) {
    let (t, hinges, tr) = turret;
    let (commands, game, mut ale, images, materials, chance, bolt_state) = spawn;
    g.clock += dt;
    while g.clock >= shots::TICK {
        g.clock -= shots::TICK;
        // FUN_0022ec90: the effect timer (the cooldown is the fire loop's)
        if g.effect_timer > 0.0 {
            g.effect_timer -= shots::TICK;
        }
        // (#800) the world's cutscene bit stops the turret's gun as every gun: the turret's update 0x22a1f0 runs the
        // weapon's update FUN_0022ee30 (its call at 0x22a1fd), whose fire step FUN_0022efe0 tests the bit at 0x22efe6,
        // sets the cooldown and the burst counter to 0, clears the fire flag and returns before the fire loop. So the
        // loop below runs with the trigger let go (`held` false; `g.flag` itself is left alone, as the game's flag is
        // set again from the request at the end of the turret's update, 0x22a30e) and fires nothing, while the
        // accuracy's regain after it (FUN_00222b30) runs on: nothing fires while the bit is set (a script's cutscene,
        // the level's end, a squad deathmatch's round banner)
        let cut = script::in_cutscene();
        if cut {
            g.cooldown = 0.0;
            g.fire.reset_burst(0);
        }
        let trigger = shots::Trigger { held: g.flag && !cut, dry: false, clip: ENDLESS_CLIP, scoped: mode.scoped, crouched: false, bonus: 0.0 };
        let mut guns = [shots::Gun { hand: 0, weapon: 0, def, trigger, cooldown: g.cooldown, rounds: 0 }];
        // (two frame clocks in series: this loop's, then `FireState::run`'s own. Its clock is 0
        // from `FireState::default` at the take-over and is only ever run with exactly TICK here,
        // so each call takes it 0, TICK, one frame, 0 again, with no f32 remainder. Running it with
        // any other time would let it keep a remainder and skip or double a frame)
        g.fire.run(&mut guns, g.seed, shots::TICK);
        g.cooldown = guns[0].cooldown;
        let rounds = guns[0].rounds;
        g.fire.flashes[0] = 0;
        g.fire.shells[0] = 0;
        // each shot: from the muzzle at the index, which then moves on, the effect at the next
        for pellet in std::mem::take(&mut g.fire.pellets) {
            let k = g.muzzle;
            let Some((origin, barrel, _)) = turrets.muzzle(t, hinges, tr, k) else { break };
            g.fire.pellets.push(pellet);
            // (FUN_0022e5b0: toward the aim point when the AI has given the weapon one, else the
            // barrel's own way; then the accuracy's turn)
            let base = aim.and_then(|a| a.direction(origin, def)).unwrap_or(barrel);
            let dir = g.fire.directions(0, base, 0.0).first().map_or(base, |p| p.1);
            g.muzzle = def.next_muzzle(k);
            g.shots += 1;
            if makes_bolts(def) {
                let shot = Shot { weapon: def.name, origin, dir, dist: def.range, hit: false, speed: def.bullet_speed, flight: def.flight_effect,
                                  hit_fx: def.hit_effect, damage: [def.damage_min, def.damage], damage_type: def.damage_type, ammo: def.ammo_type,
                                  decal: def.decal, normal: -dir, breakable: None, struck_pose: None, falloff: def.shots.falloff, range: def.range, bolt: true,
                                  body: false, pass: false, scoped: false, past_ride: false };
                // (the turret's bolt: its shooter the turret, the body standing in for it when a player
                // runs it, #492; a player's, the stats' key for its hits and kills is the turret's type, #214)
                if mode.human {
                    super::stats::turret_shot(game, t.kind);
                }
                let by = Launcher { owner: mode.owner, team: t.team as u8, human: mode.human, turret: true, skill: 1.0, power: 1.0 };
                let who = format!("turret h_{:08x} (muzzle {k})", t.name);
                bolts::launch(commands, game, ale.as_deref_mut(), images, materials, chance, bolt_state, shot, by, &who, now,
                              std::env::var("BF_SHOT_LOG").is_ok());
            } else if fires_rays(def) {
                // FUN_0022f1d0's case 4 -> FUN_002317e0 (see `ray_shot`). Its hits are dealt in this
                // frame (play_turret_ray.rs `resolve`); the shooter is as a bolt's (`Launcher`: the
                // turret on its own AI, or the body standing in for it while a player runs it, #492)
                let shot = ray_shot(def, origin, dir, pellet.tracer);
                commands.spawn(turret_ray::TurretRay { shot, owner: mode.owner, team: t.team as u8, human: mode.human, turret: t.name, muzzle: k });
            } else if log {
                println!("t {now:.2}: turret h_{:08x}: bullet-type {} is neither a bolt nor an instant ray, no shot (the demo's turret code makes none for such a weapon; type 1: the game makes none either)",
                         t.name, def.shots.bullet_type);
            }
            if log {
                println!("t {now:.2}: turret h_{:08x} shot {} from muzzle {k} at {origin:.2} along {dir:.3}{}; cooldown {:.3}, accuracy {:.2}, next muzzle {}",
                         t.name, g.shots, if aim.is_some() { " (at its target)" } else { "" }, g.cooldown, g.fire.accuracy(0).unwrap_or(0.0), g.muzzle);
            }
            // FUN_0022f170: the muzzle effect at the muzzle the index moved to, every shot with the
            // rates equal (+0x224 bit 0x40, FUN_0022b6d0), else once its timer is out
            if def.rate == def.shots.effect_rate || g.effect_timer <= 0.0 {
                g.effect_timer += 1.0 / def.rate.max(0.1);
                if let (Some(ale), Some(mount), Some((at, _, on_next))) =
                    (ale.as_deref_mut(), turrets.muzzle_mount(t, g.muzzle), turrets.muzzle(t, hinges, tr, g.muzzle)) {
                    muzzle_effect(commands, game, ale, images, materials, def.shots.muzzle_effect, part(on_next), mount, &mut g.seed);
                    // its sound where it plays, heard from the listener by its library distances
                    if let Some(kind) = game.effect_type_defs.get(&def.shots.muzzle_effect) {
                        for &(id, ..) in &kind.sounds {
                            player.world_sounds.push(WorldSound { id, at: Some(at), volume: None, pitch: 0.0, kind: KIND_EFFECT, gait: 0.0 });
                        }
                    }
                }
            }
        }
        // the fire sound, once a round (0x22de10's second half from the fire loop, 0x22f437: a zero-delay burst's
        // earlier shots don't count a round)
        if rounds > 0 {
            fire_voice(def, t.object, mode.human, tr.translation, chance, voices);
        }
        // 0x22a30e: the request becomes the weapon's fire flag for the next frame
        g.flag = g.request;
    }
}

/// The weapon's fire sound for a round (0x22de10's second half, 0x22df0a-0x22e03d; play_weapon_voice.rs has
/// what it does): when the type's sound list (`def.fire_sounds`, h_e33f08b8: the gate is weapon+0x224 bit
/// 0x20) isn't empty, one entry at random (FUN_00076310, the game's LCG: `chance`) is asked for in the turret
/// `object`'s voice slot, from the turret's place `at` (the weapon's own place: the turret object is the
/// weapon), or 2D when the weapon is a local player's (FUN_0022dcc0: `local`, the player's session
/// running it). The library's volume, no pitch (a turret has no holder). `play_sounds` cuts the slot's
/// voice before it, and drops it when no library has the id (e05's, e16's and m08_b's h_01f4cb8d).
fn fire_voice(def: &WeaponDef, object: usize, local: bool, at: Vec3, chance: &mut GameRandom, voices: &mut weapon_voice::WeaponVoices) {
    let Some(id) = weapon_voice::pick(&def.fire_sounds, || chance.next()) else { return };
    let sound = WorldSound { id, at: (!local).then_some(at), volume: None, pitch: 0.0, kind: weapon_voice::KIND_FIRE, gait: 0.0 };
    voices.ask(weapon_voice::FireVoice { slot: object, sound });
}

/// The shot of an instant-ray turret weapon `def` (bullet-type 4) from `origin` along unit `dir`
/// (FUN_002317e0 reads the muzzle's point and aim from the weapon): over the bullet's range
/// (FUN_002324c0: the data's, a turret's weapon having no holder), at the demo's instant speed with
/// the hit found by play_turret_ray.rs (`hit` off, `bolt` and `pass` off: a single hit, FUN_00230860's
/// n = 1 for a bullet with no pass flag), its Damage's two numbers as the roll's ends (m03_b's 25 and 20:
/// the data's min is the larger), and its flight effect, the beam, only when the tracer counter lets
/// this shot carry it (`tracer`: the bullet's h_eeb9e75a gap, 0 on m03_b's: every shot). The shot isn't
/// scoped: the muzzle is where it starts (a character's scoped eye is for a hand gun, +0x225 bit 1).
fn ray_shot(def: &WeaponDef, origin: Vec3, dir: Vec3, tracer: bool) -> Shot {
    Shot { weapon: def.name, origin, dir, dist: def.range, hit: false, speed: INSTANT_SHOT, flight: if tracer { def.flight_effect } else { 0 },
           hit_fx: def.hit_effect, damage: [def.damage_min, def.damage], damage_type: def.damage_type, ammo: def.ammo_type, decal: def.decal,
           normal: -dir, breakable: None, struck_pose: None, falloff: def.shots.falloff, range: def.range, bolt: false, body: false, pass: false,
           scoped: false, past_ride: false }
}

/// The muzzle effect type `kind`'s ALE effects and light started once on `on` (the gun part the
/// muzzle is on) at its hardpoint `mount` (FUN_00232060's effect object there, FUN_0022f170 starting
/// it), turned by their facing types as a hand gun's are (play_shots.rs `shot_fx`), each for its own
/// length (`AleExpire`).
#[allow(clippy::too_many_arguments)]
fn muzzle_effect(commands: &mut Commands, game: &mut Game, ale: &mut bf_viewer::ale_fx::AleAssets, images: &mut Assets<Image>,
                 materials: &mut Assets<StandardMaterial>, kind: u32, on: Entity, mount: Hardpoint, seed: &mut u32) {
    let Some(k) = game.effect_type_defs.get(&kind).cloned() else { return };
    let at = Transform::from_translation(mount.point).with_rotation(mount.rot);
    let mut fxs: Vec<_> = k.effects.iter().filter_map(|&e| ale.load_facing(game, images, materials, e)).collect();
    if k.light != 0 {
        fxs.extend(ale.load(game, images, materials, k.light));
    }
    for fx in fxs {
        let life = fx.duration();
        shots::random(seed);
        let run = bf_viewer::ale_fx::AleEffect::once(fx, 0.0, *seed).with_lod_sphere(k.bounds);
        commands.spawn((at, Visibility::default(), run, AleExpire(life), ChildOf(on)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FUN_001f3250 and FUN_001f3400 on calibrated sticks (dead zone 0.24): the takes' pushes read
    /// as #233's take25 measured the turn (57.3 degrees a second x the cube): 0.25 nothing past the
    /// dead zone but its 0.0132, 0.5 0.342, 0.75 0.671, a full push 1.0.
    #[test]
    fn calibrated_pushes_read_past_the_dead_zone() {
        let mut t = Tracker::CALIBRATED;
        let read = |t: &mut Tracker, x: f32| t.read(device(Vec2::new(x, 0.0))).x;
        assert!((read(&mut t, 0.25) - 0.0132).abs() < 2e-4, "{}", read(&mut t, 0.25));
        assert!((read(&mut t, 0.5) - 0.3421).abs() < 2e-4);
        assert!((read(&mut t, 0.75) - 0.6711).abs() < 2e-4);
        assert!((read(&mut t, 1.0) - 1.0).abs() < 1e-4);
        assert_eq!(read(&mut t, 0.2), 0.0);
        // (at rest: the half word's 1.5e-5 is inside)
        assert_eq!(t.read(device(Vec2::ZERO)), Vec2::ZERO);
        // (y up reads negative)
        assert!(t.read(device(Vec2::new(0.0, 1.0))).y < -0.99);
    }

    /// FUN_001f29c0 on a stick never moved: 0.432, then 0.384 once pushed right half way, 0.336 once
    /// up half way too (#145's take01: `rstick 0.5 0` then `rstick 0 0.5`, turning the view 6.25 and
    /// 13.6 px). A push of -0.5 doesn't reach its end: its word -16384 reads -0.49998.
    #[test]
    fn a_fresh_stick_shrinks_its_dead_zone_as_it_is_pushed() {
        let mut t = Tracker::FRESH;
        // (0.432: a 0.43 push reads nothing)
        assert_eq!(t.read(device(Vec2::new(0.43, 0.0))), Vec2::ZERO);
        let first = t.read(device(Vec2::new(0.5, 0.0))).x;
        assert!((first - (0.5 - 0.384) / (1.0 - 0.384)).abs() < 1e-3, "{first}");
        let second = t.read(device(Vec2::new(0.0, 0.5))).y;
        assert!((second + (0.5 - 0.336) / (1.0 - 0.336)).abs() < 1e-3, "{second}");
        let mut t = Tracker::FRESH;
        t.read(device(Vec2::new(-0.5, 0.0)));
        assert!(t.min_x > -REACHED);
    }

    /// The trigger's byte: #233's take32, 92 of 255 under the fire threshold and 102 past it.
    #[test]
    fn the_trigger_fires_past_0_4() {
        assert!(trigger_value(92.0 / 255.0) <= FIRE_PAST);
        assert!(trigger_value(102.0 / 255.0) > FIRE_PAST);
        assert!((trigger_value(1.0) - 1.0).abs() < 1e-6);
    }

    /// The hooks' entries: a stick's two values and its hold, a trigger's one, the hold 1 s by default.
    #[test]
    fn hook_pushes_parse() {
        std::env::set_var("BF_TEST_T477_PUSH", "2,0.25,0,1.2; 4.7,-0.5,0.1");
        let p = pushes("BF_TEST_T477_PUSH", 2);
        assert_eq!(p, vec![Push { at: 2.0, hold: 1.2, v: Vec2::new(0.25, 0.0) }, Push { at: 4.7, hold: 1.0, v: Vec2::new(-0.5, 0.1) }]);
        assert_eq!(held(&p, 3.1), Vec2::new(0.25, 0.0));
        assert_eq!(held(&p, 3.3), Vec2::ZERO);
        // (the f32 sim clock's 3.19998 is the frame at 3.2, past the hold; its 1.99998 the one at 2.0)
        assert_eq!(held(&p, 3.199_98), Vec2::ZERO);
        assert_eq!(held(&p, 1.999_98), Vec2::new(0.25, 0.0));
        std::env::set_var("BF_TEST_T477_PUSH", "2,1,8");
        assert_eq!(pushes("BF_TEST_T477_PUSH", 1), vec![Push { at: 2.0, hold: 8.0, v: Vec2::new(1.0, 0.0) }]);
        // (an entry with a word, one short or one over is skipped, the rest kept; a trailing `;` too)
        std::env::set_var("BF_TEST_T477_PUSH", "2,x,0;3,0.5;4,0.5,0,1,9;5,0,1;");
        assert_eq!(pushes("BF_TEST_T477_PUSH", 2), vec![Push { at: 5.0, hold: 1.0, v: Vec2::new(0.0, 1.0) }]);
    }

    /// The rings' sticks (`hud_target`): the pad's cubed values and the aim-invert sign alone, to the
    /// bit, with the mouse still (a rate of ZERO); a mouse turning at `rate` pixels a second as a push of
    /// `rate` x the radians a pixel (255 px a second at 0.004 is 1.02, a full push), signed as the
    /// wanted angles are; both added and held to a full push.
    #[test]
    fn the_rings_follow_the_pad_as_the_game_and_the_mouse_as_a_stick_of_its_turn_rate() {
        let turn = 0.004;
        for (x, y, sign) in [(0.0, 0.0, 1.0), (-0.0, -0.0, 1.0), (0.3, -0.7, 1.0), (-1.0, 1.0, -1.0), (0.125, 0.5, -1.0)] {
            let t = hud_target(x, y, sign, Vec2::ZERO, turn);
            assert_eq!((t.x.to_bits(), t.y.to_bits()), (x.to_bits(), (y * sign).to_bits()));
        }
        // a mouse turning alone (8.5 and -4.25 px a frame at 15 Hz): right and down are positive, as a
        // stick's; the aim-invert flips y only
        let rate = Vec2::new(8.5, -4.25) * 15.0;
        let m = hud_target(0.0, 0.0, 1.0, rate, turn);
        assert!((m.x - 0.51).abs() < 1e-5 && (m.y + 0.255).abs() < 1e-5, "{m}");
        let m = hud_target(0.0, 0.0, -1.0, rate, turn);
        assert!((m.x - 0.51).abs() < 1e-5 && (m.y - 0.255).abs() < 1e-5, "{m}");
        // a full push and more is held to 1; the pad's and the mouse's add
        assert_eq!(hud_target(0.0, 0.0, 1.0, Vec2::new(600.0, -600.0), turn), Vec2::new(1.0, -1.0));
        let s = hud_target(0.5, 0.0, 1.0, Vec2::new(-63.75, 0.0), turn);
        assert!((s.x - 0.245).abs() < 1e-5);
        assert_eq!(hud_target(0.9, 0.0, 1.0, Vec2::new(127.5, 0.0), turn).x, 1.0);
    }

    /// The mouse's rate over the last 50 ms (`MouseRate`), at frames of 1/64 s (exact in f32, so a
    /// window is 4 frames: 3 are 46.9 ms, 4 are 62.5 ms). A mouse that moves in one frame of two, as a
    /// 125 Hz one does on a screen of 250 Hz or more, reads 128 px a second from the window's fourth
    /// frame on whether the frame moved or not (a frame alone would read 256 and 0 in turn), and, still
    /// for a window, exactly ZERO, which `hud_target` takes as the pad's own value to the bit.
    #[test]
    fn a_mouse_that_moves_every_other_frame_reads_as_one_turn_rate() {
        let dt = 1.0 / 64.0;
        let mut w = MouseRate::default();
        let rates: Vec<Vec2> = (0..12).map(|i| w.add(if i % 2 == 0 { Vec2::new(4.0, 0.0) } else { Vec2::ZERO }, dt)).collect();
        // (the first frames: the pixels so far over the time so far)
        assert_eq!(rates[0], Vec2::new(256.0, 0.0));
        assert_eq!(rates[1], Vec2::new(128.0, 0.0));
        for (i, r) in rates.iter().enumerate().skip(3) {
            assert_eq!(*r, Vec2::new(128.0, 0.0), "frame {i}");
        }
        // the target stays on the push (128 x 0.004 = 0.512) the frame with no move too
        for r in &rates[3..] {
            assert!((hud_target(0.0, 0.0, 1.0, *r, 0.004).x - 0.512).abs() < 1e-6);
        }
        // still: the last move (frame 10) is in the window for 3 more frames at most (11, 12 and 13)
        let still: Vec<Vec2> = (0..4).map(|_| w.add(Vec2::ZERO, dt)).collect();
        assert!(still[0] != Vec2::ZERO && still[1] != Vec2::ZERO && still[2] == Vec2::ZERO, "{still:?}");
        assert_eq!(still[3], Vec2::ZERO);
        let t = hud_target(-0.0, -0.0, 1.0, still[3], 0.004);
        assert_eq!((t.x.to_bits(), t.y.to_bits()), ((-0.0f32).to_bits(), (-0.0f32).to_bits()));
        // (a window of 0, BF_TEST_MOUSE_WINDOW=0, is each frame alone: 256 px a second and none in turn)
        let mut one = MouseRate::with_window(0.0);
        let alone: Vec<f32> = (0..6).map(|i| one.add(if i % 2 == 0 { Vec2::new(4.0, 0.0) } else { Vec2::ZERO }, dt).x).collect();
        assert_eq!(alone, [256.0, 0.0, 256.0, 0.0, 256.0, 0.0]);
    }

    /// A frame as long as the window or longer is its own (`MouseRate`): the captures' 15 fps frame
    /// reads its pixels over its time and the next frame with no move reads nothing, as the rings
    /// followed the mouse before the window; a window's moves and times add (x and y apart), the same
    /// rate however the frames fall.
    #[test]
    fn a_frame_of_the_window_or_more_is_its_own_window() {
        let dt = 1.0 / 15.0;
        let mut w = MouseRate::default();
        let r = w.add(Vec2::new(17.0, -8.0), dt);
        assert_eq!(r, Vec2::new(17.0, -8.0) / dt);
        assert_eq!(w.add(Vec2::ZERO, dt), Vec2::ZERO);
        // a move on each of two quick frames adds over their sum: 3 and 5 px over 2 x 1/64 s
        let mut w = MouseRate::default();
        w.add(Vec2::new(3.0, 1.0), 1.0 / 64.0);
        let r = w.add(Vec2::new(5.0, -3.0), 1.0 / 64.0);
        assert_eq!(r, Vec2::new(8.0, -2.0) * 32.0);
        // a long frame after short ones pushes them out of the window: the newest alone
        let r = w.add(Vec2::new(2.0, 0.0), 0.1);
        assert_eq!(r, Vec2::new(20.0, 0.0));
    }

    /// FUN_0022e5b0's aim, which the turret's own AI gives its weapon (`AimAt::direction`): straight at the
    /// aim point from the muzzle; with a target moving faster than 0.01 m/s, the point led by its velocity
    /// times the distance over the bullet's speed (a target 10 m off moving 10 m/s across a 100 m/s bolt is
    /// led 1 m); no lead for an instant ray (bullet-type 1 or 4); and none at all, the barrel's way, for a
    /// point on the muzzle (the aim shorter than the game's 2e-5 squared).
    #[test]
    fn the_aim_goes_to_the_point_led_by_the_targets_velocity() {
        let mut def = WeaponDef { bullet_speed: 100.0, ..Default::default() };
        let still = AimAt { point: Vec3::new(0.0, 0.0, 10.0), velocity: Vec3::ZERO };
        assert!((still.direction(Vec3::ZERO, &def).unwrap() - Vec3::Z).length() < 1e-6);
        // (from a muzzle off to the side)
        let side = still.direction(Vec3::new(-2.0, 0.0, 0.0), &def).unwrap();
        assert!((side - Vec3::new(2.0, 0.0, 10.0).normalize()).length() < 1e-6);
        let moving = AimAt { velocity: Vec3::new(10.0, 0.0, 0.0), ..still };
        let led = moving.direction(Vec3::ZERO, &def).unwrap();
        assert!((led - Vec3::new(1.0, 0.0, 10.0).normalize()).length() < 1e-6, "{led}");
        // (a target that creeps, under 0.01 m/s, isn't led)
        let creeping = AimAt { velocity: Vec3::new(0.009, 0.0, 0.0), ..still };
        assert!((creeping.direction(Vec3::ZERO, &def).unwrap() - Vec3::Z).length() < 1e-6);
        for instant in [1, 4] {
            def.shots.bullet_type = instant;
            assert!((moving.direction(Vec3::ZERO, &def).unwrap() - Vec3::Z).length() < 1e-6, "bullet-type {instant}");
        }
        assert!(still.direction(still.point, &def).is_none());
    }

    /// m03_b's turret weapon as the game's data has it (objecttypes-m03_b.xml's `<turret>`): the `Damage`
    /// max 20 and min 25 (`damage` and `damage_min`), range 100, flight effect h_142fd447, hit effect
    /// h_f23a93ad, ammo-type 1, damage-type 1 (BALLISTIC), falloff mode 0, bullet-type 4.
    fn m03b_weapon() -> WeaponDef {
        let mut def = WeaponDef { name: 0xdead_beef, range: 100.0, bullet_speed: 100.0, damage: 20.0, damage_min: 25.0, damage_type: 1, ammo_type: 1,
                                  flight_effect: 0x142f_d447, hit_effect: 0xf23a_93ad, ..Default::default() };
        def.shots.bullet_type = 4;
        def
    }

    /// The ray's shot from m03_b's data (`ray_shot`): an instant, single hit from the muzzle along the aim,
    /// over the 100 m range, its roll's ends 25 and 20, its beam (the flight effect) only on a shot the
    /// tracer counter lets carry it; no bolt, no pass-through, not scoped.
    #[test]
    fn an_instant_ray_turrets_shot_is_made_from_the_weapons_data() {
        let def = m03b_weapon();
        let (origin, dir) = (Vec3::new(211.3, 34.9, -36.0), Vec3::new(0.0, 0.0, -1.0));
        let s = ray_shot(&def, origin, dir, true);
        assert_eq!((s.origin, s.dir, s.dist, s.range), (origin, dir, 100.0, 100.0));
        assert_eq!((s.speed, s.hit, s.bolt, s.pass, s.scoped, s.body), (INSTANT_SHOT, false, false, false, false, false));
        assert_eq!((s.damage, s.damage_type, s.ammo, s.falloff), ([25.0, 20.0], 1, 1, 0));
        assert_eq!((s.flight, s.hit_fx), (0x142f_d447, 0xf23a_93ad));
        // (no tracer on this shot: the beam isn't placed)
        assert_eq!(ray_shot(&def, origin, dir, false).flight, 0);
    }

    /// What the demo's turret code makes of a weapon's bullet type (FUN_0022f1d0's dispatch): a bolt for 0
    /// and 3 (the Shrike's and the human turret's), an instant ray for 4 (m03_b's two turrets, #543) and
    /// nothing for the rest (1 is the name table's RAY_DO_NOT_USE and has no case in the game either; 2 and
    /// 5 have cases there, but no turret's weapon has one).
    #[test]
    fn a_turret_weapons_bullet_type_makes_a_bolt_a_ray_or_nothing() {
        let mut def = WeaponDef::default();
        for (bullet_type, bolt, ray) in [(0, true, false), (1, false, false), (2, false, false), (3, true, false), (4, false, true), (5, false, false)] {
            def.shots.bullet_type = bullet_type;
            assert_eq!(makes_bolts(&def), bolt, "bullet-type {bullet_type}");
            assert_eq!(fires_rays(&def), ray, "bullet-type {bullet_type}");
            assert_eq!(makes_shots(&def), bolt || ray, "bullet-type {bullet_type}");
        }
    }
}
