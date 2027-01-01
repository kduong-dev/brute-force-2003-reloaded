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
//!  - the attacker is the victim itself (its own grenade): nothing (0x3e844). No attacker (a fall, a liquid,
//!    the trainer's `hit`): nothing, and so for the demo's grenades, gas clouds, bolts and sonic rings thrown
//!    by an enemy, a level or no one, which carry no thrower (`character_behind`; the game's blast names its
//!    thrower, so an enemy's grenade would post EVT_DAMAGED: not done). A turret's bolt's shooter is the turret's
//!    weapon, no character (FUN_0022bac0, 0x22bb84-0x22bb96: `Hit::attacker`, #492) and a turret's instant ray's
//!    attacker is null (FUN_00230040, 0x23018d-0x230194: `Hit::attacker_null`, #543): neither dodges, and both are
//!    the no-enemy branch's below (#549). An object's blast
//!    names whoever broke it (its break's effects are his, FUN_00156300), so it posts what his own hit would
//!    (#492: a barrel the player shot, EVT_DAMAGED_BY_PC; one the member broke itself, nothing);
//!  - the attacker a character of a player-flag type (type+0x1a8 bit 0: the four, a deathmatch class, a
//!    marine; controlled or under AI): EVT_DAMAGED_BY_PC (35, 0x3e891-0x3e8df);
//!  - no enemy known (brain+0x3c4 bit 7 set: `knows_enemy`): the handler's branch at 0x3e8e4-0x3e95c posts
//!    EVT_DAMAGED_NO_ENEMIES (30, 0x3e909-0x3e93b, the attacker its contact) and leaves, unless the attacker is
//!    null (a turret's ray, 0x3e8ee-0x3e8f0) or of the member's own squad (FUN_0004b9c0 says yes: a squad mate's
//!    hit, 0x3e8fc-0x3e903), which post nothing. FOLLOW's, WINGMAN's and GUARD's entry (16) draws
//!    GOAL_INVESTIGATE_GUARD (13); MOVE_OUT's is off (-20). **A turret's bolt posts it, and the goal refuses** (#549,
//!    `object_hit`): the goal's start (0x33ea0) asks FUN_000329f0 for the point to turn toward, which takes the
//!    record's object, else the event's contact only when it is a character (its object type 3, 0x32a75-0x32a7c; a
//!    turret's is 0x1d), and with none the start returns 0 (0x33ed6-0x33eda). The entry's one goal is struck out,
//!    so nothing is drawn and the event is dropped: the friend a turret's bolt hits, a friendly turret's too
//!    (#494), shows no turn, walk or dodge. A hostile of a player-flag type (an SDM bot) with no enemy known posts
//!    it too, FOLLOW's priority 16 over EVT_DAMAGED_BY_PC's 15, and its contact is a character, so there the goal
//!    may start: the game's member may investigate where the demo's dodges (the bot's first hit; not done). The start
//!    also needs the point within 200 m, passes the 1 s memory tests and a turn to make (the 0x33ea0 row), and FUN_000329f0
//!    has two more gates that a contact-built event may fail even for a character (an open question: it reads
//!    `*(FUN_000125b0() + 0x24) != 0`, which FUN_00012320 zeroes in the event it builds, and `record+0x20 != 3`;
//!    whether the copy the goal record holds keeps them is unread);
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
//! draw, the dodge or why none); `BF_TEST_HURT=<character>,<amount>[:fall][:bio][:by=<character>],<s>...`
//! (play_chatter.rs) hits a member with a named attacker; `BF_TEST_EXPLOSION=enemy` (play_grenade.rs) sets the
//! test blast off as an enemy's grenade (no thrower: no attacker); `BF_TEST_NO_LANE=1` (play.rs) keeps the squad
//! in the leader's line of fire, so real shots keep hitting or passing a member (the dodge's cadence). A turret's
//! bolt or ray on a member (#549) is staged with the turrets' own hooks (viewer/docs/play/turrets.md: a hostile
//! turret in range of a member that has no enemy known, `BF_TEST_NO_HOSTILES=1`, `BF_TEST_TURRET_SIDE`, a
//! `BF_TEST_WARP`); the log line for it is BF_COMBAT_LOG's.

use bf_viewer::bf::character::Game;
use bf_viewer::bf::personality::{EventEntry, EVT_DAMAGED, EVT_DAMAGED_BY_PC, EVT_DAMAGED_NO_ENEMIES, GOAL_DODGE, GOAL_NOOP};
use bf_viewer::bf::turret::OBJECT_TURRET;

use super::*;

/// EVT_ENEMY_SEEN's priority (18, decay 0 in every squad mode's personality): the event of the attack goal
/// a fighting member runs, which an event has to rank above to be taken (play_enemies.rs, play_restart.rs
/// `ATTACK_PRIORITY`).
const FIGHT_PRIORITY: f32 = 18.0;

/// The DODGE cooldown GOAL_DIVE's start sets (s): 7.0 on the STUN (brain+0xe4), KNOCKDOWN (+0xd4), DODGE
/// (+0x104) and DIVE (+0xf4) cooldowns (0x40dfb-0x40e62: each object's +4 and +0xc = 7.0, flags bit 0 set).
pub const DIVE_COOLDOWN: f32 = 7.0;

/// Whether `u`'s brain knows an enemy: brain+0x3c4 bit 7 clear, which the contact walk (FUN_000447b0) clears for a
/// kind-1 entry (a character seen and identified: the demo's stand-in is any contact, `Sensor::known`) and for a kind-5
/// one, a turret, with its ray bit (#540: `TurretSense::enemy_known`). The squad member's twin of
/// `brain::knows_enemy`, which wants a brain: the handler's branches (0x3e8e4 for none known, 0x3e95f for one) read the
/// same bit, so a member that holds a hostile turret with a clear ray knows an enemy (#549), and a turret's bolt
/// on it is EVT_DAMAGE_LIGHT / _HEAVY, not EVT_DAMAGED_NO_ENEMIES.
pub fn knows_enemy(u: &Player) -> bool {
    u.sensor.known() > 0 || u.sensor.turrets.enemy_known()
}

/// Why GOAL_INVESTIGATE_GUARD's start (0x33ea0) finds no point to turn toward for an event whose contact is an object
/// of type `object_type` (the contact object's type's +4: 3 a character, 0x1d `OBJECT_TURRET` a turret), if it doesn't:
/// FUN_000329f0 gives the goal record's object, which a contact-only event (FUN_00012320) has none of, else the
/// contact's own world point, and only for a character (`cmp [type+4], 3` at 0x32a78, `jne` to the exit with none);
/// without a point the start returns at once (`je 0x342d8`, 0x33ed6-0x33eda: the goal refused). The same refusal is
/// play_alarm.rs's `Subject::Position` one, for an event with no contact at all.
pub fn investigate_refusal(object_type: i64) -> Option<String> {
    (object_type != 3).then(|| format!("FUN_000329f0 finds no point: the contact is an object of type {object_type:#x}, not a character (3), 0x32a78"))
}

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

/// Whether event entry `entry` is taken over the running goal, whose own event ranks `floor` (`floor`): it ranks
/// above it. A negative or zero priority is off (GUARD's EVT_DAMAGED_BY_PC at -15, the base goal's own); in a
/// fight the attack goal's EVT_ENEMY_SEEN, 18, stands over what ranks under it, and EVT_TURRET's GOAL_ATTACK_GUARD
/// its 18.5 (#540).
pub fn taken(entry: &EventEntry, floor: f32) -> bool {
    entry.priority > floor
}

/// The priority of the running goal's own event for `u`, which a hit's event has to rank above (`taken`): 0 for
/// the base goal, the attack goal's EVT_ENEMY_SEEN (FIGHT_PRIORITY) while it fights (`fighting`), EVT_TURRET's
/// (18.5) while its GOAL_ATTACK_GUARD runs on a turret (#540, play_turret_contacts.rs).
pub(super) fn floor(u: &Player) -> f32 {
    let fight = if fighting(u) { FIGHT_PRIORITY } else { 0.0 };
    turret_contacts::goal_priority(u).map_or(fight, |p| p.max(fight))
}

/// The goal `entry` draws for the roll `u` (FUN_00054c40) with the goals in `out` struck out, the dodge or
/// not: GOAL_DODGE, GOAL_NOOP, or None when the entry has no goal left (every one refused).
pub fn draw(entry: &EventEntry, u: f32, out: &[i64]) -> Option<i64> {
    entry.draw(u, out)
}

/// An event's name for the log (the EVT_ name table 0x3bdb9c).
fn event_name(ev: i64) -> &'static str {
    if ev == EVT_DAMAGED_BY_PC { "EVT_DAMAGED_BY_PC" } else { "EVT_DAMAGED" }
}

/// Whether the member fights: it sees a hostile now, so its attack goal runs under EVT_ENEMY_SEEN's 18. The
/// demo's guess (the attack goal's own event is kept at 18 "if sight is kept": the data's note on it,
/// play_enemies.rs `FIGHT_PRIORITY`).
fn fighting(u: &Player) -> bool {
    u.sensor.seen_now()
}

/// The character behind a hit, if one: a hit's `Who::Squad(OTHER)` is a grenade, gas cloud or bolt thrown by no squad
/// member (play_grenade.rs: an AI thrower's, a Sentry's, a level's, which keep no character), so no attacker
/// at all, not the squad's fourth member.
pub fn character_behind(by: Option<Who>) -> Option<Who> {
    match by {
        Some(Who::Squad(c)) if c >= OTHER => None,
        by => by,
    }
}

/// A hit that left AI squad member `u` alive: the events it posts and what its mode's personality makes of
/// them, `cause` saying who dealt it. A dodge goes to `Player::dodge_request`, which `squad_ai` plays
/// (`Action::Dodge`); the DODGE cooldown starts with it. The controlled character, a test map NPC, an
/// enemy and one with a brain take no part (the first has no brain on, the enemies' hits are
/// play_enemies.rs `damaged`); nor does a member the demo's AI isn't stepping (`Player::held_in_place`: a
/// cutscene's hold, a test hook's, a hummer's seat, #561, or lying limp thrown out of one, #668), whose dodge
/// nothing would play; a hit with no attacker (a fall, a
/// liquid, a grenade thrown by no one: `character_behind`; a turret's bolt or ray, `Hit::attacker`) posts
/// none of these events.
pub fn hit(u: &mut Player, game: &Game, cause: &chatter::Cause) {
    if u.dead || u.controlled || !u.in_squad() || u.brain.is_some() {
        return;
    }
    let log = std::env::var("BF_COMBAT_LOG").is_ok();
    if u.held_in_place {
        if log {
            // (#561: held in a hummer's seat, play_vehicle_riders.rs, lying limp thrown out of one, #668, play_vehicle_seated.rs, or by a
            // script or a test hook: the log says which)
            let by = if super::vehicle_riders::aboard(u) { "in a vehicle's seat" }
                else if super::vehicle_seated::lying(u) { "lying limp, thrown out of a hummer" }
                else { "a script's or a test hook's" };
            println!("t={:.2} hit reaction {}: held in place ({by}): no goal runs, nothing", u.sim_time, unit_name(u));
        }
        return;
    }
    let Some(by) = character_behind(cause.by) else {
        if cause.object_attacker {
            object_hit(u, game, log);
        } else if log {
            println!("t={:.2} hit reaction {}: no attacker ({}): nothing", u.sim_time, unit_name(u),
                     if cause.null_attacker { "a null record, a turret's ray or a damage trigger's: the handler leaves a brain that knows no enemy alone, 0x3e8ee-0x3e8f0" }
                     else { "a fall, a liquid, a grenade thrown by no one" });
        }
        return;
    };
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
    if log && !attacker.itself && !knows_enemy(u) {
        println!("t={:.2} hit reaction {}: no enemy known: {}", u.sim_time, unit_name(u),
                 if squad_mate(by, attacker, cause) { "EVT_DAMAGED_NO_ENEMIES not posted: the attacker is of its own squad (FUN_0004b9c0, 0x3e8fc-0x3e903)" }
                 else { "EVT_DAMAGED_NO_ENEMIES (30) posted, its contact a character: GOAL_INVESTIGATE_GUARD may start (not modelled here)" });
    }
    let events = events(Some(attacker), knows_enemy(u));
    if events.is_empty() {
        if log {
            println!("t={:.2} hit reaction {}: no event from {attacker:?} ({} enemies known{}): nothing", u.sim_time, unit_name(u), u.sensor.known(),
                     if u.sensor.turrets.enemy_known() { ", and a turret with its ray clear" } else { "" });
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
    let floor = floor(u);
    for (ev, entry) in entries {
        let name = event_name(ev);
        if !taken(entry, floor) {
            if log {
                println!("t={:.2} hit reaction {}: {name} (h_{personality:08x}'s priority {}) not taken: {}", u.sim_time, unit_name(u), entry.priority,
                         if entry.priority <= 0.0 { "off".to_string() }
                         else if turret_contacts::goal_priority(u).is_some_and(|p| p >= floor) { format!("EVT_TURRET's GOAL_ATTACK_GUARD, {floor}, is over it") }
                         else { "the attack goal's EVT_ENEMY_SEEN, 18, is over it".to_string() });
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

/// Whether FUN_0004b9c0 says yes for a hit by character `by` on a member: both characters have a squad record and the
/// attacker is in the victim's squad (the handler leaves a brain that knows no enemy alone then, 0x3e8fc-0x3e903). Every
/// `Who::Squad` is; a test map or level character is when it is of the member's side and of a squad type (a marine: the
/// ones that follow the leader keep a squad record, play_brain.rs `in_squad_record`), the demo's reading of the squad
/// by side (`Cause::friendly`, `damage::Hit::friendly`); a friendly NPC without a squad record would say no. **The
/// `Who::Npc` rule is a guess**: FUN_0004b9c0 asks for the attacker's squad record (+0x59c), which the demo doesn't
/// keep for an NPC, so a squad-type NPC on the member's side stands in for one that has it.
fn squad_mate(by: Who, attacker: Attacker, cause: &chatter::Cause) -> bool {
    match by {
        Who::Squad(_) => true,
        Who::Npc(..) => cause.friendly && attacker.squad_type,
    }
}

/// A turret's bolt on AI member `u` (#549): the record's attacker is the turret object (`Cause::object_attacker`), which
/// is no character (the handler's vtable +0xec test is 0, 0x3e857-0x3e863: no EVT_DAMAGED_BY_PC, no EVT_DAMAGED), isn't
/// the victim (0x3e844) and isn't null (0x3e8ee-0x3e8f0). With an enemy known (`knows_enemy`: a hostile turret with its
/// ray clear counts) the handler posts EVT_DAMAGE_HEAVY / _LIGHT only, which no squad mode answers with a dodge
/// (0x3e95f). With none known FUN_0004b9c0 says no for an object, so EVT_DAMAGED_NO_ENEMIES (30) is posted with the
/// turret as its contact (0x3e909-0x3e93b). The member's mode personality answers it (FOLLOW's, WINGMAN's and GUARD's
/// entry, 16, draws GOAL_INVESTIGATE_GUARD, MOVE_OUT's is off at -20): taken over the base goal, not over a fight's
/// EVT_ENEMY_SEEN (18) or an ATTACK_GUARD on a turret (18.5, `floor`), and the goal it draws refuses to start for a
/// contact that is no character (`investigate_refusal`), so the entry has nothing left and the event is dropped: the
/// post and the draw are logged (BF_COMBAT_LOG), nothing moves. The entry has one goal, so its draw takes no random
/// roll of the member's (`draw`'s roll can't change a single goal), which leaves the member's random stream where a
/// scene without this hit has it.
fn object_hit(u: &Player, game: &Game, log: bool) {
    let name = unit_name(u);
    let now = u.sim_time;
    if knows_enemy(u) {
        if log {
            println!("t={now:.2} hit reaction {name}: a turret's bolt, an enemy known ({} contacts{}): EVT_DAMAGE_HEAVY / _LIGHT only, no squad mode dodges on them",
                     u.sensor.known(), if u.sensor.turrets.enemy_known() { ", a turret with its ray clear" } else { "" });
        }
        return;
    }
    let personality = orders::personality_of(u, game);
    let Some(entry) = game.personality_entry(personality, EVT_DAMAGED_NO_ENEMIES) else {
        if log {
            println!("t={now:.2} hit reaction {name}: a turret's bolt, no enemy known: EVT_DAMAGED_NO_ENEMIES (30) posted, no entry in h_{personality:08x} ({}): nothing",
                     u.command.mode.name());
        }
        return;
    };
    let floor = floor(u);
    if !taken(entry, floor) {
        if log {
            println!("t={now:.2} hit reaction {name}: a turret's bolt, no enemy known: EVT_DAMAGED_NO_ENEMIES (30) posted, h_{personality:08x}'s priority {} not taken: {}",
                     entry.priority, if entry.priority <= 0.0 { "off".to_string() } else { format!("the running goal's event, {floor}, is over it") });
        }
        return;
    }
    let (mut out, mut why) = (vec![], vec![]);
    while let Some(goal) = draw(entry, 0.5, &out) {
        match goal {
            alarm::GOAL_INVESTIGATE_GUARD => why.push(match investigate_refusal(OBJECT_TURRET) {
                Some(r) => format!("GOAL_INVESTIGATE_GUARD (13) refused: {r}"),
                None => "GOAL_INVESTIGATE_GUARD (13) may start: not modelled".to_string(),
            }),
            // (GOAL_INVESTIGATE's start, 0x32890, asks the same FUN_000329f0 and, with no point, tries GUARD's start and
            // is refused too: 0x328b0 -> 0x32904. No squad mode's entry for event 30 draws it, so this is for completeness)
            alarm::GOAL_INVESTIGATE => why.push(match investigate_refusal(OBJECT_TURRET) {
                Some(r) => format!("GOAL_INVESTIGATE (11) refused: {r}"),
                None => "GOAL_INVESTIGATE (11) may start: not modelled".to_string(),
            }),
            g => why.push(format!("goal {g} not modelled")),
        }
        out.push(goal);
    }
    if log {
        println!("t={now:.2} hit reaction {name}: a turret's bolt, no enemy known: EVT_DAMAGED_NO_ENEMIES (30) posted with the turret as its contact (h_{personality:08x}, {}, priority {}): {}; \
                  nothing drawn, the event dropped", u.command.mode.name(), entry.priority, why.join("; "));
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

/// GOAL_DODGE's start for `u` (0x40420: `vary::dodge_start_facing`, the type's dodges, the cooldown, the coin and the
/// feelers, which probe the sides of the member's body: the clip is the body's left or right), refused too when
/// the member isn't standing or already has a dodge or a dive going (class 0x30: nothing interrupts it; the
/// demo plays a dodge from a stand only) or is in a special use. The dodge's motion; the send sets the
/// cooldowns (`vary::dodge_sent`).
fn start(u: &mut Player, dodges: bool) -> Result<i64, String> {
    if u.dodge_request.is_some() || !standing(u) {
        return Err(format!("busy: action {:?}, a dodge asked {}, a special use {}", u.action, u.dodge_request.is_some(), u.special.is_some()));
    }
    // (the member's own cam_yaw is the leader's one frame and its walking view the next: the body's is the clip's frame)
    let (mt, _) = vary::dodge_start_facing(u, u.yaw, dodges, false, false)?;
    vary::dodge_sent(u);
    // (FUN_0003f0e0(0): stood up)
    u.goals.vary.crouch = false;
    Ok(mt)
}

/// Whether `u` can start a dodge's clip now: the demo plays one from a stand only (`step_player`), with no action
/// going (a kneel, another clip, a dive: a running dodge's goal class is 0x30 and nothing interrupts it; the dodge
/// key only stands a kneeling member up) and no special use. The hit's `start` and the near miss's `shot_at` both
/// ask it, so a dodge that can't play doesn't start the cooldown.
fn standing(u: &Player) -> bool {
    matches!(u.action, Action::None) && u.special.is_none()
}

/// Whether `m`'s command mode plays an asked dodge: Cover Me's and Fire At Will's follow does (play.rs `squad_ai`);
/// Stand Ground's and Move To's goals (`orders::guard`, `move_out`) clear the request every frame, as their
/// personalities have no dodge for a shot (GUARD's EVT_SHOT_AT is a NOOP, MOVE_OUT has no entry), so an ask there
/// would only burn the cooldown. A following brain unit's mode is the default, Cover Me's.
fn mode_dodges(m: &Player) -> bool {
    !matches!(m.command.mode, brain::Mode::Guard | brain::Mode::MoveOut)
}

/// Whether `m`'s asked dodge (`Player::dodge_request`) is one Reloaded plays and whose DODGE cooldown it is held to: an AI
/// squad member's and a brain unit following the leader's, both of which `squad_ai` plays (their cooldown ticks in
/// `vary::ai_step`: from `update_player` for the four since #569, from the brain's `think` before its follower branch). Any
/// other unit keeps main's behaviour: an enemy's brain (its request is one nothing plays; its own dodges are ATTACK_VARY's
/// and the brain's) and a test map NPC (a following one's request is played by `squad_ai` too, through `orders::think`,
/// with no cooldown test: its cooldown ticks, `ai_step` running for every NPC since #569, but no near miss starts it).
pub fn plays_dodge(m: &Player) -> bool {
    match &m.brain {
        Some(b) => b.follows(),
        None => m.in_squad(),
    }
}

/// A shot passing close to `m` without hitting it (play.rs: within `SHOT_AT_RADIUS`), EVT_SHOT_AT's near miss: the
/// demo's own draw, one in `odds` asks a dodge to a coin's side (the table's GOAL_DODGE x1 against NOOP x7, in every
/// mode: not the personalities' own, which differ), as before #471, but under the game's one DODGE cooldown
/// (brain+0x104, the same object the hit's reaction and ATTACK_VARY's dodges run): none while it runs, and the
/// ask starts it (`vary::dodge_sent`), so a burst of fire past a member gives a cartwheel each 3 s at most,
/// not one round in `odds` of every round (Friendly Fire.mp4's cartwheels are 3.0-4.7 s apart; #471's review).
/// That is for the units `plays_dodge` names (the AI squad members and the following brain units): none either when
/// the member is held in place (no AI runs on it to play it), isn't standing (`standing`, as the hit's start: a
/// kneeling member gets no cartwheel, so the ask must not burn the cooldown, which a near miss no longer stands it
/// up through the dodge key for) or is on Stand Ground or Move To (`mode_dodges`: those modes play none). Any other
/// unit, an enemy's brain (held by a script or not) or a test map NPC (a following one's request is played, with no
/// cooldown test), keeps main's draw, with no cooldown and no held test, so its random stream is as before #471. None
/// too when one is already asked. Some(left) when it asks.
pub fn shot_at(m: &mut Player, odds: usize) -> Option<bool> {
    let ticked = plays_dodge(m);
    if m.dodge_request.is_some() || (ticked && (m.held_in_place || m.goals.vary.dodge_cool > 0.0 || !standing(m) || !mode_dodges(m))) {
        return None;
    }
    if m.random(odds) != 0 {
        return None;
    }
    let left = m.random(2) == 0;
    m.dodge_request = Some(left);
    if ticked {
        vary::dodge_sent(m);
    }
    Some(left)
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

    /// One frame (`dt` s) of the AI update's timers on `u` with no type (`vary::Vary::ai_step`, which the four run from
    /// `update_player` since #569): the DODGE cooldown (brain+0x104, ticked at 0x1b0d7) counted down; no type, no pause.
    fn tick(u: &mut Player, dt: f32) {
        u.goals.vary.ai_step(None, dt);
    }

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

    /// A turret's bolt names the turret object (no character, not null) and its ray a null attacker, in the hit and the
    /// cause (#549); a character's own hit names neither. GOAL_INVESTIGATE_GUARD's start finds no point in a turret's
    /// contact, only in a character's.
    #[test]
    fn a_turrets_bolt_and_ray_are_told_apart() {
        let hit = damage::Hit::new(10.0, "roll", 0);
        let bolt = chatter::Cause::hit(&hit.from_turret(true));
        assert!(bolt.object_attacker && !bolt.null_attacker && bolt.by.is_none());
        let ray = chatter::Cause::hit(&hit.from_turret(true).from_ray(true));
        assert!(ray.null_attacker && !ray.object_attacker && ray.by.is_none());
        let own = chatter::Cause::hit(&hit);
        assert!(!own.null_attacker && !own.object_attacker);
        assert!(investigate_refusal(OBJECT_TURRET).is_some());
        assert!(investigate_refusal(3).is_none());
    }

    /// The priority rule: positive over the base goal, a negative one off, and in a fight EVT_ENEMY_SEEN's 18
    /// stands over EVT_DAMAGED_BY_PC's 15 but not over EVT_DAMAGED's 20.2; so does EVT_TURRET's ATTACK_GUARD, 18.5.
    #[test]
    fn what_is_taken() {
        let by_pc = entry(EVT_DAMAGED_BY_PC, 15.0, &[(GOAL_DODGE, 1.0)]);
        let damaged = entry(EVT_DAMAGED, 20.2, &[(GOAL_NOOP, 2.0), (GOAL_DODGE, 1.0)]);
        let off = entry(EVT_DAMAGED_BY_PC, -15.0, &[(GOAL_DODGE, 1.0)]);
        assert!(taken(&by_pc, 0.0) && !taken(&by_pc, FIGHT_PRIORITY));
        assert!(taken(&damaged, 0.0) && taken(&damaged, FIGHT_PRIORITY));
        assert!(!taken(&off, 0.0) && !taken(&off, FIGHT_PRIORITY));
        assert!(!taken(&by_pc, 18.5) && taken(&damaged, 18.5));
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

    /// A grenade, gas cloud or bolt thrown by no squad member (`Who::Squad(OTHER)`: an AI thrower's, a Sentry's,
    /// a level's) has no character behind it; the squad's, and a test map NPC's, are who dealt the hit.
    #[test]
    fn the_character_behind_a_hit() {
        assert_eq!(character_behind(None), None);
        assert_eq!(character_behind(Some(Who::Squad(OTHER))), None);
        for c in 0..SQUAD {
            assert_eq!(character_behind(Some(Who::Squad(c))), Some(Who::Squad(c)));
        }
        assert_eq!(character_behind(Some(Who::Npc(3, 7))), Some(Who::Npc(3, 7)));
    }

    /// The near miss's draw is under the one DODGE cooldown: sixty seconds of a shot passing every 0.05 s asks a
    /// dodge (the clip taken at once) each 3 s at most, where the old draw, one in eight of every shot, asked one
    /// about each 0.4 s; a member held in place, not standing, on Stand Ground or Move To, or with one asked already,
    /// asks none (and burns no cooldown); an enemy's brain draws as main did, held by a script or not, with no
    /// cooldown, a following brain unit as a member does.
    #[test]
    fn the_near_miss_keeps_the_cooldown() {
        let mut m = Player::new(0);
        let (mut now, mut asked) = (0.0_f32, vec![]);
        while now < 60.0 {
            tick(&mut m, 0.05);
            if shot_at(&mut m, 8).is_some() {
                asked.push(now);
                m.dodge_request = None;
            }
            now += 0.05;
        }
        assert!(asked.len() >= 10, "asked {} times in 60 s", asked.len());
        assert!(asked.windows(2).all(|w| w[1] - w[0] >= vary::DODGE_COOL - 0.06), "gaps under 3 s: {asked:?}");
        // (held in place: none; one asked already: none)
        let mut h = Player::new(1);
        h.held_in_place = true;
        assert!((0..400).all(|_| shot_at(&mut h, 1).is_none()));
        let mut a = Player::new(2);
        a.dodge_request = Some(true);
        assert!((0..400).all(|_| shot_at(&mut a, 1).is_none()));
        // (one in `odds` with the cooldown off: odds 1 always asks, and starts it)
        let mut f = Player::new(3);
        assert!(shot_at(&mut f, 1).is_some());
        assert_eq!(f.goals.vary.dodge_cool, vary::DODGE_COOL);
        // (a test map NPC: the old draw, and no cooldown to hold its own dodges off)
        let mut n = Player::new(0);
        n.npc = Some(testtools::Npc { id: 0, fight: true, face: 0.0, follow: false });
        assert!(!plays_dodge(&n));
        assert!(shot_at(&mut n, 1).is_some());
        assert_eq!(n.goals.vary.dodge_cool, 0.0);
        // (Stand Ground and Move To play no dodge: none asked, no cooldown burned; Fire At Will's and Cover Me's do)
        let mut g = Player::new(7);
        for mode in [brain::Mode::Guard, brain::Mode::MoveOut] {
            g.command.mode = mode;
            assert!((0..400).all(|_| shot_at(&mut g, 1).is_none()));
            assert_eq!(g.goals.vary.dodge_cool, 0.0);
        }
        g.command.mode = brain::Mode::Wingman;
        assert!(shot_at(&mut g, 1).is_some());
        // (kneeling, or in a clip: none asked, and no cooldown burned on a dodge that can't play; standing again, it asks)
        let mut k = Player::new(4);
        k.action = Action::Crouched;
        assert!((0..400).all(|_| shot_at(&mut k, 1).is_none()));
        assert_eq!(k.goals.vary.dodge_cool, 0.0);
        k.action = Action::Dodge { left: true };
        assert!(shot_at(&mut k, 1).is_none());
        k.action = Action::None;
        assert!(shot_at(&mut k, 1).is_some());
        assert_eq!(k.goals.vary.dodge_cool, vary::DODGE_COOL);
        // (an enemy's brain: main's draw, held or not, no cooldown; one following the leader: a member's)
        let mut e = Player::new(5);
        e.brain = Some(brain::Brain::bare(false));
        e.held_in_place = true;
        e.action = Action::Crouched;
        assert!(!plays_dodge(&e));
        assert!(shot_at(&mut e, 1).is_some(), "an enemy held by a script still draws, as on main");
        assert_eq!(e.goals.vary.dodge_cool, 0.0);
        let mut b = Player::new(6);
        b.brain = Some(brain::Brain::bare(true));
        assert!(plays_dodge(&b));
        b.held_in_place = true;
        assert!((0..400).all(|_| shot_at(&mut b, 1).is_none()));
        b.held_in_place = false;
        assert!(shot_at(&mut b, 1).is_some());
        assert_eq!(b.goals.vary.dodge_cool, vary::DODGE_COOL);
    }

    /// The dodge's side is the body's: with the camera looking the other way (`cam_yaw` half a turn off, as for a
    /// member whose leader faces it), the place `dodge_start_facing` gives lies along the body's right or left and
    /// the motion names that same side (#471's review: the clip was picked in the leader's frame and flipped).
    #[test]
    fn the_side_is_the_bodys() {
        for yaw in [0.0_f32, 1.0, 2.5, -2.0] {
            let mut m = Player::new(0);
            m.cam_yaw = yaw + std::f32::consts::PI;
            let (mt, at) = vary::dodge_start_facing(&mut m, yaw, true, false, false).expect("a dodge starts");
            let across = (at - missile::root_point(&m)).normalize();
            let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
            let want = if mt == cover::MT_DODGE_RIGHT { right } else { -right };
            assert!(across.distance(want) < 1e-4, "yaw {yaw}: {across} against {want} for {}", enemies::mt_name(mt));
        }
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
