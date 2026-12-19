//! The front end's bot squads (#420, Reloaded's own): the squad page's second team
//! (play_multiplayer_menu.rs `Teams`, carried as `Rules::squads` in play_match.rs) is a squad of
//! the game's own, put up to fight the player's, and `BF_MATCH`'s third value may add up to three
//! more (`Rules::bots`), each on a team of its own.
//!
//! Reloaded's own, not the game's: a multiplayer map places no opponents (mp1's and sdm_e40's only
//! characters are the squad's four), and #420 traced no AI opponents in the game's own match. A
//! bot is a `Player` of the squad's four types with `Player::npc`'s fight AI — the test map's NPC
//! tools' (play_testtools.rs `Npc`, `npc_ai`), a brainless level character's goals (play_goals.rs
//! `npc_fight`) — pushed into `Squad`: `spawn_player` gives it its body, weapons and clips, and
//! `update_player` drives it as it drives a test map NPC.
//!
//!  - **Its team**: the team table's TEAM1-TEAM3 (3, 4, 5: damage::BOT_TEAMS), which the game's
//!    table makes hostile to each other already. The squad's team 0 has no row against them, so a
//!    bot match adds it (`damage::set_bot_match`, Reloaded's own rule) while its map plays: the
//!    player's squad and the bots see each other as hostiles, the crosshair locks them, and a
//!    bot's death is the player's side's kill (play_match.rs `Match::deaths`).
//!  - **Where it starts** (#792, `start_match`): each squad together, the squads as far apart as
//!    the map's start points allow, by the game's own two rules for placing its players:
//!     * a squad deathmatch puts member M of team T on the start point named `start_point<T><M>`
//!       (FUN_000884b0, `TEAM_POINTS`). Every sdm map has team 0's four (start_point00-03) together
//!       in one place and team 1's (start_point10-13) in another, 68 to 423 m off. The player's
//!       squad takes team 0's (always: `Rules` carries no team the player joined, its squad comes
//!       first in `Rules::squads` whichever it was) and the other team's squad team 1's, each
//!       member the point of its number on the squad page (`own_side`; that the page's member M is
//!       the mode's entry M is an inference: what fills the mode's entries isn't traced), unless
//!       someone already stands near them (`team_spots`);
//!     * a squad with no team points (a bot squad: the game has none; the other team's on an mp
//!       map, whose start_point10-13 are a deathmatch's, spread over the map) starts where the game
//!       respawns a deathmatch player (0x8d530): its first on the free point farthest from everyone
//!       placed before it (`farthest`), the rest on the free points within TOGETHER of that one,
//!       nearest first, and past them in formation round it (`spread`), as the player's squad
//!       stands round the player's start.
//!
//!    The player starts where it always has (`player_at_start`: the map's first point, or
//!    `BF_START`'s), its squad in formation round that point, unless the squad takes its team's
//!    points; it doesn't where the player is alone (a deathmatch: the game's player 1 starts on
//!    start_point0, 0x89230, the first point of every mp map's list), on an mp map (no team points),
//!    or where a test hook (`BF_START`, `BF_TEST_GOTO`) or a squad spawn-trigger put it. The log has
//!    a line per squad (`starts: ...`: its points by name and number, how far it is from those
//!    placed before it) and the least distance between two squads. On a map with no start points
//!    (the flat floor) the squads stand in its formation, a place a character, as before #792; on
//!    one with fewer points than squads the squads past them take the farthest point again, in
//!    formation round it (no multiplayer map has so few: 15 to 26 each).
//!
//!    A squad deathmatch's next round (play_match.rs `next_round`, `start_round`) starts the squads
//!    it makes again by the same plan, with the sides swapped every other round where the player's
//!    squad took its team's points: the game's next round flips the squad deathmatch mode's +0xa4
//!    bit 0 (FUN_00088980) before both teams are made again, and FUN_000884b0 then gives team T
//!    the points of team 1 - T. Each character of the player's side goes by its own member number,
//!    whoever control was handed to (`MatchStart`); where the side took no team points, each
//!    starts where it stood at the match's start.
//!  - **What it does**: `npc_fight` walks it in to its gun's range and `npc_ai` aims and fires at
//!    a hostile in its sight (its type's sight distance and field of view), as a test map NPC set
//!    to fight: a squad stands where it starts until one of them sees an enemy.
//!
//! The squads are the game's own (game-options' `<squad>` list, the five the front end's squad
//! page offers first: Brute Force, Feral Hunting Pack, Shrike Raiders, Seer Coven, Ferguson
//! Platoon), each member the type its entry's character names in the squad's library, and
//! Reloaded's own thirteen after them (`character_class::RELOADED_SQUADS`, #795): the four squads
//! of classes (the Terrorist Cell, the Kingman Posse, the Mutant Horde and the V-Squad), each
//! member the type of its seat, and the nine presets the test map's squad menu offers too (the
//! McTavish Clan, The Red Hand, the Ferguson Militias, Ghent's Crew, the Feral Outcast Pack, the
//! Feral Colonist Pack, the Hunter Lodge, the Shrike Assault Team and the Seer Zealots), each
//! member its type with its loadout in place of its type's guns
//! (`team_squad`, `TeamSquad`). A Reloaded squad's members sit round the radar at
//! `character_class::OWN_PLACES`, the leader at Tex's place (play.rs `begin_play`); the other
//! team's keep their member numbers, as the game's squads' do.
//!
//! Test hooks: `BF_MATCH`'s third value (play_match.rs `Rules::parse`), `"0.5,10,2"` for two extra
//! squads, and its fourth and fifth the two teams' squads (`team_squad`, the squad page's rows from
//! 0: `"0.5,10,0,0,1"` with Brute Force's against the Feral Hunting Pack's, `"0.5,10,0,1,2"` the
//! Feral Hunting Pack's against the Shrike Raiders', `"0.5,10,0,9,14"` the McTavish Clan's against
//! the Feral Colonist Pack's). `BF_START=<n>` starts the player's squad at
//! point n, in formation round the player, and the other squads spread from there.
//! `BF_BOTS_START=<n>` starts them as before #792, for the recipes written then that put the player
//! beside the bots (`BF_BOTS_START=1` gives those starts back): the player's side as `BF_START`
//! leaves it, the bot squads on the map's points in list order from n on and the other team's
//! squad after them (`bots_start`), and a squad deathmatch's next rounds as before #792 too
//! (`start_round`). play_match.rs's `BF_MATCH_ROUND=<s>[@0|@1|@tie][,...]` ends the rounds at
//! those times of the match's clock with nobody dead (each next round 4 s on, after its banner,
//! #800), to look at where they start without a fight.

use std::ops::Range;

use bf_viewer::bf::hash::h;

use super::*;

/// The characters in a bot squad: the game's four to a squad (`SQUAD`), one of the squad's own
/// types each, in `CHARACTERS`' order.
pub const SQUAD_SIZE: usize = SQUAD;

/// How many bot squads the front end may add: one to each of the table's TEAM1-TEAM3.
pub const SQUADS_MAX: usize = damage::BOT_TEAMS.len();

/// A squad deathmatch's team points, by team and member: `start_point<team><member>`. The squad
/// deathmatch mode's set-up (FUN_00088490: FUN_00088610 for team 0, then team 1) makes each
/// member's record with FUN_000884b0, which names member M of team T's start point by writing
/// '0' + T and '0' + M over the last two characters of "start_point00" (0x40dba4), and
/// FUN_0008b300 makes the member there (FUN_0008b190 finds the point by that name, FUN_0008b130).
/// Member M is the mode's entry M of the team (FUN_00088610 walks the four); that the squad page's
/// member M is that entry is an inference (what fills the mode's entries isn't traced). Every sdm
/// map has both teams' four, each team's within 10.1 m of its first; the mp maps name
/// start_point10-13 too, but as a deathmatch's points, tens of metres apart (`team_spots` tells
/// them apart).
const TEAM_POINTS: [[u32; SQUAD_SIZE]; 2] = [
    [h("start_point00"), h("start_point01"), h("start_point02"), h("start_point03")],
    [h("start_point10"), h("start_point11"), h("start_point12"), h("start_point13")],
];

/// How near (m, in 3D) start points stand together: a team's four within it of the team's first
/// are a team's points (`team_spots`), and a squad without them takes the free points within it of
/// its first (`spread`); a team's point with someone already within it isn't taken. Reloaded's own:
/// the widest team in the data (sdm_e13's start_point03, 10.1 m from start_point00) and a little
/// more. A few of an mp map's points pair up within it, on two heights: mp2's start_point6 and
/// start_point11 are 7.6 m apart (2.9 m across, 7.0 m of height), mp1's start_point14 and
/// start_point15 10.0 m (7.5 m across, 6.6 m of height), so a squad can start split across two
/// heights (mp1 with three bot squads: the second on start_point14 at y 36.3 and start_point15 at
/// y 29.8, the other two round the first).
const TOGETHER: f32 = 12.0;

/// How near a start point (m, in 3D) a character stands on it: one placed there has its feet on
/// the floor under it (`put`, `player_at_start`: `stand_y` from 1 m over the point), centimetres
/// off; 1.5 m leaves room for a point over a slope. Such a point isn't free to the plan (`plan`),
/// and the log names it as where that character stands (`nearest_label`, across). Reloaded's own.
const ON_POINT: f32 = 1.5;

/// A squad `spawn_enemy` or `spawn` put into the match, for `start_match`: where its characters
/// are in `Squad` (in member order: member j plays `TeamSquad`'s type j) and the team whose
/// points it starts on where the map has them (`TEAM_POINTS`): 1 for the other team's squad,
/// None for a bot squad (the game's squad deathmatch has two teams).
#[derive(Clone, Debug, PartialEq)]
pub struct Added {
    pub at: Range<usize>,
    pub team: Option<usize>,
}

/// Put `bots` squads (up to SQUADS_MAX) into the match about to start: each of SQUAD_SIZE
/// characters of the squad's own types, on team `damage::BOT_TEAMS[s]`, set to fight. Called by
/// `begin_play` before the map plays, which then starts them (`start_match`): their bodies,
/// weapons and clips come from `spawn_player` (`spawn_unit`), as any character's. Returns each
/// squad's place in `squad`.
pub fn spawn(squad: &mut Squad, bots: usize) -> Vec<Added> {
    let mut added = vec![];
    for (s, &team) in damage::BOT_TEAMS.iter().enumerate().take(bots.min(SQUADS_MAX)) {
        added.push(Added { at: add(squad, &TeamSquad::default(), team, 1 + s * SQUAD_SIZE), team: None });
        println!("bots: squad {} of {bots}: {SQUAD_SIZE} characters on team {team}", s + 1);
    }
    added
}

/// Put the other team's squad into the match (`begin_play`): the SQUAD_SIZE members the squad page
/// picked for it (`team_squad`: their types, and a preset's loadouts), on `team`, set to fight, their
/// NPC numbers from `id` on (after the extra bot squads'). Its start is `start_match`'s, on team 1's
/// points where the map has them.
pub fn spawn_enemy(squad: &mut Squad, members: &TeamSquad, team: u8, id: usize) -> Added {
    let at = add(squad, members, team, id);
    println!("bots: the other team's squad: {SQUAD_SIZE} characters on team {team}");
    Added { at, team: Some(1) }
}

/// A squad of `members` on `team` (a type None: the slot's own type, as the campaign squad's; a
/// loadout on `enemy.weapons`, which `spawn_unit` arms it with: `inventory_of`), fighting, their NPC
/// numbers from `id`, at the end of `squad`: where they are in it. Each keeps its member number as
/// its slot (`TeamSquad::places` seats the player's side only: the other team's has no radar). Where
/// they start is `start_match`'s.
fn add(squad: &mut Squad, members: &TeamSquad, team: u8, id: usize) -> Range<usize> {
    let first = squad.0.len();
    for (j, (kind, guns)) in members.types.iter().zip(&members.guns).enumerate() {
        let mut b = Player::new(j % SQUAD);
        if let Some(k) = *kind {
            b.kind = k;
        }
        if let Some(list) = guns {
            b.enemy.weapons = Some(list.clone());
        }
        b.team = team;
        b.npc = Some(testtools::Npc { id: 1 + id as u32 + j as u32, fight: true, face: 0.0, follow: false });
        b.surface = usize::MAX;
        squad.0.push(b);
    }
    first..squad.0.len()
}

/// A team's squad as a match plays it (#795, `team_squad`): each member's type and guns, in the
/// squad page's member order (the order the join page's Select Character lists them in, which
/// `Rules::character` and `own_side` go by), and where a Reloaded squad's members sit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TeamSquad {
    /// each member's type; None: the slot's own (a type the map hasn't loaded with its model)
    pub types: [Option<u32>; SQUAD_SIZE],
    /// each member's guns in place of its type's own: a preset's loadout (`character_class::OwnSquad`,
    /// the guns the test map's squad menu gives it too: play_testsquad.rs `Preset::guns`), or for a
    /// loadout with a gun that can't be held (`gun_choice::gun_usable`) the guns of the type the
    /// member falls back on (`own_team`); None for its type's own (the game's squads and the class
    /// squads, a member whose type isn't loaded)
    pub guns: [Option<Vec<u32>>; SQUAD_SIZE],
    /// the slot (a `CHARACTERS` index: its place round the radar) each member of the player's side
    /// sits at: a Reloaded squad's `character_class::OWN_PLACES`, as the squad menu seats a preset,
    /// the leader at Tex's place (play.rs `take_team`); None for the game's squads, which play.rs
    /// `seat_squad` seats by their types' HUD slots
    pub places: Option<[usize; SQUAD_SIZE]>,
}

/// The members the squad at `place` of the front end's squad list plays as (play_menu.rs
/// `Assets2::squads`): game-options' squad deathmatch squads in the file's order
/// (`Game::option_squads`: Brute Force, Feral Hunting Pack, Shrike Raiders, Seer Coven, Ferguson
/// Platoon), each member the type its `<squad>` entry's character names (`GameCharacter::squad_type`,
/// the type of that name in the squad's library: #339), then Reloaded's thirteen
/// (`character_class::RELOADED_SQUADS`, #795: the four squads of classes, each member the type of its
/// seat, then the nine presets, each member its type with its loadout), seated at
/// `character_class::OWN_PLACES`. A type the map hasn't loaded with its model keeps its slot's own (the
/// squad menu's rule: play_testsquad.rs `presets`), and its loadout goes with it; a loadout with a gun
/// that can't be held (`gun_choice::gun_usable`: not in the data, or its model doesn't load) is
/// dropped for the guns of the type the member falls back on (`SquadMember::fallback`: a class's
/// own key, its deathmatch type or, for the V-Squad's Confed Marine since #843, its member type's
/// copy under that key with the same guns; the data's type), the member keeping its type and so its seat (`own_team`), with
/// a line ("squads: Red Hand of red_hand: loadout dropped ...") naming the gun and why. Since #832
/// each member's type is its seat's member type in "reloaded/<library>" (`SquadMember::kind`,
/// own_types.rs `own_types`: the seat's slot and skull, and the preset's loadout, which goes on
/// `guns` too).
pub fn team_squad(game: &Game, place: usize) -> Option<TeamSquad> {
    let loaded = |k: u32| game.character_type(k).is_some_and(|t| game.has_model(t));
    if let Some(s) = game.option_squads.get(place) {
        let types = std::array::from_fn(|c| s.members.get(c)
            .and_then(|a| game.option_characters.iter().find(|ch| ch.archetype == *a))
            .map(|ch| ch.squad_type)
            .filter(|&k| loaded(k)));
        return Some(TeamSquad { types, ..default() });
    }
    let s = bf_viewer::bf::character_class::RELOADED_SQUADS.get(place.checked_sub(game.option_squads.len())?)?;
    let members = s.members();
    let types: [Option<u32>; SQUAD_SIZE] = members.map(|m| game.member_type(&m).filter(|&k| loaded(k)));
    let (team, dropped) = own_team(&members, types, |g| gun_choice::gun_usable(game, g),
                                   |m| game.kind_type(m.fallback).and_then(|k| game.character_type(k)).map(|t| t.weapons.clone()));
    for (j, g, why) in dropped {
        let fallback = game.kind_type(members[j].fallback).map_or_else(|| "its type".into(), |k| game.type_label(k));
        eprintln!("squads: {} of {}: loadout dropped for {fallback}'s guns, its seat kept, as its gun {} (h_{g:08x}) can't be held: {why}",
                 members[j].name, s.library(), gun_choice::gun_label(&game.weapons, Some(g)));
    }
    Some(team)
}

/// A Reloaded squad as a match plays it (`team_squad`): `members` its members
/// (`ReloadedSquad::members`), `types` their types as found loaded with their models (each its seat's
/// member type; None: the slot's own), `held` whether a gun can be held (`gun_choice::gun_usable`),
/// `fallback_guns` the guns of the type a member falls back on (`SquadMember::fallback`, where it is
/// loaded). Each member plays its type at its place (`character_class::OWN_PLACES`) with its loadout
/// (`SquadMember::guns`, which its member type carries too) where every gun of it can be held. A
/// loadout with one that can't is dropped whole for the fallback's guns, those it played with before
/// #832 (a class's own, by its own key; the data type's; a tuned member's deathmatch type's), and the member keeps its
/// type, so its seat with it (the seat's slot and skull: own_types.rs `OwnType::make`): as on main, a
/// dropped loadout costs the loadout and nothing else (#832's review). Where the fallback isn't loaded
/// the member keeps its type's own guns, the loadout (which doesn't come about: the fallback is made
/// from the member type's own base, so it is loaded whenever the member type is). Also the dropped
/// loadouts, by member, with the gun that can't be held and why, for the log.
fn own_team(members: &[bf_viewer::bf::character_class::SquadMember; SQUAD_SIZE], types: [Option<u32>; SQUAD_SIZE],
                held: impl Fn(u32) -> Result<(), String>, fallback_guns: impl Fn(&bf_viewer::bf::character_class::SquadMember) -> Option<Vec<u32>>)
                -> (TeamSquad, Vec<(usize, u32, String)>) {
    let mut dropped = vec![];
    let guns = std::array::from_fn(|j| {
        let list = members[j].guns.filter(|g| types[j].is_some() && !g.is_empty())?;
        match list.iter().find_map(|&g| held(g).err().map(|why| (g, why))) {
            None => Some(list.to_vec()),
            Some((g, why)) => {
                dropped.push((j, g, why));
                fallback_guns(&members[j])
            }
        }
    });
    (TeamSquad { types, guns, places: Some(bf_viewer::bf::character_class::OWN_PLACES) }, dropped)
}

/// Puts `b` at the map's start point `n`, a start point a character as `player_at_start` puts the
/// player, facing its way (its feet 1 m over the point: it drops onto the floor there); with no
/// start points, in the flat floor's formation at place `n`. How every squad started before #792:
/// now only with `BF_BOTS_START` (`start_match`, and `start_round` for a squad deathmatch's next
/// round) or on a map with no start points; otherwise the match's start and its rounds are
/// `arrange`'s (`put`).
pub(super) fn place(b: &mut Player, starts: &[(Vec3, f32)], n: usize) {
    let Some(&(at, yaw)) = starts.get(n % starts.len().max(1)) else {
        place_in_formation(b, None, n);
        return;
    };
    b.position = Vec3::new(at.x, at.y + 1.0 - GROUND, at.z);
    b.fall_from = at.y;
    b.yaw = yaw;
    b.cam_yaw = yaw;
    b.prev_xz = Vec2::new(at.x, at.z);
    if let Some(npc) = b.npc.as_mut() {
        npc.face = yaw;
    }
}

/// A start point as the plan reads it: where it is (`Arena::starts`) and its name
/// (`Arena::start_names`, what `TEAM_POINTS` are looked up by).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub at: Vec3,
    pub name: u32,
}

/// Where the plan starts a character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// on start point n (its index in the map's list)
    On(usize),
    /// at formation place k (play.rs `FORMATION`, `place_in_formation`) round start point n,
    /// facing its way: a squad member with no point of its own near its squad's first
    Round(usize, usize),
}

impl Spot {
    /// The start point it's on or round.
    pub fn point(self) -> usize {
        match self {
            Spot::On(n) | Spot::Round(n, _) => n,
        }
    }
}

/// A squad the plan starts: its members' numbers (in the order their spots come back; a team's
/// member M takes start_point<team>M) and the team whose points it takes where the map has them
/// (`TEAM_POINTS`; None: none, it spreads).
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub members: Vec<usize>,
    pub team: Option<usize>,
}

/// Team `team`'s points for `members`, in their order: member M on `start_point<team><M>`
/// (FUN_000884b0), each found by its name and free (not `used`). None, so the squad spreads
/// (`spread`), where one isn't in the map, the team's four aren't together (each within TOGETHER
/// of the team's first: an mp map's start_point10-13 are a deathmatch's), or someone already stands
/// within TOGETHER of one of them (`taken`, their feet).
fn team_spots(points: &[Point], team: usize, members: &[usize], used: &[bool], taken: &[Vec3]) -> Option<Vec<Spot>> {
    let names = TEAM_POINTS.get(team)?;
    let find = |m: usize| names.get(m).and_then(|&name| points.iter().position(|p| p.name == name));
    let first = points[find(0)?].at;
    if (0..names.len()).any(|m| find(m).is_some_and(|i| points[i].at.distance(first) > TOGETHER)) {
        return None;
    }
    let mut spots = vec![];
    for &m in members {
        let i = find(m)?;
        let at = points[i].at;
        if used.get(i).copied().unwrap_or(true) || spots.contains(&Spot::On(i)) || taken.iter().any(|t| t.distance(at) <= TOGETHER) {
            return None;
        }
        spots.push(Spot::On(i));
    }
    Some(spots)
}

/// The start point for the first of a squad with no team points: of the free points (all of them
/// when none is free), the one whose nearest character placed before it (`taken`, their feet) is
/// the farthest, measured in 3D; the earlier in the map's list where two are as far; the first
/// with nobody placed. The game's own respawn rule for a deathmatch player (0x8d530, the player
/// manager's +0x84: the start point whose nearest other player's character, FUN_0008d690's squared
/// 3D distance, is the farthest, a later point taken only when strictly farther; the first point
/// with no player), here from every character placed before it, not the players' alone.
fn farthest(points: &[Point], used: &[bool], taken: &[Vec3]) -> usize {
    let free: Vec<usize> = (0..points.len()).filter(|&i| !used.get(i).copied().unwrap_or(false)).collect();
    let pool = if free.is_empty() { (0..points.len()).collect() } else { free };
    let mut best = (pool.first().copied().unwrap_or(0), f32::NEG_INFINITY);
    for &i in &pool {
        let near = taken.iter().map(|t| t.distance_squared(points[i].at)).fold(f32::INFINITY, f32::min);
        if near > best.1 {
            best = (i, near);
        }
    }
    best.0
}

/// The spots of a squad of `n` with no team points: its first on the `farthest` point, the next on
/// the free points within TOGETHER of it (nearest first, the earlier in the list where two are as
/// near: a team's or a pair of an mp map's), the rest at formation places round it.
fn spread(points: &[Point], n: usize, used: &[bool], taken: &[Vec3]) -> Vec<Spot> {
    if n == 0 || points.is_empty() {
        return vec![];
    }
    let first = farthest(points, used, taken);
    let at = points[first].at;
    let mut near: Vec<(f32, usize)> = (0..points.len())
        .filter(|&i| i != first && !used.get(i).copied().unwrap_or(false))
        .map(|i| (points[i].at.distance(at), i))
        .filter(|&(d, _)| d <= TOGETHER)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut spots = vec![Spot::On(first)];
    let mut round = 0;
    for k in 1..n {
        match near.get(k - 1) {
            Some(&(_, i)) => spots.push(Spot::On(i)),
            None => {
                spots.push(Spot::Round(first, round));
                round += 1;
            }
        }
    }
    spots
}

/// Where `groups` start, in order, each a list of spots in its members' order: a squad with a
/// team on its team's points where it may take them (`team_spots`), else spread from everyone
/// placed before it (`spread`): `taken` (the feet of the characters already in place) and the
/// squads planned before it (a formation member counted at its squad's first). A point is one
/// character's: one someone stands on (within ON_POINT) or the plan gave out isn't free, and only
/// when none is free does a squad go to the farthest of them again. The same map and squads give
/// the same spots (no randomness), so a capture repeats (#240). No points: no spots
/// (`start_match` puts them in the flat floor's formation).
pub fn plan(points: &[Point], taken: &[Vec3], groups: &[Group]) -> Vec<Vec<Spot>> {
    // (a point someone already stands on isn't free)
    let mut used: Vec<bool> = points.iter().map(|p| taken.iter().any(|t| t.distance(p.at) <= ON_POINT)).collect();
    let mut taken = taken.to_vec();
    let mut out = vec![];
    for g in groups {
        if points.is_empty() {
            out.push(vec![]);
            continue;
        }
        let spots = g.team.and_then(|t| team_spots(points, t, &g.members, &used, &taken))
            .unwrap_or_else(|| spread(points, g.members.len(), &used, &taken));
        for s in &spots {
            if let Spot::On(i) = *s {
                used[i] = true;
            }
            taken.push(points[s.point()].at);
        }
        out.push(spots);
    }
    out
}

/// The player's side's member numbers, the player's then its squad's in their order in `Squad`:
/// their slots before `seat_squad` moves them round the radar, the squad page's member order (the
/// slot plays that member's type: `begin_play`, `team_squad`), which `start_match` puts them on
/// their team's points by (member M on start_point0M; the game gives the player the member whose
/// type it picked, FUN_00088610). That the squad page's member M is the mode's entry M, whose
/// point FUN_000884b0 names, is an inference: what fills the mode's entries isn't traced. The side
/// is always team 0 (its points start_point00-03; team 1's in the rounds the sides swap):
/// `Rules` carries no team the player joined, the join page putting its team's squad first in
/// `Rules::squads` whichever it was (play_menu.rs `Menu::rules`). None, so the side starts where
/// `player_at_start` and `squad_at_start` put it, where the player is alone (`deathmatch`: the
/// game's player 1 starts on start_point0, 0x89230's table at 0x3f7ef0, which is the first point
/// of every mp map's list, as `player_at_start` puts it), its squad's spawn-triggers put it
/// (`spawned`), or a test hook does (`BF_START`, `BF_TEST_GOTO`, `BF_BOTS_START`).
pub fn own_side(player: &Player, squad: &Squad, deathmatch: bool, spawned: bool) -> Option<Vec<usize>> {
    if deathmatch || spawned || std::env::var("BF_START").is_ok() || test_goto().is_some() || bots_start().is_some() {
        return None;
    }
    Some(side_characters(player, squad))
}

/// The player's side's slots (`Player::character`), the player's then its squad's in their order
/// in `Squad`: before `seat_squad` the squad page's member numbers (`own_side`), after it the
/// radar's seats, which go with the character (`Home`).
fn side_characters(player: &Player, squad: &Squad) -> Vec<usize> {
    std::iter::once(player.character).chain(squad.0.iter().filter(|m| m.in_squad()).map(|m| m.character)).collect()
}

/// A match's start as `start_match` made it, which `begin_play` keeps for the match's rounds
/// (`start_round`, play_match.rs `next_round`). `Default`: a start with no squads put in.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct MatchStart {
    /// the player's side, a character each (the player's then its squad's)
    home: Vec<Home>,
    /// whether the side took its team's points (`arrange`): its rounds then swap the sides
    teams: bool,
    /// the squads `spawn_enemy` and `spawn` put in
    added: Vec<Added>,
}

/// A character of the player's side at the match's start (`MatchStart`): its slot
/// (`Player::character` as the radar seats it, which goes with the character: a hand-over, play.rs,
/// swaps the player with the squad member it hands control to), its member number on the squad page
/// (`own_side`; None where the side took none) and where it stood once started.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Home {
    /// its slot (`Player::character`)
    character: usize,
    /// its member number on the squad page, which its team's point goes by (`TEAM_POINTS`)
    member: Option<usize>,
    /// its feet (`Player::position` + GROUND)
    feet: Vec3,
    /// its facing (`Player::yaw`)
    yaw: f32,
}

impl MatchStart {
    /// The member numbers of the player's side as it stands now, the player's then its squad's in
    /// `Squad` order, each found by its character (a hand-over swaps the player with a squad member,
    /// the character going along). None where the side took none (`own_side`) or a character isn't
    /// one of the start's.
    fn members(&self, player: &Player, squad: &Squad) -> Option<Vec<usize>> {
        side_characters(player, squad).iter().map(|&c| self.home.iter().find(|h| h.character == c).and_then(|h| h.member)).collect()
    }
}

/// The map's start points (`Arena::starts`) and their names (`Arena::start_names`); none without
/// an arena.
fn map_points() -> (Vec<(Vec3, f32)>, Vec<u32>) {
    world::arena().map_or_else(|| (vec![], vec![]), |a| (a.starts.clone(), a.start_names.clone()))
}

/// Starts the match's squads (`begin_play`, once `spawn_enemy` and `spawn` have put them in
/// `squad`; see the module notes): the player's side on team 0's points where `side` (`own_side`)
/// has its member numbers and the map has them, then each squad of `added` by the plan (`plan`),
/// from where the player's side stands; with `BF_BOTS_START`, or on a map with no start points (or
/// no arena), as before #792 (`legacy_firsts`). Prints a line per squad and the least distance
/// between two squads (`arrange`, `log`). Returns the start for the rounds.
pub fn start_match(player: &mut Player, squad: &mut Squad, side: Option<&[usize]>, added: Vec<Added>) -> MatchStart {
    let (starts, names) = map_points();
    start_match_on(player, squad, side, added, &starts, &names, bots_start())
}

/// `start_match` on the start points `starts`, named `names` (`map_points`), `hook` the point
/// `BF_BOTS_START` names.
fn start_match_on(player: &mut Player, squad: &mut Squad, side: Option<&[usize]>, added: Vec<Added>, starts: &[(Vec3, f32)],
                  names: &[u32], hook: Option<usize>) -> MatchStart {
    // (as before #792, BF_BOTS_START's points in list order; and with no start points, the flat
    // floor's, or no arena, its formation, a place a character: `place`)
    let legacy = hook.or_else(|| starts.is_empty().then_some(1));
    if let Some(from) = legacy {
        for (g, first) in added.iter().zip(legacy_firsts(&added, from)) {
            for (j, i) in g.at.clone().enumerate() {
                place(&mut squad.0[i], starts, first + j);
            }
        }
        if starts.is_empty() {
            println!("starts: no start points: the squads in the floor's formation");
            return MatchStart { added, ..default() };
        }
    }
    let points = points_of(starts, names);
    let side = side.filter(|_| legacy.is_none());
    let (teams, home) = arrange(player, squad, starts, &points, side, false, None, &added, legacy, "");
    MatchStart { home, teams, added }
}

/// The start of a squad deathmatch's next round (play_match.rs `next_round`, once it has made the
/// player and the characters of `respawned`, their places in `squad`, afresh; `round` the new
/// round's number, 2 for the first after the start): `start`'s plan again (`start_round_on`).
/// With `BF_BOTS_START`, or no `start`, as before #792: the player on the map's first point and
/// the others on the points after it, in `respawned`'s order (`place`); with no start points,
/// where they were made.
pub fn start_round(player: &mut Player, squad: &mut Squad, start: Option<&MatchStart>, respawned: &[usize], round: u32) {
    let (starts, names) = map_points();
    if starts.is_empty() {
        return;
    }
    if let Some(start) = start.filter(|_| bots_start().is_none()) {
        start_round_on(player, squad, start, respawned, round, &starts, &names);
        return;
    }
    place(player, &starts, 0);
    for (n, &i) in respawned.iter().enumerate() {
        place(&mut squad.0[i], &starts, n + 1);
    }
    println!("starts: round {round}: the player on the map's point 0 and the {} made again on the points after it, \
              as before #792 (BF_BOTS_START)", respawned.len());
}

/// `start_round`'s plan on the start points `starts`, named `names`: the match's start again
/// (`arrange`) for its squads all of whose characters were made again, each character of the
/// player's side by its own member number however control was handed round
/// (`MatchStart::members`), with the sides swapped every other round where the side took its
/// team's points (`MatchStart::teams`): the game's next round flips the squad deathmatch mode's
/// +0xa4 bit 0 (FUN_00088980) before both teams are made again, and FUN_000884b0 then gives team T
/// the points of team 1 - T. A side that took none starts where it started the match, each
/// character where it stood (`Home`).
fn start_round_on(player: &mut Player, squad: &mut Squad, start: &MatchStart, respawned: &[usize], round: u32,
                  starts: &[(Vec3, f32)], names: &[u32]) {
    let points = points_of(starts, names);
    let swap = start.teams && round % 2 == 0;
    let groups: Vec<Added> = start.added.iter()
        .filter(|g| !g.at.is_empty() && g.at.clone().all(|i| respawned.contains(&i)))
        .cloned().collect();
    let side = start.members(player, squad);
    arrange(player, squad, starts, &points, side.as_deref(), swap, Some(&start.home), &groups, None, &format!("round {round}: "));
}

/// The map's start points for the plan: each one's place (`Arena::starts`) and name
/// (`Arena::start_names`).
fn points_of(starts: &[(Vec3, f32)], names: &[u32]) -> Vec<Point> {
    starts.iter().enumerate().map(|(i, &(at, _))| Point { at, name: names.get(i).copied().unwrap_or(0) }).collect()
}

/// Starts the player's side and the squads of `groups` and prints the lines (`start_match_on`,
/// `start_round_on`): the side on its team's points where `side` has its member numbers (the
/// player's then its squad's) and the map has them (team 0's, team 1's when `swap`), else each
/// character at its `home` where given (a round: where it stood at the match's start) or where it
/// stands; then each squad by `plan` from there (a squad with a team on that team's points, the
/// other team's when `swap`), or with `legacy` (`BF_BOTS_START`) where `place` put them already
/// (the spots for the log alone). `prefix` begins each line after `starts: ` (a round's number).
/// Returns whether the side took team points and where each of its characters stands (`Home`, with
/// its member number from `side`).
#[allow(clippy::too_many_arguments)]
fn arrange(player: &mut Player, squad: &mut Squad, starts: &[(Vec3, f32)], points: &[Point], side: Option<&[usize]>, swap: bool,
           home: Option<&[Home]>, groups: &[Added], legacy: Option<usize>, prefix: &str) -> (bool, Vec<Home>) {
    let mates: Vec<usize> = (0..squad.0.len()).filter(|&i| squad.0[i].in_squad()).collect();
    let side_team = usize::from(swap);
    // (the player's squad on its team's points: the player's member number first)
    let mine = side.filter(|m| m.len() == mates.len() + 1)
        .and_then(|m| team_spots(points, side_team, m, &vec![false; points.len()], &[]));
    if let Some(spots) = &mine {
        put(player, spots[0], starts, world::Body::Player);
        for (&i, &s) in mates.iter().zip(&spots[1..]) {
            put(&mut squad.0[i], s, starts, world::Body::Character);
        }
    } else if let Some(home) = home {
        // (each character where it stood: a hand-over has swapped the player with a squad member)
        let at = |b: &Player| home.iter().find(|h| h.character == b.character).map(|h| (h.feet, h.yaw));
        let first = at(player);
        stand(player, first);
        for &i in &mates {
            let its = at(&squad.0[i]);
            stand(&mut squad.0[i], its);
        }
    }
    let feet = |p: &Player| p.position + Vec3::Y * GROUND;
    let side_feet: Vec<Vec3> = std::iter::once(&*player).chain(mates.iter().map(|&i| &squad.0[i])).map(feet).collect();
    let planned: Vec<Vec<Spot>> = match legacy {
        // (where `place` put them, for the log)
        Some(from) => groups.iter().zip(legacy_firsts(groups, from))
            .map(|(g, first)| (0..g.at.len()).map(|j| Spot::On((first + j) % points.len())).collect()).collect(),
        None => {
            let teams: Vec<Group> = groups.iter().map(|g| Group { members: (0..g.at.len()).collect(), team: g.team.map(|t| t ^ side_team) }).collect();
            let planned = plan(points, &side_feet, &teams);
            for (g, spots) in groups.iter().zip(&planned) {
                for (i, &s) in g.at.clone().zip(spots) {
                    put(&mut squad.0[i], s, starts, world::Body::Character);
                }
            }
            planned
        }
    };
    // the log: the player's side, then each squad, as they stand now
    let who = if mates.is_empty() { "you" } else { "your squad" };
    let at_side = match &mine {
        Some(spots) => format!("{}, team {side_team}'s points", spots_label(spots, points)),
        None => {
            let how = if home.is_some() { "where it started the match" } else { "its own start" };
            match round_label(&side_feet[1..], points) {
                Some(round) => format!("{}, {} round {round}, {how}", nearest_label(side_feet[0], points), mates.len()),
                None => format!("{}, {how}", nearest_label(side_feet[0], points)),
            }
        }
    };
    let mut lines: Vec<(String, String, Vec<Vec3>)> = vec![(who.to_string(), at_side, side_feet)];
    let mut bots = 0;
    for (g, spots) in groups.iter().zip(&planned) {
        let name = match g.team {
            Some(_) => "the other team's squad".to_string(),
            None => {
                bots += 1;
                format!("bot squad {bots}")
            }
        };
        let how = match (legacy, g.team.map(|t| t ^ side_team).filter(|&t| on_team_points(spots, points, t))) {
            (Some(from), _) => format!("the map's points in list order from {from} on, as before #792 (BF_BOTS_START)"),
            (None, Some(t)) => format!("team {t}'s points"),
            (None, None) => "the farthest point from those before it".to_string(),
        };
        lines.push((name, format!("{}, {how}", spots_label(spots, points)), g.at.clone().map(|i| feet(&squad.0[i])).collect()));
    }
    log(&lines, prefix);
    let home = std::iter::once(&*player).chain(mates.iter().map(|&i| &squad.0[i])).enumerate()
        .map(|(k, p)| Home { character: p.character, member: side.and_then(|s| s.get(k).copied()), feet: feet(p), yaw: p.yaw })
        .collect();
    (mine.is_some(), home)
}

/// Puts `b` back where a character of the player's side stood at the match's start (`at`: its
/// feet and facing; None: where it is), facing that way, its camera behind it, as `put` does.
fn stand(b: &mut Player, at: Option<(Vec3, f32)>) {
    let Some((feet, yaw)) = at else { return };
    b.position = feet - Vec3::Y * GROUND;
    b.prev_xz = feet.xz();
    b.fall_from = feet.y;
    b.yaw = yaw;
    b.cam_yaw = yaw;
    if let Some(npc) = b.npc.as_mut() {
        npc.face = yaw;
    }
}

/// Whether `spots`, a squad's members 0, 1, 2 ... in order, are team `team`'s points (member M on
/// `start_point<team><M>`: `team_spots`), for the log.
fn on_team_points(spots: &[Spot], points: &[Point], team: usize) -> bool {
    let Some(names) = TEAM_POINTS.get(team) else { return false };
    !spots.is_empty() && spots.iter().enumerate().all(|(m, s)| match *s {
        Spot::On(i) => names.get(m).is_some_and(|&n| points.get(i).is_some_and(|p| p.name == n)),
        Spot::Round(..) => false,
    })
}

/// Test hook: `BF_BOTS_START=<n>` starts a match's squads as before #792, for the recipes written
/// then that put the player beside the bots (`BF_BOTS_START=1` gives their starts back): the
/// player's side where `player_at_start` and `squad_at_start` put it (`own_side`), and the other
/// squads on the map's start points in list order from point n on (`legacy_firsts`, `place`).
fn bots_start() -> Option<usize> {
    std::env::var("BF_BOTS_START").ok().and_then(|v| v.trim().parse().ok())
}

/// The start point number (`place`'s n, the map's list wrapping) of the first of each squad of
/// `added` as before #792 (`BF_BOTS_START`, and the flat floor), its members on the ones after it:
/// the bot squads one after the other from `from` on, the other team's squad after them, as
/// `spawn` and `spawn_enemy` numbered them then.
fn legacy_firsts(added: &[Added], from: usize) -> Vec<usize> {
    let bots = added.iter().filter(|g| g.team.is_none()).count();
    let mut s = 0;
    added.iter().map(|g| match g.team {
        Some(_) => from + bots * SQUAD_SIZE,
        None => {
            s += 1;
            from + (s - 1) * SQUAD_SIZE
        }
    }).collect()
}

/// Prints `arrange`'s lines: each squad (its name, where it starts, its characters' feet) and how
/// far it stands from the squads before it, then the least distance between two squads (3D,
/// between their nearest characters); `prefix` after `starts: ` (a round's number).
fn log(lines: &[(String, String, Vec<Vec3>)], prefix: &str) {
    let apart = |a: &[Vec3], b: &[Vec3]| a.iter().flat_map(|p| b.iter().map(move |q| p.distance(*q))).fold(f32::INFINITY, f32::min);
    let mut least: Option<(f32, usize, usize)> = None;
    for (n, (name, at, feet)) in lines.iter().enumerate() {
        let before = (0..n).map(|m| (apart(feet, &lines[m].2), m)).min_by(|x, y| x.0.total_cmp(&y.0));
        match before {
            Some((d, m)) => {
                println!("starts: {prefix}{name}: {at}; {d:.1} m from {}", lines[m].0);
                if least.is_none_or(|l| d < l.0) {
                    least = Some((d, m, n));
                }
            }
            None => println!("starts: {prefix}{name}: {at}"),
        }
    }
    if let Some((d, m, n)) = least {
        println!("starts: {prefix}the squads {d:.1} m apart at the least ({} and {})", lines[m].0, lines[n].0);
    }
}

/// A squad's spots for the log: each point's name and number, then how many stand round its first.
fn spots_label(spots: &[Spot], points: &[Point]) -> String {
    let on: Vec<String> = spots.iter().filter_map(|s| match *s {
        Spot::On(i) => Some(format!("{} ({i})", point_label(points[i].name))),
        Spot::Round(..) => None,
    }).collect();
    let round = spots.iter().filter(|s| matches!(s, Spot::Round(..))).count();
    if round == 0 { on.join(", ") } else { format!("{}, {round} round it", on.join(", ")) }
}

/// What the player's squad stands round, for the log (`feet`: its members' feet; None without
/// any): the point its formation is made round (`formation_point`), wherever the player stands,
/// where their middle is within TOGETHER of it, across; else that middle (a squad its
/// spawn-triggers put). Not the point nearest their middle: an sdm map's team points lie 2 to 6 m
/// apart, nearer than a formation's members stand from its point.
fn round_label(feet: &[Vec3], points: &[Point]) -> Option<String> {
    if feet.is_empty() {
        return None;
    }
    let mid = feet.iter().copied().sum::<Vec3>() / feet.len() as f32;
    let n = formation_point(points.len());
    Some(points.get(n).filter(|p| p.at.xz().distance(mid.xz()) <= TOGETHER)
        .map_or_else(|| format!("({:.1}, {:.1}, {:.1})", mid.x, mid.y, mid.z), |p| format!("{} ({n})", point_label(p.name))))
}

/// The start point (its number in the map's list of `len`) the player's squad is made in formation
/// round at a map's start: `BF_START`'s, else the first, as play.rs `squad_at_start` reads it.
fn formation_point(len: usize) -> usize {
    std::env::var("BF_START").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0) % len.max(1)
}

/// The start point a character stands on, for the log: the nearest within ON_POINT (across),
/// else where it stands.
fn nearest_label(feet: Vec3, points: &[Point]) -> String {
    points.iter().enumerate().map(|(i, p)| (p.at.xz().distance(feet.xz()), i)).filter(|&(d, _)| d <= ON_POINT)
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map_or_else(|| format!("({:.1}, {:.1}, {:.1})", feet.x, feet.y, feet.z), |(_, i)| format!("{} ({i})", point_label(points[i].name)))
}

/// A start point's name for the log: `start_point<n>` as the data names them (0 to 29, and 00 to
/// 03 for team 0's four), else its hash.
fn point_label(name: u32) -> String {
    (0..100).map(|n| format!("start_point{n}")).chain((0..10).map(|n| format!("start_point0{n}")))
        .find(|s| h(s) == name).unwrap_or_else(|| format!("h_{name:08x}"))
}

/// Puts `b` at `spot`: on its start point, its feet on the floor there (`stand_y` from 1 m over
/// it, as `player_at_start` stands the player; `body` the floors it stands on), or at its formation
/// place round it (`place_in_formation`); facing the point's way, a fighting NPC's idle facing too.
fn put(b: &mut Player, spot: Spot, starts: &[(Vec3, f32)], body: world::Body) {
    let Some(&(at, yaw)) = starts.get(spot.point()) else { return };
    match spot {
        Spot::On(_) => {
            b.position = Vec3::new(at.x, stand_y(at.x, at.z, at.y + 1.0, body) - GROUND, at.z);
            b.prev_xz = Vec2::new(at.x, at.z);
        }
        Spot::Round(_, k) => place_in_formation(b, Some((at, yaw)), k),
    }
    b.fall_from = b.position.y + GROUND;
    b.yaw = yaw;
    b.cam_yaw = yaw;
    if let Some(npc) = b.npc.as_mut() {
        npc.face = yaw;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three squads are the game's four characters each, on the table's TEAM1, TEAM2 and TEAM3,
    /// all fighting and none of them a squad slot (they can't be handed control or walked into
    /// the formation), each with an NPC number of its own.
    #[test]
    fn bot_squads_are_four_fighting_characters_a_team() {
        let mut squad = Squad::default();
        let added = spawn(&mut squad, 3);
        assert_eq!(squad.0.len(), 3 * SQUAD_SIZE);
        for (s, &team) in damage::BOT_TEAMS.iter().enumerate() {
            let of = squad.0.iter().filter(|b| b.team == team).count();
            assert_eq!(of, SQUAD_SIZE, "squad {} is on team {team}", s + 1);
            assert_eq!(added[s], Added { at: s * SQUAD_SIZE..(s + 1) * SQUAD_SIZE, team: None }, "where squad {} is", s + 1);
        }
        assert!(squad.0.iter().all(|b| b.npc.is_some_and(|n| n.fight)), "every one fights");
        assert!(squad.0.iter().all(|b| !b.in_squad()), "none is a squad slot");
        let mut ids: Vec<u32> = squad.0.iter().filter_map(|b| b.npc.map(|n| n.id)).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 3 * SQUAD_SIZE, "a number each");
    }

    /// The other team's squad plays the types the squad page picked for it, on its team, fighting
    /// (play_bots.rs `spawn_enemy`), and starts on team 1's points.
    #[test]
    fn the_other_team_plays_the_types_it_is_given() {
        let mut squad = Squad::default();
        let added = spawn_enemy(&mut squad, &TeamSquad { types: [Some(7), Some(8), Some(9), Some(10)], ..default() }, damage::BOT_TEAMS[0], 1);
        assert_eq!(squad.0.len(), SQUAD_SIZE);
        assert_eq!(added, Added { at: 0..SQUAD_SIZE, team: Some(1) });
        assert_eq!(squad.0.iter().map(|b| b.kind).collect::<Vec<_>>(), [7, 8, 9, 10]);
        assert!(squad.0.iter().all(|b| b.enemy.weapons.is_none()), "their types' own guns");
        assert!(squad.0.iter().all(|b| b.team == damage::BOT_TEAMS[0] && b.npc.is_some_and(|n| n.fight)));
        assert!(squad.0.iter().all(|b| !b.in_squad()), "none is a squad slot");
    }

    /// A preset on the other team (#795): each member its type and its loadout, in the squad page's
    /// member order; a member of its type's own guns has none put on it. Its members keep their
    /// member numbers as their slots (only the player's side is seated round the radar).
    #[test]
    fn the_other_team_carries_its_loadouts() {
        const A: &[u32] = &[0xAAAA_0001];
        const B: &[u32] = &[0xBBBB_0001, 0xBBBB_0002];
        let members = TeamSquad { types: [Some(7), Some(8), Some(9), None], guns: [Some(A.to_vec()), None, Some(B.to_vec()), None], places: Some([3, 1, 0, 2]) };
        let mut squad = Squad::default();
        spawn_enemy(&mut squad, &members, damage::BOT_TEAMS[0], 1);
        assert_eq!(squad.0.iter().map(|b| b.enemy.weapons.clone()).collect::<Vec<_>>(),
                   [Some(A.to_vec()), None, Some(B.to_vec()), None]);
        assert_eq!(squad.0.iter().map(|b| b.character).collect::<Vec<_>>(), [0, 1, 2, 3]);
        assert_eq!(squad.0[3].kind, Player::new(3).kind, "a type not loaded: the slot's own");
    }

    /// A member whose loadout has a gun that can't be held keeps its seat (#832's review): it plays
    /// its type still (its seat's member type, with the seat's slot and skull) at its place, and
    /// carries the guns of the type it falls back on (here its fallback's key stands for them) in place
    /// of the loadout, which is dropped whole; the others carry their loadouts, and a member of no
    /// type none (its slot's own).
    #[test]
    fn a_dropped_loadout_keeps_the_seat() {
        use bf_viewer::bf::character_class::{MemberKind, OWN_PLACES, RELOADED_SQUADS};
        let clan = RELOADED_SQUADS.iter().find(|s| s.library() == "mctavish_clan").expect("the McTavish Clan");
        let members = clan.members();
        assert!(members.iter().all(|m| m.guns.is_some_and(|g| !g.is_empty())), "each of the four has a loadout");
        let bad = members[1].guns.unwrap()[0];
        assert!(members.iter().enumerate().all(|(j, m)| j == 1 || !m.guns.unwrap().contains(&bad)), "the Terrorist's gun alone");
        let types = [Some(0x11), Some(0x22), Some(0x33), None];
        let held = |g: u32| if g == bad { Err("its model doesn't load".to_string()) } else { Ok(()) };
        let fallback_guns = |m: &bf_viewer::bf::character_class::SquadMember| match m.fallback {
            MemberKind::Key(k) => Some(vec![k]),
            MemberKind::Named(_) => Some(vec![0]),
        };
        let (team, dropped) = own_team(&members, types, held, fallback_guns);
        assert_eq!(team.types, types, "each keeps its type: its seat's member type");
        assert_eq!(team.places, Some(OWN_PLACES));
        let MemberKind::Key(terrorist) = members[1].fallback else { panic!("the Terrorist falls back on the class's deathmatch type") };
        assert_eq!(team.guns, [members[0].guns.map(<[u32]>::to_vec), Some(vec![terrorist]), members[2].guns.map(<[u32]>::to_vec), None]);
        assert_eq!(dropped, vec![(1, bad, "its model doesn't load".to_string())]);
        let (all, none) = own_team(&members, types, |_| Ok(()), fallback_guns);
        assert_eq!((all.guns[1].as_deref(), none), (members[1].guns, vec![]), "a loadout that can be held: carried");
    }

    /// As many squads as asked, up to the three teams; past them it stops at three.
    #[test]
    fn as_many_squads_as_asked() {
        let mut squad = Squad::default();
        spawn(&mut squad, 2);
        assert_eq!(squad.0.len(), 2 * SQUAD_SIZE);
        assert!(squad.0.iter().all(|b| b.team != damage::BOT_TEAMS[2]), "no third squad's team");
        let mut squad = Squad::default();
        assert_eq!(spawn(&mut squad, SQUADS_MAX + 6).len(), SQUADS_MAX);
        assert_eq!(squad.0.len(), SQUADS_MAX * SQUAD_SIZE);
    }

    /// Start points of `list` (name, x, z) on flat ground, in that order.
    fn points(list: &[(&str, f32, f32)]) -> Vec<Point> {
        list.iter().map(|&(name, x, z)| Point { at: Vec3::new(x, 0.0, z), name: h(name) }).collect()
    }

    /// An sdm map's points as sdm_e34 lists them (sorted by name): team 0's four together, team
    /// 1's 100 m off, then five more spread round them and start_point8 and 9.
    fn sdm() -> Vec<Point> {
        points(&[("start_point00", 0.0, 0.0), ("start_point01", 3.0, 0.0), ("start_point02", 0.0, 3.0), ("start_point03", 3.0, 3.0),
                 ("start_point10", 100.0, 0.0), ("start_point11", 103.0, 0.0), ("start_point12", 100.0, 3.0), ("start_point13", 103.0, 3.0),
                 ("start_point14", 50.0, 10.0), ("start_point15", 40.0, -60.0), ("start_point16", 60.0, 70.0), ("start_point17", 20.0, 40.0),
                 ("start_point18", 80.0, 40.0), ("start_point8", 50.0, -10.0), ("start_point9", -40.0, 60.0)])
    }

    /// The least distance between two squads' spots (their points; a formation member at its
    /// squad's first).
    fn least_apart(points: &[Point], squads: &[Vec<Spot>]) -> f32 {
        let mut least = f32::INFINITY;
        for (a, x) in squads.iter().enumerate() {
            for y in &squads[a + 1..] {
                for s in x {
                    for t in y {
                        least = least.min(points[s.point()].at.distance(points[t.point()].at));
                    }
                }
            }
        }
        least
    }

    /// A squad deathmatch's two squads start on their teams' points, member M on
    /// start_point<team>M (FUN_000884b0), whatever order the members come in.
    #[test]
    fn each_team_starts_on_its_own_points() {
        let points = sdm();
        let groups = [Group { members: vec![3, 0, 1, 2], team: Some(0) }, Group { members: vec![0, 1, 2, 3], team: Some(1) }];
        let spots = plan(&points, &[], &groups);
        assert_eq!(spots[0], [Spot::On(3), Spot::On(0), Spot::On(1), Spot::On(2)], "the player's squad: Tex, member 3, on start_point03");
        assert_eq!(spots[1], [Spot::On(4), Spot::On(5), Spot::On(6), Spot::On(7)], "the other team's on start_point10-13");
        assert!(on_team_points(&spots[1], &points, 1), "the log calls them team 1's");
        assert!(least_apart(&points, &spots) >= 97.0);
    }

    /// Bot squads spread from the player's squad: each squad's first on the point farthest from
    /// everyone placed before it, its others on the free points near it or in formation round it;
    /// every squad together and the squads far apart, the same each time.
    #[test]
    fn bot_squads_start_far_apart_and_together() {
        let points = sdm();
        let mine: Vec<Vec3> = points[..4].iter().map(|p| p.at).collect();
        let groups = vec![Group { members: vec![0, 1, 2, 3], team: None }; 3];
        let spots = plan(&points, &mine, &groups);
        // the first: team 1's four, 100 m off (start_point11 and start_point13 tie at 100 m from
        // the nearest of the squad: the earlier, 11, is its first), the other three nearest first
        assert_eq!(spots[0], [Spot::On(5), Spot::On(4), Spot::On(7), Spot::On(6)]);
        // the second: start_point16 (60, 70), 78.0 m from the nearest placed (start_point12); the
        // third: start_point15 (40, -60), 70.5 m from start_point01
        assert_eq!((spots[1][0], spots[2][0]), (Spot::On(10), Spot::On(9)));
        for squad in &spots {
            let first = points[squad[0].point()].at;
            assert!(squad.iter().all(|s| points[s.point()].at.distance(first) <= TOGETHER), "together: {squad:?}");
            assert_eq!(squad.len(), SQUAD_SIZE);
        }
        assert!(spots[1][1..].iter().all(|s| matches!(s, Spot::Round(10, _))), "no point near start_point16: in formation round it");
        let mut all = vec![vec![Spot::On(0), Spot::On(1), Spot::On(2), Spot::On(3)]];
        all.extend(spots.iter().cloned());
        assert!(least_apart(&points, &all) > 70.0, "{}", least_apart(&points, &all));
        assert_eq!(plan(&points, &mine, &groups), spots, "the same each time");
    }

    /// An mp map's start_point10-13 are a deathmatch's, spread over the map: no team's points, so
    /// the other team's squad spreads (the farthest point, the rest in formation round it).
    #[test]
    fn a_deathmatch_maps_points_are_no_teams() {
        let points = points(&[("start_point0", 0.0, 0.0), ("start_point1", 0.0, 80.0), ("start_point10", 0.0, 50.0),
                              ("start_point11", 50.0, 0.0), ("start_point12", -50.0, 0.0), ("start_point13", 0.0, -50.0)]);
        let spots = plan(&points, &[Vec3::ZERO], &[Group { members: vec![0, 1, 2, 3], team: Some(1) }]);
        assert_eq!(spots[0], [Spot::On(1), Spot::Round(1, 0), Spot::Round(1, 1), Spot::Round(1, 2)]);
        assert!(!on_team_points(&spots[0], &points, 1));
        // (spread onto start_point10 alone: not team 1's points either, for the log)
        assert!(!on_team_points(&[Spot::On(2), Spot::Round(2, 0)], &points, 1));
        // and an sdm map's team 1 with someone standing among its points: spread too
        let points = sdm();
        let spots = plan(&points, &[Vec3::new(101.0, 0.0, 1.0)], &[Group { members: vec![0, 1, 2, 3], team: Some(1) }]);
        assert!(spots[0].iter().all(|s| !(4..8).contains(&s.point())), "{spots:?}");
    }

    /// A map with fewer points than squads still starts everyone: the squads past its points take
    /// the farthest again, in formation round it; one with none plans nothing (the flat floor's
    /// formation is `start_match`'s).
    #[test]
    fn fewer_points_than_squads_still_starts_everyone() {
        let points = points(&[("start_point0", 0.0, 0.0), ("start_point1", 60.0, 0.0)]);
        let groups = vec![Group { members: vec![0, 1, 2, 3], team: None }; 3];
        let spots = plan(&points, &[Vec3::ZERO], &groups);
        assert_eq!(spots[0], [Spot::On(1), Spot::Round(1, 0), Spot::Round(1, 1), Spot::Round(1, 2)]);
        assert!(spots.iter().all(|s| s.len() == SQUAD_SIZE), "{spots:?}");
        assert_eq!(plan(&[], &[Vec3::ZERO], &groups), vec![Vec::<Spot>::new(); 3]);
    }

    /// Where a character stands, across (x, z).
    fn across(p: &Player) -> Vec2 {
        p.position.xz()
    }

    /// The player (member 3) and its three on an sdm map, the other team's squad put in after them.
    fn sdm_match() -> (Player, Squad, Vec<Added>) {
        let mut squad = Squad(vec![Player::new(0), Player::new(1), Player::new(2)]);
        let added = vec![spawn_enemy(&mut squad, &TeamSquad::default(), damage::BOT_TEAMS[0], 1)];
        (Player::new(3), squad, added)
    }

    /// `points` as the arena has them (`map_points`): each one's place and facing, and its name.
    fn arena_of(points: &[Point]) -> (Vec<(Vec3, f32)>, Vec<u32>) {
        (points.iter().map(|p| (p.at, 0.0)).collect(), points.iter().map(|p| p.name).collect())
    }

    /// Every character of `squad`, as `next_round` makes them all again (`start_round`'s
    /// `respawned`).
    fn all(squad: &Squad) -> Vec<usize> {
        (0..squad.0.len()).collect()
    }

    /// A squad deathmatch's rounds start by the match's plan, the sides swapped every other round
    /// (FUN_00088980 flips the mode's side bit; FUN_000884b0 then gives team T team 1 - T's
    /// points): round 2 puts the player's squad on start_point10-13, member M on start_point1M, and
    /// the other team's on start_point00-03; round 3 puts them back.
    #[test]
    fn the_sides_swap_every_other_round() {
        let points = sdm();
        let (starts, names) = arena_of(&points);
        let (mut player, mut squad, added) = sdm_match();
        let start = start_match_on(&mut player, &mut squad, Some(&[3, 0, 1, 2]), added, &starts, &names, None);
        assert!(start.teams, "team 0's points");
        let at = |i: usize| points[i].at.xz();
        assert_eq!(across(&player), at(3), "the player, member 3, on start_point03");
        assert_eq!(squad.0[..3].iter().map(across).collect::<Vec<_>>(), [at(0), at(1), at(2)]);
        assert_eq!(squad.0[3..].iter().map(across).collect::<Vec<_>>(), [at(4), at(5), at(6), at(7)], "the other team on team 1's");
        let respawned = all(&squad);
        start_round_on(&mut player, &mut squad, &start, &respawned, 2, &starts, &names);
        assert_eq!(across(&player), at(7), "round 2: the player on start_point13");
        assert_eq!(squad.0[..3].iter().map(across).collect::<Vec<_>>(), [at(4), at(5), at(6)]);
        assert_eq!(squad.0[3..].iter().map(across).collect::<Vec<_>>(), [at(0), at(1), at(2), at(3)], "the other team on team 0's");
        start_round_on(&mut player, &mut squad, &start, &respawned, 3, &starts, &names);
        assert_eq!(across(&player), at(3), "round 3: back on start_point03");
        assert_eq!(across(&squad.0[3]), at(4));
    }

    /// Each character of the player's side starts a round on its own member's point however
    /// control was handed round: the radar's seats (`seat_squad`) give the slots other numbers than
    /// the squad page's members, and a hand-over (play.rs) swaps the player with a squad member.
    #[test]
    fn a_round_starts_each_character_on_its_own_point_after_a_hand_over() {
        let points = sdm();
        let (starts, names) = arena_of(&points);
        let (mut player, mut squad, added) = sdm_match();
        // (seated: the player, member 3, in slot 1; members 0, 1 and 2 in slots 2, 3 and 0)
        player.character = 1;
        for (m, c) in squad.0[..3].iter_mut().zip([2, 3, 0]) {
            m.character = c;
        }
        let start = start_match_on(&mut player, &mut squad, Some(&[3, 0, 1, 2]), added, &starts, &names, None);
        let at = |i: usize| points[i].at.xz();
        assert_eq!(across(&player), at(3), "the player, member 3, on start_point03");
        // (the player hands control to member 1, in slot 3)
        std::mem::swap(&mut player, &mut squad.0[1]);
        let respawned = all(&squad);
        start_round_on(&mut player, &mut squad, &start, &respawned, 3, &starts, &names);
        assert_eq!(across(&player), at(1), "member 1 on start_point01");
        assert_eq!(squad.0[..3].iter().map(across).collect::<Vec<_>>(), [at(0), at(3), at(2)], "member 3 on start_point03");
    }

    /// A side that takes no team points (here an mp map's: none) starts each round where it
    /// started the match, each character where it stood wherever it died and whoever has control,
    /// and the other squads spread from it as at the start.
    #[test]
    fn a_side_without_team_points_starts_each_round_where_it_started() {
        let points = points(&[("start_point0", 0.0, 0.0), ("start_point1", 0.0, 80.0), ("start_point10", 0.0, 50.0),
                              ("start_point11", 50.0, 0.0), ("start_point12", -50.0, 0.0), ("start_point13", 0.0, -50.0)]);
        let (starts, names) = arena_of(&points);
        let (mut player, mut squad, added) = sdm_match();
        player.position = Vec3::new(1.0, 0.0, 2.0) - Vec3::Y * GROUND;
        for (k, m) in squad.0[..3].iter_mut().enumerate() {
            m.position = Vec3::new(-1.0 - k as f32, 0.0, 3.0) - Vec3::Y * GROUND;
        }
        let start = start_match_on(&mut player, &mut squad, Some(&[3, 0, 1, 2]), added, &starts, &names, None);
        assert!(!start.teams, "no team points");
        let first: Vec<Vec2> = squad.0[3..].iter().map(across).collect();
        assert_eq!(first[0], points[1].at.xz(), "the other team on the farthest point");
        // (they die elsewhere and control goes to member 0; the next round, unswapped:
        // `start_round_on` swaps only a side on team points)
        player.position = Vec3::new(30.0, 0.0, 30.0);
        squad.0[1].position = Vec3::new(-30.0, 0.0, 10.0);
        std::mem::swap(&mut player, &mut squad.0[0]);
        let respawned = all(&squad);
        start_round_on(&mut player, &mut squad, &start, &respawned, 2, &starts, &names);
        assert_eq!(across(&squad.0[0]), Vec2::new(1.0, 2.0), "member 3, the first player, back where it started");
        assert_eq!(across(&player), Vec2::new(-1.0, 3.0), "member 0 back where it started");
        assert_eq!(across(&squad.0[1]), Vec2::new(-2.0, 3.0));
        assert_eq!(squad.0[3..].iter().map(across).collect::<Vec<_>>(), first, "the other team as at the start");
    }

    /// BF_BOTS_START's numbering, as before #792: the bot squads one after the other from the
    /// hook's point on, the other team's squad (spawned first) after them.
    #[test]
    fn the_old_starts_number_the_bots_first() {
        let enemy = Added { at: 0..4, team: Some(1) };
        let bot = |s: usize| Added { at: 4 + 4 * s..8 + 4 * s, team: None };
        assert_eq!(legacy_firsts(&[enemy.clone(), bot(0), bot(1)], 1), [9, 1, 5]);
        assert_eq!(legacy_firsts(&[enemy], 1), [1], "no bots: the other team's right after the player's");
        assert_eq!(legacy_firsts(&[bot(0), bot(1), bot(2)], 4), [4, 8, 12]);
    }

    /// The log names the data's start points (the two-digit team points and the single-digit
    /// ones apart) and gives any other its hash.
    #[test]
    fn start_points_are_named_in_the_log() {
        assert_eq!(point_label(h("start_point03")), "start_point03");
        assert_eq!(point_label(h("start_point3")), "start_point3");
        assert_eq!(point_label(h("start_point29")), "start_point29");
        assert_eq!(point_label(0x1234_5678), "h_12345678");
    }
}
