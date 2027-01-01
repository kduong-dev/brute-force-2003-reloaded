//! The HUD's weapon panel as a character starts (#938).
//!
//! The game's panel has a row for each of two guns, and each row watches its own slot (its update 0xcb970,
//! the state setter FUN_000cbec0): no gun, holstered, or in hand. A row that changes to a gun plays the
//! switch's sound for where the gun now is (in hand e1e97460, holstered ff820fda) and sets the panel's two
//! timers: the list's (+0x70, the other guns' rows) and the name's (+0x74, the held gun's name, a second
//! longer). So the new characters of a next round or a replayed match make both sounds at once, list
//! every gun and name it, with no switch animation. The panel counts the two down (FUN_000cc710) and fades
//! each over its last half second (0xcc310), the alpha min(1, 2 x seconds left) squared.
//!
//! The times go by the view's size (FUN_000cb580: +0x60 / +0x64 full screen, +0x68 / +0x6c half).
//! Reloaded draws one full view, so the full screen's are used: 2.0 and 3.0 s, as a switch's list goes
//! 2.0 s after the draw in todo/71-saryl-99 take02. The squad deathmatch takes are split screen (todo/800
//! take01: the second gun's row is gone by 1.5 s after the cut, the name by 2.5 s), which fits the half
//! view's 1.4 and 2.4.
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
/// sets +0x74 to the list time + 1.0 for a holstered gun, and to the row's +0x64, 3.0 full screen, for one
/// taken from nothing).
pub const NAME_TIME: f32 = 3.0;
/// The last part (s) of each timer over which what it holds up fades: min(1, 2 x left) (FUN_000cc710 for
/// the list, 0xcc310 for the name).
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

/// The panel meets new character `p`'s guns (`l`): its rows change from nothing, so (`Start::Loud`) the
/// holstered gun's sound and the held gun's start together, and the name's time begins, the list's with
/// it. A character with one gun plays its draw alone, its row being the only one to change (inferred:
/// no take has one). One with no gun makes nothing.
pub fn open(p: &mut Player, l: &Loaded, start: Start) {
    let held = l.weapons.get(p.weapon).is_some_and(|w| !w.empty);
    let stowed = l.weapons.iter().enumerate().any(|(i, w)| i != p.weapon && !w.empty);
    if !held && !stowed {
        return;
    }
    if start == Start::Loud {
        // (ff820fda for a holstered gun, e1e97460 for the one in hand: SWITCH_SOUNDS' two)
        if stowed {
            p.sound_queue.push((SWITCH_SOUNDS[0], VOLUME));
        }
        if held {
            p.sound_queue.push((SWITCH_SOUNDS[1], VOLUME));
        }
    }
    p.panel_left = NAME_TIME;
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

    /// The rows that change are the ones with a gun: a one-gun character's start is its draw alone (inferred, see
    /// `open`), an empty hand with a gun on the back holsters it alone, and a character with no gun makes and opens
    /// nothing. An empty slot's stand-in is no gun.
    #[test]
    fn a_start_goes_by_the_guns() {
        let (gun, none) = (|| held(1, false), || held(1, true));
        let ids = |guns, hand| {
            let (heard, left) = opened(guns, hand, Start::Loud);
            (heard.iter().map(|x| x.0).collect::<Vec<_>>(), left)
        };
        assert_eq!(ids(vec![gun()], 0), (vec![0xE1E9_7460], NAME_TIME));
        assert_eq!(ids(vec![gun(), none()], 0), (vec![0xE1E9_7460], NAME_TIME));
        assert_eq!(ids(vec![none(), gun()], 0), (vec![0xFF82_0FDA], NAME_TIME));
        assert_eq!(ids(vec![], 0), (vec![], 0.0));
        assert_eq!(ids(vec![none(), none()], 0), (vec![], 0.0));
    }

    /// Each timer holds up what it does whole until its last half second, then fades it as the square (0xcc310's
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
