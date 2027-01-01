//! The idle MOTION pick of a character of a type of its own that stands (#620, #932, viewer/docs/brain/idle-vary.md "The idle
//! clips"): which of its motion set's idle MOTIONs plays while it stands, and so which clip, whose hands decide where the lowered
//! gun's muzzle is (#548: the hanging pistol 0.65 m over an Ugly's feet, the look-around 1.3-1.5 m, the crouch about 1 m ahead).
//!
//! The game's character update, every character's, asks FUN_0011a440 at 0x11a6fd for an idle pick (0x116ea0) when the current
//! MOTION's next-motion is `idle` and its clip has ended or, looping, wrapped (char+0x261 bit 1, which FUN_00118ef0 sets at
//! 0x118ff6 on the clip player's loop event 0xffe3b4c4): `tired-idle` when the tiredness char+0x574 is 0 or more, else
//! `cautious-idle` while the cautious timer char+0x578 is above 0, else `general-idle` (todo/387 answers §4); the pick
//! queues the MOTION unless it is the current one with its clip still on, so a pick of the same MOTION lets a looping clip loop
//! on. Neither the pick nor the conditions on its call ask who drives the character, a brain or a human player. A spawned
//! character, one that has stood up from a crouch or stopped walking begins in the sequence's default MOTION (`idle_stop`,
//! 0.2 s), whose end is the first pick.
//! The ready-script (`rp_idle`, 3.333 s on the Uglies) plays instead of the MOTION's own script while the ready timer char+0x7dc
//! runs, the pick going on over its clip's ends. The motion set's `<sequence default-motion general-idle cautious-idle>` names the
//! three (`MotionSet`; `enemies::motion_clip`).
//!
//! The timer char+0x578 is `Sensor::idle_cautious` (play_brain.rs): QG_RESET_CAUTIOUS_IDLE_TIMER, the alert states 1 to 3 and
//! GOAL_IDLE_VARY's PAUSE_CAUTIOUS set it to 20; PAUSE and PAUSE_LOOK zero it each update; the character update counts it
//! down (`tick`, FUN_001195c0 at 0x1197ec, the character's movement step the character update runs every frame: after the AI update
//! that last wrote it, which is play.rs's order: `sense`, `think`, `step_player`).
//!
//! A character with no brain has it too, from two places (#932). A test map NPC set to fight (a multiplayer map's brainless
//! squads among them) gets it from its alert state (`brain::glance`). Any character of a type of its own that nobody controls gets it
//! after a heavy hit from an enemy it knows (`enemies::damaged`, when the EVT_DAMAGE_HEAVY entry carries
//! QG_RESET_CAUTIOUS_IDLE_TIMER, as `default`'s does), a squad deathmatch mate among them; a hit from an enemy it doesn't know
//! starts none. A character taken over while the timer runs keeps it, so it looks around under the player's hand (a tutorial
//! marine too). A hit on a character already controlled sets none: in the game damage to a player's character does set it, which
//! isn't modelled (#473).
//!
//! **What Reloaded does**: `clip` runs from `step_player` for a character of a type of its own (`applies`: with a brain or
//! without, #932, not the test hooks' frozen dummies; the squad's four stand in their `idle_general` by name) that stands with no
//! action or motion over its gait, advancing its sequence by the frame's time and giving the clip. The ready pose's clip is the
//! one the gait picked already (the ready set's idle, `stop`) and only advances the pick, as its 3.333 s clip's ends do in the
//! game. Anything else the character does (a walk, a crouch, a reaction, a dodge) resets the sequence to its default MOTION.
//! **Not modelled**: `tired-idle` (the tiredness char+0x574, 1.5 a second while the stick is 0.65 or over); the MOTION's
//! `transition` (0.3 s) as the blend (Reloaded's crossfade is FADE); the pick's other conditions (the MOTION's `idle`
//! next-motion bit, char+0x70 bit 0, char+0x748 bit 3).
//!
//! Test hook: BF_IDLE_LOG=1 logs each pick (the MOTION taken, the timer, the clip and its length); =2 also the half-second rows and
//! =3 a row every frame (play_idle_vary.rs).

use super::*;

/// char+0x578's value when something sets it: QG_RESET_CAUTIOUS_IDLE_TIMER (FUN_0003a4a0 at 0x3a5d7-0x3a5fa), FUN_00047730's
/// alert states 1 to 3 and GOAL_IDLE_VARY's PAUSE_CAUTIOUS (FUN_00027ed0, `piVar4[0x15e] = 0x41a00000`): 20 s.
pub const CAUTIOUS_TIME: f32 = 20.0;

/// An idle MOTION of the motion set's `<sequence>`: the default motion `idle_stop`, `general-idle` and `cautious-idle`
/// (type+0x2b8, +0x2bc, +0x2c4: FUN_00130c50 at 0x130d0c-0x130d52).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Idle {
    #[default]
    Stop,
    General,
    Cautious,
}

impl Idle {
    /// Its name for the log.
    pub fn name(self) -> &'static str {
        match self {
            Idle::Stop => "the default motion (idle_stop)",
            Idle::General => "general-idle",
            Idle::Cautious => "cautious-idle (the look-around)",
        }
    }
}

/// The script clips of the two idle MOTIONs of a type's motion set in one stance, by their MOTION names
/// (`enemies::table_clips`, which makes one per stance set, `Clips::idle` in play.rs, #888): the general idle and the
/// cautious one. None for a set that doesn't name one or whose MOTION has no clip; the pick then keeps the default motion's.
#[derive(Clone, Copy, Debug, Default)]
pub struct Clips {
    pub general: Option<usize>,
    pub cautious: Option<usize>,
}

/// A character's idle sequence (`enemies::State::idle`): the MOTION that plays and how long (s), the clip the last frame gave (to
/// see a change; the MOTION the pick takes begins its clip at its start: `fresh`, play.rs's layer push).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pick {
    motion: Idle,
    time: f32,
    last: Option<usize>,
    /// the pick took another MOTION and its clip is a new one this frame: its layer begins at the clip's time 0, not in phase with
    /// the last clip (`take_fresh`). A clip the gun's raise or lower swaps in (the ready clip for the idle, or back) is not: it
    /// follows the old clip's phase, as the layers of every other change of clip do
    fresh: bool,
}

impl Pick {
    /// Back to the default MOTION: the character did something else than stand (a walk, a crouch, a reaction, a dodge ...).
    pub fn reset(&mut self) {
        *self = Pick::default();
    }

    /// The MOTION that plays (for the log).
    pub fn motion(&self) -> Idle {
        self.motion
    }

    /// Seconds into the MOTION's clip (for the log).
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Whether the pick took a new MOTION's clip this frame, and clears it: the layer for the new clip begins at its time 0.
    pub fn take_fresh(&mut self) -> bool {
        std::mem::take(&mut self.fresh)
    }

    /// One frame of `dt` s: the clip that plays (None with none to play), the sequence advanced and, at the end of the clip that
    /// plays, the pick (0x116ea0). `stop` is the clip the gait picked (the default motion's script, or the ready set's idle
    /// while the gun is up: `ready`, the one clip every MOTION has then); `dur` gives a clip's length; `cautious` whether the
    /// cautious timer char+0x578 is above 0.
    pub fn step(&mut self, clips: &Clips, stop: Option<usize>, ready: bool, cautious: bool, dur: impl Fn(usize) -> f32, dt: f32) -> Option<usize> {
        let of = |m: Idle| match m {
            Idle::Stop => stop,
            Idle::General => clips.general.or(stop),
            Idle::Cautious => clips.cautious.or(clips.general).or(stop),
        };
        let clip_now = |m: Idle| if ready { stop } else { of(m) };
        let mut now = clip_now(self.motion);
        let mut took = false;
        self.time += dt;
        let end = now.map_or(0.0, &dur);
        if now.is_none() || self.time >= end {
            // (the pick: the same MOTION again queues nothing, its clip loops on)
            let next = if cautious { Idle::Cautious } else { Idle::General };
            self.time = if end > 0.0 { self.time % end } else { 0.0 };
            if next != self.motion {
                self.motion = next;
                now = clip_now(next);
                took = true;
            }
        }
        if now != self.last {
            // (a new clip begins at its time 0 and the frame advances it by `dt`, as the layer's does; the layer starts it at 0 only
            // for a MOTION the pick took: the gun's raise or lower, which swaps the ready clip in or out, keeps the phase as before)
            self.last = now;
            self.time = dt;
            self.fresh |= took;
        }
        now
    }
}

/// Whether `p`'s standing is the idle pick's: a character of a type of its own, with a brain or without, as the game's character
/// update asks for the pick for every character (FUN_0011a440 at 0x11a6fd, #932): the level's characters, the deathmatch's bots and
/// player, both squad deathmatch teams, the test map's and the editor's characters, and one a player has taken over (a tutorial
/// marine too, on what is left of its cautious timer: the module's notes). Not a frozen dummy (the takes' trainer freeze holds it
/// in its default motion), nor the squad's four, which stand in their `idle_general` by name.
pub fn applies(p: &Player) -> bool {
    enemies::enemy(p) && !p.enemy.frozen
}

/// Whether `p`'s crouch with the gun down plays the crouch MOTION's own `crouch_idle` clip (`SlotClips::crouch_calm`, GOAL_IDLE_VARY's
/// PAUSE_CROUCH) and not the ready script's `rp_crouch_idle`: a character the idle pick `applies` to **that has a brain and is not
/// a follower** (the brain's `follows`). The Confed marines' kneel in the squad's hold (Corporal Stout, Private Cogburn) stays
/// main's `rp_crouch_idle`: no take shows which clip the game plays for a follower's kneel, so Reloaded keeps what it had (the PO's
/// decision on #620's review, **held until footage** of the game's followers kneeling). A character with no brain (the player, a
/// squad member, a test map NPC) keeps it too, as before #932, which widened the standing pick alone.
pub fn calm_crouch(p: &Player) -> bool {
    applies(p) && p.brain.as_ref().is_some_and(|b| !b.follows())
}

/// The count-down of the cautious timer char+0x578 (FUN_001195c0 at 0x1197ec-0x119822, the character's movement step: the timer less the
/// frame's time, not under 0), by `dt` s.
pub fn tick(p: &mut Player, dt: f32) {
    p.sensor.idle_cautious = (p.sensor.idle_cautious - dt).max(0.0);
}

/// Whether BF_IDLE_LOG is set (1: the picks and GOAL_IDLE_VARY's draws; 2: also its half-second rows; 3: every frame's).
pub fn log_level() -> u8 {
    static LEVEL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| std::env::var("BF_IDLE_LOG").ok().map_or(0, |v| v.parse().unwrap_or(1)))
}

/// The idle clip of `p` (a character `applies` to) for this frame of `dt` s, which stands (gait idle, no action, no motion over it):
/// its sequence stepped (`Pick::step`) with the clip the gait picked (`stop`) and whether the gun is up (`ready`), the idle
/// MOTIONs' clips of the gun in hand's stance (`stance_of`, the gait's set: the game plays the MOTION's clip of the stance
/// char+0x5b0 names, FUN_00150420 at 0x150510; #888); logged at BF_IDLE_LOG when the MOTION changes.
pub fn clip(p: &mut Player, l: &Loaded, stop: Option<usize>, ready: bool, dt: f32) -> Option<usize> {
    let cautious = p.sensor.idle_cautious > 0.0;
    let before = p.enemy.idle.motion();
    let dur = |c: usize| l.model.anims[c].duration;
    let clips = &l.clips.idle[stance_of(l, p.weapon)];
    let picked = p.enemy.idle.step(clips, stop, ready, cautious, dur, dt);
    let after = p.enemy.idle.motion();
    if before != after && log_level() > 0 {
        let name = picked.map_or("none".to_string(), |c| format!("clip {c} ({:.1} s)", l.model.anims[c].duration));
        println!("t={:.2} {}: the idle pick takes {} ({}; the cautious timer {:.1} s{})", p.sim_time, unit_name(p), after.name(), name, p.sensor.idle_cautious,
                 if ready { ", the gun up: its ready clip plays" } else { "" });
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default MOTION's 0.2 s clip, then the pick: the general idle, or the look-around while the cautious timer runs; the
    /// same MOTION picked again lets its clip loop on, and the timer out takes the general idle at the look-around's end.
    #[test]
    fn the_pick_at_the_clips_end() {
        let clips = Clips { general: Some(1), cautious: Some(2) };
        let dur = |c: usize| [0.2, 10.0, 13.9][c];
        let mut s = Pick::default();
        assert_eq!(s.step(&clips, Some(0), false, false, dur, 0.1), Some(0));
        assert_eq!(s.motion(), Idle::Stop);
        assert!(!s.take_fresh(), "the default motion's first clip follows the phase of what the enemy did before");
        // its end: the pick, the general idle (no timer)
        assert_eq!(s.step(&clips, Some(0), false, false, dur, 0.15), Some(1));
        assert_eq!(s.motion(), Idle::General);
        assert!(s.take_fresh(), "a MOTION the pick took begins its clip at 0");
        // ten seconds on its clip ends with the timer running: the look-around
        let mut steps = 0;
        while s.motion() == Idle::General {
            s.step(&clips, Some(0), false, true, dur, 0.5);
            steps += 1;
            assert!(steps <= 21, "the pick comes at the 10 s clip's end");
        }
        assert_eq!(steps, 20);
        assert_eq!(s.motion(), Idle::Cautious);
        assert!(s.take_fresh());
        // the look-around's end with the timer still running: the same MOTION, its clip loops on (no new clip)
        for _ in 0..30 {
            s.step(&clips, Some(0), false, true, dur, 0.5);
        }
        assert_eq!(s.motion(), Idle::Cautious);
        assert!(!s.take_fresh());
        // the timer out: the general idle at its next end
        steps = 0;
        while s.motion() == Idle::Cautious {
            s.step(&clips, Some(0), false, false, dur, 0.5);
            steps += 1;
            assert!(steps <= 40);
        }
        assert_eq!(s.motion(), Idle::General);
    }

    /// The gun up plays the one ready clip whatever the MOTION is, its 3.333 s ends picking all the same; a set with no
    /// cautious MOTION stands the general idle in for it, and one with neither keeps the default motion's clip; a reset goes
    /// back to the default motion.
    #[test]
    fn the_ready_clip_and_the_resets() {
        let clips = Clips { general: Some(1), cautious: None };
        let dur = |c: usize| [0.2, 10.0, 13.9, 3.333][c];
        let mut s = Pick::default();
        for _ in 0..7 {
            assert_eq!(s.step(&clips, Some(3), true, true, dur, 0.5), Some(3));
        }
        assert_eq!(s.motion(), Idle::Cautious, "the 7th half second passed the ready clip's end");
        assert!(!s.take_fresh(), "the pick over the ready clip changed no clip, and the gun's raise started its own");
        // (the gun comes down: the look-around's clip, which this set doesn't have: the general idle's)
        assert_eq!(s.step(&clips, Some(0), false, true, dur, 0.1), Some(1));
        assert!(!s.take_fresh(), "a clip the gun's lowering swaps in follows the old clip's phase, as before #620");
        // (and up again: the ready clip, as before)
        assert_eq!(s.step(&clips, Some(3), true, true, dur, 0.1), Some(3));
        assert!(!s.take_fresh(), "the gun's raise too");
        s.reset();
        assert_eq!(s.motion(), Idle::Stop);
        let bare = Clips::default();
        assert_eq!(s.step(&bare, Some(0), false, true, dur, 0.5), Some(0));
        assert_eq!(s.step(&bare, Some(0), false, true, dur, 0.5), Some(0));
        assert_eq!(s.motion(), Idle::Cautious, "the pick is taken, whatever clip it comes to");
    }

    /// A follower's kneel stays main's: `calm_crouch` is true for a level character's brain that doesn't follow, false for a
    /// follower's (the Confed marines') and for a character with no brain (a squad member, a test-map NPC), which both take the
    /// standing idle pick.
    #[test]
    fn a_followers_kneel_stays_mains() {
        let unit = |brain: Option<Box<brain::Brain>>| {
            let mut u = Player::new(OTHER);
            u.brain = brain;
            u
        };
        let calm = unit(Some(brain::Brain::bare(false)));
        assert!(applies(&calm) && calm_crouch(&calm));
        let follower = unit(Some(brain::Brain::bare(true)));
        assert!(applies(&follower), "a follower takes the standing idle pick");
        assert!(!calm_crouch(&follower), "but its kneel is main's rp_crouch_idle");
        let none = unit(None);
        assert!(applies(&none) && !calm_crouch(&none), "with no brain: the standing pick, main's kneel");
    }

    /// #932: the pick is every character's of a type of its own, with a brain or none (the deathmatch player, both squad deathmatch
    /// teams, the test map's characters), as the game's character update asks for every character. A frozen dummy stays in its default
    /// motion and the squad's four stand in their `idle_general` by name, so neither takes it.
    #[test]
    fn a_character_with_no_brain_takes_the_pick() {
        let own = Player::new(OTHER);
        assert!(own.brain.is_none() && applies(&own));
        let mut frozen = Player::new(OTHER);
        frozen.enemy.frozen = true;
        assert!(!applies(&frozen), "a frozen dummy");
        for slot in 0..SQUAD {
            assert!(!applies(&Player::new(slot)), "the squad's {}", CHARACTERS[slot]);
        }
    }
}
