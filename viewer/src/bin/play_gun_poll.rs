//! The squad's weapon poll (#931; viewer/docs/squad/weapon-poll.md): an AI-run character of a squad type changes guns by
//! itself every 2 s, because the gun in its hand ran dry, because it is a launcher, or because its target is beyond that gun's
//! reach and within the stowed one's. The game's FUN_0001a910, called by the AI update at 0x1b179, after the heal poll and
//! before the route steps: play.rs `update_player` runs `frame` in the same place, for every AI-run character alike.
//!
//!  - **Whose** (`polls`): a brain with +0x3c4 bit 8 (0x1a91e), which FUN_00016ff0 sets for a type with h_e78efbb2
//!    (`CharacterType::player_type`): the campaign's four and the marines, every deathmatch and squad deathmatch type of the
//!    data, and Reloaded's classes, which take the flag from the same rule (character_class.rs `Class::apply_seated`). A level
//!    enemy has it clear and never polls, the eight types that carry two guns too (e06, e10, m01, m05). Never the character a
//!    player controls: its AI update doesn't run, so its timer stands still. **Left out**: a script's walk (code 105) switches that
//!    character's brain on while it lasts (FUN_00129530, char+0x834 bit 1), so the game's poll runs for it there.
//!  - **When** (`GunPoll::due`): brain+0x374 is counted down by the AI's time and set to 2.0 again once it has run out
//!    (0x1a986), before any other test; a new brain's is 0, so its first AI frame polls.
//!  - **What** (`decide`), in the game's order: nothing without rounds for the stowed gun (FUN_0004c3e0), nor with both guns
//!    in hand (Tex's berserk: his slots are empty then); a switch asked for (brain+0x904 bit 0) is made whatever the distance;
//!    a bullet-type 2 gun in hand is put away for one that isn't, whatever the distance; else the target decides: its sight
//!    ray clear (its contact's +0x80 bit 3, whichever way the character faces), beyond the held gun's reach and within the
//!    stowed one's (`Gun::reaches`). Nothing brings the shorter gun back once the target is near again.
//!  - **A switch is asked for** (`ran_dry`) when a gun runs dry with nothing to load: FUN_00120d40 posts CBT_OUT_OF_AMMO
//!    (0x52), or CBT_OUT_OF_CHARGE (0x53) for a gun that recharges, and the brain's message handler 0x3dce0 sets the bit for
//!    either (0x3e510). It has no test of who drives the character, and neither the take (FUN_00018150) nor the release
//!    (FUN_00018230) clears it: a member whose gun the player ran dry switches at its first poll after the hand-over.
//!  - **The switch** is CT_TOGGLE_WEAPON (play.rs `toggle_weapon`), refused while the character isn't free (FUN_00117210,
//!    `refused`) and for good by a type whose pickup mode isn't 1, 2 or 3 (FUN_0011e130). The bit is cleared whatever the
//!    toggle answered (0x1ab7b), so one refused is asked for again at the next pull on the empty clip.
//!  - **A skill that is switched off first** (its +0x114: Flint's and McTavish's targeting; Tex's berserk never gets here, both
//!    his guns being in hand): the game pushes GOAL_WEAPON_SWITCH (45) and GOAL_TOGGLE_COMBAT_SKILL (127) in the toggle's
//!    place. By the code no switch comes of it: 45 is pushed in FUN_00024540's mode 0, which doesn't call its start, where its
//!    toggle is, and 127 is refused over 45 (a class 0x20 goal, 0x24598). So nothing is toggled here either and the bit is
//!    cleared, as at 0x1ab18. **Left out**: the 1.5 s the member stands in goal 45 (its update 0x35880 zeroes the move).
//!
//! **Reloaded's own**: the campaign squad and the squad deathmatch's other team have no brain, so their target is the nearest
//! contact whose sight ray is clear (`target`), where the game's is the most threatening one identified (0x49a70). The
//! deathmatch bots poll too (the product owner, 2026-12-23), and their dry guns ask for a switch, where the game's message
//! handler leaves at once in a deathmatch of slots (0x3dcf9), which has no AI; and the range doesn't bring a bot's recharging gun
//! back before half its clip is there again (`RECHARGED`), where the game's rule has an LZR-23 fired dry back for a round or two
//! every 4 s. A character in a hummer's seat doesn't poll, as the game has no riding.
//!
//! Test hook: `BF_WEAPON_LOG=1` (play_weapon_pickups.rs's) prints each switch the poll makes and why (`dry`, `bullet type`,
//! `range`), each it is refused, and each gun run dry; `BF_WEAPON_LOG=2` each poll that switches nothing too, with its figures
//! (a gun's reach there is the one the poll goes by, `Gun::span`: the Bower 20's 28 m, not its 36).

use bf_viewer::bf::character::Game;

use super::*;

/// The poll's period (s): FUN_0001a910 sets brain+0x374 to 2.0 (0x40000000, at 0x1a986) each time it has run out.
const PERIOD: f32 = 2.0;
/// The bullet-type of a gun the poll puts away for another (data+0x40 against 2, 0x1a9fa-0x1aa0c): BTYPE_MESH_PROJECTILE
/// (0x3bd63c), the launchers: the iKhan-GPL, the Sweeper V and the Therm Sweeper among the guns a hand holds.
const LAUNCHED: i64 = 2;
/// The falloff mode of the gun whose reach FUN_0001a760 cuts short (data+0x34 against 2, 0x1a79f): the Bower 20's alone.
const FALLOFF_SQUARED: i64 = 2;
/// The damage under which that gun's target counts as out of its reach ([0x3a4f78] = 1.0, 0x1a7be).
const LEAST_DAMAGE: f32 = 1.0;
/// The pickup modes (type+0x15c) whose toggle has a switch step in FUN_0011e130 (0x11e140-0x11e17c); any other never switches.
/// Of the types with the squad's flag, 0 is the marines', the squad deathmatch's Confeds' and Shrikes' and Edward Kingman's, and
/// 4 the Seers' and the Shrike Hound's. Kingman alone has two guns (Reloaded's, #407).
const SWITCHING_MODES: std::ops::RangeInclusive<i64> = 1..=3;
/// The share of its clip a gun that recharges must hold before the range brings it back to a deathmatch bot's hand, so that no bot
/// flips between its guns (#931's acceptance). **Reloaded's own**: the game's rule takes a gun with a single round
/// (`has_rounds`), and a stowed gun recharges (the takes, play_ammo.rs `recharge`: the LZR-23 a round every 1.25 s). So a bot that
/// had fired its LZR-23 dry at a target beyond its other gun's reach had it back at the next poll with a round or two, dry again,
/// and away at the one after (mp1's Brutus: four switches in 8.3 s). Half is a choice: the LZR-23's 25 rounds, 31 s to
/// recharge, 10 s of fire at its 2.5 rounds a second. The squad and the squad deathmatch's teams keep the game's rule.
const RECHARGED: f32 = 0.5;
/// The MOTION types under which FUN_00117210 says a character isn't free, of those one driven by its type's motions plays here
/// (play_enemies.rs). The posture changes 46 it names itself (MT_TRANSITION, 0x2e): their own block-overlay flag is off in Tex's, the
/// Feral Colonist's and the two mutants' motion sets. The others it refuses by that flag (`<MOTION block-overlay>`, h_0972789f, +0x252
/// bit 1), which the data's 22 sets (ms_*.xml) give the dive 13, the stun 14, the short dodges 17 and 18, the knock-down 25 and the
/// grenade throw 42 wherever they have them, and the dodges 15 and 16 in all but the two hounds'. Other motions have it too, which are
/// no such drive here: the special uses' 37 to 41, the surprise 44, the `spirit` 45, and those of Tex's berserk and Flint's targeting.
const BLOCKS_OVERLAYS: [i64; 9] = [13, 14, 15, 16, 17, 18, 25, 42, 46];

/// The poll's state on a character's brain (`Command::guns`), a new brain's to begin with (FUN_00016ff0: the timer 0 at
/// 0x171af, the bit clear at 0x175a7).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GunPoll {
    /// brain+0x374: the time left to the next poll (s)
    wait: f32,
    /// brain+0x904 bit 0: a switch is asked for, the gun in hand having run dry (`ran_dry`)
    asked: bool,
}

impl GunPoll {
    /// One AI frame of the timer (0x1a939-0x1a986): with time left it is counted down by `dt`, no further than 0, and nothing
    /// is due; run out, it starts again at PERIOD and the poll is due. So a poll comes the frame after the timer reaches 0.
    fn due(&mut self, dt: f32) -> bool {
        if self.wait > 0.0 {
            self.wait = (self.wait - dt).max(0.0);
            return false;
        }
        self.wait = PERIOD;
        true
    }
}

/// Why the poll switches guns (`decide`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reason {
    /// asked for: the gun in hand ran dry (brain+0x904 bit 0, 0x1a9af)
    Dry,
    /// a launcher in hand and none stowed (0x1a9f1-0x1aa0c)
    BulletType,
    /// the target beyond the held gun's reach and within the stowed one's (0x1aa0e-0x1aa67)
    Range,
}

impl Reason {
    /// Its word in the log.
    fn word(self) -> &'static str {
        match self {
            Reason::Dry => "dry",
            Reason::BulletType => "bullet type",
            Reason::Range => "range",
        }
    }
}

/// What the poll reads of one of the character's two guns.
#[derive(Clone, Copy, Debug)]
struct Gun {
    /// data+0x40 (bullet-type)
    bullet_type: i64,
    /// data+0x34, the Damage's falloff mode
    falloff: i64,
    /// data+0x18, the Damage's max (the record's first field, FUN_0018a310 at 0x18a415)
    damage: f32,
    /// FUN_00232520's reach in its holder's hands (m, play_reticle.rs `reach`)
    reach: f32,
    /// whether it has rounds (`has_rounds`)
    rounds: bool,
    /// whether the range may bring it back, stowed: always but for a bot's that is recharging (`recharged`)
    ready: bool,
}

impl Gun {
    /// Gun `w` of `m`'s, `None` for a slot with no gun.
    fn of(m: &Player, w: usize, reserve: &ammo::Reserve) -> Option<Gun> {
        let def = &m.loaded.as_ref()?.weapons.get(w).filter(|h| !h.empty)?.def;
        let clip = m.ammo.get(w).map_or(0, |a| a[0]);
        Some(Gun { bullet_type: def.shots.bullet_type, falloff: def.shots.falloff, damage: def.damage, reach: reticle::reach(m, def),
                   rounds: has_rounds(clip, ammo::carried(m, def, reserve)),
                   ready: !m.brain.as_ref().is_some_and(|b| b.is_bot()) || recharged(clip, def.ammo, def.ammo_regen) })
    }

    /// FUN_0001a850 with FUN_0001a760: whether the gun reaches a target `apart` m off (root node to root node, 3D): its reach at
    /// least the distance (0x1a8f0-0x1a8ff), which for a gun of falloff mode 2 is taken as 0 where its damage there, max x
    /// (1 - distance / reach)^2 (FUN_00223780), is under 1. So the Bower 20 (20.5 at the most, 40 m x 0.9 for its pellets)
    /// reaches 28 m of its 36.
    fn reaches(&self, apart: f32) -> bool {
        let spent = self.falloff == FALLOFF_SQUARED && self.damage * shots::falloff(self.falloff, 1.0 - apart / self.reach) < LEAST_DAMAGE;
        !spent && self.reach >= apart
    }

    /// How far `reaches` says yes (m), for the log: its reach, or the shorter distance at which a gun of falloff mode 2 still
    /// does LEAST_DAMAGE (the same formula turned around).
    fn span(&self) -> f32 {
        let hurts = if self.falloff == FALLOFF_SQUARED { 1.0 - (LEAST_DAMAGE / self.damage).sqrt() } else { 1.0 };
        self.reach * hurts.max(0.0)
    }
}

/// FUN_00023cd0, and FUN_0004c3e0 for the stowed gun: whether a gun with `clip` rounds in it and `carried` to load has any: its
/// clip above 0 or -1 (no end to it), or a stack of its ammo above 0.
fn has_rounds(clip: i64, carried: i64) -> bool {
    clip != 0 || carried > 0
}

/// Whether a gun with `clip` of `size` rounds in it, a round back every `regen` s (0: it doesn't recharge), holds RECHARGED of its
/// clip: what a bot's stowed gun waits for (Reloaded's own).
fn recharged(clip: i64, size: i64, regen: f32) -> bool {
    regen <= 0.0 || clip < 0 || clip as f32 >= size as f32 * RECHARGED
}

/// FUN_0001a910's tests (0x1a9a0-0x1aa67), once the timer has run out: whether to switch from `held` to `stowed`, and why.
/// `asked`: brain+0x904 bit 0; `apart`: how far the target is whose sight ray is clear, None without one.
fn decide(asked: bool, held: &Gun, stowed: &Gun, apart: Option<f32>) -> Option<Reason> {
    if !stowed.rounds {
        return None;
    }
    if asked {
        return Some(Reason::Dry);
    }
    if held.bullet_type == LAUNCHED && stowed.bullet_type != LAUNCHED {
        return Some(Reason::BulletType);
    }
    apart.filter(|&d| !held.reaches(d) && stowed.reaches(d) && stowed.ready).map(|_| Reason::Range)
}

/// `BF_WEAPON_LOG`'s level for the poll's lines: 0 off, 1 the switches, 2 every poll.
fn log_level() -> u8 {
    static LEVEL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| std::env::var("BF_WEAPON_LOG").map_or(0, |v| v.trim().parse::<u8>().unwrap_or(1)))
}

/// A log line of `m`'s at `level`, at its clock, under its brain's name (a deathmatch bot's has its number) or its own, a test
/// map's or the squad deathmatch's NPC's with its number.
fn log(m: &Player, level: u8, what: std::fmt::Arguments) {
    if log_level() >= level {
        let own = || format!("{}{}", unit_name(m), m.npc.map_or(String::new(), |n| format!(" (NPC {})", n.id)));
        let name = m.brain.as_ref().map_or_else(own, |b| b.label().to_string());
        println!("t={:.2} gun poll {name}: {what}", m.sim_time);
    }
}

/// `m`'s gun in hand ran dry with nothing to load (play_ammo.rs `reload_or_click`): the message FUN_00120d40 posts for it, whose
/// case in the brain's handler asks the poll for a switch (0x3e510, brain+0x904 bit 0), whoever drives `m`.
pub fn ran_dry(m: &mut Player) {
    if !std::mem::replace(&mut m.command.guns.asked, true) {
        log(m, 1, format_args!("its gun ran dry: a switch asked for"));
    }
}

/// Whether `m` has the poll: a brain with the squad's flag (0x1a91e), here a character of a type with it. Not a test map's dummy
/// (play_testtools.rs), which stands with no AI.
fn polls(m: &Player, game: &Game) -> bool {
    game.character_type(m.kind).is_some_and(|t| t.player_type) && (m.brain.is_some() || m.npc.is_none_or(|n| n.fight))
}

/// The target the range is measured to, its sight ray clear (its contact's +0x80 bit 3, 0x1aa1f-0x1aa2b), and how far it is, root
/// node to root node: a brain's own target (FUN_00049c60, play_brain.rs `pick`); without a brain the nearest of the contacts with
/// a clear ray, which is Reloaded's own (see the module notes).
fn target(m: &Player, sight: &[Seen]) -> Option<(Who, f32)> {
    let hips = missile::root_point(m);
    let clear = |s: &&Seen| m.sensor.ray_clear(s.who) && (m.brain.is_none() || brain::target(m) == Some(s.who));
    sight.iter().filter(clear).map(|s| (s.who, s.hips.distance(hips))).min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Why the toggle is refused for `m`, whose type has pickup mode `mode`: FUN_0011e130's own test of the mode, and what
/// FUN_00117210 (asked first, 0x11e135) refuses that play.rs `start_switch` doesn't test for the player's key: a MOTION with
/// block-overlay playing or asked (a squad member's dodge or dive, and `BLOCKS_OVERLAYS` for a character driven by its type's
/// motions, play_enemies.rs), a posture change, and the other overlays. None where it may start.
fn refused(m: &Player, mode: i64) -> Option<&'static str> {
    let blocks = |mt: i64| BLOCKS_OVERLAYS.contains(&mt);
    if !SWITCHING_MODES.contains(&mode) {
        Some("its type's pickup mode has no switch")
    } else if heal::blocking_motion(m) || heal::blocking_motion_asked(m) || m.enemy.motion.is_some_and(|p| blocks(p.mt)) || m.enemy.drive.is_some_and(|d| blocks(d.mt)) {
        Some("a motion that blocks overlays")
    } else if matches!(m.action, Action::Crouching | Action::Rising) {
        Some("a posture change")
    } else if m.gun_use.is_some() || m.special.is_some() || m.goals.alert.overlay().is_some() {
        Some("another overlay plays")
    } else {
        None
    }
}

/// One AI frame of the poll for `m` (FUN_0001a910; see the module notes), after its sense step: `sight` the frame's sight list,
/// `reserve` the squad's ammo.
pub fn frame(m: &mut Player, sight: &[Seen], game: &Game, reserve: &ammo::Reserve, dt: f32) {
    let _part = frame_parts::Part::Goals.time();
    if !polls(m, game) || !m.command.guns.due(dt) {
        return;
    }
    // (both guns in hand: no gun in a slot for FUN_0004c3e0 to find, 0x1a9a2)
    let guns = m.loaded.as_ref().map_or(0, |l| l.weapons.len());
    if guns < 2 || m.second.is_some() {
        if guns > 1 {
            log(m, 2, format_args!("both its guns in hand: nothing stowed"));
        }
        return;
    }
    let other = (m.weapon + 1) % guns;
    let (Some(held), Some(stowed)) = (Gun::of(m, m.weapon, reserve), Gun::of(m, other, reserve)) else { return };
    let target = target(m, sight);
    let asked = m.command.guns.asked;
    let label = |m: &Player, w: usize| m.loaded.as_ref().map_or(String::new(), |l| l.weapons[w].def.label.clone());
    let figures = |m: &Player| format!("{} in hand reaches {:.1} m, {} stowed {:.1} m{}; {}", label(m, m.weapon), held.span(), label(m, other), stowed.span(),
                                       if !stowed.rounds { " with no rounds" } else if !stowed.ready { ", recharging" } else { "" },
                                       target.map_or("no target with a clear sight ray".into(), |(w, d)| format!("{w:?} {d:.1} m off")));
    let Some(why) = decide(asked, &held, &stowed, target.map(|t| t.1)) else {
        if log_level() > 1 {
            log(m, 2, format_args!("keeps its gun: {}{}", figures(m), if asked { " (a switch asked for)" } else { "" }));
        }
        return;
    };
    // (cleared whatever the toggle answers, 0x1ab7b, and on the goals' path with it, 0x1ab18)
    m.command.guns.asked = false;
    let said = if log_level() > 0 { figures(m) } else { String::new() };
    if skills::heal_toggles(m) {
        log(m, 1, format_args!("no switch ({}): its skill is on ({said})", why.word()));
        return;
    }
    let mode = game.character_type(m.kind).map_or(0, |t| t.pickup_mode);
    let refusal = refused(m, mode).or_else(|| (!toggle_weapon(m)).then_some("not free to act"));
    match refusal {
        Some(r) => log(m, 1, format_args!("a switch ({}) refused, {r} ({said})", why.word())),
        None => log(m, 1, format_args!("switches guns ({}): {said}", why.word())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The capture's step (s).
    const DT: f32 = 1.0 / 15.0;

    /// A gun reaching `reach` m, with rounds, of the plain sort (an instant or bolt gun, no falloff).
    fn gun(reach: f32) -> Gun {
        Gun { bullet_type: 0, falloff: 0, damage: 8.0, reach, rounds: true, ready: true }
    }

    /// The four's and the deathmatch types' guns, by the data's ranges (objecttypes-common, objecttypes-dm).
    const FOLEY: f32 = 60.0;
    const LZR_23: f32 = 90.0;

    /// The Bower 20 (range 40 with six pellets at once, so 36; damage 16.25 to 20.5, falloff mode 2).
    fn bower() -> Gun {
        Gun { falloff: FALLOFF_SQUARED, damage: 20.5, ..gun(36.0) }
    }

    /// Hawk's Foley in hand and her LZR-23 stowed: the switch is for a target between the two reaches alone, and none brings
    /// the Foley back.
    #[test]
    fn a_target_between_the_reaches_switches_to_the_longer_gun() {
        let (foley, lzr) = (gun(FOLEY), gun(LZR_23));
        assert_eq!(decide(false, &foley, &lzr, Some(70.0)), Some(Reason::Range));
        assert_eq!(decide(false, &foley, &lzr, Some(30.0)), None, "within the gun in hand's reach");
        assert_eq!(decide(false, &foley, &lzr, Some(60.0)), None, "at the reach is within it");
        assert_eq!(decide(false, &foley, &lzr, Some(90.0)), Some(Reason::Range), "and within the other's");
        assert_eq!(decide(false, &foley, &lzr, Some(90.1)), None, "beyond both");
        assert_eq!(decide(false, &foley, &lzr, None), None, "no target with a clear sight ray");
        for d in [5.0, 30.0, 59.0, 70.0, 95.0] {
            assert_eq!(decide(false, &lzr, &foley, Some(d)), None, "the longer gun in hand stays, {d} m off");
        }
    }

    /// A dry gun switches whatever the distance, to a gun with rounds only; a stowed gun with none is never taken for range or
    /// for a launcher either.
    #[test]
    fn a_dry_gun_switches_to_one_with_rounds() {
        let (foley, lzr) = (gun(FOLEY), gun(LZR_23));
        let empty = Gun { rounds: false, ..lzr };
        for apart in [None, Some(5.0), Some(70.0), Some(200.0)] {
            assert_eq!(decide(true, &foley, &lzr, apart), Some(Reason::Dry));
            assert_eq!(decide(true, &lzr, &foley, apart), Some(Reason::Dry), "the shorter gun too");
            assert_eq!(decide(true, &foley, &empty, apart), None);
        }
        assert_eq!(decide(false, &foley, &empty, Some(70.0)), None);
        assert_eq!(decide(false, &Gun { bullet_type: LAUNCHED, ..foley }, &empty, Some(5.0)), None);
    }

    /// A launcher in hand goes away for a plain gun with no look at the distance or a target; two launchers are weighed by range.
    #[test]
    fn a_launcher_in_hand_is_put_away() {
        let (launcher, plain) = (Gun { bullet_type: LAUNCHED, ..gun(190.0) }, gun(FOLEY));
        assert_eq!(decide(false, &launcher, &plain, None), Some(Reason::BulletType));
        assert_eq!(decide(false, &launcher, &plain, Some(100.0)), Some(Reason::BulletType));
        assert_eq!(decide(false, &launcher, &Gun { bullet_type: LAUNCHED, ..gun(80.0) }, Some(50.0)), None);
        assert_eq!(decide(false, &plain, &launcher, Some(30.0)), None, "none is taken for a target in reach");
    }

    /// The Bower 20 counts as reaching only as far as its best damage there is 1 or more: 28 m of its 36.
    #[test]
    fn a_shotgun_reaches_as_far_as_it_hurts() {
        let b = bower();
        assert!(b.reaches(28.0) && !b.reaches(28.1), "20.5 x (1 - d / 36)^2 is 1 at 28.05 m");
        assert!(!b.reaches(36.0) && !b.reaches(80.0));
        assert!(b.reaches(b.span() - 0.01) && !b.reaches(b.span() + 0.01), "the log's reach is the one it goes by: {}", b.span());
        assert_eq!(gun(LZR_23).span(), LZR_23);
        assert_eq!(decide(false, &b, &gun(LZR_23), Some(30.0)), Some(Reason::Range), "the deathmatch Brutus's two guns");
        assert_eq!(decide(false, &b, &gun(LZR_23), Some(20.0)), None);
        assert_eq!(decide(false, &gun(20.0), &b, Some(30.0)), None, "nor is it taken for a target there");
    }

    /// The rounds test: a clip above 0 or endless, or rounds to load.
    #[test]
    fn a_gun_has_rounds_in_its_clip_or_to_load() {
        assert!(has_rounds(1, 0) && has_rounds(-1, 0) && has_rounds(0, 5));
        assert!(!has_rounds(0, 0));
    }

    /// A bot's LZR-23 fired dry goes away for its other gun, and the range has it back only with half its clip (Reloaded's own);
    /// a dry gun in hand takes it with what it has. The game's rule, the squad's, takes it back with a round.
    #[test]
    fn a_bots_recharging_gun_waits_for_half_its_clip() {
        assert!(!recharged(0, 50, 1.25) && !recharged(24, 50, 1.25) && recharged(25, 50, 1.25));
        assert!(recharged(0, 30, 0.0) && recharged(-1, -1, 1.25), "a gun that doesn't recharge, and one with no end to it");
        let (bower, lzr) = (bower(), gun(LZR_23));
        let spent = Gun { ready: false, ..lzr };
        assert_eq!(decide(true, &spent, &bower, Some(44.0)), Some(Reason::Dry), "away, though the Bower doesn't reach");
        assert_eq!(decide(false, &bower, &spent, Some(44.0)), None, "not back with a round");
        assert_eq!(decide(false, &bower, &lzr, Some(44.0)), Some(Reason::Range), "back once it's charged");
        assert_eq!(decide(true, &bower, &spent, Some(44.0)), Some(Reason::Dry));
    }

    /// The timer: a new brain's first frame polls, then every 2 s; a long frame doesn't bring two.
    #[test]
    fn it_polls_at_once_and_then_every_two_seconds() {
        let mut p = GunPoll::default();
        let polls: Vec<usize> = (0..100).filter(|_| p.due(DT)).collect();
        assert_eq!(polls[0], 0);
        for w in polls.windows(2) {
            let s = (w[1] - w[0]) as f32 * DT;
            assert!((PERIOD..PERIOD + 2.5 * DT).contains(&s), "{s} s apart");
        }
        let mut p = GunPoll::default();
        assert!(p.due(DT) && !p.due(5.0) && p.due(DT) && !p.due(DT));
    }

    /// A dry gun asks once and the ask stays until the poll takes it, whoever drives the character.
    #[test]
    fn a_dry_gun_asks_for_a_switch() {
        for controlled in [false, true] {
            let mut m = Player::new(OTHER);
            m.controlled = controlled;
            assert!(!m.command.guns.asked);
            ran_dry(&mut m);
            ran_dry(&mut m);
            assert!(m.command.guns.asked);
            m.command.released();
            assert!(m.command.guns.asked, "a hand-over keeps it (FUN_00018230)");
        }
    }

    /// Only a type with the squad's flag polls: not a level enemy, nor a dummy of a squad type; a bot and a member do.
    #[test]
    fn only_the_squads_types_poll() {
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let (squad, enemy) = (7u32, 8u32);
        for (key, player_type) in [(squad, true), (enemy, false)] {
            game.character_types.insert(key, bf_viewer::bf::character_type::CharacterType { player_type, pickup_mode: 2, ..Default::default() });
        }
        let of = |kind: u32, fight: Option<bool>| {
            let mut m = Player::new(OTHER);
            m.kind = kind;
            m.npc = fight.map(|fight| testtools::Npc { id: 1, fight, face: 0.0, follow: false });
            m
        };
        assert!(polls(&of(squad, None), &game) && polls(&of(squad, Some(true)), &game));
        assert!(!polls(&of(squad, Some(false)), &game), "a dummy has no AI");
        assert!(!polls(&of(enemy, None), &game) && !polls(&of(enemy, Some(true)), &game));
        let mut bot = of(squad, Some(true));
        bot.brain = Some(brain::Brain::bare(false));
        assert!(polls(&bot, &game));
    }

    /// The pickup modes: 1, 2 and 3 switch; 0 and 4 never do. A dodge, a stun or a posture change holds a switch back.
    #[test]
    fn the_toggle_is_refused_by_the_mode_and_by_motions() {
        let mut m = Player::new(OTHER);
        for mode in 0..=5 {
            assert_eq!(refused(&m, mode).is_none(), (1..=3).contains(&mode), "mode {mode}");
        }
        for mt in [15, enemies::MT_DIZZY, enemies::MT_KNOCKDOWN] {
            enemies::drive(&mut m, mt, None, true);
            assert!(refused(&m, 2).is_some(), "motion type {mt}");
        }
        enemies::drive(&mut m, enemies::MT_RUN, None, true);
        assert!(refused(&m, 2).is_none(), "a run lets the switch play over it");
        m.action = Action::Rising;
        assert!(refused(&m, 2).is_some());
    }

    /// A character of the sight list with its hips at `hips`, a body and a target.
    fn seen(who: Who, hips: Vec3) -> Seen {
        Seen { who, team: 1, hips, head: hips + Vec3::Y * 0.9, feet: hips - Vec3::Y, solid: true, quick: false, raising: false, target: true, alive: true,
               visibility: 1.0, stealth: 2.6 }
    }

    /// Whom the range is measured to: without a brain the nearest contact with a clear ray, with one its own target, and only
    /// while its ray is clear.
    #[test]
    fn the_target_is_one_whose_sight_ray_is_clear() {
        let mut m = Player::new(OTHER);
        let near = seen(Who::Npc(2, 0), Vec3::new(20.0, 0.0, 0.0));
        let far = seen(Who::Npc(3, 0), Vec3::new(70.0, 0.0, 0.0));
        let sight = [near, far];
        assert_eq!(target(&m, &sight), None, "no contact");
        for s in &sight {
            m.sensor.remember(s.who, s.hips);
        }
        m.sensor.set_lines(far.who, true, false);
        assert_eq!(target(&m, &sight).map(|t| t.0), Some(far.who), "the near one's ray is blocked");
        m.sensor.set_lines(near.who, true, false);
        assert_eq!(target(&m, &sight).map(|t| t.0), Some(near.who));
        let mut b = brain::Brain::bare(false);
        b.set_target(Some(far.who));
        m.brain = Some(b);
        assert_eq!(target(&m, &sight).map(|t| t.0), Some(far.who), "its own target, though another is nearer");
        m.sensor.set_lines(far.who, false, true);
        assert_eq!(target(&m, &sight), None, "the muzzle line isn't asked, the ray is");
    }
}
