//! Hearing (#387, part E of #26; viewer/docs/brain/hearing.md): the noises a character makes and the brains
//! that hear them. Every function cited is in viewer/docs/code-map/ai.md ("AI") or weapons-and-projectiles.md;
//! the reading is todo/387-hearing/answers.md, the footage todo/387-hearing's takes (01-05, which spec.md measures,
//! and 06-21, which its notes.md, "Results of take06-take21", times by the app clock).
//! What a brain does with what it hears is #388's receiving half (play_alarm.rs: the queue, the draw,
//! GOAL_INVESTIGATE and INVESTIGATE_GUARD), which these events join.
//!
//!  - **A gun's round** (0x22de10, from the fire loop FUN_0022f2a0 at 0x22f437 in the block that runs when the
//!    burst counter is under 1 or the burst delay isn't 0: every round of a gun with a burst count of 1 or a
//!    delayed burst, once for a zero-delay burst, its last round; the demo's fire loop counts its rounds in the
//!    same block, play_shots.rs): EVT_SOUND_WEAPON_FIRE (48) with the holder as the event's contact, its radius
//!    the weapon's `noise-factor` (`gun`). take01-04: R 60.00 at each round of Tex's Saryl-45; take16: 5 rounds held
//!    over 3 s, 5 posts; take21: a Bower 20's zero-delay burst, one post at 70.
//!  - **Moving** (FUN_0001aeb0, from the AI update at 0x1b199 for every brain whose character is alive and has
//!    an own world point, and the off-update 0x1a30a for the character a player drives): the gait by the motion
//!    state (MT_DASH 1.0, a running state 0.8, a walking state 0.3, MT_CROUCH_WALK 0.15, anything else none),
//!    and a brain timer (brain+0x9a4) counted down only in such frames, started at 1.0 s by the brain's
//!    initialisation and at 0.5 s each time it runs out, when EVT_SOUND_QUIET_UNIDENTIFIED (52) is posted with
//!    the mover as its contact and the radius gait x `<footprint force>` x the skill's noise factor x 15
//!    (`movement`). take01 / 04 / 05: an Ugly's walk 4.5, its run 12, Tex's dash 15, every 0.50 s; take17 / 18: Tex
//!    2.25 crouch-walking, Hawk 1.8 / 6 and stealthed a quarter, Flint 3.6 / 12 (his force 0.8).
//!  - **A grenade's blast** (0x149704 -> FUN_0004d490): EVT_GRENADE_EXPLODED (9) to every living character
//!    within the explosion's `noise-factor` of the blast (50 on every grenade's explosion: the filter's test
//!    0x5df70, 3D, inclusive, the thrower left out), whose brain's handler (case 9, 0x3eaea), when its sensor calls
//!    the thrower hostile, re-posts EVT_SOUND_WEAPON_FIRE at 80 m with the thrower as its source and then queues the
//!    9 with the thrower as its contact; any other listener's case leaves without queuing it (`blast`; take19 / 20).
//!  - **The hearing rule** (FUN_0004d230, `deliver`): every other character of the world's lists with a sensor
//!    hears a noise of radius R when `d^2 x (h x 0.02)^2 < R^2` (`heard`): d 3D between the two node positions
//!    (the hips: the source's, not the muzzle's), h the listener's hearing value (the placement's `hearing` when
//!    its flag is set, else the type's `hearing-range`: `Sensor::hearing`), strict, so a larger h hears less far
//!    and h = 0 hears everything (takes 02 / 03 settle the direction). Before the distance the team test (the
//!    source's side against the listener's): a footstep (52) reaches hostile listeners only; a shot (48) reaches
//!    a listener its shooter's side isn't hostile to only when the shooter's brain has a target, and then the
//!    event itself is changed (FUN_00012250, FUN_00022ca0): its contact becomes the shooter's target, **for that
//!    listener and every one after it in the walk**, hostile ones included (the walk's order is the world's two
//!    lists', +0x68 then +0x74, not traced: the demo's is its character list). So a friend's shot names its
//!    target. Delivery is immediate and whatever the listener's brain mode (take02 / 03's frozen listeners got
//!    it); the brain's own gates decide (a frozen one drops it, as a held character's here: `alarm::run`'s
//!    STALE).
//!  - **What a brain does with it**: play_alarm.rs. `default` (via h_ff1e6600) answers 48 at 13 with
//!    GOAL_INVESTIGATE and the quick goal QG_RESET_CAUTIOUS_IDLE_TIMER, 52 at 9 with INVESTIGATE_GUARD, both
//!    one-shots; the guards' h_e1cd5297 both with INVESTIGATE_GUARD. GOAL_INVESTIGATE's start refuses a point
//!    outside the home area (take01's shot 21.5 m from the leash centre changed nothing; take14: Tex's own point
//!    9.9 m off refused, 7.8 taken), INVESTIGATE_GUARD's has no such test (take05's footstep turned the Ugly,
//!    take15's from a point outside it too). The fight's 18, PATH_TOWARD_HOME's 20.19 and GOAL_ALERT's 26 outrank
//!    both: a brain fighting or walking back takes none. A heard shot at its queue's front makes it ask the line
//!    e36f9a08 (take07-09: one bark at the delivery). The turn the goals begin with is the aim frame's
//!    (play_alarm.rs `update`, take08-12: 1.18-1.29 s for 161-173 degrees), INVESTIGATE_CLOSE's route then run
//!    (take08: 1.70 s, done 2.2 m short of the point) and the base goal resumed where it stands.
//!
//! Not here: a missile's blast (FUN_0004d490 at 75 m: play_missile.rs), an AI thrower's grenade (the demo's grenade
//! doesn't know its thrower, only its side: those that would answer it are the squad's, which have no brain
//! here), EVT_USER0's GOAL_PURSUE the grenade's event spawns (take20's Ugly pursued Tex: the demo strikes it out and
//! the thrower, a contact now, is fought), the cautious idle the quick goal starts (char+0x578, 20 s of the motion
//! set's `cautious-idle`: the demo's enemies stand in their default motion), and 47, 49, 50 and 51, which nothing
//! in the game posts (answers §8).
//!
//! Test hooks: `BF_HEARING_LOG=1` (each shot's noise and each noise that reaches a brain: the source, the event,
//! R, who heard it and who didn't, with the distance and its limit R x 50 / h; `=2` every noise, the footsteps
//! nobody heard included); `BF_TEST_HEARING=<name>,<h>[;...]` (the level character whose brain is named `name`,
//! contains, any case, hears with h from then on: the takes' sensor edit, flag +6 and +0x28);
//! `BF_TEST_VISION=<name>,<m>[;...]` (its sight distance set to m: the blind Ugly of the S2 takes). The module
//! adds no system: its posts are made in the characters' step, its delivery and its hooks run inside play.rs
//! `update_player`, as play_alarm.rs's do, and a grenade's re-post is delivered from `blast`, called in
//! `fly_grenades` (ordered after `update_player`), so the schedule keeps its order (#240).

use bf_viewer::bf::weapon::WeaponDef;

use super::alarm::Subject;
use super::*;

/// EVT_SOUND_WEAPON_FIRE (48, kind 0x30, the EVT_ name table 0x3bdb9c): a gun's round (0x22de5d) and a hostile
/// grenade's re-post (0x3eb6b).
pub const EVT_SOUND_WEAPON_FIRE: i64 = 48;
/// EVT_SOUND_QUIET_UNIDENTIFIED (52, kind 0x34): a character moving (0x1af8b).
pub const EVT_SOUND_QUIET_UNIDENTIFIED: i64 = 52;
/// EVT_GRENADE_EXPLODED (9): a blast's event (FUN_0004d490: FUN_00012320(9) with the grenade as its contact).
pub const EVT_GRENADE_EXPLODED: i64 = 9;
/// The hearing rule's factor on the listener's hearing value (FUN_0004d230: 0.02, a double at the compare):
/// d^2 x (h x 0.02)^2 < R^2, so h = 50 hears a noise as far as its radius.
const HEARING_SCALE: f32 = 0.02;
/// FUN_0001aeb0's gait factors by the motion state (char+0x1f8): MT_DASH 1.0 (0x1aec3-0x1aec8), a running
/// state (FUN_00126a40: MT_BACKPEDAL 3, MOVE_LEFT 26, MOVE_LEFT_BACK 27, MOVE_RIGHT 30, MOVE_RIGHT_BACK 31,
/// RUN 34) 0.8 (0x1aedd), a walking state (FUN_00126b40: MT_BACKSTEP 4, the four MOVE_*_SLOW 28 / 29 / 32 /
/// 33, WALK 47) 0.3 (0x1aef2), MT_CROUCH_WALK 0.15 (0x1aefc-0x1af05).
const GAIT_DASH: f32 = 1.0;
const GAIT_RUN: f32 = 0.8;
const GAIT_WALK: f32 = 0.3;
const GAIT_CROUCH_WALK: f32 = 0.15;
/// The running motion states FUN_00126a40 is true for, and the walking ones of FUN_00126b40 (#331, the code
/// map's FUN_00020ad0 row).
const RUNNING: [i64; 6] = [3, 26, 27, 30, 31, 34];
const WALKING: [i64; 6] = [4, 28, 29, 32, 33, 47];
/// MT_MOVE_LEFT (26), MT_MOVE_LEFT_BACK (27), MT_MOVE_RIGHT (30), MT_MOVE_RIGHT_BACK (31): the running side
/// steps (the MT_ name table 0x3bfdac).
const MT_MOVE_LEFT: i64 = 26;
const MT_MOVE_LEFT_BACK: i64 = 27;
const MT_MOVE_RIGHT: i64 = 30;
const MT_MOVE_RIGHT_BACK: i64 = 31;
/// FUN_0001aeb0's 15.0 (0x3a500c): the movement noise's radius at a gait, force and skill factor of 1.
const STEP_NOISE: f32 = 15.0;
/// The movement noise's timer: restarted at 0.5 s each time it runs out (0x3f000000, 0x1af3f-0x1af53; take01's
/// posts every 495-552 ms of the app clock, median 505), started at 1.0 s by the brain's initialisation
/// (FUN_00016ff0, 0x1713a-0x17152).
const STEP_EVERY: f32 = 0.5;
const STEP_FIRST: f32 = 1.0;
/// The handler's grenade case re-posts EVT_SOUND_WEAPON_FIRE at this radius (m): 0x42a00000 pushed at 0x3eb79.
const GRENADE_HEARD: f32 = 80.0;

/// A noise posted this frame (FUN_0004d230's arguments): the event (48 or 52) and its radius (m), its source
/// (the event's contact: the shooter, the mover, a grenade's thrower) and the source's side, the source's
/// brain's target when it posted (the contact a non-hostile listener gets instead, FUN_00012250), and for the
/// log what made it and when (the source's clock). `at` is where it is heard from when that isn't the
/// source's node position: the driver's seat for a hummer's engine (#558, `engine`), the body being parked
/// beside the hummer; None for every noise the game makes.
#[derive(Clone, Debug)]
pub struct Noise {
    event: i64,
    radius: f32,
    from: Who,
    team: u8,
    target: Option<Who>,
    why: String,
    time: f32,
    at: Option<Vec3>,
}

/// A character's hearing state (`Goals::hearing`): the noises it posted this frame, for `deliver`, and its
/// movement noise's timer (brain+0x9a4, the brain timer class at vtable 0x3a4024: the seconds left).
#[derive(Clone, Debug)]
pub struct State {
    out: Vec<Noise>,
    timer: f32,
}

impl Default for State {
    /// No noise yet; the timer at STEP_FIRST, as the brain's initialisation starts it.
    fn default() -> State {
        State { out: vec![], timer: STEP_FIRST }
    }
}

/// BF_HEARING_LOG's level: 0 off, 1 the shots and the noises that reach a brain, 2 every noise.
fn log_level() -> u8 {
    static LEVEL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| std::env::var("BF_HEARING_LOG").ok().map_or(0, |v| v.trim().parse().unwrap_or(1)))
}

/// The hearing rule (FUN_0004d230's compare): a listener with hearing value `hearing` at the squared distance
/// `d2` hears a noise of radius `radius` when d^2 x (h x 0.02)^2 < R^2, strictly (a radius of 0 is never heard;
/// a hearing value of 0 hears everything else).
pub fn heard(d2: f32, hearing: f32, radius: f32) -> bool {
    let k = hearing * HEARING_SCALE;
    d2 * k * k < radius * radius
}

/// How far a listener with hearing value `hearing` hears a noise of radius `radius` (m: R x 50 / h), for the
/// log; infinite at h 0.
fn limit(hearing: f32, radius: f32) -> f32 {
    if hearing > 0.0 { radius / (hearing * HEARING_SCALE) } else { f32::INFINITY }
}

/// A character's name for the log: its brain's (as BF_BRAIN_LOG names it), else the demo's.
fn name_of(u: &Player) -> String {
    u.brain.as_ref().map_or_else(|| unit_name(u), |b| b.label().to_string())
}

/// The event's name for the log.
fn event_name(event: i64) -> &'static str {
    match event {
        EVT_SOUND_WEAPON_FIRE => "EVT_SOUND_WEAPON_FIRE (48)",
        _ => "EVT_SOUND_QUIET_UNIDENTIFIED (52)",
    }
}

/// `m` posts `event` at `radius` (see `Noise`), its brain's target taken now, heard from its own node
/// position (`at` None).
fn post(m: &mut Player, event: i64, radius: f32, why: String) {
    let target = brain::target(m);
    m.goals.hearing.out.push(Noise { event, radius, from: m.who(), team: m.team, target, why, time: m.sim_time, at: None });
}

/// The engine of the hummer `m` drives (#558, play_vehicle_ai.rs `watch`, every 0.5 s while it moves): **the
/// demo's own**, the game having no vehicle. EVT_SOUND_QUIET_UNIDENTIFIED at `radius`, the movement noise's event
/// (FUN_0001aeb0's), `m` its contact, heard from `at` (his seat in the hummer) rather than from his body, which is
/// parked beside it; delivered by the hearing rule as any other (`deliver`: the hostile listeners alone).
pub fn engine(m: &mut Player, at: Vec3, radius: f32, why: String) {
    let target = brain::target(m);
    m.goals.hearing.out.push(Noise { event: EVT_SOUND_QUIET_UNIDENTIFIED, radius, from: m.who(), team: m.team, target, why, time: m.sim_time,
                                     at: Some(at) });
}

/// A round of `def` left `m`'s gun (play.rs's fire loop, once per round it counts: the block of FUN_0022f2a0 that
/// calls 0x22de10): EVT_SOUND_WEAPON_FIRE at the weapon's `noise-factor`, `m` its contact.
pub fn gun(m: &mut Player, def: &WeaponDef) {
    post(m, EVT_SOUND_WEAPON_FIRE, def.noise_factor, format!("a round of its {}", def.label));
}

/// FUN_0001aeb0's gait for `u`'s motion state this frame (char+0x1f8): the factor and the motion (MT_) for the
/// log, None for a state that makes no noise (standing, crouched still, a jump, a dodge, a dive, a hit reaction,
/// dead). The motion is the demo's stand-in for the state: a crouched move is MT_CROUCH_WALK; a
/// brain's walk the motion its drive asks (play_goals.rs `go`: MT_WALK, MT_RUN, MT_DASH, the backing-off and
/// side motions of the fallback's pick); anyone else's its gait (`Gait`: the walk and the aimed side steps walk,
/// the run, the run back and an AI member's side runs run, the sprint is the dash).
fn gait(u: &Player) -> Option<(f32, i64)> {
    if u.dead || enemies::reacting(u) || u.enemy.motion.is_some_and(|p| p.once) {
        return None;
    }
    let moving = u.enemy.drive.is_some_and(|d| d.goal.is_some()) || u.gait != Gait::Idle;
    let mt = match u.action {
        Action::Crouching | Action::Crouched | Action::Rising if moving => enemies::MT_CROUCH_WALK,
        Action::None => match (u.enemy.drive, u.gait) {
            (Some(d), _) => d.mt,
            (None, Gait::Idle) => return None,
            (None, Gait::Walk) => enemies::MT_WALK,
            (None, Gait::Run) => enemies::MT_RUN,
            (None, Gait::Sprint) => enemies::MT_DASH,
            (None, Gait::WalkBack) => enemies::MT_BACKSTEP,
            (None, Gait::RunBack) => enemies::MT_BACKPEDAL,
            (None, Gait::Side { left, back }) => match (left, back) {
                (true, false) => enemies::MT_MOVE_LEFT_SLOW,
                (true, true) => enemies::MT_MOVE_LEFT_BACK_SLOW,
                (false, false) => enemies::MT_MOVE_RIGHT_SLOW,
                (false, true) => enemies::MT_MOVE_RIGHT_BACK_SLOW,
            },
            (None, Gait::SideRun { left, back }) => match (left, back) {
                (true, false) => MT_MOVE_LEFT,
                (true, true) => MT_MOVE_LEFT_BACK,
                (false, false) => MT_MOVE_RIGHT,
                (false, true) => MT_MOVE_RIGHT_BACK,
            },
        },
        _ => return None,
    };
    let factor = if mt == enemies::MT_DASH {
        GAIT_DASH
    } else if RUNNING.contains(&mt) {
        GAIT_RUN
    } else if WALKING.contains(&mt) {
        GAIT_WALK
    } else if mt == enemies::MT_CROUCH_WALK {
        GAIT_CROUCH_WALK
    } else {
        return None;
    };
    Some((factor, mt))
}

/// One frame of `m`'s movement noise (FUN_0001aeb0, `dt` the step's time): in a frame whose motion state moves
/// (`gait`) the timer is counted down; once it has run out it starts again at STEP_EVERY and `m` posts
/// EVT_SOUND_QUIET_UNIDENTIFIED at gait x `<footprint force>` x the skill's noise factor (Hawk's quarter
/// stealthed, `skills::noise`) x 15. A frame without a moving motion leaves the timer as it is, so a move never
/// posts in its first frame: the first post comes when what was left of the last 0.5 s has run out. Run after
/// the character's step (play.rs `update_player`) for the controlled character and every other with an own
/// world point (the AI update's gate, char+0x24c) not held by a script (its brain off).
pub fn movement(m: &mut Player, dt: f32) {
    if m.router.own.point.is_none() {
        return;
    }
    let Some((factor, mt)) = gait(m) else { return };
    let st = &mut m.goals.hearing;
    st.timer = (st.timer - dt).max(0.0);
    if st.timer > 0.0 {
        return;
    }
    st.timer = STEP_EVERY;
    let (noise, force) = (skills::noise(m), m.sensor.footprint);
    let radius = factor * force * noise * STEP_NOISE;
    post(m, EVT_SOUND_QUIET_UNIDENTIFIED, radius,
         format!("moving ({}: gait {factor} x footprint force {force} x skill {noise} x 15)", enemies::mt_name(mt)));
}

/// A grenade `thrower` threw went off at `at` (play_grenade.rs, the controlled character's: the demo's grenade
/// knows no other thrower): FUN_0004d490's EVT_GRENADE_EXPLODED to every living character but the thrower whose
/// node position is within `radius` (the explosion's `noise-factor`) of the blast, 3D and inclusive (the
/// filter's test 0x5df70; take19 / take20's Energy grenade reached a listener 50.2 m off, not one 56.2 m off), and
/// the handler's case 9 (0x3eaea) of each brain among them (a level character's, not following, not held by a
/// script: a frozen one does nothing, take19). The case leaves at once, queuing nothing, unless the event's
/// projectile gives a thrower (FUN_00043190, which also refuses a projectile whose type's +0x164 is 8: a grenade
/// kind not identified, not modelled) whom the listener's sensor calls hostile (0x3eaf5, 0x3eb21, 0x3eb2d and
/// 0x3eb54 all jump to 0x3e2ad, past the queue's call at 0x3e2a7). For such a brain the event's contact becomes
/// the thrower (FUN_00012250 at 0x3eb5e) and EVT_SOUND_WEAPON_FIRE goes out at GRENADE_HEARD m with the thrower as
/// its source, through the hearing rule at once (FUN_0004d230 -> FUN_0004b8f0 calls each listener's handler, so
/// the brain's own 48 is queued, and asks its line as the queue's front, before its 9: take20's one bark at the
/// delivery; take20's re-post also reached listeners 56-67 m off that the blast itself didn't), once for each such
/// brain; then the 9 joins its queue (0x3e2a7, `alarm::hear`). `default`'s entry for it (16.5, over the re-post's
/// 13) takes ADD OBJ TO CONTACTS, the thrower, and spawns EVT_USER0 ("pursue contact", GOAL_PURSUE at 17) and
/// RETURN_HOME: take20's Ugly drew PURSUE toward Tex, not INVESTIGATE (the demo runs no PURSUE of a goal's
/// drawing: the contact learned makes the brain fight, whose pursuit is play_goals.rs's). `label` names the
/// grenade for the log.
pub fn blast(thrower: &mut Player, squad: &mut [Player], at: Vec3, radius: f32, label: &str) {
    let level = log_level();
    let (who, team, target, now) = (thrower.who(), thrower.team, brain::target(thrower), thrower.sim_time);
    let from = missile::root_point(thrower);
    let hips: Vec<Vec3> = squad.iter().map(missile::root_point).collect();
    // (the brains whose case 9 re-posts and queues: hostile to the thrower; the others' leaves at once)
    let posters: Vec<(usize, f32)> = squad.iter().enumerate().filter_map(|(i, u)| {
        let d = hips[i].distance(at);
        let takes = u.brain.as_ref().is_some_and(|b| !b.follows()) && !u.held && u.script_walk.is_empty();
        (!u.dead && !u.absent && u.who() != who && d <= radius && takes && damage::hostile(u.team, team)).then_some((i, d))
    }).collect();
    let source = if level > 0 { unit_name(thrower) } else { String::new() };
    if level > 0 {
        let names: Vec<String> = posters.iter().map(|&(i, d)| format!("{} {d:.1} m", name_of(&squad[i]))).collect();
        println!("t={now:.2} hearing: {label} goes off at ({:.1}, {:.1}, {:.1}): EVT_GRENADE_EXPLODED (9) within {radius} m; {}", at.x, at.y, at.z,
                 if names.is_empty() { "no brain hostile to its thrower took it: no re-post".to_string() }
                 else { format!("re-posted as EVT_SOUND_WEAPON_FIRE at {GRENADE_HEARD} m from its thrower, then queued, by {}", names.join(", ")) });
    }
    for (i, d) in posters {
        // the re-post first, delivered at once (the poster's own 48 among them), then the poster's own 9
        let why = if level > 0 { format!("its {label}'s blast, re-posted by {} {d:.1} m", name_of(&squad[i])) } else { String::new() };
        let n = Noise { event: EVT_SOUND_WEAPON_FIRE, radius: GRENADE_HEARD, from: who, team, target, why, time: now, at: None };
        deliver_one(&n, from, &source, squad, &hips, level);
        alarm::hear(&mut squad[i], EVT_GRENADE_EXPLODED, Subject::Contact(who), who);
    }
}

/// The noises of the frame (the controlled character's and the rest's) taken to their listeners by the hearing
/// rule (`deliver_one`), each from its source's node position (the hips, `missile::root_point`, as they stand at
/// the frame's end), or from the point it was posted with (`Noise::at`: a hummer's engine, `engine`). Run once a
/// frame at the end of play.rs `update_player`, after `alarm::deliver`.
pub fn deliver(player: &mut Player, squad: &mut [Player]) {
    let _part = frame_parts::Part::Senses.time();
    let mut noises = std::mem::take(&mut player.goals.hearing.out);
    for u in squad.iter_mut() {
        noises.append(&mut u.goals.hearing.out);
    }
    if noises.is_empty() {
        return;
    }
    let level = log_level();
    let me = (player.who(), missile::root_point(player));
    let hips: Vec<Vec3> = squad.iter().map(missile::root_point).collect();
    for n in noises {
        let (at, source) = if n.from == me.0 {
            (n.at.unwrap_or(me.1), if level > 0 { unit_name(player) } else { String::new() })
        } else {
            let Some(i) = squad.iter().position(|u| u.who() == n.from) else { continue };
            (n.at.unwrap_or(hips[i]), if level > 0 { name_of(&squad[i]) } else { String::new() })
        };
        deliver_one(&n, at, &source, squad, &hips, level);
    }
}

/// One noise `n` from `at` (its source's node position; `source` its name for the log) taken to the listeners by
/// the hearing rule (FUN_0004d230, see the module notes): every other character of `squad` alive and in the world,
/// in the list's order (`hips` their node positions); the team test; the distance against the listener's hearing
/// value (`heard`). A listener that hears it gets the event in its brain's inbox (`alarm::hear`), taken at its next
/// step; one held by a script (its brain off, as a frozen one, whose handler drops the event: take06) and one
/// without a brain that takes events (the controlled character, whose brain idles under a player and isn't in
/// `squad`, the squad's AI and the test map's NPCs, which have none here, a follower) hears it and nothing comes of
/// it. Logged under BF_HEARING_LOG (`level`), its strings made only then.
fn deliver_one(n: &Noise, at: Vec3, source: &str, squad: &mut [Player], hips: &[Vec3], level: u8) {
    // (the event's contact: the source, until a friend of a shooter with a target changes it in place)
    let mut subject = Subject::Contact(n.from);
    let (mut told, mut missed) = (vec![], vec![]);
    for (i, r) in squad.iter_mut().enumerate() {
        if r.who() == n.from || r.dead || r.absent {
            continue;
        }
        let d2 = hips[i].distance_squared(at);
        let far = limit(r.sensor.hearing, n.radius);
        if !damage::hostile(n.team, r.team) {
            if n.event == EVT_SOUND_QUIET_UNIDENTIFIED {
                continue;
            }
            let Some(target) = n.target else {
                if level > 0 && d2.sqrt() < far {
                    missed.push(format!("{} {:.1} m (a friend: its shooter has no target)", name_of(r), d2.sqrt()));
                }
                continue;
            };
            subject = Subject::Contact(target);
        }
        if !heard(d2, r.sensor.hearing, n.radius) {
            if level > 0 && d2.sqrt() <= 2.0 * far {
                missed.push(format!("{} {:.1} m (beyond {far:.1})", name_of(r), d2.sqrt()));
            }
            continue;
        }
        let takes = r.brain.as_ref().is_some_and(|b| !b.follows());
        if takes && !r.held && r.script_walk.is_empty() {
            alarm::hear(r, n.event, subject, n.from);
            if level > 0 {
                told.push(format!("{} {:.1} m (within {far:.1}){}", name_of(r), d2.sqrt(),
                                  if subject == Subject::Contact(n.from) { String::new() } else { format!(", about {subject:?}") }));
            }
        } else if level > 0 {
            missed.push(format!("{} {:.1} m (heard; {})", name_of(r), d2.sqrt(), if takes { "held by a script: its brain drops it" } else { "no brain to take it" }));
        }
    }
    if level >= 2 || (level == 1 && (n.event == EVT_SOUND_WEAPON_FIRE || !told.is_empty())) {
        println!("t={:.2} hearing: {:?} ({source}), {}: {} R {:.2} from ({:.1}, {:.1}, {:.1}): heard by {}{}", n.time, n.from, n.why, event_name(n.event), n.radius,
                 at.x, at.y, at.z, if told.is_empty() { "no brain".to_string() } else { told.join(", ") },
                 if missed.is_empty() { String::new() } else { format!("; not: {}", missed.join(", ")) });
    }
}

/// One BF_TEST_HEARING / BF_TEST_VISION entry: whose brain (its name, any case) and the value. BF_TEST_REACH (play_hide.rs) reads
/// its entries the same way.
pub struct Setting {
    pub name: String,
    pub value: f32,
}

/// The entries of a `<name>,<value>[;...]` hook.
pub fn settings(key: &str) -> Vec<Setting> {
    let Ok(v) = std::env::var(key) else { return vec![] };
    v.split(';').map(str::trim).filter(|e| !e.is_empty()).filter_map(|e| {
        let (name, value) = e.split_once(',')?;
        Some(Setting { name: name.trim().to_ascii_lowercase(), value: value.trim().parse().ok()? })
    }).collect()
}

/// The lines the test hooks have logged (each once).
static HOOK_LOGGED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// BF_TEST_HEARING=<name>,<h>[;...] and BF_TEST_VISION=<name>,<m>[;...]: every frame, the level character whose
/// brain is named `name` (contains, any case, as BF_BRAIN_LOG names it) hears with the value h (the takes'
/// edit of its sensor: the flag byte +6 set and +0x28 = h, todo/387-hearing take02) or sees m far (the sensor's
/// vision distance: the S2 takes' blind Ugly), whatever its spawn set. Logged once each. Run at the start of
/// play.rs `update_player`, before the characters step (a function, not a system of its own, so the schedule
/// keeps the order it had without the module: #240's captures).
pub fn test_hooks(squad: &mut [Player]) {
    static CACHE: std::sync::OnceLock<(Vec<Setting>, Vec<Setting>)> = std::sync::OnceLock::new();
    let (hear, see) = CACHE.get_or_init(|| (settings("BF_TEST_HEARING"), settings("BF_TEST_VISION")));
    if hear.is_empty() && see.is_empty() {
        return;
    }
    let Ok(mut logged) = HOOK_LOGGED.lock() else { return };
    for u in squad.iter_mut().filter(|u| !u.dead) {
        let Some(label) = u.brain.as_ref().map(|b| b.label().to_ascii_lowercase()) else { continue };
        for (list, sees) in [(hear, false), (see, true)] {
            for s in list.iter().filter(|s| label.contains(&s.name)) {
                if sees {
                    u.sensor.vision = s.value;
                } else {
                    u.sensor.hearing = s.value;
                }
                let line = format!("BF_TEST_{}: {label} {} {}", if sees { "VISION" } else { "HEARING" }, if sees { "sees" } else { "hears with" }, s.value);
                if !logged.contains(&line) {
                    println!("t {:.2}: {line}", u.sim_time);
                    logged.push(line);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rule and its direction, against take02 / take03 (spec §3.2): R 60 from Tex's Saryl-45; h 50 heard at
    /// 55.3 m (58.5 m in 3D), not at 63.8 m; h 100 heard at 19.9, not at 39.8; h 25 heard at 79.8 m; take05's
    /// dash (R 15) heard at 10.4 m, not at 15.23.
    #[test]
    fn the_takes_hearing_brackets() {
        let at = |d: f32| d * d;
        assert!(heard(at(55.3), 50.0, 60.0) && heard(at(58.5), 50.0, 60.0));
        assert!(!heard(at(63.8), 50.0, 60.0));
        assert!(heard(at(19.9), 100.0, 60.0) && !heard(at(39.8), 100.0, 60.0));
        assert!(heard(at(79.8), 25.0, 60.0));
        assert!(heard(at(10.4), 50.0, 15.0) && !heard(at(15.23), 50.0, 15.0));
        assert!(!heard(at(70.0), 50.0, 60.0), "the Molotov Mutant at 70 m");
    }

    /// The compare is strict, squared, and its edges: exactly at R x 50 / h is not heard; h 0 hears everything
    /// but a radius of 0, which nothing hears.
    #[test]
    fn the_rule_is_strict() {
        assert!(!heard(60.0 * 60.0, 50.0, 60.0));
        assert!(heard(59.99 * 59.99, 50.0, 60.0));
        assert!(heard(1.0e6, 0.0, 1.0));
        assert!(!heard(0.0, 50.0, 0.0));
        assert!((limit(25.0, 60.0) - 120.0).abs() < 1e-3 && (limit(100.0, 60.0) - 30.0).abs() < 1e-3);
    }

    /// A grenade's blast (`blast`: FUN_0004d490 and the brain handler's case 9, 0x3eaea; take19 / take20): a brain
    /// hostile to the thrower within the blast's radius re-posts it as the thrower's gunfire and then queues the 9,
    /// so its own 48 waits before its 9 (FUN_0004d230 -> FUN_0004b8f0 at once, the queue's call at 0x3e2a7 after:
    /// take20's one bark at the delivery); a friend of the thrower within it queues nothing (0x3eb54 jumps past the
    /// queue); one held by a script gets neither (take19's frozen listeners re-posted nothing, take06's took
    /// nothing); a hostile one beyond the blast but within the re-post's 80 m of the thrower hears the 48 only
    /// (take20's listeners 56-67 m off).
    #[test]
    fn a_blast_is_queued_by_its_hostile_brains_after_their_own_re_post() {
        let mut tex = Player::new(3);
        let unit = |c: usize, x: f32, team: u8| {
            let mut u = Player::new(c);
            u.position = Vec3::new(x, 0.0, 0.0);
            u.team = team;
            u.sensor.hearing = 50.0;
            u.brain = Some(brain::Brain::bare(false));
            u
        };
        // (the blast 5 m from Tex: an enemy 3 m from it, a friend 4 m, a held enemy 6 m, an enemy 60 m off and 65 m
        // from Tex)
        let mut squad = [unit(0, 8.0, 1), unit(1, 9.0, 0), unit(2, 11.0, 1), unit(4, 65.0, 1)];
        squad[2].held = true;
        blast(&mut tex, &mut squad, Vec3::new(5.0, 0.0, 0.0), 50.0, "Energy");
        let tex_is = Subject::Contact(tex.who());
        assert_eq!(alarm::waiting(&squad[0]), [(EVT_SOUND_WEAPON_FIRE, tex_is), (EVT_GRENADE_EXPLODED, tex_is)], "its own 48, then its 9");
        assert!(alarm::waiting(&squad[1]).is_empty(), "a friend of the thrower: no 9, and his shot names no target");
        assert!(alarm::waiting(&squad[2]).is_empty(), "held by a script");
        assert_eq!(alarm::waiting(&squad[3]), [(EVT_SOUND_WEAPON_FIRE, tex_is)], "beyond the blast, within the re-post");
    }

    /// The hearing rule hands a script-held brain nothing (its brain is off and its handler drops the event: take06's
    /// frozen Ugly got the shot and did nothing), nor a follower's or a brainless character's; a free brain within
    /// reach gets the shot.
    #[test]
    fn a_held_brain_hears_nothing() {
        let mut tex = Player::new(3);
        let unit = |c: usize, has: Option<bool>| {
            let mut u = Player::new(c);
            u.position = Vec3::new(5.0, 0.0, 0.0);
            u.team = 1;
            u.sensor.hearing = 50.0;
            u.brain = has.map(brain::Brain::bare);
            u
        };
        let mut squad = [unit(0, Some(false)), unit(1, Some(false)), unit(2, Some(true)), unit(4, None)];
        squad[1].held = true;
        tex.goals.hearing.out.push(Noise { event: EVT_SOUND_WEAPON_FIRE, radius: 60.0, from: tex.who(), team: 0, target: None, why: String::new(), time: 0.0, at: None });
        deliver(&mut tex, &mut squad);
        assert_eq!(alarm::waiting(&squad[0]), [(EVT_SOUND_WEAPON_FIRE, Subject::Contact(tex.who()))]);
        for u in &squad[1..] {
            assert!(alarm::waiting(u).is_empty());
        }
    }

    /// #558: a hummer's engine (`engine`, play_vehicle_ai.rs) is heard from the point it is posted at, the driver's seat, not
    /// from the poster's hips (his body parked beside the hummer): a hostile brain 10 m from the seat and 50 m from the body
    /// hears a 15 m noise (hearing 50: heard within 15 m), a friend beside it doesn't (EVT_SOUND_QUIET_UNIDENTIFIED reaches
    /// hostile listeners only), and the same noise from the body's hips isn't heard.
    #[test]
    fn an_engine_is_heard_from_the_seat() {
        let mut tex = Player::new(3);
        tex.position = Vec3::new(-40.0, 0.0, 0.0);
        let unit = |c: usize, team: u8| {
            let mut u = Player::new(c);
            u.position = Vec3::new(10.0, 0.0, 0.0);
            u.team = team;
            u.sensor.hearing = 50.0;
            u.brain = Some(brain::Brain::bare(false));
            u
        };
        let mut squad = [unit(0, 1), unit(1, 0)];
        engine(&mut tex, Vec3::ZERO, 15.0, String::new());
        deliver(&mut tex, &mut squad);
        assert_eq!(alarm::waiting(&squad[0]), [(EVT_SOUND_QUIET_UNIDENTIFIED, Subject::Contact(tex.who()))]);
        assert!(alarm::waiting(&squad[1]).is_empty(), "a friend");
        let mut squad = [unit(0, 1)];
        tex.goals.hearing.out.push(Noise { event: EVT_SOUND_QUIET_UNIDENTIFIED, radius: 15.0, from: tex.who(), team: 0, target: None, why: String::new(),
                                           time: 0.0, at: None });
        deliver(&mut tex, &mut squad);
        assert!(alarm::waiting(&squad[0]).is_empty(), "from the body's hips");
    }

    /// FUN_0001aeb0's radii for a force of 1 and no skill: the dash 15, a run 12, a walk 4.5, a crouch-walk
    /// 2.25 (take01 / 04 / 05: 4.5, 12, 15).
    #[test]
    fn the_gaits_give_the_takes_radii() {
        assert_eq!(GAIT_DASH * STEP_NOISE, 15.0);
        assert!((GAIT_RUN * STEP_NOISE - 12.0).abs() < 1e-5);
        assert!((GAIT_WALK * STEP_NOISE - 4.5).abs() < 1e-5);
        assert!((GAIT_CROUCH_WALK * STEP_NOISE - 2.25).abs() < 1e-5);
    }
}
