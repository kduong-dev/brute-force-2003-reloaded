//! GOAL_IDLE_VARY's behaviours (#620, viewer/docs/brain/idle-vary.md): what an enemy whose base goal is IDLE_VARY (goal 2: the
//! Uglies, the Red Hand, most of the mutants and Shrikes, `default`'s and h_0bb586cf's EVT_BASE) does while nothing outranks it:
//! a draw from its personality's EVT_IDLE_VARY_DATA (63) entry of one of nine behaviours (ids 97 to 105, held at brain+0x608;
//! the goal's own id stays 2), each for the seconds its entry gives, then the next. Every function cited is in
//! viewer/docs/code-map/ai.md; the reading is todo/620-idle-vary/leads.md (the asm of 0x27df0, 0x28660 and FUN_00027ed0 read in
//! full), the numbers #548's live reads of the retail ledge Ugly (todo/548-muzzle-lift).
//!
//!  - **The start** (0x27df0): the behaviour 97 (PAUSE), the dwell timer (brain+0x620) stopped so the first update draws, the
//!    run time (brain+0x630) 0, the posture as it finds it. It runs at the base goal's push (the spawn) and again each time a
//!    goal above it pops (FUN_000377b0 at 0x37d85): the demo starts it whenever its update didn't run in the last frame
//!    (`IdleVary::next_frame`, which `play_brain.rs sense` calls each frame; the fight, the walk home, the alarm and hit
//!    goals, the turret goal and a script's hold all keep `calm` from reaching it).
//!  - **The update** (0x28660): the run time counts the AI step's time (after the dwell timer's tick, which the brain's timer
//!    list does at the top of the AI update, 0x1b0d7); **at 60.0 s the behaviour becomes 99 (PAUSE_CROUCH) for good** (the
//!    route reset, the gun down, a type with MT_CROUCH crouched) and only GOAL_IDLE's update, a stand, runs until the start
//!    does again (not for a deathmatch bot, Reloaded's own: `update`'s `locks`, #810); else the draw, then by the behaviour:
//!    97 PAUSE zeroes the cautious timer (char+0x578) every update and stands; 98 and 99 stand; 100 WALK_RANDOM walks
//!    MOVE_LATERAL's link walk at a walk (the top record's +0x94 = 2 around the
//!    walk update 0x29920), its arrival stopping the dwell timer and drawing at once; 101 RETURN_HOME walks RETURN_HOME's route
//!    home, its end (done or failed) making the behaviour 97 with a dwell of exactly 5.0 s, 97's set-up not run; 104
//!    PAUSE_LOOK is 97 with a sweeping head look and 105 WALK_LOOK is 100's walk with one (the hounds', not modelled: they stand
//!    and walk); 102 and 103 (ready pauses with an aim sweep) are listed by no personality.
//!  - **The draw** (FUN_00027ed0): nothing while the dwell timer runs; else the timer 5.0 s, prev = the behaviour, the entry's
//!    draw (FUN_00054c40: weights summed per id, the unit draw times the sum, ids walked upward), **a result equal to prev drawn
//!    once more and that one kept**, the seconds from the entry's first quick goal whose goal is 0 or the draw (FUN_0003a920; the
//!    data's h_ed46a645, `QG_IDLE_TIME`) when over 1.19e-7. A personality with no entry for the event runs the current behaviour's
//!    set-up again every 5 s. The set-ups (the byte table 0x28578): 97 the ready timer char+0x7dc zeroed (`FireState::lower`);
//!    98 the same and char+0x578 = 20 (`Sensor::idle_cautious`); 99 the same and crouched (a type with MT_CROUCH); 100 and 105
//!    MOVE_LATERAL's start (`vary::lateral_start`: a coin for the body's right or left, `Graph::away` at cos 0.6 for the brain's
//!    lateral length, 7 m, or 3 m once ATTACK_VARY has drawn a lateral move; the arrival radius 1.5 m, or 0.6), **refused: the
//!    behaviour 97 and its set-up, keeping the walk's seconds**; 101 the home point, the home's own position while the leash is
//!    on and else the world's origin (the static 0x46d028, never written), **within 2 m of it (the hips' squared distance
//!    under 4.0) the whole draw again with prev unchanged**, else RETURN_HOME's start (`goals::home`), **refused: the draw again**.
//!    The pauses reset the route; every behaviour's last step sets the posture: crouched for 99 and 103, standing for the rest.
//!  - **Odds** (derived from the code and `default`'s table 97:1, 98:2, 99:1, 101:4, 100:2): a character at home after the
//!    start (prev 97) draws 98 0.39, 100 0.39, 99 0.20 and 97 0.02; away from home RETURN_HOME takes 0.44-0.48 of the draws.
//!
//! **What the demo adds of its own**: its draws have their own random stream per character (`IdleVary::unit`: a xorshift seeded
//! from the character's own, so the other draws of a run, the attack goals' and the hit reactions', keep the numbers they had);
//! GOAL_IDLE's facing turn at the start (state 3 and 4, toward open space: FUN_00027540's ray and points, FUN_000337f0) and its
//! make-room step (a character within 1.5 m and 90 degrees: 0.5 s away from it) aren't modelled, so the first draw comes in the
//! start's frame and not a turn later; the hounds' head-look sweep (104 and 105: FUN_000285f0, FUN_000238a0) isn't, so 104 stands
//! as 97 does and 105 walks as 100 does. The look-around and the crouch are the clips' (`play_idle_pick.rs`, play.rs's crouch
//! clip), the muzzle the posed model's.
//!
//! Test hooks: BF_IDLE_LOG=1 (the starts, the draws with their unit numbers, redraws and refusals, the lock, the walks' ends, the
//! idle MOTION picks of play_idle_pick.rs; =2 also a row every half second, =3 every frame: the behaviour, the dwell, the run time,
//! the cautious timer, the idle MOTION and its clip's time, the posture, and the muzzle over the feet and ahead of them); BF_TEST_IDLE=
//! <behaviour>[,<behaviour>...] (each character's draws take these behaviours in turn, the k-th draw the k-th entry, round and
//! round, through their set-ups, whatever the entry's weights and the redraw rules: to see one the data draws rarely, 101 or
//! 99, or to cycle through them).

use bf_viewer::bf::character::Game;
use bf_viewer::bf::nav::Graph;
use bf_viewer::bf::personality::{
    EventEntry, EVT_IDLE_VARY_DATA, GOAL_IDLE_RETURN_HOME, GOAL_PAUSE, GOAL_PAUSE_CAUTIOUS, GOAL_PAUSE_CROUCH, GOAL_PAUSE_CROUCH_READY, GOAL_PAUSE_LOOK,
    GOAL_PAUSE_READY, GOAL_WALK_LOOK, GOAL_WALK_RANDOM,
};

use super::goals::{Leash, Move, Status};
use super::idle_pick::{log_level, CAUTIOUS_TIME};
use super::vary::{Timer, TIMER_LEAST};
use super::*;

/// FUN_00027ed0's default length (0x40a00000 into brain+0x624 and +0x62c at its start): 5.0 s, which a quick goal's seconds replace.
const DWELL: f32 = 5.0;
/// FUN_00028660's lock ([0x3a2220], 60.0): the run time at which the behaviour becomes PAUSE_CROUCH for good.
const LOCK_TIME: f32 = 60.0;
/// FUN_00027ed0's RETURN_HOME test ([0x3a4fd0], 4.0): within this squared distance (2 m) of the home point the behaviour is drawn
/// again.
const HOME_NEAR_SQ: f32 = 4.0;
/// The dwell timer's length when RETURN_HOME's update is done or has failed (0x28d9b: FUN_000124f0 with 5.0), the behaviour
/// 97 then, without its set-up.
const HOME_PAUSE: f32 = 5.0;
/// The mode the walks go at: IDLE_VARY sets the top goal record's +0x94 to 2, FUN_0004d970's walk, around MOVE_LATERAL's update
/// (0x28d00), and RETURN_HOME's update takes 2 when +0x94 isn't over 2, which the pause set-ups' zero leaves.
const WALK: i32 = 2;
/// The most times a draw is made again in one go (a refused RETURN_HOME, one within 2 m of home): the demo's bound, where the game's
/// repeats until its draw gives something else, which the data's weights make a matter of a few tries.
const REDRAWS: usize = 64;

/// A character's GOAL_IDLE_VARY state (`Goals::idle`; brain+0x608, +0x620.., +0x630 and the posture request +0x3cc).
#[derive(Clone, Debug, Default)]
pub struct IdleVary {
    /// brain+0x608: the behaviour (97 to 105); 0 until the start
    behaviour: i64,
    /// brain+0x620: the dwell timer, on the brain's timer list (ticked by the AI step: `run`)
    dwell: Timer,
    /// brain+0x630: the seconds since the start, which the lock reads
    run_time: f32,
    /// brain+0x3cc as the behaviours left it: crouched (99 and 103; a type with no crouch never shows it)
    crouch: bool,
    /// the update ran this frame, and last frame (`next_frame`)
    ran: bool,
    last: bool,
    /// the draws' own random stream (a xorshift32, 0 not seeded yet), and how many draws it has made (BF_TEST_IDLE's place)
    rng: u32,
    drawn: usize,
}

/// What the update reads of the character's brain and the level (`update`).
struct Cx<'a> {
    game: &'a Game,
    personality: u32,
    /// the home area's leash (brain+0x1ec's record: its home object's position and bit 1, which RETURN_HOME's end sets)
    leash: &'a mut Leash,
    /// the home's world point node (`Brain::home_node`): None without a home
    home: Option<u32>,
    /// brain+0x3c4 bit 11 (RETURN_HOME's start refused once, and refuses since)
    refused: &'a mut bool,
    label: &'a str,
    /// the type has MT_CROUCH (type+0x1a9 bit 0): a crouch request does something
    crouches: bool,
    /// the 60 s lock holds (FUN_00028660 at [0x3a2220]): every brain's but a deathmatch bot's, which the product owner took
    /// it off (#810, decision 6: a calm bot hunts instead, play_bot_hunt.rs)
    locks: bool,
}

/// How a set-up came out (`IdleVary::set_up`).
enum SetUp {
    /// the whole draw again (RETURN_HOME within 2 m of home, or its start refused)
    Again,
    /// taken; RETURN_HOME's start made its first step this frame (its status)
    Done(Option<Status>),
}

/// BF_TEST_IDLE=<behaviour>[,...]: the behaviours each character's draws take in turn (see the module notes).
fn forced() -> &'static [i64] {
    static GOALS: std::sync::OnceLock<Vec<i64>> = std::sync::OnceLock::new();
    GOALS.get_or_init(|| std::env::var("BF_TEST_IDLE").ok().map(|v| v.split(',').filter_map(|g| g.trim().parse().ok()).collect()).unwrap_or_default())
}

/// A behaviour's name for the log (the GOAL_ name table's, 0x3bcbb0: IDLE_VARY_DATA_*).
pub fn name(goal: i64) -> &'static str {
    match goal {
        GOAL_PAUSE => "PAUSE",
        GOAL_PAUSE_CAUTIOUS => "PAUSE_CAUTIOUS",
        GOAL_PAUSE_CROUCH => "PAUSE_CROUCH",
        GOAL_WALK_RANDOM => "WALK_RANDOM",
        GOAL_IDLE_RETURN_HOME => "RETURN_HOME",
        GOAL_PAUSE_READY => "PAUSE_READY",
        GOAL_PAUSE_CROUCH_READY => "PAUSE_CROUCH_READY",
        GOAL_PAUSE_LOOK => "PAUSE_LOOK",
        GOAL_WALK_LOOK => "WALK_LOOK",
        0 => "none",
        _ => "a goal the idle draw doesn't know",
    }
}

/// FUN_0003a920 for GOAL_IDLE_VARY's draw (`EventEntry::quick_value`): the seconds of the entry's first quick goal whose goal is 0
/// (or none given) or the drawn behaviour `goal`, by that goal alone (the hash isn't tested; the data's are all h_ed46a645), the
/// list's first for a goal of 0 (an entry with no goal to draw; #569 read the function whole). None when that quick goal gives no
/// value, or there is none.
fn seconds_of(e: &EventEntry, goal: i64) -> Option<f32> {
    e.quick_value(goal)
}

/// FUN_00027ed0's draw at its steps 4 and 5: the entry's goal by `unit` (FUN_00054c40, `EventEntry::draw`), **drawn once more when
/// it equals `prev`, the second result kept whatever it is**, the seconds of the one kept, and whether the draw was made again (the
/// first result equalled `prev`, which the log tags whatever the second came to). 0 when the entry has no goal.
fn pick(e: &EventEntry, prev: i64, mut unit: impl FnMut() -> f32) -> (i64, Option<f32>, bool) {
    let mut goal = e.draw(unit(), &[]).unwrap_or(0);
    let again = goal == prev;
    if again {
        goal = e.draw(unit(), &[]).unwrap_or(0);
    }
    (goal, seconds_of(e, goal), again)
}

impl IdleVary {
    /// A new frame for the character: whether the update ran in the last decides whether its start is due (play_brain.rs `sense`
    /// calls it for every brain, each frame, before any goal).
    pub fn next_frame(&mut self) {
        self.last = std::mem::take(&mut self.ran);
    }

    /// A draw in [0, 1) of the character's own stream: a xorshift32 seeded from `seed` (its random state, which this doesn't
    /// advance) at the first use; the top 24 bits, so never 1.
    fn unit(&mut self, seed: u32) -> f32 {
        if self.rng == 0 {
            self.rng = seed.wrapping_mul(0x9E37_79B9).rotate_left(7) | 1;
        }
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// The start, 0x27df0: the behaviour 97, the dwell timer stopped (the first update draws), the run time 0, the posture kept: the
    /// character's own request (`crouch_wanted`, brain+0x3cc), which a goal in between may have changed since this one's last update
    /// (the turret goal stands a crouched guard up), not what this one asked last.
    fn start(&mut self, m: &Player, label: &str) {
        self.behaviour = GOAL_PAUSE;
        self.dwell.stop();
        self.run_time = 0.0;
        self.crouch = m.crouch_wanted;
        if log_level() > 0 {
            println!("t={:.2} brain {label}: GOAL_IDLE_VARY starts (0x27df0): PAUSE, the dwell timer stopped, its 60 s from 0{}", m.sim_time,
                     if self.crouch { "; crouched as it was" } else { "" });
        }
    }

    /// The pauses' last steps but the posture (FUN_00027ed0 at its end, 0x28105's table): GOAL_IDLE's state 1 and the route reset
    /// (FUN_0004e8f0): a walk it was on is given up.
    fn pause_tail(&self, m: &mut Player, g: &mut Graph) {
        routes::stop(m, g);
        m.goals.home_given_up();
    }

    /// The set-up of the drawn behaviour `goal` (FUN_00027ed0's switch at 0x280f0; `prev` the behaviour before the draw): see the
    /// module notes. A RETURN_HOME's start that went on to its first step reports its status.
    fn set_up(&mut self, m: &mut Player, g: &mut Graph, cx: &mut Cx, goal: i64, prev: i64, dt: f32) -> SetUp {
        let mut goal = goal;
        // (local_21: the posture the last set-up wants)
        let mut crouch = false;
        let mut stepped = None;
        // (MOVE_LATERAL's coin, drawn as the start asks for it)
        let seed = m.rng;
        loop {
            let coin = if matches!(goal, GOAL_WALK_RANDOM | GOAL_WALK_LOOK) { self.unit(seed) } else { 0.0 };
            match goal {
                0 => {
                    // (none drawn: the behaviour held before, +0x94 = 0)
                    self.behaviour = prev;
                    self.pause_tail(m, g);
                }
                GOAL_PAUSE | GOAL_PAUSE_LOOK => {
                    m.fire_state.lower();
                    self.pause_tail(m, g);
                }
                GOAL_PAUSE_CAUTIOUS => {
                    m.fire_state.lower();
                    m.sensor.idle_cautious = CAUTIOUS_TIME;
                    self.pause_tail(m, g);
                }
                GOAL_PAUSE_CROUCH => {
                    m.fire_state.lower();
                    crouch = true;
                    self.pause_tail(m, g);
                }
                // (102 and 103 keep the ready timer: no personality lists them)
                GOAL_PAUSE_READY => self.pause_tail(m, g),
                GOAL_PAUSE_CROUCH_READY => {
                    crouch = true;
                    self.pause_tail(m, g);
                }
                GOAL_WALK_RANDOM | GOAL_WALK_LOOK => match vary::lateral_start(m, g, coin) {
                    Ok(end) => {
                        m.fire_state.lower();
                        if log_level() > 0 {
                            println!("t={:.2} brain {}: {} walks to ({:.1}, {:.1}), {:.1} m on, at a walk, within {:.1} m", m.sim_time, cx.label, name(goal), end.x, end.z,
                                     end.xz().distance(m.position.xz()), m.goals.vary.walk_radius);
                        }
                    }
                    Err(why) => {
                        // (refused: PAUSE and its set-up, the walk's seconds kept)
                        if log_level() > 0 {
                            println!("t={:.2} brain {}: {} refused ({why}): PAUSE instead, with the walk's seconds", m.sim_time, cx.label, name(goal));
                        }
                        self.behaviour = GOAL_PAUSE;
                        goal = GOAL_PAUSE;
                        continue;
                    }
                },
                GOAL_IDLE_RETURN_HOME => {
                    // (the home object's position while the leash holds, else the static 0x46d028, the zero vector; the hips' 3D squared
                    // distance, FUN_00039460 of the character's node position, vtable +0x40)
                    let home = if cx.leash.on { cx.leash.at.unwrap_or(Vec3::ZERO) } else { Vec3::ZERO };
                    let apart = missile::root_point(m).distance_squared(home);
                    if apart < HOME_NEAR_SQ {
                        if log_level() > 0 {
                            println!("t={:.2} brain {}: RETURN_HOME drawn {:.1} m from the home point {}: drawn again", m.sim_time, cx.label, apart.sqrt(),
                                     if cx.leash.on { "(its leash's)" } else { "(the origin: its leash is off)" });
                        }
                        return SetUp::Again;
                    }
                    let status = match cx.home {
                        Some(h) => goals::home(m, g, h, WALK, cx.refused, cx.label, "GOAL_RETURN_HOME (idle)", dt),
                        None => Status::Refused,
                    };
                    if status == Status::Refused {
                        if log_level() > 0 {
                            println!("t={:.2} brain {}: RETURN_HOME's start refused: drawn again", m.sim_time, cx.label);
                        }
                        return SetUp::Again;
                    }
                    m.fire_state.lower();
                    stepped = Some(status);
                }
                // (the switch's default: the posture only)
                _ => {}
            }
            break;
        }
        // (the posture tail: a type with MT_CROUCH takes the request, brain+0x3cc = local_21)
        self.crouch = crouch;
        SetUp::Done(stepped)
    }

    /// FUN_00027ed0: the draw, made when the dwell timer has run out; the RETURN_HOME status of a start that stepped, if one. A
    /// RETURN_HOME that is drawn again, or refused, makes the draw again (the seconds of the last draw kept when the next gives none).
    fn draw(&mut self, m: &mut Player, g: &mut Graph, cx: &mut Cx, dt: f32) -> Option<Status> {
        if self.dwell.live() {
            return None;
        }
        self.dwell.set(DWELL);
        let prev = self.behaviour;
        let entry = cx.game.personality_entry(cx.personality, EVT_IDLE_VARY_DATA);
        for _ in 0..REDRAWS {
            let seed = m.rng;
            // (BF_TEST_IDLE: the k-th attempt takes the k-th behaviour of the list)
            let forced = forced().get(self.drawn % forced().len().max(1)).copied();
            self.drawn += 1;
            let (goal, why) = match (forced, entry) {
                (Some(f), _) => {
                    let seconds = entry.and_then(|e| seconds_of(e, f)).filter(|&s| s > TIMER_LEAST);
                    if let Some(s) = seconds {
                        self.dwell.set(s);
                    }
                    (f, format!("BF_TEST_IDLE, {} s", self.dwell.left()))
                }
                // (no entry: the current behaviour's set-up again, every 5 s)
                (None, None) => (self.behaviour, "no EVT_IDLE_VARY_DATA entry: the behaviour's set-up again".to_string()),
                (None, Some(e)) => {
                    let (goal, seconds, again) = pick(e, prev, || self.unit(seed));
                    if let Some(s) = seconds.filter(|&s| s > TIMER_LEAST) {
                        self.dwell.set(s);
                    }
                    (goal, format!("{} s{}", self.dwell.left(), if again { ", the first draw equal to the last: drawn once more" } else { "" }))
                }
            };
            self.behaviour = goal;
            if log_level() > 0 {
                println!("t={:.2} brain {}: GOAL_IDLE_VARY draws {} ({goal}; prev {}; {why}), run time {:.1} s", m.sim_time, cx.label, name(goal), name(prev), self.run_time);
            }
            match self.set_up(m, g, cx, goal, prev, dt) {
                SetUp::Again => continue,
                SetUp::Done(stepped) => return stepped,
            }
        }
        // (the bound: PAUSE)
        self.behaviour = GOAL_PAUSE;
        match self.set_up(m, g, cx, GOAL_PAUSE, prev, dt) {
            SetUp::Done(stepped) => stepped,
            SetUp::Again => None,
        }
    }

    /// MOVE_LATERAL's walk update (0x29920 at the walk mode, as 0x28d00 runs it): the route walked within the brain's walk radius
    /// (1.5 m on a fresh brain, 0.6 once ATTACK_VARY has drawn a lateral move, `Vary::walk_radius`), steered and moved at a walk
    /// (`goals::go`: FUN_000255d0, FUN_0004d970 with both its last arguments); at its end (the update's 2) the dwell timer is
    /// stopped and the draw made at once, whose RETURN_HOME status comes back when the draw took RETURN_HOME and its start made
    /// its first step this frame (`draw`), for `run` to hand on to `go_home`.
    fn walk(&mut self, m: &mut Player, g: &mut Graph, cx: &mut Cx, dt: f32) -> Option<Status> {
        let radius = m.goals.vary.walk_radius;
        if m.router.walking() {
            let s = routes::step(m, g, radius, radius);
            if s.walking {
                goals::go(m, Some(&*g), s.target, Move::held(WALK), false, dt);
                return None;
            }
        }
        goals::stand(m);
        self.dwell.stop();
        if log_level() > 0 {
            println!("t={:.2} brain {}: {} arrives within {:.1} m at ({:.1}, {:.1}): the dwell timer stopped, drawn at once", m.sim_time, cx.label, name(self.behaviour), radius,
                     m.position.x, m.position.z);
        }
        self.draw(m, g, cx, dt)
    }

    /// RETURN_HOME's update (FUN_00034690, `goals::home`; `stepped`, the status of the start's first step, when the draw made it
    /// this frame): the route home at a walk; done or failed, the behaviour is 97 and the dwell timer exactly 5.0 s (0x28d9b),
    /// 97's set-up not run; done, the leash holds (0x3472a).
    fn go_home(&mut self, m: &mut Player, g: &mut Graph, cx: &mut Cx, stepped: Option<Status>, dt: f32) {
        let status = match stepped {
            Some(s) => s,
            None => match cx.home {
                Some(h) => goals::home(m, g, h, WALK, cx.refused, cx.label, "GOAL_RETURN_HOME (idle)", dt),
                None => Status::Refused,
            },
        };
        if status == Status::Running {
            return;
        }
        if status == Status::Done {
            cx.leash.on = true;
        }
        goals::stand(m);
        self.behaviour = GOAL_PAUSE;
        self.dwell.set(HOME_PAUSE);
        if log_level() > 0 {
            println!("t={:.2} brain {}: RETURN_HOME {}: PAUSE for {HOME_PAUSE} s (its set-up not run)", m.sim_time, cx.label,
                     if status == Status::Done { "arrives, its leash holds" } else { "fails" });
        }
    }

    /// The half-second row of BF_IDLE_LOG=2, or every frame's at 3 (see the module notes).
    fn row(&self, m: &Player, label: &str) {
        let feet = m.position + Vec3::Y * GROUND;
        let facing = Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos());
        let muzzle = reticle::gun_muzzle(m).map_or("no muzzle".to_string(), |p| format!("muzzle {:.2} m over its feet, {:.2} m ahead", p.y - feet.y, (p - feet).dot(facing)));
        println!("t={:.2} brain {label}: IDLE_VARY row: {} {}, dwell {:.1} s, run {:.1} s, cautious timer {:.1} s, {} {:.1} s in, {}{}, {muzzle}", m.sim_time, self.behaviour,
                 name(self.behaviour), self.dwell.left(), self.run_time, m.sensor.idle_cautious, m.enemy.idle.motion().name(), m.enemy.idle.time(),
                 if self.crouch { "crouch asked" } else { "standing" }, if m.action == Action::None { "" } else { " (an action plays)" });
    }

    /// One frame of the update (0x28660) for `m` (see the module notes).
    fn run(&mut self, m: &mut Player, g: &mut Graph, cx: &mut Cx, dt: f32) {
        if !self.last {
            self.start(m, cx.label);
        }
        self.ran = true;
        // (the brain's timer list ticks the dwell timer at the top of the AI update, then the goal runs)
        self.dwell.tick(dt);
        self.run_time += dt;
        if log_level() >= 2 && (log_level() >= 3 || (m.sim_time * 2.0).floor() != ((m.sim_time - dt) * 2.0).floor()) {
            self.row(m, cx.label);
        }
        if cx.locks && self.run_time >= LOCK_TIME {
            // (the 60 s: PAUSE_CROUCH for good, once; from then GOAL_IDLE's update alone, a stand)
            if self.behaviour != GOAL_PAUSE_CROUCH {
                self.behaviour = GOAL_PAUSE_CROUCH;
                m.fire_state.lower();
                self.crouch = true;
                self.pause_tail(m, g);
                if log_level() > 0 {
                    println!("t={:.2} brain {}: GOAL_IDLE_VARY's {LOCK_TIME} s are up: PAUSE_CROUCH for good (FUN_00028660)", m.sim_time, cx.label);
                }
            }
            goals::stand(m);
        } else {
            let stepped = self.draw(m, g, cx, dt);
            match self.behaviour {
                GOAL_PAUSE | GOAL_PAUSE_LOOK => {
                    // (the cautious timer cleared every update: a PAUSE shows no look-around, even while the alert states hold it)
                    m.sensor.idle_cautious = 0.0;
                    goals::stand(m);
                }
                GOAL_WALK_RANDOM | GOAL_WALK_LOOK => {
                    // (a walk that ends draws at once: a RETURN_HOME that draw takes has stepped already, its status is handled now)
                    if let Some(status) = self.walk(m, g, cx, dt) {
                        self.go_home(m, g, cx, Some(status), dt);
                    }
                }
                GOAL_IDLE_RETURN_HOME => self.go_home(m, g, cx, stepped, dt),
                _ => goals::stand(m),
            }
        }
        // (the posture request, brain+0x3cc: a type with no crouch has none)
        m.crouch_wanted = self.crouch && cx.crouches;
    }
}

/// GOAL_IDLE_VARY's update for `m`'s brain this frame (play_brain.rs `calm`, as the base goal): the start when it didn't run in
/// the last frame, then 0x28660 (see the module notes). `personality` the brain's, `leash` its home area (RETURN_HOME's end sets
/// its bit), `home` the home's world point node, `refused` brain+0x3c4 bit 11, `locks` whether the 60 s lock holds (false for
/// a deathmatch bot, #810), `label` its name for the log.
#[allow(clippy::too_many_arguments)]
pub fn update(m: &mut Player, g: &mut Graph, game: &Game, personality: u32, leash: &mut Leash, home: Option<u32>, refused: &mut bool, locks: bool, label: &str,
              dt: f32) {
    let crouches = enemies::has_motion(game, game.character_type(m.kind), enemies::MT_CROUCH);
    let mut cx = Cx { game, personality, leash, home, refused, label, crouches, locks };
    // (taken out of the character for the frame: the set-ups and the walks ask the rest of it)
    let mut s = std::mem::take(&mut m.goals.idle);
    s.run(m, g, &mut cx, dt);
    m.goals.idle = s;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::personality::QuickGoal;

    /// `default`'s EVT_IDLE_VARY_DATA entry (personality.xml line 408): PAUSE 1, CAUTIOUS 2, CROUCH 1, RETURN_HOME 4, WALK_RANDOM 2, each
    /// with its h_ed46a645 seconds (16, 13, 21, 11, 9).
    fn default_entry() -> EventEntry {
        let q = |goal: i64, s: f32| QuickGoal { name: 0xED46_A645, value: Some(s), goal: Some(goal) };
        EventEntry {
            event: EVT_IDLE_VARY_DATA,
            goals: vec![(97, 1.0), (98, 2.0), (99, 1.0), (101, 4.0), (100, 2.0)],
            quick: vec![q(97, 16.0), q(98, 13.0), q(99, 21.0), q(101, 11.0), q(100, 9.0)],
            ..Default::default()
        }
    }

    /// The seconds are the first quick goal whose goal is 0, or none, or the draw; a quick goal without a value gives none.
    #[test]
    fn the_seconds_of_a_draw() {
        let e = default_entry();
        assert_eq!(seconds_of(&e, 97), Some(16.0));
        assert_eq!(seconds_of(&e, 98), Some(13.0));
        assert_eq!(seconds_of(&e, 101), Some(11.0));
        assert_eq!(seconds_of(&e, 104), None, "no quick goal for it");
        // a quick goal with no goal (0) is every draw's, if it comes first
        let mut any = default_entry();
        any.quick.insert(0, QuickGoal { name: 0xED46_A645, value: Some(3.0), goal: None });
        assert_eq!(seconds_of(&any, 99), Some(3.0));
        let mut empty = default_entry();
        empty.quick.insert(0, QuickGoal { name: 0xED46_A645, value: None, goal: Some(0) });
        assert_eq!(seconds_of(&empty, 99), None, "the first match gives none");
    }

    /// A draw equal to the last behaviour is drawn once more, and the second result stands, whatever it is, the seconds with it.
    #[test]
    fn a_draw_equal_to_the_last_is_made_again() {
        let e = default_entry();
        // (the sum is 10: ids walk 97 [0, 1], 98 [1, 3], 99 [3, 4], 100 [4, 6], 101 [6, 10])
        let mut us = vec![0.05, 0.2].into_iter();
        // the first draw, 97, equals prev 97: drawn again, 0.2 is 98
        assert_eq!(pick(&e, 97, || us.next().unwrap()), (98, Some(13.0), true));
        // a draw that differs from prev is the draw
        let mut us = vec![0.95].into_iter();
        assert_eq!(pick(&e, 97, || us.next().unwrap()), (101, Some(11.0), false));
        // the second draw may equal prev again and is kept (the draw was made again: the tag says so)
        let mut us = vec![0.05, 0.05].into_iter();
        assert_eq!(pick(&e, 97, || us.next().unwrap()), (97, Some(16.0), true));
        // the odds after the start (prev 97), RETURN_HOME aside as it is at home: 98 and 100 take 0.39 each of the rest
        let (mut counts, n) = ([0u32; 5], 100_000u32);
        let mut x = 0x2545_f491_u32;
        for _ in 0..n {
            let (g, _, _) = pick(&e, 97, || {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x >> 8) as f32 / (1u32 << 24) as f32
            });
            counts[(g - 97) as usize] += 1;
        }
        let share = |g: usize| counts[g] as f32 / n as f32;
        // (RETURN_HOME's 0.4 of each draw is redrawn at home, so of the rest: 97 0.02, 98 0.39, 99 0.20, 100 0.39 as the leads' table)
        let rest = 1.0 - share(4);
        assert!((share(0) / rest - 0.02).abs() < 0.01, "PAUSE {}", share(0) / rest);
        assert!((share(1) / rest - 0.39).abs() < 0.02, "CAUTIOUS {}", share(1) / rest);
        assert!((share(2) / rest - 0.20).abs() < 0.02, "CROUCH {}", share(2) / rest);
        assert!((share(3) / rest - 0.39).abs() < 0.02, "WALK {}", share(3) / rest);
    }

    /// The draws' own stream: never 1, not the same twice, and the same from the same seed.
    #[test]
    fn the_own_random_stream() {
        let (mut a, mut b) = (IdleVary::default(), IdleVary::default());
        let xs: Vec<f32> = (0..1000).map(|_| a.unit(0x1234_5678)).collect();
        assert!(xs.iter().all(|&x| (0.0..1.0).contains(&x)));
        assert!(xs.windows(2).any(|w| w[0] != w[1]));
        let ys: Vec<f32> = (0..1000).map(|_| b.unit(0x1234_5678)).collect();
        assert_eq!(xs, ys);
    }

    /// The 60 s lock (FUN_00028660): a brain's behaviour becomes PAUSE_CROUCH for good once its run time reaches 60 s; a
    /// deathmatch bot's never does (#810, `locks` off), its draws going on. (No personality entry: the behaviour's set-up again
    /// every 5 s, PAUSE.)
    #[test]
    fn the_lock_comes_at_60_s_but_not_for_a_bot() {
        let game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let mut g = Graph::default();
        let dt = 1.0 / 15.0;
        for locks in [true, false] {
            let mut m = Player::new(OTHER);
            let (mut leash, mut refused) = (Leash::default(), false);
            for _ in 0..(61.0 / dt) as usize {
                m.goals.idle.next_frame();
                update(&mut m, &mut g, &game, 0, &mut leash, None, &mut refused, locks, "test", dt);
            }
            let s = &m.goals.idle;
            assert!(s.run_time > LOCK_TIME, "61 s of it");
            if locks {
                assert_eq!(s.behaviour, GOAL_PAUSE_CROUCH, "the lock: PAUSE_CROUCH for good");
            } else {
                assert_eq!(s.behaviour, GOAL_PAUSE, "a bot's: no lock, its draws go on");
            }
        }
    }

    /// Its start is due when the update didn't run the frame before; the first frame of all too.
    #[test]
    fn the_start_is_due_after_a_frame_it_did_not_run() {
        let mut s = IdleVary::default();
        assert!(!s.last, "never run: due");
        s.ran = true;
        s.next_frame();
        assert!(s.last && !s.ran, "ran in the last frame: not due");
        s.next_frame();
        assert!(!s.last, "a frame with no update: due again");
    }
}
