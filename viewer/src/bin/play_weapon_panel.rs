//! The HUD's weapon panel as a character starts (#938).
//!
//! The game's panel has two rows, one for each weapon slot, whatever the guns, and each row watches its own
//! slot (its update 0xcb970, the state setter FUN_000cbec0): no gun, holstered, or in hand. Every change of
//! a row's state makes the switch's sound for where its gun now is: in hand e1e97460, holstered or no gun
//! at all ff820fda (0xcbfc2-0xcbfe1). A change to a gun also sets the panel's two timers: the list's (+0x70,
//! the other guns' rows) and the name's (+0x74, the held gun's name). A new character's rows are new, in
//! none of the three states, so at their first update each sounds once: at a next round or a replayed match
//! the two switch sounds play together and the panel lists the guns and names them, with no switch
//! animation. With one gun the other row finds none, so both sounds still play; with none in hand it is
//! ff820fda twice. The panel counts the timers down (its update 0xcc710) and fades what each holds up over
//! its last half second (the list there, the name in FUN_000cc310), the alpha min(1, 2 x seconds left)
//! squared.
//!
//! The rows are still new when they first update, though the character's HUD entry is updated once as it is
//! made (0xbd060, called at 0xba0bd): that update only sets the entry's bit 0 at +0xe8, which the
//! constructor clears, and runs no child. By the next one the kit has been given and drawn (FUN_0008b300,
//! FUN_0008b1f0, FUN_00123fa0).
//!
//! The times go by the view's size (FUN_000cb580: +0x60 full screen, +0x68 half), and the name's is a second
//! more than the list's (FUN_000cbec0: a row that comes from any state but "no gun" sets it so). Reloaded
//! draws one full view, so the full screen's are used: 2.0 and 3.0 s, as a switch's list goes 2.0 s after
//! the draw in todo/71-saryl-99 take02. The squad deathmatch takes are split screen (todo/800 take01: the
//! second gun's row is gone by 1.5 s after the cut, the name by 2.5 s), which fits the half view's 1.4 and
//! 2.4.
//!
//! Which starts (`Start`): a match's, replayed ones too, and squad deathmatch's next round make both sounds
//! (todo/800's takes; todo/dm-bots D1 and D6b for a deathmatch). A deathmatch's respawn lists the guns and
//! makes no sound (todo/dm-bots D2a and D2b: nothing at their respawns). A campaign level's start, a
//! checkpoint load and a squad member's return aren't settled and do nothing here: no sound is to be found
//! at a mission's start in todo/232 take01 or take02.
//!
//! Only the controlled character's is heard or drawn (FUN_000bb220: a character a player slot controls),
//! so a bot and an AI squad member play nothing.

use super::*;

/// How long (s) the panel lists every gun at a character's start: the rows' list time (+0x60, FUN_000cb580)
/// for a full screen.
pub const LIST_TIME: f32 = 2.0;
/// How long (s) the held gun's name stays at a character's start: a second more than the list (FUN_000cbec0
/// sets +0x74 to the list time + 1.0 for a row that comes from any state but "no gun", a new row among them).
pub const NAME_TIME: f32 = 3.0;
/// The last part (s) of each timer over which what it holds up fades: min(1, 2 x left) (0xcc710 for the
/// list, FUN_000cc310 for the name).
const FADE_TIME: f32 = 0.5;
/// The sounds' volume, as a switch's (play.rs `start_switch`).
const VOLUME: f32 = 0.9;

/// How a new character's panel is due to open (`Player::panel_due`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Start {
    /// A match's start (a replayed one's too) or squad deathmatch's next round: both switch sounds.
    Loud,
    /// A deathmatch's respawn: the list and the name, no sound.
    Quiet,
}

/// How a match's start opens the panel, None where this isn't one: a multiplayer map played by the match screens'
/// rules or `BF_MATCH`'s (a replayed match and the pause menu's RESTART come through the same load). A map started
/// with `BF_MAP` alone (`Rules::default`) plays as it did, and a campaign level's start isn't settled (above).
pub fn match_start(multiplayer: bool, rules: &match_rules::Rules) -> Option<Start> {
    (multiplayer && *rules != match_rules::Rules::default()).then_some(Start::Loud)
}

/// The alpha of what a timer holds up with `left` s on it: 1 until the last `FADE_TIME`, then falling to
/// 0 as the square (the game squares it).
pub fn alpha(left: f32) -> f32 {
    let a = (left / FADE_TIME).clamp(0.0, 1.0);
    a * a
}

/// The alpha of the other guns' rows with `left` s on the name's timer (`Player::panel_left`): the list's
/// timer runs out `NAME_TIME - LIST_TIME` sooner.
pub fn list_alpha(left: f32) -> f32 {
    alpha(left - (NAME_TIME - LIST_TIME))
}

/// The panel meets new character `p`'s guns (`l`). Both of the game's rows are new, whatever the guns, so
/// (`Start::Loud`) two switch sounds start together: e1e97460 for a gun in hand and ff820fda for each row
/// without one there, its gun holstered or its slot empty (FUN_000cbec0, 0xcbfc2-0xcbfe1). A character with
/// a gun gets the name's time, the list's with it; one with no gun at all makes the two sounds and gets no
/// time.
pub fn open(p: &mut Player, l: &Loaded, start: Start) {
    let held = l.weapons.get(p.weapon).is_some_and(|w| !w.empty);
    if start == Start::Loud {
        // (the other row first, ff820fda whether it holds a gun on the back or none; then the row of the slot in
        // hand: e1e97460 for a gun there, ff820fda for an empty hand)
        p.sound_queue.extend([(SWITCH_SOUNDS[0], VOLUME), (SWITCH_SOUNDS[usize::from(held)], VOLUME)]);
    }
    if l.weapons.iter().any(|w| !w.empty) {
        p.panel_left = NAME_TIME;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::weapon_pickups::tests::{armed, held};

    /// What a start queues for a character with these guns, slot `hand` in hand (ids and volumes), and the name's
    /// time it sets.
    fn opened(guns: Vec<HeldWeapon>, hand: usize, start: Start) -> (Vec<(u32, f32)>, f32) {
        let mut p = armed(guns, hand);
        let l = p.loaded.take().expect("armed loads it");
        open(&mut p, &l, start);
        (p.sound_queue, p.panel_left)
    }

    /// A match's and a next round's start make both switch sounds in one step, the holstered gun's ("put away",
    /// ff820fda) and the held gun's ("drawn", e1e97460), as the takes of todo/800 hear them within 0.1 s of the cut,
    /// whichever slot is in hand; a deathmatch's respawn makes none. Both open the name's time.
    #[test]
    fn a_start_plays_both_switch_sounds_and_a_respawn_none() {
        let two = || vec![held(1, false), held(1, false)];
        for hand in [0, 1] {
            let (heard, left) = opened(two(), hand, Start::Loud);
            assert_eq!(heard, vec![(0xFF82_0FDA, 0.9), (0xE1E9_7460, 0.9)], "slot {hand} in hand");
            assert_eq!(left, NAME_TIME);
        }
        assert_eq!(opened(two(), 0, Start::Quiet), (vec![], NAME_TIME));
    }

    /// Both rows sound at a start whatever the guns: a one-gun character's is the draw and the empty slot's
    /// ff820fda, an empty hand makes ff820fda twice, and so does a character with no gun, whose panel opens on
    /// nothing. An empty slot's stand-in is no gun.
    #[test]
    fn a_start_goes_by_the_guns() {
        let (gun, none) = (|| held(1, false), || held(1, true));
        let ids = |guns, hand| {
            let (heard, left) = opened(guns, hand, Start::Loud);
            (heard.iter().map(|x| x.0).collect::<Vec<_>>(), left)
        };
        let (drawn, away) = (vec![0xFF82_0FDA, 0xE1E9_7460], vec![0xFF82_0FDA, 0xFF82_0FDA]);
        assert_eq!(ids(vec![gun()], 0), (drawn.clone(), NAME_TIME));
        assert_eq!(ids(vec![gun(), none()], 0), (drawn, NAME_TIME));
        assert_eq!(ids(vec![none(), gun()], 0), (away.clone(), NAME_TIME));
        assert_eq!(ids(vec![], 0), (away.clone(), 0.0));
        assert_eq!(ids(vec![none(), none()], 0), (away, 0.0));
    }

    /// Each timer holds up what it does whole until its last half second, then fades it as the square (the game's
    /// min(1, 2 x left), squared), the list's a second sooner than the name's; 2.0 and 3.0 s on a full screen.
    #[test]
    fn a_starts_list_and_name_fade() {
        assert_eq!((LIST_TIME, NAME_TIME), (2.0, 3.0));
        for (left, name, list) in [(3.0, 1.0, 1.0), (1.5, 1.0, 1.0), (1.25, 1.0, 0.25), (1.0, 1.0, 0.0), (0.5, 1.0, 0.0),
                                   (0.25, 0.25, 0.0), (0.0, 0.0, 0.0), (-1.0, 0.0, 0.0)] {
            assert_eq!((alpha(left), list_alpha(left)), (name, list), "{left} s left");
        }
    }

    /// A match's start opens the panel with its sounds: a multiplayer map by the match screens' rules or BF_MATCH's.
    /// Not a map started with BF_MAP alone, nor a campaign level (unsettled).
    #[test]
    fn a_match_start_is_a_multiplayer_map_by_its_rules() {
        let rules = match_rules::Rules { time_limit: Some(600.0), ..Default::default() };
        assert_eq!(match_start(true, &rules), Some(Start::Loud));
        assert_eq!(match_start(true, &Default::default()), None);
        assert_eq!(match_start(false, &rules), None);
    }
}
