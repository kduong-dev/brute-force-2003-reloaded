//! The world's pair table for a deathmatch's bots (#928, the reduced #564; todo/868-target-keep/leads.md §1.4,
//! §4.1; viewer/docs/brain/pair-table.md). The game doesn't cast a brain's sight ray, or test its muzzle
//! corridor, at each sense step: the sense step reads two bits a world table keeps for each pair of objects
//! (FUN_00043000 reads them through FUN_000572a0 at 0x430a0, casts nothing, and writes the contact entry's
//! +0x80 bits at 0x430f2-0x43131), and the table renews an entry only when its own schedule tests it
//! (FUN_00057a30, once a world update at 0xd9b37, before the brains run at 0xd9b4f). Reloaded's sensor cast
//! both every frame for every contact (play_brain.rs `Sensor::scan`, `Sensor::lines`), so a muzzle corridor
//! that flickers with the geometry swapped a bot's target every frame (#868). Here a deathmatch bot's sensor
//! reads this table instead (`Brain::is_bot`, play_brain.rs `sense`); every other character keeps its casts
//! of every frame, so the campaign, the squad's AI and a squad deathmatch's bot squads are as they were
//! (#564 would put them on it too).
//!
//!  - **The entries** (the 0x1c-byte records at world+0x1f8's +4..+8): one for each pair of characters in
//!    the world hostile to each other (FUN_00056f50: both have a sensor, both alive, the team taken by the
//!    other's sensor: `damage::hostile`), **with a bot at one end or both** (the gate). Each holds the ray
//!    bit (entry+0x14 bit 0), the two direction bits (bit 1 the first's muzzle line to the second, bit 2
//!    the second's to the first) and the time to its next test (+0x18). The game keeps them sorted by the
//!    two objects' +4, the lower first (FUN_00056d50's key, FUN_000581f0's lower bound, FUN_00057d20's
//!    insert), and an object's +4 is its name's hash (FUN_000da6f0 finds a level object by its name hash
//!    on it, code-map/cutscenes.md; FUN_000da8f0 names an object's follow camera `follow_cam_%X` of the
//!    object's +4 and gives the camera that name's hash, FUN_002383b0, as its own +4, code-map/camera.md; a
//!    sound-trigger's is its name's, code-map/sound.md), so the table is in the order of the names' hashes.
//!    **Reloaded's own:** the id is the order a character's life came into the table (`Object::id`: the
//!    player, then the bots in slot order at the match's start, a respawn after them all), the deathmatch
//!    characters' names not being read (nor whether a respawn keeps its name, and so its place). The order
//!    decides which due entries a pass tests first when more than PER_PASS are due (the cursor's walk), each
//!    tested entry's place n in its pass and so its stagger (rand x n x 0.0867 s, below), and which entry the
//!    soonest-entry rule takes on a tie.
//!  - **A character comes into the world** (the match's start, a respawn: FUN_0008ada0 adds the new
//!    character's pairs at 0x8aebd, and FUN_0008b300 at 0x8b3e5, before its brain's set-up at 0x8aecf):
//!    FUN_00056fe0 inserts a pair with each character already there (`sync`). A new entry is untested,
//!    its bits clear (FUN_00056d50), and first due after FUN_00057890's interval for the pair as it stands
//!    then plus rand x count x 0.0867 s, count the inserts since the last pass (FUN_00056e40,
//!    0x56ea6-0x56ef7; the table's +0x1c, zeroed at each pass's top). A respawned bot's brain is new (alert
//!    0, no target: inferred, the brain object being there at the insert, as FUN_0008ada0 reads it right
//!    after at 0x8aecf; with none FUN_00057890 would give 5.0 s, 0x57950-0x579f1), so its pairs are first
//!    due 1.5 s on against a calm foe and 0.5333 s against an alerted one, plus the stagger: **a respawned
//!    bot sees nobody, and nobody sees it, for about 0.5 to 2 s**, unless the soonest-entry rule below
//!    tests a pair sooner (mp1's seven bots: a respawn's pairs first tested 0.47 to 2.4 s after it, the
//!    median 1.47 s; viewer/docs/brain/pair-table.md).
//!  - **A character dies or leaves the world**: FUN_00157260 (the dead bit set) takes its entries out
//!    (FUN_00057140) and asks FUN_00056fe0 for them again, which finds none in a deathmatch: FUN_00056f50
//!    refuses a pair of a living character and a dead one when the living one's squad has a member in a
//!    player slot (0x56f76-0x56f8e: FUN_00112770 -> FUN_0005c0a0), and every deathmatch character is a
//!    player in a slot, a bot too in Reloaded (play_slots.rs). So the body keeps no pair. Reloaded takes
//!    them out at the next frame's `sync`, before any pass (no pass runs between the two).
//!  - **The pass** (FUN_00057a30) runs on 30 Hz ticks (`shots::TICK`: two in a captured frame of 1/15 s,
//!    one in every other frame live at 60 fps), with the tick's time as its dt: dt comes off every entry;
//!    from the cursor (+0x20, back to 0 when the table has shrunk below it) round the table, at most
//!    PER_PASS entries due (time at or under 0) are tested, each rescheduled at FUN_00057890's interval
//!    plus rand x n x 0.0867 s (n the number tested so far in the pass, from 1), the cursor left after the
//!    last one tested; **a pass that found nothing due tests the entry with the least time left**
//!    (0x57c81-0x57d11), rescheduled at the interval plus rand x 0.0867 s. So every pass tests one entry
//!    at least. With every entry new at a match's start, nothing is due for 1.5 s, and the first tests
//!    come one a pass (30 a second) in the order of the entries' time left: **the bots' first sightings
//!    spread over the match's first second or so** (the last of 28 entries up to 1.5 + 28 x 0.0867 =
//!    3.9 s, should the rule not reach it first; mp1's seven bots: 16 of the 28 pairs first tested within
//!    1 s, the last at 3.67 s).
//!  - **The interval** (FUN_00057890, read at the test, so from the targets and alert states the brains
//!    left last frame), for two characters in the game's order: either brain dormant (FUN_00112a20) 4.0,
//!    returned as it is (0x57a03); either dead or without a brain 5.0; neither alerted (brain+0x770 at or
//!    under 0) 1.5; either one's target the other (FUN_00049ca0) 0.0833; else 0.5333; all but the 4.0 times
//!    the world's load factor L, which is 1 in multiplayer (world+0xc58 is 0 there: FUN_000d9090 at
//!    0xd90a6-0xd90b4), where the bots play. No brain of Reloaded's is dormant, and the table holds the
//!    living alone, so the first two never come. **Reloaded's own:** the player counts as a brain that is
//!    never alerted and has no target (its sensor is cleared every frame, play.rs `update_player`), so its
//!    pairs with a bot run at 1.5 s while the bot is calm, 0.0833 s while the bot's target is the player and
//!    0.5333 s otherwise. The game's player has a brain (FUN_0008ada0 -> FUN_00017b60) whose state in a fight
//!    isn't traced: a brain that is off runs the off-update (its vtable +8, 0x1a220, from FUN_000d9770 at
//!    0xd97e1), whose alert step (FUN_00047730 at 0x1a305, on brain+0x770: 0x1a2fd) runs for a living
//!    character (0x1a254) with an own world point (char+0x24c, 0x1a25e), a squad brain (+0x3c4 bit 8,
//!    0x1a26c-0x1a275: every deathmatch type is a squad type) and a human player driving it (FUN_00112800,
//!    0x1a27b-0x1a284); so the player may be alerted, and its pairs with calm bots would then run at 0.5333 s.
//!    A brainless character (the squad's AI, a test map NPC) counts as one with its sensor's alert state.
//!  - **The test** (FUN_000577c0): FUN_00057610 each way (the watcher knows the other: a contact; it isn't
//!    refused: FUN_0004d140, in its field of view or out of its reach; it has it in reach: its sight
//!    distance x FUN_000481c0 x the other's visibility), and the ray is cast (FUN_00057730) when either
//!    knows the other or isn't refused **and** either has the other in reach: between the two characters'
//!    points (FUN_0004cfd0 between the FUN_0004cea0 points: `brain::line_of_sight` from the first's
//!    `Seen::head` to the second's). Clear, FUN_00057570 sets both direction bits from the two muzzle
//!    corridors (FUN_00057360, `brain::muzzle_line`, each character the shooter in turn); blocked, the
//!    direction bits keep the values they had. (Both are cleared for two of one squad, FUN_0005beb0: a
//!    hostile pair never is one.)
//!  - **The reading** (FUN_00043000, play_brain.rs `Sensor::scan_by`, `Sensor::lines_by`): a bot sees a
//!    hostile in reach, in its field of view and with the pair's ray bit set; its contact's ray bit (bit 3)
//!    is the pair's in reach, its muzzle bit (bit 4) its own direction's in reach, both clear out of reach.
//!    So a contact's bits, and the target pick that reads them (`pick`, the game's chain since #547),
//!    change only on a frame where the pair was tested or the contact went in or out of reach; the threat
//!    order a squad type picks by (`cover::threat`'s bands and its x1.5 for a contact whose target is the
//!    bot) changes with no test, as in the game, the contacts' targets read as they stand when the bot's
//!    brain runs: the brains before it in the frame's loop have picked, those after it not yet (#868,
//!    play_cover.rs `retarget`; FUN_000d9770 runs the brains one after another).
//!  - **Out of turn** (#951, Reloaded's own: `out_of_turn`, `cast_now`), at the frame's start. A bot that was hurt has its pair with whoever hurt it
//!    cast then (play_brain.rs `hit_by`), so that its sense step reads where the two stand now: the pair of a calm bot can be 1.93 s from its
//!    next test. Not with its own target, whose pair is tested every 0.0833 s as it is. And a bot with no target has its pair cast every frame with
//!    each contact it has to see for a while before it takes him (`Contact::must_see`), or whose hit waits for its target pick (`Contact::hit`): at
//!    0.5333 s between two tests one clear one would stand for longer than that. The game casts a pair out of turn where a brain is handed a contact,
//!    FUN_0004a860's scripted branch, which makes a contact of a goal's character, puts the pair in the table (FUN_00056e20 at 0x4a961) and casts it
//!    (FUN_000571e0 at 0x4a979, FUN_00057730 at 0x4a98b), asking neither its reach nor its field of view; and with its target, as
//!    GOAL_ATTACK_COVER settles at its point (FUN_0002fd40's state 1, 0x3002d and 0x3003b). The entry keeps its time and the pass its draws, so a
//!    match in which nobody is hurt goes as it did.
//!
//! **Reloaded's own:** the objects' ids, by the order the characters came in where the game's key is their
//! name hash, and so the entries' order (above); the player as a calm brain with no target (above); the
//! table's random stream (`TABLE_SEED`: the game's is the one LCG every system shares, 0x46cfd8); its clock
//! (30 Hz ticks of `shots::TICK`, where the game's pass takes the world update's own dt); a frame's two
//! passes read the same positions and brain states (one capture frame is two game frames); the casts at a
//! respawn's frame see the new character where `play_bots::respawn_on` put it.
//! **Not modelled:** the other writers of an entry: GOAL_ATTACK_COVER casts its target's pair as it
//! settles at its point (FUN_0002fd40's state 1, a single update: FUN_000571e0 at 0x3002d,
//! FUN_00057730 at 0x3003b), GOAL_HIDE's dash end (FUN_00057280 at 0x2bc31) and FUN_0004a860's
//! scripted branch itself; a team change's
//! rebuild (FUN_0004e030, which no deathmatch has); the turrets (their pairs are play_turret_ai.rs's, a
//! table for each turret) and the pairs of two characters neither a bot (#564).
//!
//! Test hooks: `BF_PAIR_LOG=1` logs each test (the pair, why it was tested, what it cast, the bits, the
//! interval and the next time), each cast out of turn, each character coming into or leaving the table, and the table's size
//! once a second (`pairs:` lines on the player's clock). The brain log's `muzzle corridor to ...` lines
//! (BF_BRAIN_LOG) for a bot come with the tests that changed its bit.

use super::brain::{self, Gun, Muzzle};
use super::*;

/// FUN_00057890's interval for two characters while either one's target is the other (s: [0x3a5428],
/// 0x3daaaaab, one twelfth; times the load factor L, 1 in multiplayer).
const INTERVAL_TARGET: f32 = f32::from_bits(0x3DAA_AAAB);
/// Its interval for two characters while one is alerted and neither targets the other, and for a pair that
/// isn't two characters (s: [0x3a542c], 0x3f088889).
const INTERVAL_ALERTED: f32 = f32::from_bits(0x3F08_8889);
/// Its interval for two characters neither of which is alerted (brain+0x770 at or under 0), whatever
/// their targets (s: [0x3a5430], 0x3fc00001, a hair over 1.5; tested before the targets, 0x5799a-0x579a3).
const INTERVAL_CALM: f32 = f32::from_bits(0x3FC0_0001);
/// The world's load factor L the intervals are multiplied by: 1.7 over 0.9 of world+0xc58, 1.3 over 0.5,
/// else 1. The bots play in multiplayer alone, where FUN_000d9090 zeroes world+0xc58 (0xd90a6-0xd90b4).
const LOAD: f32 = 1.0;
/// The table's random stream's seed (FUN_00056e40's and FUN_00057a30's draws are the game's one LCG,
/// 0x46cfd8, which every system shares: Reloaded's table has a stream of its own, the same every run, as
/// the turrets' tables have theirs, play_turret_ai.rs `TurretAi::seed`). Reloaded's own: the world
/// table's offset in the world, 0x1f8.
const TABLE_SEED: u32 = 0x1F8;
/// The most due entries one pass tests (FUN_00057a30's `iVar9 < 5`), the turrets' table's cap too.
const PER_PASS: usize = super::turret_ai::PAIRS_PER_UPDATE;
/// The stagger's step (s: [0x3a5434], 0x3db17e4b, 0.0866667): an entry tested n-th in a pass is
/// rescheduled at the interval plus rand x n x this, a new one at the interval plus rand x count x this.
const STAGGER: f32 = super::turret_ai::PAIR_STAGGER;
/// How often (s, on the player's clock) BF_PAIR_LOG prints the table's size.
const SIZE_EVERY: f32 = 1.0;

/// A character in the table's world (an object FUN_00056fe0 pairs): who, and the id its pairs are
/// ordered by, the lower first. **Reloaded's own:** the id is the order its life came into the table;
/// the game's key is the object's +4, its name's hash, which FUN_00056d50 compares (the module notes:
/// what the order decides). One life is one object: a respawned character comes in again with a new id,
/// after all the others, as the game makes a new character (FUN_0008b300).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Object {
    who: Who,
    id: u32,
}

/// One entry of the table (the 0x1c-byte record FUN_00056e40 inserts and FUN_00057a30 renews).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Entry {
    /// the pair: `a` the one of the lower id (entry+8; in the game the lower +4, its name hash), `b` the other
    /// (entry+0x10)
    a: Object,
    b: Object,
    /// entry+0x14 bit 0: the sight ray between the two was clear when it was last cast (FUN_00057730).
    /// A new entry has none (FUN_00056d50 clears the bits)
    ray: bool,
    /// bit 1: `a`'s muzzle line to `b` (FUN_00057360 with `a` the shooter) as the last test with its ray
    /// clear found it (FUN_00057570), with how it came to for the logs; None while no test has set it (the
    /// bit 0: a blocked line)
    ab: Option<Muzzle>,
    /// bit 2: `b`'s muzzle line to `a`
    ba: Option<Muzzle>,
    /// entry+0x18: the seconds to its next test
    due: f32,
}

impl Entry {
    /// Whether `who` is one end of the entry.
    fn has(&self, who: Who) -> bool {
        self.a.who == who || self.b.who == who
    }

    /// The ray bit and `me`'s own direction bit toward the other end (FUN_000572a0's out[0] and out[1]: bit 1
    /// when `me` is the entry's first, else bit 2).
    fn bits_of(&self, me: Who) -> (bool, Option<Muzzle>) {
        (self.ray, if self.a.who == me { self.ab } else { self.ba })
    }
}

/// What the table reads of one character of the frame (`World`): who, whether it is in the world and
/// alive, whether it is a deathmatch bot (the gate), its side, its brain's alert state (set or not) and
/// its target, whom its pair is cast with out of turn (a bot's alone, `out_of_turn`, #951), and its name for the log.
#[derive(Clone, Debug)]
struct Facts {
    who: Who,
    alive: bool,
    bot: bool,
    team: u8,
    alerted: bool,
    target: Option<Who>,
    casts: Vec<(Who, &'static str)>,
    name: String,
}

impl Facts {
    /// The facts of `u`, the controlled character when `controlled`: in the world and alive (`in_world`),
    /// its brain a bot's (`is_bot`), its sensor's alert state (brain+0x770; the player's is 0, its sensor being
    /// cleared every frame: Reloaded's own, the module notes' "the player counts as a brain") and its brain's
    /// target (`brain::target`; none without a brain); named by its brain's label, else "you (...)" or its own
    /// name.
    fn of(u: &Player, controlled: bool) -> Facts {
        let name = match u.brain.as_ref() {
            Some(b) => b.label().to_string(),
            None if controlled => format!("you ({})", unit_name(u)),
            None => unit_name(u),
        };
        Facts { who: u.who(), alive: in_world(u), bot: is_bot(u), team: u.team, alerted: u.sensor.alerted(), target: brain::target(u),
                casts: out_of_turn(u), name }
    }
}

/// Whom bot `u`'s pair is cast with out of turn this frame, and what `u` is to him then, for the log (#951; the module notes' "Out of turn"): whoever
/// hurt it since the last frame (`Brain::hurt_by`) but its own target, whose pair is tested every INTERVAL_TARGET as it is; and, while it has no
/// target, each contact it has to see for a while before its pick takes him, or whose hit waits for that pick (`Sensor::must_see`). Nobody for any
/// other character.
fn out_of_turn(u: &Player) -> Vec<(Who, &'static str)> {
    let Some(b) = u.brain.as_ref() else { return vec![] };
    let hurt = b.hurt_by().iter().filter(|&&w| brain::target(u) != Some(w)).map(|&w| (w, "hurt by"));
    let see = u.sensor.must_see().filter(|w| brain::target(u).is_none() && !b.hurt_by().contains(w)).map(|w| (w, "till it sees"));
    hurt.chain(see).collect()
}

/// Whether `u` is in the world and alive: not dead, not out of the world yet (`Player::absent`), not the map
/// editor's stand-in for the controlled character.
fn in_world(u: &Player) -> bool {
    !u.dead && !u.absent && !u.stand_in
}

/// Whether `u`'s brain is a deathmatch bot's (`Brain::is_bot`, the gate).
fn is_bot(u: &Player) -> bool {
    u.brain.as_ref().is_some_and(|b| b.is_bot())
}

/// FUN_00057890's interval for the pair `a` and `b` (two living characters, each with a brain or standing
/// in for one: see the module notes), and which case gave it, for the log. All three cases are times L
/// (`LOAD`); the dormant 4.0, which isn't, never comes here.
fn interval(a: &Facts, b: &Facts) -> (f32, &'static str) {
    if !a.alerted && !b.alerted {
        return (INTERVAL_CALM * LOAD, "neither alerted");
    }
    if a.target == Some(b.who) || b.target == Some(a.who) {
        return (INTERVAL_TARGET * LOAD, "a target between them");
    }
    (INTERVAL_ALERTED * LOAD, "one alerted, neither the other's target")
}

/// One test a pass made (`PairTable::pass`), for the log: the entry's place, whether the soonest-entry rule
/// took it (nothing due on its pass), its new time and what gave it, and what the test did.
#[derive(Clone, Debug)]
struct Tested {
    at: usize,
    soonest: bool,
    interval: (f32, &'static str),
    due: f32,
    what: String,
}

/// The world's pair table for the bots (world+0x1f8): see the module notes. Made afresh at each map's start
/// (play.rs `begin_play`), run by `run` from play.rs `update_player` before the brains' loop, read by a
/// bot's sense step (`ray`, `bits`).
#[derive(Resource)]
pub struct PairTable {
    /// the entries (+4..+8), sorted by the two ids (Reloaded's own order: the module notes)
    entries: Vec<Entry>,
    /// +0x20: where the next pass starts
    cursor: usize,
    /// +0x1c: the inserts since the last pass's top
    inserts: u32,
    /// the characters in the table's world, each life with its id
    objects: Vec<Object>,
    /// the id the next character to come in gets
    next_id: u32,
    /// the random stream (`TABLE_SEED`)
    seed: u32,
    /// the time not yet taken by a 30 Hz pass (s)
    clock: f32,
    /// BF_PAIR_LOG: the tests since the last size line, and how many of them the soonest-entry rule made
    counted: (u32, u32),
    /// BF_PAIR_LOG: the player's clock at the last size line
    sized: f32,
}

impl Default for PairTable {
    /// An empty table: no character, the cursor and the insert count at 0, the stream at its seed.
    fn default() -> Self {
        PairTable { entries: vec![], cursor: 0, inserts: 0, objects: vec![], next_id: 1, seed: TABLE_SEED, clock: 0.0, counted: (0, 0), sized: f32::MIN }
    }
}

/// What a pass reads of the frame: the characters (the controlled one first, then the squad's list, as
/// `sight` has them), their facts, and whether the muzzle corridors' hips are tested for the log.
struct World<'a> {
    units: &'a [&'a Player],
    sight: &'a [Seen],
    facts: Vec<Facts>,
    both: bool,
}

impl World<'_> {
    /// The place of `who` among the frame's characters.
    fn index(&self, who: Who) -> Option<usize> {
        self.facts.iter().position(|f| f.who == who)
    }

    /// The name of `who` for the log.
    fn name(&self, who: Who) -> String {
        self.index(who).map_or_else(|| format!("{who:?}"), |i| self.facts[i].name.clone())
    }
}

/// FUN_00057610's three answers for `u` watching the character `s` (the frame's `Seen` of it): whether it
/// knows it (a contact of its sensor: the contact map's lookup, FUN_000388b0), whether it has it in reach,
/// and whether it doesn't refuse it (FUN_0004d140: in its field of view, or out of reach), as its sense
/// step's scan measures them (`Sensor::reach_fov`).
fn watch(u: &Player, s: &Seen) -> (bool, bool, bool) {
    let (_, fov) = u.sensor.reach_fov(&u.sensor.look(u), s);
    (u.sensor.knows(s.who), fov.is_some(), fov.unwrap_or(true))
}

/// FUN_000577c0 for entry `e` in the frame `w`: FUN_00057610 each way, and when either knows the other or
/// doesn't refuse it and either has the other in reach, the ray cast (`cast`). What it did, for the log.
fn test(w: &World, e: &mut Entry) -> String {
    let (Some(ia), Some(ib)) = (w.index(e.a.who), w.index(e.b.who)) else { return "one of the two is gone: nothing cast".into() };
    let (ka, ra, fa) = watch(w.units[ia], &w.sight[ib]);
    let (kb, rb, fb) = watch(w.units[ib], &w.sight[ia]);
    if !((ka || kb || fa || fb) && (ra || rb)) {
        return if ra || rb { "nothing cast (in reach, neither known, both out of the field of view)".into() } else { "nothing cast (neither in the other's reach)".into() };
    }
    cast(w, e, ia, ib)
}

/// FUN_00057730 for entry `e`, its two characters `ia` and `ib` in the frame `w`: the ray between the two characters' points
/// (`brain::line_of_sight`), clear setting both direction bits from the muzzle corridors (FUN_00057570: `brain::muzzle_line`, each the
/// shooter in turn), blocked leaving them as they were. What it did, for the log.
fn cast(w: &World, e: &mut Entry, ia: usize, ib: usize) -> String {
    e.ray = brain::line_of_sight(w.sight[ia].head, w.sight[ib].head);
    if !e.ray {
        return "the ray blocked: the muzzle bits kept".into();
    }
    e.ab = Some(brain::muzzle_line(&Gun::of(w.units[ia]), ia, ib, w.sight, w.both));
    e.ba = Some(brain::muzzle_line(&Gun::of(w.units[ib]), ib, ia, w.sight, w.both));
    let word = |m: Option<Muzzle>| if m.is_some_and(|m| m.clear) { "clear" } else { "blocked" };
    format!("the ray clear; {}'s muzzle line {}, {}'s {}", w.facts[ia].name, word(e.ab), w.facts[ib].name, word(e.ba))
}

impl PairTable {
    /// The table's pass for this frame (play.rs `update_player`, after the frame's `sight` list and before the
    /// brains' loop, as FUN_00057a30 runs before the brains at 0xd9b37): the characters `units` (the controlled
    /// one first, then the squad's list: `sight`'s order) brought into the table or taken out (`sync`), then a
    /// pass (`pass`) for each 30 Hz tick in the frame's `dt`, each test made in the frame `sight`. Nothing at
    /// all while no bot plays and the table is empty (every map but a deathmatch of bots). `now` is the log's
    /// clock (the player's).
    pub fn run(&mut self, units: &[&Player], sight: &[Seen], dt: f32, now: f32) {
        let _part = frame_parts::Part::PairTable.time();
        if self.objects.is_empty() && !units.iter().any(|u| in_world(u) && is_bot(u)) {
            return;
        }
        let facts: Vec<Facts> = units.iter().enumerate().map(|(i, u)| Facts::of(u, i == 0)).collect();
        let log = log_on();
        let w = World { units, sight, both: log || std::env::var("BF_BRAIN_LOG").is_ok(), facts };
        for line in self.sync(&w.facts) {
            if log {
                println!("pairs: t {now:.2}: {line}");
            }
        }
        for line in self.cast_now(&w) {
            if log {
                println!("pairs: t {now:.2}: {line}");
            }
        }
        self.clock += dt;
        while self.clock >= shots::TICK {
            self.clock -= shots::TICK;
            let tests = self.pass(shots::TICK, |e| match (w.index(e.a.who), w.index(e.b.who)) {
                (Some(i), Some(j)) => interval(&w.facts[i], &w.facts[j]),
                _ => (INTERVAL_ALERTED * LOAD, "one of the two gone"),
            }, |e| test(&w, e));
            self.counted.0 += tests.len() as u32;
            self.counted.1 += tests.iter().filter(|t| t.soonest).count() as u32;
            if log {
                for t in &tests {
                    let e = &self.entries[t.at];
                    println!("pairs: t {now:.2}: tests {} - {} ({}): {}; next in {:.3} s ({:.4}: {}, + {:.3} stagger)", w.name(e.a.who), w.name(e.b.who),
                             if t.soonest { "the soonest: none due this pass" } else { "due" }, t.what, t.due, t.interval.0, t.interval.1,
                             t.due - t.interval.0);
                }
            }
        }
        if log && now - self.sized >= SIZE_EVERY - 1e-4 {
            self.sized = now;
            println!("pairs: t {now:.2}: {} entries, {} characters, the cursor at {}; {} tests since the last line, {} of them the soonest entry's",
                     self.entries.len(), self.objects.len(), self.cursor, self.counted.0, self.counted.1);
            self.counted = (0, 0);
        }
    }

    /// Each bot's pairs cast out of turn this frame (`Facts::casts`, `cast`; the module notes' "Out of turn", #951), whatever their time, which they
    /// keep. None is there with one of its own side, or dead. What it cast, for the log.
    fn cast_now(&mut self, w: &World) -> Vec<String> {
        let mut said = vec![];
        for f in &w.facts {
            for &(who, why) in &f.casts {
                let Some(e) = self.entries.iter_mut().find(|e| e.has(f.who) && e.has(who)) else { continue };
                let (Some(ia), Some(ib)) = (w.index(e.a.who), w.index(e.b.who)) else { continue };
                said.push(format!("casts {} - {} out of turn, {} {why} {}: {}", w.name(e.a.who), w.name(e.b.who), f.name, w.name(who), cast(w, e, ia, ib)));
            }
        }
        said
    }

    /// Whether the sight ray between `me` and `other` was clear at the pair's last test (the entry's bit 0,
    /// FUN_000572a0's out[0]): false with no entry (FUN_000572a0 returns 0 and FUN_00043000's record keeps its
    /// zeroes).
    pub(super) fn ray(&self, me: Who, other: Who) -> bool {
        self.bits(me, other).0
    }

    /// The pair's ray bit and `me`'s own muzzle bit toward `other` (FUN_000572a0's out[0] and out[1]), the
    /// muzzle bit None while no test has set it (0), and both 0 with no entry.
    pub(super) fn bits(&self, me: Who, other: Who) -> (bool, Option<Muzzle>) {
        if crowd::indexed() {
            return self.bits_by_id(me, other);
        }
        self.entries.iter().find(|e| e.has(me) && e.has(other) && me != other).map_or((false, None), |e| e.bits_of(me))
    }

    /// `bits` with the entry found by its two ids, which the entries are sorted by, in place of the search from the
    /// first: a test crowd's option (#897, play_crowd.rs `index`), the same answer sooner in a table of thousands.
    fn bits_by_id(&self, me: Who, other: Who) -> (bool, Option<Muzzle>) {
        let id = |who: Who| self.objects.iter().find(|o| o.who == who).map(|o| o.id);
        let (Some(a), Some(b)) = (id(me), id(other)) else { return (false, None) };
        let key = (a.min(b), a.max(b));
        self.entries.binary_search_by_key(&key, |e| (e.a.id, e.b.id)).map_or((false, None), |i| self.entries[i].bits_of(me))
    }

    /// How many pairs are in the table, and how many tests its passes have made (since BF_PAIR_LOG's last size
    /// line, with it set): for BF_FRAME_PARTS' log (#897).
    pub(super) fn size(&self) -> (usize, u32) {
        (self.entries.len(), self.counted.0)
    }

    /// The table's world brought up to the frame's characters `facts` (FUN_00057140 and FUN_00056fe0), before
    /// the frame's passes: each character in the table that is dead or out of the world has its entries taken
    /// out (FUN_00057140: walked from the last; its body keeps none, see the module notes) and leaves; each
    /// living one not in it comes in, in the list's order, with the next id, and has a pair inserted with each
    /// character already in that is hostile to it (FUN_00056f50: `damage::hostile`) when either of the two is
    /// a bot (`insert`). What happened, for the log.
    fn sync(&mut self, facts: &[Facts]) -> Vec<String> {
        let mut said = vec![];
        let alive = |who: Who| facts.iter().any(|f| f.who == who && f.alive);
        for o in std::mem::take(&mut self.objects) {
            if alive(o.who) {
                self.objects.push(o);
                continue;
            }
            let before = self.entries.len();
            self.entries.retain(|e| !e.has(o.who));
            let name = facts.iter().find(|f| f.who == o.who).map_or_else(|| format!("{:?}", o.who), |f| f.name.clone());
            said.push(format!("{name} leaves the table (dead or out of the world): its {} pairs taken out (FUN_00057140)", before - self.entries.len()));
        }
        for (k, f) in facts.iter().enumerate() {
            if !f.alive || self.objects.iter().any(|o| o.who == f.who) {
                continue;
            }
            let new = Object { who: f.who, id: self.next_id };
            self.next_id += 1;
            let mut made = vec![];
            // (FUN_00056fe0's walk of the world's lists: the characters already in, in the frame's order)
            for g in facts.iter().take(k).chain(facts.iter().skip(k + 1)) {
                let Some(&other) = self.objects.iter().find(|o| o.who == g.who) else { continue };
                if !(f.bot || g.bot) || !damage::hostile(f.team, g.team) {
                    continue;
                }
                let first = interval(f, g);
                made.push(self.insert(new, other, first.0));
            }
            self.objects.push(new);
            if made.is_empty() {
                said.push(format!("{} comes into the table (object {}): no pair", f.name, new.id));
            } else {
                let (lo, hi) = made.iter().fold((f32::MAX, f32::MIN), |(lo, hi), &d| (lo.min(d), hi.max(d)));
                said.push(format!("{} comes into the table (object {}): {} pairs inserted (FUN_00056fe0), untested, first due in {lo:.3} to {hi:.3} s \
                                   (FUN_00057890's interval + rand x count x 0.0867, the count {} now)", f.name, new.id, made.len(), self.inserts));
            }
        }
        said
    }

    /// FUN_00056e40 for the new character `new` and `other`, already in, the pair's interval `first` as it
    /// stands (FUN_00057890): the insert count raised by one, the entry untested (its bits clear) and due after
    /// `first` + rand x count x STAGGER, put in its place by the two ids (FUN_000581f0's lower bound,
    /// FUN_00057d20, on Reloaded's own ids where the game's key is the objects' name hashes: the module notes;
    /// the cursor, an index, isn't moved). Its time.
    fn insert(&mut self, new: Object, other: Object, first: f32) -> f32 {
        self.inserts += 1;
        let due = first + shots::random(&mut self.seed) * crowd::stagger(self.inserts, crowd::EIGHT_PAIRS) as f32 * STAGGER;
        let (a, b) = if new.id < other.id { (new, other) } else { (other, new) };
        let at = self.entries.partition_point(|e| (e.a.id, e.b.id) < (a.id, b.id));
        self.entries.insert(at, Entry { a, b, ray: false, ab: None, ba: None, due });
        due
    }

    /// One FUN_00057a30 pass of `dt` s: the insert count zeroed, the cursor back to 0 when the table has shrunk
    /// below it, dt taken off every entry from the cursor round the table, and of those due (time at or under 0)
    /// at most PER_PASS tested, each rescheduled at `interval` (FUN_00057890, before the test) + rand x n x
    /// STAGGER for the n-th, then `test` (FUN_000577c0), the cursor left after the last one tested. While
    /// fewer than PER_PASS have been tested it keeps the entry with the least time left (strictly less, in
    /// the pass's order; the first compare, in the walk from the cursor, is against entry 0's time before its
    /// dt, as the code has it), and a pass that tested none tests that one, at `interval` + rand x STAGGER,
    /// the cursor left where it was (0x57c81-0x57d11). The tests made.
    fn pass(&mut self, dt: f32, interval: impl Fn(&Entry) -> (f32, &'static str), mut test: impl FnMut(&mut Entry) -> String) -> Vec<Tested> {
        self.inserts = 0;
        let n = self.entries.len();
        if n < self.cursor {
            self.cursor = 0;
        }
        let start = self.cursor;
        // (a test crowd's table, past the eight players' the five are for, has more, and its stagger counts no further
        // than theirs: #897, play_crowd.rs `pair_cap`, `stagger`)
        let most = crowd::pair_cap(PER_PASS, n);
        let (mut tested, mut soonest, mut cursor) = (vec![], 0usize, start);
        for k in (start..n).chain(0..start) {
            self.entries[k].due -= dt;
            if tested.len() >= most {
                continue;
            }
            let t = self.entries[k].due;
            if !(t <= 0.0) {
                if t < self.entries[soonest].due {
                    soonest = k;
                }
                continue;
            }
            let i = interval(&self.entries[k]);
            let due = i.0 + shots::random(&mut self.seed) * crowd::stagger(tested.len() as u32 + 1, PER_PASS) as f32 * STAGGER;
            self.entries[k].due = due;
            let what = test(&mut self.entries[k]);
            tested.push(Tested { at: k, soonest: false, interval: i, due, what });
            cursor = k + 1;
        }
        self.cursor = cursor;
        if tested.is_empty() && n > 0 {
            let i = interval(&self.entries[soonest]);
            let due = i.0 + shots::random(&mut self.seed) * STAGGER;
            self.entries[soonest].due = due;
            let what = test(&mut self.entries[soonest]);
            tested.push(Tested { at: soonest, soonest: true, interval: i, due, what });
        }
        tested
    }
}

#[cfg(test)]
impl PairTable {
    /// A table of one pair for the reading's tests (play_brain.rs: `Sensor::scan_by`, `Sensor::lines_by`): `first` its
    /// first end (the lower id) and `second` its second, the ray bit `ray`, bit 1 `ab` (the first's muzzle line to the
    /// second) and bit 2 `ba` (the second's to the first), None while no test has set it. A bot is either end, by the
    /// ids' order, so the reading is tested from both (#928's review).
    pub(super) fn stub(first: Who, second: Who, ray: bool, ab: Option<Muzzle>, ba: Option<Muzzle>) -> PairTable {
        let mut t = PairTable::default();
        t.entries.push(Entry { a: Object { who: first, id: 1 }, b: Object { who: second, id: 2 }, ray, ab, ba, due: 1.0 });
        t
    }

    /// A table of every pair among `whos` (their ids in the list's order), each pair's ray bit set and both its muzzle
    /// lines clear, as tests that found every line clear would leave it: for a sense step's tests whose bots see each
    /// other (play_brain.rs `a_bots_sense_step_puts_its_pick_in_the_profiles`, #868's review).
    pub(super) fn all_clear(whos: &[Who]) -> PairTable {
        let mut t = PairTable::default();
        let clear = Some(Muzzle::stub(true));
        for (i, &a) in whos.iter().enumerate() {
            for (j, &b) in whos.iter().enumerate().skip(i + 1) {
                t.entries.push(Entry { a: Object { who: a, id: i as u32 + 1 }, b: Object { who: b, id: j as u32 + 1 }, ray: true, ab: clear, ba: clear,
                                       due: 1.0 });
            }
        }
        t
    }
}

/// Whether BF_PAIR_LOG is set: the tests, the comings and goings and the size line (see the module notes).
fn log_on() -> bool {
    std::env::var("BF_PAIR_LOG").is_ok()
}

/// The table's resource; no system (its pass is a call from play.rs `update_player`, so no schedule's order
/// moves: `BF_SCHEDULE_DUMP`, testtools/captures.md).
pub fn plugin(app: &mut App) {
    app.init_resource::<PairTable>();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A character's facts for the core's tests: `who` Npc `n`, on No Allegiance's side 7 (hostile to itself),
    /// alive, a bot or not, calm, no target.
    fn facts(n: u32, bot: bool) -> Facts {
        Facts { who: Who::Npc(n, 0), alive: true, bot, team: 7, alerted: false, target: None, casts: vec![], name: format!("bot {n}") }
    }

    /// A table of `n` entries due at `dues`, ids in order, nothing else.
    fn table(dues: &[f32]) -> PairTable {
        let mut t = PairTable::default();
        for (k, &due) in dues.iter().enumerate() {
            let (a, b) = (Object { who: Who::Npc(100 + k as u32, 0), id: 2 * k as u32 + 1 }, Object { who: Who::Npc(200 + k as u32, 0), id: 2 * k as u32 + 2 });
            t.entries.push(Entry { a, b, ray: false, ab: None, ba: None, due });
        }
        t
    }

    /// The game's constants, to the bit: [0x3a5428] 0.0833, [0x3a542c] 0.5333, [0x3a5430] 1.5 (0x3fc00001), [0x3a5434] the
    /// stagger 0.0866667 (0x3db17e4b, the turrets' table's), five a pass.
    #[test]
    fn the_constants_are_the_games() {
        assert!((INTERVAL_TARGET - 1.0 / 12.0).abs() < 1e-8 && (INTERVAL_ALERTED - 0.533_333).abs() < 1e-6 && (INTERVAL_CALM - 1.5).abs() < 2e-7);
        assert_eq!(STAGGER.to_bits(), 0x3DB1_7E4B);
        assert_eq!(PER_PASS, 5);
    }

    /// FUN_00057890 in its order: neither alerted is 1.5 whatever the targets; one alerted 0.5333; a target between them
    /// (either way) 0.0833.
    #[test]
    fn the_interval_is_the_games() {
        let (mut a, mut b) = (facts(1, true), facts(2, true));
        a.target = Some(b.who);
        assert_eq!(interval(&a, &b).0, INTERVAL_CALM, "neither alerted: the targets aren't asked");
        a.target = None;
        b.alerted = true;
        assert_eq!(interval(&a, &b).0, INTERVAL_ALERTED);
        b.target = Some(a.who);
        assert_eq!(interval(&a, &b).0, INTERVAL_TARGET);
        assert_eq!(interval(&b, &a).0, INTERVAL_TARGET, "either way round");
        b.target = Some(Who::Npc(9, 0));
        assert_eq!(interval(&a, &b).0, INTERVAL_ALERTED, "a target, but not the other");
    }

    /// FUN_00057a30's cap and cursor: with eight entries all due, a pass tests the five from the cursor and leaves the
    /// cursor after the fifth; the next pass tests the three left from there and goes round to the start, where the five
    /// aren't due; a third finds the cursor at the table's end (not below it: kept) and walks it all from 0. Every entry's
    /// time takes each pass's dt, tested or not.
    #[test]
    fn a_pass_tests_five_due_from_the_cursor() {
        let mut t = table(&[0.0; 8]);
        let tested = t.pass(0.1, |_| (1.0, "test"), |_| String::new());
        assert_eq!(tested.iter().map(|x| x.at).collect::<Vec<_>>(), vec![0, 1, 2, 3, 4]);
        assert_eq!(t.cursor, 5);
        assert!(t.entries[5..].iter().all(|e| (e.due + 0.1).abs() < 1e-6), "the untested took the dt");
        let tested = t.pass(0.1, |_| (1.0, "test"), |_| String::new());
        assert_eq!(tested.iter().map(|x| x.at).collect::<Vec<_>>(), vec![5, 6, 7]);
        assert_eq!(t.cursor, 8);
        assert!(t.entries[..5].iter().all(|e| e.due > 0.7 && e.due < 1.0 + 5.0 * STAGGER), "rescheduled, then a dt off");
        // (the cursor at the end: kept, the walk from 0; nothing due, so the soonest-entry rule, the cursor left there)
        let tested = t.pass(0.1, |_| (1.0, "test"), |_| String::new());
        assert_eq!(tested.len(), 1);
        assert!(tested[0].soonest);
        assert_eq!(t.cursor, 8);
        // (a table shrunk below the cursor: back to 0)
        t.entries.truncate(3);
        for e in &mut t.entries {
            e.due = 0.0;
        }
        let tested = t.pass(0.1, |_| (1.0, "test"), |_| String::new());
        assert_eq!((tested.iter().map(|x| x.at).collect::<Vec<_>>(), t.cursor), (vec![0, 1, 2], 3));
    }

    /// The stagger (FUN_00057a30): the n-th entry a pass tests is rescheduled within [interval, interval + n x 0.0867).
    #[test]
    fn the_stagger_grows_with_the_number_tested() {
        for seed in [1u32, 77, 12345, 0xDEAD_BEEF] {
            let mut t = table(&[0.0; 5]);
            t.seed = seed;
            let tested = t.pass(1.0 / 30.0, |_| (0.5, "test"), |_| String::new());
            for (n, x) in tested.iter().enumerate() {
                assert!(x.due >= 0.5 && x.due < 0.5 + (n + 1) as f32 * STAGGER, "{} at {n}", x.due);
                assert!(!x.soonest);
            }
        }
    }

    /// The soonest-entry rule (0x57c81-0x57d11): a pass with nothing due tests the entry with the least time left after
    /// the dt, at its interval + rand x 0.0867, and leaves the cursor; a tie goes to the first in the pass's order from the
    /// cursor. Run pass after pass on a table where nothing ever comes due, it takes the shortest-interval entry again on
    /// nearly every pass (the leads' §1.5): the entry just tested has the least time left once its own short interval is
    /// under the rest's.
    #[test]
    fn a_pass_with_nothing_due_tests_the_soonest() {
        let mut t = table(&[1.0, 0.5, 2.0]);
        t.cursor = 2;
        let tested = t.pass(0.1, |_| (1.5, "test"), |_| "cast".into());
        assert_eq!(tested.len(), 1);
        assert_eq!((tested[0].at, tested[0].soonest), (1, true));
        assert!(t.entries[1].due >= 1.5 && t.entries[1].due < 1.5 + STAGGER);
        assert!((t.entries[0].due - 0.9).abs() < 1e-6 && (t.entries[2].due - 1.9).abs() < 1e-6);
        assert_eq!(t.cursor, 2, "the rule doesn't move the cursor");
        // (a tie: the first visited from the cursor, 2, then round to 0)
        let mut t = table(&[0.7, 0.7, 0.7]);
        t.cursor = 2;
        assert_eq!(t.pass(0.1, |_| (1.5, "test"), |_| String::new())[0].at, 2);
        // (mixed intervals: entry 1 with a target between its two, 0.0833, the rest calm, 1.5, nothing ever due)
        let mut t = table(&[1.0, 1.0, 1.0, 1.0]);
        let short = |e: &Entry| if e.a.who == Who::Npc(101, 0) { (INTERVAL_TARGET, "a target") } else { (INTERVAL_CALM, "calm") };
        let mut picks = vec![];
        for _ in 0..60 {
            let tested = t.pass(1.0 / 30.0, short, |_| String::new());
            picks.push(tested[0].at);
        }
        let ones = picks.iter().filter(|&&k| k == 1).count();
        assert!(ones >= 50, "the target's pair tested on {ones} of 60 passes: {picks:?}");
    }

    /// #951: a bot's pair cast out of turn, as with whoever hurt it, is cast at once, the ray and both muzzle lines (tested, not clear: the test's players
    /// hold no gun); the other pairs aren't, and no entry's time, the cursor nor the stream moves, so the table goes on as it would have.
    #[test]
    fn a_hurt_bots_pair_is_cast_out_of_turn() {
        let mut players: Vec<Player> = (0..3).map(Player::new).collect();
        for (i, u) in players.iter_mut().enumerate() {
            u.position = Vec3::new(4.5, 0.0, -10.0 * i as f32);
        }
        let units: Vec<&Player> = players.iter().collect();
        let sight: Vec<Seen> = players.iter().map(|u| {
            let feet = u.position + Vec3::Y * GROUND;
            Seen { who: u.who(), team: 7, hips: feet + Vec3::Y, head: feet + Vec3::Y * 1.9, feet, parts: default(), solid: true, quick: false, raising: false, target: true, alive: true, visibility: 1.0,
                   stealth: 0.5 }
        }).collect();
        let all = |by: Option<Who>| -> Vec<Facts> {
            let casts = |i: usize| by.filter(|_| i == 1).map(|w| (w, "hurt by")).into_iter().collect();
            players.iter().enumerate().map(|(i, u)| Facts { who: u.who(), casts: casts(i), ..facts(i as u32, true) }).collect()
        };
        let world = |by: Option<Who>| World { units: &units, sight: &sight, both: false, facts: all(by) };
        let mut t = PairTable::default();
        t.sync(&all(None));
        let before: Vec<f32> = t.entries.iter().map(|e| e.due).collect();
        let (seed, cursor) = (t.seed, t.cursor);
        assert!(t.cast_now(&world(None)).is_empty(), "nobody hurt");
        let (me, him, third) = (sight[1].who, sight[0].who, sight[2].who);
        assert_eq!(t.bits(me, him), (false, None), "untested");
        let said = t.cast_now(&world(Some(him)));
        let (ray, line) = t.bits(me, him);
        assert!(said.len() == 1 && ray && line.is_some() && t.bits(him, me).1.is_some(), "cast each way: {said:?}");
        assert_eq!((t.bits(me, third), t.bits(him, third)), ((false, None), (false, None)), "its pair alone");
        assert_eq!((t.entries.iter().map(|e| e.due).collect::<Vec<_>>(), t.seed, t.cursor), (before, seed, cursor));
        assert!(t.cast_now(&world(Some(Who::Npc(9, 0)))).is_empty(), "one it has no pair with: its own side's, or gone");
    }

    /// #951: whom a bot's pair is cast with out of turn: whoever hurt it, but not its own target, whose pair is tested every 0.0833 s as it is; and each
    /// contact it has to see for a while before its pick takes him, while it has no target, once where he has hurt it too. Nobody for a character with
    /// no brain, or for a level character's.
    #[test]
    fn a_bot_has_its_targets_pair_wait_its_turn() {
        let (a, b) = (Who::Npc(1, 0), Who::Npc(2, 0));
        let mut u = Player::new(0);
        assert!(out_of_turn(&u).is_empty(), "no brain");
        u.brain = Some(brain::Brain::bare(false));
        brain::hit_by(&mut u, Some(a));
        assert!(out_of_turn(&u).is_empty(), "a level character's");
        u.brain = Some(brain::Brain::bare_bot());
        assert!(out_of_turn(&u).is_empty(), "nobody hurt it");
        brain::hit_by(&mut u, Some(a));
        brain::hit_by(&mut u, Some(b));
        assert_eq!(out_of_turn(&u), [(a, "hurt by"), (b, "hurt by")]);
        let on = |u: &mut Player, who: Option<Who>| u.brain.as_mut().unwrap().set_target(who);
        on(&mut u, Some(a));
        assert_eq!(out_of_turn(&u), [(b, "hurt by")], "not its own target");
        // (both known, b to be seen first)
        u.brain = Some(brain::Brain::bare_bot());
        for w in [a, b] {
            u.sensor.remember(w, Vec3::ZERO);
        }
        assert!(out_of_turn(&u).is_empty(), "neither to be seen first");
        u.sensor.set_must_see(b, true);
        assert_eq!(out_of_turn(&u), [(b, "till it sees")]);
        brain::hit_by(&mut u, Some(b));
        assert_eq!(out_of_turn(&u), [(b, "hurt by")], "once");
        u.brain = Some(brain::Brain::bare_bot());
        on(&mut u, Some(a));
        assert!(out_of_turn(&u).is_empty(), "in a fight with a");
    }

    /// FUN_00056e40 through `sync`: a match's start brings the characters in in the list's order, each one's pairs with
    /// those before it inserted untested and due after its interval (1.5, nobody alerted) + rand x count x 0.0867, the
    /// count raised by each insert (1 to 3 for three bots) and zeroed at a pass's top; the entries sorted by the ids.
    #[test]
    fn a_match_start_inserts_every_pair_untested() {
        let mut t = PairTable::default();
        let all = [facts(1, true), facts(2, true), facts(3, true)];
        let said = t.sync(&all);
        assert_eq!(said.len(), 3);
        assert_eq!(t.entries.len(), 3);
        assert_eq!(t.inserts, 3);
        assert_eq!(t.entries.iter().map(|e| (e.a.id, e.b.id)).collect::<Vec<_>>(), vec![(1, 2), (1, 3), (2, 3)]);
        for e in &t.entries {
            assert!(!e.ray && e.ab.is_none() && e.ba.is_none());
            assert!(e.due >= INTERVAL_CALM && e.due < INTERVAL_CALM + 3.0 * STAGGER, "{}", e.due);
        }
        // (nothing due for 1.5 s: the soonest-entry rule tests one a pass, the count zeroed)
        let tested = t.pass(1.0 / 30.0, |_| (INTERVAL_CALM, "calm"), |_| String::new());
        assert_eq!((tested.len(), tested[0].soonest, t.inserts), (1, true, 0));
        // (a second sync with the same three changes nothing)
        assert!(t.sync(&all).is_empty());
        assert_eq!(t.entries.len(), 3);
    }

    /// The gate and the filter: only pairs with a bot at an end (two non-bots have none), and only hostile ones (one
    /// colour, Blue's side 3 against 3 or Red's 4 against 4, lets itself be: `damage::hostile`).
    #[test]
    fn only_hostile_pairs_with_a_bot_are_kept() {
        let mut t = PairTable::default();
        let side = |n: u32, bot: bool, team: u8| Facts { team, ..facts(n, bot) };
        let (you, npc, blue, red) = (side(1, false, 3), side(2, false, 4), side(3, true, 3), side(4, true, 4));
        t.sync(&[you.clone(), npc.clone(), blue.clone(), red.clone()]);
        let pairs: Vec<(Who, Who)> = t.entries.iter().map(|e| (e.a.who, e.b.who)).collect();
        assert_eq!(pairs, vec![(you.who, red.who), (npc.who, blue.who), (blue.who, red.who)],
                   "not you - npc (no bot), you - blue or npc - red (one colour)");
    }

    /// A death (FUN_00157260 -> FUN_00057140): the character's entries taken out and none kept for its body; its respawn a
    /// new object with the next id, its pairs inserted anew (untested), sorted after the others. The bits read through
    /// `bits` follow the entry: clear with no entry or untested, the ray and each one's own direction once tested.
    #[test]
    fn a_death_takes_the_pairs_out_and_a_respawn_inserts_new_ones() {
        let mut t = PairTable::default();
        let mut all = vec![facts(1, true), facts(2, true), facts(3, true)];
        t.sync(&all);
        // (the pair 1-2 tested, its ray clear, 1's muzzle line clear and 2's blocked)
        let clear = brain::Muzzle::stub(true);
        let blocked = brain::Muzzle::stub(false);
        t.entries[0].ray = true;
        (t.entries[0].ab, t.entries[0].ba) = (Some(clear), Some(blocked));
        assert_eq!(t.bits(all[0].who, all[1].who), (true, Some(clear)));
        assert_eq!(t.bits(all[1].who, all[0].who), (true, Some(blocked)));
        assert_eq!(t.bits(all[0].who, all[2].who), (false, None), "untested");
        all[1].alive = false;
        t.sync(&all);
        assert_eq!(t.entries.len(), 1, "2's two pairs gone");
        assert_eq!(t.bits(all[0].who, all[1].who), (false, None), "no entry: clear");
        all[1].alive = true;
        t.sync(&all);
        assert_eq!(t.entries.iter().map(|e| (e.a.id, e.b.id)).collect::<Vec<_>>(), vec![(1, 3), (1, 4), (3, 4)], "the respawn is object 4");
        assert_eq!(t.bits(all[0].who, all[1].who), (false, None), "its new pairs untested");
    }

    /// A test crowd's look-up by the ids (`bits_by_id`, #897) answers as `bits`' walk does for every two characters:
    /// tested and not, one dead and out of the table, one back in it as a new object, a character and itself.
    #[test]
    fn a_pair_looked_up_by_its_ids_is_the_walks() {
        let mut t = PairTable::default();
        let mut all: Vec<Facts> = (1..=6).map(|n| facts(n, true)).collect();
        for (k, alive) in [(1, true), (1, false), (1, true), (3, false)] {
            all[k].alive = alive;
            t.sync(&all);
        }
        for (k, e) in t.entries.iter_mut().enumerate() {
            (e.ray, e.ab, e.ba) = (k % 2 == 0, Some(brain::Muzzle::stub(k % 3 == 0)), (k % 4 != 0).then(|| brain::Muzzle::stub(false)));
        }
        assert_eq!(t.entries.len(), 10, "five alive");
        for a in &all {
            for b in &all {
                assert_eq!(t.bits_by_id(a.who, b.who), t.bits(a.who, b.who), "{:?} to {:?}", a.who, b.who);
            }
        }
    }

    /// A respawned bot is blind until its pairs are tested: in a table where something comes due on nearly every pass (a
    /// fight among eight, the other 21 entries at the target's interval, each due again within 0.52 s of its test, so the
    /// soonest-entry rule, on a pass it runs, takes one of theirs), its 7 new pairs, inserted at 0.5333 s and more (its
    /// foes alerted, its own brain new), aren't tested for the first 0.53 s, and the first is a due one by 0.53 + 7 x
    /// 0.0867 s (a pass's cap of five may hold it a pass or two more). The stream is pinned: that the first test is a due
    /// one, not the rule's, holds for this stream's draws, not for every stream's.
    #[test]
    fn a_respawned_bot_is_blind_for_its_pairs_first_interval() {
        let mut t = PairTable::default();
        t.seed = 0x1F8;
        let mut all: Vec<Facts> = (1..=8).map(|n| facts(n, true)).collect();
        t.sync(&all);
        for e in &mut t.entries {
            e.due = 0.0;
        }
        all[4].alive = false;
        t.sync(&all);
        all[4].alive = true;
        for (k, f) in all.iter_mut().enumerate() {
            f.alerted = k != 4;
        }
        t.inserts = 0;
        t.sync(&all);
        let new = all[4].who;
        assert_eq!(t.entries.iter().filter(|e| e.has(new)).count(), 7);
        let fight = |e: &Entry| if e.has(new) { (INTERVAL_ALERTED, "alerted") } else { (INTERVAL_TARGET, "a target") };
        let mut first = None;
        for pass in 1..=60 {
            let tested = t.pass(1.0 / 30.0, fight, |_| String::new());
            if let Some(x) = tested.iter().find(|x| t.entries[x.at].has(new)) {
                first = Some((pass as f32 / 30.0, x.soonest));
                break;
            }
        }
        let (first, soonest) = first.expect("tested within 2 s");
        assert!(!soonest, "its first test a due one: the fight's other pairs are sooner (with this stream)");
        assert!(first >= 0.53 && first <= 0.534 + 7.0 * STAGGER + 0.1, "first tested {first} s after the respawn");
    }
}
