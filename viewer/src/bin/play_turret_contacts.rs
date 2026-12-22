//! Turrets 8 (#540): the AI against a turret. An AI character takes a hostile turret within 50 m, with the pair
//! table's sight ray to it clear, as a contact of a kind of its own and is allowed to fire; the squad's
//! personalities and most enemy ones answer the event it posts with GOAL_ATTACK_GUARD: the character stands, turns
//! to the turret and fires at its middle until it breaks. Sources: todo/233-campaign-turrets/leads2.md §17.3 and
//! §18.6 (the analyst's reading, with the code map's FUN_00044030 / FUN_000435f0 and 0x318d0 / FUN_00031b40 rows),
//! #540's ticket, the code read again for this module (the addresses below) and take24
//! (todo/233-campaign-turrets: Hawk and Brutus stop as they cross 50 m from e05's turret and shoot it dead);
//! docs/play/turrets.md "Turrets 8" has the checks.
//!
//! **The turret list and the pair table** (`list`, after the turrets' update, in their schedule): the world keeps
//! a list of its turrets (the list at world+0x88, its head at +0x8c, which FUN_00044030 walks: the turret's
//! add-to-world 0x22a370 joins it at 0x22a3a0, its remove 0x22a3f0 leaves it at 0x22a41a), which the demo takes each
//! frame from the living turrets in the world, with the pair table's bits for each
//! character (play_turret_ai.rs `Pair`: the sight ray between the character's head and the turret's muzzle 0, and
//! the character's muzzle corridor to the turret's bounding sphere, renewed at the table's tests, about every 2.5 s).
//! The AI reads them the frame after (the game's table is renewed before the objects' updates, FUN_00057a30 at
//! 0xd9b37).
//!
//! **The turret pass** (`sense`, FUN_00044030 from the sense step FUN_00044480, for each AI character after its
//! sight scan): for each listed turret, by the team table (0x3ffd80 at [the character's team x 10 + turret+0x1c0];
//! a team of -1 is hostile to nobody):
//!  - **not hostile**, and a contact: forgotten (FUN_0003eee0) and the events about it dropped (FUN_0003d8e0): a
//!    turret that changes sides stops being the contact at the next step;
//!  - **hostile**: FUN_000435f0. Its distance is 3D, from the character's vtable +0x40 point (its root node,
//!    `missile::root_point`) to the turret's (its placement origin), squared against 2500 (0x3a5348, 0x43665).
//!    **Under 50 m** a turret not yet a contact becomes one (kind 5, FUN_00039880 at 0x436b6) when the pair's ray
//!    bit is set; then its perception record (FUN_00043000 with kind 5): [2] in reach (FUN_0004d140: the sensor's
//!    sight distance x 1.15, the turret being a contact, x its visibility, 1; eye to origin, as `Sensor::scan`
//!    measures), [1] not refused (out of reach, or inside the field of view: the sensor's fov test toward the
//!    turret's origin), [4] and [5] the pair's ray bit and the character's muzzle bit, read in reach only. The
//!    entry's bit 5 (seen) is [1] and [4], bit 3 [4], bit 4 [5]. With [4] the brain's allow_combat (brain+0x464 bit
//!    0) is set **with no timer** (a running grant runs on and its run-out clears the bit, which the next step
//!    sets again), and EVT_TURRET (95) is posted about the turret unless one is queued (FUN_000161b0). **No field
//!    of view** in that test: the character takes the goal whatever way it faces. **50 m or more**: nothing for a
//!    squad brain (brain+0x3c4 bit 8); another's +0x794 record is woken (FUN_00055390: the dormancy the demo's
//!    brains don't have, not modelled).
//!  - Then the contact walk's clock (FUN_000447b0 -> FUN_00054950) on each kind-5 entry: unseen (bit 5 clear) it
//!    counts up, and a living turret's entry unseen over 15 s is forgotten; seen, it is 0. An entry 50 m or more
//!    away keeps the bits its last record gave (FUN_00043000 isn't called there).
//!  - An entry goes when its turret leaves the list (its death, a destroyer-trigger): the game's handle goes null
//!    when the object is deleted (FUN_00054950's first test), and ATTACK_GUARD fails on a dead target at once; the
//!    demo drops the entry, an EVT_TURRET queued about it and the goal at the first step after the turret dies (the
//!    game's dead turret stays on its list for a frame, until it leaves the world; its event would draw a goal whose
//!    update fails at once).
//!
//! **EVT_TURRET and ATTACK_GUARD** (`think`). The name table (0x3bdb98) calls 95 EVT_DEBUG3; the data's note
//! (personality.xml, h_0d1a0224) calls it EVT_TURRET. Its entry draws GOAL_ATTACK_GUARD (14) at priority 18.5 with
//! the one-shot decay 86.86, in `default`, h_0bb586cf, GUARD's h_155e52d6, FOLLOW's h_169b2725 and WINGMAN's
//! h_ea20a17d (and 25 personalities that inherit one of them); MOVE_OUT's h_0f69b8b2 has none. 18.5 is over
//! EVT_ENEMY_SEEN's 18, so the goal stands over the attack goal: the goal machine takes only an event above the
//! running goal's own (FUN_0003abe0, #385), whose own stays queued at the heap's front, so ATTACK_GUARD keeps its
//! turret until it ends. One EVT_TURRET is kept (`TurretSense::queued`): FUN_000161b0 refuses a second post about
//! the same turret, and the decay's second pass (FUN_0001b4b0) removes every one-shot event but the front one, so a
//! second turret's post doesn't last a step. The goal (its start 0x318d0, its update FUN_00031b40):
//!  - its target is the event's contact, the turret (the goal record's +0x58), not the target pick's (FUN_0004ab70
//!    and FUN_0004ad00 hand over kind-1 entries only);
//!  - it fails when the target is dead (+0x70 bit 0) or no contact (FUN_000388b0), and, for a brain that isn't of a
//!    squad type, when the target is beyond its gun's reach (FUN_00023d00, 0x31c05-0x31c17: it posts EVT_DEBUG1, 93,
//!    first);
//!  - its look (brain+0x488) is the unit vector from the character's root node to the turret's origin, level (y =
//!    0), which the view turns to at its rate (`Sensor::view_rate`, as GOAL_ALERT's look, play_alert.rs); with no
//!    route under way it stands (FUN_0004d970 mode 1, toward the turret; it never paths toward it) and runs the
//!    attack check at 34 degrees (FUN_00024f80 with 34.0);
//!  - the attack check on a turret: reason 0 (the skill's hold), 4 (the entry's muzzle bit), 5 (allow_combat), 9
//!    (bits 5 and 3: seen and the ray) and 11 (the turret within 34 degrees of the look); reason 10 (a blast gun's
//!    least distance) is the shot step's for every AI (`missile::lob_holds`); the burst gate (6) lets this goal fire
//!    always within 60 m (FUN_00024950, play_vary.rs `fires`: since #569 the gate is asked between reasons 5 and 9, and
//!    the character fires at its gun's cadence; until then play.rs `ai_fire`'s random bursts ran here too). **Its aim
//!    point is the turret's bounding sphere's centre, with no miss**: FUN_00024f80
//!    gives a character (class 3) FUN_00024c00's miss and anything else FUN_00022bc0's sphere centre (its origin
//!    without one) with the miss zeroed (0x253e5-0x25447), and FUN_0022dc60 hands the point to the gun (0x25480);
//!  - it ends, the goal under it going on, when the turret dies or the contact is forgotten; the pop takes the front
//!    event when it is the goal's own (FUN_000230d0 at 0x379ae). A mode change empties the goal stack and the event
//!    heap (FUN_00018040, `Command::set_mode`, whose stamp `Command::joined` this module watches) and the next step
//!    posts again: Move To has no entry, so a member moving out takes no goal, and at its point it is in GUARD,
//!    which has one.
//!
//! **What the level's scripts hear of it** (#568): the post goes through the brain's message handler (0x3dce0), whose head
//! relays every message to the event-triggers listening to the character (0x3dd57-0x3dd80), so `sense` relays 95 at each post
//! (`alarm::relay`: BF_HINT_LOG and BF_TRIGGER_LOG say "AI event EVT_TURRET (95) about ..." and each filtered trigger's answer),
//! and `held` puts the event in the heap their filters read (`event_filter::heap`) at its entry's priority while it is queued.
//!
//! **Who runs it**: an AI squad member with no brain (play_orders.rs `think`, by its mode's personality: Cover Me,
//! Fire At Will and Stand Ground answer, Move To doesn't), a level character's brain (play_brain.rs `think`, by its
//! personality: after the throw, the calls, GOAL_HIDE, GOAL_ALERT and PATH_TOWARD_HOME, which rank above 18.5 or are
//! taken by `alarm::run` with this goal's 18.5 to beat, and over its fight and its calm goals) and a following brain
//! unit (before its wingman follow). A hit's dodge is taken over it only from an entry over its 18.5
//! (play_squad_hit.rs). On a brain's calm path (a turret its only enemy) the goals pushed over a goal run over it as
//! over the attack goal in a fight (play_restart.rs, `holds`): a near miss's EVT_SHOT_AT (20.15) is taken at the next
//! step and a hit reaction stands it aside; it takes up again where it stood when they're over (FUN_000377b0 at
//! 0x37d85 starts it again). **A test map NPC set to fight** (#619; the map editor's placed NPCs, `BF_TEST_NPC`; it stands in
//! for a level character, whose brain answers the event) runs it too, in the brains' order: a standing one through
//! play_goals.rs `npc_fight` (the fall-back, the dodge and the hit reactions over it, it over its attack goal, and on the
//! calm path the goals over it, as the brain's `calm`), a following one through play_orders.rs `think`
//! (`turret_personality`); both draw the goal from the personality the game's brain would run (`npc_turret_personality`: a
//! squad type's FOLLOW, any other type's FREEWILL, FUN_00016ff0). **A dummy runs none** (#364: it never fires): the pass
//! still gives it the contact and posts the event, which nothing answers (`let_go` ends a goal it ran as a fighter). An NPC
//! set to fight knows an enemy by a turret contact with its ray clear (`enemy_known`) as a brain does: a near miss on it is
//! EVT_SHOT_AT (play_brain.rs `attacked`) and a bolt on it EVT_DAMAGE_LIGHT or _HEAVY (play_enemies.rs `knows_an_enemy`).
//!
//! Not modelled: ATTACK_GUARD's start's call for help (EVT_ALARM_CLOSE_RANGE to the friends within 15 m, 0x31943:
//! it names its contact's world point, which the demo's calls take from a character); EVT_DEBUG1 (93) about a
//! turret (an enemy whose gun can't reach the turret takes no goal: the game's starts it, posts 93 and fails in its
//! update); the update's walk of a route under way (brain+0x934, FUN_00026d80 mode 3: take24's members stood) and
//! its turn to the brain's own target when the goal record has +0x88 bit 13 (a scripted goal's flag); the wake
//! beyond 50 m; whether a kneeling Stand Ground member gets up (the goal's start and update don't touch the crouch:
//! it keeps the one it had, the demo's guess).
//!
//! Test hooks: BF_TEST_TURRET_SIDE=<s>,<turret>,<team>[;...] gives a turret a team at sim time s (the takes' poke
//! of turret+0x1c0; the turret by its object's name, h_ and the hash, or the hash alone; an entry that doesn't
//! parse is said and left out; #478's BF_TEST_TURRET_TEAM=<team> is the team a turret is put on as the player takes
//! it); BF_BRAIN_LOG or BF_SIGHT_LOG log the contacts made and forgotten, their bits as they change, each EVT_TURRET
//! posted and the goal's start and end; BF_ORDER_LOG=2's rows (g14) and BF_GOAL_WATCH's (the goal, the turret and
//! how far as its target) show the goal while it has the character's frame; BF_TURRET_LOG=1's pair tests the muzzle
//! bit.

use std::collections::HashMap;

use super::turret_ai::TurretAi;
use super::turrets::{self, Turret, TurretHinges, TurretUpdate, Turrets};
use super::*;

/// FUN_000435f0's contact range (m): the squared 3D distance from the character's vtable +0x40 point (its root node)
/// to the turret's (its placement origin) against 2500.0 (0x3a5348, compared at 0x43665): under it the turret becomes
/// a contact; at or over it a squad brain does nothing.
pub(super) const CONTACT_RANGE: f32 = 50.0;

/// EVT_TURRET, event 95 (0x5f): FUN_000435f0 posts it (FUN_00012320, FUN_0004dff0) about a hostile turret within
/// CONTACT_RANGE whose ray is clear. The name table 0x3bdb98 calls it EVT_DEBUG3 (its record at 0x3be00c);
/// personality.xml's note h_0d1a0224 calls it EVT_TURRET.
pub(super) const EVT_TURRET: i64 = 95;

/// The angle (degrees) ATTACK_GUARD's update hands the attack check (FUN_00031b40: FUN_00024f80 with 0x42080000,
/// 34.0): reason 11 refuses a target farther than this off the look (FUN_0004dc10).
const ATTACK_ANGLE: f32 = 34.0;

/// One turret on the world's turret list as the AI reads it (world+0x88, its head at +0x8c, which the turret's
/// add-to-world 0x22a370 joins and its remove 0x22a3f0 leaves: a living turret in the world), taken each frame after
/// the turrets' update (`list`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Listed {
    /// its place in `Level::objects` (`Turret::object`): the contact's handle
    pub object: usize,
    /// its object's name (the logs')
    pub name: u32,
    /// its team (turret+0x1c0; -1 none: hostile to nobody)
    pub team: i64,
    /// its vtable +0x40 point: the placement origin (leads2 §17.2), where FUN_000435f0's distance, the perception's
    /// reach and field of view, and ATTACK_GUARD's look go to
    pub origin: Vec3,
    /// its bounding sphere's centre in the world (FUN_00022bc0 through the vtable +0xac 0x158ca0: the model's sphere
    /// over its posed parts, `Turrets::sphere`), its origin without one: where the attack check aims (0x253e5-0x25447)
    pub centre: Vec3,
}

/// The pair table's two bits for a character and a turret (FUN_000572a0's out[0] and out[1] for the character: the
/// turret's entry in play_turret_ai.rs `Pair`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct PairBits {
    /// entry+0x14 bit 0: the sight ray between the character's head and the turret's muzzle 0 was clear at the last
    /// test
    pub ray: bool,
    /// the character's direction bit (FUN_00057570 -> FUN_00057360 with the character the shooter): its gun's muzzle
    /// corridor to the turret's sphere centre was clear at the last test whose ray was
    pub muzzle: bool,
}

/// The world's turret list and the pair table's entries for its turrets, as `list` took them after the turrets'
/// update: what the characters' turret pass reads (`sense`), the frame after. Empty on a map without turrets.
#[derive(Resource, Default)]
pub(super) struct TurretList {
    /// the living turrets in the world, in level object order
    pub turrets: Vec<Listed>,
    /// the pair bits by (turret object, character)
    pub pairs: HashMap<(usize, Who), PairBits>,
}

/// A kind-5 entry of a character's contact map (brain+0x358): a hostile turret (FUN_00039880 with 5, from
/// FUN_000435f0), with the bits its last perception record gave and its clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Contact {
    /// the turret's place in `Level::objects`
    object: usize,
    /// its object's name (the log's)
    name: u32,
    /// its origin and its sphere's centre as the last pass found them (`Listed`)
    origin: Vec3,
    centre: Vec3,
    /// +0x80 bit 5, seen: the record's [1] (not refused: the field of view) and [4] (the ray bit, in reach)
    seen: bool,
    /// bit 3: [4]
    ray: bool,
    /// bit 4: [5], the character's muzzle bit in reach (the attack check's reason 4)
    line: bool,
    /// +0x18: how long (s) it has been unseen (FUN_00054950)
    unseen: f32,
}

impl Contact {
    /// A new entry for the listed turret `t` (FUN_00039880): its bits clear until its record is read (the same step).
    fn new(t: &Listed) -> Contact {
        Contact { object: t.object, name: t.name, origin: t.origin, centre: t.centre, seen: false, ray: false, line: false, unseen: 0.0 }
    }
}

/// GOAL_ATTACK_GUARD on a turret, running (the goal record its start pushed).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Goal {
    /// its target, the event's contact (the record's +0x58): the turret's place in `Level::objects`
    object: usize,
    /// the turret's object's name (the log's, once the contact is gone)
    name: u32,
    /// the look's way (yaw, radians: the demo's, -z ahead): the view turning toward brain+0x488 at the sensor's rate
    view: f32,
    /// the priority it runs at, its event's (the personality entry's: 18.5)
    priority: f32,
}

/// What a character's AI holds of the world's turrets (#540): its kind-5 contacts, the EVT_TURRET in its event heap
/// and the ATTACK_GUARD it runs on one. Kept in its sensor (`brain::Sensor::turrets`) beside the kind-1 contacts, as
/// the game's contact map holds both: a sensor cleared (the controlled character's every frame, an ai-trigger's team
/// change, FUN_0004e030) drops these too.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TurretSense {
    /// its kind-5 entries, in the order they were made
    contacts: Vec<Contact>,
    /// EVT_TURRET in its heap (one at most, see the module notes): the turret it is about
    queued: Option<usize>,
    /// the goal, while it runs
    goal: Option<Goal>,
    /// the mode-change stamp (`Command::joined`) its heap and goal stack were last emptied at: a new one empties
    /// `queued` and `goal` (FUN_00018040's FUN_00039f00 / FUN_00055b50 / FUN_00015fe0)
    epoch: u64,
    /// the turret whose EVT_TURRET its personality last had no entry for, or whose goal last failed beyond its gun's
    /// reach: the post is made again every step (the refused event doesn't last), and the log says it and the refusal
    /// once, until a goal starts or a mode change
    unanswered: Option<usize>,
    /// whether the goal had the character's frame this step (`think` ran it; each step's `sense` clears it first): a
    /// goal over it (a call's, GOAL_ALERT's, a dodge's, a scripted one) takes the frame, and the watch rows show that
    /// one (`watch_target`)
    ran: bool,
}

impl TurretSense {
    /// Whether it holds nothing: no contact, no event, no goal.
    pub fn is_empty(&self) -> bool {
        self.contacts.is_empty() && self.queued.is_none() && self.goal.is_none()
    }

    /// Whether it has a turret contact: the contact map's count (+8) isn't 0 for its kind-5 entries alone, which
    /// keeps the alert state's 1 and 2 from going back to 0 (FUN_00047730, `Sensor::alert_step`).
    pub fn has_contacts(&self) -> bool {
        !self.contacts.is_empty()
    }

    /// Whether turret `object` is one of its contacts.
    fn knows(&self, object: usize) -> bool {
        self.contacts.iter().any(|c| c.object == object)
    }

    /// Whether one of its turret contacts counts as an enemy known: a kind-5 entry with its ray bit (bit 3), which
    /// keeps the contact walk from setting brain+0x3c4 bit 7 (FUN_000447b0: `bVar8` cleared for kind 5 with +0x80 bit
    /// 3), as a seen and identified character does.
    pub fn enemy_known(&self) -> bool {
        self.contacts.iter().any(|c| c.ray)
    }

    /// A new mode-change stamp `joined` empties the event heap and the goal stack (see `epoch`): true when there was
    /// something to drop.
    fn renew(&mut self, joined: u64) -> bool {
        if self.epoch == joined {
            return false;
        }
        self.epoch = joined;
        let had = self.queued.is_some() || self.goal.is_some();
        self.queued = None;
        self.goal = None;
        self.unanswered = None;
        had
    }
}

/// Whether `u` has turret `object` as a contact: FUN_000481c0's 1.15 for a known object (play_turret_ai.rs `in_reach`).
pub(super) fn knows(u: &Player, object: usize) -> bool {
    u.sensor.turrets.knows(object)
}

/// The priority ATTACK_GUARD on a turret runs at for `u`, if it runs: a hit's event is taken over it only from an
/// entry above it (play_squad_hit.rs `hit`; FUN_0003abe0 takes an event over the running goal's own only when it
/// ranks above it at its insertion).
pub(super) fn goal_priority(u: &Player) -> Option<f32> {
    u.sensor.turrets.goal.map(|g| g.priority)
}

/// Whether `u`'s AI holds a turret: a kind-5 contact, an EVT_TURRET queued or the goal (`TurretSense` not empty). A
/// brain's calm path runs the goals pushed over a goal (play_restart.rs: EVT_SHOT_AT's GOAL_DODGE, a hit reaction)
/// while it does, as its fight does over its attack goal (play_brain.rs `think`, #540's review): a near miss with a
/// turret its only enemy known posts EVT_SHOT_AT (play_brain.rs `attacked`), which its next step takes over the goal's
/// 18.5 (20.15). Never on a map without turrets, whose calm brains run no push.
pub(super) fn holds(u: &Player) -> bool {
    !u.sensor.turrets.is_empty()
}

/// A character that has no goals any more (#619: a test map NPC made a dummy, which never fires, a turret no exception):
/// the goal it ran ends where it stands. Its contacts and its queued EVT_TURRET stay (the sense step's, which a dummy
/// still runs), so the goal draws again from the event if the NPC is set to fight once more.
pub(super) fn let_go(u: &mut Player) {
    u.sensor.turrets.goal = None;
    u.sensor.turrets.ran = false;
}

/// The way the goal's look faces (yaw, radians), while it runs: where a goal pushed over it leaves the character
/// looking (its update, which turns the look, doesn't run under it).
pub(super) fn look(u: &Player) -> Option<f32> {
    u.sensor.turrets.goal.map(|g| g.view)
}

/// The goal for BF_ORDER_LOG=2's rows (play_orders.rs `watch`, in place of the mode's base goal): 14 while it has the
/// character's frame (`watch_target`).
pub(super) fn watch_goal(u: &Player) -> Option<(i64, &'static str)> {
    watch_target(u).map(|_| (goals::GOAL_ATTACK_GUARD, "ATTACK_GUARD"))
}

/// The turret the goal attacks while it has the character's frame (`TurretSense::ran`), its object's name, and how
/// far it is (m, from the character's root node to the turret's origin, the goal's own measure): BF_GOAL_WATCH's goal
/// and target (play_goals.rs `watch`) and BF_ORDER_LOG=2's goal (`watch_goal`). None while it doesn't run, or while a
/// goal over it has the frame.
pub(super) fn watch_target(u: &Player) -> Option<(u32, f32)> {
    let s = &u.sensor.turrets;
    let g = s.goal.filter(|_| s.ran)?;
    let c = s.contacts.iter().find(|c| c.object == g.object)?;
    Some((g.name, missile::root_point(u).distance(c.origin)))
}

/// The events `u`'s heap holds because of a turret, for a level script's filter to read (#568, play_event_filter.rs `heap`): EVT_TURRET
/// (95) at its entry's priority (`priority`, FUN_0003a990: 18.5 in every personality that has one) while it is queued, which
/// is while ATTACK_GUARD runs too, the goal's own event staying at the heap's front (FUN_0003abe0, #385; the pop takes it when
/// the goal ends, FUN_000230d0 at 0x379ae). A post the personality has no entry for is left out: the game queues it at 1e-7 and
/// the demo drops it (`think`). The queue the filters read (FUN_0001ba10) is the one the handler 0x3dce0 fills (FUN_000435f0 ->
/// FUN_0004dff0 -> the vtable +0x1c handler).
pub(super) fn held(u: &Player, priority: event_filter::Priorities) -> Vec<(i64, f32)> {
    let s = &u.sensor.turrets;
    match (s.goal, s.queued) {
        (Some(g), _) => vec![(EVT_TURRET, g.priority)],
        (None, Some(_)) => priority(EVT_TURRET).map(|p| (EVT_TURRET, p)).into_iter().collect(),
        _ => vec![],
    }
}

/// The priority a call for help has to beat for `u`'s brain (personality `personality`) because of a turret
/// (play_alarm.rs `run`'s `outrank`, play_brain.rs): the goal's while it runs, else EVT_TURRET's entry's while one
/// is queued (the goal machine takes the highest event: the calls' 14.3 and under wait, and the one-shot calls
/// are dropped), else 0.
pub(super) fn outrank(u: &Player, game: &Game, personality: u32) -> f32 {
    let s = &u.sensor.turrets;
    match (s.goal, s.queued) {
        (Some(g), _) => g.priority,
        (None, Some(_)) => game.personality_entry(personality, EVT_TURRET).map_or(0.0, |e| e.priority.max(0.0)),
        _ => 0.0,
    }
}

/// Whether the turret pass logs (BF_BRAIN_LOG or BF_SIGHT_LOG).
fn logs() -> bool {
    std::env::var("BF_BRAIN_LOG").is_ok() || std::env::var("BF_SIGHT_LOG").is_ok()
}

/// A character's name for the log: its brain's label (`label`, the caller's while the brain is taken out for its step;
/// else the one it holds), else its unit name.
fn name_of(m: &Player, label: Option<&str>) -> String {
    match (label, m.brain.as_ref()) {
        (Some(l), _) => format!("brain {l}"),
        (None, Some(b)) => format!("brain {}", b.label()),
        (None, None) => unit_name(m),
    }
}

/// The squad member's mode for the log (`label` None: an AI squad member with no brain, whose personality is its
/// mode's); nothing for a brain, whose personality is its own.
fn mode_note(m: &Player, label: Option<&str>) -> String {
    if label.is_none() { format!(", mode {}", m.command.mode.name()) } else { String::new() }
}

/// The turrets on the world's list this frame and the pair table's bits for them (see `TurretList`), after the
/// turrets' update (their AI's pair tests, their slew and pose). One dead (`Turret::alive`, `Arena::is_dead`) or
/// taken out of the world (`Arena::is_gone`) is off the list, as `Turrets::targets` has it.
fn list(turrets: Res<Turrets>, mut out: ResMut<TurretList>, query: Query<(&Turret, &TurretHinges, &Transform, &TurretAi)>) {
    out.turrets.clear();
    out.pairs.clear();
    let arena = world::arena();
    for (t, hinges, tr, ai) in &query {
        let gone = t.breakable.zip(arena.as_ref()).is_some_and(|(b, a)| a.is_dead(b) || a.is_gone(b));
        if !t.alive || gone {
            continue;
        }
        let origin = tr.translation;
        let centre = turrets.sphere(t, *hinges, tr).map_or(origin, |s| s.0);
        out.turrets.push(Listed { object: t.object, name: t.name, team: t.team, origin, centre });
        for (who, ray, muzzle) in ai.pair_bits() {
            out.pairs.insert((t.object, who), PairBits { ray, muzzle });
        }
    }
    out.turrets.sort_by_key(|t| t.object);
}

/// What the perception record (FUN_00043000 with kind 5) gives a character for a turret, from its eye `eye` looking
/// along `look` (unit), its sight distance `reach` (`Sensor::reach`), whether the turret is a contact or the
/// character alerted (`engaged`: FUN_000481c0's 1.15), its field of view `fov` (degrees either way; 0 all round) and
/// the pair's bits: (seen, ray, muzzle), the entry's bits 5, 3 and 4. [2] in reach: the eye under reach x the factor
/// x the turret's visibility (1) from its origin; [1] not refused: out of reach, or the origin within the fov (the
/// sensor's test refuses past it, as `Sensor::scan`'s); [4] and [5] the pair's bits, read in reach only.
fn record(eye: Vec3, look: Vec3, reach: f32, engaged: bool, fov: f32, origin: Vec3, pair: PairBits) -> (bool, bool, bool) {
    let to = origin - eye;
    let d = to.length();
    let in_reach = d < reach * if engaged { brain::ENGAGED } else { 1.0 };
    let in_fov = fov <= 0.0 || look.dot(to / d.max(1e-3)).clamp(-1.0, 1.0).acos().to_degrees() <= fov;
    let not_refused = !in_reach || in_fov;
    let (ray, muzzle) = (in_reach && pair.ray, in_reach && pair.muzzle);
    (not_refused && ray, ray, muzzle)
}

/// Whether a character whose root node is at `root` is within FUN_000435f0's range of a turret whose origin is at
/// `origin`: the squared distance under 2500 (strictly: at 50 m it is out, 0x43665's `2500.0 <= d²` branch).
pub(super) fn within(root: Vec3, origin: Vec3) -> bool {
    (origin - root).length_squared() < CONTACT_RANGE * CONTACT_RANGE
}

/// FUN_00044030, the sense step's turret pass, for the AI character `m` over the frame's list `list`, then the contact
/// walk's clock on its kind-5 entries (FUN_000447b0 -> FUN_00054950), for a frame of `dt` s. See the module notes.
/// Nothing at all when the list is empty and it holds nothing (a map without turrets). The log's clock is the
/// character's own, as the brains' and `think`'s.
pub(super) fn sense(m: &mut Player, list: &TurretList, dt: f32) {
    if list.turrets.is_empty() && m.sensor.turrets.is_empty() {
        return;
    }
    let log = logs();
    let now = m.sim_time;
    let who = if log { name_of(m, None) } else { String::new() };
    let mut s = std::mem::take(&mut m.sensor.turrets);
    // (the goal hasn't had this step's frame yet: `think` says when it does)
    s.ran = false;
    if s.renew(m.command.joined) && log {
        println!("t={now:.2} {who}: a mode change empties its goal stack and event heap (FUN_00018040): EVT_TURRET and ATTACK_GUARD dropped");
    }
    // (an entry whose turret has left the list: dead, or taken out of the world. An EVT_TURRET about it goes with it: the
    // goal it drew would find its target dead and no contact and fail at once, and the pop would take the event,
    // FUN_000230d0)
    s.contacts.retain(|c| {
        let on = list.turrets.iter().any(|t| t.object == c.object);
        if !on {
            let dropped = s.queued.take_if(|q| *q == c.object).is_some();
            if log {
                println!("t={now:.2} {who}: forgets turret h_{:08x} (its kind-5 contact): it has left the world (dead, or taken out){}", c.name,
                         if dropped { "; its EVT_TURRET dropped" } else { "" });
            }
        }
        on
    });
    let root = missile::root_point(m);
    let eye = m.position + Vec3::Y * (GROUND + m.height + AI_EYE);
    // (its look, as `Sensor::scan` takes it: along its aim while it fires, else the way it faces)
    let facing = Vec3::new(-m.yaw.sin(), 0.0, -m.yaw.cos());
    let look = m.ai_target.map(|t| t - eye).filter(|v| v.length_squared() > 1e-6).map_or(facing, |v| v.normalize());
    let reach = m.sensor.reach(ai_range(m));
    for t in &list.turrets {
        // (a team of -1, or past the table, is hostile to nobody)
        let hostile = u8::try_from(t.team).is_ok_and(|team| damage::hostile(m.team, team));
        if !hostile {
            // FUN_0003eee0 and FUN_0003d8e0: the contact forgotten, its events dropped
            if let Some(k) = s.contacts.iter().position(|c| c.object == t.object) {
                s.contacts.remove(k);
                let dropped = s.queued == Some(t.object);
                if dropped {
                    s.queued = None;
                }
                if log {
                    println!("t={now:.2} {who}: forgets turret h_{:08x} (its kind-5 contact): its team {} is no longer hostile to its {} (FUN_0003eee0){}", t.name,
                             t.team, m.team, if dropped { "; its EVT_TURRET dropped (FUN_0003d8e0)" } else { "" });
                }
            }
            continue;
        }
        if !within(root, t.origin) {
            continue;
        }
        let pair = list.pairs.get(&(t.object, m.who())).copied().unwrap_or_default();
        if !s.knows(t.object) && pair.ray {
            s.contacts.push(Contact::new(t));
            if log {
                println!("t={now:.2} {who}: takes turret h_{:08x} as a contact (kind 5, FUN_000435f0): {:.2} m from its root node to the turret's origin, the pair's ray clear",
                         t.name, root.distance(t.origin));
            }
        }
        let known = s.knows(t.object);
        let (seen, ray, line) = record(eye, look, reach, known || m.sensor.alerted(), m.sensor.fov, t.origin, pair);
        if let Some(c) = s.contacts.iter_mut().find(|c| c.object == t.object) {
            let was = (c.seen, c.ray, c.line);
            (c.seen, c.ray, c.line, c.origin, c.centre) = (seen, ray, line, t.origin, t.centre);
            if log && was != (seen, ray, line) {
                println!("t={now:.2} {who}: turret h_{:08x} {:.2} m off: seen {seen} (the field of view and the ray), ray {ray}, muzzle corridor {line}",
                         t.name, root.distance(t.origin));
            }
        }
        // [4]: allow_combat, and the post unless one is queued
        if ray {
            m.command.allow_combat();
            if s.queued.is_none() {
                s.queued = Some(t.object);
                // (the handler 0x3dce0 relays the message to the event-triggers listening to the character at its head, 0x3dd57-0x3dd80,
                // before the event is queued, whatever the personality does with it: #568)
                alarm::relay(m, EVT_TURRET);
                if log && s.unanswered != Some(t.object) {
                    println!("t={now:.2} {who}: posts EVT_TURRET (95) about turret h_{:08x}, {:.2} m off; allow_combat set (no timer), allow {:x}", t.name,
                             root.distance(t.origin), m.command.allow);
                }
            }
        }
    }
    // the clock (FUN_00054950): a living turret's entry unseen over FORGET s goes
    s.contacts.retain_mut(|c| {
        c.unseen = if c.seen { 0.0 } else { c.unseen + dt };
        let keep = c.unseen <= brain::FORGET;
        if !keep && log {
            println!("t={now:.2} {who}: forgets turret h_{:08x} (its kind-5 contact): unseen {:.1} s (FUN_00054950)", c.name, c.unseen);
        }
        keep
    });
    m.sensor.turrets = s;
}

/// What ATTACK_GUARD on a turret asks of its character this frame (`think`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Act {
    /// the goal began this frame: what ran before is given up (the brain's walks, its attack goal's approach)
    pub started: bool,
    /// the way its look faces (yaw, radians), which it turns its body and its gun to
    pub yaw: f32,
    /// the turret's sphere centre, when the attack check passes this frame: what it fires at
    pub fire: Option<Vec3>,
    /// the burst gate refused it this frame (#569: FUN_00024950, ATTACK_GUARD's 14 beyond 60 m in its timer branch), which
    /// lowered the gun: no raise after it (`squad_goal`)
    pub paused: bool,
}

/// One frame of the goal machine's part in EVT_TURRET for `m` (its personality `personality`; `squad_type` its
/// brain's +0x3c4 bit 8, a type with h_e78efbb2) and of the ATTACK_GUARD it draws: the goal's start when the event is
/// queued and the personality has an entry that draws it (FUN_0003b580, `EventEntry::draw`), its update while it runs
/// (FUN_00031b40: the look turned toward the turret, the attack check), its end. Some while the goal runs. `label`: the
/// brain's, for the log (None for an AI squad member with no brain); the log's clock is the character's.
pub(super) fn think(m: &mut Player, personality: u32, game: &Game, squad_type: bool, label: Option<&str>, dt: f32) -> Option<Act> {
    if m.sensor.turrets.is_empty() {
        return None;
    }
    let log = logs();
    let now = m.sim_time;
    let who = if log { name_of(m, label) } else { String::new() };
    let mut s = std::mem::take(&mut m.sensor.turrets);
    if s.renew(m.command.joined) && log {
        println!("t={now:.2} {who}: a mode change empties its goal stack and event heap (FUN_00018040): EVT_TURRET and ATTACK_GUARD dropped");
    }
    let mut started = false;
    if s.goal.is_none() {
        if let Some(object) = s.queued {
            let entry = game.personality_entry(personality, EVT_TURRET).filter(|e| e.priority > 0.0);
            let contact = s.contacts.iter().find(|c| c.object == object).copied();
            match (entry, contact) {
                (None, _) => {
                    // (no entry: FUN_0003dbb0 queues it at 1e-7 with the decay 1.0, gone at the next decay pass)
                    s.queued = None;
                    if log && s.unanswered.replace(object) != Some(object) {
                        println!("t={now:.2} {who}: EVT_TURRET about a turret has no entry in personality h_{personality:08x}{}: no goal", mode_note(m, label));
                    }
                }
                // (the goal's start finds no contact: its update fails at once and the pop takes the event)
                (Some(_), None) => s.queued = None,
                (Some(e), Some(c)) => {
                    let u = m.random(1_000_000) as f32 / 1_000_000.0;
                    let goal = e.draw(u, &[]);
                    let beyond = (!squad_type).then(|| vary::beyond_reach(m, c.origin)).flatten();
                    if goal != Some(goals::GOAL_ATTACK_GUARD) {
                        s.queued = None;
                        if log {
                            println!("t={now:.2} {who}: EVT_TURRET draws goal {goal:?} (personality h_{personality:08x}), which the demo doesn't run on a turret");
                        }
                    } else if let Some((apart, reach)) = beyond {
                        // (its start posts EVT_DEBUG1 and goes on; its update posts it again and fails, 0x31c05-0x31c17)
                        s.queued = None;
                        if log && s.unanswered.replace(object) != Some(object) {
                            println!("t={now:.2} {who}: ATTACK_GUARD on turret h_{:08x} fails: {apart:.1} m off, beyond its gun's reach {reach:.1} m (FUN_00023d00; \
                                      its EVT_DEBUG1 about a turret isn't modelled)", c.name);
                        }
                    } else {
                        s.goal = Some(Goal { object, name: c.name, view: m.yaw, priority: e.priority });
                        s.unanswered = None;
                        started = true;
                        if log {
                            println!("t={now:.2} {who}: GOAL_ATTACK_GUARD (14) on turret h_{:08x}, {:.2} m off (EVT_TURRET at priority {}, personality \
                                      h_{personality:08x}{})", c.name, missile::root_point(m).distance(c.origin), e.priority, mode_note(m, label));
                        }
                    }
                }
            }
        }
    }
    let act = s.goal.and_then(|g| {
        let c = s.contacts.iter().find(|c| c.object == g.object).copied();
        let why = match c {
            None => Some("its contact is gone (dead, out of the world, forgotten or on another side)".to_string()),
            Some(c) => (!squad_type).then(|| vary::beyond_reach(m, c.origin)).flatten()
                .map(|(apart, reach)| format!("{apart:.1} m off, beyond its gun's reach {reach:.1} m (FUN_00023d00)")),
        };
        if let Some(why) = why {
            if log {
                println!("t={now:.2} {who}: GOAL_ATTACK_GUARD on turret h_{:08x} ends: {why}", g.name);
            }
            return None;
        }
        Some((update(m, g, dt, c?), c?))
    });
    match act {
        Some((g, c)) => {
            s.goal = Some(g);
            s.ran = true;
            m.sensor.turrets = s;
            // (#569) the attack check in its order: its reasons 0, 4 and 5, then the burst gate (FUN_00024950, ATTACK_GUARD's
            // 14, the distance from its root node to the turret's origin: fires always within 60 m, the contacts being made
            // within 50 m), then its reasons 9 and 11
            let look = Vec3::new(-g.view.sin(), 0.0, -g.view.cos());
            let (mut fire, mut paused) = (None, false);
            if reaches_gate(&c, skills::holds_fire(m), m.command.may_fire()) {
                let name = name_of(m, label);
                if vary::fires(m, game, vary::Ask::goal(goals::GOAL_ATTACK_GUARD), c.origin, dt, &name) {
                    fire = past_gate(&c, look, m.position).then_some(c.centre);
                } else {
                    paused = true;
                }
            }
            Some(Act { started, yaw: g.view, fire, paused })
        }
        None => {
            // (the pop takes the front event when it is the goal's own, FUN_000230d0 at 0x379ae: an EVT_TURRET about
            // another turret, posted this step after the goal's turret left, stays to draw the goal next step)
            if let Some(g) = s.goal.take() {
                s.queued.take_if(|q| *q == g.object);
            }
            s.ran = false;
            m.sensor.turrets = s;
            None
        }
    }
}

/// ATTACK_GUARD's update on turret contact `c` (FUN_00031b40) for `m`, a frame of `dt` s: the look turned toward the
/// level line from its root node to the turret's origin at the sensor's view rate; its attack check at 34 degrees is
/// `think`'s (`reaches_gate`, the burst gate, `past_gate`). The goal as it stands after the frame.
fn update(m: &Player, mut g: Goal, dt: f32, c: Contact) -> Goal {
    let to = c.origin - missile::root_point(m);
    if to.xz().length_squared() > 1e-6 {
        let want = avoid::yaw_of(to.xz());
        let d = wrap_angle(want - g.view);
        let step = m.sensor.view_rate * dt;
        g.view = wrap_angle(g.view + d.clamp(-step, step));
    }
    g
}

/// The attack check (FUN_00024f80 at ATTACK_ANGLE) on turret contact `c` up to its burst gate, in its order: reason 0 the
/// skill's hold (`holds`), 4 the entry's muzzle bit, 5 allow_combat (`allowed`, `Command::may_fire`: the turret pass sets
/// it with the ray bit, so it fails only where a squad member's grant ran out after the pass, `Command::tick`, until the
/// next step's pass). Whether it gets as far as the gate (6, play_vary.rs `fires`, #569), which counts the fire timer only
/// then.
fn reaches_gate(c: &Contact, holds: bool, allowed: bool) -> bool {
    !holds && c.line && allowed
}

/// The attack check past its burst gate: reason 9 its bits 5 and 3 (seen and the ray), 11 the turret's sphere centre within
/// ATTACK_ANGLE of the look `look` from `at` (FUN_0004dc10, level). The gun (7) is the step's; reason 10's distance is a
/// blast weapon's (`missile::lob_holds`).
fn past_gate(c: &Contact, look: Vec3, at: Vec3) -> bool {
    c.seen && c.ray && vary::within(look, at, c.centre, ATTACK_ANGLE)
}

/// ATTACK_GUARD on a turret for an AI squad member with no brain or a following brain unit (`squad_ai`'s
/// characters), personality `personality`: the goal's frame (`think`) played as the squad's AI plays its own
/// (play_orders.rs `guard`, play.rs `squad_ai`): a dodge asked of it played first (none in Stand Ground, as `guard`
/// drops them), else it stands, faces and looks the look's way with the gun up (the attack check raises it before
/// its reasons 4 to 11, 0x2509c: `hold_up`; not while its skill holds fire, reason 0, which refuses before the
/// raise, 0x2507a, nor after the burst gate's refusal, which lowers it), and fires at the turret when the check passes
/// (`ai_fire`: the target's point, at the gun's cadence: the gate lets ATTACK_GUARD fire always within 60 m, #569).
/// True while the goal runs. `label`: a following brain unit's, for the log.
pub(super) fn squad_goal(m: &mut Player, personality: u32, game: &Game, label: Option<&str>, dt: f32) -> bool {
    let squad_type = game.character_type(m.kind).is_some_and(|t| t.player_type);
    let Some(act) = think(m, personality, game, squad_type, label, dt) else { return false };
    m.jump_pressed = false;
    m.dodge_pressed = false;
    m.dodge_side = None;
    if m.command.mode == brain::Mode::Guard {
        m.dodge_request = None;
    }
    if let Some(left) = m.dodge_request.take() {
        m.dodge_pressed = true;
        m.dodge_side = Some(left);
        m.move_input = Vec2::new(if left { -1.0 } else { 1.0 }, 0.0);
        m.crouch_wanted = false;
        return true;
    }
    m.move_input = Vec2::ZERO;
    m.sprint = false;
    m.walk = false;
    m.router.asked = 1;
    m.router.avoid.stand();
    m.cam_yaw = act.yaw;
    m.cam_pitch = 0.0;
    m.face_yaw = Some(act.yaw);
    m.aim = true;
    // (not after the burst gate's refusal, which lowered the gun: FUN_00024950 comes after the raise, #569)
    if act.fire.is_none() && !act.paused && !skills::holds_fire(m) {
        hold_up(m);
    }
    ai_fire(m, act.fire);
    m.switch_pressed = false;
    m.reload_pressed = false;
    m.throw_held = false;
    m.next_surface = false;
    true
}

/// BF_TEST_TURRET_SIDE's entries: at sim time `at` (the controlled character's), the turret named `name` (its object's
/// name) is given team `team`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SideSet {
    at: f32,
    name: u32,
    team: i64,
}

/// BF_TEST_TURRET_SIDE=<s>,<turret>,<team>[;...]: its entries, and those that don't parse (the hook says them and
/// leaves them out; an empty one, a trailing `;`'s, is nothing). The turret by its object's name: `h_` and its hash in
/// hex, the hash alone, or a name to hash; the team a whole number (-1: hostile to nobody).
fn parse_side(v: &str) -> (Vec<SideSet>, Vec<&str>) {
    let entry = |e: &str| {
        let f: Vec<&str> = e.split(',').map(str::trim).collect();
        if f.len() != 3 {
            return None;
        }
        let at = f[0].parse().ok()?;
        let n = f[1].trim_start_matches("h_");
        let name = if n.len() == 8 && n.chars().all(|c| c.is_ascii_hexdigit()) { u32::from_str_radix(n, 16).ok()? } else { bf_viewer::bf::hash::h(f[1]) };
        Some(SideSet { at, name, team: f[2].parse().ok()? })
    };
    let (mut sets, mut bad) = (vec![], vec![]);
    for e in v.split(';').map(str::trim).filter(|e| !e.is_empty()) {
        match entry(e) {
            Some(s) => sets.push(s),
            None => bad.push(e),
        }
    }
    (sets, bad)
}

/// The BF_TEST_TURRET_SIDE hook (see `parse_side`): each entry once, when its time has come, before the take-over and
/// the turrets' AI read the team this frame (the takes' trainer poke of turret+0x1c0). Its own name: #478's
/// BF_TEST_TURRET_TEAM=<team> is the team a turret is put on as the player takes it (play_turret_hud.rs `test_team`).
fn test_side(player: Res<Player>, mut list: Query<&mut Turret>, mut sets: Local<Option<Vec<(SideSet, bool)>>>) {
    let sets = sets.get_or_insert_with(|| {
        let Ok(v) = std::env::var("BF_TEST_TURRET_SIDE") else { return vec![] };
        let (sets, bad) = parse_side(&v);
        for e in bad {
            println!("BF_TEST_TURRET_SIDE: \"{e}\" isn't <s>,<turret>,<team> (a time, a turret's name or h_ and its hash, a whole team number): left out");
        }
        sets.into_iter().map(|s| (s, false)).collect()
    });
    for (set, done) in sets.iter_mut().filter(|(s, done)| !done && player.sim_time >= s.at) {
        *done = true;
        let mut found = false;
        for mut t in list.iter_mut().filter(|t| t.name == set.name) {
            println!("t={:.2} BF_TEST_TURRET_SIDE: turret h_{:08x} team {} -> {}", player.sim_time, t.name, t.team, set.team);
            t.team = set.team;
            found = true;
        }
        if !found {
            println!("t={:.2} BF_TEST_TURRET_SIDE: no turret named h_{:08x}", player.sim_time, set.name);
        }
    }
}

/// The turret list after the turrets' update, in their schedule (`TurretUpdate`), in every state (on leaving a map the
/// list empties with its turrets: the next one's first frame reads no stale turret); the side hook before the take-over.
pub fn plugin(app: &mut App) {
    app.init_resource::<TurretList>()
        .add_systems(TurretUpdate, (list.after(turrets::pose_turrets), test_side.before(super::turret_control::control).run_if(in_state(AppState::Playing))));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FUN_000435f0's range is the squared 3D distance under 2500: 49.99 m is in, 50 m and over out. take24: Brutus
    /// switched in the row his root point was 49.6 m from the turret's origin, after 50.1 m.
    #[test]
    fn the_range_is_50_m_strictly() {
        let origin = Vec3::new(42.208, 50.760, -58.899);
        let at = |d: f32| origin + Vec3::new(-d * 0.95, -d * (1.0 - 0.95f32 * 0.95).sqrt(), 0.0);
        assert!(within(at(49.99), origin));
        assert!(!within(at(50.0 + 1e-3), origin));
        assert!(!within(at(50.1), origin) && within(at(49.6), origin));
    }

    /// The record: [4] and [5] are the pair's bits in reach only; seen needs the field of view too, and the reach takes
    /// the 1.15 of a contact (80 m x 1.15 reaches 92 m).
    #[test]
    fn the_record_reads_the_pair_in_reach() {
        let eye = Vec3::ZERO;
        let ahead = Vec3::NEG_Z;
        let both = PairBits { ray: true, muzzle: true };
        assert_eq!(record(eye, ahead, 80.0, true, 90.0, Vec3::new(0.0, 0.0, -45.0), both), (true, true, true));
        // (behind it: not seen, but the ray and the muzzle bit still read: the post needs no field of view)
        assert_eq!(record(eye, ahead, 80.0, true, 90.0, Vec3::new(0.0, 0.0, 45.0), both), (false, true, true));
        // (out of reach: nothing; 85 m is in reach only as a contact's 92)
        assert_eq!(record(eye, ahead, 80.0, false, 90.0, Vec3::new(0.0, 0.0, -85.0), both), (false, false, false));
        assert_eq!(record(eye, ahead, 80.0, true, 90.0, Vec3::new(0.0, 0.0, -85.0), both), (true, true, true));
        // (a blocked ray: none of it; a clear ray with a blocked corridor: seen, not the muzzle bit)
        assert_eq!(record(eye, ahead, 80.0, true, 90.0, Vec3::new(0.0, 0.0, -45.0), PairBits::default()), (false, false, false));
        assert_eq!(record(eye, ahead, 80.0, true, 90.0, Vec3::new(0.0, 0.0, -45.0), PairBits { ray: true, muzzle: false }), (true, true, false));
        // (a fov of 0: all round)
        assert_eq!(record(eye, ahead, 80.0, true, 0.0, Vec3::new(0.0, 0.0, 45.0), both).0, true);
    }

    /// The attack check on a turret: every refusal in turn, the ones before the burst gate (`reaches_gate`: 0, 4, 5) and the
    /// ones after it (`past_gate`: 9, and the turret within 34 degrees of the look, 11).
    #[test]
    fn the_attack_check_on_a_turret() {
        let c = Contact { object: 1, name: 0, origin: Vec3::new(0.0, 5.0, -40.0), centre: Vec3::new(0.0, 6.0, -40.0), seen: true, ray: true, line: true, unseen: 0.0 };
        let look = Vec3::NEG_Z;
        assert!(reaches_gate(&c, false, true) && past_gate(&c, look, Vec3::ZERO));
        assert!(!reaches_gate(&c, true, true), "reason 0: the skill holds fire");
        assert!(!reaches_gate(&Contact { line: false, ..c }, false, true), "reason 4: the muzzle corridor");
        assert!(!reaches_gate(&c, false, false), "reason 5: allow_combat");
        assert!(reaches_gate(&Contact { seen: false, ..c }, false, true), "reason 9 comes after the gate");
        assert!(!past_gate(&Contact { seen: false, ..c }, look, Vec3::ZERO), "reason 9: not seen");
        // (reason 11: 30 degrees off is in, 40 out)
        let turned = |deg: f32| Vec3::new(-deg.to_radians().sin(), 0.0, -deg.to_radians().cos());
        assert!(past_gate(&c, turned(30.0), Vec3::ZERO));
        assert!(!past_gate(&c, turned(40.0), Vec3::ZERO));
    }

    /// A mode change (a new `Command::joined`) drops the queued event and the goal, and the note of a refused post; the
    /// contacts stay.
    #[test]
    fn a_mode_change_empties_the_heap_and_the_stack() {
        let c = Contact { object: 3, name: 0, origin: Vec3::ZERO, centre: Vec3::ZERO, seen: true, ray: true, line: true, unseen: 0.0 };
        let mut s = TurretSense { contacts: vec![c], queued: Some(3), goal: Some(Goal { object: 3, name: 0, view: 0.0, priority: 18.5 }), epoch: 4,
                                  unanswered: Some(3), ran: false };
        assert!(!s.renew(4));
        assert!(s.renew(5));
        assert_eq!((s.queued, s.goal, s.unanswered, s.contacts.len()), (None, None, None, 1));
        assert!(s.enemy_known());
    }

    /// #568: the post relays EVT_TURRET to the event-triggers listening to the character, once (no second post while one is
    /// queued), and the heap a script's filter reads holds it at its entry's priority while it is queued or its goal runs
    /// (a priority table of the test's own: 95 at 18.5, EVT_ENEMY_SEEN 4 at 18, EVT_BASE 3 at 1), with no entry it holds
    /// none, and after the contact is forgotten the heap is back to the base goal's.
    #[test]
    fn the_post_is_relayed_and_held_in_the_heap() {
        let dt = 1.0 / 15.0;
        let table = |e: i64| match e {
            3 => Some(1.0),
            4 => Some(18.0),
            95 => Some(18.5),
            _ => None,
        };
        let none = |e: i64| table(e).filter(|_| e != 95);
        let mut m = Player::new(3);
        m.team = 1;
        let origin = Vec3::new(0.0, GROUND, -10.0);
        let mut list = TurretList::default();
        list.turrets.push(Listed { object: 4, name: 0xe6c3_2f56, team: 0, origin, centre: origin + Vec3::Y });
        list.pairs.insert((4, m.who()), PairBits { ray: true, muzzle: true });
        assert_eq!(event_filter::heap(&m, &table).front(), Some(1.0), "before the post: the base goal's");
        sense(&mut m, &list, dt);
        assert_eq!(alarm::take_relayed(&mut m), vec![EVT_TURRET], "the handler relays the post");
        let h = event_filter::heap(&m, &table);
        assert!(h.holds(EVT_TURRET) && h.front() == Some(18.5), "queued: 95 at 18.5 is the front");
        assert!(!event_filter::heap(&m, &none).holds(EVT_TURRET), "a personality with no entry holds none");
        sense(&mut m, &list, dt);
        assert!(alarm::take_relayed(&mut m).is_empty(), "one is queued: no second post, no second relay");
        // (the goal running: its event stays at the front)
        m.sensor.turrets.goal = Some(Goal { object: 4, name: 0, view: 0.0, priority: 18.5 });
        assert_eq!(event_filter::heap(&m, &table).front(), Some(18.5));
        // (the turret leaves the world: `sense` drops the contact and the event; the goal goes at `think`'s next step, and the test clears it by hand)
        list.turrets.clear();
        sense(&mut m, &list, dt);
        m.sensor.turrets.goal = None;
        let h = event_filter::heap(&m, &table);
        assert!(!h.holds(EVT_TURRET) && h.front() == Some(1.0), "back to the base goal's");
    }

    /// The hook's entries: by `h_` and the hash, the hash alone or a name; a short entry, or one whose time or team isn't
    /// a number (#478's `<team>` alone among them), is left out and returned to be said; an empty one is nothing.
    #[test]
    fn the_side_hook_parses() {
        let (sets, bad) = parse_side("10,h_e6c32f56,0; 12.5,E6C32F56,1;3,x;");
        assert_eq!(sets, vec![SideSet { at: 10.0, name: 0xe6c3_2f56, team: 0 }, SideSet { at: 12.5, name: 0xe6c3_2f56, team: 1 }]);
        assert_eq!(bad, vec!["3,x"]);
        assert_eq!(parse_side("1,turret,-1").0[0].name, bf_viewer::bf::hash::h("turret"));
        assert_eq!(parse_side("0"), (vec![], vec!["0"]));
        assert_eq!(parse_side("a,h_e6c32f56,0; 1,h_e6c32f56,one").1, vec!["a,h_e6c32f56,0", "1,h_e6c32f56,one"]);
    }
}
