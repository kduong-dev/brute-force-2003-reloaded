//! A deathmatch bot's close-in (#914, viewer/docs/brain/bots.md "A fight with nothing to do"): Reloaded's own goal for a
//! deathmatch bot (`Brain::bot`, play_brain.rs) whose fight can do nothing, an add-on to the campaign brain it runs (#854).
//!
//! The game's attack goals stand a character whose target is beyond its gun's reach and over the approach's budget
//! (FUN_0002e800: a route under the distance x 1.5 to 2.5): they post EVT_DEBUG1 (93, CANT_ATTACK), which `default` answers
//! with GOAL_HIDE, and with no hide point the attack goal is drawn again every frame (brain/hide.md, "An attack goal that
//! can't hide"). The arenas have no hide points (mp4 alone has cover points), and on mp2 Edward Kingman stood 29 s without a
//! shot against a target 58 m off with a 50 m gun (main 5148d9a9, seven bots, 3 minutes). A goal that can't approach at all
//! (the Seer Slave's 38, the teleport Reloaded doesn't run) does the same without the post. The game's deathmatch has no AI,
//! so what a bot does about it is Reloaded's own:
//!
//!  - **When**: the bot has stood (within `STILL` m) for `CLOSE_AFTER` s of its fight with a target it can't fire at: the
//!    target pick's own bits for it not both set (its contact's sight ray and muzzle line, +0x80 bits 3 and 4: the world's
//!    pair table's for a bot, whatever way it faces, #928; `Sensor::lines_clear`), or the target beyond the gun's reach.
//!    A change of target doesn't start the count over: the pick can go from one target it can't fire at to another every
//!    half second (mp1's Brutus, six times in 3.5 s), and the attack goal each post draws afresh has its chance all the same,
//!    since the start waits while a route of the fight's own is walked (an approach in budget for the new target, ATTACK_VARY's
//!    moves). It waits for a switch of guns under way too (the weapon poll's, play_gun_poll.rs, #931): the new gun may reach.
//!    Goals above the attack goal keep the frame meanwhile (a dodge, a hit reaction, a throw, GOAL_ALERT, GOAL_HIDE);
//!    the stuck rule's ATTACK_GUARD counts towards the time and holds the start.
//!  - **Its start**: the walk is found first and only tested (a route to the target, or to a start point: below); then the
//!    attack goal is ended and erased, as GOAL_ALERT's start erases it (`Goals::attack_erased`) once it has tested its own
//!    route (play_alert.rs `start`), and the route is started. With no walk to be had the attack goal keeps the frame, and the
//!    start is tried again after `bot_hunt::HUNT_RETRY` s.
//!  - **What**: the bot walks to its target's point on a route with no budget, at a run, gun raised, holding fire, planned
//!    again every 4 s (the approach's own timer, FUN_0002e800) and at the route's end.
//!  - **A new target** (the pick's post, FUN_0004a860) is taken up at once, its route planned there and then. The game's post
//!    ends the goal on top whose event is EVT_ENEMY_SEEN (FUN_00022fc0 at 0x4ab28, FUN_00055b10 at 0x4ab2d), and the close-in
//!    stands in the attack goal's place; but ending it at each post would stand the bot a frame and draw the attack goal again
//!    each time the pick flaps, so the walk goes on to the new target instead. One it can fire at ends it as below.
//!  - **Its end**: the target within `WITHIN` of the reach (the gun in hand's, read each frame, so the weapon poll's switch to a
//!    longer gun counts at once: play_gun_poll.rs, #931) with its sight ray and muzzle line clear (the pick's bits, as for the
//!    count), so that the attack goal is drawn again that frame from the queued EVT_ENEMY_SEEN; no EVT_ENEMY_SEEN queued (the
//!    target given up or gone); a REPOSITION or PURSUE the give-up drew; the fight over (no contact left, `fight_over`); the bot
//!    dead (`dead`); or the route's end next to the target.
//!  - **No route** to the target (mp7's raised floors, #858): a walk to a start point drawn as the hunt's roam draws one
//!    (play_bot_hunt.rs `draw_start`), the target tried again every 3 s, the hunt's retry.
//!
//! Test hooks: BF_BRAIN_LOG=1 (the start with its distance, reach and walk, a refused start, each new route and each new target
//! taken up, the walk to a start point, the end and why); BF_GOAL_WATCH names the goal BOT_CLOSE_IN.

use bf_viewer::bf::nav::{self, Dest, Graph, NoRoute};

use super::goals::Move;
use super::*;

/// How long (s) of its fight a bot stands with a target it can't fire at before it closes in. Reloaded's own (#914): past the
/// 3.75 s a blocked sight or muzzle line takes to be given up for REPOSITION or PURSUE (FUN_0002e330, `LOST_SIGHT`), the
/// brain's own answer, and well within the ticket's 10 s.
pub const CLOSE_AFTER: f32 = 5.0;
/// How far (m) a bot can have moved from where it began to stand and still be standing. Reloaded's own (#914): past the
/// couple of metres a dodge takes it out and back.
const STILL: f32 = 3.0;
/// The share of the held gun's reach the close-in brings its target within before the fight is given back. Reloaded's own
/// (#914): inside the edge, so that a step back of the target doesn't start the stand again.
const WITHIN: f32 = 0.9;
/// A break in the fight's frames over this (s) starts the stand's count over: a calm spell, a hide. Reloaded's own (#914):
/// past a dodge or a hit reaction.
const GAP: f32 = 2.0;
/// The close-in's pace: FUN_0004d970's mode 3, a run, the hunt's (#810, the product owner's decision 5).
const RUN: i32 = 3;

/// A bot's close-in (`Goals::close`; see the module notes).
#[derive(Clone, Copy, Debug, Default)]
pub struct CloseIn {
    /// where it began to stand
    anchor: Vec3,
    /// how long it has stood with a target it can't fire at (s of its fight's frames)
    stood: f32,
    /// its time (`Player::sim_time`) at the last frame of its fight counted or walked
    at: f32,
    /// what it walks, once it closes in
    walk: Walk,
    /// the target its walk was planned for (the pick's, play_brain.rs `Brain::target`), while it walks: another one is the
    /// pick's post about a new target, taken up at once (`walk_on`)
    who: Option<Who>,
    /// s before the route to the target is planned again, or (standing, refused) before it may start again
    replan: f32,
}

/// What a close-in walks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Walk {
    /// standing: nothing
    #[default]
    None,
    /// to the target
    Target,
    /// to a start point (its node), no route to the target found
    Start(u32),
}

/// Whether BF_BRAIN_LOG is set (the brains' log, which the close-in's lines go to).
fn log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_BRAIN_LOG").is_ok())
}

impl CloseIn {
    /// Its name while it walks, for the log and BF_GOAL_WATCH (play_goals.rs `Goals::now_name`).
    pub fn name(&self) -> Option<&'static str> {
        match self.walk {
            Walk::None => None,
            Walk::Target => Some("BOT_CLOSE_IN"),
            Walk::Start(_) => Some("BOT_CLOSE_IN: to a start point"),
        }
    }

    /// Whether it walks (to its target or a start point).
    fn walks(&self) -> bool {
        self.walk != Walk::None
    }
}

/// The held gun's reach `reach` (m, `vary::gun_reach`) for the log: none for a character with no gun in Reloaded's hand, whose
/// reach is taken as endless (`gun_reach`'s f32::MAX).
fn reach_said(reach: f32) -> String {
    if reach == f32::MAX { "it holds no gun, so it has no reach".to_string() } else { format!("its gun reaches {reach:.0} m") }
}

/// A route on `g` from `m`'s own point to `foe`'s own point, with no budget: GOAL_PURSUE's start (0x2c630) for the close-in,
/// refused where either has no world point or the search finds no way, or where the way is the straight one the bot was held
/// on from here (#933, `routes::no_way`). `go`: the route started (`routes::plan`, the approach's
/// stop point let go), else only tested (`routes::find_way`, by the pads it may take; as GOAL_ALERT's start tests its route before it ends the running
/// goal, play_alert.rs `start`).
fn route(m: &mut Player, g: &mut Graph, foe: &goals::Foe, go: bool) -> Result<(), NoRoute> {
    if m.router.own.point.is_none() {
        return Err(NoRoute::NoStart);
    }
    if foe.point.is_none() {
        return Err(NoRoute::NoGoal);
    }
    let to = Dest::Character { at: foe.at, point: foe.point };
    if routes::no_way(m, to) {
        return Err(NoRoute::Unreachable);
    }
    if !go {
        return routes::find_way(m, g, m.router.own.point, to, None).map(|_| ());
    }
    routes::plan(m, g, to, "BOT_CLOSE_IN (#914)")?;
    m.router.stop = None;
    Ok(())
}

/// A route on `g` from `m`'s own point to start point `p`, started or only tested (`go`, as `route`).
fn to_start(m: &mut Player, g: &mut Graph, p: u32, go: bool) -> Result<(), NoRoute> {
    let to = Dest::Point(p);
    if !go {
        return routes::find_way(m, g, m.router.own.point, to, None).map(|_| ());
    }
    routes::plan(m, g, to, "BOT_CLOSE_IN to a start point (#914)")?;
    m.router.stop = None;
    Ok(())
}

/// The walk to `foe` for `m`: its route (`route`), or with none a start point drawn as the roam draws one
/// (`bot_hunt::draw_start`), started or only tested (`go`). The walk (`Walk::None` with neither) and what the log says of the
/// way it came to it: nothing for a route to the target, else why there's none and the start point's draw.
fn seek(m: &mut Player, g: &mut Graph, foe: &goals::Foe, go: bool) -> (Walk, String) {
    let e = match route(m, g, foe, go) {
        Ok(()) => return (Walk::Target, String::new()),
        Err(e) => e,
    };
    let drawn = bot_hunt::draw_start(m, g, |m, g, p| to_start(m, g, p, go));
    let no_route = format!("no route to {:?} ({e:?})", foe.who);
    match drawn.got {
        Some(p) => (Walk::Start(p), format!("{no_route}: to a start point, {} (drawn of {} start points{})", bot_hunt::start_label(g, p), drawn.of,
                                            if drawn.refused.is_empty() { String::new() } else { format!(", {} refused first", drawn.refused.len()) })),
        None => (Walk::None, format!("{no_route}, and no start point to go to ({} away from it{})", drawn.of,
                                     if drawn.refused.is_empty() { String::new() } else { format!("; refused: {}", drawn.refusals(g)) })),
    }
}

/// The route `m` walks, for the log: its entries and the metres left to walk.
fn route_said(m: &Player, g: &Graph) -> String {
    m.router.walker.as_ref().map_or("no route".to_string(), |w| format!("a route of {} entries, {:.1} m to walk", w.entries.len(), w.remaining(g, m.position)))
}

/// One frame of the close-in for `m`, at the attack goal's place in its brain (play_brain.rs `think`, a deathmatch bot's
/// only): `foe` the target of the fight (None: no fight's event queued, or no target), `guard` whether the stuck rule's
/// ATTACK_GUARD runs, `cover` the brain's cover goals' state (let go when it closes in), `g` the level's points, `label` its
/// name for the log. Whether it can fire at its target is the target pick's own bits (`Sensor::lines_clear`) and the held
/// gun's reach. True when it walked: the frame is the close-in's (the caller holds fire, gun up).
pub fn update(m: &mut Player, g: &mut Graph, cover: &mut cover::Cover, foe: Option<goals::Foe>, guard: bool, label: &str, dt: f32) -> bool {
    let mut s = m.goals.close;
    let out = s.run(m, g, cover, foe, guard, label, dt);
    m.goals.close = s;
    out
}

/// The fight is over for `m` (no contact left: play_brain.rs `fight_ended`, which every brain's step runs then): a bot's
/// close-in goes with it, a walk ended (logged under `label`) and its route stopped, and the stand's count with it, so that
/// nothing of this fight is left for the next one (#914's review: a walk left over was ended by the next fight's first frame,
/// dropping the route of a roam it was on, or walked on with no stand). Nothing for a brain that isn't a bot's: its close-in
/// never ran.
pub fn fight_over(m: &mut Player, g: Option<&mut Graph>, label: &str) {
    let mut s = std::mem::take(&mut m.goals.close);
    s.end(m, g, label, "the fight is over: no contact left");
}

/// A dead bot's close-in ends (play.rs `update_player`, beside `cover::dead`, each frame it lies dead): its walk logged once
/// and its route stopped, as the brain's stop ends the goal that runs (inferred, as `cover::dead` has it). The respawn makes
/// the bot again with none (play_slots.rs `remake_bot`).
pub fn dead(m: &mut Player, g: Option<&mut Graph>) {
    if !m.goals.close.walks() {
        return;
    }
    let label = m.brain.as_ref().map_or_else(|| unit_name(m), |b| b.label().to_string());
    let mut s = std::mem::take(&mut m.goals.close);
    s.end(m, g, &label, "it is dead");
}

impl CloseIn {
    /// `update` on the state taken out of `m`.
    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, m: &mut Player, g: &mut Graph, cover: &mut cover::Cover, foe: Option<goals::Foe>, guard: bool, label: &str, dt: f32) -> bool {
        // (the pick gave its target up and REPOSITION or PURSUE runs on its event: the brain's own walk, its route its own)
        if m.goals.pursuing() {
            if self.walks() && log_on() {
                println!("t={:.2} brain {label}: BOT_CLOSE_IN ends: its target given up, {} runs on the pick's EVT_TGT_LOST_SIGHT or EVT_SHOT_BLOCKAGE \
                          (FUN_0002e330)", m.sim_time, m.goals.now_name());
            }
            *self = CloseIn::default();
            return false;
        }
        let Some(foe) = foe else {
            self.end(m, Some(g), label, "no EVT_ENEMY_SEEN queued: its target given up or gone");
            return false;
        };
        if m.sim_time - self.at > GAP {
            self.end(m, Some(g), label, &format!("a break of {:.1} s in the fight", m.sim_time - self.at));
            (self.anchor, self.stood) = (m.position, 0.0);
        }
        self.at = m.sim_time;
        self.replan -= dt;
        let apart = foe.hips.distance(missile::root_point(m));
        let reach = vary::gun_reach(m);
        // (the pick's own bits for the target, whatever way the bot faces, #928: a walking bot faces its route)
        let lines = m.sensor.lines_clear(foe.who);
        if !self.walks() {
            if (lines && apart <= reach) || m.position.distance(self.anchor) > STILL {
                (self.anchor, self.stood) = (m.position, 0.0);
                return false;
            }
            self.stood += dt;
            // (a route of the fight's own walked: the approach, ATTACK_VARY's moves, the cover goal's dash, the Molotov Mutant's run;
            // and the Molotov Mutant toggled for his run never ends it, play_special_goals.rs; a switch of guns under way, #931: the
            // new gun's reach decides once it is in hand)
            if self.stood < CLOSE_AFTER || self.replan > 0.0 || guard || m.router.walking() || m.goals.special.busy() || m.switching.is_some() {
                return false;
            }
            return self.start(m, g, cover, foe, apart, reach, label, dt);
        }
        if lines && apart <= reach * WITHIN {
            self.end(m, Some(g), label, &format!("{:?} {apart:.1} m off, its sight ray and muzzle line clear: the fight's again", foe.who));
            (self.anchor, self.stood) = (m.position, 0.0);
            return false;
        }
        // (the stuck rule dropped the route and stands it guard: the walk takes up after)
        if guard {
            return false;
        }
        self.walk_on(m, g, cover, foe, apart, label, dt)
    }

    /// The close-in starts: its walk found and only tested (`seek`), then the attack goal ended and erased (`erase`, as
    /// GOAL_ALERT's start does once its route is tested, play_alert.rs `start`: its cover point let go with it), the walk's
    /// route started and its first step. False, the attack goal untouched and the frame its own, where there's no walk (no
    /// route to the target and no start point): it tries again after `bot_hunt::HUNT_RETRY` s.
    #[allow(clippy::too_many_arguments)]
    fn start(&mut self, m: &mut Player, g: &mut Graph, cover: &mut cover::Cover, foe: goals::Foe, apart: f32, reach: f32, label: &str, dt: f32) -> bool {
        let stood = format!("stood {CLOSE_AFTER} s with {:?} {apart:.1} m off, which it can't fire at ({})", foe.who, reach_said(reach));
        let (walk, said) = seek(m, g, &foe, false);
        if walk == Walk::None {
            if log_on() {
                println!("t={:.2} brain {label}: {stood}: BOT_CLOSE_IN finds {said}: its attack goal goes on, tried again in {} s", m.sim_time,
                         bot_hunt::HUNT_RETRY);
            }
            self.replan = bot_hunt::HUNT_RETRY;
            return false;
        }
        if log_on() {
            println!("t={:.2} brain {label}: {stood}: BOT_CLOSE_IN (#914, Reloaded's own), its attack goal ended and erased", m.sim_time);
        }
        self.erase(m, g, cover);
        let started = match walk {
            Walk::Start(p) => to_start(m, g, p, true),
            _ => route(m, g, &foe, true),
        };
        if let Err(e) = started {
            // (the same search as the test's, from the same place in the same frame, so not expected; never seen in the runs:
            // the attack goal, erased, is drawn again from the queued EVT_ENEMY_SEEN)
            if log_on() {
                println!("t={:.2} brain {label}: BOT_CLOSE_IN's route, found by its test, is refused now ({e:?}): its attack goal is drawn again", m.sim_time);
            }
            self.replan = bot_hunt::HUNT_RETRY;
            return false;
        }
        if log_on() {
            let way = if said.is_empty() { format!("to {:?}", foe.who) } else { format!("finds {said}") };
            println!("t={:.2} brain {label}: BOT_CLOSE_IN {way}: {}", m.sim_time, route_said(m, g));
        }
        self.walk = walk;
        self.who = Some(foe.who);
        self.replan = if walk == Walk::Target { goals::REPLAN } else { bot_hunt::HUNT_RETRY };
        self.step(m, g, foe, apart, label, dt)
    }

    /// The close-in goes on: the attack goal, drawn over it meanwhile (the stuck rule's guard), erased again; a new target taken
    /// up at once, its walk planned there and then (`seek`: none ends it); else a new route to the target every 4 s and at the
    /// route's end, and the target tried again every 3 s from a walk to a start point; and the step.
    #[allow(clippy::too_many_arguments)]
    fn walk_on(&mut self, m: &mut Player, g: &mut Graph, cover: &mut cover::Cover, foe: goals::Foe, apart: f32, label: &str, dt: f32) -> bool {
        if m.goals.attack.is_some() {
            self.erase(m, g, cover);
        }
        if self.who != Some(foe.who) {
            let was = self.who.replace(foe.who);
            let (walk, said) = seek(m, g, &foe, true);
            if walk == Walk::None {
                self.end(m, Some(g), label, &format!("the pick's new target (it walked to {was:?}): {said}"));
                (self.anchor, self.stood) = (m.position, CLOSE_AFTER);
                self.replan = bot_hunt::HUNT_RETRY;
                return false;
            }
            self.walk = walk;
            self.replan = if walk == Walk::Target { goals::REPLAN } else { bot_hunt::HUNT_RETRY };
            if log_on() {
                let way = if said.is_empty() { String::new() } else { format!(", {said}") };
                println!("t={:.2} brain {label}: BOT_CLOSE_IN takes up {:?} {apart:.1} m off, the pick's new target (it walked to {was:?}; FUN_0004a860's post){way}: {}",
                         m.sim_time, foe.who, route_said(m, g));
            }
            return self.step(m, g, foe, apart, label, dt);
        }
        let far = m.position.xz().distance(foe.at.xz()) > nav::ARRIVE;
        match self.walk {
            Walk::Target if far && (self.replan <= 0.0 || !m.router.walking()) => match route(m, g, &foe, true) {
                Ok(()) => {
                    self.replan = goals::REPLAN;
                    if log_on() {
                        println!("t={:.2} brain {label}: BOT_CLOSE_IN plans again: {:?} {apart:.1} m off: {}", m.sim_time, foe.who, route_said(m, g));
                    }
                }
                // (the target's gone where no link goes: the route walked on; with none, the fight's again)
                Err(_) => self.replan = goals::REPLAN,
            },
            Walk::Start(_) if self.replan <= 0.0 => {
                self.replan = bot_hunt::HUNT_RETRY;
                if route(m, g, &foe, true).is_ok() {
                    self.walk = Walk::Target;
                    self.replan = goals::REPLAN;
                    if log_on() {
                        println!("t={:.2} brain {label}: BOT_CLOSE_IN has a route to {:?} again: {}", m.sim_time, foe.who, route_said(m, g));
                    }
                }
            }
            _ => {}
        }
        self.step(m, g, foe, apart, label, dt)
    }

    /// One step along the walk (FUN_00026d80 at 2 m), at a run with the gun up; at its end it gives the fight back (false).
    fn step(&mut self, m: &mut Player, g: &mut Graph, foe: goals::Foe, apart: f32, label: &str, dt: f32) -> bool {
        let s = routes::step(m, g, nav::ARRIVE, nav::ARRIVE);
        if !s.walking {
            let what = match self.walk {
                Walk::Start(_) => "at the start point".to_string(),
                _ => format!("at its route's end, {:?} {apart:.1} m off", foe.who),
            };
            self.end(m, Some(g), label, &what);
            (self.anchor, self.stood) = (m.position, 0.0);
            self.replan = bot_hunt::HUNT_RETRY;
            return false;
        }
        goals::go(m, Some(&*g), s.target, Move::held(RUN), true, dt);
        m.goals.note_foe(foe.who, foe.at.distance(m.position));
        true
    }

    /// The attack goal ended and erased for the close-in (`Goals::attack_erased`), its cover point let go with its route
    /// (`cover::end`).
    fn erase(&mut self, m: &mut Player, g: &mut Graph, cover: &mut cover::Cover) {
        cover::end(cover, m, Some(g));
        m.goals.attack_erased();
    }

    /// The close-in ends, if one walks: its route stopped (with the level's points `g`), the end logged with `why`.
    fn end(&mut self, m: &mut Player, g: Option<&mut Graph>, label: &str, why: &str) {
        if !self.walks() {
            return;
        }
        self.walk = Walk::None;
        self.who = None;
        self.replan = 0.0;
        m.router.stop = None;
        if let Some(g) = g {
            routes::stop(m, g);
        }
        if log_on() {
            println!("t={:.2} brain {label}: BOT_CLOSE_IN ends: {why}", m.sim_time);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::level::WorldPoint;

    /// The capture's step (s).
    const DT: f32 = 1.0 / 15.0;

    /// A world point named `name` at (x, 0, z) linking to `links` (by name): a plain one, or a start point with `start`.
    fn point(name: u32, x: f32, links: &[u32], start: bool) -> WorldPoint {
        WorldPoint { name, kind: if start { 0x1BAF_DC0D } else { 0xF95A_FB93 }, at: Vec3::new(x, 0.0, 0.0), flags: 0xffff_4000, radius: -1.0,
                     links: links.to_vec(), state: nav::VALID, cover: None }
    }

    /// Points 10 m apart along x, linked both ways (nodes 0 to 4 at 0 to 40 m; node 4 a start point with `start`), and a point
    /// off by itself (node 5) at 200 m.
    fn line(start: bool) -> Graph {
        let mut p: Vec<_> = (0..5u32).map(|i| point(i + 1, 10.0 * i as f32, &[i, i + 2], start && i == 4)).collect();
        p.push(point(9, 200.0, &[], false));
        Graph::new(&p)
    }

    /// A bot on point 0 with a gun reaching 15 m.
    fn a_bot() -> Player {
        let mut m = Player::new(OTHER);
        m.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
        m.router.own.point = Some(0);
        hide::set_test_reach(&mut m, Some(15.0));
        m
    }

    /// The target the tests' fights are about, unless they say another.
    const FOE: Who = Who::Npc(2, 0);

    /// Target `who`, `at` m along x, whose own world point is node `node` of `line`.
    fn foe_of(who: Who, node: u32, at: f32) -> goals::Foe {
        let p = Vec3::new(at, 0.0, 0.0);
        goals::Foe { who, at: p, point: Some(node), hips: p, blocked: 0.0, human: false }
    }

    /// `FOE` `at` m along x on node `node`.
    fn foe(node: u32, at: f32) -> goals::Foe {
        foe_of(FOE, node, at)
    }

    /// `who` a contact of `m`'s, its sight ray and muzzle line both clear or both cut (`clear`) as the sense step left them.
    fn sees(m: &mut Player, who: Who, clear: bool) {
        m.sensor.remember(who, Vec3::ZERO);
        m.sensor.set_lines(who, clear, clear);
    }

    /// One frame of `m`'s fight, its clock stepped on first.
    fn frame(m: &mut Player, g: &mut Graph, f: Option<goals::Foe>) -> bool {
        m.sim_time += DT;
        update(m, g, &mut cover::Cover::default(), f, false, "test", DT)
    }

    /// The frames of DT an f32 count up from 0 takes to reach `t`, summed as `run` sums them.
    fn frames_up_to(t: f32) -> usize {
        let (mut s, mut n) = (0.0f32, 0);
        while s < t {
            s += DT;
            n += 1;
        }
        n
    }

    /// Standing with a target beyond the gun's reach, the bot closes in after CLOSE_AFTER s: the attack goal erased, a route to
    /// the target's point with no budget, walked holding fire.
    #[test]
    fn it_closes_in_after_standing() {
        let mut g = line(false);
        let mut m = a_bot();
        m.goals.attack = Some(goals::GOAL_ATTACK_VARY);
        sees(&mut m, FOE, true);
        let f = foe(4, 40.0);
        let frames = frames_up_to(CLOSE_AFTER);
        for k in 0..frames - 1 {
            assert!(!frame(&mut m, &mut g, Some(f)), "frame {k}: the attack goal's");
            assert_eq!(m.goals.attack, Some(goals::GOAL_ATTACK_VARY));
        }
        assert!(frame(&mut m, &mut g, Some(f)), "5 s standing: it closes in");
        assert!(m.goals.attack.is_none() && m.goals.fight_held, "the attack goal erased");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(4), .. })), "a route to its target: {:?}", m.router.dest);
        assert_eq!((m.goals.close.name(), m.router.asked), (Some("BOT_CLOSE_IN"), RUN));
        // (within 90% of the reach with both lines clear: the fight's again, the route gone)
        let near = foe(1, 13.0);
        assert!(!frame(&mut m, &mut g, Some(near)), "13 m off, under 0.9 x 15: given back");
        assert!(m.router.walker.is_none() && m.goals.close.name().is_none());
    }

    /// A target it can fire at (the pick's two bits set, within reach), or a move of over STILL m, starts the count again; a
    /// target within reach whose sight ray and muzzle line are cut does not, and neither does one in the last 10% of the reach
    /// (14 of 15 m) while it walks; a route of the fight's own holds the start.
    #[test]
    fn a_shot_or_a_move_starts_the_count_again() {
        let mut g = line(false);
        let mut m = a_bot();
        let f = foe(1, 10.0);
        sees(&mut m, FOE, true);
        let frames = frames_up_to(CLOSE_AFTER);
        for _ in 0..3 * frames {
            assert!(!frame(&mut m, &mut g, Some(f)), "it can fire: never");
        }
        assert_eq!(m.goals.close.stood, 0.0);
        m.sensor.set_lines(FOE, false, false);
        for _ in 0..frames - 1 {
            assert!(!frame(&mut m, &mut g, Some(f)));
        }
        m.position.x = STILL + 0.5;
        assert!(!frame(&mut m, &mut g, Some(f)), "moved: the count from 0");
        assert_eq!(m.goals.close.stood, 0.0);
        m.position.x = 0.0;
        (m.goals.close.anchor, m.goals.close.stood) = (m.position, 0.0);
        for k in 0..frames - 1 {
            assert!(!frame(&mut m, &mut g, Some(f)), "frame {k}");
        }
        // (a route of the fight's own, an approach, walked: it waits)
        routes::plan(&mut m, &mut g, Dest::Point(2), "test").expect("a route");
        assert!(!frame(&mut m, &mut g, Some(f)), "the fight walks a route of its own: no start");
        routes::stop(&mut m, &mut g);
        assert!(frame(&mut m, &mut g, Some(f)), "no line for 5 s: it closes in");
        // (14 m is inside the reach but not 90% of it: it walks on)
        let edge = foe(1, 14.0);
        m.sensor.set_lines(FOE, true, true);
        assert!(frame(&mut m, &mut g, Some(edge)));
    }

    /// The weapon poll's switch to a longer gun (#931, play_gun_poll.rs) changes the reach the close-in reads each frame: a target
    /// the new gun reaches starts a stand's count again, so the bot never runs, and gives the fight back in that frame of a walk.
    #[test]
    fn a_switch_to_a_longer_gun_gives_the_fight_back() {
        let mut g = line(false);
        let f = foe(4, 40.0);
        let frames = frames_up_to(CLOSE_AFTER);
        for walked in [false, true] {
            let mut m = a_bot();
            m.goals.attack = Some(goals::GOAL_ATTACK_VARY);
            sees(&mut m, FOE, true);
            let ran = (0..if walked { frames + 5 } else { frames - 1 }).filter(|_| frame(&mut m, &mut g, Some(f))).count();
            assert_eq!(ran > 0, walked);
            hide::set_test_reach(&mut m, Some(90.0));
            assert!(!frame(&mut m, &mut g, Some(f)), "40 m off, within the new gun's 90");
            assert_eq!((m.goals.close.stood, m.goals.close.name(), m.router.walker.is_none()), (0.0, None, true));
        }
    }

    /// A switch of guns under way holds the start (#931): the bot stands it out past CLOSE_AFTER, then closes in at once where the
    /// new gun doesn't reach either, and not where it does.
    #[test]
    fn a_switch_under_way_holds_the_start() {
        let mut g = line(false);
        let f = foe(4, 40.0);
        for (reach, closes) in [(90.0, false), (20.0, true)] {
            let mut m = a_bot();
            m.goals.attack = Some(goals::GOAL_ATTACK_VARY);
            sees(&mut m, FOE, true);
            m.switching = Some(Switching { to: 1, time: 0.0, dropped: false, grabbed: false });
            assert!((0..frames_up_to(CLOSE_AFTER) + 10).all(|_| !frame(&mut m, &mut g, Some(f))), "it stands the switch out");
            assert_eq!(m.goals.attack, Some(goals::GOAL_ATTACK_VARY), "its attack goal kept");
            m.switching = None;
            hide::set_test_reach(&mut m, Some(reach));
            assert_eq!(frame(&mut m, &mut g, Some(f)), closes, "a gun reaching {reach} m, the target 40 m off");
        }
    }

    /// The fight's event gone ends the close-in and its route; a target no link reaches with no start point to go to refuses
    /// the start, the attack goal kept; and a break in the fight's frames starts the count over.
    #[test]
    fn it_ends_with_the_fight_and_keeps_to_refusals() {
        let mut g = line(false);
        let mut m = a_bot();
        sees(&mut m, FOE, false);
        let f = foe(4, 40.0);
        for _ in 0..frames_up_to(CLOSE_AFTER) {
            frame(&mut m, &mut g, Some(f));
        }
        assert_eq!(m.goals.close.name(), Some("BOT_CLOSE_IN"));
        assert!(!frame(&mut m, &mut g, None), "no EVT_ENEMY_SEEN queued");
        assert!(m.router.walker.is_none() && m.goals.close.name().is_none());
        // (point 9 is linked to nothing: no route, and this graph has no start point to go to instead)
        let off = foe(5, 200.0);
        let mut m = a_bot();
        m.goals.attack = Some(goals::GOAL_ATTACK_VARY);
        sees(&mut m, FOE, true);
        for _ in 0..frames_up_to(CLOSE_AFTER) + 5 {
            assert!(!frame(&mut m, &mut g, Some(off)), "refused: the frame stays the fight's");
        }
        assert!(m.router.walker.is_none());
        assert!(m.goals.attack == Some(goals::GOAL_ATTACK_VARY) && !m.goals.fight_held, "the attack goal kept: {:?}", m.goals.attack);
        assert!(m.goals.close.replan > 0.0, "tried again after HUNT_RETRY s");
        // (nothing counted while the fight isn't run for over GAP s)
        let mut m = a_bot();
        sees(&mut m, FOE, false);
        for _ in 0..frames_up_to(CLOSE_AFTER) - 1 {
            frame(&mut m, &mut g, Some(f));
        }
        m.sim_time += GAP + 1.0;
        assert!(!frame(&mut m, &mut g, Some(f)), "after the break the count starts over");
        assert!((m.goals.close.stood - DT).abs() < 1e-6, "{}", m.goals.close.stood);
    }

    /// With no route to its target, the bot walks to a start point drawn as the roam draws one, and takes the target's route up
    /// once there is one.
    #[test]
    fn with_no_route_it_walks_to_a_start_point() {
        let mut g = line(true);
        let mut m = a_bot();
        m.goals.attack = Some(goals::GOAL_ATTACK_VARY);
        sees(&mut m, FOE, true);
        let off = foe(5, 200.0);
        for k in 0..frames_up_to(CLOSE_AFTER) - 1 {
            assert!(!frame(&mut m, &mut g, Some(off)), "frame {k}");
        }
        assert!(frame(&mut m, &mut g, Some(off)), "no route to it: to a start point");
        assert_eq!(m.goals.close.name(), Some("BOT_CLOSE_IN: to a start point"));
        assert!(matches!(m.router.dest, Some(Dest::Point(4))), "{:?}", m.router.dest);
        assert!(m.goals.attack.is_none(), "the attack goal erased once the walk was found");
        // (a target the links reach again, after the retry's 3 s: its route taken up)
        let back = foe(3, 30.0);
        for _ in 0..=frames_up_to(bot_hunt::HUNT_RETRY) {
            assert!(frame(&mut m, &mut g, Some(back)));
        }
        assert_eq!(m.goals.close.name(), Some("BOT_CLOSE_IN"));
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })), "{:?}", m.router.dest);
    }

    /// Held on the straight way to a target with its own world point (#933, play_routes.rs `walk_held`), the bot has no route to
    /// it from there and walks to a start point, instead of into the same wall again.
    #[test]
    fn a_target_it_was_held_on_the_way_to_has_no_route() {
        let near = foe(0, 5.0);
        let closes = |held: bool| {
            let mut g = line(true);
            let mut m = a_bot();
            m.goals.attack = Some(goals::GOAL_ATTACK_VARY);
            sees(&mut m, FOE, false);
            if held {
                routes::mark_no_way(&mut m, near.at);
            }
            (0..frames_up_to(CLOSE_AFTER)).for_each(|_| {
                frame(&mut m, &mut g, Some(near));
            });
            m.router.dest
        };
        assert!(matches!(closes(false), Some(Dest::Character { point: Some(0), .. })), "{:?}", closes(false));
        assert!(matches!(closes(true), Some(Dest::Point(4))), "{:?}", closes(true));
    }

    /// The pick's new target (#914's review, B1) is taken up at once, its route planned there and then; a new one it can fire
    /// at (both its bits set and within 90% of the reach) ends the walk at once, whatever way the bot faces.
    #[test]
    fn a_new_target_is_taken_up_at_once() {
        let mut g = line(false);
        let mut m = a_bot();
        sees(&mut m, FOE, false);
        for _ in 0..frames_up_to(CLOSE_AFTER) {
            frame(&mut m, &mut g, Some(foe(4, 40.0)));
        }
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(4), .. })));
        // (another one 30 m off, both its lines clear but beyond the reach: the walk goes to it at once)
        let other = Who::Npc(3, 0);
        sees(&mut m, other, true);
        assert!(frame(&mut m, &mut g, Some(foe_of(other, 3, 30.0))), "walked on");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })), "planned to the new target at once: {:?}", m.router.dest);
        assert_eq!(m.goals.close.who, Some(other));
        // (a third 10 m off with its lines clear: the fight's again; the bot faces its route, away from it)
        let third = Who::Npc(4, 0);
        sees(&mut m, third, true);
        m.yaw = std::f32::consts::PI;
        assert!(!frame(&mut m, &mut g, Some(foe_of(third, 1, 10.0))), "given back");
        assert!(m.goals.close.name().is_none() && m.router.walker.is_none());
    }

    /// The fight's end (#914's review, B2) and a death leave nothing of the close-in: no name, no walk, no count, no route.
    #[test]
    fn the_fight_over_or_a_death_ends_it() {
        let mut g = line(false);
        let mut m = a_bot();
        sees(&mut m, FOE, false);
        for _ in 0..frames_up_to(CLOSE_AFTER) {
            frame(&mut m, &mut g, Some(foe(4, 40.0)));
        }
        assert_eq!(m.goals.close.name(), Some("BOT_CLOSE_IN"));
        fight_over(&mut m, Some(&mut g), "test");
        assert!(m.goals.close.name().is_none() && m.goals.close.stood == 0.0 && m.router.walker.is_none(), "{:?}", m.goals.close);
        // (the next fight stands its 5 s again)
        for _ in 0..frames_up_to(CLOSE_AFTER) - 1 {
            assert!(!frame(&mut m, &mut g, Some(foe(4, 40.0))));
        }
        assert!(frame(&mut m, &mut g, Some(foe(4, 40.0))), "closes in after its own 5 s");
        dead(&mut m, Some(&mut g));
        assert!(m.goals.close.name().is_none() && m.router.walker.is_none(), "{:?}", m.goals.close);
    }

    /// The target pick's give-up (EVT_TGT_LOST_SIGHT or EVT_SHOT_BLOCKAGE) drew PURSUE: the close-in ends, the frame and the
    /// route are the chase's own (its route kept), and the count starts over.
    #[test]
    fn a_give_up_ends_it_and_leaves_the_chase_its_route() {
        let mut g = line(false);
        let mut m = a_bot();
        sees(&mut m, FOE, false);
        for _ in 0..frames_up_to(CLOSE_AFTER) {
            frame(&mut m, &mut g, Some(foe(4, 40.0)));
        }
        assert_eq!(m.goals.close.name(), Some("BOT_CLOSE_IN"));
        // (PURSUE's start planned its own route, to point 3)
        goals::set_pursuing(&mut m);
        routes::plan(&mut m, &mut g, Dest::Point(3), "test PURSUE").expect("a route");
        assert!(!frame(&mut m, &mut g, Some(foe(4, 40.0))), "the chase's frame");
        assert!(m.goals.close.name().is_none() && m.goals.close.stood == 0.0, "{:?}", m.goals.close);
        assert!(matches!(m.router.dest, Some(Dest::Point(3))) && m.router.walker.is_some(), "PURSUE's route kept: {:?}", m.router.dest);
    }
}
