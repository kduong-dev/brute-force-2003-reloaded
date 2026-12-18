//! The character fade (#206): how much of a character is drawn while it fades out of the world and
//! back into it, whatever its skill. The game keeps it on the character in three fields, char+0x734
//! (the state), char+0x738 (the alpha) and char+0x73c (the fade's length, s), which FUN_0011bd00 steps
//! every frame from the character update (0x11cca1), the dead's too. The draw FUN_00116480 multiplies
//! the alpha into the body's (0x1164cf: x the follow camera's char+0x72c, or FUN_00116340's for a
//! character another camera follows) and into its material controllers' (0x116523), so its shadow and
//! the guns it holds fade with it.
//!
//! **The steps** (FUN_0011bd00 past its death branch): the step is dt / the length (1, a whole fade in
//! one frame, for a length of 1.19e-7 or under); fading in (state 0) the alpha rises by it and is shown
//! (2) at 1 or over; fading out (1) it falls by it and is gone (3) at 0 or under; then the alpha is
//! clamped to 0..1. Shown and gone hold. A fade started from either end runs from the alpha it finds.
//!
//! **Who sets it in the game:**
//!  - the character's reset (FUN_00110d30, 0x111c3f-0x111c6d): shown, alpha 1, no length. Reloaded's
//!    spawn and respawn reset it the same way (play.rs, where the body is loaded);
//!  - the Phase (#206, play_phase.rs): its toggle fades the Seer out over the block's fade-out
//!    (FUN_0013eb20: char+0x73c, then +0x734 = 1) and its move hides him and fades him in over the
//!    fade-in (FUN_0013eb70: +0x734 = 3, +0x73c = 0, +0x738 = 0, then +0x73c, +0x734 = 0);
//!  - a warp-trigger's living character and a spawn-trigger's copy fade in from nothing (FUN_00200480,
//!    play_triggers.rs `warp` and `spawn_copy`), and FUN_0008a000 fades a character just placed again
//!    (FUN_0008ada0, from FUN_0008ab50 and FUN_0008acb0: not traced further) in from nothing over 4 s,
//!    with the effect type h_fbf2fc76 (`teleport_activate`) at its node, only where a level has that
//!    type (the campaign's and the tutorial's, no multiplayer map's). **Not wired yet**: those fades
//!    still aren't drawn;
//!  - the death's branch of FUN_0011bd00 fades a corpse out over 2 / world+0xc5c s once its removal is
//!    near (char+0x1a8 under that + 0.3) and returns 0 from state 3, which takes the corpse out. **Not
//!    modelled**: Reloaded's corpses stay. Short of that branch the steps run on for the dead: a Seer
//!    killed while he fades out fades out whole (the death's off, FUN_0010e3e0, doesn't touch the
//!    fade).
//!
//! **Where Reloaded runs it:** stepped by play_skills.rs `step` in the game's order, after the frame's
//! toggle command (the controller's) and before the stamina update (FUN_0011a840 at 0x11cedb), so a
//! fade-out started by a press is 1 - dt in its own frame (#206 take01: alpha 0.971 at 0.029 s);
//! drawn by play_stealth.rs `fade_bodies` (the skin's opacity x this x the follow camera's).

/// What the fade is doing (char+0x734; FUN_0011bd00's cases): 0 fading in, 1 fading out, 2 shown, 3
/// gone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// state 0: the alpha rises to 1
    In,
    /// state 1: the alpha falls to 0
    Out,
    /// state 2: whole (the character's reset)
    #[default]
    Shown,
    /// state 3: not drawn
    Gone,
}

/// The shortest length a fade is stepped over, s: under it a step is a whole fade (FUN_0011bd00's
/// test against 1.1920929e-07, FLT_EPSILON, 0x11bd90).
const LEAST_LENGTH: f32 = 1.192_092_9e-7;

/// A character's fade (char+0x734..+0x73c): see the module notes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharFade {
    /// char+0x734
    pub state: State,
    /// char+0x738: the share of the character drawn, 0 to 1
    pub alpha: f32,
    /// char+0x73c: the fade's length, s
    pub length: f32,
}

impl Default for CharFade {
    /// The character's reset (FUN_00110d30, 0x111c3f-0x111c6d): shown, alpha 1, no length.
    fn default() -> Self {
        CharFade { state: State::Shown, alpha: 1.0, length: 0.0 }
    }
}

impl CharFade {
    /// One frame of `dt` s (FUN_0011bd00 past its death branch).
    pub fn step(&mut self, dt: f32) {
        let step = if self.length <= LEAST_LENGTH { 1.0 } else { dt / self.length };
        match self.state {
            State::In => {
                self.alpha += step;
                if self.alpha >= 1.0 {
                    self.state = State::Shown;
                }
            }
            State::Out => {
                self.alpha -= step;
                if self.alpha <= 0.0 {
                    self.state = State::Gone;
                }
            }
            State::Shown | State::Gone => {}
        }
        self.alpha = self.alpha.clamp(0.0, 1.0);
    }

    /// Fade out over `length` s from the alpha it has (the Phase's toggle, FUN_0013eb20: the length,
    /// then state 1).
    pub fn fade_out(&mut self, length: f32) {
        self.length = length;
        self.state = State::Out;
    }

    /// Gone at once, then fading in over `length` s from nothing (the Phase's move, FUN_0013eb70: state
    /// 3, length 0, alpha 0, then the length and state 0). The frame it's set in is drawn at 0.
    pub fn fade_in_from_nothing(&mut self, length: f32) {
        self.alpha = 0.0;
        self.length = length;
        self.state = State::In;
    }

    /// The share of the character drawn now (char+0x738).
    pub fn alpha(&self) -> f32 {
        self.alpha
    }

    /// Whether the fade is drawn whole: shown, not fading.
    pub fn whole(&self) -> bool {
        self.state == State::Shown && self.alpha >= 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reset is whole: shown at alpha 1, and a step leaves it so.
    #[test]
    fn a_character_starts_shown() {
        let mut f = CharFade::default();
        assert!(f.whole());
        f.step(1.0 / 30.0);
        assert_eq!(f, CharFade::default());
    }

    /// A 1 s fade-out falls dt a frame from 1 and is gone at 0 (state 3), where it holds; a fade-in from
    /// nothing rises dt a frame and is shown at 1 (state 2). take01's first row after the press: alpha
    /// 0.971 at 0.029 s.
    #[test]
    fn fades_are_linear_over_their_length() {
        let dt = 1.0 / 30.0;
        let mut f = CharFade::default();
        f.fade_out(1.0);
        assert_eq!((f.state, f.alpha), (State::Out, 1.0), "the alpha it had");
        f.step(0.029);
        assert!((f.alpha - 0.971).abs() < 1e-6);
        let mut frames = 1;
        while f.state == State::Out {
            f.step(dt);
            frames += 1;
            assert!(frames < 100);
        }
        assert_eq!((f.state, f.alpha), (State::Gone, 0.0));
        f.step(dt);
        assert_eq!((f.state, f.alpha), (State::Gone, 0.0), "gone holds");
        f.fade_in_from_nothing(1.0);
        assert_eq!((f.state, f.alpha), (State::In, 0.0), "drawn at 0 in its own frame");
        let mut n = 0;
        while f.state == State::In {
            f.step(dt);
            n += 1;
            assert!((f.alpha - (n as f32 * dt).min(1.0)).abs() < 1e-4);
        }
        assert!((30..=31).contains(&n), "{n}");
        assert!(f.whole());
    }

    /// A fade of no length is whole in one step (FUN_0011bd00's FLT_EPSILON test); a fade-out started
    /// mid-way runs from the alpha it finds.
    #[test]
    fn a_fade_of_no_length_is_one_step() {
        let mut f = CharFade::default();
        f.fade_out(0.0);
        f.step(0.001);
        assert_eq!((f.state, f.alpha), (State::Gone, 0.0));
        let mut f = CharFade { state: State::In, alpha: 0.4, length: 1.0 };
        f.fade_out(2.0);
        f.step(0.5);
        assert!((f.alpha - 0.15).abs() < 1e-6, "{}", f.alpha);
    }
}
