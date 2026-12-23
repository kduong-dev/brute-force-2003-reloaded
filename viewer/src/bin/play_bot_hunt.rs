//! A deathmatch bot's hunt and roam (#810, viewer/docs/brain/bots.md "The hunt and the roam"): Reloaded's own base goal for a
//! deathmatch bot (`Brain::bot`, play_brain.rs), an add-on to the campaign brain the bot runs (#854), which takes the place of
//! the base goal its personality draws (GOAL_IDLE_VARY for every bot type but the Molotov Mutant, whose is GOAL_IDLE) once the
//! bot has been calm a while. The game's deathmatch has no AI at all (todo/dm-bots/leads.md §1.1), so only the walk is the
//! game's: GOAL_PURSUE's (start 0x2c630, update FUN_0002c730). The rules are the product owner's calls on #810 (2026-12-20, the
//! ticket's eight decisions); the reading is todo/810-bots-on-the-move/leads.md §4.1, its way (b).
//!
//!  - **Its rank** is EVT_BASE's, 1, the lowest of all, so every goal of the brain outranks it as it does the base goal: the
//!    fight (EVT_ENEMY_SEEN, 18), a heard shot's GOAL_INVESTIGATE (13, the hearing rule FUN_0004d230) and the friends' calls
//!    (14.1-14.3, play_alarm.rs), the dodges, the hit reactions and the throws. It runs where play_brain.rs `calm` runs the base
//!    goal: with no contact known (the fight over), and with contacts known but no fight's event queued (the target pick has
//!    given its target up). It makes no contact of its own: the scan sights a hostile on the way and the fight runs, which is
//!    PURSUE's own end (a contact seen 0.1 s) done by the brain. Whatever takes the bot over, the hunt starts again once that is
//!    over, as a base goal's start runs each time a goal above it pops (FUN_000377b0 at 0x37d85): IDLE_VARY's rule, `next_frame`
//!    and `Hunt::last`. The one exception is a look-around (below).
//!  - **When** (decision 2): after HUNT_DELAY s of calm, the frames in a row its update ran, a counted look-around's among them.
//!    Meanwhile the personality's base goal runs: IDLE_VARY's start and its first draw, a pause or a short walk.
//!  - **A look-around** (#913, every bot type's since #937, Reloaded's own): GOAL_INVESTIGATE_GUARD only turns, for a second or
//!    so. Every bot type draws it for a footstep and a friend's death, the Lesser Priest for a heard shot too, and each one would
//!    restart the count: a bot that hears steps, or the Priest the shots of a fight elsewhere every 1-2 s, would hardly ever hunt.
//!    So its frames count as calm (`look`), and the hunt goes on after it, planned again from the bot's own world point (a roam
//!    draws a new start point: the goal's end reset the route). Every other goal over the hunt still sets it aside, a walk to a
//!    noise among them (GOAL_INVESTIGATE, a heard shot's for every other bot type).
//!  - **Whom** (decision 1): the nearest living character hostile to it (`damage::hostile`: in a free-for-all everyone else, the
//!    player too), by the straight distance between their positions; those at one distance in the order of the bot's seeded
//!    draws (`Player::random`, so that a capture repeats, #240). A candidate with no route is struck out and the next one
//!    tried: the bot or the candidate with no world point of its own (a map with no walk graph: none of the arenas since
//!    #851 gave mp4 its walk grid), or no route between their points (mp7's raised floors, #858). Decision 7: the Lesser
//!    Priest, whose personality has no PURSUE (no EVT_USER0, no EVT_TGT_LOST_SIGHT), hunts too.
//!  - **Where** (decision 3): PURSUE's walk, a route to the target's own world point (FUN_000416a0, `routes::plan` with
//!    `Dest::Character`) walked within 2 m (FUN_00026d80, `nav::ARRIVE`), planned again at its end to where the target is now
//!    (PURSUE's update runs its start again there: the game's all-knowing re-plan). A refused plan ends the hunt and the pick
//!    runs again. Within 2 m of the target at a route's end it heads straight at it, as PURSUE's walk does after its start
//!    again finds the one-entry route to the target's place, without asking for that route each frame.
//!  - **The pace** (decision 5): a run, FUN_0004d970's mode 3, held to the pace level and slowed near the way's end (`Move::held`,
//!    as PURSUE asks its dash, mode 4; GOAL_INVESTIGATE's CLOSE runs at 3); the gun raised, as PURSUE's (`go`'s `ready`; `calm`
//!    raises it unless a skill's motion holds the character, as the fight's walks).
//!  - **Its end**: the target dead or out of the world (`follow::Lead::alive`: one waiting to respawn, 6.0 s, [0x414d9c]), its
//!    route refused, or the hunt set aside by a goal over it (the fight once the target or anyone else is sighted, a heard
//!    shot's walk, a call, a hit reaction).
//!  - **The roam** (decision 8): with no one to hunt (everyone else dead or waiting to respawn, or every route refused), a route
//!    to one of the map's start points drawn with the bot's draws (the one it stands on left out, a refused one struck out and
//!    another drawn), walked at a run with the gun down as the scripted GOAL_IDLE walks (play_ai_triggers.rs), another drawn at
//!    its end; the pick is tried again every HUNT_RETRY s meanwhile. With no start point to go to either, the personality's
//!    base goal runs until the next try.
//!  - **No 60 s crouch** (decision 6): IDLE_VARY's lock (0x28660) is off for a bot (play_idle_vary.rs `update`'s `locks`).
//!
//! Test hooks: BF_BRAIN_LOG=1 (the hunt taking over after its delay, each pick with its candidates nearest first, their
//! distances and refusals, the re-plans, the ends: the target dead, the route refused, the hunt set aside and by what; a
//! counted look-around and the hunt going on after it; the roam's draws, refusals and arrivals); BF_GOAL_WATCH names the goal
//! BOT_HUNT or BOT_ROAM, the hunt's target in the target column.

use bf_viewer::bf::nav::{self, Dest, Graph, NoRoute};

use super::goals::Move;
use super::*;

/// The calm (s) before the hunt takes the base goal's place: the product owner's call on #810 (decision 2).
pub const HUNT_DELAY: f32 = 3.0;
/// How long (s) a bot with no one to hunt roams, or runs its base goal, before the pick is tried again: Reloaded's own (#810,
/// decision 8), half the respawn's wait (6.0 s, [0x414d9c], play_slots.rs), so a character killed is hunted again within 3 s of
/// its respawn.
pub const HUNT_RETRY: f32 = 3.0;
/// The hunt's and the roam's pace: FUN_0004d970's mode 3, a run (#810, decision 5; GOAL_PURSUE's own is the dash, mode 4).
const RUN: i32 = 3;

/// A bot's hunt and roam (`Goals::hunt`; see the module notes).
#[derive(Clone, Debug, Default)]
pub struct Hunt {
    /// the time (s) its update has run in a row, which the delay reads
    calm: f32,
    /// what it does past the delay
    now: Now,
    /// the time (s) left before the pick is tried again, while it roams or runs the base goal
    retry: f32,
    /// the route the character walks is the hunt's or the roam's (`plan_to`, `roam`), not the base goal's: one left to the base
    /// goal is stopped first
    planned: bool,
    /// the update ran this frame, and last frame (`next_frame`)
    ran: bool,
    last: bool,
    /// a look-around the calm counts took this frame (`look`), so it isn't a goal that set the hunt aside (`next_frame`)
    looked: bool,
    /// the time (s) of those look-arounds since the update last ran, which the count takes in (`run`)
    looked_for: f32,
    /// the hunt's target and how far it was (m) at its last update (BF_GOAL_WATCH)
    foe: Option<(Who, f32)>,
}

/// What the hunt does past its delay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Now {
    /// the base goal's own: the delay running, or no one to hunt and no start point to roam to
    #[default]
    Base,
    /// after a character
    Hunt(Who),
    /// to a start point (its node)
    Roam(u32),
}

/// What the hunt left the frame to (play_brain.rs `calm`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// the base goal runs: the delay, or nothing to hunt and nowhere to roam
    Base,
    /// it walked after its target: the gun raised
    Hunts,
    /// it walked to a start point: the gun down
    Roams,
}

/// A character the pick may hunt: who, where it stands (`follow::Lead::at`, its position), its own world point and its
/// distance (m) from the bot.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Candidate {
    who: Who,
    at: Vec3,
    point: Option<u32>,
    d: f32,
}

/// Whether BF_BRAIN_LOG is set (the brains' log, which the hunt's lines go to).
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_BRAIN_LOG").is_ok())
}

/// Why a route was refused, for the log (`Graph::plan`'s errors).
fn says(e: NoRoute) -> &'static str {
    match e {
        NoRoute::NoStart => "the bot has no world point (no walk graph where it stands)",
        NoRoute::NoGoal => "no world point (no walk graph where it stands)",
        NoRoute::Unreachable => "no route (the search ran dry)",
    }
}

/// The pick's candidates for `m` (decision 1): the living characters of `everyone` (the frame's, play.rs `update_player`)
/// hostile to it, itself left out, each with its straight distance from it.
fn candidates(m: &Player, everyone: &[follow::Lead]) -> Vec<Candidate> {
    let me = m.who();
    everyone.iter().filter(|l| l.alive && l.who != me && damage::hostile(m.team, l.team))
        .map(|l| Candidate { who: l.who, at: l.at, point: l.point, d: m.position.distance(l.at) }).collect()
}

/// The pick's order (decision 1): `cands` nearest first; those at one distance in the order `draw` gives them, a Fisher-Yates
/// shuffle of the tie with `draw(n)` a number under n (the bot's `Player::random`). Nothing is drawn where no two are at one
/// distance, so a run's other draws keep their numbers.
fn order(mut cands: Vec<Candidate>, mut draw: impl FnMut(usize) -> usize) -> Vec<Candidate> {
    cands.sort_by(|a, b| a.d.total_cmp(&b.d));
    let mut i = 0;
    while i < cands.len() {
        let j = (i + 1..cands.len()).find(|&j| cands[j].d != cands[i].d).unwrap_or(cands.len());
        for k in (1..j - i).rev() {
            let r = draw(k + 1).min(k);
            cands.swap(i + k, i + r);
        }
        i = j;
    }
    cands
}

/// The first of `order` whose route `plan` finds, and the ones refused before it with why (decision 1: a candidate with no
/// route struck out and the next one tried); None when every one was refused.
fn first(order: &[Candidate], mut plan: impl FnMut(&Candidate) -> Result<(), NoRoute>) -> (Option<Candidate>, Vec<(Candidate, NoRoute)>) {
    let mut refused = vec![];
    for c in order {
        match plan(c) {
            Ok(()) => return (Some(*c), refused),
            Err(e) => refused.push((*c, e)),
        }
    }
    (None, refused)
}

/// GOAL_PURSUE's start (0x2c630) for the hunt after `c`: a route from `m`'s own world point to `c`'s (FUN_000416a0,
/// `routes::plan` with `Dest::Character`), started (FUN_00025730), the approach's stop point let go as a chase's start lets
/// it go (play_goals.rs `draw_lost`). Refused when either has no world point (the game links a temporary point there,
/// FUN_00059f70, which isn't done: the map has no walk graph where they stand) or the search finds no way. PURSUE's leash
/// test (FUN_00023630) isn't made: a bot's leash is unbounded (play_brain.rs `bot`).
fn plan_to(m: &mut Player, g: &mut Graph, c: &Candidate) -> Result<(), NoRoute> {
    if m.router.own.point.is_none() {
        return Err(NoRoute::NoStart);
    }
    if c.point.is_none() {
        return Err(NoRoute::NoGoal);
    }
    routes::plan(m, g, Dest::Character { at: c.at, point: c.point }, "BOT_HUNT (#810)")?;
    m.router.stop = None;
    Ok(())
}

/// A start point for the log (play_nav.rs `point_label`: its name and place); the roam draws only start points, so no names
/// of Reloaded's own points are given (#851: the walk grid's, mp4's). A bot's close-in names the one it walks to (#914).
pub(super) fn start_label(g: &Graph, p: u32) -> String {
    super::nav::point_label(g, p, &Default::default())
}

/// The route `m` walks for the log: its entries and the metres left to walk.
fn route_said(m: &Player, g: &Graph) -> String {
    m.router.walker.as_ref().map_or("no route".to_string(), |w| format!("a route of {} entries, {:.1} m to walk", w.entries.len(), w.remaining(g, m.position)))
}

/// The radius (m, across) the route walk counts point `p` reached within, as its last entry: FUN_00026d80's 2 m (`nav::ARRIVE`),
/// or the point's own h_e6564e8a when it has one (over 0; it replaces any radius over 0.5, `nav::Walker::step`).
fn arrival(g: &Graph, p: u32) -> f32 {
    let own = g.nodes[p as usize].radius;
    if own > 0.0 { own } else { nav::ARRIVE }
}

/// The start points the roam draws from and what came of the draw (`draw_start`).
pub(super) struct Drawn {
    /// the start point taken, None when every one was refused (or there was none)
    pub got: Option<u32>,
    /// how many there were to draw from
    pub of: usize,
    /// the ones refused before it, with why
    pub refused: Vec<(u32, NoRoute)>,
}

impl Drawn {
    /// The refused start points for the log: each one's name and place, and why (`says`).
    pub fn refusals(&self, g: &Graph) -> String {
        self.refused.iter().map(|&(p, e)| format!("{} ({})", start_label(g, p), says(e))).collect::<Vec<_>>().join(", ")
    }
}

/// The roam's draw (decision 8): one of the map's start points (the graph's valid `<start-point>` nodes, kind 1), the ones `m`
/// stands within the arrival radius of left out (`arrival`: a route there would end at once), drawn with its draws
/// (`Player::random`); one `plan` refuses is struck out and another drawn, and with no world point of its own (`NoStart`) none
/// will do. `plan` starts the route (the roam's, `roam`) or only tests it (a bot's close-in, which ends its attack goal only once
/// it knows there's a walk: play_bot_close.rs, #914). Not logged: the callers say what came of it.
pub(super) fn draw_start(m: &mut Player, g: &mut Graph, mut plan: impl FnMut(&mut Player, &mut Graph, u32) -> Result<(), NoRoute>) -> Drawn {
    let here = m.position;
    let mut left: Vec<u32> = (0..g.nodes.len() as u32)
        .filter(|&i| g.nodes[i as usize].kind == nav::kind::START && g.valid(i) && g.nodes[i as usize].at.xz().distance(here.xz()) > arrival(g, i)).collect();
    let of = left.len();
    let mut refused = vec![];
    while !left.is_empty() {
        let p = left.remove(m.random(left.len()));
        match plan(m, g, p) {
            Ok(()) => return Drawn { got: Some(p), of, refused },
            Err(e) => {
                refused.push((p, e));
                if e == NoRoute::NoStart {
                    break;
                }
            }
        }
    }
    Drawn { got: None, of, refused }
}

/// The roam's draw (decision 8, logged): a start point drawn (`draw_start`) and the route to it started (`routes::plan`), the
/// approach's stop point let go. Its node; None when none is left.
pub(super) fn roam(m: &mut Player, g: &mut Graph, label: &str) -> Option<u32> {
    let drawn = draw_start(m, g, |m, g, p| routes::plan(m, g, Dest::Point(p), "BOT_ROAM (#810)"));
    let (n, refused) = (drawn.of, &drawn.refused);
    if let Some(p) = drawn.got {
        m.router.stop = None;
        if log_on() {
            println!("t={:.2} brain {label}: BOT_ROAM to {} (drawn of {n} start points{}): {}", m.sim_time, start_label(g, p),
                     if refused.is_empty() { String::new() } else { format!(", {} refused first", refused.len()) }, route_said(m, g));
        }
        return Some(p);
    }
    if log_on() {
        let why = drawn.refusals(g);
        println!("t={:.2} brain {label}: BOT_ROAM finds no start point to go to ({n} away from it{}): its base goal's own for {HUNT_RETRY} s", m.sim_time,
                 if why.is_empty() { String::new() } else { format!("; refused: {why}") });
    }
    None
}

/// A new frame for bot `m` (play_brain.rs `sense` calls it for a bot's brain each frame, before any goal, as it does
/// `IdleVary::next_frame`): whether the update ran in the last frame decides whether its start is due. One that ran the frame
/// before and not the last was set aside by a goal over it, which the log says, with that goal and whether its target is a
/// contact now (sighted). A frame a look-around took (`look`) counts as neither: the run of frames goes on through it.
/// `label` names it in the log.
pub fn next_frame(m: &mut Player, label: &str) {
    let h = &mut m.goals.hunt;
    if std::mem::take(&mut h.looked) {
        return;
    }
    let aside = h.last && !h.ran;
    let was = h.now;
    h.last = std::mem::take(&mut h.ran);
    if !aside || !log_on() {
        return;
    }
    let by = match m.goals.now_name() {
        "-" => "a goal over it",
        n => n,
    };
    match was {
        Now::Hunt(who) => println!("t={:.2} brain {label}: BOT_HUNT after {who:?} set aside by {by}{}", m.sim_time,
                                   if m.sensor.knows(who) { " (its target sighted: a contact now)" } else { "" }),
        Now::Roam(_) => println!("t={:.2} brain {label}: BOT_ROAM set aside by {by}", m.sim_time),
        Now::Base => {}
    }
}

/// One frame of the alarm's goal over bot `m`'s hunt: play_brain.rs `think` calls it for a bot wherever that goal takes the
/// frame (#913, every bot type's since #937; Reloaded's own). Only a look-around counts, the goal that runs being
/// GOAL_INVESTIGATE_GUARD (`State::looks_around`): the turn on the spot every bot type draws for a footstep
/// (EVT_SOUND_QUIET_UNIDENTIFIED, 52) and a friend's death (EVT_USER9, 77), and the Lesser Priest for a heard shot too
/// (EVT_SOUND_WEAPON_FIRE, 48). Nothing is done for GOAL_INVESTIGATE, the others' for a shot, which walks to the noise after its
/// turn: it sets the hunt aside (`next_frame`). The goal stays the game's own, turning as it does; only the hunt's count goes
/// on through it: the frame is no set-aside and its time counts as calm (`run`), so steps and the shots of a fight elsewhere,
/// each a turn of 0.1 to 1.3 s (#937's runs), don't keep the hunt from ever starting. After it the hunt goes on at once, its
/// route planned again from the bot's own world point (`router.own`, which can be a way behind where it stands), a roam drawing
/// a new start point: the goal's end reset the route. A look-around right after another goal (the fight, a walk) starts the
/// count with its own first frame, as that goal set the hunt aside. `dt` the frame's time (s), `label` for the log.
pub fn look(m: &mut Player, label: &str, dt: f32) {
    if !m.goals.alarm.looks_around() {
        return;
    }
    let h = &mut m.goals.hunt;
    if !h.last {
        *h = Hunt::default();
        h.last = true;
    }
    if h.looked_for == 0.0 && log_on() {
        println!("t={:.2} brain {label}: a look-around (GOAL_INVESTIGATE_GUARD) over the hunt: its calm count goes on from {:.1} s (#913)", m.sim_time, h.calm);
    }
    h.looked = true;
    h.looked_for += dt;
}

/// The hunt's update for bot `m` this frame (play_brain.rs `calm`, where the base goal runs; `g` the level's points, `everyone` the
/// frame's characters, `label` its name for the log): its start when it didn't run in the last frame, the delay, then the pick,
/// the hunt's walk or the roam's (see the module notes). What it left the frame to.
pub fn update(m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str, dt: f32) -> Out {
    // (taken out of the character for the frame: the walks ask the rest of it)
    let mut s = std::mem::take(&mut m.goals.hunt);
    let out = s.run(m, g, everyone, label, dt);
    m.goals.hunt = s;
    out
}

impl Hunt {
    /// Its name while it ran this frame past its delay: BOT_HUNT or BOT_ROAM (play_goals.rs `Goals::now_name`, the brains' log
    /// and BF_GOAL_WATCH); None during the delay, while the base goal's own runs, and once set aside.
    pub fn name(&self) -> Option<&'static str> {
        match self.now {
            Now::Hunt(_) if self.ran => Some("BOT_HUNT"),
            Now::Roam(_) if self.ran => Some("BOT_ROAM"),
            _ => None,
        }
    }

    /// The hunt's target and how far it was (m) at this frame's update, while it hunts (BF_GOAL_WATCH's target column).
    pub fn watch(&self) -> Option<(Who, f32)> {
        self.foe.filter(|_| self.ran && matches!(self.now, Now::Hunt(_)))
    }

    /// One frame of the hunt for `m` (`update`).
    fn run(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str, dt: f32) -> Out {
        if !self.last {
            // (its start, at the base goal's push and again after every goal over it: the calm counted from 0)
            *self = Hunt::default();
        }
        self.ran = true;
        // (the look-arounds since it last ran count too, #913)
        let looked = std::mem::take(&mut self.looked_for);
        let before = self.calm;
        self.calm += dt + looked;
        if self.calm < HUNT_DELAY {
            return Out::Base;
        }
        if before < HUNT_DELAY {
            if log_on() {
                println!("t={:.2} brain {label}: {HUNT_DELAY} s of calm: BOT_HUNT takes its base goal's place (#810, Reloaded's own)", m.sim_time);
            }
            self.choose(m, g, everyone, label);
        } else {
            if looked > 0.0 && self.now != Now::Base && log_on() {
                println!("t={:.2} brain {label}: the hunt goes on after its look-around ({looked:.1} s): its route was reset by it", m.sim_time);
            }
            self.news(m, g, everyone, label, dt + looked);
        }
        // (a walk that ends and picks again walks its new way this frame; a second end in one frame leaves it to the base goal)
        for _ in 0..2 {
            let walked = match self.now {
                Now::Base => return Out::Base,
                Now::Hunt(who) => self.hunt_walk(m, g, everyone, who, label, dt),
                Now::Roam(p) => self.roam_walk(m, g, p, label, dt),
            };
            if let Some(out) = walked {
                return out;
            }
        }
        Out::Base
    }

    /// The frame's news before the walk: a target dead or out of the world ends the hunt and the pick runs again; roaming or
    /// running the base goal, the pick runs again once the retry time is out.
    fn news(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str, dt: f32) {
        match self.now {
            Now::Hunt(who) => {
                if !everyone.iter().any(|l| l.who == who && l.alive) {
                    if log_on() {
                        println!("t={:.2} brain {label}: BOT_HUNT after {who:?} ends: its target is dead or out of the world", m.sim_time);
                    }
                    self.foe = None;
                    self.choose(m, g, everyone, label);
                }
            }
            Now::Roam(_) | Now::Base => {
                self.retry -= dt;
                if self.retry <= 0.0 {
                    self.choose(m, g, everyone, label);
                }
            }
        }
    }

    /// The pick (`pick`), else the roam: a roam on its way goes on, else a start point is drawn (`roam`); with neither, the base
    /// goal's own until the retry time is out, a route of the hunt's or the roam's stopped first.
    fn choose(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str) {
        if let Some(who) = self.pick(m, g, everyone, label) {
            self.now = Now::Hunt(who);
            self.planned = true;
            return;
        }
        self.retry = HUNT_RETRY;
        if matches!(self.now, Now::Roam(_)) && self.planned && m.router.walking() {
            return;
        }
        match roam(m, g, label) {
            Some(p) => {
                self.now = Now::Roam(p);
                self.planned = true;
            }
            None => {
                if self.planned {
                    routes::stop(m, g);
                    self.planned = false;
                }
                self.now = Now::Base;
            }
        }
    }

    /// The hunt's pick (decision 1, logged): the candidates (`candidates`) in their order (`order`, a tie by `m`'s draws), the
    /// first whose route `plan_to` finds, that route started. None when there's no one, or every one was refused.
    fn pick(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], label: &str) -> Option<Who> {
        let cands = candidates(m, everyone);
        let ordered = order(cands, |n| m.random(n));
        let (got, refused) = first(&ordered, |c| plan_to(m, g, c));
        if log_on() {
            let list = ordered.iter().map(|c| {
                let why = refused.iter().find(|(r, _)| r.who == c.who).map_or(String::new(), |&(_, e)| format!(" (refused: {})", says(e)));
                format!("{:?} {:.1} m{why}", c.who, c.d)
            }).collect::<Vec<_>>().join(", ");
            match got {
                Some(c) => println!("t={:.2} brain {label}: BOT_HUNT picks {:?}, {:.1} m off, its own point {} (of {} hostile alive, nearest first: {list}): {}",
                                    m.sim_time, c.who, c.d, routes::label(g, c.point), ordered.len(), route_said(m, g)),
                None if ordered.is_empty() => println!("t={:.2} brain {label}: BOT_HUNT's pick finds no one: no hostile alive", m.sim_time),
                None => println!("t={:.2} brain {label}: BOT_HUNT's pick finds no one: every one of {} hostile alive refused ({list})", m.sim_time, ordered.len()),
            }
        }
        got.map(|c| {
            self.foe = Some((c.who, c.d));
            c.who
        })
    }

    /// The hunt's walk after `who` this frame (GOAL_PURSUE's update, FUN_0002c730, at a run): the route walked within 2 m; at its
    /// end planned again to where the target is now (its start again, 0x2c630), which refused ends the hunt and runs the pick
    /// again (None: the walk of what it chose is the caller's); within 2 m of the target there, straight at it. Moved at a run
    /// with the gun raised.
    fn hunt_walk(&mut self, m: &mut Player, g: &mut Graph, everyone: &[follow::Lead], who: Who, label: &str, dt: f32) -> Option<Out> {
        let l = everyone.iter().find(|l| l.who == who).copied()?;
        let c = Candidate { who, at: l.at, point: l.point, d: m.position.distance(l.at) };
        let mut s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
        if !s.walking && m.position.xz().distance(l.at.xz()) > nav::ARRIVE {
            match plan_to(m, g, &c) {
                Ok(()) => {
                    if log_on() {
                        println!("t={:.2} brain {label}: BOT_HUNT re-plans at its route's end (PURSUE's start again, 0x2c630): {who:?} now {:.1} m off, its own point {}: {}",
                                 m.sim_time, c.d, routes::label(g, c.point), route_said(m, g));
                    }
                    s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
                }
                Err(e) => {
                    if log_on() {
                        println!("t={:.2} brain {label}: BOT_HUNT after {who:?} ends: refused at its route's end, {} m off: {}", m.sim_time, c.d.round(), says(e));
                    }
                    self.planned = false;
                    self.foe = None;
                    self.choose(m, g, everyone, label);
                    return None;
                }
            }
        }
        // (the route's end with the target within 2 m of it: straight at it, the way PURSUE's one-entry route goes)
        let target = if s.walking { s.target } else { l.at };
        self.foe = Some((who, c.d));
        goals::go(m, Some(&*g), target, Move::held(RUN), true, dt);
        Some(Out::Hunts)
    }

    /// The roam's walk to start point `p` this frame: the route walked within 2 m at a run, the gun down; at its end (the point
    /// reached, or the route lost short of it) another start point is drawn (None: the caller walks it), or with none left the
    /// base goal runs.
    fn roam_walk(&mut self, m: &mut Player, g: &mut Graph, p: u32, label: &str, dt: f32) -> Option<Out> {
        let s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
        if s.walking {
            self.foe = None;
            goals::go(m, Some(&*g), s.target, Move::held(RUN), false, dt);
            return Some(Out::Roams);
        }
        if log_on() {
            println!("t={:.2} brain {label}: BOT_ROAM {} {}: draws again", m.sim_time,
                     if s.reached.is_some() { "reaches" } else { "loses its route short of" }, start_label(g, p));
        }
        self.planned = false;
        match roam(m, g, label) {
            Some(q) => {
                self.now = Now::Roam(q);
                self.planned = true;
                None
            }
            None => {
                self.now = Now::Base;
                Some(Out::Base)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::level::WorldPoint;

    /// A candidate `who` (an NPC number) at `d` m.
    fn cand(who: u32, d: f32) -> Candidate {
        Candidate { who: Who::Npc(who, 0), at: Vec3::new(d, 0.0, 0.0), point: Some(0), d }
    }

    /// The order's NPC numbers.
    fn ids(cs: &[Candidate]) -> Vec<u32> {
        cs.iter().map(|c| match c.who {
            Who::Npc(n, _) => n,
            Who::Squad(c) => 100 + c as u32,
        }).collect()
    }

    /// Decision 1: the pick goes nearest first, and draws nothing where no two are at one distance.
    #[test]
    fn the_pick_goes_nearest_first() {
        let mut draws = 0;
        let o = order(vec![cand(1, 20.0), cand(2, 5.0), cand(3, 12.5), cand(4, 40.0)], |_| {
            draws += 1;
            0
        });
        assert_eq!(ids(&o), vec![2, 3, 1, 4]);
        assert_eq!(draws, 0, "no tie: no draw");
    }

    /// Decision 1: candidates at one distance go in the order of the bot's seeded draws (`Player::random`): the same seed gives
    /// the same order every time, other seeds other orders; the nearer one before the tie and the farther after it stay put, and
    /// a tie of three takes two draws.
    #[test]
    fn a_tie_goes_by_the_seeded_draw() {
        let tie = || vec![cand(1, 10.0), cand(2, 10.0), cand(3, 10.0), cand(4, 3.0), cand(5, 30.0)];
        let by_seed = |seed: u32| {
            let mut m = Player::new(OTHER);
            m.rng = seed;
            let mut draws = 0;
            let o = order(tie(), |n| {
                draws += 1;
                m.random(n)
            });
            (ids(&o), draws)
        };
        let (a, draws) = by_seed(0x1234_5678);
        assert_eq!(draws, 2, "a Fisher-Yates shuffle of three");
        assert_eq!((a[0], a[4]), (4, 5), "the nearer and the farther stay put");
        assert_eq!(by_seed(0x1234_5678).0, a, "the same seed: the same order");
        let orders: std::collections::HashSet<Vec<u32>> = (1..200u32).map(|s| by_seed(s.wrapping_mul(0x9E37_79B9) | 1).0).collect();
        assert_eq!(orders.len(), 6, "every order of the three comes from some seed: {orders:?}");
    }

    /// Decision 1: a candidate whose route is refused is struck out and the next one tried; none taken when every one is.
    #[test]
    fn a_refused_candidate_is_struck_out() {
        let o = order(vec![cand(1, 5.0), cand(2, 8.0), cand(3, 9.0)], |_| 0);
        let (got, refused) = first(&o, |c| if c.who == Who::Npc(1, 0) { Err(NoRoute::Unreachable) } else { Ok(()) });
        assert_eq!(got.map(|c| c.who), Some(Who::Npc(2, 0)), "the next one");
        assert_eq!(refused.iter().map(|&(c, e)| (c.who, e)).collect::<Vec<_>>(), vec![(Who::Npc(1, 0), NoRoute::Unreachable)]);
        let (got, refused) = first(&o, |_| Err(NoRoute::NoGoal));
        assert!(got.is_none() && refused.len() == 3, "all refused: no one");
    }

    /// A plain world point named `name` at (x, 0, z) linking to `links` (by name); a start point with `start`.
    fn point(name: u32, x: f32, z: f32, links: &[u32], start: bool) -> WorldPoint {
        WorldPoint { name, kind: if start { 0x1BAF_DC0D } else { 0xF95A_FB93 }, at: Vec3::new(x, 0.0, z), flags: 0xffff_4000, radius: -1.0,
                     links: links.to_vec(), state: nav::VALID, cover: None }
    }

    /// A line of points 10 m apart along x, linked both ways: 0 and 4 start points, a point off by itself (5) at the far end.
    fn line() -> Graph {
        Graph::new(&[point(1, 0.0, 0.0, &[2], true), point(2, 10.0, 0.0, &[1, 3], false), point(3, 20.0, 0.0, &[2, 4], false),
                     point(4, 30.0, 0.0, &[3, 5], false), point(5, 40.0, 0.0, &[4], true), point(6, 40.0, 30.0, &[], false)])
    }

    /// A bot on No Allegiance on point 0.
    fn a_bot() -> Player {
        let mut m = Player::new(OTHER);
        m.position = Vec3::new(0.5, 0.0, 0.0);
        m.team = 7;
        m.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
        m.router.own.point = Some(0);
        m
    }

    /// A character on No Allegiance at node `at` of `line` (its own point that node), alive or not.
    fn someone(g: &Graph, id: u32, at: u32, alive: bool) -> follow::Lead {
        let p = g.nodes[at as usize].at;
        follow::Lead { who: Who::Npc(id, 0), at: p, point: Some(at), class: 1, head: p, hips: p, human: false, team: 7, alive }
    }

    /// The capture's step (s).
    const DT: f32 = 1.0 / 15.0;

    /// One frame of the bot's: the sense step's `next_frame`, then the calm step's update.
    fn frame(m: &mut Player, g: &mut Graph, everyone: &[follow::Lead]) -> Out {
        next_frame(m, "test");
        update(m, g, everyone, "test", DT)
    }

    /// The frames of DT it takes an f32 count up from 0 to reach `t`, summed as the update sums them (45 make a hair under 3 s
    /// in f32, as 90 make a hair under 6: play_slots.rs).
    fn frames_up_to(t: f32) -> usize {
        let (mut s, mut n) = (0.0f32, 0);
        while s < t {
            s += DT;
            n += 1;
        }
        n
    }

    /// The frames of DT it takes an f32 count down from `t` to reach 0 or under.
    fn frames_down_from(t: f32) -> usize {
        let (mut s, mut n) = (t, 0);
        loop {
            s -= DT;
            n += 1;
            if s <= 0.0 {
                return n;
            }
        }
    }

    /// Decision 2: the hunt waits out its 3 s of calm (the base goal runs), then plans a route after the one hostile alive; a frame
    /// it didn't run (a goal over it) starts the count again.
    #[test]
    fn the_hunt_waits_out_its_delay() {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true)];
        let frames = frames_up_to(HUNT_DELAY);
        for k in 0..frames - 1 {
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "frame {k}: the base goal's");
            assert!(m.router.walker.is_none(), "no route yet");
        }
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "3 s of calm: the hunt");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })), "a route to its target's point: {:?}", m.router.dest);
        assert_eq!(m.goals.hunt.name(), Some("BOT_HUNT"));
        assert_eq!(m.goals.hunt.watch().map(|w| w.0), Some(Who::Npc(2, 0)));
        assert_eq!(m.router.asked, RUN, "at a run");
        // (a frame a goal over it ran: the hunt set aside, its start due)
        next_frame(&mut m, "test");
        assert_eq!(m.goals.hunt.name(), None, "not run this frame");
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "the calm counted from 0 again");
    }

    /// `frames` frames with `goal` as the alarm's over the hunt: the sense step's `next_frame`, then `think`'s call of `look`.
    fn under(m: &mut Player, goal: alarm::State, frames: usize) {
        m.goals.alarm = goal;
        for _ in 0..frames {
            next_frame(m, "test");
            look(m, "test", DT);
        }
    }

    /// `frames` frames of a look-around over the hunt: a turn on the spot, INVESTIGATE_GUARD.
    fn looks(m: &mut Player, frames: usize) {
        under(m, alarm::State::guarding(), frames);
    }

    /// #913: a look-around's frames count as calm and are no set-aside: the delay runs through them, past it the hunt goes on
    /// after its target at once, planned again (the look-around reset its route), and one right after another goal starts the
    /// count with its own first frame. Any other goal over the hunt still sets it aside.
    #[test]
    fn a_look_around_counts_as_calm() {
        let mut g = line();
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true)];
        let frames = frames_up_to(HUNT_DELAY);
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "the delay's first frame");
        looks(&mut m, frames);
        assert!(m.router.walker.is_none(), "the look-around plans nothing");
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "the look-around's time counted: the hunt");
        // (past the delay: a look-around's end resets the route, play_alarm.rs `run`)
        looks(&mut m, 3);
        routes::stop(&mut m, &mut g);
        assert_eq!(m.goals.hunt.name(), None, "not run this frame");
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "on again at once, no new 3 s");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })), "planned again: {:?}", m.router.dest);
        // (a goal that isn't a look-around: set aside)
        next_frame(&mut m, "test");
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "the count from 0 again");
        // (a look-around right after another goal, nothing run before it: its first frame counts too)
        let mut m = a_bot();
        next_frame(&mut m, "test");
        looks(&mut m, frames);
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "counted from the look-around's first frame");
    }

    /// #913: a frame of another goal after a look-around sets the hunt aside as ever, and the look-around's time goes with it:
    /// neither the update that follows (`Hunt::run`'s reset) nor another look-around (`look`'s) counts it.
    #[test]
    fn an_interrupted_look_arounds_time_is_dropped() {
        let mut g = line();
        let frames = frames_up_to(HUNT_DELAY);
        // (a look-around long enough for the whole delay, one frame of another goal, then the update: counted from 0)
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true)];
        frame(&mut m, &mut g, &everyone);
        looks(&mut m, frames);
        // (another goal's frame: neither the update nor a look-around)
        next_frame(&mut m, "test");
        for k in 0..frames - 1 {
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "frame {k}: the first look-around's time dropped");
        }
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "a whole delay of its own");
        // (the same with another look-around after that goal: the count starts with its first frame, the first one's gone)
        let mut m = a_bot();
        frame(&mut m, &mut g, &everyone);
        looks(&mut m, frames);
        next_frame(&mut m, "test");
        looks(&mut m, 1);
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "the second look-around's one frame alone counts");
    }

    /// #937: only the turn on the spot counts, whoever the bot is (`look` asks no personality): a walk to a noise,
    /// GOAL_INVESTIGATE, is no look-around in its turn (the phase that looks the same as INVESTIGATE_GUARD's) or its run to the
    /// point, and sets the hunt aside, its count starting again from 0.
    #[test]
    fn a_walk_to_a_noise_starts_the_count_again() {
        let mut g = line();
        let frames = frames_up_to(HUNT_DELAY);
        for walking in [false, true] {
            let mut m = a_bot();
            let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true)];
            frame(&mut m, &mut g, &everyone);
            under(&mut m, alarm::State::investigating(walking), frames);
            for k in 0..frames - 1 {
                assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "walking {walking}, frame {k}: counted from 0 again");
            }
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "walking {walking}: a whole delay of its own");
        }
    }

    /// Decision 1's refusals and decision 8: with no one to hunt (the only hostile dead) the bot roams to a start point drawn at
    /// random (not the one it stands on), and the pick runs again HUNT_RETRY s later: one alive by then is hunted. With no world
    /// point of its own (no walk graph where it stands) neither the hunt nor the roam takes, and the base goal runs.
    #[test]
    fn with_no_one_to_hunt_it_roams() {
        let mut g = line();
        let mut m = a_bot();
        let mut everyone = [follow::Lead::of(&m), someone(&g, 2, 3, false)];
        let frames = frames_up_to(HUNT_DELAY);
        for _ in 0..frames - 1 {
            frame(&mut m, &mut g, &everyone);
        }
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Roams, "no one alive: the roam");
        assert!(matches!(m.router.dest, Some(Dest::Point(4))), "to the other start point: {:?}", m.router.dest);
        assert_eq!(m.goals.hunt.name(), Some("BOT_ROAM"));
        everyone[1].alive = true;
        let retry = frames_down_from(HUNT_RETRY);
        for _ in 0..retry - 1 {
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Roams, "still roaming till the retry");
        }
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts, "the pick again: it hunts");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })));
        // (a target off the graph's way, point 5 linked to nothing: refused, the roam)
        let mut m = a_bot();
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 5, true)];
        for _ in 0..frames - 1 {
            frame(&mut m, &mut g, &everyone);
        }
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Roams, "its only target unreachable: the roam");
        // (no world point of its own: nothing takes)
        let mut m = a_bot();
        m.router.own.point = None;
        let everyone = [follow::Lead::of(&m), someone(&g, 2, 3, true)];
        for _ in 0..frames + 5 {
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Base, "no world point: the base goal's own");
        }
        assert!(m.router.walker.is_none());
    }

    /// A target that dies ends the hunt; the next nearest is picked at once.
    #[test]
    fn a_dead_target_ends_the_hunt() {
        let mut g = line();
        let mut m = a_bot();
        let mut everyone = [follow::Lead::of(&m), someone(&g, 2, 2, true), someone(&g, 3, 4, true)];
        let frames = frames_up_to(HUNT_DELAY);
        for _ in 0..frames {
            frame(&mut m, &mut g, &everyone);
        }
        assert_eq!(m.goals.hunt.watch().map(|w| w.0), Some(Who::Npc(2, 0)), "the nearer one first");
        everyone[1].alive = false;
        assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts);
        assert_eq!(m.goals.hunt.watch().map(|w| w.0), Some(Who::Npc(3, 0)), "the next one at once");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(4), .. })));
    }

    /// Puts `m` on its route's current entry, its own point that entry's: the walk the frames would make (no physics here).
    fn on_entry(m: &mut Player) {
        let Some(e) = m.router.walker.as_ref().and_then(|w| usize::try_from(w.index).ok().and_then(|i| w.entries.get(i)).copied()) else { return };
        m.position = e.at;
        m.router.own.point = e.point.or(m.router.own.point);
    }

    /// Decision 3: at its route's end the hunt plans again to where its target is now (PURSUE's start again, 0x2c630); a
    /// re-plan refused (its target gone where no link goes) ends the hunt, and with the pick refused too the bot roams.
    #[test]
    fn the_hunt_plans_again_at_its_routes_end() {
        let mut g = line();
        let mut m = a_bot();
        let mut everyone = [follow::Lead::of(&m), someone(&g, 2, 2, true)];
        for _ in 0..frames_up_to(HUNT_DELAY) {
            frame(&mut m, &mut g, &everyone);
        }
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(2), .. })), "after point 2: {:?}", m.router.dest);
        // (the target gone on to point 3: the route walked to point 2, then planned again to point 3)
        everyone[1] = someone(&g, 2, 3, true);
        let mut again = false;
        for _ in 0..20 {
            on_entry(&mut m);
            assert_eq!(frame(&mut m, &mut g, &everyone), Out::Hunts);
            if matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })) {
                again = true;
                break;
            }
        }
        assert!(again, "planned again to point 3: {:?}", m.router.dest);
        // (gone on to point 5, which nothing links to: at the route's end the re-plan is refused, the pick too, so the roam)
        everyone[1] = someone(&g, 2, 5, true);
        let mut roams = false;
        for _ in 0..20 {
            on_entry(&mut m);
            if frame(&mut m, &mut g, &everyone) == Out::Roams {
                roams = true;
                break;
            }
        }
        assert!(roams, "the roam once the re-plan and the pick are refused");
        assert!(matches!(m.router.dest, Some(Dest::Point(0 | 4))), "to a start point: {:?}", m.router.dest);
        assert_eq!(m.goals.hunt.name(), Some("BOT_ROAM"));
    }
}
