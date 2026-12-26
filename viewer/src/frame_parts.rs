//! Where a frame's time goes, by part (#897): the stopwatches `BF_FRAME_PARTS`' log reads
//! (bf_play's play_frame_parts.rs; viewer/docs/testtools/speed-test.md). Reloaded's own, a measuring
//! tool: nothing here is the game's.
//!
//! A system, or a stretch of one, is timed by a `Scope` it holds while it runs
//! (`let _part = Part::Effects.time();`). Scopes nest: a part's time is its own, without what the scopes
//! inside it took, so the parts of one thread add up to what was timed. They are in the library, as the
//! particle effects' systems are (ale_fx.rs).
//!
//! **Off, in every run without the hook,** a scope reads one flag and does nothing else: no clock is
//! read, nothing is counted, no system is added or moved, so the frames are what they were
//! (testtools/captures.md).

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// A part of the frame's work on the main world, as `BF_FRAME_PARTS` splits it (the ticket's list: the
/// AI's sight, routes and goals, movement and collision, ragdolls, effects, sounds; the rest are what
/// else grows with the characters). Drawing isn't here: the log times its schedules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// the world's pair table's pass, the bots' sight rays and muzzle lines (play_pair_table.rs `run`)
    PairTable,
    /// the brains' sense steps, the list of who can be seen, the noises and the calls for help
    /// (play_brain.rs `sense`, `glance`, `broadcast`; play_hearing.rs; play_alarm.rs)
    Senses,
    /// the AI's routes: the searches and the route's steps before the goals (play_routes.rs)
    Routes,
    /// the AI's goals and what they are thought out from (play_brain.rs `think`, play_orders.rs,
    /// play_cover.rs, play_gun_poll.rs)
    Goals,
    /// each character's own step: its clips blended and posed, its aim, face, gun and gait
    /// (play.rs `step_player`)
    Animation,
    /// the shots: a round's ray into the world, against the characters, and its hit (play.rs
    /// `step_player`'s shots, `update_player`)
    Shots,
    /// the dead: their ragdolls (play_ragdoll.rs)
    Ragdolls,
    /// movement and collision: the characters swept against the walls and pushed apart, their floors,
    /// ledges and slides (play.rs `collide`, `update_player`'s ground loop)
    Movement,
    /// the rest of the characters' update (play.rs `update_player`)
    Update,
    /// the characters' bodies made, a scope each: a new or respawned one's model, guns and clips (play.rs
    /// `spawn_player`)
    NewBodies,
    /// the follow cameras, the player's and each AI character's (play.rs `follow_camera`)
    Cameras,
    /// the guns in the hands and on the backs, their flashes and lights (play.rs `update_weapons`)
    Guns,
    /// the effects: the particles, the hits' marks, the tracers, shells and splashes (ale_fx.rs,
    /// play_fx.rs, play_effects.rs, play_shots.rs, play_bolts.rs)
    Effects,
    /// the sounds asked for and their voices made, the characters' lines among them (play.rs
    /// `play_sounds`, play_chatter.rs)
    Sounds,
    /// the screen's own drawing: the radar, the panels, the text (play_hud.rs, play_text.rs,
    /// play_radar_disc.rs, play_reticle.rs)
    Hud,
}

/// How many parts there are.
pub const PARTS: usize = 15;

impl Part {
    /// Every part, in the log's order.
    pub const ALL: [Part; PARTS] = [Part::PairTable, Part::Senses, Part::Routes, Part::Goals, Part::Animation, Part::Shots, Part::Ragdolls,
                                    Part::Movement, Part::Update, Part::NewBodies, Part::Cameras, Part::Guns, Part::Effects, Part::Sounds, Part::Hud];

    /// Its name in the log.
    pub fn name(self) -> &'static str {
        match self {
            Part::PairTable => "pair_table",
            Part::Senses => "senses",
            Part::Routes => "routes",
            Part::Goals => "goals",
            Part::Animation => "animation",
            Part::Shots => "shots",
            Part::Ragdolls => "ragdolls",
            Part::Movement => "movement",
            Part::Update => "characters_rest",
            Part::NewBodies => "new_bodies",
            Part::Cameras => "cameras",
            Part::Guns => "guns",
            Part::Effects => "effects",
            Part::Sounds => "sounds",
            Part::Hud => "hud",
        }
    }

    /// Times the part while the scope it gives is held; nothing with the parts not being timed.
    pub fn time(self) -> Scope {
        if !on() {
            return Scope(None);
        }
        OPEN.with_borrow_mut(|open| open.push(0));
        Scope(Some((self, Instant::now())))
    }
}

/// Whether the parts are being timed (`start`).
static ON: AtomicBool = AtomicBool::new(false);
/// Each part's time since it was last taken (`take`), ns.
static TIMES: [AtomicU64; PARTS] = [const { AtomicU64::new(0) }; PARTS];
/// How many scopes of each part closed since they were last taken.
static CALLS: [AtomicU32; PARTS] = [const { AtomicU32::new(0) }; PARTS];

thread_local! {
    /// The scopes open on this thread, the innermost last: how long the scopes inside each have taken (ns),
    /// which isn't its own time.
    static OPEN: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// Times the parts from here on (`BF_FRAME_PARTS`, play_frame_parts.rs).
pub fn start() {
    ON.store(true, Relaxed);
}

/// Whether the parts are being timed.
pub fn on() -> bool {
    ON.load(Relaxed)
}

/// A part being timed: from `Part::time` until it is dropped.
#[must_use = "a scope times what runs while it is held"]
pub struct Scope(Option<(Part, Instant)>);

impl Drop for Scope {
    fn drop(&mut self) {
        let Some((part, from)) = self.0 else { return };
        let took = from.elapsed().as_nanos() as u64;
        let inside = OPEN.with_borrow_mut(|open| {
            let inside = open.pop().unwrap_or(0);
            if let Some(outer) = open.last_mut() {
                *outer += took;
            }
            inside
        });
        TIMES[part as usize].fetch_add(took.saturating_sub(inside), Relaxed);
        CALLS[part as usize].fetch_add(1, Relaxed);
    }
}

/// Each part's time (ms) and scopes since the last take, in `Part::ALL`'s order: the frame's, taken once a
/// frame.
pub fn take() -> [(f32, u32); PARTS] {
    std::array::from_fn(|i| (TIMES[i].swap(0, Relaxed) as f32 * 1e-6, CALLS[i].swap(0, Relaxed)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts are listed each once, in the places their times are kept by, each with a name of its own.
    #[test]
    fn the_parts_are_listed_by_their_places() {
        let mut names: Vec<&str> = vec![];
        for (i, p) in Part::ALL.into_iter().enumerate() {
            assert_eq!(p as usize, i, "{p:?}");
            assert!(!names.contains(&p.name()), "{p:?}'s name is another's");
            names.push(p.name());
        }
    }

    /// Off, a scope counts nothing; on, a scope's time is its own without the scope's inside it, and a take
    /// leaves nothing behind. (One test: the times are the process's.)
    #[test]
    fn a_scope_times_its_own_part_alone() {
        let wait = |ms: u64| {
            let from = Instant::now();
            while from.elapsed().as_millis() < ms as u128 {
                std::hint::spin_loop();
            }
        };
        drop(Part::Goals.time());
        assert_eq!(take()[Part::Goals as usize], (0.0, 0), "off");
        start();
        let from = Instant::now();
        {
            let _goals = Part::Goals.time();
            wait(4);
            {
                let _routes = Part::Routes.time();
                wait(12);
            }
            drop(Part::Routes.time());
        }
        let whole = from.elapsed().as_secs_f32() * 1e3;
        ON.store(false, Relaxed);
        let took = take();
        let (goals, routes) = (took[Part::Goals as usize], took[Part::Routes as usize]);
        assert!(goals.0 >= 4.0 && routes.0 >= 12.0, "{goals:?}, {routes:?}");
        // (on a busy machine both may be longer than they waited: together never longer than the whole, as they'd be were
        // the routes' time counted in the goals' as well)
        assert!(goals.0 + routes.0 <= whole + 0.01, "the goals' own, without the routes': {goals:?}, {routes:?}, {whole} ms in all");
        assert_eq!((goals.1, routes.1), (1, 2));
        assert_eq!(take()[Part::Goals as usize], (0.0, 0), "taken");
    }
}
