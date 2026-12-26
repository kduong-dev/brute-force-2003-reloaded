//! A test run's way in straight legs (#1022): where BF_TEST_GOTO's run goes on to once it has reached its
//! goal, to see whether a character can walk where a floor is drawn (round a ship's walkway, along its
//! corridor, up its stair). Nothing finds a way for it: BF_TEST_ROUTE (play_nav.rs) walks by the level's
//! graph or the AI's grid, and what's in doubt here is the floor itself.
//!
//! `BF_TEST_GOTO_LEGS=<x>,<z>[;<x>,<z>...]`: the goals after BF_TEST_GOTO's own, each run to in a straight
//! line as the one before is reached (within GOAL_NEAR). A goal of BF_TEST_GOTO on its own start counts as
//! reached, so a character put somewhere by BF_TEST_WARP sets off for the first leg at BF_TEST_GO_AT.
//! Each goal reached prints `legs: 3 of 12 at 10.87 s: feet (x, y, z)`; one it came no nearer to for
//! STUCK_AFTER prints `legs: stuck ...` once, and it goes on trying. BF_TEST_WALK and BF_TEST_SPRINT work on
//! all of them.

use std::sync::Mutex;

use bevy::prelude::*;

/// How near a goal counts as reached (m): BF_TEST_GOTO's own, where its run lets go of the stick (play.rs
/// `autopilot`).
const GOAL_NEAR: f32 = 0.8;

/// How long a run that comes no nearer to its goal is given before it's said to be stuck (s): our own,
/// longer than a turn or a step up takes.
const STUCK_AFTER: f32 = 2.0;

/// How much nearer counts as nearer (m): our own, above the few centimetres a character pressed on a wall
/// shifts by.
const NEARER: f32 = 0.25;

/// How far the run has come. One a process: the hooks drive the one controlled character.
#[derive(Debug, Default)]
struct Walk {
    /// The goals reached so far, BF_TEST_GOTO's own being the first.
    reached: usize,
    /// How near it has come to the goal it's running to (m), and when (sim s); None: not setting off yet.
    nearest: Option<(f32, f32)>,
    /// It has been said to be stuck on the way to this goal.
    stuck: bool,
}

/// The run's state between frames.
static WALK: Mutex<Walk> = Mutex::new(Walk { reached: 0, nearest: None, stuck: false });

/// BF_TEST_GOTO_LEGS's goals (see the module notes); an entry that isn't two numbers is left out.
fn legs(text: &str) -> Vec<Vec2> {
    text.split(';').filter_map(|leg| {
        let (x, z) = leg.split_once(',')?;
        Some(Vec2::new(x.trim().parse().ok()?, z.trim().parse().ok()?))
    }).collect()
}

/// Where the run goes now: `first`, BF_TEST_GOTO's own goal, until it's reached, then each of the legs after
/// it, and the last of them for good. `feet`: where the character stands; `now`: the sim time, which
/// `go_at`, when it sets off, is on.
pub(super) fn goal(first: Vec2, feet: Vec3, now: f32, go_at: f32) -> Vec2 {
    let Ok(text) = std::env::var("BF_TEST_GOTO_LEGS") else { return first };
    let legs = legs(&text);
    let mut walk = WALK.lock().unwrap_or_else(|e| e.into_inner());
    walk.step(first, &legs, feet, now, go_at)
}

impl Walk {
    /// `goal` for `legs`, with the run's state taken a frame on.
    fn step(&mut self, first: Vec2, legs: &[Vec2], feet: Vec3, now: f32, go_at: f32) -> Vec2 {
        let goal = |n: usize| if n == 0 { Some(first) } else { legs.get(n - 1).copied() };
        let Some(to) = goal(self.reached) else { return legs.last().copied().unwrap_or(first) };
        let left = to.distance(Vec2::new(feet.x, feet.z));
        if left <= GOAL_NEAR {
            println!("legs: {} of {} at {now:.2} s: feet ({:.2}, {:.2}, {:.2})", self.reached, legs.len(), feet.x, feet.y, feet.z);
            *self = Walk { reached: self.reached + 1, ..default() };
            return goal(self.reached).unwrap_or(to);
        }
        if now > go_at {
            let (nearest, since) = *self.nearest.get_or_insert((left, now));
            if left < nearest - NEARER {
                self.nearest = Some((left, now));
            } else if now - since > STUCK_AFTER && !self.stuck {
                println!("legs: stuck on the way to {} of {} at {now:.2} s: feet ({:.2}, {:.2}, {:.2}), {left:.2} m short of ({:.2}, {:.2})",
                         self.reached, legs.len(), feet.x, feet.y, feet.z, to.x, to.y);
                self.stuck = true;
            }
        }
        to
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_leg_follows_the_one_before() {
        let legs = legs("10,0; 10,10;nonsense;0,10");
        assert_eq!(legs, [Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0), Vec2::new(0.0, 10.0)]);
        let mut walk = Walk::default();
        let at = |x, z| Vec3::new(x, 0.0, z);
        // (a first goal on the start itself is reached at once, before the time to set off)
        assert_eq!(walk.step(Vec2::ZERO, &legs, at(0.0, 0.0), 0.0, 5.0), legs[0]);
        assert_eq!(walk.step(Vec2::ZERO, &legs, at(5.0, 0.0), 6.0, 5.0), legs[0]);
        assert_eq!(walk.step(Vec2::ZERO, &legs, at(9.5, 0.0), 7.0, 5.0), legs[1]);
        // (held up on the way: said once, after STUCK_AFTER, and it keeps trying)
        for i in 0..40 {
            assert_eq!(walk.step(Vec2::ZERO, &legs, at(10.0, 4.0), 7.0 + i as f32 * 0.1, 5.0), legs[1]);
        }
        assert!(walk.stuck);
        assert_eq!(walk.step(Vec2::ZERO, &legs, at(10.0, 9.9), 12.0, 5.0), legs[2]);
        assert!(!walk.stuck);
        // (the last goal stays the goal)
        assert_eq!(walk.step(Vec2::ZERO, &legs, at(0.0, 10.0), 13.0, 5.0), legs[2]);
        assert_eq!(walk.step(Vec2::ZERO, &legs, at(3.0, 10.0), 14.0, 5.0), legs[2]);
    }
}
