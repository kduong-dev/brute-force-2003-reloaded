//! A hit on a squad member (#471; viewer/docs/squad/hits-and-deaths.md, todo/471-squad-knockdown/
//! leads.md): what the game's brain makes of it, which is a dodge or nothing, never a knock-down.
//!
//! **The game never knocks down, stuns or pushes a living squad member.** Nothing in the damage path
//! moves a living character (the damage handler 0x125600 asks for a shove only for a body dead before
//! and after the hit; FUN_00115f90's CBT_DAMAGED case and FUN_00125ad0 move nothing: the rumble, the HUD's
//! marks, the hurt line, the blood), and CT_KNOCKDOWN (28) and CT_DIZZY (25) have one sender each, the
//! starts of GOAL_KNOCKDOWN (0x40870) and GOAL_STUN (0x3f460), which no squad personality lists; the
//! four's motion sets have no MT_KNOCKDOWN or MT_DIZZY either, and a request for a motion type the
//! current motion has no transition to changes nothing (FUN_0012eab0). A blast gathers a character met
//! through a bone body as one entry and no push (FUN_00224a90: only a built ragdoll, a dead body, is
//! pushed). The demo's ragdoll knock-down for a hit of 15 or more (#129's first reading, the squad's
//! own) was most likely the dodge clip seen in a capture; it is gone, and the ragdoll is the dead's.
//!
//! **The controlled character** has no reaction beyond the hit's effects: taking control clears the
//! brain's on bit (brain+0x14 bit 1, FUN_00129530 at 0x12961b), and the brain's damage handler (0x3dce0,
//! CBT_DAMAGED case 0x3e528) leaves at once with it clear: no EVT_DAMAGED, no goal, no motion
//! (todo/145-hawk-actions take14, #73 take10, #28 take20: the red marks and the bar, nothing else).
//!
//! **An AI member** has a squad brain (brain+0x3c4 bit 8), starts in FOLLOW and is never in FREEWILL, so
//! `default`'s STUN / KNOCKDOWN draws never reach it: its personality is its command mode's
//! (`TypeAi::personalities`, play_orders.rs `personality_of`). A hit that doesn't kill posts, by the
//! EVT_DAMAGED case 0x3e756:
//!
//!  - the attacker is the victim itself (its own grenade): nothing (0x3e844);
//!  - the attacker a character of a player-flag type (type+0x1a8 bit 0: the four, a deathmatch class, a
//!    marine; controlled or under AI): EVT_DAMAGED_BY_PC (35, 0x3e891-0x3e8df);
//!  - no enemy known: EVT_DAMAGED_NO_ENEMIES (30, GOAL_INVESTIGATE_GUARD: no dodge; not modelled here, an
//!    own-squad attacker posts none) and out;
//!  - an enemy known: EVT_DAMAGE_HEAVY / _LIGHT (the squad modes' entries for them are GUARD's NOOPs), then
//!    EVT_DAMAGED (13) itself only for a hostile attacker who is visible (visibility over 0.1 or
//!    FUN_0004d140's yes; 0x3e9cf-0x3ea33). The heavy damage as such draws nothing in any squad mode.
//!
//! An event is taken when it is the heap's front and ranks above the running goal's own event (FUN_0003abe0;
//! play_restart.rs): any positive priority over the base goal, a negative one is off (GUARD's 35 at -15),
//! and while the member fights its attack goal's EVT_ENEMY_SEEN (18, decay 0 in every squad mode) stands
//! over EVT_DAMAGED_BY_PC (15) but not over EVT_DAMAGED (20.2). The entry's goal is drawn by weight
//! (`EventEntry::draw`, FUN_00054c40; data `common/ai/personality.xml`):
//!
//! | event | FOLLOW h_169b2725 | WINGMAN h_ea20a17d | GUARD h_155e52d6 | MOVE_OUT h_0f69b8b2 |
//! |---|---|---|---|---|
//! | 13 EVT_DAMAGED (20.2; MOVE_OUT 20) | NOOP 2 : DODGE 1 | DODGE 1 : NOOP 4 | NOOP | NOOP |
//! | 35 EVT_DAMAGED_BY_PC (15) | DODGE alone | DODGE 1 : NOOP 2 | -15, off | no entry |
//!
//! GOAL_DODGE's start (0x40420) is the enemies' (play_vary.rs `dodge_start`: the type's MT_DODGE_LEFT /
//! _RIGHT, the DODGE cooldown off, a coin for the side, 5 m feelers with one flip, both blocked: refused;
//! `dodge_sent`: DODGE 3 s). A refused start is struck out and the entry drawn again, so a lone DODGE inside
//! the cooldown drops the event. The goal's class is 0x30: nothing interrupts its clip. The clip is
//! `Action::Dodge` (play.rs `squad_ai`, MT_DODGE_LEFT / _RIGHT: Hawk's cartwheel, Brutus's shoulder roll). The
//! start of GOAL_DIVE (0x40af0, EVT_GRENADE_NEAR) sets the DODGE cooldown to 7 s, with the STUN, KNOCKDOWN
//! and DIVE ones (`dived`): a member that dives from a grenade doesn't dodge its blast.
//!
//! Footage (todo/reference/Friendly Fire.mp4: AI Hawk under the controlled Tex's automatic fire, a
//! cartwheel at ~1.2, 4.3, 7.25, 11.95 and 14.95 s, each on the first hit 3 s after the last one's start;
//! Friendly Fire 2 + Death Cam.mp4: AI Brutus under single shots, a roll at ~1.5 s and ~4.8 s) is FOLLOW's
//! lone DODGE on EVT_DAMAGED_BY_PC and the 3 s cooldown. **Guesses (the demo's):** the member fights while
//! a hostile is in its sight now (`fighting`: the attack goal's EVT_ENEMY_SEEN running); the attacker
//! of EVT_DAMAGED is visible when the member knows it as a contact; a member that isn't standing (kneeling,
//! mid-clip, in a special use) starts no dodge, as `step_player` plays one only from a stand (a kneeling one
//! is stood up by the hit, as the dodge key does it: `restart_idle`); a hit the brain takes restarts the
//! follow's idle (`restart_idle`: Hawk stands upright for the 2.8 s between two cartwheels under Tex's fire,
//! Friendly Fire.mp4 at 1.5-4.3 s, where the demo's idle would have her kneeling 1.2-2.7 s after the clip);
//! an enemy's hit on a member is unfilmed (todo/471-squad-knockdown/shotlist.md).
//!
//! Test hooks: BF_COMBAT_LOG=1 prints each hit, then this module's line for it (the events, the entry's
//! draw, the dodge or why none); `BF_TEST_HURT=<character>,<amount>[:by=<character>][:fall],<s>...`
//! (play_chatter.rs) hits a member with a named attacker.

use bf_viewer::bf::character::Game;
use bf_viewer::bf::personality::{EventEntry, EVT_DAMAGED, EVT_DAMAGED_BY_PC, GOAL_DODGE, GOAL_NOOP};

use super::*;

/// EVT_ENEMY_SEEN's priority (18, decay 0 in every squad mode's personality): the event of the attack goal
/// a fighting member runs, which an event has to rank above to be taken (play_enemies.rs, play_restart.rs
/// `ATTACK_PRIORITY`).
const FIGHT_PRIORITY: f32 = 18.0;

/// The DODGE cooldown GOAL_DIVE's start sets (s): 7.0 on the STUN (brain+0xe4), KNOCKDOWN (+0xd4), DODGE
/// (+0x104) and DIVE (+0xf4) cooldowns (0x40dfb-0x40e62: each object's +4 and +0xc = 7.0, flags bit 0 set).
pub const DIVE_COOLDOWN: f32 = 7.0;

/// The attacker of a hit as the brain's damage handler sees it (the EVT_DAMAGED case, 0x3e756; see the
/// module notes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attacker {
    /// the victim itself (its own grenade): the handler stops there (0x3e844)
    pub itself: bool,
    /// a character of a player-flag type (type+0x1a8 bit 0, `CharacterType::player_type`)
    pub squad_type: bool,
    /// its side is hostile to the victim's (the flag set at 0x3e86f-0x3e88c)
    pub hostile: bool,
    /// the victim's sensor has it as a contact: the demo's stand-in for the visibility test
    /// (0x3e9cf-0x3ea33: its visibility over 0.1, or FUN_0004d140's vision test)
    pub known: bool,
}

/// The events a hit that doesn't kill posts to a squad brain and that can draw a dodge, from the
/// attacker (None: no character, as the trainer's `hit`, a fall, a liquid: nothing here, the brain gets at
/// most EVT_DAMAGE_HEAVY / _LIGHT, whose squad entries are GUARD's NOOPs) and whether the brain knows an
/// enemy (brain+0x3c4 bit 7 clear): EVT_DAMAGED_BY_PC for a squad-type attacker, EVT_DAMAGED when an enemy is
/// known and the attacker is a hostile it can see. EVT_DAMAGED_NO_ENEMIES (30: GOAL_INVESTIGATE_GUARD, or
/// off) and the heavy and light events draw no dodge in any squad mode, so they aren't listed.
pub fn events(by: Option<Attacker>, enemy_known: bool) -> Vec<i64> {
    let Some(a) = by.filter(|a| !a.itself) else { return vec![] };
    let mut out = vec![];
    if a.squad_type {
        out.push(EVT_DAMAGED_BY_PC);
    }
    if enemy_known && a.hostile && a.known {
        out.push(EVT_DAMAGED);
    }
    out
}

/// Whether event entry `entry` is taken: it ranks above the running goal's own event. A negative or zero
/// priority is off (GUARD's EVT_DAMAGED_BY_PC at -15, the base goal's own); in a fight the attack goal's
/// EVT_ENEMY_SEEN, 18, stands over what ranks under it.
pub fn taken(entry: &EventEntry, fighting: bool) -> bool {
    entry.priority > if fighting { FIGHT_PRIORITY } else { 0.0 }
}

/// The goal `entry` draws for the roll `u` (FUN_00054c40) with the goals in `out` struck out, the dodge or
/// not: GOAL_DODGE, GOAL_NOOP, or None when the entry has no goal left (every one refused).
pub fn draw(entry: &EventEntry, u: f32, out: &[i64]) -> Option<i64> {
    entry.draw(u, out)
}

/// An event's name for the log (the EVT_ name table 0x3bdb98).
fn event_name(ev: i64) -> &'static str {
    if ev == EVT_DAMAGED_BY_PC { "EVT_DAMAGED_BY_PC" } else { "EVT_DAMAGED" }
}

/// Whether the member fights: it sees a hostile now, so its attack goal runs under EVT_ENEMY_SEEN's 18. The
/// demo's guess (the attack goal's own event is kept at 18 "if sight is kept": the data's note on it,
/// play_enemies.rs `FIGHT_PRIORITY`).
fn fighting(u: &Player) -> bool {
    u.sensor.seen_now()
}

/// A hit that left AI squad member `u` alive: the events it posts and what its mode's personality makes of
/// them, `cause` saying who dealt it. A dodge goes to `Player::dodge_request`, which `squad_ai` plays
/// (`Action::Dodge`); the DODGE cooldown starts with it. The controlled character, a test map NPC, an
/// enemy and one with a brain take no part (the first has no brain on, the enemies' hits are
/// play_enemies.rs `damaged`).
pub fn hit(u: &mut Player, game: &Game, cause: &chatter::Cause) {
    if u.dead || u.controlled || !u.in_squad() || u.brain.is_some() {
        return;
    }
    let Some(by) = cause.by else { return };
    let attacker = Attacker {
        itself: by == u.who(),
        squad_type: match by {
            Who::Squad(_) => true,
            Who::Npc(_, kind) => game.character_type(kind).is_some_and(|t| t.player_type),
        },
        // (the squad's own are never hostile to it; another side's is, unless the hit says it is its own)
        hostile: !cause.friendly && !matches!(by, Who::Squad(_)),
        known: u.sensor.knows(by),
    };
    let events = events(Some(attacker), u.sensor.known() > 0);
    let log = std::env::var("BF_COMBAT_LOG").is_ok();
    if events.is_empty() {
        if log {
            println!("t={:.2} hit reaction {}: no event from {attacker:?} ({} enemies known): nothing", u.sim_time, unit_name(u), u.sensor.known());
        }
        return;
    }
    let personality = orders::personality_of(u, game);
    let mut entries: Vec<(i64, &EventEntry)> = events.iter().filter_map(|&ev| game.personality_entry(personality, ev).map(|e| (ev, e))).collect();
    if log {
        for ev in events.iter().filter(|ev| !entries.iter().any(|e| e.0 == **ev)) {
            println!("t={:.2} hit reaction {}: {} has no entry in h_{personality:08x} ({}): nothing", u.sim_time, unit_name(u), event_name(*ev), u.command.mode.name());
        }
    }
    // (the heap's front first: the higher priority)
    entries.sort_by(|a, b| b.1.priority.total_cmp(&a.1.priority));
    let fights = fighting(u);
    for (ev, entry) in entries {
        let name = event_name(ev);
        if !taken(entry, fights) {
            if log {
                println!("t={:.2} hit reaction {}: {name} (h_{personality:08x}'s priority {}) not taken: {}", u.sim_time, unit_name(u), entry.priority,
                         if entry.priority <= 0.0 { "off" } else { "the attack goal's EVT_ENEMY_SEEN, 18, is over it" });
            }
            continue;
        }
        // (an entry with no dodge in it draws NOOP, which consumes the event: no random draw)
        if !entry.goals.iter().any(|g| g.0 == GOAL_DODGE) {
            continue;
        }
        restart_idle(u);
        if let Some(left) = dodge(u, game, entry, name, personality, log) {
            u.dodge_request = Some(left);
            return;
        }
    }
}

/// A hit the brain takes restarts the follow's idle: it has not stood still since it moved (play.rs `squad_ai`: the
/// kneel comes `KNEEL_AFTER` + a jitter after, the first pause drawn again), so a member shot again and again
/// stays on its feet and a kneeling one stands up (its crouch asked off at its next step). A fit, not the game's
/// code (the goal stack's resume isn't traced): Friendly Fire.mp4's Hawk, under Tex's automatic fire, is upright
/// at 1.5-4.3 s between her two cartwheels, where the demo's idle, counting from the clip, kneels her 1.2-2.7 s
/// after it and the next cartwheel finds her kneeling.
fn restart_idle(u: &mut Player) {
    u.still_time = 0.0;
    u.idle_pause = 0;
    u.idle_left = 0.0;
}

/// `entry`'s goal drawn for `u` and GOAL_DODGE's start when it is the dodge, as EVT_SHOT_AT's draw does
/// for the enemies (play_restart.rs `shot_at_draw`): a goal whose start refuses is struck out and the entry
/// drawn again (FUN_00054bc0), NOOP consumes the event. Some(left) when a dodge starts, the DODGE cooldown
/// set (`vary::dodge_sent`); None else.
fn dodge(u: &mut Player, game: &Game, entry: &EventEntry, name: &str, personality: u32, log: bool) -> Option<bool> {
    let t = game.character_type(u.kind);
    let has = |mt: i64| enemies::has_motion(game, t, mt);
    let dodges = has(cover::MT_DODGE_LEFT) || has(cover::MT_DODGE_RIGHT);
    let mut out: Vec<i64> = vec![];
    let mut why: Vec<String> = vec![];
    loop {
        let r = u.unit();
        let Some(goal) = draw(entry, r, &out) else { break };
        match goal {
            GOAL_NOOP => {
                if log {
                    println!("t={:.2} hit reaction {}: {name} (h_{personality:08x}'s {:?}): NOOP{}", u.sim_time, unit_name(u), entry.goals,
                             if why.is_empty() { String::new() } else { format!(" ({})", why.join("; ")) });
                }
                return None;
            }
            GOAL_DODGE => match start(u, dodges) {
                Ok(mt) => {
                    if log {
                        println!("t={:.2} hit reaction {}: {name} (h_{personality:08x}'s {:?}): GOAL_DODGE ({})", u.sim_time, unit_name(u), entry.goals,
                                 enemies::mt_name(mt));
                    }
                    return Some(mt == cover::MT_DODGE_LEFT);
                }
                Err(e) => why.push(format!("GOAL_DODGE refused: {e}")),
            },
            g => why.push(format!("goal {g} not modelled")),
        }
        out.push(goal);
        if out.len() >= entry.goals.len() {
            break;
        }
    }
    if log {
        println!("t={:.2} hit reaction {}: {name} (h_{personality:08x}'s {:?}): dropped ({})", u.sim_time, unit_name(u), entry.goals, why.join("; "));
    }
    None
}

/// GOAL_DODGE's start for `u` (0x40420: `vary::dodge_start`, the type's dodges, the cooldown, the coin and the
/// feelers), refused too when the member isn't standing or already has a dodge or a dive going (class 0x30:
/// nothing interrupts it; the demo plays a dodge from a stand only) or is in a special use. The dodge's
/// motion; the send sets the cooldowns (`vary::dodge_sent`).
fn start(u: &mut Player, dodges: bool) -> Result<i64, String> {
    if u.dodge_request.is_some() || !matches!(u.action, Action::None) || u.special.is_some() {
        return Err(format!("busy: action {:?}, a dodge asked {}, a special use {}", u.action, u.dodge_request.is_some(), u.special.is_some()));
    }
    let (mt, _) = vary::dodge_start(u, dodges, false, false)?;
    vary::dodge_sent(u);
    // (FUN_0003f0e0(0): stood up)
    u.goals.vary.crouch = false;
    Ok(mt)
}

/// One frame (`dt` s) of an AI squad member's DODGE cooldown (brain+0x104, on the brain's timer list: the
/// AI update FUN_0001afe0 ticks it at 0x1b0d7; `vary::Vary::ai_step` for the brains).
pub fn tick(u: &mut Player, dt: f32) {
    u.goals.vary.dodge_cool = (u.goals.vary.dodge_cool - dt).max(0.0);
}

/// GOAL_DIVE's start for AI squad member `u` (play.rs `step_player`, from EVT_GRENADE_NEAR): the DODGE cooldown
/// is 7 s (`DIVE_COOLDOWN`), so its blast, which may hit it, draws no dodge. The controlled character's dive
/// (a test hook's) and a test map NPC's aren't a squad brain's.
pub fn dived(u: &mut Player) {
    if u.in_squad() && !u.controlled && u.brain.is_none() {
        u.goals.vary.dodge_cool = DIVE_COOLDOWN;
        if std::env::var("BF_COMBAT_LOG").is_ok() {
            println!("t={:.2} hit reaction {}: GOAL_DIVE's start sets the DODGE cooldown to {DIVE_COOLDOWN} s", u.sim_time, unit_name(u));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The squad modes' damage entries as the data has them (personality.xml: FOLLOW h_169b2725's 13 at
    /// 20.2, NOOP 2 : DODGE 1, and 35 at 15, DODGE alone; WINGMAN's 13 DODGE 1 : NOOP 4, 35 DODGE 1 : NOOP 2;
    /// GUARD's 35 at -15).
    fn entry(event: i64, priority: f32, goals: &[(i64, f32)]) -> EventEntry {
        EventEntry { event, priority, goals: goals.to_vec(), ..Default::default() }
    }

    /// A character of a squad type hitting a squadmate posts EVT_DAMAGED_BY_PC; its own grenade, or no
    /// attacker, posts nothing; an enemy's hit posts EVT_DAMAGED only with an enemy known and the enemy
    /// seen; a hostile of a squad type (a deathmatch bot) both.
    #[test]
    fn the_events_a_hit_posts() {
        let friend = Attacker { squad_type: true, known: false, ..Default::default() };
        let foe = Attacker { hostile: true, known: true, ..Default::default() };
        let none: Vec<i64> = vec![];
        assert_eq!(events(None, true), none);
        assert_eq!(events(Some(Attacker { itself: true, squad_type: true, ..Default::default() }), true), none);
        assert_eq!(events(Some(friend), false), vec![EVT_DAMAGED_BY_PC]);
        assert_eq!(events(Some(friend), true), vec![EVT_DAMAGED_BY_PC]);
        assert_eq!(events(Some(foe), true), vec![EVT_DAMAGED]);
        // (no enemy known yet: EVT_DAMAGED_NO_ENEMIES, no dodge)
        assert_eq!(events(Some(foe), false), none);
        // (a hostile it can't see: not queued)
        assert_eq!(events(Some(Attacker { known: false, ..foe }), true), none);
        assert_eq!(events(Some(Attacker { squad_type: true, ..foe }), true), vec![EVT_DAMAGED_BY_PC, EVT_DAMAGED]);
    }

    /// The priority rule: positive over the base goal, a negative one off, and in a fight EVT_ENEMY_SEEN's 18
    /// stands over EVT_DAMAGED_BY_PC's 15 but not over EVT_DAMAGED's 20.2.
    #[test]
    fn what_is_taken() {
        let by_pc = entry(EVT_DAMAGED_BY_PC, 15.0, &[(GOAL_DODGE, 1.0)]);
        let damaged = entry(EVT_DAMAGED, 20.2, &[(GOAL_NOOP, 2.0), (GOAL_DODGE, 1.0)]);
        let off = entry(EVT_DAMAGED_BY_PC, -15.0, &[(GOAL_DODGE, 1.0)]);
        assert!(taken(&by_pc, false) && !taken(&by_pc, true));
        assert!(taken(&damaged, false) && taken(&damaged, true));
        assert!(!taken(&off, false) && !taken(&off, true));
    }

    /// FOLLOW's EVT_DAMAGED draws the dodge one time in three (NOOP 2 : DODGE 1; the goals sort by id, the dodge,
    /// 59, first), WINGMAN's one in five, EVT_DAMAGED_BY_PC's lone goal always; the dodge struck out leaves NOOP.
    #[test]
    fn the_modes_odds() {
        let follow = entry(EVT_DAMAGED, 20.2, &[(GOAL_NOOP, 2.0), (GOAL_DODGE, 1.0)]);
        let wingman = entry(EVT_DAMAGED, 20.2, &[(GOAL_DODGE, 1.0), (GOAL_NOOP, 4.0)]);
        let alone = entry(EVT_DAMAGED_BY_PC, 15.0, &[(GOAL_DODGE, 1.0)]);
        let rolls: Vec<f32> = (0..1000).map(|i| (i as f32 + 0.5) / 1000.0).collect();
        let share = |e: &EventEntry| rolls.iter().filter(|&&r| draw(e, r, &[]) == Some(GOAL_DODGE)).count();
        assert_eq!(share(&follow), 333);
        assert_eq!(share(&wingman), 200);
        assert_eq!(share(&alone), 1000);
        assert_eq!(draw(&follow, 0.1, &[GOAL_DODGE]), Some(GOAL_NOOP));
        assert_eq!(draw(&alone, 0.1, &[GOAL_DODGE]), None);
    }

    /// The start: refused inside the DODGE cooldown, which the send sets (3 s) and the tick runs down; the dive
    /// sets it to 7 s; one already dodging, or not standing, starts none.
    #[test]
    fn the_start_and_the_cooldown() {
        let mut m = Player::new(0);
        let mt = start(&mut m, true).expect("the first dodge starts");
        assert!(mt == cover::MT_DODGE_LEFT || mt == cover::MT_DODGE_RIGHT);
        assert_eq!(m.goals.vary.dodge_cool, vary::DODGE_COOL);
        assert!(start(&mut m, true).is_err(), "the cooldown, 3 s left");
        tick(&mut m, 2.9);
        assert!(start(&mut m, true).is_err(), "the cooldown, 0.1 s left");
        tick(&mut m, 0.2);
        assert_eq!(m.goals.vary.dodge_cool, 0.0);
        // (one already asked for, or under way: none)
        m.dodge_request = Some(true);
        assert!(start(&mut m, true).is_err());
        m.dodge_request = None;
        assert!(start(&mut m, true).is_ok());
        dived(&mut m);
        assert_eq!(m.goals.vary.dodge_cool, DIVE_COOLDOWN);
        tick(&mut m, 6.9);
        assert!(start(&mut m, true).is_err());
        m.action = Action::Crouched;
        tick(&mut m, 0.2);
        assert!(start(&mut m, true).is_err(), "kneeling: the demo plays a dodge from a stand");
        // (a type with no dodge motions)
        m.action = Action::None;
        assert!(start(&mut m, false).is_err());
    }
}
