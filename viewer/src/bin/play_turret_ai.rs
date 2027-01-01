//! Turrets 6 (#480): a turret on its own. Every turret starts autonomous (the constructor FUN_00229720
//! sets its AI bit, +0x37c bit 1, and 100.0 in both its timers), and the turret's update 0x22a1f0 runs
//! its weapon, picks a target and wanted angles (FUN_00229ae0), slews (FUN_00229fe0, play_turrets.rs
//! `slew_turrets`), aims, and fires. Sources: todo/233-campaign-turrets/leads2.md §4 and §7 (the code),
//! §17 (its answers: the timers, the pair table's ray, the point aimed at), spec480.md (measured from
//! #233's takes 19-24: the tester's numbers), and the code map's rows cited; docs/play/turrets.md has the
//! checks.
//!
//! The update's order (0x22a1f0), over the demo's frame (`drive`, then play_turrets.rs's slew, then
//! `aim_fire`):
//!  1. **The weapon** (FUN_0022ee30): the fire loop of play_turret_gun.rs `fire_frames`, the player's own
//!     loop, with the fire flag the last frame's update left and the aim point it gave. The game's dead
//!     turret runs this and nothing else, until its object leaves the world; **the demo's choice: none of
//!     it runs for a dead turret** (its entity is despawned in the frame it breaks, play_scenery.rs: at
//!     most that frame's fire is lost), **nor for one a destroyer-trigger has taken out of the world**
//!     (`Arena::is_gone`, as `Turrets::targets` and play_turret_control.rs read it: the game's object is
//!     gone and its update isn't run), **nor for a weapon whose shots the demo's turret code doesn't
//!     make** (`turret_gun::makes_shots`: it makes a bolt's, bullet-type 0 or 3, and an instant ray's, 4.
//!     Type 1 the game makes nothing of either; types 2 and 5 have cases there, FUN_0022fb50 and
//!     FUN_0022f9b0, but no turret's weapon has one of them): those aim and track and have no weapon
//!     step. **An instant ray's turret** (m03_b's two, bullet-type 4) runs the step as a bolt turret
//!     does, its shots rays (`TurretRay`, #543).
//!  2. **The target** (FUN_00229ae0, `drive`; only with the AI bit on, so a session of a player's
//!     leaves it off and none of this runs): the two timers count (+0x388 the time since a scan found
//!     someone, +0x38c the time since one found no one, both 100.0 at construction and zeroed when a player
//!     leaves the turret, 0x22acf0); the held target is kept while it lives, its visibility is over 0.3
//!     (+0x3a8) and +0x388 is at most 5.0; else a scan runs, but only once +0x38c is over 2.0. The scan
//!     takes the **nearest living character** (object type 3) that the team table (0x3ffd80, row its team,
//!     column the turret's: `damage::hostile`) makes hostile, whose visibility is over 0.3, nearer than
//!     the bullet's range less 2 m (98 m) from the turret's origin to its node (`missile::root_point`:
//!     its feet and the clip's root height, 1.19 m for Tex standing), whose elevation "angle" is inside
//!     the pitch limits (`quirk_angle`), and for which the world's pair table has a clear ray (below). A
//!     find zeroes +0x388, none zeroes +0x38c and drops the target. Then **the wanted angles**
//!     (`wanted`): none with no target (0 and 0, the turret turns back to rest); with one, the yaw
//!     atan2(x, z) of the target in the turret's frame and the pitch the "angle", negated for a target
//!     above (up is negative), plus the type's `elevation-offset-degrees` (0); outside the pitch's limits
//!     it is clamped and the target dropped. **The game's "angle" is acos(nx² + nz²)** of the unit
//!     vector to the target, the square of its horizontal part and not acos of it: about 1.41 times the
//!     true elevation (a target 12.6 degrees below reads 17.8), so the barrels over-pitch and the reach is
//!     narrower than the hinge: 14.1 degrees above, 16.6 below on the human turret, not 19.8 and 23.3
//!     (#233's take20: wp 17.8 at 8 m, take23: 9.66 at 15 m; spec480 §2.3). A real quirk, copied.
//!  3. **The slew** (FUN_00229fe0, play_turrets.rs): the hinges toward the wanted angles at the type's rates
//!     with the AI's 1 degree dead zone. It sets the fire request when the yaw error is under 30 degrees
//!     (0.5236) and the pitch error under 15 (0.2618), both measured before the step (`drive` makes the
//!     same test with the hinges as the slew will find them: take20's first bolt at -27.6 degrees).
//!  4. **The aim** (0x22a263-0x22a2e8, `aim_fire`): with a target, and the wanted less the hinge, **signed**,
//!     under 0.0436 rad (2.5 degrees, 0x3a5534) for both the yaw and the pitch, the weapon is given an aim
//!     point (FUN_0022dc60: the target's node): its shots go from each muzzle to it, led by the target's
//!     velocity (FUN_0022e5b0, `AimAt`). Else along the barrels. Both compares are signed, so any large
//!     **negative** error passes: take20 and take24 (slewing from the positive side toward -109 degrees)
//!     shoot at Tex from the first bolt, take23 (slewing the other way) shoots wide along the barrels
//!     until its error runs under 2.5 degrees (spec480 M14).
//!  5. **The fire flag** (0x22a30e-0x22a338): a fire request with a target (the AI's own) becomes the
//!     weapon's fire flag, for the next frame's loop, and the request is cleared. With none the request
//!     stays set and nothing fires (take20's `tfl 07` with no target).
//!
//! **The pair table's ray.** The scan needs the world's pair table (world+0x1f8, FUN_000572a0) to say the
//! ray between the turret and the character was clear at its last test, and the table tests a pair
//! rarely. An entry is **inserted** by FUN_00056e40 (from FUN_00056fe0, when an object is added to the
//! world, and again when a turret's pairs are rebuilt: a player leaving it, 0x22acf0, runs FUN_00057140 to
//! remove its entries and FUN_00056fe0 to make them again, so `TurretAi::resume` clears `pairs`) with its
//! ray bits clear (FUN_00056d50: untested) and its time to the next test FUN_00057890's interval, 2.5 s for
//! a pair with a class-0x1d object (the world's load factor taken as 1), plus rand x count x 0.0867 s
//! (0x56ea6-0x56ef7), count the table's +0x1c: raised by one for each insert and zeroed at the top of each
//! FUN_00057a30 pass (`Pair::insert`). **A new entry isn't due for 2.5 s or more**, but the game can test it
//! sooner (the fallback below). The demo has no fallback: a turret that has just been made, or given back,
//! can take no one for that long here (and its scans come 2 s apart after an empty one), so **its first
//! target at 4.07 s is the demo's, not the game's**. FUN_00057a30, once a world update (0xd9b37, before the
//! objects' updates), takes dt off each entry, tests (FUN_000577c0) up to 5 that are due, in table order
//! from a cursor, each set to the interval plus a random fraction of n x 0.0867 s for the nth tested, **and,
//! when a pass tested nothing (0x57c81), the entry with the least time left** (0x57c90-0x57d11). Its test
//! casts the ray, from the character's Bip01 Head to the turret's muzzle 0 (FUN_0004cea0:
//! `brain::ray_point`, FUN_00232180), only when one side has the other in reach and "not refused"
//! (FUN_00057610): the turret has no sensor and gives nothing, and the character's side forces "not
//! refused" for a class-0x1d object (0x576df: no field of view) and keeps its reach, FUN_0004d140's: its
//! sight distance x FUN_000481c0 (1.15 once it is alerted) x the turret's visibility (1.0). **So a turret
//! sees a character that could see it by range alone, and here one that steps into a clear line waits up
//! to about 2.5 s** (unfilmed; the game's table retests sooner while it holds fewer than about 75 entries:
//! below). The ray is `brain::line_of_sight` (the standard line-of-sight filter, no blockers) with the
//! turret's own collision left out (`sight`: the game's ray has both objects of the pair on its exclusion
//! list, and the muzzle it ends at lies on the barrels' collision). The table's bit stays as it was while
//! the character is out of reach (or of no test), and an entry begins with none. The turret, as it turns,
//! moves the muzzle the ray ends at: e05's and m14_a's turrets by a wall lose and regain their target as
//! the ray is blocked at one test and clear at the next (m14_a's h_1683dd54 in the checks of
//! docs/play/turrets.md).
//! **What is modelled and what isn't:** the demo's table is one for each turret (an entry for each hostile
//! character, made the first frame it is seen) with up to 5 tests a game frame of its own; the game's has
//! every pair of the world and shares its 5 tests among them. Two more differences pull opposite ways on
//! when a turret first takes a target, and **the net effect isn't known**. The game's *soonest-entry rule*
//! tests an entry sooner than its time: a pass that tested nothing tests the one with the least time left
//! (and the cursor a pass starts from isn't modelled either). At a level's start every entry is new, so
//! one is tested a frame from the first pass; in steady play the rule runs on every pass while the table
//! holds fewer than about 75 entries (30 passes a second x 2.5 s), each entry then retested about every
//! n / 30 s. The game's *insert count* (+0x1c) takes in every pair inserted since its last pass (at a
//! level's start, all that level's: not traced) where the demo's is the frame's inserts of the turrets
//! together, so the game staggers most entries of a big level later. Here an entry just waits its time.
//!
//! **The weapon.** The turret object is the weapon: the player's session and the AI run the same loop
//! (play_turret_gun.rs `fire_frames`), one `GunState` for the AI (`TurretAi::gun`) made from what the
//! turret kept (`TurretWeapon`) at its start and each time a session gives the turret back, and written
//! back into it each frame, so a take-over finds the muzzle, the cooldown and the accuracy as the AI left
//! them. Its rate is `rate-of-fire` (4 a second: the cooldown 0.25 s, 8 whole 30 Hz frames, a shot every
//! 0.267 s; the takes measured 0.256-0.261, spec480 M12: the game's own rule is taken, not a fitted
//! number) where the player's session is "scoped" (the turret has a controller, 0x22a700: 12 a second),
//! and its accuracy is held to the cap the weapon object has with nobody holding it (80: `TurretWeapon::
//! cap`, until a session has set it to the record's max). The shots are bolts of no character's
//! (`Launcher::owner` None): a hit takes the damage path as any bolt's (the roll x the victim's factors, no
//! share for the own side, nobody for the victim's brain to learn: the game's FUN_0004b9c0 and the AI's
//! attacker tests skip an object, #494, #492). m03_b's two turrets (rate 10, bullet-type 4) fire instant
//! rays the same way (`Mode`'s owner None; play_turret_ray.rs: the ray is dealt in the frame of the shot).
//!
//! The squad's and the enemies' side of it (the kind-5 contacts the pair table's bits give them, EVT_TURRET
//! and GOAL_ATTACK_GUARD on a turret) is play_turret_contacts.rs's (#540), which reads `pair_bits` after the
//! turrets' update.
//!
//! Not here: FUN_002299b0 (waking the enemies while a player runs a turret not yet on his team),
//! the sound of the shots (play_turret_gun.rs), and the pair table of the characters among themselves (the
//! brains' own approximations, play_brain.rs `scan`).
//!
//! **A quirk kept (read, not filmed):** the scan reads the elevation "angle" in the world's frame and the
//! wanted pitch is made in the turret's own, so a target the scan takes can have a wanted pitch outside the
//! limits, and the update then drops it (0x229f9c clears the handle and nothing else: neither timer is
//! touched, so the next frame's scan, +0x38c being over 2.0, takes the nearest again). A turret that has such
//! a target nearest takes and drops it every frame and takes no one else, as the game's does. A turret that
//! stands level has the window already: the human turret's scan reaches a target 16.6 degrees above it (an
//! unsigned "angle" under its pitch limit 23.3) and its wanted pitch only 14.1 (`a_target_between_the_scans_
//! reach_and_the_pitchs_is_taken_and_dropped`); the tester saw it on m14_a with h_f192d1c1 and Hawk at a wanted
//! pitch of -40.1 degrees.
//!
//! Test hooks: BF_TURRET_AI=0 turns the AI off for every turret (no target, wanted angles 0 and 0, no
//! shot: a map's turrets as before #480). BF_TURRET_LOG=1 logs a target taken or lost, each pair-table
//! test and each shot, =3 adds a watch row for each living turret at most 10 times a second (the same names as #233's watch
//! logs: `tfl` the flags 1 alive, 2 AI, 4 fire request, `tgt`, `jy` and `jp` the hinges, `wy` and `wp`
//! the wanted angles, `ayaw` and `apit` muzzle 0's aim, `muz`, `cd`, in degrees and seconds). With
//! BF_TEST_GOTO, BF_NO_SQUAD and BF_TEST_WARP the takes' staging is reproduced on e05 (docs/play/turrets.md).

use std::collections::HashMap;

use bf_viewer::level_scene::ModelPart;

use super::bolts::BoltState;
use super::turret_control;
use super::turret_gun::{self, AimAt, GunState, Mode};
use super::turrets::{self, Turret, TurretAim, TurretHinges, TurretUpdate, TurretWeapon, Turrets};
use super::*;

/// The bullet's range is taken less this for the scan (FUN_00229ae0 at 0x229b6a: the type's +0x214 less
/// 2.0): 98 m for the data's 100.
const SCAN_RANGE_LESS: f32 = 2.0;
/// A target is held at most this long before the scan may pick again (+0x388 over 5.0, 0x3a4fd4).
const HOLD_TIME: f32 = 5.0;
/// A scan runs only when the last empty one is older than this (+0x38c over 2.0, 0x3a5008).
const RESCAN_AFTER: f32 = 2.0;
/// Both timers at construction (FUN_00229720: 0x42c80000), so a turret nobody has used scans at its first
/// AI update.
const TIMER_START: f32 = 100.0;
/// The visibility a target needs (+0x3a8, set 0.3 by the constructor): a held target at or under it is
/// dropped for a scan, a candidate must be over it.
const MIN_VISIBILITY: f32 = 0.3;
/// The yaw error under which the slew sets the fire request (FUN_00229fe0: 0.5235988 rad, 30 degrees).
const REQUEST_YAW: f32 = 0.523_598_8;
/// The pitch error under which it does (0.2617994 rad, 15 degrees).
const REQUEST_PITCH: f32 = 0.261_799_4;
/// The signed error under which the weapon is given its aim point (0x3a5534: 0.0436332 rad, 2.5 degrees).
const AIM_WITHIN: f32 = 0.043_633_2;
/// A pair with a turret in it is tested again after this long (s), and a new one isn't due before it:
/// FUN_00057890's 2.5 for a class-0x1d object, times the world's load factor (+0xc58 of the object at the
/// table's +0x18, x1 under 0.5, x1.3 over 0.5, x1.7 over 0.9: not traced, taken as under 0.5).
const PAIR_INTERVAL: f32 = 2.5;
/// The random fraction a pair's time gets on top of PAIR_INTERVAL, per pair already inserted in the frame
/// (FUN_00056e40: rand x count x 0.0866667) or tested in the update (FUN_00057a30: rand x n x 0.0866667;
/// [0x3a5434], 0x3db17e4b). The deathmatch bots' pair table takes it too (#928, play_pair_table.rs).
pub(super) const PAIR_STAGGER: f32 = 0.086_666_666;
/// The most due pairs the table tests in an update (FUN_00057a30: 5); the demo's frame covers
/// `ticks` game frames, so it tests that many times this. (The game then tests the entry with the least
/// time left if a pass tested nothing: not modelled here, see the module notes; the deathmatch bots' table
/// has it, and takes this cap too: #928, play_pair_table.rs.)
pub(super) const PAIRS_PER_UPDATE: usize = 5;
/// The watch rows' spacing (s): 10 a second.
const WATCH_EVERY: f32 = 0.1;

/// One entry of the world's pair table for this turret and a character (the 0x1c-byte record
/// FUN_00056e40 inserts and FUN_00057a30 renews): the ray bit, the character's muzzle bit and the time
/// to its next test.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pair {
    /// entry+0x14 bit 0: the sight ray between the two was clear when it was last cast
    /// (FUN_00057730). A new entry has none (FUN_00056d50 clears the bits) until a test finds the
    /// character in reach
    ray: bool,
    /// the character's direction bit (entry+0x14 bit 1 or 2, by the pair's order: FUN_00057570): its gun's
    /// muzzle corridor to the turret was clear (FUN_00057360 with the character the shooter, `muzzle_to`).
    /// Renewed only by a test whose ray is clear (FUN_00057730 calls FUN_00057570 then alone), kept
    /// otherwise; the turret's own direction is never set (FUN_00057570 asks it only of a character, class
    /// 3). What the character's kind-5 contact takes as its bit 4, which the attack check's reason 4 reads
    /// (#540, play_turret_contacts.rs)
    muzzle: bool,
    /// entry+0x18: the seconds to the next test
    due: f32,
}

impl Pair {
    /// A new entry (FUN_00056e40, 0x56ea6-0x56ef7): the ray and direction bits clear and its time to the
    /// next test PAIR_INTERVAL plus rand x count x PAIR_STAGGER, where count is the table's +0x1c
    /// (`inserts`: one more for each insert, zeroed at the top of each FUN_00057a30 pass: `drive`'s frame
    /// here, for all the turrets). **Not due for that long** (the game's fallback can test it sooner, which
    /// isn't modelled). `seed` is the table's random stream.
    fn insert(inserts: &mut u32, seed: &mut u32) -> Pair {
        *inserts += 1;
        Pair { ray: false, muzzle: false, due: PAIR_INTERVAL + shots::random(seed) * *inserts as f32 * PAIR_STAGGER }
    }
}

/// A turret's own AI: its target and timers, its fire request, the aim point it has given its weapon,
/// its weapon's loop state and its entries in the pair table. On the turret's entity (`find_turrets`
/// makes it with the rest).
#[derive(Component)]
pub(super) struct TurretAi {
    /// the target (+0x384, a handle): a living character, none without one
    target: Option<Who>,
    /// +0x388: the seconds since a scan took a target
    since_find: f32,
    /// +0x38c: the seconds since a scan took no one
    since_scan: f32,
    /// the turret's fire request (+0x37c bit 2): the slew's, kept until the update's end gives it to the
    /// weapon, or, with no target, until the next update clears it
    request: bool,
    /// the aim point the weapon has (+0x224 bit 0, +0x1ec.., the handle at +0x360): the target and its
    /// node as the aim test last found it
    aim: Option<(Who, Vec3)>,
    /// the AI was on in the frame before: a session of a player's turns it off (`drive` zeroes the
    /// target) and its end finds it off here, so the timers start again from 0 (0x22acf0) and the weapon
    /// from what the session gave back
    on: bool,
    /// the weapon's loop state while the AI runs it (a session has its own, play_turret_control.rs)
    gun: GunState,
    /// this turret's entries in the pair table, by character: made the first frame a hostile character is
    /// seen (`Pair::insert`) and cleared when the turret's pairs are rebuilt, a player leaving it
    /// (`resume`: FUN_00057140 and FUN_00056fe0 at 0x22ad3d-0x22ad4f)
    pairs: HashMap<Who, Pair>,
    /// the pair table's random stream (FUN_00233b90's, the demo's seed)
    seed: u32,
    /// the sim time of the last watch row (BF_TURRET_LOG=3)
    logged: f32,
}

impl TurretAi {
    /// A new turret's AI (FUN_00229720): no target, both timers at TIMER_START, the AI on, its weapon from
    /// `w` (FUN_0022d330's, `TurretWeapon::new`) with `def`'s accuracy record.
    pub(super) fn new(w: &TurretWeapon, def: Option<&WeaponDef>, object: usize, now: f32) -> TurretAi {
        TurretAi { target: None, since_find: TIMER_START, since_scan: TIMER_START, request: false, aim: None, on: true,
                   gun: GunState::take(w, def, object, now), pairs: HashMap::new(), seed: (object as u32).wrapping_mul(0x85EB_CA6B) | 1,
                   logged: f32::MIN }
    }

    /// The AI turned off for a player's session (0x22a242: the target handle cleared, 0x22a2e8: the weapon's
    /// aim bit cleared): no target, no aim point. The session sets the wanted angles itself.
    fn off(&mut self) {
        self.target = None;
        self.aim = None;
        self.request = false;
        self.on = false;
    }

    /// The AI back on after a session (0x22acf0 as the player leaves: both timers 0, so the first scan
    /// waits 2 s; the turret's pair entries removed, FUN_00057140, and made again, FUN_00056fe0, so
    /// they start untested and not due for 2.5 s: `pairs` is cleared and `drive` inserts them anew): the
    /// weapon's state again from what the session gave back (`TurretWeapon`), its accuracy cap the
    /// record's.
    fn resume(&mut self, w: &TurretWeapon, def: Option<&WeaponDef>, object: usize, now: f32) {
        self.since_find = 0.0;
        self.since_scan = 0.0;
        self.pairs.clear();
        self.gun = GunState::take(w, def, object, now);
        self.on = true;
    }

    /// The pair table's bits for this turret and each character it has an entry with (FUN_000572a0's out[0], the
    /// ray, and the character's own direction bit, out[1]): what the characters' turret pass reads (#540,
    /// play_turret_contacts.rs `list`).
    pub(super) fn pair_bits(&self) -> impl Iterator<Item = (Who, bool, bool)> + '_ {
        self.pairs.iter().map(|(w, p)| (*w, p.ray, p.muzzle))
    }
}

/// The settings the test hooks give the AI (read once).
#[derive(Resource)]
struct AiSettings {
    /// BF_TURRET_AI=0 turns every turret's AI off: no scan, nothing wanted, nothing fired
    enabled: bool,
    /// BF_TURRET_LOG=3: the watch rows
    watch: bool,
}

impl Default for AiSettings {
    /// The AI on unless BF_TURRET_AI is 0; the watch rows with BF_TURRET_LOG=3.
    fn default() -> Self {
        AiSettings { enabled: std::env::var("BF_TURRET_AI").map_or(true, |v| v.trim() != "0"),
                     watch: std::env::var("BF_TURRET_LOG").is_ok_and(|v| v.trim() == "3") }
    }
}

/// The turrets' own AI's weapon step (`drive`) as a set, for the systems that must run after it: the instant
/// rays the weapon lets off in it are dealt in the same frame (play_turret_ray.rs `resolve`, #543).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct AiUpdate;

/// The turrets' AI: `drive` (the weapon, the target, the wanted angles and the fire request) after the
/// take-over, the gunner and the session's HUD (which all write the game's data, the images or the player,
/// as `drive` does: their order is pinned, not left to the scheduler) and before the slew, `aim_fire` (the
/// aim and the fire flag) after the slew and before the hinges are posed (play_turrets.rs).
pub fn plugin(app: &mut App) {
    app.init_resource::<AiSettings>().add_systems(
        TurretUpdate,
        (drive.in_set(AiUpdate).after(super::turret_control::control).after(turret_gun::gunner).after(super::turret_hud::HudUpdate)
              .before(turrets::slew_turrets),
         aim_fire.after(turrets::slew_turrets).before(turrets::pose_turrets)).run_if(in_state(AppState::Playing)));
}

/// FUN_00229ae0's "angle" of the vector `d` from the turret to a point: acos of nx² + nz² (0x229d0e-0x229d50,
/// the CRT's acos 0x306c80, the argument held to -1..1) for the unit vector n. **The square of the
/// horizontal part, not the horizontal part**: about 1.41 times the true elevation for a small one.
pub(super) fn quirk_angle(d: Vec3) -> f32 {
    let n = d.normalize_or_zero();
    (n.x * n.x + n.z * n.z).clamp(-1.0, 1.0).acos()
}

/// The wanted yaw and pitch for a target at `local`, its offset from the turret's origin in the
/// turret's frame (FUN_000a0c60's: the turret's z ahead at rest, y up): the yaw atan2(x, z) (the hinge's
/// angle, positive turning the barrels toward +x), the pitch the `quirk_angle`, negated for a target above
/// (0x229f4e: y over 0, up is negative) and plus the type's elevation offset (+0x400).
pub(super) fn wanted(local: Vec3, offset: f32) -> (f32, f32) {
    let angle = quirk_angle(local);
    let up = local.normalize_or_zero().y > 0.0;
    (local.x.atan2(local.z), if up { -angle } else { angle } + offset)
}

/// Whether a target `d` from the turret (the offset to its node, in the world) is one the scan takes by
/// distance and elevation: nearer than `range` less SCAN_RANGE_LESS (squared compare) and its
/// `quirk_angle` inside the pitch limits `lo..=hi` (0x229c0e-0x229d90, the unsigned angle against both:
/// the human turret's -0.34558..+0.40718, so only the upper bound bites). The distance (squared) if so.
fn within(d: Vec3, range: f32, (lo, hi): (f32, f32)) -> Option<f32> {
    let reach = range - SCAN_RANGE_LESS;
    let d2 = d.length_squared();
    let a = quirk_angle(d);
    (d2 < reach * reach && lo <= a && a <= hi).then_some(d2)
}

/// Whether the slew sets the fire request with the wanted angles `yaw` and `pitch` and the hinges at
/// `hinges` (FUN_00229fe0: the unwrapped error of each under 30 degrees and 15, before the step).
fn requests(yaw: f32, pitch: f32, hinges: TurretHinges) -> bool {
    (yaw - hinges.yaw).abs() < REQUEST_YAW && (pitch - hinges.pitch).abs() < REQUEST_PITCH
}

/// Whether the weapon is given its aim point (0x22a2b5 and 0x22a2c2): the wanted pitch less the hinge's
/// and the wanted yaw less its, **each signed**, under AIM_WITHIN: a large negative error passes.
fn aimed(yaw: f32, pitch: f32, hinges: TurretHinges) -> bool {
    pitch - hinges.pitch < AIM_WITHIN && yaw - hinges.yaw < AIM_WITHIN
}

/// Whether the character `u` has the turret `object` at `origin` in its reach (FUN_0004d140's `in_reach`,
/// which gates the pair table's ray, FUN_000577c0): within its sight distance (`Sensor::reach`: the type's or
/// the placement's `vision-range`, else its gun's range) x FUN_000481c0 (1.15 while it is alerted, or once the
/// turret is its contact: a kind-5 entry, #540, play_turret_contacts.rs) x the turret's visibility (1.0),
/// from the character's eye (`eye`: as `brain::Sensor::scan` measures the reach).
fn in_reach(u: &Player, object: usize, origin: Vec3) -> bool {
    let engaged = if u.sensor.alert_state() != 0 || turret_contacts::knows(u, object) { brain::ENGAGED } else { 1.0 };
    eye(u).distance(origin) < u.sensor.reach(ai_range(u)) * engaged
}

/// The eye of `u`, the demo's `AI_EYE` over its feet; of whoever is at the controls of a hummer or a chopper, over his feet in his seat
/// (play_vehicles.rs `met`).
fn eye(u: &Player) -> Vec3 {
    let met = super::vehicles::met(u);
    met.at + Vec3::Y * (GROUND + met.height + AI_EYE)
}

/// FUN_00057360 with the character `u` the shooter and the turret `own` (its index in `Level::objects`) the
/// target, from FUN_00057570 when a test's ray is clear: the character's direction bit. Clear without a test
/// while its gun is still being raised (its ready timer over 4.0, 0x57395) or before its first pose (the
/// demo's, as `brain::muzzle_line` has it); blocked with no gun in the hand (0x573c1); else the corridor from
/// its gun's muzzle 0 to the turret's bounding sphere's centre (`centre`: FUN_00022bc0 for an object that
/// isn't a character, 0x574eb; its origin when it has none) and CORRIDOR_PAST beyond it, clear when it meets
/// neither the world (`sight`, the turret's own collision passed: both objects are on the query's
/// exclusion list) nor a third character's body (FUN_00056d20's filter has the character bit clear in its
/// mask, as `brain::corridor` reads it: each one in `units` but `u` alive and in the world, its hit parts as
/// posed, #923, and the cylinder the shots hit).
fn muzzle_to(u: &Player, units: &[&Player], own: usize, centre: Vec3, game: &Game) -> bool {
    let gun = brain::Gun::of(u);
    if gun.raising {
        return true;
    }
    if !gun.held {
        return false;
    }
    let Some(from) = gun.muzzle else { return true };
    let line = centre - from;
    let len = line.length();
    if len < 1e-4 {
        return true;
    }
    let dir = line / len;
    let to = centre + dir * CORRIDOR_PAST;
    let past = len + CORRIDOR_PAST;
    sight(from, to, own).is_none()
        && !units.iter().any(|o| o.who() != u.who() && !o.dead && !o.absent
                                 && (ray_cylinder(from, dir, super::vehicles::met(o).feet(), past).is_some() || damage::held_parts(o, game).met(from, dir, past)))
}

/// How far past the turret's sphere centre the muzzle corridor runs (m): FUN_00057360's length + 0.01 (0x3a4f98, added at
/// 0x5752e) for a target that isn't a character (a character's head corridor is + 0.05, 0x574a0).
const CORRIDOR_PAST: f32 = 0.01;

/// What stopped a pair's sight ray (`sight`): how far along it (m) and the placed object it met (its index in
/// `Level::objects`; None for the terrain).
type Stop = (f32, Option<u32>);

/// The pair table's sight ray (FUN_0004cfd0, `brain::line_of_sight`) from `from` to `to` with the collision of
/// the turret's own object (`own`, its index in `Level::objects`) left out: the game's ray has the two objects
/// of the pair on its exclusion list (FUN_000df0a0, as `brain::line_of_sight`'s notes say of the characters), the
/// turret itself one of them, where the demo's arena holds the turret's collision, which a ray to its own
/// muzzle meets (the barrel's tip lies on it, and a ray that comes from behind the barrels crosses them). Each
/// hit on that object is passed and the ray cast on from it. None if the ray is clear.
///
/// On the flat test floor the arena holds objects only when the editor placed turrets on it (#538,
/// `Arena::place_turret`): then the ray goes the level's way, through the arena, and the floor's own
/// things the arena doesn't hold, its pillars and the scenery's boxes (`floor_things`), are asked
/// when the arena's ray is clear. A flat arena with no object keeps the flat floor's own test
/// (`brain::line_of_sight`).
fn sight(from: Vec3, to: Vec3, own: usize) -> Option<Stop> {
    let arena = world::arena();
    let Some(arena) = arena.filter(|a| !a.is_flat() || a.has_objects()) else {
        return (!brain::line_of_sight(from, to)).then_some((0.0, None));
    };
    let length = from.distance(to);
    let dir = (to - from).normalize_or_zero();
    let floor = || arena.is_flat().then(|| super::floor_things(from, dir, length, None)).flatten().map(|t| (t, None));
    let (mut start, mut left) = (from, length);
    // (a turret has a few bodies: the loop only ends early on a hit that isn't its own)
    for _ in 0..PASSES {
        if left <= PASS_STEP {
            return floor();
        }
        match arena.ray_shot(start, dir, left, None).filter(|h| h.t < left) {
            None => return floor(),
            Some(h) if arena.body_object(h.body) == Some(own as u32) => {
                start += dir * (h.t + PASS_STEP);
                left -= h.t + PASS_STEP;
            }
            Some(h) => return Some((length - left + h.t, arena.body_object(h.body))),
        }
    }
    Some((length - left, None))
}

/// How far (m) a ray cast on past the turret's own collision (`sight`) goes beyond each of its hits, so the
/// next cast doesn't meet the same face: the demo's own (a guess, a millimetre).
const PASS_STEP: f32 = 0.001;
/// The most hits on the turret's own object `sight` passes before it gives the ray up as blocked: a turret's
/// collision is a few bodies of a few dozen faces (the demo's own, not the game's).
const PASSES: usize = 64;

/// One of the pair table's tests (`renew_pairs`): whose, what stopped the ray (None: clear), how far the
/// character's eye is from the turret (m), and the character's muzzle bit as the test left it, for the log.
type Test = (Who, Option<Stop>, f32, bool);

/// The world's pair table, as it concerns one turret, renewed for a frame of `dt` s (FUN_00057a30): a
/// hostile character gets an entry when it is first seen (`Pair::insert`: untested and not due for 2.5 s or
/// more; `inserts` counts the frame's inserts for its stagger); each entry's time runs down by `dt`; an
/// entry due is tested, up to PAIRS_PER_UPDATE of them for each game frame (30 Hz) the frame covers, and its
/// time set to PAIR_INTERVAL plus a random fraction (`PAIR_STAGGER`) of n for the nth tested; a test casts
/// the ray (`sight`), from the character's head to the turret's muzzle `muzzle`, only if the character has
/// the turret at `origin` in reach, and sets the bit from it (else the bit stays); a clear ray also renews
/// the character's muzzle bit toward the turret's sphere centre `centre` (FUN_00057730 -> FUN_00057570:
/// `muzzle_to`, #540). An entry whose character has left is dropped. The game's pass also tests the entry
/// with the least time left when it tested nothing, and starts its scan of the table from a cursor: neither
/// is modelled here (an entry waits its time; the table is this turret's alone). `seed` is the random
/// stream; the tests made are returned.
#[allow(clippy::too_many_arguments)]
fn renew_pairs(pairs: &mut HashMap<Who, Pair>, units: &[&Player], team: i64, own: usize, origin: Vec3, muzzle: Vec3, centre: Vec3, dt: f32,
               inserts: &mut u32, seed: &mut u32, game: &Game) -> Vec<Test> {
    pairs.retain(|w, _| units.iter().any(|u| u.who() == *w));
    let ticks = (dt / shots::TICK).round().max(1.0) as usize;
    let mut tested = 0;
    let mut made = vec![];
    for u in units.iter().filter(|u| !u.dead && damage::hostile(u.team, team as u8)) {
        let e = pairs.entry(u.who()).or_insert_with(|| Pair::insert(&mut *inserts, &mut *seed));
        e.due -= dt;
        if e.due > 0.0 || tested >= PAIRS_PER_UPDATE * ticks {
            continue;
        }
        tested += 1;
        e.due = PAIR_INTERVAL + shots::random(seed) * tested as f32 * PAIR_STAGGER;
        if in_reach(u, own, origin) {
            let stop = sight(brain::ray_point(u), muzzle, own);
            e.ray = stop.is_none();
            if e.ray {
                e.muzzle = muzzle_to(u, units, own, centre, game);
            }
            made.push((u.who(), stop, eye(u).distance(origin), e.muzzle));
        }
    }
    made
}

/// The unit `who`, if it is in the world.
fn find<'a>(units: &[&'a Player], who: Option<Who>) -> Option<&'a Player> {
    who.and_then(|w| units.iter().find(|u| u.who() == w).copied())
}

/// The turrets' weapon, target, wanted angles and fire request for a frame (0x22a1f0's first half: see the
/// module notes, steps 1 to 3). A player's session on a turret has its own (play_turret_gun.rs `gunner`):
/// a turret with the AI off only has its target dropped here.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn drive(mut commands: Commands, time: Res<Time>, turrets: Res<Turrets>, settings: Res<AiSettings>, mut game: ResMut<GameData>,
         mut ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>, (mut images, mut materials): (ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
         (mut chance, mut bolt_state, mut voices): (ResMut<GameRandom>, ResMut<BoltState>, ResMut<weapon_voice::WeaponVoices>), mut player: ResMut<Player>,
         squad: Res<Squad>, mut list: Query<(Entity, &Turret, &TurretHinges, &Transform, &mut TurretAim, &mut TurretAi, &mut TurretWeapon, &Children)>,
         parts: Query<&ModelPart>, mut places: Local<HashMap<Who, Vec3>>) {
    let dt = frame_dt(&time);
    if paused() || dt <= 0.0 || list.is_empty() {
        return;
    }
    let now = player.sim_time;
    let log = std::env::var("BF_TURRET_LOG").is_ok();
    // each character's velocity (+0x710..: its displacement over the frame), which the weapon's lead reads; of whoever drives or flies, his
    // seat's
    let velocity: HashMap<Who, Vec3> = {
        let units = std::iter::once(&*player).chain(squad.0.iter());
        let here: HashMap<Who, Vec3> = units.map(|u| (u.who(), super::vehicles::met(u).at)).collect();
        let v = here.iter().filter_map(|(w, p)| places.get(w).map(|q| (*w, (*p - *q) / dt))).collect();
        *places = here;
        v
    };
    // the weapons' data once, for each type (the loop below needs the game's data mutably)
    let mut defs: HashMap<u32, Option<WeaponDef>> = HashMap::new();
    for (e, t, hinges, tr, aim, mut ai, mut w, children) in &mut list {
        if !t.alive || turret_control::gone(t) {
            continue;
        }
        let def = defs.entry(t.kind).or_insert_with(|| game.0.weapons.get(&t.kind).cloned()).clone();
        if !aim.ai {
            ai.off();
            continue;
        }
        if !ai.on {
            ai.resume(&w, def.as_ref(), t.object, now);
        }
        // 1. the weapon (FUN_0022ee30), a 30 Hz frame at a time, with the flag and the aim point the last
        // update left; none for a weapon whose shots the demo's turret code doesn't make (a bolt's or an
        // instant ray's it does; no turret's weapon has another bullet type, and the game itself makes
        // nothing of type 1)
        if let Some(def) = def.as_ref().filter(|d| turret_gun::makes_shots(d)) {
            let root = e;
            let part = |name: Option<u32>| name.and_then(|n| children.iter().find(|&c| parts.get(c).is_ok_and(|p| p.0 == n))).unwrap_or(root);
            let at = ai.aim.map(|(who, point)| AimAt { point, velocity: velocity.get(&who).copied().unwrap_or(Vec3::ZERO) });
            let mode = Mode { scoped: false, owner: None, human: false };
            turret_gun::fire_frames(&mut ai.gun, def, mode, at, dt, now, (t, *hinges, tr), &turrets, &part,
                                    (&mut commands, &mut game.0, ale.as_deref_mut(), &mut images, &mut materials, &mut chance, &mut bolt_state),
                                    &mut player, &mut voices, log);
            // (the accuracy's cap while nobody holds the weapon, and the record a take-over reads)
            ai.gun.hold_accuracy(w.cap);
            ai.gun.keep(&mut w, now);
        }
    }
    // 2. the target and the wanted angles (FUN_00229ae0) and 3. the fire request (the slew's, tested
    // here with the hinges as the slew will find them)
    let units: Vec<&Player> = std::iter::once(&*player).chain(squad.0.iter()).filter(|u| !u.absent && !u.stand_in).collect();
    // (the pair table's insert count, +0x1c: raised by each insert of the frame, all turrets', and zeroed
    // at the top of each pass, here)
    let mut inserts = 0u32;
    for (_, t, hinges, tr, mut aim, mut ai, _, _) in &mut list {
        if !t.alive || turret_control::gone(t) {
            continue;
        }
        let (Some(def), Some(ty), Some(limits)) = (defs.get(&t.kind).and_then(|d| d.as_ref()), game.0.turret_types.get(&t.kind), turrets.pitch_range(t)) else { continue };
        // (the fields are borrowed apart below)
        let ai = &mut *ai;
        let origin = tr.translation;
        let muzzle = turrets.muzzle(t, *hinges, tr, 0).map_or(origin, |m| m.0);
        // (the world's pair table, FUN_00057a30, is the world's and runs whoever runs the turret: a player's session
        // leaves its entries to be tested on, and the characters' turret pass reads them, #540; the AI's own steps
        // below wait for the AI bit. The muzzle corridor ends at the model's sphere, its origin without one)
        let centre = turrets.sphere(t, *hinges, tr).map_or(origin, |s| s.0);
        let tests = renew_pairs(&mut ai.pairs, &units, t.team, t.object, origin, muzzle, centre, dt, &mut inserts, &mut ai.seed, &game.0);
        if log {
            for (who, stop, d, line) in tests {
                let line = if line { "clear" } else { "blocked" };
                match stop {
                    None => println!("t {now:.2}: turret h_{:08x} tests its ray to {}: clear ({d:.1} m; its muzzle corridor to the turret {line})", t.name,
                                     who_name(who, &game.0)),
                    Some((at, by)) => println!("t {now:.2}: turret h_{:08x} tests its ray to {}: blocked {at:.2} m along by {} ({d:.1} m)", t.name, who_name(who, &game.0),
                                               by.map_or("the terrain".to_string(), |o| format!("object {o}"))),
                }
            }
        }
        if !aim.ai {
            continue;
        }
        ai.since_find += dt;
        ai.since_scan += dt;
        ai.request = false;
        let held = find(&units, ai.target);
        if ai.target.is_some() && held.is_none() {
            ai.target = None;
        }
        let keep = held.is_some_and(|u| !u.dead && skills::visibility(u) > MIN_VISIBILITY);
        if settings.enabled && (!keep || ai.since_find > HOLD_TIME) && ai.since_scan > RESCAN_AFTER {
            let best = units.iter().filter(|u| !u.dead && damage::hostile(u.team, t.team as u8) && skills::visibility(u) > MIN_VISIBILITY
                && ai.pairs.get(&u.who()).is_some_and(|p| p.ray))
                .filter_map(|u| within(missile::met_root(u) - origin, def.range, limits).map(|d2| (u.who(), d2)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let before = ai.target;
            match best {
                Some((who, d2)) => {
                    ai.target = Some(who);
                    ai.since_find = 0.0;
                    if log && before != Some(who) {
                        let note = if turret_gun::makes_shots(def) { String::new() } else {
                            format!("; its weapon, bullet-type {}, is neither a bolt nor an instant ray: it tracks and doesn't fire", def.shots.bullet_type)
                        };
                        println!("t {now:.2}: turret h_{:08x} takes {} as its target, {:.1} m away{note}", t.name, who_name(who, &game.0), d2.sqrt());
                    }
                }
                None => {
                    ai.target = None;
                    ai.since_scan = 0.0;
                    if log && before.is_some() {
                        println!("t {now:.2}: turret h_{:08x} finds no one to shoot at", t.name);
                    }
                }
            }
        }
        match find(&units, ai.target) {
            None => {
                ai.target = None;
                (aim.yaw, aim.pitch) = (0.0, 0.0);
            }
            Some(u) => {
                let local = tr.rotation.inverse() * (missile::met_root(u) - origin);
                let (yaw, pitch) = wanted(local, ty.elevation_offset);
                aim.yaw = yaw;
                aim.pitch = pitch;
                if pitch < limits.0 || pitch > limits.1 {
                    // outside the pitch limits: held to them, and the target dropped (0x229f9c: the handle
                    // only, neither timer, so the next frame's scan may take it again, as the game's does)
                    aim.pitch = pitch.max(limits.0).min(limits.1);
                    ai.target = None;
                    if log {
                        println!("t {now:.2}: turret h_{:08x} drops {}: its wanted pitch {:.1} degrees is outside {:.1}..{:.1}", t.name, who_name(u.who(), &game.0),
                                 pitch.to_degrees(), limits.0.to_degrees(), limits.1.to_degrees());
                    }
                }
            }
        }
        ai.request = requests(aim.yaw, aim.pitch, *hinges);
    }
}

/// The turrets' aim and fire flag, after the slew (0x22a1f0's second half: the module notes' steps 4 and
/// 5), and the watch rows (BF_TURRET_LOG=3).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn aim_fire(time: Res<Time>, turrets: Res<Turrets>, settings: Res<AiSettings>, game: Res<GameData>, player: Res<Player>, squad: Res<Squad>,
            ctl: Res<turret_control::TurretControl>, mut list: Query<(&Turret, &TurretHinges, &Transform, &TurretAim, &mut TurretAi)>) {
    let dt = frame_dt(&time);
    if paused() || dt <= 0.0 || list.is_empty() {
        return;
    }
    let now = player.sim_time;
    let units: Vec<&Player> = std::iter::once(&*player).chain(squad.0.iter()).filter(|u| !u.absent && !u.stand_in).collect();
    for (t, hinges, tr, aim, mut ai) in &mut list {
        if !t.alive || turret_control::gone(t) {
            continue;
        }
        if aim.ai {
            // the aim point, with the target's node as it is now
            let target = find(&units, ai.target);
            ai.aim = target.filter(|_| aimed(aim.yaw, aim.pitch, *hinges)).map(|u| (u.who(), missile::met_root(u)));
            // the request becomes the weapon's fire flag, for the next frame (0x22a30e)
            let fire = ai.request && target.is_some();
            if fire {
                ai.request = false;
            }
            ai.gun.set_fire(fire);
        }
        if settings.watch && now - ai.logged >= WATCH_EVERY - 1e-4 {
            ai.logged = now;
            let tfl = 1 | if aim.ai { 2 } else { 0 } | if ai.request { 4 } else { 0 };
            let def = game.0.weapons.get(&t.kind);
            // muzzle 0's aim: toward the aim point if the weapon has one, else along the barrel
            let dir = turrets.muzzle(t, *hinges, tr, 0).map(|(origin, barrel, _)| {
                let at = ai.aim.zip(def).and_then(|((_, point), d)| AimAt { point, velocity: Vec3::ZERO }.direction(origin, d));
                at.unwrap_or(barrel)
            });
            let (ayaw, apit) = dir.map_or((f32::NAN, f32::NAN), |d| (d.x.atan2(d.z).to_degrees(), d.y.clamp(-1.0, 1.0).asin().to_degrees()));
            // (the session's controller columns for the turret a player runs: Y's `ctlkt`, `rp` and `cnt`, #479)
            println!("t {now:.2}: turret h_{:08x} tfl {tfl:02x} team {} tgt {} jy {:.3} jp {:.3} wy {:.3} wp {:.3} ayaw {ayaw:.3} apit {apit:.3} muz {} cd {:.3} acc {:.2}{}",
                     t.name, t.team, ai.target.map_or("0".to_string(), |w| who_name(w, &game.0).replace(' ', "_")), hinges.yaw.to_degrees(), hinges.pitch.to_degrees(),
                     aim.yaw.to_degrees(), aim.pitch.to_degrees(), ai.gun.muzzle(), ai.gun.cooldown(), ai.gun.accuracy(),
                     super::turret_reprogram::watch_columns(&ctl, t.name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The quirk, on e05's numbers (spec480 §2.3): Tex's node 1.796 m below the turret's origin at 8.0 m
    /// reads 17.8 degrees (the true elevation 12.65), and at 15.0 m, 1.799 m below, 9.66 degrees (6.84):
    /// take20's wp 17.80 and take23's 9.66.
    #[test]
    fn the_angle_is_the_square_of_the_horizontal_part() {
        let (_, p8) = wanted(Vec3::new(0.0, -1.796, 8.0), 0.0);
        assert!((p8.to_degrees() - 17.8).abs() < 0.05, "{}", p8.to_degrees());
        let (_, p15) = wanted(Vec3::new(0.0, -1.799, 15.0), 0.0);
        assert!((p15.to_degrees() - 9.66).abs() < 0.05, "{}", p15.to_degrees());
        // (about 1.41 x the true elevation: 12.65 degrees reads 17.8)
        assert!((17.8 / (1.796f32 / 8.0).atan().to_degrees() - 1.41).abs() < 0.01);
        // (above: up is negative; the offset is added)
        let (_, up) = wanted(Vec3::new(0.0, 1.796, 8.0), 0.0);
        assert!((up + p8).abs() < 1e-6);
        assert!((wanted(Vec3::new(0.0, -1.796, 8.0), 0.1).1 - p8 - 0.1).abs() < 1e-6);
    }

    /// The yaw is atan2(x, z) in the turret's frame: Tex due -z of e05's turret, whose rest heading is
    /// -70.6 degrees, is 109.4 degrees round to the negative side (take20's wy -109.5), and Tex due +z of
    /// it (take23's) is 70.6 round to the positive side (wy +70.5).
    #[test]
    fn the_yaw_is_atan2_of_x_and_z() {
        let frame = Quat::from_rotation_y((-70.6f32).to_radians());
        let local = frame.inverse() * Vec3::new(0.0, 0.0, -8.0);
        assert!((wanted(local, 0.0).0.to_degrees() + 109.4).abs() < 0.01, "{}", wanted(local, 0.0).0.to_degrees());
        let local = frame.inverse() * Vec3::new(0.0, 0.0, 15.0);
        assert!((wanted(local, 0.0).0.to_degrees() - 70.6).abs() < 0.01);
    }

    /// The scan's reach in elevation (leads2 §7.2): the human turret's limits -0.34558..+0.40718 take a
    /// target about 16.6 degrees below (the quirk's 23.3) and, once held, drop one over 14.1 degrees above
    /// (its -19.8); take21's 41.8 degrees below (Tex 2.0 m out and 1.8 m below) is none.
    #[test]
    fn the_scan_reaches_to_the_quirks_limits() {
        let limits = (-0.34558, 0.40718);
        let at = |deg: f32, below: bool| {
            let d = Vec3::new(0.0, (if below { -1.0 } else { 1.0 }) * 8.0 * deg.to_radians().tan(), 8.0);
            within(d, 100.0, limits).is_some()
        };
        assert!(at(16.5, true) && !at(16.7, true));
        // (above, the scan takes it to 16.6 too; the wanted pitch's clamp drops it past 14.1)
        assert!(at(16.5, false));
        let up = |deg: f32| wanted(Vec3::new(0.0, 8.0 * deg.to_radians().tan(), 8.0), 0.0).1 >= limits.0;
        assert!(up(14.0) && !up(14.2));
        assert!(!within(Vec3::new(0.0, -1.8, 2.0), 100.0, limits).is_some(), "take21");
        // (the range: 98 m, the bullet's 100 less 2)
        assert!(within(Vec3::new(0.0, 0.0, 97.9), 100.0, limits).is_some() && within(Vec3::new(0.0, 0.0, 98.1), 100.0, limits).is_none());
    }

    /// The flap (0x229f9c, see the module notes): a target 15 degrees above the human turret is inside the scan's
    /// reach (its "angle" 21.1 degrees, unsigned, under the limit 23.3) but its wanted pitch, -21.1, is past the
    /// limit -19.8: the scan takes it and the update drops it, again each frame.
    #[test]
    fn a_target_between_the_scans_reach_and_the_pitchs_is_taken_and_dropped() {
        let limits = (-0.34558, 0.40718);
        let d = Vec3::new(0.0, 8.0 * 15f32.to_radians().tan(), 8.0);
        assert!(within(d, 100.0, limits).is_some());
        let (_, pitch) = wanted(d, 0.0);
        assert!(pitch < limits.0 && (pitch.to_degrees() + 21.1).abs() < 0.1, "{}", pitch.to_degrees());
    }

    /// The fire request needs the yaw error under 30 degrees and the pitch under 15, unwrapped and before the
    /// step: take20's first bolt came at -27.6 degrees (the frame before, at -30.3, none).
    #[test]
    fn the_fire_request_waits_for_30_degrees() {
        let hinge = |yaw: f32| TurretHinges { yaw: yaw.to_radians(), pitch: 0.0 };
        let wy = (-109.5f32).to_radians();
        // (30.3 degrees off: none; 27.6 off: the request, take20's first bolt; the pitch error 0.2 rad, 11.5 degrees)
        assert!(!requests(wy, 0.2, hinge(-79.2)));
        assert!(requests(wy, 0.2, hinge(-81.9)));
        // (the pitch's 15 degrees: 0.2618 rad)
        assert!(!requests(wy, 0.3, TurretHinges { yaw: wy, pitch: 0.0 }));
        assert!(requests(wy, 0.3, TurretHinges { yaw: wy, pitch: 0.05 }));
    }

    /// A new pair-table entry (FUN_00056e40): untested, and not due for 2.5 s or more; its stagger grows with
    /// the count of inserts in the frame (the first is due within 2.5 to 2.587 s, the nth within 2.5 to 2.5
    /// + n x 0.0867 s), and each insert raises the count.
    #[test]
    fn a_new_pair_is_untested_and_not_due_at_once() {
        let (mut inserts, mut seed) = (0u32, 12345u32);
        let first = Pair::insert(&mut inserts, &mut seed);
        assert!(!first.ray && inserts == 1);
        assert!(first.due >= PAIR_INTERVAL && first.due < PAIR_INTERVAL + PAIR_STAGGER, "{}", first.due);
        let mut latest = 0.0f32;
        for _ in 1..100 {
            let p = Pair::insert(&mut inserts, &mut seed);
            assert!(!p.ray && !p.muzzle && p.due >= PAIR_INTERVAL && p.due < PAIR_INTERVAL + inserts as f32 * PAIR_STAGGER, "{} at {inserts}", p.due);
            latest = latest.max(p.due);
        }
        assert_eq!(inserts, 100);
        // (a spread: the later ones reach past what the first could)
        assert!(latest > PAIR_INTERVAL + PAIR_STAGGER, "{latest}");
    }

    /// A turret a player has left has its pair entries made anew (0x22ad3d-0x22ad4f: FUN_00057140, then
    /// FUN_00056fe0): the entries, with their ray bits and times, are gone, and both timers are 0.
    #[test]
    fn a_turret_given_back_has_its_pairs_rebuilt() {
        let w = TurretWeapon::new(0.0);
        let mut ai = TurretAi::new(&w, None, 3, 0.0);
        ai.pairs.insert(Who::Squad(1), Pair { ray: true, muzzle: true, due: 1.0 });
        assert_eq!((ai.since_find, ai.since_scan), (TIMER_START, TIMER_START));
        ai.off();
        ai.resume(&w, None, 3, 5.0);
        assert!(ai.pairs.is_empty() && ai.on);
        assert_eq!((ai.since_find, ai.since_scan), (0.0, 0.0));
    }

    /// The aim test is signed: a yaw error of -66 degrees (take20 at its start) passes, +26 degrees (take23)
    /// doesn't, until it runs under 2.5.
    #[test]
    fn the_aim_test_is_signed() {
        let at = |yaw: f32, hinge: f32| aimed(yaw.to_radians(), 0.0, TurretHinges { yaw: hinge.to_radians(), pitch: 0.0 });
        assert!(at(-109.5, -43.0), "a large negative error passes");
        assert!(!at(70.5, 44.1), "a positive one of 26 degrees doesn't");
        assert!(at(70.5, 68.1) && !at(70.5, 67.9), "under 2.5");
        // (the pitch too: wanted 17.8 on a hinge at 0 doesn't)
        assert!(!aimed(0.0, 17.8f32.to_radians(), TurretHinges::default()));
        assert!(aimed(0.0, -5.0f32.to_radians(), TurretHinges::default()));
    }
}
