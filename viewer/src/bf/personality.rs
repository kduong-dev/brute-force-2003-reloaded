//! AI personalities (#129): `common/ai/personality.xmb`, what a character's brain does on each
//! event. A character's personality is its placement's `<ai personality-freewill>` (char+0x1bc,
//! FUN_00110cd0), else its type's (`TypeAi::personalities`). Each personality names a parent
//! (h_f38c9694) whose table it inherits, and its own `<table>` of event entries:
//!
//!   <personality name="default" h_f38c9694="h_ff1e6600">
//!     <table>
//!       <h_143df498 event="15" h_e146dc86="21" h_f167afaa="86.86">     EVT_DAMAGE_HEAVY, priority 21
//!         <h_04701700 goal="65" h_0054cf83="1"/>                        GOAL_KNOCKDOWN, weight 1
//!         <h_04701700 goal="63" h_0054cf83="1"/>                        GOAL_STUN, weight 1
//!         <h_04701700 goal="86" h_0054cf83="3"/>                        GOAL_NOOP, weight 3
//!
//! The entry's comment in the data says how a goal is drawn: "Randomize what happens when
//! damaged. The goal-pris are SUMmed and then a rand number is made from 0 to SUM. Goal chosen
//! base on this" (`EventEntry::draw`). The event and goal numbers are default.xbe's EVT_ and
//! GOAL_ name tables (0x3bdb9c, 0x3bcbb4: code map "AI"). The brain's goal machine that runs
//! them is FUN_000377b0.
//!
//! Names: `name`, `event` and `goal` are the attribute names; h_f38c9694 is read as the parent
//! (every personality names one that exists, or none at the root), h_e146dc86 the priority (the
//! squad's EVT_SHOT_AT 20.15, docs/squad/ai-table.md), h_0054cf83 a goal's weight (the comment
//! above); h_f167afaa the priority's decay a second (exactly 86.86 and 0 leave it as it is: the AI step
//! FUN_0001b4b0; 86.86 marks a one-shot, which its second pass removes at the step's end unless it is
//! the queue's front: #388, #389), `<h_e5d8ff78><spawn-events event>` the events an entry posts in turn
//! (FUN_0003a200), and `<h_f48f8744><h_edf09800 quick-goal float_value goal>` its quick goals:
//! settings the entry makes on the brain as it's taken (FUN_0003a4a0, by the quick goal's hash:
//! `QuickGoal`). The brain builds its runtime entries with FUN_0004ece0 (todo/129-shrikes
//! answers.md, Q1).
//!
//! A squad member's personality follows its command mode (#318, the brain's PCMD_ mode at
//! brain+0x58: the type's `<ai>` names one per mode, `TypeAi::personalities`): the four's follow
//! h_169b2725, guard h_155e52d6, moveout h_0f69b8b2, and the wingman h_ea20a17d their empty
//! wingman ones inherit.

use std::collections::HashMap;

use super::bxml::Element;
use super::character::Game;
use super::hash::h;

/// EVT_DAMAGE_LIGHT (14) and EVT_DAMAGE_HEAVY (15): the events a damaged character's brain gets
/// (the EVT_ name table 0x3bdb9c), each personality's damage entries.
pub const EVT_DAMAGE_LIGHT: i64 = 14;
pub const EVT_DAMAGE_HEAVY: i64 = 15;
/// GOAL_STUN (63), GOAL_KNOCKDOWN (65) and GOAL_NOOP (86): the goals the damage entries draw
/// (the GOAL_ name table 0x3bcbb4).
pub const GOAL_STUN: i64 = 63;
pub const GOAL_KNOCKDOWN: i64 = 65;
pub const GOAL_NOOP: i64 = 86;
/// GOAL_DODGE (59, the GOAL_ name table 0x3bcbb4): the goal the squad modes' EVT_DAMAGED, EVT_DAMAGED_BY_PC
/// and EVT_SHOT_AT entries draw, started by 0x40420 (MT_DODGE_LEFT / _RIGHT, a 3 s cooldown).
pub const GOAL_DODGE: i64 = 59;
/// EVT_HEALTH_LOW (5, the EVT_ name table 0x3bdb9c): what a squad brain's low-health poll posts (FUN_0001ab90,
/// #329: every 0.5 s while its hit points are under its type's `<ai h_1a6e5c6e>` per cent of its maximum). The
/// squad modes' entries (`common/ai/personality.xml`): FOLLOW h_169b2725 and GUARD h_155e52d6 draw GOAL_HEAL_SAFE
/// (priority 23 and 21, GUARD's with QG_ALLOW_COMBAT and QG_ALLOW_COVER), WINGMAN h_ea20a17d GOAL_HEAL (23),
/// MOVE_OUT h_0f69b8b2 GOAL_NOOP with QG_HEAL (23), the SDM / DM squads' h_f1f9fd24 GOAL_HEAL 4 :
/// GOAL_ATTACK_SM_GUTTERBALL 1 (23).
pub const EVT_HEALTH_LOW: i64 = 5;
/// GOAL_HEAL (20) and GOAL_HEAL_SAFE (39) (the GOAL_ name table 0x3bcbb4): one goal under two ids (the goal
/// table FUN_00012b40 gives 39 three slots that jump to 20's: start 0x348d0, end 0x2d5e40, update 0x34a80), but
/// of two classes (FUN_000560c0's table 0x4a5908): 20 is class 0x20, "uninterruptible", 39 class 0, which decides
/// whether the start may push GOAL_TOGGLE_COMBAT_SKILL over it (play_heal.rs, todo/329 leads Q1).
pub const GOAL_HEAL: i64 = 20;
/// GOAL_HEAL_SAFE (39): GOAL_HEAL's slots under another id, of class 0 (above); FOLLOW's and GUARD's EVT_HEALTH_LOW
/// goal, so the start's toggle push goes through over it (todo/329 take13).
pub const GOAL_HEAL_SAFE: i64 = 39;
/// EVT_DAMAGED_BY_PC (35, the EVT_ name table 0x3bdb9c): what a hit by a character of a player-flag type
/// (type+0x1a8 bit 0: the four, a deathmatch class, a marine) posts to the one it hits (the brain's damage
/// handler, 0x3e891-0x3e8df). FOLLOW's entry (priority 15) is a lone GOAL_DODGE, WINGMAN's DODGE 1 : NOOP 2,
/// GUARD's is off (-15), MOVE_OUT has none (todo/471-squad-knockdown/leads.md 2.2).
pub const EVT_DAMAGED_BY_PC: i64 = 35;

/// The parent attribute (h_f38c9694: every personality has one but the root's), an event entry
/// (h_143df498), its priority (h_e146dc86) and the priority's decay a second (h_f167afaa:
/// FUN_0001b4b0, exactly 86.86 and 0 leave it as it is, 86.86 marking a one-shot that goes at the
/// step's end unless it is the queue's front), a goal of it (h_04701700) and the goal's weight
/// (h_0054cf83).
const H_PARENT: u32 = 0xF38C_9694;
const H_EVENT: u32 = 0x143D_F498;
const H_PRIORITY: u32 = 0xE146_DC86;
const H_F167AFAA: u32 = 0xF167_AFAA;
const H_GOAL: u32 = 0x0470_1700;
const H_WEIGHT: u32 = 0x0054_CF83;
/// An entry's list of events it posts (`<h_e5d8ff78><spawn-events event>`).
const H_SPAWNS: u32 = 0xE5D8_FF78;
/// EVT_DAMAGED_NO_ENEMIES (30): what a hit posts instead of the damage events when the brain knows
/// no enemy (answers.md Q1); `default` and h_0bb586cf have it post EVT_USER2 (70, "Involuntary
/// response": KNOCKDOWN 1 : STUN 1 at priority 100).
pub const EVT_DAMAGED_NO_ENEMIES: i64 = 30;
pub const EVT_USER2: i64 = 70;
/// The events that grant a squad member combat (the EVT_ name table 0x3bdb98): EVT_DAMAGED (13),
/// EVT_SHOT_AT (24) and EVT_SQUAD_MATE_FIRING (44, posted by FUN_00045530 to every other squad
/// member within its type's h_e3d8aeef of a squad-type character firing). The follow, guard and
/// moveout personalities map each to GOAL_NOOP (or a dodge) with the quick goal QG_ALLOW_COMBAT
/// ("allow combat - only if mate is within radius", the data's note on 44).
pub const EVT_DAMAGED: i64 = 13;
pub const EVT_SHOT_AT: i64 = 24;
pub const EVT_SQUAD_MATE_FIRING: i64 = 44;
/// EVT_SQUAD_IMA_TARGET (43): a hostile brain's EVT_ENEMY_SEEN handling (its message handler's
/// case 0x3e45a-0x3e49b) posts it to the character it has as its target when that's of a squad
/// type; the follow, guard and moveout personalities grant combat on it too.
pub const EVT_SQUAD_IMA_TARGET: i64 = 43;
/// EVT_IDLE_VARY_DATA (63): GOAL_IDLE_VARY's draw of its next behaviour (FUN_00027ed0, #620), each with its
/// length in a QG_IDLE_TIME quick goal. The behaviours are the GOAL_ name table's 97 to 105 (0x3bcbb0, 12-byte
/// records; the goal id stays 2 while they run): IDLE_VARY_DATA_PAUSE (97), _PAUSE_CAUTIOUS (98), _PAUSE_CROUCH
/// (99), _WALK_RANDOM (100), _RETURN_HOME (101), _PAUSE_READY (102), _PAUSE_CROUCH_READY (103), _PAUSE_LOOK
/// (104) and _WALK_LOOK (105). The data lists 97 to 101 (`default`, h_0bb586cf, the guards and the squad's
/// personalities: 97 to 99; `default` and the hounds' 100 and 101) and the hounds' 104 and 105; no personality
/// lists 102 or 103. (Goal 106 after them is GOAL_PATH_TOWARD_HOME, the leash's, not a behaviour.)
pub const EVT_IDLE_VARY_DATA: i64 = 63;
pub const GOAL_PAUSE: i64 = 97;
pub const GOAL_PAUSE_CAUTIOUS: i64 = 98;
pub const GOAL_PAUSE_CROUCH: i64 = 99;
pub const GOAL_WALK_RANDOM: i64 = 100;
pub const GOAL_IDLE_RETURN_HOME: i64 = 101;
pub const GOAL_PAUSE_READY: i64 = 102;
pub const GOAL_PAUSE_CROUCH_READY: i64 = 103;
pub const GOAL_PAUSE_LOOK: i64 = 104;
pub const GOAL_WALK_LOOK: i64 = 105;
/// The quick goals (FUN_0003a4a0, by the hash in `quick-goal`): h_f0233972 sets allow_combat
/// (brain+0x464 bit 0) and starts its 10 s timer at brain+0x468 (0x3a744); h_ea874132 sets
/// allow_cover (bit 1, 0x3a64e); h_ed46a645 gives an idle pause (its `goal`) its length (its
/// `float_value`, s: GOAL_IDLE_VARY's draw, not handled by FUN_0003a4a0).
pub const QG_ALLOW_COMBAT: u32 = 0xF023_3972;
pub const QG_ALLOW_COVER: u32 = 0xEA87_4132;
pub const QG_IDLE_TIME: u32 = 0xED46_A645;
/// h_0ddca78a, QG_HEAL (#329): MOVE_OUT's EVT_HEALTH_LOW entry carries it with a GOAL_NOOP, so nothing is pushed
/// over the walk: FUN_0003a4a0 calls GOAL_HEAL's start (0x348d0) itself and sets the heal's pending bit when it
/// takes (brain+0x892 bit 15, 0x3a524), clears it when it refuses (0x3a534).
pub const QG_HEAL: u32 = 0x0DDC_A78A;
/// h_e1575d8d, the cover grenadier (FUN_0003a4a0 sets brain+0x464 bit 2): h_032b0602's entry for event
/// 2 (priority 1.1, GOAL_NOOP) carries it, so a brain with that personality throws grenades from
/// cover (the walk to it, ATTACK_COVER's state 7 and 8: FUN_0002fd40, GOAL_THROW_GRENADE pushed through
/// FUN_00024540) and its THROW_GRENADE has the shorter minimum distance (0x34cfc: 9 m, not 11).
pub const QG_GRENADIER: u32 = 0xE157_5D8D;
/// h_f765fc45, "ADD OBJ TO CONTACTS" (FUN_0003a4a0 at 0x3a7a8-0x3a7e9: the front event's contact becomes a
/// kind-1 entry of the brain's contacts, FUN_00039880, and the first one posts EVT_FIRST_ENEMY_KNOWN): the
/// quick goal of `default`'s EVT_USER1 (69, "QUICK GOAL!!! QG ADD OBJ TO CONTACTS being set here"), which
/// a friend's death (EVT_FRIEND_DEATH_NOISE's spawn) and a shot while no enemy is known both reach.
pub const QG_ADD_CONTACT: u32 = 0xF765_FC45;
/// h_17b8a295, `QG_RESET_CAUTIOUS_IDLE_TIMER` (the name recovered by hashing, todo/389-alert answers §1.3):
/// FUN_0003a4a0 at 0x3a5d7-0x3a605 sets char+0x578 to 20 (the cautious idle's countdown) and starts the 4 s
/// timer of the brain's awareness record ([brain+0x1b0]+0x10), during which its perception score is 0.25
/// higher (FUN_00054e00). `default` carries it on EVT_ENEMY_SEEN (4), the damage entries, EVT_SHOT_AT and
/// EVT_USER1 among others, the hearing base h_ff1e6600 on its two sound events (48, 51).
pub const QG_CAUTIOUS: u32 = 0x17B8_A295;
/// An entry's quick goal list (h_f48f8744) and a quick goal of it (h_edf09800).
const H_QUICK_GOALS: u32 = 0xF48F_8744;
const H_QUICK_GOAL: u32 = 0xEDF0_9800;

/// A personality (see the module notes).
#[derive(Clone, Debug, Default)]
pub struct Personality {
    /// its parent personality (h_f38c9694), whose entries it inherits; 0 none
    pub parent: u32,
    /// its own event entries, in the file's order
    pub events: Vec<EventEntry>,
}

/// One event entry of a personality's table.
#[derive(Clone, Debug, Default)]
pub struct EventEntry {
    /// the EVT_ number
    pub event: i64,
    /// its priority (h_e146dc86): the damage entries 21 (heavy), and for the light one -20.2 in
    /// `default` ("TESTING"), 20.8 in h_0bb586cf
    pub priority: f32,
    /// h_f167afaa: the priority's decay a second; exactly 86.86 (the damage entries', the calls') leaves it as it
    /// is and marks a one-shot, which FUN_0001b4b0's second pass removes at the AI step's end unless it is the
    /// queue's front (#388, #389)
    pub h_f167afaa: f32,
    /// its goals: (the GOAL_ number, weight)
    pub goals: Vec<(i64, f32)>,
    /// the events it posts in turn (`spawn-events`), in the file's order
    pub spawns: Vec<i64>,
    /// its quick goals, in the file's order
    pub quick: Vec<QuickGoal>,
}

/// A quick goal of an event entry (`<h_edf09800 quick-goal float_value goal>`): a setting the
/// entry makes on the brain (FUN_0003a4a0 by `name`: QG_ALLOW_COMBAT, QG_ALLOW_COVER ...), with
/// its value and the goal it's for when it has them (QG_IDLE_TIME's pause lengths).
#[derive(Clone, Copy, Debug, Default)]
pub struct QuickGoal {
    /// the `quick-goal` hash
    pub name: u32,
    /// `float_value`
    pub value: Option<f32>,
    /// `goal`: the GOAL_ number it's for
    pub goal: Option<i64>,
}

impl EventEntry {
    /// Whether it has the quick goal `name`.
    pub fn has_quick(&self, name: u32) -> bool {
        self.quick.iter().any(|q| q.name == name)
    }

    /// The idle pauses of an EVT_IDLE_VARY_DATA entry: each goal with its weight and its length (s,
    /// its QG_IDLE_TIME quick goal's value; 0 when none gives one).
    pub fn pauses(&self) -> Vec<(i64, f32, f32)> {
        self.goals.iter().map(|&(g, w)| {
            let len = self.quick.iter().find(|q| q.name == QG_IDLE_TIME && q.goal == Some(g)).and_then(|q| q.value).unwrap_or(0.0);
            (g, w, len)
        }).collect()
    }

    /// A goal drawn as FUN_00054c40 draws it (#569, the function read whole): a table of a weight per
    /// goal id cleared (`DRAW_IDS`, 0x87 entries at 0x469b70); the entry's pairs read in the file's
    /// order, at most `DRAW_PAIRS` of them and up to a goal 0 (the list's end), the goals in `out`
    /// passed over (struck out after a refused start, FUN_00054bc0): each one's weight **written**
    /// into its id's slot (not added: a goal listed twice keeps its last weight, though its every
    /// weight counts in the total; no entry in the data lists a goal twice) and added to the total,
    /// and the first whose weight is within FUN_00054c40's least (`|w| <= DRAW_LEAST`: a weight 0)
    /// kept as the fallback. With the total not over 0 the fallback is the answer: **the first
    /// weight-0 goal in the file's order** that isn't struck out, so a refused start falls back down
    /// the entry's own list (h_f082a809's EVT_ENEMY_SEEN, 114 3 : 7 0 : 1 0, comes to 7 when 114 is
    /// refused, h_0bb586cf's EVT_USER1, 5 1 : 123 0 : 13 0, to 123: the spec's code answer 1;
    /// until #569 it was the lowest id, 1 and 13). Else `u` (uniform in 0..1, the LCG at 0x46cfd8's
    /// draw) held to [`DRAW_LOW`, `DRAW_HIGH`] times the total, and the ids walked from 1 upward
    /// summing their slots: the first whose running sum reaches it (`x <= sum`) is the answer, and a
    /// walk past 134 answers 0. None for an answer of 0 (nothing left to draw).
    pub fn draw(&self, u: f32, out: &[i64]) -> Option<i64> {
        let mut weight = [0.0f32; DRAW_IDS];
        let mut total = 0.0f32;
        let mut fallback = 0i64;
        for &(g, w) in self.goals.iter().take(DRAW_PAIRS).take_while(|&&(g, _)| g != 0) {
            if out.contains(&g) {
                continue;
            }
            // (an id outside the table, which no entry has, isn't written: the game's would land past it)
            if let Some(slot) = usize::try_from(g).ok().and_then(|i| weight.get_mut(i)) {
                *slot = w;
            }
            total += w;
            if w.abs() <= DRAW_LEAST && fallback == 0 {
                fallback = g;
            }
        }
        // (its test is "under 0" equal to "equal to 0": both false, so a total over 0, or a NaN)
        if !(total <= 0.0) {
            let x = u.clamp(DRAW_LOW, DRAW_HIGH) * total;
            let mut sum = 0.0f32;
            for id in 1..DRAW_IDS {
                let id = id as i64;
                if out.contains(&id) {
                    continue;
                }
                sum += weight[id as usize];
                if x <= sum {
                    return Some(id);
                }
            }
            return None;
        }
        (fallback != 0).then_some(fallback)
    }

    /// FUN_0003a920's answer for `goal` (#569, the function read whole): the value of the entry's
    /// first quick goal whose goal is 0 (or none given) or `goal` itself, **by that goal alone (the
    /// quick goal's hash isn't tested)**, and the first quick goal of the list whatever its goal when
    /// `goal` is 0. ATTACK_VARY's set-up asks it for the drawn behaviour's seconds (FUN_0002cd20,
    /// play_vary.rs `set_up`): with every behaviour struck out the draw answers 0, so the entry's
    /// first quick goal gives the seconds (`default`'s fire-false DODGE_SHORT 1 s: #385 take01's
    /// fire-false STAND of 1 s at 47.1 s). GOAL_IDLE_VARY's draw asks it too (play_idle_vary.rs
    /// `seconds_of`). None when that quick goal has no value, or none answers (the timer is left as
    /// it is: FUN_0002cd20 sets it only on an answer).
    pub fn quick_value(&self, goal: i64) -> Option<f32> {
        self.quick.iter().find(|q| goal == 0 || q.goal.is_none_or(|g| g == 0 || g == goal)).and_then(|q| q.value)
    }
}

/// FUN_00054c40's weight table: one slot a goal id, 0 to 134 (0x87 dwords cleared at 0x469b70; its
/// walk stops past 0x86).
const DRAW_IDS: usize = 0x87;
/// FUN_00054c40 reads at most ten pairs of an entry (`cmp 9; jg`).
const DRAW_PAIRS: usize = 10;
/// FUN_00054c40's least weight (1.1920929e-07): a pair's weight at or under it in size is a
/// fallback.
const DRAW_LEAST: f32 = 1.192_092_9e-7;
/// FUN_00054c40's hold on its draw: 3.5762787e-07 to 0.99999964.
const DRAW_LOW: f32 = 3.576_278_7e-7;
const DRAW_HIGH: f32 = 0.999_999_64;

/// The personalities of a `personality.xmb` document, by name hash ("default" is the one named
/// in the clear).
pub fn parse_personalities(root: &Element) -> HashMap<u32, Personality> {
    let num = |e: &Element, k: u32| e.attr(k).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(0.0);
    let name = |e: &Element, k: u32| e.attr(k).and_then(|v| v.as_hash()).filter(|&x| x != 0 && x != h("")).unwrap_or(0);
    root.children_named(h("personality")).map(|p| {
        let events = p.child(h("table")).map(|t| t.children_named(H_EVENT).map(|e| EventEntry {
            event: e.attr(h("event")).and_then(|v| v.as_i64()).unwrap_or(-1),
            priority: num(e, H_PRIORITY),
            h_f167afaa: num(e, H_F167AFAA),
            goals: e.children_named(H_GOAL).map(|g| (g.attr(h("goal")).and_then(|v| v.as_i64()).unwrap_or(-1), num(g, H_WEIGHT))).collect(),
            spawns: e.child(H_SPAWNS).map(|s| s.children_named(h("spawn-events")).filter_map(|x| x.attr(h("event")).and_then(|v| v.as_i64())).collect())
                .unwrap_or_default(),
            quick: e.child(H_QUICK_GOALS).map(|l| l.children_named(H_QUICK_GOAL).map(|q| QuickGoal {
                name: name(q, h("quick-goal")),
                value: q.attr(h("float_value")).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))),
                goal: q.attr(h("goal")).and_then(|v| v.as_i64()),
            }).collect()).unwrap_or_default(),
        }).collect()).unwrap_or_default();
        (name(p, h("name")), Personality { parent: name(p, H_PARENT), events })
    }).collect()
}

impl Game {
    /// Personality `name`'s entry for `event`: its own table's, else its parent's, up the chain
    /// (a child's entry for an event replaces its parent's: h_0bb586cf's heavy entry,
    /// KNOCKDOWN only, over the 1 : 1 : 3 its ancestors have; inferred from the data, the lookup
    /// itself isn't traced). None if no personality on the way has one.
    pub fn personality_entry(&self, name: u32, event: i64) -> Option<&EventEntry> {
        let mut at = name;
        // (a chain is a few deep; the bound guards against a loop in the data)
        for _ in 0..32 {
            let p = self.personalities.get(&at)?;
            if let Some(e) = p.events.iter().find(|e| e.event == event) {
                return Some(e);
            }
            at = p.parent;
            if at == 0 {
                return None;
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #318: an EVT_IDLE_VARY_DATA entry's pauses take their lengths from its h_ed46a645 quick
    /// goals by goal (the follow personality h_169b2725's: crouch 15 s, cautious 12 s, pause 6 s),
    /// and an entry's quick goals are found by name.
    #[test]
    fn idle_pauses_and_quick_goals() {
        let q = |name, value, goal| QuickGoal { name, value, goal };
        let e = EventEntry {
            event: EVT_IDLE_VARY_DATA,
            goals: vec![(GOAL_PAUSE_CROUCH, 1.0), (GOAL_PAUSE_CAUTIOUS, 1.0), (GOAL_PAUSE, 1.0)],
            quick: vec![q(QG_IDLE_TIME, Some(15.0), Some(99)), q(QG_IDLE_TIME, Some(12.0), Some(98)), q(QG_IDLE_TIME, Some(6.0), Some(97))],
            ..Default::default()
        };
        assert_eq!(e.pauses(), vec![(99, 1.0, 15.0), (98, 1.0, 12.0), (97, 1.0, 6.0)]);
        assert!(e.has_quick(QG_IDLE_TIME));
        assert!(!e.has_quick(QG_ALLOW_COMBAT));
        let grant = EventEntry { event: EVT_SQUAD_MATE_FIRING, quick: vec![q(QG_ALLOW_COMBAT, None, None)], ..Default::default() };
        assert!(grant.has_quick(QG_ALLOW_COMBAT));
        assert!(!grant.has_quick(QG_ALLOW_COVER));
    }

    /// #569: FUN_00054c40's draw. By weight up the ids (`x <= sum`, the draw held off 0 and 1); a refused goal struck out
    /// falls back to the first weight-0 goal **in the file's order**, not the lowest id: h_f082a809's EVT_ENEMY_SEEN
    /// (114 3 : 7 0 : 1 0) comes to 7 with 114 struck, h_0bb586cf's EVT_USER1 (5 1 : 123 0 : 13 0) to 123; nothing
    /// left answers None (the game's 0).
    #[test]
    fn the_draw_falls_back_in_the_files_order() {
        let entry = |goals: &[(i64, f32)]| EventEntry { goals: goals.to_vec(), ..Default::default() };
        let seen = entry(&[(114, 3.0), (7, 0.0), (1, 0.0)]);
        assert_eq!(seen.draw(0.5, &[]), Some(114), "the weight-0 goals are never drawn while one weighs");
        assert_eq!(seen.draw(0.5, &[114]), Some(7), "the first weight-0 goal in the file's order");
        assert_eq!(seen.draw(0.5, &[114, 7]), Some(1));
        assert_eq!(seen.draw(0.5, &[114, 7, 1]), None, "nothing left");
        let user1 = entry(&[(5, 1.0), (123, 0.0), (13, 0.0)]);
        assert_eq!(user1.draw(0.0, &[5]), Some(123));
        // (by weight up the ids, whatever the file's order: STAND_STILL 89 w2 and RUN_LATERAL 90 w2, Fire At Will's windows)
        let wingman = entry(&[(89, 2.0), (90, 2.0)]);
        assert_eq!(wingman.draw(0.0, &[]), Some(89), "the draw is held off 0, so the first id with a weight");
        assert_eq!(wingman.draw(0.5, &[]), Some(89), "x = 2 reaches 89's running 2 (x <= sum)");
        assert_eq!(wingman.draw(0.51, &[]), Some(90));
        assert_eq!(wingman.draw(1.0, &[]), Some(90));
        let backwards = entry(&[(95, 1.0), (89, 3.0)]);
        assert_eq!(backwards.draw(0.7, &[]), Some(89), "the walk goes up the ids, not the file: 89's 3 of 4 first");
        assert_eq!(backwards.draw(0.8, &[]), Some(95));
        // (a goal 0 ends the list; at most ten pairs are read)
        assert_eq!(entry(&[(0, 1.0), (89, 1.0)]).draw(0.5, &[]), None);
        let eleven: Vec<(i64, f32)> = (1..=11).map(|g| (g, if g == 11 { 1.0 } else { 0.0 })).collect();
        assert_eq!(entry(&eleven).draw(0.5, &[]), Some(1), "the eleventh pair isn't read: the total is 0, the fallback the first");
    }

    /// #569: FUN_0003a920's lookup: the first quick goal for the goal asked or for goal 0, the hash not tested; asked for
    /// goal 0 (every behaviour struck out) the list's first, whatever its goal.
    #[test]
    fn the_quick_value_is_the_first_record_for_the_goal() {
        let q = |name, value, goal| QuickGoal { name, value, goal };
        let e = EventEntry {
            quick: vec![q(QG_IDLE_TIME, Some(1.0), Some(96)), q(QG_IDLE_TIME, Some(4.0), Some(95)), q(QG_IDLE_TIME, Some(2.0), Some(90))],
            ..Default::default()
        };
        assert_eq!(e.quick_value(90), Some(2.0));
        assert_eq!(e.quick_value(0), Some(1.0), "goal 0: the first record");
        assert_eq!(e.quick_value(89), None, "no record for it");
        let any = EventEntry { quick: vec![q(QG_ALLOW_COMBAT, Some(7.0), None), q(QG_IDLE_TIME, Some(2.0), Some(90))], ..Default::default() };
        assert_eq!(any.quick_value(90), Some(7.0), "a record with no goal answers for every goal, whatever its hash");
    }
}
