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
//!  - **When**: the bot has stood (within `STILL` m) for `CLOSE_AFTER` s of its fight with a target it can't fire at: not
//!    seen, its muzzle line blocked, or beyond the gun's reach. Goals above the attack goal keep the frame meanwhile (a
//!    dodge, a hit reaction, a throw, GOAL_ALERT, GOAL_HIDE); the stuck rule's ATTACK_GUARD counts towards the time and
//!    holds the start.
//!  - **What**: the attack goal is ended and erased, as GOAL_ALERT's start erases it (`Goals::attack_erased`), and the bot
//!    walks to its target's point on a route with no budget, at a run, gun raised, holding fire, planned again every 4 s
//!    (the approach's own timer, FUN_0002e800) and at the route's end.
//!  - **Its end**: the target (the pick's, which takes one it can fire at when there is one) within `WITHIN` of the reach
//!    with its muzzle line clear, so that the attack goal is drawn again that frame from the queued EVT_ENEMY_SEEN; the
//!    fight over (no target); or the route's end next to the target.
//!  - **No route** to the target (mp7's raised floors, #858): a walk to a start point drawn as the hunt's roam draws one
//!    (play_bot_hunt.rs `roam`), the target tried again every 3 s, the hunt's retry.
//!
//! Test hooks: BF_BRAIN_LOG=1 (the start with its distance, reach and route, each new route, the refusals and the walk to a
//! start point, the end and why); BF_GOAL_WATCH names the goal BOT_CLOSE_IN.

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
}

/// A route on `g` from `m`'s own point to `foe`'s own point, with no budget (`routes::plan`): GOAL_PURSUE's start (0x2c630)
/// for the close-in, refused where either has no world point or the search finds no way.
fn route(m: &mut Player, g: &mut Graph, foe: &goals::Foe) -> Result<(), NoRoute> {
    if m.router.own.point.is_none() {
        return Err(NoRoute::NoStart);
    }
    if foe.point.is_none() {
        return Err(NoRoute::NoGoal);
    }
    routes::plan(m, g, Dest::Character { at: foe.at, point: foe.point }, "BOT_CLOSE_IN (#914)")?;
    m.router.stop = None;
    Ok(())
}

/// The route `m` walks, for the log: its entries and the metres left to walk.
fn route_said(m: &Player, g: &Graph) -> String {
    m.router.walker.as_ref().map_or("no route".to_string(), |w| format!("a route of {} entries, {:.1} m to walk", w.entries.len(), w.remaining(g, m.position)))
}

/// One frame of the close-in for `m`, at the attack goal's place in its brain (play_brain.rs `think`, a deathmatch bot's
/// only): `foe` the target of the fight (None: no fight's event queued, or no target), `fire` the hips it may fire at this
/// frame (seen, in range, its muzzle line clear: `sense` and `fire_gate`), `guard` whether the stuck rule's ATTACK_GUARD
/// runs, `cover` the brain's cover goals' state (let go when it closes in), `g` the level's points, `label` its name for the
/// log. True when it walked: the frame is the close-in's (the caller holds fire, gun up).
#[allow(clippy::too_many_arguments)]
pub fn update(m: &mut Player, g: &mut Graph, cover: &mut cover::Cover, foe: Option<goals::Foe>, fire: Option<Vec3>, guard: bool, label: &str, dt: f32) -> bool {
    let mut s = m.goals.close;
    let out = s.run(m, g, cover, foe, fire, guard, label, dt);
    m.goals.close = s;
    out
}

impl CloseIn {
    /// `update` on the state taken out of `m`.
    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, m: &mut Player, g: &mut Graph, cover: &mut cover::Cover, foe: Option<goals::Foe>, fire: Option<Vec3>, guard: bool, label: &str, dt: f32) -> bool {
        // (the pick's REPOSITION or PURSUE is the brain's own walk, its route its own)
        if m.goals.pursuing() {
            *self = CloseIn::default();
            return false;
        }
        let Some(foe) = foe else {
            self.end(m, g, label, "the fight is over");
            return false;
        };
        if m.sim_time - self.at > GAP {
            self.end(m, g, label, "a break in the fight");
            (self.anchor, self.stood) = (m.position, 0.0);
        }
        self.at = m.sim_time;
        self.replan -= dt;
        let apart = foe.hips.distance(missile::root_point(m));
        let reach = vary::gun_reach(m);
        let shoots = fire.is_some() && apart <= reach;
        if self.walk == Walk::None {
            if shoots || m.position.distance(self.anchor) > STILL {
                (self.anchor, self.stood) = (m.position, 0.0);
                return false;
            }
            self.stood += dt;
            // (the Molotov Mutant toggled for his run never ends it, play_special_goals.rs)
            if self.stood < CLOSE_AFTER || self.replan > 0.0 || guard || m.goals.special.busy() {
                return false;
            }
            return self.start(m, g, cover, foe, apart, reach, label, dt);
        }
        if shoots && apart <= reach * WITHIN {
            self.end(m, g, label, &format!("{:?} {apart:.1} m off, its muzzle line clear: the fight's again", foe.who));
            (self.anchor, self.stood) = (m.position, 0.0);
            return false;
        }
        // (the stuck rule dropped the route and stands it guard: the walk takes up after)
        if guard {
            return false;
        }
        self.walk_on(m, g, cover, foe, apart, label, dt)
    }

    /// The close-in starts: the attack goal ended and erased (`Goals::attack_erased`, as GOAL_ALERT's start erases it: its
    /// cover point let go with it), a route to the target, or to a start point where there's none, and its first step. False
    /// (the frame stays the attack goal's) where no walk was found: it tries again after `bot_hunt::HUNT_RETRY` s.
    #[allow(clippy::too_many_arguments)]
    fn start(&mut self, m: &mut Player, g: &mut Graph, cover: &mut cover::Cover, foe: goals::Foe, apart: f32, reach: f32, label: &str, dt: f32) -> bool {
        self.erase(m, g, cover);
        routes::stop(m, g);
        if log_on() {
            println!("t={:.2} brain {label}: stood {CLOSE_AFTER} s with {:?} {apart:.1} m off, which it can't fire at (its gun reaches {reach:.0} m): BOT_CLOSE_IN (#914, \
                      Reloaded's own)", m.sim_time, foe.who);
        }
        match route(m, g, &foe) {
            Ok(()) => {
                if log_on() {
                    println!("t={:.2} brain {label}: BOT_CLOSE_IN to {:?}: {}", m.sim_time, foe.who, route_said(m, g));
                }
                self.walk = Walk::Target;
                self.replan = goals::REPLAN;
            }
            Err(e) => {
                if log_on() {
                    println!("t={:.2} brain {label}: BOT_CLOSE_IN finds no route to {:?} ({e:?}): to a start point", m.sim_time, foe.who);
                }
                let Some(p) = bot_hunt::roam(m, g, label) else {
                    self.replan = bot_hunt::HUNT_RETRY;
                    return false;
                };
                self.walk = Walk::Start(p);
                self.replan = bot_hunt::HUNT_RETRY;
            }
        }
        self.step(m, g, foe, apart, label, dt)
    }

    /// The close-in goes on: the attack goal, drawn over it meanwhile (the stuck rule's guard), erased again; a new route to
    /// the target every 4 s and at the route's end; and the step.
    #[allow(clippy::too_many_arguments)]
    fn walk_on(&mut self, m: &mut Player, g: &mut Graph, cover: &mut cover::Cover, foe: goals::Foe, apart: f32, label: &str, dt: f32) -> bool {
        if m.goals.attack.is_some() {
            self.erase(m, g, cover);
        }
        let far = m.position.xz().distance(foe.at.xz()) > nav::ARRIVE;
        match self.walk {
            Walk::Target if far && (self.replan <= 0.0 || !m.router.walking()) => match route(m, g, &foe) {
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
                if route(m, g, &foe).is_ok() {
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
            self.end(m, g, label, &what);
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

    /// The close-in ends, if one walks: its route stopped, the end logged with `why`.
    fn end(&mut self, m: &mut Player, g: &mut Graph, label: &str, why: &str) {
        if self.walk == Walk::None {
            return;
        }
        self.walk = Walk::None;
        self.replan = 0.0;
        m.router.stop = None;
        routes::stop(m, g);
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

    /// A target `at` m along x, whose own world point is node `node` of `line`.
    fn foe(node: u32, at: f32) -> goals::Foe {
        let p = Vec3::new(at, 0.0, 0.0);
        goals::Foe { who: Who::Npc(2, 0), at: p, point: Some(node), hips: p, blocked: 0.0, human: false }
    }

    /// One frame of `m`'s fight, its clock stepped on first.
    fn frame(m: &mut Player, g: &mut Graph, f: Option<goals::Foe>, fire: Option<Vec3>) -> bool {
        m.sim_time += DT;
        update(m, g, &mut cover::Cover::default(), f, fire, false, "test", DT)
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
        let f = foe(4, 40.0);
        let frames = frames_up_to(CLOSE_AFTER);
        for k in 0..frames - 1 {
            assert!(!frame(&mut m, &mut g, Some(f), None), "frame {k}: the attack goal's");
            assert_eq!(m.goals.attack, Some(goals::GOAL_ATTACK_VARY));
        }
        assert!(frame(&mut m, &mut g, Some(f), None), "5 s standing: it closes in");
        assert!(m.goals.attack.is_none() && m.goals.fight_held, "the attack goal erased");
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(4), .. })), "a route to its target: {:?}", m.router.dest);
        assert_eq!((m.goals.close.name(), m.router.asked), (Some("BOT_CLOSE_IN"), RUN));
        // (within 90% of the reach with a line: the fight's again, the route gone)
        let near = foe(1, 13.0);
        assert!(!frame(&mut m, &mut g, Some(near), Some(near.hips)), "13 m off, under 0.9 x 15: given back");
        assert!(m.router.walker.is_none() && m.goals.close.name().is_none());
    }

    /// A target it can fire at, or a move of over STILL m, starts the count again; a target within reach that it can't see (no
    /// line) does not, and neither does one in the last 10% of the reach (14 of 15 m) while it walks.
    #[test]
    fn a_shot_or_a_move_starts_the_count_again() {
        let mut g = line(false);
        let mut m = a_bot();
        let f = foe(1, 10.0);
        let frames = frames_up_to(CLOSE_AFTER);
        for _ in 0..3 * frames {
            assert!(!frame(&mut m, &mut g, Some(f), Some(f.hips)), "it can fire: never");
        }
        assert_eq!(m.goals.close.stood, 0.0);
        for _ in 0..frames - 1 {
            assert!(!frame(&mut m, &mut g, Some(f), None));
        }
        m.position.x = STILL + 0.5;
        assert!(!frame(&mut m, &mut g, Some(f), None), "moved: the count from 0");
        assert_eq!(m.goals.close.stood, 0.0);
        m.position.x = 0.0;
        (m.goals.close.anchor, m.goals.close.stood) = (m.position, 0.0);
        for k in 0..frames - 1 {
            assert!(!frame(&mut m, &mut g, Some(f), None), "frame {k}");
        }
        assert!(frame(&mut m, &mut g, Some(f), None), "no line for 5 s: it closes in");
        // (14 m is inside the reach but not 90% of it: it walks on)
        let edge = foe(1, 14.0);
        assert!(frame(&mut m, &mut g, Some(edge), Some(edge.hips)));
    }

    /// The fight over ends the close-in and its route; a target no link reaches is walked round through a start point (none here:
    /// the attack goal keeps the frame); and a break in the fight's frames starts the count over.
    #[test]
    fn it_ends_with_the_fight_and_keeps_to_refusals() {
        let mut g = line(false);
        let mut m = a_bot();
        let f = foe(4, 40.0);
        for _ in 0..frames_up_to(CLOSE_AFTER) {
            frame(&mut m, &mut g, Some(f), None);
        }
        assert_eq!(m.goals.close.name(), Some("BOT_CLOSE_IN"));
        assert!(!frame(&mut m, &mut g, None, None), "the fight over");
        assert!(m.router.walker.is_none() && m.goals.close.name().is_none());
        // (point 9 is linked to nothing: no route, and this graph has no start point to go to instead)
        let off = foe(5, 200.0);
        let mut m = a_bot();
        for _ in 0..frames_up_to(CLOSE_AFTER) + 5 {
            assert!(!frame(&mut m, &mut g, Some(off), None), "refused: the frame stays the fight's");
        }
        assert!(m.router.walker.is_none());
        // (nothing counted while the fight isn't run for over GAP s)
        let mut m = a_bot();
        for _ in 0..frames_up_to(CLOSE_AFTER) - 1 {
            frame(&mut m, &mut g, Some(f), None);
        }
        m.sim_time += GAP + 1.0;
        assert!(!frame(&mut m, &mut g, Some(f), None), "after the break the count starts over");
        assert!((m.goals.close.stood - DT).abs() < 1e-6, "{}", m.goals.close.stood);
    }

    /// With no route to its target, the bot walks to a start point drawn as the roam draws one, and takes the target's route up
    /// once there is one.
    #[test]
    fn with_no_route_it_walks_to_a_start_point() {
        let mut g = line(true);
        let mut m = a_bot();
        let off = foe(5, 200.0);
        for k in 0..frames_up_to(CLOSE_AFTER) - 1 {
            assert!(!frame(&mut m, &mut g, Some(off), None), "frame {k}");
        }
        assert!(frame(&mut m, &mut g, Some(off), None), "no route to it: to a start point");
        assert_eq!(m.goals.close.name(), Some("BOT_CLOSE_IN: to a start point"));
        assert!(matches!(m.router.dest, Some(Dest::Point(4))), "{:?}", m.router.dest);
        // (a target the links reach again, after the retry's 3 s: its route taken up)
        let back = foe(3, 30.0);
        for _ in 0..=frames_up_to(bot_hunt::HUNT_RETRY) {
            assert!(frame(&mut m, &mut g, Some(back), None));
        }
        assert_eq!(m.goals.close.name(), Some("BOT_CLOSE_IN"));
        assert!(matches!(m.router.dest, Some(Dest::Character { point: Some(3), .. })), "{:?}", m.router.dest);
    }
}
