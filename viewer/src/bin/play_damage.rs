//! The damage a character takes (#127): default.xbe's path from a hit to the hit points, read by
//! the analyst in todo/damage-factor/answer.md (every function cited is in
//! docs/code-map/README.md), checked against the takes' HP logs of #35, #73 and #115.
//!
//!  1. **The roll** (FUN_0022c940): Damage min + U x (max - min), then x a character shooter's
//!     skill's +0xec (`Hit::skill`, play_skills.rs `roll_factor`: Flint's x2 on 15% of her rolls
//!     while her targeting is on, x1.5 scoped; 1 for the others), a missile's blast's own roll
//!     too; then each of the shooter's modifiers' +0x10 (char+0x55c: `Hit::power`,
//!     play_powerups.rs `roll_factor`: BRUTE POWER's x2 while it lasts, #15). The Hat's factor
//!     (char+0x754, FUN_001478d0) isn't in the demo.
//!  2. **The hit record** (FUN_0022c4d0): a direct hit takes the roll, a blast's share its part
//!     of the blast's roll (play_missile.rs), then x the hit factor:
//!     - an instant ray (FUN_00230040): its range falloff (play_shots.rs) x FUN_00125940;
//!     - a projectile (FUN_002278e0): the missile's +0x1cc (always 1.0) x FUN_00125940;
//!     - a blast's share: 1 (FUN_00224a90 passes 0 to FUN_00224320).
//!
//!     FUN_00125940 is the victim type's `damage-multiplier` (h_e7e9fcd3, type+0x220: 0.62 for
//!     the campaign squad, 1 for the Shrikes and the deathmatch squad) x the `Damage` of the bone
//!     whose hit part was struck (`struck_bone`: the head x5, or x3 for Brutus and the hounds;
//!     upper arms x0.8; forearms and calves x0.5; the rest x1). Then x0.7 when the shooter and
//!     the victim are both the squad's (FUN_0004b9c0), the shooter's own blast included (in a
//!     deathmatch of slots, #852, each player is a squad alone, whatever its colour:
//!     `same_squad`). Not for
//!     a turret's bolt or ray (`Hit::share`, #494): FUN_0004b9c0 wants two characters, a bolt's
//!     attacker is the turret object (FUN_0022bac0, 0x22bb84-0x22bb96) and a ray's is null
//!     (FUN_00230040 writes 0 to hit+0x34, 0x23018d-0x230194), which FUN_0022c4d0 passes over
//!     before it asks (0x22c8ac-0x22c8b1).
//!  3. **The victim** (0x125600, a character's combat-target vtable slot 0, 0x39ddcc). Every hit
//!     on a character goes through it: a weapon's hit or blast (MSG_DAMAGE from the weapon's
//!     handler 0x22d0b0), a damage area (FUN_0021ade0), a fall (FUN_0012b740), FUN_00223160 (a
//!     charge). It takes x (1 - 0.1n) for a victim on an enemy team and x (1 + 0.1n) for the
//!     squad's, n the difficulty (`Difficulty`; STANDARD -4: enemies x1.4, the squad x0.6); then
//!     its skill's factor (vtable +0xd8 at 0x125747, `Hit::victim_skill`: Brutus's Vengar 0.85
//!     while on, #122, play_skills.rs `damage_factor`); then each of its modifiers' +0x14
//!     (char+0x55c, at 0x12573f: `Hit::victim_power`, play_powerups.rs `damage_factor`: FORCE
//!     POWER's x0.5 on every hit but a BLADED one, #15); then FUN_002232d0's factor for the damage
//!     type (h_142be76f, `CharacterType::vulnerability`).
//!     The victim's data is its character type's (`Player::kind`, #128): its hit parts, its
//!     factors, and its damage-multiplier when its squad slot has none of its own. Only the
//!     trainer's `!hit` calls FUN_002232d0 directly (the one direct call is 0x1257c0, in
//!     0x125600 itself), so older xemu logs of it carry no step.
//!
//! What uses it: play.rs's shots (the player's and the AI's) and falls, play_missile.rs's direct
//! hits and blasts, the grenades (play_grenade.rs, play_energy.rs, play_sonic.rs, play_gas.rs),
//! the scenery's damage areas (play_scenery.rs) and the liquids (play_liquids.rs: DTYPE_FLAME
//! through 0x125600, #152). The grenades keep their own rules (their
//! shares aren't the game's yet: #112, grenades/damage-and-hud.md); their amounts fitted to the
//! recordings on a squad victim are divided by the recordings' step (`footage_squad_step`), so on
//! STANDARD they come out as measured. Not stepped: the test hooks' kills (BF_TEST_DIE, the test
//! map's suicide and instant kill).
//!
//! `BF_DIFFICULTY=<standard|hard|brutal|n>` sets the difficulty; without it the missions and the
//! test map play STANDARD and the multiplayer maps none, n = 0, as read live in a match
//! (`Difficulty::for_session`).
//! `BF_COMBAT_LOG=1` prints each hit with its factors (`Hit::report`), before play.rs's `hurt`
//! line with the hit points left. `BF_HIT_PARTS=1` draws every standing character's hit parts
//! (`draw_hit_parts`).

use super::*;
use bf_viewer::bf::character::{sphere_union, LEVEL_DEATHMATCH, LEVEL_SQUAD_DEATHMATCH};
use bf_viewer::bf::character_type::HitBone;
use bf_viewer::bf::hash::h;

/// 0x125600's step per level of difficulty (0x3a4ff0 = 0.1): 1 - 0.1n or 1 + 0.1n (the 1 is
/// 0x3a4f78).
const STEP_PER_LEVEL: f32 = 0.1;
/// The team table at 0x3ffd80 (read from default.xbe): row t, column k is 1 when team t is
/// hostile to team k. Rows (the ALIGN_ names at 0x3bc94c): 0 CONFEDERATION (the squad), 1 SHRIKE
/// (the enemies), 2 NEUTRAL, 3-6 TEAM1-TEAM4 (hostile to each other: a deathmatch's four colours,
/// Blue to Yellow, as the mode's set-up gives each player its join page team + 3, 0x89080 at
/// 0x8913a `lea esi,[eax+3]`: `deathmatch_side`), 7 PC_NO_TEAM (a deathmatch's No Allegiance,
/// hostile to itself), 8 HOSTILE, 9 SEER_SLAVE.
const TEAM_TABLE: [[u8; 10]; 10] = [
    [0, 1, 0, 0, 0, 0, 0, 1, 1, 0],
    [1, 0, 0, 1, 1, 1, 1, 1, 1, 0],
    [0, 0, 0, 0, 0, 0, 0, 1, 0, 0],
    [0, 1, 0, 0, 1, 1, 1, 1, 1, 0],
    [0, 1, 0, 1, 0, 1, 1, 1, 1, 0],
    [0, 1, 0, 1, 1, 0, 1, 1, 1, 0],
    [0, 1, 0, 1, 1, 1, 0, 1, 1, 0],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 0, 1, 1, 1, 1, 1, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 1, 0, 0],
];
/// The squad's team (`Player::team`; the table's CONFEDERATION row).
const SQUAD_TEAM: u8 = 0;
/// FUN_0022c4d0: a hit by one of the squad on one of the squad (FUN_0004b9c0: both characters
/// with a squad, +0x59c, one in the other's, FUN_0005beb0; the shooter's own blast on themselves
/// too) deals this share, and posts EVT_SHOT_BLOCKED_BY_FRIEND (34) to the shooter. A hit whose
/// attacker is no character takes none of it and sends no message: a turret's bolt (its attacker
/// the turret object) or ray (null), `Hit::share`, #494.
pub const FRIENDLY: f32 = 0.7;
/// The menu's three difficulties, by their place in `Game::difficulty_settings`: the SELECT
/// DIFFICULTY menu (FUN_000f13c0) stores game-options +0x50 (`easy`) for STANDARD (button
/// h_087c40bb, "For the novice"), +0x54 (`normal`) for HARD (h_e4969005) and +0x58 (`hard`) for
/// BRUTAL (h_10839388).
const MENU: [&str; 3] = ["STANDARD", "HARD", "BRUTAL"];
/// The takes were played on STANDARD, the menu's first: the agent's profile's campaign was
/// started on it (#110), and both sides of every HP log fit its n (answer.md: enemies x1.397 to
/// x1.406, the squad x0.6).
const FOOTAGE: usize = 0;
/// How far (m) a shot is followed past where it met a standing body's cylinder in search of the
/// hit part it struck: across the cylinder (2 x BODY_RADIUS) and an arm held out beyond it (the
/// squad's forearm surfaces reach 0.9 m from the hips in the bind pose). The demo's.
const THROUGH: f32 = 1.5;
/// A shot that passes the cylinder between the hit parts: the points along its way through the
/// body (BODY_RADIUS x 2) it's measured from, to find the nearest part. The demo's.
const CHORD_STEPS: usize = 8;
/// BF_HIT_PARTS's colours (the demo's): a part by its bone's Damage, the head's x5 (or x3) red,
/// the upper arms' x0.8 yellow, the forearms' and calves' x0.5 cyan, the x1 rest white.
const PART_COLOURS: [(f32, Color); 4] = [(2.0, Color::srgb(1.0, 0.2, 0.2)), (0.95, Color::WHITE), (0.7, Color::srgb(1.0, 0.85, 0.2)),
                                         (0.0, Color::srgb(0.2, 0.9, 1.0))];
/// The bones the campaign's motion sets list in `<collision>` (names recovered by hashing,
/// answer.md), for the log.
const HIT_BONE_NAMES: [&str; 11] = ["Bip01", "Bip01 Spine2", "Bip01 Head", "Bip01 L Thigh", "Bip01 R Thigh", "Bip01 L Calf",
                                    "Bip01 R Calf", "Bip01 L UpperArm", "Bip01 R UpperArm", "Bip01 L Forearm", "Bip01 R Forearm"];

/// The difficulty the demo plays at, n (0x7c720, the game session's vtable +0x234: the int game
/// flag campaign/difficulty-setting, path at 0x401f60; 0x125600 reads it at 0x12566d).
#[derive(Resource, Clone, Copy, Debug)]
pub struct Difficulty {
    pub n: i64,
    /// for the log: the menu's name, "set" for a number, or "none" on a multiplayer map (or if
    /// the data has no values)
    pub name: &'static str,
}

/// Whether `map` is a multiplayer map: in the game's level list (campaign-bf.xmb) as a
/// deathmatch arena (mp*) or a squad deathmatch map (sdm_*), by its file or one of its zones.
/// Everything else (the missions, the tutorial) the session plays as a mission, level kind
/// 0x17506391 (FUN_00131a10's test; FUN_00209900's in play_triggers.rs).
pub fn multiplayer_map(game: &Game, map: &str) -> bool {
    let map = map.to_lowercase();
    game.campaign.iter().any(|l| (l.kind == LEVEL_DEATHMATCH || l.kind == LEVEL_SQUAD_DEATHMATCH) && (l.file == map || l.zones.contains(&map)))
}

impl Difficulty {
    /// The difficulty a map is played at:
    ///  - BF_DIFFICULTY=<standard|hard|brutal> (the menu's names, any case) or a number n, on any
    ///    map (a test hook; on a multiplayer map too);
    ///  - else on a multiplayer map (the game's level list, campaign-bf.xmb Type: the deathmatch
    ///    arenas mp* and the squad deathmatch maps sdm_*) none, n = 0. **Read live**: in #129's
    ///    deathmatch takes on mp1 (todo/129-shrikes/notes.md, B2: takes 35, 36, 38, 39) the getter
    ///    gave n = 0 at 0x12566d, and each hit was the roll x the bone's Damage with no x1.4
    ///    (Soldier 30.1-31.4, Heavy 29.6-31.9). #85's take29 on sdm_e34 (Tex took 39.4 of a
    ///    barrel's 40 at 1 m, where the campaign's took ~24) and #146's takes 01-03 on sdm_e13
    ///    (Brutus lost exactly 30.00 per lava entry, the lava's rate) agree. How a match gets
    ///    there isn't traced: 0x125600 steps on every map with no mode check; the getter (0x7c720)
    ///    reads the flag from the current slot's tree (the session's vtable +0x210, 0x78d60:
    ///    [session + 0x5cc + 4 x [session + 0x5c8]]) through FUN_00078320, which gives 0 only
    ///    without a tree or without the flag; the default game flags hold -4
    ///    (default-gameflags.xml's `<campaign>`, where the decoder names its hash h_1a98de0a
    ///    `shadoon-look`); and none of the setter's callers (SELECT DIFFICULTY, RESUME LAST, QUICK
    ///    CAMPAIGN, the system-link join at 0x1eef81) is on a split-screen match's start. So a
    ///    match's slot evidently lacks the flag; which slot it uses isn't traced. System-link play,
    ///    whose join calls the setter, is untested;
    ///  - else (the missions, the test map) STANDARD, the takes'.
    pub fn for_session(game: &Game, map: &str) -> Self {
        let values = game.difficulty_settings;
        let menu = |k: usize| values.map(|v| Difficulty { n: v[k], name: MENU[k] });
        if let Ok(want) = std::env::var("BF_DIFFICULTY") {
            let w = want.trim().to_lowercase();
            if let Some(d) = MENU.iter().position(|m| m.to_lowercase() == w).and_then(menu) {
                return d;
            }
            if let Ok(n) = w.parse::<i64>() {
                return Difficulty { n, name: "set" };
            }
            warn!("BF_DIFFICULTY: {want} isn't standard, hard, brutal or a number");
        }
        if multiplayer_map(game, map) {
            return Difficulty { n: 0, name: "none" };
        }
        menu(FOOTAGE).unwrap_or_else(|| {
            warn!("no <difficulty-settings> in game-options-en: no difficulty step");
            Difficulty { n: 0, name: "none" }
        })
    }

    /// 0x125600's step for a victim on `team`: x (1 - 0.1n) when its row of the team table has 1s
    /// in columns 3-6 (0x3ffd83..86: teams 1, 7 and 8, the enemies), else x (1 + 0.1n) (the
    /// squad's 0, NEUTRAL, the rest). On STANDARD (n = -4) an enemy takes x1.4 and the squad
    /// x0.6; on HARD (0) both x1; on BRUTAL (4) x0.6 and x1.4.
    pub fn step(&self, team: u8) -> f32 {
        let k = STEP_PER_LEVEL * self.n as f32;
        if enemy_side(team) { 1.0 - k } else { 1.0 + k }
    }
}

/// The bot squads' teams (play_bots.rs): the table's TEAM1-TEAM3.
pub const BOT_TEAMS: [u8; 3] = [3, 4, 5];

/// The side a deathmatch player joins on its team colour (0x89080 at 0x8913a: the slot's
/// `<team-color>` place + 3, written to its squad's +0xc at 0x89170): Blue 3, Red 4, Green 5,
/// Yellow 6, the table's TEAM1-TEAM4; and No Allegiance, the list's fifth (place 4), 7, the
/// table's PC_NO_TEAM, hostile to every row, its own too (0x89142 hands the player maker slot + 7
/// for its team then, but the side stays 7). A place past the list's five is No Allegiance's.
pub fn deathmatch_side(color: usize) -> u8 {
    3 + color.min(4) as u8
}

/// Whether a bot match is on (`set_bot_match`), which `hostile` reads: false on every map without
/// bots, a mission's too, so the table is read as it is there.
static BOT_MATCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Sets `BOT_MATCH`, as each map starts (play.rs `begin_play`): true only on a multiplayer map
/// whose rules put bot squads up (play_bots.rs), not in a deathmatch whose bots are slots (#852:
/// there the table alone says who fights whom).
pub fn set_bot_match(on: bool) {
    BOT_MATCH.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the map plays a match with bot squads (`BOT_MATCH`): a squad deathmatch's among them,
/// which the Molotov Mutants' meeting is credited in too (play_molotov_mutant.rs, #885).
pub fn bot_match() -> bool {
    BOT_MATCH.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether a deathmatch's characters are slots (#852, `set_slots`), which `same_squad` reads:
/// false on every other map and match.
static SLOTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Sets `SLOTS`, as each map starts (play.rs `begin_play`): true only for a deathmatch on an arena
/// played by match rules (play_bots.rs `start_slots`: the player and its bots each a slot).
pub fn set_slots(on: bool) {
    SLOTS.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the map plays a deathmatch whose characters are slots (`SLOTS`): play_slots.rs credits
/// its deaths and respawns its characters (#853), and play_match.rs leaves its score and end to it.
pub fn slots() -> bool {
    SLOTS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether two characters are in one squad, as FUN_0004b9c0 asks it for the FRIENDLY share
/// (FUN_0005beb0: one in the other's squad, char+0x59c), Melee's own-squad factor (FUN_00123430)
/// and Vengar's sweep (play_vengar.rs): `a` and `b` by who they are (`Player::who`) and their teams.
/// In a deathmatch whose characters are slots (`SLOTS`, #852) each player is a squad alone (a
/// character and itself: its own blast), whatever its colour, as the game makes them: its set-up
/// (0x89080) first sets the player manager's +0x44 bit 1 (the manager's vtable +0x80, 0x8da70,
/// called with 1 at 0x890aa, before any slot is made), then hands the player maker (FUN_0008cbc0,
/// the manager's vtable +0x5c) each slot's team key, which the slot's record keeps at +8
/// (FUN_0008a130). FUN_0008b010 asks the manager's vtable +0x20 (0x8ccd0) for the squad of a slot
/// already made with that key, which with the bit set answers none at once, so it makes a new one
/// for every slot (FUN_0005d220) on the slot's side, which 0x89170 writes to the squad's +0xc. Two
/// players of one colour are of one side (`same_side`: they let each other be), but not of one
/// squad: a stray hit between them takes no FRIENDLY share. (Read in the disassembly, and resting on
/// it: todo/dm-bots D5 can't tell, its P2 made Blue by a memory edit after the slots were made, so
/// the two were of separate squads under either reading.) Everywhere else Reloaded's sides stand for
/// its squads (#73's rule): the same team.
pub fn same_squad(a: Who, a_team: u8, b: Who, b_team: u8) -> bool {
    one_squad(a, a_team, b, b_team, slots())
}

/// `same_squad` with `slots` standing for `SLOTS` (the tests' way in: the switch is the process's).
fn one_squad(a: Who, a_team: u8, b: Who, b_team: u8, slots: bool) -> bool {
    if slots { a == b } else { a_team == b_team }
}

/// Whether characters on `team` and `other` are of one side, friends that let each other be: the
/// same team, one the table doesn't make hostile to itself. Row 7 of 0x3ffd80 (PC_NO_TEAM, No
/// Allegiance) is hostile to itself, so two No Allegiance players are foes, as FUN_000f23a0 counts
/// each one a team of its own (#852). What Reloaded read as `team == other` before #852 (the
/// shots' near misses, the radar's hostiles, the missiles' targets, the match's kills): the same
/// on every team but 7.
pub fn same_side(team: u8, other: u8) -> bool {
    team == other && !hostile(team, team)
}

/// The demo's bot rule: in a bot match the squad's team and a bot squad's are hostile, which the
/// game's table doesn't say — it has no row between team 0 and teams 3-5 (the table's
/// TEAM1-TEAM3, "hostile to each other", not to the squad). Everything that asks `hostile` reads
/// it: the crosshair's lock, the radar's colours, the brains' and NPCs' targets, and damage. Not in
/// a deathmatch whose bots are slots (#852): the player there is on a deathmatch side of its own
/// (`deathmatch_side`), and the table's rows 3-7 say it all.
fn bots_hostile(team: u8, other: u8, on: bool) -> bool {
    on && ((team == SQUAD_TEAM && BOT_TEAMS.contains(&other)) || (other == SQUAD_TEAM && BOT_TEAMS.contains(&team)))
}

/// Whether a character on `team` takes one on `other` for hostile: the team table's row `team`,
/// column `other` (0x3ffd80, as FUN_000bf6d0 reads it for the crosshair's lock, play_reticle.rs),
/// or, in a match with bot squads, the demo's rule between the squad and a bot squad's team
/// (`bots_hostile`). A team past the table's 10 is hostile to nobody.
pub fn hostile(team: u8, other: u8) -> bool {
    TEAM_TABLE.get(team as usize).and_then(|row| row.get(other as usize)).is_some_and(|&b| b != 0)
        || bots_hostile(team, other, BOT_MATCH.load(std::sync::atomic::Ordering::Relaxed))
}

/// Whether 0x125600 takes a victim on `team` for an enemy (see `Difficulty::step`).
fn enemy_side(team: u8) -> bool {
    TEAM_TABLE.get(team as usize).is_some_and(|row| row[3..=6].iter().all(|&b| b != 0))
}

/// The step the takes' squad took (STANDARD on a squad victim: x0.6). The demo's amounts fitted
/// to the recordings on the squad (the grenades' thrower shares, the Gas's rate) hold it
/// already: divided by it they come out as measured on STANDARD, now that every hit takes the
/// step. (Measured on the thrower, they hold the x0.7 too: `Hit::source`.)
pub fn footage_squad_step(game: &Game) -> f32 {
    game.difficulty_settings.map_or(1.0, |v| Difficulty { n: v[FOOTAGE], name: MENU[FOOTAGE] }.step(SQUAD_TEAM))
}

/// FUN_0004b9c0's share for a hit by a character shooter `shooter` on `shooter_team` on a victim
/// `victim` on `victim_team`: FRIENDLY when both are in one squad (`same_squad`: the same team, the
/// test map's NPCs of a side taken as one squad, #73's rule; in a deathmatch of slots only a player
/// on itself, #852). A turret's hit takes none of it (`Hit::share`).
pub fn friendly(shooter: Who, shooter_team: u8, victim: Who, victim_team: u8) -> f32 {
    if same_squad(shooter, shooter_team, victim, victim_team) { FRIENDLY } else { 1.0 }
}

/// The victim's hit parts: its type's motion set's `<collision>` bones and their `Damage`
/// (`Game::hit_bones` by `Player::kind`, #128; FUN_00130aa0 copies them to type+0x188, and
/// FUN_00114010 keeps those that aren't 1 in the map FUN_00125940 reads). For the squad their
/// own motion sets' (ms_brutus ...), as before #128 (BF_DUMP_TYPES checks the squad's types
/// name them). Empty when its type or its motion set isn't loaded.
pub fn hit_bones<'a>(game: &'a Game, u: &Player) -> &'a [HitBone] {
    game.hit_bones(u.kind).unwrap_or(&[])
}

/// The victim type's `damage-multiplier` (h_e7e9fcd3, type+0x220): its type's squad name's entry
/// first (`Game::character_damage_multiplier`: the campaign squad's 0.62, or on a squad
/// deathmatch map the sdm_bf squad's 1, which `load_squad_library` puts there), else its type's
/// (#128: a test map NPC of any other type; OTHER's empty name has no entry), 1 if neither has
/// one.
pub fn damage_multiplier(game: &Game, u: &Player) -> f32 {
    game.character_damage_multiplier.get(u.data_name()).copied()
        .or(game.character_type(u.kind).map(|t| t.damage_multiplier)).unwrap_or(1.0)
}

/// The victim type's factor for a damage type (FUN_002232d0: its combat target's
/// vulnerabilities, h_142be76f; `CharacterType::vulnerability` by `Player::kind`, #128; for the
/// squad the same as `Game::damage_factor` by name), 1 when its type isn't loaded.
pub fn vulnerability(game: &Game, u: &Player, damage_type: i64) -> f32 {
    game.character_type(u.kind).map_or(1.0, |t| t.vulnerability(damage_type))
}

/// Which hit part a shot struck on `u` (its bone), for FUN_00125940. The shot left `from` along
/// `dir` (a unit vector) and met the demo's body `met` m along: play.rs's standing cylinder
/// (`ray_body`).
///  - The first of its hit parts' collision surfaces (`Character::part_collision`,
///    posed as drawn) the shot meets, up to THROUGH m past the cylinder. The game's shots strike
///    those bodies themselves (FUN_00230040's ray, FUN_002278e0's contact), and FUN_00115000
///    gives the struck body's bone.
///  - A shot through the cylinder that meets none of them (between the legs, past an arm): the
///    part whose bone (from its joint to its first child's) comes nearest the shot's way through
///    the body. The demo's: the game's shot would pass; here the cylinder decides what's hit.
///
/// None without a model or a hit-part list: FUN_00125940 then takes the damage-multiplier alone,
/// as for a body that isn't one of the parts (FUN_00115000's -1).
pub fn struck_bone(u: &Player, game: &Game, from: Vec3, dir: Vec3, met: f32) -> Option<Struck> {
    let bones = hit_bones(game, u);
    let l = u.loaded.as_ref()?;
    let contact = from + dir * met;
    let first = posed_parts(u, game).into_iter().filter_map(|(bone, _, frame, surface)| {
        let back = frame.inverse();
        Some((ray_triangles(surface, back.transform_point3(from), back.transform_vector3(dir), met + THROUGH)?, bone))
    }).min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, bone)) = first {
        return Some(Struck { bone, found: Found::Surface });
    }
    let root = model_root(u);
    let place = |i: usize| bone_frame(u, root, i).map(|w| w.w_axis.truncate());
    let way: Vec<Vec3> = (0..=CHORD_STEPS).map(|k| contact + dir * (2.0 * BODY_RADIUS * k as f32 / CHORD_STEPS as f32)).collect();
    nearest_part(bones, &l.model, &place, &way).map(|bone| Struck { bone, found: Found::Nearest })
}

/// How `struck_bone` found the part struck, for the log (BF_COMBAT_LOG tags the demo's own
/// rule, so it can be counted): the first surface the shot met (the game's rule), or the part
/// nearest a shot that passed between the surfaces (`(nearest)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Surface,
    Nearest,
}

/// A hit part struck (`struck_bone`): its bone and how it was found.
#[derive(Clone, Copy, Debug)]
pub struct Struck {
    pub bone: u32,
    pub found: Found,
}

/// A direct hit's FUN_00125940 (`Hit::part`): the victim type's damage-multiplier, and the part
/// struck with its bone's Damage (None: no part, x1).
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub multiplier: f32,
    pub struck: Option<(Struck, f32)>,
}

impl Part {
    /// FUN_00125940's factor: the damage-multiplier x the struck bone's Damage.
    pub fn factor(&self) -> f32 {
        self.multiplier * self.struck.map_or(1.0, |s| s.1)
    }
}

/// Where `u`'s model is drawn: its root's frame (play.rs: the position, raised by the height and
/// the soles' lift, turned by the yaw). The Power Blade's sweeps and look place the hand by it
/// (play_power_blade.rs). A rider drawn in a hummer's seat (#668) is drawn where its seat put its
/// root, turned with the hummer (play_vehicle_seated.rs `root`), so a shot finds its part on the
/// seated body.
pub(super) fn model_root(u: &Player) -> Mat4 {
    super::vehicle_seated::root(u)
        .unwrap_or_else(|| Mat4::from_rotation_translation(Quat::from_rotation_y(u.yaw), u.position + Vec3::Y * (u.height + u.lift_now)))
}

/// Where bone `i` of `u` is drawn (its frame in the world), its model's root drawn at `root` (`model_root`): the root's x the bone's
/// posed model frame (play.rs's `last_world`); while `u` lies limp, thrown out of a hummer (#668, play_vehicle_seated.rs `lying`),
/// its ragdoll's, which is what is drawn then (`last_world` keeps the pose it was thrown in: the review of #668 found a blade's sweep,
/// a blast and a liquid meeting it at that phantom pose). None for a bone it hasn't.
fn bone_frame(u: &Player, root: Mat4, i: usize) -> Option<Mat4> {
    match super::vehicle_seated::lying_bone(u, i) {
        Some(frame) => Some(frame),
        None => Some(root * *u.last_world.get(i)?),
    }
}

/// `u`'s hit parts as drawn, standing: each part's bone, its Damage, the frame that puts its
/// surface (`Character::part_collision`, in the bone's frame) in the world (`bone_frame`: the
/// root's x the bone's posed model frame, play.rs's `last_world`; a thrown body's ragdoll's while
/// it lies, #668), and the surface.
fn posed_parts<'a>(u: &'a Player, game: &'a Game) -> Vec<(u32, f32, Mat4, &'a [[Vec3; 3]])> {
    let Some(l) = u.loaded.as_ref() else { return vec![] };
    let root = model_root(u);
    hit_bones(game, u).iter().filter_map(|b| {
        let i = l.model.bones.iter().position(|&x| x == b.bone)?;
        let surface = l.model.part_collision.get(i).filter(|s| !s.is_empty())?;
        Some((b.bone, b.damage, bone_frame(u, root, i)?, surface.as_slice()))
    }).collect()
}

/// The nearest of `u`'s hit parts a melee cast meets (#145, play_power_blade.rs): the ray from
/// `from` along `dir` (a unit vector) within `max` m against its parts' collision surfaces as drawn
/// (`posed_parts`, the surfaces `struck_bone`'s first rule tests), how far along it and the part's
/// bone. FUN_00123850's casts (FUN_000ddd10, the filter 0x39dbdc) meet a character's bone bodies,
/// and FUN_00123430 takes the bone of the body met (FUN_001259b0 -> FUN_00115000), so the part is the
/// one the cast met, never `struck_bone`'s nearest. None without a model or hit parts.
pub fn ray_parts(u: &Player, game: &Game, from: Vec3, dir: Vec3, max: f32) -> Option<(f32, u32)> {
    posed_parts(u, game).into_iter().filter_map(|(bone, _, frame, surface)| {
        let back = frame.inverse();
        Some((ray_triangles(surface, back.transform_point3(from), back.transform_vector3(dir), max)?, bone))
    }).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// A character's hit parts held where its last step posed them (`held_parts`), for a ray cast while the character itself can't be read: the
/// squad's loop steps its members one after another, and a third character in an AI's muzzle corridor is met by these (play.rs `Seen::parts`,
/// play_brain.rs `corridor`, #923).
#[derive(Clone, Debug, Default)]
pub struct HeldParts {
    /// its bounding sphere in the world, its middle and its radius (m), joined as FUN_00236670 joins a model's: its skin's (`Character::bounds`),
    /// then each part's own (`Character::part_spheres`), two at a time (FUN_002364a0). The game keeps the one of the pose of its first use; this
    /// one is the pose's own. A part's surface can stand out of its part's sphere (a calf's by 0.3 m, over the foot), so the skin's is needed.
    /// None when a part has none
    sphere: Option<(Vec3, f32)>,
    /// its model's collision surfaces, each in its bone's frame (`Character::part_collision`)
    surfaces: Arc<Vec<Vec<[Vec3; 3]>>>,
    /// its hit parts: each one's place in `surfaces` and the way from the world into its bone's frame
    parts: Vec<(usize, Mat4)>,
}

impl HeldParts {
    /// Whether the ray from `from` along `dir` (a unit vector) meets one of the parts within `max` m: a character's ray test (0x1148f0, vtable
    /// 0x39ddd8 +0x104), which the world's query asks of each one it meets (FUN_000df0a0). Its sphere first, no part tested when the ray's
    /// nearest point to its middle is outside it; then each part's surface, against a line with no thickness. Nothing in it asks who
    /// controls the character.
    pub fn met(&self, from: Vec3, dir: Vec3, max: f32) -> bool {
        let near = self.sphere.is_none_or(|(c, r)| (from + dir * (c - from).dot(dir).clamp(0.0, max)).distance_squared(c) <= r * r);
        near && self.parts.iter().any(|&(i, back)| ray_triangles(&self.surfaces[i], back.transform_point3(from), back.transform_vector3(dir), max).is_some())
    }

    /// One part of `surface` in the world, no sphere round it, for the tests of the modules that cast at one (play_brain.rs).
    #[cfg(test)]
    pub(super) fn stub(surface: Vec<[Vec3; 3]>) -> HeldParts {
        HeldParts { sphere: None, surfaces: Arc::new(vec![surface]), parts: vec![(0, Mat4::IDENTITY)] }
    }
}

/// `u`'s hit parts held as they are posed now (`HeldParts`): the ones `posed_parts` gives, standing or thrown. Empty without a model or hit parts.
pub fn held_parts(u: &Player, game: &Game) -> HeldParts {
    let Some(l) = u.loaded.as_ref() else { return HeldParts::default() };
    let root = model_root(u);
    let posed: Vec<(usize, Mat4)> = hit_bones(game, u).iter().filter_map(|b| {
        let i = l.model.bones.iter().position(|&x| x == b.bone)?;
        l.model.part_collision.get(i).filter(|s| !s.is_empty())?;
        Some((i, bone_frame(u, root, i)?))
    }).collect();
    let spheres: Option<Vec<(Vec3, f32)>> = posed.iter().map(|&(i, frame)| {
        let (c, r) = l.model.part_spheres.get(i).copied().flatten()?;
        Some((frame.transform_point3(c), r))
    }).collect();
    HeldParts {
        sphere: spheres.and_then(|s| l.model.bounds.map(|(c, r)| (root.transform_point3(c), r)).into_iter().chain(s).reduce(sphere_union)),
        surfaces: l.model.part_collision.clone(),
        parts: posed.into_iter().map(|(i, frame)| (i, frame.inverse())).collect(),
    }
}

/// One of a character's hit parts as a liquid sees it (`part_bodies`), posed as drawn, in the
/// world.
#[derive(Clone, Copy, Debug)]
pub struct PartBody {
    /// its bone (the motion set's `<collision>` entry)
    pub bone: u32,
    /// the lowest corner of its collision surface: the part is in a liquid while this is in its
    /// volume (play_liquids.rs)
    pub low: Vec3,
    /// its node's origin, the bone's frame: where its wade entry's first ring is measured from
    /// (FUN_00222310 keeps the node's position)
    pub node: Vec3,
    /// its bounding sphere's centre and radius (`Character::part_spheres`; the node and -1 without
    /// one, as FUN_00236670 gives a node without bounds): what its splash and rings go by
    pub centre: Vec3,
    pub radius: f32,
}

impl PartBody {
    /// The body `k` of the way from `self` to `to` (linear; a game frame between two drawn ones,
    /// play_liquids.rs).
    pub fn lerp(&self, to: &PartBody, k: f32) -> PartBody {
        PartBody { bone: to.bone, low: self.low.lerp(to.low, k), node: self.node.lerp(to.node, k), centre: self.centre.lerp(to.centre, k),
                   radius: to.radius }
    }
}

/// `u`'s hit parts standing, as play_liquids.rs needs them (`PartBody`): the game's liquid sees a
/// character by these parts' bodies (FUN_00221af0, answer-spec Q1), in while one is in its volume
/// (here: the lowest corner), splashing by its sphere. Posed as `posed_parts` poses them. Empty
/// without a model or hit parts.
pub fn part_bodies(u: &Player, game: &Game) -> Vec<PartBody> {
    let Some(l) = u.loaded.as_ref() else { return vec![] };
    let root = model_root(u);
    hit_bones(game, u).iter().filter_map(|b| {
        let i = l.model.bones.iter().position(|&x| x == b.bone)?;
        let surface = l.model.part_collision.get(i).filter(|s| !s.is_empty())?;
        let frame = bone_frame(u, root, i)?;
        let low = surface.iter().flat_map(|t| t.iter()).map(|&p| frame.transform_point3(p)).min_by(|a, b| a.y.total_cmp(&b.y))?;
        let node = frame.w_axis.truncate();
        let (centre, radius) = l.model.part_spheres.get(i).copied().flatten().map_or((node, -1.0), |(c, r)| (frame.transform_point3(c), r));
        Some(PartBody { bone: b.bone, low, node, centre, radius })
    }).collect()
}

/// How near `p` comes to each of `u`'s hit parts standing (their collision surfaces as drawn,
/// `posed_parts`), nearest first, each with its bone's place (its frame's origin): what a
/// weapon blast's physics ball meets of a character (FUN_00224a90 takes the character when one
/// of its collision-bone bodies overlaps the ball, the ray from the centre to that bone body's
/// position; play_missile.rs `deal_blasts`). Empty without a model or hit parts.
pub fn part_distances(u: &Player, game: &Game, p: Vec3) -> Vec<(f32, Vec3)> {
    let mut out: Vec<(f32, Vec3)> = posed_parts(u, game).into_iter().filter_map(|(_, _, frame, surface)| {
        let local = frame.inverse().transform_point3(p);
        let near = surface.iter().map(|&[a, b, c]| closest_on_triangle(local, a, b, c))
            .min_by(|x, y| x.distance_squared(local).total_cmp(&y.distance_squared(local)))?;
        Some((frame.transform_point3(near).distance(p), frame.w_axis.truncate()))
    }).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// The point of triangle (a, b, c) nearest `p` (by the triangle's regions: its corners, its edges,
/// its face; the textbook construction).
fn closest_on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let denom = 1.0 / (va + vb + vc);
    a + ab * (vb * denom) + ac * (vc * denom)
}

/// The test hook's drawing (BF_HIT_PARTS), once the characters have moved.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, draw_hit_parts.after(update_player).run_if(in_state(AppState::Playing)));
}

/// BF_HIT_PARTS=1: every standing character's hit parts as `struck_bone` sees them, their
/// surfaces' edges in the part's colour (PART_COLOURS), to check them against the drawn model.
fn draw_hit_parts(player: Res<Player>, squad: Res<Squad>, game: Res<GameData>, mut gizmos: Gizmos) {
    if std::env::var("BF_HIT_PARTS").is_err() {
        return;
    }
    for u in std::iter::once(&*player).chain(squad.0.iter()).filter(|u| !u.dead) {
        for (_, damage, frame, surface) in posed_parts(u, &game.0) {
            let colour = PART_COLOURS.iter().find(|c| damage >= c.0).map_or(Color::WHITE, |c| c.1);
            for t in surface {
                let [a, b, c] = t.map(|p| frame.transform_point3(p));
                gizmos.line(a, b, colour);
                gizmos.line(b, c, colour);
                gizmos.line(c, a, colour);
            }
        }
    }
}

/// Of `bones`, the one whose bone (the line from its joint to its first child's, placed by
/// `place`) comes nearest any of `points`.
fn nearest_part(bones: &[HitBone], model: &Character, place: &dyn Fn(usize) -> Option<Vec3>, points: &[Vec3]) -> Option<u32> {
    bones.iter().filter_map(|&HitBone { bone, .. }| {
        let i = model.bones.iter().position(|&b| b == bone)?;
        let a = place(i)?;
        let b = model.parent.iter().position(|&p| p == Some(i)).and_then(place).unwrap_or(a);
        let ab = b - a;
        let d = points.iter().map(|&p| {
            let k = if ab.length_squared() > 1e-8 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
            (a + ab * k).distance(p)
        }).fold(f32::MAX, f32::min);
        Some((d, bone))
    }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
}

/// Where along a ray (origin `o`, direction `d`; t in d's units) it first meets one of `tris`,
/// either side, within `max` (Moller-Trumbore). The map editor's ground tool's too, over a hole
/// (#692, play_editor_ground.rs `hole_hit`).
pub(super) fn ray_triangles(tris: &[[Vec3; 3]], o: Vec3, d: Vec3, max: f32) -> Option<f32> {
    tris.iter().filter_map(|&[a, b, c]| {
        let (e1, e2) = (b - a, c - a);
        let p = d.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-12 {
            return None;
        }
        let s = o - a;
        let u = s.dot(p) / det;
        let q = s.cross(e1);
        let v = d.dot(q) / det;
        let t = e2.dot(q) / det;
        ((0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && (0.0..=max).contains(&t)).then_some(t)
    }).min_by(|a, b| a.total_cmp(b))
}

/// A bone's name for the log (`HIT_BONE_NAMES`), else its hash.
fn bone_name(bone: u32) -> String {
    HIT_BONE_NAMES.iter().find(|n| h(n) == bone).map_or_else(|| format!("h_{bone:08x}"), |n| n.to_string())
}

/// One hit on a character with every factor of the game's path (the module notes), for its
/// amount and the log. Built where the hit is made (the record, FUN_0022c4d0); the victim's own
/// factors (0x125600, FUN_002232d0) are taken when it reaches them (`Hit::on`).
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// what the amount starts from: a roll of the weapon's Damage min..max, a blast's share of its
    /// roll, or the demo's own amount for the grenades', the damage areas' and a fall's rules
    pub base: f32,
    /// what `base` is, for the log
    pub kind: &'static str,
    /// the shooter's skill's factor on a roll (FUN_0022c940 asks its +0xec: Flint's doubled and
    /// scoped rolls, 0x13cc70); 1 for anything else
    pub skill: f32,
    /// the shooter's modifiers' factor on the roll (FUN_0022c940 after the skill: each one's +0x10,
    /// BRUTE POWER's x2, 0x15f670; play_powerups.rs `roll_factor`); 1 for anything else
    pub power: f32,
    /// who dealt it (None: a fall, a damage area)
    pub by: Option<Who>,
    /// fired by a turret (#492, #494): FUN_0022bac0 names a holder-less weapon's bolt after the weapon
    /// object itself (bolt+0x48 = the turret, 0x22bb84-0x22bb96), so the record's attacker (+0x14,
    /// which FUN_00224510 and FUN_0022c4d0 copy on) is an object, not a character; a ray's (#543) is
    /// null (FUN_00230040 writes 0 to hit+0x34, 0x23018d-0x230194). `by` is then the body of the
    /// player running it, standing in where the demo needs a character (the victim's brain,
    /// `brain::attacked`); the record takes no own-side share (`share`: FUN_0004b9c0 asks for two
    /// characters, and FUN_0022c4d0 doesn't ask it of a null one) and the readers of the record's
    /// character attacker get none (`attacker`)
    pub turret: bool,
    /// a turret's instant ray (#543, with `turret`): the record's attacker is null (FUN_00230040 writes 0
    /// to hit+0x34, 0x23018d-0x230194), where a bolt's is the turret object (#549: `attacker_object`,
    /// `attacker_null`). False for anything else
    pub ray: bool,
    /// an instant ray's range falloff (FUN_00230040 -> FUN_00223780); 1 for anything else
    pub falloff: f32,
    /// a direct hit's FUN_00125940 (`Part`); None for a hit with no hit part (a blast's share and
    /// the rest: FUN_00224a90 passes 0, FUN_00223160 has none)
    pub part: Option<Part>,
    /// FRIENDLY when the shooter and the victim are both the squad's (FUN_0004b9c0), else 1: the
    /// flag of a friend's hit, which the demo's readers of one ask: the victim's brain isn't told
    /// of a friend's hit (play.rs `land_player_shot` and `land_ai_shot`, `friendly >= 1.0`) and
    /// `Cause::friendly` carries it on (the squad's hit reaction reads that only for a cause with
    /// an attacker, so never for a turret's hit). For a turret's hit the shooter is the body
    /// standing in for the turret, so this still says whether the victim is of the body's side,
    /// and the record takes the share as `share` says: not at all, as the game does (#494)
    pub friendly: f32,
    /// the victim's step (0x125600) and the difficulty it's at, once it reaches them
    pub step: f32,
    pub difficulty: Option<Difficulty>,
    /// the victim's skill's factor (0x125600 at 0x125747, its vtable +0xd8: Brutus's Vengar 0.85
    /// while on, else 1; play_skills.rs `damage_factor`), once it reaches them
    pub victim_skill: f32,
    /// the victim's modifiers' factor (0x125600 at 0x12573f, each one's +0x14: FORCE POWER's x0.5
    /// on a hit that isn't BLADED, 0x15f7c0; play_powerups.rs `damage_factor`), once it reaches them
    pub victim_power: f32,
    /// the damage type (`Damage damage-type`), and the victim's factor for it (FUN_002232d0) once
    /// it reaches them
    pub damage_type: i64,
    pub vulnerability: f32,
    /// the weapon's push (`WeaponDef::push`), which FUN_0022c4d0 copies into the record (+0x54; a
    /// blast's hit 2 when it's 0): the factor of the death's shove (play_ragdoll.rs
    /// `death_shoves`). 0 for a hit of no weapon
    pub push: f32,
    /// a melee hit's factor (FUN_00123430, the record's +0x4c, #145 play_power_blade.rs): the sweep's
    /// 0.2, x5 from behind, x0.3 on its own squad, x5 on a victim that hasn't identified the attacker;
    /// the hit part's FUN_001259b0 is `part`'s. 1 for anything else
    pub melee: f32,
    /// made by the player's slot (#214, play_stats.rs): the record's +0x1c, the shooter's player slot,
    /// which FUN_0022c4d0 copies from the hit source's +0x38 (0x22c7bb-0x22c7d0) and FUN_00125f40 credits
    /// the kill to. Set where the hit is made, from who made it then: an instant shot's shooter in
    /// control at the shot, a bolt's or a missile's at its launch (+0x6c, +0x1bc), a grenade's thrower at
    /// the throw (+0x1ec), the Power Blade's swing (FUN_00123430's +0x38), a skill's caster
    /// (FUN_00223160's), a turret's bolt or ray when the player runs it; carried by a broken object's
    /// effects (#492) and a vaporise's carrier (FUN_001252b0's +0x1ec). False for anything an AI
    /// character made and for a hit by nothing (a fall, a liquid, a trigger)
    pub slot: bool,
}

impl Hit {
    /// A hit of `base` (`kind`, for the log) of damage type `damage_type`, with no other factor yet.
    pub fn new(base: f32, kind: &'static str, damage_type: i64) -> Self {
        Hit { base, kind, skill: 1.0, power: 1.0, by: None, turret: false, ray: false, falloff: 1.0, part: None, friendly: 1.0, step: 1.0, difficulty: None,
              victim_skill: 1.0, victim_power: 1.0, damage_type, vulnerability: 1.0, push: 0.0, melee: 1.0, slot: false }
    }

    /// Fired by a turret, when `turret` (`Hit::turret`, play_bolts.rs `Strike::turret`).
    pub fn from_turret(mut self, turret: bool) -> Self {
        self.turret = turret;
        self
    }

    /// Made by the player's slot, when `slot` (`Hit::slot`, #214).
    pub fn from_slot(mut self, slot: bool) -> Self {
        self.slot = slot;
        self
    }

    /// A turret's instant ray, when `ray` (`Hit::ray`, play_turret_ray.rs `Strike::ray`): its record's attacker is null.
    pub fn from_ray(mut self, ray: bool) -> Self {
        self.ray = ray;
        self
    }

    /// The record's attacker is an object that isn't a character (#549): a turret's bolt, whose attacker is the
    /// turret (FUN_0022bac0, 0x22bb84-0x22bb96). The brain's damage handler goes past its character tests for it
    /// (0x3e857-0x3e863) and, knowing no enemy, posts EVT_DAMAGED_NO_ENEMIES (0x3e8ee-0x3e93b).
    pub fn attacker_object(&self) -> bool {
        self.turret && !self.ray
    }

    /// The record's attacker is null (#549): a turret's ray (FUN_00230040, 0x23018d-0x230194). The brain's handler
    /// leaves a brain that knows no enemy alone at 0x3e8ee-0x3e8f0.
    pub fn attacker_null(&self) -> bool {
        self.turret && self.ray
    }

    /// The record's attacker as the readers that take only a character see it (FUN_00157070's
    /// cash, 0x15707d-0x15709f; FUN_00125ad0's hurt line; FUN_00125f40's killer; the brain's
    /// EVT_DAMAGED_BY_PC and EVT_FRIEND_DEATH_NOISE, each testing the attacker's object type for 3):
    /// `by`, or none for a turret's bolt, whose attacker is the turret object, and for its ray,
    /// whose attacker is null (`turret`).
    pub fn attacker(&self) -> Option<Who> {
        self.by.filter(|_| !self.turret)
    }

    /// The own side's share the record takes (FUN_0022c4d0, 0x22c8a4-0x22c8c1): `friendly` for a
    /// character's hit, 1 for a turret's. The test hands the record's attacker (hit+0x34) and the
    /// victim (hit+0x44) to FUN_0004b9c0, which wants both of object type 3 (0x4b9c0-0x4b9d9), and
    /// passes over a null one (0x22c8ac-0x22c8b8). A turret's bolt names the turret object (type
    /// 29), so FUN_0004b9c0 says no; a turret's ray names nothing (FUN_00230040 writes 0 to hit+0x34,
    /// 0x23018d-0x230194), so it isn't asked. Either way the share and the
    /// EVT_SHOT_BLOCKED_BY_FRIEND it sends the shooter are skipped (#494). Keyed on `turret` here,
    /// not made when `by` is, so the order the hit is built in doesn't matter, and the rays of
    /// #543, dealt through the same `deal` (play_bolts.rs `Strike::turret`), take it as the bolts do.
    pub fn share(&self) -> f32 {
        if self.turret { 1.0 } else { self.friendly }
    }

    /// A melee hit's factor (FUN_00123430's, but the hit part's: `struck`).
    pub fn melee(mut self, factor: f32) -> Self {
        self.melee = factor;
        self
    }

    /// The weapon's push into the record (FUN_0022c4d0: +0x54 = the type's +0x234, 2 for a blast's
    /// hit when that's 0; `WeaponDef::push`).
    pub fn push(mut self, push: f32) -> Self {
        self.push = push;
        self
    }

    /// The bone of the hit part struck, if the hit has one (FUN_00125940's).
    pub fn bone(&self) -> Option<u32> {
        self.part.and_then(|p| p.struck).map(|s| s.0.bone)
    }

    /// The shooter's skill's factor on its roll (`skills::roll_factor`, FUN_0022c940's +0xec).
    pub fn skill(mut self, factor: f32) -> Self {
        self.skill = factor;
        self
    }

    /// The shooter's modifiers' factor on its roll (`powerups::roll_factor`, FUN_0022c940's
    /// +0x55c hooks).
    pub fn power(mut self, factor: f32) -> Self {
        self.power = factor;
        self
    }

    /// Dealt by `who`, on `shooter_team`: x FRIENDLY on a victim of the same squad (`friendly`: the
    /// same side; in a deathmatch of slots only the shooter itself, #852), unless the hit is a
    /// turret's (`share`).
    pub fn by(mut self, who: Who, shooter_team: u8, victim: &Player) -> Self {
        self.by = Some(who);
        self.friendly = friendly(who, shooter_team, victim.who(), victim.team);
        self
    }

    /// Dealt by `who` (for the log), without FUN_0004b9c0's share: the grenades' own rules (#112
    /// owns them). Their thrower numbers were measured on the thrower in its own blast, so they
    /// hold the x0.7 already (and STANDARD's x0.6, `footage_squad_step`); the others' rule
    /// (Damage max falling to nothing at the radius) is the demo's own, with no x0.7.
    pub fn source(mut self, who: Who) -> Self {
        self.by = Some(who);
        self
    }

    /// An instant ray's range falloff (FUN_00230040).
    pub fn falloff(mut self, falloff: f32) -> Self {
        self.falloff = falloff;
        self
    }

    /// A direct hit that struck `part` on `victim` (`struck_bone`): FUN_00125940, the victim
    /// type's damage-multiplier x the bone's Damage (1 for a bone the list doesn't hold).
    pub fn struck(mut self, victim: &Player, game: &Game, part: Option<Struck>) -> Self {
        let struck = part.map(|s| (s, hit_bones(game, victim).iter().find(|x| x.bone == s.bone).map_or(1.0, |x| x.damage)));
        self.part = Some(Part { multiplier: damage_multiplier(game, victim), struck });
        self
    }

    /// The hit reaching `u`: their step (0x125600, by their team), their skill's factor
    /// (0x125747), their modifiers' (0x12573f) and their factor for the damage type
    /// (FUN_002232d0). The amount: 0 for the driver parked in a hummer (#649, the demo's own: `vehicles::safe_inside`; the type's
    /// factor is taken as 0 for it), which the sources that skip a hit of nothing then skip whole.
    pub fn on(&mut self, u: &Player, game: &Game, difficulty: &Difficulty) -> f32 {
        self.step = difficulty.step(u.team);
        self.difficulty = Some(*difficulty);
        self.victim_skill = skills::damage_factor(u);
        self.victim_power = powerups::damage_factor(u, self.damage_type);
        // (the driver parked in a hummer takes none, #649: the factor is 0 whatever the type's)
        self.vulnerability = if super::vehicles::safe_inside(u) { 0.0 } else { vulnerability(game, u, self.damage_type) };
        self.amount()
    }

    /// The hit record's damage (FUN_0022c4d0's, before the victim's own factors): the roll x the
    /// shooter's skill and modifiers x the falloff x FUN_00125940's hit part x a melee hit's factor
    /// x the own side's share (`share`: not a turret's). The damage handler 0x22d0b0 hands it (the
    /// record's +8) to FUN_0022cd80, whose hit effect takes 0.036 of it as its user parameter
    /// (play_fx.rs `flesh_sp`).
    pub fn record(&self) -> f32 {
        self.base * self.skill * self.power * self.falloff * self.part.map_or(1.0, |p| p.factor()) * self.melee * self.share()
    }

    /// The amount: every factor's product.
    pub fn amount(&self) -> f32 {
        self.record() * self.step * self.victim_skill * self.victim_power * self.vulnerability
    }

    /// `on`, then the log line (BF_COMBAT_LOG), at sim time `now`. The amount.
    pub fn land(&mut self, u: &Player, game: &Game, difficulty: &Difficulty, now: f32) -> f32 {
        let amount = self.on(u, game, difficulty);
        self.report(u, game, now);
        amount
    }

    /// BF_COMBAT_LOG: the hit on `u` with each factor and the amount (play.rs's `hurt` prints the
    /// hit points left after it).
    pub fn report(&self, u: &Player, game: &Game, now: f32) {
        if std::env::var("BF_COMBAT_LOG").is_err() {
            return;
        }
        let victim = format!("{}{}", unit_name(u), u.npc.map_or(String::new(), |n| format!(" (NPC {})", n.id)));
        // (a turret's bolt: the turret, which the player whose body `by` is runs; a turret on its own
        // AI has no `by`)
        let by = self.by.map_or(if self.turret { "a turret on its own".into() } else { "-".into() },
                                |w| if self.turret { format!("the turret {} runs", who_name(w, game)) } else { who_name(w, game) });
        let mut s = format!("t {now:.2}: {by} -> {victim}: {} {:.2}", self.kind, self.base);
        if self.skill != 1.0 {
            s += &format!(" x the shooter's skill {:.2}", self.skill);
        }
        if self.power != 1.0 {
            s += &format!(" x the shooter's power-up {:.2}", self.power);
        }
        if self.falloff != 1.0 {
            s += &format!(" x falloff {:.3}", self.falloff);
        }
        if let Some(p) = self.part {
            s += &format!(" x damage-multiplier {:.2}", p.multiplier);
            s += &match p.struck {
                Some((st, damage)) => format!(" x {} {damage}{}", bone_name(st.bone), match st.found {
                    Found::Surface => "",
                    Found::Nearest => " (nearest)",
                }),
                None => " x no hit part 1".into(),
            };
        }
        if self.melee != 1.0 {
            s += &format!(" x melee {:.2}", self.melee);
        }
        if self.share() != 1.0 {
            s += &format!(" x own side {}", self.share());
        } else if self.friendly != 1.0 {
            // (the victim is of the side of the body standing in for the turret, which the game's
            // FUN_0004b9c0 doesn't ask: the attacker is an object, #494)
            s += " (a friend's, but a turret's: no share)";
        }
        if let Some(d) = self.difficulty {
            s += &format!(" x {} (n {}) {} {:.2}", d.name, d.n, if enemy_side(u.team) { "enemy" } else { "squad" }, self.step);
        }
        if self.victim_skill != 1.0 {
            s += &format!(" x the victim's skill {:.2}", self.victim_skill);
        }
        if self.victim_power != 1.0 {
            s += &format!(" x the victim's power-up {:.2}", self.victim_power);
        }
        s += &format!(" x type {} {:.2} = {:.2}", self.damage_type, self.vulnerability, self.amount());
        println!("{s}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A squad member on `team`: a hit's victim (`Hit::by` reads its team).
    fn victim(team: u8) -> Player {
        let mut v = Player::new(1);
        v.team = team;
        v
    }

    /// #494: a held gun's hit on one of its shooter's own side takes FRIENDLY (FUN_0004b9c0 holds
    /// for two characters); a turret's bolt (whose attacker is the turret object) or ray (whose
    /// attacker is null) takes none, whichever order the hit is built in (`deal` sets `turret`
    /// after `by`). The flag of a friend's hit stays for the readers that ask it (the victim's
    /// brain, play.rs `land_player_shot` and `land_ai_shot`), and the record's attacker is none
    /// for a turret's (`Hit::attacker`).
    #[test]
    fn a_turrets_hit_takes_no_own_side_share() {
        let mate = victim(SQUAD_TEAM);
        let held = Hit::new(10.0, "roll", 0).by(Who::Squad(0), SQUAD_TEAM, &mate);
        assert_eq!(held.share(), FRIENDLY);
        assert!((held.record() - 10.0 * FRIENDLY).abs() < 1e-5, "{}", held.record());
        assert_eq!(held.attacker(), Some(Who::Squad(0)));
        let after = Hit::new(10.0, "roll", 0).by(Who::Squad(0), SQUAD_TEAM, &mate).from_turret(true);
        let before = Hit::new(10.0, "roll", 0).from_turret(true).by(Who::Squad(0), SQUAD_TEAM, &mate);
        for hit in [after, before] {
            assert_eq!(hit.share(), 1.0);
            assert_eq!(hit.record(), 10.0);
            assert!(hit.friendly < 1.0, "the victim is still of the stand-in's side, for the readers of a friend's hit");
            assert_eq!(hit.attacker(), None);
        }
    }

    /// What #494 leaves as it was: a hit on the other side takes no share, a turret's or not, a
    /// turret on its own AI names no one and takes none, and `from_turret(false)` is a character's.
    #[test]
    fn nothing_else_takes_a_share_or_loses_one() {
        let foe = victim(1);
        for turret in [false, true] {
            let hit = Hit::new(10.0, "roll", 0).by(Who::Squad(0), SQUAD_TEAM, &foe).from_turret(turret);
            assert_eq!((hit.share(), hit.record()), (1.0, 10.0));
        }
        let on_its_own = Hit::new(10.0, "roll", 0).from_turret(true);
        assert_eq!((on_its_own.share(), on_its_own.record(), on_its_own.attacker()), (1.0, 10.0, None));
        let mate = victim(SQUAD_TEAM);
        let held = Hit::new(10.0, "roll", 0).by(Who::Squad(0), SQUAD_TEAM, &mate).from_turret(false);
        assert_eq!(held.share(), FRIENDLY);
        // (a grenade's own rules, `source`: no share, as before)
        assert_eq!(Hit::new(10.0, "roll", 0).source(Who::Squad(0)).share(), 1.0);
    }

    /// #852: a deathmatch player's side is its colour's place + 3 (0x8913a), No Allegiance 7; the
    /// table makes the four colours foes of each other and of 7, and 7 a foe of itself; one colour's
    /// players are of one side, two No Allegiance players aren't (FUN_000f23a0 counts each a team).
    #[test]
    fn a_deathmatchs_sides_follow_the_team_table() {
        let [blue, red, green, yellow, none] = [0, 1, 2, 3, 4].map(deathmatch_side);
        assert_eq!([blue, red, green, yellow, none], [3, 4, 5, 6, 7]);
        assert_eq!(deathmatch_side(9), 7, "past the list: No Allegiance's");
        for a in [blue, red, green, yellow] {
            assert!(!hostile(a, a) && same_side(a, a), "side {a} lets its own be");
            assert!(hostile(a, none) && hostile(none, a), "side {a} and No Allegiance fight");
            for b in [blue, red, green, yellow].into_iter().filter(|&b| b != a) {
                assert!(hostile(a, b) && !same_side(a, b), "sides {a} and {b} fight");
            }
        }
        assert!(hostile(none, none) && !same_side(none, none), "No Allegiance fights No Allegiance");
        // (what Reloaded's old `team == other` said holds on every other team)
        assert!(same_side(0, 0) && same_side(1, 1) && !same_side(0, 1));
    }

    /// #852: in a deathmatch of slots each player is a squad alone, whatever its colour (the set-up
    /// sets the player manager's +0x44 bit 1, 0x8da70 called at 0x890aa, so 0x8ccd0 finds no squad
    /// to share and FUN_0008b010 makes one for every slot): two Blue players are of one side but
    /// two squads, so a shot of one on the other takes no FRIENDLY share, and a player's own blast
    /// does (`one_squad` with the switch on); elsewhere the same side is one squad, as #73's rule
    /// has it.
    #[test]
    fn a_deathmatchs_players_are_each_a_squad() {
        let (me, other) = (Who::Npc(1, 7), Who::Npc(2, 8));
        assert!(!one_squad(me, 3, other, 3, true) && same_side(3, 3), "two Blue players: one side, two squads");
        assert!(!one_squad(me, 3, other, 4, true), "Blue and Red: two");
        assert!(!one_squad(me, 7, other, 7, true), "two No Allegiance players: two squads");
        assert!(one_squad(me, 3, me, 3, true) && one_squad(me, 7, me, 7, true), "a player and its own blast");
        assert!(one_squad(me, 3, other, 3, false), "elsewhere: the same side is one squad");
        assert!(!one_squad(me, 3, other, 4, false));
    }
}
