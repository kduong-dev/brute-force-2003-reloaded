//! A deathmatch's player slots (#853; viewer/docs/menu.md "The respawn and the score"): each
//! slot's character made again 6.0 s after its death on the start point farthest from the others,
//! each death credited to the slots by the game's rules, a colour team's scores added up, and the
//! match over at the top score. The game's deathmatch keeps each of its players in a slot of the
//! player manager (world+0xbec; todo/dm-bots leads §1.4-1.5, the takes D2a-D6); a deathmatch of
//! slots plays Reloaded's bots in the slots after the player's (play_bots.rs `slot_bots`, #852), so
//! here slot 0 is the player's and slot k bot k's, each with a record of its own (a numbering of
//! Reloaded's own: the game's AI has no slot, and its slots count from 1).
//!
//!  - **The respawn** (FUN_0008a2b0, each slot's update): while the slot's character is dead its
//!    +0x34 counts the frame's time up, and back to 0 once it isn't; in a deathmatch (the session's
//!    level kind 0x120785ef) once [0x414d9c] is less than it (6.0, written at 0x1ea469 by the
//!    start-up code, read at 0x8a3a0 alone: `RESPAWN_WAIT`) the character is made again
//!    (FUN_0008acb0 -> FUN_0008ada0) and the slot takes it (FUN_0008a720). The slots go in order,
//!    so one made again earlier in the frame counts where the next one lands. Measured: 5.86-6.05
//!    s on the game's clock from the dead bit to the new character, the ten respawns of D2a, D2b,
//!    D3, D4, D5 and D6. While the player waits its clock (`Player::sim_time`, the test hooks')
//!    runs on, as the test map's respawn runs it (play_testsquad.rs `respawn`).
//!  - **Where**: the player manager's 0x8d530, the start point whose nearest other slot's
//!    character (FUN_0008d690: a dead one's body counts, the respawning slot's doesn't) is the
//!    farthest, the earlier in the map's list on a tie (play_bots.rs `respawn_on`). The takes' ten
//!    all land where it says: start_point14 after the other player on start_point1, start_point3
//!    after start_point0, start_point1 after start_point14 (mp1).
//!  - **Made afresh** (FUN_0008ada0): the slot's store emptied in a deathmatch (FUN_0014bc50) and
//!    a new character of the slot's record (FUN_0008b300, its type's kit: FUN_0008b1f0), its brain
//!    new (FUN_00017b60), no effect on the way in (FUN_0008a000's teleport-in names none on an mp
//!    map). The player's: a fresh character of its type (`testsquad::fresh`) with its store empty,
//!    so `inventory::stock` gives its type's Medkit again and `ammo::Reserve::restock` the start's
//!    reserve as the body is made (D2a: the Minigun's clip 80, the reserve 160, Medkit x1, the gun
//!    it held not carried over), full health, and a new follow camera (`camera::Rig::default`: the
//!    view cuts behind it, D2a). A bot's: `play_bots::slot_bot`, as the match made it, and once it
//!    stands on its point a new brain (`play_bots::give_brain`, #854: brain/bots.md). The respawn
//!    is at the frame's start (`SlotsRespawn`), so that frame's `spawn_player` gives either its
//!    body and the frame shows it.
//!  - **The old body** stays where it fell for `BODY_STAYS` after the respawn, then goes; its slide
//!    dust goes at once. Its ragdoll and pose stand as the death left them (the ragdoll is the
//!    character's, which is made anew).
//!  - **The view**: the player's death camera (play_deathcam.rs: a lone character's goes on) until
//!    the respawn, no countdown or prompt (D2a, D2b), then the cut.
//!  - **The credit** (FUN_00125f40, from the death's CBT_DEAD handler): `stats::death_counts`, the
//!    rules the player's own record keeps (#214), for every slot: the record's slot the attacking
//!    character's (a slot's character, the same one after a respawn; the player's where the record
//!    carries his and names no character: his turret's), the victim's its own. A kill of a hostile
//!    +1 kill and +1 score, of one's own side (a colour's teammate) -1 and no kill, one's own death
//!    by one's own hand -1, a death with no attacker (a fall, a liquid, `BF_TEST_DIE`) -1, and the
//!    victim +1 death: D2a and D4 (+1/+1, No Allegiance's two players too), D3 (the own rocket -1,
//!    the fall -1, a death each), D5 (the teammate -1, kills as they were). The player's profile
//!    stats (play_stats.rs) count his own slot's as before. Reloaded's one exception (#884, #885,
//!    play_molotov_mutant.rs): a Molotov Mutant's death by his own Self-Destruct takes no point off,
//!    and one whose lunge a hostile mutant's met is that mutant's kill.
//!  - **The score** (FUN_00089770, FUN_00089830): a slot's score summed over its side where that
//!    side isn't hostile to itself (a colour's team; the mode's +0x28 bit 0, always set), a No
//!    Allegiance player's (side 7) alone; the top score the best of them, at least 0.
//!  - **The end** (the deathmatch mode's update 0x893d0, then the world's end step FUN_000e0410):
//!    the top score at the score limit first, then the time limit (play_match.rs `Match::clock`),
//!    puts the match over in the update of the kill; the end step then closes every menu, sets the
//!    cutscene bit (nobody is hurt, nobody fires) and fades to black over 0.5 s
//!    (`match_rules::END_FADE`), and once the fade is done play_match.rs `end_match` puts up the
//!    results screen (#217, play_results.rs; D6: BLUE WINS 0.6 s after the kill, the match going on
//!    behind it, its respawns too), which counts dm-matches-won (FUN_00089880 at the score limit,
//!    FUN_00089960 at the time limit); the live score board is play_score_board.rs, #808.
//!
//! **The kill message** ("%s killed %s." on the dead player's HUD, the victim's name rising for the
//! killer) is play_kill_message.rs's (#886).
//!
//! **Not done**: the old body's 2.0 s fade (`BODY_STAYS`).
//!
//! The log (always, as the `starts:` lines): a line per death, `match: t <s>: <what happened>:
//! <each count, its new total> (FUN_00125f40); scores: <each team's and No Allegiance player's>`,
//! one per respawn, `match: t <s>: <who> respawns <s> s after its death, on start_point<n> (<list
//! number>), <d> m from <the nearest other character>, the nearest other character`, and at the
//! end `match: t <s>: <the top score> (the score limit|the time limit): a 0.5 s fade to black,
//! then the match's end`, then play_match.rs's `match over: ...`. Test hooks: none of their own:
//! a deathmatch of slots (`BF_DEATHMATCH=1` on an arena with `BF_BOTS` or `BF_MATCH`'s bots, or
//! `BF_TEAM`), its deaths by `BF_TEST_DIE`, `BF_TEST_FALL`, `BF_TEST_HURT` (`npc<k>` as the victim,
//! or `by=npc<k>`, names bot k; `by=` the player's own name his own hand) and the bots' fight,
//! `BF_MATCH_KILLS=<n>` the player's slot's score and kills at the start.

use std::sync::Mutex;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bf_viewer::bf::nav::Graph;

use super::stats::{Field, Whose};
use super::*;

/// How long (s) a slot's character lies dead before it's made again: FUN_0008a2b0 makes it again
/// once the float at 0x414d9c (6.0: `mov dword ptr [0x414d9c], 0x40c00000` at 0x1ea469, the
/// start-up code; read at 0x8a3a0 alone) is less than the slot's +0x34, the time it has been dead.
/// todo/dm-bots: 5.86-6.05 s on the game's clock in ten respawns.
const RESPAWN_WAIT: f32 = 6.0;

/// How long (s) the old body stays after the respawn: FUN_0008ada0 caps its vanish timer (+0x1a8,
/// which FUN_0008a2b0 holds at 20.0 while the slot waits) at 2.0, under the 2.0 / world+0xc5c + 0.3
/// at which FUN_0011bd00 fades a dead character out over 2.0 / world+0xc5c, 2.0 s in a match
/// (world+0xc5c is 1 + 4 w, FUN_000d9090's load measure w being 0 in multiplayer); once it has
/// faded the character's update answers 0 and the world takes it out (FUN_000d9840 ->
/// FUN_000db3e0). Reloaded draws no corpse's fade (play_char_fade.rs leaves the death's branch out):
/// the body stays whole for the fade's 2.0 s and goes at its end. D2a's third kill: the old body
/// still on the ledge 0.5-0.9 s after the respawn, the other character's view on it.
const BODY_STAYS: f32 = 2.0;

/// What is left of the body's 2.0 s that counts as run out: a capture's 30 steps of 1/15 s add up
/// to a hair either side of 2.0 in f32 (as play_match.rs's banner's `RUN_OUT`).
const RUN_OUT: f32 = 1e-4;

/// One slot of a deathmatch of slots: the player's (slot 0) or bot k's (slot k, `SlotBot::slot`;
/// Reloaded's numbering, the game's slot n + 1), its character, side and record.
#[derive(Clone, Debug)]
pub(super) struct Slot {
    /// the bot that plays it, as `play_bots::spawn_slots` numbered it, to make it again (None: the player's)
    pub bot: Option<play_bots::SlotBot>,
    /// its character's identity (`Player::who`): the player's squad slot, a bot's NPC number (its
    /// slot) and type, the same after a respawn (the results screen's accuracy, #217)
    pub(super) who: Who,
    /// its side (`damage::deathmatch_side`: its team's colour + 3, No Allegiance 7)
    pub side: u8,
    /// its name in the log: "you (Blue)", "bot 1 (Flint, No Allegiance)" (`SlotBot::label`, which
    /// names a bot as `display_name` does); the screen's is `display_name`
    pub name: String,
    /// its record's score, kills and deaths (the slot's stats, FUN_00125f40's fields 0, 1 and 2)
    pub score: i32,
    pub kills: i32,
    pub deaths: i32,
    /// how long its character has lain dead (s; the slot's +0x34)
    wait: f32,
}

impl Slot {
    /// Its name as the screen shows it (#887): the player's `profile`'s name (`Profiles::shown_name`),
    /// a bot's its character's, numbered where another bot plays the same (`SlotBot::display_name`).
    /// The score board's rows read it (play_score_board.rs), and the kill message (play_kill_message.rs, #886).
    pub(super) fn display_name(&self, profile: &str) -> String {
        self.bot.as_ref().map_or_else(|| profile.to_string(), play_bots::SlotBot::display_name)
    }
}

/// A deathmatch of slots' slots and what they keep across frames (`begin`, from play.rs
/// `begin_play`: an empty list on every other map, where nothing here runs).
#[derive(Resource, Default)]
pub struct Slots {
    /// the slots, the player's first, then the bots' in slot order
    pub(super) list: Vec<Slot>,
    /// the old bodies of the characters made again, each with how long it has left (`BODY_STAYS`)
    bodies: Vec<(Entity, f32)>,
    /// how long the match has run (s, the frames' time, `frame_dt`, counted at each frame's start):
    /// the log's clock
    clock: f32,
    /// the match is over: what ended it and why, for `end_match` once the end's fade is done
    closing: Option<(String, String)>,
}

/// A death waiting for the credit (`died`): the victim, its side then and its killing record.
#[derive(Clone, Copy, Debug)]
struct Died {
    victim: Who,
    team: u8,
    cause: chatter::Cause,
}

/// The deaths of the frame, queued where each is dealt (play.rs `take_hit`, deep in the damage
/// paths) and credited after the frame's deaths (`update`), as play_stats.rs queues its counts.
static DEATHS: Mutex<Vec<Died>> = Mutex::new(Vec::new());

/// `u` died of `cause` (play.rs `take_hit`, the death's one path, beside `stats::died`): queued for
/// the credit in a deathmatch of slots (`damage::slots`), nothing on any other map.
pub fn died(u: &Player, cause: chatter::Cause) {
    if damage::slots() {
        DEATHS.lock().unwrap_or_else(|p| p.into_inner()).push(Died { victim: u.who(), team: u.team, cause });
    }
}

/// The queued deaths, taken.
fn take_deaths() -> Vec<Died> {
    std::mem::take(&mut *DEATHS.lock().unwrap_or_else(|p| p.into_inner()))
}

/// A side's name for the log: its colour (`match_rules::TEAM_COLORS`, side 3 Blue .. 7 No
/// Allegiance), else its number.
fn colour(side: u8) -> String {
    match side {
        3..=7 => match_rules::TEAM_COLORS[(side - 3) as usize].to_string(),
        s => format!("side {s}"),
    }
}

impl Slots {
    /// The slots of a map as it starts (play.rs `begin_play`, once play_bots.rs `start_slots` has
    /// placed them; `on` a deathmatch of slots): the player's, slot 0, then bot k's for each bot
    /// `spawn_slots` made (`made`, their places in `squad`), each on its character's side with an
    /// empty record; none when not `on`. The deaths the last map left queued are dropped.
    /// `BF_MATCH_KILLS=<n>` (play_match.rs `Match::new`'s test hook) credits the player's slot n
    /// kills and n score from the start, so a score limit is reached with fewer kills.
    pub fn begin(on: bool, player: &Player, squad: &Squad, made: &[(usize, play_bots::SlotBot)]) -> Slots {
        take_deaths();
        if !on {
            return Slots::default();
        }
        let credited: i32 = std::env::var("BF_MATCH_KILLS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        let mut list = vec![Slot { bot: None, who: player.who(), side: player.team, name: format!("you ({})", colour(player.team)),
                                   score: credited, kills: credited, deaths: 0, wait: 0.0 }];
        for (i, b) in made {
            let Some(u) = squad.0.get(*i) else { continue };
            list.push(Slot { bot: Some(b.clone()), who: u.who(), side: u.team, name: b.label(), score: 0, kills: 0, deaths: 0, wait: 0.0 });
        }
        if credited != 0 {
            println!("match: BF_MATCH_KILLS: {} starts with {credited} kills and score {credited}", list[0].name);
        }
        Slots { list, ..default() }
    }

    /// The slot whose character `who` is (its place in `list`): the credit's (below) and the kill
    /// message's (play_kill_message.rs, #886).
    pub(super) fn of(&self, who: Who) -> Option<usize> {
        self.list.iter().position(|s| s.who == who)
    }

    /// FUN_00089770: slot `i`'s score as the limit reads it: the scores of every slot of its side
    /// added up where that side isn't hostile to itself (a colour's team), its own alone on No
    /// Allegiance (side 7, which the team table makes hostile to itself).
    pub(super) fn team_score(&self, i: usize) -> i32 {
        let side = self.list[i].side;
        if damage::hostile(side, side) {
            self.list[i].score
        } else {
            self.list.iter().filter(|s| s.side == side).map(|s| s.score).sum()
        }
    }

    /// FUN_00089830: the top score, the best slot's `team_score`, at least 0.
    pub(super) fn top(&self) -> i32 {
        (0..self.list.len()).map(|i| self.team_score(i)).fold(0, i32::max)
    }

    /// The scores for the log: each colour's team once, its sum and its players' own, and each No
    /// Allegiance player alone, in slot order ("Blue 2 (you (Blue) 1, bot 2 (Hawk, Blue) 1), bot 1
    /// (Flint, No Allegiance) -1").
    fn board(&self) -> String {
        let mut parts = vec![];
        let mut seen = vec![];
        for (i, s) in self.list.iter().enumerate() {
            if damage::hostile(s.side, s.side) {
                parts.push(format!("{} {}", s.name, s.score));
            } else if !seen.contains(&s.side) {
                seen.push(s.side);
                let members: Vec<String> = self.list.iter().filter(|o| o.side == s.side).map(|o| format!("{} {}", o.name, o.score)).collect();
                parts.push(format!("{} {} ({})", colour(s.side), self.team_score(i), members.join(", ")));
            }
        }
        parts.join(", ")
    }

    /// Who has the top score, for the end's line: the team or the No Allegiance players at it
    /// ("Blue's", "bot 1 (Flint, No Allegiance)'s"), "nobody's" when every score is under 1.
    fn leaders(&self) -> String {
        let top = self.top();
        let mut who = vec![];
        for (i, s) in self.list.iter().enumerate() {
            if top < 1 || self.team_score(i) != top {
                continue;
            }
            let name = if damage::hostile(s.side, s.side) { s.name.clone() } else { colour(s.side) };
            if !who.contains(&name) {
                who.push(name);
            }
        }
        if who.is_empty() { "nobody's".to_string() } else { format!("{}'s", who.join(" and ")) }
    }

    /// One death credited (FUN_00125f40, `stats::death_counts`): the attacker's part to the
    /// record's slot (the attacking character's slot; the player's where the record carries his
    /// slot and no slot's character), the victim's to the victim's slot; A the record's slot's side,
    /// V the victim's. The line for the log: what happened and each count with its new total.
    fn credit(&mut self, d: Died) -> String {
        let v = self.of(d.victim);
        // (the player's slot is the list's first)
        let a = d.cause.by.and_then(|w| self.of(w)).or(d.cause.slot.then_some(0));
        let side_a = a.map(|i| self.list[i].side);
        let death = stats::Death {
            slot: a.is_some(),
            victim_slot: v.is_some(),
            own_slot: a.is_some() && a == v,
            attacker: d.cause.by.is_some() || d.cause.object_attacker,
            by_self: d.cause.by == Some(d.victim),
            same_team: side_a == Some(d.team),
            hostile: side_a.is_some_and(|s| damage::hostile(s, d.team)),
            self_hostile: side_a.is_some_and(|s| damage::hostile(s, s)),
            // (#884: a Molotov Mutant's own Self-Destruct that met no other; a deathmatch is all slots)
            own_burst: d.cause.own_burst == molotov::OwnBurst::Own,
        };
        let victim = v.map_or_else(|| format!("{:?}", d.victim), |i| self.list[i].name.clone());
        let what = match (a, d.cause.by) {
            _ if death.own_burst => format!("{victim} died by its own hand (Self-Destruct: no point off)"),
            // (#885: the credit's record names the mutant whose lunge met the victim's)
            (Some(i), _) if d.cause.own_burst == molotov::OwnBurst::Together => format!("{} killed {victim} (Self-Destructs together)", self.list[i].name),
            _ if death.by_self || (death.own_slot && d.cause.by.is_none()) => format!("{victim} died by its own hand"),
            (Some(i), _) => format!("{} killed {victim}{}", self.list[i].name,
                                    if death.same_team && !death.self_hostile { ", one of its own side" } else { "" }),
            (None, Some(w)) => format!("{victim} was killed by {w:?}, no slot's"),
            (None, None) if d.cause.object_attacker => format!("{victim} was killed by a turret"),
            (None, None) if d.cause.landing => format!("{victim} died of a fall, no killer"),
            (None, None) => format!("{victim} died with no killer"),
        };
        let mut counts = vec![];
        for (field, n, whose, _) in stats::death_counts(death) {
            let Some(i) = (match whose { Whose::Attacker => a, Whose::Victim => v }) else { continue };
            let s = &mut self.list[i];
            let total = match field {
                Field::Score => &mut s.score,
                Field::Kills => &mut s.kills,
                _ => &mut s.deaths,
            };
            *total += n;
            counts.push(format!("{} {} {n:+} ({})", s.name, field.name(), *total));
        }
        if counts.is_empty() {
            format!("{what}: nothing counted (no slot in the record or the victim)")
        } else {
            format!("{what}: {} (FUN_00125f40); scores: {}", counts.join(", "), self.board())
        }
    }

    /// Whether the match is over (0x893d0, its order): the top score at the score limit first, then
    /// the match's clock at the time limit; what ended it and why, for the lines.
    fn over(&self, rules: &match_rules::Rules, clock: f32) -> Option<(String, String)> {
        let top = self.top();
        let why = if rules.score_limit.is_some_and(|s| top >= s as i32) {
            "the score limit"
        } else if rules.time_limit.is_some_and(|t| clock >= t) {
            "the time limit"
        } else {
            return None;
        };
        Some((format!("the top score {top}, {} ({})", self.leaders(), self.board()), why.to_string()))
    }
}

/// FUN_0008a2b0's count for one slot this frame: its `wait` up by `dt` while its character is
/// `dead`, 0 while it isn't; true once the wait is over `RESPAWN_WAIT` (the frame it's made again),
/// the wait then back to 0.
fn due(wait: &mut f32, dead: bool, dt: f32) -> bool {
    if !dead {
        *wait = 0.0;
        return false;
    }
    *wait += dt;
    if *wait > RESPAWN_WAIT {
        *wait = 0.0;
        return true;
    }
    false
}

/// A character's old body kept for `BODY_STAYS` (`Slots::bodies`): its root, the ragdoll and all,
/// taken from it; its slide's dust gone at once (play_match.rs `take_body` takes both at once).
fn keep_body(u: &mut Player, commands: &mut Commands) -> Option<Entity> {
    if let Some(e) = u.slide_fx.take() {
        commands.entity(e).despawn();
    }
    u.loaded.take().map(|l| l.root)
}

/// The player made again for its respawn (FUN_0008ada0): a fresh character of its type
/// (`testsquad::fresh`, its side and the test hooks' marks kept) with the store emptied (the
/// grenades, medkits and items: `inventory::stock` gives its type's Medkit again as the body is
/// made), its loadout's guns (`Player::enemy`), a new follow camera (`camera::Rig::default`, its cut
/// flag set) looking level, on the clock `latest`; its brain's cover and hide points let go (as a
/// death does). Its old body is given back to keep (`keep_body`).
fn remake_player(player: &mut Player, latest: f32, mut graph: Option<&mut Graph>, commands: &mut Commands) -> Option<Entity> {
    cover::dead(player, graph.as_deref_mut());
    hide::dead(player, graph.as_deref_mut());
    let mut fresh = testsquad::fresh(player.character, player.kind, player, true);
    fresh.enemy.weapons = player.enemy.weapons.clone();
    (fresh.grenades, fresh.medkits, fresh.medkit_kind, fresh.others, fresh.stocked, fresh.item) = (vec![], 0, 0, vec![], false, None);
    fresh.rig = camera::Rig::default();
    fresh.cam_pitch = 0.0;
    fresh.sim_time = latest;
    // (#938) the new character's weapon panel opens with no sound (todo/dm-bots D2a and D2b: none at a respawn)
    fresh.panel_due = Some(weapon_panel::Start::Quiet);
    let body = keep_body(player, commands);
    *player = fresh;
    body
}

/// Bot `b`'s character made again for its respawn (FUN_0008ada0): as the match made it
/// (`play_bots::slot_bot`: its type, side and fight, its body and guns from `spawn_player`), on the
/// clock `latest`, in place of `old`, whose brain lets its cover and hide points go and whose body
/// is given back to keep.
fn remake_bot(old: &mut Player, b: &play_bots::SlotBot, latest: f32, mut graph: Option<&mut Graph>, commands: &mut Commands) -> Option<Entity> {
    cover::dead(old, graph.as_deref_mut());
    hide::dead(old, graph.as_deref_mut());
    let mut fresh = play_bots::slot_bot(b);
    fresh.sim_time = latest;
    let body = keep_body(old, commands);
    *old = fresh;
    body
}

/// The slots' credit and end: after the match's schedule (`match_rules::MatchUpdate`, itself after
/// `Update`: the frame's deaths dealt, credited in the frame of the death as FUN_00125f40 credits
/// them in the CBT_DEAD handler) and before `PostUpdate`. A schedule of its own, so the others keep
/// their order (`BF_SCHEDULE_DUMP`; testtools/captures.md).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SlotsUpdate;

/// The slots' respawns: at the frame's start, before `Update`, so the frame that shows a character
/// made again is the first to run it: its body given by that frame's `spawn_player`, its follow
/// camera cut behind it and its HUD drawn alive (made after `Update`, the frame before showed the
/// death camera's last view with the HUD coming back over it). A schedule of its own, as
/// `SlotsUpdate`.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SlotsRespawn;

/// The slots' resource, schedules and systems (added last of play.rs's plugins).
pub fn plugin(app: &mut App) {
    app.init_resource::<Slots>();
    app.init_schedule(SlotsRespawn);
    app.init_schedule(SlotsUpdate);
    let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
    order.insert_before(Update, SlotsRespawn);
    order.insert_after(match_rules::MatchUpdate, SlotsUpdate);
    app.add_systems(SlotsRespawn, respawn.run_if(in_state(AppState::Playing)));
    app.add_systems(SlotsUpdate, update.run_if(in_state(AppState::Playing)));
}

/// A deathmatch of slots after the frame's deaths (see the module notes): each credited, and the
/// match over at a limit (the fade, then `end_match` once it's done). Nothing on any other map
/// (`Slots::list` empty).
fn update(mut slots: ResMut<Slots>, (rules, state): (Option<Res<match_rules::Rules>>, Option<ResMut<match_rules::Match>>),
          mut commands: Commands, (mut fade, mut nodes): (ResMut<mission::Fade>, Query<&mut BackgroundColor>),
          (mut pause, mut orders): (ResMut<pause_menu::PauseMenu>, ResMut<squad_menu::SquadMenu>)) {
    if slots.list.is_empty() {
        return;
    }
    let slots = &mut *slots;
    let t = slots.clock;
    // FUN_00125f40: the frame's deaths, each credited to its slots
    for d in take_deaths() {
        let line = slots.credit(d);
        println!("match: t {t:.2}: {line}");
    }
    // 0x893d0, then FUN_000e0410: the match over at a limit (the score's first), in the update of
    // the kill; the end step closes the menus, sets the cutscene bit and fades to black, and the
    // results screen comes once the fade is done (`end_match`)
    let (Some(rules), Some(mut state)) = (rules, state) else { return };
    if state.over {
        return;
    }
    match slots.closing.clone() {
        None => {
            if let Some((what, why)) = slots.over(&rules, state.clock) {
                script::set_cutscene(true);
                pause.shut();
                orders.shut();
                fade.start_now([0, 0, 0], match_rules::END_FADE, true, &mut nodes);
                println!("match: t {t:.2}: {what} ({why}): a {} s fade to black, then the match's end", match_rules::END_FADE);
                slots.closing = Some((what, why));
            }
        }
        Some((what, why)) => {
            if !fade.running() {
                match_rules::end_match(&mut state, what, why, &mut commands);
            }
        }
    }
}

/// A deathmatch of slots at the frame's start (see the module notes): the match's clock for the
/// log, the old bodies' time, and each slot whose character has lain dead over `RESPAWN_WAIT` made
/// again on its point, in slot order, a bot given a new brain there from its type (`data`, the
/// game's data). Nothing on any other map (`Slots::list` empty).
fn respawn(time: Res<Time>, mut slots: ResMut<Slots>, player: Option<ResMut<Player>>, squad: Option<ResMut<Squad>>, mut commands: Commands,
           (mut reserve, mut nav, mut hits, data): (ResMut<ammo::Reserve>, ResMut<nav::Nav>, ResMut<AiHits>, Option<Res<GameData>>)) {
    if slots.list.is_empty() {
        return;
    }
    let (Some(mut player), Some(mut squad), Some(data)) = (player, squad, data) else { return };
    let slots = &mut *slots;
    let dt = frame_dt(&time);
    slots.clock += dt;
    let t = slots.clock;
    // the old bodies of the characters made again: gone at the end of their fade's time
    for b in &mut slots.bodies {
        b.1 -= dt;
    }
    slots.bodies.retain(|&(e, left)| {
        let stays = left > RUN_OUT;
        if !stays {
            commands.entity(e).try_despawn();
        }
        stays
    });
    // FUN_0008a2b0, each slot in turn: its dead character made again once it has lain dead over
    // RESPAWN_WAIT, on 0x8d530's point, measured from the others where they are now (one made again
    // before it in this frame where it was put)
    // The clock a remade character starts from: the latest at the frame's start, before the dead
    // player's clock below takes this frame's dt (the living step theirs later, in Update), so a
    // respawn never puts one character a frame ahead (#853's review)
    let latest = squad.0.iter().map(|u| u.sim_time).fold(player.sim_time, f32::max);
    for k in 0..slots.list.len() {
        let who = slots.list[k].who;
        let at = slots.list[k].bot.as_ref().and_then(|_| squad.0.iter().position(|u| u.who() == who));
        let dead = match (&slots.list[k].bot, at) {
            (None, _) => player.dead && !player.stand_in,
            (Some(_), Some(i)) => squad.0[i].dead,
            // (a bot the test tools took out of the squad: nothing to make again)
            (Some(_), None) => false,
        };
        if dead && slots.list[k].bot.is_none() {
            // (the hooks' clock runs on while the player waits, as at the test map's respawn)
            player.sim_time += dt;
        }
        let waited = slots.list[k].wait + dt;
        if !due(&mut slots.list[k].wait, dead, dt) {
            continue;
        }
        let feet = |u: &Player| u.position + Vec3::Y * GROUND;
        let others: Vec<(Vec3, String)> = slots.list.iter().enumerate().filter(|&(j, _)| j != k).filter_map(|(_, s)| match &s.bot {
            None => Some((feet(&*player), s.name.clone())),
            Some(_) => squad.0.iter().find(|u| u.who() == s.who).map(|u| (feet(u), s.name.clone())),
        }).collect();
        let places: Vec<Vec3> = others.iter().map(|o| o.0).collect();
        let (body, point, member) = match (&slots.list[k].bot, at) {
            (Some(b), Some(i)) => {
                let body = remake_bot(&mut squad.0[i], b, latest, nav.graph.as_mut(), &mut commands);
                let point = play_bots::respawn_on(&mut squad.0[i], &places, world::Body::Character);
                // (FUN_0008ada0: its brain new, FUN_00017b60, given once it stands on its new point,
                // #854)
                play_bots::give_brain(&data.0, &mut squad.0[i], b);
                (body, point, i + 1)
            }
            _ => {
                let body = remake_player(&mut player, latest, nav.graph.as_mut(), &mut commands);
                reserve.restock();
                (body, play_bots::respawn_on(&mut player, &places, world::Body::Player), 0)
            }
        };
        // (the AI's shots still on their way to the old character don't land on the new one)
        hits.0.retain(|x| x.member != member);
        if let Some(e) = body {
            slots.bodies.push((e, BODY_STAYS));
        }
        let name = &slots.list[k].name;
        match point {
            Some((n, label, at)) => {
                let near = others.iter().map(|(f, who)| (f.distance(at), who)).min_by(|x, y| x.0.total_cmp(&y.0));
                let from = near.map_or_else(|| "nobody else in the match".to_string(), |(d, who)| format!("{d:.1} m from {who}, the nearest other character"));
                println!("match: t {t:.2}: {name} respawns {waited:.2} s after its death, on {label} ({n}), {from}");
            }
            None => println!("match: t {t:.2}: {name} respawns {waited:.2} s after its death, where it died (the map has no start points)"),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use bf_viewer::bf::hash::h;

    use super::*;

    /// A deathmatch's slots: the player on `sides[0]`, bot k on `sides[k]` (a Tex each, NPC k); the
    /// results screen's tests make theirs with it too.
    pub(crate) fn slots(sides: &[u8]) -> Slots {
        let list = sides.iter().enumerate().map(|(k, &side)| Slot {
            bot: (k > 0).then(|| play_bots::SlotBot { slot: k, kind: squad_type(3), name: format!("bot {k}"), number: None, color: (side - 3) as usize, difficulty: None }),
            who: if k == 0 { Who::Squad(3) } else { Who::Npc(k as u32, squad_type(3)) },
            side,
            name: if k == 0 { "you".to_string() } else { format!("bot {k}") },
            score: 0,
            kills: 0,
            deaths: 0,
            wait: 0.0,
        }).collect();
        Slots { list, ..default() }
    }

    /// The death of slot `victim`'s character, killed by slot `by`'s (None: no attacker at all).
    fn death(s: &Slots, victim: usize, by: Option<usize>) -> Died {
        Died { victim: s.list[victim].who, team: s.list[victim].side, cause: chatter::Cause { by: by.map(|k| s.list[k].who), ..default() } }
    }

    /// (score, kills, deaths) of each slot.
    fn records(s: &Slots) -> Vec<(i32, i32, i32)> {
        s.list.iter().map(|x| (x.score, x.kills, x.deaths)).collect()
    }

    /// #887: a slot's name on the screen: the player's profile's, a bot's its character's, numbered
    /// where another bot plays the same.
    #[test]
    fn a_slots_name_is_the_profiles_or_its_characters() {
        let mut s = slots(&[3, 4, 3]);
        let bot = s.list[1].bot.as_mut().expect("a bot's slot");
        (bot.name, bot.number) = ("Feral Shaman".into(), Some(2));
        let bot = s.list[2].bot.as_mut().expect("a bot's slot");
        (bot.name, bot.number) = ("Edward Kingman".into(), None);
        assert_eq!(s.list.iter().map(|x| x.display_name("DEFAULT")).collect::<Vec<_>>(), ["DEFAULT", "Feral Shaman (2)", "Edward Kingman"]);
    }

    /// The footage's rules on the slots (todo/dm-bots; the issue's corrections): a hostile's kill
    /// +1 score +1 kill (D2a), No Allegiance against No Allegiance the same (D4), a teammate's -1 and
    /// no kill (D5), one's own hand -1 and a death (D3), a death with no killer -1 and a death (D3's
    /// fall); the victim a death each time.
    #[test]
    fn each_death_is_credited_by_the_games_rules() {
        // you Blue, bot 1 Red, bot 2 Blue, bots 3 and 4 No Allegiance
        let mut s = slots(&[3, 4, 3, 7, 7]);
        let d = death(&s, 0, Some(1));
        s.credit(d);
        assert_eq!(records(&s)[..2], [(0, 0, 1), (1, 1, 0)], "bot 1 kills you: its kill and score, your death");
        let d = death(&s, 2, Some(0));
        s.credit(d);
        assert_eq!((records(&s)[0], records(&s)[2]), ((-1, 0, 1), (0, 0, 1)), "you kill your Blue teammate: -1, no kill; its death");
        let d = death(&s, 0, Some(0));
        s.credit(d);
        assert_eq!(records(&s)[0], (-2, 0, 2), "your own hand: -1 and a death");
        let d = death(&s, 3, None);
        s.credit(d);
        assert_eq!(records(&s)[3], (-1, 0, 1), "a fall: -1 and a death");
        let d = death(&s, 4, Some(3));
        s.credit(d);
        assert_eq!((records(&s)[3], records(&s)[4]), ((0, 1, 1), (0, 0, 1)), "No Allegiance kills No Allegiance: +1 and +1");
        // a death neither slot's: nothing
        let line = s.credit(Died { victim: Who::Npc(9, 0), team: 7, cause: chatter::Cause::default() });
        assert!(line.contains("nothing counted"), "{line}");
        assert_eq!(records(&s), vec![(-2, 0, 2), (1, 1, 0), (0, 0, 1), (0, 1, 1), (0, 0, 1)]);
    }

    /// #884 (Reloaded's own, play_molotov_mutant.rs): a Molotov Mutant's death by his own
    /// Self-Destruct takes no point off, by the 500 FLAME (no attacker) or by his own cloud (himself),
    /// and counts as a death; every other death by one's own hand (his own rocket, a fall) stays -1,
    /// and a teammate his cloud kills is -1 to him and no kill, as any teammate's.
    #[test]
    fn a_self_destruct_takes_no_point_off() {
        // you Blue, bot 1 Red, bot 2 Blue
        let mut s = slots(&[3, 4, 3]);
        let own = |d: Died| Died { cause: chatter::Cause { own_burst: molotov::OwnBurst::Own, ..d.cause }, ..d };
        // bot 1's blast kills you and bot 2, and its 500 FLAME takes it: +2, its own death no point off
        for d in [death(&s, 0, Some(1)), death(&s, 2, Some(1))] {
            s.credit(d);
        }
        let line = s.credit(own(death(&s, 1, None)));
        assert!(line.starts_with("bot 1 died by its own hand (Self-Destruct: no point off): bot 1 deaths +1 (1)"), "{line}");
        assert_eq!(records(&s)[1], (2, 2, 1));
        // by its own cloud (the record names it): the same
        let line = s.credit(own(death(&s, 1, Some(1))));
        assert!(line.starts_with("bot 1 died by its own hand (Self-Destruct: no point off): bot 1 deaths +1 (2)"), "{line}");
        assert_eq!(records(&s)[1], (2, 2, 2));
        s.credit(death(&s, 1, Some(1)));
        assert_eq!(records(&s)[1], (1, 2, 3), "a rocket of its own: -1");
        s.credit(death(&s, 1, None));
        assert_eq!(records(&s)[1], (0, 2, 4), "a fall: -1");
        // bot 2's blast kills you, its own side: -1 to it and no kill (a cloud marks the record for its
        // owner alone, play_effects.rs `area_damage`, so this is a teammate's kill as any)
        let line = s.credit(death(&s, 0, Some(2)));
        assert!(line.starts_with("bot 2 killed you, one of its own side: bot 2 score -1 (-1), you deaths +1 (2)"), "{line}");
        assert_eq!((records(&s)[2], records(&s)[0]), ((-1, 0, 1), (0, 0, 2)));
    }

    /// #885 (Reloaded's own): the deaths of two Self-Destructs that met, credited at each death as the
    /// other mutant's kill (`molotov::credit`): each +1 score, +1 kill and +1 death.
    #[test]
    fn self_destructs_together_are_each_others_kills() {
        let mut s = slots(&[3, 4]);
        let together = |d: Died| Died { cause: chatter::Cause { own_burst: molotov::OwnBurst::Together, ..d.cause }, ..d };
        let line = s.credit(together(death(&s, 0, Some(1))));
        assert!(line.starts_with("bot 1 killed you (Self-Destructs together): bot 1 kills +1 (1), bot 1 score +1 (1), you deaths +1 (1)"), "{line}");
        s.credit(together(death(&s, 1, Some(0))));
        assert_eq!(records(&s), vec![(1, 1, 1), (1, 1, 1)]);
    }

    /// The record's slot from the cause: a slot's character's (a respawned bot is the same NPC), or
    /// the player's where the record carries his slot and names no character (his turret's bolt).
    #[test]
    fn the_players_turret_kill_is_his() {
        let mut s = slots(&[3, 4]);
        s.credit(Died { victim: s.list[1].who, team: 4, cause: chatter::Cause { slot: true, object_attacker: true, ..default() } });
        assert_eq!(records(&s), vec![(1, 1, 0), (0, 0, 1)]);
    }

    /// FUN_00089770 and FUN_00089830: a colour's team adds its players' scores up, a No Allegiance
    /// player scores alone, and the top score is never under 0; the limit takes the team's sum, so
    /// two Blue players at 1 each end a match to 2 (the score limit first, then the time limit:
    /// 0x893d0).
    #[test]
    fn a_colour_team_adds_its_scores_up() {
        let mut s = slots(&[3, 4, 3, 7, 7]);
        assert_eq!(s.top(), 0);
        for (k, score) in [(0, 1), (1, -3), (2, 1), (3, 1), (4, 1)] {
            s.list[k].score = score;
        }
        assert_eq!((0..5).map(|i| s.team_score(i)).collect::<Vec<_>>(), vec![2, -3, 2, 1, 1], "Blue's two added; No Allegiance alone");
        assert_eq!(s.top(), 2);
        assert_eq!(s.leaders(), "Blue's");
        let to = |score: u32, secs: Option<f32>| match_rules::Rules { score_limit: Some(score), time_limit: secs, ..default() };
        assert_eq!(s.over(&to(3, None), 0.0), None);
        assert_eq!(s.over(&to(2, None), 0.0).map(|o| o.1), Some("the score limit".to_string()), "Blue's 2, no one of them at 2");
        assert_eq!(s.over(&to(2, Some(10.0)), 30.0).map(|o| o.1), Some("the score limit".to_string()), "the score's first");
        assert_eq!(s.over(&to(5, Some(10.0)), 10.0).map(|o| o.1), Some("the time limit".to_string()));
        assert_eq!(s.over(&match_rules::Rules::default(), 1e6), None, "no limit");
        for x in &mut s.list {
            x.score = -1;
        }
        assert_eq!((s.top(), s.leaders().as_str()), (0, "nobody's"), "the top score is at least 0");
    }

    /// FUN_0008a2b0's wait: the frames' time while dead, back to 0 alive; the respawn on the frame
    /// it is over 6.0 s: a capture's 91st step of 1/15 s (90 sum to a hair under 6.0 in f32), the
    /// 91st frame after the death's, whose next frame's start counts the first.
    #[test]
    fn the_respawn_comes_once_six_seconds_are_over() {
        let dt = 1.0 / 15.0;
        let mut wait = 0.0;
        let steps = (1..=200).find(|_| due(&mut wait, true, dt));
        assert_eq!(steps, Some(91));
        assert_eq!(wait, 0.0, "back to 0 at the respawn");
        for _ in 0..50 {
            assert!(!due(&mut wait, true, dt));
        }
        assert!(!due(&mut wait, false, dt), "alive");
        assert_eq!(wait, 0.0, "alive: back to 0");
        let mut live = 0.0;
        let at = (1..=1000).find(|_| due(&mut live, true, 1.0 / 60.0)).map(|n| n as f32 / 60.0);
        assert!(at.is_some_and(|s| (6.0..6.04).contains(&s)), "60 frames a second: {at:?}");
    }

    /// 0x8d530 through play_bots.rs `respawn_on_points`: of every start point, the one whose nearest
    /// other character is the farthest, in 3D; a point someone stands on isn't left out; the earlier
    /// on a tie; the first with nobody else.
    #[test]
    fn the_respawn_point_is_the_one_farthest_from_the_others() {
        let starts: Vec<(Vec3, f32)> = [(0.0, 0.0), (40.0, 0.0), (0.0, 40.0), (-40.0, 0.0)].iter().map(|&(x, z)| (Vec3::new(x, 1.0, z), 0.0)).collect();
        let names = [h("start_point0"), h("start_point1"), h("start_point2"), h("start_point3")];
        let at = |others: &[Vec3]| {
            let mut b = Player::new(3);
            play_bots::respawn_on_points(&mut b, others, world::Body::Player, &starts, &names).map(|p| (p.0, p.1))
        };
        assert_eq!(at(&[Vec3::new(40.0, 0.0, 0.0)]), Some((3, "start_point3".to_string())), "the other side of the map");
        assert_eq!(at(&[Vec3::new(0.0, 0.0, 0.0)]), Some((1, "start_point1".to_string())), "three as far: the earliest after it");
        assert_eq!(at(&[Vec3::new(-40.0, 0.0, 0.0), Vec3::new(40.0, 0.0, 0.0)]), Some((2, "start_point2".to_string())), "the nearest of each counts");
        assert_eq!(at(&[]), Some((0, "start_point0".to_string())), "nobody else: the first");
        assert_eq!(at(&[Vec3::new(-40.0, 0.0, 0.0), Vec3::new(40.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 40.0), Vec3::new(0.0, 0.0, 0.0)]).map(|p| p.0),
                   Some(0), "every point taken: one is still had");
        let mut b = Player::new(3);
        assert_eq!(play_bots::respawn_on_points(&mut b, &[], world::Body::Player, &[], &[]), None, "no start points");
    }

    /// The player made again: a fresh one of its type at full health, alive, its store empty (its
    /// type's kit comes back as the body is made), a level camera, its side kept, on the latest
    /// clock (no body is loaded in a test: none kept). A bot made again: its slot's type, side and
    /// fight (`slot_bot`), alive, on the latest clock.
    #[test]
    fn a_dead_character_comes_back_afresh() {
        let mut world = World::new();
        let mut player = Player::new(3);
        player.team = 3;
        player.dead = true;
        player.health = 0.0;
        player.sim_time = 4.0;
        (player.medkits, player.stocked, player.grenades) = (2, true, vec![1]);
        player.cam_pitch = -0.5;
        let mut commands = world.commands();
        assert_eq!(remake_player(&mut player, 9.5, None, &mut commands), None);
        assert!(!player.dead && player.health == player.max_health, "alive at full health");
        assert!(player.medkits == 0 && !player.stocked && player.grenades.is_empty(), "the store emptied: `stock` gives the kit again");
        assert_eq!((player.team, player.character, player.sim_time, player.cam_pitch), (3, 3, 9.5, 0.0));
        // (#938) the controlled character's panel opens again, with no sound
        assert_eq!(player.panel_due, Some(super::super::weapon_panel::Start::Quiet));
        let b = play_bots::SlotBot { slot: 2, kind: squad_type(1), name: "Brutus".into(), number: None, color: match_rules::NO_ALLEGIANCE, difficulty: None };
        let mut old = play_bots::slot_bot(&b);
        (old.dead, old.health, old.sim_time) = (true, 0.0, 3.0);
        assert_eq!(remake_bot(&mut old, &b, 9.5, None, &mut commands), None);
        world.flush();
        assert!(!old.dead && old.health == old.max_health && old.sim_time == 9.5);
        assert_eq!((old.kind, old.team, old.who()), (squad_type(1), 7, Who::Npc(2, squad_type(1))));
        assert!(old.npc.is_some_and(|n| n.fight && n.id == 2), "it still fights, its slot's NPC");
    }
}
