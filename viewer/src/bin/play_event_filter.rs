//! What the level's scripts ask of a brain's event queue (#450, part of #26; viewer/docs/brain/event-filters.md): the two
//! places the game reads personality priorities where a script names an event. Every function cited is in
//! viewer/docs/code-map/ai.md ("AI") and levels-and-triggers.md; the reading is todo/450-hearing-scripts/leads.md, todo/387-hearing's
//! answers §13-14 and the asm checked here (FUN_0004c800, FUN_0004c970, FUN_0003a990, FUN_00023110, and the brain's message
//! handler 0x3dce0).
//!
//!  - **An event-trigger's filter** (FUN_0004c800, from the trigger's handler 0x202dd0, once for each AI event the brain of an
//!    object it listens to relays: the handler 0x3dce0 hands the messages it takes to the event-triggers listening to its
//!    character, FUN_001fe440 at 0x3dd57-0x3dd80, before its mode test and before the event joins the queue. It leaves before
//!    that in a deathmatch (the game type h_120785ef, 0x3dcf9) and, for a brain whose +0x794 object has its +0xd flag set, for
//!    every message but the ones FUN_00055480 lists (0x3dd28-0x3dd43). The demo has neither). Its arguments are
//!    the trigger's `event-id`, the event's number and its `event-filter`, with **the trigger's first object** in EAX: the filter
//!    h_fe4bc988 (none, the default) passes when the two numbers are equal, with no brain asked; any other asks the first
//!    object's brain (an object with none, or no object, fails): P1 the priority of the trigger's event-id in its personality
//!    (FUN_0003a990: the entry's priority in the brain's current mode's table, -1 without an entry), P2 the priority of the event
//!    that came, F the priority of the front of its queue (FUN_0001ba10: the heap's highest), and M = the larger of F and P2.
//!    P1 and P2 must be 0 or more and the queue not empty; then h_08267484 passes when M >= P1, h_1eab5bc9 when M > P1,
//!    h_13cd5faa when M <= P1, h_fc443c28 when M < P1 and h_118bf2e7 when the numbers are equal (`trigger_filter`). So the
//!    tutorial's "49 at least" (EVT_SOUND_ENEMY_NOISE, 10 in `default`) passes for any event at least that important reaching
//!    any of its objects while the first one's queue is non-empty: a heard shot (48 at 13), an alarm (37 at 14.3), a seen enemy
//!    (4 at 18); a footstep (52 at 9) doesn't unless the first object's queue already holds something at 10 or over.
//!  - **A scripted goal's exit test** (FUN_0004c970, from the goal machine FUN_0003abe0 at 0x3ad0c, for a goal record whose
//!    `exit-event` isn't 0, with its filter): it needs the brain's goal stack and its queue's front; h_fe4bc988 and h_118bf2e7 ask
//!    whether **the queue holds an event with the exit-event's id** (FUN_00023110, a walk over the heap's records); the four
//!    compare filters ask whether the front event's priority B is at least the exit event's A (both from FUN_0003a990, both 0 or
//!    more: `exit_filter`). What the goal machine does with the answer is play_ai_triggers.rs's.
//!  - **The heap the demo keeps in pieces** (`Heap`): the game's one queue (brain+0x404) is spread over the demo's modules,
//!    the calls' queue and what is waiting to join it (play_alarm.rs `held`), the damage events (play_enemies.rs `held`),
//!    EVT_TURRET while it is queued or its ATTACK_GUARD runs (play_turret_contacts.rs `held`, #568: relayed at its post too) and
//!    the summary of the rest (the base goal, the fight, the walk home, GOAL_ALERT: play_alarm.rs `rest`, noted at the head of
//!    every step of the brain, play_brain.rs `note_heap`). The throw's posts
//!    (EVT_TGT_ENTRENCHED, EVT_TGT_IN_GROUP) and the fallback's EVT_TGT_TOO_CLOSE are kept by their own modules and not in it. The
//!    snapshot is taken after the frame's events joined it (the game relays before the event is queued: the difference is the
//!    event itself, whose priority is P2 and so in M either way; and a heap that held only it, which a brain's base goal
//!    makes rare).
//!
//! Not modelled: the other modes' tables (`FUN_0003a990` reads the brain's current mode's, the demo's personalities are the
//! mode-0 ones), a heap record whose event has no entry (FUN_0003dbb0 queues it at 1e-7: it would count for
//! `holds`, and the demo doesn't queue it), the throw's and the fallback's posts (above).

use bf_viewer::bf::character::Game;
use bf_viewer::bf::triggers::EVENT_FILTER_NONE;

use super::*;

/// h_08267484: passes when the larger of the queue's front and the event's priority is at least the trigger's event-id's
/// (FUN_0004c800 at its `0x8267484` case; the exit test's too). The one every event-trigger of the campaign that has a filter
/// uses (28 of its 69) and 68 of its 83 exit events (the data's, counted for #450).
pub const FILTER_AT_LEAST: u32 = 0x0826_7484;
/// h_1eab5bc9: passes when that is over the trigger's event-id's (FUN_0004c800; the exit test reads it as at-least).
pub const FILTER_OVER: u32 = 0x1EAB_5BC9;
/// h_13cd5faa: passes when that is at most the trigger's event-id's (FUN_0004c800; the exit test reads it as at-least).
pub const FILTER_AT_MOST: u32 = 0x13CD_5FAA;
/// h_fc443c28: passes when that is under the trigger's event-id's (FUN_0004c800; the exit test reads it as at-least).
pub const FILTER_UNDER: u32 = 0xFC44_3C28;
/// h_118bf2e7: passes when the two event numbers are equal, once the brain's tests are made (FUN_0004c800); for an exit
/// event, as the default, whether the queue holds an event of that id (FUN_0004c970).
pub const FILTER_SAME: u32 = 0x118B_F2E7;

/// An EVT_ number's name for the logs (the table 0x3bdb9c's: the events the demo's brains relay and the level scripts name),
/// with its number, or "EVT n" for one not listed. EVT_SOUND_ENEMY_NOISE and the three health marks go by their names alone,
/// as the hint log always had them.
pub fn name(e: i64) -> String {
    let name = match e {
        49 => return "EVT_SOUND_ENEMY_NOISE".into(),
        55 => return "EVT_HEALTH_PCT_25".into(),
        56 => return "EVT_HEALTH_PCT_50".into(),
        57 => return "EVT_HEALTH_PCT_75".into(),
        4 => "EVT_ENEMY_SEEN",
        9 => "EVT_GRENADE_EXPLODED",
        13 => "EVT_DAMAGED",
        14 => "EVT_DAMAGE_LIGHT",
        15 => "EVT_DAMAGE_HEAVY",
        24 => "EVT_SHOT_AT",
        30 => "EVT_DAMAGED_NO_ENEMIES",
        31 => "EVT_RETURN_HOME",
        37 => "EVT_ALARM_CLOSE_RANGE",
        38 => "EVT_ALARM_LONG_RANGE",
        48 => "EVT_SOUND_WEAPON_FIRE",
        52 => "EVT_SOUND_QUIET_UNIDENTIFIED",
        69 => "EVT_USER1",
        70 => "EVT_USER2",
        77 => "EVT_USER9",
        86 => "EVT_FRIEND_DEATH_NOISE",
        88 => "EVT_FIRST_ENEMY_KNOWN",
        93 => "EVT_DEBUG1",
        // (the table 0x3bdb98 calls 95 EVT_DEBUG3; personality.xml's note h_0d1a0224 and the demo call it EVT_TURRET: #568)
        95 => "EVT_TURRET",
        n => return format!("EVT {n}"),
    };
    format!("{name} ({e})")
}

/// What FUN_0004c800 reads of the first object's brain (the three FUN_0003a990 calls and the queue's test): the priority of the
/// trigger's event-id (P1), of the event that came (P2) and of the front of the queue (F; None: the queue is empty). A
/// priority is -1 for an event the personality has no entry for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub p1: f32,
    pub p2: f32,
    pub front: Option<f32>,
}

impl Reading {
    /// M = the larger of F and P2 (FUN_0004c800 keeps F unless it is at or under P2), None for an empty queue.
    pub fn most(&self) -> Option<f32> {
        self.front.map(|f| if f <= self.p2 { self.p2 } else { f })
    }
}

/// FUN_0004c800: whether an event-trigger with `event-id` `id` and filter `filter` passes AI event `number`, given what the
/// first object's brain reads (`brain`: None when the object has none, or there is no object). The filter none passes on
/// equal numbers with no brain asked; the others need the brain, P1 and P2 at 0 or more and a queue with something in it,
/// then compare M = max(F, P2) with P1 (see the module notes); a filter of any other value never passes.
pub fn trigger_filter(filter: u32, id: i64, number: i64, brain: Option<Reading>) -> bool {
    if filter == EVENT_FILTER_NONE {
        return id == number;
    }
    let Some(r) = brain else { return false };
    if r.p1 < 0.0 || r.p2 < 0.0 {
        return false;
    }
    let Some(m) = r.most() else { return false };
    match filter {
        FILTER_AT_LEAST => m >= r.p1,
        FILTER_OVER => m > r.p1,
        FILTER_AT_MOST => m <= r.p1,
        FILTER_UNDER => m < r.p1,
        FILTER_SAME => id == number,
        _ => false,
    }
}

/// FUN_0004c970: whether a scripted goal's exit event is reached, given its filter, whether the queue holds an event with the
/// exit event's id (`holds`, FUN_00023110), the exit event's priority (`exit`, FUN_0003a990: -1 without an entry) and the front
/// event's (`front`; None: the queue is empty, which fails every filter). The filters none and h_118bf2e7 ask `holds`; the four
/// compare filters pass when `exit` is at most `front`, both 0 or more; any other filter never passes. (The function also
/// needs the brain's top goal record: a scripted goal being tested has one.)
pub fn exit_filter(filter: u32, holds: bool, exit: f32, front: Option<f32>) -> bool {
    let Some(front) = front else { return false };
    if filter == EVENT_FILTER_NONE || filter == FILTER_SAME {
        return holds;
    }
    if exit < 0.0 || front < 0.0 {
        return false;
    }
    matches!(filter, FILTER_AT_LEAST | FILTER_OVER | FILTER_AT_MOST | FILTER_UNDER) && exit <= front
}

/// What a brain's event heap holds (brain+0x404): each record's event number and priority, gathered from the demo's
/// modules (see the module notes), in no order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heap {
    held: Vec<(i64, f32)>,
}

impl Heap {
    /// The priority of the front record, the heap's highest (FUN_0001ba10); None when the heap is empty.
    pub fn front(&self) -> Option<f32> {
        self.held.iter().map(|h| h.1).reduce(f32::max)
    }

    /// Whether some record has event number `id` (FUN_00023110).
    pub fn holds(&self, id: i64) -> bool {
        self.held.iter().any(|h| h.0 == id)
    }
}

/// A personality's priorities as a brain reads them (FUN_0003a990): the priority of an event's entry, None for an event the
/// personality has no entry for. The demo hands `priorities` of a brain's personality; the tests hand a table of their own.
pub type Priorities<'a> = &'a dyn Fn(i64) -> Option<f32>;

/// The priorities of personality `personality` (`Game::personality_entry`, which looks up the parents: the entry's priority,
/// entry +4).
pub fn priorities(game: &Game, personality: u32) -> impl Fn(i64) -> Option<f32> + '_ {
    move |event| game.personality_entry(personality, event).map(|e| e.priority)
}

/// The heap of `u`'s brain, whose personality has the priorities `priority` (the brain is taken out of `u` while it thinks, so
/// the caller gives them): the calls' queue, the events waiting to join it and the rest of the brain (play_alarm.rs `held`),
/// its damage events (play_enemies.rs `held`) and EVT_TURRET about a hostile turret (play_turret_contacts.rs `held`, #568).
pub fn heap(u: &Player, priority: Priorities) -> Heap {
    let mut held = alarm::held(u, priority);
    held.extend(enemies::held(u, priority));
    held.extend(turret_contacts::held(u, priority));
    Heap { held }
}

/// The priority of event `event` in a personality (FUN_0003a990: its entry's, -1 without one).
fn priority_of(priority: Priorities, event: i64) -> f32 {
    priority(event).unwrap_or(-1.0)
}

/// What FUN_0004c800 reads of a brain with the priorities `priority` and heap `heap` for a trigger with `event-id` `id` hearing
/// event `number`.
pub fn reading(priority: Priorities, heap: &Heap, id: i64, number: i64) -> Reading {
    Reading { p1: priority_of(priority, id), p2: priority_of(priority, number), front: heap.front() }
}

/// FUN_0004c970 for a brain with the priorities `priority` and heap `heap`: whether goal record's `exit` event with filter
/// `filter` is reached.
pub fn exit_reached(priority: Priorities, heap: &Heap, filter: u32, exit: i64) -> bool {
    exit_filter(filter, heap.holds(exit), priority_of(priority, exit), heap.front())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A brain whose personality gives the trigger's event-id P1, the event P2, and whose queue's front is F.
    fn brain(p1: f32, p2: f32, front: Option<f32>) -> Option<Reading> {
        Some(Reading { p1, p2, front })
    }

    /// The five filter values (the hashes of the names in FUN_0004c800's cases: 0x08267484, 0x1eab5bc9, 0x13cd5faa, 0xfc443c28,
    /// 0x118bf2e7) and the default's (h_fe4bc988, the parser's).
    #[test]
    fn the_filters_are_the_games() {
        assert_eq!((FILTER_AT_LEAST, FILTER_OVER, FILTER_AT_MOST, FILTER_UNDER, FILTER_SAME), (0x0826_7484, 0x1EAB_5BC9, 0x13CD_5FAA, 0xFC44_3C28, 0x118B_F2E7));
        assert_eq!(EVENT_FILTER_NONE, 0xFE4B_C988);
    }

    /// The default filter compares the numbers and asks no brain (FUN_0004c800's first test).
    #[test]
    fn no_filter_is_the_numbers_alone() {
        assert!(trigger_filter(EVENT_FILTER_NONE, 4, 4, None));
        assert!(!trigger_filter(EVENT_FILTER_NONE, 4, 5, brain(1.0, 100.0, Some(100.0))));
    }

    /// The tutorial's trigger (event 49, `default`'s priority 10, filter h_08267484): a heard shot (13) and an alarm (14.3) pass
    /// while the brain only holds its base goal's event (1.0), a footstep (9) doesn't, and one does once the queue holds
    /// something at 10 or over (a fight's 18).
    #[test]
    fn at_least_hears_what_is_as_important_as_the_noise() {
        let f = |p2, front| trigger_filter(FILTER_AT_LEAST, 49, 48, brain(10.0, p2, front));
        assert!(f(13.0, Some(1.0)), "a heard shot");
        assert!(f(14.3, Some(1.0)), "an alarm");
        assert!(f(10.0, Some(1.0)), "exactly the noise's own priority");
        assert!(!f(9.0, Some(1.0)), "a footstep");
        assert!(f(9.0, Some(18.0)), "a footstep in a fight: the queue's front counts");
    }

    /// e23's trigger (event 48 at 13, h_08267484): the shot passes, the footstep doesn't (the acceptance of #450).
    #[test]
    fn e23s_trigger_takes_a_shot_and_not_a_footstep() {
        assert!(trigger_filter(FILTER_AT_LEAST, 48, 48, brain(13.0, 13.0, Some(1.0))));
        assert!(!trigger_filter(FILTER_AT_LEAST, 48, 52, brain(13.0, 9.0, Some(1.0))));
    }

    /// The other three compares and the same-number filter, with M the larger of the front and the event.
    #[test]
    fn the_other_filters_compare_the_same_two_numbers() {
        // (M = max(F, P2) = 13 against P1 = 13 and 12)
        assert!(!trigger_filter(FILTER_OVER, 48, 48, brain(13.0, 13.0, Some(1.0))));
        assert!(trigger_filter(FILTER_OVER, 48, 48, brain(12.0, 13.0, Some(1.0))));
        assert!(trigger_filter(FILTER_AT_MOST, 48, 48, brain(13.0, 13.0, Some(1.0))));
        assert!(!trigger_filter(FILTER_AT_MOST, 48, 48, brain(12.0, 13.0, Some(1.0))));
        assert!(!trigger_filter(FILTER_UNDER, 48, 48, brain(13.0, 13.0, Some(1.0))));
        assert!(trigger_filter(FILTER_UNDER, 48, 48, brain(14.0, 13.0, Some(1.0))));
        // (the front over the event: M is the front)
        assert!(trigger_filter(FILTER_AT_MOST, 48, 52, brain(20.0, 9.0, Some(18.0))));
        assert!(!trigger_filter(FILTER_AT_MOST, 48, 52, brain(13.0, 9.0, Some(18.0))));
        // (the same-number filter passes the brain's tests, then the numbers)
        assert!(trigger_filter(FILTER_SAME, 48, 48, brain(1.0, 1.0, Some(1.0))));
        assert!(!trigger_filter(FILTER_SAME, 48, 49, brain(1.0, 1.0, Some(1.0))));
        assert!(!trigger_filter(FILTER_SAME, 48, 48, None));
    }

    /// FUN_0004c800's refusals: no brain, an event or a trigger id with no entry (-1), an empty queue, and a filter it doesn't
    /// know.
    #[test]
    fn a_filter_with_a_brain_needs_entries_and_a_queue() {
        assert!(!trigger_filter(FILTER_AT_LEAST, 49, 48, None), "no brain");
        assert!(!trigger_filter(FILTER_AT_LEAST, 49, 48, brain(-1.0, 13.0, Some(1.0))), "the trigger's id has no entry");
        assert!(!trigger_filter(FILTER_AT_LEAST, 49, 14, brain(10.0, -1.0, Some(30.0))), "the event has no entry: even over a full queue");
        assert!(!trigger_filter(FILTER_AT_LEAST, 49, 48, brain(10.0, 13.0, None)), "an empty queue");
        assert!(trigger_filter(FILTER_AT_LEAST, 49, 48, brain(0.0, 0.0, Some(0.0))), "0 counts");
        assert!(!trigger_filter(0x1234_5678, 49, 48, brain(10.0, 13.0, Some(1.0))), "another filter");
    }

    /// The exit test: none and h_118bf2e7 ask the heap for the exit event's id; the compare filters the front's priority against
    /// the exit event's, both 0 or more; an empty queue fails all (FUN_0004c970).
    #[test]
    fn an_exit_event_is_held_or_outranked() {
        assert!(exit_filter(EVENT_FILTER_NONE, true, -1.0, Some(1.0)));
        assert!(!exit_filter(EVENT_FILTER_NONE, false, 5.0, Some(50.0)));
        assert!(exit_filter(FILTER_SAME, true, -1.0, Some(1.0)));
        // (49's 10 against a heard shot's 13 at the front: reached; a footstep's 9: not)
        assert!(exit_filter(FILTER_AT_LEAST, false, 10.0, Some(13.0)));
        assert!(!exit_filter(FILTER_AT_LEAST, false, 10.0, Some(9.0)));
        assert!(exit_filter(FILTER_AT_LEAST, false, 10.0, Some(10.0)));
        // (the four compare filters read alike)
        for f in [FILTER_OVER, FILTER_AT_MOST, FILTER_UNDER] {
            assert!(exit_filter(f, false, 10.0, Some(13.0)));
            assert!(!exit_filter(f, false, 10.0, Some(9.0)));
        }
        assert!(!exit_filter(FILTER_AT_LEAST, false, -1.0, Some(13.0)), "no entry for the exit event");
        assert!(!exit_filter(FILTER_AT_LEAST, false, 10.0, Some(-20.2)), "a front under 0");
        assert!(!exit_filter(EVENT_FILTER_NONE, true, 10.0, None), "an empty queue");
        assert!(!exit_filter(0x1234_5678, false, 10.0, Some(13.0)), "another filter");
    }

    /// The heap gathers the demo's pieces through the personality's priorities: a brain that has taken no step holds EVT_BASE's 1;
    /// a call delivered and waiting joins it with its priority, and one the personality has no entry for is left out (the game
    /// queues that at 1e-7); a hit's event waiting for its reaction joins with the priority it was queued at, the one due is
    /// looked up (#450's review).
    #[test]
    fn the_heap_is_gathered_through_the_priorities() {
        let table = |e: i64| match e {
            3 => Some(1.0),
            15 => Some(21.0),
            37 => Some(14.3),
            _ => None,
        };
        let mut u = Player::new(3);
        assert_eq!(heap(&u, &table), Heap { held: vec![(3, 1.0)] });
        let from = Who::Squad(1);
        alarm::hear(&mut u, 37, alarm::Subject::Contact(from), from);
        alarm::hear(&mut u, 9999, alarm::Subject::Contact(from), from);
        let h = heap(&u, &table);
        assert_eq!(h.front(), Some(14.3));
        assert!(h.holds(37) && h.holds(3) && !h.holds(9999));
        u.enemy.queued.push((20.5, 14, None));
        u.enemy.pending = Some((0.0, 15, None));
        let h = heap(&u, &table);
        assert_eq!(h.front(), Some(21.0), "the heavy hit due is looked up in the table");
        assert!(h.holds(14) && h.holds(15), "the light hit waits at the priority it was queued with");
    }

    /// The heap's front is its highest priority and it holds the ids put in.
    #[test]
    fn a_heap_has_a_front_and_holds_its_ids() {
        let h = Heap { held: vec![(3, 1.0), (4, 18.0), (48, 13.0)] };
        assert_eq!(h.front(), Some(18.0));
        assert!(h.holds(48) && !h.holds(52));
        assert_eq!(Heap::default().front(), None);
    }
}
